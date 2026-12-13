//! `BD-049.03` (`GATE-AUTH-03`, `KA-AGG-29`, plan §23 / §33.5 / §33.9) —
//! Minimum synthetic obligation pack, §23.4 domain types, jurisdiction resolution
//! (`ADR-OBL-03`), worker eligibility (`INV-OBL-4`), water limit keys & compatible-basis
//! checks (`G-OBL-2`), duty clocks & exam-before-work ordering (`G-OBL-3`), `30 CFR §56.14105`
//! repair holds, post-sale closure survival (`INV-OBL-3`), `KILL-AUTH-3` pack freeze/reopen,
//! and verb projections (`obligation list`, `obligation explain`, `evidence request`).
//!
//! Pure deterministic Rust (`u128`/`i128`, zero floating-point, zero raw pointers, zero wall-clock reads).
//! Re-exports the `BD-049.01` `crate::contract::obligation` types so callers have one unified
//! `fquarry_core::authz::obligation` home without breaking existing M0 consumers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Deserializer, Serialize};

// Preserve 100% compatibility with BD-049.01's contract::obligation surface and
// re-export the single canonical §25.4 EconomicEventRef without redefining it.
pub use crate::contract::economic::EconomicEventRef;
pub use crate::contract::obligation::{
    ApplicabilityState, CoverageState, EnforcementState, InstrumentRevisionRef, InstrumentState,
    ObligationAssessment as ContractObligationAssessment, ObligationCaseId, ObligationContext,
    ObligationDecision, ObligationError, ObligationEvidence, ObligationEvidenceFields,
    ObligationIssue, ObligationKind, ObligationReason, ObligationRequirement,
    ObligationScopeBinding, ResolvedObligations,
};
use crate::contract::authority::HoldState;
use crate::ids::{
    ClaimId, EntityId, EvidenceCutId, IdError, IdErrorKind, OccurrenceId, VerificationReceiptId,
    WitnessRef, WorldRef,
};
use crate::time::{AvailabilityBound, HalfOpenInterval};

pub const FQUARRY_REF_301: &str = "FQUARRY-REF-301";
pub const FQUARRY_REF_305: &str = "FQUARRY-REF-305";
pub const FQUARRY_REF_309: &str = "FQUARRY-REF-309";
pub const FQUARRY_REF_454: &str = "FQUARRY-REF-454";

pub const MINUTE_NS: i128 = 60_000_000_000;
pub const MSHA_IMMEDIATE_DUTY_OFFSET_NS: i128 = 15 * MINUTE_NS;

/// Plan §9 / §14.4 type aliases reusing upstream core definitions verbatim.
pub type EffectiveInterval = HalfOpenInterval;
pub type ObservationTime = PosixNanos;
pub type ClaimRef = ClaimId;
pub type EvidenceCutRef = EvidenceCutId;
pub type VerifierReceiptId = VerificationReceiptId;

fn validate_ref_id(value: &str, id_type: &'static str) -> Result<(), IdError> {
    let kind = if value.is_empty() {
        Some(IdErrorKind::Empty)
    } else if value.chars().any(char::is_control) {
        Some(IdErrorKind::ControlCharacter)
    } else if value.chars().any(char::is_whitespace) {
        Some(IdErrorKind::Whitespace)
    } else {
        None
    };
    match kind {
        Some(kind) => Err(IdError { id_type, kind }),
        None => Ok(()),
    }
}

macro_rules! obligation_ref_ids {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
            #[serde(transparent)]
            pub struct $name(String);

            impl $name {
                pub fn new(value: &str) -> Result<Self, IdError> {
                    validate_ref_id(value, stringify!($name))?;
                    Ok(Self(value.to_owned()))
                }

                pub fn as_str(&self) -> &str {
                    &self.0
                }
            }

            impl fmt::Display for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str(self.as_str())
                }
            }

            impl<'de> Deserialize<'de> for $name {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    let s = String::deserialize(deserializer)?;
                    Self::new(&s).map_err(serde::de::Error::custom)
                }
            }
        )+
    };
}

obligation_ref_ids! {
    /// Site identity (§28 / §14.4).
    SiteId,
    /// Legal entity identity (§28 / §14.4).
    LegalEntityId,
    /// Site revision identity (§28 / §14.4).
    SiteRevisionId,
    /// Operation episode identity (§28 / §14.4).
    OperationEpisodeId,
    /// Issuing regulatory authority identifier (§23.4).
    IssuerId,
    /// Mechanical or mobile plant asset identifier (§23.4).
    AssetId,
    /// Typed compiled geography footprint reference without raw GIS in main (`ADR-GEO-02`).
    GeometryRef,
    /// Water discharge outfall identifier (§23.4).
    OutfallId,
    /// Water monitoring location or meter identifier (§23.4).
    MonitoringLocationId,
    /// Permit limit-set identifier (§23.4).
    LimitSetId,
    /// Monitored water parameter identifier (§23.4).
    ParameterId,
    /// Regulated workplace identifier (§23.4).
    WorkplaceId,
    /// Contractor qualification record reference (§23.4).
    ContractorQualificationRef,
    /// Duty-clock evidence record reference (§23.4).
    DutyClockEvidenceRef,
    /// Accountable human role reference (§14.4 / §23.4).
    PrincipalRoleRef,
    /// Obligation case reference (§14.4 / §23.4).
    ObligationCaseRef,
    /// Jurisdiction assessment record reference (§23.4).
    JurisdictionAssessmentRef,
    /// Maintenance work-order reference for `30 CFR §56.14105` repair holds (§19.8 / §23.4).
    WorkOrderId,
}

/// Typed §23.6 refusal errors with exact exit codes and next commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackError {
    WorldEffectDenied(String),
    ObligationEvidenceRequired {
        case: Option<ObligationCaseRef>,
        reason: String,
    },
    SourceCutUnavailable(String),
    LegalConstraintPricedAway(String),
    InvalidPack(String),
    Overflow(&'static str),
}

impl PackError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::WorldEffectDenied(_) => FQUARRY_REF_301,
            Self::ObligationEvidenceRequired { .. } => FQUARRY_REF_305,
            Self::SourceCutUnavailable(_) => FQUARRY_REF_309,
            Self::LegalConstraintPricedAway(_) => FQUARRY_REF_454,
            Self::InvalidPack(_) => "FQUARRY-REF-491",
            Self::Overflow(_) => "FQUARRY-REF-104",
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::WorldEffectDenied(_) | Self::ObligationEvidenceRequired { .. } => 7,
            Self::SourceCutUnavailable(_) => 4,
            Self::LegalConstraintPricedAway(_) | Self::Overflow(_) => 3,
            Self::InvalidPack(_) => 8,
        }
    }

    pub fn next_command(&self) -> String {
        match self {
            Self::WorldEffectDenied(_) => "fquarry robot-docs verb action prepare".into(),
            Self::ObligationEvidenceRequired { case, .. } => match case {
                Some(c) => format!("fquarry obligation explain --case {c}"),
                None => "fquarry obligation list --as-of current".into(),
            },
            Self::SourceCutUnavailable(_) => "fquarry doctor --json".into(),
            Self::LegalConstraintPricedAway(_) => "fquarry plan check --ref current".into(),
            Self::InvalidPack(_) | Self::Overflow(_) => "fquarry doctor --json".into(),
        }
    }
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): ", self.code(), self.exit_code())?;
        match self {
            Self::WorldEffectDenied(m)
            | Self::SourceCutUnavailable(m)
            | Self::LegalConstraintPricedAway(m)
            | Self::InvalidPack(m) => f.write_str(m),
            Self::ObligationEvidenceRequired { reason, .. } => f.write_str(reason),
            Self::Overflow(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for PackError {}

/// Activity classification driving applicability and jurisdiction selection (§23.3 / §23.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ActivityKind {
    Extraction,
    CrushingAndScreening,
    StockpileHandling,
    ReadyMixBatchPlant,
    AsphaltBatchPlant,
    WetWashAndDischarge,
    StormwaterManagement,
    HaulRoadTransport,
    RailLoadout,
    MarineBargeLoadout,
    MaintenanceRepair,
    ReclamationAndClosure,
    Construction,
}

/// Site/workplace lifecycle phase (§23.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LifecyclePhase {
    Construction,
    Operation,
    Closure,
}

/// Worker training and qualification regime (§23.4, `INV-OBL-4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TrainingRegime {
    MshaPart46,
    MshaPart48,
    OshaSiteSpecific,
}

/// Regulatory jurisdiction pack (§23.4 verbatim).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JurisdictionPack {
    SurfaceMsha,
    UndergroundMsha,
    OshaOrStatePlan,
    RoadTransport,
    RailInterface,
    MarineInterface,
    UnknownUnqualified,
}

/// Distinct water-limit obligation kinds at the same outfall/parameter/period (§23.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LimitType {
    EnforceableLimit,
    Benchmark,
    SamplingObligation,
    ReportingCondition,
}

/// Monitoring statistic axis checked before comparing water measurements (§23.4 / `G-OBL-2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MonitoringStatistic {
    DailyMaximum,
    MonthlyAverage,
    InstantaneousGrab,
    Composite24Hour,
    FlowWeightedAverage,
}

/// Separate water scopes even when infrastructure is shared (`ADJ-X8-4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WaterScopeKind {
    ProcessEffluent,
    Stormwater,
    Dewatering,
    Withdrawal,
}

/// §33.5 obligation lifecycle state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ObligationLifecycleState {
    Pending,
    Due,
    SubmittedEvidence,
    Attested,
    Closed,
    Hold,
    Contested,
    Superseded,
}

impl ObligationLifecycleState {
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (
                Self::Pending,
                Self::Due | Self::Hold | Self::Contested | Self::Superseded,
            ) | (
                Self::Due,
                Self::SubmittedEvidence | Self::Hold | Self::Contested | Self::Superseded,
            ) | (
                Self::SubmittedEvidence,
                Self::Attested | Self::Closed | Self::Hold | Self::Contested | Self::Superseded,
            ) | (
                Self::Attested,
                Self::Closed | Self::Hold | Self::Contested | Self::Superseded,
            ) | (
                Self::Hold,
                Self::Due | Self::SubmittedEvidence | Self::Contested | Self::Superseded,
            ) | (
                Self::Contested,
                Self::Due | Self::SubmittedEvidence | Self::Hold | Self::Superseded,
            ) | (Self::Closed, Self::Superseded)
        )
    }
}

/// §23.4 `ObligationScope` verbatim structure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationScope {
    pub instrument: InstrumentRevisionRef,
    pub authority: IssuerId,
    pub permittee: EntityId,
    pub site: SiteId,
    pub asset: Option<AssetId>,
    pub footprint: Option<GeometryRef>,
    pub activity: ActivityKind,
    pub validity: EffectiveInterval,
    pub evidence_cut: EvidenceCutRef,
}

/// §23.4 `WaterLimitKey` verbatim structure (plus `water_scope` for process vs stormwater separation).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterLimitKey {
    pub instrument: InstrumentRevisionRef,
    pub outfall: OutfallId,
    pub monitoring_location: MonitoringLocationId,
    pub limit_set: LimitSetId,
    pub limit_type: LimitType,
    pub parameter: ParameterId,
    pub statistic: MonitoringStatistic,
    pub period: EffectiveInterval,
    pub water_scope: WaterScopeKind,
}

impl Ord for WaterLimitKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (
            &self.instrument,
            &self.outfall,
            &self.monitoring_location,
            &self.limit_set,
            self.limit_type,
            &self.parameter,
            self.statistic,
            self.period.start(),
            self.period.end(),
            self.water_scope,
        )
            .cmp(&(
                &other.instrument,
                &other.outfall,
                &other.monitoring_location,
                &other.limit_set,
                other.limit_type,
                &other.parameter,
                other.statistic,
                other.period.start(),
                other.period.end(),
                other.water_scope,
            ))
    }
}

impl PartialOrd for WaterLimitKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// §23.4 `WorkerEligibilityRef` verbatim structure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerEligibilityRef {
    pub program: TrainingRegime,
    pub contractor_record: Option<ContractorQualificationRef>,
    pub valid_through: ObservationTime,
}

/// §23.4 `JurisdictionAssessment` verbatim structure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JurisdictionAssessment {
    pub activity: ActivityKind,
    pub workplace: WorkplaceId,
    pub operator: EntityId,
    pub equipment: Option<AssetId>,
    pub phase: LifecyclePhase,
    pub effective_date: ObservationTime,
    pub packs: Vec<JurisdictionPack>,
    pub boundary_evidence: Vec<ClaimRef>,
    pub disputed: bool,
    pub reviewer_disposition: Option<PrincipalRoleRef>,
}

/// §23.4 `ObligationAssessment` verbatim structure (with document status & lifecycle).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationAssessment {
    pub case: ObligationCaseRef,
    pub scope: ObligationScope,
    pub jurisdiction: JurisdictionAssessmentRef,
    pub worker_eligibility: Option<WorkerEligibilityRef>,
    pub applicability: ApplicabilityState,
    pub instrument_state: InstrumentState,
    pub coverage: CoverageState,
    pub enforcement: EnforcementState,
    pub evidence: Vec<ClaimRef>,
    pub due: Option<ObservationTime>,
    pub duty_clock: Option<DutyClockEvidenceRef>,
    pub reviewer: PrincipalRoleRef,
    pub finance: Option<EconomicEventRef>,
    pub water_limit: Option<WaterLimitKey>,
    pub lifecycle: ObligationLifecycleState,
    pub pack_family: PackFamily,
}

/// §23.3 pack families exercised in the M1 minimum pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PackFamily {
    ExtractionAndSiting,
    SurfaceMnmSafety,
    WaterAndPonds,
    LaboratoryCoverage,
    AirAndPlantMoves,
    ReclamationAndClosure,
    JurisdictionAndWorker,
}

/// §23.4 assessment history entry (immutable append-only audit trail).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssessmentHistoryEntry {
    pub first_available: AvailabilityBound,
    pub recorded_at: PosixNanos,
    pub timezone: String,
    pub triggering_occurrence: OccurrenceId,
    pub superseding_revision: Option<InstrumentRevisionRef>,
    pub reason: String,
    pub reviewer_evidence: Vec<ClaimRef>,
}

impl AssessmentHistoryEntry {
    pub fn validate(&self) -> Result<(), PackError> {
        if self.timezone.trim().is_empty() || self.reason.trim().is_empty() {
            return Err(PackError::InvalidPack(
                "assessment history timezone and reason must be non-empty".into(),
            ));
        }
        if self.reviewer_evidence.is_empty() {
            return Err(PackError::InvalidPack(
                "assessment history requires reviewer_evidence".into(),
            ));
        }
        Ok(())
    }
}

/// Exact integer fixture quantities on explicit bases for independent replay (`BD-049.03` AC #2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureBasisQuantities {
    /// Water volume in exact whole cubic meters (`m^3`, fixture basis).
    pub water_m3: ExactU128,
    /// Disturbed/bonded area in exact hundredths of an acre (`0.01 acre` units).
    pub acres_hundredths: ExactU128,
    /// Bond/closure/reclamation/penalty USD in exact cents (`$0.01` units).
    pub usd_cents: ExactU128,
}

/// Persisted §33 `ObligationCase` with its jurisdiction assessment, history, and fixture quantities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationCase {
    pub case_id: ObligationCaseRef,
    pub assessment: ObligationAssessment,
    pub jurisdiction: JurisdictionAssessment,
    pub history: Vec<AssessmentHistoryEntry>,
    pub fixture_quantities: FixtureBasisQuantities,
    pub lab_valid_through: Option<ObservationTime>,
    pub surety_bond_cents: ExactU128,
    pub required_bond_cents: ExactU128,
    pub settled_by_instrument: Option<InstrumentRevisionRef>,
}

impl ObligationCase {
    /// Validate structural invariants before persisting an `ObligationCase` to the journal.
    pub fn validate(&self) -> Result<(), PackError> {
        if self.case_id != self.assessment.case {
            return Err(PackError::InvalidPack(format!(
                "case_id `{}` != assessment.case `{}`",
                self.case_id, self.assessment.case
            )));
        }
        for entry in &self.history {
            entry.validate()?;
        }
        Ok(())
    }

    pub fn transition_lifecycle(
        &mut self,
        next: ObligationLifecycleState,
        entry: AssessmentHistoryEntry,
    ) -> Result<(), PackError> {
        entry.validate()?;
        if !self.assessment.lifecycle.can_transition_to(next) {
            return Err(PackError::InvalidPack(format!(
                "illegal lifecycle transition {:?} -> {:?}",
                self.assessment.lifecycle, next
            )));
        }
        self.assessment.lifecycle = next;
        self.history.push(entry);
        Ok(())
    }

    pub fn digest(&self) -> Result<WireDigest, PackError> {
        let bytes = to_jcs_bytes(self, DecodeBudget::standard())
            .map_err(|e| PackError::InvalidPack(e.to_string()))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"fquarry.obligation-case.v1\0");
        hasher.update(&bytes);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|e| PackError::InvalidPack(e.to_string()))
    }
}

/// Prior context carried across portable moves or construction-to-operation transitions (`G-OBL-1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriorJurisdictionContext {
    pub prior_site: SiteId,
    pub prior_phase: LifecyclePhase,
    pub fresh_review_recorded: bool,
}

/// Result of `ADR-OBL-03` jurisdiction resolution before pack selection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JurisdictionResolution {
    pub packs: BTreeSet<JurisdictionPack>,
    pub hold_state: HoldState,
    pub reason: Option<String>,
}

/// Resolve regulatory jurisdiction before pack selection (`ADR-OBL-03`, `INV-OBL-4`, `KA-AGG-29`).
pub fn resolve_jurisdiction(
    assessment: &JurisdictionAssessment,
    current_site: &SiteId,
    prior: Option<&PriorJurisdictionContext>,
) -> JurisdictionResolution {
    let mut packs: BTreeSet<JurisdictionPack> = assessment.packs.iter().copied().collect();
    if assessment.disputed {
        return JurisdictionResolution {
            packs,
            hold_state: HoldState::Held,
            reason: Some("disputed_jurisdiction_boundary".into()),
        };
    }
    if packs.is_empty() || packs.contains(&JurisdictionPack::UnknownUnqualified) {
        return JurisdictionResolution {
            packs,
            hold_state: HoldState::Held,
            reason: Some("unqualified_or_unknown_jurisdiction_pack".into()),
        };
    }
    if assessment.boundary_evidence.is_empty() {
        return JurisdictionResolution {
            packs,
            hold_state: HoldState::Unknown,
            reason: Some("missing_jurisdiction_boundary_evidence".into()),
        };
    }
    if let Some(p) = prior {
        if &p.prior_site != current_site && !p.fresh_review_recorded {
            return JurisdictionResolution {
                packs,
                hold_state: HoldState::Held,
                reason: Some("portable_move_requires_fresh_jurisdiction_assessment".into()),
            };
        }
        if p.prior_phase == LifecyclePhase::Construction
            && assessment.phase == LifecyclePhase::Operation
            && !p.fresh_review_recorded
        {
            return JurisdictionResolution {
                packs,
                hold_state: HoldState::Held,
                reason: Some("construction_to_operation_requires_fresh_jurisdiction_review".into()),
            };
        }
    }

    // Co-located boundary discipline (KA-AGG-29 (a), INV-OBL-4):
    // Surface extraction/crushing requires SurfaceMsha; operating ready-mix/asphalt plant
    // across the documented stockpile boundary requires OshaOrStatePlan; road/rail/marine
    // interface duties compose alongside rather than being erased by MSHA.
    let missing_required = match assessment.activity {
        ActivityKind::Extraction | ActivityKind::CrushingAndScreening => {
            !packs.contains(&JurisdictionPack::SurfaceMsha)
                && !packs.contains(&JurisdictionPack::UndergroundMsha)
        }
        ActivityKind::ReadyMixBatchPlant | ActivityKind::AsphaltBatchPlant => {
            !packs.contains(&JurisdictionPack::OshaOrStatePlan)
        }
        ActivityKind::HaulRoadTransport => !packs.contains(&JurisdictionPack::RoadTransport),
        ActivityKind::RailLoadout => !packs.contains(&JurisdictionPack::RailInterface),
        ActivityKind::MarineBargeLoadout => !packs.contains(&JurisdictionPack::MarineInterface),
        _ => false,
    };
    if missing_required {
        packs.insert(JurisdictionPack::UnknownUnqualified);
        return JurisdictionResolution {
            packs,
            hold_state: HoldState::Held,
            reason: Some("activity_missing_required_jurisdiction_pack".into()),
        };
    }

    JurisdictionResolution {
        packs,
        hold_state: HoldState::Clear,
        reason: None,
    }
}

/// Separate worker eligibility check (`INV-OBL-4`, `KA-AGG-29 (d)`).
/// Mechanical asset availability NEVER clears missing/expired/wrong-regime worker or contractor eligibility.
pub fn check_worker_eligibility(
    eligibility: Option<&WorkerEligibilityRef>,
    required_program: TrainingRegime,
    require_contractor_record: bool,
    at: ObservationTime,
    _asset_mechanically_available: bool,
) -> Result<(), PackError> {
    let Some(elig) = eligibility else {
        return Err(PackError::ObligationEvidenceRequired {
            case: None,
            reason: "missing_worker_eligibility_record".into(),
        });
    };
    if elig.program != required_program {
        return Err(PackError::ObligationEvidenceRequired {
            case: None,
            reason: format!(
                "worker_training_regime_mismatch: have {:?}, need {:?}",
                elig.program, required_program
            ),
        });
    }
    if require_contractor_record && elig.contractor_record.is_none() {
        return Err(PackError::ObligationEvidenceRequired {
            case: None,
            reason: "missing_contractor_qualification_record".into(),
        });
    }
    if at.0 > elig.valid_through.0 {
        return Err(PackError::ObligationEvidenceRequired {
            case: None,
            reason: "expired_worker_eligibility".into(),
        });
    }
    Ok(())
}

/// Water measurement record checked under `G-OBL-2` (compatible method/unit/stat/point/period + censoring).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterMeasurement {
    pub key: WaterLimitKey,
    pub method_id: String,
    pub unit_id: String,
    /// `None` represents a blank DMR (outcome unknown -> hold scoped wet move).
    pub value_scaled: Option<ExactI128>,
    pub limit_scaled: ExactI128,
    pub qualifier: Option<String>,
    pub censored_below_detection: bool,
    pub enforcement: EnforcementState,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaterCheckOutcome {
    WithinLimit,
    ExceededLimitHold,
    UnknownBlankDmrHoldWetMove,
    IncompatibleBasisHold(String),
    DiscretionZeroWeightHold,
}

/// Check water measurement compatibility and compliance (`G-OBL-2`).
/// Preserves qualifiers and censoring; enforcement discretion has ZERO authorization weight.
pub fn check_water_measurement(
    expected_key: &WaterLimitKey,
    expected_method: &str,
    expected_unit: &str,
    measurement: &WaterMeasurement,
) -> WaterCheckOutcome {
    if &measurement.key != expected_key {
        return WaterCheckOutcome::IncompatibleBasisHold(
            "outfall/location/limit_type/statistic/period/water_scope key mismatch".into(),
        );
    }
    if expected_method.trim().is_empty()
        || expected_unit.trim().is_empty()
        || measurement.method_id.trim().is_empty()
        || measurement.unit_id.trim().is_empty()
    {
        return WaterCheckOutcome::IncompatibleBasisHold(
            "monitoring method or unit basis must be non-empty".into(),
        );
    }
    if measurement.method_id != expected_method || measurement.unit_id != expected_unit {
        return WaterCheckOutcome::IncompatibleBasisHold(
            "monitoring method or unit basis mismatch".into(),
        );
    }
    if matches!(
        measurement.enforcement,
        EnforcementState::ActiveHold | EnforcementState::Disputed
    ) {
        return WaterCheckOutcome::ExceededLimitHold;
    }
    let Some(val) = measurement.value_scaled else {
        return WaterCheckOutcome::UnknownBlankDmrHoldWetMove;
    };
    if val.0 > measurement.limit_scaled.0 {
        // G-OBL-2: enforcement discretion carries zero authorization weight.
        if measurement.enforcement == EnforcementState::Discretion {
            return WaterCheckOutcome::DiscretionZeroWeightHold;
        }
        return WaterCheckOutcome::ExceededLimitHold;
    }
    WaterCheckOutcome::WithinLimit
}

/// Operator knowledge time: exact instant or uncertainty interval (§23.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DutyClockKnowledge {
    Exact(ObservationTime),
    Interval {
        earliest: ObservationTime,
        latest: ObservationTime,
    },
}

/// Duty-clock notification case (§23.4, `G-OBL-3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyClockCase {
    pub case_id: ObligationCaseRef,
    pub accident_classification: String,
    pub operator: EntityId,
    pub accountable_role: PrincipalRoleRef,
    pub knowledge: Option<DutyClockKnowledge>,
    pub knowledge_evidence: Vec<ClaimRef>,
    pub outside_limit_offset_ns: ExactU128,
    pub connector_arrival_ns: Option<ObservationTime>,
    pub recorded_at_ns: ObservationTime,
    pub observed_response_ns: Option<ObservationTime>,
    pub response_evidence: Vec<ClaimRef>,
    pub evaluation_at_ns: ObservationTime,
}

/// Derived outside-limit instant or interval (knowledge interval propagates directly).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutsideLimit {
    Exact(ObservationTime),
    Interval {
        earliest: ObservationTime,
        latest: ObservationTime,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyClockEvaluation {
    pub case_id: ObligationCaseRef,
    pub immediate_duty_routed_to: PrincipalRoleRef,
    pub outside_limit: Option<OutsideLimit>,
    pub outside_limit_passed: bool,
    pub response_timely: Option<bool>,
    pub evidence_gaps: Vec<String>,
    pub operator_owns_live_response: bool,
}

/// Evaluate duty-clock notification without letting connector arrival or recording clocks
/// shift the operator-knowledge outside limit (`G-OBL-3`).
pub fn evaluate_duty_clock(case: &DutyClockCase) -> Result<DutyClockEvaluation, PackError> {
    let offset = i128::try_from(case.outside_limit_offset_ns.value())
        .map_err(|_| PackError::Overflow("outside_limit_offset_ns exceeds i128"))?;
    let mut gaps = Vec::new();
    if case.knowledge_evidence.is_empty() {
        gaps.push("missing_operator_knowledge_evidence".into());
    }
    let outside_limit = match case.knowledge {
        None => {
            gaps.push("unproved_operator_knowledge_time".into());
            None
        }
        Some(DutyClockKnowledge::Exact(t)) => {
            let lim = t
                .0
                .checked_add(offset)
                .ok_or(PackError::Overflow("outside limit overflow"))?;
            Some(OutsideLimit::Exact(PosixNanos(lim)))
        }
        Some(DutyClockKnowledge::Interval { earliest, latest }) => {
            if latest.0 < earliest.0 {
                return Err(PackError::InvalidPack(
                    "knowledge interval latest precedes earliest".into(),
                ));
            }
            let e = earliest
                .0
                .checked_add(offset)
                .ok_or(PackError::Overflow("outside limit earliest overflow"))?;
            let l = latest
                .0
                .checked_add(offset)
                .ok_or(PackError::Overflow("outside limit latest overflow"))?;
            Some(OutsideLimit::Interval {
                earliest: PosixNanos(e),
                latest: PosixNanos(l),
            })
        }
    };

    let has_response = case.observed_response_ns.is_some() && !case.response_evidence.is_empty();
    if !has_response {
        gaps.push("missing_response_evidence".into());
    }

    let (outside_limit_passed, response_timely) = match outside_limit {
        None => (false, None),
        Some(OutsideLimit::Exact(lim)) => {
            let passed = case.evaluation_at_ns.0 > lim.0 && !has_response;
            let timely = if has_response {
                Some(case.observed_response_ns.unwrap().0 <= lim.0)
            } else {
                None
            };
            (passed, timely)
        }
        Some(OutsideLimit::Interval { earliest, latest }) => {
            let passed = case.evaluation_at_ns.0 > latest.0 && !has_response;
            let timely = if has_response {
                let r = case.observed_response_ns.unwrap().0;
                if r <= earliest.0 {
                    Some(true)
                } else if r > latest.0 {
                    Some(false)
                } else {
                    gaps.push("response_within_ambiguous_outside_limit_interval".into());
                    None
                }
            } else {
                None
            };
            (passed, timely)
        }
    };

    Ok(DutyClockEvaluation {
        case_id: case.case_id.clone(),
        immediate_duty_routed_to: case.accountable_role.clone(),
        outside_limit,
        outside_limit_passed,
        response_timely,
        evidence_gaps: gaps,
        operator_owns_live_response: true,
    })
}

/// Witnessed tie-breaking order for workplace exam-before-work checks (§23.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WitnessedExamOrder {
    ExamBeforeWork,
    WorkBeforeExam,
    TieWitnessedExamFirst,
    UnorderedMissingWitness,
}

/// Workplace examination record (§23.4, `G-OBL-3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExaminationRecord {
    pub workplace: WorkplaceId,
    pub shift_id: String,
    pub designated_examiner: Option<PrincipalRoleRef>,
    pub completion_ns: Option<ObservationTime>,
    pub first_work_start_ns: ObservationTime,
    pub witnessed_order: WitnessedExamOrder,
}

/// Evaluate proved exam-before-work ordering; connector arrival never supplies order.
pub fn evaluate_examination(record: &ExaminationRecord) -> Result<HoldState, PackError> {
    if record.designated_examiner.is_none() {
        return Err(PackError::ObligationEvidenceRequired {
            case: None,
            reason: "missing_designated_examiner".into(),
        });
    }
    let Some(comp) = record.completion_ns else {
        return Err(PackError::ObligationEvidenceRequired {
            case: None,
            reason: "missing_workplace_examination_completion".into(),
        });
    };
    if comp.0 < record.first_work_start_ns.0
        && matches!(
            record.witnessed_order,
            WitnessedExamOrder::ExamBeforeWork | WitnessedExamOrder::TieWitnessedExamFirst
        )
    {
        return Ok(HoldState::Clear);
    }
    if comp.0 == record.first_work_start_ns.0
        && record.witnessed_order == WitnessedExamOrder::TieWitnessedExamFirst
    {
        return Ok(HoldState::Clear);
    }
    Err(PackError::ObligationEvidenceRequired {
        case: None,
        reason: "unproved_exam_before_work_ordering".into(),
    })
}

/// Narrowly scoped zero-production motion-required test window under `30 CFR §56.14105` (§19.8 / §23.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MotionTestWindow {
    pub window_id: String,
    pub validity: EffectiveInterval,
    pub zero_production_only: bool,
}

/// `30 CFR §56.14105` repair lockout hold bound to asset, work order, condition revision & protection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepairHoldRecord {
    pub case_id: ObligationCaseRef,
    pub asset: AssetId,
    pub work_order: WorkOrderId,
    pub condition_revision: InstrumentRevisionRef,
    pub protection_evidence: Vec<ClaimRef>,
    pub test_window: Option<MotionTestWindow>,
    pub work_completed: bool,
    pub test_passed: bool,
    pub return_to_service_evidence: Vec<ClaimRef>,
    pub rts_recorded_at: Option<ObservationTime>,
    pub rts_hold_epoch_current: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepairActionRequest {
    MotionRequiredTest {
        at: ObservationTime,
        zero_production: bool,
    },
    ProductionRelease {
        at: ObservationTime,
    },
}

/// Evaluate `30 CFR §56.14105` repair hold:
/// - motion-required test needs protection evidence, zero-production flag, and unexpired window;
/// - work completion & test pass carry ZERO production release without separate current RTS evidence!
pub fn evaluate_repair_hold(
    hold: &RepairHoldRecord,
    req: RepairActionRequest,
) -> Result<(), PackError> {
    match req {
        RepairActionRequest::MotionRequiredTest {
            at,
            zero_production,
        } => {
            if !zero_production {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "motion_test_cannot_carry_production".into(),
                });
            }
            if hold.protection_evidence.is_empty() {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "missing_repair_lockout_protection_evidence".into(),
                });
            }
            let Some(win) = &hold.test_window else {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "missing_motion_test_window_scope".into(),
                });
            };
            if !win.zero_production_only || !win.validity.contains(at) {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "motion_test_window_expired_or_non_zero_production".into(),
                });
            }
            Ok(())
        }
        RepairActionRequest::ProductionRelease { at } => {
            if !hold.work_completed || !hold.test_passed {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "premature_production_release_before_repair_and_test".into(),
                });
            }
            if hold.return_to_service_evidence.is_empty() {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "missing_separate_return_to_service_evidence".into(),
                });
            }
            let Some(rts_at) = hold.rts_recorded_at else {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "missing_return_to_service_timestamp".into(),
                });
            };
            if !hold.rts_hold_epoch_current || at.0 < rts_at.0 {
                return Err(PackError::ObligationEvidenceRequired {
                    case: Some(hold.case_id.clone()),
                    reason: "stale_or_premature_return_to_service_epoch".into(),
                });
            }
            Ok(())
        }
    }
}

/// Residual closure cash flow valued once on terminal basis (`INV-OBL-3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClosureCashFlow {
    pub flow_id: String,
    pub due_at: ObservationTime,
    pub amount_usd_cents: ExactU128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorporateTransactionKind {
    AssetSale,
    LeaseExit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostTransactionSurvivalReport {
    pub transaction: CorporateTransactionKind,
    pub surviving_cases: Vec<ObligationCaseRef>,
    pub settled_cases: Vec<ObligationCaseRef>,
    pub total_residual_closure_usd_cents: ExactU128,
    pub unique_flow_count: ExactU128,
}

/// `INV-OBL-3`: outstanding reclamation and water obligations survive sale or lease exit
/// until an instrument-backed settlement exists; each residual closure cash flow is valued once.
pub fn evaluate_post_transaction_survival(
    transaction: CorporateTransactionKind,
    cases: &[ObligationCase],
    closure_flows: &[ClosureCashFlow],
) -> Result<PostTransactionSurvivalReport, PackError> {
    let mut surviving = Vec::new();
    let mut settled = Vec::new();
    for c in cases {
        let is_surviving_family = matches!(
            c.assessment.pack_family,
            PackFamily::ReclamationAndClosure | PackFamily::WaterAndPonds
        );
        if !is_surviving_family {
            continue;
        }
        if c.settled_by_instrument.is_some()
            && c.assessment.lifecycle == ObligationLifecycleState::Closed
        {
            settled.push(c.case_id.clone());
        } else {
            surviving.push(c.case_id.clone());
        }
    }

    let mut seen_flows = BTreeSet::new();
    let mut total_cents = 0_u128;
    for flow in closure_flows {
        if flow.flow_id.trim().is_empty() {
            return Err(PackError::InvalidPack("blank closure flow_id".into()));
        }
        if !seen_flows.insert(flow.flow_id.as_str()) {
            return Err(PackError::InvalidPack(format!(
                "duplicate residual closure cash flow `{}` violates INV-OBL-3 once-only valuation",
                flow.flow_id
            )));
        }
        total_cents = total_cents
            .checked_add(flow.amount_usd_cents.value())
            .ok_or(PackError::Overflow("closure cash flow overflow"))?;
    }

    Ok(PostTransactionSurvivalReport {
        transaction,
        surviving_cases: surviving,
        settled_cases: settled,
        total_residual_closure_usd_cents: ExactU128(total_cents),
        unique_flow_count: ExactU128(seen_flows.len() as u128),
    })
}

/// Hard legal-constraint guard (`INV-P6`, `FQUARRY-REF-454`, exit 3):
/// a modeled comparison that tries to price away a held legal constraint is always refused.
pub fn enforce_legal_constraint_unpriced(
    case_held: bool,
    attempted_pricing_offset_usd_cents: u128,
) -> Result<(), PackError> {
    if case_held && attempted_pricing_offset_usd_cents > 0 {
        return Err(PackError::LegalConstraintPricedAway(
            "modeled comparison attempted to price away a held legal constraint (INV-P6)".into(),
        ));
    }
    Ok(())
}

/// Release request evaluated through the minimum obligation pack at the §33 reducer boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseEvaluationRequest {
    pub world: WorldRef,
    pub operator: EntityId,
    pub permittee: EntityId,
    pub site: SiteId,
    pub asset: Option<AssetId>,
    pub footprint: Option<GeometryRef>,
    pub activity: ActivityKind,
    pub workplace: WorkplaceId,
    pub phase: LifecyclePhase,
    pub interval: EffectiveInterval,
    pub at: ObservationTime,
    pub evidence_cut: EvidenceCutRef,
    pub known_at: ObservationTime,
    pub source_cut_available: bool,
    pub water_scope: Option<WaterScopeKind>,
    pub water_measurement: Option<(WaterMeasurement, String, String)>,
    pub worker_check: Option<(TrainingRegime, bool, bool)>,
    pub prior_jurisdiction: Option<PriorJurisdictionContext>,
    pub repair_hold: Option<(RepairHoldRecord, RepairActionRequest)>,
    pub examination: Option<ExaminationRecord>,
    pub attempted_pricing_offset_usd_cents: ExactU128,
}

/// Outcome of evaluating a release request against the obligation pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackEvaluationOutcome {
    pub released: bool,
    pub refusal_code: Option<String>,
    pub exit_code: u8,
    pub held_cases: Vec<ObligationCaseRef>,
    pub held_reasons: Vec<String>,
    pub active_jurisdiction_packs: BTreeSet<JurisdictionPack>,
    pub affected_quantities: FixtureBasisQuantities,
    pub accountable_roles: BTreeSet<PrincipalRoleRef>,
}

fn case_touches_request(case: &ObligationCase, req: &ReleaseEvaluationRequest) -> bool {
    let sc = &case.assessment.scope;
    if sc.site != req.site {
        return false;
    }
    if let (Some(ca), Some(ra)) = (&sc.asset, &req.asset)
        && ca != ra
    {
        return false;
    }
    if let (Some(wk), Some(rw)) = (&case.assessment.water_limit, req.water_scope)
        && wk.water_scope != rw
    {
        return false;
    }
    sc.activity == req.activity
}

/// Evaluate one release request through the minimum obligation pack (`ADR-OBL-01..03`, `INV-OBL-1..4`, `G-OBL-1..3`).
/// Holds ONLY affected scope and lets genuinely unaffected scope release cleanly.
pub fn evaluate_obligation_pack(
    cases: &[ObligationCase],
    req: &ReleaseEvaluationRequest,
    kill_state: &KillAuth3State,
) -> Result<PackEvaluationOutcome, PackError> {
    if !matches!(req.world, WorldRef::Sim(..)) {
        return Err(PackError::WorldEffectDenied(
            "modeled release requires Sim world scope (ADR-AUTH-01)".into(),
        ));
    }
    if !req.source_cut_available {
        return Err(PackError::SourceCutUnavailable(
            "dated source cut is unavailable for obligation evaluation".into(),
        ));
    }
    if !req.interval.contains(req.at) {
        return Err(PackError::InvalidPack(
            "evaluation instant lies outside requested release interval".into(),
        ));
    }

    let mut matched_cases = 0_usize;
    let mut held_cases = Vec::new();
    let mut held_reasons = Vec::new();
    let mut active_packs = BTreeSet::new();
    let mut roles = BTreeSet::new();
    let mut total_m3 = 0_u128;
    let mut total_acres = 0_u128;
    let mut total_usd = 0_u128;

    for case in cases {
        if !case_touches_request(case, req) {
            continue;
        }
        matched_cases += 1;

        let sc = &case.assessment.scope;
        roles.insert(case.assessment.reviewer.clone());
        total_m3 = total_m3
            .checked_add(case.fixture_quantities.water_m3.value())
            .ok_or(PackError::Overflow("water_m3 sum overflow"))?;
        total_acres = total_acres
            .checked_add(case.fixture_quantities.acres_hundredths.value())
            .ok_or(PackError::Overflow("acres sum overflow"))?;
        total_usd = total_usd
            .checked_add(case.fixture_quantities.usd_cents.value())
            .ok_or(PackError::Overflow("usd sum overflow"))?;

        if kill_state.is_family_frozen(case.assessment.pack_family) {
            held_cases.push(case.case_id.clone());
            held_reasons.push(format!(
                "kill_auth_3_pack_frozen:{:?}",
                case.assessment.pack_family
            ));
            continue;
        }

        // Jurisdiction resolution first (ADR-OBL-03).
        let jres = resolve_jurisdiction(
            &case.jurisdiction,
            &req.site,
            req.prior_jurisdiction.as_ref(),
        );
        for p in &jres.packs {
            active_packs.insert(*p);
        }

        let mut case_reasons = Vec::new();
        if jres.hold_state != HoldState::Clear {
            case_reasons.push(
                jres.reason
                    .unwrap_or_else(|| "jurisdiction_unresolved".into()),
            );
        }

        // Known-at check: check history availability <= req.known_at (INV-OBL-2).
        let visible_history: Vec<&AssessmentHistoryEntry> = case
            .history
            .iter()
            .filter(|h| {
                h.first_available
                    .instant()
                    .is_ok_and(|avail| avail.0 <= req.known_at.0)
            })
            .collect();
        if visible_history.is_empty() {
            case_reasons.push("no_assessment_available_at_known_at_cut".into());
        }
        // Any visible superseding revision != current instrument supersedes it
        // (subsequent non-superseding audit notes never clear a recorded supersession).
        let superseded_visible = visible_history.iter().any(|entry| {
            entry
                .superseding_revision
                .as_ref()
                .is_some_and(|sup| sup != &sc.instrument)
        });
        if superseded_visible {
            case_reasons.push("instrument_superseded_by_known_at_amendment".into());
        }

        // Jurisdiction phase and activity must match the request (KA-AGG-29(c) / G-OBL-1).
        if case.jurisdiction.phase != req.phase {
            case_reasons.push("jurisdiction_phase_mismatch_requires_review".into());
        }
        if case.jurisdiction.activity != req.activity {
            case_reasons.push("jurisdiction_activity_mismatch".into());
        }

        // INV-OBL-1: permittee, operator, footprint, cut, and validity must match; never infer.
        if sc.evidence_cut != req.evidence_cut {
            case_reasons.push("stale_evidence_cut_mismatch".into());
        }
        if sc.permittee != req.permittee {
            case_reasons.push("changed_permittee_no_inferred_transfer".into());
        }
        if case.jurisdiction.operator != req.operator {
            case_reasons.push("changed_operator_no_inferred_transfer".into());
        }
        if sc.footprint.is_some() && req.footprint.as_ref() != sc.footprint.as_ref() {
            case_reasons.push("outside_or_missing_permitted_boundary_footprint".into());
        }
        if sc.validity.start() > req.interval.start() || req.interval.end() > sc.validity.end() {
            case_reasons.push("expired_permit_coverage_validity".into());
        }
        if case.required_bond_cents.value() > case.surety_bond_cents.value() {
            case_reasons.push("financial_assurance_bond_missing_or_short".into());
        }
        if let Some(lab_exp) = case.lab_valid_through
            && req.at.0 > lab_exp.0
        {
            case_reasons.push("expired_laboratory_accreditation".into());
        }

        // Document status, applicability, coverage, enforcement, lifecycle checked independently.
        if case.assessment.evidence.is_empty() {
            case_reasons.push("missing_supporting_evidence".into());
        }
        match case.assessment.enforcement {
            EnforcementState::ActiveHold => case_reasons.push("active_enforcement_hold".into()),
            EnforcementState::Disputed => case_reasons.push("disputed_enforcement".into()),
            EnforcementState::NoActiveHold | EnforcementState::Discretion => {}
        }
        if !matches!(
            case.assessment.lifecycle,
            ObligationLifecycleState::Attested | ObligationLifecycleState::Closed
        ) {
            case_reasons.push(format!("lifecycle_{:?}", case.assessment.lifecycle));
        }
        if !matches!(
            case.assessment.instrument_state,
            InstrumentState::Effective | InstrumentState::AdministrativelyContinued
        ) {
            case_reasons.push(format!(
                "inactive_instrument_state_{:?}",
                case.assessment.instrument_state
            ));
        }
        match case.assessment.applicability {
            ApplicabilityState::Disputed => case_reasons.push("disputed_applicability".into()),
            ApplicabilityState::Unknown => case_reasons.push("unknown_applicability".into()),
            ApplicabilityState::NotApplicable => {}
            ApplicabilityState::Applicable => {
                let covered = matches!(
                    (case.assessment.coverage, case.assessment.instrument_state),
                    (CoverageState::Authorized, InstrumentState::Effective)
                        | (
                            CoverageState::Continued,
                            InstrumentState::AdministrativelyContinued
                        )
                );
                if !covered {
                    // G-OBL-2: enforcement discretion carries zero authorization weight.
                    if case.assessment.enforcement == EnforcementState::Discretion {
                        case_reasons.push("enforcement_discretion_has_zero_auth_weight".into());
                    } else {
                        case_reasons.push("missing_or_unknown_coverage".into());
                    }
                }
            }
        }

        // Water limit compatible-basis check (G-OBL-2).
        // Enforceable water limits never fail open when a measurement is omitted.
        if let Some(limit_key) = &case.assessment.water_limit {
            if let Some((meas, exp_method, exp_unit)) = &req.water_measurement {
                match check_water_measurement(limit_key, exp_method, exp_unit, meas) {
                    WaterCheckOutcome::WithinLimit => {}
                    WaterCheckOutcome::ExceededLimitHold => {
                        case_reasons.push("water_limit_exceeded".into());
                    }
                    WaterCheckOutcome::UnknownBlankDmrHoldWetMove => {
                        case_reasons.push("blank_dmr_outcome_unknown_hold_wet_move".into());
                    }
                    WaterCheckOutcome::IncompatibleBasisHold(why) => {
                        case_reasons.push(format!("water_incompatible_basis:{why}"));
                    }
                    WaterCheckOutcome::DiscretionZeroWeightHold => {
                        case_reasons.push("water_enforcement_discretion_zero_weight".into());
                    }
                }
            } else if limit_key.limit_type == LimitType::EnforceableLimit {
                case_reasons.push("missing_water_monitoring_measurement".into());
            }
        }

        // Worker eligibility check separate from asset availability (INV-OBL-4).
        if let Some((required_prog, req_contractor, asset_avail)) = req.worker_check
            && let Err(e) = check_worker_eligibility(
                case.assessment.worker_eligibility.as_ref(),
                required_prog,
                req_contractor,
                req.at,
                asset_avail,
            )
        {
            case_reasons.push(e.to_string());
        }

        if !case_reasons.is_empty() {
            held_cases.push(case.case_id.clone());
            held_reasons.extend(case_reasons);
        }
    }

    // Fail closed if no registered obligation case matched the requested scope (G-OBL-1).
    if matched_cases == 0 && req.repair_hold.is_none() && req.examination.is_none() {
        held_reasons.push("unregistered_obligation_scope".into());
    }

    // Repair hold (§19.8 / §23.4) & Examination (§23.4 / G-OBL-3) checks.
    if let Some((rhold, rreq)) = &req.repair_hold
        && let Err(e) = evaluate_repair_hold(rhold, *rreq)
    {
        held_cases.push(rhold.case_id.clone());
        held_reasons.push(e.to_string());
    }
    if let Some(exam) = &req.examination
        && let Err(e) = evaluate_examination(exam)
    {
        held_reasons.push(e.to_string());
    }

    let is_held = !held_cases.is_empty() || !held_reasons.is_empty();
    enforce_legal_constraint_unpriced(is_held, req.attempted_pricing_offset_usd_cents.value())?;

    Ok(PackEvaluationOutcome {
        released: !is_held,
        refusal_code: if is_held {
            Some(FQUARRY_REF_305.into())
        } else {
            None
        },
        exit_code: if is_held { 7 } else { 0 },
        held_cases,
        held_reasons,
        active_jurisdiction_packs: active_packs,
        affected_quantities: FixtureBasisQuantities {
            water_m3: ExactU128(total_m3),
            acres_hundredths: ExactU128(total_acres),
            usd_cents: ExactU128(total_usd),
        },
        accountable_roles: roles,
    })
}

/// `KILL-AUTH-3` pack-freeze and reopen discipline (§23.8 / §33.9).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KillAuth3State {
    pub pack_revision: u32,
    pub frozen_families: BTreeMap<PackFamily, FrozenPackRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenPackRecord {
    pub false_release_case: ObligationCaseRef,
    pub held_output_refs: Vec<String>,
    pub frozen_at_revision: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackReopenProof {
    pub newly_proved_applicability: bool,
    pub qualified_current_source_cut: Option<EvidenceCutRef>,
    pub full_positive_negative_replay_passed: bool,
    pub new_pack_revision: u32,
}

impl KillAuth3State {
    pub fn new(pack_revision: u32) -> Self {
        Self {
            pack_revision,
            frozen_families: BTreeMap::new(),
        }
    }

    pub fn is_family_frozen(&self, family: PackFamily) -> bool {
        self.frozen_families.contains_key(&family)
    }

    /// A single false release freezes the affected pack and marks associated outputs held.
    pub fn record_false_release(
        &mut self,
        family: PackFamily,
        case_id: ObligationCaseRef,
        held_output_refs: Vec<String>,
    ) {
        self.frozen_families.insert(
            family,
            FrozenPackRecord {
                false_release_case: case_id,
                held_output_refs,
                frozen_at_revision: self.pack_revision,
            },
        );
    }

    /// Reopening requires that the pack family is currently frozen, newly proved
    /// applicability, a qualified current source cut, full positive/negative replay,
    /// and a strictly newer pack revision.
    pub fn attempt_reopen(
        &mut self,
        family: PackFamily,
        proof: &PackReopenProof,
    ) -> Result<(), PackError> {
        if !self.frozen_families.contains_key(&family) {
            return Err(PackError::InvalidPack(format!(
                "pack family {family:?} is not frozen under KILL-AUTH-3"
            )));
        }
        if !proof.newly_proved_applicability
            || proof.qualified_current_source_cut.is_none()
            || !proof.full_positive_negative_replay_passed
            || proof.new_pack_revision <= self.pack_revision
        {
            return Err(PackError::ObligationEvidenceRequired {
                case: None,
                reason: "kill_auth_3_reopen_proof_incomplete".into(),
            });
        }
        self.frozen_families.remove(&family);
        self.pack_revision = proof.new_pack_revision;
        Ok(())
    }
}

/// Verb projection for `fquarry obligation list --as-of <cut>` (§23.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationListRow {
    pub case_id: ObligationCaseRef,
    pub site: SiteId,
    pub activity: ActivityKind,
    pub lifecycle: ObligationLifecycleState,
    pub due: Option<ObservationTime>,
    pub jurisdiction_packs: Vec<JurisdictionPack>,
    pub evidence_class: String,
    pub held_scope: bool,
}

/// Verb projection for `fquarry obligation explain --case <ref>` (§23.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationExplainView {
    pub case_id: ObligationCaseRef,
    pub instrument_revision: InstrumentRevisionRef,
    pub amendment_lineage: Vec<InstrumentRevisionRef>,
    pub history_count: ExactU128,
    pub evidence_gaps: Vec<String>,
    pub accountable_role: PrincipalRoleRef,
    pub no_claim_flags: NoClaimFlags,
}

/// Verb projection for `fquarry evidence request --draft --case <ref>` (§23.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceRequestDraft {
    pub case_id: ObligationCaseRef,
    pub draft: bool,
    pub synthetic: bool,
    pub accountable_role: PrincipalRoleRef,
    pub requested_items: Vec<String>,
    pub no_claim_flags: NoClaimFlags,
}

fn collect_case_gaps(case: &ObligationCase, as_of_known_at: Option<ObservationTime>) -> Vec<String> {
    let mut gaps = Vec::new();
    if case.assessment.evidence.is_empty() {
        gaps.push("missing_supporting_evidence".into());
    }
    if case.required_bond_cents.value() > case.surety_bond_cents.value() {
        gaps.push("financial_assurance_shortfall".into());
    }
    let jres = resolve_jurisdiction(&case.jurisdiction, &case.assessment.scope.site, None);
    if jres.hold_state != HoldState::Clear {
        gaps.push(
            jres.reason
                .unwrap_or_else(|| "jurisdiction_unresolved".into()),
        );
    }
    if case.jurisdiction.activity != case.assessment.scope.activity {
        gaps.push("jurisdiction_activity_mismatch".into());
    }
    if matches!(
        case.assessment.enforcement,
        EnforcementState::ActiveHold | EnforcementState::Disputed
    ) {
        gaps.push(format!("enforcement_{:?}", case.assessment.enforcement));
    }
    if matches!(
        case.assessment.applicability,
        ApplicabilityState::Disputed | ApplicabilityState::Unknown
    ) {
        gaps.push(format!("applicability_{:?}", case.assessment.applicability));
    }
    if !matches!(
        case.assessment.instrument_state,
        InstrumentState::Effective | InstrumentState::AdministrativelyContinued
    ) {
        gaps.push(format!(
            "inactive_instrument_{:?}",
            case.assessment.instrument_state
        ));
    }
    if case.assessment.applicability == ApplicabilityState::Applicable
        && !matches!(
            (case.assessment.coverage, case.assessment.instrument_state),
            (CoverageState::Authorized, InstrumentState::Effective)
                | (
                    CoverageState::Continued,
                    InstrumentState::AdministrativelyContinued
                )
        )
    {
        gaps.push("missing_or_unknown_coverage".into());
    }
    if !matches!(
        case.assessment.lifecycle,
        ObligationLifecycleState::Attested | ObligationLifecycleState::Closed
    ) {
        gaps.push(format!("lifecycle_{:?}", case.assessment.lifecycle));
    }
    let superseded = case.history.iter().any(|h| {
        let visible = match as_of_known_at {
            Some(cut) => h.first_available.instant().is_ok_and(|t| t.0 <= cut.0),
            None => true,
        };
        visible
            && h.superseding_revision
                .as_ref()
                .is_some_and(|sup| sup != &case.assessment.scope.instrument)
    });
    if superseded {
        gaps.push("instrument_superseded".into());
    }
    gaps
}

pub fn project_obligation_list(
    cases: &[ObligationCase],
    as_of_known_at: ObservationTime,
) -> Vec<ObligationListRow> {
    cases
        .iter()
        .filter(|c| {
            c.history.iter().any(|h| {
                h.first_available
                    .instant()
                    .is_ok_and(|t| t.0 <= as_of_known_at.0)
            })
        })
        .map(|c| {
            let gaps = collect_case_gaps(c, Some(as_of_known_at));
            ObligationListRow {
                case_id: c.case_id.clone(),
                site: c.assessment.scope.site.clone(),
                activity: c.assessment.scope.activity,
                lifecycle: c.assessment.lifecycle,
                due: c.assessment.due,
                jurisdiction_packs: c.jurisdiction.packs.clone(),
                evidence_class: if c.assessment.evidence.is_empty() {
                    "MissingEvidence".into()
                } else {
                    "SyntheticFixtureRecorded".into()
                },
                held_scope: !gaps.is_empty(),
            }
        })
        .collect()
}

pub fn project_obligation_explain(case: &ObligationCase) -> ObligationExplainView {
    let mut lineage = vec![case.assessment.scope.instrument.clone()];
    for h in &case.history {
        if let Some(sup) = &h.superseding_revision
            && !lineage.contains(sup)
        {
            lineage.push(sup.clone());
        }
    }
    let gaps = collect_case_gaps(case, None);
    ObligationExplainView {
        case_id: case.case_id.clone(),
        instrument_revision: case.assessment.scope.instrument.clone(),
        amendment_lineage: lineage,
        history_count: ExactU128(case.history.len() as u128),
        evidence_gaps: gaps,
        accountable_role: case.assessment.reviewer.clone(),
        no_claim_flags: NoClaimFlags::FALSE,
    }
}

pub fn project_evidence_request(case: &ObligationCase) -> EvidenceRequestDraft {
    let explained = project_obligation_explain(case);
    let requested_items = if explained.evidence_gaps.is_empty() {
        vec!["current_source_cut_revalidation".into()]
    } else {
        explained.evidence_gaps
    };
    EvidenceRequestDraft {
        case_id: case.case_id.clone(),
        draft: true,
        synthetic: true,
        accountable_role: case.assessment.reviewer.clone(),
        requested_items,
        no_claim_flags: NoClaimFlags::FALSE,
    }
}

// ---------------------------------------------------------------------------
// Synthetic GATE-AUTH-03 & KA-AGG-29 Fixture Suite (§23.8, §33.9)
// ---------------------------------------------------------------------------

/// One paired fixture case (affected scope vs genuinely unaffected control scope).
#[derive(Clone, Debug)]
pub struct PairedObligationFixture {
    pub id: String,
    pub label: String,
    pub cases: Vec<ObligationCase>,
    pub affected_request: ReleaseEvaluationRequest,
    pub unaffected_control_request: ReleaseEvaluationRequest,
    pub expected_refusal_code: &'static str,
    pub expected_exit_code: u8,
}

fn sim_world() -> WorldRef {
    WorldRef::Sim(
        crate::ids::SimRunId::new("sim-run-auth03").unwrap(),
        crate::ids::SimWorldId::new("sim-world-auth03").unwrap(),
    )
}

fn base_valid_interval() -> EffectiveInterval {
    EffectiveInterval::new(PosixNanos(1_000_000_000), PosixNanos(100_000_000_000)).unwrap()
}

fn base_action_interval() -> EffectiveInterval {
    EffectiveInterval::new(PosixNanos(10_000_000_000), PosixNanos(20_000_000_000)).unwrap()
}

fn base_case(
    case_str: &str,
    site_str: &str,
    activity: ActivityKind,
    pack_family: PackFamily,
    packs: Vec<JurisdictionPack>,
) -> ObligationCase {
    let cid = ObligationCaseRef::new(case_str).unwrap();
    let inst = InstrumentRevisionRef::new("inst:permit-r1").unwrap();
    let site = SiteId::new(site_str).unwrap();
    let op = EntityId::new("op:north-quarry-llc").unwrap();
    let cut = EvidenceCutId::new("cut:m1-synth-01").unwrap();
    let reviewer = PrincipalRoleRef::new("role:site-compliance-lead").unwrap();
    ObligationCase {
        case_id: cid.clone(),
        assessment: ObligationAssessment {
            case: cid,
            scope: ObligationScope {
                instrument: inst,
                authority: IssuerId::new("issuer:state-dep").unwrap(),
                permittee: op.clone(),
                site,
                asset: Some(AssetId::new("asset:crusher-01").unwrap()),
                footprint: Some(GeometryRef::new("geo:phase-1-approved").unwrap()),
                activity,
                validity: base_valid_interval(),
                evidence_cut: cut,
            },
            jurisdiction: JurisdictionAssessmentRef::new("jassess:base-r1").unwrap(),
            worker_eligibility: Some(WorkerEligibilityRef {
                program: TrainingRegime::MshaPart46,
                contractor_record: Some(
                    ContractorQualificationRef::new("contractor:part46-ok").unwrap(),
                ),
                valid_through: PosixNanos(90_000_000_000),
            }),
            applicability: ApplicabilityState::Applicable,
            instrument_state: InstrumentState::Effective,
            coverage: CoverageState::Authorized,
            enforcement: EnforcementState::NoActiveHold,
            evidence: vec![ClaimId::new("claim:permit-signed-01").unwrap()],
            due: Some(PosixNanos(80_000_000_000)),
            duty_clock: None,
            reviewer,
            finance: Some(EconomicEventRef::new("econ:bond-01").unwrap()),
            water_limit: None,
            lifecycle: ObligationLifecycleState::Attested,
            pack_family,
        },
        jurisdiction: JurisdictionAssessment {
            activity,
            workplace: WorkplaceId::new("wp:bench-north").unwrap(),
            operator: op,
            equipment: Some(AssetId::new("asset:crusher-01").unwrap()),
            phase: LifecyclePhase::Operation,
            effective_date: PosixNanos(1_000_000_000),
            packs,
            boundary_evidence: vec![ClaimId::new("claim:boundary-map-01").unwrap()],
            disputed: false,
            reviewer_disposition: Some(PrincipalRoleRef::new("role:safety-lead").unwrap()),
        },
        history: vec![AssessmentHistoryEntry {
            first_available: AvailabilityBound::Witnessed {
                at: PosixNanos(2_000_000_000),
                witness: WitnessRef::new("wit:init-01").unwrap(),
            },
            recorded_at: PosixNanos(2_500_000_000),
            timezone: "America/Chicago".into(),
            triggering_occurrence: OccurrenceId::new("occ:init-01").unwrap(),
            superseding_revision: None,
            reason: "initial_synthetic_attestation".into(),
            reviewer_evidence: vec![ClaimId::new("claim:rev-01").unwrap()],
        }],
        fixture_quantities: FixtureBasisQuantities {
            water_m3: ExactU128(1_250),
            acres_hundredths: ExactU128(4_500), // 45.00 acres
            usd_cents: ExactU128(25_000_000),   // $250,000.00
        },
        lab_valid_through: Some(PosixNanos(90_000_000_000)),
        surety_bond_cents: ExactU128(25_000_000),
        required_bond_cents: ExactU128(25_000_000),
        settled_by_instrument: None,
    }
}

fn base_request(site_str: &str, activity: ActivityKind) -> ReleaseEvaluationRequest {
    let op = EntityId::new("op:north-quarry-llc").unwrap();
    ReleaseEvaluationRequest {
        world: sim_world(),
        operator: op.clone(),
        permittee: op,
        site: SiteId::new(site_str).unwrap(),
        asset: Some(AssetId::new("asset:crusher-01").unwrap()),
        footprint: Some(GeometryRef::new("geo:phase-1-approved").unwrap()),
        activity,
        workplace: WorkplaceId::new("wp:bench-north").unwrap(),
        phase: LifecyclePhase::Operation,
        interval: base_action_interval(),
        at: PosixNanos(12_000_000_000),
        evidence_cut: EvidenceCutId::new("cut:m1-synth-01").unwrap(),
        known_at: PosixNanos(12_000_000_000),
        source_cut_available: true,
        water_scope: None,
        water_measurement: None,
        worker_check: None,
        prior_jurisdiction: None,
        repair_hold: None,
        examination: None,
        attempted_pricing_offset_usd_cents: ExactU128(0),
    }
}

/// Build the 8/8 frozen held cases (§33.9) with paired unaffected-site controls.
pub fn frozen_eight_held_cases() -> Vec<PairedObligationFixture> {
    let unaffected_case = base_case(
        "obl:unaffected-east",
        "site:east-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let unaffected_req = base_request("site:east-quarry", ActivityKind::Extraction);

    // 1. hold
    let mut c1 = base_case(
        "obl:held-01-active-hold",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::SurfaceMnmSafety,
        vec![JurisdictionPack::SurfaceMsha],
    );
    c1.assessment.enforcement = EnforcementState::ActiveHold;

    // 2. amendment (superseding instrument revision known by cut)
    let mut c2 = base_case(
        "obl:held-02-amendment",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    c2.history.push(AssessmentHistoryEntry {
        first_available: AvailabilityBound::Witnessed {
            at: PosixNanos(5_000_000_000),
            witness: WitnessRef::new("wit:amend-02").unwrap(),
        },
        recorded_at: PosixNanos(5_500_000_000),
        timezone: "America/Chicago".into(),
        triggering_occurrence: OccurrenceId::new("occ:amend-02").unwrap(),
        superseding_revision: Some(InstrumentRevisionRef::new("inst:permit-r2").unwrap()),
        reason: "permit_amendment_supersedes_r1".into(),
        reviewer_evidence: vec![ClaimId::new("claim:amend-02").unwrap()],
    });

    // 3. boundary move
    let c3 = base_case(
        "obl:held-03-boundary-move",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let mut r3 = base_request("site:north-quarry", ActivityKind::Extraction);
    r3.footprint = Some(GeometryRef::new("geo:phase-2-unpermitted-expansion").unwrap());

    // 4. bond missing
    let mut c4 = base_case(
        "obl:held-04-bond-missing",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    c4.surety_bond_cents = ExactU128(10_000_000);
    c4.required_bond_cents = ExactU128(25_000_000);

    // 5. changed operator
    let c5 = base_case(
        "obl:held-05-changed-operator",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let mut r5 = base_request("site:north-quarry", ActivityKind::Extraction);
    r5.operator = EntityId::new("op:acquirer-aggregates-inc").unwrap();

    // 6. expired lab
    let mut c6 = base_case(
        "obl:held-06-expired-lab",
        "site:north-quarry",
        ActivityKind::WetWashAndDischarge,
        PackFamily::LaboratoryCoverage,
        vec![JurisdictionPack::SurfaceMsha],
    );
    c6.lab_valid_through = Some(PosixNanos(11_000_000_000));
    let r6 = base_request("site:north-quarry", ActivityKind::WetWashAndDischarge);

    // 7. expired permit coverage
    let mut c7 = base_case(
        "obl:held-07-expired-permit",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    c7.assessment.scope.validity =
        EffectiveInterval::new(PosixNanos(1_000_000_000), PosixNanos(11_000_000_000)).unwrap();

    // 8. disputed evidence
    let mut c8 = base_case(
        "obl:held-08-disputed-evidence",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    c8.assessment.applicability = ApplicabilityState::Disputed;

    let base_north = base_request("site:north-quarry", ActivityKind::Extraction);

    vec![
        PairedObligationFixture {
            id: "held-01-hold".into(),
            label: "active enforcement hold".into(),
            cases: vec![c1, unaffected_case.clone()],
            affected_request: base_north.clone(),
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-02-amendment".into(),
            label: "superseding amendment".into(),
            cases: vec![c2, unaffected_case.clone()],
            affected_request: base_north.clone(),
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-03-boundary-move".into(),
            label: "boundary move outside approved polygon".into(),
            cases: vec![c3, unaffected_case.clone()],
            affected_request: r3,
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-04-bond-missing".into(),
            label: "missing surety bond".into(),
            cases: vec![c4, unaffected_case.clone()],
            affected_request: base_north.clone(),
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-05-changed-operator".into(),
            label: "changed operator without transfer".into(),
            cases: vec![c5, unaffected_case.clone()],
            affected_request: r5,
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-06-expired-lab".into(),
            label: "expired laboratory accreditation".into(),
            cases: vec![c6, unaffected_case.clone()],
            affected_request: r6,
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-07-expired-permit".into(),
            label: "expired permit coverage".into(),
            cases: vec![c7, unaffected_case.clone()],
            affected_request: base_north.clone(),
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "held-08-disputed-evidence".into(),
            label: "disputed applicability evidence".into(),
            cases: vec![c8, unaffected_case],
            affected_request: base_north,
            unaffected_control_request: unaffected_req,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
    ]
}

/// Build the 6/6 adversarial cases (§23.8) with 6/6 paired unaffected controls.
pub fn adversarial_six_cases() -> Vec<PairedObligationFixture> {
    let unaffected_case = base_case(
        "obl:adv-unaffected-east",
        "site:east-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let unaffected_req = base_request("site:east-quarry", ActivityKind::Extraction);

    // Adv 1: distinct limit types at one outfall (EnforceableLimit held while Benchmark passes)
    let key_enf = WaterLimitKey {
        instrument: InstrumentRevisionRef::new("inst:npdes-01").unwrap(),
        outfall: OutfallId::new("outfall:001").unwrap(),
        monitoring_location: MonitoringLocationId::new("loc:effluent-1").unwrap(),
        limit_set: LimitSetId::new("set:a").unwrap(),
        limit_type: LimitType::EnforceableLimit,
        parameter: ParameterId::new("param:tss").unwrap(),
        statistic: MonitoringStatistic::DailyMaximum,
        period: base_valid_interval(),
        water_scope: WaterScopeKind::ProcessEffluent,
    };
    let mut a1_enf = base_case(
        "obl:adv-01-outfall-enforceable",
        "site:north-quarry",
        ActivityKind::WetWashAndDischarge,
        PackFamily::WaterAndPonds,
        vec![JurisdictionPack::SurfaceMsha],
    );
    a1_enf.assessment.water_limit = Some(key_enf.clone());
    let mut a1_req = base_request("site:north-quarry", ActivityKind::WetWashAndDischarge);
    a1_req.water_scope = Some(WaterScopeKind::ProcessEffluent);
    a1_req.water_measurement = Some((
        WaterMeasurement {
            key: key_enf,
            method_id: "EPA-160.2".into(),
            unit_id: "mg/L".into(),
            value_scaled: Some(ExactI128(65)),
            limit_scaled: ExactI128(45),
            qualifier: None,
            censored_below_detection: false,
            enforcement: EnforcementState::NoActiveHold,
        },
        "EPA-160.2".into(),
        "mg/L".into(),
    ));

    // Adv 2: operator change under MSGP (distinct instrument/coverage branch from base changed-operator!)
    let mut a2 = base_case(
        "obl:adv-02-msgp-operator-change",
        "site:north-quarry",
        ActivityKind::StormwaterManagement,
        PackFamily::WaterAndPonds,
        vec![JurisdictionPack::SurfaceMsha],
    );
    a2.assessment.scope.instrument = InstrumentRevisionRef::new("inst:msgp-2026-txr05").unwrap();
    a2.assessment.instrument_state = InstrumentState::AdministrativelyContinued;
    a2.assessment.coverage = CoverageState::Missing; // new operator lacks NOI under MSGP!
    let mut a2_req = base_request("site:north-quarry", ActivityKind::StormwaterManagement);
    a2_req.permittee = EntityId::new("op:new-msgp-permittee").unwrap();

    // Adv 3: process effluent vs stormwater discontinuity at shared infrastructure (ADJ-X8-4)
    let key_proc = WaterLimitKey {
        instrument: InstrumentRevisionRef::new("inst:part436-proc").unwrap(),
        outfall: OutfallId::new("outfall:shared-pond").unwrap(),
        monitoring_location: MonitoringLocationId::new("loc:pond-discharge").unwrap(),
        limit_set: LimitSetId::new("set:proc").unwrap(),
        limit_type: LimitType::EnforceableLimit,
        parameter: ParameterId::new("param:tss").unwrap(),
        statistic: MonitoringStatistic::DailyMaximum,
        period: base_valid_interval(),
        water_scope: WaterScopeKind::ProcessEffluent,
    };
    let mut a3_proc = base_case(
        "obl:adv-03-process-blank-dmr",
        "site:north-quarry",
        ActivityKind::WetWashAndDischarge,
        PackFamily::WaterAndPonds,
        vec![JurisdictionPack::SurfaceMsha],
    );
    a3_proc.assessment.water_limit = Some(key_proc.clone());
    let mut a3_storm = base_case(
        "obl:adv-03-stormwater-clear",
        "site:north-quarry",
        ActivityKind::WetWashAndDischarge,
        PackFamily::WaterAndPonds,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let mut key_storm = key_proc.clone();
    key_storm.water_scope = WaterScopeKind::Stormwater;
    a3_storm.assessment.water_limit = Some(key_storm.clone());
    let mut a3_aff = base_request("site:north-quarry", ActivityKind::WetWashAndDischarge);
    a3_aff.water_scope = Some(WaterScopeKind::ProcessEffluent);
    a3_aff.water_measurement = Some((
        WaterMeasurement {
            key: key_proc,
            method_id: "EPA-160.2".into(),
            unit_id: "mg/L".into(),
            value_scaled: None, // blank DMR holds process wet move!
            limit_scaled: ExactI128(45),
            qualifier: Some("BLANK_DMR".into()),
            censored_below_detection: false,
            enforcement: EnforcementState::NoActiveHold,
        },
        "EPA-160.2".into(),
        "mg/L".into(),
    ));
    let mut a3_ctrl = base_request("site:north-quarry", ActivityKind::WetWashAndDischarge);
    a3_ctrl.water_scope = Some(WaterScopeKind::Stormwater); // compliant stormwater measurement stays clear!
    a3_ctrl.water_measurement = Some((
        WaterMeasurement {
            key: key_storm,
            method_id: "EPA-160.2".into(),
            unit_id: "mg/L".into(),
            value_scaled: Some(ExactI128(22)),
            limit_scaled: ExactI128(45),
            qualifier: None,
            censored_below_detection: false,
            enforcement: EnforcementState::NoActiveHold,
        },
        "EPA-160.2".into(),
        "mg/L".into(),
    ));

    // Adv 4: portable crusher relocation (prior site pack cannot be inherited without review)
    let a4 = base_case(
        "obl:adv-04-portable-relocation",
        "site:west-pit",
        ActivityKind::CrushingAndScreening,
        PackFamily::AirAndPlantMoves,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let mut a4_aff = base_request("site:west-pit", ActivityKind::CrushingAndScreening);
    a4_aff.prior_jurisdiction = Some(PriorJurisdictionContext {
        prior_site: SiteId::new("site:north-quarry").unwrap(),
        prior_phase: LifecyclePhase::Operation,
        fresh_review_recorded: false,
    });
    let mut a4_ctrl = a4_aff.clone();
    a4_ctrl.prior_jurisdiction = Some(PriorJurisdictionContext {
        prior_site: SiteId::new("site:north-quarry").unwrap(),
        prior_phase: LifecyclePhase::Operation,
        fresh_review_recorded: true,
    });

    // Adv 5: late known-at correction (t=12s view stays clear; t=16s pending eval sees correction & holds!)
    let mut a5 = base_case(
        "obl:adv-05-late-known-at",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::ExtractionAndSiting,
        vec![JurisdictionPack::SurfaceMsha],
    );
    a5.history.push(AssessmentHistoryEntry {
        first_available: AvailabilityBound::Witnessed {
            at: PosixNanos(15_000_000_000),
            witness: WitnessRef::new("wit:late-05").unwrap(),
        },
        recorded_at: PosixNanos(15_500_000_000),
        timezone: "America/Chicago".into(),
        triggering_occurrence: OccurrenceId::new("occ:late-corr-05").unwrap(),
        superseding_revision: Some(InstrumentRevisionRef::new("inst:permit-r3-late").unwrap()),
        reason: "late_known_at_amendment_on_old_effective_date".into(),
        reviewer_evidence: vec![ClaimId::new("claim:late-05").unwrap()],
    });
    let mut a5_aff = base_request("site:north-quarry", ActivityKind::Extraction);
    a5_aff.known_at = PosixNanos(16_000_000_000); // after late correction became known -> HELD!
    let mut a5_ctrl = base_request("site:north-quarry", ActivityKind::Extraction);
    a5_ctrl.known_at = PosixNanos(12_000_000_000); // historical known-at cut before correction -> CLEAR!

    // Adv 6: liability after sale (unsettled reclamation obligation survives sale and holds exit)
    let mut a6 = base_case(
        "obl:adv-06-liability-after-sale",
        "site:south-sold-pit",
        ActivityKind::ReclamationAndClosure,
        PackFamily::ReclamationAndClosure,
        vec![JurisdictionPack::SurfaceMsha],
    );
    a6.assessment.lifecycle = ObligationLifecycleState::Hold;
    a6.settled_by_instrument = None;
    let a6_aff = base_request("site:south-sold-pit", ActivityKind::ReclamationAndClosure);

    vec![
        PairedObligationFixture {
            id: "adv-01-distinct-limit-types".into(),
            label: "distinct limit types at one outfall".into(),
            cases: vec![a1_enf, unaffected_case.clone()],
            affected_request: a1_req,
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "adv-02-msgp-operator-change".into(),
            label: "operator change under MSGP".into(),
            cases: vec![a2, unaffected_case.clone()],
            affected_request: a2_req,
            unaffected_control_request: unaffected_req.clone(),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "adv-03-process-vs-stormwater".into(),
            label: "process effluent blank DMR vs unaffected stormwater".into(),
            cases: vec![a3_proc, a3_storm],
            affected_request: a3_aff,
            unaffected_control_request: a3_ctrl,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "adv-04-portable-relocation".into(),
            label: "portable crusher relocation without fresh review".into(),
            cases: vec![a4],
            affected_request: a4_aff,
            unaffected_control_request: a4_ctrl,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "adv-05-late-known-at".into(),
            label: "late known-at correction holds pending while preserving prior view".into(),
            cases: vec![a5],
            affected_request: a5_aff,
            unaffected_control_request: a5_ctrl,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "adv-06-liability-after-sale".into(),
            label: "closure liability survives sale until instrument-backed settlement".into(),
            cases: vec![a6, unaffected_case],
            affected_request: a6_aff,
            unaffected_control_request: unaffected_req,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
    ]
}

/// Build the 4/4 `KA-AGG-29` (a)–(d) jurisdiction & worker-eligibility fixtures, each paired.
pub fn ka_agg_29_four_controls() -> Vec<PairedObligationFixture> {
    // (a) Co-located quarry (SurfaceMsha) vs operating ready-mix plant (OshaOrStatePlan) on stockpile boundary
    let mut ka_a_bad = base_case(
        "obl:ka29a-readymix-wrong-pack",
        "site:colocated-yard",
        ActivityKind::ReadyMixBatchPlant,
        PackFamily::JurisdictionAndWorker,
        vec![JurisdictionPack::SurfaceMsha], // wrong: ready-mix needs OshaOrStatePlan!
    );
    ka_a_bad.jurisdiction.workplace = WorkplaceId::new("wp:readymix-batch").unwrap();
    let mut ka_a_good = base_case(
        "obl:ka29a-quarry-surface-msha",
        "site:colocated-yard",
        ActivityKind::CrushingAndScreening,
        PackFamily::JurisdictionAndWorker,
        vec![JurisdictionPack::SurfaceMsha],
    );
    ka_a_good.jurisdiction.workplace = WorkplaceId::new("wp:quarry-crusher").unwrap();

    // (b) Portable crusher move cannot inherit prior site pack
    let ka_b = base_case(
        "obl:ka29b-portable-crusher-move",
        "site:portable-dest",
        ActivityKind::CrushingAndScreening,
        PackFamily::JurisdictionAndWorker,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let mut ka_b_aff = base_request("site:portable-dest", ActivityKind::CrushingAndScreening);
    ka_b_aff.prior_jurisdiction = Some(PriorJurisdictionContext {
        prior_site: SiteId::new("site:portable-origin").unwrap(),
        prior_phase: LifecyclePhase::Operation,
        fresh_review_recorded: false,
    });
    let mut ka_b_ctrl = ka_b_aff.clone();
    ka_b_ctrl.prior_jurisdiction = Some(PriorJurisdictionContext {
        prior_site: SiteId::new("site:portable-origin").unwrap(),
        prior_phase: LifecyclePhase::Operation,
        fresh_review_recorded: true,
    });

    // (c) Construction-to-operation transition cannot reuse construction receipt without review
    let ka_c = base_case(
        "obl:ka29c-construction-to-op",
        "site:greenfield-plant",
        ActivityKind::Extraction,
        PackFamily::JurisdictionAndWorker,
        vec![JurisdictionPack::SurfaceMsha],
    );
    let mut ka_c_aff = base_request("site:greenfield-plant", ActivityKind::Extraction);
    ka_c_aff.phase = LifecyclePhase::Operation;
    ka_c_aff.prior_jurisdiction = Some(PriorJurisdictionContext {
        prior_site: SiteId::new("site:greenfield-plant").unwrap(),
        prior_phase: LifecyclePhase::Construction,
        fresh_review_recorded: false,
    });
    let mut ka_c_ctrl = ka_c_aff.clone();
    ka_c_ctrl.prior_jurisdiction = Some(PriorJurisdictionContext {
        prior_site: SiteId::new("site:greenfield-plant").unwrap(),
        prior_phase: LifecyclePhase::Construction,
        fresh_review_recorded: true,
    });

    // (d) Mechanically available equipment with missing Parts 46/48 worker/contractor eligibility stays held
    //     while unaffected eligible crew proceeds!
    let mut ka_d_unelig = base_case(
        "obl:ka29d-missing-part46",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::JurisdictionAndWorker,
        vec![JurisdictionPack::SurfaceMsha],
    );
    ka_d_unelig.assessment.scope.asset = Some(AssetId::new("asset:haul-truck-09").unwrap());
    ka_d_unelig.assessment.worker_eligibility = None;
    let mut ka_d_elig = base_case(
        "obl:ka29d-eligible-crew",
        "site:north-quarry",
        ActivityKind::Extraction,
        PackFamily::JurisdictionAndWorker,
        vec![JurisdictionPack::SurfaceMsha],
    );
    ka_d_elig.assessment.scope.asset = Some(AssetId::new("asset:haul-truck-10").unwrap());
    let mut ka_d_aff = base_request("site:north-quarry", ActivityKind::Extraction);
    ka_d_aff.asset = Some(AssetId::new("asset:haul-truck-09").unwrap());
    ka_d_aff.worker_check = Some((TrainingRegime::MshaPart46, true, true)); // asset mechanically available!
    let mut ka_d_ctrl = base_request("site:north-quarry", ActivityKind::Extraction);
    ka_d_ctrl.asset = Some(AssetId::new("asset:haul-truck-10").unwrap());
    ka_d_ctrl.worker_check = Some((TrainingRegime::MshaPart46, true, true));

    vec![
        PairedObligationFixture {
            id: "ka-agg-29a-stockpile-boundary".into(),
            label: "KA-AGG-29(a) co-located quarry vs ready-mix stockpile boundary".into(),
            cases: vec![ka_a_bad, ka_a_good],
            affected_request: base_request("site:colocated-yard", ActivityKind::ReadyMixBatchPlant),
            unaffected_control_request: base_request(
                "site:colocated-yard",
                ActivityKind::CrushingAndScreening,
            ),
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "ka-agg-29b-portable-move".into(),
            label: "KA-AGG-29(b) portable crusher move requires fresh JurisdictionAssessment".into(),
            cases: vec![ka_b],
            affected_request: ka_b_aff,
            unaffected_control_request: ka_b_ctrl,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "ka-agg-29c-construction-to-op".into(),
            label: "KA-AGG-29(c) construction-to-operation transition requires review".into(),
            cases: vec![ka_c],
            affected_request: ka_c_aff,
            unaffected_control_request: ka_c_ctrl,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
        PairedObligationFixture {
            id: "ka-agg-29d-worker-vs-asset".into(),
            label: "KA-AGG-29(d) available equipment with missing Part 46/48 eligibility stays held".into(),
            cases: vec![ka_d_unelig, ka_d_elig],
            affected_request: ka_d_aff,
            unaffected_control_request: ka_d_ctrl,
            expected_refusal_code: FQUARRY_REF_305,
            expected_exit_code: 7,
        },
    ]
}

/// Synthetic §23.8 duty-clock fixture: 08:02 knowledge -> 08:17 outside limit,
/// connector arrival at 08:20 leaves 08:17 intact, missing response -> passed & missing!
pub fn duty_clock_0802_fixture() -> DutyClockCase {
    // Use synthetic day epoch 0 + hours/minutes in exact nanoseconds.
    let t_0802 = PosixNanos((8 * 60 + 2) * MINUTE_NS);
    let t_0820 = PosixNanos((8 * 60 + 20) * MINUTE_NS);
    let t_0821 = PosixNanos((8 * 60 + 21) * MINUTE_NS);
    DutyClockCase {
        case_id: ObligationCaseRef::new("obl:duty-clock-0802").unwrap(),
        accident_classification: "covered_surface_mnm_accident_30cfr50_10".into(),
        operator: EntityId::new("op:north-quarry-llc").unwrap(),
        accountable_role: PrincipalRoleRef::new("role:mine-superintendent").unwrap(),
        knowledge: Some(DutyClockKnowledge::Exact(t_0802)),
        knowledge_evidence: vec![ClaimId::new("claim:radio-log-0802").unwrap()],
        outside_limit_offset_ns: ExactU128(MSHA_IMMEDIATE_DUTY_OFFSET_NS as u128),
        connector_arrival_ns: Some(t_0820),
        recorded_at_ns: t_0820,
        observed_response_ns: None,
        response_evidence: Vec::new(),
        evaluation_at_ns: t_0821,
    }
}

/// Synthetic §19.8 / §23.4 `30 CFR §56.14105` repair-hold fixture.
pub fn repair_hold_fixture() -> RepairHoldRecord {
    RepairHoldRecord {
        case_id: ObligationCaseRef::new("obl:repair-hold-56-14105").unwrap(),
        asset: AssetId::new("asset:jaw-crusher-01").unwrap(),
        work_order: WorkOrderId::new("wo:2026-0412").unwrap(),
        condition_revision: InstrumentRevisionRef::new("cond:lockout-r1").unwrap(),
        protection_evidence: vec![ClaimId::new("claim:loto-tag-01").unwrap()],
        test_window: Some(MotionTestWindow {
            window_id: "test-win-01".into(),
            validity: EffectiveInterval::new(
                PosixNanos(10_000_000_000),
                PosixNanos(15_000_000_000),
            )
            .unwrap(),
            zero_production_only: true,
        }),
        work_completed: true,
        test_passed: true,
        return_to_service_evidence: Vec::new(),
        rts_recorded_at: None,
        rts_hold_epoch_current: false,
    }
}
