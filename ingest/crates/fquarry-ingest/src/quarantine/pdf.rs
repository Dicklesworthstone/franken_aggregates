//! One explicitly described table on the pages of a PDF (BD-019.06).
//!
//! The pinned extractor prints every word with its place on the page. A word belongs to the column it
//! lies in and to the row whose middle it shares. A word of the table that fits no column or no row
//! refuses the table, so a row or a figure cannot be lost unseen. Printed totals are then checked by
//! `crate::margins`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

use fquarry_wire::corpus::pdf_table::{
    MAX_PDF_TOTAL_LINES, PDF_ROW_KIND, PdfColumnCount, PdfContent, PdfExtractorIdentity,
    PdfExtractorPin, PdfLine, PdfLineReport, PdfMarginEvidence, PdfMarginReport, PdfPlace,
    PdfRounding, PdfTableProvenance, PdfTableSelection, PdfVerdict,
};
use fquarry_wire::corpus::quarantine_worker::PDF_TOTALS_MISMATCH;

use super::json;
use crate::dialect::DialectRow;
use crate::margins::{self, Cell, Line, MarginEvidence, Rounding, Verdict};
use crate::{IngestError, sha256_wire_digest};

const MAX_TEXT_BYTES: usize = 8 * 1024 * 1024;
const MAX_WORDS_PER_PAGE: usize = 5_000;
const TSV_HEADER: &str =
    "level\tpage_num\tpar_num\tblock_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext";

pub(super) struct DecodedTable {
    pub text: String,
    pub provenance: PdfTableProvenance,
    /// Data row, from 1, and column of every cell that has no figure.
    pub no_figure_cells: BTreeSet<(u64, usize)>,
    /// Units that the page gives and the dialect does not, by output header.
    pub units: BTreeMap<String, String>,
}

pub(super) fn looks_like_pdf(raw: &[u8]) -> bool {
    raw.starts_with(b"%PDF-")
}

/// A word as printed. Lengths are in hundredths of a point; `middle` is twice the height of the word's
/// middle, so that it is a whole number.
struct Word {
    left: i64,
    right: i64,
    middle: i64,
    text: String,
}

/// What a cell holds, with the text that goes to the output.
struct Found {
    text: String,
    cell: Cell,
}

pub(super) fn decode_table(
    raw: &[u8],
    selection: &PdfTableSelection,
    dialect: &DialectRow,
    extractor: Option<&PdfExtractorPin>,
) -> Result<DecodedTable, IngestError> {
    selection
        .validate()
        .map_err(|_| refusal("invalid_pdf_table_selection"))?;
    if dialect.container != "pdf_extracted_table"
        || dialect.encoding != "utf-8"
        || dialect.delimiter != ","
        || dialect.line_ending != "lf"
    {
        return Err(refusal("pdf_table_requires_registered_pdf_dialect"));
    }
    if !looks_like_pdf(raw) {
        return Err(refusal("input_is_not_a_pdf"));
    }
    let withheld = |text: &str| dialect.suppression_tokens.iter().any(|token| token == text);
    if selection.no_figure.iter().any(|mark| withheld(mark)) {
        return Err(refusal("pdf_mark_is_a_suppression_token"));
    }
    // Digits outside these columns become numbers, and a code would lose its leading zeros.
    if selection.extracted().any(|(name, column)| {
        matches!(column.content, PdfContent::Label | PdfContent::Code)
            && !dialect
                .untrusted_text_columns
                .iter()
                .any(|text| text.eq_ignore_ascii_case(name))
    }) {
        return Err(refusal("pdf_text_column_not_registered"));
    }

    let pin = extractor.ok_or_else(|| failure("FQUARRY-REF-235", 5, "pdf_extractor_missing"))?;
    let printed = extract(pin, raw, selection)?;
    let mut rows: Vec<Vec<Found>> = Vec::new();
    let mut rows_per_page = Vec::new();
    let mut words_not_extracted = 0;
    for (index, words) in parse_words(&printed, selection)?.iter().enumerate() {
        let body = table_words(words, selection, index as u32)?;
        let (page, skipped) = page_rows(&body, selection, &withheld)?;
        rows_per_page.push(page.len() as u64);
        words_not_extracted += skipped;
        rows.extend(page);
    }

    let headers: Vec<&str> = selection.extracted().map(|(name, _)| name).collect();
    let has_total_row = check_total_row(&rows, selection)?;
    let margins = check_totals(&rows, selection, &headers)?;
    if margins.mismatches() {
        let mut error = refusal(PDF_TOTALS_MISMATCH);
        error.margins = Some(Box::new(margins));
        return Err(error);
    }

    let mut text = String::new();
    let kind = |value| has_total_row.then_some(value);
    append_row(&mut text, headers.iter().copied().chain(kind(PDF_ROW_KIND)))?;
    let mut no_figure_cells = BTreeSet::new();
    let data_rows = rows.len() - usize::from(has_total_row);
    let mut columns: Vec<PdfColumnCount> = headers
        .iter()
        .map(|name| PdfColumnCount {
            column: (*name).to_owned(),
            printed: 0,
            withheld: 0,
            no_figure: 0,
        })
        .collect();
    for (index, row) in rows.iter().enumerate() {
        let is_total = index == data_rows;
        append_row(
            &mut text,
            row.iter()
                .map(|found| found.text.as_str())
                .chain(kind(if is_total { "SUMMARY" } else { "" })),
        )?;
        for (at, found) in row.iter().enumerate() {
            if found.cell == Cell::Missing {
                no_figure_cells.insert((index as u64 + 1, at));
            }
            if !is_total {
                *match found.cell {
                    Cell::Withheld => &mut columns[at].withheld,
                    Cell::Missing => &mut columns[at].no_figure,
                    Cell::Number(_) => &mut columns[at].printed,
                } += 1;
            }
        }
    }
    Ok(DecodedTable {
        text,
        provenance: PdfTableProvenance {
            document_sha256: sha256_wire_digest(raw),
            extractor: PdfExtractorIdentity {
                version: pin.version.clone(),
                program_sha256: pin.program_sha256.clone(),
                library_sha256: pin.library_sha256.clone(),
            },
            text_sha256: sha256_wire_digest(printed.as_bytes()),
            rows_per_page,
            words_not_extracted,
            columns,
            margins,
        },
        no_figure_cells,
        units: selection
            .extracted()
            .filter_map(|(name, column)| Some((name.to_owned(), column.unit.clone()?)))
            .collect(),
    })
}

/// Runs the pinned program over the document's bytes and returns what it printed. The program gets no
/// environment and no path to the document, and any complaint it makes refuses the document.
fn extract(
    pin: &PdfExtractorPin,
    pdf: &[u8],
    selection: &PdfTableSelection,
) -> Result<String, IngestError> {
    for (path, digest) in [
        (&pin.program, &pin.program_sha256),
        (&pin.library, &pin.library_sha256),
    ] {
        let bytes = std::fs::read(path)
            .map_err(|_| failure("FQUARRY-REF-235", 5, "pdf_extractor_missing"))?;
        if sha256_wire_digest(&bytes) != *digest {
            return Err(failure(
                "FQUARRY-REF-232",
                8,
                "pdf_extractor_digest_mismatch",
            ));
        }
    }
    let not_started = || failure("FQUARRY-REF-235", 5, "pdf_extractor_not_started");
    let mut child = Command::new(&pin.program)
        .args(["-tsv", "-enc", "UTF-8", "-f"])
        .arg(selection.first_page.to_string())
        .arg("-l")
        .arg(selection.last_page.to_string())
        .args(["-", "-"])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| not_started())?;
    let (Some(mut stdin), Some(stdout), Some(stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err(not_started());
    };
    let mut printed = Vec::new();
    let (sent, silent, read) = std::thread::scope(|scope| {
        let sent = scope.spawn(move || stdin.write_all(pdf).is_ok());
        let silent = scope.spawn(move || {
            let mut first = Vec::new();
            stderr.take(1).read_to_end(&mut first).is_ok() && first.is_empty()
        });
        let read = stdout
            .take(MAX_TEXT_BYTES as u64 + 1)
            .read_to_end(&mut printed)
            .is_ok_and(|_| printed.len() <= MAX_TEXT_BYTES);
        if !read {
            // It may be blocked on its output, which nobody reads any more.
            let _ = child.kill();
        }
        (sent.join(), silent.join(), read)
    });
    let ended_well = child.wait().is_ok_and(|status| status.success());
    if !read {
        return Err(refusal("pdf_text_budget_exceeded"));
    }
    if !ended_well || !sent.unwrap_or(false) || !silent.unwrap_or(false) {
        return Err(refusal("pdf_extractor_failed"));
    }
    String::from_utf8(printed).map_err(|_| refusal("pdf_text_malformed"))
}

/// The words of each selected page, in page order.
fn parse_words(text: &str, selection: &PdfTableSelection) -> Result<Vec<Vec<Word>>, IngestError> {
    let malformed = || refusal("pdf_text_malformed");
    let mut lines = text.lines();
    if lines.next() != Some(TSV_HEADER) {
        return Err(malformed());
    }
    let mut pages: Vec<Option<Vec<Word>>> = Vec::new();
    pages.resize_with(selection.pages() as usize, || None);
    for line in lines {
        let fields: Vec<&str> = line.splitn(12, '\t').collect();
        if fields.len() != 12 {
            return Err(malformed());
        }
        let page = fields[1]
            .parse::<u32>()
            .ok()
            .and_then(|page| page.checked_sub(selection.first_page))
            .and_then(|index| pages.get_mut(index as usize))
            .ok_or_else(|| refusal("pdf_page_not_selected"))?;
        match fields[0] {
            // A page, then its words. 3 and 4 are the extractor's own grouping, which is not used.
            "1" if page.is_none() => *page = Some(Vec::new()),
            "3" | "4" => {}
            "5" => {
                let words = page.as_mut().ok_or_else(malformed)?;
                let length = |at: usize| hundredths(fields[at]).ok_or_else(malformed);
                let (left, top, width, height) = (length(6)?, length(7)?, length(8)?, length(9)?);
                if fields[11].trim().is_empty() || width < 0 || height < 0 {
                    return Err(malformed());
                }
                if words.len() == MAX_WORDS_PER_PAGE {
                    return Err(refusal("pdf_page_word_budget_exceeded"));
                }
                words.push(Word {
                    left,
                    right: left + width,
                    middle: 2 * top + height,
                    text: fields[11].to_owned(),
                });
            }
            _ => return Err(malformed()),
        }
    }
    pages
        .into_iter()
        .map(|page| page.ok_or_else(|| refusal("pdf_page_missing")))
        .collect()
}

/// "289.61" as 28961. A word's lengths always have two decimals.
fn hundredths(text: &str) -> Option<i64> {
    let (whole, decimals) = text.split_once('.')?;
    let digits = whole.strip_prefix('-').unwrap_or(whole);
    let ok = !digits.is_empty()
        && digits.len() <= 7
        && decimals.len() == 2
        && digits
            .bytes()
            .chain(decimals.bytes())
            .all(|byte| byte.is_ascii_digit());
    ok.then(|| format!("{whole}{decimals}").parse().ok())
        .flatten()
}

/// The words on the line of `start`, from `start` to the right, joined by spaces.
fn line_from(words: &[Word], start: &Word, tolerance: i64) -> String {
    let mut line: Vec<&Word> = words
        .iter()
        .filter(|word| {
            (word.middle - start.middle).abs() <= 2 * tolerance && word.left >= start.left
        })
        .collect();
    line.sort_by_key(|word| word.left);
    let texts: Vec<&str> = line.iter().map(|word| word.text.as_str()).collect();
    texts.join(" ")
}

/// Whether `line` begins with the words of `text`.
fn begins(line: &str, text: &str) -> bool {
    line.strip_prefix(text)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
}

/// The words between the column headings and the end of the table on page `index` of the selection.
fn table_words<'a>(
    words: &'a [Word],
    selection: &PdfTableSelection,
    index: u32,
) -> Result<Vec<&'a Word>, IngestError> {
    let tolerance = i64::from(selection.row_tolerance);
    let heading = match selection.first_number {
        Some(first) => selection
            .heading
            .replace("{n}", &(first + index).to_string()),
        None => selection.heading.clone(),
    };
    let only = |text: &str, below: i64, reason: &'static str| {
        let mut found = words.iter().filter(|word| {
            word.middle > below
                && text.starts_with(word.text.as_str())
                && begins(&line_from(words, word, tolerance), text)
        });
        match (found.next(), found.next()) {
            (Some(word), None) => Ok(word.middle),
            _ => Err(refusal(reason)),
        }
    };
    let heading = only(&heading, i64::MIN, "pdf_heading_not_found_once")?;
    let top = only(
        &selection.header_end,
        heading,
        "pdf_column_headings_not_found_once",
    )? + 2 * tolerance;
    let first_of_line = |word: &Word| {
        !words.iter().any(|other| {
            other.left < word.left && (other.middle - word.middle).abs() <= 2 * tolerance
        })
    };
    let end = words
        .iter()
        .filter(|word| word.middle > top && first_of_line(word))
        .filter(|word| {
            let line = line_from(words, word, tolerance);
            selection.ends.iter().any(|end| begins(&line, end))
        })
        .map(|word| word.middle - 2 * tolerance)
        .min();
    if end.is_none() && !selection.ends.is_empty() {
        return Err(refusal("pdf_table_end_not_found"));
    }
    let end = end.unwrap_or(i64::MAX);
    Ok(words
        .iter()
        .filter(|word| word.middle > top && word.middle < end)
        .collect())
}

/// The rows of one page, top to bottom, with the number of words that were left behind.
fn page_rows(
    words: &[&Word],
    selection: &PdfTableSelection,
    withheld: &dyn Fn(&str) -> bool,
) -> Result<(Vec<Vec<Found>>, u64), IngestError> {
    let reach = 2 * i64::from(selection.row_tolerance);
    let mut placed = Vec::with_capacity(words.len());
    let mut skipped = 0;
    for word in words {
        let column = selection
            .columns
            .iter()
            .find(|column| {
                i64::from(column.left) <= word.left && word.right <= i64::from(column.right)
            })
            .ok_or_else(|| refusal("pdf_word_outside_columns"))?;
        match column.output_header.as_deref() {
            Some(name) => placed.push((name, *word)),
            None => skipped += 1,
        }
    }
    let mut middles: Vec<i64> = placed
        .iter()
        .filter(|(name, _)| *name == selection.row_column)
        .map(|(_, word)| word.middle)
        .collect();
    middles.sort_unstable();
    if middles.is_empty() {
        return Err(refusal("pdf_page_without_rows"));
    }
    if middles
        .windows(2)
        .any(|pair| pair[1] - pair[0] <= 2 * reach)
    {
        return Err(refusal("pdf_rows_too_close"));
    }
    let mut cells: BTreeMap<(usize, &str), Vec<&Word>> = BTreeMap::new();
    for (name, word) in placed {
        let row = middles
            .iter()
            .position(|middle| (middle - word.middle).abs() <= reach)
            .ok_or_else(|| refusal("pdf_word_outside_rows"))?;
        cells.entry((row, name)).or_default().push(word);
    }
    let mut rows = Vec::with_capacity(middles.len());
    for row in 0..middles.len() {
        let mut found = Vec::new();
        for (name, column) in selection.extracted() {
            let mut words = cells
                .remove(&(row, name))
                .ok_or_else(|| refusal("pdf_cell_empty"))?;
            words.sort_by_key(|word| word.left);
            found.push(read_cell(&words, column.content, selection, withheld)?);
        }
        rows.push(found);
    }
    Ok((rows, skipped))
}

fn read_cell(
    words: &[&Word],
    content: PdfContent,
    selection: &PdfTableSelection,
    withheld: &dyn Fn(&str) -> bool,
) -> Result<Found, IngestError> {
    let texts: Vec<&str> = words.iter().map(|word| word.text.as_str()).collect();
    // `Number` for text cells too: something is printed. Only `Integer` columns enter the totals.
    let printed = |text| Found {
        text,
        cell: Cell::Number(0),
    };
    if content == PdfContent::Label {
        return Ok(printed(texts.join(" ")));
    }
    let text = texts.concat();
    if withheld(&text) {
        return Ok(Found {
            text,
            cell: Cell::Withheld,
        });
    }
    if selection.no_figure.contains(&text) {
        return Ok(Found {
            text,
            cell: Cell::Missing,
        });
    }
    let figure = selection
        .flag
        .as_deref()
        .and_then(|flag| text.strip_suffix(flag))
        .unwrap_or(&text);
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let ok = match content {
        PdfContent::Code => text.split(',').all(digits),
        PdfContent::Letter => text.len() == 1 && text.as_bytes()[0].is_ascii_uppercase(),
        PdfContent::Integer => {
            let value = whole_number(figure).ok_or_else(|| refusal("pdf_cell_does_not_fit"))?;
            return Ok(Found {
                text,
                cell: Cell::Number(value),
            });
        }
        // Without a decimal point it would be typed as a whole number in the dialect's unit.
        PdfContent::Decimal => figure
            .strip_prefix('-')
            .unwrap_or(figure)
            .split_once('.')
            .is_some_and(|(whole, decimals)| whole_number(whole).is_some() && digits(decimals)),
        PdfContent::Label | PdfContent::NotExtracted => false,
    };
    if ok {
        Ok(printed(text))
    } else {
        Err(refusal("pdf_cell_does_not_fit"))
    }
}

/// "8890" or "8,890", but not "88,90" or ",890".
fn whole_number(text: &str) -> Option<i128> {
    let mut groups = text.split(',');
    let first = groups.next()?;
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let grouped = text.contains(',');
    let ok = !first.is_empty()
        && digits(first)
        && (!grouped || first.len() <= 3)
        && groups.all(|group| group.len() == 3 && digits(group));
    ok.then(|| text.replace(',', "").parse().ok()).flatten()
}

/// Whether the table has a total row. If it should have one, it must be the last row and only that.
fn check_total_row(
    rows: &[Vec<Found>],
    selection: &PdfTableSelection,
) -> Result<bool, IngestError> {
    let Some(total) = selection
        .totals
        .as_ref()
        .and_then(|totals| totals.column.as_ref())
    else {
        return Ok(false);
    };
    let label = selection
        .extracted()
        .position(|(_, column)| column.content == PdfContent::Label)
        .ok_or_else(|| refusal("invalid_pdf_table_selection"))?;
    let mut labelled = (0..rows.len()).filter(|row| rows[*row][label].text == total.label);
    if (labelled.next(), labelled.next()) != (rows.len().checked_sub(1), None) || rows.len() < 2 {
        return Err(refusal("pdf_total_row_not_found_once_at_the_end"));
    }
    Ok(true)
}

fn check_totals(
    rows: &[Vec<Found>],
    selection: &PdfTableSelection,
    headers: &[&str],
) -> Result<PdfMarginReport, IngestError> {
    let Some(totals) = &selection.totals else {
        return Ok(PdfMarginReport {
            evidence: PdfMarginEvidence::NoMarginEvidence,
            lines: Vec::new(),
            suspect: None,
        });
    };
    // Only whole-number columns take part, so a place in this table is not a place in `rows`.
    let whole: Vec<usize> = selection
        .extracted()
        .enumerate()
        .filter(|(_, (_, column))| column.content == PdfContent::Integer)
        .map(|(at, _)| at)
        .collect();
    let table: Vec<Vec<Cell>> = rows
        .iter()
        .map(|row| whole.iter().map(|at| row[*at].cell).collect())
        .collect();
    let place = |name: &str| {
        whole
            .iter()
            .position(|at| headers[*at] == name)
            .ok_or_else(|| refusal("invalid_pdf_table_selection"))
    };
    let mut names = Vec::new();
    let mut lines = Vec::new();
    if let Some(across) = &totals.row {
        let addends = across
            .addends
            .iter()
            .map(|name| place(name))
            .collect::<Result<Vec<_>, _>>()?;
        let total = place(&across.total)?;
        for row in 0..rows.len() {
            names.push(PdfLine::Row(row as u64 + 1));
            lines.push(Line {
                addends: addends.iter().map(|column| (row, *column)).collect(),
                total: (row, total),
            });
        }
    }
    if let Some(down) = &totals.column {
        let last = rows.len() - 1;
        for name in &down.columns {
            let column = place(name)?;
            names.push(PdfLine::Column(name.clone()));
            lines.push(Line {
                addends: (0..last).map(|row| (row, column)).collect(),
                total: (last, column),
            });
        }
    }
    if lines.len() > MAX_PDF_TOTAL_LINES {
        return Err(refusal("pdf_total_line_budget_exceeded"));
    }
    let rounding = match totals.rounding {
        PdfRounding::Exact => Rounding::Exact,
        PdfRounding::Unit(unit) => Rounding::Unit(unit),
        PdfRounding::SignificantDigits(digits) => Rounding::SignificantDigits(digits),
    };
    let report = margins::check(&table, &lines, rounding)
        .map_err(|_| refusal("pdf_totals_cannot_be_checked"))?;
    Ok(PdfMarginReport {
        evidence: match report.evidence {
            MarginEvidence::Crossed => PdfMarginEvidence::Crossed,
            MarginEvidence::Partial => PdfMarginEvidence::Partial,
            MarginEvidence::NoMarginEvidence => PdfMarginEvidence::NoMarginEvidence,
        },
        suspect: report.suspect.map(|(row, column)| PdfPlace {
            row: row as u64 + 1,
            column: headers[whole[column]].to_owned(),
        }),
        lines: names
            .into_iter()
            .zip(&lines)
            .zip(&report.lines)
            .map(|((name, line), result)| PdfLineReport {
                line: name,
                verdict: match result.verdict {
                    Verdict::Match => PdfVerdict::Match,
                    Verdict::Mismatch => PdfVerdict::Mismatch,
                    Verdict::SuppressedInMargin => PdfVerdict::SuppressedInMargin,
                    Verdict::Missing => PdfVerdict::NoFigure,
                },
                printed_total: match table[line.total.0][line.total.1] {
                    Cell::Number(value) => Some(value.to_string()),
                    Cell::Withheld | Cell::Missing => None,
                },
                difference: result.difference.map(|value| value.to_string()),
                allowance: result.allowance_twice.map(|twice| {
                    let half = if twice % 2 == 1 { ".5" } else { "" };
                    format!("{}{half}", twice / 2)
                }),
            })
            .collect(),
    })
}

fn append_row<'a>(
    output: &mut String,
    values: impl Iterator<Item = &'a str>,
) -> Result<(), IngestError> {
    json::append_row(output, values).map_err(|_| refusal("pdf_table_byte_budget_exceeded"))
}

pub(super) fn refusal(reason: &'static str) -> IngestError {
    failure("FQUARRY-REF-261", 8, reason)
}

fn failure(code: &'static str, exit: u8, reason: &'static str) -> IngestError {
    IngestError::new(
        code,
        exit,
        "G-DATA-QUAR",
        reason,
        "the selected PDF table could not be read and checked as described",
        "fquarry data dialect list",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_lengths_are_read_strictly() {
        for (text, value) in [
            ("0", 0),
            ("8890", 8890),
            ("8,890", 8890),
            ("1,480,000", 1_480_000),
        ] {
            assert_eq!(whole_number(text), Some(value), "{text}");
        }
        for text in [
            "", ",", ",890", "88,90", "8,8900", "1234,567", "8,890,", "-5", "8.9", "8 890", "31*",
        ] {
            assert_eq!(whole_number(text), None, "{text}");
        }
        for (text, value) in [
            ("289.61", 28961),
            ("0.05", 5),
            ("-3.20", -320),
            ("-0.20", -20),
        ] {
            assert_eq!(hundredths(text), Some(value), "{text}");
        }
        for text in [
            "",
            "289",
            "289.6",
            "289.610",
            ".61",
            "2a9.61",
            "+3.20",
            "--3.20",
            "12345678.00",
        ] {
            assert_eq!(hundredths(text), None, "{text}");
        }
    }
}
