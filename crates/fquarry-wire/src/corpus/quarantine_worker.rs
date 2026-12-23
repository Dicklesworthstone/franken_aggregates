//! Bounded, content-bound summaries from the isolated ingest worker (BD-019.03 / BD-011).
//! No row values, raw input, filesystem authority, or source-admission claims cross this DTO.

use super::pdf_table::{PdfMarginReport, PdfTableProvenance, PdfTableSelection};
use super::{QuarantineReportWire, is_zero_digest};
use crate::canonical::{DecodeBudget, from_strict_json};
use crate::{WireDigest, WireError, WireErrorKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const QUARANTINE_WORKER_SCHEMA: &str = "fquarry.quarantine-worker.v1";
pub const MAX_WORKER_INPUT_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_WORKER_REPLY_BYTES: usize = 64 * 1024;
pub const WORKER_REPLY_BUDGET: DecodeBudget =
    DecodeBudget::new(MAX_WORKER_REPLY_BYTES, 128 * 1024, 12, 4096);
/// Tables one repeated selection may find. A reply of this many still fits the reply budget.
pub const MAX_REPEATED_TABLES: usize = 300;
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
    /// A whole answer of the BLS public data API: its status, its messages and one or more series.
    BlsSeries,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeated_tables: Option<RepeatedTables>,
}

/// Several tables of one layout below each other (BD-019.05). The caller names every column and row
/// used here, and a row that fits no rule refuses.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepeatedTables {
    /// First row of the outer range, which ends at `last_data_row`. The first header in it must be
    /// at `header_row`, and every table must repeat that header exactly.
    pub first_row: u32,
    /// Output header of the column that every data row fills.
    pub key_column: String,
    /// Output header of the whole-number column that the subtotals add up.
    pub total_column: String,
    /// Output headers of columns that may go on below a data row, in rows that hold nothing else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub continued_columns: Vec<String>,
    /// If given, every data row also gets its table's title under this output header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_column: Option<String>,
    /// A subtotal is a row whose total is a formula. If none is required, a total that was typed in
    /// as a number cannot be told from data.
    pub subtotal_required: bool,
    /// A row below the range that prints the total of all tables.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grand_total_row: Option<u32>,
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

fn is_output_header(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name.trim() == name
        && !name.chars().any(char::is_control)
}

impl WorkbookSelection {
    /// First row that may hold data: `first_data_row`, or the start of the outer range.
    fn first_row(&self) -> u32 {
        self.repeated_tables
            .as_ref()
            .map_or(self.first_data_row, |repeated| repeated.first_row)
    }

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
        let rows = (self.last_data_row + 1).saturating_sub(self.first_row());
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
                || !is_output_header(&column.output_header)
                || !outputs.insert(column.output_header.to_ascii_uppercase())
            {
                return Err(invalid(
                    "workbook columns must have ordered coordinates and unique field identities",
                ));
            }
            previous = index;
        }
        if let Some(repeated) = &self.repeated_tables {
            let (key, total) = (&repeated.key_column, &repeated.total_column);
            let selected = |name: &String| {
                self.columns
                    .iter()
                    .any(|column| &column.output_header == name)
            };
            if !(1..=self.header_row).contains(&repeated.first_row)
                || self.first_data_row != self.header_row + 1
                || key == total
                || !selected(key)
                || !selected(total)
                || repeated
                    .continued_columns
                    .iter()
                    .any(|name| !selected(name) || name == key || name == total)
                || repeated.title_column.as_ref().is_some_and(|name| {
                    !is_output_header(name) || outputs.contains(&name.to_ascii_uppercase())
                })
                || repeated
                    .grand_total_row
                    .is_some_and(|row| row <= self.last_data_row || row > 1_048_576)
            {
                return Err(invalid("invalid repeated workbook table selection"));
            }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeated_tables: Option<RepeatedTablesReport>,
}

/// Every row of a repeated-table range by kind, and each table against its printed subtotal. Row
/// numbers are worksheet rows. Sums and printed values are canonical signed decimals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepeatedTablesReport {
    pub tables: Vec<TableSubtotal>,
    pub title_rows: u64,
    pub continued_rows: u64,
    pub blank_rows: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printed_grand_total: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableSubtotal {
    pub header_row: u32,
    pub data_rows: u64,
    pub row_sum: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtotal: Option<PrintedSubtotal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrintedSubtotal {
    pub row: u32,
    pub printed: String,
    /// `row_sum` less `printed`. A difference is reported and never repaired.
    pub difference: String,
    /// First and last row that the subtotal's formula adds up, if it is one `SUM` over the total
    /// column. It is read as evidence and never evaluated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub formula_rows: Option<(u32, u32)>,
}

fn canonical_integer(text: &str) -> Option<i128> {
    text.parse::<i128>()
        .ok()
        .filter(|value| value.to_string() == text)
}

impl RepeatedTablesReport {
    /// Whether the report fits its selection, its own arithmetic and the quarantine report's
    /// `rows_in`. The rows of all kinds must add up to the whole range.
    fn is_consistent(
        &self,
        selection: &WorkbookSelection,
        repeated: &RepeatedTables,
        rows_in: u64,
    ) -> bool {
        let last = selection.last_data_row;
        let (mut next, mut data_rows) = (repeated.first_row, 0u64);
        let mut counted = Some(self.tables.len() as u64);
        for kind in [self.title_rows, self.continued_rows, self.blank_rows] {
            counted = counted.and_then(|rows| rows.checked_add(kind));
        }
        for table in &self.tables {
            if !(next..=last).contains(&table.header_row) {
                return false;
            }
            next = table.header_row + 1;
            let Some(sum) = canonical_integer(&table.row_sum) else {
                return false;
            };
            if let Some(subtotal) = &table.subtotal {
                let difference = canonical_integer(&subtotal.printed)
                    .and_then(|printed| sum.checked_sub(printed));
                if !(next..=last).contains(&subtotal.row)
                    || u64::from(subtotal.row - next) < table.data_rows
                    || difference.is_none()
                    || difference != canonical_integer(&subtotal.difference)
                {
                    return false;
                }
                next = subtotal.row + 1;
                counted = counted.and_then(|rows| rows.checked_add(1));
            } else if repeated.subtotal_required {
                return false;
            }
            data_rows = data_rows.saturating_add(table.data_rows);
        }
        self.tables
            .first()
            .is_some_and(|table| table.header_row == selection.header_row)
            && self.tables.len() <= MAX_REPEATED_TABLES
            && data_rows == rows_in
            && counted.and_then(|rows| rows.checked_add(data_rows))
                == Some(u64::from(last - repeated.first_row + 1))
            && self.printed_grand_total.is_some() == repeated.grand_total_row.is_some()
            && self
                .printed_grand_total
                .iter()
                .all(|printed| canonical_integer(printed).is_some())
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_table: Option<PdfTableSelection>,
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
        let selections = [
            self.workbook.is_some(),
            self.json_table.is_some(),
            self.pdf_table.is_some(),
        ];
        if selections.into_iter().filter(|given| *given).count() > 1 {
            return Err(invalid(
                "workbook, JSON and PDF table selections are mutually exclusive",
            ));
        }
        if let Some(selection) = &self.workbook {
            selection.validate()?;
        }
        if let Some(selection) = &self.json_table {
            selection.validate()?;
        }
        if let Some(selection) = &self.pdf_table {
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

/// What reading a file under `quote_rule = "publisher_unescaped"` kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnescapedQuotingWitness {
    /// Cells, the header's included, whose text holds a quote the publisher did not escape.
    pub cells_with_inner_quotes: u64,
    /// SHA-256 of the file rebuilt from its decoded cells. It must equal the original's.
    pub rejoined_sha256: WireDigest,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_table: Option<PdfTableProvenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unescaped_quoting: Option<UnescapedQuotingWitness>,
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
    /// Only for `PDF_TOTALS_MISMATCH`: which printed totals the table contradicts, and by how much.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margins: Option<PdfMarginReport>,
}

/// The reason of a refusal whose table contradicts a total that its page prints.
pub const PDF_TOTALS_MISMATCH: &str = "pdf_totals_mismatch";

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
            if let Some(quoting) = &summary.unescaped_quoting {
                let original = summary
                    .zip_member
                    .as_ref()
                    .map_or(&expected.content_sha256, |zip| &zip.member_sha256);
                if &quoting.rejoined_sha256 != original {
                    return Err(invalid("decoded cells do not rebuild the original file"));
                }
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
                    let rows_match = match (&selection.repeated_tables, &workbook.repeated_tables) {
                        (Some(repeated), Some(found)) => {
                            found.is_consistent(selection, repeated, report.rows_in)
                        }
                        (None, None) => {
                            report.rows_in
                                == u64::from(selection.last_data_row - selection.first_data_row + 1)
                        }
                        _ => false,
                    };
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
                        || !rows_match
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
                        || selection.repeated_tables.is_some()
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
            match (&expected.pdf_table, &summary.pdf_table) {
                (Some(selection), Some(table)) => {
                    if !table.is_consistent(selection, &expected.content_sha256, report.rows_in)
                        || summary.zip_member.is_some()
                        || summary.workbook.is_some()
                        || summary.biff8_workbook.is_some()
                        || summary.json_table.is_some()
                        || summary.parsed_ole2_biff8
                    {
                        return Err(invalid(
                            "quarantine worker PDF table provenance, counts or totals are invalid",
                        ));
                    }
                }
                (None, None) => {}
                _ => {
                    return Err(invalid(
                        "quarantine worker PDF table selection was not honored",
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
            let honest = match (&expected.pdf_table, &refusal.margins) {
                (Some(selection), Some(margins)) => {
                    refusal.reason == PDF_TOTALS_MISMATCH
                        && margins.mismatches()
                        && margins.is_consistent(selection, None)
                }
                (_, margins) => margins.is_none() && refusal.reason != PDF_TOTALS_MISMATCH,
            };
            if !honest {
                return Err(invalid("quarantine worker totals report is invalid"));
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
