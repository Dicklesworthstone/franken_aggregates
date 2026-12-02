#![forbid(unsafe_code)]
//! Property-based tests for `fquarry-verify::known_answers::mkt` (BD-021.11 / `fq-93y` AC).
//!
//! Generator ranges per AC:
//! - gate prices in `[$5, $40]/st`
//! - cycles in `[0.25, 6]` h
//! - truck rate in `[$40, $250]/h`
//! - payload in `[10, 30]` st
//! - volume in `[0.1, 5]` Mst (`100_000..=5_000_000` st)
//! - price change in `[-20%, +20%]`
//! - volume loss in `[0%, 50%]`
//!
//! Invariants verified:
//! 1. Race ranking is invariant under adding a common constant to both gates.
//! 2. Race ranking is invariant under exact `st <-> t` rescaling.
//! 3. Delivered cost is affine in cycle time.
//! 4. Repriced EBITDA (no step) exceeds base iff `new_vol * (new_price - vc) > base_vol * (base_price - vc)`.
//! 5. A fixed-cost step subtracts from EBITDA exactly once (§40.4 V3).

use fquarry_verify::known_answers::mkt::{
    MassUnitBasis, MktRatio, PriceBasisKind, Quantity, UnitRate, delivered, ebitda,
};
use proptest::prelude::*;

fn usd_cents(cents: i128) -> MktRatio {
    MktRatio::new(cents, 100).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn prop_race_ranking_invariant_under_common_gate_shift_and_unit_rescaling(
        gate_a_cents in 500i128..=4_000,
        gate_b_cents in 500i128..=4_000,
        shift_cents in -400i128..=5_000,
        cycle_a_hundredths in 25i128..=600,
        cycle_b_hundredths in 25i128..=600,
        truck_rate_usd in 40i128..=250,
        payload_st in 10i128..=30,
    ) {
        let st = MassUnitBasis::PayableShortTon;
        let payload = Quantity::new(MktRatio::from_int(payload_st), st);
        let truck = MktRatio::from_int(truck_rate_usd);
        let ca = MktRatio::new(cycle_a_hundredths, 100).unwrap();
        let cb = MktRatio::new(cycle_b_hundredths, 100).unwrap();

        let ga = UnitRate::new(usd_cents(gate_a_cents), PriceBasisKind::FobGate, st, "USD").unwrap();
        let gb = UnitRate::new(usd_cents(gate_b_cents), PriceBasisKind::FobGate, st, "USD").unwrap();

        let da = delivered(&ga, truck, ca, &payload).unwrap();
        let db = delivered(&gb, truck, cb, &payload).unwrap();
        let base_ord = da.delivered_rate.amount.cmp(&db.delivered_rate.amount);

        // 1. Common constant shift on both gates preserves ranking and spread identically.
        let shift = usd_cents(shift_cents);
        let ga_s = UnitRate::new(ga.amount.checked_add(shift).unwrap(), PriceBasisKind::FobGate, st, "USD").unwrap();
        let gb_s = UnitRate::new(gb.amount.checked_add(shift).unwrap(), PriceBasisKind::FobGate, st, "USD").unwrap();
        let da_s = delivered(&ga_s, truck, ca, &payload).unwrap();
        let db_s = delivered(&gb_s, truck, cb, &payload).unwrap();
        prop_assert_eq!(da_s.delivered_rate.amount.cmp(&db_s.delivered_rate.amount), base_ord);
        prop_assert_eq!(
            da_s.delivered_rate.amount.checked_sub(db_s.delivered_rate.amount).unwrap(),
            da.delivered_rate.amount.checked_sub(db.delivered_rate.amount).unwrap()
        );

        // 2. Exact st <-> t rescaling preserves ranking identically.
        let ga_mt = ga.convert_to_metric_tonne_rate().unwrap();
        let gb_mt = gb.convert_to_metric_tonne_rate().unwrap();
        let payload_mt = payload.convert_to_metric_tonnes().unwrap();
        let da_mt = delivered(&ga_mt, truck, ca, &payload_mt).unwrap();
        let db_mt = delivered(&gb_mt, truck, cb, &payload_mt).unwrap();
        prop_assert_eq!(da_mt.delivered_rate.amount.cmp(&db_mt.delivered_rate.amount), base_ord);
    }

    #[test]
    fn prop_delivered_cost_is_exact_affine_function_of_cycle(
        gate_cents in 500i128..=4_000,
        c1_h in 25i128..=300,
        c2_h in 25i128..=300,
        truck_rate_usd in 40i128..=250,
        payload_st in 10i128..=30,
    ) {
        let st = MassUnitBasis::PayableShortTon;
        let payload = Quantity::new(MktRatio::from_int(payload_st), st);
        let truck = MktRatio::from_int(truck_rate_usd);
        let gate = UnitRate::new(usd_cents(gate_cents), PriceBasisKind::FobGate, st, "USD").unwrap();

        let c1 = MktRatio::new(c1_h, 100).unwrap();
        let c2 = MktRatio::new(c2_h, 100).unwrap();
        let c_sum = c1.checked_add(c2).unwrap();

        let d1 = delivered(&gate, truck, c1, &payload).unwrap();
        let d2 = delivered(&gate, truck, c2, &payload).unwrap();
        let d_sum = delivered(&gate, truck, c_sum, &payload).unwrap();

        // delivered(c1 + c2) - gate == (delivered(c1) - gate) + (delivered(c2) - gate)
        let lhs = d_sum.delivered_rate.amount.checked_sub(gate.amount).unwrap();
        let rhs = d1.freight_per_unit.checked_add(d2.freight_per_unit).unwrap();
        prop_assert_eq!(lhs, rhs);
        prop_assert!(d_sum.delivered_rate.amount > d1.delivered_rate.amount);
    }

    #[test]
    fn prop_ebitda_reprice_condition_and_fixed_step_subtracts_once(
        base_vol_k in 100i128..=5_000, // 0.1 Mst .. 5.0 Mst
        base_price_cents in 500i128..=4_000,
        var_cost_cents in 200i128..=2_000,
        price_change_pct in -20i128..=20,
        vol_loss_pct in 0i128..=50,
        fixed_k in 100i128..=20_000,
        step_k in 0i128..=5_000,
    ) {
        let st = MassUnitBasis::PayableShortTon;
        let base_vol = Quantity::new(MktRatio::from_int(base_vol_k * 1_000), st);
        let retain_factor = MktRatio::new(100 - vol_loss_pct, 100).unwrap();
        let new_vol = Quantity::new(base_vol.amount.checked_mul(retain_factor).unwrap(), st);

        let base_p_rat = usd_cents(base_price_cents);
        let price_factor = MktRatio::new(100 + price_change_pct, 100).unwrap();
        let new_p_rat = base_p_rat.checked_mul(price_factor).unwrap();
        let vc_rat = usd_cents(var_cost_cents);

        let base_price = UnitRate::new(base_p_rat, PriceBasisKind::RealizedPrice, st, "USD").unwrap();
        let new_price = UnitRate::new(new_p_rat, PriceBasisKind::RealizedPrice, st, "USD").unwrap();
        let var_cost = UnitRate::new(vc_rat, PriceBasisKind::VariableCost, st, "USD").unwrap();

        let fixed = MktRatio::from_int(fixed_k * 1_000);
        let step = MktRatio::from_int(step_k * 1_000);

        let e_base = ebitda(&base_vol, &base_price, &var_cost, fixed, MktRatio::zero()).unwrap();
        let e_new_no_step = ebitda(&new_vol, &new_price, &var_cost, fixed, MktRatio::zero()).unwrap();
        let e_new_with_step = ebitda(&new_vol, &new_price, &var_cost, fixed, step).unwrap();

        // Invariant 4: repriced EBITDA (no step) > base iff new_vol*(new_p - vc) > base_vol*(base_p - vc).
        let base_contrib = base_vol
            .amount
            .checked_mul(base_p_rat.checked_sub(vc_rat).unwrap())
            .unwrap();
        let new_contrib = new_vol
            .amount
            .checked_mul(new_p_rat.checked_sub(vc_rat).unwrap())
            .unwrap();
        prop_assert_eq!(
            e_new_no_step.exact_usd > e_base.exact_usd,
            new_contrib > base_contrib
        );

        // Invariant 5 (§40.4 V3): fixed-cost step subtracts from EBITDA exactly once.
        prop_assert_eq!(
            e_new_no_step.exact_usd.checked_sub(e_new_with_step.exact_usd).unwrap(),
            step
        );
    }
}
