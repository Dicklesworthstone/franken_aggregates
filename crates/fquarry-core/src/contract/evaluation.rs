//! Evaluation designs and the evidence each one admits (BD-006, plan §24.4, INV-STUDY-2).
//!
//! An evaluation declares one design and links evidence of that same design. A paired simulator
//! contrast, a concordance, a randomized trial and a quasi-experiment support different claims, so
//! evidence of one design never stands in for another. These types carry the declaration and its
//! references. They run no study and grant no causal credit.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::identity::{EffectiveInterval, PrincipalRoleRef};
pub use crate::data_contract::rights::SupportScopeRef;
use crate::ids::opaque_ids;
use crate::refusal::RefusalCode;

pub const FQUARRY_REF_461: &str = RefusalCode::Ref461.as_str();

opaque_ids! {
    /// Paired simulator scenarios that differ only in the policy under test.
    ScenarioPairSpecRef,
    /// Frozen design of a read-only observational comparison.
    ObservationDesignRef,
    /// Card holding the causal evidence of a trial or quasi-experiment.
    CausalEvidenceCardRef,
    /// Treatment whose effect is estimated.
    InterventionId,
    /// Assignment mechanism, or the instrument that replaces it.
    AssignmentSpecRef,
    /// Interference between units: shared queue, loader or inventory carryover.
    InterferenceSpecRef,
    /// Definition of the untreated outcome.
    CounterfactualDefRef,
    /// Information the study must deliver before its result is read.
    InformationTargetRef,
}

/// How an evaluation compares outcomes (§24.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EvaluationDesign {
    SimulatorPairedContrast,
    ObservationalConcordance,
    OperatorRandomizedTrial,
    QualifiedQuasiExperiment,
}

/// Evidence for one design (§24.4). The variant is the design.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EvaluationEvidence {
    SimulatorPairedContrast(ScenarioPairSpecRef),
    ObservationalConcordance(ObservationDesignRef),
    OperatorRandomizedTrial(CausalEvidenceCardRef),
    QualifiedQuasiExperiment(CausalEvidenceCardRef),
}

impl EvaluationEvidence {
    pub const fn design(&self) -> EvaluationDesign {
        match self {
            Self::SimulatorPairedContrast(_) => EvaluationDesign::SimulatorPairedContrast,
            Self::ObservationalConcordance(_) => EvaluationDesign::ObservationalConcordance,
            Self::OperatorRandomizedTrial(_) => EvaluationDesign::OperatorRandomizedTrial,
            Self::QualifiedQuasiExperiment(_) => EvaluationDesign::QualifiedQuasiExperiment,
        }
    }
}

/// A declared design together with evidence of that design. Neither the constructor nor the decoder
/// accepts evidence of another design.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawDeclaredEvaluation")]
pub struct DeclaredEvaluation {
    design: EvaluationDesign,
    evidence: EvaluationEvidence,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDeclaredEvaluation {
    design: EvaluationDesign,
    evidence: EvaluationEvidence,
}

impl TryFrom<RawDeclaredEvaluation> for DeclaredEvaluation {
    type Error = EvaluationMismatch;

    fn try_from(raw: RawDeclaredEvaluation) -> Result<Self, Self::Error> {
        Self::new(raw.design, raw.evidence)
    }
}

impl DeclaredEvaluation {
    pub fn new(
        design: EvaluationDesign,
        evidence: EvaluationEvidence,
    ) -> Result<Self, EvaluationMismatch> {
        let supplied = evidence.design();
        if supplied != design {
            return Err(EvaluationMismatch {
                declared: design,
                supplied,
            });
        }
        Ok(Self { design, evidence })
    }

    pub const fn design(&self) -> EvaluationDesign {
        self.design
    }

    pub const fn evidence(&self) -> &EvaluationEvidence {
        &self.evidence
    }
}

/// The linked evidence has another design than the evaluation declares (FQUARRY-REF-461, exit 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvaluationMismatch {
    pub declared: EvaluationDesign,
    pub supplied: EvaluationDesign,
}

impl EvaluationMismatch {
    pub const fn code(&self) -> &'static str {
        FQUARRY_REF_461
    }

    pub const fn exit_code(&self) -> u8 {
        3
    }
}

impl fmt::Display for EvaluationMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{FQUARRY_REF_461}: the evaluation declares {:?}, but its evidence is {:?}",
            self.declared, self.supplied
        )
    }
}

impl std::error::Error for EvaluationMismatch {}

/// What one treated or untreated observation is (§24.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ExperimentalUnitKind {
    Shift,
    Day,
    LoaderBlock,
    Campaign,
}

/// Frozen estimand for a real-world operating question (§24.4). Decoding it admits no study.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimandAdmission {
    pub intervention: InterventionId,
    pub authority: PrincipalRoleRef,
    pub unit: ExperimentalUnitKind,
    pub horizon: EffectiveInterval,
    pub assignment_or_instrument: AssignmentSpecRef,
    pub interference_model: InterferenceSpecRef,
    pub counterfactual: CounterfactualDefRef,
    pub coverage: SupportScopeRef,
    pub info_target: InformationTargetRef,
}
