#![forbid(unsafe_code)]
//! Read-only GATE-LOGI-02 step runner helper for `tests/e2e/bd-021.13.sh`.
//!
//! Keeps `fquarry-verify` strictly on its single `registries/scope.toml` verb (`bundle`)
//! while letting the logged E2E script execute `meta`, the registered `BuiltinGateLogi02V1`
//! rerun entry point, each `f01-signed-balances..f12-unbounded` family, and the
//! `mutated-controls` step (including the rounding adversary) individually.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::logi_int::{
    GATE_LOGI_02_CUT, GATE_LOGI_02_ID, GATE_LOGI_02_MUTATED_CONTROL_IDS, GATE_LOGI_02_ROSTER_ID,
    GATE_LOGI_02_STEP_IDS, gate_logi_02_mutated_controls_digest, gate_logi_02_pinned_inputs,
    load_roster_from_dir, load_rounding_adversary_from_dir, rerun_gate_logi_02_v1, run_case,
    run_mutated_controls,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_logi_02_case --fixtures <dir> [--cut <cut>] <case <step-id> | mutated-controls | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_LOGI_02_CUT.to_string();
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
    let rounding_adv = match load_rounding_adversary_from_dir(&dir) {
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
            let fix = if step_id == rounding_adv.step_id {
                &rounding_adv
            } else if let Some(f) = by_step.get(step_id) {
                f
            } else {
                eprintln!("unknown family step_id `{step_id}`");
                return ExitCode::from(2);
            };
            match run_case(fix, &cut) {
                Ok(res) => {
                    let out = serde_json::json!({
                        "family_id": res.family_id,
                        "step_id": res.step_id,
                        "plan_name": res.plan_name,
                        "b4_synonym": res.b4_synonym,
                        "cut": res.cut,
                        "status": res.certificate.status.as_str(),
                        "flows": res.certificate.flows,
                        "objective_cents": res.certificate.feasible_objective_cents.map(|v| v.to_string()),
                        "lower_bound_cents": res.certificate.lower_bound_cents.map(|v| v.to_string()),
                        "discrete_gap_cents": res.certificate.discrete_gap_cents.map(|v| v.to_string()),
                        "gap": res.certificate.gap.canonical_string(),
                        "within_optimality_gap": res.certificate.within_optimality_gap,
                        "discrete_feasible": res.certificate.discrete_feasible,
                        "refusal_code": res.certificate.refusal_code,
                        "refusal_exit": res.certificate.refusal_exit,
                        "embedded_controls_verified": res.embedded_controls_verified,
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
        "mutated-controls" => match run_mutated_controls(&by_step, &rounding_adv, &cut) {
            Ok(res) => {
                let out = serde_json::json!({
                    "cut": res.cut,
                    "control_ids": res.control_ids,
                    "rounding_adversary_output_digest": res.rounding_adversary_output_digest.as_str(),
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
            let pinned = gate_logi_02_pinned_inputs();
            let argv = vec![
                "--mode".to_string(),
                "deterministic".to_string(),
                "--cut".to_string(),
                cut.clone(),
            ];
            match rerun_gate_logi_02_v1(&pinned, &argv) {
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
                        "gate_id": GATE_LOGI_02_ID,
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
            let mut families_meta = Vec::with_capacity(roster.len());
            for f in &roster {
                match run_case(f, &cut) {
                    Ok(res) => families_meta.push(serde_json::json!({
                        "family_id": res.family_id,
                        "step_id": res.step_id,
                        "plan_name": res.plan_name,
                        "b4_synonym": res.b4_synonym,
                        "synthetic": f.synthetic,
                        "status": res.certificate.status.as_str(),
                        "flows": res.certificate.flows,
                        "objective_cents": res.certificate.feasible_objective_cents.map(|v| v.to_string()),
                        "lower_bound_cents": res.certificate.lower_bound_cents.map(|v| v.to_string()),
                        "gap": res.certificate.gap.canonical_string(),
                        "within_optimality_gap": res.certificate.within_optimality_gap,
                        "refusal_code": res.certificate.refusal_code,
                        "refusal_exit": res.certificate.refusal_exit,
                        "inputs_digest": res.fixture_digest.as_str(),
                        "output_digest": res.output_digest.as_str(),
                    })),
                    Err(err) => {
                        eprintln!("{err}");
                        return ExitCode::from(err.exit_code);
                    }
                }
            }
            let ra_res = match run_case(&rounding_adv, &cut) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let mut_res = match run_mutated_controls(&by_step, &rounding_adv, &cut) {
                Ok(r) => r,
                Err(err) => {
                    eprintln!("{err}");
                    return ExitCode::from(err.exit_code);
                }
            };
            let meta = serde_json::json!({
                "gate_id": GATE_LOGI_02_ID,
                "roster_id": GATE_LOGI_02_ROSTER_ID,
                "cut": cut,
                "step_ids": GATE_LOGI_02_STEP_IDS,
                "mutated_control_ids": GATE_LOGI_02_MUTATED_CONTROL_IDS,
                "mutated_controls_digest": gate_logi_02_mutated_controls_digest().as_str(),
                "mutated_controls_output_digest": mut_res.output_digest.as_str(),
                "rounding_adversary": {
                    "family_id": ra_res.family_id,
                    "step_id": ra_res.step_id,
                    "inputs_digest": ra_res.fixture_digest.as_str(),
                    "output_digest": ra_res.output_digest.as_str(),
                    "gap": ra_res.certificate.gap.canonical_string(),
                },
                "families": families_meta,
            });
            println!("{meta}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
