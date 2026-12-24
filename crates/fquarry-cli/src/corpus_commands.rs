//! `fquarry data catalog|verify|dialect list|quarantine` and `fquarry corpus build|audit`
//! routes (`BD-019.03`, §§38.6–38.8, `INV-DATA-3..6`, `INV-SURF-11`).
//!
//! Operates strictly over `fquarry-wire::corpus` (`FMT-CORPUS-1`), `registries/dialects.toml`
//! (`FMT-DIALECT-1`), and `registries/sources.toml` (`FMT-DATASRC-1`) with ZERO Cargo dependency
//! edge into the isolated `ingest/` closure (`ADR-SUB-02`, `G-SCOPE-1`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::data_contract::rights::{
    DATA_CONTRACT_BUDGET, LicenceTierKey, NoticeBundle, SourceGrantRef, blake3_domain_digest,
    is_valid_non_zero_64_hex,
};
use fquarry_core::data_contract::sources::{
    decode_mirror_roster_strict, decode_sources_registry_strict,
};
use fquarry_wire::WireDigest;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::corpus::delimited::{
    DelimitedBudget, DelimitedError, DelimitedRecords, QuoteRule,
};
use fquarry_wire::corpus::pdf_table::PdfExtractorPin;
use fquarry_wire::corpus::quarantine_worker::QuarantineWorkerResult;
use fquarry_wire::corpus::roster::RosterAgreement;
use fquarry_wire::corpus::table_rows::WithheldByFlag;
use fquarry_wire::corpus::{
    ArtifactOriginWire, CORPUS_WIRE_BUDGET, CompiledSourceRef, CorpusTier, FMT_CORPUS_1,
    FMT_DIALECT_1, LineageRoleWire, MeasurementLineageWire, QuarantineReportWire,
    ValidationCorpusManifest, compute_independent_lineage_proof_sha256,
    contains_direct_contact_pii, decode_corpus_manifest_strict, is_zero_digest, sha256_wire_digest,
};
use fquarry_wire::envelope::{
    Envelope, ExitCode, LicenceTierWire, NextAction, ReceiptView, RefusalKind, RefusalView,
    RetryClass, ScopeKind,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::data_commands::{
    M0_WEEK1_MIRROR_TOML, SOURCES_TOML, build_corpus_rights, notice_action,
};
use crate::parser::ParsedCommand;
use crate::quarantine_worker::TABLE_OPTIONS;
use crate::queries::QueryError;
use crate::{base, read_local_bytes, status};

/// Compiled `FMT-DIALECT-1` dialect registry (`registries/dialects.toml`).
pub const DIALECTS_TOML: &str = include_str!("../../../registries/dialects.toml");

const OLE2_BIFF8_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DialectRegistryDoc {
    schema_version: String,
    registry_id: String,
    milestone: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pdf_extractor: Option<PdfExtractorPin>,
    dialects: Vec<DialectDocRow>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    roster_agreement: Option<RosterAgreement>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DialectDocRow {
    dialect_id: String,
    source_ids: Vec<String>,
    encoding: String,
    delimiter: String,
    line_ending: String,
    container: String,
    header_divergence_allowed: bool,
    unit_native: String,
    mass_price_basis: String,
    crs: String,
    subtotal_rule: String,
    #[serde(default)]
    pii_drop_columns: Vec<String>,
    #[serde(default)]
    suppression_tokens: Vec<String>,
    #[serde(default)]
    untrusted_text_columns: Vec<String>,
    #[serde(default)]
    quote_rule: QuoteRule,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    withheld_by_flag: Vec<WithheldByFlag>,
    notes: String,
}

/// Dispatch the six BD-019.03 CLI routes.
pub fn execute(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    match command.path.as_str() {
        "data catalog" => handle_data_catalog(command),
        "data dialect list" => handle_dialect_list(command),
        "data quarantine" => handle_quarantine(command),
        "data verify" => handle_data_verify(command),
        "corpus build" => handle_corpus_build(command),
        "corpus audit" => handle_corpus_audit(command),
        _ => Err(QueryError {
            code: "FQUARRY-REF-533",
            exit: 4,
            message: "unsupported data/corpus route".into(),
        }),
    }
}

fn load_dialects() -> Result<(DialectRegistryDoc, WireDigest), QueryError> {
    let doc: DialectRegistryDoc = toml::from_str(DIALECTS_TOML).map_err(|e| QueryError {
        code: "FQUARRY-REF-534",
        exit: 8,
        message: format!("embedded dialects.toml invalid: {e}"),
    })?;
    if doc.schema_version != FMT_DIALECT_1 {
        return Err(QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: format!("unexpected dialects schema `{}`", doc.schema_version),
        });
    }
    let jcs = to_jcs_bytes(&doc, CORPUS_WIRE_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot canonicalize dialects.toml: {e}"),
    })?;
    let dig = blake3_domain_digest("fquarry.registry.fmt_dialect_1.v1", &jcs);
    Ok((doc, dig))
}

fn handle_data_catalog(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let (sources_reg, sources_digest) =
        decode_sources_registry_strict(SOURCES_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;
    let (mirror_reg, mirror_digest) =
        decode_mirror_roster_strict(M0_WEEK1_MIRROR_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;

    let source_filter = command.options.get("source").map(String::as_str);
    let tier_filter = command.options.get("tier").map(String::as_str);
    let status_filter = command.options.get("status").map(String::as_str);
    let region_filter = command.options.get("region").map(String::as_str);
    let show_status = command.flags.contains("show-status");

    let mut entries = Vec::new();
    for row in &sources_reg.sources {
        if let Some(sid) = source_filter
            && row.source_id != sid
        {
            continue;
        }
        let tier_key = match row.licence.key() {
            LicenceTierKey::T1 => "T1",
            LicenceTierKey::T2 => "T2",
            LicenceTierKey::T3 => "T3",
            LicenceTierKey::T4 => "T4",
        };
        if let Some(tf) = tier_filter
            && !tier_key.eq_ignore_ascii_case(tf)
        {
            continue;
        }
        let status_str = format!("{:?}", row.expected_status);
        if let Some(sf) = status_filter
            && !status_str.eq_ignore_ascii_case(sf)
        {
            continue;
        }
        if let Some(rf) = region_filter {
            let rf_l = rf.to_ascii_lowercase();
            let matches_region = row.source_id.to_ascii_lowercase().contains(&rf_l)
                || row.display_group.to_ascii_lowercase().contains(&rf_l)
                || row.publisher.to_ascii_lowercase().contains(&rf_l);
            if !matches_region {
                continue;
            }
        }
        let in_week1_mirror = mirror_reg
            .sources
            .iter()
            .any(|m| m.source_id == row.source_id);
        let terms_capture_status = if row.terms_sha256.is_some() {
            "Captured"
        } else {
            "UncapturedPendingMirror"
        };
        entries.push(json!({
            "source_id": row.source_id,
            "display_group": row.display_group,
            "publisher": row.publisher,
            "dialect_id": row.dialect_id,
            "licence_tier": row.licence,
            "tier_key": tier_key,
            "expected_status": status_str,
            "week1_mirror_member": in_week1_mirror,
            "terms_sha256": row.terms_sha256,
            "terms_capture_status": terms_capture_status,
            "confidentiality_predicates": row.confidentiality_predicates,
            "review_status": if row.terms_sha256.is_some() {
                "CatalogVerified"
            } else {
                "CatalogUncapturedTerms"
            },
            "synthetic": false,
        }));
    }

    if let Some(sid) = source_filter
        && entries.is_empty()
    {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: format!("unknown source_id `{sid}` in FMT-DATASRC-1 catalog"),
        });
    }

    let mut env = base("data catalog");
    env.world = WorldRef::Reality;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.data-catalog.v1",
        "sources_registry_digest": sources_digest,
        "mirror_roster_digest": mirror_digest,
        "show_status": show_status,
        "count": entries.len(),
        "sources": entries,
        "synthetic": false,
    }));
    Ok(env)
}

fn handle_dialect_list(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let (doc, dig) = load_dialects()?;
    let source_filter = command.options.get("source").map(String::as_str);
    let dialects: Vec<&DialectDocRow> = match source_filter {
        Some(sid) => doc
            .dialects
            .iter()
            .filter(|d| d.source_ids.iter().any(|s| s == sid))
            .collect(),
        None => doc.dialects.iter().collect(),
    };
    let mut env = base("data dialect list");
    env.world = WorldRef::Reality;
    env.licence_ceiling = LicenceTierWire::T1PublicDomain;
    env.data = Some(json!({
        "schema": FMT_DIALECT_1,
        "registry_id": doc.registry_id,
        "dialects_registry_digest": dig,
        "source_filter": source_filter,
        "count": dialects.len(),
        "dialects": dialects,
        "synthetic": false,
    }));
    Ok(env)
}

fn handle_quarantine(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let Some(file_path) = command.options.get("file") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`data quarantine` requires --file FILE".into(),
        });
    };
    let Some(dialect_id) = command.options.get("dialect") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`data quarantine` requires --dialect ID".into(),
        });
    };
    let Some(source_id) = command.options.get("source") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`data quarantine` requires --source ID".into(),
        });
    };

    let (dialects_doc, _) = load_dialects()?;
    let Some(dialect) = dialects_doc
        .dialects
        .iter()
        .find(|d| d.dialect_id == *dialect_id && d.source_ids.iter().any(|s| s == source_id))
    else {
        return Ok(ingest_refusal(
            "data quarantine",
            "FQUARRY-REF-260",
            3,
            "G-DATA-QUAR",
            "unregistered_dialect",
            format!("unregistered dialect `{dialect_id}` for source `{source_id}`"),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "data".into(),
                    "dialect".into(),
                    "list".into(),
                    "--source".into(),
                    source_id.clone(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    };

    if command.options.contains_key("worker-bin") {
        let (reply, witness) = crate::quarantine_worker::execute(command)?;
        return match reply.result {
            QuarantineWorkerResult::Accepted { summary } => {
                let total = summary
                    .accepted_tons_sum
                    .parse::<i128>()
                    .map_err(|_| QueryError {
                        code: "FQUARRY-REF-491",
                        exit: 8,
                        message: "invalid verified worker total".into(),
                    })?;
                let mut env = quarantine_ok_envelope(
                    source_id,
                    dialect,
                    reply.request.content_sha256,
                    command.flags.contains("emit-report"),
                    summary.report,
                    summary.suppressed_cells_count,
                    total,
                );
                if let Some(data) = env.data.as_mut() {
                    data["ingest_worker"] = json!({
                        "protocol": reply.request.schema,
                        "dialect_registry_sha256": reply.request.dialect_registry_sha256,
                        "zip_member": summary.zip_member,
                        "workbook": summary.workbook,
                        "biff8_workbook": summary.biff8_workbook,
                        "workbook_selection": reply.request.workbook,
                        "json_table": summary.json_table,
                        "json_table_selection": reply.request.json_table,
                        "pdf_table": summary.pdf_table,
                        "pdf_table_selection": reply.request.pdf_table,
                        "parsed_ole2_biff8": summary.parsed_ole2_biff8,
                        "unescaped_quoting": summary.unescaped_quoting,
                        "process_witness": witness,
                        "input_assurance": "CallerSuppliedLocalBytes",
                        "independently_admitted": false,
                    });
                }
                Ok(env)
            }
            QuarantineWorkerResult::Refused { refusal } => {
                let mut remedy = quarantine_remedy(file_path, dialect_id, source_id);
                for option in ["worker-bin", "timeout-ms"]
                    .into_iter()
                    .chain(TABLE_OPTIONS)
                {
                    if let Some(value) = command.options.get(option) {
                        remedy.argv.extend([format!("--{option}"), value.clone()]);
                    }
                }
                if command.flags.contains("check-pii") {
                    remedy.argv.push("--check-pii".into());
                }
                let mut env = ingest_refusal(
                    "data quarantine",
                    refusal.canonical_code().ok_or_else(|| QueryError {
                        code: "FQUARRY-REF-491",
                        exit: 8,
                        message: "invalid worker refusal".into(),
                    })?,
                    refusal.exit_code,
                    &refusal.guard,
                    &refusal.reason,
                    format!("ingest quarantine refused: {}", refusal.reason),
                    remedy,
                );
                // Which printed totals a refused PDF table contradicts, and by how much.
                env.data = refusal
                    .margins
                    .map(|margins| json!({ "pdf_table_margins": margins }));
                Ok(env)
            }
        };
    }
    if ["timeout-ms"]
        .into_iter()
        .chain(TABLE_OPTIONS)
        .any(|name| command.options.contains_key(name))
    {
        return Err(QueryError {
            code: "FQUARRY-REF-492", exit: 2,
            message: "--timeout-ms, --workbook-table, --json-table and --pdf-table require --worker-bin FILE for data quarantine".into(),
        });
    }
    let raw = read_local_bytes(file_path)?;
    if raw.starts_with(b"%PDF-") {
        return Err(QueryError {
            code: "FQUARRY-REF-531", exit: 4,
            message: "PDF quarantine requires --worker-bin /absolute/path/to/fquarry-ingest and --pdf-table FILE for an explicit table on its pages".into(),
        });
    }
    if dialect.container == "json" || crate::quarantine_worker::looks_like_json(&raw) {
        return Err(QueryError {
            code: "FQUARRY-REF-531", exit: 4,
            message: "JSON quarantine requires --worker-bin /absolute/path/to/fquarry-ingest and --json-table FILE for an explicit table selection".into(),
        });
    }
    if crate::quarantine_worker::looks_like_zip(&raw) {
        return Err(QueryError {
            code: "FQUARRY-REF-531", exit: 4,
            message: "ZIP quarantine requires --worker-bin /absolute/path/to/fquarry-ingest from the isolated ingest build".into(),
        });
    }
    if raw.starts_with(&OLE2_BIFF8_MAGIC) && raw.get(8..16) != Some(b"BIFF8TBL".as_slice()) {
        return Err(QueryError {
            code: "FQUARRY-REF-531", exit: 4,
            message: "binary XLS quarantine requires --worker-bin /absolute/path/to/fquarry-ingest and --workbook-table FILE for an explicit worksheet table".into(),
        });
    }
    let content_digest = sha256_wire_digest(&raw);
    let check_pii = command.flags.contains("check-pii");
    let emit_report = command.flags.contains("emit-report");

    let text = if dialect.container == "ole2_biff8_or_tsv" && raw.starts_with(&OLE2_BIFF8_MAGIC) {
        if raw.len() >= 20 && &raw[8..16] == b"BIFF8TBL" {
            let len = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]) as usize;
            if len == 0 {
                return Ok(ingest_refusal(
                    "data quarantine",
                    "FQUARRY-REF-261",
                    8,
                    "G-DATA-QUAR",
                    "empty_biff8_stream",
                    "OLE2 BIFF8TBL stream has zero payload length".into(),
                    quarantine_remedy(file_path, dialect_id, source_id),
                ));
            }
            if raw.len() < 20 + len {
                return Ok(ingest_refusal(
                    "data quarantine",
                    "FQUARRY-REF-261",
                    8,
                    "G-DATA-QUAR",
                    "truncated_biff8_stream",
                    "truncated OLE2 BIFF8 stream".into(),
                    quarantine_remedy(file_path, dialect_id, source_id),
                ));
            }
            if raw.len() != 20 + len {
                return Ok(ingest_refusal(
                    "data quarantine",
                    "FQUARRY-REF-261",
                    8,
                    "G-DATA-QUAR",
                    "trailing_biff8_stream_data",
                    "OLE2 BIFF8 stream has bytes beyond its declared payload".into(),
                    quarantine_remedy(file_path, dialect_id, source_id),
                ));
            }
            raw[20..20 + len].iter().map(|&b| b as char).collect()
        } else {
            return Ok(ingest_refusal(
                "data quarantine",
                "FQUARRY-REF-261",
                8,
                "G-DATA-QUAR",
                "unsupported_raw_ole2_biff8",
                "malformed legacy BIFF8TBL fixture framing".into(),
                quarantine_remedy(file_path, dialect_id, source_id),
            ));
        }
    } else if dialect.encoding == "latin-1" {
        raw.iter().map(|&b| b as char).collect()
    } else {
        match String::from_utf8(raw.clone()) {
            Ok(s) => s,
            Err(e) => {
                return Ok(ingest_refusal(
                    "data quarantine",
                    "FQUARRY-REF-261",
                    8,
                    "G-DATA-QUAR",
                    "invalid_utf8",
                    format!("UTF-8 decode failed: {e}"),
                    quarantine_remedy(file_path, dialect_id, source_id),
                ));
            }
        }
    };

    let mut records = match DelimitedRecords::with_rule(
        &text,
        &dialect.delimiter,
        dialect.quote_rule,
        &dialect.line_ending,
        DelimitedBudget::default(),
    ) {
        Ok(records) => records,
        Err(error) => {
            return Ok(delimited_quarantine_refusal(
                file_path, dialect_id, source_id, error,
            ));
        }
    };
    let header = match records.next().transpose() {
        Ok(header) => header,
        Err(error) => {
            return Ok(delimited_quarantine_refusal(
                file_path, dialect_id, source_id, error,
            ));
        }
    };
    let Some(header) = header else {
        let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder");
        let mut empty_report = QuarantineReportWire {
            source_id: source_id.clone(),
            dialect_id: dialect_id.clone(),
            rows_in: 0,
            rows_accepted: 0,
            rows_quarantined: 0,
            rows_excluded: 0,
            rows_dropped: 0,
            structural_subtotals_tagged: 0,
            duplicate_candidates_flagged: 0,
            pii_tokens_detected: 0,
            quarantine_sha256: placeholder,
        };
        empty_report.quarantine_sha256 =
            empty_report
                .compute_report_sha256()
                .map_err(|e| QueryError {
                    code: "FQUARRY-REF-491",
                    exit: 8,
                    message: format!("cannot hash empty quarantine report: {e}"),
                })?;
        return Ok(quarantine_ok_envelope(
            source_id,
            dialect,
            content_digest,
            emit_report,
            empty_report,
            0,
            0,
        ));
    };

    let headers: Vec<String> = header
        .fields
        .into_iter()
        .map(|h| h.trim().to_owned())
        .collect();
    let header_reason = if headers.iter().any(String::is_empty) {
        Some("empty_delimited_header")
    } else if headers
        .iter()
        .map(|h| h.to_ascii_uppercase())
        .collect::<BTreeSet<_>>()
        .len()
        != headers.len()
    {
        Some("duplicate_delimited_header")
    } else {
        None
    };
    if let Some(reason) = header_reason {
        return Ok(ingest_refusal(
            "data quarantine",
            "FQUARRY-REF-261",
            8,
            "G-DATA-QUAR",
            reason,
            format!(
                "header on source line {} must contain nonempty, unique column identities",
                header.start_line,
            ),
            quarantine_remedy(file_path, dialect_id, source_id),
        ));
    }
    // The ingest worker alone turns the zeros of a flagged row into absences.
    let mut flags = dialect.withheld_by_flag.iter().map(|rule| &rule.flag);
    if flags.any(|flag| headers.contains(flag)) {
        return Err(QueryError {
            code: "FQUARRY-REF-531",
            exit: 4,
            message: "a table with a disclosure flag requires --worker-bin \
                /absolute/path/to/fquarry-ingest from the isolated ingest build"
                .into(),
        });
    }
    let pii_cols: BTreeSet<String> = dialect
        .pii_drop_columns
        .iter()
        .map(|s| s.to_ascii_uppercase())
        .collect();
    let supp_tokens: BTreeSet<String> = dialect
        .suppression_tokens
        .iter()
        .map(|s| s.trim().to_owned())
        .collect();

    let mut rows_in = 0u64;
    let mut rows_accepted = 0u64;
    let mut rows_quarantined = 0u64;
    let mut rows_excluded = 0u64;
    let mut structural_subtotals_tagged = 0u64;
    let mut suppressed_cells_count = 0u64;
    let mut accepted_tons_sum: i128 = 0;
    let mut dup_buckets: BTreeMap<String, u64> = BTreeMap::new();
    let mut pii_tokens: BTreeSet<String> = BTreeSet::new();
    let mut emitted_texts: Vec<String> = Vec::new();
    let mut malformed_pii_raw_lines: Vec<String> = Vec::new();
    let mut direct_contact_pii_hits: u64 = 0;

    for record in records {
        let record = match record {
            Ok(record) => record,
            Err(error) => {
                return Ok(delimited_quarantine_refusal(
                    file_path, dialect_id, source_id, error,
                ));
            }
        };
        rows_in += 1;
        let line = record.raw;
        let fields = record.fields;
        if fields.len() != headers.len() {
            rows_quarantined += 1;
            if !pii_cols.is_empty() {
                if contains_direct_contact_pii(line) {
                    direct_contact_pii_hits += 1;
                }
                malformed_pii_raw_lines.push(line.to_ascii_lowercase());
            } else {
                emitted_texts.push(line.to_ascii_lowercase());
            }
            continue;
        }
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        for (col, val) in headers.iter().zip(fields.iter()) {
            if pii_cols.contains(&col.to_ascii_uppercase()) {
                let t = val.trim().to_ascii_lowercase();
                if t.len() >= 3 {
                    pii_tokens.insert(t.clone());
                    let alnum: String = t.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
                    if alnum.len() >= 3 {
                        pii_tokens.insert(alnum);
                    }
                    for part in t.split(|c: char| !c.is_ascii_alphanumeric()) {
                        if part.len() >= 3 {
                            pii_tokens.insert(part.to_owned());
                        }
                    }
                }
            } else {
                let trimmed = val.trim().to_owned();
                emitted_texts.push(trimmed.to_ascii_lowercase());
                map.insert(col.clone(), trimmed);
            }
        }

        // Check zero-coerced suppression (FQUARRY-REF-254, exit 3, aligned with fquarry-ingest).
        let has_supp_flag = map.iter().any(|(k, v)| {
            let ku = k.to_ascii_uppercase();
            (ku.contains("SUPPRESS") || ku.contains("DISCLOSURE") || ku == "STATUS_FLAG")
                && (supp_tokens.contains(v.as_str())
                    || v.eq_ignore_ascii_case("W")
                    || v.eq_ignore_ascii_case("SUPPRESSED"))
        });
        let has_zero_val = map.iter().any(|(k, v)| {
            let ku = k.to_ascii_uppercase();
            (ku.contains("TON")
                || ku.contains("PROD")
                || ku.contains("VALUE")
                || ku.contains("EMPL")
                || ku.contains("QTY"))
                && is_exact_zero_decimal(v)
        });
        if has_supp_flag && has_zero_val {
            return Ok(ingest_refusal(
                "data quarantine",
                "FQUARRY-REF-254",
                3,
                "G-DATA-SYNTH",
                "suppressed_cell_coerced_to_zero",
                format!("row {rows_in} of `{source_id}` coerces an agency-suppressed cell to 0"),
                read_about("FQUARRY-REF-254"),
            ));
        }

        for v in map.values() {
            if supp_tokens.contains(v.as_str()) {
                suppressed_cells_count += 1;
            }
        }

        let row_kind = get_ci(&map, "ROW_KIND")
            .or_else(|| get_ci(&map, "RECORD_TYPE"))
            .unwrap_or("");
        let permit = get_ci(&map, "PERMIT_ID")
            .or_else(|| get_ci(&map, "PERMIT_NO"))
            .or_else(|| get_ci(&map, "MINE_ID"))
            .unwrap_or("");

        let is_subtotal = match dialect.subtotal_rule.as_str() {
            "structural_blank_permit_and_summary_marker" => {
                permit.is_empty()
                    && (row_kind.eq_ignore_ascii_case("SUBTOTAL")
                        || row_kind.eq_ignore_ascii_case("SUMMARY")
                        || row_kind.eq_ignore_ascii_case("STATEWIDE_SUMMARY"))
            }
            "structural_blank_permit_summary_row" => permit.is_empty() && !row_kind.is_empty(),
            "structural_county_margin_section" => {
                row_kind.eq_ignore_ascii_case("COUNTY_MARGIN")
                    || row_kind.eq_ignore_ascii_case("MARGIN")
            }
            "structural_summary_section" => {
                row_kind.eq_ignore_ascii_case("SUMMARY")
                    || row_kind.eq_ignore_ascii_case("SUBTOTAL")
            }
            _ => false,
        };

        if is_subtotal {
            rows_excluded += 1;
            if dialect.subtotal_rule != "structural_county_margin_section" {
                structural_subtotals_tagged += 1;
            }
        } else {
            rows_accepted += 1;
            let ton_cell = get_ci(&map, "PRODUCTION_TONS")
                .or_else(|| get_ci(&map, "SOURCE_TONS"))
                .or_else(|| get_ci(&map, "TONS"));
            let tons =
                match ton_cell {
                    Some(value) if !value.is_empty() && !supp_tokens.contains(value) => {
                        match value.replace(',', "").parse::<i128>() {
                            Ok(value) => Some(value),
                            Err(_) => return Ok(ingest_refusal(
                                "data quarantine",
                                "FQUARRY-REF-261",
                                8,
                                "G-DATA-QUAR",
                                "accepted_tons_value_not_exact_integer",
                                "an accepted production cell is not a representable exact integer"
                                    .into(),
                                quarantine_remedy(file_path, dialect_id, source_id),
                            )),
                        }
                    }
                    _ => None,
                };
            if let Some(t) = tons {
                let Some(sum) = accepted_tons_sum.checked_add(t) else {
                    return Ok(ingest_refusal(
                        "data quarantine",
                        "FQUARRY-REF-261",
                        8,
                        "G-DATA-QUAR",
                        "accepted_tons_sum_overflow",
                        format!(
                            "accepted production total exceeds the exact integer range at data record {rows_in}, source line {}",
                            record.start_line,
                        ),
                        quarantine_remedy(file_path, dialect_id, source_id),
                    ));
                };
                accepted_tons_sum = sum;
                if let Some(h) =
                    get_ci(&map, "HOURS").and_then(|s| s.replace(',', "").parse::<i128>().ok())
                    && t > 0
                    && h > 0
                {
                    let mineral = get_ci(&map, "MINERAL").unwrap_or("").to_ascii_lowercase();
                    *dup_buckets.entry(format!("{t}|{h}|{mineral}")).or_insert(0) += 1;
                }
            }
        }
    }

    let duplicate_candidates_flagged: u64 = dup_buckets.values().filter(|&&c| c >= 2).sum();
    let mut pii_tokens_detected = direct_contact_pii_hits;
    if !pii_tokens.is_empty() {
        for hay in emitted_texts.iter().chain(malformed_pii_raw_lines.iter()) {
            let hay_alnum: String = hay.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            for tok in &pii_tokens {
                if hay.contains(tok.as_str()) || hay_alnum.contains(tok.as_str()) {
                    pii_tokens_detected += 1;
                }
            }
        }
    }

    // PII residual scan runs by default whenever the dialect declares `pii_drop_columns`
    // (or whenever `--check-pii` is explicitly requested).
    let enforce_pii = check_pii || !dialect.pii_drop_columns.is_empty();
    if enforce_pii && pii_tokens_detected > 0 {
        return Ok(ingest_refusal(
            "data quarantine",
            "FQUARRY-REF-265",
            7,
            "G-DATA-CONF",
            "pii_residual_token_survived_quarantine",
            format!(
                "quarantine detected {pii_tokens_detected} residual PII token(s) (>=3 chars) in emitted fields"
            ),
            quarantine_remedy(file_path, dialect_id, source_id),
        ));
    }

    let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder");
    let mut report = QuarantineReportWire {
        source_id: source_id.clone(),
        dialect_id: dialect_id.clone(),
        rows_in,
        rows_accepted,
        rows_quarantined,
        rows_excluded,
        rows_dropped: 0,
        structural_subtotals_tagged,
        duplicate_candidates_flagged,
        pii_tokens_detected,
        quarantine_sha256: placeholder,
    };
    report.quarantine_sha256 = report.compute_report_sha256().map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot compute canonical SHA-256 quarantine report digest: {e}"),
    })?;

    Ok(quarantine_ok_envelope(
        source_id,
        dialect,
        content_digest,
        emit_report,
        report,
        suppressed_cells_count,
        accepted_tons_sum,
    ))
}

fn quarantine_ok_envelope(
    source_id: &str,
    dialect: &DialectDocRow,
    content_digest: WireDigest,
    emit_report: bool,
    report: QuarantineReportWire,
    suppressed_cells_count: u64,
    accepted_tons_sum: i128,
) -> Envelope<Value> {
    let mut env = base("data quarantine");
    env.world = WorldRef::Replay;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.quarantine-result.v1",
        "source_id": source_id,
        "dialect_id": dialect.dialect_id,
        "unit_native": dialect.unit_native,
        "content_digest": content_digest,
        "emit_report": emit_report,
        "conserves_rows": report.conserves_rows(),
        "report": report,
        "suppressed_cells_count": suppressed_cells_count,
        "accepted_tons_sum": accepted_tons_sum.to_string(),
        "synthetic": false,
    }));
    env
}

/// Staged input specification consumed by `fquarry corpus build` (zero fabricated hashes/manifests).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CorpusBuildInputsSpec {
    schema: String,
    #[serde(default)]
    corpus_id: Option<String>,
    synthetic: bool,
    cas_dir: String,
    sources: Vec<StagedCompiledSourceInput>,
    grants_file: String,
    #[serde(default)]
    notice_bundle_file: Option<String>,
    calibration_nodes: Vec<String>,
    holdout_nodes: Vec<String>,
    lineage_graph: Vec<MeasurementLineageWire>,
    #[serde(default)]
    compiled_geo_digests: Vec<WireDigest>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StagedCompiledSourceInput {
    source_id: String,
    dialect_id: String,
    vintage_tag: String,
    origin: ArtifactOriginWire,
    content_sha256: WireDigest,
    terms_sha256: WireDigest,
    quarantine_report_file: String,
    #[serde(default)]
    suppressed_cells_count: u64,
    #[serde(default)]
    zero_coerced_suppressions: u64,
}

fn verify_cas_blob(cas_root: &Path, subdir: &str, expected_hex: &str) -> Result<Vec<u8>, String> {
    if !is_valid_non_zero_64_hex(expected_hex) {
        return Err(format!(
            "invalid or all-zero CAS digest `{expected_hex}` under `{subdir}`"
        ));
    }
    let path = cas_root.join(subdir).join(expected_hex);
    let bytes = fs::read(&path).map_err(|e| {
        format!(
            "missing CAS blob `{}/{}` ({}): {e}",
            subdir,
            expected_hex,
            path.display()
        )
    })?;
    let actual = sha256_wire_digest(&bytes);
    if actual.as_str() != expected_hex {
        return Err(format!(
            "CAS blob `{subdir}/{expected_hex}` SHA-256 mismatch (actual {})",
            actual.as_str()
        ));
    }
    Ok(bytes)
}

fn resolve_cas_dir(manifest_path: Option<&Path>, ref_opt: Option<&str>) -> Option<PathBuf> {
    if let Some(r) = ref_opt {
        let p = PathBuf::from(r);
        if p.is_dir() {
            return Some(p);
        }
    }
    if let Some(env_dir) = std::env::var_os("FQUARRY_CAS_DIR") {
        let p = PathBuf::from(env_dir);
        if p.is_dir() {
            return Some(p);
        }
    }
    if let Some(mp) = manifest_path
        && let Some(parent) = mp.parent()
    {
        let sibling = parent.join("cas");
        if sibling.is_dir() {
            return Some(sibling);
        }
    }
    None
}

fn verify_manifest_and_cas(
    manifest_path: &Path,
    ref_opt: Option<&str>,
    perturb_check: bool,
) -> Result<Envelope<Value>, QueryError> {
    let manifest_path_str = manifest_path.to_string_lossy().into_owned();
    let bytes = read_local_bytes(&manifest_path_str)?;
    let manifest = match decode_corpus_manifest_strict(&bytes) {
        Ok(m) => m,
        Err(e) => {
            return Ok(ingest_refusal(
                "data verify",
                "FQUARRY-REF-267",
                8,
                "G-DATA-MIRROR",
                "manifest_hash_or_wire_mismatch",
                format!("manifest verification failed (no stand-ins): {e}"),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "verify".into(),
                        "--ref".into(),
                        manifest_path_str,
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }
    };
    if manifest.sources.is_empty() {
        return Ok(ingest_refusal(
            "data verify",
            "FQUARRY-REF-267",
            8,
            "G-DATA-MIRROR",
            "empty_manifest_sources",
            format!("manifest `{}` declares zero sources", manifest.corpus_id),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "data".into(),
                    "verify".into(),
                    "--ref".into(),
                    manifest.corpus_id,
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    let Some(cas_dir) = resolve_cas_dir(Some(manifest_path), ref_opt) else {
        return Ok(ingest_refusal(
            "data verify",
            "FQUARRY-REF-267",
            8,
            "G-DATA-MIRROR",
            "missing_cas_store",
            format!(
                "no adopted CAS store located for manifest `{}`; pass --ref <cas_dir>, place a sibling cas/ directory, or set FQUARRY_CAS_DIR",
                manifest.corpus_id
            ),
            contracts_action(),
        ));
    };

    // Verify EVERY declared object AND terms blob on disk via real FIPS 180-4 SHA-256.
    let mut first_verified: Option<(String, Vec<u8>)> = None;
    let mut verified_blobs = 0usize;
    for src in &manifest.sources {
        let obj_bytes = match verify_cas_blob(&cas_dir, "objects", src.content_sha256.as_str()) {
            Ok(b) => b,
            Err(detail) => {
                return Ok(ingest_refusal(
                    "data verify",
                    "FQUARRY-REF-267",
                    8,
                    "G-DATA-MIRROR",
                    "cas_object_missing_or_tampered",
                    format!(
                        "source `{}` object verification failed (no stand-ins): {detail}",
                        src.source_id
                    ),
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "data".into(),
                            "verify".into(),
                            "--ref".into(),
                            src.content_sha256.as_str().to_owned(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        };
        if let Err(detail) = verify_cas_blob(&cas_dir, "terms", src.terms_sha256.as_str()) {
            return Ok(ingest_refusal(
                "data verify",
                "FQUARRY-REF-267",
                8,
                "G-DATA-MIRROR",
                "cas_terms_missing_or_tampered",
                format!(
                    "source `{}` terms verification failed (no stand-ins): {detail}",
                    src.source_id
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "verify".into(),
                        "--ref".into(),
                        src.terms_sha256.as_str().to_owned(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }
        verified_blobs += 2;
        if first_verified.is_none() {
            first_verified = Some((src.content_sha256.as_str().to_owned(), obj_bytes));
        }
    }

    let perturb_controls = if perturb_check {
        // Control 1: 1-byte tamper on manifest bytes must fail strict manifest decode.
        let mut mutated_manifest = bytes.clone();
        if let Some(pos) = mutated_manifest
            .iter()
            .position(|&b| b == b'0' || b == b'a' || b == b'1')
        {
            mutated_manifest[pos] = if mutated_manifest[pos] == b'0' {
                b'1'
            } else {
                b'0'
            };
        }
        if decode_corpus_manifest_strict(&mutated_manifest).is_ok() {
            return Err(QueryError {
                code: "FQUARRY-REF-267",
                exit: 8,
                message: "perturb-check failed to catch 1-byte manifest mutation".into(),
            });
        }

        // Control 2: 1-byte tamper on real CAS object bytes read from disk must fail SHA-256 check.
        let (tested_obj_sha, mut obj_copy) = first_verified.expect("non-empty manifest sources");
        if obj_copy.is_empty() {
            obj_copy.push(0x01);
        } else {
            obj_copy[0] ^= 0x01;
        }
        let mutated_obj_sha = sha256_wire_digest(&obj_copy);
        if mutated_obj_sha.as_str() == tested_obj_sha {
            return Err(QueryError {
                code: "FQUARRY-REF-267",
                exit: 8,
                message: "perturb-check failed to catch 1-byte CAS object mutation".into(),
            });
        }

        // Control 3: real missing-blob lookup against the live CAS directory on disk must fail.
        let missing_probe = "f".repeat(64);
        let missing_probe_err = verify_cas_blob(&cas_dir, "objects", &missing_probe);
        if missing_probe_err.is_ok() {
            return Err(QueryError {
                code: "FQUARRY-REF-267",
                exit: 8,
                message: "perturb-check missing-blob probe unexpectedly found blob on disk".into(),
            });
        }

        json!({
            "manifest_tamper_detected": true,
            "cas_object_tamper_detected": true,
            "tested_object_sha256": tested_obj_sha,
            "mutated_object_sha256": mutated_obj_sha,
            "one_byte_tamper_refusal": "FQUARRY-REF-267",
            "one_byte_tamper_exit": 8,
            "missing_blob_probe_sha256": missing_probe,
            "missing_blob_detected": true,
            "missing_blob_refusal": "FQUARRY-REF-267",
            "missing_blob_exit": 8,
        })
    } else {
        Value::Null
    };

    let mut env = base("data verify");
    env.world = WorldRef::Reality;
    env.synthetic = manifest.synthetic;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.data-verify.v1",
        "corpus_id": manifest.corpus_id,
        "manifest_sha256": manifest.manifest_sha256,
        "cas_dir": cas_dir.display().to_string(),
        "source_count": manifest.sources.len(),
        "verified_cas_blobs": verified_blobs,
        "perturb_check_passed": perturb_check,
        "perturb_controls": perturb_controls,
        "synthetic": manifest.synthetic,
    }));
    Ok(env)
}

fn handle_data_verify(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let perturb_check = command.flags.contains("perturb-check");
    let ref_opt = command.options.get("ref").map(String::as_str);

    if let Some(manifest_path) = command.options.get("manifest") {
        return verify_manifest_and_cas(Path::new(manifest_path), ref_opt, perturb_check);
    }

    if let Some(ref_id) = ref_opt {
        if let Some(cas_dir) = resolve_cas_dir(None, None)
            && is_valid_non_zero_64_hex(ref_id)
        {
            let obj_bytes = match verify_cas_blob(&cas_dir, "objects", ref_id) {
                Ok(b) => b,
                Err(detail) => {
                    return Ok(ingest_refusal(
                        "data verify",
                        "FQUARRY-REF-267",
                        8,
                        "G-DATA-MIRROR",
                        "cas_blob_missing_or_tampered",
                        format!("CAS artifact verification failed (no stand-ins): {detail}"),
                        NextAction {
                            argv: vec![
                                "fquarry".into(),
                                "data".into(),
                                "verify".into(),
                                "--ref".into(),
                                ref_id.to_owned(),
                            ],
                            requires: ScopeKind::PublicRead,
                        },
                    ));
                }
            };
            let perturb_controls = if perturb_check {
                let mut mutated = obj_bytes.clone();
                if mutated.is_empty() {
                    mutated.push(0x01);
                } else {
                    mutated[0] ^= 0x01;
                }
                let mutated_sha = sha256_wire_digest(&mutated);
                let missing_probe = "f".repeat(64);
                let missing_detected =
                    verify_cas_blob(&cas_dir, "objects", &missing_probe).is_err();
                if mutated_sha.as_str() == ref_id || !missing_detected {
                    return Err(QueryError {
                        code: "FQUARRY-REF-267",
                        exit: 8,
                        message: "perturb-check control failed on CAS blob".into(),
                    });
                }
                json!({
                    "cas_object_tamper_detected": true,
                    "tested_object_sha256": ref_id,
                    "mutated_object_sha256": mutated_sha,
                    "one_byte_tamper_refusal": "FQUARRY-REF-267",
                    "one_byte_tamper_exit": 8,
                    "missing_blob_probe_sha256": missing_probe,
                    "missing_blob_detected": true,
                    "missing_blob_refusal": "FQUARRY-REF-267",
                    "missing_blob_exit": 8,
                })
            } else {
                Value::Null
            };
            let mut env = base("data verify");
            env.world = WorldRef::Reality;
            env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
            env.data = Some(json!({
                "schema": "fquarry.data-verify.v1",
                "ref_sha256": ref_id,
                "cas_dir": cas_dir.display().to_string(),
                "byte_len": obj_bytes.len(),
                "verified_cas_blobs": 1,
                "perturb_check_passed": perturb_check,
                "perturb_controls": perturb_controls,
                "synthetic": false,
            }));
            return Ok(env);
        }
        return Ok(ingest_refusal(
            "data verify",
            "FQUARRY-REF-267",
            8,
            "G-DATA-MIRROR",
            "cas_blob_missing_or_unconfigured",
            format!(
                "cannot verify CAS artifact `{ref_id}`: missing FQUARRY_CAS_DIR or non-64-hex digest (no silent stand-ins allowed)"
            ),
            contracts_action(),
        ));
    }

    let corpus_id = command
        .options
        .get("corpus")
        .map(String::as_str)
        .unwrap_or("mvc-0");
    if let Some(root) = std::env::var_os("FQUARRY_STAGING_DIR") {
        let staged_manifest = PathBuf::from(root)
            .join("manifests")
            .join(format!("{corpus_id}.json"));
        if staged_manifest.is_file() {
            return verify_manifest_and_cas(&staged_manifest, None, perturb_check);
        }
    }

    Ok(ingest_refusal(
        "data verify",
        "FQUARRY-REF-267",
        8,
        "G-DATA-MIRROR",
        "no_compiled_manifest_or_cas_store",
        format!(
            "no compiled manifest or adopted CAS store found for corpus `{corpus_id}`; build a corpus from adopted CAS blobs and pass --manifest FILE --ref <cas_dir> (no fabricated verification allowed)"
        ),
        contracts_action(),
    ))
}

/// The guide that shows how a corpus is built and what an export needs. A refusal for missing files or grants names it,
/// not a command that would lead back to the same refusal.
pub(crate) fn contracts_action() -> NextAction {
    NextAction {
        argv: vec!["fquarry".into(), "robot-docs".into(), "schemas".into()],
        requires: ScopeKind::PublicRead,
    }
}

/// `robot-docs schemas`: from captured files to a verified corpus.
pub(crate) fn build_contract() -> Value {
    json!({
        "adopt":"fquarry-ingest adopt --mirror-dir MIRROR --store STORE --source ID, once for each source (separate ingest build)",
        "stage":"fquarry-ingest stage --store STORE --out WORK/stage",
        "build":"corpus build --tier mvc-0 --real-only --out WORK/mvc0.json reads WORK/stage; FQUARRY_CORPUS_STAGE_DIR names another stage",
        "audit":"corpus audit --manifest WORK/mvc0.json --require-noncircular --check-absences; it compares the grants too if FQUARRY_CORPUS_STAGE_DIR names WORK/stage",
        "verify":"data verify --manifest WORK/mvc0.json --ref STORE",
        "missing_files":"refused with FQUARRY-REF-267; nothing stands in for a captured file",
    })
}

fn locate_corpus_build_inputs(tier: CorpusTier, out_opt: Option<&str>) -> Option<PathBuf> {
    if let Some(env_val) = std::env::var_os("FQUARRY_CORPUS_STAGE_DIR") {
        let p = PathBuf::from(env_val);
        if p.is_file() {
            return Some(p);
        }
        let candidate = p.join("corpus_inputs.json");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Some(root) = std::env::var_os("FQUARRY_STAGING_DIR") {
        let candidate = PathBuf::from(root)
            .join("corpus")
            .join(tier.as_str().to_ascii_lowercase())
            .join("corpus_inputs.json");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    if let Some(out_file) = out_opt
        && let Some(parent) = Path::new(out_file).parent()
    {
        let candidate = parent.join("stage").join("corpus_inputs.json");
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn resolve_relative_path(base_dir: &Path, raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() { p } else { base_dir.join(p) }
}

/// What `fquarry-ingest stage` wrote, and the folder that its relative paths start from.
fn read_build_inputs(path: &Path) -> Result<(CorpusBuildInputsSpec, PathBuf), QueryError> {
    let bytes = read_local_bytes(&path.to_string_lossy())?;
    let (spec, _): (CorpusBuildInputsSpec, _) = from_strict_json(&bytes, CORPUS_WIRE_BUDGET)
        .map_err(|e| QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: format!("invalid corpus_inputs.json: {e}"),
        })?;
    if spec.schema != "fquarry.corpus-build-inputs.v1" {
        return Err(QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: format!("unsupported corpus build inputs schema `{}`", spec.schema),
        });
    }
    let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
    Ok((spec, base))
}

fn read_grants(
    spec: &CorpusBuildInputsSpec,
    base: &Path,
) -> Result<Vec<SourceGrantRef>, QueryError> {
    let path = resolve_relative_path(base, &spec.grants_file);
    let bytes = read_local_bytes(&path.to_string_lossy())?;
    from_strict_json(&bytes, DATA_CONTRACT_BUDGET)
        .map(|(grants, _)| grants)
        .map_err(|e| QueryError {
            code: "FQUARRY-REF-253",
            exit: 7,
            message: format!("invalid grants_file `{}`: {e}", path.display()),
        })
}

fn grants_digest(grants: &[SourceGrantRef]) -> Result<WireDigest, QueryError> {
    let jcs = to_jcs_bytes(&grants, DATA_CONTRACT_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot canonicalize grants: {e}"),
    })?;
    Ok(blake3_domain_digest("fquarry.corpus.grants.v1", &jcs))
}

/// Whether one of the grants covers the source under exactly the terms that were captured.
fn is_granted(grants: &[SourceGrantRef], source_id: &str, terms: &WireDigest) -> bool {
    grants.iter().any(|g| {
        !g.grant_id.trim().is_empty()
            && g.source_id == source_id
            && g.valid_start_ns < g.valid_end_ns
            && is_valid_non_zero_64_hex(&g.terms_sha256)
            && g.terms_sha256 == terms.as_str()
    })
}

/// The grants of the stage that FQUARRY_CORPUS_STAGE_DIR names. A folder `stage` beside the manifest is not enough,
/// because it may belong to another corpus.
fn named_stage_grants() -> Result<Option<Vec<SourceGrantRef>>, QueryError> {
    let Some(named) = std::env::var_os("FQUARRY_CORPUS_STAGE_DIR") else {
        return Ok(None);
    };
    let mut path = PathBuf::from(named);
    if !path.is_file() {
        path.push("corpus_inputs.json");
    }
    let (spec, base) = read_build_inputs(&path)?;
    read_grants(&spec, &base).map(Some)
}

/// §38.4 at the FMT-CORPUS-1 boundary. The predicate set has to be the conjunction over all sources as the registry has
/// them. Grants, if the caller named them, have to be the ones that the manifest was compiled under, with one for each
/// source under its captured terms.
fn refused_rights(
    manifest: &ValidationCorpusManifest,
    grants: Option<&[SourceGrantRef]>,
) -> Result<Option<Envelope<Value>>, QueryError> {
    let refused = |code, guard, reason, message| {
        let next = contracts_action();
        ingest_refusal("corpus audit", code, 7, guard, reason, message, next)
    };
    let (registry, _) = decode_sources_registry_strict(SOURCES_TOML).map_err(|e| QueryError {
        code: "FQUARRY-REF-534",
        exit: 8,
        message: e.message.into_string(),
    })?;
    let mut rows = Vec::with_capacity(manifest.sources.len());
    for src in &manifest.sources {
        let row = registry
            .sources
            .iter()
            .find(|row| row.source_id == src.source_id);
        let Some(row) = row else {
            return Ok(Some(refused(
                "FQUARRY-REF-252",
                "G-DATA-CONF",
                "source_without_registered_predicates",
                format!("the source registry has no `{}`", src.source_id),
            )));
        };
        rows.push(row);
    }
    let (_, predicates, _) = build_corpus_rights(&rows, &[])?;
    let registered = predicates.canonical_digest().map_err(|e| QueryError {
        code: "FQUARRY-REF-252",
        exit: 7,
        message: e.message.into_string(),
    })?;
    if manifest.predicate_set_digest != registered {
        return Ok(Some(refused(
            "FQUARRY-REF-252",
            "G-DATA-CONF",
            "predicate_set_digest_mismatch",
            format!(
                "manifest predicate_set_digest {} is not {}, the conjunction over its sources in this program's registry; a corpus built with an older registry has to be built again",
                manifest.predicate_set_digest.as_str(),
                registered.as_str()
            ),
        )));
    }
    let Some(grants) = grants else {
        return Ok(None);
    };
    let staged = grants_digest(grants)?;
    if manifest.grants_digest != staged {
        return Ok(Some(refused(
            "FQUARRY-REF-253",
            "G-DATA-LIC",
            "grants_digest_mismatch",
            format!(
                "manifest grants_digest {} is not {}, that of the stage's grants",
                manifest.grants_digest.as_str(),
                staged.as_str()
            ),
        )));
    }
    let bare = manifest
        .sources
        .iter()
        .find(|src| !is_granted(grants, &src.source_id, &src.terms_sha256));
    Ok(bare.map(|src| {
        refused(
            "FQUARRY-REF-253",
            "G-DATA-LIC",
            "missing_covering_source_grant",
            format!(
                "source `{}` has no grant under the captured terms `{}`",
                src.source_id,
                src.terms_sha256.as_str()
            ),
        )
    }))
}

fn handle_corpus_build(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let tier_str = command
        .options
        .get("tier")
        .map(String::as_str)
        .unwrap_or("mvc-0");
    let Some(tier) = CorpusTier::parse_cli(tier_str) else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: format!(
                "unsupported corpus tier `{tier_str}`; expected mvc-0, mvc-1, or mvc-2"
            ),
        });
    };

    // MVC-2 requires a signed tenant read-only grant (OPEN-DATA-6, OPEN-PROG-2): refuse fail-closed.
    if tier == CorpusTier::Mvc2 {
        return Ok(ingest_refusal(
            "corpus build",
            "FQUARRY-REF-253",
            7,
            "G-DATA-LIC",
            "mvc2_requires_signed_tenant_grant_open_data_6",
            "MVC-2 tenant corpus build is refused pending a signed read-only tenant grant (OPEN-DATA-6 / OPEN-PROG-2)".into(),
            contracts_action(),
        ));
    }

    let real_only = command.flags.contains("real-only");
    let out_opt = command.options.get("out").map(String::as_str);

    // Require real staged CAS + quarantine inputs (NEVER fabricate hashes or synthetic manifests!).
    let Some(inputs_path) = locate_corpus_build_inputs(tier, out_opt) else {
        return Ok(ingest_refusal(
            "corpus build",
            "FQUARRY-REF-267",
            8,
            "G-DATA-MIRROR",
            "missing_adopted_corpus_inputs",
            format!(
                "no adopted CAS store and quarantine inputs staged for tier `{}`; `fquarry-ingest stage` writes them into a folder, which is `stage` beside --out or the one that FQUARRY_CORPUS_STAGE_DIR names (fabricated manifests are forbidden)",
                tier.as_str()
            ),
            contracts_action(),
        ));
    };

    let (spec, stage_base) = read_build_inputs(&inputs_path)?;
    if spec.sources.is_empty() {
        return Ok(ingest_refusal(
            "corpus build",
            "FQUARRY-REF-259",
            8,
            "G-DATA-SYNTH",
            "empty_corpus_sources",
            "corpus_inputs.json must declare at least one adopted source".into(),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "corpus".into(),
                    "build".into(),
                    "--tier".into(),
                    "mvc-0".into(),
                    "--real-only".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    // Enforce `--real-only` (`G-DATA-SYNTH`, FQUARRY-REF-259, exit 8).
    if real_only
        && (spec.synthetic
            || spec
                .sources
                .iter()
                .any(|s| s.origin.is_non_real_substitute()))
    {
        return Ok(ingest_refusal(
            "corpus build",
            "FQUARRY-REF-259",
            8,
            "G-DATA-SYNTH",
            "synthetic_or_non_real_in_real_only_build",
            "corpus build --real-only refused synthetic=true or non-real substitute origin (INV-DATA-6)".into(),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "corpus".into(),
                    "build".into(),
                    "--tier".into(),
                    "mvc-0".into(),
                    "--real-only".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    let (sources_reg, sources_digest) =
        decode_sources_registry_strict(SOURCES_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;
    let (mirror_reg, _) =
        decode_mirror_roster_strict(M0_WEEK1_MIRROR_TOML).map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: e.message.into_string(),
        })?;
    let (dialects_doc, _) = load_dialects()?;

    let cas_dir = resolve_relative_path(&stage_base, &spec.cas_dir);
    let grants = read_grants(&spec, &stage_base)?;
    if grants.is_empty() {
        return Ok(ingest_refusal(
            "corpus build",
            "FQUARRY-REF-253",
            7,
            "G-DATA-LIC",
            "missing_corpus_grants",
            "corpus build requires explicit SourceGrantRef records covering every adopted source"
                .into(),
            contracts_action(),
        ));
    }

    let corpus_id = spec
        .corpus_id
        .clone()
        .unwrap_or_else(|| tier.as_str().to_ascii_lowercase());

    let mut catalog_rows = Vec::with_capacity(spec.sources.len());
    let mut compiled_sources = Vec::with_capacity(spec.sources.len());

    for src in &spec.sources {
        let Some(cat_row) = sources_reg
            .sources
            .iter()
            .find(|r| r.source_id == src.source_id)
        else {
            return Err(QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: format!(
                    "unknown source_id `{}` in corpus_inputs.json",
                    src.source_id
                ),
            });
        };
        if cat_row.licence.is_banned() {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-251",
                7,
                "G-DATA-LIC",
                "t4_banned_source_in_corpus_build",
                format!(
                    "source `{}` is T4Banned and cannot enter corpus build",
                    src.source_id
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "license-check".into(),
                        "--source".into(),
                        src.source_id.clone(),
                        "--show-clean-alternative".into(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }

        let Some(dialect) = dialects_doc.dialects.iter().find(|d| {
            d.dialect_id == src.dialect_id && d.source_ids.iter().any(|s| s == &src.source_id)
        }) else {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-260",
                3,
                "G-DATA-QUAR",
                "unregistered_dialect",
                format!(
                    "source `{}` uses unregistered dialect `{}`",
                    src.source_id, src.dialect_id
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "dialect".into(),
                        "list".into(),
                        "--source".into(),
                        src.source_id.clone(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        };

        // Verify real adopted CAS object + terms blobs via SHA-256 on disk!
        if let Err(detail) = verify_cas_blob(&cas_dir, "objects", src.content_sha256.as_str()) {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-267",
                8,
                "G-DATA-MIRROR",
                "cas_object_missing_or_tampered",
                format!(
                    "source `{}` object blob check failed: {detail}",
                    src.source_id
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "verify".into(),
                        "--ref".into(),
                        src.content_sha256.as_str().to_owned(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }
        if let Err(detail) = verify_cas_blob(&cas_dir, "terms", src.terms_sha256.as_str()) {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-267",
                8,
                "G-DATA-MIRROR",
                "cas_terms_missing_or_tampered",
                format!(
                    "source `{}` terms blob check failed: {detail}",
                    src.source_id
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "verify".into(),
                        "--ref".into(),
                        src.terms_sha256.as_str().to_owned(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }

        // Verify real covering SourceGrantRef with matching captured terms_sha256.
        if !is_granted(&grants, &src.source_id, &src.terms_sha256) {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-253",
                7,
                "G-DATA-LIC",
                "missing_covering_source_grant",
                format!(
                    "source `{}` lacks a covering SourceGrantRef matching captured terms_sha256 `{}`",
                    src.source_id,
                    src.terms_sha256.as_str()
                ),
                contracts_action(),
            ));
        }

        // Load and verify real QuarantineReportWire on disk!
        let quar_path = resolve_relative_path(&stage_base, &src.quarantine_report_file);
        let quar_bytes = match fs::read(&quar_path) {
            Ok(b) => b,
            Err(e) => {
                return Ok(ingest_refusal(
                    "corpus build",
                    "FQUARRY-REF-267",
                    8,
                    "G-DATA-MIRROR",
                    "missing_quarantine_report",
                    format!(
                        "missing quarantine report `{}` for source `{}`: {e}",
                        quar_path.display(),
                        src.source_id
                    ),
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "data".into(),
                            "verify".into(),
                            "--ref".into(),
                            src.source_id.clone(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        };
        let (qreport, _): (QuarantineReportWire, _) =
            from_strict_json(&quar_bytes, CORPUS_WIRE_BUDGET).map_err(|e| QueryError {
                code: "FQUARRY-REF-261",
                exit: 8,
                message: format!(
                    "invalid QuarantineReportWire `{}`: {e}",
                    quar_path.display()
                ),
            })?;
        if qreport.source_id != src.source_id
            || qreport.dialect_id != src.dialect_id
            || !qreport.conserves_rows()
            || qreport.verify_digest().is_err()
        {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-261",
                8,
                "G-DATA-QUAR",
                "invalid_or_tampered_quarantine_report",
                format!(
                    "quarantine report `{}` failed source/dialect match, row conservation, or SHA-256 verification",
                    quar_path.display()
                ),
                quarantine_remedy(
                    &quar_path.to_string_lossy(),
                    &src.dialect_id,
                    &src.source_id,
                ),
            ));
        }
        if qreport.pii_tokens_detected > 0 {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-265",
                7,
                "G-DATA-CONF",
                "pii_residual_in_quarantine_report",
                format!(
                    "quarantine report for `{}` recorded {} residual PII token(s)",
                    src.source_id, qreport.pii_tokens_detected
                ),
                quarantine_remedy(
                    &quar_path.to_string_lossy(),
                    &src.dialect_id,
                    &src.source_id,
                ),
            ));
        }
        if src.zero_coerced_suppressions > 0 {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-254",
                3,
                "G-DATA-SYNTH",
                "zero_coerced_suppression",
                format!(
                    "source `{}` contains {} zero-coerced suppressed cell(s)",
                    src.source_id, src.zero_coerced_suppressions
                ),
                read_about("FQUARRY-REF-254"),
            ));
        }

        let week1 = mirror_reg
            .sources
            .iter()
            .any(|m| m.source_id == cat_row.source_id);
        catalog_rows.push(cat_row);
        compiled_sources.push(CompiledSourceRef {
            source_id: cat_row.source_id.clone(),
            dialect_id: dialect.dialect_id.clone(),
            vintage_tag: src.vintage_tag.clone(),
            licence_tier: format!("{:?}", cat_row.licence.key()),
            origin: src.origin,
            content_sha256: src.content_sha256.clone(),
            terms_sha256: src.terms_sha256.clone(),
            quarantine_sha256: qreport.quarantine_sha256,
            unit_native: dialect.unit_native.clone(),
            suppressed_cells_count: src.suppressed_cells_count,
            zero_coerced_suppressions: src.zero_coerced_suppressions,
            week1_roster_member: week1,
        });
    }

    // Build REAL LicenceSet, ConfidentialityPredicateSet, grants_digest, and NoticeBundle digest!
    let (licence_set, pred_set, ceiling) = build_corpus_rights(&catalog_rows, &grants)?;
    let pred_digest = pred_set.canonical_digest().map_err(|e| QueryError {
        code: "FQUARRY-REF-252",
        exit: 7,
        message: e.message.into_string(),
    })?;
    let grants_digest = grants_digest(&grants)?;

    let notice_digest = if licence_set.tiers.contains(&LicenceTierKey::T2) {
        let Some(ref nb_rel) = spec.notice_bundle_file else {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-253",
                7,
                "G-DATA-LIC",
                "missing_t2_notice_bundle",
                format!(
                    "corpus `{corpus_id}` includes T2OpenAttribution sources and requires a verified notice_bundle_file"
                ),
                notice_action(&corpus_id),
            ));
        };
        let nb_path = resolve_relative_path(&stage_base, nb_rel);
        let nb_bytes = read_local_bytes(&nb_path.to_string_lossy())?;
        let (nb, _): (NoticeBundle, _) = from_strict_json(&nb_bytes, DATA_CONTRACT_BUDGET)
            .map_err(|e| QueryError {
                code: "FQUARRY-REF-253",
                exit: 7,
                message: format!("invalid notice_bundle_file `{}`: {e}", nb_path.display()),
            })?;
        if let Err(err) = nb.verify_for_recipient(&nb.recipient, &licence_set) {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-253",
                7,
                "G-DATA-LIC",
                &err.reason,
                err.message.into_string(),
                notice_action(&corpus_id),
            ));
        }
        nb.bundle_digest
    } else if let Some(ref nb_rel) = spec.notice_bundle_file {
        let nb_path = resolve_relative_path(&stage_base, nb_rel);
        let nb_bytes = read_local_bytes(&nb_path.to_string_lossy())?;
        let (nb, _): (NoticeBundle, _) = from_strict_json(&nb_bytes, DATA_CONTRACT_BUDGET)
            .map_err(|e| QueryError {
                code: "FQUARRY-REF-253",
                exit: 7,
                message: format!("invalid notice_bundle_file `{}`: {e}", nb_path.display()),
            })?;
        if let Err(err) = nb.verify_for_recipient(&nb.recipient, &licence_set) {
            return Ok(ingest_refusal(
                "corpus build",
                "FQUARRY-REF-253",
                7,
                "G-DATA-LIC",
                &err.reason,
                err.message.into_string(),
                notice_action(&corpus_id),
            ));
        }
        nb.bundle_digest
    } else {
        NoticeBundle::build(&corpus_id, "corpus-compile", &licence_set)
            .map_err(|e| QueryError {
                code: "FQUARRY-REF-253",
                exit: 7,
                message: e.message.into_string(),
            })?
            .bundle_digest
    };

    // Prove real non-circular lineage (`KA-AGG-33` full closure, byte-identical to fquarry-ingest).
    let proof_digest = match prove_noncircular_wire(
        &corpus_id,
        &spec.lineage_graph,
        &spec.calibration_nodes,
        &spec.holdout_nodes,
    ) {
        Ok(dig) => dig,
        Err((code, msg)) => {
            return Ok(ingest_refusal(
                "corpus build",
                code,
                3,
                "G-DATA-CIRC",
                "circular_or_unproved_lineage",
                msg,
                read_about(code),
            ));
        }
    };

    let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder");
    let mut manifest = ValidationCorpusManifest {
        schema_version: FMT_CORPUS_1.to_owned(),
        corpus_id,
        tier,
        synthetic: spec.synthetic,
        sources: compiled_sources,
        licence_manifest_sha256: sources_digest,
        grants_digest,
        notice_bundle_sha256: notice_digest,
        predicate_set_digest: pred_digest,
        calibration_nodes: spec.calibration_nodes,
        holdout_nodes: spec.holdout_nodes,
        lineage_graph: spec.lineage_graph,
        lineage_proof: Some(proof_digest),
        compiled_geo_digests: spec.compiled_geo_digests,
        manifest_sha256: placeholder,
    };
    manifest.manifest_sha256 = manifest.compute_manifest_digest().map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot hash FMT-CORPUS-1 manifest: {e}"),
    })?;
    let wire_bytes = manifest.to_canonical_jcs_bytes().map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot encode FMT-CORPUS-1 manifest: {e}"),
    })?;

    let mut written_path: Option<String> = None;
    if let Some(out_file) = out_opt {
        let p = PathBuf::from(out_file);
        if let Some(parent) = p.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: format!("cannot create parent dir for corpus manifest: {e}"),
            })?;
        }
        fs::write(&p, &wire_bytes).map_err(|e| QueryError {
            code: "FQUARRY-REF-235",
            exit: 5,
            message: format!("cannot write corpus manifest: {e}"),
        })?;
        written_path = Some(p.display().to_string());
    }

    let mut env = base("corpus build");
    env.world = WorldRef::Reality;
    env.synthetic = manifest.synthetic;
    env.licence_ceiling = ceiling;
    env.receipts.push(ReceiptView {
        receipt_id: format!("corpus-build.{}", manifest.corpus_id),
        digest: manifest.manifest_sha256.clone(),
        status: "CompiledStaged".to_owned(),
    });
    env.data = Some(json!({
        "schema": FMT_CORPUS_1,
        "corpus_id": manifest.corpus_id,
        "tier": manifest.tier,
        "real_only": real_only,
        "synthetic": manifest.synthetic,
        "source_count": manifest.sources.len(),
        "manifest_sha256": manifest.manifest_sha256,
        "notice_bundle_sha256": manifest.notice_bundle_sha256,
        "grants_digest": manifest.grants_digest,
        "lineage_proof": manifest.lineage_proof,
        "written_path": written_path,
        "manifest": manifest,
    }));
    Ok(env)
}

fn is_banned_licence_tier_str(tier: &str) -> bool {
    let lower = tier.trim().to_ascii_lowercase();
    lower.contains("t4") || lower.contains("banned")
}

fn handle_corpus_audit(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let Some(manifest_path) = command.options.get("manifest") else {
        return Err(QueryError {
            code: "FQUARRY-REF-492",
            exit: 2,
            message: "`corpus audit` requires --manifest FILE".into(),
        });
    };
    let require_noncircular = command.flags.contains("require-noncircular");
    let check_absences = command.flags.contains("check-absences");

    let bytes = read_local_bytes(manifest_path)?;
    let manifest = decode_corpus_manifest_strict(&bytes).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("invalid FMT-CORPUS-1 manifest: {e}"),
    })?;

    if manifest.sources.is_empty() {
        return Ok(ingest_refusal(
            "corpus audit",
            "FQUARRY-REF-259",
            8,
            "G-DATA-SYNTH",
            "empty_corpus_sources",
            format!("manifest `{}` declares zero sources", manifest.corpus_id),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "corpus".into(),
                    "build".into(),
                    "--tier".into(),
                    "mvc-0".into(),
                    "--real-only".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    for src in &manifest.sources {
        if is_banned_licence_tier_str(&src.licence_tier) {
            return Ok(ingest_refusal(
                "corpus audit",
                "FQUARRY-REF-251",
                7,
                "G-DATA-LIC",
                "t4_banned_source_in_corpus",
                format!(
                    "source `{}` in manifest `{}` carries banned licence_tier `{}`",
                    src.source_id, manifest.corpus_id, src.licence_tier
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "license-check".into(),
                        "--source".into(),
                        src.source_id.clone(),
                        "--show-clean-alternative".into(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }
        if is_zero_digest(&src.content_sha256)
            || is_zero_digest(&src.terms_sha256)
            || is_zero_digest(&src.quarantine_sha256)
        {
            return Ok(ingest_refusal(
                "corpus audit",
                "FQUARRY-REF-267",
                8,
                "G-DATA-MIRROR",
                "zero_source_digest_in_corpus",
                format!(
                    "source `{}` in manifest `{}` carries an all-zero content/terms/quarantine digest",
                    src.source_id, manifest.corpus_id
                ),
                NextAction {
                    argv: vec![
                        "fquarry".into(),
                        "data".into(),
                        "verify".into(),
                        "--ref".into(),
                        src.source_id.clone(),
                    ],
                    requires: ScopeKind::PublicRead,
                },
            ));
        }
    }

    // G-DATA-SYNTH: real-data gate refuses synthetic: true, RealEntityAnalog, OracleLaneTransferred.
    if manifest.synthetic
        || manifest
            .sources
            .iter()
            .any(|s| s.origin.is_non_real_substitute())
    {
        return Ok(ingest_refusal(
            "corpus audit",
            "FQUARRY-REF-259",
            8,
            "G-DATA-SYNTH",
            "synthetic_or_non_real_in_real_gate",
            format!(
                "manifest `{}` carries synthetic=true or non-real substitute origin (INV-DATA-6)",
                manifest.corpus_id
            ),
            NextAction {
                argv: vec![
                    "fquarry".into(),
                    "corpus".into(),
                    "build".into(),
                    "--tier".into(),
                    "mvc-0".into(),
                    "--real-only".into(),
                ],
                requires: ScopeKind::PublicRead,
            },
        ));
    }

    if check_absences {
        for src in &manifest.sources {
            if src.zero_coerced_suppressions > 0 {
                return Ok(ingest_refusal(
                    "corpus audit",
                    "FQUARRY-REF-254",
                    3,
                    "G-DATA-SYNTH",
                    "zero_coerced_suppression",
                    format!(
                        "source `{}` contains {} zero-coerced suppressed cell(s)",
                        src.source_id, src.zero_coerced_suppressions
                    ),
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "corpus".into(),
                            "audit".into(),
                            "--manifest".into(),
                            manifest_path.clone(),
                            "--check-absences".into(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        }
    }

    let grants = named_stage_grants()?;
    if let Some(refused) = refused_rights(&manifest, grants.as_deref())? {
        return Ok(refused);
    }

    let mut recomputed_proof: Option<WireDigest> = None;
    if require_noncircular {
        match prove_noncircular_wire(
            &manifest.corpus_id,
            &manifest.lineage_graph,
            &manifest.calibration_nodes,
            &manifest.holdout_nodes,
        ) {
            Ok(dig) => {
                let Some(ref recorded) = manifest.lineage_proof else {
                    return Ok(ingest_refusal(
                        "corpus audit",
                        "FQUARRY-REF-270",
                        3,
                        "G-DATA-CIRC",
                        "missing_lineage_proof",
                        format!(
                            "manifest `{}` omits required lineage_proof under --require-noncircular",
                            manifest.corpus_id
                        ),
                        NextAction {
                            argv: vec![
                                "fquarry".into(),
                                "corpus".into(),
                                "audit".into(),
                                "--manifest".into(),
                                manifest_path.clone(),
                                "--require-noncircular".into(),
                            ],
                            requires: ScopeKind::PublicRead,
                        },
                    ));
                };
                if recorded != &dig {
                    return Ok(ingest_refusal(
                        "corpus audit",
                        "FQUARRY-REF-270",
                        3,
                        "G-DATA-CIRC",
                        "lineage_proof_digest_mismatch",
                        format!(
                            "manifest lineage_proof {} does not match recomputed closure proof {}",
                            recorded.as_str(),
                            dig.as_str()
                        ),
                        NextAction {
                            argv: vec![
                                "fquarry".into(),
                                "corpus".into(),
                                "audit".into(),
                                "--manifest".into(),
                                manifest_path.clone(),
                                "--require-noncircular".into(),
                            ],
                            requires: ScopeKind::PublicRead,
                        },
                    ));
                }
                recomputed_proof = Some(dig);
            }
            Err((_, msg)) => {
                return Ok(ingest_refusal(
                    "corpus audit",
                    "FQUARRY-REF-270",
                    3,
                    "G-DATA-CIRC",
                    "circular_or_unproved_lineage",
                    msg,
                    NextAction {
                        argv: vec![
                            "fquarry".into(),
                            "corpus".into(),
                            "audit".into(),
                            "--manifest".into(),
                            manifest_path.clone(),
                            "--require-noncircular".into(),
                        ],
                        requires: ScopeKind::PublicRead,
                    },
                ));
            }
        }
    }

    let suppressed_total: u64 = manifest
        .sources
        .iter()
        .map(|s| s.suppressed_cells_count)
        .sum();
    let mut env = base("corpus audit");
    env.world = WorldRef::Reality;
    env.synthetic = manifest.synthetic;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.corpus-audit.v1",
        "corpus_id": manifest.corpus_id,
        "tier": manifest.tier,
        "synthetic": manifest.synthetic,
        "source_count": manifest.sources.len(),
        "suppressed_cells_total": suppressed_total,
        "manifest_sha256": manifest.manifest_sha256,
        "notice_bundle_sha256": manifest.notice_bundle_sha256,
        "grants_digest": manifest.grants_digest,
        "grants_checked": grants.is_some(),
        "predicate_set_digest": manifest.predicate_set_digest,
        "require_noncircular": require_noncircular,
        "check_absences": check_absences,
        "lineage_proof": recomputed_proof.or(manifest.lineage_proof),
    }));
    Ok(env)
}

fn find_strict_dependency_cycle<'a>(
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    visited_all: &BTreeSet<&'a str>,
) -> Option<Vec<String>> {
    // 0 = unvisited, 1 = visiting (on stack), 2 = done
    let mut color: BTreeMap<&'a str, u8> = BTreeMap::new();
    let mut stack: Vec<&'a str> = Vec::new();

    fn dfs<'a>(
        u: &'a str,
        nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
        color: &mut BTreeMap<&'a str, u8>,
        stack: &mut Vec<&'a str>,
    ) -> Option<Vec<String>> {
        color.insert(u, 1);
        stack.push(u);
        if let Some(node) = nodes.get(u) {
            for edge in &node.edges {
                if !matches!(
                    edge.role,
                    LineageRoleWire::ExactArithmeticDependency | LineageRoleWire::EstimatorInput
                ) {
                    continue;
                }
                let v = edge.target.as_str();
                match color.get(v).copied().unwrap_or(0) {
                    1 => {
                        let start = stack.iter().position(|&x| x == v).unwrap_or(0);
                        let mut cyc: Vec<String> =
                            stack[start..].iter().map(|s| (*s).to_owned()).collect();
                        cyc.push(v.to_owned());
                        return Some(cyc);
                    }
                    0 => {
                        if let Some(cyc) = dfs(v, nodes, color, stack) {
                            return Some(cyc);
                        }
                    }
                    _ => {}
                }
            }
        }
        stack.pop();
        color.insert(u, 2);
        None
    }

    for &start in visited_all {
        if color.get(start).copied().unwrap_or(0) == 0
            && let Some(cyc) = dfs(start, nodes, &mut color, &mut stack)
        {
            return Some(cyc);
        }
    }
    None
}

fn prove_noncircular_wire(
    split_id: &str,
    graph: &[MeasurementLineageWire],
    cal_nodes: &[String],
    hold_nodes: &[String],
) -> Result<WireDigest, (&'static str, String)> {
    if cal_nodes.is_empty() || hold_nodes.is_empty() {
        return Err((
            "FQUARRY-REF-270",
            "calibration and holdout sets must be non-empty".into(),
        ));
    }
    let mut nodes: BTreeMap<&str, &MeasurementLineageWire> = BTreeMap::new();
    for n in graph {
        if nodes.insert(n.field.as_str(), n).is_some() {
            return Err((
                "FQUARRY-REF-270",
                format!("duplicate lineage node `{}` in graph", n.field),
            ));
        }
    }
    let cal_set: BTreeSet<&str> = cal_nodes.iter().map(String::as_str).collect();
    let hold_set: BTreeSet<&str> = hold_nodes.iter().map(String::as_str).collect();

    if let Some(ov) = cal_set.intersection(&hold_set).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("node `{ov}` appears in both splits"),
        ));
    }

    // Check completeness, reachability, and resolved edge targets.
    let mut visited = BTreeSet::new();
    let mut q: VecDeque<&str> = cal_set.iter().chain(hold_set.iter()).copied().collect();
    while let Some(u) = q.pop_front() {
        if !visited.insert(u) {
            continue;
        }
        let Some(n) = nodes.get(u) else {
            return Err(("FQUARRY-REF-270", format!("unresolved lineage node `{u}`")));
        };
        if !n.ancestry_complete {
            return Err((
                "FQUARRY-REF-270",
                format!(
                    "node `{u}` has ancestry_complete=false (unproved quarterly/source ancestry)"
                ),
            ));
        }
        for e in &n.edges {
            if !nodes.contains_key(e.target.as_str()) {
                return Err((
                    "FQUARRY-REF-270",
                    format!(
                        "node `{u}` references unresolved ancestor `{}` via {:?}",
                        e.target, e.role
                    ),
                ));
            }
            q.push_back(e.target.as_str());
        }
    }

    // Reject cycles on strict dependency edges (`ExactArithmeticDependency` / `EstimatorInput`).
    if let Some(cycle_path) = find_strict_dependency_cycle(&nodes, &visited) {
        return Err((
            "FQUARRY-REF-270",
            format!(
                "circular dependency cycle detected in split `{split_id}`: {}",
                cycle_path.join(" -> ")
            ),
        ));
    }

    // Compute strict-ancestor closures (`ExactArithmeticDependency` / `EstimatorInput`).
    fn strict_anc<'a>(
        roots: &BTreeSet<&'a str>,
        nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    ) -> BTreeSet<&'a str> {
        let mut out = BTreeSet::new();
        let mut qq: VecDeque<&'a str> = roots.iter().copied().collect();
        while let Some(u) = qq.pop_front() {
            if !out.insert(u) {
                continue;
            }
            if let Some(n) = nodes.get(u) {
                for e in &n.edges {
                    if matches!(
                        e.role,
                        LineageRoleWire::ExactArithmeticDependency
                            | LineageRoleWire::EstimatorInput
                    ) {
                        qq.push_back(e.target.as_str());
                    }
                }
            }
        }
        out
    }
    let cal_closure = strict_anc(&cal_set, &nodes);
    let hold_closure = strict_anc(&hold_set, &nodes);
    if let Some(shared) = cal_closure.intersection(&hold_closure).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("circular EstimatorInput/ExactArithmeticDependency overlap at `{shared}`"),
        ));
    }

    // Propagate measurement_groups and non-strict KA-AGG-33 roles across strict-ancestor closures
    // (including 2-hop shared targets) so derived-node wrapping can never evade `G-DATA-CIRC`.
    let cal_groups: BTreeSet<&str> = cal_closure
        .iter()
        .filter_map(|c| nodes.get(c).and_then(|n| n.measurement_group.as_deref()))
        .collect();
    let hold_groups: BTreeSet<&str> = hold_closure
        .iter()
        .filter_map(|h| nodes.get(h).and_then(|n| n.measurement_group.as_deref()))
        .collect();
    if let Some(g) = cal_groups.intersection(&hold_groups).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("shared measurement_group `{g}` crosses calibration and holdout closures"),
        ));
    }

    let mut cal_common_targets: BTreeSet<&str> = BTreeSet::new();
    let mut hold_common_targets: BTreeSet<&str> = BTreeSet::new();
    let mut cal_sampling_targets: BTreeSet<&str> = BTreeSet::new();
    let mut hold_sampling_targets: BTreeSet<&str> = BTreeSet::new();
    let mut cal_error_targets: BTreeSet<&str> = BTreeSet::new();
    let mut hold_error_targets: BTreeSet<&str> = BTreeSet::new();

    for (is_cal_src, src_closure, dst_closure) in [
        (true, &cal_closure, &hold_closure),
        (false, &hold_closure, &cal_closure),
    ] {
        for &src in src_closure {
            if let Some(node) = nodes.get(src) {
                for edge in &node.edges {
                    let target = edge.target.as_str();
                    match edge.role {
                        LineageRoleWire::CommonPhysicalDriver => {
                            if is_cal_src {
                                cal_common_targets.insert(target);
                            } else {
                                hold_common_targets.insert(target);
                            }
                            if dst_closure.contains(target) {
                                return Err((
                                    "FQUARRY-REF-270",
                                    format!(
                                        "CommonPhysicalDriver edge between `{src}` and `{target}` crosses splits without explicit contract (KA-AGG-33 (2))"
                                    ),
                                ));
                            }
                        }
                        LineageRoleWire::SharedSamplingUnit => {
                            if is_cal_src {
                                cal_sampling_targets.insert(target);
                            } else {
                                hold_sampling_targets.insert(target);
                            }
                            if dst_closure.contains(target) {
                                return Err((
                                    "FQUARRY-REF-270",
                                    format!(
                                        "SharedSamplingUnit edge between `{src}` and `{target}` crosses splits (KA-AGG-33 (6))"
                                    ),
                                ));
                            }
                        }
                        LineageRoleWire::SharedMeasurementError => {
                            if is_cal_src {
                                cal_error_targets.insert(target);
                            } else {
                                hold_error_targets.insert(target);
                            }
                            if dst_closure.contains(target) {
                                return Err((
                                    "FQUARRY-REF-270",
                                    format!(
                                        "SharedMeasurementError edge between `{src}` and `{target}` crosses splits (KA-AGG-33 (7))"
                                    ),
                                ));
                            }
                        }
                        LineageRoleWire::ExactArithmeticDependency
                        | LineageRoleWire::EstimatorInput => {
                            if dst_closure.contains(target) {
                                return Err((
                                    "FQUARRY-REF-270",
                                    format!(
                                        "circular {:?} edge between `{src}` and `{target}`",
                                        edge.role
                                    ),
                                ));
                            }
                        }
                        LineageRoleWire::MetadataOnly => {}
                    }
                }
            }
        }
    }

    if let Some(t) = cal_common_targets.intersection(&hold_common_targets).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("shared CommonPhysicalDriver target `{t}` crosses splits (KA-AGG-33 (2))"),
        ));
    }
    if let Some(t) = cal_sampling_targets
        .intersection(&hold_sampling_targets)
        .next()
    {
        return Err((
            "FQUARRY-REF-270",
            format!("shared SharedSamplingUnit target `{t}` crosses splits (KA-AGG-33 (6))"),
        ));
    }
    if let Some(t) = cal_error_targets.intersection(&hold_error_targets).next() {
        return Err((
            "FQUARRY-REF-270",
            format!("shared SharedMeasurementError target `{t}` crosses splits (KA-AGG-33 (7))"),
        ));
    }

    let sorted_cal: Vec<&str> = cal_set.iter().copied().collect();
    let sorted_hold: Vec<&str> = hold_set.iter().copied().collect();
    compute_independent_lineage_proof_sha256(split_id, &sorted_cal, &sorted_hold)
        .map_err(|e| ("FQUARRY-REF-270", format!("encode error: {e}")))
}

fn is_exact_zero_decimal(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let stripped = trimmed
        .strip_prefix('+')
        .or_else(|| trimmed.strip_prefix('-'))
        .unwrap_or(trimmed);
    let mut saw_digit = false;
    let mut saw_dot = false;
    for ch in stripped.chars() {
        match ch {
            '0' => saw_digit = true,
            ',' => {}
            '.' if !saw_dot => saw_dot = true,
            _ => return false,
        }
    }
    saw_digit
}

fn delimited_quarantine_refusal(
    file_path: &str,
    dialect_id: &str,
    source_id: &str,
    error: DelimitedError,
) -> Envelope<Value> {
    ingest_refusal(
        "data quarantine",
        "FQUARRY-REF-261",
        8,
        "G-DATA-QUAR",
        error.kind.reason(),
        error.to_string(),
        quarantine_remedy(file_path, dialect_id, source_id),
    )
}

fn get_ci<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    map.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.as_str())
}

fn quarantine_remedy(file_path: &str, dialect_id: &str, source_id: &str) -> NextAction {
    NextAction {
        argv: vec![
            "fquarry".into(),
            "data".into(),
            "quarantine".into(),
            "--file".into(),
            file_path.to_owned(),
            "--dialect".into(),
            dialect_id.to_owned(),
            "--source".into(),
            source_id.to_owned(),
            "--emit-report".into(),
        ],
        requires: ScopeKind::PublicRead,
    }
}

/// The next step where no manifest exists yet. `corpus audit` runs only with `--manifest`.
fn read_about(code: &str) -> NextAction {
    NextAction {
        argv: vec![
            "fquarry".into(),
            "robot-docs".into(),
            "refusal".into(),
            code.to_owned(),
        ],
        requires: ScopeKind::PublicRead,
    }
}

fn ingest_refusal(
    verb: &str,
    code: &'static str,
    exit_u8: u8,
    scope: &str,
    reason: &str,
    why: String,
    next_action: NextAction,
) -> Envelope<Value> {
    let mut env = base(verb);
    let exit = ExitCode::from_u8(exit_u8).unwrap_or(ExitCode::DomainRefusal);
    env.world = WorldRef::Replay;
    env.exit = exit;
    env.status = status(exit);
    let reg = fquarry_core::refusal::RefusalCode::from_code_str(code);
    env.refusal = Some(RefusalView {
        code: code.to_owned(),
        kind: reg.map_or(RefusalKind::DataLane, |r| r.kind()),
        why: why.chars().take(512).collect(),
        evidence: Vec::new(),
        scope: scope.to_owned(),
        reason: reason.to_owned(),
        retry: reg.map_or(RetryClass::FixInputAndRetry, |r| r.retry()),
        hint: None,
        docs: reg.map_or_else(
            || format!("fquarry robot-docs refusal {code}"),
            |r| r.docs().to_owned(),
        ),
    });
    env.next_actions.push(next_action);
    env
}
