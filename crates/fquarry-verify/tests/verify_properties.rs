//! Property-based tests (`proptest`) for `fquarry-verify` (BD-013 AC 5).
//!
//! Covers:
//! (a) 1–64 step roster coverage and exact first-failing-step reporting under random
//!     combinations of omission, duplication, insertion, permutation, and cut change (INV-VERIFY-2); the same for
//!     the answers of 1–128 cases.
//! (b) Canonical `VerifyBundle` round-trip and `bundle_id` signature invariance / field sensitivity.
//! (c) No generated input yields `Pass` when `producer == verifier`, via producer self-check, from another signer or
//!     from the bytes of an earlier `Pass` (INV-VERIFY-1).
//! (d) No verdict ever emits `granted_support` above `claimed_support`, stage ceiling, or scope (INV-VERIFY-5).
//! (e) Design, pins, runner, clean-input manifest and independence evidence are each required (INV-VERIFY-3, -4, -6,
//!     -7). INV-VERIFY-8 has its property test in `gate_verify_03_m0.rs`, with the type that carries it.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BUNDLE_SCHEMA_V1, BundleSignature, CleanBuildManifest, FixtureProvenance, GateId,
    IndependenceClaim, ObservationRef, OracleRef, OutputDigest, PathDigest, PinSet,
    PinnedComponent, PinnedInput, PrincipalId, RunnerKind, RunnerReceipt, StorageRef,
    ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest, verify_step_log_and_roster,
};
use fquarry_verify::gates::trust_root::{
    ExternalProvenanceRef, RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1,
    TrustRoot, TrustedPrincipalKey, TypedArgRule,
};
use fquarry_verify::gates::verdict::{
    EvidenceSupportLevel, GateVerdict, Ineligibility, OperatingCharacteristic,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::{
    TOY_GATE_CUT, TOY_GATE_ID, TOY_GATE_INPUT_BYTES, TOY_GATE_ROSTER_ID, TOY_GATE_STEPS,
    TOY_STEP_01_OUTPUT_BYTES, TOY_STEP_02_OUTPUT_BYTES, TOY_STEP_03_OUTPUT_BYTES,
    blake3_wire_digest, compare_known_answer_outputs,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::{ComparisonRule, VerifiedIndependence};
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::from_strict_json;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WorldRef};
use proptest::prelude::*;
use serde_json::Value;

#[derive(Clone, Debug)]
enum RosterMutation {
    Omit(usize),
    Duplicate(usize),
    InsertExtra(usize, u16),
    Swap(usize, usize),
    ChangeCut(usize, u16),
}

fn arb_mutation() -> impl Strategy<Value = RosterMutation> {
    prop_oneof![
        (0usize..64).prop_map(RosterMutation::Omit),
        (0usize..64).prop_map(RosterMutation::Duplicate),
        (0usize..64, 0u16..1000).prop_map(|(i, tag)| RosterMutation::InsertExtra(i, tag)),
        (0usize..64, 0usize..64).prop_map(|(a, b)| RosterMutation::Swap(a, b)),
        (0usize..64, 1u16..1000).prop_map(|(i, tag)| RosterMutation::ChangeCut(i, tag)),
    ]
}

fn arb_support_level() -> impl Strategy<Value = EvidenceSupportLevel> {
    prop_oneof![
        Just(EvidenceSupportLevel::None),
        Just(EvidenceSupportLevel::ProducerSelfVerified),
        Just(EvidenceSupportLevel::LocalDeterministicControl),
        Just(EvidenceSupportLevel::ExternalDeterministicControl),
        Just(EvidenceSupportLevel::ExternalEmpirical),
    ]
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

fn make_chain_records(
    run_id: &str,
    roster: &VerifierStepRoster,
    pairs: &[(String, String)],
) -> Vec<VerifierStepRecord> {
    let roster_digest = compute_roster_digest(roster, VERIFY_BUDGET).expect("roster digest");
    let mut prev = compute_genesis_prev(run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut out = Vec::with_capacity(pairs.len());
    for (idx, (step, cut)) in pairs.iter().enumerate() {
        let mut detail = BTreeMap::new();
        detail.insert("cut".to_string(), Value::String(cut.clone()));
        let rec = VerifierStepRecord {
            run_id: run_id.to_string(),
            step: step.clone(),
            world: WorldRef::Replay,
            command: format!("step-cmd {step}"),
            argv_digest: blake3_wire_digest(step.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(1),
            output_digests: BTreeMap::new(),
            detail,
            seq: ExactU128(idx as u128),
            prev,
        };
        let jcs = rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("jcs");
        prev = blake3_wire_digest(&jcs);
        out.push(rec);
    }
    out
}

fn make_toy_fixture(
    producer_name: &str,
    verifier_name: &str,
    external_provenance: bool,
    declared_support: EvidenceSupportLevel,
    max_support: EvidenceSupportLevel,
    sk_seed: [u8; 32],
) -> (TrustRoot, VerifyBundle, SigningKey, SigningKey) {
    let producer_sk = SigningKey::from_bytes(&sk_seed);
    let mut witness_seed = sk_seed;
    witness_seed[0] ^= 0xA5;
    let witness_sk = SigningKey::from_bytes(&witness_seed);
    let mut auth_seed = sk_seed;
    auth_seed[0] ^= 0x5A;
    let authority_sk = SigningKey::from_bytes(&auth_seed);

    let producer_pk_hex = hex_lower(&producer_sk.verifying_key().to_bytes());
    let witness_pk_hex = hex_lower(&witness_sk.verifying_key().to_bytes());
    let producer_id = PrincipalId::new(producer_name).expect("producer");
    let verifier_id = PrincipalId::new(verifier_name).expect("verifier");
    let witness_id = PrincipalId::new("witness-prop").expect("witness");

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"tc-prop"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"src-prop"),
        generated_sources: vec![],
        allowlisted_env: vec![],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"lock-prop"),
        feature_union: blake3_wire_digest(b"feat-prop"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "prop-worker".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "prop-worker".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner digest");

    let roster = VerifierStepRoster::new(
        TOY_GATE_ROSTER_ID,
        TOY_GATE_STEPS
            .iter()
            .map(|&s| VerifierDeclaredStep {
                step: s.to_string(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    )
    .expect("roster");
    let roster_digest = compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest");
    let expected_steps: Vec<ExpectedStep> = TOY_GATE_STEPS
        .iter()
        .map(|&s| ExpectedStep {
            step: s.to_string(),
            expected_cut: TOY_GATE_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();
    let expected_outputs = vec![
        OutputDigest {
            name: "toy_step_01_prepare_inputs".to_string(),
            digest: blake3_wire_digest(TOY_STEP_01_OUTPUT_BYTES),
        },
        OutputDigest {
            name: "toy_step_02_exact_balance".to_string(),
            digest: blake3_wire_digest(TOY_STEP_02_OUTPUT_BYTES),
        },
        OutputDigest {
            name: "toy_step_03_seal_summary".to_string(),
            digest: blake3_wire_digest(TOY_STEP_03_OUTPUT_BYTES),
        },
    ];

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"stage-placeholder"),
        gate: GateId::new(TOY_GATE_ID).expect("gate"),
        scope: "prop-scope".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: blake3_wire_digest(b"prop-mutated-controls"),
        },
        expected_roster: roster.clone(),
        expected_steps,
        terminal_position: ExactU128(3),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["prop-worker".to_string()],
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
        allowed_oracles: vec![OracleRef("b3sum-independent".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinToyGateV1,
        expected_outputs: expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: max_support,
    };
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");

    let mut trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.to_string(),
        trust_root_id: "prop-trust-root".to_string(),
        verifier_principal: verifier_id,
        external_provenance: if external_provenance {
            Some(ExternalProvenanceRef {
                authority: "owner-root".to_string(),
                key_ceremony_digest: blake3_wire_digest(b"ceremony"),
                issued_at_utc: "2026-11-30T00:00:00Z".to_string(),
                root_signature: None,
            })
        } else {
            None
        },
        trusted_principals: vec![TrustedPrincipalKey {
            principal: producer_id.clone(),
            key_id: "k1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: producer_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: witness_id.clone(),
            key_id: "wk1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: witness_pk_hex,
        }],
        stages: vec![stage.clone()],
    };
    if external_provenance {
        sign_test_trust_root(&mut trust_root, &authority_sk, "ak1");
    }

    let pairs: Vec<(String, String)> = TOY_GATE_STEPS
        .iter()
        .map(|&s| (s.to_string(), TOY_GATE_CUT.to_string()))
        .collect();
    let steps = make_chain_records("prop-run-001", &roster, &pairs);
    let step_log_head = blake3_wire_digest(
        &steps
            .last()
            .expect("non-empty steps")
            .canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("last step jcs"),
    );

    let inputs = vec![PinnedInput {
        name: "toy_fixture_input".to_string(),
        digest: blake3_wire_digest(TOY_GATE_INPUT_BYTES),
        provenance: FixtureProvenance::ProtocolControl,
    }];
    let inputs_jcs = fquarry_wire::canonical::to_jcs_bytes(&inputs, VERIFY_BUDGET).expect("jcs");
    let inputs_digest = blake3_wire_digest(&inputs_jcs);

    let mut witness = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: roster_digest,
        window_start: PosixNanos(100),
        window_end: PosixNanos(200),
        observed_at: PosixNanos(150),
        terminal_position: ExactU128(3),
        information_target: ExactU128(3),
        information_observed: ExactU128(3),
        witness_principal: witness_id,
        pending_needs: vec![],
        run_id: "prop-run-001".to_string(),
        step_log_head,
        // Placeholder: `bind_test_witness` sets the real content digest once the bundle exists.
        bundle_content_digest: blake3_wire_digest(b"content-binding-placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wk1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    sign_test_witness(&mut witness, &witness_sk, "wk1");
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
                commit: "abcdef0123456789abcdef0123456789abcdef01".to_string(),
                binary_digest: None,
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: expected_outputs,
        producer: producer_id.clone(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: producer_id,
                storage: StorageRef("file:///spool/prop".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("b3sum-independent".to_string()),
                derivation: blake3_wire_digest(b"prop-deriv"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support,
        argv: vec![
            "--mode".to_string(),
            "deterministic".to_string(),
            "--cut".to_string(),
            TOY_GATE_CUT.to_string(),
        ],
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "k1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    bind_test_witness(&mut bundle, &witness_sk, "wk1");
    sign_test_bundle(&mut bundle, &producer_sk, "k1");
    (trust_root, bundle, producer_sk, authority_sk)
}

/// One edit of a bundle that passed.
type Change = fn(&mut VerifyBundle);

/// Registers the edited stage, then binds and signs the edited bundle with the keys that `make_toy_fixture` derives
/// from `sk_seed`. What the verifier then refuses, it refuses for the edit and not for a stale digest or signature.
fn reseal(trust_root: &mut TrustRoot, bundle: &mut VerifyBundle, sk_seed: [u8; 32]) {
    let stage = &mut trust_root.stages[0];
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
    bundle.registered_stage = stage.registered_stage.clone();
    let mut witness_seed = sk_seed;
    witness_seed[0] ^= 0xA5;
    bind_test_witness(bundle, &SigningKey::from_bytes(&witness_seed), "wk1");
    sign_test_bundle(bundle, &SigningKey::from_bytes(&sk_seed), "k1");
}

/// A bundle that passes against a local trust root, before a test takes something away from it.
fn passing_fixture(sk_seed: [u8; 32]) -> (TrustRoot, VerifyBundle) {
    let support = EvidenceSupportLevel::LocalDeterministicControl;
    let (trust_root, bundle, _, _) =
        make_toy_fixture("producer-p", "verifier-v", false, support, support, sk_seed);
    (trust_root, bundle)
}

fn verdict_of(trust_root: &TrustRoot, bundle: &VerifyBundle) -> GateVerdict {
    verify_bundle(trust_root, bundle, &VerifyContext::default())
        .verdict()
        .clone()
}

fn zero_digest() -> WireDigest {
    WireDigest::parse_hex(&"0".repeat(64)).expect("zero digest")
}

/// `n/11` in lowest terms, for `n` up to 12.
fn elevenths(n: i128) -> ExactRatio {
    let (num, den) = if n % 11 == 0 { (n / 11, 1) } else { (n, 11) };
    ExactRatio::new_canonical(num, den).expect("canonical ratio")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// AC 5(a) / INV-VERIFY-2: 1–64 step roster coverage passes iff exact match,
    /// else fails naming the exact first differing step index.
    #[test]
    fn prop_roster_coverage_exact_and_first_failure_inv_verify_2(
        n in 1usize..=64,
        mutations in prop::collection::vec(arb_mutation(), 0..6),
    ) {
        let expected_pairs: Vec<(String, String)> = (0..n)
            .map(|i| (format!("step_{i:02}"), format!("cut_{i:02}")))
            .collect();
        let roster = VerifierStepRoster::new(
            "prop-roster",
            expected_pairs
                .iter()
                .map(|(s, _)| VerifierDeclaredStep {
                    step: s.clone(),
                    world: Some(WorldRef::Replay),
                    required_detail_fields: vec!["cut".to_string()],
                })
                .collect(),
        )
        .expect("roster");
        let expected_steps: Vec<ExpectedStep> = expected_pairs
            .iter()
            .map(|(s, c)| ExpectedStep {
                step: s.clone(),
                expected_cut: c.clone(),
                expected_world: Some(WorldRef::Replay),
                expected_exit_code: None,
            })
            .collect();

        let mut actual_pairs = expected_pairs.clone();
        for m in mutations {
            match m {
                RosterMutation::Omit(idx) => {
                    if !actual_pairs.is_empty() {
                        let pos = idx % actual_pairs.len();
                        actual_pairs.remove(pos);
                    }
                }
                RosterMutation::Duplicate(idx) => {
                    if !actual_pairs.is_empty() && actual_pairs.len() < 72 {
                        let pos = idx % actual_pairs.len();
                        let dup = actual_pairs[pos].clone();
                        actual_pairs.insert(pos, dup);
                    }
                }
                RosterMutation::InsertExtra(idx, tag) => {
                    if actual_pairs.len() < 72 {
                        let pos = if actual_pairs.is_empty() {
                            0
                        } else {
                            idx % (actual_pairs.len() + 1)
                        };
                        actual_pairs.insert(pos, (format!("extra_step_{tag}"), "cut_extra".to_string()));
                    }
                }
                RosterMutation::Swap(a, b) => {
                    if actual_pairs.len() >= 2 {
                        let pa = a % actual_pairs.len();
                        let pb = b % actual_pairs.len();
                        actual_pairs.swap(pa, pb);
                    }
                }
                RosterMutation::ChangeCut(idx, tag) => {
                    if !actual_pairs.is_empty() {
                        let pos = idx % actual_pairs.len();
                        actual_pairs[pos].1 = format!("mutated_cut_{tag}");
                    }
                }
            }
        }

        let min_len = expected_pairs.len().min(actual_pairs.len());
        let mut first_diff = None;
        for i in 0..min_len {
            if expected_pairs[i] != actual_pairs[i] {
                first_diff = Some(i);
                break;
            }
        }
        if first_diff.is_none() && expected_pairs.len() != actual_pairs.len() {
            first_diff = Some(min_len);
        }

        let records = make_chain_records("prop-run", &roster, &actual_pairs);
        let result = verify_step_log_and_roster(&records, &roster, &expected_steps, true);

        match first_diff {
            None => prop_assert!(result.is_ok(), "exact match must pass: {result:?}"),
            Some(expected_idx) => {
                let err = result.expect_err("any deviation from expected roster must fail");
                prop_assert_eq!(err.first_failure_index, expected_idx);
            }
        }
    }

    /// INV-VERIFY-2, the answers: a gate holds only if the registered answers, the bundle's and those of the rerun are
    /// the same. One that is changed (a planted negative that passes), left out, doubled, added or renamed fails it.
    #[test]
    fn prop_one_other_answer_in_the_bundle_or_the_rerun_fails_inv_verify_2(
        answers in prop::collection::vec(any::<u64>(), 1..=128),
        pick in any::<prop::sample::Index>(),
        change in 0_u8..5,
        in_rerun in any::<bool>(),
    ) {
        let registered: Vec<OutputDigest> = answers
            .iter()
            .enumerate()
            .map(|(i, answer)| OutputDigest {
                name: format!("case_{i:03}"),
                digest: blake3_wire_digest(&answer.to_le_bytes()),
            })
            .collect();
        let at = pick.index(registered.len());
        let mut turned = registered.clone();
        turned.rotate_left(at);
        prop_assert!(compare_known_answer_outputs(&registered, &registered, &turned).is_ok());

        let mut changed = registered.clone();
        match change {
            0 => changed[at].digest = blake3_wire_digest(b"another answer"),
            1 => drop(changed.remove(at)),
            2 => changed.push(registered[at].clone()),
            3 => changed.push(OutputDigest {
                name: "case_more".to_string(),
                digest: registered[at].digest.clone(),
            }),
            _ => changed[at].name = "case_other".to_string(),
        }
        let (bundle, rerun) = if in_rerun {
            (&registered, &changed)
        } else {
            (&changed, &registered)
        };
        let reason = compare_known_answer_outputs(&registered, bundle, rerun)
            .expect_err("another set of answers must fail");
        prop_assert_eq!(reason.refusal_code(), "FQUARRY-REF-233");
        let verdict = GateVerdict::Fail {
            first_failure: "<rerun_output>".to_string(),
            reason,
        };
        prop_assert_eq!(verdict.exit_code(), ExitCode::VerificationFailure);
    }

    /// AC 5(b): VerifyBundle canonical round-trip `decode(encode(b)) == b`;
    /// `bundle_id` invariant under signature mutations, and different after a change to any payload field.
    #[test]
    fn prop_bundle_roundtrip_and_bundle_id_sensitivity(
        sk_seed in any::<[u8; 32]>(),
        sig_byte in any::<u8>(),
        key_suffix in "[a-z0-9]{1,12}",
        support in arb_support_level(),
    ) {
        let (_, mut bundle, _, _) = make_toy_fixture(
            "producer-p",
            "verifier-v",
            true,
            support,
            EvidenceSupportLevel::ExternalEmpirical,
            sk_seed,
        );

        let encoded = bundle
            .to_canonical_jcs_bytes(VERIFY_BUDGET)
            .expect("encode bundle");
        let decoded = VerifyBundle::decode_strict(&encoded, VERIFY_BUDGET).expect("decode bundle");
        prop_assert_eq!(&decoded, &bundle);

        let orig_id = bundle.compute_bundle_id().expect("orig id");
        prop_assert_eq!(&orig_id, &bundle.bundle_id);

        bundle.signature.signature_hex = hex_lower(&[sig_byte; 64]);
        bundle.signature.key_id = format!("rot-{key_suffix}");
        bundle.bundle_id = blake3_wire_digest(&[sig_byte; 8]);
        let after_sig = bundle.compute_bundle_id().expect("after sig");
        prop_assert_eq!(&after_sig, &orig_id);

        let changes: [(&str, Change); 15] = [
            ("argv", |b| b.argv.push("--more".to_string())),
            ("clean_build_manifest", |b| b.clean_build_manifest = None),
            ("coverage_witness", |b| b.coverage_witness = blake3_wire_digest(b"another witness")),
            ("declared_support", |b| {
                b.declared_support = match b.declared_support {
                    EvidenceSupportLevel::None => EvidenceSupportLevel::ExternalEmpirical,
                    _ => EvidenceSupportLevel::None,
                }
            }),
            ("gate", |b| b.gate = GateId::new("GATE-OTHER-01").expect("gate")),
            ("independence", |b| {
                b.independence.pop();
            }),
            ("inputs", |b| {
                b.inputs.pop();
            }),
            ("outputs", |b| b.outputs.swap(0, 1)),
            ("pins", |b| b.pins.unpinned = true),
            ("producer", |b| b.producer = PrincipalId::new("someone-else").expect("principal")),
            ("registered_stage", |b| b.registered_stage = blake3_wire_digest(b"another stage")),
            ("runner", |b| b.runner.host.push('x')),
            ("schema", |b| b.schema.push('x')),
            ("steps", |b| {
                b.steps.pop();
            }),
            ("witness_payload", |b| b.witness_payload.run_id.push('x')),
        ];
        // A field added to the payload fails here until it has its own change above.
        let payload = serde_json::to_value(bundle.payload()).expect("payload");
        let fields: Vec<&str> = payload.as_object().expect("object").keys().map(String::as_str).collect();
        prop_assert_eq!(fields, changes.iter().map(|(name, _)| *name).collect::<Vec<_>>());

        let mut seen = vec![orig_id];
        for (field, change) in changes {
            let mut changed = bundle.clone();
            change(&mut changed);
            let id = changed.compute_bundle_id().expect("changed id");
            prop_assert!(!seen.contains(&id), "a change to `{}` keeps an earlier bundle_id", field);
            seen.push(id);
        }
    }

    /// AC 5(c) / INV-VERIFY-1: a bundle passes only in the verifier's own rerun. The bytes of that `Pass` do not decode
    /// into a verdict, and the same bundle under another key does not pass.
    #[test]
    fn prop_a_pass_cannot_be_replayed_or_signed_by_another_inv_verify_1(
        sk_seed in any::<[u8; 32]>(),
        other_seed in any::<[u8; 32]>(),
    ) {
        prop_assume!(sk_seed != other_seed);
        let (trust_root, mut bundle) = passing_fixture(sk_seed);
        let verdict = verdict_of(&trust_root, &bundle);
        prop_assert!(matches!(verdict, GateVerdict::Pass(_)), "{:?}", verdict);
        let bytes = verdict.to_canonical_jcs_bytes(VERIFY_BUDGET).expect("encode the verdict");
        prop_assert!(from_strict_json::<GateVerdict>(&bytes, VERIFY_BUDGET).is_err());

        sign_test_bundle(&mut bundle, &SigningKey::from_bytes(&other_seed), "k1");
        let verdict = verdict_of(&trust_root, &bundle);
        prop_assert!(
            matches!(&verdict, GateVerdict::Fail { first_failure, .. } if first_failure == "<producer_auth>"),
            "{:?}", verdict
        );
    }

    /// AC 5(c) / INV-VERIFY-1: No generated input yields `Pass` when producer == verifier,
    /// nor through the producer self-check helper.
    #[test]
    fn prop_no_pass_from_producer_or_non_verifier_inv_verify_1(
        principal_suffix in "[a-z0-9_-]{1,16}",
        sk_seed in any::<[u8; 32]>(),
        external_prov in any::<bool>(),
        evidence_bytes in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let same_name = format!("principal-{principal_suffix}");
        let (trust_root, bundle, _, auth_sk) = make_toy_fixture(
            &same_name,
            &same_name,
            external_prov,
            EvidenceSupportLevel::LocalDeterministicControl,
            EvidenceSupportLevel::ExternalEmpirical,
            sk_seed,
        );
        let ctx = VerifyContext {
            pinned_authority_key: external_prov.then(|| auth_sk.verifying_key()),
            ..VerifyContext::default()
        };
        let report = verify_bundle(&trust_root, &bundle, &ctx);
        prop_assert!(!report.closes_gate());
        let is_same_principal = matches!(
            *report.verdict(),
            GateVerdict::Ineligible {
                why: Ineligibility::SamePrincipal { .. }
            }
        );
        prop_assert!(
            is_same_principal,
            "expected SamePrincipal Ineligible, got {:?}",
            report.verdict()
        );
        prop_assert_eq!(report.granted_support(), EvidenceSupportLevel::None);

        let self_verdict = GateVerdict::producer_self_verified(&evidence_bytes);
        prop_assert!(!matches!(self_verdict, GateVerdict::Pass(_)));
        let is_self_verified = matches!(self_verdict, GateVerdict::PassSelfVerified { .. });
        prop_assert!(
            is_self_verified,
            "expected PassSelfVerified, got {:?}",
            self_verdict
        );
    }

    /// AC 5(d) / INV-VERIFY-5: No verdict ever emits `granted_support` above `claimed_support`,
    /// above `stage.max_support_level`, above `LocalDeterministicControl` when unauthenticated /
    /// local-in-scope, or above `None` for any non-Pass verdict.
    #[test]
    fn prop_verdict_never_exceeds_evidence_support_inv_verify_5(
        declared_support in arb_support_level(),
        max_support in arb_support_level(),
        external_prov in any::<bool>(),
        pass_authority_key in any::<bool>(),
        force_unpinned in any::<bool>(),
        sk_seed in any::<[u8; 32]>(),
    ) {
        let (trust_root, mut bundle, sk, auth_sk) = make_toy_fixture(
            "producer-sup",
            "verifier-sup",
            external_prov,
            declared_support,
            max_support,
            sk_seed,
        );
        if force_unpinned {
            bundle.pins.unpinned = true;
            sign_test_bundle(&mut bundle, &sk, "k1");
        }
        let ctx = VerifyContext {
            pinned_authority_key: (external_prov && pass_authority_key)
                .then(|| auth_sk.verifying_key()),
            ..VerifyContext::default()
        };

        let report = verify_bundle(&trust_root, &bundle, &ctx);
        prop_assert!(report.granted_support() <= report.claimed_support());
        prop_assert!(report.granted_support() <= max_support);
        if !(external_prov && pass_authority_key) {
            prop_assert!(report.granted_support() <= EvidenceSupportLevel::LocalDeterministicControl);
        }
        // L2 / INV-CLAIM-1: the toy gate is synthetic, so empirical support is never granted.
        prop_assert!(report.synthetic());
        prop_assert!(report.granted_support() <= EvidenceSupportLevel::ExternalDeterministicControl);
        if !matches!(*report.verdict(), GateVerdict::Pass(_)) {
            prop_assert_eq!(report.granted_support(), EvidenceSupportLevel::None);
        }
    }

    /// INV-VERIFY-3: a statistical stage passes only with a registered design, a named calculation and two
    /// probabilities that the design tells apart. A deterministic one needs its roster and its mutated controls.
    #[test]
    fn prop_a_stage_without_a_design_is_ineligible_inv_verify_3(
        sk_seed in any::<[u8; 32]>(),
        good in 0i128..=12,
        bad in 0i128..=12,
        registered in any::<bool>(),
        calculation in prop::sample::select(vec!["", "tools/oc/power.py"]),
        placeholder in 0usize..2,
    ) {
        let (trust_root, bundle) = passing_fixture(sk_seed);
        let verdict_under = |design: OperatingCharacteristic| {
            let (mut trust_root, mut bundle) = (trust_root.clone(), bundle.clone());
            trust_root.stages[0].operating_characteristic = design;
            reseal(&mut trust_root, &mut bundle, sk_seed);
            verdict_of(&trust_root, &bundle)
        };
        let no_design = |verdict: &GateVerdict| matches!(
            verdict,
            GateVerdict::Ineligible { why: Ineligibility::MissingOperatingCharacteristic { .. } }
        );

        let verdict = verdict_under(OperatingCharacteristic::Statistical {
            registered_design: if registered { blake3_wire_digest(b"design") } else { zero_digest() },
            p_pass_at_good: elevenths(good),
            p_pass_at_bad: elevenths(bad),
            power_calculation: PathDigest {
                path: calculation.to_string(),
                digest: blake3_wire_digest(b"calculation"),
            },
        });
        if registered && !calculation.is_empty() && good <= 11 && bad < good {
            prop_assert!(matches!(verdict, GateVerdict::Pass(_)), "{:?}", verdict);
        } else {
            prop_assert!(no_design(&verdict), "{:?}", verdict);
        }

        let mut digests = [blake3_wire_digest(b"roster"), blake3_wire_digest(b"controls")];
        digests[placeholder] = zero_digest();
        let [expected_roster, mutated_controls] = digests;
        let verdict =
            verdict_under(OperatingCharacteristic::Deterministic { expected_roster, mutated_controls });
        prop_assert!(no_design(&verdict), "{:?}", verdict);
    }

    /// INV-VERIFY-4 and -7: without full pins, host or clean-input manifest a bundle is `Ineligible`, however it is
    /// signed. A build whose tree or environment differs from its manifest passes only under a new manifest.
    #[test]
    fn prop_pins_runner_and_manifest_are_required_inv_verify_4_7(
        sk_seed in any::<[u8; 32]>(),
        extra in "[a-z]{1,8}",
        in_tree in any::<bool>(),
    ) {
        let (mut trust_root, bundle) = passing_fixture(sk_seed);
        let mut verdict_after = |change: &dyn Fn(&mut VerifyBundle)| {
            let mut bundle = bundle.clone();
            change(&mut bundle);
            reseal(&mut trust_root, &mut bundle, sk_seed);
            verdict_of(&trust_root, &bundle)
        };
        let unpinned: [Change; 5] = [
            |b| b.pins.unpinned = true,
            |b| b.pins.components.clear(),
            |b| b.pins.components[0].commit.truncate(39),
            |b| b.pins.toolchain.digest = blake3_wire_digest(b"another toolchain"),
            |b| {
                b.pins.toolchain.digest = zero_digest();
                b.runner.toolchain.digest = zero_digest();
            },
        ];
        for (case, change) in unpinned.iter().enumerate() {
            let verdict = verdict_after(change);
            prop_assert!(
                matches!(verdict, GateVerdict::Ineligible { why: Ineligibility::UnpinnedBuild { .. } }),
                "case {}: {:?}", case, verdict
            );
        }
        let verdict = verdict_after(&|b| b.runner.host = " ".to_string());
        prop_assert!(
            matches!(verdict, GateVerdict::Ineligible { why: Ineligibility::MissingRunnerProvenance { .. } }),
            "{:?}", verdict
        );
        let verdict = verdict_after(&|b| b.runner.clean_input_manifest = None);
        prop_assert!(
            matches!(verdict, GateVerdict::Ineligible { why: Ineligibility::MissingCleanInputManifest }),
            "{:?}", verdict
        );

        let edit = |b: &mut VerifyBundle| {
            let manifest = b.clean_build_manifest.as_mut().expect("manifest");
            if in_tree {
                manifest.source_tree = blake3_wire_digest(extra.as_bytes());
            } else {
                manifest.allowlisted_env.push((extra.to_uppercase(), "1".to_string()));
            }
        };
        let verdict = verdict_after(&edit);
        prop_assert!(
            matches!(&verdict, GateVerdict::Fail { first_failure, .. } if first_failure == "<clean_input_manifest>"),
            "{:?}", verdict
        );
        let verdict = verdict_after(&|b| {
            edit(b);
            let manifest = b.clean_build_manifest.as_ref().expect("manifest");
            b.runner.clean_input_manifest = Some(manifest.digest().expect("new manifest digest"));
        });
        prop_assert!(matches!(verdict, GateVerdict::Pass(_)), "{:?}", verdict);
    }

    /// INV-VERIFY-6 and ADR-VERIFY-06: a stage passes only if each property that it requires has its own claim, and
    /// each claim of an independent implementation or measurement names a registered source. The report states exactly
    /// the properties that were claimed.
    #[test]
    fn prop_each_independence_property_needs_its_own_evidence_inv_verify_6(
        sk_seed in any::<[u8; 32]>(),
        claimed in any::<[bool; 4]>(),
        required in any::<[bool; 4]>(),
        registered in any::<bool>(),
    ) {
        let (mut trust_root, mut bundle) = passing_fixture(sk_seed);
        let name = if registered { "registered-source" } else { "unknown-source" };
        let stage = &mut trust_root.stages[0];
        stage.allowed_oracles = vec![OracleRef("registered-source".to_string())];
        stage.allowed_observations = vec![ObservationRef("registered-source".to_string())];
        [
            stage.require_custody,
            stage.require_recomputation,
            stage.require_implementation,
            stage.require_empirical_measurement,
        ] = required;
        let claims = [
            IndependenceClaim::Custody {
                principal: bundle.producer.clone(),
                storage: StorageRef("file:///spool/prop".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: bundle.compute_pinned_inputs_digest().expect("inputs digest"),
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef(name.to_string()),
                derivation: blake3_wire_digest(b"derivation"),
            },
            IndependenceClaim::EmpiricalMeasurement { observation: ObservationRef(name.to_string()) },
        ];
        bundle.independence =
            claims.into_iter().zip(claimed).filter(|(_, made)| *made).map(|(claim, _)| claim).collect();
        reseal(&mut trust_root, &mut bundle, sk_seed);

        let report = verify_bundle(&trust_root, &bundle, &VerifyContext::default());
        let covered = required.iter().zip(claimed).all(|(required, claimed)| claimed || !required);
        let backed = registered || !(claimed[2] || claimed[3]);
        if claimed.contains(&true) && covered && backed {
            prop_assert!(matches!(report.verdict(), GateVerdict::Pass(_)), "{:?}", report.verdict());
            let [custody, recomputation, implementation, empirical_measurement] = claimed;
            prop_assert_eq!(
                report.verified_independence(),
                VerifiedIndependence { custody, recomputation, implementation, empirical_measurement }
            );
        } else {
            let no_evidence = matches!(
                report.verdict(),
                GateVerdict::Ineligible { why: Ineligibility::MissingIndependenceEvidence { .. } }
            );
            prop_assert!(no_evidence, "{:?}", report.verdict());
        }
    }
}
