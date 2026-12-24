//! Exact comparisons on explicitly enumerated joint worlds (BD-006, §8.4–8.7).
//!
//! The caller resolves claims, root digests, model evidence and admissible input
//! bindings at the consuming boundary. This module checks those supplied records
//! and evaluates their finite support; it does not authenticate a source, prove
//! coverage of a continuum, infer independence or authorize a business effect.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use serde::{Deserialize, Serialize};

use super::{
    CalibrationStatus, ClaimError, ClaimScope, EvidenceClass, KnowledgeState, QuantityClaim,
    QuantityProjection, Representation, RestrictionId, SourceEvidence, SourceRecordId,
};
use crate::ids::{ClaimId, GapSetRef, IdError};
use crate::money::{ExactRatio, MoneyError};
use crate::refusal::RefusalCode;
use crate::time::EvidenceCut;
use crate::units::Qty;

pub const FQUARRY_REF_202: &str = RefusalCode::Ref202.as_str();
pub const UNCERTAINTY_SCHEMA: &str = "fquarry.finite-uncertainty.v1";
const MAX_COMPONENTS: usize = 64;
const MAX_LATENTS: usize = 16;
const MAX_WORLDS: usize = 4096;
const MAX_VARIANTS: usize = 64;

macro_rules! uncertainty_ids {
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
uncertainty_ids!(LatentId, JointWorldId, StructuralVariantId);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct UncertaintySpecRef(WireDigest);

impl UncertaintySpecRef {
    pub fn digest(&self) -> &WireDigest {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbabilityInterval {
    pub lower: ExactRatio,
    pub upper: ExactRatio,
}

/// Residual mechanisms cannot disappear merely because the enumerated worlds
/// agree. Zero sensitivity requires an independently admitted, scope-bound proof.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ResidualTerm {
    Contamination {
        class: SourceRecordId,
        epsilon: ProbabilityInterval,
    },
    CatchAll {
        model: SourceRecordId,
        floor: SourceRecordId,
    },
    Unquantified {
        gaps: GapSetRef,
    },
    ZeroSensitivity {
        proof: SourceRecordId,
    },
}

/// Loadings are mass per dimensionless latent unit. The component equals its
/// checked source claim at the anchor, plus loadings times joint latent changes.
/// Shared latent IDs mean the very same draw, never independent look-alikes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UncertaintyComponent {
    pub claim: ClaimId,
    pub loadings: BTreeMap<LatentId, Qty>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointWorld {
    pub id: JointWorldId,
    pub variant: StructuralVariantId,
    pub latents: BTreeMap<LatentId, ExactRatio>,
    /// A complete supplied joint law, or None in every world. No uniform default.
    pub probability: Option<ExactRatio>,
}

/// Raw evidence DTO. `resolve` validates this bounded affine graph and the full
/// joint assignments. The admitted result has no unchecked deserialization path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UncertaintySpec {
    pub schema: String,
    pub claim: ClaimId,
    pub scope: ClaimScope,
    pub components: Vec<UncertaintyComponent>,
    pub intercept: Qty,
    /// Every component is explicit, even a zero coefficient after cancellation.
    pub coefficients: BTreeMap<ClaimId, ExactRatio>,
    pub worlds: Vec<JointWorld>,
    pub anchor: JointWorldId,
    pub probability_law: Option<SourceRecordId>,
    pub evidence: SourceEvidence,
    pub residual: ResidualTerm,
}

/// Selected independently of the candidate root by the evidence consumer.
/// These inputs are not signature or scientific-proof verification. In
/// particular, the caller must not manufacture them from an untrusted root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UncertaintyRequirements {
    pub scope: ClaimScope,
    pub material_bindings: BTreeMap<ClaimId, BTreeSet<LatentId>>,
    pub variants: BTreeSet<StructuralVariantId>,
    pub probability_law: Option<SourceRecordId>,
    pub evidence: SourceEvidence,
    /// Proofs are admitted for this exact scope/cut, not transferable by ID alone.
    pub zero_sensitivity_proofs: BTreeSet<SourceRecordId>,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedUncertainty {
    reference: UncertaintySpecRef,
    spec: UncertaintySpec,
    outcomes: Vec<WorldOutcome>,
    anchor_value: ExactRatio,
    restrictions: BTreeSet<RestrictionId>,
    calibration: BTreeSet<CalibrationStatus>,
    ancestry: BTreeSet<ClaimId>,
    evidence: EvidenceClass,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct WorldOutcome {
    id: JointWorldId,
    value: ExactRatio,
    probability: Option<ExactRatio>,
}

impl fmt::Debug for ResolvedUncertainty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResolvedUncertainty")
            .finish_non_exhaustive()
    }
}

impl ResolvedUncertainty {
    /// Trusted composition metadata, not a public projection.
    pub fn reference(&self) -> &UncertaintySpecRef {
        &self.reference
    }
}

impl UncertaintySpec {
    fn canonicalized(&self) -> Result<Self, UncertaintyError> {
        if self.schema != UNCERTAINTY_SCHEMA {
            return Err(invalid("unsupported uncertainty schema"));
        }
        if self.components.is_empty()
            || self.components.len() > MAX_COMPONENTS
            || self.worlds.is_empty()
            || self.worlds.len() > MAX_WORLDS
            || self.coefficients.len() != self.components.len()
            || self
                .components
                .iter()
                .any(|component| component.loadings.len() > MAX_LATENTS)
            || self
                .worlds
                .iter()
                .any(|world| world.latents.len() > MAX_LATENTS)
        {
            return Err(invalid("uncertainty graph is empty or exceeds its bounds"));
        }
        let mut spec = self.clone();
        spec.components.sort_by(|a, b| a.claim.cmp(&b.claim));
        spec.worlds.sort_by(|a, b| a.id.cmp(&b.id));
        if spec.components.windows(2).any(|p| p[0].claim == p[1].claim)
            || spec.worlds.windows(2).any(|p| p[0].id == p[1].id)
        {
            return Err(invalid("duplicate component or joint world"));
        }
        for component in &spec.components {
            if component.loadings.len() > MAX_LATENTS
                || !spec.coefficients.contains_key(&component.claim)
                || component
                    .loadings
                    .values()
                    .any(|qty| qty.basis() != spec.scope.basis)
            {
                return Err(invalid("component basis, loading or coefficient mismatch"));
            }
        }
        if spec.intercept.basis() != spec.scope.basis
            || spec
                .worlds
                .iter()
                .any(|world| world.latents.len() > MAX_LATENTS)
        {
            return Err(invalid("intercept basis or joint-world dimension mismatch"));
        }
        Ok(spec)
    }

    /// Content identity, not proof of validity or admission. Canonical ordering
    /// makes transport order immaterial; duplicate identities remain invalid.
    pub fn digest(&self) -> Result<WireDigest, UncertaintyError> {
        Ok(super::digest(UNCERTAINTY_SCHEMA, &self.canonicalized()?)?)
    }

    pub fn resolve(
        self,
        expected: &WireDigest,
        requirements: &UncertaintyRequirements,
        sources: &[&QuantityClaim],
    ) -> Result<ResolvedUncertainty, UncertaintyError> {
        let spec = self.canonicalized()?;
        let actual = super::digest(UNCERTAINTY_SCHEMA, &spec)?;
        if &actual != expected {
            return Err(ClaimError::InvalidWitness("uncertainty root digest mismatch").into());
        }
        if spec.scope != requirements.scope
            || spec.probability_law != requirements.probability_law
            || spec.evidence != requirements.evidence
        {
            return Err(invalid(
                "uncertainty root does not match admitted scope or evidence",
            ));
        }
        if spec.evidence.check_calibration().is_err() {
            return Err(invalid(
                "the model's evidence class contradicts its calibration status",
            ));
        }
        if requirements.variants.is_empty() || requirements.variants.len() > MAX_VARIANTS {
            return Err(invalid(
                "structural variant roster is empty or exceeds its bound",
            ));
        }
        let bindings: BTreeMap<ClaimId, BTreeSet<LatentId>> = spec
            .components
            .iter()
            .map(|component| {
                (
                    component.claim.clone(),
                    component.loadings.keys().cloned().collect(),
                )
            })
            .collect();
        if bindings != requirements.material_bindings || sources.len() != bindings.len() {
            return Err(invalid(
                "material input roster or shared-latent bindings differ",
            ));
        }
        let latents: BTreeSet<_> = bindings
            .values()
            .flat_map(|ids| ids.iter().cloned())
            .collect();
        if latents.len() > MAX_LATENTS {
            return Err(invalid("joint graph exceeds the latent budget"));
        }
        let variants: BTreeSet<_> = spec
            .worlds
            .iter()
            .map(|world| world.variant.clone())
            .collect();
        if variants != requirements.variants {
            return Err(invalid("joint worlds omit or add a structural variant"));
        }
        let anchor = spec
            .worlds
            .iter()
            .find(|world| world.id == spec.anchor)
            .ok_or_else(|| invalid("anchor world is absent"))?;
        let zero = ExactRatio::from_integer(0);
        let one = ExactRatio::from_integer(1);
        let mut probability_sum = zero;
        for world in &spec.worlds {
            if world.latents.keys().cloned().collect::<BTreeSet<_>>() != latents {
                return Err(invalid(
                    "each joint world must bind every latent exactly once",
                ));
            }
            match (&spec.probability_law, world.probability) {
                (Some(_), Some(probability)) if probability >= zero && probability <= one => {
                    probability_sum = probability_sum.checked_add(probability)?;
                }
                (None, None) => {}
                _ => {
                    return Err(invalid(
                        "joint probabilities require one complete admitted law",
                    ));
                }
            }
        }
        if spec.probability_law.is_some() && probability_sum != one {
            return Err(invalid(
                "joint probability mass does not sum exactly to one",
            ));
        }
        match &spec.residual {
            ResidualTerm::ZeroSensitivity { proof } => {
                if !requirements.zero_sensitivity_proofs.contains(proof) {
                    return Err(invalid("zero residual sensitivity has no admitted proof"));
                }
            }
            ResidualTerm::Contamination { epsilon, .. } => {
                if epsilon.lower < zero || epsilon.upper > one || epsilon.lower > epsilon.upper {
                    return Err(invalid("contamination probability interval is invalid"));
                }
            }
            ResidualTerm::CatchAll { .. } | ResidualTerm::Unquantified { .. } => {}
        }

        let mut source_values = BTreeMap::new();
        let mut restrictions = spec.evidence.restrictions.clone();
        let mut calibration: BTreeSet<_> = spec.evidence.calibration.iter().cloned().collect();
        let mut ancestry = BTreeSet::new();
        let mut evidence = spec.evidence.class;
        for source in sources {
            if source.scope() != &spec.scope || !bindings.contains_key(source.id()) {
                return Err(invalid(
                    "material claim has a different world, support, basis or cut",
                ));
            }
            let value = numeric(source)?;
            if source_values.insert(source.id().clone(), value).is_some() {
                return Err(invalid("duplicate material source claim"));
            }
            restrictions.extend(source.restrictions().iter().cloned());
            calibration.extend(source.calibration().iter().cloned());
            ancestry.extend(source.ancestry().iter().cloned());
            ancestry.insert(source.id().clone());
            evidence = evidence.combine_material(source.evidence_class());
        }

        // This is a finite sum over the complete supplied joint assignments, not
        // a Cartesian product of marginal samples or a continuum optimization.
        let mut outcomes = Vec::with_capacity(spec.worlds.len());
        let mut anchor_value = None;
        for world in &spec.worlds {
            let mut total = spec.intercept.amount();
            for component in &spec.components {
                let mut value = source_values[&component.claim];
                for (latent, loading) in &component.loadings {
                    let change = world.latents[latent].checked_sub(anchor.latents[latent])?;
                    value = value.checked_add(loading.amount().checked_mul(change)?)?;
                }
                if value < zero {
                    return Err(invalid("joint world implies negative physical source mass"));
                }
                total =
                    total.checked_add(spec.coefficients[&component.claim].checked_mul(value)?)?;
            }
            if total < zero {
                return Err(invalid("joint world implies negative physical claim mass"));
            }
            if world.id == spec.anchor {
                anchor_value = Some(total);
            }
            outcomes.push(WorldOutcome {
                id: world.id.clone(),
                value: total,
                probability: world.probability,
            });
        }
        Ok(ResolvedUncertainty {
            reference: UncertaintySpecRef(actual),
            spec,
            outcomes,
            anchor_value: anchor_value.ok_or_else(|| invalid("anchor has no evaluated value"))?,
            restrictions,
            calibration,
            ancestry,
            evidence,
        })
    }
}

/// Private, immutable binding: no missing root, root list, unchecked decoder or
/// direct serialization can bypass admission and the visibility projection.
#[derive(Clone, PartialEq, Eq)]
pub struct DecisionClaim {
    claim: QuantityClaim,
    root: ResolvedUncertainty,
}

impl fmt::Debug for DecisionClaim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DecisionClaim").finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum FiniteCoverage {
    ConditionalOnDeclaredWorlds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ThresholdDirection {
    Positive,
    Negative,
    ExactZero,
    /// Opposite numeric signs in supplied worlds; no operational feasibility claim.
    OppositeSigns,
    Unresolved,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FiniteComparison {
    pub coverage: FiniteCoverage,
    pub world_count: usize,
    pub threshold: Qty,
    pub delta_lower: Qty,
    pub delta_upper: Qty,
    pub lower_witness: JointWorldId,
    pub upper_witness: JointWorldId,
    pub direction: ThresholdDirection,
    pub probability_law: Option<SourceRecordId>,
    pub positive_probability: Option<ExactRatio>,
    pub negative_probability: Option<ExactRatio>,
    pub zero_probability: Option<ExactRatio>,
    pub residual: ResidualTerm,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionProjection {
    pub state: KnowledgeState,
    pub claim: Option<QuantityProjection>,
    pub uncertainty: Option<UncertaintySpecRef>,
    pub comparison: Option<FiniteComparison>,
    pub ancestry: Option<BTreeSet<ClaimId>>,
}

impl DecisionClaim {
    pub fn admit(
        claim: &QuantityClaim,
        roots: &[ResolvedUncertainty],
    ) -> Result<Self, UncertaintyError> {
        let [root] = roots else {
            return Err(invalid(
                "a decision claim requires exactly one resolved uncertainty root",
            ));
        };
        if &root.spec.claim != claim.id()
            || &root.spec.scope != claim.scope()
            || root.anchor_value != numeric(claim)?
        {
            return Err(invalid(
                "uncertainty root does not bind this claim and its anchor value",
            ));
        }
        let mut root = root.clone();
        root.restrictions
            .extend(claim.restrictions().iter().cloned());
        root.calibration.extend(claim.calibration().iter().cloned());
        root.ancestry.extend(claim.ancestry().iter().cloned());
        root.evidence = root.evidence.combine_material(claim.evidence_class());
        Ok(Self {
            claim: claim.clone(),
            root,
        })
    }

    pub fn project_at_cut(
        &self,
        scope: &ClaimScope,
        cut: &EvidenceCut,
        granted: &BTreeSet<RestrictionId>,
        threshold: Qty,
    ) -> Result<DecisionProjection, UncertaintyError> {
        // Visibility precedes scope, numerical and time errors, including for
        // numerically cancelled components. No root or witness identity leaks.
        if !self.root.restrictions.is_subset(granted) {
            return Ok(DecisionProjection {
                state: KnowledgeState::Redacted,
                claim: None,
                uncertainty: None,
                comparison: None,
                ancestry: None,
            });
        }
        let mut claim = self.claim.project_at_cut(scope, cut, granted)?;
        if threshold.basis() != scope.basis {
            return Err(invalid("decision threshold has a different physical basis"));
        }
        let accounted_residual = matches!(
            self.root.spec.residual,
            ResidualTerm::ZeroSensitivity { .. }
        );
        let state = if accounted_residual {
            KnowledgeState::Estimated
        } else {
            KnowledgeState::Indeterminate
        };
        claim.state = state;
        claim.evidence = Some(self.root.evidence);
        claim.calibration = self.root.calibration.clone();
        let first = &self.root.outcomes[0];
        let mut lower = first.value;
        let mut upper = first.value;
        let mut lower_witness = first.id.clone();
        let mut upper_witness = first.id.clone();
        let zero = ExactRatio::from_integer(0);
        let mut positive = zero;
        let mut negative = zero;
        let mut equal = zero;
        for outcome in &self.root.outcomes {
            if outcome.value < lower {
                lower = outcome.value;
                lower_witness = outcome.id.clone();
            }
            if outcome.value > upper {
                upper = outcome.value;
                upper_witness = outcome.id.clone();
            }
            if let Some(probability) = outcome.probability {
                if outcome.value > threshold.amount() {
                    positive = positive.checked_add(probability)?;
                } else if outcome.value < threshold.amount() {
                    negative = negative.checked_add(probability)?;
                } else {
                    equal = equal.checked_add(probability)?;
                }
            }
        }
        let lower = lower.checked_sub(threshold.amount())?;
        let upper = upper.checked_sub(threshold.amount())?;
        let direction = if lower > zero {
            ThresholdDirection::Positive
        } else if upper < zero {
            ThresholdDirection::Negative
        } else if lower == zero && upper == zero {
            ThresholdDirection::ExactZero
        } else if lower < zero && upper > zero {
            ThresholdDirection::OppositeSigns
        } else {
            ThresholdDirection::Unresolved
        };
        let has_probability = accounted_residual && self.root.spec.probability_law.is_some();
        Ok(DecisionProjection {
            state,
            claim: Some(claim),
            uncertainty: Some(self.root.reference.clone()),
            comparison: Some(FiniteComparison {
                coverage: FiniteCoverage::ConditionalOnDeclaredWorlds,
                world_count: self.root.outcomes.len(),
                threshold,
                delta_lower: Qty::with_basis(lower, scope.basis),
                delta_upper: Qty::with_basis(upper, scope.basis),
                lower_witness,
                upper_witness,
                direction,
                probability_law: if has_probability {
                    self.root.spec.probability_law.clone()
                } else {
                    None
                },
                positive_probability: has_probability.then_some(positive),
                negative_probability: has_probability.then_some(negative),
                zero_probability: has_probability.then_some(equal),
                residual: self.root.spec.residual.clone(),
            }),
            ancestry: Some(self.root.ancestry.clone()),
        })
    }
}

/// One decision claim as a report states it, with everything its admission depends on.
#[derive(Clone, Copy, Debug)]
pub struct AuditedDecision<'a> {
    pub claim: &'a QuantityClaim,
    /// Uncertainty roots the report links to the claim.
    pub roots: &'a [ResolvedUncertainty],
    /// Claims that materially influence this one under its derivation.
    pub inputs: &'a [&'a QuantityClaim],
    /// Evidence class the report states.
    pub reported: EvidenceClass,
}

/// Claim audit over a set of decision claims (§8.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ClaimAudit {
    pub all_decision_claims: usize,
    pub single_valid_root: usize,
    pub unsupported_upgrades: usize,
}

impl ClaimAudit {
    /// Count the claims that admit exactly one valid root, and those whose stated class is stronger
    /// than their inputs support. An empty set has no ratio and refuses (FQUARRY-REF-101, exit 3).
    pub fn of(decisions: &[AuditedDecision<'_>]) -> Result<Self, ClaimError> {
        if decisions.is_empty() {
            return Err(ClaimError::EmptyPopulation);
        }
        let mut audit = Self {
            all_decision_claims: decisions.len(),
            single_valid_root: 0,
            unsupported_upgrades: 0,
        };
        for decision in decisions {
            let mut supported = decision.claim.evidence_class();
            if let Ok(admitted) = DecisionClaim::admit(decision.claim, decision.roots) {
                audit.single_valid_root += 1;
                supported = admitted.root.evidence;
            }
            for input in decision.inputs {
                supported = supported.combine_material(input.evidence_class());
            }
            // §8.4 lists the classes from `Measured` to `Assertion`, and the enum keeps that order.
            if (decision.reported as u8) < (supported as u8) {
                audit.unsupported_upgrades += 1;
            }
        }
        Ok(audit)
    }

    /// Every claim has one valid root and none states more evidence than it has.
    pub const fn passes(&self) -> bool {
        self.single_valid_root == self.all_decision_claims && self.unsupported_upgrades == 0
    }
}

fn numeric(claim: &QuantityClaim) -> Result<ExactRatio, UncertaintyError> {
    match &claim.content.representation {
        Representation::Numeric { quantity, .. } => Ok(quantity.amount()),
        Representation::Missing(missing) => Err(missing.numeric_error().into()),
    }
}

fn invalid(reason: &'static str) -> UncertaintyError {
    UncertaintyError::InvalidRoot(reason)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UncertaintyError {
    InvalidRoot(&'static str),
    Claim(ClaimError),
}

impl UncertaintyError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidRoot(_) => FQUARRY_REF_202,
            Self::Claim(error) => error.code(),
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::InvalidRoot(_) => 3,
            Self::Claim(error) => error.exit_code(),
        }
    }
}

impl fmt::Display for UncertaintyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRoot(reason) => write!(f, "{FQUARRY_REF_202}: {reason}"),
            Self::Claim(error) => fmt::Display::fmt(error, f),
        }
    }
}

impl std::error::Error for UncertaintyError {}

impl From<ClaimError> for UncertaintyError {
    fn from(error: ClaimError) -> Self {
        Self::Claim(error)
    }
}
impl From<MoneyError> for UncertaintyError {
    fn from(error: MoneyError) -> Self {
        Self::Claim(error.into())
    }
}
