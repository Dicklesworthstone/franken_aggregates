//! Unit and BD-013 bundle-verification tests for `fquarry-verify::known_answers::acct`
//! (BD-021.01 / `fq-0c6`, GATE-ACCT-01 M0 16/16).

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
use fquarry_verify::known_answers::acct::{
    AttributionDisposition, EstimateDisposition, EstimateRevisionRecord, ExactRatio,
    FQUARRY_REF_102, FQUARRY_REF_102_EXIT, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FQUARRY_REF_438,
    FQUARRY_REF_438_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_853,
    FQUARRY_REF_853_EXIT, GATE_ACCT_01_CASE_IDS, GATE_ACCT_01_CUT, GATE_ACCT_01_ID,
    GATE_ACCT_01_NEGATIVE_CONTROLS, GATE_ACCT_01_ROSTER_ID, GATE_ACCT_01_STEP_IDS, KatFixture,
    RationalInterval, RoundingRule, SeveranceEvent, SeveranceEventKind, SeveranceTrigger,
    SeveranceTriggerLedger, SurveyPostingBasis, allocate_largest_remainder, book_survey,
    check_stripping_phase_identity, classify_same_sign_series, compute_aro_posted_balance_terminal,
    compute_aro_schedule, compute_ca_reg1628_measure, compute_freight_and_sales_tax,
    compute_gaussian_update, compute_intersegment_transfer, compute_irc_613_depletion,
    compute_overhead_absorption, compute_prospective_depletion, evaluate_survey_posting_gate,
    gate_acct_01_mutated_controls_digest, gate_acct_01_pinned_inputs, load_pinned_roster,
    load_roster_from_dir, printed_value_interval, ratio_band_from_intervals, rerun_gate_acct_01_v1,
    round_sqrt_ratio_dp, round_usd_to_cents, run_case, run_negative_control,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-acct-01")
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
fn all_16_disk_and_pinned_fixtures_pass_identically() {
    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("load 16 disk fixtures");
    let pinned_roster = load_pinned_roster().expect("load 16 pinned fixtures");
    assert_eq!(disk_roster.len(), 16);
    assert_eq!(pinned_roster.len(), 16);

    for (idx, (disk, pinned)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(disk.step_id, GATE_ACCT_01_STEP_IDS[idx]);
        assert_eq!(disk.case_id, GATE_ACCT_01_CASE_IDS[idx]);
        assert_eq!(disk.raw_digest, pinned.raw_digest);

        let disk_res = run_case(disk, GATE_ACCT_01_CUT)
            .unwrap_or_else(|e| panic!("disk case {} failed: {e}", disk.case_id));
        let pinned_res = run_case(pinned, GATE_ACCT_01_CUT)
            .unwrap_or_else(|e| panic!("pinned case {} failed: {e}", pinned.case_id));
        assert_eq!(disk_res, pinned_res);
    }
}

#[test]
fn all_11_registered_negative_controls_trigger_exact_refusal_and_exit() {
    let roster = load_roster_from_dir(&fixtures_dir()).expect("load fixtures");
    let by_step: BTreeMap<String, KatFixture> =
        roster.into_iter().map(|f| (f.step_id.clone(), f)).collect();

    let expected_codes = [
        (
            "kat-agg-01-unfloored",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
        (
            "kat-agg-01-tx-half-even",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
        ("kat-agg-04-plug", FQUARRY_REF_853, FQUARRY_REF_853_EXIT),
        (
            "kat-agg-05-duplicate-phase",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
        (
            "kat-agg-07-lithology-only",
            FQUARRY_REF_438,
            FQUARRY_REF_438_EXIT,
        ),
        (
            "kat-agg-08-posted-drift",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
        (
            "kat-agg-08-flat-charge",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
        ("kat-agg-14-226.800", FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
        (
            "kat-agg-15-unknown-imposition",
            FQUARRY_REF_438,
            FQUARRY_REF_438_EXIT,
        ),
        ("missing-basis", FQUARRY_REF_104, FQUARRY_REF_104_EXIT),
        ("zero-denominator", FQUARRY_REF_104, FQUARRY_REF_104_EXIT),
    ];
    assert_eq!(expected_codes.len(), GATE_ACCT_01_NEGATIVE_CONTROLS.len());

    for (ctrl_id, exp_code, exp_exit) in expected_codes {
        let res = run_negative_control(ctrl_id, &by_step, GATE_ACCT_01_CUT)
            .unwrap_or_else(|e| panic!("negative control `{ctrl_id}` failed: {e}"));
        assert_eq!(res.actual_refusal, exp_code);
        assert_eq!(res.actual_exit, exp_exit);
    }
}

#[test]
fn largest_remainder_allocator_conservation_tie_order_and_zero_weight_waste() {
    // Pool conservation & tie-break strictly by roster index (index 0 before 1 before 2).
    let tie = allocate_largest_remainder(100, &[1, 1, 1]).unwrap();
    assert_eq!(tie, vec![34, 33, 33]);
    assert_eq!(tie.iter().sum::<i128>(), 100);

    let two_leftover = allocate_largest_remainder(101, &[1, 1, 1]).unwrap();
    assert_eq!(two_leftover, vec![34, 34, 33]);

    // Zero-weight waste entry always receives 0 even when remainders tie.
    let with_waste = allocate_largest_remainder(100, &[1, 0, 1, 1, 0]).unwrap();
    assert_eq!(with_waste, vec![34, 0, 33, 33, 0]);
    assert_eq!(with_waste[1], 0);
    assert_eq!(with_waste[4], 0);

    // Zero total weight or negative pool refuses FQUARRY-REF-104 (exit 3).
    let err_zero = allocate_largest_remainder(100, &[0, 0]).unwrap_err();
    assert_eq!(err_zero.code, FQUARRY_REF_104);
    assert_eq!(err_zero.exit_code, FQUARRY_REF_104_EXIT);
    let err_neg = allocate_largest_remainder(-1, &[1]).unwrap_err();
    assert_eq!(err_neg.code, FQUARRY_REF_104);
    assert_eq!(err_neg.exit_code, FQUARRY_REF_104_EXIT);
}

#[test]
fn rounding_rules_at_exact_20_625_tie_and_unregistered_rule_refusal() {
    let tie = ExactRatio::new(165, 8).unwrap(); // $20.625 exactly
    assert_eq!(
        round_usd_to_cents(tie, RoundingRule::HalfEven).unwrap(),
        2062
    );
    assert_eq!(
        round_usd_to_cents(tie, RoundingRule::TexasHalfUp).unwrap(),
        2063
    );
    assert_eq!(
        round_usd_to_cents(tie.checked_neg().unwrap(), RoundingRule::HalfEven).unwrap(),
        -2062
    );
    assert_eq!(
        round_usd_to_cents(tie.checked_neg().unwrap(), RoundingRule::TexasHalfUp).unwrap(),
        -2063
    );

    // Odd tie $20.635 rounds to $20.64 under both rules.
    let odd_tie = ExactRatio::new(4127, 200).unwrap();
    assert_eq!(
        round_usd_to_cents(odd_tie, RoundingRule::HalfEven).unwrap(),
        2064
    );
    assert_eq!(
        round_usd_to_cents(odd_tie, RoundingRule::TexasHalfUp).unwrap(),
        2064
    );

    // Unregistered rounding rule refuses FQUARRY-REF-104 (exit 3).
    let err = RoundingRule::from_id("truncate-toward-zero").unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_104);
    assert_eq!(err.exit_code, FQUARRY_REF_104_EXIT);
}

#[test]
fn exact_ratio_sign_zero_gcd_and_overflow_refusal() {
    assert_eq!(ExactRatio::new(0, 999).unwrap(), ExactRatio::from_int(0));
    let r = ExactRatio::new(-44_000, 3_306).unwrap();
    assert_eq!(r.num(), -22_000);
    assert_eq!(r.den(), 1_653);
    assert_eq!(
        r.canonical_pair(),
        ("-22000".to_string(), "1653".to_string())
    );

    let zero_den = ExactRatio::new(1, 0).unwrap_err();
    assert_eq!(zero_den.code, FQUARRY_REF_104);
    assert_eq!(zero_den.exit_code, FQUARRY_REF_104_EXIT);

    let div_zero = ExactRatio::from_int(5)
        .checked_div(ExactRatio::from_int(0))
        .unwrap_err();
    assert_eq!(div_zero.code, FQUARRY_REF_104);
    assert_eq!(div_zero.exit_code, FQUARRY_REF_104_EXIT);

    let ovf = ExactRatio::from_int(i128::MAX)
        .checked_add(ExactRatio::from_int(1))
        .unwrap_err();
    assert_eq!(ovf.code, FQUARRY_REF_104);
    assert_eq!(ovf.exit_code, FQUARRY_REF_104_EXIT);
}

#[test]
fn fixture_loader_rejects_missing_unit_basis_derivation_or_anchor_before_arithmetic() {
    let valid_base = r#"
schema = "fquarry.kat_agg.fixture.v1"
case_id = "KAT-TEST"
step_id = "kat-test"
title = "Test"
synthetic = true
ton_unit = "TonUnit::Short"
mass_state = "Dry"
freight_axis = "FobPlant"
money_currency = "USD"
money_minor_scale = 2
money_basis = "USD:cent:half-even"
period = "2026-Q1"
rounding_policy = "ADR-CORE-02/half-even"
derivation = "hand derivation"
anchors = ["§25.8"]
[inputs]
[expected]
"#;
    assert!(KatFixture::parse_toml(valid_base).is_ok());

    for (omit_line, exp_code, exp_exit) in [
        (
            "ton_unit = \"TonUnit::Short\"",
            FQUARRY_REF_102,
            FQUARRY_REF_102_EXIT,
        ),
        (
            "freight_axis = \"FobPlant\"",
            FQUARRY_REF_102,
            FQUARRY_REF_102_EXIT,
        ),
        (
            "money_basis = \"USD:cent:half-even\"",
            FQUARRY_REF_104,
            FQUARRY_REF_104_EXIT,
        ),
        (
            "period = \"2026-Q1\"",
            FQUARRY_REF_104,
            FQUARRY_REF_104_EXIT,
        ),
        (
            "rounding_policy = \"ADR-CORE-02/half-even\"",
            FQUARRY_REF_104,
            FQUARRY_REF_104_EXIT,
        ),
        (
            "derivation = \"hand derivation\"",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
        (
            "anchors = [\"§25.8\"]",
            FQUARRY_REF_439,
            FQUARRY_REF_439_EXIT,
        ),
    ] {
        let mutated = valid_base.replace(omit_line, "");
        let err = KatFixture::parse_toml(&mutated)
            .expect_err(&format!("omitting `{omit_line}` must refuse"));
        assert_eq!(err.code, exp_code, "for omitted `{omit_line}`");
        assert_eq!(err.exit_code, exp_exit, "for omitted `{omit_line}`");
    }

    // Duplicate TOML key in the same table refused
    let dup = valid_base.replace(
        "period = \"2026-Q1\"",
        "period = \"2026-Q1\"\nperiod = \"2026-Q2\"",
    );
    assert_eq!(
        KatFixture::parse_toml(&dup).unwrap_err().code,
        FQUARRY_REF_439
    );
}

#[test]
fn calculators_cover_depletion_aro_intervals_severance_and_gaussian_directly() {
    // Depletion max(min(pct, cap), cost)
    let (pct, cap, allowed) = compute_irc_613_depletion(
        3_400_000_000,
        2_750_000_000,
        16_000_000,
        ExactRatio::new(1, 20).unwrap(),
        ExactRatio::new(1, 2).unwrap(),
        false,
        true,
        RoundingRule::HalfEven,
    )
    .unwrap();
    assert_eq!((pct, cap, allowed), (170_000_000, 325_000_000, 170_000_000));
    let held = compute_irc_613_depletion(
        3_400_000_000,
        2_750_000_000,
        16_000_000,
        ExactRatio::new(7, 50).unwrap(),
        ExactRatio::new(1, 2).unwrap(),
        true,
        false,
        RoundingRule::HalfEven,
    )
    .unwrap_err();
    assert_eq!(held.code, FQUARRY_REF_438);
    assert_eq!(held.exit_code, FQUARRY_REF_438_EXIT);

    // ARO cumulative-difference vs posted-balance drift
    let aro = compute_aro_schedule(
        500_000_000,
        ExactRatio::new(3, 50).unwrap(),
        20,
        RoundingRule::HalfEven,
    )
    .unwrap();
    assert_eq!(aro.initial_pv_cents, 155_902_363);
    assert_eq!(aro.terminal_liability_before_payment_cents, 500_000_000);
    assert_eq!(aro.terminal_liability_after_payment_cents, 0);
    assert_eq!(aro.terminal_net_asset_cents, 0);
    let drifted = compute_aro_posted_balance_terminal(
        aro.initial_pv_cents,
        ExactRatio::new(3, 50).unwrap(),
        20,
        RoundingRule::HalfEven,
    )
    .unwrap();
    assert_eq!(drifted, 500_000_001);

    // Interval intersection with declared open vs closed endpoints
    let a = RationalInterval {
        lower: ExactRatio::from_int(1),
        lower_inclusive: true,
        upper: ExactRatio::from_int(5),
        upper_inclusive: true,
    };
    let b = RationalInterval {
        lower: ExactRatio::from_int(1),
        lower_inclusive: false,
        upper: ExactRatio::from_int(5),
        upper_inclusive: false,
    };
    let inter = a.intersect(b);
    assert!(!inter.contains(ExactRatio::from_int(1)));
    assert!(!inter.contains(ExactRatio::from_int(5)));
    assert!(inter.contains(ExactRatio::from_int(3)));
    assert!(!inter.is_empty());

    // HalfEven vs TexasHalfUp endpoint openness on printed decimal 2568.3 (odd last digit)
    let he_odd = printed_value_interval(
        ExactRatio::new(25_683, 10).unwrap(),
        ExactRatio::new(1, 20).unwrap(),
        1,
        RoundingRule::HalfEven,
    )
    .unwrap();
    assert!(!he_odd.lower_inclusive && !he_odd.upper_inclusive);
    let hu_odd = printed_value_interval(
        ExactRatio::new(25_683, 10).unwrap(),
        ExactRatio::new(1, 20).unwrap(),
        1,
        RoundingRule::TexasHalfUp,
    )
    .unwrap();
    assert!(hu_odd.lower_inclusive && !hu_odd.upper_inclusive);
    let band = ratio_band_from_intervals(he_odd, hu_odd).unwrap();
    assert!(!band.lower_inclusive && !band.upper_inclusive);

    // Severance trigger ledger fires each trigger once
    let mut ledger = SeveranceTriggerLedger::new();
    let e1 = SeveranceEvent {
        event_id: "e1".into(),
        lot_slice_id: "lot-1".into(),
        quantity_tons: 100,
        kind: SeveranceEventKind::RemoveFromSite,
        county_imposition_known: true,
        county_imposes_tax: true,
        road_use_predicate_known: true,
    };
    let e2 = SeveranceEvent {
        event_id: "e2".into(),
        kind: SeveranceEventKind::Sale,
        ..e1.clone()
    };
    assert_eq!(
        ledger
            .apply(&e1, SeveranceTrigger::FirstOfTransportOrSale, 15)
            .unwrap(),
        1500
    );
    assert_eq!(
        ledger
            .apply(&e2, SeveranceTrigger::FirstOfTransportOrSale, 15)
            .unwrap(),
        0
    );
    assert_eq!(ledger.slice_tax_cents("lot-1"), 1500);
    assert_eq!(ledger.total_tax_cents(), 1500);

    // Gaussian update + attribution + same-sign monitor + alpha invariance
    let g = compute_gaussian_update(10_000, 500, 9_800, 500).unwrap();
    assert_eq!(g.posterior_mean, ExactRatio::from_int(9_900));
    assert_eq!(g.posterior_variance, ExactRatio::from_int(125_000));
    assert_eq!(g.posterior_sd_2dp, "353.55");
    assert_eq!(g.z_score_3dp, "-0.283");
    assert_eq!(round_sqrt_ratio_dp(2, 1, false, 4).unwrap(), "1.4142");
    assert_eq!(
        classify_same_sign_series(&[-10, -20, -30], 3),
        Some(EstimateDisposition::UnresolvedMonitor)
    );

    // Sanity check remaining standalone calculators
    assert_eq!(
        compute_ca_reg1628_measure(110_000, 20_000, 20_000, true).unwrap(),
        90_000
    );
    assert_eq!(
        compute_freight_and_sales_tax(
            1000,
            1_800_000,
            700_000,
            750_000,
            ExactRatio::new(33, 400).unwrap(),
            ExactRatio::new(29, 400).unwrap(),
            RoundingRule::HalfEven,
        )
        .unwrap()
        .ca_base_cents,
        1_800_000
    );
    assert_eq!(
        compute_overhead_absorption(45_000_000, 110_000, 95_000, 120_000, RoundingRule::HalfEven)
            .unwrap()
            .absorbed_cents,
        45_000_000
    );
    assert!(check_stripping_phase_identity(&["a"], &["b"]).is_ok());
    assert!(
        evaluate_survey_posting_gate(
            -250,
            ExactRatio::new(22_000, 1_653).unwrap(),
            Some(&SurveyPostingBasis::SupportedCorrection("ref-1".into())),
            RoundingRule::HalfEven,
        )
        .is_ok()
    );
    assert_eq!(
        compute_prospective_depletion(
            6_000_000_000,
            75_000_000,
            &[1_000_000, 1_000_000],
            0,
            15_000_000,
            RoundingRule::HalfEven,
        )
        .unwrap()
        .total_depletion_cents,
        146_516_854
    );
    assert_eq!(
        compute_intersegment_transfer(10_000, 9_000, 1_000, 1300, 3000)
            .unwrap()
            .consolidated_consumed_cost_cents,
        11_700_000
    );
}

/// KAT-AGG-18 (a), (b) and (e). A survey of 8,444 st against a book of 10,000 st has z = -2.2005, a two-sided tail of
/// 0.0278: an anomaly for a 5 % test and not for a 1 % test. The combined estimate is 9,222 st, and the revision of
/// -778 st at 22000/1653 USD/st is -$10,354.51.
#[test]
fn a_survey_moves_the_book_only_through_a_complete_approved_revision_and_never_through_alpha() {
    let update = compute_gaussian_update(10_000, 500, 8_444, 500).unwrap();
    let rate = ExactRatio::new(22_000, 1_653).unwrap();
    let (loose, strict) = (
        ExactRatio::new(1, 20).unwrap(),
        ExactRatio::new(1, 100).unwrap(),
    );
    let record = EstimateRevisionRecord {
        estimate_id: "est-1".into(),
        attribution_ref: "attr-1".into(),
        prior_method: "scale-book".into(),
        new_method: "gaussian-blend".into(),
        evidence_sources: vec!["raw:prior=10000".into(), "raw:survey=8444".into()],
        uncertainty_support: "sd-500".into(),
        materiality: "basis-1".into(),
        controller_approval: "role:controller".into(),
        affected_period: "2026-Q1".into(),
        disposition: EstimateDisposition::EstimatedBalanceRevision,
    };
    let book = |alpha, revision: Option<&EstimateRevisionRecord>| {
        book_survey(10_000, &update, rate, alpha, revision)
    };

    for (revision, st, cents) in [(None, 0, 0), (Some(&record), -778, -1_035_451)] {
        let (at_5, at_1) = (
            book(loose, revision).unwrap(),
            book(strict, revision).unwrap(),
        );
        assert_eq!(at_5.label, AttributionDisposition::AnomalyUnattributed);
        assert_eq!(at_1.label, AttributionDisposition::Unresolved);
        for booked in [&at_5, &at_1] {
            assert_eq!((booked.posted_st, booked.posted_cents), (st, cents));
        }
        assert_eq!(at_5.digest, at_1.digest);
    }
    assert_ne!(
        book(loose, None).unwrap().digest,
        book(loose, Some(&record)).unwrap().digest
    );

    let lacking: [fn(&mut EstimateRevisionRecord); 7] = [
        |r| r.controller_approval.clear(),
        |r| r.prior_method = " ".into(),
        |r| r.new_method.clear(),
        |r| r.attribution_ref.clear(),
        |r| r.evidence_sources.clear(),
        |r| r.evidence_sources[1].clear(),
        |r| r.disposition = EstimateDisposition::IdentifiedPhysicalLoss,
    ];
    for (n, spoil) in lacking.into_iter().enumerate() {
        let mut spoiled = record.clone();
        spoil(&mut spoiled);
        let refusal = book(loose, Some(&spoiled)).unwrap_err();
        assert_eq!(
            (refusal.code.as_str(), refusal.exit_code),
            (FQUARRY_REF_853, FQUARRY_REF_853_EXIT),
            "record {n}"
        );
    }

    for alpha in [(0, 1), (1, 2), (3, 4)] {
        let alpha = ExactRatio::new(alpha.0, alpha.1).unwrap();
        assert_eq!(book(alpha, None).unwrap_err().code, FQUARRY_REF_104);
    }
    // A combined estimate of half a ton has no whole balance to post.
    let half = compute_gaussian_update(10_000, 500, 9_999, 500).unwrap();
    let refusal = book_survey(10_000, &half, rate, loose, Some(&record)).unwrap_err();
    assert_eq!(refusal.code, FQUARRY_REF_104);
}

// ---------------------------------------------------------------------------
// Full BD-013 TrustRoot registration + VerifyBundle Pass & mutated Fail tests
// ---------------------------------------------------------------------------

struct GateAcctFixtureHarness {
    trust_root: TrustRoot,
    bundle: VerifyBundle,
    producer_sk: SigningKey,
    witness_sk: SigningKey,
    roster_digest: fquarry_wire::WireDigest,
}

fn sign_test_witness(witness: &mut CoverageWitness, sk: &SigningKey, key_id: &str) {
    let pre = witness.signing_preimage().expect("witness preimage");
    let sig = sk.sign(&pre);
    witness.signature = BundleSignature {
        algorithm: "ed25519".to_string(),
        key_id: key_id.to_string(),
        signature_hex: hex_encode(&sig.to_bytes()),
    };
}

fn sign_test_bundle(bundle: &mut VerifyBundle, sk: &SigningKey, key_id: &str) {
    bundle.bundle_id = bundle.compute_bundle_id().expect("bundle id");
    let pre = bundle.signing_preimage().expect("bundle preimage");
    let sig = sk.sign(&pre);
    bundle.signature = BundleSignature {
        algorithm: "ed25519".to_string(),
        key_id: key_id.to_string(),
        signature_hex: hex_encode(&sig.to_bytes()),
    };
}

fn build_chain_steps(
    step_names: &[&str],
    run_id: &str,
    roster_digest: &fquarry_wire::WireDigest,
    outputs_by_name: &BTreeMap<String, fquarry_wire::WireDigest>,
) -> Vec<VerifierStepRecord> {
    let mut prev = compute_genesis_prev(run_id, roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut steps = Vec::with_capacity(step_names.len());
    for (idx, &step_name) in step_names.iter().enumerate() {
        let mut out_map = BTreeMap::new();
        if let Some(d) = outputs_by_name.get(step_name) {
            out_map.insert(step_name.to_string(), d.clone());
        }
        let mut detail = BTreeMap::new();
        detail.insert(
            "cut".to_string(),
            serde_json::Value::String(GATE_ACCT_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.to_string(),
            step: step_name.to_string(),
            world: WorldRef::Replay,
            command: format!("gate-acct-01 --step {step_name}"),
            argv_digest: blake3_wire_digest(step_name.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(1),
            output_digests: out_map,
            detail,
            seq: ExactU128(idx as u128),
            prev: prev.clone(),
        };
        let jcs = to_jcs_bytes(&rec, VERIFY_BUDGET).expect("step jcs");
        prev = blake3_wire_digest(&jcs);
        steps.push(rec);
    }
    steps
}

fn build_gate_acct_01_harness() -> GateAcctFixtureHarness {
    let producer_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let inputs = gate_acct_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_ACCT_01_CUT.to_string(),
    ];
    let expected_outputs: Vec<OutputDigest> =
        rerun_gate_acct_01_v1(&inputs, &argv).expect("rerun gate-acct-01");
    let outputs_by_name: BTreeMap<String, fquarry_wire::WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps: Vec<&str> = GATE_ACCT_01_STEP_IDS
        .iter()
        .chain(GATE_ACCT_01_NEGATIVE_CONTROLS.iter())
        .copied()
        .collect();
    let expected_roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_ACCT_01_ROSTER_ID.to_string(),
        steps: all_steps
            .iter()
            .map(|&s| VerifierDeclaredStep {
                step: s.to_string(),
                world: Some(WorldRef::Replay),
                required_detail_fields: vec!["cut".to_string()],
            })
            .collect(),
    };
    let roster_digest = compute_roster_digest(&expected_roster, VERIFY_BUDGET).expect("roster");
    let expected_steps: Vec<ExpectedStep> = all_steps
        .iter()
        .map(|&s| ExpectedStep {
            step: s.to_string(),
            expected_cut: GATE_ACCT_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"clean-tree-gate-acct-01"),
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
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "rch-worker-01.local".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest.digest().expect("manifest digest")),
    };
    let runner_digest = runner_receipt.identity_digest().expect("runner id");

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_ACCT_01_ID).expect("gate id"),
        scope: "bd-021.01-gate-acct-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_acct_01_mutated_controls_digest(),
        },
        expected_roster,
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
                allowed_values: vec![GATE_ACCT_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("b8-x7-python3-I".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateAcct01V1,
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
        trust_root_id: "gate-acct-01-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-acct").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-acct").unwrap(),
            key_id: "prod-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-acct").unwrap(),
            key_id: "wit-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };
    trust_root.validate().expect("valid trust root");

    let run_id = "gate-acct-01-run-001";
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
        witness_principal: PrincipalId::new("fquarry-witness-acct").unwrap(),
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
        gate: GateId::new(GATE_ACCT_01_ID).unwrap(),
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
        producer: PrincipalId::new("fquarry-producer-acct").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-acct").unwrap(),
                storage: StorageRef("file:///spool/gate-acct-01.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("b8-x7-python3-I".to_string()),
                derivation: blake3_wire_digest(b"b8-x7-oracle-derivation"),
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

    GateAcctFixtureHarness {
        trust_root,
        bundle,
        producer_sk,
        witness_sk,
        roster_digest,
    }
}

#[test]
fn bd013_verify_bundle_passes_gate_acct_01_and_refuses_mutated_bundles() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateAcct01V1).unwrap(),
        r#"{"kind":"builtin_gate_acct01_v1"}"#
    );
    let h = build_gate_acct_01_harness();
    let report = verify_bundle(&h.trust_root, &h.bundle, &VerifyContext::default());
    assert!(
        report.closes_gate(),
        "expected sealed Pass for GATE-ACCT-01, got {:?}",
        report.verdict()
    );
    assert!(report.synthetic());

    let outputs_by_name: BTreeMap<String, fquarry_wire::WireDigest> = h
        .bundle
        .outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let all_steps: Vec<&str> = GATE_ACCT_01_STEP_IDS
        .iter()
        .chain(GATE_ACCT_01_NEGATIVE_CONTROLS.iter())
        .copied()
        .collect();

    // Mutated 1: omit kat-agg-18 -> Fail (exit 8)
    let mut omitted = h.bundle.clone();
    let omit_names: Vec<&str> = all_steps
        .iter()
        .copied()
        .filter(|&s| s != "kat-agg-18")
        .collect();
    omitted.steps = build_chain_steps(
        &omit_names,
        "gate-acct-01-run-001",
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

    // Mutated 2: reorder two case steps (kat-agg-02 and kat-agg-03) -> Fail (exit 8)
    let mut reordered = h.bundle.clone();
    let mut reord_names = all_steps.clone();
    reord_names.swap(1, 2);
    reordered.steps = build_chain_steps(
        &reord_names,
        "gate-acct-01-run-001",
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

    // Mutated 3: duplicate kat-agg-01 -> Fail (exit 8)
    let mut duplicated = h.bundle.clone();
    let mut dup_names = vec!["kat-agg-01"];
    dup_names.extend_from_slice(&all_steps);
    duplicated.steps = build_chain_steps(
        &dup_names,
        "gate-acct-01-run-001",
        &h.roster_digest,
        &outputs_by_name,
    );
    duplicated.witness_payload.step_log_head =
        compute_step_log_head(&duplicated.steps, VERIFY_BUDGET).unwrap();
    duplicated.witness_payload.bundle_content_digest = duplicated.compute_content_digest().unwrap();
    sign_test_witness(&mut duplicated.witness_payload, &h.witness_sk, "wit-key-1");
    duplicated.coverage_witness = duplicated.witness_payload.digest().unwrap();
    sign_test_bundle(&mut duplicated, &h.producer_sk, "prod-key-1");
    let r_dup = verify_bundle(&h.trust_root, &duplicated, &VerifyContext::default());
    assert!(matches!(
        r_dup.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));
}
