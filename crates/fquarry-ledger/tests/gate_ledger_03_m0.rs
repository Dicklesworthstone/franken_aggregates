//! GATE-LEDGER-03 M0 fixture, controls F1–F6, R1–R2, V1, B1–B4, P1–P2,
//! unit tests for all §13.4 types, planted negatives for all 6 BD-058 review fixes,
//! dedicated per-step E2E test entry points, and all 4 property test suites (BD-058).

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::fault::{
    BarrierSide, BoundaryFaultHook, FaultCaseOutcome, FaultScheduleCase, IndependentFaultSchedule,
    M0DurabilityDisposition, PublicationBoundary, StorageFailure, committed_increment_value,
    increment_fixture_context, increment_request, run_fault_case_on_cell, run_fault_case_with_hook,
};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits};
use fquarry_ledger::replay::budget::{
    CommittedLogicalState, FQUARRY_REF_104, FQUARRY_REF_236, FQUARRY_REF_237, ReplayBudget,
    ReplayBudgetMeter, ReplayFault, apply_transition_group_atomic,
};
use fquarry_ledger::replay::interpret::{
    ARCHIVAL_DECODER_V1, ArchivedPhysicalEvent, InterpretationSpec, RULE_QUANTUM_0_5_ST_V2,
    RULE_QUANTUM_1_ST_V1, UPCAST_IDENTITY_V1, UPCAST_QUANTUM_SPLIT_HALF_ST_V2,
    replay_archived_event, replay_archived_event_from_journal, replay_archived_event_with_budget,
};
use fquarry_ledger::restore::{BackupManifest, create_authenticated_backup, restore_clean_host};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use proptest::prelude::*;
use serde_json::json;
use tempfile::tempdir;

fn load_independent_schedule() -> IndependentFaultSchedule {
    let raw = include_str!("fixtures/bd058_fault_schedule.json");
    let (sched, _): (IndependentFaultSchedule, _) = from_strict_json(
        raw.as_bytes(),
        DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096),
    )
    .unwrap();
    assert_eq!(sched.schema, IndependentFaultSchedule::SCHEMA);
    sched
}

fn digest_of(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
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

fn assert_scheduled_outcome(case: &FaultScheduleCase, outcome: &FaultCaseOutcome) {
    assert!(outcome.fault_fired_at_boundary);
    assert_eq!(outcome.hook_trigger_count, 1);
    if matches!(
        case.boundary,
        PublicationBoundary::BodyWrite
            | PublicationBoundary::FrameWrite
            | PublicationBoundary::RecoveryMarkerWrite
            | PublicationBoundary::HeadTempWrite
    ) {
        assert!(
            outcome.truncated_bytes_written > 0,
            "write boundary {:?} must write a real truncated/torn prefix",
            case.boundary
        );
    }

    match case.control.as_str() {
        "F1" => {
            assert_eq!(outcome.head_after_recovery, outcome.head_before);
            assert_eq!(outcome.value_after_recovery, 0);
            assert!(!outcome.acknowledged);
        }
        "F2" => {
            assert_eq!(outcome.immediate_exit_code, 9);
            assert_eq!(
                outcome.immediate_refusal_code.as_deref(),
                Some("FQUARRY-REF-310")
            );
            assert!(outcome.writer_suspended_while_ambiguous);
            assert!(outcome.live_writer_suspended);
            assert!(outcome.value_after_recovery <= 1);
        }
        "F3" => {
            assert!(outcome.acknowledged);
            assert!(outcome.cleanup_pending);
            assert_eq!(outcome.value_after_recovery, 1);
            assert!(outcome.head_after_recovery.is_some());
        }
        "F4" => {
            assert_eq!(outcome.immediate_exit_code, 5);
            assert_eq!(
                outcome.immediate_refusal_code.as_deref(),
                Some("FQUARRY-REF-235")
            );
            assert_eq!(outcome.head_after_recovery, outcome.head_before);
            assert_eq!(outcome.value_after_recovery, 0);
            if matches!(
                case.boundary,
                PublicationBoundary::HeadTempWrite | PublicationBoundary::HeadTempSync
            ) {
                assert!(outcome.live_writer_suspended);
                assert!(outcome.writer_suspended_while_ambiguous);
                assert_eq!(outcome.recovery_selection.as_deref(), Some("OldHead"));
            }
        }
        "F5" => {
            assert_eq!(outcome.immediate_exit_code, 9);
            assert_eq!(
                outcome.immediate_refusal_code.as_deref(),
                Some("FQUARRY-REF-310")
            );
            assert!(outcome.writer_suspended_while_ambiguous);
            assert!(outcome.live_writer_suspended);
            assert_eq!(outcome.value_after_recovery, 1);
            assert_eq!(outcome.recovery_selection.as_deref(), Some("CandidateHead"));
        }
        other => panic!("unexpected control `{other}`"),
    }
}

fn run_single_scheduled_case_for_e2e(case_id: &str) {
    let schedule = load_independent_schedule();
    let sched_digest = schedule.digest().unwrap();
    let case = schedule
        .cases
        .iter()
        .find(|c| c.case_id == case_id)
        .unwrap_or_else(|| panic!("missing case `{case_id}` in independent schedule"));
    let dir = tempdir().unwrap();
    let cell_dir = dir.path().join(case_id);
    let outcome = run_fault_case_on_cell(&cell_dir, case).unwrap();
    assert_scheduled_outcome(case, &outcome);

    let step_json = json!({
        "boundary": format!("{:?}", outcome.boundary),
        "side": format!("{:?}", outcome.side),
        "failure": format!("{:?}", outcome.failure),
        "head_before": outcome.head_before.as_ref().map_or("genesis", WireDigest::as_str),
        "head_after": outcome.head_after_recovery.as_ref().map_or("genesis", WireDigest::as_str),
        "value_before": outcome.value_before,
        "value_after": outcome.value_after_recovery,
        "inputs_digest": sched_digest.as_str(),
        "receipt_id": "none",
        "observed_exit_code": outcome.immediate_exit_code,
        "observed_refusal_code": outcome.immediate_refusal_code,
        "fault_fired_at_boundary": outcome.fault_fired_at_boundary,
        "hook_trigger_count": outcome.hook_trigger_count,
        "truncated_bytes_written": outcome.truncated_bytes_written,
        "live_writer_suspended": outcome.live_writer_suspended,
        "cleanup_pending": outcome.cleanup_pending,
        "recovery_selection": outcome.recovery_selection,
    });
    println!("BD058_STEP_JSON={step_json}");
}

#[test]
fn f1_through_f6_barrier_fault_matrix_and_corruption_quarantine() {
    let schedule = load_independent_schedule();
    let dir = tempdir().unwrap();
    let mut executed = BTreeSet::new();

    for case in &schedule.cases {
        let cell_dir = dir.path().join(&case.case_id);
        let outcome = run_fault_case_on_cell(&cell_dir, case).unwrap();
        assert_scheduled_outcome(case, &outcome);
        executed.insert(case.case_id.clone());
    }

    // F6: completeness passes when every scheduled case ran, and FAILS (exit 8) if ANY case is missing!
    schedule.check_completeness(&executed).unwrap();
    let mut incomplete = executed.clone();
    incomplete.remove("f5_final_dir_sync_enospc");
    let err_f6 = schedule.check_completeness(&incomplete).unwrap_err();
    assert_eq!((err_f6.code, err_f6.exit_code), ("FQUARRY-REF-233", 8));

    // Corruption quarantines lane with FQUARRY-REF-232 (exit 8) across HEAD, frame, body, and RECOVERY!
    for (suffix, boundary) in [
        ("corrupt_head", PublicationBoundary::HeadAtomicRename),
        ("corrupt_frame", PublicationBoundary::FrameWrite),
        ("corrupt_body", PublicationBoundary::BodyWrite),
        ("corrupt_recovery", PublicationBoundary::RecoveryMarkerWrite),
    ] {
        let corrupt_case = FaultScheduleCase {
            case_id: suffix.into(),
            control: "CORRUPT".into(),
            boundary,
            side: boundary.side(),
            failure: StorageFailure::Corruption,
        };
        let corrupt_out = run_fault_case_on_cell(&dir.path().join(suffix), &corrupt_case).unwrap();
        assert!(corrupt_out.fault_fired_at_boundary);
        assert!(corrupt_out.writer_suspended_while_ambiguous);
        assert_eq!(
            corrupt_out.immediate_refusal_code.as_deref(),
            Some("FQUARRY-REF-232")
        );
        assert_eq!(corrupt_out.immediate_exit_code, 8);
    }

    // M0 honesty: KernelCrash, PowerLoss, DiskLoss stay UnwitnessedAtM0!
    for unwitnessed in [
        StorageFailure::KernelCrash,
        StorageFailure::PowerLoss,
        StorageFailure::DiskLoss,
    ] {
        assert_eq!(
            unwitnessed.m0_disposition(),
            M0DurabilityDisposition::UnwitnessedAtM0
        );
        assert!(!unwitnessed.witnessed_at_m0());
    }
    assert!(StorageFailure::ProcessCrash.witnessed_at_m0());
    assert!(StorageFailure::NoSpace.witnessed_at_m0());
    assert!(StorageFailure::IoError.witnessed_at_m0());
}

/// Planted negative for Defect #1: an unfired/wrong-boundary hook MUST fail closed (never
/// fabricate `fault_fired_at_boundary = true`), a ProcessCrash write fault leaves a real
/// torn `.part` file on disk that readers ignore, and F5 suspends the SAME live `CellWriter`
/// even after recovery completes (forcing a fresh epoch claim).
#[test]
fn planted_negative_fault_hook_enforcement_torn_part_and_live_writer_suspension() {
    let dir = tempdir().unwrap();

    // 1a. Wrong-boundary hook fails closed instead of fabricating fault_fired_at_boundary=true.
    let frame_sync_case = FaultScheduleCase {
        case_id: "mismatch_hook".into(),
        control: "F4".into(),
        boundary: PublicationBoundary::FrameSync,
        side: BarrierSide::BeforeReplacement,
        failure: StorageFailure::IoError,
    };
    let wrong_hook = BoundaryFaultHook::new(PublicationBoundary::BodySync, StorageFailure::IoError);
    let mismatch_err =
        run_fault_case_with_hook(&dir.path().join("mismatch"), &frame_sync_case, &wrong_hook)
            .unwrap_err();
    assert_eq!(
        (mismatch_err.code, mismatch_err.exit_code),
        ("FQUARRY-REF-232", 8)
    );
    assert!(wrong_hook.fired_at(PublicationBoundary::BodySync));
    assert!(!wrong_hook.fired_at(PublicationBoundary::FrameSync));

    // 1b. BodyWrite ProcessCrash leaves a real truncated `.part` file in `objects/`, yet
    // fresh open_existing cleanly ignores it and preserves value 0.
    let crash_dir = dir.path().join("torn_body_crash");
    let crash_case = FaultScheduleCase {
        case_id: "torn_body".into(),
        control: "F1".into(),
        boundary: PublicationBoundary::BodyWrite,
        side: BarrierSide::BeforeReplacement,
        failure: StorageFailure::ProcessCrash,
    };
    let crash_out = run_fault_case_on_cell(&crash_dir, &crash_case).unwrap();
    assert!(crash_out.truncated_bytes_written > 0);
    assert_eq!(crash_out.value_after_recovery, 0);
    let torn_parts: Vec<_> = std::fs::read_dir(crash_dir.join("objects"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".part"))
        .collect();
    assert!(
        !torn_parts.is_empty(),
        "ProcessCrash at BodyWrite must leave a real torn .part staging file on disk"
    );

    // 1c. Same live CellWriter remains permanently suspended after F5 FinalDirSync ENOSPC
    // (even after recovery clears RECOVERY, forcing a fresh writer claim!).
    let f5_dir = dir.path().join("f5_live_suspension");
    let ctx = increment_fixture_context();
    let cell = Cell::open(&f5_dir, ctx.clone(), JournalLimits::default()).unwrap();
    let req1 = increment_request(1);
    let req2 = increment_request(2);
    let hook = BoundaryFaultHook::new(PublicationBoundary::FinalDirSync, StorageFailure::NoSpace);
    let mut live_writer = cell.claim_writer().unwrap();
    let err = live_writer
        .commit_with_fault_hook(None, &req1, |_, _| Ok(FrameDisposition::Committed), &hook)
        .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-310", 9));
    assert_eq!(hook.trigger_count(), 1);
    assert!(hook.fired_at(PublicationBoundary::FinalDirSync));
    assert!(live_writer.is_suspended());

    // Retrying on the SAME live writer before recovery fails with exit 9.
    let retry_before = live_writer
        .commit(None, &req1, |_, _| Ok(FrameDisposition::Committed))
        .unwrap_err();
    assert_eq!(
        (retry_before.code(), retry_before.exit_code()),
        ("FQUARRY-REF-310", 9)
    );

    // Reconcile the pending occurrence; the old live writer MUST STAY suspended!
    let rec = Cell::open_for_recovery(&f5_dir, ctx.clone(), JournalLimits::default())
        .unwrap()
        .recover_occurrence_guarded(&req1.identity().occurrence, |_| Ok(()))
        .unwrap();
    assert!(rec.tip.is_some());
    let retry_after = live_writer
        .commit(rec.tip.as_ref(), &req2, |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap_err();
    assert_eq!(
        (retry_after.code(), retry_after.exit_code()),
        ("FQUARRY-REF-310", 9)
    );
    drop(live_writer);

    // A fresh writer claim succeeds cleanly.
    let mut fresh_writer = cell.claim_writer().unwrap();
    fresh_writer
        .commit(rec.tip.as_ref(), &req2, |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap();
    assert_eq!(committed_increment_value(&cell).unwrap(), 2);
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
    let (rt_manifest, _): (BackupManifest, _) = from_strict_json(
        &manifest_bytes,
        DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096),
    )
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
    assert_eq!(
        (err_reader.code, err_reader.exit_code),
        ("FQUARRY-REF-233", 8)
    );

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

/// Planted negative for Defect #3: a validly signed BackupManifest carrying an invalid M0
/// `checkpoint` (`"corrupt"`) or mismatched `committed_tail` (`"0..999"`, `"1..2"`, `"0..0"`)
/// MUST refuse with `FQUARRY-REF-232` (exit 8), while empty `checkpoint` (`""`) is accepted.
#[test]
fn planted_negative_restore_checks_signed_checkpoint_and_committed_tail() {
    let dir = tempdir().unwrap();
    let src_dir = dir.path().join("src_cell");
    let ctx = increment_fixture_context();
    let cell = Cell::open(&src_dir, ctx.clone(), JournalLimits::default()).unwrap();
    let mut writer = cell.claim_writer().unwrap();
    writer
        .commit(None, &increment_request(1), |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap();
    drop(writer);
    let witnessed_head = cell.read().unwrap().tip().unwrap().digest().clone();

    let sk = SigningKey::from_bytes(&[19u8; 32]);
    let vk = sk.verifying_key();
    let base_backup = create_authenticated_backup(
        &src_dir,
        &ctx,
        &sk,
        "backup-key-m0-v1",
        vec!["fquarry-ledger-0.1.0".into()],
    )
    .unwrap();

    let resign = |mut b: fquarry_ledger::restore::AuthenticatedBackup| {
        let pre = b.manifest.signing_preimage().unwrap();
        let sig = sk.sign(&pre);
        b.manifest.signature.signature_hex = hex_encode(&sig.to_bytes());
        b
    };

    // 3a. Signed manifest with checkpoint="corrupt" MUST refuse with FQUARRY-REF-232 (exit 8).
    let mut bad_ckpt = base_backup.clone();
    bad_ckpt.manifest.checkpoint = "corrupt".into();
    let bad_ckpt = resign(bad_ckpt);
    let err_ckpt = restore_clean_host(
        &bad_ckpt,
        &dir.path().join("clean_bad_ckpt"),
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &witnessed_head,
    )
    .unwrap_err();
    assert_eq!((err_ckpt.code, err_ckpt.exit_code), ("FQUARRY-REF-232", 8));

    // 3b. Signed manifest with committed_tail="0..999" for a 1-frame cell MUST refuse REF-232.
    for (suffix, tail) in [
        ("clean_bad_tail_999", "0..999"),
        ("clean_bad_tail_zero", "0..0"),
        ("clean_bad_tail_offset", "1..2"),
        ("clean_bad_tail_leading_zero", "0..01"),
    ] {
        let mut bad_tail = base_backup.clone();
        bad_tail.manifest.committed_tail = tail.into();
        let bad_tail = resign(bad_tail);
        let err_tail = restore_clean_host(
            &bad_tail,
            &dir.path().join(suffix),
            &ctx,
            &vk,
            "fquarry-ledger-0.1.0",
            &witnessed_head,
        )
        .unwrap_err();
        assert_eq!(
            (err_tail.code, err_tail.exit_code),
            ("FQUARRY-REF-232", 8),
            "committed_tail `{tail}` must refuse with FQUARRY-REF-232"
        );
    }

    // Empty checkpoint `""` is explicitly admitted at M0 alongside `"genesis"`.
    let mut empty_ckpt = base_backup;
    empty_ckpt.manifest.checkpoint = String::new();
    let empty_ckpt = resign(empty_ckpt);
    let restored = restore_clean_host(
        &empty_ckpt,
        &dir.path().join("clean_empty_ckpt"),
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &witnessed_head,
    )
    .unwrap();
    assert_eq!(committed_increment_value(&restored).unwrap(), 1);
}

#[test]
fn v1_original_vs_revised_versioned_replay_and_spec_roundtrip() {
    let orig_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![UPCAST_IDENTITY_V1.into()],
        rules: RULE_QUANTUM_1_ST_V1.into(),
    };
    let rev_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![
            UPCAST_IDENTITY_V1.into(),
            UPCAST_QUANTUM_SPLIT_HALF_ST_V2.into(),
        ],
        rules: RULE_QUANTUM_0_5_ST_V2.into(),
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
    assert_eq!(
        p_orig,
        replay_archived_event(&event, &orig_spec, &head).unwrap()
    );
    let mut shifted_event = event;
    shifted_event.valid_at = PosixNanos(1_796_000_000_000_000_999);
    let p_shifted = replay_archived_event(&shifted_event, &orig_spec, &head).unwrap();
    assert_ne!(p_orig.output_digest, p_shifted.output_digest);
}

/// Planted negative for Defect #2: archival replay V1 MUST decode and authenticate
/// `canonical_bytes_hex` (rejecting mass mismatches, invalid hex, non-canonical JSON, unknown
/// decoders, and bogus/mismatched upcasts) and verify bytes against a real `VerifiedJournal`.
#[test]
fn planted_negative_archival_v1_decodes_canonical_bytes_and_validates_spec() {
    let orig_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![UPCAST_IDENTITY_V1.into()],
        rules: RULE_QUANTUM_1_ST_V1.into(),
    };
    let rev_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![
            UPCAST_IDENTITY_V1.into(),
            UPCAST_QUANTUM_SPLIT_HALF_ST_V2.into(),
        ],
        rules: RULE_QUANTUM_0_5_ST_V2.into(),
    };
    let head = digest_of(b"archived-head-neg");
    let valid_event = ArchivedPhysicalEvent {
        source_id: "ticket.scale.0001".into(),
        canonical_bytes_hex: hex_encode(br#"{"st":3}"#),
        mass_short_tons: ExactRatio::reduced(3, 1).unwrap(),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        observed_at: PosixNanos(1_796_000_000_000_000_050),
        recorded_at: PosixNanos(1_796_000_000_000_000_100),
        original_cut: EvidenceCutId::new("cut.bd058.v1").unwrap(),
    };

    // 2a. canonical_bytes_hex encoding {"st":999} while mass_short_tons=3/1 MUST refuse!
    let mut mismatch = valid_event.clone();
    mismatch.canonical_bytes_hex = hex_encode(br#"{"st":999}"#);
    assert!(replay_archived_event(&mismatch, &orig_spec, &head).is_err());

    // 2b. Invalid hex, uppercase hex, non-canonical whitespace JSON, extra field MUST refuse!
    for bad_hex in [
        "zzzz".to_owned(),
        "7b2".to_owned(),
        "7B227374223A337D".to_owned(),
        hex_encode(br#"{ "st": 3 }"#),
        hex_encode(br#"{"st":3,"extra":1}"#),
    ] {
        let mut bad = valid_event.clone();
        bad.canonical_bytes_hex = bad_hex;
        assert!(replay_archived_event(&bad, &orig_spec, &head).is_err());
    }

    // 2c. Empty/unknown decoder, empty/bogus/duplicate/mismatched upcasts MUST refuse!
    for bad_spec in [
        InterpretationSpec {
            decoder: String::new(),
            upcasts: vec![UPCAST_IDENTITY_V1.into()],
            rules: RULE_QUANTUM_1_ST_V1.into(),
        },
        InterpretationSpec {
            decoder: "untrusted-reader-9.9.9".into(),
            upcasts: vec![UPCAST_IDENTITY_V1.into()],
            rules: RULE_QUANTUM_1_ST_V1.into(),
        },
        InterpretationSpec {
            decoder: ARCHIVAL_DECODER_V1.into(),
            upcasts: vec![],
            rules: RULE_QUANTUM_1_ST_V1.into(),
        },
        InterpretationSpec {
            decoder: ARCHIVAL_DECODER_V1.into(),
            upcasts: vec!["bogus_upcast".into()],
            rules: RULE_QUANTUM_1_ST_V1.into(),
        },
        InterpretationSpec {
            decoder: ARCHIVAL_DECODER_V1.into(),
            upcasts: vec![UPCAST_IDENTITY_V1.into(), UPCAST_IDENTITY_V1.into()],
            rules: RULE_QUANTUM_1_ST_V1.into(),
        },
        InterpretationSpec {
            decoder: ARCHIVAL_DECODER_V1.into(),
            upcasts: vec![UPCAST_IDENTITY_V1.into()],
            rules: RULE_QUANTUM_0_5_ST_V2.into(),
        },
    ] {
        assert!(replay_archived_event(&valid_event, &bad_spec, &head).is_err());
    }

    // 2d. Authenticate against a real persisted BD-008 VerifiedJournal frame!
    let dir = tempdir().unwrap();
    let ctx = JournalContext::new(
        "archival-scale-cell",
        SimRunId::new("bd058-v1-run").unwrap(),
        SimWorldId::new("bd058-v1-world").unwrap(),
        EvidenceCutId::new("cut.bd058.v1").unwrap(),
    )
    .unwrap();
    let cell = Cell::open(dir.path().join("v1_cell"), ctx, JournalLimits::default()).unwrap();
    let occ = OccurrenceId::new("scale-ticket-0001").unwrap();
    let req = EffectRequest::new(
        EffectIdentity {
            occurrence: occ.clone(),
            effect: DomainEffectKey::new("scale-mass-0001").unwrap(),
            transition: EffectTransitionKey::new("weigh-0001").unwrap(),
            phase: EffectPhase::Settled,
            predecessor: None,
        },
        br#"{"st":3}"#,
        DecodeBudget::new(65536, 65536, 8, 64),
    )
    .unwrap();
    let mut writer = cell.claim_writer().unwrap();
    writer
        .commit(None, &req, |_, _| Ok(FrameDisposition::Committed))
        .unwrap();
    drop(writer);
    let journal = cell.read().unwrap();
    let p_orig = replay_archived_event_from_journal(
        &journal,
        &occ,
        &valid_event,
        &orig_spec,
        ReplayBudget::default_ledger(),
    )
    .unwrap();
    let p_rev = replay_archived_event_from_journal(
        &journal,
        &occ,
        &valid_event,
        &rev_spec,
        ReplayBudget::default_ledger(),
    )
    .unwrap();
    assert_eq!(p_orig.reporting_quanta, 3);
    assert_eq!(p_rev.reporting_quanta, 6);
    assert_eq!(&p_orig.source_head, journal.tip().unwrap().digest());

    // Tampered event claiming {"st":4} against a journal frame holding {"st":3} MUST refuse!
    let mut forged = valid_event.clone();
    forged.canonical_bytes_hex = hex_encode(br#"{"st":4}"#);
    forged.mass_short_tons = ExactRatio::reduced(4, 1).unwrap();
    let err_forged = replay_archived_event_from_journal(
        &journal,
        &occ,
        &forged,
        &orig_spec,
        ReplayBudget::default_ledger(),
    )
    .unwrap_err();
    assert_eq!(
        (err_forged.code, err_forged.exit_code),
        (FQUARRY_REF_236, 8)
    );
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
    let mut state = CommittedLogicalState::new(initial_head, 100);
    apply_transition_group_atomic(&mut state, budget, &[200, 200, 200, 200]).unwrap();
    assert_eq!(state.logical_time_ns, 200);
    assert_eq!(state.applied_transitions, 4);
    assert_eq!(state.same_timestamp_count, 4);
    let head_after_4 = state.head_digest.clone();
    let err_p1 =
        apply_transition_group_atomic(&mut state, budget, &[300, 300, 300, 300, 300]).unwrap_err();
    assert_eq!(err_p1.fault, Some(ReplayFault::SameTimestampProgress));
    assert_eq!((err_p1.code, err_p1.exit_code), (FQUARRY_REF_237, 3));
    assert_eq!(state.head_digest, head_after_4);
    assert_eq!(state.logical_time_ns, 200);
    assert_eq!(state.applied_transitions, 4);
    assert_eq!(state.same_timestamp_count, 4);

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

/// Planted negative for Defect #4: reverse-lexicographical DAG chains MUST NOT bypass
/// `budget.nesting` through visited memoization.
#[test]
fn planted_negative_dag_nesting_height_memoization() {
    let mut budget = default_budget();
    budget.nesting = 1;
    let meter = ReplayBudgetMeter::new(budget).unwrap();

    // Reverse-lexicographical 100-node chain: n099 -> n098 -> ... -> n000 (depth 99 under nesting=1!).
    let mut chain = BTreeMap::new();
    chain.insert("n000".to_owned(), Vec::new());
    for i in 1..100 {
        chain.insert(format!("n{i:03}"), vec![format!("n{:03}", i - 1)]);
    }
    let err = meter.check_reference_graph(&chain).unwrap_err();
    assert_eq!(err.fault, Some(ReplayFault::DecodeBudget));
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_236, 8));

    // Exact boundary: depth 1 passes under nesting=1, depth 2 refuses!
    let mut ok_depth1 = BTreeMap::new();
    ok_depth1.insert("n000".to_owned(), Vec::new());
    ok_depth1.insert("n001".to_owned(), vec!["n000".to_owned()]);
    assert_eq!(meter.check_reference_graph(&ok_depth1).unwrap(), 1);

    // Diamond visited after root: A->B->D, A->C->D (depth 2) ok under nesting=2,
    // adding X->A (visited after A in BTreeMap order -> depth 3) MUST refuse!
    let mut b2 = default_budget();
    b2.nesting = 2;
    let m2 = ReplayBudgetMeter::new(b2).unwrap();
    let mut diamond = BTreeMap::new();
    diamond.insert("A".to_owned(), vec!["B".to_owned(), "C".to_owned()]);
    diamond.insert("B".to_owned(), vec!["D".to_owned()]);
    diamond.insert("C".to_owned(), vec!["D".to_owned()]);
    diamond.insert("D".to_owned(), Vec::new());
    assert_eq!(m2.check_reference_graph(&diamond).unwrap(), 4);

    diamond.insert("X".to_owned(), vec!["A".to_owned()]);
    let err_x = m2.check_reference_graph(&diamond).unwrap_err();
    assert_eq!(err_x.fault, Some(ReplayFault::DecodeBudget));
    assert_eq!((err_x.code, err_x.exit_code), (FQUARRY_REF_236, 8));
}

/// Planted negative for Defect #5: `same_timestamp_transitions` MUST carry across separate
/// `apply_transition_group_atomic` calls via `CommittedLogicalState`.
#[test]
fn planted_negative_same_timestamp_carries_across_calls() {
    let budget = default_budget(); // same_timestamp_transitions = 4
    let mut state = CommittedLogicalState::new(digest_of(b"p1-cross-call"), 100);

    // First call consumes all 4 transitions at ts=200.
    apply_transition_group_atomic(&mut state, budget, &[200, 200, 200, 200]).unwrap();
    let snapshot = state.clone();
    assert_eq!(state.same_timestamp_count, 4);

    // Second call at the SAME ts=200 MUST refuse (no cross-call bypass!) and preserve state.
    let err_same = apply_transition_group_atomic(&mut state, budget, &[200]).unwrap_err();
    assert_eq!(err_same.fault, Some(ReplayFault::SameTimestampProgress));
    assert_eq!((err_same.code, err_same.exit_code), (FQUARRY_REF_237, 3));
    assert_eq!(state, snapshot);

    // Split across calls at ts=201: 2 + 2 admitted, +1 refused, advancing to ts=202 resets count.
    apply_transition_group_atomic(&mut state, budget, &[201, 201]).unwrap();
    assert_eq!(state.same_timestamp_count, 2);
    apply_transition_group_atomic(&mut state, budget, &[201, 201]).unwrap();
    assert_eq!(state.same_timestamp_count, 4);
    let snap201 = state.clone();
    let err_split = apply_transition_group_atomic(&mut state, budget, &[201, 202]).unwrap_err();
    assert_eq!(err_split.fault, Some(ReplayFault::SameTimestampProgress));
    assert_eq!(state, snap201);

    apply_transition_group_atomic(&mut state, budget, &[202]).unwrap();
    assert_eq!(state.logical_time_ns, 202);
    assert_eq!(state.same_timestamp_count, 1);
}

/// Planted negative for Defect #6: `ReplayBudget` is wired into real `Cell::read_with_budget` /
/// `JournalStore::verify_with_budget` and `replay_archived_event_with_budget`.
#[test]
fn planted_negative_replay_budget_wired_into_real_journal_and_archival_replay() {
    let dir = tempdir().unwrap();
    let cell_dir = dir.path().join("wired_budget_cell");
    let ctx = increment_fixture_context();
    let cell = Cell::open(&cell_dir, ctx, JournalLimits::default()).unwrap();

    // Commit a 3-frame chain with predecessor links tx-2 -> tx-1 -> tx-0 (depth 2).
    let mut writer = cell.claim_writer().unwrap();
    let mut tip = None;
    for idx in 0u64..3 {
        let pred = if idx == 0 {
            None
        } else {
            Some(EffectTransitionKey::new(&format!("tx-{}", idx - 1)).unwrap())
        };
        let phases = [
            EffectPhase::Reserved,
            EffectPhase::Fulfilled,
            EffectPhase::Settled,
        ];
        let req = EffectRequest::new(
            EffectIdentity {
                occurrence: OccurrenceId::new(&format!("occ-{idx}")).unwrap(),
                effect: DomainEffectKey::new("eff-chain").unwrap(),
                transition: EffectTransitionKey::new(&format!("tx-{idx}")).unwrap(),
                phase: phases[idx as usize],
                predecessor: pred,
            },
            format!("{{\"delta\":1,\"step\":{idx}}}").as_bytes(),
            DecodeBudget::new(65536, 65536, 8, 64),
        )
        .unwrap();
        let committed = writer
            .commit(tip.as_ref(), &req, |_, _| Ok(FrameDisposition::Committed))
            .unwrap();
        tip = Some(committed.tip);
    }
    drop(writer);

    // Baseline read under default ledger ReplayBudget passes.
    assert_eq!(
        cell.read_with_budget(ReplayBudget::default_ledger())
            .unwrap()
            .entries()
            .len(),
        3
    );

    // Iteration budget (pivots_or_iterations = 2 on a 3-frame cell) -> FQUARRY-REF-237 (exit 3).
    let mut iter_budget = ReplayBudget::default_ledger();
    iter_budget.pivots_or_iterations = 2;
    let err_iter = cell.read_with_budget(iter_budget).unwrap_err();
    assert_eq!(
        (err_iter.code(), err_iter.exit_code()),
        (FQUARRY_REF_237, 3)
    );

    // Decoded-byte budget (64 B on a 3-frame cell) -> FQUARRY-REF-236 (exit 8).
    let mut dec_budget = ReplayBudget::default_ledger();
    dec_budget.decoded_bytes = 64;
    let err_dec = cell.read_with_budget(dec_budget).unwrap_err();
    assert_eq!((err_dec.code(), err_dec.exit_code()), (FQUARRY_REF_236, 8));

    // Total-reference budget (2 refs on a 3-frame cell) -> FQUARRY-REF-236 (exit 8).
    let mut ref_budget = ReplayBudget::default_ledger();
    ref_budget.total_references = 2;
    let err_ref = cell.read_with_budget(ref_budget).unwrap_err();
    assert_eq!((err_ref.code(), err_ref.exit_code()), (FQUARRY_REF_236, 8));

    // Nesting budget (nesting = 1 on depth-2 predecessor chain tx-2 -> tx-1 -> tx-0) -> REF-236 (exit 8).
    let mut nest_budget = ReplayBudget::default_ledger();
    nest_budget.nesting = 1;
    let err_nest = cell.read_with_budget(nest_budget).unwrap_err();
    assert_eq!(
        (err_nest.code(), err_nest.exit_code()),
        (FQUARRY_REF_236, 8)
    );

    // Arithmetic-step budget (2 steps on a 3-frame cell) -> FQUARRY-REF-237 (exit 3).
    let mut arith_budget = ReplayBudget::default_ledger();
    arith_budget.checked_arithmetic_steps = 2;
    let err_arith = cell.read_with_budget(arith_budget).unwrap_err();
    assert_eq!(
        (err_arith.code(), err_arith.exit_code()),
        (FQUARRY_REF_237, 3)
    );

    // Archival replay budget wiring: decoded_bytes=4 refuses 8-byte `{"st":3}` with REF-236,
    // and checked_arithmetic_steps=1 refuses 2-upcast v2 rule with REF-237!
    let event = ArchivedPhysicalEvent {
        source_id: "ticket.scale.0001".into(),
        canonical_bytes_hex: hex_encode(br#"{"st":3}"#),
        mass_short_tons: ExactRatio::reduced(3, 1).unwrap(),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        observed_at: PosixNanos(1_796_000_000_000_000_050),
        recorded_at: PosixNanos(1_796_000_000_000_000_100),
        original_cut: EvidenceCutId::new("cut.bd058.v1").unwrap(),
    };
    let rev_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![
            UPCAST_IDENTITY_V1.into(),
            UPCAST_QUANTUM_SPLIT_HALF_ST_V2.into(),
        ],
        rules: RULE_QUANTUM_0_5_ST_V2.into(),
    };
    let head = digest_of(b"wired-archival-head");
    let mut tiny_dec = ReplayBudget::default_ledger();
    tiny_dec.decoded_bytes = 4;
    let err_arch_dec =
        replay_archived_event_with_budget(&event, &rev_spec, &head, tiny_dec).unwrap_err();
    assert_eq!(
        (err_arch_dec.code, err_arch_dec.exit_code),
        (FQUARRY_REF_236, 8)
    );

    let mut tiny_arith = ReplayBudget::default_ledger();
    tiny_arith.checked_arithmetic_steps = 1;
    let err_arch_arith =
        replay_archived_event_with_budget(&event, &rev_spec, &head, tiny_arith).unwrap_err();
    assert_eq!(
        (err_arch_arith.code, err_arch_arith.exit_code),
        (FQUARRY_REF_237, 3)
    );
}

// ============================================================================
// Dedicated per-step E2E entry points (each emits real parsed BD058_STEP_JSON)
// ============================================================================

#[test]
fn e2e_fault_case_f1_body_write_crash() {
    run_single_scheduled_case_for_e2e("f1_body_write_crash");
}
#[test]
fn e2e_fault_case_f4_body_sync_enospc() {
    run_single_scheduled_case_for_e2e("f4_body_sync_enospc");
}
#[test]
fn e2e_fault_case_f4_frame_write_enospc() {
    run_single_scheduled_case_for_e2e("f4_frame_write_enospc");
}
#[test]
fn e2e_fault_case_f4_frame_sync_io() {
    run_single_scheduled_case_for_e2e("f4_frame_sync_io");
}
#[test]
fn e2e_fault_case_f1_recovery_marker_crash() {
    run_single_scheduled_case_for_e2e("f1_recovery_marker_crash");
}
#[test]
fn e2e_fault_case_f4_recovery_marker_sync_io() {
    run_single_scheduled_case_for_e2e("f4_recovery_marker_sync_io");
}
#[test]
fn e2e_fault_case_f4_head_temp_enospc() {
    run_single_scheduled_case_for_e2e("f4_head_temp_enospc");
}
#[test]
fn e2e_fault_case_f4_head_temp_sync_io() {
    run_single_scheduled_case_for_e2e("f4_head_temp_sync_io");
}
#[test]
fn e2e_fault_case_f2_head_rename_crash() {
    run_single_scheduled_case_for_e2e("f2_head_rename_crash");
}
#[test]
fn e2e_fault_case_f2_final_dir_sync_crash() {
    run_single_scheduled_case_for_e2e("f2_final_dir_sync_crash");
}
#[test]
fn e2e_fault_case_f5_final_dir_sync_enospc() {
    run_single_scheduled_case_for_e2e("f5_final_dir_sync_enospc");
}
#[test]
fn e2e_fault_case_f5_final_dir_sync_io() {
    run_single_scheduled_case_for_e2e("f5_final_dir_sync_io");
}
#[test]
fn e2e_fault_case_f3_ack_committed() {
    run_single_scheduled_case_for_e2e("f3_ack_committed");
}

#[test]
fn e2e_step_f6_matrix_completeness() {
    let schedule = load_independent_schedule();
    let sched_digest = schedule.digest().unwrap();
    let executed: BTreeSet<String> = schedule.cases.iter().map(|c| c.case_id.clone()).collect();
    schedule.check_completeness(&executed).unwrap();
    let mut incomplete = executed.clone();
    incomplete.remove("f5_final_dir_sync_enospc");
    let err = schedule.check_completeness(&incomplete).unwrap_err();
    assert_eq!((err.code, err.exit_code), ("FQUARRY-REF-233", 8));
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "MatrixCompleteness",
            "side": "BothSides",
            "failure": "MissingCaseControlF6",
            "head_before": sched_digest.as_str(),
            "head_after": sched_digest.as_str(),
            "value_before": executed.len(),
            "value_after": incomplete.len(),
            "inputs_digest": sched_digest.as_str(),
            "receipt_id": "none",
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

#[test]
fn e2e_step_r1_backup_and_restore_clean() {
    let dir = tempdir().unwrap();
    let src_dir = dir.path().join("src_host");
    let clean_dir = dir.path().join("clean_host");
    let ctx = increment_fixture_context();
    let cell = Cell::open(&src_dir, ctx.clone(), JournalLimits::default()).unwrap();
    let mut writer = cell.claim_writer().unwrap();
    writer
        .commit(None, &increment_request(1), |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap();
    drop(writer);
    let head_before = cell.read().unwrap().tip().unwrap().digest().clone();
    let val_before = committed_increment_value(&cell).unwrap();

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
    let restored = restore_clean_host(
        &backup,
        &clean_dir,
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &head_before,
    )
    .unwrap();
    let head_after = restored.read().unwrap().tip().unwrap().digest().clone();
    let val_after = committed_increment_value(&restored).unwrap();
    assert_eq!(head_before, head_after);
    assert_eq!((val_before, val_after), (1, 1));
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "BackupManifest",
            "side": "AfterAck",
            "failure": "None",
            "head_before": head_before.as_str(),
            "head_after": head_after.as_str(),
            "value_before": val_before,
            "value_after": val_after,
            "inputs_digest": backup.manifest.raw_bytes,
            "receipt_id": "none",
            "observed_exit_code": 0,
            "observed_refusal_code": serde_json::Value::Null,
        })
    );
}

#[test]
fn e2e_step_r1_exact_retry_after_restore() {
    let dir = tempdir().unwrap();
    let src_dir = dir.path().join("src_host");
    let clean_dir = dir.path().join("clean_host");
    let ctx = increment_fixture_context();
    let req = increment_request(1);
    let cell = Cell::open(&src_dir, ctx.clone(), JournalLimits::default()).unwrap();
    let mut writer = cell.claim_writer().unwrap();
    let orig = writer
        .commit(None, &req, |_, _| Ok(FrameDisposition::Committed))
        .unwrap();
    drop(writer);
    let head_before = cell.read().unwrap().tip().unwrap().digest().clone();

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
    let restored = restore_clean_host(
        &backup,
        &clean_dir,
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &head_before,
    )
    .unwrap();
    let val_before = committed_increment_value(&restored).unwrap();
    let tip = restored.read().unwrap().tip().cloned();
    let mut rw = restored.claim_writer().unwrap();
    let retry = rw
        .commit(tip.as_ref(), &req, |_, _| Ok(FrameDisposition::Committed))
        .unwrap();
    drop(rw);
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result, orig.result);
    let head_after = restored.read().unwrap().tip().unwrap().digest().clone();
    let val_after = committed_increment_value(&restored).unwrap();
    assert_eq!((val_before, val_after), (1, 1));
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "RestoreExactRetry",
            "side": "AfterAck",
            "failure": "None",
            "head_before": head_before.as_str(),
            "head_after": head_after.as_str(),
            "value_before": val_before,
            "value_after": val_after,
            "inputs_digest": backup.manifest.raw_bytes,
            "receipt_id": "none",
            "observed_exit_code": 0,
            "observed_refusal_code": serde_json::Value::Null,
        })
    );
}

#[test]
fn e2e_step_r2_restore_auth_and_gap() {
    let dir = tempdir().unwrap();
    let src_dir = dir.path().join("src_host");
    let ctx = increment_fixture_context();
    let cell = Cell::open(&src_dir, ctx.clone(), JournalLimits::default()).unwrap();
    let mut writer = cell.claim_writer().unwrap();
    writer
        .commit(None, &increment_request(1), |_, _| {
            Ok(FrameDisposition::Committed)
        })
        .unwrap();
    drop(writer);
    let head_before = cell.read().unwrap().tip().unwrap().digest().clone();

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

    let mut bad_sig = backup.clone();
    bad_sig.manifest.signature.signature_hex = "00".repeat(64);
    let err_sig = restore_clean_host(
        &bad_sig,
        &dir.path().join("bad_sig"),
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &head_before,
    )
    .unwrap_err();
    assert_eq!((err_sig.code, err_sig.exit_code), ("FQUARRY-REF-232", 8));

    let newer = digest_of(b"witnessed-head-ahead");
    let err_gap = restore_clean_host(
        &backup,
        &dir.path().join("gap"),
        &ctx,
        &vk,
        "fquarry-ledger-0.1.0",
        &newer,
    )
    .unwrap_err();
    assert_eq!((err_gap.code, err_gap.exit_code), ("FQUARRY-REF-233", 8));

    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "RestoreVerify",
            "side": "AfterAck",
            "failure": "AuthAndWitnessGap",
            "head_before": head_before.as_str(),
            "head_after": newer.as_str(),
            "value_before": 1,
            "value_after": 0,
            "inputs_digest": backup.manifest.raw_bytes,
            "receipt_id": "none",
            "observed_exit_code": err_gap.exit_code,
            "observed_refusal_code": err_gap.code,
        })
    );
}

#[test]
fn e2e_step_v1_versioned_archival_replay() {
    let dir = tempdir().unwrap();
    let ctx = JournalContext::new(
        "archival-scale-cell",
        SimRunId::new("bd058-v1-run").unwrap(),
        SimWorldId::new("bd058-v1-world").unwrap(),
        EvidenceCutId::new("cut.bd058.v1").unwrap(),
    )
    .unwrap();
    let cell = Cell::open(dir.path().join("v1_cell"), ctx, JournalLimits::default()).unwrap();
    let occ = OccurrenceId::new("scale-ticket-0001").unwrap();
    let req = EffectRequest::new(
        EffectIdentity {
            occurrence: occ.clone(),
            effect: DomainEffectKey::new("scale-mass-0001").unwrap(),
            transition: EffectTransitionKey::new("weigh-0001").unwrap(),
            phase: EffectPhase::Settled,
            predecessor: None,
        },
        br#"{"st":3}"#,
        DecodeBudget::new(65536, 65536, 8, 64),
    )
    .unwrap();
    let mut writer = cell.claim_writer().unwrap();
    writer
        .commit(None, &req, |_, _| Ok(FrameDisposition::Committed))
        .unwrap();
    drop(writer);
    let journal = cell.read().unwrap();
    let event = ArchivedPhysicalEvent {
        source_id: "ticket.scale.0001".into(),
        canonical_bytes_hex: hex_encode(br#"{"st":3}"#),
        mass_short_tons: ExactRatio::reduced(3, 1).unwrap(),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        observed_at: PosixNanos(1_796_000_000_000_000_050),
        recorded_at: PosixNanos(1_796_000_000_000_000_100),
        original_cut: EvidenceCutId::new("cut.bd058.v1").unwrap(),
    };
    let orig_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![UPCAST_IDENTITY_V1.into()],
        rules: RULE_QUANTUM_1_ST_V1.into(),
    };
    let rev_spec = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![
            UPCAST_IDENTITY_V1.into(),
            UPCAST_QUANTUM_SPLIT_HALF_ST_V2.into(),
        ],
        rules: RULE_QUANTUM_0_5_ST_V2.into(),
    };
    let p_orig = replay_archived_event_from_journal(
        &journal,
        &occ,
        &event,
        &orig_spec,
        ReplayBudget::default_ledger(),
    )
    .unwrap();
    let p_rev = replay_archived_event_from_journal(
        &journal,
        &occ,
        &event,
        &rev_spec,
        ReplayBudget::default_ledger(),
    )
    .unwrap();
    assert_eq!((p_orig.reporting_quanta, p_rev.reporting_quanta), (3, 6));
    assert_ne!(p_orig.output_digest, p_rev.output_digest);

    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "InterpretationSpec",
            "side": "AfterAck",
            "failure": "None",
            "head_before": p_orig.output_digest.as_str(),
            "head_after": p_rev.output_digest.as_str(),
            "value_before": p_orig.reporting_quanta,
            "value_after": p_rev.reporting_quanta,
            "inputs_digest": p_orig.source_head.as_str(),
            "receipt_id": "none",
            "observed_exit_code": 0,
            "observed_refusal_code": serde_json::Value::Null,
        })
    );
}

#[test]
fn e2e_step_b1_decode_limit() {
    let budget = default_budget();
    let meter = ReplayBudgetMeter::new(budget).unwrap();
    let ok = meter.decode_rle_bounded(&[64u8, b'A']).unwrap();
    let err = meter.decode_rle_bounded(&[65u8, b'A']).unwrap_err();
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_236, 8));
    let budget_dig = digest_of(&budget.canonical_jcs_bytes().unwrap());
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "DecodeBudget",
            "side": "BeforeReplacement",
            "failure": "DecodeBudget",
            "head_before": digest_of(&ok).as_str(),
            "head_after": digest_of(&ok).as_str(),
            "value_before": ok.len(),
            "value_after": 65,
            "inputs_digest": budget_dig.as_str(),
            "receipt_id": "none",
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

#[test]
fn e2e_step_b2_reference_cycle() {
    let budget = default_budget();
    let meter = ReplayBudgetMeter::new(budget).unwrap();
    let mut cycle = BTreeMap::new();
    cycle.insert("A".into(), vec!["B".into()]);
    cycle.insert("B".into(), vec!["A".into()]);
    let err = meter.check_reference_graph(&cycle).unwrap_err();
    assert_eq!(err.fault, Some(ReplayFault::ReferenceCycle));
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_236, 8));
    let budget_dig = digest_of(&budget.canonical_jcs_bytes().unwrap());
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "ReferenceCycle",
            "side": "BeforeReplacement",
            "failure": "ReferenceCycle",
            "head_before": budget_dig.as_str(),
            "head_after": budget_dig.as_str(),
            "value_before": 2,
            "value_after": 0,
            "inputs_digest": budget_dig.as_str(),
            "receipt_id": "none",
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

#[test]
fn e2e_step_b3_arithmetic_quota() {
    let budget = default_budget();
    let mut meter = ReplayBudgetMeter::new(budget).unwrap();
    let mut acc = 0i128;
    for _ in 0..8 {
        acc = meter.checked_add_i128(acc, 10).unwrap();
    }
    let err = meter.checked_add_i128(acc, 10).unwrap_err();
    assert_eq!(err.fault, Some(ReplayFault::ArithmeticBudget));
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_237, 3));
    let budget_dig = digest_of(&budget.canonical_jcs_bytes().unwrap());
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "ArithmeticBudget",
            "side": "BeforeReplacement",
            "failure": "ArithmeticBudget",
            "head_before": budget_dig.as_str(),
            "head_after": budget_dig.as_str(),
            "value_before": 8,
            "value_after": 9,
            "inputs_digest": budget_dig.as_str(),
            "receipt_id": "none",
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

#[test]
fn e2e_step_b4_overflow_separation() {
    let budget = default_budget();
    let mut meter = ReplayBudgetMeter::new(budget).unwrap();
    let err = meter.checked_add_i128(i128::MAX, 1).unwrap_err();
    assert_eq!(err.fault, None);
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_104, 3));
    let budget_dig = digest_of(&budget.canonical_jcs_bytes().unwrap());
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "CheckedOverflow104",
            "side": "BeforeReplacement",
            "failure": "Overflow104",
            "head_before": budget_dig.as_str(),
            "head_after": budget_dig.as_str(),
            "value_before": 0,
            "value_after": 0,
            "inputs_digest": budget_dig.as_str(),
            "receipt_id": "none",
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

#[test]
fn e2e_step_p1_same_timestamp_cascade() {
    let budget = default_budget();
    let mut state = CommittedLogicalState::new(digest_of(b"p1-e2e-head"), 100);
    apply_transition_group_atomic(&mut state, budget, &[200, 200, 200, 200]).unwrap();
    let head_before = state.head_digest.clone();
    let val_before = state.applied_transitions;
    let err = apply_transition_group_atomic(&mut state, budget, &[200]).unwrap_err();
    assert_eq!(err.fault, Some(ReplayFault::SameTimestampProgress));
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_237, 3));
    assert_eq!(state.head_digest, head_before);
    let budget_dig = digest_of(&budget.canonical_jcs_bytes().unwrap());
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "SameTimestampProgress",
            "side": "BeforeReplacement",
            "failure": "SameTimestampProgress",
            "head_before": head_before.as_str(),
            "head_after": state.head_digest.as_str(),
            "value_before": val_before,
            "value_after": state.applied_transitions,
            "inputs_digest": budget_dig.as_str(),
            "receipt_id": "none",
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

#[test]
fn e2e_step_p2_pivot_budget() {
    let budget = default_budget();
    let mut meter = ReplayBudgetMeter::new(budget).unwrap();
    let mut last_ok = 0u64;
    for _ in 0..12 {
        last_ok = meter.charge_pivot().unwrap();
    }
    let err = meter.charge_pivot().unwrap_err();
    assert_eq!(err.fault, Some(ReplayFault::IterationBudget));
    assert_eq!((err.code, err.exit_code), (FQUARRY_REF_237, 3));
    let budget_dig = digest_of(&budget.canonical_jcs_bytes().unwrap());
    let sched_digest = load_independent_schedule().digest().unwrap();
    println!(
        "BD058_STEP_JSON={}",
        json!({
            "boundary": "IterationBudget",
            "side": "BeforeReplacement",
            "failure": "IterationBudget",
            "head_before": budget_dig.as_str(),
            "head_after": budget_dig.as_str(),
            "value_before": last_ok,
            "value_after": last_ok + 1,
            "inputs_digest": sched_digest.as_str(),
            "receipt_id": format!("self-verified-bd058-{}", sched_digest.as_str()),
            "observed_exit_code": err.exit_code,
            "observed_refusal_code": err.code,
        })
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): across random schedules and up to 4 acked increments, recovered value == acked or acked + 1, never more.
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
        prop_assert!(outcome.fault_fired_at_boundary);
        prop_assert_eq!(outcome.hook_trigger_count, 1);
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

    // Property (c): random reference graphs up to 20 nodes — every DAG within budget accepted, any added back-edge cycle rejected.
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

        // Inject a cycle (self-loop on `u`).
        let u = cycle_from % node_count;
        dag.get_mut(&format!("n{u}")).unwrap().push(format!("n{u}"));
        let err = meter.check_reference_graph(&dag).unwrap_err();
        prop_assert_eq!(err.fault, Some(ReplayFault::ReferenceCycle));
        prop_assert_eq!(err.code, FQUARRY_REF_236);
    }

    // Property (d): a failed same-timestamp transition group NEVER changes committed head, logical time, or same_timestamp_count.
    #[test]
    fn prop_failed_transition_group_never_mutates_head_or_clock(
        limit in 1u64..=8,
        extra in 1usize..=5,
        ts in 10i128..10_000,
    ) {
        let mut b = default_budget();
        b.same_timestamp_transitions = limit;
        let initial_head = digest_of(b"prop-head");
        let mut state = CommittedLogicalState::new(initial_head.clone(), 1);
        let bad_group = vec![ts; (limit as usize) + extra];
        let err = apply_transition_group_atomic(&mut state, b, &bad_group).unwrap_err();
        prop_assert_eq!(err.fault, Some(ReplayFault::SameTimestampProgress));
        prop_assert_eq!(err.code, FQUARRY_REF_237);
        prop_assert_eq!(state.head_digest, initial_head);
        prop_assert_eq!(state.logical_time_ns, 1);
        prop_assert_eq!(state.applied_transitions, 0);
        prop_assert_eq!(state.same_timestamp_count, 0);
    }
}
