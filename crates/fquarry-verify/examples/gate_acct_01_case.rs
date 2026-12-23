#![forbid(unsafe_code)]
//! Read-only GATE-ACCT-01 step runner helper for `tests/e2e/bd-021.01.sh`.
//!
//! Keeps `fquarry-verify` binary strictly on its single `registries/scope.toml` verb (`bundle`)
//! while letting the logged E2E script execute each of the 16 `kat-agg-NN` cases and each of
//! the 11 negative controls individually. `--output <file>` saves the canonical output bytes,
//! so that the step logger can digest them itself.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::known_answers::acct::{
    GATE_ACCT_01_CUT, GATE_ACCT_01_ID, GATE_ACCT_01_NEGATIVE_CONTROLS, GATE_ACCT_01_ROSTER_ID,
    GATE_ACCT_01_STEP_IDS, gate_acct_01_mutated_controls_digest, load_roster_from_dir, run_case,
    run_negative_control,
};

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_acct_01_case --fixtures <dir> [--cut <cut>] [--output <file>] <case <step-id> | control <control-id> | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_ACCT_01_CUT.to_string();
    let mut output: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--fixtures" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                fixtures_dir = Some(PathBuf::from(v));
                i += 2;
            }
            "--cut" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                cut = v.clone();
                i += 2;
            }
            "--output" => {
                let Some(v) = args.get(i + 1) else {
                    return usage();
                };
                output = Some(PathBuf::from(v));
                i += 2;
            }
            _ => break,
        }
    }
    let Some(dir) = fixtures_dir else {
        return usage();
    };
    let Some(cmd) = args.get(i).map(String::as_str) else {
        return usage();
    };
    let roster = match load_roster_from_dir(&dir) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(err.exit_code);
        }
    };
    let mut by_step = BTreeMap::new();
    for f in &roster {
        by_step.insert(f.step_id.clone(), f.clone());
    }

    let save = |canonical: &str| match &output {
        Some(path) => std::fs::write(path, canonical)
            .inspect_err(|e| eprintln!("cannot write `{}`: {e}", path.display())),
        None => Ok(()),
    };

    match cmd {
        "case" => {
            let Some(step_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            let Some(fix) = by_step.get(step_id) else {
                eprintln!("unknown case step_id `{step_id}`");
                return ExitCode::from(2);
            };
            match run_case(fix, &cut) {
                Ok(res) => {
                    if save(&res.canonical_output_json).is_err() {
                        return ExitCode::from(5);
                    }
                    let out = serde_json::json!({
                        "case_id": res.case_id,
                        "step_id": res.step_id,
                        "cut": res.cut,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "output_digest": res.output_digest.as_str(),
                    });
                    println!("{out}");
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code)
                }
            }
        }
        "control" => {
            let Some(ctrl_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            match run_negative_control(ctrl_id, &by_step, &cut) {
                Ok(res) => {
                    if save(&res.canonical_output_json).is_err() {
                        return ExitCode::from(5);
                    }
                    let out = serde_json::json!({
                        "control_id": res.control_id,
                        "expected_refusal": res.expected_refusal,
                        "actual_refusal": res.actual_refusal,
                        "expected_exit": res.expected_exit,
                        "actual_exit": res.actual_exit,
                        "output_digest": res.output_digest.as_str(),
                    });
                    println!("{out}");
                    // Exit with the observed refusal's declared exit code so the caller verifies it directly!
                    ExitCode::from(res.actual_exit)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(8)
                }
            }
        }
        "meta" => {
            let mut cases_meta = Vec::with_capacity(roster.len());
            for f in &roster {
                match run_case(f, &cut) {
                    Ok(res) => cases_meta.push(serde_json::json!({
                        "case_id": res.case_id,
                        "step_id": res.step_id,
                        "synthetic": f.synthetic,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "output_digest": res.output_digest.as_str(),
                    })),
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let mut controls_meta = Vec::with_capacity(GATE_ACCT_01_NEGATIVE_CONTROLS.len());
            for &ctrl in &GATE_ACCT_01_NEGATIVE_CONTROLS {
                match run_negative_control(ctrl, &by_step, &cut) {
                    Ok(res) => controls_meta.push(serde_json::json!({
                        "control_id": res.control_id,
                        "expected_refusal": res.expected_refusal,
                        "expected_exit": res.expected_exit,
                        "output_digest": res.output_digest.as_str(),
                    })),
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let meta = serde_json::json!({
                "gate_id": GATE_ACCT_01_ID,
                "roster_id": GATE_ACCT_01_ROSTER_ID,
                "cut": cut,
                "step_ids": GATE_ACCT_01_STEP_IDS,
                "mutated_controls": GATE_ACCT_01_NEGATIVE_CONTROLS,
                "mutated_controls_digest": gate_acct_01_mutated_controls_digest().as_str(),
                "cases": cases_meta,
                "controls": controls_meta,
            });
            println!("{meta}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
