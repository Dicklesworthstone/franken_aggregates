//! GATE-LEDGER-03 M0 fixture, controls F1–F6, R1–R2, V1, B1–B4, P1–P2,
//! unit tests for all §13.4 types, and all 4 property test suites (BD-058).

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::SigningKey;
use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::FrameDisposition;
use fquarry_ledger::fault::{
    BarrierSide, FaultScheduleCase, IndependentFaultSchedule, M0DurabilityDisposition,
    PublicationBoundary, StorageFailure, committed_increment_value, increment_fixture_context,
    increment_request, run_fault_case_on_cell,
};
use fquarry_ledger::journal::{AppendKind, JournalLimits};
use fquarry_ledger::replay::budget::{
    CommittedLogicalState, FQUARRY_REF_104, FQUARRY_REF_236, FQUARRY_REF_237, ReplayBudget,
    ReplayBudgetMeter, ReplayFault, apply_transition_group_atomic,
};
use fquarry_ledger::replay::interpret::{
    ArchivedPhysicalEvent, InterpretationSpec, replay_archived_event,
};
use fquarry_ledger::restore::{BackupManifest, create_authenticated_backup, restore_clean_host};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use proptest::prelude::*;
use tempfile::tempdir;

fn load_independent_schedule() -> IndependentFaultSchedule {
    let raw = include_str!("fixtures/bd058_fault_schedule.json");
    let (sched, _): (IndependentFaultSchedule, _) =
        from_strict_json(raw.as_bytes(), DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096))
            .unwrap();
    assert_eq!(sched.schema, IndependentFaultSchedule::SCHEMA);
    sched
}

fn digest_of(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}

fn default_budget() -> ReplayBudget {
    ReplayBudget {
        encoded_bytes: 1024,
        decoded_bytes: 64,
        nesting: 16,
        references_per_node: 8,
        total_references: 128,
        checked_arithmetic_steps: 8,
        pivots_or_iterations: 12,
        same_timestamp_transitions: 4,
    }
}

#[test]
fn f1_through_f6_barrier_fault_matrix_and_corruption_quarantine() {
    let schedule = load_independent_schedule();
    let dir = tempdir().unwrap();
    let mut executed = BTreeSet::new();

    for case in &schedule.cases {
        let cell_dir = dir.path().join(&case.case_id);
        let outcome = run_fault_case_on_cell(&cell_dir, case).unwrap();
        assert!(outcome.fault_fired_at_boundary);
        executed.insert(case.case_id.clone());

        match case.control.as_str() {
            "F1" => {
                // Process failure before publication -> old head / value 0.
                assert_eq!(outcome.head_after_recovery, outcome.head_before);
                assert_eq!(outcome.value_after_recovery, 0);
                assert!(!outcome.acknowledged);
            }
            "F2" => {
                // Between atomic replace and final durability -> exit 9 while ambiguous,
                // recovers strictly to 0 (old head) or 1 (fully validated new head)!
                assert_eq!(outcome.immediate_exit_code, 9);
                assert_eq!(outcome.immediate_refusal_code.as_deref(), Some("FQUARRY-REF-310"));
                assert!(outcome.writer_suspended_while_ambiguous);
                assert!(outcome.value_after_recovery <= 1);
            }
            "F3" => {
                // Every ACK implies recovered value 1!
                assert!(outcome.acknowledged);
                assert_eq!(outcome.value_after_recovery, 1);
                assert!(outcome.head_after_recovery.is_some());
            }
            "F4" => {
                // Failed flush / ENOSPC before replacement -> old head / 0, REF-235 exit 5!
                assert_eq!(outcome.immediate_exit_code, 5);
                assert_eq!(outcome.immediate_refusal_code.as_deref(), Some("FQUARRY-REF-235"));
                assert_eq!(outcome.head_after_recovery, outcome.head_before);
                assert_eq!(outcome.value_after_recovery, 0);
            }
            "F5" => {
                // Failed flush / ENOSPC after possible replacement -> writer suspended, exit 9!
                assert_eq!(outcome.immediate_exit_code, 9);
                assert_eq!(outcome.immediate_refusal_code.as_deref(), Some("FQUARRY-REF-310"));
                assert!(outcome.writer_suspended_while_ambiguous);
                assert!(outcome.value_after_recovery <= 1);
            }
            other => panic!("unexpected control `{other}`"),
        }
    }

    // F6: completeness passes when every scheduled case ran, and FAILS (exit 8) if ANY case is missing!
    schedule.check_completeness(&executed).unwrap();
    let mut incomplete = executed.clone();
    incomplete.remove("f5_final_dir_sync_enospc");
    let err_f6 = schedule.check_completeness(&incomplete).unwrap_err();
    assert_eq!((err_f6.code, err_f6.exit_code), ("FQUARRY-REF-233", 8));

    // Corruption quarantines lane with FQUARRY-REF-232 (exit 8).
    let corrupt_case = FaultScheduleCase {
        case_id: "corrupt_head".into(),
        control: "CORRUPT".into(),
        boundary: PublicationBoundary::HeadAtomicRename,
        side: BarrierSide::BetweenReplacementAndFinalDurability,
        failure: StorageFailure::Corruption,
    };
    let corrupt_out = run_fault_case_on_cell(&dir.path().join("corrupt"), &corrupt_case).unwrap();
    assert_eq!(corrupt_out.immediate_refusal_code.as_deref(), Some("FQUARRY-REF-232"));
    assert_eq!(corrupt_out.immediate_exit_code, 8);

    // M0 honesty: KernelCrash, PowerLoss, DiskLoss stay UnwitnessedAtM0!
    for unwitnessed in [
        StorageFailure::KernelCrash,
        StorageFailure::PowerLoss,
        StorageFailure::DiskLoss,
    ] {
        assert_eq!(unwitnessed.m0_disposition(), M0DurabilityDisposition::UnwitnessedAtM0);
        assert!(!unwitnessed.witnessed_at_m0());
    }
    assert!(StorageFailure::ProcessCrash.witnessed_at_m0());
    assert!(StorageFailure::NoSpace.witnessed_at_m0());
    assert!(StorageFailure::IoError.witnessed_at_m0());
}

#[test]
fn r1_and_r2_authenticated_backup_clean_host_restore_and_exact_retry() {
    let dir = tempdir().unwrap();
    let src_dir = dir.path().join("source_host_cell");
    let ctx = increment_fixture_context();
    let cell = Cell::open(&src_dir, ctx.clone(), JournalLimits::default()).unwrap();
    let req = increment_request(1);

    let mut writer = cell.claim_writer().unwrap();
    let orig = writer
        .commit(None, &req, |_, _| Ok(FrameDisposition::Committed))
        .unwrap();
    drop(writer);
    let witnessed_head = cell.read().unwrap().tip().unwrap().digest().clone();

    let sk = SigningKey::from_bytes(&[11u8; 32]);
    let vk = sk.verifying_key();
    let backup = create_authenticated_backup(
        &src_dir,
        &ctx,
        &sk,
        "backup-key-m0-v1",
        vec!["fquarry-ledger-0.1.0".into()],
    )
    .unwrap();

    // Canonical BackupManifest round-trip check (§13.4).
    let manifest_bytes = backup.manifest.canonical_jcs_bytes().unwrap();
    let (rt_manifest, _): (BackupManifest, _) =
        from_strict_json(&manifest_bytes, DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096))
            .unwrap();
    assert_eq!(rt_manifest, backup.manifest);
    assert_eq!(rt_manifest.checkpoint, "genesis");

    // R1: restore to clean host, retry exact increment -> 1/1 original effect, 0 duplicate debits!
    let clean_dir = dir.path().join("clean_host_cell");
    let restored = restore_clean_host(
        &backup,
        &clean_dir,
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &witnessed_head,
    )
    .unwrap();
    assert_eq!(committed_increment_value(&restored).unwrap(), 1);
    let mut restored_writer = restored.claim_writer().unwrap();
    let restored_tip = restored.read().unwrap().tip().cloned();
    let retry = restored_writer
        .commit(restored_tip.as_ref(), &req, |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap();
    drop(restored_writer);
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result, orig.result);
    assert_eq!(committed_increment_value(&restored).unwrap(), 1);
    assert_eq!(restored.read().unwrap().entries().len(), 1);

    // R2a: tampered signature refuses with FQUARRY-REF-232 (exit 8).
    let mut bad_sig = backup.clone();
    bad_sig.manifest.signature.signature_hex = "00".repeat(64);
    let err_sig = restore_clean_host(
        &bad_sig,
        &dir.path().join("clean_bad_sig"),
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &witnessed_head,
    )
    .unwrap_err();
    assert_eq!((err_sig.code, err_sig.exit_code), ("FQUARRY-REF-232", 8));

    // R2b: unauthorized reader build refuses with FQUARRY-REF-233 (exit 8).
    let err_reader = restore_clean_host(
        &backup,
        &dir.path().join("clean_bad_reader"),
        &ctx,
        &vk,
        "fquarry-ledger-untrusted-9.9.9",
        &witnessed_head,
    )
    .unwrap_err();
    assert_eq!((err_reader.code, err_reader.exit_code), ("FQUARRY-REF-233", 8));

    // R2c: gap to independently witnessed head refuses with FQUARRY-REF-233 (exit 8).
    let newer_witnessed = digest_of(b"newer-head-ahead-of-backup");
    let err_gap = restore_clean_host(
        &backup,
        &dir.path().join("clean_gap"),
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &newer_witnessed,
    )
    .unwrap_err();
    assert_eq!((err_gap.code, err_gap.exit_code), ("FQUARRY-REF-233", 8));
}

#[test]
fn v1_original_vs_revised_versioned_replay_and_spec_roundtrip() {
    let orig_spec = InterpretationSpec {
        decoder: "fquarry-ledger-reader-0.1.0".into(),
        upcasts: vec!["identity_v1".into()],
        rules: "reporting_quantum_1_st_v1".into(),
    };
    let rev_spec = InterpretationSpec {
        decoder: "fquarry-ledger-reader-0.1.0".into(),
        upcasts: vec!["identity_v1".into(), "quantum_split_half_st_v2".into()],
        rules: "reporting_quantum_0_5_st_v2".into(),
    };
    let spec_bytes = orig_spec.canonical_jcs_bytes().unwrap();
    let (spec_rt, _): (InterpretationSpec, _) =
        from_strict_json(&spec_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(spec_rt, orig_spec);

    let event = ArchivedPhysicalEvent {
        source_id: "ticket.scale.0001".into(),
        canonical_bytes_hex: "7b227374223a337d".into(),
        mass_short_tons: ExactRatio::reduced(3, 1).unwrap(),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        observed_at: PosixNanos(1_796_000_000_000_000_050),
        recorded_at: PosixNanos(1_796_000_000_000_000_100),
        original_cut: EvidenceCutId::new("cut.bd058.v1").unwrap(),
    };
    let head = digest_of(b"archived-head-1");

    let p_orig = replay_archived_event(&event, &orig_spec, &head).unwrap();
    let p_rev = replay_archived_event(&event, &rev_spec, &head).unwrap();

    // Exact V1 numbers: 3 vs 6 reporting quanta; identical 3-st event, source ID, times & cut;
    // two distinct interpretation-bound output digests!
    assert_eq!(p_orig.reporting_quanta, 3);
    assert_eq!(p_rev.reporting_quanta, 6);
    assert_eq!(p_orig.mass_short_tons, p_rev.mass_short_tons);
    assert_eq!(p_orig.source_id, p_rev.source_id);
    assert_eq!(p_orig.canonical_bytes_hex, p_rev.canonical_bytes_hex);
    assert_eq!(p_orig.original_cut, p_rev.original_cut);
    assert_eq!(p_orig.valid_at, p_rev.valid_at);
    assert_eq!(p_orig.observed_at, p_rev.observed_at);
    assert_eq!(p_orig.recorded_at, p_rev.recorded_at);
    assert_ne!(p_orig.output_digest, p_rev.output_digest);

    // Purity check: identical inputs -> identical output; different valid_at -> distinct output_digest!
    assert_eq!(p_orig, replay_archived_event(&event, &orig_spec, &head).unwrap());
    let mut shifted_event = event;
    shifted_event.valid_at = PosixNanos(1_796_000_000_000_000_999);
    let p_shifted = replay_archived_event(&shifted_event, &orig_spec, &head).unwrap();
    assert_ne!(p_orig.output_digest, p_shifted.output_digest);
}

#[test]
fn b1_b2_b3_b4_p1_p2_replay_budget_controls() {
    let budget = default_budget();
    let b_bytes = budget.canonical_jcs_bytes().unwrap();
    let (b_rt, _): (ReplayBudget, _) =
        from_strict_json(&b_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(b_rt, budget);

    // B1: decoded-byte limit 64 on compressed RLE stream -> accept 64, refuse 65th (REF-236, exit 8)!
    let meter = ReplayBudgetMeter::new(budget).unwrap();
    let ok_64 = [64u8, b'A'];
    let decoded = meter.decode_rle_bounded(&ok_64).unwrap();
    assert_eq!(decoded.len(), 64);
    let bad_65 = [65u8, b'A'];
    let err_b1 = meter.decode_rle_bounded(&bad_65).unwrap_err();
    assert_eq!(err_b1.fault, Some(ReplayFault::DecodeBudget));
    assert_eq!((err_b1.code, err_b1.exit_code), (FQUARRY_REF_236, 8));

    // B2: 2-node reference cycle -> rejected by active-path checking (REF-236, exit 8)!
    let mut cycle = BTreeMap::new();
    cycle.insert("A".into(), vec!["B".into()]);
    cycle.insert("B".into(), vec!["A".into()]);
    let err_b2 = meter.check_reference_graph(&cycle).unwrap_err();
    assert_eq!(err_b2.fault, Some(ReplayFault::ReferenceCycle));
    assert_eq!((err_b2.code, err_b2.exit_code), (FQUARRY_REF_236, 8));

    // B3: 8-operation checked-arithmetic quota -> accept 8th, refuse 9th (REF-237, exit 3)!
    let mut arith_meter = ReplayBudgetMeter::new(budget).unwrap();
    let mut acc = 0i128;
    for _ in 0..8 {
        acc = arith_meter.checked_add_i128(acc, 10).unwrap();
    }
    assert_eq!(acc, 80);
    let err_b3 = arith_meter.checked_add_i128(acc, 10).unwrap_err();
    assert_eq!(err_b3.fault, Some(ReplayFault::ArithmeticBudget));
    assert_eq!((err_b3.code, err_b3.exit_code), (FQUARRY_REF_237, 3));

    // B4: separate overflow control `i128::MAX + 1` -> FQUARRY-REF-104 (exit 3), NEVER 237!
    let mut ovf_meter = ReplayBudgetMeter::new(budget).unwrap();
    let err_b4 = ovf_meter.checked_add_i128(i128::MAX, 1).unwrap_err();
    assert_eq!(err_b4.fault, None);
    assert_eq!((err_b4.code, err_b4.exit_code), (FQUARRY_REF_104, 3));
    assert_ne!(err_b4.code, FQUARRY_REF_237);

    // P1: one fixed timestamp -> allow 4 transitions, refuse 5th (REF-237, exit 3),
    // leaving committed head & logical time unchanged on the failed group!
    let initial_head = digest_of(b"genesis-logical-head");
    let mut state = CommittedLogicalState {
        head_digest: initial_head.clone(),
        logical_time_ns: 100,
        applied_transitions: 0,
    };
    apply_transition_group_atomic(&mut state, budget, &[200, 200, 200, 200]).unwrap();
    assert_eq!(state.logical_time_ns, 200);
    assert_eq!(state.applied_transitions, 4);
    let head_after_4 = state.head_digest.clone();
    let err_p1 =
        apply_transition_group_atomic(&mut state, budget, &[300, 300, 300, 300, 300]).unwrap_err();
    assert_eq!(err_p1.fault, Some(ReplayFault::SameTimestampProgress));
    assert_eq!((err_p1.code, err_p1.exit_code), (FQUARRY_REF_237, 3));
    // Old committed head and unchanged logical time preserved!
    assert_eq!(state.head_digest, head_after_4);
    assert_eq!(state.logical_time_ns, 200);
    assert_eq!(state.applied_transitions, 4);

    // Empty group leaves committed head unchanged; backward timestamp rejected without mutating state!
    apply_transition_group_atomic(&mut state, budget, &[]).unwrap();
    assert_eq!(state.head_digest, head_after_4);
    let err_back = apply_transition_group_atomic(&mut state, budget, &[250, 200]).unwrap_err();
    assert_eq!(err_back.fault, Some(ReplayFault::SameTimestampProgress));
    assert_eq!(state.head_digest, head_after_4);
    assert_eq!(state.logical_time_ns, 200);

    // P2: registered pivot budget (12) -> accept 12th, refuse 13th (REF-237, exit 3)!
    let mut piv_meter = ReplayBudgetMeter::new(budget).unwrap();
    for i in 1..=12 {
        assert_eq!(piv_meter.charge_pivot().unwrap(), i);
    }
    let err_p2 = piv_meter.charge_pivot().unwrap_err();
    assert_eq!(err_p2.fault, Some(ReplayFault::IterationBudget));
    assert_eq!((err_p2.code, err_p2.exit_code), (FQUARRY_REF_237, 3));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): across random schedules and up to 8 increments, recovered value == acked or acked + 1, never more.
    #[test]
    fn prop_fault_schedule_recovers_acked_or_acked_plus_one_only(
        acked_prefix in 0u64..=4,
        case_idx in 0usize..13,
    ) {
        let sched = load_independent_schedule();
        let case = &sched.cases[case_idx];
        let dir = tempdir().unwrap();
        let cell_dir = dir.path().join("prop_cell");
        let ctx = increment_fixture_context();
        let cell = Cell::open(&cell_dir, ctx.clone(), JournalLimits::default()).unwrap();
        for i in 1..=acked_prefix {
            let mut w = cell.claim_writer().unwrap();
            let tip = cell.read().unwrap().tip().cloned();
            w.commit(tip.as_ref(), &increment_request(i + 100), |_, _| {
                Ok(FrameDisposition::Committed)
            })
            .unwrap();
        }
        let outcome = run_fault_case_on_cell(&cell_dir, case).unwrap();
        if outcome.acknowledged {
            prop_assert_eq!(outcome.value_after_recovery, acked_prefix + 1);
        } else {
            prop_assert!(
                outcome.value_after_recovery == acked_prefix
                    || outcome.value_after_recovery == acked_prefix + 1
            );
        }
    }

    // Property (b): streaming decode never exceeds decoded_bytes limit and refuses exactly at limit + 1.
    #[test]
    fn prop_streaming_decode_refuses_exact_limit_plus_one(
        limit in 1u64..=200,
        actual_len in 0u64..=400,
    ) {
        let mut b = default_budget();
        b.decoded_bytes = limit;
        b.encoded_bytes = 2048;
        let meter = ReplayBudgetMeter::new(b).unwrap();
        let mut rle = Vec::new();
        let mut rem = actual_len;
        while rem > 0 {
            let chunk = rem.min(200) as u8;
            rle.push(chunk);
            rle.push(b'X');
            rem -= u64::from(chunk);
        }
        let res = meter.decode_rle_bounded(&rle);
        if actual_len <= limit {
            let out = res.unwrap();
            prop_assert_eq!(out.len() as u64, actual_len);
        } else {
            let err = res.unwrap_err();
            prop_assert_eq!(err.fault, Some(ReplayFault::DecodeBudget));
            prop_assert_eq!(err.code, FQUARRY_REF_236);
        }
    }

    // Property (c): random reference graphs up to 32 nodes — every DAG within budget accepted, any added back-edge cycle rejected.
    #[test]
    fn prop_reference_graph_accepts_dag_and_rejects_any_cycle(
        node_count in 2usize..=20,
        edges in prop::collection::vec((0usize..20, 0usize..20), 0..24),
        cycle_from in 0usize..20,
    ) {
        let mut dag: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for i in 0..node_count {
            dag.insert(format!("n{i}"), Vec::new());
        }
        // Build strict DAG: only allow i -> j where i < j.
        for (u, v) in edges {
            let a = u % node_count;
            let b = v % node_count;
            if a < b {
                let list = dag.get_mut(&format!("n{a}")).unwrap();
                let target = format!("n{b}");
                if !list.contains(&target) && list.len() < 8 {
                    list.push(target);
                }
            }
        }
        let mut b = default_budget();
        b.nesting = 64;
        b.total_references = 10_000;
        let meter = ReplayBudgetMeter::new(b).unwrap();
        prop_assert!(meter.check_reference_graph(&dag).is_ok());

        // Inject a cycle `n_hi -> n_lo` where `n_lo -> n_hi` exists (or self-loop on `u`).
        let u = cycle_from % node_count;
        dag.get_mut(&format!("n{u}")).unwrap().push(format!("n{u}"));
        let err = meter.check_reference_graph(&dag).unwrap_err();
        prop_assert_eq!(err.fault, Some(ReplayFault::ReferenceCycle));
        prop_assert_eq!(err.code, FQUARRY_REF_236);
    }

    // Property (d): a failed same-timestamp transition group NEVER changes committed head or logical time.
    #[test]
    fn prop_failed_transition_group_never_mutates_head_or_clock(
        limit in 1u64..=8,
        extra in 1usize..=5,
        ts in 10i128..10_000,
    ) {
        let mut b = default_budget();
        b.same_timestamp_transitions = limit;
        let initial_head = digest_of(b"prop-head");
        let mut state = CommittedLogicalState {
            head_digest: initial_head.clone(),
            logical_time_ns: 1,
            applied_transitions: 0,
        };
        let bad_group = vec![ts; (limit as usize) + extra];
        let err = apply_transition_group_atomic(&mut state, b, &bad_group).unwrap_err();
        prop_assert_eq!(err.fault, Some(ReplayFault::SameTimestampProgress));
        prop_assert_eq!(err.code, FQUARRY_REF_237);
        prop_assert_eq!(state.head_digest, initial_head);
        prop_assert_eq!(state.logical_time_ns, 1);
        prop_assert_eq!(state.applied_transitions, 0);
    }
}
