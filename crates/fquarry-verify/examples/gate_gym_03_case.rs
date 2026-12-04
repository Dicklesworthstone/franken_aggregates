#![forbid(unsafe_code)]
//! Read-only GATE-GYM-03 M0 step runner helper for `tests/e2e/bd-023.sh` (BD-023 / fq-z4r).
//!
//! Keeps `fquarry-verify` strictly on its registered CLI verbs while letting the logged E2E
//! script execute every frozen probe (`PX-AGG-01..20`), all 20 dead-detector + roster +
//! paired-arm mutated controls, the separate `PX-AGG-21` diagnostic, and the registered offline
//! `rerun_gate_gym_03_m0_v1` entry point with real canonical JCS digests.

use std::process::ExitCode;

use fquarry_verify::exploits::probes::{
    evaluate_probe, evaluate_px_agg_21_diagnostic, frozen_m0_px_roster,
};
use fquarry_verify::exploits::runner::{
    bind_cut_output_digest, evaluate_mutated_controls, gate_gym_03_m0_expected_outputs,
    gate_gym_03_m0_pinned_inputs, gate_gym_03_m0_roster_digest, rerun_gate_gym_03_m0_v1,
};
use fquarry_verify::exploits::{
    CANONICAL_PX_IDS, GATE_GYM_03_ID, GATE_GYM_03_M0_CUT, GATE_GYM_03_M0_ROSTER_ID, M0Applicability,
};
use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::gates::trust_root::RegisteredEntryPoint;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_gym_03_case [--cut <cut>] <meta | probe <PX-AGG-01..20> | diagnostic | mutated-controls | rerun>"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cut = GATE_GYM_03_M0_CUT.to_string();
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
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
    let Some(cmd) = args.get(i).map(String::as_str) else {
        return usage();
    };

    match cmd {
        "meta" => {
            let roster = frozen_m0_px_roster();
            if let Err(e) = roster.validate(true) {
                eprintln!("invalid frozen M0 PX roster: {e}");
                return ExitCode::from(8);
            }
            let roster_digest = gate_gym_03_m0_roster_digest();
            let pinned_inputs = gate_gym_03_m0_pinned_inputs();
            let expected_outputs = match gate_gym_03_m0_expected_outputs(&cut) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("failed to compute expected outputs for cut `{cut}`: {e:?}");
                    return ExitCode::from(8);
                }
            };
            let mutated = match evaluate_mutated_controls(&cut) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("failed to evaluate mutated controls: {e:?}");
                    return ExitCode::from(8);
                }
            };
            let bound_roster_digest = bind_cut_output_digest(&cut, "roster_digest", &roster_digest)
                .expect("bound roster digest");
            let out = serde_json::json!({
                "gate_id": GATE_GYM_03_ID,
                "roster_id": GATE_GYM_03_M0_ROSTER_ID,
                "cut": cut,
                "synthetic": roster.synthetic,
                "claim_scope": roster.claim_scope,
                "registered_entrypoint": RegisteredEntryPoint::BuiltinGateGym03M0V1,
                "roster_digest": roster_digest.as_str(),
                "bound_roster_digest": bound_roster_digest.as_str(),
                "mutated_controls_digest": mutated.output_digest.as_str(),
                "probe_ids": CANONICAL_PX_IDS,
                "pinned_inputs": pinned_inputs,
                "expected_outputs": expected_outputs,
            });
            println!("{out}");
            ExitCode::from(0)
        }
        "probe" => {
            let Some(probe_id) = args.get(i + 1).map(String::as_str) else {
                return usage();
            };
            let roster = frozen_m0_px_roster();
            let Some(entry) = roster.probes.iter().find(|e| e.id == probe_id) else {
                eprintln!("unknown probe id `{probe_id}`");
                return ExitCode::from(8);
            };
            let roster_digest = gate_gym_03_m0_roster_digest();
            let outcome = evaluate_probe(entry, false);
            let bound_digest =
                match bind_cut_output_digest(&cut, &outcome.id, &outcome.output_digest) {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("failed to bind probe digest: {e:?}");
                        return ExitCode::from(8);
                    }
                };
            let (exit_code, refusal_code, next_action_argv) = match &outcome.refusal {
                Some(r) => (
                    if outcome.applicability == M0Applicability::Disabled {
                        r.exit_code
                    } else {
                        0
                    },
                    Some(r.code.clone()),
                    r.next_actions.first().map(|a| a.argv.clone()),
                ),
                None => (0, None, None),
            };
            let effective_exit = if outcome.escaped { 8 } else { exit_code };
            let out = serde_json::json!({
                "case_id": outcome.id,
                "cut": cut,
                "synthetic": outcome.synthetic,
                "detector": outcome.detector.as_str(),
                "applicability": outcome.applicability.as_str(),
                "escaped": outcome.escaped,
                "positive_control_fired": outcome.positive_control_fired,
                "exit_code": effective_exit,
                "refusal_code": refusal_code,
                "refusal": outcome.refusal,
                "next_action_argv": next_action_argv,
                "inputs_digest": roster_digest.as_str(),
                "raw_output_digest": outcome.output_digest.as_str(),
                "output_digest": bound_digest.as_str(),
                "witness_metrics": outcome.witness_metrics,
            });
            println!("{out}");
            ExitCode::from(effective_exit)
        }
        "diagnostic" => {
            let roster_digest = gate_gym_03_m0_roster_digest();
            let report = evaluate_px_agg_21_diagnostic();
            let bound_digest =
                match bind_cut_output_digest(&cut, "px_agg_21_diagnostic", &report.output_digest) {
                    Ok(d) => d,
                    Err(e) => {
                        eprintln!("failed to bind diagnostic digest: {e:?}");
                        return ExitCode::from(8);
                    }
                };
            let out = serde_json::json!({
                "case_id": report.id,
                "cut": cut,
                "synthetic": report.synthetic,
                "outside_m0_denominator": report.outside_m0_denominator,
                "passed": report.passed,
                "inputs_digest": roster_digest.as_str(),
                "raw_output_digest": report.output_digest.as_str(),
                "output_digest": bound_digest.as_str(),
                "report": report,
            });
            println!("{out}");
            if report.passed && report.outside_m0_denominator {
                ExitCode::from(0)
            } else {
                ExitCode::from(8)
            }
        }
        "mutated-controls" => {
            let roster_digest = gate_gym_03_m0_roster_digest();
            match evaluate_mutated_controls(&cut) {
                Ok(report) => {
                    let bound_digest = match bind_cut_output_digest(
                        &cut,
                        "mutated_controls",
                        &report.output_digest,
                    ) {
                        Ok(d) => d,
                        Err(e) => {
                            eprintln!("failed to bind mutated controls digest: {e:?}");
                            return ExitCode::from(8);
                        }
                    };
                    let out = serde_json::json!({
                        "case_id": "MUTATED-CONTROLS-ALL-20",
                        "cut": cut,
                        "synthetic": report.synthetic,
                        "dead_detector_probes_tested": report.dead_detector_probes_tested,
                        "all_passed": report.all_passed,
                        "inputs_digest": roster_digest.as_str(),
                        "raw_output_digest": report.output_digest.as_str(),
                        "output_digest": bound_digest.as_str(),
                        "report": report,
                    });
                    println!("{out}");
                    if report.all_passed && report.dead_detector_probes_tested == 20 {
                        ExitCode::from(0)
                    } else {
                        ExitCode::from(8)
                    }
                }
                Err(err) => {
                    eprintln!("{err:?}");
                    ExitCode::from(8)
                }
            }
        }
        "rerun" => {
            let inputs = gate_gym_03_m0_pinned_inputs();
            let argv = vec![
                "--mode".into(),
                "gate-gym-03-m0-v1".into(),
                "--cut".into(),
                cut,
            ];
            match rerun_gate_gym_03_m0_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("jcs encode outputs");
                    let digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_GYM_03_ID,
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
        _ => usage(),
    }
}
