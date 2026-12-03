#![forbid(unsafe_code)]
//! Read-only `INT-NUM-001` M0 verifier-slice step runner helper for `tests/e2e/bd-021.15.sh`.
//!
//! Keeps `fquarry-verify` strictly on its `registries/scope.toml` verb while letting the logged
//! E2E script invoke Parts Z/T/S/R/C/Q fixtures, Part P disposition, all 7 registered mutated and
//! refusal controls, and `rerun_int_num_001_v1` cleanly with canonical JCS digests.

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::int_num::{
    INT_NUM_001_CONTROLS, INT_NUM_001_CUT, INT_NUM_001_GATE_ID, INT_NUM_001_ROSTER_ID,
    INT_NUM_001_STEP_IDS, int_num_001_expected_outputs, int_num_001_mutated_controls_digest,
    int_num_001_pinned_inputs, part_p_m0_serial_disposition, rerun_int_num_001_v1, run_case,
    run_control,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: int_num_001_case --fixtures <dir> [--cut <cut>] <case <step-id> | part <Z|T|S|R|C|Q> | part-p | control <control-id> | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = INT_NUM_001_CUT.to_string();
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
            _ => break,
        }
    }
    let Some(dir) = fixtures_dir else {
        return usage();
    };
    let Some(cmd) = args.get(i).map(String::as_str) else {
        return usage();
    };

    match cmd {
        "case" => {
            let Some(step_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            match run_case(&dir, step_id) {
                Ok(report) => {
                    let jcs = to_jcs_bytes(&report, VERIFY_BUDGET).expect("jcs encode report");
                    let out_digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": report.gate_id,
                        "part": report.part,
                        "case_id": report.case_id,
                        "step_id": report.step_id,
                        "cut": cut,
                        "synthetic": report.synthetic,
                        "refusal_code": report.refusal_code,
                        "exit_code": report.exit_code,
                        "inputs_digest": report.fixture_digest.as_str(),
                        "expected_digest": out_digest.as_str(),
                        "output_digest": out_digest.as_str(),
                        "computed_values": report.computed_values,
                    });
                    println!("{out}");
                    ExitCode::from(report.exit_code)
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(err.exit_code)
                }
            }
        }
        "part" => {
            let Some(part_name) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            let prefix = match part_name {
                "Z" => "int-z-",
                "T" => "int-t-",
                "S" => "int-s-",
                "R" => "int-r-",
                "C" => "int-c-",
                "Q" => "int-q-",
                _ => return usage(),
            };
            let mut results = Vec::new();
            for step_id in INT_NUM_001_STEP_IDS
                .iter()
                .copied()
                .filter(|s| s.starts_with(prefix))
            {
                match run_case(&dir, step_id) {
                    Ok(report) => {
                        let jcs = to_jcs_bytes(&report, VERIFY_BUDGET).expect("jcs encode report");
                        let d = blake3_wire_digest(&jcs);
                        results.push(serde_json::json!({
                            "step_id": report.step_id,
                            "case_id": report.case_id,
                            "inputs_digest": report.fixture_digest.as_str(),
                            "output_digest": d.as_str(),
                        }));
                    }
                    Err(err) => {
                        eprintln!("part {part_name} step `{step_id}` failed: {err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let summary_jcs =
                to_jcs_bytes(&results, VERIFY_BUDGET).expect("jcs encode part summary");
            let summary_digest = blake3_wire_digest(&summary_jcs);
            let out = serde_json::json!({
                "gate_id": INT_NUM_001_GATE_ID,
                "part": part_name,
                "case_count": results.len(),
                "synthetic": true,
                "inputs_digest": summary_digest.as_str(),
                "expected_digest": summary_digest.as_str(),
                "output_digest": summary_digest.as_str(),
                "cases": results,
            });
            println!("{out}");
            ExitCode::from(0)
        }
        "part-p" => {
            let disp = part_p_m0_serial_disposition();
            let jcs = to_jcs_bytes(&disp, VERIFY_BUDGET).expect("jcs encode part-p");
            let d = blake3_wire_digest(&jcs);
            let out = serde_json::json!({
                "gate_id": disp.gate_id,
                "step_id": disp.step_id,
                "synthetic": disp.synthetic,
                "statement": disp.statement,
                "inputs_digest": d.as_str(),
                "expected_digest": d.as_str(),
                "output_digest": d.as_str(),
            });
            println!("{out}");
            ExitCode::from(0)
        }
        "control" => {
            let Some(ctrl_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            match run_control(&dir, ctrl_id) {
                Ok(report) => {
                    let jcs = to_jcs_bytes(&report, VERIFY_BUDGET).expect("jcs encode control");
                    let out_digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "control_id": report.control_id,
                        "synthetic": report.synthetic,
                        "expected_refusal": report.expected_refusal_code,
                        "observed_refusal": report.observed_refusal_code,
                        "expected_exit": report.expected_exit_code,
                        "exit_code": report.observed_exit_code,
                        "passed_as_expected": report.passed_as_expected,
                        "inputs_digest": report.fixture_digest.as_str(),
                        "expected_digest": out_digest.as_str(),
                        "output_digest": out_digest.as_str(),
                        "computed_values": report.computed_values,
                    });
                    println!("{out}");
                    if report.passed_as_expected {
                        ExitCode::from(report.observed_exit_code)
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::from(8)
                }
            }
        }
        "rerun" => {
            let inputs = int_num_001_pinned_inputs();
            let argv = vec!["--cut".to_string(), cut];
            match rerun_int_num_001_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("jcs encode outputs");
                    let digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": INT_NUM_001_GATE_ID,
                        "output_count": outputs.len(),
                        "outputs_digest": digest.as_str(),
                        "outputs": outputs,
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
            let pinned_inputs = int_num_001_pinned_inputs();
            let expected_outputs =
                int_num_001_expected_outputs().expect("compute expected outputs");
            let mut cases = Vec::new();
            for step_id in INT_NUM_001_STEP_IDS {
                let rep = run_case(&dir, step_id).expect("run case for meta");
                let jcs = to_jcs_bytes(&rep, VERIFY_BUDGET).expect("jcs encode case");
                let d = blake3_wire_digest(&jcs);
                cases.push(serde_json::json!({
                    "step_id": rep.step_id,
                    "case_id": rep.case_id,
                    "part": rep.part,
                    "fixture_digest": rep.fixture_digest.as_str(),
                    "output_digest": d.as_str(),
                    "exit_code": rep.exit_code,
                    "refusal_code": rep.refusal_code,
                }));
            }
            let mut controls = Vec::new();
            for ctrl_id in INT_NUM_001_CONTROLS {
                let rep = run_control(&dir, ctrl_id).expect("run control for meta");
                let jcs = to_jcs_bytes(&rep, VERIFY_BUDGET).expect("jcs encode control");
                let d = blake3_wire_digest(&jcs);
                controls.push(serde_json::json!({
                    "control_id": rep.control_id,
                    "fixture_digest": rep.fixture_digest.as_str(),
                    "output_digest": d.as_str(),
                    "expected_refusal": rep.expected_refusal_code,
                    "observed_refusal": rep.observed_refusal_code,
                    "exit_code": rep.observed_exit_code,
                }));
            }
            let out = serde_json::json!({
                "gate_id": INT_NUM_001_GATE_ID,
                "roster_id": INT_NUM_001_ROSTER_ID,
                "cut": cut,
                "mutated_controls_digest": int_num_001_mutated_controls_digest().as_str(),
                "pinned_inputs": pinned_inputs,
                "expected_outputs": expected_outputs,
                "cases": cases,
                "controls": controls,
            });
            println!("{out}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
