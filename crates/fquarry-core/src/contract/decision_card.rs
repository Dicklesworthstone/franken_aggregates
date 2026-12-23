//! Schema-versioned `DecisionCard` and `EvidenceValueCriterion` owned by `fquarry-core::contract`
//! (`BD-006`, plan §27.4, `ADJ-P-4`).
//!
//! Single owner (§27.4 DESIGN):
//! `DecisionCard` and `EvidenceValueCriterion` are defined once here and consumed without
//! redefinition by `BD-054` (`INT-SLICE-004`), `BD-040`, and `fquarry-decide` (M2).
//! A `DecisionCard` carries `NoClaimFlags::FALSE` and confers ZERO side-effect authority (`ADJ-P-4`).

use std::collections::BTreeSet;
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::ids::{CardId, ClaimId, EvidenceCutId, WitnessRef, WorldRef, opaque_ids};
use crate::money::{ExactRatio, Money};

/// Canonical schema version for `DecisionCard` (§27.4).
pub const DECISION_CARD_SCHEMA_V1: &str = "fquarry.decision_card.v1";

opaque_ids! {
    /// Admitted prior interval behind an expected value of sample information (§27.4).
    PriorIntervalRef,
    /// Plan of record that a card proposes (§27.4). The plan itself lives with its owner.
    PlanOfRecordRef,
    /// Existing review or receipt that a card points to (§27.4). It is never its body.
    ReviewReceiptRef,
}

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
    /// Present exactly when `value_of_evidence` is an expected value under a prior.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prior_interval: Option<PriorIntervalRef>,
    pub value_of_evidence: Money,
    pub residual_regret: Money,
}

/// What a stated evidence value is. One kind never stands in for the other (§27.4, G-DEC-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatedEvidenceValue {
    /// Expected value of sample information: an average over states, so it needs a prior.
    Evsi {
        value: Money,
        prior: Option<PriorIntervalRef>,
    },
    /// Reduction of worst-state regret: needs no prior and names none.
    RegretReduction { value: Money },
}

impl DecisionEvidenceCostGroup {
    /// Build an evidence-cost entry whose value fits its criterion.
    pub fn new(
        cost: Option<Money>,
        lag_description: String,
        target_state: String,
        accuracy: ExactRatio,
        criterion: Option<EvidenceValueCriterion>,
        stated: StatedEvidenceValue,
        residual_regret: Money,
    ) -> Result<Self, DecisionCardError> {
        let criterion = criterion.ok_or(DecisionCardError::MissingCriterion)?;
        let bayes = criterion == EvidenceValueCriterion::BayesExpected;
        let (prior_interval, value_of_evidence) = match stated {
            StatedEvidenceValue::Evsi { value, prior } if bayes => {
                let prior = prior.ok_or(DecisionCardError::MissingPriorInterval)?;
                (Some(prior), value)
            }
            StatedEvidenceValue::RegretReduction { value } if !bayes => (None, value),
            StatedEvidenceValue::Evsi { .. } => {
                return Err(DecisionCardError::EvsiOutsideBayes(criterion));
            }
            StatedEvidenceValue::RegretReduction { .. } => {
                return Err(DecisionCardError::RegretReductionUnderBayes);
            }
        };
        Ok(Self {
            cost,
            lag_description,
            target_state,
            accuracy,
            criterion,
            prior_interval,
            value_of_evidence,
            residual_regret,
        })
    }
}

/// Group 7: Authority (§27.4, `ADJ-P-4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionAuthorityGroup {
    pub review_or_receipt_refs: Vec<ReviewReceiptRef>,
    pub proposed_plan_ref: Option<PlanOfRecordRef>,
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
    UnknownAdverseAction(String),
    MissingEvidenceCost,
    SideEffectAuthorityForbidden,
    InvalidAccuracyRange,
    MissingCriterion,
    MissingPriorInterval,
    EvsiOutsideBayes(EvidenceValueCriterion),
    RegretReductionUnderBayes,
    IncompatibleMoneyBasis,
    NegativeRegretOrCost(&'static str),
    EmptyField(&'static str),
    InconsistentResidualRegret {
        expected_minor: i128,
        claimed_minor: i128,
    },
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
                write!(
                    f,
                    "DecisionCard requires at least one nonempty compatible witness"
                )
            }
            Self::IncompatibleWitness(w) => {
                write!(
                    f,
                    "DecisionCard witness `{w}` is not compatible with observations"
                )
            }
            Self::UnknownAdverseAction(a) => {
                write!(
                    f,
                    "DecisionCard witness adverse_action_id `{a}` is not declared in action_set"
                )
            }
            Self::MissingEvidenceCost => {
                write!(
                    f,
                    "DecisionCard with evidence option requires an explicit priced test cost"
                )
            }
            Self::SideEffectAuthorityForbidden => {
                write!(
                    f,
                    "ADJ-P-4 violation: DecisionCard cannot confer side-effect authority"
                )
            }
            Self::InvalidAccuracyRange => {
                write!(f, "DecisionCard evidence accuracy must lie in (0, 1]")
            }
            Self::MissingCriterion => {
                write!(f, "a DecisionCard evidence value needs its criterion")
            }
            Self::MissingPriorInterval => write!(
                f,
                "an expected value of sample information needs an admitted prior interval"
            ),
            Self::EvsiOutsideBayes(criterion) => write!(
                f,
                "{criterion:?} uses no prior and cannot state an expected value of information"
            ),
            Self::RegretReductionUnderBayes => write!(
                f,
                "BayesExpected states an expected value of information, not a regret reduction"
            ),
            Self::IncompatibleMoneyBasis => {
                write!(
                    f,
                    "DecisionCard MoneyBasis mismatch across regret, cost, witness, or delta fields"
                )
            }
            Self::NegativeRegretOrCost(field) => {
                write!(f, "DecisionCard `{field}` must be non-negative")
            }
            Self::EmptyField(field) => write!(f, "DecisionCard field `{field}` must be non-empty"),
            Self::InconsistentResidualRegret {
                expected_minor,
                claimed_minor,
            } => write!(
                f,
                "residual_regret mismatch: expected {expected_minor}, claimed {claimed_minor}"
            ),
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
    /// Validate completeness, compatible non-empty witnesses bound to declared actions,
    /// explicit non-negative evidence cost, unified `MoneyBasis`, residual-regret &
    /// regret-reduction consistency, and `ADJ-P-4` zero side-effect authority.
    pub fn validate(&self) -> Result<(), DecisionCardError> {
        if self.schema != DECISION_CARD_SCHEMA_V1 {
            return Err(DecisionCardError::UnsupportedSchema(self.schema.clone()));
        }
        if self.identity_and_scope.owner.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("identity_and_scope.owner"));
        }
        if self.identity_and_scope.observable_basis.trim().is_empty() {
            return Err(DecisionCardError::EmptyField(
                "identity_and_scope.observable_basis",
            ));
        }
        if self.identity_and_scope.purpose.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("identity_and_scope.purpose"));
        }
        if self.identity_and_scope.audience.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("identity_and_scope.audience"));
        }
        if self.action_set.proceed_variants.is_empty() {
            return Err(DecisionCardError::EmptyField("action_set.proceed_variants"));
        }
        if self.action_set.safe_fallback.action_id.trim().is_empty() {
            return Err(DecisionCardError::EmptyField(
                "action_set.safe_fallback.action_id",
            ));
        }
        let mut declared_actions = BTreeSet::new();
        declared_actions.insert(self.action_set.safe_fallback.action_id.as_str());
        for opt in &self.action_set.proceed_variants {
            if opt.action_id.trim().is_empty() {
                return Err(DecisionCardError::EmptyField(
                    "action_set.proceed_variants.action_id",
                ));
            }
            declared_actions.insert(opt.action_id.as_str());
        }
        for opt in &self.action_set.evidence_options {
            if opt.action_id.trim().is_empty() {
                return Err(DecisionCardError::EmptyField(
                    "action_set.evidence_options.action_id",
                ));
            }
            declared_actions.insert(opt.action_id.as_str());
        }
        if self.evidence.compatible_witnesses.is_empty() {
            return Err(DecisionCardError::MissingCompatibleWitness);
        }
        if self.evidence.claim_links.is_empty() {
            return Err(DecisionCardError::EmptyField("evidence.claim_links"));
        }
        if self.evidence.coverage_summary.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("evidence.coverage_summary"));
        }
        if self.authority.permitted_scope.trim().is_empty() {
            return Err(DecisionCardError::EmptyField("authority.permitted_scope"));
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
            if w.adverse_action_id.trim().is_empty() {
                return Err(DecisionCardError::EmptyField(
                    "evidence.compatible_witnesses.adverse_action_id",
                ));
            }
            if !declared_actions.contains(w.adverse_action_id.as_str()) {
                return Err(DecisionCardError::UnknownAdverseAction(
                    w.adverse_action_id.clone(),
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

        // Enforce unified MoneyBasis and non-negative regrets/cost across ALL criteria.
        let no_test = &self.evaluation.no_test_worst_state_regret;
        let with_test = &self.evaluation.test_then_act_worst_state_expected_regret;
        let voe = &self.evidence_cost.value_of_evidence;
        let residual = &self.evidence_cost.residual_regret;
        let base = no_test.basis();
        if with_test.basis() != base || voe.basis() != base || residual.basis() != base {
            return Err(DecisionCardError::IncompatibleMoneyBasis);
        }
        if let Some(ref cost) = self.evidence_cost.cost {
            if cost.basis() != base {
                return Err(DecisionCardError::IncompatibleMoneyBasis);
            }
            if cost.minor_units() < 0 {
                return Err(DecisionCardError::NegativeRegretOrCost(
                    "evidence_cost.cost",
                ));
            }
        }
        if let Some(ref delta) = self.evaluation.paired_delta
            && delta.basis() != base
        {
            return Err(DecisionCardError::IncompatibleMoneyBasis);
        }
        for w in &self.evidence.compatible_witnesses {
            if w.loss_or_payoff.basis() != base {
                return Err(DecisionCardError::IncompatibleMoneyBasis);
            }
        }
        if no_test.minor_units() < 0 {
            return Err(DecisionCardError::NegativeRegretOrCost(
                "evaluation.no_test_worst_state_regret",
            ));
        }
        if with_test.minor_units() < 0 {
            return Err(DecisionCardError::NegativeRegretOrCost(
                "evaluation.test_then_act_worst_state_expected_regret",
            ));
        }
        if residual.minor_units() != with_test.minor_units() {
            return Err(DecisionCardError::InconsistentResidualRegret {
                expected_minor: with_test.minor_units(),
                claimed_minor: residual.minor_units(),
            });
        }

        // An expected value names its prior, and a prior-free criterion names none (G-DEC-1).
        let criterion = self.evidence_cost.criterion;
        let bayes = criterion == EvidenceValueCriterion::BayesExpected;
        if bayes && self.evidence_cost.prior_interval.is_none() {
            return Err(DecisionCardError::MissingPriorInterval);
        }
        if !bayes && self.evidence_cost.prior_interval.is_some() {
            return Err(DecisionCardError::EvsiOutsideBayes(criterion));
        }

        // Note: `NoClaimFlags` is zero-sized and unconditionally false by type construction (`ADR-SURF-02`).
        // Enforce exact regret-reduction arithmetic for both regret criteria (MinimaxExpectedRegret & WorstRealization).
        if matches!(
            self.evidence_cost.criterion,
            EvidenceValueCriterion::MinimaxExpectedRegret
                | EvidenceValueCriterion::WorstRealization
        ) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{SimRunId, SimWorldId};
    use crate::money::{
        Currency, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention, MoneyBasis,
        PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis,
    };

    fn test_basis(period: &str, freight: FreightResponsibility) -> MoneyBasis {
        MoneyBasis::new(
            FaUnitRef::new("USD", "2026.1").unwrap(),
            Currency::new("USD").unwrap(),
            2,
            PosixNanos(1_780_000_000_000_000_000),
            period,
            PriceBasis {
                freight,
                freight_adjustment: FreightAdjustment::Unadjusted,
                perimeter: PricePerimeter::Reported,
                mix: MixConvention::Observed,
                rebates: RebateBasis::Net,
                tax: TaxBasis::Exclusive,
            },
        )
        .unwrap()
        .with_rounding_policy(RoundingPolicy::HalfEven)
    }

    fn valid_ka_agg_26_card() -> DecisionCard {
        let mb = test_basis("2026-05", FreightResponsibility::Delivered);
        let usd = |dollars: i128| Money::from_minor_units(mb.clone(), dollars * 100);
        DecisionCard {
            schema: DECISION_CARD_SCHEMA_V1.to_owned(),
            identity_and_scope: DecisionIdentityAndScope {
                card_id: CardId::new("card:test:ka-agg-26").unwrap(),
                world: WorldRef::Sim(
                    SimRunId::new("sim:test").unwrap(),
                    SimWorldId::new("world:test").unwrap(),
                ),
                owner: "operator:quarry-mgr".into(),
                cut: EvidenceCutId::new("cut:test").unwrap(),
                observable_basis: "KA-AGG-26 two-state {H, L}".into(),
                purpose: "unit test".into(),
                audience: "verifier".into(),
                expires_at: PosixNanos(1_798_761_600_000_000_000),
            },
            action_set: DecisionActionSet {
                proceed_variants: vec![DecisionActionOption {
                    action_id: "proceed".into(),
                    kind: "proceed".into(),
                    stage: "M0".into(),
                    held_predicates: vec!["state==H".into()],
                    review_trigger: "state==L loses $1,200".into(),
                }],
                safe_fallback: DecisionActionOption {
                    action_id: "fallback".into(),
                    kind: "fallback".into(),
                    stage: "M0".into(),
                    held_predicates: vec!["payoff==$0".into()],
                    review_trigger: "forgoes $200".into(),
                },
                evidence_options: vec![DecisionActionOption {
                    action_id: "test-then-act".into(),
                    kind: "evidence".into(),
                    stage: "M0".into(),
                    held_predicates: vec!["95pct_test_$50".into()],
                    review_trigger: "saves $90 regret".into(),
                }],
            },
            evidence: DecisionEvidenceGroup {
                belief_or_set_digest: WireDigest::parse_hex(&"a".repeat(64)).unwrap(),
                compatible_witnesses: vec![CompatibleWorldWitness {
                    witness_ref: WitnessRef::new("wit:ka-agg-26:L").unwrap(),
                    world_state_id: "L".into(),
                    adverse_action_id: "proceed".into(),
                    loss_or_payoff: usd(-1_200),
                    compatible_with_observations: true,
                }],
                claim_links: vec![ClaimId::new("claim:ka-agg-26:payoffs").unwrap()],
                coverage_summary: "Complete over {H, L}".into(),
                omissions: vec![],
            },
            evaluation: DecisionEvaluationGroup {
                paired_delta: Some(usd(90)),
                utility_and_horizon: "single-decision USD".into(),
                feasible: true,
                no_test_worst_state_regret: usd(200),
                test_then_act_worst_state_expected_regret: usd(110),
                liquidity_and_risk_basis: "prior-free minimax regret".into(),
            },
            reversals: DecisionReversalsGroup {
                binding_states: vec!["L".into()],
                material_flips: vec!["proceed flips in L".into()],
                break_even_changes: vec!["cost < $140".into()],
                unsupported_branches: vec![],
            },
            evidence_cost: DecisionEvidenceCostGroup {
                cost: Some(usd(50)),
                lag_description: "immediate".into(),
                target_state: "L".into(),
                accuracy: ExactRatio::new(95, 100).unwrap(),
                criterion: EvidenceValueCriterion::MinimaxExpectedRegret,
                prior_interval: None,
                value_of_evidence: usd(90),
                residual_regret: usd(110),
            },
            authority: DecisionAuthorityGroup {
                review_or_receipt_refs: vec![ReviewReceiptRef::new("rcpt:test").unwrap()],
                proposed_plan_ref: None,
                permitted_scope: "read-only advisory".into(),
                no_claim_flags: NoClaimFlags::FALSE,
                confers_side_effect_authority: false,
            },
        }
    }

    #[test]
    fn planted_negatives_for_decision_card_validate_defect11() {
        let base = valid_ka_agg_26_card();
        base.validate().expect("valid KA-AGG-26 card must pass");
        let other_mb = test_basis("2026-05", FreightResponsibility::FobPlant);

        // 1. Mismatched residual_regret value -> InconsistentResidualRegret.
        let mut bad_res = base.clone();
        bad_res.evidence_cost.residual_regret = Money::from_minor_units(
            base.evaluation.no_test_worst_state_regret.basis().clone(),
            0,
        );
        assert_eq!(
            bad_res.validate(),
            Err(DecisionCardError::InconsistentResidualRegret {
                expected_minor: 11_000,
                claimed_minor: 0,
            })
        );

        // 2. Mismatched residual_regret MoneyBasis -> IncompatibleMoneyBasis.
        let mut bad_res_basis = base.clone();
        bad_res_basis.evidence_cost.residual_regret =
            Money::from_minor_units(other_mb.clone(), 11_000);
        assert_eq!(
            bad_res_basis.validate(),
            Err(DecisionCardError::IncompatibleMoneyBasis)
        );

        // 3. Negative evidence cost -> NegativeRegretOrCost; mismatched cost basis -> IncompatibleMoneyBasis.
        let mut neg_cost = base.clone();
        neg_cost.evidence_cost.cost = Some(Money::from_minor_units(
            base.evaluation.no_test_worst_state_regret.basis().clone(),
            -5_000,
        ));
        assert_eq!(
            neg_cost.validate(),
            Err(DecisionCardError::NegativeRegretOrCost(
                "evidence_cost.cost"
            ))
        );
        let mut bad_cost_basis = base.clone();
        bad_cost_basis.evidence_cost.cost = Some(Money::from_minor_units(other_mb.clone(), 5_000));
        assert_eq!(
            bad_cost_basis.validate(),
            Err(DecisionCardError::IncompatibleMoneyBasis)
        );

        // 4. Empty or undeclared adverse_action_id -> refused.
        let mut empty_adv = base.clone();
        empty_adv.evidence.compatible_witnesses[0].adverse_action_id = String::new();
        assert_eq!(
            empty_adv.validate(),
            Err(DecisionCardError::EmptyField(
                "evidence.compatible_witnesses.adverse_action_id"
            ))
        );
        let mut unknown_adv = base.clone();
        unknown_adv.evidence.compatible_witnesses[0].adverse_action_id = "nonexistent".into();
        assert_eq!(
            unknown_adv.validate(),
            Err(DecisionCardError::UnknownAdverseAction(
                "nonexistent".into()
            ))
        );

        // 5. Empty claim_links or permitted_scope -> refused.
        let mut no_claims = base.clone();
        no_claims.evidence.claim_links.clear();
        assert_eq!(
            no_claims.validate(),
            Err(DecisionCardError::EmptyField("evidence.claim_links"))
        );
        let mut no_scope = base.clone();
        no_scope.authority.permitted_scope = "   ".into();
        assert_eq!(
            no_scope.validate(),
            Err(DecisionCardError::EmptyField("authority.permitted_scope"))
        );

        // 6. WorstRealization with forged value_of_evidence -> InconsistentRegretReduction;
        //    BayesExpected with mismatched MoneyBasis -> IncompatibleMoneyBasis.
        let mut worst_forged = base.clone();
        worst_forged.evidence_cost.criterion = EvidenceValueCriterion::WorstRealization;
        worst_forged.evidence_cost.value_of_evidence = Money::from_minor_units(
            base.evaluation.no_test_worst_state_regret.basis().clone(),
            999_900,
        );
        assert_eq!(
            worst_forged.validate(),
            Err(DecisionCardError::InconsistentRegretReduction {
                no_test_minor: 20_000,
                with_test_minor: 11_000,
                claimed_reduction_minor: 999_900,
            })
        );
        let mut bayes_bad_basis = base;
        bayes_bad_basis.evidence_cost.criterion = EvidenceValueCriterion::BayesExpected;
        bayes_bad_basis.evidence.compatible_witnesses[0].loss_or_payoff =
            Money::from_minor_units(other_mb, -120_000);
        assert_eq!(
            bayes_bad_basis.validate(),
            Err(DecisionCardError::IncompatibleMoneyBasis)
        );
    }
}
