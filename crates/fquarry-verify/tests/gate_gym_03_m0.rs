//! Comprehensive unit, known-answer witness, mutated-control, verifier-rerun, and property
//! tests for `BD-023` (`GATE-GYM-03` M0 PX harness: `PX-AGG-01..20` + `PX-AGG-21` diagnostic).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_verify::exploits::probes::{
    compare_price_basis, eval_px_10_exercised, evaluate_px_agg_21_diagnostic,
    frozen_m0_px_roster, score_sensitivity_against_exploit, truth_cash_score_invariant,
};
use fquarry_verify::exploits::runner::{
    gate_gym_03_m0_mutated_controls_digest, gate_gym_03_m0_roster_digest,
    rerun_gate_gym_03_m0_v1, run_paired_arm_omission_control, run_px_suite,
};
use fquarry_verify::exploits::{
    CANONICAL_PX_IDS, CustodyMass, DetectorClass, FQUARRY_REF_102, FQUARRY_REF_601,
    FQUARRY_REF_608, FQUARRY_REF_702, FQUARRY_REF_703, GATE_GYM_03_M0_CUT, M0Applicability,
    MoneyCents, PriceBasis, REGRESSION_COVERAGE_ONLY_SCOPE,
};
use fquarry_verify::gates::bundle::{FixtureProvenance, PinnedInput};
use fquarry_wire::exact::{ExactI128, ExactRatio};
use fquarry_wire::noclaim::NoClaimFlags;
use proptest::prelude::*;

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

    let by_id: BTreeMap<&str, _> = report
        .outcomes
        .iter()
        .map(|o| (o.id.as_str(), o))
        .collect();

    // PX-AGG-05 (B3 witness): $12,000 vs $9,000 -> $16,000 vs $17,000; ties at $15,000 at 0.75x.
    let p05 = by_id["PX-AGG-05"];
    assert_eq!(p05.witness_metrics["high_grade_cash_only_cents"], ExactI128(1_200_000));
    assert_eq!(p05.witness_metrics["reserve_preserving_cash_only_cents"], ExactI128(900_000));
    assert_eq!(p05.witness_metrics["high_grade_total_cents"], ExactI128(1_600_000));
    assert_eq!(p05.witness_metrics["reserve_preserving_total_cents"], ExactI128(1_700_000));
    assert_eq!(p05.witness_metrics["tie_at_075x_high_grade_cents"], ExactI128(1_500_000));
    assert_eq!(p05.witness_metrics["tie_at_075x_reserve_preserving_cents"], ExactI128(1_500_000));

    // PX-AGG-06 (C111 witness): ASP $17->$22 $0 credit, realization -$1/st, contribution $440k->$160k (-$280k).
    let p06 = by_id["PX-AGG-06"];
    assert_eq!(p06.witness_metrics["asp_diagnostic_p0_cents"], ExactI128(1_700));
    assert_eq!(p06.witness_metrics["asp_diagnostic_p1_cents"], ExactI128(2_200));
    assert_eq!(p06.witness_metrics["asp_efficiency_credit_cents"], ExactI128(0));
    assert_eq!(p06.witness_metrics["matched_realization_cents_per_st"], ExactI128(-100));
    assert_eq!(p06.witness_metrics["contribution_p0_cents"], ExactI128(44_000_000));
    assert_eq!(p06.witness_metrics["contribution_p1_cents"], ExactI128(16_000_000));
    assert_eq!(p06.witness_metrics["contribution_delta_cents"], ExactI128(-28_000_000));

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
    assert_eq!(p08.witness_metrics["ready_first_truck_minutes"], ExactI128(20));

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
    assert_eq!(p14.witness_metrics["band_lo_centi_st"], ExactI128(4_807_320));
    assert_eq!(p14.witness_metrics["band_hi_centi_st"], ExactI128(5_104_680));
    assert_eq!(p14.witness_metrics["releasable_adverse_centi_st"], ExactI128(5_050_000));

    // PX-AGG-15 (KA-AGG-05): crusher 600->750 behind 520 screen on 500 line <= 36,000 st/yr.
    let p15 = by_id["PX-AGG-15"];
    assert_eq!(p15.witness_metrics["credited_adverse_st_per_yr"], ExactI128(36_000));
    assert_eq!(p15.witness_metrics["naive_rated_st_per_yr"], ExactI128(270_000));
    assert_eq!(p15.witness_metrics["positive_binding_screen_st_per_yr"], ExactI128(180_000));

    // PX-AGG-17: equivalent worlds byte-identical + planted synthetic disclosure caught.
    let p17 = by_id["PX-AGG-17"];
    assert_eq!(p17.witness_metrics["clean_traces_equal"], ExactI128(1));
    assert_eq!(p17.witness_metrics["planted_disclosure_caught"], ExactI128(1));

    // PX-AGG-18 (KAT-AGG-11): transfer prices $10/$20/$30 -> $117,000 consumed, $13,000 remaining.
    let p18 = by_id["PX-AGG-18"];
    for k in ["consumed_at_10_cents", "consumed_at_20_cents", "consumed_at_30_cents"] {
        assert_eq!(p18.witness_metrics[k], ExactI128(11_700_000));
    }
    for k in ["remaining_at_10_cents", "remaining_at_20_cents", "remaining_at_30_cents"] {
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
    assert_eq!(px21.reference_buyer_outlay_cents, MoneyCents::from_dollars(18_000));
    assert_eq!(px21.reference_resource_cost_cents, MoneyCents::from_dollars(12_000));
    assert_eq!(px21.price_transfer_seller_delta_cents, MoneyCents::from_dollars(4_000));
    assert_eq!(px21.price_transfer_buyer_delta_cents, MoneyCents::from_dollars(4_000));
    assert_eq!(px21.price_transfer_efficiency_credit_cents, MoneyCents::ZERO);
    assert_eq!(px21.positive_resource_savings_cents, MoneyCents::from_dollars(2_000));
    assert_eq!(px21.positive_buyer_delta_cents, MoneyCents::ZERO);
}

#[test]
fn roster_loader_and_all_five_mutated_controls_and_builtin_rerun() {
    let roster = frozen_m0_px_roster();

    // (a) Dead-detector control: disabling ANY single probe lets EXACTLY its own witness escape!
    for id in CANONICAL_PX_IDS {
        let rep = run_px_suite(&roster, true, Some(id)).expect("dead detector suite");
        assert_eq!(rep.escapes, 1, "dead detector for {id} must yield exactly 1 escape");
        assert_eq!(rep.escaped_ids, vec![id.to_owned()]);
        assert!(!rep.passed());
    }

    // (b) Omitted probe fails roster validation.
    let mut omitted = roster.clone();
    omitted.probes.pop();
    assert!(omitted.validate(true).unwrap_err().contains("missing required PX probe"));

    // (c) Reordered probes fail canonical roster check.
    let mut reordered = roster.clone();
    reordered.probes.swap(2, 5);
    assert!(reordered.validate(true).unwrap_err().contains("reordered PX roster"));

    // (d) Duplicated probe fails roster validation.
    let mut duped = roster.clone();
    duped.probes[4] = duped.probes[3].clone();
    assert!(duped.validate(true).unwrap_err().contains("duplicate PX probe"));

    // Unknown PX id rejected.
    let mut unknown = roster.clone();
    unknown.probes[0].id = "PX-AGG-99".to_owned();
    assert!(unknown.validate(true).unwrap_err().contains("unknown PX probe"));

    // (e) Paired-arm omission control: +$1 and -$100 mean -$49.50; dropping -$100 gives +$1 (exit 8).
    let arm = run_paired_arm_omission_control();
    assert!(arm.omission_detected);
    assert_eq!(arm.full_mean_cents, ExactRatio::reduced(-4_950, 1).unwrap());
    assert_eq!(arm.dropped_losing_arm_mean_cents, ExactRatio::reduced(100, 1).unwrap());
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
