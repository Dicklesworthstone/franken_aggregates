//! Bound receipts and set coverage (BD-006, plan §8.4, INV-CLAIM-5, G-BOUND-1).
//!
//! Feasibility, direction, materiality, coverage and proof are five separate answers. The consuming
//! boundary resolves the references a receipt names (the proof receipt, the feasibility audit, the
//! margin of the comparison) and passes in what they established. This module derives the strongest
//! status those facts support on each axis, and refuses a receipt that states anything else. It runs
//! no solver, authenticates no reference and picks no route: `BoundDisposition` belongs to §31.4.

use std::collections::BTreeSet;
use std::fmt;

use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use super::uncertainty::{ProbabilityInterval, StructuralVariantId};
use super::{ClaimError, ComparisonSpecId, digest};
use crate::ids::{VerificationReceiptId, opaque_ids};
use crate::money::{ExactRatio, MoneyBasis, MoneyError};
use crate::time::HalfOpenInterval;
use crate::units::{QtyBasis, UnitsError};

opaque_ids! {
    /// Declared set of admissible worlds.
    AdmissibleSetRef,
    /// State, parameter, set, path or distribution the coverage statement is about.
    CoverageTargetRef,
    /// Event a conditional coverage statement conditions on.
    ConditioningEventRef,
    /// Registered dependence assumptions between the estimated constraints.
    SamplingDependenceSpecRef,
    /// Registered simultaneous construction.
    JointSetConstructionRef,
    /// Population of decisions the coverage level is stated for.
    DecisionPopulationRef,
    /// Rule for refreshing the set or looking at it again.
    CoverageRefreshPolicyRef,
    /// What is missing before a set covers its target.
    CoverageGapRef,
    /// Proof that exact constraints describe the whole physical scope.
    PhysicalScopeProofRef,
    /// Content identity of a `CoverageContract`.
    CoverageContractRef,
    /// Witness that the joint construction holds.
    CoverageProofRef,
    /// Audit of both policies on the same histories.
    PairedFeasibilityAuditRef,
    /// One world where both policies are feasible.
    FeasibleWitnessRef,
    /// Proof that no policy used information before it arrived.
    InformationCutProofId,
    /// Method that produced the outer enclosure.
    NumericalEnclosureMethodRef,
    /// Combined failure probability of every event the statement depends on.
    FailureGuaranteeRef,
}

/// Exact probability in [0, 1].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "ExactRatio", into = "ExactRatio")]
pub struct Probability(ExactRatio);

impl Probability {
    pub fn new(value: ExactRatio) -> Result<Self, ClaimError> {
        if value < ExactRatio::from_integer(0) || value > ExactRatio::from_integer(1) {
            return Err(ClaimError::InvalidWitness(
                "a probability must lie in [0, 1]",
            ));
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> ExactRatio {
        self.0
    }
}

impl TryFrom<ExactRatio> for Probability {
    type Error = ClaimError;

    fn try_from(value: ExactRatio) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<Probability> for ExactRatio {
    fn from(probability: Probability) -> Self {
        probability.0
    }
}

/// Unit and basis of a compared outcome.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum OutcomeBasis {
    Mass(QtyBasis),
    Money(MoneyBasis),
}

/// An exact outcome with its basis: a materiality margin, or the difference at one witness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutcomeAmount {
    pub basis: OutcomeBasis,
    pub amount: ExactRatio,
}

/// Outer interval `[lower, upper]` for proposed minus baseline, higher preferred.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawOutcomeEnclosure")]
pub struct OutcomeEnclosure {
    basis: OutcomeBasis,
    lower: ExactRatio,
    upper: ExactRatio,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOutcomeEnclosure {
    basis: OutcomeBasis,
    lower: ExactRatio,
    upper: ExactRatio,
}

impl TryFrom<RawOutcomeEnclosure> for OutcomeEnclosure {
    type Error = ClaimError;

    fn try_from(raw: RawOutcomeEnclosure) -> Result<Self, Self::Error> {
        Self::new(raw.basis, raw.lower, raw.upper)
    }
}

impl OutcomeEnclosure {
    pub fn new(
        basis: OutcomeBasis,
        lower: ExactRatio,
        upper: ExactRatio,
    ) -> Result<Self, ClaimError> {
        if lower > upper {
            return Err(ClaimError::InvalidWitness(
                "an outcome enclosure needs lower <= upper",
            ));
        }
        Ok(Self {
            basis,
            lower,
            upper,
        })
    }

    pub const fn basis(&self) -> &OutcomeBasis {
        &self.basis
    }

    pub const fn lower(&self) -> ExactRatio {
        self.lower
    }

    pub const fn upper(&self) -> ExactRatio {
        self.upper
    }
}

/// Structural variants the comparison registered and those its proof covered. This is complete
/// solver coverage of declared variants, not coverage of the real target.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawVariantCoverage")]
pub struct VariantCoverage {
    registered: BTreeSet<StructuralVariantId>,
    covered: BTreeSet<StructuralVariantId>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVariantCoverage {
    registered: BTreeSet<StructuralVariantId>,
    covered: BTreeSet<StructuralVariantId>,
}

impl TryFrom<RawVariantCoverage> for VariantCoverage {
    type Error = ClaimError;

    fn try_from(raw: RawVariantCoverage) -> Result<Self, Self::Error> {
        Self::new(raw.registered, raw.covered)
    }
}

impl VariantCoverage {
    pub fn new(
        registered: BTreeSet<StructuralVariantId>,
        covered: BTreeSet<StructuralVariantId>,
    ) -> Result<Self, ClaimError> {
        if registered.is_empty() || !covered.is_subset(&registered) {
            return Err(ClaimError::InvalidWitness(
                "variant coverage needs a registered roster that contains every covered variant",
            ));
        }
        Ok(Self {
            registered,
            covered,
        })
    }

    pub fn is_complete(&self) -> bool {
        self.covered == self.registered
    }
}

/// References to one numerical enclosure and the audits it depends on (§8.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NumericalProofReceipt {
    pub contrast: ComparisonSpecId,
    pub declared_set: AdmissibleSetRef,
    pub delta_outer: Option<OutcomeEnclosure>,
    pub paired_feasibility: PairedFeasibilityAuditRef,
    pub nonempty_set: Option<FeasibleWitnessRef>,
    pub covered_variants: VariantCoverage,
    pub information_witness: InformationCutProofId,
    pub method: NumericalEnclosureMethodRef,
    pub verification: VerificationReceiptId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FeasibilityStatus {
    PairedThroughout,
    ProposedInfeasible,
    BaselineUnavailable,
    AllInfeasible,
    Conflict,
    Open,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DirectionStatus {
    Positive,
    Negative,
    ExactZero,
    FeasibleReversal,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialityStatus {
    AbovePositiveMargin,
    BeyondNegativeMargin,
    WithinMargin,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoverageStatus {
    ExactPhysicalScope,
    JointStatisticalScope,
    ConditionalOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NumericalProofStatus {
    VerifiedExact,
    VerifiedOuter,
    Unverified,
}

/// Five independent answers. No axis is read off another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundStatuses {
    pub feasibility: FeasibilityStatus,
    pub direction: DirectionStatus,
    pub materiality: MaterialityStatus,
    pub coverage: CoverageStatus,
    pub proof: NumericalProofStatus,
}

/// The human line uses the same words as the machine encoding.
impl fmt::Display for BoundStatuses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "feasibility {:?}, direction {:?}, materiality {:?}, coverage {:?}, proof {:?}",
            self.feasibility, self.direction, self.materiality, self.coverage, self.proof
        )
    }
}

/// Difference at one world where both policies are feasible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedWitness {
    pub witness: FeasibleWitnessRef,
    pub delta: OutcomeAmount,
}

/// What the receipt's references established once the consuming boundary resolved them.
#[derive(Clone, Copy, Debug)]
pub struct ResolvedBoundEvidence<'a> {
    /// Registered margin of the named comparison.
    pub margin: &'a OutcomeAmount,
    /// Outcome of the paired feasibility audit.
    pub feasibility: FeasibilityStatus,
    /// Outcome of the numerical verification receipt.
    pub proof: NumericalProofStatus,
    pub witnesses: &'a [PairedWitness],
}

/// A numerical proof, the coverage of its declared set and the statuses they support (§8.4).
/// Decoding one does not admit it: call `check` with the resolved evidence before using a status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundReceipt {
    pub numerical: NumericalProofReceipt,
    pub coverage: SetCoverageReceipt,
    pub statuses: BoundStatuses,
    pub witnesses: Vec<FeasibleWitnessRef>,
    pub combined_failure: Option<FailureGuaranteeRef>,
}

impl BoundReceipt {
    pub fn derive(
        numerical: NumericalProofReceipt,
        coverage: SetCoverageReceipt,
        resolved: &ResolvedBoundEvidence<'_>,
        combined_failure: Option<FailureGuaranteeRef>,
    ) -> Result<Self, ClaimError> {
        let statuses = derive_statuses(&numerical, &coverage, resolved)?;
        Ok(Self {
            numerical,
            coverage,
            statuses,
            witnesses: resolved
                .witnesses
                .iter()
                .map(|paired| paired.witness.clone())
                .collect(),
            combined_failure,
        })
    }

    /// G-BOUND-1: derive the statuses again and refuse a receipt that states different ones
    /// (FQUARRY-REF-234, exit 8).
    pub fn check(&self, resolved: &ResolvedBoundEvidence<'_>) -> Result<(), ClaimError> {
        let supported = Self::derive(
            self.numerical.clone(),
            self.coverage.clone(),
            resolved,
            self.combined_failure.clone(),
        )?;
        if &supported != self {
            return Err(ClaimError::InvalidWitness(
                "the bound receipt states a status or witness its evidence does not support",
            ));
        }
        Ok(())
    }
}

fn derive_statuses(
    numerical: &NumericalProofReceipt,
    coverage: &SetCoverageReceipt,
    resolved: &ResolvedBoundEvidence<'_>,
) -> Result<BoundStatuses, ClaimError> {
    if &numerical.declared_set != coverage.declared_set() {
        return Err(ClaimError::InvalidWitness(
            "the numerical proof and the coverage receipt name different sets",
        ));
    }
    let zero = ExactRatio::from_integer(0);
    let margin = resolved.margin.amount;
    if margin < zero {
        return Err(ClaimError::InvalidWitness(
            "a materiality margin cannot be negative",
        ));
    }
    let same_basis = |basis: &OutcomeBasis| {
        if basis == &resolved.margin.basis {
            Ok(())
        } else {
            Err(ClaimError::from(UnitsError::IncompatibleBasis(
                "the enclosure, margin and witnesses must share one basis",
            )))
        }
    };
    if let Some(enclosure) = &numerical.delta_outer {
        same_basis(enclosure.basis())?;
    }
    let mut names = BTreeSet::new();
    for paired in resolved.witnesses {
        same_basis(&paired.delta.basis)?;
        if !names.insert(&paired.witness) {
            return Err(ClaimError::InvalidWitness(
                "one feasible witness is listed twice",
            ));
        }
    }
    if resolved.feasibility == FeasibilityStatus::AllInfeasible && !names.is_empty() {
        return Err(ClaimError::InvalidWitness(
            "a feasible witness contradicts proof that every action is infeasible",
        ));
    }

    // An enclosure over an empty set or over part of the variants proves nothing about the rest.
    let provable = numerical.nonempty_set.is_some() && numerical.covered_variants.is_complete();
    let enclosure = numerical.delta_outer.as_ref().filter(|_| provable);
    let proof = match enclosure {
        Some(_) => resolved.proof,
        None => NumericalProofStatus::Unverified,
    };
    let verified = enclosure.filter(|_| proof != NumericalProofStatus::Unverified);
    if let Some(interval) = verified
        && resolved.witnesses.iter().any(|paired| {
            paired.delta.amount < interval.lower || paired.delta.amount > interval.upper
        })
    {
        return Err(ClaimError::InvalidWitness(
            "a feasible witness lies outside the verified enclosure",
        ));
    }
    // A sign or size over the whole set waits until both policies are feasible throughout it.
    let paired_interval =
        verified.filter(|_| resolved.feasibility == FeasibilityStatus::PairedThroughout);
    let witnessed_reversal = resolved.witnesses.iter().any(|w| w.delta.amount > zero)
        && resolved.witnesses.iter().any(|w| w.delta.amount < zero);
    let direction = match paired_interval {
        Some(interval) if interval.lower > zero => DirectionStatus::Positive,
        Some(interval) if interval.upper < zero => DirectionStatus::Negative,
        Some(interval) if interval.lower == zero && interval.upper == zero => {
            DirectionStatus::ExactZero
        }
        _ if witnessed_reversal => DirectionStatus::FeasibleReversal,
        _ => DirectionStatus::Unresolved,
    };
    let negative_margin = margin.checked_neg()?;
    let materiality = match paired_interval {
        Some(interval) if interval.lower > margin => MaterialityStatus::AbovePositiveMargin,
        Some(interval) if interval.upper < negative_margin => {
            MaterialityStatus::BeyondNegativeMargin
        }
        Some(interval) if interval.lower >= negative_margin && interval.upper <= margin => {
            MaterialityStatus::WithinMargin
        }
        _ => MaterialityStatus::Unresolved,
    };
    Ok(BoundStatuses {
        feasibility: resolved.feasibility,
        direction,
        materiality,
        coverage: coverage.status(),
        proof,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoverageTarget {
    State,
    Parameter,
    IdentifiedSet,
    FuturePath,
    Distribution,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CoverageConditioning {
    Marginal,
    Conditional { event: ConditioningEventRef },
}

/// Statistical coverage promised for one set of estimated constraints (§8.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageContract {
    pub target_kind: CoverageTarget,
    pub target: CoverageTargetRef,
    pub level: Probability,
    pub conditioning: CoverageConditioning,
    pub assumptions: SamplingDependenceSpecRef,
    pub construction: JointSetConstructionRef,
    pub expiry: HalfOpenInterval,
    pub decisions: DecisionPopulationRef,
    pub temporal: CoverageRefreshPolicyRef,
}

impl CoverageContract {
    /// Content identity, so a receipt cannot name one contract and rely on another.
    pub fn reference(&self) -> Result<CoverageContractRef, ClaimError> {
        let hash = digest("fquarry.coverage-contract.v1", self)?;
        CoverageContractRef::new(&format!("coverage-contract:{}", hash.as_str()))
            .map_err(|_| ClaimError::InvalidWitness("invalid coverage contract identity"))
    }
}

/// How far the declared set covers its target (§8.4). Conditional results stay usable as such.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SetCoverageReceipt {
    ConditionalOnly {
        declared_set: AdmissibleSetRef,
        gap: CoverageGapRef,
    },
    ExactPhysical {
        declared_set: AdmissibleSetRef,
        target: CoverageTargetRef,
        proof: PhysicalScopeProofRef,
    },
    Statistical {
        declared_set: AdmissibleSetRef,
        contract: CoverageContractRef,
        witness: CoverageProofRef,
    },
}

impl SetCoverageReceipt {
    pub const fn declared_set(&self) -> &AdmissibleSetRef {
        match self {
            Self::ConditionalOnly { declared_set, .. }
            | Self::ExactPhysical { declared_set, .. }
            | Self::Statistical { declared_set, .. } => declared_set,
        }
    }

    pub const fn status(&self) -> CoverageStatus {
        match self {
            Self::ConditionalOnly { .. } => CoverageStatus::ConditionalOnly,
            Self::ExactPhysical { .. } => CoverageStatus::ExactPhysicalScope,
            Self::Statistical { .. } => CoverageStatus::JointStatisticalScope,
        }
    }
}

/// One constraint of the declared set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintEvidence {
    /// Holds exactly on the physical scope and spends no failure probability.
    Exact,
    /// Estimated interval that misses its target with this probability.
    Estimated { failure: Probability },
}

/// What is known about how the estimated constraints fail together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingDependence {
    /// Nothing: only the union bound holds.
    Arbitrary,
    /// Independent draws, as the contract's `assumptions` record witnesses.
    Independent,
}

/// A simultaneous construction offered for the estimated constraints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointConstruction {
    pub contract: CoverageContract,
    pub dependence: SamplingDependence,
    pub witness: CoverageProofRef,
}

/// Inputs to `set_coverage`, resolved by the consuming boundary.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredSetEvidence<'a> {
    pub declared_set: &'a AdmissibleSetRef,
    pub target: &'a CoverageTargetRef,
    pub constraints: &'a [ConstraintEvidence],
    pub physical_scope: Option<&'a PhysicalScopeProofRef>,
    pub joint: Option<&'a JointConstruction>,
    /// Instant of use, compared with the contract's expiry.
    pub at: PosixNanos,
    /// Gap to report when the set covers its target only conditionally.
    pub gap: &'a CoverageGapRef,
}

/// Decide how far a declared set covers its target.
///
/// Exact constraints with a physical-scope proof give exact coverage. A single estimated constraint
/// removes that, and the result stays conditional until an unexpired joint construction guarantees
/// the contract's level. A stack of marginal intervals is not such a construction.
pub fn set_coverage(set: &DeclaredSetEvidence<'_>) -> Result<SetCoverageReceipt, ClaimError> {
    if set.constraints.is_empty() {
        return Err(ClaimError::InvalidWitness(
            "a declared set needs at least one constraint",
        ));
    }
    let failures: Vec<Probability> = set
        .constraints
        .iter()
        .filter_map(|constraint| match constraint {
            ConstraintEvidence::Exact => None,
            ConstraintEvidence::Estimated { failure } => Some(*failure),
        })
        .collect();
    let conditional = SetCoverageReceipt::ConditionalOnly {
        declared_set: set.declared_set.clone(),
        gap: set.gap.clone(),
    };
    if failures.is_empty() {
        return Ok(match set.physical_scope {
            Some(proof) => SetCoverageReceipt::ExactPhysical {
                declared_set: set.declared_set.clone(),
                target: set.target.clone(),
                proof: proof.clone(),
            },
            None => conditional,
        });
    }
    let Some(joint) = set.joint else {
        return Ok(conditional);
    };
    if &joint.contract.target != set.target {
        return Err(ClaimError::InvalidWitness(
            "the coverage contract is stated for another target",
        ));
    }
    let guaranteed = joint_coverage(&failures, joint.dependence)?.lower;
    if !joint.contract.expiry.contains(set.at) || guaranteed < joint.contract.level.value() {
        return Ok(conditional);
    }
    Ok(SetCoverageReceipt::Statistical {
        declared_set: set.declared_set.clone(),
        contract: joint.contract.reference()?,
        witness: joint.witness.clone(),
    })
}

/// Fixed-point denominator for products of probabilities. Two factors of at most 2^62 stay inside
/// `u128`, and each multiplication rounds the lower end down and the upper end up.
const PRODUCT_SCALE: u128 = 1 << 62;

/// Enclose the probability that no listed failure occurs, when each has exactly its stated
/// probability. Without a dependence model the lower end is the union bound `1 - sum`, computed
/// exactly, and the upper end is the weakest single success probability.
pub fn joint_coverage(
    failures: &[Probability],
    dependence: SamplingDependence,
) -> Result<ProbabilityInterval, ClaimError> {
    let zero = ExactRatio::from_integer(0);
    let one = ExactRatio::from_integer(1);
    match dependence {
        SamplingDependence::Arbitrary => {
            let mut total = zero;
            let mut largest = zero;
            for failure in failures {
                total = total.checked_add(failure.value())?;
                largest = largest.max(failure.value());
            }
            Ok(ProbabilityInterval {
                lower: one.checked_sub(total)?.max(zero),
                upper: one.checked_sub(largest)?,
            })
        }
        SamplingDependence::Independent => {
            let (mut lower, mut upper) = (PRODUCT_SCALE, PRODUCT_SCALE);
            for failure in failures {
                let success = one.checked_sub(failure.value())?;
                let scaled = success
                    .num()
                    .unsigned_abs()
                    .checked_mul(PRODUCT_SCALE)
                    .ok_or(MoneyError::Overflow)?;
                lower = lower * (scaled / success.den()) / PRODUCT_SCALE;
                upper = (upper * scaled.div_ceil(success.den())).div_ceil(PRODUCT_SCALE);
            }
            Ok(ProbabilityInterval {
                lower: ExactRatio::new(lower.cast_signed(), PRODUCT_SCALE)?,
                upper: ExactRatio::new(upper.cast_signed(), PRODUCT_SCALE)?,
            })
        }
    }
}
