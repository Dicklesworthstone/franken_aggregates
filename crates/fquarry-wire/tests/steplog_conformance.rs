//! BD-017 conformance, unit, known-answer, negative-control, CLI exit-code, and
//! bootstrap field-name parity tests for `fquarry-wire::steplog` (§40.3, §47).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::steplog::{
    DeclaredStep, LogDefect, LogDefectKind, STEPLOG_BOOTSTRAP_FIELDS, STEPLOG_DEFECT_EXIT,
    STEPLOG_RECORD_FIELDS, StepLogWriter, StepRecord, StepRecordInput, StepRoster, blake3_digest,
    check_bootstrap_field_parity, check_jsonl_str, check_log, genesis_prev, genesis_prev_bytes,
};
use fquarry_wire::{FQUARRY_REF_491, WorldRef};
use serde_json::{Value, json};

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_root() -> PathBuf {
    crate_root()
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn load_fixture_root() -> Value {
    let path = crate_root().join("tests/fixtures/bd017_fixtures.json");
    let raw = fs::read_to_string(&path).expect("read bd017_fixtures.json");
    serde_json::from_str(&raw).expect("parse bd017_fixtures.json")
}

fn load_fixture_roster(root: &Value) -> StepRoster {
    let raw = serde_json::to_vec(&root["roster"]).expect("serialize fixture roster");
    StepRoster::from_strict_json(&raw, budget()).expect("valid fixture roster")
}

fn sample_input(step: &str, world: WorldRef, idx: usize) -> StepRecordInput {
    let command = format!("fquarry sample {step} --idx {idx}");
    let argv_digest = blake3_digest(command.as_bytes());
    let mut output_digests = BTreeMap::new();
    output_digests.insert(
        "stdout".to_string(),
        blake3_digest(format!("out-{step}-{idx}").as_bytes()),
    );
    let mut detail = BTreeMap::new();
    detail.insert(
        "inputs_digest".to_string(),
        Value::String(blake3_digest(format!("in-{step}-{idx}").as_bytes()).to_string()),
    );
    detail.insert(
        "recorded_at_ns".to_string(),
        Value::String(PosixNanos(1_796_083_200_000_000_000 + idx as i128).to_string()),
    );
    StepRecordInput {
        step: step.to_string(),
        world,
        command,
        argv_digest,
        exit_code: ExitCode::Ok,
        refusal_code: None,
        duration_ms: ExactU128(10 + idx as u128),
        output_digests,
        detail,
    }
}

fn expected_defect_kind(name: &str) -> LogDefectKind {
    match name {
        "Gap" => LogDefectKind::Gap,
        "Reorder" => LogDefectKind::Reorder,
        "Duplicate" => LogDefectKind::Duplicate,
        "BrokenLink" => LogDefectKind::BrokenLink,
        "Truncated" => LogDefectKind::Truncated,
        "ExtraStep" => LogDefectKind::ExtraStep,
        "NonCanonicalEncoding" => LogDefectKind::NonCanonicalEncoding,
        other => panic!("unexpected fixture defect kind `{other}`"),
    }
}

// ---------------------------------------------------------------------------
// 1. Unit tests for StepRoster, genesis_prev, StepLogWriter, resume & roundtrip
// ---------------------------------------------------------------------------

#[test]
fn writer_assigns_contiguous_seq_links_genesis_and_refuses_undeclared_or_out_of_order() {
    let roster = StepRoster::new(
        "unit-roster-3",
        vec![
            DeclaredStep {
                step: "s0".to_string(),
                world: Some(WorldRef::Reality),
                required_detail_fields: vec!["inputs_digest".to_string()],
            },
            DeclaredStep::named("s1"),
            DeclaredStep::named("s2"),
        ],
    )
    .expect("valid 3-step roster");

    // Duplicate step name in roster is refused
    assert!(StepRoster::from_step_names("dup", ["a", "a"]).is_err());
    // Empty roster is refused
    assert!(StepRoster::new("empty", vec![]).is_err());

    let roster_digest = roster.roster_digest(budget()).expect("roster digest");
    let expected_genesis = genesis_prev("run-unit-01", &roster_digest, budget()).expect("genesis");
    let genesis_bytes =
        genesis_prev_bytes("run-unit-01", &roster_digest, budget()).expect("genesis bytes");
    assert_eq!(blake3_digest(&genesis_bytes), expected_genesis);

    let mut writer = StepLogWriter::new(Vec::<u8>::new(), "run-unit-01", roster.clone(), budget())
        .expect("init writer");
    assert_eq!(writer.run_id(), "run-unit-01");
    assert_eq!(writer.roster_digest(), &roster_digest);
    assert_eq!(writer.genesis_digest(), &expected_genesis);
    assert_eq!(writer.next_seq(), 0);
    assert!(!writer.is_complete());

    // Undeclared step refused before writing any bytes
    let err_undeclared = writer
        .write_step(sample_input("undeclared", WorldRef::Reality, 0))
        .unwrap_err();
    assert_eq!(err_undeclared.code, FQUARRY_REF_491);
    assert_eq!(writer.next_seq(), 0);

    // Out-of-order declared step refused before writing any bytes
    let err_ooo = writer
        .write_step(sample_input("s1", WorldRef::Reality, 1))
        .unwrap_err();
    assert_eq!(err_ooo.code, FQUARRY_REF_491);
    assert_eq!(writer.next_seq(), 0);

    // Wrong world refused when roster pins world
    let err_world = writer
        .write_step(sample_input("s0", WorldRef::Sim, 0))
        .unwrap_err();
    assert_eq!(err_world.code, FQUARRY_REF_491);
    assert_eq!(writer.next_seq(), 0);

    // Write all three steps in order
    let r0 = writer
        .write_step(sample_input("s0", WorldRef::Reality, 0))
        .expect("write s0");
    assert_eq!(r0.seq, ExactU128(0));
    assert_eq!(r0.prev, expected_genesis);
    let r0_jcs = r0.to_canonical_jcs_bytes(budget()).unwrap();
    let r0_digest = blake3_digest(&r0_jcs);
    assert_eq!(r0.record_digest(budget()).unwrap(), r0_digest);

    let r1 = writer
        .write_step(sample_input("s1", WorldRef::Sim, 1))
        .expect("write s1");
    assert_eq!(r1.seq, ExactU128(1));
    assert_eq!(r1.prev, r0_digest);
    let r1_digest = r1.record_digest(budget()).unwrap();

    // Verify resume_from_existing works cleanly mid-stream
    let partial_bytes = writer.into_inner();
    let partial_str = String::from_utf8(partial_bytes.clone()).unwrap();
    let existing_lines: Vec<&str> = partial_str.trim_end_matches('\n').split('\n').collect();
    assert_eq!(existing_lines.len(), 2);

    let mut resumed = StepLogWriter::resume_from_existing(
        partial_bytes,
        "run-unit-01",
        roster.clone(),
        &existing_lines,
        budget(),
    )
    .expect("resume writer");
    assert_eq!(resumed.next_seq(), 2);
    assert_eq!(resumed.last_digest(), &r1_digest);

    let r2 = resumed
        .write_step(sample_input("s2", WorldRef::Replay, 2))
        .expect("write s2");
    assert_eq!(r2.seq, ExactU128(2));
    assert_eq!(r2.prev, r1_digest);
    assert!(resumed.is_complete());

    // Extra step after completion refused
    assert!(
        resumed
            .write_step(sample_input("s0", WorldRef::Reality, 3))
            .is_err()
    );

    let full_jsonl = String::from_utf8(resumed.into_inner()).unwrap();
    let summary = check_jsonl_str(&full_jsonl, &roster, budget()).expect("valid 3-step log");
    assert_eq!(summary.run_id, "run-unit-01");
    assert_eq!(summary.record_count, ExactU128(3));
    assert_eq!(summary.record_digests[0], r0_digest);
    assert_eq!(summary.record_digests[1], r1_digest);
    assert_eq!(summary.tail_digest, r2.record_digest(budget()).unwrap());

    // Every emitted record round-trips strictly through BD-003's decoder with decimal strings
    for (idx, line) in full_jsonl.lines().enumerate() {
        let (decoded, jcs) = StepRecord::from_strict_json(line.as_bytes(), budget())
            .expect("strict decode emitted record");
        assert_eq!(decoded.seq, ExactU128(idx as u128));
        assert_eq!(jcs, line.as_bytes());
        let ts_raw = serde_json::to_vec(&decoded.detail["recorded_at_ns"]).unwrap();
        let (ts, _): (PosixNanos, _) = from_strict_json(&ts_raw, budget()).unwrap();
        assert_eq!(ts.as_nanos(), 1_796_083_200_000_000_000 + idx as i128);
    }
}

// ---------------------------------------------------------------------------
// 2. Known-answer fixture verification against external `b3sum` derivations
// ---------------------------------------------------------------------------

#[test]
fn known_answer_four_step_fixture_matches_external_b3sum_digests() {
    let root = load_fixture_root();
    let roster = load_fixture_roster(&root);
    let run_id = root["run_id"].as_str().unwrap();

    // Check roster JCS & external b3sum digest
    let roster_jcs = roster.canonical_jcs_bytes(budget()).unwrap();
    assert_eq!(
        std::str::from_utf8(&roster_jcs).unwrap(),
        root["roster_jcs"].as_str().unwrap()
    );
    let roster_digest = roster.roster_digest(budget()).unwrap();
    assert_eq!(
        roster_digest.as_str(),
        root["roster_digest"].as_str().unwrap()
    );

    // Check genesis JCS & external b3sum digest
    let gen_bytes = genesis_prev_bytes(run_id, &roster_digest, budget()).unwrap();
    assert_eq!(
        std::str::from_utf8(&gen_bytes).unwrap(),
        root["genesis_jcs"].as_str().unwrap()
    );
    let gen_digest = genesis_prev(run_id, &roster_digest, budget()).unwrap();
    assert_eq!(
        gen_digest.as_str(),
        root["genesis_digest"].as_str().unwrap()
    );

    // Replay all 4 fixture records through StepLogWriter and assert byte-for-byte identity
    // with the externally derived JCS lines and b3sum digests.
    let mut writer =
        StepLogWriter::new(Vec::<u8>::new(), run_id, roster.clone(), budget()).unwrap();
    let fixture_records = root["valid_records"].as_array().unwrap();
    let fixture_lines = root["valid_record_jcs_lines"].as_array().unwrap();
    let fixture_digests = root["valid_record_digests"].as_array().unwrap();
    assert_eq!(fixture_records.len(), 4);

    for idx in 0..4 {
        let rec_val = &fixture_records[idx];
        let mut obj = rec_val.as_object().unwrap().clone();
        obj.remove("run_id");
        obj.remove("seq");
        obj.remove("prev");
        let input_bytes = serde_json::to_vec(&Value::Object(obj)).unwrap();
        let (input, _): (StepRecordInput, _) = from_strict_json(&input_bytes, budget()).unwrap();

        let written = writer.write_step(input).expect("write fixture step");
        assert_eq!(
            std::str::from_utf8(&written.to_canonical_jcs_bytes(budget()).unwrap()).unwrap(),
            fixture_lines[idx].as_str().unwrap()
        );
        assert_eq!(
            writer.last_digest().as_str(),
            fixture_digests[idx].as_str().unwrap()
        );
    }

    let emitted_jsonl = String::from_utf8(writer.into_inner()).unwrap();
    let summary = check_jsonl_str(&emitted_jsonl, &roster, budget()).expect("valid fixture log");
    assert_eq!(summary.record_count, ExactU128(4));
    for (idx, expected_hex) in fixture_digests.iter().enumerate() {
        assert_eq!(
            summary.record_digests[idx].as_str(),
            expected_hex.as_str().unwrap()
        );
    }
}

// ---------------------------------------------------------------------------
// 3. All seven negative controls on the fixed four-step fixture roster
// ---------------------------------------------------------------------------

#[test]
fn seven_negative_controls_return_exact_defect_variant_first_seq_and_exit_8() {
    let root = load_fixture_root();
    let roster = load_fixture_roster(&root);
    let negatives = root["negative_controls"].as_array().unwrap();
    assert_eq!(negatives.len(), 7);

    let mut covered_kinds = BTreeSet::new();
    for case in negatives {
        let id = case["id"].as_str().unwrap();
        let expected_kind = expected_defect_kind(case["expected_defect"].as_str().unwrap());
        let expected_seq: u128 = case["expected_seq"].as_str().unwrap().parse().unwrap();
        let expected_refusal = case["expected_refusal"].as_str();
        let lines: Vec<&str> = case["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();

        let defect = check_log(&lines, &roster, budget())
            .expect_err(&format!("negative control `{id}` must fail check_log"));
        assert_eq!(defect.kind, expected_kind, "case `{id}` defect kind");
        assert_eq!(
            defect.first_failing_seq,
            ExactU128(expected_seq),
            "case `{id}` first failing seq"
        );
        assert_eq!(defect.exit_code, STEPLOG_DEFECT_EXIT, "case `{id}` exit 8");
        assert_eq!(
            defect.refusal_code.as_deref(),
            expected_refusal,
            "case `{id}` refusal_code"
        );
        assert!(defect.to_string().contains(&format!("{expected_kind:?}")));
        covered_kinds.insert(format!("{expected_kind:?}"));
    }

    assert_eq!(
        covered_kinds.len(),
        7,
        "all 7 LogDefectKind variants covered"
    );
}

// ---------------------------------------------------------------------------
// 4. Field-name parity with BD-001.01 bootstrap smoke logs + negative control
// ---------------------------------------------------------------------------

#[test]
fn field_name_parity_matches_bootstrap_smoke_logs_and_rejects_renamed_field() {
    let root = load_fixture_root();

    // 1. Check fixture bootstrap record has exact 10 BD-001.01 field names
    let bootstrap_raw = serde_json::to_vec(&root["bootstrap_smoke_record"]).unwrap();
    check_bootstrap_field_parity(&bootstrap_raw, budget())
        .expect("fixture bootstrap smoke record matches BD-001.01 fields");

    // 2. Check real committed BD-001.01 smoke log line 1 matches exact 10 fields
    let bd001_log = repo_root().join("tests/e2e/logs/bd-001.01.smoke.jsonl");
    if bd001_log.exists() {
        let content = fs::read_to_string(&bd001_log).expect("read bd-001.01.smoke.jsonl");
        let first_line = content.lines().next().expect("at least 1 smoke-log line");
        check_bootstrap_field_parity(first_line.as_bytes(), budget())
            .expect("committed BD-001.01 smoke log line 1 matches bootstrap parity");
    }

    // 3. Check StepRecord serialized keys equal exact 10 bootstrap fields + seq + prev
    let rec_line = root["valid_record_jcs_lines"][0].as_str().unwrap();
    let rec_val: Value = serde_json::from_str(rec_line).unwrap();
    let rec_keys: BTreeSet<String> = rec_val.as_object().unwrap().keys().cloned().collect();
    let expected_record_keys: BTreeSet<String> = STEPLOG_RECORD_FIELDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    assert_eq!(rec_keys, expected_record_keys);

    let mut expected_from_bootstrap: BTreeSet<String> = STEPLOG_BOOTSTRAP_FIELDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    expected_from_bootstrap.insert("seq".to_string());
    expected_from_bootstrap.insert("prev".to_string());
    assert_eq!(rec_keys, expected_from_bootstrap);

    // 4. Negative control: renaming `exit_code` -> `exit` MUST fail parity check with 491
    let mut renamed = root["bootstrap_smoke_record"].as_object().unwrap().clone();
    let val = renamed.remove("exit_code").expect("exit_code present");
    renamed.insert("exit".to_string(), val);
    let bad_raw = serde_json::to_vec(&Value::Object(renamed)).unwrap();
    let err = check_bootstrap_field_parity(&bad_raw, budget())
        .expect_err("renamed field `exit` for `exit_code` must fail parity test");
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.exit_code, 8);
}

// ---------------------------------------------------------------------------
// 5. Checker CLI subprocess verification: exit 0 on valid, exit 8 on each defect
// ---------------------------------------------------------------------------

#[test]
fn checker_cli_exits_0_on_valid_log_and_8_on_each_defect() {
    let repo = repo_root();
    let target_tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let temp_base = if target_tmp.starts_with(&repo) {
        std::env::temp_dir()
    } else {
        fs::create_dir_all(target_tmp).expect("create CARGO_TARGET_TMPDIR");
        target_tmp.to_path_buf()
    };
    let dir = tempfile::tempdir_in(&temp_base).expect("tempdir outside repo_root()");
    assert!(
        !dir.path().starts_with(&repo),
        "tempdir must stay outside repo_root()"
    );

    let root = load_fixture_root();
    let roster_path = dir.path().join("roster.json");
    fs::write(&roster_path, root["roster_jcs"].as_str().unwrap()).unwrap();

    // Always test canonical LogDefect serialization & exit code 8 in-process too.
    let sample_defect = LogDefect::new(LogDefectKind::Gap, 2, "missing seq 2");
    let defect_jcs = to_jcs_bytes(&sample_defect, budget()).unwrap();
    let (defect_rt, _): (LogDefect, _) = from_strict_json(&defect_jcs, budget()).unwrap();
    assert_eq!(defect_rt, sample_defect);
    assert_eq!(defect_rt.exit_code, 8);

    // Locate compiled `bd017_steplog_cli` example binary alongside the test binary;
    // if plain `cargo test` did not build examples, compile it into an isolated
    // target dir (avoiding any lock contention on the outer CARGO_TARGET_DIR).
    // Never silently skip the 8 CLI subprocess checks (BD-017 review closure).
    let bin_name = if cfg!(windows) {
        "bd017_steplog_cli.exe"
    } else {
        "bd017_steplog_cli"
    };
    let current_exe = std::env::current_exe().expect("current test exe");
    let deps_dir = current_exe.parent().expect("deps dir");
    let profile_dir = deps_dir.parent().expect("profile dir");
    let prebuilt_bin = profile_dir.join("examples").join(bin_name);
    let prebuilt_is_fresh = prebuilt_bin.is_file()
        && fs::metadata(&prebuilt_bin)
            .and_then(|m| m.modified())
            .ok()
            .zip(fs::metadata(&current_exe).and_then(|m| m.modified()).ok())
            .is_some_and(|(bin_t, test_t)| bin_t >= test_t);
    let cli_bin = if prebuilt_is_fresh {
        prebuilt_bin
    } else {
        let isolated_target = dir.path().join("example-target");
        let build_out = Command::new(env!("CARGO"))
            .current_dir(&repo)
            .env("CARGO_TARGET_DIR", &isolated_target)
            .env_remove("CARGO_BUILD_TARGET")
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "fquarry-wire",
                "--example",
                "bd017_steplog_cli",
            ])
            .output()
            .expect("invoke cargo to build bd017_steplog_cli example");
        assert!(
            build_out.status.success(),
            "building bd017_steplog_cli failed (exit {:?}):\nstdout: {}\nstderr: {}",
            build_out.status.code(),
            String::from_utf8_lossy(&build_out.stdout),
            String::from_utf8_lossy(&build_out.stderr),
        );
        isolated_target
            .join("debug")
            .join("examples")
            .join(bin_name)
    };
    assert!(
        cli_bin.is_file(),
        "bd017_steplog_cli binary missing at {}",
        cli_bin.display()
    );

    let valid_log_path = dir.path().join("valid.jsonl");
    let valid_lines: Vec<&str> = root["valid_record_jcs_lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    fs::write(&valid_log_path, format!("{}\n", valid_lines.join("\n"))).unwrap();

    let ok_out = Command::new(&cli_bin)
        .args([
            "check",
            valid_log_path.to_str().unwrap(),
            "--roster",
            roster_path.to_str().unwrap(),
        ])
        .output()
        .expect("run checker CLI on valid log");
    assert_eq!(ok_out.status.code(), Some(0));

    for case in root["negative_controls"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let expected_defect = case["expected_defect"].as_str().unwrap();
        let lines: Vec<&str> = case["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let bad_path = dir.path().join(format!("neg_{id}.jsonl"));
        fs::write(&bad_path, format!("{}\n", lines.join("\n"))).unwrap();

        let out = Command::new(&cli_bin)
            .args([
                "check",
                bad_path.to_str().unwrap(),
                "--roster",
                roster_path.to_str().unwrap(),
            ])
            .output()
            .expect("run checker CLI on negative control");
        assert_eq!(
            out.status.code(),
            Some(8),
            "CLI must exit 8 on negative control `{id}`"
        );
        let parsed: Value = serde_json::from_slice(&out.stdout).expect("CLI JSON output");
        assert_eq!(parsed["kind"], json!(expected_defect));
    }
}
