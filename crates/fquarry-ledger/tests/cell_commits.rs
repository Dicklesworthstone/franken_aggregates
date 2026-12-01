//! Actual local fenced publication on synthetic data (BD-008).
//!
//! These controls do not qualify a filesystem/device durability profile or prove
//! power-loss recovery. Fault-point publication tests belong to cell.rs.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, mpsc};
use std::time::Duration;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::CasError;
use fquarry_ledger::cell::{Cell, CellError, RecoverySelection};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{
    AppendKind, JournalContext, JournalError, JournalLimits, JournalTip, VerifiedJournal,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::ExactU128;
use serde::Deserialize;

fn context() -> JournalContext {
    JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:fixture").unwrap(),
        SimWorldId::new("world:fixture").unwrap(),
        EvidenceCutId::new("cut:fixture").unwrap(),
    )
    .unwrap()
}

fn open(root: &Path) -> Cell {
    Cell::open(root, context(), JournalLimits::default()).unwrap()
}

fn request(
    occurrence: &str,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
    quantity: u64,
) -> EffectRequest {
    let body = serde_json::to_vec(&serde_json::json!({
        "event": transition,
        "quantity": quantity.to_string(),
        "unit": "dry-short-ton",
        "synthetic": true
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

fn reserve(occurrence: &str, quantity: u64) -> EffectRequest {
    request(
        occurrence,
        "shipment:1",
        "lease:1",
        EffectPhase::Reserved,
        None,
        quantity,
    )
}

fn fulfil(occurrence: &str, quantity: u64) -> EffectRequest {
    request(
        occurrence,
        "shipment:1",
        "ticket:1@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        quantity,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Quantity {
    event: String,
    quantity: ExactU128,
    unit: String,
    synthetic: bool,
}

/// A checked single-product synthetic domain adapter. The independent expected
/// answers below are 100 - 60 = 40, and 100 - 20 = 80 dry short tons.
struct Inventory {
    stock: u64,
    reservations: BTreeMap<DomainEffectKey, u64>,
}

impl Inventory {
    fn from_journal(journal: &VerifiedJournal) -> Result<Self, JournalError> {
        let mut inventory = Self {
            stock: 100,
            reservations: BTreeMap::new(),
        };
        for entry in journal
            .entries()
            .iter()
            .filter(|entry| entry.applies_effect())
        {
            if !inventory.apply(entry.request())? {
                return Err(CasError::Integrity("recorded synthetic effect is infeasible").into());
            }
        }
        Ok(inventory)
    }

    fn summary(&self) -> Result<(u64, u64, u64), JournalError> {
        let reserved = self
            .reservations
            .values()
            .try_fold(0_u64, |sum, quantity| sum.checked_add(*quantity))
            .ok_or(CasError::Integrity("synthetic reserved quantity overflow"))?;
        let free = self
            .stock
            .checked_sub(reserved)
            .ok_or(CasError::Integrity("synthetic reservations exceed stock"))?;
        Ok((self.stock, reserved, free))
    }

    fn apply(&mut self, request: &EffectRequest) -> Result<bool, JournalError> {
        let payload: Quantity = serde_json::from_slice(request.body())
            .map_err(|_| CasError::Integrity("invalid synthetic quantity body"))?;
        if payload.unit != "dry-short-ton"
            || !payload.synthetic
            || payload.event != request.identity().transition.as_str()
        {
            return Err(CasError::Integrity("synthetic quantity basis or event changed").into());
        }
        let quantity = u64::try_from(payload.quantity.value())
            .map_err(|_| CasError::Integrity("synthetic quantity exceeds u64"))?;
        if quantity == 0 {
            return Ok(false);
        }
        let effect = &request.identity().effect;
        match request.identity().phase {
            EffectPhase::Reserved => {
                if self.reservations.contains_key(effect) || quantity > self.summary()?.2 {
                    return Ok(false);
                }
                self.reservations.insert(effect.clone(), quantity);
            }
            EffectPhase::Fulfilled => {
                let Some(reserved) = self.reservations.get(effect).copied() else {
                    return Ok(false);
                };
                let Some(residual) = reserved.checked_sub(quantity) else {
                    return Ok(false);
                };
                let Some(stock) = self.stock.checked_sub(quantity) else {
                    return Ok(false);
                };
                self.stock = stock;
                if residual == 0 {
                    self.reservations.remove(effect);
                } else {
                    self.reservations.insert(effect.clone(), residual);
                }
            }
            _ => return Err(CasError::Integrity("unsupported synthetic phase").into()),
        }
        Ok(true)
    }
}

fn admit(
    journal: &VerifiedJournal,
    request: &EffectRequest,
) -> Result<FrameDisposition, JournalError> {
    let mut inventory = Inventory::from_journal(journal)?;
    Ok(if inventory.apply(request)? {
        FrameDisposition::Committed
    } else {
        FrameDisposition::Refused
    })
}

fn summary(cell: &Cell) -> (u64, u64, u64) {
    Inventory::from_journal(&cell.read().unwrap())
        .unwrap()
        .summary()
        .unwrap()
}

fn assert_error(error: CellError, code: &str, exit: u8) {
    assert_eq!((error.code(), error.exit_code()), (code, exit), "{error}");
}

#[test]
fn sixty_tons_are_admitted_once_and_the_active_head_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    assert!(cell.read().unwrap().tip().is_none());
    let mut writer = cell.claim_writer().unwrap();
    let reserved = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    assert_eq!(reserved.kind, AppendKind::Original);
    assert_eq!(reserved.result.disposition, FrameDisposition::Committed);
    assert_eq!(summary(&cell), (100, 60, 40));
    let fulfilled = writer
        .commit(Some(&reserved.tip), &fulfil("fulfil:1", 60), admit)
        .unwrap();
    assert_eq!(fulfilled.result.disposition, FrameDisposition::Committed);
    assert_eq!(summary(&cell), (40, 0, 40));
    assert!(!writer.is_suspended());
    drop(writer);
    drop(cell);

    let reopened = open(&root);
    let journal = reopened.read().unwrap();
    assert_eq!(journal.tip(), Some(&fulfilled.tip));
    assert_eq!(journal.entries().len(), 2);
    assert_eq!(journal.effect_index().transition_count(), 2);
    assert_eq!(
        journal
            .effect_index()
            .lookup(&OccurrenceId::new("fulfil:1").unwrap()),
        Some(&fulfilled.result)
    );
    assert_eq!(summary(&reopened), (40, 0, 40));
}

#[test]
fn current_writer_retries_bypass_admission_and_ignore_a_stale_expected_head() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let reserved = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    let fulfilled = writer
        .commit(Some(&reserved.tip), &fulfil("fulfil:1", 60), admit)
        .unwrap();

    let exact = writer
        .commit(None, &reserve("reserve:1", 60), |_, _| {
            panic!("exact retry called admission")
        })
        .unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_eq!(exact.result, reserved.result);
    assert_eq!(exact.tip, fulfilled.tip);
    let alias = writer
        .commit(None, &fulfil("fulfil:2", 60), |_, _| {
            panic!("alias retry called admission")
        })
        .unwrap();
    assert_eq!(alias.kind, AppendKind::Alias);
    assert_eq!(alias.result, fulfilled.result);
    assert_eq!(alias.tip.sequence(), 2);
    assert_eq!(summary(&cell), (40, 0, 40));
    drop(writer);
    drop(cell);

    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let retry = writer
        .commit(Some(&reserved.tip), &fulfil("fulfil:2", 60), |_, _| {
            panic!("reopened alias occurrence called admission")
        })
        .unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.tip, alias.tip);
    assert_eq!(retry.result, fulfilled.result);
    let journal = cell.read().unwrap();
    assert_eq!(journal.entries().len(), 3);
    assert_eq!(
        journal
            .entries()
            .iter()
            .filter(|entry| entry.applies_effect())
            .count(),
        2
    );
    assert!(journal.entries()[2].is_alias());
    assert_eq!(journal.effect_index().occurrence_count(), 3);
}

#[test]
fn duplicate_twenty_ton_ticket_under_fresh_occurrence_leaves_eighty_tons() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let reserved = writer
        .commit(None, &reserve("reserve:1", 20), admit)
        .unwrap();
    let fulfilled = writer
        .commit(Some(&reserved.tip), &fulfil("fulfil:1", 20), admit)
        .unwrap();
    let duplicate = writer
        .commit(Some(&fulfilled.tip), &fulfil("fulfil:2", 20), |_, _| {
            panic!("duplicate ticket entered the reducer")
        })
        .unwrap();
    assert_eq!(duplicate.kind, AppendKind::Alias);
    assert_eq!(duplicate.result, fulfilled.result);
    assert_eq!(summary(&cell), (80, 0, 80));
    assert_eq!(cell.read().unwrap().effect_index().transition_count(), 2);
}

#[test]
fn changed_original_alias_or_transition_content_conflicts_before_admission() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let first = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    let alias = writer
        .commit(Some(&first.tip), &reserve("reserve:2", 60), admit)
        .unwrap();
    for changed in [
        reserve("reserve:1", 61),
        reserve("reserve:2", 61),
        reserve("reserve:3", 61),
        request(
            "reserve:2",
            "shipment:other",
            "lease:other",
            EffectPhase::Reserved,
            None,
            20,
        ),
    ] {
        assert_error(
            writer
                .commit(Some(&alias.tip), &changed, |_, _| {
                    panic!("conflict called admission")
                })
                .expect_err("changed identity must refuse"),
            "FQUARRY-REF-306",
            6,
        );
    }
    assert_eq!(cell.read().unwrap().tip(), Some(&alias.tip));
    assert_eq!(summary(&cell), (100, 60, 40));
}

#[test]
fn new_requests_require_the_current_head_and_share_its_resource_balance() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let first = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    let competing = request(
        "reserve:other",
        "shipment:other",
        "lease:other",
        EffectPhase::Reserved,
        None,
        60,
    );
    let wrong = JournalTip::new(first.tip.digest().clone(), first.tip.sequence() + 1);
    for expected in [None, Some(&wrong)] {
        assert_error(
            writer
                .commit(expected, &competing, |_, _| {
                    panic!("stale head called admission")
                })
                .expect_err("stale head must refuse"),
            "FQUARRY-REF-231",
            6,
        );
    }
    // At the correct fresh cut, the second 60-st request sees only 40 free.
    let refused = writer.commit(Some(&first.tip), &competing, admit).unwrap();
    assert_eq!(refused.result.disposition, FrameDisposition::Refused);
    assert_eq!(refused.kind, AppendKind::Original);
    assert_eq!(summary(&cell), (100, 60, 40));
    let journal = cell.read().unwrap();
    assert_eq!(journal.entries().len(), 2);
    assert_eq!(journal.effect_index().transition_count(), 1);
    assert!(!journal.entries()[1].applies_effect());
}

#[test]
fn a_new_writer_epoch_fences_old_writers_including_their_exact_retries() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let first_handle = open(&root);
    let mut old_writer = first_handle.claim_writer().unwrap();
    let reserved = old_writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    let second_handle = open(&root);
    let mut new_writer = second_handle.claim_writer().unwrap();
    assert!(new_writer.epoch() > old_writer.epoch());
    assert_eq!(first_handle.read().unwrap().tip(), Some(&reserved.tip));
    for request in [reserve("reserve:1", 60), fulfil("fulfil:1", 60)] {
        assert_error(
            old_writer
                .commit(Some(&reserved.tip), &request, |_, _| {
                    panic!("fenced writer called admission")
                })
                .expect_err("stale writer epoch must refuse"),
            "FQUARRY-REF-231",
            6,
        );
    }
    let fulfilled = new_writer
        .commit(Some(&reserved.tip), &fulfil("fulfil:1", 60), admit)
        .unwrap();
    assert_eq!(first_handle.read().unwrap().tip(), Some(&fulfilled.tip));
    assert_eq!(summary(&first_handle), (40, 0, 40));
}

#[test]
fn original_refusal_is_retained_when_a_fresh_attempt_is_later_admitted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let held = writer
        .commit(None, &reserve("reserve:held", 60), |_, _| {
            Ok(FrameDisposition::Refused)
        })
        .unwrap();
    assert_eq!(summary(&cell), (100, 0, 100));
    let admitted = writer
        .commit(Some(&held.tip), &reserve("reserve:admitted", 60), admit)
        .unwrap();
    assert_eq!(admitted.kind, AppendKind::Original);
    assert_eq!(admitted.result.disposition, FrameDisposition::Committed);
    let retry = writer
        .commit(None, &reserve("reserve:held", 60), |_, _| {
            panic!("historical refusal readmission")
        })
        .unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result, held.result);
    assert_eq!(retry.tip, admitted.tip);
    assert_eq!(summary(&cell), (100, 60, 40));
}

#[test]
fn missing_or_corrupt_durable_controls_are_never_reinitialized() {
    for name in ["LOCK", "HEAD", "CONTEXT", "FENCE"] {
        for missing in [false, true] {
            if name == "LOCK" && !missing {
                continue;
            }
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("cell");
            let cell = open(&root);
            let mut writer = cell.claim_writer().unwrap();
            writer
                .commit(None, &reserve("reserve:1", 60), admit)
                .unwrap();
            drop(writer);
            let path = root.join(name);
            if missing {
                fs::rename(&path, path.with_extension("quarantined")).unwrap();
            } else {
                fs::write(&path, b"corrupt synthetic control bytes\n").unwrap();
            }
            assert_error(
                cell.read().expect_err("damaged control must block reads"),
                "FQUARRY-REF-232",
                8,
            );
            assert_error(
                Cell::open(&root, context(), JournalLimits::default())
                    .expect_err("reopen must not recreate a missing control"),
                "FQUARRY-REF-232",
                8,
            );
            if missing {
                assert!(!path.exists(), "reopen silently reconstructed {name}");
            } else {
                assert_eq!(
                    fs::read(path).unwrap(),
                    b"corrupt synthetic control bytes\n"
                );
            }
        }
    }
}

#[test]
fn reopening_under_another_context_cannot_change_the_existing_cell() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let committed = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    let wrong = JournalContext::new(
        "company:other",
        SimRunId::new("run:fixture").unwrap(),
        SimWorldId::new("world:fixture").unwrap(),
        EvidenceCutId::new("cut:fixture").unwrap(),
    )
    .unwrap();
    assert_error(
        Cell::open(&root, wrong, JournalLimits::default())
            .expect_err("context mismatch must refuse"),
        "FQUARRY-REF-231",
        6,
    );
    assert_eq!(cell.read().unwrap().tip(), Some(&committed.tip));
    assert_eq!(summary(&cell), (100, 60, 40));
}

#[test]
fn independent_handles_cannot_both_admit_competing_requests_from_one_head() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let barrier = Arc::new(Barrier::new(3));
    let calls = Arc::new(AtomicUsize::new(0));
    let results = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for index in 0..2 {
            let root = root.clone();
            let barrier = Arc::clone(&barrier);
            let calls = Arc::clone(&calls);
            handles.push(scope.spawn(move || {
                let independent = open(&root);
                let request = request(
                    &format!("attempt:{index}"),
                    &format!("shipment:{index}"),
                    &format!("lease:{index}"),
                    EffectPhase::Reserved,
                    None,
                    60,
                );
                barrier.wait();
                let mut writer = independent.claim_writer().unwrap();
                writer.commit(None, &request, |journal, request| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    admit(journal, request)
                })
            }));
        }
        barrier.wait();
        handles
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    for error in results.into_iter().filter_map(Result::err) {
        assert_error(error, "FQUARRY-REF-231", 6);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(summary(&cell), (100, 60, 40));
    let journal = cell.read().unwrap();
    assert_eq!(journal.entries().len(), 1);
    assert_eq!(journal.effect_index().transition_count(), 1);
}

#[test]
fn a_reader_waits_for_locked_admission_and_observes_the_complete_committed_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let initial = open(&root);
    let reader_cell = open(&root);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let write_root = root.clone();
    let writing = std::thread::spawn(move || {
        let cell = open(&write_root);
        let mut writer = cell.claim_writer().unwrap();
        writer.commit(None, &reserve("reserve:1", 60), |journal, request| {
            entered_tx
                .send(())
                .map_err(|_| CasError::Integrity("fixture entry channel closed"))?;
            release_rx
                .recv_timeout(Duration::from_secs(10))
                .map_err(|_| CasError::Integrity("fixture release channel timed out"))?;
            admit(journal, request)
        })
    });
    entered_rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let (read_tx, read_rx) = mpsc::channel();
    let reading = std::thread::spawn(move || {
        let result = reader_cell.read();
        read_tx.send(result).unwrap();
    });
    let early = read_rx.recv_timeout(Duration::from_millis(100));
    // Release before asserting so an assertion failure cannot strand the writer.
    release_tx.send(()).unwrap();
    let committed = writing.join().unwrap().unwrap();
    let waited = matches!(&early, Err(mpsc::RecvTimeoutError::Timeout));
    let observed = match early {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            read_rx.recv_timeout(Duration::from_secs(10)).unwrap()
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("reader channel disconnected"),
    }
    .unwrap();
    reading.join().unwrap();
    assert!(
        waited,
        "reader returned before the locked admission completed"
    );
    assert_eq!(observed.tip(), Some(&committed.tip));
    assert_eq!(observed.entries().len(), 1);
    assert_eq!(
        Inventory::from_journal(&observed)
            .unwrap()
            .summary()
            .unwrap(),
        (100, 60, 40)
    );
    assert_eq!(initial.read().unwrap().tip(), Some(&committed.tip));
}

#[test]
fn recovery_without_a_pending_commit_keeps_the_current_verified_head() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let reserved = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    drop(writer);
    let recovery = cell.recover().unwrap();
    assert_eq!(recovery.selection, RecoverySelection::NoPending);
    assert_eq!(recovery.tip, Some(reserved.tip.clone()));
    assert_eq!(cell.read().unwrap().tip(), Some(&reserved.tip));
    assert_eq!(summary(&cell), (100, 60, 40));
}

#[test]
fn partial_fulfilments_share_the_residual_and_retries_never_consume_it_again() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let reserved = writer
        .commit(None, &reserve("reserve:1", 60), admit)
        .unwrap();
    let first_ticket = request(
        "fulfil:25",
        "shipment:1",
        "ticket:25@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        25,
    );
    let first = writer
        .commit(Some(&reserved.tip), &first_ticket, admit)
        .unwrap();
    assert_eq!(summary(&cell), (75, 35, 40));
    let first_alias = request(
        "fulfil:25-retry",
        "shipment:1",
        "ticket:25@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        25,
    );
    let alias = writer
        .commit(Some(&first.tip), &first_alias, |_, _| {
            panic!("partial alias entered admission")
        })
        .unwrap();
    assert_eq!(alias.kind, AppendKind::Alias);
    assert_eq!(alias.result, first.result);
    assert_eq!(summary(&cell), (75, 35, 40));

    let excessive_ticket = request(
        "fulfil:40",
        "shipment:1",
        "ticket:40@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        40,
    );
    let refused = writer
        .commit(Some(&alias.tip), &excessive_ticket, admit)
        .unwrap();
    assert_eq!(refused.result.disposition, FrameDisposition::Refused);
    assert_eq!(summary(&cell), (75, 35, 40));
    let final_ticket = request(
        "fulfil:35",
        "shipment:1",
        "ticket:35@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        35,
    );
    let final_part = writer
        .commit(Some(&refused.tip), &final_ticket, admit)
        .unwrap();
    assert_eq!(final_part.result.disposition, FrameDisposition::Committed);
    assert_eq!(summary(&cell), (40, 0, 40));
    let exact = writer
        .commit(Some(&first.tip), &first_ticket, |_, _| {
            panic!("partial exact retry entered admission")
        })
        .unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_eq!(exact.result, first.result);
    assert_eq!(exact.tip, final_part.tip);
    let journal = cell.read().unwrap();
    assert_eq!(journal.entries().len(), 5);
    assert_eq!(journal.effect_index().transition_count(), 3);
    assert_eq!(summary(&cell), (40, 0, 40));
}

mod read_cuts {
    use super::*;
    use fquarry_core::ids::{GapSetRef, SupportId, WitnessRef};
    use fquarry_core::time::{AvailabilityBound, CutCompleteness};
    use fquarry_ledger::read_cut::{
        CutSelector, FreshnessLimits, HeadObservations, ObservationFreshness, ReadCutRequest,
        ReadDegradation, ReadPurpose, SupportObservation,
    };
    use fquarry_wire::exact::PosixNanos;

    fn witnessed(ns: i128) -> AvailabilityBound {
        AvailabilityBound::Witnessed {
            at: PosixNanos(ns),
            witness: WitnessRef::new("synthetic:clock").unwrap(),
        }
    }

    fn inputs(tip: Option<JournalTip>) -> (ReadCutRequest, HeadObservations, SupportId) {
        let id = SupportId::new("synthetic:scale").unwrap();
        let request = ReadCutRequest {
            selector: CutSelector::Active,
            purpose: ReadPurpose::CurrentDecision,
            required: BTreeMap::from([(
                id.clone(),
                Some(FreshnessLimits {
                    max_age_ns: 12,
                    max_processing_lag_ns: 3,
                }),
            )]),
            evaluated_at: witnessed(20),
        };
        let observations = HeadObservations {
            context: context(),
            head: tip,
            supports: BTreeMap::from([(
                id.clone(),
                SupportObservation {
                    observed_through: witnessed(8),
                    available_at: witnessed(13),
                    admitted_at: witnessed(16),
                    completeness: CutCompleteness::Verified {
                        witness: WitnessRef::new("synthetic:coverage").unwrap(),
                    },
                },
            )]),
        };
        (request, observations, id)
    }

    #[test]
    fn current_reads_check_each_support_and_measure_age_separately_from_ingest_lag() {
        let tmp = tempfile::tempdir().unwrap();
        let cell = open(tmp.path());
        let tip = cell
            .claim_writer()
            .unwrap()
            .commit(None, &reserve("r1", 60), admit)
            .unwrap()
            .tip;
        let (mut query, mut watermarks, id) = inputs(Some(tip.clone()));
        let read = cell.read_cut(&query, Some(&watermarks)).unwrap();
        assert_eq!(read.current_journal().unwrap().tip(), Some(&tip));
        let evidence = &read.evidence().supports()[&id];
        assert_eq!(
            (evidence.age_ns, evidence.processing_lag_ns),
            (Some(12), Some(3))
        );
        assert_eq!(read.evidence().freshness(), ObservationFreshness::Current);

        let check = |query: &ReadCutRequest, watermarks: &HeadObservations, reason, freshness| {
            let read = cell.read_cut(query, Some(watermarks)).unwrap();
            assert_eq!(read.journal().tip(), Some(&tip));
            let refusal = read.current_journal().unwrap_err();
            assert_eq!(
                (refusal.code(), refusal.exit_code(), refusal.0),
                ("FQUARRY-REF-238", 4, reason)
            );
            assert_eq!(read.evidence().freshness(), freshness);
        };
        query.evaluated_at = witnessed(21);
        check(
            &query,
            &watermarks,
            ReadDegradation::TooOld,
            ObservationFreshness::Stale,
        );
        query.evaluated_at = witnessed(20);
        watermarks.supports.get_mut(&id).unwrap().admitted_at = witnessed(17);
        check(
            &query,
            &watermarks,
            ReadDegradation::ProcessingLag,
            ObservationFreshness::Stale,
        );
        watermarks.supports.get_mut(&id).unwrap().admitted_at = witnessed(21);
        check(
            &query,
            &watermarks,
            ReadDegradation::InconsistentTiming,
            ObservationFreshness::Unknown,
        );
        watermarks.supports.get_mut(&id).unwrap().admitted_at = witnessed(16);
        let absent = SupportId::new("synthetic:lab").unwrap();
        query.required.insert(absent.clone(), query.required[&id]);
        check(
            &query,
            &watermarks,
            ReadDegradation::MissingSupport,
            ObservationFreshness::Unknown,
        );
        query.required.remove(&absent);
        watermarks.supports.get_mut(&id).unwrap().completeness = CutCompleteness::Partial {
            gaps: GapSetRef::new("synthetic:missed").unwrap(),
        };
        check(
            &query,
            &watermarks,
            ReadDegradation::CoverageGap,
            ObservationFreshness::Stale,
        );
    }

    #[test]
    fn cached_and_historical_reads_can_only_serve_actual_ancestors_with_their_own_metadata() {
        let tmp = tempfile::tempdir().unwrap();
        let cell = open(tmp.path());
        let mut writer = cell.claim_writer().unwrap();
        let first = writer.commit(None, &reserve("r1", 60), admit).unwrap().tip;
        let latest = writer
            .commit(Some(&first), &fulfil("f1", 60), admit)
            .unwrap()
            .tip;
        let (mut query, watermarks, id) = inputs(Some(first.clone()));
        let changed = cell.read_cut(&query, Some(&watermarks)).unwrap();
        assert_eq!(changed.journal().tip(), Some(&latest));
        assert_eq!(
            changed.current_journal().unwrap_err().0,
            ReadDegradation::MissingHeadEvidence
        );
        assert!(changed.evidence().supports()[&id].observation.is_none());

        query.selector = CutSelector::At(Some(first.clone()));
        let cached = cell.read_cut(&query, Some(&watermarks)).unwrap();
        assert_eq!(cached.evidence().committed_head(), Some(&first));
        assert_eq!(cached.journal().entries().len(), 1);
        assert_eq!(
            cached.current_journal().unwrap_err().0,
            ReadDegradation::SupersededHead
        );
        query.purpose = ReadPurpose::Historical;
        let history = cell.read_cut(&query, Some(&watermarks)).unwrap();
        assert_eq!(
            history.evidence().freshness(),
            ObservationFreshness::Historical
        );
        assert_eq!(
            history.current_journal().unwrap_err().0,
            ReadDegradation::HistoricalRequest
        );

        query.selector = CutSelector::At(Some(JournalTip::new(
            latest.digest().clone(),
            first.sequence(),
        )));
        assert_eq!(
            cell.read_cut(&query, None).unwrap_err().code(),
            "FQUARRY-REF-231"
        );
        query.selector = CutSelector::At(None);
        assert!(
            cell.read_cut(&query, None)
                .unwrap()
                .journal()
                .entries()
                .is_empty()
        );
        assert_eq!(cell.read().unwrap().tip(), Some(&latest));
    }

    #[test]
    fn genesis_cannot_rebind_other_cell_evidence_or_omit_the_required_time_basis() {
        let tmp = tempfile::tempdir().unwrap();
        let cell = open(tmp.path());
        let (mut query, mut watermarks, id) = inputs(None);
        watermarks.context = JournalContext::new(
            "other-cell",
            SimRunId::new("run:fixture").unwrap(),
            SimWorldId::new("world:fixture").unwrap(),
            EvidenceCutId::new("cut:fixture").unwrap(),
        )
        .unwrap();
        let check = |q: &ReadCutRequest, w: &HeadObservations, why| {
            let read = cell.read_cut(q, Some(w)).unwrap();
            assert_eq!(read.current_journal().unwrap_err().0, why);
        };
        check(&query, &watermarks, ReadDegradation::MissingHeadEvidence);
        watermarks.context = context();
        query.evaluated_at = AvailabilityBound::Unknown;
        check(&query, &watermarks, ReadDegradation::UnknownTiming);
        query.evaluated_at = witnessed(i128::MAX);
        let rollup = watermarks.supports.get_mut(&id).unwrap();
        rollup.observed_through = witnessed(i128::MIN);
        rollup.available_at = witnessed(i128::MIN);
        rollup.admitted_at = witnessed(i128::MAX);
        let read = cell.read_cut(&query, Some(&watermarks)).unwrap();
        assert_eq!(read.evidence().supports()[&id].age_ns, Some(u128::MAX));
        assert_eq!(
            read.evidence().supports()[&id].processing_lag_ns,
            Some(u128::MAX)
        );
        query.required.insert(id, None);
        check(&query, &watermarks, ReadDegradation::MissingLimits);
        query.required.clear();
        check(&query, &watermarks, ReadDegradation::MissingRoster);
    }
}
