#![forbid(unsafe_code)]
//! Prebuilt `BD-052` (`GATE-GEO-04` M0) exchange reader and signed-bundle emitter for
//! `tests/e2e/bd-052.sh`.
//!
//! Supports two modes:
//! 1. `read --exchange-dir <DIR> --case <P1|N1|N2|N3|N4>` — reads real compiled `FMT-GEO-1`
//!    exchange files from `<DIR>` via `fquarry_wire::exchange::geo::{geo_show, geo_explain,
//!    geo_verify}`, prints canonical JSON with real digests, `producer_pin`, `lane_states`,
//!    `refusal`, and `next_actions`, and exits with the true domain exit code (`0`, `3`, `4`, `8`).
//! 2. `emit-bundles --out-dir <DIR> --trust-out <FILE> --host <HOST> --verify-bin <BIN>
//!    [--two-user]` — emits Ed25519-signed `positive.json` + 5 mutated `VerifyBundle` files
//!    (`omit`, `reorder`, `duplicate`, `altered_expected`, `poisoned_input`) and `TrustRoot`
//!    bound to `RegisteredEntryPoint::BuiltinGateGeo04M0V1` for live `fquarry-verify bundle --trust`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BundleSignature, CleanBuildManifest, FixtureProvenance, GateId, IndependenceClaim, OracleRef,
    PinSet, PinnedComponent, PinnedInput, PrincipalId, RunnerKind, RunnerReceipt, StorageRef,
    ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest, compute_step_log_head,
};
use fquarry_verify::gates::trust_root::{
    RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey,
    TypedArgRule,
};
use fquarry_verify::gates::verdict::{EvidenceSupportLevel, OperatingCharacteristic};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::geo_m0::{
    GATE_GEO_04_ID, GATE_GEO_04_M0_CUT, GATE_GEO_04_ROSTER_ID, GATE_GEO_04_ROSTER_INPUT_NAME,
    gate_geo_04_m0_roster_digest, read_case_from_exchange_dir, rerun_gate_geo_04_m0_v1,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode as WireExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WorldRef};
use serde_json::{Value, json};

const DOMAIN_STEPS: &[(&str, &str)] = &[
    ("compile-case", "Replay"),
    ("read-p1", "Replay"),
    ("read-n1-wrong-datum", "Replay"),
    ("read-n2-reversed-direction", "Replay"),
    ("read-n3-wrong-purpose", "Replay"),
    ("read-n4-stale-restriction", "Replay"),
];

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn jcs_digest<T: serde::Serialize>(val: &T) -> WireDigest {
    let bytes = to_jcs_bytes(val, VERIFY_BUDGET).expect("jcs encode");
    blake3_wire_digest(&bytes)
}

fn hash_file_on_disk(path: &Path) -> Result<WireDigest, String> {
    let bytes = fs::read(path).map_err(|e| format!("read `{}`: {e}", path.display()))?;
    Ok(blake3_wire_digest(&bytes))
}

fn emit_signed_bundles(
    out_dir: &Path,
    trust_out: &Path,
    actual_host: &str,
    verify_bin: &Path,
    two_user: bool,
) -> Result<Value, String> {
    let prod_sk = SigningKey::from_bytes(&[0x52u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x63u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let verify_bin_digest = hash_file_on_disk(verify_bin)?;
    let base_inputs = vec![PinnedInput {
        name: GATE_GEO_04_ROSTER_INPUT_NAME.into(),
        digest: gate_geo_04_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let base_argv = vec![
        "--mode".to_owned(),
        "gate-geo-04-m0-v1".to_owned(),
        "--cut".to_owned(),
        GATE_GEO_04_M0_CUT.to_owned(),
    ];
    let expected_outputs = rerun_gate_geo_04_m0_v1(&base_inputs, &base_argv)
        .map_err(|e| format!("canonical GATE-GEO-04 rerun failed: {e:?}"))?;

    let bundle_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".into(),
        roster_id: GATE_GEO_04_ROSTER_ID.into(),
        steps: DOMAIN_STEPS
            .iter()
            .map(|(s, _)| VerifierDeclaredStep {
                step: (*s).into(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".into()],
            })
            .collect(),
    };
    let roster_digest =
        compute_roster_digest(&bundle_roster, VERIFY_BUDGET).map_err(|e| e.to_string())?;
    let expected_steps: Vec<ExpectedStep> = DOMAIN_STEPS
        .iter()
        .map(|(s, _)| ExpectedStep {
            step: (*s).into(),
            expected_cut: GATE_GEO_04_M0_CUT.into(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: Some(WireExitCode::Ok),
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".into(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd052-e2e-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".into(), "never".into())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: actual_host.into(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = jcs_digest(&manifest);
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: actual_host.into(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = jcs_digest(&json!({
        "host": actual_host,
        "kind": "RchWorker",
        "toolchain": toolchain,
    }));

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_GEO_04_ID).unwrap(),
        scope: "bd-052-gate-geo-04-m0".into(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: blake3_wire_digest(b"gate-geo-04-mutated-controls-v1"),
        },
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateGeo04M0V1,
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".into(),
                allowed_values: vec!["gate-geo-04-m0-v1".into()],
            },
            TypedArgRule {
                flag: "--cut".into(),
                allowed_values: vec![GATE_GEO_04_M0_CUT.into()],
            },
        ],
        comparison_rule: ComparisonRule::ExactDigest,
        expected_outputs: expected_outputs.clone(),
        expected_roster: bundle_roster,
        expected_steps,
        terminal_position: ExactU128(DOMAIN_STEPS.len() as u128),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        allowed_oracles: vec![OracleRef("fquarry-oracles-geo-m0-epsg2276-v1".into())],
        allowed_observations: Vec::new(),
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec![actual_host.into()],
        runner_digest: runner_id_digest,
    };
    let stage_digest = stage.compute_stage_digest().map_err(|e| e.to_string())?;
    stage.registered_stage = stage_digest.clone();

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.into(),
        trust_root_id: "bd-052-e2e-trust-root".into(),
        verifier_principal: PrincipalId::new("fquarry-verifier-geo-e2e").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-geo-e2e").unwrap(),
            key_id: "prod-geo-e2e-1".into(),
            algorithm: "ed25519".into(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-geo-e2e").unwrap(),
            key_id: "wit-geo-e2e-1".into(),
            algorithm: "ed25519".into(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };
    fs::write(
        trust_out,
        to_jcs_bytes(&trust_root, VERIFY_BUDGET).map_err(|e| e.message)?,
    )
    .map_err(|e| e.to_string())?;

    let build_one = |step_names: &[&str],
                     custom_inputs: Option<Vec<PinnedInput>>,
                     custom_outputs: Option<Vec<fquarry_verify::gates::bundle::OutputDigest>>|
     -> Result<VerifyBundle, String> {
        let inps = custom_inputs.unwrap_or_else(|| base_inputs.clone());
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs.clone());
        let run_id = "bd-052-e2e-verify-run".to_owned();
        let mut prev = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET)
            .map_err(|e| e.to_string())?;
        let mut steps = Vec::with_capacity(step_names.len());
        for (seq, name) in step_names.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert("cut".into(), Value::String(GATE_GEO_04_M0_CUT.into()));
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: (*name).into(),
                world: WorldRef::Replay,
                command: format!("gate_geo_04_case {name}"),
                argv_digest: blake3_wire_digest(name.as_bytes()),
                exit_code: WireExitCode::Ok,
                refusal_code: None,
                duration_ms: ExactU128(1),
                output_digests: BTreeMap::new(),
                detail,
                seq: ExactU128(seq as u128),
                prev: prev.clone(),
            };
            prev = jcs_digest(&rec);
            steps.push(rec);
        }
        let step_log_head =
            compute_step_log_head(&steps, VERIFY_BUDGET).map_err(|e| e.to_string())?;
        let inps_d = jcs_digest(&inps);
        let mut witness = CoverageWitness {
            schema: COVERAGE_WITNESS_SCHEMA_V2.into(),
            expected_roster_digest: roster_digest.clone(),
            window_start: PosixNanos(1_700_000_000_000_000_000),
            window_end: PosixNanos(1_700_000_060_000_000_000),
            observed_at: PosixNanos(1_700_000_030_000_000_000),
            terminal_position: ExactU128(DOMAIN_STEPS.len() as u128),
            information_target: ExactU128(DOMAIN_STEPS.len() as u128),
            information_observed: ExactU128(DOMAIN_STEPS.len() as u128),
            witness_principal: PrincipalId::new("fquarry-witness-geo-e2e").unwrap(),
            pending_needs: Vec::new(),
            run_id,
            step_log_head,
            bundle_content_digest: blake3_wire_digest(b"placeholder"),
            signature: BundleSignature {
                algorithm: "ed25519".into(),
                key_id: "wit-geo-e2e-1".into(),
                signature_hex: "0".repeat(128),
            },
        };
        let mut bundle = VerifyBundle {
            schema: "fquarry.verify_bundle.v1".into(),
            bundle_id: blake3_wire_digest(b"placeholder"),
            gate: GateId::new(GATE_GEO_04_ID).unwrap(),
            registered_stage: stage_digest.clone(),
            coverage_witness: blake3_wire_digest(b"placeholder"),
            witness_payload: witness.clone(),
            pins: PinSet {
                toolchain: toolchain.clone(),
                components: vec![PinnedComponent {
                    name: "fquarry-verify".into(),
                    commit: "7ab53f6000000000000000000000000000000000".into(),
                    binary_digest: Some(verify_bin_digest.clone()),
                }],
                unpinned: false,
            },
            inputs: inps,
            steps,
            outputs: outs,
            producer: PrincipalId::new("fquarry-producer-geo-e2e").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-geo-e2e").unwrap(),
                    storage: StorageRef("file:///spool/bd-052.json".into()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inps_d,
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("fquarry-oracles-geo-m0-epsg2276-v1".into()),
                    derivation: gate_geo_04_m0_roster_digest(),
                },
            ],
            runner: runner_receipt.clone(),
            clean_build_manifest: Some(manifest.clone()),
            declared_support: if two_user {
                EvidenceSupportLevel::ExternalDeterministicControl
            } else {
                EvidenceSupportLevel::LocalDeterministicControl
            },
            argv: base_argv.clone(),
            signature: BundleSignature {
                algorithm: "ed25519".into(),
                key_id: "prod-geo-e2e-1".into(),
                signature_hex: "0".repeat(128),
            },
        };
        witness.bundle_content_digest =
            bundle.compute_content_digest().map_err(|e| e.to_string())?;
        let wit_pre = witness.signing_preimage().map_err(|e| e.to_string())?;
        witness.signature.signature_hex = hex_encode(&wit_sk.sign(&wit_pre).to_bytes());
        bundle.coverage_witness = witness.digest().map_err(|e| e.to_string())?;
        bundle.witness_payload = witness;
        bundle.bundle_id = bundle.compute_bundle_id().map_err(|e| e.to_string())?;
        let b_pre = bundle.signing_preimage().map_err(|e| e.to_string())?;
        bundle.signature.signature_hex = hex_encode(&prod_sk.sign(&b_pre).to_bytes());
        Ok(bundle)
    };

    let all_names: Vec<&str> = DOMAIN_STEPS.iter().map(|(s, _)| *s).collect();
    let omit_names = &all_names[..all_names.len() - 1];
    let mut reorder_names = all_names.clone();
    reorder_names.swap(1, 2);
    let mut dup_names = all_names.clone();
    dup_names.push(*all_names.last().unwrap());

    let mut bad_outs = expected_outputs.clone();
    bad_outs[0].digest = blake3_wire_digest(b"tampered-geo-expected-output");
    let mut poisoned_inps = base_inputs.clone();
    poisoned_inps.push(PinnedInput {
        name: "poisoned_extra_geo_input".into(),
        digest: blake3_wire_digest(b"poison"),
        provenance: FixtureProvenance::SealedGenerated,
    });

    let pos = build_one(&all_names, None, None)?;
    let omitted = build_one(omit_names, None, None)?;
    let reordered = build_one(&reorder_names, None, None)?;
    let duplicated = build_one(&dup_names, None, None)?;
    let altered = build_one(&all_names, None, Some(bad_outs))?;
    let poisoned = build_one(&all_names, Some(poisoned_inps), None)?;

    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    for (fname, b) in [
        ("positive.json", &pos),
        ("mutated_omit.json", &omitted),
        ("mutated_reorder.json", &reordered),
        ("mutated_duplicate.json", &duplicated),
        ("mutated_altered_expected.json", &altered),
        ("mutated_poisoned_input.json", &poisoned),
    ] {
        let jcs = to_jcs_bytes(b, VERIFY_BUDGET).map_err(|e| e.message)?;
        fs::write(out_dir.join(fname), jcs).map_err(|e| e.to_string())?;
    }

    Ok(json!({
        "stage_digest": stage_digest.as_str(),
        "verify_bin_digest": verify_bin_digest.as_str(),
        "positive_bundle_id": pos.bundle_id.as_str(),
        "mutated_omit_id": omitted.bundle_id.as_str(),
        "mutated_altered_id": altered.bundle_id.as_str(),
        "mutated_poisoned_id": poisoned.bundle_id.as_str(),
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: gate_geo_04_case <read --exchange-dir DIR --case P1|N1..N4 | emit-bundles --out-dir DIR --trust-out FILE --host HOST --verify-bin BIN [--two-user]>"
        );
        return ExitCode::from(2);
    };

    match cmd {
        "read" => {
            let mut exchange_dir: Option<PathBuf> = None;
            let mut case_id: Option<String> = None;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--exchange-dir" => {
                        exchange_dir = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--case" => {
                        case_id = args.get(i + 1).cloned();
                        i += 2;
                    }
                    other => {
                        eprintln!("unknown flag `{other}`");
                        return ExitCode::from(2);
                    }
                }
            }
            let (Some(dir), Some(cid)) = (exchange_dir, case_id) else {
                eprintln!("read requires --exchange-dir <DIR> --case <P1|N1|N2|N3|N4>");
                return ExitCode::from(2);
            };
            match read_case_from_exchange_dir(&dir, &cid) {
                Ok(out) => {
                    let jcs = to_jcs_bytes(&out, VERIFY_BUDGET).expect("read output jcs");
                    println!("{}", String::from_utf8(jcs).expect("utf8"));
                    ExitCode::from(out.exit_code)
                }
                Err(msg) => {
                    eprintln!("read failed: {msg}");
                    ExitCode::from(8)
                }
            }
        }
        "emit-bundles" => {
            let mut out_dir: Option<PathBuf> = None;
            let mut trust_out: Option<PathBuf> = None;
            let mut host: Option<String> = None;
            let mut verify_bin: Option<PathBuf> = None;
            let mut two_user = false;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--out-dir" => {
                        out_dir = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--trust-out" => {
                        trust_out = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--host" => {
                        host = args.get(i + 1).cloned();
                        i += 2;
                    }
                    "--verify-bin" => {
                        verify_bin = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--two-user" => {
                        two_user = true;
                        i += 1;
                    }
                    other => {
                        eprintln!("unknown flag `{other}`");
                        return ExitCode::from(2);
                    }
                }
            }
            let (Some(out_dir), Some(trust_out), Some(host), Some(verify_bin)) =
                (out_dir, trust_out, host, verify_bin)
            else {
                eprintln!("emit-bundles requires --out-dir --trust-out --host --verify-bin");
                return ExitCode::from(2);
            };
            match emit_signed_bundles(&out_dir, &trust_out, &host, &verify_bin, two_user) {
                Ok(val) => {
                    println!("{val}");
                    ExitCode::SUCCESS
                }
                Err(msg) => {
                    eprintln!("{msg}");
                    ExitCode::from(8)
                }
            }
        }
        other => {
            eprintln!("unknown subcommand `{other}`");
            ExitCode::from(2)
        }
    }
}
