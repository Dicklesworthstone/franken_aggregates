#![forbid(unsafe_code)]
//! Read-only GATE-HAUL-01 step runner helper for `tests/e2e/bd-021.09.sh`.
//!
//! Keeps `fquarry-verify` strictly on its single `registries/scope.toml` verb (`bundle`)
//! while letting the logged E2E script execute `meta`, the registered `BuiltinGateHaul01V1`
//! rerun entry point, each `haul-01..haul-24` case, and the `mutated-controls` step individually.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::haul::{
    GATE_HAUL_01_CUT, GATE_HAUL_01_ID, GATE_HAUL_01_MUTATED_CONTROLS, GATE_HAUL_01_ROSTER_ID,
    GATE_HAUL_01_STEP_IDS, gate_haul_01_mutated_controls_digest, gate_haul_01_pinned_inputs,
    load_roster_from_dir, rerun_gate_haul_01_v1, run_case, run_mutated_controls,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_haul_01_case --fixtures <dir> [--cut <cut>] <case <step-id> | mutated-controls | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_HAUL_01_CUT.to_string();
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
                        "category": res.category,
                        "mutated_control": res.mutated_control,
                        "cut": res.cut,
                        "outcome": res.assessment.outcome.as_str(),
                        "exit_code": res.assessment.exit_code,
                        "refusal_code": res.assessment.refusal_code,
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
        "mutated-controls" => match run_mutated_controls(&by_step, &cut) {
            Ok(res) => {
                let out = serde_json::json!({
                    "cut": res.cut,
                    "control_step_ids": res.control_step_ids,
                    "false_legal_guard_verified": res.false_legal_guard_verified,
                    "soft_pricing_guard_verified": res.soft_pricing_guard_verified,
                    "output_digest": res.output_digest.as_str(),
                });
                println!("{out}");
                ExitCode::from(0)
            }
            Err(err) => {
                eprintln!("{err}");
                ExitCode::from(err.exit_code)
            }
        },
        "rerun" => {
            let pinned = gate_haul_01_pinned_inputs();
            let argv = vec![
                "--mode".to_string(),
                "deterministic".to_string(),
                "--cut".to_string(),
                cut.clone(),
            ];
            match rerun_gate_haul_01_v1(&pinned, &argv) {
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
                        "gate_id": GATE_HAUL_01_ID,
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
                        "category": res.category,
                        "mutated_control": res.mutated_control,
                        "synthetic": f.synthetic,
                        "outcome": res.assessment.outcome.as_str(),
                        "exit_code": res.assessment.exit_code,
                        "refusal_code": res.assessment.refusal_code,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "output_digest": res.output_digest.as_str(),
                    })),
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let mut_res = match run_mutated_controls(&by_step, &cut) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let meta = serde_json::json!({
                "gate_id": GATE_HAUL_01_ID,
                "roster_id": GATE_HAUL_01_ROSTER_ID,
                "cut": cut,
                "step_ids": GATE_HAUL_01_STEP_IDS,
                "mutated_controls": GATE_HAUL_01_MUTATED_CONTROLS,
                "mutated_controls_digest": gate_haul_01_mutated_controls_digest().as_str(),
                "mutated_controls_output_digest": mut_res.output_digest.as_str(),
                "cases": cases_meta,
            });
            println!("{meta}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
