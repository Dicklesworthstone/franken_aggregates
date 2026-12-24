//! A claim whose value is one name out of a closed list, such as the class that a state gives an aggregate or what
//! the rule of a contract says of a lot (plan §8.4). It has no basis and no counted population, so it cannot enter a
//! sum, and it does not say how probable any name is.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::{
    CalibrationStatus, CategoryId, CategoryListId, ClaimError, EvidenceClass, KnowledgeState,
    MeasurandFamily, MeasurandId, MissingValue, RestrictionId, SourceEvidence, SourceRecordId,
    ValueState, WorldRef, digest, require_cut,
};
use crate::ids::{ClaimId, EvidenceCutId, MethodEditionId, SupportId};
use crate::time::EvidenceCut;

/// Every name that the publisher or the rule can give.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryList {
    pub id: CategoryListId,
    pub names: BTreeSet<CategoryId>,
}

/// A name together with its list: class `A` of one agency is not class `A` of another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Category {
    pub list: CategoryListId,
    pub name: CategoryId,
}

/// What a category claim is about. Unlike a `ClaimScope` it names no flow and no basis of mass.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryScope {
    pub world: WorldRef,
    pub measurand: MeasurandId,
    pub family: MeasurandFamily,
    pub method_edition: MethodEditionId,
    pub support: SupportId,
    pub cut: EvidenceCutId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
enum Representation {
    Category {
        list: CategoryList,
        name: CategoryId,
    },
    Missing(MissingValue),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Content {
    scope: CategoryScope,
    representation: Representation,
    knowledge: KnowledgeState,
    evidence: EvidenceClass,
    restrictions: BTreeSet<RestrictionId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    calibration: Option<CalibrationStatus>,
    source: SourceRecordId,
}

/// Like a `QuantityClaim`, it is made only by its checked constructors and leaves only through its projection.
#[derive(Clone, PartialEq, Eq)]
pub struct CategoryClaim {
    id: ClaimId,
    content: Content,
}

impl fmt::Debug for CategoryClaim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CategoryClaim").finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CategoryProjection {
    pub id: Option<ClaimId>,
    pub value: Option<Category>,
    pub state: KnowledgeState,
    pub evidence: Option<EvidenceClass>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibration: Option<CalibrationStatus>,
}

impl CategoryClaim {
    pub fn named(
        scope: CategoryScope,
        list: CategoryList,
        name: CategoryId,
        evidence: SourceEvidence,
        state: ValueState,
    ) -> Result<Self, ClaimError> {
        if !list.names.contains(&name) {
            return Err(ClaimError::InvalidWitness(
                "the category is not in its closed list",
            ));
        }
        let knowledge = match state {
            ValueState::Known => KnowledgeState::Known,
            ValueState::Estimated => KnowledgeState::Estimated,
        };
        let representation = Representation::Category { list, name };
        Self::checked(scope, representation, knowledge, evidence)
    }

    /// An absence record (A0 to A4) belongs to a search for a mass, so it is refused here.
    pub fn without_value(
        scope: CategoryScope,
        missing: MissingValue,
        evidence: SourceEvidence,
    ) -> Result<Self, ClaimError> {
        if matches!(missing, MissingValue::Absence(_)) {
            return Err(ClaimError::InvalidWitness(
                "an absence record has the scope of a mass and says nothing of a category",
            ));
        }
        let knowledge = missing.state(None);
        Self::checked(scope, Representation::Missing(missing), knowledge, evidence)
    }

    fn checked(
        scope: CategoryScope,
        representation: Representation,
        knowledge: KnowledgeState,
        evidence: SourceEvidence,
    ) -> Result<Self, ClaimError> {
        evidence.check_calibration()?;
        let content = Content {
            scope,
            representation,
            knowledge,
            evidence: evidence.class,
            restrictions: evidence.restrictions,
            calibration: evidence.calibration,
            source: evidence.record,
        };
        let hash = digest("fquarry.category-claim.v1", &content)?;
        let id = ClaimId::new(&format!("claim:{}", hash.as_str()))
            .map_err(|_| ClaimError::InvalidWitness("invalid claim identity"))?;
        Ok(Self { id, content })
    }

    pub fn id(&self) -> &ClaimId {
        &self.id
    }

    /// The same rules of visibility, scope and cut as `QuantityClaim::project_at_cut`.
    pub fn project_at_cut(
        &self,
        scope: &CategoryScope,
        cut: &EvidenceCut,
        granted: &BTreeSet<RestrictionId>,
    ) -> Result<CategoryProjection, ClaimError> {
        let content = &self.content;
        if !content.restrictions.is_subset(granted) || content.knowledge == KnowledgeState::Redacted
        {
            return Ok(CategoryProjection {
                id: None,
                value: None,
                state: KnowledgeState::Redacted,
                evidence: None,
                calibration: None,
            });
        }
        if &content.scope != scope {
            return Err(ClaimError::IncompatibleScope);
        }
        require_cut(&scope.world, &scope.cut, cut)?;
        let value = match &content.representation {
            Representation::Category { list, name } => Some(Category {
                list: list.id.clone(),
                name: name.clone(),
            }),
            Representation::Missing(_) => None,
        };
        Ok(CategoryProjection {
            id: Some(self.id.clone()),
            value,
            state: content.knowledge,
            evidence: Some(content.evidence),
            calibration: content.calibration.clone(),
        })
    }
}
