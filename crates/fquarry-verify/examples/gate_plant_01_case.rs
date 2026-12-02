#![forbid(unsafe_code)]
//! Read-only GATE-PLANT-01 step runner helper for `tests/e2e/bd-021.05.sh`.
//!
//! Keeps `fquarry-verify` strictly on its single `registries/scope.toml` verb (`bundle`)
//! while letting the logged E2E script execute `meta`, `rerun` (`BuiltinGatePlant01V1`),
//! each of the 10 M0 cases, and each of the 11 negative controls individually.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::plant::{
    GATE_PLANT_01_CUT, GATE_PLANT_01_EXCLUDED_WASH_GATE, GATE_PLANT_01_ID,
    GATE_PLANT_01_M0_FIXTURE_GROUPS, GATE_PLANT_01_M1_BD031_ONLY_GROUPS,
    GATE_PLANT_01_M1_BD031_RERUN_GROUPS, GATE_PLANT_01_M2_GATE_PLANT_03_RECHECK_GROUPS,
    GATE_PLANT_01_NEGATIVE_CONTROL_IDS, GATE_PLANT_01_ROSTER_ID, GATE_PLANT_01_STEP_IDS,
    gate_plant_01_mutated_controls_digest, gate_plant_01_pinned_inputs, load_roster_from_dir,
    rerun_gate_plant_01_v1, run_case, run_negative_control,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_plant_01_case --fixtures <dir> [--cut <cut>] <case <step-id> | control <control-id> | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_PLANT_01_CUT.to_string();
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
                    let out = serde_json::json!({
                        "case_id": res.case_id,
                        "step_id": res.step_id,
                        "case_kind": res.case_kind,
                        "cut": res.cut,
                        "synthetic": res.synthetic,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "expected_digest": res.output_digest.as_str(),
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
            let Some(control_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            match run_negative_control(&roster, control_id, &cut) {
                Ok(res) => {
                    let out = serde_json::json!({
                        "control_id": res.control_id,
                        "parent_case_id": res.parent_case_id,
                        "parent_step_id": res.parent_step_id,
                        "mutation": res.mutation,
                        "cut": res.cut,
                        "refusal_code": res.refusal_code,
                        "exit_code": res.exit_code,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "expected_digest": res.output_digest.as_str(),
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
        "rerun" => {
            let pinned = gate_plant_01_pinned_inputs();
            let argv = vec![
                "--mode".to_string(),
                "deterministic".to_string(),
                "--cut".to_string(),
                cut.clone(),
            ];
            match rerun_gate_plant_01_v1(&pinned, &argv) {
                Ok(outputs) => {
                    let jcs = match to_jcs_bytes(&outputs, VERIFY_BUDGET) {
                        Ok(b) => b,
                        Err(e) => {
                            eprintln!("JCS encode error: {e}");
                            return ExitCode::from(8);
                        }
                    };
                    let outputs_digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_PLANT_01_ID,
                        "cut": cut,
                        "output_count": outputs.len(),
                        "outputs_digest": outputs_digest.as_str(),
                    });
                    println!("{out}");
                    ExitCode::from(0)
                }
                Err(err) => {
                    eprintln!("rerun failed: {err:?}");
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
                        "case_kind": res.case_kind,
                        "synthetic": res.synthetic,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "output_digest": res.output_digest.as_str(),
                    })),
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let mut controls_meta = Vec::with_capacity(GATE_PLANT_01_NEGATIVE_CONTROL_IDS.len());
            for &control_id in &GATE_PLANT_01_NEGATIVE_CONTROL_IDS {
                match run_negative_control(&roster, control_id, &cut) {
                    Ok(res) => controls_meta.push(serde_json::json!({
                        "control_id": res.control_id,
                        "parent_case_id": res.parent_case_id,
                        "parent_step_id": res.parent_step_id,
                        "mutation": res.mutation,
                        "refusal_code": res.refusal_code,
                        "exit_code": res.exit_code,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "output_digest": res.output_digest.as_str(),
                    })),
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let meta = serde_json::json!({
                "gate_id": GATE_PLANT_01_ID,
                "roster_id": GATE_PLANT_01_ROSTER_ID,
                "cut": cut,
                "arch": std::env::consts::ARCH,
                "os": std::env::consts::OS,
                "step_ids": GATE_PLANT_01_STEP_IDS,
                "negative_control_ids": GATE_PLANT_01_NEGATIVE_CONTROL_IDS,
                "mutated_controls_digest": gate_plant_01_mutated_controls_digest().as_str(),
                "stage_partition": {
                    "m0_groups": GATE_PLANT_01_M0_FIXTURE_GROUPS,
                    "m1_bd031_only_groups": GATE_PLANT_01_M1_BD031_ONLY_GROUPS,
                    "m1_bd031_rerun_groups": GATE_PLANT_01_M1_BD031_RERUN_GROUPS,
                    "m2_gate_plant_03_recheck_groups": GATE_PLANT_01_M2_GATE_PLANT_03_RECHECK_GROUPS,
                    "excluded_wash_gate": GATE_PLANT_01_EXCLUDED_WASH_GATE,
                },
                "cases": cases_meta,
                "negative_controls": controls_meta,
            });
            println!("{meta}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
