//! `xtask e2e-log run` and the `check` run-binding options (BD-017 review findings 1 and 2).
//!
//! Every test drives the real `xtask` binary against real `/bin/sh` commands: `run` must record
//! what it observed (exit code, stream and output-file digests, program digest), refuse what it
//! cannot represent, refuse out-of-order steps before executing anything, and `check` must
//! refuse caller-asserted records, unmet expectations, foreign run ids and a stale tail.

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
    let dir = tempfile::tempdir().expect("tempdir");
    let roster = StepRoster::from_step_names("e2e-log-run-test", steps.iter().copied())
        .expect("valid roster");
    let roster_path = dir.path().join("roster.json");
    fs::write(
        &roster_path,
        roster
            .canonical_jcs_bytes(DecodeBudget::standard())
            .expect("canonical roster"),
    )
    .expect("write roster");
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
    let f = fixture(&["only"]);
    let out = run(&f, "only", "0", &[], &[SH, "-c", "exit 3"]);
    assert_eq!(out.status.code(), Some(8));
    let status = last_json(&out);
    assert_eq!(status["expectation"], "mismatch");
    assert_eq!(status["exit_code"], 3);

    let recs = records(&f);
    assert_eq!(recs.len(), 1, "the observed outcome is still recorded");
    assert_eq!(recs[0].exit_code.as_u8(), 3);
    assert_eq!(recs[0].detail["observation"]["expectation_met"], false);

    // The chain is intact, so a plain check passes; --require-observed refuses the unmet step.
    assert_eq!(check(&f, &[]).status.code(), Some(0));
    let strict = check(&f, &["--require-observed"]);
    assert_eq!(strict.status.code(), Some(8));
    assert_eq!(last_json(&strict)["kind"], "ExpectationNotMet");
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
