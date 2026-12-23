//! `claim_rollup <step>`: one step of `tests/e2e/bd-006.sh` through the production contract types.
//!
//! Prints one JSON object and exits with the code of the result: 0, 4 for a bounded total, or the
//! refusal's own code. All inputs are synthetic. Expected values live in the script, not here.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use fquarry_core::contract::uncertainty::*;
use fquarry_core::contract::*;
use fquarry_core::ids::*;
use fquarry_core::money::ExactRatio;
use fquarry_core::time::HalfOpenInterval;
use fquarry_core::units::Qty;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use serde_json::{Value, json};

#[path = "../tests/claim_fixtures/mod.rs"]
mod claim_fixtures;
use claim_fixtures::*;

struct Refusal {
    code: &'static str,
    exit: u8,
    reason: String,
}

impl From<ClaimError> for Refusal {
    fn from(error: ClaimError) -> Self {
        Self {
            code: error.code(),
            exit: error.exit_code(),
            reason: error.to_string(),
        }
    }
}

impl From<UncertaintyError> for Refusal {
    fn from(error: UncertaintyError) -> Self {
        Self {
            code: error.code(),
            exit: error.exit_code(),
            reason: error.to_string(),
        }
    }
}

impl Refusal {
    fn brief(&self) -> Value {
        json!({"refusal_code": self.code, "exit": self.exit})
    }
}

type Step = Result<(Value, u8), Refusal>;

/// `7` or `1/10`.
fn text(value: ExactRatio) -> String {
    if value.den() == 1 {
        value.num().to_string()
    } else {
        format!("{}/{}", value.num(), value.den())
    }
}

fn tons(quantity: Option<Qty>) -> Option<String> {
    quantity.map(|quantity| text(quantity.amount()))
}

fn main() -> ExitCode {
    let step = std::env::args().nth(1).unwrap_or_default();
    let result = match step.as_str() {
        "world-family" => world_family(),
        "absence" => absence(),
        "two-tickets" => tickets(false, false),
        "revision" => tickets(true, false),
        "double-count" => tickets(true, true),
        "alias" => open_alias(),
        "joint-uncertainty" => Ok((joint_uncertainty(), 0)),
        "influence" => Ok((influence(), 0)),
        "missing-root" => missing_root(),
        "false-proof" => false_proof(),
        "bounds" => bounds(),
        "claim-audit" => claim_audit(),
        "decision-card" => Ok((decision_card(), 0)),
        _ => {
            eprintln!("claim_rollup: unknown step `{step}`");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok((observed, exit)) => {
            println!("{}", json!({"step": step, "observed": observed}));
            ExitCode::from(exit)
        }
        Err(refusal) => {
            println!(
                "{}",
                json!({"step": step, "refusal_code": refusal.code, "reason": refusal.reason})
            );
            ExitCode::from(refusal.exit)
        }
    }
}

/// Two tickets of 2 and 3 st in every world and measurand family.
fn world_family() -> Step {
    let worlds = [
        ("Sim", sim_world()),
        (
            "Replay",
            WorldRef::Replay(LedgerCutRef::new("replay-1").unwrap()),
        ),
        (
            "Shadow",
            WorldRef::Shadow(
                TenantId::new("tenant-1").unwrap(),
                DataGrantId::new("grant-1").unwrap(),
            ),
        ),
        (
            "Reality",
            WorldRef::Reality(PublicCutRef::new("public-1").unwrap()),
        ),
    ];
    let families = [
        ("World", scope().family),
        (
            "Contract",
            MeasurandFamily::Contract {
                rule: RuleEditionId::new("pay-rule-v1").unwrap(),
            },
        ),
        (
            "Counterfactual",
            MeasurandFamily::Counterfactual {
                comparator: ComparisonSpecId::new("extra-shift-v1").unwrap(),
            },
        ),
    ];
    let mut cells = Vec::new();
    let mut identities = BTreeSet::new();
    for (world_name, world) in worlds {
        for (family_name, family) in &families {
            let scope = ClaimScope {
                family: family.clone(),
                ..scope_in(world.clone(), 15)
            };
            let (a, b) = (
                ticket(&scope, 2, "custody-A"),
                ticket(&scope, 3, "custody-B"),
            );
            let sum = aggregate_quantities(&recipe(&scope), &[&a, &b])?;
            identities.insert(sum.id().clone());
            let seen = sum.project_at_cut(&scope, &cut_at(&scope.world, 15), &BTreeSet::new())?;
            cells.push(json!([
                world_name,
                family_name,
                tons(seen.value),
                seen.state
            ]));
        }
    }
    Ok((
        json!({"cells": cells, "distinct_claims": identities.len()}),
        0,
    ))
}

/// Each absence class once with a record that qualifies for its treatment, and once with a record of
/// the same kind offered for a treatment that it does not qualify for.
fn absence() -> Step {
    let scope = scope();
    let cut = cut_at(&scope.world, 15);
    let treatment = |absence: AbsenceRecord| -> Result<Value, Refusal> {
        let claim = QuantityClaim::without_value(
            scope.clone(),
            MissingValue::absence(absence),
            SourceEvidence {
                record: SourceRecordId::new("search-report").unwrap(),
                class: EvidenceClass::Measured,
                restrictions: BTreeSet::new(),
                calibration: None,
            },
        )?;
        let seen = claim.project_at_cut(&scope, &cut, &BTreeSet::new())?;
        assert!(seen.value.is_none(), "an absence is never a number");
        let treatment = match seen.absence {
            Some(AbsenceTreatment::NoLikelihood { effective_class }) => {
                json!(["NoLikelihood", effective_class])
            }
            Some(AbsenceTreatment::ConditionalNegative {
                effort,
                sensitivity,
                ..
            }) => json!(["ConditionalNegative", text(effort), text(sensitivity)]),
            Some(AbsenceTreatment::CensoredInterval { lower, upper, .. }) => {
                json!([
                    "CensoredInterval",
                    text(lower.amount()),
                    text(upper.amount())
                ])
            }
            None => Value::Null,
        };
        Ok(json!([seen.state, treatment]))
    };
    let uninformative = |class| Ok(AbsenceRecord::uninformative(scope.clone(), class)?);
    // A search offered as a sensitive nondetection.
    let search = |edit: &dyn Fn(&mut SearchRecord)| -> Result<AbsenceRecord, Refusal> {
        let mut record = SearchRecord {
            scope: scope.clone(),
            coverage_record: SourceRecordId::new("coverage-1").unwrap(),
            effort_record: SourceRecordId::new("effort-1").unwrap(),
            effort: int(12),
            effort_unit: UnitId::new("observation-hours").unwrap(),
            sensitivity: ratio(4, 5),
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
        };
        edit(&mut record);
        let digest = record.digest()?;
        let resolved = record.resolve(&digest)?;
        Ok(AbsenceRecord::sensitive_nondetection(
            scope.clone(),
            resolved,
        )?)
    };
    let threshold = |lower: i128, upper: i128| -> Result<AbsenceRecord, Refusal> {
        Ok(AbsenceRecord::below_threshold(
            scope.clone(),
            Qty::with_basis(int(lower), scope.basis),
            Qty::with_basis(int(upper), scope.basis),
            SourceRecordId::new("registered-threshold-v1").unwrap(),
        )?)
    };
    let expired = HalfOpenInterval::new(PosixNanos(10), PosixNanos(15)).unwrap();
    let cases: [(&str, bool, Result<AbsenceRecord, Refusal>); 10] = [
        ("A0", true, uninformative(AbsenceClass::A0)),
        // Outside the observed support: a search of another gate.
        (
            "A0",
            false,
            search(&|record| record.scope.support = SupportId::new("gate-2:hour-1").unwrap()),
        ),
        ("A1", true, uninformative(AbsenceClass::A1)),
        // Insensitive search.
        ("A1", false, search(&|record| record.sensitivity = int(0))),
        ("A2", true, search(&|_| {})),
        // Its validity ended before the cut.
        ("A2", false, search(&|record| record.valid = expired)),
        ("A3", true, threshold(1, 5)),
        // An interval that would say exactly zero.
        ("A3", false, threshold(0, 0)),
        ("A4", true, uninformative(AbsenceClass::A4)),
        // Search without effort.
        ("A4", false, search(&|record| record.effort = int(0))),
    ];
    let outcomes: Vec<Value> = cases
        .into_iter()
        .map(|(class, eligible, record)| {
            let outcome = record
                .and_then(treatment)
                .unwrap_or_else(|refusal| refusal.brief());
            json!([class, eligible, outcome])
        })
        .collect();
    Ok((json!(outcomes), 0))
}

/// Two 25-st tickets; at the later cut the first one has a linked 23-st revision.
fn tickets(revised: bool, keep_original: bool) -> Step {
    let scope = scope_in(sim_world(), if revised { 16 } else { 15 });
    let a = ticket(&scope, 25, "custody-A");
    let b = ticket(&scope, 25, "custody-B");
    let correction = mass(
        &scope,
        int(23),
        &[("custody-A", "v2", Some("v1"))],
        EvidenceClass::Measured,
        &[],
    );
    let claims = match (revised, keep_original) {
        (false, _) => vec![&a, &b],
        (true, false) => vec![&correction, &b],
        (true, true) => vec![&a, &b, &correction],
    };
    let cut = cut_at(&scope.world, if revised { 16 } else { 15 });
    let sum = aggregate_with_aliases(&recipe(&scope), &claims, &[])?.project_at_cut(
        &scope,
        &cut,
        &BTreeSet::new(),
    )?;
    let exit = sum.exit_code();
    Ok((
        json!({"total": tons(sum.value), "state": sum.state, "evidence": sum.evidence}),
        exit,
    ))
}

fn open_alias() -> Step {
    let scope = scope();
    let a = ticket(&scope, 25, "custody-A");
    let b = ticket(&scope, 23, "permit-77");
    let c = ticket(&scope, 10, "custody-C");
    let sum = total(&[&a, &b, &c], &[alias("permit-77", "custody-A")])?;
    let exit = sum.exit_code();
    Ok((
        json!({
            "total": tons(sum.value), "unaffected": tons(sum.unaffected),
            "lower": tons(sum.lower), "upper": tons(sum.upper), "state": sum.state,
            "resolution": sum.population.map(|population| population.resolution),
            "reasons": sum.reasons,
        }),
        exit,
    ))
}

/// KA-AGG-36 on mass: 160 st of stock less x and y, against a need of 60 st, so the margin is
/// `100 - x - y` with x and y in [0, 60].
fn stock(worlds: &[World<'_>], loadings: [&[(&str, i128)]; 2]) -> Model {
    let term = |name, loadings| Term {
        name,
        value: 0,
        coefficient: int(-1),
        loadings,
        restricted: &[],
    };
    let terms = [term("loss-x", loadings[0]), term("loss-y", loadings[1])];
    Model::new(160, EvidenceClass::Measured, 160, &terms, worlds)
}

const X: &[(&str, i128)] = &[("x", 1)];
const Y: &[(&str, i128)] = &[("y", 1)];
const START: World<'static> = ("start", &[("x", 0), ("y", 0)], None);
const X_ONLY: World<'static> = ("x-only", &[("x", 60), ("y", 0)], None);
const Y_ONLY: World<'static> = ("y-only", &[("x", 0), ("y", 60)], None);
const BOTH: World<'static> = ("both", &[("x", 60), ("y", 60)], None);
const MORE_X: World<'static> = ("more-x", &[("x", 60), ("y", 20)], None);
const MORE_Y: World<'static> = ("more-y", &[("x", 20), ("y", 60)], None);

fn shared_tail() -> Model {
    let load: &[(&str, i128)] = &[("B", 60)];
    let worlds: [World<'_>; 2] = [
        ("quiet", &[("B", 0)], Some(ratio(9, 10))),
        ("tail", &[("B", 1)], Some(ratio(1, 10))),
    ];
    stock(&worlds, [load, load])
}

fn independent_tails() -> Model {
    let worlds: [World<'_>; 4] = [
        ("quiet", &[("Bx", 0), ("By", 0)], Some(ratio(81, 100))),
        ("x-tail", &[("Bx", 1), ("By", 0)], Some(ratio(9, 100))),
        ("y-tail", &[("Bx", 0), ("By", 1)], Some(ratio(9, 100))),
        ("both", &[("Bx", 1), ("By", 1)], Some(ratio(1, 100))),
    ];
    stock(&worlds, [&[("Bx", 60)], &[("By", 60)]])
}

fn joint_uncertainty() -> Value {
    // A linear margin reaches its extremes at corners, so each region is given by its corners.
    let corners = |worlds: &[World<'_>]| {
        let margin = stock(worlds, [X, Y]).project(60, &[]).comparison.unwrap();
        json!({
            "lowest": text(margin.delta_lower.amount()),
            "highest": text(margin.delta_upper.amount()),
            "at": margin.lower_witness, "direction": margin.direction,
        })
    };
    let negative = |model: Model| {
        model
            .project(60, &[])
            .comparison
            .unwrap()
            .negative_probability
            .map(text)
    };
    let mut unmeasured = shared_tail();
    unmeasured.spec.residual = ResidualTerm::Unquantified {
        gaps: GapSetRef::new("unmeasured-breakdown").unwrap(),
    };
    let open = unmeasured.project(60, &[]);
    let comparison = open.comparison.unwrap();
    json!({
        "one_at_a_time": corners(&[START, X_ONLY, Y_ONLY]),
        "full_box": corners(&[START, X_ONLY, Y_ONLY, BOTH]),
        "at_most_80": corners(&[START, X_ONLY, Y_ONLY, MORE_X, MORE_Y]),
        "shared_tail": negative(shared_tail()),
        "independent_tails": negative(independent_tails()),
        "unmeasured": {
            "state": open.state, "residual": comparison.residual,
            "negative_probability": comparison.negative_probability.map(text),
        },
    })
}

/// `(first) - (second)` where the inputs start at 10 and 7 st and move with the given latents.
fn difference(latents: [&[(&str, i128)]; 2], worlds: &[World<'_>], restricted: &[&str]) -> Model {
    let terms = [
        Term {
            name: "first",
            value: 10,
            coefficient: int(1),
            loadings: latents[0],
            restricted,
        },
        Term {
            name: "second",
            value: 7,
            coefficient: int(-1),
            loadings: latents[1],
            restricted: &[],
        },
    ];
    Model::new(3, EvidenceClass::Measured, 0, &terms, worlds)
}

const U: &[(&str, i128)] = &[("u", 1)];
const V: &[(&str, i128)] = &[("v", 1)];

fn common_world(restricted: &[&str]) -> Model {
    let worlds: [World<'_>; 2] = [("low", &[("u", 0)], None), ("high", &[("u", 2)], None)];
    difference([U, U], &worlds, restricted)
}

fn separate_worlds() -> Model {
    let worlds: [World<'_>; 4] = [
        ("00", &[("u", 0), ("v", 0)], None),
        ("02", &[("u", 0), ("v", 2)], None),
        ("20", &[("u", 2), ("v", 0)], None),
        ("22", &[("u", 2), ("v", 2)], None),
    ];
    difference([U, V], &worlds, &[])
}

/// Mean of two sensors that read 10 st plus or minus 2 st with equal chance, so each has variance 4.
fn sensor_mean(second: &[(&str, i128)], worlds: &[World<'_>]) -> Model {
    let sensor = |name, loadings| Term {
        name,
        value: 8,
        coefficient: ratio(1, 2),
        loadings,
        restricted: &[],
    };
    let terms = [sensor("sensor-1", &[("e1", 4)]), sensor("sensor-2", second)];
    Model::new(8, EvidenceClass::Measured, 0, &terms, worlds)
}

fn two_sensors() -> Model {
    let quarter = Some(ratio(1, 4));
    let worlds: [World<'_>; 4] = [
        ("--", &[("e1", 0), ("e2", 0)], quarter),
        ("-+", &[("e1", 0), ("e2", 1)], quarter),
        ("+-", &[("e1", 1), ("e2", 0)], quarter),
        ("++", &[("e1", 1), ("e2", 1)], quarter),
    ];
    sensor_mean(&[("e2", 4)], &worlds)
}

fn one_sensor_twice() -> Model {
    let half = Some(ratio(1, 2));
    let worlds: [World<'_>; 2] = [("-", &[("e1", 0)], half), ("+", &[("e1", 1)], half)];
    sensor_mean(&[("e1", 4)], &worlds)
}

fn influence() -> Value {
    let range = |model: Model| {
        let result = model.project(0, &[]).comparison.unwrap();
        json!([
            text(result.delta_lower.amount()),
            text(result.delta_upper.amount())
        ])
    };
    // Probability that the mean equals each whole number of st from 6 to 14.
    let law = |model: Model| -> BTreeMap<String, Option<String>> {
        (6..=14)
            .map(|value| {
                let chance = model
                    .project(value, &[])
                    .comparison
                    .unwrap()
                    .zero_probability;
                (value.to_string(), chance.map(text))
            })
            .collect()
    };
    let secret = common_world(&["tenant-only"]);
    let hidden = secret.project(0, &[]);
    let shown = secret.project(0, &["tenant-only"]);
    let ancestry = shown.ancestry.unwrap();
    json!({
        "common_world": range(common_world(&[])),
        "separate_worlds": range(separate_worlds()),
        "two_sensors": law(two_sensors()),
        "one_sensor_twice": law(one_sensor_twice()),
        "restricted": {
            "without_grant": hidden,
            "with_grant": text(shown.comparison.unwrap().delta_lower.amount()),
            "ancestry_kept": secret.inputs.iter().all(|input| ancestry.contains(input.id())),
        },
    })
}

fn missing_root() -> Step {
    DecisionClaim::admit(&common_world(&[]).target, &[])?;
    Ok((json!("admitted without an uncertainty root"), 0))
}

/// Offer "u cancels" under the digest admitted for two separate latents.
fn false_proof() -> Step {
    let admitted = separate_worlds().spec.digest()?;
    common_world(&[]).resolve_as(&admitted)?;
    Ok((json!("admitted a cancellation nobody proved"), 0))
}

fn bounds() -> Step {
    let margin = outcome(3);
    let derive = |numerical: NumericalProofReceipt,
                  set: SetCoverageReceipt,
                  evidence: &ResolvedBoundEvidence<'_>|
     -> Result<Value, Refusal> {
        let statuses = BoundReceipt::derive(numerical, set, evidence, None)?.statuses;
        Ok(json!({"machine": statuses, "human": statuses.to_string()}))
    };
    let interval = |lower: i128, upper: i128, witnesses: &[PairedWitness]| {
        derive(
            numerical(lower, upper),
            exact_physical(),
            &verified(&margin, witnesses),
        )
    };
    let ends = [-4, -3, -1, 0, 1, 3, 4];
    let mut intervals = Vec::new();
    for lower in ends {
        for upper in ends.into_iter().filter(|upper| *upper >= lower) {
            intervals.push(json!([lower, upper, interval(lower, upper, &[])?]));
        }
    }
    for (lower, upper) in [(-2, -1), (4, 5), (-5, -4)] {
        intervals.push(json!([lower, upper, interval(lower, upper, &[])?]));
    }

    let mut no_enclosure = numerical(4, 5);
    no_enclosure.delta_outer = None;
    let infeasible = ResolvedBoundEvidence {
        feasibility: FeasibilityStatus::ProposedInfeasible,
        ..verified(&margin, &[])
    };
    let both_signs = [witness("w:high", 4), witness("w:low", -4)];

    // Coverage. Only the two bounds of each product leave this program, as exact fractions.
    let marginal = [estimated(1, 20); 100];
    let allocated = [estimated(1, 2000); 100];
    let exact = [ConstraintEvidence::Exact; 100];
    let mut one_estimated = exact;
    one_estimated[41] = estimated(1, 20);
    let union = joint(SamplingDependence::Arbitrary);
    let independent = joint(SamplingDependence::Independent);
    let status = |constraints: &[ConstraintEvidence], construction: Option<&JointConstruction>| {
        coverage(constraints, construction, 50).map(|receipt| receipt.status())
    };
    let chance = |den: u128, dependence| -> Result<Value, Refusal> {
        let bounds = joint_coverage(&[probability(1, den); 100], dependence)?;
        Ok(json!([text(bounds.lower), text(bounds.upper)]))
    };
    Ok((
        json!({
            "margin": 3,
            "intervals": intervals,
            "reversal_witnessed": interval(-4, 4, &both_signs)?,
            "no_enclosure": derive(no_enclosure, exact_physical(), &verified(&margin, &[]))?,
            "proposed_infeasible": derive(numerical(4, 5), exact_physical(), &infeasible)?,
            "coverage": {
                "independent_95": chance(20, SamplingDependence::Independent)?,
                "union_bound_2000": chance(2000, SamplingDependence::Arbitrary)?,
                "independent_2000": chance(2000, SamplingDependence::Independent)?,
                "marginal_stack": status(&marginal, Some(&independent))?,
                "allocated_by_union_bound": status(&allocated, Some(&union))?,
                "allocated_independent": status(&allocated, Some(&independent))?,
                "all_exact": status(&exact, None)?,
                "one_estimated": status(&one_estimated, None)?,
                "one_estimated_result":
                    derive(numerical(4, 5), coverage(&one_estimated, None, 50)?, &verified(&margin, &[]))?,
            },
        }),
        0,
    ))
}

/// The decision claims of the two steps above, audited as one report.
fn claim_audit() -> Step {
    let models = [
        stock(&[START, X_ONLY, Y_ONLY], [X, Y]),
        stock(&[START, X_ONLY, Y_ONLY, BOTH], [X, Y]),
        stock(&[START, X_ONLY, Y_ONLY, MORE_X, MORE_Y], [X, Y]),
        shared_tail(),
        common_world(&[]),
        separate_worlds(),
        two_sensors(),
    ];
    let roots = models
        .iter()
        .map(|model| Ok([model.resolve()?]))
        .collect::<Result<Vec<_>, UncertaintyError>>()?;
    let inputs: Vec<Vec<&QuantityClaim>> = models
        .iter()
        .map(|model| model.inputs.iter().collect())
        .collect();
    let report: Vec<AuditedDecision<'_>> = models
        .iter()
        .zip(&roots)
        .zip(&inputs)
        .map(|((model, root), inputs)| AuditedDecision {
            claim: &model.target,
            roots: root,
            inputs,
            reported: EvidenceClass::Derived,
        })
        .collect();
    let with = |extra: AuditedDecision<'_>| -> Result<Value, Refusal> {
        let mut planted = report.clone();
        planted.push(extra);
        let audit = ClaimAudit::of(&planted)?;
        Ok(json!({"audit": audit, "passes": audit.passes()}))
    };
    let audit = ClaimAudit::of(&report)?;
    let empty = ClaimAudit::of(&[]).map_err(Refusal::from);
    Ok((
        json!({
            "report": {"audit": audit, "passes": audit.passes()},
            "claim_without_root": with(AuditedDecision { roots: &[], ..report[0] })?,
            "upgraded_claim": with(AuditedDecision { reported: EvidenceClass::Measured, ..report[0] })?,
            "no_claims": empty.err().map(|refusal| refusal.brief()),
        }),
        0,
    ))
}

fn decision_card() -> Value {
    let card = full_card();
    let bytes = |card: &DecisionCard| to_jcs_bytes(card, DecodeBudget::standard()).unwrap();
    let decoded: DecisionCard = serde_json::from_slice(&bytes(&card)).unwrap();
    let mut sparse = card.clone();
    sparse.action_set.evidence_options.clear();
    sparse.evidence_cost.cost = None;
    let sparse_again: DecisionCard = serde_json::from_slice(&bytes(&sparse)).unwrap();

    let encoded = serde_json::to_value(&card).unwrap();
    let lint = |card: &Value| match lint_card_grants_nothing(card) {
        Ok(seen) => {
            let all = card_field_paths().iter().all(|path| seen.contains(*path));
            json!({"passes": true, "fields": seen.len(), "every_listed_field_seen": all})
        }
        Err(problem) => json!({"passes": false, "problem": problem}),
    };
    let mut planted_flag = encoded.clone();
    planted_flag["authority"]["authorized"] = json!(true);
    let mut planted_mandate = encoded.clone();
    planted_mandate["authority"]["proposed_plan_ref"] =
        json!({"id": "mandate:1", "permissions": ["reserve"]});

    let evsi = |prior| StatedEvidenceValue::Evsi {
        value: usd(65),
        prior,
    };
    let regret = || StatedEvidenceValue::RegretReduction { value: usd(90) };
    use EvidenceValueCriterion::{BayesExpected, MinimaxExpectedRegret, WorstRealization};
    let constructions: Vec<Value> = [
        ("no criterion", None, regret()),
        ("EVSI, Bayes, no prior", Some(BayesExpected), evsi(None)),
        (
            "EVSI, Bayes, prior",
            Some(BayesExpected),
            evsi(Some(prior())),
        ),
        (
            "EVSI, minimax",
            Some(MinimaxExpectedRegret),
            evsi(Some(prior())),
        ),
        ("EVSI, worst", Some(WorstRealization), evsi(Some(prior()))),
        ("regret, minimax", Some(MinimaxExpectedRegret), regret()),
        ("regret, worst", Some(WorstRealization), regret()),
    ]
    .into_iter()
    .map(|(name, criterion, stated)| json!([name, evidence_cost(criterion, stated).is_ok()]))
    .collect();
    json!({
        "round_trip": decoded == card && bytes(&decoded) == bytes(&card),
        "sparse_round_trip": sparse_again == sparse && sparse.validate().is_ok(),
        "valid": card.validate().is_ok(),
        "groups": encoded.as_object().unwrap().keys().collect::<Vec<_>>(),
        "lint": lint(&encoded),
        "planted_flag": lint(&planted_flag),
        "planted_mandate": lint(&planted_mandate),
        "constructions": constructions,
    })
}
