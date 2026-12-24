//! `fquarry-ingest adopt`: takes one captured file over from the mirror, parses it and stores its
//! accepted rows (BD-019.07).
//!
//! Everything is read, checked and parsed before the first write, and the adoption record is written
//! last. A refusal therefore leaves the store as it was, and a stop in between leaves at most complete
//! files that no record names. The mirror is only read.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_mirror::{
    Digest as MirrorDigest, MirrorCas, MirrorError, MirrorReceipt, is_loopback_url,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::ArtifactOriginWire;
use fquarry_wire::corpus::pdf_table::PdfTableSelection;
use fquarry_wire::corpus::quarantine_worker::{
    JsonTableSelection, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerSummary,
    WorkbookSelection,
};
use fquarry_wire::corpus::table_rows::{
    ACCEPTED_ROWS_SCHEMA, ADOPTION_BUDGET, ADOPTION_SCHEMA, AcceptedColumn, AcceptedRow,
    AcceptedRowsHeader, AcceptedRowsWriter, AdoptionRecord, CellValue, MAX_ACCEPTED_ROWS_BYTES,
};
use fquarry_wire::exact::PosixNanos;
use serde::Serialize;

use crate::cas_adopt::{
    AdoptedBlobRecord, AdoptedCasStore, publish, store_refusal, validate_safe_source_id,
};
use crate::dialect::DialectRegistryFile;
use crate::worker::{AcceptedTable, DIALECTS_TOML, parse_checked};
use crate::{IngestError, sha256_wire_digest};

const DAY_SECONDS: i64 = 86_400;

/// What to take over. Workbooks, JSON answers and PDFs need the description of one table.
#[derive(Clone, Debug)]
pub struct AdoptRequest {
    pub mirror_dir: PathBuf,
    pub store: PathBuf,
    pub source_id: String,
    /// The receipt to use. Without it, the source's latest receipt is used.
    pub receipt: Option<WireDigest>,
    pub workbook: Option<WorkbookSelection>,
    pub json_table: Option<JsonTableSelection>,
    pub pdf_table: Option<PdfTableSelection>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Adopted {
    pub record: AdoptionRecord,
    /// The record's path inside the store.
    pub record_file: PathBuf,
    /// How many files this call had to write. Adopting the same receipt again writes none.
    pub files_written: u64,
}

/// What one mirror run captured, as it now stands in the store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Imported {
    /// SHA-256 of the run manifest.
    pub run_sha256: WireDigest,
    /// In the order of the run.
    pub imported: Vec<AdoptedBlobRecord>,
    /// The sources for which the run recorded a failure and has no file.
    pub without_file: Vec<String>,
}

/// Takes over the file and the terms of every capture of one mirror run, whether a dialect reads it or not
/// (BD-019.03). Without `run` it is the latest one. The mirror checks its whole chain of runs before the first
/// write, and every stored file is read back.
pub fn import_run(
    mirror_dir: &Path,
    store: &Path,
    run: Option<&WireDigest>,
) -> Result<Imported, IngestError> {
    refuse_store_inside_mirror(mirror_dir, store)?;
    let mirror = MirrorCas::new(mirror_dir);
    let runs = mirror.verify_runs().map_err(from_mirror)?.manifests;
    let (digest, manifest) = runs
        .iter()
        .rfind(|(digest, _)| run.is_none_or(|wanted| digest.to_hex() == wanted.as_str()))
        .ok_or_else(|| store_refusal("no_mirror_run", "the mirror has no such run"))?;
    let run_sha256 = WireDigest::parse_hex(&digest.to_hex())
        .map_err(|e| store_refusal("run_digest", e.message))?;

    let store = AdoptedCasStore::open(store)?;
    let (mut imported, mut without_file) = (Vec::new(), Vec::new());
    for row in &manifest.receipts {
        let receipt = mirror
            .load_mirror_receipt_by_digest(&row.source_id, &row.receipt)
            .map_err(from_mirror)?;
        let Some(snapshot) = receipt.admitted_snapshot() else {
            without_file.push(row.source_id.clone());
            continue;
        };
        let record =
            store.adopt_from_mirror(&mirror, &receipt, &utc_day(snapshot.retrieved_utc))?;
        store.read_verified(
            &record.source_id,
            &record.content_sha256,
            &record.terms_sha256,
        )?;
        imported.push(record);
    }
    Ok(Imported {
        run_sha256,
        imported,
        without_file,
    })
}

pub fn adopt(request: &AdoptRequest) -> Result<Adopted, IngestError> {
    validate_safe_source_id(&request.source_id)?;
    refuse_store_inside_mirror(&request.mirror_dir, &request.store)?;
    let mirror = MirrorCas::new(&request.mirror_dir);
    let (receipt, receipt_sha256) =
        select_receipt(&mirror, &request.source_id, request.receipt.as_ref())?;
    let Some(snapshot) = receipt.admitted_snapshot() else {
        return Err(store_refusal(
            "unavailable_mirror_receipt",
            format!(
                "receipt {} of `{}` says {:?}, so it has no file; name an earlier receipt with --receipt",
                receipt_sha256.as_str(),
                request.source_id,
                receipt.outcome
            ),
        ));
    };
    let read = |digest: [u8; 32]| {
        let digest = MirrorDigest(digest);
        mirror.read_verified(&MirrorCas::uri_for_digest(&digest), &digest)
    };
    if snapshot.cas_uri != MirrorCas::uri_for_digest(&MirrorDigest(snapshot.content_sha256)) {
        return Err(store_refusal(
            "receipt_address_mismatch",
            "the receipt's stored address is not that of its content",
        ));
    }
    let content = read(snapshot.content_sha256).map_err(from_mirror)?;
    let terms = read(snapshot.terms_sha256).map_err(from_mirror)?;

    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS_TOML)?;
    let agreement = registry.roster_agreement.as_ref();
    if let Some(group) = agreement.and_then(|known| known.not_tabular(&request.source_id)) {
        return Err(IngestError::new(
            "FQUARRY-REF-260",
            3,
            "G-DATA-QUAR",
            "not_tabular",
            format!(
                "`{}` holds no table ({}): {}",
                request.source_id,
                group.reason.as_str(),
                group.why
            ),
            "fquarry data dialect list",
        ));
    }
    let [dialect] = registry.list_for_source(Some(&request.source_id))[..] else {
        return Err(IngestError::new(
            "FQUARRY-REF-260",
            3,
            "G-DATA-QUAR",
            "no_dialect_for_source",
            format!(
                "no single dialect is registered for `{}`",
                request.source_id
            ),
            "fquarry data dialect list",
        ));
    };
    let parse_request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: request.source_id.clone(),
        dialect_id: dialect.dialect_id.clone(),
        content_sha256: sha256_wire_digest(&content),
        dialect_registry_sha256: sha256_wire_digest(DIALECTS_TOML.as_bytes()),
        check_pii: true,
        workbook: request.workbook.clone(),
        json_table: request.json_table.clone(),
        pdf_table: request.pdf_table.clone(),
    };
    parse_request
        .validate()
        .map_err(|e| store_refusal("invalid_table_selection", e.message))?;
    let (summary, table) = parse_checked(&registry, dialect, &parse_request, &content)?;
    let rows = encode_rows(&parse_request, &summary, table)?;

    let record = AdoptionRecord {
        schema: ADOPTION_SCHEMA.into(),
        receipt_sha256,
        retrieved_url: snapshot.retrieved_url.clone(),
        retrieved_at: PosixNanos(i128::from(snapshot.retrieved_utc) * 1_000_000_000),
        endpoint_status: receipt.endpoint_status().as_str().into(),
        origin: if is_loopback_url(&snapshot.retrieved_url) {
            ArtifactOriginWire::SyntheticFixture
        } else {
            ArtifactOriginWire::RealPublicCapture
        },
        vintage_tag: utc_day(snapshot.retrieved_utc),
        terms_sha256: sha256_wire_digest(&terms),
        rows_sha256: sha256_wire_digest(&rows),
        request: parse_request,
        summary,
    };
    let encoded = to_jcs_bytes(&record, ADOPTION_BUDGET)
        .map_err(|e| store_refusal("adoption_record_encoding", e.message))?;
    if AdoptionRecord::decode(&encoded).ok().as_ref() != Some(&record) {
        return Err(store_refusal(
            "adoption_record_encoding",
            "the adoption record does not pass the checks that main makes on it",
        ));
    }

    let record_file = Path::new("adoptions")
        .join(&record.request.source_id)
        .join(format!("{}.json", record.receipt_sha256.as_str()));
    let mut files_written = 0;
    for (path, bytes) in [
        (stored("objects", &record.request.content_sha256), &content),
        (stored("terms", &record.terms_sha256), &terms),
        (stored("rows", &record.rows_sha256), &rows),
        (record_file.clone(), &encoded),
    ] {
        files_written += u64::from(publish(&request.store.join(path), bytes)?);
    }
    Ok(Adopted {
        record,
        record_file,
        files_written,
    })
}

/// Where the store keeps a file of one kind: `objects`, `terms` or `rows`.
pub(crate) fn stored(kind: &str, digest: &WireDigest) -> PathBuf {
    Path::new(kind).join(digest.as_str())
}

/// The named receipt, or the latest one. Both are read from the mirror's archive by their digest, so a
/// changed copy of the latest receipt refuses.
fn select_receipt(
    mirror: &MirrorCas,
    source_id: &str,
    wanted: Option<&WireDigest>,
) -> Result<(MirrorReceipt, WireDigest), IngestError> {
    let digest = match wanted {
        Some(digest) => MirrorDigest::from_hex(digest.as_str()),
        None => mirror
            .load_mirror_receipt(source_id)
            .map_err(from_mirror)?
            .ok_or_else(|| {
                store_refusal(
                    "no_mirror_receipt",
                    format!("the mirror has no receipt for `{source_id}`"),
                )
            })?
            .receipt_digest(),
    }
    .map_err(from_mirror)?;
    let receipt = mirror
        .load_mirror_receipt_by_digest(source_id, &digest)
        .map_err(from_mirror)?;
    let digest = WireDigest::parse_hex(&digest.to_hex())
        .map_err(|e| store_refusal("receipt_digest", e.message))?;
    Ok((receipt, digest))
}

fn encode_rows(
    request: &QuarantineWorkerRequest,
    summary: &QuarantineWorkerSummary,
    (names, rows): AcceptedTable,
) -> Result<Vec<u8>, IngestError> {
    let encoding = |e: std::io::Error| store_refusal("row_encoding", e.to_string());
    let columns = names
        .into_iter()
        .map(|name| AcceptedColumn {
            unit_native: rows.iter().find_map(|row| match row.cells.get(&name) {
                Some(CellValue::Integer { unit_native, .. }) => Some(unit_native.clone()),
                _ => None,
            }),
            name,
        })
        .collect();
    let header = AcceptedRowsHeader {
        schema: ACCEPTED_ROWS_SCHEMA.into(),
        source_id: request.source_id.clone(),
        dialect_id: request.dialect_id.clone(),
        content_sha256: request.content_sha256.clone(),
        report_sha256: summary.report.quarantine_sha256.clone(),
        columns,
        rows: rows.len() as u64,
    };
    let names: Vec<String> = header.columns.iter().map(|c| c.name.clone()).collect();
    let mut writer = AcceptedRowsWriter::new(Vec::new(), header).map_err(encoding)?;
    for mut row in rows {
        let cells = names
            .iter()
            .map(|name| row.cells.remove(name))
            .collect::<Option<Vec<_>>>()
            .filter(|_| row.cells.is_empty())
            .ok_or_else(|| {
                store_refusal(
                    "row_columns",
                    format!("row {} does not have the table's columns", row.row_number),
                )
            })?;
        writer
            .push(&AcceptedRow {
                row_number: row.row_number,
                is_duplicate_candidate: row.is_duplicate_candidate,
                cells,
            })
            .map_err(encoding)?;
    }
    let bytes = writer.finish().map_err(encoding)?;
    if bytes.len() as u64 > MAX_ACCEPTED_ROWS_BYTES {
        return Err(store_refusal(
            "rows_too_large",
            format!("the accepted rows take {} bytes", bytes.len()),
        ));
    }
    Ok(bytes)
}

/// Only `fquarry-mirror` writes below the mirror's folder.
fn refuse_store_inside_mirror(mirror: &Path, store: &Path) -> Result<(), IngestError> {
    let unreadable = |e: std::io::Error| store_refusal("mirror_unreadable", e.to_string());
    let mirror = fs::canonicalize(mirror).map_err(unreadable)?;
    let store = std::path::absolute(store).map_err(unreadable)?;
    // The store may not exist yet, so look at the nearest folder above it that does.
    let existing = store.ancestors().find_map(|p| fs::canonicalize(p).ok());
    let dotted = store
        .components()
        .any(|part| part == std::path::Component::ParentDir);
    if dotted || existing.is_none_or(|path| path.starts_with(&mirror)) {
        return Err(store_refusal(
            "store_inside_mirror",
            "the store must be a folder outside the mirror, without `..` in its path",
        ));
    }
    Ok(())
}

fn from_mirror(error: MirrorError) -> IngestError {
    store_refusal("mirror_read_failed", error.to_string())
}

/// `YYYY-MM-DD` of a POSIX time in UTC.
fn utc_day(seconds: i64) -> String {
    // Days are counted from 0000-03-01, so that a leap day ends its year.
    let days = seconds.div_euclid(DAY_SECONDS) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::utc_day;

    #[test]
    fn capture_days_are_utc_calendar_days() {
        // The seconds are from `date -u -j -f %Y-%m-%dT%H:%M:%S`.
        for (seconds, day) in [
            (0, "1970-01-01"),
            (-1, "1969-12-31"),
            (951_782_399, "2000-02-28"),
            (951_782_400, "2000-02-29"),
            (951_868_800, "2000-03-01"),
            (1_798_761_599, "2026-12-31"),
            (1_798_761_600, "2027-01-01"),
            (4_107_542_400, "2100-03-01"),
        ] {
            assert_eq!(utc_day(seconds), day);
        }
    }
}
