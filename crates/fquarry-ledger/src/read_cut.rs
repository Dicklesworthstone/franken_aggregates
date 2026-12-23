//! Evaluate observation currency against a single verified cell snapshot (BD-009).
//! Head and support evidence are private to the authorized calling scope. Witness
//! references, source times and workload thresholds must come from trusted inputs.

use std::collections::BTreeMap;
use std::fmt;

use fquarry_core::ids::SupportId;
use fquarry_core::refusal::RefusalCode;
use fquarry_core::time::{AvailabilityBound, CutCompleteness};
use fquarry_wire::exact::PosixNanos;

use crate::journal::{JournalContext, JournalTip, VerifiedJournal};

pub const FQUARRY_REF_238: &str = RefusalCode::Ref238.as_str();

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CutSelector {
    Active,
    /// A previously served projection, including an explicitly empty genesis.
    At(Option<JournalTip>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadPurpose {
    CurrentDecision,
    Historical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreshnessLimits {
    pub max_age_ns: u128,
    pub max_processing_lag_ns: u128,
}

#[derive(Clone, Debug)]
pub struct ReadCutRequest {
    pub selector: CutSelector,
    pub purpose: ReadPurpose,
    /// Workload roster. An unknown deadline basis is represented by None.
    pub required: BTreeMap<SupportId, Option<FreshnessLimits>>,
    pub evaluated_at: AvailabilityBound,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportObservation {
    pub observed_through: AvailabilityBound,
    pub available_at: AvailabilityBound,
    pub admitted_at: AvailabilityBound,
    pub completeness: CutCompleteness,
}

/// Previously admitted support evidence for exactly one head, including its
/// context. An empty head has no digest, so the full context always matters.
#[derive(Clone, Debug)]
pub struct HeadObservations {
    pub context: JournalContext,
    pub head: Option<JournalTip>,
    pub supports: BTreeMap<SupportId, SupportObservation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationFreshness {
    Current,
    Historical,
    Stale,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadDegradation {
    HistoricalRequest,
    SupersededHead,
    MissingRoster,
    MissingHeadEvidence,
    MissingSupport,
    MissingLimits,
    UnknownTiming,
    InconsistentTiming,
    UnknownCoverage,
    CoverageGap,
    TooOld,
    ProcessingLag,
}

impl ReadDegradation {
    fn freshness(self) -> ObservationFreshness {
        match self {
            Self::HistoricalRequest => ObservationFreshness::Historical,
            Self::SupersededHead | Self::TooOld | Self::ProcessingLag | Self::CoverageGap => {
                ObservationFreshness::Stale
            }
            _ => ObservationFreshness::Unknown,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupportReadEvidence {
    pub observation: Option<SupportObservation>,
    pub limits: Option<FreshnessLimits>,
    pub age_ns: Option<u128>,
    pub processing_lag_ns: Option<u128>,
    pub degradation: Option<ReadDegradation>,
}

impl SupportReadEvidence {
    fn evaluate(
        observation: Option<&SupportObservation>,
        limits: Option<FreshnessLimits>,
        evaluated_at: Option<PosixNanos>,
    ) -> Self {
        let observed = observation.and_then(|o| o.observed_through.instant().ok());
        let available = observation.and_then(|o| o.available_at.instant().ok());
        let admitted = observation.and_then(|o| o.admitted_at.instant().ok());
        let age_ns = elapsed(observed, evaluated_at);
        let processing_lag_ns = elapsed(available, admitted);
        let degradation = match (observation, limits) {
            (None, _) => Some(ReadDegradation::MissingSupport),
            (Some(_), None) => Some(ReadDegradation::MissingLimits),
            (Some(o), Some(limit)) => match (observed, available, admitted, evaluated_at) {
                (Some(obs), Some(avail), Some(adm), Some(now)) => {
                    if obs > avail || avail > adm || adm > now {
                        Some(ReadDegradation::InconsistentTiming)
                    } else {
                        match &o.completeness {
                            CutCompleteness::Unknown => Some(ReadDegradation::UnknownCoverage),
                            CutCompleteness::Partial { .. } => Some(ReadDegradation::CoverageGap),
                            _ if age_ns.is_some_and(|age| age > limit.max_age_ns) => {
                                Some(ReadDegradation::TooOld)
                            }
                            _ if processing_lag_ns
                                .is_some_and(|lag| lag > limit.max_processing_lag_ns) =>
                            {
                                Some(ReadDegradation::ProcessingLag)
                            }
                            _ => None,
                        }
                    }
                }
                _ => Some(ReadDegradation::UnknownTiming),
            },
        };
        Self {
            observation: observation.cloned(),
            limits,
            age_ns,
            processing_lag_ns,
            degradation,
        }
    }
}

fn elapsed(start: Option<PosixNanos>, end: Option<PosixNanos>) -> Option<u128> {
    let (start, end) = (start?, end?);
    (start <= end).then(|| end.as_nanos().abs_diff(start.as_nanos()))
}

/// Scoped internal evidence. Do not serialize private digests or source names
/// onto a public surface. BD-063 will bind measured service objectives.
#[derive(Clone, Debug)]
pub struct ReadCutEvidence {
    requested: CutSelector,
    context: JournalContext,
    committed_head: Option<JournalTip>,
    evaluated_at: AvailabilityBound,
    supports: BTreeMap<SupportId, SupportReadEvidence>,
    freshness: ObservationFreshness,
    degradation: Option<ReadDegradation>,
}

impl ReadCutEvidence {
    pub fn requested(&self) -> &CutSelector {
        &self.requested
    }

    pub fn context(&self) -> &JournalContext {
        &self.context
    }

    pub fn committed_head(&self) -> Option<&JournalTip> {
        self.committed_head.as_ref()
    }

    pub fn evaluated_at(&self) -> &AvailabilityBound {
        &self.evaluated_at
    }

    pub fn supports(&self) -> &BTreeMap<SupportId, SupportReadEvidence> {
        &self.supports
    }

    pub fn freshness(&self) -> ObservationFreshness {
        self.freshness
    }

    pub fn degradation(&self) -> Option<ReadDegradation> {
        self.degradation
    }

    pub fn require_current(&self) -> Result<(), CurrentReadRefusal> {
        self.degradation
            .map_or(Ok(()), |reason| Err(CurrentReadRefusal(reason)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentReadRefusal(pub ReadDegradation);

impl CurrentReadRefusal {
    pub fn code(self) -> &'static str {
        FQUARRY_REF_238
    }

    pub fn exit_code(self) -> u8 {
        4
    }
}

impl fmt::Display for CurrentReadRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: read cut cannot support a current decision ({:?})",
            self.code(),
            self.0
        )
    }
}

impl std::error::Error for CurrentReadRefusal {}

#[derive(Debug)]
pub struct ReadSnapshot {
    journal: VerifiedJournal,
    evidence: ReadCutEvidence,
}

impl ReadSnapshot {
    pub fn journal(&self) -> &VerifiedJournal {
        &self.journal
    }

    pub fn evidence(&self) -> &ReadCutEvidence {
        &self.evidence
    }

    /// Return the verified prefix only when it satisfied every current-decision
    /// requirement at the instant of selection.
    pub fn current_journal(&self) -> Result<&VerifiedJournal, CurrentReadRefusal> {
        self.evidence.require_current()?;
        Ok(&self.journal)
    }

    pub(crate) fn assess(
        journal: VerifiedJournal,
        active: Option<&JournalTip>,
        request: &ReadCutRequest,
        observations: Option<&HeadObservations>,
    ) -> Self {
        let bound = observations
            .filter(|o| &o.context == journal.context() && o.head.as_ref() == journal.tip());
        let mut supports = BTreeMap::new();
        let evaluated_at = request.evaluated_at.instant().ok();
        for (id, limits) in &request.required {
            let observation = bound.and_then(|o| o.supports.get(id));
            supports.insert(
                id.clone(),
                SupportReadEvidence::evaluate(observation, *limits, evaluated_at),
            );
        }
        let degradation = if request.purpose == ReadPurpose::Historical {
            Some(ReadDegradation::HistoricalRequest)
        } else if journal.tip() != active {
            Some(ReadDegradation::SupersededHead)
        } else if supports.is_empty() {
            Some(ReadDegradation::MissingRoster)
        } else if bound.is_none() {
            Some(ReadDegradation::MissingHeadEvidence)
        } else {
            supports
                .values()
                .filter_map(|s| s.degradation)
                // Missing timing or coverage makes the whole roster's currency
                // unknown, even if another support is independently stale.
                .min_by_key(|reason| reason.freshness() != ObservationFreshness::Unknown)
        };
        let freshness =
            degradation.map_or(ObservationFreshness::Current, ReadDegradation::freshness);
        let evidence = ReadCutEvidence {
            requested: request.selector.clone(),
            context: journal.context().clone(),
            committed_head: journal.tip().cloned(),
            evaluated_at: request.evaluated_at.clone(),
            supports,
            freshness,
            degradation,
        };
        Self { journal, evidence }
    }
}
