#![forbid(unsafe_code)]
//! Synthetic public-command controls. The ignored cross-closure control requires
//! a separately built real ingest executable and fails if it is not configured.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use fquarry_cli::envelope::decode_rendered_line;
use fquarry_runtime::intake::ExecutionControl;
use fquarry_runtime::quarantine::run_quarantine_worker;
use fquarry_runtime::supervise::{ProcessWitness, verify_supervision_witness};
use fquarry_wire::corpus::quarantine_worker::{
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerResult,
};
use fquarry_wire::corpus::sha256_wire_digest;
use fquarry_wire::envelope::Envelope;
use fquarry_wire::noclaim::NoClaimFlags;
use serde_json::Value;
use tempfile::tempdir;

#[path = "../../../tests/fixtures/biff8_workbook.rs"]
mod biff8_fixture;

const DIALECTS: &str = include_str!("../../../registries/dialects.toml");
const ROWS: &[u8] = b"MINE_ID|CURRENT_MINE_NAME|PRODUCTION_TONS|HOURS\r\n4100001|\"San Jos\xe9 \"private-row-marker\"\"|25|50\r\n";

fn args(file: &Path, dialect: &str, source: &str, worker: Option<&Path>) -> Vec<String> {
    let mut result = vec![
        "data".into(),
        "quarantine".into(),
        "--file".into(),
        file.to_str().unwrap().into(),
        "--dialect".into(),
        dialect.into(),
        "--source".into(),
        source.into(),
        "--emit-report".into(),
        "--check-pii".into(),
        "--json".into(),
    ];
    if let Some(worker) = worker {
        result.extend(["--worker-bin".into(), worker.to_str().unwrap().into()]);
    }
    result
}

fn invoke(args: &[String], cwd: &Path) -> (Vec<u8>, Envelope<Value>) {
    // The compiled-in path exists only where this test was built, so a script that ships its
    // programs names the `fquarry` that it means by an absolute path.
    let program = std::env::var_os("FQUARRY_TEST_BIN")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_fquarry").into());
    assert!(Path::new(&program).is_absolute());
    let output = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let (envelope, canonical) = decode_rendered_line(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(i32::from(envelope.exit.as_u8())));
    assert_eq!(envelope.flags, NoClaimFlags::FALSE);
    (canonical, envelope)
}

fn assert_refusal(envelope: &Envelope<Value>, code: &str, exit: u8) {
    assert_eq!(envelope.exit.as_u8(), exit);
    assert_eq!(envelope.refusal.as_ref().unwrap().code, code);
    assert!(envelope.data.is_none());
}

// Standard Stored ZIP members, built without linking a parser or compressor
// into main. Local/central records share the exact CRC32, sizes and offsets.
fn stored_zip(name: &str, bytes: &[u8]) -> Vec<u8> {
    stored_zip_members(&[(name, bytes)])
}

fn stored_zip_members(members: &[(&str, &[u8])]) -> Vec<u8> {
    fn u16le(output: &mut Vec<u8>, value: u16) {
        output.extend_from_slice(&value.to_le_bytes());
    }
    fn u32le(output: &mut Vec<u8>, value: u32) {
        output.extend_from_slice(&value.to_le_bytes());
    }
    let mut zip = Vec::new();
    let mut directory = Vec::new();
    for (name, bytes) in members {
        let offset = u32::try_from(zip.len()).unwrap();
        let mut crc = !0_u32;
        for byte in *bytes {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 0 {
                    crc >> 1
                } else {
                    (crc >> 1) ^ 0xedb8_8320
                };
            }
        }
        crc = !crc;
        let size = u32::try_from(bytes.len()).unwrap();
        let name_len = u16::try_from(name.len()).unwrap();
        u32le(&mut zip, 0x0403_4b50);
        for field in [20, 0, 0, 0, 33] {
            u16le(&mut zip, field);
        }
        u32le(&mut zip, crc);
        u32le(&mut zip, size);
        u32le(&mut zip, size);
        u16le(&mut zip, name_len);
        u16le(&mut zip, 0);
        zip.extend_from_slice(name.as_bytes());
        zip.extend_from_slice(bytes);

        u32le(&mut directory, 0x0201_4b50);
        for field in [20, 20, 0, 0, 0, 33] {
            u16le(&mut directory, field);
        }
        u32le(&mut directory, crc);
        u32le(&mut directory, size);
        u32le(&mut directory, size);
        for field in [name_len, 0, 0, 0, 0] {
            u16le(&mut directory, field);
        }
        u32le(&mut directory, 0);
        u32le(&mut directory, offset);
        directory.extend_from_slice(name.as_bytes());
    }
    let directory_at = u32::try_from(zip.len()).unwrap();
    let directory_size = u32::try_from(directory.len()).unwrap();
    zip.extend_from_slice(&directory);
    u32le(&mut zip, 0x0605_4b50);
    let count = u16::try_from(members.len()).unwrap();
    for field in [0, 0, count, count] {
        u16le(&mut zip, field);
    }
    u32le(&mut zip, directory_size);
    u32le(&mut zip, directory_at);
    u16le(&mut zip, 0);
    zip
}

#[test]
fn zip_requires_an_available_explicit_isolated_worker() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.zip");
    fs::write(&file, stored_zip("rows.txt", ROWS)).unwrap();
    let (_, missing_option) = invoke(
        &args(&file, "msha_pipe_zip_v1", "msha.mines", None),
        temp.path(),
    );
    assert_refusal(&missing_option, "FQUARRY-REF-531", 4);
    let absent = temp.path().join("not-built-ingest-worker");
    let (_, missing_binary) = invoke(
        &args(&file, "msha_pipe_zip_v1", "msha.mines", Some(&absent)),
        temp.path(),
    );
    assert_refusal(&missing_binary, "FQUARRY-REF-531", 4);
}

fn biff8_selection() -> Value {
    serde_json::json!({
        "sheet":"2025", "header_row":3, "first_data_row":4, "last_data_row":8,
        "columns":[
            {"column":"A", "expected_header":"Permit", "output_header":"PERMIT_ID"},
            {"column":"B", "expected_header":"Native Tons", "output_header":"SOURCE_TONS"},
            {"column":"C", "expected_header":"Company", "output_header":"COMPANY"},
            {"column":"D", "expected_header":"Kind", "output_header":"ROW_KIND"},
            {"column":"E", "expected_header":"Hours", "output_header":"HOURS"}
        ],
    })
}

#[test]
fn native_biff8_requires_an_available_explicit_isolated_worker() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.xls");
    fs::write(&file, biff8_fixture::selected_workbook().container).unwrap();
    let (_, missing_option) = invoke(
        &args(&file, "va_dmm_xls_biff8_v1", "va.dmm", None),
        temp.path(),
    );
    assert_refusal(&missing_option, "FQUARRY-REF-531", 4);
    let absent = temp.path().join("not-built-ingest-worker");
    let table = temp.path().join("selection.json");
    fs::write(&table, serde_json::to_vec(&biff8_selection()).unwrap()).unwrap();
    let mut command = args(&file, "va_dmm_xls_biff8_v1", "va.dmm", Some(&absent));
    command.extend(["--workbook-table".into(), table.to_str().unwrap().into()]);
    let (_, missing_binary) = invoke(&command, temp.path());
    assert_refusal(&missing_binary, "FQUARRY-REF-531", 4);
}

#[test]
fn worker_options_refuse_relative_binaries_stdin_and_invalid_deadlines() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.txt");
    fs::write(&file, ROWS).unwrap();
    let missing = temp.path().join("not-built-ingest-worker");
    let mut cases = vec![
        args(
            &file,
            "msha_pipe_zip_v1",
            "msha.mines",
            Some(Path::new("relative-worker")),
        ),
        args(
            Path::new("-"),
            "msha_pipe_zip_v1",
            "msha.mines",
            Some(&missing),
        ),
    ];
    let mut no_worker = args(&file, "msha_pipe_zip_v1", "msha.mines", None);
    no_worker.extend(["--timeout-ms".into(), "10".into()]);
    cases.push(no_worker);
    for timeout in ["30001", "invalid-timeout", "-1"] {
        let mut case = args(&file, "msha_pipe_zip_v1", "msha.mines", Some(&missing));
        case.extend(["--timeout-ms".into(), timeout.into()]);
        cases.push(case);
    }
    for case in cases {
        let (_, envelope) = invoke(&case, temp.path());
        assert_refusal(&envelope, "FQUARRY-REF-492", 2);
    }
}

#[test]
fn workbook_table_requires_worker_and_validates_selection_before_spawning() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("table.xlsx");
    fs::write(&input, b"synthetic input never parsed by an absent worker").unwrap();
    let table = temp.path().join("table.json");
    let missing_worker = temp.path().join("not-built-ingest-worker");
    let valid = serde_json::json!({
        "sheet": "2025", "header_row": 1, "first_data_row": 2, "last_data_row": 3,
        "columns": [
            {"column": "A", "expected_header": "Permit", "output_header": "PERMIT_ID"},
            {"column": "B", "expected_header": "Total Tons Production", "output_header": "PRODUCTION_TONS"}
        ]
    });
    fs::write(&table, serde_json::to_vec(&valid).unwrap()).unwrap();
    let with_table = |worker: Option<&Path>| {
        let mut command = args(&input, "pa_dep_im_xlsx_v1", "pa.dep_im", worker);
        command.extend(["--workbook-table".into(), table.to_str().unwrap().into()]);
        command
    };
    let (_, envelope) = invoke(&with_table(None), temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-492", 2);
    let (_, envelope) = invoke(&with_table(Some(&missing_worker)), temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-531", 4);

    for mutation in ["range", "header", "duplicate", "unknown", "json", "budget"] {
        let mut value = valid.clone();
        match mutation {
            "range" => value["last_data_row"] = 1.into(),
            "header" => value["columns"][0]["expected_header"] = "".into(),
            "duplicate" => value["columns"][1]["column"] = "A".into(),
            "unknown" => value["infer_year"] = true.into(),
            _ => {}
        }
        let bytes = match mutation {
            "json" => b"{private-invalid-selection".to_vec(),
            "budget" => vec![b' '; 8193],
            _ => serde_json::to_vec(&value).unwrap(),
        };
        fs::write(&table, bytes).unwrap();
        let (rendered, envelope) = invoke(&with_table(Some(&missing_worker)), temp.path());
        assert_refusal(&envelope, "FQUARRY-REF-492", 2);
        assert!(
            !String::from_utf8(rendered)
                .unwrap()
                .contains("private-invalid-selection")
        );
    }
}

fn json_table_selection(shape: &str) -> Value {
    serde_json::json!({
        "pointer":"/records", "shape":shape,
        "columns":[
            {"field":"id", "output_header":"PERMIT_ID"},
            {"field":"value", "output_header":"TONS"},
            {"field":"note", "output_header":"NAME"}
        ]
    })
}

#[test]
fn json_requires_isolated_worker_and_explicit_valid_selection() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("response.json");
    let table = temp.path().join("selection.json");
    let missing_worker = temp.path().join("not-built-ingest-worker");
    fs::write(&input, br#"{"records":[]}"#).unwrap();
    let (_, envelope) = invoke(
        &args(&input, "tceq_nc_permit_json_v1", "tceq.apo", None),
        temp.path(),
    );
    assert_refusal(&envelope, "FQUARRY-REF-531", 4);
    // A JSON-only registered dialect cannot fall back to delimited text.
    fs::write(&input, b"VALUE\n1\n").unwrap();
    let (_, envelope) = invoke(
        &args(&input, "tceq_nc_permit_json_v1", "tceq.apo", None),
        temp.path(),
    );
    assert_refusal(&envelope, "FQUARRY-REF-531", 4);
    let valid = json_table_selection("record_array");
    fs::write(&table, serde_json::to_vec(&valid).unwrap()).unwrap();
    let with_table = |worker: Option<&Path>| {
        let mut command = args(&input, "sec_edgar_json_v1", "sec.edgar", worker);
        command.extend(["--json-table".into(), table.to_str().unwrap().into()]);
        command
    };
    let (_, envelope) = invoke(&with_table(None), temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-492", 2);
    let (_, envelope) = invoke(&with_table(Some(&missing_worker)), temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-531", 4);
    for mutation in ["pointer", "shape", "duplicate", "unknown", "json", "budget"] {
        let mut value = valid.clone();
        match mutation {
            "pointer" => value["pointer"] = "records".into(),
            "shape" => value["shape"] = "guess".into(),
            "duplicate" => value["columns"][1]["field"] = "id".into(),
            "unknown" => value["infer_fields"] = true.into(),
            _ => {}
        }
        let bytes = match mutation {
            "json" => b"{private-invalid-selection".to_vec(),
            "budget" => vec![b' '; 8193],
            _ => serde_json::to_vec(&value).unwrap(),
        };
        fs::write(&table, bytes).unwrap();
        let (rendered, envelope) = invoke(&with_table(Some(&missing_worker)), temp.path());
        assert_refusal(&envelope, "FQUARRY-REF-492", 2);
        assert!(
            !String::from_utf8(rendered)
                .unwrap()
                .contains("private-invalid-selection")
        );
    }
    // Conflicting selectors are usage errors before either selection is read.
    let mut conflicting = with_table(Some(&missing_worker));
    conflicting.extend([
        "--workbook-table".into(),
        temp.path()
            .join("absent-selection")
            .to_str()
            .unwrap()
            .into(),
    ]);
    let (_, envelope) = invoke(&conflicting, temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-492", 2);
}

#[test]
fn pdf_requires_isolated_worker_and_explicit_valid_selection() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.pdf");
    let table = temp.path().join("selection.json");
    let missing_worker = temp.path().join("not-built-ingest-worker");
    fs::write(&input, b"%PDF-1.7 no document after this line").unwrap();
    let (_, unselected) = invoke(&args(&input, "ok_dom_pdf_v1", "ok.dom", None), temp.path());
    assert_refusal(&unselected, "FQUARRY-REF-531", 4);
    let valid = serde_json::json!({
        "first_page": 1, "last_page": 1,
        "heading": "Invented tonnage", "header_end": "Mineral Tons", "ends": [],
        "columns": [
            {"left": 0, "right": 30000, "content": "label", "output_header": "MINERAL"},
            {"left": 30000, "right": 60000, "content": "integer", "output_header": "TONS"}
        ],
        "row_column": "TONS", "row_tolerance": 400,
        "totals": {"column": {"label": "Total", "columns": ["TONS"]}, "rounding": "exact"}
    });
    fs::write(&table, serde_json::to_vec(&valid).unwrap()).unwrap();
    let with_table = |worker: Option<&Path>| {
        let mut command = args(&input, "ok_dom_pdf_v1", "ok.dom", worker);
        command.extend(["--pdf-table".into(), table.to_str().unwrap().into()]);
        command
    };
    let (_, envelope) = invoke(&with_table(None), temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-492", 2);
    let (_, envelope) = invoke(&with_table(Some(&missing_worker)), temp.path());
    assert_refusal(&envelope, "FQUARRY-REF-531", 4);

    for mutation in ["pages", "overlap", "total", "unknown", "json", "budget"] {
        let mut value = valid.clone();
        match mutation {
            "pages" => value["last_page"] = 0.into(),
            "overlap" => value["columns"][1]["left"] = 29_999.into(),
            "total" => value["totals"]["column"]["columns"][0] = "MINERAL".into(),
            "unknown" => value["adjust_until_it_adds_up"] = true.into(),
            _ => {}
        }
        let bytes = match mutation {
            "json" => b"{private-invalid-selection".to_vec(),
            "budget" => vec![b' '; 8193],
            _ => serde_json::to_vec(&value).unwrap(),
        };
        fs::write(&table, bytes).unwrap();
        let (rendered, envelope) = invoke(&with_table(Some(&missing_worker)), temp.path());
        assert_refusal(&envelope, "FQUARRY-REF-492", 2);
        assert!(!String::from_utf8_lossy(&rendered).contains("private-invalid-selection"));
    }

    // Two selections are a usage error before either file is read.
    for other in ["--workbook-table", "--json-table"] {
        let absent = temp.path().join("absent-selection");
        let mut both = with_table(Some(&missing_worker));
        both.extend([other.into(), absent.to_str().unwrap().into()]);
        let (_, envelope) = invoke(&both, temp.path());
        assert_refusal(&envelope, "FQUARRY-REF-492", 2);
    }
}

fn assert_selected_tons_contract(cwd: &Path, worker: Option<&Path>) {
    let file = cwd.join("selected-tons.csv");
    for value in [
        "170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105729",
        "1.5",
        "not-an-integer",
    ] {
        // A malformed selected column must not silently fall back to TONS=25.
        fs::write(
            &file,
            format!("PERMIT_ID,PRODUCTION_TONS,TONS\nP1,{value},25\n"),
        )
        .unwrap();
        let (_, envelope) = invoke(&args(&file, "pa_dep_im_xlsx_v1", "pa.dep_im", worker), cwd);
        assert_refusal(&envelope, "FQUARRY-REF-261", 8);
        assert_eq!(
            envelope.refusal.as_ref().unwrap().reason,
            "accepted_tons_value_not_exact_integer",
        );
    }
    // Missing and suppressed selected quantities stay typed; neither selects
    // the lower-priority numeric field or adds its value to the exact total.
    fs::write(
        &file,
        b"PERMIT_ID,PRODUCTION_TONS,TONS\nP1,,25\nP2,W,25\nP3,25,99\n",
    )
    .unwrap();
    let (_, envelope) = invoke(&args(&file, "pa_dep_im_xlsx_v1", "pa.dep_im", worker), cwd);
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["accepted_tons_sum"], "25");
    assert_eq!(data["suppressed_cells_count"], 1);
    assert_eq!(data["report"]["rows_accepted"], 3);
    assert_eq!(data["report"]["rows_dropped"], 0);
}

#[test]
fn selected_tons_require_exact_integer_or_preserved_absence() {
    let temp = tempdir().unwrap();
    assert_selected_tons_contract(temp.path(), None);
}

fn configured_worker() -> PathBuf {
    let path = PathBuf::from(std::env::var_os("FQUARRY_INGEST_TEST_BIN").expect(
        "set FQUARRY_INGEST_TEST_BIN to a separately built absolute fquarry-ingest executable",
    ));
    assert!(
        path.is_absolute(),
        "FQUARRY_INGEST_TEST_BIN must be absolute"
    );
    assert!(
        path.is_file(),
        "configured ingest worker does not exist: {}",
        path.display()
    );
    fs::canonicalize(path).unwrap()
}

fn assert_reaped(witness: &ProcessWitness, exit: i32) {
    verify_supervision_witness(witness, Some(witness.pid), None, None).unwrap();
    assert_eq!(witness.verb_id, "data.quarantine");
    assert_eq!(witness.wait_exit_code, Some(exit));
    assert!(witness.wait_signal.is_none());
    assert!(witness.reap_observed);
    assert!(witness.pgid_gone);
    assert!(witness.reap_seq < witness.reservation_release_seq);
}

#[test]
#[ignore = "requires separately built real ingest executable in FQUARRY_INGEST_TEST_BIN"]
fn supervised_ingest_cross_closure_round_trip() {
    let worker = configured_worker();
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.zip");
    let raw = stored_zip("nested/private-member-marker.txt", ROWS);
    fs::write(&file, &raw).unwrap();

    // Scalar protocol values must not become ambient relative-file arguments.
    for collision in [
        "msha.mines".to_owned(),
        "msha_pipe_zip_v1".to_owned(),
        sha256_wire_digest(&raw).as_str().to_owned(),
        sha256_wire_digest(DIALECTS.as_bytes()).as_str().to_owned(),
    ] {
        fs::write(temp.path().join(collision), b"unrelated ambient file").unwrap();
    }
    let (rendered, envelope) = invoke(
        &args(&file, "msha_pipe_zip_v1", "msha.mines", Some(&worker)),
        temp.path(),
    );
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["report"]["rows_in"], 1);
    assert_eq!(data["report"]["rows_accepted"], 1);
    assert_eq!(data["report"]["rows_dropped"], 0);
    assert_eq!(data["accepted_tons_sum"], "25");
    assert_eq!(data["content_digest"], sha256_wire_digest(&raw).as_str());
    assert_eq!(
        data["ingest_worker"]["zip_member"]["member_sha256"],
        sha256_wire_digest(ROWS).as_str()
    );
    assert_eq!(
        data["ingest_worker"]["unescaped_quoting"],
        serde_json::json!({
            "cells_with_inner_quotes": 1,
            "rejoined_sha256": sha256_wire_digest(ROWS),
        })
    );
    assert_eq!(data["ingest_worker"]["independently_admitted"], false);
    let witness: ProcessWitness =
        serde_json::from_value(data["ingest_worker"]["process_witness"].clone()).unwrap();
    assert_reaped(&witness, 0);
    let rendered = String::from_utf8(rendered).unwrap();
    assert!(!rendered.contains("private-row-marker"));
    assert!(!rendered.contains("private-member-marker"));

    let plain = temp.path().join("input.txt");
    fs::write(&plain, ROWS).unwrap();
    let (_, plain_envelope) = invoke(
        &args(&plain, "msha_pipe_zip_v1", "msha.mines", None),
        temp.path(),
    );
    assert_eq!(plain_envelope.exit.as_u8(), 0);
    assert_eq!(
        data["report"],
        plain_envelope.data.as_ref().unwrap()["report"]
    );

    let pii = b"USDOT_NUMBER,LEGAL_NAME,EMAIL_ADDRESS\n1,secret-person@example.test,secret-person@example.test\n";
    let malformed = b"PK\x03\x04private-corrupt-archive-marker";
    for (bytes, dialect, source, code, exit, reason) in [
        (
            pii.as_slice(),
            "fmcsa_census_csv_v1",
            "fmcsa.census",
            "FQUARRY-REF-265",
            7,
            "pii_residual_token_survived_quarantine",
        ),
        (
            malformed.as_slice(),
            "msha_pipe_zip_v1",
            "msha.mines",
            "FQUARRY-REF-261",
            8,
            "invalid_zip_archive",
        ),
    ] {
        fs::write(&file, bytes).unwrap();
        let (rendered, envelope) =
            invoke(&args(&file, dialect, source, Some(&worker)), temp.path());
        assert_refusal(&envelope, code, exit);
        assert_eq!(envelope.refusal.as_ref().unwrap().reason, reason);
        let rendered = String::from_utf8(rendered).unwrap();
        for private in [
            "secret-person",
            "example.test",
            "private-corrupt-archive-marker",
        ] {
            assert!(!rendered.contains(private));
        }

        // The CLI intentionally omits worker internals on refusal. Check the
        // same real nonzero exchange at the runtime seam to observe its reap.
        let request = QuarantineWorkerRequest {
            schema: QUARANTINE_WORKER_SCHEMA.into(),
            source_id: source.into(),
            dialect_id: dialect.into(),
            content_sha256: sha256_wire_digest(bytes),
            dialect_registry_sha256: sha256_wire_digest(DIALECTS.as_bytes()),
            check_pii: true,
            workbook: None,
            json_table: None,
            pdf_table: None,
        };
        let (reply, witness) = run_quarantine_worker(
            &worker,
            &fs::canonicalize(&file).unwrap(),
            &request,
            &ExecutionControl::new(Duration::from_secs(30)),
        )
        .unwrap();
        assert_reaped(&witness, i32::from(exit));
        match reply.result {
            QuarantineWorkerResult::Refused { refusal } => {
                assert_eq!(refusal.code, code);
                assert_eq!(refusal.reason, reason);
            }
            other => panic!("expected a preserved nonzero worker refusal, got {other:?}"),
        }
    }

    // Dropping the phone column must also block its numeric copy from a total.
    let numeric_pii =
        b"USDOT_NUMBER,LEGAL_NAME,TELEPHONE,TONS\n1,Safe Carrier,2025550101,2025550101\n";
    fs::write(&file, numeric_pii).unwrap();
    for selected_worker in [None, Some(worker.as_path())] {
        let (rendered, envelope) = invoke(
            &args(
                &file,
                "fmcsa_census_csv_v1",
                "fmcsa.census",
                selected_worker,
            ),
            temp.path(),
        );
        assert_refusal(&envelope, "FQUARRY-REF-265", 7);
        assert_eq!(
            envelope.refusal.as_ref().unwrap().reason,
            "pii_residual_token_survived_quarantine",
        );
        assert!(!String::from_utf8(rendered).unwrap().contains("2025550101"));
    }
    assert_selected_tons_contract(temp.path(), Some(&worker));
}

#[test]
#[ignore = "requires separately built real ingest executable in FQUARRY_INGEST_TEST_BIN"]
fn supervised_xlsx_cross_closure_round_trip() {
    let worker = configured_worker();
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.xlsx");
    let table = temp.path().join("selection.json");
    let content_types = br#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
 <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
 <Default Extension="xml" ContentType="application/xml"/>
 <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
 <Override PartName="/xl/worksheets/private-sheet-marker.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;
    let root_rels = br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
 <Relationship Id="office" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;
    let workbook = br#"<?xml version="1.0" encoding="UTF-8"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
 <sheets><sheet name="2025" sheetId="1" r:id="selected"/></sheets>
</workbook>"#;
    let workbook_rels = br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
 <Relationship Id="selected" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/private-sheet-marker.xml"/>
</Relationships>"#;
    let worksheet = br#"<?xml version="1.0" encoding="UTF-8"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>
 <row r="1"><c r="A1" t="inlineStr"><is><t>private-unselected-title</t></is></c></row>
 <row r="2"><c r="A2" t="inlineStr"><is><t>Permit</t></is></c><c r="B2" t="inlineStr"><is><t>Total Tons Production</t></is></c></row>
 <row r="3"><c r="A3" t="inlineStr"><is><t>private-xlsx-row-1</t></is></c><c r="B3" t="n"><v>25</v></c></row>
 <row r="4"><c r="A4" t="inlineStr"><is><t>private-xlsx-row-2</t></is></c><c r="B4"><v>7</v></c></row>
 <row r="5"><c r="A5" t="inlineStr"><is><t>private-unselected-permit</t></is></c><c r="B5"><v>900</v></c></row>
</sheetData></worksheet>"#;
    let members: [(&str, &[u8]); 5] = [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", workbook_rels),
        ("xl/worksheets/private-sheet-marker.xml", worksheet),
    ];
    let raw = stored_zip_members(&members);
    fs::write(&file, &raw).unwrap();
    let mut selection = serde_json::json!({
        "sheet":"2025", "header_row":2, "first_data_row":3, "last_data_row":4,
        "columns":[
            {"column":"A", "expected_header":"Permit", "output_header":"PERMIT_ID"},
            {"column":"B", "expected_header":"Total Tons Production", "output_header":"PRODUCTION_TONS"}
        ],
    });
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let mut command = args(&file, "pa_dep_im_xlsx_v1", "pa.dep_im", Some(&worker));
    command.extend(["--workbook-table".into(), table.to_str().unwrap().into()]);
    let (rendered, envelope) = invoke(&command, temp.path());
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    // Only explicit rows 3..4 contribute: 25 + 7 = 32; the later 900 is outside
    // the selected table. The title never substitutes for the selected header.
    assert_eq!(data["accepted_tons_sum"], "32");
    assert_eq!(data["report"]["rows_in"], 2);
    assert_eq!(data["report"]["rows_accepted"], 2);
    assert_eq!(data["report"]["rows_quarantined"], 0);
    assert_eq!(data["report"]["rows_excluded"], 0);
    assert_eq!(data["report"]["rows_dropped"], 0);
    assert_eq!(data["content_digest"], sha256_wire_digest(&raw).as_str());
    let ingest = &data["ingest_worker"];
    assert_eq!(ingest["workbook_selection"], selection);
    assert_eq!(
        ingest["workbook"]["archive_sha256"],
        sha256_wire_digest(&raw).as_str()
    );
    assert_eq!(
        ingest["workbook"]["worksheet_sha256"],
        sha256_wire_digest(worksheet).as_str()
    );
    assert_eq!(ingest["workbook"]["archive_entries"], 5);
    assert_eq!(
        ingest["workbook"]["expanded_xml_bytes"],
        members
            .iter()
            .map(|(_, bytes)| bytes.len() as u64)
            .sum::<u64>()
    );
    assert!(ingest["workbook"]["shared_strings_sha256"].is_null());
    assert!(ingest["zip_member"].is_null());
    assert_eq!(ingest["parsed_ole2_biff8"], false);
    assert_eq!(ingest["independently_admitted"], false);
    let witness: ProcessWitness =
        serde_json::from_value(ingest["process_witness"].clone()).unwrap();
    assert_reaped(&witness, 0);
    assert!(!String::from_utf8(rendered).unwrap().contains("private-"));

    selection["columns"][1]["expected_header"] = "wrong-private-header-marker".into();
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let (rendered, refused) = invoke(&command, temp.path());
    assert_refusal(&refused, "FQUARRY-REF-261", 8);
    assert_eq!(
        refused.refusal.as_ref().unwrap().reason,
        "xlsx_header_identity_mismatch"
    );
    assert!(!String::from_utf8(rendered).unwrap().contains("private-"));
}

#[test]
#[ignore = "requires separately built real ingest executable in FQUARRY_INGEST_TEST_BIN"]
fn supervised_biff8_cross_closure_round_trip() {
    let worker = configured_worker();
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.xls");
    let table = temp.path().join("selection.json");
    let workbook = biff8_fixture::selected_workbook();
    fs::write(&file, &workbook.container).unwrap();
    let mut selection = biff8_selection();
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let mut command = args(&file, "va_dmm_xls_biff8_v1", "va.dmm", Some(&worker));
    command.extend(["--workbook-table".into(), table.to_str().unwrap().into()]);
    let (rendered, envelope) = invoke(&command, temp.path());
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    // Exact stored NUMBER 25 + RK 125 = 150. The other year's 999 and the
    // structural subtotal do not contribute. Sparse row 6 and W suppression remain.
    assert_eq!(data["accepted_tons_sum"], "150");
    assert_eq!(data["suppressed_cells_count"], 1);
    assert_eq!(data["report"]["rows_in"], 5);
    assert_eq!(data["report"]["rows_accepted"], 4);
    assert_eq!(data["report"]["rows_quarantined"], 0);
    assert_eq!(data["report"]["rows_excluded"], 1);
    assert_eq!(data["report"]["rows_dropped"], 0);
    assert_eq!(data["report"]["structural_subtotals_tagged"], 1);
    assert_eq!(
        data["content_digest"],
        sha256_wire_digest(&workbook.container).as_str()
    );
    let ingest = &data["ingest_worker"];
    assert_eq!(ingest["workbook_selection"], selection);
    assert!(ingest["workbook"].is_null());
    assert!(ingest["zip_member"].is_null());
    assert_eq!(ingest["parsed_ole2_biff8"], true);
    assert_eq!(ingest["independently_admitted"], false);
    let provenance = &ingest["biff8_workbook"];
    assert_eq!(
        provenance["container_sha256"],
        sha256_wire_digest(&workbook.container).as_str()
    );
    assert_eq!(
        provenance["workbook_stream_sha256"],
        sha256_wire_digest(&workbook.workbook_stream).as_str()
    );
    assert_eq!(
        provenance["worksheet_sha256"],
        sha256_wire_digest(&workbook.worksheet).as_str()
    );
    assert_eq!(provenance["workbook_stream_bytes"], 4096);
    assert_eq!(provenance["container_sectors"], 10);
    assert_eq!(provenance["records_scanned"], 30);
    let witness: ProcessWitness =
        serde_json::from_value(ingest["process_witness"].clone()).unwrap();
    assert_reaped(&witness, 0);
    let rendered = String::from_utf8(rendered).unwrap();
    for private in ["Total Recycling Corp", "North &", "WRONG_YEAR_HEADER"] {
        assert!(!rendered.contains(private));
    }

    selection["columns"][1]["expected_header"] = "private-wrong-native-header".into();
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let (rendered, refused) = invoke(&command, temp.path());
    assert_refusal(&refused, "FQUARRY-REF-261", 8);
    assert_eq!(
        refused.refusal.as_ref().unwrap().reason,
        "biff8_header_identity_mismatch"
    );
    assert!(
        !String::from_utf8(rendered)
            .unwrap()
            .contains("private-wrong-native-header")
    );

    let (_, missing_selection) = invoke(
        &args(&file, "va_dmm_xls_biff8_v1", "va.dmm", Some(&worker)),
        temp.path(),
    );
    assert_refusal(&missing_selection, "FQUARRY-REF-261", 8);
}

#[test]
#[ignore = "requires separately built real ingest executable in FQUARRY_INGEST_TEST_BIN"]
fn supervised_json_cross_closure_round_trip() {
    let worker = configured_worker();
    let temp = tempdir().unwrap();
    let file = temp.path().join("response.json");
    let table = temp.path().join("selection.json");
    let raw = br#"{"records":[
        {"id":"A","value":9007199254740993,"note":"private-json-marker"},
        {"id":"B","value":2.5e1,"note":""},
        {"id":"C","value":null,"note":""}
    ]}"#;
    fs::write(&file, raw).unwrap();
    let selection = json_table_selection("record_array");
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let mut command = args(&file, "sec_edgar_json_v1", "sec.edgar", Some(&worker));
    command.extend(["--json-table".into(), table.to_str().unwrap().into()]);
    let (rendered, envelope) = invoke(&command, temp.path());
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["accepted_tons_sum"], "9007199254741018");
    assert_eq!(data["report"]["rows_in"], 3);
    assert_eq!(data["report"]["rows_accepted"], 3);
    assert_eq!(data["report"]["rows_dropped"], 0);
    let ingest = &data["ingest_worker"];
    assert_eq!(ingest["json_table_selection"], selection);
    assert_eq!(
        ingest["json_table"]["document_sha256"],
        sha256_wire_digest(raw).as_str()
    );
    assert_eq!(ingest["json_table"]["selected_rows"], 3);
    assert_eq!(ingest["json_table"]["selected_columns"], 3);
    assert_eq!(ingest["json_table"]["null_cells"], 1);
    assert_eq!(ingest["input_assurance"], "CallerSuppliedLocalBytes");
    assert_eq!(ingest["independently_admitted"], false);
    assert!(ingest["zip_member"].is_null());
    assert!(ingest["workbook"].is_null());
    assert!(ingest["biff8_workbook"].is_null());
    assert_reaped(
        &serde_json::from_value(ingest["process_witness"].clone()).unwrap(),
        0,
    );
    assert!(
        !String::from_utf8(rendered)
            .unwrap()
            .contains("private-json-marker")
    );

    // An ArcGIS response as it arrives. The empty pointer is the whole document.
    let raw = br#"{"features":[
        {"attributes":{"id":"A","value":9007199254740993,"note":"private-arcgis-marker"},"geometry":{"x":1.25,"y":2.5}},
        {"attributes":{"id":"B","value":7,"note":null}}
    ],"exceededTransferLimit":false}"#;
    fs::write(&file, raw).unwrap();
    let mut selection = json_table_selection("arcgis_feature_set");
    selection["pointer"] = "".into();
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let mut command = args(&file, "ntad_arcgis_json_v1", "dot.ntad", Some(&worker));
    command.extend(["--json-table".into(), table.to_str().unwrap().into()]);
    let (rendered, envelope) = invoke(&command, temp.path());
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["accepted_tons_sum"], "9007199254741000");
    assert_eq!(data["report"]["rows_in"], 2);
    assert_eq!(data["report"]["rows_accepted"], 2);
    assert_eq!(data["report"]["rows_dropped"], 0);
    let ingest = &data["ingest_worker"];
    assert_eq!(ingest["json_table_selection"], selection);
    assert_eq!(
        ingest["json_table"]["document_sha256"],
        sha256_wire_digest(raw).as_str()
    );
    assert_eq!(ingest["json_table"]["null_cells"], 1);
    assert_reaped(
        &serde_json::from_value(ingest["process_witness"].clone()).unwrap(),
        0,
    );
    assert!(
        !String::from_utf8(rendered)
            .unwrap()
            .contains("private-arcgis-marker")
    );

    // A selection of the rows alone would leave out the flag that says whether there are more, so it is refused.
    selection["pointer"] = "/features".into();
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    let (_, refused) = invoke(&command, temp.path());
    assert_refusal(&refused, "FQUARRY-REF-261", 8);

    selection["pointer"] = "/records".into();
    fs::write(&table, serde_json::to_vec(&selection).unwrap()).unwrap();
    fs::write(
        &file,
        br#"{"records":{"features":[],"exceededTransferLimit":true}}"#,
    )
    .unwrap();
    let (_, refused) = invoke(&command, temp.path());
    assert_refusal(&refused, "FQUARRY-REF-261", 8);
    assert_eq!(
        refused.refusal.as_ref().unwrap().reason,
        "arcgis_truncated_response"
    );
}
