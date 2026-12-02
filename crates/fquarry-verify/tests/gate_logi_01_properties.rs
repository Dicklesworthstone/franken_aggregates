//! Property tests (§40.4 V3) for `GATE-LOGI-01` (BD-021.12 / `fq-87d`).
//!
//! Covers all four required properties (a)–(d) with zero floating-point arithmetic:
//! (a) Consolidated affiliate gain is invariant under any exact transfer price T in [$0, $50]/st.
//! (b) Allocator never assigns more than a source's cap, conserves demand = local + rail + truck,
//!     and achieves exact minimum cost (demand 0–5,000 st, caps 0–5,000 st, prices $1–$60/st).
//! (c) Break-even volume × margin == fixed cost for any fixed $0–$10M and margin $0.01–$20/st,
//!     and explicit annual <-> monthly conversion preserves break-even.
//! (d) Short-ton <-> metric-tonne rescaling with exact 0.90718474 (45,359,237 / 50,000,000) leaves
//!     $/load unchanged and never happens implicitly (unconverted comparison refuses REF-102).

use fquarry_verify::known_answers::logi::{
    ExactRatio, FQUARRY_REF_102, FQUARRY_REF_102_EXIT, PeriodBasis, PresentationMode, SupplySource,
    TonUnit, UnitRate, affiliate_gain, break_even_volume, cheapest_feasible_allocation,
    compare_landed_rates, convert_period_fixed_and_volume, convert_rate_and_qty_short_metric,
};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// (a) Consolidated affiliate gain is invariant under any exact transfer price T in [$0, $50]/st.
    #[test]
    fn prop_a_affiliate_gain_invariant_under_transfer_price_0_to_50(
        t_num in 0_i128..=5_000_i128,
        t_den in 1_u128..=100_u128,
    ) {
        // Bound exact T to [0, 50] USD/st.
        let scaled_num = t_num % (50 * (t_den as i128) + 1);
        let t = ExactRatio::new(scaled_num, t_den).unwrap();
        let vc = UnitRate::payable_short_delivered(ExactRatio::from_int(12));
        let ext = UnitRate::payable_short_delivered(ExactRatio::from_int(23));
        let aff = UnitRate::payable_short_delivered(ExactRatio::from_int(26));
        let tp = UnitRate::payable_short_delivered(t);

        let gross = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Gross).unwrap();
        let net = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Net).unwrap();
        prop_assert_eq!(gross.internal_saving, ExactRatio::from_int(14));
        prop_assert_eq!(gross.external_contribution, ExactRatio::from_int(11));
        prop_assert_eq!(gross.consolidated_gain, ExactRatio::from_int(3));
        prop_assert!(gross.intercompany_external_cash.is_zero());
        prop_assert_eq!(net.consolidated_gain, gross.consolidated_gain);
        prop_assert_eq!(net.internal_saving, gross.internal_saving);
    }

    /// (b) Allocator respects every source cap, conserves demand = local + rail + truck, and
    ///     cannot be improved by any feasible 1-ton pairwise shift (exact LP optimality).
    #[test]
    fn prop_b_allocator_caps_conservation_and_optimality(
        demand in 0_u64..=5_000_u64,
        cap_local in 0_u64..=5_000_u64,
        cap_rail in 0_u64..=5_000_u64,
        cap_truck_extra in 0_u64..=5_000_u64,
        p_local_cents in 100_i128..=6_000_i128,
        p_rail_cents in 100_i128..=6_000_i128,
        p_truck_cents in 100_i128..=6_000_i128,
    ) {
        // Ensure feasibility while keeping caps within [0, 5000] (clamping demand to total cap).
        let cap_truck = cap_truck_extra;
        let total_cap = cap_local + cap_rail + cap_truck;
        let feasible_demand = demand.min(total_cap);

        let caps = [cap_local, cap_rail, cap_truck];
        let prices = [
            ExactRatio::new(p_local_cents, 100).unwrap(),
            ExactRatio::new(p_rail_cents, 100).unwrap(),
            ExactRatio::new(p_truck_cents, 100).unwrap(),
        ];
        let sources = [
            SupplySource {
                name: "local".to_string(),
                price: UnitRate::payable_short_delivered(prices[0]),
                cap_st: Some(caps[0]),
            },
            SupplySource {
                name: "rail".to_string(),
                price: UnitRate::payable_short_delivered(prices[1]),
                cap_st: Some(caps[1]),
            },
            SupplySource {
                name: "remote_truck".to_string(),
                price: UnitRate::payable_short_delivered(prices[2]),
                cap_st: Some(caps[2]),
            },
        ];

        let res = cheapest_feasible_allocation(feasible_demand, &sources).unwrap();
        let q = [res.assigned[0].1, res.assigned[1].1, res.assigned[2].1];
        prop_assert_eq!(q[0] + q[1] + q[2], feasible_demand);
        prop_assert_eq!(res.total_tons, feasible_demand);
        for i in 0..3 {
            prop_assert!(q[i] <= caps[i]);
        }
        // Optimality: if source i has q[i] > 0 and source j has spare cap q[j] < caps[j],
        // then prices[i] <= prices[j].
        for i in 0..3 {
            for j in 0..3 {
                if q[i] > 0 && q[j] < caps[j] {
                    prop_assert!(prices[i] <= prices[j]);
                }
            }
        }
    }

    /// (c) Break-even volume * margin == fixed cost for any fixed in [$0, $10M] and margin in
    ///     [$0.01, $20]/st, and annual <-> monthly conversion preserves break-even exactly.
    #[test]
    fn prop_c_break_even_identity_and_period_conversion(
        fixed_cents in 0_i128..=1_000_000_000_i128,
        margin_cents in 1_i128..=2_000_i128,
    ) {
        let fixed_yr = ExactRatio::new(fixed_cents, 100).unwrap();
        let margin = UnitRate::payable_short_delivered(ExactRatio::new(margin_cents, 100).unwrap());

        let be_yr = break_even_volume(fixed_yr, PeriodBasis::Annual, &margin).unwrap();
        prop_assert_eq!(
            be_yr.break_even_volume_st.checked_mul(margin.amount_usd).unwrap(),
            fixed_yr
        );

        let (fixed_mo, be_mo_conv) = convert_period_fixed_and_volume(
            fixed_yr,
            be_yr.break_even_volume_st,
            PeriodBasis::Annual,
            PeriodBasis::Monthly,
        )
        .unwrap();
        let be_mo = break_even_volume(fixed_mo, PeriodBasis::Monthly, &margin).unwrap();
        prop_assert_eq!(be_mo.break_even_volume_st, be_mo_conv);
        prop_assert_eq!(
            be_mo.break_even_volume_st.checked_mul(margin.amount_usd).unwrap(),
            fixed_mo
        );

        let (fixed_back, be_back) = convert_period_fixed_and_volume(
            fixed_mo,
            be_mo.break_even_volume_st,
            PeriodBasis::Monthly,
            PeriodBasis::Annual,
        )
        .unwrap();
        prop_assert_eq!(fixed_back, fixed_yr);
        prop_assert_eq!(be_back, be_yr.break_even_volume_st);
    }

    /// (d) Explicit short-ton <-> metric-tonne rescaling with exact 0.90718474 leaves $/load
    ///     unchanged, round-trips exactly, and never happens implicitly (REF-102 on mismatch).
    #[test]
    fn prop_d_short_metric_rescaling_invariance_and_no_implicit_conversion(
        load_st in 1_i128..=5_000_i128,
        price_cents in 100_i128..=6_000_i128,
    ) {
        let qty_st = ExactRatio::from_int(load_st);
        let rate_st = UnitRate::payable_short_delivered(ExactRatio::new(price_cents, 100).unwrap());
        let load_cost_st = qty_st.checked_mul(rate_st.amount_usd).unwrap();

        let (qty_t, rate_t) =
            convert_rate_and_qty_short_metric(qty_st, &rate_st, TonUnit::Metric).unwrap();
        prop_assert_eq!(rate_t.ton_unit, TonUnit::Metric);
        let load_cost_t = qty_t.checked_mul(rate_t.amount_usd).unwrap();
        prop_assert_eq!(load_cost_t, load_cost_st);

        // Comparing Short and Metric directly without conversion ALWAYS refuses FQUARRY-REF-102 (exit 3).
        let err = compare_landed_rates(&rate_st, &rate_t).unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_102);
        prop_assert_eq!(err.exit_code, FQUARRY_REF_102_EXIT);

        // Round-trip back to Short recovers exact original qty and rate.
        let (qty_back, rate_back) =
            convert_rate_and_qty_short_metric(qty_t, &rate_t, TonUnit::Short).unwrap();
        prop_assert_eq!(qty_back, qty_st);
        prop_assert_eq!(rate_back, rate_st);
    }
}
