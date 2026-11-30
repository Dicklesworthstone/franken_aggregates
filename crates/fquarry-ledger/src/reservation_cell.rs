//! Resource admission and replay over the existing fenced journal (BD-049.01).
//!
//! Call `admit_reservation` from `CellWriter::commit` after the caller's
//! authority checks. Admission uses the freshly locked prefix and has no side
//! effects. The journal remains the sole durable state and retry authority.

use fquarry_wire::canonical::DecodeBudget;

use crate::effect::{EffectRequest, FrameDisposition};
use crate::journal::{JournalError, VerifiedJournal};
use crate::reservation::{
    ReservationConfig, ReservationError, ReservationLimits, ReservationState,
};
use crate::CasError;

/// Rebuild balances from a complete verified prefix, rechecking domain laws.
///
/// All requests, including refused attempts and aliases, bind the same opening
/// configuration. Only successful original records affect resources. Integrity
/// of journal bytes alone does not establish feasibility of the recorded effects.
/// The opening is supplied independently; an empty prefix does not authenticate
/// that opening or bind a configuration before its first recorded request.
pub fn replay_reservations(
    config: &ReservationConfig,
    journal: &VerifiedJournal,
    limits: ReservationLimits,
    budget: DecodeBudget,
) -> Result<ReservationState, JournalError> {
    if journal.context() != config.context() {
        return Err(CasError::ContextMismatch("resource journal context").into());
    }
    let mut state = ReservationState::new(config, limits);
    for entry in journal.entries() {
        config
            .validate_request(entry.request(), budget)
            .map_err(admission_error)?;
        if entry.applies_effect() {
            let disposition = state
                .apply_new(entry.request(), budget)
                .map_err(replay_error)?;
            if disposition != entry.recorded_at().disposition {
                return Err(CasError::Integrity("resource disposition changed on replay").into());
            }
        }
    }
    Ok(state)
}

/// Derive a new resource disposition under the cell's publication lock.
///
/// Exact retries and successful transition aliases are resolved by the cell
/// before this callback; neither applies a second debit. An infeasible new
/// transition receives a durable Refused disposition. Invalid encodings,
/// changed context, invalid predecessors and exhausted replay budgets are errors,
/// never a manufactured resource refusal. A refusal consumes its occurrence
/// while leaving its business transition available to a later valid attempt.
///
/// This checks resource feasibility only. The caller must establish current
/// mandate, holds and receipt visibility, including on the cell's retry paths.
pub fn admit_reservation(
    config: &ReservationConfig,
    journal: &VerifiedJournal,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
) -> Result<FrameDisposition, JournalError> {
    let mut state = replay_reservations(config, journal, limits, budget)?;
    match state.apply_new(request, budget) {
        Ok(disposition) => Ok(disposition),
        Err(error) if error.is_resource_unavailable() => Ok(FrameDisposition::Refused),
        Err(error) => Err(admission_error(error)),
    }
}

fn admission_error(error: ReservationError) -> JournalError {
    match error {
        ReservationError::ContextMismatch(reason) | ReservationError::Predecessor(reason) => {
            CasError::ContextMismatch(reason).into()
        }
        ReservationError::Invalid(reason) => CasError::Integrity(reason).into(),
        ReservationError::BudgetExceeded(reason) => CasError::BudgetExceeded(reason).into(),
        ReservationError::ResourceUnavailable(_) => {
            CasError::Integrity("invalid resource request in recorded history").into()
        }
        ReservationError::Wire(error) => CasError::Wire(error).into(),
        ReservationError::Effect(error) => JournalError::Effect(error),
    }
}

fn replay_error(error: ReservationError) -> JournalError {
    if error.code() == crate::FQUARRY_REF_236 {
        CasError::BudgetExceeded("resource replay exceeds its budget").into()
    } else {
        CasError::Integrity("committed resource transition violates its domain laws").into()
    }
}
