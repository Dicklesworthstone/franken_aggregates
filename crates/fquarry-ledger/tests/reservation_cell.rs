//! Real filesystem controls for resource admission, replay and exact retry.
//! Expected quantities are the hand-derived §33.9 reservation and coupled cases.

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId, SimRunId,
    SimWorldId, SupportId, UnitId,
};
use fquarry_core::time::HalfOpenInterval;
use fquarry_ledger::cell::{Cell, CellError, CommittedAppend};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits, JournalStore};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceAmounts,
    ResourceBalance, ResourceSpec,
};
use fquarry_ledger::reservation_cell::{admit_reservation, replay_reservations};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use tempfile::tempdir;

fn config(opening: u128) -> ReservationConfig {
    let context = JournalContext::new(
        "synthetic-company",
        SimRunId::new("synthetic-run").unwrap(),
        SimWorldId::new("synthetic-world").unwrap(),
        EvidenceCutId::new("synthetic-cut").unwrap(),
    )
    .unwrap();
    ReservationConfig::new(
        context,
        ReservationScope {
            asset: EntityId::new("synthetic-site").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        },
        vec![
            ResourceSpec::new(
                "stock",
                UnitId::new("dry-short-ton").unwrap(),
                "synthetic-one-dry-short-ton",
                opening,
            )
            .unwrap(),
            ResourceSpec::new(
                "slots",
                UnitId::new("slot-minute").unwrap(),
                "synthetic-one-slot-minute",
                80,
            )
            .unwrap(),
            ResourceSpec::new(
                "headroom",
                UnitId::new("cubic-metre").unwrap(),
                "synthetic-one-cubic-metre",
                12,
            )
            .unwrap(),
        ],
    )
    .unwrap()
}

fn amounts(stock: u128, slots: u128, headroom: u128) -> ResourceAmounts {
    [("stock", stock), ("slots", slots), ("headroom", headroom)]
        .into_iter()
        .map(|(id, amount)| (id.to_owned(), ExactU128(amount)))
        .collect()
}

fn request(
    config: &ReservationConfig,
    occurrence: &str,
    effect: &str,
    transition: &str,
    predecessor: Option<&str>,
    operation: ReservationOperation,
) -> EffectRequest {
    let phase = match operation {
        ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
        ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
        ReservationOperation::Correct { .. } => EffectPhase::Corrected,
        ReservationOperation::Release { .. } => EffectPhase::Released,
    };
    config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new(occurrence).unwrap(),
                effect: DomainEffectKey::new(effect).unwrap(),
                transition: EffectTransitionKey::new(transition).unwrap(),
                phase,
                predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
            },
            PosixNanos(100),
            operation,
            DecodeBudget::standard(),
        )
        .unwrap()
}

fn commit(
    cell: &Cell,
    config: &ReservationConfig,
    request: &EffectRequest,
) -> Result<CommittedAppend, CellError> {
    let journal = cell.read()?;
    cell.claim_writer()?
        .commit(journal.tip(), request, |history, req| {
            admit_reservation(
                config,
                history,
                req,
                ReservationLimits::default(),
                DecodeBudget::standard(),
            )
        })
}

fn balance(cell: &Cell, config: &ReservationConfig, resource: &str) -> ResourceBalance {
    replay_reservations(
        config,
        &cell.read().unwrap(),
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )
    .unwrap()
    .balance(resource)
    .unwrap()
}

fn expected(physical: u128, reserved: u128, free: u128) -> ResourceBalance {
    ResourceBalance {
        physical,
        reserved,
        free,
    }
}

#[test]
fn partial_shipments_correction_and_discharge_survive_reopen() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let operations = [
        (
            "reserve",
            None,
            ReservationOperation::Reserve {
                amounts: amounts(60, 0, 0),
            },
            expected(100, 60, 40),
        ),
        (
            "ticket-1",
            Some("reserve"),
            ReservationOperation::Fulfil {
                amounts: amounts(20, 0, 0),
            },
            expected(80, 40, 40),
        ),
        (
            "ticket-2",
            Some("reserve"),
            ReservationOperation::Fulfil {
                amounts: amounts(40, 0, 0),
            },
            expected(40, 0, 40),
        ),
        (
            "ticket-2-r2",
            Some("ticket-2"),
            ReservationOperation::Correct {
                ticket: EffectTransitionKey::new("ticket-2").unwrap(),
                amounts: amounts(35, 0, 0),
            },
            expected(45, 5, 40),
        ),
        (
            "discharge",
            Some("reserve"),
            ReservationOperation::Release {
                amounts: amounts(5, 0, 0),
            },
            expected(45, 0, 45),
        ),
    ];
    for (transition, predecessor, operation, answer) in operations {
        let cell = Cell::open(
            dir.path(),
            config.context().clone(),
            JournalLimits::default(),
        )
        .unwrap();
        let req = request(
            &config,
            transition,
            "shipment",
            transition,
            predecessor,
            operation,
        );
        let result = commit(&cell, &config, &req).unwrap();
        assert_eq!(
            result.result.disposition,
            if transition == "ticket-2-r2" {
                FrameDisposition::Compensated
            } else {
                FrameDisposition::Committed
            }
        );
        drop(cell);
        let reopened = Cell::open(
            dir.path(),
            config.context().clone(),
            JournalLimits::default(),
        )
        .unwrap();
        assert_eq!(balance(&reopened, &config, "stock"), answer);
        assert_eq!(balance(&reopened, &config, "slots"), expected(80, 0, 80));
    }
}

#[test]
fn exact_and_fresh_occurrence_retries_do_not_reapply_correction() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let cell = Cell::open(
        dir.path(),
        config.context().clone(),
        JournalLimits::default(),
    )
    .unwrap();
    let reserve = request(
        &config,
        "reserve",
        "shipment",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(60, 0, 0),
        },
    );
    commit(&cell, &config, &reserve).unwrap();
    let ship = request(
        &config,
        "ship",
        "shipment",
        "ship",
        Some("reserve"),
        ReservationOperation::Fulfil {
            amounts: amounts(60, 0, 0),
        },
    );
    commit(&cell, &config, &ship).unwrap();
    let correction = request(
        &config,
        "correct",
        "shipment",
        "correct",
        Some("ship"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ship").unwrap(),
            amounts: amounts(55, 0, 0),
        },
    );
    let original = commit(&cell, &config, &correction).unwrap();
    let alias = request(
        &config,
        "correct-again",
        "shipment",
        "correct",
        Some("ship"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ship").unwrap(),
            amounts: amounts(55, 0, 0),
        },
    );
    drop(cell);
    let cell = Cell::open(
        dir.path(),
        config.context().clone(),
        JournalLimits::default(),
    )
    .unwrap();
    let aliased = commit(&cell, &config, &alias).unwrap();
    assert_eq!(aliased.kind, AppendKind::Alias);
    assert_eq!(aliased.result, original.result);
    // An exact retry is valid with its original, now stale expected head. Neither
    // retry calls the state transition checker against the exhausted predecessor.
    let exact = cell
        .claim_writer()
        .unwrap()
        .commit(None, &alias, |_, _| {
            panic!("exact retry must not invoke new-resource admission")
        })
        .unwrap();
    assert_eq!(exact.kind, AppendKind::ExactRetry);
    assert_eq!(exact.tip, aliased.tip);
    assert_eq!(exact.result, original.result);
    assert_eq!(balance(&cell, &config, "stock"), expected(45, 5, 40));
    assert_eq!(cell.read().unwrap().entries().len(), 4);
}

#[test]
fn coupled_refusal_is_durable_and_exact_fit_remains_available() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let cell = Cell::open(
        dir.path(),
        config.context().clone(),
        JournalLimits::default(),
    )
    .unwrap();
    let a = request(
        &config,
        "a",
        "a",
        "a-reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(60, 45, 8),
        },
    );
    let b = request(
        &config,
        "b",
        "b",
        "b-reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(60, 45, 8),
        },
    );
    let c = request(
        &config,
        "c",
        "c",
        "c-reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(40, 35, 4),
        },
    );
    assert_eq!(
        commit(&cell, &config, &a).unwrap().result.disposition,
        FrameDisposition::Committed
    );
    assert_eq!(
        commit(&cell, &config, &b).unwrap().result.disposition,
        FrameDisposition::Refused
    );
    assert_eq!(balance(&cell, &config, "stock"), expected(100, 60, 40));
    assert_eq!(
        commit(&cell, &config, &c).unwrap().result.disposition,
        FrameDisposition::Committed
    );
    for (id, opening) in [("stock", 100), ("slots", 80), ("headroom", 12)] {
        assert_eq!(balance(&cell, &config, id), expected(opening, opening, 0));
    }
    assert_eq!(cell.read().unwrap().entries().len(), 3);
}

#[test]
fn refused_attempts_remain_replayable_without_poisoning_later_admission() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let cell = Cell::open(
        dir.path(),
        config.context().clone(),
        JournalLimits::default(),
    )
    .unwrap();
    let empty = request(
        &config,
        "empty",
        "empty",
        "empty",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(0, 0, 0),
        },
    );
    assert_eq!(
        commit(&cell, &config, &empty).unwrap().result.disposition,
        FrameDisposition::Refused
    );
    let large = request(
        &config,
        "large",
        "shipment",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(101, 0, 0),
        },
    );
    let refused = commit(&cell, &config, &large).unwrap();
    assert_eq!(refused.result.disposition, FrameDisposition::Refused);
    let smaller = request(
        &config,
        "smaller",
        "shipment",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(60, 0, 0),
        },
    );
    assert_eq!(
        commit(&cell, &config, &smaller).unwrap().result.disposition,
        FrameDisposition::Committed
    );
    let retry = commit(&cell, &config, &large).unwrap();
    assert_eq!(retry.kind, AppendKind::ExactRetry);
    assert_eq!(retry.result, refused.result);
    assert_eq!(balance(&cell, &config, "stock"), expected(100, 60, 40));
    assert_eq!(cell.read().unwrap().entries().len(), 3);
}

#[test]
fn changed_payload_or_old_ticket_revision_cannot_change_head() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let cell = Cell::open(
        dir.path(),
        config.context().clone(),
        JournalLimits::default(),
    )
    .unwrap();
    let reserve = request(
        &config,
        "reserve",
        "shipment",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(60, 0, 0),
        },
    );
    commit(&cell, &config, &reserve).unwrap();
    let ship = request(
        &config,
        "ship",
        "shipment",
        "ship",
        Some("reserve"),
        ReservationOperation::Fulfil {
            amounts: amounts(60, 0, 0),
        },
    );
    commit(&cell, &config, &ship).unwrap();
    let changed = request(
        &config,
        "ship-again",
        "shipment",
        "ship",
        Some("reserve"),
        ReservationOperation::Fulfil {
            amounts: amounts(59, 0, 0),
        },
    );
    let before = cell.read().unwrap().tip().cloned();
    assert_eq!(
        commit(&cell, &config, &changed).unwrap_err().code(),
        "FQUARRY-REF-306"
    );
    assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    let correction = request(
        &config,
        "correct",
        "shipment",
        "correct",
        Some("ship"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ship").unwrap(),
            amounts: amounts(55, 0, 0),
        },
    );
    commit(&cell, &config, &correction).unwrap();
    let obsolete = request(
        &config,
        "obsolete",
        "shipment",
        "obsolete",
        Some("ship"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ship").unwrap(),
            amounts: amounts(50, 0, 0),
        },
    );
    let before = cell.read().unwrap().tip().cloned();
    assert_eq!(
        commit(&cell, &config, &obsolete).unwrap_err().code(),
        "FQUARRY-REF-231"
    );
    assert_eq!(cell.read().unwrap().tip(), before.as_ref());
    assert_eq!(balance(&cell, &config, "stock"), expected(45, 5, 40));
}

#[test]
fn changing_opening_stock_cannot_reinterpret_even_a_refused_history() {
    let dir = tempdir().unwrap();
    let original = config(100);
    let cell = Cell::open(
        dir.path(),
        original.context().clone(),
        JournalLimits::default(),
    )
    .unwrap();
    let impossible = request(
        &original,
        "too-large",
        "shipment",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(101, 0, 0),
        },
    );
    assert_eq!(
        commit(&cell, &original, &impossible)
            .unwrap()
            .result
            .disposition,
        FrameDisposition::Refused
    );
    let changed = config(1000);
    let error = replay_reservations(
        &changed,
        &cell.read().unwrap(),
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-231");
    let next = request(
        &changed,
        "next",
        "next",
        "next",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(900, 0, 0),
        },
    );
    let before = cell.read().unwrap().tip().cloned();
    assert_eq!(
        commit(&cell, &changed, &next).unwrap_err().code(),
        "FQUARRY-REF-231"
    );
    assert_eq!(cell.read().unwrap().tip(), before.as_ref());
}

#[test]
fn syntactically_valid_but_impossible_committed_history_is_not_a_balance() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let store = JournalStore::open(dir.path(), JournalLimits::default()).unwrap();
    let impossible = request(
        &config,
        "too-large",
        "shipment",
        "reserve",
        None,
        ReservationOperation::Reserve {
            amounts: amounts(101, 0, 0),
        },
    );
    // Low-level storage can prepare bytes without domain admission. Replaying
    // those bytes must independently detect the deliberately planted bad debit.
    let forged = store
        .prepare(
            config.context(),
            None,
            1,
            &impossible,
            FrameDisposition::Committed,
        )
        .unwrap();
    let journal = store.verify(config.context(), Some(&forged.tip)).unwrap();
    assert_eq!(
        replay_reservations(
            &config,
            &journal,
            ReservationLimits::default(),
            DecodeBudget::standard(),
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-232"
    );
}

#[test]
fn empty_journal_still_carries_its_trusted_context() {
    let dir = tempdir().unwrap();
    let config = config(100);
    let other_context = JournalContext::new(
        "other-company",
        SimRunId::new("synthetic-run").unwrap(),
        SimWorldId::new("synthetic-world").unwrap(),
        EvidenceCutId::new("synthetic-cut").unwrap(),
    )
    .unwrap();
    let store = JournalStore::open(dir.path(), JournalLimits::default()).unwrap();
    let journal = store.verify(&other_context, None).unwrap();
    assert_eq!(journal.context(), &other_context);
    assert_eq!(
        replay_reservations(
            &config,
            &journal,
            ReservationLimits::default(),
            DecodeBudget::standard(),
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-231"
    );
}
