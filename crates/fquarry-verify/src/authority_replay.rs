//! Independent historical grant and cumulative exposure reconstruction (BD-009).
//!
//! Recorded grants are evidence to inspect, not authenticated current authority.
//! This checker never imports the producer's authority reducer and never issues
//! an admission. It shares the independent resource/journal traversal and returns
//! only after the complete expected roster, terminal and optional witness pass.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gates::trust_root::TrustRoot;
use crate::journal_replay::{
    JournalReplayError, JournalReplayExpectation, REPLAY_BUDGET, ReplayRecordView, ReplayWorld,
    WitnessCheckpoint,
};
use crate::resource_replay::{
    Command, Operation, ResourceConfiguration, ResourceReplayReport,
    verify_resource_replay_with_checks,
};

const AUTHORIZED_SCHEMA: &str = "fquarry.authorized-reservation.v1";
const CONFIGURATION_READ: &str = "reservation-configuration";
const MAX_SET_MEMBERS: usize = 64;
const MAX_PATH_DEPTH: usize = 32;
const MAX_ACCOUNTS: usize = 4096;

/// Account kind is part of identity: equal textual charter and mandate IDs do
/// not collapse into one account.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum AuthorityAccount {
    Charter(String),
    Mandate(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RecordedAuthorityBalance {
    /// Ceiling from the last successful recorded transition touching this
    /// account. It is not a statement of the current ceiling.
    pub last_applied_ceiling: ExactU128,
    pub used: ExactU128,
    pub remaining: ExactU128,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RecordedAuthorityExposure {
    pub account: AuthorityAccount,
    pub balances: BTreeMap<String, RecordedAuthorityBalance>,
}

/// Sealed historical result. The enclosing resource/journal evidence retains its
/// own provenance and chronology; no field authenticates grants, live revocation,
/// hold history or the truth of a source read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AuthorityReplayReport {
    schema: &'static str,
    resources: ResourceReplayReport,
    verification_scope: &'static str,
    accounts: Vec<RecordedAuthorityExposure>,
    reservations: ExactU128,
    current_authority_checked: bool,
    grant_authenticity_checked: bool,
    holds_checked: bool,
    source_reads_authenticated: bool,
}

impl AuthorityReplayReport {
    pub fn resources(&self) -> &ResourceReplayReport {
        &self.resources
    }

    pub fn accounts(&self) -> &[RecordedAuthorityExposure] {
        &self.accounts
    }

    pub fn reservations(&self) -> u128 {
        self.reservations.value()
    }
}

/// Verify authorized reservation history and reconstruct each recorded ancestor's
/// exposure. Default resource-only replay remains unchanged. The expectation pin
/// freezes recorded request/grant bytes; it does not authenticate grant issuance.
pub fn verify_authority_replay(
    raw_bundle: &[u8],
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    checkpoint: Option<&WitnessCheckpoint>,
    configuration: &ResourceConfiguration,
    expected_configuration_digest: &WireDigest,
) -> Result<AuthorityReplayReport, JournalReplayError> {
    let mut history = AuthorityHistory::new(configuration, expected_configuration_digest);
    let resources = verify_resource_replay_with_checks(
        raw_bundle,
        expected,
        trust,
        checkpoint,
        configuration,
        expected_configuration_digest,
        |record| history.observe(record),
    )?;
    history.finish(resources)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum Permission {
    Reserve,
    Fulfil,
    Correct,
    Release,
    ReadReceipt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
enum ActionClass {
    Dispatch,
    Plant,
    Commercial,
    Development,
    Franchise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Clock {
    Event,
    Hour,
    Day,
    Week,
    Quarter,
    Year,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    asset: String,
    support: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Interval {
    start: PosixNanos,
    end: PosixNanos,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Terms {
    permissions: BTreeSet<Permission>,
    classes: BTreeSet<ActionClass>,
    clocks: Vec<Clock>,
    scopes: BTreeSet<Scope>,
    purpose: String,
    validity: Interval,
    limits: BTreeMap<String, ExactU128>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Charter {
    id: String,
    root_mandate: String,
    accountable: String,
    company: String,
    world: ReplayWorld,
    epoch: ExactU128,
    baseline: String,
    objective: String,
    escalation: String,
    terms: Terms,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mandate {
    id: String,
    charter: String,
    parent: Option<String>,
    issuer: String,
    holder: String,
    workload: String,
    world: ReplayWorld,
    revocation_epoch: ExactU128,
    terms: Terms,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Basis {
    evidence_cut: String,
    read_versions: BTreeMap<String, WireDigest>,
    rule_epoch: ExactU128,
    hold_epoch: ExactU128,
    plan: Option<String>,
    receipt: Option<WireDigest>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Actor {
    actor: String,
    workload: String,
    purpose: String,
    class: ActionClass,
    clock: Clock,
    basis: Basis,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AuthorizedCommand {
    schema: String,
    resource: Command,
    charter: Charter,
    path: Vec<Mandate>,
    actor: Actor,
    /// Opaque here: the shared resource traversal has already bounded the list and
    /// its place, and no checker in this crate reads what a posting says.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    economics: Vec<Value>,
}

impl Terms {
    fn validate(&self) -> Result<(), JournalReplayError> {
        for length in [
            self.permissions.len(),
            self.classes.len(),
            self.clocks.len(),
            self.scopes.len(),
            self.limits.len(),
        ] {
            if length == 0 {
                return Err(JournalReplayError::Wire);
            }
            if length > MAX_SET_MEMBERS {
                return Err(JournalReplayError::Budget);
            }
        }
        if !reference(&self.purpose)
            || self.validity.start >= self.validity.end
            || self
                .scopes
                .iter()
                .any(|scope| !reference(&scope.asset) || !reference(&scope.support))
            || self.limits.keys().any(|id| !reference(id))
            || self
                .clocks
                .iter()
                .enumerate()
                .any(|(index, clock)| self.clocks[..index].contains(clock))
        {
            return Err(JournalReplayError::Wire);
        }
        Ok(())
    }

    fn attenuates(&self, parent: &Self) -> bool {
        self.permissions.is_subset(&parent.permissions)
            && self.classes.is_subset(&parent.classes)
            && self
                .clocks
                .iter()
                .all(|clock| parent.clocks.contains(clock))
            && self.scopes.is_subset(&parent.scopes)
            && self.purpose == parent.purpose
            && self.validity.start >= parent.validity.start
            && self.validity.end <= parent.validity.end
            && self.limits.keys().eq(parent.limits.keys())
            && self
                .limits
                .iter()
                .all(|(id, ceiling)| ceiling <= &parent.limits[id])
    }

    fn permits(
        &self,
        actor: &Actor,
        permission: Permission,
        scope: &Scope,
        at: PosixNanos,
    ) -> bool {
        self.validity.start <= at
            && at < self.validity.end
            && self.permissions.contains(&permission)
            && self.classes.contains(&actor.class)
            && self.clocks.contains(&actor.clock)
            && self.scopes.contains(scope)
            && self.purpose == actor.purpose
    }
}

impl AuthorizedCommand {
    /// These are producer encoding/interpretation requirements, not a successful
    /// authorization claim. Refusals and aliases must satisfy them too.
    fn validate_metadata(
        &self,
        configuration: &ResourceConfiguration,
        digest: &WireDigest,
    ) -> Result<(), JournalReplayError> {
        if self.schema != AUTHORIZED_SCHEMA {
            return Err(JournalReplayError::Coverage(
                "authority history requires authorized reservation records",
            ));
        }
        if self.path.is_empty() {
            return Err(JournalReplayError::Wire);
        }
        if self.path.len() > MAX_PATH_DEPTH {
            return Err(JournalReplayError::Budget);
        }
        let charter = &self.charter;
        if !reference(&configuration.cell)
            || !world_references(&configuration.world)
            || !reference(&configuration.scope.asset)
            || !reference(&configuration.scope.support)
            || [
                &charter.id,
                &charter.root_mandate,
                &charter.accountable,
                &charter.company,
                &charter.baseline,
                &charter.objective,
                &charter.escalation,
            ]
            .into_iter()
            .any(|value| !reference(value))
            || !world_references(&charter.world)
            || [
                &self.actor.actor,
                &self.actor.workload,
                &self.actor.purpose,
                &self.actor.basis.evidence_cut,
            ]
            .into_iter()
            .any(|value| !reference(value))
            || self
                .actor
                .basis
                .plan
                .as_deref()
                .is_some_and(|plan| !reference(plan))
            || self.actor.basis.read_versions.is_empty()
            || self
                .actor
                .basis
                .read_versions
                .keys()
                .any(|key| !reference(key))
        {
            return Err(JournalReplayError::Wire);
        }
        if self.actor.basis.read_versions.len() > MAX_SET_MEMBERS {
            return Err(JournalReplayError::Budget);
        }
        if matches!(
            self.actor.class,
            ActionClass::Development | ActionClass::Franchise
        ) {
            return Err(JournalReplayError::Coverage(
                "reserved action classes need their separate signature and nonce consumer",
            ));
        }
        if self.actor.basis.evidence_cut != configuration.cut
            || self.actor.basis.read_versions.get(CONFIGURATION_READ) != Some(digest)
        {
            return Err(JournalReplayError::Coverage(
                "authority basis does not bind the pinned resource configuration and cut",
            ));
        }
        charter.terms.validate()?;
        for grant in &self.path {
            if [
                &grant.id,
                &grant.charter,
                &grant.issuer,
                &grant.holder,
                &grant.workload,
            ]
            .into_iter()
            .any(|value| !reference(value))
                || grant
                    .parent
                    .as_deref()
                    .is_some_and(|parent| !reference(parent))
                || grant.parent.as_deref() == Some(grant.id.as_str())
                || !world_references(&grant.world)
            {
                return Err(JournalReplayError::Wire);
            }
            grant.terms.validate()?;
        }
        for terms in
            std::iter::once(&charter.terms).chain(self.path.iter().map(|grant| &grant.terms))
        {
            if !terms.limits.keys().eq(configuration.resources.keys()) {
                return Err(JournalReplayError::Integrity(
                    "recorded authority must name every configured resource axis",
                ));
            }
        }
        Ok(())
    }

    fn lineage(
        &self,
        configuration: &ResourceConfiguration,
    ) -> Result<Vec<AuthorityAccount>, JournalReplayError> {
        let charter = &self.charter;
        let scope = Scope {
            asset: configuration.scope.asset.clone(),
            support: configuration.scope.support.clone(),
        };
        if charter.company != configuration.cell || charter.world != configuration.world {
            return Err(JournalReplayError::Integrity(
                "recorded authority names another company or Sim world",
            ));
        }
        let correct_clock = matches!(
            (self.actor.class, self.actor.clock),
            (ActionClass::Dispatch, Clock::Event | Clock::Hour)
                | (ActionClass::Plant, Clock::Hour | Clock::Week)
                | (
                    ActionClass::Commercial,
                    Clock::Day | Clock::Quarter | Clock::Year
                )
        );
        if !correct_clock {
            return Err(JournalReplayError::Integrity(
                "recorded action class and decision clock disagree",
            ));
        }
        let permission = match self.resource.operation {
            Operation::Reserve { .. } => Permission::Reserve,
            Operation::Fulfil { .. } => Permission::Fulfil,
            Operation::Correct { .. } => Permission::Correct,
            Operation::Release { .. } => Permission::Release,
        };
        let at = self.resource.at;
        if !charter.terms.permits(&self.actor, permission, &scope, at) {
            return Err(JournalReplayError::Integrity(
                "recorded charter does not permit the action at its effective scope and time",
            ));
        }
        let mut result = Vec::with_capacity(self.path.len() + 1);
        result.push(AuthorityAccount::Charter(charter.id.clone()));
        let mut visited = BTreeSet::new();
        let mut previous_id = None;
        let mut previous_holder = &charter.accountable;
        let mut previous_terms = &charter.terms;
        for (index, grant) in self.path.iter().enumerate() {
            if !visited.insert(grant.id.as_str())
                || grant.parent.as_deref() != previous_id
                || (index == 0 && grant.id != charter.root_mandate)
                || grant.charter != charter.id
                || grant.world != charter.world
                || &grant.issuer != previous_holder
                || !grant.terms.attenuates(previous_terms)
                || !grant.terms.permits(&self.actor, permission, &scope, at)
            {
                return Err(JournalReplayError::Integrity(
                    "recorded mandate lineage is disconnected, widened or outside its effective grant",
                ));
            }
            result.push(AuthorityAccount::Mandate(grant.id.clone()));
            previous_id = Some(grant.id.as_str());
            previous_holder = &grant.holder;
            previous_terms = &grant.terms;
        }
        let leaf = self.path.last().expect("metadata checked a nonempty path");
        if leaf.holder != self.actor.actor || leaf.workload != self.actor.workload {
            return Err(JournalReplayError::Integrity(
                "recorded actor or workload does not hold the leaf mandate",
            ));
        }
        Ok(result)
    }
}

struct AccountState {
    used: Vec<u128>,
    limits: Vec<u128>,
}

struct AuthorityHistory<'a> {
    configuration: &'a ResourceConfiguration,
    digest: &'a WireDigest,
    accounts: BTreeMap<AuthorityAccount, AccountState>,
    lineages: BTreeMap<String, Vec<AuthorityAccount>>,
}

impl<'a> AuthorityHistory<'a> {
    fn new(configuration: &'a ResourceConfiguration, digest: &'a WireDigest) -> Self {
        Self {
            configuration,
            digest,
            accounts: BTreeMap::new(),
            lineages: BTreeMap::new(),
        }
    }

    fn observe(&mut self, record: ReplayRecordView<'_>) -> Result<(), JournalReplayError> {
        if !reference(record.occurrence) {
            return Err(JournalReplayError::Wire);
        }
        let (command, canonical): (AuthorizedCommand, _) =
            from_strict_json(record.semantics, REPLAY_BUDGET)?;
        if canonical != record.semantics
            || to_jcs_bytes(&command, REPLAY_BUDGET)? != record.semantics
        {
            return Err(JournalReplayError::Wire);
        }
        command.validate_metadata(self.configuration, self.digest)?;
        if !record.applies_effect {
            return Ok(());
        }
        let lineage = command.lineage(self.configuration)?;
        let reservation = matches!(command.resource.operation, Operation::Reserve { .. });
        if !reservation && self.lineages.get(record.effect) != Some(&lineage) {
            return Err(JournalReplayError::Integrity(
                "resource successor changed its original authority account lineage",
            ));
        }
        if reservation && self.lineages.contains_key(record.effect) {
            return Err(JournalReplayError::Integrity(
                "authority business effect was reserved more than once",
            ));
        }
        let new_accounts = lineage
            .iter()
            .filter(|account| !self.accounts.contains_key(*account))
            .count();
        if self
            .accounts
            .len()
            .checked_add(new_accounts)
            .is_none_or(|length| length > MAX_ACCOUNTS)
            || (reservation && self.lineages.len() >= MAX_ACCOUNTS)
        {
            return Err(JournalReplayError::Budget);
        }
        let zeros = vec![0; self.configuration.resources.len()];
        let mut projected = Vec::with_capacity(lineage.len());
        let ceilings = std::iter::once(&command.charter.terms)
            .chain(command.path.iter().map(|grant| &grant.terms));
        for (account, terms) in lineage.iter().zip(ceilings) {
            let existing = self
                .accounts
                .get(account)
                .map_or(zeros.as_slice(), |state| state.used.as_slice());
            let limits: Vec<u128> = terms
                .limits
                .values()
                .map(|ceiling| ceiling.value())
                .collect();
            let used = match &command.resource.operation {
                Operation::Reserve { amounts } => existing
                    .iter()
                    .zip(amounts.values())
                    .map(|(used, amount)| {
                        used.checked_add(amount.value())
                            .ok_or(JournalReplayError::Integrity(
                                "recorded authority exposure overflow",
                            ))
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                Operation::Release { amounts } => existing
                    .iter()
                    .zip(amounts.values())
                    .map(|(used, amount)| {
                        used.checked_sub(amount.value())
                            .ok_or(JournalReplayError::Integrity(
                                "recorded release exceeds original authority exposure",
                            ))
                    })
                    .collect::<Result<Vec<_>, _>>()?,
                Operation::Fulfil { .. } | Operation::Correct { .. } => existing.to_vec(),
            };
            if used
                .iter()
                .zip(&limits)
                .any(|(used, ceiling)| used > ceiling)
            {
                return Err(JournalReplayError::Integrity(
                    "recorded cumulative ancestor exposure exceeds its ceiling",
                ));
            }
            projected.push((account.clone(), AccountState { used, limits }));
        }
        for (account, state) in projected {
            self.accounts.insert(account, state);
        }
        if reservation {
            self.lineages.insert(record.effect.to_owned(), lineage);
        }
        Ok(())
    }

    fn finish(
        self,
        resources: ResourceReplayReport,
    ) -> Result<AuthorityReplayReport, JournalReplayError> {
        let mut accounts = Vec::with_capacity(self.accounts.len());
        for (account, state) in self.accounts {
            let mut balances = BTreeMap::new();
            for ((axis, used), ceiling) in self
                .configuration
                .resources
                .keys()
                .zip(state.used)
                .zip(state.limits)
            {
                let remaining = ceiling
                    .checked_sub(used)
                    .ok_or(JournalReplayError::Integrity(
                        "recorded authority residual is negative",
                    ))?;
                balances.insert(
                    axis.clone(),
                    RecordedAuthorityBalance {
                        last_applied_ceiling: ExactU128(ceiling),
                        used: ExactU128(used),
                        remaining: ExactU128(remaining),
                    },
                );
            }
            accounts.push(RecordedAuthorityExposure { account, balances });
        }
        Ok(AuthorityReplayReport {
            schema: "fquarry.authority-replay-report.v1",
            resources,
            verification_scope: "RecordedGrantStructureAndExposure",
            accounts,
            reservations: ExactU128(self.lineages.len() as u128),
            current_authority_checked: false,
            grant_authenticity_checked: false,
            holds_checked: false,
            source_reads_authenticated: false,
        })
    }
}

fn reference(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && !value.chars().any(|character| {
            character.is_whitespace()
                || character.is_control()
                || matches!(character, '*' | '?' | '[' | ']')
        })
}

fn world_references(world: &ReplayWorld) -> bool {
    let ReplayWorld::Sim(run, world) = world;
    reference(run) && reference(world)
}
