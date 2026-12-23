//! Property and metamorphic tests for `fquarry-verify::known_answers::tally`
//! (BD-021.06 / `fq-caz`, `INV-TALLY-1..5`, `INV-P9`, §40.4 V3).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_verify::known_answers::tally::{
    AttributionDisposition, BigRat, CustodyMass, FQUARRY_REF_851, FQUARRY_REF_851_EXIT,
    FQUARRY_REF_854, FQUARRY_REF_854_EXIT, METRIC_TONNES_PER_SHORT_TON_DEN,
    METRIC_TONNES_PER_SHORT_TON_NUM, MeasuredOrAbsent, MovementBookingKind,
    ReclaimableInventoryView, RehandleWitness, ReservationLedger, SegregationAssumption,
    SurveyPostingBasis, combine_independent_gaussians, evaluate_2x2_joint_chi2,
    evaluate_reclaim_schedule, evaluate_survey_posting_gate, jacobian_rank_2col_by_minors,
    solve_constrained_empty_pile_wls, solve_single_constraint_wls,
};
use proptest::prelude::*;

fn r(n: i128, d: u128) -> BigRat {
    BigRat::new(n, d).unwrap()
}

/// 1 to 16 lots (two dry components and water, in quanta) and the order in which their tickets arrive: every lot at
/// least once, up to 32 of them again.
fn shipments() -> impl Strategy<Value = (Vec<(u128, u128, u128)>, Vec<usize>)> {
    (1usize..=16).prop_flat_map(|n| {
        let lots = prop::collection::vec((0u128..=100_000, 0u128..=100_000, 0u128..=20_000), n);
        let arrivals = prop::collection::vec(0..n, 0..=32).prop_flat_map(move |again| {
            Just((0..n).chain(again).collect::<Vec<usize>>()).prop_shuffle()
        });
        (lots, arrivals)
    })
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

    /// (5) `INV-TALLY-1`, `INV-TALLY-2`: a `CustodyMass` split into <= 16 lots and shipped in random order with
    /// random replays leaves the stock once. Dry and water quanta sum exactly, a replay adds no debit, and a lot
    /// counted twice does not balance.
    #[test]
    fn prop_custody_partition_reorder_and_replay_exact((lots, arrivals) in shipments()) {
        let mass = |(a, b, water): (u128, u128, u128)| {
            CustodyMass::new("milli_st", BTreeMap::from([("c_a".to_string(), a), ("c_b".to_string(), b)]), water)
        };
        let totals = lots.iter().fold((0, 0, 0), |sum, lot| (sum.0 + lot.0, sum.1 + lot.1, sum.2 + lot.2));
        let source = [mass(totals)];
        let mut shipped: Vec<CustodyMass> = Vec::new();
        let mut keys = BTreeSet::new();
        let mut ledger = ReservationLedger::new(totals.0 + totals.1 + 7, totals.2 + 3);
        ledger.reserve("eff:p", "rev:0", totals.0 + totals.1).unwrap();
        for &lot in &arrivals {
            let (a, b, water) = lots[lot];
            let (_, was_retry) = ledger
                .fulfil(
                    "eff:p",
                    &format!("trn:{lot}"),
                    a + b,
                    water,
                    MeasuredOrAbsent::Measured(a + b + water),
                    MovementBookingKind::ExternalSale,
                )
                .unwrap();
            prop_assert_eq!(was_retry, !keys.insert(lot));
            prop_assert_eq!(ledger.stock_debit_count, keys.len() as u64);
            if !was_retry {
                shipped.push(mass(lots[lot]));
            }
        }
        prop_assert_eq!(ledger.settle("eff:p").unwrap(), totals.0 + totals.1);
        prop_assert_eq!((ledger.free_dry_quanta, ledger.free_water_quanta), (7, 3));
        prop_assert_eq!(ledger.destination_dry_quanta, totals.0 + totals.1);
        prop_assert_eq!(ledger.destination_water_quanta, totals.2);

        let moved = CustodyMass::check_conservation(&source, &shipped).unwrap();
        prop_assert_eq!(moved.canonical_components(), source[0].canonical_components());
        prop_assert_eq!(moved.water, totals.2);
        shipped.push(mass(lots[arrivals[0]]));
        prop_assert_eq!(CustodyMass::check_conservation(&source, &shipped).is_ok(), lots[arrivals[0]] == (0, 0, 0));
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

    /// (9) `INV-TALLY-3`: two biases are told apart only by two rows that are not proportional. Months that all lie on
    /// one line `(a, b)` are refused, however many there are; one check row off that line is enough.
    #[test]
    fn prop_two_biases_need_two_independent_rows(
        (a, b) in (-1_000i128..=1_000, -1_000i128..=1_000),
        months in prop::collection::vec(-12i128..=12, 1..=12),
        (along, off) in (-12i128..=12, -1i128..=1),
    ) {
        let mut rows: Vec<(i128, i128)> = months.iter().map(|m| (m * a, m * b)).collect();
        let any = rows.iter().any(|row| *row != (0, 0));
        let on_one_line = jacobian_rank_2col_by_minors(&rows);
        prop_assert_eq!(on_one_line.rank, usize::from(any));
        let refusal = on_one_line.refusal.unwrap();
        prop_assert_eq!((refusal.code.as_str(), refusal.exit_code), (FQUARRY_REF_851, FQUARRY_REF_851_EXIT));

        let (c, d) = (along * a + off, along * b);
        rows.push((c, d));
        let with_check_row = jacobian_rank_2col_by_minors(&rows);
        let independent = any && a * d != b * c;
        prop_assert_eq!(with_check_row.rank == 2, independent);
        prop_assert_eq!(with_check_row.refusal.is_none(), independent);
    }

    /// (10) `INV-TALLY-5`: buried stock is supply only after the stock above it has been moved, at the loader's rate,
    /// and never more than there is. Nothing is lost. A stale hold or another destination makes it no supply.
    #[test]
    fn prop_buried_stock_waits_for_the_stock_above_it(
        (above, buried) in (0u64..=500, 1u64..=500),
        (water_above, water_buried) in (0u64..=50, 0u64..=50),
        (rate, hours) in (1u64..=200, 0u64..=12),
    ) {
        let stock = |dry: u64, water: u64| {
            CustodyMass::single_dry("milli_st", "q", u128::from(dry) * 1_000, u128::from(water) * 1_000)
        };
        let view = ReclaimableInventoryView {
            buried_parcel_id: "pcl:buried".into(),
            buried_mass: stock(buried, water_buried),
            view_hold_epoch: 1,
            current_hold_epoch: 1,
            expected_destination: "node:pad".into(),
            rehandle: RehandleWitness {
                blocking_parcel_id: "pcl:above".into(),
                destination: Some("node:pad".into()),
                loader_rate_dry_st_per_h: rate,
                blocking_mass: stock(above, water_above),
            },
            segregation: SegregationAssumption::Segregated,
            quantum_scale_per_st: 1_000,
        };
        let plan = evaluate_reclaim_schedule(&view, hours).unwrap();
        prop_assert_eq!(plan.cleared_dry_st, (rate * hours).min(above));
        prop_assert_eq!(plan.reclaimed_buried_dry_st, (rate * hours).saturating_sub(above).min(buried));
        prop_assert_eq!(plan.total_conserved_dry_st, above + buried);
        prop_assert_eq!(plan.total_conserved_water_st, water_above + water_buried);
        if plan.reclaimed_buried_dry_st == buried {
            prop_assert_eq!(plan.reclaimed_buried_water_st, water_buried);
        }

        let mut stale = view.clone();
        stale.current_hold_epoch = 2;
        let mut elsewhere = view;
        elsewhere.rehandle.destination = Some("node:other".into());
        for no_supply in [stale, elsewhere] {
            let refusal = evaluate_reclaim_schedule(&no_supply, hours).unwrap_err();
            prop_assert_eq!((refusal.code.as_str(), refusal.exit_code), (FQUARRY_REF_854, FQUARRY_REF_854_EXIT));
        }
    }
}
