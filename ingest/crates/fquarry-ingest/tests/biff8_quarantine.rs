//! Native synthetic CFB/BIFF8 controls. They exercise real container/record bytes,
//! not source capture, publisher layout admission, or a real-data milestone gate.

use std::fs;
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

#[path = "../../../../tests/fixtures/biff8_workbook.rs"]
mod fixture;

const DIALECTS: &str = include_str!("../../../../registries/dialects.toml");
const TSV: &str = "PERMIT_ID\tSOURCE_TONS\tCOMPANY\tROW_KIND\tHOURS\nP1\t25\tTotal Recycling Corp\t\t7\nP2\t125\t\"North & \"\"Synthetic\"\"\nQuarry\"\t\t10\n\t\t\t\t\nP3\tW\t\"North & \"\"Synthetic\"\"\nQuarry\"\t\t\n\t150\t\tSUBTOTAL\t17\n";

fn dialect() -> DialectRow {
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS).unwrap();
    registry
        .require_dialect("va_dmm_xls_biff8_v1", "va.dmm")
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
            ("B", "Native Tons", "SOURCE_TONS"),
            ("C", "Company", "COMPANY"),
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

fn parse(raw: &[u8], selected: WorkbookSelection) -> Result<QuarantineOutcome, IngestError> {
    quarantine_bytes(
        "va.dmm",
        &dialect(),
        raw,
        &QuarantineOptions {
            workbook: Some(selected),
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
}

fn substitute(sheet: &[u8], old: &[u8], replacement: &[u8]) -> Vec<u8> {
    let position = sheet
        .windows(old.len())
        .position(|bytes| bytes == old)
        .unwrap();
    [
        &sheet[..position],
        replacement,
        &sheet[position + old.len()..],
    ]
    .concat()
}

fn assert_refuses(sheet: Vec<u8>, expected: &str) {
    let input = fixture::workbook_with_worksheet(sheet);
    let error = parse(&input.container, selection()).unwrap_err();
    assert_eq!(error.code, "FQUARRY-REF-261");
    assert_eq!(error.exit_code, 8);
    assert_eq!(error.reason, expected);
    assert!(!error.to_string().contains("Total Recycling"));
}

/// A FORMAT record: the format's number, then its code as a one-byte-per-character string.
fn format_record(id: u16, code: &str) -> Vec<u8> {
    let mut body = id.to_le_bytes().to_vec();
    body.extend((code.len() as u16).to_le_bytes());
    body.push(0);
    body.extend(code.as_bytes());
    fixture::record(0x041E, &body)
}

#[test]
fn native_workbook_matches_tabular_policy_and_binds_all_consumed_identities() {
    let expected = quarantine_bytes(
        "va.dmm",
        &dialect(),
        TSV.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap();
    let input = fixture::selected_workbook();
    let parsed = parse(&input.container, selection()).unwrap();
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
            .all(|cell| cell == &CellValue::Empty)
    );
    assert_eq!(
        parsed.accepted_rows[0].cells["SOURCE_TONS"],
        CellValue::Integer {
            value: 25,
            unit_native: "source_ton_unverified".into(),
        }
    );
    assert!(parsed.parsed_ole2_biff8);
    assert!(parsed.workbook.is_none());
    assert!(parsed.zip_member.is_none());
    let proof = parsed.biff8_workbook.unwrap();
    assert_eq!(proof.container_sha256, sha256_wire_digest(&input.container));
    assert_eq!(
        proof.workbook_stream_sha256,
        sha256_wire_digest(&input.workbook_stream)
    );
    assert_eq!(proof.worksheet_sha256, sha256_wire_digest(&input.worksheet));
    assert_eq!(
        proof.container_sectors,
        (input.container.len() / 512 - 1) as u64
    );
    assert_eq!(
        proof.workbook_stream_bytes,
        input.workbook_stream.len() as u64
    );
    assert_eq!(proof.records_scanned, 30);
}

#[test]
fn real_mini_stream_layout_produces_the_same_selected_table() {
    let input = fixture::selected_workbook();
    let selected_offset = input
        .workbook_stream
        .windows(input.worksheet.len())
        .position(|bytes| bytes == input.worksheet)
        .unwrap();
    let stream = &input.workbook_stream[..selected_offset + input.worksheet.len()];
    assert!(stream.len() < 4096);
    let mini_container = fixture::compound_file(stream);
    let parsed = parse(&mini_container, selection()).unwrap();
    let normal = parse(&input.container, selection()).unwrap();
    assert_eq!(parsed.accepted_rows, normal.accepted_rows);
    assert_eq!(parsed.report, normal.report);
    assert_eq!(
        parsed.biff8_workbook.unwrap().workbook_stream_sha256,
        sha256_wire_digest(stream)
    );
}

#[test]
fn overallocated_fat_keeps_only_physical_entries_and_requires_free_tail() {
    let input = fixture::selected_workbook();
    let mut extended = input.container.clone();
    let extra_sector = (extended.len() / 512 - 1) as u32;
    extended.extend_from_slice(&[0xFF; 512]);
    fixture::put32(&mut extended, 44, 2);
    fixture::put32(&mut extended, 80, extra_sector);
    fixture::put32(&mut extended, 512 + extra_sector as usize * 4, 0xFFFF_FFFD);
    let parsed = parse(&extended, selection()).unwrap();
    assert_eq!(
        parsed.accepted_rows,
        parse(&input.container, selection()).unwrap().accepted_rows
    );
    assert_eq!(parsed.biff8_workbook.unwrap().container_sectors, 11);
    fixture::put32(&mut extended, 512 + 11 * 4, 0xFFFF_FFFE);
    assert_eq!(
        parse(&extended, selection()).unwrap_err().reason,
        "invalid_ole2_fat_tail"
    );
}

#[test]
fn selection_is_explicit_and_native_headers_are_checked() {
    let input = fixture::selected_workbook();
    let mut wrong = selection();
    wrong.sheet = "2024".into();
    assert_eq!(
        parse(&input.container, wrong).unwrap_err().reason,
        "biff8_header_identity_mismatch"
    );
    let mut wrong = selection();
    wrong.sheet = "2023".into();
    assert_eq!(
        parse(&input.container, wrong).unwrap_err().reason,
        "biff8_selected_worksheet_missing"
    );
    let mut wrong = selection();
    wrong.columns[1].expected_header = "TONS".into();
    assert_eq!(
        parse(&input.container, wrong).unwrap_err().reason,
        "biff8_header_identity_mismatch"
    );
    assert_eq!(
        quarantine_bytes(
            "va.dmm",
            &dialect(),
            &input.container,
            &QuarantineOptions::default()
        )
        .unwrap_err()
        .reason,
        "missing_workbook_table_selection"
    );
    let mut wrong = selection();
    wrong.last_data_row = 65_537;
    assert_eq!(
        parse(&input.container, wrong).unwrap_err().reason,
        "biff8_table_coordinate_out_of_range"
    );
    let mut framed = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1].to_vec();
    framed.extend_from_slice(b"BIFF8TBL");
    framed.extend_from_slice(&(TSV.len() as u32).to_le_bytes());
    framed.extend_from_slice(TSV.as_bytes());
    assert!(
        parse(&framed, selection()).is_err(),
        "fixture framing cannot acquire native provenance"
    );
}

#[test]
fn formulas_merges_and_unmapped_values_never_change_selected_totals() {
    let sheet = fixture::selected_worksheet();
    let number = fixture::number(3, 1, 0x4039_0000_0000_0000);
    let mut formula = fixture::cell(3, 1);
    formula.extend_from_slice(&0x4039_0000_0000_0000u64.to_le_bytes());
    formula.resize(22, 0);
    assert_refuses(
        substitute(&sheet, &number, &fixture::record(0x0006, &formula)),
        "biff8_formula_cell",
    );
    for legacy in [0x0002, 0x0003, 0x0206, 0x0406] {
        assert_refuses(
            substitute(&sheet, &number, &fixture::record(legacy, &formula)),
            "unsupported_legacy_biff_cell_record",
        );
    }
    let extra = [number.clone(), fixture::number(3, 5, 0x4039_0000_0000_0000)].concat();
    assert_refuses(
        substitute(&sheet, &number, &extra),
        "unmapped_populated_biff8_column",
    );
    assert_refuses(
        substitute(&sheet, &number, &[number.clone(), number.clone()].concat()),
        "duplicate_or_over_budget_biff8_cell",
    );
    let merged = [1u16, 3, 3, 0, 1]
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    assert_refuses(
        substitute(
            &sheet,
            &number,
            &[number.clone(), fixture::record(0x00E5, &merged)].concat(),
        ),
        "biff8_selected_cells_merged",
    );
    let mut outside = fixture::cell(20, 1);
    outside.resize(22, 0);
    let allowed = substitute(
        &sheet,
        &number,
        &[number.clone(), fixture::record(0x0006, &outside)].concat(),
    );
    assert_eq!(
        parse(
            &fixture::workbook_with_worksheet(allowed).container,
            selection()
        )
        .unwrap()
        .report
        .rows_in,
        5
    );
}

#[test]
fn exact_numeric_values_and_formats_have_no_rounding_or_unit_guessing() {
    let sheet = fixture::selected_worksheet();
    let old = fixture::number(3, 1, 0x4039_0000_0000_0000);
    let large = substitute(&sheet, &old, &fixture::number(3, 1, 0x4340_0000_0000_0001));
    let parsed = parse(
        &fixture::workbook_with_worksheet(large).container,
        selection(),
    )
    .unwrap();
    assert_eq!(
        parsed.accepted_rows[0].cells["SOURCE_TONS"],
        CellValue::Integer {
            value: 9_007_199_254_740_994,
            unit_native: "source_ton_unverified".into(),
        }
    );
    assert_refuses(
        substitute(&sheet, &old, &fixture::number(3, 1, 0x3FE0_0000_0000_0000)),
        "non_integral_biff8_number",
    );
    assert_refuses(
        substitute(&sheet, &old, &fixture::number(3, 1, 0x47E0_0000_0000_0000)),
        "biff8_integer_out_of_range",
    );
    assert_refuses(
        substitute(&sheet, &old, &fixture::number(3, 1, 0x7FF0_0000_0000_0000)),
        "non_finite_biff8_number",
    );
    for format in [9, 14, 44, 164] {
        let mut style = vec![0u8; 20];
        fixture::put16(&mut style, 2, format);
        let mut styled = old.clone();
        fixture::put16(&mut styled, 8, 2);
        let input = fixture::workbook_with_parts(
            substitute(&sheet, &old, &styled),
            fixture::record(0x00E0, &style),
            fixture::shared_strings(),
        );
        assert_eq!(
            parse(&input.container, selection()).unwrap_err().reason,
            "unsupported_biff8_numeric_style"
        );
    }
    // The ids Excel itself stores in a workbook, as counted in the captured Virginia file, and one
    // custom format. The strings are Excel's own.
    let stored = [
        (5, r##""$"#,##0_);\("$"#,##0\)"##),
        (6, r##""$"#,##0_);[Red]\("$"#,##0\)"##),
        (7, r##""$"#,##0.00_);\("$"#,##0.00\)"##),
        (8, r##""$"#,##0.00_);[Red]\("$"#,##0.00\)"##),
        (41, r##"_(* #,##0_);_(* \(#,##0\);_(* "-"_);_(@_)"##),
        (
            42,
            r##"_("$"* #,##0_);_("$"* \(#,##0\);_("$"* "-"_);_(@_)"##,
        ),
        (43, r##"_(* #,##0.00_);_(* \(#,##0.00\);_(* "-"??_);_(@_)"##),
        (
            44,
            r##"_("$"* #,##0.00_);_("$"* \(#,##0.00\);_("$"* "-"??_);_(@_)"##,
        ),
        (164, "0.0"),
    ]
    .map(|(id, code)| format_record(id, code))
    .concat();
    let unused =
        fixture::workbook_with_parts(sheet.clone(), stored.clone(), fixture::shared_strings());
    assert_eq!(
        parse(&unused.container, selection()).unwrap().accepted_rows,
        parse(&fixture::selected_workbook().container, selection())
            .unwrap()
            .accepted_rows,
        "stored formats that no selected cell uses change nothing"
    );
    for format in [5, 44, 164] {
        let mut style = vec![0u8; 20];
        fixture::put16(&mut style, 2, format);
        let mut styled = old.clone();
        fixture::put16(&mut styled, 8, 2);
        let used = fixture::workbook_with_parts(
            substitute(&sheet, &old, &styled),
            [stored.clone(), fixture::record(0x00E0, &style)].concat(),
            fixture::shared_strings(),
        );
        assert_eq!(
            parse(&used.container, selection()).unwrap_err().reason,
            "unsupported_biff8_numeric_style"
        );
    }
    for plain in 0..=4 {
        let redefined = fixture::workbook_with_parts(
            sheet.clone(),
            format_record(plain, "0%"),
            fixture::shared_strings(),
        );
        assert_eq!(
            parse(&redefined.container, selection()).unwrap_err().reason,
            "redefined_biff8_builtin_format"
        );
    }
    let scaled = substitute(&sheet, &old, &fixture::rk(3, 1, (2500 << 2) | 3));
    assert_eq!(
        parse(
            &fixture::workbook_with_worksheet(scaled).container,
            selection()
        )
        .unwrap()
        .accepted_rows,
        parse(&fixture::selected_workbook().container, selection())
            .unwrap()
            .accepted_rows
    );
}

#[test]
fn multi_cell_numeric_and_blank_records_preserve_every_explicit_position() {
    let mut sheet = fixture::bof(0x0010);
    sheet.extend(fixture::label(2, 0, "Permit"));
    sheet.extend(fixture::label(2, 1, "Native Tons"));
    let mut multiple = [3u16.to_le_bytes(), 0u16.to_le_bytes()].concat();
    for value in [101, 25] {
        multiple.extend_from_slice(&1u16.to_le_bytes());
        multiple.extend_from_slice(&fixture::encoded_rk(value).to_le_bytes());
    }
    multiple.extend_from_slice(&1u16.to_le_bytes());
    sheet.extend(fixture::record(0x00BD, &multiple));
    let blanks = [4u16, 0, 1, 1, 1]
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect::<Vec<_>>();
    sheet.extend(fixture::record(0x00BE, &blanks));
    sheet.extend(fixture::record(0x000A, &[]));
    let mut selected = selection();
    selected.columns.truncate(2);
    selected.last_data_row = 5;
    let parsed = parse(&fixture::workbook_with_worksheet(sheet).container, selected).unwrap();
    assert_eq!(parsed.report.rows_in, 2);
    assert_eq!(
        parsed.accepted_rows[0].cells["SOURCE_TONS"],
        CellValue::Integer {
            value: 25,
            unit_native: "source_ton_unverified".into(),
        }
    );
    assert!(
        parsed.accepted_rows[1]
            .cells
            .values()
            .all(|cell| cell == &CellValue::Empty)
    );
}

#[test]
fn compound_structure_and_declared_budgets_fail_before_table_acceptance() {
    let input = fixture::selected_workbook();
    let mut bad = input.container.clone();
    fixture::put32(&mut bad, 44, u32::MAX);
    assert_eq!(
        parse(&bad, selection()).unwrap_err().reason,
        "ole2_allocation_table_budget_exceeded"
    );
    let mut bad = input.container.clone();
    fixture::put32(&mut bad, 512 + 2 * 4, 2);
    assert_eq!(
        parse(&bad, selection()).unwrap_err().reason,
        "ole2_sector_chain_cycle_or_overlap"
    );
    let mut bad = input.container.clone();
    fixture::put32(&mut bad, 1152 + 120, 33 * 1024 * 1024);
    assert_eq!(
        parse(&bad, selection()).unwrap_err().reason,
        "ole2_stream_byte_budget_exceeded"
    );
    let mut bad = input.container.clone();
    fixture::put32(&mut bad, 1152 + 72, 1);
    assert_eq!(
        parse(&bad, selection()).unwrap_err().reason,
        "invalid_ole2_directory_tree"
    );
    let encrypted = fixture::workbook_with_parts(
        fixture::selected_worksheet(),
        fixture::record(0x002F, &[1, 0]),
        fixture::shared_strings(),
    );
    assert_eq!(
        parse(&encrypted.container, selection()).unwrap_err().reason,
        "encrypted_biff8_workbook"
    );
}

#[test]
fn native_contact_headers_and_cross_row_numeric_tokens_keep_privacy_policy() {
    let mut private = dialect();
    private.pii_drop_columns = vec!["CONTACT_PHONE".into()];
    let mut selected = selection();
    selected.columns.truncate(2);
    selected.columns[0].expected_header = "CONTACT_PHONE".into();
    selected.columns[0].output_header = "CONTACT_PHONE".into();
    selected.last_data_row = 5;
    let workbook = |retained_tons_bits| {
        let mut sheet = fixture::bof(0x0010);
        sheet.extend(fixture::label(2, 0, "CONTACT_PHONE"));
        sheet.extend(fixture::label(2, 1, "Native Tons"));
        sheet.extend(fixture::number(3, 1, retained_tons_bits));
        sheet.extend(fixture::number(4, 0, 0x4093_4800_0000_0000)); // 1234 contact later
        sheet.extend(fixture::record(0x000A, &[]));
        fixture::workbook_with_worksheet(sheet)
    };
    let input = workbook(0x4093_4800_0000_0000); // 1234 copied into retained tons first
    let options = QuarantineOptions {
        workbook: Some(selected.clone()),
        ..Default::default()
    };
    for enforce_pii_residual_scan in [false, true] {
        let policy = QuarantineOptions {
            enforce_pii_residual_scan,
            ..options.clone()
        };
        let refusal = quarantine_bytes("va.dmm", &private, &input.container, &policy).unwrap_err();
        assert_eq!(
            (refusal.code.as_str(), refusal.exit_code),
            ("FQUARRY-REF-265", 7)
        );
        assert_eq!(refusal.reason, "pii_residual_token_survived_quarantine");
    }
    let clean = workbook(0x4039_0000_0000_0000); // 25 retained; 1234 only in dropped contact
    let report = quarantine_bytes("va.dmm", &private, &clean.container, &options).unwrap();
    assert_eq!(report.report.pii_tokens_detected, 0);
    assert_eq!(report.report.rows_in, 2);
    assert_eq!(report.accepted_rows.len(), 2);
    assert!(report.quarantined_rows.is_empty());
    assert!(report.excluded_rows.is_empty());
    assert_eq!(
        report.accepted_rows[0].cells["SOURCE_TONS"],
        CellValue::Integer {
            value: 25,
            unit_native: "source_ton_unverified".into(),
        }
    );
    assert_eq!(
        report.accepted_rows[1].cells["SOURCE_TONS"],
        CellValue::Empty
    );
    assert!(
        !report
            .headers
            .iter()
            .any(|header| header == "CONTACT_PHONE")
    );
    assert!(
        !serde_json::to_string(&report)
            .unwrap()
            .contains("CONTACT_PHONE")
    );
    selected.columns[0].output_header = "PERMIT_ID".into();
    assert_eq!(
        quarantine_bytes(
            "va.dmm",
            &private,
            &input.container,
            &QuarantineOptions {
                workbook: Some(selected),
                ..Default::default()
            }
        )
        .unwrap_err()
        .reason,
        "biff8_pii_column_mapping_refused"
    );
}

fn run_worker(raw: &[u8], selected: WorkbookSelection) -> QuarantineWorkerReply {
    let temp = tempdir().unwrap();
    let path = temp.path().join("synthetic.xls");
    fs::write(&path, raw).unwrap();
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "va.dmm".into(),
        dialect_id: "va_dmm_xls_biff8_v1".into(),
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
fn ingest_executable_emits_only_verified_native_summary_or_typed_refusal() {
    let input = fixture::selected_workbook();
    match run_worker(&input.container, selection()).result {
        QuarantineWorkerResult::Accepted { summary } => {
            assert_eq!(summary.accepted_tons_sum, "150");
            assert_eq!(summary.report.rows_in, 5);
            assert_eq!(summary.report.rows_excluded, 1);
            assert_eq!(summary.suppressed_cells_count, 1);
            assert!(summary.parsed_ole2_biff8);
            assert_eq!(
                summary.biff8_workbook.unwrap().worksheet_sha256,
                sha256_wire_digest(&input.worksheet)
            );
        }
        other => panic!("expected native BIFF8 acceptance, got {other:?}"),
    }
    let mut wrong = selection();
    wrong.columns[1].expected_header = "WRONG".into();
    match run_worker(&input.container, wrong).result {
        QuarantineWorkerResult::Refused { refusal } => {
            assert_eq!(refusal.reason, "biff8_header_identity_mismatch")
        }
        other => panic!("expected native BIFF8 refusal, got {other:?}"),
    }
}
