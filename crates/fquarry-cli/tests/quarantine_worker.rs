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

const DIALECTS: &str = include_str!("../../../registries/dialects.toml");
const ROWS: &[u8] = b"MINE_ID|CURRENT_MINE_NAME|PRODUCTION_TONS|HOURS\r\n4100001|\"San Jos\xe9\r\nprivate-row-marker\"|25|50\r\n";

fn args(file: &Path, dialect: &str, source: &str, worker: Option<&Path>) -> Vec<String> {
    let mut result = vec![
        "data".into(), "quarantine".into(),
        "--file".into(), file.to_str().unwrap().into(),
        "--dialect".into(), dialect.into(),
        "--source".into(), source.into(),
        "--emit-report".into(), "--check-pii".into(), "--json".into(),
    ];
    if let Some(worker) = worker {
        result.extend(["--worker-bin".into(), worker.to_str().unwrap().into()]);
    }
    result
}

fn invoke(args: &[String], cwd: &Path) -> (Vec<u8>, Envelope<Value>) {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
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

// One standard single-member Stored ZIP, built without linking a parser or
// compressor into main. Local/central records share the exact CRC32 and sizes.
fn stored_zip(name: &str, bytes: &[u8]) -> Vec<u8> {
    fn u16le(output: &mut Vec<u8>, value: u16) {
        output.extend_from_slice(&value.to_le_bytes());
    }
    fn u32le(output: &mut Vec<u8>, value: u32) {
        output.extend_from_slice(&value.to_le_bytes());
    }
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 0 { crc >> 1 } else { (crc >> 1) ^ 0xedb8_8320 };
        }
    }
    crc = !crc;
    let size = u32::try_from(bytes.len()).unwrap();
    let name_len = u16::try_from(name.len()).unwrap();
    let mut zip = Vec::new();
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
    let directory_at = u32::try_from(zip.len()).unwrap();
    u32le(&mut zip, 0x0201_4b50);
    for field in [20, 20, 0, 0, 0, 33] {
        u16le(&mut zip, field);
    }
    u32le(&mut zip, crc);
    u32le(&mut zip, size);
    u32le(&mut zip, size);
    for field in [name_len, 0, 0, 0, 0] {
        u16le(&mut zip, field);
    }
    u32le(&mut zip, 0);
    u32le(&mut zip, 0);
    zip.extend_from_slice(name.as_bytes());
    let directory_size = u32::try_from(zip.len()).unwrap() - directory_at;
    u32le(&mut zip, 0x0605_4b50);
    for field in [0, 0, 1, 1] {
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
        &args(&file, "msha_pipe_zip_v1", "msha.mines", None), temp.path(),
    );
    assert_refusal(&missing_option, "FQUARRY-REF-531", 4);
    let absent = temp.path().join("not-built-ingest-worker");
    let (_, missing_binary) = invoke(
        &args(&file, "msha_pipe_zip_v1", "msha.mines", Some(&absent)), temp.path(),
    );
    assert_refusal(&missing_binary, "FQUARRY-REF-531", 4);
}

#[test]
fn worker_options_refuse_relative_binaries_stdin_and_invalid_deadlines() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("input.txt");
    fs::write(&file, ROWS).unwrap();
    let missing = temp.path().join("not-built-ingest-worker");
    let mut cases = vec![
        args(&file, "msha_pipe_zip_v1", "msha.mines", Some(Path::new("relative-worker"))),
        args(Path::new("-"), "msha_pipe_zip_v1", "msha.mines", Some(&missing)),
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

fn assert_selected_tons_contract(cwd: &Path, worker: Option<&Path>) {
    let file = cwd.join("selected-tons.csv");
    for value in [
        "170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105729",
        "1.5",
        "not-an-integer",
    ] {
        // A malformed selected column must not silently fall back to TONS=25.
        fs::write(&file, format!("PERMIT_ID,PRODUCTION_TONS,TONS\nP1,{value},25\n")).unwrap();
        let (_, envelope) = invoke(&args(&file, "pa_dep_im_xlsx_v1", "pa.dep_im", worker), cwd);
        assert_refusal(&envelope, "FQUARRY-REF-261", 8);
        assert_eq!(
            envelope.refusal.as_ref().unwrap().reason,
            "accepted_tons_value_not_exact_integer",
        );
    }
    // Missing and suppressed selected quantities stay typed; neither selects
    // the lower-priority numeric field or adds its value to the exact total.
    fs::write(&file, b"PERMIT_ID,PRODUCTION_TONS,TONS\nP1,,25\nP2,W,25\nP3,25,99\n").unwrap();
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
    assert!(path.is_absolute(), "FQUARRY_INGEST_TEST_BIN must be absolute");
    assert!(path.is_file(), "configured ingest worker does not exist: {}", path.display());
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
        &args(&file, "msha_pipe_zip_v1", "msha.mines", Some(&worker)), temp.path(),
    );
    assert_eq!(envelope.exit.as_u8(), 0, "{:?}", envelope.refusal);
    let data = envelope.data.as_ref().unwrap();
    assert_eq!(data["report"]["rows_in"], 1);
    assert_eq!(data["report"]["rows_accepted"], 1);
    assert_eq!(data["report"]["rows_dropped"], 0);
    assert_eq!(data["accepted_tons_sum"], "25");
    assert_eq!(data["content_digest"], sha256_wire_digest(&raw).as_str());
    assert_eq!(data["ingest_worker"]["zip_member"]["member_sha256"], sha256_wire_digest(ROWS).as_str());
    assert_eq!(data["ingest_worker"]["independently_admitted"], false);
    let witness: ProcessWitness = serde_json::from_value(
        data["ingest_worker"]["process_witness"].clone(),
    ).unwrap();
    assert_reaped(&witness, 0);
    let rendered = String::from_utf8(rendered).unwrap();
    assert!(!rendered.contains("private-row-marker"));
    assert!(!rendered.contains("private-member-marker"));

    let plain = temp.path().join("input.txt");
    fs::write(&plain, ROWS).unwrap();
    let (_, plain_envelope) = invoke(
        &args(&plain, "msha_pipe_zip_v1", "msha.mines", None), temp.path(),
    );
    assert_eq!(plain_envelope.exit.as_u8(), 0);
    assert_eq!(data["report"], plain_envelope.data.as_ref().unwrap()["report"]);

    let pii = b"USDOT_NUMBER,LEGAL_NAME,EMAIL_ADDRESS\n1,secret-person@example.test,secret-person@example.test\n";
    let malformed = b"PK\x03\x04private-corrupt-archive-marker";
    for (bytes, dialect, source, code, exit, reason) in [
        (
            pii.as_slice(), "fmcsa_census_csv_v1", "fmcsa.census",
            "FQUARRY-REF-265", 7, "pii_residual_token_survived_quarantine",
        ),
        (
            malformed.as_slice(), "msha_pipe_zip_v1", "msha.mines",
            "FQUARRY-REF-261", 8, "invalid_zip_archive",
        ),
    ] {
        fs::write(&file, bytes).unwrap();
        let (rendered, envelope) = invoke(&args(&file, dialect, source, Some(&worker)), temp.path());
        assert_refusal(&envelope, code, exit);
        assert_eq!(envelope.refusal.as_ref().unwrap().reason, reason);
        let rendered = String::from_utf8(rendered).unwrap();
        for private in ["secret-person", "example.test", "private-corrupt-archive-marker"] {
            assert!(!rendered.contains(private));
        }

        // The CLI intentionally omits worker internals on refusal. Check the
        // same real nonzero exchange at the runtime seam to observe its reap.
        let request = QuarantineWorkerRequest {
            schema: QUARANTINE_WORKER_SCHEMA.into(),
            source_id: source.into(), dialect_id: dialect.into(),
            content_sha256: sha256_wire_digest(bytes),
            dialect_registry_sha256: sha256_wire_digest(DIALECTS.as_bytes()),
            check_pii: true,
        };
        let (reply, witness) = run_quarantine_worker(
            &worker, &fs::canonicalize(&file).unwrap(), &request,
            &ExecutionControl::new(Duration::from_secs(30)),
        ).unwrap();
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
    let numeric_pii = b"USDOT_NUMBER,LEGAL_NAME,TELEPHONE,TONS\n1,Safe Carrier,2025550101,2025550101\n";
    fs::write(&file, numeric_pii).unwrap();
    for selected_worker in [None, Some(worker.as_path())] {
        let (rendered, envelope) = invoke(
            &args(&file, "fmcsa_census_csv_v1", "fmcsa.census", selected_worker),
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
