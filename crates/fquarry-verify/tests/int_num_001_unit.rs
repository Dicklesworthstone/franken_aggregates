//! Unit and BD-013 bundle-verification tests for `fquarry-verify::known_answers::int_num`
//! (BD-021.15 / `fq-qe9`, `INT-NUM-001` M0 verifier-side slice, outline items 2–6).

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
use fquarry_verify::known_answers::int_num::{
    ExactRat, FQUARRY_REF_233, FQUARRY_REF_233_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT,
    FQUARRY_REF_530, FQUARRY_REF_530_EXIT, FQUARRY_REF_531, FQUARRY_REF_531_EXIT,
    INT_NUM_001_CONTROLS, INT_NUM_001_CUT, INT_NUM_001_GATE_ID, INT_NUM_001_ROSTER_ID,
    INT_NUM_001_STEP_IDS, NarrowFallbackDisposition, OracleClosureState,
    PINNED_INT_NUM_001_FIXTURES, alpha_partial_sum, alpha_partial_sum_closed_form, alpha_spend,
    binomial_cdf_exact, binomial_cutoff_exact, binomial_pmf_exact, binomial_sf_exact,
    check_oracle_closure_ready, compare_thread_digests, compare_within_tolerance,
    evaluate_fixture_str, evaluate_int_num_001_controls_from_map,
    evaluate_int_num_001_outputs_from_map, int_num_001_expected_outputs,
    int_num_001_mutated_controls_digest, int_num_001_pinned_inputs, nested_joint_tail_exact,
    part_p_m0_serial_disposition, part_q_chi2_df1_bracket, part_q_chi2_df2_bracket,
    part_q_normal_quantile_bracket, part_q_two_sided_power_bracket, rerun_int_num_001_v1, run_case,
    run_control, run_control_from_map, verify_roster_step_sequence,
    zero_failure_upper_bound_bracket,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/int-num-001")
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn r(n: i128, d: u128) -> ExactRat {
    ExactRat::new(n, d).unwrap()
}

#[test]
fn int_num_module_contains_zero_floating_point_types() {
    let src = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/known_answers/int_num.rs"),
    )
    .expect("read int_num.rs");
    for (idx, line) in src.lines().enumerate() {
        let code_part = line.split("//").next().unwrap_or("");
        assert!(
            !code_part.contains("f64") && !code_part.contains("f32"),
            "floating-point token found in int_num.rs line {}: `{line}`",
            idx + 1
        );
    }
}

#[test]
fn exact_binomial_alpha_and_cutoff_unit_checks() {
    // 1. Superiority alpha_i = 0.05 / [i(i+1)] and exact partial sum 5/101
    assert_eq!(alpha_spend(1).unwrap(), r(1, 40));
    assert_eq!(alpha_spend(2).unwrap(), r(1, 120));
    assert_eq!(alpha_spend(3).unwrap(), r(1, 240));
    assert_eq!(alpha_spend(4).unwrap(), r(1, 400));
    assert_eq!(alpha_spend(10).unwrap(), r(1, 2200));
    assert!(alpha_spend(0).is_err());
    let sum100 = alpha_partial_sum(100).unwrap();
    assert_eq!(sum100, r(5, 101));
    assert_eq!(sum100, alpha_partial_sum_closed_form(100));
    assert_eq!(sum100.round_half_even_decimal(6), "0.049505");

    // 2. Exact binomial PMF & CDF/SF on Part T and Part S cases
    assert_eq!(binomial_pmf_exact(3, 2, &r(1, 2)).unwrap(), r(3, 8));
    let t1 = binomial_sf_exact(30, 25, &r(9, 10)).unwrap();
    assert_eq!(t1.round_half_even_decimal(5), "0.92681");
    assert_eq!(t1.round_half_even_decimal(10), "0.9268098916");
    let t2 = binomial_sf_exact(30, 25, &r(13, 20)).unwrap();
    assert_eq!(t2.round_half_even_decimal(10), "0.0232578074");
    let t_nested = nested_joint_tail_exact(30, 24, 20, &r(3, 4), &r(1, 20), &r(1, 5)).unwrap();
    assert_eq!(t_nested.round_half_even_decimal(5), "0.60352");
    assert_eq!(t_nested.round_half_even_decimal(10), "0.6035212217");

    let s1 = binomial_cdf_exact(100, 1, &r(1, 200)).unwrap();
    assert_eq!(s1.round_half_even_decimal(3), "0.910");
    assert_eq!(s1.round_half_even_decimal(10), "0.9101776910");
    let s1_sq = s1.pow_u32(2);
    assert_eq!(s1_sq.round_half_even_decimal(3), "0.828");
    assert_eq!(s1_sq.round_half_even_decimal(10), "0.8284234292");

    // 3. Exact cutoff search returning 80/76 at p = 0.05 and 117/112 at p = 0.07
    assert_eq!(
        binomial_cutoff_exact(2000, &r(1, 20), &r(1, 40)).unwrap(),
        Some(80)
    );
    assert_eq!(
        binomial_cutoff_exact(2000, &r(1, 20), &r(1, 120)).unwrap(),
        Some(76)
    );
    assert_eq!(
        binomial_cutoff_exact(2000, &r(7, 100), &r(1, 40)).unwrap(),
        Some(117)
    );
    assert_eq!(
        binomial_cutoff_exact(2000, &r(7, 100), &r(1, 120)).unwrap(),
        Some(112)
    );

    // 4. KA-AGG-34 mixture exact probability and Bin(2000, 0.0278) <= 80
    let p_mix = r(98, 100).mul(&r(1, 100)).add(&r(2, 100).mul(&r(9, 10)));
    assert_eq!(p_mix, r(139, 5000));
    let c15 = binomial_cdf_exact(2000, 80, &p_mix).unwrap();
    assert_eq!(c15.round_half_even_decimal(10), "0.9993090263");
    assert_eq!(c15.round_half_even_decimal(12), "0.999309026298");
}

#[test]
fn certified_rational_brackets_cover_all_part_z_and_part_q_values() {
    // Part Z: all 8 zero-failure bounds certified by exact integer exponentiation
    let alpha = r(1, 20);
    for (n, dp, plan_str, d10) in [
        (3u32, 4u32, "0.6316", "0.6315968501"),
        (20, 4, "0.1391", "0.1391083407"),
        (59, 4, "0.0495", "0.0495076099"),
        (60, 4, "0.0487", "0.0487029133"),
        (72, 4, "0.0408", "0.0407536862"),
        (100, 4, "0.0295", "0.0295130496"),
        (299, 5, "0.00997", "0.0099691468"),
        (1000, 6, "0.002991", "0.0029912495"),
    ] {
        let br = zero_failure_upper_bound_bracket(n, &alpha).unwrap();
        assert_eq!(br.rounds_uniquely_to(dp).as_deref(), Some(plan_str));
        assert_eq!(br.rounds_uniquely_to(10).as_deref(), Some(d10));
        assert!(br.width() <= r(1, 10u128.pow(dp)));
    }

    // Part Q: all 9 BD-021.06 values certified by outward-rounded brackets + tally parity
    for (num, den, dp, plan) in [
        (125_000, 351_827, 6, "0.551135"),
        (4_500_000, 351_827, 6, "0.000348"),
        (400, 1_301, 4, "0.5792"),
    ] {
        let (br, fp) = part_q_chi2_df1_bracket(&r(num, den)).unwrap();
        assert_eq!(br.rounds_uniquely_to(dp).as_deref(), Some(plan));
        assert_eq!(fp.format_decimal(dp), plan);
    }
    for (num, den, dp, plan) in [
        (49, 4, 6, "0.002187"),
        (49, 12, 4, "0.1298"),
        (49, 20, 4, "0.2938"),
    ] {
        let (br, fp) = part_q_chi2_df2_bracket(&r(num, den)).unwrap();
        assert_eq!(br.rounds_uniquely_to(dp).as_deref(), Some(plan));
        assert_eq!(fp.format_decimal(dp), plan);
    }
    let (br_z995, fp_z995) = part_q_normal_quantile_bracket(&r(199, 200)).unwrap();
    assert_eq!(br_z995.rounds_uniquely_to(6).as_deref(), Some("2.575829"));
    assert_eq!(fp_z995.format_decimal(6), "2.575829");
    let (br_z80, fp_z80) = part_q_normal_quantile_bracket(&r(4, 5)).unwrap();
    assert_eq!(br_z80.rounds_uniquely_to(6).as_deref(), Some("0.841621"));
    assert_eq!(fp_z80.format_decimal(6), "0.841621");

    let (br_pwr, fp_pwr) =
        part_q_two_sided_power_bracket(&r(11_258_464, 1), &r(1, 100), &r(2_000, 1)).unwrap();
    assert_eq!(br_pwr.rounds_uniquely_to(6).as_deref(), Some("0.024622"));
    assert_eq!(fp_pwr.format_decimal(6), "0.024622");
}

#[test]
fn tolerance_triple_narrow_fallback_and_oracle_refusal_unit_checks() {
    let owned = r(551_135, 1_000_000);
    let tol = r(1, 1_000_000);

    // Strictly inside bound
    let inside = compare_within_tolerance(
        "INT-Q-01",
        "verifier-unit",
        &owned,
        &owned.add(&r(1, 10_000_000)),
        &tol,
        6,
    )
    .unwrap();
    assert!(inside.within_tolerance);
    assert!(inside.rounds_to_same_printed);

    // Exactly at registered bound (<=)
    let at_bound = compare_within_tolerance(
        "INT-Q-01",
        "verifier-unit",
        &owned,
        &owned.add(&tol),
        &tol,
        6,
    )
    .unwrap();
    assert!(at_bound.within_tolerance);

    // Strictly outside bound
    let outside = compare_within_tolerance(
        "INT-Q-01",
        "verifier-unit",
        &owned,
        &owned.add(&r(11, 10_000_000)),
        &tol,
        6,
    )
    .unwrap();
    assert!(!outside.within_tolerance);
    assert!(!outside.rounds_to_same_printed);

    // BLAKE3 triple comparison: matching vs diverging -> narrow fallback
    let d1 = blake3_wire_digest(b"triple-case-t1");
    let d16_bad = blake3_wire_digest(b"triple-case-t16-diverged");
    let ok_triple = compare_thread_digests("INT-T-01", d1.clone(), d1.clone(), d1.clone());
    assert!(ok_triple.all_match);
    assert_eq!(
        ok_triple.disposition,
        NarrowFallbackDisposition::BitwiseThreadParityConfirmed
    );
    let bad_triple = compare_thread_digests("INT-T-01", d1.clone(), d1, d16_bad);
    assert!(!bad_triple.all_match);
    assert!(matches!(
        bad_triple.disposition,
        NarrowFallbackDisposition::SerialOrFixedThread {
            failed_parity_verdict_kept: true,
            narrowed_to_threads: 1,
            claims_thread_parity: false,
            claims_parallel_admission: false,
            ..
        }
    ));

    // Part P M0 serial-reference disposition
    let part_p = part_p_m0_serial_disposition();
    assert!(part_p.serial_reference_retained);
    assert!(!part_p.proposed_at_m0);
    assert!(!part_p.claims_parallel_admission);

    // Pre-dispatch oracle closure refusals: REF-531 (exit 4) and REF-530 (exit 8)
    let ready = OracleClosureState::Ready {
        closure: "oracle".into(),
        pin_commit: "0000000000000000000000000000000000000000".into(),
        feature_union: "default".into(),
    };
    assert!(check_oracle_closure_ready(&ready).is_ok());

    let unavail = check_oracle_closure_ready(&OracleClosureState::Unavailable {
        closure: "oracle".into(),
        reason: "owner-gated closure absent".into(),
    })
    .expect_err("unavailable oracle must refuse REF-531");
    assert_eq!(unavail.code, FQUARRY_REF_531);
    assert_eq!(unavail.exit_code, FQUARRY_REF_531_EXIT);

    let pin_err = check_oracle_closure_ready(&OracleClosureState::PinOrFeatureMismatch {
        closure: "oracle".into(),
        expected_pin: "fsci-stats=0.5.1".into(),
        observed_pin: "fsci-stats=0.5.0".into(),
    })
    .expect_err("pin mismatch must refuse REF-530");
    assert_eq!(pin_err.code, FQUARRY_REF_530);
    assert_eq!(pin_err.exit_code, FQUARRY_REF_530_EXIT);

    // Roster sequence checks
    assert!(verify_roster_step_sequence(&INT_NUM_001_STEP_IDS, &INT_NUM_001_STEP_IDS).is_ok());
    let dropped_err = verify_roster_step_sequence(
        &INT_NUM_001_STEP_IDS,
        &INT_NUM_001_STEP_IDS[..INT_NUM_001_STEP_IDS.len() - 1],
    )
    .expect_err("dropped case must fail");
    assert_eq!(dropped_err.code, FQUARRY_REF_233);
    assert_eq!(dropped_err.exit_code, FQUARRY_REF_233_EXIT);
}

#[test]
fn all_53_fixtures_and_7_controls_pass_and_planted_regressions_fail_rerun() {
    let dir = fixtures_dir();
    for step_id in INT_NUM_001_STEP_IDS {
        let rep =
            run_case(&dir, step_id).unwrap_or_else(|e| panic!("fixture `{step_id}` failed: {e}"));
        assert_eq!(rep.step_id, step_id);
        assert!(rep.synthetic);
        assert_eq!(rep.exit_code, 0);
    }

    for ctrl_id in INT_NUM_001_CONTROLS {
        let rep = run_control(&dir, ctrl_id)
            .unwrap_or_else(|e| panic!("control `{ctrl_id}` failed: {e}"));
        assert!(
            rep.passed_as_expected,
            "control `{ctrl_id}` did not pass as expected: {rep:?}"
        );
    }

    let base_map: BTreeMap<&str, &str> = PINNED_INT_NUM_001_FIXTURES.iter().copied().collect();

    // Tampered expected rational in int-t-01 must fail evaluate_fixture_str (no echo)
    let tampered_t1 = base_map["int-t-01"].replace(
        "exact_num = \"185361978320024030273067062049\"",
        "exact_num = \"185361978320024030273067062048\"",
    );
    assert_ne!(tampered_t1, base_map["int-t-01"]);
    let err = evaluate_fixture_str(&tampered_t1).expect_err("tampered exact rational must fail");
    assert_eq!(err.code, FQUARRY_REF_439);
    assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);

    // Planted control regression 1: mutate int-t-01 expected exact rational to equal p = 89/100 tail
    // -> mut-tail-p-089 stops refusing and evaluate_int_num_001_controls_from_map MUST FAIL!
    let p089_tail = binomial_sf_exact(30, 25, &r(89, 100)).unwrap();
    let p089_s = p089_tail.to_canonical_string();
    let (p089_n, p089_d) = p089_s.split_once('/').unwrap();
    let mut_t1 = base_map["int-t-01"]
        .replace(
            "exact_num = \"185361978320024030273067062049\"",
            &format!("exact_num = \"{p089_n}\""),
        )
        .replace(
            "exact_den = \"200000000000000000000000000000\"",
            &format!("exact_den = \"{p089_d}\""),
        );
    let mut map_t1 = base_map.clone();
    map_t1.insert("int-t-01", mut_t1.as_str());
    let rep_t1 = run_control_from_map(&map_t1, "mut-tail-p-089")
        .expect("regressed control returns structured report");
    assert!(!rep_t1.passed_as_expected);
    assert!(rep_t1.observed_refusal_code.is_none());
    let ctrl_err_t1 = evaluate_int_num_001_controls_from_map(&map_t1)
        .expect_err("control loop must fail when mut-tail-p-089 stops refusing");
    assert_eq!(ctrl_err_t1.exit_code, 8);
    assert!(ctrl_err_t1.detail.contains("mut-tail-p-089"));

    // Planted control regression 2: loosen int-q-01 tolerance from 1/1000000 -> 1/100000
    // -> mut-tolerance-exceeded stops refusing and control loop MUST FAIL!
    let mut_q1 =
        base_map["int-q-01"].replace("tolerance = \"1/1000000\"", "tolerance = \"1/100000\"");
    assert_ne!(mut_q1, base_map["int-q-01"]);
    let mut map_q1 = base_map.clone();
    map_q1.insert("int-q-01", mut_q1.as_str());
    let rep_q1 = run_control_from_map(&map_q1, "mut-tolerance-exceeded")
        .expect("loosened tolerance returns structured report");
    assert!(!rep_q1.passed_as_expected);
    let ctrl_err_q1 = evaluate_int_num_001_controls_from_map(&map_q1)
        .expect_err("control loop must fail when mut-tolerance-exceeded stops refusing");
    assert_eq!(ctrl_err_q1.exit_code, 8);
    assert!(ctrl_err_q1.detail.contains("mut-tolerance-exceeded"));

    // Planted regression 3: drop one case from the fixture map -> evaluator fails with REF-233 exit 8
    let mut map_drop = base_map;
    map_drop.remove("int-z-08");
    let drop_err = evaluate_int_num_001_outputs_from_map(&map_drop)
        .expect_err("dropped fixture must fail evaluator");
    assert_eq!(drop_err.code, FQUARRY_REF_233);
    assert_eq!(drop_err.exit_code, FQUARRY_REF_233_EXIT);
}

#[test]
fn bd013_verify_bundle_passes_positive_and_rejects_mutated_controls() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinIntNum001V1).unwrap(),
        r#"{"kind":"builtin_int_num001_v1"}"#
    );
    let prod_sk = SigningKey::from_bytes(&[0x41u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x62u8; 32]);
    let prod_pk = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk = hex_encode(wit_sk.verifying_key().as_bytes());
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "local-unit-host".to_string());

    let expected_outputs = int_num_001_expected_outputs().expect("expected outputs");
    assert_eq!(
        expected_outputs.len(),
        INT_NUM_001_STEP_IDS.len() + 1 + INT_NUM_001_CONTROLS.len(),
        "expected 61 computed outputs (53 cases + 1 Part P + 7 executed controls)"
    );
    let dir = fixtures_dir();
    let expected_by_name: BTreeMap<&str, _> = expected_outputs
        .iter()
        .map(|o| (o.name.as_str(), o.digest.clone()))
        .collect();
    for ctrl_id in INT_NUM_001_CONTROLS {
        let rep = run_control(&dir, ctrl_id).expect("run control from disk");
        let rep_digest = blake3_wire_digest(&to_jcs_bytes(&rep, VERIFY_BUDGET).unwrap());
        assert_eq!(
            expected_by_name.get(ctrl_id),
            Some(&rep_digest),
            "executed control `{ctrl_id}` digest must appear in int_num_001_expected_outputs"
        );
    }

    let pinned_inputs = int_num_001_pinned_inputs();
    let all_steps: Vec<String> = INT_NUM_001_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: INT_NUM_001_ROSTER_ID.to_string(),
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
            expected_cut: INT_NUM_001_CUT.to_string(),
            expected_world: Some(WorldRef::Sim),
            expected_exit_code: Some(ExitCode::Ok),
        })
        .collect();

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-15-unit-tree"),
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
        gate: GateId::new(INT_NUM_001_GATE_ID).unwrap(),
        scope: "bd-021.15-int-num-001-m0-verifier-slice".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: int_num_001_mutated_controls_digest(),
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
            allowed_values: vec![INT_NUM_001_CUT.to_string()],
        }],
        allowed_oracles: vec![OracleRef("int-num-exact-rational-derivation".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinIntNum001V1,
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
        trust_root_id: "bd-021-15-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-intnum-unit").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-intnum-unit").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-intnum-unit").unwrap(),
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
    let run_id = "bd-021-15-unit-run".to_string();
    let genesis = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).expect("genesis");

    let make_bundle = |step_names: &[String], custom_outputs: Option<Vec<OutputDigest>>| {
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs.clone());
        let mut prev = genesis.clone();
        let mut steps = Vec::new();
        for (idx, s) in step_names.iter().enumerate() {
            let mut detail = BTreeMap::new();
            detail.insert("cut".to_string(), serde_json::json!(INT_NUM_001_CUT));
            let mut od = BTreeMap::new();
            if let Some(d) = out_map.get(s) {
                od.insert(s.clone(), d.clone());
            }
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: s.clone(),
                world: WorldRef::Sim,
                command: format!("int-num-001 --step {s}"),
                argv_digest: blake3_wire_digest(s.as_bytes()),
                exit_code: ExitCode::Ok,
                refusal_code: None,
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
            witness_principal: PrincipalId::new("fquarry-witness-intnum-unit").unwrap(),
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
            gate: GateId::new(INT_NUM_001_GATE_ID).unwrap(),
            registered_stage: stage.registered_stage.clone(),
            coverage_witness: blake3_wire_digest(b"placeholder"),
            witness_payload: witness_payload.clone(),
            pins: PinSet {
                toolchain: toolchain.clone(),
                components: vec![PinnedComponent {
                    name: "fquarry-verify".to_string(),
                    commit: "e35085d000000000000000000000000000000000".to_string(),
                    binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
                }],
                unpinned: false,
            },
            inputs: pinned_inputs.clone(),
            steps,
            outputs: outs,
            producer: PrincipalId::new("fquarry-producer-intnum-unit").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-intnum-unit").unwrap(),
                    storage: StorageRef("file:///spool/bd-021-15.json".to_string()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inputs_digest,
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("int-num-exact-rational-derivation".to_string()),
                    derivation: blake3_wire_digest(b"int-num-derivation"),
                },
            ],
            runner: runner.clone(),
            clean_build_manifest: Some(manifest.clone()),
            declared_support: EvidenceSupportLevel::LocalDeterministicControl,
            argv: vec!["--cut".to_string(), INT_NUM_001_CUT.to_string()],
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
    let pos_report = verify_bundle(&trust_root, &make_bundle(&all_steps, None), &ctx);
    assert!(
        pos_report.closes_gate(),
        "expected sealed Pass verdict, got {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // Mutated 1: altered case output (int-t-01) -> Fail
    let mut bad_case = expected_outputs.clone();
    bad_case
        .iter_mut()
        .find(|o| o.name == "int-t-01")
        .unwrap()
        .digest = blake3_wire_digest(b"tampered-int-t-01-p-089");
    let alt_case_rep = verify_bundle(&trust_root, &make_bundle(&all_steps, Some(bad_case)), &ctx);
    assert!(matches!(
        alt_case_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated 2: altered executed control output (mut-tail-p-089) -> Fail
    let mut bad_ctrl = expected_outputs.clone();
    bad_ctrl
        .iter_mut()
        .find(|o| o.name == "mut-tail-p-089")
        .unwrap()
        .digest = blake3_wire_digest(b"tampered-mut-tail-p-089");
    let alt_ctrl_rep = verify_bundle(&trust_root, &make_bundle(&all_steps, Some(bad_ctrl)), &ctx);
    assert!(matches!(
        alt_ctrl_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated 3: dropped step -> Fail
    let omitted: Vec<String> = all_steps[..all_steps.len() - 1].to_vec();
    let omit_rep = verify_bundle(&trust_root, &make_bundle(&omitted, None), &ctx);
    assert!(matches!(omit_rep.verdict(), GateVerdict::Fail { .. }));

    // Mutated 4: reordered steps -> Fail
    let mut reordered = all_steps.clone();
    reordered.swap(0, 1);
    let reord_rep = verify_bundle(&trust_root, &make_bundle(&reordered, None), &ctx);
    assert!(matches!(reord_rep.verdict(), GateVerdict::Fail { .. }));

    // Mutated 5: duplicated step -> Fail
    let mut duped = all_steps.clone();
    duped.push(all_steps[0].clone());
    let dup_rep = verify_bundle(&trust_root, &make_bundle(&duped, None), &ctx);
    assert!(matches!(dup_rep.verdict(), GateVerdict::Fail { .. }));

    // Direct entry-point rerun rejects tampered fixture input digest
    let mut bad_inputs = pinned_inputs;
    bad_inputs[0].digest = blake3_wire_digest(b"tampered-int-z-01-fixture");
    let rerun_err = rerun_int_num_001_v1(&bad_inputs, &["--cut".into(), INT_NUM_001_CUT.into()])
        .expect_err("tampered fixture digest must fail");
    assert!(matches!(
        rerun_err,
        VerifyFailure::RerunOutputMismatch { .. }
    ));
}
