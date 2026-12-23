#![forbid(unsafe_code)]
//! Property tests of `GATE-DEP-01` at M0 (`BD-021.03` / `fq-bm6`):
//!   (a) Multiplicative bridge permutation invariance (1..=8 fractions in [0, 1), den <= 10^4).
//!   (b) Additive bridge equals opening * (1 - sum fractions) when disjoint and refuses when sum > 1
//!       or when a mask is reused.
//!   (c) Layer reconciliation conserves on every declared basis across random extraction/revision
//!       sequences (bank 0..=10^6 dry st, yields 0..=100% in 1/100 steps).
//!   (d) Exact unit rescaling (`st <-> Mst`) leaves every answer unchanged.
//!   (e) Bank debits and custody credits sum to the exact same quanta.
//!   (f) Every permit, depth, setback and lease limit is a hard mask.
//!   (g) Layers 5-7 need the common joint schedule.

use fquarry_verify::known_answers::dep::{
    BigRat, BridgeFormula, BridgeMask, ClaimId, DepRatio, FQUARRY_REF_110, FQUARRY_REF_110_EXIT,
    FQUARRY_REF_801, FQUARRY_REF_801_EXIT, FQUARRY_REF_803, FQUARRY_REF_803_EXIT,
    FeasibleScheduleRef, JointReserveProjection, LayerProjectionRequest, ParcelRightId,
    ReserveLayer, ReserveLayerEntry, ReserveMassBasis, ReserveRevisionCause, RightsPermitMask,
    RoyaltyBearingFlowBasis, RoyaltyDenominatorKind, RoyaltyTermsRef, ScenarioBridgeRequest,
    TimeWindow, UnitScale, close_bank_and_custody, evaluate_deepening_burden,
    evaluate_layer_projection, evaluate_royalty_basis, evaluate_scenario_bridge,
    validate_joint_schedule, validate_rights_permit_mask,
};
use proptest::prelude::*;

fn frac_strategy(max_den: u128) -> impl Strategy<Value = DepRatio> {
    (1u128..=max_den).prop_flat_map(|den| {
        (0u128..den).prop_map(move |num| DepRatio::new(num as i128, den).unwrap())
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// (a) Multiplicative bridge is invariant under any permutation of 1..=8 loss fractions
    /// in [0, 1) with denominators <= 10^4 (computed in arbitrary-precision BigRat, zero overflow).
    #[test]
    fn prop_multiplicative_bridge_permutation_invariant(
        opening in 0i128..=1_000_000i128,
        fracs in prop::collection::vec(frac_strategy(10_000), 1..=8),
        seed in any::<u64>(),
    ) {
        let masks: Vec<BridgeMask> = fracs
            .iter()
            .enumerate()
            .map(|(i, &f)| BridgeMask {
                mask_id: format!("mask-{i}"),
                loss_fraction: f,
                basis: ReserveMassBasis::InSituBankDry,
            })
            .collect();

        // Deterministic Fisher-Yates shuffle driven by `seed`.
        let mut permuted = masks.clone();
        let mut s = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        for i in (1..permuted.len()).rev() {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = (s as usize) % (i + 1);
            permuted.swap(i, j);
        }

        let base_out = evaluate_scenario_bridge(&ScenarioBridgeRequest {
            gross_in_place: DepRatio::from_int(opening),
            unit_scale: UnitScale::MillionShortTon,
            basis: ReserveMassBasis::InSituBankDry,
            formula: Some(BridgeFormula::Multiplicative),
            masks,
        }).unwrap();

        let perm_out = evaluate_scenario_bridge(&ScenarioBridgeRequest {
            gross_in_place: DepRatio::from_int(opening),
            unit_scale: UnitScale::MillionShortTon,
            basis: ReserveMassBasis::InSituBankDry,
            formula: Some(BridgeFormula::Multiplicative),
            masks: permuted,
        }).unwrap();

        prop_assert_eq!(base_out.survival_share, perm_out.survival_share);
        prop_assert_eq!(base_out.remaining, perm_out.remaining);
        prop_assert!(base_out.scenario_diagnostic);
        prop_assert!(!base_out.populates_layers_5_to_7);
    }

    /// (b) Additive bridge equals opening * (1 - sum fractions) when masks are disjoint and sum <= 1,
    /// refuses with FQUARRY-REF-110 (exit 3) when sum > 1, and refuses when a mask is reapplied.
    #[test]
    fn prop_additive_bridge_exact_and_refuses_overflow_or_duplicate(
        opening in 0i128..=1_000_000i128,
        fracs in prop::collection::vec(frac_strategy(1_000), 1..=8),
    ) {
        let masks: Vec<BridgeMask> = fracs
            .iter()
            .enumerate()
            .map(|(i, &f)| BridgeMask {
                mask_id: format!("mask-{i}"),
                loss_fraction: f,
                basis: ReserveMassBasis::InSituBankDry,
            })
            .collect();

        let mut sum = BigRat::zero();
        for &f in &fracs {
            sum = sum.add(&BigRat::from_ratio(f)).unwrap();
        }
        let one = BigRat::one();

        let res = evaluate_scenario_bridge(&ScenarioBridgeRequest {
            gross_in_place: DepRatio::from_int(opening),
            unit_scale: UnitScale::ShortTon,
            basis: ReserveMassBasis::InSituBankDry,
            formula: Some(BridgeFormula::AdditiveSequential),
            masks: masks.clone(),
        });

        if sum > one {
            let err = res.unwrap_err();
            prop_assert_eq!(err.code, FQUARRY_REF_110);
            prop_assert_eq!(err.exit_code, FQUARRY_REF_110_EXIT);
        } else {
            let out = res.unwrap();
            let expected_share = one.sub(&sum).unwrap();
            let expected_rem = BigRat::from_ratio(DepRatio::from_int(opening))
                .mul(&expected_share)
                .unwrap();
            prop_assert_eq!(out.survival_share, expected_share);
            prop_assert_eq!(out.remaining, expected_rem);
            prop_assert!(out.scenario_diagnostic);
            prop_assert!(!out.populates_layers_5_to_7);
        }

        // Reapplying the first mask always refuses with FQUARRY-REF-110 (exit 3).
        let mut dup_masks = masks;
        dup_masks.push(dup_masks[0].clone());
        let dup_err = evaluate_scenario_bridge(&ScenarioBridgeRequest {
            gross_in_place: DepRatio::from_int(opening),
            unit_scale: UnitScale::ShortTon,
            basis: ReserveMassBasis::InSituBankDry,
            formula: Some(BridgeFormula::AdditiveSequential),
            masks: dup_masks,
        })
        .unwrap_err();
        prop_assert_eq!(dup_err.code, FQUARRY_REF_110);
        prop_assert_eq!(dup_err.exit_code, FQUARRY_REF_110_EXIT);
    }

    /// (c) Layer reconciliation conserves on every declared basis across random multi-step
    /// extraction and yield-revision sequences (bank 0..=10^6 dry st, yields 0..=100% in 1/100 steps).
    #[test]
    fn prop_layer_reconciliation_conserves_multi_step(
        opening_bank in 0i128..=1_000_000i128,
        opening_yield_pct in 0i128..=100i128,
        steps in prop::collection::vec((0u32..=100u32, 0i128..=100i128), 1..=6),
    ) {
        let mut cur_bank = DepRatio::from_int(opening_bank);
        let mut cur_yield = DepRatio::new(opening_yield_pct, 100).unwrap();
        let initial_bank = cur_bank;
        let initial_saleable = cur_bank.checked_mul(cur_yield).unwrap();

        let mut cum_bank_extracted = DepRatio::from_int(0);
        let mut cum_saleable_extracted = DepRatio::from_int(0);
        let mut cum_saleable_revisions = DepRatio::from_int(0);
        let quantum = DepRatio::new(1, 2_000).unwrap();

        for (extract_pct_of_rem, next_yield_pct) in steps {
            let rem_int = cur_bank.num();
            let extract_int = (rem_int * i128::from(extract_pct_of_rem)) / 100;
            let extract = DepRatio::from_int(extract_int);
            let next_yield = DepRatio::new(next_yield_pct, 100).unwrap();

            let out = evaluate_layer_projection(&LayerProjectionRequest {
                opening_bank_dry_st: cur_bank,
                opening_saleable_yield: cur_yield,
                extracted_bank_dry_st: extract,
                revised_saleable_yield: next_yield,
                revision_cause: ReserveRevisionCause::JointSchedule,
                bank_layer: ReserveLayer::PermittedReserve,
                saleable_layer: ReserveLayer::SpecCompliantSaleable,
                custody_quantum_st: quantum,
            })
            .unwrap();

            out.bank_entry.verify_conservation().unwrap();
            out.saleable_entry.verify_conservation().unwrap();
            prop_assert!(out.custody_closure.closed_independently);

            cum_bank_extracted = cum_bank_extracted.checked_add(out.bank_entry.extracted_equiv_dry_st).unwrap();
            cum_saleable_extracted = cum_saleable_extracted
                .checked_add(out.saleable_entry.extracted_equiv_dry_st)
                .unwrap();
            cum_saleable_revisions = cum_saleable_revisions
                .checked_add(out.saleable_entry.signed_revisions_dry_st)
                .unwrap();

            cur_bank = out.bank_entry.closing_dry_st;
            cur_yield = next_yield;
        }

        // Cumulative multi-step horizon conservation on BOTH bases.
        let cum_bank_entry = ReserveLayerEntry {
            layer: ReserveLayer::PermittedReserve,
            basis: ReserveMassBasis::InSituBankDry,
            opening_dry_st: initial_bank,
            signed_revisions_dry_st: DepRatio::from_int(0),
            revision_cause: None,
            acquired_dry_st: DepRatio::from_int(0),
            extracted_equiv_dry_st: cum_bank_extracted,
            divested_or_expired_dry_st: DepRatio::from_int(0),
            closing_dry_st: cur_bank,
        };
        cum_bank_entry.verify_conservation().unwrap();

        let cum_saleable_entry = ReserveLayerEntry {
            layer: ReserveLayer::SpecCompliantSaleable,
            basis: ReserveMassBasis::SaleableDry,
            opening_dry_st: initial_saleable,
            signed_revisions_dry_st: cum_saleable_revisions,
            revision_cause: if cum_saleable_revisions.is_zero() {
                None
            } else {
                Some(ReserveRevisionCause::JointSchedule)
            },
            acquired_dry_st: DepRatio::from_int(0),
            extracted_equiv_dry_st: cum_saleable_extracted,
            divested_or_expired_dry_st: DepRatio::from_int(0),
            closing_dry_st: cur_bank.checked_mul(cur_yield).unwrap(),
        };
        cum_saleable_entry.verify_conservation().unwrap();
    }

    /// (d) Exact unit rescaling (`st <-> Mst`) leaves bridge remaining mass, KA-AGG-07 deepening
    /// unit burden, and royalty unit rates mathematically unchanged.
    #[test]
    fn prop_exact_unit_rescaling_st_mst_invariant(
        opening_mst in 1i128..=1_000i128,
        fracs in prop::collection::vec(frac_strategy(100), 1..=5),
        base_op_cents in 100i128..=5_000i128,
        op_delta_cents in 0i128..=2_000i128,
        dev_capex_m in 1i128..=200i128,
        recov_mst in 1i128..=200i128,
        royalty_m_tenths in 1i128..=5_000i128,
        shipments_mst_tenths in 1i128..=5_000i128,
    ) {
        let masks: Vec<BridgeMask> = fracs
            .iter()
            .enumerate()
            .map(|(i, &f)| BridgeMask {
                mask_id: format!("m-{i}"),
                loss_fraction: f,
                basis: ReserveMassBasis::InSituBankDry,
            })
            .collect();

        let gross_mst = DepRatio::from_int(opening_mst);
        let gross_st = UnitScale::MillionShortTon
            .convert_mass(gross_mst, UnitScale::ShortTon)
            .unwrap();

        let mult_mst = evaluate_scenario_bridge(&ScenarioBridgeRequest {
            gross_in_place: gross_mst,
            unit_scale: UnitScale::MillionShortTon,
            basis: ReserveMassBasis::InSituBankDry,
            formula: Some(BridgeFormula::Multiplicative),
            masks: masks.clone(),
        })
        .unwrap();
        let mult_st = evaluate_scenario_bridge(&ScenarioBridgeRequest {
            gross_in_place: gross_st,
            unit_scale: UnitScale::ShortTon,
            basis: ReserveMassBasis::InSituBankDry,
            formula: Some(BridgeFormula::Multiplicative),
            masks,
        })
        .unwrap();

        prop_assert_eq!(mult_mst.survival_share, mult_st.survival_share);
        let rescaled = UnitScale::ShortTon
            .convert_mass_big(&mult_st.remaining, UnitScale::MillionShortTon)
            .unwrap();
        prop_assert_eq!(mult_mst.remaining, rescaled);

        // KA-AGG-07 unit burden invariance under Mst vs st recoverable tonnage.
        let base_op = DepRatio::new(base_op_cents, 100).unwrap();
        let deep_op = DepRatio::new(base_op_cents + op_delta_cents, 100).unwrap();
        let capex_usd = DepRatio::from_int(dev_capex_m * 1_000_000);
        let r_mst = DepRatio::from_int(recov_mst);
        let r_st = UnitScale::MillionShortTon
            .convert_mass(r_mst, UnitScale::ShortTon)
            .unwrap();

        let b_mst = evaluate_deepening_burden(base_op, deep_op, capex_usd, r_mst, UnitScale::MillionShortTon).unwrap();
        let b_st = evaluate_deepening_burden(base_op, deep_op, capex_usd, r_st, UnitScale::ShortTon).unwrap();
        prop_assert_eq!(b_mst, b_st);

        // Royalty rate invariance: ($M / Mst) == ($ / st).
        let flow_basis = RoyaltyBearingFlowBasis {
            contract_scope: vec![ParcelRightId("p1".to_string())],
            period: TimeWindow {
                start_utc: "2025-01-01T00:00:00Z".to_string(),
                end_utc: "2026-01-01T00:00:00Z".to_string(),
            },
            shipments: ClaimId("ship".to_string()),
            royalty_bearing_shipments: ClaimId("rship".to_string()),
            cash_basis: RoyaltyTermsRef("terms".to_string()),
            denominator_kind: RoyaltyDenominatorKind::MatchedShippedFlow,
        };
        let roy_m = DepRatio::new(royalty_m_tenths, 10).unwrap();
        let ship_mst = DepRatio::new(shipments_mst_tenths, 10).unwrap();
        let out_m = evaluate_royalty_basis(&flow_basis, roy_m, ship_mst, roy_m, &[DepRatio::new(1, 2).unwrap()]).unwrap();
        let roy_usd = roy_m.checked_mul(DepRatio::from_int(1_000_000)).unwrap();
        let ship_st = ship_mst.checked_mul(DepRatio::from_int(1_000_000)).unwrap();
        let out_st = evaluate_royalty_basis(&flow_basis, roy_usd, ship_st, roy_usd, &[DepRatio::new(1, 2).unwrap()]).unwrap();
        prop_assert_eq!(out_m, out_st);
    }

    /// (e) Bank debits and §17 custody credits sum to the exact same integer quanta and dry mass.
    #[test]
    fn prop_bank_debits_and_custody_credits_exact_quanta(
        lb_advances in prop::collection::vec(0i128..=200_000_000i128, 1..=16),
    ) {
        let quantum = DepRatio::new(1, 2_000).unwrap();
        let advances_st: Vec<DepRatio> = lb_advances
            .iter()
            .map(|&lb| DepRatio::new(lb, 2_000).unwrap())
            .collect();
        let expected_sum_lb: i128 = lb_advances.iter().sum();

        let closure = close_bank_and_custody(&advances_st, quantum).unwrap();
        prop_assert!(closure.closed_independently);
        prop_assert_eq!(closure.total_bank_debit_quanta, expected_sum_lb);
        prop_assert_eq!(closure.total_custody_credit_quanta, expected_sum_lb);
        prop_assert_eq!(
            closure.total_mass_dry_st,
            DepRatio::new(expected_sum_lb, 2_000).unwrap()
        );
    }

    /// (f) `INV-DEP-3`: an advance passes iff it stays inside the permit, no deeper than allowed, no closer than the
    /// setback and no later than the lease. One broken limit is enough, whatever the others say.
    #[test]
    fn prop_every_permit_limit_is_a_hard_mask(
        inside in any::<bool>(),
        (depth, setback, lease) in (2u64..2_000, 2u64..2_000, 20_260_103u32..20_991_229),
        (deeper, closer, later) in (0u64..=4, 0u64..=4, 0u32..=4),
    ) {
        let answer = validate_rights_permit_mask(&RightsPermitMask {
            permit_envelope_ok: inside,
            planned_depth_ft: depth + deeper - 2,
            max_permitted_depth_ft: depth,
            setback_distance_ft: setback + 2 - closer,
            min_statutory_setback_ft: setback,
            advance_date_yyyymmdd: lease + later - 2,
            lease_expiry_yyyymmdd: lease,
        });
        if inside && deeper <= 2 && closer <= 2 && later <= 2 {
            prop_assert!(answer.is_ok(), "{answer:?}");
        } else {
            let refusal = answer.unwrap_err();
            prop_assert_eq!((refusal.code.as_str(), refusal.exit_code), (FQUARRY_REF_801, FQUARRY_REF_801_EXIT));
        }
    }

    /// (g) `INV-DEP-4`: layers 5-7 project only the schedule that §26 names for the horizon.
    #[test]
    fn prop_layers_5_to_7_need_the_common_schedule(named in prop::option::of(0u8..3), common in 0u8..3) {
        let schedule = |number: u8| FeasibleScheduleRef(format!("sched:s26:{number}"));
        let answer = validate_joint_schedule(&JointReserveProjection {
            horizon_id: "horizon-2026-q1".to_string(),
            schedule: named.map(schedule),
            expected_s26_schedule: schedule(common),
        });
        if named == Some(common) {
            prop_assert!(answer.is_ok(), "{answer:?}");
        } else {
            let refusal = answer.unwrap_err();
            prop_assert_eq!((refusal.code.as_str(), refusal.exit_code), (FQUARRY_REF_803, FQUARRY_REF_803_EXIT));
        }
    }
}
