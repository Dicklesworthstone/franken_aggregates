#![forbid(unsafe_code)]
//! Unit, §31.4 BoundDisposition table, registry-binding, BD-013 trust-root, mutated-control,
//! and live CLI subprocess tests for `GATE-TWIN-01` M0 (`BD-021.14` / `fq-gwx`).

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
use fquarry_verify::known_answers::twin::{
    AbsenceKind, BigNat, BigRat, BitemporalAssertion, BoundDisposition, BoundStatuses,
    BoundaryKind, CellValue, CoverageStatus, DatedCrosswalk, DirectionStatus,
    DisclosedReserveResourceTable, EXACT_ST_TO_MT_DEN, EXACT_ST_TO_MT_NUM, FQUARRY_REF_252,
    FQUARRY_REF_252_EXIT, FQUARRY_REF_254, FQUARRY_REF_254_EXIT, FQUARRY_REF_270,
    FQUARRY_REF_270_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_450,
    FQUARRY_REF_450_EXIT, FQUARRY_REF_451, FQUARRY_REF_451_EXIT, FQUARRY_REF_452,
    FQUARRY_REF_452_EXIT, FQUARRY_REF_870, FQUARRY_REF_870_EXIT, FeasibilityStatus,
    GATE_TWIN_01_CASE_IDS, GATE_TWIN_01_CUT, GATE_TWIN_01_ID, GATE_TWIN_01_MUTATED_CONTROL_IDS,
    GATE_TWIN_01_ROSTER_ID, GATE_TWIN_01_STEP_IDS, IdNamespace, IdentityEdge,
    IssuerDisclosureSelection, IssuerPropertyDisclosure, LineageRole, LotMovement,
    MassQuantumSpecId, MaterialityStatus, NodePeriodBalance, NumericalProofStatus,
    ObservationOperator, OperationEpisode, PermitMeasurementRow, PropertyDisclosureKind,
    PropertySelectionScope, PublishedRelease, QualificationKey, QualificationRecord, QuantityRange,
    REGISTERED_TWIN_REFUSALS, RelationGrade, RelationKey, RelationPurpose,
    ReserveBridgeSnapshotMirror, ReservePriceBasisMirror, RouteCandidate, SiteInferenceState,
    SkMaterialClass, SourceObservationClass, TWIN_FIXTURE_SCHEMA_V1, TemporalStamp, TimeInterval,
    TwinCaseKind, TwinMassUnit, TwinRatio, TypedElementId, ValidationClaimKind, VerificationStatus,
    apply_item_1304_disclosure, apply_none_individually_material_filing,
    attempt_reserve_disclosure_write_to_bridge, certify_identity_relation,
    check_disclosure_production_vs_capacity, check_dispatch_information_cut,
    check_joint_release_differencing, check_prospective_cut, check_validation_ancestry,
    check_validation_split, classify_interval_statuses, convert_verified_mass,
    cut_and_validate_portable_episodes, derive_bound_disposition, evaluate_delivered_routes,
    evaluate_identity_resolution, evaluate_measurement_group_alternatives,
    evaluate_qualification_lookup, evaluate_rail_option_value,
    evaluate_retained_rollup_discrepancy, evaluate_suppression_cells, evaluate_vintage_rollup,
    gate_twin_01_mutated_controls_digest, gate_twin_01_pinned_inputs, join_operator_observations,
    load_pinned_roster, load_roster_from_dir, parse_fixture_toml,
    request_site_certified_from_disclosure, rerun_gate_twin_01_v1, rollup_lot_movements, run_case,
    run_mutated_control, select_as_of, sites_state_digest, sum_verified_masses,
    verify_node_balance, verify_refusal_registry_rows,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-twin-01")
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

fn r(num: i128, den: u128) -> TwinRatio {
    TwinRatio::new(num, den).expect("valid TwinRatio")
}

fn br(num: i128, den: u128) -> BigRat {
    BigRat::from_frac(num, den).expect("valid BigRat")
}

#[test]
fn twin_ratio_bigrat_and_enums_parse_and_reject_malformed() {
    assert_eq!(
        TwinRatio::parse_canonical_json(r#"{"num":"114","den":"5"}"#).unwrap(),
        r(114, 5)
    );
    assert_eq!(
        TwinRatio::parse_canonical_json(r#"{"num":"-18000","den":"1"}"#).unwrap(),
        r(-18_000, 1)
    );
    assert_eq!(
        TwinRatio::parse_canonical_json(r#"{"num":"0","den":"1"}"#).unwrap(),
        r(0, 1)
    );
    assert_eq!(r(131, 5).to_canonical_json(), r#"{"num":"131","den":"5"}"#);

    for bad in [
        r#"{"num":"2","den":"4"}"#,
        r#"{"num":"0","den":"5"}"#,
        r#"{"num":"1","den":"0"}"#,
        r#"{"num":"-0","den":"1"}"#,
        r#"{"num":"1.5","den":"1"}"#,
        "22.80",
    ] {
        let err = TwinRatio::parse_canonical_json(bad).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_439);
        assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    }

    // Exact half-even rounding and arbitrary-precision arithmetic.
    assert_eq!(br(114, 5).round_half_even_scaled(2).unwrap(), 2280);
    assert_eq!(br(131, 5).round_half_even_scaled(2).unwrap(), 2620);
    assert_eq!(br(25, 8).round_half_even_scaled(2).unwrap(), 312);
    assert_eq!(br(-25, 8).round_half_even_scaled(2).unwrap(), -312);
    assert_eq!(
        BigNat::from_u128(100_000)
            .mul(&BigNat::from_u128(EXACT_ST_TO_MT_NUM as u128))
            .to_decimal_string(),
        "4535923700000"
    );

    // Enum parsing round-trips.
    assert_eq!(
        IdNamespace::parse("MshaMineId").unwrap(),
        IdNamespace::MshaMineId
    );
    assert!(IdNamespace::parse("InvalidNs").is_err());
    assert_eq!(
        RelationKey::parse("SamePhysicalSite").unwrap(),
        RelationKey::SamePhysicalSite
    );
    assert!(RelationKey::parse("UnknownRel").is_err());
    assert_eq!(
        ObservationOperator::parse("IssuerPropertyProduction").unwrap(),
        ObservationOperator::IssuerPropertyProduction
    );
    assert!(ObservationOperator::parse("BogusOp").is_err());
    assert_eq!(
        TwinCaseKind::parse(TwinCaseKind::OppositeDecisions.as_str()).unwrap(),
        TwinCaseKind::OppositeDecisions
    );
    assert!(TwinCaseKind::parse("bogus_case_kind").is_err());
    assert_eq!(
        SourceObservationClass::IssuerSummaryReserveTable.as_str(),
        "IssuerSummaryReserveTable"
    );
    assert_eq!(
        AbsenceKind::IssuerSelectionStatement.as_str(),
        "IssuerSelectionStatement"
    );
}

#[test]
fn twin_s31_4_bound_disposition_table_rows_1_to_9_and_m3_examples() {
    let m3 = br(3, 1);

    // Row 1: AllInfeasible -> AllActionsInfeasible; Conflict -> ModelConflict
    assert_eq!(
        derive_bound_disposition(&BoundStatuses {
            feasibility: FeasibilityStatus::AllInfeasible,
            direction: DirectionStatus::Positive,
            materiality: MaterialityStatus::AbovePositiveMargin,
            coverage: CoverageStatus::ExactPhysicalScope,
            proof: NumericalProofStatus::VerifiedOuter,
        }),
        BoundDisposition::AllActionsInfeasible
    );
    assert_eq!(
        derive_bound_disposition(&BoundStatuses {
            feasibility: FeasibilityStatus::Conflict,
            direction: DirectionStatus::ExactZero,
            materiality: MaterialityStatus::WithinMargin,
            coverage: CoverageStatus::ExactPhysicalScope,
            proof: NumericalProofStatus::VerifiedOuter,
        }),
        BoundDisposition::ModelConflict
    );

    // Row 2: ProposedInfeasible / BaselineUnavailable -> same name
    assert_eq!(
        derive_bound_disposition(&BoundStatuses {
            feasibility: FeasibilityStatus::ProposedInfeasible,
            direction: DirectionStatus::Positive,
            materiality: MaterialityStatus::AbovePositiveMargin,
            coverage: CoverageStatus::ExactPhysicalScope,
            proof: NumericalProofStatus::VerifiedOuter,
        }),
        BoundDisposition::ProposedInfeasible
    );
    assert_eq!(
        derive_bound_disposition(&BoundStatuses {
            feasibility: FeasibilityStatus::BaselineUnavailable,
            direction: DirectionStatus::Negative,
            materiality: MaterialityStatus::BeyondNegativeMargin,
            coverage: CoverageStatus::ExactPhysicalScope,
            proof: NumericalProofStatus::VerifiedOuter,
        }),
        BoundDisposition::BaselineUnavailable
    );

    // Row 3: feasibility = Open or proof = Unverified -> EnclosureUnresolved
    assert_eq!(
        derive_bound_disposition(&BoundStatuses {
            feasibility: FeasibilityStatus::Open,
            direction: DirectionStatus::Positive,
            materiality: MaterialityStatus::AbovePositiveMargin,
            coverage: CoverageStatus::ExactPhysicalScope,
            proof: NumericalProofStatus::VerifiedOuter,
        }),
        BoundDisposition::EnclosureUnresolved
    );
    assert_eq!(
        derive_bound_disposition(&BoundStatuses {
            feasibility: FeasibilityStatus::PairedThroughout,
            direction: DirectionStatus::Positive,
            materiality: MaterialityStatus::AbovePositiveMargin,
            coverage: CoverageStatus::ExactPhysicalScope,
            proof: NumericalProofStatus::Unverified,
        }),
        BoundDisposition::EnclosureUnresolved
    );

    // Row 4: ExactZero -> ExactIndifference
    let exact_zero = classify_interval_statuses(
        &br(0, 1),
        &br(0, 1),
        &m3,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(exact_zero.direction, DirectionStatus::ExactZero);
    assert_eq!(
        derive_bound_disposition(&exact_zero),
        BoundDisposition::ExactIndifference
    );

    // Plan m = 3 examples (§31.4 lines 9430-9456):
    // [3, 4] at m = 3 -> Positive + MaterialityUnresolved (L > m is strict!) -> Row 7 EnclosureUnresolved
    let s_3_4 = classify_interval_statuses(
        &br(3, 1),
        &br(4, 1),
        &m3,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(s_3_4.direction, DirectionStatus::Positive);
    assert_eq!(s_3_4.materiality, MaterialityStatus::Unresolved);
    assert_eq!(
        derive_bound_disposition(&s_3_4),
        BoundDisposition::EnclosureUnresolved
    );

    // [1, 4] at m = 3 -> Positive + Unresolved -> Row 7 EnclosureUnresolved
    let s_1_4 = classify_interval_statuses(
        &br(1, 1),
        &br(4, 1),
        &m3,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(s_1_4.direction, DirectionStatus::Positive);
    assert_eq!(
        derive_bound_disposition(&s_1_4),
        BoundDisposition::EnclosureUnresolved
    );

    // [-3, 3] at m = 3 -> WithinMargin -> Row 5 BelowMateriality (even with witnesses!)
    let s_neg3_3 = classify_interval_statuses(
        &br(-3, 1),
        &br(3, 1),
        &m3,
        true,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(s_neg3_3.materiality, MaterialityStatus::WithinMargin);
    assert_eq!(
        derive_bound_disposition(&s_neg3_3),
        BoundDisposition::BelowMateriality
    );

    // [1, 2] and [-2, -1] at m = 3 -> preserve Positive/Negative + WithinMargin -> Row 5 BelowMateriality
    let s_1_2 = classify_interval_statuses(
        &br(1, 1),
        &br(2, 1),
        &m3,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(s_1_2.direction, DirectionStatus::Positive);
    assert_eq!(
        derive_bound_disposition(&s_1_2),
        BoundDisposition::BelowMateriality
    );

    // [-4, 4] at m = 3 WITHOUT witnesses -> Row 7 EnclosureUnresolved
    let s_neg4_4_no_wit = classify_interval_statuses(
        &br(-4, 1),
        &br(4, 1),
        &m3,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(s_neg4_4_no_wit.direction, DirectionStatus::Unresolved);
    assert_eq!(
        derive_bound_disposition(&s_neg4_4_no_wit),
        BoundDisposition::EnclosureUnresolved
    );

    // [-4, 4] at m = 3 WITH opposite-sign feasible witnesses -> Row 6 FeasibleSignFlip
    let s_neg4_4_wit = classify_interval_statuses(
        &br(-4, 1),
        &br(4, 1),
        &m3,
        true,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ExactPhysicalScope,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(s_neg4_4_wit.direction, DirectionStatus::FeasibleReversal);
    assert_eq!(
        derive_bound_disposition(&s_neg4_4_wit),
        BoundDisposition::FeasibleSignFlip
    );

    // Row 8: beyond-margin sign with ExactPhysicalScope or JointStatisticalScope -> CertifiedSign
    for cov in [
        CoverageStatus::ExactPhysicalScope,
        CoverageStatus::JointStatisticalScope,
    ] {
        let s_pos = classify_interval_statuses(
            &br(4, 1),
            &br(5, 1),
            &m3,
            false,
            FeasibilityStatus::PairedThroughout,
            cov,
            NumericalProofStatus::VerifiedOuter,
        )
        .unwrap();
        assert_eq!(
            derive_bound_disposition(&s_pos),
            BoundDisposition::CertifiedSign
        );
        let s_neg = classify_interval_statuses(
            &br(-5, 1),
            &br(-4, 1),
            &m3,
            false,
            FeasibilityStatus::PairedThroughout,
            cov,
            NumericalProofStatus::VerifiedOuter,
        )
        .unwrap();
        assert_eq!(
            derive_bound_disposition(&s_neg),
            BoundDisposition::CertifiedSign
        );
    }

    // Row 9: beyond-margin sign with ConditionalOnly -> EnclosureUnresolved
    let s_cond = classify_interval_statuses(
        &br(4, 1),
        &br(5, 1),
        &m3,
        false,
        FeasibilityStatus::PairedThroughout,
        CoverageStatus::ConditionalOnly,
        NumericalProofStatus::VerifiedOuter,
    )
    .unwrap();
    assert_eq!(
        derive_bound_disposition(&s_cond),
        BoundDisposition::EnclosureUnresolved
    );
}

#[test]
fn twin_bitemporal_2025_02_10_boundary_episodes_balance_and_operator_refusals() {
    // 1. Bitemporal as_of(valid_at, known_at) across 2025-02-10 in both directions.
    let site = TypedElementId::new(IdNamespace::SiteId, "SITE-SUMMIT");
    let pre = TypedElementId::new(IdNamespace::EntityId, "SUMMIT");
    let post = TypedElementId::new(IdNamespace::EntityId, "QUIKRETE");
    let assertions = vec![
        BitemporalAssertion {
            id: "a1".to_string(),
            relation: RelationKey::LegalParent,
            subject: site.clone(),
            object: pre.clone(),
            valid_start: 20200101,
            valid_end: None,
            first_available: 20200101,
            recorded_at: 20200101,
            supersedes: None,
            asset_scoped: false,
        },
        BitemporalAssertion {
            id: "a2".to_string(),
            relation: RelationKey::LegalParent,
            subject: site.clone(),
            object: post.clone(),
            valid_start: 20250210,
            valid_end: None,
            first_available: 20250212,
            recorded_at: 20250212,
            supersedes: Some("a1".to_string()),
            asset_scoped: false,
        },
    ];
    // valid_at = 2025-02-09 (before closing) even with late known_at -> pre
    assert_eq!(
        select_as_of(
            &assertions,
            &site,
            RelationKey::LegalParent,
            20250209,
            20250220
        )
        .unwrap()
        .object,
        pre
    );
    // valid_at = 2025-02-10, known_at = 2025-02-11 (before filing availability) -> pre
    assert_eq!(
        select_as_of(
            &assertions,
            &site,
            RelationKey::LegalParent,
            20250210,
            20250211
        )
        .unwrap()
        .object,
        pre
    );
    // valid_at = 2025-02-10, known_at = 2025-02-12 (at availability) -> post
    assert_eq!(
        select_as_of(
            &assertions,
            &site,
            RelationKey::LegalParent,
            20250210,
            20250212
        )
        .unwrap()
        .object,
        post
    );
    // Prospective cut requiring post before availability refuses FQUARRY-REF-451 exit 6.
    let err_cut = check_prospective_cut(
        &assertions,
        &site,
        RelationKey::LegalParent,
        &post,
        20250210,
        20250211,
    )
    .unwrap_err();
    assert_eq!(err_cut.code, FQUARRY_REF_451);
    assert_eq!(err_cut.exit_code, FQUARRY_REF_451_EXIT);

    // 2. Episode cutting and single allocation per concurrent interval (INV-TWIN-3).
    let plant = TypedElementId::new(IdNamespace::PlantId, "P1");
    let h1 = TypedElementId::new(IdNamespace::SiteId, "S1");
    let h2 = TypedElementId::new(IdNamespace::SiteId, "S2");
    let seq_eps = vec![
        OperationEpisode {
            plant: plant.clone(),
            possible_hosts: vec![h1.clone()],
            assigned_host: Some(h1.clone()),
            valid: TimeInterval::new(20260101, 20260201).unwrap(),
            hours: 100,
            mass_quanta: 10_000,
            evidence: vec!["e1".to_string()],
        },
        OperationEpisode {
            plant: plant.clone(),
            possible_hosts: vec![h2.clone()],
            assigned_host: Some(h2.clone()),
            valid: TimeInterval::new(20260201, 20260301).unwrap(),
            hours: 150,
            mass_quanta: 15_000,
            evidence: vec!["e2".to_string()],
        },
    ];
    let cut_ok = cut_and_validate_portable_episodes(&seq_eps).unwrap();
    assert_eq!(cut_ok.cut_episode_count, 2);
    assert_eq!(cut_ok.total_hours, 250);
    assert_eq!(cut_ok.total_mass_quanta, 25_000);

    let mut bad_overlap = seq_eps;
    bad_overlap[1].valid = TimeInterval::new(20260115, 20260301).unwrap();
    let err_ov = cut_and_validate_portable_episodes(&bad_overlap).unwrap_err();
    assert_eq!(err_ov.code, FQUARRY_REF_452);
    assert_eq!(err_ov.exit_code, FQUARRY_REF_452_EXIT);

    // 3. Exact integer balance & operator-join refusal.
    let closed_bal = NodePeriodBalance {
        node_id: "N1".to_string(),
        period: "2026Q1".to_string(),
        product: "57".to_string(),
        quantum_spec: MassQuantumSpecId("mqs:1st".to_string()),
        opening: 10,
        saleable_created: 0,
        accepted_receipts: 0,
        closing: 0,
        outbound: 0,
        local_use: 10,
        recorded_loss: 0,
    };
    assert_eq!(verify_node_balance(&closed_bal).unwrap(), 0);
    let mut open_bal = closed_bal;
    open_bal.local_use = 9;
    assert_eq!(
        verify_node_balance(&open_bal).unwrap_err().code,
        FQUARRY_REF_439
    );

    let op_err = join_operator_observations(
        ObservationOperator::SoldOrUsedByProducer,
        ObservationOperator::GrossExtraction,
    )
    .unwrap_err();
    assert_eq!(op_err.code, FQUARRY_REF_452);
    assert_eq!(op_err.exit_code, FQUARRY_REF_452_EXIT);
    assert_eq!(
        join_operator_observations(
            ObservationOperator::GrossExtraction,
            ObservationOperator::GrossExtraction
        )
        .unwrap(),
        ObservationOperator::GrossExtraction
    );
}

#[test]
fn twin_domain_evaluators_cover_every_helper_and_refusal_edge() {
    // Identity resolution + Grade-A direct certification passes when uncontradicted.
    let a = TypedElementId::new(IdNamespace::MshaMineId, "12-345");
    let b = TypedElementId::new(IdNamespace::StatePermitId, "12-345");
    assert_ne!(a, b);
    let res = evaluate_identity_resolution(&a, &b, &[], false);
    assert_eq!(res.distinct_typed_ids, 2);
    assert_eq!(res.automatic_merges, 0);
    let grade_a = IdentityEdge {
        id: "e:grade-a".to_string(),
        relation: RelationKey::SamePhysicalSite,
        from: a.clone(),
        to: b.clone(),
        time: TemporalStamp {
            valid_start: 20250101,
            valid_end: None,
            first_available: 20250101,
            recorded_at: 20250101,
        },
        purpose: RelationPurpose::Rollup,
        grade: RelationGrade::A,
        evidence: vec!["ev1".to_string()],
        alternatives: "alt1".to_string(),
        supersedes: None,
    };
    assert!(
        certify_identity_relation(
            &[grade_a],
            &a,
            &b,
            RelationKey::SamePhysicalSite,
            false,
            20260101,
            20260101
        )
        .is_ok()
    );

    // Measurement group alternatives + split blocking.
    let rows = vec![
        PermitMeasurementRow {
            permit_id: "P1".to_string(),
            site_name: "G".to_string(),
            quantity_source_tons: 193_414,
            hours: 9_761,
            measurement_group: Some("mg1".to_string()),
        },
        PermitMeasurementRow {
            permit_id: "P2".to_string(),
            site_name: "GN".to_string(),
            quantity_source_tons: 193_414,
            hours: 9_761,
            measurement_group: Some("mg1".to_string()),
        },
    ];
    let alt = evaluate_measurement_group_alternatives(&rows).unwrap();
    assert_eq!(alt.independent_sum_source_tons, 386_828);
    assert_eq!(alt.shared_sum_source_tons, 193_414);
    assert_eq!(alt.unresolved_sensitivity_source_tons, 193_414);
    assert_eq!(
        check_validation_split(&rows[0..1], &rows[1..2])
            .unwrap_err()
            .code,
        FQUARRY_REF_270
    );
    assert!(check_validation_split(&rows, &[]).is_ok());

    // Vintage crosswalk.
    let recs = vec![
        fquarry_verify::known_answers::twin::VintageRecord {
            permit_id: "OLD".to_string(),
            county_fips: "42001".to_string(),
            vintage_year: 2024,
            mass_quanta: 100,
        },
        fquarry_verify::known_answers::twin::VintageRecord {
            permit_id: "NEW".to_string(),
            county_fips: "42003".to_string(),
            vintage_year: 2025,
            mass_quanta: 200,
        },
    ];
    assert_eq!(
        evaluate_vintage_rollup(&recs, &[]).unwrap_err().code,
        FQUARRY_REF_452
    );
    let cw = DatedCrosswalk {
        from_permit: "OLD".to_string(),
        to_permit: "NEW".to_string(),
        from_county_fips: "42001".to_string(),
        to_county_fips: "42003".to_string(),
        from_vintage: 2024,
        to_vintage: 2025,
        effective_date: 20250101,
    };
    assert_eq!(
        evaluate_vintage_rollup(&recs, &[cw]).unwrap().total_quanta,
        300
    );

    // Qualification lookup + expiry + yard + wrong use.
    let qk = QualificationKey {
        program: "P".to_string(),
        issuer: "TxDOT".to_string(),
        producer_id: "0050448".to_string(),
        material_code: "019".to_string(),
        use_class: "concrete".to_string(),
        method_edition: "2026".to_string(),
    };
    let qr = QualificationRecord {
        key: qk.clone(),
        rating_value: r(22, 1),
        valid_start: 20260101,
        valid_end: 20260630,
        active: true,
        covers_yard_lot: false,
    };
    assert_eq!(
        evaluate_qualification_lookup(std::slice::from_ref(&qr), &qk, 20260615, false).unwrap(),
        r(22, 1)
    );
    assert_eq!(
        evaluate_qualification_lookup(std::slice::from_ref(&qr), &qk, 20260701, false)
            .unwrap_err()
            .code,
        FQUARRY_REF_870
    );
    assert_eq!(
        evaluate_qualification_lookup(&[qr], &qk, 20260615, true)
            .unwrap_err()
            .code,
        FQUARRY_REF_870
    );

    // Delivered routes negative weight refusal.
    let neg_route = RouteCandidate {
        candidate_id: "bad".to_string(),
        origin_in_source_county: true,
        qualified: true,
        fob_usd_per_st: br(18, 1),
        road_miles: Some(br(-5, 1)),
        road_rate_usd_per_st_mi: Some(br(1, 5)),
        rail_usd_per_st: br(0, 1),
        transfer_handling_usd_per_st: br(0, 1),
    };
    assert_eq!(
        evaluate_delivered_routes(&[neg_route], false)
            .unwrap_err()
            .code,
        FQUARRY_REF_452
    );

    // Unit conversion exact factor + unverified refusal.
    let mt = convert_verified_mass(
        &br(100_000, 1),
        TwinMassUnit::ShortTon,
        TwinMassUnit::MetricTonne,
    )
    .unwrap();
    assert_eq!(mt, br(45_359_237, 500));
    assert_eq!(
        sum_verified_masses(
            &[(br(10, 1), TwinMassUnit::SourceTonUnverified)],
            TwinMassUnit::ShortTon
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_452
    );
    let _ = EXACT_ST_TO_MT_DEN;

    // Duplicate lot movement idempotent retry & conflicting duplicate refusal.
    let mv = LotMovement {
        movement_key: "k1".to_string(),
        lot_id: "l1".to_string(),
        from_node: "A".to_string(),
        to_node: "B".to_string(),
        quanta: 10,
        crosses_boundary: BoundaryKind::Outbound,
        is_final_consumption: true,
    };
    assert_eq!(
        rollup_lot_movements(&[mv.clone(), mv.clone()])
            .unwrap()
            .final_consumption_quanta,
        10
    );
    let mut mv_conflict = mv.clone();
    mv_conflict.quanta = 20;
    assert_eq!(
        rollup_lot_movements(&[mv, mv_conflict]).unwrap_err().code,
        FQUARRY_REF_439
    );

    // Suppression, joint differencing, ancestry, dispatch cut, rail option, retained discrepancy.
    let cells_vec = vec![
        ("A".to_string(), CellValue::Observed(100)),
        (
            "B".to_string(),
            CellValue::Suppressed(AbsenceKind::WithheldW),
        ),
    ];
    assert_eq!(
        evaluate_suppression_cells(&cells_vec, true)
            .unwrap_err()
            .code,
        FQUARRY_REF_254
    );
    assert_eq!(
        evaluate_suppression_cells(&cells_vec, false).unwrap(),
        (100, 1)
    );
    let mut cells_map = BTreeMap::new();
    cells_map.insert("A".to_string(), CellValue::Observed(100));
    cells_map.insert(
        "B".to_string(),
        CellValue::Suppressed(AbsenceKind::WithheldW),
    );
    let rel = PublishedRelease {
        release_id: "r1".to_string(),
        covered_cell_ids: BTreeSet::from(["A".to_string(), "B".to_string()]),
        published_total: 150,
    };
    assert_eq!(
        check_joint_release_differencing(&cells_map, &[rel])
            .unwrap_err()
            .code,
        FQUARRY_REF_252
    );

    assert_eq!(
        check_validation_ancestry(
            &["msha".to_string()],
            &[("msha".to_string(), LineageRole::EstimatorInput)],
            ValidationClaimKind::IndependentStructuralTest
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_270
    );
    assert_eq!(
        check_dispatch_information_cut(100, 200).unwrap_err().code,
        FQUARRY_REF_451
    );
    assert!(check_dispatch_information_cut(200, 200).is_ok());
    assert_eq!(
        evaluate_rail_option_value(29_000, 0, 35_000, 15_000, &br(3, 1), &br(18_000, 1)).unwrap(),
        br(0, 1)
    );
    let disc = evaluate_retained_rollup_discrepancy(103_947_203, 103_945_203, 128_800, 126_800);
    assert_eq!(disc.statewide_delta, 2_000);
    assert!(disc.matches_county);
    assert!(!disc.plugged);

    // IssuerPropertyDisclosure helpers (P1..P5).
    let issuer = TypedElementId::new(IdNamespace::EntityId, "E");
    let s1 = TypedElementId::new(IdNamespace::SiteId, "S1");
    let s2 = TypedElementId::new(IdNamespace::SiteId, "S2");
    let st = vec![
        SiteInferenceState {
            site_id: s1.clone(),
            coverage_count: 1,
            interval: QuantityRange {
                lower: br(100, 1),
                upper: br(200, 1),
                unit: TwinMassUnit::ShortTon,
            },
            measured_obs_value: Some(br(150, 1)),
            measured_obs_digest: Some(blake3_wire_digest(b"m1")),
            issuer_disclosures: Vec::new(),
        },
        SiteInferenceState {
            site_id: s2.clone(),
            coverage_count: 0,
            interval: QuantityRange {
                lower: br(50, 1),
                upper: br(300, 1),
                unit: TwinMassUnit::ShortTon,
            },
            measured_obs_value: None,
            measured_obs_digest: None,
            issuer_disclosures: Vec::new(),
        },
    ];
    let sel_sub = IssuerDisclosureSelection {
        id: "sel1".to_string(),
        issuer: issuer.clone(),
        filing: "f1".to_string(),
        period: TimeInterval::new(20250101, 20260101).unwrap(),
        scope: PropertySelectionScope::MaterialSubset {
            properties: vec![s1.clone()],
        },
        summary_tables: Vec::new(),
    };
    let disc_p = IssuerPropertyDisclosure {
        issuer: issuer.clone(),
        property: s1.clone(),
        filing: "f1".to_string(),
        kind: PropertyDisclosureKind::Item1304PropertyTable,
        period: TimeInterval::new(20250101, 20260101).unwrap(),
        operator: ObservationOperator::IssuerPropertyProduction,
        basis: "b".to_string(),
        reported_production: Some(QuantityRange {
            lower: br(175, 1),
            upper: br(175, 1),
            unit: TwinMassUnit::ShortTon,
        }),
        reported_reserves_resources: None,
        selection: "sel1".to_string(),
        verification: VerificationStatus::UnverifiedIssuerClaim,
    };
    let d_before = sites_state_digest(&st[1..]).unwrap();
    let out_p = apply_item_1304_disclosure(&st, &sel_sub, &disc_p).unwrap();
    assert_eq!(
        d_before,
        sites_state_digest(&out_p.updated_sites[1..]).unwrap()
    );
    assert_eq!(out_p.explicit_discrepancy, Some(br(25, 1)));
    assert_eq!(
        request_site_certified_from_disclosure(&sel_sub, &s2)
            .unwrap_err()
            .code,
        FQUARRY_REF_450
    );
    assert_eq!(
        check_disclosure_production_vs_capacity(&disc_p, ObservationOperator::DesignCapacity)
            .unwrap_err()
            .code,
        FQUARRY_REF_452
    );

    let sel_none = IssuerDisclosureSelection {
        id: "sel-none".to_string(),
        issuer,
        filing: "f2".to_string(),
        period: TimeInterval::new(20250101, 20260101).unwrap(),
        scope: PropertySelectionScope::NoneIndividuallyMaterial {
            statement_locator: "p41".to_string(),
        },
        summary_tables: vec!["div1".to_string()],
    };
    let none_out =
        apply_none_individually_material_filing(&st, &sel_none, "div1", &br(1_000, 1)).unwrap();
    assert_eq!(
        none_out.selection_absence,
        AbsenceKind::IssuerSelectionStatement
    );
    assert_eq!(none_out.narrowed_site_count, 0);

    let snap = ReserveBridgeSnapshotMirror::new("snap1", br(500, 1)).unwrap();
    let tbl = DisclosedReserveResourceTable {
        as_of: 20251231,
        point_of_reference: "fob".to_string(),
        price_basis: vec![ReservePriceBasisMirror {
            fiscal_year_end: "2025-12-31".to_string(),
            price_usd_per_st: br(20, 1),
            freight_basis: "FobPlant".to_string(),
        }],
        rows: vec![(
            SkMaterialClass::Proven,
            QuantityRange {
                lower: br(100, 1),
                upper: br(100, 1),
                unit: TwinMassUnit::ShortTon,
            },
        )],
        royalty_portion_only: false,
        technical_report_summary: None,
    };
    assert_eq!(
        attempt_reserve_disclosure_write_to_bridge(&snap, &tbl)
            .unwrap_err()
            .code,
        FQUARRY_REF_450
    );
}

#[test]
fn twin_all_twenty_fixtures_and_mutated_controls_replay_cleanly() {
    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("disk roster loads");
    let pinned_roster = load_pinned_roster().expect("pinned roster loads");
    assert_eq!(disk_roster.len(), 20);
    assert_eq!(pinned_roster.len(), 20);

    for (idx, (d, p)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(d.schema, TWIN_FIXTURE_SCHEMA_V1);
        assert_eq!(d.step_id, GATE_TWIN_01_STEP_IDS[idx]);
        assert_eq!(d.case_id, GATE_TWIN_01_CASE_IDS[idx]);
        assert_eq!(d.fixture_digest, p.fixture_digest);
        assert_eq!(d, p);
        assert!(d.synthetic);

        let r_disk = run_case(d, GATE_TWIN_01_CUT)
            .unwrap_or_else(|e| panic!("disk case {} failed: {e}", d.step_id));
        let r_pin = run_case(p, GATE_TWIN_01_CUT)
            .unwrap_or_else(|e| panic!("pinned case {} failed: {e}", p.step_id));
        assert_eq!(r_disk, r_pin);
        assert_eq!(r_disk.output_digest, r_pin.output_digest);
    }

    // Spot-check headline canonical payloads on key controls.
    let b02 = run_case(&pinned_roster[1], GATE_TWIN_01_CUT).unwrap();
    assert!(
        b02.canonical_payload
            .contains(r#""independent_sum_source_tons":"386828""#)
    );
    assert!(
        b02.canonical_payload
            .contains(r#""unresolved_sensitivity_source_tons":"193414""#)
    );

    let b07 = run_case(&pinned_roster[6], GATE_TWIN_01_CUT).unwrap();
    assert!(
        b07.canonical_payload
            .contains(r#""direct_delivered_cents_per_st":2280"#)
    );
    assert!(
        b07.canonical_payload
            .contains(r#""yard_delivered_cents_per_st":2620"#)
    );
    assert!(
        b07.canonical_payload
            .contains(r#""cost_gap_cents_per_st":340"#)
    );

    let a1 = run_case(&pinned_roster[12], GATE_TWIN_01_CUT).unwrap();
    assert!(
        a1.canonical_payload
            .contains(r#""disposition":"FeasibleSignFlip""#)
    );
    assert!(a1.canonical_payload.contains(r#""grid_positive_count":9"#));
    assert!(a1.canonical_payload.contains(r#""grid_tie_count":1"#));
    assert!(a1.canonical_payload.contains(r#""grid_negative_count":11"#));

    let a3 = run_case(&pinned_roster[14], GATE_TWIN_01_CUT).unwrap();
    assert!(
        a3.canonical_payload
            .contains(r#""kill_twin_1_detached_on_leak":true"#)
    );

    // Executable fixture-level mutated controls.
    for &cid in &GATE_TWIN_01_MUTATED_CONTROL_IDS {
        let m = run_mutated_control(&pinned_roster, cid, GATE_TWIN_01_CUT)
            .unwrap_or_else(|e| panic!("mutated control `{cid}` failed: {e}"));
        assert_eq!(m.refusal_code, FQUARRY_REF_439);
        assert_eq!(m.exit_code, FQUARRY_REF_439_EXIT);
    }
    assert_eq!(
        run_mutated_control(&pinned_roster, "mut-99-unknown", GATE_TWIN_01_CUT)
            .unwrap_err()
            .code,
        FQUARRY_REF_439
    );
}

#[test]
fn twin_refusal_registry_binding_matches_live_registries_refusals_toml() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_registry_rows(&raw)
        .expect("all 8 GATE-TWIN-01 refusal rows match live registry");

    let expected_table = [
        (FQUARRY_REF_252, FQUARRY_REF_252_EXIT),
        (FQUARRY_REF_254, FQUARRY_REF_254_EXIT),
        (FQUARRY_REF_270, FQUARRY_REF_270_EXIT),
        (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
        (FQUARRY_REF_450, FQUARRY_REF_450_EXIT),
        (FQUARRY_REF_451, FQUARRY_REF_451_EXIT),
        (FQUARRY_REF_452, FQUARRY_REF_452_EXIT),
        (FQUARRY_REF_870, FQUARRY_REF_870_EXIT),
    ];
    assert_eq!(REGISTERED_TWIN_REFUSALS, expected_table);

    let tampered_exit = raw.replacen(
        "code = \"FQUARRY-REF-451\"\nstatement = \"Unwitnessed cut cannot support prospective claim, exit 6\"\ndefined_in = \"§28.6\"\nkind = \"claim_limit\"\nexit = 6",
        "code = \"FQUARRY-REF-451\"\nstatement = \"Unwitnessed cut cannot support prospective claim, exit 6\"\ndefined_in = \"§28.6\"\nkind = \"claim_limit\"\nexit = 4",
        1,
    );
    assert_ne!(tampered_exit, raw);
    assert_eq!(
        verify_refusal_registry_rows(&tampered_exit)
            .unwrap_err()
            .code,
        FQUARRY_REF_439
    );

    let minimal = "[[refusals]]\ncode = \"FQUARRY-REF-450\"\nexit = 4\n";
    assert_eq!(
        verify_refusal_registry_rows(minimal).unwrap_err().code,
        FQUARRY_REF_439
    );
}

#[test]
fn twin_strict_toml_parser_rejects_floats_and_bad_schema() {
    let float_doc = r#"
schema = "fquarry.gate_twin_01.fixture.v1"
case_id = "TWIN-B07"
step_id = "twin-b07-omitted-route"
case_kind = "omitted_route"
title = "bad"
synthetic = true
anchor = "a"
derivation = "d"
[inputs]
bad_float = 22.80
[expected]
expected_disposition = "x"
expected_refusal_code = "FQUARRY-REF-452"
expected_exit_code = 4
"#;
    assert_eq!(
        parse_fixture_toml(float_doc, "float_doc").unwrap_err().code,
        FQUARRY_REF_439
    );

    let wrong_schema = r#"
schema = "fquarry.gate_twin_01.fixture.v999"
case_id = "TWIN-B01"
step_id = "twin-b01-id-collision"
case_kind = "id_collision"
title = "bad"
synthetic = true
anchor = "a"
derivation = "d"
[inputs]
[expected]
expected_disposition = "x"
expected_refusal_code = "FQUARRY-REF-450"
expected_exit_code = 4
"#;
    assert_eq!(
        parse_fixture_toml(wrong_schema, "wrong_schema")
            .unwrap_err()
            .code,
        FQUARRY_REF_439
    );
}

fn all_gate_twin_01_steps() -> Vec<String> {
    GATE_TWIN_01_STEP_IDS
        .iter()
        .chain(GATE_TWIN_01_MUTATED_CONTROL_IDS.iter())
        .map(|s| (*s).to_string())
        .collect()
}

fn build_gate_twin_01_trust_root_and_bundle(
    step_names: &[String],
    drop_input_idx: Option<usize>,
    tamper_input_idx: Option<usize>,
    tamper_output_idx: Option<usize>,
) -> (TrustRoot, VerifyBundle) {
    let prod_sk = SigningKey::from_bytes(&[0x41u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x52u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());
    let runner_host = current_runtime_hostname();

    let mut inputs = gate_twin_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_TWIN_01_CUT.to_string(),
    ];
    let expected_outputs =
        rerun_gate_twin_01_v1(&inputs, &argv).expect("BuiltinGateTwin01V1 rerun succeeds");
    assert_eq!(expected_outputs.len(), 22);
    let out_map: BTreeMap<String, _> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps = all_gate_twin_01_steps();
    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_TWIN_01_ROSTER_ID.to_string(),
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
            expected_cut: GATE_TWIN_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-14-clean-tree"),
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
        gate: GateId::new(GATE_TWIN_01_ID).expect("gate id"),
        scope: "bd-021.14-gate-twin-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_twin_01_mutated_controls_digest(),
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
                allowed_values: vec![GATE_TWIN_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("gate-twin-01-exact-rational-std".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateTwin01V1,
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
        trust_root_id: "bd-021-14-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-twin").expect("verifier"),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-twin").expect("producer"),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-twin").expect("witness"),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };

    if let Some(idx) = drop_input_idx {
        inputs.remove(idx);
    }
    if let Some(idx) = tamper_input_idx {
        inputs[idx].digest = blake3_wire_digest(b"tampered-twin-fixture-bytes");
    }
    let mut bundle_outputs = expected_outputs;
    if let Some(idx) = tamper_output_idx {
        bundle_outputs[idx].digest = blake3_wire_digest(b"tampered-twin-output-digest");
    }

    let run_id = "bd-021-14-unit-run".to_string();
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
            serde_json::Value::String(GATE_TWIN_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: name.clone(),
            world: WorldRef::Replay,
            command: format!("gate-twin-01 --step {name}"),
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
        witness_principal: PrincipalId::new("fquarry-witness-twin").expect("wit"),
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
        gate: GateId::new(GATE_TWIN_01_ID).expect("gate"),
        registered_stage: stage_digest,
        coverage_witness: blake3_wire_digest(b"placeholder"),
        witness_payload: witness.clone(),
        pins: PinSet {
            toolchain,
            components: vec![PinnedComponent {
                name: "fquarry-verify".to_string(),
                commit: "d62a11a000000000000000000000000000000000".to_string(),
                binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
            }],
            unpinned: false,
        },
        inputs,
        steps,
        outputs: bundle_outputs,
        producer: PrincipalId::new("fquarry-producer-twin").expect("producer"),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-twin").expect("p"),
                storage: StorageRef("file:///spool/bd-021-14.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("gate-twin-01-exact-rational-std".to_string()),
                derivation: blake3_wire_digest(b"gate-twin-01-exact-2026-12-02"),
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
fn twin_bd013_verify_bundle_pass_and_all_mutations_fail() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateTwin01V1).unwrap(),
        r#"{"kind":"builtin_gate_twin01_v1"}"#
    );
    let all_steps = all_gate_twin_01_steps();
    let (trust_root, bundle) =
        build_gate_twin_01_trust_root_and_bundle(&all_steps, None, None, None);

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

    // 1. Altered TWIN-A1 expected value (index 12) fails.
    let (tr_a1, b_a1) = build_gate_twin_01_trust_root_and_bundle(&all_steps, None, None, Some(12));
    assert!(matches!(
        verify_bundle(&tr_a1, &b_a1, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 2. Dropped fixture (index 19 = twin-p5) fails.
    let (tr_drop, b_drop) =
        build_gate_twin_01_trust_root_and_bundle(&all_steps, Some(19), None, None);
    assert!(matches!(
        verify_bundle(&tr_drop, &b_drop, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 3. Tampered TWIN-B09 input (doubled leg under stale expectation, index 8) fails.
    let (tr_b09, b_b09) = build_gate_twin_01_trust_root_and_bundle(&all_steps, None, Some(8), None);
    assert!(matches!(
        verify_bundle(&tr_b09, &b_b09, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 4. Duplicated case step fails.
    let mut dup_steps = vec![all_steps[0].clone()];
    dup_steps.extend(all_steps.clone());
    let (tr_dup, b_dup) = build_gate_twin_01_trust_root_and_bundle(&dup_steps, None, None, None);
    assert!(matches!(
        verify_bundle(&tr_dup, &b_dup, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 5. Reordered steps fail.
    let mut reord_steps = all_steps.clone();
    reord_steps.swap(0, 1);
    let (tr_reord, b_reord) =
        build_gate_twin_01_trust_root_and_bundle(&reord_steps, None, None, None);
    assert!(matches!(
        verify_bundle(&tr_reord, &b_reord, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 6. Omitted step fails.
    let omit_steps: Vec<String> = all_steps[..all_steps.len() - 1].to_vec();
    let (tr_omit, b_omit) = build_gate_twin_01_trust_root_and_bundle(&omit_steps, None, None, None);
    assert!(matches!(
        verify_bundle(&tr_omit, &b_omit, &VerifyContext::default()).verdict(),
        GateVerdict::Fail { .. }
    ));

    // 7. Disallowed rerun argv fails.
    let bad_argv = rerun_gate_twin_01_v1(
        &gate_twin_01_pinned_inputs(),
        &["--mode".to_string(), "invalid".to_string()],
    );
    assert!(matches!(
        bad_argv,
        Err(VerifyFailure::DisallowedArgument { .. })
    ));
}

#[test]
fn twin_cli_fquarry_verify_bundle_live_subprocess_pass_and_four_mutations_exit_8() {
    let all_steps = all_gate_twin_01_steps();
    let (trust_root, bundle) =
        build_gate_twin_01_trust_root_and_bundle(&all_steps, None, None, None);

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

    // All 4 required AC #13 mutations + reorder -> each exits 8.
    let (_, b_a1_altered) =
        build_gate_twin_01_trust_root_and_bundle(&all_steps, None, None, Some(12));
    let (_, b_dropped) = build_gate_twin_01_trust_root_and_bundle(&all_steps, Some(19), None, None);
    let (_, b_b09_doubled) =
        build_gate_twin_01_trust_root_and_bundle(&all_steps, None, Some(8), None);
    let mut dup_steps = vec![all_steps[0].clone()];
    dup_steps.extend(all_steps.clone());
    let (_, b_dup) = build_gate_twin_01_trust_root_and_bundle(&dup_steps, None, None, None);
    let mut reord_steps = all_steps;
    reord_steps.swap(0, 1);
    let (_, b_reord) = build_gate_twin_01_trust_root_and_bundle(&reord_steps, None, None, None);

    for (name, mutated) in [
        ("a1_breakeven_30000", b_a1_altered),
        ("dropped_fixture", b_dropped),
        ("b09_doubled_leg", b_b09_doubled),
        ("duplicate_step", b_dup),
        ("reorder", b_reord),
    ] {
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
