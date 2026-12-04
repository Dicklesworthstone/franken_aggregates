#![forbid(unsafe_code)]
//! Property tests for all 5 `GATE-PLANT-01` M0 invariants (`BD-021.05` / `fq-hbb`):
//!   (a) Strong duality: for random caps K (each 0..=10^6 dry st, exact) and H (0..=10^4 h),
//!       exact primal objective == dual objective and every mu_j in [-d_j, c_j].
//!   (b) Concavity & monotonicity: V is concave in every RHS (pi+ <= pi- at every b) and
//!       nondecreasing in H and each cap K_j (while balance dual mu_j may be negative on overflow).
//!   (c) Whiten conservation & permutation invariance: sum(p) == sum(f) for random conservative
//!       lower/upper-triangular B (2..=8 classes, rational entries) and C in [0, 1), matching
//!       independent dense oracle and invariant under class-ID permutation after canonical mapping.
//!   (d) INV-PLANT-1: random subdivisions, merges, zero-net cycles, retries, and residuals
//!       (0..=10^5 steps, quanta 0..=10^9) preserve exact dry & water totals and monotonic abs sum.
//!   (e) Exact unit rescaling (`st <-> kst`, `h <-> min`) scales objectives and duals identically.

use std::collections::BTreeSet;

use fquarry_verify::known_answers::plant::{
    BigRat, CampaignLpProblem, CustodyMass, MassComponentId, NumericalConservationAccount,
    PlantMassScale, PlantRatio, PlantTimeScale, SensitivityObjectiveSource, WhitenSolveOrder,
    certify_campaign_lp_sensitivities, compute_permutation_digest, solve_campaign_lp,
    solve_whiten_dense, solve_whiten_triangular,
};
use proptest::prelude::*;

fn r2_problem(hours: i128, caps: [i128; 4]) -> CampaignLpProblem {
    CampaignLpProblem {
        hours_limit: BigRat::from_int(hours),
        feed_cost_usd_per_st: BigRat::from_int(3),
        s1_feed_tph: BigRat::from_int(500),
        s2_feed_tph: BigRat::from_int(420),
        s1_product_tph: [
            BigRat::from_int(200),
            BigRat::from_int(100),
            BigRat::from_int(75),
            BigRat::from_int(100),
        ],
        s2_product_tph: [
            BigRat::from_frac(588, 5).unwrap(),
            BigRat::from_frac(462, 5).unwrap(),
            BigRat::from_int(126),
            BigRat::from_int(63),
        ],
        contributions_usd_per_st: [
            BigRat::from_int(12),
            BigRat::from_int(8),
            BigRat::from_int(10),
            BigRat::from_int(4),
        ],
        overflow_costs_usd_per_st: [
            BigRat::from_frac(1, 2).unwrap(),
            BigRat::from_frac(1, 2).unwrap(),
            BigRat::from_int(2),
            BigRat::from_int(1),
        ],
        caps_dry_st: [
            BigRat::from_int(caps[0]),
            BigRat::from_int(caps[1]),
            BigRat::from_int(caps[2]),
            BigRat::from_int(caps[3]),
        ],
        balance_injections_dry_st: [
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
            BigRat::zero(),
        ],
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// (a) Strong duality across random caps K in [0, 10^6] and H in [0, 10^4]:
    /// exact primal_obj == dual_obj, zero residuals/gap, and every mu_j in [-d_j, c_j].
    #[test]
    fn prop_strong_duality_and_mu_bounds(
        h in 0i128..=10_000i128,
        k0 in 0i128..=1_000_000i128,
        k1 in 0i128..=1_000_000i128,
        k2 in 0i128..=1_000_000i128,
        k3 in 0i128..=1_000_000i128,
    ) {
        let prob = r2_problem(h, [k0, k1, k2, k3]);
        let sol = solve_campaign_lp(&prob).unwrap();
        prop_assert_eq!(&sol.witness.objective_usd, &sol.dual_objective_usd);
        prop_assert!(sol.primal_residual.is_zero());
        prop_assert!(sol.dual_residual.is_zero());
        prop_assert!(sol.complementarity_gap.is_zero());
        prop_assert!(!sol.simplex_pi_h.is_negative());
        for j in 0..4 {
            prop_assert!(!sol.simplex_kappa[j].is_negative());
            prop_assert!(sol.simplex_mu[j] >= prob.overflow_costs_usd_per_st[j].neg());
            prop_assert!(sol.simplex_mu[j] <= prob.contributions_usd_per_st[j]);
        }
    }

    /// (b) Concavity (plus <= minus at every RHS) and monotonicity (nondecreasing in H and each K_j).
    #[test]
    fn prop_value_concave_and_monotone_in_h_and_caps(
        h in 1i128..=10_000i128,
        k0 in 1i128..=1_000_000i128,
        k1 in 1i128..=1_000_000i128,
        k2 in 1i128..=1_000_000i128,
        k3 in 1i128..=1_000_000i128,
    ) {
        let prob = r2_problem(h, [k0, k1, k2, k3]);
        let cert = certify_campaign_lp_sensitivities(
            &prob,
            &BigRat::one(),
            SensitivityObjectiveSource::UnroundedExactWitness,
        )
        .unwrap();

        prop_assert!(cert.pi_h.plus_usd_per_unit <= cert.pi_h.minus_usd_per_unit);
        prop_assert!(!cert.pi_h.plus_usd_per_unit.is_negative());
        for j in 0..4 {
            prop_assert!(cert.kappas[j].plus_usd_per_unit <= cert.kappas[j].minus_usd_per_unit);
            prop_assert!(!cert.kappas[j].plus_usd_per_unit.is_negative());
            prop_assert!(cert.mus[j].plus_usd_per_unit <= cert.mus[j].minus_usd_per_unit);
            prop_assert!(cert.mus[j].plus_usd_per_unit >= prob.overflow_costs_usd_per_st[j].neg());
            prop_assert!(cert.mus[j].minus_usd_per_unit <= prob.contributions_usd_per_st[j]);
        }
    }

    /// (c) Whiten output conserves exact mass (sum(p) == sum(f)) for random conservative triangular B
    /// (2..=8 classes) and C in [0, 1), agrees with dense oracle, and is invariant under class-ID permutation.
    #[test]
    fn prop_whiten_conserves_mass_and_permutation_invariant(
        n in 2usize..=8usize,
        seed in any::<u64>(),
    ) {
        let mut s = seed.wrapping_add(0xD1B5_4A32_D192_ED03);
        let mut next_u64 = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            s
        };

        // Build random conservative lower-triangular B (decreasing-diameter order) with rational entries.
        let mut b_dec = vec![vec![BigRat::zero(); n]; n];
        for j in 0..n {
            if j == n - 1 {
                b_dec[n - 1][n - 1] = BigRat::one();
            } else {
                let mut weights = Vec::with_capacity(n - j);
                let mut w_sum = 0u128;
                for _ in j..n {
                    let w = u128::from((next_u64() % 20) + 1);
                    weights.push(w);
                    w_sum += w;
                }
                for (offset, w) in weights.into_iter().enumerate() {
                    b_dec[j + offset][j] = BigRat::from_frac(w as i128, w_sum).unwrap();
                }
            }
        }
        let mut c_dec = Vec::with_capacity(n);
        let mut f_dec = Vec::with_capacity(n);
        for _ in 0..n {
            let num = (next_u64() % 95) as i128; // [0, 95/100) strictly < 1
            c_dec.push(BigRat::from_frac(num, 100).unwrap());
            f_dec.push(BigRat::from_int((next_u64() % 500) as i128));
        }

        // Solve in decreasing-diameter order AND dense oracle.
        let id_perm: Vec<usize> = (0..n).collect();
        let dec_sol = solve_whiten_triangular(
            &b_dec,
            &c_dec,
            &f_dec,
            WhitenSolveOrder::DecreasingDiameter {
                permutation_digest: compute_permutation_digest(&id_perm).unwrap(),
                external_to_solver: id_perm,
            },
        )
        .unwrap();
        let dense_p = solve_whiten_dense(&b_dec, &c_dec, &f_dec).unwrap();
        prop_assert_eq!(&dec_sol.product, &dense_p);

        let mut feed_sum = BigRat::zero();
        for f in &f_dec {
            feed_sum = feed_sum.add(f).unwrap();
        }
        prop_assert_eq!(&dec_sol.total_product, &feed_sum);

        // Reverse into ascending upper-triangular order and verify AscendingBackSubstitution matches.
        let mut b_asc = vec![vec![BigRat::zero(); n]; n];
        let mut c_asc = vec![BigRat::zero(); n];
        let mut f_asc = vec![BigRat::zero(); n];
        for i in 0..n {
            c_asc[i] = c_dec[n - 1 - i].clone();
            f_asc[i] = f_dec[n - 1 - i].clone();
            for j in 0..n {
                b_asc[i][j] = b_dec[n - 1 - i][n - 1 - j].clone();
            }
        }
        let asc_sol = solve_whiten_triangular(
            &b_asc,
            &c_asc,
            &f_asc,
            WhitenSolveOrder::AscendingBackSubstitution,
        )
        .unwrap();
        for i in 0..n {
            prop_assert_eq!(&asc_sol.product[i], &dec_sol.product[n - 1 - i]);
        }

        // Random permutation of external class IDs with recorded permutation matches identically.
        let mut perm: Vec<usize> = (0..n).collect(); // ext_i -> solver_idx
        for i in (1..n).rev() {
            let j = (next_u64() as usize) % (i + 1);
            perm.swap(i, j);
        }
        let mut b_perm = vec![vec![BigRat::zero(); n]; n];
        let mut c_perm = vec![BigRat::zero(); n];
        let mut f_perm = vec![BigRat::zero(); n];
        for ei in 0..n {
            c_perm[ei] = c_dec[perm[ei]].clone();
            f_perm[ei] = f_dec[perm[ei]].clone();
            for ej in 0..n {
                b_perm[ei][ej] = b_dec[perm[ei]][perm[ej]].clone();
            }
        }
        let perm_sol = solve_whiten_triangular(
            &b_perm,
            &c_perm,
            &f_perm,
            WhitenSolveOrder::DecreasingDiameter {
                permutation_digest: compute_permutation_digest(&perm).unwrap(),
                external_to_solver: perm.clone(),
            },
        )
        .unwrap();
        for (ei, &solver_idx) in perm.iter().enumerate().take(n) {
            prop_assert_eq!(&perm_sol.product[ei], &dec_sol.product[solver_idx]);
        }
    }

    /// (d) INV-PLANT-1: random subdivisions, merges, zero-net cycles, retries, and residuals
    /// (steps up to 10^5, quanta 0..=10^9) preserve exact dry/water totals and monotonic abs residual sum.
    #[test]
    fn prop_inv_plant_1_custody_and_monotonic_abs_residual(
        q_a in 0u128..=1_000_000_000u128,
        q_b in 0u128..=1_000_000_000u128,
        water in 0u128..=1_000_000_000u128,
        split_frac in 0u128..=100u128,
        cycle_frac in 0u128..=100u128,
        bulk_steps in 0u64..=100_000u64,
        step_residuals in prop::collection::vec(-1000i128..=1000i128, 1..=16),
    ) {
        let c_a = MassComponentId("comp_a".to_string());
        let c_b = MassComponentId("comp_b".to_string());
        let c_a1 = MassComponentId("comp_a1".to_string());
        let c_a2 = MassComponentId("comp_a2".to_string());

        let mut custody = CustodyMass {
            quantum_kg: PlantRatio::from_int(1),
            dry_by_component: vec![(c_a.clone(), q_a), (c_b.clone(), q_b)],
            water,
        };
        let initial_dry = custody.total_dry_quanta().unwrap();
        let part1 = (q_a * split_frac) / 100;
        let part2 = q_a - part1;
        custody.subdivide_component(&c_a, c_a1.clone(), part1, c_a2.clone(), part2).unwrap();
        prop_assert_eq!(custody.total_dry_quanta().unwrap(), initial_dry);

        let cyc = (part1 * cycle_frac) / 100;
        let mut seen = BTreeSet::new();
        custody.transfer_idempotent("tx-fwd", &mut seen, &c_a1, c_b.clone(), cyc).unwrap();
        // Idempotent retry must not double-transfer.
        custody.transfer_idempotent("tx-fwd", &mut seen, &c_a1, c_b.clone(), cyc).unwrap();
        custody.transfer_idempotent("tx-back", &mut seen, &c_b, c_a1.clone(), cyc).unwrap();
        prop_assert_eq!(custody.total_dry_quanta().unwrap(), initial_dry);

        custody.merge_components(&c_a1, &c_a2, c_a).unwrap();
        prop_assert_eq!(custody.total_dry_quanta().unwrap(), initial_dry);
        prop_assert_eq!(custody.water, water);

        // Numerical conservation account: absolute_residual_sum_kg is strictly non-decreasing.
        let mut acc = NumericalConservationAccount::new(
            MassComponentId("dry".to_string()),
            "plant/prop",
            "prop-ep",
            BigRat::from_int(10),
        )
        .unwrap();
        let mut prev_abs = acc.absolute_residual_sum_kg.clone();
        if bulk_steps > 0 {
            acc.record_repeated_residual(&BigRat::from_frac(1, 1000).unwrap(), bulk_steps)
                .unwrap();
            prop_assert!(acc.absolute_residual_sum_kg >= prev_abs);
            prev_abs = acc.absolute_residual_sum_kg.clone();
        }
        for r_milli in step_residuals {
            acc.record_residual(&BigRat::from_frac(r_milli, 1000).unwrap())
                .unwrap();
            prop_assert!(acc.absolute_residual_sum_kg >= prev_abs);
            prev_abs = acc.absolute_residual_sum_kg.clone();
        }
    }

    /// (e) Exact unit rescaling (`st <-> kst`, `h <-> min`) scales objective and duals identically.
    #[test]
    fn prop_unit_rescaling_st_kst_and_h_min_exact(
        h in 10i128..=5_000i128,
        k0 in 10_000i128..=600_000i128,
        k1 in 10_000i128..=600_000i128,
        k2 in 10_000i128..=600_000i128,
        k3 in 10_000i128..=600_000i128,
    ) {
        let base_prob = r2_problem(h, [k0, k1, k2, k3]);
        let base_sol = solve_campaign_lp(&base_prob).unwrap();

        let scaled_prob = base_prob
            .rescaled(PlantMassScale::KiloShortTon, PlantTimeScale::Minute)
            .unwrap();
        let scaled_sol = solve_campaign_lp(&scaled_prob).unwrap();

        // Objective USD is invariant under st <-> kst and h <-> min rescaling.
        prop_assert_eq!(&base_sol.witness.objective_usd, &scaled_sol.witness.objective_usd);
        // Hours t scale by 60 (1 h = 60 min); produced/sold/overflow scale by 1/1000 (1 kst = 1000 st).
        let sixty = BigRat::from_int(60);
        let thousand = BigRat::from_int(1_000);
        prop_assert_eq!(base_sol.t1.mul(&sixty).unwrap(), scaled_sol.t1);
        prop_assert_eq!(base_sol.t2.mul(&sixty).unwrap(), scaled_sol.t2);

        // Directional duals scale by exact unit factors: pi_H_min = pi_H_h / 60, kappa_kst = kappa_st * 1000.
        let base_cert = certify_campaign_lp_sensitivities(
            &base_prob,
            &BigRat::one(),
            SensitivityObjectiveSource::UnroundedExactWitness,
        )
        .unwrap();
        let scaled_cert = certify_campaign_lp_sensitivities(
            &scaled_prob,
            &BigRat::from_frac(1, 1000).unwrap(), // small enough in both min and kst
            SensitivityObjectiveSource::UnroundedExactWitness,
        )
        .unwrap();

        // Check pi_H in USD/min against exact pi_H in USD/h / 60 using matching delta = 1 h = 60 min:
        let scaled_h_cert = certify_campaign_lp_sensitivities(
            &scaled_prob,
            &BigRat::from_int(60),
            SensitivityObjectiveSource::UnroundedExactWitness,
        )
        .unwrap();
        prop_assert_eq!(
            base_cert.pi_h.plus_usd_per_unit.div(&sixty).unwrap(),
            scaled_h_cert.pi_h.plus_usd_per_unit
        );
        prop_assert_eq!(
            base_cert.pi_h.minus_usd_per_unit.div(&sixty).unwrap(),
            scaled_h_cert.pi_h.minus_usd_per_unit
        );
        // Check kappa_j in USD/kst against exact kappa_j in USD/st * 1000 using matching delta = 1 st = 1/1000 kst:
        for (base_k, scaled_k) in base_cert.kappas.iter().zip(scaled_cert.kappas.iter()) {
            prop_assert_eq!(
                &base_k.plus_usd_per_unit.mul(&thousand).unwrap(),
                &scaled_k.plus_usd_per_unit
            );
            prop_assert_eq!(
                &base_k.minus_usd_per_unit.mul(&thousand).unwrap(),
                &scaled_k.minus_usd_per_unit
            );
        }
    }
}
