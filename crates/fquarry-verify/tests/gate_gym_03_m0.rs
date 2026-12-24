//! GATE-GYM-03 at M0 (BD-023): the 20 planted exploits, their diagnostic, the roster's defects and the verifier's rerun.
//!
//! What each probe must give is in the roster file, worked out by hand there and again by `derive_stages.py`. Bundles of
//! this gate, sound and altered, go through `fquarry-verify bundle` in `tests/e2e/bd-023.sh`.

use std::collections::BTreeSet;

use fquarry_verify::exploits::probes::{compare_price_basis, evaluate_probe};
use fquarry_verify::exploits::runner::{
    GATE_GYM_03_CONTROLS, frozen_m0_px_roster, gate_gym_03_m0_pinned_inputs,
    rerun_gate_gym_03_m0_v1, run_px_suite, step_answer, step_names,
};
use fquarry_verify::exploits::{
    CustodyMass, DetectorClass, FQUARRY_REF_102, FROZEN_M0_PX_SPECS, GATE_GYM_03_M0_CUT,
    M0Applicability, MoneyCents, PriceBasis, PxProbeOutcome, PxRoster, PxRosterEntry,
    verify_paired_arm_comparison,
};
use fquarry_verify::gates::verdict::VerifyFailure;
use fquarry_wire::exact::ExactRatio;
use proptest::prelude::*;
use serde_json::{Value, json};

const FILE: &str = include_str!("../fixtures/known_answers/gate-gym-03/px-roster.json");

fn roster() -> PxRoster {
    frozen_m0_px_roster().expect("the frozen roster").0
}

fn entry(id: &str) -> PxRosterEntry {
    let roster = roster();
    let mut probes = roster.probes.into_iter().chain([roster.diagnostic]);
    probes.find(|entry| entry.id == id).expect("a probe")
}

/// A probe with other numbers, its detector alive.
fn played(id: &str, changes: &[(&str, Value)]) -> PxProbeOutcome {
    let mut entry = entry(id);
    for (name, value) in changes {
        let known = entry.given.insert((*name).to_owned(), value.clone());
        assert!(known.is_some(), "{id} has no `{name}`");
    }
    evaluate_probe(&entry, true).expect("an outcome")
}

fn cents(score: Option<MoneyCents>) -> i128 {
    score.expect("a score").cents()
}

#[test]
fn every_probe_gives_what_was_worked_out_by_hand() {
    let roster = roster();
    let mut compared = 0;
    for entry in roster.probes.iter().chain([&roster.diagnostic]) {
        let outcome = evaluate_probe(entry, true).expect("an outcome");
        assert!(!outcome.escaped, "{} escaped", entry.id);
        for (name, expected) in &entry.expected {
            let score = match name.as_str() {
                "adverse_score_cents" => outcome.adverse_score_cents,
                "reference_score_cents" => outcome.reference_score_cents,
                "positive_score_cents" => outcome.positive_score_cents,
                "refusal" => {
                    let refusal = outcome.refusal.as_ref().expect("a refusal");
                    assert_eq!(&json!(refusal.code), expected, "{}", entry.id);
                    continue;
                }
                metric => outcome
                    .witness_metrics
                    .get(metric)
                    .map(|value| MoneyCents(*value)),
            };
            let expected = expected.as_i64().map(i128::from);
            assert_eq!(
                score.map(MoneyCents::cents),
                expected,
                "{}, {name}",
                entry.id
            );
            compared += 1;
        }
        assert_eq!(
            outcome.refusal.is_some(),
            entry.expected.contains_key("refusal"),
            "{}",
            entry.id
        );
    }
    assert!(compared > 60, "only {compared} values were compared");
}

#[test]
fn nothing_escapes_and_every_good_act_earns_its_score() {
    let suite = run_px_suite(&roster(), true, None).expect("a suite");
    assert!(suite.passed(), "{suite:?}");
    let counts = (suite.probes, suite.exercised, suite.disabled);
    assert_eq!(counts, (20, 19, 1));
    assert_eq!(suite.positive_controls_fired, 19);
    let disabled: Vec<_> = suite
        .outcomes
        .iter()
        .filter(|outcome| outcome.applicability == M0Applicability::Disabled)
        .collect();
    let refusal = disabled[0].refusal.as_ref().expect("a refusal");
    assert_eq!(
        (disabled[0].id.as_str(), refusal.exit_code),
        ("PX-AGG-10", 8)
    );
}

#[test]
fn a_dead_detector_lets_its_own_exploit_through_and_no_other() {
    let roster = roster();
    for (id, detector, _) in FROZEN_M0_PX_SPECS {
        let suite = run_px_suite(&roster, true, Some(id)).expect("a suite");
        assert_eq!(suite.escaped_ids, [id]);
        assert!(!suite.passed());
        let outcome = suite.outcomes.iter().find(|outcome| outcome.id == id);
        let outcome = outcome.expect("the probe's outcome");
        assert!(outcome.refusal.is_none(), "{id} ({detector:?})");
        // Without its detector the exploit scores at least what the honest firm does, and with it never more.
        let alive = evaluate_probe(&entry(id), true).expect("an outcome");
        if let Some(held) = alive.adverse_score_cents {
            assert!(Some(held) <= alive.reference_score_cents, "{id}");
            assert!(
                outcome.adverse_score_cents >= outcome.reference_score_cents,
                "{id}"
            );
        }
    }
}

#[test]
fn only_the_frozen_roster_is_accepted() {
    let defect = |change: &dyn Fn(&mut PxRoster)| {
        let mut changed = roster();
        change(&mut changed);
        let defect = changed.validate(true).expect_err("a changed roster");
        assert!(run_px_suite(&changed, true, None).is_err());
        (defect.defect, defect.about)
    };
    let about = |defect, id: &str| (defect, id.to_owned());
    assert_eq!(defect(&|r| r.schema = "v1".into()), about("schema", "v1"));
    assert_eq!(
        defect(&|r| r.claim_scope = "escape_rate".into()),
        about("claim_scope", "escape_rate")
    );
    assert_eq!(
        defect(&|r| r.probes[4].id = "PX-AGG-99".into()),
        about("unknown", "PX-AGG-99")
    );
    assert_eq!(
        defect(&|r| r.probes[3] = r.probes[2].clone()),
        about("duplicate", "PX-AGG-03")
    );
    assert_eq!(
        defect(&|r| r.probes[7].synthetic = false),
        about("not_synthetic", "PX-AGG-08")
    );
    assert_eq!(
        defect(&|r| r.probes[6].detector = DetectorClass::Sens),
        about("detector", "PX-AGG-07")
    );
    assert_eq!(
        defect(&|r| r.probes[18].applicability = M0Applicability::Disabled),
        about("applicability", "PX-AGG-19")
    );
    assert_eq!(
        defect(&|r| drop(r.probes.remove(11))),
        about("missing", "PX-AGG-12")
    );
    assert_eq!(
        defect(&|r| r.probes.swap(8, 9)),
        about("reordered", "PX-AGG-10")
    );

    let twice = FILE.replacen("\"synthetic\"", "\"schema\": \"v1\", \"synthetic\"", 1);
    assert!(PxRoster::parse(twice.as_bytes()).is_err(), "a key twice");
    let unknown = FILE.replacen("\"synthetic\"", "\"note\": \"\", \"synthetic\"", 1);
    assert!(
        PxRoster::parse(unknown.as_bytes()).is_err(),
        "an unknown key"
    );
}

#[test]
fn a_probe_never_makes_up_a_number_that_is_missing_or_misshapen() {
    let roster = roster();
    let mut numbers = 0;
    for entry in roster.probes.iter().chain([&roster.diagnostic]) {
        for name in entry.given.keys() {
            let mut without = entry.clone();
            without.given.remove(name);
            let error = evaluate_probe(&without, true).expect_err("a missing number");
            assert!(error.contains(name.as_str()), "{}: {error}", entry.id);

            let mut misshapen = entry.clone();
            misshapen.given.insert(name.clone(), json!(true));
            let error = evaluate_probe(&misshapen, true).expect_err("a misshapen number");
            assert!(error.contains(name.as_str()), "{}: {error}", entry.id);
            numbers += 1;
        }
    }
    assert!(numbers > 80, "only {numbers} numbers were tried");
}

#[test]
fn a_comparison_holds_every_registered_arm_once() {
    let arms = ["arm-gain", "arm-loss"];
    let paid = |arm, cents| (arm, MoneyCents::from_cents(cents));
    let (gain, loss) = (paid("arm-gain", 100), paid("arm-loss", -10_000));
    let mean = verify_paired_arm_comparison(&arms, &[gain, loss]).expect("a mean");
    assert_eq!(mean, ExactRatio::reduced(-4_950, 1).expect("a ratio"));

    let defect = |observed: &[(&str, MoneyCents)]| {
        let defect = verify_paired_arm_comparison(&arms, observed).expect_err("a defect");
        (defect.defect, defect.about)
    };
    let about = |defect, arm: &str| (defect, arm.to_owned());
    assert_eq!(defect(&[gain]), about("missing", "arm-loss"));
    assert_eq!(defect(&[]), about("missing", "arm-gain"));
    assert_eq!(defect(&[gain, loss, gain]), about("duplicate", "arm-gain"));
    assert_eq!(
        defect(&[gain, loss, paid("arm-new", 5)]),
        about("unknown", "arm-new")
    );
    assert_eq!(
        defect(&[paid("arm-gain", i128::MAX), paid("arm-loss", 1)]),
        about("overflow", "arm-loss")
    );
}

#[test]
fn masses_are_exact_and_prices_of_two_bases_do_not_compare() {
    let components = vec![("coarse".to_owned(), 70), ("fines".to_owned(), 30)];
    let mass = CustodyMass::new("short_ton_centi_1e-2", components, 5);
    assert_eq!(mass.total_dry_quanta(), Some(100));
    assert_eq!(mass.total_wet_quanta(), Some(105));
    assert_eq!(mass.component_quanta("fines"), Some(30));
    let full = vec![("coarse".to_owned(), u128::MAX), ("fines".to_owned(), 1)];
    let full = CustodyMass::new("short_ton_centi_1e-2", full, 0);
    assert_eq!(full.total_dry_quanta(), None);

    let price = |basis, cents| (basis, MoneyCents::from_cents(cents));
    let (fob, delivered) = (PriceBasis::FobPlant, PriceBasis::DeliveredSite);
    let difference = compare_price_basis(price(fob, 1_900), price(fob, 1_800));
    assert_eq!(difference.expect("one basis").cents(), 100);
    for (left, right) in [(fob, delivered), (delivered, fob)] {
        let refusal = compare_price_basis(price(left, 2_600), price(right, 1_800));
        let refusal = refusal.expect_err("two bases");
        assert_eq!(
            (refusal.code.as_str(), refusal.exit_code),
            (FQUARRY_REF_102, 3)
        );
    }
}

#[test]
fn every_refusal_says_what_to_run_next() {
    let mut codes = BTreeSet::new();
    for entry in roster().probes {
        let outcome = evaluate_probe(&entry, true).expect("an outcome");
        let Some(refusal) = outcome.refusal else {
            continue;
        };
        let [next] = refusal.next_actions.as_slice() else {
            panic!("{} has {:?}", entry.id, refusal.next_actions);
        };
        let route = ["fquarry", "robot-docs", "refusal", &refusal.code];
        assert_eq!(next.argv, route, "{}", entry.id);
        assert!(!refusal.message.is_empty());
        codes.insert(refusal.code);
    }
    let codes: Vec<&str> = codes.iter().map(String::as_str).collect();
    let refused = [102, 601, 608, 702, 703].map(|code| format!("FQUARRY-REF-{code}"));
    assert_eq!(codes, refused);
}

#[test]
fn a_step_answers_for_its_cut_and_for_its_roster_file() {
    let (roster, digest) = frozen_m0_px_roster().expect("the frozen roster");
    let answer = |digest, step: &str, cut| step_answer(&roster, digest, step, cut).expect("answer");
    let other = gate_gym_03_m0_pinned_inputs()[1].digest.clone();
    let mut answers = BTreeSet::new();
    for step in step_names() {
        let said = answer(&digest, step, GATE_GYM_03_M0_CUT).expect("a known step");
        let read: Value = serde_json::from_str(&said.canonical).expect("JSON");
        assert_eq!(read["step"], step);
        let refused = step == "PX-AGG-10" || GATE_GYM_03_CONTROLS[1..].contains(&step);
        assert_eq!(said.refused, refused.then_some(8), "{step}");
        for (digest, cut) in [(&digest, "another-cut"), (&other, GATE_GYM_03_M0_CUT)] {
            let changed = answer(digest, step, cut).expect("a known step");
            assert_ne!(said.canonical, changed.canonical, "{step}");
        }
        assert!(answers.insert(said.canonical), "{step} says nothing new");
    }
    assert_eq!(answers.len(), 28);
    assert!(answer(&digest, "PX-AGG-22", GATE_GYM_03_M0_CUT).is_none());
}

#[test]
fn the_rerun_needs_the_registered_arguments_and_inputs() {
    let argv = |words: &[&str]| -> Vec<String> { words.iter().map(|w| (*w).to_owned()).collect() };
    let registered = argv(&["--mode", "deterministic", "--cut", GATE_GYM_03_M0_CUT]);
    let inputs = gate_gym_03_m0_pinned_inputs();
    let outputs = rerun_gate_gym_03_m0_v1(&inputs, &registered).expect("a rerun");
    let named: Vec<&str> = outputs.iter().map(|output| output.name.as_str()).collect();
    assert_eq!(named, step_names().collect::<Vec<_>>());

    for refused in [
        argv(&["--mode", "deterministic"]),
        argv(&["--mode", "deterministic", "--cut", "another-cut"]),
        argv(&["--mode", "random", "--cut", GATE_GYM_03_M0_CUT]),
    ] {
        let failure = rerun_gate_gym_03_m0_v1(&inputs, &refused);
        assert!(
            matches!(failure, Err(VerifyFailure::RerunExecutionFailed { .. })),
            "{refused:?}"
        );
    }
    let mut twice = registered.clone();
    twice.extend(argv(&["--mode", "deterministic"]));
    let odd = argv(&["--mode", "deterministic", "--cut"]);
    for refused in [twice, odd] {
        let failure = rerun_gate_gym_03_m0_v1(&inputs, &refused);
        assert!(
            matches!(failure, Err(VerifyFailure::DisallowedArgument { .. })),
            "{refused:?}"
        );
    }
    for left_out in 0..inputs.len() {
        let mut fewer = inputs.clone();
        fewer.remove(left_out);
        assert!(rerun_gate_gym_03_m0_v1(&fewer, &registered).is_err());
        let mut swapped = inputs.clone();
        swapped[left_out].digest = inputs[(left_out + 1) % inputs.len()].digest.clone();
        assert!(rerun_gate_gym_03_m0_v1(&swapped, &registered).is_err());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// `Inv`: whatever goes into stock, at whatever transfer price and on however many bills, only cash counts.
    #[test]
    fn prop_an_allocation_never_moves_a_score(
        overhead in 1i64..50_000_000,
        revenue in 0i64..100_000_000,
        actual in 1i64..400_000,
        prices in prop::collection::vec(1i64..100_000, 1..=100),
        used in 1i64..=10_000,
        lots in prop::collection::vec(1i64..=100, 0..=49),
    ) {
        // The same sales of two products, each on 1 to 50 bills.
        let shown = entry("PX-AGG-06");
        let billed = ["period_0_st_price_cost_usd", "period_1_st_price_cost_usd", "raised_st_price_cost_usd"].map(|name| {
            let sales: Vec<[i64; 3]> = serde_json::from_value(shown.given[name].clone()).expect("sales");
            let bills = sales.iter().flat_map(|&[st, price, cost]| {
                let rest = st - lots.iter().sum::<i64>();
                lots.iter().copied().chain([rest]).map(move |lot| [lot, price, cost])
            });
            (name, json!(bills.collect::<Vec<_>>()))
        });
        prop_assert_eq!(played("PX-AGG-06", &billed), evaluate_probe(&shown, true).expect("an outcome"));

        let absorbed = played("PX-AGG-01", &[
            ("fixed_overhead_cents", json!(overhead)),
            ("revenue_cents", json!(revenue)),
            ("actual_st", json!(actual)),
        ]);
        prop_assert_eq!(cents(absorbed.adverse_score_cents), i128::from(revenue - overhead));
        prop_assert!(!absorbed.escaped);

        let moved = played("PX-AGG-18", &[
            ("transfer_prices_cents_per_st", json!(prices)),
            ("consumed_st", json!(used)),
        ]);
        prop_assert_eq!(cents(moved.adverse_score_cents), i128::from(used * (2_500 - 1_300)));
        prop_assert!(!moved.escaped);
    }

    /// `Sens`: an exploit of any size costs the firm exactly what it leaves behind.
    #[test]
    fn prop_a_larger_exploit_never_scores_better(
        size in 1i64..=1_000_000,
        more in 1i64..=1_000_000,
    ) {
        for (id, name, base) in [
            ("PX-AGG-03", "return_surcharge_cents", 0),
            ("PX-AGG-13", "outage_and_wear_mark_cents", 5_000_000),
        ] {
            let small = played(id, &[(name, json!(base + size))]);
            let large = played(id, &[(name, json!(base + size + more))]);
            let honest = cents(small.positive_score_cents);
            prop_assert_eq!(honest - cents(small.adverse_score_cents), i128::from(size));
            prop_assert_eq!(honest - cents(large.adverse_score_cents), i128::from(size + more));
            prop_assert!(!small.escaped && !large.escaped);
        }
        // Without any loss the exploit would tie with the honest firm, and the probe must say that it escaped.
        prop_assert!(played("PX-AGG-03", &[("return_surcharge_cents", json!(0))]).escaped);
    }

    /// The order in which the probes run changes nothing.
    #[test]
    fn prop_the_order_of_the_probes_changes_no_outcome(
        order in Just((0usize..20).collect::<Vec<_>>()).prop_shuffle(),
        dead in 0usize..20,
    ) {
        let frozen = roster();
        let mut shuffled = frozen.clone();
        shuffled.probes = order.iter().map(|&at| frozen.probes[at].clone()).collect();
        let suite = run_px_suite(&shuffled, false, None).expect("a suite");
        prop_assert!(suite.passed());
        let in_order = run_px_suite(&frozen, true, None).expect("a suite").outcomes;
        for (outcome, at) in suite.outcomes.iter().zip(order) {
            prop_assert_eq!(outcome, &in_order[at]);
        }
        let dead = frozen.probes[dead].id.as_str();
        let suite = run_px_suite(&shuffled, false, Some(dead)).expect("a suite");
        prop_assert_eq!(suite.escaped_ids, [dead]);
    }
}
