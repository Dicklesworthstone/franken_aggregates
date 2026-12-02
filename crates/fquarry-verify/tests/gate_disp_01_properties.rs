//! Property and metamorphic tests for `fquarry-verify::known_answers::disp`
//! (BD-021.10 / `fq-9sq`, §40.4 V3).

use fquarry_verify::known_answers::disp::{
    ExactRatio, HaulCashContract, METRIC_TONNES_PER_SHORT_TON_DEN, METRIC_TONNES_PER_SHORT_TON_NUM,
    PaybackDisposition, PilotCashInputs, StagingBoundary, haul_cycle_cost, pilot_cash, wait_cost,
};
use proptest::prelude::*;

fn r(n: i128, d: u128) -> ExactRatio {
    ExactRatio::new(n, d).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// (1) Haul cost is affine in `d` with exact slope `2 * rate / (speed * payload)`.
    #[test]
    fn prop_haul_cost_affine_in_distance(
        d1_num in 0i64..=400,
        d2_num in 0i64..=400,
        speed_num in 10i64..=140,
        fixed_num in 0i64..=20,
        rate_num in 20i64..=300,
        payload_num in 10i64..=30,
    ) {
        let d1 = r(i128::from(d1_num), 2); // [0, 200] mi
        let d2 = r(i128::from(d2_num), 2);
        let speed = r(i128::from(speed_num), 2); // [5, 70] mph
        let fixed = r(i128::from(fixed_num), 10);
        let rate = r(i128::from(rate_num), 1); // [$20, $300]/h
        let payload = r(i128::from(payload_num), 1); // [10, 30] st

        let c1 = haul_cycle_cost(d1, speed, fixed, rate, payload).unwrap();
        let c2 = haul_cycle_cost(d2, speed, fixed, rate, payload).unwrap();
        let expected_slope = r(2, 1)
            .checked_mul(rate)
            .unwrap()
            .checked_div(speed.checked_mul(payload).unwrap())
            .unwrap();
        prop_assert_eq!(c1.slope_per_mi, expected_slope);
        let lhs = c2.cost_per_st.amount.checked_sub(c1.cost_per_st.amount).unwrap();
        let rhs = expected_slope.checked_mul(d2.checked_sub(d1).unwrap()).unwrap();
        prop_assert_eq!(lhs, rhs);
    }

    /// (2) Haul cost scales linearly in `rate` and inversely in `payload`.
    #[test]
    fn prop_haul_cost_linear_in_rate_inverse_in_payload(
        d_num in 0i64..=200,
        speed_num in 5i64..=70,
        rate1_num in 20i64..=150,
        rate_mult in 1i64..=2,
        pay1_num in 10i64..=30,
        pay2_num in 10i64..=30,
    ) {
        let d = r(i128::from(d_num), 1);
        let speed = r(i128::from(speed_num), 1);
        let fixed = r(1, 2);
        let rate1 = r(i128::from(rate1_num), 1);
        let rate2 = r(i128::from(rate1_num * rate_mult), 1);
        let pay1 = r(i128::from(pay1_num), 1);
        let pay2 = r(i128::from(pay2_num), 1);

        let c_r1 = haul_cycle_cost(d, speed, fixed, rate1, pay1).unwrap();
        let c_r2 = haul_cycle_cost(d, speed, fixed, rate2, pay1).unwrap();
        prop_assert_eq!(
            c_r2.cost_per_st.amount,
            c_r1.cost_per_st.amount.checked_mul(r(i128::from(rate_mult), 1)).unwrap()
        );

        let c_p2 = haul_cycle_cost(d, speed, fixed, rate1, pay2).unwrap();
        prop_assert_eq!(
            c_p2.cost_per_st.amount.checked_mul(pay2).unwrap(),
            c_r1.cost_per_st.amount.checked_mul(pay1).unwrap()
        );
    }

    /// (3) Recurring net is linear in capture `c in [0, 1]` with payback finite iff `c > 5/11`
    /// at the KA-AGG-10 inputs.
    #[test]
    fn prop_pilot_recurring_net_linear_and_payback_threshold_5_over_11(
        c_num in 0i64..=1_100,
    ) {
        let c = r(i128::from(c_num), 1_100);
        let res = pilot_cash(&PilotCashInputs {
            volume_st_per_yr: r(5_000_000, 1),
            arranged_share: r(2, 5),
            payload_st: r(25, 1),
            minutes_saved_per_load: r(6, 1),
            rate_usd_per_h: r(110, 1),
            leakage_rate: r(1, 500),
            billed_revenue_usd: r(100_000_000, 1),
            opex_usd_per_yr: r(600_000, 1),
            capex_usd: r(1_200_000, 1),
            capture_fraction: c,
            staging_boundary: StagingBoundary::FromFirstRequiredStaging,
        })
        .unwrap();
        let expected_net = r(880_000, 1)
            .checked_mul(c)
            .unwrap()
            .checked_sub(r(400_000, 1))
            .unwrap();
        prop_assert_eq!(res.recurring_net_usd, expected_net);
        let above_threshold = c > r(5, 11);
        prop_assert_eq!(
            matches!(res.payback, PaybackDisposition::Finite { .. }),
            above_threshold
        );
    }

    /// (4) Fixed-rate carrier producer savings stays `$0` for every `minutes in [0, 120]`.
    #[test]
    fn prop_fixed_rate_producer_savings_always_zero(
        minutes_num in 0i64..=240,
        rate_num in 20i64..=300,
        payload_num in 10i64..=30,
    ) {
        let mins = r(i128::from(minutes_num), 2); // [0, 120] min
        let rate = r(i128::from(rate_num), 1);
        let payload = r(i128::from(payload_num), 1);
        let res = wait_cost(mins, rate, payload, &HaulCashContract::FixedRateUnchanged).unwrap();
        let cash = res.producer_cash.unwrap();
        prop_assert_eq!(cash.savings_per_load, ExactRatio::zero());
        prop_assert_eq!(cash.savings_per_st.amount, ExactRatio::zero());
        prop_assert_eq!(cash.savings_per_st_cents.0, 0);
    }

    /// (5) `st <-> t` rescaling leaves `$/load` unchanged and converts `$/st` by exact `0.90718474`.
    #[test]
    fn prop_short_ton_metric_tonne_rescaling_exact(
        d_num in 0i64..=200,
        speed_num in 5i64..=70,
        rate_num in 20i64..=300,
        payload_num in 10i64..=30,
    ) {
        let res = haul_cycle_cost(
            r(i128::from(d_num), 1),
            r(i128::from(speed_num), 1),
            r(1, 2),
            r(i128::from(rate_num), 1),
            r(i128::from(payload_num), 1),
        )
        .unwrap();
        let (per_load_mt, rate_mt) = res.to_metric_tonne_rate().unwrap();
        let factor = r(METRIC_TONNES_PER_SHORT_TON_NUM, METRIC_TONNES_PER_SHORT_TON_DEN);
        prop_assert_eq!(per_load_mt, res.cost_per_load);
        prop_assert_eq!(rate_mt.amount.checked_mul(factor).unwrap(), res.cost_per_st.amount);
        // Equivalent to computing with metric payload = payload_st * 0.90718474
        let payload_mt = r(i128::from(payload_num), 1).checked_mul(factor).unwrap();
        prop_assert_eq!(res.cost_per_load.checked_div(payload_mt).unwrap(), rate_mt.amount);
    }
}
