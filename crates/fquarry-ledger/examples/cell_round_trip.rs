//! A local fenced publication candidate over a fixed synthetic shipment trace.
//! This is not a qualified storage profile, independent receipt or registered CLI.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::CasError;
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{
    AppendKind, JournalContext, JournalError, JournalLimits, VerifiedJournal,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::ExactU128;
use serde::Deserialize;
use serde_json::{Value, json};

const SCHEMA: &str = "fquarry.example.cell-round-trip.v1";
const SURFACE: &str = "standalone-example-not-a-registered-command";
const SCOPE: &str = "local-fenced-publication-candidate";

fn invalid_identity() -> CasError {
    CasError::InvalidConfiguration("invalid project-authored synthetic identity")
}

fn open(root: &Path) -> Result<Cell, CellError> {
    let context = JournalContext::new(
        "synthetic-company-001",
        SimRunId::new("synthetic-run-001").map_err(|_| invalid_identity())?,
        SimWorldId::new("synthetic-world-001").map_err(|_| invalid_identity())?,
        EvidenceCutId::new("synthetic-cut-001").map_err(|_| invalid_identity())?,
    )?;
    Cell::open(root, context, JournalLimits::default())
}

fn request(
    occurrence: &str,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
) -> Result<EffectRequest, JournalError> {
    let identity = EffectIdentity {
        occurrence: OccurrenceId::new(occurrence).map_err(|_| invalid_identity())?,
        effect: DomainEffectKey::new(effect).map_err(|_| invalid_identity())?,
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

fn quantity(request: &EffectRequest) -> Result<u128, CasError> {
    let payload: FixturePayload = serde_json::from_slice(request.body())
        .map_err(|_| CasError::Integrity("invalid synthetic quantity payload"))?;
    if payload.unit != "dry-short-ton"
        || !payload.synthetic
        || payload.event != request.identity().transition.as_str()
        || payload.quantity.value() == 0
    {
        return Err(CasError::Integrity(
            "synthetic payload basis or identity changed",
        ));
    }
    Ok(payload.quantity.value())
}

/// Checked stock arithmetic for this fixed trace, not a general inventory engine.
fn balances(journal: &VerifiedJournal) -> Result<(u128, u128, u128, usize), CasError> {
    let (mut stock, mut reserved, mut effects) = (100_u128, 0_u128, 0_usize);
    for entry in journal
        .entries()
        .iter()
        .filter(|entry| entry.applies_effect())
    {
        let quantity = quantity(entry.request())?;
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
    let free = stock
        .checked_sub(reserved)
        .ok_or(CasError::Integrity("synthetic free stock is negative"))?;
    Ok((stock, reserved, free, effects))
}

/// Cell invokes this pure admission function under the same lock as publication.
fn admit(
    journal: &VerifiedJournal,
    request: &EffectRequest,
) -> Result<FrameDisposition, JournalError> {
    let (_, reserved, free, _) = balances(journal)?;
    let quantity = quantity(request)?;
    let feasible = match request.identity().phase {
        EffectPhase::Reserved => quantity <= free,
        EffectPhase::Fulfilled => quantity <= reserved,
        _ => false,
    };
    Ok(if feasible {
        FrameDisposition::Committed
    } else {
        FrameDisposition::Refused
    })
}

fn run(root: &Path) -> Result<Value, CellError> {
    let reserve = request(
        "reserve-attempt-001",
        "synthetic-shipment-001",
        "lease-001",
        EffectPhase::Reserved,
        None,
    )?;
    let fulfil = request(
        "fulfil-attempt-001",
        "synthetic-shipment-001",
        "ticket-001@1",
        EffectPhase::Fulfilled,
        Some("lease-001"),
    )?;
    let retry = request(
        "fulfil-attempt-002",
        "synthetic-shipment-001",
        "ticket-001@1",
        EffectPhase::Fulfilled,
        Some("lease-001"),
    )?;
    let competing = request(
        "reserve-attempt-002",
        "synthetic-shipment-002",
        "lease-002",
        EffectPhase::Reserved,
        None,
    )?;

    let cell = open(root)?;
    let mut writer = cell.claim_writer()?;
    let reserved = writer.commit(None, &reserve, admit)?;
    let fulfilled = writer.commit(Some(&reserved.tip), &fulfil, admit)?;
    drop(writer);
    drop(cell);

    let reopened = open(root)?;
    let mut writer = reopened.claim_writer()?;
    let alias = writer.commit(Some(&fulfilled.tip), &retry, |_, _| {
        Err(CasError::Integrity("alias unexpectedly entered admission").into())
    })?;
    let exact = writer.commit(None, &retry, |_, _| {
        Err(CasError::Integrity("exact retry unexpectedly entered admission").into())
    })?;
    let exact_retry_unchanged = exact.kind == AppendKind::ExactRetry
        && exact.tip == alias.tip
        && exact.result == fulfilled.result;
    // The admission callback sees the same committed cut and only 40 free st.
    let refused = writer.commit(Some(&exact.tip), &competing, admit)?;
    let shared_balance_refused = refused.result.disposition == FrameDisposition::Refused;
    drop(writer);
    drop(reopened);

    let reopened = open(root)?;
    let verified = reopened.read()?;
    let (stock, reserved, free, original_effects) = balances(&verified)?;
    let aliases = verified
        .entries()
        .iter()
        .filter(|entry| entry.is_alias())
        .count();
    let refused_requests = verified
        .entries()
        .iter()
        .filter(|entry| {
            !entry.is_alias() && entry.recorded_at().disposition == FrameDisposition::Refused
        })
        .count();
    let alias_original_matched = alias.result == fulfilled.result
        && verified.entries().iter().any(|entry| {
            entry.request().identity().occurrence == retry.identity().occurrence
                && entry.is_alias()
                && entry.result() == &fulfilled.result
        })
        && verified.effect_index().lookup(&retry.identity().occurrence) == Some(&fulfilled.result);
    let tip = verified
        .tip()
        .ok_or(CasError::Integrity("synthetic cell has no active head"))?;
    if !alias_original_matched
        || !exact_retry_unchanged
        || !shared_balance_refused
        || (stock, reserved, free) != (40, 0, 40)
        || verified.entries().len() != 4
        || original_effects != 2
        || aliases != 1
        || refused_requests != 1
        || tip != &refused.tip
        || tip.sequence() != 3
    {
        return Err(CasError::Integrity("synthetic cell known answer did not match").into());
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
        "aliases": aliases,
        "refused_requests": refused_requests,
        "alias_original_matched": alias_original_matched,
        "exact_retry_unchanged": exact_retry_unchanged,
        "shared_balance_refused": shared_balance_refused,
        "reopened": true,
        "tip_digest": tip.digest().as_str(),
        "tip_sequence": tip.sequence().to_string()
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
                "message": "usage: cell_round_trip <dedicated-store-directory>"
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
