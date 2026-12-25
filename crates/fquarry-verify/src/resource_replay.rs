//! Independent reservation arithmetic over the journal witness boundary (BD-009).
//!
//! The producer's incremental balance reducer is not linked. This reconstruction
//! accounts for original promises, explicit releases and current ticket debits,
//! then derives physical, reserved and free quantities from those totals. It
//! checks resource arithmetic only, never current authority, holds or whether an
//! opening was measured. All inputs and output remain scoped synthetic evidence.

use std::collections::BTreeMap;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::gates::trust_root::TrustRoot;
use crate::journal_replay::{
    JournalReplayError, JournalReplayExpectation, JournalReplayReport, Phase, REPLAY_BUDGET,
    ReplayRecordView, ReplayWorld, WitnessCheckpoint, verify_with_record_checks,
};

pub const RESOURCE_CONFIGURATION_SCHEMA: &str = "fquarry.reservation-config.v1";
const CONFIGURATION_DOMAIN: &[u8] = b"fquarry.reservation-config.v1\0";
const REQUEST_SCHEMA: &str = "fquarry.reservation-request.v1";
const AUTHORIZED_SCHEMA: &str = "fquarry.authorized-reservation.v1";
const MAX_RESOURCES: usize = 64;
const MAX_RECORDS: usize = 4096;
/// Recognitions one delivery or ticket correction may carry.
const MAX_POSTINGS: usize = 32;

/// Exact mirror of the producer's configuration digest preimage. The caller pins
/// the domain-separated digest independently; a file cannot authenticate itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceConfiguration {
    pub schema: String,
    pub cell: String,
    pub world: ReplayWorld,
    pub cut: String,
    pub scope: ResourceScope,
    pub resources: BTreeMap<String, ResourceDefinition>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceScope {
    pub asset: String,
    pub support: String,
    pub interval: ResourceInterval,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceInterval {
    pub start: PosixNanos,
    pub end: PosixNanos,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceDefinition {
    pub id: String,
    pub unit: String,
    pub quantum: String,
    pub opening: ExactU128,
}

impl ResourceConfiguration {
    pub fn digest(&self) -> Result<WireDigest, JournalReplayError> {
        self.validate()?;
        let canonical = to_jcs_bytes(self, REPLAY_BUDGET)?;
        let mut hash = blake3::Hasher::new();
        hash.update(CONFIGURATION_DOMAIN);
        hash.update(&canonical);
        Ok(WireDigest::parse_hex(hash.finalize().to_hex().as_str())?)
    }

    fn validate(&self) -> Result<(), JournalReplayError> {
        if self.resources.is_empty() || self.resources.len() > MAX_RESOURCES {
            return Err(JournalReplayError::Budget);
        }
        let ReplayWorld::Sim(run, world) = &self.world;
        if self.schema != RESOURCE_CONFIGURATION_SCHEMA
            || [
                &self.cell,
                &self.cut,
                run,
                world,
                &self.scope.asset,
                &self.scope.support,
            ]
            .into_iter()
            .any(|value| !identifier(value))
            || self.scope.interval.start >= self.scope.interval.end
        {
            return Err(JournalReplayError::Wire);
        }
        for (id, definition) in &self.resources {
            if id != &definition.id
                || [id, &definition.unit, &definition.quantum]
                    .into_iter()
                    .any(|value| !identifier(value))
            {
                return Err(JournalReplayError::Wire);
            }
        }
        Ok(())
    }
}

/// Require canonical bytes and exact decimal-string quantities before replay.
pub fn decode_resource_configuration(
    raw: &[u8],
) -> Result<ResourceConfiguration, JournalReplayError> {
    let configuration: ResourceConfiguration = strict(raw)?;
    configuration.validate()?;
    Ok(configuration)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResourceBalance {
    pub unit: String,
    pub quantum: String,
    pub opening: ExactU128,
    pub physical: ExactU128,
    pub reserved: ExactU128,
    pub free: ExactU128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ResourceJournalKind {
    Empty,
    PlainReservation,
    AuthorizedReservation,
}

/// A sealed result of this checker, not a gate verdict or authority grant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResourceReplayReport {
    schema: String,
    journal: JournalReplayReport,
    configuration: WireDigest,
    scope: ResourceScope,
    journal_kind: ResourceJournalKind,
    verification_scope: &'static str,
    balances: BTreeMap<String, ResourceBalance>,
    reservations: ExactU128,
    open_reservations: ExactU128,
    tickets: ExactU128,
    authority_checked: bool,
    holds_checked: bool,
    measured_opening_verified: bool,
}

impl ResourceReplayReport {
    pub fn journal(&self) -> &JournalReplayReport {
        &self.journal
    }
    pub fn configuration(&self) -> &WireDigest {
        &self.configuration
    }
    pub fn balances(&self) -> &BTreeMap<String, ResourceBalance> {
        &self.balances
    }
    pub fn reservations(&self) -> u128 {
        self.reservations.value()
    }
    pub fn open_reservations(&self) -> u128 {
        self.open_reservations.value()
    }
    pub fn tickets(&self) -> u128 {
        self.tickets.value()
    }
}

/// Reconstruct resources only after each record passes the independent journal
/// identity checks, and release a report only after the entire terminal/witness
/// check succeeds. Refusals and aliases still bind configuration and shape, but
/// cannot debit, refund or require re-admission against the later resource state.
pub fn verify_resource_replay(
    raw_bundle: &[u8],
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    checkpoint: Option<&WitnessCheckpoint>,
    configuration: &ResourceConfiguration,
    expected_configuration_digest: &WireDigest,
) -> Result<ResourceReplayReport, JournalReplayError> {
    verify_resource_replay_with_checks(
        raw_bundle,
        expected,
        trust,
        checkpoint,
        configuration,
        expected_configuration_digest,
        |_| Ok(()),
    )
}

/// Additional independent projections share one framing/resource traversal and
/// cannot release a report before the terminal and witness checks finish.
pub(crate) fn verify_resource_replay_with_checks(
    raw_bundle: &[u8],
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    checkpoint: Option<&WitnessCheckpoint>,
    configuration: &ResourceConfiguration,
    expected_configuration_digest: &WireDigest,
    mut check_record: impl FnMut(ReplayRecordView<'_>) -> Result<(), JournalReplayError>,
) -> Result<ResourceReplayReport, JournalReplayError> {
    let digest = configuration.digest()?;
    if &digest != expected_configuration_digest {
        return Err(JournalReplayError::Coverage(
            "resource configuration differs from the independent pin",
        ));
    }
    if configuration.cell != expected.context.cell
        || configuration.world != expected.context.world
        || configuration.cut != expected.context.cut
    {
        return Err(JournalReplayError::Coverage(
            "resource configuration and journal context differ",
        ));
    }
    let mut reconstruction = Reconstruction::new(configuration, &digest);
    let journal = verify_with_record_checks(raw_bundle, expected, trust, checkpoint, |record| {
        reconstruction.observe(record)?;
        check_record(record)
    })?;
    reconstruction.finish(journal)
}

pub(crate) type Amounts = BTreeMap<String, ExactU128>;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Operation {
    Reserve { amounts: Amounts },
    Fulfil { amounts: Amounts },
    Correct { ticket: String, amounts: Amounts },
    Release { amounts: Amounts },
}

impl Operation {
    fn amounts(&self) -> &Amounts {
        match self {
            Self::Reserve { amounts }
            | Self::Fulfil { amounts }
            | Self::Correct { amounts, .. }
            | Self::Release { amounts } => amounts,
        }
    }
    fn phase(&self) -> Phase {
        match self {
            Self::Reserve { .. } => Phase::Reserved,
            Self::Fulfil { .. } => Phase::Fulfilled,
            Self::Correct { .. } => Phase::Corrected,
            Self::Release { .. } => Phase::Released,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Command {
    schema: String,
    configuration: WireDigest,
    event: String,
    pub(crate) at: PosixNanos,
    pub(crate) operation: Operation,
}

/// Authority fields and postings remain bounded opaque canonical evidence. Their
/// existence does not authenticate grants or holds and does not show that a posting
/// balances; this checker only projects resources. An absent `economics` member and
/// an empty list are different bytes, and only the absent one is the producer's.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AuthorizedCommand {
    schema: String,
    resource: Command,
    charter: Value,
    path: Vec<Value>,
    actor: Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    economics: Vec<Value>,
}

fn decode_command(raw: &[u8]) -> Result<(Command, ResourceJournalKind), JournalReplayError> {
    let (value, _): (Value, _) = from_strict_json(raw, REPLAY_BUDGET)?;
    match value.get("schema").and_then(Value::as_str) {
        Some(REQUEST_SCHEMA) => Ok((strict(raw)?, ResourceJournalKind::PlainReservation)),
        Some(AUTHORIZED_SCHEMA) => {
            let command: AuthorizedCommand = strict(raw)?;
            if !command.charter.is_object()
                || !command.actor.is_object()
                || command.path.is_empty()
                || command.path.len() > 32
                || command.path.iter().any(|grant| !grant.is_object())
                || command.economics.len() > MAX_POSTINGS
                || command.economics.iter().any(|posting| !posting.is_object())
                || !(command.economics.is_empty()
                    || matches!(
                        command.resource.operation,
                        Operation::Fulfil { .. } | Operation::Correct { .. }
                    ))
            {
                return Err(JournalReplayError::Wire);
            }
            Ok((command.resource, ResourceJournalKind::AuthorizedReservation))
        }
        _ => Err(JournalReplayError::Coverage(
            "journal does not contain a supported reservation schema",
        )),
    }
}

struct Ticket {
    revision: String,
    at: PosixNanos,
    amounts: Vec<u128>,
}

struct Promise {
    reservation: String,
    at: PosixNanos,
    amounts: Vec<u128>,
    released: Vec<u128>,
    delivered: Vec<u128>,
    tickets: BTreeMap<String, Ticket>,
}

struct Reconstruction<'a> {
    configuration: &'a ResourceConfiguration,
    digest: &'a WireDigest,
    kind: ResourceJournalKind,
    committed: Vec<u128>,
    delivered: Vec<u128>,
    promises: BTreeMap<String, Promise>,
    tickets: usize,
}

impl<'a> Reconstruction<'a> {
    fn new(configuration: &'a ResourceConfiguration, digest: &'a WireDigest) -> Self {
        let axes = configuration.resources.len();
        Self {
            configuration,
            digest,
            kind: ResourceJournalKind::Empty,
            committed: vec![0; axes],
            delivered: vec![0; axes],
            promises: BTreeMap::new(),
            tickets: 0,
        }
    }

    fn observe(&mut self, record: ReplayRecordView<'_>) -> Result<(), JournalReplayError> {
        let (command, kind) = decode_command(record.semantics)?;
        if self.kind != ResourceJournalKind::Empty && self.kind != kind {
            return Err(JournalReplayError::Coverage(
                "mixed reservation journal schemas are unsupported",
            ));
        }
        self.kind = kind;
        if command.schema != REQUEST_SCHEMA
            || command.event != record.transition
            || command.operation.phase() != record.phase
            || matches!(command.operation, Operation::Reserve { .. })
                != record.predecessor.is_none()
            || record.predecessor == Some(record.transition)
            || command.at < self.configuration.scope.interval.start
            || command.at >= self.configuration.scope.interval.end
        {
            return Err(JournalReplayError::Integrity(
                "reservation event, phase, predecessor or interval is invalid",
            ));
        }
        if &command.configuration != self.digest {
            return Err(JournalReplayError::Coverage(
                "record reinterprets its resource opening, scope or unit",
            ));
        }
        let amounts = command.operation.amounts();
        if amounts.len() != self.configuration.resources.len()
            || !amounts.keys().eq(self.configuration.resources.keys())
        {
            return Err(JournalReplayError::Integrity(
                "reservation must name every configured resource axis",
            ));
        }
        if let Operation::Correct { ticket, .. } = &command.operation
            && !identifier(ticket)
        {
            return Err(JournalReplayError::Wire);
        }
        if !record.applies_effect {
            return Ok(());
        }
        let vector: Vec<u128> = amounts.values().map(|amount| amount.value()).collect();
        if !matches!(command.operation, Operation::Correct { .. })
            && vector.iter().all(|amount| *amount == 0)
        {
            return Err(JournalReplayError::Integrity(
                "committed resource transition is empty",
            ));
        }
        match &command.operation {
            Operation::Reserve { .. } => self.reserve(&record, command.at, vector),
            Operation::Fulfil { .. } => self.fulfil(&record, command.at, vector),
            Operation::Correct { ticket, .. } => self.correct(&record, command.at, ticket, vector),
            Operation::Release { .. } => self.release(&record, command.at, vector),
        }
    }

    fn reserve(
        &mut self,
        record: &ReplayRecordView<'_>,
        at: PosixNanos,
        amounts: Vec<u128>,
    ) -> Result<(), JournalReplayError> {
        if self.promises.contains_key(record.effect) {
            return Err(JournalReplayError::Integrity(
                "business effect was reserved more than once",
            ));
        }
        if self.promises.len() >= MAX_RECORDS {
            return Err(JournalReplayError::Budget);
        }
        let committed = zip_checked(&self.committed, &amounts, add)?;
        self.validate_totals(&committed, &self.delivered)?;
        let axes = amounts.len();
        self.promises.insert(
            record.effect.to_owned(),
            Promise {
                reservation: record.transition.to_owned(),
                at,
                amounts,
                released: vec![0; axes],
                delivered: vec![0; axes],
                tickets: BTreeMap::new(),
            },
        );
        self.committed = committed;
        Ok(())
    }

    fn promise(
        &self,
        record: &ReplayRecordView<'_>,
        at: PosixNanos,
        correction: bool,
    ) -> Result<&Promise, JournalReplayError> {
        let promise = self
            .promises
            .get(record.effect)
            .ok_or(JournalReplayError::Integrity(
                "successful resource operation has no reservation",
            ))?;
        if at < promise.at
            || (!correction && record.predecessor != Some(promise.reservation.as_str()))
        {
            return Err(JournalReplayError::Integrity(
                "resource operation precedes or names another reservation",
            ));
        }
        Ok(promise)
    }

    fn fulfil(
        &mut self,
        record: &ReplayRecordView<'_>,
        at: PosixNanos,
        amounts: Vec<u128>,
    ) -> Result<(), JournalReplayError> {
        if self.tickets >= MAX_RECORDS {
            return Err(JournalReplayError::Budget);
        }
        let promise = self.promise(record, at, false)?;
        if promise.tickets.contains_key(record.transition) {
            return Err(JournalReplayError::Integrity(
                "fulfilment repeats an existing ticket",
            ));
        }
        let delivered = zip_checked(&promise.delivered, &amounts, add)?;
        validate_promise(&promise.amounts, &promise.released, &delivered)?;
        let total_delivered = zip_checked(&self.delivered, &amounts, add)?;
        self.validate_totals(&self.committed, &total_delivered)?;
        let promise = self
            .promises
            .get_mut(record.effect)
            .expect("checked promise");
        promise.tickets.insert(
            record.transition.to_owned(),
            Ticket {
                revision: record.transition.to_owned(),
                at,
                amounts,
            },
        );
        promise.delivered = delivered;
        self.delivered = total_delivered;
        self.tickets += 1;
        Ok(())
    }

    fn correct(
        &mut self,
        record: &ReplayRecordView<'_>,
        at: PosixNanos,
        original: &str,
        amounts: Vec<u128>,
    ) -> Result<(), JournalReplayError> {
        let promise = self.promise(record, at, true)?;
        if promise.released.iter().any(|amount| *amount != 0) {
            return Err(JournalReplayError::Integrity(
                "correction would reopen a discharged promise",
            ));
        }
        let prior = promise
            .tickets
            .get(original)
            .ok_or(JournalReplayError::Integrity(
                "correction names no original ticket",
            ))?;
        if record.predecessor != Some(prior.revision.as_str()) || at < prior.at {
            return Err(JournalReplayError::Integrity(
                "correction does not follow the current ticket revision",
            ));
        }
        if amounts == prior.amounts {
            return Err(JournalReplayError::Integrity(
                "committed correction changes no resource",
            ));
        }
        let delivered = replace_ticket(&promise.delivered, &prior.amounts, &amounts)?;
        validate_promise(&promise.amounts, &promise.released, &delivered)?;
        let total_delivered = replace_ticket(&self.delivered, &prior.amounts, &amounts)?;
        self.validate_totals(&self.committed, &total_delivered)?;
        let promise = self
            .promises
            .get_mut(record.effect)
            .expect("checked promise");
        promise.tickets.insert(
            original.to_owned(),
            Ticket {
                revision: record.transition.to_owned(),
                at,
                amounts,
            },
        );
        promise.delivered = delivered;
        self.delivered = total_delivered;
        Ok(())
    }

    fn release(
        &mut self,
        record: &ReplayRecordView<'_>,
        at: PosixNanos,
        amounts: Vec<u128>,
    ) -> Result<(), JournalReplayError> {
        let promise = self.promise(record, at, false)?;
        let released = zip_checked(&promise.released, &amounts, add)?;
        validate_promise(&promise.amounts, &released, &promise.delivered)?;
        let committed = zip_checked(&self.committed, &amounts, subtract)?;
        self.validate_totals(&committed, &self.delivered)?;
        self.promises
            .get_mut(record.effect)
            .expect("checked promise")
            .released = released;
        self.committed = committed;
        Ok(())
    }

    fn validate_totals(
        &self,
        committed: &[u128],
        delivered: &[u128],
    ) -> Result<(), JournalReplayError> {
        for ((definition, commitment), debit) in self
            .configuration
            .resources
            .values()
            .zip(committed)
            .zip(delivered)
        {
            if *debit > *commitment || *commitment > definition.opening.value() {
                return Err(JournalReplayError::Integrity(
                    "committed resource history exceeds an opening or promise",
                ));
            }
        }
        Ok(())
    }

    fn finish(
        self,
        journal: JournalReplayReport,
    ) -> Result<ResourceReplayReport, JournalReplayError> {
        let mut balances = BTreeMap::new();
        for (((id, definition), commitment), debit) in self
            .configuration
            .resources
            .iter()
            .zip(&self.committed)
            .zip(&self.delivered)
        {
            balances.insert(
                id.clone(),
                ResourceBalance {
                    unit: definition.unit.clone(),
                    quantum: definition.quantum.clone(),
                    opening: definition.opening,
                    physical: ExactU128(subtract(definition.opening.value(), *debit)?),
                    reserved: ExactU128(subtract(*commitment, *debit)?),
                    free: ExactU128(subtract(definition.opening.value(), *commitment)?),
                },
            );
        }
        let open = self
            .promises
            .values()
            .filter(|promise| {
                promise
                    .amounts
                    .iter()
                    .zip(&promise.released)
                    .zip(&promise.delivered)
                    .any(|((amount, released), delivered)| {
                        amount
                            .checked_sub(*released)
                            .and_then(|remaining| remaining.checked_sub(*delivered))
                            .is_some_and(|remaining| remaining != 0)
                    })
            })
            .count();
        Ok(ResourceReplayReport {
            schema: "fquarry.resource-replay-report.v1".into(),
            journal,
            configuration: self.digest.clone(),
            scope: self.configuration.scope.clone(),
            journal_kind: self.kind,
            verification_scope: "ResourceArithmeticOnly",
            balances,
            reservations: ExactU128(self.promises.len() as u128),
            open_reservations: ExactU128(open as u128),
            tickets: ExactU128(self.tickets as u128),
            authority_checked: false,
            holds_checked: false,
            measured_opening_verified: false,
        })
    }
}

fn validate_promise(
    original: &[u128],
    released: &[u128],
    delivered: &[u128],
) -> Result<(), JournalReplayError> {
    for ((original, released), delivered) in original.iter().zip(released).zip(delivered) {
        subtract(subtract(*original, *released)?, *delivered)?;
    }
    Ok(())
}

fn replace_ticket(
    total: &[u128],
    old: &[u128],
    new: &[u128],
) -> Result<Vec<u128>, JournalReplayError> {
    total
        .iter()
        .zip(old)
        .zip(new)
        .map(|((total, old), new)| add(subtract(*total, *old)?, *new))
        .collect()
}

fn zip_checked(
    left: &[u128],
    right: &[u128],
    operation: fn(u128, u128) -> Result<u128, JournalReplayError>,
) -> Result<Vec<u128>, JournalReplayError> {
    left.iter()
        .zip(right)
        .map(|(a, b)| operation(*a, *b))
        .collect()
}

fn add(left: u128, right: u128) -> Result<u128, JournalReplayError> {
    left.checked_add(right).ok_or(JournalReplayError::Integrity(
        "resource arithmetic overflow",
    ))
}

fn subtract(left: u128, right: u128) -> Result<u128, JournalReplayError> {
    left.checked_sub(right).ok_or(JournalReplayError::Integrity(
        "resource or reservation residual is insufficient",
    ))
}

fn strict<T: DeserializeOwned + Serialize>(raw: &[u8]) -> Result<T, JournalReplayError> {
    let (value, canonical): (T, _) = from_strict_json(raw, REPLAY_BUDGET)?;
    if raw != canonical || to_jcs_bytes(&value, REPLAY_BUDGET)? != raw {
        return Err(JournalReplayError::Wire);
    }
    Ok(value)
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}
