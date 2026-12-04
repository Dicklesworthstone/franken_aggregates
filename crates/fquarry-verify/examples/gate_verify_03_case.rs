#![forbid(unsafe_code)]
//! Read-only GATE-VERIFY-03 M0 step runner helper for `tests/e2e/bd-015.sh` (BD-015 / fq-yr8).
//!
//! Keeps `fquarry-verify` strictly on its registered CLI verbs while letting the logged E2E
//! script decode `franken-stack.lock`, probe real sibling git commits or bundled archives,
//! hash actual built binary files on disk via BLAKE3-256 (reporting honest `Ineligible:UNPINNED`
//! whenever a pinned binary is unavailable), execute all refusal/negative controls, and inspect
//! canonical `BuiltinGateVerify03M0V1` metadata.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_verify::gates::bundle::{RunnerKind, VERIFY_BUDGET};
use fquarry_verify::gates::trust_root::RegisteredEntryPoint;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::oracles::pin_build::{
    ConformanceEligibility, FA_PIN_COMMIT, FRANKENSIM_PIN_COMMIT, GATE_VERIFY_03_ID,
    GATE_VERIFY_03_M0_CUT, GATE_VERIFY_03_M0_ROSTER_ID, PinResolutionContext, PinResolutionSource,
    PinnedBuildSpec, bind_cut_output_digest, evaluate_live_binary_against_record,
    evaluate_negative_controls, gate_verify_03_m0_expected_outputs,
    gate_verify_03_m0_pinned_inputs, gate_verify_03_m0_roster_digest, hash_archive_file,
    hash_binary_file, m0_fa_build_spec, m0_frankensim_build_spec, parse_rch_dispatch_output,
    record_pinned_binary_build, record_unpinned_component, rerun_gate_verify_03_m0_v1,
    resolve_source_pin, verify_m0_stack_use_record,
};
use fquarry_verify::plan_evidence::{
    EvidenceStatus, Posture, SourcePin, StackLockDecodeError, decode_stack_lock_toml,
};
use fquarry_wire::canonical::to_jcs_bytes;

fn usage() -> ExitCode {
    eprintln!(
        "usage: gate_verify_03_case [--cut <cut>] <meta | check-lock --lock <path> | resolve --component <name> --commit <40-hex> [--repo <dir>] [--archive <path>] | evaluate-binary ... | parse-rch-log --log <path> | negative-controls | rerun>"
    );
    ExitCode::from(2)
}

fn parse_posture(s: &str) -> Option<Posture> {
    match s {
        "Worker" | "worker" => Some(Posture::Worker),
        "Oracle" | "oracle" => Some(Posture::Oracle),
        "Consume" | "consume" => Some(Posture::Consume),
        "Lift" | "lift" => Some(Posture::Lift),
        "Data" | "data" => Some(Posture::Data),
        "Pattern" | "pattern" => Some(Posture::Pattern),
        _ => None,
    }
}

fn parse_runner_kind(s: &str) -> Option<RunnerKind> {
    match s {
        "RchWorker" | "rch_worker" => Some(RunnerKind::RchWorker),
        "DsrHost" | "dsr_host" => Some(RunnerKind::DsrHost),
        _ => None,
    }
}

fn spec_for_component(
    component: &str,
    posture: Posture,
    commit: &str,
    locator: Option<&str>,
    target: &str,
    features: Vec<String>,
) -> PinnedBuildSpec {
    let mut base = match component {
        "franken_accounting" => m0_fa_build_spec(),
        "FrankenSim" => m0_frankensim_build_spec(),
        _ => {
            let roster_json = serde_json::json!({
                "component": component,
                "commit": commit,
                "posture": posture,
            });
            PinnedBuildSpec {
                component: component.to_owned(),
                posture,
                locator: locator.unwrap_or("local-unpushed://component").to_owned(),
                commit: commit.to_owned(),
                target_triple: target.to_owned(),
                toolchain: "stable".to_owned(),
                features: vec!["default".to_owned()],
                control_roster_digest: blake3_wire_digest(
                    &to_jcs_bytes(&roster_json, VERIFY_BUDGET).expect("spec jcs"),
                ),
            }
        }
    };
    base.posture = posture;
    base.commit = commit.to_owned();
    base.target_triple = target.to_owned();
    if let Some(loc) = locator {
        base.locator = loc.to_owned();
    }
    if !features.is_empty() {
        base.features = features;
    }
    base
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cut = GATE_VERIFY_03_M0_CUT.to_string();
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
    let rest = &args[i + 1..];

    match cmd {
        "meta" => {
            let roster_digest = gate_verify_03_m0_roster_digest();
            let pinned_inputs = gate_verify_03_m0_pinned_inputs();
            let expected_outputs = match gate_verify_03_m0_expected_outputs(&cut) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("failed to compute expected outputs for `{cut}`: {e:?}");
                    return ExitCode::from(8);
                }
            };
            let neg = evaluate_negative_controls();
            let out = serde_json::json!({
                "gate_id": GATE_VERIFY_03_ID,
                "roster_id": GATE_VERIFY_03_M0_ROSTER_ID,
                "cut": cut,
                "fa_pin_commit": FA_PIN_COMMIT,
                "frankensim_pin_commit": FRANKENSIM_PIN_COMMIT,
                "registered_entrypoint": RegisteredEntryPoint::BuiltinGateVerify03M0V1,
                "roster_digest": roster_digest.as_str(),
                "negative_controls_digest": neg.output_digest.as_str(),
                "pinned_inputs": pinned_inputs,
                "expected_outputs": expected_outputs,
            });
            println!("{out}");
            ExitCode::from(0)
        }
        "check-lock" => {
            let mut lock_path: Option<PathBuf> = None;
            let mut j = 0usize;
            while j < rest.len() {
                match rest[j].as_str() {
                    "--lock" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        lock_path = Some(PathBuf::from(v));
                        j += 2;
                    }
                    _ => return usage(),
                }
            }
            let Some(path) = lock_path else {
                return usage();
            };
            let (lock_digest, lock_bytes) = match hash_binary_file(&path) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("lock hash failed: {}", e.message);
                    return ExitCode::from(e.exit_code);
                }
            };
            let lock_text = match fs::read_to_string(&path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("cannot read lock `{}`: {e}", path.display());
                    return ExitCode::from(5);
                }
            };
            let doc = match decode_stack_lock_toml(&lock_text) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("lock decode failed: {e}");
                    return ExitCode::from(8);
                }
            };
            for rec in &doc.records {
                if let Err(refusal) = verify_m0_stack_use_record(rec) {
                    eprintln!("invalid M0 StackUseRecord: {}", refusal.message);
                    return ExitCode::from(refusal.exit_code);
                }
            }
            // Mutated 5th-variant negative control on the real lock bytes in memory (never touches disk).
            let mutated = lock_text.replacen(
                "[records.pin.evidence_status.NotReproducedHere]",
                "[records.pin.evidence_status.UnregisteredFifthVariant]",
                1,
            );
            let fifth_variant_rejected = matches!(
                decode_stack_lock_toml(&mutated),
                Err(StackLockDecodeError::UnknownEvidenceStatusVariant(ref v))
                    if v == "UnregisteredFifthVariant"
            );
            let out = serde_json::json!({
                "lock_path": path.display().to_string(),
                "lock_digest": lock_digest.as_str(),
                "lock_bytes": lock_bytes,
                "record_count": doc.records.len(),
                "fifth_variant_rejected": fifth_variant_rejected,
            });
            println!("{out}");
            if fifth_variant_rejected && !doc.records.is_empty() {
                ExitCode::from(0)
            } else {
                ExitCode::from(8)
            }
        }
        "resolve" => {
            let mut component: Option<String> = None;
            let mut commit: Option<String> = None;
            let mut repo: Option<PathBuf> = None;
            let mut archive: Option<PathBuf> = None;
            let mut j = 0usize;
            while j < rest.len() {
                match rest[j].as_str() {
                    "--component" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        component = Some(v.clone());
                        j += 2;
                    }
                    "--commit" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        commit = Some(v.clone());
                        j += 2;
                    }
                    "--repo" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        repo = Some(PathBuf::from(v));
                        j += 2;
                    }
                    "--archive" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        archive = Some(PathBuf::from(v));
                        j += 2;
                    }
                    _ => return usage(),
                }
            }
            let (Some(comp), Some(comm)) = (component, commit) else {
                return usage();
            };
            let mut ctx = PinResolutionContext::default();
            let local_present = repo
                .as_deref()
                .is_some_and(|dir| ctx.probe_local_sibling_commit(dir, &comm));
            let mut archive_digest = None;
            if let Some(arch_path) = archive.as_deref()
                && let Ok((dig, _)) = hash_archive_file(arch_path)
            {
                let _ = ctx.register_archive_file(dig.clone(), arch_path);
                archive_digest = Some(dig);
            }
            let pin = SourcePin {
                locator: format!("local-unpushed://{comp}"),
                commit_or_version: comm.clone(),
                archive_bundle: archive_digest.clone(),
                evidence_status: if local_present || archive_digest.is_some() {
                    EvidenceStatus::CheckedAtPinnedSource {
                        pin: comm.clone(),
                        archive: archive_digest,
                    }
                } else {
                    EvidenceStatus::NotReproducedHere {
                        why: format!("commit `{comm}` not present on this host"),
                    }
                },
            };
            match resolve_source_pin(&pin, &ctx) {
                Ok(source) => {
                    let out = serde_json::json!({
                        "component": comp,
                        "commit": comm,
                        "resolved": true,
                        "source": source,
                        "evidence_status": "CheckedAtPinnedSource",
                    });
                    println!("{out}");
                    ExitCode::from(0)
                }
                Err(refusal) => {
                    let out = serde_json::json!({
                        "component": comp,
                        "commit": comm,
                        "resolved": false,
                        "evidence_status": "NotReproducedHere",
                        "refusal": refusal,
                    });
                    println!("{out}");
                    ExitCode::from(0)
                }
            }
        }
        "evaluate-binary" => {
            let mut component: Option<String> = None;
            let mut posture = Posture::Worker;
            let mut commit: Option<String> = None;
            let mut locator: Option<String> = None;
            let mut target = "x86_64-unknown-linux-gnu".to_owned();
            let mut runner_kind = RunnerKind::RchWorker;
            let mut runner_host = String::new();
            let mut features: Vec<String> = vec!["default".to_owned()];
            let mut observed_features: Option<Vec<String>> = None;
            let mut pinned_bin: Option<PathBuf> = None;
            let mut observed_bin: Option<PathBuf> = None;
            let mut archive: Option<PathBuf> = None;
            let mut runtime_witness_ok = true;
            let mut unbuilt_why = "no pinned binary built or supplied on this runner".to_owned();
            let mut j = 0usize;
            while j < rest.len() {
                match rest[j].as_str() {
                    "--component" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        component = Some(v.clone());
                        j += 2;
                    }
                    "--posture" => {
                        let Some(v) = rest.get(j + 1).and_then(|s| parse_posture(s)) else {
                            return usage();
                        };
                        posture = v;
                        j += 2;
                    }
                    "--commit" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        commit = Some(v.clone());
                        j += 2;
                    }
                    "--locator" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        locator = Some(v.clone());
                        j += 2;
                    }
                    "--target" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        target = v.clone();
                        j += 2;
                    }
                    "--runner-kind" => {
                        let Some(v) = rest.get(j + 1).and_then(|s| parse_runner_kind(s)) else {
                            return usage();
                        };
                        runner_kind = v;
                        j += 2;
                    }
                    "--runner-host" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        runner_host = v.clone();
                        j += 2;
                    }
                    "--features" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        features = v
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(ToOwned::to_owned)
                            .collect();
                        j += 2;
                    }
                    "--observed-features" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        observed_features = Some(
                            v.split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                                .collect(),
                        );
                        j += 2;
                    }
                    "--pinned-bin" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        pinned_bin = Some(PathBuf::from(v));
                        j += 2;
                    }
                    "--observed-bin" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        observed_bin = Some(PathBuf::from(v));
                        j += 2;
                    }
                    "--archive" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        archive = Some(PathBuf::from(v));
                        j += 2;
                    }
                    "--runtime-witness-ok" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        runtime_witness_ok = v == "true";
                        j += 2;
                    }
                    "--why" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        unbuilt_why = v.clone();
                        j += 2;
                    }
                    _ => return usage(),
                }
            }
            let (Some(comp), Some(comm)) = (component, commit) else {
                return usage();
            };
            let spec = spec_for_component(
                &comp,
                posture,
                &comm,
                locator.as_deref(),
                &target,
                features.clone(),
            );
            let obs_feats = observed_features.unwrap_or_else(|| features.clone());

            let (record, pinned_bytes): (_, Option<u64>) = if let Some(ref pbin) = pinned_bin {
                let resolution = if let Some(ref arch_path) = archive {
                    match hash_archive_file(arch_path) {
                        Ok((dig, _)) => PinResolutionSource::BundledArchive {
                            commit: comm.clone(),
                            archive_digest: dig,
                        },
                        Err(e) => {
                            let out = serde_json::json!({
                                "component": comp,
                                "commit": comm,
                                "eligibility": ConformanceEligibility::Refused { refusal: e.clone() },
                            });
                            println!("{out}");
                            return ExitCode::from(e.exit_code);
                        }
                    }
                } else {
                    PinResolutionSource::LocalSiblingCommit {
                        commit: comm.clone(),
                    }
                };
                match record_pinned_binary_build(
                    &spec,
                    &resolution,
                    pbin,
                    runner_kind,
                    &runner_host,
                ) {
                    Ok((rec, sz)) => (rec, Some(sz)),
                    Err(e) => {
                        let out = serde_json::json!({
                            "component": comp,
                            "commit": comm,
                            "eligibility": ConformanceEligibility::Refused { refusal: e.clone() },
                        });
                        println!("{out}");
                        return ExitCode::from(e.exit_code);
                    }
                }
            } else {
                (record_unpinned_component(&spec, unbuilt_why), None)
            };

            let effective_obs = observed_bin.as_deref().or(pinned_bin.as_deref());
            let (eligibility, obs_hash) = evaluate_live_binary_against_record(
                &record,
                effective_obs,
                &obs_feats,
                runtime_witness_ok,
            );
            let raw_elig_digest = blake3_wire_digest(
                &to_jcs_bytes(&eligibility, VERIFY_BUDGET).expect("eligibility jcs"),
            );
            let exit_code = match &eligibility {
                ConformanceEligibility::Eligible { .. } => 0,
                ConformanceEligibility::Ineligible { .. } => 8,
                ConformanceEligibility::Refused { refusal } => refusal.exit_code,
            };
            let out = serde_json::json!({
                "component": record.component,
                "commit": record.pin.commit_or_version,
                "target_triple": record.target_triple,
                "runner_host": record.runner_host,
                "evidence_status": record.pin.evidence_status.variant_name(),
                "pinned_binary_digest": record.binary_digest.as_str(),
                "pinned_binary_bytes": pinned_bytes,
                "observed_binary_digest": obs_hash.as_ref().map(|(d, _)| d.as_str()),
                "observed_binary_bytes": obs_hash.as_ref().map(|(_, n)| *n),
                "eligibility": eligibility,
                "output_digest": raw_elig_digest.as_str(),
                "exit_code": exit_code,
            });
            println!("{out}");
            ExitCode::from(exit_code)
        }
        "parse-rch-log" => {
            let mut log_path: Option<PathBuf> = None;
            let mut j = 0usize;
            while j < rest.len() {
                match rest[j].as_str() {
                    "--log" => {
                        let Some(v) = rest.get(j + 1) else {
                            return usage();
                        };
                        log_path = Some(PathBuf::from(v));
                        j += 2;
                    }
                    _ => return usage(),
                }
            }
            let Some(path) = log_path else {
                return usage();
            };
            let text = match fs::read_to_string(Path::new(&path)) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("cannot read rch log `{}`: {e}", path.display());
                    return ExitCode::from(5);
                }
            };
            let parsed = parse_rch_dispatch_output(&text);
            println!(
                "{}",
                serde_json::to_string(&parsed).expect("rch outcome json")
            );
            ExitCode::from(0)
        }
        "negative-controls" => {
            let roster_digest = gate_verify_03_m0_roster_digest();
            let report = evaluate_negative_controls();
            let bound = bind_cut_output_digest(&cut, "negative_controls", &report.output_digest)
                .expect("bound negative controls digest");
            let out = serde_json::json!({
                "case_id": "GATE-VERIFY-03-NEGATIVE-CONTROLS",
                "cut": cut,
                "all_passed": report.all_passed,
                "inputs_digest": roster_digest.as_str(),
                "raw_output_digest": report.output_digest.as_str(),
                "output_digest": bound.as_str(),
                "report": report,
            });
            println!("{out}");
            if report.all_passed {
                ExitCode::from(0)
            } else {
                ExitCode::from(8)
            }
        }
        "rerun" => {
            let inputs = gate_verify_03_m0_pinned_inputs();
            let argv = vec![
                "--mode".into(),
                "gate-verify-03-m0-v1".into(),
                "--cut".into(),
                cut,
            ];
            match rerun_gate_verify_03_m0_v1(&inputs, &argv) {
                Ok(outputs) => {
                    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET).expect("jcs outputs");
                    let digest = blake3_wire_digest(&jcs);
                    let out = serde_json::json!({
                        "gate_id": GATE_VERIFY_03_ID,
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
