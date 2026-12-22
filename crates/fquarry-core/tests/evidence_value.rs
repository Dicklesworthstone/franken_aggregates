//! Hand-derived synthetic finite evidence controls (BD-040, plan §27.4).
//! Producer tests do not issue independent gate receipts.
use fquarry_core::contract::uncertainty::JointWorldId;
use fquarry_core::contract::{EvidenceValueCriterion, evidence_value::*};
use fquarry_core::money::{
    Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
    MixConvention, MoneyBasis, MoneyError, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
};
use fquarry_wire::exact::PosixNanos;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn ratio(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}
fn world(id: &str) -> JointWorldId {
    JointWorldId::new(id).unwrap()
}
fn basis() -> MoneyBasis {
    MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(10),
        "synthetic-common-horizon",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .unwrap()
}
fn money(value: i128) -> ExactMoney {
    ExactMoney::new(basis(), ExactRatio::from_integer(value))
}
fn both_actions() -> BTreeSet<String> {
    BTreeSet::from(["act".to_owned(), "fallback".to_owned()])
}
fn fixture() -> FiniteEvidenceStudy {
    FiniteEvidenceStudy {
        schema: FINITE_EVIDENCE_SCHEMA.to_owned(),
        criterion: EvidenceValueCriterion::MinimaxExpectedRegret,
        policy_class: EvidencePolicyClass::DeterministicObservable,
        decision_at: PosixNanos(10),
        exercise_deadline: PosixNanos(100),
        actions: vec!["act".to_owned(), "fallback".to_owned()],
        fallback_action: "fallback".to_owned(),
        no_study_actions: both_actions(),
        states: vec![
            EvidenceState {
                world: world("H"),
                payoffs: BTreeMap::from([
                    ("act".to_owned(), money(200)),
                    ("fallback".to_owned(), money(0)),
                ]),
                lawful_actions: both_actions(),
            },
            EvidenceState {
                world: world("L"),
                payoffs: BTreeMap::from([
                    ("act".to_owned(), money(-1200)),
                    ("fallback".to_owned(), money(0)),
                ]),
                lawful_actions: both_actions(),
            },
        ],
        outcomes: vec![
            EvidenceOutcome {
                id: "+".to_owned(),
                available_at: PosixNanos(20),
                likelihoods: BTreeMap::from([
                    (world("H"), ratio(19, 20)),
                    (world("L"), ratio(1, 20)),
                ]),
                available_actions: both_actions(),
            },
            EvidenceOutcome {
                id: "-".to_owned(),
                available_at: PosixNanos(20),
                likelihoods: BTreeMap::from([
                    (world("H"), ratio(1, 20)),
                    (world("L"), ratio(19, 20)),
                ]),
                available_actions: both_actions(),
            },
        ],
        cost: money(50),
        max_policies: MAX_EVIDENCE_POLICIES,
    }
}

#[test]
fn ka_agg_26_values_noisy_evidence_without_eliminating_a_world() {
    // No prior: fallback worst regret 200. Act on + yields H:.05*200=10,
    // L:.05*1200=60. Cost 50 once gives 110, improving regret by 90.
    let result = evaluate_finite_evidence(&fixture()).unwrap();
    assert_eq!(result.no_study.action, "fallback");
    assert_eq!(result.no_study.worst_regret, money(200));
    assert_eq!(result.no_study.binding_worlds, vec![world("H")]);
    assert_eq!(result.with_study.outcome_actions["+"], "act");
    assert_eq!(result.with_study.outcome_actions["-"], "fallback");
    assert_eq!(result.with_study.state_regrets[&world("H")], money(10));
    assert_eq!(result.with_study.state_regrets[&world("L")], money(60));
    assert_eq!(result.with_study.worst_regret_before_cost, money(60));
    assert_eq!(result.with_study.cost, money(50));
    assert_eq!(result.with_study.worst_regret_after_cost, money(110));
    assert_eq!(result.with_study.binding_worlds, vec![world("L")]);
    assert_eq!(result.net_regret_reduction, money(90));
    assert_eq!(result.selected, EvidenceSelection::Study);
    assert_eq!(result.evaluated_policies, 4);
    for branch in &result.branches {
        assert_eq!(branch.compatible_worlds, vec![world("H"), world("L")]);
        assert_eq!(branch.eligible_actions, vec!["fallback", "act"]);
    }
    assert!(!result.confers_side_effect_authority);
    let encoded = serde_json::to_value(&result).unwrap();
    assert_eq!(encoded["coverage"], "ConditionalOnDeclaredWorlds");
    assert_eq!(encoded["policy_class"], "DeterministicObservable");
    assert!(
        encoded["no_claim_flags"]
            .as_object()
            .unwrap()
            .values()
            .all(|flag| flag == false)
    );
}

#[test]
fn adversary_and_cost_ties_remain_distinct() {
    let mut study = fixture();
    study.criterion = EvidenceValueCriterion::WorstRealization;
    let result = evaluate_finite_evidence(&study).unwrap();
    assert!(
        result
            .with_study
            .outcome_actions
            .values()
            .all(|action| action == "fallback")
    );
    assert_eq!(result.with_study.worst_regret_before_cost, money(200));
    assert_eq!(result.with_study.worst_regret_after_cost, money(250));
    assert_eq!(result.net_regret_reduction, money(-50));
    assert_eq!(result.selected, EvidenceSelection::NoStudy);
    study.criterion = EvidenceValueCriterion::MinimaxExpectedRegret;
    for (cost, expected, selected) in [
        (0, 140, EvidenceSelection::Study),
        (140, 0, EvidenceSelection::NoStudy),
        (141, -1, EvidenceSelection::NoStudy),
    ] {
        study.cost = money(cost);
        let result = evaluate_finite_evidence(&study).unwrap();
        assert_eq!(result.with_study.worst_regret_before_cost, money(60));
        assert_eq!(result.with_study.worst_regret_after_cost, money(60 + cost));
        assert_eq!(result.net_regret_reduction, money(expected));
        assert_eq!(result.selected, selected);
    }
}

#[test]
fn noisy_positive_never_grants_a_missing_permit() {
    let mut study = fixture();
    study.states[1].lawful_actions.remove("act");
    // Illegal high payoff cannot enter either comparator or become authorized.
    study.states[1]
        .payoffs
        .insert("act".to_owned(), money(i128::MAX));
    let result = evaluate_finite_evidence(&study).unwrap();
    assert_eq!(result.no_study.state_regrets[&world("L")], money(0));
    assert_eq!(result.no_study.worst_regret, money(200));
    assert_eq!(result.with_study.worst_regret_before_cost, money(200));
    assert_eq!(result.net_regret_reduction, money(-50));
    assert_eq!(result.evaluated_policies, 1);
    assert!(
        result
            .branches
            .iter()
            .all(|branch| branch.eligible_actions == vec!["fallback"])
    );
}

#[test]
fn zero_likelihood_errors_do_not_constrain_lawful_branches() {
    let mut study = fixture();
    study.states[1].lawful_actions.remove("act");
    study.outcomes[0].likelihoods =
        BTreeMap::from([(world("H"), ratio(1, 1)), (world("L"), ratio(0, 1))]);
    study.outcomes[1].likelihoods =
        BTreeMap::from([(world("H"), ratio(0, 1)), (world("L"), ratio(1, 1))]);
    for criterion in [
        EvidenceValueCriterion::MinimaxExpectedRegret,
        EvidenceValueCriterion::WorstRealization,
    ] {
        study.criterion = criterion;
        let result = evaluate_finite_evidence(&study).unwrap();
        assert_eq!(result.branches[0].compatible_worlds, vec![world("H")]);
        assert_eq!(result.branches[1].compatible_worlds, vec![world("L")]);
        assert_eq!(result.with_study.outcome_actions["+"], "act");
        assert_eq!(result.with_study.outcome_actions["-"], "fallback");
        assert_eq!(result.with_study.worst_regret_before_cost, money(0));
        assert_eq!(result.net_regret_reduction, money(150));
    }
}

#[test]
fn late_result_falls_back_without_erasing_forgone_value() {
    let mut study = fixture();
    for outcome in &mut study.outcomes {
        outcome.available_at = PosixNanos(101);
    }
    let result = evaluate_finite_evidence(&study).unwrap();
    assert_eq!(result.no_study.worst_regret, money(200));
    assert_eq!(result.with_study.worst_regret_before_cost, money(200));
    assert_eq!(result.with_study.worst_regret_after_cost, money(250));
    assert_eq!(result.net_regret_reduction, money(-50));
    assert_eq!(result.selected, EvidenceSelection::NoStudy);
    assert!(result.branches.iter().all(|branch| branch.after_deadline));
    assert!(
        result
            .with_study
            .outcome_actions
            .values()
            .all(|action| action == "fallback")
    );
    for outcome in &mut study.outcomes {
        outcome.available_at = study.exercise_deadline;
    }
    assert_eq!(
        evaluate_finite_evidence(&study)
            .unwrap()
            .net_regret_reduction,
        money(90)
    );
}

#[test]
fn phantom_opportunities_do_not_change_the_shared_comparator() {
    let mut study = fixture();
    let expected = evaluate_finite_evidence(&study).unwrap();
    study.actions.push("phantom".to_owned());
    study.states[0]
        .payoffs
        .insert("phantom".to_owned(), money(0));
    study.states[1]
        .payoffs
        .insert("phantom".to_owned(), money(2000));
    for state in &mut study.states {
        state.lawful_actions.insert("phantom".to_owned());
    }
    assert_eq!(evaluate_finite_evidence(&study).unwrap(), expected);
    study.outcomes[0]
        .available_actions
        .insert("phantom".to_owned());
    assert!(matches!(
        evaluate_finite_evidence(&study),
        Err(EvidenceValueError::InvalidModel(_))
    ));
}

#[test]
fn observation_noise_can_randomize_actions_without_a_state_prior() {
    let mut study = fixture();
    study.cost = money(0);
    // Identical 1/7,6/7 outcomes have no information, but supply randomization
    // absent from the deterministic no-study class. Both regrets are 1200/7.
    for (index, probability) in [ratio(1, 7), ratio(6, 7)].into_iter().enumerate() {
        study.outcomes[index]
            .likelihoods
            .values_mut()
            .for_each(|p| *p = probability);
    }
    let result = evaluate_finite_evidence(&study).unwrap();
    assert_eq!(
        result.with_study.worst_regret_before_cost.amount(),
        ratio(1200, 7)
    );
    assert_eq!(result.net_regret_reduction.amount(), ratio(200, 7));
    assert_eq!(
        result.with_study.binding_worlds,
        vec![world("H"), world("L")]
    );
    assert_eq!(result.with_study.outcome_actions["+"], "act");
    assert_eq!(result.with_study.outcome_actions["-"], "fallback");
    for outcome in &mut study.outcomes {
        outcome
            .likelihoods
            .values_mut()
            .for_each(|p| *p = ratio(1, 2));
    }
    let fair = evaluate_finite_evidence(&study).unwrap();
    assert_eq!(fair.net_regret_reduction, money(0));
    assert_eq!(fair.selected, EvidenceSelection::NoStudy);
}

#[test]
fn input_order_and_wire_round_trip_preserve_results() {
    let original = fixture();
    let expected = evaluate_finite_evidence(&original).unwrap();
    let mut reordered = original.clone();
    reordered.states.reverse();
    reordered.actions.reverse();
    reordered.outcomes.reverse();
    assert_eq!(evaluate_finite_evidence(&reordered).unwrap(), expected);
    let decoded: FiniteEvidenceStudy =
        serde_json::from_slice(&serde_json::to_vec(&reordered).unwrap()).unwrap();
    assert_eq!(decoded, reordered);
    assert_eq!(evaluate_finite_evidence(&decoded).unwrap(), expected);
}

#[test]
fn fallback_wins_action_ties_even_when_its_identifier_sorts_last() {
    let mut study = fixture();
    study.cost = money(0);
    for state in &mut study.states {
        state.payoffs.insert("act".to_owned(), money(0));
    }
    let result = evaluate_finite_evidence(&study).unwrap();
    assert_eq!(result.no_study.action, "fallback");
    assert!(
        result
            .with_study
            .outcome_actions
            .values()
            .all(|action| action == "fallback")
    );
    assert_eq!(result.selected, EvidenceSelection::NoStudy);
}

#[test]
fn full_basis_checked_even_for_nonselected_payoffs() {
    for (path, replacement) in [
        ("/unit/id", json!("other/USD")),
        ("/unit/version", json!("v2")),
        ("/currency", json!("EUR")),
        ("/decimal_places", json!(3)),
        ("/price_date", json!("11")),
        ("/period_basis", json!("other-horizon")),
        ("/price/freight", json!("Delivered")),
        ("/price/freight_adjustment", json!("Unadjusted")),
        ("/price/perimeter", json!("Organic")),
        ("/price/mix", json!("MatchedCohort")),
        ("/price/rebates", json!("Gross")),
        ("/price/tax", json!("Inclusive")),
        ("/rounding", json!("TexasHalfUp")),
    ] {
        let mut encoded = serde_json::to_value(basis()).unwrap();
        *encoded.pointer_mut(path).unwrap() = replacement;
        let changed: MoneyBasis = serde_json::from_value(encoded).unwrap();
        let mut study = fixture();
        study.states[1].lawful_actions.remove("act");
        study.states[1]
            .payoffs
            .insert("act".to_owned(), ExactMoney::new(changed, ratio(-1200, 1)));
        assert_eq!(
            evaluate_finite_evidence(&study),
            Err(EvidenceValueError::Money(MoneyError::IncompatibleBasis)),
            "{path}"
        );
    }
}

#[test]
fn overflow_refuses_without_wrapping_or_partial_result() {
    let mut study = fixture();
    study.states[0]
        .payoffs
        .insert("act".to_owned(), money(i128::MAX));
    study.states[0]
        .payoffs
        .insert("fallback".to_owned(), money(-1));
    let error = evaluate_finite_evidence(&study).unwrap_err();
    assert_eq!(error, EvidenceValueError::Money(MoneyError::Overflow));
    assert_eq!(error.code(), "FQUARRY-REF-104");
    assert_eq!(error.exit_code(), 3);
    study = fixture();
    study.cost = money(i128::MAX);
    assert_eq!(
        evaluate_finite_evidence(&study),
        Err(EvidenceValueError::Money(MoneyError::Overflow))
    );
}

/// One named edit that makes a valid study illegal.
type IllegalEdit = (&'static str, fn(&mut FiniteEvidenceStudy));

#[test]
fn incomplete_diagnostics_rosters_and_illegal_time_models_refuse() {
    let cases: &[IllegalEdit] = &[
        ("missing likelihood", |s| {
            s.outcomes[0].likelihoods.remove(&world("H"));
        }),
        ("extra world", |s| {
            s.outcomes[0]
                .likelihoods
                .insert(world("extra"), ratio(1, 2));
        }),
        ("probability sum", |s| {
            s.outcomes[0].likelihoods.insert(world("H"), ratio(9, 10));
        }),
        ("negative probability", |s| {
            s.outcomes[0].likelihoods.insert(world("H"), ratio(-1, 20));
        }),
        ("probability over one", |s| {
            s.outcomes[0].likelihoods.insert(world("H"), ratio(21, 20));
        }),
        ("zero support", |s| {
            s.outcomes[0]
                .likelihoods
                .values_mut()
                .for_each(|p| *p = ratio(0, 1));
            s.outcomes[1]
                .likelihoods
                .values_mut()
                .for_each(|p| *p = ratio(1, 1));
        }),
        ("early result", |s| {
            s.outcomes[0].available_at = PosixNanos(9);
        }),
        ("early deadline", |s| {
            s.exercise_deadline = PosixNanos(9);
        }),
        ("negative cost", |s| {
            s.cost = money(-1);
        }),
        ("no baseline fallback", |s| {
            s.no_study_actions.remove("fallback");
        }),
        ("no result fallback", |s| {
            s.outcomes[0].available_actions.remove("fallback");
        }),
        ("illegal fallback", |s| {
            s.states[0].lawful_actions.remove("fallback");
        }),
        ("unknown action", |s| {
            s.outcomes[0]
                .available_actions
                .insert("clairvoyant".to_owned());
        }),
        ("missing payoff", |s| {
            s.states[0].payoffs.remove("fallback");
        }),
        ("duplicate world", |s| {
            s.states.push(s.states[0].clone());
        }),
        ("duplicate action", |s| {
            s.actions.push("act".to_owned());
        }),
        ("duplicate result", |s| {
            s.outcomes.push(s.outcomes[0].clone());
        }),
        ("invalid identifier", |s| {
            s.outcomes[0].id = "result with spaces".to_owned();
        }),
    ];
    for (name, mutate) in cases {
        let mut study = fixture();
        mutate(&mut study);
        assert!(
            matches!(
                evaluate_finite_evidence(&study),
                Err(EvidenceValueError::InvalidModel(_))
            ),
            "{name}"
        );
    }
}

#[test]
fn unsupported_prior_and_clairvoyant_policy_inputs_refuse() {
    let mut study = fixture();
    study.criterion = EvidenceValueCriterion::BayesExpected;
    assert_eq!(
        evaluate_finite_evidence(&study),
        Err(EvidenceValueError::UnsupportedCriterion)
    );
    let mut encoded = serde_json::to_value(fixture()).unwrap();
    encoded["outcomes"][0]["world_actions"] = json!({"H":"act", "L":"fallback"});
    assert!(serde_json::from_value::<FiniteEvidenceStudy>(encoded).is_err());
    let mut encoded = serde_json::to_value(fixture()).unwrap();
    encoded["policy_class"] = json!("RandomizedGlobalOptimum");
    assert!(serde_json::from_value::<FiniteEvidenceStudy>(encoded).is_err());
}

#[test]
fn complete_policy_and_arithmetic_work_bounded_before_search() {
    let mut study = fixture();
    for limit in [3, 0, MAX_EVIDENCE_POLICIES + 1] {
        study.max_policies = limit;
        assert!(matches!(
            evaluate_finite_evidence(&study),
            Err(EvidenceValueError::BudgetExceeded(_))
        ));
    }
    // 3^8=6561 policies fit the policy limit but64*8*6561 terms exceed
    // the separate work ceiling. No partial policy search is returned.
    let mut study = fixture();
    study.actions.push("hold".to_owned());
    study.no_study_actions.insert("hold".to_owned());
    let template = study.states[0].clone();
    study.states = (0..MAX_EVIDENCE_STATES)
        .map(|index| {
            let mut state = template.clone();
            state.world = world(&format!("world-{index:02}"));
            state.payoffs.insert("hold".to_owned(), money(0));
            state.lawful_actions.insert("hold".to_owned());
            state
        })
        .collect();
    study.outcomes = (0..MAX_EVIDENCE_OUTCOMES)
        .map(|index| EvidenceOutcome {
            id: format!("result-{index}"),
            available_at: PosixNanos(20),
            likelihoods: study
                .states
                .iter()
                .map(|state| (state.world.clone(), ratio(1, 8)))
                .collect(),
            available_actions: study.actions.iter().cloned().collect(),
        })
        .collect();
    assert_eq!(
        evaluate_finite_evidence(&study),
        Err(EvidenceValueError::BudgetExceeded(
            "policy-state-outcome work exceeds its budget"
        ))
    );
}
