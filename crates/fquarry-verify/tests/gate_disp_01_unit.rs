//! Unit, planted-regression, and BD-013 bundle-verification tests for
//! `fquarry-verify::known_answers::disp` (BD-021.10 / `fq-9sq`, `GATE-DISP-01` M0).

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
use fquarry_verify::known_answers::disp::{
    DR1_SOURCE_CUT_DIGEST, DR1_SOURCE_CUT_PATH, DR2_SOURCE_CUT_DIGEST, DR2_SOURCE_CUT_PATH,
    ExactRatio, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FQUARRY_REF_433, FQUARRY_REF_433_EXIT,
    FQUARRY_REF_439, FQUARRY_REF_439_EXIT, GATE_DISP_01_BASE_CASE_IDS, GATE_DISP_01_BASE_STEP_IDS,
    GATE_DISP_01_CONTROLS, GATE_DISP_01_CUT, GATE_DISP_01_FIXTURE_IDS, GATE_DISP_01_ID,
    GATE_DISP_01_ROSTER_ID, HaulCashContract, METRIC_TONNES_PER_SHORT_TON_DEN,
    METRIC_TONNES_PER_SHORT_TON_NUM, Money, OfferedCohort, PINNED_GATE_DISP_01_FIXTURES,
    PaybackDisposition, PayloadUnit, PilotCashInputs, StagingBoundary, UnitRate,
    evaluate_fixture_str, evaluate_gate_disp_01_outputs_from_map,
    gate_disp_01_control_roster_digest, gate_disp_01_expected_outputs, gate_disp_01_pinned_inputs,
    haul_cycle_cost, pilot_cash, rerun_gate_disp_01_v1, run_case, run_control, wait_cost,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-disp-01")
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn r(n: i128, d: u128) -> ExactRatio {
    ExactRatio::new(n, d).unwrap()
}

#[test]
fn disp_module_contains_zero_floating_point_types_and_tracks_dr_digests() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/known_answers/disp.rs"),
    )
    .expect("read disp.rs");
    for (idx, line) in src.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        assert!(
            !code.contains("f64") && !code.contains("f32"),
            "floating-point token found in disp.rs line {}: `{line}`",
            idx + 1
        );
    }

    let dr1 = fs::read(repo_root().join(DR1_SOURCE_CUT_PATH)).expect("read DR1");
    assert_eq!(blake3_wire_digest(&dr1).as_str(), DR1_SOURCE_CUT_DIGEST);
    let dr2 = fs::read(repo_root().join(DR2_SOURCE_CUT_PATH)).expect("read DR2");
    assert_eq!(blake3_wire_digest(&dr2).as_str(), DR2_SOURCE_CUT_DIGEST);
}

#[test]
fn haul_cycle_cost_at_three_distances_25st_mutation_and_single_boundary_rounding() {
    let speed = r(35, 1);
    let fixed = r(1, 2);
    let rate = r(110, 1);
    let pay24 = r(24, 1);

    let c10 = haul_cycle_cost(r(10, 1), speed, fixed, rate, pay24).unwrap();
    let c20 = haul_cycle_cost(r(20, 1), speed, fixed, rate, pay24).unwrap();
    let c40 = haul_cycle_cost(r(40, 1), speed, fixed, rate, pay24).unwrap();

    assert_eq!(c10.cycle_hours, r(15, 14));
    assert_eq!(c20.cycle_hours, r(23, 14));
    assert_eq!(c40.cycle_hours, r(39, 14));

    assert_eq!(c10.cost_per_st.amount, r(275, 56));
    assert_eq!(c20.cost_per_st.amount, r(1265, 168));
    assert_eq!(c40.cost_per_st.amount, r(715, 56));
    assert_eq!(c10.cost_per_st_cents, Money(491));
    assert_eq!(c20.cost_per_st_cents, Money(753));
    assert_eq!(c40.cost_per_st_cents, Money(1277));
    assert_eq!(c10.cost_per_st_cents.format_usd_2dp(), "4.91");
    assert_eq!(c20.cost_per_st_cents.format_usd_2dp(), "7.53");
    assert_eq!(c40.cost_per_st_cents.format_usd_2dp(), "12.77");
    assert_eq!(c10.slope_per_mi, r(11, 42));
    assert_eq!(
        c20.cost_per_st
            .amount
            .checked_sub(c10.cost_per_st.amount)
            .unwrap(),
        r(55, 21)
    );
    assert_eq!(
        c40.cost_per_st
            .amount
            .checked_sub(c20.cost_per_st.amount)
            .unwrap(),
        r(110, 21)
    );

    // Single-boundary cent rounding proof: 1000 st at exact 275/56 = $4,910.71, NOT 1000 * $4.91 = $4,910.00
    let exact_1000 = c10
        .cost_per_st
        .amount
        .checked_mul(r(1_000, 1))
        .unwrap()
        .round_half_even_cents()
        .unwrap();
    assert_eq!(exact_1000, Money(491_071));
    assert_ne!(exact_1000, Money(c10.cost_per_st_cents.0 * 1_000));

    // Exact st <-> t rescaling leaves $/load unchanged and converts $/st by 0.90718474
    let (per_load_mt, rate_mt) = c10.to_metric_tonne_rate().unwrap();
    assert_eq!(per_load_mt, c10.cost_per_load);
    let factor = r(
        METRIC_TONNES_PER_SHORT_TON_NUM,
        METRIC_TONNES_PER_SHORT_TON_DEN,
    );
    assert_eq!(
        rate_mt.amount,
        c10.cost_per_st.amount.checked_div(factor).unwrap()
    );
    assert_eq!(rate_mt.quantity, PayloadUnit::PayableMetricTonne);
    let rate_back = rate_mt.convert_unit(PayloadUnit::PayableShortTon).unwrap();
    assert_eq!(rate_back.amount, c10.cost_per_st.amount);

    // 25 st basis mutation (33/7, 253/35, 429/35 -> $4.71 / $7.23 / $12.26)
    let pay25 = r(25, 1);
    let m10 = haul_cycle_cost(r(10, 1), speed, fixed, rate, pay25).unwrap();
    let m20 = haul_cycle_cost(r(20, 1), speed, fixed, rate, pay25).unwrap();
    let m40 = haul_cycle_cost(r(40, 1), speed, fixed, rate, pay25).unwrap();
    assert_eq!(m10.cost_per_st.amount, r(33, 7));
    assert_eq!(m20.cost_per_st.amount, r(253, 35));
    assert_eq!(m40.cost_per_st.amount, r(429, 35));
    assert_eq!(m10.cost_per_st_cents, Money(471));
    assert_eq!(m20.cost_per_st_cents, Money(723));
    assert_eq!(m40.cost_per_st_cents, Money(1226));

    // Zero speed or payload refuses with FQUARRY-REF-104 (exit 3)
    let err = haul_cycle_cost(r(10, 1), r(0, 1), fixed, rate, pay24).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_104);
    assert_eq!(err.exit_code, FQUARRY_REF_104_EXIT);
}

#[test]
fn wait_cost_fixed_rate_evidenced_paid_hour_and_missing_payer_refusal() {
    let mins = r(10, 1);
    let rate = r(120, 1);
    let payload = r(25, 1);

    // Fixed-rate carrier -> physical $20/load ($0.80/st), producer savings exactly $0
    let fixed = wait_cost(mins, rate, payload, &HaulCashContract::FixedRateUnchanged).unwrap();
    assert_eq!(fixed.gross_per_load, r(20, 1));
    assert_eq!(fixed.gross_per_load_cents, Money(2_000));
    assert_eq!(fixed.gross_per_st.amount, r(4, 5));
    assert_eq!(fixed.gross_per_st_cents, Money(80));
    let fixed_cash = fixed.producer_cash.unwrap();
    assert_eq!(fixed_cash.savings_per_load, ExactRatio::zero());
    assert_eq!(fixed_cash.savings_per_st.amount, ExactRatio::zero());
    assert_eq!(fixed_cash.savings_per_st_cents, Money(0));

    // Evidenced paid-hour reduction capped at physical minutes on dated paid event
    let paid = wait_cost(
        mins,
        rate,
        payload,
        &HaulCashContract::EvidencedPaidHourReduction {
            paid_event_date: "2026-04-15".to_string(),
            captured_minutes: r(15, 1), // exceeds 10 min -> capped at 10 min ($0.80/st)!
        },
    )
    .unwrap();
    let paid_cash = paid.producer_cash.unwrap();
    assert_eq!(paid_cash.savings_per_load, r(20, 1));
    assert_eq!(paid_cash.savings_per_st.amount, r(4, 5));
    assert_eq!(paid_cash.savings_per_st_cents, Money(80));
    assert_eq!(paid_cash.paid_event_date.as_deref(), Some("2026-04-15"));

    // Missing haul term or payer -> physical $0.80/st still reports, cash refuses FQUARRY-REF-433 (exit 4)
    let missing = wait_cost(
        mins,
        rate,
        payload,
        &HaulCashContract::MissingHaulTermOrPayer,
    )
    .unwrap();
    assert_eq!(missing.gross_per_st.amount, r(4, 5));
    let err = missing.producer_cash.unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_433);
    assert_eq!(err.exit_code, FQUARRY_REF_433_EXIT);

    // UnitRate identity conversion check
    let ur = UnitRate::usd_per_payable_st(r(4, 5));
    assert_eq!(ur.convert_unit(PayloadUnit::PayableShortTon).unwrap(), ur);
}

#[test]
fn pilot_cash_capture_1_0_breakeven_offsite_staging_and_cohort() {
    let mk = |capture: ExactRatio, staging: StagingBoundary| PilotCashInputs {
        volume_st_per_yr: r(5_000_000, 1),
        arranged_share: r(2, 5),
        payload_st: r(25, 1),
        minutes_saved_per_load: r(6, 1),
        rate_usd_per_h: r(110, 1),
        leakage_rate: r(1, 500),
        billed_revenue_usd: r(100_000_000, 1),
        opex_usd_per_yr: r(600_000, 1),
        capex_usd: r(1_200_000, 1),
        capture_fraction: capture,
        staging_boundary: staging,
    };

    // Full capture c = 1
    let full = pilot_cash(&mk(r(1, 1), StagingBoundary::FromFirstRequiredStaging)).unwrap();
    assert_eq!(full.loads_per_yr, r(80_000, 1));
    assert_eq!(full.arranged_st, r(2_000_000, 1));
    assert!(full.mass_conserved);
    assert_eq!(full.time_capture_usd, r(880_000, 1));
    assert_eq!(full.leakage_recovery_usd, r(200_000, 1));
    assert_eq!(full.recurring_gross_usd, r(1_080_000, 1));
    assert_eq!(full.recurring_net_usd, r(480_000, 1));
    assert_eq!(full.recurring_net_cents, Money(48_000_000));
    assert_eq!(full.breakeven_capture, Some(r(5, 11)));
    assert_eq!(
        full.payback,
        PaybackDisposition::Finite {
            years_exact: r(5, 2),
            years_1dp: "2.5".to_string(),
        }
    );

    // Zero capture c = 0
    let zero = pilot_cash(&mk(r(0, 1), StagingBoundary::FromFirstRequiredStaging)).unwrap();
    assert_eq!(zero.recurring_net_usd, r(-400_000, 1));
    assert!(matches!(zero.payback, PaybackDisposition::Failed { .. }));

    // Exact breakeven c = 5/11 -> net = $0, payback fails
    let be = pilot_cash(&mk(r(5, 11), StagingBoundary::FromFirstRequiredStaging)).unwrap();
    assert_eq!(be.recurring_net_usd, ExactRatio::zero());
    assert!(matches!(be.payback, PaybackDisposition::Failed { .. }));

    // Off-site staging shift with nominal c = 1 -> effective capture 0, net = -$400k, payback fails
    let off = pilot_cash(&mk(r(1, 1), StagingBoundary::ShiftedToOffsiteStaging)).unwrap();
    assert_eq!(off.effective_capture, ExactRatio::zero());
    assert_eq!(off.recurring_net_usd, r(-400_000, 1));
    assert!(matches!(off.payback, PaybackDisposition::Failed { .. }));
    assert!(off.cohort_counted_from_first_required_staging);

    // Offered cohort retains deferred, rejected, and abandoned loads (INV-DISP-3)
    let cohort = OfferedCohort {
        served: 78_000,
        deferred: 1_200,
        rejected: 500,
        abandoned: 300,
    };
    assert_eq!(cohort.total_offered(), 80_000);
}

#[test]
fn all_fixtures_and_controls_pass_and_planted_control_regressions_fail_rerun() {
    let dir = fixtures_dir();
    for (step_id, case_id) in GATE_DISP_01_BASE_STEP_IDS
        .iter()
        .zip(GATE_DISP_01_BASE_CASE_IDS.iter())
    {
        let rep = run_case(&dir, step_id)
            .unwrap_or_else(|e| panic!("base fixture `{step_id}` failed: {e}"));
        assert_eq!(rep.case_id, *case_id);
        assert_eq!(rep.exit_code, 0);
        assert!(rep.synthetic);
    }
    for step_id in GATE_DISP_01_FIXTURE_IDS {
        let rep =
            run_case(&dir, step_id).unwrap_or_else(|e| panic!("fixture `{step_id}` failed: {e}"));
        assert!(rep.synthetic);
    }
    for ctrl_id in GATE_DISP_01_CONTROLS {
        let rep = run_control(&dir, ctrl_id)
            .unwrap_or_else(|e| panic!("control `{ctrl_id}` failed: {e}"));
        assert!(
            rep.passed_as_expected,
            "control `{ctrl_id}` did not pass as expected: {rep:?}"
        );
    }

    // Tampered expected value fails loudly (no echo!)
    let raw12 = PINNED_GATE_DISP_01_FIXTURES
        .iter()
        .find(|(id, _)| *id == "ka-agg-12")
        .unwrap()
        .1;
    let bad_exp = raw12.replace(
        "cost_10_per_st_exact = \"275/56\"",
        "cost_10_per_st_exact = \"276/56\"",
    );
    let err = evaluate_fixture_str(&bad_exp).expect_err("tampered expected value must fail");
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);

    // Tampered inputs digest fails bound inputs_digest check (ADJ-X2-3 / X2 row 20)
    let raw13 = PINNED_GATE_DISP_01_FIXTURES
        .iter()
        .find(|(id, _)| *id == "ka-agg-13")
        .unwrap()
        .1;
    let swapped_same_dollars = raw13
        .replace("minutes_removed = \"10/1\"", "minutes_removed = \"12/1\"")
        .replace("rate_usd_per_h = \"120/1\"", "rate_usd_per_h = \"100/1\"")
        .replace(
            "captured_minutes_paid_event = \"10/1\"",
            "captured_minutes_paid_event = \"12/1\"",
        );
    let swap_err = evaluate_fixture_str(&swapped_same_dollars)
        .expect_err("same dollar outputs with swapped DR inputs must fail source_inputs_digest");
    assert_eq!(swap_err.code, FQUARRY_REF_439);

    // Planted control regression 1: make missing-payer stop refusing FQUARRY-REF-433 -> rerun MUST FAIL!
    let mut map: BTreeMap<&str, &str> = PINNED_GATE_DISP_01_FIXTURES.iter().copied().collect();
    let regressed_missing = map["ka-agg-13-mut-missing-payer"].replace(
        "cash_contract = \"missing_haul_term_or_payer\"",
        "cash_contract = \"fixed_rate_unchanged\"",
    );
    map.insert("ka-agg-13-mut-missing-payer", regressed_missing.as_str());
    let reg_err1 = evaluate_gate_disp_01_outputs_from_map(&map)
        .expect_err("planted missing-payer control regression must fail rerun");
    assert_eq!(reg_err1.exit_code, 8);

    // Planted control regression 2: make off-site staging stop zeroing capture -> rerun MUST FAIL!
    let mut map2: BTreeMap<&str, &str> = PINNED_GATE_DISP_01_FIXTURES.iter().copied().collect();
    let regressed_offsite = map2["ka-agg-10-mut-offsite-staging"].replace(
        "staging_boundary = \"shifted_to_offsite_staging\"",
        "staging_boundary = \"from_first_required_staging\"",
    );
    map2.insert("ka-agg-10-mut-offsite-staging", regressed_offsite.as_str());
    let reg_err2 = evaluate_gate_disp_01_outputs_from_map(&map2)
        .expect_err("planted off-site staging control regression must fail rerun");
    assert_eq!(reg_err2.exit_code, 8);
}

#[test]
fn bd013_verify_bundle_passes_positive_and_rejects_mutated_controls() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateDisp01V1).unwrap(),
        r#"{"kind":"builtin_gate_disp01_v1"}"#
    );
    let prod_sk = SigningKey::from_bytes(&[0x41u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x62u8; 32]);
    let prod_pk = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk = hex_encode(wit_sk.verifying_key().as_bytes());
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "local-unit-host".to_string());

    let expected_outputs = gate_disp_01_expected_outputs().expect("expected outputs");
    // Verify expected_outputs includes every base fixture AND every executed control!
    assert_eq!(
        expected_outputs.len(),
        GATE_DISP_01_FIXTURE_IDS.len() + GATE_DISP_01_CONTROLS.len()
    );
    for ctrl in GATE_DISP_01_CONTROLS {
        assert!(
            expected_outputs.iter().any(|o| o.name == ctrl),
            "expected rerun output for control `{ctrl}`"
        );
    }

    let pinned_inputs = gate_disp_01_pinned_inputs();
    let all_steps: Vec<String> = GATE_DISP_01_BASE_STEP_IDS
        .iter()
        .chain(GATE_DISP_01_CONTROLS.iter())
        .map(|s| (*s).to_string())
        .collect();

    let ctrl_exit = |s: &str| -> ExitCode {
        match s {
            "mut-ka-agg-12-25st-basis" | "mut-ka-agg-13-input-digest-swap" => {
                ExitCode::VerificationFailure
            }
            "mut-ka-agg-13-missing-payer" => ExitCode::Degraded,
            _ => ExitCode::Ok,
        }
    };
    let ctrl_refusal = |s: &str| -> Option<String> {
        match s {
            "mut-ka-agg-12-25st-basis" | "mut-ka-agg-13-input-digest-swap" => {
                Some(FQUARRY_REF_439.to_string())
            }
            "mut-ka-agg-13-missing-payer" => Some(FQUARRY_REF_433.to_string()),
            _ => None,
        }
    };

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_DISP_01_ROSTER_ID.to_string(),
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
            expected_cut: GATE_DISP_01_CUT.to_string(),
            expected_world: Some(WorldRef::Sim),
            expected_exit_code: Some(ctrl_exit(s)),
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-10-unit-tree"),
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
        gate: GateId::new(GATE_DISP_01_ID).unwrap(),
        scope: "bd-021.10-gate-disp-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_disp_01_control_roster_digest(),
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
            allowed_values: vec![GATE_DISP_01_CUT.to_string()],
        }],
        allowed_oracles: vec![OracleRef("dr1-dr2-exact-rational-derivation".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateDisp01V1,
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
        trust_root_id: "bd-021-10-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-disp-unit").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-disp-unit").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-disp-unit").unwrap(),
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
    let run_id = "bd-021-10-unit-run".to_string();
    let genesis = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");

    let make_bundle = |step_names: &[String], custom_outputs: Option<Vec<OutputDigest>>| {
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs.clone());
        let mut prev = genesis.clone();
        let mut steps = Vec::new();
        for (idx, s) in step_names.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert("cut".to_string(), serde_json::json!(GATE_DISP_01_CUT));
            let mut od = BTreeMap::new();
            if let Some(d) = out_map.get(s) {
                od.insert(s.clone(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: s.clone(),
                world: WorldRef::Sim,
                command: format!("gate-disp-01 --step {s}"),
                argv_digest: blake3_wire_digest(s.as_bytes()),
                exit_code: ctrl_exit(s),
                refusal_code: ctrl_refusal(s),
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
            witness_principal: PrincipalId::new("fquarry-witness-disp-unit").unwrap(),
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
            gate: GateId::new(GATE_DISP_01_ID).unwrap(),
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
            producer: PrincipalId::new("fquarry-producer-disp-unit").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-disp-unit").unwrap(),
                    storage: StorageRef("file:///spool/bd-021-10.json".to_string()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inputs_digest,
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("dr1-dr2-exact-rational-derivation".to_string()),
                    derivation: blake3_wire_digest(b"disp-derivation"),
                },
            ],
            runner: runner.clone(),
            clean_build_manifest: Some(manifest.clone()),
            declared_support: EvidenceSupportLevel::LocalDeterministicControl,
            argv: vec!["--cut".to_string(), GATE_DISP_01_CUT.to_string()],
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
    let pos_report = verify_bundle(&trust_root, &make_bundle(&all_steps, None), &ctx);
    assert!(
        pos_report.closes_gate(),
        "expected Pass verdict, got {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // Mutated 1: altered control output digest -> Fail
    let mut bad_outs = expected_outputs.clone();
    bad_outs.last_mut().unwrap().digest = blake3_wire_digest(b"tampered-control-output");
    let alt_report = verify_bundle(&trust_root, &make_bundle(&all_steps, Some(bad_outs)), &ctx);
    assert!(matches!(
        alt_report.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated 2: missing step -> Fail
    let omitted = all_steps[..all_steps.len() - 1].to_vec();
    let omit_report = verify_bundle(&trust_root, &make_bundle(&omitted, None), &ctx);
    assert!(matches!(omit_report.verdict(), GateVerdict::Fail { .. }));

    // Mutated 3: reordered steps -> Fail
    let mut reordered = all_steps.clone();
    reordered.swap(0, 1);
    let reord_report = verify_bundle(&trust_root, &make_bundle(&reordered, None), &ctx);
    assert!(matches!(reord_report.verdict(), GateVerdict::Fail { .. }));

    // Mutated 4: duplicated step -> Fail
    let mut duped = all_steps.clone();
    duped.push(all_steps[0].clone());
    let dup_report = verify_bundle(&trust_root, &make_bundle(&duped, None), &ctx);
    assert!(matches!(dup_report.verdict(), GateVerdict::Fail { .. }));

    // Direct entry-point rerun rejects tampered DR2 digest
    let mut bad_inputs = pinned_inputs;
    bad_inputs.last_mut().unwrap().digest = blake3_wire_digest(b"tampered-dr2-bytes");
    let rerun_err = rerun_gate_disp_01_v1(&bad_inputs, &["--cut".into(), GATE_DISP_01_CUT.into()])
        .expect_err("tampered DR2 digest must fail");
    assert!(matches!(
        rerun_err,
        VerifyFailure::RerunOutputMismatch { .. }
    ));
}
