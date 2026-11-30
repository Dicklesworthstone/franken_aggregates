//! Synthetic partial-shipment lifecycle using the production resource reducer.
//! No authenticated mandate, registered CLI, external posting or gate is claimed.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId,
    SimRunId, SimWorldId, SupportId, UnitId,
};
use fquarry_core::time::HalfOpenInterval;
use fquarry_ledger::CasError;
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{AppendKind, JournalLimits};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::{admit_reservation, replay_reservations};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde_json::{Value, json};

fn config() -> ReservationConfig {
    // All identities, openings and unit definitions below belong to this synthetic fixture.
    ReservationConfig::new(
        fquarry_ledger::journal::JournalContext::new(
            "synthetic-reservation-company",
            SimRunId::new("synthetic-run").unwrap(),
            SimWorldId::new("synthetic-world").unwrap(),
            EvidenceCutId::new("synthetic-cut").unwrap(),
        ).unwrap(),
        ReservationScope {
            asset: EntityId::new("synthetic-pile").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        },
        vec![ResourceSpec::new("stock", UnitId::new("dry-short-ton").unwrap(),
            "synthetic-one-dry-short-ton", 100).unwrap()],
    ).unwrap()
}

fn request(
    config: &ReservationConfig,
    occurrence: &str,
    event: &str,
    predecessor: Option<&str>,
    operation: ReservationOperation,
) -> EffectRequest {
    let phase = match operation {
        ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
        ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
        ReservationOperation::Correct { .. } => EffectPhase::Corrected,
        ReservationOperation::Release { .. } => EffectPhase::Released,
    };
    config.request(
        EffectIdentity {
            occurrence: OccurrenceId::new(occurrence).unwrap(),
            effect: DomainEffectKey::new("synthetic-shipment").unwrap(),
            transition: EffectTransitionKey::new(event).unwrap(),
            phase,
            predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
        },
        PosixNanos(100), operation, DecodeBudget::standard(),
    ).unwrap()
}

fn amounts(quantity: u128) -> std::collections::BTreeMap<String, ExactU128> {
    [("stock".to_owned(), ExactU128(quantity))].into_iter().collect()
}

fn run(root: &Path) -> Result<Value, CellError> {
    let config = config();
    let cell = Cell::open(root, config.context().clone(), JournalLimits::default())?;
    if !cell.read()?.entries().is_empty() {
        return Err(CasError::ContextMismatch("example requires a fresh resource cell").into());
    }
    drop(cell);
    let steps = [
        ("reserve", None, ReservationOperation::Reserve { amounts: amounts(60) }),
        ("ticket-1", Some("reserve"), ReservationOperation::Fulfil { amounts: amounts(20) }),
        ("ticket-2", Some("reserve"), ReservationOperation::Fulfil { amounts: amounts(40) }),
        ("ticket-2-r2", Some("ticket-2"), ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ticket-2").unwrap(), amounts: amounts(35),
        }),
        ("discharge", Some("reserve"), ReservationOperation::Release { amounts: amounts(5) }),
    ];
    let mut output = Vec::new();
    let mut correction_receipt = None;
    for (event, predecessor, operation) in steps {
        // Reopen before every transition: no in-memory balance survives this loop.
        let cell = Cell::open(root, config.context().clone(), JournalLimits::default())?;
        let current = cell.read()?;
        let req = request(&config, event, event, predecessor, operation);
        let committed = cell.claim_writer()?.commit(current.tip(), &req, |history, request| {
            admit_reservation(&config, history, request, ReservationLimits::default(), DecodeBudget::standard())
        })?;
        if event == "ticket-2-r2" {
            correction_receipt = Some(committed.result.clone());
        }
        let state = replay_reservations(&config, &cell.read()?,
            ReservationLimits::default(), DecodeBudget::standard())?;
        let balance = state.balance("stock").ok_or(CasError::Integrity("missing synthetic stock"))?;
        output.push(json!({
            "step": event,
            "disposition": committed.result.disposition,
            "physical": balance.physical.to_string(),
            "reserved": balance.reserved.to_string(),
            "free": balance.free.to_string(),
        }));
    }
    let cell = Cell::open(root, config.context().clone(), JournalLimits::default())?;
    let current = cell.read()?;
    let retry = request(&config, "correction-alias", "ticket-2-r2", Some("ticket-2"),
        ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("ticket-2").unwrap(), amounts: amounts(35),
        });
    let mut writer = cell.claim_writer()?;
    let alias = writer.commit(current.tip(), &retry, |_, _| {
        Err(CasError::Integrity("alias unexpectedly entered new-resource admission").into())
    })?;
    let exact = writer.commit(None, &retry, |_, _| {
        Err(CasError::Integrity("exact retry unexpectedly entered new-resource admission").into())
    })?;
    let final_journal = cell.read()?;
    let final_state = replay_reservations(&config, &final_journal,
        ReservationLimits::default(), DecodeBudget::standard())?;
    let balance = final_state.balance("stock").ok_or(CasError::Integrity("missing synthetic stock"))?;
    if alias.kind != AppendKind::Alias || exact.kind != AppendKind::ExactRetry
        || Some(&alias.result) != correction_receipt.as_ref()
        || exact.result != alias.result || exact.tip != alias.tip
        || alias.result.disposition != FrameDisposition::Compensated
        || (balance.physical, balance.reserved, balance.free) != (45, 0, 45)
    {
        return Err(CasError::Integrity("reservation known answer or retry failed").into());
    }
    Ok(json!({
        "schema": "fquarry.example.reservation-round-trip.v1",
        "surface": "standalone-example-not-a-registered-command",
        "scope": "resource-admission-slice-without-authority-qualification",
        "synthetic": true,
        "configuration": config.digest(),
        "unit": "dry-short-ton",
        "opening": "100",
        "steps": output,
        "entries": final_journal.entries().len(),
        "correction_alias_matched": true,
        "exact_retry_unchanged": true,
        "final": {
            "physical": balance.physical.to_string(),
            "reserved": balance.reserved.to_string(),
            "free": balance.free.to_string(),
        },
    }))
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        eprintln!("usage: reservation_round_trip <new-private-directory>");
        return ExitCode::from(2);
    }
    match run(Path::new(&args[0])) {
        Ok(value) => match serde_json::to_vec(&value) {
            Ok(mut bytes) => {
                bytes.push(b'\n');
                if io::stdout().write_all(&bytes).is_ok() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(5)
                }
            }
            Err(_) => ExitCode::from(8),
        },
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(error.exit_code())
        }
    }
}
