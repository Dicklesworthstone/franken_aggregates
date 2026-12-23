//! BD-010.01: the schedule search over the intake program, its planted controls, and a comparison of the
//! explorer with a brute-force enumeration written here.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use asupersync::lab::exact_explorer::ExactScheduleExplorer;
use asupersync::lab::{ExactScheduleLimits, LabConfig, LabRuntime};
use asupersync::runtime::yield_now;
use asupersync::types::Budget;
use fquarry_runtime::lab_harness::{
    AdverseSchedulePoint, LabFaultInjection, LabIntakeTrace, PLANTED_ORDER, check_lab_trace,
    finished_trace, run_lab_intake_schedule, run_lab_intake_schedule_with_fault,
};
use fquarry_runtime::lab_search::{
    Coverage, PointSearch, SEARCH_SEED, ScheduleSearchLimits, ScheduleSearchReport,
    SearchTermination, install_point, replay_schedule, search_fault_with_seeds, search_point,
    search_schedules,
};
use proptest::prelude::*;

/// Enough runs to pass the planted order; the registered 200,000 per point run in `tests/e2e/bd-010.01.sh`.
const TEST_LIMITS: ScheduleSearchLimits = ScheduleSearchLimits {
    max_runs: 3_000,
    ..ScheduleSearchLimits::REGISTERED
};
const PLANTED: LabFaultInjection = LabFaultInjection::PlantedReleaseBeforeReap;

fn search(limits: ScheduleSearchLimits, point: AdverseSchedulePoint) -> PointSearch {
    let (found, failing) = search_point(limits, point, LabFaultInjection::None).unwrap();
    assert!(failing.is_none(), "{:?}", found.search.failure);
    found
}

#[test]
fn every_point_is_searched_and_no_schedule_fails_the_shared_check() {
    let points: Vec<_> = AdverseSchedulePoint::ALL
        .iter()
        .map(|&point| search(TEST_LIMITS, point))
        .collect();
    for found in &points {
        let (point, search) = (found.point, &found.search);
        assert!(search.incomplete_runs.is_empty(), "{found:?}");
        assert_eq!(search.unsupported_reason, None, "{point:?}");
        assert_eq!(search.completed_schedules, search.runs);
        assert!(found.distinct_orders > 1, "{point:?}");
        assert_eq!(
            search.coverage == Coverage::Exhausted,
            search.pending_prefixes == 0,
            "{point:?} stopped early without exhausting its schedules"
        );
    }

    let report = ScheduleSearchReport::new(TEST_LIMITS, points);
    report.check().unwrap();

    let mut missing = report.clone();
    missing.points.remove(4);
    assert!(missing.check().unwrap_err().contains("not all nine points"));

    let mut overstated = report.clone();
    let bounded = overstated
        .points
        .iter_mut()
        .find(|p| p.search.coverage == Coverage::Bounded)
        .expect("3,000 runs do not exhaust every point");
    bounded.search.coverage = Coverage::Exhausted;
    assert!(overstated.check().unwrap_err().contains("more coverage"));

    let mut other_limits = report.clone();
    other_limits.limits.max_runs += 1;
    assert!(other_limits.check().unwrap_err().contains("other limits"));
    assert_ne!(other_limits.digest(), report.digest());
}

#[test]
fn exhausted_is_claimed_only_with_nothing_left_and_nothing_dropped() {
    use SearchTermination::{
        CheckFailed, IncompleteRun, PrefixQueueLimit, RunLimit, SearchExhausted,
    };
    assert_eq!(Coverage::of(SearchExhausted, 0, 0), Coverage::Exhausted);
    assert_eq!(Coverage::of(SearchExhausted, 1, 0), Coverage::Bounded);
    assert_eq!(Coverage::of(SearchExhausted, 0, 1), Coverage::Bounded);
    for other in [RunLimit, PrefixQueueLimit, IncompleteRun, CheckFailed] {
        assert_eq!(Coverage::of(other, 0, 0), Coverage::Bounded, "{other:?}");
    }

    let one_run = ScheduleSearchLimits {
        max_runs: 1,
        ..TEST_LIMITS
    };
    let found = search(one_run, AdverseSchedulePoint::NormalCommit).search;
    assert_eq!((found.runs, found.completed_schedules), (1, 1));
    assert_eq!(found.termination, RunLimit);
    assert_eq!(found.coverage, Coverage::Bounded);
    assert!(found.pending_prefixes > 0);

    let short_queue = ScheduleSearchLimits {
        max_pending_prefixes: 2,
        ..TEST_LIMITS
    };
    let found = search(short_queue, AdverseSchedulePoint::NormalCommit).search;
    assert_eq!(found.termination, PrefixQueueLimit);
    assert!(found.omitted_prefixes > 0);
    assert_eq!(found.coverage, Coverage::Bounded);

    let short_runs = ScheduleSearchLimits {
        max_runs: 10,
        max_work_per_run: 5,
        ..TEST_LIMITS
    };
    let found = search(short_runs, AdverseSchedulePoint::NormalCommit).search;
    assert_eq!(found.termination, IncompleteRun);
    assert_eq!(found.incomplete_runs["WorkLimit"], 10);
    assert_eq!(found.completed_schedules, 0);
    assert_eq!(found.coverage, Coverage::Bounded);
}

#[test]
fn a_zero_limit_is_refused_before_any_run() {
    let zeros: [fn(&mut ScheduleSearchLimits); 5] = [
        |l| l.max_runs = 0,
        |l| l.max_work_per_run = 0,
        |l| l.max_dispatches_per_run = 0,
        |l| l.max_pending_prefixes = 0,
        |l| l.max_inventory_entries = 0,
    ];
    for zero in zeros {
        let mut limits = TEST_LIMITS;
        zero(&mut limits);
        assert_ne!(limits.digest(), TEST_LIMITS.digest());
        let refused = search_schedules(
            limits,
            |_| -> () { panic!("a program was installed under a zero limit") },
            |(), _| Ok(()),
        );
        assert!(refused.unwrap_err().contains("ZeroLimit"));
    }
}

#[test]
fn the_search_finds_the_planted_order_and_its_saved_schedule_replays_the_failure() {
    let point = AdverseSchedulePoint::NormalCommit;
    let (found, failing) = search_point(TEST_LIMITS, point, PLANTED).unwrap();
    let failing = failing.expect("the search must reach the planted order");
    assert_eq!(found.search.termination, SearchTermination::CheckFailed);
    assert_eq!(found.search.coverage, Coverage::Bounded);
    assert_eq!(found.search.runs, failing.run);
    assert!(failing.message.contains("released before the worker"));

    // The prefix replays it in this process: the same order, and the same failed check.
    let limits = ExactScheduleLimits::new(1, 64, 64, 64, 16);
    let explorer = ExactScheduleExplorer::new(LabConfig::new(SEARCH_SEED), limits);
    let mut installed = None;
    let run = explorer
        .replay(&failing.prefix, |lab| {
            installed = Some(install_point(lab, point, PLANTED));
        })
        .unwrap();
    let trace = finished_trace(&installed.unwrap(), &run.lab);
    assert_eq!(trace.interleaving_steps[..5], PLANTED_ORDER);
    assert_eq!(check_lab_trace(&trace), Err(failing.message.clone()));

    // The complete receipt replays it from bytes. Without the planted fault the same order is correct.
    let bytes = failing.schedule.to_canonical_bytes().unwrap();
    assert_eq!(
        replay_schedule(&bytes, point, PLANTED).unwrap(),
        Err(failing.message)
    );
    assert_eq!(
        replay_schedule(&bytes, point, LabFaultInjection::None).unwrap(),
        Ok(())
    );
    let mut damaged = bytes;
    damaged[40] ^= 1;
    assert!(replay_schedule(&damaged, point, PLANTED).is_err());
}

#[test]
fn seeds_report_whether_they_find_the_planted_order() {
    let point = AdverseSchedulePoint::NormalCommit;
    let seeds = search_fault_with_seeds(1_000, point, PLANTED);
    assert_eq!(seeds.seeds, 1_000);
    assert_eq!(seeds.failing_seeds > 0, seeds.first_failing_seed.is_some());
    let healthy = search_fault_with_seeds(1_000, point, LabFaultInjection::None);
    assert_eq!(healthy.failing_seeds, 0);
}

/// The two publication bugs that BD-010 names. The seeds reach both, and each one fails its own requirement.
/// The bounded search reaches the wrong write order; 3,000 runs do not get to the double commit, which needs the
/// contender ahead of the writer at several choices in a row, so nothing is claimed for the search there.
#[test]
fn the_planted_publication_bugs_are_caught_by_the_requirement_they_break() {
    let point = AdverseSchedulePoint::NormalCommit;
    for (fault, violated) in [
        (
            LabFaultInjection::PlantedRootFirst,
            "the head was not written last",
        ),
        (
            LabFaultInjection::PlantedDoubleCommit,
            "wrong number of committed effects",
        ),
    ] {
        let expected = format!("NormalCommit: {violated}");
        let seed = search_fault_with_seeds(1_000, point, fault)
            .first_failing_seed
            .unwrap_or_else(|| panic!("no seed reached {fault:?}"));
        let trace = run_lab_intake_schedule_with_fault(seed, point, 250, fault);
        assert_eq!(check_lab_trace(&trace), Err(expected.clone()));
        if fault == LabFaultInjection::PlantedRootFirst {
            let (_, failing) = search_point(TEST_LIMITS, point, fault).unwrap();
            assert_eq!(failing.map(|found| found.message), Some(expected));
        }
    }
}

#[test]
fn the_shared_check_rejects_each_broken_trace() {
    use AdverseSchedulePoint::{
        CancelAfterPublishWitnessWithheld, CancelAtPublishBarrier, CancelBeforePrepare,
        LostAckExactRetry, NormalCommit,
    };
    type Damage = fn(&mut LabIntakeTrace);
    let breaks: [(AdverseSchedulePoint, Damage); 9] = [
        (NormalCommit, |t| t.quiescent = false),
        (NormalCommit, |t| t.obligation_leak_oracle_passed = false),
        (NormalCommit, |t| {
            t.worker_reap_seq = t.reservation_release_seq + 1;
        }),
        (NormalCommit, |t| t.root_last_verified = false),
        (LostAckExactRetry, |t| {
            t.committed_effects_after_resolution = 2;
        }),
        (CancelBeforePrepare, |t| t.committed_effects_initial = 1),
        (CancelAtPublishBarrier, |t| t.refusal_code = None),
        (CancelAfterPublishWitnessWithheld, |t| t.exit_code = 0),
        (CancelAfterPublishWitnessWithheld, |t| {
            t.unknown_preserved = false;
        }),
    ];
    for (point, damage) in breaks {
        let mut trace = run_lab_intake_schedule(7, point, 250);
        assert_eq!(check_lab_trace(&trace), Ok(()));
        damage(&mut trace);
        assert!(check_lab_trace(&trace).is_err(), "{point:?}");
    }
}

type Order = Vec<usize>;

/// Installs one task per entry of `yields`; a task with `n` yields records its number `n + 1` times.
fn install_yielding_tasks(lab: &mut LabRuntime, yields: &[usize]) -> Arc<Mutex<Order>> {
    let root = lab.state.create_root_region(Budget::INFINITE);
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut tasks = Vec::new();
    for (name, &count) in yields.iter().enumerate() {
        let order = Arc::clone(&order);
        let program = async move {
            for _ in 0..count {
                order.lock().unwrap().push(name);
                yield_now().await;
            }
            order.lock().unwrap().push(name);
        };
        let created = lab.state.create_task(root, Budget::INFINITE, program);
        tasks.push(created.unwrap().0);
    }
    let mut scheduler = lab.scheduler.lock();
    for task in tasks {
        scheduler.schedule(task, 0);
    }
    order
}

/// Every order in which tasks with `left[i]` remaining steps can run, by trying each next task in turn.
fn brute_force(left: &mut [usize], so_far: &mut Order, all: &mut BTreeSet<Order>) {
    if left.iter().all(|&n| n == 0) {
        all.insert(so_far.clone());
        return;
    }
    for task in 0..left.len() {
        if left[task] > 0 {
            left[task] -= 1;
            so_far.push(task);
            brute_force(left, so_far, all);
            so_far.pop();
            left[task] += 1;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 12,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_search_runs_exactly_the_orders_that_brute_force_enumerates(
        yields in prop::collection::vec(1usize..=3, 2..=3),
    ) {
        let mut expected = BTreeSet::new();
        let mut steps: Vec<_> = yields.iter().map(|n| n + 1).collect();
        brute_force(&mut steps, &mut Vec::new(), &mut expected);

        let mut seen = BTreeSet::new();
        let (found, failing) = search_schedules(
            ScheduleSearchLimits::REGISTERED,
            |lab| install_yielding_tasks(lab, &yields),
            |order, _| {
                if seen.insert(order.lock().unwrap().clone()) {
                    Ok(())
                } else {
                    Err("the same order ran twice".into())
                }
            },
        ).unwrap();
        prop_assert!(failing.is_none());
        prop_assert_eq!(found.coverage, Coverage::Exhausted);
        prop_assert_eq!(found.completed_schedules, expected.len() as u64);
        prop_assert_eq!(seen, expected);
    }
}
