//! One-file, read-only quarantine worker. Process ownership and budgets belong to
//! `fquarry-runtime`; this closure parses data and emits only leaf-wire summaries.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::pdf_table::decode_pdf_table_selection;
use fquarry_wire::corpus::quarantine_worker::{
    MAX_WORKER_INPUT_BYTES, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRefusal,
    QuarantineWorkerReply, QuarantineWorkerRequest, QuarantineWorkerResult,
    QuarantineWorkerSummary, QuarantineZipWitness, decode_json_table_selection,
    decode_workbook_selection,
};

use crate::dialect::{DialectRegistryFile, DialectRow};
use crate::quarantine::{CellValue, QuarantineOptions, QuarantinedRow, quarantine_bytes};
use crate::{IngestError, sha256_wire_digest};

pub const DIALECTS_TOML: &str = include_str!("../../../../registries/dialects.toml");

/// Strict internal argv protocol; no stdin, URLs, ambient configuration or fetching.
pub fn parse_args(args: &[String]) -> Result<(PathBuf, QuarantineWorkerRequest), &'static str> {
    let mut values = BTreeMap::new();
    let mut check_pii = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "--check-pii" {
            if check_pii {
                return Err("duplicate worker flag");
            }
            check_pii = true;
            i += 1;
            continue;
        }
        if !matches!(
            flag,
            "--file"
                | "--source"
                | "--dialect"
                | "--content-sha256"
                | "--registry-sha256"
                | "--workbook-table-json"
                | "--json-table-json"
                | "--pdf-table-json"
        ) {
            return Err("unknown worker option");
        }
        let value = args
            .get(i + 1)
            .filter(|s| !s.is_empty())
            .ok_or("missing worker option value")?;
        if values.insert(flag, value.as_str()).is_some() {
            return Err("duplicate worker option");
        }
        i += 2;
    }
    let get = |name| values.get(name).copied().ok_or("missing worker option");
    let path = PathBuf::from(get("--file")?);
    if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
        return Err("worker requires an absolute file path without parent traversal");
    }
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: get("--source")?.into(),
        dialect_id: get("--dialect")?.into(),
        content_sha256: WireDigest::parse_hex(get("--content-sha256")?)
            .map_err(|_| "invalid input digest")?,
        dialect_registry_sha256: WireDigest::parse_hex(get("--registry-sha256")?)
            .map_err(|_| "invalid registry digest")?,
        check_pii,
        workbook: values
            .get("--workbook-table-json")
            .map(|value| decode_workbook_selection(value.as_bytes()))
            .transpose()
            .map_err(|_| "invalid workbook table selection")?,
        json_table: values
            .get("--json-table-json")
            .map(|value| decode_json_table_selection(value.as_bytes()))
            .transpose()
            .map_err(|_| "invalid JSON table selection")?,
        pdf_table: values
            .get("--pdf-table-json")
            .map(|value| decode_pdf_table_selection(value.as_bytes()))
            .transpose()
            .map_err(|_| "invalid PDF table selection")?,
    };
    request
        .validate()
        .map_err(|_| "invalid worker request identity")?;
    Ok((path, request))
}

pub fn quarantine_file(path: &Path, request: QuarantineWorkerRequest) -> QuarantineWorkerReply {
    let result = run_file(path, &request);
    let result = match result {
        Ok(summary) => QuarantineWorkerResult::Accepted {
            summary: Box::new(summary),
        },
        Err(error) => QuarantineWorkerResult::Refused {
            refusal: QuarantineWorkerRefusal {
                code: error.code,
                exit_code: error.exit_code,
                guard: error.guard.into_string(),
                reason: error.reason,
                margins: error.margins.map(|margins| *margins),
            },
        },
    };
    QuarantineWorkerReply { request, result }
}

fn run_file(
    path: &Path,
    request: &QuarantineWorkerRequest,
) -> Result<QuarantineWorkerSummary, IngestError> {
    request
        .validate()
        .map_err(|_| refusal("FQUARRY-REF-232", 8, "invalid_worker_request"))?;
    if sha256_wire_digest(DIALECTS_TOML.as_bytes()) != request.dialect_registry_sha256 {
        return Err(refusal("FQUARRY-REF-232", 8, "worker_registry_mismatch"));
    }
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML)?;
    let dialect = registry.require_dialect(&request.dialect_id, &request.source_id)?;
    let io_error = |_| refusal("FQUARRY-REF-235", 5, "worker_input_unreadable");
    if !std::fs::metadata(path).map_err(io_error)?.is_file() {
        return Err(refusal(
            "FQUARRY-REF-235",
            5,
            "worker_input_not_regular_file",
        ));
    }
    let file = File::open(path).map_err(io_error)?;
    let metadata = file.metadata().map_err(io_error)?;
    if !metadata.is_file() || metadata.len() > MAX_WORKER_INPUT_BYTES as u64 {
        return Err(refusal(
            "FQUARRY-REF-261",
            8,
            "worker_input_budget_exceeded",
        ));
    }
    let mut raw = Vec::new();
    file.take((MAX_WORKER_INPUT_BYTES + 1) as u64)
        .read_to_end(&mut raw)
        .map_err(io_error)?;
    if raw.len() > MAX_WORKER_INPUT_BYTES {
        return Err(refusal(
            "FQUARRY-REF-261",
            8,
            "worker_input_budget_exceeded",
        ));
    }
    if sha256_wire_digest(&raw) != request.content_sha256 {
        return Err(refusal(
            "FQUARRY-REF-232",
            8,
            "worker_input_digest_mismatch",
        ));
    }
    parse_checked(&registry, dialect, request, &raw).map(|(summary, _)| summary)
}

/// The columns and accepted rows of a parsed table.
pub(crate) type AcceptedTable = (Vec<String>, Vec<QuarantinedRow>);

/// Parses bytes whose digest the caller has checked against the request.
pub(crate) fn parse_checked(
    registry: &DialectRegistryFile,
    dialect: &DialectRow,
    request: &QuarantineWorkerRequest,
    raw: &[u8],
) -> Result<(QuarantineWorkerSummary, AcceptedTable), IngestError> {
    let outcome = quarantine_bytes(
        &request.source_id,
        dialect,
        raw,
        &QuarantineOptions {
            enforce_pii_residual_scan: request.check_pii,
            workbook: request.workbook.clone(),
            json_table: request.json_table.clone(),
            pdf_table: request.pdf_table.clone(),
            pdf_extractor: registry.pdf_extractor.clone(),
            ..QuarantineOptions::default()
        },
    )?;
    if outcome.report.pii_tokens_detected != 0 {
        return Err(IngestError::new(
            "FQUARRY-REF-265",
            7,
            "G-DATA-CONF",
            "pii_residual_token_survived_quarantine",
            "residual PII detected",
            "fquarry data dialect list",
        ));
    }
    // Mirror the public CLI's column precedence and checked native integer sum.
    // No inferred units, subtotal values, or quarantined rows enter this total.
    let mut total = 0i128;
    for row in &outcome.accepted_rows {
        let cell = ["PRODUCTION_TONS", "SOURCE_TONS", "TONS"]
            .iter()
            .find_map(|name| {
                row.cells
                    .iter()
                    .find(|(key, _)| key.eq_ignore_ascii_case(name))
                    .map(|(_, value)| value)
            });
        match cell {
            Some(CellValue::Integer { value, .. }) => {
                total = total
                    .checked_add(*value)
                    .ok_or_else(|| refusal("FQUARRY-REF-261", 8, "accepted_tons_sum_overflow"))?;
            }
            Some(CellValue::Text { .. }) => {
                return Err(refusal(
                    "FQUARRY-REF-261",
                    8,
                    "accepted_tons_value_not_exact_integer",
                ));
            }
            Some(CellValue::Empty | CellValue::Absent { .. }) | None => {}
        }
    }
    let summary = QuarantineWorkerSummary {
        report: outcome.report,
        suppressed_cells_count: outcome.suppressed_cells_count,
        accepted_tons_sum: total.to_string(),
        parsed_ole2_biff8: outcome.parsed_ole2_biff8,
        zip_member: outcome.zip_member.map(|zip| QuarantineZipWitness {
            archive_sha256: zip.archive_sha256,
            member_sha256: zip.member_sha256,
            archive_bytes: zip.archive_bytes,
            member_bytes: zip.member_bytes,
            archive_entries: zip.archive_entries,
        }),
        workbook: outcome.workbook,
        biff8_workbook: outcome.biff8_workbook,
        json_table: outcome.json_table,
        pdf_table: outcome.pdf_table,
        unescaped_quoting: outcome.unescaped_quoting,
    };
    Ok((summary, (outcome.headers, outcome.accepted_rows)))
}

fn refusal(code: &'static str, exit: u8, reason: &'static str) -> IngestError {
    IngestError::new(
        code,
        exit,
        "G-DATA-QUAR",
        reason,
        "quarantine worker could not verify its bounded input",
        "fquarry data dialect list",
    )
}
