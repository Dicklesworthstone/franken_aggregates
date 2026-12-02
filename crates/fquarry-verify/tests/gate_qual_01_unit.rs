#![forbid(unsafe_code)]
//! Unit, planted-negative, registry-parity, and BD-013 CLI bundle tests for `GATE-QUAL-01`
//! M0 item 1 (`BD-021.07`, fq-tph, `known_answers::qual`).
//!
//! Item 1 covers synthetic `KA-AGG-15` and blend/basis controls (`QUAL-01`..`QUAL-07`, `QUAL-13`).
//! Item 2 (`QUAL-08..12` real-bytes DOT fixtures) is deferred pending `BD-018`/`BD-019`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    BUNDLE_SCHEMA_V1, BundleSignature, CleanBuildManifest, GateId, IndependenceClaim, OracleRef,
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
    EvidenceSupportLevel, GateVerdict, OperatingCharacteristic, VerificationScopeLabel,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::qual::{
    ApprovalState, ClayMassComponentInput, ExtensiveComponentInput, FQUARRY_REF_115,
    FQUARRY_REF_115_EXIT, FQUARRY_REF_116, FQUARRY_REF_116_EXIT, FQUARRY_REF_439,
    FQUARRY_REF_439_EXIT, FQUARRY_REF_870, FQUARRY_REF_870_EXIT, FQUARRY_REF_871,
    FQUARRY_REF_871_EXIT, GATE_QUAL_01_CUT, GATE_QUAL_01_ID, GATE_QUAL_01_ROSTER_ID,
    GATE_QUAL_01_STEP_IDS, NonAdditiveComponentInput, NonAdditivePropertyKind,
    PINNED_GATE_QUAL_01_FIXTURES, PlasticityIndex, QualMethodId, QualRatio, SgComponentInput,
    SgNumeratorBasis, ShapeBasis, ShapeComponentInput, SpecCheckOutcome, SyntheticCatalogRow,
    build_synthetic_qualification_receipt, check_approval_validity, check_method_substitution,
    coerce_plasticity_index_to_numeric, compute_forbidden_naive_average_diagnostic,
    compute_wrong_od_harmonic_of_ssd_diagnostic, evaluate_displacement_harmonic_sg,
    evaluate_extensive_clay_mass, evaluate_extensive_component_mass, evaluate_non_additive_blend,
    evaluate_ratio_eligible_denominator, evaluate_sg_with_explicit_numerator_basis,
    evaluate_synthetic_spec_check, gate_qual_01_mutated_controls_digest,
    gate_qual_01_pinned_inputs, item_2_deferred_stages, join_synthetic_catalog_tables,
    load_pinned_roster, load_roster_from_dir, m1_reserved_stages, normalize_catalog_join_key,
    parse_fixture_toml, reject_od_weighted_harmonic_of_ssd, rerun_gate_qual_01_v1, run_case,
    run_mutated_controls, validate_qual_roster_completeness,
    verify_refusal_codes_against_registry_toml,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("known_answers")
        .join("gate-qual-01")
}

fn tempdir_outside_repo() -> tempfile::TempDir {
    let root = repo_root();
    let base = std::env::var_os("CARGO_TARGET_TMPDIR")
        .map(PathBuf::from)
        .filter(|p| !p.starts_with(&root))
        .unwrap_or_else(|| {
            let t = std::env::temp_dir();
            if t.starts_with(&root) {
                PathBuf::from("/tmp")
            } else {
                t
            }
        });
    let _ = fs::create_dir_all(&base);
    tempfile::tempdir_in(base).expect("tempdir outside repo")
}

#[test]
fn qual_ratio_exact_arithmetic_parsing_and_overflow_free_ordering() {
    let a = QualRatio::parse("14/100").unwrap();
    assert_eq!(a, QualRatio::new(7, 50).unwrap());
    assert_eq!(a.to_string(), "7/50");
    assert_eq!(QualRatio::parse("60").unwrap(), QualRatio::from_int(60));
    assert!(QualRatio::new(1, 0).is_err());

    let b = QualRatio::new(91, 34).unwrap();
    let c = QualRatio::new(46_319, 17_000).unwrap();
    assert!(b < c);
    assert_eq!(b.checked_mul(QualRatio::new(509, 500).unwrap()).unwrap(), c);

    // Large numerator/denominator ordering must not overflow i128 * u128.
    let big1 = QualRatio::new(i128::MAX - 2, u128::MAX / 2).unwrap();
    let big2 = QualRatio::new(i128::MAX - 1, u128::MAX / 2).unwrap();
    assert!(big1 < big2);
    assert!(big2.checked_neg().unwrap() < big1.checked_neg().unwrap());
}

#[test]
fn ka_agg_15_c117_washed_fines_sand_equivalent_refusal_and_clay_mass() {
    // QUAL-01: 60@20% + 40@5% = 14/100 = 7/50.
    let fines = vec![
        ExtensiveComponentInput {
            lot_id: "lot-a".into(),
            dry_mass_st: QualRatio::from_int(60),
            fraction: QualRatio::new(1, 5).unwrap(),
            method_id: QualMethodId::AstmC117,
            denominator_basis: "oven_dry_short_ton".into(),
        },
        ExtensiveComponentInput {
            lot_id: "lot-b".into(),
            dry_mass_st: QualRatio::from_int(40),
            fraction: QualRatio::new(1, 20).unwrap(),
            method_id: QualMethodId::AstmC117,
            denominator_basis: "oven_dry_short_ton".into(),
        },
    ];
    let res =
        evaluate_extensive_component_mass(QualMethodId::AstmC117, "oven_dry_short_ton", &fines)
            .unwrap();
    assert_eq!(res.component_mass_st, QualRatio::from_int(14));
    assert_eq!(res.denominator_mass_st, QualRatio::from_int(100));
    assert_eq!(res.blend_fraction, QualRatio::new(7, 50).unwrap());

    // Mixing ASTM C117 washed with ASTM C136 dry refuses FQUARRY-REF-115 exit 3.
    let mut mixed = fines.clone();
    mixed[1].method_id = QualMethodId::AstmC136Dry;
    let mix_err =
        evaluate_extensive_component_mass(QualMethodId::AstmC117, "oven_dry_short_ton", &mixed)
            .unwrap_err();
    assert_eq!(mix_err.code, FQUARRY_REF_115);
    assert_eq!(mix_err.exit_code, FQUARRY_REF_115_EXIT);

    // QUAL-02: Sand Equivalent 30 & 60 on 60/40 blend refuses naive 42 with next action.
    let se_comps = vec![
        NonAdditiveComponentInput {
            lot_id: "lot-a".into(),
            dry_mass_st: QualRatio::from_int(60),
            observed_value: QualRatio::from_int(30),
        },
        NonAdditiveComponentInput {
            lot_id: "lot-b".into(),
            dry_mass_st: QualRatio::from_int(40),
            observed_value: QualRatio::from_int(60),
        },
    ];
    let se_err =
        evaluate_non_additive_blend(NonAdditivePropertyKind::SandEquivalent, None, &se_comps)
            .unwrap_err();
    assert_eq!(se_err.code, FQUARRY_REF_115);
    assert_eq!(se_err.exit_code, FQUARRY_REF_115_EXIT);
    assert!(
        se_err
            .next_action
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
    );
    assert_eq!(
        compute_forbidden_naive_average_diagnostic(&se_comps).unwrap(),
        QualRatio::from_int(42)
    );

    // QUAL-03: Measured clay mass 3 + 1 on 100 dry st = 1/25.
    let clay = vec![
        ClayMassComponentInput {
            lot_id: "lot-a".into(),
            dry_mass_st: QualRatio::from_int(60),
            clay_mass_st: QualRatio::from_int(3),
            method_id: QualMethodId::AstmC142MeasuredClay,
            denominator_basis: "oven_dry_short_ton".into(),
        },
        ClayMassComponentInput {
            lot_id: "lot-b".into(),
            dry_mass_st: QualRatio::from_int(40),
            clay_mass_st: QualRatio::from_int(1),
            method_id: QualMethodId::AstmC142MeasuredClay,
            denominator_basis: "oven_dry_short_ton".into(),
        },
    ];
    let clay_res = evaluate_extensive_clay_mass(
        QualMethodId::AstmC142MeasuredClay,
        "oven_dry_short_ton",
        &clay,
    )
    .unwrap();
    assert_eq!(clay_res.total_clay_mass_st, QualRatio::from_int(4));
    assert_eq!(clay_res.denominator_mass_st, QualRatio::from_int(100));
    assert_eq!(clay_res.blend_clay_fraction, QualRatio::new(1, 25).unwrap());
}

#[test]
fn response_indices_d4791_specific_gravity_and_false_friend_controls() {
    // QUAL-04: NonPlastic -> 0 coercion refuses FQUARRY-REF-116 exit 3; Numeric passes.
    assert_eq!(
        coerce_plasticity_index_to_numeric(&PlasticityIndex::Numeric(QualRatio::from_int(4)))
            .unwrap(),
        QualRatio::from_int(4)
    );
    let np_err = coerce_plasticity_index_to_numeric(&PlasticityIndex::NonPlastic).unwrap_err();
    assert_eq!(np_err.code, FQUARRY_REF_116);
    assert_eq!(np_err.exit_code, FQUARRY_REF_116_EXIT);

    // QUAL-05: D4791 40@1/4 + 20@1/20 = 11/60 on Mass; Mass vs Count and 5:1 vs 3:1 refuse.
    let shape = vec![
        ShapeComponentInput {
            lot_id: "c1".into(),
            eligible_dry_mass_st: QualRatio::from_int(40),
            flagged_fraction: QualRatio::new(1, 4).unwrap(),
            shape_basis: ShapeBasis::Mass,
            aspect_ratio_spec: "5:1".into(),
            size_grouping: "plus_9.5mm".into(),
        },
        ShapeComponentInput {
            lot_id: "c2".into(),
            eligible_dry_mass_st: QualRatio::from_int(20),
            flagged_fraction: QualRatio::new(1, 20).unwrap(),
            shape_basis: ShapeBasis::Mass,
            aspect_ratio_spec: "5:1".into(),
            size_grouping: "plus_9.5mm".into(),
        },
    ];
    let s_res =
        evaluate_ratio_eligible_denominator(ShapeBasis::Mass, "5:1", "plus_9.5mm", &shape).unwrap();
    assert_eq!(s_res.flagged_mass_st, QualRatio::from_int(11));
    assert_eq!(s_res.eligible_denominator_st, QualRatio::from_int(60));
    assert_eq!(s_res.blend_shape_fraction, QualRatio::new(11, 60).unwrap());

    let mut bad_basis = shape.clone();
    bad_basis[1].shape_basis = ShapeBasis::Count;
    assert_eq!(
        evaluate_ratio_eligible_denominator(ShapeBasis::Mass, "5:1", "plus_9.5mm", &bad_basis)
            .unwrap_err()
            .code,
        FQUARRY_REF_115
    );
    let mut bad_ratio = shape.clone();
    bad_ratio[1].aspect_ratio_spec = "3:1".into();
    assert_eq!(
        evaluate_ratio_eligible_denominator(ShapeBasis::Mass, "5:1", "plus_9.5mm", &bad_ratio)
            .unwrap_err()
            .code,
        FQUARRY_REF_115
    );
    let mut bad_group = shape;
    bad_group[1].size_grouping = "plus_4.75mm".into();
    assert_eq!(
        evaluate_ratio_eligible_denominator(ShapeBasis::Mass, "5:1", "plus_9.5mm", &bad_group)
            .unwrap_err()
            .code,
        FQUARRY_REF_115
    );

    // QUAL-06: exact x5_b2_audit.py §6 SG rational identities & negatives.
    let sg_comps = vec![
        SgComponentInput {
            lot_id: "lot-1".into(),
            m_od_st: QualRatio::from_int(60),
            g_sb_od: QualRatio::new(13, 5).unwrap(),
            absorption: QualRatio::new(1, 100).unwrap(),
        },
        SgComponentInput {
            lot_id: "lot-2".into(),
            m_od_st: QualRatio::from_int(40),
            g_sb_od: QualRatio::new(14, 5).unwrap(),
            absorption: QualRatio::new(3, 100).unwrap(),
        },
    ];
    let sg = evaluate_displacement_harmonic_sg(&sg_comps).unwrap();
    assert_eq!(sg.bulk_displacement_v, QualRatio::new(3_400, 91).unwrap());
    assert_eq!(sg.m_od_total, QualRatio::from_int(100));
    assert_eq!(sg.m_ssd_total, QualRatio::new(509, 5).unwrap());
    assert_eq!(sg.blend_absorption, QualRatio::new(9, 500).unwrap());
    assert_eq!(sg.g_sb_od, QualRatio::new(91, 34).unwrap());
    assert_eq!(sg.g_sb_ssd, QualRatio::new(46_319, 17_000).unwrap());
    assert!(sg.identity_holds);
    assert!(sg.od_le_ssd);
    assert_eq!(
        compute_wrong_od_harmonic_of_ssd_diagnostic(&sg_comps).unwrap(),
        QualRatio::new(946_673, 347_600).unwrap()
    );
    assert_eq!(
        reject_od_weighted_harmonic_of_ssd(&sg_comps)
            .unwrap_err()
            .code,
        FQUARRY_REF_115
    );
    assert_eq!(
        evaluate_sg_with_explicit_numerator_basis(
            &sg_comps,
            SgNumeratorBasis::Ssd,
            SgNumeratorBasis::OvenDry
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_115
    );

    // QUAL-07: false-friend method swaps refuse FQUARRY-REF-116; identical method passes.
    assert!(check_method_substitution(QualMethodId::AstmC131, QualMethodId::AstmC131).is_ok());
    for (from, to) in [
        (QualMethodId::AstmC131, QualMethodId::AstmC535),
        (QualMethodId::AstmC535, QualMethodId::AstmC131),
        (QualMethodId::AstmC88Na2So4, QualMethodId::AstmC88MgSo4),
        (QualMethodId::AstmC88MgSo4, QualMethodId::AstmC88Na2So4),
        (QualMethodId::AstmC1260, QualMethodId::AstmC1293),
        (QualMethodId::AstmC117, QualMethodId::AstmC136Dry),
    ] {
        let err = check_method_substitution(from, to).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_116);
        assert_eq!(err.exit_code, FQUARRY_REF_116_EXIT);
    }
}

#[test]
fn synthetic_spec_check_approval_states_catalog_join_and_no_claim_receipt() {
    // Spec check: exact boundary passes, outside fails, None -> Indeterminate FQUARRY-REF-871.
    let lo = Some(QualRatio::new(1, 10).unwrap());
    let hi = Some(QualRatio::new(1, 5).unwrap());
    assert_eq!(
        evaluate_synthetic_spec_check(lo, lo, hi),
        SpecCheckOutcome::Pass
    );
    assert_eq!(
        evaluate_synthetic_spec_check(hi, lo, hi),
        SpecCheckOutcome::Pass
    );
    assert_eq!(
        evaluate_synthetic_spec_check(Some(QualRatio::new(1, 20).unwrap()), lo, hi),
        SpecCheckOutcome::Fail
    );
    assert_eq!(
        evaluate_synthetic_spec_check(None, lo, hi),
        SpecCheckOutcome::Indeterminate {
            refusal_code: FQUARRY_REF_871.to_string(),
            refusal_exit: FQUARRY_REF_871_EXIT,
        }
    );

    // Approval states: active passes, expired -> REF-870, non-APL -> REF-116.
    assert!(
        check_approval_validity(
            &ApprovalState::ApprovedActive {
                expires_on_day: 200
            },
            200
        )
        .is_ok()
    );
    let exp_err = check_approval_validity(
        &ApprovalState::ApprovedActive {
            expires_on_day: 200,
        },
        201,
    )
    .unwrap_err();
    assert_eq!(exp_err.code, FQUARRY_REF_870);
    assert_eq!(exp_err.exit_code, FQUARRY_REF_870_EXIT);
    assert_eq!(
        check_approval_validity(&ApprovalState::EnvironmentalClearedOnly, 100)
            .unwrap_err()
            .code,
        FQUARRY_REF_116
    );
    assert_eq!(
        check_approval_validity(&ApprovalState::DirectoryOnly, 100)
            .unwrap_err()
            .code,
        FQUARRY_REF_116
    );

    // Synthetic catalogue join preserves leading zeroes, strips `*` only for key, ignores Table 10/11.
    assert_eq!(normalize_catalog_join_key("0050448*"), "0050448");
    assert_eq!(normalize_catalog_join_key("019"), "019");
    let rows = vec![
        SyntheticCatalogRow {
            table_no: 2,
            source_code_raw: "0050448*".into(),
            source_name: "Synthetic Pit A".into(),
            observed_value: Some(QualRatio::from_int(22)),
        },
        SyntheticCatalogRow {
            table_no: 10,
            source_code_raw: "0050448".into(),
            source_name: "Table 10 footnote".into(),
            observed_value: None,
        },
        SyntheticCatalogRow {
            table_no: 11,
            source_code_raw: "019".into(),
            source_name: "Table 11 summary".into(),
            observed_value: None,
        },
    ];
    let joined = join_synthetic_catalog_tables(&rows);
    assert_eq!(joined.len(), 1);
    assert!(joined.contains_key("0050448"));
    assert_eq!(joined["0050448"][0].source_code_raw, "0050448*");

    // QUAL-13 receipt: ZST NoClaimFlags::FALSE (L14 clean) + honest Item-2/M1 deferral.
    let receipt = build_synthetic_qualification_receipt("r1", "lot-1", "spec-1");
    assert!(receipt.synthetic);
    assert_eq!(std::mem::size_of::<NoClaimFlags>(), 0);
    assert_eq!(NoClaimFlags::flag_names().len(), 6);
    assert_eq!(receipt.no_claim, NoClaimFlags::FALSE);
    let val = serde_json::to_value(receipt.no_claim).unwrap();
    assert!(
        val.as_object()
            .unwrap()
            .values()
            .all(|v| v.as_bool() == Some(false))
    );
    assert_eq!(item_2_deferred_stages().len(), 5);
    assert!(
        item_2_deferred_stages()
            .iter()
            .all(|s| !s.claimed_in_m0_item_1)
    );
    assert!(m1_reserved_stages().iter().all(|s| !s.claimed_in_m0));
}

#[test]
fn refusal_registry_parity_disk_vs_pinned_and_full_roster_execution() {
    let reg_toml = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_codes_against_registry_toml(&reg_toml).expect("refusal parity");

    let pinned = load_pinned_roster().expect("pinned roster");
    let disk = load_roster_from_dir(&fixtures_dir()).expect("disk roster");
    assert_eq!(pinned.len(), 8);
    assert_eq!(disk.len(), 8);
    for (p, d) in pinned.iter().zip(disk.iter()) {
        assert_eq!(p.step_id, d.step_id);
        assert_eq!(p.raw_digest, d.raw_digest);
        assert_eq!(p.inputs_digest, d.inputs_digest);
    }

    validate_qual_roster_completeness(&GATE_QUAL_01_STEP_IDS).expect("complete roster");
    assert!(validate_qual_roster_completeness(&GATE_QUAL_01_STEP_IDS[..7]).is_err());
    let mut dup = GATE_QUAL_01_STEP_IDS.to_vec();
    dup[7] = dup[0];
    assert!(validate_qual_roster_completeness(&dup).is_err());

    let mut by_step = BTreeMap::new();
    for fix in &pinned {
        let res = run_case(fix, GATE_QUAL_01_CUT)
            .unwrap_or_else(|e| panic!("case `{}` failed: {e}", fix.case_id));
        assert_eq!(res.step_id, fix.step_id);
        by_step.insert(fix.step_id.clone(), fix.clone());
    }
    let mut_res = run_mutated_controls(&by_step, GATE_QUAL_01_CUT).expect("mutated controls");
    assert_eq!(mut_res.control_step_ids.len(), 6);

    // Registered rerun returns 9 deterministic outputs and rejects bad argv or wrong digest.
    let pinned_inputs = gate_qual_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_QUAL_01_CUT.to_string(),
    ];
    let outputs1 = rerun_gate_qual_01_v1(&pinned_inputs, &argv).expect("rerun 1");
    let outputs2 = rerun_gate_qual_01_v1(&pinned_inputs, &argv).expect("rerun 2");
    assert_eq!(outputs1.len(), 9);
    assert_eq!(outputs1, outputs2);

    assert!(rerun_gate_qual_01_v1(&pinned_inputs, &["--bogus".to_string()]).is_err());
    let mut bad_inputs = pinned_inputs;
    bad_inputs[0].digest = blake3_wire_digest(b"tampered");
    assert!(rerun_gate_qual_01_v1(&bad_inputs, &argv).is_err());
}

#[test]
fn planted_negative_tampering_caught_on_every_item_1_fixture() {
    let mut raw_by_step: BTreeMap<&str, &str> = BTreeMap::new();
    for &(step_id, raw) in &PINNED_GATE_QUAL_01_FIXTURES {
        raw_by_step.insert(step_id, raw);
    }

    let mutations: [(&str, &str, &str); 10] = [
        (
            "qual-01-c117-fines",
            r#"blend_fraction = "7/50""#,
            r#"blend_fraction = "8/50""#,
        ),
        (
            "qual-01-c117-fines",
            r#"c136_mix_refusal_code = "FQUARRY-REF-115""#,
            r#"c136_mix_refusal_code = "FQUARRY-REF-116""#,
        ),
        (
            "qual-02-sand-equivalent",
            r#"forbidden_naive_average = "42/1""#,
            r#"forbidden_naive_average = "45/1""#,
        ),
        (
            "qual-03-clay-mass",
            r#"blend_clay_fraction = "1/25""#,
            r#"blend_clay_fraction = "2/25""#,
        ),
        (
            "qual-04-response-indices",
            r#"non_plastic_zero_refusal_code = "FQUARRY-REF-116""#,
            r#"non_plastic_zero_refusal_code = "FQUARRY-REF-115""#,
        ),
        (
            "qual-05-d4791-shape",
            r#"blend_shape_fraction = "11/60""#,
            r#"blend_shape_fraction = "12/60""#,
        ),
        (
            "qual-06-specific-gravity",
            r#"g_sb_ssd = "46319/17000""#,
            r#"g_sb_ssd = "946673/347600""#,
        ),
        (
            "qual-07-durability-false-friends",
            r#"to_method = "ASTM_C535""#,
            r#"to_method = "ASTM_C131""#,
        ),
        (
            "qual-13-no-claim-flags",
            "no_claim_flag_count = 6",
            "no_claim_flag_count = 5",
        ),
        (
            "qual-13-no-claim-flags",
            "item2_claimed_in_item1 = false",
            "item2_claimed_in_item1 = true",
        ),
    ];

    for (step_id, needle, replacement) in mutations {
        let orig = raw_by_step[step_id];
        assert!(
            orig.contains(needle),
            "missing needle `{needle}` in `{step_id}`"
        );
        let tampered = orig.replacen(needle, replacement, 1);
        let fix = parse_fixture_toml(&tampered).expect("tampered TOML should parse");
        let err = run_case(&fix, GATE_QUAL_01_CUT).expect_err(&format!(
            "tampered `{step_id}` ({needle} -> {replacement}) must fail"
        ));
        assert_eq!(err.code, FQUARRY_REF_439);
        assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    }

    // Passing fixtures (`qual-03`, `qual-13`) must refuse injected expected.refusal_code.
    for step_id in ["qual-03-clay-mass", "qual-13-no-claim-flags"] {
        let injected = format!(
            "{}\nrefusal_code = \"FQUARRY-REF-115\"\nrefusal_exit = 3\n",
            raw_by_step[step_id]
        );
        let fix = parse_fixture_toml(&injected).expect("injected TOML parses");
        let err = run_case(&fix, GATE_QUAL_01_CUT).expect_err(&format!(
            "injected refusal on passing `{step_id}` must fail"
        ));
        assert_eq!(err.code, FQUARRY_REF_439);
        assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    }

    // Setting synthetic = false must be rejected at parse time.
    let non_syn =
        raw_by_step["qual-01-c117-fines"].replacen("synthetic = true", "synthetic = false", 1);
    assert!(parse_fixture_toml(&non_syn).is_err());
}

fn build_signed_qual_fixture_bundle(step_names: &[&str]) -> (TrustRoot, VerifyBundle) {
    let prod_sk = SigningKey::from_bytes(&[0x5A; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x6B; 32]);
    let prod_pk_hex = bytes_to_hex(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = bytes_to_hex(wit_sk.verifying_key().as_bytes());

    let pinned_inputs = gate_qual_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_QUAL_01_CUT.to_string(),
    ];
    let expected_outputs = rerun_gate_qual_01_v1(&pinned_inputs, &argv).expect("expected outputs");
    let out_by_name: BTreeMap<&str, _> = expected_outputs
        .iter()
        .map(|o| (o.name.as_str(), &o.digest))
        .collect();

    let mut all_steps: Vec<&str> = GATE_QUAL_01_STEP_IDS.to_vec();
    all_steps.push("mutated-controls");

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_QUAL_01_ROSTER_ID.to_string(),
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
        .map(|&s| ExpectedStep {
            step: s.to_string(),
            expected_cut: GATE_QUAL_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0-qual01"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-07-clean-tree"),
        generated_sources: vec![],
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "unit-test-runner".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = blake3_wire_digest(&to_jcs_bytes(&manifest, VERIFY_BUDGET).unwrap());
    let runner = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "unit-test-runner".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner.identity_digest().expect("runner digest");

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_QUAL_01_ID).unwrap(),
        scope: "bd-021.07-gate-qual-01-m0-item1".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_qual_01_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps,
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["unit-test-runner".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_QUAL_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("exact-rational-qual-oracle-std".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateQual01V1,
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
        trust_root_id: "bd-021-07-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-qual01").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-qual01").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-qual01").unwrap(),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage.clone()],
    };

    let run_id = "bd-021-07-unit-run".to_string();
    let mut prev = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");
    let mut steps = Vec::with_capacity(step_names.len());
    for (idx, &s) in step_names.iter().enumerate() {
        let mut outs = BTreeMap::new();
        if let Some(d) = out_by_name.get(s) {
            outs.insert(s.to_string(), (*d).clone());
        }
        let mut detail = BTreeMap::new();
        detail.insert(
            "cut".to_string(),
            serde_json::Value::String(GATE_QUAL_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: s.to_string(),
            world: WorldRef::Replay,
            command: format!("gate-qual-01 --step {s}"),
            argv_digest: blake3_wire_digest(s.as_bytes()),
            exit_code: ExitCode::Ok,
            refusal_code: None,
            duration_ms: ExactU128(1u128),
            output_digests: outs,
            detail,
            seq: ExactU128(idx as u128),
            prev,
        };
        prev = blake3_wire_digest(&to_jcs_bytes(&rec, VERIFY_BUDGET).expect("step jcs"));
        steps.push(rec);
    }
    let step_log_head = compute_step_log_head(&steps, VERIFY_BUDGET).expect("head");
    let inputs_vec_digest =
        blake3_wire_digest(&to_jcs_bytes(&pinned_inputs, VERIFY_BUDGET).expect("inputs jcs"));

    let mut witness = CoverageWitness {
        schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
        expected_roster_digest: roster_digest,
        window_start: PosixNanos(1_700_000_000_000_000_000i128),
        window_end: PosixNanos(1_700_000_060_000_000_000i128),
        observed_at: PosixNanos(1_700_000_030_000_000_000i128),
        terminal_position: ExactU128(all_steps.len() as u128),
        information_target: ExactU128(all_steps.len() as u128),
        information_observed: ExactU128(all_steps.len() as u128),
        witness_principal: PrincipalId::new("fquarry-witness-qual01").unwrap(),
        pending_needs: vec![],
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
        schema: BUNDLE_SCHEMA_V1.to_string(),
        bundle_id: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_QUAL_01_ID).unwrap(),
        registered_stage: stage.registered_stage,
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
        inputs: pinned_inputs,
        steps,
        outputs: expected_outputs,
        producer: PrincipalId::new("fquarry-producer-qual01").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-qual01").unwrap(),
                storage: StorageRef("file:///spool/bd-021-07.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("exact-rational-qual-oracle-std".to_string()),
                derivation: blake3_wire_digest(b"plan-sec18-item1-exact-rational"),
            },
        ],
        runner,
        clean_build_manifest: Some(manifest),
        declared_support: EvidenceSupportLevel::LocalDeterministicControl,
        argv,
        signature: BundleSignature {
            algorithm: "ed25519".to_string(),
            key_id: "prod-1".to_string(),
            signature_hex: "0".repeat(128),
        },
    };

    witness.bundle_content_digest = bundle.compute_content_digest().expect("content digest");
    let wit_pre = witness.signing_preimage().expect("witness preimage");
    witness.signature.signature_hex = bytes_to_hex(&wit_sk.sign(&wit_pre).to_bytes());
    bundle.coverage_witness = witness.digest().expect("witness digest");
    bundle.witness_payload = witness;
    bundle.bundle_id = bundle.compute_bundle_id().expect("bundle_id");
    let prod_pre = bundle.signing_preimage().expect("bundle preimage");
    bundle.signature.signature_hex = bytes_to_hex(&prod_sk.sign(&prod_pre).to_bytes());

    (trust_root, bundle)
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
}

#[cfg(not(unix))]
fn set_mode(_path: &Path, _mode: u32) {}

#[test]
fn verify_bundle_pass_and_mutated_bundles_exit_8_in_process_and_cli() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateQual01V1).unwrap(),
        r#"{"kind":"builtin_gate_qual01_v1"}"#
    );
    let mut full_steps: Vec<&str> = GATE_QUAL_01_STEP_IDS.to_vec();
    full_steps.push("mutated-controls");

    let (trust_root, pos_bundle) = build_signed_qual_fixture_bundle(&full_steps);
    let report = verify_bundle(&trust_root, &pos_bundle, &VerifyContext::default());
    assert!(report.closes_gate(), "expected Pass, got {report:?}");
    assert!(report.synthetic());
    assert_eq!(report.scope_label(), VerificationScopeLabel::LocalInScope);
    assert!(matches!(report.verdict(), GateVerdict::Pass(_)));

    let omit_steps: Vec<&str> = full_steps
        .iter()
        .copied()
        .filter(|s| *s != "qual-13-no-claim-flags")
        .collect();
    let mut reorder_steps = full_steps.clone();
    reorder_steps.swap(0, 1);
    let mut dup_steps = vec!["qual-01-c117-fines"];
    dup_steps.extend_from_slice(&full_steps);

    let tmp = tempdir_outside_repo();
    let trust_dir = tmp.path().join("verifier");
    fs::create_dir_all(&trust_dir).expect("mkdir trust_dir");
    set_mode(&trust_dir, 0o700);
    let trust_path = trust_dir.join("trust_root.json");
    fs::write(
        &trust_path,
        trust_root.to_canonical_jcs_bytes(VERIFY_BUDGET).unwrap(),
    )
    .expect("write trust root");
    set_mode(&trust_path, 0o600);

    let bin = env!("CARGO_BIN_EXE_fquarry-verify");
    let pos_path = tmp.path().join("positive.json");
    fs::write(&pos_path, to_jcs_bytes(&pos_bundle, VERIFY_BUDGET).unwrap()).unwrap();
    let out = Command::new(bin)
        .args(["bundle", "--trust"])
        .arg(&trust_path)
        .arg("--json")
        .arg(&pos_path)
        .output()
        .expect("run fquarry-verify positive");
    assert_eq!(
        out.status.code(),
        Some(0),
        "positive CLI failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );

    for (label, steps) in [
        ("omit", omit_steps),
        ("reorder", reorder_steps),
        ("duplicate", dup_steps),
    ] {
        let (_, mut_bundle) = build_signed_qual_fixture_bundle(&steps);
        let r = verify_bundle(&trust_root, &mut_bundle, &VerifyContext::default());
        assert!(
            matches!(r.verdict(), GateVerdict::Fail { .. }),
            "mutated `{label}` must Fail in-process"
        );
        let p = tmp.path().join(format!("{label}.json"));
        fs::write(&p, to_jcs_bytes(&mut_bundle, VERIFY_BUDGET).unwrap()).unwrap();
        let o = Command::new(bin)
            .args(["bundle", "--trust"])
            .arg(&trust_path)
            .arg("--json")
            .arg(&p)
            .output()
            .expect("run fquarry-verify mutated");
        assert_eq!(
            o.status.code(),
            Some(8),
            "mutated `{label}` CLI must exit 8: {}",
            String::from_utf8_lossy(&o.stdout)
        );
    }
}
