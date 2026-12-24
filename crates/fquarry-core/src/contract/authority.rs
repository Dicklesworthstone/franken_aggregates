//! Dated, finite authority over one explicitly identified Sim company.
//!
//! Inputs are resolved, authenticated records supplied by the caller. This pure
//! boundary verifies their relationships; it does not verify a signature, infer
//! a grant from an identifier, read a clock, or mutate an exposure account.
//! Admission must run against current authority and usage at the publication
//! fence. A returned admission is evidence for that exact request and cut only.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde::{Deserialize, Deserializer, Serialize};

use crate::ids::{EntityId, EvidenceCutId, OccurrenceId, SupportId, WorldRef};
use crate::refusal::RefusalCode;
use crate::time::{AggClock, HalfOpenInterval};

const MAX_PATH_DEPTH: usize = 32;
const MAX_SET_MEMBERS: usize = 64;
const MAX_REFERENCE_BYTES: usize = 1024;

/// Errors intentionally contain no caller-supplied identifiers or scoped values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthorityError {
    WorldEffectDenied,
    StaleBasis(&'static str),
    MandateUnavailable(&'static str),
    SharedResourceUnavailable,
    ObligationEvidenceRequired,
    ScopeUnavailable,
    Invalid(&'static str),
}

impl AuthorityError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::WorldEffectDenied => RefusalCode::Ref301.as_str(),
            Self::StaleBasis(_) => RefusalCode::Ref302.as_str(),
            Self::MandateUnavailable(_) | Self::Invalid(_) => RefusalCode::Ref303.as_str(),
            Self::SharedResourceUnavailable => RefusalCode::Ref304.as_str(),
            Self::ObligationEvidenceRequired => RefusalCode::Ref305.as_str(),
            Self::ScopeUnavailable => RefusalCode::Ref307.as_str(),
        }
    }

    pub const fn exit_code(self) -> u8 {
        match self {
            Self::StaleBasis(_) | Self::SharedResourceUnavailable => 6,
            _ => 7,
        }
    }
}

impl fmt::Display for AuthorityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: ", self.code())?;
        formatter.write_str(match self {
            Self::WorldEffectDenied => "modeled business effects require the same Sim world",
            Self::StaleBasis(reason) | Self::MandateUnavailable(reason) | Self::Invalid(reason) => {
                reason
            }
            Self::SharedResourceUnavailable => "cumulative authority exposure exceeds a ceiling",
            Self::ObligationEvidenceRequired => {
                "current obligation evidence does not permit release"
            }
            Self::ScopeUnavailable => "the requested authority scope is unavailable",
        })
    }
}

impl std::error::Error for AuthorityError {}

fn validate_reference(value: &str) -> Result<(), AuthorityError> {
    if value.is_empty()
        || value.len() > MAX_REFERENCE_BYTES
        || value
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '*' | '?' | '[' | ']'))
    {
        return Err(AuthorityError::Invalid(
            "invalid or wildcard authority reference",
        ));
    }
    Ok(())
}

macro_rules! authority_ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: &str) -> Result<Self, AuthorityError> {
                validate_reference(value)?;
                Ok(Self(value.to_owned()))
            }

            pub fn as_str(&self) -> &str { &self.0 }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::new(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
            }
        }
    )+};
}

authority_ids!(
    CharterId,
    MandateId,
    PrincipalId,
    WorkloadId,
    PurposeId,
    LimitId,
    ReadSetKey,
    AuthorityRef
);

/// An exact pair, not a Cartesian product of independently allowed dimensions.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "ScopeFields")]
pub struct AuthorityScope {
    asset: EntityId,
    support: SupportId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeFields {
    asset: EntityId,
    support: SupportId,
}

impl TryFrom<ScopeFields> for AuthorityScope {
    type Error = AuthorityError;
    fn try_from(value: ScopeFields) -> Result<Self, Self::Error> {
        Self::new(value.asset, value.support)
    }
}

impl AuthorityScope {
    pub fn new(asset: EntityId, support: SupportId) -> Result<Self, AuthorityError> {
        validate_reference(asset.as_str())?;
        validate_reference(support.as_str())?;
        Ok(Self { asset, support })
    }

    pub fn asset(&self) -> &EntityId {
        &self.asset
    }
    pub fn support(&self) -> &SupportId {
        &self.support
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ActionClass {
    Dispatch,
    Plant,
    Commercial,
    Development,
    Franchise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Permission {
    Reserve,
    Fulfil,
    Correct,
    Release,
    ReadReceipt,
}

/// Integer exposures in caller-registered, immutable unit/basis definitions.
/// Every operation supplies the complete charter vector, including zero axes.
pub type LimitAmounts = BTreeMap<LimitId, ExactU128>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrantTermsFields {
    pub permissions: BTreeSet<Permission>,
    pub classes: BTreeSet<ActionClass>,
    pub clocks: Vec<AggClock>,
    pub scopes: BTreeSet<AuthorityScope>,
    pub purpose: PurposeId,
    pub validity: HalfOpenInterval,
    pub limits: LimitAmounts,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "GrantTermsFields")]
pub struct GrantTerms(GrantTermsFields);

impl TryFrom<GrantTermsFields> for GrantTerms {
    type Error = AuthorityError;
    fn try_from(fields: GrantTermsFields) -> Result<Self, Self::Error> {
        Self::new(fields)
    }
}

impl GrantTerms {
    pub fn new(fields: GrantTermsFields) -> Result<Self, AuthorityError> {
        for length in [
            fields.permissions.len(),
            fields.classes.len(),
            fields.clocks.len(),
            fields.scopes.len(),
            fields.limits.len(),
        ] {
            if length == 0 || length > MAX_SET_MEMBERS {
                return Err(AuthorityError::Invalid(
                    "authority dimensions must be finite and nonempty",
                ));
            }
        }
        for (index, clock) in fields.clocks.iter().enumerate() {
            if fields.clocks[..index].contains(clock) {
                return Err(AuthorityError::Invalid("duplicate authority clock"));
            }
        }
        Ok(Self(fields))
    }

    pub fn fields(&self) -> &GrantTermsFields {
        &self.0
    }

    fn narrows(&self, parent: &Self) -> bool {
        let child = self.fields();
        let parent = parent.fields();
        child.permissions.is_subset(&parent.permissions)
            && child.classes.is_subset(&parent.classes)
            && child
                .clocks
                .iter()
                .all(|clock| parent.clocks.contains(clock))
            && child.scopes.is_subset(&parent.scopes)
            && child.purpose == parent.purpose
            && child.validity.start() >= parent.validity.start()
            && child.validity.end() <= parent.validity.end()
            && same_axes(&child.limits, &parent.limits)
            && child
                .limits
                .iter()
                .all(|(axis, limit)| limit <= &parent.limits[axis])
    }
}

fn same_axes(left: &LimitAmounts, right: &LimitAmounts) -> bool {
    left.keys().eq(right.keys())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharterFields {
    pub id: CharterId,
    pub root_mandate: MandateId,
    pub accountable: PrincipalId,
    pub company: EntityId,
    pub world: WorldRef,
    pub epoch: ExactU128,
    pub baseline: AuthorityRef,
    pub objective: AuthorityRef,
    pub escalation: AuthorityRef,
    pub terms: GrantTerms,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "CharterFields")]
pub struct Charter(CharterFields);

impl TryFrom<CharterFields> for Charter {
    type Error = AuthorityError;
    fn try_from(fields: CharterFields) -> Result<Self, Self::Error> {
        Self::new(fields)
    }
}

impl Charter {
    pub fn new(fields: CharterFields) -> Result<Self, AuthorityError> {
        validate_reference(fields.company.as_str())?;
        validate_world(&fields.world)?;
        Ok(Self(fields))
    }
    pub fn fields(&self) -> &CharterFields {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandateFields {
    pub id: MandateId,
    pub charter: CharterId,
    pub parent: Option<MandateId>,
    pub issuer: PrincipalId,
    pub holder: PrincipalId,
    pub workload: WorkloadId,
    pub world: WorldRef,
    pub revocation_epoch: ExactU128,
    pub terms: GrantTerms,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MandateFields")]
pub struct Mandate(MandateFields);

impl TryFrom<MandateFields> for Mandate {
    type Error = AuthorityError;
    fn try_from(fields: MandateFields) -> Result<Self, Self::Error> {
        Self::new(fields)
    }
}

impl Mandate {
    pub fn new(fields: MandateFields) -> Result<Self, AuthorityError> {
        validate_world(&fields.world)?;
        if fields.parent.as_ref() == Some(&fields.id) {
            return Err(AuthorityError::Invalid("a mandate cannot parent itself"));
        }
        Ok(Self(fields))
    }
    pub fn fields(&self) -> &MandateFields {
        &self.0
    }
}

fn validate_world(world: &WorldRef) -> Result<(), AuthorityError> {
    if let WorldRef::Sim(run, realization) = world {
        validate_reference(run.as_str())?;
        validate_reference(realization.as_str())
    } else {
        Err(AuthorityError::WorldEffectDenied)
    }
}

/// The source cut and scoped read versions, not the whole journal head. An
/// unrelated append does not stale this basis unless it changes a named input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasisRef {
    pub evidence_cut: EvidenceCutId,
    pub read_versions: BTreeMap<ReadSetKey, WireDigest>,
    pub rule_epoch: ExactU128,
    pub hold_epoch: ExactU128,
    pub plan: Option<AuthorityRef>,
    pub receipt: Option<WireDigest>,
}

impl BasisRef {
    fn validate(&self) -> Result<(), AuthorityError> {
        validate_reference(self.evidence_cut.as_str())?;
        if self.read_versions.is_empty() || self.read_versions.len() > MAX_SET_MEMBERS {
            return Err(AuthorityError::Invalid(
                "scoped read set must be finite and nonempty",
            ));
        }
        Ok(())
    }

    fn matches_current(&self, current: &Self) -> bool {
        self.evidence_cut == current.evidence_cut
            && self.rule_epoch == current.rule_epoch
            && self.hold_epoch == current.hold_epoch
            && self.plan == current.plan
            && self.receipt == current.receipt
            && self
                .read_versions
                .iter()
                .all(|(key, value)| current.read_versions.get(key) == Some(value))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActionIntentFields {
    pub occurrence: OccurrenceId,
    pub actor: PrincipalId,
    pub workload: WorkloadId,
    pub mandate: MandateId,
    pub company: EntityId,
    pub world: WorldRef,
    pub scope: AuthorityScope,
    pub purpose: PurposeId,
    pub class: ActionClass,
    pub permission: Permission,
    pub clock: AggClock,
    pub at: PosixNanos,
    pub basis: BasisRef,
    pub payload: WireDigest,
    pub debits: LimitAmounts,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ActionIntentFields")]
pub struct ActionIntent(ActionIntentFields);

impl TryFrom<ActionIntentFields> for ActionIntent {
    type Error = AuthorityError;
    fn try_from(fields: ActionIntentFields) -> Result<Self, Self::Error> {
        Self::new(fields)
    }
}

impl ActionIntent {
    pub fn new(fields: ActionIntentFields) -> Result<Self, AuthorityError> {
        validate_world(&fields.world)?;
        validate_reference(fields.occurrence.as_str())?;
        validate_reference(fields.company.as_str())?;
        fields.basis.validate()?;
        if fields.permission == Permission::ReadReceipt {
            return Err(AuthorityError::Invalid(
                "receipt queries use the read-only admission API",
            ));
        }
        if fields.debits.is_empty() || fields.debits.len() > MAX_SET_MEMBERS {
            return Err(AuthorityError::Invalid(
                "intent must declare every authority exposure axis",
            ));
        }
        Ok(Self(fields))
    }

    pub fn fields(&self) -> &ActionIntentFields {
        &self.0
    }

    /// A transport occurrence is excluded, so a fresh occurrence cannot change
    /// the meaning of an already accepted business transition. Every authority,
    /// time, basis, payload and exposure field remains bound.
    pub fn binding_digest(&self) -> Result<WireDigest, AuthorityError> {
        let mut value = serde_json::to_value(self)
            .map_err(|_| AuthorityError::Invalid("authority intent cannot be encoded"))?;
        value
            .as_object_mut()
            .ok_or(AuthorityError::Invalid(
                "authority intent must be an object",
            ))?
            .remove("occurrence");
        let bytes = to_jcs_bytes(&value, DecodeBudget::standard())
            .map_err(|_| AuthorityError::Invalid("authority intent exceeds its encoding budget"))?;
        let mut hash = blake3::Hasher::new();
        hash.update(b"fquarry.authority-intent.v1\0");
        hash.update(&bytes);
        WireDigest::parse_hex(hash.finalize().to_hex().as_str())
            .map_err(|_| AuthorityError::Invalid("invalid authority intent digest"))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UsageAccount {
    Charter(CharterId),
    Mandate(MandateId),
}

pub type AuthorityUsage = BTreeMap<UsageAccount, LimitAmounts>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandateStatus {
    pub epoch: ExactU128,
    pub revoked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HoldState {
    Clear,
    Held,
    Unknown,
}

/// Signature verification and nonce/approval consumption are the caller's job.
/// This resolved approval binds the semantic intent and a distinct signatory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedApproval {
    pub approver: PrincipalId,
    pub intent: WireDigest,
    pub class: ActionClass,
    pub validity: HalfOpenInterval,
}

/// Trusted current projection supplied at the publication fence, never decoded
/// from the action request. Missing epochs and unknown holds fail closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrentAuthority {
    pub authenticated_actor: PrincipalId,
    pub authenticated_workload: WorkloadId,
    pub at: PosixNanos,
    pub company: EntityId,
    pub world: WorldRef,
    pub scope: AuthorityScope,
    pub charter_epoch: ExactU128,
    pub charter_revoked: bool,
    pub mandates: BTreeMap<MandateId, MandateStatus>,
    pub basis: BasisRef,
    pub hold: HoldState,
    pub reserved_approval: Option<ResolvedApproval>,
}

/// A validated read request; it carries no original prepared basis or debit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptQuery {
    pub actor: PrincipalId,
    pub workload: WorkloadId,
    pub mandate: MandateId,
    pub company: EntityId,
    pub world: WorldRef,
    pub scope: AuthorityScope,
    pub purpose: PurposeId,
    pub class: ActionClass,
    pub clock: AggClock,
    pub occurrence: OccurrenceId,
    pub payload: WireDigest,
}

/// No Deserialize implementation exists: callers cannot turn request bytes into
/// an admission. This result still requires a fenced consumer, not a later use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityAdmission {
    intent: ActionIntent,
    binding: WireDigest,
    accounts: Vec<UsageAccount>,
    exposure_after: AuthorityUsage,
}

impl AuthorityAdmission {
    pub fn intent(&self) -> &ActionIntent {
        &self.intent
    }
    pub fn binding(&self) -> &WireDigest {
        &self.binding
    }
    pub fn accounts(&self) -> &[UsageAccount] {
        &self.accounts
    }
    pub fn exposure_after(&self) -> &AuthorityUsage {
        &self.exposure_after
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptAdmission {
    query: ReceiptQuery,
    accounts: Vec<UsageAccount>,
}

impl ReceiptAdmission {
    pub fn query(&self) -> &ReceiptQuery {
        &self.query
    }
    pub fn accounts(&self) -> &[UsageAccount] {
        &self.accounts
    }
}

fn validate_path(
    charter: &Charter,
    path: &[Mandate],
    query: &ReceiptQuery,
    permission: Permission,
    current: &CurrentAuthority,
) -> Result<Vec<UsageAccount>, AuthorityError> {
    validate_world(&query.world)?;
    let charter = charter.fields();
    if query.world != charter.world || current.world != charter.world {
        return Err(AuthorityError::WorldEffectDenied);
    }
    if query.company != charter.company
        || current.company != charter.company
        || query.scope != current.scope
    {
        return Err(AuthorityError::ScopeUnavailable);
    }
    if query.actor != current.authenticated_actor
        || query.workload != current.authenticated_workload
    {
        return Err(AuthorityError::ScopeUnavailable);
    }
    if current.charter_revoked || current.charter_epoch != charter.epoch {
        return Err(AuthorityError::MandateUnavailable(
            "charter is revoked or its epoch is stale",
        ));
    }
    if path.is_empty() || path.len() > MAX_PATH_DEPTH {
        return Err(AuthorityError::MandateUnavailable(
            "invalid authority path length",
        ));
    }
    for mandate in path {
        let grant = mandate.fields();
        let status = current
            .mandates
            .get(&grant.id)
            .ok_or(AuthorityError::MandateUnavailable(
                "current ancestor status is unavailable",
            ))?;
        if status.revoked || status.epoch != grant.revocation_epoch {
            return Err(AuthorityError::MandateUnavailable(
                "an ancestor is revoked or its epoch is stale",
            ));
        }
    }
    validate_lineage(charter, path, query, permission, current.at)
}

fn validate_lineage(
    charter: &CharterFields,
    path: &[Mandate],
    query: &ReceiptQuery,
    permission: Permission,
    at: PosixNanos,
) -> Result<Vec<UsageAccount>, AuthorityError> {
    validate_world(&query.world)?;
    if query.world != charter.world {
        return Err(AuthorityError::WorldEffectDenied);
    }
    if query.company != charter.company {
        return Err(AuthorityError::ScopeUnavailable);
    }
    if path.is_empty() || path.len() > MAX_PATH_DEPTH {
        return Err(AuthorityError::MandateUnavailable(
            "invalid authority path length",
        ));
    }
    check_terms(&charter.terms, query, permission, at)?;
    let mut prior_terms = &charter.terms;
    let mut prior_holder = &charter.accountable;
    let mut prior_id = None;
    let mut visited = BTreeSet::new();
    let mut accounts = vec![UsageAccount::Charter(charter.id.clone())];
    for (index, mandate) in path.iter().enumerate() {
        let grant = mandate.fields();
        if !visited.insert(&grant.id) || grant.parent.as_ref() != prior_id {
            return Err(AuthorityError::MandateUnavailable(
                "authority path is cyclic, duplicated or disconnected",
            ));
        }
        if index == 0 && grant.id != charter.root_mandate {
            return Err(AuthorityError::MandateUnavailable(
                "authority root does not match the charter",
            ));
        }
        if grant.charter != charter.id
            || grant.world != charter.world
            || &grant.issuer != prior_holder
        {
            return Err(AuthorityError::MandateUnavailable(
                "authority lineage does not match its parent",
            ));
        }
        if !grant.terms.narrows(prior_terms) {
            return Err(AuthorityError::MandateUnavailable(
                "child authority widens its ancestor",
            ));
        }
        check_terms(&grant.terms, query, permission, at)?;
        accounts.push(UsageAccount::Mandate(grant.id.clone()));
        prior_id = Some(&grant.id);
        prior_holder = &grant.holder;
        prior_terms = &grant.terms;
    }
    let leaf = path
        .last()
        .expect("nonempty authority path was checked")
        .fields();
    if leaf.id != query.mandate || leaf.holder != query.actor || leaf.workload != query.workload {
        return Err(AuthorityError::ScopeUnavailable);
    }
    Ok(accounts)
}

fn check_terms(
    terms: &GrantTerms,
    query: &ReceiptQuery,
    permission: Permission,
    at: PosixNanos,
) -> Result<(), AuthorityError> {
    // A union of granted classes and clocks never admits their full Cartesian
    // product. Each action retains its class's decision clock (§33.4).
    let class_clock = matches!(
        (query.class, query.clock),
        (ActionClass::Dispatch, AggClock::Event | AggClock::Hour)
            | (ActionClass::Plant, AggClock::Hour | AggClock::Week)
            | (
                ActionClass::Commercial,
                AggClock::Day | AggClock::Quarter | AggClock::Year
            )
            | (ActionClass::Development, AggClock::Quarter | AggClock::Year)
            | (ActionClass::Franchise, AggClock::Event | AggClock::Year)
    );
    if !class_clock {
        return Err(AuthorityError::ScopeUnavailable);
    }
    let terms = terms.fields();
    if !terms.validity.contains(at) {
        return Err(AuthorityError::MandateUnavailable(
            "authority is not effective at the current instant",
        ));
    }
    if !terms.permissions.contains(&permission)
        || !terms.classes.contains(&query.class)
        || !terms.clocks.contains(&query.clock)
        || !terms.scopes.contains(&query.scope)
        || terms.purpose != query.purpose
    {
        return Err(AuthorityError::ScopeUnavailable);
    }
    Ok(())
}

fn intent_query(fields: &ActionIntentFields) -> ReceiptQuery {
    ReceiptQuery {
        actor: fields.actor.clone(),
        workload: fields.workload.clone(),
        mandate: fields.mandate.clone(),
        company: fields.company.clone(),
        world: fields.world.clone(),
        scope: fields.scope.clone(),
        purpose: fields.purpose.clone(),
        class: fields.class,
        clock: fields.clock,
        occurrence: fields.occurrence.clone(),
        payload: fields.payload.clone(),
    }
}

/// Validate a new effect with every cumulative account evaluated jointly.
/// `usage` is reconstructed from accepted business transitions, not submitted by
/// the actor. Fulfilment must not recharge a previously reserved commitment.
pub fn authorize(
    charter: &Charter,
    path: &[Mandate],
    intent: &ActionIntent,
    current: &CurrentAuthority,
    usage: &AuthorityUsage,
) -> Result<AuthorityAdmission, AuthorityError> {
    let fields = intent.fields();
    let query = intent_query(fields);
    let accounts = validate_path(charter, path, &query, fields.permission, current)?;
    if fields.at != current.at {
        return Err(AuthorityError::StaleBasis(
            "intent time differs from the current admission instant",
        ));
    }
    current.basis.validate()?;
    if !fields.basis.matches_current(&current.basis) {
        return Err(AuthorityError::StaleBasis(
            "a scoped read, rule, hold, plan or evidence basis changed",
        ));
    }
    if current.hold != HoldState::Clear {
        return Err(AuthorityError::ObligationEvidenceRequired);
    }
    let binding = intent.binding_digest()?;
    if matches!(
        fields.class,
        ActionClass::Development | ActionClass::Franchise
    ) {
        let approval =
            current
                .reserved_approval
                .as_ref()
                .ok_or(AuthorityError::MandateUnavailable(
                    "reserved action class lacks a resolved signatory",
                ))?;
        if approval.approver == fields.actor
            || approval.intent != binding
            || approval.class != fields.class
            || !approval.validity.contains(current.at)
        {
            return Err(AuthorityError::MandateUnavailable(
                "reserved approval does not bind this intent",
            ));
        }
    }
    let exposure_after = check_exposure(charter, path, &fields.debits, &accounts, usage)?;
    Ok(AuthorityAdmission {
        intent: intent.clone(),
        binding,
        accounts,
        exposure_after,
    })
}

fn check_exposure(
    charter: &Charter,
    path: &[Mandate],
    debits: &LimitAmounts,
    accounts: &[UsageAccount],
    usage: &AuthorityUsage,
) -> Result<AuthorityUsage, AuthorityError> {
    let mut exposure_after = BTreeMap::new();
    let ceilings = std::iter::once(&charter.fields().terms)
        .chain(path.iter().map(|grant| &grant.fields().terms));
    for (account, terms) in accounts.iter().zip(ceilings) {
        let limits = &terms.fields().limits;
        let used = usage
            .get(account)
            .ok_or(AuthorityError::MandateUnavailable(
                "cumulative ancestor exposure is unavailable",
            ))?;
        if !same_axes(limits, debits) || !same_axes(limits, used) {
            return Err(AuthorityError::MandateUnavailable(
                "authority exposure axes do not match",
            ));
        }
        let mut after = BTreeMap::new();
        for (axis, ceiling) in limits {
            let total = used[axis]
                .value()
                .checked_add(debits[axis].value())
                .ok_or(AuthorityError::SharedResourceUnavailable)?;
            if total > ceiling.value() {
                return Err(AuthorityError::SharedResourceUnavailable);
            }
            after.insert(axis.clone(), ExactU128(total));
        }
        exposure_after.insert(account.clone(), after);
    }
    Ok(exposure_after)
}

/// Check historical structure and exposure arithmetic without issuing authority.
///
/// This verifies the recorded lineage, attenuation, identity, decision clock,
/// grant effective times and cumulative ceilings. It does not authenticate past
/// signatures, revocation/hold history, signatory approvals or source-read truth,
/// and deliberately accepts no fabricated current-authority projection. Only
/// `authorize` can produce an admission for a new effect at a current fence.
pub fn validate_recorded(
    charter: &Charter,
    path: &[Mandate],
    intent: &ActionIntent,
    usage: &AuthorityUsage,
) -> Result<AuthorityUsage, AuthorityError> {
    let fields = intent.fields();
    let query = intent_query(fields);
    let accounts = validate_lineage(charter.fields(), path, &query, fields.permission, fields.at)?;
    check_exposure(charter, path, &fields.debits, &accounts, usage)
}

/// Requery checks present access, not permission to execute the old effect again.
/// A stale original basis, business hold or exhausted budget does not hide a
/// receipt from a currently entitled reader. Revoked/expired read grants do.
pub fn authorize_receipt(
    charter: &Charter,
    path: &[Mandate],
    query: &ReceiptQuery,
    current: &CurrentAuthority,
) -> Result<ReceiptAdmission, AuthorityError> {
    validate_reference(query.occurrence.as_str())?;
    let accounts = validate_path(charter, path, query, Permission::ReadReceipt, current)?;
    Ok(ReceiptAdmission {
        query: query.clone(),
        accounts,
    })
}
