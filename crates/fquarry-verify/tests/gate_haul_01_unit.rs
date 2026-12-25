#![forbid(unsafe_code)]
//! Unit, negative-control, registry-binding, and BD-013 bundle-verification tests for
//! `fquarry-verify::known_answers::haul` (BD-021.09 / `fq-xuq`, GATE-HAUL-01 M0 24/24).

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
use fquarry_verify::known_answers::haul::{
    AvailableToPromise, AxleKind, CommodityClass, ExactRatio, FEDERAL_GROSS_CAP_LB,
    FEDERAL_SINGLE_AXLE_CAP_LB, FEDERAL_TANDEM_CAP_LB, FQUARRY_REF_304, FQUARRY_REF_304_EXIT,
    FQUARRY_REF_432, FQUARRY_REF_432_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_444,
    FQUARRY_REF_444_EXIT, FQUARRY_REF_453, FQUARRY_REF_453_EXIT, FQUARRY_REF_454,
    FQUARRY_REF_454_EXIT, FQUARRY_REF_870, FQUARRY_REF_870_EXIT, GATE_HAUL_01_CASE_IDS,
    GATE_HAUL_01_CUT, GATE_HAUL_01_ID, GATE_HAUL_01_MUTATED_CONTROLS,
    GATE_HAUL_01_REQUIRED_CATEGORIES, GATE_HAUL_01_ROSTER_ID, GATE_HAUL_01_STEP_IDS, HaulFixture,
    HaulOutcomeClass, MassBasisPair, PayloadLimitingFactor, Pounds, RouteSegment,
    SeasonalWeightOverride, TruckConfig, WeightRuleRevision, assert_no_false_legal,
    binding_payload, bridge_table, enumerate_axle_groups, evaluate_axle_and_bridge_limits,
    evaluate_fixture_inputs, evaluate_route_segments, gate_haul_01_mutated_controls_digest,
    gate_haul_01_pinned_inputs, is_close_single_pair, is_tandem_spacing, load_pinned_roster,
    load_roster_from_dir, metric_tonnes_to_short_tons, qualifies_consecutive_tandem_exception,
    quantize_dry_demand_to_loads, raw_bridge, rerun_gate_haul_01_v1, run_case,
    run_mutated_controls, short_tons_to_metric_tonnes, verify_refusal_codes_against_registry_toml,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-haul-01")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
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
fn all_24_disk_and_pinned_fixtures_pass_identically_and_cover_every_category() {
    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("load 24 disk fixtures");
    let pinned_roster = load_pinned_roster().expect("load 24 pinned fixtures");
    assert_eq!(disk_roster.len(), 24);
    assert_eq!(pinned_roster.len(), 24);

    let mut categories = BTreeSet::new();
    let mut mutated_steps = Vec::new();
    let mut by_step = BTreeMap::new();

    for (idx, (disk, pinned)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(disk.step_id, GATE_HAUL_01_STEP_IDS[idx]);
        assert_eq!(disk.case_id, GATE_HAUL_01_CASE_IDS[idx]);
        assert_eq!(disk.raw_digest, pinned.raw_digest);
        assert!(disk.synthetic, "all M0 fixtures must be marked synthetic");

        categories.insert(disk.category.clone());
        if disk.mutated_control {
            mutated_steps.push(disk.step_id.clone());
        }

        let disk_res = run_case(disk, GATE_HAUL_01_CUT)
            .unwrap_or_else(|e| panic!("disk case {} failed: {e}", disk.case_id));
        let pinned_res = run_case(pinned, GATE_HAUL_01_CUT)
            .unwrap_or_else(|e| panic!("pinned case {} failed: {e}", pinned.case_id));
        assert_eq!(disk_res, pinned_res);
        by_step.insert(disk.step_id.clone(), disk.clone());
    }

    for &required_cat in &GATE_HAUL_01_REQUIRED_CATEGORIES {
        assert!(
            categories.contains(required_cat),
            "missing required §20.8 category `{required_cat}`"
        );
    }
    let expected_mutated: Vec<String> = GATE_HAUL_01_MUTATED_CONTROLS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    assert_eq!(mutated_steps, expected_mutated);

    // Mutated-controls step verifies all 6 controls + false-legal & G-HAUL-1 guards.
    let mut_res = run_mutated_controls(&by_step, GATE_HAUL_01_CUT).expect("mutated controls pass");
    assert_eq!(mut_res.control_step_ids, expected_mutated);
    assert!(mut_res.false_legal_guard_verified);
    assert!(mut_res.soft_pricing_guard_verified);
}

#[test]
fn fhwa_raw_bridge_and_bridge_table_parity_in_both_rounding_directions_and_ties() {
    // Anchor 1 (HAUL-01): N=3, L=9 ft -> raw 42,750 (exact tie mod 500) rounds DOWN to 42,500 lb.
    let raw_3_9 = raw_bridge(3, ExactRatio::from_int(9)).expect("raw(3,9)");
    assert_eq!(raw_3_9, ExactRatio::from_int(42_750));
    let tbl_3_9 = bridge_table(3, ExactRatio::from_int(9)).expect("table(3,9)");
    assert_eq!(tbl_3_9, Pounds(42_500));
    // Negative control: B4's half-up rounding produced 43,000 lb (+500 lb false-legal).
    assert_ne!(tbl_3_9, Pounds(43_000));

    // Additional exact ties (raw == 250 mod 500) must also round DOWN:
    // (3, 11 ft): 500 * (33/2 + 72) = 44,250 -> 44,000
    assert_eq!(
        raw_bridge(3, ExactRatio::from_int(11)).expect("raw(3,11)"),
        ExactRatio::from_int(44_250)
    );
    assert_eq!(
        bridge_table(3, ExactRatio::from_int(11)).expect("table(3,11)"),
        Pounds(44_000)
    );
    // (3, 19 ft): 500 * (57/2 + 72) = 50,250 -> 50,000
    assert_eq!(
        raw_bridge(3, ExactRatio::from_int(19)).expect("raw(3,19)"),
        ExactRatio::from_int(50_250)
    );
    assert_eq!(
        bridge_table(3, ExactRatio::from_int(19)).expect("table(3,19)"),
        Pounds(50_000)
    );
    // (5, 54 ft): 500 * (270/4 + 96) = 81,750 -> 81,500
    assert_eq!(
        raw_bridge(5, ExactRatio::from_int(54)).expect("raw(5,54)"),
        ExactRatio::from_int(81_750)
    );
    assert_eq!(
        bridge_table(5, ExactRatio::from_int(54)).expect("table(5,54)"),
        Pounds(81_500)
    );

    // Anchor 2 (HAUL-03): N=4, L=20 ft -> raw 166,000/3 = 55,333 1/3 rounds UP to 55,500 lb.
    let raw_4_20 = raw_bridge(4, ExactRatio::from_int(20)).expect("raw(4,20)");
    assert_eq!(raw_4_20, ExactRatio::new(166_000, 3).expect("ratio"));
    let tbl_4_20 = bridge_table(4, ExactRatio::from_int(20)).expect("table(4,20)");
    assert_eq!(tbl_4_20, Pounds(55_500));
    // Negative control: blanket truncation (ADJ-R1-1 correction) produced 55,000 lb.
    assert_ne!(tbl_4_20, Pounds(55_000));

    // Anchor 3 (HAUL-05 & B4 script anchors):
    // (5, 51 ft) -> raw 79,875 -> 80,000 lb; (5, 44 ft) -> raw 75,500 -> 75,500 lb.
    assert_eq!(
        raw_bridge(5, ExactRatio::from_int(51)).expect("raw(5,51)"),
        ExactRatio::from_int(79_875)
    );
    assert_eq!(
        bridge_table(5, ExactRatio::from_int(51)).expect("table(5,51)"),
        Pounds(80_000)
    );
    assert_eq!(
        bridge_table(5, ExactRatio::from_int(44)).expect("table(5,44)"),
        Pounds(75_500)
    );

    // Anchor 4 (HAUL-07/08): (4, 36 ft) = 66,000 exact; (4, 35 ft) = 196,000/3 -> 65,500 lb.
    assert_eq!(
        raw_bridge(4, ExactRatio::from_int(36)).expect("raw(4,36)"),
        ExactRatio::from_int(66_000)
    );
    assert_eq!(
        bridge_table(4, ExactRatio::from_int(36)).expect("table(4,36)"),
        Pounds(66_000)
    );
    assert_eq!(
        raw_bridge(4, ExactRatio::from_int(35)).expect("raw(4,35)"),
        ExactRatio::new(196_000, 3).expect("ratio")
    );
    assert_eq!(
        bridge_table(4, ExactRatio::from_int(35)).expect("table(4,35)"),
        Pounds(65_500)
    );

    // Invalid inputs refused cleanly.
    assert!(raw_bridge(1, ExactRatio::from_int(10)).is_err());
    assert!(raw_bridge(3, ExactRatio::zero()).is_err());
    assert!(raw_bridge(3, ExactRatio::from_int(-5)).is_err());
}

#[test]
fn one_pound_false_legal_mutations_and_false_legal_guard() {
    let roster = load_pinned_roster().expect("pinned roster");
    let by_step: BTreeMap<String, HaulFixture> =
        roster.into_iter().map(|f| (f.step_id.clone(), f)).collect();

    // HAUL-02: both 42,501 lb and raw tie 42,750 lb refused with FQUARRY-REF-432 exit 3.
    let r2 = run_case(&by_step["haul-02"], GATE_HAUL_01_CUT).expect("haul-02");
    assert_eq!(r2.assessment.outcome, HaulOutcomeClass::Refused);
    assert_eq!(r2.assessment.refusal_code.as_deref(), Some(FQUARRY_REF_432));
    assert_eq!(r2.assessment.exit_code, FQUARRY_REF_432_EXIT);
    assert_eq!(
        r2.assessment.secondary_outcome,
        Some(HaulOutcomeClass::Refused)
    );
    assert_eq!(
        r2.assessment.secondary_refusal_code.as_deref(),
        Some(FQUARRY_REF_432)
    );
    assert_eq!(
        r2.assessment.secondary_exit_code,
        Some(FQUARRY_REF_432_EXIT)
    );

    // HAUL-04 (55,501 lb) and HAUL-06 (80,001 lb) refused 432/3.
    for step in ["haul-04", "haul-06", "haul-08", "haul-09", "haul-15"] {
        let r = run_case(&by_step[step], GATE_HAUL_01_CUT).expect(step);
        assert_eq!(r.assessment.outcome, HaulOutcomeClass::Refused);
        assert_eq!(r.assessment.refusal_code.as_deref(), Some(FQUARRY_REF_432));
        assert_eq!(r.assessment.exit_code, FQUARRY_REF_432_EXIT);
    }

    // False-legal guard rejects any non-firm/refused case claimed Legal.
    let err = assert_no_false_legal(
        "HAUL-02",
        HaulOutcomeClass::Refused,
        HaulOutcomeClass::Legal,
    )
    .expect_err("false-legal must fail");
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    assert!(
        assert_no_false_legal("HAUL-02", HaulOutcomeClass::Hold, HaulOutcomeClass::Legal).is_err()
    );
    assert!(
        assert_no_false_legal(
            "HAUL-13",
            HaulOutcomeClass::Unproved,
            HaulOutcomeClass::DetourFeasible
        )
        .is_err()
    );
    assert!(
        assert_no_false_legal("HAUL-01", HaulOutcomeClass::Legal, HaulOutcomeClass::Legal).is_ok()
    );
}

#[test]
fn consecutive_tandem_exception_boundaries_and_axle_group_caps() {
    // 23 CFR 658.17(e): span 36 ft with two 34,000 lb tandems qualifies.
    let sp36 = [
        ExactRatio::from_int(4),
        ExactRatio::from_int(28),
        ExactRatio::from_int(4),
    ];
    let loads_68k = [17_000, 17_000, 17_000, 17_000];
    assert!(qualifies_consecutive_tandem_exception(&sp36, &loads_68k, 0).expect("36 ft"));

    // Span 35 ft (and 35 ft 11 in = 431/12 ft) does NOT qualify.
    let sp35 = [
        ExactRatio::from_int(4),
        ExactRatio::from_int(27),
        ExactRatio::from_int(4),
    ];
    assert!(!qualifies_consecutive_tandem_exception(&sp35, &loads_68k, 0).expect("35 ft"));
    let sp_35_11 = [
        ExactRatio::from_int(4),
        ExactRatio::new(335, 12).expect("27 ft 11 in"),
        ExactRatio::from_int(4),
    ];
    assert!(!qualifies_consecutive_tandem_exception(&sp_35_11, &loads_68k, 0).expect("35'11\""));

    // Per-tandem cap breach (34,001 + 33,999 = 68,000) disqualifies exception.
    let loads_breach = [17_001, 17_000, 17_000, 16_999];
    assert!(!qualifies_consecutive_tandem_exception(&sp36, &loads_breach, 0).expect("34001"));

    // Spacing > 8 ft is not a tandem; spacing <= 40 in is a close single pair.
    assert!(is_close_single_pair(
        ExactRatio::new(40, 12).expect("40 in")
    ));
    assert!(!is_tandem_spacing(ExactRatio::new(40, 12).expect("40 in")));
    assert!(is_tandem_spacing(ExactRatio::new(41, 12).expect("41 in")));
    assert!(is_tandem_spacing(ExactRatio::from_int(8)));
    assert!(!is_tandem_spacing(ExactRatio::new(97, 12).expect("97 in")));

    // Groups built from adjacent spans L_{i,j} = sum_{k=i}^{j-1} spacing_k.
    let groups = enumerate_axle_groups(&sp36, &loads_68k).expect("groups");
    assert_eq!(groups.len(), 6); // C(4, 2) = 6 consecutive groups
    assert_eq!(groups[0].span_ft, ExactRatio::from_int(4));
    assert_eq!(groups[1].span_ft, ExactRatio::from_int(32));
    assert_eq!(groups[2].span_ft, ExactRatio::from_int(36));
    assert_eq!(groups[2].load_lb, 68_000);

    // Ordinary single-axle (20,000), tandem (34,000), gross (80,000), and tire-width caps.
    let truck = TruckConfig {
        vehicle_id: "VEH-CAP-UNIT".to_string(),
        body: "Dump".to_string(),
        axle_layout_known: true,
        axle_spacings_ft: vec![ExactRatio::from_int(14), ExactRatio::from_int(4)],
        axle_kinds: vec![AxleKind::Steer, AxleKind::Fixed, AxleKind::Fixed],
        gvwr_lb: FEDERAL_GROSS_CAP_LB,
        gawr_lb: vec![22_000, 22_000, 22_000],
        tire_ratings_lb: vec![22_000, 22_000, 22_000],
        tire_widths_in: vec![
            ExactRatio::from_int(22),
            ExactRatio::from_int(44),
            ExactRatio::from_int(44),
        ],
        tire_width_cap_lb_per_in: 1_000,
        tare_lb: 18_000,
        tare_axle_loads_lb: vec![6_000, 6_000, 6_000],
        volume_limit_cy: ExactRatio::from_int(20),
        access_rights: Vec::new(),
    };
    let rule = WeightRuleRevision {
        jurisdiction: "US-INTERSTATE-FEDERAL".to_string(),
        road_class: "Interstate".to_string(),
        scoped_segments: vec!["SEG-1".to_string()],
        known: true,
        seasonal_posting: None,
        grandfather_rule: None,
        authority: "23 CFR 658.17".to_string(),
    };
    // Single axle 20,001 > 20,000 refused.
    let single_breach = evaluate_axle_and_bridge_limits(
        &truck,
        &[FEDERAL_SINGLE_AXLE_CAP_LB + 1, 14_000, 14_000],
        &rule,
        CommodityClass::DivisibleBulkStone,
        "2026-06-15",
    )
    .expect("eval single breach");
    assert!(!single_breach.legal);
    // Tandem 34,001 > 34,000 refused even when single axles <= 20,000 and outer group <= table(3,18)=49,500.
    let tandem_breach = evaluate_axle_and_bridge_limits(
        &truck,
        &[10_000, 17_001, 17_000],
        &rule,
        CommodityClass::DivisibleBulkStone,
        "2026-06-15",
    )
    .expect("eval tandem breach");
    assert!(!tandem_breach.legal);
    assert_eq!(FEDERAL_TANDEM_CAP_LB, 34_000);

    // FHWA Bridge Formula Weights (FHWA-HOP-06-105, August 2006), table and figure 2B: three axles may carry
    // 34,000 lb within 96 in, and 42,000 lb at 97 in.
    let three_axles = |last_gap: ExactRatio, loads: [u64; 4]| {
        let truck = TruckConfig {
            axle_spacings_ft: vec![ExactRatio::from_int(14), ExactRatio::from_int(4), last_gap],
            axle_kinds: vec![
                AxleKind::Steer,
                AxleKind::Fixed,
                AxleKind::Fixed,
                AxleKind::Fixed,
            ],
            gawr_lb: vec![22_000; 4],
            tire_ratings_lb: vec![22_000; 4],
            tire_widths_in: vec![ExactRatio::from_int(44); 4],
            tare_axle_loads_lb: vec![4_500; 4],
            ..truck.clone()
        };
        evaluate_axle_and_bridge_limits(
            &truck,
            &loads,
            &rule,
            CommodityClass::DivisibleBulkStone,
            "2026-06-15",
        )
        .expect("eval three axles")
        .legal
    };
    let (at_96, at_97) = (
        ExactRatio::from_int(4),
        ExactRatio::new(49, 12).expect("49 in"),
    );
    assert!(three_axles(at_96, [10_000, 11_334, 11_333, 11_333]));
    assert!(!three_axles(at_96, [10_000, 11_334, 11_333, 11_334]));
    assert!(three_axles(at_97, [10_000, 14_000, 14_000, 14_000]));
    assert!(!three_axles(at_97, [10_000, 14_000, 14_000, 14_001]));
}

#[test]
fn binding_payload_weight_vs_cube_moisture_and_unit_round_trips() {
    let m6 = ExactRatio::new(6, 100).expect("6%");
    let density = ExactRatio::new(27, 20).expect("1.35 st/cy");

    // HAUL-10: weight-limited 25 wet st = 23.50 dry + 1.50 water.
    let p10 = binding_payload(
        Pounds(80_000),
        Pounds(30_000),
        ExactRatio::from_int(24),
        density,
        m6,
    )
    .expect("HAUL-10 payload");
    assert_eq!(p10.limiting_factor, PayloadLimitingFactor::Weight);
    assert_eq!(p10.binding_pair.wet_st, ExactRatio::from_int(25));
    assert_eq!(
        p10.binding_pair.dry_st,
        ExactRatio::new(47, 2).expect("23.50")
    );
    assert_eq!(
        p10.binding_pair.water_st,
        ExactRatio::new(3, 2).expect("1.50")
    );
    assert_eq!(p10.dry_delta_vs_weight_limited, ExactRatio::zero());

    // HAUL-11: cube-limited 16 cy * 1.35 = 21.60 wet = 20.304 dry (-13.60%).
    let p11 = binding_payload(
        Pounds(80_000),
        Pounds(30_000),
        ExactRatio::from_int(16),
        density,
        m6,
    )
    .expect("HAUL-11 payload");
    assert_eq!(p11.limiting_factor, PayloadLimitingFactor::Cube);
    assert_eq!(
        p11.binding_pair.wet_st,
        ExactRatio::new(108, 5).expect("21.60")
    );
    assert_eq!(
        p11.binding_pair.dry_st,
        ExactRatio::new(2538, 125).expect("20.304")
    );
    assert_eq!(
        p11.binding_pair.water_st,
        ExactRatio::new(162, 125).expect("1.296")
    );
    assert_eq!(
        p11.dry_delta_vs_weight_limited,
        ExactRatio::new(-17, 125).expect("-13.60%")
    );

    // Explicit integer-load quantization with exact remainder (§20.4):
    // 100 dry st / 23.50 dry st per load = 4 full loads (94 dry st) + 6 dry st remainder -> 5 loads ceil.
    let q = quantize_dry_demand_to_loads(ExactRatio::from_int(100), &p10.binding_pair)
        .expect("quantize");
    assert_eq!(q.full_loads, 4);
    assert_eq!(q.total_loads_ceil, 5);
    assert_eq!(q.remainder_dry_st, ExactRatio::from_int(6));

    // Exact lb <-> st <-> t and wet <-> dry round trips.
    let lb = Pounds(50_000);
    let st = lb.to_short_tons().expect("to_st");
    let t = short_tons_to_metric_tonnes(st).expect("to_t");
    assert_eq!(metric_tonnes_to_short_tons(t).expect("back_st"), st);
    assert_eq!(Pounds::from_metric_tonnes_exact(t).expect("back_lb"), lb);
    let roundtrip_pair =
        MassBasisPair::from_dry_st(p11.binding_pair.dry_st, m6).expect("wet/dry roundtrip");
    assert_eq!(roundtrip_pair, p11.binding_pair);

    // Tare > max_legal_gross_lb refused.
    assert!(
        binding_payload(
            Pounds(42_000),
            Pounds(44_000),
            ExactRatio::from_int(16),
            density,
            m6
        )
        .is_err()
    );
}

#[test]
fn scope_posting_gate_return_lot_service_and_unknown_metadata_controls() {
    let roster = load_pinned_roster().expect("pinned roster");
    let by_step: BTreeMap<String, HaulFixture> =
        roster.into_iter().map(|f| (f.step_id.clone(), f)).collect();

    // HAUL-12 tare breach -> Hold, no payload.
    let r12 = run_case(&by_step["haul-12"], GATE_HAUL_01_CUT).expect("haul-12");
    assert_eq!(r12.assessment.outcome, HaulOutcomeClass::Hold);
    assert!(!r12.assessment.firm_assessment);
    assert!(r12.assessment.payload.is_none());

    // HAUL-13 gross-only without axle evidence -> Unproved, exit 4, FQUARRY-REF-453.
    let r13 = run_case(&by_step["haul-13"], GATE_HAUL_01_CUT).expect("haul-13");
    assert_eq!(r13.assessment.outcome, HaulOutcomeClass::Unproved);
    assert_eq!(r13.assessment.exit_code, FQUARRY_REF_453_EXIT);
    assert_eq!(
        r13.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_453)
    );

    // HAUL-14 grandfather in force -> Legal citing row; HAUL-15 expired -> 432/3; HAUL-16 nondivisible permit -> 432/3.
    let r14 = run_case(&by_step["haul-14"], GATE_HAUL_01_CUT).expect("haul-14");
    assert_eq!(r14.assessment.outcome, HaulOutcomeClass::Legal);
    assert_eq!(
        r14.assessment.cited_rule.as_deref(),
        Some("TX-GF-1956-AGG-5AXLE")
    );
    let r16 = run_case(&by_step["haul-16"], GATE_HAUL_01_CUT).expect("haul-16");
    assert_eq!(r16.assessment.outcome, HaulOutcomeClass::Refused);
    assert_eq!(
        r16.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_432)
    );
    // Refused on the loaded truck, so nobody has looked at the way back.
    assert!(!r16.assessment.empty_return_legal);

    // HAUL-17 posting on loaded path -> primary refused 432/3, detour + separate empty return feasible.
    let r17 = run_case(&by_step["haul-17"], GATE_HAUL_01_CUT).expect("haul-17");
    assert_eq!(r17.assessment.outcome, HaulOutcomeClass::DetourFeasible);
    assert_eq!(
        r17.assessment.primary_path_refusal_code.as_deref(),
        Some(FQUARRY_REF_432)
    );
    assert_eq!(r17.assessment.loaded_path, "PATH-DETOUR-VERIFIED");
    assert_eq!(r17.assessment.empty_return, "PATH-DETOUR-EMPTY");

    // G-HAUL-1 negative control: soft-pricing a posted segment refuses with FQUARRY-REF-454 exit 3.
    let posted_segs = vec![RouteSegment {
        segment_id: "SEG-POSTED".to_string(),
        direction_allowed: true,
        weight_rule_known: true,
        posting: Some(SeasonalWeightOverride {
            max_gross_lb: 60_000,
            effective_start: "2026-03-01".to_string(),
            effective_end: "2026-05-15".to_string(),
        }),
        turn_gate_ok: true,
    }];
    let soft_err = evaluate_route_segments(&posted_segs, 80_000, "2026-04-10", true)
        .expect_err("soft pricing forbidden edge must refuse");
    assert_eq!(soft_err.code, FQUARRY_REF_454);
    assert_eq!(soft_err.exit_code, FQUARRY_REF_454_EXIT);

    // HAUL-18 nearest gate fails, alternate gate passes.
    let r18 = run_case(&by_step["haul-18"], GATE_HAUL_01_CUT).expect("haul-18");
    assert_eq!(
        r18.assessment.outcome,
        HaulOutcomeClass::AlternateGateFeasible
    );
    assert!(!r18.assessment.nearest_gate_certified);
    assert_eq!(r18.assessment.selected_gate, "GATE-ALT-02");

    // HAUL-19 loaded legal, empty return one-way infeasible -> 432/3.
    let r19 = run_case(&by_step["haul-19"], GATE_HAUL_01_CUT).expect("haul-19");
    assert_eq!(r19.assessment.outcome, HaulOutcomeClass::Refused);
    assert!(r19.assessment.loaded_path_legal);
    assert!(!r19.assessment.empty_return_legal);
    assert_eq!(
        r19.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_432)
    );

    // HAUL-20 expired source approval -> 870/3; HAUL-21 pending lot release -> 444/4;
    // HAUL-22 double-booked lot -> 304/6; HAUL-23 full yard -> Unavailable; HAUL-24 unknown rule -> 453/4.
    let r20 = run_case(&by_step["haul-20"], GATE_HAUL_01_CUT).expect("haul-20");
    assert_eq!(
        r20.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_870)
    );
    assert_eq!(r20.assessment.exit_code, FQUARRY_REF_870_EXIT);
    // The fixture lacks both the source approval and the use. Each one alone refuses a load that is legal otherwise.
    for missing in ["source_approval_valid", "product_use_approved"] {
        let mut lot = by_step["haul-05"].clone();
        lot.inputs.insert(
            missing.to_string(),
            fquarry_verify::known_answers::haul::TomlValue::Bool(false),
        );
        let alone = evaluate_fixture_inputs(&lot).expect(missing);
        assert_eq!(alone.refusal_code.as_deref(), Some(FQUARRY_REF_870));
        assert_eq!(alone.exit_code, FQUARRY_REF_870_EXIT);
        assert!(!alone.firm_assessment);
    }

    let r21 = run_case(&by_step["haul-21"], GATE_HAUL_01_CUT).expect("haul-21");
    assert_eq!(
        r21.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_444)
    );
    assert_eq!(r21.assessment.exit_code, FQUARRY_REF_444_EXIT);

    let r22 = run_case(&by_step["haul-22"], GATE_HAUL_01_CUT).expect("haul-22");
    assert_eq!(
        r22.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_304)
    );
    assert_eq!(r22.assessment.exit_code, FQUARRY_REF_304_EXIT);
    assert_eq!(r22.assessment.admitted_releases, Some(1));
    assert_eq!(r22.assessment.conflicting_releases, Some(1));

    let r23 = run_case(&by_step["haul-23"], GATE_HAUL_01_CUT).expect("haul-23");
    assert_eq!(r23.assessment.outcome, HaulOutcomeClass::Unavailable);
    assert!(!r23.assessment.firm_assessment);
    assert!(matches!(
        r23.assessment.atp,
        Some(AvailableToPromise::Unavailable { .. })
    ));

    let r24 = run_case(&by_step["haul-24"], GATE_HAUL_01_CUT).expect("haul-24");
    assert_eq!(
        r24.assessment.refusal_code.as_deref(),
        Some(FQUARRY_REF_453)
    );
    assert_eq!(r24.assessment.exit_code, FQUARRY_REF_453_EXIT);

    // Unknown axle layout metadata also fails closed with FQUARRY-REF-453 exit 4.
    let mut unknown_axle = by_step["haul-05"].clone();
    unknown_axle.inputs.insert(
        "axle_layout_known".to_string(),
        fquarry_verify::known_answers::haul::TomlValue::Bool(false),
    );
    let eval_unknown = evaluate_fixture_inputs(&unknown_axle).expect("eval unknown axle");
    assert_eq!(eval_unknown.outcome, HaulOutcomeClass::Refused);
    assert_eq!(eval_unknown.refusal_code.as_deref(), Some(FQUARRY_REF_453));
    assert_eq!(eval_unknown.exit_code, FQUARRY_REF_453_EXIT);
}

#[test]
fn refusal_code_mapping_matches_live_registries_refusals_toml_and_unregistered_fails() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read live registries/refusals.toml");
    verify_refusal_codes_against_registry_toml(&raw)
        .expect("all GATE-HAUL-01 refusal codes and exits must match registries/refusals.toml");

    // Negative control 1: tampered exit code (432 -> exit 6) fails binding check.
    let wrong_exit = raw.replacen(
        "code = \"FQUARRY-REF-432\"\nstatement = \"Road load or return breaches supported route rule, exit 3\"\ndefined_in = \"§20.6\"\nkind = \"claim_limit\"\nexit = 3",
        "code = \"FQUARRY-REF-432\"\nstatement = \"Road load or return breaches supported route rule, exit 3\"\ndefined_in = \"§20.6\"\nkind = \"claim_limit\"\nexit = 6",
        1,
    );
    assert!(verify_refusal_codes_against_registry_toml(&wrong_exit).is_err());

    // Negative control 2: fixture expecting an unregistered code fails run_case.
    let mut bad = load_pinned_roster().expect("roster").remove(1);
    bad.expected.insert(
        "refusal_code".to_string(),
        fquarry_verify::known_answers::haul::TomlValue::Str("FQUARRY-REF-999".to_string()),
    );
    assert!(run_case(&bad, GATE_HAUL_01_CUT).is_err());
}

#[test]
fn strict_toml_fixture_parser_negative_controls() {
    let valid = fs::read_to_string(fixtures_dir().join("haul-01.toml")).expect("read haul-01");
    assert!(HaulFixture::parse_toml(&valid).is_ok());

    // Duplicate key rejected.
    let dup_key = format!("{valid}\nextra_k = 1\nextra_k = 2\n");
    assert!(HaulFixture::parse_toml(&dup_key).is_err());

    // Duplicate table rejected.
    let dup_tbl = format!("{valid}\n[inputs]\nx = 1\n");
    assert!(HaulFixture::parse_toml(&dup_tbl).is_err());

    // Unknown top-level key rejected.
    let unknown_top = format!("unexpected_field = \"nope\"\n{valid}");
    assert!(HaulFixture::parse_toml(&unknown_top).is_err());

    // Unsupported schema version rejected.
    let bad_schema = valid.replace(
        "fquarry.gate_haul_01.fixture.v1",
        "fquarry.gate_haul_01.fixture.v2",
    );
    assert!(HaulFixture::parse_toml(&bad_schema).is_err());

    // Zero denominator in ExactRatio rejected.
    assert!(ExactRatio::new(10, 0).is_err());
}

fn build_gate_haul_01_trust_root_and_bundle(
    step_names: &[String],
    tamper_input_idx: Option<usize>,
) -> (TrustRoot, VerifyBundle) {
    let prod_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let mut inputs = gate_haul_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_HAUL_01_CUT.to_string(),
    ];
    let expected_outputs = rerun_gate_haul_01_v1(&inputs, &argv).expect("canonical rerun outputs");
    let out_map: BTreeMap<String, _> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps: Vec<String> = GATE_HAUL_01_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .chain(std::iter::once("mutated-controls".to_string()))
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_HAUL_01_ROSTER_ID.to_string(),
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
            expected_cut: GATE_HAUL_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-09-clean-tree"),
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
        gate: GateId::new(GATE_HAUL_01_ID).expect("gate id"),
        scope: "bd-021.09-gate-haul-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_haul_01_mutated_controls_digest(),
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
                allowed_values: vec![GATE_HAUL_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("fhwa-23cfr658.17-std".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateHaul01V1,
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
        trust_root_id: "bd-021-09-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-haul").expect("verifier"),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-haul").expect("producer"),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-haul").expect("witness"),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };

    if let Some(idx) = tamper_input_idx {
        inputs[idx].digest = blake3_wire_digest(b"tampered-fixture-bytes");
    }

    let run_id = "bd-021-09-unit-run".to_string();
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
            serde_json::Value::String(GATE_HAUL_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: name.clone(),
            world: WorldRef::Replay,
            command: format!("gate-haul-01 --step {name}"),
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
        witness_principal: PrincipalId::new("fquarry-witness-haul").expect("wit"),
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
        gate: GateId::new(GATE_HAUL_01_ID).expect("gate"),
        registered_stage: stage_digest,
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload: witness.clone(),
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "0123456789abcdef0123456789abcdef01234567".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: expected_outputs,
        producer: PrincipalId::new("fquarry-producer-haul").expect("producer"),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-haul").expect("p"),
                storage: StorageRef("file:///spool/bd-021-09.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("fhwa-23cfr658.17-std".to_string()),
                derivation: blake3_wire_digest(b"fhwa-23cfr658.17-2026-11-28"),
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
fn bd013_verify_bundle_gate_haul_01_pass_and_mutated_bundle_negatives() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateHaul01V1).unwrap(),
        r#"{"kind":"builtin_gate_haul01_v1"}"#
    );
    let all_steps: Vec<String> = GATE_HAUL_01_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .chain(std::iter::once("mutated-controls".to_string()))
        .collect();

    // Positive: complete 24 cases + mutated-controls -> sealed GateVerdict::Pass (exit 0).
    let (root, bundle) = build_gate_haul_01_trust_root_and_bundle(&all_steps, None);
    let report = verify_bundle(&root, &bundle, &VerifyContext::default());
    assert!(
        report.closes_gate(),
        "positive GATE-HAUL-01 bundle must Pass: {:?}",
        report.verdict()
    );
    assert!(report.synthetic());

    // Negative 1: omitted case step (haul-24) -> Fail (StepCoverage, exit 8).
    let omit_steps: Vec<String> = all_steps
        .iter()
        .filter(|s| s.as_str() != "haul-24")
        .cloned()
        .collect();
    let (root_omit, bundle_omit) = build_gate_haul_01_trust_root_and_bundle(&omit_steps, None);
    let rep_omit = verify_bundle(&root_omit, &bundle_omit, &VerifyContext::default());
    assert!(!rep_omit.closes_gate());
    assert!(matches!(
        rep_omit.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Negative 2: reordered case steps -> Fail (StepCoverage, exit 8).
    let mut reord = all_steps.clone();
    reord.swap(1, 2);
    let (root_reord, bundle_reord) = build_gate_haul_01_trust_root_and_bundle(&reord, None);
    let rep_reord = verify_bundle(&root_reord, &bundle_reord, &VerifyContext::default());
    assert!(!rep_reord.closes_gate());
    assert!(matches!(
        rep_reord.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Negative 3: duplicated case step -> Fail (StepCoverage, exit 8).
    let mut dup = vec!["haul-01".to_string()];
    dup.extend(all_steps.iter().cloned());
    let (root_dup, bundle_dup) = build_gate_haul_01_trust_root_and_bundle(&dup, None);
    let rep_dup = verify_bundle(&root_dup, &bundle_dup, &VerifyContext::default());
    assert!(!rep_dup.closes_gate());
    assert!(matches!(
        rep_dup.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Negative 4: tampered pinned fixture input digest -> Fail (RerunOutputMismatch, exit 8).
    let (root_tamper, bundle_tamper) =
        build_gate_haul_01_trust_root_and_bundle(&all_steps, Some(0));
    let rep_tamper = verify_bundle(&root_tamper, &bundle_tamper, &VerifyContext::default());
    assert!(!rep_tamper.closes_gate());
    assert!(matches!(
        rep_tamper.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));
}

#[test]
fn fquarry_verify_cli_bundle_accepts_gate_haul_01_and_rejects_mutated_bundles() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().expect("tempdir");
    let trust_dir = tmp.path().join("verifier");
    fs::create_dir(&trust_dir).expect("create verifier dir");
    fs::set_permissions(&trust_dir, fs::Permissions::from_mode(0o700)).expect("chmod 0700");

    let all_steps: Vec<String> = GATE_HAUL_01_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .chain(std::iter::once("mutated-controls".to_string()))
        .collect();
    let (root, pos_bundle) = build_gate_haul_01_trust_root_and_bundle(&all_steps, None);

    let trust_path = trust_dir.join("trust_root.json");
    fs::write(
        &trust_path,
        to_jcs_bytes(&root, VERIFY_BUDGET).expect("root jcs"),
    )
    .expect("write trust_root");
    fs::set_permissions(&trust_path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");

    let pos_path = tmp.path().join("positive.json");
    fs::write(
        &pos_path,
        to_jcs_bytes(&pos_bundle, VERIFY_BUDGET).expect("pos jcs"),
    )
    .expect("write positive");

    let bin = env!("CARGO_BIN_EXE_fquarry-verify");
    let pos_out = Command::new(bin)
        .env_clear()
        .args([
            "bundle",
            "--trust",
            trust_path.to_str().expect("trust path"),
            "--json",
            pos_path.to_str().expect("pos path"),
        ])
        .output()
        .expect("run fquarry-verify positive");
    assert_eq!(
        pos_out.status.code(),
        Some(0),
        "positive CLI verify failed: stdout={} stderr={}",
        String::from_utf8_lossy(&pos_out.stdout),
        String::from_utf8_lossy(&pos_out.stderr)
    );
    let pos_env: serde_json::Value =
        serde_json::from_slice(&pos_out.stdout).expect("parse positive JSON envelope");
    assert_eq!(pos_env["status"].as_str(), Some("Ok"));
    assert_eq!(pos_env["synthetic"].as_bool(), Some(true));
    assert_eq!(pos_env["data"]["gate"].as_str(), Some(GATE_HAUL_01_ID));
    assert!(
        pos_env["data"]["verdict"]["Pass"]["independent_rerun"]
            .as_str()
            .is_some_and(|s| s.starts_with("rcpt:verify:") && s.len() == "rcpt:verify:".len() + 64),
        "expected Pass receipt_id in CLI output: {pos_env}"
    );

    // Three mutated bundles: omit haul-24, reorder, duplicate -> each must exit 8.
    let omit_steps: Vec<String> = all_steps
        .iter()
        .filter(|s| s.as_str() != "haul-24")
        .cloned()
        .collect();
    let mut reord_steps = all_steps.clone();
    reord_steps.swap(1, 2);
    let mut dup_steps = vec!["haul-01".to_string()];
    dup_steps.extend(all_steps.iter().cloned());

    for (label, steps) in [
        ("omit", omit_steps),
        ("reorder", reord_steps),
        ("duplicate", dup_steps),
    ] {
        let (_, mut_bundle) = build_gate_haul_01_trust_root_and_bundle(&steps, None);
        let p = tmp.path().join(format!("mutated_{label}.json"));
        fs::write(
            &p,
            to_jcs_bytes(&mut_bundle, VERIFY_BUDGET).expect("mut jcs"),
        )
        .expect("write mutated");
        let out = Command::new(bin)
            .env_clear()
            .args([
                "bundle",
                "--trust",
                trust_path.to_str().expect("trust path"),
                "--json",
                p.to_str().expect("mut path"),
            ])
            .output()
            .expect("run fquarry-verify mutated");
        assert_eq!(
            out.status.code(),
            Some(8),
            "mutated `{label}` must exit 8, got {:?}",
            out.status.code()
        );
    }
}
