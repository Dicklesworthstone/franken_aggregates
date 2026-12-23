#![forbid(unsafe_code)]
//! Unit, negative-control, registry-binding, rounding-adversary, and BD-013 bundle-verification
//! tests for `fquarry-verify::known_answers::logi_int` (BD-021.13 / `fq-rmp`, GATE-LOGI-02 M0).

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
use fquarry_verify::known_answers::logi_int::{
    BatchTrainSpec, BipartiteTransportProblem, CoproductSpec, DemandCellBalance, EdgeWeightInput,
    ExactGapRatio, FQUARRY_REF_104, FQUARRY_REF_104_EXIT, FQUARRY_REF_117, FQUARRY_REF_117_EXIT,
    FQUARRY_REF_434, FQUARRY_REF_434_EXIT, FQUARRY_REF_435, FQUARRY_REF_435_EXIT, FQUARRY_REF_446,
    FQUARRY_REF_446_EXIT, FQUARRY_REF_455, FQUARRY_REF_455_EXIT, GATE_LOGI_02_CUT,
    GATE_LOGI_02_FAMILY_IDS, GATE_LOGI_02_ID, GATE_LOGI_02_MUTATED_CONTROL_IDS,
    GATE_LOGI_02_ROSTER_ID, GATE_LOGI_02_STEP_IDS, LogiIntRefusal, NetworkArc, NodeBalance,
    RoundingAdversarySpec, SignedNetworkProblem, SolveStatus, StorageEvent, StorageEventKind,
    TransportOrderProblem, check_candidate_objective_against_i128, check_signed_network_flows,
    check_storage_event_schedule, compute_optimality_gap_cents, compute_optimality_gap_usd,
    detect_uncapped_negative_cycle, enumerate_coproduct_supply, enumerate_signed_network,
    enumerate_transport_order, evaluate_batch_train_vs_truck, evaluate_rounding_adversary,
    gate_logi_02_mutated_controls_digest, gate_logi_02_pinned_inputs, load_pinned_roster,
    load_pinned_rounding_adversary, load_roster_from_dir, load_rounding_adversary_from_dir,
    parse_fixture_toml, recompute_objective_i64_checked, require_within_optimality_bound,
    rerun_gate_logi_02_v1, run_case, run_mutated_controls, simulate_storage_schedule,
    solve_bipartite_transport_exact, validate_batch_train_claim, validate_coproduct_claim,
    validate_demand_cell_balance, validate_edge_weight, validate_family_roster_completeness,
    validate_objective_lower_bound, validate_rounding_adversary_claim,
    verify_refusal_codes_against_registry_toml,
};
use fquarry_verify::known_answers::logi_int::{
    PINNED_GATE_LOGI_02_FIXTURES, PINNED_ROUNDING_ADVERSARY_FIXTURE,
};
use fquarry_verify::known_answers::logi02;
use fquarry_verify::monitors::{COVERAGE_WITNESS_SCHEMA_V2, CoverageWitness};
use fquarry_verify::oracles::ComparisonRule;
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/known_answers/gate-logi-02")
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
fn all_12_disk_and_pinned_fixtures_and_rounding_adversary_pass_identically() {
    // Also verify the `known_answers::logi02` alias resolves identically to `logi_int`.
    assert_eq!(logi02::GATE_LOGI_02_ID, GATE_LOGI_02_ID);

    let disk_roster = load_roster_from_dir(&fixtures_dir()).expect("load 12 disk fixtures");
    let pinned_roster = load_pinned_roster().expect("load 12 pinned fixtures");
    assert_eq!(disk_roster.len(), 12);
    assert_eq!(pinned_roster.len(), 12);

    let mut by_step = BTreeMap::new();
    for (idx, (disk, pinned)) in disk_roster.iter().zip(pinned_roster.iter()).enumerate() {
        assert_eq!(disk.step_id, GATE_LOGI_02_STEP_IDS[idx]);
        assert_eq!(disk.family_id, GATE_LOGI_02_FAMILY_IDS[idx]);
        assert_eq!(disk.raw_digest, pinned.raw_digest);
        assert!(disk.synthetic, "all M0 fixtures must be marked synthetic");

        let disk_res = run_case(disk, GATE_LOGI_02_CUT)
            .unwrap_or_else(|e| panic!("disk family {} failed: {e}", disk.family_id));
        let pinned_res = run_case(pinned, GATE_LOGI_02_CUT)
            .unwrap_or_else(|e| panic!("pinned family {} failed: {e}", pinned.family_id));
        assert_eq!(disk_res, pinned_res);
        by_step.insert(disk.step_id.clone(), disk.clone());
    }

    let disk_ra =
        load_rounding_adversary_from_dir(&fixtures_dir()).expect("load disk rounding adversary");
    let pinned_ra = load_pinned_rounding_adversary().expect("load pinned rounding adversary");
    assert_eq!(disk_ra.raw_digest, pinned_ra.raw_digest);
    assert_eq!(
        run_case(&disk_ra, GATE_LOGI_02_CUT).expect("disk RA"),
        run_case(&pinned_ra, GATE_LOGI_02_CUT).expect("pinned RA")
    );

    let mut_res =
        run_mutated_controls(&by_step, &disk_ra, GATE_LOGI_02_CUT).expect("mutated controls pass");
    assert_eq!(
        mut_res.control_ids.len(),
        GATE_LOGI_02_MUTATED_CONTROL_IDS.len()
    );
}

#[test]
fn f01_signed_balances_exhaustive_flipped_sign_and_negative_mass() {
    let prob = SignedNetworkProblem {
        nodes: vec![
            NodeBalance {
                id: "A".to_string(),
                balance: 50,
            },
            NodeBalance {
                id: "B".to_string(),
                balance: 30,
            },
            NodeBalance {
                id: "C".to_string(),
                balance: -80,
            },
        ],
        arcs: vec![
            NetworkArc {
                id: "A->C".to_string(),
                from: "A".to_string(),
                to: "C".to_string(),
                capacity: Some(50),
                unit_cost_cents: 2_000,
            },
            NetworkArc {
                id: "B->C".to_string(),
                from: "B".to_string(),
                to: "C".to_string(),
                capacity: Some(30),
                unit_cost_cents: 2_300,
            },
        ],
    };

    let cert = enumerate_signed_network(&prob).expect("F01 optimal");
    assert_eq!(cert.status, SolveStatus::Optimal);
    assert_eq!(cert.feasible_objective_cents, Some(169_000));
    assert_eq!(cert.flows["A->C"], 50);
    assert_eq!(cert.flows["B->C"], 30);
    assert_eq!(cert.gap, Some(ExactGapRatio::zero()));

    // Mutation A: flip C sign to +80 (sum = +160 != 0) -> Infeasible, no certificate.
    let mut flipped = prob.clone();
    flipped.nodes[2].balance = 80;
    let inf = enumerate_signed_network(&flipped).expect("F01 flipped returns Infeasible");
    assert_eq!(inf.status, SolveStatus::Infeasible);
    assert_eq!(inf.feasible_objective_cents, None);
    assert_eq!(inf.gap, None);
    assert!(inf.flows.is_empty());

    // Mutation B: negative mass (A->C = 90, B->C = -10) -> REF-117 exit 3.
    let mut neg_flows = BTreeMap::new();
    neg_flows.insert("A->C".to_string(), 90);
    neg_flows.insert("B->C".to_string(), -10);
    let err = check_signed_network_flows(&prob, &neg_flows).expect_err("negative mass refused");
    assert_eq!(err.code, FQUARRY_REF_117);
    assert_eq!(err.exit_code, FQUARRY_REF_117_EXIT);
}

#[test]
fn f02_ties_all_101_splits_tie_break_and_cap_refusal() {
    let prob = TransportOrderProblem {
        requested_dry_st: Some(100),
        outside_supply_dry_st: 0,
        arcs: vec![
            NetworkArc {
                id: "lane-2".to_string(),
                from: "S".to_string(),
                to: "D".to_string(),
                capacity: Some(100),
                unit_cost_cents: 500,
            },
            NetworkArc {
                id: "lane-1".to_string(),
                from: "S".to_string(),
                to: "D".to_string(),
                capacity: Some(100),
                unit_cost_cents: 500,
            },
        ],
    };
    let cert = enumerate_transport_order(&prob).expect("F02");
    assert_eq!(cert.status, SolveStatus::Optimal);
    assert_eq!(cert.feasible_objective_cents, Some(50_000));
    assert_eq!(cert.optimal_solution_count, 101);
    // Deterministic tie-break: lowest lane id (`lane-1`) takes 100, `lane-2` takes 0.
    assert_eq!(cert.flows["lane-1"], 100);
    assert_eq!(cert.flows["lane-2"], 0);

    // Verifier accepts ANY feasible split costing $500 (e.g. 37 / 63).
    let signed = SignedNetworkProblem {
        nodes: vec![
            NodeBalance {
                id: "S".to_string(),
                balance: 100,
            },
            NodeBalance {
                id: "D".to_string(),
                balance: -100,
            },
        ],
        arcs: prob.arcs.clone(),
    };
    let mut alt = BTreeMap::new();
    alt.insert("lane-1".to_string(), 37);
    alt.insert("lane-2".to_string(), 63);
    assert_eq!(
        check_signed_network_flows(&signed, &alt).expect("alt split"),
        50_000
    );

    // Split exceeding a lane cap (cap 60 on lane-1 with claimed 70/30) is refused REF-435 exit 8.
    let mut tight = signed;
    for arc in &mut tight.arcs {
        if arc.id == "lane-1" {
            arc.capacity = Some(60);
        }
    }
    let mut over = BTreeMap::new();
    over.insert("lane-1".to_string(), 70);
    over.insert("lane-2".to_string(), 30);
    let err = check_signed_network_flows(&tight, &over).expect_err("cap breach refused");
    assert_eq!(err.code, FQUARRY_REF_435);
    assert_eq!(err.exit_code, FQUARRY_REF_435_EXIT);
}

#[test]
fn f03_capacity_and_f04_coproducts_shared_fines_row() {
    let f03 = enumerate_transport_order(&TransportOrderProblem {
        requested_dry_st: Some(80),
        outside_supply_dry_st: 0,
        arcs: vec![
            NetworkArc {
                id: "A->C".to_string(),
                from: "A".to_string(),
                to: "C".to_string(),
                capacity: Some(50),
                unit_cost_cents: 2_000,
            },
            NetworkArc {
                id: "B->C".to_string(),
                from: "B".to_string(),
                to: "C".to_string(),
                capacity: Some(30),
                unit_cost_cents: 2_300,
            },
        ],
    })
    .expect("F03");
    assert_eq!(f03.feasible_objective_cents, Some(169_000));
    assert_eq!(f03.optimal_solution_count, 1);
    assert_eq!(f03.flows["A->C"], 50);
    assert_eq!(f03.flows["B->C"], 30);

    let spec = CoproductSpec {
        max_feed_dry_st: 10,
        coarse_yield_num: 3,
        coarse_yield_den: 5,
        fines_yield_num: 2,
        fines_yield_den: 5,
        fines_headroom_dry_st: 2,
    };
    let opt = enumerate_coproduct_supply(&spec).expect("F04");
    assert_eq!(opt.feed_dry_st, 5);
    assert_eq!(opt.coarse_dry_st, 3);
    assert_eq!(opt.fines_dry_st, 2);
    validate_coproduct_claim(&spec, 3).expect("valid coarse claim");
    let err = validate_coproduct_claim(&spec, 6).expect_err("naive 6 st coarse claim refused");
    assert_eq!(err.code, FQUARRY_REF_435);
    assert_eq!(err.exit_code, FQUARRY_REF_435_EXIT);
}

#[test]
fn f05_storage_event_order_headroom_and_negative_stock() {
    let bad = vec![
        StorageEvent {
            id: "w1".to_string(),
            kind: StorageEventKind::Arrival,
            dry_st: 4_000,
        },
        StorageEvent {
            id: "w2".to_string(),
            kind: StorageEventKind::Arrival,
            dry_st: 4_000,
        },
        StorageEvent {
            id: "r1".to_string(),
            kind: StorageEventKind::Reclaim,
            dry_st: 1_000,
        },
    ];
    let bad_trace = simulate_storage_schedule(0, 7_000, 0, &bad).expect("trace");
    assert_eq!(bad_trace.peak_dry_st, 8_000);
    assert_eq!(bad_trace.max_breach_dry_st, 1_000);
    assert_eq!(bad_trace.closing_dry_st, 7_000);
    assert!(bad_trace.event_balance_exact);

    let err = check_storage_event_schedule(0, 7_000, 0, &bad).expect_err("headroom breach");
    assert_eq!(err.code, FQUARRY_REF_434);
    assert_eq!(err.exit_code, FQUARRY_REF_434_EXIT);

    let good = vec![
        StorageEvent {
            id: "w1".to_string(),
            kind: StorageEventKind::Arrival,
            dry_st: 4_000,
        },
        StorageEvent {
            id: "r1".to_string(),
            kind: StorageEventKind::Reclaim,
            dry_st: 1_000,
        },
        StorageEvent {
            id: "w2".to_string(),
            kind: StorageEventKind::Arrival,
            dry_st: 4_000,
        },
    ];
    let ok_trace = check_storage_event_schedule(0, 7_000, 0, &good).expect("good order passes");
    assert_eq!(ok_trace.peak_dry_st, 7_000);
    assert_eq!(ok_trace.max_breach_dry_st, 0);
    assert_eq!(ok_trace.closing_dry_st, 7_000);
    assert!(ok_trace.event_balance_exact);

    // Over-reclaim drives negative bin -> FQUARRY-REF-117 exit 3.
    let neg_ev = vec![StorageEvent {
        id: "over".to_string(),
        kind: StorageEventKind::Reclaim,
        dry_st: 100,
    }];
    let neg_err = simulate_storage_schedule(0, 7_000, 0, &neg_ev).expect_err("negative bin");
    assert_eq!(neg_err.code, FQUARRY_REF_117);
    assert_eq!(neg_err.exit_code, FQUARRY_REF_117_EXIT);
}

#[test]
fn f06_batch_unit_train_gap_and_fractional_refusal() {
    let spec = BatchTrainSpec {
        requested_dry_st: 7_000,
        train_cars: 80,
        car_capacity_dry_st: 100,
        rail_unit_cost_cents: 3_040,
        truck_unit_cost_cents: 3_500,
        surplus_sink_dry_st: 0,
    };
    let cert = evaluate_batch_train_vs_truck(&spec).expect("F06");
    assert_eq!(cert.status, SolveStatus::DiscreteFeasibleGapWithheld);
    assert_eq!(cert.lower_bound_cents, Some(21_280_000));
    assert_eq!(cert.feasible_objective_cents, Some(24_500_000));
    assert_eq!(cert.discrete_gap_cents, Some(3_220_000));
    assert_eq!(cert.gap, Some(ExactGapRatio::new(23, 175).unwrap()));
    assert!(!cert.within_optimality_gap);
    assert_eq!(cert.flows["unit-train"], 0);
    assert_eq!(cert.flows["remote-truck"], 7_000);

    validate_batch_train_claim(&spec, 0, 7_000).expect("valid all-truck schedule");
    let frac_err =
        validate_batch_train_claim(&spec, 7_000, 0).expect_err("fractional 7/8 train refused");
    assert_eq!(frac_err.code, FQUARRY_REF_435);
    assert_eq!(frac_err.exit_code, FQUARRY_REF_435_EXIT);
}

#[test]
fn f07_shortage_demand_cell_balance_and_hidden_shortage_refusals() {
    let cert = enumerate_transport_order(&TransportOrderProblem {
        requested_dry_st: Some(80),
        outside_supply_dry_st: 0,
        arcs: vec![
            NetworkArc {
                id: "A->C".to_string(),
                from: "A".to_string(),
                to: "C".to_string(),
                capacity: Some(50),
                unit_cost_cents: 2_000,
            },
            NetworkArc {
                id: "B->C".to_string(),
                from: "B".to_string(),
                to: "C".to_string(),
                capacity: Some(20),
                unit_cost_cents: 2_300,
            },
        ],
    })
    .expect("F07");
    assert_eq!(cert.status, SolveStatus::OptimalWithShortage);
    assert_eq!(cert.feasible_objective_cents, Some(146_000));
    let bal = cert.demand_balance.expect("demand balance");
    assert_eq!(
        bal,
        DemandCellBalance {
            fulfilled: 70,
            outside: 0,
            shortage: 10,
            requested: 80,
        }
    );

    let err_fake_ful = validate_demand_cell_balance(
        &DemandCellBalance {
            fulfilled: 80,
            outside: 0,
            shortage: 0,
            requested: 80,
        },
        80,
        70,
        0,
    )
    .expect_err("fake fulfilled 80 refused");
    assert_eq!(err_fake_ful.code, FQUARRY_REF_435);
    assert_eq!(err_fake_ful.exit_code, FQUARRY_REF_435_EXIT);

    let err_drop_req = validate_demand_cell_balance(
        &DemandCellBalance {
            fulfilled: 70,
            outside: 0,
            shortage: 0,
            requested: 70,
        },
        80,
        70,
        0,
    )
    .expect_err("dropped requested 70 refused");
    assert_eq!(err_drop_req.code, FQUARRY_REF_435);
    assert_eq!(err_drop_req.exit_code, FQUARRY_REF_435_EXIT);
}

#[test]
fn f08_scales_exact_gap_boundary_and_one_dollar_floor() {
    let g_pass = compute_optimality_gap_usd(
        ExactGapRatio::from_int(1_000_000),
        ExactGapRatio::from_int(999_900),
    )
    .expect("1/10_000");
    assert_eq!(g_pass, ExactGapRatio::new(1, 10_000).unwrap());
    assert!(g_pass.is_within_optimality_bound().unwrap());

    let g_fail = compute_optimality_gap_usd(
        ExactGapRatio::from_int(1_000_000),
        ExactGapRatio::from_int(999_899),
    )
    .expect("101/1_000_000");
    assert_eq!(g_fail, ExactGapRatio::new(101, 1_000_000).unwrap());
    assert!(!g_fail.is_within_optimality_bound().unwrap());

    // $1 floor check: U = $0.169, L = $0.168 -> g = 0.001 / 1 = 1/1000 (not 1/169).
    let g_floor = compute_optimality_gap_usd(
        ExactGapRatio::new(169, 1_000).unwrap(),
        ExactGapRatio::new(168, 1_000).unwrap(),
    )
    .expect("$1 floor");
    assert_eq!(g_floor, ExactGapRatio::new(1, 1_000).unwrap());

    // Exact integer-cent gap matches USD gap identically.
    assert_eq!(
        compute_optimality_gap_cents(100_000_000, 99_990_000).expect("cent 1e-4"),
        g_pass
    );
    assert_eq!(
        compute_optimality_gap_cents(100_000_000, 99_989_900).expect("cent 101/1e6"),
        g_fail
    );

    // Zero denominator refused with FQUARRY-REF-104 exit 3.
    let zero_den = ExactGapRatio::new(1, 0).expect_err("zero den refused");
    assert_eq!(zero_den.code, FQUARRY_REF_104);
    assert_eq!(zero_den.exit_code, FQUARRY_REF_104_EXIT);
}

#[test]
fn f09_objective_invalid_800_bound_and_separate_800_schedule_verification() {
    let err = validate_objective_lower_bound(50_000, 80_000).expect_err("$800 bound > $500");
    assert_eq!(err.code, FQUARRY_REF_435);
    assert_eq!(err.exit_code, FQUARRY_REF_435_EXIT);

    let g_alt = validate_objective_lower_bound(80_000, 50_000).expect("$800 schedule vs $500 L");
    assert_eq!(g_alt, ExactGapRatio::new(3, 8).unwrap());
    assert!(!g_alt.is_within_optimality_bound().unwrap());
}

#[test]
fn f10_infeasible_routes_paper_cost_shortage_and_e557_adapter_guard() {
    assert_eq!(
        validate_edge_weight("A->C", &EdgeWeightInput::Valid(2_000)).unwrap(),
        2_000
    );
    for bad in [
        EdgeWeightInput::Missing,
        EdgeWeightInput::Negative(-1),
        EdgeWeightInput::Valid(-5),
        EdgeWeightInput::NonFinite("Infinity".to_string()),
    ] {
        let e = validate_edge_weight("A->C", &bad).expect_err("adapter rejects bad weight");
        assert_eq!(e.code, FQUARRY_REF_435);
        assert_eq!(e.exit_code, FQUARRY_REF_435_EXIT);
    }

    let prob = SignedNetworkProblem {
        nodes: vec![
            NodeBalance {
                id: "A".to_string(),
                balance: 80,
            },
            NodeBalance {
                id: "C".to_string(),
                balance: -80,
            },
        ],
        arcs: vec![NetworkArc {
            id: "A->C".to_string(),
            from: "A".to_string(),
            to: "C".to_string(),
            capacity: Some(50),
            unit_cost_cents: 2_000,
        }],
    };
    let mut paper = BTreeMap::new();
    paper.insert("A->C".to_string(), 80);
    let err = check_signed_network_flows(&prob, &paper).expect_err("paper $1,600 infeasible");
    assert_eq!(err.code, FQUARRY_REF_435);
    assert_eq!(err.exit_code, FQUARRY_REF_435_EXIT);
    assert!(err.detail.contains("A->C:release_cap=50"));
}

#[test]
fn f11_overflow_i128_recomputation_i64_refusal_and_wrapped_backend_rejection() {
    let unit_cost = 1i128 << 57;
    let exact = 80i128 * unit_cost;
    assert_eq!(exact, 11_529_215_046_068_469_760i128);
    assert!(exact > i128::from(i64::MAX));

    let arcs = vec![NetworkArc {
        id: "lane-overflow".to_string(),
        from: "S".to_string(),
        to: "D".to_string(),
        capacity: Some(80),
        unit_cost_cents: unit_cost,
    }];
    let mut flows = BTreeMap::new();
    flows.insert("lane-overflow".to_string(), 80);

    let i64_err = recompute_objective_i64_checked(&flows, &arcs).expect_err("i64 overflow");
    assert_eq!(i64_err.code, FQUARRY_REF_104);
    assert_eq!(i64_err.exit_code, FQUARRY_REF_104_EXIT);

    let wrapped = (80u64.wrapping_mul(1u64 << 57)) as i64;
    assert_eq!(wrapped, -6_917_529_027_641_081_856i64);
    let wrap_err = check_candidate_objective_against_i128(i128::from(wrapped), exact)
        .expect_err("wrapped i64 value rejected");
    assert_eq!(wrap_err.code, FQUARRY_REF_435);
    assert_eq!(wrap_err.exit_code, FQUARRY_REF_435_EXIT);
}

#[test]
fn f12_unbounded_missing_demand_refusal_and_negative_cycle() {
    let miss_err = enumerate_transport_order(&TransportOrderProblem {
        requested_dry_st: None,
        outside_supply_dry_st: 0,
        arcs: vec![],
    })
    .expect_err("missing demand bound refused before solving");
    assert_eq!(miss_err.code, FQUARRY_REF_455);
    assert_eq!(miss_err.exit_code, FQUARRY_REF_455_EXIT);

    let cyc_arcs = vec![
        NetworkArc {
            id: "X->Y".to_string(),
            from: "X".to_string(),
            to: "Y".to_string(),
            capacity: None,
            unit_cost_cents: -100,
        },
        NetworkArc {
            id: "Y->X".to_string(),
            from: "Y".to_string(),
            to: "X".to_string(),
            capacity: None,
            unit_cost_cents: 0,
        },
    ];
    let cycle = detect_uncapped_negative_cycle(&cyc_arcs).expect("negative cycle detected");
    assert_eq!(cycle, vec!["X->Y".to_string(), "Y->X".to_string()]);

    // Both solvers report the cycle without an objective, a bound or a gap: a gap of zero would claim an optimum.
    let network = enumerate_signed_network(&SignedNetworkProblem {
        nodes: ["X", "Y"]
            .map(|id| NodeBalance {
                id: id.to_string(),
                balance: 0,
            })
            .to_vec(),
        arcs: cyc_arcs.clone(),
    })
    .expect("a cycle is an answer");
    let order = enumerate_transport_order(&TransportOrderProblem {
        requested_dry_st: Some(1),
        outside_supply_dry_st: 0,
        arcs: cyc_arcs,
    })
    .expect("a cycle is an answer");
    for cert in [network, order] {
        assert_eq!(cert.status, SolveStatus::Unbounded);
        assert_eq!(cert.feasible_objective_cents, None);
        assert_eq!(cert.lower_bound_cents, None);
        assert_eq!(cert.gap, None);
        assert!(!cert.within_optimality_gap);
        assert!(cert.flows.is_empty());
    }
}

#[test]
fn rounding_adversary_and_bipartite_transport_exact_oracle() {
    let ra_spec = RoundingAdversarySpec {
        truck_slot_capacity_trucks: 1,
        truck_payload_dry_st: 24,
        p1_id: "P1".to_string(),
        p1_demand_dry_st: 12,
        p1_local_cost_cents: 2_000,
        p1_outside_cost_cents: 3_500,
        p2_id: "P2".to_string(),
        p2_demand_dry_st: 12,
        p2_local_cost_cents: 2_000,
        p2_outside_cost_cents: 3_000,
    };
    let cert = evaluate_rounding_adversary(&ra_spec).expect("RA");
    assert_eq!(cert.lower_bound_cents, Some(48_000));
    assert_eq!(cert.feasible_objective_cents, Some(60_000));
    assert_eq!(cert.discrete_gap_cents, Some(12_000));
    assert_eq!(cert.gap, Some(ExactGapRatio::new(1, 5).unwrap()));
    assert!(!cert.within_optimality_gap);

    let err = validate_rounding_adversary_claim(&ra_spec, 1, 1).expect_err("1+1=2 > 1 refused");
    assert_eq!(err.code, FQUARRY_REF_435);
    assert_eq!(err.exit_code, FQUARRY_REF_435_EXIT);

    // Cross-check bipartite transport solver on F03 instance.
    let bip = BipartiteTransportProblem {
        sources: vec![("A".to_string(), 50), ("B".to_string(), 30)],
        sinks: vec![("C".to_string(), 80)],
        arcs: vec![
            NetworkArc {
                id: "A->C".to_string(),
                from: "A".to_string(),
                to: "C".to_string(),
                capacity: Some(50),
                unit_cost_cents: 2_000,
            },
            NetworkArc {
                id: "B->C".to_string(),
                from: "B".to_string(),
                to: "C".to_string(),
                capacity: Some(30),
                unit_cost_cents: 2_300,
            },
        ],
    };
    let bip_cert = solve_bipartite_transport_exact(&bip).expect("bipartite F03");
    assert_eq!(bip_cert.feasible_objective_cents, Some(169_000));
    assert_eq!(bip_cert.flows["A->C"], 50);
    assert_eq!(bip_cert.flows["B->C"], 30);
}

#[test]
fn refusal_codes_and_exits_match_registries_refusals_toml() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read registries/refusals.toml");
    verify_refusal_codes_against_registry_toml(&raw).expect("all 6 refusal codes registered");

    let rev = LogiIntRefusal::reverse_custody_unresolved("reverse lot unaccepted");
    assert_eq!(rev.code, FQUARRY_REF_446);
    assert_eq!(rev.exit_code, FQUARRY_REF_446_EXIT);
    assert_eq!(
        validate_family_roster_completeness(&GATE_LOGI_02_STEP_IDS),
        Ok(())
    );
}

#[test]
fn verify_bundle_pass_and_four_mutated_bundle_controls_fail_exit_8() {
    assert_eq!(
        serde_json::to_string(&RegisteredEntryPoint::BuiltinGateLogi02V1).unwrap(),
        r#"{"kind":"builtin_gate_logi02_v1"}"#
    );
    let prod_sk = SigningKey::from_bytes(&[0x31u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x42u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let pinned_inputs = gate_logi_02_pinned_inputs();
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_LOGI_02_CUT.to_string(),
    ];
    let expected_outputs =
        rerun_gate_logi_02_v1(&pinned_inputs, &argv).expect("deterministic rerun");
    assert_eq!(expected_outputs.len(), 13);

    let all_steps: Vec<String> = GATE_LOGI_02_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .chain(std::iter::once("mutated-controls".to_string()))
        .collect();

    let roster = VerifierStepRoster {
        schema: "fquarry.step_roster.v1".to_string(),
        roster_id: GATE_LOGI_02_ROSTER_ID.to_string(),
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
        digest: blake3_wire_digest(b"rust-toolchain:stable:m0-logi02-unit"),
    };
    let manifest = CleanBuildManifest {
        source_tree: blake3_wire_digest(b"bd021-13-unit-clean-tree"),
        generated_sources: vec![],
        allowlisted_env: vec![("CARGO_TERM_COLOR".to_string(), "never".to_string())],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: blake3_wire_digest(b"Cargo.lock:m0"),
        feature_union: blake3_wire_digest(b"features:default"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "rch-worker-unit.local".to_string(),
            toolchain: toolchain.clone(),
            clean_input_manifest: None,
        },
    };
    let manifest_digest = blake3_wire_digest(&to_jcs_bytes(&manifest, VERIFY_BUDGET).unwrap());
    let runner_receipt = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "rch-worker-unit.local".to_string(),
        toolchain: toolchain.clone(),
        clean_input_manifest: Some(manifest_digest),
    };
    let runner_id_digest = runner_receipt.identity_digest().unwrap();

    let mut stage = StageRegistration {
        registered_stage: blake3_wire_digest(b"placeholder"),
        gate: GateId::new(GATE_LOGI_02_ID).unwrap(),
        scope: "bd-021.13-gate-logi-02-m0".to_string(),
        determinism_class: DeterminismClass::BitwisePortable,
        operating_characteristic: OperatingCharacteristic::Deterministic {
            expected_roster: roster_digest.clone(),
            mutated_controls: gate_logi_02_mutated_controls_digest(),
        },
        expected_roster: roster,
        expected_steps: all_steps
            .iter()
            .map(|s| ExpectedStep {
                step: s.clone(),
                expected_cut: GATE_LOGI_02_CUT.to_string(),
                expected_world: Some(WorldRef::Replay),
                expected_exit_code: None,
            })
            .collect(),
        terminal_position: ExactU128(all_steps.len() as u128),
        comparison_rule: ComparisonRule::ExactDigest,
        runner_digest: runner_id_digest,
        allowed_runner_kinds: vec![RunnerKind::RchWorker],
        allowed_runner_hosts: vec!["rch-worker-unit.local".to_string()],
        allowed_args: vec![
            TypedArgRule {
                flag: "--mode".to_string(),
                allowed_values: vec!["deterministic".to_string()],
            },
            TypedArgRule {
                flag: "--cut".to_string(),
                allowed_values: vec![GATE_LOGI_02_CUT.to_string()],
            },
        ],
        allowed_oracles: vec![OracleRef("exhaustive-integer-enumeration-std".to_string())],
        allowed_observations: vec![],
        registered_entrypoint: RegisteredEntryPoint::BuiltinGateLogi02V1,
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
        trust_root_id: "bd-021-13-unit-trust-root".to_string(),
        verifier_principal: PrincipalId::new("fquarry-verifier-logi02-unit").unwrap(),
        external_provenance: None,
        trusted_principals: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-producer-logi02-unit").unwrap(),
            key_id: "prod-1".to_string(),
            algorithm: "ed25519".to_string(),
            public_key_hex: prod_pk_hex,
        }],
        trusted_witness_keys: vec![TrustedPrincipalKey {
            principal: PrincipalId::new("fquarry-witness-logi02-unit").unwrap(),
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
    let run_id = "bd-021-13-unit-run".to_string();
    let genesis = compute_genesis_prev(&run_id, &roster_digest, VERIFY_BUDGET).unwrap();

    let build_bundle = |step_names: &[String],
                        outputs_override: Vec<fquarry_verify::gates::bundle::OutputDigest>|
     -> VerifyBundle {
        let mut prev = genesis.clone();
        let mut steps = Vec::with_capacity(step_names.len());
        let ov_by_name: BTreeMap<&str, _> = outputs_override
            .iter()
            .map(|o| (o.name.as_str(), o.digest.clone()))
            .collect();
        for (idx, s) in step_names.iter().enumerate() {
            let mut od = BTreeMap::new();
            if let Some(d) = ov_by_name.get(s.as_str()).or_else(|| out_by_name.get(s)) {
                od.insert(s.clone(), d.clone());
            }
            let mut detail = BTreeMap::new();
            detail.insert(
                "cut".to_string(),
                serde_json::Value::String(GATE_LOGI_02_CUT.to_string()),
            );
            let rec = VerifierStepRecord {
                run_id: run_id.clone(),
                step: s.clone(),
                world: WorldRef::Replay,
                command: format!("gate-logi-02 --step {s}"),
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
            witness_principal: PrincipalId::new("fquarry-witness-logi02-unit").unwrap(),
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
            gate: GateId::new(GATE_LOGI_02_ID).unwrap(),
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
            outputs: outputs_override,
            producer: PrincipalId::new("fquarry-producer-logi02-unit").unwrap(),
            independence: vec![
                IndependenceClaim::Custody {
                    principal: PrincipalId::new("fquarry-producer-logi02-unit").unwrap(),
                    storage: StorageRef("file:///spool/bd-021-13-unit.json".to_string()),
                },
                IndependenceClaim::Recomputation {
                    pinned_inputs: inputs_vec_digest.clone(),
                },
                IndependenceClaim::Implementation {
                    oracle: OracleRef("exhaustive-integer-enumeration-std".to_string()),
                    derivation: blake3_wire_digest(b"b4-sec3.1-sec6.8-exhaustive-int"),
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

    // Positive bundle passes with sealed GateVerdict::Pass & synthetic = true.
    let pos_bundle = build_bundle(&all_steps, expected_outputs.clone());
    let pos_report = verify_bundle(&trust_root, &pos_bundle, &ctx);
    assert!(
        pos_report.closes_gate(),
        "positive bundle must pass: {:?}",
        pos_report.verdict()
    );
    assert!(pos_report.synthetic());

    // Mutated control 1: drop one family (`f12-unbounded`) -> Fail (exit 8).
    let omitted: Vec<String> = all_steps
        .iter()
        .filter(|s| s.as_str() != "f12-unbounded")
        .cloned()
        .collect();
    let omit_rep = verify_bundle(
        &trust_root,
        &build_bundle(&omitted, expected_outputs.clone()),
        &ctx,
    );
    assert!(!omit_rep.closes_gate());
    assert!(matches!(
        omit_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Mutated control 2: alter F03 expected cost digest -> Fail (exit 8).
    let mut f03_altered = expected_outputs.clone();
    for o in &mut f03_altered {
        if o.name == "f03-capacity" {
            o.digest = blake3_wire_digest(b"f03-altered-expected-cost-169100c");
        }
    }
    let f03_rep = verify_bundle(&trust_root, &build_bundle(&all_steps, f03_altered), &ctx);
    assert!(!f03_rep.closes_gate());
    assert!(matches!(
        f03_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated control 3: F09 receipt presenting `$800` bound as valid -> Fail (exit 8).
    let mut f09_altered = expected_outputs.clone();
    for o in &mut f09_altered {
        if o.name == "f09-objective" {
            o.digest = blake3_wire_digest(b"f09-invalid-800-bound-claimed-valid");
        }
    }
    let f09_rep = verify_bundle(&trust_root, &build_bundle(&all_steps, f09_altered), &ctx);
    assert!(!f09_rep.closes_gate());
    assert!(matches!(
        f09_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::RerunOutputMismatch { .. },
            ..
        }
    ));

    // Mutated control 4: duplicate family step (`f01-signed-balances` twice) -> Fail (exit 8).
    let mut dup_steps = Vec::with_capacity(all_steps.len() + 1);
    dup_steps.push("f01-signed-balances".to_string());
    dup_steps.extend(all_steps.iter().cloned());
    let dup_rep = verify_bundle(
        &trust_root,
        &build_bundle(&dup_steps, expected_outputs.clone()),
        &ctx,
    );
    assert!(!dup_rep.closes_gate());
    assert!(matches!(
        dup_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // Mutated control 5: reordered family steps -> Fail (exit 8).
    let mut reord_steps = all_steps.clone();
    reord_steps.swap(1, 2);
    let reord_rep = verify_bundle(
        &trust_root,
        &build_bundle(&reord_steps, expected_outputs.clone()),
        &ctx,
    );
    assert!(!reord_rep.closes_gate());
    assert!(matches!(
        reord_rep.verdict(),
        GateVerdict::Fail {
            reason: VerifyFailure::StepCoverage { .. },
            ..
        }
    ));

    // CLI binary end-to-end check (`fquarry-verify bundle --trust <root> --json <bundle>`).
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
            to_jcs_bytes(&trust_root, VERIFY_BUDGET).expect("trust_root jcs"),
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
        assert_eq!(pos_env["data"]["gate"].as_str(), Some(GATE_LOGI_02_ID));
        assert!(
            pos_env["data"]["verdict"]["Pass"]["independent_rerun"]
                .as_str()
                .is_some_and(
                    |s| s.starts_with("rcpt:verify:") && s.len() == "rcpt:verify:".len() + 64
                ),
            "expected Pass receipt_id in CLI output: {pos_env}"
        );

        let mut f03_mut_out = expected_outputs.clone();
        for o in &mut f03_mut_out {
            if o.name == "f03-capacity" {
                o.digest = blake3_wire_digest(b"f03-altered-expected-cost-cli");
            }
        }
        let mut f09_mut_out = expected_outputs.clone();
        for o in &mut f09_mut_out {
            if o.name == "f09-objective" {
                o.digest = blake3_wire_digest(b"f09-invalid-800-bound-cli");
            }
        }
        let cli_mutants: Vec<(&str, VerifyBundle)> = vec![
            ("omit_f12", build_bundle(&omitted, expected_outputs.clone())),
            ("alter_f03_cost", build_bundle(&all_steps, f03_mut_out)),
            ("f09_800_bound", build_bundle(&all_steps, f09_mut_out)),
            (
                "duplicate_f01",
                build_bundle(&dup_steps, expected_outputs.clone()),
            ),
            ("reorder", build_bundle(&reord_steps, expected_outputs)),
        ];
        for (label, mb) in cli_mutants {
            let p = tmp.path().join(format!("mutated_{label}.json"));
            fs::write(&p, to_jcs_bytes(&mb, VERIFY_BUDGET).expect("mut jcs"))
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
                "mutated CLI bundle `{label}` must exit 8, got {:?}",
                out.status.code()
            );
        }
    }
}

#[test]
fn planted_negative_altered_refusal_code_or_exit_fails_every_family() {
    // Directly exercise `require_within_optimality_bound`.
    require_within_optimality_bound(ExactGapRatio::new(1, 10_000).unwrap())
        .expect("exact 1e-4 passes");
    let over_err = require_within_optimality_bound(ExactGapRatio::new(101, 1_000_000).unwrap())
        .expect_err("101/1e6 fails");
    assert_eq!(over_err.code, FQUARRY_REF_435);
    assert_eq!(over_err.exit_code, FQUARRY_REF_435_EXIT);

    // Every single pinned fixture (F01..F12 + rounding adversary) must refuse when its
    // expected refusal_code is mutated to FQUARRY-REF-999 or its expected refusal_exit
    // is mutated, both at the struct level and from raw tampered TOML bytes.
    for &(step_id, raw) in PINNED_GATE_LOGI_02_FIXTURES
        .iter()
        .chain(std::iter::once(&PINNED_ROUNDING_ADVERSARY_FIXTURE))
    {
        let fix = parse_fixture_toml(raw).expect("parse baseline");
        let original_code = fix.expected_refusal_code.clone();

        // 1. Mutated TOML bytes: replace `[expected]` refusal_code with FQUARRY-REF-999.
        let tampered_raw = raw.replacen(
            &format!("\nrefusal_code = \"{original_code}\""),
            "\nrefusal_code = \"FQUARRY-REF-999\"",
            1,
        );
        assert_ne!(
            tampered_raw, raw,
            "fixture `{step_id}` must contain refusal_code line"
        );
        let tampered_fix = parse_fixture_toml(&tampered_raw).expect("parse tampered TOML");
        let code_err = run_case(&tampered_fix, GATE_LOGI_02_CUT).expect_err(&format!(
            "fixture `{step_id}` with refusal_code=FQUARRY-REF-999 MUST fail"
        ));
        assert_eq!(code_err.code, FQUARRY_REF_435);
        assert_eq!(code_err.exit_code, FQUARRY_REF_435_EXIT);
        assert!(
            code_err.detail.contains("refusal_code mismatch"),
            "unexpected error detail for `{step_id}`: {}",
            code_err.detail
        );

        // 2. Mutated refusal_exit: bump exit code by 1 -> must fail refusal_exit check.
        let mut bad_exit_fix = fix.clone();
        bad_exit_fix.expected_refusal_exit = fix.expected_refusal_exit.wrapping_add(1);
        let exit_err = run_case(&bad_exit_fix, GATE_LOGI_02_CUT).expect_err(&format!(
            "fixture `{step_id}` with altered refusal_exit MUST fail"
        ));
        assert_eq!(exit_err.code, FQUARRY_REF_435);
        assert_eq!(exit_err.exit_code, FQUARRY_REF_435_EXIT);
        assert!(
            exit_err.detail.contains("refusal_exit mismatch"),
            "unexpected exit error detail for `{step_id}`: {}",
            exit_err.detail
        );

        // 3. Mutated expected_upper_bound_cents on numeric families -> must fail.
        if let Some(ub) = fix.expected_upper_bound_cents {
            let mut bad_ub_fix = fix;
            bad_ub_fix.expected_upper_bound_cents = Some(ub + 1);
            let ub_err = run_case(&bad_ub_fix, GATE_LOGI_02_CUT).expect_err(&format!(
                "fixture `{step_id}` with altered expected_upper_bound_cents MUST fail"
            ));
            assert_eq!(ub_err.code, FQUARRY_REF_435);
            assert_eq!(ub_err.exit_code, FQUARRY_REF_435_EXIT);
        }
    }

    // Tampered pinned fixture digest (e.g., altered refusal_code on disk) must fail the
    // registered `rerun_gate_logi_02_v1` entry point.
    let mut tampered_inputs = gate_logi_02_pinned_inputs();
    let f03_tampered_raw = PINNED_GATE_LOGI_02_FIXTURES[2].1.replacen(
        "refusal_code = \"FQUARRY-REF-435\"",
        "refusal_code = \"FQUARRY-REF-999\"",
        1,
    );
    tampered_inputs[2].digest = blake3_wire_digest(f03_tampered_raw.as_bytes());
    let argv = vec![
        "--mode".to_string(),
        "deterministic".to_string(),
        "--cut".to_string(),
        GATE_LOGI_02_CUT.to_string(),
    ];
    assert!(matches!(
        rerun_gate_logi_02_v1(&tampered_inputs, &argv),
        Err(VerifyFailure::RerunOutputMismatch { ref output_name, .. }) if output_name == "f03-capacity"
    ));
}
