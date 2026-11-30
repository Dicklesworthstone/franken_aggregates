//! Standalone preparation and reopen of project-authored synthetic journal data.
//! No mutable head is activated, no authority is granted, and no gate is claimed.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::CasError;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{
    AppendKind, JournalContext, JournalError, JournalLimits, JournalStore, VerifiedJournal,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::ExactU128;
use serde::Deserialize;
use serde_json::{Value, json};

const SCHEMA: &str = "fquarry.example.journal-round-trip.v1";
const SURFACE: &str = "standalone-example-not-a-registered-command";
const SCOPE: &str = "immutable-preparation-not-activated";

fn invalid_identity() -> CasError {
    CasError::InvalidConfiguration("invalid project-authored synthetic identity")
}

fn request(
    occurrence: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
) -> Result<EffectRequest, JournalError> {
    let identity = EffectIdentity {
        occurrence: OccurrenceId::new(occurrence).map_err(|_| invalid_identity())?,
        effect: DomainEffectKey::new("synthetic-shipment-001").map_err(|_| invalid_identity())?,
        transition: EffectTransitionKey::new(transition).map_err(|_| invalid_identity())?,
        phase,
        predecessor: predecessor
            .map(EffectTransitionKey::new)
            .transpose()
            .map_err(|_| invalid_identity())?,
    };
    let body = json!({
        "event": transition,
        "quantity": "60",
        "unit": "dry-short-ton",
        "synthetic": true
    })
    .to_string();
    Ok(EffectRequest::new(
        identity,
        body.as_bytes(),
        DecodeBudget::standard(),
    )?)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FixturePayload {
    event: String,
    quantity: ExactU128,
    unit: String,
    synthetic: bool,
}

/// Checked arithmetic for this single synthetic shipment, not a general stock reducer.
fn balances(journal: &VerifiedJournal) -> Result<(u128, u128, u128, usize), CasError> {
    let (mut stock, mut reserved, mut effects) = (100_u128, 0_u128, 0_usize);
    for entry in journal
        .entries()
        .iter()
        .filter(|entry| entry.applies_effect())
    {
        let payload: FixturePayload = serde_json::from_slice(entry.request().body())
            .map_err(|_| CasError::Integrity("invalid synthetic quantity payload"))?;
        if payload.unit != "dry-short-ton"
            || !payload.synthetic
            || payload.event != entry.request().identity().transition.as_str()
        {
            return Err(CasError::Integrity(
                "synthetic payload basis or identity changed",
            ));
        }
        let quantity = payload.quantity.value();
        match entry.request().identity().phase {
            EffectPhase::Reserved => {
                reserved = reserved
                    .checked_add(quantity)
                    .ok_or(CasError::Integrity("synthetic reservation overflow"))?;
            }
            EffectPhase::Fulfilled => {
                reserved = reserved.checked_sub(quantity).ok_or(CasError::Integrity(
                    "synthetic fulfilment exceeds its reservation",
                ))?;
                stock = stock
                    .checked_sub(quantity)
                    .ok_or(CasError::Integrity("synthetic fulfilment exceeds stock"))?;
            }
            _ => return Err(CasError::Integrity("unexpected synthetic effect phase")),
        }
        stock
            .checked_sub(reserved)
            .ok_or(CasError::Integrity("synthetic reservations exceed stock"))?;
        effects += 1;
    }
    Ok((stock, reserved, stock - reserved, effects))
}

fn run(root: &Path) -> Result<Value, JournalError> {
    let context = JournalContext::new(
        "synthetic-company-001",
        SimRunId::new("synthetic-run-001").map_err(|_| invalid_identity())?,
        SimWorldId::new("synthetic-world-001").map_err(|_| invalid_identity())?,
        EvidenceCutId::new("synthetic-cut-001").map_err(|_| invalid_identity())?,
    )?;
    let reserve = request(
        "reserve-attempt-001",
        "lease-001",
        EffectPhase::Reserved,
        None,
    )?;
    let fulfil = request(
        "fulfil-attempt-001",
        "ticket-001@1",
        EffectPhase::Fulfilled,
        Some("lease-001"),
    )?;
    let retry = request(
        "fulfil-attempt-002",
        "ticket-001@1",
        EffectPhase::Fulfilled,
        Some("lease-001"),
    )?;

    let store = JournalStore::open(root, JournalLimits::default())?;
    let reserved = store.prepare(&context, None, 1, &reserve, FrameDisposition::Committed)?;
    let fulfilled = store.prepare(
        &context,
        Some(&reserved.tip),
        1,
        &fulfil,
        FrameDisposition::Committed,
    )?;
    drop(store);

    let reopened = JournalStore::open(root, JournalLimits::default())?;
    let alias = reopened.prepare(
        &context,
        Some(&fulfilled.tip),
        1,
        &retry,
        FrameDisposition::Committed,
    )?;
    let alias_original_matched =
        alias.kind == AppendKind::Alias && alias.result == fulfilled.result;
    drop(reopened);

    let reopened = JournalStore::open(root, JournalLimits::default())?;
    let exact = reopened.prepare(
        &context,
        Some(&alias.tip),
        1,
        &retry,
        FrameDisposition::Committed,
    )?;
    let exact_retry_unchanged = exact.kind == AppendKind::ExactRetry
        && exact.tip == alias.tip
        && exact.result == fulfilled.result;
    let verified = reopened.verify(&context, Some(&exact.tip))?;
    let (stock, reserved, free, original_effects) = balances(&verified)?;
    if !alias_original_matched
        || !exact_retry_unchanged
        || (stock, reserved, free) != (40, 0, 40)
        || verified.entries().len() != 3
        || original_effects != 2
    {
        return Err(CasError::Integrity("synthetic journal known answer did not match").into());
    }

    Ok(json!({
        "schema": SCHEMA,
        "surface": SURFACE,
        "scope": SCOPE,
        "synthetic": true,
        "status": "ok",
        "exit_code": 0,
        "refusal_code": null,
        "opening_dry_short_tons": "100",
        "stock_dry_short_tons": stock.to_string(),
        "reserved_dry_short_tons": reserved.to_string(),
        "free_dry_short_tons": free.to_string(),
        "entries": verified.entries().len(),
        "original_effects": original_effects,
        "alias_original_matched": alias_original_matched,
        "exact_retry_unchanged": exact_retry_unchanged,
        "reopened": true,
        "tip_digest": exact.tip.digest().as_str(),
        "tip_sequence": exact.tip.sequence().to_string()
    }))
}

fn emit(value: Value, exit_code: u8) -> ExitCode {
    if writeln!(io::stdout().lock(), "{value}").is_err() {
        return ExitCode::from(5);
    }
    ExitCode::from(exit_code)
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(root), None) = (arguments.next(), arguments.next()) else {
        return emit(
            json!({
                "schema": SCHEMA,
                "surface": SURFACE,
                "scope": SCOPE,
                "synthetic": true,
                "status": "error",
                "exit_code": 2,
                "refusal_code": null,
                "message": "usage: journal_round_trip <dedicated-store-directory>"
            }),
            2,
        );
    };
    match run(Path::new(&root)) {
        Ok(value) => emit(value, 0),
        Err(error) => {
            let exit = error.exit_code();
            emit(
                json!({
                    "schema": SCHEMA,
                    "surface": SURFACE,
                    "scope": SCOPE,
                    "synthetic": true,
                    "status": "refused",
                    "exit_code": exit,
                    "refusal_code": error.code(),
                    "message": error.to_string()
                }),
                exit,
            )
        }
    }
}
