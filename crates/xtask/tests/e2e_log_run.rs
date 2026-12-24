//! `xtask e2e-log run` and the `check` run-binding options (BD-017 review findings 1 and 2).
//!
//! Every test drives the real `xtask` binary against real `/bin/sh` commands: `run` must record
//! what it observed (exit code, stream and output-file digests, program digest), refuse what it
//! cannot represent, refuse out-of-order steps before executing anything, and `check` must
//! refuse caller-asserted records, unmet expectations, foreign run ids and a stale tail.
//! `--detail-from-stdout` must copy detail values out of the observed stdout, satisfy the
//! roster's required detail fields, and record nothing when stdout cannot supply them.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::steplog::{StepRecord, StepRoster, blake3_digest};
use serde_json::Value;

const SH: &str = "/bin/sh";
const RUN_ID: &str = "e2e-log-run-test-0001";

struct Fixture {
    dir: tempfile::TempDir,
    log: PathBuf,
    roster: PathBuf,
}

fn p(path: &Path) -> &str {
    path.to_str().expect("utf-8 temp path")
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("spawn xtask")
}

fn last_json(out: &Output) -> Value {
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().last().unwrap_or_else(|| {
        panic!(
            "no stdout; stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    serde_json::from_str(line).unwrap_or_else(|e| panic!("bad JSON `{line}`: {e}"))
}

fn fixture(steps: &[&str]) -> Fixture {
    let roster = StepRoster::from_step_names("e2e-log-run-test", steps.iter().copied())
        .expect("valid roster");
    fixture_from_roster_bytes(
        &roster
            .canonical_jcs_bytes(DecodeBudget::standard())
            .expect("canonical roster"),
    )
}

/// One `Sim` step named `only` whose roster requires `required` detail fields.
fn fixture_requiring(required: &[&str]) -> Fixture {
    let roster = serde_json::json!({
        "roster_id": "e2e-log-run-test-required",
        "schema": "fquarry.step_roster.v1",
        "steps": [{"required_detail_fields": required, "step": "only", "world": "Sim"}],
    });
    fixture_from_roster_bytes(
        &to_jcs_bytes(&roster, DecodeBudget::standard()).expect("canonical roster"),
    )
}

fn fixture_from_roster_bytes(roster_bytes: &[u8]) -> Fixture {
    let dir = tempfile::tempdir().expect("tempdir");
    let roster_path = dir.path().join("roster.json");
    fs::write(&roster_path, roster_bytes).expect("write roster");
    let log = dir.path().join("steps.jsonl");
    let out = xtask(&[
        "e2e-log",
        "begin",
        "--log",
        p(&log),
        "--roster",
        p(&roster_path),
        "--run-id",
        RUN_ID,
    ]);
    assert_eq!(out.status.code(), Some(0), "begin: {:?}", last_json(&out));
    Fixture {
        dir,
        log,
        roster: roster_path,
    }
}

fn run(f: &Fixture, step: &str, expect_exit: &str, extra: &[&str], argv: &[&str]) -> Output {
    let mut args = vec![
        "e2e-log",
        "run",
        "--log",
        p(&f.log),
        "--roster",
        p(&f.roster),
        "--run-id",
        RUN_ID,
        "--step",
        step,
        "--world",
        "Sim",
        "--expect-exit",
        expect_exit,
    ];
    args.extend_from_slice(extra);
    args.push("--");
    args.extend_from_slice(argv);
    xtask(&args)
}

fn check(f: &Fixture, extra: &[&str]) -> Output {
    let mut args = vec!["e2e-log", "check", p(&f.log), "--roster", p(&f.roster)];
    args.extend_from_slice(extra);
    xtask(&args)
}

fn records(f: &Fixture) -> Vec<StepRecord> {
    let content = fs::read_to_string(&f.log).expect("read log");
    content
        .lines()
        .map(|line| {
            StepRecord::from_strict_json(line.as_bytes(), DecodeBudget::standard())
                .expect("valid record")
                .0
        })
        .collect()
}

fn digest_hex(bytes: &[u8]) -> String {
    blake3_digest(bytes).as_str().to_owned()
}

#[test]
fn run_records_observed_exit_streams_outputs_inputs_and_program_digest() {
    let f = fixture(&["produce", "refuse"]);
    let artifact = f.dir.path().join("artifact.txt");
    let stdout_file = f.dir.path().join("produce.stdout");
    let script = "printf hello > \"$1\"; printf out; printf err >&2";
    let argv = [SH, "-c", script, "sh", p(&artifact)];
    let artifact_spec = format!("artifact={}", p(&artifact));
    let roster_spec = format!("roster={}", p(&f.roster));
    let out = run(
        &f,
        "produce",
        "0",
        &[
            "--output",
            &artifact_spec,
            "--input",
            &roster_spec,
            "--stdout-file",
            p(&stdout_file),
        ],
        &argv,
    );
    let status = last_json(&out);
    assert_eq!(out.status.code(), Some(0), "{status}");
    assert_eq!(status["expectation"], "met");
    assert_eq!(status["exit_code"], 0);

    let refuse = run(
        &f,
        "refuse",
        "2",
        &["--expect-refusal", "FQUARRY-REF-492"],
        &[SH, "-c", "echo 'refused: FQUARRY-REF-492' >&2; exit 2"],
    );
    assert_eq!(refuse.status.code(), Some(0), "{}", last_json(&refuse));

    let recs = records(&f);
    assert_eq!(recs.len(), 2);
    let produce = &recs[0];
    assert_eq!(produce.exit_code.as_u8(), 0);
    assert_eq!(produce.refusal_code, None);
    assert_eq!(
        produce.output_digests["artifact"].as_str(),
        digest_hex(b"hello")
    );
    assert_eq!(
        produce.output_digests["stdout"].as_str(),
        digest_hex(b"out")
    );
    assert_eq!(
        produce.output_digests["stderr"].as_str(),
        digest_hex(b"err")
    );
    assert_eq!(fs::read(&stdout_file).expect("saved stdout"), b"out");
    let argv_owned: Vec<String> = argv.iter().map(|s| (*s).to_owned()).collect();
    let argv_jcs = to_jcs_bytes(&argv_owned, DecodeBudget::standard()).expect("jcs argv");
    assert_eq!(produce.argv_digest.as_str(), digest_hex(&argv_jcs));
    assert!(produce.command.starts_with("/bin/sh -c 'printf hello"));
    let obs = &produce.detail["observation"];
    assert_eq!(obs["by"], "xtask e2e-log run");
    assert_eq!(obs["program_path"], SH);
    assert_eq!(
        obs["program_digest"],
        digest_hex(&fs::read(SH).expect("read /bin/sh"))
    );
    assert_eq!(
        obs["input_digests"]["roster"],
        digest_hex(&fs::read(&f.roster).expect("read roster"))
    );
    assert_eq!(obs["expected_exit"], 0);
    assert_eq!(obs["expectation_met"], true);

    let refused = &recs[1];
    assert_eq!(refused.exit_code.as_u8(), 2);
    assert_eq!(refused.refusal_code.as_deref(), Some("FQUARRY-REF-492"));
    assert_eq!(
        refused.detail["observation"]["expected_refusal"],
        "FQUARRY-REF-492"
    );

    let ok = check(&f, &["--run-id", RUN_ID, "--require-observed"]);
    let summary = last_json(&ok);
    assert_eq!(ok.status.code(), Some(0), "{summary}");
    let tail = summary["tail_digest"]
        .as_str()
        .expect("tail digest")
        .to_owned();
    let tail_ok = check(&f, &["--expect-tail", &tail]);
    assert_eq!(tail_ok.status.code(), Some(0), "{}", last_json(&tail_ok));

    // Planted negatives: another run's id and a stale tail.
    let foreign = check(&f, &["--run-id", "some-other-run"]);
    assert_eq!(foreign.status.code(), Some(8));
    assert_eq!(last_json(&foreign)["kind"], "RunIdMismatch");
    let stale_tail = digest_hex(b"not this log");
    let stale = check(&f, &["--expect-tail", &stale_tail]);
    assert_eq!(stale.status.code(), Some(8));
    assert_eq!(last_json(&stale)["kind"], "TailMismatch");
}

#[test]
fn run_records_the_observed_truth_and_fails_when_the_expectation_is_not_met() {
    // The logger itself ends with 8 on a mismatch, so a command's own 8 has to be recorded as that.
    for exit in [3, 8] {
        let f = fixture(&["only"]);
        let out = run(&f, "only", "0", &[], &[SH, "-c", &format!("exit {exit}")]);
        assert_eq!(out.status.code(), Some(8));
        let status = last_json(&out);
        assert_eq!(status["expectation"], "mismatch");
        assert_eq!(status["exit_code"], exit);

        let recs = records(&f);
        assert_eq!(recs.len(), 1, "the observed outcome is still recorded");
        assert_eq!(recs[0].exit_code.as_u8(), exit);
        assert_eq!(recs[0].detail["observation"]["expectation_met"], false);

        // The chain is intact, so a plain check passes; --require-observed refuses the unmet step.
        assert_eq!(check(&f, &[]).status.code(), Some(0));
        let strict = check(&f, &["--require-observed"]);
        assert_eq!(strict.status.code(), Some(8));
        assert_eq!(last_json(&strict)["kind"], "ExpectationNotMet");
    }
}

#[test]
fn run_refuses_unobserved_refusal_codes() {
    let f = fixture(&["only"]);
    let out = run(
        &f,
        "only",
        "2",
        &["--expect-refusal", "FQUARRY-REF-492"],
        &[SH, "-c", "echo usage problem >&2; exit 2"],
    );
    assert_eq!(out.status.code(), Some(8), "{}", last_json(&out));
    assert_eq!(last_json(&out)["refusal_observed"], false);
    let recs = records(&f);
    assert_eq!(
        recs[0].refusal_code, None,
        "an unobserved code is never recorded"
    );
    assert_eq!(recs[0].detail["observation"]["expectation_met"], false);
}

#[test]
fn run_records_nothing_for_unrepresentable_exits_or_missing_outputs() {
    for script in ["exit 1", "exit 42", "kill -9 $$"] {
        let f = fixture(&["only"]);
        let out = run(&f, "only", "0", &[], &[SH, "-c", script]);
        assert_eq!(out.status.code(), Some(8), "{script}: {}", last_json(&out));
        assert_eq!(fs::read_to_string(&f.log).expect("log"), "", "{script}");
    }

    let f = fixture(&["only"]);
    let missing = f.dir.path().join("never-written.bin");
    let spec = format!("artifact={}", p(&missing));
    let out = run(&f, "only", "0", &["--output", &spec], &[SH, "-c", "exit 0"]);
    assert_eq!(out.status.code(), Some(8), "{}", last_json(&out));
    assert_eq!(fs::read_to_string(&f.log).expect("log"), "");
}

#[test]
fn run_refuses_undeclared_or_out_of_order_steps_before_executing() {
    let f = fixture(&["first", "second"]);
    let marker = f.dir.path().join("executed");
    let argv = [SH, "-c", "touch \"$1\"", "sh", p(&marker)];
    for step in ["second", "undeclared"] {
        let out = run(&f, step, "0", &[], &argv);
        assert_ne!(out.status.code(), Some(0), "{step}");
        assert!(!marker.exists(), "{step}: command ran despite refusal");
    }
    assert_eq!(fs::read_to_string(&f.log).expect("log"), "");
}

#[test]
fn require_observed_refuses_caller_asserted_step_records() {
    let f = fixture(&["only"]);
    let out = xtask(&[
        "e2e-log",
        "step",
        "--log",
        p(&f.log),
        "--roster",
        p(&f.roster),
        "--run-id",
        RUN_ID,
        "--step",
        "only",
        "--world",
        "Sim",
        "--command",
        "claimed but never run",
        "--exit-code",
        "0",
        "--duration-ms",
        "1",
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", last_json(&out));
    assert_eq!(check(&f, &["--run-id", RUN_ID]).status.code(), Some(0));
    let strict = check(&f, &["--require-observed"]);
    assert_eq!(strict.status.code(), Some(8));
    assert_eq!(last_json(&strict)["kind"], "AssertedNotObserved");
}

#[test]
fn step_and_run_refuse_a_caller_supplied_observation() {
    let f = fixture(&["only"]);
    let forged = r#"{"observation":{"by":"xtask e2e-log run","expectation_met":true}}"#;
    let step = xtask(&[
        "e2e-log",
        "step",
        "--log",
        p(&f.log),
        "--roster",
        p(&f.roster),
        "--run-id",
        RUN_ID,
        "--step",
        "only",
        "--world",
        "Sim",
        "--command",
        "x",
        "--exit-code",
        "0",
        "--duration-ms",
        "1",
        "--detail-json",
        forged,
    ]);
    assert_eq!(step.status.code(), Some(2), "{}", last_json(&step));
    let run_out = run(
        &f,
        "only",
        "0",
        &["--detail-json", forged],
        &[SH, "-c", "exit 0"],
    );
    assert_eq!(run_out.status.code(), Some(2), "{}", last_json(&run_out));
    assert_eq!(fs::read_to_string(&f.log).expect("log"), "");
}

#[test]
fn run_usage_errors_execute_nothing() {
    let f = fixture(&["only"]);
    let marker = f.dir.path().join("executed");
    let touch = ["touch", p(&marker)];
    // No `--` separator: the trailing words are unknown flags.
    let mut no_sep = vec![
        "e2e-log",
        "run",
        "--log",
        p(&f.log),
        "--roster",
        p(&f.roster),
        "--run-id",
        RUN_ID,
        "--step",
        "only",
        "--world",
        "Sim",
        "--expect-exit",
        "0",
    ];
    no_sep.extend_from_slice(&touch);
    assert_eq!(xtask(&no_sep).status.code(), Some(2));
    // Missing --expect-exit.
    let mut no_expect = vec![
        "e2e-log",
        "run",
        "--log",
        p(&f.log),
        "--roster",
        p(&f.roster),
        "--run-id",
        RUN_ID,
        "--step",
        "only",
        "--world",
        "Sim",
        "--",
    ];
    no_expect.extend_from_slice(&touch);
    assert_eq!(xtask(&no_expect).status.code(), Some(2));
    // Exit code 1 is unrepresentable, so it cannot be an expectation.
    assert_ne!(run(&f, "only", "1", &[], &touch).status.code(), Some(0));
    assert!(!marker.exists());
    assert_eq!(fs::read_to_string(&f.log).expect("log"), "");
}

#[test]
fn detail_from_stdout_copies_observed_values_and_satisfies_required_fields() {
    let f = fixture_requiring(&["count", "digest", "label"]);
    let stdout_json = r#"{"digest":"d1","nested":{"n":3,"absent":null}}"#;
    let out = run(
        &f,
        "only",
        "0",
        &[
            "--detail-json",
            r#"{"label":"caller-known"}"#,
            "--detail-from-stdout",
            "count=/nested/n",
            "--detail-from-stdout",
            "digest",
            "--detail-from-stdout",
            "was_null=/nested/absent",
        ],
        &[SH, "-c", "printf '%s\\n' \"$1\"", "sh", stdout_json],
    );
    assert_eq!(out.status.code(), Some(0), "{}", last_json(&out));
    let recs = records(&f);
    assert_eq!(recs.len(), 1);
    let detail = &recs[0].detail;
    assert_eq!(detail["count"], serde_json::json!(3));
    assert_eq!(detail["digest"], serde_json::json!("d1"));
    assert_eq!(detail["was_null"], Value::Null);
    assert_eq!(detail["label"], serde_json::json!("caller-known"));
    assert_eq!(
        detail["observation"]["detail_from_stdout"],
        serde_json::json!({"count": "/nested/n", "digest": "/digest", "was_null": "/nested/absent"})
    );
    assert_eq!(
        recs[0].output_digests["stdout"].as_str(),
        digest_hex(format!("{stdout_json}\n").as_bytes())
    );
    assert_eq!(
        check(&f, &["--run-id", RUN_ID, "--require-observed"])
            .status
            .code(),
        Some(0)
    );

    // Without the stdout keys the roster's required fields are missing: refused before running.
    let g = fixture_requiring(&["count"]);
    let marker = g.dir.path().join("executed");
    let refused = run(&g, "only", "0", &[], &["touch", p(&marker)]);
    assert_ne!(refused.status.code(), Some(0), "{}", last_json(&refused));
    assert!(
        !marker.exists(),
        "command ran despite a missing required field"
    );
}

#[test]
fn detail_from_stdout_records_nothing_when_stdout_cannot_supply_the_value() {
    for script in [
        r#"printf '{"other":1}\n'"#,
        "printf 'not json\\n'",
        r#"printf '{"count":1,"count":2}\n'"#,
    ] {
        let f = fixture_requiring(&["count"]);
        let out = run(
            &f,
            "only",
            "0",
            &["--detail-from-stdout", "count"],
            &[SH, "-c", script],
        );
        assert_eq!(out.status.code(), Some(8), "{script}: {}", last_json(&out));
        assert_eq!(fs::read_to_string(&f.log).expect("log"), "", "{script}");
    }
}

#[test]
fn detail_from_stdout_usage_errors_execute_nothing() {
    let cases: [&[&str]; 6] = [
        &["--detail-from-stdout", "count=no-leading-slash"],
        &["--detail-from-stdout", ""],
        &["--detail-from-stdout", "observation"],
        &["--detail-from-stdout", "bad/key=/x"],
        &[
            "--detail-from-stdout",
            "count",
            "--detail-from-stdout",
            "count=/n",
        ],
        &[
            "--detail-json",
            r#"{"count":1}"#,
            "--detail-from-stdout",
            "count",
        ],
    ];
    for extra in cases {
        let f = fixture(&["only"]);
        let marker = f.dir.path().join("executed");
        let out = run(&f, "only", "0", extra, &["touch", p(&marker)]);
        assert_eq!(out.status.code(), Some(2), "{extra:?}: {}", last_json(&out));
        assert!(
            !marker.exists(),
            "{extra:?}: command ran despite a usage error"
        );
        assert_eq!(fs::read_to_string(&f.log).expect("log"), "", "{extra:?}");
    }
}

#[test]
fn script_runs_with_a_fresh_tmpdir_prints_its_step_logs_and_keeps_its_exit_code() {
    let dir = tempfile::tempdir().expect("tempdir");
    let script = dir.path().join("fake_e2e.sh");
    fs::write(
        &script,
        "set -eu\nmkdir -p \"$TMPDIR/run-1\"\nprintf '{\"seq\":0}\\n' >\"$TMPDIR/run-1/steps.jsonl\"\n\
         printf '{\"ok\":true}' >\"$TMPDIR/run-1/summary.json\"\nprintf 'ignored' >\"$TMPDIR/run-1/other.txt\"\n\
         read -r line || echo \"stdin closed\"\necho \"arg=$1\"\nexit 3\n",
    )
    .expect("write script");
    let out = xtask(&["e2e-log", "script", "--", p(&script), "first-arg"]);
    assert_eq!(out.status.code(), Some(3));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("stdin closed"), "{text}");
    assert!(text.contains("arg=first-arg"), "{text}");
    let steps_header = format!(
        "steps.jsonl (10 bytes, blake3 {})",
        digest_hex(b"{\"seq\":0}\n")
    );
    assert!(text.contains(&steps_header), "{text}");
    assert!(text.contains("{\"seq\":0}"), "{text}");
    assert!(text.contains("summary.json (11 bytes"), "{text}");
    assert!(!text.contains("other.txt"), "{text}");
    assert!(text.contains("exited 3 (2 log file(s) under"), "{text}");
}

#[test]
fn script_usage_errors_run_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let marker = dir.path().join("executed");
    let script = dir.path().join("touch.sh");
    fs::write(&script, format!("touch '{}'\n", p(&marker))).expect("write script");
    for args in [
        vec!["e2e-log", "script", p(&script)],
        vec!["e2e-log", "script", "--"],
        vec!["e2e-log", "script", "--features", "x", "--", p(&script)],
        vec!["e2e-log", "script", "--bin", "--", p(&script)],
        vec![
            "e2e-log",
            "script",
            "--package",
            "--bin",
            "x",
            "--",
            p(&script),
        ],
    ] {
        let out = xtask(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
    assert!(!marker.exists(), "script ran despite a usage error");
}
