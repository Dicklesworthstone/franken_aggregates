//! One table on the pages of a PDF (BD-019.06): where it is, what its cells may hold, which printed
//! totals it has, and what checking them showed. No cell of the table crosses the worker boundary.
//!
//! Lengths are in hundredths of a point, as the pinned extractor prints them, from the page's left edge.

use super::is_zero_digest;
use crate::canonical::{DecodeBudget, from_strict_json};
use crate::{WireDigest, WireError, WireErrorKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_PDF_TABLE_SELECTION_BYTES: usize = 8 * 1024;
pub const PDF_TABLE_SELECTION_BUDGET: DecodeBudget =
    DecodeBudget::new(MAX_PDF_TABLE_SELECTION_BYTES, 16 * 1024, 6, 800);
pub const MAX_PDF_PAGES: u32 = 64;
pub const MAX_PDF_COLUMNS: usize = 64;
/// Rows and columns with a printed total in one table. A reply with this many, and figures of up to 15
/// digits, fits its budget.
pub const MAX_PDF_TOTAL_LINES: usize = 300;
/// The column that marks a table's total row for the dialect's subtotal rule.
pub const PDF_ROW_KIND: &str = "ROW_KIND";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfTableSelection {
    pub first_page: u32,
    pub last_page: u32,
    /// How a line above the table begins on every page. `{n}` stands for the table's number, which is
    /// `first_number` on the first page and one more on each page after it.
    pub heading: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_number: Option<u32>,
    /// How the lowest line of the column headings begins. Rows start below it.
    pub header_end: String,
    /// Rows stop above the first line that begins with one of these. If there are none, they stop at
    /// the end of the page.
    pub ends: Vec<String>,
    /// Left to right. Every word between those lines must lie inside one of these.
    pub columns: Vec<PdfColumn>,
    /// The output header of the column in which every row has exactly one word.
    pub row_column: String,
    /// How far the middle of a word may be from the middle of its row.
    pub row_tolerance: u32,
    /// Printed marks that say a cell has no figure. The dialect's suppression tokens say that a figure
    /// is withheld, which is not the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_figure: Vec<String>,
    /// A mark the publisher may print after a figure. The mark stays with the figure, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub totals: Option<PdfTotals>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfColumn {
    pub left: u32,
    pub right: u32,
    pub content: PdfContent,
    /// `None` only for `PdfContent::NotExtracted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_header: Option<String>,
    /// The unit of an `Integer` column, where the page gives one that is not the dialect's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfContent {
    /// Words that are counted and left behind, such as names that wrap over several lines and so cannot
    /// be given to a row with certainty.
    NotExtracted,
    /// Words, joined by spaces.
    Label,
    /// Digits kept as text, or several such codes separated by commas.
    Code,
    /// One capital letter.
    Letter,
    /// A whole number, with or without thousands separators.
    Integer,
    /// A signed decimal number, kept as printed.
    Decimal,
}

/// The totals that the page prints. The numbers must be in `Integer` columns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfTotals {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row: Option<PdfRowTotal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<PdfColumnTotal>,
    pub rounding: PdfRounding,
}

/// In every row, `addends` add up to `total`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfRowTotal {
    pub addends: Vec<String>,
    pub total: String,
}

/// The last row, whose `Label` cell is `label`, holds the totals of `columns`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfColumnTotal {
    pub label: String,
    pub columns: Vec<String>,
}

/// How the page says its figures were rounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfRounding {
    Exact,
    /// To a multiple of this unit.
    Unit(u64),
    SignificantDigits(u32),
}

impl PdfTableSelection {
    pub fn pages(&self) -> u32 {
        (self.last_page + 1).saturating_sub(self.first_page)
    }

    /// The columns that reach the output, left to right.
    pub fn extracted(&self) -> impl Iterator<Item = (&str, &PdfColumn)> {
        self.columns
            .iter()
            .filter_map(|column| Some((column.output_header.as_deref()?, column)))
    }

    fn content_of(&self, header: &str) -> Option<PdfContent> {
        self.extracted()
            .find(|(name, _)| *name == header)
            .map(|(_, column)| column.content)
    }

    pub fn validate(&self) -> Result<(), WireError> {
        let texts = [&self.heading, &self.header_end].into_iter();
        if self.first_page == 0
            || self.last_page < self.first_page
            || self.last_page - self.first_page >= MAX_PDF_PAGES
            || self.last_page > 100_000
            || self.ends.len() > 8
            || self.no_figure.len() > 8
            || !texts.chain(&self.ends).all(|text| is_line_text(text))
            || !self
                .no_figure
                .iter()
                .chain(&self.flag)
                .all(|text| is_mark(text))
            || self.first_number.is_some() != self.heading.contains("{n}")
            || self.first_number.is_some_and(|number| number > 100_000)
            || !(1..=2_000).contains(&self.row_tolerance)
        {
            return Err(invalid("invalid PDF table selection"));
        }
        if !(1..=MAX_PDF_COLUMNS).contains(&self.columns.len())
            || self.columns.iter().any(|column| {
                column.left >= column.right
                    || column.right > 1_440_000
                    || column.output_header.is_none()
                        != (column.content == PdfContent::NotExtracted)
                    || (column.unit.is_some() && column.content != PdfContent::Integer)
                    || column.unit.as_deref().is_some_and(|unit| !is_name(unit))
            })
            || self
                .columns
                .windows(2)
                .any(|pair| pair[0].right > pair[1].left)
        {
            return Err(invalid(
                "PDF columns must be described left to right and not overlap",
            ));
        }
        let mut names = BTreeSet::from([PDF_ROW_KIND.to_owned()]);
        if !self
            .extracted()
            .all(|(name, _)| is_name(name) && names.insert(name.to_ascii_uppercase()))
            || self.content_of(&self.row_column).is_none()
        {
            return Err(invalid(
                "PDF output headers must be unique and name the row column",
            ));
        }
        self.totals
            .as_ref()
            .map_or(Ok(()), |totals| self.validate_totals(totals))
    }

    fn validate_totals(&self, totals: &PdfTotals) -> Result<(), WireError> {
        let whole = |names: &[String]| {
            !names.is_empty()
                && names.iter().collect::<BTreeSet<_>>().len() == names.len()
                && names
                    .iter()
                    .all(|name| self.content_of(name) == Some(PdfContent::Integer))
        };
        let row_ok = totals.row.as_ref().is_none_or(|row| {
            whole(&[row.addends.as_slice(), std::slice::from_ref(&row.total)].concat())
        });
        let labels = self
            .extracted()
            .filter(|(_, column)| column.content == PdfContent::Label);
        let column_ok = totals.column.as_ref().is_none_or(|column| {
            is_line_text(&column.label) && whole(&column.columns) && labels.count() == 1
        });
        let rounding_ok = match totals.rounding {
            PdfRounding::Exact => true,
            PdfRounding::Unit(unit) => (1..=1_000_000_000_000).contains(&unit),
            PdfRounding::SignificantDigits(digits) => (1..=30).contains(&digits),
        };
        if (totals.row.is_none() && totals.column.is_none())
            || !row_ok
            || totals.row.as_ref().is_some_and(|row| row.addends.is_empty())
            || !column_ok
            || !rounding_ok
            // A flagged figure is text, so it could not be added up.
            || self.flag.is_some()
        {
            return Err(invalid(
                "PDF totals must name whole-number columns of the table",
            ));
        }
        Ok(())
    }
}

pub fn decode_pdf_table_selection(bytes: &[u8]) -> Result<PdfTableSelection, WireError> {
    let (selection, _): (PdfTableSelection, _) =
        from_strict_json(bytes, PDF_TABLE_SELECTION_BUDGET)?;
    selection.validate()?;
    Ok(selection)
}

/// The text extractor that may read a PDF, from `registries/dialects.toml`. It runs as a separate
/// program and is never linked. Both files must have these digests before it is given a page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfExtractorPin {
    pub version: String,
    pub licence: String,
    pub program: String,
    pub program_sha256: WireDigest,
    /// The library that decides where words are. The program is a small wrapper around it.
    pub library: String,
    pub library_sha256: WireDigest,
}

/// What the extractor and the table reader did with one document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfTableProvenance {
    pub document_sha256: WireDigest,
    pub extractor: PdfExtractorIdentity,
    /// Of what the extractor printed for the selected pages.
    pub text_sha256: WireDigest,
    /// In page order. A total row counts as a row.
    pub rows_per_page: Vec<u64>,
    pub words_not_extracted: u64,
    /// The extracted columns, in order, over all rows but the total row.
    pub columns: Vec<PdfColumnCount>,
    pub margins: PdfMarginReport,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfExtractorIdentity {
    pub version: String,
    pub program_sha256: WireDigest,
    pub library_sha256: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfColumnCount {
    pub column: String,
    pub printed: u64,
    pub withheld: u64,
    pub no_figure: u64,
}

/// What the printed totals show about the printed cells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfMarginReport {
    pub evidence: PdfMarginEvidence,
    pub lines: Vec<PdfLineReport>,
    /// The one figure that is in every line that mismatches and in no line that matches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspect: Option<PdfPlace>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfMarginEvidence {
    /// Every whole number is in two checked lines that share no other. An error in one, two or three
    /// cells is seen if it is larger than the allowance. Four or more errors that cancel are not.
    Crossed,
    /// Some whole number is in fewer than two such lines. An error in it is not located, or not seen.
    Partial,
    /// No line was checked, so the totals prove nothing.
    NoMarginEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfPlace {
    /// From 1, over all pages, in the order of the output.
    pub row: u64,
    pub column: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfLine {
    Row(u64),
    Column(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PdfLineReport {
    pub line: PdfLine,
    pub verdict: PdfVerdict,
    /// The total as the page prints it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printed_total: Option<String>,
    /// The sum of the cells less the printed total. Absent if any cell of the table is withheld.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difference: Option<String>,
    /// The largest difference that rounding alone can cause, which is also the largest error in one cell
    /// that can go unseen. Absent if the line was not added up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowance: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PdfVerdict {
    Match,
    Mismatch,
    /// A cell of the line is withheld. Its total less the other cells would give that cell away, so the
    /// line was not added up.
    SuppressedInMargin,
    /// A cell of the line has no figure.
    NoFigure,
}

impl PdfMarginReport {
    pub fn mismatches(&self) -> bool {
        self.lines
            .iter()
            .any(|line| line.verdict == PdfVerdict::Mismatch)
    }

    /// Whether the report can be an answer to `selection` for a table of `rows` rows. A refusal does
    /// not give the number of rows, so there it is taken from the lines, one for each row.
    pub(super) fn is_consistent(&self, selection: &PdfTableSelection, rows: Option<u64>) -> bool {
        let totals = selection.totals.as_ref();
        let by_row = self
            .lines
            .iter()
            .filter(|line| matches!(line.line, PdfLine::Row(_)))
            .count() as u64;
        let row_lines = totals
            .and_then(|totals| totals.row.as_ref())
            .map(|_| rows.unwrap_or(by_row));
        let columns = totals.and_then(|totals| totals.column.as_ref());
        let expected = (1..=row_lines.unwrap_or(0)).map(PdfLine::Row).chain(
            columns
                .into_iter()
                .flat_map(|column| column.columns.iter().cloned().map(PdfLine::Column)),
        );
        let checked =
            |line: &PdfLineReport| matches!(line.verdict, PdfVerdict::Match | PdfVerdict::Mismatch);
        let whole = |text: &Option<String>| {
            text.as_ref().is_none_or(|text| {
                text.parse::<i128>()
                    .is_ok_and(|value| value.to_string() == *text)
            })
        };
        // A withheld cell anywhere in the table hides every difference.
        let withheld = self
            .lines
            .iter()
            .any(|line| line.verdict == PdfVerdict::SuppressedInMargin);
        self.lines.len() <= MAX_PDF_TOTAL_LINES
            && self.lines.iter().map(|line| line.line.clone()).eq(expected)
            && self.lines.iter().all(|line| {
                line.allowance.is_some() == checked(line)
                    && (checked(line) || line.difference.is_none())
                    && !(withheld && line.difference.is_some())
                    && whole(&line.difference)
                    && whole(&line.printed_total)
                    && line.allowance.as_deref().is_none_or(is_half)
            })
            && self.lines.iter().any(checked)
                != (self.evidence == PdfMarginEvidence::NoMarginEvidence)
            && (self.suspect.is_none() || self.mismatches())
            && self.suspect.as_ref().is_none_or(|place| {
                (1..=rows.unwrap_or(by_row)).contains(&place.row)
                    && selection.content_of(&place.column) == Some(PdfContent::Integer)
            })
    }
}

impl PdfTableProvenance {
    pub(super) fn is_consistent(
        &self,
        selection: &PdfTableSelection,
        document: &WireDigest,
        rows: u64,
    ) -> bool {
        let total_rows = u64::from(
            selection
                .totals
                .as_ref()
                .is_some_and(|t| t.column.is_some()),
        );
        &self.document_sha256 == document
            && !is_zero_digest(&self.text_sha256)
            && !is_zero_digest(&self.extractor.program_sha256)
            && !is_zero_digest(&self.extractor.library_sha256)
            && is_name(&self.extractor.version)
            && self.rows_per_page.len() as u64 == u64::from(selection.pages())
            && self
                .rows_per_page
                .iter()
                .try_fold(0u64, |sum, count| sum.checked_add(*count))
                == Some(rows)
            && self
                .columns
                .iter()
                .map(|count| count.column.as_str())
                .eq(selection.extracted().map(|(name, _)| name))
            && self.columns.iter().all(|count| {
                count
                    .printed
                    .checked_add(count.withheld)
                    .and_then(|sum| sum.checked_add(count.no_figure))
                    .and_then(|sum| sum.checked_add(total_rows))
                    == Some(rows)
            })
            && self.margins.is_consistent(selection, Some(rows))
            // A table that mismatches is refused, not accepted.
            && !self.margins.mismatches()
    }
}

/// "6" or "6.5".
fn is_half(text: &str) -> bool {
    let whole = text.strip_suffix(".5").unwrap_or(text);
    whole
        .parse::<u128>()
        .is_ok_and(|value| value.to_string() == whole)
}

fn is_line_text(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 256
        && text.trim() == text
        && !text.contains("  ")
        && !text.chars().any(char::is_control)
}

/// Printed in one piece, and nothing that could be read as a number.
fn is_mark(text: &str) -> bool {
    text.len() <= 16
        && !text.chars().any(|c| c.is_whitespace() || c.is_control())
        && text
            .chars()
            .any(|c| !c.is_ascii_digit() && c != '.' && c != ',')
}

fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 128
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
}

fn invalid(message: &str) -> WireError {
    WireError::new(WireErrorKind::EnvelopeContractViolation, message)
}
