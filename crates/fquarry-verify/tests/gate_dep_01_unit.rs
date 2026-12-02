#![forbid(unsafe_code)]
//! Unit, negative-control, registry-binding, BD-013 trust-root, and live CLI subprocess tests
//! for `GATE-DEP-01` M0 (`BD-021.03` / `fq-bm6`, `fquarry-verify::known_answers::dep`).

use std::collections::BTreeMap;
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
use fquarry_verify::known_answers::dep::{
    BigNat, BigRat, BridgeFormula, BridgeMask, ClaimId, CustodyMass, DEP_FIXTURE_SCHEMA_V1,
    DepCaseKind, DepRatio, FQUARRY_REF_110, FQUARRY_REF_110_EXIT, FQUARRY_REF_111,
    FQUARRY_REF_111_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_801,
    FQUARRY_REF_801_EXIT, FQUARRY_REF_803, FQUARRY_REF_803_EXIT, FQUARRY_REF_804,
    FQUARRY_REF_804_EXIT, FeasibleScheduleRef, GATE_DEP_01_CASE_IDS, GATE_DEP_01_CUT,
    GATE_DEP_01_ID, GATE_DEP_01_NEGATIVE_CONTROL_IDS, GATE_DEP_01_ROSTER_ID, GATE_DEP_01_STEP_IDS,
    JointReserveProjection, LayerProjectionRequest, MaterialityCheck, ParcelRightId,
    ProductSpecBasis, REGISTERED_DEP_REFUSALS, ReserveLayer, ReserveLayerEntry, ReserveMassBasis,
    ReservePriceBasis, ReserveRevisionCause, RightsHorizonEvent, RightsPermitMask,
    RoyaltyBearingFlowBasis, RoyaltyDenominatorKind, RoyaltyTermsRef, ScenarioBridgeRequest,
    Sk1300GuardInput, TenureSplit, TimeWindow, UnitScale, close_bank_and_custody,
    evaluate_blend_complement, evaluate_deepening_burden, evaluate_layer_projection,
    evaluate_royalty_basis, evaluate_royalty_tranche_split, evaluate_scenario_bridge,
    evaluate_shared_demand_cap, gate_dep_01_mutated_controls_digest, gate_dep_01_pinned_inputs,
    load_pinned_roster, load_roster_from_dir, parse_fixture_toml, reconcile_rights_horizon,
    rerun_gate_dep_01_v1, run_case, run_negative_control, validate_ghall4_guard,
    validate_joint_schedule, validate_rights_permit_mask, verify_refusal_registry_rows,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-dep-01")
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

fn r(num: i128, den: u128) -> DepRatio {
    DepRatio::new(num, den).expect("valid ratio")
}

#[test]
fn dep_exact_ratio_canonical_json_decode_and_rejections() {
    assert_eq!(
        DepRatio::parse_canonical_json(r#"{"num":"357","den":"2"}"#).unwrap(),
        r(357, 2)
    );
    assert_eq!(
        DepRatio::parse_canonical_json(r#"{"num":"-9","den":"1"}"#).unwrap(),
        r(-9, 1)
    );
    assert_eq!(
        DepRatio::parse_canonical_json(r#"{"num":"0","den":"1"}"#).unwrap(),
        r(0, 1)
    );
    assert_eq!(
        DepRatio::parse_canonical_json(r#"{"num":"58369653","den":"312500"}"#).unwrap(),
        r(58_369_653, 312_500)
    );
    assert_eq!(
        r(643, 1134).to_canonical_json(),
        r#"{"num":"643","den":"1134"}"#
    );

    let bad_inputs = [
        r#"{"num":"2","den":"4"}"#,   // not reduced
        r#"{"num":"0","den":"5"}"#,   // non-canonical zero
        r#"{"num":"1","den":"0"}"#,   // zero denominator
        r#"{"num":"-0","den":"1"}"#,  // negative zero
        r#"{"num":"+1","den":"2"}"#,  // leading plus
        r#"{"num":"01","den":"2"}"#,  // leading zero
        r#"{"num":"1.5","den":"1"}"#, // float
        r#"{"den":"2","num":"1"}"#,   // wrong key order
        r#"{ "num":"1","den":"2" }"#, // extra whitespace
        r#"{"num":"","den":"1"}"#,    // empty num
        r#"{"num":"1","den":""}"#,    // empty den
        "357/2",                      // slash format instead of canonical JSON
    ];
    for bad in bad_inputs {
        let err = DepRatio::parse_canonical_json(bad)
            .expect_err(&format!("expected rejection for `{bad}`"));
        assert_eq!(err.code, FQUARRY_REF_439);
        assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    }
}

#[test]
fn dep_big_nat_big_rat_half_even_and_unit_scale() {
    // Multiply 8 large primes > 9900 without any overflow: product > 9.5e31
    let primes = [9973u128, 9967, 9949, 9941, 9931, 9929, 9923, 9907];
    let mut prod = BigRat::one();
    for p in primes {
        let f = BigRat::new(false, BigNat::from_u128(p - 1), BigNat::from_u128(p)).unwrap();
        prod = prod.mul(&f).unwrap();
    }
    assert!(!prod.is_zero());
    assert!(!prod.is_negative());

    // Exact half-even rounding ties (even down, odd up, both signs).
    assert_eq!(r(25, 8).round_half_even_scaled(2).unwrap(), 312); // 3.125 -> 312 cents
    assert_eq!(r(251, 80).round_half_even_scaled(2).unwrap(), 314); // 3.1375 -> 314 cents
    assert_eq!(r(627, 200).round_half_even_scaled(2).unwrap(), 314); // 3.135 -> 314 cents
    assert_eq!(r(-25, 8).round_half_even_scaled(2).unwrap(), -312); // -3.125 -> -312 cents
    assert_eq!(r(-627, 200).round_half_even_scaled(2).unwrap(), -314); // -3.135 -> -314 cents
    assert_eq!(r(65, 16).round_half_even_scaled(2).unwrap(), 406); // 4.0625 -> 406 cents
    assert_eq!(r(643, 1134).format_fixed_half_even(3).unwrap(), "0.567");
    assert_eq!(r(89, 162).format_fixed_half_even(3).unwrap(), "0.549");

    // UnitScale st <-> Mst round-trip exactness.
    assert_eq!(
        UnitScale::MillionShortTon
            .convert_mass(r(357, 2), UnitScale::ShortTon)
            .unwrap(),
        r(178_500_000, 1)
    );
    assert_eq!(
        UnitScale::ShortTon
            .convert_mass(r(933_914_448, 5), UnitScale::MillionShortTon)
            .unwrap(),
        r(58_369_653, 312_500)
    );
    assert_eq!(UnitScale::parse("st").unwrap(), UnitScale::ShortTon);
    assert_eq!(UnitScale::parse("Mst").unwrap(), UnitScale::MillionShortTon);
    assert!(UnitScale::parse("kt").is_err());
}

#[test]
fn dep_all_six_fixtures_disk_and_pinned_match_and_replay_cleanly() {
    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("disk roster loads");
    let pinned_roster = load_pinned_roster().expect("pinned roster loads");
    assert_eq!(disk_roster.len(), 6);
    assert_eq!(pinned_roster.len(), 6);

    for (idx, (d, p)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(d.schema, DEP_FIXTURE_SCHEMA_V1);
        assert_eq!(d.step_id, GATE_DEP_01_STEP_IDS[idx]);
        assert_eq!(d.case_id, GATE_DEP_01_CASE_IDS[idx]);
        assert_eq!(d.fixture_digest, p.fixture_digest);
        assert_eq!(d, p);
        assert!(d.synthetic);

        let r_disk = run_case(d, GATE_DEP_01_CUT).expect("disk case succeeds");
        let r_pin = run_case(p, GATE_DEP_01_CUT).expect("pinned case succeeds");
        assert_eq!(r_disk, r_pin);
        assert_eq!(r_disk.output_digest, r_pin.output_digest);
    }

    // Spot-check exact canonical payloads for headline numbers.
    let dep01 = run_case(&pinned_roster[0], GATE_DEP_01_CUT).unwrap();
    assert!(
        dep01
            .canonical_payload
            .contains(r#""additive_display_mst":"178.50""#)
    );
    assert!(
        dep01
            .canonical_payload
            .contains(r#""multiplicative_display_mst":"186.78""#)
    );
    assert!(
        dep01
            .canonical_payload
            .contains(r#""multiplicative_share_display_pct":"73.25%""#)
    );
    assert!(
        dep01
            .canonical_payload
            .contains(r#""gap_display_mst":"8.28""#)
    );
    assert!(
        dep01
            .canonical_payload
            .contains(r#""scenario_diagnostic":true"#)
    );
    assert!(
        dep01
            .canonical_payload
            .contains(r#""populates_layers_5_to_7":false"#)
    );

    let dep03 = run_case(&pinned_roster[2], GATE_DEP_01_CUT).unwrap();
    assert!(
        dep03
            .canonical_payload
            .contains(r#"\"num\":\"643\",\"den\":\"1134\""#)
    );
    assert!(
        dep03
            .canonical_payload
            .contains(r#"\"num\":\"89\",\"den\":\"162\""#)
    );
    assert!(
        dep03
            .canonical_payload
            .contains(r#""stripping_is_unit_production_cost":false"#)
    );

    let dep04 = run_case(&pinned_roster[3], GATE_DEP_01_CUT).unwrap();
    assert!(
        dep04
            .canonical_payload
            .contains(r#"\"num\":\"63\",\"den\":\"1\""#)
    );
    assert!(
        dep04
            .canonical_payload
            .contains(r#""bank_debit_custody_quanta":20000"#)
    );

    let dep05 = run_case(&pinned_roster[4], GATE_DEP_01_CUT).unwrap();
    assert!(
        dep05
            .canonical_payload
            .contains(r#"\"num\":\"15\",\"den\":\"4\""#)
    );
    assert!(
        dep05
            .canonical_payload
            .contains(r#""total_pre_discount_burden_cents":375"#)
    );
}

#[test]
fn dep_all_thirteen_negative_controls_assert_exact_code_and_exit() {
    let roster = load_pinned_roster().expect("pinned roster loads");
    let expected_pairs: [(&str, &str, u8); 13] = [
        (
            "neg-01-missing-formula",
            FQUARRY_REF_110,
            FQUARRY_REF_110_EXIT,
        ),
        (
            "neg-02-reapplied-mask",
            FQUARRY_REF_110,
            FQUARRY_REF_110_EXIT,
        ),
        (
            "neg-03-mixed-layer-basis",
            FQUARRY_REF_110,
            FQUARRY_REF_110_EXIT,
        ),
        (
            "neg-04-royalty-37pct-reserve-share",
            FQUARRY_REF_804,
            FQUARRY_REF_804_EXIT,
        ),
        (
            "neg-05-ghall4-missing-price-basis",
            FQUARRY_REF_111,
            FQUARRY_REF_111_EXIT,
        ),
        (
            "neg-06-ghall4-missing-spec-basis",
            FQUARRY_REF_111,
            FQUARRY_REF_111_EXIT,
        ),
        (
            "neg-07-ghall4-missing-tenure-split",
            FQUARRY_REF_111,
            FQUARRY_REF_111_EXIT,
        ),
        (
            "neg-08-ghall4-missing-materiality-10pct",
            FQUARRY_REF_111,
            FQUARRY_REF_111_EXIT,
        ),
        (
            "neg-09-ghall4-reserve-disclosure-claim-true",
            FQUARRY_REF_111,
            FQUARRY_REF_111_EXIT,
        ),
        (
            "neg-10-setback-crossing",
            FQUARRY_REF_801,
            FQUARRY_REF_801_EXIT,
        ),
        (
            "neg-11-expired-lease",
            FQUARRY_REF_801,
            FQUARRY_REF_801_EXIT,
        ),
        (
            "neg-12-missing-joint-schedule",
            FQUARRY_REF_803,
            FQUARRY_REF_803_EXIT,
        ),
        (
            "neg-13-mismatched-joint-schedule",
            FQUARRY_REF_803,
            FQUARRY_REF_803_EXIT,
        ),
    ];
    for (idx, &(cid, exp_code, exp_exit)) in expected_pairs.iter().enumerate() {
        assert_eq!(cid, GATE_DEP_01_NEGATIVE_CONTROL_IDS[idx]);
        let res = run_negative_control(&roster, cid, GATE_DEP_01_CUT)
            .unwrap_or_else(|e| panic!("negative control {cid} failed: {e}"));
        assert_eq!(res.control_id, cid);
        assert_eq!(res.refusal_code, exp_code);
        assert_eq!(res.exit_code, exp_exit);
    }

    // Unknown control id fails cleanly.
    let err = run_negative_control(&roster, "neg-99-nonexistent", GATE_DEP_01_CUT).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn dep_domain_evaluators_and_edge_refusals() {
    // ReserveLayer helper classification (layers 1..4 vs 5..7).
    assert!(!ReserveLayer::OwnedOrLeasedMineral.is_joint_projection_layer());
    assert!(!ReserveLayer::GeologicalResource.is_joint_projection_layer());
    assert!(!ReserveLayer::PermittedReserve.is_joint_projection_layer());
    assert!(!ReserveLayer::PhysicallyAccessible.is_joint_projection_layer());
    assert!(ReserveLayer::EconomicallyRecoverableFeed.is_joint_projection_layer());
    assert!(ReserveLayer::SpecCompliantSaleable.is_joint_projection_layer());
    assert!(ReserveLayer::MarketAbsorbable.is_joint_projection_layer());

    // Additive bridge with sum > 1 refuses FQUARRY-REF-110 (exit 3).
    let over_sum = evaluate_scenario_bridge(&ScenarioBridgeRequest {
        gross_in_place: r(100, 1),
        unit_scale: UnitScale::MillionShortTon,
        basis: ReserveMassBasis::InSituBankDry,
        formula: Some(BridgeFormula::AdditiveSequential),
        masks: vec![
            BridgeMask {
                mask_id: "m1".to_string(),
                loss_fraction: r(6, 10),
                basis: ReserveMassBasis::InSituBankDry,
            },
            BridgeMask {
                mask_id: "m2".to_string(),
                loss_fraction: r(5, 10),
                basis: ReserveMassBasis::InSituBankDry,
            },
        ],
    })
    .unwrap_err();
    assert_eq!(over_sum.code, FQUARRY_REF_110);
    assert_eq!(over_sum.exit_code, FQUARRY_REF_110_EXIT);

    // ReserveLayerEntry broken conservation & missing revision cause refuse FQUARRY-REF-110.
    let broken_entry = ReserveLayerEntry {
        layer: ReserveLayer::SpecCompliantSaleable,
        basis: ReserveMassBasis::SaleableDry,
        opening_dry_st: r(80, 1),
        signed_revisions_dry_st: r(-9, 1),
        revision_cause: Some(ReserveRevisionCause::JointSchedule),
        acquired_dry_st: r(0, 1),
        extracted_equiv_dry_st: r(8, 1),
        divested_or_expired_dry_st: r(0, 1),
        closing_dry_st: r(64, 1), // should be 63
    };
    assert_eq!(
        broken_entry.verify_conservation().unwrap_err().code,
        FQUARRY_REF_110
    );
    let missing_cause = ReserveLayerEntry {
        closing_dry_st: r(63, 1),
        revision_cause: None,
        ..broken_entry
    };
    assert_eq!(
        missing_cause.verify_conservation().unwrap_err().code,
        FQUARRY_REF_110
    );

    // Duplicate acquired/divested rights on one horizon refuse FQUARRY-REF-110.
    let dup_acq = reconcile_rights_horizon(
        r(100, 1),
        &[
            RightsHorizonEvent {
                parcel_id: ParcelRightId("p1".to_string()),
                bank_dry_st: r(10, 1),
            },
            RightsHorizonEvent {
                parcel_id: ParcelRightId("p1".to_string()),
                bank_dry_st: r(10, 1),
            },
        ],
        &[],
    )
    .unwrap_err();
    assert_eq!(dup_acq.code, FQUARRY_REF_110);

    // CustodyMass rejects non-integer quantum multiple.
    let non_int = CustodyMass::from_dry_st(r(1, 3), r(1, 2000)).unwrap_err();
    assert_eq!(non_int.code, FQUARRY_REF_110);

    // Direct helper tests for blend, shared cap, tranche split, deepening, layer projection, closure.
    let empty_blend = evaluate_blend_complement(&[], r(1, 10), r(3, 20)).unwrap();
    assert!(!empty_blend.qualifies);
    assert_eq!(
        evaluate_shared_demand_cap(&[r(40, 1), r(30, 1)], r(100, 1)).unwrap(),
        r(70, 1)
    );
    let pos_tranche =
        evaluate_royalty_tranche_split(r(100, 1), r(100, 1), r(1, 2), r(1, 4)).unwrap();
    assert_eq!(pos_tranche.layer5_contribution_dry_st, r(100, 1));
    assert_eq!(pos_tranche.net_margin_cents, 25);

    let proj = evaluate_layer_projection(&LayerProjectionRequest {
        opening_bank_dry_st: r(100, 1),
        opening_saleable_yield: r(4, 5),
        extracted_bank_dry_st: r(10, 1),
        revised_saleable_yield: r(7, 10),
        revision_cause: ReserveRevisionCause::JointSchedule,
        bank_layer: ReserveLayer::PermittedReserve,
        saleable_layer: ReserveLayer::SpecCompliantSaleable,
        custody_quantum_st: r(1, 2000),
    })
    .unwrap();
    assert_eq!(proj.saleable_entry.closing_dry_st, r(63, 1));
    assert_eq!(proj.custody_closure.total_custody_credit_quanta, 20_000);

    let burden = evaluate_deepening_burden(
        r(9, 1),
        r(23, 2),
        r(25_000_000, 1),
        r(20, 1),
        UnitScale::MillionShortTon,
    )
    .unwrap();
    assert_eq!(burden.total_pre_discount_burden_usd_per_st, r(15, 4));

    let closure =
        close_bank_and_custody(&[r(4000, 1), r(3500, 1), r(2500, 1)], r(1, 2000)).unwrap();
    assert_eq!(closure.total_bank_debit_quanta, 20_000_000);
    assert_eq!(closure.total_custody_credit_quanta, 20_000_000);

    // Extra G-HALL-4-AGG failure edges: empty freight basis, broken tenure split, undisclosed material property.
    let base_guard = Sk1300GuardInput {
        spec_bases: vec![ProductSpecBasis {
            product_category: "dot_57".to_string(),
            method_id: "ASTM C33".to_string(),
            edition: "2023".to_string(),
        }],
        fy_end_price_basis: Some(ReservePriceBasis {
            fiscal_year_end: "2025-12-31".to_string(),
            unit_price_usd_per_st: r(18, 1),
            cents: 1800,
            freight_basis: "FobPlant".to_string(),
        }),
        tenure_split: Some(TenureSplit {
            owned_bank_dry_st: r(63, 1),
            leased_bank_dry_st: r(37, 1),
            total_bank_dry_st: r(100, 1),
        }),
        materiality_check: Some(MaterialityCheck {
            property_share: r(3, 25),
            threshold: r(1, 10),
            individual_disclosure_provided: true,
        }),
        sk1300_disclosure_asserted: false,
    };
    assert!(validate_ghall4_guard(&base_guard).unwrap().passed);

    let mut no_freight = base_guard.clone();
    no_freight
        .fy_end_price_basis
        .as_mut()
        .unwrap()
        .freight_basis = String::new();
    assert_eq!(
        validate_ghall4_guard(&no_freight).unwrap_err().code,
        FQUARRY_REF_111
    );

    let mut bad_tenure = base_guard.clone();
    bad_tenure.tenure_split.as_mut().unwrap().total_bank_dry_st = r(99, 1);
    assert_eq!(
        validate_ghall4_guard(&bad_tenure).unwrap_err().code,
        FQUARRY_REF_111
    );

    let mut undisclosed = base_guard.clone();
    undisclosed
        .materiality_check
        .as_mut()
        .unwrap()
        .individual_disclosure_provided = false;
    assert_eq!(
        validate_ghall4_guard(&undisclosed).unwrap_err().code,
        FQUARRY_REF_111
    );

    // RightsPermitMask extra violations: outside permit envelope, excess depth.
    let base_mask = RightsPermitMask {
        permit_envelope_ok: true,
        planned_depth_ft: 180,
        max_permitted_depth_ft: 240,
        setback_distance_ft: 150,
        min_statutory_setback_ft: 100,
        advance_date_yyyymmdd: 20260601,
        lease_expiry_yyyymmdd: 20351231,
    };
    assert!(validate_rights_permit_mask(&base_mask).is_ok());

    let outside_env = RightsPermitMask {
        permit_envelope_ok: false,
        ..base_mask.clone()
    };
    assert_eq!(
        validate_rights_permit_mask(&outside_env).unwrap_err().code,
        FQUARRY_REF_801
    );
    let too_deep = RightsPermitMask {
        planned_depth_ft: 241,
        ..base_mask
    };
    assert_eq!(
        validate_rights_permit_mask(&too_deep).unwrap_err().code,
        FQUARRY_REF_801
    );

    // Joint schedule & RoyaltyBasis extra validation edges.
    let bad_sched = JointReserveProjection {
        horizon_id: "h1".to_string(),
        schedule: None,
        expected_s26_schedule: FeasibleScheduleRef("sched:1".to_string()),
    };
    let s_err = validate_joint_schedule(&bad_sched).unwrap_err();
    assert_eq!(s_err.code, FQUARRY_REF_803);
    assert_eq!(s_err.exit_code, FQUARRY_REF_803_EXIT);

    let bad_flow = RoyaltyBearingFlowBasis {
        contract_scope: vec![],
        period: TimeWindow {
            start_utc: "2025-01-01T00:00:00Z".to_string(),
            end_utc: "2026-01-01T00:00:00Z".to_string(),
        },
        shipments: ClaimId("c1".to_string()),
        royalty_bearing_shipments: ClaimId("c2".to_string()),
        cash_basis: RoyaltyTermsRef("t1".to_string()),
        denominator_kind: RoyaltyDenominatorKind::MatchedShippedFlow,
    };
    let r_err = evaluate_royalty_basis(&bad_flow, r(643, 5), r(1134, 5), r(623, 5), &[r(1, 5)])
        .unwrap_err();
    assert_eq!(r_err.code, FQUARRY_REF_804);
    assert_eq!(r_err.exit_code, FQUARRY_REF_804_EXIT);

    // Enum parsing round-trips.
    assert_eq!(
        BridgeFormula::parse(BridgeFormula::AdditiveSequential.as_str()).unwrap(),
        BridgeFormula::AdditiveSequential
    );
    assert_eq!(
        DepCaseKind::parse(DepCaseKind::KaAgg07.as_str()).unwrap(),
        DepCaseKind::KaAgg07
    );
}

#[test]
fn dep_refusal_registry_binding_matches_live_registries_refusals_toml() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_registry_rows(&raw).expect("all 6 GATE-DEP-01 refusal rows match live registry");

    // Verify FQUARRY-REF-802 is explicitly NOT frozen in M0 GATE-DEP-01 (fq-bm6).
    assert!(
        !REGISTERED_DEP_REFUSALS
            .iter()
            .any(|(code, _)| *code == "FQUARRY-REF-802")
    );

    // Mutated exit code must fail cleanly.
    let tampered_exit = raw.replacen(
        "code = \"FQUARRY-REF-803\"\nstatement = \"Layer 5-7 projection without a linked §26 schedule, exit 4\"\ndefined_in = \"§14.6\"\nkind = \"evidence_shortfall\"\nexit = 4",
        "code = \"FQUARRY-REF-803\"\nstatement = \"Layer 5-7 projection without a linked §26 schedule, exit 4\"\ndefined_in = \"§14.6\"\nkind = \"evidence_shortfall\"\nexit = 3",
        1,
    );
    if tampered_exit != raw {
        assert!(verify_refusal_registry_rows(&tampered_exit).is_err());
    }

    // Missing registered code must fail cleanly.
    let minimal = "[[refusals]]\ncode = \"FQUARRY-REF-110\"\nexit = 3\n";
    let err = verify_refusal_registry_rows(minimal).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn dep_strict_toml_parser_rejects_floats_unknown_keys_and_bad_schema() {
    let float_doc = r#"
schema = "fquarry.gate_dep_01.fixture.v1"
case_id = "DEP-01"
step_id = "dep-01-legacy-scenario"
case_kind = "legacy_scenario"
title = "bad"
synthetic = true
anchor = "a"
derivation = "d"
[inputs]
bad_float = 178.50
[expected]
"#;
    assert_eq!(
        parse_fixture_toml(float_doc, "float_doc").unwrap_err().code,
        FQUARRY_REF_439
    );

    let wrong_schema = r#"
schema = "fquarry.gate_dep_01.fixture.v999"
case_id = "DEP-01"
step_id = "dep-01-legacy-scenario"
case_kind = "legacy_scenario"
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

fn all_gate_dep_01_steps() -> Vec<String> {
    GATE_DEP_01_STEP_IDS
        .iter()
        .chain(GATE_DEP_01_NEGATIVE_CONTROL_IDS.iter())
        .map(|s| (*s).to_string())
        .collect()
}

fn build_gate_dep_01_trust_root_and_bundle(
    step_names: &[String],
    tamper_input_idx: Option<usize>,
    tamper_output_idx: Option<usize>,
) -> (TrustRoot, VerifyBundle) {
    let prod_sk = SigningKey::from_bytes(&[0x61u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x72u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let mut inputs = gate_dep_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_DEP_01_CUT.to_string(),
    ];
    let expected_outputs =
        rerun_gate_dep_01_v1(&inputs, &argv).expect("BuiltinGateDep01V1 rerun succeeds");
    assert_eq!(expected_outputs.len(), 19);
    let out_map: BTreeMap<String, _> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps = all_gate_dep_01_steps();
    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_DEP_01_ROSTER_ID.to_string(),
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
            expected_cut: GATE_DEP_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-03-clean-tree"),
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
    let runner_id_digest = runner_receipt.identity_digest().expect("runner id");

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_DEP_01_ID).expect("gate id"),
        scope: "bd-021.03-gate-dep-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_dep_01_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps,
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["rch-worker-01.local".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_DEP_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("gate-dep-01-exact-rational-std".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateDep01V1,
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
        trust_root_id: "bd-021-03-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-dep").expect("verifier"),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-dep").expect("producer"),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-dep").expect("witness"),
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

    let run_id = "bd-021-03-unit-run".to_string();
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
            serde_json::Value::String(GATE_DEP_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: name.clone(),
            world: WorldRef::Replay,
            command: format!("gate-dep-01 --step {name}"),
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
        witness_principal: PrincipalId::new("fquarry-witness-dep").expect("wit"),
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
        gate: GateId::new(GATE_DEP_01_ID).expect("gate"),
        registered_stage: stage_digest,
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload: witness.clone(),
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "062b608000000000000000000000000000000000".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: bundle_outputs,
        producer: PrincipalId::new("fquarry-producer-dep").expect("producer"),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-dep").expect("p"),
                storage: StorageRef("file:///spool/bd-021-03.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("gate-dep-01-exact-rational-std".to_string()),
                derivation: blake3_wire_digest(b"gate-dep-01-exact-2026-12-02"),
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
fn dep_bd013_verify_bundle_pass_and_mutations_fail() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateDep01V1).unwrap(),
        r#"{"kind":"builtin_gate_dep01_v1"}"#
    );
    let all_steps = all_gate_dep_01_steps();
    let (trust_root, bundle) = build_gate_dep_01_trust_root_and_bundle(&all_steps, None, None);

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
    let (tr_omit, b_omit) = build_gate_dep_01_trust_root_and_bundle(&omit_steps, None, None);
    let r_omit = verify_bundle(&tr_omit, &b_omit, &VerifyContext::default());
    assert!(matches!(r_omit.verdict(), GateVerdict::Fail { .. }));

    // 2. Reordered steps fail.
    let mut reord_steps = all_steps.clone();
    reord_steps.swap(0, 1);
    let (tr_reord, b_reord) = build_gate_dep_01_trust_root_and_bundle(&reord_steps, None, None);
    let r_reord = verify_bundle(&tr_reord, &b_reord, &VerifyContext::default());
    assert!(matches!(r_reord.verdict(), GateVerdict::Fail { .. }));

    // 3. Duplicated step fails.
    let mut dup_steps = vec![all_steps[0].clone()];
    dup_steps.extend(all_steps.clone());
    let (tr_dup, b_dup) = build_gate_dep_01_trust_root_and_bundle(&dup_steps, None, None);
    let r_dup = verify_bundle(&tr_dup, &b_dup, &VerifyContext::default());
    assert!(matches!(r_dup.verdict(), GateVerdict::Fail { .. }));

    // 4. Tampered pinned input digest fails.
    let (tr_inp, b_inp) = build_gate_dep_01_trust_root_and_bundle(&all_steps, Some(0), None);
    let r_inp = verify_bundle(&tr_inp, &b_inp, &VerifyContext::default());
    assert!(matches!(r_inp.verdict(), GateVerdict::Fail { .. }));

    // 5. Tampered output digest fails.
    let (tr_out, b_out) = build_gate_dep_01_trust_root_and_bundle(&all_steps, None, Some(0));
    let r_out = verify_bundle(&tr_out, &b_out, &VerifyContext::default());
    assert!(matches!(r_out.verdict(), GateVerdict::Fail { .. }));

    // 6. Disallowed rerun argv fails.
    let bad_argv = rerun_gate_dep_01_v1(
        &gate_dep_01_pinned_inputs(),
        &["--mode".to_string(), "invalid".to_string()],
    );
    assert!(matches!(
        bad_argv,
        Err(VerifyFailure::DisallowedArgument { .. })
    ));
}

#[test]
fn dep_cli_fquarry_verify_bundle_live_subprocess_pass_and_mutated_exit_8() {
    let all_steps = all_gate_dep_01_steps();
    let (trust_root, bundle) = build_gate_dep_01_trust_root_and_bundle(&all_steps, None, None);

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
    let (_, b_omit) = build_gate_dep_01_trust_root_and_bundle(&omit_steps, None, None);

    let mut reord_steps = all_steps.clone();
    reord_steps.swap(0, 1);
    let (_, b_reord) = build_gate_dep_01_trust_root_and_bundle(&reord_steps, None, None);

    let mut dup_steps = vec![all_steps[0].clone()];
    dup_steps.extend(all_steps);
    let (_, b_dup) = build_gate_dep_01_trust_root_and_bundle(&dup_steps, None, None);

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
