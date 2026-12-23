//! The PDF table reader (BD-019.06): on invented pages with a stand-in for the text extractor, and on the
//! captured documents with the pinned extractor. The second kind is ignored unless it runs on the mirror
//! host, because three of the four documents may not leave it.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use fquarry_ingest::dialect::{DialectRegistryFile, DialectRow};
use fquarry_ingest::quarantine::{
    AbsenceReason, CellValue, QuarantineOptions, QuarantineOutcome, QuarantinedRow,
    quarantine_bytes,
};
use fquarry_ingest::{IngestError, sha256_wire_digest};
use fquarry_wire::corpus::pdf_table::{
    PdfColumn, PdfColumnTotal, PdfContent, PdfExtractorPin, PdfLine, PdfMarginEvidence,
    PdfMarginReport, PdfPlace, PdfRounding, PdfRowTotal, PdfTableProvenance, PdfTableSelection,
    PdfTotals, PdfVerdict, decode_pdf_table_selection,
};
use fquarry_wire::corpus::quarantine_worker::{
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerResult, WorkbookSelection,
    decode_worker_reply,
};
use tempfile::tempdir;

const DIALECTS: &str = include_str!("../../../../registries/dialects.toml");
const STAND_IN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/pdf_extractor_stand_in.sh"
);
const HEADING: &str = "Table 1. Invented tonnage";

fn registry() -> DialectRegistryFile {
    DialectRegistryFile::decode_strict(DIALECTS).unwrap().0
}

fn dialect_of(source: &str) -> DialectRow {
    let registry = registry();
    let mut rows = registry.dialects.iter();
    rows.find(|row| row.source_ids.iter().any(|id| id == source))
        .unwrap()
        .clone()
}

fn stand_in() -> PdfExtractorPin {
    let digest = sha256_wire_digest(&fs::read(STAND_IN).unwrap());
    PdfExtractorPin {
        version: "stand-in".into(),
        licence: "none".into(),
        program: STAND_IN.into(),
        program_sha256: digest.clone(),
        library: STAND_IN.into(),
        library_sha256: digest,
    }
}

/// Words with their left edge and their top, in points.
type Words = Vec<(u32, u32, String)>;

/// `text` on one line. A letter is five points wide and ten high, and a space is as wide as a letter.
fn line(top: u32, mut left: u32, text: &str) -> Words {
    let place = |word: &str| {
        let at = left;
        left += 5 * (word.len() as u32 + 1);
        (at, top, word.to_owned())
    };
    text.split(' ').map(place).collect()
}

/// A page with a heading, column headings, rows 12 points apart and a last line below the table. The
/// first column starts at 40 points and the others at 140, 200, 260 and so on.
fn page<R: AsRef<[S]>, S: AsRef<str>>(rows: &[R]) -> Words {
    let mut words = [line(50, 40, HEADING), line(70, 40, "State A B")].concat();
    for (index, row) in rows.iter().enumerate() {
        for (column, cell) in row.as_ref().iter().enumerate() {
            let left = if column == 0 {
                40
            } else {
                80 + 60 * column as u32
            };
            words.extend(line(90 + 12 * index as u32, left, cell.as_ref()));
        }
    }
    words.extend(line(90 + 12 * rows.len() as u32, 40, "* Invented figures."));
    words
}

/// A first line for the stand-in, and then what the real extractor would print for these pages.
fn document(first: &str, pages: &[Words]) -> Vec<u8> {
    let mut text = format!(
        "{first}\nlevel\tpage_num\tpar_num\tblock_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n"
    );
    for (index, words) in pages.iter().enumerate() {
        let page = index + 1;
        text += &format!("1\t{page}\t0\t0\t0\t0\t0.00\t0.00\t612.00\t792.00\t-1\t###PAGE###\n");
        for (left, top, word) in words {
            let width = 5 * word.len();
            text += &format!(
                "5\t{page}\t0\t0\t0\t0\t{left}.00\t{top}.00\t{width}.00\t10.00\t100\t{word}\n"
            );
        }
    }
    text.into_bytes()
}

/// A `STATE` column and then whole-number columns with these names, where `page` puts them.
fn selection(names: &[&str], totals: Option<PdfTotals>) -> PdfTableSelection {
    let column = |left, right, content, name: &str| PdfColumn {
        left,
        right,
        content,
        output_header: Some(name.into()),
        unit: None,
    };
    let mut columns = vec![column(0, 13_000, PdfContent::Label, "STATE")];
    for (index, name) in names.iter().enumerate() {
        let left = 13_000 + 6_000 * index as u32;
        columns.push(column(left, left + 6_000, PdfContent::Integer, name));
    }
    PdfTableSelection {
        first_page: 1,
        last_page: 1,
        heading: HEADING.into(),
        first_number: None,
        header_end: "State A B".into(),
        ends: vec!["* Invented figures.".into()],
        columns,
        row_column: names.last().unwrap().to_string(),
        row_tolerance: 400,
        no_figure: Vec::new(),
        flag: None,
        totals,
    }
}

/// The last column holds the totals of the rows, and the row "Total" those of the columns.
fn both_ways(names: &[&str], rounding: PdfRounding) -> Option<PdfTotals> {
    let mut addends: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    let columns = addends.clone();
    let total = addends.pop().unwrap();
    Some(PdfTotals {
        row: Some(PdfRowTotal { addends, total }),
        column: Some(PdfColumnTotal {
            label: "Total".into(),
            columns,
        }),
        rounding,
    })
}

fn options(selection: &PdfTableSelection, extractor: Option<PdfExtractorPin>) -> QuarantineOptions {
    QuarantineOptions {
        pdf_table: Some(selection.clone()),
        pdf_extractor: extractor,
        ..Default::default()
    }
}

fn read(pages: &[Words], selection: &PdfTableSelection) -> Result<QuarantineOutcome, IngestError> {
    quarantine_bytes(
        "usgs.mis_conagg",
        &dialect_of("usgs.mis_conagg"),
        &document("%PDF-invented", pages),
        &options(selection, Some(stand_in())),
    )
}

/// The refusal as code, exit and reason. A refusal has no field that could hold a part of the table.
fn refusal(result: Result<QuarantineOutcome, IngestError>) -> (String, u8, String) {
    let error = result.unwrap_err();
    (error.code, error.exit_code, error.reason)
}

fn provenance(outcome: &QuarantineOutcome) -> &PdfTableProvenance {
    outcome.pdf_table.as_ref().unwrap()
}

fn lines_with(margins: &PdfMarginReport, verdict: PdfVerdict) -> Vec<PdfLine> {
    let lines = margins.lines.iter().filter(|line| line.verdict == verdict);
    lines.map(|line| line.line.clone()).collect()
}

fn integer(row: &QuarantinedRow, name: &str) -> Option<i128> {
    match row.cells[name] {
        CellValue::Integer { value, .. } => Some(value),
        _ => None,
    }
}

fn text<'a>(row: &'a QuarantinedRow, name: &str) -> &'a str {
    match &row.cells[name] {
        CellValue::Text { value } => value.as_untrusted(),
        other => panic!("{name} is not text: {:?}", std::mem::discriminant(other)),
    }
}

const NAMES: [&str; 4] = ["A", "B", "C", "TONS"];
/// Rows (1,2,3), (4,5,6), (7,8,9) with their totals, added up by hand.
const THREE_BY_THREE: [[&str; 5]; 4] = [
    ["North", "1", "2", "3", "6"],
    ["South", "4", "5", "6", "15"],
    ["West", "7", "8", "9", "24"],
    ["Total", "12", "15", "18", "45"],
];

#[test]
fn a_table_that_adds_up_is_accepted_and_its_total_row_is_kept_apart() {
    let pages = [page(&THREE_BY_THREE)];
    let selected = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
    let outcome = read(&pages, &selected).unwrap();
    let report = &outcome.report;
    assert_eq!(
        (report.rows_in, report.rows_accepted, report.rows_excluded),
        (4, 3, 1)
    );
    assert_eq!(report.rows_dropped, 0);
    let found: Vec<Vec<Option<i128>>> = outcome
        .accepted_rows
        .iter()
        .map(|row| NAMES.iter().map(|name| integer(row, name)).collect())
        .collect();
    let expected = [[1, 2, 3, 6], [4, 5, 6, 15], [7, 8, 9, 24]];
    assert_eq!(found, expected.map(|row| row.map(Some).to_vec()));
    assert_eq!(text(&outcome.accepted_rows[1], "STATE"), "South");
    assert_eq!(integer(&outcome.excluded_rows[0], "TONS"), Some(45));

    let from = provenance(&outcome);
    let raw = document("%PDF-invented", &pages);
    assert_eq!(from.document_sha256, sha256_wire_digest(&raw));
    let printed = &raw["%PDF-invented\n".len()..];
    assert_eq!(from.text_sha256, sha256_wire_digest(printed));
    assert_eq!(from.extractor.version, "stand-in");
    assert_eq!(from.rows_per_page, [4]);
    assert_eq!(from.words_not_extracted, 0);
    let counts = from.columns.iter();
    assert!(counts.clone().all(|column| column.printed == 3));
    assert!(
        counts
            .map(|column| column.withheld + column.no_figure)
            .sum::<u64>()
            == 0
    );
    assert_eq!(from.margins.evidence, PdfMarginEvidence::Crossed);
    assert_eq!(lines_with(&from.margins, PdfVerdict::Match).len(), 4 + 4);
    let second = &from.margins.lines[1];
    assert_eq!(second.line, PdfLine::Row(2));
    assert_eq!(second.printed_total.as_deref(), Some("15"));
    assert_eq!(second.difference.as_deref(), Some("0"));
    assert_eq!(second.allowance.as_deref(), Some("0"));
}

#[test]
fn one_wrong_cell_names_its_row_and_its_column_and_nothing_else() {
    let mut rows = THREE_BY_THREE;
    rows[1][2] = "6";
    let selected = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
    let error = read(&[page(&rows)], &selected).unwrap_err();
    let margins = error.margins.as_deref().unwrap();
    assert_eq!(
        lines_with(margins, PdfVerdict::Mismatch),
        [PdfLine::Row(2), PdfLine::Column("B".into())]
    );
    assert_eq!(lines_with(margins, PdfVerdict::Match).len(), 6);
    let place = PdfPlace {
        row: 2,
        column: "B".into(),
    };
    assert_eq!(margins.suspect, Some(place));
    assert_eq!(margins.lines[1].difference.as_deref(), Some("1"));
    let expected = ("FQUARRY-REF-261".into(), 8, "pdf_totals_mismatch".into());
    assert_eq!(refusal(Err(error)), expected);
}

#[test]
fn a_rounded_table_states_what_rounding_excuses() {
    // Column B adds up to 15 and the page says 16, so the total row adds up to 46 and the page says 45.
    let mut rows = THREE_BY_THREE;
    rows[3][2] = "16";
    let rounded = selection(&NAMES, both_ways(&NAMES, PdfRounding::Unit(1)));
    let outcome = read(&[page(&rows)], &rounded).unwrap();
    let margins = &provenance(&outcome).margins;
    let differences: Vec<&str> = margins
        .lines
        .iter()
        .map(|line| line.difference.as_deref().unwrap())
        .collect();
    assert_eq!(differences, ["0", "0", "0", "1", "0", "-1", "0", "0"]);
    // Three addends and a total, each up to half a unit off.
    let mut allowances = margins.lines.iter().map(|line| line.allowance.as_deref());
    assert!(allowances.all(|allowance| allowance == Some("2")));
    let exact = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
    assert_eq!(
        refusal(read(&[page(&rows)], &exact)).2,
        "pdf_totals_mismatch"
    );
}

/// Whether anything that the reader gives out, accepted or refused, holds one of these numbers.
fn gives_away(result: &Result<QuarantineOutcome, IngestError>, secrets: &[&str]) -> bool {
    let output = match result {
        Ok(outcome) => format!("{}{outcome:?}", serde_json::to_string(outcome).unwrap()),
        Err(error) => format!("{}{error:?}{error}", serde_json::to_string(error).unwrap()),
    };
    secrets.iter().any(|secret| {
        // As a plain number, and as a page prints it.
        output.contains(&secret.replace(',', "")) || output.contains(secret)
    })
}

#[test]
fn a_withheld_figure_and_the_difference_that_gives_it_away_are_in_no_output() {
    let rows = [
        ["North", "1,037", "2,053", "3,079", "6,169"],
        ["South", "4,091", "W", "6,133", "15,331"],
        ["West", "7,151", "8,167", "9,187", "24,505"],
        ["Total", "12,279", "15,327", "18,399", "46,005"],
    ];
    // 15,331 - 4,091 - 6,133, and 15,327 - 2,053 - 8,167.
    let secret = ["5,107"];
    let selected = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
    let result = read(&[page(&rows)], &selected);
    assert!(!gives_away(&result, &secret));
    let outcome = result.unwrap();
    assert_eq!(outcome.suppressed_cells_count, 1);
    assert_eq!(
        outcome.accepted_rows[1].cells["B"],
        CellValue::Absent {
            raw_token: "W".into(),
            reason: AbsenceReason::AgencySuppressed,
        }
    );
    let margins = &provenance(&outcome).margins;
    assert_eq!(
        lines_with(margins, PdfVerdict::SuppressedInMargin),
        [PdfLine::Row(2), PdfLine::Column("B".into())]
    );
    assert_eq!(lines_with(margins, PdfVerdict::Match).len(), 6);
    assert!(margins.lines.iter().all(|line| line.difference.is_none()));
    assert_eq!(margins.evidence, PdfMarginEvidence::Partial);

    // A refusal keeps it too. Here a printed cell elsewhere is wrong by one.
    let mut wrong = rows;
    wrong[2][3] = "9,188";
    let result = read(&[page(&wrong)], &selected);
    assert!(!gives_away(&result, &secret));
    let margins = *result.unwrap_err().margins.unwrap();
    assert_eq!(
        lines_with(&margins, PdfVerdict::Mismatch),
        [PdfLine::Row(3), PdfLine::Column("C".into())]
    );
    assert!(margins.lines.iter().all(|line| line.difference.is_none()));

    // The control: a reader that adds the line up all the same, with nothing for the W, gives it away,
    // and the search finds it.
    let mut planted = rows;
    planted[1][2] = "0";
    assert!(gives_away(&read(&[page(&planted)], &selected), &secret));
}

/// The table of BD-019.09. No line has exactly one withheld cell, and still the printed totals fix the
/// third cell of the first row. The reader gives out the printed cells and says nothing about the rest.
#[test]
fn a_cell_that_the_other_figures_fix_is_not_computed() {
    let names = ["A", "B", "C", "D", "TONS"];
    let rows = [
        ["North", "W", "W", "W", "7", "15,000,066"],
        ["South", "W", "W", "8", "9", "15,000,029"],
        ["West", "5", "6", "W", "W", "12,000,051"],
        ["East", "3", "4", "W", "W", "3,000,013"],
        [
            "Total",
            "11,000,048",
            "13,000,030",
            "17,000,033",
            "4,000,048",
            "45,000,159",
        ],
    ];
    let selected = selection(&names, both_ways(&names, PdfRounding::Exact));
    let result = read(&[page(&rows)], &selected);
    // Columns A and B less row South is what row North has in A and B: 9,000,048. The rest is C.
    assert_eq!(
        11_000_048 - 3 - 5 + 13_000_030 - 4 - 6 - (15_000_029 - 8 - 9),
        9_000_048
    );
    let fixed = ["6,000,011"];
    assert_eq!(15_000_066 - 7 - 9_000_048, 6_000_011);
    let others = [
        "4,000,037",
        "5,000,011",
        "7,000,003",
        "8,000,009",
        "9,000,011",
        "3,000,029",
        "2,000,003",
        "1,000,003",
    ];
    assert!(!gives_away(&result, &fixed));
    assert!(!gives_away(&result, &others));
    let outcome = result.unwrap();
    let margins = &provenance(&outcome).margins;
    // Only the total row and the total column hold no withheld cell.
    assert_eq!(
        lines_with(margins, PdfVerdict::Match),
        [PdfLine::Row(5), PdfLine::Column("TONS".into())]
    );
    assert_eq!(
        lines_with(margins, PdfVerdict::SuppressedInMargin).len(),
        4 + 4
    );
    assert_eq!(outcome.suppressed_cells_count, 9);
}

#[test]
fn a_table_without_totals_is_read_and_proves_nothing() {
    let selected = selection(&NAMES, None);
    let mut rows = THREE_BY_THREE[..3].to_vec();
    rows[1][2] = "6";
    let outcome = read(&[page(&rows)], &selected).unwrap();
    assert_eq!(outcome.report.rows_accepted, 3);
    let margins = &provenance(&outcome).margins;
    assert_eq!(margins.evidence, PdfMarginEvidence::NoMarginEvidence);
    assert!(margins.lines.is_empty());
    assert!(!outcome.headers.iter().any(|name| name == "ROW_KIND"));
}

#[test]
fn an_extractor_that_is_missing_other_or_unwell_refuses() {
    let selected = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
    let run = |first: &str, extractor: Option<PdfExtractorPin>| {
        refusal(quarantine_bytes(
            "usgs.mis_conagg",
            &dialect_of("usgs.mis_conagg"),
            &document(first, &[page(&THREE_BY_THREE)]),
            &options(&selected, extractor),
        ))
    };
    let changed = |change: fn(&mut PdfExtractorPin)| {
        let mut pin = stand_in();
        change(&mut pin);
        Some(pin)
    };
    let missing = ("FQUARRY-REF-235".into(), 5, "pdf_extractor_missing".into());
    assert_eq!(run("%PDF-invented", None), missing);
    let absent = |pin: &mut PdfExtractorPin| pin.program += ".absent";
    assert_eq!(run("%PDF-invented", changed(absent)), missing);
    let absent = |pin: &mut PdfExtractorPin| pin.library += ".absent";
    assert_eq!(run("%PDF-invented", changed(absent)), missing);

    // Given this document the stand-in would fail. It is not started.
    let other = (
        "FQUARRY-REF-232".into(),
        8,
        "pdf_extractor_digest_mismatch".into(),
    );
    let pin = |pin: &mut PdfExtractorPin| pin.program_sha256 = sha256_wire_digest(b"another");
    assert_eq!(run("%PDF-fails", changed(pin)), other);
    let pin = |pin: &mut PdfExtractorPin| pin.library_sha256 = sha256_wire_digest(b"another");
    assert_eq!(run("%PDF-fails", changed(pin)), other);

    let unwell = |reason: &str| ("FQUARRY-REF-261".to_owned(), 8, reason.to_owned());
    for first in ["%PDF-fails", "%PDF-complains"] {
        assert_eq!(run(first, Some(stand_in())), unwell("pdf_extractor_failed"));
    }
    let mut flood = document("%PDF-invented", &[page(&THREE_BY_THREE)]);
    flood.resize(9 * 1024 * 1024, b'\n');
    let flooded = quarantine_bytes(
        "usgs.mis_conagg",
        &dialect_of("usgs.mis_conagg"),
        &flood,
        &options(&selected, Some(stand_in())),
    );
    assert_eq!(refusal(flooded), unwell("pdf_text_budget_exceeded"));
}

#[test]
fn a_page_that_differs_from_its_description_is_refused_whole() {
    type Change = fn(&mut Words, &mut PdfTableSelection);
    fn remove(words: &mut Words, text: &str) {
        let at = words.iter().position(|word| word.2 == text).unwrap();
        words.remove(at);
    }
    fn replace(words: &mut Words, from: &str, to: &str) {
        words.iter_mut().find(|word| word.2 == from).unwrap().2 = to.into();
    }
    let cases: [(&str, Change); 17] = [
        ("pdf_heading_not_found_once", |words, _| {
            replace(words, "tonnage", "tons");
        }),
        ("pdf_heading_not_found_once", |words, _| {
            words.extend(line(30, 40, HEADING));
        }),
        ("pdf_column_headings_not_found_once", |_, selected| {
            selected.header_end = "State B A".into();
        }),
        ("pdf_table_end_not_found", |words, _| {
            replace(words, "*", "#")
        }),
        // From 185 to 210 points, where one column ends and the next begins at 190.
        ("pdf_word_outside_columns", |words, _| {
            words.push((185, 90, "12345".into()));
        }),
        ("pdf_word_outside_columns", |words, _| {
            words.push((500, 90, "1".into()));
        }),
        // Halfway between two rows.
        ("pdf_word_outside_rows", |words, _| {
            words.push((140, 96, "1".into()));
        }),
        // Without its total the row would be lost.
        ("pdf_word_outside_rows", |words, _| {
            words.retain(|word| (word.0, word.1) != (320, 102));
        }),
        ("pdf_rows_too_close", |words, _| {
            words.push((340, 102, "1".into()));
        }),
        ("pdf_cell_empty", |words, _| remove(words, "5")),
        ("pdf_cell_does_not_fit", |words, _| {
            replace(words, "5", "5a")
        }),
        ("pdf_cell_does_not_fit", |words, _| {
            replace(words, "5", "5.0");
        }),
        ("pdf_total_row_not_found_once_at_the_end", |words, _| {
            replace(words, "West", "Total");
        }),
        ("pdf_total_row_not_found_once_at_the_end", |words, _| {
            replace(words, "Total", "Sum");
        }),
        ("pdf_page_missing", |_, selected| selected.last_page = 2),
        ("pdf_text_column_not_registered", |_, selected| {
            selected.columns[0].output_header = Some("PLACE".into());
        }),
        ("pdf_mark_is_a_suppression_token", |_, selected| {
            selected.no_figure = vec!["W".into()];
        }),
    ];
    for (reason, change) in cases {
        let mut words = page(&THREE_BY_THREE);
        let mut selected = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
        change(&mut words, &mut selected);
        let expected = ("FQUARRY-REF-261".to_owned(), 8, reason.to_owned());
        assert_eq!(refusal(read(&[words], &selected)), expected);
    }
}

#[test]
fn codes_flags_and_missing_figures_of_a_table_over_two_pages_keep_their_meaning() {
    let column = |left, right, content, name: Option<&str>| PdfColumn {
        left,
        right,
        content,
        output_header: name.map(Into::into),
        unit: None,
    };
    let selected = PdfTableSelection {
        last_page: 2,
        heading: "Table {n}. Invented ratings".into(),
        first_number: Some(4),
        header_end: "Pit Producer Material".into(),
        ends: vec!["* means".into()],
        columns: vec![
            column(0, 13_000, PdfContent::NotExtracted, None),
            column(13_000, 19_000, PdfContent::Code, Some("PRODUCER_CODE")),
            column(19_000, 25_000, PdfContent::Code, Some("MATERIAL_CODE")),
            column(25_000, 31_000, PdfContent::Letter, Some("SAC")),
            column(31_000, 37_000, PdfContent::Integer, Some("RSLA")),
            column(37_000, 43_000, PdfContent::Decimal, Some("COTE_RAW")),
        ],
        row_column: "PRODUCER_CODE".into(),
        no_figure: vec!["-".into()],
        flag: Some("*".into()),
        ..selection(&NAMES, None)
    };
    let sheet = |number: u32, rows: &[[&str; 6]]| {
        let mut words = [
            line(50, 40, &format!("Table {number}. Invented ratings")),
            line(70, 40, "Pit Producer Material"),
        ]
        .concat();
        for (index, row) in rows.iter().enumerate() {
            let top = 100 + 30 * index as u32;
            // A name on two lines, above and below the middle of its row.
            words.extend(line(top - 6, 40, row[0]));
            words.extend(line(top + 6, 40, "Pit"));
            for (at, cell) in row[1..].iter().enumerate() {
                words.extend(line(top, 140 + 60 * at as u32, cell));
            }
        }
        words.extend(line(300, 40, "* means that somebody else measured it"));
        words
    };
    let pages = [
        sheet(
            4,
            &[
                ["Invented North", "0012345", "018,019", "B", "31 *", "4.2*"],
                ["Invented South", "012345", "018", "A", "7", "-"],
            ],
        ),
        sheet(5, &[["Invented West", "0012346", "041", "S", "-", "10.0"]]),
    ];
    let run = |pages: &[Words]| {
        quarantine_bytes(
            "txdot.crsqc",
            &dialect_of("txdot.crsqc"),
            &document("%PDF-invented", pages),
            &options(&selected, Some(stand_in())),
        )
    };
    let outcome = run(&pages).unwrap();
    let rows = &outcome.accepted_rows;
    let codes: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| (text(row, "PRODUCER_CODE"), text(row, "MATERIAL_CODE")))
        .collect();
    let expected = [
        ("0012345", "018,019"),
        ("012345", "018"),
        ("0012346", "041"),
    ];
    assert_eq!(codes, expected);
    assert_eq!(text(&rows[0], "SAC"), "B");
    // A flagged figure is not a plain number, and the flag stays on its own cell.
    assert_eq!(text(&rows[0], "RSLA"), "31*");
    assert_eq!(text(&rows[0], "COTE_RAW"), "4.2*");
    assert_eq!(
        rows[1].cells["RSLA"],
        CellValue::Integer {
            value: 7,
            unit_native: "count".into(),
        }
    );
    let none = CellValue::Absent {
        raw_token: "-".into(),
        reason: AbsenceReason::NotObservable,
    };
    assert_eq!(rows[1].cells["COTE_RAW"], none);
    assert_eq!(rows[2].cells["RSLA"], none);
    let from = provenance(&outcome);
    assert_eq!(from.rows_per_page, [2, 1]);
    // Two words and "Pit" for each of the three rows.
    assert_eq!(from.words_not_extracted, 9);
    let counts: BTreeMap<&str, (u64, u64)> = from
        .columns
        .iter()
        .map(|count| (count.column.as_str(), (count.printed, count.no_figure)))
        .collect();
    assert_eq!(counts["RSLA"], (2, 1));
    assert_eq!(counts["SAC"], (3, 0));

    // The second page must hold the next table, not any table.
    let swapped = run(&[pages[1].clone(), pages[0].clone()]);
    assert_eq!(refusal(swapped).2, "pdf_heading_not_found_once");
}

#[test]
fn a_pdf_needs_its_own_selection_and_dialect() {
    let selected = selection(&NAMES, None);
    let raw = document("%PDF-invented", &[page(&THREE_BY_THREE[..3])]);
    let run = |source: &str, raw: &[u8], given: &QuarantineOptions| {
        refusal(quarantine_bytes(source, &dialect_of(source), raw, given)).2
    };
    let given = options(&selected, Some(stand_in()));
    let usgs = "usgs.mis_conagg";
    assert_eq!(run(usgs, b"STATE,TONS\n", &given), "input_is_not_a_pdf");
    assert_eq!(
        run(usgs, &raw, &QuarantineOptions::default()),
        "missing_pdf_table_selection"
    );
    assert_eq!(
        run("va.dmm", &raw, &given),
        "pdf_table_requires_registered_pdf_dialect"
    );
    let both = QuarantineOptions {
        workbook: Some(WorkbookSelection {
            sheet: "2025".into(),
            header_row: 1,
            first_data_row: 2,
            last_data_row: 3,
            columns: Vec::new(),
            repeated_tables: None,
        }),
        ..given
    };
    assert_eq!(
        run(usgs, &raw, &both),
        "conflicting_native_table_selections"
    );
}

/// The executable has only the pinned extractor. What it answers to a file that is not really a PDF
/// depends on what this computer has at the pinned path, and it is a refusal in every case.
#[test]
fn the_worker_answers_with_a_typed_refusal() {
    let raw = document("%PDF-invented", &[page(&THREE_BY_THREE)]);
    let selected = selection(&NAMES, both_ways(&NAMES, PdfRounding::Exact));
    let temp = tempdir().unwrap();
    let path = temp.path().join("invented.pdf");
    fs::write(&path, &raw).unwrap();
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "usgs.mis_conagg".into(),
        dialect_id: "usgs_mis_pdf_v1".into(),
        content_sha256: sha256_wire_digest(&raw),
        dialect_registry_sha256: sha256_wire_digest(DIALECTS.as_bytes()),
        check_pii: true,
        workbook: None,
        json_table: None,
        pdf_table: Some(selected.clone()),
    };
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
        .args(["--file", path.to_str().unwrap()])
        .args(["--source", &request.source_id])
        .args(["--dialect", &request.dialect_id])
        .args(["--content-sha256", request.content_sha256.as_str()])
        .args([
            "--registry-sha256",
            request.dialect_registry_sha256.as_str(),
        ])
        .arg("--check-pii")
        .args([
            "--pdf-table-json",
            &serde_json::to_string(&selected).unwrap(),
        ])
        .output()
        .unwrap();
    assert!(output.stderr.is_empty());
    let reply =
        decode_worker_reply(&output.stdout, &request, output.status.code().unwrap()).unwrap();
    let QuarantineWorkerResult::Refused { refusal } = reply.result else {
        panic!("the worker accepted a file that is not a PDF");
    };
    let pin = registry().pdf_extractor.unwrap();
    let files = [
        (&pin.program, &pin.program_sha256),
        (&pin.library, &pin.library_sha256),
    ]
    .map(|(path, digest)| (fs::read(path).ok(), digest));
    let expected = if files[0].0.is_none() {
        (5, "pdf_extractor_missing")
    } else if files
        .iter()
        .all(|(bytes, digest)| bytes.as_deref().map(sha256_wire_digest).as_ref() == Some(digest))
    {
        (8, "pdf_extractor_failed")
    } else if files[1].0.is_none()
        && files[0].0.as_deref().map(sha256_wire_digest).as_ref() == Some(files[0].1)
    {
        (5, "pdf_extractor_missing")
    } else {
        (8, "pdf_extractor_digest_mismatch")
    };
    assert_eq!((refusal.exit_code, refusal.reason.as_str()), expected);
    assert_eq!(refusal.margins, None);
}

/// Reads a captured document from the mirror's store with the pinned extractor. Nothing here prints a
/// cell: a failure shows counts, digests, printed totals or a refusal reason.
fn captured(source: &str, digest: &str, table: &str) -> QuarantineOutcome {
    let store = std::env::var("FQUARRY_MIRROR_CAS").expect("FQUARRY_MIRROR_CAS names the store");
    let raw = fs::read(Path::new(&store).join(&digest[..2]).join(digest)).unwrap();
    assert_eq!(sha256_wire_digest(&raw).as_str(), digest);
    let selected = decode_pdf_table_selection(table.as_bytes()).unwrap();
    let given = options(&selected, registry().pdf_extractor);
    let outcome = quarantine_bytes(source, &dialect_of(source), &raw, &given)
        .unwrap_or_else(|error| panic!("{source}: {error}, {:?}", error.margins));
    assert_eq!(outcome.report.rows_dropped, 0);
    let from = provenance(&outcome);
    assert_eq!(from.document_sha256.as_str(), digest);
    assert_eq!(from.extractor.version, "poppler-26.01.0");
    outcome
}

/// How many cells of a column hold something printed, are withheld, and have no figure.
fn count(outcome: &QuarantineOutcome, name: &str) -> (u64, u64, u64) {
    let mut columns = provenance(outcome).columns.iter();
    let found = columns.find(|count| count.column == name).unwrap();
    (found.printed, found.withheld, found.no_figure)
}

#[test]
#[ignore = "reads a captured document: set FQUARRY_MIRROR_CAS on the mirror host"]
fn captured_oklahoma_products_miss_their_total_by_rounding() {
    let outcome = captured(
        "ok.dom",
        "370d0d6172cc1f12721e9de00056e18322cfbf52fcdf9233b95fb1ebcc12606b",
        include_str!("fixtures/ok_dom_2025_table.json"),
    );
    // The page has eleven products and no counties. They add up to 89,110,303 tons; it prints one less.
    let report = &outcome.report;
    assert_eq!((report.rows_accepted, report.rows_excluded), (11, 1));
    let sum: i128 = outcome
        .accepted_rows
        .iter()
        .map(|row| integer(row, "TONS").unwrap())
        .sum();
    assert_eq!(sum, 89_110_303);
    let margins = &provenance(&outcome).margins;
    assert_eq!(
        lines_with(margins, PdfVerdict::Match),
        [PdfLine::Column("TONS".into())]
    );
    let total = &margins.lines[0];
    assert_eq!(total.printed_total.as_deref(), Some("89110302"));
    assert_eq!(total.difference.as_deref(), Some("1"));
    assert_eq!(total.allowance.as_deref(), Some("6"));
}

#[test]
#[ignore = "reads a captured document: set FQUARRY_MIRROR_CAS on the mirror host"]
fn captured_usgs_table_2_has_43_numeric_states() {
    let outcome = captured(
        "usgs.mis_conagg",
        "22cb8b972f4fab7d356cace493dd1280574a0b5d48e7d045861442721616db68",
        include_str!("fixtures/usgs_mis_2026q2_table_2.json"),
    );
    let report = &outcome.report;
    assert_eq!((report.rows_accepted, report.rows_excluded), (50, 1));
    assert_eq!(count(&outcome, "QTY_2026_Q2"), (43, 3, 4));
    // Three states withhold all ten figures.
    assert_eq!(outcome.suppressed_cells_count, 30);
    let withheld: Vec<&str> = outcome
        .accepted_rows
        .iter()
        .filter(|row| {
            matches!(&row.cells["QTY_2026_Q2"], CellValue::Absent { raw_token, reason }
                if raw_token == "W" && *reason == AbsenceReason::AgencySuppressed)
        })
        .map(|row| text(row, "STATE"))
        .collect();
    assert_eq!(withheld, ["Delaware", "Louisiana", "Nebraska"]);
    let first = &outcome.accepted_rows[0];
    assert_eq!(text(first, "STATE"), "Alabama");
    assert_eq!(
        first.cells["QTY_2026_Q2"],
        CellValue::Integer {
            value: 10_700,
            unit_native: "thousand_mt".into(),
        }
    );
    let margins = &provenance(&outcome).margins;
    assert!(lines_with(margins, PdfVerdict::Mismatch).is_empty());
    // 43 states and the total row, over the four quarters of 2025.
    assert_eq!(lines_with(margins, PdfVerdict::Match).len(), 44);
    assert_eq!(lines_with(margins, PdfVerdict::NoFigure).len(), 4);
    // Three states and all eight columns.
    let suppressed = lines_with(margins, PdfVerdict::SuppressedInMargin);
    assert_eq!(suppressed.len(), 3 + 8);
    assert!(margins.lines.iter().all(|line| line.difference.is_none()));
}

#[test]
#[ignore = "reads a captured document: set FQUARRY_MIRROR_CAS on the mirror host"]
fn captured_usgs_table_4_adds_up_to_the_nation() {
    let outcome = captured(
        "usgs.mis_conagg",
        "22cb8b972f4fab7d356cace493dd1280574a0b5d48e7d045861442721616db68",
        include_str!("fixtures/usgs_mis_2026q2_table_4.json"),
    );
    let report = &outcome.report;
    assert_eq!((report.rows_accepted, report.rows_excluded), (50, 1));
    // Nothing is withheld. Eight states are not in the quarterly survey.
    assert_eq!(outcome.suppressed_cells_count, 0);
    assert_eq!(count(&outcome, "QTY_2026_Q2"), (42, 0, 8));
    assert_eq!(count(&outcome, "QTY_2025"), (50, 0, 0));
    let year = |row| integer(row, "QTY_2025").unwrap();
    let sum: i128 = outcome.accepted_rows.iter().map(year).sum();
    assert_eq!(sum, 922_997);
    let margins = &provenance(&outcome).margins;
    let total = margins.lines.iter();
    let total = total.filter(|line| line.line == PdfLine::Column("QTY_2025".into()));
    let total: Vec<_> = total.collect();
    assert_eq!(total.len(), 1);
    assert_eq!(total[0].verdict, PdfVerdict::Match);
    assert_eq!(total[0].printed_total.as_deref(), Some("923000"));
    assert_eq!(total[0].difference.as_deref(), Some("-3"));
    // 42 states and the total row over the four quarters, and the two columns of the whole year.
    assert_eq!(lines_with(margins, PdfVerdict::Match).len(), 42 + 1 + 2);
    assert_eq!(lines_with(margins, PdfVerdict::NoFigure).len(), 8 + 6);
}

/// A rating without its project flag, or `None` where there is no figure.
fn rating(row: &QuarantinedRow, name: &str) -> Option<i128> {
    match &row.cells[name] {
        CellValue::Integer { value, .. } => Some(*value),
        CellValue::Text { value } => value.as_untrusted().strip_suffix('*')?.parse().ok(),
        _ => None,
    }
}

#[test]
#[ignore = "reads two captured documents: set FQUARRY_MIRROR_CAS on the mirror host"]
fn captured_texas_catalogs_reproduce_the_comparison_of_bd_021_07() {
    let bituminous = "67a9735a30b9f03ac273d2e431181e307629abb119e46d1d1d3709016191d1ba";
    let source = "txdot.brsqc";
    let table = include_str!("fixtures/txdot_brsqc_2026_tables_1_9.json");
    let main = captured(source, bituminous, table);
    let table = include_str!("fixtures/txdot_brsqc_2026_table_10.json");
    let microsurfacing = captured(source, bituminous, table);
    let table = include_str!("fixtures/txdot_brsqc_2026_table_11.json");
    let lightweight = captured(source, bituminous, table);
    let rows = [&main, &microsurfacing, &lightweight].map(|table| table.report.rows_accepted);
    assert_eq!(rows, [122, 3, 2]);
    assert_eq!(
        provenance(&main).rows_per_page,
        [14, 13, 14, 14, 14, 14, 14, 14, 11]
    );
    let concrete = captured(
        "txdot.crsqc",
        "79906cfa38dd08e720fa33b24f136d94cf06de83aa0c4c27982ac69b539fb58f",
        include_str!("fixtures/txdot_crsqc_2026_table.json"),
    );
    // The plan counts 204: one more row has a producer code of six digits, not seven.
    assert_eq!(concrete.report.rows_accepted, 205);
    let short = concrete.accepted_rows.iter();
    let short = short.filter(|row| text(row, "PRODUCER_CODE").len() == 6);
    assert_eq!(short.count(), 1);
    for (name, printed) in [
        ("RSLA", 150),
        ("RSSM", 150),
        ("RSMD", 150),
        ("CA_RSAI", 150),
        ("COTE_RAW", 145),
        ("FA_RSAI", 170),
    ] {
        assert_eq!(
            count(&concrete, name),
            (printed, 0, 205 - printed),
            "{name}"
        );
    }

    let by_code: BTreeMap<(&str, &str), &QuarantinedRow> = main
        .accepted_rows
        .iter()
        .map(|row| {
            (
                (text(row, "PRODUCER_CODE"), text(row, "MATERIAL_CODE")),
                row,
            )
        })
        .collect();
    let mut keys = 0;
    let mut differ = [0; 3];
    let mut any = 0;
    let mut same = Vec::new();
    for row in &concrete.accepted_rows {
        // A concrete row may list several materials.
        for material in text(row, "MATERIAL_CODE").split(',') {
            let key = (text(row, "PRODUCER_CODE"), material);
            let Some(other) = by_code.get(&key) else {
                continue;
            };
            let left = ["RSLA", "RSMD", "CA_RSAI"].map(|name| rating(row, name));
            let right = ["RSLA", "RSMD", "RSAI"].map(|name| rating(other, name));
            if left.iter().chain(&right).any(Option::is_none) {
                continue;
            }
            keys += 1;
            for (at, count) in differ.iter_mut().enumerate() {
                *count += u32::from(left[at] != right[at]);
            }
            any += u32::from(left != right);
            if left == right {
                same.push((key, left.map(Option::unwrap)));
            }
            if key == ("0050317", "018") {
                assert_eq!(text(other, "RSSHM"), "31*");
                assert_eq!(text(other, "RSSST"), "36*");
                assert_eq!(integer(row, "RSSM"), Some(12));
            }
        }
    }
    assert_eq!((keys, differ, any), (65, [57, 50, 54], 64));
    assert_eq!(same, [(("1504610", "018"), [26, 22, 3])]);
}
