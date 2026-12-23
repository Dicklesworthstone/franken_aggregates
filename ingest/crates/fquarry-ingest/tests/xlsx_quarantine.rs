//! Real SpreadsheetML/OPC containers built from synthetic values. These controls
//! exercise XLSX parsing and the ingest executable, not real-source admission.

use std::fs;
use std::io::{Cursor, Write};
use std::process::Command;

use fquarry_ingest::dialect::{DialectRegistryFile, DialectRow};
use fquarry_ingest::quarantine::{
    CellValue, QuarantineOptions, QuarantineOutcome, quarantine_bytes,
};
use fquarry_ingest::{IngestError, sha256_wire_digest};
use fquarry_wire::corpus::quarantine_worker::{
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerReply, QuarantineWorkerRequest,
    QuarantineWorkerResult, WorkbookColumn, WorkbookSelection, decode_worker_reply,
};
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
    let redefined = format!(
        r#"<styleSheet xmlns="{SHEET_NS}"><numFmts><numFmt numFmtId="0" formatCode="0%"/></numFmts><cellXfs><xf numFmtId="0"/></cellXfs></styleSheet>"#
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
