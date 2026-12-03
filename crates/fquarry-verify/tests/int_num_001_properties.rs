//! Property tests for `fquarry-verify::known_answers::int_num` (BD-021.15 / `fq-qe9`).
//!
//! Covers all invariants in the bead acceptance criteria without floating-point arithmetic:
//! (a) exact binomial CDF is monotone in `c`, non-increasing in `p`, and `CDF(c) + SF(c + 1) = 1`
//!     exactly for `n in 1..=2,000`, `p = k/1,000`, `c in 0..=n`;
//! (b) `sum_{i<=K} alpha_i = 5K / (100 * (K + 1))` exactly for `K in 1..=10,000`;
//! (c) canonical JCS output digest is invariant under re-serialization of the same value and
//!     changes under any 1-unit perturbation at the printed decimal place;
//! (d) exact cutoff search satisfies `CDF(a) <= alpha < CDF(a + 1)` over exact rationals.

use std::collections::BTreeMap;

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::int_num::{
    ExactRat, INT_NUM_001_GATE_ID, IntNumCaseReport, alpha_partial_sum,
    alpha_partial_sum_closed_form, binomial_cdf_exact, binomial_cutoff_exact, binomial_sf_exact,
};
use fquarry_wire::canonical::to_jcs_bytes;
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// (a) Exact binomial CDF monotonicity in c, non-increasing in p, and CDF(c) + SF(c + 1) == 1
    /// across the full bead range `n in 1..=2,000`, `p = k/1,000`, `c in 0..=n`.
    #[test]
    fn prop_binomial_cdf_monotone_nonincreasing_and_complement_exact(
        n in 1u32..=2000u32,
        k1 in 1u32..=998u32,
        dk in 1u32..=999u32,
        c_frac in 0u32..=1000u32,
    ) {
        let k2 = (k1 + dk).min(999);
        let c = ((u64::from(c_frac) * u64::from(n)) / 1000) as u32;
        let p1 = ExactRat::new(i128::from(k1), 1000).unwrap();
        let p2 = ExactRat::new(i128::from(k2), 1000).unwrap();

        let cdf_c = binomial_cdf_exact(n, c, &p1).unwrap();
        let sf_next = binomial_sf_exact(n, c + 1, &p1).unwrap();
        // Exact complementarity: CDF(c) + SF(c + 1) == 1 (independent lower/upper summations)
        prop_assert!(
            cdf_c.add(&sf_next).eq_exact(&ExactRat::one()),
            "CDF({c}) + SF({}) != 1 for n={n}, p={p1}",
            c + 1
        );

        // Monotone non-decreasing in c
        if c < n {
            let cdf_next = binomial_cdf_exact(n, c + 1, &p1).unwrap();
            prop_assert!(cdf_c <= cdf_next);
        }

        // Non-increasing in p (p2 >= p1 => CDF(c; p2) <= CDF(c; p1))
        let cdf_p2 = binomial_cdf_exact(n, c, &p2).unwrap();
        prop_assert!(cdf_p2 <= cdf_c);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// (b) Superiority alpha partial sum telescopes exactly to `5K / (100 * (K + 1))`
    /// across `K in 1..=10,000`.
    #[test]
    fn prop_alpha_partial_sum_equals_telescoping_closed_form(k in 1u32..=10_000u32) {
        let summed = alpha_partial_sum(k).unwrap();
        let closed = alpha_partial_sum_closed_form(k);
        prop_assert!(
            summed.eq_exact(&closed),
            "alpha_partial_sum({k}) = {summed} != closed {closed}"
        );
    }

    /// (c) Canonical JCS output digest is invariant under re-serialization of the same value
    /// and strictly changes under any 1-unit perturbation at the printed decimal place (`10^-dp`).
    #[test]
    fn prop_canonical_output_digest_reserialization_and_one_unit_sensitivity(
        num in 1i64..=999_999i64,
        dp in 3u32..=8u32,
    ) {
        let scale = 10u128.pow(dp);
        let v = ExactRat::new(i128::from(num), scale).unwrap();
        let v_plus_1ulp = ExactRat::new(i128::from(num) + 1, scale).unwrap();

        let make_report = |val: &ExactRat| {
            let mut cv = BTreeMap::new();
            cv.insert("printed".into(), val.round_half_even_decimal(dp));
            cv.insert("exact".into(), val.to_canonical_string());
            IntNumCaseReport {
                gate_id: INT_NUM_001_GATE_ID.into(),
                part: "T".into(),
                case_id: "INT-PROP-CANON".into(),
                step_id: "int-prop-canon".into(),
                synthetic: true,
                comparison_class: "exact_rational".into(),
                fixture_digest: blake3_wire_digest(b"int-prop-canon"),
                exit_code: 0,
                refusal_code: None,
                computed_values: cv,
            }
        };

        let rep1 = make_report(&v);
        let jcs1 = to_jcs_bytes(&rep1, VERIFY_BUDGET).unwrap();
        let roundtrip: IntNumCaseReport = serde_json::from_slice(&jcs1).unwrap();
        let jcs2 = to_jcs_bytes(&roundtrip, VERIFY_BUDGET).unwrap();
        prop_assert_eq!(blake3_wire_digest(&jcs1), blake3_wire_digest(&jcs2));

        let rep_pert = make_report(&v_plus_1ulp);
        let jcs_pert = to_jcs_bytes(&rep_pert, VERIFY_BUDGET).unwrap();
        prop_assert_ne!(blake3_wire_digest(&jcs1), blake3_wire_digest(&jcs_pert));
    }

    /// (d) Exact binomial cutoff search satisfies `CDF(a) <= alpha` and `CDF(a + 1) > alpha`.
    #[test]
    fn prop_cutoff_search_satisfies_exact_optimality_inequalities(
        n in 5u32..=120u32,
        p_pct in 5u32..=50u32,
        alpha_milli in 1u32..=250u32,
    ) {
        let p = ExactRat::new(i128::from(p_pct), 100).unwrap();
        let alpha = ExactRat::new(i128::from(alpha_milli), 1000).unwrap();
        match binomial_cutoff_exact(n, &p, &alpha).unwrap() {
            Some(a) => {
                let cdf_a = binomial_cdf_exact(n, a, &p).unwrap();
                prop_assert!(cdf_a <= alpha);
                if a < n {
                    let cdf_next = binomial_cdf_exact(n, a + 1, &p).unwrap();
                    prop_assert!(cdf_next > alpha);
                }
            }
            None => {
                let cdf_0 = binomial_cdf_exact(n, 0, &p).unwrap();
                prop_assert!(cdf_0 > alpha);
            }
        }
    }
}
