//! Unit and BD-013 bundle-verification tests for `fquarry-verify::known_answers::cap`
//! (BD-021.02 / `fq-7el`, GATE-CAP-01 M0).

use std::collections::BTreeMap;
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
use fquarry_verify::known_answers::cap::{
    BigRat, CapitalFixture, CashFlowScope, DatedCashFlow, DiscountConvention,
    E020_DAY_ZERO_MUTATION_EXACT_STR, E020_DCF_EXACT_STR, ExactRatio, FQUARRY_REF_104,
    FQUARRY_REF_104_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_440,
    FQUARRY_REF_440_EXIT, GATE_CAP_01_CASE_IDS, GATE_CAP_01_CUT, GATE_CAP_01_FIXTURE_IDS,
    GATE_CAP_01_ID, GATE_CAP_01_MUTATED_CONTROLS, GATE_CAP_01_ROSTER_ID, GATE_CAP_01_STEP_IDS,
    GrowthBasis, compute_annuity_factor_exact, compute_dated_pv_big, compute_dated_pv_exact,
    compute_e020_year_cash_flows, compute_eaa_big, compute_eaa_exact, evaluate_e020_dcf,
    evaluate_ranking_diagnostic, exact_power, gate_cap_01_mutated_controls_digest,
    gate_cap_01_pinned_inputs, load_all_fixtures_from_dir, load_pinned_fixtures,
    reject_unmutated_candidate_claiming_114_07, rerun_gate_cap_01_v1, run_case, run_control,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-cap-01")
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

#[test]
fn exact_rational_powers_for_1_02_1_025_and_1_1_up_to_k_10() {
    let p_base = ExactRatio::new(51, 50).unwrap(); // 1.02
    let c_base = ExactRatio::new(41, 40).unwrap(); // 1.025
    let d_base = ExactRatio::new(11, 10).unwrap(); // 1.1

    assert_eq!(exact_power(p_base, 0).unwrap(), ExactRatio::from_int(1));
    assert_eq!(exact_power(c_base, 0).unwrap(), ExactRatio::from_int(1));
    assert_eq!(exact_power(d_base, 0).unwrap(), ExactRatio::from_int(1));

    // Verify exact rational recurrence base^k == base^(k-1) * base for k = 1..=10.
    let mut p_acc = ExactRatio::from_int(1);
    let mut c_acc = ExactRatio::from_int(1);
    let mut d_acc = ExactRatio::from_int(1);
    for k in 1..=10u32 {
        p_acc = p_acc.checked_mul(p_base).unwrap();
        c_acc = c_acc.checked_mul(c_base).unwrap();
        d_acc = d_acc.checked_mul(d_base).unwrap();
        assert_eq!(exact_power(p_base, k).unwrap(), p_acc);
        assert_eq!(exact_power(c_base, k).unwrap(), c_acc);
        assert_eq!(exact_power(d_base, k).unwrap(), d_acc);
    }

    assert_eq!(
        exact_power(p_base, 10).unwrap(),
        ExactRatio::parse_canonical("119042423827613001/97656250000000000").unwrap()
    );
    assert_eq!(
        exact_power(c_base, 10).unwrap(),
        ExactRatio::parse_canonical("13422659310152401/10485760000000000").unwrap()
    );
    assert_eq!(
        exact_power(d_base, 10).unwrap(),
        ExactRatio::parse_canonical("25937424601/10000000000").unwrap()
    );
}

#[test]
fn all_four_disk_and_pinned_fixtures_pass_identically() {
    let disk = load_all_fixtures_from_dir(&fixtures_dir()).expect("load 4 disk fixtures");
    let pinned = load_pinned_fixtures().expect("load 4 pinned fixtures");
    assert_eq!(disk.len(), GATE_CAP_01_FIXTURE_IDS.len());
    assert_eq!(pinned.len(), GATE_CAP_01_FIXTURE_IDS.len());

    for &fid in &GATE_CAP_01_FIXTURE_IDS {
        assert_eq!(disk[fid].raw_digest, pinned[fid].raw_digest);
    }

    for (idx, &step_id) in GATE_CAP_01_STEP_IDS.iter().enumerate() {
        assert_eq!(disk[step_id].case_id, GATE_CAP_01_CASE_IDS[idx]);
        let r_disk = run_case(&disk[step_id], GATE_CAP_01_CUT).unwrap();
        let r_pin = run_case(&pinned[step_id], GATE_CAP_01_CUT).unwrap();
        assert_eq!(r_disk, r_pin);
    }
    for &ctrl_id in &GATE_CAP_01_MUTATED_CONTROLS {
        let r_disk = run_control(ctrl_id, &disk, GATE_CAP_01_CUT).unwrap();
        let r_pin = run_control(ctrl_id, &pinned, GATE_CAP_01_CUT).unwrap();
        assert_eq!(r_disk, r_pin);
    }
}

#[test]
fn e020_dcf_reproduces_104_07m_exact_cents_and_all_10_year_cash_flows() {
    let fixtures = load_pinned_fixtures().unwrap();
    let dcf = &fixtures["e020-dcf"];
    assert!(!dcf.is_mutation_diagnostic);

    let inputs = dcf.e020_inputs.as_ref().unwrap();
    let eval = evaluate_e020_dcf(inputs, dcf.discount_convention, dcf.growth_basis).unwrap();
    assert_eq!(eval.npv.to_canonical_string(), E020_DCF_EXACT_STR);
    assert_eq!(eval.npv_display_m, "104.07");
    assert_eq!(eval.npv_display_4dp, "104.0692");
    assert_eq!(eval.npv_display_6dp, "104.069166");
    assert_eq!(eval.npv_cents, 10_406_916_620);

    // Check every single year 1..=10 cash flow display matches fq-7el verbatim.
    let expected_year_6dp = [
        "18.000000",
        "18.280000",
        "18.562600",
        "18.847777",
        "19.135506",
        "19.425758",
        "19.718504",
        "20.013711",
        "20.311343",
        "12.611362",
    ];
    let flows = compute_e020_year_cash_flows(inputs).unwrap();
    assert_eq!(flows.len(), 11);
    assert_eq!(flows[0].year, 0);
    assert_eq!(flows[0].amount_m, ExactRatio::from_int(-10));
    for (idx, &exp_6dp) in expected_year_6dp.iter().enumerate() {
        let cf = &flows[idx + 1];
        assert_eq!(cf.year, (idx + 1) as u32);
        assert_eq!(cf.display_6dp.as_deref(), Some(exp_6dp));
    }

    // Confirm BigRat PV agrees with ExactRatio PV bit-for-bit.
    let big_flows: Vec<BigRat> = flows
        .iter()
        .map(|f| BigRat::from_exact_ratio(f.amount_m))
        .collect();
    let big_pv = compute_dated_pv_big(
        &big_flows,
        &BigRat::from_ratio(1, 10).unwrap(),
        DiscountConvention::EndYear,
    )
    .unwrap();
    assert_eq!(big_pv.to_exact_ratio().unwrap(), eval.npv);
    assert_eq!(big_pv.round_half_even_dp(2).unwrap(), "104.07");
}

#[test]
fn e020_land_and_day_zero_mutation_diagnostics_and_114_07_unmutated_rejection() {
    let fixtures = load_pinned_fixtures().unwrap();

    // Land variant (+$5.78M PV -> $109.85M, $109,852,315.54)
    let land_res = run_case(&fixtures["e020-land"], GATE_CAP_01_CUT).unwrap();
    assert!(!land_res.is_mutation_diagnostic);
    assert_eq!(
        land_res.npv_exact_ratio,
        "18235431370605957218677/165999517446400000000"
    );
    assert_eq!(land_res.npv_display_m, "109.85");
    assert_eq!(land_res.npv_cents, 10_985_231_554);

    // Day-zero omission mutation diagnostic ($114.07M, labelled diagnostic, plus $119.85M)
    let mut_res = run_case(&fixtures["e020-day-zero-mutation"], GATE_CAP_01_CUT).unwrap();
    assert!(mut_res.is_mutation_diagnostic);
    assert_eq!(mut_res.npv_exact_ratio, E020_DAY_ZERO_MUTATION_EXACT_STR);
    assert_eq!(mut_res.npv_display_m, "114.07");
    assert_eq!(mut_res.npv_cents, 11_406_916_620);

    // ADJ-X2-3: reporting $114.07M as the answer of the unmutated E020 fixture MUST fail!
    let mut_ratio = ExactRatio::parse_canonical(E020_DAY_ZERO_MUTATION_EXACT_STR).unwrap();
    let err = reject_unmutated_candidate_claiming_114_07(mut_ratio, &fixtures["e020-dcf"])
        .expect_err("reporting $114.07M on unmutated E020 must refuse");
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);

    // Reporting the true E020 answer ($104.07M exact) passes.
    let true_ratio = ExactRatio::parse_canonical(E020_DCF_EXACT_STR).unwrap();
    reject_unmutated_candidate_claiming_114_07(true_ratio, &fixtures["e020-dcf"]).unwrap();
}

#[test]
fn mutated_controls_drop_closure_and_move_day_zero_are_distinct_from_104_07() {
    let fixtures = load_pinned_fixtures().unwrap();

    let drop_c = run_control("mutation-drop-closure", &fixtures, GATE_CAP_01_CUT).unwrap();
    assert_eq!(drop_c.actual_refusal, FQUARRY_REF_439);
    assert_eq!(drop_c.actual_exit, FQUARRY_REF_439_EXIT);
    assert_eq!(
        drop_c.observed_npv_exact_ratio.as_deref(),
        Some("17787431370605957218677/165999517446400000000")
    );
    assert_eq!(drop_c.observed_npv_display_m.as_deref(), Some("107.15"));

    let move_d0 = run_control("mutation-move-day-zero", &fixtures, GATE_CAP_01_CUT).unwrap();
    assert_eq!(move_d0.actual_refusal, FQUARRY_REF_439);
    assert_eq!(move_d0.actual_exit, FQUARRY_REF_439_EXIT);
    assert_eq!(
        move_d0.observed_npv_exact_ratio.as_deref(),
        Some("17426340022829957218677/165999517446400000000")
    );
    assert_eq!(move_d0.observed_npv_display_m.as_deref(), Some("104.98"));
}

#[test]
fn b8_terminal_vs_rail_ranking_diagnostic_reverses_and_refuses_ref_440() {
    let fixtures = load_pinned_fixtures().unwrap();
    let rank_fix = &fixtures["b8-terminal-vs-rail-diagnostic"];
    let diag = evaluate_ranking_diagnostic(rank_fix).unwrap();

    assert_eq!(diag.raw_npv_leader, "rail_yard");
    assert_eq!(diag.eaa_leader, "terminal");
    assert!(diag.rank_reverses_under_eaa);
    assert_eq!(diag.rail_minus_terminal_raw_npv_display_m, "0.02");
    assert_eq!(
        diag.terminal_eaa_lead_ratio.to_canonical_string(),
        "907315732677/3296658455185"
    );
    assert_eq!(diag.terminal_eaa_lead_pct_1dp, "27.5");

    let term = diag
        .options
        .iter()
        .find(|o| o.option_id == "terminal")
        .unwrap();
    let rail = diag
        .options
        .iter()
        .find(|o| o.option_id == "rail_yard")
        .unwrap();
    let expand = diag
        .options
        .iter()
        .find(|o| o.option_id == "expand")
        .unwrap();
    assert_eq!(term.npv_display_m, "2.75");
    assert_eq!(term.eaa_display_4dp, "0.7258");
    assert_eq!(term.npv_over_capex_display_4dp, "0.3439");
    assert_eq!(rail.npv_display_m, "2.77");
    assert_eq!(rail.eaa_display_4dp, "0.5692");
    assert_eq!(rail.npv_over_capex_display_4dp, "0.1847");
    assert_eq!(expand.npv_display_m, "3.54");
    assert_eq!(expand.eaa_display_4dp, "0.8122");
    assert_eq!(expand.npv_over_capex_display_4dp, "0.2948");

    // Ranking refuses FQUARRY-REF-440 (exit 4) while common service/closure/repeatability basis is absent.
    let err = diag
        .ranking_disposition
        .expect_err("unequal-life ranking without common basis must refuse");
    assert_eq!(err.code, FQUARRY_REF_440);
    assert_eq!(err.exit_code, FQUARRY_REF_440_EXIT);

    // Control wrapper also verifies FQUARRY-REF-440 (exit 4).
    let ctrl = run_control("ranking-diagnostic", &fixtures, GATE_CAP_01_CUT).unwrap();
    assert_eq!(ctrl.actual_refusal, FQUARRY_REF_440);
    assert_eq!(ctrl.actual_exit, FQUARRY_REF_440_EXIT);

    // Supplying all three common-basis predicates allows ranking to resolve to `terminal`.
    let mut with_basis = rank_fix.clone();
    with_basis.common_service_basis_supplied = true;
    with_basis.closure_basis_supplied = true;
    with_basis.repeatability_basis_supplied = true;
    let resolved = evaluate_ranking_diagnostic(&with_basis).unwrap();
    assert_eq!(resolved.ranking_disposition.unwrap(), "terminal");
}

#[test]
fn dated_cash_pv_and_display_half_even_rounding_applied_once() {
    // Half-even tie boundaries at 2 decimals (applied once on exact rational):
    assert_eq!(
        ExactRatio::new(1, 200)
            .unwrap()
            .round_half_even_dp(2)
            .unwrap(),
        "0.00"
    ); // 0.005 -> 0.00 (even)
    assert_eq!(
        ExactRatio::new(3, 200)
            .unwrap()
            .round_half_even_dp(2)
            .unwrap(),
        "0.02"
    ); // 0.015 -> 0.02 (even)
    assert_eq!(
        ExactRatio::new(-5, 200)
            .unwrap()
            .round_half_even_dp(2)
            .unwrap(),
        "-0.02"
    ); // -0.025 -> -0.02 (even)
    assert_eq!(
        ExactRatio::new(-7, 200)
            .unwrap()
            .round_half_even_dp(2)
            .unwrap(),
        "-0.04"
    ); // -0.035 -> -0.04 (even)

    // Sum two flows each ending in exact 0.005: summing exact gives 0.01 (not 0.00 + 0.00 = 0.00).
    let flows = vec![
        DatedCashFlow {
            year: 0,
            scope: CashFlowScope::DayZeroDevelopment,
            amount_m: ExactRatio::new(1, 200).unwrap(),
            display_6dp: None,
        },
        DatedCashFlow {
            year: 1,
            scope: CashFlowScope::OperatingAndSustaining,
            amount_m: ExactRatio::new(11, 2000).unwrap(), // 0.0055 / 1.1 = 0.005 exact
            display_6dp: None,
        },
    ];
    let pv = compute_dated_pv_exact(
        &flows,
        ExactRatio::new(1, 10).unwrap(),
        DiscountConvention::EndYear,
    )
    .unwrap();
    assert_eq!(pv, ExactRatio::new(1, 100).unwrap());
    assert_eq!(pv.round_half_even_dp(2).unwrap(), "0.01");

    // Non-EndYear convention refuses FQUARRY-REF-440 (exit 4) before arithmetic.
    let err = compute_dated_pv_exact(
        &flows,
        ExactRatio::new(1, 10).unwrap(),
        DiscountConvention::MidYear,
    )
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_440);
    assert_eq!(err.exit_code, FQUARRY_REF_440_EXIT);

    // Annuity factor & EAA agreement between ExactRatio and BigRat.
    let r = ExactRatio::new(1, 10).unwrap();
    let af_exact = compute_annuity_factor_exact(r, 5).unwrap();
    let eaa_exact = compute_eaa_exact(ExactRatio::new(443_122, 161_051).unwrap(), r, 5).unwrap();
    let eaa_big = compute_eaa_big(
        &BigRat::from_ratio(443_122, 161_051).unwrap(),
        &BigRat::from_ratio(1, 10).unwrap(),
        5,
    )
    .unwrap();
    // AF(1/10, 5) = 10 * (11^5 - 10^5) / 11^5 = 610,510 / 161,051 exactly.
    assert_eq!(af_exact, ExactRatio::new(610_510, 161_051).unwrap());
    assert_eq!(eaa_big.to_exact_ratio().unwrap(), eaa_exact);
}

#[test]
fn zero_denominator_and_overflowing_ratio_refuse_fquarry_ref_104_exit_3() {
    let e_zero = ExactRatio::new(10, 0).unwrap_err();
    assert_eq!(e_zero.code, FQUARRY_REF_104);
    assert_eq!(e_zero.exit_code, FQUARRY_REF_104_EXIT);

    let e_parse_zero = ExactRatio::parse_canonical("5/0").unwrap_err();
    assert_eq!(e_parse_zero.code, FQUARRY_REF_104);
    assert_eq!(e_parse_zero.exit_code, FQUARRY_REF_104_EXIT);

    let e_non_red = ExactRatio::parse_canonical("2/4").unwrap_err();
    assert_eq!(e_non_red.code, FQUARRY_REF_104);
    assert_eq!(e_non_red.exit_code, FQUARRY_REF_104_EXIT);

    let e_div0 = ExactRatio::from_int(7)
        .checked_div(ExactRatio::from_int(0))
        .unwrap_err();
    assert_eq!(e_div0.code, FQUARRY_REF_104);
    assert_eq!(e_div0.exit_code, FQUARRY_REF_104_EXIT);

    let e_overflow = exact_power(ExactRatio::new(51, 50).unwrap(), 25).unwrap_err();
    assert_eq!(e_overflow.code, FQUARRY_REF_104);
    assert_eq!(e_overflow.exit_code, FQUARRY_REF_104_EXIT);

    let e_big_zero = BigRat::from_ratio(1, 0).unwrap_err();
    assert_eq!(e_big_zero.code, FQUARRY_REF_104);
    assert_eq!(e_big_zero.exit_code, FQUARRY_REF_104_EXIT);

    let e_big_div0 = BigRat::one().div(&BigRat::zero()).unwrap_err();
    assert_eq!(e_big_div0.code, FQUARRY_REF_104);
    assert_eq!(e_big_div0.exit_code, FQUARRY_REF_104_EXIT);
}

#[test]
fn fixture_loader_rejects_missing_discount_convention_growth_basis_or_anchor() {
    let base_raw = std::fs::read_to_string(fixtures_dir().join("e020-dcf.toml")).unwrap();

    // 1. Missing discount_convention -> FQUARRY-REF-440 (exit 4)
    let no_conv = base_raw.replace("discount_convention = \"EndYear\"\n", "");
    let err_conv = CapitalFixture::parse_toml(&no_conv).unwrap_err();
    assert_eq!(err_conv.code, FQUARRY_REF_440);
    assert_eq!(err_conv.exit_code, FQUARRY_REF_440_EXIT);

    // 2. Missing growth_basis -> FQUARRY-REF-440 (exit 4)
    let no_growth = base_raw.replace("growth_basis = \"AnnualCompoundedFromYear1Base\"\n", "");
    let err_growth = CapitalFixture::parse_toml(&no_growth).unwrap_err();
    assert_eq!(err_growth.code, FQUARRY_REF_440);
    assert_eq!(err_growth.exit_code, FQUARRY_REF_440_EXIT);

    // 3. Missing / empty anchors -> FQUARRY-REF-440 (exit 4)
    let start_anchors = base_raw.find("anchors = [").unwrap();
    let end_anchors = base_raw[start_anchors..].find(']').unwrap() + start_anchors + 1;
    let empty_anchors = format!(
        "{}anchors = []{}",
        &base_raw[..start_anchors],
        &base_raw[end_anchors..]
    );
    let err_anchors = CapitalFixture::parse_toml(&empty_anchors).unwrap_err();
    assert_eq!(err_anchors.code, FQUARRY_REF_440);
    assert_eq!(err_anchors.exit_code, FQUARRY_REF_440_EXIT);

    // 4. Missing anchors key completely -> FQUARRY-REF-440 (exit 4)
    let removed_anchors = format!("{}{}", &base_raw[..start_anchors], &base_raw[end_anchors..]);
    let err_no_anchors = CapitalFixture::parse_toml(&removed_anchors).unwrap_err();
    assert_eq!(err_no_anchors.code, FQUARRY_REF_440);
    assert_eq!(err_no_anchors.exit_code, FQUARRY_REF_440_EXIT);

    // 5. E020 evaluation rejects mismatched GrowthBasis before arithmetic -> FQUARRY-REF-440 (exit 4)
    let fixtures = load_pinned_fixtures().unwrap();
    let err_gb = evaluate_e020_dcf(
        fixtures["e020-dcf"].e020_inputs.as_ref().unwrap(),
        DiscountConvention::EndYear,
        GrowthBasis::ExplicitDatedCashFlows,
    )
    .unwrap_err();
    assert_eq!(err_gb.code, FQUARRY_REF_440);
    assert_eq!(err_gb.exit_code, FQUARRY_REF_440_EXIT);
}

// ============================================================================
// BD-013 VerifyBundle integration tests for RegisteredEntryPoint::BuiltinGateCap01V1
// ============================================================================

fn sign_test_witness(witness: &mut CoverageWitness, sk: &SigningKey, key_id: &str) {
    let preimage = witness.signing_preimage().expect("witness preimage");
    let sig = sk.sign(&preimage);
    witness.signature = BundleSignature {
        algorithm: "ed25519".to_string(),
        key_id: key_id.to_string(),
        signature_hex: hex_encode(&sig.to_bytes()),
    };
}

fn sign_test_bundle(bundle: &mut VerifyBundle, sk: &SigningKey, key_id: &str) {
    bundle.bundle_id = bundle.compute_bundle_id().expect("bundle_id");
    let preimage = bundle.signing_preimage().expect("bundle preimage");
    let sig = sk.sign(&preimage);
    bundle.signature = BundleSignature {
        algorithm: "ed25519".to_string(),
        key_id: key_id.to_string(),
        signature_hex: hex_encode(&sig.to_bytes()),
    };
}

fn step_exit_and_refusal(step: &str) -> (ExitCode, Option<String>) {
    match step {
        "mutation-drop-closure" | "mutation-move-day-zero" => (
            ExitCode::VerificationFailure,
            Some(FQUARRY_REF_439.to_string()),
        ),
        "ranking-diagnostic" => (ExitCode::Degraded, Some(FQUARRY_REF_440.to_string())),
        _ => (ExitCode::Ok, None),
    }
}

fn build_chain_steps(
    names: &[&str],
    run_id: &str,
    roster_digest: &fquarry_wire::WireDigest,
    outputs_by_name: &BTreeMap<String, fquarry_wire::WireDigest>,
) -> Vec<VerifierStepRecord> {
    let mut prev = compute_genesis_prev(run_id, roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut recs = Vec::with_capacity(names.len());
    for (idx, &name) in names.iter().enumerate() {
        let mut detail = BTreeMap::new();
        detail.insert(
            "cut".to_string(),
            serde_json::Value::String(GATE_CAP_01_CUT.to_string()),
        );
        let mut out_digests = BTreeMap::new();
        if let Some(d) = outputs_by_name.get(name) {
            out_digests.insert(name.to_string(), d.clone());
        }
        let (exit_code, refusal_code) = step_exit_and_refusal(name);
        let rec = VerifierStepRecord {
            run_id: run_id.to_string(),
            step: name.to_string(),
            world: WorldRef::Replay,
            command: format!("gate-cap-01 --step {name}"),
            argv_digest: blake3_wire_digest(name.as_bytes()),
            exit_code,
            refusal_code,
            duration_ms: ExactU128(1),
            output_digests: out_digests,
            detail,
            seq: ExactU128(idx as u128),
            prev: prev.clone(),
        };
        let jcs = rec.canonical_jcs_bytes(VERIFY_BUDGET).expect("step jcs");
        prev = blake3_wire_digest(&jcs);
        recs.push(rec);
    }
    recs
}

struct GateCapFixtureHarness {
    trust_root: TrustRoot,
    bundle: VerifyBundle,
    producer_sk: SigningKey,
    witness_sk: SigningKey,
    roster_digest: fquarry_wire::WireDigest,
}

fn build_gate_cap_01_harness() -> GateCapFixtureHarness {
    let producer_sk = SigningKey::from_bytes(&[0x43u8; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x54u8; 32]);
    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-02-clean-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "rch-worker-01.local".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "rch-worker-01.local".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner id");

    let inputs = gate_cap_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_CAP_01_CUT.to_string(),
    ];
    let expected_outputs: Vec<OutputDigest> =
        rerun_gate_cap_01_v1(&inputs, &argv).expect("deterministic GATE-CAP-01 rerun");
    assert_eq!(
        expected_outputs.len(),
        GATE_CAP_01_STEP_IDS.len() + GATE_CAP_01_MUTATED_CONTROLS.len()
    );
    let outputs_by_name: BTreeMap<String, fquarry_wire::WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps: Vec<&str> = GATE_CAP_01_STEP_IDS
        .iter()
        .chain(GATE_CAP_01_MUTATED_CONTROLS.iter())
        .copied()
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_CAP_01_ROSTER_ID.to_string(),
        steps: all_steps
            .iter()
            .map(|&s| VerifierDeclaredStep {
                step: s.to_string(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&roster, VERIFY_BUDGET).expect("roster digest");
    let expected_steps: Vec<ExpectedStep> = all_steps
        .iter()
        .map(|&s| {
            let (ec, _) = step_exit_and_refusal(s);
            ExpectedStep {
                step: s.to_string(),
                expected_cut: GATE_CAP_01_CUT.to_string(),
                expected_world: Some(WorldRef::Replay),
                expected_exit_code: Some(ec),
            }
        })
        .collect();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_CAP_01_ID).unwrap(),
        scope: "bd-021.02-gate-cap-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_cap_01_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps,
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["rch-worker-01.local".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_CAP_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("b8-money-checks-python3-I".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateCap01V1,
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
        trust_root_id: "gate-cap-01-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-cap").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-cap").unwrap(),
            key_id: "prod-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-cap").unwrap(),
            key_id: "wit-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };

    let run_id = "gate-cap-01-run-001";
    let steps = build_chain_steps(&all_steps, run_id, &roster_digest, &outputs_by_name);
    let step_log_head = compute_step_log_head(&steps, VERIFY_BUDGET).expect("head");
    let pinned_inputs_digest = blake3_wire_digest(&to_jcs_bytes(&inputs, VERIFY_BUDGET).unwrap());

    let mut witness_payload = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: roster_digest.clone(),
        window_start: PosixNanos(1_700_000_000_000_000_000),
        window_end: PosixNanos(1_700_000_060_000_000_000),
        observed_at: PosixNanos(1_700_000_030_000_000_000),
        terminal_position: ExactU128(all_steps.len() as u128),
        information_target: ExactU128(all_steps.len() as u128),
        information_observed: ExactU128(all_steps.len() as u128),
        witness_principal: PrincipalId::new("fquarry-witness-cap").unwrap(),
        pending_needs: Vec::new(),
        run_id: run_id.to_string(),
        step_log_head,
        bundle_content_digest: blake3_wire_digest(b"placeholder"),
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "wit-key-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };

    let mut bundle = VerifyBundle {
        schema: "fquarry.verify_bundle.v1".to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_CAP_01_ID).unwrap(),
        registered_stage: stage.registered_stage.clone(),
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload: witness_payload.clone(),
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "0123456789abcdef0123456789abcdef01234567".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify-m0")),
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: expected_outputs,
        producer: PrincipalId::new("fquarry-producer-cap").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-cap").unwrap(),
                storage: StorageRef("file:///spool/gate-cap-01.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("b8-money-checks-python3-I".to_string()),
                derivation: blake3_wire_digest(b"b8-dcf-oracle"),
            },
        ],
        runner: runner_receipt,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-key-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };
    witness_payload.bundle_content_digest = bundle.compute_content_digest().expect("content");
    sign_test_witness(&mut witness_payload, &witness_sk, "wit-key-1");
    bundle.coverage_witness = witness_payload.digest().expect("witness digest");
    bundle.witness_payload = witness_payload;
    sign_test_bundle(&mut bundle, &producer_sk, "prod-key-1");

    GateCapFixtureHarness {
        trust_root,
        bundle,
        producer_sk,
        witness_sk,
        roster_digest,
    }
}

#[test]
fn bd013_verify_bundle_passes_gate_cap_01_and_refuses_omitted_or_reordered_step() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateCap01V1).unwrap(),
        r#"{"kind":"builtin_gate_cap01_v1"}"#
    );
    let h = build_gate_cap_01_harness();
    let report = verify_bundle(&h.trust_root, &h.bundle, &VerifyContext::default());
    assert!(
        report.closes_gate(),
        "expected sealed Pass for GATE-CAP-01, got {:?}",
        report.verdict()
    );
    assert!(report.synthetic());

    let outputs_by_name: BTreeMap<String, fquarry_wire::WireDigest> = h
        .bundle
        .outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let all_steps: Vec<&str> = GATE_CAP_01_STEP_IDS
        .iter()
        .chain(GATE_CAP_01_MUTATED_CONTROLS.iter())
        .copied()
        .collect();

    // Mutated 1: omit e020-day-zero-mutation -> Fail (exit 8)
    let mut omitted = h.bundle.clone();
    let omit_names: Vec<&str> = all_steps
        .iter()
        .copied()
        .filter(|&s| s != "e020-day-zero-mutation")
        .collect();
    omitted.steps = build_chain_steps(
        &omit_names,
        "gate-cap-01-run-001",
        &h.roster_digest,
        &outputs_by_name,
    );
    omitted.witness_payload.step_log_head =
        compute_step_log_head(&omitted.steps, VERIFY_BUDGET).unwrap();
    omitted.witness_payload.bundle_content_digest = omitted.compute_content_digest().unwrap();
    sign_test_witness(&mut omitted.witness_payload, &h.witness_sk, "wit-key-1");
    omitted.coverage_witness = omitted.witness_payload.digest().unwrap();
    sign_test_bundle(&mut omitted, &h.producer_sk, "prod-key-1");
    let r_omit = verify_bundle(&h.trust_root, &omitted, &VerifyContext::default());
    assert!(matches!(
        r_omit.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Mutated 2: reorder e020-dcf and e020-land -> Fail (exit 8)
    let mut reordered = h.bundle.clone();
    let mut reord_names = all_steps.clone();
    reord_names.swap(0, 1);
    reordered.steps = build_chain_steps(
        &reord_names,
        "gate-cap-01-run-001",
        &h.roster_digest,
        &outputs_by_name,
    );
    reordered.witness_payload.step_log_head =
        compute_step_log_head(&reordered.steps, VERIFY_BUDGET).unwrap();
    reordered.witness_payload.bundle_content_digest = reordered.compute_content_digest().unwrap();
    sign_test_witness(&mut reordered.witness_payload, &h.witness_sk, "wit-key-1");
    reordered.coverage_witness = reordered.witness_payload.digest().unwrap();
    sign_test_bundle(&mut reordered, &h.producer_sk, "prod-key-1");
    let r_reord = verify_bundle(&h.trust_root, &reordered, &VerifyContext::default());
    assert!(matches!(
        r_reord.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));
}
