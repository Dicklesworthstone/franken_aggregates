//! Unit, real `franken-stack.lock` decode, real binary file hashing, pin-resolution,
//! honest `UNPINNED` / `Ineligible` reporting, `rch` dispatch parser, refusal-map,
//! built-in verifier rerun, `verify_bundle` integration, and property tests for
//! `BD-015` (`GATE-VERIFY-03`, `ADR-VERIFY-03`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BundleSignature, CleanBuildManifest, FixtureProvenance, GateId, IndependenceClaim, OracleRef,
    PathDigest, PinSet, PinnedComponent, PinnedInput, PrincipalId, RunnerKind, RunnerReceipt,
    StorageRef, ToolchainDigest, VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest, compute_step_log_head,
};
use fquarry_verify::gates::trust_root::{
    RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey,
    TypedArgRule,
};
use fquarry_verify::gates::verdict::{
    EvidenceSupportLevel, GateVerdict, Ineligibility, OperatingCharacteristic, VerifyFailure,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::oracles::pin_build::{
    ConformanceEligibility, FA_PIN_COMMIT, FQUARRY_REF_507, FQUARRY_REF_530, FQUARRY_REF_531,
    FQUARRY_REF_532, FRANKENSIM_PIN_COMMIT, GATE_VERIFY_03_ID, GATE_VERIFY_03_M0_CUT,
    GATE_VERIFY_03_M0_ROSTER_ID, PinResolutionContext, PinResolutionSource, RchDispatchOutcome,
    WorkerInvocationState, check_worker_invocation, evaluate_conformance_eligibility,
    evaluate_live_binary_against_record, evaluate_negative_controls,
    gate_verify_03_m0_expected_outputs, gate_verify_03_m0_pinned_inputs,
    gate_verify_03_m0_roster_digest, hash_binary_file, m0_fa_build_spec,
    m0_gate_verify_03_fixtures, parse_rch_dispatch_output, record_pinned_binary_build,
    rerun_gate_verify_03_m0_v1, resolve_source_pin, unbuilt_binary_sentinel_digest,
    verify_m0_stack_use_record,
};
use fquarry_verify::plan_evidence::{
    ClosureId, DispositionRef, EvidenceStatus, FallbackRowClass, Posture, SourcePin,
    StackLockDecodeError, StackUseRecord, TargetGraphSummary, decode_stack_lock_toml,
    is_valid_full_commit_hex, record_reopens_on_drift,
};
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WorldRef};
use proptest::prelude::*;
use tempfile::tempdir;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn dig(tag: &str) -> WireDigest {
    blake3_wire_digest(tag.as_bytes())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[test]
fn evidence_status_four_variants_round_trip_and_lock_decoder_refuses_fifth_variant() {
    let variants = vec![
        EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: Some(dig("fa-archive")),
        },
        EvidenceStatus::ObservedWorkingTree {
            repo: "franken_accounting".into(),
            tree: dig("dirty-tree"),
        },
        EvidenceStatus::ReportedInCompanion {
            doc: PathDigest {
                path: "MOR_CASE.md".into(),
                digest: dig("mor-case"),
            },
        },
        EvidenceStatus::NotReproducedHere {
            why: "OPEN-PROG-3 pending archive".into(),
        },
    ];
    for v in &variants {
        let jcs = to_jcs_bytes(v, VERIFY_BUDGET).expect("canonical JCS");
        let (back, _): (EvidenceStatus, _) = from_strict_json(&jcs, VERIFY_BUDGET).expect("decode");
        assert_eq!(&back, v);
    }
    assert!(variants[0].supports_fact());
    assert!(!variants[1].supports_fact());
    assert!(variants[2].supports_fact());
    assert!(!variants[3].supports_fact());

    // Decode the REAL repo `franken-stack.lock` written by BD-001.02 without mutating it!
    let lock_text = fs::read_to_string(repo_root().join("franken-stack.lock")).unwrap();
    let doc = decode_stack_lock_toml(&lock_text).expect("real franken-stack.lock must decode");
    assert!(doc.records.len() >= 10);
    for rec in &doc.records {
        // Every M0 row in franken-stack.lock must have plan_evidence_bundle = None!
        verify_m0_stack_use_record(rec).expect("valid M0 StackUseRecord");
        assert!(rec.plan_evidence_bundle.is_none());
    }

    // Mutated lock row with an illegal 5th EvidenceStatus variant MUST fail decoding!
    let mutated_lock = lock_text.replace(
        "[records.pin.evidence_status.NotReproducedHere]",
        "[records.pin.evidence_status.UnregisteredFifthVariant]",
    );
    let err = decode_stack_lock_toml(&mutated_lock).unwrap_err();
    assert_eq!(
        err,
        StackLockDecodeError::UnknownEvidenceStatusVariant("UnregisteredFifthVariant".into())
    );
}

#[test]
fn pin_resolution_order_rejects_short_head_missing_archive_and_checks_all_refusals() {
    // Reject short commit, non-hex, and HEAD refs.
    for bad in [
        "455fd0fd",
        "HEAD",
        "origin/main",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    ] {
        assert!(!is_valid_full_commit_hex(bad));
        let bad_pin = SourcePin {
            locator: "local://fa".into(),
            commit_or_version: bad.into(),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: bad.into(),
                archive: None,
            },
        };
        assert!(bad_pin.validate().is_err());
        let err = resolve_source_pin(&bad_pin, &PinResolutionContext::default()).unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_530, 8));
    }

    // Resolution priority: local commit -> remote -> bundled archive -> NEVER HEAD!
    let archive_dig = dig("fa-tar-zst");
    let pin = SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: FA_PIN_COMMIT.into(),
        archive_bundle: Some(archive_dig.clone()),
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: Some(archive_dig.clone()),
        },
    };

    // 1. Local sibling commit resolves first.
    let mut ctx_local = PinResolutionContext::default();
    ctx_local
        .verified_local_commits
        .insert(FA_PIN_COMMIT.into(), "/siblings/franken_accounting".into());
    ctx_local
        .available_archives
        .insert(archive_dig.clone(), archive_dig.clone());
    assert_eq!(
        resolve_source_pin(&pin, &ctx_local).unwrap(),
        PinResolutionSource::LocalSiblingCommit {
            commit: FA_PIN_COMMIT.into()
        }
    );

    // 2. Without local commit, bundled archive with matching digest resolves.
    let mut ctx_arch = PinResolutionContext::default();
    ctx_arch
        .available_archives
        .insert(archive_dig.clone(), archive_dig.clone());
    assert_eq!(
        resolve_source_pin(&pin, &ctx_arch).unwrap(),
        PinResolutionSource::BundledArchive {
            commit: FA_PIN_COMMIT.into(),
            archive_digest: archive_dig.clone()
        }
    );

    // 3. Corrupted archive digest or removed archive refuses FQUARRY-REF-530 (NEVER HEAD!).
    let mut ctx_bad_arch = PinResolutionContext::default();
    ctx_bad_arch
        .available_archives
        .insert(archive_dig, dig("tampered-archive"));
    let bad_err = resolve_source_pin(&pin, &ctx_bad_arch).unwrap_err();
    assert_eq!(
        (bad_err.code.as_str(), bad_err.exit_code),
        (FQUARRY_REF_530, 8)
    );

    let missing_err = resolve_source_pin(&pin, &PinResolutionContext::default()).unwrap_err();
    assert_eq!(
        (missing_err.code.as_str(), missing_err.exit_code),
        (FQUARRY_REF_530, 8)
    );

    // 4. All worker invocation outcomes & refusal codes (507, 531, 532) — missing receipt never OK!
    let ok_dig = dig("verified-worker-receipt");
    assert_eq!(
        check_worker_invocation(&WorkerInvocationState::VerifiedReceipt {
            receipt_digest: ok_dig.clone()
        })
        .unwrap(),
        ok_dig
    );
    let e507 = check_worker_invocation(&WorkerInvocationState::MissingReceipt).unwrap_err();
    assert_eq!((e507.code.as_str(), e507.exit_code), (FQUARRY_REF_507, 8));
    let e531 = check_worker_invocation(&WorkerInvocationState::OptionalUnavailableBeforeDispatch {
        detail: "optional oracle binary unavailable".into(),
    })
    .unwrap_err();
    assert_eq!((e531.code.as_str(), e531.exit_code), (FQUARRY_REF_531, 4));
    let e532 = check_worker_invocation(&WorkerInvocationState::PreEffectAbort {
        detail: "worker cancelled before possible effect".into(),
    })
    .unwrap_err();
    assert_eq!((e532.code.as_str(), e532.exit_code), (FQUARRY_REF_532, 5));
}

#[test]
fn real_binary_file_hashing_honest_unpinned_defaults_rch_parser_and_builtin_rerun() {
    // 1. Default static fixtures NEVER fabricate label hashes or claim CheckedAtPinnedSource:
    //    both honestly carry NotReproducedHere + all-zero sentinel -> Ineligible::UnpinnedBuild!
    let fx = m0_gate_verify_03_fixtures();
    assert_eq!(fx.fa_pinned.pin.commit_or_version, FA_PIN_COMMIT);
    assert_eq!(
        fx.frankensim_pinned.pin.commit_or_version,
        FRANKENSIM_PIN_COMMIT
    );
    assert_eq!(fx.fa_pinned.binary_digest, unbuilt_binary_sentinel_digest());
    assert_eq!(
        fx.frankensim_pinned.binary_digest,
        unbuilt_binary_sentinel_digest()
    );
    assert!(fx.fa_pinned.runner_host.is_empty());
    assert!(fx.frankensim_pinned.runner_host.is_empty());
    assert!(matches!(
        evaluate_conformance_eligibility(
            &fx.fa_pinned,
            &fx.fa_pinned.binary_digest,
            &fx.fa_pinned.features,
            true,
        ),
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    ));
    assert!(matches!(
        evaluate_conformance_eligibility(
            &fx.frankensim_pinned,
            &fx.frankensim_pinned.binary_digest,
            &fx.frankensim_pinned.features,
            true,
        ),
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    ));

    // 2. Real file-bytes hashing on disk: matching binary -> Eligible; mutated working-tree binary -> UNPINNED!
    let dir = tempdir().expect("tempdir");
    let pinned_path = dir.path().join("fa-pinned");
    let dirty_path = dir.path().join("fa-working-tree");
    let empty_path = dir.path().join("fa-empty");
    fs::write(&pinned_path, b"\x7fELF\x02\x01\x01\x00pinned-fa-bytes-v1").unwrap();
    fs::write(&dirty_path, b"\x7fELF\x02\x01\x01\x00working-tree-fa-bytes").unwrap();
    fs::write(&empty_path, b"").unwrap();

    // Empty 0-byte stub -> FQUARRY-REF-530 exit 8; missing path -> FQUARRY-REF-531 exit 4.
    let e_empty = hash_binary_file(&empty_path).unwrap_err();
    assert_eq!(
        (e_empty.code.as_str(), e_empty.exit_code),
        (FQUARRY_REF_530, 8)
    );
    let e_missing = hash_binary_file(&dir.path().join("nonexistent")).unwrap_err();
    assert_eq!(
        (e_missing.code.as_str(), e_missing.exit_code),
        (FQUARRY_REF_531, 4)
    );

    let spec = m0_fa_build_spec();
    let res = PinResolutionSource::LocalSiblingCommit {
        commit: FA_PIN_COMMIT.into(),
    };
    let (built_rec, byte_len) = record_pinned_binary_build(
        &spec,
        &res,
        &pinned_path,
        RunnerKind::RchWorker,
        "thinkstation1",
    )
    .expect("real binary build record");
    assert_eq!(byte_len, 26);

    // Matching real binary -> Eligible!
    let (pos_elig, pos_hash) =
        evaluate_live_binary_against_record(&built_rec, Some(&pinned_path), &spec.features, true);
    assert!(matches!(pos_elig, ConformanceEligibility::Eligible { .. }));
    assert_eq!(pos_hash.unwrap().0, built_rec.binary_digest);

    // Mismatched working-tree binary -> Ineligible { UnpinnedBuild }!
    let (neg_elig, neg_hash) =
        evaluate_live_binary_against_record(&built_rec, Some(&dirty_path), &spec.features, true);
    assert!(matches!(
        neg_elig,
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    ));
    assert_ne!(neg_hash.unwrap().0, built_rec.binary_digest);

    // Runtime witness failure -> FQUARRY-REF-530 (exit 8).
    let (rt_bad, _) =
        evaluate_live_binary_against_record(&built_rec, Some(&pinned_path), &spec.features, false);
    assert!(matches!(
        rt_bad,
        ConformanceEligibility::Refused { ref refusal }
            if refusal.code == FQUARRY_REF_530 && refusal.exit_code == 8
    ));

    // Empty runner_host rejected by record_pinned_binary_build!
    let empty_host =
        record_pinned_binary_build(&spec, &res, &pinned_path, RunnerKind::RchWorker, "")
            .unwrap_err();
    assert_eq!(
        (empty_host.code.as_str(), empty_host.exit_code),
        (FQUARRY_REF_530, 8)
    );

    // 3. RCH dispatch log parser checks (never fabricates host, refuses [RCH] local).
    assert_eq!(
        parse_rch_dispatch_output("compiling...\n[RCH] remote ts1 (14.2s)\n"),
        RchDispatchOutcome::RemoteSucceeded {
            worker: "ts1".into()
        }
    );
    assert_eq!(
        parse_rch_dispatch_output("[RCH] remote hz4 failed (exit 101)\n"),
        RchDispatchOutcome::RemoteFailed {
            worker: "hz4".into(),
            exit_code: 101
        }
    );
    assert_eq!(
        parse_rch_dispatch_output("[RCH] local (fallback)\n"),
        RchDispatchOutcome::LocalFallbackForbidden
    );
    assert!(matches!(
        parse_rch_dispatch_output("[RCH] remote required; refusing local fallback\n"),
        RchDispatchOutcome::Unavailable { .. }
    ));

    // 4. All offline negative controls pass.
    let neg_ctrl = evaluate_negative_controls();
    assert!(neg_ctrl.all_passed);

    // 5. Built-in verifier rerun passes deterministically & rejects poisoned/wrong-provenance inputs.
    let inputs = gate_verify_03_m0_pinned_inputs();
    let argv = vec![
        "--mode".into(),
        "gate-verify-03-m0-v1".into(),
        "--cut".into(),
        GATE_VERIFY_03_M0_CUT.into(),
    ];
    let o1 = rerun_gate_verify_03_m0_v1(&inputs, &argv).expect("builtin rerun ok");
    let o2 = rerun_gate_verify_03_m0_v1(&inputs, &argv).expect("deterministic");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 6);

    // Extra poisoned PinnedInput MUST fail!
    let poisoned = vec![
        inputs[0].clone(),
        PinnedInput {
            name: "poison_extra".into(),
            digest: dig("poison"),
            provenance: FixtureProvenance::SealedGenerated,
        },
    ];
    assert!(rerun_gate_verify_03_m0_v1(&poisoned, &argv).is_err());

    // StandIn provenance MUST fail!
    let standin = vec![PinnedInput {
        name: "gate_verify_03_roster".into(),
        digest: gate_verify_03_m0_roster_digest(),
        provenance: FixtureProvenance::StandIn,
    }];
    assert!(rerun_gate_verify_03_m0_v1(&standin, &argv).is_err());
}

#[test]
fn verify_bundle_builtin_gate_verify_03_m0_positive_and_all_mutated_bundles() {
    let producer_sk = SigningKey::from_bytes(&[0x31; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x42; 32]);

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd015-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "test-host-bd015".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "test-host-bd015".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner id digest");

    let step_specs: &[(&str, WorldRef)] = &[
        ("check-stack-lock-and-5th-variant", WorldRef::Reality),
        ("resolve-sibling-pins", WorldRef::Reality),
        (
            "real-binary-positive-and-unpinned-negative",
            WorldRef::Replay,
        ),
        ("negative-controls-530-507-531-532-rch", WorldRef::Replay),
    ];
    let step_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_VERIFY_03_M0_ROSTER_ID.to_string(),
        steps: step_specs
            .iter()
            .map(|&(step, world)| VerifierDeclaredStep {
                step: step.to_string(),
                world: Some(world),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&step_roster, VERIFY_BUDGET).expect("roster digest");
    let expected_steps: Vec<ExpectedStep> = step_specs
        .iter()
        .map(|&(step, world)| ExpectedStep {
            step: step.to_string(),
            expected_cut: GATE_VERIFY_03_M0_CUT.to_string(),
            expected_world: Some(world),
            expected_exit_code: Some(ExitCode::Ok),
        })
        .collect();

    let pinned_inputs = gate_verify_03_m0_pinned_inputs();
    let expected_outputs =
        gate_verify_03_m0_expected_outputs(GATE_VERIFY_03_M0_CUT).expect("expected outputs");
    let outputs_by_name: BTreeMap<String, WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let controls_digest = evaluate_negative_controls().output_digest;
    let argv = vec![
        "--mode".to_string(),
        "gate-verify-03-m0-v1".to_string(),
        "--cut".to_string(),
        GATE_VERIFY_03_M0_CUT.to_string(),
    ];

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_VERIFY_03_ID).unwrap(),
        scope: "bd-015-gate-verify-03-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: controls_digest,
        },
        expected_roster: step_roster,
        expected_steps,
        terminal_position: ExactU128(step_specs.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["test-host-bd015".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["gate-verify-03-m0-v1".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_VERIFY_03_M0_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("pin-build-conformance-v1".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateVerify03M0V1,
        expected_outputs: expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
    };
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.to_string(),
        trust_root_id: "gate-verify-03-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-verify03").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-verify03").unwrap(),
            key_id: "prod-verify03-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-verify03").unwrap(),
            key_id: "wit-verify03-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };
    trust_root.validate().expect("valid trust root");

    let run_id = "gate-verify-03-run-001";
    let build_steps = |specs: &[(&str, WorldRef)]| -> Vec<VerifierStepRecord> {
        let mut prev =
            compute_genesis_prev(run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
        let mut recs = Vec::with_capacity(specs.len());
        for (idx, &(step_name, world)) in specs.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert(
                "cut".to_string(),
                serde_json::Value::String(GATE_VERIFY_03_M0_CUT.to_string()),
            );
            let mut out_digests = BTreeMap::new();
            if idx == 0
                && let Some(d) = outputs_by_name.get("negative_controls")
            {
                out_digests.insert("negative_controls".to_string(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.to_string(),
                step: step_name.to_string(),
                world,
                command: format!("gate_verify_03_case {step_name}"),
                argv_digest: blake3_wire_digest(step_name.as_bytes()),
                exit_code: ExitCode::Ok,
                refusal_code: None,
                duration_ms: ExactU128(1),
                output_digests: out_digests,
                detail,
                seq: ExactU128(idx as u128),
                prev: prev.clone(),
            };
            let jcs = rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("step jcs");
            prev = blake3_wire_digest(&jcs);
            recs.push(rec);
        }
        recs
    };

    let resign = |bundle: &mut VerifyBundle| {
        bundle.witness_payload.step_log_head =
            compute_step_log_head(&bundle.steps, VERIFY_BUDGET).expect("head");
        bundle.witness_payload.bundle_content_digest =
            bundle.compute_content_digest().expect("content");
        let w_pre = bundle.witness_payload.signing_preimage().expect("w_pre");
        let w_sig = witness_sk.sign(&w_pre);
        bundle.witness_payload.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-verify03-1".to_string(),
            signature_hex: hex_encode(&w_sig.to_bytes()),
        };
        bundle.coverage_witness = bundle.witness_payload.digest().expect("w_dig");
        bundle.bundle_id = bundle.compute_bundle_id().expect("b_id");
        let b_pre = bundle.signing_preimage().expect("b_pre");
        let b_sig = producer_sk.sign(&b_pre);
        bundle.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-verify03-1".to_string(),
            signature_hex: hex_encode(&b_sig.to_bytes()),
        };
    };

    let steps = build_steps(step_specs);
    let pinned_inputs_digest =
        blake3_wire_digest(&to_jcs_bytes(&pinned_inputs, VERIFY_BUDGET).unwrap());
    let witness_payload = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: roster_digest.clone(),
        window_start: PosixNanos(1_700_000_000_000_000_000),
        window_end: PosixNanos(1_700_000_060_000_000_000),
        observed_at: PosixNanos(1_700_000_030_000_000_000),
        terminal_position: ExactU128(step_specs.len() as u128),
        information_target: ExactU128(step_specs.len() as u128),
        information_observed: ExactU128(step_specs.len() as u128),
        witness_principal: PrincipalId::new("fquarry-witness-verify03").unwrap(),
        pending_needs: Vec::new(),
        run_id: run_id.to_string(),
        step_log_head: blake3_wire_digest(b"placeholder"),
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-verify03-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    let current_exe = std::env::current_exe().expect("test executable path");
    let (real_exe_digest, _) = hash_binary_file(&current_exe).expect("hash current test exe");

    let mut pos_bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_VERIFY_03_ID).unwrap(),
        registered_stage: stage.registered_stage.clone(),
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload,
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "7c8876d000000000000000000000000000000000".to_string(),
                binary_digest: Some(real_exe_digest),
            }],
            unpinned: false,
        },
        inputs: pinned_inputs,
        steps,
        outputs: expected_outputs,
        producer: PrincipalId::new("fquarry-producer-verify03").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-verify03").unwrap(),
                storage: StorageRef("file:///spool/gate-verify-03.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("pin-build-conformance-v1".to_string()),
                derivation: blake3_wire_digest(b"pin-build-oracle"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-verify03-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    resign(&mut pos_bundle);

    // 0. Positive signed bundle -> Pass!
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &VerifyContext::default());
    assert!(
        pos_report.closes_gate(),
        "positive BuiltinGateVerify03M0V1 bundle must pass: {:?}",
        pos_report.verdict()
    );

    // 1. Omitted step -> Fail!
    let mut omitted = pos_bundle.clone();
    omitted.steps = build_steps(&step_specs[..3]);
    resign(&mut omitted);
    assert!(matches!(
        verify_bundle(&trust_root, &omitted, &VerifyContext::default()).verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 2. Reordered steps -> Fail!
    let mut reordered = pos_bundle.clone();
    let mut r_specs = step_specs.to_vec();
    r_specs.swap(1, 2);
    reordered.steps = build_steps(&r_specs);
    resign(&mut reordered);
    assert!(matches!(
        verify_bundle(&trust_root, &reordered, &VerifyContext::default()).verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 3. Duplicated step -> Fail!
    let mut duped = pos_bundle.clone();
    let mut d_specs = step_specs.to_vec();
    d_specs.push(step_specs[3]);
    duped.steps = build_steps(&d_specs);
    resign(&mut duped);
    assert!(matches!(
        verify_bundle(&trust_root, &duped, &VerifyContext::default()).verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 4. Altered expected output -> Fail!
    let mut altered = pos_bundle.clone();
    altered.outputs[0].digest = dig("forged-verify03-output");
    resign(&mut altered);
    assert!(matches!(
        verify_bundle(&trust_root, &altered, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 5. Extra poisoned PinnedInput -> Fail!
    let mut poisoned = pos_bundle.clone();
    poisoned.inputs.push(PinnedInput {
        name: "extra_poison".to_string(),
        digest: dig("poison"),
        provenance: FixtureProvenance::SealedGenerated,
    });
    let p_inps_dig = blake3_wire_digest(&to_jcs_bytes(&poisoned.inputs, VERIFY_BUDGET).unwrap());
    for claim in &mut poisoned.independence {
        if let IndependenceClaim::Recomputation { pinned_inputs } = claim {
            *pinned_inputs = p_inps_dig.clone();
        }
    }
    resign(&mut poisoned);
    assert!(matches!(
        verify_bundle(&trust_root, &poisoned, &VerifyContext::default()).verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { .. }
                | VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // 6. Tampered roster digest -> Fail!
    let mut tampered = pos_bundle;
    tampered.inputs[0].digest = dig("tampered-roster");
    let t_inps_dig = blake3_wire_digest(&to_jcs_bytes(&tampered.inputs, VERIFY_BUDGET).unwrap());
    for claim in &mut tampered.independence {
        if let IndependenceClaim::Recomputation { pinned_inputs } = claim {
            *pinned_inputs = t_inps_dig.clone();
        }
    }
    resign(&mut tampered);
    assert!(matches!(
        verify_bundle(&trust_root, &tampered, &VerifyContext::default()).verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { .. },
            ..
        }
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): for any pair (recorded_pinned_digest, executable_digest) on a CheckedAtPinnedSource
    /// record with a non-empty observed runner_host and non-sentinel digest, conformance is eligible
    /// iff the two binary digests are strictly equal.
    #[test]
    fn prop_conformance_eligible_iff_binary_digests_equal(
        a in any::<[u8; 32]>(),
        b in any::<[u8; 32]>(),
        force_equal in any::<bool>(),
    ) {
        let mut rec = m0_gate_verify_03_fixtures().fa_pinned;
        rec.pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: None,
        };
        rec.runner_host = "observed-worker".into();
        let d_a = blake3_wire_digest(&a);
        let d_b = if force_equal { d_a.clone() } else { blake3_wire_digest(&b) };
        rec.binary_digest = d_a.clone();
        let res = evaluate_conformance_eligibility(&rec, &d_b, &rec.features, true);
        let eligible = matches!(res, ConformanceEligibility::Eligible { .. });
        prop_assert_eq!(eligible, d_a == d_b);
    }

    /// Property (b): any change to source, graph, feature, build, licence, protocol, or target
    /// in a StackUseRecord triggers `record_reopens_on_drift == true` (§35.4).
    #[test]
    fn prop_any_stack_use_drift_dimension_reopens_row(dim in 0u8..7u8) {
        let base = StackUseRecord {
            consumer: "fquarry-runtime::fa_bridge".into(),
            posture: Posture::Worker,
            closure: ClosureId::Main,
            pin: SourcePin {
                locator: "local-unpushed://franken_accounting".into(),
                commit_or_version: FA_PIN_COMMIT.into(),
                archive_bundle: Some(dig("arch-1")),
                evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                    pin: FA_PIN_COMMIT.into(),
                    archive: Some(dig("arch-1")),
                },
            },
            plan_evidence_bundle: None,
            source_digest: dig("src-1"),
            licence_digest: dig("lic-1"),
            use_scope: "fa --json FMT-FAINTENT-1".into(),
            targets: vec![TargetGraphSummary {
                target_triple: "x86_64-unknown-linux-gnu".into(),
                toolchain: "stable".into(),
                lock_digest: dig("lock-1"),
                graph_digest: dig("graph-1"),
                feature_union: vec!["default".into()],
                build_digest: dig("build-1"),
            }],
            call_site: None,
            admission_witness: None,
            fallback: DispositionRef {
                row_class: FallbackRowClass::Optional,
                fallback: "NotBookedInFA workpapers".into(),
                kill_ref: Some("KILL-FA-BRIDGE".into()),
            },
        };
        prop_assert!(!record_reopens_on_drift(&base, &base));

        let mut drifted = base.clone();
        match dim {
            0 => drifted.source_digest = dig("src-2"),
            1 => drifted.targets[0].graph_digest = dig("graph-2"),
            2 => drifted.targets[0].feature_union.push("extra".into()),
            3 => drifted.targets[0].build_digest = dig("build-2"),
            4 => drifted.licence_digest = dig("lic-2"),
            5 => drifted.use_scope = "fa --json mutated-protocol".into(),
            _ => drifted.targets[0].target_triple = "aarch64-apple-darwin".into(),
        }
        prop_assert!(record_reopens_on_drift(&base, &drifted));
    }

    /// Property (c): no SourcePin with ObservedWorkingTree or NotReproducedHere ever yields
    /// an eligible conformance run (ADR-VERIFY-03, INV-VERIFY-4, INV-VERIFY-8).
    #[test]
    fn prop_non_pinned_evidence_status_never_eligible(
        use_working_tree in any::<bool>(),
        seed in any::<[u8; 16]>(),
    ) {
        let mut rec = m0_gate_verify_03_fixtures().fa_pinned;
        rec.runner_host = "observed-worker".into();
        rec.binary_digest = blake3_wire_digest(&seed);
        rec.pin.evidence_status = if use_working_tree {
            EvidenceStatus::ObservedWorkingTree {
                repo: "franken_accounting".into(),
                tree: blake3_wire_digest(&seed),
            }
        } else {
            EvidenceStatus::NotReproducedHere {
                why: "missing archive".into(),
            }
        };
        let res = evaluate_conformance_eligibility(&rec, &rec.binary_digest, &rec.features, true);
        let is_unpinned = matches!(
            res,
            ConformanceEligibility::Ineligible {
                reason: Ineligibility::UnpinnedBuild { .. }
            }
        );
        prop_assert!(is_unpinned);
    }
}

#[test]
fn pass1_audit_regressions_reject_unknown_or_duplicate_toml_keys_and_pin_status_mismatch() {
    // 1. SourcePin with CheckedAtPinnedSource.pin != commit_or_version must fail validation.
    let mut bad_pin = m0_gate_verify_03_fixtures().fa_pinned.pin;
    bad_pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
        pin: "1db0c116997d5a8fcbd06483c1ecb48b9de44578".into(),
        archive: None,
    };
    assert!(bad_pin.validate().is_err());

    // 2. Strict TOML decoder rejects unknown keys, duplicate keys, and unescaped internal quotes.
    let base = fs::read_to_string(repo_root().join("franken-stack.lock"))
        .expect("read franken-stack.lock");
    assert!(decode_stack_lock_toml(&base).is_ok());

    let with_unknown = base.replacen("targets = []", "targets = []\nsneaky_unknown = \"oops\"", 1);
    assert!(decode_stack_lock_toml(&with_unknown).is_err());

    let with_dup = base.replacen(
        "consumer = \"fquarry-runtime\"",
        "consumer = \"fquarry-runtime\"\nconsumer = \"dup\"",
        1,
    );
    assert!(decode_stack_lock_toml(&with_dup).is_err());

    let with_unescaped_quote = base.replacen(
        "consumer = \"fquarry-runtime\"",
        "consumer = \"bad\"quote\"",
        1,
    );
    assert!(decode_stack_lock_toml(&with_unescaped_quote).is_err());
}
