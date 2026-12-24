//! Checked mass claims: compatible scope, resolved counted activity, evidence
//! ceilings, and absence without invented zeroes (BD-006, plan §8).
//!
//! Source records, recipe admission, visibility grants and the expected manifest
//! digests come from the caller's evidence/authority boundary. This pure module
//! checks their content and consistency; it does not authenticate those inputs.
//! Decision claims admit one resolved, scoped uncertainty root. Finite joint
//! support calculations never establish coverage outside the declared worlds.

pub mod authority;
pub mod bounds;
pub mod card_lint;
pub mod category;
pub mod decision_card;
pub mod economic;
pub mod evaluation;
pub mod evidence_value;
pub mod identity;
pub mod obligation;
pub mod population;
pub mod range_audit;
pub mod support;
pub mod uncertainty;

pub use crate::ids::{ClusterId, GeoArtifactId, WorldRef};
pub use bounds::*;
pub use card_lint::*;
pub use category::*;
pub use decision_card::*;
pub use economic::{
    AccountCode, CarrierRelationship, ControlTransferPoint, CustodyTransferEventRef, EconomicEvent,
    EconomicEventError, EconomicEventLeg, EconomicEventRef, EconomicLegAmount, EconomicLegKind,
    FreightLegClass, FreightRole, LotRef, PolicyRef, PostingMode, PostingSide, SourceEventRef,
    TransferTitleCutoff,
};
pub use evaluation::*;
pub use evidence_value::*;
pub use identity::*;
pub use population::*;
pub use support::*;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use crate::ids::{
    ClaimId, CountedFlowId, EvidenceCutId, IdError, MethodEditionId, RevisionId, SupportId, UnitId,
};
use crate::money::{ExactRatio, MoneyError};
use crate::refusal::RefusalCode;
use crate::time::{EvidenceCut, HalfOpenInterval, TimeError};
use crate::units::{Qty, QtyBasis, UnitsError};

pub const FQUARRY_REF_101: &str = RefusalCode::Ref101.as_str();
pub const FQUARRY_REF_201: &str = RefusalCode::Ref201.as_str();
pub const FQUARRY_REF_203: &str = RefusalCode::Ref203.as_str();
pub const FQUARRY_REF_234: &str = RefusalCode::Ref234.as_str();
pub const FQUARRY_REF_307: &str = RefusalCode::Ref307.as_str();

macro_rules! contract_ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(ClaimId);
        impl $name {
            pub fn new(value: &str) -> Result<Self, IdError> {
                ClaimId::new(value).map(Self).map_err(|mut error| {
                    error.id_type = stringify!($name);
                    error
                })
            }
            pub fn as_str(&self) -> &str { self.0.as_str() }
        }
    )+};
}
contract_ids!(
    MeasurandId,
    ObservationOperatorId,
    RuleEditionId,
    ComparisonSpecId,
    CountedActivityId,
    SourceRecordId,
    RestrictionId,
    DerivationRecipeId,
    CategoryListId,
    CategoryId
);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MeasurandFamily {
    World { operator: ObservationOperatorId },
    Contract { rule: RuleEditionId },
    Counterfactual { comparator: ComparisonSpecId },
}

/// Classes are not a universal ordering of evidential strength. A model and a
/// transferred observation, for example, cannot promote one another by rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceClass {
    Measured,
    Derived,
    ModelledCalibrated,
    ModelledUncalibrated,
    Transferred,
    Elicited,
    Assumed,
    Assertion,
}

impl EvidenceClass {
    fn combine_material(self, other: Self) -> Self {
        match (self, other) {
            (Self::Measured | Self::Derived, Self::Measured | Self::Derived) => Self::Derived,
            (a, b) if a == b => a,
            _ => Self::Assertion,
        }
    }
    fn derived_under(self, ceiling: Self) -> Self {
        let derived = if self == Self::Measured {
            Self::Derived
        } else {
            self
        };
        match ceiling {
            Self::Measured | Self::Derived => derived,
            class if class == derived => derived,
            _ => Self::Assertion,
        }
    }
}

/// Whether a model's errors were measured on outcomes it had not seen (§8.4). It stands beside the evidence
/// class and never raises it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CalibrationStatus {
    /// `record` holds the measured errors.
    Calibrated { record: SourceRecordId },
    /// Judged only on history that was put together after its outcomes were known.
    HindcastOnly,
    /// No observation can measure the errors.
    NotCalibratable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KnowledgeState {
    Known,
    Estimated,
    Unknown,
    NotObservable,
    Conflicted,
    Stale,
    Redacted,
    NotApplicable,
    Indeterminate,
}

/// Numeric constructors cannot label a missing representation Known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueState {
    Known,
    Estimated,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimScope {
    pub world: WorldRef,
    pub measurand: MeasurandId,
    pub family: MeasurandFamily,
    pub method_edition: MethodEditionId,
    pub support: SupportId,
    pub cut: EvidenceCutId,
    pub counted_flow: CountedFlowId,
    pub basis: QtyBasis,
}

impl ClaimScope {
    fn require_same(&self, other: &Self) -> Result<(), ClaimError> {
        if self.basis != other.basis {
            return Err(UnitsError::IncompatibleBasis("claim quantity bases differ").into());
        }
        if self != other {
            return Err(ClaimError::IncompatibleScope);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEvidence {
    pub record: SourceRecordId,
    pub class: EvidenceClass,
    pub restrictions: BTreeSet<RestrictionId>,
    /// Absent where no model is involved or nobody has stated it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibration: Option<CalibrationStatus>,
}

impl SourceEvidence {
    /// `ModelledCalibrated` needs the record of its measured errors, and `ModelledUncalibrated` cannot have one.
    pub fn check_calibration(&self) -> Result<(), ClaimError> {
        let measured = matches!(self.calibration, Some(CalibrationStatus::Calibrated { .. }));
        match self.class {
            EvidenceClass::ModelledCalibrated if !measured => Err(ClaimError::InvalidWitness(
                "a calibrated model needs the record of its measured errors",
            )),
            EvidenceClass::ModelledUncalibrated if measured => Err(ClaimError::InvalidWitness(
                "an uncalibrated model cannot name a calibration record",
            )),
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PopulationGrain {
    CustodyEvent,
    Lot,
    PublisherReportingUnit,
}

/// The activity is the resolved business identity, never a site or permit label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountedMember {
    pub activity: CountedActivityId,
    pub revision: RevisionId,
    pub supersedes: Option<RevisionId>,
}

/// Resolve these bytes against the digest selected by the evidence reader at the
/// claim cut. A self-computed digest alone does not establish real-world identity.
/// Two names that may be one activity stay two members here, and the open question goes to
/// `aggregate_with_aliases` as an `ActivityAlias`, which bounds the total.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopulationManifest {
    pub scope: ClaimScope,
    pub grain: PopulationGrain,
    pub members: Vec<CountedMember>,
}

impl PopulationManifest {
    fn canonicalized(&self) -> Result<Self, ClaimError> {
        if self.members.is_empty() {
            return Err(ClaimError::EmptyPopulation);
        }
        let mut manifest = self.clone();
        manifest.members.sort_by(|a, b| a.activity.cmp(&b.activity));
        if manifest
            .members
            .windows(2)
            .any(|pair| pair[0].activity == pair[1].activity)
        {
            return Err(ClaimError::DuplicateActivity);
        }
        if manifest
            .members
            .iter()
            .any(|member| member.supersedes.as_ref() == Some(&member.revision))
        {
            return Err(ClaimError::InvalidWitness(
                "a revision cannot supersede itself",
            ));
        }
        Ok(manifest)
    }

    pub fn digest(&self) -> Result<WireDigest, ClaimError> {
        digest("fquarry.counted-population.v1", &self.canonicalized()?)
    }

    pub fn resolve(self, expected: &WireDigest) -> Result<ResolvedPopulation, ClaimError> {
        let manifest = self.canonicalized()?;
        let actual = digest("fquarry.counted-population.v1", &manifest)?;
        if &actual != expected {
            return Err(ClaimError::InvalidWitness("population digest mismatch"));
        }
        Ok(ResolvedPopulation {
            manifest,
            members_digest: actual,
        })
    }
}

/// No unchecked deserialization path produces a resolved population.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResolvedPopulation {
    manifest: PopulationManifest,
    members_digest: WireDigest,
}
impl ResolvedPopulation {
    pub fn members(&self) -> &[CountedMember] {
        &self.manifest.members
    }
    pub fn members_digest(&self) -> &WireDigest {
        &self.members_digest
    }
}

/// Resolved coverage and effort are data, not a caller-supplied `verified` flag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchRecord {
    pub scope: ClaimScope,
    pub coverage_record: SourceRecordId,
    pub effort_record: SourceRecordId,
    pub effort: ExactRatio,
    pub effort_unit: UnitId,
    pub sensitivity: ExactRatio,
    pub valid: HalfOpenInterval,
}
impl SearchRecord {
    fn validate(&self) -> Result<(), ClaimError> {
        if self.effort <= ExactRatio::from_integer(0) {
            return Err(ClaimError::InvalidWitness("search effort must be positive"));
        }
        if self.sensitivity <= ExactRatio::from_integer(0)
            || self.sensitivity > ExactRatio::from_integer(1)
        {
            return Err(ClaimError::InvalidWitness("sensitivity must be in (0, 1]"));
        }
        Ok(())
    }
    pub fn digest(&self) -> Result<WireDigest, ClaimError> {
        self.validate()?;
        digest("fquarry.sensitive-search.v1", self)
    }
    pub fn resolve(self, expected: &WireDigest) -> Result<ResolvedSearch, ClaimError> {
        let actual = self.digest()?;
        if &actual != expected {
            return Err(ClaimError::InvalidWitness("search digest mismatch"));
        }
        Ok(ResolvedSearch {
            record: self,
            digest: actual,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResolvedSearch {
    record: SearchRecord,
    digest: WireDigest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbsenceClass {
    A0,
    A1,
    A2,
    A3,
    A4,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum AbsenceEvidence {
    Uninformative(AbsenceClass),
    SensitiveSearch(Box<ResolvedSearch>),
    BelowThreshold {
        lower: Qty,
        upper: Qty,
        threshold: SourceRecordId,
    },
}

/// No exact numeric representation is available for an absence record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AbsenceRecord {
    scope: ClaimScope,
    evidence: AbsenceEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum AbsenceTreatment {
    NoLikelihood {
        effective_class: AbsenceClass,
    },
    ConditionalNegative {
        effort: ExactRatio,
        effort_unit: UnitId,
        sensitivity: ExactRatio,
        valid: HalfOpenInterval,
    },
    /// Native basis; the reporting threshold is excluded: [lower, upper).
    CensoredInterval {
        lower: Qty,
        upper: Qty,
        threshold: SourceRecordId,
    },
}

impl AbsenceRecord {
    pub fn uninformative(scope: ClaimScope, class: AbsenceClass) -> Result<Self, ClaimError> {
        if !matches!(
            class,
            AbsenceClass::A0 | AbsenceClass::A1 | AbsenceClass::A4
        ) {
            return Err(ClaimError::InvalidWitness(
                "A2 and A3 require resolved search or threshold evidence",
            ));
        }
        Ok(Self {
            scope,
            evidence: AbsenceEvidence::Uninformative(class),
        })
    }
    pub fn sensitive_nondetection(
        scope: ClaimScope,
        search: ResolvedSearch,
    ) -> Result<Self, ClaimError> {
        scope.require_same(&search.record.scope)?;
        Ok(Self {
            scope,
            evidence: AbsenceEvidence::SensitiveSearch(Box::new(search)),
        })
    }
    pub fn below_threshold(
        scope: ClaimScope,
        lower: Qty,
        upper: Qty,
        threshold: SourceRecordId,
    ) -> Result<Self, ClaimError> {
        if lower.basis() != scope.basis || upper.basis() != scope.basis {
            return Err(UnitsError::IncompatibleBasis(
                "censored interval must keep the native basis",
            )
            .into());
        }
        if lower.amount() < ExactRatio::from_integer(0) || lower.amount() >= upper.amount() {
            return Err(ClaimError::InvalidWitness(
                "censored mass interval requires 0 <= lower < upper",
            ));
        }
        Ok(Self {
            scope,
            evidence: AbsenceEvidence::BelowThreshold {
                lower,
                upper,
                threshold,
            },
        })
    }
    pub fn class(&self) -> AbsenceClass {
        match self.evidence {
            AbsenceEvidence::Uninformative(class) => class,
            AbsenceEvidence::SensitiveSearch(_) => AbsenceClass::A2,
            AbsenceEvidence::BelowThreshold { .. } => AbsenceClass::A3,
        }
    }
    pub fn treatment_at(&self, at: PosixNanos) -> AbsenceTreatment {
        match &self.evidence {
            AbsenceEvidence::Uninformative(class) => AbsenceTreatment::NoLikelihood {
                effective_class: *class,
            },
            AbsenceEvidence::SensitiveSearch(search) if search.record.valid.contains(at) => {
                AbsenceTreatment::ConditionalNegative {
                    effort: search.record.effort,
                    effort_unit: search.record.effort_unit.clone(),
                    sensitivity: search.record.sensitivity,
                    valid: search.record.valid,
                }
            }
            AbsenceEvidence::SensitiveSearch(_) => AbsenceTreatment::NoLikelihood {
                effective_class: AbsenceClass::A1,
            },
            AbsenceEvidence::BelowThreshold {
                lower,
                upper,
                threshold,
            } => AbsenceTreatment::CensoredInterval {
                lower: *lower,
                upper: *upper,
                threshold: threshold.clone(),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum MissingValue {
    Unknown,
    NotObservable,
    Conflicted,
    Stale,
    Suppressed,
    NotApplicable,
    Indeterminate,
    Absence(Box<AbsenceRecord>),
}
impl MissingValue {
    pub fn absence(record: AbsenceRecord) -> Self {
        Self::Absence(Box::new(record))
    }
    fn state(&self, at: Option<PosixNanos>) -> KnowledgeState {
        match self {
            Self::Unknown => KnowledgeState::Unknown,
            Self::NotObservable => KnowledgeState::NotObservable,
            Self::Conflicted => KnowledgeState::Conflicted,
            Self::Stale => KnowledgeState::Stale,
            Self::Suppressed => KnowledgeState::Redacted,
            Self::NotApplicable => KnowledgeState::NotApplicable,
            Self::Indeterminate => KnowledgeState::Indeterminate,
            Self::Absence(record)
                if matches!(record.class(), AbsenceClass::A0 | AbsenceClass::A1) =>
            {
                KnowledgeState::NotObservable
            }
            Self::Absence(record) => match at.map(|instant| record.treatment_at(instant)) {
                Some(AbsenceTreatment::NoLikelihood {
                    effective_class: AbsenceClass::A0 | AbsenceClass::A1,
                }) => KnowledgeState::NotObservable,
                _ if record.class() == AbsenceClass::A3 => KnowledgeState::Estimated,
                _ => KnowledgeState::Unknown,
            },
        }
    }
    fn numeric_error(&self) -> ClaimError {
        match self {
            Self::Conflicted | Self::Stale => ClaimError::ConflictOrStale,
            Self::Suppressed => ClaimError::ScopeUnavailable,
            _ => ClaimError::NoNumericRepresentation,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Representation {
    Numeric {
        quantity: Qty,
        population: Box<ResolvedPopulation>,
    },
    Missing(MissingValue),
}

/// A registered sum recipe is supplied by the evidence boundary. Its ceiling can
/// weaken the computed class, never promote the parents' material evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SumRecipe {
    pub id: DerivationRecipeId,
    pub scope: ClaimScope,
    pub evidence_ceiling: EvidenceClass,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Origin {
    Source(SourceRecordId),
    Sum {
        recipe: Box<SumRecipe>,
        parents: BTreeSet<ClaimId>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct ClaimContent {
    scope: ClaimScope,
    representation: Representation,
    knowledge: KnowledgeState,
    evidence: EvidenceClass,
    restrictions: BTreeSet<RestrictionId>,
    /// The statuses of everything behind the value. Left out when empty.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    calibration: BTreeSet<CalibrationStatus>,
    ancestry: BTreeSet<ClaimId>,
    origin: Origin,
}

/// Constructed only by checked source admission or positive same-scope addition.
/// It is not deserializable or directly serializable; use the scoped projection.
#[derive(Clone, PartialEq, Eq)]
pub struct QuantityClaim {
    id: ClaimId,
    content: ClaimContent,
}

impl fmt::Debug for QuantityClaim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QuantityClaim").finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct QuantityProjection {
    pub id: Option<ClaimId>,
    pub value: Option<Qty>,
    pub state: KnowledgeState,
    pub evidence: Option<EvidenceClass>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub calibration: BTreeSet<CalibrationStatus>,
    pub absence: Option<AbsenceTreatment>,
}

impl QuantityClaim {
    fn checked(content: ClaimContent) -> Result<Self, ClaimError> {
        let hash = digest("fquarry.quantity-claim.v1", &content)?;
        let id = ClaimId::new(&format!("claim:{}", hash.as_str()))
            .map_err(|_| ClaimError::InvalidWitness("invalid claim identity"))?;
        Ok(Self { id, content })
    }
    pub fn numeric(
        scope: ClaimScope,
        quantity: Qty,
        population: ResolvedPopulation,
        evidence: SourceEvidence,
        state: ValueState,
    ) -> Result<Self, ClaimError> {
        scope.require_same(&population.manifest.scope)?;
        if quantity.basis() != scope.basis {
            return Err(
                UnitsError::IncompatibleBasis("claim value must use the declared basis").into(),
            );
        }
        if quantity.amount() < ExactRatio::from_integer(0) {
            return Err(ClaimError::InvalidWitness(
                "additive source mass must be nonnegative",
            ));
        }
        evidence.check_calibration()?;
        let knowledge = match state {
            ValueState::Known => KnowledgeState::Known,
            ValueState::Estimated => KnowledgeState::Estimated,
        };
        Self::checked(ClaimContent {
            scope,
            representation: Representation::Numeric {
                quantity,
                population: Box::new(population),
            },
            knowledge,
            evidence: evidence.class,
            restrictions: evidence.restrictions,
            calibration: evidence.calibration.into_iter().collect(),
            ancestry: BTreeSet::new(),
            origin: Origin::Source(evidence.record),
        })
    }
    pub fn without_value(
        scope: ClaimScope,
        missing: MissingValue,
        evidence: SourceEvidence,
    ) -> Result<Self, ClaimError> {
        if let MissingValue::Absence(record) = &missing {
            scope.require_same(&record.scope)?;
        }
        evidence.check_calibration()?;
        let knowledge = missing.state(None);
        Self::checked(ClaimContent {
            scope,
            representation: Representation::Missing(missing),
            knowledge,
            evidence: evidence.class,
            restrictions: evidence.restrictions,
            calibration: evidence.calibration.into_iter().collect(),
            ancestry: BTreeSet::new(),
            origin: Origin::Source(evidence.record),
        })
    }

    /// Metadata access is for trusted kernel composition, not an export surface.
    pub fn id(&self) -> &ClaimId {
        &self.id
    }
    pub fn scope(&self) -> &ClaimScope {
        &self.content.scope
    }
    pub fn evidence_class(&self) -> EvidenceClass {
        self.content.evidence
    }
    pub fn restrictions(&self) -> &BTreeSet<RestrictionId> {
        &self.content.restrictions
    }
    pub fn calibration(&self) -> &BTreeSet<CalibrationStatus> {
        &self.content.calibration
    }
    pub fn ancestry(&self) -> &BTreeSet<ClaimId> {
        &self.content.ancestry
    }

    /// Granted predicates are supplied by the authority boundary. An unauthorized
    /// result is opaque: it reveals neither identity, evidence nor absence details.
    pub fn project_at_cut(
        &self,
        scope: &ClaimScope,
        cut: &EvidenceCut,
        granted: &BTreeSet<RestrictionId>,
    ) -> Result<QuantityProjection, ClaimError> {
        if !self.content.restrictions.is_subset(granted)
            || matches!(
                self.content.representation,
                Representation::Missing(MissingValue::Suppressed)
            )
        {
            return Ok(QuantityProjection {
                id: None,
                value: None,
                state: KnowledgeState::Redacted,
                evidence: None,
                calibration: BTreeSet::new(),
                absence: None,
            });
        }
        self.content.scope.require_same(scope)?;
        require_cut(&scope.world, &scope.cut, cut)?;
        let at = cut.fields().valid_at;
        let (value, state, absence) = match &self.content.representation {
            Representation::Numeric { quantity, .. } => {
                (Some(*quantity), self.content.knowledge, None)
            }
            Representation::Missing(missing) => {
                let absence = match missing {
                    MissingValue::Absence(record) => Some(record.treatment_at(at)),
                    _ => None,
                };
                (None, missing.state(Some(at)), absence)
            }
        };
        Ok(QuantityProjection {
            id: Some(self.id.clone()),
            value,
            state,
            evidence: Some(self.content.evidence),
            calibration: self.content.calibration.clone(),
            absence,
        })
    }
}

/// The cut is the one that the scope names, holds everything it should, and says when it was known.
fn require_cut(world: &WorldRef, id: &EvidenceCutId, cut: &EvidenceCut) -> Result<(), ClaimError> {
    if cut.id() != id || &cut.fields().world != world {
        return Err(ClaimError::IncompatibleScope);
    }
    cut.require_complete()?;
    cut.fields().known_at.instant()?;
    Ok(())
}

/// Sum exact nonnegative mass only after checking every operand. No missing,
/// censored or suppressed operand is treated as zero or silently omitted.
pub fn aggregate_quantities(
    recipe: &SumRecipe,
    inputs: &[&QuantityClaim],
) -> Result<QuantityClaim, ClaimError> {
    if inputs.is_empty() {
        return Err(ClaimError::EmptyPopulation);
    }
    let mut inputs = inputs.to_vec();
    inputs.sort_by(|a, b| a.id.cmp(&b.id));
    // Confidentiality denial (FQUARRY-REF-307, exit 7) takes precedence over
    // scope mismatch, unknown/unobserved operands, duplicate activities, or
    // arithmetic overflow — independent of BLAKE3 ClaimId sort order (BD-006).
    if inputs.iter().any(|input| {
        matches!(
            input.content.representation,
            Representation::Missing(MissingValue::Suppressed)
        )
    }) {
        return Err(ClaimError::ScopeUnavailable);
    }
    let mut quantity = Qty::with_basis(ExactRatio::from_integer(0), recipe.scope.basis);
    let mut members = BTreeMap::new();
    let mut grain = None;
    let mut evidence = None;
    let mut knowledge = KnowledgeState::Known;
    let mut restrictions = BTreeSet::new();
    let mut calibration = BTreeSet::new();
    let mut ancestry = BTreeSet::new();
    let mut parents = BTreeSet::new();
    for input in inputs {
        recipe.scope.require_same(input.scope())?;
        let (value, population) = match &input.content.representation {
            Representation::Numeric {
                quantity,
                population,
            } => (quantity, population),
            Representation::Missing(missing) => return Err(missing.numeric_error()),
        };
        if grain.is_some_and(|old| old != population.manifest.grain) {
            return Err(ClaimError::IncompatibleScope);
        }
        grain = Some(population.manifest.grain);
        for member in population.members() {
            if members
                .insert(member.activity.clone(), member.clone())
                .is_some()
            {
                return Err(ClaimError::DuplicateActivity);
            }
        }
        quantity = quantity.checked_add(*value)?;
        evidence = Some(match evidence {
            Some(class) => EvidenceClass::combine_material(class, input.content.evidence),
            None => input.content.evidence,
        });
        if input.content.knowledge == KnowledgeState::Estimated {
            knowledge = KnowledgeState::Estimated;
        }
        restrictions.extend(input.content.restrictions.iter().cloned());
        calibration.extend(input.content.calibration.iter().cloned());
        ancestry.extend(input.content.ancestry.iter().cloned());
        ancestry.insert(input.id.clone());
        parents.insert(input.id.clone());
    }
    let manifest = PopulationManifest {
        scope: recipe.scope.clone(),
        grain: grain.ok_or(ClaimError::EmptyPopulation)?,
        members: members.into_values().collect(),
    };
    let expected = manifest.digest()?;
    let population = manifest.resolve(&expected)?;
    let evidence = evidence
        .ok_or(ClaimError::EmptyPopulation)?
        .derived_under(recipe.evidence_ceiling);
    QuantityClaim::checked(ClaimContent {
        scope: recipe.scope.clone(),
        representation: Representation::Numeric {
            quantity,
            population: Box::new(population),
        },
        knowledge,
        evidence,
        restrictions,
        calibration,
        ancestry,
        origin: Origin::Sum {
            recipe: Box::new(recipe.clone()),
            parents,
        },
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimError {
    IncompatibleScope,
    DuplicateActivity,
    EmptyPopulation,
    NoNumericRepresentation,
    ConflictOrStale,
    ScopeUnavailable,
    InvalidWitness(&'static str),
    Units(UnitsError),
    Time(TimeError),
}
impl ClaimError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::IncompatibleScope | Self::DuplicateActivity | Self::EmptyPopulation => {
                FQUARRY_REF_101
            }
            Self::NoNumericRepresentation => FQUARRY_REF_201,
            Self::ConflictOrStale => FQUARRY_REF_203,
            Self::ScopeUnavailable => FQUARRY_REF_307,
            Self::InvalidWitness(_) => FQUARRY_REF_234,
            Self::Units(error) => error.code(),
            Self::Time(error) => error.code(),
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::ConflictOrStale => 6,
            Self::ScopeUnavailable => 7,
            Self::InvalidWitness(_) => 8,
            Self::Units(error) => error.exit_code(),
            Self::Time(error) => error.exit_code(),
            _ => 3,
        }
    }
}
impl fmt::Display for ClaimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Self::IncompatibleScope => {
                "claims require the same world, measurand, support, cut and flow"
            }
            Self::DuplicateActivity => {
                "counted activity has more than one contribution or active revision"
            }
            Self::EmptyPopulation => "a complete additive claim requires a nonempty population",
            Self::NoNumericRepresentation => "the claim has no admissible numeric representation",
            Self::ConflictOrStale => "a required claim is conflicted or stale",
            Self::ScopeUnavailable => "the required scope is unavailable",
            Self::InvalidWitness(reason) => reason,
            Self::Units(error) => return fmt::Display::fmt(error, f),
            Self::Time(error) => return fmt::Display::fmt(error, f),
        };
        write!(f, "{}: {reason}", self.code())
    }
}
impl std::error::Error for ClaimError {}
impl From<UnitsError> for ClaimError {
    fn from(error: UnitsError) -> Self {
        Self::Units(error)
    }
}
impl From<MoneyError> for ClaimError {
    fn from(error: MoneyError) -> Self {
        Self::Units(error.into())
    }
}
impl From<TimeError> for ClaimError {
    fn from(error: TimeError) -> Self {
        Self::Time(error)
    }
}

fn digest<T: Serialize>(domain: &str, value: &T) -> Result<WireDigest, ClaimError> {
    let bytes = to_jcs_bytes(value, DecodeBudget::standard()).map_err(|_| {
        ClaimError::InvalidWitness("claim content exceeds canonical encoding limits")
    })?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain.as_bytes());
    hasher.update(&[0]);
    hasher.update(&bytes);
    WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .map_err(|_| ClaimError::InvalidWitness("invalid canonical digest"))
}
