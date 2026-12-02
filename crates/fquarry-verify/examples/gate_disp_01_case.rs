#![forbid(unsafe_code)]
//! Read-only GATE-DISP-01 step runner helper for `tests/e2e/bd-021.10.sh`.
//!
//! Keeps `fquarry-verify` strictly on its single `registries/scope.toml` verb (`bundle`) while
//! letting the logged E2E script invoke `KA-AGG-12/13/10`, all 6 mutated controls, and the
//! registered offline `rerun_gate_disp_01_v1` entry point cleanly with canonical JCS digests.

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::disp::{
    DR1_SOURCE_CUT_DIGEST, DR1_SOURCE_CUT_PATH, DR2_SOURCE_CUT_DIGEST, DR2_SOURCE_CUT_PATH,
    GATE_DISP_01_CONTROLS, GATE_DISP_01_CUT, GATE_DISP_01_FIXTURE_IDS, GATE_DISP_01_ID,
    GATE_DISP_01_ROSTER_ID, gate_disp_01_control_roster_digest, gate_disp_01_expected_outputs,
    gate_disp_01_pinned_inputs, rerun_gate_disp_01_v1, run_case, run_control,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_disp_01_case --fixtures <dir> [--cut <cut>] <case <step-id> | control <control-id> | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_DISP_01_CUT.to_string();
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
                        "case_id": report.case_id,
                        "step_id": report.step_id,
                        "cut": cut,
                        "synthetic": report.synthetic,
                        "refusal_code": report.refusal_code,
                        "exit_code": report.exit_code,
                        "fixture_digest": report.fixture_digest.as_str(),
                        "inputs_digest": report.inputs_digest.as_str(),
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
                        "case_id": report.case_id,
                        "synthetic": report.synthetic,
                        "expected_refusal": report.expected_refusal_code,
                        "observed_refusal": report.observed_refusal_code,
                        "exit_code": report.exit_code,
                        "passed_as_expected": report.passed_as_expected,
                        "fixture_digest": report.fixture_digest.as_str(),
                        "inputs_digest": report.inputs_digest.as_str(),
                        "expected_digest": out_digest.as_str(),
                        "output_digest": out_digest.as_str(),
                        "computed_values": report.computed_values,
                    });
                    println!("{out}");
                    if report.passed_as_expected {
                        ExitCode::from(report.exit_code)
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
            let inputs = gate_disp_01_pinned_inputs();
            let argv = vec!["--cut".to_string(), cut];
            match rerun_gate_disp_01_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("jcs encode outputs");
                    let digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_DISP_01_ID,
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
            let pinned_inputs = gate_disp_01_pinned_inputs();
            let expected_outputs =
                gate_disp_01_expected_outputs().expect("compute expected outputs");
            let mut cases = Vec::new();
            for step_id in GATE_DISP_01_FIXTURE_IDS {
                let rep = run_case(&dir, step_id).expect("run case for meta");
                let jcs = to_jcs_bytes(&rep, VERIFY_BUDGET).expect("jcs encode case");
                let d = blake3_wire_digest(&jcs);
                cases.push(serde_json::json!({
                    "step_id": rep.step_id,
                    "case_id": rep.case_id,
                    "fixture_digest": rep.fixture_digest.as_str(),
                    "inputs_digest": rep.inputs_digest.as_str(),
                    "output_digest": d.as_str(),
                    "exit_code": rep.exit_code,
                    "refusal_code": rep.refusal_code,
                }));
            }
            let mut controls = Vec::new();
            for ctrl_id in GATE_DISP_01_CONTROLS {
                let rep = run_control(&dir, ctrl_id).expect("run control for meta");
                let jcs = to_jcs_bytes(&rep, VERIFY_BUDGET).expect("jcs encode control");
                let d = blake3_wire_digest(&jcs);
                controls.push(serde_json::json!({
                    "control_id": rep.control_id,
                    "case_id": rep.case_id,
                    "fixture_digest": rep.fixture_digest.as_str(),
                    "inputs_digest": rep.inputs_digest.as_str(),
                    "output_digest": d.as_str(),
                    "expected_refusal": rep.expected_refusal_code,
                    "observed_refusal": rep.observed_refusal_code,
                    "exit_code": rep.exit_code,
                }));
            }
            let out = serde_json::json!({
                "gate_id": GATE_DISP_01_ID,
                "roster_id": GATE_DISP_01_ROSTER_ID,
                "cut": cut,
                "dr1_path": DR1_SOURCE_CUT_PATH,
                "dr1_digest": DR1_SOURCE_CUT_DIGEST,
                "dr2_path": DR2_SOURCE_CUT_PATH,
                "dr2_digest": DR2_SOURCE_CUT_DIGEST,
                "control_roster_digest": gate_disp_01_control_roster_digest().as_str(),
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
