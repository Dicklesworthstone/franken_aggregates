#![forbid(unsafe_code)]
//! Read-only GATE-LOGI-01 step runner helper for `tests/e2e/bd-021.12.sh`.
//!
//! Keeps `fquarry-verify` strictly on its single `registries/scope.toml` verb (`bundle`) while
//! letting the logged E2E script invoke individual cases, controls, and the registered offline
//! `rerun_gate_logi_01_v1` entry point. `--output <file>` saves the canonical output bytes of a
//! case or control, so that the step logger can digest them itself.

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::logi::{
    DR1_SOURCE_CUT_DIGEST, DR1_SOURCE_CUT_NAME, DR1_SOURCE_CUT_PATH, GATE_LOGI_01_CUT,
    GATE_LOGI_01_ID, GATE_LOGI_01_MUTATED_CONTROLS, GATE_LOGI_01_ROSTER_ID, GATE_LOGI_01_STEP_IDS,
    gate_logi_01_mutated_controls_digest, gate_logi_01_pinned_inputs, load_all_fixtures_from_dir,
    rerun_gate_logi_01_v1, run_case, run_control,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_logi_01_case --fixtures <dir> [--cut <cut>] [--output <file>] <case <step-id> | control <control-id> | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_LOGI_01_CUT.to_string();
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
    let fixtures = match load_all_fixtures_from_dir(&dir) {
        Ok(f) => f,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(err.exit_code);
        }
    };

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
            let Some(fix) = fixtures.get(step_id) else {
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
                        "summary": res.summary,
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
            match run_control(ctrl_id, &fixtures, &cut) {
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
                    ExitCode::from(res.actual_exit)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(8)
                }
            }
        }
        "rerun" => {
            let inputs = gate_logi_01_pinned_inputs();
            let argv = vec![
                "--mode".to_string(),
                "deterministic".to_string(),
                "--cut".to_string(),
                cut.clone(),
            ];
            match rerun_gate_logi_01_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("outputs JCS");
                    let outputs_digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_LOGI_01_ID,
                        "cut": cut,
                        "output_count": outputs.len(),
                        "outputs_digest": outputs_digest.as_str(),
                    });
                    println!("{out}");
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("{err:?}");
                    ExitCode::from(8)
                }
            }
        }
        "meta" => {
            let mut pinned_inputs = Vec::with_capacity(GATE_LOGI_01_STEP_IDS.len() + 1);
            for &fid in &GATE_LOGI_01_STEP_IDS {
                let f = &fixtures[fid];
                pinned_inputs.push(serde_json::json!({
                    "name": f.step_id,
                    "digest": f.raw_digest.as_str(),
                }));
            }
            pinned_inputs.push(serde_json::json!({
                "name": DR1_SOURCE_CUT_NAME,
                "digest": DR1_SOURCE_CUT_DIGEST,
            }));

            let mut cases_meta = Vec::with_capacity(GATE_LOGI_01_STEP_IDS.len());
            for &step_id in &GATE_LOGI_01_STEP_IDS {
                let f = &fixtures[step_id];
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
            let mut controls_meta = Vec::with_capacity(GATE_LOGI_01_MUTATED_CONTROLS.len());
            for &ctrl in &GATE_LOGI_01_MUTATED_CONTROLS {
                match run_control(ctrl, &fixtures, &cut) {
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
                "gate_id": GATE_LOGI_01_ID,
                "roster_id": GATE_LOGI_01_ROSTER_ID,
                "cut": cut,
                "dr1_source_cut_path": DR1_SOURCE_CUT_PATH,
                "dr1_source_cut_digest": DR1_SOURCE_CUT_DIGEST,
                "step_ids": GATE_LOGI_01_STEP_IDS,
                "mutated_controls": GATE_LOGI_01_MUTATED_CONTROLS,
                "mutated_controls_digest": gate_logi_01_mutated_controls_digest().as_str(),
                "pinned_inputs": pinned_inputs,
                "cases": cases_meta,
                "controls": controls_meta,
            });
            println!("{meta}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
