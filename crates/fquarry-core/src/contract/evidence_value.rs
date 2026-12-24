//! Exact finite test-then-act policies (BD-040, plan §27.4 / KA-AGG-26).
//!
//! The consumer supplies a complete finite model on one cash/horizon basis and
//! authenticates its scope, diagnostic likelihoods and lawful-action evidence.
//! This module computes only conditional, deterministic observation policies.
//! It does not infer a prior, purchase evidence, authenticate a permit, optimize
//! randomized policies, discount cash, or establish coverage outside the model.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::exact::PosixNanos;
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use super::decision_card::EvidenceValueCriterion;
use super::uncertainty::{FiniteCoverage, JointWorldId};
use crate::money::{ExactMoney, ExactRatio, MoneyError};
use crate::refusal::RefusalCode;

pub const FINITE_EVIDENCE_SCHEMA: &str = "fquarry.finite-evidence-study.v1";
pub const FINITE_EVIDENCE_EVALUATION_SCHEMA: &str = "fquarry.finite-evidence-evaluation.v1";
pub const MAX_EVIDENCE_STATES: usize = 64;
pub const MAX_EVIDENCE_ACTIONS: usize = 8;
pub const MAX_EVIDENCE_OUTCOMES: usize = 8;
pub const MAX_EVIDENCE_POLICIES: u32 = 16_384;
pub const MAX_EVIDENCE_REGRET_TERMS: usize = 1_048_576;

/// A policy selects one action per observable outcome, never per hidden world.
/// Test noise can randomize the resulting action even though the map is fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidencePolicyClass {
    DeterministicObservable,
}

/// One complete world, with every declared action's common-basis payoff.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceState {
    pub world: JointWorldId,
    pub payoffs: BTreeMap<String, ExactMoney>,
    /// A result cannot grant lawfulness absent from this independently supplied
    /// set. The safe fallback must be lawful in every world.
    pub lawful_actions: BTreeSet<String>,
}

/// An observable result includes its arrival time; absent/inconclusive/late
/// results must be explicit when their probability is nonzero.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceOutcome {
    pub id: String,
    pub available_at: PosixNanos,
    /// P(result | world), including explicit zeroes, not a prior over worlds.
    pub likelihoods: BTreeMap<JointWorldId, ExactRatio>,
    /// Offered actions are further restricted by all compatible worlds and the
    /// exercise deadline. The fallback must be explicitly offered.
    pub available_actions: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FiniteEvidenceStudy {
    pub schema: String,
    pub criterion: EvidenceValueCriterion,
    pub policy_class: EvidencePolicyClass,
    pub decision_at: PosixNanos,
    /// Latest permitted exercise instant, inclusive. A later result permits
    /// only the fallback and does not erase the forgone opportunity benchmark.
    pub exercise_deadline: PosixNanos,
    pub actions: Vec<String>,
    pub fallback_action: String,
    /// Common offered opportunity universe. Study results may narrow this set,
    /// but this bounded slice does not model newly created opportunities.
    pub no_study_actions: BTreeSet<String>,
    pub states: Vec<EvidenceState>,
    pub outcomes: Vec<EvidenceOutcome>,
    /// Unconditional study and holding cost, counted once. Payoffs already bind
    /// the common horizon/cash dates; no discount or delay penalty is invented.
    pub cost: ExactMoney,
    /// Consumer work ceiling, also subject to the fixed module limits.
    pub max_policies: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NoStudyEvaluation {
    pub action: String,
    pub state_regrets: BTreeMap<JointWorldId, ExactMoney>,
    pub worst_regret: ExactMoney,
    pub binding_worlds: Vec<JointWorldId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EvidencePolicyEvaluation {
    pub outcome_actions: BTreeMap<String, String>,
    /// State-conditional expected regret, or worst-realization regret, before
    /// unconditional cost. These are never weighted by an inferred state prior.
    pub state_regrets: BTreeMap<JointWorldId, ExactMoney>,
    pub worst_regret_before_cost: ExactMoney,
    pub cost: ExactMoney,
    pub worst_regret_after_cost: ExactMoney,
    pub binding_worlds: Vec<JointWorldId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EvidenceBranch {
    pub outcome: String,
    pub available_at: PosixNanos,
    pub compatible_worlds: Vec<JointWorldId>,
    pub eligible_actions: Vec<String>,
    pub after_deadline: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EvidenceSelection {
    NoStudy,
    Study,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FiniteEvidenceEvaluation {
    pub schema: String,
    pub criterion: EvidenceValueCriterion,
    pub policy_class: EvidencePolicyClass,
    pub coverage: FiniteCoverage,
    pub decision_at: PosixNanos,
    pub exercise_deadline: PosixNanos,
    pub no_study: NoStudyEvaluation,
    pub with_study: EvidencePolicyEvaluation,
    /// Signed: an expensive or late study can increase regret.
    pub net_regret_reduction: ExactMoney,
    /// A tie always retains the no-study policy. Within each policy class the
    /// fallback is preferred, then lexicographic action/outcome IDs.
    pub selected: EvidenceSelection,
    pub branches: Vec<EvidenceBranch>,
    pub evaluated_policies: u32,
    pub no_claim_flags: NoClaimFlags,
    pub confers_side_effect_authority: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceValueError {
    InvalidModel(&'static str),
    UnsupportedCriterion,
    BudgetExceeded(&'static str),
    Money(MoneyError),
}

impl EvidenceValueError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Money(error) => error.code(),
            _ => RefusalCode::Ref202.as_str(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Money(error) => error.exit_code(),
            _ => 3,
        }
    }
}

impl fmt::Display for EvidenceValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidModel(reason) | Self::BudgetExceeded(reason) => f.write_str(reason),
            Self::UnsupportedCriterion => f.write_str(
                "finite evidence evaluation supports prior-free regret criteria; BayesExpected requires an admitted prior",
            ),
            Self::Money(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for EvidenceValueError {}

impl From<MoneyError> for EvidenceValueError {
    fn from(error: MoneyError) -> Self {
        Self::Money(error)
    }
}

fn invalid(reason: &'static str) -> EvidenceValueError {
    EvidenceValueError::InvalidModel(reason)
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 256 && !id.chars().any(|ch| ch.is_whitespace() || ch.is_control())
}

fn action_subset(
    proposed: &BTreeSet<String>,
    roster: &BTreeSet<&str>,
    fallback: &str,
) -> Result<(), EvidenceValueError> {
    if !proposed.contains(fallback)
        || proposed.len() > roster.len()
        || proposed.iter().any(|id| !roster.contains(id.as_str()))
    {
        return Err(invalid(
            "action eligibility must name only declared actions and include the fallback",
        ));
    }
    Ok(())
}

struct PreparedBranch<'a> {
    input: &'a EvidenceOutcome,
    probabilities: Vec<ExactRatio>,
    choices: Vec<usize>,
}

struct PreparedStudy<'a> {
    actions: Vec<&'a str>,
    states: Vec<&'a EvidenceState>,
    branches: Vec<PreparedBranch<'a>>,
    no_study_choices: Vec<usize>,
    /// Ineligible state/action pairs remain absent, not artificial zero losses.
    regrets: Vec<Vec<Option<ExactRatio>>>,
    policy_count: u32,
}

fn prepare(study: &FiniteEvidenceStudy) -> Result<PreparedStudy<'_>, EvidenceValueError> {
    if study.schema != FINITE_EVIDENCE_SCHEMA {
        return Err(invalid("unsupported finite evidence schema"));
    }
    if study.criterion == EvidenceValueCriterion::BayesExpected {
        return Err(EvidenceValueError::UnsupportedCriterion);
    }
    if study.states.is_empty()
        || study.states.len() > MAX_EVIDENCE_STATES
        || study.actions.is_empty()
        || study.actions.len() > MAX_EVIDENCE_ACTIONS
        || study.outcomes.is_empty()
        || study.outcomes.len() > MAX_EVIDENCE_OUTCOMES
    {
        return Err(EvidenceValueError::BudgetExceeded(
            "finite evidence roster is empty or exceeds its bounds",
        ));
    }
    if study.max_policies == 0 || study.max_policies > MAX_EVIDENCE_POLICIES {
        return Err(EvidenceValueError::BudgetExceeded(
            "policy budget is outside the finite evaluator bounds",
        ));
    }
    if study.decision_at > study.exercise_deadline {
        return Err(invalid(
            "the decision instant is after the exercise deadline",
        ));
    }
    if study.cost.amount().num() < 0 {
        return Err(invalid("unconditional study cost must be nonnegative"));
    }
    let roster: BTreeSet<_> = study.actions.iter().map(String::as_str).collect();
    if roster.len() != study.actions.len()
        || roster.iter().any(|id| !valid_id(id))
        || !roster.contains(study.fallback_action.as_str())
    {
        return Err(invalid(
            "action IDs must be distinct and valid and include the fallback",
        ));
    }
    action_subset(&study.no_study_actions, &roster, &study.fallback_action)?;
    let mut actions: Vec<_> = roster.iter().copied().collect();
    actions.sort_by_key(|id| (*id != study.fallback_action, *id));
    let worlds: BTreeSet<_> = study.states.iter().map(|state| &state.world).collect();
    if worlds.len() != study.states.len() {
        return Err(invalid("finite evidence worlds must be distinct"));
    }
    let mut states: Vec<_> = study.states.iter().collect();
    states.sort_by(|left, right| left.world.cmp(&right.world));
    for state in &states {
        action_subset(&state.lawful_actions, &roster, &study.fallback_action)?;
        if state.payoffs.len() != roster.len()
            || !state
                .payoffs
                .keys()
                .map(String::as_str)
                .eq(roster.iter().copied())
        {
            return Err(invalid(
                "each world must price every declared action exactly once",
            ));
        }
        if state
            .payoffs
            .values()
            .any(|money| money.basis() != study.cost.basis())
        {
            return Err(MoneyError::IncompatibleBasis.into());
        }
    }
    let no_study_choices = actions
        .iter()
        .enumerate()
        .filter_map(|(index, action)| {
            (study.no_study_actions.contains(*action)
                && states
                    .iter()
                    .all(|state| state.lawful_actions.contains(*action)))
            .then_some(index)
        })
        .collect();
    let mut outcomes: Vec<_> = study.outcomes.iter().collect();
    outcomes.sort_by(|left, right| left.id.cmp(&right.id));
    if outcomes.iter().any(|outcome| !valid_id(&outcome.id))
        || outcomes.windows(2).any(|pair| pair[0].id == pair[1].id)
    {
        return Err(invalid("observable outcome IDs must be distinct and valid"));
    }
    let zero = ExactRatio::from_integer(0);
    let one = ExactRatio::from_integer(1);
    let mut probability_sums = vec![zero; states.len()];
    let mut branches = Vec::with_capacity(outcomes.len());
    let mut policy_count = 1_u32;
    for outcome in outcomes {
        action_subset(&outcome.available_actions, &roster, &study.fallback_action)?;
        if !outcome.available_actions.is_subset(&study.no_study_actions) {
            return Err(invalid(
                "study outcomes cannot introduce actions outside the offered opportunity universe",
            ));
        }
        if outcome.available_at < study.decision_at {
            return Err(invalid(
                "a study result cannot precede its decision instant",
            ));
        }
        if outcome.likelihoods.len() != worlds.len()
            || !outcome.likelihoods.keys().eq(worlds.iter().copied())
        {
            return Err(invalid(
                "each outcome must name every declared world likelihood explicitly",
            ));
        }
        let probabilities: Vec<_> = states
            .iter()
            .map(|state| outcome.likelihoods[&state.world])
            .collect();
        if probabilities
            .iter()
            .any(|probability| *probability < zero || *probability > one)
        {
            return Err(invalid("diagnostic likelihoods must lie in [0,1]"));
        }
        if probabilities.iter().all(|probability| *probability == zero) {
            return Err(invalid(
                "an observable outcome must have positive likelihood in some world",
            ));
        }
        for (sum, probability) in probability_sums.iter_mut().zip(&probabilities) {
            *sum = sum.checked_add(*probability)?;
        }
        let choices: Vec<_> = actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| {
                let timely = outcome.available_at <= study.exercise_deadline
                    || *action == study.fallback_action;
                (timely
                    && outcome.available_actions.contains(*action)
                    && states
                        .iter()
                        .zip(&probabilities)
                        .all(|(state, probability)| {
                            *probability == zero || state.lawful_actions.contains(*action)
                        }))
                .then_some(index)
            })
            .collect();
        policy_count = policy_count.checked_mul(choices.len() as u32).ok_or(
            EvidenceValueError::BudgetExceeded("observable policy count overflows"),
        )?;
        if policy_count > study.max_policies {
            return Err(EvidenceValueError::BudgetExceeded(
                "complete observable policy search exceeds its budget",
            ));
        }
        branches.push(PreparedBranch {
            input: outcome,
            probabilities,
            choices,
        });
    }
    if probability_sums.iter().any(|sum| *sum != one) {
        return Err(invalid(
            "diagnostic likelihoods must sum exactly to one in every world",
        ));
    }
    let terms = (policy_count as usize)
        .checked_mul(states.len())
        .and_then(|count| count.checked_mul(branches.len()));
    if terms.is_none_or(|count| count > MAX_EVIDENCE_REGRET_TERMS) {
        return Err(EvidenceValueError::BudgetExceeded(
            "policy-state-outcome work exceeds its budget",
        ));
    }
    let mut regrets = Vec::with_capacity(states.len());
    for state in &states {
        // Statewise lawful comparator, shared unchanged by no-study and study.
        let benchmark = state
            .lawful_actions
            .intersection(&study.no_study_actions)
            .map(|action| state.payoffs[action].amount())
            .max()
            .ok_or_else(|| invalid("a world has no lawful comparator"))?;
        let mut row = Vec::with_capacity(actions.len());
        for action in &actions {
            row.push(
                if state.lawful_actions.contains(*action)
                    && study.no_study_actions.contains(*action)
                {
                    Some(benchmark.checked_sub(state.payoffs[*action].amount())?)
                } else {
                    None
                },
            );
        }
        regrets.push(row);
    }
    Ok(PreparedStudy {
        actions,
        states,
        branches,
        no_study_choices,
        regrets,
        policy_count,
    })
}

fn policy_regrets(
    model: &PreparedStudy<'_>,
    choices: &[usize],
    criterion: EvidenceValueCriterion,
) -> Result<Vec<ExactRatio>, EvidenceValueError> {
    let zero = ExactRatio::from_integer(0);
    let mut values = vec![zero; model.states.len()];
    for (state_index, value) in values.iter_mut().enumerate() {
        for (branch, choice) in model.branches.iter().zip(choices) {
            let probability = branch.probabilities[state_index];
            if probability == zero {
                continue;
            }
            let regret = model.regrets[state_index][branch.choices[*choice]]
                .ok_or_else(|| invalid("policy selected a state-ineligible action"))?;
            *value = match criterion {
                EvidenceValueCriterion::MinimaxExpectedRegret => {
                    value.checked_add(probability.checked_mul(regret)?)?
                }
                EvidenceValueCriterion::WorstRealization => (*value).max(regret),
                EvidenceValueCriterion::BayesExpected => {
                    return Err(EvidenceValueError::UnsupportedCriterion);
                }
            };
        }
    }
    Ok(values)
}

fn state_money(
    study: &FiniteEvidenceStudy,
    model: &PreparedStudy<'_>,
    values: &[ExactRatio],
) -> BTreeMap<JointWorldId, ExactMoney> {
    model
        .states
        .iter()
        .zip(values)
        .map(|(state, value)| {
            (
                state.world.clone(),
                ExactMoney::new(study.cost.basis().clone(), *value),
            )
        })
        .collect()
}

fn binding_worlds(
    model: &PreparedStudy<'_>,
    values: &[ExactRatio],
    worst: ExactRatio,
) -> Vec<JointWorldId> {
    model
        .states
        .iter()
        .zip(values)
        .filter(|(_, value)| **value == worst)
        .map(|(state, _)| state.world.clone())
        .collect()
}

/// Exhaustively evaluate the declared finite deterministic policy class. All
/// models, work bounds and likelihoods are checked before policy enumeration.
/// The chosen observation map is common to every compatible world; positive
/// likelihood never establishes legal permission. Results retain exact money.
pub fn evaluate_finite_evidence(
    study: &FiniteEvidenceStudy,
) -> Result<FiniteEvidenceEvaluation, EvidenceValueError> {
    let model = prepare(study)?;
    let mut baseline: Option<(usize, Vec<ExactRatio>, ExactRatio)> = None;
    for &action in &model.no_study_choices {
        let values: Vec<_> = model
            .regrets
            .iter()
            .map(|row| {
                row[action].ok_or_else(|| invalid("no-study policy selected an ineligible action"))
            })
            .collect::<Result<_, _>>()?;
        let worst = values
            .iter()
            .copied()
            .max()
            .ok_or_else(|| invalid("no worlds supplied"))?;
        if baseline.as_ref().is_none_or(|(_, _, best)| worst < *best) {
            baseline = Some((action, values, worst));
        }
    }
    let (baseline_action, baseline_values, baseline_worst) =
        baseline.ok_or_else(|| invalid("no jointly lawful no-study action"))?;
    let mut choices = vec![0; model.branches.len()];
    let mut best_policy: Option<(Vec<usize>, Vec<ExactRatio>, ExactRatio)> = None;
    for _ in 0..model.policy_count {
        let values = policy_regrets(&model, &choices, study.criterion)?;
        let worst = values
            .iter()
            .copied()
            .max()
            .ok_or_else(|| invalid("no worlds supplied"))?;
        if best_policy
            .as_ref()
            .is_none_or(|(_, _, best)| worst < *best)
        {
            best_policy = Some((choices.clone(), values, worst));
        }
        // Lexicographic outcome order; fallback first at each outcome. Never
        // rank by input array order or by a latent-state identity.
        for index in (0..choices.len()).rev() {
            choices[index] += 1;
            if choices[index] < model.branches[index].choices.len() {
                break;
            }
            choices[index] = 0;
        }
    }
    let (best_choices, study_values, study_worst) =
        best_policy.ok_or_else(|| invalid("no complete observable policy"))?;
    let with_cost = study_worst.checked_add(study.cost.amount())?;
    let reduction = baseline_worst.checked_sub(with_cost)?;
    let money = |value| ExactMoney::new(study.cost.basis().clone(), value);
    let outcome_actions = model
        .branches
        .iter()
        .zip(&best_choices)
        .map(|(branch, choice)| {
            (
                branch.input.id.clone(),
                model.actions[branch.choices[*choice]].to_owned(),
            )
        })
        .collect();
    let branches = model
        .branches
        .iter()
        .map(|branch| EvidenceBranch {
            outcome: branch.input.id.clone(),
            available_at: branch.input.available_at,
            compatible_worlds: model
                .states
                .iter()
                .zip(&branch.probabilities)
                .filter(|(_, probability)| probability.num() > 0)
                .map(|(state, _)| state.world.clone())
                .collect(),
            eligible_actions: branch
                .choices
                .iter()
                .map(|index| model.actions[*index].to_owned())
                .collect(),
            after_deadline: branch.input.available_at > study.exercise_deadline,
        })
        .collect();
    Ok(FiniteEvidenceEvaluation {
        schema: FINITE_EVIDENCE_EVALUATION_SCHEMA.to_owned(),
        criterion: study.criterion,
        policy_class: study.policy_class,
        coverage: FiniteCoverage::ConditionalOnDeclaredWorlds,
        decision_at: study.decision_at,
        exercise_deadline: study.exercise_deadline,
        no_study: NoStudyEvaluation {
            action: model.actions[baseline_action].to_owned(),
            state_regrets: state_money(study, &model, &baseline_values),
            worst_regret: money(baseline_worst),
            binding_worlds: binding_worlds(&model, &baseline_values, baseline_worst),
        },
        with_study: EvidencePolicyEvaluation {
            outcome_actions,
            state_regrets: state_money(study, &model, &study_values),
            worst_regret_before_cost: money(study_worst),
            cost: study.cost.clone(),
            worst_regret_after_cost: money(with_cost),
            binding_worlds: binding_worlds(&model, &study_values, study_worst),
        },
        net_regret_reduction: money(reduction),
        selected: if reduction.num() > 0 {
            EvidenceSelection::Study
        } else {
            EvidenceSelection::NoStudy
        },
        branches,
        evaluated_policies: model.policy_count,
        no_claim_flags: NoClaimFlags::FALSE,
        confers_side_effect_authority: false,
    })
}
