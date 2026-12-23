//! Bounded, content-bound summaries from the isolated ingest worker (BD-019.03 / BD-011).
//! No row values, raw input, filesystem authority, or source-admission claims cross this DTO.

use super::{QuarantineReportWire, is_zero_digest};
use crate::canonical::{DecodeBudget, from_strict_json};
use crate::{WireDigest, WireError, WireErrorKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const QUARANTINE_WORKER_SCHEMA: &str = "fquarry.quarantine-worker.v1";
pub const MAX_WORKER_INPUT_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_WORKER_REPLY_BYTES: usize = 16 * 1024;
pub const WORKER_REPLY_BUDGET: DecodeBudget =
    DecodeBudget::new(MAX_WORKER_REPLY_BYTES, 32 * 1024, 12, 1024);
pub const MAX_WORKBOOK_SELECTION_BYTES: usize = 8 * 1024;
pub const WORKBOOK_SELECTION_BUDGET: DecodeBudget =
    DecodeBudget::new(MAX_WORKBOOK_SELECTION_BYTES, 16 * 1024, 6, 800);
pub const MAX_JSON_TABLE_SELECTION_BYTES: usize = 8 * 1024;
pub const JSON_TABLE_SELECTION_BUDGET: DecodeBudget =
    DecodeBudget::new(MAX_JSON_TABLE_SELECTION_BYTES, 16 * 1024, 6, 800);

/// Explicit native JSON scope. The pointer selects one response table; it does
/// not establish coverage of the rest of the document or of an entire service.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JsonTableSelection {
    pub pointer: String,
    pub shape: JsonTableShape,
    pub columns: Vec<JsonTableColumn>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsonTableShape {
    RecordArray,
    ArcgisFeatureSet,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JsonTableColumn {
    pub field: String,
    pub output_header: String,
}

impl JsonTableSelection {
    pub fn validate(&self) -> Result<(), WireError> {
        if (!self.pointer.is_empty() && !self.pointer.starts_with('/'))
            || self.pointer.len() > 1024
            || self.pointer.chars().any(char::is_control)
            || self.pointer.bytes().filter(|byte| *byte == b'/').count() > 64
            || self.columns.is_empty()
            || self.columns.len() > 256
        {
            return Err(invalid("invalid JSON table selection"));
        }
        // RFC 6901 permits only ~0 and ~1 escapes; URI fragments are not pointers.
        let mut pointer = self.pointer.bytes();
        while let Some(byte) = pointer.next() {
            if byte == b'~' && !matches!(pointer.next(), Some(b'0' | b'1')) {
                return Err(invalid("invalid JSON table pointer escape"));
            }
        }
        let mut fields = BTreeSet::new();
        let mut outputs = BTreeSet::new();
        for column in &self.columns {
            if column.field.is_empty()
                || column.field.len() > 512
                || column.field.trim() != column.field
                || column.field.chars().any(char::is_control)
                || !fields.insert(&column.field)
                || column.output_header.is_empty()
                || column.output_header.len() > 128
                || column.output_header.trim() != column.output_header
                || column.output_header.chars().any(char::is_control)
                || !outputs.insert(column.output_header.to_ascii_uppercase())
            {
                return Err(invalid(
                    "JSON table columns must have unique native and output field identities",
                ));
            }
        }
        crate::canonical::to_jcs_bytes(self, JSON_TABLE_SELECTION_BUDGET)?;
        Ok(())
    }
}

pub fn decode_json_table_selection(bytes: &[u8]) -> Result<JsonTableSelection, WireError> {
    let (selection, _): (JsonTableSelection, _) =
        from_strict_json(bytes, JSON_TABLE_SELECTION_BUDGET)?;
    selection.validate()?;
    Ok(selection)
}

/// Counts describe the exact selected response table before row disposition or
/// contact-field removal. The digest binds all original document bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JsonTableProvenance {
    pub document_sha256: WireDigest,
    pub selected_rows: u64,
    pub selected_columns: u64,
    pub null_cells: u64,
}

/// Caller-declared table scope. No sheet, year, header or column identity is guessed.
/// Row/column coordinates are the one-based positions in the original worksheet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkbookSelection {
    pub sheet: String,
    pub header_row: u32,
    pub first_data_row: u32,
    pub last_data_row: u32,
    pub columns: Vec<WorkbookColumn>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkbookColumn {
    pub column: String,
    pub expected_header: String,
    pub output_header: String,
}

impl WorkbookColumn {
    /// Canonical Excel column identity (A through XFD); no numeric/fuzzy aliases.
    pub fn column_index(&self) -> Option<u32> {
        if self.column.is_empty() || self.column.len() > 3 {
            return None;
        }
        let mut index = 0u32;
        for byte in self.column.bytes() {
            if !byte.is_ascii_uppercase() {
                return None;
            }
            index = index * 26 + u32::from(byte - b'A' + 1);
        }
        (index <= 16_384).then_some(index)
    }
}

impl WorkbookSelection {
    pub fn validate(&self) -> Result<(), WireError> {
        if self.sheet.is_empty()
            || self.sheet.chars().count() > 31
            || self
                .sheet
                .chars()
                .any(|c| c.is_control() || "[]:*?/\\".contains(c))
            || self.header_row == 0
            || self.header_row >= self.first_data_row
            || self.first_data_row > self.last_data_row
            || self.last_data_row > 1_048_576
            || self.columns.is_empty()
            || self.columns.len() > 256
        {
            return Err(invalid("invalid workbook table selection"));
        }
        let rows = self.last_data_row - self.first_data_row + 1;
        if rows > 250_000 || u64::from(rows) * self.columns.len() as u64 > 2_000_000 {
            return Err(invalid("workbook table selection exceeds cell budget"));
        }
        let mut previous = 0;
        let mut outputs = BTreeSet::new();
        for column in &self.columns {
            let index = column
                .column_index()
                .ok_or_else(|| invalid("invalid workbook column coordinate"))?;
            if index <= previous
                || column.expected_header.is_empty()
                || column.expected_header.len() > 512
                || column.expected_header.contains('\0')
                || column.output_header.is_empty()
                || column.output_header.len() > 128
                || column.output_header.trim() != column.output_header
                || column.output_header.chars().any(char::is_control)
                || !outputs.insert(column.output_header.to_ascii_uppercase())
            {
                return Err(invalid(
                    "workbook columns must have ordered coordinates and unique field identities",
                ));
            }
            previous = index;
        }
        let encoded = crate::canonical::to_jcs_bytes(self, WORKBOOK_SELECTION_BUDGET)?;
        if encoded.len() > MAX_WORKBOOK_SELECTION_BYTES {
            return Err(invalid("workbook table selection exceeds encoding budget"));
        }
        Ok(())
    }
}

pub fn decode_workbook_selection(bytes: &[u8]) -> Result<WorkbookSelection, WireError> {
    let (selection, _): (WorkbookSelection, _) =
        from_strict_json(bytes, WORKBOOK_SELECTION_BUDGET)?;
    selection.validate()?;
    Ok(selection)
}

/// Digests of the original archive and consumed worksheet/string parts. Scope is
/// the exact request selection, not an assertion of whole-workbook coverage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkbookProvenance {
    pub archive_sha256: WireDigest,
    pub worksheet_sha256: WireDigest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_strings_sha256: Option<WireDigest>,
    pub expanded_xml_bytes: u64,
    pub archive_entries: u64,
}

/// Native CFB v3 / BIFF8 extraction evidence for the exact requested worksheet.
/// Stream and worksheet hashes cover original bytes, before cell decoding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Biff8WorkbookProvenance {
    pub container_sha256: WireDigest,
    pub workbook_stream_sha256: WireDigest,
    pub worksheet_sha256: WireDigest,
    pub workbook_stream_bytes: u64,
    /// Physical 512-byte CFB sectors, excluding the 512-byte container header.
    pub container_sectors: u64,
    pub records_scanned: u64,
}

/// Identity supplied before dispatch. The registry digest is SHA-256 of the exact
/// embedded TOML bytes, separate from either closure's semantic registry hash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineWorkerRequest {
    pub schema: String,
    pub source_id: String,
    pub dialect_id: String,
    pub content_sha256: WireDigest,
    pub dialect_registry_sha256: WireDigest,
    pub check_pii: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workbook: Option<WorkbookSelection>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_table: Option<JsonTableSelection>,
}

impl QuarantineWorkerRequest {
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema != QUARANTINE_WORKER_SCHEMA
            || !identifier(&self.source_id)
            || !identifier(&self.dialect_id)
            || is_zero_digest(&self.content_sha256)
            || is_zero_digest(&self.dialect_registry_sha256)
        {
            return Err(invalid("invalid quarantine worker request identity"));
        }
        if self.workbook.is_some() && self.json_table.is_some() {
            return Err(invalid(
                "workbook and JSON table selections are mutually exclusive",
            ));
        }
        if let Some(selection) = &self.workbook {
            selection.validate()?;
        }
        if let Some(selection) = &self.json_table {
            selection.validate()?;
        }
        Ok(())
    }
}

/// Bounded extraction evidence. Raw member names and row values stay inside ingest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineZipWitness {
    pub archive_sha256: WireDigest,
    pub member_sha256: WireDigest,
    pub archive_bytes: u64,
    pub member_bytes: u64,
    pub archive_entries: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineWorkerSummary {
    pub report: QuarantineReportWire,
    pub suppressed_cells_count: u64,
    /// Canonical signed decimal, never a JSON floating-point number.
    pub accepted_tons_sum: String,
    pub parsed_ole2_biff8: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip_member: Option<QuarantineZipWitness>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workbook: Option<WorkbookProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biff8_workbook: Option<Biff8WorkbookProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_table: Option<JsonTableProvenance>,
}

/// Only fixed refusal identities cross the worker boundary. Source-bearing error
/// messages and suggested shell commands are deliberately absent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineWorkerRefusal {
    pub code: String,
    pub exit_code: u8,
    pub guard: String,
    pub reason: String,
}

impl QuarantineWorkerRefusal {
    pub fn canonical_code(&self) -> Option<&'static str> {
        match (self.code.as_str(), self.exit_code, self.guard.as_str()) {
            ("FQUARRY-REF-232", 8, "G-DATA-QUAR") => Some("FQUARRY-REF-232"),
            ("FQUARRY-REF-235", 5, "G-DATA-QUAR") => Some("FQUARRY-REF-235"),
            ("FQUARRY-REF-252", 7, "G-DATA-CONF") => Some("FQUARRY-REF-252"),
            ("FQUARRY-REF-254", 3, "G-DATA-SYNTH") => Some("FQUARRY-REF-254"),
            ("FQUARRY-REF-260", 3, "G-DATA-QUAR") => Some("FQUARRY-REF-260"),
            ("FQUARRY-REF-261", 8, "G-DATA-QUAR") => Some("FQUARRY-REF-261"),
            ("FQUARRY-REF-265", 7, "G-DATA-CONF") => Some("FQUARRY-REF-265"),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum QuarantineWorkerResult {
    /// Boxed because a summary is far larger than a refusal; the JSON is the same.
    Accepted {
        summary: Box<QuarantineWorkerSummary>,
    },
    Refused {
        refusal: QuarantineWorkerRefusal,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineWorkerReply {
    pub request: QuarantineWorkerRequest,
    pub result: QuarantineWorkerResult,
}

impl QuarantineWorkerReply {
    pub fn exit_code(&self) -> u8 {
        match &self.result {
            QuarantineWorkerResult::Accepted { .. } => 0,
            QuarantineWorkerResult::Refused { refusal } => refusal.exit_code,
        }
    }
}

/// Strictly validate a complete reply against the request and observed process exit.
/// Stale/swapped identities, contradictory counters and truncated replies refuse.
pub fn decode_worker_reply(
    bytes: &[u8],
    expected: &QuarantineWorkerRequest,
    process_exit: i32,
) -> Result<QuarantineWorkerReply, WireError> {
    expected.validate()?;
    let (reply, _): (QuarantineWorkerReply, _) = from_strict_json(bytes, WORKER_REPLY_BUDGET)?;
    if &reply.request != expected || process_exit != i32::from(reply.exit_code()) {
        return Err(invalid(
            "quarantine worker reply does not match dispatch identity or process exit",
        ));
    }
    match &reply.result {
        QuarantineWorkerResult::Accepted { summary } => {
            let report = &summary.report;
            let accounted = report
                .rows_accepted
                .checked_add(report.rows_quarantined)
                .and_then(|n| n.checked_add(report.rows_excluded));
            if report.source_id != expected.source_id
                || report.dialect_id != expected.dialect_id
                || report.rows_dropped != 0
                || accounted != Some(report.rows_in)
                || report.pii_tokens_detected != 0
                || report.structural_subtotals_tagged > report.rows_excluded
                || report.duplicate_candidates_flagged > report.rows_accepted
                || report.compute_report_sha256()? != report.quarantine_sha256
            {
                return Err(invalid("quarantine worker report integrity check failed"));
            }
            let total = summary
                .accepted_tons_sum
                .parse::<i128>()
                .map_err(|_| invalid("quarantine worker total is not an exact integer"))?;
            if total.to_string() != summary.accepted_tons_sum {
                return Err(invalid("quarantine worker total is not canonical"));
            }
            if let Some(zip) = &summary.zip_member
                && (zip.archive_sha256 != expected.content_sha256
                    || is_zero_digest(&zip.member_sha256)
                    || zip.archive_bytes == 0
                    || zip.archive_bytes > MAX_WORKER_INPUT_BYTES as u64
                    || zip.member_bytes > 128 * 1024 * 1024
                    || !(1..=1024).contains(&zip.archive_entries)
                    || summary.parsed_ole2_biff8)
            {
                return Err(invalid("quarantine worker ZIP provenance is invalid"));
            }
            if summary.parsed_ole2_biff8 != summary.biff8_workbook.is_some() {
                return Err(invalid(
                    "native BIFF8 parsing requires bound workbook provenance",
                ));
            }
            match (
                &expected.workbook,
                &summary.workbook,
                &summary.biff8_workbook,
            ) {
                (Some(selection), Some(workbook), None) => {
                    if workbook.archive_sha256 != expected.content_sha256
                        || is_zero_digest(&workbook.worksheet_sha256)
                        || workbook
                            .shared_strings_sha256
                            .as_ref()
                            .is_some_and(is_zero_digest)
                        || workbook.expanded_xml_bytes == 0
                        || workbook.expanded_xml_bytes > 128 * 1024 * 1024
                        || !(1..=1024).contains(&workbook.archive_entries)
                        || summary.zip_member.is_some()
                        || summary.parsed_ole2_biff8
                        || report.rows_in
                            != u64::from(selection.last_data_row - selection.first_data_row + 1)
                    {
                        return Err(invalid(
                            "quarantine worker workbook provenance or selected row count is invalid",
                        ));
                    }
                }
                (Some(selection), None, Some(workbook)) => {
                    if workbook.container_sha256 != expected.content_sha256
                        || is_zero_digest(&workbook.workbook_stream_sha256)
                        || is_zero_digest(&workbook.worksheet_sha256)
                        || !(1..=32 * 1024 * 1024).contains(&workbook.workbook_stream_bytes)
                        || !(1..=MAX_WORKER_INPUT_BYTES as u64 / 512 - 1)
                            .contains(&workbook.container_sectors)
                        || workbook.workbook_stream_bytes > workbook.container_sectors * 512
                        || !(1..=1_000_000).contains(&workbook.records_scanned)
                        || workbook.records_scanned > workbook.workbook_stream_bytes / 4
                        || selection.last_data_row > 65_536
                        || selection
                            .columns
                            .iter()
                            .any(|column| column.column_index().is_none_or(|index| index > 256))
                        || summary.zip_member.is_some()
                        || report.rows_in
                            != u64::from(selection.last_data_row - selection.first_data_row + 1)
                    {
                        return Err(invalid(
                            "quarantine worker BIFF8 provenance or selected row count is invalid",
                        ));
                    }
                }
                (None, None, None) => {}
                _ => {
                    return Err(invalid(
                        "quarantine worker workbook selection was not honored",
                    ));
                }
            }
            match (&expected.json_table, &summary.json_table) {
                (Some(selection), Some(table)) => {
                    let cells = table.selected_rows.checked_mul(table.selected_columns);
                    if table.document_sha256 != expected.content_sha256
                        || table.selected_rows != report.rows_in
                        || table.selected_rows > 250_000
                        || table.selected_columns != selection.columns.len() as u64
                        || cells.is_none_or(|count| count > 2_000_000 || table.null_cells > count)
                        || summary.zip_member.is_some()
                        || summary.workbook.is_some()
                        || summary.biff8_workbook.is_some()
                        || summary.parsed_ole2_biff8
                    {
                        return Err(invalid(
                            "quarantine worker JSON table provenance or selected counts are invalid",
                        ));
                    }
                }
                (None, None) => {}
                _ => {
                    return Err(invalid(
                        "quarantine worker JSON table selection was not honored",
                    ));
                }
            }
        }
        QuarantineWorkerResult::Refused { refusal } => {
            if refusal.canonical_code().is_none()
                || refusal.reason.is_empty()
                || refusal.reason.len() > 128
                || !refusal
                    .reason
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            {
                return Err(invalid("quarantine worker refusal identity is invalid"));
            }
        }
    }
    Ok(reply)
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn invalid(message: &str) -> WireError {
    WireError::new(WireErrorKind::EnvelopeContractViolation, message)
}
