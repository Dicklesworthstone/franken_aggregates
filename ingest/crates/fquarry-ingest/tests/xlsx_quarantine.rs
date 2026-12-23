//! Real SpreadsheetML/OPC containers built from synthetic values. These controls
//! exercise XLSX parsing and the ingest executable, not real-source admission.

use std::fs;
use std::io::{Cursor, Write};
use std::process::Command;

use fquarry_ingest::dialect::{DialectRegistryFile, DialectRow};
use fquarry_ingest::quarantine::{
    CellValue, QuarantineOptions, QuarantineOutcome, QuarantinedRow, quarantine_bytes,
};
use fquarry_ingest::{IngestError, sha256_wire_digest};
use fquarry_wire::corpus::quarantine_worker::{
    PrintedSubtotal, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerReply, QuarantineWorkerRequest,
    QuarantineWorkerResult, RepeatedTables, RepeatedTablesReport, TableSubtotal, WorkbookColumn,
    WorkbookSelection, decode_workbook_selection, decode_worker_reply,
};
use proptest::prelude::*;
use tempfile::tempdir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const DIALECTS: &str = include_str!("../../../../registries/dialects.toml");
const SHEET_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC_REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHARED: &str = r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" uniqueCount="8">
<si><t>Permit</t></si><si><t>Native Tons</t></si><si><t>Operator</t></si>
<si><t>Kind</t></si><si><t>Hours</t></si><si><t>Total Recycling Corp</t></si>
<si><r><t xml:space="preserve">North &amp; </t></r><r><t>"Synthetic",_x000A_Quarry</t></r></si>
<si><t>W</t></si></sst>"#;
const SHEET: &str = r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<sheetData><row r="3">
<c r="A3" t="s"><v>0</v></c><c r="B3" t="s"><v>1</v></c><c r="C3" t="s"><v>2</v></c>
<c r="D3" t="s"><v>3</v></c><c r="E3" t="s"><v>4</v></c></row>
<row r="4" hidden="1"><c r="A4" t="inlineStr"><is><t>P1</t></is></c>
<c r="B4"><v>25.00</v></c><c r="C4" t="s"><v>5</v></c><c r="E4"><v>7</v></c></row>
<row r="5"><c r="A5" t="inlineStr"><is><t>P2</t></is></c>
<c r="B5"><v>1.25E2</v></c><c r="C5" t="s"><v>6</v></c><c r="E5"><v>10</v></c></row>
<row r="7"><c r="A7" t="inlineStr"><is><t>P3</t></is></c>
<c r="B7" t="s"><v>7</v></c><c r="C7" t="s"><v>6</v></c></row>
<row r="8"><c r="B8"><v>150</v></c><c r="D8" t="inlineStr"><is><t>SUBTOTAL</t></is></c>
<c r="E8"><v>17</v></c></row></sheetData></worksheet>"#;
const CSV: &str = "PERMIT_ID,TONS,OPERATOR_NAME,ROW_KIND,HOURS\nP1,25,Total Recycling Corp,,7\nP2,125,\"North & \"\"Synthetic\"\",\nQuarry\",,10\n,,,,\nP3,W,\"North & \"\"Synthetic\"\",\nQuarry\",,\n,150,,SUBTOTAL,17\n";

fn dialect() -> DialectRow {
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS).unwrap();
    registry
        .require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im")
        .unwrap()
        .clone()
}

fn selection() -> WorkbookSelection {
    WorkbookSelection {
        sheet: "2025".into(),
        header_row: 3,
        first_data_row: 4,
        last_data_row: 8,
        columns: [
            ("A", "Permit", "PERMIT_ID"),
            ("B", "Native Tons", "TONS"),
            ("C", "Operator", "OPERATOR_NAME"),
            ("D", "Kind", "ROW_KIND"),
            ("E", "Hours", "HOURS"),
        ]
        .into_iter()
        .map(|(column, expected_header, output_header)| WorkbookColumn {
            column: column.into(),
            expected_header: expected_header.into(),
            output_header: output_header.into(),
        })
        .collect(),
        repeated_tables: None,
    }
}

fn workbook(
    sheet: &str,
    strings: Option<&str>,
    styles: Option<&str>,
    method: CompressionMethod,
) -> Vec<u8> {
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/old.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/xl/worksheets/selected.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#,
    );
    let mut relations = format!(
        r#"<Relationships xmlns="{REL_NS}">
<Relationship Id="old" Type="{DOC_REL_NS}/worksheet" Target="worksheets/old.xml"/>
<Relationship Id="selected" Type="{DOC_REL_NS}/worksheet" Target="worksheets/selected.xml"/>"#
    );
    let mut extra = Vec::new();
    if let Some(strings) = strings {
        types.push_str(r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#);
        relations.push_str(&format!(r#"<Relationship Id="strings" Type="{DOC_REL_NS}/sharedStrings" Target="sharedStrings.xml"/>"#));
        extra.push(("xl/sharedStrings.xml", strings.to_owned()));
    }
    if let Some(styles) = styles {
        types.push_str(r#"<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#);
        relations.push_str(&format!(
            r#"<Relationship Id="styles" Type="{DOC_REL_NS}/styles" Target="styles.xml"/>"#
        ));
        extra.push(("xl/styles.xml", styles.to_owned()));
    }
    types.push_str("</Types>");
    relations.push_str("</Relationships>");
    let entries = [
        ("[Content_Types].xml", types),
        (
            "_rels/.rels",
            format!(
                r#"<Relationships xmlns="{REL_NS}"><Relationship Id="book" Type="{DOC_REL_NS}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml",
            format!(
                r#"<workbook xmlns="{SHEET_NS}" xmlns:r="{DOC_REL_NS}"><sheets><sheet name="2024" sheetId="1" r:id="old"/><sheet name="2025" sheetId="2" r:id="selected"/></sheets></workbook>"#
            ),
        ),
        ("xl/_rels/workbook.xml.rels", relations),
        (
            "xl/worksheets/old.xml",
            format!(
                r#"<worksheet xmlns="{SHEET_NS}"><sheetData><row r="3"><c r="A3" t="inlineStr"><is><t>WRONG_YEAR_HEADER</t></is></c></row></sheetData></worksheet>"#
            ),
        ),
        ("xl/worksheets/selected.xml", sheet.to_owned()),
    ];
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(method);
    for (name, content) in entries.into_iter().chain(extra) {
        writer.start_file(name, options).unwrap();
        writer.write_all(content.as_bytes()).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn parse(raw: &[u8], selected: WorkbookSelection) -> Result<QuarantineOutcome, IngestError> {
    quarantine_bytes(
        "pa.dep_im",
        &dialect(),
        raw,
        &QuarantineOptions {
            workbook: Some(selected),
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
}

fn assert_refuses(sheet: &str, reason: &str) {
    let raw = workbook(sheet, Some(SHARED), None, CompressionMethod::Stored);
    let error = parse(&raw, selection()).unwrap_err();
    assert_eq!(error.code, "FQUARRY-REF-261");
    assert_eq!(error.exit_code, 8);
    assert_eq!(error.reason, reason);
    assert!(!error.to_string().contains("Total Recycling"));
}

#[test]
fn stored_and_deflated_workbooks_preserve_explicit_scope_and_delimited_policy() {
    let expected = quarantine_bytes(
        "pa.dep_im",
        &dialect(),
        CSV.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap();
    for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
        let raw = workbook(SHEET, Some(SHARED), None, method);
        let parsed = parse(&raw, selection()).unwrap();
        assert_eq!(parsed.report, expected.report);
        assert_eq!(parsed.accepted_rows, expected.accepted_rows);
        assert_eq!(parsed.excluded_rows, expected.excluded_rows);
        assert_eq!(parsed.headers, expected.headers);
        assert_eq!(parsed.report.rows_in, 5);
        assert_eq!(parsed.report.rows_accepted, 4);
        assert_eq!(parsed.report.rows_excluded, 1);
        assert_eq!(parsed.report.rows_dropped, 0);
        assert_eq!(parsed.suppressed_cells_count, 1);
        assert!(parsed.report.conserves_rows());
        assert!(
            parsed.accepted_rows[2]
                .cells
                .values()
                .all(|value| value == &CellValue::Empty)
        );
        assert_eq!(
            parsed.accepted_rows[0].cells["TONS"],
            CellValue::Integer {
                value: 25,
                unit_native: "source_ton_unverified".into(),
            }
        );
        assert_eq!(
            parsed.accepted_rows[1].cells["TONS"],
            CellValue::Integer {
                value: 125,
                unit_native: "source_ton_unverified".into(),
            }
        );
        let evidence = parsed.workbook.unwrap();
        assert_eq!(evidence.archive_sha256, sha256_wire_digest(&raw));
        assert_eq!(
            evidence.worksheet_sha256,
            sha256_wire_digest(SHEET.as_bytes())
        );
        assert_eq!(
            evidence.shared_strings_sha256,
            Some(sha256_wire_digest(SHARED.as_bytes()))
        );
        assert_eq!(evidence.archive_entries, 7);
        assert!(evidence.expanded_xml_bytes > (SHEET.len() + SHARED.len()) as u64);
        assert!(parsed.zip_member.is_none());
        assert!(!parsed.parsed_ole2_biff8);
    }
}

#[test]
fn worksheet_and_native_headers_are_asserted_without_first_sheet_or_alias_guessing() {
    let raw = workbook(SHEET, Some(SHARED), None, CompressionMethod::Stored);
    let mut wrong = selection();
    wrong.sheet = "2024".into();
    assert_eq!(
        parse(&raw, wrong).unwrap_err().reason,
        "xlsx_header_identity_mismatch"
    );
    let mut missing = selection();
    missing.sheet = "2023".into();
    assert_eq!(
        parse(&raw, missing).unwrap_err().reason,
        "xlsx_selected_sheet_missing"
    );
    let mut wrong = selection();
    wrong.columns[1].expected_header = "TONS".into();
    assert_eq!(
        parse(&raw, wrong).unwrap_err().reason,
        "xlsx_header_identity_mismatch"
    );
    let absent =
        quarantine_bytes("pa.dep_im", &dialect(), &raw, &QuarantineOptions::default()).unwrap_err();
    assert_eq!(absent.reason, "missing_workbook_table_selection");
    assert_eq!(
        parse(CSV.as_bytes(), selection()).unwrap_err().reason,
        "workbook_selection_requires_xlsx"
    );
}

#[test]
fn selected_formulas_merges_and_unmapped_values_cannot_silently_enter_or_leave_totals() {
    assert_refuses(
        &SHEET.replace("<v>25.00</v>", "<f>SUM(1,24)</f><v>25</v>"),
        "xlsx_formula_cell",
    );
    assert_refuses(
        &SHEET.replace(
            "</worksheet>",
            r#"<mergeCells><mergeCell ref="A4:B4"/></mergeCells></worksheet>"#,
        ),
        "xlsx_selected_cells_merged",
    );
    assert_refuses(
        &SHEET.replace(
            r#"<c r="E4"><v>7</v></c>"#,
            r#"<c r="E4"><v>7</v></c><c r="F4"><v>999</v></c>"#,
        ),
        "unmapped_populated_xlsx_column",
    );
    let outside = SHEET.replace(
        "</worksheet>",
        r#"<mergeCells><mergeCell ref="G20:H20"/></mergeCells></worksheet>"#,
    );
    assert_eq!(
        parse(
            &workbook(&outside, Some(SHARED), None, CompressionMethod::Stored),
            selection()
        )
        .unwrap()
        .report
        .rows_in,
        5
    );
}

#[test]
fn duplicate_coordinates_invalid_string_indices_and_unsupported_cell_types_refuse() {
    assert_refuses(
        &SHEET.replace(r#"<c r="E4"><v>7</v></c>"#, r#"<c r="B4"><v>7</v></c>"#),
        "duplicate_or_inconsistent_xlsx_cell",
    );
    assert_refuses(
        &SHEET.replace(r#"<row r="5">"#, r#"<row r="4">"#),
        "duplicate_or_unordered_xlsx_row",
    );
    assert_refuses(
        &SHEET.replace(
            r#"<c r="C4" t="s"><v>5</v></c>"#,
            r#"<c r="C4" t="s"><v>999</v></c>"#,
        ),
        "invalid_xlsx_shared_string_index",
    );
    for kind in ["b", "e", "d", "str"] {
        assert_refuses(
            &SHEET.replace(r#"<c r="B4">"#, &format!(r#"<c r="B4" t="{kind}">"#)),
            "unsupported_xlsx_cell_type",
        );
    }
}

#[test]
fn date_percentage_currency_and_custom_formats_are_not_silently_treated_as_native_tons() {
    let selected = SHEET.replace(r#"<c r="B4">"#, r#"<c r="B4" s="1">"#);
    for format_id in [9, 10, 14, 22, 5, 164] {
        let styles = format!(
            r#"<styleSheet xmlns="{SHEET_NS}"><cellStyleXfs><xf numFmtId="0"/></cellStyleXfs><cellXfs><xf numFmtId="0" xfId="0"/><xf numFmtId="{format_id}" xfId="0"/></cellXfs></styleSheet>"#
        );
        let raw = workbook(
            &selected,
            Some(SHARED),
            Some(&styles),
            CompressionMethod::Stored,
        );
        assert_eq!(
            parse(&raw, selection()).unwrap_err().reason,
            "unsupported_xlsx_numeric_style"
        );
    }
    let plain = format!(
        r#"<styleSheet xmlns="{SHEET_NS}"><cellXfs><xf numFmtId="0"/><xf numFmtId="3"/></cellXfs></styleSheet>"#
    );
    assert!(
        parse(
            &workbook(
                &selected,
                Some(SHARED),
                Some(&plain),
                CompressionMethod::Stored
            ),
            selection()
        )
        .is_ok()
    );
    // A file may list Excel's own currency format. Cells may not use it, whatever code it lists.
    let listed = |used: u32, code: &str| {
        let styles = format!(
            r#"<styleSheet xmlns="{SHEET_NS}"><numFmts><numFmt numFmtId="44" formatCode="{code}"/></numFmts><cellXfs><xf numFmtId="0"/><xf numFmtId="{used}"/></cellXfs></styleSheet>"#
        );
        parse(
            &workbook(
                &selected,
                Some(SHARED),
                Some(&styles),
                CompressionMethod::Stored,
            ),
            selection(),
        )
    };
    let currency = "_(&quot;$&quot;* #,##0.00_)";
    assert_eq!(
        listed(3, currency).unwrap().accepted_rows,
        parse(
            &workbook(SHEET, Some(SHARED), None, CompressionMethod::Stored),
            selection()
        )
        .unwrap()
        .accepted_rows
    );
    for code in [currency, "0"] {
        assert_eq!(
            listed(44, code).unwrap_err().reason,
            "unsupported_xlsx_numeric_style"
        );
    }
    for plain in [0, 4, 11, 37, 49] {
        let redefined = format!(
            r#"<styleSheet xmlns="{SHEET_NS}"><numFmts><numFmt numFmtId="{plain}" formatCode="0%"/></numFmts><cellXfs><xf numFmtId="0"/></cellXfs></styleSheet>"#
        );
        assert_eq!(
            parse(
                &workbook(
                    SHEET,
                    Some(SHARED),
                    Some(&redefined),
                    CompressionMethod::Stored
                ),
                selection()
            )
            .unwrap_err()
            .reason,
            "invalid_xlsx_numeric_style"
        );
    }
}

#[test]
fn xml_comments_are_not_cell_values_and_doctype_is_never_enabled() {
    let comments = SHARED.replace("Total Recycling Corp", "Total <!--ignored-->Recycling Corp");
    assert_eq!(
        parse(
            &workbook(SHEET, Some(&comments), None, CompressionMethod::Stored),
            selection()
        )
        .unwrap()
        .accepted_rows,
        parse(
            &workbook(SHEET, Some(SHARED), None, CompressionMethod::Stored),
            selection()
        )
        .unwrap()
        .accepted_rows
    );
    assert_refuses(
        &format!("<!DOCTYPE worksheet>{SHEET}"),
        "xlsx_dtd_forbidden",
    );
}

fn privacy_selection() -> WorkbookSelection {
    WorkbookSelection {
        sheet: "2025".into(),
        header_row: 1,
        first_data_row: 2,
        last_data_row: 3,
        columns: [
            ("A", "TELEPHONE", "TELEPHONE"),
            ("B", "Native Tons", "TONS"),
            ("C", "Permit", "PERMIT_ID"),
            ("D", "Kind", "ROW_KIND"),
        ]
        .into_iter()
        .map(|(column, expected_header, output_header)| WorkbookColumn {
            column: column.into(),
            expected_header: expected_header.into(),
            output_header: output_header.into(),
        })
        .collect(),
        repeated_tables: None,
    }
}

fn privacy_sheet(dropped: &str, retained: &str, kind: &str) -> String {
    format!(
        r#"<worksheet xmlns="{SHEET_NS}"><sheetData>
<row r="1"><c r="A1" t="inlineStr"><is><t>TELEPHONE</t></is></c><c r="B1" t="inlineStr"><is><t>Native Tons</t></is></c><c r="C1" t="inlineStr"><is><t>Permit</t></is></c><c r="D1" t="inlineStr"><is><t>Kind</t></is></c></row>
<row r="2">{retained}<c r="D2" t="inlineStr"><is><t>{kind}</t></is></c></row>
<row r="3">{dropped}<c r="C3" t="inlineStr"><is><t>P1</t></is></c></row>
</sheetData></worksheet>"#
    )
}

#[test]
fn numeric_spelling_changes_are_scanned_after_later_pii_tokens_and_over_excluded_rows() {
    let mut policy = dialect();
    policy.pii_drop_columns = vec!["TELEPHONE".into()];
    for kind in ["", "SUBTOTAL"] {
        for (dropped, retained) in [
            (
                r#"<c r="A3" t="inlineStr"><is><t>02025550101</t></is></c>"#,
                r#"<c r="B2"><v>02025550101</v></c>"#,
            ),
            (
                r#"<c r="A3"><v>02025550101</v></c>"#,
                r#"<c r="B2"><v>2025550101</v></c>"#,
            ),
            (
                r#"<c r="A3"><v>2.025550101E9</v></c>"#,
                r#"<c r="B2"><v>2025550101</v></c>"#,
            ),
        ] {
            let raw = workbook(
                &privacy_sheet(dropped, retained, kind),
                None,
                None,
                CompressionMethod::Stored,
            );
            let error = quarantine_bytes(
                "pa.dep_im",
                &policy,
                &raw,
                &QuarantineOptions {
                    workbook: Some(privacy_selection()),
                    ..Default::default()
                },
            )
            .unwrap_err();
            assert_eq!(error.code, "FQUARRY-REF-265");
            assert_eq!(error.exit_code, 7);
            assert!(!error.to_string().contains("2025550101"));
        }
    }
}

#[test]
fn native_personal_columns_cannot_be_renamed_around_the_registered_drop_policy() {
    let mut policy = dialect();
    policy.pii_drop_columns = vec!["TELEPHONE".into()];
    let raw = workbook(
        &privacy_sheet(
            r#"<c r="A3" t="inlineStr"><is><t>2025550101</t></is></c>"#,
            "",
            "",
        ),
        None,
        None,
        CompressionMethod::Stored,
    );
    let mut selected = privacy_selection();
    selected.columns[0].output_header = "NOTE".into();
    let error = quarantine_bytes(
        "pa.dep_im",
        &policy,
        &raw,
        &QuarantineOptions {
            workbook: Some(selected),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(error.code, "FQUARRY-REF-265");
    assert_eq!(error.reason, "xlsx_pii_column_mapping_refused");
    let safe = quarantine_bytes(
        "pa.dep_im",
        &policy,
        &raw,
        &QuarantineOptions {
            workbook: Some(privacy_selection()),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!safe.headers.iter().any(|header| header == "TELEPHONE"));
    assert!(!serde_json::to_string(&safe).unwrap().contains("2025550101"));
}

#[test]
fn repeated_shared_string_references_are_bounded_by_expanded_selected_values() {
    let large = "x".repeat(256 * 1024);
    let strings = format!(
        r#"<sst xmlns="{SHEET_NS}" uniqueCount="2"><si><t>Notes</t></si><si><t>{large}</t></si></sst>"#
    );
    let mut sheet = format!(
        r#"<worksheet xmlns="{SHEET_NS}"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c></row>"#
    );
    for row in 2..=300 {
        sheet.push_str(&format!(
            r#"<row r="{row}"><c r="A{row}" t="s"><v>1</v></c></row>"#
        ));
    }
    sheet.push_str("</sheetData></worksheet>");
    let selected = WorkbookSelection {
        sheet: "2025".into(),
        header_row: 1,
        first_data_row: 2,
        last_data_row: 300,
        columns: vec![WorkbookColumn {
            column: "A".into(),
            expected_header: "Notes".into(),
            output_header: "NOTES".into(),
        }],
        repeated_tables: None,
    };
    let raw = workbook(&sheet, Some(&strings), None, CompressionMethod::Deflated);
    assert_eq!(
        parse(&raw, selected).unwrap_err().reason,
        "xlsx_table_byte_budget_exceeded"
    );
}

fn run_worker(raw: &[u8], selected: WorkbookSelection) -> QuarantineWorkerReply {
    let temp = tempdir().unwrap();
    let path = temp.path().join("synthetic.xlsx");
    fs::write(&path, raw).unwrap();
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "pa.dep_im".into(),
        dialect_id: "pa_dep_im_xlsx_v1".into(),
        content_sha256: sha256_wire_digest(raw),
        dialect_registry_sha256: sha256_wire_digest(DIALECTS.as_bytes()),
        check_pii: true,
        workbook: Some(selected),
        json_table: None,
        pdf_table: None,
    };
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
        .args([
            "--file",
            path.to_str().unwrap(),
            "--source",
            &request.source_id,
            "--dialect",
            &request.dialect_id,
            "--content-sha256",
            request.content_sha256.as_str(),
            "--registry-sha256",
            request.dialect_registry_sha256.as_str(),
            "--check-pii",
            "--workbook-table-json",
            &serde_json::to_string(request.workbook.as_ref().unwrap()).unwrap(),
        ])
        .output()
        .unwrap();
    assert!(output.stderr.is_empty());
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    assert!(!stdout.contains("Total Recycling"));
    assert!(!stdout.contains("Synthetic"));
    decode_worker_reply(&output.stdout, &request, output.status.code().unwrap()).unwrap()
}

#[test]
fn executable_returns_a_checked_total_and_preserves_header_and_formula_refusals() {
    let raw = workbook(SHEET, Some(SHARED), None, CompressionMethod::Deflated);
    let reply = run_worker(&raw, selection());
    match reply.result {
        QuarantineWorkerResult::Accepted { summary } => {
            assert_eq!(summary.accepted_tons_sum, "150");
            assert_eq!(summary.report.rows_in, 5);
            assert_eq!(summary.report.rows_excluded, 1);
            assert_eq!(summary.suppressed_cells_count, 1);
            assert_eq!(
                summary.workbook.unwrap().archive_sha256,
                sha256_wire_digest(&raw)
            );
        }
        other => panic!("expected accepted XLSX summary, got {other:?}"),
    }
    let mut wrong = selection();
    wrong.columns[1].expected_header = "WRONG".into();
    let formula = workbook(
        &SHEET.replace("<v>25.00</v>", "<f>25</f><v>25</v>"),
        Some(SHARED),
        None,
        CompressionMethod::Stored,
    );
    for (bytes, selected, reason) in [
        (raw.as_slice(), wrong, "xlsx_header_identity_mismatch"),
        (formula.as_slice(), selection(), "xlsx_formula_cell"),
    ] {
        let reply = run_worker(bytes, selected);
        assert_eq!(reply.exit_code(), 8);
        match reply.result {
            QuarantineWorkerResult::Refused { refusal } => {
                assert_eq!(refusal.code, "FQUARRY-REF-261");
                assert_eq!(refusal.reason, reason);
            }
            other => panic!("expected typed XLSX refusal, got {other:?}"),
        }
    }
}

/// Rows of a worksheet from `row|column|content` lines, in order. Content that starts with `=` is a
/// formula and its stored value, split by `~`. A leading `'` marks digits kept as text, as in a
/// spreadsheet program. Other digits are a number, and the rest is text.
fn sheet_of(cells: &[(u32, &str, &str)], after_data: &str) -> String {
    let mut sheet = format!(r#"<worksheet xmlns="{SHEET_NS}"><sheetData>"#);
    let mut open = None;
    for (row, column, content) in cells {
        if open != Some(row) {
            if open.is_some() {
                sheet.push_str("</row>");
            }
            sheet.push_str(&format!(r#"<row r="{row}">"#));
            open = Some(row);
        }
        let at = format!("{column}{row}");
        sheet.push_str(&if let Some(formula) = content.strip_prefix('=') {
            let (text, value) = formula.split_once('~').unwrap();
            format!(r#"<c r="{at}"><f>{text}</f><v>{value}</v></c>"#)
        } else if content.parse::<f64>().is_ok() {
            format!(r#"<c r="{at}"><v>{content}</v></c>"#)
        } else {
            let text = content.strip_prefix('\'').unwrap_or(content);
            format!(r#"<c r="{at}" t="inlineStr"><is><t xml:space="preserve">{text}</t></is></c>"#)
        });
    }
    format!("{sheet}</row></sheetData>{after_data}</worksheet>")
}

/// Invented counties and operators in the layout of the PA workbook: a title, a row of labels, the
/// header, permits, a further mineral for the permit above, and a subtotal formula.
const COUNTIES: &[(u32, &str, &str)] = &[
    (1, "A", "Invented County One"),
    (1, "F", " "),
    (2, "C", "Total Tons"),
    (2, "E", "Hours"),
    (3, "A", "Company"),
    (3, "B", "Permit"),
    (3, "C", "Production"),
    (3, "D", "Mineral"),
    (3, "E", "Worked"),
    (4, "A", "Total Recycling Corp"),
    (4, "B", "'0100"),
    (4, "C", "100"),
    (4, "D", "Invented Sand"),
    (4, "E", "7"),
    (5, "A", "Invented Pit"),
    (5, "B", "'0200"),
    (5, "C", "200"),
    (5, "D", "Invented Stone"),
    (5, "E", "9"),
    (6, "D", "Invented Clay"),
    (7, "B", "2"),
    (7, "C", "=SUM(C4:C6)~300"),
    (9, "A", "Invented County Two"),
    (10, "C", "Total Tons"),
    (10, "E", "Hours"),
    (11, "A", "Company"),
    (11, "B", "Permit"),
    (11, "C", "Production"),
    (11, "D", "Mineral"),
    (11, "E", "Worked"),
    (12, "A", "Invented Quarry"),
    (12, "B", "'0300"),
    (12, "C", "400"),
    (12, "D", "Invented Stone"),
    (12, "E", "11"),
    (13, "B", "1"),
    (13, "C", "=SUM(C12:C12)~400"),
    (15, "C", "=C7+C13~700"),
];

fn counties_selection() -> WorkbookSelection {
    WorkbookSelection {
        sheet: "2025".into(),
        header_row: 3,
        first_data_row: 4,
        last_data_row: 13,
        columns: [
            ("A", "Company", "OPERATOR_NAME"),
            ("B", "Permit", "PERMIT_ID"),
            ("C", "Production", "TONS"),
            ("D", "Mineral", "MINERAL"),
            ("E", "Worked", "HOURS"),
        ]
        .into_iter()
        .map(|(column, expected_header, output_header)| WorkbookColumn {
            column: column.into(),
            expected_header: expected_header.into(),
            output_header: output_header.into(),
        })
        .collect(),
        repeated_tables: Some(RepeatedTables {
            first_row: 1,
            key_column: "PERMIT_ID".into(),
            total_column: "TONS".into(),
            continued_columns: vec!["MINERAL".into()],
            title_column: Some("COUNTY".into()),
            subtotal_required: true,
            grand_total_row: Some(15),
        }),
    }
}

/// `COUNTIES` with some cells replaced (`Some`) or taken out (`None`).
fn counties_with(changes: &[(u32, &str, Option<&str>)], after_data: &str) -> Vec<u8> {
    let mut cells: Vec<_> = COUNTIES.to_vec();
    for &(row, column, content) in changes {
        cells.retain(|cell| (cell.0, cell.1) != (row, column));
        cells.extend(content.map(|content| (row, column, content)));
    }
    cells.sort_by_key(|cell| (cell.0, cell.1));
    let sheet = sheet_of(&cells, after_data);
    workbook(&sheet, None, None, CompressionMethod::Deflated)
}

fn tons(outcome: &QuarantineOutcome) -> i128 {
    let rows = outcome.accepted_rows.iter();
    rows.map(|row| match &row.cells["TONS"] {
        CellValue::Integer { value, .. } => *value,
        other => panic!("tons must be an integer, got {other:?}"),
    })
    .sum()
}

fn tables(outcome: &QuarantineOutcome) -> &RepeatedTablesReport {
    let workbook = outcome.workbook.as_ref().unwrap();
    workbook.repeated_tables.as_ref().unwrap()
}

fn subtotal(row: u32, printed: &str, difference: &str, rows: (u32, u32)) -> PrintedSubtotal {
    PrintedSubtotal {
        row,
        printed: printed.into(),
        difference: difference.into(),
        formula_rows: Some(rows),
    }
}

#[test]
fn repeated_tables_keep_every_permit_and_check_each_printed_subtotal() {
    let outcome = parse(&counties_with(&[], ""), counties_selection()).unwrap();
    assert_eq!(tons(&outcome), 700);
    assert_eq!(outcome.report.rows_in, 3);
    assert_eq!(outcome.report.rows_accepted, 3);
    assert_eq!(outcome.report.rows_dropped, 0);
    let expected = RepeatedTablesReport {
        tables: vec![
            TableSubtotal {
                header_row: 3,
                data_rows: 2,
                row_sum: "300".into(),
                subtotal: Some(subtotal(7, "300", "0", (4, 6))),
            },
            TableSubtotal {
                header_row: 11,
                data_rows: 1,
                row_sum: "400".into(),
                subtotal: Some(subtotal(13, "400", "0", (12, 12))),
            },
        ],
        title_rows: 4,
        continued_rows: 1,
        blank_rows: 1,
        printed_grand_total: Some("700".into()),
    };
    assert_eq!(tables(&outcome), &expected);

    let text = |row: usize, name: &str| match &outcome.accepted_rows[row].cells[name] {
        CellValue::Text { value } => value.as_untrusted().clone(),
        other => panic!("{name} must be text, got {other:?}"),
    };
    // An operator named "Total" is a permit row, and a permit keeps all its minerals.
    assert_eq!(text(0, "OPERATOR_NAME"), "Total Recycling Corp");
    assert_eq!(text(1, "MINERAL"), "Invented Stone\nInvented Clay");
    assert_eq!(text(1, "COUNTY"), "Invented County One");
    assert_eq!(text(2, "COUNTY"), "Invented County Two");
}

#[test]
fn a_wrong_printed_subtotal_is_reported_and_changes_no_row() {
    let short = [(7, "C", Some("=SUM(C4:C4)~100"))];
    let outcome = parse(&counties_with(&short, ""), counties_selection()).unwrap();
    assert_eq!(tons(&outcome), 700);
    assert_eq!(outcome.report.rows_accepted, 3);
    let found = &tables(&outcome).tables;
    assert_eq!(found[0].subtotal, Some(subtotal(7, "100", "200", (4, 4))));
    assert_eq!(found[1].subtotal.as_ref().unwrap().difference, "0");
    // A formula that is not one SUM over the tons is not turned into a row range.
    for formula in ["=C4~300", "=SUM(E4:E5)~300", "=SUM(C4:C5,C9)~300"] {
        let raw = counties_with(&[(7, "C", Some(formula))], "");
        let outcome = parse(&raw, counties_selection()).unwrap();
        let found = tables(&outcome).tables[0].subtotal.as_ref().unwrap();
        assert_eq!(found.formula_rows, None, "{formula}");
        assert_eq!(found.difference, "0");
    }
}

#[test]
fn rows_that_fit_no_place_in_a_repeated_table_refuse_the_workbook() {
    let merged =
        |range: &str| format!(r#"<mergeCells count="1"><mergeCell ref="{range}"/></mergeCells>"#);
    let refused = |changes: &[(u32, &str, Option<&str>)], after_data: &str, reason: &str| {
        let error = parse(&counties_with(changes, after_data), counties_selection()).unwrap_err();
        assert_eq!(error.code, "FQUARRY-REF-261", "{changes:?}");
        assert_eq!(error.exit_code, 8, "{changes:?}");
        assert_eq!(error.reason, reason, "{changes:?}");
    };
    // A header that is off by one character, in the first table and in a later one.
    refused(
        &[(3, "C", Some("Productions"))],
        "",
        "xlsx_header_identity_mismatch",
    );
    refused(
        &[(11, "C", Some("production"))],
        "",
        "xlsx_header_identity_mismatch",
    );
    // A permit row between two tables, and one above the first.
    let orphan = [(8, "B", Some("'0400")), (8, "C", Some("5"))];
    refused(&orphan, "", "xlsx_row_outside_table");
    let orphan = [(2, "B", Some("'0400")), (2, "C", Some("5"))];
    refused(&orphan, "", "xlsx_row_outside_table");
    // Tons that are not a whole number, or not a number.
    for tons in ["200.5", "'200", "W"] {
        refused(&[(5, "C", Some(tons))], "", "xlsx_total_not_a_whole_number");
    }
    refused(&[(5, "C", None)], "", "xlsx_total_not_a_whole_number");
    refused(
        &[(7, "C", Some("=SUM(C4:C6)~300.5"))],
        "",
        "xlsx_total_not_a_whole_number",
    );
    // Merged cells may only cover titles and labels.
    for range in ["A5:B5", "C3:D3", "D5:D6", "B7:C7", "A12:A13", "C15:D15"] {
        refused(&[], &merged(range), "xlsx_selected_cells_merged");
    }
    let titles = counties_with(&[], &merged("A1:E1"));
    assert!(parse(&titles, counties_selection()).is_ok());
    // No subtotal: before a blank row, before the next header and at the end of the range.
    let last = [(13, "B", None), (13, "C", None)];
    refused(&last, "", "xlsx_table_without_subtotal");
    let first = [(7, "B", None), (7, "C", None)];
    refused(&first, "", "xlsx_table_without_subtotal");
    // A typed number is not a subtotal, whatever the row looks like.
    refused(&[(7, "C", Some("300"))], "", "xlsx_table_without_subtotal");
    // A formula in a permit row, a second title, a missing title and a filled extra column.
    refused(&[(5, "E", Some("=4+5~9"))], "", "xlsx_formula_cell");
    refused(
        &[(8, "A", Some("Invented Note"))],
        "",
        "xlsx_table_title_missing",
    );
    refused(&[(9, "A", None)], "", "xlsx_table_title_missing");
    refused(&[(5, "F", Some("1"))], "", "unmapped_populated_xlsx_column");
    // A further mineral needs a permit above it, and nothing else in its row.
    refused(&[(6, "E", Some("3"))], "", "xlsx_row_fits_no_rule");
    refused(&[(15, "C", None)], "", "xlsx_grand_total_missing");
}

#[test]
fn tables_without_subtotals_are_read_only_when_the_selection_allows_it() {
    let bare = [
        (7, "B", None),
        (7, "C", None),
        (13, "B", None),
        (13, "C", None),
    ];
    let raw = counties_with(&bare, "");
    let mut selected = counties_selection();
    let repeated = selected.repeated_tables.as_mut().unwrap();
    repeated.subtotal_required = false;
    let outcome = parse(&raw, selected.clone()).unwrap();
    assert_eq!(tons(&outcome), 700);
    let found = tables(&outcome);
    assert_eq!(found.tables.len(), 2);
    assert!(found.tables.iter().all(|table| table.subtotal.is_none()));
    assert_eq!((found.title_rows, found.blank_rows), (4, 3));
    // A permit row after the next title is still outside every table.
    let mut changes = bare.to_vec();
    changes.extend([(10, "B", Some("'0400")), (10, "C", Some("5"))]);
    let error = parse(&counties_with(&changes, ""), selected).unwrap_err();
    assert_eq!(error.reason, "xlsx_row_outside_table");
}

#[test]
fn executable_reports_repeated_tables_without_any_source_text() {
    let short = [(7, "C", Some("=SUM(C4:C4)~100"))];
    let reply = run_worker(&counties_with(&short, ""), counties_selection());
    let encoded = serde_json::to_string(&reply.result).unwrap();
    assert!(!encoded.contains("Invented"));
    match reply.result {
        QuarantineWorkerResult::Accepted { summary } => {
            assert_eq!(summary.accepted_tons_sum, "700");
            let found = summary.workbook.unwrap().repeated_tables.unwrap();
            assert_eq!(
                found.tables[0].subtotal,
                Some(subtotal(7, "100", "200", (4, 4)))
            );
        }
        other => panic!("expected an accepted summary, got {other:?}"),
    }
    let orphan = [(8, "B", Some("'0400")), (8, "C", Some("5"))];
    let reply = run_worker(&counties_with(&orphan, ""), counties_selection());
    assert_eq!(reply.exit_code(), 8);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Tables of (tons per row, error of the printed subtotal). Every row is kept, and the reported
    /// differences are the planted ones.
    #[test]
    fn planted_subtotal_errors_are_the_only_reported_differences(
        planted in prop::collection::vec(
            (
                prop::collection::vec(0u32..10_000_000, 0..=200),
                prop_oneof![3 => Just(0i64), 1 => -5_000i64..5_000],
            ),
            1..=100,
        )
    ) {
        let mut sheet = format!(r#"<worksheet xmlns="{SHEET_NS}"><sheetData>"#);
        let mut at = 0u32;
        // Cells for columns A and B: what follows the coordinate in each `c` element.
        let mut row = |sheet: &mut String, a: &str, b: &str| {
            at += 1;
            sheet.push_str(&format!(r#"<row r="{at}"><c r="A{at}"{a}</c><c r="B{at}"{b}</c></row>"#));
            at
        };
        let text = |value: &str| format!(r#" t="inlineStr"><is><t>{value}</t></is>"#);
        let mut expected = Vec::new();
        for (rows, error) in &planted {
            row(&mut sheet, ">", &text("Invented County"));
            let header_row = row(&mut sheet, &text("Permit"), &text("Production"));
            for tons in rows {
                row(&mut sheet, &text("P"), &format!("><v>{tons}</v>"));
            }
            let sum: i64 = rows.iter().map(|tons| i64::from(*tons)).sum();
            let first = header_row + 1;
            let last = header_row + rows.len() as u32;
            let printed = sum + error;
            let total = format!("><f>SUM(B{first}:B{last})</f><v>{printed}</v>");
            let subtotal_row = row(&mut sheet, ">", &total);
            expected.push(TableSubtotal {
                header_row,
                data_rows: rows.len() as u64,
                row_sum: sum.to_string(),
                subtotal: Some(PrintedSubtotal {
                    row: subtotal_row,
                    printed: printed.to_string(),
                    difference: (-error).to_string(),
                    formula_rows: (first <= last).then_some((first, last)),
                }),
            });
        }
        sheet.push_str("</sheetData></worksheet>");
        let mut selected = counties_selection();
        selected.columns = vec![
            WorkbookColumn {
                column: "A".into(),
                expected_header: "Permit".into(),
                output_header: "PERMIT_ID".into(),
            },
            WorkbookColumn {
                column: "B".into(),
                expected_header: "Production".into(),
                output_header: "TONS".into(),
            },
        ];
        (selected.header_row, selected.first_data_row, selected.last_data_row) = (2, 3, at);
        let repeated = selected.repeated_tables.as_mut().unwrap();
        repeated.continued_columns.clear();
        repeated.grand_total_row = None;

        let raw = workbook(&sheet, None, None, CompressionMethod::Deflated);
        let outcome = parse(&raw, selected).unwrap();
        let rows: usize = planted.iter().map(|(rows, _)| rows.len()).sum();
        let sum: i128 = planted.iter().flat_map(|(rows, _)| rows).map(|t| i128::from(*t)).sum();
        prop_assert_eq!(outcome.accepted_rows.len(), rows);
        prop_assert_eq!(outcome.report.rows_in, rows as u64);
        prop_assert_eq!(outcome.report.rows_dropped, 0);
        prop_assert_eq!(tons(&outcome), sum);
        prop_assert_eq!(&tables(&outcome).tables, &expected);
        prop_assert_eq!(tables(&outcome).title_rows, planted.len() as u64);
    }
}

/// Reads the captured PA DEP 2025 workbook, which may not leave the mirror host. Set
/// `FQUARRY_PA_WORKBOOK` to its path and run with `--ignored`. The expected values were measured on
/// the same file with a separate Python reader.
#[test]
#[ignore = "needs the captured PA workbook, which stays on the mirror host"]
fn captured_pa_workbook_adds_up_and_only_potter_county_differs() {
    let raw = fs::read(std::env::var_os("FQUARRY_PA_WORKBOOK").unwrap()).unwrap();
    assert_eq!(
        sha256_wire_digest(&raw).as_str(),
        "c7a432e2ed1ed0cfebba9e4f911e1bfd1b7286864e21c4656f7b1e30df915504"
    );
    let selected = include_bytes!("fixtures/pa_dep_im_2025_tables.json");
    let outcome = parse(&raw, decode_workbook_selection(selected).unwrap()).unwrap();
    let report = &outcome.report;
    assert_eq!(
        (report.rows_in, report.rows_accepted, report.rows_dropped),
        (898, 898, 0)
    );
    let integer = |row: &QuarantinedRow, name: &str| match row.cells[name] {
        CellValue::Integer { value, .. } => value,
        _ => panic!("{name} must be an integer"),
    };
    let text = |row: &QuarantinedRow, name: &str| match &row.cells[name] {
        CellValue::Text { value } => value.as_untrusted().clone(),
        _ => panic!("{name} must be text"),
    };
    let rows = &outcome.accepted_rows;
    let tons = |rows: &mut dyn Iterator<Item = &QuarantinedRow>| -> i128 {
        rows.map(|row| integer(row, "PRODUCTION_TONS")).sum()
    };
    assert_eq!(tons(&mut rows.iter()), 103_947_203);
    let found = tables(&outcome);
    assert_eq!(found.printed_grand_total.as_deref(), Some("103945203"));
    assert_eq!(found.tables.len(), 66);
    let wrong: Vec<_> = found
        .tables
        .iter()
        .filter(|table| table.subtotal.as_ref().unwrap().difference != "0")
        .collect();
    let potter = TableSubtotal {
        header_row: 974,
        data_rows: 8,
        row_sum: "128800".into(),
        subtotal: Some(subtotal(983, "126800", "2000", (976, 982))),
    };
    assert_eq!(wrong, [&potter]);
    let mut in_potter = rows
        .iter()
        .filter(|row| text(row, "COUNTY") == "Potter County");
    assert_eq!(tons(&mut in_potter), 128_800);

    // Two Gettysburg permits print the same tons and hours. They are flagged, not merged.
    let pair = outcome
        .duplicate_groups
        .iter()
        .find(|group| group.signature.starts_with("tons=193414|hours=9761|"))
        .unwrap();
    assert_eq!(pair.row_numbers.len(), 2);
    assert!(!pair.adjudicated);
    for row in rows
        .iter()
        .filter(|row| pair.row_numbers.contains(&row.row_number))
    {
        assert!(row.is_duplicate_candidate && text(row, "MINE_NAME").contains("Gettysburg"));
    }
    let recycling = rows
        .iter()
        .filter(|row| text(row, "OPERATOR_NAME") == "Total Recycling Corp");
    assert_eq!(recycling.count(), 1);
}
