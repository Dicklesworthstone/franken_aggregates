//! Scoped obligation admission from a complete, digest-resolved evidence roster.
//!
//! The trusted evidence reader supplies the expected digest, source-cut witness,
//! current instrument revisions and complete requirement roster. Hash resolution
//! proves content identity, not source authenticity or regulatory compliance.
//! This pure slice checks modeled releases; it performs no external action.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use super::authority::{AuthorityScope, HoldState, PrincipalId};
use crate::ids::{ClaimId, EntityId, EvidenceCutId, IdError, RevisionId, WorldRef};
use crate::refusal::RefusalCode;
use crate::time::{AvailabilityBound, HalfOpenInterval};

const MAX_SCOPES: usize = 256;
const MAX_CASES: usize = 1024;
const MAX_EVIDENCE_PER_CASE: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ObligationCaseId(ClaimId);

impl ObligationCaseId {
    pub fn new(value: &str) -> Result<Self, IdError> {
        ClaimId::new(value).map(Self)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InstrumentRevisionRef(RevisionId);

impl InstrumentRevisionRef {
    pub fn new(value: &str) -> Result<Self, IdError> {
        RevisionId::new(value).map(Self)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Independent predicates compose: a permit row cannot discharge a lab or bond.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObligationKind {
    PermitCoverage,
    Boundary,
    FinancialAssurance,
    LaboratoryCoverage,
    Safety,
    WorkerEligibility,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApplicabilityState {
    Applicable,
    NotApplicable,
    Unknown,
    Disputed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstrumentState {
    Effective,
    AdministrativelyContinued,
    Proposed,
    Stayed,
    Superseded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoverageState {
    Authorized,
    Continued,
    Missing,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnforcementState {
    NoActiveHold,
    Discretion,
    ActiveHold,
    Disputed,
}

/// Exact asset/support identity, bound independently to its operator and site.
/// A declared scope with no requirements is distinguishable from an absent scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationScopeBinding {
    pub scope: AuthorityScope,
    pub operator: EntityId,
    pub site: EntityId,
    pub validity: HalfOpenInterval,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationRequirement {
    pub case: ObligationCaseId,
    pub instrument: InstrumentRevisionRef,
    pub scope: AuthorityScope,
    pub kind: ObligationKind,
}

/// A source assessment is evidence, not permission. Its identity, effective
/// coverage, knowledge time, applicability and enforcement are checked separately.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationAssessment {
    pub case: ObligationCaseId,
    pub instrument: InstrumentRevisionRef,
    pub scope: AuthorityScope,
    pub operator: EntityId,
    pub site: EntityId,
    pub kind: ObligationKind,
    pub validity: HalfOpenInterval,
    pub observed_at: PosixNanos,
    pub first_available: AvailabilityBound,
    pub applicability: ApplicabilityState,
    pub instrument_state: InstrumentState,
    pub coverage: CoverageState,
    pub enforcement: EnforcementState,
    pub evidence: BTreeSet<ClaimId>,
    pub reviewer: Option<PrincipalId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationEvidenceFields {
    pub company: EntityId,
    pub world: WorldRef,
    pub evidence_cut: EvidenceCutId,
    pub known_at: AvailabilityBound,
    pub scopes: Vec<ObligationScopeBinding>,
    pub requirements: Vec<ObligationRequirement>,
    pub assessments: Vec<ObligationAssessment>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    try_from = "ObligationEvidenceFields",
    into = "ObligationEvidenceFields"
)]
pub struct ObligationEvidence(ObligationEvidenceFields);

impl From<ObligationEvidence> for ObligationEvidenceFields {
    fn from(value: ObligationEvidence) -> Self {
        value.0
    }
}

impl TryFrom<ObligationEvidenceFields> for ObligationEvidence {
    type Error = ObligationError;

    fn try_from(value: ObligationEvidenceFields) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl ObligationEvidence {
    pub fn new(mut fields: ObligationEvidenceFields) -> Result<Self, ObligationError> {
        if fields.scopes.is_empty()
            || fields.scopes.len() > MAX_SCOPES
            || fields.requirements.len() > MAX_CASES
            || fields.assessments.len() > MAX_CASES
            || fields
                .assessments
                .iter()
                .any(|a| a.evidence.len() > MAX_EVIDENCE_PER_CASE)
        {
            return Err(ObligationError::Invalid("invalid obligation roster size"));
        }
        fields.scopes.sort_by(|a, b| a.scope.cmp(&b.scope));
        fields.requirements.sort_by(|a, b| a.case.cmp(&b.case));
        fields.assessments.sort_by(|a, b| a.case.cmp(&b.case));
        if fields.scopes.windows(2).any(|w| w[0].scope == w[1].scope)
            || fields
                .requirements
                .windows(2)
                .any(|w| w[0].case == w[1].case)
            || fields
                .assessments
                .windows(2)
                .any(|w| w[0].case == w[1].case)
        {
            return Err(ObligationError::Invalid("duplicate obligation identity"));
        }
        let scopes: BTreeSet<_> = fields.scopes.iter().map(|s| &s.scope).collect();
        let cases: BTreeSet<_> = fields.requirements.iter().map(|r| &r.case).collect();
        if fields
            .requirements
            .iter()
            .any(|r| !scopes.contains(&r.scope))
            || fields.assessments.iter().any(|a| !cases.contains(&a.case))
        {
            return Err(ObligationError::Invalid(
                "unregistered obligation scope or case",
            ));
        }
        Ok(Self(fields))
    }

    pub fn fields(&self) -> &ObligationEvidenceFields {
        &self.0
    }

    /// Includes the complete scope and requirement roster, not just present rows.
    pub fn digest(&self) -> Result<WireDigest, ObligationError> {
        let bytes = to_jcs_bytes(self, DecodeBudget::standard())
            .map_err(|_| ObligationError::Invalid("obligation evidence exceeds wire bounds"))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"fquarry.obligations.v1\0");
        hasher.update(&bytes);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|_| ObligationError::Integrity)
    }

    pub fn resolve(self, expected: &WireDigest) -> Result<ResolvedObligations, ObligationError> {
        let digest = self.digest()?;
        if &digest != expected {
            return Err(ObligationError::Integrity);
        }
        Ok(ResolvedObligations {
            evidence: self,
            digest,
        })
    }
}

/// Derived by the fenced consumer from its actual operation and current cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationContext {
    pub company: EntityId,
    pub world: WorldRef,
    pub scope: AuthorityScope,
    pub evidence_cut: EvidenceCutId,
    pub at: PosixNanos,
    pub interval: HalfOpenInterval,
}

/// There is no deserialization or public constructor that skips digest resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedObligations {
    evidence: ObligationEvidence,
    digest: WireDigest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObligationReason {
    MissingScope,
    UnwitnessedCut,
    FutureCut,
    ScopeExpired,
    MissingAssessment,
    InstrumentChanged,
    ScopeChanged,
    OperatorChanged,
    SiteChanged,
    WrongPredicate,
    OutsideValidity,
    MissingEvidence,
    UnwitnessedAssessment,
    UnavailableAtCut,
    UnknownApplicability,
    DisputedEvidence,
    InactiveInstrument,
    MissingCoverage,
    UnknownCoverage,
    ActiveHold,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationIssue {
    pub case: Option<ObligationCaseId>,
    pub reason: ObligationReason,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationDecision {
    hold: HoldState,
    issues: Vec<ObligationIssue>,
}

impl ObligationDecision {
    pub fn hold(&self) -> HoldState {
        self.hold
    }

    /// Only cases in the requested scope appear here; foreign cases stay opaque.
    pub fn issues(&self) -> &[ObligationIssue] {
        &self.issues
    }

    fn add(&mut self, case: Option<&ObligationCaseId>, reason: ObligationReason, hold: HoldState) {
        self.issues.push(ObligationIssue {
            case: case.cloned(),
            reason,
        });
        if self.hold != HoldState::Held {
            self.hold = hold;
        }
    }
}

fn covers(outer: HalfOpenInterval, inner: HalfOpenInterval) -> bool {
    outer.start() <= inner.start() && inner.end() <= outer.end()
}

impl ResolvedObligations {
    pub fn digest(&self) -> &WireDigest {
        &self.digest
    }

    pub fn evaluate(
        &self,
        context: &ObligationContext,
    ) -> Result<ObligationDecision, ObligationError> {
        let fields = self.evidence.fields();
        if !matches!(context.world, WorldRef::Sim(..)) {
            return Err(ObligationError::WorldEffectDenied);
        }
        if fields.company != context.company || fields.world != context.world {
            return Err(ObligationError::ScopeUnavailable);
        }
        if fields.evidence_cut != context.evidence_cut {
            return Err(ObligationError::StaleBasis);
        }
        if !context.interval.contains(context.at) {
            return Err(ObligationError::Invalid(
                "admission instant is outside the action interval",
            ));
        }
        let mut decision = ObligationDecision {
            hold: HoldState::Clear,
            issues: Vec::new(),
        };
        let Some(scope) = fields.scopes.iter().find(|s| s.scope == context.scope) else {
            decision.add(None, ObligationReason::MissingScope, HoldState::Unknown);
            return Ok(decision);
        };
        let known_at = match fields.known_at.instant() {
            Ok(at) if at <= context.at => at,
            Ok(_) => {
                decision.add(None, ObligationReason::FutureCut, HoldState::Unknown);
                return Ok(decision);
            }
            Err(_) => {
                decision.add(None, ObligationReason::UnwitnessedCut, HoldState::Unknown);
                return Ok(decision);
            }
        };
        if !covers(scope.validity, context.interval) {
            decision.add(None, ObligationReason::ScopeExpired, HoldState::Held);
        }
        let assessments: BTreeMap<_, _> = fields.assessments.iter().map(|a| (&a.case, a)).collect();
        for requirement in fields
            .requirements
            .iter()
            .filter(|r| r.scope == context.scope)
        {
            let Some(assessment) = assessments.get(&requirement.case) else {
                decision.add(
                    Some(&requirement.case),
                    ObligationReason::MissingAssessment,
                    HoldState::Unknown,
                );
                continue;
            };
            if let Some((reason, hold)) = assess(requirement, assessment, scope, context, known_at)
            {
                decision.add(Some(&requirement.case), reason, hold);
            }
        }
        Ok(decision)
    }
}

fn assess(
    requirement: &ObligationRequirement,
    assessment: &ObligationAssessment,
    scope: &ObligationScopeBinding,
    context: &ObligationContext,
    known_at: PosixNanos,
) -> Option<(ObligationReason, HoldState)> {
    use ObligationReason as R;
    let mismatch = if assessment.instrument != requirement.instrument {
        Some(R::InstrumentChanged)
    } else if assessment.scope != requirement.scope {
        Some(R::ScopeChanged)
    } else if assessment.operator != scope.operator {
        Some(R::OperatorChanged)
    } else if assessment.site != scope.site {
        Some(R::SiteChanged)
    } else if assessment.kind != requirement.kind {
        Some(R::WrongPredicate)
    } else if !covers(assessment.validity, context.interval) {
        Some(R::OutsideValidity)
    } else {
        None
    };
    if let Some(reason) = mismatch {
        return Some((reason, HoldState::Held));
    }
    if assessment.evidence.is_empty() || assessment.reviewer.is_none() {
        return Some((R::MissingEvidence, HoldState::Unknown));
    }
    let available = match assessment.first_available.instant() {
        Ok(at) => at,
        Err(_) => return Some((R::UnwitnessedAssessment, HoldState::Unknown)),
    };
    if available < assessment.observed_at || available > known_at {
        return Some((R::UnavailableAtCut, HoldState::Unknown));
    }
    match assessment.enforcement {
        EnforcementState::ActiveHold => return Some((R::ActiveHold, HoldState::Held)),
        EnforcementState::Disputed => return Some((R::DisputedEvidence, HoldState::Held)),
        EnforcementState::NoActiveHold | EnforcementState::Discretion => {}
    }
    if !matches!(
        assessment.instrument_state,
        InstrumentState::Effective | InstrumentState::AdministrativelyContinued
    ) {
        return Some((R::InactiveInstrument, HoldState::Held));
    }
    match assessment.applicability {
        ApplicabilityState::Unknown => return Some((R::UnknownApplicability, HoldState::Unknown)),
        ApplicabilityState::Disputed => return Some((R::DisputedEvidence, HoldState::Held)),
        ApplicabilityState::NotApplicable => return None,
        ApplicabilityState::Applicable => {}
    }
    match (assessment.coverage, assessment.instrument_state) {
        (CoverageState::Authorized, InstrumentState::Effective)
        | (CoverageState::Continued, InstrumentState::AdministrativelyContinued) => None,
        (CoverageState::Unknown, _) => Some((R::UnknownCoverage, HoldState::Unknown)),
        _ => Some((R::MissingCoverage, HoldState::Held)),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObligationError {
    Invalid(&'static str),
    Integrity,
    WorldEffectDenied,
    ScopeUnavailable,
    StaleBasis,
}

impl ObligationError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => RefusalCode::Ref305.as_str(),
            Self::Integrity => RefusalCode::Ref234.as_str(),
            Self::WorldEffectDenied => RefusalCode::Ref301.as_str(),
            Self::ScopeUnavailable => RefusalCode::Ref307.as_str(),
            Self::StaleBasis => RefusalCode::Ref302.as_str(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Integrity => 8,
            Self::StaleBasis => 6,
            _ => 7,
        }
    }
}

impl fmt::Display for ObligationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Self::Invalid(reason) => reason,
            Self::Integrity => "obligation evidence does not match the trusted digest",
            Self::WorldEffectDenied => "modeled obligation release requires Sim",
            Self::ScopeUnavailable => "obligation scope is unavailable",
            Self::StaleBasis => "obligation evidence cut changed",
        };
        write!(f, "{}: {reason}", self.code())
    }
}

impl std::error::Error for ObligationError {}
