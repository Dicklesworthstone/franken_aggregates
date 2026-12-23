//! INV-DEC-1 schema lint: a `DecisionCard` carries evidence and no permission of its own (BD-006,
//! plan §27.5).

use std::collections::BTreeSet;

use serde_json::Value;

/// What a card field may hold. No kind can hold a permission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CardField {
    /// Object whose own fields are listed below it.
    Group,
    /// Array of such objects.
    Groups,
    /// Text or a typed reference.
    Text,
    Texts,
    /// Typed amount, ratio, instant or world. Its inner fields belong to that type.
    Value,
    /// Observation about the evidence. It is true or false and permits nothing.
    Finding,
    /// Flag that is always false.
    AlwaysFalse,
    /// The generated no-claim flags, every one of them false.
    NoClaims,
}

/// Every field of the card. A field missing from this table fails the lint, so whoever adds one to
/// the type states here what it holds.
const CARD_FIELDS: &[(&str, CardField)] = &[
    ("schema", CardField::Text),
    ("identity_and_scope", CardField::Group),
    ("identity_and_scope.card_id", CardField::Text),
    ("identity_and_scope.world", CardField::Value),
    ("identity_and_scope.owner", CardField::Text),
    ("identity_and_scope.cut", CardField::Text),
    ("identity_and_scope.observable_basis", CardField::Text),
    ("identity_and_scope.purpose", CardField::Text),
    ("identity_and_scope.audience", CardField::Text),
    ("identity_and_scope.expires_at", CardField::Value),
    ("action_set", CardField::Group),
    ("action_set.proceed_variants", CardField::Groups),
    ("action_set.proceed_variants.action_id", CardField::Text),
    ("action_set.proceed_variants.kind", CardField::Text),
    ("action_set.proceed_variants.stage", CardField::Text),
    (
        "action_set.proceed_variants.held_predicates",
        CardField::Texts,
    ),
    (
        "action_set.proceed_variants.review_trigger",
        CardField::Text,
    ),
    ("action_set.safe_fallback", CardField::Group),
    ("action_set.safe_fallback.action_id", CardField::Text),
    ("action_set.safe_fallback.kind", CardField::Text),
    ("action_set.safe_fallback.stage", CardField::Text),
    ("action_set.safe_fallback.held_predicates", CardField::Texts),
    ("action_set.safe_fallback.review_trigger", CardField::Text),
    ("action_set.evidence_options", CardField::Groups),
    ("action_set.evidence_options.action_id", CardField::Text),
    ("action_set.evidence_options.kind", CardField::Text),
    ("action_set.evidence_options.stage", CardField::Text),
    (
        "action_set.evidence_options.held_predicates",
        CardField::Texts,
    ),
    (
        "action_set.evidence_options.review_trigger",
        CardField::Text,
    ),
    ("evidence", CardField::Group),
    ("evidence.belief_or_set_digest", CardField::Text),
    ("evidence.compatible_witnesses", CardField::Groups),
    ("evidence.compatible_witnesses.witness_ref", CardField::Text),
    (
        "evidence.compatible_witnesses.world_state_id",
        CardField::Text,
    ),
    (
        "evidence.compatible_witnesses.adverse_action_id",
        CardField::Text,
    ),
    (
        "evidence.compatible_witnesses.loss_or_payoff",
        CardField::Value,
    ),
    (
        "evidence.compatible_witnesses.compatible_with_observations",
        CardField::Finding,
    ),
    ("evidence.claim_links", CardField::Texts),
    ("evidence.coverage_summary", CardField::Text),
    ("evidence.omissions", CardField::Texts),
    ("evaluation", CardField::Group),
    ("evaluation.paired_delta", CardField::Value),
    ("evaluation.utility_and_horizon", CardField::Text),
    ("evaluation.feasible", CardField::Finding),
    ("evaluation.no_test_worst_state_regret", CardField::Value),
    (
        "evaluation.test_then_act_worst_state_expected_regret",
        CardField::Value,
    ),
    ("evaluation.liquidity_and_risk_basis", CardField::Text),
    ("reversals", CardField::Group),
    ("reversals.binding_states", CardField::Texts),
    ("reversals.material_flips", CardField::Texts),
    ("reversals.break_even_changes", CardField::Texts),
    ("reversals.unsupported_branches", CardField::Texts),
    ("evidence_cost", CardField::Group),
    ("evidence_cost.cost", CardField::Value),
    ("evidence_cost.lag_description", CardField::Text),
    ("evidence_cost.target_state", CardField::Text),
    ("evidence_cost.accuracy", CardField::Value),
    ("evidence_cost.criterion", CardField::Text),
    ("evidence_cost.prior_interval", CardField::Text),
    ("evidence_cost.value_of_evidence", CardField::Value),
    ("evidence_cost.residual_regret", CardField::Value),
    ("authority", CardField::Group),
    ("authority.review_or_receipt_refs", CardField::Texts),
    ("authority.proposed_plan_ref", CardField::Text),
    ("authority.permitted_scope", CardField::Text),
    ("authority.no_claim_flags", CardField::NoClaims),
    (
        "authority.confers_side_effect_authority",
        CardField::AlwaysFalse,
    ),
];

/// Paths of every field the card type declares.
pub fn card_field_paths() -> BTreeSet<&'static str> {
    CARD_FIELDS.iter().map(|(path, _)| *path).collect()
}

/// Walk an encoded card, check each field against the table and return the paths seen. An unlisted
/// field, an object where a reference belongs, or a flag that is not false fails with its path.
pub fn lint_card_grants_nothing(card: &Value) -> Result<BTreeSet<String>, String> {
    let mut seen = BTreeSet::new();
    lint_group("", card, &mut seen)?;
    Ok(seen)
}

fn lint_group(path: &str, group: &Value, seen: &mut BTreeSet<String>) -> Result<(), String> {
    let fields = group
        .as_object()
        .ok_or_else(|| format!("`{path}` must be an object"))?;
    for (name, value) in fields {
        let path = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}.{name}")
        };
        let Some((_, kind)) = CARD_FIELDS.iter().find(|(listed, _)| *listed == path) else {
            return Err(format!("`{path}` is not a listed DecisionCard field"));
        };
        seen.insert(path.clone());
        // An empty optional field encodes as null and holds nothing.
        if value.is_null() {
            continue;
        }
        let is_false = |flag: &Value| flag == &Value::Bool(false);
        let fits = match kind {
            CardField::Group => {
                lint_group(&path, value, seen)?;
                true
            }
            CardField::Groups => {
                for item in value.as_array().into_iter().flatten() {
                    lint_group(&path, item, seen)?;
                }
                value.is_array()
            }
            CardField::Text => value.is_string(),
            CardField::Texts => value
                .as_array()
                .is_some_and(|items| items.iter().all(Value::is_string)),
            CardField::Value => !value.is_boolean(),
            CardField::Finding => value.is_boolean(),
            CardField::AlwaysFalse => is_false(value),
            CardField::NoClaims => value
                .as_object()
                .is_some_and(|flags| flags.values().all(is_false)),
        };
        if !fits {
            return Err(format!("`{path}` does not hold a {kind:?} field"));
        }
    }
    Ok(())
}
