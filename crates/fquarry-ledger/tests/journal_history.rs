//! Functional checks for prepared immutable journal prefixes (BD-008).
//!
//! Tips in these tests are selected explicitly by the trusted fixture caller.
//! Preparing, discarding or reopening one does not exercise a fenced live-head
//! publisher, power-loss durability, independent custody or the complete gate.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::frame::frame_digest;
use fquarry_ledger::journal::{
    AppendKind, JournalContext, JournalError, JournalLimits, JournalStore, JournalTip,
    VerifiedJournal,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::ExactU128;

fn context_with(cell: &str, run: &str, world: &str, cut: &str) -> JournalContext {
    JournalContext::new(
        cell,
        SimRunId::new(run).unwrap(),
        SimWorldId::new(world).unwrap(),
        EvidenceCutId::new(cut).unwrap(),
    )
    .unwrap()
}

fn context() -> JournalContext {
    context_with(
        "company:fixture",
        "run:synthetic",
        "world:synthetic",
        "cut:fixture",
    )
}

fn effect(
    occurrence: &str,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
    dry_short_tons: u64,
) -> EffectRequest {
    let body = serde_json::to_vec(&serde_json::json!({
        "event": transition,
        "quantity": dry_short_tons.to_string(),
        "unit": "dry-short-ton",
        "synthetic": true,
    }))
    .unwrap();
    EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new(occurrence).unwrap(),
            effect: DomainEffectKey::new(effect).unwrap(),
            transition: EffectTransitionKey::new(transition).unwrap(),
            phase,
            predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
        },
        &body,
        DecodeBudget::standard(),
    )
    .unwrap()
}

fn reservation(occurrence: &str, quantity: u64) -> EffectRequest {
    effect(
        occurrence,
        "shipment:1",
        "lease:1",
        EffectPhase::Reserved,
        None,
        quantity,
    )
}

fn fulfilment(occurrence: &str, quantity: u64) -> EffectRequest {
    effect(
        occurrence,
        "shipment:1",
        "ticket:1@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        quantity,
    )
}

fn open(root: &Path) -> JournalStore {
    JournalStore::open(root, JournalLimits::default()).unwrap()
}

fn object_path(root: &Path, digest: &WireDigest) -> PathBuf {
    root.join("objects").join(digest.as_str())
}

fn assert_error(error: JournalError, code: &str, exit: u8) {
    assert_eq!((error.code(), error.exit_code()), (code, exit), "{error}");
}

/// Independent fixture accounting: reserve holds stock; fulfilment moves it.
/// The opening 100 st and each expected answer are literals from §33.5/§13.7.
/// This helper is not a production inventory reducer or an authority boundary.
fn fixture_balances(journal: &VerifiedJournal) -> (u64, u64, u64) {
    let mut stock = 100_u64;
    let mut reserved = 0_u64;
    for entry in journal
        .entries()
        .iter()
        .filter(|entry| entry.applies_effect())
    {
        let body: serde_json::Value = serde_json::from_slice(entry.request().body()).unwrap();
        assert_eq!(body["unit"], "dry-short-ton");
        assert_eq!(body["synthetic"], true);
        let quantity = body["quantity"].as_str().unwrap().parse::<u64>().unwrap();
        match entry.request().identity().phase {
            EffectPhase::Reserved => {
                reserved = reserved.checked_add(quantity).unwrap();
                assert!(reserved <= stock);
            }
            EffectPhase::Fulfilled => {
                reserved = reserved.checked_sub(quantity).unwrap();
                stock = stock.checked_sub(quantity).unwrap();
            }
            _ => panic!("fixture only reserves and fulfils synthetic stock"),
        }
    }
    (stock, reserved, stock.checked_sub(reserved).unwrap())
}

#[test]
fn empty_expected_prefix_is_empty_even_when_the_store_contains_other_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let empty = store.verify(&context(), None).unwrap();
    assert!(empty.tip().is_none());
    assert!(empty.entries().is_empty());
    assert_eq!(empty.effect_index().occurrence_count(), 0);
    store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    // Opening a store never invents an authoritative tip from directory contents.
    let empty = open(&root).verify(&context(), None).unwrap();
    assert!(empty.entries().is_empty());
    assert_eq!(fixture_balances(&empty), (100, 0, 100));
}

#[test]
fn retry_preparation_refuses_a_dangling_existing_candidate_without_repair() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("store");
    let store = open(&root);
    let request = reservation("reserve-once", 60);
    let prepared = store
        .prepare(&context(), None, 1, &request, FrameDisposition::Committed)
        .unwrap();
    let verified = store.verify(&context(), Some(&prepared.tip)).unwrap();
    let body = verified.entries()[0].frame().body.clone();
    let path = object_path(&root, &body);
    let quarantine = root.join("quarantined-candidate-body");
    fs::rename(&path, &quarantine).unwrap();
    assert_error(
        store
            .prepare(&context(), None, 1, &request, FrameDisposition::Committed)
            .unwrap_err(),
        "FQUARRY-REF-232",
        8,
    );
    assert!(!path.exists(), "retry repaired missing retained evidence");
    assert!(quarantine.exists());
}

#[test]
fn sixty_ton_reservation_and_fulfilment_replay_after_real_store_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let reserve_request = reservation("reserve:1", 60);
    let reserved = store
        .prepare(
            &context(),
            None,
            1,
            &reserve_request,
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(reserved.kind, AppendKind::Original);
    assert!(reserved.base.is_none());
    assert_eq!(reserved.tip.sequence(), 0);
    assert_eq!(
        fixture_balances(&store.verify(&context(), Some(&reserved.tip)).unwrap()),
        (100, 60, 40)
    );
    drop(store);

    let store = open(&root);
    let fulfil_request = fulfilment("fulfil:1", 60);
    let fulfilled = store
        .prepare(
            &context(),
            Some(&reserved.tip),
            1,
            &fulfil_request,
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(fulfilled.kind, AppendKind::Original);
    assert_eq!(fulfilled.base, Some(reserved.tip.clone()));
    assert_eq!(fulfilled.tip.sequence(), 1);
    drop(store);

    let replay = open(&root)
        .verify(&context(), Some(&fulfilled.tip))
        .unwrap();
    assert_eq!(replay.tip(), Some(&fulfilled.tip));
    assert_eq!(replay.entries().len(), 2);
    assert_eq!(fixture_balances(&replay), (40, 0, 40));
    assert_eq!(replay.effect_index().transition_count(), 2);
    assert_eq!(
        replay
            .effect_index()
            .lookup(&reserve_request.identity().occurrence),
        Some(&reserved.result)
    );
    assert_eq!(
        replay
            .effect_index()
            .lookup(&fulfil_request.identity().occurrence),
        Some(&fulfilled.result)
    );
    for (sequence, entry) in replay.entries().iter().enumerate() {
        assert_eq!(entry.frame().sequence.value(), sequence as u128);
        assert_eq!(entry.recorded_at().sequence, sequence as u64);
        assert!(!entry.is_alias());
        assert!(entry.applies_effect());
    }
}

#[test]
fn exact_retry_does_not_append_and_fresh_retry_persists_an_alias_to_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let exact = store
        .prepare(
            &context(),
            Some(&first.tip),
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Refused,
        )
        .unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_eq!(exact.tip, first.tip);
    assert_eq!(exact.result, first.result);

    let alias = store
        .prepare(
            &context(),
            Some(&first.tip),
            1,
            &reservation("reserve:2", 60),
            FrameDisposition::Refused,
        )
        .unwrap();
    assert_eq!(alias.kind, AppendKind::Alias);
    assert_eq!(alias.tip.sequence(), 1);
    assert_eq!(alias.result, first.result);
    drop(store);

    let store = open(&root);
    let replay = store.verify(&context(), Some(&alias.tip)).unwrap();
    assert_eq!(replay.entries().len(), 2);
    assert_eq!(fixture_balances(&replay), (100, 60, 40));
    let alias_entry = &replay.entries()[1];
    assert!(alias_entry.is_alias());
    assert!(!alias_entry.applies_effect());
    assert_eq!(alias_entry.recorded_at().frame, *alias.tip.digest());
    assert_eq!(alias_entry.recorded_at().sequence, 1);
    assert_eq!(alias_entry.result(), &first.result);
    assert_eq!(
        replay
            .effect_index()
            .lookup(&OccurrenceId::new("reserve:2").unwrap()),
        Some(&first.result)
    );

    // Both retry names remain reads of the original result at the newest tip.
    for occurrence in ["reserve:1", "reserve:2"] {
        let retry = store
            .prepare(
                &context(),
                Some(&alias.tip),
                2,
                &reservation(occurrence, 60),
                FrameDisposition::Committed,
            )
            .unwrap();
        assert_eq!(retry.kind, AppendKind::ExactRetry);
        assert_eq!(retry.tip, alias.tip);
        assert_eq!(retry.result, first.result);
    }
}

/// Review defect (BD-008 #2): an exact retry used to be answered before the writer-epoch check,
/// so epoch 0 or an epoch below the newest frame's got an ACK. Both must refuse 231 (exit 6),
/// and the same retry at the newest frame's epoch stays an exact retry with nothing appended.
#[test]
fn exact_retry_with_zero_or_stale_writer_epoch_is_refused_before_the_retry_is_answered() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            3,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    for stale_epoch in [0, 2] {
        let error = store
            .prepare(
                &context(),
                Some(&first.tip),
                stale_epoch,
                &reservation("reserve:1", 60),
                FrameDisposition::Committed,
            )
            .unwrap_err();
        assert_error(error, "FQUARRY-REF-231", 6);
    }
    let retry = store
        .prepare(
            &context(),
            Some(&first.tip),
            3,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.tip, first.tip);
    assert_eq!(retry.result, first.result);
    let replay = store.verify(&context(), Some(&first.tip)).unwrap();
    assert_eq!(replay.entries().len(), 1);
}

/// Review defect (BD-008 #1): a missing or self predecessor is a predecessor refusal
/// (FQUARRY-REF-231, exit 6), not an integrity failure (232, exit 8), and nothing is published.
#[test]
fn missing_or_self_predecessor_is_refused_231_and_publishes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let missing = fulfilment("fulfil:1", 20);
    let own = effect(
        "fulfil:2",
        "shipment:1",
        "ticket:2@1",
        EffectPhase::Fulfilled,
        Some("ticket:2@1"),
        20,
    );
    for request in [&missing, &own] {
        let error = store
            .prepare(&context(), None, 1, request, FrameDisposition::Committed)
            .unwrap_err();
        assert_error(error, "FQUARRY-REF-231", 6);
    }
    let replay = store.verify(&context(), None).unwrap();
    assert!(replay.entries().is_empty());
}

#[test]
fn duplicate_twenty_ton_ticket_with_fresh_occurrence_leaves_eighty_tons() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let reserved = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 20),
            FrameDisposition::Committed,
        )
        .unwrap();
    let fulfilled = store
        .prepare(
            &context(),
            Some(&reserved.tip),
            1,
            &fulfilment("fulfil:1", 20),
            FrameDisposition::Committed,
        )
        .unwrap();
    let duplicate = store
        .prepare(
            &context(),
            Some(&fulfilled.tip),
            1,
            &fulfilment("fulfil:2", 20),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(duplicate.kind, AppendKind::Alias);
    assert_eq!(duplicate.result, fulfilled.result);
    drop(store);
    let replay = open(&root)
        .verify(&context(), Some(&duplicate.tip))
        .unwrap();
    assert_eq!(replay.entries().len(), 3);
    assert_eq!(
        replay
            .entries()
            .iter()
            .filter(|entry| entry.applies_effect())
            .count(),
        2
    );
    assert_eq!(fixture_balances(&replay), (80, 0, 80));
    assert_eq!(replay.effect_index().occurrence_count(), 3);
    assert_eq!(replay.effect_index().transition_count(), 2);
}

#[test]
fn changed_original_or_alias_occurrence_and_changed_transition_all_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let alias = store
        .prepare(
            &context(),
            Some(&first.tip),
            1,
            &reservation("reserve:2", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let changed_effect = effect(
        "reserve:2",
        "shipment:other",
        "lease:other",
        EffectPhase::Reserved,
        None,
        60,
    );
    for changed in [
        reservation("reserve:1", 61),
        reservation("reserve:2", 61),
        reservation("reserve:3", 61),
        changed_effect,
    ] {
        assert_error(
            store
                .prepare(
                    &context(),
                    Some(&alias.tip),
                    1,
                    &changed,
                    FrameDisposition::Committed,
                )
                .unwrap_err(),
            "FQUARRY-REF-306",
            6,
        );
    }
    let replay = store.verify(&context(), Some(&alias.tip)).unwrap();
    assert_eq!(replay.entries().len(), 2);
    assert_eq!(fixture_balances(&replay), (100, 60, 40));
}

#[test]
fn refused_attempt_can_be_followed_by_admission_without_rewriting_its_history() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let refused = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:refused", 20),
            FrameDisposition::Refused,
        )
        .unwrap();
    let admitted = store
        .prepare(
            &context(),
            Some(&refused.tip),
            1,
            &reservation("reserve:admitted", 20),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(admitted.kind, AppendKind::Original);
    drop(store);
    let store = open(&root);
    let replay = store.verify(&context(), Some(&admitted.tip)).unwrap();
    assert!(!replay.entries()[0].applies_effect());
    assert!(replay.entries()[1].applies_effect());
    assert_eq!(fixture_balances(&replay), (100, 20, 80));
    assert_eq!(replay.effect_index().transition_count(), 1);
    assert_eq!(
        replay
            .effect_index()
            .lookup(&OccurrenceId::new("reserve:refused").unwrap()),
        Some(&refused.result)
    );
    let retry = store
        .prepare(
            &context(),
            Some(&admitted.tip),
            1,
            &reservation("reserve:refused", 20),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result.disposition, FrameDisposition::Refused);
    assert_eq!(retry.tip, admitted.tip);
}

#[test]
fn discarded_prepared_suffix_cannot_change_an_explicitly_selected_prior_tip() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let reserved = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let unselected = store
        .prepare(
            &context(),
            Some(&reserved.tip),
            1,
            &fulfilment("fulfil:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let suffix = store.verify(&context(), Some(&unselected.tip)).unwrap();
    let suffix_body = suffix.entries()[1].frame().body.clone();
    drop(store);

    // Preserve the unselected bytes under another name: they are not authoritative.
    let path = object_path(&root, &suffix_body);
    fs::rename(&path, path.with_extension("quarantined")).unwrap();
    let store = open(&root);
    let prior = store.verify(&context(), Some(&reserved.tip)).unwrap();
    assert_eq!(prior.entries().len(), 1);
    assert_eq!(fixture_balances(&prior), (100, 60, 40));
    assert_error(
        store.verify(&context(), Some(&unselected.tip)).unwrap_err(),
        "FQUARRY-REF-232",
        8,
    );
    // This is immutable-prefix isolation, not a live head-replacement crash test.
}

#[test]
fn missing_and_corrupted_committed_frames_and_bodies_are_refused_after_reopen() {
    for target_body in [false, true] {
        for missing in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("ledger");
            let store = open(&root);
            let first = store
                .prepare(
                    &context(),
                    None,
                    1,
                    &reservation("reserve:1", 60),
                    FrameDisposition::Committed,
                )
                .unwrap();
            let replay = store.verify(&context(), Some(&first.tip)).unwrap();
            let digest = if target_body {
                replay.entries()[0].frame().body.clone()
            } else {
                first.tip.digest().clone()
            };
            drop(store);
            let path = object_path(&root, &digest);
            if missing {
                fs::rename(&path, path.with_extension("quarantined")).unwrap();
            } else {
                let mut bytes = fs::read(&path).unwrap();
                let last = bytes.len() - 1;
                bytes[last] ^= 1;
                fs::write(&path, bytes).unwrap();
            }
            assert_error(
                open(&root)
                    .verify(&context(), Some(&first.tip))
                    .unwrap_err(),
                "FQUARRY-REF-232",
                8,
            );
        }
    }
}

#[test]
fn trusted_context_checks_cell_run_world_and_evidence_cut() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    for wrong in [
        context_with(
            "company:other",
            "run:synthetic",
            "world:synthetic",
            "cut:fixture",
        ),
        context_with(
            "company:fixture",
            "run:other",
            "world:synthetic",
            "cut:fixture",
        ),
        context_with(
            "company:fixture",
            "run:synthetic",
            "world:other",
            "cut:fixture",
        ),
        context_with(
            "company:fixture",
            "run:synthetic",
            "world:synthetic",
            "cut:other",
        ),
    ] {
        assert_error(
            store.verify(&wrong, Some(&first.tip)).unwrap_err(),
            "FQUARRY-REF-231",
            6,
        );
        assert_error(
            store
                .prepare(
                    &wrong,
                    Some(&first.tip),
                    1,
                    &fulfilment("fulfil:1", 60),
                    FrameDisposition::Committed,
                )
                .unwrap_err(),
            "FQUARRY-REF-231",
            6,
        );
    }
}

#[test]
fn replay_limits_bound_frames_total_bytes_payload_and_semantics() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let second = store
        .prepare(
            &context(),
            Some(&first.tip),
            1,
            &fulfilment("fulfil:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    drop(store);

    let frames = JournalLimits {
        max_frames: 1,
        ..JournalLimits::default()
    };
    let bytes = JournalLimits {
        max_replay_bytes: 1,
        ..JournalLimits::default()
    };
    let mut frame = JournalLimits::default();
    frame.frame.max_encoded_bytes = 32;
    let mut payload = JournalLimits::default();
    payload.payload.max_encoded_bytes = 1;
    let mut semantics = JournalLimits::default();
    semantics.semantics.max_encoded_bytes = 1;
    for limits in [frames, bytes, frame, payload, semantics] {
        let reader = JournalStore::open(&root, limits).unwrap();
        assert_error(
            reader.verify(&context(), Some(&second.tip)).unwrap_err(),
            "FQUARRY-REF-236",
            8,
        );
    }

    let reader = JournalStore::open(&root, frames).unwrap();
    // Even a full prefix budget allows a read-only exact retry at that prefix.
    let exact = reader
        .prepare(
            &context(),
            Some(&first.tip),
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_error(
        reader
            .prepare(
                &context(),
                Some(&first.tip),
                1,
                &fulfilment("fulfil:2", 60),
                FrameDisposition::Committed,
            )
            .unwrap_err(),
        "FQUARRY-REF-236",
        8,
    );
}

#[test]
fn preparation_rechecks_requests_against_its_own_semantic_budget() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let mut limits = JournalLimits::default();
    limits.semantics.max_encoded_bytes = 16;
    let store = JournalStore::open(&root, limits).unwrap();
    let larger_request = reservation("reserve:1", 60);
    assert_error(
        store
            .prepare(
                &context(),
                None,
                1,
                &larger_request,
                FrameDisposition::Committed,
            )
            .unwrap_err(),
        "FQUARRY-REF-236",
        8,
    );
    assert!(store.verify(&context(), None).unwrap().entries().is_empty());
}

#[test]
fn epoch_monotonicity_is_enforced_without_claiming_a_writer_fence() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            2,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    for epoch in [0, 1] {
        assert_error(
            store
                .prepare(
                    &context(),
                    Some(&first.tip),
                    epoch,
                    &fulfilment("fulfil:1", 60),
                    FrameDisposition::Committed,
                )
                .unwrap_err(),
            "FQUARRY-REF-231",
            6,
        );
    }
    let advanced = store
        .prepare(
            &context(),
            Some(&first.tip),
            3,
            &fulfilment("fulfil:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(
        fixture_balances(&store.verify(&context(), Some(&advanced.tip)).unwrap()),
        (40, 0, 40)
    );
}

#[test]
fn well_hashed_frames_cannot_hide_sequence_gaps_or_epoch_regressions() {
    for mutate_epoch in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ledger");
        let store = open(&root);
        let first = store
            .prepare(
                &context(),
                None,
                2,
                &reservation("reserve:1", 60),
                FrameDisposition::Committed,
            )
            .unwrap();
        let second = store
            .prepare(
                &context(),
                Some(&first.tip),
                3,
                &fulfilment("fulfil:1", 60),
                FrameDisposition::Committed,
            )
            .unwrap();
        let replay = store.verify(&context(), Some(&second.tip)).unwrap();
        let mut frame = replay.entries()[1].frame().clone();
        if mutate_epoch {
            frame.epoch = ExactU128(1);
        } else {
            frame.sequence = ExactU128(2);
        }
        // The attacker recomputes both CRC and digest. Chain semantics must still fail.
        let encoded = frame.encode(JournalLimits::default().frame).unwrap();
        let digest = frame_digest(&encoded).unwrap();
        fs::write(object_path(&root, &digest), &encoded).unwrap();
        let tampered = JournalTip::new(digest, if mutate_epoch { 1 } else { 2 });
        assert_error(
            store.verify(&context(), Some(&tampered)).unwrap_err(),
            "FQUARRY-REF-232",
            8,
        );
        // Invalid unreferenced data never rewrites the valid independently selected prefix.
        assert_eq!(
            fixture_balances(&store.verify(&context(), Some(&second.tip)).unwrap()),
            (40, 0, 40)
        );
    }
}

#[test]
fn supplied_tip_sequence_must_match_its_content_addressed_frame() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("ledger");
    let store = open(&root);
    let first = store
        .prepare(
            &context(),
            None,
            1,
            &reservation("reserve:1", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let wrong = JournalTip::new(first.tip.digest().clone(), 1);
    assert_error(
        store.verify(&context(), Some(&wrong)).unwrap_err(),
        "FQUARRY-REF-232",
        8,
    );
}

#[test]
fn well_hashed_alias_payloads_cannot_reapply_or_retarget_an_effect() {
    for mutation in 0..5 {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ledger");
        let store = open(&root);
        let first = store
            .prepare(
                &context(),
                None,
                1,
                &reservation("reserve:1", 60),
                FrameDisposition::Committed,
            )
            .unwrap();
        let alias = store
            .prepare(
                &context(),
                Some(&first.tip),
                1,
                &reservation("reserve:2", 60),
                FrameDisposition::Committed,
            )
            .unwrap();
        let replay = store.verify(&context(), Some(&alias.tip)).unwrap();
        let mut frame = replay.entries()[1].frame().clone();
        let raw = fs::read(object_path(&root, &frame.body)).unwrap();
        let mut payload: serde_json::Value = serde_json::from_slice(&raw).unwrap();
        match mutation {
            // Reclassifying an alias as a new original would double-debit stock.
            0 => payload["original"] = serde_json::Value::Null,
            1 => payload["original"]["sequence"] = serde_json::json!("99"),
            2 => payload["original"]["frame"] = serde_json::json!("a".repeat(64)),
            3 => {
                let semantics = payload["semantics"].as_str().unwrap();
                payload["semantics"] = serde_json::json!(format!(" {semantics} "));
            }
            4 => {
                frame.identity.as_mut().unwrap().occurrence =
                    OccurrenceId::new("reserve:1").unwrap();
            }
            _ => unreachable!(),
        }
        let body =
            fquarry_wire::canonical::to_jcs_bytes(&payload, JournalLimits::default().payload)
                .unwrap();
        frame.body = frame_digest(&body).unwrap();
        frame.body_bytes = ExactU128(body.len() as u128);
        fs::write(object_path(&root, &frame.body), &body).unwrap();
        let encoded = frame.encode(JournalLimits::default().frame).unwrap();
        let digest = frame_digest(&encoded).unwrap();
        fs::write(object_path(&root, &digest), &encoded).unwrap();
        let tampered = JournalTip::new(digest, 1);
        assert_error(
            store.verify(&context(), Some(&tampered)).unwrap_err(),
            "FQUARRY-REF-232",
            8,
        );
        assert_eq!(
            fixture_balances(&store.verify(&context(), Some(&alias.tip)).unwrap()),
            (100, 60, 40)
        );
    }
}

#[test]
fn evidence_cuts_use_recorded_positions_including_aliases_and_exclude_other_forks() {
    use fquarry_core::ids::{SiteCalendarId, WitnessRef};
    use fquarry_core::time::{
        AvailabilityBound, CutCompleteness, Eligibility, EvidenceCut, EvidenceCutFields,
        ExclusionReason, HalfOpenInterval, JournalPosition, TemporalStamp,
    };
    use fquarry_wire::exact::PosixNanos;

    let dir = tempfile::tempdir().unwrap();
    let store = open(&dir.path().join("journal"));
    let ctx = context();
    let original = store
        .prepare(
            &ctx,
            None,
            1,
            &reservation("one", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let alias = store
        .prepare(
            &ctx,
            Some(&original.tip),
            1,
            &reservation("retry", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    let fork = store
        .prepare(
            &ctx,
            Some(&original.tip),
            1,
            &fulfilment("ship", 60),
            FrameDisposition::Committed,
        )
        .unwrap();
    assert_eq!(alias.tip.sequence(), fork.tip.sequence());
    assert_ne!(alias.tip.digest(), fork.tip.digest());
    let verified = store.verify(&ctx, Some(&alias.tip)).unwrap();
    let witnessed = |t| AvailabilityBound::Witnessed {
        at: PosixNanos(t),
        witness: WitnessRef::new("w").unwrap(),
    };
    let fields = EvidenceCutFields {
        world: ctx.world().clone(),
        valid_at: PosixNanos(10),
        known_at: witnessed(20),
        recorded_head: alias.tip.digest().clone(),
        calendar: SiteCalendarId::new("fixture-calendar").unwrap(),
        source_cut: WireDigest::parse_hex(&"3".repeat(64)).unwrap(),
        completeness: CutCompleteness::Unknown,
    };
    let cut = EvidenceCut::new(fields.clone()).unwrap();
    let view = verified.bind_evidence_cut(&cut).unwrap();
    let stamp = |tip: &JournalTip| TemporalStamp {
        valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(11)).unwrap(),
        observed_at: PosixNanos(9),
        first_available: witnessed(20),
        recorded_at: JournalPosition {
            sequence: ExactU128(u128::from(tip.sequence())),
            frame: tip.digest().clone(),
        },
    };
    for tip in [&original.tip, &alias.tip] {
        assert_eq!(
            view.eligibility(&stamp(tip)).unwrap(),
            Eligibility::Included
        );
    }
    assert_eq!(
        view.eligibility(&stamp(&fork.tip)).unwrap(),
        Eligibility::Excluded(ExclusionReason::NotRecordedAtHead)
    );
    let late = TemporalStamp {
        first_available: witnessed(21),
        ..stamp(&alias.tip)
    };
    assert_eq!(
        view.eligibility(&late).unwrap(),
        Eligibility::Excluded(ExclusionReason::NotYetAvailable)
    );
    assert_eq!(
        cut.require_complete().unwrap_err().code(),
        "FQUARRY-REF-309"
    );
    let foreign = EvidenceCut::new(EvidenceCutFields {
        world: context_with(
            "company:fixture",
            "other-run",
            "world:synthetic",
            "cut:fixture",
        )
        .world()
        .clone(),
        ..fields.clone()
    })
    .unwrap();
    let wrong_head = EvidenceCut::new(EvidenceCutFields {
        recorded_head: fork.tip.digest().clone(),
        ..fields
    })
    .unwrap();
    for invalid in [&foreign, &wrong_head] {
        assert!(
            matches!(verified.bind_evidence_cut(invalid), Err(e) if e.code() == "FQUARRY-REF-205")
        );
    }
    let empty = store.verify(&ctx, None).unwrap();
    assert!(matches!(empty.bind_evidence_cut(&cut), Err(e) if e.code() == "FQUARRY-REF-205"));
}
