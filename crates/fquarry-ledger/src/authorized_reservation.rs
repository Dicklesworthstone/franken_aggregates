//! Authority and coupled resources admitted by one fenced company-cell commit.
//!
//! The resolver is a trusted runtime boundary, called while the cell lock is
//! held. It must resolve authenticated grants, identity, current scope/epochs,
//! holds and read versions for that exact prefix, and perform no side effects.
//! Request bytes never establish current authority. This adapter supports ordinary
//! simulated reservations only; reserved signatures/nonces and external acts are
//! deliberately outside this admission path.

use std::cell::RefCell;
use std::collections::BTreeMap;

use fquarry_core::contract::authority::{
    ActionClass, ActionIntent, ActionIntentFields, AuthorityError, AuthorityScope, AuthorityUsage,
    BasisRef, Charter, CurrentAuthority, HoldState, LimitAmounts, LimitId, Mandate, Permission,
    PrincipalId, PurposeId, ReadSetKey, ReceiptQuery, UsageAccount, WorkloadId, authorize,
    authorize_receipt, validate_recorded,
};
use fquarry_core::contract::economic::EconomicEvent;
use fquarry_core::contract::obligation::{ObligationContext, ResolvedObligations};
use fquarry_core::ids::{DomainEffectKey, EntityId};
use fquarry_core::time::AggClock;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use serde::{Deserialize, Serialize};

use crate::CasError;
use crate::cell::{Cell, CellError, CellWriter, CommittedAppend};
use crate::economic_outbox::{
    EconomicDraft, EconomicOutbox, authority_payload, normalize_drafts, validate_drafts,
};
use crate::effect::{EffectRequest, FrameDisposition, StoredDisposition};
use crate::fault::BoundaryFaultHook;
use crate::journal::VerifiedJournal;
use crate::reservation::{
    ReservationCommand, ReservationConfig, ReservationError, ReservationLimits,
    ReservationOperation, ReservationState,
};

const SCHEMA: &str = "fquarry.authorized-reservation.v1";
pub const CONFIGURATION_READ: &str = "reservation-configuration";
pub const OBLIGATIONS_READ: &str = "reservation-obligations";

/// Caller-selected action context. Physical scope, time, permission, payload and
/// exposure are derived from the resource command, never supplied a second time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReservationActor {
    pub actor: PrincipalId,
    pub workload: WorkloadId,
    pub purpose: PurposeId,
    pub class: ActionClass,
    pub clock: AggClock,
    pub basis: BasisRef,
}

/// Resolved by the trusted caller at the fence. There is no Deserialize path.
#[derive(Clone, Debug)]
pub struct AuthoritySnapshot {
    pub charter: Charter,
    pub path: Vec<Mandate>,
    pub current: CurrentAuthority,
}

/// The obligation roster and assessments are resolved by the same trusted
/// consumer as authority, under the company-cell fence. Missing evidence may
/// recover an existing receipt but cannot admit a new business transition.
#[derive(Clone, Debug)]
pub struct ObligationAuthoritySnapshot {
    pub authority: AuthoritySnapshot,
    pub obligations: Option<ResolvedObligations>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AuthorizedCommand {
    schema: String,
    resource: ReservationCommand,
    charter: Charter,
    path: Vec<Mandate>,
    actor: ReservationActor,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    economics: Vec<EconomicDraft>,
}

struct DecodedRequest {
    command: AuthorizedCommand,
    resource: EffectRequest,
    intent: ActionIntent,
}

/// Bind a proposed resource command to its grants and semantic action context.
/// Preparation grants no authority. The current resolver must match the recorded
/// grant bodies at commit; exact retries retain their original request bytes.
pub fn prepare_authorized_reservation(
    config: &ReservationConfig,
    resource: &EffectRequest,
    charter: &Charter,
    path: &[Mandate],
    actor: ReservationActor,
    budget: DecodeBudget,
) -> Result<EffectRequest, CellError> {
    prepare_authorized_reservation_with_economics(
        config,
        resource,
        charter,
        path,
        actor,
        budget,
        &[],
    )
}

/// Bind classified synthetic recognition to the same durable request as its
/// physical transition. No event is emitted by preparation or a refused request.
pub fn prepare_authorized_reservation_with_economics(
    config: &ReservationConfig,
    resource: &EffectRequest,
    charter: &Charter,
    path: &[Mandate],
    actor: ReservationActor,
    budget: DecodeBudget,
    drafts: &[EconomicDraft],
) -> Result<EffectRequest, CellError> {
    if path.is_empty() || path.len() > 32 {
        return Err(AuthorityError::MandateUnavailable("invalid authority path length").into());
    }
    let command = AuthorizedCommand {
        schema: SCHEMA.to_owned(),
        resource: config
            .validate_request(resource, budget)
            .map_err(resource_error)?,
        charter: charter.clone(),
        path: path.to_vec(),
        actor,
        economics: normalize_drafts(drafts, budget)?,
    };
    validate_drafts(
        config,
        resource,
        &command.resource,
        &command.economics,
        budget,
    )?;
    derive_intent(config, resource, &command, budget)?;
    let bytes = to_jcs_bytes(&command, budget)?;
    Ok(EffectRequest::new(
        resource.identity().clone(),
        &bytes,
        budget,
    )?)
}

fn decode_request(
    config: &ReservationConfig,
    request: &EffectRequest,
    budget: DecodeBudget,
) -> Result<DecodedRequest, CellError> {
    let (command, canonical): (AuthorizedCommand, _) = from_strict_json(request.body(), budget)?;
    if canonical != request.body() || to_jcs_bytes(&command, budget)? != canonical {
        return Err(
            CasError::Integrity("authorized reservation has an alternate wire shape").into(),
        );
    }
    if command.schema != SCHEMA || command.path.is_empty() || command.path.len() > 32 {
        return Err(CasError::Integrity("invalid authorized reservation schema or path").into());
    }
    let resource = EffectRequest::new(
        request.identity().clone(),
        &to_jcs_bytes(&command.resource, budget)?,
        budget,
    )?;
    config
        .validate_request(&resource, budget)
        .map_err(resource_error)?;
    validate_drafts(
        config,
        &resource,
        &command.resource,
        &command.economics,
        budget,
    )?;
    let intent = derive_intent(config, &resource, &command, budget)?;
    Ok(DecodedRequest {
        command,
        resource,
        intent,
    })
}

fn amount_vector(amounts: &crate::reservation::ResourceAmounts) -> Result<LimitAmounts, CellError> {
    amounts
        .iter()
        .map(|(id, value)| Ok((LimitId::new(id)?, *value)))
        .collect()
}

fn zero_vector(config: &ReservationConfig) -> Result<LimitAmounts, CellError> {
    config
        .resources()
        .keys()
        .map(|id| Ok((LimitId::new(id)?, ExactU128(0))))
        .collect()
}

fn derive_intent(
    config: &ReservationConfig,
    resource: &EffectRequest,
    command: &AuthorizedCommand,
    budget: DecodeBudget,
) -> Result<ActionIntent, CellError> {
    let leaf = command
        .path
        .last()
        .ok_or(AuthorityError::MandateUnavailable(
            "authority path is missing",
        ))?;
    if matches!(
        command.actor.class,
        ActionClass::Development | ActionClass::Franchise
    ) {
        return Err(AuthorityError::MandateUnavailable(
            "reserved actions require a separate durable signature and nonce consumer",
        )
        .into());
    }
    let axis = zero_vector(config)?;
    for limits in std::iter::once(&command.charter.fields().terms.fields().limits).chain(
        command
            .path
            .iter()
            .map(|grant| &grant.fields().terms.fields().limits),
    ) {
        if !limits.keys().eq(axis.keys()) {
            return Err(AuthorityError::MandateUnavailable(
                "authority limits must name every configured resource quantum",
            )
            .into());
        }
    }
    let configuration_key = ReadSetKey::new(CONFIGURATION_READ)?;
    if &command.actor.basis.evidence_cut != config.context().cut()
        || command.actor.basis.read_versions.get(&configuration_key) != Some(config.digest())
    {
        return Err(AuthorityError::StaleBasis(
            "the action does not bind its resource configuration and evidence cut",
        )
        .into());
    }
    let operation = command.resource.operation();
    let (permission, debits) = match operation {
        ReservationOperation::Reserve { amounts } => (Permission::Reserve, amount_vector(amounts)?),
        ReservationOperation::Fulfil { .. } => (Permission::Fulfil, axis),
        ReservationOperation::Correct { .. } => (Permission::Correct, axis),
        ReservationOperation::Release { .. } => (Permission::Release, axis),
    };
    Ok(ActionIntent::new(ActionIntentFields {
        occurrence: resource.identity().occurrence.clone(),
        actor: command.actor.actor.clone(),
        workload: command.actor.workload.clone(),
        mandate: leaf.fields().id.clone(),
        company: EntityId::new(config.context().cell())
            .map_err(|_| AuthorityError::Invalid("company identity is invalid"))?,
        world: config.context().world().clone(),
        scope: AuthorityScope::new(config.scope().asset.clone(), config.scope().support.clone())?,
        purpose: command.actor.purpose.clone(),
        class: command.actor.class,
        permission,
        clock: command.actor.clock,
        at: command.resource.at(),
        basis: command.actor.basis.clone(),
        payload: authority_payload(resource, &command.economics, budget)?,
        debits,
    })?)
}

fn accounts(command: &AuthorizedCommand) -> Vec<UsageAccount> {
    std::iter::once(UsageAccount::Charter(command.charter.fields().id.clone()))
        .chain(
            command
                .path
                .iter()
                .map(|grant| UsageAccount::Mandate(grant.fields().id.clone())),
        )
        .collect()
}

/// Disposable state reconstructed solely from successful original transitions.
/// Exposure counts the originating commitment: fulfilment/correction do not
/// recharge it; an explicit release credits only its unfulfilled amount.
#[derive(Clone, Debug)]
pub struct AuthorizedReservationState {
    resources: ReservationState,
    exposure: AuthorityUsage,
    lineages: BTreeMap<DomainEffectKey, Vec<UsageAccount>>,
    economics: EconomicOutbox,
}

impl AuthorizedReservationState {
    pub fn resources(&self) -> &ReservationState {
        &self.resources
    }
    pub fn exposure(&self) -> &AuthorityUsage {
        &self.exposure
    }

    /// Recognition records from applied original frames at this exact journal cut.
    /// Superseded predecessors remain available to the downstream Sim fold.
    pub fn economic_events(&self) -> &[EconomicEvent] {
        self.economics.events()
    }

    fn usage_for(
        &self,
        config: &ReservationConfig,
        decoded: &DecodedRequest,
    ) -> Result<AuthorityUsage, CellError> {
        let lineage = accounts(&decoded.command);
        if !matches!(
            decoded.command.resource.operation(),
            ReservationOperation::Reserve { .. }
        ) && self.lineages.get(&decoded.resource.identity().effect) != Some(&lineage)
        {
            return Err(AuthorityError::MandateUnavailable(
                "a successor must retain the commitment's original authority lineage",
            )
            .into());
        }
        let mut usage = AuthorityUsage::new();
        let zeros = zero_vector(config)?;
        for account in lineage {
            let existing = self.exposure.get(&account).unwrap_or(&zeros).clone();
            usage.insert(account, existing);
        }
        Ok(usage)
    }
}

fn credit_release(decoded: &DecodedRequest, usage: &mut AuthorityUsage) -> Result<(), CellError> {
    if let ReservationOperation::Release { amounts } = decoded.command.resource.operation() {
        let released = amount_vector(amounts)?;
        for account in accounts(&decoded.command) {
            let used = usage
                .get_mut(&account)
                .ok_or(CasError::Integrity("authority account is missing"))?;
            for (axis, amount) in &released {
                let total = used
                    .get_mut(axis)
                    .ok_or(CasError::Integrity("authority exposure axis is missing"))?;
                *total = ExactU128(total.value().checked_sub(amount.value()).ok_or(
                    CasError::Integrity("authority release exceeds its original exposure"),
                )?);
            }
        }
    }
    Ok(())
}

fn check_context(config: &ReservationConfig, journal: &VerifiedJournal) -> Result<(), CellError> {
    if journal.context() != config.context() {
        return Err(CasError::ContextMismatch("authorized reservation journal context").into());
    }
    Ok(())
}

/// A company/world/cut alone does not identify the physical scope. Before any
/// occurrence lookup, bind every recorded request to the caller's configuration.
/// A mixed-scope journal is unavailable through this single-scope adapter.
/// Wrong-scope probes receive the same opaque
/// denial whether the probed occurrence exists or not.
fn check_receipt_scope(
    config: &ReservationConfig,
    journal: &VerifiedJournal,
    budget: DecodeBudget,
) -> Result<(), CellError> {
    check_context(config, journal).map_err(|_| AuthorityError::ScopeUnavailable)?;
    for entry in journal.entries() {
        decode_request(config, entry.request(), budget)
            .map_err(|_| AuthorityError::ScopeUnavailable)?;
    }
    Ok(())
}

/// Recheck recorded grant structure, historical effective scope, authority
/// arithmetic and physical feasibility. This is not signature, historical hold
/// authenticity or current-authorization verification; those require trusted
/// external evidence. Unrelated/unwrapped records are never silently skipped.
pub fn replay_authorized_reservations(
    config: &ReservationConfig,
    journal: &VerifiedJournal,
    limits: ReservationLimits,
    budget: DecodeBudget,
) -> Result<AuthorizedReservationState, CellError> {
    check_context(config, journal)?;
    let mut state = AuthorizedReservationState {
        resources: ReservationState::new(config, limits),
        exposure: BTreeMap::new(),
        lineages: BTreeMap::new(),
        economics: EconomicOutbox::default(),
    };
    for entry in journal.entries() {
        let decoded = decode_request(config, entry.request(), budget)?;
        if !entry.applies_effect() {
            continue;
        }
        let mut usage = state
            .usage_for(config, &decoded)
            .map_err(|_| CasError::Integrity("committed authority lineage is inconsistent"))?;
        let disposition = state
            .resources
            .apply_new(&decoded.resource, budget)
            .map_err(|error| {
                if error.code() == crate::FQUARRY_REF_236 {
                    CasError::BudgetExceeded("authorized replay exceeds its resource budget")
                } else {
                    CasError::Integrity("committed reservation violates its resource laws")
                }
            })?;
        if disposition != entry.recorded_at().disposition {
            return Err(CasError::Integrity("authorized disposition changed on replay").into());
        }
        credit_release(&decoded, &mut usage)?;
        let projected = validate_recorded(
            &decoded.command.charter,
            &decoded.command.path,
            &decoded.intent,
            &usage,
        )
        .map_err(|_| {
            CasError::Integrity("committed authority violates its grant or exposure limits")
        })?;
        state.exposure.extend(projected);
        state.economics.apply_new(
            config,
            &decoded.resource,
            &decoded.command.resource,
            &decoded.command.economics,
            budget,
        )?;
        if matches!(
            decoded.command.resource.operation(),
            ReservationOperation::Reserve { .. }
        ) {
            state.lineages.insert(
                decoded.resource.identity().effect.clone(),
                accounts(&decoded.command),
            );
        }
    }
    Ok(state)
}

fn receipt_query(
    decoded: &DecodedRequest,
    snapshot: &AuthoritySnapshot,
) -> Result<ReceiptQuery, CellError> {
    let fields = decoded.intent.fields();
    let leaf = snapshot
        .path
        .last()
        .ok_or(AuthorityError::ScopeUnavailable)?;
    Ok(ReceiptQuery {
        actor: snapshot.current.authenticated_actor.clone(),
        workload: snapshot.current.authenticated_workload.clone(),
        mandate: leaf.fields().id.clone(),
        company: fields.company.clone(),
        world: fields.world.clone(),
        scope: fields.scope.clone(),
        purpose: fields.purpose.clone(),
        class: fields.class,
        clock: fields.clock,
        occurrence: fields.occurrence.clone(),
        payload: fields.payload.clone(),
    })
}

/// The current resolver runs before identity lookup under the publication lock.
/// Exact retries and fresh-occurrence aliases require current receipt access but
/// do not re-admit an already committed effect against new holds or capacities.
pub fn commit_authorized_reservation<R>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    resolve: R,
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<AuthoritySnapshot, CellError>,
{
    commit_authorized_reservation_with_checkpoint(
        writer,
        config,
        request,
        limits,
        budget,
        resolve,
        || Ok(()),
    )
}

/// Current-authority and resource admission with a final checkpoint after
/// immutable preparation and before the cell publishes RECOVERY or HEAD.
/// A proven pre-effect interruption may return CellError::PrePublicationAborted.
/// Exact retries return their stored result; publication has no later checkpoint.
pub fn commit_authorized_reservation_with_checkpoint<R, P>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    resolve: R,
    before_publish: P,
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<AuthoritySnapshot, CellError>,
    P: FnOnce() -> Result<(), CellError>,
{
    commit_with_evidence(
        writer,
        config,
        request,
        limits,
        budget,
        (
            |journal: &VerifiedJournal| resolve(journal).map(|authority| (authority, ())),
            |_: &ActionIntent, _: &AuthoritySnapshot, ()| Ok(()),
        ),
        (before_publish, None, |_: &[EconomicEvent]| Ok(())),
    )
}

/// Authorized reservation commit with a [`BoundaryFaultHook`] threaded through
/// the cell's real publication barriers (`GATE-AUTH-01` crash/recovery drills).
pub fn commit_authorized_reservation_with_fault_hook<R>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    resolve: R,
    fault: &BoundaryFaultHook,
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<AuthoritySnapshot, CellError>,
{
    commit_with_evidence(
        writer,
        config,
        request,
        limits,
        budget,
        (
            |journal: &VerifiedJournal| resolve(journal).map(|authority| (authority, ())),
            |_: &ActionIntent, _: &AuthoritySnapshot, ()| Ok(()),
        ),
        (|| Ok(()), Some(fault), |_: &[EconomicEvent]| Ok(())),
    )
}

/// Re-evaluate instrument evidence against the actual resource scope and time
/// under the publication fence. Both the prepared action and current authority
/// must bind the complete resolved obligation digest. This path never turns a
/// supplied clear-hold flag into permission to skip a missing assessment.
///
/// Exact retries and transition aliases only recover their recorded outcome;
/// they still require current receipt visibility but do not re-release resources
/// or re-evaluate a past decision against a later obligation revision.
pub fn commit_obligation_checked_reservation<R>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    resolve: R,
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<ObligationAuthoritySnapshot, CellError>,
{
    commit_obligation_checked_reservation_with_checkpoint(
        writer,
        config,
        request,
        limits,
        budget,
        resolve,
        || Ok(()),
    )
}

/// Obligation-checked admission with the same pre-publication checkpoint as
/// commit_authorized_reservation_with_checkpoint. All obligation evaluation and
/// evidence-digest checks complete before the final publication checkpoint.
pub fn commit_obligation_checked_reservation_with_checkpoint<R, P>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    resolve: R,
    before_publish: P,
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<ObligationAuthoritySnapshot, CellError>,
    P: FnOnce() -> Result<(), CellError>,
{
    commit_obligation_checked_reservation_with_economic_check(
        writer,
        config,
        request,
        limits,
        budget,
        resolve,
        (before_publish, |_: &[EconomicEvent]| Ok(())),
    )
}

/// Check the complete prospective economic projection while the company-cell
/// fence is held. The last argument is `(before_publish, check_economics)`. The
/// economic check runs only for a new successful transition; aliases, exact
/// retries and refused resource/authority admission do not invoke it.
pub fn commit_obligation_checked_reservation_with_economic_check<R, P, V>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    resolve: R,
    (before_publish, check_economics): (P, V),
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<ObligationAuthoritySnapshot, CellError>,
    P: FnOnce() -> Result<(), CellError>,
    V: FnOnce(&[EconomicEvent]) -> Result<(), CellError>,
{
    commit_with_evidence(
        writer,
        config,
        request,
        limits,
        budget,
        (
            |journal: &VerifiedJournal| {
                resolve(journal).map(|value| (value.authority, value.obligations))
            },
            |intent: &ActionIntent,
             authority: &AuthoritySnapshot,
             obligations: Option<ResolvedObligations>| {
                let obligations = obligations.ok_or(AuthorityError::ObligationEvidenceRequired)?;
                let key = ReadSetKey::new(OBLIGATIONS_READ)?;
                if intent.fields().basis.read_versions.get(&key) != Some(obligations.digest())
                    || authority.current.basis.read_versions.get(&key) != Some(obligations.digest())
                {
                    return Err(AuthorityError::StaleBasis(
                        "the action does not bind its current obligation evidence",
                    )
                    .into());
                }
                let decision = obligations.evaluate(&ObligationContext {
                    company: EntityId::new(config.context().cell())
                        .map_err(|_| AuthorityError::ScopeUnavailable)?,
                    world: config.context().world().clone(),
                    scope: AuthorityScope::new(
                        config.scope().asset.clone(),
                        config.scope().support.clone(),
                    )?,
                    evidence_cut: config.context().cut().clone(),
                    at: authority.current.at,
                    interval: config.scope().interval,
                })?;
                if decision.hold() != HoldState::Clear {
                    return Err(AuthorityError::ObligationEvidenceRequired.into());
                }
                Ok(())
            },
        ),
        (before_publish, None, check_economics),
    )
}

fn commit_with_evidence<R, E, G, P, V>(
    writer: &mut CellWriter,
    config: &ReservationConfig,
    request: &EffectRequest,
    limits: ReservationLimits,
    budget: DecodeBudget,
    checks: (R, G),
    publish: (P, Option<&BoundaryFaultHook>, V),
) -> Result<CommittedAppend, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<(AuthoritySnapshot, E), CellError>,
    G: FnOnce(&ActionIntent, &AuthoritySnapshot, E) -> Result<(), CellError>,
    P: FnOnce() -> Result<(), CellError>,
    V: FnOnce(&[EconomicEvent]) -> Result<(), CellError>,
{
    let (resolve, guard) = checks;
    let (before_publish, fault, check_economics) = publish;
    let decoded = decode_request(config, request, budget)?;
    let snapshot = RefCell::new(None);
    let receipt_guard = |journal: &VerifiedJournal, _: &EffectRequest| {
        let (current, evidence) = resolve(journal)?;
        let query = receipt_query(&decoded, &current)?;
        authorize_receipt(&current.charter, &current.path, &query, &current.current)?;
        check_receipt_scope(config, journal, budget)?;
        snapshot.replace(Some((current, evidence)));
        Ok(())
    };
    let admit = |journal: &VerifiedJournal, _: &EffectRequest| {
        let (current, evidence) = snapshot
            .borrow_mut()
            .take()
            .ok_or(CasError::Integrity("current authority snapshot is missing"))?;
        if current.charter != decoded.command.charter || current.path != decoded.command.path {
            return Err(AuthorityError::MandateUnavailable(
                "prepared grants differ from the current authenticated grants",
            )
            .into());
        }
        guard(&decoded.intent, &current, evidence)?;
        let mut state = replay_authorized_reservations(config, journal, limits, budget)?;
        let mut usage = state.usage_for(config, &decoded)?;
        let resource_disposition = match state.resources.apply_new(&decoded.resource, budget) {
            Ok(disposition) => Some(disposition),
            Err(error) if error.is_resource_unavailable() => None,
            Err(error) => return Err(resource_error(error)),
        };
        if resource_disposition.is_some() {
            credit_release(&decoded, &mut usage)?;
        }
        match authorize(
            &current.charter,
            &current.path,
            &decoded.intent,
            &current.current,
            &usage,
        ) {
            Ok(_) => {
                if let Some(disposition) = resource_disposition {
                    state.economics.apply_new(
                        config,
                        &decoded.resource,
                        &decoded.command.resource,
                        &decoded.command.economics,
                        budget,
                    )?;
                    check_economics(state.economic_events())?;
                    Ok(disposition)
                } else {
                    Ok(FrameDisposition::Refused)
                }
            }
            Err(AuthorityError::SharedResourceUnavailable) => Ok(FrameDisposition::Refused),
            Err(error) => Err(error.into()),
        }
    };
    match fault {
        Some(hook) => writer.commit_scoped_with_checkpoint_and_fault(
            request,
            receipt_guard,
            admit,
            before_publish,
            hook,
        ),
        None => writer.commit_scoped_with_checkpoint(request, receipt_guard, admit, before_publish),
    }
}

/// Query the original occurrence under current visibility. Neither missing and
/// present receipts nor conflicting payloads are exposed before access admission.
pub fn authorized_reservation_status<R>(
    cell: &Cell,
    config: &ReservationConfig,
    request: &EffectRequest,
    budget: DecodeBudget,
    resolve: R,
) -> Result<Option<StoredDisposition>, CellError>
where
    R: FnOnce(&VerifiedJournal) -> Result<AuthoritySnapshot, CellError>,
{
    let decoded = decode_request(config, request, budget)?;
    cell.status_guarded(&request.identity().occurrence, |journal| {
        let current = resolve(journal)?;
        let query = receipt_query(&decoded, &current)?;
        authorize_receipt(&current.charter, &current.path, &query, &current.current)?;
        check_receipt_scope(config, journal, budget)?;
        journal.effect_index().preflight(request)?;
        Ok(())
    })
}

fn resource_error(error: ReservationError) -> CellError {
    match error {
        ReservationError::ContextMismatch(reason) | ReservationError::Predecessor(reason) => {
            CasError::ContextMismatch(reason).into()
        }
        ReservationError::Invalid(reason) => CasError::Integrity(reason).into(),
        ReservationError::BudgetExceeded(reason) => CasError::BudgetExceeded(reason).into(),
        ReservationError::ResourceUnavailable(_) => {
            AuthorityError::SharedResourceUnavailable.into()
        }
        ReservationError::Wire(error) => error.into(),
        ReservationError::Effect(error) => error.into(),
    }
}
