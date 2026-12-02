//! Property tests (§40.4 V3) for `GATE-CAP-01` (BD-021.02 / `fq-7el`).
//!
//! Covers all four required algebraic invariants with zero floating-point arithmetic via `BigRat`:
//! 1. PV is linear in the cash vector for any integer cash vector of length 1..=30 in [-10^6, 10^6] $M.
//! 2. Moving any single nonzero flow one year later at a positive rate strictly reduces the magnitude
//!    of its PV contribution.
//! 3. Scaling every flow by k scales the NPV by k exactly.
//! 4. For any two cash vectors of equal life, the equivalent-annual-amount ranking and raw-NPV
//!    ranking agree.

use fquarry_verify::known_answers::cap::{
    BigRat, DiscountConvention, compute_dated_pv_big, compute_eaa_big,
};
use proptest::prelude::*;

fn to_big_vec(xs: &[i64]) -> Vec<BigRat> {
    xs.iter()
        .map(|&x| BigRat::from_int(i128::from(x)))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// 1. Linearity: PV(alpha * a + beta * b, r) == alpha * PV(a, r) + beta * PV(b, r)
    ///    for integer cash vectors of length 1..=30 in [-10^6, 10^6] $M.
    #[test]
    fn prop_pv_is_linear_in_cash_vector_length_1_to_30(
        (a, b) in (1usize..=30usize).prop_flat_map(|len| {
            (
                prop::collection::vec(-1_000_000_i64..=1_000_000_i64, len),
                prop::collection::vec(-1_000_000_i64..=1_000_000_i64, len),
            )
        }),
        alpha in -100_i64..=100_i64,
        beta in -100_i64..=100_i64,
        rate_bps in 1_i128..=5_000_i128,
    ) {
        let rate = BigRat::from_ratio(rate_bps, 10_000).unwrap();
        let a_big = to_big_vec(&a);
        let b_big = to_big_vec(&b);
        let alpha_big = BigRat::from_int(i128::from(alpha));
        let beta_big = BigRat::from_int(i128::from(beta));

        let combined: Vec<BigRat> = a_big
            .iter()
            .zip(b_big.iter())
            .map(|(x, y)| alpha_big.mul(x).add(&beta_big.mul(y)))
            .collect();

        let lhs = compute_dated_pv_big(&combined, &rate, DiscountConvention::EndYear).unwrap();
        let pv_a = compute_dated_pv_big(&a_big, &rate, DiscountConvention::EndYear).unwrap();
        let pv_b = compute_dated_pv_big(&b_big, &rate, DiscountConvention::EndYear).unwrap();
        let rhs = alpha_big.mul(&pv_a).add(&beta_big.mul(&pv_b));
        prop_assert_eq!(lhs, rhs);
    }

    /// 2. Time value: moving any single nonzero flow one year later at a positive rate strictly
    ///    reduces the magnitude of its PV contribution (and equals |PV_orig| / (1 + r)).
    #[test]
    fn prop_delaying_nonzero_flow_by_one_year_strictly_reduces_pv_magnitude(
        year in 0usize..30usize,
        flow_mag in 1_i64..=1_000_000_i64,
        negative in any::<bool>(),
        rate_bps in 1_i128..=5_000_i128,
    ) {
        let flow = if negative { -flow_mag } else { flow_mag };
        let rate = BigRat::from_ratio(rate_bps, 10_000).unwrap();
        let one_plus_r = BigRat::one().add(&rate);

        let mut v_orig = vec![BigRat::zero(); year + 2];
        let mut v_late = vec![BigRat::zero(); year + 2];
        v_orig[year] = BigRat::from_int(i128::from(flow));
        v_late[year + 1] = BigRat::from_int(i128::from(flow));

        let pv_orig = compute_dated_pv_big(&v_orig, &rate, DiscountConvention::EndYear).unwrap();
        let pv_late = compute_dated_pv_big(&v_late, &rate, DiscountConvention::EndYear).unwrap();
        prop_assert!(pv_late.abs() < pv_orig.abs());
        prop_assert_eq!(pv_late.mul(&one_plus_r), pv_orig);
    }

    /// 3. Exact homogeneity: scaling every flow by k scales the NPV by k exactly.
    #[test]
    fn prop_scaling_every_flow_by_k_scales_npv_by_k_exactly(
        flows in prop::collection::vec(-1_000_000_i64..=1_000_000_i64, 1..=30),
        k in -10_000_i64..=10_000_i64,
        rate_bps in 1_i128..=5_000_i128,
    ) {
        let rate = BigRat::from_ratio(rate_bps, 10_000).unwrap();
        let k_big = BigRat::from_int(i128::from(k));
        let base = to_big_vec(&flows);
        let scaled: Vec<BigRat> = base.iter().map(|c| c.mul(&k_big)).collect();

        let pv_base = compute_dated_pv_big(&base, &rate, DiscountConvention::EndYear).unwrap();
        let pv_scaled = compute_dated_pv_big(&scaled, &rate, DiscountConvention::EndYear).unwrap();
        prop_assert_eq!(pv_scaled, pv_base.mul(&k_big));
    }

    /// 4. Equal-life ranking invariance: for any two cash vectors of equal life N in 1..=30,
    ///    the equivalent-annual-amount ranking and raw-NPV ranking agree identically.
    #[test]
    fn prop_equal_life_eaa_ranking_agrees_with_raw_npv_ranking(
        (life, a, b) in (1u32..=30u32).prop_flat_map(|n| {
            let len = (n as usize) + 1;
            (
                Just(n),
                prop::collection::vec(-1_000_000_i64..=1_000_000_i64, len),
                prop::collection::vec(-1_000_000_i64..=1_000_000_i64, len),
            )
        }),
        rate_bps in 1_i128..=5_000_i128,
    ) {
        let rate = BigRat::from_ratio(rate_bps, 10_000).unwrap();
        let pv_a = compute_dated_pv_big(&to_big_vec(&a), &rate, DiscountConvention::EndYear).unwrap();
        let pv_b = compute_dated_pv_big(&to_big_vec(&b), &rate, DiscountConvention::EndYear).unwrap();
        let eaa_a = compute_eaa_big(&pv_a, &rate, life).unwrap();
        let eaa_b = compute_eaa_big(&pv_b, &rate, life).unwrap();
        prop_assert_eq!(eaa_a.cmp(&eaa_b), pv_a.cmp(&pv_b));
    }
}
