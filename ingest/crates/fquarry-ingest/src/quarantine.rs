//! `ImportQuarantineRegion`: row-conserving dialect quarantine, `Untrusted<Text>` isolation,
//! structural subtotal tagging, unadjudicated duplicate-candidate preservation, residual PII
//! token scanning, and honest typed absences (`BD-019.03`, `ADR-DATA-05`, `INV-DATA-4`, `INV-DATA-6`).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::delimited::{
    DelimitedBudget, DelimitedError, DelimitedRecord, DelimitedRecords, QuoteRule,
};
use fquarry_wire::corpus::pdf_table::{PdfExtractorPin, PdfTableProvenance, PdfTableSelection};
use fquarry_wire::corpus::quarantine_worker::{
    Biff8WorkbookProvenance, JsonTableProvenance, JsonTableSelection, UnescapedQuotingWitness,
    WorkbookProvenance, WorkbookSelection,
};
use fquarry_wire::corpus::table_rows::WithheldByFlag;
use fquarry_wire::corpus::{QuarantineReportWire, contains_direct_contact_pii, sha256_wire_digest};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::dialect::DialectRow;
use crate::{FQUARRY_REF_252, FQUARRY_REF_254, FQUARRY_REF_261, FQUARRY_REF_265, IngestError};

mod biff8;
mod json;
mod ole2;
mod pdf;
mod xlsx;
mod zip_container;

pub use fquarry_wire::corpus::table_rows::{AbsenceReason, CellValue, Untrusted};
pub use zip_container::{
    MAX_ZIP_ARCHIVE_BYTES, MAX_ZIP_ENTRIES, MAX_ZIP_MEMBER_BYTES, ZipMemberProvenance,
};

/// OLE2 / BIFF8 compound file header magic bytes (`VA DMM Production.xls`, E911–E914).
pub const OLE2_BIFF8_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// Disposition assigned to each input data row (sums strictly to `rows_in`, zero drops).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowDisposition {
    Accepted,
    Quarantined,
    ExcludedStructuralSubtotal,
    ExcludedCountyMargin,
}

/// Single parsed row preserved with row index, disposition, and typed cells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantinedRow {
    pub row_number: u64,
    pub disposition: RowDisposition,
    pub is_duplicate_candidate: bool,
    pub cells: BTreeMap<String, CellValue>,
}

/// Preserved multi-permit duplicate candidate group (never auto-collapsed, `X2 #3`, `ADR-DATA-05`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateCandidateGroup {
    pub signature: String,
    pub row_numbers: Vec<u64>,
    pub adjudicated: bool,
}

/// Complete output of `ImportQuarantineRegion::quarantine_bytes`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuarantineOutcome {
    pub report: QuarantineReportWire,
    pub headers: Vec<String>,
    pub accepted_rows: Vec<QuarantinedRow>,
    pub quarantined_rows: Vec<QuarantinedRow>,
    pub excluded_rows: Vec<QuarantinedRow>,
    pub duplicate_groups: Vec<DuplicateCandidateGroup>,
    pub suppressed_cells_count: u64,
    pub parsed_ole2_biff8: bool,
    /// Digests bind ZIP-derived rows to both the original archive and the selected member.
    /// This is extraction metadata, separate from the durable row-conservation report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zip_member: Option<ZipMemberProvenance>,
    /// Original workbook and consumed XML identities, scoped by the caller's table selection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workbook: Option<WorkbookProvenance>,
    /// Native CFB/BIFF8 identities; never supplied by synthetic BIFF8TBL framing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub biff8_workbook: Option<Biff8WorkbookProvenance>,
    /// Original JSON identity and counts for the explicitly selected response table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_table: Option<JsonTableProvenance>,
    /// Which extractor read the selected PDF table, what it left behind, and its printed totals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_table: Option<PdfTableProvenance>,
    /// Set when the dialect's `quote_rule` is `publisher_unescaped`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unescaped_quoting: Option<UnescapedQuotingWitness>,
}

/// Rebuilds a `publisher_unescaped` file from its decoded cells, in the file's own encoding.
struct Rejoined<'a> {
    text: &'a str,
    delimiter: char,
    latin1: bool,
    at: usize,
    cells_with_inner_quotes: u64,
    hasher: Sha256,
}

impl<'a> Rejoined<'a> {
    fn new(dialect: &DialectRow, text: &'a str) -> Option<Self> {
        if dialect.quote_rule != QuoteRule::PublisherUnescaped {
            return None;
        }
        Some(Self {
            text,
            delimiter: dialect.delimiter.chars().next()?,
            latin1: dialect.encoding == "latin-1",
            at: 0,
            cells_with_inner_quotes: 0,
            hasher: Sha256::new(),
        })
    }

    fn write(&mut self, text: &str) {
        if self.latin1 {
            // Latin-1 decoding made every byte one char below 256.
            let bytes: Vec<u8> = text.chars().map(|c| c as u8).collect();
            self.hasher.update(bytes);
        } else {
            self.hasher.update(text);
        }
    }

    fn add(&mut self, record: &DelimitedRecord<'_>) {
        let quoted = record.fields.iter().filter(|cell| cell.contains('"'));
        self.cells_with_inner_quotes += quoted.count() as u64;
        self.write(&self.text[self.at..record.byte_start]);
        self.write(&record.rejoined(self.delimiter));
        self.at = record.byte_end;
    }

    fn finish(mut self) -> UnescapedQuotingWitness {
        self.write(&self.text[self.at..]);
        let digest = hex::encode(self.hasher.finalize());
        UnescapedQuotingWitness {
            cells_with_inner_quotes: self.cells_with_inner_quotes,
            rejoined_sha256: WireDigest::parse_hex(&digest).expect("SHA-256 is 64 hex digits"),
        }
    }
}

/// Options controlling quarantine parsing and planted-control checks.
#[derive(Clone, Debug, Default)]
pub struct QuarantineOptions {
    /// Required for native XLS/XLSX: explicit sheet, rows and checked column identities.
    pub workbook: Option<WorkbookSelection>,
    /// Exact JSON pointer, row shape and exhaustive native field mapping.
    pub json_table: Option<JsonTableSelection>,
    /// Required for a PDF: the pages, the lines around the table, its columns and printed totals.
    pub pdf_table: Option<PdfTableSelection>,
    /// The program that reads PDFs, from the dialect registry.
    pub pdf_extractor: Option<PdfExtractorPin>,
    /// Expected header columns from a companion definition file (MSHA E725 allows divergence
    /// when `dialect.header_divergence_allowed == true`).
    pub definition_headers: Option<Vec<String>>,
    /// If true, checks whether any emitted row dropped silently (internal conservation fault control).
    pub simulate_one_row_drop_control: bool,
    /// When true, fails with `FQUARRY-REF-265` if any residual PII token (`>=3` chars) leaks.
    pub enforce_pii_residual_scan: bool,
}

/// Quarantine inbound file bytes under a strictly registered `DialectRow` (`INV-DATA-4`).
pub fn quarantine_bytes(
    source_id: &str,
    dialect: &DialectRow,
    raw: &[u8],
    opts: &QuarantineOptions,
) -> Result<QuarantineOutcome, IngestError> {
    let DecodedContainer {
        text,
        parsed_ole2_biff8,
        zip_member,
        workbook,
        biff8_workbook,
        json_table,
        pdf_table,
        numeric_raw_for_scan,
        normalized_pii_values,
        null_cells,
        units,
    } = decode_container_and_charset(dialect, raw, opts)?;

    let mut records = DelimitedRecords::with_rule(
        &text,
        &dialect.delimiter,
        dialect.quote_rule,
        &dialect.line_ending,
        DelimitedBudget::default(),
    )
    .map_err(|e| delimited_refusal(source_id, dialect, e))?;
    let mut rejoined = Rejoined::new(dialect, &text);

    let Some(header) = records
        .next()
        .transpose()
        .map_err(|e| delimited_refusal(source_id, dialect, e))?
    else {
        let report = finalize_report(source_id, &dialect.dialect_id, 0, 0, 0, 0, 0, 0, 0, 0)?;
        return Ok(QuarantineOutcome {
            report,
            headers: Vec::new(),
            accepted_rows: Vec::new(),
            quarantined_rows: Vec::new(),
            excluded_rows: Vec::new(),
            duplicate_groups: Vec::new(),
            suppressed_cells_count: 0,
            parsed_ole2_biff8,
            zip_member,
            workbook,
            biff8_workbook,
            json_table,
            pdf_table,
            unescaped_quoting: rejoined.map(Rejoined::finish),
        });
    };
    if let Some(rejoined) = &mut rejoined {
        rejoined.add(&header);
    }

    let raw_headers: Vec<String> = header
        .fields
        .into_iter()
        .map(|h| h.trim().to_owned())
        .collect();

    let header_reason = if raw_headers.iter().any(String::is_empty) {
        Some("empty_delimited_header")
    } else if raw_headers
        .iter()
        .map(|h| h.to_ascii_uppercase())
        .collect::<BTreeSet<_>>()
        .len()
        != raw_headers.len()
    {
        Some("duplicate_delimited_header")
    } else {
        None
    };
    if let Some(reason) = header_reason {
        return Err(IngestError::new(
            FQUARRY_REF_261,
            8,
            "G-DATA-QUAR",
            reason,
            format!(
                "header on source line {} must contain nonempty, unique column identities",
                header.start_line
            ),
            format!(
                "fquarry data quarantine --file <p> --dialect {} --source {source_id} --emit-report",
                dialect.dialect_id
            ),
        ));
    }

    // Check header divergence against companion definition file (E725: allowed on MSHA!).
    if let Some(def_headers) = &opts.definition_headers
        && !dialect.header_divergence_allowed
        && def_headers != &raw_headers
    {
        return Err(IngestError::new(
            FQUARRY_REF_261,
            8,
            "G-DATA-QUAR",
            "header_divergence_refused",
            format!(
                "source `{source_id}` dialect `{}` forbids header divergence from definition file",
                dialect.dialect_id
            ),
            format!(
                "fquarry data quarantine --file <p> --dialect {} --source {source_id} --emit-report",
                dialect.dialect_id
            ),
        ));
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
    let untrusted_cols: BTreeSet<String> = dialect
        .untrusted_text_columns
        .iter()
        .map(|s| s.to_ascii_uppercase())
        .collect();

    let kept_headers: Vec<String> = raw_headers
        .iter()
        .filter(|h| !pii_cols.contains(&h.to_ascii_uppercase()))
        .cloned()
        .collect();
    let header_indices: BTreeMap<&str, usize> = raw_headers
        .iter()
        .enumerate()
        .map(|(index, name)| (name.as_str(), index))
        .collect();

    let flag_rules = flag_rules_of(source_id, dialect, &header_indices)?;

    let mut rows_in: u64 = 0;
    let mut accepted_rows = Vec::new();
    let mut quarantined_rows = Vec::new();
    let mut excluded_rows = Vec::new();
    let mut structural_subtotals_tagged: u64 = 0;
    let mut suppressed_cells_count: u64 = 0;
    let mut pii_tokens_for_scan: BTreeSet<String> = BTreeSet::new();
    for value in &normalized_pii_values {
        extract_pii_tokens(value, &mut pii_tokens_for_scan);
    }
    let mut malformed_pii_raw_lines: Vec<String> = Vec::new();
    let mut numeric_raw_for_scan = numeric_raw_for_scan;
    let mut direct_contact_pii_hits: u64 = 0;

    for (idx, record) in records.enumerate() {
        let record = record.map_err(|e| delimited_refusal(source_id, dialect, e))?;
        if let Some(rejoined) = &mut rejoined {
            rejoined.add(&record);
        }
        rows_in += 1;
        let row_num = (idx as u64) + 1;
        let line = record.raw;
        let fields = record.fields;

        // Wrong column count: quarantine (never drop). On PII-bearing dialects, NEVER copy
        // unstripped raw lines into `_raw_line`: emit a redacted structural digest marker and
        // scan the raw malformed line for both direct contact PII and dropped-column PII tokens.
        if fields.len() != raw_headers.len() {
            let mut cells = BTreeMap::new();
            if !pii_cols.is_empty() {
                if contains_direct_contact_pii(line) {
                    direct_contact_pii_hits += 1;
                }
                malformed_pii_raw_lines.push(line.to_ascii_lowercase());
                let line_dig = sha256_wire_digest(line.as_bytes());
                cells.insert(
                    "_redacted_malformed_row".to_owned(),
                    CellValue::Text {
                        value: Untrusted::new(format!(
                            "redacted:pii_dialect:fields={}:expected={}:sha256={}",
                            fields.len(),
                            raw_headers.len(),
                            line_dig.as_str()
                        )),
                    },
                );
            } else {
                cells.insert(
                    "_raw_line".to_owned(),
                    CellValue::Text {
                        value: Untrusted::new(line.to_owned()),
                    },
                );
            }
            quarantined_rows.push(QuarantinedRow {
                row_number: row_num,
                disposition: RowDisposition::Quarantined,
                is_duplicate_candidate: false,
                cells,
            });
            continue;
        }

        // Collect raw PII tokens (>=3 chars) from dropped columns before dropping them.
        let mut raw_row_map: BTreeMap<String, String> = BTreeMap::new();
        for (col, val) in raw_headers.iter().zip(fields.iter()) {
            let col_upper = col.to_ascii_uppercase();
            if pii_cols.contains(&col_upper) {
                extract_pii_tokens(val, &mut pii_tokens_for_scan);
            } else {
                raw_row_map.insert(
                    col.clone(),
                    if json_table.is_some() {
                        val.clone()
                    } else {
                        val.trim().to_owned()
                    },
                );
            }
        }

        let not_given = figures_not_given(source_id, row_num, &flag_rules, &raw_row_map)?;

        // Check zero-coerced agency suppression (FQUARRY-REF-254, exit 3, INV-DATA-6).
        // A row with a suppression marker (e.g. SUPPRESSED=W/D/x or DISCLOSURE_CODE=N) paired
        // with numeric 0 in a value column is a zero-coercion violation, unless a rule of the
        // dialect makes that 0 an absence.
        if has_zero_coerced_suppression(&raw_row_map, &supp_tokens, &not_given) {
            return Err(IngestError::new(
                FQUARRY_REF_254,
                3,
                "G-DATA-SYNTH",
                "suppressed_cell_coerced_to_zero",
                format!(
                    "row {row_num} of source `{source_id}` coerces an agency-suppressed cell (W/x/D/N) to 0 (INV-DATA-6)"
                ),
                "fquarry corpus audit --manifest <path> --check-absences",
            ));
        }

        // Structural subtotal / county-margin classification (NEVER substring-matching "total"!).
        let disposition = classify_row_structurally(&dialect.subtotal_rule, &raw_row_map);
        if disposition == RowDisposition::ExcludedStructuralSubtotal {
            structural_subtotals_tagged += 1;
        }

        let mut typed_cells = BTreeMap::new();
        for (col, val) in &raw_row_map {
            let cell = if let Some(reason) = not_given.get(col.as_str()) {
                if *reason == AbsenceReason::AgencySuppressed {
                    suppressed_cells_count += 1;
                }
                CellValue::Absent {
                    raw_token: val.clone(),
                    reason: *reason,
                }
            } else if !val.is_empty() && flag_rules.iter().any(|rule| rule.flag == *col) {
                // The mark is data about the row, not a withheld cell.
                CellValue::Text {
                    value: Untrusted::new(val.clone()),
                }
            } else if null_cells.contains(&(row_num, header_indices[col.as_str()])) {
                CellValue::Absent {
                    // A PDF cell keeps the mark that is printed in it.
                    raw_token: if pdf_table.is_some() {
                        val.clone()
                    } else {
                        "null".into()
                    },
                    reason: AbsenceReason::NotObservable,
                }
            } else {
                parse_typed_cell(
                    col,
                    val,
                    units.get(col).unwrap_or(&dialect.unit_native),
                    &supp_tokens,
                    &untrusted_cols,
                    &mut suppressed_cells_count,
                )
            };
            // Preserve changed numeric spellings until all dropped-column tokens are known.
            // For example, 02025550101 must still match a dropped telephone with that spelling
            // after its retained cell becomes integer 2025550101. Copies are bounded by input.
            if !pii_cols.is_empty()
                && let CellValue::Integer { value, .. } = &cell
                && val != &value.to_string()
            {
                numeric_raw_for_scan.push(val.clone());
            }
            typed_cells.insert(col.clone(), cell);
        }

        let qrow = QuarantinedRow {
            row_number: row_num,
            disposition,
            is_duplicate_candidate: false,
            cells: typed_cells,
        };
        match disposition {
            RowDisposition::Accepted => accepted_rows.push(qrow),
            RowDisposition::Quarantined => quarantined_rows.push(qrow),
            RowDisposition::ExcludedStructuralSubtotal | RowDisposition::ExcludedCountyMargin => {
                excluded_rows.push(qrow)
            }
        }
    }

    // Planted negative control: simulate a 1-row drop to prove FQUARRY-REF-261 fires.
    let mut rows_dropped: u64 = 0;
    if opts.simulate_one_row_drop_control && !accepted_rows.is_empty() {
        accepted_rows.pop();
        rows_dropped = 1;
    }

    // Detect unadjudicated duplicate candidates across accepted rows (preserving ALL rows!).
    let duplicate_groups = mark_duplicate_candidates(&mut accepted_rows);
    let duplicate_candidates_flagged: u64 = duplicate_groups
        .iter()
        .map(|g| g.row_numbers.len() as u64)
        .sum();

    // Residual PII scan (>=3-char tokens from dropped columns checked against ALL emitted fields
    // AND any redacted malformed rows on PII-bearing dialects, plus direct contact PII hits).
    let mut pii_tokens_detected: u64 = direct_contact_pii_hits;
    if !pii_tokens_for_scan.is_empty() {
        for row in accepted_rows
            .iter()
            .chain(quarantined_rows.iter())
            .chain(excluded_rows.iter())
        {
            for val in row.cells.values() {
                // Numeric typing must not let a copied telephone number escape the residual
                // check or subsequently appear in an aggregate emitted by the worker.
                let hay = match val {
                    CellValue::Text { value } => value.as_untrusted().to_ascii_lowercase(),
                    CellValue::Integer { value, .. } => value.to_string(),
                    CellValue::Absent { raw_token, .. } => raw_token.to_ascii_lowercase(),
                    CellValue::Empty => continue,
                };
                let hay_digits: String =
                    hay.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
                for tok in &pii_tokens_for_scan {
                    if hay.contains(tok.as_str()) || hay_digits.contains(tok.as_str()) {
                        pii_tokens_detected += 1;
                    }
                }
            }
        }
        for raw_hay in malformed_pii_raw_lines
            .iter()
            .chain(numeric_raw_for_scan.iter())
        {
            let hay_digits: String = raw_hay
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect();
            for tok in &pii_tokens_for_scan {
                if raw_hay.contains(tok.as_str()) || hay_digits.contains(tok.as_str()) {
                    pii_tokens_detected += 1;
                }
            }
        }
    }

    // PII residual scan is enforced by default whenever the dialect declares `pii_drop_columns`
    // (or whenever explicitly requested via `opts.enforce_pii_residual_scan`).
    let enforce_pii = opts.enforce_pii_residual_scan || !dialect.pii_drop_columns.is_empty();
    if pii_tokens_detected > 0 && enforce_pii {
        return Err(IngestError::new(
            FQUARRY_REF_265,
            7,
            "G-DATA-CONF",
            "pii_residual_token_survived_quarantine",
            format!(
                "source `{source_id}` leaked {pii_tokens_detected} residual PII token(s) (>=3 chars) into emitted fields after column drop"
            ),
            format!(
                "fquarry data quarantine --file <p> --dialect {} --source {source_id} --emit-report",
                dialect.dialect_id
            ),
        ));
    }

    let report = finalize_report(
        source_id,
        &dialect.dialect_id,
        rows_in,
        accepted_rows.len() as u64,
        quarantined_rows.len() as u64,
        excluded_rows.len() as u64,
        rows_dropped,
        structural_subtotals_tagged,
        duplicate_candidates_flagged,
        pii_tokens_detected,
    )?;

    Ok(QuarantineOutcome {
        report,
        headers: kept_headers,
        accepted_rows,
        quarantined_rows,
        excluded_rows,
        duplicate_groups,
        suppressed_cells_count,
        parsed_ole2_biff8,
        zip_member,
        workbook,
        biff8_workbook,
        json_table,
        pdf_table,
        unescaped_quoting: rejoined.map(Rejoined::finish),
    })
}

/// Refuse attempts to reconstruct an agency-suppressed cell (`W`/`x`/`D`/`N`) from complementary
/// margins (`FQUARRY-REF-252`, exit 7, App. F.3 item 3).
pub fn check_no_suppression_margin_reconstruction(
    source_id: &str,
    total_cells_in_margin: usize,
    suppressed_cells_in_margin: usize,
    publishes_margin_total: bool,
) -> Result<(), IngestError> {
    if publishes_margin_total && suppressed_cells_in_margin == 1 && total_cells_in_margin >= 2 {
        return Err(IngestError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "suppressed_cell_margin_reconstruction",
            format!(
                "source `{source_id}` publishes a complementary margin alongside exactly 1 suppressed cell, permitting exact reconstruction"
            ),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
        ));
    }
    Ok(())
}

struct DecodedContainer {
    text: String,
    parsed_ole2_biff8: bool,
    zip_member: Option<ZipMemberProvenance>,
    workbook: Option<WorkbookProvenance>,
    biff8_workbook: Option<Biff8WorkbookProvenance>,
    json_table: Option<JsonTableProvenance>,
    pdf_table: Option<PdfTableProvenance>,
    numeric_raw_for_scan: Vec<String>,
    normalized_pii_values: Vec<String>,
    /// Data row, from 1, and column of every cell that has no value.
    null_cells: BTreeSet<(u64, usize)>,
    /// Units of single columns that differ from the dialect's, by header.
    units: BTreeMap<String, String>,
}

impl DecodedContainer {
    fn of_text(text: String) -> Self {
        Self {
            text,
            parsed_ole2_biff8: false,
            zip_member: None,
            workbook: None,
            biff8_workbook: None,
            json_table: None,
            pdf_table: None,
            numeric_raw_for_scan: Vec::new(),
            normalized_pii_values: Vec::new(),
            null_cells: BTreeSet::new(),
            units: BTreeMap::new(),
        }
    }
}

fn decode_container_and_charset(
    dialect: &DialectRow,
    raw: &[u8],
    opts: &QuarantineOptions,
) -> Result<DecodedContainer, IngestError> {
    let selections = [
        opts.workbook.is_some(),
        opts.json_table.is_some(),
        opts.pdf_table.is_some(),
    ];
    if selections.into_iter().filter(|given| *given).count() > 1 {
        return Err(json::refusal("conflicting_native_table_selections"));
    }
    if let Some(selection) = &opts.pdf_table {
        let decoded = pdf::decode_table(raw, selection, dialect, opts.pdf_extractor.as_ref())?;
        return Ok(DecodedContainer {
            pdf_table: Some(decoded.provenance),
            null_cells: decoded.no_figure_cells,
            units: decoded.units,
            ..DecodedContainer::of_text(decoded.text)
        });
    }
    if pdf::looks_like_pdf(raw) {
        return Err(pdf::refusal("missing_pdf_table_selection"));
    }
    if let Some(selection) = &opts.json_table {
        let decoded = json::decode_table(raw, selection, dialect)?;
        return Ok(DecodedContainer {
            json_table: Some(decoded.provenance),
            numeric_raw_for_scan: decoded.numeric_raw_for_scan,
            normalized_pii_values: decoded.normalized_pii_values,
            null_cells: decoded.null_cells,
            ..DecodedContainer::of_text(decoded.text)
        });
    }
    if json::looks_like_json(raw) || dialect.container == "json" {
        return Err(json::refusal("missing_json_table_selection"));
    }
    if let Some(selection) = &opts.workbook {
        if dialect.container == "ole2_biff8_or_tsv" && raw.starts_with(&OLE2_BIFF8_MAGIC) {
            let decoded = biff8::decode_table(raw, selection, dialect)?;
            return Ok(DecodedContainer {
                parsed_ole2_biff8: true,
                biff8_workbook: Some(decoded.provenance),
                ..DecodedContainer::of_text(decoded.text)
            });
        }
        if dialect.container != "xlsx_or_csv" || !zip_container::looks_like_zip(raw) {
            return Err(IngestError::new(
                FQUARRY_REF_261,
                8,
                "G-DATA-QUAR",
                "workbook_selection_requires_xlsx",
                "A workbook table selection requires native XLS/XLSX bytes and its registered workbook dialect",
                "fquarry data dialect list",
            ));
        }
        let decoded = xlsx::decode_table(raw, selection, dialect)?;
        return Ok(DecodedContainer {
            workbook: Some(decoded.provenance),
            numeric_raw_for_scan: decoded.numeric_raw_for_scan,
            normalized_pii_values: decoded.normalized_pii_values,
            ..DecodedContainer::of_text(decoded.text)
        });
    }
    if zip_container::looks_like_zip(raw) {
        if dialect.container == "xlsx_or_csv" {
            return Err(IngestError::new(
                FQUARRY_REF_261,
                8,
                "G-DATA-QUAR",
                "missing_workbook_table_selection",
                "XLSX input requires an explicit worksheet, header, row range and column mapping",
                "fquarry data quarantine --file <p> --workbook-table <selection.json> --worker-bin <absolute-ingest-binary> --dialect <id> --source <id>",
            ));
        }
        if dialect.container != "zip_or_text" {
            return Err(IngestError::new(
                FQUARRY_REF_261,
                8,
                "G-DATA-QUAR",
                "unsupported_zip_container",
                "ZIP bytes require a registered zip_or_text dialect or an explicit XLSX table selection",
                "fquarry data dialect list",
            ));
        }
        let member = zip_container::extract_tabular_member(raw)?;
        let text = decode_bytes_with_encoding(&dialect.encoding, &member.bytes)?;
        return Ok(DecodedContainer {
            zip_member: Some(member.provenance),
            ..DecodedContainer::of_text(text)
        });
    }
    // Legacy synthetic BIFF8TBL framing remains a tabular fixture only. Native
    // workbooks require explicit selection and the real CFB/BIFF8 path above.
    if dialect.container == "ole2_biff8_or_tsv" && raw.starts_with(&OLE2_BIFF8_MAGIC) {
        let payload = extract_biff8_tabular_stream(raw)?;
        let text = decode_bytes_with_encoding(&dialect.encoding, &payload)?;
        return Ok(DecodedContainer::of_text(text));
    }
    let text = decode_bytes_with_encoding(&dialect.encoding, raw)?;
    Ok(DecodedContainer::of_text(text))
}

/// Extract embedded tabular records from an OLE2/BIFF8 container fixture (`E911–E914`).
///
/// Requires explicit `OLE2_BIFF8_MAGIC` + `"BIFF8TBL"` framing with non-zero payload length;
/// Native OLE2 `.xls` workbooks instead require an explicit `WorkbookSelection`.
fn extract_biff8_tabular_stream(raw: &[u8]) -> Result<Vec<u8>, IngestError> {
    const TAG: &[u8; 8] = b"BIFF8TBL";
    if raw.len() >= 20 && &raw[8..16] == TAG {
        let len = u32::from_le_bytes([raw[16], raw[17], raw[18], raw[19]]) as usize;
        if len == 0 {
            return Err(IngestError::new(
                FQUARRY_REF_261,
                8,
                "G-DATA-QUAR",
                "empty_biff8_stream",
                "OLE2 BIFF8TBL stream has zero payload length",
                "fquarry data quarantine --file <p> --dialect va_dmm_xls_biff8_v1 --source va.dmm --emit-report",
            ));
        }
        if raw.len() >= 20 + len {
            return Ok(raw[20..20 + len].to_vec());
        }
        return Err(IngestError::new(
            FQUARRY_REF_261,
            8,
            "G-DATA-QUAR",
            "truncated_biff8_stream",
            "OLE2 BIFF8 container stream length exceeds file size",
            "fquarry data quarantine --file <p> --dialect va_dmm_xls_biff8_v1 --source va.dmm --emit-report",
        ));
    }
    Err(IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        "missing_workbook_table_selection",
        "native OLE2 BIFF8 input requires an explicit worksheet, header, row range and column mapping",
        "fquarry data quarantine --file <p> --dialect va_dmm_xls_biff8_v1 --source va.dmm --workbook-table <selection.json> --worker-bin <absolute-ingest-binary> --emit-report",
    ))
}

fn decode_bytes_with_encoding(encoding: &str, raw: &[u8]) -> Result<String, IngestError> {
    match encoding {
        "latin-1" => Ok(raw.iter().map(|&b| b as char).collect()),
        "utf-8" => String::from_utf8(raw.to_vec()).map_err(|err| {
            IngestError::new(
                FQUARRY_REF_261,
                8,
                "G-DATA-QUAR",
                "invalid_utf8_payload",
                format!("UTF-8 dialect payload failed decoding: {err}"),
                "fquarry data dialect list",
            )
        }),
        other => Err(IngestError::new(
            FQUARRY_REF_261,
            8,
            "G-DATA-QUAR",
            "unsupported_encoding",
            format!("unsupported charset `{other}`"),
            "fquarry data dialect list",
        )),
    }
}

fn delimited_refusal(source_id: &str, dialect: &DialectRow, error: DelimitedError) -> IngestError {
    IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        error.kind.reason(),
        error.to_string(),
        format!(
            "fquarry data quarantine --file <p> --dialect {} --source {source_id} --emit-report",
            dialect.dialect_id
        ),
    )
}

/// Structural subtotal & county-margin classifier (`ADR-DATA-05`).
///
/// Explicitly NEVER inspects operator or mine name strings for `"total"` (so PA's Fullerton
/// Slag Bank permit held by `"Total Recycling Corp"` is ALWAYS `RowDisposition::Accepted`!).
fn classify_row_structurally(
    subtotal_rule: &str,
    row: &BTreeMap<String, String>,
) -> RowDisposition {
    let get_ci = |name: &str| -> Option<&str> {
        row.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    };
    let row_kind = get_ci("ROW_KIND")
        .or_else(|| get_ci("RECORD_TYPE"))
        .or_else(|| get_ci("SECTION"))
        .unwrap_or("")
        .trim();
    let permit_id = get_ci("PERMIT_ID")
        .or_else(|| get_ci("PERMIT_NO"))
        .or_else(|| get_ci("MINE_ID"))
        .unwrap_or("")
        .trim();

    match subtotal_rule {
        "structural_blank_permit_and_summary_marker" => {
            // PA DEP workbook: a structural subtotal row has an empty permit column AND a
            // structural worksheet summary/subtotal row marker (never an operator-name string match!).
            if permit_id.is_empty()
                && (row_kind.eq_ignore_ascii_case("SUBTOTAL")
                    || row_kind.eq_ignore_ascii_case("SUMMARY")
                    || row_kind.eq_ignore_ascii_case("STATEWIDE_SUMMARY"))
            {
                RowDisposition::ExcludedStructuralSubtotal
            } else {
                RowDisposition::Accepted
            }
        }
        "structural_blank_permit_summary_row" => {
            if permit_id.is_empty() && !row_kind.is_empty() {
                RowDisposition::ExcludedStructuralSubtotal
            } else {
                RowDisposition::Accepted
            }
        }
        "structural_county_margin_section" => {
            if row_kind.eq_ignore_ascii_case("COUNTY_MARGIN")
                || row_kind.eq_ignore_ascii_case("MARGIN")
                || (permit_id.is_empty() && row_kind.eq_ignore_ascii_case("SUMMARY"))
            {
                RowDisposition::ExcludedCountyMargin
            } else {
                RowDisposition::Accepted
            }
        }
        "structural_summary_section" => {
            if row_kind.eq_ignore_ascii_case("SUMMARY") || row_kind.eq_ignore_ascii_case("SUBTOTAL")
            {
                RowDisposition::ExcludedStructuralSubtotal
            } else {
                RowDisposition::Accepted
            }
        }
        _ => RowDisposition::Accepted,
    }
}

fn flag_refusal(source_id: &str, reason: &'static str, message: String) -> IngestError {
    IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        reason,
        message,
        format!("fquarry data dialect list --source {source_id}"),
    )
}

/// The `withheld_by_flag` rules that this table needs. A table with none of a rule's columns is another
/// table. One with a part of them could show a withheld figure as 0, so it refuses.
fn flag_rules_of<'a>(
    source_id: &str,
    dialect: &'a DialectRow,
    header: &BTreeMap<&str, usize>,
) -> Result<Vec<&'a WithheldByFlag>, IngestError> {
    let mut rules = Vec::new();
    for rule in &dialect.withheld_by_flag {
        let names = || rule.columns.iter().chain([&rule.flag]);
        let missing = names().filter(|name| !header.contains_key(name.as_str()));
        match missing.count() {
            0 => rules.push(rule),
            count if count == rule.columns.len() + 1 => {}
            count => {
                return Err(flag_refusal(
                    source_id,
                    "flagged_columns_are_incomplete",
                    format!(
                        "the table has `{}` or its columns, and {count} of them are missing",
                        rule.flag
                    ),
                ));
            }
        }
    }
    Ok(rules)
}

/// The cells of one row that hold no figure because a flag says so. The publisher prints 0 in them; a
/// figure there contradicts the flag, and its value stays out of the refusal.
fn figures_not_given<'a>(
    source_id: &str,
    row_num: u64,
    rules: &[&'a WithheldByFlag],
    row: &BTreeMap<String, String>,
) -> Result<BTreeMap<&'a str, AbsenceReason>, IngestError> {
    let mut not_given = BTreeMap::new();
    for rule in rules {
        let mark = row[&rule.flag].as_str();
        if mark.is_empty() {
            continue;
        }
        let Some(reason) = rule.reason(mark) else {
            return Err(flag_refusal(
                source_id,
                "unknown_disclosure_mark",
                format!(
                    "row {row_num} has a mark in `{}` that is not registered",
                    rule.flag
                ),
            ));
        };
        for column in &rule.columns {
            let printed = row[column].as_str();
            if !printed.is_empty() && !is_exact_zero_decimal(printed) {
                return Err(flag_refusal(
                    source_id,
                    "figure_under_a_disclosure_mark",
                    format!(
                        "row {row_num} prints a figure in `{column}` though `{}` is marked",
                        rule.flag
                    ),
                ));
            }
            not_given.insert(column.as_str(), reason);
        }
    }
    Ok(not_given)
}

fn has_zero_coerced_suppression(
    row: &BTreeMap<String, String>,
    supp_tokens: &BTreeSet<String>,
    not_given: &BTreeMap<&str, AbsenceReason>,
) -> bool {
    // Detect explicit suppression marker paired with numeric 0 in value columns.
    let mut has_supp_flag = false;
    let mut has_zero_value = false;
    for (k, v) in row {
        let ku = k.to_ascii_uppercase();
        let semantic = v.trim();
        if (ku.contains("SUPPRESS") || ku.contains("DISCLOSURE") || ku == "STATUS_FLAG")
            && (supp_tokens.contains(semantic)
                || semantic.eq_ignore_ascii_case("W")
                || semantic.eq_ignore_ascii_case("SUPPRESSED"))
        {
            has_supp_flag = true;
        }
        if (ku.contains("TON")
            || ku.contains("PROD")
            || ku.contains("VALUE")
            || ku.contains("EMPL")
            || ku.contains("QTY"))
            && !not_given.contains_key(k.as_str())
            && is_exact_zero_decimal(v)
        {
            has_zero_value = true;
        }
    }
    has_supp_flag && has_zero_value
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

fn parse_typed_cell(
    col: &str,
    raw_val: &str,
    unit_native: &str,
    supp_tokens: &BTreeSet<String>,
    untrusted_cols: &BTreeSet<String>,
    suppressed_cells_count: &mut u64,
) -> CellValue {
    if raw_val.is_empty() {
        return CellValue::Empty;
    }
    if supp_tokens.contains(raw_val.trim()) {
        *suppressed_cells_count += 1;
        return CellValue::Absent {
            raw_token: raw_val.to_owned(),
            reason: AbsenceReason::AgencySuppressed,
        };
    }
    let col_u = col.to_ascii_uppercase();
    if !untrusted_cols.contains(&col_u) {
        let cleaned = raw_val.replace(',', "");
        if let Ok(v) = cleaned.parse::<i128>() {
            return CellValue::Integer {
                value: v,
                unit_native: unit_native.to_owned(),
            };
        }
    }
    CellValue::Text {
        value: Untrusted::new(raw_val.to_owned()),
    }
}

fn extract_pii_tokens(raw_val: &str, out: &mut BTreeSet<String>) {
    let trimmed = raw_val.trim();
    if trimmed.len() >= 3 {
        let lower = trimmed.to_ascii_lowercase();
        out.insert(lower.clone());
        let alnum: String = lower
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect();
        if alnum.len() >= 3 {
            out.insert(alnum);
        }
        for part in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
            if part.len() >= 3 {
                out.insert(part.to_owned());
            }
        }
    }
}

fn mark_duplicate_candidates(rows: &mut [QuarantinedRow]) -> Vec<DuplicateCandidateGroup> {
    // Group rows that share identical (PRODUCTION_TONS, HOURS) or (TONS, HOURS) where tons > 0
    // (catches PA Gettysburg Quarry / Gettysburg Quarry North both at 193,414 st / 9,761 h
    // without auto-collapsing distinct mineral rows, X2 #3).
    let mut buckets: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, row) in rows.iter().enumerate() {
        let tons = find_int_cell(&row.cells, &["PRODUCTION_TONS", "TONS", "SOURCE_TONS"]);
        let hours = find_int_cell(&row.cells, &["HOURS", "EMPLOYEE_HOURS"]);
        let mineral = find_text_cell(&row.cells, &["MINERAL", "COMMODITY"]);
        if let (Some(t), Some(h)) = (tons, hours)
            && t > 0
            && h > 0
        {
            let sig = format!("tons={t}|hours={h}|mineral={mineral}");
            buckets.entry(sig).or_default().push(idx);
        }
    }

    let mut groups = Vec::new();
    for (signature, indices) in buckets {
        if indices.len() >= 2 {
            let mut row_numbers = Vec::with_capacity(indices.len());
            for &i in &indices {
                rows[i].is_duplicate_candidate = true;
                row_numbers.push(rows[i].row_number);
            }
            groups.push(DuplicateCandidateGroup {
                signature,
                row_numbers,
                adjudicated: false,
            });
        }
    }
    groups
}

fn find_int_cell(cells: &BTreeMap<String, CellValue>, names: &[&str]) -> Option<i128> {
    for name in names {
        for (k, v) in cells {
            if k.eq_ignore_ascii_case(name)
                && let CellValue::Integer { value, .. } = v
            {
                return Some(*value);
            }
        }
    }
    None
}

fn find_text_cell(cells: &BTreeMap<String, CellValue>, names: &[&str]) -> String {
    for name in names {
        for (k, v) in cells {
            if k.eq_ignore_ascii_case(name)
                && let CellValue::Text { value } = v
            {
                return value.as_untrusted().to_ascii_lowercase();
            }
        }
    }
    String::new()
}

#[allow(clippy::too_many_arguments)]
fn finalize_report(
    source_id: &str,
    dialect_id: &str,
    rows_in: u64,
    rows_accepted: u64,
    rows_quarantined: u64,
    rows_excluded: u64,
    rows_dropped: u64,
    structural_subtotals_tagged: u64,
    duplicate_candidates_flagged: u64,
    pii_tokens_detected: u64,
) -> Result<QuarantineReportWire, IngestError> {
    let conserved = rows_dropped == 0
        && rows_in
            == rows_accepted
                .saturating_add(rows_quarantined)
                .saturating_add(rows_excluded);
    if !conserved {
        return Err(IngestError::new(
            FQUARRY_REF_261,
            8,
            "G-DATA-QUAR",
            "row_conservation_violation",
            format!(
                "quarantine conservation violated for `{source_id}`: rows_in={rows_in} != accepted({rows_accepted}) + quarantined({rows_quarantined}) + excluded({rows_excluded}) or rows_dropped={rows_dropped} != 0"
            ),
            format!(
                "fquarry data quarantine --file <p> --dialect {dialect_id} --source {source_id} --emit-report"
            ),
        ));
    }

    let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder");
    let mut report = QuarantineReportWire {
        source_id: source_id.to_owned(),
        dialect_id: dialect_id.to_owned(),
        rows_in,
        rows_accepted,
        rows_quarantined,
        rows_excluded,
        rows_dropped,
        structural_subtotals_tagged,
        duplicate_candidates_flagged,
        pii_tokens_detected,
        quarantine_sha256: placeholder,
    };
    report.quarantine_sha256 = report.compute_report_sha256().map_err(|e| {
        IngestError::new(
            FQUARRY_REF_261,
            8,
            "G-DATA-QUAR",
            "report_encode_failed",
            format!("cannot canonicalize QuarantineReport: {e}"),
            format!(
                "fquarry data quarantine --file <p> --dialect {dialect_id} --source {source_id} --emit-report"
            ),
        )
    })?;
    Ok(report)
}
