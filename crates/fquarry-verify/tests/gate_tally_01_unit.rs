//! Unit and BD-013 bundle-verification tests for `fquarry-verify::known_answers::tally`
//! (BD-021.06 / `fq-caz`, `GATE-TALLY-01` M0).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BundleSignature, CleanBuildManifest, GateId, IndependenceClaim, OracleRef, OutputDigest,
    PinSet, PinnedComponent, PrincipalId, RunnerKind, RunnerReceipt, StorageRef, ToolchainDigest,
    VERIFY_BUDGET, VerifyBundle,
};
use fquarry_verify::gates::steplog_verify::{
    ExpectedStep, VerifierDeclaredStep, VerifierStepRecord, VerifierStepRoster,
    compute_genesis_prev, compute_roster_digest, compute_step_log_head,
};
use fquarry_verify::gates::trust_root::{
    RegisteredEntryPoint, StageRegistration, TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey,
    TypedArgRule,
};
use fquarry_verify::gates::verdict::{
    EvidenceSupportLevel, GateVerdict, OperatingCharacteristic, VerifyFailure,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::tally::{
    AbsenceClass, AttributionDisposition, BigRat, CategoricalAuditDefect, CustodyMass,
    FQUARRY_REF_117, FQUARRY_REF_117_EXIT, FQUARRY_REF_201, FQUARRY_REF_201_EXIT, FQUARRY_REF_302,
    FQUARRY_REF_302_EXIT, FQUARRY_REF_306, FQUARRY_REF_306_EXIT, FQUARRY_REF_850,
    FQUARRY_REF_850_EXIT, FQUARRY_REF_851, FQUARRY_REF_851_EXIT, FQUARRY_REF_852,
    FQUARRY_REF_852_EXIT, FQUARRY_REF_853, FQUARRY_REF_853_EXIT, FQUARRY_REF_854,
    FQUARRY_REF_854_EXIT, Fp, GATE_TALLY_01_CASE_IDS, GATE_TALLY_01_CONTROLS, GATE_TALLY_01_CUT,
    GATE_TALLY_01_ID, GATE_TALLY_01_ROSTER_ID, GATE_TALLY_01_STEP_IDS, MeasuredOrAbsent,
    MovementBookingKind, NumericalConservationAccount, PINNED_GATE_TALLY_01_FIXTURES,
    ReclaimableInventoryView, ReconStatus, RehandleWitness, ReservationLedger,
    SegregationAssumption, SignedCustodyMass, SignedResidualMonitor, SurveyPostingBasis,
    chi_bar_sq_50_50_sf, chi2_df1_sf, chi2_df2_sf, combine_independent_gaussians,
    evaluate_2x2_joint_chi2, evaluate_fixture_str, evaluate_gate_tally_01_controls_from_map,
    evaluate_gate_tally_01_outputs_from_map, evaluate_normal_power, evaluate_reclaim_schedule,
    evaluate_residual_attribution_only, evaluate_survey_posting_gate, fp_erfc, fp_exp_neg,
    fp_inv_normal, fp_normal_cdf, fp_pi, gate_tally_01_expected_outputs,
    gate_tally_01_mutated_controls_digest, gate_tally_01_pinned_inputs,
    jacobian_rank_2col_by_minors, mc_boundary_null_replication, propagate_wet_to_dry_variance,
    rerun_gate_tally_01_v1, run_case, run_categorical_preaudit, run_control, run_control_from_map,
    solve_constrained_empty_pile_wls, solve_single_constraint_wls,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-tally-01")
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn r(n: i128, d: u128) -> BigRat {
    BigRat::new(n, d).unwrap()
}

#[test]
fn tally_module_contains_zero_floating_point_types() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/known_answers/tally.rs"),
    )
    .expect("read tally.rs");
    for (idx, line) in src.lines().enumerate() {
        let code_part = line.split("//").next().unwrap_or("");
        assert!(
            !code_part.contains("f64") && !code_part.contains("f32"),
            "floating-point token found in tally.rs line {}: `{line}`",
            idx + 1
        );
    }
}

#[test]
fn special_functions_match_independent_reference_vectors() {
    // Machin pi to 18 decimals
    assert_eq!(fp_pi().format_decimal(18), "3.141592653589793238");

    // Independent erfc(x) test vectors (NIST DLMF / Abrams & Stegun / Python math.erfc)
    let erfc_vectors = [
        ("0", "1.000000000000"),
        ("0.5", "0.479500122187"),
        ("1", "0.157299207050"),
        ("1.5", "0.033894853525"),
        ("2", "0.004677734981"),
        ("3", "0.000022090497"),
        ("4", "0.000000015417"),
        ("5", "0.000000000002"),
    ];
    for (x_s, expected_12dp) in erfc_vectors {
        let x = Fp::parse_decimal(x_s).unwrap();
        let got = fp_erfc(&x).unwrap();
        assert_eq!(
            got.format_decimal(12),
            expected_12dp,
            "erfc({x_s}) mismatch"
        );
    }
    // High-precision tail check for erfc(4) and erfc(5)
    assert_eq!(
        fp_erfc(&Fp::parse_decimal("4").unwrap())
            .unwrap()
            .format_decimal(15),
        "0.000000015417258"
    );
    assert_eq!(
        fp_erfc(&Fp::parse_decimal("5").unwrap())
            .unwrap()
            .format_decimal(18),
        "0.000000000001537460"
    );

    // Negative argument symmetry: erfc(-1) = 2 - erfc(1)
    assert_eq!(
        fp_erfc(&Fp::from_i128(-1)).unwrap().format_decimal(12),
        "1.842700792950"
    );

    // exp(-y) reference vectors
    assert_eq!(
        fp_exp_neg(&Fp::zero()).unwrap().format_decimal(12),
        "1.000000000000"
    );
    assert_eq!(
        fp_exp_neg(&Fp::from_bigrat(&r(59_204, 180_450)))
            .unwrap()
            .format_decimal(12),
        "0.720297553279"
    );
    assert_eq!(
        fp_exp_neg(&Fp::from_bigrat(&r(49, 8)))
            .unwrap()
            .format_decimal(12),
        "0.002187491118"
    );

    // Inverse normal Phi^-1(p) independent test vectors (12 decimal places)
    let inv_norm_vectors = [
        ("0.005", "-2.575829303549"),
        ("0.025", "-1.959963984540"),
        ("0.05", "-1.644853626951"),
        ("0.20", "-0.841621233573"),
        ("0.50", "0.000000000000"),
        ("0.80", "0.841621233573"),
        ("0.95", "1.644853626951"),
        ("0.975", "1.959963984540"),
        ("0.995", "2.575829303549"),
        ("0.9995", "3.290526731492"),
    ];
    for (p_s, expected_12dp) in inv_norm_vectors {
        let p = Fp::parse_decimal(p_s).unwrap();
        let z = fp_inv_normal(&p).unwrap();
        assert_eq!(
            z.format_decimal(12),
            expected_12dp,
            "inv_normal({p_s}) mismatch"
        );
        // Round-trip Phi(Phi^-1(p)) == p to 15 decimals
        let rt = fp_normal_cdf(&z).unwrap();
        assert_eq!(rt.format_decimal(12), p.format_decimal(12));
    }

    // Invalid probability boundaries refuse
    assert!(fp_inv_normal(&Fp::zero()).is_err());
    assert!(fp_inv_normal(&Fp::one()).is_err());
}

#[test]
fn wls_power_rank_moisture_constrained_and_shared_bias_unit_checks() {
    // 1. TALLY-01 linear WLS + closure
    let wls = solve_single_constraint_wls(
        &[r(100_000, 1), r(92_000, 1), r(6_000, 1)],
        &[r(1_500 * 1_500, 1), r(92 * 92, 1), r(3_000 * 3_000, 1)],
        &[r(1, 1), r(-1, 1), r(-1, 1)],
        &BigRat::zero(),
        &r(1, 100),
    )
    .unwrap();
    assert_eq!(wls.fitted[0], r(35_042_075_000, 351_827));
    assert_eq!(wls.fitted[1], r(32_368_613_000, 351_827));
    assert_eq!(wls.fitted[2], r(2_673_462_000, 351_827));
    assert_eq!(wls.fitted_closure, BigRat::zero());
    assert_eq!(wls.chi2, r(125_000, 351_827));
    assert_eq!(wls.p_value.format_decimal(6), "0.551135");
    assert_eq!(wls.status, ReconStatus::Reconciled);

    // 2. TALLY-02 MDB and two-sided power
    let pwr = evaluate_normal_power(&r(11_258_464, 1), &r(1, 100), &r(4, 5), &r(2_000, 1)).unwrap();
    assert_eq!(pwr.closure_sd.format_decimal(4), "3355.3635");
    assert_eq!(pwr.mdb.format_decimal(0), "11467");
    assert_eq!(pwr.power_at_probe.mul_u32(100).format_decimal(2), "2.46");
    assert_eq!(
        chi2_df1_sf(&r(4_500_000, 351_827))
            .unwrap()
            .format_decimal(6),
        "0.000348"
    );

    // 3. TALLY-03 Jacobian rank by minors (0, 1, 2)
    assert_eq!(jacobian_rank_2col_by_minors(&[(0, 0)]).rank, 0);
    let mut rows: Vec<(i128, i128)> = (1..=12).map(|m| (1_000 * m, -1_000 * m)).collect();
    let r1 = jacobian_rank_2col_by_minors(&rows);
    assert_eq!(r1.rank, 1);
    assert_eq!(r1.refusal.as_ref().unwrap().code, FQUARRY_REF_851);
    assert_eq!(r1.refusal.as_ref().unwrap().exit_code, FQUARRY_REF_851_EXIT);
    rows.push((1, 0));
    let r2 = jacobian_rank_2col_by_minors(&rows);
    assert_eq!(r2.rank, 2);
    assert_eq!(r2.nonzero_2x2_minors, 12);
    assert!(r2.refusal.is_none());

    // 4. TALLY-04 wet-to-dry moisture variance propagation
    let m = propagate_wet_to_dry_variance(&r(96_000, 1), &r(92_000, 1), &r(1, 1_000), &r(8, 1_000))
        .unwrap();
    assert_eq!(m.moisture_mean, r(1, 24));
    assert_eq!(m.total_var_s_dry, r(598_288, 1));
    assert_eq!(m.sd_s_dry.format_decimal(1), "773.5");

    // 5. TALLY-05 constrained WLS: active bound (empty pile) AND inactive bound (well-stocked pile)
    let con_active = solve_constrained_empty_pile_wls(
        &r(1_000, 1),
        &r(49_000, 1),
        &r(1_000 * 1_000, 1),
        &r(50_800, 1),
        &r(50 * 50, 1),
        &r(200, 1),
        &r(1_500 * 1_500, 1),
        &r(1, 100),
    )
    .unwrap();
    assert!(con_active.bound_active);
    assert_eq!(con_active.p_hat, r(19_969_000, 401));
    assert_eq!(con_active.s_hat, r(20_370_000, 401));
    assert_eq!(con_active.i1_hat, BigRat::zero());
    assert_eq!(con_active.latent_balance, BigRat::zero());
    assert_eq!(con_active.objective, r(59_204, 90_225));
    assert_eq!(
        con_active.objective.round_half_even_decimal(8),
        "0.65618177"
    );
    let (p1, p2, pmix) = chi_bar_sq_50_50_sf(&con_active.objective).unwrap();
    assert_eq!(p1.format_decimal(6), "0.417911");
    assert_eq!(p2.format_decimal(6), "0.720298");
    assert_eq!(pmix.format_decimal(6), "0.569104");

    // Inactive bound: I0 = 10,000, P = 50,000, S = 50,800, survey I1 = 9,000 -> I1_hat > 0
    let con_inactive = solve_constrained_empty_pile_wls(
        &r(10_000, 1),
        &r(50_000, 1),
        &r(1_000 * 1_000, 1),
        &r(50_800, 1),
        &r(50 * 50, 1),
        &r(9_000, 1),
        &r(1_500 * 1_500, 1),
        &r(1, 100),
    )
    .unwrap();
    assert!(!con_inactive.bound_active);
    assert!(con_inactive.i1_hat.is_positive());
    assert_eq!(con_inactive.latent_balance, BigRat::zero());

    // Seeded Monte-Carlo boundary replication agrees with 0.569104 within binomial error
    let mc = mc_boundary_null_replication(
        "gate-tally-01-boundary-null-philox4x32-v1",
        1_179_735_105,
        1_280_071_984,
        20_000,
        1_000,
        50,
        1_500,
        &con_active.objective,
        4,
    )
    .unwrap();
    assert!(
        mc.within_binomial_band,
        "MC empirical {} vs analytic {} exceeded max {}",
        mc.empirical_p_6dp, mc.analytic_p_6dp, mc.max_abs_error_6dp
    );
    assert!(
        mc.active_within_binomial_band,
        "MC active fraction {} out of binomial band around 0.5",
        mc.active_fraction_6dp
    );

    // 6. TALLY-06 2x2 joint chi2 & df=2 survival
    let j = evaluate_2x2_joint_chi2(
        &r(6_000_000, 1),
        &r(4_000_000, 1),
        &r(6_000_000, 1),
        &r(3_500, 1),
        &r(-3_500, 1),
        &r(1, 100),
    )
    .unwrap();
    assert_eq!(j.chi2, r(49, 4));
    assert_eq!(chi2_df2_sf(&j.chi2).unwrap().format_decimal(4), "0.0022");
    assert!(j.rejects_at_alpha);
    assert_eq!(j.refusal.as_ref().unwrap().code, FQUARRY_REF_852);
    assert_eq!(j.refusal.as_ref().unwrap().exit_code, FQUARRY_REF_852_EXIT);
}

#[test]
fn reservation_reclaim_gaussian_monitor_and_custody_overflow_unit_checks() {
    // 1. Reservation / partials / retry / settle / conflicts / absence / preaudit
    let mut ledger = ReservationLedger::new(100_000, 4_000);
    ledger.reserve("eff:1", "rev:0", 60_000).unwrap();
    let stale = ledger.reserve("eff:2", "rev:0", 10_000).unwrap_err();
    assert_eq!(stale.code, FQUARRY_REF_302);
    assert_eq!(stale.exit_code, FQUARRY_REF_302_EXIT);

    ledger
        .fulfil(
            "eff:1",
            "trn:1",
            35_000,
            1_000,
            MeasuredOrAbsent::Measured(36_000),
            MovementBookingKind::ExternalSale,
        )
        .unwrap();
    assert_eq!(ledger.outstanding_for("eff:1"), 25_000);

    let conflict = ledger
        .fulfil(
            "eff:1",
            "trn:1",
            34_000,
            1_000,
            MeasuredOrAbsent::Measured(35_000),
            MovementBookingKind::ExternalSale,
        )
        .unwrap_err();
    assert_eq!(conflict.code, FQUARRY_REF_306);
    assert_eq!(conflict.exit_code, FQUARRY_REF_306_EXIT);

    let (r2, retry_first) = ledger
        .fulfil(
            "eff:1",
            "trn:2",
            25_000,
            1_000,
            MeasuredOrAbsent::Measured(26_000),
            MovementBookingKind::ExternalSale,
        )
        .unwrap();
    assert!(!retry_first);
    let (r2_again, retry_second) = ledger
        .fulfil(
            "eff:1",
            "trn:2",
            25_000,
            1_000,
            MeasuredOrAbsent::Measured(26_000),
            MovementBookingKind::ExternalSale,
        )
        .unwrap();
    assert!(retry_second);
    assert_eq!(r2, r2_again);
    assert_eq!(ledger.durable_events.len(), 2);
    let _ = ledger.settle("eff:1").unwrap();
    assert_eq!(ledger.free_dry_quanta, 40_000);

    // Unweighed internal leg + refusal on scale action + categorical preaudit
    let head = ledger.head_revision.clone();
    ledger.reserve("eff:int", &head, 10_000).unwrap();
    let (int_rec, _) = ledger
        .fulfil(
            "eff:int",
            "trn:int",
            10_000,
            0,
            MeasuredOrAbsent::Absent(AbsenceClass::A1),
            MovementBookingKind::InternalTransfer,
        )
        .unwrap();
    let absent_err = ReservationLedger::require_scale_weight_for_action(&int_rec).unwrap_err();
    assert_eq!(absent_err.code, FQUARRY_REF_201);
    assert_eq!(absent_err.exit_code, FQUARRY_REF_201_EXIT);
    let cat_err = run_categorical_preaudit(&[CategoricalAuditDefect::SequenceGap]).unwrap_err();
    assert_eq!(cat_err.code, FQUARRY_REF_850);
    assert_eq!(cat_err.exit_code, FQUARRY_REF_850_EXIT);

    // 2. Reclaim schedule 1h, 3h, and 3 mutations
    let view = ReclaimableInventoryView {
        buried_parcel_id: "pcl:buried".into(),
        buried_mass: CustodyMass::single_dry("milli_st", "q", 100_000, 4_000),
        view_hold_epoch: 1,
        current_hold_epoch: 1,
        expected_destination: "node:pad".into(),
        rehandle: RehandleWitness {
            blocking_parcel_id: "pcl:block".into(),
            destination: Some("node:pad".into()),
            loader_rate_dry_st_per_h: 50,
            blocking_mass: CustodyMass::single_dry("milli_st", "b", 50_000, 2_000),
        },
        segregation: SegregationAssumption::Segregated,
        quantum_scale_per_st: 1_000,
    };
    let p1h = evaluate_reclaim_schedule(&view, 1).unwrap();
    assert_eq!(p1h.cleared_dry_st, 50);
    assert_eq!(p1h.reclaimed_buried_dry_st, 0);
    let p3h = evaluate_reclaim_schedule(&view, 3).unwrap();
    assert_eq!(p3h.reclaimed_buried_dry_st, 100);
    assert_eq!(p3h.total_conserved_dry_st, 150);
    assert_eq!(p3h.total_conserved_water_st, 6);

    let mut bad_dest = view.clone();
    bad_dest.rehandle.destination = Some("node:other".into());
    assert_eq!(
        evaluate_reclaim_schedule(&bad_dest, 3).unwrap_err().code,
        FQUARRY_REF_854
    );
    let mut bad_epoch = view.clone();
    bad_epoch.current_hold_epoch = 2;
    assert_eq!(
        evaluate_reclaim_schedule(&bad_epoch, 3)
            .unwrap_err()
            .exit_code,
        FQUARRY_REF_854_EXIT
    );
    let mut mixed = view;
    mixed.segregation = SegregationAssumption::Commingled;
    let mixed_res = evaluate_reclaim_schedule(&mixed, 3).unwrap();
    assert!(mixed_res.lineage_changed);
    assert!(mixed_res.requires_lot_reevaluation);
    assert!(!mixed_res.released);

    // 3. Gaussian combination, signed monitor, alpha-invariance, unexplained attribution
    let comb =
        combine_independent_gaussians(&r(10_000, 1), &r(500, 1), &r(9_800, 1), &r(500, 1)).unwrap();
    assert_eq!(comb.combined_mean, r(9_900, 1));
    assert_eq!(comb.combined_variance, r(125_000, 1));
    assert_eq!(comb.combined_sd.format_decimal(2), "353.55");
    assert_eq!(comb.difference_z.format_decimal(3), "-0.283");
    assert_eq!(
        evaluate_residual_attribution_only(&Fp::from_i128(5), &r(1, 100), None).unwrap(),
        AttributionDisposition::AnomalyUnattributed
    );
    let mut mon = SignedResidualMonitor::new();
    for _ in 0..10 {
        mon.record(r(-20, 1));
    }
    assert_eq!(mon.cumulative_signed_residual(), r(-200, 1));
    assert!(!mon.posted);
    let no_basis = evaluate_survey_posting_gate(
        "NAVD88",
        "NAVD88",
        None,
        &r(10_000, 1),
        &r(9_800, 1),
        &r(9_900, 1),
        None,
        None,
    )
    .unwrap_err();
    assert_eq!(no_basis.code, FQUARRY_REF_853);
    assert_eq!(no_basis.exit_code, FQUARRY_REF_853_EXIT);

    // A survey of 8,500 has z = -2.121, a two-sided tail of 0.034: alpha changes the label and not the booking.
    let policy = SurveyPostingBasis::ControllerApprovedEstimateRevision("ctrl:pol-unit".into());
    let far =
        combine_independent_gaussians(&r(10_000, 1), &r(500, 1), &r(8_500, 1), &r(500, 1)).unwrap();
    let book = |alpha: BigRat| {
        evaluate_survey_posting_gate(
            "NAVD88",
            "NAVD88",
            Some(&policy),
            &r(10_000, 1),
            &r(8_500, 1),
            &far.combined_mean,
            None,
            Some((&far.difference_z, &alpha)),
        )
        .unwrap()
    };
    let ((strict, unresolved), (loose, anomaly)) = (book(r(1, 100)), book(r(1, 20)));
    assert_eq!(unresolved, AttributionDisposition::Unresolved);
    assert_eq!(anomaly, AttributionDisposition::AnomalyUnattributed);
    assert_eq!(strict, loose);
    assert_eq!(
        strict.selected_estimate_exact,
        r(9_250, 1).to_canonical_string()
    );

    // 4. Custody quanta overflow & unclosed NumericalConservationAccount
    let max_mass = CustodyMass::single_dry("milli_st", "agg", u128::MAX, 0);
    let one_mass = CustodyMass::single_dry("milli_st", "agg", 1, 0);
    let ovf_err = max_mass.checked_add(&one_mass).unwrap_err();
    assert_eq!(ovf_err.code, FQUARRY_REF_117);
    assert_eq!(ovf_err.exit_code, FQUARRY_REF_117_EXIT);

    let unclosed = NumericalConservationAccount {
        residual: SignedCustodyMass {
            quantum: "milli_st".into(),
            dry_by_component: BTreeMap::from([("agg".into(), -1)]),
            water: 0,
        },
    };
    let promo_err = unclosed
        .promote_to_custody(
            std::slice::from_ref(&one_mass),
            std::slice::from_ref(&one_mass),
        )
        .unwrap_err();
    assert_eq!(promo_err.code, FQUARRY_REF_117);
}

#[test]
fn all_13_fixtures_and_20_controls_pass_and_tampered_expected_fails() {
    let dir = fixtures_dir();
    for (step_id, case_id) in GATE_TALLY_01_STEP_IDS
        .iter()
        .zip(GATE_TALLY_01_CASE_IDS.iter())
    {
        let rep =
            run_case(&dir, step_id).unwrap_or_else(|e| panic!("fixture `{step_id}` failed: {e}"));
        assert_eq!(rep.case_id, *case_id);
        assert_eq!(rep.step_id, *step_id);
        assert!(rep.synthetic);
    }

    for ctrl_id in GATE_TALLY_01_CONTROLS {
        let rep = run_control(&dir, ctrl_id)
            .unwrap_or_else(|e| panic!("control `{ctrl_id}` failed: {e}"));
        assert!(
            rep.passed_as_expected,
            "control `{ctrl_id}` did not pass as expected: {rep:?}"
        );
    }

    // Tampering with an expected value in TALLY-05 must fail loudly (no echo!)
    let raw_t5 = PINNED_GATE_TALLY_01_FIXTURES
        .iter()
        .find(|(id, _)| *id == "tally-05")
        .unwrap()
        .1;
    let tampered = raw_t5.replace(
        "constrained_obj_exact = \"59204/90225\"",
        "constrained_obj_exact = \"59205/90225\"",
    );
    assert_ne!(raw_t5, tampered);
    let err = evaluate_fixture_str(&tampered).expect_err("tampered fixture must fail");
    assert_eq!(err.exit_code, 8);
}

#[test]
fn bd013_verify_bundle_passes_positive_and_rejects_mutated_controls() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateTally01V1).unwrap(),
        r#"{"kind":"builtin_gate_tally01_v1"}"#
    );
    let prod_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x52u8; 32]);
    let prod_pk = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk = hex_encode(wit_sk.verifying_key().as_bytes());
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "local-unit-host".to_string());

    let expected_outputs = gate_tally_01_expected_outputs().expect("expected outputs");
    assert_eq!(
        expected_outputs.len(),
        GATE_TALLY_01_STEP_IDS.len() + 1 + GATE_TALLY_01_CONTROLS.len(),
        "expected 34 computed outputs (13 cases + 1 MC + 20 executed controls)"
    );
    assert!(
        !expected_outputs
            .iter()
            .any(|o| o.name == "gate-tally-01-controls-digest"),
        "static controls roster digest must not replace executed control outputs"
    );
    let dir = fixtures_dir();
    let expected_by_name: BTreeMap<&str, _> = expected_outputs
        .iter()
        .map(|o| (o.name.as_str(), o.digest.clone()))
        .collect();
    for ctrl_id in GATE_TALLY_01_CONTROLS {
        let rep = run_control(&dir, ctrl_id).expect("run control from disk");
        let rep_digest = blake3_wire_digest(&to_jcs_bytes(&rep, VERIFY_BUDGET).unwrap());
        assert_eq!(
            expected_by_name.get(ctrl_id),
            Some(&rep_digest),
            "executed control `{ctrl_id}` digest must appear in gate_tally_01_expected_outputs"
        );
    }
    let pinned_inputs = gate_tally_01_pinned_inputs();
    let all_steps: Vec<String> = GATE_TALLY_01_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_TALLY_01_ROSTER_ID.to_string(),
        steps: all_steps
            .iter()
            .map(|s| VerifierDeclaredStep {
                step: s.clone(),
                world: Some(WorldRef::Sim),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest");

    let expected_steps: Vec<ExpectedStep> = all_steps
        .iter()
        .map(|s| ExpectedStep {
            step: s.clone(),
            expected_cut: GATE_TALLY_01_CUT.to_string(),
            expected_world: Some(WorldRef::Sim),
            expected_exit_code: if s == "tally-07" {
                Some(ExitCode::DomainRefusal)
            } else {
                Some(ExitCode::Ok)
            },
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-06-unit-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: host.clone(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: host.clone(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = runner.identity_digest().expect("runner identity digest");

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_TALLY_01_ID).unwrap(),
        scope: "bd-021.06-gate-tally-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_tally_01_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps,
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec![host],
        allowed_args: vec![TypedArgRule {
            flag: "--cut".to_string(),
            allowed_values: vec![GATE_TALLY_01_CUT.to_string()],
        }],
        allowed_oracles: vec![OracleRef("tally-exact-rational-derivation".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateTally01V1,
        expected_outputs: expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
    };
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.to_string(),
        trust_root_id: "bd-021-06-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-tally-unit").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-tally-unit").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-tally-unit").unwrap(),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk,
        }],
        stages: vec![stage.clone()],
    };

    let out_map: BTreeMap<String, _> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let run_id = "bd-021-06-unit-run".to_string();
    let genesis = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");

    let make_bundle = |step_names: &[String], custom_outputs: Option<Vec<OutputDigest>>| {
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs.clone());
        let mut prev = genesis.clone();
        let mut steps = Vec::new();
        for (idx, s) in step_names.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert("cut".to_string(), serde_json::json!(GATE_TALLY_01_CUT));
            let mut od = BTreeMap::new();
            if let Some(d) = out_map.get(s) {
                od.insert(s.clone(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: s.clone(),
                world: WorldRef::Sim,
                command: format!("gate-tally-01 --step {s}"),
                argv_digest: blake3_wire_digest(s.as_bytes()),
                exit_code: if s == "tally-07" {
                    ExitCode::DomainRefusal
                } else {
                    ExitCode::Ok
                },
                refusal_code: if s == "tally-07" {
                    Some(FQUARRY_REF_853.to_string())
                } else {
                    None
                },
                duration_ms: ExactU128(1),
                output_digests: od,
                detail,
                seq: ExactU128(idx as u128),
                prev: prev.clone(),
            };
            prev = blake3_wire_digest(&to_jcs_bytes(&rec, VERIFY_BUDGET).unwrap());
            steps.push(rec);
        }
        let inputs_digest =
            blake3_wire_digest(&to_jcs_bytes(&pinned_inputs, VERIFY_BUDGET).unwrap());
        let head = compute_step_log_head(&steps, VERIFY_BUDGET).expect("step head");
        let mut witness_payload = CoverageWitness {
            schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
            expected_roster_digest: roster_digest.clone(),
            window_start: PosixNanos(1_700_000_000_000_000_000),
            window_end: PosixNanos(1_700_000_060_000_000_000),
            observed_at: PosixNanos(1_700_000_030_000_000_000),
            terminal_position: ExactU128(all_steps.len() as u128),
            information_target: ExactU128(all_steps.len() as u128),
            information_observed: ExactU128(all_steps.len() as u128),
            witness_principal: PrincipalId::new("fquarry-witness-tally-unit").unwrap(),
            pending_needs: vec![],
            run_id: run_id.clone(),
            step_log_head: head,
            bundle_content_digest: blake3_wire_digest(b"placeholder"),
            signature: BundleSignature {
                algorithm: "ed25519".to_string(),
                key_id: "wit-1".to_string(),
                signature_hex: "0".repeat(128),
            },
        };
        let mut bundle = VerifyBundle {
            schema: fquarry_verify::gates::bundle::BUNDLE_SCHEMA_V1.to_string(),
            bundle_id: blake3_wire_digest(b"placeholder"),
            gate: GateId::new(GATE_TALLY_01_ID).unwrap(),
            registered_stage: stage.registered_stage.clone(),
            coverage_witness: blake3_wire_digest(b"placeholder"),
            witness_payload: witness_payload.clone(),
            pins: PinSet {
                toolchain: toolchain.clone(),
                components: vec![PinnedComponent {
                    name: "fquarry-verify".to_string(),
                    commit: "da3221b000000000000000000000000000000000".to_string(),
                    binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
                }],
                unpinned: false,
            },
            inputs: pinned_inputs.clone(),
            steps,
            outputs: outs,
            producer: PrincipalId::new("fquarry-producer-tally-unit").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-tally-unit").unwrap(),
                    storage: StorageRef("file:///spool/bd-021-06.json".to_string()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inputs_digest,
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("tally-exact-rational-derivation".to_string()),
                    derivation: blake3_wire_digest(b"tally-derivation"),
                },
            ],
            runner: runner.clone(),
            clean_build_manifest: Some(manifest.clone()),
            declared_support: EvidenceSupportLevel::LocalDeterministicControl,
            argv: vec!["--cut".to_string(), GATE_TALLY_01_CUT.to_string()],
            signature: BundleSignature {
                algorithm: "ed25519".to_string(),
                key_id: "prod-1".to_string(),
                signature_hex: "0".repeat(128),
            },
        };
        witness_payload.bundle_content_digest =
            bundle.compute_content_digest().expect("content digest");
        let wit_pre = witness_payload.signing_preimage().expect("wit preimage");
        let wit_sig = wit_sk.sign(&wit_pre);
        witness_payload.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-1".to_string(),
            signature_hex: hex_encode(&wit_sig.to_bytes()),
        };
        bundle.coverage_witness = witness_payload.digest().expect("wit digest");
        bundle.witness_payload = witness_payload;
        bundle.bundle_id = bundle.compute_bundle_id().expect("bundle_id");
        let prod_pre = bundle.signing_preimage().expect("prod preimage");
        let prod_sig = prod_sk.sign(&prod_pre);
        bundle.signature = BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-1".to_string(),
            signature_hex: hex_encode(&prod_sig.to_bytes()),
        };
        bundle
    };

    let ctx = VerifyContext::default();

    // Positive bundle -> Pass
    let pos_bundle = make_bundle(&all_steps, None);
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &ctx);
    assert!(
        pos_report.closes_gate(),
        "expected sealed Pass verdict, got {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // Mutated 1: altered expected output -> Fail
    let mut bad_outs = expected_outputs.clone();
    bad_outs[4].digest = blake3_wire_digest(b"tampered-tally-05");
    let alt_report = verify_bundle(&trust_root, &make_bundle(&all_steps, Some(bad_outs)), &ctx);
    assert!(matches!(
        alt_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated 1b: altered executed control output -> Fail
    let mut bad_ctrl_outs = expected_outputs.clone();
    let ctrl_entry = bad_ctrl_outs
        .iter_mut()
        .find(|o| o.name == "neg-tally-02-gross-error")
        .expect("neg-tally-02-gross-error output present");
    ctrl_entry.digest = blake3_wire_digest(b"tampered-neg-tally-02-gross-error");
    let alt_ctrl_report = verify_bundle(
        &trust_root,
        &make_bundle(&all_steps, Some(bad_ctrl_outs)),
        &ctx,
    );
    assert!(matches!(
        alt_ctrl_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated 2: omitted step -> Fail
    let omitted: Vec<String> = all_steps[..all_steps.len() - 1].to_vec();
    let omit_report = verify_bundle(&trust_root, &make_bundle(&omitted, None), &ctx);
    assert!(matches!(omit_report.verdict(), GateVerdict::Fail { .. }));

    // Mutated 3: reordered steps -> Fail
    let mut reordered = all_steps.clone();
    reordered.swap(0, 1);
    let reord_report = verify_bundle(&trust_root, &make_bundle(&reordered, None), &ctx);
    assert!(matches!(reord_report.verdict(), GateVerdict::Fail { .. }));

    // Mutated 4: duplicate step -> Fail
    let mut duped = all_steps.clone();
    duped.push(all_steps[0].clone());
    let dup_report = verify_bundle(&trust_root, &make_bundle(&duped, None), &ctx);
    assert!(matches!(dup_report.verdict(), GateVerdict::Fail { .. }));

    // Direct entry-point rerun rejects tampered fixture digest
    let mut bad_inputs = pinned_inputs;
    bad_inputs[0].digest = blake3_wire_digest(b"tampered-fixture-bytes");
    let rerun_err =
        rerun_gate_tally_01_v1(&bad_inputs, &["--cut".into(), GATE_TALLY_01_CUT.into()])
            .expect_err("tampered fixture digest must fail");
    assert!(matches!(
        rerun_err,
        VerifyFailure::RerunOutputMismatch { .. }
    ));
}

#[test]
fn planted_control_regressions_fail_control_runner_and_rerun_evaluator() {
    let base_map: BTreeMap<&str, &str> = PINNED_GATE_TALLY_01_FIXTURES.iter().copied().collect();

    // Baseline: all 20 controls execute and pass.
    let ok_controls =
        evaluate_gate_tally_01_controls_from_map(&base_map).expect("baseline controls pass");
    assert_eq!(ok_controls.len(), GATE_TALLY_01_CONTROLS.len());

    // Planted regression 1: TALLY-02 gross error reduced below detection threshold -> stops rejecting.
    let mut_t2 =
        base_map["tally-02"].replace("injected_bias = \"12000/1\"", "injected_bias = \"2000/1\"");
    assert_ne!(mut_t2, base_map["tally-02"]);
    let mut map_t2 = base_map.clone();
    map_t2.insert("tally-02", mut_t2.as_str());
    let rep_t2 = run_control_from_map(&map_t2, "neg-tally-02-gross-error")
        .expect("control returns structured report when refusal stops");
    assert!(!rep_t2.passed_as_expected);
    assert!(rep_t2.observed_refusal_code.is_none());
    assert_eq!(rep_t2.exit_code, 0);
    let err_t2 = evaluate_gate_tally_01_controls_from_map(&map_t2)
        .expect_err("control loop must fail when neg-tally-02-gross-error stops rejecting");
    assert_eq!(err_t2.exit_code, 8);
    assert!(err_t2.detail.contains("neg-tally-02-gross-error"));
    let full_err_t2 = evaluate_gate_tally_01_outputs_from_map(&map_t2)
        .expect_err("full rerun evaluator must fail on mutated tally-02");
    assert_eq!(full_err_t2.exit_code, 8);

    // Planted regression 2: TALLY-04 moisture-dropping foil made to match expected variance -> foil fails.
    let mut_t4 = base_map["tally-04"].replace(
        "var_s_dry_exact = \"598288/1\"",
        "var_s_dry_exact = \"8464/1\"",
    );
    assert_ne!(mut_t4, base_map["tally-04"]);
    let mut map_t4 = base_map.clone();
    map_t4.insert("tally-04", mut_t4.as_str());
    let rep_t4 = run_control_from_map(&map_t4, "foil-tally-04-drop-moisture-cov")
        .expect("foil returns structured report when mismatch disappears");
    assert!(!rep_t4.passed_as_expected);
    assert!(rep_t4.observed_refusal_code.is_none());
    let err_t4 = evaluate_gate_tally_01_controls_from_map(&map_t4)
        .expect_err("control loop must fail when foil-tally-04-drop-moisture-cov stops failing");
    assert_eq!(err_t4.exit_code, 8);
    assert!(err_t4.detail.contains("foil-tally-04-drop-moisture-cov"));

    // Planted regression 3: TALLY-05 unclosed promotion residual set to 0 -> stops refusing REF-117.
    let mut_t5 = base_map["tally-05"].replace(
        "unclosed_promotion_residual_quanta = -491776",
        "unclosed_promotion_residual_quanta = 0",
    );
    assert_ne!(mut_t5, base_map["tally-05"]);
    let mut map_t5 = base_map.clone();
    map_t5.insert("tally-05", mut_t5.as_str());
    let rep_t5 = run_control_from_map(&map_t5, "neg-tally-05-unclosed-promotion")
        .expect("control returns structured report when unclosed promotion succeeds");
    assert!(!rep_t5.passed_as_expected);
    assert!(rep_t5.observed_refusal_code.is_none());
    let err_t5 = evaluate_gate_tally_01_controls_from_map(&map_t5)
        .expect_err("control loop must fail when neg-tally-05-unclosed-promotion stops refusing");
    assert_eq!(err_t5.exit_code, 8);
    assert!(err_t5.detail.contains("neg-tally-05-unclosed-promotion"));
    let full_err_t5 = evaluate_gate_tally_01_outputs_from_map(&map_t5)
        .expect_err("full rerun evaluator must fail cleanly (no panic) on mutated tally-05");
    assert_eq!(full_err_t5.exit_code, 8);

    // Planted regression 4: TALLY-11 mutated_hold_epoch matches admitted_hold_epoch -> stops refusing REF-854.
    let mut_t11 = base_map["tally-11"].replace("mutated_hold_epoch = 2", "mutated_hold_epoch = 1");
    assert_ne!(mut_t11, base_map["tally-11"]);
    let mut map_t11 = base_map.clone();
    map_t11.insert("tally-11", mut_t11.as_str());
    let rep_t11 = run_control_from_map(&map_t11, "neg-tally-11-hold-epoch-mutated")
        .expect("control returns structured report when hold-epoch check stops refusing");
    assert!(!rep_t11.passed_as_expected);
    assert!(rep_t11.observed_refusal_code.is_none());
    let err_t11 = evaluate_gate_tally_01_controls_from_map(&map_t11)
        .expect_err("control loop must fail when neg-tally-11-hold-epoch-mutated stops refusing");
    assert_eq!(err_t11.exit_code, 8);
    assert!(err_t11.detail.contains("neg-tally-11-hold-epoch-mutated"));
    let full_err_t11 = evaluate_gate_tally_01_outputs_from_map(&map_t11)
        .expect_err("full rerun evaluator must fail cleanly (no panic) on mutated tally-11");
    assert_eq!(full_err_t11.exit_code, 8);

    // Planted regression 5: TALLY-13 manufactured mass set to 0 -> stops refusing REF-117.
    let mut_t13 = base_map["tally-13"].replace(
        "manufactured_extra_stone_57 = 1",
        "manufactured_extra_stone_57 = 0",
    );
    assert_ne!(mut_t13, base_map["tally-13"]);
    let mut map_t13 = base_map.clone();
    map_t13.insert("tally-13", mut_t13.as_str());
    let rep_t13 = run_control_from_map(&map_t13, "neg-tally-13-manufactured-mass")
        .expect("control returns structured report when conservation check stops refusing");
    assert!(!rep_t13.passed_as_expected);
    assert!(rep_t13.observed_refusal_code.is_none());
    let err_t13 = evaluate_gate_tally_01_controls_from_map(&map_t13)
        .expect_err("control loop must fail when neg-tally-13-manufactured-mass stops refusing");
    assert_eq!(err_t13.exit_code, 8);
    assert!(err_t13.detail.contains("neg-tally-13-manufactured-mass"));
    let full_err_t13 = evaluate_gate_tally_01_outputs_from_map(&map_t13)
        .expect_err("full rerun evaluator must fail cleanly (no panic) on mutated tally-13");
    assert_eq!(full_err_t13.exit_code, 8);
}
