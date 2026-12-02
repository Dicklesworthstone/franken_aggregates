#![forbid(unsafe_code)]
//! Unit, planted-negative, registry-parity, and BD-013 CLI bundle tests for `GATE-BLAST-01` M0
//! (`BD-021.04`, `known_answers::blast`).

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
use fquarry_verify::known_answers::blast::{
    AcousticWeighting, AirblastCriterion, AirblastMeasurementBasis, BlastRatio, BlastRuleMethod,
    ChargeMassQty, ChargeMassUnit, CustodyMass, DistanceQty, DistanceUnit, DomainStockState,
    ExtractionDestination, ExtractionEventInput, ExtractionLedger, ExtractionMaterialRole,
    ExtractionParcelCredit, ExtractionSourceDebit, FQUARRY_REF_117, FQUARRY_REF_117_EXIT,
    FQUARRY_REF_815, FQUARRY_REF_815_EXIT, FQUARRY_REF_816, FQUARRY_REF_816_EXIT, FQUARRY_REF_817,
    FQUARRY_REF_817_EXIT, FQUARRY_REF_818, FQUARRY_REF_818_EXIT, FlyrockGeometryInput,
    GATE_BLAST_01_CUT, GATE_BLAST_01_ID, GATE_BLAST_01_ROSTER_ID, GATE_BLAST_01_STEP_IDS,
    GoverningInstrument, InstrumentResponse, LimitDisposition, MethodAuthorizationRef,
    PINNED_GATE_BLAST_01_FIXTURES, StrippingPhaseTag, TaggedPowderFactorPrior, TimedCharge,
    TimingUncertaintySpec, WaterMovementCredit, WaterQuanta, compute_upper_window_max,
    evaluate_airblast, evaluate_flyrock, evaluate_method_and_instrument,
    evaluate_rolling_charge_window, evaluate_scaled_distance_limit,
    gate_blast_01_mutated_controls_digest, gate_blast_01_pinned_inputs, inspect_flyrock_geometries,
    load_pinned_roster, load_roster_from_dir, m1_reserved_fixture_3_stage, max_charge_per_delay_lb,
    parse_fixture_toml, rerun_gate_blast_01_v1, run_case, run_mutated_controls,
    select_scaled_distance_band, validate_blast_roster_completeness, validate_pa_prior_tag,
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
        .join("gate-blast-01")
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
fn scaled_distance_band_selection_exact_rationals_and_unit_rescaling() {
    // Band transitions at 300/301 and 5000/5001 ft.
    assert_eq!(
        select_scaled_distance_band(DistanceQty::feet(BlastRatio::from_int(300)))
            .unwrap()
            .ds,
        BlastRatio::from_int(50)
    );
    assert_eq!(
        select_scaled_distance_band(DistanceQty::feet(BlastRatio::from_int(301)))
            .unwrap()
            .ds,
        BlastRatio::from_int(55)
    );
    assert_eq!(
        select_scaled_distance_band(DistanceQty::feet(BlastRatio::from_int(5_000)))
            .unwrap()
            .ds,
        BlastRatio::from_int(55)
    );
    assert_eq!(
        select_scaled_distance_band(DistanceQty::feet(BlastRatio::from_int(5_001)))
            .unwrap()
            .ds,
        BlastRatio::from_int(65)
    );

    // Exact rational W = (D/Ds)^2 at 250 / 550 / 6,500 ft + pass/refuse boundaries.
    for (d_ft, pass_w, fail_w) in [
        (
            250,
            BlastRatio::from_int(25),
            BlastRatio::new(251, 10).unwrap(),
        ),
        (
            550,
            BlastRatio::from_int(100),
            BlastRatio::new(1001, 10).unwrap(),
        ),
        (
            6_500,
            BlastRatio::from_int(10_000),
            BlastRatio::from_int(10_001),
        ),
    ] {
        let d = DistanceQty::feet(BlastRatio::from_int(d_ft));
        let w_max = max_charge_per_delay_lb(d).unwrap();
        assert_eq!(w_max, pass_w);
        assert!(evaluate_scaled_distance_limit(d, ChargeMassQty::pounds(pass_w)).is_ok());
        let err = evaluate_scaled_distance_limit(d, ChargeMassQty::pounds(fail_w)).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_815);
        assert_eq!(err.exit_code, FQUARRY_REF_815_EXIT);

        // Exact NIST ft <-> m and lb <-> kg roundtrip preserves disposition identically.
        let d_m = d.convert_to(DistanceUnit::Meter).unwrap();
        let pass_kg = ChargeMassQty::pounds(pass_w)
            .convert_to(ChargeMassUnit::Kilogram)
            .unwrap();
        let fail_kg = ChargeMassQty::pounds(fail_w)
            .convert_to(ChargeMassUnit::Kilogram)
            .unwrap();
        assert_eq!(evaluate_scaled_distance_limit(d_m, pass_kg).unwrap(), w_max);
        let err_m = evaluate_scaled_distance_limit(d_m, fail_kg).unwrap_err();
        assert_eq!(err_m.code, FQUARRY_REF_815);
        assert_eq!(err_m.exit_code, FQUARRY_REF_815_EXIT);
    }
}

#[test]
fn rolling_8ms_window_interval_uncertainty_airblast_flyrock_and_method_controls() {
    let win8 = BlastRatio::from_int(8);
    let limit = ChargeMassQty::pounds(BlastRatio::from_int(100));

    // KA-AGG-16: 60% + 60% at 4 ms -> 120% -> REF-815 exit 7.
    let pair_4ms = vec![
        TimedCharge {
            hole_id: "H1".into(),
            nominal_time_ms: BlastRatio::zero(),
            charge: ChargeMassQty::pounds(BlastRatio::from_int(60)),
        },
        TimedCharge {
            hole_id: "H2".into(),
            nominal_time_ms: BlastRatio::from_int(4),
            charge: ChargeMassQty::pounds(BlastRatio::from_int(60)),
        },
    ];
    let err_4ms = evaluate_rolling_charge_window(
        Some(&pair_4ms),
        Some(&TimingUncertaintySpec {
            half_width_ms: BlastRatio::zero(),
        }),
        win8,
        limit,
    )
    .unwrap_err();
    assert_eq!(err_4ms.code, FQUARRY_REF_815);
    assert_eq!(err_4ms.exit_code, FQUARRY_REF_815_EXIT);

    // Separated > 8 ms with +/-0.5 ms witnessed uncertainty -> 60% -> Pass.
    let pair_10ms = vec![
        TimedCharge {
            hole_id: "H1".into(),
            nominal_time_ms: BlastRatio::zero(),
            charge: ChargeMassQty::pounds(BlastRatio::from_int(60)),
        },
        TimedCharge {
            hole_id: "H2".into(),
            nominal_time_ms: BlastRatio::from_int(10),
            charge: ChargeMassQty::pounds(BlastRatio::from_int(60)),
        },
    ];
    let ok_sep = evaluate_rolling_charge_window(
        Some(&pair_10ms),
        Some(&TimingUncertaintySpec {
            half_width_ms: BlastRatio::new(1, 2).unwrap(),
        }),
        win8,
        limit,
    )
    .unwrap();
    assert_eq!(ok_sep.fraction_of_limit, BlastRatio::new(3, 5).unwrap());

    // Mutated uncertainty +/-1.5 ms crosses shared-window boundary -> upper witness 120% -> REF-815.
    let err_unc = evaluate_rolling_charge_window(
        Some(&pair_10ms),
        Some(&TimingUncertaintySpec {
            half_width_ms: BlastRatio::new(3, 2).unwrap(),
        }),
        win8,
        limit,
    )
    .unwrap_err();
    assert_eq!(err_unc.code, FQUARRY_REF_815);
    assert_eq!(err_unc.exit_code, FQUARRY_REF_815_EXIT);

    // Missing timing record or uncertainty spec -> REF-818 exit 4.
    let err_no_rec = evaluate_rolling_charge_window(
        None,
        Some(&TimingUncertaintySpec {
            half_width_ms: BlastRatio::zero(),
        }),
        win8,
        limit,
    )
    .unwrap_err();
    assert_eq!(err_no_rec.code, FQUARRY_REF_818);
    assert_eq!(err_no_rec.exit_code, FQUARRY_REF_818_EXIT);
    let err_no_unc =
        evaluate_rolling_charge_window(Some(&pair_10ms), None, win8, limit).unwrap_err();
    assert_eq!(err_no_unc.code, FQUARRY_REF_818);
    assert_eq!(err_no_unc.exit_code, FQUARRY_REF_818_EXIT);

    // Direct upper-window interval check.
    let (upper, win) = compute_upper_window_max(
        &[
            (
                BlastRatio::new(-3, 2).unwrap(),
                BlastRatio::new(3, 2).unwrap(),
                BlastRatio::from_int(60),
            ),
            (
                BlastRatio::new(17, 2).unwrap(),
                BlastRatio::new(23, 2).unwrap(),
                BlastRatio::from_int(60),
            ),
        ],
        win8,
    )
    .unwrap();
    assert_eq!(upper, BlastRatio::from_int(120));
    assert_eq!(win.start_ms, BlastRatio::new(1, 2).unwrap());
    assert_eq!(win.end_ms, BlastRatio::new(17, 2).unwrap());

    // Airblast basis matching (cutoff, weighting, response, calibration).
    let flat_01 = AirblastMeasurementBasis {
        low_frequency_cutoff_hz: BlastRatio::new(1, 10).unwrap(),
        weighting: AcousticWeighting::FlatLinear,
        response: InstrumentResponse::Peak,
        calibration: "cal-1".into(),
    };
    let dbc_slow = AirblastMeasurementBasis {
        low_frequency_cutoff_hz: BlastRatio::from_int(2),
        weighting: AcousticWeighting::CWeighted,
        response: InstrumentResponse::Slow,
        calibration: "cal-1".into(),
    };
    let crit_flat = AirblastCriterion {
        basis: flat_01.clone(),
        max_db: BlastRatio::from_int(134),
    };
    let crit_dbc = AirblastCriterion {
        basis: dbc_slow.clone(),
        max_db: BlastRatio::from_int(105),
    };
    assert_eq!(
        evaluate_airblast(BlastRatio::from_int(105), &flat_01, &crit_dbc)
            .unwrap_err()
            .code,
        FQUARRY_REF_818
    );
    assert_eq!(
        evaluate_airblast(BlastRatio::from_int(135), &flat_01, &crit_flat)
            .unwrap_err()
            .code,
        FQUARRY_REF_815
    );
    assert_eq!(
        evaluate_airblast(BlastRatio::from_int(105), &dbc_slow, &crit_dbc).unwrap(),
        LimitDisposition::Pass
    );

    // Flyrock: controlled-area protrusion fails despite other two passing.
    let prot = FlyrockGeometryInput {
        footprint: "fp-1".into(),
        receptor_distance: DistanceQty::feet(BlastRatio::from_int(400)),
        throw_to_receptor: DistanceQty::feet(BlastRatio::from_int(180)),
        permit_distance: DistanceQty::feet(BlastRatio::from_int(300)),
        throw_to_permit: DistanceQty::feet(BlastRatio::from_int(250)),
        controlled_distance: DistanceQty::feet(BlastRatio::from_int(150)),
        throw_to_controlled: DistanceQty::feet(BlastRatio::from_int(160)),
    };
    let disp = inspect_flyrock_geometries(&prot).unwrap();
    assert_eq!(disp.receptor_half_distance, LimitDisposition::Pass);
    assert_eq!(disp.permit_boundary, LimitDisposition::Pass);
    assert_eq!(disp.controlled_area, LimitDisposition::Exceeded);
    assert_eq!(evaluate_flyrock(&prot).unwrap_err().code, FQUARRY_REF_815);

    // Method authorization & instrument identity/date checks.
    let gov = GoverningInstrument {
        instrument_id: "inst-1".into(),
        revision_id: "rev-1".into(),
        effective_from_day: 20260101,
        effective_to_day: 20261231,
    };
    let unauth = BlastRuleMethod::AuthorizedAlternative {
        base: "base".into(),
        model: "fitted-1".into(),
        approval: None,
    };
    assert_eq!(
        evaluate_method_and_instrument(
            &gov,
            "inst-1",
            "rev-1",
            20260601,
            unauth,
            BlastRatio::new(1, 2).unwrap(),
            BlastRatio::from_int(1),
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_818
    );
    let auth_method = BlastRuleMethod::AuthorizedAlternative {
        base: "base".into(),
        model: "fitted-1".into(),
        approval: Some(MethodAuthorizationRef {
            authorization_id: "auth-1".into(),
            instrument_id: "inst-1".into(),
            model_id: "fitted-1".into(),
            valid_from_day: 20260101,
            valid_to_day: 20261231,
            authorized: true,
        }),
    };
    assert_eq!(
        evaluate_method_and_instrument(
            &gov,
            "inst-other",
            "rev-1",
            20260601,
            auth_method.clone(),
            BlastRatio::new(1, 2).unwrap(),
            BlastRatio::from_int(1),
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_818
    );
    assert_eq!(
        evaluate_method_and_instrument(
            &gov,
            "inst-1",
            "rev-1",
            20270101,
            auth_method.clone(),
            BlastRatio::new(1, 2).unwrap(),
            BlastRatio::from_int(1),
        )
        .unwrap_err()
        .code,
        FQUARRY_REF_818
    );
    let cert = evaluate_method_and_instrument(
        &gov,
        "inst-1",
        "rev-1",
        20260601,
        auth_method,
        BlastRatio::new(1, 2).unwrap(),
        BlastRatio::from_int(1),
    )
    .unwrap();
    assert_eq!(cert.no_claim, NoClaimFlags::FALSE);
}

#[test]
fn extraction_ledger_balance_stale_revision_retry_and_pa_prior_tag() {
    let q = "fquarry.mass-quantum.v1/1e-3-dry-st".to_string();
    let mut ledger = ExtractionLedger::new(
        "head-0",
        vec![
            DomainStockState {
                domain_id: "dom-a".into(),
                current_revision: "rev-a-1".into(),
                remaining_dry: BTreeMap::from([("host_rock".into(), 200_000)]),
                remaining_water: 10_000,
            },
            DomainStockState {
                domain_id: "dom-b".into(),
                current_revision: "rev-b-1".into(),
                remaining_dry: BTreeMap::from([("clay".into(), 20_000)]),
                remaining_water: 2_000,
            },
        ],
    );
    let ev = ExtractionEventInput {
        event_id: "ev-1".into(),
        effect_key: "eff-1".into(),
        expected_site_head: "head-0".into(),
        quantum: q.clone(),
        stripping_phase_tag: StrippingPhaseTag::ProductionStripping,
        source_debits: vec![
            ExtractionSourceDebit {
                domain_id: "dom-a".into(),
                expected_revision: "rev-a-1".into(),
                exact_debit: CustodyMass {
                    quantum: q.clone(),
                    dry_by_component: vec![("host_rock".into(), 95_000)],
                    water: 3_600,
                },
                material_role: ExtractionMaterialRole::HostRock,
            },
            ExtractionSourceDebit {
                domain_id: "dom-b".into(),
                expected_revision: "rev-b-1".into(),
                exact_debit: CustodyMass {
                    quantum: q.clone(),
                    dry_by_component: vec![("clay".into(), 5_000)],
                    water: 400,
                },
                material_role: ExtractionMaterialRole::ClayDilution,
            },
        ],
        parcel_credits: vec![
            ExtractionParcelCredit {
                parcel_id: "p-rom".into(),
                destination: ExtractionDestination::Rom,
                exact_credit: CustodyMass {
                    quantum: q.clone(),
                    dry_by_component: vec![("host_rock".into(), 85_000), ("clay".into(), 5_000)],
                    water: 3_200,
                },
            },
            ExtractionParcelCredit {
                parcel_id: "p-ovs".into(),
                destination: ExtractionDestination::Oversize,
                exact_credit: CustodyMass {
                    quantum: q.clone(),
                    dry_by_component: vec![("host_rock".into(), 8_000)],
                    water: 200,
                },
            },
            ExtractionParcelCredit {
                parcel_id: "p-spl".into(),
                destination: ExtractionDestination::WasteSpoil,
                exact_credit: CustodyMass {
                    quantum: q.clone(),
                    dry_by_component: vec![("host_rock".into(), 2_000)],
                    water: 100,
                },
            },
        ],
        water_movements: vec![WaterMovementCredit {
            movement: "wm-1".into(),
            sink_or_node: "node:sump".into(),
            exact_water: WaterQuanta {
                quantum: q,
                water: 500,
            },
        }],
        no_claim: NoClaimFlags::FALSE,
    };

    // Omitting second-domain clay debit refuses REF-117 exit 3 before any write.
    let mut bad = ev.clone();
    bad.source_debits.pop();
    let e_omit = ledger.commit(&bad).unwrap_err();
    assert_eq!(e_omit.code, FQUARRY_REF_117);
    assert_eq!(e_omit.exit_code, FQUARRY_REF_117_EXIT);
    assert_eq!(
        ledger.domain("dom-a").unwrap().remaining_dry["host_rock"],
        200_000
    );

    // Valid atomic commit succeeds and exact retry adds zero debits.
    let r1 = ledger.commit(&ev).unwrap();
    assert!(!r1.replayed);
    assert_eq!(r1.debits_applied, 2);
    let r2 = ledger.commit(&ev).unwrap();
    assert!(r2.replayed);
    assert_eq!(r2.debits_applied, 0);
    assert_eq!(
        ledger.domain("dom-a").unwrap().remaining_dry["host_rock"],
        105_000
    );
    assert_eq!(
        ledger.domain("dom-b").unwrap().remaining_dry["clay"],
        15_000
    );

    // Stale second revision refuses REF-817 exit 6 without modifying stock.
    let mut stale = ev.clone();
    stale.event_id = "ev-2".into();
    stale.effect_key = "eff-2".into();
    stale.expected_site_head = r1.new_site_head;
    let e_stale = ledger.commit(&stale).unwrap_err();
    assert_eq!(e_stale.code, FQUARRY_REF_817);
    assert_eq!(e_stale.exit_code, FQUARRY_REF_817_EXIT);
    assert_eq!(
        ledger.domain("dom-a").unwrap().remaining_dry["host_rock"],
        105_000
    );

    // PA DEP prior stays weak tag only; promoting refuses REF-818.
    let ok_prior = TaggedPowderFactorPrior {
        prior_id: "pa-dep-2025".into(),
        sample_n: 139,
        p25_lb_per_st: BlastRatio::new(517, 1000).unwrap(),
        p50_lb_per_st: BlastRatio::new(13, 20).unwrap(),
        p75_lb_per_st: BlastRatio::new(231, 250).unwrap(),
        is_site_calibrated_powder_factor: false,
    };
    validate_pa_prior_tag(&ok_prior).unwrap();
    let bad_prior = TaggedPowderFactorPrior {
        is_site_calibrated_powder_factor: true,
        ..ok_prior
    };
    assert_eq!(
        validate_pa_prior_tag(&bad_prior).unwrap_err().code,
        FQUARRY_REF_818
    );
}

#[test]
fn registry_parity_m1_scope_reservation_and_disk_vs_pinned_fixtures() {
    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_codes_against_registry_toml(&raw_reg)
        .expect("all 6 GATE-BLAST-01 refusal codes match registries/refusals.toml");

    let m1 = m1_reserved_fixture_3_stage();
    assert_eq!(m1.milestone, "M1");
    assert_eq!(m1.owner_bead, "BD-030");
    assert_eq!(m1.refusal_code, FQUARRY_REF_816);
    assert_eq!(m1.refusal_exit, FQUARRY_REF_816_EXIT);
    assert!(!m1.claimed_in_m0);

    validate_blast_roster_completeness(&GATE_BLAST_01_STEP_IDS).unwrap();
    assert!(validate_blast_roster_completeness(&GATE_BLAST_01_STEP_IDS[..8]).is_err());

    let disk = load_roster_from_dir(&fixtures_dir()).expect("load disk fixtures");
    let pinned = load_pinned_roster().expect("load pinned fixtures");
    assert_eq!(disk.len(), 9);
    assert_eq!(disk, pinned);

    let mut by_step = BTreeMap::new();
    for f in &disk {
        let res = run_case(f, GATE_BLAST_01_CUT)
            .unwrap_or_else(|e| panic!("fixture `{}` failed: {e}", f.case_id));
        assert_eq!(res.fixture_digest, f.raw_digest);
        by_step.insert(f.step_id.clone(), f.clone());
    }
    let mut_res = run_mutated_controls(&by_step, GATE_BLAST_01_CUT).expect("mutated controls");
    assert_eq!(mut_res.control_step_ids.len(), 6);
    assert!(!mut_res.m1_reserved_stage.claimed_in_m0);
}

#[test]
fn planted_negative_tampered_expected_fields_or_refusal_code_fail_every_fixture() {
    for &(step_id, raw) in &PINNED_GATE_BLAST_01_FIXTURES {
        let tampered = if raw.contains("\nrefusal_code = \"") {
            raw.replacen(
                "\nrefusal_code = \"FQUARRY-REF-",
                "\nrefusal_code = \"FQUARRY-REF-9",
                1,
            )
        } else if raw.contains("\nadmitted = true") {
            raw.replacen("\nadmitted = true", "\nadmitted = false", 1)
        } else if raw.contains("\nretry_debits_applied = 0") {
            raw.replacen(
                "\nretry_debits_applied = 0",
                "\nretry_debits_applied = 1",
                1,
            )
        } else {
            panic!("unhandled fixture `{step_id}` in planted negative");
        };
        assert_ne!(tampered, raw, "fixture `{step_id}` must be mutated");
        let parsed = parse_fixture_toml(&tampered).expect("tampered TOML still parses");
        let err = run_case(&parsed, GATE_BLAST_01_CUT).expect_err(&format!(
            "tampered fixture `{step_id}` MUST fail run_case (no echoing!)"
        ));
        assert_eq!(err.code, "FQUARRY-REF-439");
        assert_eq!(err.exit_code, 8);
    }

    // Also prove adding an unexpected expected.refusal_code onto passing fixtures fails.
    for &(step_id, raw) in &PINNED_GATE_BLAST_01_FIXTURES {
        if !raw.contains("\nrefusal_code = \"") {
            let injected = format!("{raw}\nrefusal_code = \"FQUARRY-REF-815\"\nrefusal_exit = 7\n");
            let parsed = parse_fixture_toml(&injected).expect("injected TOML parses");
            assert!(
                run_case(&parsed, GATE_BLAST_01_CUT).is_err(),
                "passing fixture `{step_id}` with injected refusal_code MUST fail"
            );
        }
    }

    // Tampered pinned input digest MUST fail `rerun_gate_blast_01_v1`.
    let mut bad_inputs = gate_blast_01_pinned_inputs();
    bad_inputs[0].digest = blake3_wire_digest(b"tampered-blast-01-bytes");
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_BLAST_01_CUT.to_string(),
    ];
    assert!(rerun_gate_blast_01_v1(&bad_inputs, &argv).is_err());
}

fn build_signed_blast_fixture_bundle(step_names: &[&str]) -> (TrustRoot, VerifyBundle) {
    let prod_sk = SigningKey::from_bytes(&[0x3Cu8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x4Du8; 32]);
    let prod_pk_hex = bytes_to_hex(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = bytes_to_hex(wit_sk.verifying_key().as_bytes());

    let pinned_inputs = gate_blast_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_BLAST_01_CUT.to_string(),
    ];
    let expected_outputs = rerun_gate_blast_01_v1(&pinned_inputs, &argv).expect("rerun outputs");
    assert_eq!(expected_outputs.len(), 10);

    let all_steps: Vec<String> = GATE_BLAST_01_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .chain(std::iter::once("mutated-controls".to_string()))
        .collect();
    let out_by_name: BTreeMap<&str, &fquarry_wire::WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.as_str(), &o.digest))
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:blast01-unit"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-04-unit-tree"),
        generated_sources: vec![],
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:blast01"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "unit-test-runner".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = manifest.digest().expect("manifest digest");
    let runner = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "unit-test-runner".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_digest = runner.identity_digest().expect("runner digest");

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_BLAST_01_ROSTER_ID.to_string(),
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
            expected_cut: GATE_BLAST_01_CUT.to_string(),
            expected_world: Some(WorldRef::Replay),
            expected_exit_code: None,
        })
        .collect();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_BLAST_01_ID).unwrap(),
        scope: "bd-021.04-gate-blast-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_blast_01_mutated_controls_digest(),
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
                allowed_values: vec![GATE_BLAST_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("exact-rational-blast-oracle-std".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateBlast01V1,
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
        trust_root_id: "bd-021-04-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-blast01").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-blast01").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-blast01").unwrap(),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage.clone()],
    };

    let run_id = "bd-021-04-unit-run".to_string();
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
            serde_json::Value::String(GATE_BLAST_01_CUT.to_string()),
        );
        let rec = VerifierStepRecord {
            run_id: run_id.clone(),
            step: s.to_string(),
            world: WorldRef::Replay,
            command: format!("gate-blast-01 --step {s}"),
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
        witness_principal: PrincipalId::new("fquarry-witness-blast01").unwrap(),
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
        gate: GateId::new(GATE_BLAST_01_ID).unwrap(),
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
        producer: PrincipalId::new("fquarry-producer-blast01").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-blast01").unwrap(),
                storage: StorageRef("file:///spool/bd-021-04.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: inputs_vec_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("exact-rational-blast-oracle-std".to_string()),
                derivation: blake3_wire_digest(b"plan-sec15-exact-rational"),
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
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateBlast01V1).unwrap(),
        r#"{"kind":"builtin_gate_blast01_v1"}"#
    );
    let mut full_steps: Vec<&str> = GATE_BLAST_01_STEP_IDS.to_vec();
    full_steps.push("mutated-controls");

    let (trust_root, pos_bundle) = build_signed_blast_fixture_bundle(&full_steps);
    let report = verify_bundle(&trust_root, &pos_bundle, &VerifyContext::default());
    assert!(report.closes_gate(), "expected Pass, got {report:?}");
    assert!(report.synthetic());
    assert_eq!(report.scope_label(), VerificationScopeLabel::LocalInScope);
    assert!(matches!(report.verdict(), GateVerdict::Pass(_)));

    // Mutated bundles: omit, reorder, duplicate -> each fails in-process AND exits 8 via CLI.
    let omit_steps: Vec<&str> = full_steps
        .iter()
        .copied()
        .filter(|s| *s != "blast-09-extraction-negatives")
        .collect();
    let mut reorder_steps = full_steps.clone();
    reorder_steps.swap(0, 1);
    let mut dup_steps = vec!["blast-01-ref-boundaries"];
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
        let (_, mut_bundle) = build_signed_blast_fixture_bundle(&steps);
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
