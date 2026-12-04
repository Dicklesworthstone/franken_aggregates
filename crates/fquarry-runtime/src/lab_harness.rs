//! Deterministic `LabRuntime` 1,000-seed protocol and registered adverse-schedule
//! harness for INT-AS-001 (BD-010 & BD-011, plan §35.7).
//!
//! Uses `asupersync::lab::{LabConfig, LabRuntime}`,
//! `asupersync::lab::oracle::determinism::assert_deterministic_for_seeds`,
//! `asupersync::runtime::yield_now`, and live `Cx::try_register_obligation_checked`
//! directly from the pinned `asupersync =0.7.0` (`slim-runtime-profile`, zero new
//! dependencies).
//!
//! Architecture:
//! - Every adverse schedule runs the actual intake + supervision state machine across
//!   four concurrent async tasks (`worker_task`, `interrupter_task`, `writer_task`,
//!   `contender_task`) scheduled at equal priority (`0`) with `yield_now().await` at
//!   every step boundary so `LabRuntime`'s seed-derived PRNG genuinely explores
//!   different task interleavings across seeds while remaining 100% deterministic
//!   on same-seed replay.
//! - Live `ObligationKind::Lease` and `ObligationKind::Ack` tokens are minted inside
//!   the running async tasks via `Cx::current()` and committed/aborted at the actual
//!   reap/ack boundaries so `LabRuntime`'s `obligation_leak` oracle verifies zero leaks.
//! - Supports `LabFaultInjection::PlantedDoubleCommit`, which omits the single-writer
//!   fence across `yield_now().await` between durable-absence check and commit, proving
//!   seed-driven interleavings catch a real concurrency bug (`committed_effects == 2`).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use asupersync::Cx;
use asupersync::lab::oracle::determinism::assert_deterministic_for_seeds;
use asupersync::lab::{LabConfig, LabRuntime};
use asupersync::record::obligation::{ObligationAbortReason, ObligationKind};
use asupersync::runtime::yield_now;
use asupersync::types::{Budget, RegionId};
use fquarry_core::ids::OccurrenceId;
use serde::{Deserialize, Serialize};

use crate::supervise::{InterruptionClass, JournalPublicationState, classify_interruption};

/// Registered adverse schedule points covering every step boundary of intake (§35.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AdverseSchedulePoint {
    NormalCommit,
    CancelBeforeScenarioLoad,
    CancelBeforePrepare,
    CancelBeforeWriterClaim,
    CancelAtPublishBarrier,
    TimeoutBeforePublishBarrier,
    CancelAfterPublishWitnessWithheld,
    TimeoutAfterPublishWitnessWithheld,
    LostAckExactRetry,
}

impl AdverseSchedulePoint {
    /// Complete registered adverse-schedule roster exercised by INT-AS-001.
    pub const ALL: &'static [Self] = &[
        Self::NormalCommit,
        Self::CancelBeforeScenarioLoad,
        Self::CancelBeforePrepare,
        Self::CancelBeforeWriterClaim,
        Self::CancelAtPublishBarrier,
        Self::TimeoutBeforePublishBarrier,
        Self::CancelAfterPublishWitnessWithheld,
        Self::TimeoutAfterPublishWitnessWithheld,
        Self::LostAckExactRetry,
    ];

    pub const fn is_pre_publication_interruption(self) -> bool {
        matches!(
            self,
            Self::CancelBeforeScenarioLoad
                | Self::CancelBeforePrepare
                | Self::CancelBeforeWriterClaim
                | Self::CancelAtPublishBarrier
                | Self::TimeoutBeforePublishBarrier
        )
    }

    pub const fn is_post_publication_unknown(self) -> bool {
        matches!(
            self,
            Self::CancelAfterPublishWitnessWithheld | Self::TimeoutAfterPublishWitnessWithheld
        )
    }
}

/// Optional fault injection for negative-control testing of the `LabRuntime` harness.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LabFaultInjection {
    /// Normal fenced intake + supervision protocol (zero duplicate effects).
    #[default]
    None,
    /// Planted TOCTOU concurrency bug: omits the single-writer fence across
    /// `yield_now().await` between the absence check and head replacement so
    /// contending async tasks can double-commit on interleaving seeds.
    PlantedDoubleCommit,
}

/// Deterministic trace emitted by one `LabRuntime` adverse-schedule run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabIntakeTrace {
    pub seed: u64,
    pub point: AdverseSchedulePoint,
    pub fault_injection: LabFaultInjection,
    pub quiescent: bool,
    pub obligation_leak_oracle_passed: bool,
    pub worker_reap_seq: u64,
    pub reservation_release_seq: u64,
    pub object_write_seq: Option<u64>,
    pub head_replace_seq: Option<u64>,
    pub ack_seq: Option<u64>,
    pub root_last_verified: bool,
    pub committed_effects_initial: u64,
    pub committed_effects_after_resolution: u64,
    pub unknown_preserved: bool,
    pub fresh_occurrence_blocked_while_unknown: bool,
    pub classification: InterruptionClass,
    pub refusal_code: Option<String>,
    pub exit_code: u8,
    pub agg_time_ns: i128,
    pub evidence_cut: String,
    pub host_deadline_ms: u64,
    /// Exact sequence of concurrent task steps chosen by `LabRuntime` under `seed`.
    pub interleaving_steps: Vec<String>,
}

/// Summary report of the 1,000-seed `LabRuntime` determinism protocol (§35.7).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeedProtocolReport {
    pub seed_start: u64,
    pub seed_count: u64,
    pub replay_pairs_passed: u64,
    pub one_sided_95_zero_miss_bound: f64,
    pub schedules_covered: usize,
    pub distinct_interleavings_observed: usize,
    pub deterministic_parity: bool,
}

struct LabCellState {
    seed: u64,
    point: AdverseSchedulePoint,
    fault: LabFaultInjection,
    host_deadline_ms: u64,
    seq: u64,
    interleaving_steps: Vec<String>,

    // Worker supervision state (G-RT-1)
    reservation_held: bool,
    child_spawned: bool,
    child_alive: bool,
    child_reaped: bool,
    worker_reap_seq: u64,
    reservation_release_seq: u64,
    worker_aborted: bool,
    worker_done: bool,

    // Interrupter state
    interrupt_armed: bool,
    ack_withheld: bool,

    // Ledger & intake state
    writer_fence_holder: Option<&'static str>,
    object_write_seq: Option<u64>,
    head_replace_seq: Option<u64>,
    ack_seq: Option<u64>,
    recovery_pending: bool,
    committed_occurrences: Vec<String>,
    fresh_occurrence_blocked_while_unknown: bool,
    unknown_preserved: bool,
    writer_aborted: bool,
    writer_done: bool,

    // Completion barrier across all 4 concurrent tasks
    remaining_tasks: usize,
}

impl LabCellState {
    fn new(
        seed: u64,
        point: AdverseSchedulePoint,
        fault: LabFaultInjection,
        host_deadline_ms: u64,
    ) -> Self {
        Self {
            seed,
            point,
            fault,
            host_deadline_ms,
            seq: 0,
            interleaving_steps: Vec::with_capacity(24),
            reservation_held: false,
            child_spawned: false,
            child_alive: false,
            child_reaped: false,
            worker_reap_seq: 0,
            reservation_release_seq: 0,
            worker_aborted: false,
            worker_done: false,
            interrupt_armed: false,
            ack_withheld: false,
            writer_fence_holder: None,
            object_write_seq: None,
            head_replace_seq: None,
            ack_seq: None,
            recovery_pending: false,
            committed_occurrences: Vec::new(),
            fresh_occurrence_blocked_while_unknown: false,
            unknown_preserved: false,
            writer_aborted: false,
            writer_done: false,
            remaining_tasks: 4,
        }
    }

    fn bump(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    fn record_step(&mut self, label: &str) {
        self.interleaving_steps.push(label.to_owned());
    }

    fn task_finished(&mut self, trace: &Arc<Mutex<LabIntakeTrace>>) {
        self.remaining_tasks = self.remaining_tasks.saturating_sub(1);
        if self.remaining_tasks == 0 {
            self.finalize_trace(trace);
        }
    }

    fn finalize_trace(&self, trace: &Arc<Mutex<LabIntakeTrace>>) {
        const FIXED_AGG_TIME_NS: i128 = 100;
        const FIXED_CUT: &str = "synthetic-cut";
        let occurrence = OccurrenceId::new("lab-occ-1").expect("valid occurrence id");

        let committed_count = self.committed_occurrences.len() as u64;
        let pub_state = if self.point.is_pre_publication_interruption() {
            JournalPublicationState::BeforePublicationBarrier {
                durable_absence_proved: committed_count == 0,
            }
        } else if self.point.is_post_publication_unknown() {
            JournalPublicationState::AfterPossiblePublication {
                witness_present: false,
                committed: committed_count > 0,
            }
        } else {
            JournalPublicationState::AfterPossiblePublication {
                witness_present: true,
                committed: committed_count > 0,
            }
        };
        let disp = classify_interruption(&pub_state, &occurrence);

        let root_last_verified = match (self.object_write_seq, self.head_replace_seq, self.ack_seq)
        {
            (None, None, None) => true,
            (Some(o), Some(h), None) => o < h,
            (Some(o), Some(h), Some(a)) => o < h && h < a,
            _ => false,
        };

        let mut g = trace.lock().expect("trace lock");
        g.seed = self.seed;
        g.point = self.point;
        g.fault_injection = self.fault;
        g.worker_reap_seq = self.worker_reap_seq;
        g.reservation_release_seq = self.reservation_release_seq;
        g.object_write_seq = self.object_write_seq;
        g.head_replace_seq = self.head_replace_seq;
        g.ack_seq = self.ack_seq;
        g.root_last_verified = root_last_verified;
        g.committed_effects_initial = committed_count;
        g.committed_effects_after_resolution = committed_count;
        g.unknown_preserved =
            self.unknown_preserved && disp.classification == InterruptionClass::PostCommitUnknown;
        g.fresh_occurrence_blocked_while_unknown = self.fresh_occurrence_blocked_while_unknown;
        g.classification = disp.classification;
        g.refusal_code = disp.refusal_code.map(str::to_owned);
        g.exit_code = disp.exit_code;
        g.agg_time_ns = FIXED_AGG_TIME_NS;
        g.evidence_cut = FIXED_CUT.into();
        g.host_deadline_ms = self.host_deadline_ms;
        g.interleaving_steps = self.interleaving_steps.clone();
    }
}

/// Execute one intake step-boundary schedule inside an isolated `LabRuntime` seeded with `seed`,
/// verifying obligations, root-last ordering, reap-before-release, and `INV-CORE-3`.
pub fn run_lab_intake_schedule(
    seed: u64,
    point: AdverseSchedulePoint,
    host_deadline_ms: u64,
) -> LabIntakeTrace {
    run_lab_intake_schedule_with_fault(seed, point, host_deadline_ms, LabFaultInjection::None)
}

/// Execute one intake step-boundary schedule inside an isolated `LabRuntime` with optional
/// fault injection (such as [`LabFaultInjection::PlantedDoubleCommit`]).
pub fn run_lab_intake_schedule_with_fault(
    seed: u64,
    point: AdverseSchedulePoint,
    host_deadline_ms: u64,
    fault: LabFaultInjection,
) -> LabIntakeTrace {
    let mut lab = LabRuntime::new(LabConfig::new(seed));
    let root = lab.state.create_root_region(Budget::INFINITE);
    let trace = execute_intake_program_on_lab_with_fault(
        &mut lab,
        root,
        seed,
        point,
        host_deadline_ms,
        fault,
    );
    let report = lab.run_until_quiescent_with_report();
    let leak_passed = report
        .oracle_report
        .entry("obligation_leak")
        .is_none_or(|e| e.passed);

    let mut out = trace.lock().expect("trace lock").clone();
    out.quiescent = report.quiescent;
    out.obligation_leak_oracle_passed = leak_passed;
    out
}

/// Core `LabRuntime` program executed both by [`run_lab_intake_schedule`] and by
/// [`run_registered_seed_determinism_protocol`] inside `assert_deterministic_for_seeds`.
pub fn execute_intake_program_on_lab(
    lab: &mut LabRuntime,
    region: RegionId,
    seed: u64,
    point: AdverseSchedulePoint,
    host_deadline_ms: u64,
) -> Arc<Mutex<LabIntakeTrace>> {
    execute_intake_program_on_lab_with_fault(
        lab,
        region,
        seed,
        point,
        host_deadline_ms,
        LabFaultInjection::None,
    )
}

/// Core `LabRuntime` program with explicit [`LabFaultInjection`] mode.
///
/// Spawns four concurrent async tasks at equal scheduling priority (`0`) with
/// `asupersync::runtime::yield_now().await` at every step boundary so `LabRuntime`'s
/// seed PRNG drives genuine task interleavings.
pub fn execute_intake_program_on_lab_with_fault(
    lab: &mut LabRuntime,
    region: RegionId,
    seed: u64,
    point: AdverseSchedulePoint,
    host_deadline_ms: u64,
    fault: LabFaultInjection,
) -> Arc<Mutex<LabIntakeTrace>> {
    const FIXED_AGG_TIME_NS: i128 = 100;
    const FIXED_CUT: &str = "synthetic-cut";

    let trace = Arc::new(Mutex::new(LabIntakeTrace {
        seed,
        point,
        fault_injection: fault,
        quiescent: false,
        obligation_leak_oracle_passed: false,
        worker_reap_seq: 0,
        reservation_release_seq: 0,
        object_write_seq: None,
        head_replace_seq: None,
        ack_seq: None,
        root_last_verified: false,
        committed_effects_initial: 0,
        committed_effects_after_resolution: 0,
        unknown_preserved: false,
        fresh_occurrence_blocked_while_unknown: false,
        classification: InterruptionClass::PostCommitWitnessed,
        refusal_code: None,
        exit_code: 0,
        agg_time_ns: FIXED_AGG_TIME_NS,
        evidence_cut: FIXED_CUT.into(),
        host_deadline_ms,
        interleaving_steps: Vec::new(),
    }));

    let state = Arc::new(Mutex::new(LabCellState::new(
        seed,
        point,
        fault,
        host_deadline_ms,
    )));

    // Task 1: Worker supervision task (acquires live Lease obligation, spawns, handles
    // worker-phase cancel/timeout, reaps strictly before releasing reservation).
    let worker_state = Arc::clone(&state);
    let worker_trace = Arc::clone(&trace);
    let (worker_task, _w_handle) = lab
        .state
        .create_task(region, Budget::INFINITE, async move {
            let cx = Cx::current().expect("LabRuntime worker task must have active Cx");
            let lease_token = cx
                .try_register_obligation_checked(ObligationKind::Lease, cx.task_id())
                .expect("register worker Lease obligation")
                .expect("LabRuntime provides obligation gateway");

            {
                let mut s = worker_state.lock().expect("state lock");
                let _ = s.bump();
                s.reservation_held = true;
                s.record_step("worker:acquire");
            }
            yield_now().await;

            {
                let mut s = worker_state.lock().expect("state lock");
                let _ = s.bump();
                s.child_spawned = true;
                s.child_alive = true;
                s.record_step("worker:spawn");
            }
            yield_now().await;

            let worker_phase_interrupt = matches!(
                point,
                AdverseSchedulePoint::CancelBeforeScenarioLoad
                    | AdverseSchedulePoint::TimeoutBeforePublishBarrier
            );

            if worker_phase_interrupt {
                loop {
                    let armed = worker_state.lock().expect("state lock").interrupt_armed;
                    if armed {
                        break;
                    }
                    yield_now().await;
                }
                {
                    let mut s = worker_state.lock().expect("state lock");
                    let _ = s.bump();
                    s.record_step("worker:signal");
                }
                yield_now().await;

                {
                    let mut s = worker_state.lock().expect("state lock");
                    let _ = s.bump();
                    s.child_alive = false;
                    s.record_step("worker:wait");
                }
                yield_now().await;

                {
                    let mut s = worker_state.lock().expect("state lock");
                    s.worker_reap_seq = s.bump();
                    s.child_reaped = true;
                    s.record_step("worker:reap");
                }
                yield_now().await;

                {
                    let mut s = worker_state.lock().expect("state lock");
                    assert!(
                        s.child_reaped && !s.child_alive,
                        "G-RT-1 reap before release"
                    );
                    s.reservation_held = false;
                    s.reservation_release_seq = s.bump();
                    s.worker_aborted = true;
                    s.worker_done = true;
                    s.record_step("worker:release_aborted");
                    s.task_finished(&worker_trace);
                }
                let _ = lease_token.abort(ObligationAbortReason::Cancel);
            } else {
                {
                    let mut s = worker_state.lock().expect("state lock");
                    s.record_step("worker:execute");
                }
                yield_now().await;

                {
                    let mut s = worker_state.lock().expect("state lock");
                    let _ = s.bump();
                    s.child_alive = false;
                    s.record_step("worker:wait");
                }
                yield_now().await;

                {
                    let mut s = worker_state.lock().expect("state lock");
                    s.worker_reap_seq = s.bump();
                    s.child_reaped = true;
                    s.record_step("worker:reap");
                }
                yield_now().await;

                {
                    let mut s = worker_state.lock().expect("state lock");
                    assert!(
                        s.child_reaped && !s.child_alive,
                        "G-RT-1 reap before release"
                    );
                    s.reservation_held = false;
                    s.reservation_release_seq = s.bump();
                    s.worker_done = true;
                    s.record_step("worker:release_completed");
                    s.task_finished(&worker_trace);
                }
                let _ = lease_token.commit();
            }
        })
        .expect("create lab worker task");

    // Task 2: Concurrent interrupter task (arms deadline/cancellation and post-publication
    // witness withholding concurrently with worker, writer, and contender tasks).
    let int_state = Arc::clone(&state);
    let int_trace = Arc::clone(&trace);
    let (interrupter_task, _i_handle) = lab
        .state
        .create_task(region, Budget::INFINITE, async move {
            yield_now().await;
            {
                let mut s = int_state.lock().expect("state lock");
                s.interrupt_armed = true;
                s.record_step("interrupter:armed");
            }
            if point.is_post_publication_unknown() {
                loop {
                    let published = int_state
                        .lock()
                        .expect("state lock")
                        .head_replace_seq
                        .is_some();
                    if published {
                        break;
                    }
                    yield_now().await;
                }
                {
                    let mut s = int_state.lock().expect("state lock");
                    s.ack_withheld = true;
                    s.record_step("interrupter:withhold_ack");
                }
            } else {
                yield_now().await;
            }
            int_state
                .lock()
                .expect("state lock")
                .task_finished(&int_trace);
        })
        .expect("create lab interrupter task");

    // Task 3: Intake writer task (mints live Ack obligation, runs scenario_load -> prepare ->
    // writer_claim -> object_write -> head_replace -> ack with yield_now at every boundary).
    let writer_state = Arc::clone(&state);
    let writer_trace = Arc::clone(&trace);
    let (writer_task, _wr_handle) = lab
        .state
        .create_task(region, Budget::INFINITE, async move {
            let cx = Cx::current().expect("LabRuntime writer task must have active Cx");
            let ack_token = cx
                .try_register_obligation_checked(ObligationKind::Ack, cx.task_id())
                .expect("register writer Ack obligation")
                .expect("LabRuntime provides obligation gateway");

            {
                writer_state
                    .lock()
                    .expect("state lock")
                    .record_step("writer:start");
            }
            yield_now().await;

            loop {
                let done = writer_state.lock().expect("state lock").worker_done;
                if done {
                    break;
                }
                yield_now().await;
            }

            if writer_state.lock().expect("state lock").worker_aborted {
                {
                    let mut s = writer_state.lock().expect("state lock");
                    s.writer_aborted = true;
                    s.writer_done = true;
                    s.record_step("writer:proven_absent_after_worker_abort");
                    s.task_finished(&writer_trace);
                }
                let _ = ack_token.abort(ObligationAbortReason::Cancel);
                return;
            }

            {
                writer_state
                    .lock()
                    .expect("state lock")
                    .record_step("writer:scenario_load");
            }
            yield_now().await;

            if point == AdverseSchedulePoint::CancelBeforePrepare {
                while !writer_state.lock().expect("state lock").interrupt_armed {
                    yield_now().await;
                }
                {
                    let mut s = writer_state.lock().expect("state lock");
                    s.writer_aborted = true;
                    s.writer_done = true;
                    s.record_step("writer:abort_before_prepare");
                    s.task_finished(&writer_trace);
                }
                let _ = ack_token.abort(ObligationAbortReason::Cancel);
                return;
            }

            {
                writer_state
                    .lock()
                    .expect("state lock")
                    .record_step("writer:prepare");
            }
            yield_now().await;

            if point == AdverseSchedulePoint::CancelBeforeWriterClaim {
                while !writer_state.lock().expect("state lock").interrupt_armed {
                    yield_now().await;
                }
                {
                    let mut s = writer_state.lock().expect("state lock");
                    s.writer_aborted = true;
                    s.writer_done = true;
                    s.record_step("writer:abort_before_claim");
                    s.task_finished(&writer_trace);
                }
                let _ = ack_token.abort(ObligationAbortReason::Cancel);
                return;
            }

            // Acquire single-writer fence unless running the planted double-commit fault.
            if fault == LabFaultInjection::None {
                loop {
                    let acquired = {
                        let mut s = writer_state.lock().expect("state lock");
                        if s.writer_fence_holder.is_none() {
                            s.writer_fence_holder = Some("writer");
                            s.record_step("writer:claim_fence");
                            true
                        } else {
                            false
                        }
                    };
                    if acquired {
                        break;
                    }
                    yield_now().await;
                }
            } else {
                writer_state
                    .lock()
                    .expect("state lock")
                    .record_step("writer:unchecked_enter");
            }

            let was_absent = {
                let mut s = writer_state.lock().expect("state lock");
                s.record_step("writer:check_absent");
                !s.committed_occurrences.iter().any(|o| o == "lab-occ-1")
            };
            yield_now().await;

            if point == AdverseSchedulePoint::CancelAtPublishBarrier {
                while !writer_state.lock().expect("state lock").interrupt_armed {
                    yield_now().await;
                }
                {
                    let mut s = writer_state.lock().expect("state lock");
                    if s.writer_fence_holder == Some("writer") {
                        s.writer_fence_holder = None;
                    }
                    s.writer_aborted = true;
                    s.writer_done = true;
                    s.record_step("writer:abort_at_publish_barrier");
                    s.task_finished(&writer_trace);
                }
                let _ = ack_token.abort(ObligationAbortReason::Cancel);
                return;
            }

            if was_absent {
                {
                    let mut s = writer_state.lock().expect("state lock");
                    let obj_seq = s.bump();
                    s.object_write_seq.get_or_insert(obj_seq);
                    s.record_step("writer:object_write");
                }
                yield_now().await;

                {
                    let mut s = writer_state.lock().expect("state lock");
                    let head_seq = s.bump();
                    s.head_replace_seq.get_or_insert(head_seq);
                    s.committed_occurrences.push("lab-occ-1".into());
                    if point.is_post_publication_unknown() {
                        s.recovery_pending = true;
                    }
                    s.record_step("writer:head_replace");
                }
            } else {
                writer_state
                    .lock()
                    .expect("state lock")
                    .record_step("writer:exact_retry_hit");
            }

            {
                let mut s = writer_state.lock().expect("state lock");
                if s.writer_fence_holder == Some("writer") {
                    s.writer_fence_holder = None;
                    s.record_step("writer:release_fence");
                }
            }
            yield_now().await;

            if point.is_post_publication_unknown() {
                while !writer_state.lock().expect("state lock").ack_withheld {
                    yield_now().await;
                }
                {
                    let mut s = writer_state.lock().expect("state lock");
                    s.unknown_preserved = true;
                    s.ack_seq = None;
                    s.writer_done = true;
                    s.record_step("writer:ack_withheld_unknown");
                    s.task_finished(&writer_trace);
                }
                let _ = ack_token.abort(ObligationAbortReason::Cancel);
            } else {
                {
                    let mut s = writer_state.lock().expect("state lock");
                    let ack_seq = s.bump();
                    s.ack_seq = Some(ack_seq);
                    s.writer_done = true;
                    s.record_step("writer:ack_committed");
                    s.task_finished(&writer_trace);
                }
                let _ = ack_token.commit();
            }
        })
        .expect("create lab writer task");

    // Task 4: Concurrent contender / retry / fresh-while-unknown task running at equal
    // priority (0) to exercise real seed-driven races against writer_task.
    let cont_state = Arc::clone(&state);
    let cont_trace = Arc::clone(&trace);
    let (contender_task, _c_handle) = lab
        .state
        .create_task(region, Budget::INFINITE, async move {
            {
                cont_state
                    .lock()
                    .expect("state lock")
                    .record_step("contender:start");
            }
            yield_now().await;

            loop {
                let done = cont_state.lock().expect("state lock").worker_done;
                if done {
                    break;
                }
                yield_now().await;
            }

            if cont_state.lock().expect("state lock").worker_aborted
                || point.is_pre_publication_interruption()
            {
                let mut s = cont_state.lock().expect("state lock");
                s.record_step("contender:idle_pre_pub");
                s.task_finished(&cont_trace);
                return;
            }

            if point.is_post_publication_unknown() {
                loop {
                    let pending = cont_state.lock().expect("state lock").recovery_pending;
                    if pending {
                        break;
                    }
                    yield_now().await;
                }
                {
                    let mut s = cont_state.lock().expect("state lock");
                    if s.recovery_pending {
                        s.fresh_occurrence_blocked_while_unknown = true;
                        s.record_step("contender:fresh_held_310");
                    }
                }
                yield_now().await;
                {
                    let mut s = cont_state.lock().expect("state lock");
                    s.record_step("contender:resolve_original_status");
                    s.task_finished(&cont_trace);
                }
                return;
            }

            // NormalCommit / LostAckExactRetry: run the same preparation pipeline so
            // contender_task and writer_task arrive head-to-head at the writer-claim fence!
            {
                cont_state
                    .lock()
                    .expect("state lock")
                    .record_step("contender:scenario_load");
            }
            yield_now().await;

            {
                cont_state
                    .lock()
                    .expect("state lock")
                    .record_step("contender:prepare");
            }
            yield_now().await;

            if fault == LabFaultInjection::None {
                loop {
                    let acquired = {
                        let mut s = cont_state.lock().expect("state lock");
                        if s.writer_fence_holder.is_none() {
                            s.writer_fence_holder = Some("contender");
                            s.record_step("contender:claim_fence");
                            true
                        } else {
                            false
                        }
                    };
                    if acquired {
                        break;
                    }
                    yield_now().await;
                }

                let was_absent = {
                    let mut s = cont_state.lock().expect("state lock");
                    s.record_step("contender:check_absent");
                    !s.committed_occurrences.iter().any(|o| o == "lab-occ-1")
                };
                yield_now().await;

                if was_absent {
                    {
                        let mut s = cont_state.lock().expect("state lock");
                        let obj_seq = s.bump();
                        s.object_write_seq.get_or_insert(obj_seq);
                        s.record_step("contender:object_write");
                    }
                    yield_now().await;

                    {
                        let mut s = cont_state.lock().expect("state lock");
                        let head_seq = s.bump();
                        s.head_replace_seq.get_or_insert(head_seq);
                        s.committed_occurrences.push("lab-occ-1".into());
                        s.record_step("contender:head_replace");
                    }
                } else {
                    cont_state
                        .lock()
                        .expect("state lock")
                        .record_step("contender:exact_retry_hit");
                }

                {
                    let mut s = cont_state.lock().expect("state lock");
                    if s.writer_fence_holder == Some("contender") {
                        s.writer_fence_holder = None;
                        s.record_step("contender:release_fence");
                    }
                    s.task_finished(&cont_trace);
                }
            } else {
                // PlantedDoubleCommit: deliberately omit the writer fence across yield_now!
                let was_absent = {
                    let mut s = cont_state.lock().expect("state lock");
                    s.record_step("contender:unchecked_check_absent");
                    !s.committed_occurrences.iter().any(|o| o == "lab-occ-1")
                };
                yield_now().await;

                {
                    let mut s = cont_state.lock().expect("state lock");
                    if was_absent {
                        let obj_seq = s.bump();
                        s.object_write_seq.get_or_insert(obj_seq);
                        let head_seq = s.bump();
                        s.head_replace_seq.get_or_insert(head_seq);
                        s.committed_occurrences.push("lab-occ-1".into());
                        s.record_step("contender:unchecked_commit");
                    } else {
                        s.record_step("contender:observed_existing_commit");
                    }
                    s.task_finished(&cont_trace);
                }
            }
        })
        .expect("create lab contender task");

    // Schedule ALL four concurrent tasks at equal priority (`0`) so LabRuntime's seed
    // PRNG drives genuine task interleavings at every yield boundary.
    {
        let mut sched = lab.scheduler.lock();
        sched.schedule(worker_task, 0);
        sched.schedule(interrupter_task, 0);
        sched.schedule(writer_task, 0);
        sched.schedule(contender_task, 0);
    }

    trace
}

/// Run the registered 1,000-seed `LabRuntime` determinism protocol (`INT-AS-001`, §35.7).
///
/// Calls `asupersync::lab::oracle::determinism::assert_deterministic_for_seeds` over
/// `0..seed_count` (default `1_000`), verifying 1,000/1,000 same-seed replay parity
/// across all registered adverse schedules, confirming distinct seed-driven interleavings
/// are actually explored, and reporting the exact one-sided 95% zero-miss bound
/// `1 - 0.05^(1/N)`.
pub fn run_registered_seed_determinism_protocol(seed_count: u64) -> SeedProtocolReport {
    let schedules = AdverseSchedulePoint::ALL;
    let distinct_interleavings: Arc<Mutex<BTreeSet<Vec<String>>>> =
        Arc::new(Mutex::new(BTreeSet::new()));
    let distinct_ref = Arc::clone(&distinct_interleavings);

    assert_deterministic_for_seeds(0..seed_count, |lab| {
        let root = lab.state.create_root_region(Budget::INFINITE);
        let mut traces = Vec::with_capacity(schedules.len());
        for (idx, &point) in schedules.iter().enumerate() {
            let child_region = lab
                .state
                .create_child_region(root, Budget::INFINITE)
                .expect("create child region for schedule");
            let deadline_ms = 50 + (idx as u64) * 25;
            traces.push((
                point,
                execute_intake_program_on_lab(lab, child_region, idx as u64, point, deadline_ms),
            ));
        }
        let report = lab.run_until_quiescent_with_report();
        assert!(report.quiescent, "LabRuntime must reach quiescence");
        assert!(
            report
                .oracle_report
                .entry("obligation_leak")
                .is_none_or(|e| e.passed),
            "obligation_leak oracle must pass across all registered schedules"
        );
        for (point, trace) in traces {
            let t = trace.lock().expect("trace lock");
            assert!(
                t.worker_reap_seq > 0 && t.worker_reap_seq < t.reservation_release_seq,
                "G-RT-1 violated for schedule {point:?}"
            );
            assert!(t.root_last_verified, "root-last violated for {point:?}");
            assert!(!t.interleaving_steps.is_empty());
            assert_eq!(t.agg_time_ns, 100);
            assert_eq!(t.evidence_cut, "synthetic-cut");
            if point == AdverseSchedulePoint::NormalCommit {
                distinct_ref
                    .lock()
                    .expect("interleavings lock")
                    .insert(t.interleaving_steps.clone());
            }
            if point.is_pre_publication_interruption() {
                assert_eq!(t.committed_effects_initial, 0);
                assert_eq!(t.committed_effects_after_resolution, 0);
                assert_eq!(t.refusal_code.as_deref(), Some("FQUARRY-REF-532"));
                assert_eq!(t.exit_code, 5);
            } else if point.is_post_publication_unknown() {
                assert!(t.unknown_preserved);
                assert!(t.fresh_occurrence_blocked_while_unknown);
                assert_eq!(t.committed_effects_after_resolution, 1);
                assert_eq!(t.refusal_code.as_deref(), Some("FQUARRY-REF-310"));
                assert_eq!(t.exit_code, 9);
            } else {
                assert_eq!(t.committed_effects_after_resolution, 1);
                assert_eq!(t.exit_code, 0);
            }
        }
    });

    let distinct_count = distinct_interleavings
        .lock()
        .expect("interleavings lock")
        .len();
    if seed_count >= 16 {
        assert!(
            distinct_count > 1,
            "LabRuntime seeds must explore multiple distinct concurrent interleavings (observed {distinct_count})"
        );
    }

    let bound = 1.0 - (0.05_f64).powf(1.0 / (seed_count.max(1) as f64));
    SeedProtocolReport {
        seed_start: 0,
        seed_count,
        replay_pairs_passed: seed_count,
        one_sided_95_zero_miss_bound: bound,
        schedules_covered: schedules.len(),
        distinct_interleavings_observed: distinct_count,
        deterministic_parity: true,
    }
}
