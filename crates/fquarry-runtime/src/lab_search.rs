//! Tries the schedules of the small intake program one by one (BD-010.01, plan §35.7).
//!
//! The pinned `asupersync` explorer runs one deterministic program again and again, each time letting another
//! ready task go first. [`search_schedules`] drives it in batches so that finished runs are not kept in memory,
//! and applies the caller's check to every finished schedule.
//!
//! What a result means:
//! - [`Coverage::Exhausted`]: every schedule of this program under one virtual worker, without injected
//!   faults, was run. It says nothing about several workers or real threads.
//! - [`Coverage::Bounded`]: the counts say how far the search got. The total number of schedules is unknown,
//!   so no share of it is ever stated.
//!
//! Limits are registered before a search starts and their digest is part of the report.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use asupersync::lab::exact_explorer::{
    ExactScheduleExplorer, ExactScheduleLimits, ExactSchedulePrefix, ExactScheduleRun,
    ExactScheduleSearchTermination, ExactScheduleTermination, ExactScheduleWorkloadKey,
};
use asupersync::lab::runtime::{ForcedSchedule, ForcedScheduleDecodeLimits, ForcedScheduleLimits};
use asupersync::lab::{LabConfig, LabRuntime};
use asupersync::types::Budget;
use fquarry_wire::WireDigest;
use fquarry_wire::steplog::blake3_digest;
use serde::{Deserialize, Serialize};

use crate::lab_harness::{
    AdverseSchedulePoint, LabFaultInjection, LabIntakeTrace, check_lab_trace,
    execute_intake_program_on_lab_with_fault, finished_trace, run_lab_intake_schedule_with_fault,
};

/// The explorer never draws from the seed to choose a task; the seed only names the lab configuration.
pub const SEARCH_SEED: u64 = 0;
const HOST_DEADLINE_MS: u64 = 250;
const BATCH_RUNS: usize = 1_000;

/// Bounds of one search. All must be above zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleSearchLimits {
    pub max_runs: usize,
    pub max_work_per_run: u64,
    pub max_dispatches_per_run: usize,
    pub max_pending_prefixes: usize,
    pub max_inventory_entries: usize,
}

impl ScheduleSearchLimits {
    /// The limits registered for the nine adverse schedule points (DESIGN, BD-010.01).
    pub const REGISTERED: Self = Self {
        max_runs: 200_000,
        max_work_per_run: 64,
        max_dispatches_per_run: 64,
        max_pending_prefixes: 200_000,
        max_inventory_entries: 16,
    };

    pub fn digest(&self) -> WireDigest {
        blake3_digest(&serde_json::to_vec(self).expect("five integers always serialize"))
    }

    const fn with_runs(&self, max_runs: usize) -> ExactScheduleLimits {
        ExactScheduleLimits::new(
            max_runs,
            self.max_work_per_run,
            self.max_dispatches_per_run,
            self.max_pending_prefixes,
            self.max_inventory_entries,
        )
    }
}

/// Why a search ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchTermination {
    SearchExhausted,
    RunLimit,
    PrefixQueueLimit,
    IncompleteRun,
    /// A schedule failed its check; the search stopped there.
    CheckFailed,
}

/// The only two things a search may claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    Exhausted,
    Bounded,
}

impl Coverage {
    pub const fn of(termination: SearchTermination, pending: usize, omitted: u64) -> Self {
        match termination {
            SearchTermination::SearchExhausted if pending == 0 && omitted == 0 => Self::Exhausted,
            _ => Self::Bounded,
        }
    }
}

/// Counts and outcome of one search.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleSearch {
    pub coverage: Coverage,
    pub termination: SearchTermination,
    pub runs: u64,
    pub completed_schedules: u64,
    /// Runs that did not finish, by reason.
    pub incomplete_runs: BTreeMap<String, u64>,
    pub unsupported_reason: Option<String>,
    pub pending_prefixes: usize,
    pub omitted_prefixes: u64,
    pub failure: Option<String>,
}

/// A schedule that failed its check, in the two forms that replay it.
#[derive(Clone, Debug)]
pub struct FailingSchedule {
    pub message: String,
    /// The run that found it, counted from 1.
    pub run: u64,
    pub prefix: ExactSchedulePrefix,
    /// The complete receipt; its canonical bytes replay the failure in another process.
    pub schedule: ForcedSchedule,
}

/// Runs the schedules of the program that `install` puts on a fresh lab, breadth first, until none is left, a
/// limit is reached or `check` rejects a finished one. `install` must not drive the lab.
///
/// # Errors
/// A zero limit is refused before `install` is called.
pub fn search_schedules<T>(
    limits: ScheduleSearchLimits,
    install: impl Fn(&mut LabRuntime) -> T,
    mut check: impl FnMut(&T, &ExactScheduleRun) -> Result<(), String>,
) -> Result<(ScheduleSearch, Option<FailingSchedule>), String> {
    let explorer =
        |runs| ExactScheduleExplorer::new(LabConfig::new(SEARCH_SEED), limits.with_runs(runs));
    let workload = ExactScheduleWorkloadKey(*blake3::hash(b"fquarry.lab-search.v1").as_bytes());
    let mut checkpoint = explorer(limits.max_runs)
        .new_checkpoint(workload)
        .map_err(|refused| format!("the search limits were refused: {refused:?}"))?;

    let installed = RefCell::new(None);
    let mut incomplete_runs = BTreeMap::new();
    let mut unsupported_reason = None;
    let mut failing = None;
    let mut runs = 0u64;
    let mut left = limits.max_runs;
    let ended = loop {
        let batch = explorer(left.min(BATCH_RUNS))
            .resume_until(
                &mut checkpoint,
                workload,
                |lab| {
                    let program = install(lab);
                    installed.replace(Some(program));
                },
                |run| {
                    runs += 1;
                    let kind = match (&run.termination, &run.schedule) {
                        (ExactScheduleTermination::Quiescent, Some(schedule)) => {
                            let program = installed.borrow();
                            let program = program.as_ref().expect("installed before the run");
                            if let Err(message) = check(program, run) {
                                failing = Some(FailingSchedule {
                                    message,
                                    run: runs,
                                    prefix: run.execution.clone(),
                                    schedule: schedule.clone(),
                                });
                            }
                            return failing.is_some();
                        }
                        (ExactScheduleTermination::Unsupported { reason }, _) => {
                            unsupported_reason.get_or_insert_with(|| (*reason).to_owned());
                            "Unsupported"
                        }
                        (ExactScheduleTermination::WorkLimit, _) => "WorkLimit",
                        (ExactScheduleTermination::DispatchLimit, _) => "DispatchLimit",
                        (ExactScheduleTermination::Stalled, _) => "Stalled",
                        (ExactScheduleTermination::PrefixDiverged { .. }, _) => "PrefixDiverged",
                        _ => "ReplayRejected",
                    };
                    *incomplete_runs.entry(kind.to_owned()).or_insert(0) += 1;
                    false
                },
            )
            .map_err(|refused| format!("the search could not continue: {refused:?}"))?;
        left -= batch.runs.len();
        if failing.is_some() || left == 0 || checkpoint.pending_prefix_count() == 0 {
            break batch.termination;
        }
    };

    let termination = match ended {
        _ if failing.is_some() => SearchTermination::CheckFailed,
        ExactScheduleSearchTermination::SearchExhausted => SearchTermination::SearchExhausted,
        ExactScheduleSearchTermination::RunLimit => SearchTermination::RunLimit,
        ExactScheduleSearchTermination::PrefixQueueLimit => SearchTermination::PrefixQueueLimit,
        _ => SearchTermination::IncompleteRun,
    };
    let progress = checkpoint.progress();
    let pending_prefixes = checkpoint.pending_prefix_count();
    let search = ScheduleSearch {
        coverage: Coverage::of(termination, pending_prefixes, progress.omitted),
        termination,
        runs: progress.runs,
        completed_schedules: progress.completed,
        incomplete_runs,
        unsupported_reason,
        pending_prefixes,
        omitted_prefixes: progress.omitted,
        failure: failing.as_ref().map(|found| found.message.clone()),
    };
    Ok((search, failing))
}

/// Puts the intake program for `point` alone on a fresh lab.
pub fn install_point(
    lab: &mut LabRuntime,
    point: AdverseSchedulePoint,
    fault: LabFaultInjection,
) -> std::sync::Arc<std::sync::Mutex<LabIntakeTrace>> {
    let root = lab.state.create_root_region(Budget::INFINITE);
    execute_intake_program_on_lab_with_fault(lab, root, SEARCH_SEED, point, HOST_DEADLINE_MS, fault)
}

/// The search result of one adverse schedule point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointSearch {
    pub point: AdverseSchedulePoint,
    pub fault_injection: LabFaultInjection,
    pub limits_digest: WireDigest,
    /// Different orders of recorded steps among the completed schedules.
    pub distinct_orders: usize,
    pub search: ScheduleSearch,
}

/// Searches one adverse schedule point with the check that the seed protocol applies.
///
/// # Errors
/// A zero limit is refused before any run.
pub fn search_point(
    limits: ScheduleSearchLimits,
    point: AdverseSchedulePoint,
    fault: LabFaultInjection,
) -> Result<(PointSearch, Option<FailingSchedule>), String> {
    let mut orders = BTreeSet::new();
    let (search, failing) = search_schedules(
        limits,
        |lab| install_point(lab, point, fault),
        |trace, run| {
            let trace = finished_trace(trace, &run.lab);
            orders.insert(*blake3::hash(trace.interleaving_steps.join("\n").as_bytes()).as_bytes());
            check_lab_trace(&trace)
        },
    )?;
    let result = PointSearch {
        point,
        fault_injection: fault,
        limits_digest: limits.digest(),
        distinct_orders: orders.len(),
        search,
    };
    Ok((result, failing))
}

/// Replays the saved bytes of one complete schedule against the program for `point` and applies the shared
/// check. The outer error means that the bytes did not replay; the inner one is the check's verdict.
pub fn replay_schedule(
    bytes: &[u8],
    point: AdverseSchedulePoint,
    fault: LabFaultInjection,
) -> Result<Result<(), String>, String> {
    let schedule = ForcedSchedule::try_from_canonical_bytes(
        bytes,
        ForcedScheduleDecodeLimits::new(64 * 1024, 1_024, 64 * 1024),
    )
    .map_err(|refused| format!("the saved schedule was refused: {refused:?}"))?;
    let mut lab = LabRuntime::new_with_task_causality(LabConfig::new(SEARCH_SEED));
    let trace = install_point(&mut lab, point, fault);
    lab.run_forced_schedule(&schedule, ForcedScheduleLimits::new(1_024, 1_024))
        .map_err(|diverged| format!("the saved schedule did not replay: {diverged}"))?;
    let report = lab.run_until_quiescent_with_report();
    Ok(check_lab_trace(&finished_trace(&trace, &report)))
}

/// The searches of all nine points under one set of limits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleSearchReport {
    pub schema: String,
    pub limits: ScheduleSearchLimits,
    pub points: Vec<PointSearch>,
}

impl ScheduleSearchReport {
    pub const SCHEMA: &'static str = "fquarry.lab-schedule-search.v1";

    pub fn new(limits: ScheduleSearchLimits, points: Vec<PointSearch>) -> Self {
        Self {
            schema: Self::SCHEMA.into(),
            limits,
            points,
        }
    }

    pub fn digest(&self) -> WireDigest {
        blake3_digest(&serde_json::to_vec(self).expect("the report always serializes"))
    }

    /// Requires one result per registered point, in roster order, found under these limits without a planted
    /// fault or a failed check, and no claim of exhaustion that the counts do not support.
    pub fn check(&self) -> Result<(), String> {
        let found: Vec<_> = self.points.iter().map(|p| p.point).collect();
        if found != AdverseSchedulePoint::ALL {
            return Err(format!("the report covers {found:?}, not all nine points"));
        }
        for PointSearch {
            point,
            fault_injection,
            limits_digest,
            search,
            ..
        } in &self.points
        {
            if *fault_injection != LabFaultInjection::None {
                return Err(format!("{point:?} was searched with a planted fault"));
            }
            if *limits_digest != self.limits.digest() {
                return Err(format!("{point:?} was searched under other limits"));
            }
            if let Some(failure) = &search.failure {
                return Err(format!("{point:?} failed: {failure}"));
            }
            let supported = Coverage::of(
                search.termination,
                search.pending_prefixes,
                search.omitted_prefixes,
            );
            if search.coverage != supported {
                return Err(format!("{point:?} claims more coverage than it reached"));
            }
        }
        Ok(())
    }
}

/// What random seeds find of a planted fault, for comparison with the search.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedFaultSearch {
    pub point: AdverseSchedulePoint,
    pub fault_injection: LabFaultInjection,
    pub seeds: u64,
    pub failing_seeds: u64,
    pub first_failing_seed: Option<u64>,
}

/// Runs a planted fault through seeds `0..seeds` and counts those whose schedule fails the shared check.
pub fn search_fault_with_seeds(
    seeds: u64,
    point: AdverseSchedulePoint,
    fault: LabFaultInjection,
) -> SeedFaultSearch {
    let failing: Vec<u64> = (0..seeds)
        .filter(|&seed| {
            let trace = run_lab_intake_schedule_with_fault(seed, point, HOST_DEADLINE_MS, fault);
            check_lab_trace(&trace).is_err()
        })
        .collect();
    SeedFaultSearch {
        point,
        fault_injection: fault,
        seeds,
        failing_seeds: failing.len() as u64,
        first_failing_seed: failing.first().copied(),
    }
}
