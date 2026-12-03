#![forbid(unsafe_code)]
//! Read-only GATE-WALL-01 step runner helper for `tests/e2e/bd-022.sh` (BD-022 / fq-a51).
//!
//! Keeps `fquarry-verify` strictly on its registered CLI verbs while letting the logged E2E
//! script execute every frozen fixture (`W01..W16`, `P1..P4`, `C1..C4`), every mutated control
//! (`M01..M10`), and the registered offline `rerun_gate_wall_01_v1` entry point with real
//! canonical JCS digests (zero post-hoc stdout self-echoing).

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::wall::{
    CommercialIntakeDisposition, FROZEN_WALL_FIXTURE_FILES, GATE_WALL_01_ADVERSARIAL_IDS,
    GATE_WALL_01_CONTROL_FIXTURE_IDS, GATE_WALL_01_CUT, GATE_WALL_01_ID,
    GATE_WALL_01_MUTATED_CONTROL_IDS, GATE_WALL_01_ROSTER_ID, classify_wall_fixture,
    gate_wall_01_expected_outputs, gate_wall_01_pinned_inputs, load_wall_fixture_from_dir,
    rerun_gate_wall_01_v1, run_mutated_control,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_wall_01_case --fixtures <dir> [--cut <cut>] <case <W01..C4> | control <M01..M10> | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_WALL_01_CUT.to_string();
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
            let Some(case_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            match load_wall_fixture_from_dir(&dir, case_id) {
                Ok((fixture, fixture_digest)) => {
                    let res = classify_wall_fixture(&fixture);
                    let bound = serde_json::json!({
                        "cut": cut,
                        "fixture_digest": fixture_digest.as_str(),
                        "result": res,
                    });
                    let jcs = to_jcs_bytes(&bound, VERIFY_BUDGET).expect("jcs encode case");
                    let out_digest = blake3_wire_digest(&jcs);
                    let (exit_code, refusal_code, suppressed, next_action_argv) =
                        match &res.disposition {
                            CommercialIntakeDisposition::Denied(r) => (
                                r.exit_code,
                                Some(r.code.clone()),
                                r.suppressed,
                                Some(r.next_action.argv.clone()),
                            ),
                            _ => (0, None, false, None),
                        };
                    let out = serde_json::json!({
                        "case_id": res.fixture_id,
                        "cut": cut,
                        "synthetic": res.synthetic,
                        "framing": res.framing,
                        "matched_expectation": res.matched_expectation,
                        "exit_code": exit_code,
                        "refusal_code": refusal_code,
                        "suppressed": suppressed,
                        "next_action_argv": next_action_argv,
                        "fixture_digest": fixture_digest.as_str(),
                        "inputs_digest": res.record_hash.as_str(),
                        "frame_digest": res.frame_digest.as_str(),
                        "output_digest": out_digest.as_str(),
                        "persistence_unchanged": res.persistence_unchanged,
                        "persistence_delta_digest": res.persistence_delta_digest.as_str(),
                        "raw_frame_contained_sentinel": res.raw_frame_contained_sentinel,
                        "redacted_log_omits_sentinel": res.redacted_log_omits_sentinel,
                    });
                    println!("{out}");
                    if !res.matched_expectation {
                        ExitCode::from(8)
                    } else {
                        ExitCode::from(exit_code)
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(8)
                }
            }
        }
        "control" => {
            let Some(ctrl_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            match run_mutated_control(ctrl_id) {
                Ok(report) => {
                    let bound = serde_json::json!({
                        "cut": cut,
                        "control": report,
                    });
                    let jcs = to_jcs_bytes(&bound, VERIFY_BUDGET).expect("jcs encode control");
                    let out_digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "control_id": report.control_id,
                        "base_fixture_id": report.base_fixture_id,
                        "cut": cut,
                        "synthetic": report.synthetic,
                        "passed_as_expected": report.passed_as_expected,
                        "expected_behavior": report.expected_behavior,
                        "observed_behavior": report.observed_behavior,
                        "inputs_digest": report.inputs_digest.as_str(),
                        "output_digest": out_digest.as_str(),
                        "persistence_delta_digest": report.persistence_delta_digest.as_str(),
                    });
                    println!("{out}");
                    if report.passed_as_expected {
                        ExitCode::from(0)
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(8)
                }
            }
        }
        "rerun" => {
            let inputs = gate_wall_01_pinned_inputs();
            let argv = vec!["--mode".into(), "deterministic".into(), "--cut".into(), cut];
            match rerun_gate_wall_01_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("jcs encode outputs");
                    let digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_WALL_01_ID,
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
            let pinned_inputs = gate_wall_01_pinned_inputs();
            let expected_outputs =
                gate_wall_01_expected_outputs(&cut).expect("compute expected outputs");
            let mut disk_matches_embedded = true;
            let mut fixture_files = Vec::new();
            for &(id, file_name, embedded_raw) in FROZEN_WALL_FIXTURE_FILES {
                let (fixture, disk_digest) =
                    load_wall_fixture_from_dir(&dir, id).expect("load fixture from disk");
                let embedded_digest = blake3_wire_digest(embedded_raw.as_bytes());
                if disk_digest != embedded_digest {
                    disk_matches_embedded = false;
                }
                fixture_files.push(serde_json::json!({
                    "id": fixture.id,
                    "file": file_name,
                    "disk_digest": disk_digest.as_str(),
                    "embedded_digest": embedded_digest.as_str(),
                }));
            }
            let out = serde_json::json!({
                "gate_id": GATE_WALL_01_ID,
                "roster_id": GATE_WALL_01_ROSTER_ID,
                "cut": cut,
                "adversarial_ids": GATE_WALL_01_ADVERSARIAL_IDS,
                "control_fixture_ids": GATE_WALL_01_CONTROL_FIXTURE_IDS,
                "mutated_control_ids": GATE_WALL_01_MUTATED_CONTROL_IDS,
                "disk_matches_embedded": disk_matches_embedded,
                "fixture_files": fixture_files,
                "pinned_inputs": pinned_inputs,
                "expected_outputs": expected_outputs,
            });
            println!("{out}");
            if disk_matches_embedded {
                ExitCode::from(0)
            } else {
                ExitCode::from(8)
            }
        }
        _ => usage(),
    }
}
