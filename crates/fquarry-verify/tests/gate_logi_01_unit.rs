//! Unit and BD-013 bundle-verification tests for `fquarry-verify::known_answers::logi`
//! (BD-021.12 / `fq-87d`, GATE-LOGI-01 M0: KA-AGG-06/08/38).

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
use fquarry_verify::known_answers::logi::{
    CostComponent, DR1_SOURCE_CUT_DIGEST, DR1_SOURCE_CUT_PATH, ExactRatio, FQUARRY_REF_102,
    FQUARRY_REF_102_EXIT, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FQUARRY_REF_439,
    FQUARRY_REF_439_EXIT, FreightBasis, GATE_LOGI_01_CASE_IDS, GATE_LOGI_01_CUT, GATE_LOGI_01_ID,
    GATE_LOGI_01_MUTATED_CONTROLS, GATE_LOGI_01_ROSTER_ID, GATE_LOGI_01_STEP_IDS, LogiFixture,
    MassState, PeriodBasis, PresentationMode, SupplySource, TonUnit, UnitRate, affiliate_gain,
    break_even_volume, cheapest_feasible_allocation, cheapest_feasible_allocation_exhaustive,
    compare_landed_rates, component_list_digest, convert_period_fixed_and_volume,
    convert_rate_and_qty_short_metric, gate_logi_01_mutated_controls_digest,
    gate_logi_01_pinned_inputs, landed_cost, load_all_fixtures_from_dir, load_pinned_fixtures,
    period_cash, rerun_gate_logi_01_v1, run_case, run_control,
};
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-logi-01")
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

#[test]
fn landed_cost_on_ka_agg_06_components_and_advantages() {
    let rail_comps = [
        ("origin_gate", ExactRatio::from_int(12)),
        ("origin_handling", ExactRatio::new(6, 5).unwrap()),
        ("rail_line_haul", ExactRatio::from_int(8)),
        ("terminal", ExactRatio::new(16, 5).unwrap()),
        ("final_truck", ExactRatio::from_int(6)),
    ]
    .map(|(n, amt)| CostComponent {
        name: n.to_string(),
        rate: UnitRate::payable_short_delivered(amt),
    });
    let (rail, deriv) = landed_cost(&rail_comps).unwrap();
    assert_eq!(rail.amount_usd, ExactRatio::new(152, 5).unwrap());
    assert_eq!(rail.amount_usd.format_usd_2dp().unwrap(), "30.40");
    assert_eq!(rail.amount_usd.round_half_even_cents().unwrap(), 3040);
    assert!(deriv.contains("152/5"));

    let (truck, _) = landed_cost(&[
        CostComponent {
            name: "origin_gate".to_string(),
            rate: UnitRate::payable_short_delivered(ExactRatio::from_int(12)),
        },
        CostComponent {
            name: "truck_haul".to_string(),
            rate: UnitRate::payable_short_delivered(ExactRatio::from_int(23)),
        },
    ])
    .unwrap();
    assert_eq!(truck.amount_usd, ExactRatio::from_int(35));

    let local = UnitRate::payable_short_delivered(ExactRatio::from_int(28));
    assert_eq!(
        compare_landed_rates(&truck, &rail).unwrap(),
        ExactRatio::new(23, 5).unwrap()
    ); // $4.60/st
    assert_eq!(
        compare_landed_rates(&rail, &local).unwrap(),
        ExactRatio::new(12, 5).unwrap()
    ); // $2.40/st
}

#[test]
fn cheapest_feasible_allocation_uncapped_caps_and_30_40_tie() {
    let lp = UnitRate::payable_short_delivered(ExactRatio::from_int(28));
    let rp = UnitRate::payable_short_delivered(ExactRatio::new(152, 5).unwrap());
    let tp = UnitRate::payable_short_delivered(ExactRatio::from_int(35));

    let mk = |lcap: Option<u64>, rcap: Option<u64>, tcap: Option<u64>| {
        [
            SupplySource {
                name: "local".to_string(),
                price: lp,
                cap_st: lcap,
            },
            SupplySource {
                name: "rail".to_string(),
                price: rp,
                cap_st: rcap,
            },
            SupplySource {
                name: "remote_truck".to_string(),
                price: tp,
                cap_st: tcap,
            },
        ]
    };

    // Uncapped 1,000 st -> local 1,000 at $28,000
    let s_uncapped = mk(None, None, None);
    let a_uncapped = cheapest_feasible_allocation(1_000, &s_uncapped).unwrap();
    let e_uncapped = cheapest_feasible_allocation_exhaustive(1_000, &s_uncapped).unwrap();
    assert_eq!(a_uncapped.assigned, e_uncapped.assigned);
    assert_eq!(
        a_uncapped.assigned,
        vec![
            ("local".to_string(), 1000),
            ("rail".to_string(), 0),
            ("remote_truck".to_string(), 0)
        ]
    );
    assert_eq!(a_uncapped.total_cost_usd, ExactRatio::from_int(28_000));
    assert_eq!(a_uncapped.total_cost_cents, 2_800_000);

    // Local cap 600 -> local 600 + rail 400 = $28,960
    let s_cap600 = mk(Some(600), None, None);
    let a_cap600 = cheapest_feasible_allocation(1_000, &s_cap600).unwrap();
    let e_cap600 = cheapest_feasible_allocation_exhaustive(1_000, &s_cap600).unwrap();
    assert_eq!(a_cap600.assigned, e_cap600.assigned);
    assert_eq!(
        a_cap600.assigned,
        vec![
            ("local".to_string(), 600),
            ("rail".to_string(), 400),
            ("remote_truck".to_string(), 0)
        ]
    );
    assert_eq!(a_cap600.total_cost_usd, ExactRatio::from_int(28_960));
    assert_eq!(a_cap600.total_cost_cents, 2_896_000);

    // Local cap 600 + rail cap 300 -> local 600 + rail 300 + remote_truck 100 = $29,420
    let s_cap300 = mk(Some(600), Some(300), None);
    let a_cap300 = cheapest_feasible_allocation(1_000, &s_cap300).unwrap();
    let e_cap300 = cheapest_feasible_allocation_exhaustive(1_000, &s_cap300).unwrap();
    assert_eq!(a_cap300.assigned, e_cap300.assigned);
    assert_eq!(
        a_cap300.assigned,
        vec![
            ("local".to_string(), 600),
            ("rail".to_string(), 300),
            ("remote_truck".to_string(), 100)
        ]
    );
    assert_eq!(a_cap300.total_cost_usd, ExactRatio::from_int(29_420));
    assert_eq!(a_cap300.total_cost_cents, 2_942_000);

    // Exact $30.40/st tie -> PreferSourceOrder chooses local; $30.41/st -> rail strictly cheaper
    let tie_sources = [
        SupplySource {
            name: "local".to_string(),
            price: rp,
            cap_st: None,
        },
        SupplySource {
            name: "rail".to_string(),
            price: rp,
            cap_st: None,
        },
        SupplySource {
            name: "remote_truck".to_string(),
            price: tp,
            cap_st: None,
        },
    ];
    let tie_res = cheapest_feasible_allocation(1_000, &tie_sources).unwrap();
    assert_eq!(tie_res.assigned[0].1, 1_000);
    assert_eq!(tie_res.total_cost_usd, ExactRatio::from_int(30_400));

    let above_tie = [
        SupplySource {
            name: "local".to_string(),
            price: UnitRate::payable_short_delivered(ExactRatio::new(3041, 100).unwrap()),
            cap_st: None,
        },
        SupplySource {
            name: "rail".to_string(),
            price: rp,
            cap_st: None,
        },
        SupplySource {
            name: "remote_truck".to_string(),
            price: tp,
            cap_st: None,
        },
    ];
    let above_res = cheapest_feasible_allocation(1_000, &above_tie).unwrap();
    assert_eq!(above_res.assigned[0].1, 0);
    assert_eq!(above_res.assigned[1].1, 1_000);
    assert_eq!(above_res.total_cost_usd, ExactRatio::from_int(30_400));
}

#[test]
fn affiliate_gain_at_all_transfer_prices_and_presentations() {
    let vc = UnitRate::payable_short_delivered(ExactRatio::from_int(12));
    let ext = UnitRate::payable_short_delivered(ExactRatio::from_int(23));
    let aff = UnitRate::payable_short_delivered(ExactRatio::from_int(26));

    for (t_val, exp_qm, exp_as) in [
        (12, 0, 14),
        (15, 3, 11),
        (23, 11, 3),
        (25, 13, 1),
        (26, 14, 0),
    ] {
        let tp = UnitRate::payable_short_delivered(ExactRatio::from_int(t_val));
        let gross = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Gross).unwrap();
        let net = affiliate_gain(&vc, &ext, &aff, &tp, PresentationMode::Net).unwrap();
        assert_eq!(gross.quarry_margin, ExactRatio::from_int(exp_qm));
        assert_eq!(gross.affiliate_saving, ExactRatio::from_int(exp_as));
        assert_eq!(gross.internal_saving, ExactRatio::from_int(14));
        assert_eq!(gross.external_contribution, ExactRatio::from_int(11));
        assert_eq!(gross.consolidated_gain, ExactRatio::from_int(3));
        assert!(gross.intercompany_external_cash.is_zero());
        assert_eq!(gross.consolidated_gain, net.consolidated_gain);
        assert_eq!(gross.internal_saving, net.internal_saving);
    }
}

#[test]
fn break_even_volume_and_period_cash_at_600k_750k_900k_and_monthly() {
    let fixed_yr = ExactRatio::from_int(3_000_000);
    let margin = UnitRate::payable_short_delivered(ExactRatio::from_int(4));

    let be_yr = break_even_volume(fixed_yr, PeriodBasis::Annual, &margin).unwrap();
    assert_eq!(be_yr.break_even_volume_st, ExactRatio::from_int(750_000));
    assert_eq!(be_yr.period, PeriodBasis::Annual);

    let c600 = period_cash(
        fixed_yr,
        PeriodBasis::Annual,
        &margin,
        600_000,
        PeriodBasis::Annual,
    )
    .unwrap();
    assert_eq!(c600.net_cash_usd, ExactRatio::from_int(-600_000));
    assert_eq!(c600.signed_display, "-$600,000.00/yr");

    let c750 = period_cash(
        fixed_yr,
        PeriodBasis::Annual,
        &margin,
        750_000,
        PeriodBasis::Annual,
    )
    .unwrap();
    assert_eq!(c750.net_cash_usd, ExactRatio::from_int(0));
    assert_eq!(c750.signed_display, "$0.00/yr");

    let c900 = period_cash(
        fixed_yr,
        PeriodBasis::Annual,
        &margin,
        900_000,
        PeriodBasis::Annual,
    )
    .unwrap();
    assert_eq!(c900.net_cash_usd, ExactRatio::from_int(600_000));
    assert_eq!(c900.signed_display, "+$600,000.00/yr");

    let (fixed_mo, be_mo_conv) = convert_period_fixed_and_volume(
        fixed_yr,
        be_yr.break_even_volume_st,
        PeriodBasis::Annual,
        PeriodBasis::Monthly,
    )
    .unwrap();
    assert_eq!(fixed_mo, ExactRatio::from_int(250_000));
    assert_eq!(be_mo_conv, ExactRatio::from_int(62_500));
    let be_mo = break_even_volume(fixed_mo, PeriodBasis::Monthly, &margin).unwrap();
    assert_eq!(be_mo.break_even_volume_st, ExactRatio::from_int(62_500));
    assert_eq!(be_mo.period, PeriodBasis::Monthly);
}

#[test]
fn basis_and_ratio_refusals_and_single_display_boundary_cent_rounding() {
    // 1. Metric tonne without registered conversion -> FQUARRY-REF-102 (exit 3)
    let err_metric = landed_cost(&[CostComponent {
        name: "metric_leg".to_string(),
        rate: UnitRate {
            amount_usd: ExactRatio::from_int(10),
            ton_unit: TonUnit::Metric,
            mass_state: MassState::PayableCommercialDry,
            freight_basis: FreightBasis::Delivered,
        },
    }])
    .unwrap_err();
    assert_eq!(err_metric.code, FQUARRY_REF_102);
    assert_eq!(err_metric.exit_code, FQUARRY_REF_102_EXIT);

    // 2. Wet basis without registered conversion -> FQUARRY-REF-102 (exit 3)
    let err_wet = landed_cost(&[CostComponent {
        name: "wet_leg".to_string(),
        rate: UnitRate {
            amount_usd: ExactRatio::from_int(10),
            ton_unit: TonUnit::Short,
            mass_state: MassState::AsWeighedWet,
            freight_basis: FreightBasis::Delivered,
        },
    }])
    .unwrap_err();
    assert_eq!(err_wet.code, FQUARRY_REF_102);
    assert_eq!(err_wet.exit_code, FQUARRY_REF_102_EXIT);

    // 3. Delivered vs FOB without freight leg -> FQUARRY-REF-102 (exit 3)
    let deliv = UnitRate::payable_short_delivered(ExactRatio::from_int(28));
    let fob = UnitRate {
        amount_usd: ExactRatio::from_int(12),
        ton_unit: TonUnit::Short,
        mass_state: MassState::PayableCommercialDry,
        freight_basis: FreightBasis::FobPlant,
    };
    let err_fob = compare_landed_rates(&deliv, &fob).unwrap_err();
    assert_eq!(err_fob.code, FQUARRY_REF_102);
    assert_eq!(err_fob.exit_code, FQUARRY_REF_102_EXIT);

    // 4. Annual fixed cost mixed with monthly throughput -> FQUARRY-REF-102 (exit 3)
    let margin = UnitRate::payable_short_delivered(ExactRatio::from_int(4));
    let err_period = period_cash(
        ExactRatio::from_int(3_000_000),
        PeriodBasis::Annual,
        &margin,
        62_500,
        PeriodBasis::Monthly,
    )
    .unwrap_err();
    assert_eq!(err_period.code, FQUARRY_REF_102);
    assert_eq!(err_period.exit_code, FQUARRY_REF_102_EXIT);

    // 5. Invalid ratio, zero margin, overflow -> FQUARRY-REF-104 (exit 3)
    let err_z = ExactRatio::new(1, 0).unwrap_err();
    assert_eq!(err_z.code, FQUARRY_REF_104);
    assert_eq!(err_z.exit_code, FQUARRY_REF_104_EXIT);
    let err_m0 = break_even_volume(
        ExactRatio::from_int(100),
        PeriodBasis::Annual,
        &UnitRate::payable_short_delivered(ExactRatio::from_int(0)),
    )
    .unwrap_err();
    assert_eq!(err_m0.code, FQUARRY_REF_104);
    assert_eq!(err_m0.exit_code, FQUARRY_REF_104_EXIT);
    let err_ovf = ExactRatio::from_int(i128::MAX)
        .checked_mul(ExactRatio::from_int(2))
        .unwrap_err();
    assert_eq!(err_ovf.code, FQUARRY_REF_104);
    assert_eq!(err_ovf.exit_code, FQUARRY_REF_104_EXIT);

    // 6. Cent rounding happens ONCE at display boundary (half-even):
    //    Two half-cent components ($0.005 + $0.005 = $0.01) sum exact before rounding -> 1 cent (NOT 0 + 0).
    let (sum_rate, _) = landed_cost(&[
        CostComponent {
            name: "a".to_string(),
            rate: UnitRate::payable_short_delivered(ExactRatio::new(1, 200).unwrap()),
        },
        CostComponent {
            name: "b".to_string(),
            rate: UnitRate::payable_short_delivered(ExactRatio::new(1, 200).unwrap()),
        },
    ])
    .unwrap();
    assert_eq!(sum_rate.amount_usd, ExactRatio::new(1, 100).unwrap());
    assert_eq!(sum_rate.amount_usd.round_half_even_cents().unwrap(), 1);
    assert_eq!(
        ExactRatio::new(1, 200)
            .unwrap()
            .round_half_even_cents()
            .unwrap(),
        0
    );
    assert_eq!(
        ExactRatio::new(3, 200)
            .unwrap()
            .round_half_even_cents()
            .unwrap(),
        2
    );

    // 7. Explicit st <-> t conversion preserves exact $/load
    let rail = UnitRate::payable_short_delivered(ExactRatio::new(152, 5).unwrap());
    let (qty_t, rate_t) =
        convert_rate_and_qty_short_metric(ExactRatio::from_int(25), &rail, TonUnit::Metric)
            .unwrap();
    assert_eq!(
        qty_t.checked_mul(rate_t.amount_usd).unwrap(),
        ExactRatio::from_int(760)
    );
}

#[test]
fn all_seven_fixtures_six_controls_and_dr1_source_cut_pass_identically() {
    let dr1_bytes = std::fs::read(repo_root().join(DR1_SOURCE_CUT_PATH))
        .expect("DR1 source cut exists at repo root");
    assert_eq!(
        blake3_wire_digest(&dr1_bytes).as_str(),
        DR1_SOURCE_CUT_DIGEST
    );

    let disk = load_all_fixtures_from_dir(&fixtures_dir()).expect("load 7 disk fixtures");
    let pinned = load_pinned_fixtures().expect("load 7 pinned fixtures");
    assert_eq!(disk.len(), GATE_LOGI_01_STEP_IDS.len());
    assert_eq!(pinned.len(), GATE_LOGI_01_STEP_IDS.len());

    for (idx, &step_id) in GATE_LOGI_01_STEP_IDS.iter().enumerate() {
        assert_eq!(disk[step_id].case_id, GATE_LOGI_01_CASE_IDS[idx]);
        assert_eq!(disk[step_id].raw_digest, pinned[step_id].raw_digest);
        let r_disk = run_case(&disk[step_id], GATE_LOGI_01_CUT).unwrap();
        let r_pin = run_case(&pinned[step_id], GATE_LOGI_01_CUT).unwrap();
        assert_eq!(r_disk, r_pin);
    }

    for &ctrl_id in &GATE_LOGI_01_MUTATED_CONTROLS {
        let r_disk = run_control(ctrl_id, &disk, GATE_LOGI_01_CUT).unwrap();
        let r_pin = run_control(ctrl_id, &pinned, GATE_LOGI_01_CUT).unwrap();
        assert_eq!(r_disk, r_pin);
    }

    // Verify B5 swap digest explicitly differs from DR1:337 even though both sum to $30.40/st.
    let f06 = &pinned["ka-agg-06"];
    let dr1_d = component_list_digest(
        &f06.rail_components
            .iter()
            .map(|c| (c.name.as_str(), c.rate.amount_usd))
            .collect::<Vec<_>>(),
    );
    let b5_d = component_list_digest(&[
        ("b5_c1", ExactRatio::new(29, 2).unwrap()),
        ("b5_c2", ExactRatio::new(21, 2).unwrap()),
        ("b5_c3", ExactRatio::from_int(3)),
        ("b5_c4", ExactRatio::new(12, 5).unwrap()),
    ]);
    assert_ne!(dr1_d, b5_d);

    // Loader rejects missing ton_unit or tampered DR1 digest
    let raw06 = std::fs::read_to_string(fixtures_dir().join("ka-agg-06.toml")).unwrap();
    let err_no_unit =
        LogiFixture::parse_toml(&raw06.replace("ton_unit = \"Short\"\n", "")).unwrap_err();
    assert_eq!(err_no_unit.code, FQUARRY_REF_102);
    assert_eq!(err_no_unit.exit_code, FQUARRY_REF_102_EXIT);

    let err_bad_dr1 =
        LogiFixture::parse_toml(&raw06.replace(DR1_SOURCE_CUT_DIGEST, &"0".repeat(64)))
            .unwrap_err();
    assert_eq!(err_bad_dr1.code, FQUARRY_REF_439);
    assert_eq!(err_bad_dr1.exit_code, FQUARRY_REF_439_EXIT);
}

// ============================================================================
// BD-013 VerifyBundle integration tests for RegisteredEntryPoint::BuiltinGateLogi01V1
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
        "basis-metric-tonne-unconverted"
        | "basis-wet-unconverted"
        | "basis-fob-vs-delivered"
        | "basis-annual-vs-monthly" => (ExitCode::DomainRefusal, Some(FQUARRY_REF_102.to_string())),
        "ratio-invalid-or-overflow" => (ExitCode::DomainRefusal, Some(FQUARRY_REF_104.to_string())),
        "mutation-b5-input-swap" => (
            ExitCode::VerificationFailure,
            Some(FQUARRY_REF_439.to_string()),
        ),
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
            serde_json::Value::String(GATE_LOGI_01_CUT.to_string()),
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
            command: format!("gate-logi-01 --step {name}"),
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

struct GateLogiFixtureHarness {
    trust_root: TrustRoot,
    bundle: VerifyBundle,
    producer_sk: SigningKey,
    witness_sk: SigningKey,
    roster_digest: fquarry_wire::WireDigest,
}

fn build_gate_logi_01_harness() -> GateLogiFixtureHarness {
    let producer_sk = SigningKey::from_bytes(&[0x45u8; 32]);
    let witness_sk = SigningKey::from_bytes(&[0x56u8; 32]);
    let toolchain = ToolchainDigest {
        channel: "stable".to_string(),
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-12-clean-tree"),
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

    let inputs = gate_logi_01_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_LOGI_01_CUT.to_string(),
    ];
    let expected_outputs: Vec<OutputDigest> =
        rerun_gate_logi_01_v1(&inputs, &argv).expect("deterministic GATE-LOGI-01 rerun");
    assert_eq!(
        expected_outputs.len(),
        GATE_LOGI_01_STEP_IDS.len() + GATE_LOGI_01_MUTATED_CONTROLS.len()
    );
    let outputs_by_name: BTreeMap<String, fquarry_wire::WireDigest> = expected_outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();

    let all_steps: Vec<&str> = GATE_LOGI_01_STEP_IDS
        .iter()
        .chain(GATE_LOGI_01_MUTATED_CONTROLS.iter())
        .copied()
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_LOGI_01_ROSTER_ID.to_string(),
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
                expected_cut: GATE_LOGI_01_CUT.to_string(),
                expected_world: Some(WorldRef::Replay),
                expected_exit_code: Some(ec),
            }
        })
        .collect();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_LOGI_01_ID).unwrap(),
        scope: "bd-021.12-gate-logi-01-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_logi_01_mutated_controls_digest(),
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
                allowed_values: vec![GATE_LOGI_01_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("dr1-exact-rational-derivation".to_string())],
        allowed_observations: Vec::new(),
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateLogi01V1,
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
        trust_root_id: "gate-logi-01-test-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-logi").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-logi").unwrap(),
            key_id: "prod-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&producer_sk.verifying_key().to_bytes()),
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-logi").unwrap(),
            key_id: "wit-key-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: hex_encode(&witness_sk.verifying_key().to_bytes()),
        }],
        stages: vec![stage.clone()],
    };

    let run_id = "gate-logi-01-run-001";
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
        witness_principal: PrincipalId::new("fquarry-witness-logi").unwrap(),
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
        gate: GateId::new(GATE_LOGI_01_ID).unwrap(),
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
        producer: PrincipalId::new("fquarry-producer-logi").unwrap(),
        independence: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId::new("fquarry-producer-logi").unwrap(),
                storage: StorageRef("file:///spool/gate-logi-01.json".to_string()),
            },
            IndependenceClaim::Recomputation {
                pinned_inputs: pinned_inputs_digest,
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("dr1-exact-rational-derivation".to_string()),
                derivation: blake3_wire_digest(b"dr1-logi-derivation"),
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

    GateLogiFixtureHarness {
        trust_root,
        bundle,
        producer_sk,
        witness_sk,
        roster_digest,
    }
}

fn resign(bundle: &mut VerifyBundle, h: &GateLogiFixtureHarness) {
    bundle.witness_payload.step_log_head =
        compute_step_log_head(&bundle.steps, VERIFY_BUDGET).unwrap();
    bundle.witness_payload.bundle_content_digest = bundle.compute_content_digest().unwrap();
    sign_test_witness(&mut bundle.witness_payload, &h.witness_sk, "wit-key-1");
    bundle.coverage_witness = bundle.witness_payload.digest().unwrap();
    sign_test_bundle(bundle, &h.producer_sk, "prod-key-1");
}

#[test]
fn bd013_verify_bundle_passes_gate_logi_01_and_refuses_all_mutated_verifier_controls() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateLogi01V1).unwrap(),
        r#"{"kind":"builtin_gate_logi01_v1"}"#
    );
    let h = build_gate_logi_01_harness();
    let report = verify_bundle(&h.trust_root, &h.bundle, &VerifyContext::default());
    assert!(
        report.closes_gate(),
        "expected sealed Pass for GATE-LOGI-01, got {:?}",
        report.verdict()
    );
    assert!(report.synthetic());

    let outputs_by_name: BTreeMap<String, fquarry_wire::WireDigest> = h
        .bundle
        .outputs
        .iter()
        .map(|o| (o.name.clone(), o.digest.clone()))
        .collect();
    let all_steps: Vec<&str> = GATE_LOGI_01_STEP_IDS
        .iter()
        .chain(GATE_LOGI_01_MUTATED_CONTROLS.iter())
        .copied()
        .collect();

    // Control 1: B5 input-digest swap (same $30.40 total, different ka-agg-06 fixture digest) -> Fail
    let mut b5_swap = h.bundle.clone();
    b5_swap.inputs[0].digest = blake3_wire_digest(b"b5-decomposition-14.50+10.50+3.00+2.40");
    let new_inp_d = blake3_wire_digest(&to_jcs_bytes(&b5_swap.inputs, VERIFY_BUDGET).unwrap());
    b5_swap.independence[1] = IndependenceClaim::Recomputation {
        pinned_inputs: new_inp_d,
    };
    resign(&mut b5_swap, &h);
    let r_b5 = verify_bundle(&h.trust_root, &b5_swap, &VerifyContext::default());
    assert!(matches!(
        r_b5.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Control 2: altered expected output digest -> Fail
    let mut altered = h.bundle.clone();
    altered.outputs[0].digest = blake3_wire_digest(b"tampered-expected-output");
    let mut altered_map = outputs_by_name.clone();
    altered_map.insert(
        altered.outputs[0].name.clone(),
        altered.outputs[0].digest.clone(),
    );
    altered.steps = build_chain_steps(
        &all_steps,
        "gate-logi-01-run-001",
        &h.roster_digest,
        &altered_map,
    );
    resign(&mut altered, &h);
    let r_alt = verify_bundle(&h.trust_root, &altered, &VerifyContext::default());
    assert!(matches!(
        r_alt.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Control 3: dropped case step (ka-agg-38 omitted) -> Fail
    let mut dropped = h.bundle.clone();
    let drop_names: Vec<&str> = all_steps
        .iter()
        .copied()
        .filter(|&s| s != "ka-agg-38")
        .collect();
    dropped.steps = build_chain_steps(
        &drop_names,
        "gate-logi-01-run-001",
        &h.roster_digest,
        &outputs_by_name,
    );
    resign(&mut dropped, &h);
    let r_drop = verify_bundle(&h.trust_root, &dropped, &VerifyContext::default());
    assert!(matches!(
        r_drop.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Control 4: reordered case steps -> Fail
    let mut reordered = h.bundle.clone();
    let mut reord_names = all_steps.clone();
    reord_names.swap(0, 1);
    reordered.steps = build_chain_steps(
        &reord_names,
        "gate-logi-01-run-001",
        &h.roster_digest,
        &outputs_by_name,
    );
    resign(&mut reordered, &h);
    let r_reord = verify_bundle(&h.trust_root, &reordered, &VerifyContext::default());
    assert!(matches!(
        r_reord.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Control 5: duplicated case step -> Fail
    let mut duplicated = h.bundle.clone();
    let mut dup_names = vec!["ka-agg-06"];
    dup_names.extend_from_slice(&all_steps);
    duplicated.steps = build_chain_steps(
        &dup_names,
        "gate-logi-01-run-001",
        &h.roster_digest,
        &outputs_by_name,
    );
    resign(&mut duplicated, &h);
    let r_dup = verify_bundle(&h.trust_root, &duplicated, &VerifyContext::default());
    assert!(matches!(
        r_dup.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));
}
