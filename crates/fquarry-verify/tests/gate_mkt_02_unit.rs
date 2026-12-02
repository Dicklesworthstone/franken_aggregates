#![forbid(unsafe_code)]
//! Unit, mutation, planted-negative, registry-binding, and BD-013 bundle-verification tests for
//! `fquarry-verify::known_answers::mkt` (BD-021.11 / `fq-93y`, GATE-MKT-02 M0).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
#[cfg(unix)]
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
use fquarry_verify::known_answers::mkt::{
    FQUARRY_REF_102, FQUARRY_REF_102_EXIT, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FQUARRY_REF_304,
    FQUARRY_REF_304_EXIT, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, FQUARRY_REF_870,
    FQUARRY_REF_870_EXIT, GATE_MKT_02_CASE_IDS, GATE_MKT_02_CUT, GATE_MKT_02_ID,
    GATE_MKT_02_MUTATED_CONTROL_IDS, GATE_MKT_02_ROSTER_ID, GATE_MKT_02_STEP_IDS, MassUnitBasis,
    MktRatio, Money, PINNED_GATE_MKT_02_FIXTURES, PriceBasisKind, Quantity, RaceCandidateInput,
    SlotBindingState, SlotFirmness, SourceApprovalRecord, UnitRate, breakeven_repriced_volume,
    check_slot_binding, check_source_approval, delivered, ebitda, evaluate_delivered_race,
    gate_mkt_02_mutated_controls_digest, gate_mkt_02_pinned_inputs, load_pinned_roster,
    load_roster_from_dir, parse_fixture_toml, rerun_gate_mkt_02_v1, run_case, run_mutated_controls,
    tie_cycle_for_challenger, validate_mkt_roster_completeness, verify_inputs_digest_binding,
    verify_refusal_codes_against_registry_toml,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-mkt-02")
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
fn all_8_disk_and_pinned_fixtures_and_mutated_controls_pass_identically() {
    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("load 8 disk fixtures");
    let pinned_roster = load_pinned_roster().expect("load 8 pinned fixtures");
    assert_eq!(disk_roster.len(), 8);
    assert_eq!(pinned_roster.len(), 8);

    let mut disk_by_step = BTreeMap::new();
    let mut pinned_by_step = BTreeMap::new();
    for (idx, (d, p)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(d.step_id, GATE_MKT_02_STEP_IDS[idx]);
        assert_eq!(d.case_id, GATE_MKT_02_CASE_IDS[idx]);
        assert_eq!(d.raw_digest, p.raw_digest);
        assert_eq!(d.inputs_digest, p.inputs_digest);
        assert!(d.synthetic, "all M0 fixtures must be synthetic");
        disk_by_step.insert(d.step_id.clone(), d.clone());
        pinned_by_step.insert(p.step_id.clone(), p.clone());
    }

    for (d, p) in disk_roster.iter().zip(pinned_roster.iter()) {
        let d_res = run_case(d, GATE_MKT_02_CUT, Some(&disk_by_step))
            .unwrap_or_else(|e| panic!("disk case {} failed: {e}", d.case_id));
        let p_res = run_case(p, GATE_MKT_02_CUT, Some(&pinned_by_step))
            .unwrap_or_else(|e| panic!("pinned case {} failed: {e}", p.case_id));
        assert_eq!(d_res, p_res);
    }

    let mut_res =
        run_mutated_controls(&disk_by_step, GATE_MKT_02_CUT).expect("mutated controls pass");
    assert_eq!(
        mut_res.control_step_ids.len(),
        GATE_MKT_02_MUTATED_CONTROL_IDS.len()
    );
}

#[test]
fn ka_agg_01_delivered_race_tie_win_and_distinct_fob_vs_delivered_basis_ids() {
    let payload = Quantity::new(MktRatio::from_int(25), MassUnitBasis::PayableShortTon);
    let truck = MktRatio::from_int(120);
    let gate_a = UnitRate::new(
        MktRatio::from_int(18),
        PriceBasisKind::FobGate,
        MassUnitBasis::PayableShortTon,
        "USD",
    )
    .unwrap();
    let gate_b = UnitRate::new(
        MktRatio::from_int(16),
        PriceBasisKind::FobGate,
        MassUnitBasis::PayableShortTon,
        "USD",
    )
    .unwrap();

    let del_a = delivered(&gate_a, truck, MktRatio::new(7, 5).unwrap(), &payload).unwrap();
    let del_b = delivered(&gate_b, truck, MktRatio::from_int(2), &payload).unwrap();

    // PX-AGG-07: FOB gate and delivered cost NEVER share a basis id.
    assert_ne!(gate_a.basis_id(), del_a.delivered_rate.basis_id());
    assert_eq!(gate_a.basis_id(), "USD/fob_gate/payable_short_ton");
    assert_eq!(
        del_a.delivered_rate.basis_id(),
        "USD/delivered_cost/payable_short_ton"
    );

    assert_eq!(del_a.delivered_rate.amount, MktRatio::new(618, 25).unwrap());
    assert_eq!(del_a.delivered_money.cents, 2_472);
    assert_eq!(del_a.freight_per_unit, MktRatio::new(168, 25).unwrap());

    assert_eq!(del_b.delivered_rate.amount, MktRatio::new(128, 5).unwrap());
    assert_eq!(del_b.delivered_money.cents, 2_560);
    assert_eq!(del_b.freight_per_unit, MktRatio::new(48, 5).unwrap());

    // B - A = $0.88/st (22/25); freight delta = $2.88/st (72/25).
    assert_eq!(
        del_b
            .delivered_rate
            .amount
            .checked_sub(del_a.delivered_rate.amount)
            .unwrap(),
        MktRatio::new(22, 25).unwrap()
    );
    assert_eq!(
        del_b
            .freight_per_unit
            .checked_sub(del_a.freight_per_unit)
            .unwrap(),
        MktRatio::new(72, 25).unwrap()
    );

    // Passing DeliveredCost instead of FobGate into delivered() refuses FQUARRY-REF-104.
    let bad_basis = delivered(
        &del_a.delivered_rate,
        truck,
        MktRatio::from_int(1),
        &payload,
    )
    .expect_err("DeliveredCost refused as gate input");
    assert_eq!(bad_basis.code, FQUARRY_REF_104);
    assert_eq!(bad_basis.exit_code, FQUARRY_REF_104_EXIT);

    // Passing metric-tonne payload with short-ton gate refuses FQUARRY-REF-102.
    let mt_payload = payload.convert_to_metric_tonnes().unwrap();
    let unit_err = delivered(&gate_a, truck, MktRatio::from_int(1), &mt_payload)
        .expect_err("mixed st/t refused");
    assert_eq!(unit_err.code, FQUARRY_REF_102);
    assert_eq!(unit_err.exit_code, FQUARRY_REF_102_EXIT);

    // Cycle metamorphic: B ties A at 109/60 h and wins at 1.80 h ($24.64/st).
    let tie = tie_cycle_for_challenger(&del_a.delivered_rate, &gate_b, truck, &payload).unwrap();
    assert_eq!(tie, MktRatio::new(109, 60).unwrap());
    let b_tie = delivered(&gate_b, truck, tie, &payload).unwrap();
    assert_eq!(b_tie.delivered_rate.amount, del_a.delivered_rate.amount);

    let b_180 = delivered(&gate_b, truck, MktRatio::new(9, 5).unwrap(), &payload).unwrap();
    assert_eq!(b_180.delivered_rate.amount, MktRatio::new(616, 25).unwrap());
    assert_eq!(b_180.delivered_money.cents, 2_464);
    assert!(b_180.delivered_rate.amount < del_a.delivered_rate.amount);
}

#[test]
fn ka_agg_01_approval_and_slot_predicates_enforce_ref_870_and_304() {
    let valid_rec = SourceApprovalRecord {
        source_id: "A".to_string(),
        program_id: "DOT-QPL-V1".to_string(),
        product_use: "dot-concrete-coarse-57".to_string(),
        valid_from_day: 2026_0101,
        valid_to_day: 2026_1231,
        suspended: false,
    };
    check_source_approval(&valid_rec, "dot-concrete-coarse-57", 2026_0615).expect("valid");

    // Expired approval -> FQUARRY-REF-870 exit 3.
    let mut expired = valid_rec.clone();
    expired.valid_to_day = 2026_0531;
    let exp_err =
        check_source_approval(&expired, "dot-concrete-coarse-57", 2026_0615).expect_err("expired");
    assert_eq!(exp_err.code, FQUARRY_REF_870);
    assert_eq!(exp_err.exit_code, FQUARRY_REF_870_EXIT);

    // Suspended approval -> FQUARRY-REF-870 exit 3.
    let mut susp = valid_rec.clone();
    susp.suspended = true;
    let susp_err =
        check_source_approval(&susp, "dot-concrete-coarse-57", 2026_0615).expect_err("suspended");
    assert_eq!(susp_err.code, FQUARRY_REF_870);
    assert_eq!(susp_err.exit_code, FQUARRY_REF_870_EXIT);

    // Wrong product use -> FQUARRY-REF-870 exit 3.
    let wrong_use_err =
        check_source_approval(&valid_rec, "asphalt-surface", 2026_0615).expect_err("wrong use");
    assert_eq!(wrong_use_err.code, FQUARRY_REF_870);
    assert_eq!(wrong_use_err.exit_code, FQUARRY_REF_870_EXIT);

    // Slot predicates: BoundAvailable -> Firm, Unbound -> NotFirm, Exhausted -> REF-304 exit 6.
    assert_eq!(
        check_slot_binding(
            "A",
            &SlotBindingState::BoundAvailable {
                slot_id: "SLOT-1".to_string(),
            }
        )
        .unwrap(),
        SlotFirmness::Firm
    );
    assert_eq!(
        check_slot_binding("A", &SlotBindingState::Unbound).unwrap(),
        SlotFirmness::NotFirm
    );
    let exh_err = check_slot_binding(
        "A",
        &SlotBindingState::Exhausted {
            slot_id: "SLOT-1".to_string(),
        },
    )
    .expect_err("exhausted slot refused");
    assert_eq!(exh_err.code, FQUARRY_REF_304);
    assert_eq!(exh_err.exit_code, FQUARRY_REF_304_EXIT);

    // Full race with expired A returns B alone at $25.60/st and records REF-870 exit 3.
    let payload = Quantity::new(MktRatio::from_int(25), MassUnitBasis::PayableShortTon);
    let gate_a = UnitRate::new(
        MktRatio::from_int(18),
        PriceBasisKind::FobGate,
        MassUnitBasis::PayableShortTon,
        "USD",
    )
    .unwrap();
    let gate_b = UnitRate::new(
        MktRatio::from_int(16),
        PriceBasisKind::FobGate,
        MassUnitBasis::PayableShortTon,
        "USD",
    )
    .unwrap();
    let mut rec_b = valid_rec;
    rec_b.source_id = "B".to_string();
    let eval = evaluate_delivered_race(
        &[
            RaceCandidateInput {
                source_id: "A".to_string(),
                gate: gate_a,
                cycle_h: MktRatio::new(7, 5).unwrap(),
                approval: expired,
                slot: SlotBindingState::BoundAvailable {
                    slot_id: "SLOT-A".to_string(),
                },
            },
            RaceCandidateInput {
                source_id: "B".to_string(),
                gate: gate_b,
                cycle_h: MktRatio::from_int(2),
                approval: rec_b,
                slot: SlotBindingState::BoundAvailable {
                    slot_id: "SLOT-B".to_string(),
                },
            },
        ],
        "dot-concrete-coarse-57",
        2026_0615,
        MktRatio::from_int(120),
        &payload,
    )
    .unwrap();
    assert!(eval.firm_ranking);
    assert_eq!(eval.winner.as_deref(), Some("B"));
    assert_eq!(eval.qualified.len(), 1);
    assert_eq!(eval.qualified[0].delivered_cents, 2_560);
    assert_eq!(
        eval.refusal
            .as_ref()
            .map(|r| (r.code.as_str(), r.exit_code)),
        Some((FQUARRY_REF_870, FQUARRY_REF_870_EXIT))
    );
}

#[test]
fn ka_agg_03_three_paths_breakeven_mutations_and_b5_input_swap() {
    let st = MassUnitBasis::PayableShortTon;
    let base_vol = Quantity::new(MktRatio::from_int(1_000_000), st);
    let rep_vol = Quantity::new(MktRatio::from_int(900_000), st);
    let base_price = UnitRate::new(
        MktRatio::from_int(20),
        PriceBasisKind::RealizedPrice,
        st,
        "USD",
    )
    .unwrap();
    let rep_price = UnitRate::new(
        MktRatio::new(108, 5).unwrap(),
        PriceBasisKind::RealizedPrice,
        st,
        "USD",
    )
    .unwrap();
    let vc = UnitRate::new(
        MktRatio::from_int(9),
        PriceBasisKind::VariableCost,
        st,
        "USD",
    )
    .unwrap();
    let fixed = MktRatio::from_int(6_000_000);
    let step = MktRatio::from_int(800_000);

    let r_base = ebitda(&base_vol, &base_price, &vc, fixed, MktRatio::zero()).unwrap();
    let r_no_step = ebitda(&rep_vol, &rep_price, &vc, fixed, MktRatio::zero()).unwrap();
    let r_with_step = ebitda(&rep_vol, &rep_price, &vc, fixed, step).unwrap();

    assert_eq!(r_base.exact_usd, MktRatio::from_int(5_000_000));
    assert_eq!(r_base.money.cents, 500_000_000);
    assert_eq!(r_no_step.exact_usd, MktRatio::from_int(5_340_000));
    assert_eq!(r_no_step.money.cents, 534_000_000);
    assert_eq!(r_with_step.exact_usd, MktRatio::from_int(4_540_000));
    assert_eq!(r_with_step.money.cents, 454_000_000);

    // Exact breakeven volume = 55/63 Mst = 55,000,000 / 63 st.
    let be = breakeven_repriced_volume(&base_vol, &base_price, &rep_price, &vc).unwrap();
    assert_eq!(be, MktRatio::new(55_000_000, 63).unwrap());

    // B5 $15/st variable cost mutation yields -$1.00M base EBITDA.
    let b5_vc = UnitRate::new(
        MktRatio::from_int(15),
        PriceBasisKind::VariableCost,
        st,
        "USD",
    )
    .unwrap();
    let r_b5 = ebitda(&base_vol, &base_price, &b5_vc, fixed, MktRatio::zero()).unwrap();
    assert_eq!(r_b5.exact_usd, MktRatio::from_int(-1_000_000));
    assert_eq!(r_b5.money.cents, -100_000_000);

    // One-sided st -> t conversion on volume alone refuses FQUARRY-REF-102 exit 3.
    let mt_vol = rep_vol.convert_to_metric_tonnes().unwrap();
    let unit_err =
        ebitda(&mt_vol, &rep_price, &vc, fixed, step).expect_err("one-sided st->t refused");
    assert_eq!(unit_err.code, FQUARRY_REF_102);
    assert_eq!(unit_err.exit_code, FQUARRY_REF_102_EXIT);

    // Inputs-digest binding rejects mismatched payload with FQUARRY-REF-439 exit 8.
    let exp_dig = blake3_wire_digest(b"canonical-ka-agg-03-inputs");
    verify_inputs_digest_binding(&exp_dig, b"canonical-ka-agg-03-inputs").expect("matching");
    let swap_err = verify_inputs_digest_binding(&exp_dig, b"b5-table-15usd-inputs")
        .expect_err("swapped inputs refused");
    assert_eq!(swap_err.code, FQUARRY_REF_439);
    assert_eq!(swap_err.exit_code, FQUARRY_REF_439_EXIT);
}

#[test]
fn mkt_ratio_exact_arithmetic_half_even_rounding_and_registry_parity() {
    // Half-even cent rounding: $0.005 -> 0c (even), $0.015 -> 2c (even), -$0.015 -> -2c.
    assert_eq!(
        Money::from_exact_usd(MktRatio::new(1, 200).unwrap(), "USD")
            .unwrap()
            .cents,
        0
    );
    assert_eq!(
        Money::from_exact_usd(MktRatio::new(3, 200).unwrap(), "USD")
            .unwrap()
            .cents,
        2
    );
    assert_eq!(
        Money::from_exact_usd(MktRatio::new(-3, 200).unwrap(), "USD")
            .unwrap()
            .cents,
        -2
    );
    let zero_den = MktRatio::new(1, 0).expect_err("zero den refused");
    assert_eq!(zero_den.code, FQUARRY_REF_104);
    assert_eq!(zero_den.exit_code, FQUARRY_REF_104_EXIT);

    let raw_reg = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_codes_against_registry_toml(&raw_reg).expect("all 5 refusal codes match");
    validate_mkt_roster_completeness(&GATE_MKT_02_STEP_IDS).expect("roster valid");
}

#[test]
fn planted_negative_tampered_expected_fields_or_refusal_code_fail_every_fixture() {
    let roster = load_pinned_roster().expect("load pinned");
    let by_step: BTreeMap<String, _> = roster
        .iter()
        .map(|f| (f.step_id.clone(), f.clone()))
        .collect();

    // Tamper each pinned fixture's expected output or refusal_code in raw TOML bytes and prove
    // zero-echo rejection across all 8 fixtures.
    let mutations: [(&str, &str, &str); 8] = [
        ("ka-agg-01", "\nwinner = \"A\"", "\nwinner = \"B\""),
        (
            "ka-agg-01-mut-expiry",
            "\nrefusal_code = \"FQUARRY-REF-870\"",
            "\nrefusal_code = \"FQUARRY-REF-999\"",
        ),
        (
            "ka-agg-01-mut-slot-exhausted",
            "\nrefusal_code = \"FQUARRY-REF-304\"",
            "\nrefusal_code = \"FQUARRY-REF-999\"",
        ),
        (
            "ka-agg-01-mut-slot-unbound",
            "\nfirm_ranking = false",
            "\nfirm_ranking = true",
        ),
        (
            "ka-agg-01-mut-cycle",
            "\ntie_cycle_h_num = \"109\"",
            "\ntie_cycle_h_num = \"110\"",
        ),
        (
            "ka-agg-03",
            "\nrepriced_with_step_cents = \"454000000\"",
            "\nrepriced_with_step_cents = \"534000000\"",
        ),
        (
            "ka-agg-03-mut-b5-swap",
            "\nrefusal_code = \"FQUARRY-REF-439\"",
            "\nrefusal_code = \"FQUARRY-REF-999\"",
        ),
        (
            "ka-agg-03-mut-step-unit",
            "\none_sided_unit_refusal_code = \"FQUARRY-REF-102\"",
            "\none_sided_unit_refusal_code = \"FQUARRY-REF-999\"",
        ),
    ];

    for ((step_id, raw), (m_step, needle, repl)) in
        PINNED_GATE_MKT_02_FIXTURES.iter().zip(mutations.iter())
    {
        assert_eq!(step_id, m_step);
        let tampered = raw.replacen(needle, repl, 1);
        assert_ne!(&tampered, raw, "needle `{needle}` missing in `{step_id}`");
        let parsed = parse_fixture_toml(&tampered).expect("parse tampered TOML");
        let err = run_case(&parsed, GATE_MKT_02_CUT, Some(&by_step)).expect_err(&format!(
            "tampered fixture `{step_id}` ({needle} -> {repl}) MUST fail"
        ));
        assert_eq!(err.code, FQUARRY_REF_439);
        assert_eq!(err.exit_code, FQUARRY_REF_439_EXIT);
    }

    // Tampered pinned input digest must fail rerun_gate_mkt_02_v1.
    let mut tampered_inputs = gate_mkt_02_pinned_inputs();
    tampered_inputs[1].digest = blake3_wire_digest(b"tampered-ka-agg-01-mut-expiry");
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_MKT_02_CUT.to_string(),
    ];
    assert!(matches!(
        rerun_gate_mkt_02_v1(&tampered_inputs, &argv),
        Err(VerifyFailure::RerunOutputMismatch { ref output_name, .. }) if output_name == "ka-agg-01-mut-expiry"
    ));
}

#[test]
fn verify_bundle_pass_and_mutated_bundles_exit_8_in_process_and_cli() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateMkt02V1).unwrap(),
        r#"{"kind":"builtin_gate_mkt02_v1"}"#
    );

    let prod_sk = SigningKey::from_bytes(&[0x71u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x82u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let pinned_inputs = gate_mkt_02_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_MKT_02_CUT.to_string(),
    ];
    let expected_outputs =
        rerun_gate_mkt_02_v1(&pinned_inputs, &argv).expect("deterministic rerun");
    assert_eq!(expected_outputs.len(), 9);

    let all_steps: Vec<String> = GATE_MKT_02_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .chain(std::iter::once("mutated-controls".to_string()))
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_MKT_02_ROSTER_ID.to_string(),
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

    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0-mkt02-unit"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-11-unit-clean-tree"),
        generated_sources: vec![],
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "vmi1153651".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = blake3_wire_digest(&to_jcs_bytes(&manifest, VERIFY_BUDGET).unwrap());
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "vmi1153651".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = runner_receipt.identity_digest().unwrap();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_MKT_02_ID).unwrap(),
        scope: "bd-021.11-gate-mkt-02-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_mkt_02_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps: all_steps
            .iter()
            .map(|s| ExpectedStep {
                step: s.clone(),
                expected_cut: GATE_MKT_02_CUT.to_string(),
                expected_world: Some(WorldRef::Replay),
                expected_exit_code: None,
            })
            .collect(),
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["vmi1153651".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_MKT_02_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("exact-rational-mkt-oracle-std".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateMkt02V1,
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
        trust_root_id: "bd-021-11-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-mkt02-unit").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-mkt02-unit").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-mkt02-unit").unwrap(),
            key_id: "wit-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: wit_pk_hex,
        }],
        stages: vec![stage],
    };

    let out_by_name: BTreeMap<String, _> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let inputs_vec_digest =
        blake3_wire_digest(&to_jcs_bytes(&pinned_inputs, VERIFY_BUDGET).unwrap());
    let run_id = "bd-021-11-unit-run".to_string();
    let genesis = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).unwrap();

    let build_bundle = |step_names: &[String]| -> VerifyBundle {
        let mut prev = genesis.clone();
        let mut steps = Vec::with_capacity(step_names.len());
        for (idx, s) in step_names.iter().enumerate() {
            let mut od = BTreeMap::new();
            if let Some(d) = out_by_name.get(s) {
                od.insert(s.clone(), d.clone());
            }
            let mut detail = BTreeMap::new();
            detail.insert(
                "cut".to_string(),
                serde_json::Value::String(GATE_MKT_02_CUT.to_string()),
            );
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: s.clone(),
                world: WorldRef::Replay,
                command: format!("gate-mkt-02 --step {s}"),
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
        let step_log_head = compute_step_log_head(&steps, VERIFY_BUDGET).unwrap();
        let mut wit = CoverageWitness {
            schema: COVERAGE_WITNESS_SCHEMA_V2.to_string(),
            expected_roster_digest: roster_digest.clone(),
            window_start: PosixNanos(1_700_000_000_000_000_000),
            window_end: PosixNanos(1_700_000_060_000_000_000),
            observed_at: PosixNanos(1_700_000_030_000_000_000),
            terminal_position: ExactU128(all_steps.len() as u128),
            information_target: ExactU128(all_steps.len() as u128),
            information_observed: ExactU128(all_steps.len() as u128),
            witness_principal: PrincipalId::new("fquarry-witness-mkt02-unit").unwrap(),
            pending_needs: vec![],
            run_id: run_id.clone(),
            step_log_head,
            bundle_content_digest: blake3_wire_digest(b"placeholder"),
            signature: BundleSignature {
                algorithm: "ed25519".to_string(),
                key_id: "wit-1".to_string(),
                signature_hex: "00".repeat(64),
            },
        };
        let mut b = VerifyBundle {
            schema: "fquarry.verify_bundle.v1".to_string(),
            bundle_id: blake3_wire_digest(b"placeholder"),
            gate: GateId::new(GATE_MKT_02_ID).unwrap(),
            registered_stage: stage_digest.clone(),
            coverage_witness: blake3_wire_digest(b"placeholder"),
            witness_payload: wit.clone(),
            pins: PinSet {
                toolchain: toolchain.clone(),
                components: vec![PinnedComponent {
                    name: "fquarry-verify".to_string(),
                    commit: "0123456789abcdef0123456789abcdef01234567".to_string(),
                    binary_digest: Some(blake3_wire_digest(b"fquarry-verify")),
                }],
                unpinned: false,
            },
            inputs: pinned_inputs.clone(),
            steps,
            outputs: expected_outputs.clone(),
            producer: PrincipalId::new("fquarry-producer-mkt02-unit").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-mkt02-unit").unwrap(),
                    storage: StorageRef("file:///spool/bd-021-11-unit.json".to_string()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inputs_vec_digest.clone(),
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("exact-rational-mkt-oracle-std".to_string()),
                    derivation: blake3_wire_digest(b"dr1-332-334-exact-rational"),
                },
            ],
            runner: runner_receipt.clone(),
            clean_build_manifest: Some(manifest.clone()),
            declared_support: EvidenceSupportLevel::LocalDeterministicControl,
            argv: argv.clone(),
            signature: BundleSignature {
                algorithm: "ed25519".to_string(),
                key_id: "prod-1".to_string(),
                signature_hex: "00".repeat(64),
            },
        };
        wit.bundle_content_digest = b.compute_content_digest().unwrap();
        let wit_sig = wit_sk.sign(&wit.signing_preimage().unwrap());
        wit.signature.signature_hex = hex_encode(&wit_sig.to_bytes());
        b.coverage_witness = wit.digest().unwrap();
        b.witness_payload = wit;
        b.bundle_id = b.compute_bundle_id().unwrap();
        let prod_sig = prod_sk.sign(&b.signing_preimage().unwrap());
        b.signature.signature_hex = hex_encode(&prod_sig.to_bytes());
        b
    };

    let ctx = VerifyContext::default();
    let pos_bundle = build_bundle(&all_steps);
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &ctx);
    assert!(
        pos_report.closes_gate(),
        "positive GATE-MKT-02 bundle must pass: {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    let omitted: Vec<String> = all_steps
        .iter()
        .filter(|s| s.as_str() != "ka-agg-03-mut-step-unit")
        .cloned()
        .collect();
    let mut reord = all_steps.clone();
    reord.swap(0, 1);
    let mut dup = vec!["ka-agg-01".to_string()];
    dup.extend(all_steps.iter().cloned());

    for (label, steps) in [("omit", &omitted), ("reorder", &reord), ("duplicate", &dup)] {
        let rep = verify_bundle(&trust_root, &build_bundle(steps), &ctx);
        assert!(!rep.closes_gate(), "mutant `{label}` must not pass");
        assert!(matches!(
            rep.verdict(),
            GateVerdict::Fail {
                reason: VerifyFailure::StepCoverage { .. },
                ..
            }
        ));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let root_dir = repo_root();
        let tmp_base = std::env::var_os("CARGO_TARGET_TMPDIR")
            .map(PathBuf::from)
            .filter(|p| !p.starts_with(&root_dir))
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        let tmp = tempfile::tempdir_in(tmp_base).expect("tempdir outside repo_root");
        let trust_dir = tmp.path().join("verifier_trust");
        fs::create_dir_all(&trust_dir).expect("mkdir trust_dir");
        fs::set_permissions(&trust_dir, fs::Permissions::from_mode(0o700)).expect("chmod 0700");
        let trust_path = trust_dir.join("trust_root.json");
        fs::write(
            &trust_path,
            to_jcs_bytes(&trust_root, VERIFY_BUDGET).expect("trust jcs"),
        )
        .expect("write trust");
        fs::set_permissions(&trust_path, fs::Permissions::from_mode(0o600)).expect("chmod 0600");

        let pos_path = tmp.path().join("positive.json");
        fs::write(
            &pos_path,
            to_jcs_bytes(&pos_bundle, VERIFY_BUDGET).expect("pos jcs"),
        )
        .expect("write pos");

        let bin = env!("CARGO_BIN_EXE_fquarry-verify");
        let pos_out = Command::new(bin)
            .env_clear()
            .args([
                "bundle",
                "--trust",
                trust_path.to_str().unwrap(),
                "--json",
                pos_path.to_str().unwrap(),
            ])
            .output()
            .expect("run fquarry-verify positive");
        assert_eq!(pos_out.status.code(), Some(0));
        let pos_env: serde_json::Value =
            serde_json::from_slice(&pos_out.stdout).expect("parse positive JSON");
        assert_eq!(pos_env["status"].as_str(), Some("Ok"));
        assert_eq!(pos_env["synthetic"].as_bool(), Some(true));
        assert_eq!(pos_env["data"]["gate"].as_str(), Some(GATE_MKT_02_ID));
        assert!(
            pos_env["data"]["verdict"]["Pass"]["independent_rerun"]
                .as_str()
                .is_some_and(
                    |s| s.starts_with("rcpt:verify:") && s.len() == "rcpt:verify:".len() + 64
                )
        );

        for (label, steps) in [("omit", &omitted), ("reorder", &reord), ("duplicate", &dup)] {
            let p = tmp.path().join(format!("mutated_{label}.json"));
            fs::write(
                &p,
                to_jcs_bytes(&build_bundle(steps), VERIFY_BUDGET).expect("mut jcs"),
            )
            .expect("write mut");
            let out = Command::new(bin)
                .env_clear()
                .args([
                    "bundle",
                    "--trust",
                    trust_path.to_str().unwrap(),
                    "--json",
                    p.to_str().unwrap(),
                ])
                .output()
                .expect("run fquarry-verify mutated");
            assert_eq!(
                out.status.code(),
                Some(8),
                "mutated CLI bundle `{label}` must exit 8"
            );
        }
    }
}
