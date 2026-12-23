#![forbid(unsafe_code)]
//! Real worker-process controls over synthetic bytes. These prove neither source
//! admission nor independent corpus qualification.

use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;
use std::process::{Command, Output};

use fquarry_ingest::sha256_wire_digest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::quarantine_worker::{
    JsonTableColumn, JsonTableSelection, JsonTableShape, MAX_WORKER_REPLY_BYTES,
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerReply, QuarantineWorkerRequest,
    QuarantineWorkerResult, QuarantineWorkerSummary, WORKER_REPLY_BUDGET, decode_worker_reply,
};
use tempfile::tempdir;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const DIALECTS: &str = include_str!("../../../../registries/dialects.toml");
const ROWS: &[u8] = b"MINE_ID|CURRENT_MINE_NAME|PRODUCTION_TONS|HOURS\r\n4100001|\"San Jos\xe9 \"private-row-marker\"\"|25|50\r\n";

fn archive(method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file(
            "nested/private-member-marker.txt",
            SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
    writer.write_all(ROWS).unwrap();
    writer.finish().unwrap().into_inner()
}

fn request(raw: &[u8], source: &str, dialect: &str) -> QuarantineWorkerRequest {
    QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: source.into(),
        dialect_id: dialect.into(),
        content_sha256: sha256_wire_digest(raw),
        dialect_registry_sha256: sha256_wire_digest(DIALECTS.as_bytes()),
        check_pii: true,
        workbook: None,
        json_table: None,
        pdf_table: None,
    }
}

fn argv(path: &Path, request: &QuarantineWorkerRequest) -> Vec<String> {
    let mut args = vec![
        "--file".into(),
        path.to_str().unwrap().into(),
        "--source".into(),
        request.source_id.clone(),
        "--dialect".into(),
        request.dialect_id.clone(),
        "--content-sha256".into(),
        request.content_sha256.as_str().into(),
        "--registry-sha256".into(),
        request.dialect_registry_sha256.as_str().into(),
    ];
    if request.check_pii {
        args.push("--check-pii".into());
    }
    if let Some(selection) = &request.workbook {
        args.extend([
            "--workbook-table-json".into(),
            serde_json::to_string(selection).unwrap(),
        ]);
    }
    if let Some(selection) = &request.json_table {
        args.extend([
            "--json-table-json".into(),
            serde_json::to_string(selection).unwrap(),
        ]);
    }
    args
}

fn run(path: &Path, request: &QuarantineWorkerRequest) -> (Output, QuarantineWorkerReply) {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
        .args(argv(path, request))
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    assert!(output.stdout.len() <= MAX_WORKER_REPLY_BYTES);
    let exit = output.status.code().expect("worker must exit normally");
    let reply = decode_worker_reply(&output.stdout, request, exit).unwrap();
    let mut canonical = to_jcs_bytes(&reply, WORKER_REPLY_BUDGET).unwrap();
    canonical.push(b'\n');
    assert_eq!(output.stdout, canonical);
    (output, reply)
}

fn accepted(reply: &QuarantineWorkerReply) -> &QuarantineWorkerSummary {
    match &reply.result {
        QuarantineWorkerResult::Accepted { summary } => summary,
        other => panic!("expected accepted summary, got {other:?}"),
    }
}

fn refused(reply: &QuarantineWorkerReply, code: &str, exit: u8, reason: &str) {
    assert_eq!(reply.exit_code(), exit);
    match &reply.result {
        QuarantineWorkerResult::Refused { refusal } => {
            assert_eq!(refusal.code, code);
            assert_eq!(refusal.reason, reason);
            assert_eq!(refusal.canonical_code(), Some(code));
        }
        other => panic!("expected refusal, got {other:?}"),
    }
}

#[test]
fn binary_preserves_plain_and_stored_deflated_latin1_inner_quote_reports() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.dat");
    fs::write(&path, ROWS).unwrap();
    let (_, plain) = run(&path, &request(ROWS, "msha.mines", "msha_pipe_zip_v1"));
    let plain = accepted(&plain);
    assert_eq!(plain.report.rows_in, 1);
    assert_eq!(plain.report.rows_accepted, 1);
    assert_eq!(plain.accepted_tons_sum, "25");
    assert!(plain.zip_member.is_none());
    let quoting = plain.unescaped_quoting.as_ref().unwrap();
    assert_eq!(quoting.cells_with_inner_quotes, 1);
    assert_eq!(quoting.rejoined_sha256, sha256_wire_digest(ROWS));
    for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
        let raw = archive(method);
        fs::write(&path, &raw).unwrap();
        let (output, reply) = run(&path, &request(&raw, "msha.mines", "msha_pipe_zip_v1"));
        let summary = accepted(&reply);
        assert_eq!(summary.report, plain.report);
        assert_eq!(summary.accepted_tons_sum, "25");
        assert_eq!(summary.unescaped_quoting, plain.unescaped_quoting);
        assert!(summary.report.conserves_rows());
        summary.report.verify_digest().unwrap();
        let zip = summary.zip_member.as_ref().unwrap();
        assert_eq!(zip.archive_sha256, sha256_wire_digest(&raw));
        assert_eq!(zip.member_sha256, sha256_wire_digest(ROWS));
        assert_eq!(zip.archive_bytes, raw.len() as u64);
        assert_eq!(zip.member_bytes, ROWS.len() as u64);
        assert_eq!(zip.archive_entries, 1);
        assert!(!summary.parsed_ole2_biff8);
        let rendered = String::from_utf8(output.stdout).unwrap();
        for private in [
            "private-row-marker",
            "private-member-marker",
            "4100001",
            "San Jos",
        ] {
            assert!(!rendered.contains(private), "worker disclosed {private}");
        }
    }
}

#[test]
fn binary_refuses_file_mutation_and_registry_mismatch_against_dispatch_identity() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.txt");
    let original = request(ROWS, "msha.mines", "msha_pipe_zip_v1");
    fs::write(&path, b"MINE_ID|HOURS\r\nchanged-private-value|99\r\n").unwrap();
    let (output, reply) = run(&path, &original);
    refused(&reply, "FQUARRY-REF-232", 8, "worker_input_digest_mismatch");
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("changed-private-value")
    );

    fs::write(&path, ROWS).unwrap();
    let mut changed_registry = original;
    changed_registry.dialect_registry_sha256 = sha256_wire_digest(b"different registry");
    let (_, reply) = run(&path, &changed_registry);
    refused(&reply, "FQUARRY-REF-232", 8, "worker_registry_mismatch");
}

#[test]
fn binary_returns_content_free_nonzero_privacy_and_zip_refusals() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.dat");
    let pii = b"USDOT_NUMBER,LEGAL_NAME,EMAIL_ADDRESS\n1,secret-person@example.test,secret-person@example.test\n";
    fs::write(&path, pii).unwrap();
    let (output, reply) = run(&path, &request(pii, "fmcsa.census", "fmcsa_census_csv_v1"));
    refused(
        &reply,
        "FQUARRY-REF-265",
        7,
        "pii_residual_token_survived_quarantine",
    );
    let rendered = String::from_utf8(output.stdout).unwrap();
    assert!(!rendered.contains("secret-person"));
    assert!(!rendered.contains("example.test"));

    let two_readings = b"MINE_ID|CURRENT_MINE_NAME\r\n4100001|\"private-left|private-right\"\r\n";
    fs::write(&path, two_readings).unwrap();
    let (output, reply) = run(
        &path,
        &request(two_readings, "msha.mines", "msha_pipe_zip_v1"),
    );
    refused(&reply, "FQUARRY-REF-261", 8, "unexpected_delimiter_count");
    let rendered = String::from_utf8(output.stdout).unwrap();
    assert!(!rendered.contains("private-"));

    let bad_zip = b"PK\x03\x04private-corrupt-archive-marker";
    fs::write(&path, bad_zip).unwrap();
    let (output, reply) = run(&path, &request(bad_zip, "msha.mines", "msha_pipe_zip_v1"));
    refused(&reply, "FQUARRY-REF-261", 8, "invalid_zip_archive");
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("private-corrupt-archive-marker")
    );
}

#[test]
fn binary_rejects_duplicate_options_and_flags_without_echoing_argv() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.txt");
    fs::write(&path, ROWS).unwrap();
    let request = request(ROWS, "msha.mines", "msha_pipe_zip_v1");
    for extra in [
        vec!["--source", "private-duplicate-value"],
        vec!["--check-pii"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
            .args(argv(&path, &request))
            .args(extra)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(
            output.stderr.as_slice(),
            b"FQUARRY-REF-492: invalid quarantine worker arguments\n"
        );
    }
}

#[test]
fn binary_refuses_contact_pii_copied_into_a_numeric_total() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.csv");
    for phone in ["2025550101", "02025550101"] {
        let pii =
            format!("USDOT_NUMBER,LEGAL_NAME,TELEPHONE,TONS\n1,Safe Carrier,{phone},{phone}\n");
        fs::write(&path, &pii).unwrap();
        for check_pii in [false, true] {
            let mut input = request(pii.as_bytes(), "fmcsa.census", "fmcsa_census_csv_v1");
            input.check_pii = check_pii;
            let (output, reply) = run(&path, &input);
            refused(
                &reply,
                "FQUARRY-REF-265",
                7,
                "pii_residual_token_survived_quarantine",
            );
            let rendered = String::from_utf8(output.stdout).unwrap();
            assert!(!rendered.contains("2025550101"));
            assert!(!rendered.contains("accepted_tons_sum"));
        }
    }
}

#[test]
fn binary_refuses_noninteger_selected_tons_without_inventing_zero_or_fallback() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.csv");
    for value in [
        "170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105729",
        "1.5",
        "unparseable-private-value",
    ] {
        let raw = format!("PERMIT_ID,PRODUCTION_TONS,TONS\nP1,{value},25\n");
        fs::write(&path, &raw).unwrap();
        let (output, reply) = run(
            &path,
            &request(raw.as_bytes(), "pa.dep_im", "pa_dep_im_xlsx_v1"),
        );
        refused(
            &reply,
            "FQUARRY-REF-261",
            8,
            "accepted_tons_value_not_exact_integer",
        );
        assert!(!String::from_utf8(output.stdout).unwrap().contains(value));
    }

    let raw = b"PERMIT_ID,TONS\nP1,\nP2,W\nP3,25\n";
    fs::write(&path, raw).unwrap();
    let (_, reply) = run(&path, &request(raw, "pa.dep_im", "pa_dep_im_xlsx_v1"));
    let summary = accepted(&reply);
    assert_eq!(summary.report.rows_accepted, 3);
    assert_eq!(summary.suppressed_cells_count, 1);
    assert_eq!(summary.accepted_tons_sum, "25");
}

#[test]
fn binary_preserves_exact_integer_boundaries_and_refuses_total_overflow() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("input.csv");
    for (value, increment) in [(i128::MAX, 1), (i128::MIN, -1)] {
        let exact = format!("PERMIT_ID,TONS\nP1,{value}\nP2,0\n");
        fs::write(&path, &exact).unwrap();
        let (_, reply) = run(
            &path,
            &request(exact.as_bytes(), "pa.dep_im", "pa_dep_im_xlsx_v1"),
        );
        assert_eq!(accepted(&reply).accepted_tons_sum, value.to_string());

        let overflow = format!("PERMIT_ID,TONS\nP1,{value}\nP2,{increment}\n");
        fs::write(&path, &overflow).unwrap();
        let (_, reply) = run(
            &path,
            &request(overflow.as_bytes(), "pa.dep_im", "pa_dep_im_xlsx_v1"),
        );
        refused(&reply, "FQUARRY-REF-261", 8, "accepted_tons_sum_overflow");
    }
}

fn json_selection() -> JsonTableSelection {
    JsonTableSelection {
        pointer: "/records".into(),
        shape: JsonTableShape::RecordArray,
        columns: [("id", "PERMIT_ID"), ("value", "TONS"), ("note", "NAME")]
            .into_iter()
            .map(|(field, output_header)| JsonTableColumn {
                field: field.into(),
                output_header: output_header.into(),
            })
            .collect(),
    }
}

#[test]
fn binary_json_preserves_exact_totals_and_nulls_without_disclosing_rows() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("response.json");
    let raw = br#"{"records":[
        {"id":"A","value":9007199254740993,"note":"private-json-row-marker"},
        {"id":"B","value":2.5e1,"note":""},
        {"id":"C","value":null,"note":""}
    ]}"#;
    fs::write(&path, raw).unwrap();
    let mut input = request(raw, "sec.edgar", "sec_edgar_json_v1");
    input.json_table = Some(json_selection());
    let (output, reply) = run(&path, &input);
    let summary = accepted(&reply);
    assert_eq!(summary.accepted_tons_sum, "9007199254741018");
    assert_eq!(summary.report.rows_in, 3);
    assert_eq!(summary.report.rows_accepted, 3);
    assert_eq!(summary.report.rows_dropped, 0);
    assert!(summary.report.conserves_rows());
    let table = summary.json_table.as_ref().unwrap();
    assert_eq!(table.document_sha256, sha256_wire_digest(raw));
    assert_eq!(
        (
            table.selected_rows,
            table.selected_columns,
            table.null_cells
        ),
        (3, 3, 1)
    );
    assert!(
        !String::from_utf8(output.stdout)
            .unwrap()
            .contains("private-json-row-marker")
    );
}

#[test]
fn binary_json_refuses_fractional_totals_overflow_extra_fields_and_missing_selection() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("response.json");
    for (raw, reason) in [
        (
            r#"{"records":[{"id":"A","value":1.5,"note":""}]}"#,
            "accepted_tons_value_not_exact_integer",
        ),
        (
            r#"{"records":[{"id":"A","value":1e10000,"note":""}]}"#,
            "json_integer_out_of_range",
        ),
        (
            r#"{"records":[{"id":"A","value":1,"note":"","extra":"private-extra"}]}"#,
            "json_record_fields_do_not_match_selection",
        ),
    ] {
        fs::write(&path, raw).unwrap();
        let mut input = request(raw.as_bytes(), "sec.edgar", "sec_edgar_json_v1");
        input.json_table = Some(json_selection());
        let (output, reply) = run(&path, &input);
        refused(&reply, "FQUARRY-REF-261", 8, reason);
        assert!(
            !String::from_utf8(output.stdout)
                .unwrap()
                .contains("private-extra")
        );
    }
    let raw = b"[]";
    fs::write(&path, raw).unwrap();
    let (_, reply) = run(&path, &request(raw, "sec.edgar", "sec_edgar_json_v1"));
    refused(&reply, "FQUARRY-REF-261", 8, "missing_json_table_selection");
}
