#![forbid(unsafe_code)]
//! Read-only `GATE-QUAL-01` M0 item-1 step runner helper for `tests/e2e/bd-021.07.sh`.
//!
//! Keeps `fquarry-verify` strictly on its single `registries/scope.toml` verb (`bundle`)
//! while letting the logged E2E script execute `meta`, the registered `BuiltinGateQual01V1`
//! rerun entry point, every item-1 synthetic case (`qual-01`..`qual-07`, `qual-13`), and
//! `mutated-controls`. Item 2 (`QUAL-08..12` real-bytes DOT fixtures) remains deferred pending
//! owner-gated `BD-018`/`BD-019`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::qual::{
    GATE_QUAL_01_CUT, GATE_QUAL_01_ID, GATE_QUAL_01_MUTATED_CONTROL_IDS, GATE_QUAL_01_ROSTER_ID,
    GATE_QUAL_01_STEP_IDS, gate_qual_01_mutated_controls_digest, gate_qual_01_pinned_inputs,
    item_2_deferred_stages, load_roster_from_dir, m1_reserved_stages, rerun_gate_qual_01_v1,
    run_case, run_mutated_controls,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_qual_01_case --fixtures <dir> [--cut <cut>] <case <step-id> | mutated-controls | rerun | meta>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut fixtures_dir: Option<PathBuf> = None;
    let mut cut = GATE_QUAL_01_CUT.to_string();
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
                        "kind": res.kind,
                        "cut": res.cut,
                        "refusal_code": res.refusal_code,
                        "refusal_exit": res.refusal_exit,
                        "summary_fields": res.summary_fields,
                        "fixture_digest": res.fixture_digest.as_str(),
                        "inputs_digest": res.inputs_digest.as_str(),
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
                    "item_2_deferred": res.item_2_deferred,
                    "m1_reserved": res.m1_reserved,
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
            let pinned = gate_qual_01_pinned_inputs();
            let argv = vec![
                "--mode".to_string(),
                "deterministic".to_string(),
                "--cut".to_string(),
                cut.clone(),
            ];
            match rerun_gate_qual_01_v1(&pinned, &argv) {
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
                        "gate_id": GATE_QUAL_01_ID,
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
                        "kind": res.kind,
                        "synthetic": f.synthetic,
                        "refusal_code": res.refusal_code,
                        "refusal_exit": res.refusal_exit,
                        "summary_fields": res.summary_fields,
                        "fixture_digest": res.fixture_digest.as_str(),
                        "inputs_digest": res.inputs_digest.as_str(),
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
                "gate_id": GATE_QUAL_01_ID,
                "roster_id": GATE_QUAL_01_ROSTER_ID,
                "cut": cut,
                "step_ids": GATE_QUAL_01_STEP_IDS,
                "mutated_control_ids": GATE_QUAL_01_MUTATED_CONTROL_IDS,
                "mutated_controls_digest": gate_qual_01_mutated_controls_digest().as_str(),
                "mutated_controls_output_digest": mut_res.output_digest.as_str(),
                "item_2_deferred": item_2_deferred_stages(),
                "m1_reserved": m1_reserved_stages(),
                "cases": cases_meta,
            });
            println!("{meta}");
            ExitCode::from(0)
        }
        _ => usage(),
    }
}
