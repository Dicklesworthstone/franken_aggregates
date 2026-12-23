//! Exact coupled resource reservations and ticket revisions (BD-049.01, §33.5).
//!
//! This pure reducer admits resources, not authority. Its inputs must already be
//! scoped and authorized by the caller. `apply_new` consumes distinct successful
//! transitions only: the journal's effect index owns exact and alias retries.
//! These integer resource accounts are not the full parcel custody model or an
//! external book. A resource quantum names a registered unit/basis definition;
//! this module never guesses conversions or manufactures a measured opening.

use std::collections::BTreeMap;
use std::fmt;

use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, EntityId, SupportId, UnitId};
use fquarry_core::refusal::RefusalCode;
use fquarry_core::time::HalfOpenInterval;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WireError, WireErrorKind};
use serde::{Deserialize, Serialize};

use crate::effect::{EffectError, EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use crate::journal::JournalContext;
use crate::{FQUARRY_REF_231, FQUARRY_REF_232, FQUARRY_REF_236};

pub const FQUARRY_REF_304: &str = RefusalCode::Ref304.as_str();
pub const RESERVATION_REQUEST_SCHEMA: &str = "fquarry.reservation-request.v1";
const CONFIG_SCHEMA: &str = "fquarry.reservation-config.v1";
const CONFIG_DOMAIN: &[u8] = b"fquarry.reservation-config.v1\0";
const MAX_RESOURCES: usize = 64;
const MAX_REFERENCE_BYTES: usize = 1024;

/// Physical resource scope within the configured company, world and evidence cut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReservationScope {
    pub asset: EntityId,
    pub support: SupportId,
    pub interval: HalfOpenInterval,
}

/// A named opening in integer quanta of a registered unit/basis definition.
///
/// Two eligibility predicates on one physical balance must refer to the same
/// resource ID. Separate IDs mean separate balances, not alternate stock labels.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResourceSpec {
    id: String,
    unit: UnitId,
    quantum: String,
    opening: ExactU128,
}

impl ResourceSpec {
    pub fn new(
        id: &str,
        unit: UnitId,
        quantum: &str,
        opening: u128,
    ) -> Result<Self, ReservationError> {
        validate_reference(id)?;
        validate_reference(unit.as_str())?;
        validate_reference(quantum)?;
        Ok(Self {
            id: id.to_owned(),
            unit,
            quantum: quantum.to_owned(),
            opening: ExactU128(opening),
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn unit(&self) -> &UnitId {
        &self.unit
    }

    pub fn quantum(&self) -> &str {
        &self.quantum
    }

    pub fn opening(&self) -> u128 {
        self.opening.value()
    }
}

/// Each operation supplies every configured resource, including explicit zeros.
/// Missing axes are not interpreted as a free resource or an implicit conversion.
pub type ResourceAmounts = BTreeMap<String, ExactU128>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ReservationOperation {
    Reserve {
        amounts: ResourceAmounts,
    },
    Fulfil {
        amounts: ResourceAmounts,
    },
    /// `ticket` is the original fulfilment transition; amounts replace its whole
    /// current vector. The effect identity's predecessor is its current revision.
    Correct {
        ticket: EffectTransitionKey,
        amounts: ResourceAmounts,
    },
    /// Discharge only an unfulfilled portion of the promise; never physical stock.
    Release {
        amounts: ResourceAmounts,
    },
}

impl ReservationOperation {
    fn amounts(&self) -> &ResourceAmounts {
        match self {
            Self::Reserve { amounts }
            | Self::Fulfil { amounts }
            | Self::Correct { amounts, .. }
            | Self::Release { amounts } => amounts,
        }
    }

    fn phase(&self) -> EffectPhase {
        match self {
            Self::Reserve { .. } => EffectPhase::Reserved,
            Self::Fulfil { .. } => EffectPhase::Fulfilled,
            Self::Correct { .. } => EffectPhase::Corrected,
            Self::Release { .. } => EffectPhase::Released,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReservationCommand {
    schema: String,
    configuration: WireDigest,
    event: EffectTransitionKey,
    at: PosixNanos,
    operation: ReservationOperation,
}

impl ReservationCommand {
    pub fn at(&self) -> PosixNanos {
        self.at
    }

    pub fn operation(&self) -> &ReservationOperation {
        &self.operation
    }
}

/// An independently supplied opening and interpretation, bound into every request.
///
/// The digest covers the exact opening, resource definitions, physical scope and
/// the complete cell/Sim-world/evidence-cut identity. Replaying the same history
/// with a different opening or unit therefore fails, rather than inflating stock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReservationConfig {
    context: JournalContext,
    scope: ReservationScope,
    resources: BTreeMap<String, ResourceSpec>,
    digest: WireDigest,
}

fn configuration_bytes(
    context: &JournalContext,
    scope: &ReservationScope,
    resources: &BTreeMap<String, ResourceSpec>,
) -> Result<Vec<u8>, ReservationError> {
    #[derive(Serialize)]
    struct ConfigBinding<'a> {
        schema: &'static str,
        cell: &'a str,
        world: &'a fquarry_core::ids::WorldRef,
        cut: &'a fquarry_core::ids::EvidenceCutId,
        scope: &'a ReservationScope,
        resources: &'a BTreeMap<String, ResourceSpec>,
    }
    Ok(to_jcs_bytes(
        &ConfigBinding {
            schema: CONFIG_SCHEMA,
            cell: context.cell(),
            world: context.world(),
            cut: context.cut(),
            scope,
            resources,
        },
        DecodeBudget::standard(),
    )?)
}

impl ReservationConfig {
    pub fn new(
        context: JournalContext,
        scope: ReservationScope,
        resources: Vec<ResourceSpec>,
    ) -> Result<Self, ReservationError> {
        if resources.is_empty() || resources.len() > MAX_RESOURCES {
            return Err(ReservationError::BudgetExceeded(
                "resource count must be between one and 64",
            ));
        }
        validate_reference(context.cell())?;
        validate_reference(context.cut().as_str())?;
        if let fquarry_core::ids::WorldRef::Sim(run, world) = context.world() {
            validate_reference(run.as_str())?;
            validate_reference(world.as_str())?;
        } else {
            return Err(ReservationError::Invalid("resource context is not Sim"));
        }
        validate_reference(scope.asset.as_str())?;
        validate_reference(scope.support.as_str())?;
        let mut indexed = BTreeMap::new();
        for spec in resources {
            if indexed.insert(spec.id.clone(), spec).is_some() {
                return Err(ReservationError::Invalid("duplicate physical resource ID"));
            }
        }
        let encoded = configuration_bytes(&context, &scope, &indexed)?;
        let mut hash = blake3::Hasher::new();
        hash.update(CONFIG_DOMAIN);
        hash.update(&encoded);
        let digest = WireDigest::parse_hex(hash.finalize().to_hex().as_str())?;
        Ok(Self {
            context,
            scope,
            resources: indexed,
            digest,
        })
    }

    pub fn context(&self) -> &JournalContext {
        &self.context
    }

    pub fn digest(&self) -> &WireDigest {
        &self.digest
    }

    /// Export the bounded canonical configuration used by the digest and requests.
    ///
    /// These bytes include the exact openings, units, physical scope and full
    /// Sim-world context. They can be passed to an independent resource replay
    /// checker, which must obtain its expected digest separately. Export does not
    /// authenticate the openings, establish authority or qualify the replay.
    pub fn configuration_bytes(&self) -> Result<Vec<u8>, ReservationError> {
        configuration_bytes(&self.context, &self.scope, &self.resources)
    }

    pub fn scope(&self) -> &ReservationScope {
        &self.scope
    }

    pub fn resources(&self) -> &BTreeMap<String, ResourceSpec> {
        &self.resources
    }

    pub fn request(
        &self,
        identity: EffectIdentity,
        at: PosixNanos,
        operation: ReservationOperation,
        budget: DecodeBudget,
    ) -> Result<EffectRequest, ReservationError> {
        self.validate_operation(&identity, at, &operation)?;
        let command = ReservationCommand {
            schema: RESERVATION_REQUEST_SCHEMA.to_owned(),
            configuration: self.digest.clone(),
            event: identity.transition.clone(),
            at,
            operation,
        };
        let bytes = to_jcs_bytes(&command, budget)?;
        Ok(EffectRequest::new(identity, &bytes, budget)?)
    }

    /// Validate every recorded request, including aliases and refusals, before a
    /// resource fold. Structural validation does not re-admit a refused attempt.
    pub fn validate_request(
        &self,
        request: &EffectRequest,
        budget: DecodeBudget,
    ) -> Result<ReservationCommand, ReservationError> {
        let (command, canonical): (ReservationCommand, _) =
            from_strict_json(request.body(), budget)?;
        if canonical != request.body() || to_jcs_bytes(&command, budget)? != canonical {
            return Err(ReservationError::Invalid(
                "reservation body has an alternate wire shape",
            ));
        }
        if command.schema != RESERVATION_REQUEST_SCHEMA {
            return Err(ReservationError::Invalid(
                "reservation schema is unsupported",
            ));
        }
        if command.configuration != self.digest {
            return Err(ReservationError::ContextMismatch(
                "resource opening, scope or interpretation changed",
            ));
        }
        if command.event != request.identity().transition {
            return Err(ReservationError::Invalid(
                "authoritative event does not match transition",
            ));
        }
        self.validate_operation(request.identity(), command.at, &command.operation)?;
        Ok(command)
    }

    fn validate_operation(
        &self,
        identity: &EffectIdentity,
        at: PosixNanos,
        operation: &ReservationOperation,
    ) -> Result<(), ReservationError> {
        for id in [
            identity.occurrence.as_str(),
            identity.effect.as_str(),
            identity.transition.as_str(),
        ] {
            validate_reference(id)?;
        }
        if let Some(predecessor) = &identity.predecessor {
            validate_reference(predecessor.as_str())?;
            if predecessor == &identity.transition {
                return Err(ReservationError::Predecessor("transition precedes itself"));
            }
        }
        if identity.phase != operation.phase() {
            return Err(ReservationError::Invalid(
                "operation and effect phase differ",
            ));
        }
        if matches!(operation, ReservationOperation::Reserve { .. })
            != identity.predecessor.is_none()
        {
            return Err(ReservationError::Predecessor(
                "reserve requires no predecessor; later operations require one",
            ));
        }
        if !self.scope.interval.contains(at) {
            return Err(ReservationError::ContextMismatch(
                "event is outside resource interval",
            ));
        }
        let amounts = operation.amounts();
        if amounts.len() != self.resources.len() || !amounts.keys().eq(self.resources.keys()) {
            return Err(ReservationError::Invalid(
                "every physical resource axis must be explicit",
            ));
        }
        if let ReservationOperation::Correct { ticket, .. } = operation {
            validate_reference(ticket.as_str())?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReservationLimits {
    pub max_effects: usize,
    pub max_tickets: usize,
}

impl Default for ReservationLimits {
    fn default() -> Self {
        Self {
            max_effects: 4096,
            max_tickets: 65_536,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceBalance {
    pub physical: u128,
    pub reserved: u128,
    pub free: u128,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TicketState {
    revision: EffectTransitionKey,
    at: PosixNanos,
    amounts: ResourceAmounts,
}

impl TicketState {
    pub fn revision(&self) -> &EffectTransitionKey {
        &self.revision
    }

    /// Modeled event time of the ticket's current revision.
    pub fn at(&self) -> PosixNanos {
        self.at
    }

    pub fn amounts(&self) -> &ResourceAmounts {
        &self.amounts
    }
}

/// Current resource state for one admitted business effect at the replayed head.
///
/// Ticket keys are original fulfilment transitions; each value names its current
/// revision, revision time and replacement amounts. All amounts use the resource
/// configuration's integer quanta. This view grants no authority for another action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ReservationEffectState<'a> {
    pub effect: &'a DomainEffectKey,
    pub reservation_transition: &'a EffectTransitionKey,
    pub reserved_at: PosixNanos,
    pub remaining: &'a ResourceAmounts,
    pub released: &'a ResourceAmounts,
    pub tickets: &'a BTreeMap<EffectTransitionKey, TicketState>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Reservation {
    transition: EffectTransitionKey,
    at: PosixNanos,
    remaining: ResourceAmounts,
    released: ResourceAmounts,
    tickets: BTreeMap<EffectTransitionKey, TicketState>,
}

/// Disposable exact resource projection; publication and retry identity are external.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReservationState {
    config: ReservationConfig,
    limits: ReservationLimits,
    balances: BTreeMap<String, ResourceBalance>,
    reservations: BTreeMap<DomainEffectKey, Reservation>,
    ticket_count: usize,
}

impl ReservationState {
    pub fn new(config: &ReservationConfig, limits: ReservationLimits) -> Self {
        Self {
            config: config.clone(),
            limits,
            balances: config
                .resources
                .iter()
                .map(|(id, spec)| {
                    (
                        id.clone(),
                        ResourceBalance {
                            physical: spec.opening(),
                            reserved: 0,
                            free: spec.opening(),
                        },
                    )
                })
                .collect(),
            reservations: BTreeMap::new(),
            ticket_count: 0,
        }
    }

    pub fn balance(&self, resource: &str) -> Option<ResourceBalance> {
        self.balances.get(resource).copied()
    }

    pub fn outstanding(&self, effect: &DomainEffectKey, resource: &str) -> Option<u128> {
        self.reservations
            .get(effect)?
            .remaining
            .get(resource)
            .map(|v| v.value())
    }

    pub fn ticket(
        &self,
        effect: &DomainEffectKey,
        ticket: &EffectTransitionKey,
    ) -> Option<&TicketState> {
        self.reservations.get(effect)?.tickets.get(ticket)
    }

    /// Inspect an existing reservation without creating one or changing balances.
    /// Completed effects remain visible because their tickets and releases are
    /// still authoritative; a never-admitted effect returns `None`.
    pub fn effect_state(&self, effect: &DomainEffectKey) -> Option<ReservationEffectState<'_>> {
        let (effect, reservation) = self.reservations.get_key_value(effect)?;
        Some(ReservationEffectState {
            effect,
            reservation_transition: &reservation.transition,
            reserved_at: reservation.at,
            remaining: &reservation.remaining,
            released: &reservation.released,
            tickets: &reservation.tickets,
        })
    }

    pub fn reservation_count(&self) -> usize {
        self.reservations.len()
    }

    pub fn ticket_count(&self) -> usize {
        self.ticket_count
    }

    /// Apply one newly admitted transition, or return an error without mutation.
    ///
    /// Exact and alias retries must be resolved by `EffectIndex` first. Refused
    /// records are validated but not applied. Corrections after any discharge are
    /// withheld pending an explicit amendment/adjustment path, so they cannot
    /// silently recreate a discharged obligation. A completed, unreleased ticket
    /// remains correctable and restores its unsatisfied promise with its stock.
    pub fn apply_new(
        &mut self,
        request: &EffectRequest,
        budget: DecodeBudget,
    ) -> Result<FrameDisposition, ReservationError> {
        let command = self.config.validate_request(request, budget)?;
        let identity = request.identity();
        let amounts = command.operation.amounts();
        if !matches!(command.operation, ReservationOperation::Correct { .. })
            && amounts.values().all(|amount| amount.value() == 0)
        {
            return Err(ReservationError::ResourceUnavailable(
                "empty resource transition",
            ));
        }
        let mut balances = self.balances.clone();
        let mut ticket_count = self.ticket_count;
        let mut reservation = if matches!(command.operation, ReservationOperation::Reserve { .. }) {
            if self.reservations.contains_key(&identity.effect) {
                return Err(ReservationError::ResourceUnavailable(
                    "business effect already has a reservation",
                ));
            }
            if self.reservations.len() >= self.limits.max_effects {
                return Err(ReservationError::BudgetExceeded(
                    "reservation state limit exhausted",
                ));
            }
            Reservation {
                transition: identity.transition.clone(),
                at: command.at,
                remaining: amounts.clone(),
                released: amounts
                    .keys()
                    .map(|id| (id.clone(), ExactU128(0)))
                    .collect(),
                tickets: BTreeMap::new(),
            }
        } else {
            let prior = self.reservations.get(&identity.effect).ok_or(
                ReservationError::ResourceUnavailable("business effect has no reservation"),
            )?;
            if command.at < prior.at {
                return Err(ReservationError::ContextMismatch(
                    "event predates reservation",
                ));
            }
            if !matches!(command.operation, ReservationOperation::Correct { .. })
                && identity.predecessor.as_ref() != Some(&prior.transition)
            {
                return Err(ReservationError::Predecessor(
                    "operation does not name its reservation",
                ));
            }
            prior.clone()
        };

        match &command.operation {
            ReservationOperation::Reserve { .. } => {
                for (id, amount) in amounts {
                    let balance = balances
                        .get_mut(id)
                        .ok_or(ReservationError::Invalid("resource state axis is missing"))?;
                    balance.free = subtract(balance.free, amount.value())?;
                    balance.reserved = add(balance.reserved, amount.value())?;
                }
            }
            ReservationOperation::Fulfil { .. } => {
                if reservation.tickets.contains_key(&identity.transition) {
                    return Err(ReservationError::ResourceUnavailable(
                        "ticket already applied",
                    ));
                }
                if ticket_count >= self.limits.max_tickets {
                    return Err(ReservationError::BudgetExceeded(
                        "ticket state limit exhausted",
                    ));
                }
                for (id, amount) in amounts {
                    let balance = balances
                        .get_mut(id)
                        .ok_or(ReservationError::Invalid("resource state axis is missing"))?;
                    let remaining = subtract(reservation.remaining[id].value(), amount.value())?;
                    balance.physical = subtract(balance.physical, amount.value())?;
                    balance.reserved = subtract(balance.reserved, amount.value())?;
                    reservation
                        .remaining
                        .insert(id.clone(), ExactU128(remaining));
                }
                reservation.tickets.insert(
                    identity.transition.clone(),
                    TicketState {
                        revision: identity.transition.clone(),
                        at: command.at,
                        amounts: amounts.clone(),
                    },
                );
                ticket_count = ticket_count
                    .checked_add(1)
                    .ok_or(ReservationError::BudgetExceeded("ticket counter overflow"))?;
            }
            ReservationOperation::Correct { ticket, .. } => {
                if reservation.released.values().any(|v| v.value() != 0) {
                    return Err(ReservationError::ResourceUnavailable(
                        "correction after discharge requires an explicit amendment",
                    ));
                }
                let prior =
                    reservation
                        .tickets
                        .get(ticket)
                        .ok_or(ReservationError::Predecessor(
                            "correction names no original ticket",
                        ))?;
                if identity.predecessor.as_ref() != Some(&prior.revision) {
                    return Err(ReservationError::Predecessor(
                        "correction does not name current ticket revision",
                    ));
                }
                if command.at < prior.at {
                    return Err(ReservationError::ContextMismatch(
                        "correction predates current revision",
                    ));
                }
                if &prior.amounts == amounts {
                    return Err(ReservationError::ResourceUnavailable(
                        "correction changes no resources",
                    ));
                }
                for (id, amount) in amounts {
                    let old = prior.amounts[id].value();
                    let balance = balances
                        .get_mut(id)
                        .ok_or(ReservationError::Invalid("resource state axis is missing"))?;
                    let remaining =
                        replace_debit(reservation.remaining[id].value(), old, amount.value())?;
                    balance.physical = replace_debit(balance.physical, old, amount.value())?;
                    balance.reserved = replace_debit(balance.reserved, old, amount.value())?;
                    reservation
                        .remaining
                        .insert(id.clone(), ExactU128(remaining));
                }
                reservation.tickets.insert(
                    ticket.clone(),
                    TicketState {
                        revision: identity.transition.clone(),
                        at: command.at,
                        amounts: amounts.clone(),
                    },
                );
            }
            ReservationOperation::Release { .. } => {
                for (id, amount) in amounts {
                    let balance = balances
                        .get_mut(id)
                        .ok_or(ReservationError::Invalid("resource state axis is missing"))?;
                    let remaining = subtract(reservation.remaining[id].value(), amount.value())?;
                    let released = add(reservation.released[id].value(), amount.value())?;
                    balance.reserved = subtract(balance.reserved, amount.value())?;
                    balance.free = add(balance.free, amount.value())?;
                    reservation
                        .remaining
                        .insert(id.clone(), ExactU128(remaining));
                    reservation.released.insert(id.clone(), ExactU128(released));
                }
            }
        }
        // Recheck all dimensions before installing either the balances or lease.
        for (id, balance) in &balances {
            if balance.physical > self.config.resources[id].opening()
                || balance.physical.checked_sub(balance.reserved) != Some(balance.free)
            {
                return Err(ReservationError::Invalid(
                    "resource conservation invariant failed",
                ));
            }
        }
        self.balances = balances;
        self.reservations
            .insert(identity.effect.clone(), reservation);
        self.ticket_count = ticket_count;
        Ok(
            if matches!(command.operation, ReservationOperation::Correct { .. }) {
                FrameDisposition::Compensated
            } else {
                FrameDisposition::Committed
            },
        )
    }
}

fn subtract(balance: u128, debit: u128) -> Result<u128, ReservationError> {
    balance
        .checked_sub(debit)
        .ok_or(ReservationError::ResourceUnavailable(
            "coupled resource or reservation residual is unavailable",
        ))
}

fn add(balance: u128, amount: u128) -> Result<u128, ReservationError> {
    balance
        .checked_add(amount)
        .ok_or(ReservationError::Invalid("resource arithmetic overflow"))
}

fn replace_debit(balance: u128, old: u128, new: u128) -> Result<u128, ReservationError> {
    if new >= old {
        subtract(balance, new - old)
    } else {
        add(balance, old - new)
    }
}

fn validate_reference(reference: &str) -> Result<(), ReservationError> {
    if reference.len() > MAX_REFERENCE_BYTES {
        Err(ReservationError::BudgetExceeded(
            "resource reference exceeds byte limit",
        ))
    } else if reference.is_empty()
        || reference
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        Err(ReservationError::Invalid("invalid resource reference"))
    } else {
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReservationError {
    ContextMismatch(&'static str),
    Predecessor(&'static str),
    Invalid(&'static str),
    BudgetExceeded(&'static str),
    ResourceUnavailable(&'static str),
    Wire(WireError),
    Effect(EffectError),
}

impl ReservationError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::ContextMismatch(_) | Self::Predecessor(_) => FQUARRY_REF_231,
            Self::Invalid(_) => FQUARRY_REF_232,
            Self::BudgetExceeded(_) => FQUARRY_REF_236,
            Self::ResourceUnavailable(_) => FQUARRY_REF_304,
            Self::Wire(error) if error.kind == WireErrorKind::DecodeBudgetExceeded => {
                FQUARRY_REF_236
            }
            Self::Wire(_) => FQUARRY_REF_232,
            Self::Effect(error) => error.code(),
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::ContextMismatch(_) | Self::Predecessor(_) | Self::ResourceUnavailable(_) => 6,
            Self::Effect(error) => error.exit_code(),
            _ => 8,
        }
    }

    pub fn is_resource_unavailable(&self) -> bool {
        matches!(self, Self::ResourceUnavailable(_))
    }
}

impl From<WireError> for ReservationError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

impl From<EffectError> for ReservationError {
    fn from(error: EffectError) -> Self {
        Self::Effect(error)
    }
}

impl fmt::Display for ReservationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): ", self.code(), self.exit_code())?;
        match self {
            Self::ContextMismatch(reason)
            | Self::Predecessor(reason)
            | Self::Invalid(reason)
            | Self::BudgetExceeded(reason)
            | Self::ResourceUnavailable(reason) => f.write_str(reason),
            Self::Wire(_) | Self::Effect(_) => f.write_str("invalid reservation request encoding"),
        }
    }
}

impl std::error::Error for ReservationError {}
