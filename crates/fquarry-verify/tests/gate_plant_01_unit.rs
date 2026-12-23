#![forbid(unsafe_code)]
//! Unit, negative-control, registry-binding, BD-013 trust-root, and live CLI subprocess tests
//! for `GATE-PLANT-01` M0 (`BD-021.05` / `fq-hbb`, `fquarry-verify::known_answers::plant`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BundleSignature, CleanBuildManifest, GateId, IndependenceClaim, OracleRef, PinSet,
    PinnedComponent, PrincipalId, RunnerKind, RunnerReceipt, StorageRef, ToolchainDigest,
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
use fquarry_verify::known_answers::plant::{
    BigNat, BigRat, CampaignDualScope, ConstraintKey, CustodyMass, DualKind, FQUARRY_REF_117,
    FQUARRY_REF_117_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_830,
    FQUARRY_REF_830_EXIT, FQUARRY_REF_831, FQUARRY_REF_831_EXIT, FQUARRY_REF_832,
    FQUARRY_REF_832_EXIT, FQUARRY_REF_833, FQUARRY_REF_833_EXIT, FQUARRY_REF_834,
    FQUARRY_REF_834_EXIT, FQUARRY_REF_835, FQUARRY_REF_835_EXIT, FeasibleScheduleRef,
    GATE_PLANT_01_CASE_IDS, GATE_PLANT_01_CUT, GATE_PLANT_01_EXCLUDED_WASH_GATE, GATE_PLANT_01_ID,
    GATE_PLANT_01_M0_FIXTURE_GROUPS, GATE_PLANT_01_M1_BD031_ONLY_GROUPS,
    GATE_PLANT_01_M1_BD031_RERUN_GROUPS, GATE_PLANT_01_M2_GATE_PLANT_03_RECHECK_GROUPS,
    GATE_PLANT_01_NEGATIVE_CONTROL_IDS, GATE_PLANT_01_ROSTER_ID, GATE_PLANT_01_STEP_IDS,
    KaAgg02Request, KaAgg04Request, MassComponentId, NumericalConservationAccount,
    PLANT_FIXTURE_SCHEMA_V1, PlantCaseData, PlantCaseKind, PlantMassScale, PlantRatio,
    PlantTimeScale, REGISTERED_PLANT_REFUSALS, RegimeWorldValues, SensitivityObjectiveSource,
    SlateStream, ValidRange, WhitenSolveOrder, book_dry_mass, certify_campaign_lp_sensitivities,
    check_rank1_split_identifiability, check_two_world_identifiability, compute_permutation_digest,
    compute_whiten_wrong_forward_raw, evaluate_arrival_order, evaluate_ka_agg_02,
    evaluate_ka_agg_04, evaluate_ka_agg_05, evaluate_metrology_widening,
    evaluate_regime_slate_usd_per_h, evaluate_reported_slate, evaluate_whiten_wrong_forward,
    gate_plant_01_mutated_controls_digest, gate_plant_01_pinned_inputs, load_pinned_roster,
    load_roster_from_dir, parse_fixture_toml, rerun_gate_plant_01_v1, run_case,
    run_negative_control, solve_campaign_lp, solve_campaign_lp_vertices, solve_whiten_dense,
    solve_whiten_triangular, verify_refusal_registry_rows,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-plant-01")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn current_runtime_hostname() -> String {
    if let Ok(h) = std::env::var("HOSTNAME") {
        let trimmed = h.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Ok(out) = Command::new("hostname").output()
        && out.status.success()
    {
        let h = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !h.is_empty() {
            return h;
        }
    }
    "localhost".to_string()
}

fn r(num: i128, den: u128) -> PlantRatio {
    PlantRatio::new(num, den).expect("valid ratio")
}

fn br(num: i128, den: u128) -> BigRat {
    BigRat::from_frac(num, den).expect("valid BigRat")
}

#[test]
fn plant_ratio_and_big_rat_canonical_json_rounding_and_scales() {
    assert_eq!(
        PlantRatio::parse_canonical_json(r#"{"num":"39","den":"4"}"#).unwrap(),
        r(39, 4)
    );
    assert_eq!(
        PlantRatio::parse_canonical_json(r#"{"num":"-2","den":"1"}"#).unwrap(),
        r(-2, 1)
    );
    assert_eq!(
        PlantRatio::parse_canonical_json(r#"{"num":"0","den":"1"}"#).unwrap(),
        r(0, 1)
    );
    assert_eq!(r(39, 4).to_canonical_json(), r#"{"num":"39","den":"4"}"#);

    let bad_inputs = [
        r#"{"num":"2","den":"4"}"#,
        r#"{"num":"0","den":"5"}"#,
        r#"{"num":"1","den":"0"}"#,
        r#"{"num":"-0","den":"1"}"#,
        r#"{"num":"+1","den":"2"}"#,
        r#"{"num":"01","den":"2"}"#,
        r#"{"num":"1.5","den":"1"}"#,
        r#"{"den":"2","num":"1"}"#,
        r#"{ "num":"1","den":"2" }"#,
        r#"{"num":"","den":"1"}"#,
        r#"{"num":"1","den":""}"#,
        "39/4",
    ];
    for bad in bad_inputs {
        let err = PlantRatio::parse_canonical_json(bad)
            .expect_err(&format!("expected rejection for `{bad}`"));
        assert_eq!(err.code, FQUARRY_REF_439);
        assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    }

    // Large arbitrary-precision arithmetic (no i128 overflow).
    let primes = [9973u128, 9967, 9949, 9941, 9931, 9929, 9923, 9907];
    let mut prod = BigRat::one();
    for p in primes {
        let f = BigRat::new(false, BigNat::from_u128(p - 1), BigNat::from_u128(p)).unwrap();
        prod = prod.mul(&f).unwrap();
    }
    assert!(prod.is_positive());

    // Exact half-even rounding ties (both signs) and fixed formatting.
    assert_eq!(br(25, 8).round_half_even_scaled(2).unwrap(), 312);
    assert_eq!(br(627, 200).round_half_even_scaled(2).unwrap(), 314);
    assert_eq!(br(-25, 8).round_half_even_scaled(2).unwrap(), -312);
    assert_eq!(br(-627, 200).round_half_even_scaled(2).unwrap(), -314);
    assert_eq!(
        br(4_500_000, 1).format_fixed_half_even(2).unwrap(),
        "4500000.00"
    );
    assert_eq!(
        br(5_362_500, 1).format_fixed_half_even(2).unwrap(),
        "5362500.00"
    );

    // Relative tolerance check (exact zero-float).
    let tol = br(1, 1_000_000_000_000);
    assert!(br(100, 1).within_rel_tol(&br(100, 1), &tol).unwrap());
    assert!(!br(101, 1).within_rel_tol(&br(100, 1), &tol).unwrap());

    // Unit scaling factors.
    assert_eq!(PlantMassScale::ShortTon.factor_to_st(), br(1, 1));
    assert_eq!(PlantMassScale::KiloShortTon.factor_to_st(), br(1_000, 1));
    assert_eq!(PlantTimeScale::Hour.factor_to_hours().unwrap(), br(1, 1));
    assert_eq!(PlantTimeScale::Minute.factor_to_hours().unwrap(), br(1, 60));

    // Enum round-trips.
    for kind in [
        PlantCaseKind::CampaignLp,
        PlantCaseKind::KaAgg020405,
        PlantCaseKind::RefutersB2B1,
        PlantCaseKind::KaAgg14Whiten,
        PlantCaseKind::ConservationPxAgg23,
        PlantCaseKind::ReportedSlateE273,
    ] {
        assert_eq!(PlantCaseKind::parse(kind.as_str()).unwrap(), kind);
    }
    assert_eq!(
        PlantCaseKind::parse("bogus_kind").unwrap_err().code,
        FQUARRY_REF_439
    );
    assert_eq!(DualKind::PiH.as_str(), "PiH");
    assert_eq!(DualKind::Kappa.as_str(), "Kappa");
    assert_eq!(DualKind::Mu.as_str(), "Mu");
    assert_eq!(DualKind::Water.as_str(), "Water");
    assert_eq!(DualKind::Pond.as_str(), "Pond");
}

#[test]
fn plant_all_ten_fixtures_disk_and_pinned_match_and_replay_cleanly() {
    // Stage-partition constants from §16.8 / §45.3.
    assert_eq!(GATE_PLANT_01_M0_FIXTURE_GROUPS.len(), 5);
    assert_eq!(GATE_PLANT_01_M1_BD031_ONLY_GROUPS.len(), 3);
    assert_eq!(GATE_PLANT_01_M1_BD031_RERUN_GROUPS.len(), 4);
    assert_eq!(GATE_PLANT_01_M2_GATE_PLANT_03_RECHECK_GROUPS.len(), 2);
    assert_eq!(GATE_PLANT_01_EXCLUDED_WASH_GATE, "KA-AGG-20:GATE-WASH-02");

    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("disk roster loads");
    let pinned_roster = load_pinned_roster().expect("pinned roster loads");
    assert_eq!(disk_roster.len(), 10);
    assert_eq!(pinned_roster.len(), 10);

    for (idx, (d, p)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(d.schema, PLANT_FIXTURE_SCHEMA_V1);
        assert_eq!(d.step_id, GATE_PLANT_01_STEP_IDS[idx]);
        assert_eq!(d.case_id, GATE_PLANT_01_CASE_IDS[idx]);
        assert_eq!(d.fixture_digest, p.fixture_digest);
        assert_eq!(d, p);
        assert!(d.synthetic);

        let r_disk = run_case(d, GATE_PLANT_01_CUT)
            .unwrap_or_else(|e| panic!("disk case {} failed: {e}", d.step_id));
        let r_pin = run_case(p, GATE_PLANT_01_CUT)
            .unwrap_or_else(|e| panic!("pinned case {} failed: {e}", p.step_id));
        assert_eq!(r_disk, r_pin);
        assert_eq!(r_disk.output_digest, r_pin.output_digest);
    }

    // Spot-check headline canonical payloads across all 10 cases.
    let lp_a = run_case(&pinned_roster[0], GATE_PLANT_01_CUT).unwrap();
    assert!(
        lp_a.canonical_payload
            .contains(r#""objective_display_usd":"4607692.31""#)
    );
    assert!(
        lp_a.canonical_payload
            .contains(r#""pi_h_is_degenerate":false"#)
    );

    let lp_b = run_case(&pinned_roster[1], GATE_PLANT_01_CUT).unwrap();
    assert!(
        lp_b.canonical_payload
            .contains(r#""objective_display_usd":"5156796.12""#)
    );

    let lp_c = run_case(&pinned_roster[2], GATE_PLANT_01_CUT).unwrap();
    assert!(
        lp_c.canonical_payload
            .contains(r#""objective_display_usd":"5700000.00""#)
    );

    let lp_d = run_case(&pinned_roster[3], GATE_PLANT_01_CUT).unwrap();
    assert!(
        lp_d.canonical_payload
            .contains(r#""objective_display_usd":"4631310.68""#)
    );
    assert!(
        lp_d.canonical_payload
            .contains(r#""objective_display_usd":"4736407.77""#)
    );
    assert!(
        lp_d.canonical_payload
            .contains(r#""objective_display_usd":"1906666.67""#)
    );

    let lp_e = run_case(&pinned_roster[4], GATE_PLANT_01_CUT).unwrap();
    assert!(
        lp_e.canonical_payload
            .contains(r#""objective_display_usd":"4500000.00""#)
    );
    assert!(
        lp_e.canonical_payload
            .contains(r#""objective_display_usd":"4700000.00""#)
    );
    assert!(
        lp_e.canonical_payload
            .contains(r#""objective_display_usd":"1900000.00""#)
    );
    assert!(
        lp_e.canonical_payload
            .contains(r#""pi_h_is_degenerate":true"#)
    );
    assert!(
        lp_e.canonical_payload
            .contains(r#""kappa_has_degenerate":true"#)
    );
    assert!(
        lp_e.canonical_payload
            .contains(r#""certified_before_cents":true"#)
    );

    let ka02 = run_case(&pinned_roster[5], GATE_PLANT_01_CUT).unwrap();
    assert!(
        ka02.canonical_payload
            .contains(r#""ka02_mass_closed":true"#)
    );

    let refuters = run_case(&pinned_roster[6], GATE_PLANT_01_CUT).unwrap();
    assert!(
        refuters
            .canonical_payload
            .contains(r#""b1_3_omitted_bypass_loss_display_pct":"28.2799""#)
    );
    assert!(
        refuters
            .canonical_payload
            .contains(r#""b1_6_omitted_bypass_loss_display_pct":"21.3351""#)
    );

    let ka14 = run_case(&pinned_roster[7], GATE_PLANT_01_CUT).unwrap();
    assert!(
        ka14.canonical_payload
            .contains(r#"\"num\":\"250\",\"den\":\"3\""#)
    );
    assert!(
        ka14.canonical_payload
            .contains(r#""unforced_trapped_diagnostic":true"#)
    );

    let cons = run_case(&pinned_roster[8], GATE_PLANT_01_CUT).unwrap();
    assert!(
        cons.canonical_payload
            .contains(r#""preserved_total_dry_quanta":"1000000""#)
    );
    assert!(
        cons.canonical_payload
            .contains(r#""metrology_cash_delta_cents":0"#)
    );

    let slate = run_case(&pinned_roster[9], GATE_PLANT_01_CUT).unwrap();
    assert!(
        slate
            .canonical_payload
            .contains(r#""e273_diagnostic_only":true"#)
    );
    assert!(
        slate
            .canonical_payload
            .contains(r#""stipulated_water_closed":true"#)
    );
}

#[test]
fn plant_all_eleven_negative_controls_assert_exact_code_and_exit() {
    let roster = load_pinned_roster().expect("pinned roster loads");
    let expected_pairs: [(&str, &str, u8); 11] = [
        (
            "neg-01-lp-cents-before-cert",
            FQUARRY_REF_833,
            FQUARRY_REF_833_EXIT,
        ),
        (
            "neg-02-lp-infeasible-rhs",
            FQUARRY_REF_833,
            FQUARRY_REF_833_EXIT,
        ),
        (
            "neg-03-wet-dry-two-world-indeterminate",
            FQUARRY_REF_833,
            FQUARRY_REF_833_EXIT,
        ),
        (
            "neg-04-rank1-split-unidentified",
            FQUARRY_REF_833,
            FQUARRY_REF_833_EXIT,
        ),
        (
            "neg-05-b1-trapped-oversize",
            FQUARRY_REF_831,
            FQUARRY_REF_831_EXIT,
        ),
        (
            "neg-06-ka14-wrong-forward-order",
            FQUARRY_REF_117,
            FQUARRY_REF_117_EXIT,
        ),
        (
            "neg-07-ka14-forced-trapped-fine",
            FQUARRY_REF_831,
            FQUARRY_REF_831_EXIT,
        ),
        (
            "neg-08-conservation-900kg-drift",
            FQUARRY_REF_117,
            FQUARRY_REF_117_EXIT,
        ),
        (
            "neg-09-conservation-opposite-sign-excursion",
            FQUARRY_REF_117,
            FQUARRY_REF_117_EXIT,
        ),
        (
            "neg-10-slate-reject-moisture-loss",
            FQUARRY_REF_117,
            FQUARRY_REF_117_EXIT,
        ),
        (
            "neg-11-slate-unclosed-water",
            FQUARRY_REF_117,
            FQUARRY_REF_117_EXIT,
        ),
    ];
    for (idx, &(cid, exp_code, exp_exit)) in expected_pairs.iter().enumerate() {
        assert_eq!(cid, GATE_PLANT_01_NEGATIVE_CONTROL_IDS[idx]);
        let res = run_negative_control(&roster, cid, GATE_PLANT_01_CUT)
            .unwrap_or_else(|e| panic!("negative control `{cid}` failed: {e}"));
        assert_eq!(res.control_id, cid);
        assert_eq!(res.refusal_code, exp_code);
        assert_eq!(res.exit_code, exp_exit);
    }

    let unknown = run_negative_control(&roster, "neg-99-unknown", GATE_PLANT_01_CUT).unwrap_err();
    assert_eq!(unknown.code, FQUARRY_REF_439);
    assert_eq!(unknown.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn plant_campaign_lp_simplex_vertex_duals_and_refusals() {
    let roster = load_pinned_roster().expect("pinned roster loads");
    for fix in &roster[0..5] {
        let PlantCaseData::CampaignLp(lp) = &fix.data else {
            panic!("expected CampaignLp fixture");
        };
        let sol = solve_campaign_lp(&lp.problem).expect("simplex solve succeeds");
        let (v_obj, _vt1, _vt2) =
            solve_campaign_lp_vertices(&lp.problem).expect("vertex solve succeeds");
        assert_eq!(sol.witness.objective_usd, v_obj);
        assert_eq!(sol.witness.objective_usd, sol.dual_objective_usd);
        assert!(sol.primal_residual.is_zero());
        assert!(sol.dual_residual.is_zero());
        assert!(sol.complementarity_gap.is_zero());

        // Exact unit-rescaling invariance (st -> kst, h -> min).
        let rescaled = lp
            .problem
            .rescaled(PlantMassScale::KiloShortTon, PlantTimeScale::Minute)
            .expect("rescaled problem");
        let r_sol = solve_campaign_lp(&rescaled).expect("rescaled solve succeeds");
        assert_eq!(r_sol.witness.objective_usd, sol.witness.objective_usd);
        assert_eq!(r_sol.t1, sol.t1.mul(&br(60, 1)).unwrap());
        assert_eq!(r_sol.t2, sol.t2.mul(&br(60, 1)).unwrap());

        let cert = certify_campaign_lp_sensitivities(
            &lp.problem,
            &lp.sensitivity_delta_native,
            SensitivityObjectiveSource::UnroundedExactWitness,
        )
        .expect("certify before cents succeeds");
        assert!(cert.certified_before_cents);
        assert_eq!(cert.pi_h.basis_kind, DualKind::PiH);
        assert_eq!(
            cert.pi_h.constraint_id,
            ConstraintKey("hours_limit".to_string())
        );
        assert!(matches!(
            cert.pi_h.scope,
            CampaignDualScope::Relaxation { .. }
        ));
        assert!(cert.pi_h.plus_usd_per_unit <= cert.pi_h.minus_usd_per_unit);
        for d in &cert.kappas {
            assert_eq!(d.basis_kind, DualKind::Kappa);
            assert!(d.plus_usd_per_unit <= d.minus_usd_per_unit);
        }
        for d in &cert.mus {
            assert_eq!(d.basis_kind, DualKind::Mu);
            assert!(d.plus_usd_per_unit <= d.minus_usd_per_unit);
        }
    }

    // Verify Case E exact degenerate duals and FixedAdmittedSequence / ValidRange mirrors.
    let PlantCaseData::CampaignLp(case_e) = &roster[4].data else {
        panic!("expected Case E");
    };
    let cert_e = certify_campaign_lp_sensitivities(
        &case_e.problem,
        &br(1, 1),
        SensitivityObjectiveSource::UnroundedExactWitness,
    )
    .unwrap();
    assert!(cert_e.pi_h.is_degenerate);
    assert_eq!(cert_e.pi_h.plus_usd_per_unit, br(0, 1));
    assert_eq!(cert_e.pi_h.minus_usd_per_unit, br(1950, 1));
    assert!(cert_e.kappas[0].is_degenerate);
    assert_eq!(cert_e.kappas[0].plus_usd_per_unit, br(0, 1));
    assert_eq!(cert_e.kappas[0].minus_usd_per_unit, br(39, 4));
    assert_eq!(cert_e.mus[2].plus_usd_per_unit, br(-2, 1));
    assert_eq!(cert_e.mus[2].minus_usd_per_unit, br(-2, 1));
    assert_eq!(
        cert_e.pi_h.valid_range,
        ValidRange {
            lower: Some(br(1999, 1)),
            upper: Some(br(2001, 1)),
        }
    );
    let fixed_scope = CampaignDualScope::FixedAdmittedSequence {
        schedule: FeasibleScheduleRef("sched:plant:seq-01".to_string()),
    };
    assert_ne!(fixed_scope, cert_e.pi_h.scope);

    // Refusals: MoneyCentsQuantized, non-positive delta, negative hours/caps -> FQUARRY-REF-833 exit 4.
    let err_cents = certify_campaign_lp_sensitivities(
        &case_e.problem,
        &br(1, 1),
        SensitivityObjectiveSource::MoneyCentsQuantized,
    )
    .unwrap_err();
    assert_eq!(err_cents.code, FQUARRY_REF_833);
    assert_eq!(err_cents.exit_code, FQUARRY_REF_833_EXIT);

    let err_delta = certify_campaign_lp_sensitivities(
        &case_e.problem,
        &br(0, 1),
        SensitivityObjectiveSource::UnroundedExactWitness,
    )
    .unwrap_err();
    assert_eq!(err_delta.code, FQUARRY_REF_833);

    let mut bad_rhs = case_e.problem.clone();
    bad_rhs.hours_limit = br(-10, 1);
    let err_infeas = solve_campaign_lp(&bad_rhs).unwrap_err();
    assert_eq!(err_infeas.code, FQUARRY_REF_833);
    assert_eq!(err_infeas.exit_code, FQUARRY_REF_833_EXIT);
    assert_eq!(
        solve_campaign_lp_vertices(&bad_rhs).unwrap_err().code,
        FQUARRY_REF_833
    );
}

#[test]
fn plant_ka_02_04_05_and_b2_b1_whiten_domain_evaluators() {
    // KA-AGG-02 open mass balance refuses FQUARRY-REF-117 exit 3.
    let open_ka02 = evaluate_ka_agg_02(&KaAgg02Request {
        feed_dry_st: br(100, 1),
        premium_dry_st: br(60, 1),
        fines_dry_st: br(20, 1),
        loss_dry_st: br(5, 1),
        premium_margin_usd_per_st: br(15, 1),
        fines_carry_usd_per_st: br(2, 1),
        fines_disposal_usd_per_st: br(5, 1),
    })
    .unwrap_err();
    assert_eq!(open_ka02.code, FQUARRY_REF_117);
    assert_eq!(open_ka02.exit_code, FQUARRY_REF_117_EXIT);

    // KA-AGG-04 out-of-range delay_prob refuses cleanly.
    let bad_ka04 = evaluate_ka_agg_04(&KaAgg04Request {
        volume_dry_st: br(100, 1),
        margin_usd_per_st: br(10, 1),
        second_shift_usd: br(100, 1),
        working_capital_usd: br(50, 1),
        delay_prob: br(3, 2),
        delay_cost_usd: br(500, 1),
    })
    .unwrap_err();
    assert_eq!(bad_ka04.code, FQUARRY_REF_439);

    // KA-AGG-05 zero-gain edge when screen is already at or below baseline.
    let zero_gain = evaluate_ka_agg_05(
        &br(400, 1),
        &br(500, 1),
        &br(350, 1),
        &br(400, 1),
        &br(2000, 1),
    )
    .unwrap();
    assert!(zero_gain.effective_gain_tph.is_zero());
    assert!(zero_gain.annual_gain_dry_st.is_zero());

    // Regime slate closure failure refuses FQUARRY-REF-117.
    let open_slate = evaluate_regime_slate_usd_per_h(
        &[br(200, 1), br(100, 1), br(50, 1)],
        &br(18, 1),
        &br(6, 1),
        &br(400, 1),
    )
    .unwrap_err();
    assert_eq!(open_slate.code, FQUARRY_REF_117);

    // Two-world identifiability: matching optimal ranking passes, rank flip refuses FQUARRY-REF-833.
    let w_ok = RegimeWorldValues {
        dry_a: br(5000, 1),
        dry_b: br(4500, 1),
        wet_a: br(3000, 1),
        wet_b: br(4000, 1),
    };
    check_two_world_identifiability(&w_ok, &w_ok).expect("agreeing worlds pass");
    let w_flip = RegimeWorldValues {
        dry_a: br(5000, 1),
        dry_b: br(5200, 1),
        wet_a: br(4200, 1),
        wet_b: br(4000, 1),
    };
    let indet = check_two_world_identifiability(&w_ok, &w_flip).unwrap_err();
    assert_eq!(indet.code, FQUARRY_REF_833);
    assert_eq!(indet.exit_code, FQUARRY_REF_833_EXIT);

    // Arrival-order invalid input refuses FQUARRY-REF-117.
    assert_eq!(
        evaluate_arrival_order(&[br(100, 1)], &[br(50, 1), br(50, 1)], &br(100, 1))
            .unwrap_err()
            .code,
        FQUARRY_REF_117
    );

    // Rank-1 split identifiability: unique passes, ambiguous refuses FQUARRY-REF-833.
    check_rank1_split_identifiability(
        &br(400, 1),
        &br(240, 1),
        &[br(100, 1), br(60, 1)],
        &[br(100, 1), br(60, 1)],
        &br(200, 1),
        &br(200, 1),
    )
    .expect("unique split passes");
    let rank1_err = check_rank1_split_identifiability(
        &br(400, 1),
        &br(240, 1),
        &[br(100, 1), br(60, 1)],
        &[br(80, 1), br(80, 1)],
        &br(200, 1),
        &br(320, 1),
    )
    .unwrap_err();
    assert_eq!(rank1_err.code, FQUARRY_REF_833);

    // Whiten KA-AGG-14 ascending vs DecreasingDiameter permutation + wrong forward + trapped edges.
    let b_asc = vec![vec![br(1, 1), br(1, 2)], vec![br(0, 1), br(1, 2)]];
    let c_asc = vec![br(1, 4), br(4, 5)];
    let f_asc = vec![br(0, 1), br(100, 1)];
    let sol_asc = solve_whiten_triangular(
        &b_asc,
        &c_asc,
        &f_asc,
        WhitenSolveOrder::AscendingBackSubstitution,
    )
    .unwrap();
    let p_dense = solve_whiten_dense(&b_asc, &c_asc, &f_asc).unwrap();
    assert_eq!(sol_asc.product, p_dense);
    assert_eq!(sol_asc.total_product, br(100, 1));

    // DecreasingDiameter permutation digest check: exact match passes, tampered digest fails.
    let perm = vec![1usize, 0usize];
    let perm_dig = compute_permutation_digest(&perm).unwrap();
    let sol_dec = solve_whiten_triangular(
        &b_asc,
        &c_asc,
        &f_asc,
        WhitenSolveOrder::DecreasingDiameter {
            external_to_solver: perm.clone(),
            permutation_digest: perm_dig,
        },
    )
    .unwrap();
    assert_eq!(sol_dec.product, sol_asc.product);

    let bad_perm_dig = solve_whiten_triangular(
        &b_asc,
        &c_asc,
        &f_asc,
        WhitenSolveOrder::DecreasingDiameter {
            external_to_solver: perm,
            permutation_digest: blake3_wire_digest(b"tampered-perm"),
        },
    )
    .unwrap_err();
    assert_eq!(bad_perm_dig.code, FQUARRY_REF_439);

    // Non-bijection permutation refuses FQUARRY-REF-831.
    let bad_bij = vec![0usize, 0usize];
    let bad_bij_dig = compute_permutation_digest(&bad_bij).unwrap();
    let err_bij = solve_whiten_triangular(
        &b_asc,
        &c_asc,
        &f_asc,
        WhitenSolveOrder::DecreasingDiameter {
            external_to_solver: bad_bij,
            permutation_digest: bad_bij_dig,
        },
    )
    .unwrap_err();
    assert_eq!(err_bij.code, FQUARRY_REF_831);
    assert_eq!(err_bij.exit_code, FQUARRY_REF_831_EXIT);

    // Wrong forward recurrence yields raw 250/3 and refuses FQUARRY-REF-117 exit 3.
    let (_raw_p, raw_sum) = compute_whiten_wrong_forward_raw(&b_asc, &c_asc, &f_asc).unwrap();
    assert_eq!(raw_sum, br(250, 3));
    let wf_err = evaluate_whiten_wrong_forward(&b_asc, &c_asc, &f_asc).unwrap_err();
    assert_eq!(wf_err.code, FQUARRY_REF_117);

    // Forced trapped fine (C_0 = 1, B_00 = 1, forced from coarse) refuses FQUARRY-REF-831 in both solvers.
    let c_trapped = vec![br(1, 1), br(2, 3)];
    assert_eq!(
        solve_whiten_triangular(
            &b_asc,
            &c_trapped,
            &f_asc,
            WhitenSolveOrder::AscendingBackSubstitution,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_831
    );
    assert_eq!(
        solve_whiten_dense(&b_asc, &c_trapped, &f_asc)
            .unwrap_err()
            .code,
        FQUARRY_REF_831
    );
}

#[test]
fn plant_conservation_custody_metrology_and_reported_slate_edges() {
    // Negative episode bound refused.
    assert_eq!(
        NumericalConservationAccount::new(
            MassComponentId("dry".to_string()),
            "plant",
            "ep-bad",
            br(-1, 1),
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_117
    );

    // 100,000 * 0.009 kg = 900 kg drift exceeds 1 kg episode bound -> FQUARRY-REF-117.
    let mut drift = NumericalConservationAccount::new(
        MassComponentId("dry".to_string()),
        "plant",
        "ep-drift",
        br(1, 1),
    )
    .unwrap();
    drift
        .record_repeated_residual(&br(9, 1000), 100_000)
        .unwrap();
    assert_eq!(drift.signed_residual_kg, br(900, 1));
    assert!(!drift.custody_closure);
    assert_eq!(
        drift.check_global_closure().unwrap_err().code,
        FQUARRY_REF_117
    );

    // Opposite-sign excursions (+500 / -500) have signed == 0 but abs_sum == 1000 > bound -> FQUARRY-REF-117.
    let mut opp = NumericalConservationAccount::new(
        MassComponentId("dry".to_string()),
        "plant",
        "ep-opp",
        br(1, 1),
    )
    .unwrap();
    opp.record_residual(&br(500, 1)).unwrap();
    opp.record_residual(&br(-500, 1)).unwrap();
    assert!(opp.signed_residual_kg.is_zero());
    assert_eq!(opp.absolute_residual_sum_kg, br(1000, 1));
    assert!(!opp.custody_closure);
    assert_eq!(
        opp.check_global_closure().unwrap_err().code,
        FQUARRY_REF_117
    );

    // CustodyMass subdivide, merge, idempotent retry, negative-stock refusal, and metrology invariance.
    let mut cm = CustodyMass {
        quantum_kg: r(1, 1),
        dry_by_component: vec![
            (MassComponentId("coarse".to_string()), 300),
            (MassComponentId("sand".to_string()), 200),
        ],
        water: 50,
    };
    assert_eq!(cm.total_dry_quanta().unwrap(), 500);
    // Mismatched subdivide refused.
    assert_eq!(
        cm.subdivide_component(
            &MassComponentId("coarse".to_string()),
            MassComponentId("a".to_string()),
            100,
            MassComponentId("b".to_string()),
            150,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_117
    );
    cm.subdivide_component(
        &MassComponentId("coarse".to_string()),
        MassComponentId("a".to_string()),
        120,
        MassComponentId("b".to_string()),
        180,
    )
    .unwrap();
    assert_eq!(cm.total_dry_quanta().unwrap(), 500);

    // Self-merge refused.
    assert_eq!(
        cm.merge_components(
            &MassComponentId("a".to_string()),
            &MassComponentId("a".to_string()),
            MassComponentId("coarse".to_string()),
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_117
    );
    cm.merge_components(
        &MassComponentId("a".to_string()),
        &MassComponentId("b".to_string()),
        MassComponentId("coarse".to_string()),
    )
    .unwrap();
    assert_eq!(cm.total_dry_quanta().unwrap(), 500);

    // Idempotent retry does not double-transfer; overdraft refused.
    let mut seen = BTreeSet::new();
    cm.transfer_idempotent(
        "tx-1",
        &mut seen,
        &MassComponentId("coarse".to_string()),
        MassComponentId("sand".to_string()),
        100,
    )
    .unwrap();
    cm.transfer_idempotent(
        "tx-1",
        &mut seen,
        &MassComponentId("coarse".to_string()),
        MassComponentId("sand".to_string()),
        100,
    )
    .unwrap();
    assert_eq!(cm.total_dry_quanta().unwrap(), 500);
    assert_eq!(
        cm.transfer_idempotent(
            "tx-over",
            &mut seen,
            &MassComponentId("coarse".to_string()),
            MassComponentId("sand".to_string()),
            999,
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_117
    );

    // 500 quanta of 1 kg at 2 cents: a hundredfold uncertainty widens the reported interval and books the same.
    for (sigma, interval) in [(1, (498, 502)), (100, (300, 700))] {
        let booked = book_dry_mass(&cm, 2, &br(sigma, 1)).unwrap();
        assert_eq!((booked.quanta, booked.cash_cents), (500, 1_000));
        assert_eq!(
            booked.interval_kg,
            (br(interval.0, 1), br(interval.1, 1)),
            "sigma {sigma}"
        );
    }
    let met = evaluate_metrology_widening(&cm, 2, &br(1, 1), &br(100, 1)).unwrap();
    assert_eq!(met.custody_delta_quanta, 0);
    assert_eq!(met.cash_delta_cents, 0);
    assert!(evaluate_metrology_widening(&cm, 2, &br(100, 1), &br(100, 1)).is_err());
    assert_eq!(
        book_dry_mass(&cm, 2, &br(0, 1)).unwrap_err().code,
        FQUARRY_REF_117
    );

    // Reported Slate E273: rejects ambiguous "moisture/loss", open dry, open water; accepts closed named + water.
    let bad_bucket = evaluate_reported_slate(
        &br(1_000_000, 1),
        &[
            SlateStream {
                label: "named_products".to_string(),
                dry_st: br(950_000, 1),
            },
            SlateStream {
                label: "moisture/loss".to_string(),
                dry_st: br(50_000, 1),
            },
        ],
        &br(40_000, 1),
        &[br(40_000, 1)],
        true,
    )
    .unwrap_err();
    assert_eq!(bad_bucket.code, FQUARRY_REF_117);

    let open_water = evaluate_reported_slate(
        &br(1_000_000, 1),
        &[
            SlateStream {
                label: "named_products".to_string(),
                dry_st: br(950_000, 1),
            },
            SlateStream {
                label: "pond_fines_dry".to_string(),
                dry_st: br(50_000, 1),
            },
        ],
        &br(40_000, 1),
        &[br(30_000, 1)],
        true,
    )
    .unwrap_err();
    assert_eq!(open_water.code, FQUARRY_REF_117);

    let ok_slate = evaluate_reported_slate(
        &br(1_000_000, 1),
        &[
            SlateStream {
                label: "named_products".to_string(),
                dry_st: br(950_000, 1),
            },
            SlateStream {
                label: "pond_fines_dry".to_string(),
                dry_st: br(50_000, 1),
            },
        ],
        &br(40_000, 1),
        &[br(30_000, 1), br(10_000, 1)],
        true,
    )
    .unwrap();
    assert!(ok_slate.dry_closed);
    assert!(ok_slate.water_closed);
    assert!(ok_slate.diagnostic_only);
}

#[test]
fn plant_refusal_registry_binding_matches_live_registries_refusals_toml() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_registry_rows(&raw)
        .expect("all 8 GATE-PLANT-01 refusal rows match live registry");

    let expected_table = [
        (FQUARRY_REF_117, FQUARRY_REF_117_EXIT),
        (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
        (FQUARRY_REF_830, FQUARRY_REF_830_EXIT),
        (FQUARRY_REF_831, FQUARRY_REF_831_EXIT),
        (FQUARRY_REF_832, FQUARRY_REF_832_EXIT),
        (FQUARRY_REF_833, FQUARRY_REF_833_EXIT),
        (FQUARRY_REF_834, FQUARRY_REF_834_EXIT),
        (FQUARRY_REF_835, FQUARRY_REF_835_EXIT),
    ];
    assert_eq!(REGISTERED_PLANT_REFUSALS, expected_table);

    // Tampered exit code must fail cleanly.
    let tampered_exit = raw.replacen(
        "code = \"FQUARRY-REF-833\"\nstatement = \"Campaign LP infeasible, uncertified or admissible models disagree, exit 4\"\ndefined_in = \"§16.6\"\nkind = \"plant_and_quality\"\nexit = 4",
        "code = \"FQUARRY-REF-833\"\nstatement = \"Campaign LP infeasible, uncertified or admissible models disagree, exit 4\"\ndefined_in = \"§16.6\"\nkind = \"plant_and_quality\"\nexit = 3",
        1,
    );
    assert_ne!(tampered_exit, raw, "target refusal block must match");
    assert_eq!(
        verify_refusal_registry_rows(&tampered_exit)
            .unwrap_err()
            .code,
        FQUARRY_REF_439
    );

    // Missing registered codes must fail cleanly.
    let minimal = "[[refusals]]\ncode = \"FQUARRY-REF-117\"\nexit = 3\n";
    let err = verify_refusal_registry_rows(minimal).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn plant_strict_toml_parser_rejects_floats_and_bad_schema() {
    let float_doc = r#"
schema = "fquarry.gate_plant_01.fixture.v1"
case_id = "PLANT-LP-A"
step_id = "lp-case-a"
case_kind = "campaign_lp"
title = "bad"
synthetic = true
anchor = "a"
derivation = "d"
[inputs]
bad_float = 12.5
[expected]
"#;
    assert_eq!(
        parse_fixture_toml(float_doc, "float_doc").unwrap_err().code,
        FQUARRY_REF_439
    );

    let wrong_schema = r#"
schema = "fquarry.gate_plant_01.fixture.v999"
case_id = "PLANT-LP-A"
step_id = "lp-case-a"
case_kind = "campaign_lp"
title = "bad"
synthetic = true
anchor = "a"
derivation = "d"
[inputs]
[expected]
"#;
    assert_eq!(
        parse_fixture_toml(wrong_schema, "wrong_schema")
            .unwrap_err()
            .code,
        FQUARRY_REF_439
    );
}

fn all_gate_plant_01_steps() -> Vec<String> {
    GATE_PLANT_01_STEP_IDS
        .iter()
        .chain(GATE_PLANT_01_NEGATIVE_CONTROL_IDS.iter())
        .map(|s| (*s).to_string())
        .collect()
}

fn build_gate_plant_01_trust_root_and_bundle(
    step_names: &[String],
    tamper_input_idx: Option<usize>,
    tamper_output_idx: Option<usize>,
) -> (TrustRoot, VerifyBundle) {
    let prod_sk = SigningKey::from_bytes(&[0x51u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x62u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());
    let runner_host = current_runtime_hostname();

    let mut inputs = gate_plant_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_PLANT_01_CUT.to_string(),
    ];
    let expected_outputs =
        rerun_gate_plant_01_v1(&inputs, &argv).expect("BuiltinGatePlant01V1 rerun succeeds");
    assert_eq!(expected_outputs.len(), 21);
    let out_map: BTreeMap<String, _> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps = all_gate_plant_01_steps();
    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_PLANT_01_ROSTER_ID.to_string(),
        steps: all_steps
            .iter()
            .map(|s| VerifierDeclaredStep {
                step: s.clone(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest");
    let expected_steps: Vec<ExpectedStep> = all_steps
        .iter()
        .map(|s| ExpectedStep {
            step: s.clone(),
            expected_cut: GATE_PLANT_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-05-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: runner_host.clone(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: runner_host.clone(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = runner_receipt.identity_digest().expect("runner id");

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_PLANT_01_ID).expect("gate id"),
        scope: "bd-021.05-gate-plant-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_plant_01_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps,
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec![runner_host],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_PLANT_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("gate-plant-01-exact-rational-std".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGatePlant01V1,
        expected_outputs: expected_outputs.clone(),
        require_custody: true,
        require_recomputation: true,
        require_implementation: true,
        require_empirical_measurement: false,
        max_support_level: EvidenceSupportLevel::ExternalDeterministicControl,
    };
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
    let stage_digest = stage.registered_stage.clone();

    let trust_root = TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.to_string(),
        trust_root_id: "bd-021-05-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-plant").expect("verifier"),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-plant").expect("producer"),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-plant").expect("witness"),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };

    if let Some(idx) = tamper_input_idx {
        inputs[idx].digest = blake3_wire_digest(b"tampered-fixture-bytes");
    }
    let mut bundle_outputs = expected_outputs;
    if let Some(idx) = tamper_output_idx {
        bundle_outputs[idx].digest = blake3_wire_digest(b"tampered-output-digest");
    }

    let run_id = "bd-021-05-unit-run".to_string();
    let mut prev = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut steps = Vec::with_capacity(step_names.len());
    for (seq, name) in step_names.iter().enumerate() {
        let mut out_digests = BTreeMap::new();
        if let Some(d) = out_map.get(name) {
            out_digests.insert(name.clone(), d.clone());
        }
        let mut detail = BTreeMap::new();
        detail.insert(
            "cut".to_string(),
            serde_json::Value::String(GATE_PLANT_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: name.clone(),
            world: WorldRef::Replay,
            command: format!("gate-plant-01 --step {name}"),
            argv_digest: blake3_wire_digest(name.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(1),
            output_digests: out_digests,
            detail,
            seq: ExactU128(seq as u128),
            prev: prev.clone(),
        };
        let rec_jcs = to_jcs_bytes(&rec, VERIFY_BUDGET).expect("rec jcs");
        prev = blake3_wire_digest(&rec_jcs);
        steps.push(rec);
    }

    let step_log_head = compute_step_log_head(&steps, VERIFY_BUDGET).expect("step head");
    let inputs_vec_digest =
        blake3_wire_digest(&to_jcs_bytes(&inputs, VERIFY_BUDGET).expect("inputs jcs"));

    let mut witness = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: roster_digest,
        window_start: PosixNanos(1_700_000_000_000_000_000),
        window_end: PosixNanos(1_700_000_060_000_000_000),
        observed_at: PosixNanos(1_700_000_030_000_000_000),
        terminal_position: ExactU128(all_steps.len() as u128),
        information_target: ExactU128(all_steps.len() as u128),
        information_observed: ExactU128(all_steps.len() as u128),
        witness_principal: PrincipalId::new("fquarry-witness-plant").expect("wit"),
        pending_needs: Vec::new(),
        run_id,
        step_log_head,
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };

    let mut bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_PLANT_01_ID).expect("gate"),
        registered_stage: stage_digest,
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload: witness.clone(),
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "cdaab9e000000000000000000000000000000000".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: bundle_outputs,
        producer: PrincipalId::new("fquarry-producer-plant").expect("producer"),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-plant").expect("p"),
                storage: StorageRef("file:///spool/bd-021-05.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("gate-plant-01-exact-rational-std".to_string()),
                derivation: blake3_wire_digest(b"gate-plant-01-exact-2026-12-02"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };

    let content_digest = bundle.compute_content_digest().expect("content digest");
    witness.bundle_content_digest = content_digest;
    let w_pre = witness.signing_preimage().expect("witness preimage");
    witness.signature.signature_hex = hex_encode(&wit_sk.sign(&w_pre).to_bytes());
    bundle.coverage_witness = witness.digest().expect("witness digest");
    bundle.witness_payload = witness;

    bundle.bundle_id = bundle.compute_bundle_id().expect("bundle id");
    let b_pre = bundle.signing_preimage().expect("bundle preimage");
    bundle.signature.signature_hex = hex_encode(&prod_sk.sign(&b_pre).to_bytes());

    (trust_root, bundle)
}

#[test]
fn plant_bd013_verify_bundle_pass_and_mutations_fail() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGatePlant01V1).unwrap(),
        r#"{"kind":"builtin_gate_plant01_v1"}"#
    );
    let all_steps = all_gate_plant_01_steps();
    let (trust_root, bundle) = build_gate_plant_01_trust_root_and_bundle(&all_steps, None, None);

    let report = verify_bundle(&trust_root, &bundle, &VerifyContext::default());
    assert!(
        report.closes_gate(),
        "expected Pass, got {:?}",
        report.verdict()
    );
    assert!(report.synthetic());
    assert_eq!(
        report.granted_support(),
        EvidenceSupportLevel::LocalDeterministicControl
    );
    if let GateVerdict::Pass(proof) = report.verdict() {
        assert!(
            proof
                .independent_rerun()
                .as_str()
                .starts_with("rcpt:verify:")
        );
    } else {
        panic!("expected GateVerdict::Pass");
    }

    // 1. Omitted step fails.
    let omit_steps: Vec<String> = all_steps[..all_steps.len() - 1].to_vec();
    let (tr_omit, b_omit) = build_gate_plant_01_trust_root_and_bundle(&omit_steps, None, None);
    let r_omit = verify_bundle(&tr_omit, &b_omit, &VerifyContext::default());
    assert!(matches!(r_omit.verdict(), GateVerdict::Fail { .. }));

    // 2. Reordered steps fail.
    let mut reord_steps = all_steps.clone();
    reord_steps.swap(0, 1);
    let (tr_reord, b_reord) = build_gate_plant_01_trust_root_and_bundle(&reord_steps, None, None);
    let r_reord = verify_bundle(&tr_reord, &b_reord, &VerifyContext::default());
    assert!(matches!(r_reord.verdict(), GateVerdict::Fail { .. }));

    // 3. Duplicated step fails.
    let mut dup_steps = vec![all_steps[0].clone()];
    dup_steps.extend(all_steps.clone());
    let (tr_dup, b_dup) = build_gate_plant_01_trust_root_and_bundle(&dup_steps, None, None);
    let r_dup = verify_bundle(&tr_dup, &b_dup, &VerifyContext::default());
    assert!(matches!(r_dup.verdict(), GateVerdict::Fail { .. }));

    // 4. Tampered pinned input digest fails.
    let (tr_inp, b_inp) = build_gate_plant_01_trust_root_and_bundle(&all_steps, Some(0), None);
    let r_inp = verify_bundle(&tr_inp, &b_inp, &VerifyContext::default());
    assert!(matches!(r_inp.verdict(), GateVerdict::Fail { .. }));

    // 5. Tampered output digest fails.
    let (tr_out, b_out) = build_gate_plant_01_trust_root_and_bundle(&all_steps, None, Some(0));
    let r_out = verify_bundle(&tr_out, &b_out, &VerifyContext::default());
    assert!(matches!(r_out.verdict(), GateVerdict::Fail { .. }));

    // 6. Disallowed rerun argv fails.
    let bad_argv = rerun_gate_plant_01_v1(
        &gate_plant_01_pinned_inputs(),
        &["--mode".to_string(), "invalid".to_string()],
    );
    assert!(matches!(
        bad_argv,
        Err(VerifyFailure::DisallowedArgument { .. })
    ));
}

#[test]
fn plant_cli_fquarry_verify_bundle_live_subprocess_pass_and_mutated_exit_8() {
    let all_steps = all_gate_plant_01_steps();
    let (trust_root, bundle) = build_gate_plant_01_trust_root_and_bundle(&all_steps, None, None);

    let tmp = tempfile::tempdir().expect("tempdir");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700)).unwrap();
    }
    let root_path = tmp.path().join("trust_root.json");
    fs::write(
        &root_path,
        serde_json::to_vec_pretty(&trust_root).expect("serialize trust root"),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&root_path, fs::Permissions::from_mode(0o600)).unwrap();
    }

    let bin = env!("CARGO_BIN_EXE_fquarry-verify");

    // Positive bundle -> exit 0 + rcpt:verify:<64-hex>
    let pos_path = tmp.path().join("bundle_pos.json");
    fs::write(&pos_path, serde_json::to_vec_pretty(&bundle).unwrap()).unwrap();
    let out = Command::new(bin)
        .args(["bundle", "--trust"])
        .arg(&root_path)
        .arg("--json")
        .arg(&pos_path)
        .output()
        .expect("run fquarry-verify");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let env_json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("valid JSON envelope");
    let receipt = env_json["data"]["verdict"]["Pass"]["independent_rerun"]
        .as_str()
        .expect("receipt string present");
    assert!(receipt.starts_with("rcpt:verify:"));
    assert_eq!(receipt.len(), 76);

    // Mutated bundles (omit, reorder, duplicate) -> exit 8 each.
    let omit_steps: Vec<String> = all_steps[..all_steps.len() - 1].to_vec();
    let (_, b_omit) = build_gate_plant_01_trust_root_and_bundle(&omit_steps, None, None);

    let mut reord_steps = all_steps.clone();
    reord_steps.swap(0, 1);
    let (_, b_reord) = build_gate_plant_01_trust_root_and_bundle(&reord_steps, None, None);

    let mut dup_steps = vec![all_steps[0].clone()];
    dup_steps.extend(all_steps);
    let (_, b_dup) = build_gate_plant_01_trust_root_and_bundle(&dup_steps, None, None);

    for (name, mutated) in [("omit", b_omit), ("reorder", b_reord), ("duplicate", b_dup)] {
        let p = tmp.path().join(format!("bundle_{name}.json"));
        fs::write(&p, serde_json::to_vec_pretty(&mutated).unwrap()).unwrap();
        let m_out = Command::new(bin)
            .args(["bundle", "--trust"])
            .arg(&root_path)
            .arg("--json")
            .arg(&p)
            .output()
            .expect("run mutated fquarry-verify");
        assert_eq!(
            m_out.status.code(),
            Some(8),
            "mutated bundle `{name}` must fail with exit 8"
        );
    }
}
