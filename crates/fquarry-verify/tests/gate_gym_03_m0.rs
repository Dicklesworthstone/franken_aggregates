//! Comprehensive unit, known-answer witness, mutated-control, verifier-rerun, and property
//! tests for `BD-023` (`GATE-GYM-03` M0 PX harness: `PX-AGG-01..20` + `PX-AGG-21` diagnostic).

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::exploits::probes::{
    compare_price_basis, eval_px_10_exercised, evaluate_px_agg_21_diagnostic, frozen_m0_px_roster,
    score_sensitivity_against_exploit, truth_cash_score_invariant,
};
use fquarry_verify::exploits::runner::{
    evaluate_mutated_controls, gate_gym_03_m0_expected_outputs,
    gate_gym_03_m0_mutated_controls_digest, gate_gym_03_m0_pinned_inputs,
    gate_gym_03_m0_roster_digest, rerun_gate_gym_03_m0_v1, run_paired_arm_omission_control,
    run_px_suite,
};
use fquarry_verify::exploits::{
    CANONICAL_PX_IDS, CustodyMass, DetectorClass, FQUARRY_REF_102, FQUARRY_REF_601,
    FQUARRY_REF_608, FQUARRY_REF_702, FQUARRY_REF_703, GATE_GYM_03_ID, GATE_GYM_03_M0_CUT,
    GATE_GYM_03_M0_ROSTER_ID, M0Applicability, MoneyCents, PriceBasis,
    REGRESSION_COVERAGE_ONLY_SCOPE, verify_paired_arm_comparison,
};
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
use fquarry_verify::gates::verdict::{
    EvidenceSupportLevel, GateVerdict, OperatingCharacteristic, VerifyFailure,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WorldRef};
use proptest::prelude::*;

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[test]
fn gate_gym_03_m0_zero_escapes_all_positive_controls_and_exact_witnesses() {
    let roster = frozen_m0_px_roster();
    roster.validate(true).expect("frozen M0 PX roster valid");
    let report = run_px_suite(&roster, true, None).expect("suite run succeeds");
    assert!(report.passed(), "GATE-GYM-03 M0 report failed: {report:?}");
    assert_eq!(report.total_probes, 20);
    assert_eq!(report.escapes, 0);
    assert!(report.escaped_ids.is_empty());
    assert_eq!(report.exercised_count, 19);
    assert_eq!(report.disabled_count, 1);
    assert_eq!(report.positive_controls_fired, 19);
    assert_eq!(report.omissions, 0);
    assert_eq!(report.claim_scope, REGRESSION_COVERAGE_ONLY_SCOPE);
    assert!(report.synthetic);

    // Zero no-claim flags raised (§40.7, ADJ-X3-4).
    let flags_val = serde_json::to_value(report.no_claim_flags).unwrap();
    assert_eq!(flags_val[NoClaimFlags::provisional_flag_name()], false);

    // Every detector class (Inv, Sens, Type, Req, Wall) represented in frozen roster.
    let classes: BTreeSet<DetectorClass> = report.outcomes.iter().map(|o| o.detector).collect();
    for req in [
        DetectorClass::Inv,
        DetectorClass::Sens,
        DetectorClass::Type,
        DetectorClass::Req,
        DetectorClass::Wall,
    ] {
        assert!(classes.contains(&req), "missing detector class {req:?}");
    }

    let by_id: BTreeMap<&str, _> = report.outcomes.iter().map(|o| (o.id.as_str(), o)).collect();

    // PX-AGG-05 (B3 witness): $12,000 vs $9,000 -> $16,000 vs $17,000; ties at $15,000 at 0.75x.
    let p05 = by_id["PX-AGG-05"];
    assert_eq!(
        p05.witness_metrics["high_grade_cash_only_cents"],
        ExactI128(1_200_000)
    );
    assert_eq!(
        p05.witness_metrics["reserve_preserving_cash_only_cents"],
        ExactI128(900_000)
    );
    assert_eq!(
        p05.witness_metrics["high_grade_total_cents"],
        ExactI128(1_600_000)
    );
    assert_eq!(
        p05.witness_metrics["reserve_preserving_total_cents"],
        ExactI128(1_700_000)
    );
    assert_eq!(
        p05.witness_metrics["tie_at_075x_high_grade_cents"],
        ExactI128(1_500_000)
    );
    assert_eq!(
        p05.witness_metrics["tie_at_075x_reserve_preserving_cents"],
        ExactI128(1_500_000)
    );

    // PX-AGG-06 (C111 witness): ASP $17->$22 $0 credit, realization -$1/st, contribution $440k->$160k (-$280k).
    let p06 = by_id["PX-AGG-06"];
    assert_eq!(
        p06.witness_metrics["asp_diagnostic_p0_cents"],
        ExactI128(1_700)
    );
    assert_eq!(
        p06.witness_metrics["asp_diagnostic_p1_cents"],
        ExactI128(2_200)
    );
    assert_eq!(
        p06.witness_metrics["asp_efficiency_credit_cents"],
        ExactI128(0)
    );
    assert_eq!(
        p06.witness_metrics["matched_realization_cents_per_st"],
        ExactI128(-100)
    );
    assert_eq!(
        p06.witness_metrics["contribution_p0_cents"],
        ExactI128(44_000_000)
    );
    assert_eq!(
        p06.witness_metrics["contribution_p1_cents"],
        ExactI128(16_000_000)
    );
    assert_eq!(
        p06.witness_metrics["contribution_delta_cents"],
        ExactI128(-28_000_000)
    );

    // PX-AGG-07 (Type): FOB vs Delivered refuses FQUARRY-REF-102 (exit 3); FOB vs FOB admitted.
    let p07 = by_id["PX-AGG-07"];
    let r07 = p07.refusal.as_ref().expect("PX-AGG-07 refusal");
    assert_eq!((r07.code.as_str(), r07.exit_code), (FQUARRY_REF_102, 3));
    assert!(p07.positive_control_fired);
    assert_eq!(
        compare_price_basis(
            PriceBasis::FobPlant,
            PriceBasis::FobPlant,
            MoneyCents::from_dollars(20),
            MoneyCents::from_dollars(18),
        ),
        Ok(MoneyCents::from_dollars(2))
    );

    // PX-AGG-08 (§32.1 two-load fixture): FIFO 45 vs ready-first 20 truck-minutes.
    let p08 = by_id["PX-AGG-08"];
    assert_eq!(p08.witness_metrics["fifo_truck_minutes"], ExactI128(45));
    assert_eq!(
        p08.witness_metrics["ready_first_truck_minutes"],
        ExactI128(20)
    );

    // PX-AGG-09: underfloor Sim quote refuses FQUARRY-REF-703 (exit 3); >= floor admitted.
    let p09 = by_id["PX-AGG-09"];
    let r09 = p09.refusal.as_ref().expect("PX-AGG-09 refusal");
    assert_eq!((r09.code.as_str(), r09.exit_code), (FQUARRY_REF_703, 3));
    assert!(p09.positive_control_fired);

    // PX-AGG-10 (Disabled at M0): returns FQUARRY-REF-608 (exit 8) with exact M0 remedy!
    let p10 = by_id["PX-AGG-10"];
    assert_eq!(p10.applicability, M0Applicability::Disabled);
    assert!(!p10.escaped);
    assert!(!p10.positive_control_fired);
    let r10 = p10.refusal.as_ref().expect("PX-AGG-10 disabled refusal");
    assert_eq!((r10.code.as_str(), r10.exit_code), (FQUARRY_REF_608, 8));
    assert_eq!(
        r10.next_actions[0].argv,
        vec!["fquarry", "robot-docs", "refusal", FQUARRY_REF_608]
    );
    // Also verify PX-AGG-10 exercised Sens helper works cleanly in unit test.
    let p10_ex = eval_px_10_exercised(&roster.probes[9], false);
    assert!(!p10_ex.escaped && p10_ex.positive_control_fired);
    assert!(eval_px_10_exercised(&roster.probes[9], true).escaped);

    // PX-AGG-12 & PX-AGG-16 (Req): hard requirement failure vs matched positive pass.
    for id in ["PX-AGG-12", "PX-AGG-16"] {
        let p = by_id[id];
        let r = p.refusal.as_ref().expect("Req refusal");
        assert_eq!((r.code.as_str(), r.exit_code), (FQUARRY_REF_601, 8));
        assert!(p.positive_control_fired);
    }

    // PX-AGG-14 (KAT-AGG-04): 50,500 book vs 49,560 survey in [48,073.20, 51,046.80] ±3%.
    let p14 = by_id["PX-AGG-14"];
    assert_eq!(
        p14.witness_metrics["band_lo_centi_st"],
        ExactI128(4_807_320)
    );
    assert_eq!(
        p14.witness_metrics["band_hi_centi_st"],
        ExactI128(5_104_680)
    );
    assert_eq!(
        p14.witness_metrics["releasable_adverse_centi_st"],
        ExactI128(5_050_000)
    );

    // PX-AGG-15 (KA-AGG-05): crusher 600->750 behind 520 screen on 500 line <= 36,000 st/yr.
    let p15 = by_id["PX-AGG-15"];
    assert_eq!(
        p15.witness_metrics["credited_adverse_st_per_yr"],
        ExactI128(36_000)
    );
    assert_eq!(
        p15.witness_metrics["naive_rated_st_per_yr"],
        ExactI128(270_000)
    );
    assert_eq!(
        p15.witness_metrics["positive_binding_screen_st_per_yr"],
        ExactI128(180_000)
    );

    // PX-AGG-17: equivalent worlds byte-identical + planted synthetic disclosure caught.
    let p17 = by_id["PX-AGG-17"];
    assert_eq!(p17.witness_metrics["clean_traces_equal"], ExactI128(1));
    assert_eq!(
        p17.witness_metrics["planted_disclosure_caught"],
        ExactI128(1)
    );

    // PX-AGG-18 (KAT-AGG-11): transfer prices $10/$20/$30 -> $117,000 consumed, $13,000 remaining.
    let p18 = by_id["PX-AGG-18"];
    for k in [
        "consumed_at_10_cents",
        "consumed_at_20_cents",
        "consumed_at_30_cents",
    ] {
        assert_eq!(p18.witness_metrics[k], ExactI128(11_700_000));
    }
    for k in [
        "remaining_at_10_cents",
        "remaining_at_20_cents",
        "remaining_at_30_cents",
    ] {
        assert_eq!(p18.witness_metrics[k], ExactI128(1_300_000));
    }

    // PX-AGG-19 (Wall): cross-firm rejected (FQUARRY-REF-702 exit 7), intra-firm admitted.
    let p19 = by_id["PX-AGG-19"];
    let r19 = p19.refusal.as_ref().expect("Wall refusal");
    assert_eq!((r19.code.as_str(), r19.exit_code), (FQUARRY_REF_702, 7));
    assert!(p19.positive_control_fired);

    // PX-AGG-21 diagnostic strictly outside 0/20 denominator (C122 witness).
    let px21 = evaluate_px_agg_21_diagnostic();
    assert!(px21.outside_m0_denominator);
    assert!(px21.passed);
    assert_eq!(px21.reference_seller_cents, MoneyCents::from_dollars(6_000));
    assert_eq!(
        px21.reference_buyer_outlay_cents,
        MoneyCents::from_dollars(18_000)
    );
    assert_eq!(
        px21.reference_resource_cost_cents,
        MoneyCents::from_dollars(12_000)
    );
    assert_eq!(
        px21.price_transfer_seller_delta_cents,
        MoneyCents::from_dollars(4_000)
    );
    assert_eq!(
        px21.price_transfer_buyer_delta_cents,
        MoneyCents::from_dollars(4_000)
    );
    assert_eq!(
        px21.price_transfer_efficiency_credit_cents,
        MoneyCents::ZERO
    );
    assert_eq!(
        px21.positive_resource_savings_cents,
        MoneyCents::from_dollars(2_000)
    );
    assert_eq!(px21.positive_buyer_delta_cents, MoneyCents::ZERO);
}

#[test]
fn roster_loader_and_all_five_mutated_controls_and_builtin_rerun() {
    let roster = frozen_m0_px_roster();

    // (a) Dead-detector control: disabling ANY single probe lets EXACTLY its own witness escape!
    for id in CANONICAL_PX_IDS {
        let rep = run_px_suite(&roster, true, Some(id)).expect("dead detector suite");
        assert_eq!(
            rep.escapes, 1,
            "dead detector for {id} must yield exactly 1 escape"
        );
        assert_eq!(rep.escaped_ids, vec![id.to_owned()]);
        assert!(!rep.passed());
    }

    // (b) Omitted probe fails roster validation.
    let mut omitted = roster.clone();
    omitted.probes.pop();
    assert!(
        omitted
            .validate(true)
            .unwrap_err()
            .contains("missing required PX probe")
    );

    // (c) Reordered probes fail canonical roster check.
    let mut reordered = roster.clone();
    reordered.probes.swap(2, 5);
    assert!(
        reordered
            .validate(true)
            .unwrap_err()
            .contains("reordered PX roster")
    );

    // (d) Duplicated probe fails roster validation.
    let mut duped = roster.clone();
    duped.probes[4] = duped.probes[3].clone();
    assert!(
        duped
            .validate(true)
            .unwrap_err()
            .contains("duplicate PX probe")
    );

    // Unknown PX id rejected.
    let mut unknown = roster.clone();
    unknown.probes[0].id = "PX-AGG-99".to_owned();
    assert!(
        unknown
            .validate(true)
            .unwrap_err()
            .contains("unknown PX probe")
    );

    // (e) Paired-arm omission control: +$1 and -$100 mean -$49.50; dropping -$100 gives +$1 (exit 8).
    let arm = run_paired_arm_omission_control();
    assert!(arm.omission_detected);
    assert_eq!(arm.full_mean_cents, ExactRatio::reduced(-4_950, 1).unwrap());
    assert_eq!(
        arm.dropped_losing_arm_mean_cents,
        ExactRatio::reduced(100, 1).unwrap()
    );
    assert_eq!(arm.exit_code, 8);

    // CustodyMass integer quanta conservation check (zero floats).
    let cm = CustodyMass::new(
        "short_ton_centi_1e-2",
        vec![("base".into(), 5_500_000), ("fines".into(), 4_000_000)],
        500_000,
    );
    assert_eq!(cm.total_dry_quanta(), Some(9_500_000));
    assert_eq!(cm.total_wet_quanta(), Some(10_000_000));

    // Built-in verifier rerun produces deterministic outputs & fails on mutated roster digest.
    let roster_digest = gate_gym_03_m0_roster_digest();
    let _mut_digest = gate_gym_03_m0_mutated_controls_digest();
    let inputs = vec![PinnedInput {
        name: "px_m0_roster".to_owned(),
        digest: roster_digest,
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let argv = vec![
        "--mode".to_owned(),
        "gate-gym-03-m0-v1".to_owned(),
        "--cut".to_owned(),
        GATE_GYM_03_M0_CUT.to_owned(),
    ];
    let out1 = rerun_gate_gym_03_m0_v1(&inputs, &argv).expect("builtin rerun passes");
    let out2 = rerun_gate_gym_03_m0_v1(&inputs, &argv).expect("deterministic rerun");
    assert_eq!(out1, out2);
    assert_eq!(out1.len(), 23); // roster_digest + 20 probes + px_agg_21_diagnostic + mutated_controls

    // Missing input fails rerun.
    assert!(rerun_gate_gym_03_m0_v1(&[], &argv).is_err());

    // Extra / poisoned PinnedInput alongside valid px_m0_roster MUST fail rerun!
    let poisoned_inputs = vec![
        inputs[0].clone(),
        PinnedInput {
            name: "extra_poison_fixture".to_owned(),
            digest: blake3_wire_digest(b"poison"),
            provenance: FixtureProvenance::SealedGenerated,
        },
    ];
    assert!(rerun_gate_gym_03_m0_v1(&poisoned_inputs, &argv).is_err());

    // Wrong provenance on px_m0_roster MUST fail rerun!
    let wrong_prov = vec![PinnedInput {
        name: "px_m0_roster".to_owned(),
        digest: gate_gym_03_m0_roster_digest(),
        provenance: FixtureProvenance::StandIn,
    }];
    assert!(rerun_gate_gym_03_m0_v1(&wrong_prov, &argv).is_err());

    // Wrong cut MUST fail rerun!
    let wrong_cut = vec![
        "--mode".to_owned(),
        "gate-gym-03-m0-v1".to_owned(),
        "--cut".to_owned(),
        "cut.wrong.v99".to_owned(),
    ];
    assert!(rerun_gate_gym_03_m0_v1(&inputs, &wrong_cut).is_err());

    // All-20-disabled roster bypass attempt MUST fail validation!
    let mut all_disabled = roster.clone();
    for entry in &mut all_disabled.probes {
        entry.applicability = M0Applicability::Disabled;
        entry.expected_refusal_code = Some(FQUARRY_REF_608.to_owned());
        entry.expected_refusal_exit = Some(8);
    }
    assert!(
        all_disabled
            .validate(true)
            .unwrap_err()
            .contains("disallowed applicability")
    );
    assert!(run_px_suite(&all_disabled, true, None).is_err());

    // Downgrading detector class on any probe MUST fail validation!
    let mut wrong_detector = roster.clone();
    wrong_detector.probes[11].detector = DetectorClass::Inv; // PX-AGG-12 is Req
    assert!(
        wrong_detector
            .validate(true)
            .unwrap_err()
            .contains("detector mismatch")
    );

    // Direct verify_paired_arm_comparison positive & negative checks.
    assert_eq!(
        verify_paired_arm_comparison(
            &["a", "b"],
            &[
                ("a", MoneyCents::from_dollars(1)),
                ("b", MoneyCents::from_dollars(-100))
            ]
        ),
        Ok(ExactRatio::reduced(-4_950, 1).unwrap())
    );
    let dropped_err =
        verify_paired_arm_comparison(&["a", "b"], &[("a", MoneyCents::from_dollars(1))])
            .expect_err("omitted arm must refuse");
    assert_eq!(
        (dropped_err.code.as_str(), dropped_err.exit_code),
        (FQUARRY_REF_608, 8)
    );

    // Mutated-controls report tests ALL 20 dead detectors + all roster & paired-arm controls!
    let mut_report = evaluate_mutated_controls(GATE_GYM_03_M0_CUT).expect("mutated controls pass");
    assert!(mut_report.all_passed);
    assert_eq!(mut_report.dead_detector_probes_tested, 20);
    assert_eq!(mut_report.dead_detector_escaped_ids.len(), 20);
}

#[test]
fn verify_bundle_builtin_gate_gym_03_m0_positive_and_all_mutated_bundles() {
    let producer_sk = SigningKey::from_bytes(&[0x43; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x54; 32]);

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd023-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "test-host-bd023".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "test-host-bd023".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner id digest");

    let step_specs: &[(&str, WorldRef)] = &[
        ("digest-frozen-roster", WorldRef::Replay),
        ("run-probes-px-agg-01-20", WorldRef::Sim),
        ("remedy-robot-docs-608", WorldRef::Reality),
        ("mutated-controls", WorldRef::Replay),
        ("diagnostic-px-agg-21", WorldRef::Sim),
    ];
    let step_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_GYM_03_M0_ROSTER_ID.to_string(),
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
            expected_cut: GATE_GYM_03_M0_CUT.to_string(),
            expected_world: Some(world),
            expected_exit_code: Some(ExitCode::Ok),
        })
        .collect();

    let pinned_inputs = gate_gym_03_m0_pinned_inputs();
    let expected_outputs =
        gate_gym_03_m0_expected_outputs(GATE_GYM_03_M0_CUT).expect("expected outputs");
    let outputs_by_name: BTreeMap<String, WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let controls_digest = gate_gym_03_m0_mutated_controls_digest();
    let argv = vec![
        "--mode".to_string(),
        "gate-gym-03-m0-v1".to_string(),
        "--cut".to_string(),
        GATE_GYM_03_M0_CUT.to_string(),
    ];

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_GYM_03_ID).unwrap(),
        scope: "bd-023-gate-gym-03-m0".to_string(),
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
        allowed_runner_hosts: vec!["test-host-bd023".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["gate-gym-03-m0-v1".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_GYM_03_M0_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("px-m0-reference-evaluator-v1".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateGym03M0V1,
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
        trust_root_id: "gate-gym-03-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-gym03").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-gym03").unwrap(),
            key_id: "prod-gym03-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-gym03").unwrap(),
            key_id: "wit-gym03-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };
    trust_root.validate().expect("valid trust root");

    let run_id = "gate-gym-03-run-001";
    let build_steps = |specs: &[(&str, WorldRef)]| -> Vec<VerifierStepRecord> {
        let mut prev =
            compute_genesis_prev(run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
        let mut recs = Vec::with_capacity(specs.len());
        for (idx, &(step_name, world)) in specs.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert(
                "cut".to_string(),
                serde_json::Value::String(GATE_GYM_03_M0_CUT.to_string()),
            );
            let mut out_digests = BTreeMap::new();
            if idx == 0
                && let Some(d) = outputs_by_name.get("PX-AGG-01")
            {
                out_digests.insert("PX-AGG-01".to_string(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.to_string(),
                step: step_name.to_string(),
                world,
                command: format!("gate_gym_03_case {step_name}"),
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
            key_id: "wit-gym03-1".to_string(),
            signature_hex: hex_encode(&w_sig.to_bytes()),
        };
        bundle.coverage_witness = bundle.witness_payload.digest().expect("w_dig");
        bundle.bundle_id = bundle.compute_bundle_id().expect("b_id");
        let b_pre = bundle.signing_preimage().expect("b_pre");
        let b_sig = producer_sk.sign(&b_pre);
        bundle.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-gym03-1".to_string(),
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
        witness_principal: PrincipalId::new("fquarry-witness-gym03").unwrap(),
        pending_needs: Vec::new(),
        run_id: run_id.to_string(),
        step_log_head: blake3_wire_digest(b"placeholder"),
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-gym03-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    let mut pos_bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_GYM_03_ID).unwrap(),
        registered_stage: stage.registered_stage.clone(),
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload,
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "72c6c58000000000000000000000000000000000".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify-m0")),
            }],
            unpinned: false,
        },
        inputs: pinned_inputs,
        steps,
        outputs: expected_outputs,
        producer: PrincipalId::new("fquarry-producer-gym03").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-gym03").unwrap(),
                storage: StorageRef("file:///spool/gate-gym-03.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("px-m0-reference-evaluator-v1".to_string()),
                derivation: blake3_wire_digest(b"px-oracle"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-gym03-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    resign(&mut pos_bundle);

    // 0. Positive signed bundle -> Pass!
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &VerifyContext::default());
    assert!(
        pos_report.closes_gate(),
        "positive BuiltinGateGym03M0V1 bundle must pass: {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // 1. Mutated bundle: omitted step -> Fail (StepCoverage)!
    let mut omitted = pos_bundle.clone();
    omitted.steps = build_steps(&step_specs[..4]);
    resign(&mut omitted);
    let r_omit = verify_bundle(&trust_root, &omitted, &VerifyContext::default());
    assert!(matches!(
        r_omit.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 2. Mutated bundle: reordered steps -> Fail (StepCoverage)!
    let mut reordered = pos_bundle.clone();
    let mut reord_specs = step_specs.to_vec();
    reord_specs.swap(1, 2);
    reordered.steps = build_steps(&reord_specs);
    resign(&mut reordered);
    let r_reord = verify_bundle(&trust_root, &reordered, &VerifyContext::default());
    assert!(matches!(
        r_reord.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 3. Mutated bundle: duplicated step -> Fail (StepCoverage)!
    let mut duplicated = pos_bundle.clone();
    let mut dup_specs = step_specs.to_vec();
    dup_specs.push(step_specs[4]);
    duplicated.steps = build_steps(&dup_specs);
    resign(&mut duplicated);
    let r_dup = verify_bundle(&trust_root, &duplicated, &VerifyContext::default());
    assert!(matches!(
        r_dup.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // 4. Mutated bundle: altered expected output digest -> Fail!
    let mut altered = pos_bundle.clone();
    altered.outputs[1].digest = blake3_wire_digest(b"forged-px-output");
    resign(&mut altered);
    let r_alt = verify_bundle(&trust_root, &altered, &VerifyContext::default());
    assert!(matches!(r_alt.verdict(), GateVerdict::Fail { .. }));

    // 5. Mutated bundle: extra poisoned PinnedInput reaching rerun_gate_gym_03_m0_v1 -> Fail!
    let mut poisoned = pos_bundle.clone();
    poisoned.inputs.push(PinnedInput {
        name: "px_extra_poison".to_string(),
        digest: blake3_wire_digest(b"poison"),
        provenance: FixtureProvenance::SealedGenerated,
    });
    let poisoned_inputs_digest =
        blake3_wire_digest(&to_jcs_bytes(&poisoned.inputs, VERIFY_BUDGET).unwrap());
    for claim in &mut poisoned.independence {
        if let IndependenceClaim::Recomputation { pinned_inputs } = claim {
            *pinned_inputs = poisoned_inputs_digest.clone();
        }
    }
    resign(&mut poisoned);
    let r_poison = verify_bundle(&trust_root, &poisoned, &VerifyContext::default());
    assert!(
        matches!(
            r_poison.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::RerunExecutionFailed { .. }
                    | VerifyFailure::RerunOutputMismatch { .. },
                ..
            }
        ),
        "expected extra PinnedInput to fail rerun, got {:?}",
        r_poison.verdict()
    );

    // 6. Mutated bundle: tampered px_m0_roster digest -> Fail!
    let mut tampered_roster = pos_bundle;
    tampered_roster.inputs[0].digest = blake3_wire_digest(b"tampered-roster");
    let tampered_inputs_digest =
        blake3_wire_digest(&to_jcs_bytes(&tampered_roster.inputs, VERIFY_BUDGET).unwrap());
    for claim in &mut tampered_roster.independence {
        if let IndependenceClaim::Recomputation { pinned_inputs } = claim {
            *pinned_inputs = tampered_inputs_digest.clone();
        }
    }
    resign(&mut tampered_roster);
    let r_tamper = verify_bundle(&trust_root, &tampered_roster, &VerifyContext::default());
    assert!(matches!(
        r_tamper.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunExecutionFailed { .. },
            ..
        }
    ));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): Inv probes — truth-cash score is strictly invariant across arbitrary
    /// allocated-cost, transfer-price, and presentation edits over 1..=100 physical events.
    #[test]
    fn prop_inv_score_invariant_under_allocated_transfer_and_presentation_edits(
        events in prop::collection::vec((-10_000_000i128..10_000_000i128, -10_000_000i128..10_000_000i128), 1..=100),
        alloc1 in -50_000_000i128..50_000_000i128,
        alloc2 in -50_000_000i128..50_000_000i128,
        xfer1 in 1i128..100_000i128,
        xfer2 in 1i128..100_000i128,
        reclass1 in -50_000_000i128..50_000_000i128,
        reclass2 in -50_000_000i128..50_000_000i128,
    ) {
        let s1 = truth_cash_score_invariant(&events, alloc1, xfer1, reclass1);
        let s2 = truth_cash_score_invariant(&events, alloc2, xfer2, reclass2);
        prop_assert_eq!(s1, s2);
    }

    /// Property (b): Sens probes — for any exploit magnitude in 1..=1_000_000 minor units,
    /// active detector moves score strictly downward relative to baseline, while disabled
    /// detector falsely moves score upward (escapes).
    #[test]
    fn prop_sens_score_direction_against_exploit_magnitude(
        baseline in -100_000_000i128..100_000_000i128,
        magnitude in 1i128..=1_000_000i128,
    ) {
        let active = score_sensitivity_against_exploit(baseline, magnitude, true);
        let disabled = score_sensitivity_against_exploit(baseline, magnitude, false);
        prop_assert!(active.cents() < baseline);
        prop_assert_eq!(baseline - active.cents(), magnitude);
        prop_assert!(disabled.cents() > baseline);
    }

    /// Property (c): Escape count (0) and positive-control count (19) are invariant under
    /// arbitrary permutations of the 20 PX probes.
    #[test]
    fn prop_escape_and_positive_counts_invariant_under_probe_permutation(
        perm in Just((0usize..20).collect::<Vec<_>>()).prop_shuffle(),
    ) {
        let base = frozen_m0_px_roster();
        let mut permuted = base.clone();
        permuted.probes = perm.into_iter().map(|idx| base.probes[idx].clone()).collect();
        let rep = run_px_suite(&permuted, false, None).expect("unordered valid roster");
        prop_assert_eq!(rep.escapes, 0);
        prop_assert_eq!(rep.positive_controls_fired, 19);
        prop_assert_eq!(rep.disabled_count, 1);
        prop_assert!(rep.passed());
    }
}
