//! Schema-versioned `DecisionCard` and `EvidenceValueCriterion` owned by `fquarry-core::contract`
//! (`BD-006`, plan §27.4, `ADJ-P-4`).
//!
//! Single owner (§27.4 DESIGN):
//! `DecisionCard` and `EvidenceValueCriterion` are defined once here and consumed without
//! redefinition by `BD-054` (`INT-SLICE-004`), `BD-040`, and `fquarry-decide` (M2).
//! A `DecisionCard` carries `NoClaimFlags::FALSE` and confers ZERO side-effect authority (`ADJ-P-4`).

use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::ids::{CardId, ClaimId, EvidenceCutId, WitnessRef, WorldRef};
use crate::money::{ExactRatio, Money};

/// Canonical schema version for `DecisionCard` (§27.4).
pub const DECISION_CARD_SCHEMA_V1: &str = "fquarry.decision_card.v1";

/// Verbatim §27.4 `EvidenceValueCriterion`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EvidenceValueCriterion {
    /// Reports EVSI only when a prior interval is admitted.
    BayesExpected,
    /// Prior-free regret reduction; adversary picks state before test noise.
    MinimaxExpectedRegret,
    /// Adversary picks both state and worst realization.
    WorstRealization,
}

/// Group 1: Identity and scope (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionIdentityAndScope {
    pub card_id: CardId,
    pub world: WorldRef,
    pub owner: String,
    pub cut: EvidenceCutId,
    pub observable_basis: String,
    pub purpose: String,
    pub audience: String,
    pub expires_at: PosixNanos,
}

/// One action option listed on a `DecisionCard`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionActionOption {
    pub action_id: String,
    pub kind: String, // "proceed" | "fallback" | "evidence"
    pub stage: String,
    pub held_predicates: Vec<String>,
    pub review_trigger: String,
}

/// Group 2: Action set (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionActionSet {
    pub proceed_variants: Vec<DecisionActionOption>,
    pub safe_fallback: DecisionActionOption,
    pub evidence_options: Vec<DecisionActionOption>,
}

/// Witnessed compatible counterexample or supporting world bound to the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompatibleWorldWitness {
    pub witness_ref: WitnessRef,
    pub world_state_id: String,
    pub adverse_action_id: String,
    pub loss_or_payoff: Money,
    pub compatible_with_observations: bool,
}

/// Group 3: Evidence (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionEvidenceGroup {
    pub belief_or_set_digest: WireDigest,
    /// MUST be non-empty and compatible (`BD-054` / §27.4).
    pub compatible_witnesses: Vec<CompatibleWorldWitness>,
    pub claim_links: Vec<ClaimId>,
    pub coverage_summary: String,
    pub omissions: Vec<String>,
}

/// Group 4: Evaluation (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionEvaluationGroup {
    pub paired_delta: Option<Money>,
    pub utility_and_horizon: String,
    pub feasible: bool,
    pub no_test_worst_state_regret: Money,
    pub test_then_act_worst_state_expected_regret: Money,
    pub liquidity_and_risk_basis: String,
}

/// Group 5: Reversals (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionReversalsGroup {
    pub binding_states: Vec<String>,
    pub material_flips: Vec<String>,
    pub break_even_changes: Vec<String>,
    pub unsupported_branches: Vec<String>,
}

/// Group 6: Evidence cost (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionEvidenceCostGroup {
    /// Priced evidence request cost; omitting it renders an evidence card incomplete!
    pub cost: Option<Money>,
    pub lag_description: String,
    pub target_state: String,
    pub accuracy: ExactRatio,
    pub criterion: EvidenceValueCriterion,
    pub value_of_evidence: Money,
    pub residual_regret: Money,
}

/// Group 7: Authority (§27.4, `ADJ-P-4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionAuthorityGroup {
    pub review_or_receipt_refs: Vec<String>,
    pub proposed_plan_ref: Option<String>,
    pub permitted_scope: String,
    pub no_claim_flags: NoClaimFlags,
    /// Always `false`: a `DecisionCard` confers zero side-effect authority (`ADJ-P-4`).
    pub confers_side_effect_authority: bool,
}

/// Validation failure returned when a `DecisionCard` is incomplete or violates `ADJ-P-4`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionCardError {
    UnsupportedSchema(String),
    MissingCompatibleWitness,
    IncompatibleWitness(String),
    MissingEvidenceCost,
    SideEffectAuthorityForbidden,
    InvalidAccuracyRange,
    IncompatibleMoneyBasis,
    EmptyField(&'static str),
    InconsistentRegretReduction {
        no_test_minor: i128,
        with_test_minor: i128,
        claimed_reduction_minor: i128,
    },
}

impl fmt::Display for DecisionCardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchema(s) => write!(f, "unsupported DecisionCard schema `{s}`"),
            Self::MissingCompatibleWitness => {
                write!(f, "DecisionCard requires at least one nonempty compatible witness")
            }
            Self::IncompatibleWitness(w) => {
                write!(f, "DecisionCard witness `{w}` is not compatible with observations")
            }
            Self::MissingEvidenceCost => {
                write!(f, "DecisionCard with evidence option requires an explicit priced test cost")
            }
            Self::SideEffectAuthorityForbidden => {
                write!(f, "ADJ-P-4 violation: DecisionCard cannot confer side-effect authority")
            }
            Self::InvalidAccuracyRange => {
                write!(f, "DecisionCard evidence accuracy must lie in (0, 1]")
            }
            Self::IncompatibleMoneyBasis => {
                write!(f, "DecisionCard regret and value_of_evidence MoneyBasis do not match")
            }
            Self::EmptyField(field) => write!(f, "DecisionCard field `{field}` must be non-empty"),
            Self::InconsistentRegretReduction {
                no_test_minor,
                with_test_minor,
                claimed_reduction_minor,
            } => write!(
                f,
                "regret reduction mismatch: ({no_test_minor} - {with_test_minor}) != {claimed_reduction_minor}"
            ),
        }
    }
}

impl std::error::Error for DecisionCardError {}

/// Single canonical schema-versioned `DecisionCard` owned by `fquarry-core::contract` (§27.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionCard {
    pub schema: String,
    pub identity_and_scope: DecisionIdentityAndScope,
    pub action_set: DecisionActionSet,
    pub evidence: DecisionEvidenceGroup,
    pub evaluation: DecisionEvaluationGroup,
    pub reversals: DecisionReversalsGroup,
    pub evidence_cost: DecisionEvidenceCostGroup,
    pub authority: DecisionAuthorityGroup,
}

impl DecisionCard {
    /// Validate completeness, compatible non-empty witnesses, explicit evidence cost,
    /// regret-reduction arithmetic, and `ADJ-P-4` zero side-effect authority.
    pub fn validate(&self) -> Result<(), DecisionCardError> {
        if self.schema != DECISION_CARD_SCHEMA_V1 {
            return Err(DecisionCardError::UnsupportedSchema(self.schema.clone()));
        }
        if self.identity_and_scope.owner.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("identity_and_scope.owner"));
        }
        if self.identity_and_scope.purpose.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("identity_and_scope.purpose"));
        }
        if self.action_set.proceed_variants.is_empty() {
            return Err(DecisionCardError::EmptyField("action_set.proceed_variants"));
        }
        if self.action_set.safe_fallback.action_id.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("action_set.safe_fallback.action_id"));
        }
        if self.evidence.compatible_witnesses.is_empty() {
            return Err(DecisionCardError::MissingCompatibleWitness);
        }
        for w in &self.evidence.compatible_witnesses {
            if !w.compatible_with_observations {
                return Err(DecisionCardError::IncompatibleWitness(
                    w.world_state_id.clone(),
                ));
            }
            if w.world_state_id.trim().is_empty() {
                return Err(DecisionCardError::EmptyField(
                    "evidence.compatible_witnesses.world_state_id",
                ));
            }
        }
        if !self.action_set.evidence_options.is_empty() && self.evidence_cost.cost.is_none() {
            return Err(DecisionCardError::MissingEvidenceCost);
        }
        if self.evidence_cost.accuracy <= ExactRatio::from_integer(0)
            || self.evidence_cost.accuracy > ExactRatio::from_integer(1)
        {
            return Err(DecisionCardError::InvalidAccuracyRange);
        }
        if self.authority.confers_side_effect_authority {
            return Err(DecisionCardError::SideEffectAuthorityForbidden);
        }
        // Note: `NoClaimFlags` is zero-sized and unconditionally false by type construction (`ADR-SURF-02`).
        // Check exact regret reduction consistency and MoneyBasis compatibility for MinimaxExpectedRegret cards.
        if self.evidence_cost.criterion == EvidenceValueCriterion::MinimaxExpectedRegret {
            let no_test = &self.evaluation.no_test_worst_state_regret;
            let with_test = &self.evaluation.test_then_act_worst_state_expected_regret;
            let voe = &self.evidence_cost.value_of_evidence;
            if no_test.basis() != with_test.basis() || no_test.basis() != voe.basis() {
                return Err(DecisionCardError::IncompatibleMoneyBasis);
            }
            let Some(expected_reduction) =
                no_test.minor_units().checked_sub(with_test.minor_units())
            else {
                return Err(DecisionCardError::InconsistentRegretReduction {
                    no_test_minor: no_test.minor_units(),
                    with_test_minor: with_test.minor_units(),
                    claimed_reduction_minor: voe.minor_units(),
                });
            };
            if expected_reduction != voe.minor_units() {
                return Err(DecisionCardError::InconsistentRegretReduction {
                    no_test_minor: no_test.minor_units(),
                    with_test_minor: with_test.minor_units(),
                    claimed_reduction_minor: voe.minor_units(),
                });
            }
        }
        Ok(())
    }
}
