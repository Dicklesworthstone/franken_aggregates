//! Property and metamorphic tests for `fquarry-verify::known_answers::tally`
//! (BD-021.06 / `fq-caz`, `INV-TALLY-1..5`, `INV-P9`, §40.4 V3).

use std::collections::BTreeMap;

use fquarry_verify::known_answers::tally::{
    AttributionDisposition, BigRat, CustodyMass, METRIC_TONNES_PER_SHORT_TON_DEN,
    METRIC_TONNES_PER_SHORT_TON_NUM, MeasuredOrAbsent, MovementBookingKind, ReservationLedger,
    SurveyPostingBasis, combine_independent_gaussians, evaluate_2x2_joint_chi2,
    evaluate_survey_posting_gate, solve_constrained_empty_pile_wls, solve_single_constraint_wls,
};
use proptest::prelude::*;

fn r(n: i128, d: u128) -> BigRat {
    BigRat::new(n, d).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// (1) WLS fits satisfy the constraint exactly and `chi^2 >= 0` for observations
    /// in `[0, 10^7]` dry st and variances in `[1, 10^10]`.
    #[test]
    fn prop_wls_exact_closure_and_nonnegative_chi2(
        p in 0i64..=10_000_000,
        s in 0i64..=10_000_000,
        di in 0i64..=10_000_000,
        vp in 1i64..=10_000_000_000,
        vs in 1i64..=10_000_000_000,
        vdi in 1i64..=10_000_000_000,
    ) {
        let obs = [BigRat::from_i128(i128::from(p)), BigRat::from_i128(i128::from(s)), BigRat::from_i128(i128::from(di))];
        let vars = [BigRat::from_i128(i128::from(vp)), BigRat::from_i128(i128::from(vs)), BigRat::from_i128(i128::from(vdi))];
        let signs = [BigRat::from_i128(1), BigRat::from_i128(-1), BigRat::from_i128(-1)];
        let res = solve_single_constraint_wls(&obs, &vars, &signs, &BigRat::zero(), &r(1, 100)).unwrap();
        prop_assert_eq!(res.fitted_closure, BigRat::zero());
        prop_assert!(!res.chi2.is_negative());
    }

    /// (2) Fits scale linearly by `k` and `chi^2` is strictly invariant under unit rescaling
    /// (`k` any power of 10 from 1/1000 to 1000, plus exact short-ton <-> metric-tonne `0.90718474`)
    /// and row reordering.
    #[test]
    fn prop_wls_unit_rescaling_and_row_reordering_invariance(
        p in 0i64..=5_000_000,
        s in 0i64..=5_000_000,
        di in 0i64..=5_000_000,
        vp in 1i64..=1_000_000_000,
        vs in 1i64..=1_000_000_000,
        vdi in 1i64..=1_000_000_000,
        scale_idx in 0usize..8,
        perm_idx in 0usize..6,
    ) {
        let scales = [
            r(1, 1_000),
            r(1, 100),
            r(1, 10),
            r(1, 1),
            r(10, 1),
            r(100, 1),
            r(1_000, 1),
            r(METRIC_TONNES_PER_SHORT_TON_NUM, METRIC_TONNES_PER_SHORT_TON_DEN),
        ];
        let k = &scales[scale_idx];
        let k2 = k.square();
        let obs = [BigRat::from_i128(i128::from(p)), BigRat::from_i128(i128::from(s)), BigRat::from_i128(i128::from(di))];
        let vars = [BigRat::from_i128(i128::from(vp)), BigRat::from_i128(i128::from(vs)), BigRat::from_i128(i128::from(vdi))];
        let signs = [BigRat::from_i128(1), BigRat::from_i128(-1), BigRat::from_i128(-1)];
        let base = solve_single_constraint_wls(&obs, &vars, &signs, &BigRat::zero(), &r(1, 100)).unwrap();

        let scaled_obs: Vec<BigRat> = obs.iter().map(|x| x.mul(k)).collect();
        let scaled_vars: Vec<BigRat> = vars.iter().map(|v| v.mul(&k2)).collect();
        let scaled = solve_single_constraint_wls(&scaled_obs, &scaled_vars, &signs, &BigRat::zero(), &r(1, 100)).unwrap();
        prop_assert_eq!(scaled.chi2, base.chi2.clone());
        for i in 0..3 {
            prop_assert_eq!(scaled.fitted[i].clone(), base.fitted[i].mul(k));
        }

        let perms = [[0,1,2], [0,2,1], [1,0,2], [1,2,0], [2,0,1], [2,1,0]];
        let perm = perms[perm_idx];
        let p_obs: Vec<BigRat> = perm.iter().map(|&i| obs[i].clone()).collect();
        let p_vars: Vec<BigRat> = perm.iter().map(|&i| vars[i].clone()).collect();
        let p_signs: Vec<BigRat> = perm.iter().map(|&i| signs[i].clone()).collect();
        let reord = solve_single_constraint_wls(&p_obs, &p_vars, &p_signs, &BigRat::zero(), &r(1, 100)).unwrap();
        prop_assert_eq!(reord.chi2, base.chi2);
        for (pos, &orig_idx) in perm.iter().enumerate() {
            prop_assert_eq!(reord.fitted[pos].clone(), base.fitted[orig_idx].clone());
        }
    }

    /// (3) The constrained solver never returns `I_1 < 0`, always closes the latent balance exactly,
    /// and equals the unconstrained fit whenever that fit is nonnegative.
    #[test]
    fn prop_constrained_empty_pile_nonnegative_and_unconstrained_coincidence(
        i0 in 0i64..=100_000,
        p in 0i64..=200_000,
        s in 0i64..=200_000,
        i1 in 0i64..=100_000,
        vp in 1i64..=10_000_000,
        vs in 1i64..=10_000_000,
        vi1 in 1i64..=10_000_000,
    ) {
        let i0_r = BigRat::from_i128(i128::from(i0));
        let p_r = BigRat::from_i128(i128::from(p));
        let s_r = BigRat::from_i128(i128::from(s));
        let i1_r = BigRat::from_i128(i128::from(i1));
        let vp_r = BigRat::from_i128(i128::from(vp));
        let vs_r = BigRat::from_i128(i128::from(vs));
        let vi1_r = BigRat::from_i128(i128::from(vi1));
        let alpha = r(1, 100);

        let unc = solve_single_constraint_wls(
            &[p_r.clone(), s_r.clone(), i1_r.clone()],
            &[vp_r.clone(), vs_r.clone(), vi1_r.clone()],
            &[BigRat::from_i128(1), BigRat::from_i128(-1), BigRat::from_i128(-1)],
            &i0_r.neg(),
            &alpha,
        ).unwrap();
        let con = solve_constrained_empty_pile_wls(
            &i0_r, &p_r, &vp_r, &s_r, &vs_r, &i1_r, &vi1_r, &alpha
        ).unwrap();

        prop_assert!(!con.i1_hat.is_negative());
        prop_assert_eq!(con.latent_balance, BigRat::zero());
        if !unc.fitted[2].is_negative() {
            prop_assert!(!con.bound_active);
            prop_assert_eq!(&con.p_hat, &unc.fitted[0]);
            prop_assert_eq!(&con.s_hat, &unc.fitted[1]);
            prop_assert_eq!(&con.i1_hat, &unc.fitted[2]);
            prop_assert_eq!(&con.objective, &unc.chi2);
        } else {
            prop_assert!(con.bound_active);
            prop_assert_eq!(con.i1_hat, BigRat::zero());
            prop_assert!(con.objective >= unc.chi2);
        }
    }

    /// (4) Joint 2x2 `chi^2` with zero off-diagonal equals the exact block-diagonal sum `r0^2/s00 + r1^2/s11`.
    #[test]
    fn prop_joint_2x2_zero_offdiag_equals_block_diagonal_sum(
        s00 in 1i64..=100_000_000,
        s11 in 1i64..=100_000_000,
        r0 in -50_000i64..=50_000,
        r1 in -50_000i64..=50_000,
    ) {
        let s00_r = BigRat::from_i128(i128::from(s00));
        let s11_r = BigRat::from_i128(i128::from(s11));
        let r0_r = BigRat::from_i128(i128::from(r0));
        let r1_r = BigRat::from_i128(i128::from(r1));
        let joint = evaluate_2x2_joint_chi2(&s00_r, &BigRat::zero(), &s11_r, &r0_r, &r1_r, &r(1, 100)).unwrap();
        let block = r0_r.square().div(&s00_r).unwrap().add(&r1_r.square().div(&s11_r).unwrap());
        prop_assert_eq!(joint.chi2, block);
    }

    /// (5) Random partitions of a `CustodyMass` into <= 16 lots in random order with random replays:
    /// dry and water quanta sum exactly and replays add zero debits.
    #[test]
    fn prop_custody_partition_reorder_and_replay_exact(
        lot_dry_a in prop::collection::vec(0u64..=100_000, 1..=16),
        lot_dry_b in prop::collection::vec(0u64..=100_000, 1..=16),
        lot_water in prop::collection::vec(0u64..=20_000, 1..=16),
        replay_indices in prop::collection::vec(0usize..16, 0..=8),
    ) {
        let n = lot_dry_a.len().min(lot_dry_b.len()).min(lot_water.len());
        let mut lots = Vec::with_capacity(n);
        let mut tot_a = 0u128;
        let mut tot_b = 0u128;
        let mut tot_w = 0u128;
        for i in 0..n {
            let da = u128::from(lot_dry_a[i]);
            let db = u128::from(lot_dry_b[i]);
            let dw = u128::from(lot_water[i]);
            tot_a += da;
            tot_b += db;
            tot_w += dw;
            lots.push(CustodyMass::new(
                "milli_st",
                BTreeMap::from([("c_a".to_string(), da), ("c_b".to_string(), db)]),
                dw,
            ));
        }
        let source = CustodyMass::new(
            "milli_st",
            BTreeMap::from([("c_a".to_string(), tot_a), ("c_b".to_string(), tot_b)]),
            tot_w,
        );

        let fwd = CustodyMass::check_conservation(std::slice::from_ref(&source), &lots).unwrap();
        prop_assert_eq!(fwd.total_dry().unwrap(), tot_a + tot_b);
        prop_assert_eq!(fwd.water, tot_w);

        let mut rev = lots.clone();
        rev.reverse();
        let rev_sum = CustodyMass::check_conservation(std::slice::from_ref(&source), &rev).unwrap();
        prop_assert_eq!(&rev_sum, &fwd);

        // Idempotent replay stream keyed by lot index
        let mut committed: BTreeMap<usize, CustodyMass> = BTreeMap::new();
        for (idx, lot) in lots.iter().enumerate() {
            committed.entry(idx).or_insert_with(|| lot.clone());
        }
        for &ri in &replay_indices {
            let idx = ri % n;
            committed.entry(idx).or_insert_with(|| lots[idx].clone());
        }
        let distinct: Vec<CustodyMass> = committed.into_values().collect();
        let rep_sum = CustodyMass::check_conservation(std::slice::from_ref(&source), &distinct).unwrap();
        prop_assert_eq!(&rep_sum, &fwd);
    }

    /// (6) Random partial sequences summing to <= the reservation satisfy
    /// `outstanding = reserved - sum(distinct partials)` and replays add zero debits.
    #[test]
    fn prop_partial_fulfilment_outstanding_and_replay_invariance(
        partials in prop::collection::vec(1u64..=10_000, 1..=8),
        extra_reserve in 0u64..=20_000,
        extra_free in 0u64..=50_000,
        replay_pos in 0usize..8,
    ) {
        let sum_partials: u128 = partials.iter().map(|&x| u128::from(x)).sum();
        let reserved = sum_partials + u128::from(extra_reserve);
        let init_free = reserved + u128::from(extra_free);
        let mut ledger = ReservationLedger::new(init_free, 0);
        ledger.reserve("eff:p", "rev:0", reserved).unwrap();

        let mut consumed = 0u128;
        for (i, &qty) in partials.iter().enumerate() {
            let q = u128::from(qty);
            let tkey = format!("trn:{i}");
            let (_, was_retry) = ledger
                .fulfil(
                    "eff:p",
                    &tkey,
                    q,
                    0,
                    MeasuredOrAbsent::Measured(q),
                    MovementBookingKind::ExternalSale,
                )
                .unwrap();
            prop_assert!(!was_retry);
            consumed += q;
            prop_assert_eq!(ledger.outstanding_for("eff:p"), reserved - consumed);
        }

        // Replay one committed partial: zero extra debits, unchanged outstanding
        let ridx = replay_pos % partials.len();
        let rq = u128::from(partials[ridx]);
        let debits_before = ledger.stock_debit_count;
        let (_, was_retry) = ledger
            .fulfil(
                "eff:p",
                &format!("trn:{ridx}"),
                rq,
                0,
                MeasuredOrAbsent::Measured(rq),
                MovementBookingKind::ExternalSale,
            )
            .unwrap();
        prop_assert!(was_retry);
        prop_assert_eq!(ledger.stock_debit_count, debits_before);
        prop_assert_eq!(ledger.durable_events.len(), partials.len());
        prop_assert_eq!(ledger.outstanding_for("eff:p"), reserved - consumed);

        // Settle releases any unfulfilled reservation back to free with zero extra stock debits
        let settled = ledger.settle("eff:p").unwrap();
        prop_assert_eq!(settled, consumed);
        prop_assert_eq!(ledger.stock_debit_count, debits_before);
        prop_assert_eq!(ledger.free_dry_quanta, init_free - consumed);
    }

    /// (7) Wet <-> dry round trips on integer custody quanta are exact.
    #[test]
    fn prop_wet_dry_integer_quanta_round_trip(
        dry in 0u64..=10_000_000_000,
        water in 0u64..=2_000_000_000,
    ) {
        let m = CustodyMass::single_dry("milli_st", "agg", u128::from(dry), u128::from(water));
        let wet = m.total_wet().unwrap();
        let dry_back = CustodyMass::dry_from_wet_and_water(wet, m.water).unwrap();
        prop_assert_eq!(dry_back, u128::from(dry));
        prop_assert_eq!(wet - dry_back, u128::from(water));
    }

    /// (8) Book intent is identical across `alpha in {0.001, 0.01, 0.05, 0.10}` when evidence and policy are fixed,
    /// while the label of the residual follows alpha. With 500 st on each side the critical values 3.2905, 2.5758,
    /// 1.9600 and 1.6449 of the normal law lie at 2,326.8, 1,821.4, 1,385.9 and 1,163.1 st.
    #[test]
    fn prop_book_intent_alpha_invariance(
        prior in 10_000i128..=1_000_000,
        residual in -3_000i128..=3_000,
    ) {
        let (prior_r, sd) = (r(prior, 1), r(500, 1));
        let survey_r = r(prior + residual, 1);
        let fit = combine_independent_gaussians(&prior_r, &sd, &survey_r, &sd).unwrap();
        prop_assert_eq!(&fit.combined_mean, &r(2 * prior + residual, 2));
        let basis = SurveyPostingBasis::ControllerApprovedEstimateRevision("ctrl:pol-v1".into());
        let mut intents = Vec::new();
        for (alpha, first_anomaly) in [(1_000, 2_327), (100, 1_822), (20, 1_386), (10, 1_164)] {
            let (intent, label) = evaluate_survey_posting_gate(
                "NAVD88",
                "NAVD88",
                Some(&basis),
                &prior_r,
                &survey_r,
                &fit.combined_mean,
                None,
                Some((&fit.difference_z, &r(1, alpha))),
            )
            .unwrap();
            let expected = if residual.abs() >= first_anomaly {
                AttributionDisposition::AnomalyUnattributed
            } else {
                AttributionDisposition::Unresolved
            };
            prop_assert_eq!(label, expected);
            intents.push(intent);
        }
        for w in intents.windows(2) {
            prop_assert_eq!(&w[0], &w[1]);
        }
    }
}
