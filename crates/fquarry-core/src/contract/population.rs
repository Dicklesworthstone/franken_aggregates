//! Counted-population references and totals under an unresolved alias (BD-006, plan §8.4,
//! INV-CLAIM-3, G-MEAS-1).
//!
//! A proven double count refuses. An alias nobody could resolve does not: the total is then known
//! only between the case where the two names are one activity and the case where they are two, and
//! the answer says so.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::envelope::DegradeReason;
use serde::{Deserialize, Serialize};

use super::identity::SupportMappingId;
use super::{
    ClaimError, ClaimScope, CountedActivityId, EvidenceClass, FQUARRY_REF_101, KnowledgeState,
    PopulationGrain, PopulationManifest, QuantityClaim, Representation, ResolvedPopulation,
    RestrictionId, SourceRecordId, SumRecipe, aggregate_quantities,
};
use crate::money::ExactRatio;
use crate::time::EvidenceCut;
use crate::units::Qty;

/// Why the members of a population may be added (§8.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum PopulationResolution {
    Disjoint,
    ReconciledAllocation { mapping: SupportMappingId },
    UnresolvedAlias,
}

/// Reference to a counted population by the digest of its members (§8.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountedPopulationRef {
    pub grain: PopulationGrain,
    pub members_digest: WireDigest,
    pub resolution: PopulationResolution,
}

impl CountedPopulationRef {
    /// Resolve the members. A population with an unresolved alias has no single additive total, so
    /// it never becomes a `ResolvedPopulation` (FQUARRY-REF-201, exit 3).
    pub fn resolve(&self, manifest: PopulationManifest) -> Result<ResolvedPopulation, ClaimError> {
        if self.resolution == PopulationResolution::UnresolvedAlias {
            return Err(ClaimError::NoNumericRepresentation);
        }
        if manifest.grain != self.grain {
            return Err(ClaimError::IncompatibleScope);
        }
        manifest.resolve(&self.members_digest)
    }
}

impl ResolvedPopulation {
    /// Resolution already established one active revision per activity, so the members are disjoint.
    pub fn reference(&self) -> CountedPopulationRef {
        CountedPopulationRef {
            grain: self.manifest.grain,
            members_digest: self.members_digest.clone(),
            resolution: PopulationResolution::Disjoint,
        }
    }
}

/// Two activity names that the evidence reader could neither merge nor tell apart.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ActivityAlias {
    first: CountedActivityId,
    second: CountedActivityId,
    record: SourceRecordId,
}

impl ActivityAlias {
    /// `record` is the evidence that raised the question without answering it.
    pub fn new(
        a: CountedActivityId,
        b: CountedActivityId,
        record: SourceRecordId,
    ) -> Result<Self, ClaimError> {
        if a == b {
            return Err(ClaimError::InvalidWitness(
                "an alias needs two different activity names",
            ));
        }
        let (first, second) = if a < b { (a, b) } else { (b, a) };
        Ok(Self {
            first,
            second,
            record,
        })
    }
}

/// Total whose aliased activities may be one or two.
#[derive(Clone, PartialEq, Eq)]
pub struct AliasedTotal {
    /// The sum if every alias turns out to join two different activities.
    all_distinct: QuantityClaim,
    lower: Qty,
    unaffected: Option<Qty>,
    aliases: BTreeSet<ActivityAlias>,
}

/// Outcome of adding claims while some aliases are open.
#[derive(Clone, PartialEq, Eq)]
pub enum QuantityTotal {
    Complete(Box<QuantityClaim>),
    Bounded(Box<AliasedTotal>),
}

/// Neither variant prints its content: it may be restricted, and `project_at_cut` is the exit.
impl fmt::Debug for QuantityTotal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Complete(_) => "QuantityTotal::Complete(..)",
            Self::Bounded(_) => "QuantityTotal::Bounded(..)",
        })
    }
}

/// What a reader may see of a `QuantityTotal`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TotalProjection {
    pub state: KnowledgeState,
    /// The total. Absent while an alias is open, so a bound is never read as a total.
    pub value: Option<Qty>,
    /// Sum over the inputs that no open alias touches.
    pub unaffected: Option<Qty>,
    pub lower: Option<Qty>,
    pub upper: Option<Qty>,
    pub population: Option<CountedPopulationRef>,
    pub evidence: Option<EvidenceClass>,
    pub reasons: Vec<DegradeReason>,
}

impl TotalProjection {
    /// 0, or 4 when an open alias leaves only a bounded total. A withheld projection has no reason
    /// to report and looks the same in both cases.
    pub fn exit_code(&self) -> u8 {
        if self.reasons.is_empty() { 0 } else { 4 }
    }
}

/// Add claims while some of their activities may be the same one under two names.
///
/// Every check of `aggregate_quantities` still applies, so a proven double count refuses with
/// FQUARRY-REF-101. An alias that joins two activities of this population bounds the total instead.
/// Aliases about activities outside the population do not affect it.
pub fn aggregate_with_aliases(
    recipe: &SumRecipe,
    inputs: &[&QuantityClaim],
    aliases: &[ActivityAlias],
) -> Result<QuantityTotal, ClaimError> {
    let all_distinct = aggregate_quantities(recipe, inputs)?;
    let mut amounts = Vec::with_capacity(inputs.len());
    let mut owner = BTreeMap::new();
    for (index, input) in inputs.iter().enumerate() {
        let Representation::Numeric {
            quantity,
            population,
        } = &input.content.representation
        else {
            return Err(ClaimError::NoNumericRepresentation);
        };
        amounts.push((*quantity, population.members().len() == 1));
        for member in population.members() {
            owner.insert(&member.activity, index);
        }
    }

    // Join the inputs that an open alias connects. `group[i]` labels the component of input `i`.
    let mut group: Vec<usize> = (0..inputs.len()).collect();
    let mut touched = BTreeSet::new();
    let mut open = BTreeSet::new();
    for alias in aliases {
        let (Some(&a), Some(&b)) = (owner.get(&alias.first), owner.get(&alias.second)) else {
            continue;
        };
        open.insert(alias.clone());
        touched.extend([a, b]);
        let (keep, merge) = (group[a], group[b]);
        for label in &mut group {
            if *label == merge {
                *label = keep;
            }
        }
    }
    if open.is_empty() {
        return Ok(QuantityTotal::Complete(Box::new(all_distinct)));
    }

    let zero = Qty::with_basis(ExactRatio::from_integer(0), recipe.scope.basis);
    let mut unaffected = None;
    let mut smallest: BTreeMap<usize, Qty> = BTreeMap::new();
    for (index, (quantity, single_member)) in amounts.into_iter().enumerate() {
        if !touched.contains(&index) {
            unaffected = Some(unaffected.unwrap_or(zero).checked_add(quantity)?);
            continue;
        }
        // At least one input of a component is real. An input that sums several activities does not
        // say how much belongs to the aliased one, so it guarantees nothing beyond zero.
        let guaranteed = if single_member { quantity } else { zero };
        smallest
            .entry(group[index])
            .and_modify(|least| {
                if guaranteed.amount() < least.amount() {
                    *least = guaranteed;
                }
            })
            .or_insert(guaranteed);
    }
    let mut lower = unaffected.unwrap_or(zero);
    for least in smallest.into_values() {
        lower = lower.checked_add(least)?;
    }
    Ok(QuantityTotal::Bounded(Box::new(AliasedTotal {
        all_distinct,
        lower,
        unaffected,
        aliases: open,
    })))
}

impl QuantityTotal {
    /// Same visibility, scope and cut rules as `QuantityClaim::project_at_cut`.
    pub fn project_at_cut(
        &self,
        scope: &ClaimScope,
        cut: &EvidenceCut,
        granted: &BTreeSet<RestrictionId>,
    ) -> Result<TotalProjection, ClaimError> {
        let (claim, bounded) = match self {
            Self::Complete(claim) => (claim.as_ref(), None),
            Self::Bounded(total) => (&total.all_distinct, Some(total.as_ref())),
        };
        let full = claim.project_at_cut(scope, cut, granted)?;
        let mut projection = TotalProjection {
            state: full.state,
            value: full.value,
            unaffected: None,
            lower: None,
            upper: None,
            population: None,
            evidence: full.evidence,
            reasons: Vec::new(),
        };
        let (
            Some(sum),
            Representation::Numeric {
                population: members,
                ..
            },
        ) = (full.value, &claim.content.representation)
        else {
            return Ok(projection);
        };
        let mut population = members.reference();
        if let Some(total) = bounded {
            population.resolution = PopulationResolution::UnresolvedAlias;
            projection.state = KnowledgeState::Estimated;
            projection.value = None;
            projection.unaffected = total.unaffected;
            projection.lower = Some(total.lower);
            projection.upper = Some(sum);
            projection.reasons = total
                .aliases
                .iter()
                .map(|alias| DegradeReason {
                    code: FQUARRY_REF_101.to_owned(),
                    summary: format!(
                        "unresolved alias: `{}` and `{}` may be one activity, and record `{}` does \
                         not settle it; the total for support `{}` at cut `{}` is bounded, not exact",
                        alias.first.as_str(),
                        alias.second.as_str(),
                        alias.record.as_str(),
                        scope.support,
                        scope.cut,
                    ),
                })
                .collect();
        }
        projection.population = Some(population);
        Ok(projection)
    }
}
