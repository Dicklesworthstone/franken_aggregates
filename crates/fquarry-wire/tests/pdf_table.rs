#![forbid(unsafe_code)]
//! What crosses the worker boundary about a PDF table (BD-019.06): the description of the table, and the
//! counts and totals that come back. The replies are invented; no PDF is read here.

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::pdf_table::{
    MAX_PDF_COLUMNS, MAX_PDF_TOTAL_LINES, PdfColumn, PdfColumnCount, PdfColumnTotal, PdfContent,
    PdfExtractorIdentity, PdfLine, PdfLineReport, PdfMarginEvidence, PdfMarginReport, PdfPlace,
    PdfRounding, PdfRowTotal, PdfTableProvenance, PdfTableSelection, PdfTotals, PdfVerdict,
    decode_pdf_table_selection,
};
use fquarry_wire::corpus::quarantine_worker::{
    PDF_TOTALS_MISMATCH, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRefusal, QuarantineWorkerReply,
    QuarantineWorkerRequest, QuarantineWorkerResult, QuarantineWorkerSummary, decode_worker_reply,
};
use fquarry_wire::corpus::{QuarantineReportWire, sha256_wire_digest};

fn column(left: u32, content: PdfContent, name: &str) -> PdfColumn {
    PdfColumn {
        left,
        right: left + 1_000,
        content,
        output_header: Some(name.into()),
        unit: None,
    }
}

/// `STATE`, then `names` as whole numbers. The last one is the total of the others, and the row "Total"
/// holds the totals of all of them.
fn selection(names: &[String]) -> PdfTableSelection {
    let mut columns = vec![column(0, PdfContent::Label, "STATE")];
    for (index, name) in names.iter().enumerate() {
        columns.push(column(
            1_000 * (index as u32 + 1),
            PdfContent::Integer,
            name,
        ));
    }
    let (total, addends) = names.split_last().unwrap();
    PdfTableSelection {
        first_page: 3,
        last_page: 3,
        heading: "Table 2. Invented tonnage".into(),
        first_number: None,
        header_end: "State A B".into(),
        ends: vec!["* Invented".into()],
        columns,
        row_column: total.clone(),
        row_tolerance: 400,
        no_figure: vec!["(5)".into()],
        flag: None,
        totals: Some(PdfTotals {
            row: Some(PdfRowTotal {
                addends: addends.to_vec(),
                total: total.clone(),
            }),
            column: Some(PdfColumnTotal {
                label: "Total".into(),
                columns: names.to_vec(),
            }),
            rounding: PdfRounding::Exact,
        }),
    }
}

fn names() -> Vec<String> {
    ["A", "B", "TONS"].map(String::from).to_vec()
}

fn matches(line: PdfLine, printed_total: &str) -> PdfLineReport {
    PdfLineReport {
        line,
        verdict: PdfVerdict::Match,
        printed_total: Some(printed_total.into()),
        difference: Some("0".into()),
        allowance: Some("0".into()),
    }
}

/// An answer for `rows` rows, of which the last is the total row. Every line matches.
fn reply(selection: PdfTableSelection, rows: u64, printed_total: &str) -> QuarantineWorkerReply {
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "usgs.mis_conagg".into(),
        dialect_id: "usgs_mis_pdf_v1".into(),
        content_sha256: sha256_wire_digest(b"invented document"),
        dialect_registry_sha256: sha256_wire_digest(b"invented registry"),
        check_pii: true,
        workbook: None,
        json_table: None,
        pdf_table: Some(selection.clone()),
    };
    let mut report = QuarantineReportWire {
        source_id: request.source_id.clone(),
        dialect_id: request.dialect_id.clone(),
        rows_in: rows,
        rows_accepted: rows - 1,
        rows_quarantined: 0,
        rows_excluded: 1,
        rows_dropped: 0,
        structural_subtotals_tagged: 1,
        duplicate_candidates_flagged: 0,
        pii_tokens_detected: 0,
        quarantine_sha256: WireDigest::parse_hex(&"0".repeat(64)).unwrap(),
    };
    report.quarantine_sha256 = report.compute_report_sha256().unwrap();
    let totals = selection.totals.as_ref().unwrap();
    let columns = &totals.column.as_ref().unwrap().columns;
    let lines = (1..=rows)
        .map(PdfLine::Row)
        .chain(columns.iter().cloned().map(PdfLine::Column))
        .map(|line| matches(line, printed_total))
        .collect();
    let counts = selection.extracted().map(|(name, _)| PdfColumnCount {
        column: name.into(),
        printed: rows - 1,
        withheld: 0,
        no_figure: 0,
    });
    let table = PdfTableProvenance {
        document_sha256: request.content_sha256.clone(),
        extractor: PdfExtractorIdentity {
            version: "invented-1.0".into(),
            program_sha256: sha256_wire_digest(b"invented program"),
            library_sha256: sha256_wire_digest(b"invented library"),
        },
        text_sha256: sha256_wire_digest(b"invented words"),
        rows_per_page: vec![rows],
        words_not_extracted: 0,
        columns: counts.collect(),
        margins: PdfMarginReport {
            evidence: PdfMarginEvidence::Crossed,
            lines,
            suspect: None,
        },
    };
    let summary = QuarantineWorkerSummary {
        report,
        suppressed_cells_count: 0,
        accepted_tons_sum: "45".into(),
        parsed_ole2_biff8: false,
        zip_member: None,
        workbook: None,
        biff8_workbook: None,
        json_table: None,
        pdf_table: Some(table),
        unescaped_quoting: None,
    };
    QuarantineWorkerReply {
        request,
        result: QuarantineWorkerResult::Accepted {
            summary: Box::new(summary),
        },
    }
}

fn table(reply: &mut QuarantineWorkerReply) -> &mut PdfTableProvenance {
    match &mut reply.result {
        QuarantineWorkerResult::Accepted { summary } => summary.pdf_table.as_mut().unwrap(),
        QuarantineWorkerResult::Refused { .. } => unreachable!(),
    }
}

/// The refusal of the same table with one wrong cell, in row 2 and column B.
fn mismatch() -> QuarantineWorkerReply {
    let mut answer = reply(selection(&names()), 4, "15");
    let mut margins = table(&mut answer).margins.clone();
    for line in &mut margins.lines {
        if [PdfLine::Row(2), PdfLine::Column("B".into())].contains(&line.line) {
            line.verdict = PdfVerdict::Mismatch;
            line.difference = Some("1".into());
        }
    }
    margins.suspect = Some(PdfPlace {
        row: 2,
        column: "B".into(),
    });
    answer.result = QuarantineWorkerResult::Refused {
        refusal: QuarantineWorkerRefusal {
            code: "FQUARRY-REF-261".into(),
            exit_code: 8,
            guard: "G-DATA-QUAR".into(),
            reason: PDF_TOTALS_MISMATCH.into(),
            margins: Some(margins),
        },
    };
    answer
}

fn refusal(reply: &mut QuarantineWorkerReply) -> &mut QuarantineWorkerRefusal {
    match &mut reply.result {
        QuarantineWorkerResult::Refused { refusal } => refusal,
        QuarantineWorkerResult::Accepted { .. } => unreachable!(),
    }
}

fn decodes(reply: &QuarantineWorkerReply) -> bool {
    let bytes = serde_json::to_vec(reply).unwrap();
    let exit = i32::from(reply.exit_code());
    match decode_worker_reply(&bytes, &reply.request, exit) {
        Ok(decoded) => {
            assert_eq!(&decoded, reply);
            true
        }
        Err(_) => false,
    }
}

#[test]
fn an_answer_must_agree_with_itself_and_with_its_selection() {
    let right = reply(selection(&names()), 4, "15");
    assert!(decodes(&right));
    type Change = fn(&mut PdfTableProvenance);
    let forged: [(&str, Change); 19] = [
        ("another document", |table| {
            table.document_sha256 = sha256_wire_digest(b"another");
        }),
        ("no extractor digest", |table| {
            table.extractor.program_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap();
        }),
        ("no extractor version", |table| {
            table.extractor.version.clear();
        }),
        ("a page too many", |table| table.rows_per_page = vec![2, 2]),
        ("a row too many", |table| table.rows_per_page = vec![5]),
        ("a column missing", |table| {
            table.columns.pop();
        }),
        ("a column renamed", |table| {
            table.columns[1].column = "C".into();
        }),
        ("a cell not counted", |table| table.columns[1].printed = 2),
        ("a cell counted twice", |table| {
            table.columns[1].withheld = 1;
        }),
        ("a line missing", |table| {
            table.margins.lines.pop();
        }),
        ("lines in another order", |table| {
            table.margins.lines.swap(0, 1);
        }),
        ("a mismatch that was accepted", |table| {
            table.margins.lines[0].verdict = PdfVerdict::Mismatch;
        }),
        ("a suspect without a mismatch", |table| {
            table.margins.suspect = Some(PdfPlace {
                row: 1,
                column: "A".into(),
            });
        }),
        ("a match without an allowance", |table| {
            table.margins.lines[0].allowance = None;
        }),
        ("an allowance that is no half", |table| {
            table.margins.lines[0].allowance = Some("6.4".into());
        }),
        ("a difference that is no number", |table| {
            table.margins.lines[0].difference = Some("about 1".into());
        }),
        ("checked lines called no evidence", |table| {
            table.margins.evidence = PdfMarginEvidence::NoMarginEvidence;
        }),
        ("a sum over a withheld cell", |table| {
            table.margins.lines[1].verdict = PdfVerdict::SuppressedInMargin;
        }),
        // The other lines' differences say how far the withheld cell can be from a guess.
        ("differences beside a withheld cell", |table| {
            let line = &mut table.margins.lines[1];
            line.verdict = PdfVerdict::SuppressedInMargin;
            line.difference = None;
            line.allowance = None;
        }),
    ];
    for (what, change) in forged {
        let mut answer = right.clone();
        change(table(&mut answer));
        assert!(!decodes(&answer), "{what}");
    }

    // With a withheld cell, no line has a difference.
    let mut withheld = right.clone();
    let margins = &mut table(&mut withheld).margins;
    for line in &mut margins.lines {
        line.difference = None;
    }
    margins.lines[1].verdict = PdfVerdict::SuppressedInMargin;
    margins.lines[1].allowance = None;
    assert!(decodes(&withheld));

    // An answer about a table that nobody asked for, and a request that got none.
    let mut unasked = right.clone();
    unasked.request.pdf_table = None;
    assert!(!decodes(&unasked));
    let mut unanswered = right;
    let QuarantineWorkerResult::Accepted { summary } = &mut unanswered.result else {
        unreachable!()
    };
    summary.pdf_table = None;
    assert!(!decodes(&unanswered));
}

#[test]
fn only_a_table_that_contradicts_its_totals_comes_back_with_them() {
    assert!(decodes(&mismatch()));
    let mut unexplained = mismatch();
    refusal(&mut unexplained).margins = None;
    assert!(!decodes(&unexplained));
    let mut other_reason = mismatch();
    refusal(&mut other_reason).reason = "pdf_cell_empty".into();
    assert!(!decodes(&other_reason));
    refusal(&mut other_reason).margins = None;
    assert!(decodes(&other_reason));
    // Totals that all match are no ground for refusal.
    let mut no_mismatch = mismatch();
    let mut accepted = reply(selection(&names()), 4, "15");
    refusal(&mut no_mismatch).margins = Some(table(&mut accepted).margins.clone());
    assert!(!decodes(&no_mismatch));
    let mut elsewhere = mismatch();
    let margins = refusal(&mut elsewhere).margins.as_mut().unwrap();
    margins.suspect.as_mut().unwrap().column = "STATE".into();
    assert!(!decodes(&elsewhere));
}

/// 64 columns and 300 lines, figures of 15 digits, and names that fill most of what a selection may hold.
#[test]
fn the_largest_answer_fits_its_budget() {
    let long: Vec<String> = (1..MAX_PDF_COLUMNS)
        .map(|index| format!("INVENTED_TONS_{index:02}"))
        .collect();
    let rows = MAX_PDF_TOTAL_LINES - long.len();
    let mut answer = reply(selection(&long), rows as u64, "123456789012345");
    for line in &mut table(&mut answer).margins.lines {
        line.difference = Some("-12345678901234".into());
        line.allowance = Some("12345678901234.5".into());
    }
    let request = answer.request.pdf_table.as_ref().unwrap();
    let request = serde_json::to_vec(request).unwrap();
    assert!(request.len() > 7 * 1024);
    assert!(decode_pdf_table_selection(&request).is_ok());
    assert!(decodes(&answer));

    // One line more is refused by rule, not by the budget.
    let more = reply(selection(&long), rows as u64 + 1, "1");
    assert!(!decodes(&more));
}

#[test]
fn a_description_is_complete_ordered_and_unambiguous() {
    let decode = |selection: &PdfTableSelection| {
        decode_pdf_table_selection(&serde_json::to_vec(selection).unwrap())
    };
    let right = selection(&names());
    assert_eq!(decode(&right).unwrap(), right);
    type Change = fn(&mut PdfTableSelection);
    let wrong: [(&str, Change); 27] = [
        ("page 0", |it| it.first_page = 0),
        ("pages in reverse", |it| it.last_page = 2),
        ("65 pages", |it| it.last_page = 3 + 64),
        ("no heading", |it| it.heading.clear()),
        ("a heading that no line can begin with", |it| {
            it.heading = "Table 2.  Invented".into();
        }),
        ("a number that the heading lacks", |it| {
            it.first_number = Some(1);
        }),
        ("a heading that lacks its number", |it| {
            it.heading = "Table {n}. Invented".into();
        }),
        ("an empty end", |it| it.ends.push(String::new())),
        ("no tolerance", |it| it.row_tolerance = 0),
        ("a figure as a mark for no figure", |it| {
            it.no_figure = vec!["0".into()];
        }),
        ("a mark in two pieces", |it| {
            it.no_figure = vec!["( 5 )".into()];
        }),
        ("no columns", |it| it.columns.clear()),
        ("columns that overlap", |it| it.columns[1].left = 999),
        ("columns in reverse", |it| it.columns.swap(1, 2)),
        ("a column without width", |it| it.columns[1].right = 1_000),
        ("a column without a name", |it| {
            it.columns[1].output_header = None;
        }),
        ("a name for words that are left behind", |it| {
            it.columns[0].content = PdfContent::NotExtracted;
        }),
        ("one name for two columns", |it| {
            it.columns[1].output_header = Some("b".into());
        }),
        ("the name of the total row's mark", |it| {
            it.columns[1].output_header = Some("row_kind".into());
        }),
        ("a unit for a label", |it| {
            it.columns[0].unit = Some("mt".into());
        }),
        ("rows of an unknown column", |it| {
            it.row_column = "C".into();
        }),
        ("a total of an unknown column", |it| {
            totals(it).row.as_mut().unwrap().total = "C".into();
        }),
        ("a total that adds itself", |it| {
            let row = totals(it).row.as_mut().unwrap();
            row.addends.push("TONS".into());
        }),
        ("a total of nothing", |it| {
            totals(it).row.as_mut().unwrap().addends.clear();
        }),
        ("totals in a label column", |it| {
            let down = totals(it).column.as_mut().unwrap();
            down.columns.push("STATE".into());
        }),
        ("totals nowhere", |it| {
            totals(it).row = None;
            totals(it).column = None;
        }),
        ("totals of figures that may carry a flag", |it| {
            it.flag = Some("*".into());
        }),
    ];
    for (what, change) in wrong {
        let mut changed = right.clone();
        change(&mut changed);
        assert!(decode(&changed).is_err(), "{what}");
    }

    let text = serde_json::to_string(&right).unwrap();
    let unknown = text.replacen('{', "{\"adjust\":true,", 1);
    assert!(decode_pdf_table_selection(unknown.as_bytes()).is_err());
    let twice = text.replacen('{', "{\"first_page\":3,", 1);
    assert!(decode_pdf_table_selection(twice.as_bytes()).is_err());
    let padded = format!("{text}{}", " ".repeat(8 * 1024));
    assert!(decode_pdf_table_selection(padded.as_bytes()).is_err());
}

fn totals(selection: &mut PdfTableSelection) -> &mut PdfTotals {
    selection.totals.as_mut().unwrap()
}
