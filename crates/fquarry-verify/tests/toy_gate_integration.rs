//! Compiled-binary integration tests for `fquarry-verify`
//! (BD-013 AC 1, AC 2, AC 6, AC 7, AC 10, AC 12, and review #40740 findings 1, 5, 6, 7, 12, 14).

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BUNDLE_SCHEMA_V1, BundleSignature, CleanBuildManifest, FixtureProvenance, GateId,
    IndependenceClaim, OracleRef, OutputDigest, PinSet, PinnedComponent, PinnedInput, PrincipalId,
    RunnerKind, RunnerReceipt, StorageRef, ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, StepLogFailureKind, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest,
};
use fquarry_verify::gates::trust_root::{
    ExternalProvenanceRef, RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1,
    TrustRoot, TrustedPrincipalKey, TypedArgRule,
};
use fquarry_verify::gates::verdict::{
    DecodedGateVerdict, DecodedVerificationReport, EvidenceSupportLevel, FQUARRY_REF_235,
    FQUARRY_REF_301, FQUARRY_REF_492, Ineligibility, OperatingCharacteristic,
    VerificationScopeLabel, VerifyFailure,
};
use fquarry_verify::known_answers::{
    TOY_GATE_CUT, TOY_GATE_ID, TOY_GATE_ROSTER_ID, TOY_GATE_STEPS, blake3_wire_digest,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::envelope::{Envelope, ExitCode, Status, decode_envelope_strict};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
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
struct ExpectedControl {
    verdict: String,
    exit_code: u8,
}

#[derive(Deserialize)]
struct ToyKnownAnswers {
    run_id: String,
    input: ToyFixtureInput,
    expected_outputs: Vec<OutputDigest>,
    roster_digest: WireDigest,
    genesis_prev_toy_run_001: WireDigest,
    pinned_inputs_vec_digest: WireDigest,
    mutated_controls_digest: WireDigest,
    oracle_derivation_digest: WireDigest,
    expected_controls: BTreeMap<String, ExpectedControl>,
}

fn load_known_answers() -> ToyKnownAnswers {
    let raw = include_str!("fixtures/toy_gate_known_answers.json");
    serde_json::from_str(raw).expect("parse toy_gate_known_answers.json")
}

fn bin_path() -> &'static str {
    env!("CARGO_BIN_EXE_fquarry-verify")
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

fn sign_test_witness(witness: &mut CoverageWitness, witness_sk: &SigningKey, key_id: &str) {
    let preimage = witness.signing_preimage().expect("witness preimage");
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
    .expect("toy roster")
}

fn chain_steps(
    run_id: &str,
    roster: &VerifierStepRoster,
    step_cut_pairs: &[(&str, &str)],
    ka: &ToyKnownAnswers,
) -> Vec<VerifierStepRecord> {
    let roster_digest = compute_roster_digest(roster, VERIFY_BUDGET).expect("roster digest");
    let mut prev = compute_genesis_prev(run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut out = Vec::with_capacity(step_cut_pairs.len());
    for (idx, &(step_name, cut)) in step_cut_pairs.iter().enumerate() {
        let mut detail = BTreeMap::new();
        detail.insert("cut".to_string(), Value::String(cut.to_string()));
        let mut output_digests = BTreeMap::new();
        if let Some(found) = ka.expected_outputs.iter().find(|o| o.name == step_name) {
            output_digests.insert(found.name.clone(), found.digest.clone());
        }
        let rec = VerifierStepRecord {
            run_id: run_id.to_string(),
            step: step_name.to_string(),
            world: WorldRef::Replay,
            command: format!("toy-gate-v1 --step {step_name}"),
            argv_digest: blake3_wire_digest(step_name.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(2),
            output_digests,
            detail,
            seq: ExactU128(idx as u128),
            prev,
        };
        let jcs = rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("rec jcs");
        prev = blake3_wire_digest(&jcs);
        out.push(rec);
    }
    out
}

struct FixtureSet {
    ka: ToyKnownAnswers,
    trust_root: TrustRoot,
    bundle: VerifyBundle,
    producer_sk: SigningKey,
    witness_sk: SigningKey,
    authority_sk: SigningKey,
    roster: VerifierStepRoster,
}

fn build_fixture(external_provenance: bool, source_tree_digest: WireDigest) -> FixtureSet {
    let ka = load_known_answers();
    let producer_sk = SigningKey::from_bytes(&[0x7Au8; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x3Cu8; 32]);
    let authority_sk = SigningKey::from_bytes(&[0xB1u8; 32]);
    let producer_pk_hex = hex_lower(&producer_sk.verifying_key().to_bytes());
    let witness_pk_hex = hex_lower(&witness_sk.verifying_key().to_bytes());
    let producer_id = PrincipalId::new("fquarry-producer-local").expect("producer");
    let verifier_id = PrincipalId::new("fquarry-verifier-local").expect("verifier");
    let witness_id = PrincipalId::new("witness-clock-01").expect("witness");

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: source_tree_digest,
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
    assert_eq!(
        compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest"),
        ka.roster_digest
    );
    assert_eq!(
        compute_genesis_prev(&ka.run_id, &ka.roster_digest, VERIFY_BUDGET).expect("genesis"),
        ka.genesis_prev_toy_run_001
    );

    let expected_steps: Vec<ExpectedStep> = TOY_GATE_STEPS
        .iter()
        .map(|&s| ExpectedStep {
            step: s.to_string(),
            expected_cut: TOY_GATE_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(TOY_GATE_ID).expect("gate"),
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
        trust_root_id: "trust-root-bd013-it".to_string(),
        verifier_principal: verifier_id,
        external_provenance: if external_provenance {
            Some(ExternalProvenanceRef {
                authority: "owner-offline-ceremony".to_string(),
                key_ceremony_digest: blake3_wire_digest(b"owner-ceremony-01"),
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
    if external_provenance {
        sign_test_trust_root(&mut trust_root, &authority_sk, "authority-key-1");
    }
    trust_root.validate().expect("trust root valid");

    let pairs: Vec<(&str, &str)> = TOY_GATE_STEPS.iter().map(|&s| (s, TOY_GATE_CUT)).collect();
    let steps = chain_steps(&ka.run_id, &roster, &pairs, &ka);
    let step_log_head = blake3_wire_digest(
        &steps
            .last()
            .expect("non-empty steps")
            .canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("last step jcs"),
    );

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
        step_log_head,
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
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify-pinned-bin")),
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

    FixtureSet {
        ka,
        trust_root,
        bundle,
        producer_sk,
        witness_sk,
        authority_sk,
        roster,
    }
}

fn write_trust_and_bundle(
    dir: &Path,
    trust_root: &TrustRoot,
    bundle: &VerifyBundle,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let trust_path = dir.join("trust_root.json");
    let bundle_path = dir.join("bundle.json");
    let trust_bytes = trust_root
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("encode trust root");
    let bundle_bytes = bundle
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("encode bundle");
    fs::write(&trust_path, trust_bytes).expect("write trust root");
    fs::write(&bundle_path, bundle_bytes).expect("write bundle");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&trust_path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");
        // `tempfile::tempdir()` takes its mode from the umask: under umask 0002 (as on some rch
        // workers) the directory is group-writable and the M2 parent-directory custody check
        // rightly refuses the trust root (exit 7). Make the verifier's directory custody-safe.
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).expect("chmod dir 0700");
    }
    (trust_path, bundle_path)
}

fn run_cli(args: &[&str]) -> (i32, Envelope<DecodedVerificationReport>) {
    let out: Output = Command::new(bin_path())
        .args(args)
        .output()
        .expect("spawn fquarry-verify");
    let code = out.status.code().expect("exit code");
    assert_ne!(code, 1, "FMT-ENV-1 forbids exit code 1");
    let (env, _): (Envelope<DecodedVerificationReport>, _) =
        decode_envelope_strict(&out.stdout, VERIFY_BUDGET).unwrap_or_else(|e| {
            panic!(
                "invalid FMT-ENV-1 stdout ({e}): {}",
                String::from_utf8_lossy(&out.stdout)
            )
        });
    assert_eq!(env.flags, NoClaimFlags::FALSE);
    assert_eq!(env.exit.as_u8() as i32, code);
    (code, env)
}

fn assert_expected_control(
    ka: &ToyKnownAnswers,
    key: &str,
    observed_code: i32,
    observed_verdict: &str,
) {
    let exp = ka
        .expected_controls
        .get(key)
        .unwrap_or_else(|| panic!("missing expected_controls key `{key}`"));
    assert_eq!(observed_code, exp.exit_code as i32, "control `{key}` exit");
    assert_eq!(observed_verdict, exp.verdict, "control `{key}` verdict");
}

#[test]
fn positive_toy_gate_local_and_authority_authenticated_passes_ac1_ac6() {
    let fix = build_fixture(true, blake3_wire_digest(b"clean-src-tree"));
    let tmp = tempfile::tempdir().expect("tempdir");
    let (trust_path, bundle_path) =
        write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);

    // 1. Without out-of-band --authority-key: stays "local in scope" (Critical #5).
    let (code_local, env_local) = run_cli(&[
        "bundle",
        "--trust",
        trust_path.to_str().unwrap(),
        "--json",
        bundle_path.to_str().unwrap(),
    ]);
    assert_expected_control(&fix.ka, "positive_toy_gate", code_local, "Pass");
    assert_eq!(env_local.status, Status::Ok);
    assert!(env_local.synthetic);
    let report_local = env_local.data.expect("report payload");
    assert_eq!(
        report_local.scope_label,
        VerificationScopeLabel::LocalInScope
    );
    assert_eq!(
        report_local.granted_support,
        EvidenceSupportLevel::LocalDeterministicControl
    );

    // 2. With out-of-band --authority-key matching Ed25519 signature: elevates to "external trusted".
    let auth_pk_hex = hex_lower(&fix.authority_sk.verifying_key().to_bytes());
    let (code, env) = run_cli(&[
        "bundle",
        "--trust",
        trust_path.to_str().unwrap(),
        "--authority-key",
        &auth_pk_hex,
        "--json",
        bundle_path.to_str().unwrap(),
    ]);
    assert_expected_control(&fix.ka, "positive_toy_gate", code, "Pass");
    assert_eq!(env.status, Status::Ok);
    assert!(env.synthetic);
    let report = env.data.expect("report payload");
    assert_eq!(report.scope_label, VerificationScopeLabel::ExternalTrusted);
    assert_eq!(
        report.granted_support,
        EvidenceSupportLevel::ExternalDeterministicControl
    );
    match report.verdict {
        DecodedGateVerdict::Pass {
            oc:
                OperatingCharacteristic::Deterministic {
                    expected_roster,
                    mutated_controls,
                },
            independent_rerun,
        } => {
            assert_eq!(expected_roster, fix.ka.roster_digest);
            assert_eq!(mutated_controls, fix.ka.mutated_controls_digest);
            assert!(independent_rerun.as_str().starts_with("rcpt:verify:"));
        }
        other => panic!("expected DecodedGateVerdict::Pass, got {other:?}"),
    }
}

/// Planted-negative test for Critical #1: `--verifier-principal` CLI flag MUST NOT exist
/// and CANNOT bypass INV-VERIFY-1 (`producer != verifier`).
#[test]
fn critical_1_cli_cannot_override_verifier_principal_to_bypass_same_principal() {
    let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
    fix.trust_root.verifier_principal = fix.bundle.producer.clone();
    let tmp = tempfile::tempdir().expect("tempdir");
    let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);

    // Attempting `--verifier-principal bob` MUST be rejected as usage error exit 2 (FQUARRY-REF-492).
    let (code2, env2) = run_cli(&[
        "bundle",
        "--trust",
        tp.to_str().unwrap(),
        "--verifier-principal",
        "bob",
        bp.to_str().unwrap(),
    ]);
    assert_eq!(code2, 2);
    assert_eq!(env2.status, Status::UsageRefused);
    assert_eq!(env2.refusal.as_ref().unwrap().code, FQUARRY_REF_492);

    // Verifying normally against that trust root MUST emit Ineligible { SamePrincipal } (exit 8).
    let (code8, env8) = run_cli(&[
        "bundle",
        "--trust",
        tp.to_str().unwrap(),
        bp.to_str().unwrap(),
    ]);
    assert_expected_control(&fix.ka, "ineligible_same_principal", code8, "Ineligible");
    assert!(matches!(
        env8.data.unwrap().verdict,
        DecodedGateVerdict::Ineligible {
            why: Ineligibility::SamePrincipal { .. }
        }
    ));
}

#[test]
fn all_roster_runner_principal_output_and_bundle_id_negative_controls_fail_exit_8_ac2() {
    let tmp = tempfile::tempdir().expect("tempdir");

    // 1. Omitted step
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps = chain_steps(
            &fix.ka.run_id,
            &fix.roster,
            &[
                (TOY_GATE_STEPS[0], TOY_GATE_CUT),
                (TOY_GATE_STEPS[2], TOY_GATE_CUT),
            ],
            &fix.ka,
        );
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "omitted_step", code, "Fail");
        match env.data.unwrap().verdict {
            DecodedGateVerdict::Fail {
                first_failure,
                reason: VerifyFailure::StepCoverage { failure: f },
            } => {
                assert_eq!(first_failure, "toy_step_02_exact_balance");
                assert_eq!(f.kind, StepLogFailureKind::OmittedStep);
                assert_eq!(f.first_failure_index, 1);
            }
            other => panic!("expected OmittedStep Fail, got {other:?}"),
        }
    }

    // 2. Reordered step
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps = chain_steps(
            &fix.ka.run_id,
            &fix.roster,
            &[
                (TOY_GATE_STEPS[0], TOY_GATE_CUT),
                (TOY_GATE_STEPS[2], TOY_GATE_CUT),
                (TOY_GATE_STEPS[1], TOY_GATE_CUT),
            ],
            &fix.ka,
        );
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "reordered_step", code, "Fail");
        match env.data.unwrap().verdict {
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } => {
                assert_eq!(f.kind, StepLogFailureKind::ReorderedStep);
                assert_eq!(f.first_failure_index, 1);
            }
            other => panic!("expected ReorderedStep Fail, got {other:?}"),
        }
    }

    // 3. Duplicate step
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps = chain_steps(
            &fix.ka.run_id,
            &fix.roster,
            &[
                (TOY_GATE_STEPS[0], TOY_GATE_CUT),
                (TOY_GATE_STEPS[0], TOY_GATE_CUT),
                (TOY_GATE_STEPS[1], TOY_GATE_CUT),
                (TOY_GATE_STEPS[2], TOY_GATE_CUT),
            ],
            &fix.ka,
        );
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "duplicate_step", code, "Fail");
        match env.data.unwrap().verdict {
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } => {
                assert_eq!(f.kind, StepLogFailureKind::DuplicateStep);
                assert_eq!(f.first_failure_index, 1);
            }
            other => panic!("expected DuplicateStep Fail, got {other:?}"),
        }
    }

    // 4. Wrong cut
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps = chain_steps(
            &fix.ka.run_id,
            &fix.roster,
            &[
                (TOY_GATE_STEPS[0], TOY_GATE_CUT),
                (TOY_GATE_STEPS[1], "m0-wrong-cut-999"),
                (TOY_GATE_STEPS[2], TOY_GATE_CUT),
            ],
            &fix.ka,
        );
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "wrong_cut", code, "Fail");
        match env.data.unwrap().verdict {
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } => {
                assert_eq!(f.kind, StepLogFailureKind::WrongCut);
                assert_eq!(f.first_failure_index, 1);
            }
            other => panic!("expected WrongCut Fail, got {other:?}"),
        }
    }

    // 5. Extra step
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps = chain_steps(
            &fix.ka.run_id,
            &fix.roster,
            &[
                (TOY_GATE_STEPS[0], TOY_GATE_CUT),
                (TOY_GATE_STEPS[1], TOY_GATE_CUT),
                (TOY_GATE_STEPS[2], TOY_GATE_CUT),
                ("toy_step_04_unregistered", TOY_GATE_CUT),
            ],
            &fix.ka,
        );
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "extra_step", code, "Fail");
        match env.data.unwrap().verdict {
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } => {
                assert_eq!(f.kind, StepLogFailureKind::ExtraStep);
                assert_eq!(f.first_failure_index, 3);
            }
            other => panic!("expected ExtraStep Fail, got {other:?}"),
        }
    }

    // 6. Unregistered runner
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.runner.host = "unregistered-host-99.local".to_string();
        if let Some(ref mut cbm) = fix.bundle.clean_build_manifest {
            cbm.runner.host = "unregistered-host-99.local".to_string();
            fix.bundle.runner.clean_input_manifest = Some(cbm.digest().expect("cbm digest"));
        }
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "unregistered_runner", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::UnregisteredRunner { .. },
                ..
            }
        ));
    }

    // 7. Substituted principal (wrong signing key AND unknown principal)
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        let rogue_sk = SigningKey::from_bytes(&[0x99u8; 32]);
        sign_test_bundle(&mut fix.bundle, &rogue_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "substituted_principal", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::SubstitutedPrincipal { .. },
                ..
            }
        ));

        fix.bundle.producer = PrincipalId::new("rogue-producer").expect("rogue");
        sign_test_bundle(&mut fix.bundle, &rogue_sk, "producer-key-1");
        let (tp2, bp2) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code2, env2) = run_cli(&[
            "bundle",
            "--trust",
            tp2.to_str().unwrap(),
            bp2.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "substituted_principal", code2, "Fail");
        assert!(matches!(
            env2.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::SubstitutedPrincipal { .. },
                ..
            }
        ));
    }

    // 8. Medium #14b: RerunOutputMismatch (tampered declared output digest).
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.outputs[1].digest = blake3_wire_digest(b"forged-output-digest");
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_eq!(code, 8);
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::RerunOutputMismatch { ref output_name, .. },
                ..
            } if output_name == "toy_step_02_exact_balance"
        ));
    }

    // 9. Medium #14b: BundleIdMismatch via CLI (mutate payload without recomputing bundle_id).
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.argv.push("--tampered".to_string());
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_eq!(code, 8);
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::BundleIdMismatch { .. },
                ..
            }
        ));
    }
}

#[test]
fn steplog_sequence_gap_reorder_duplicate_genesis_and_broken_hash_fail_exit_8_ac10() {
    let tmp = tempfile::tempdir().expect("tempdir");

    // 1. Sequence gap: seq = 0, 2, 3
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps[1].seq = ExactU128(2);
        fix.bundle.steps[2].seq = ExactU128(3);
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "steplog_sequence_gap", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } if f.kind == StepLogFailureKind::SequenceGap
        ));
    }

    // 2. Sequence reorder: seq = 0, 2, 1
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps[1].seq = ExactU128(2);
        fix.bundle.steps[2].seq = ExactU128(1);
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "steplog_sequence_reorder", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } if f.kind == StepLogFailureKind::SequenceReorder
        ));
    }

    // 3. Sequence duplicate: seq = 0, 0, 2
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps[1].seq = ExactU128(0);
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "steplog_sequence_duplicate", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } if f.kind == StepLogFailureKind::SequenceDuplicate
        ));
    }

    // 4. Broken genesis hash at step 0 (Medium #14b: `steps[0].prev` tampered).
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps[0].prev = blake3_wire_digest(b"tampered-genesis-prev");
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "steplog_broken_hash_link", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                first_failure,
                reason: VerifyFailure::StepCoverage { failure: f },
            } if first_failure == "toy_step_01_prepare_inputs"
                && f.kind == StepLogFailureKind::BrokenHashLink
                && f.first_failure_index == 0
        ));
    }

    // 5. Broken link hash at step 2.
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.steps[2].prev = blake3_wire_digest(b"tampered-prev-hash");
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "steplog_broken_hash_link", code, "Fail");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { failure: f },
                ..
            } if f.kind == StepLogFailureKind::BrokenHashLink && f.first_failure_index == 2
        ));
    }
}

#[test]
fn witnessed_information_shortfall_returns_pending_exit_4_never_pass_ac2() {
    let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
    fix.bundle.witness_payload.information_observed = ExactU128(2);
    sign_test_witness(
        &mut fix.bundle.witness_payload,
        &fix.witness_sk,
        "witness-key-1",
    );
    fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().expect("witness digest");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");

    let tmp = tempfile::tempdir().expect("tempdir");
    let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
    let (code, env) = run_cli(&[
        "bundle",
        "--trust",
        tp.to_str().unwrap(),
        bp.to_str().unwrap(),
    ]);
    assert_expected_control(&fix.ka, "witnessed_information_shortfall", code, "Pending");
    assert_eq!(env.status, Status::Degraded);
    assert!(!env.warnings.is_empty());
    // High #12d: next_actions must carry real paths, zero placeholder `<root-ref>`/`<bundle>`.
    assert!(env.next_actions.iter().all(|a| {
        a.argv
            .iter()
            .all(|t| !t.contains("<root-ref>") && !t.contains("<bundle>"))
    }));
    let report = env.data.expect("report");
    assert!(matches!(report.verdict, DecodedGateVerdict::Pending { .. }));
    assert_eq!(report.granted_support, EvidenceSupportLevel::None);
}

/// The `Pending` recovery action replays the scope-bearing `--source-tree` flag, so the
/// suggested rerun performs the same clean-tree check instead of silently dropping it.
#[test]
fn pending_next_action_replays_source_tree_flag() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let src_dir = tmp.path().join("clean_src");
    fs::create_dir_all(&src_dir).expect("mkdir clean_src");
    fs::write(src_dir.join("main.rs"), b"fn main() {}\n").expect("write main.rs");
    let mut files = BTreeMap::new();
    files.insert("main.rs".to_string(), blake3_wire_digest(b"fn main() {}\n"));
    let tree_digest = CleanBuildManifest::compute_source_tree_digest(&files).expect("tree digest");

    let mut fix = build_fixture(false, tree_digest);
    fix.bundle.witness_payload.information_observed = ExactU128(2);
    sign_test_witness(
        &mut fix.bundle.witness_payload,
        &fix.witness_sk,
        "witness-key-1",
    );
    fix.bundle.coverage_witness = fix.bundle.witness_payload.digest().expect("witness digest");
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
    let (tp, bp, src) = (
        tp.to_str().unwrap(),
        bp.to_str().unwrap(),
        src_dir.to_str().unwrap(),
    );

    let (code, env) = run_cli(&["bundle", "--trust", tp, "--source-tree", src, bp]);
    assert_eq!(code, 4);
    let rerun = &env
        .next_actions
        .first()
        .expect("pending recovery action")
        .argv;
    let expected: Vec<String> = [
        "fquarry-verify",
        "bundle",
        "--trust",
        tp,
        "--source-tree",
        src,
        bp,
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(rerun, &expected);
}

/// A non-UTF-8 argument is a usage refusal (exit 2 with an `FMT-ENV-1` envelope), never a
/// `std::env::args` panic (exit 101).
#[cfg(unix)]
#[test]
fn non_utf8_argument_is_usage_refusal_not_panic() {
    use std::os::unix::ffi::OsStrExt;
    let out = Command::new(bin_path())
        .arg("bundle")
        .arg(std::ffi::OsStr::from_bytes(b"bad-\xff-arg"))
        .output()
        .expect("spawn fquarry-verify");
    assert_eq!(
        out.status.code(),
        Some(2),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (env, _): (Envelope<DecodedVerificationReport>, _) =
        decode_envelope_strict(&out.stdout, VERIFY_BUDGET).expect("FMT-ENV-1 usage envelope");
    assert_eq!(env.status, Status::UsageRefused);
    assert_eq!(env.refusal.as_ref().unwrap().code, FQUARRY_REF_492);
}

#[test]
fn operational_exit_codes_missing_bundle_5_unreadable_trust_7_usage_2_ac2() {
    let fix = build_fixture(false, blake3_wire_digest(b"src"));
    let tmp = tempfile::tempdir().expect("tempdir");
    let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);

    // 1. Missing bundle file -> exit 5
    let missing = tmp.path().join("does-not-exist.json");
    let (code5, env5) = run_cli(&[
        "bundle",
        "--trust",
        tp.to_str().unwrap(),
        missing.to_str().unwrap(),
    ]);
    assert_expected_control(&fix.ka, "missing_bundle_file", code5, "OperationalError");
    assert_eq!(env5.status, Status::FoundationIoFailed);
    assert_eq!(env5.refusal.as_ref().unwrap().code, FQUARRY_REF_235);

    // 2. Usage error -> exit 2 + oversize unknown subcommand (64 KiB) stays exit 2 with truncated JSON (High #12c)
    let (code2, env2) = run_cli(&["bundle", bp.to_str().unwrap()]);
    assert_expected_control(&fix.ka, "usage_error", code2, "OperationalError");
    assert_eq!(env2.status, Status::UsageRefused);
    assert_eq!(env2.refusal.as_ref().unwrap().code, FQUARRY_REF_492);

    let big_subcmd = "z".repeat(64 * 1024);
    let (code2_big, env2_big) = run_cli(&[&big_subcmd]);
    assert_eq!(code2_big, 2);
    assert_eq!(env2_big.status, Status::UsageRefused);
    assert_eq!(env2_big.refusal.as_ref().unwrap().code, FQUARRY_REF_492);
    assert!(env2_big.refusal.as_ref().unwrap().why.len() < 1024);

    // 3. Unreadable / group-writable (0o664, Critical #5) / world-writable (0o666) trust root -> exit 7
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        for (label, mode) in [
            ("group_writable_0664", 0o664),
            ("world_writable_0666", 0o666),
        ] {
            let bad_trust = tmp.path().join(format!("trust_root_{label}.json"));
            fs::copy(&tp, &bad_trust).expect("copy trust root");
            fs::set_permissions(&bad_trust, fs::Permissions::from_mode(mode)).expect("chmod");
            let (code7, env7) = run_cli(&[
                "bundle",
                "--trust",
                bad_trust.to_str().unwrap(),
                bp.to_str().unwrap(),
            ]);
            fs::set_permissions(&bad_trust, fs::Permissions::from_mode(0o600)).expect("restore");
            assert_expected_control(&fix.ka, "unreadable_trust_root", code7, "OperationalError");
            assert_eq!(env7.status, Status::AuthorizationDenied);
            assert_eq!(env7.refusal.as_ref().unwrap().code, FQUARRY_REF_301);
        }
    }
}

/// Mode 0o000 unreadable trust root -> exit 7 (Medium #14a), split out of the operational-exit
/// test (B5) so it can never report `ok` without running. Root (or any DAC read-bypass
/// privilege, as on some rch workers) can read a 0o000 file, so the check cannot run there.
/// It is therefore `#[ignore]`d, which libtest reports visibly, and must be run explicitly as a
/// non-root OS user; if it is run where the bypass exists it FAILS with a NOT RUN reason
/// instead of passing.
#[cfg(unix)]
#[test]
#[ignore = "needs a non-root OS user (root bypasses chmod 0o000); run as non-root: cargo test -p fquarry-verify --test toy_gate_integration -- --ignored unreadable_0000"]
fn unreadable_0000_trust_root_exit_7_requires_non_root_user_ac2() {
    use std::os::unix::fs::PermissionsExt;

    let fix = build_fixture(false, blake3_wire_digest(b"src"));
    let tmp = tempfile::tempdir().expect("tempdir");
    let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);

    let unreadable = tmp.path().join("trust_root_unreadable.json");
    fs::copy(&tp, &unreadable).expect("copy trust root");
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).expect("chmod 0000");
    let bypass = fs::read(&unreadable).is_ok();
    let result = (!bypass).then(|| {
        run_cli(&[
            "bundle",
            "--trust",
            unreadable.to_str().unwrap(),
            bp.to_str().unwrap(),
        ])
    });
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).expect("restore");

    let Some((code7, env7)) = result else {
        panic!(
            "NOT RUN [bd-013/ac2]: chmod 0o000 unreadable-trust-root check cannot run because this process can read a 0o000 file (root / DAC read bypass); rerun as a non-root OS user"
        );
    };
    assert_expected_control(&fix.ka, "unreadable_trust_root", code7, "OperationalError");
    assert_eq!(env7.status, Status::AuthorizationDenied);
    assert_eq!(env7.refusal.as_ref().unwrap().code, FQUARRY_REF_301);
}

#[test]
fn all_four_ineligible_controls_return_ineligible_distinct_from_fail_exit_8_ac12() {
    let tmp = tempfile::tempdir().expect("tempdir");

    // 1. Unpinned build
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.pins.unpinned = true;
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "ineligible_unpinned_build", code, "Ineligible");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Ineligible {
                why: Ineligibility::UnpinnedBuild { .. }
            }
        ));
    }

    // 2. Stand-in fixture
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.inputs[0].provenance = FixtureProvenance::StandIn;
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "ineligible_stand_in_fixture", code, "Ineligible");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Ineligible {
                why: Ineligibility::StandInFixture { .. }
            }
        ));
    }

    // 3. Same principal (producer == trust_root.verifier_principal; no CLI override)
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.trust_root.verifier_principal = fix.bundle.producer.clone();
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(&fix.ka, "ineligible_same_principal", code, "Ineligible");
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Ineligible {
                why: Ineligibility::SamePrincipal { .. }
            }
        ));
    }

    // 4. Missing RunnerReceipt.clean_input_manifest
    {
        let mut fix = build_fixture(false, blake3_wire_digest(b"src"));
        fix.bundle.runner.clean_input_manifest = None;
        fix.bundle.clean_build_manifest = None;
        sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
        let (tp, bp) = write_trust_and_bundle(tmp.path(), &fix.trust_root, &fix.bundle);
        let (code, env) = run_cli(&[
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            bp.to_str().unwrap(),
        ]);
        assert_expected_control(
            &fix.ka,
            "ineligible_missing_clean_input_manifest",
            code,
            "Ineligible",
        );
        assert!(matches!(
            env.data.unwrap().verdict,
            DecodedGateVerdict::Ineligible {
                why: Ineligibility::MissingCleanInputManifest
            }
        ));
    }

    // Verify our fixture expected_controls table has exact 20 known keys exercised by this suite.
    let ka = load_known_answers();
    let exercised: BTreeSet<&str> = [
        "positive_toy_gate",
        "omitted_step",
        "reordered_step",
        "duplicate_step",
        "wrong_cut",
        "extra_step",
        "unregistered_runner",
        "substituted_principal",
        "steplog_sequence_gap",
        "steplog_sequence_reorder",
        "steplog_sequence_duplicate",
        "steplog_broken_hash_link",
        "witnessed_information_shortfall",
        "missing_bundle_file",
        "unreadable_trust_root",
        "usage_error",
        "ineligible_unpinned_build",
        "ineligible_stand_in_fixture",
        "ineligible_same_principal",
        "ineligible_missing_clean_input_manifest",
    ]
    .into_iter()
    .collect();
    let fixture_keys: BTreeSet<&str> = ka.expected_controls.keys().map(String::as_str).collect();
    assert_eq!(
        exercised, fixture_keys,
        "every entry in toy_gate_known_answers.json::expected_controls must be exercised"
    );
}

#[test]
fn offline_read_only_env_cleared_and_source_tree_manifest_skip_refused_ac7_high7() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let src_dir = tmp.path().join("clean_src");
    fs::create_dir_all(&src_dir).expect("mkdir clean_src");
    fs::write(src_dir.join("main.rs"), b"fn main() {}\n").expect("write main.rs");

    let mut files = BTreeMap::new();
    files.insert("main.rs".to_string(), blake3_wire_digest(b"fn main() {}\n"));
    let tree_digest = CleanBuildManifest::compute_source_tree_digest(&files).expect("tree digest");

    let mut fix = build_fixture(false, tree_digest);
    let ro_dir = tmp.path().join("readonly_inputs");
    fs::create_dir_all(&ro_dir).expect("mkdir readonly_inputs");
    let (tp, bp) = write_trust_and_bundle(&ro_dir, &fix.trust_root, &fix.bundle);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tp, fs::Permissions::from_mode(0o400)).expect("ro trust");
        fs::set_permissions(&bp, fs::Permissions::from_mode(0o444)).expect("ro bundle");
        fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o555)).expect("ro dir");
    }

    let out = Command::new(bin_path())
        .env_clear()
        .args([
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            "--source-tree",
            src_dir.to_str().unwrap(),
            bp.to_str().unwrap(),
        ])
        .output()
        .expect("spawn offline fquarry-verify");

    assert_eq!(fs::read_dir(&ro_dir).expect("read_dir").count(), 2);
    assert_eq!(out.status.code(), Some(0));
    let (env, _): (Envelope<DecodedVerificationReport>, _) =
        decode_envelope_strict(&out.stdout, VERIFY_BUDGET).expect("decode offline envelope");
    let report = env.data.expect("report");
    assert!(matches!(report.verdict, DecodedGateVerdict::Pass { .. }));
    assert_eq!(report.scope_label, VerificationScopeLabel::LocalInScope);

    // Drop an untracked file into src_dir -> must fail with UntrackedBuildInput (exit 8).
    fs::write(src_dir.join("extra_untracked.rs"), b"// outside manifest\n")
        .expect("write untracked");
    let out_dirty = Command::new(bin_path())
        .env_clear()
        .args([
            "bundle",
            "--trust",
            tp.to_str().unwrap(),
            "--source-tree",
            src_dir.to_str().unwrap(),
            bp.to_str().unwrap(),
        ])
        .output()
        .expect("spawn dirty-tree fquarry-verify");
    assert_eq!(out_dirty.status.code(), Some(8));
    let (env_dirty, _): (Envelope<DecodedVerificationReport>, _) =
        decode_envelope_strict(&out_dirty.stdout, VERIFY_BUDGET).expect("decode dirty envelope");
    assert!(matches!(
        env_dirty.data.unwrap().verdict,
        DecodedGateVerdict::Fail {
            reason: VerifyFailure::UntrackedBuildInput { .. },
            ..
        }
    ));

    // High #7 planted-negative: clean_build_manifest: None with --source-tree MUST fail (never bypass!).
    fix.bundle.clean_build_manifest = None;
    fix.bundle.runner.clean_input_manifest = Some(WireDigest::parse_hex(&"1".repeat(64)).unwrap());
    sign_test_bundle(&mut fix.bundle, &fix.producer_sk, "producer-key-1");
    let skip_bundle = tmp.path().join("skip_manifest_bundle.json");
    fs::write(
        &skip_bundle,
        fix.bundle.to_canonical_jcs_bytes(VERIFY_BUDGET).unwrap(),
    )
    .expect("write skip bundle");
    let (code_skip, env_skip) = run_cli(&[
        "bundle",
        "--trust",
        tp.to_str().unwrap(),
        "--source-tree",
        src_dir.to_str().unwrap(),
        skip_bundle.to_str().unwrap(),
    ]);
    assert_eq!(code_skip, 8);
    assert!(matches!(
        env_skip.data.unwrap().verdict,
        DecodedGateVerdict::Fail {
            reason: VerifyFailure::CleanBuildManifestMismatch { .. },
            ..
        }
    ));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&ro_dir, fs::Permissions::from_mode(0o755)).expect("rw dir");
        fs::set_permissions(&tp, fs::Permissions::from_mode(0o600)).expect("rw trust");
        fs::set_permissions(&bp, fs::Permissions::from_mode(0o644)).expect("rw bundle");
    }
}
