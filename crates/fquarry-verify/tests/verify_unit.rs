//! Unit tests and planted-negative regression suite for `fquarry-verify`
//! (BD-013 AC 3, AC 4, AC 6, AC 7, AC 10, AC 11, and CalmPanther review #40740 findings 1-14).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BUNDLE_SCHEMA_V1, BundleSignature, CleanBuildManifest, FixtureProvenance, GateId,
    IndependenceClaim, ObservationRef, OracleRef, OutputDigest, PathDigest, PinSet,
    PinnedComponent, PinnedInput, PrincipalId, RunnerKind, RunnerReceipt, StorageRef,
    ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, StepLogFailureKind, VERIFIER_STEP_ROSTER_SCHEMA_V1, VerifierDeclaredStep,
    VerifierStepRecord, VerifierStepRoster, compute_genesis_prev, compute_roster_digest,
    parse_jsonl_records, verify_step_log_and_roster,
};
use fquarry_verify::gates::trust_root::{
    ExternalProvenanceRef, RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1,
    TrustRoot, TrustRootLoadError, TrustedPrincipalKey, TypedArgRule, load_trust_root,
};
use fquarry_verify::gates::verdict::{
    DecodedGateVerdict, DecodedVerificationReport, EvidenceSupportLevel, FQUARRY_REF_233,
    FQUARRY_REF_492, GateVerdict, Ineligibility, OperatingCharacteristic, VerificationReport,
    VerificationScopeLabel, VerifyFailure, build_operational_error_envelope,
    build_verdict_envelope,
};
use fquarry_verify::gates::verify::{
    VerifyContext, VerifyError, verify_bundle, verify_bundle_file,
};
use fquarry_verify::known_answers::{
    TOY_GATE_CUT, TOY_GATE_ID, TOY_GATE_INPUT_BYTES, TOY_GATE_ROSTER_ID, TOY_GATE_STEPS,
    TOY_STEP_01_OUTPUT_BYTES, TOY_STEP_02_OUTPUT_BYTES, TOY_STEP_03_OUTPUT_BYTES,
    blake3_wire_digest,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::{
    ComparisonRule, check_required_independence, validate_independence_claims,
};
use fquarry_verify::scores::{DeterminismClass, validate_operating_characteristic};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{ExitCode, Status, decode_envelope_strict};
use fquarry_wire::exact::{ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::noclaim::{NoClaimFlags, check_l14_flag_literals};
use fquarry_wire::{WireDigest, WorldRef};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct ToyFixtureInput {
    name: String,
    provenance: FixtureProvenance,
    digest: WireDigest,
}

#[derive(Deserialize)]
struct ToyKnownAnswers {
    gate_id: String,
    roster_id: String,
    cut: String,
    run_id: String,
    input: ToyFixtureInput,
    expected_outputs: Vec<OutputDigest>,
    roster_digest: WireDigest,
    genesis_prev_toy_run_001: WireDigest,
    pinned_inputs_vec_digest: WireDigest,
    mutated_controls_digest: WireDigest,
    oracle_derivation_digest: WireDigest,
}

fn load_known_answers() -> ToyKnownAnswers {
    let raw = include_str!("fixtures/toy_gate_known_answers.json");
    serde_json::from_str(raw).expect("valid toy_gate_known_answers.json fixture")
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Test-only producer signing helper (production `fquarry-verify` is verify-only).
fn sign_test_bundle(bundle: &mut VerifyBundle, signing_key: &SigningKey, key_id: &str) {
    bundle.bundle_id = bundle.compute_bundle_id().expect("compute bundle_id");
    let preimage = bundle.signing_preimage().expect("signing preimage");
    let sig = signing_key.sign(&preimage);
    bundle.signature = BundleSignature {
        algorithm: "ed25519".to_string(),
        key_id: key_id.to_string(),
        signature_hex: hex_lower(&sig.to_bytes()),
    };
}

/// Test-only independent witness signing helper.
fn sign_test_witness(witness: &mut CoverageWitness, witness_sk: &SigningKey, key_id: &str) {
    let preimage = witness
        .signing_preimage()
        .expect("witness signing preimage");
    let sig = witness_sk.sign(&preimage);
    witness.signature = BundleSignature {
        algorithm: "ed25519".to_string(),
        key_id: key_id.to_string(),
        signature_hex: hex_lower(&sig.to_bytes()),
    };
}

/// Test-only B2 content binding: the witness attests the finished bundle content, then the
/// bundle commits to the re-signed witness. Call before `sign_test_bundle`.
fn bind_test_witness(bundle: &mut VerifyBundle, witness_sk: &SigningKey, key_id: &str) {
    bundle.witness_payload.bundle_content_digest = bundle
        .compute_content_digest()
        .expect("bundle content digest");
    sign_test_witness(&mut bundle.witness_payload, witness_sk, key_id);
    bundle.coverage_witness = bundle.witness_payload.digest().expect("witness digest");
}

/// Test-only external authority trust-root signing helper.
fn sign_test_trust_root(trust_root: &mut TrustRoot, authority_sk: &SigningKey, key_id: &str) {
    if let Some(ref mut ext) = trust_root.external_provenance {
        ext.root_signature = None;
    }
    let preimage = trust_root
        .external_provenance_signing_preimage()
        .expect("trust root preimage");
    let sig = authority_sk.sign(&preimage);
    if let Some(ref mut ext) = trust_root.external_provenance {
        ext.root_signature = Some(BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: key_id.to_string(),
            signature_hex: hex_lower(&sig.to_bytes()),
        });
    }
}

fn toy_roster() -> VerifierStepRoster {
    VerifierStepRoster::new(
        TOY_GATE_ROSTER_ID,
        TOY_GATE_STEPS
            .iter()
            .map(|&name| VerifierDeclaredStep {
                step: name.to_string(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    )
    .expect("valid toy roster")
}

struct UnitFixture {
    trust_root: TrustRoot,
    bundle: VerifyBundle,
    producer_sk: SigningKey,
    witness_sk: SigningKey,
    authority_sk: SigningKey,
}

fn build_valid_fixture(with_external_provenance: bool) -> UnitFixture {
    let ka = load_known_answers();
    let producer_sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x24u8; 32]);
    let authority_sk = SigningKey::from_bytes(&[0x88u8; 32]);
    let producer_pk_hex = hex_lower(&producer_sk.verifying_key().to_bytes());
    let witness_pk_hex = hex_lower(&witness_sk.verifying_key().to_bytes());
    let producer_id = PrincipalId::new("fquarry-producer-local").expect("producer principal");
    let verifier_id = PrincipalId::new("fquarry-verifier-local").expect("verifier principal");
    let witness_id = PrincipalId::new("witness-clock-01").expect("witness principal");

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"clean-source-tree-v1"),
        generated_sources: vec![],
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "rch-worker-01.local".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "rch-worker-01.local".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner digest");

    let roster = toy_roster();
    let expected_steps: Vec<ExpectedStep> = TOY_GATE_STEPS
        .iter()
        .map(|&step| ExpectedStep {
            step: step.to_string(),
            expected_cut: TOY_GATE_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(TOY_GATE_ID).expect("gate id"),
        scope: "bd-013-toy-gate".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: ka.roster_digest.clone(),
            mutated_controls: ka.mutated_controls_digest.clone(),
        },
        expected_roster: roster.clone(),
        expected_steps,
        terminal_position: ExactU128(3),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["rch-worker-01.local".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![TOY_GATE_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("b3sum-1.8.7-cli".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinToyGateV1,
        expected_outputs: ka.expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
    };
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");

    let mut trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.to_string(),
        trust_root_id: "trust-root-bd013-unit".to_string(),
        verifier_principal: verifier_id,
        external_provenance: if with_external_provenance {
            Some(ExternalProvenanceRef {
                authority: "owner-offline-root".to_string(),
                key_ceremony_digest: blake3_wire_digest(b"ceremony-v1"),
                issued_at_utc: "2026-11-30T00:00:00Z".to_string(),
                root_signature: None,
            })
        } else {
            None
        },
        trusted_principals: vec![TrustedPrincipalKey {
            principal: producer_id.clone(),
            key_id: "producer-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: producer_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: witness_id.clone(),
            key_id: "witness-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: witness_pk_hex,
        }],
        stages: vec![stage.clone()],
    };
    if with_external_provenance {
        sign_test_trust_root(&mut trust_root, &authority_sk, "authority-key-1");
    }
    trust_root.validate().expect("valid trust root");

    let mut steps = Vec::new();
    let mut prev = ka.genesis_prev_toy_run_001.clone();
    for (idx, &step_name) in TOY_GATE_STEPS.iter().enumerate() {
        let mut detail = BTreeMap::new();
        detail.insert("cut".to_string(), Value::String(TOY_GATE_CUT.to_string()));
        let mut output_digests = BTreeMap::new();
        output_digests.insert(
            ka.expected_outputs[idx].name.clone(),
            ka.expected_outputs[idx].digest.clone(),
        );
        let rec = VerifierStepRecord {
            run_id: ka.run_id.clone(),
            step: step_name.to_string(),
            world: WorldRef::Replay,
            command: format!("toy-gate-v1 --step {step_name}"),
            argv_digest: blake3_wire_digest(step_name.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(1),
            output_digests,
            detail,
            seq: ExactU128(idx as u128),
            prev,
        };
        let rec_jcs = rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("step jcs");
        prev = blake3_wire_digest(&rec_jcs);
        steps.push(rec);
    }

    let mut witness = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: ka.roster_digest.clone(),
        window_start: PosixNanos(1_700_000_000_000_000_000),
        window_end: PosixNanos(1_700_000_060_000_000_000),
        observed_at: PosixNanos(1_700_000_030_000_000_000),
        terminal_position: ExactU128(3),
        information_target: ExactU128(3),
        information_observed: ExactU128(3),
        witness_principal: witness_id,
        pending_needs: vec![],
        run_id: ka.run_id.clone(),
        step_log_head: prev,
        // Placeholder: `bind_test_witness` sets the real content digest once the bundle exists.
        bundle_content_digest: blake3_wire_digest(b"content-binding-placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "witness-key-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    sign_test_witness(&mut witness, &witness_sk, "witness-key-1");
    let witness_digest = witness.digest().expect("witness digest");

    let mut bundle = VerifyBundle {
        schema: BUNDLE_SCHEMA_V1.to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(TOY_GATE_ID).expect("gate"),
        registered_stage: stage.registered_stage.clone(),
        coverage_witness: witness_digest,
        witness_payload: witness,
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "0123456789abcdef0123456789abcdef01234567".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify-bin")),
            }],
            unpinned: false,
        },
        inputs: vec![PinnedInput {
            name: ka.input.name.clone(),
            digest: ka.input.digest.clone(),
            provenance: ka.input.provenance,
        }],
        steps,
        outputs: ka.expected_outputs.clone(),
        producer: producer_id.clone(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: producer_id,
                storage: StorageRef("file:///var/fquarry/producer-spool/bundle.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: ka.pinned_inputs_vec_digest.clone(),
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("b3sum-1.8.7-cli".to_string()),
                derivation: ka.oracle_derivation_digest.clone(),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::ExternalDeterministicControl,
        argv: vec![
            "--mode".to_string(),
            "deterministic".to_string(),
            "--cut".to_string(),
            TOY_GATE_CUT.to_string(),
        ],
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "producer-key-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    bind_test_witness(&mut bundle, &witness_sk, "witness-key-1");
    sign_test_bundle(&mut bundle, &producer_sk, "producer-key-1");

    UnitFixture {
        trust_root,
        bundle,
        producer_sk,
        witness_sk,
        authority_sk,
    }
}

#[test]
fn independent_b3sum_known_answers_match_canonical_hashes() {
    let ka = load_known_answers();
    assert_eq!(ka.gate_id, TOY_GATE_ID);
    assert_eq!(ka.roster_id, TOY_GATE_ROSTER_ID);
    assert_eq!(ka.cut, TOY_GATE_CUT);
    assert_eq!(blake3_wire_digest(TOY_GATE_INPUT_BYTES), ka.input.digest);
    assert_eq!(
        blake3_wire_digest(TOY_STEP_01_OUTPUT_BYTES),
        ka.expected_outputs[0].digest
    );
    assert_eq!(
        blake3_wire_digest(TOY_STEP_02_OUTPUT_BYTES),
        ka.expected_outputs[1].digest
    );
    assert_eq!(
        blake3_wire_digest(TOY_STEP_03_OUTPUT_BYTES),
        ka.expected_outputs[2].digest
    );

    let roster = toy_roster();
    assert_eq!(roster.schema, VERIFIER_STEP_ROSTER_SCHEMA_V1);
    let computed_roster = compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest");
    assert_eq!(computed_roster, ka.roster_digest);

    let computed_genesis =
        compute_genesis_prev(&ka.run_id, &ka.roster_digest, VERIFY_BUDGET).expect("genesis");
    assert_eq!(computed_genesis, ka.genesis_prev_toy_run_001);
}

#[test]
fn canonical_round_trip_and_bundle_id_exclusion_ac3() {
    let mut fix = build_valid_fixture(true);
    let encoded = fix
        .bundle
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("encode bundle");
    let decoded = VerifyBundle::decode_strict(&encoded, VERIFY_BUDGET).expect("decode bundle");
    assert_eq!(decoded, fix.bundle);

    // bundle_id excludes bundle_id itself and signature.
    let id_before = fix.bundle.compute_bundle_id().expect("id before");
    assert_eq!(id_before, fix.bundle.bundle_id);
    fix.bundle.signature.signature_hex = "f".repeat(128);
    fix.bundle.signature.key_id = "mutated-key".to_string();
    fix.bundle.bundle_id = blake3_wire_digest(b"different-placeholder");
    let id_after_sig_change = fix.bundle.compute_bundle_id().expect("id after sig change");
    assert_eq!(id_after_sig_change, id_before);

    // Changing any payload field changes bundle_id.
    fix.bundle.argv.push("--extra".to_string());
    let id_after_payload_change = fix
        .bundle
        .compute_bundle_id()
        .expect("id after payload change");
    assert_ne!(id_after_payload_change, id_before);

    // Non-object top-level JSON (positional array) rejected.
    assert!(VerifyBundle::decode_strict(b"[]", VERIFY_BUDGET).is_err());

    // PrincipalId & GateId reject whitespace, control chars, and empty strings on JSON decode (Finding #14d).
    for bad in ["\"\"", "\"alice\\n\"", "\"alice bob\"", "\"\\t\""] {
        assert!(serde_json::from_str::<PrincipalId>(bad).is_err());
        assert!(serde_json::from_str::<GateId>(bad).is_err());
    }

    // OperatingCharacteristic Statistical exact power separation (INV-VERIFY-3).
    let oc_stat = OperatingCharacteristic::Statistical {
        registered_design: blake3_wire_digest(b"design-1"),
        p_pass_at_good: ExactRatio::new_canonical(9, 10).expect("9/10"),
        p_pass_at_bad: ExactRatio::new_canonical(1, 20).expect("1/20"),
        power_calculation: PathDigest {
            path: "scripts/power_calc.py".to_string(),
            digest: blake3_wire_digest(b"power-script"),
        },
    };
    let oc_jcs = to_jcs_bytes(&oc_stat, VERIFY_BUDGET).expect("oc jcs");
    let (oc_back, _): (OperatingCharacteristic, _) =
        from_strict_json(&oc_jcs, VERIFY_BUDGET).expect("oc decode");
    assert_eq!(oc_back, oc_stat);
    assert!(validate_operating_characteristic(&oc_stat).is_ok());

    let oc_bad = OperatingCharacteristic::Statistical {
        registered_design: blake3_wire_digest(b"design-bad"),
        p_pass_at_good: ExactRatio::new_canonical(1, 5).expect("1/5"),
        p_pass_at_bad: ExactRatio::new_canonical(1, 5).expect("1/5"),
        power_calculation: PathDigest {
            path: "scripts/power_calc.py".to_string(),
            digest: blake3_wire_digest(b"power-script"),
        },
    };
    assert!(validate_operating_characteristic(&oc_bad).is_err());
}

/// Planted-negative test for Critical #2: forged deserialized `GateVerdict::Pass`
/// and `VerificationReport` with `"Pass"` MUST fail deserialization and can NEVER reach
/// `build_verdict_envelope` to mint an exit-0 envelope.
#[test]
fn critical_2_forged_pass_deserialization_is_refused() {
    let d = "a".repeat(64);
    let forged_verdict_json = format!(
        r#"{{"Pass":{{"independent_rerun":"rcpt:verify:forged","oc":{{"Deterministic":{{"expected_roster":"{d}","mutated_controls":"{d}"}}}}}}}}"#
    );
    let err = from_strict_json::<GateVerdict>(forged_verdict_json.as_bytes(), VERIFY_BUDGET)
        .expect_err("forged GateVerdict::Pass must refuse deserialization");
    assert!(
        err.to_string().contains("forged GateVerdict::Pass"),
        "unexpected error: {err}"
    );

    let forged_report_json = format!(
        r#"{{
            "bundle_id": "{d}",
            "gate": "GATE-VERIFY-01",
            "registered_stage": "{d}",
            "verdict": {forged_verdict_json},
            "scope_label": "external trusted",
            "claimed_support": "external_deterministic_control",
            "granted_support": "external_deterministic_control",
            "verified_independence": {{"custody":true,"recomputation":true,"implementation":true,"empirical_measurement":false}},
            "verifier_principal": "v",
            "producer_principal": "p",
            "synthetic": false
        }}"#
    );
    assert!(
        from_strict_json::<VerificationReport>(forged_report_json.as_bytes(), VERIFY_BUDGET)
            .is_err(),
        "forged VerificationReport containing Pass must refuse deserialization"
    );

    // Non-Pass verdicts still round-trip cleanly through GateVerdict.
    let self_v = GateVerdict::producer_self_verified(b"local");
    let jcs = self_v
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("encode non-Pass");
    let (decoded, _): (GateVerdict, _) =
        from_strict_json(&jcs, VERIFY_BUDGET).expect("decode PassSelfVerified");
    assert_eq!(decoded, self_v);
    assert!(!matches!(decoded, GateVerdict::Pass(_)));
}

/// Planted-negative test for Critical #3: duplicate Ed25519 key bytes across principals,
/// duplicate `(principal, key_id)`, duplicate `registered_stage`, and producer/witness key reuse.
#[test]
fn critical_3_rejects_shared_keys_duplicate_key_ids_and_duplicate_stages() {
    // 1. Two distinct principals sharing identical Ed25519 key bytes (producer aliases verifier key).
    {
        let mut fix = build_valid_fixture(false);
        let shared_pk_hex = fix.trust_root.trusted_principals[0].public_key_hex.clone();
        fix.trust_root.trusted_principals.push(TrustedPrincipalKey {
            principal: fix.trust_root.verifier_principal.clone(),
            key_id: "verifier-alias-key".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: shared_pk_hex,
        });
        assert!(fix.trust_root.validate().is_err());
        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::TrustRootAuthenticationFailed { .. },
                ..
            }
        ));
    }

    // 2. Duplicate `(principal, key_id)` with distinct key bytes.
    {
        let mut fix = build_valid_fixture(false);
        let other_sk = SigningKey::from_bytes(&[0x55u8; 32]);
        fix.trust_root.trusted_principals.push(TrustedPrincipalKey {
            principal: fix.trust_root.trusted_principals[0].principal.clone(),
            key_id: fix.trust_root.trusted_principals[0].key_id.clone(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_lower(&other_sk.verifying_key().to_bytes()),
        });
        assert!(fix.trust_root.validate().is_err());
    }

    // 3. Duplicate `registered_stage` row.
    {
        let mut fix = build_valid_fixture(false);
        let dup_stage = fix.trust_root.stages[0].clone();
        fix.trust_root.stages.push(dup_stage);
        assert!(fix.trust_root.validate().is_err());
    }

    // 4. Witness key reusing producer's Ed25519 public key bytes.
    {
        let mut fix = build_valid_fixture(false);
        fix.trust_root.trusted_witness_keys[0].public_key_hex =
            fix.trust_root.trusted_principals[0].public_key_hex.clone();
        assert!(fix.trust_root.validate().is_err());
    }
}

/// Planted-negative test for Critical #4: `stage.comparison_rule` MUST dispatch explicitly;
/// `SealedAttestation` and `Tolerance` MUST refuse fail-closed (`Ineligible`, exit 8) and NEVER
/// silently execute `ExactDigest`.
#[test]
fn critical_4_unimplemented_comparison_rules_refuse_fail_closed() {
    for (rule, expected_tag) in [
        (
            ComparisonRule::SealedAttestation {
                required_sealer: PrincipalId::new("sealer-prod").expect("sealer"),
            },
            "sealed_attestation",
        ),
        (
            ComparisonRule::Tolerance {
                max_abs_error: ExactRatio::new_canonical(1, 1000).expect("1/1000"),
            },
            "tolerance",
        ),
    ] {
        let mut fix = build_valid_fixture(false);
        fix.trust_root.stages[0].comparison_rule = rule;
        fix.trust_root.stages[0].registered_stage = fix.trust_root.stages[0]
            .compute_stage_digest()
            .expect("stage digest");
        fix.bundle.registered_stage = fix.trust_root.stages[0].registered_stage.clone();
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Ineligible {
                why: Ineligibility::UnsupportedComparisonRule { ref rule, .. }
            } if rule == expected_tag
        ));
    }
}

/// Planted-negative test for Critical #5: all-zero `key_ceremony_digest` is refused;
/// unauthenticated `external_provenance` stays `"local in scope"`; out-of-band pinned authority
/// key verifies signature and detects trust-root tampering.
#[test]
fn critical_5_external_provenance_requires_crypto_binding_and_nonzero_ceremony() {
    // 1. All-zero key_ceremony_digest refused.
    {
        let mut fix = build_valid_fixture(true);
        fix.trust_root
            .external_provenance
            .as_mut()
            .unwrap()
            .key_ceremony_digest = WireDigest::parse_hex(&"0".repeat(64)).unwrap();
        assert!(fix.trust_root.validate().is_err());
    }

    // 2. Unauthenticated external_provenance in JSON (no out-of-band authority key) stays "local in scope".
    {
        let fix = build_valid_fixture(true);
        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(*report.verdict(), GateVerdict::Pass(_)));
        assert_eq!(report.scope_label(), VerificationScopeLabel::LocalInScope);
        assert_eq!(
            report.granted_support(),
            EvidenceSupportLevel::LocalDeterministicControl
        );
    }

    // 3. Out-of-band authority key verifies signature -> ExternalTrusted; tampering fails closed.
    {
        let mut fix = build_valid_fixture(true);
        let ctx = VerifyContext {
            pinned_authority_key: Some(fix.authority_sk.verifying_key()),
            ..VerifyContext::default()
        };
        let ok_report = verify_bundle(&fix.trust_root, &fix.bundle, &ctx);
        assert!(matches!(*ok_report.verdict(), GateVerdict::Pass(_)));
        assert_eq!(
            ok_report.scope_label(),
            VerificationScopeLabel::ExternalTrusted
        );
        assert_eq!(
            ok_report.granted_support(),
            EvidenceSupportLevel::ExternalDeterministicControl
        );

        // Tamper with trust_root_id after signing -> TrustRootAuthenticationFailed (exit 8).
        fix.trust_root.trust_root_id = "tampered-root-id".to_string();
        let bad_report = verify_bundle(&fix.trust_root, &fix.bundle, &ctx);
        assert!(matches!(
            *bad_report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::TrustRootAuthenticationFailed { .. },
                ..
            }
        ));
    }
}

/// M3 planted negative: an out-of-band authority key that is also a registered producer or
/// witness key is self-attestation. Each key here makes a valid trust-root signature, so only
/// the key-reuse check refuses it (reverting the check yields `ExternalTrusted` and `Pass`).
#[test]
fn m3_authority_key_reusing_producer_or_witness_key_is_refused() {
    for (who, key_id) in [("producer", "producer-key-1"), ("witness", "witness-key-1")] {
        let mut fix = build_valid_fixture(true);
        let reused_sk = if who == "producer" {
            fix.producer_sk.clone()
        } else {
            fix.witness_sk.clone()
        };
        sign_test_trust_root(&mut fix.trust_root, &reused_sk, "authority-key-1");
        let ctx = VerifyContext {
            pinned_authority_key: Some(reused_sk.verifying_key()),
            ..VerifyContext::default()
        };
        let report = verify_bundle(&fix.trust_root, &fix.bundle, &ctx);
        match report.verdict() {
            GateVerdict::Fail {
                reason: VerifyFailure::TrustRootAuthenticationFailed { detail },
                ..
            } => assert!(
                detail.contains(&format!("registered key `{key_id}`")),
                "{who}: {detail}"
            ),
            other => panic!("{who}: expected TrustRootAuthenticationFailed, got {other:?}"),
        }
        assert_eq!(report.scope_label(), VerificationScopeLabel::LocalInScope);
        assert_eq!(report.granted_support(), EvidenceSupportLevel::None);
    }
    // Control: the fixture's own authority key (held by no producer or witness) still resolves.
    let fix = build_valid_fixture(true);
    assert_eq!(
        fix.trust_root
            .resolve_scope_label(Some(&fix.authority_sk.verifying_key())),
        Ok(VerificationScopeLabel::ExternalTrusted)
    );
}

/// L2 planted negative (INV-CLAIM-1): a bundle with synthetic inputs that claims
/// `ExternalEmpirical` is refused even though the stage ceiling and an authenticated external
/// trust root would allow it (reverting the check grants `ExternalEmpirical` on a `Pass`).
/// Control: the same bundle claiming `ExternalDeterministicControl` passes at that level.
#[test]
fn l2_synthetic_inputs_never_claim_external_empirical() {
    let verify_declaring = |declared: EvidenceSupportLevel| {
        let mut fix = build_valid_fixture(true);
        assert_eq!(
            fix.bundle.inputs[0].provenance,
            FixtureProvenance::ProtocolControl
        );
        let stage = &mut fix.trust_root.stages[0];
        stage.max_support_level = EvidenceSupportLevel::ExternalEmpirical;
        stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
        fix.bundle.registered_stage = stage.registered_stage.clone();
        fix.bundle.declared_support = declared;
        sign_test_trust_root(&mut fix.trust_root, &fix.authority_sk, "authority-key-1");
        bind_test_witness(&mut fix.bundle, &fix.witness_sk, "witness-key-1");
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let ctx = VerifyContext {
            pinned_authority_key: Some(fix.authority_sk.verifying_key()),
            ..VerifyContext::default()
        };
        verify_bundle(&fix.trust_root, &fix.bundle, &ctx)
    };

    let control = verify_declaring(EvidenceSupportLevel::ExternalDeterministicControl);
    assert!(
        matches!(*control.verdict(), GateVerdict::Pass(_)),
        "{:?}",
        control.verdict()
    );
    assert_eq!(
        control.scope_label(),
        VerificationScopeLabel::ExternalTrusted
    );
    assert_eq!(
        control.granted_support(),
        EvidenceSupportLevel::ExternalDeterministicControl
    );

    let over = verify_declaring(EvidenceSupportLevel::ExternalEmpirical);
    assert!(over.synthetic());
    assert!(
        matches!(
            *over.verdict(),
            GateVerdict::Ineligible {
                why: Ineligibility::EvidenceSupportExceeded {
                    claimed: EvidenceSupportLevel::ExternalEmpirical,
                    max_allowed: EvidenceSupportLevel::ExternalDeterministicControl,
                }
            }
        ),
        "{:?}",
        over.verdict()
    );
    assert_eq!(over.granted_support(), EvidenceSupportLevel::None);
}

/// Planted-negative test for Critical #6: unsigned / producer-signed / self-witnessed
/// `CoverageWitness` and witness chronology violations are refused (exit 8).
#[test]
fn critical_6_coverage_witness_signature_independence_and_chronology() {
    // 1. Producer sets witness_principal == producer and signs with producer key -> Fail.
    {
        let mut fix = build_valid_fixture(false);
        fix.bundle.witness_payload.witness_principal = fix.bundle.producer.clone();
        sign_test_witness(
            &mut fix.bundle.witness_payload,
            &fix.producer_sk,
            "producer-key-1",
        );
        fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { .. },
                ..
            }
        ));
    }

    // 2. Producer mutates information_observed after witness signed (invalid signature) -> Fail.
    {
        let mut fix = build_valid_fixture(false);
        fix.bundle.witness_payload.information_observed = ExactU128(99);
        fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { .. },
                ..
            }
        ));
    }

    // 3. Witness chronology violations (window_start >= window_end AND observed_at > window_end).
    {
        let mut fix = build_valid_fixture(false);
        fix.bundle.witness_payload.window_start = PosixNanos(200);
        fix.bundle.witness_payload.window_end = PosixNanos(200);
        fix.bundle.witness_payload.observed_at = PosixNanos(200);
        sign_test_witness(
            &mut fix.bundle.witness_payload,
            &fix.witness_sk,
            "witness-key-1",
        );
        fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let r1 = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *r1.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessChronologyViolation { .. },
                ..
            }
        ));

        fix.bundle.witness_payload.window_start = PosixNanos(100);
        fix.bundle.witness_payload.window_end = PosixNanos(200);
        fix.bundle.witness_payload.observed_at = PosixNanos(201);
        sign_test_witness(
            &mut fix.bundle.witness_payload,
            &fix.witness_sk,
            "witness-key-1",
        );
        fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let r2 = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *r2.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessChronologyViolation { .. },
                ..
            }
        ));
    }
}

/// Planted-negative tests for High #7, #8, #9: manifest cross-checks, duplicate output names,
/// empty `PinSet.components`, and `pins.toolchain != runner.toolchain`.
#[test]
fn high_7_8_9_manifest_crosschecks_duplicate_outputs_and_empty_pins() {
    // High #7: embedded CleanBuildManifest runner.host disagrees with bundle.runner.host.
    {
        let mut fix = build_valid_fixture(false);
        let cbm = fix.bundle.clean_build_manifest.as_mut().unwrap();
        cbm.runner.host = "other-host.local".to_string();
        fix.bundle.runner.clean_input_manifest = Some(cbm.digest().unwrap());
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::CleanBuildManifestMismatch { .. },
                ..
            }
        ));
    }

    // High #8: prepending a duplicate output name with bogus digest MUST fail (no BTreeMap overwrite).
    {
        let mut fix = build_valid_fixture(false);
        fix.bundle.outputs.insert(
            0,
            OutputDigest {
                name: "toy_step_01_prepare_inputs".to_string(),
                digest: WireDigest::parse_hex(&"0".repeat(64)).unwrap(),
            },
        );
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::RerunOutputMismatch { .. },
                ..
            }
        ));
    }

    // High #9: empty PinSet.components -> Ineligible { UnpinnedBuild }.
    {
        let mut fix = build_valid_fixture(false);
        fix.bundle.pins.components.clear();
        fix.bundle.pins.unpinned = false;
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Ineligible {
                why: Ineligibility::UnpinnedBuild { .. }
            }
        ));
    }

    // High #9: PinSet.toolchain != RunnerReceipt.toolchain -> Ineligible { UnpinnedBuild }.
    {
        let mut fix = build_valid_fixture(false);
        fix.bundle.pins.toolchain.digest = blake3_wire_digest(b"different-toolchain");
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

        let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
        assert!(matches!(
            *report.verdict(),
            GateVerdict::Ineligible {
                why: Ineligibility::UnpinnedBuild { .. }
            }
        ));
    }
}

/// Planted-negative & positive tests for High #10 (`RegisteredEntryPoint::ExternalBinary`):
/// positive execution, digest mismatch, group-writable refusal, timeout enforcement, bounded stdout.
#[cfg(unix)]
#[test]
fn high_10_external_binary_positive_mismatch_timeout_and_bounded_stdout() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().expect("tempdir");
    let ka = load_known_answers();
    let expected_json =
        String::from_utf8(to_jcs_bytes(&ka.expected_outputs, VERIFY_BUDGET).unwrap()).unwrap();

    // 1. Valid ExternalBinary (mode 0700) -> Pass.
    let ok_script = tmp.path().join("rerun_ok.sh");
    fs::write(
        &ok_script,
        format!("#!/bin/sh\nprintf '%s' '{expected_json}'\n"),
    )
    .expect("write ok script");
    fs::set_permissions(&ok_script, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    let ok_digest = blake3_wire_digest(&fs::read(&ok_script).unwrap());

    let mut fix = build_valid_fixture(false);
    fix.trust_root.stages[0].registered_entrypoint = RegisteredEntryPoint::ExternalBinary {
        executable_path: ok_script.to_str().unwrap().to_string(),
        binary_digest: ok_digest.clone(),
    };
    fix.trust_root.stages[0].registered_stage =
        fix.trust_root.stages[0].compute_stage_digest().unwrap();
    fix.bundle.registered_stage = fix.trust_root.stages[0].registered_stage.clone();
    bind_test_witness(&mut fix.bundle, &fix.witness_sk, "witness-key-1");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

    let ok_report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(*ok_report.verdict(), GateVerdict::Pass(_)));

    // 2. Group-writable binary (0o770) refused with UnregisteredRunner.
    fs::set_permissions(&ok_script, fs::Permissions::from_mode(0o770)).expect("chmod 0770");
    let gw_report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(
        *gw_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::UnregisteredRunner { .. },
            ..
        }
    ));
    fs::set_permissions(&ok_script, fs::Permissions::from_mode(0o700)).expect("restore 0700");

    // 3. Binary digest mismatch -> Fail { UnregisteredRunner }.
    fs::write(&ok_script, "#!/bin/sh\nprintf '[]'\n").expect("mutate script");
    let bad_digest_report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(
        *bad_digest_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::UnregisteredRunner { .. },
            ..
        }
    ));

    // 4. Hung binary (sleep 30) with short timeout (150ms) -> Fail { RerunExecutionFailed } promptly.
    let hang_script = tmp.path().join("rerun_hang.sh");
    fs::write(&hang_script, "#!/bin/sh\nexec /bin/sleep 30\n").expect("write hang script");
    fs::set_permissions(&hang_script, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    let hang_digest = blake3_wire_digest(&fs::read(&hang_script).unwrap());

    let mut hang_fix = build_valid_fixture(false);
    hang_fix.trust_root.stages[0].registered_entrypoint = RegisteredEntryPoint::ExternalBinary {
        executable_path: hang_script.to_str().unwrap().to_string(),
        binary_digest: hang_digest,
    };
    hang_fix.trust_root.stages[0].registered_stage = hang_fix.trust_root.stages[0]
        .compute_stage_digest()
        .unwrap();
    hang_fix.bundle.registered_stage = hang_fix.trust_root.stages[0].registered_stage.clone();
    sign_test_bundle(
        &mut hang_fix.bundle,
        &hang_fix.producer_sk,
        "producer-key-1",
    );

    let hang_ctx = VerifyContext {
        rerun_timeout: Some(Duration::from_millis(150)),
        ..VerifyContext::default()
    };
    let t_start = std::time::Instant::now();
    let hang_report = verify_bundle(&hang_fix.trust_root, &hang_fix.bundle, &hang_ctx);
    assert!(
        t_start.elapsed() < Duration::from_secs(3),
        "timeout must return promptly without waiting for child sleep"
    );
    assert!(matches!(
        *hang_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { ref detail },
            ..
        } if detail.contains("timeout")
    ));

    // 4b. Binary exits at once but leaves a background process holding stdout open: the reader
    //     is bounded by the same deadline, so the verdict returns promptly instead of blocking
    //     until that process exits (10 s here). Either deadline message names the timeout; a
    //     slow worker may hit the wait deadline first, which is equally prompt.
    let leak_script = tmp.path().join("rerun_leak_stdout.sh");
    fs::write(&leak_script, "#!/bin/sh\n/bin/sleep 10 &\nprintf '[]'\n")
        .expect("write leak script");
    fs::set_permissions(&leak_script, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    let leak_digest = blake3_wire_digest(&fs::read(&leak_script).unwrap());

    let mut leak_fix = build_valid_fixture(false);
    leak_fix.trust_root.stages[0].registered_entrypoint = RegisteredEntryPoint::ExternalBinary {
        executable_path: leak_script.to_str().unwrap().to_string(),
        binary_digest: leak_digest,
    };
    leak_fix.trust_root.stages[0].registered_stage = leak_fix.trust_root.stages[0]
        .compute_stage_digest()
        .unwrap();
    leak_fix.bundle.registered_stage = leak_fix.trust_root.stages[0].registered_stage.clone();
    sign_test_bundle(
        &mut leak_fix.bundle,
        &leak_fix.producer_sk,
        "producer-key-1",
    );
    let t_leak = std::time::Instant::now();
    let leak_report = verify_bundle(&leak_fix.trust_root, &leak_fix.bundle, &hang_ctx);
    assert!(
        t_leak.elapsed() < Duration::from_secs(5),
        "reader must not wait for the background process holding stdout"
    );
    assert!(matches!(
        *leak_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { ref detail },
            ..
        } if detail.contains("timeout")
    ));

    // 5. Oversize stdout exceeding DecodeBudget.max_encoded_bytes -> Fail { RerunExecutionFailed }.
    let flood_script = tmp.path().join("rerun_flood.sh");
    fs::write(&flood_script, "#!/bin/sh\nprintf '%01024d' 0\n").expect("write flood script");
    fs::set_permissions(&flood_script, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    let flood_digest = blake3_wire_digest(&fs::read(&flood_script).unwrap());

    let mut flood_fix = build_valid_fixture(false);
    flood_fix.trust_root.stages[0].registered_entrypoint = RegisteredEntryPoint::ExternalBinary {
        executable_path: flood_script.to_str().unwrap().to_string(),
        binary_digest: flood_digest,
    };
    flood_fix.trust_root.stages[0].registered_stage = flood_fix.trust_root.stages[0]
        .compute_stage_digest()
        .unwrap();
    flood_fix.bundle.registered_stage = flood_fix.trust_root.stages[0].registered_stage.clone();
    sign_test_bundle(
        &mut flood_fix.bundle,
        &flood_fix.producer_sk,
        "producer-key-1",
    );

    let tight_ctx = VerifyContext {
        budget: Some(DecodeBudget::new(512, 2048, 32, 1024)),
        ..VerifyContext::default()
    };
    let flood_report = verify_bundle(&flood_fix.trust_root, &flood_fix.bundle, &tight_ctx);
    assert!(matches!(
        *flood_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { ref detail },
            ..
        } if detail.contains("exceeded decode budget")
    ));
}

#[test]
fn clean_build_manifest_matches_bd_001_01_json_shape_and_rejects_extras() {
    let d1 = "1".repeat(64);
    let d2 = "2".repeat(64);
    let d3 = "3".repeat(64);
    let d4 = "4".repeat(64);
    let d5 = "5".repeat(64);
    let raw = format!(
        r#"{{
            "source_tree": "{d1}",
            "generated_sources": [{{"path": "registries/gen.rs", "digest": "{d2}"}}],
            "allowlisted_env": [["RUSTFLAGS", "-Dwarnings"]],
            "build_scripts_and_proc_macros": [{{"path": "crates/x/build.rs", "digest": "{d3}"}}],
            "toolchain": {{"channel": "stable", "digest": "{d4}"}},
            "lock_checksums": "{d5}",
            "feature_union": "{d1}",
            "runner": {{
                "kind": "RchWorker",
                "host": "worker-a",
                "toolchain": {{"channel": "stable", "digest": "{d4}"}},
                "clean_input_manifest": null
            }}
        }}"#
    );
    let parsed = CleanBuildManifest::decode_strict(raw.as_bytes(), VERIFY_BUDGET)
        .expect("BD-001.01 JSON parity");
    assert_eq!(parsed.runner.kind, RunnerKind::RchWorker);
    assert!(parsed.runner.clean_input_manifest.is_none());

    let with_extra = raw.replacen("\"runner\": {", "\"extra_field\": 1, \"runner\": {", 1);
    assert!(CleanBuildManifest::decode_strict(with_extra.as_bytes(), VERIFY_BUDGET).is_err());

    let self_ref = raw.replacen("null", &format!("\"{d1}\""), 1);
    assert!(CleanBuildManifest::decode_strict(self_ref.as_bytes(), VERIFY_BUDGET).is_err());

    let bad_runner = raw.replacen("\"RchWorker\"", "\"GitHubActions\"", 1);
    assert!(CleanBuildManifest::decode_strict(bad_runner.as_bytes(), VERIFY_BUDGET).is_err());
}

/// AC 4: a bundle names its stage by digest. A stage with another scope, roster, terminal position, comparison rule,
/// runner or argument has another digest, a stage that is not registered fails, and the terminal position is compared.
#[test]
fn a_bundle_is_checked_against_the_registered_stage_that_it_names() {
    type Change = fn(&mut StageRegistration);
    let changes: [(&str, Change); 6] = [
        ("scope", |stage| stage.scope.push('x')),
        ("expected_roster", |stage| {
            stage.expected_roster.steps.pop();
        }),
        ("terminal_position", |stage| {
            stage.terminal_position = ExactU128(4)
        }),
        ("comparison_rule", |stage| {
            stage.comparison_rule = ComparisonRule::Tolerance {
                max_abs_error: ExactRatio::new_canonical(1, 1000).expect("1/1000"),
            }
        }),
        ("runner_digest", |stage| {
            stage.runner_digest = blake3_wire_digest(b"another runner")
        }),
        ("allowed_args", |stage| {
            stage.allowed_args.pop();
        }),
    ];
    let mut fix = build_valid_fixture(false);
    let named = fix.bundle.registered_stage.clone();
    assert_eq!(
        fix.trust_root.lookup_stage(&named),
        Some(&fix.trust_root.stages[0])
    );
    for (field, change) in changes {
        let mut trust_root = fix.trust_root.clone();
        let stage = &mut trust_root.stages[0];
        change(stage);
        stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
        assert!(trust_root.lookup_stage(&named).is_none(), "{field}");
    }

    fix.bundle.registered_stage = blake3_wire_digest(b"a stage that nobody registered");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(
        matches!(
            report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::UnregisteredStage { registered_stage },
                ..
            } if registered_stage == &fix.bundle.registered_stage
        ),
        "{:?}",
        report.verdict()
    );
    assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);

    // The registration ends at step 4, the witness saw the run end at step 3.
    let stage = &mut fix.trust_root.stages[0];
    stage.terminal_position = ExactU128(4);
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
    fix.bundle.registered_stage = stage.registered_stage.clone();
    bind_test_witness(&mut fix.bundle, &fix.witness_sk, "witness-key-1");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(
        matches!(
            report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { detail },
                ..
            } if detail.contains("terminal_position 3 differs from trust root terminal_position 4")
        ),
        "{:?}",
        report.verdict()
    );
}

#[test]
fn trust_root_argv_rules_synthetic_envelope_and_operational_errors_ac3_high12() {
    let mut fix = build_valid_fixture(true);
    let stage = &fix.trust_root.stages[0];

    assert!(stage.validate_argv(&fix.bundle.argv).is_ok());
    assert!(
        stage
            .validate_argv(&["--mode".to_string(), "relaxed".to_string()])
            .is_err()
    );
    assert!(
        stage
            .validate_argv(&["--bypass".to_string(), "true".to_string()])
            .is_err()
    );
    assert!(
        stage
            .validate_argv(&[
                "--mode".to_string(),
                "deterministic".to_string(),
                "--mode".to_string(),
                "deterministic".to_string(),
            ])
            .is_err()
    );
    assert!(stage.validate_argv(&["--mode".to_string()]).is_err());

    // Toy-gate envelope MUST carry `synthetic: true` (High #12a) and `NoClaimFlags::FALSE`.
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(*report.verdict(), GateVerdict::Pass(_)));
    assert!(report.synthetic());
    let env = build_verdict_envelope(report, TOY_GATE_CUT, blake3_wire_digest(b"build"))
        .expect("build envelope");
    assert!(env.synthetic);
    let jcs = env
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("envelope jcs");
    let (decoded_env, _): (fquarry_wire::envelope::Envelope<_>, _) =
        decode_envelope_strict::<DecodedVerificationReport>(&jcs, VERIFY_BUDGET)
            .expect("strict decode envelope");
    assert_eq!(decoded_env.flags, NoClaimFlags::FALSE);
    assert_eq!(decoded_env.exit, ExitCode::Ok);
    assert!(decoded_env.synthetic);

    // High #12b: build_operational_error_envelope(ExitCode::Degraded, ...) passes Envelope::validate().
    let deg_env = build_operational_error_envelope(
        ExitCode::Degraded,
        FQUARRY_REF_233,
        "witnessed shortfall",
        blake3_wire_digest(b"build"),
    )
    .expect("ExitCode::Degraded operational envelope must validate");
    assert_eq!(deg_env.status, Status::Degraded);
    assert_eq!(deg_env.exit, ExitCode::Degraded);

    // High #12c: 17 MiB error reason is bounded cleanly inside VERIFY_BUDGET and stays exit 2.
    let huge = "x".repeat(17 * 1024 * 1024);
    let usage_env = build_operational_error_envelope(
        ExitCode::Usage,
        FQUARRY_REF_492,
        &huge,
        blake3_wire_digest(b"build"),
    )
    .expect("17 MiB reason must truncate cleanly");
    let usage_jcs = usage_env
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("bounded operational envelope must fit VERIFY_BUDGET");
    assert!(usage_jcs.len() < 16_384);

    // High #12d: Pending envelope emitted without CLI paths carries zero `<root-ref>` placeholders.
    fix.bundle.witness_payload.information_observed = ExactU128(1);
    sign_test_witness(
        &mut fix.bundle.witness_payload,
        &fix.witness_sk,
        "witness-key-1",
    );
    fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let pending_report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    let pending_env =
        build_verdict_envelope(pending_report, TOY_GATE_CUT, blake3_wire_digest(b"build"))
            .expect("pending envelope");
    let pending_str = String::from_utf8(
        pending_env
            .to_canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("pending jcs"),
    )
    .unwrap();
    assert!(!pending_str.contains("<root-ref>"));
    assert!(!pending_str.contains("<bundle>"));

    // Mutating argv to disallowed value produces Fail exit 8.
    fix.bundle.witness_payload.information_observed = ExactU128(3);
    sign_test_witness(
        &mut fix.bundle.witness_payload,
        &fix.witness_sk,
        "witness-key-1",
    );
    fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
    fix.bundle.argv = vec![
        "--mode".to_string(),
        "relaxed".to_string(),
        "--cut".to_string(),
        TOY_GATE_CUT.to_string(),
    ];
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let fail_report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(
        *fail_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::DisallowedArgument { .. },
            ..
        }
    ));
}

#[test]
fn l14_no_claim_flag_literals_absent_across_fquarry_verify() {
    let crate_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(violations) = check_l14_flag_literals(crate_root, &[]) {
        panic!("L14 violations in crates/fquarry-verify: {violations:?}");
    }
}

#[test]
fn uid_only_custody_and_unregistered_oracles_refused_ac4_medium14c() {
    let verifier = PrincipalId::new("verifier-user").expect("verifier");
    let producer = PrincipalId::new("producer-user").expect("producer");
    let inputs_digest = blake3_wire_digest(b"inputs");
    let allowed_oracles = vec![OracleRef("b3sum-1.8.7-cli".to_string())];
    let allowed_obs = vec![ObservationRef("msha-public-2026".to_string())];

    let custody_only = vec![IndependenceClaim::Custody {
        principal: producer,
        storage: StorageRef("file:///var/fquarry/spool".to_string()),
    }];
    let verified = validate_independence_claims(
        &custody_only,
        &verifier,
        &inputs_digest,
        &allowed_oracles,
        &allowed_obs,
    )
    .expect("custody claim valid");
    assert!(verified.custody);
    assert!(!verified.recomputation);
    assert!(!verified.implementation);
    assert!(!verified.empirical_measurement);

    assert!(check_required_independence(verified, true, false, false, false).is_ok());
    assert!(matches!(
        check_required_independence(verified, true, false, true, false),
        Err(Ineligibility::MissingIndependenceEvidence { claim_kind, .. }) if claim_kind == "Implementation"
    ));
    assert!(matches!(
        check_required_independence(verified, true, false, false, true),
        Err(Ineligibility::MissingIndependenceEvidence { claim_kind, .. }) if claim_kind == "EmpiricalMeasurement"
    ));

    // Unregistered oracle refused even without "producer:" prefix (Medium #14c).
    let unreg_oracle = vec![IndependenceClaim::Implementation {
        oracle: OracleRef("arbitrary-unregistered-oracle".to_string()),
        derivation: blake3_wire_digest(b"d"),
    }];
    assert!(matches!(
        validate_independence_claims(
            &unreg_oracle,
            &verifier,
            &inputs_digest,
            &allowed_oracles,
            &allowed_obs,
        ),
        Err(Ineligibility::MissingIndependenceEvidence { claim_kind, .. }) if claim_kind == "Implementation"
    ));

    // Unregistered observation refused even without "sut:" prefix (Medium #14c).
    let unreg_obs = vec![IndependenceClaim::EmpiricalMeasurement {
        observation: ObservationRef("unregistered-feed".to_string()),
    }];
    assert!(matches!(
        validate_independence_claims(
            &unreg_obs,
            &verifier,
            &inputs_digest,
            &allowed_oracles,
            &allowed_obs,
        ),
        Err(Ineligibility::MissingIndependenceEvidence { claim_kind, .. }) if claim_kind == "EmpiricalMeasurement"
    ));
}

#[test]
fn untracked_file_breaks_clean_build_manifest_inv_verify_7_ac4() {
    let tmp = tempfile::tempdir().expect("tempdir");
    fs::write(tmp.path().join("lib.rs"), b"pub fn exact() -> i64 { 40 }\n").expect("write lib.rs");

    let mut files = BTreeMap::new();
    files.insert(
        "lib.rs".to_string(),
        blake3_wire_digest(b"pub fn exact() -> i64 { 40 }\n"),
    );
    let tree_digest = CleanBuildManifest::compute_source_tree_digest(&files).expect("tree digest");
    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"tc"),
    };
    let manifest = CleanBuildManifest {
        source_tree: tree_digest.clone(),
        generated_sources: vec![],
        allowlisted_env: vec![],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"lock"),
        feature_union: blake3_wire_digest(b"feat"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "worker-1".to_string(),
            toolchain,
            clean_input_manifest: None,
        },
    };
    let digest_before = manifest.digest().expect("digest before");
    assert_eq!(
        manifest
            .verify_directory_tree(tmp.path())
            .expect("clean tree matches"),
        tree_digest
    );

    fs::write(tmp.path().join("untracked_sneak.rs"), b"// injected\n").expect("write untracked");
    assert!(manifest.verify_directory_tree(tmp.path()).is_err());

    files.insert(
        "untracked_sneak.rs".to_string(),
        blake3_wire_digest(b"// injected\n"),
    );
    let mut manifest_after = manifest.clone();
    manifest_after.source_tree =
        CleanBuildManifest::compute_source_tree_digest(&files).expect("mutated tree digest");
    assert_ne!(digest_before, manifest_after.digest().unwrap());
}

/// Shared BD-001.01 `source_tree` known answer for the two-file tree written by
/// `write_source_tree_kat_fixture`, derived with `b3sum` outside both implementations
/// (derivation in `tests/fixtures/README.md`). `crates/xtask/tests/source_tree_kat.rs` pins the
/// producer's `hash_source_tree` to the same value.
const SOURCE_TREE_KAT: &str = "0ff6e40c363c9e5c4c73b1e6d606f662ec86b8bcae059fc75e76282e46005891";

/// Two hashed files plus entries every producer skip rule must drop: a skipped directory at the
/// top level and nested, and a skipped file name.
fn write_source_tree_kat_fixture(root: &Path) {
    for (rel, bytes) in [
        ("Cargo.toml", &b"[workspace]\n"[..]),
        ("src/lib.rs", b"pub fn f() {}\n"),
        ("target/debug/junk", b"x"),
        ("data/raw.csv", b"1,2\n"),
        ("crates/a/runs/log.txt", b"nested skip"),
        (".DS_Store", b"ds"),
    ] {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(&path, bytes).expect("write fixture file");
    }
}

/// INV-VERIFY-7 / BD-001.01 parity: `--source-tree` must accept the digest the producer writes
/// into a real `CleanBuildManifest`, so the verifier hashes a tree exactly as
/// `xtask::scope::hash_source_tree` does (domain-separated, same skip lanes). The expected value
/// is an external known answer, never recomputed with the verifier's own function.
#[test]
fn source_tree_digest_matches_bd001_producer_known_answer() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_source_tree_kat_fixture(tmp.path());
    let kat = WireDigest::parse_hex(SOURCE_TREE_KAT).expect("kat hex");

    let mut files = BTreeMap::new();
    files.insert(
        "Cargo.toml".to_string(),
        blake3_wire_digest(b"[workspace]\n"),
    );
    files.insert(
        "src/lib.rs".to_string(),
        blake3_wire_digest(b"pub fn f() {}\n"),
    );
    assert_eq!(
        CleanBuildManifest::compute_source_tree_digest(&files).expect("digest"),
        kat
    );

    let mut manifest = sample_clean_build_manifest();
    manifest.source_tree = kat.clone();
    assert_eq!(
        manifest
            .verify_directory_tree(tmp.path())
            .expect("producer-hashed tree verifies"),
        kat
    );

    // Planted negative: a file outside every skip lane changes the digest and is refused.
    fs::write(tmp.path().join("src/extra.rs"), b"// untracked\n").expect("write extra");
    let err = manifest
        .verify_directory_tree(tmp.path())
        .expect_err("untracked file must be refused");
    assert!(
        err.contains("differs from CleanBuildManifest.source_tree"),
        "{err}"
    );
}

/// The verifier skips what rch adds to a clean build tree, as the producer does (`what_rch_adds_to_a_clean_build_is_not_source`
/// in `crates/xtask/tests/source_tree_kat.rs`). Any other file still counts.
#[test]
fn what_rch_adds_to_a_clean_build_is_not_source() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_source_tree_kat_fixture(tmp.path());
    for (rel, bytes) in [
        (".rch-clean-overlay-base.tar", &b"the commit's archive"[..]),
        (".rch-tmp/rustc.tmp", b"scratch"),
        (".rch-go/cache/x", b"cache"),
    ] {
        let path = tmp.path().join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, bytes).expect("write");
    }
    let mut manifest = sample_clean_build_manifest();
    manifest.source_tree = WireDigest::parse_hex(SOURCE_TREE_KAT).expect("kat hex");
    assert_eq!(
        manifest
            .verify_directory_tree(tmp.path())
            .expect("rch's own files are skipped"),
        manifest.source_tree
    );

    fs::write(tmp.path().join(".rch-other"), b"not rch's").expect("write");
    let err = manifest
        .verify_directory_tree(tmp.path())
        .expect_err("another file must be refused");
    assert!(
        err.contains("differs from CleanBuildManifest.source_tree"),
        "{err}"
    );
}

/// Symlinks inside a clean source tree are refused, never followed or hashed.
#[cfg(unix)]
#[test]
fn source_tree_with_symlink_is_refused() {
    let tmp = tempfile::tempdir().expect("tempdir");
    write_source_tree_kat_fixture(tmp.path());
    std::os::unix::fs::symlink("Cargo.toml", tmp.path().join("link.toml")).expect("symlink");
    let err = sample_clean_build_manifest()
        .verify_directory_tree(tmp.path())
        .expect_err("symlink must be refused");
    assert!(err.contains("symlink disallowed"), "{err}");
}

/// A skip lane that is a symlink (`target -> elsewhere`) is skipped, as the producer skips it,
/// so the tree still reaches the shared known answer; a symlink outside the lanes stays refused.
#[cfg(unix)]
#[test]
fn symlinked_skip_lane_is_skipped_like_the_producer() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let elsewhere = tempfile::tempdir().expect("tempdir");
    write_source_tree_kat_fixture(tmp.path());
    fs::remove_dir_all(tmp.path().join("target")).expect("drop real target dir");
    fs::write(elsewhere.path().join("junk"), b"x").expect("write junk");
    std::os::unix::fs::symlink(elsewhere.path(), tmp.path().join("target")).expect("symlink");

    let mut manifest = sample_clean_build_manifest();
    manifest.source_tree = WireDigest::parse_hex(SOURCE_TREE_KAT).expect("kat hex");
    assert_eq!(
        manifest
            .verify_directory_tree(tmp.path())
            .expect("symlinked skip lane is skipped"),
        manifest.source_tree
    );

    // Planted negative: the same directory symlink under a non-skip name is refused.
    std::os::unix::fs::symlink(elsewhere.path(), tmp.path().join("vendor")).expect("symlink");
    let err = manifest
        .verify_directory_tree(tmp.path())
        .expect_err("symlink outside the skip lanes must be refused");
    assert!(err.contains("symlink disallowed"), "{err}");
}

fn sample_clean_build_manifest() -> CleanBuildManifest {
    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"tc"),
    };
    CleanBuildManifest {
        source_tree: blake3_wire_digest(b"sample-source-tree"),
        generated_sources: vec![],
        allowlisted_env: vec![],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"lock"),
        feature_union: blake3_wire_digest(b"feat"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "worker-1".to_string(),
            toolchain,
            clean_input_manifest: None,
        },
    }
}

#[test]
fn local_trust_root_scope_label_and_thread_variant_ineligibility_ac4() {
    let mut fix = build_valid_fixture(false);
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(*report.verdict(), GateVerdict::Pass(_)));
    assert_eq!(report.scope_label(), VerificationScopeLabel::LocalInScope);
    assert_eq!(report.scope_label().as_str(), "local in scope");
    assert_eq!(
        report.granted_support(),
        EvidenceSupportLevel::LocalDeterministicControl
    );

    fix.trust_root.stages[0].determinism_class = DeterminismClass::ThreadVariant;
    fix.trust_root.stages[0].registered_stage = fix.trust_root.stages[0]
        .compute_stage_digest()
        .expect("recompute stage");
    fix.bundle.registered_stage = fix.trust_root.stages[0].registered_stage.clone();
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let tv_report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(
        *tv_report.verdict(),
        GateVerdict::Ineligible {
            why: Ineligibility::NonCertifiableDeterminismClass { .. }
        }
    ));
    assert_eq!(tv_report.granted_support(), EvidenceSupportLevel::None);
}

#[test]
fn producer_self_check_emits_pass_self_verified_never_pass_ac11() {
    let verdict = GateVerdict::producer_self_verified(b"producer-local-check-output");
    assert!(matches!(verdict, GateVerdict::PassSelfVerified { .. }));
    assert!(!matches!(verdict, GateVerdict::Pass(_)));
    assert_ne!(verdict.exit_code(), ExitCode::Ok);
    assert_eq!(verdict.exit_code(), ExitCode::VerificationFailure);
}

#[test]
fn dependency_boundary_forbids_domain_ledger_runtime_cli_and_network_crates_ac7() {
    let manifest_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let cargo_toml = fs::read_to_string(&manifest_path).expect("read fquarry-verify Cargo.toml");
    let active_lines: String = cargo_toml
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");

    let forbidden = [
        "fquarry-core",
        "fquarry-ledger",
        "fquarry-runtime",
        "fquarry-sealer",
        "fquarry-cli",
        "asupersync",
        "fsqlite",
        "reqwest",
        "hyper",
        "tokio",
        "ureq",
    ];
    for crate_name in forbidden {
        assert!(
            !active_lines.contains(crate_name),
            "forbidden dependency `{crate_name}` found in crates/fquarry-verify/Cargo.toml"
        );
    }
}

#[test]
fn verifier_never_imports_or_links_steplog_check_log_or_signing_key_ac10() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_dir];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("read src dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let content = fs::read_to_string(&path).expect("read rs");
            for (idx, line) in content.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                assert!(
                    !code.contains("fquarry_wire::steplog")
                        && !code.contains("steplog::check_log")
                        && !code.contains("check_jsonl_str")
                        && !code.contains("check_log_file"),
                    "forbidden fquarry_wire::steplog dependency in {}:{}",
                    path.display(),
                    idx + 1
                );
                assert!(
                    !code.contains("SigningKey") && !code.contains("ed25519_dalek::Signer"),
                    "production verifier src must stay verify-only (no SigningKey/Signer) in {}:{}",
                    path.display(),
                    idx + 1
                );
            }
        }
    }

    let bin_path = PathBuf::from(env!("CARGO_BIN_EXE_fquarry-verify"));
    assert!(
        bin_path.is_file(),
        "compiled fquarry-verify binary must exist"
    );

    if let Ok(out) = Command::new("nm").arg(&bin_path).output()
        && out.status.success()
    {
        let syms = String::from_utf8_lossy(&out.stdout);
        for forbidden_sym in [
            "fquarry_wire7steplog9check_log",
            "fquarry_wire7steplog15check_jsonl_str",
            "fquarry_wire7steplog14check_log_file",
            "steplog::check_log",
        ] {
            assert!(
                !syms.contains(forbidden_sym),
                "compiled fquarry-verify binary unexpectedly links forbidden symbol `{forbidden_sym}`"
            );
        }
    } else {
        let bytes = fs::read(&bin_path).expect("read binary");
        let needle = b"fquarry_wire7steplog9check_log";
        assert!(
            !bytes.windows(needle.len()).any(|w| w == needle),
            "compiled fquarry-verify binary unexpectedly contains steplog::check_log symbol"
        );
    }
}

/// High #11 & Medium #14b: step `exit_code`, empty `command`, bad `refusal_code`,
/// `roster.steps[i].world`, `EmptyLog`, and `parse_jsonl_records`.
#[test]
fn steplog_verify_validates_exit_code_command_refusal_world_empty_and_jsonl() {
    let roster = toy_roster();
    let expected_steps: Vec<ExpectedStep> = TOY_GATE_STEPS
        .iter()
        .map(|&s| ExpectedStep {
            step: s.to_string(),
            expected_cut: TOY_GATE_CUT.to_string(),
            expected_world: None, // force check via roster.steps[i].world!
            expected_exit_code: None,
        })
        .collect();

    // 1. Empty log -> EmptyLog at index 0.
    let empty_err =
        verify_step_log_and_roster(&[], &roster, &expected_steps, true).expect_err("empty fails");
    assert_eq!(empty_err.kind, StepLogFailureKind::EmptyLog);
    assert_eq!(empty_err.first_failure_index, 0);

    // 2. Non-zero step exit_code -> StepFailed at index 1.
    let mut fix1 = build_valid_fixture(false);
    fix1.bundle.steps[1].exit_code = ExitCode::VerificationFailure;
    let err_exit = verify_step_log_and_roster(&fix1.bundle.steps, &roster, &expected_steps, false)
        .expect_err("nonzero step exit_code must fail");
    assert_eq!(err_exit.kind, StepLogFailureKind::StepFailed);
    assert_eq!(err_exit.first_failure_index, 1);

    // 3. Empty step command -> MalformedRecord at index 1.
    let mut fix2 = build_valid_fixture(false);
    fix2.bundle.steps[1].command = "   ".to_string();
    let err_cmd = verify_step_log_and_roster(&fix2.bundle.steps, &roster, &expected_steps, false)
        .expect_err("empty command must fail");
    assert_eq!(err_cmd.kind, StepLogFailureKind::MalformedRecord);
    assert_eq!(err_cmd.first_failure_index, 1);

    // 4. Malformed refusal_code -> MalformedRecord at index 1.
    let mut fix3 = build_valid_fixture(false);
    fix3.bundle.steps[1].refusal_code = Some("BAD".to_string());
    let err_ref = verify_step_log_and_roster(&fix3.bundle.steps, &roster, &expected_steps, false)
        .expect_err("malformed refusal_code must fail");
    assert_eq!(err_ref.kind, StepLogFailureKind::MalformedRecord);
    assert_eq!(err_ref.first_failure_index, 1);

    // 5. `roster.steps[2].world` mismatch (even when expected_steps[2].expected_world == None).
    let mut fix4 = build_valid_fixture(false);
    fix4.bundle.steps[2].world = WorldRef::Sim;
    let err_world = verify_step_log_and_roster(&fix4.bundle.steps, &roster, &expected_steps, false)
        .expect_err("roster.steps[i].world mismatch must fail");
    assert_eq!(err_world.kind, StepLogFailureKind::WrongWorld);
    assert_eq!(err_world.first_failure_index, 2);

    // 6. `parse_jsonl_records`: valid multi-line JSONL, blank line, non-object, duplicate key.
    let fix5 = build_valid_fixture(false);
    let mut jsonl = String::new();
    for rec in &fix5.bundle.steps {
        let line = String::from_utf8(rec.canonical_jcs_bytes(VERIFY_BUDGET).unwrap()).unwrap();
        jsonl.push_str(&line);
        jsonl.push('\n');
    }
    let parsed = parse_jsonl_records(&jsonl, VERIFY_BUDGET).expect("valid JSONL parses");
    assert_eq!(parsed, fix5.bundle.steps);
    assert!(verify_step_log_and_roster(&parsed, &roster, &expected_steps, true).is_ok());

    let with_blank = format!("{jsonl}\n");
    let blank_err = parse_jsonl_records(&with_blank, VERIFY_BUDGET).expect_err("blank line fails");
    assert_eq!(blank_err.kind, StepLogFailureKind::MalformedRecord);

    let non_obj = "[]\n";
    let non_obj_err = parse_jsonl_records(non_obj, VERIFY_BUDGET).expect_err("non-object fails");
    assert_eq!(non_obj_err.kind, StepLogFailureKind::MalformedRecord);

    let dup_key = r#"{"run_id":"a","run_id":"b"}"#;
    let dup_err = parse_jsonl_records(dup_key, VERIFY_BUDGET).expect_err("duplicate key fails");
    assert_eq!(dup_err.kind, StepLogFailureKind::MalformedRecord);
}

/// Re-chain `steps` under a new `run_id` and return the new hash-chain head. The genesis `prev`
/// is derived from its literal JCS preimage (`fixtures/README.md` §4), not from library code.
fn rechain_steps(
    steps: &mut [VerifierStepRecord],
    run_id: &str,
    roster_digest: &WireDigest,
) -> WireDigest {
    let genesis = format!(
        r#"{{"roster_digest":"{}","run_id":"{run_id}","schema":"fquarry.steplog.genesis.v1"}}"#,
        roster_digest.as_str()
    );
    let mut prev = blake3_wire_digest(genesis.as_bytes());
    for rec in steps.iter_mut() {
        rec.run_id = run_id.to_string();
        rec.prev = prev;
        prev = blake3_wire_digest(&rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("step jcs"));
    }
    prev
}

/// B1, wire-decode path only: JSON decoding (the only way to obtain a `VerificationReport`
/// outside the crate besides `verify_bundle`) refuses a `Pass` retargeted at a never-verified
/// bundle with elevated scope and support. This guarded behaviour predates B1, so this test does
/// NOT fail if the B1 sealing is reverted; B1 itself is guarded by the `compile_fail` doctests on
/// `VerificationReport` and the in-crate `gates::verdict::tests` binding tests.
#[test]
fn b1_wire_decode_refuses_retargeted_pass_report() {
    let fix = build_valid_fixture(false);
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(matches!(*report.verdict(), GateVerdict::Pass(_)));
    assert_eq!(report.bundle_id(), Some(&fix.bundle.bundle_id));
    assert_eq!(report.producer_principal(), Some(&fix.bundle.producer));
    assert_eq!(
        report.verifier_principal(),
        &fix.trust_root.verifier_principal
    );
    assert_eq!(report.scope_label(), VerificationScopeLabel::LocalInScope);
    assert!(report.synthetic());

    // Control: the genuine report renders an exit-0 envelope.
    let env = build_verdict_envelope(report.clone(), TOY_GATE_CUT, blake3_wire_digest(b"build"))
        .expect("genuine Pass envelope");
    assert_eq!(env.exit, ExitCode::Ok);
    assert_eq!(env.status, Status::Ok);

    // Transplant attempt: keep the genuine Pass body, retarget every other field.
    let mut forged: Value =
        serde_json::from_slice(&to_jcs_bytes(&report, VERIFY_BUDGET).expect("report jcs"))
            .expect("report json");
    forged["bundle_id"] = Value::String(blake3_wire_digest(b"never-verified").to_string());
    forged["scope_label"] = Value::String("external trusted".to_string());
    forged["claimed_support"] = Value::String("external_empirical".to_string());
    forged["granted_support"] = Value::String("external_empirical".to_string());
    forged["synthetic"] = Value::Bool(false);
    let forged_bytes = serde_json::to_vec(&forged).expect("forged bytes");
    let err = from_strict_json::<VerificationReport>(&forged_bytes, VERIFY_BUDGET)
        .expect_err("retargeted Pass must not decode into a VerificationReport");
    assert!(
        err.to_string().contains("forged GateVerdict::Pass"),
        "unexpected error: {err}"
    );
    // The read-only DTO still decodes it, but `build_verdict_envelope` does not accept that type.
    let (decoded, _): (DecodedVerificationReport, _) =
        from_strict_json(&forged_bytes, VERIFY_BUDGET).expect("DTO decodes");
    assert!(matches!(decoded.verdict, DecodedGateVerdict::Pass { .. }));
}

/// B2: a witness signed as satisfied for run A cannot be replayed into bundle B, whose own
/// witness records a shortfall (`Pending`, exit 4). The replay must fail (exit 8), never pass.
#[test]
fn b2_coverage_witness_replayed_from_another_run_is_refused() {
    let ka = load_known_answers();

    // Bundle A (run `toy-run-001`): satisfied witness bound to A's step log -> Pass.
    let fix_a = build_valid_fixture(false);
    let report_a = verify_bundle(&fix_a.trust_root, &fix_a.bundle, &VerifyContext::default());
    assert!(matches!(*report_a.verdict(), GateVerdict::Pass(_)));

    // Bundle B (later run `toy-run-002`): its own authentic witness records a shortfall.
    let mut fix_b = build_valid_fixture(false);
    let head_b = rechain_steps(&mut fix_b.bundle.steps, "toy-run-002", &ka.roster_digest);
    fix_b.bundle.witness_payload.run_id = "toy-run-002".to_string();
    fix_b.bundle.witness_payload.step_log_head = head_b;
    fix_b.bundle.witness_payload.information_observed = ExactU128(1);
    bind_test_witness(&mut fix_b.bundle, &fix_b.witness_sk, "witness-key-1");
    sign_test_bundle(&mut fix_b.bundle, &fix_b.producer_sk, "producer-key-1");
    let report_b = verify_bundle(&fix_b.trust_root, &fix_b.bundle, &VerifyContext::default());
    assert!(matches!(*report_b.verdict(), GateVerdict::Pending { .. }));
    assert_eq!(report_b.verdict().exit_code(), ExitCode::Degraded);

    // Replay A's satisfied witness into B and re-sign B as the producer would.
    let mut replay = fix_b.bundle.clone();
    replay.witness_payload = fix_a.bundle.witness_payload.clone();
    replay.coverage_witness = fix_a.bundle.coverage_witness.clone();
    sign_test_bundle(&mut replay, &fix_b.producer_sk, "producer-key-1");
    let report = verify_bundle(&fix_b.trust_root, &replay, &VerifyContext::default());
    assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { ref detail },
                ..
            } if detail.contains("not bound to this run") && detail.contains("run_id")
        ),
        "got {:?}",
        report.verdict()
    );

    // Same run_id, different step log (one record changed, chain recomputed): head mismatch.
    let mut same_id = fix_a.bundle.clone();
    same_id.steps[1].duration_ms = ExactU128(7);
    rechain_steps(&mut same_id.steps, &ka.run_id, &ka.roster_digest);
    sign_test_bundle(&mut same_id, &fix_a.producer_sk, "producer-key-1");
    let report = verify_bundle(&fix_a.trust_root, &same_id, &VerifyContext::default());
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { ref detail },
                ..
            } if detail.contains("not bound to this run") && detail.contains("step_log_head")
        ),
        "got {:?}",
        report.verdict()
    );
}

/// B2 content binding, independent derivation: the witness signs BLAKE3 over the JCS of the
/// bundle JSON minus `bundle_id`, `signature`, `coverage_witness` and `witness_payload`, plus
/// `content_schema` (derived here from the serialized bundle, not from `content_payload()`).
fn independent_content_digest(bundle: &VerifyBundle) -> WireDigest {
    let mut value: Value = serde_json::from_slice(
        &bundle
            .to_canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("bundle jcs"),
    )
    .expect("bundle json");
    let map = value.as_object_mut().expect("bundle object");
    for key in [
        "bundle_id",
        "signature",
        "coverage_witness",
        "witness_payload",
    ] {
        assert!(map.remove(key).is_some(), "bundle JSON lacks `{key}`");
    }
    map.insert(
        "content_schema".to_string(),
        Value::String("fquarry.verify_bundle.content.v1".to_string()),
    );
    blake3_wire_digest(&to_jcs_bytes(&value, VERIFY_BUDGET).expect("content jcs"))
}

/// B2 (round 2): a witness AND step log lifted from passing bundle A into bundle B, whose
/// content differs (new pins and clean-build source tree) and whose own authentic witness
/// records a shortfall, must be refused (exit 8). A's run binding and the rerun both check out,
/// so only the witness's `bundle_content_digest` can refuse it.
#[test]
fn b2_witness_and_steps_transplanted_into_bundle_with_other_content_are_refused() {
    let ka = load_known_answers();

    // Bundle A: Pass. Its witness signs A's content digest, derived independently here.
    let fix_a = build_valid_fixture(false);
    assert_eq!(
        fix_a.bundle.witness_payload.bundle_content_digest,
        independent_content_digest(&fix_a.bundle)
    );
    let report_a = verify_bundle(&fix_a.trust_root, &fix_a.bundle, &VerifyContext::default());
    assert!(matches!(*report_a.verdict(), GateVerdict::Pass(_)));

    // Bundle B: a later run with new pinned components and a new clean-build source tree
    // (`clean_input_manifest` recomputed); its own authentic witness records a shortfall.
    let mut fix_b = build_valid_fixture(false);
    fix_b.bundle.pins.components[0].commit = "fedcba9876543210fedcba9876543210fedcba98".to_string();
    fix_b.bundle.pins.components[0].binary_digest =
        Some(blake3_wire_digest(b"fquarry-verify-bin-b"));
    let manifest = fix_b
        .bundle
        .clean_build_manifest
        .as_mut()
        .expect("fixture manifest");
    manifest.source_tree = blake3_wire_digest(b"clean-source-tree-b");
    fix_b.bundle.runner.clean_input_manifest = Some(manifest.digest().expect("manifest digest"));
    let head_b = rechain_steps(&mut fix_b.bundle.steps, "toy-run-002", &ka.roster_digest);
    fix_b.bundle.witness_payload.run_id = "toy-run-002".to_string();
    fix_b.bundle.witness_payload.step_log_head = head_b;
    fix_b.bundle.witness_payload.information_observed = ExactU128(1);
    bind_test_witness(&mut fix_b.bundle, &fix_b.witness_sk, "witness-key-1");
    sign_test_bundle(&mut fix_b.bundle, &fix_b.producer_sk, "producer-key-1");
    let report_b = verify_bundle(&fix_b.trust_root, &fix_b.bundle, &VerifyContext::default());
    assert!(
        matches!(*report_b.verdict(), GateVerdict::Pending { .. }),
        "got {:?}",
        report_b.verdict()
    );

    // Transplant A's steps, witness and witness digest into B; recompute bundle_id and re-sign
    // B as the producer.
    let mut transplant = fix_b.bundle.clone();
    transplant.steps = fix_a.bundle.steps.clone();
    transplant.witness_payload = fix_a.bundle.witness_payload.clone();
    transplant.coverage_witness = fix_a.bundle.coverage_witness.clone();
    sign_test_bundle(&mut transplant, &fix_b.producer_sk, "producer-key-1");
    assert_ne!(transplant.bundle_id, fix_a.bundle.bundle_id);
    let report = verify_bundle(&fix_b.trust_root, &transplant, &VerifyContext::default());
    assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { ref detail },
                ..
            } if detail.contains("not bound to this bundle's content")
        ),
        "got {:?}",
        report.verdict()
    );
}

/// B2 (round 2): a step log whose logged output digest contradicts the bundle's declared (and
/// rerun-matched) output of the same name is refused, even when the witness attests exactly
/// that bundle.
#[test]
fn b2_step_log_output_digest_contradicting_bundle_outputs_is_refused() {
    let ka = load_known_answers();
    let mut fix = build_valid_fixture(false);
    let name = ka.expected_outputs[1].name.clone();
    assert!(fix.bundle.steps[1].output_digests.contains_key(&name));
    fix.bundle.steps[1]
        .output_digests
        .insert(name.clone(), blake3_wire_digest(b"some-other-output"));
    let head = rechain_steps(&mut fix.bundle.steps, &ka.run_id, &ka.roster_digest);
    fix.bundle.witness_payload.step_log_head = head;
    bind_test_witness(&mut fix.bundle, &fix.witness_sk, "witness-key-1");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { ref failure },
                ..
            } if failure.kind == StepLogFailureKind::OutputDigestMismatch
                && failure.first_failure_index == 1
                && failure.detail.contains(&name)
        ),
        "got {:?}",
        report.verdict()
    );
}

/// S2: the witness schema tag moved to `v2` with the binding fields; a witness still tagged
/// `fquarry.coverage_witness.v1` (otherwise valid, freshly signed and bound) is refused.
#[test]
fn s2_coverage_witness_schema_is_v2_and_v1_is_refused() {
    assert_eq!(COVERAGE_WITNESS_SCHEMA_V2, "fquarry.coverage_witness.v2");
    let mut fix = build_valid_fixture(false);
    assert_eq!(
        fix.bundle.witness_payload.schema,
        "fquarry.coverage_witness.v2"
    );
    fix.bundle.witness_payload.schema = "fquarry.coverage_witness.v1".to_string();
    bind_test_witness(&mut fix.bundle, &fix.witness_sk, "witness-key-1");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { ref detail },
                ..
            } if detail.contains("unsupported coverage witness schema")
        ),
        "got {:?}",
        report.verdict()
    );
}

/// B3: isolates the witness != producer check. The producer's principal HAS a registered
/// witness key (distinct key bytes, so the trust root stays valid) and signs a structurally
/// valid witness with it; only the `witness_principal != producer` check can refuse it.
#[test]
fn b3_witness_principal_equal_to_producer_refused_even_with_registered_witness_key() {
    let mut fix = build_valid_fixture(false);
    let producer_witness_sk = SigningKey::from_bytes(&[0x66u8; 32]);
    fix.trust_root
        .trusted_witness_keys
        .push(TrustedPrincipalKey {
            principal: fix.bundle.producer.clone(),
            key_id: "producer-witness-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_lower(&producer_witness_sk.verifying_key().to_bytes()),
        });
    fix.trust_root
        .validate()
        .expect("distinct key bytes keep the trust root valid");

    fix.bundle.witness_payload.witness_principal = fix.bundle.producer.clone();
    sign_test_witness(
        &mut fix.bundle.witness_payload,
        &producer_witness_sk,
        "producer-witness-key-1",
    );
    fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

    let report = verify_bundle(&fix.trust_root, &fix.bundle, &VerifyContext::default());
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::WitnessInvalid { ref detail },
                ..
            } if detail.contains("cannot equal bundle producer")
        ),
        "got {:?}",
        report.verdict()
    );
}

/// M1: an integrity failure always wins over a witnessed shortfall (`Fail` exit 8, not exit 4).
#[test]
fn m1_integrity_failure_wins_over_witnessed_shortfall() {
    let shortfall = |fix: &mut UnitFixture| {
        fix.bundle.witness_payload.information_observed = ExactU128(1);
        sign_test_witness(
            &mut fix.bundle.witness_payload,
            &fix.witness_sk,
            "witness-key-1",
        );
        fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().unwrap();
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    };

    // Control: an honest bundle with a shortfall witness is Pending (exit 4).
    let mut honest = build_valid_fixture(false);
    shortfall(&mut honest);
    let report = verify_bundle(
        &honest.trust_root,
        &honest.bundle,
        &VerifyContext::default(),
    );
    assert!(matches!(*report.verdict(), GateVerdict::Pending { .. }));

    // Forged output digest + shortfall witness -> Fail { RerunOutputMismatch } (exit 8).
    let mut forged = build_valid_fixture(false);
    forged.bundle.outputs[1].digest = WireDigest::parse_hex(&"0".repeat(64)).unwrap();
    shortfall(&mut forged);
    let report = verify_bundle(
        &forged.trust_root,
        &forged.bundle,
        &VerifyContext::default(),
    );
    assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::RerunOutputMismatch { .. },
                ..
            }
        ),
        "got {:?}",
        report.verdict()
    );

    // Broken step-log hash link + shortfall witness -> Fail { StepCoverage } (exit 8).
    let mut tampered = build_valid_fixture(false);
    tampered.bundle.steps[2].prev = blake3_wire_digest(b"tampered-prev");
    shortfall(&mut tampered);
    let report = verify_bundle(
        &tampered.trust_root,
        &tampered.bundle,
        &VerifyContext::default(),
    );
    assert_eq!(report.verdict().exit_code(), ExitCode::VerificationFailure);
    assert!(
        matches!(
            *report.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { ref failure },
                ..
            } if failure.kind == StepLogFailureKind::BrokenHashLink
        ),
        "got {:?}",
        report.verdict()
    );
}

/// M2: a trust root whose parent directory is group- or world-writable (including sticky
/// `1777`, as in `/tmp`) is refused with exit 7, even though the file itself is 0600 and owned
/// by the verifier. Owner mismatches are covered by the two `m2_..._owned_by_another_uid_...`
/// tests below; the `(dev, ino)` swap check by the in-crate unit test
/// `gates::trust_root::tests::trust_root_swapped_between_lstat_and_open_is_refused`.
#[cfg(unix)]
#[test]
fn m2_trust_root_in_group_or_world_writable_directory_is_refused_exit_7() {
    use std::os::unix::fs::PermissionsExt;

    let fix = build_valid_fixture(false);
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().join("verifier");
    fs::create_dir(&dir).expect("mkdir verifier");
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
    let trust_path = dir.join("trust_root.json");
    fs::write(
        &trust_path,
        fix.trust_root
            .to_canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("encode trust root"),
    )
    .expect("write trust root");
    fs::set_permissions(&trust_path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");
    let bundle_path = tmp.path().join("bundle.json");
    fs::write(
        &bundle_path,
        fix.bundle
            .to_canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("encode bundle"),
    )
    .expect("write bundle");

    // Control: verifier-owned 0700 directory loads and passes.
    let ok = verify_bundle_file(&trust_path, &bundle_path, &VerifyContext::default())
        .expect("custody-safe trust root loads");
    assert!(matches!(*ok.verdict(), GateVerdict::Pass(_)));

    for mode in [0o770, 0o707, 0o1777] {
        fs::set_permissions(&dir, fs::Permissions::from_mode(mode)).expect("chmod dir");
        let err = verify_bundle_file(&trust_path, &bundle_path, &VerifyContext::default())
            .expect_err("writable parent directory must be refused");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).expect("restore dir");
        assert!(
            matches!(err, VerifyError::PermissionDenied(ref msg) if msg.contains("directory")),
            "mode {mode:o}: {err}"
        );
        assert_eq!(err.exit_code(), ExitCode::SafetyOrAuthDenied);
    }
}

/// Effective uid of this test process: the owner the kernel stamps on a directory it creates.
#[cfg(unix)]
fn test_process_uid(fresh_dir: &Path) -> u32 {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(fresh_dir).expect("stat fresh dir").uid()
}

/// Existing root-owned, regular, not group- or world-writable system files whose parent
/// directory is root-owned and not group- or world-writable (checked, not assumed).
#[cfg(unix)]
fn root_owned_system_files() -> Vec<PathBuf> {
    use std::os::unix::fs::MetadataExt;
    [
        "/etc/hosts",
        "/etc/passwd",
        "/etc/group",
        "/etc/services",
        "/etc/protocols",
    ]
    .iter()
    .map(PathBuf::from)
    .filter(|p| {
        let (Ok(link), Ok(parent)) = (fs::symlink_metadata(p), fs::metadata("/etc")) else {
            return false;
        };
        link.file_type().is_file()
            && link.uid() == 0
            && link.mode() & 0o022 == 0
            && parent.uid() == 0
            && parent.mode() & 0o022 == 0
    })
    .collect()
}

/// Write the valid fixture bundle next to the trust root under test; returns its path.
#[cfg(unix)]
fn write_fixture_bundle(dir: &Path) -> PathBuf {
    let fix = build_valid_fixture(false);
    let bundle_path = dir.join("bundle.json");
    fs::write(
        &bundle_path,
        fix.bundle
            .to_canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("encode bundle"),
    )
    .expect("write bundle");
    bundle_path
}

/// M2: the trust root's PARENT DIRECTORY owned by another uid is refused with exit 7 by the
/// parent-owner check. As non-root, an existing root-owned file in root-owned `/etc` is used;
/// as root, a 0755 directory `chown`ed to uid 65534 holding a root-owned 0600 trust root. The
/// assertion names the directory, so it fails if only the file-owner check remained.
#[cfg(unix)]
#[test]
fn m2_trust_root_parent_directory_owned_by_another_uid_is_refused_exit_7() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().expect("tempdir");
    let my_uid = test_process_uid(tmp.path());
    let (trust_path, foreign_uid) = if my_uid == 0 {
        let dir = tmp.path().join("foreign_dir");
        fs::create_dir(&dir).expect("mkdir");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).expect("chmod 0755");
        let path = dir.join("trust_root.json");
        let fix = build_valid_fixture(false);
        fs::write(
            &path,
            fix.trust_root
                .to_canonical_jcs_bytes(VERIFY_BUDGET)
                .expect("encode trust root"),
        )
        .expect("write trust root");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");
        std::os::unix::fs::chown(&dir, Some(65534), None).unwrap_or_else(|e| {
            panic!("NOT RUN [bd-013/m2]: running as root but cannot chown a directory to uid 65534: {e}")
        });
        (path, 65534)
    } else {
        let Some(path) = root_owned_system_files().into_iter().next() else {
            panic!(
                "NOT RUN [bd-013/m2]: no root-owned system file in a root-owned, non-writable /etc on this host"
            );
        };
        (path, 0)
    };

    let err = load_trust_root(&trust_path, VERIFY_BUDGET)
        .expect_err("trust root under a foreign-owned directory must be refused");
    assert!(
        matches!(err, TrustRootLoadError::PermissionDenied(ref m)
            if m.contains("directory") && m.contains(&format!("owned by uid {foreign_uid},"))),
        "{err:?}"
    );
    let bundle_path = write_fixture_bundle(tmp.path());
    let err = verify_bundle_file(&trust_path, &bundle_path, &VerifyContext::default())
        .expect_err("refused through the CLI path too");
    assert!(matches!(err, VerifyError::PermissionDenied(_)), "{err}");
    assert_eq!(err.exit_code(), ExitCode::SafetyOrAuthDenied);
}

/// M2: the trust root FILE owned by another uid, inside a verifier-owned 0700 directory, is
/// refused with exit 7 by the file-owner check (`fstat` on the opened handle). As root, a
/// valid 0600 trust root is `chown`ed to uid 65534. As non-root, an existing root-owned system
/// file is hard-linked into a fresh verifier-owned directory (the same root-owned inode, as a
/// relinking attacker would place it); if no such link can be made here the test fails with
/// NOT RUN rather than passing.
#[cfg(unix)]
#[test]
fn m2_trust_root_file_owned_by_another_uid_is_refused_exit_7() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let tmp = tempfile::tempdir().expect("tempdir");
    let my_uid = test_process_uid(tmp.path());
    let mut link_dirs = Vec::new();
    let (trust_path, foreign_uid) = if my_uid == 0 {
        let path = tmp.path().join("trust_root.json");
        let fix = build_valid_fixture(false);
        fs::write(
            &path,
            fix.trust_root
                .to_canonical_jcs_bytes(VERIFY_BUDGET)
                .expect("encode trust root"),
        )
        .expect("write trust root");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");
        std::os::unix::fs::chown(&path, Some(65534), None).unwrap_or_else(|e| {
            panic!("NOT RUN [bd-013/m2]: running as root but cannot chown a file to uid 65534: {e}")
        });
        (path, 65534)
    } else {
        let mut attempts = Vec::new();
        let mut found = None;
        'outer: for source in root_owned_system_files() {
            for base in [
                std::env::temp_dir(),
                PathBuf::from("/tmp"),
                PathBuf::from("/var/tmp"),
            ] {
                let Ok(dir) = tempfile::Builder::new()
                    .prefix("fq_bd013_m2_")
                    .tempdir_in(&base)
                else {
                    continue;
                };
                fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700))
                    .expect("chmod 0700");
                let link = dir.path().join("trust_root.json");
                match fs::hard_link(&source, &link) {
                    Ok(()) => {
                        let owner = fs::symlink_metadata(&link).expect("stat link").uid();
                        found = Some((link, owner));
                        link_dirs.push(dir);
                        break 'outer;
                    }
                    Err(e) => {
                        attempts.push(format!("{} -> {}: {e}", source.display(), base.display()))
                    }
                }
            }
        }
        found.unwrap_or_else(|| {
            panic!(
                "NOT RUN [bd-013/m2]: not root, and no root-owned file could be hard-linked into a verifier-owned directory (attempts: {attempts:?})"
            )
        })
    };
    assert_ne!(foreign_uid, my_uid);

    let err = load_trust_root(&trust_path, VERIFY_BUDGET)
        .expect_err("foreign-owned trust root file must be refused");
    assert!(
        matches!(err, TrustRootLoadError::PermissionDenied(ref m)
            if !m.contains("directory") && m.contains(&format!("is owned by uid {foreign_uid},"))),
        "{err:?}"
    );
    let bundle_path = write_fixture_bundle(tmp.path());
    let err = verify_bundle_file(&trust_path, &bundle_path, &VerifyContext::default())
        .expect_err("refused through the CLI path too");
    assert!(matches!(err, VerifyError::PermissionDenied(_)), "{err}");
    assert_eq!(err.exit_code(), ExitCode::SafetyOrAuthDenied);
    drop(link_dirs);
}
