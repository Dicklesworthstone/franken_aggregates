//! Unit tests for `fquarry-verify::known_answers::int_num` (BD-021.15 / `fq-qe9`, `INT-NUM-001` M0).
//! `tests/e2e/bd-021.15.sh` runs the registered stage, together with the oracles.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::int_num::{
    ExactRat, FQUARRY_REF_233, FQUARRY_REF_233_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT,
    FQUARRY_REF_530, FQUARRY_REF_530_EXIT, FQUARRY_REF_531, FQUARRY_REF_531_EXIT,
    INT_NUM_001_CONTROLS, INT_NUM_001_STEP_IDS, NarrowFallbackDisposition, OracleClosureState,
    PINNED_INT_NUM_001_FIXTURES, alpha_partial_sum, alpha_partial_sum_closed_form, alpha_spend,
    binomial_cdf_exact, binomial_cutoff_exact, binomial_pmf_exact, binomial_sf_exact,
    check_oracle_closure_ready, compare_thread_digests, compare_within_tolerance,
    evaluate_fixture_str, evaluate_int_num_001_controls_from_map,
    evaluate_int_num_001_outputs_from_map, nested_joint_tail_exact, part_p_m0_serial_disposition,
    part_q_chi2_df1_bracket, part_q_chi2_df2_bracket, part_q_normal_quantile_bracket,
    part_q_two_sided_power_bracket, run_case, run_control, run_control_from_map,
    verify_roster_step_sequence, zero_failure_upper_bound_bracket,
};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/int-num-001")
}

fn r(n: i128, d: u128) -> ExactRat {
    ExactRat::new(n, d).unwrap()
}

#[test]
fn int_num_module_contains_zero_floating_point_types() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/known_answers/int_num.rs"),
    )
    .expect("read int_num.rs");
    for (idx, line) in src.lines().enumerate() {
        let code_part = line.split("//").next().unwrap_or("");
        assert!(
            !code_part.contains("f64") && !code_part.contains("f32"),
            "floating-point token found in int_num.rs line {}: `{line}`",
            idx + 1
        );
    }
}

#[test]
fn exact_binomial_alpha_and_cutoff_unit_checks() {
    // 1. Superiority alpha_i = 0.05 / [i(i+1)] and exact partial sum 5/101
    assert_eq!(alpha_spend(1).unwrap(), r(1, 40));
    assert_eq!(alpha_spend(2).unwrap(), r(1, 120));
    assert_eq!(alpha_spend(3).unwrap(), r(1, 240));
    assert_eq!(alpha_spend(4).unwrap(), r(1, 400));
    assert_eq!(alpha_spend(10).unwrap(), r(1, 2200));
    assert!(alpha_spend(0).is_err());
    let sum100 = alpha_partial_sum(100).unwrap();
    assert_eq!(sum100, r(5, 101));
    assert_eq!(sum100, alpha_partial_sum_closed_form(100));
    assert_eq!(sum100.round_half_even_decimal(6), "0.049505");

    // 2. Exact binomial PMF & CDF/SF on Part T and Part S cases
    assert_eq!(binomial_pmf_exact(3, 2, &r(1, 2)).unwrap(), r(3, 8));
    let t1 = binomial_sf_exact(30, 25, &r(9, 10)).unwrap();
    assert_eq!(t1.round_half_even_decimal(5), "0.92681");
    assert_eq!(t1.round_half_even_decimal(10), "0.9268098916");
    let t2 = binomial_sf_exact(30, 25, &r(13, 20)).unwrap();
    assert_eq!(t2.round_half_even_decimal(10), "0.0232578074");
    let t_nested = nested_joint_tail_exact(30, 24, 20, &r(3, 4), &r(1, 20), &r(1, 5)).unwrap();
    assert_eq!(t_nested.round_half_even_decimal(5), "0.60352");
    assert_eq!(t_nested.round_half_even_decimal(10), "0.6035212217");

    let s1 = binomial_cdf_exact(100, 1, &r(1, 200)).unwrap();
    assert_eq!(s1.round_half_even_decimal(3), "0.910");
    assert_eq!(s1.round_half_even_decimal(10), "0.9101776910");
    let s1_sq = s1.pow_u32(2);
    assert_eq!(s1_sq.round_half_even_decimal(3), "0.828");
    assert_eq!(s1_sq.round_half_even_decimal(10), "0.8284234292");

    // 3. Exact cutoff search returning 80/76 at p = 0.05 and 117/112 at p = 0.07
    assert_eq!(
        binomial_cutoff_exact(2000, &r(1, 20), &r(1, 40)).unwrap(),
        Some(80)
    );
    assert_eq!(
        binomial_cutoff_exact(2000, &r(1, 20), &r(1, 120)).unwrap(),
        Some(76)
    );
    assert_eq!(
        binomial_cutoff_exact(2000, &r(7, 100), &r(1, 40)).unwrap(),
        Some(117)
    );
    assert_eq!(
        binomial_cutoff_exact(2000, &r(7, 100), &r(1, 120)).unwrap(),
        Some(112)
    );

    // 4. KA-AGG-34 mixture exact probability and Bin(2000, 0.0278) <= 80
    let p_mix = r(98, 100).mul(&r(1, 100)).add(&r(2, 100).mul(&r(9, 10)));
    assert_eq!(p_mix, r(139, 5000));
    let c15 = binomial_cdf_exact(2000, 80, &p_mix).unwrap();
    assert_eq!(c15.round_half_even_decimal(10), "0.9993090263");
    assert_eq!(c15.round_half_even_decimal(12), "0.999309026298");
}

#[test]
fn certified_rational_brackets_cover_all_part_z_and_part_q_values() {
    // Part Z: all 8 zero-failure bounds certified by exact integer exponentiation
    let alpha = r(1, 20);
    for (n, dp, plan_str, d10) in [
        (3u32, 4u32, "0.6316", "0.6315968501"),
        (20, 4, "0.1391", "0.1391083407"),
        (59, 4, "0.0495", "0.0495076099"),
        (60, 4, "0.0487", "0.0487029133"),
        (72, 4, "0.0408", "0.0407536862"),
        (100, 4, "0.0295", "0.0295130496"),
        (299, 5, "0.00997", "0.0099691468"),
        (1000, 6, "0.002991", "0.0029912495"),
    ] {
        let br = zero_failure_upper_bound_bracket(n, &alpha).unwrap();
        assert_eq!(br.rounds_uniquely_to(dp).as_deref(), Some(plan_str));
        assert_eq!(br.rounds_uniquely_to(10).as_deref(), Some(d10));
        assert!(br.width() <= r(1, 10u128.pow(dp)));
    }

    // Part Q: all 9 BD-021.06 values certified by outward-rounded brackets + tally parity
    for (num, den, dp, plan) in [
        (125_000, 351_827, 6, "0.551135"),
        (4_500_000, 351_827, 6, "0.000348"),
        (400, 1_301, 4, "0.5792"),
    ] {
        let (br, fp) = part_q_chi2_df1_bracket(&r(num, den)).unwrap();
        assert_eq!(br.rounds_uniquely_to(dp).as_deref(), Some(plan));
        assert_eq!(fp.format_decimal(dp), plan);
    }
    for (num, den, dp, plan) in [
        (49, 4, 6, "0.002187"),
        (49, 12, 4, "0.1298"),
        (49, 20, 4, "0.2938"),
    ] {
        let (br, fp) = part_q_chi2_df2_bracket(&r(num, den)).unwrap();
        assert_eq!(br.rounds_uniquely_to(dp).as_deref(), Some(plan));
        assert_eq!(fp.format_decimal(dp), plan);
    }
    let (br_z995, fp_z995) = part_q_normal_quantile_bracket(&r(199, 200)).unwrap();
    assert_eq!(br_z995.rounds_uniquely_to(6).as_deref(), Some("2.575829"));
    assert_eq!(fp_z995.format_decimal(6), "2.575829");
    let (br_z80, fp_z80) = part_q_normal_quantile_bracket(&r(4, 5)).unwrap();
    assert_eq!(br_z80.rounds_uniquely_to(6).as_deref(), Some("0.841621"));
    assert_eq!(fp_z80.format_decimal(6), "0.841621");

    let (br_pwr, fp_pwr) =
        part_q_two_sided_power_bracket(&r(11_258_464, 1), &r(1, 100), &r(2_000, 1)).unwrap();
    assert_eq!(br_pwr.rounds_uniquely_to(6).as_deref(), Some("0.024622"));
    assert_eq!(fp_pwr.format_decimal(6), "0.024622");
}

#[test]
fn tolerance_triple_narrow_fallback_and_oracle_refusal_unit_checks() {
    let owned = r(551_135, 1_000_000);
    let tol = r(1, 1_000_000);

    // Strictly inside bound
    let inside = compare_within_tolerance(
        "INT-Q-01",
        "verifier-unit",
        &owned,
        &owned.add(&r(1, 10_000_000)),
        &tol,
        6,
    )
    .unwrap();
    assert!(inside.within_tolerance);
    assert!(inside.rounds_to_same_printed);

    // Exactly at registered bound (<=)
    let at_bound = compare_within_tolerance(
        "INT-Q-01",
        "verifier-unit",
        &owned,
        &owned.add(&tol),
        &tol,
        6,
    )
    .unwrap();
    assert!(at_bound.within_tolerance);

    // Strictly outside bound
    let outside = compare_within_tolerance(
        "INT-Q-01",
        "verifier-unit",
        &owned,
        &owned.add(&r(11, 10_000_000)),
        &tol,
        6,
    )
    .unwrap();
    assert!(!outside.within_tolerance);
    assert!(!outside.rounds_to_same_printed);

    // BLAKE3 triple comparison: matching vs diverging -> narrow fallback
    let d1 = blake3_wire_digest(b"triple-case-t1");
    let d16_bad = blake3_wire_digest(b"triple-case-t16-diverged");
    let ok_triple = compare_thread_digests("INT-T-01", d1.clone(), d1.clone(), d1.clone());
    assert!(ok_triple.all_match);
    assert_eq!(
        ok_triple.disposition,
        NarrowFallbackDisposition::BitwiseThreadParityConfirmed
    );
    let bad_triple = compare_thread_digests("INT-T-01", d1.clone(), d1, d16_bad);
    assert!(!bad_triple.all_match);
    assert!(matches!(
        bad_triple.disposition,
        NarrowFallbackDisposition::SerialOrFixedThread {
            failed_parity_verdict_kept: true,
            narrowed_to_threads: 1,
            claims_thread_parity: false,
            claims_parallel_admission: false,
            ..
        }
    ));

    // Part P M0 serial-reference disposition
    let part_p = part_p_m0_serial_disposition();
    assert!(part_p.serial_reference_retained);
    assert!(!part_p.proposed_at_m0);
    assert!(!part_p.claims_parallel_admission);

    // Pre-dispatch oracle closure refusals: REF-531 (exit 4) and REF-530 (exit 8)
    let ready = OracleClosureState::Ready {
        closure: "oracle".into(),
        pin_commit: "0000000000000000000000000000000000000000".into(),
        feature_union: "default".into(),
    };
    assert!(check_oracle_closure_ready(&ready).is_ok());

    let unavail = check_oracle_closure_ready(&OracleClosureState::Unavailable {
        closure: "oracle".into(),
        reason: "owner-gated closure absent".into(),
    })
    .expect_err("unavailable oracle must refuse REF-531");
    assert_eq!(unavail.code, FQUARRY_REF_531);
    assert_eq!(unavail.exit_code, FQUARRY_REF_531_EXIT);

    let pin_err = check_oracle_closure_ready(&OracleClosureState::PinOrFeatureMismatch {
        closure: "oracle".into(),
        expected_pin: "fsci-stats=0.5.1".into(),
        observed_pin: "fsci-stats=0.5.0".into(),
    })
    .expect_err("pin mismatch must refuse REF-530");
    assert_eq!(pin_err.code, FQUARRY_REF_530);
    assert_eq!(pin_err.exit_code, FQUARRY_REF_530_EXIT);

    // Roster sequence checks
    assert!(verify_roster_step_sequence(&INT_NUM_001_STEP_IDS, &INT_NUM_001_STEP_IDS).is_ok());
    let dropped_err = verify_roster_step_sequence(
        &INT_NUM_001_STEP_IDS,
        &INT_NUM_001_STEP_IDS[..INT_NUM_001_STEP_IDS.len() - 1],
    )
    .expect_err("dropped case must fail");
    assert_eq!(dropped_err.code, FQUARRY_REF_233);
    assert_eq!(dropped_err.exit_code, FQUARRY_REF_233_EXIT);
}

#[test]
fn all_53_fixtures_and_7_controls_pass_and_planted_regressions_fail_rerun() {
    let dir = fixtures_dir();
    for step_id in INT_NUM_001_STEP_IDS {
        let rep =
            run_case(&dir, step_id).unwrap_or_else(|e| panic!("fixture `{step_id}` failed: {e}"));
        assert_eq!(rep.step_id, step_id);
        assert!(rep.synthetic);
        assert_eq!(rep.exit_code, 0);
    }

    for ctrl_id in INT_NUM_001_CONTROLS {
        let rep = run_control(&dir, ctrl_id)
            .unwrap_or_else(|e| panic!("control `{ctrl_id}` failed: {e}"));
        assert!(
            rep.passed_as_expected,
            "control `{ctrl_id}` did not pass as expected: {rep:?}"
        );
    }

    let base_map: BTreeMap<&str, &str> = PINNED_INT_NUM_001_FIXTURES.iter().copied().collect();
    let answers = evaluate_int_num_001_outputs_from_map(&base_map).expect("all answers");
    assert_eq!(
        answers.len(),
        INT_NUM_001_STEP_IDS.len() + 1 + INT_NUM_001_CONTROLS.len()
    );

    // Tampered expected rational in int-t-01 must fail evaluate_fixture_str (no echo)
    let tampered_t1 = base_map["int-t-01"].replace(
        "exact_num = \"185361978320024030273067062049\"",
        "exact_num = \"185361978320024030273067062048\"",
    );
    assert_ne!(tampered_t1, base_map["int-t-01"]);
    let err = evaluate_fixture_str(&tampered_t1).expect_err("tampered exact rational must fail");
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);

    // Planted control regression 1: mutate int-t-01 expected exact rational to equal p = 89/100 tail
    // -> mut-tail-p-089 stops refusing and evaluate_int_num_001_controls_from_map MUST FAIL!
    let p089_tail = binomial_sf_exact(30, 25, &r(89, 100)).unwrap();
    let p089_s = p089_tail.to_canonical_string();
    let (p089_n, p089_d) = p089_s.split_once('/').unwrap();
    let mut_t1 = base_map["int-t-01"]
        .replace(
            "exact_num = \"185361978320024030273067062049\"",
            &format!("exact_num = \"{p089_n}\""),
        )
        .replace(
            "exact_den = \"200000000000000000000000000000\"",
            &format!("exact_den = \"{p089_d}\""),
        );
    let mut map_t1 = base_map.clone();
    map_t1.insert("int-t-01", mut_t1.as_str());
    let rep_t1 = run_control_from_map(&map_t1, "mut-tail-p-089")
        .expect("regressed control returns structured report");
    assert!(!rep_t1.passed_as_expected);
    assert!(rep_t1.observed_refusal_code.is_none());
    let ctrl_err_t1 = evaluate_int_num_001_controls_from_map(&map_t1)
        .expect_err("control loop must fail when mut-tail-p-089 stops refusing");
    assert_eq!(ctrl_err_t1.exit_code, 8);
    assert!(ctrl_err_t1.detail.contains("mut-tail-p-089"));

    // Planted control regression 2: loosen int-q-01 tolerance from 1/1000000 -> 1/100000
    // -> mut-tolerance-exceeded stops refusing and control loop MUST FAIL!
    let mut_q1 =
        base_map["int-q-01"].replace("tolerance = \"1/1000000\"", "tolerance = \"1/100000\"");
    assert_ne!(mut_q1, base_map["int-q-01"]);
    let mut map_q1 = base_map.clone();
    map_q1.insert("int-q-01", mut_q1.as_str());
    let rep_q1 = run_control_from_map(&map_q1, "mut-tolerance-exceeded")
        .expect("loosened tolerance returns structured report");
    assert!(!rep_q1.passed_as_expected);
    let ctrl_err_q1 = evaluate_int_num_001_controls_from_map(&map_q1)
        .expect_err("control loop must fail when mut-tolerance-exceeded stops refusing");
    assert_eq!(ctrl_err_q1.exit_code, 8);
    assert!(ctrl_err_q1.detail.contains("mut-tolerance-exceeded"));

    // Planted regression 3: drop one case from the fixture map -> evaluator fails with REF-233 exit 8
    let mut map_drop = base_map;
    map_drop.remove("int-z-08");
    let drop_err = evaluate_int_num_001_outputs_from_map(&map_drop)
        .expect_err("dropped fixture must fail evaluator");
    assert_eq!(drop_err.code, FQUARRY_REF_233);
    assert_eq!(drop_err.exit_code, FQUARRY_REF_233_EXIT);
}
