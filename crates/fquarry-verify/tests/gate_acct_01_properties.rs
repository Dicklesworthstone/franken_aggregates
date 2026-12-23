//! Property and metamorphic tests (§40.4 V3) for `GATE-ACCT-01` (BD-021.01 / `fq-0c6`).
//!
//! Covers all 8 stated generator domains from `fq-0c6`:
//! 1. Allocation conservation & < 1 cent exact-share bound for pool in [0, 10^12], 1..=8 weights <= 10^9
//! 2. KAT-AGG-11 transfer price invariance for p in [0, 1000] $/st & any split of 10,000 st
//! 3. KAT-AGG-01 freight presentation & CA base >= product for billed/carrier in [0, 10^7] cents
//! 4. KAT-AGG-08 ARO cumulative-difference exact face & zero net asset for face <= 10^10, r in (0, 0.2], n in [1, 50]
//! 5. KAT-AGG-06 prospective reserve revision leaves all earlier entries unchanged
//! 6. KAT-AGG-15 reversal + replay permutation of later events adds $0; each slice taxed <= once
//! 7. KAT-AGG-18 any alpha in (0, 0.5) leaves book digest unchanged
//! 8. Unit rescaling on KAT-AGG-02/03/06 leaves every money output unchanged

use fquarry_verify::known_answers::acct::{
    AttributionDisposition, EstimateDisposition, EstimateRevisionRecord, ExactRatio, RoundingRule,
    SeveranceEvent, SeveranceEventKind, SeveranceTrigger, SeveranceTriggerLedger,
    allocate_largest_remainder, book_survey, compute_aro_schedule, compute_freight_and_sales_tax,
    compute_gaussian_update, compute_intersegment_transfer, compute_overhead_absorption,
    compute_prospective_depletion,
};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// 1. Allocation: pool in [0, 10^12] cents, 1..=8 positive weights <= 10^9 ->
    ///    sum == pool, each share within 1 cent of exact rational share, zero-weight stays 0.
    #[test]
    fn prop_allocation_conservation_and_one_cent_bound(
        pool in 0_i128..=1_000_000_000_000_i128,
        weights in proptest::collection::vec(1_u128..=1_000_000_000_u128, 1..=8),
    ) {
        let mut with_waste = weights.clone();
        with_waste.push(0);
        let allocated = allocate_largest_remainder(pool, &with_waste).unwrap();
        prop_assert_eq!(allocated.len(), with_waste.len());
        prop_assert_eq!(allocated[weights.len()], 0);
        let sum: i128 = allocated.iter().sum();
        prop_assert_eq!(sum, pool);

        let total_w: u128 = weights.iter().sum();
        for (&alloc, &w) in allocated.iter().zip(weights.iter()) {
            // Exact bound: |alloc - pool * w / W| < 1  <=>  |alloc * W - pool * w| < W.
            let lhs = (alloc as u128).checked_mul(total_w);
            let rhs = (pool as u128).checked_mul(w);
            if let (Some(l), Some(r)) = (lhs, rhs) {
                prop_assert!(l.abs_diff(r) < total_w);
            }
        }
    }

    /// 2. KAT-AGG-11: any transfer price in [0, 1,000] $/st (0..=100,000 cents/st) and any
    ///    consumed/remaining split of 10,000 st -> consolidated cost = $13 * consumed, bin = $13 * remaining.
    #[test]
    fn prop_kat11_transfer_price_invariance(
        transfer_price_cents in 0_i128..=100_000_i128,
        consumed_st in 0_i128..=10_000_i128,
    ) {
        let remaining_st = 10_000 - consumed_st;
        let res = compute_intersegment_transfer(
            10_000,
            consumed_st,
            remaining_st,
            1_300,
            transfer_price_cents,
        )
        .unwrap();
        prop_assert_eq!(res.consolidated_consumed_cost_cents, 1_300 * consumed_st);
        prop_assert_eq!(res.consolidated_bin_inventory_cents, 1_300 * remaining_st);
        prop_assert_eq!(res.external_cash_cents, 0);
    }

    /// 3. KAT-AGG-01: billed freight and carrier cost in [0, 10^7] cents ->
    ///    principal_revenue - carrier == agent_net, and CA base >= product.
    #[test]
    fn prop_kat01_freight_presentation_and_ca_floor(
        product_cents in 100_i128..=10_000_000_i128,
        billed_freight_cents in 0_i128..=10_000_000_i128,
        carrier_cost_cents in 0_i128..=10_000_000_i128,
    ) {
        let res = compute_freight_and_sales_tax(
            1_000,
            product_cents,
            billed_freight_cents,
            carrier_cost_cents,
            ExactRatio::new(33, 400).unwrap(),
            ExactRatio::new(29, 400).unwrap(),
            RoundingRule::HalfEven,
        )
        .unwrap();
        prop_assert_eq!(
            res.principal_revenue_cents - carrier_cost_cents,
            res.agent_net_revenue_cents
        );
        prop_assert_eq!(
            res.contribution_after_freight_cents,
            res.agent_net_revenue_cents
        );
        prop_assert!(res.ca_base_cents >= product_cents);
    }

    /// 4. KAT-AGG-08 ARO: face <= 10^10 cents, rate in (0, 0.2] (1..=2000 bps), n in [1, 50] years ->
    ///    cumulative-difference posting ends at exactly face before payment, 0 after payment, 0 net asset.
    #[test]
    fn prop_kat08_aro_cumulative_difference_exact_settlement(
        face_cents in 0_i128..=10_000_000_000_i128,
        rate_bps in 1_i128..=2_000_i128,
        years in 1_u32..=50_u32,
    ) {
        let rate = ExactRatio::new(rate_bps, 10_000).unwrap();
        let sched = compute_aro_schedule(face_cents, rate, years, RoundingRule::HalfEven).unwrap();
        prop_assert_eq!(sched.terminal_liability_before_payment_cents, face_cents);
        prop_assert_eq!(sched.terminal_liability_after_payment_cents, 0);
        prop_assert_eq!(sched.terminal_net_asset_cents, 0);
        let acc_sum: i128 = sched.annual_accretions_cents.iter().sum();
        prop_assert_eq!(sched.initial_pv_cents + acc_sum, face_cents);
        let dep_sum: i128 = sched.annual_asset_charges_cents.iter().sum();
        prop_assert_eq!(dep_sum, sched.initial_pv_cents);
    }

    /// 5. KAT-AGG-06: a reserve revision at any date leaves every earlier period entry unchanged.
    #[test]
    fn prop_kat06_prospective_revision_leaves_earlier_entries_unchanged(
        rev_idx in 0_usize..=4_usize,
        delta_st in -10_000_000_i128..=50_000_000_i128,
    ) {
        let sales = [1_000_000_i128, 800_000, 1_200_000, 900_000, 1_100_000, 750_000];
        let base = compute_prospective_depletion(
            6_000_000_000,
            75_000_000,
            &sales,
            rev_idx,
            0,
            RoundingRule::HalfEven,
        )
        .unwrap();
        let revised = compute_prospective_depletion(
            6_000_000_000,
            75_000_000,
            &sales,
            rev_idx,
            delta_st,
            RoundingRule::HalfEven,
        )
        .unwrap();
        prop_assert_eq!(
            &base.period_depletion_cents[..=rev_idx],
            &revised.period_depletion_cents[..=rev_idx]
        );
    }

    /// 6. KAT-AGG-15: reversing and replaying any permutation of later events adds $0,
    ///    and each lot slice is taxed at most once.
    #[test]
    fn prop_kat15_severance_reversal_and_replay_permutation_adds_zero(
        tons in 1_i128..=500_000_i128,
        rate in 1_i128..=500_i128,
        order in Just(vec![0usize, 1, 2, 3]).prop_shuffle(),
        reversed in Just(vec![0usize, 1, 2, 3]).prop_shuffle(),
        replayed in Just(vec![0usize, 1, 2, 3]).prop_shuffle(),
    ) {
        let mut ledger = SeveranceTriggerLedger::new();
        let mk = |id: &str, kind: SeveranceEventKind| SeveranceEvent {
            event_id: id.to_string(),
            lot_slice_id: "slice-a".to_string(),
            quantity_tons: tons,
            kind,
            county_imposition_known: true,
            county_imposes_tax: true,
            road_use_predicate_known: true,
        };
        // First trigger fires once on removal.
        let first = ledger
            .apply(&mk("ev-trigger", SeveranceEventKind::RemoveFromSite), SeveranceTrigger::FirstOfTransportOrSale, rate)
            .unwrap();
        prop_assert_eq!(first, tons * rate);

        let later = [
            mk("later-0", SeveranceEventKind::Sale),
            mk("later-1", SeveranceEventKind::RemoveFromSite),
            mk("later-2", SeveranceEventKind::FirstUseFromStockpile),
            mk("later-3", SeveranceEventKind::MoveToContiguousFootprint),
        ];
        for idx in order {
            let add = ledger
                .apply(&later[idx], SeveranceTrigger::FirstOfTransportOrSale, rate)
                .unwrap();
            prop_assert_eq!(add, 0);
        }
        for idx in reversed {
            ledger.reverse_later_event(&later[idx].event_id);
        }
        for idx in replayed {
            let replay = ledger
                .apply(&later[idx], SeveranceTrigger::FirstOfTransportOrSale, rate)
                .unwrap();
            prop_assert_eq!(replay, 0);
        }
        prop_assert_eq!(ledger.slice_tax_cents("slice-a"), tons * rate);
        prop_assert_eq!(ledger.total_tax_cents(), tons * rate);
    }

    /// 7. KAT-AGG-18: any alpha in (0, 0.5) with fixed evidence and policy leaves book digest unchanged. The label of
    ///    the residual does follow alpha: a survey up to 2,600 st off has a tail between 0.0002 and 1.
    #[test]
    fn prop_kat18_alpha_invariance(
        half_survey in 3_700_i128..=6_300_i128,
        approved in any::<bool>(),
        strict_bps in 1_i128..=4_999_i128,
        loose_bps in 1_i128..=4_999_i128,
    ) {
        let (strict_bps, loose_bps) = (strict_bps.min(loose_bps), strict_bps.max(loose_bps));
        let update = compute_gaussian_update(10_000, 500, 2 * half_survey, 500).unwrap();
        let record = EstimateRevisionRecord {
            estimate_id: "est-1".into(),
            attribution_ref: "attr-1".into(),
            prior_method: "scale-book".into(),
            new_method: "gaussian-blend".into(),
            evidence_sources: vec!["raw:prior".into(), "raw:survey".into()],
            uncertainty_support: "sd-500".into(),
            materiality: "basis-1".into(),
            controller_approval: "role:controller".into(),
            affected_period: "2026-Q1".into(),
            disposition: EstimateDisposition::EstimatedBalanceRevision,
        };
        let book = |alpha_bps| {
            let alpha = ExactRatio::new(alpha_bps, 10_000).unwrap();
            let rate = ExactRatio::new(22_000, 1_653).unwrap();
            book_survey(10_000, &update, rate, alpha, approved.then_some(&record)).unwrap()
        };
        let (strict, loose) = (book(strict_bps), book(loose_bps));
        prop_assert_eq!(&strict.digest, &loose.digest);
        prop_assert_eq!(strict.posted_st, if approved { half_survey - 5_000 } else { 0 });
        prop_assert_eq!(loose.posted_st, strict.posted_st);
        // What a strict test calls an anomaly, a looser one does too.
        prop_assert!(
            strict.label != AttributionDisposition::AnomalyUnattributed || loose.label == strict.label
        );
    }

    /// 8. Unit rescaling metamorphic property: restating KAT-AGG-02/03/06 quantities in a rescaled
    ///    unit (factor k) with rates inversely rescaled leaves every money output unchanged.
    #[test]
    fn prop_unit_rescaling_invariance_kat02_03_06(
        scale_idx in 0_usize..6_usize,
    ) {
        let factors = [2_i128, 5, 10, 20, 100, 2000];
        let k = factors[scale_idx];
        let ku = k as u128;

        // KAT-AGG-02: physical and RSV allocations scale weights uniformly by k -> identical cents.
        let rsv_base = allocate_largest_remainder(110_000_000, &[800_000, 420_000, 325_000, 108_000, 0]).unwrap();
        let rsv_scaled = allocate_largest_remainder(
            110_000_000,
            &[800_000 * ku, 420_000 * ku, 325_000 * ku, 108_000 * ku, 0],
        )
        .unwrap();
        prop_assert_eq!(rsv_base, rsv_scaled);

        let phys_base = allocate_largest_remainder(110_000_000, &[40_000, 20_000, 25_000, 12_000, 0]).unwrap();
        let phys_scaled = allocate_largest_remainder(
            110_000_000,
            &[40_000 * ku, 20_000 * ku, 25_000 * ku, 12_000 * ku, 0],
        )
        .unwrap();
        prop_assert_eq!(phys_base, phys_scaled);

        // KAT-AGG-03: normal capacity, band, and actual feed scaled by k -> identical absorbed & abnormal cents.
        let abs_base = compute_overhead_absorption(45_000_000, 110_000, 95_000, 60_000, RoundingRule::HalfEven).unwrap();
        let abs_scaled = compute_overhead_absorption(45_000_000, 110_000 * k, 95_000 * k, 60_000 * k, RoundingRule::HalfEven).unwrap();
        prop_assert_eq!(abs_base.absorbed_cents, abs_scaled.absorbed_cents);
        prop_assert_eq!(abs_base.abnormal_idle_cents, abs_scaled.abnormal_idle_cents);
        prop_assert_eq!(
            abs_scaled.exact_rate_usd_per_st.checked_mul(ExactRatio::from_int(k)).unwrap(),
            abs_base.exact_rate_usd_per_st
        );

        // KAT-AGG-06: reserves, sales, and revision scaled by k -> identical H1, H2, and full-year depletion cents.
        let dep_base = compute_prospective_depletion(
            6_000_000_000,
            75_000_000,
            &[1_000_000, 1_000_000],
            0,
            15_000_000,
            RoundingRule::HalfEven,
        )
        .unwrap();
        let dep_scaled = compute_prospective_depletion(
            6_000_000_000,
            75_000_000 * k,
            &[1_000_000 * k, 1_000_000 * k],
            0,
            15_000_000 * k,
            RoundingRule::HalfEven,
        )
        .unwrap();
        prop_assert_eq!(dep_base.period_depletion_cents, dep_scaled.period_depletion_cents);
        prop_assert_eq!(dep_base.total_depletion_cents, dep_scaled.total_depletion_cents);
    }
}
