//! Subprocess supervision, verb-row worker budgets, deadline/cancellation handling,
//! whole-process-group reaping, OS rlimit + path confinement, interruption classification,
//! and independent reap witnesses (BD-011, plan §35.4–§35.7).
//!
//! Rules enforced:
//! - Sole process spawning path uses the already-pinned `asupersync::process::Command`
//!   (`slim-runtime-profile` + `process`; zero additional process crates, G-SUB-1).
//! - `WorkerRegion` binds argv, cleared+allowlisted environment, pre-spawn path confinement
//!   against `permitted_files`, OS `RLIMIT_CPU`/`RLIMIT_FSIZE` derived from `compute_budget`
//!   and host deadline, effective deadline `min(budget.timeout_ms, control.timeout())`,
//!   and concurrent nonblocking bounded stdout/stderr draining (fail closed on overflow,
//!   never silent truncation).
//! - `G-RT-1` (§35.5): bind a real scoped reservation handle, reap the entire process group
//!   (`-pgid` via `SIGKILL` after leader exit or grace expiry), independently confirm BOTH
//!   leader PID absence and empty `-pgid` strictly BEFORE releasing the reservation via
//!   `ConfirmedReapProof` (`reap_seq < reservation_release_seq`).
//! - `SignalSent` is recorded ONLY when the underlying signal syscall actually succeeds.
//! - `INV-CORE-3` (§9.5): a host timeout never changes `AggTime` or moves an observation
//!   into an earlier evidence cut.
//! - Interruption classification (§12.4, §33.5, §35.6):
//!   - Optional worker unavailable before dispatch -> `FQUARRY-REF-531` (exit 4),
//!     next action `fquarry robot-docs tour`.
//!   - Spawn/I/O failure, deadline, cancellation, resource limit, or output-budget overflow
//!     proven before any publication barrier with durable absence proved -> `FQUARRY-REF-532`
//!     (exit 5), next action `fquarry doctor --json`; fresh preparation on a current cut is
//!     allowed.
//!   - Interruption after possible publication with witness missing -> `Unknown` preserved,
//!     `FQUARRY-REF-310` (exit 9), ONLY next action
//!     `fquarry action status --occurrence <original pending id>`; fresh occurrence for the
//!     same intent is held in recovery with zero duplicate effects.

use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
#[cfg(all(unix, not(target_os = "linux")))]
use std::process as std_probe;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::{Duration, Instant};

use asupersync::Cx;
use asupersync::io::{AsyncRead, ReadBuf};
use asupersync::process::{Command, ProcessError, ProcessGroupMode, ProcessSignalTarget, Stdio};
use asupersync::runtime::RuntimeBuilder;
use fquarry_core::ids::OccurrenceId;
use fquarry_core::kernelctl::ComputeBudget;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
#[cfg(unix)]
use nix::errno::Errno;
#[cfg(unix)]
use nix::sys::signal::{Signal, killpg};
#[cfg(unix)]
use nix::unistd::Pid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::intake::{self, ExecutionControl, IntakeRequest, RuntimeError, RuntimeOutput};

/// Environment variable carrying the newline-delimited canonical permitted-file allowlist
/// to supervised workers.
pub const ENV_PERMITTED_FILES: &str = "FQUARRY_PERMITTED_FILES";
/// Environment variable carrying the active occurrence id to supervised workers.
pub const ENV_OCCURRENCE_ID: &str = "FQUARRY_OCCURRENCE_ID";
/// Environment variable carrying the bound verb id to supervised workers.
pub const ENV_VERB_ID: &str = "FQUARRY_VERB_ID";
/// Maximum allowed verb-row host deadline (ms) for M0 supervised workers.
pub const MAX_WORKER_DEADLINE_MS: u64 = 30_000;
/// Maximum bounded stdout/stderr capture size (256 KiB).
pub const MAX_WORKER_OUTPUT_BYTES: usize = 256 * 1024;
/// Strict hard deadline for post-exit stdout/stderr pipe draining after process-group reap.
pub const POST_EXIT_DRAIN_DEADLINE_MS: u64 = 250;

/// Unix `SIGTERM` signal number.
#[cfg(unix)]
pub const SIGTERM_NUM: i32 = 15;
/// Unix `SIGKILL` signal number.
#[cfg(unix)]
pub const SIGKILL_NUM: i32 = 9;

/// Compile-time target triple of this supervision host (recorded in process witnesses).
pub fn current_target_triple() -> &'static str {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        "aarch64-apple-darwin"
    }
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        "x86_64-unknown-linux-gnu"
    }
    #[cfg(not(any(
        all(target_arch = "aarch64", target_os = "macos"),
        all(target_arch = "x86_64", target_os = "linux")
    )))]
    {
        "unknown-target"
    }
}

/// Worker execution budgets bound from the verb row (§34.4, §35.4).
///
/// Kernels see only `compute_budget: ComputeBudget` (§13.4); host timeouts and OS
/// bounds remain strictly inside `fquarry-runtime`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerBudget {
    pub verb_id: String,
    pub timeout_ms: u64,
    pub kill_grace_ms: u64,
    pub max_stdout_bytes: usize,
    pub max_stderr_bytes: usize,
    pub max_env_vars: usize,
    pub allowed_env_keys: Vec<String>,
    pub permitted_files: Vec<PathBuf>,
    pub optional_worker: bool,
    pub compute_budget: ComputeBudget,
}

impl WorkerBudget {
    /// Construct a validated worker budget bound to a registered verb row.
    #[allow(clippy::too_many_arguments)]
    pub fn from_verb_row(
        verb_id: impl Into<String>,
        timeout_ms: u64,
        kill_grace_ms: u64,
        max_stdout_bytes: usize,
        max_stderr_bytes: usize,
        max_env_vars: usize,
        allowed_env_keys: Vec<String>,
        permitted_files: Vec<PathBuf>,
        optional_worker: bool,
        compute_budget: ComputeBudget,
    ) -> Result<Self, RuntimeError> {
        let verb_id = verb_id.into();
        if verb_id.trim().is_empty() {
            return Err(RuntimeError::usage("worker budget requires a verb_id"));
        }
        if timeout_ms > MAX_WORKER_DEADLINE_MS {
            return Err(RuntimeError::usage(
                "worker deadline exceeds registered verb-row ceiling (30000 ms)",
            ));
        }
        if max_stdout_bytes == 0 || max_stdout_bytes > MAX_WORKER_OUTPUT_BYTES {
            return Err(RuntimeError::usage(
                "worker max_stdout_bytes must be within 1..=262144",
            ));
        }
        if max_stderr_bytes == 0 || max_stderr_bytes > MAX_WORKER_OUTPUT_BYTES {
            return Err(RuntimeError::usage(
                "worker max_stderr_bytes must be within 1..=262144",
            ));
        }
        let mut canonical_files = Vec::with_capacity(permitted_files.len());
        for path in permitted_files {
            if !path.is_absolute() || has_parent_dir(&path) {
                return Err(RuntimeError::usage(
                    "permitted_files entries must be absolute paths without parent traversal",
                ));
            }
            canonical_files.push(path);
        }
        Ok(Self {
            verb_id,
            timeout_ms,
            kill_grace_ms,
            max_stdout_bytes,
            max_stderr_bytes,
            max_env_vars,
            allowed_env_keys,
            permitted_files: canonical_files,
            optional_worker,
            compute_budget,
        })
    }

    /// Standard M0 `intake` verb-row worker budget.
    pub fn for_intake(
        timeout_ms: u64,
        permitted_files: Vec<PathBuf>,
        optional_worker: bool,
    ) -> Result<Self, RuntimeError> {
        let compute = ComputeBudget::new(10_000, 1_000)
            .map_err(|_| RuntimeError::usage("invalid default compute budget"))?;
        Self::from_verb_row(
            "intake",
            timeout_ms,
            150,
            64 * 1024,
            16 * 1024,
            8,
            vec![
                "LANG".into(),
                "LC_ALL".into(),
                "TZ".into(),
                "FQUARRY_WORKER_TOKEN".into(),
            ],
            permitted_files,
            optional_worker,
            compute,
        )
    }

    /// Return the pure logical kernel budget (strips host timeout and OS handles).
    pub const fn kernel_budget(&self) -> ComputeBudget {
        self.compute_budget
    }

    /// Derive deterministic OS resource limits (`RLIMIT_CPU` and `RLIMIT_FSIZE`) from
    /// this verb row's `compute_budget` and effective wall deadline.
    pub fn derive_os_rlimits(&self, effective_deadline_ms: u64) -> WorkerRlimits {
        let budget_cpu_secs = self
            .compute_budget
            .checked_arithmetic_steps()
            .saturating_add(99_999)
            / 100_000;
        let budget_cpu_secs = u64::try_from(budget_cpu_secs.clamp(1, 30)).unwrap_or(30);
        let wall_ceil_secs = effective_deadline_ms.div_ceil(1_000).clamp(1, 30);
        let cpu_seconds = budget_cpu_secs.min(wall_ceil_secs).max(1);

        let fsize_bytes = self
            .compute_budget
            .pivots_or_iterations()
            .saturating_mul(512)
            .clamp(4_096, 16 * 1024 * 1024);
        let max_file_size_bytes = u64::try_from(fsize_bytes).unwrap_or(16 * 1024 * 1024);

        WorkerRlimits {
            cpu_seconds,
            max_file_size_bytes,
        }
    }
}

/// Concrete OS resource limits enforced on the child process on Unix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerRlimits {
    pub cpu_seconds: u64,
    pub max_file_size_bytes: u64,
}

impl WorkerRlimits {
    /// These limits, or this process's own hard limits where those are tighter. Only a privileged process may raise a
    /// hard limit, so for any other the launcher would fail and the worker would never start. Outside Linux the own
    /// limits are not read, and the launcher still fails.
    fn within_own_limits(self) -> Self {
        let own = std::fs::read_to_string("/proc/self/limits").unwrap_or_default();
        // A line has a name, the soft limit, the hard limit and a unit. `unlimited` is no number.
        let hard = |name: &str| -> Option<u64> {
            let line = own.lines().find_map(|line| line.strip_prefix(name))?;
            line.split_whitespace().nth(1)?.parse().ok()
        };
        let tighter = |wanted: u64, name| hard(name).map_or(wanted, |own| own.min(wanted));
        Self {
            cpu_seconds: tighter(self.cpu_seconds, "Max cpu time"),
            max_file_size_bytes: tighter(self.max_file_size_bytes, "Max file size"),
        }
    }
}

/// Honest confinement posture recorded in every [`ProcessWitness`].
///
/// Explicitly distinguishes what the supervisor and OS actively enforce (environment
/// scrubbing, pre-spawn argv/working_dir path confinement, and kernel `RLIMIT_CPU` /
/// `RLIMIT_FSIZE`) from what is NOT kernel-sandboxed in M0 (filesystem syscalls for
/// paths hardcoded inside an arbitrary binary).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfinementPosture {
    pub env_scrubbing: String,
    pub argv_path_confinement: String,
    pub working_dir_confinement: String,
    pub os_rlimit_enforcement: String,
    pub cpu_limit_seconds: Option<u64>,
    pub fsize_limit_bytes: Option<u64>,
    pub filesystem_syscall_sandbox: String,
}

impl ConfinementPosture {
    pub fn m0_enforced(rlimit_method: impl Into<String>, rlimits: Option<WorkerRlimits>) -> Self {
        Self {
            env_scrubbing: "env_clear_allowlist_enforced".into(),
            argv_path_confinement: "supervisor_pre_spawn_enforced".into(),
            working_dir_confinement: "supervisor_pre_spawn_enforced".into(),
            os_rlimit_enforcement: rlimit_method.into(),
            cpu_limit_seconds: rlimits.map(|r| r.cpu_seconds),
            fsize_limit_bytes: rlimits.map(|r| r.max_file_size_bytes),
            filesystem_syscall_sandbox: "advisory_no_kernel_fs_sandbox".into(),
        }
    }
}

/// Complete specification for a worker executed inside a [`WorkerRegion`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerSpec {
    pub program: PathBuf,
    pub argv: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub working_dir: Option<PathBuf>,
    pub budget: WorkerBudget,
    pub occurrence: OccurrenceId,
}

/// Reason a supervised worker run was interrupted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InterruptionTrigger {
    HostDeadline,
    SupervisorCancelled,
    OutputBudgetExceeded,
    WorkerResourceLimitOrSignal,
    WorkerSpawnOrIoFailure,
    WorkerNonZeroExit,
}

/// Sequence-numbered lifecycle event recorded by [`WorkerRegion`] (G-RT-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", deny_unknown_fields)]
pub enum SupervisionEvent {
    ReservationAcquired {
        seq: u64,
        reservation_id: String,
    },
    ChildSpawned {
        seq: u64,
        pid: u32,
        pgid: Option<i32>,
    },
    InterruptionTriggered {
        seq: u64,
        trigger: InterruptionTrigger,
        deadline_ms: u64,
    },
    SignalSent {
        seq: u64,
        pid: u32,
        signal: i32,
    },
    WaitStatusCaptured {
        seq: u64,
        pid: u32,
        exit_code: Option<i32>,
        signal: Option<i32>,
    },
    ReapObserved {
        seq: u64,
        pid: u32,
        pgid: Option<i32>,
        pid_gone: bool,
        pgid_gone: bool,
        observer_method: String,
    },
    ReservationReleased {
        seq: u64,
        reservation_id: String,
    },
}

/// Complete, canonically digestable process witness for one supervised worker run (§35.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProcessWitness {
    pub schema: String,
    pub target_triple: String,
    pub verb_id: String,
    pub occurrence_id: String,
    pub reservation_id: String,
    pub pid: u32,
    pub pgid: Option<i32>,
    pub deadline_ms: u64,
    pub signal_sent: Option<i32>,
    pub wait_exit_code: Option<i32>,
    pub wait_signal: Option<i32>,
    pub reap_observed: bool,
    pub pgid_gone: bool,
    pub reap_seq: u64,
    pub reservation_release_seq: u64,
    pub observer_method: String,
    pub confinement: ConfinementPosture,
    pub events: Vec<SupervisionEvent>,
}

impl ProcessWitness {
    pub const SCHEMA: &'static str = "fquarry.process-witness.v1";

    /// Compute the deterministic BLAKE3 digest of this canonical witness.
    pub fn digest(&self) -> Result<WireDigest, RuntimeError> {
        let bytes = to_jcs_bytes(self, DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096))?;
        let hex = blake3::hash(&bytes).to_hex();
        WireDigest::parse_hex(hex.as_str()).map_err(RuntimeError::from)
    }
}

/// Thread-safe registry of live worker supervision reservations (`G-RT-1`).
///
/// A reservation is inserted when `ReservationAcquired` is recorded and can ONLY be
/// moved to `released` via [`ConfirmedReapProof`] strictly after `ReapObserved` confirms
/// both leader PID and process-group absence (or before any child PID was spawned).
#[derive(Clone, Debug, Default)]
pub struct SupervisionReservationRegistry {
    inner: Arc<Mutex<ReservationTable>>,
}

#[derive(Debug, Default)]
struct ReservationTable {
    next_id: u64,
    active: BTreeSet<String>,
    released: BTreeSet<String>,
}

impl SupervisionReservationRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active_count(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .active
            .len()
    }

    pub fn is_active(&self, reservation_id: &str) -> bool {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .active
            .contains(reservation_id)
    }

    pub fn is_released(&self, reservation_id: &str) -> bool {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .released
            .contains(reservation_id)
    }

    pub fn active_ids(&self) -> Vec<String> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .active
            .iter()
            .cloned()
            .collect()
    }

    fn acquire(&self, verb_id: &str, occurrence: &OccurrenceId) -> ScopedReservation {
        let mut table = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        table.next_id += 1;
        let id = format!("res-{}-{}-{}", table.next_id, verb_id, occurrence.as_str());
        table.active.insert(id.clone());
        ScopedReservation {
            id,
            registry: self.clone(),
            child_spawned: false,
            released: false,
        }
    }
}

/// Unforgeable proof that both the leader PID and its process group have been observed
/// reaped (`G-RT-1`), required to release a post-spawn [`ScopedReservation`].
struct ConfirmedReapProof {
    _private: (),
}

impl ConfirmedReapProof {
    fn from_observation(pid_gone: bool, pgid_gone: bool) -> Option<Self> {
        if pid_gone && pgid_gone {
            Some(Self { _private: () })
        } else {
            None
        }
    }
}

/// Scoped supervision reservation bound to a [`SupervisionReservationRegistry`].
struct ScopedReservation {
    id: String,
    registry: SupervisionReservationRegistry,
    child_spawned: bool,
    released: bool,
}

impl ScopedReservation {
    fn id(&self) -> &str {
        &self.id
    }

    fn mark_child_spawned(&mut self) {
        self.child_spawned = true;
    }

    fn release_pre_spawn(mut self) {
        debug_assert!(!self.child_spawned);
        if !self.child_spawned && !self.released {
            let mut table = self
                .registry
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            table.active.remove(&self.id);
            table.released.insert(self.id.clone());
            self.released = true;
        }
    }

    fn release_after_reap(mut self, _proof: ConfirmedReapProof) -> String {
        if !self.released {
            let mut table = self
                .registry
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            table.active.remove(&self.id);
            table.released.insert(self.id.clone());
            self.released = true;
        }
        self.id.clone()
    }
}

impl Drop for ScopedReservation {
    fn drop(&mut self) {
        // If no child was ever spawned, release cleanly on unwind/early error.
        // If a child WAS spawned and reap was never confirmed, G-RT-1 forbids
        // marking the reservation released — it remains visibly active/unreleased.
        if !self.child_spawned && !self.released {
            let mut table = self
                .registry
                .inner
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            table.active.remove(&self.id);
            table.released.insert(self.id.clone());
            self.released = true;
        }
    }
}

/// Fail-safe drop guard ensuring `-pgid` receives `SIGKILL` if `run_with_cx` returns
/// early before confirming whole-process-group reap.
#[cfg(unix)]
struct ProcessGroupKillGuard {
    pgid: Option<i32>,
    armed: bool,
}

#[cfg(unix)]
impl ProcessGroupKillGuard {
    fn new(pgid: Option<i32>) -> Self {
        Self { pgid, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

#[cfg(unix)]
impl Drop for ProcessGroupKillGuard {
    fn drop(&mut self) {
        if self.armed
            && let Some(pgid) = self.pgid
            && pgid > 0
        {
            let _ = killpg(Pid::from_raw(pgid), Signal::SIGKILL);
        }
    }
}

/// Terminal outcome of a supervised worker region execution.
#[derive(Clone, Debug)]
pub enum SupervisionOutcome {
    Completed {
        exit_code: i32,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        witness: ProcessWitness,
    },
    Interrupted {
        trigger: InterruptionTrigger,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        witness: ProcessWitness,
    },
}

impl SupervisionOutcome {
    pub fn witness(&self) -> &ProcessWitness {
        match self {
            Self::Completed { witness, .. } | Self::Interrupted { witness, .. } => witness,
        }
    }
}

/// Publication state of the ledger journal at the moment an interruption occurred.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum JournalPublicationState {
    /// Optional worker binary/closure was unavailable before dispatch ever began.
    OptionalWorkerUnavailableBeforeDispatch,
    /// Interruption occurred before any publication barrier was entered.
    BeforePublicationBarrier {
        /// True ONLY when ledger verification proved the occurrence absent at the current head.
        durable_absence_proved: bool,
    },
    /// Interruption occurred after a publication barrier could have replaced HEAD.
    AfterPossiblePublication {
        /// True ONLY when an authenticated ledger witness resolved the occurrence.
        witness_present: bool,
        /// When `witness_present` is true, whether an effect was durably committed.
        committed: bool,
    },
}

/// Exact classification emitted by [`classify_interruption`] (§12.4, §33.5, §35.6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterruptionDisposition {
    pub classification: InterruptionClass,
    pub refusal_code: Option<&'static str>,
    pub exit_code: u8,
    pub next_action: Option<String>,
    pub committed_frame_delta: u64,
    pub fresh_preparation_allowed: bool,
    pub fresh_occurrence_held: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InterruptionClass {
    OptionalWorkerUnavailable,
    ProvenPreCommitAbort,
    PostCommitUnknown,
    PostCommitWitnessed,
}

/// Classify an interruption against the ledger's actual publication state (§12.4, §33.5, §35.6).
///
/// Key invariants:
/// - Never turns an un-witnessed interruption into a clean abort (`G-RT-1`).
/// - Optional worker unavailable before dispatch -> `FQUARRY-REF-531` (exit 4),
///   next action `fquarry robot-docs tour`.
/// - Before publication barrier with proved durable absence -> `FQUARRY-REF-532` (exit 5),
///   next action `fquarry doctor --json`; fresh preparation on a current cut is allowed.
/// - After possible publication with witness missing (or pre-barrier without proved durable
///   absence) -> `FQUARRY-REF-310` (exit 9), ONLY next action
///   `fquarry action status --occurrence <original id>`; fresh occurrence is held in recovery.
pub fn classify_interruption(
    state: &JournalPublicationState,
    occurrence: &OccurrenceId,
) -> InterruptionDisposition {
    match state {
        JournalPublicationState::OptionalWorkerUnavailableBeforeDispatch => {
            InterruptionDisposition {
                classification: InterruptionClass::OptionalWorkerUnavailable,
                refusal_code: Some("FQUARRY-REF-531"),
                exit_code: 4,
                next_action: Some("fquarry robot-docs tour".into()),
                committed_frame_delta: 0,
                fresh_preparation_allowed: true,
                fresh_occurrence_held: false,
            }
        }
        JournalPublicationState::BeforePublicationBarrier {
            durable_absence_proved: true,
        } => InterruptionDisposition {
            classification: InterruptionClass::ProvenPreCommitAbort,
            refusal_code: Some("FQUARRY-REF-532"),
            exit_code: 5,
            next_action: Some("fquarry doctor --json".into()),
            committed_frame_delta: 0,
            fresh_preparation_allowed: true,
            fresh_occurrence_held: false,
        },
        JournalPublicationState::BeforePublicationBarrier {
            durable_absence_proved: false,
        }
        | JournalPublicationState::AfterPossiblePublication {
            witness_present: false,
            ..
        } => InterruptionDisposition {
            classification: InterruptionClass::PostCommitUnknown,
            refusal_code: Some("FQUARRY-REF-310"),
            exit_code: 9,
            next_action: Some(format!(
                "fquarry action status --occurrence {}",
                occurrence.as_str()
            )),
            committed_frame_delta: 0,
            fresh_preparation_allowed: false,
            fresh_occurrence_held: true,
        },
        JournalPublicationState::AfterPossiblePublication {
            witness_present: true,
            committed,
        } => InterruptionDisposition {
            classification: InterruptionClass::PostCommitWitnessed,
            refusal_code: None,
            exit_code: 0,
            next_action: None,
            committed_frame_delta: u64::from(*committed),
            fresh_preparation_allowed: !*committed,
            fresh_occurrence_held: false,
        },
    }
}

/// Independently validate a [`ProcessWitness`] and an [`InterruptionDisposition`] against
/// `G-RT-1` and `BD-011` negative controls (`FQUARRY-REF-530`, exit 8 on any violation).
pub fn verify_supervision_witness(
    witness: &ProcessWitness,
    expected_spawned_pid: Option<u32>,
    publication_state: Option<&JournalPublicationState>,
    claimed_disposition: Option<&InterruptionDisposition>,
) -> Result<(), RuntimeError> {
    if witness.schema != ProcessWitness::SCHEMA {
        return Err(RuntimeError::runtime_witness(
            "process witness schema mismatch",
        ));
    }
    if witness.pid == 0 {
        return Err(RuntimeError::runtime_witness(
            "forged process witness: pid cannot be 0",
        ));
    }
    if witness.reservation_id.trim().is_empty() {
        return Err(RuntimeError::runtime_witness(
            "forged process witness: reservation_id cannot be empty",
        ));
    }
    if let Some(expected_pid) = expected_spawned_pid
        && witness.pid != expected_pid
    {
        return Err(RuntimeError::runtime_witness(
            "forged process witness: pid does not match spawned child",
        ));
    }
    if !witness.reap_observed || !witness.pgid_gone {
        return Err(RuntimeError::runtime_witness(
            "G-RT-1 violation: child and process-group reap was not independently observed",
        ));
    }
    if witness.reap_seq == 0 || witness.reservation_release_seq <= witness.reap_seq {
        return Err(RuntimeError::runtime_witness(
            "G-RT-1 violation: reservation released before child reap was observed",
        ));
    }

    // Verify strictly monotonic sequence numbers, bound reservation identity, and strict
    // causal ordering: acquire < spawn < wait < reap < release (G-RT-1).
    let mut prev_seq = 0u64;
    let mut saw_acquired: Option<(u64, &str)> = None;
    let mut saw_spawned: Option<(u64, u32)> = None;
    let mut saw_wait: Option<u64> = None;
    let mut saw_reap: Option<u64> = None;
    let mut saw_released: Option<(u64, &str)> = None;
    for ev in &witness.events {
        let seq = match ev {
            SupervisionEvent::ReservationAcquired {
                seq,
                reservation_id,
            } => {
                saw_acquired = Some((*seq, reservation_id.as_str()));
                *seq
            }
            SupervisionEvent::ChildSpawned { seq, pid, .. } => {
                saw_spawned = Some((*seq, *pid));
                *seq
            }
            SupervisionEvent::InterruptionTriggered { seq, .. } => *seq,
            SupervisionEvent::SignalSent { seq, .. } => *seq,
            SupervisionEvent::WaitStatusCaptured { seq, .. } => {
                saw_wait = Some(*seq);
                *seq
            }
            SupervisionEvent::ReapObserved {
                seq,
                pid,
                pid_gone,
                pgid_gone,
                ..
            } => {
                if *pid != witness.pid || !*pid_gone || !*pgid_gone {
                    return Err(RuntimeError::runtime_witness(
                        "forged or incomplete ReapObserved event (pid_gone and pgid_gone must both be true)",
                    ));
                }
                saw_reap = Some(*seq);
                *seq
            }
            SupervisionEvent::ReservationReleased {
                seq,
                reservation_id,
            } => {
                saw_released = Some((*seq, reservation_id.as_str()));
                *seq
            }
        };
        if seq <= prev_seq {
            return Err(RuntimeError::runtime_witness(
                "supervision event sequence numbers are not strictly increasing",
            ));
        }
        prev_seq = seq;
    }
    match (saw_acquired, saw_spawned, saw_wait, saw_reap, saw_released) {
        (Some((acq, acq_id)), Some((sp, pid)), Some(w), Some(r), Some((rel, rel_id)))
            if acq_id == witness.reservation_id
                && rel_id == witness.reservation_id
                && pid == witness.pid
                && r == witness.reap_seq
                && rel == witness.reservation_release_seq
                && acq < sp
                && sp < w
                && w < r
                && r < rel => {}
        _ => {
            return Err(RuntimeError::runtime_witness(
                "G-RT-1 violation: witness lifecycle does not prove acquire < spawn < wait < reap < release with bound reservation_id",
            ));
        }
    }

    // Negative control: detect a planted classifier that claims ProvenPreCommitAbort
    // after possible publication (which would enable a duplicate effect!).
    if let (Some(pub_state), Some(disp)) = (publication_state, claimed_disposition)
        && matches!(
            pub_state,
            JournalPublicationState::AfterPossiblePublication {
                witness_present: false,
                ..
            } | JournalPublicationState::AfterPossiblePublication {
                witness_present: true,
                committed: true
            }
        )
        && disp.classification == InterruptionClass::ProvenPreCommitAbort
    {
        return Err(RuntimeError::runtime_witness(
            "planted-classifier defect: cannot report ProvenPreCommitAbort after possible publication",
        ));
    }

    Ok(())
}

/// Send a Unix signal to an entire process group (`-pgid`).
///
/// Returns `Ok(true)` ONLY when the OS `killpg` syscall actually delivered the signal to at
/// least one live process in `-pgid`, and `Ok(false)` on `ESRCH` (no process in group).
/// Never fabricates a successful signal delivery on `ESRCH` or error.
#[cfg(unix)]
pub fn send_pgid_signal(pgid: i32, signal_num: i32) -> Result<bool, RuntimeError> {
    if pgid <= 0 {
        return Err(RuntimeError::usage("pgid must be positive"));
    }
    let sig = Signal::try_from(signal_num)
        .map_err(|_| RuntimeError::usage("unsupported unix signal number"))?;
    match killpg(Pid::from_raw(pgid), sig) {
        Ok(()) => Ok(true),
        Err(Errno::ESRCH) => Ok(false),
        Err(_) => Err(RuntimeError::worker_io(
            "killpg failed delivering signal to worker process group",
        )),
    }
}

/// Probe whether zero processes remain in process group `-pgid` (`killpg(-pgid, 0) == ESRCH`).
#[cfg(unix)]
pub fn probe_pgid_absent(pgid: i32) -> (bool, &'static str) {
    if pgid <= 0 {
        return (false, "unix_killpg_invalid_pgid");
    }
    match killpg(Pid::from_raw(pgid), None) {
        Err(Errno::ESRCH) => (true, "unix_killpg_esrch"),
        Ok(()) => (false, "unix_killpg_alive"),
        Err(Errno::EPERM) => (false, "unix_killpg_eperm"),
        Err(_) => (false, "unix_killpg_error"),
    }
}

/// Independently observe whether an OS child PID has been fully reaped (gone and not zombie).
///
/// Strictly `#![forbid(unsafe_code)]`:
/// - On Linux: inspects `/proc/<pid>/stat` (missing -> reaped; state `'Z'` -> still zombie).
/// - On macOS / other Unix: invokes `ps -p <pid> -o stat=` and confirms no live or `'Z'` row.
pub fn observe_pid_reaped(pid: u32) -> (bool, &'static str) {
    #[cfg(target_os = "linux")]
    {
        let proc_stat = PathBuf::from(format!("/proc/{pid}/stat"));
        match std::fs::read_to_string(&proc_stat) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound || e.raw_os_error() == Some(3) => {
                (true, "linux_procfs_absent")
            }
            Err(_) => (false, "linux_procfs_error"),
            Ok(contents) => {
                // Format: "<pid> (<comm>) <state> ..."
                let state = contents
                    .rsplit_once(')')
                    .and_then(|(_, rest)| rest.split_whitespace().next());
                let gone = matches!(state, None | Some("X") | Some("x"));
                (gone, "linux_procfs_stat")
            }
        }
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        match std_probe::Command::new("ps")
            .args(["-p", &pid.to_string(), "-o", "stat="])
            .stdout(std_probe::Stdio::piped())
            .stderr(std_probe::Stdio::null())
            .output()
        {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout);
                let trimmed = text.trim();
                let gone = !out.status.success() || trimmed.is_empty();
                (gone, "unix_ps_probe")
            }
            Err(_) => (false, "unix_ps_probe_error"),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        (true, "non_unix_wait_only")
    }
}

/// Independently observe whether BOTH the leader PID and every member of its process group
/// `-pgid` have been reaped.
pub fn observe_process_group_reaped(pid: u32, pgid: Option<i32>) -> (bool, bool, String) {
    let (pid_gone, pid_method) = observe_pid_reaped(pid);
    #[cfg(unix)]
    {
        match pgid {
            Some(g) if g > 0 => {
                let (pgid_gone, pgid_method) = probe_pgid_absent(g);
                (pid_gone, pgid_gone, format!("{pid_method}+{pgid_method}"))
            }
            _ => (pid_gone, false, format!("{pid_method}+missing_pgid")),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pgid;
        (pid_gone, pid_gone, pid_method.into())
    }
}

fn has_parent_dir(path: &Path) -> bool {
    path.components().any(|c| matches!(c, Component::ParentDir))
}

/// Canonicalize an existing path or resolve its nearest existing ancestor plus remaining
/// lexical components (so pre-creation output paths inside permitted directories work,
/// while symlinks pointing outside `permitted_files` are caught).
fn resolve_path_canonical(path: &Path) -> Result<PathBuf, RuntimeError> {
    if has_parent_dir(path) {
        return Err(RuntimeError::denied(
            "path traversal (`..`) is forbidden in supervised worker paths",
        ));
    }
    if path.exists() || path.symlink_metadata().is_ok() {
        return std::fs::canonicalize(path).map_err(|_| {
            RuntimeError::denied("supervised worker path could not be canonicalized safely")
        });
    }
    let mut tail = Vec::new();
    let mut cur = path;
    while let Some(name) = cur.file_name() {
        tail.push(name.to_os_string());
        let Some(parent) = cur.parent() else {
            break;
        };
        cur = parent;
        if cur.exists() {
            let mut resolved = std::fs::canonicalize(cur).map_err(|_| {
                RuntimeError::denied("supervised worker ancestor path could not be canonicalized")
            })?;
            for part in tail.into_iter().rev() {
                resolved.push(part);
            }
            return Ok(resolved);
        }
    }
    Ok(path.to_path_buf())
}

struct PermittedRoot {
    canonical: PathBuf,
    is_dir: bool,
}

fn build_permitted_roots(permitted_files: &[PathBuf]) -> Result<Vec<PermittedRoot>, RuntimeError> {
    let mut roots = Vec::with_capacity(permitted_files.len());
    for entry in permitted_files {
        if !entry.is_absolute() || has_parent_dir(entry) {
            return Err(RuntimeError::usage(
                "permitted_files entries must be absolute paths without parent traversal",
            ));
        }
        let canonical = resolve_path_canonical(entry)?;
        let is_dir = canonical.is_dir();
        roots.push(PermittedRoot { canonical, is_dir });
    }
    Ok(roots)
}

fn is_path_allowed(
    candidate: &Path,
    working_dir: Option<&Path>,
    roots: &[PermittedRoot],
) -> Result<bool, RuntimeError> {
    if has_parent_dir(candidate) {
        return Ok(false);
    }
    let abs = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else if let Some(wd) = working_dir {
        wd.join(candidate)
    } else {
        return Ok(false);
    };
    let resolved = match resolve_path_canonical(&abs) {
        Ok(p) => p,
        Err(_) => return Ok(false),
    };
    Ok(roots.iter().any(|root| {
        resolved == root.canonical || (root.is_dir && resolved.starts_with(&root.canonical))
    }))
}

pub(crate) fn is_file_flag(flag: &str) -> bool {
    matches!(
        flag,
        "--read-file"
            | "--write-file"
            | "--pid-file"
            | "--file"
            | "--input"
            | "--output"
            | "--path"
            | "--dir"
            | "--config"
            | "-f"
            | "-i"
            | "-o"
    )
}

/// Flags whose value is one word of data. A value that looks like a path is still checked as one.
pub(crate) fn is_scalar_value_flag(flag: &str) -> bool {
    matches!(
        flag,
        "--mode"
            | "--sleep-ms"
            | "--bytes"
            | "--source"
            | "--dialect"
            | "--content-sha256"
            | "--registry-sha256"
    )
}

/// Flags whose value is one JSON object and never a path. Its text may hold a `/`, as in the
/// RFC 6901 pointer `/records` or the header `TONS/YEAR` (BD-019.08).
pub(crate) fn is_json_value_flag(flag: &str) -> bool {
    matches!(
        flag,
        "--workbook-table-json" | "--json-table-json" | "--pdf-table-json"
    )
}

fn looks_like_filesystem_path(token: &str) -> bool {
    token.starts_with('/')
        || token == "~"
        || token.starts_with("~/")
        || token == "."
        || token == ".."
        || token.starts_with("./")
        || token.starts_with("../")
        || token.contains('/')
        || token.contains('\\')
}

fn validate_worker_paths(spec: &WorkerSpec) -> Result<(), RuntimeError> {
    if !spec.program.is_absolute() || has_parent_dir(&spec.program) {
        return Err(RuntimeError::denied(
            "worker program path must be absolute without parent traversal",
        ));
    }

    let roots = build_permitted_roots(&spec.budget.permitted_files)?;

    if let Some(dir) = &spec.working_dir {
        if !dir.is_absolute() {
            return Err(RuntimeError::usage(
                "worker working_dir must be an absolute path",
            ));
        }
        if has_parent_dir(dir) || !is_path_allowed(dir, None, &roots)? {
            return Err(RuntimeError::denied(
                "worker working_dir is outside verb-row permitted_files",
            ));
        }
    }

    let mut expect_file_arg = false;
    let mut expect_scalar_arg = false;
    let mut expect_json_arg = false;
    for token in &spec.argv {
        if expect_file_arg {
            expect_file_arg = false;
            if token.is_empty()
                || !is_path_allowed(Path::new(token), spec.working_dir.as_deref(), &roots)?
            {
                return Err(RuntimeError::denied(
                    "worker argv path is outside verb-row permitted_files",
                ));
            }
            continue;
        }
        if expect_scalar_arg {
            expect_scalar_arg = false;
            if looks_like_filesystem_path(token)
                && !is_path_allowed(Path::new(token), spec.working_dir.as_deref(), &roots)?
            {
                return Err(RuntimeError::denied(
                    "worker argv path is outside verb-row permitted_files",
                ));
            }
            continue;
        }
        if expect_json_arg {
            expect_json_arg = false;
            if serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(token).is_err() {
                return Err(RuntimeError::denied(
                    "worker argv selection is not one JSON object",
                ));
            }
            continue;
        }

        if is_file_flag(token) {
            expect_file_arg = true;
            continue;
        }
        if is_json_value_flag(token) {
            expect_json_arg = true;
            continue;
        }
        if is_scalar_value_flag(token) {
            expect_scalar_arg = true;
            continue;
        }

        if let Some((flag, val)) = token.split_once('=')
            && flag.starts_with('-')
        {
            if (is_file_flag(flag) || looks_like_filesystem_path(val))
                && !is_path_allowed(Path::new(val), spec.working_dir.as_deref(), &roots)?
            {
                return Err(RuntimeError::denied(
                    "worker argv flag path is outside verb-row permitted_files",
                ));
            }
            continue;
        }

        if looks_like_filesystem_path(token) {
            if !is_path_allowed(Path::new(token), spec.working_dir.as_deref(), &roots)? {
                return Err(RuntimeError::denied(
                    "worker argv path is outside verb-row permitted_files",
                ));
            }
            continue;
        }

        // Catch bare relative filenames passed to non-cooperating binaries like `/bin/cat secret.txt`.
        if !token.starts_with('-') && !token.is_empty() {
            if let Some(wd) = spec.working_dir.as_deref() {
                let joined = wd.join(token);
                if (joined.exists() || joined.symlink_metadata().is_ok())
                    && !is_path_allowed(&joined, Some(wd), &roots)?
                {
                    return Err(RuntimeError::denied(
                        "worker relative argv file is outside verb-row permitted_files",
                    ));
                }
            } else {
                let probe = Path::new(token);
                if probe.exists() || probe.symlink_metadata().is_ok() {
                    return Err(RuntimeError::denied(
                        "worker relative argv file is outside verb-row permitted_files",
                    ));
                }
            }
        }
    }

    if expect_file_arg {
        return Err(RuntimeError::usage(
            "worker file flag is missing its path argument",
        ));
    }
    if expect_json_arg {
        return Err(RuntimeError::usage(
            "worker selection flag is missing its JSON argument",
        ));
    }

    Ok(())
}

/// Worker region scoping argv, environment, permitted files, OS rlimits, deadline,
/// scoped reservation handle, and bounded exit capture (§35.4).
pub struct WorkerRegion {
    spec: WorkerSpec,
    seq: AtomicU64,
    reservations: SupervisionReservationRegistry,
}

impl WorkerRegion {
    /// Validate a [`WorkerSpec`] against its verb-row [`WorkerBudget`] and bind the region.
    pub fn new(spec: WorkerSpec) -> Result<Self, RuntimeError> {
        Self::with_reservations(spec, SupervisionReservationRegistry::new())
    }

    /// Validate a [`WorkerSpec`] and bind it to an explicit [`SupervisionReservationRegistry`]
    /// so callers/tests can observe live reservation state during execution.
    pub fn with_reservations(
        spec: WorkerSpec,
        reservations: SupervisionReservationRegistry,
    ) -> Result<Self, RuntimeError> {
        if spec.env.len() > spec.budget.max_env_vars {
            return Err(RuntimeError::usage(
                "worker environment exceeds verb-row max_env_vars budget",
            ));
        }
        for key in spec.env.keys() {
            if !spec.budget.allowed_env_keys.iter().any(|k| k == key) {
                return Err(RuntimeError::denied(
                    "worker environment contains key outside verb-row allowlist",
                ));
            }
        }
        validate_worker_paths(&spec)?;
        Ok(Self {
            spec,
            seq: AtomicU64::new(0),
            reservations,
        })
    }

    pub fn spec(&self) -> &WorkerSpec {
        &self.spec
    }

    pub fn reservations(&self) -> &SupervisionReservationRegistry {
        &self.reservations
    }

    fn next_seq(&self) -> u64 {
        self.seq.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Execute the supervised child process under an active `asupersync::Cx` and `ExecutionControl`.
    ///
    /// Guarantees (`G-RT-1`):
    /// - Optional worker missing before dispatch -> `FQUARRY-REF-531` (exit 4).
    /// - Required worker missing or spawn/I/O error before effect -> `FQUARRY-REF-532` (exit 5).
    /// - Effective deadline is `min(Duration::from_millis(budget.timeout_ms), control.timeout())`.
    /// - Continuously drains stdout/stderr nonblockingly during wait and fails closed on
    ///   over-budget output (`InterruptionTrigger::OutputBudgetExceeded`, never truncated).
    /// - Reaps the entire process group (`-pgid`) and confirms both `pid_gone` and `pgid_gone`
    ///   strictly BEFORE releasing the bound reservation (`reap_seq < reservation_release_seq`).
    pub fn run(&self, control: &ExecutionControl) -> Result<SupervisionOutcome, RuntimeError> {
        // Optional worker unavailable before dispatch -> FQUARRY-REF-531 (exit 4).
        if self.spec.budget.optional_worker && !self.spec.program.exists() {
            return Err(RuntimeError::worker_unavailable(
                "optional worker binary is unavailable before dispatch",
            ));
        }
        if !self.spec.program.exists() {
            return Err(RuntimeError::worker_io(
                "required worker binary is missing before dispatch",
            ));
        }
        // `prlimit` or `sh` is what the OS starts, so a file that nobody may execute would look like a worker that ran
        // and ended with 126.
        if !is_executable_file(&self.spec.program) {
            return Err(RuntimeError::worker_io(
                "worker spawn failed: its program is not an executable file",
            ));
        }

        let runtime = RuntimeBuilder::current_thread()
            .build()
            .map_err(|_| RuntimeError::worker_io("native runtime could not start"))?;

        runtime.block_on(async {
            let cx = Cx::current().ok_or_else(|| {
                RuntimeError::runtime_witness("native runtime Cx is unavailable for supervision")
            })?;
            self.run_with_cx(&cx, control).await
        })
    }

    async fn run_with_cx(
        &self,
        cx: &Cx,
        control: &ExecutionControl,
    ) -> Result<SupervisionOutcome, RuntimeError> {
        let mut reservation = self
            .reservations
            .acquire(&self.spec.budget.verb_id, &self.spec.occurrence);
        let reservation_id = reservation.id().to_owned();

        let mut events = Vec::with_capacity(10);
        events.push(SupervisionEvent::ReservationAcquired {
            seq: self.next_seq(),
            reservation_id: reservation_id.clone(),
        });

        let started = Instant::now();
        let budget_deadline = Duration::from_millis(self.spec.budget.timeout_ms);
        let deadline = budget_deadline.min(control.timeout());
        let effective_deadline_ms = u64::try_from(deadline.as_millis()).unwrap_or(u64::MAX);

        // Pre-spawn cancellation check.
        if control.is_cancelled() || cx.checkpoint().is_err() {
            reservation.release_pre_spawn();
            return Err(RuntimeError::worker_io(
                "worker cancelled before child spawn (proven pre-commit abort)",
            ));
        }

        let wanted = self.spec.budget.derive_os_rlimits(effective_deadline_ms);
        let rlimits = wanted.within_own_limits();
        let (mut cmd, confinement) = build_confined_command(&self.spec, rlimits);

        let mut child = match cmd.spawn() {
            Ok(child) => child,
            Err(err) => {
                reservation.release_pre_spawn();
                return Err(match err {
                    ProcessError::NotFound(_) if self.spec.budget.optional_worker => {
                        RuntimeError::worker_unavailable("optional worker not found at dispatch")
                    }
                    _ => RuntimeError::worker_io("worker spawn failed before publication"),
                });
            }
        };

        let pid = match child.id() {
            Some(pid) => pid,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(RuntimeError::runtime_witness(
                    "spawned child did not expose an OS pid",
                ));
            }
        };
        reservation.mark_child_spawned();

        #[cfg(unix)]
        let pgid = child.process_group_id().or_else(|| i32::try_from(pid).ok());
        #[cfg(not(unix))]
        let pgid: Option<i32> = None;

        #[cfg(unix)]
        let mut pgid_guard = ProcessGroupKillGuard::new(pgid);

        events.push(SupervisionEvent::ChildSpawned {
            seq: self.next_seq(),
            pid,
            pgid,
        });

        let mut stdout_drain =
            BoundedPipeDrain::new(child.stdout(), self.spec.budget.max_stdout_bytes);
        let mut stderr_drain =
            BoundedPipeDrain::new(child.stderr(), self.spec.budget.max_stderr_bytes);

        let mut trigger: Option<InterruptionTrigger> = None;
        let mut signal_sent: Option<i32> = None;

        let wait_status = loop {
            // Drain stdout and stderr nonblockingly while child runs to avoid pipe-buffer deadlock
            // and detect over-budget output immediately.
            let out_step = stdout_drain.drain_available().await;
            let err_step = stderr_drain.drain_available().await;
            if matches!(out_step, PipeDrainState::Overflow)
                || matches!(err_step, PipeDrainState::Overflow)
            {
                stdout_drain.drop_reader();
                stderr_drain.drop_reader();
                trigger = Some(InterruptionTrigger::OutputBudgetExceeded);
                events.push(SupervisionEvent::InterruptionTriggered {
                    seq: self.next_seq(),
                    trigger: InterruptionTrigger::OutputBudgetExceeded,
                    deadline_ms: effective_deadline_ms,
                });
                self.send_kill_signal(pid, pgid, &mut child, &mut signal_sent, &mut events);
                break child.wait().map_err(|_| {
                    RuntimeError::worker_io("failed waiting on output-overflow worker child")
                })?;
            }

            if let Some(status) = child
                .try_wait()
                .map_err(|_| RuntimeError::worker_io("failed polling worker exit status"))?
            {
                break status;
            }

            let cancelled = control.is_cancelled() || cx.checkpoint().is_err();
            let timed_out = started.elapsed() >= deadline;
            if cancelled || timed_out {
                let trig = if cancelled {
                    InterruptionTrigger::SupervisorCancelled
                } else {
                    InterruptionTrigger::HostDeadline
                };
                trigger = Some(trig);
                events.push(SupervisionEvent::InterruptionTriggered {
                    seq: self.next_seq(),
                    trigger: trig,
                    deadline_ms: effective_deadline_ms,
                });

                #[cfg(unix)]
                {
                    if let Some(g) = pgid
                        && matches!(send_pgid_signal(g, SIGTERM_NUM), Ok(true))
                    {
                        signal_sent = Some(SIGTERM_NUM);
                        events.push(SupervisionEvent::SignalSent {
                            seq: self.next_seq(),
                            pid,
                            signal: SIGTERM_NUM,
                        });
                    }
                    let grace_start = Instant::now();
                    let grace = Duration::from_millis(self.spec.budget.kill_grace_ms);
                    let mut exited = None;
                    while grace_start.elapsed() < grace {
                        let o = stdout_drain.drain_available().await;
                        let e = stderr_drain.drain_available().await;
                        if matches!(o, PipeDrainState::Overflow)
                            || matches!(e, PipeDrainState::Overflow)
                        {
                            stdout_drain.drop_reader();
                            stderr_drain.drop_reader();
                            break;
                        }
                        if let Ok(Some(st)) = child.try_wait() {
                            exited = Some(st);
                            break;
                        }
                        if !matches!(o, PipeDrainState::Progressed)
                            && !matches!(e, PipeDrainState::Progressed)
                        {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                    }
                    if let Some(st) = exited {
                        break st;
                    }
                    self.send_kill_signal(pid, pgid, &mut child, &mut signal_sent, &mut events);
                }
                #[cfg(not(unix))]
                {
                    self.send_kill_signal(pid, pgid, &mut child, &mut signal_sent, &mut events);
                }

                break child.wait().map_err(|_| {
                    RuntimeError::worker_io("failed waiting on terminated worker child")
                })?;
            }

            if !matches!(out_step, PipeDrainState::Progressed)
                && !matches!(err_step, PipeDrainState::Progressed)
            {
                std::thread::sleep(Duration::from_millis(5));
            }
        };

        let wait_exit_code = wait_status.code();
        let wait_signal = wait_status.signal();
        events.push(SupervisionEvent::WaitStatusCaptured {
            seq: self.next_seq(),
            pid,
            exit_code: wait_exit_code,
            signal: wait_signal,
        });

        // Reap any surviving process-group members (e.g. a SIGTERM-ignoring grandchild after
        // leader exited early or after leader exited during SIGTERM grace). Sending SIGKILL
        // to `-pgid` closes descendants' inherited pipe write FDs without discarding bytes
        // already buffered by the leader.
        #[cfg(unix)]
        if let Some(g) = pgid {
            let (already_gone, _) = probe_pgid_absent(g);
            if !already_gone && matches!(send_pgid_signal(g, SIGKILL_NUM), Ok(true)) {
                signal_sent = Some(SIGKILL_NUM);
                events.push(SupervisionEvent::SignalSent {
                    seq: self.next_seq(),
                    pid,
                    signal: SIGKILL_NUM,
                });
            }
        }

        // G-RT-1: independently observe that BOTH leader PID and the entire process group
        // `-pgid` have been reaped strictly BEFORE releasing the reservation.
        let mut pid_gone = false;
        let mut pgid_gone = false;
        let mut observer_method = String::from("unobserved");
        for attempt in 0..100 {
            let (p_gone, g_gone, method) = observe_process_group_reaped(pid, pgid);
            pid_gone = p_gone;
            pgid_gone = g_gone;
            observer_method = method;
            if pid_gone && pgid_gone {
                break;
            }
            #[cfg(unix)]
            if attempt == 20
                && !pgid_gone
                && let Some(g) = pgid
                && matches!(send_pgid_signal(g, SIGKILL_NUM), Ok(true))
            {
                signal_sent = Some(SIGKILL_NUM);
                events.push(SupervisionEvent::SignalSent {
                    seq: self.next_seq(),
                    pid,
                    signal: SIGKILL_NUM,
                });
            }
            std::thread::sleep(Duration::from_millis(5));
        }

        // Bounded post-exit drain of remaining kernel-buffered stdout/stderr with a hard
        // wall-clock deadline so even an escaped pipe writer can never hang supervision.
        if !matches!(trigger, Some(InterruptionTrigger::OutputBudgetExceeded)) {
            let drain_deadline = Duration::from_millis(POST_EXIT_DRAIN_DEADLINE_MS);
            let drain_start = Instant::now();
            while (stdout_drain.is_open() || stderr_drain.is_open())
                && drain_start.elapsed() < drain_deadline
            {
                let out_step = stdout_drain.drain_available().await;
                let err_step = stderr_drain.drain_available().await;
                if matches!(out_step, PipeDrainState::Overflow)
                    || matches!(err_step, PipeDrainState::Overflow)
                {
                    stdout_drain.drop_reader();
                    stderr_drain.drop_reader();
                    if trigger.is_none() {
                        trigger = Some(InterruptionTrigger::OutputBudgetExceeded);
                        events.push(SupervisionEvent::InterruptionTriggered {
                            seq: self.next_seq(),
                            trigger: InterruptionTrigger::OutputBudgetExceeded,
                            deadline_ms: effective_deadline_ms,
                        });
                    }
                    break;
                }
                if !stdout_drain.is_open() && !stderr_drain.is_open() {
                    break;
                }
                if !matches!(out_step, PipeDrainState::Progressed)
                    && !matches!(err_step, PipeDrainState::Progressed)
                {
                    std::thread::sleep(Duration::from_millis(2));
                }
            }
        }
        stdout_drain.drop_reader();
        stderr_drain.drop_reader();
        let stdout = stdout_drain.into_bytes();
        let stderr = stderr_drain.into_bytes();

        let reap_seq = self.next_seq();
        events.push(SupervisionEvent::ReapObserved {
            seq: reap_seq,
            pid,
            pgid,
            pid_gone,
            pgid_gone,
            observer_method: observer_method.clone(),
        });

        // Release the scoped reservation ONLY when ConfirmedReapProof proves both leader
        // and process group are gone (`G-RT-1`).
        let release_seq =
            if let Some(proof) = ConfirmedReapProof::from_observation(pid_gone, pgid_gone) {
                #[cfg(unix)]
                pgid_guard.disarm();
                let released_id = reservation.release_after_reap(proof);
                let rel_seq = self.next_seq();
                events.push(SupervisionEvent::ReservationReleased {
                    seq: rel_seq,
                    reservation_id: released_id,
                });
                rel_seq
            } else {
                // Do NOT release reservation on unconfirmed reap; witness verification below
                // fails closed with FQUARRY-REF-530 (exit 8).
                0
            };

        let witness = ProcessWitness {
            schema: ProcessWitness::SCHEMA.into(),
            target_triple: current_target_triple().into(),
            verb_id: self.spec.budget.verb_id.clone(),
            occurrence_id: self.spec.occurrence.as_str().into(),
            reservation_id,
            pid,
            pgid,
            deadline_ms: effective_deadline_ms,
            signal_sent,
            wait_exit_code,
            wait_signal,
            reap_observed: pid_gone && pgid_gone,
            pgid_gone,
            reap_seq,
            reservation_release_seq: release_seq,
            observer_method,
            confinement,
            events,
        };

        verify_supervision_witness(&witness, Some(pid), None, None)?;

        if let Some(trig) = trigger {
            return Ok(SupervisionOutcome::Interrupted {
                trigger: trig,
                stdout,
                stderr,
                witness,
            });
        }

        match (wait_exit_code, wait_signal) {
            (Some(0), None) => Ok(SupervisionOutcome::Completed {
                exit_code: 0,
                stdout,
                stderr,
                witness,
            }),
            (None, Some(_)) => Ok(SupervisionOutcome::Interrupted {
                trigger: InterruptionTrigger::WorkerResourceLimitOrSignal,
                stdout,
                stderr,
                witness,
            }),
            _ => Ok(SupervisionOutcome::Interrupted {
                trigger: InterruptionTrigger::WorkerNonZeroExit,
                stdout,
                stderr,
                witness,
            }),
        }
    }

    fn send_kill_signal(
        &self,
        pid: u32,
        pgid: Option<i32>,
        child: &mut asupersync::process::Child,
        signal_sent: &mut Option<i32>,
        events: &mut Vec<SupervisionEvent>,
    ) {
        #[cfg(unix)]
        {
            let _ = child;
            if let Some(g) = pgid
                && matches!(send_pgid_signal(g, SIGKILL_NUM), Ok(true))
            {
                *signal_sent = Some(SIGKILL_NUM);
                events.push(SupervisionEvent::SignalSent {
                    seq: self.next_seq(),
                    pid,
                    signal: SIGKILL_NUM,
                });
            }
        }
        #[cfg(not(unix))]
        {
            let _ = pgid;
            if child.kill().is_ok() {
                *signal_sent = Some(9);
                events.push(SupervisionEvent::SignalSent {
                    seq: self.next_seq(),
                    pid,
                    signal: 9,
                });
            }
        }
    }
}

fn is_executable_file(program: &Path) -> bool {
    let Ok(metadata) = program.metadata() else {
        return false;
    };
    #[cfg(unix)]
    let executable = std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o111 != 0;
    #[cfg(not(unix))]
    let executable = true;
    metadata.is_file() && executable
}

fn build_confined_command(
    spec: &WorkerSpec,
    rlimits: WorkerRlimits,
) -> (Command, ConfinementPosture) {
    #[cfg(unix)]
    let (mut cmd, confinement) = {
        if Path::new("/usr/bin/prlimit").exists() {
            let mut c = Command::new("/usr/bin/prlimit");
            c.arg(format!(
                "--cpu={}:{}",
                rlimits.cpu_seconds, rlimits.cpu_seconds
            ));
            c.arg(format!(
                "--fsize={}:{}",
                rlimits.max_file_size_bytes, rlimits.max_file_size_bytes
            ));
            c.arg("--");
            c.arg(&spec.program);
            c.args(&spec.argv);
            (
                c,
                ConfinementPosture::m0_enforced("linux_prlimit_cpu_fsize", Some(rlimits)),
            )
        } else {
            let fsize_blocks = rlimits.max_file_size_bytes.div_ceil(512).max(1);
            let mut c = Command::new("/bin/sh");
            c.args([
                "-c",
                "ulimit -H -S -t \"$1\" && ulimit -H -S -f \"$2\" && shift 2 && exec /usr/bin/env -u SHLVL -u PWD -u _ \"$@\"",
                "_",
                &rlimits.cpu_seconds.to_string(),
                &fsize_blocks.to_string(),
            ]);
            c.arg(&spec.program);
            c.args(&spec.argv);
            (
                c,
                ConfinementPosture::m0_enforced("posix_ulimit_cpu_fsize", Some(rlimits)),
            )
        }
    };

    #[cfg(not(unix))]
    let (mut cmd, confinement) = {
        let mut c = Command::new(&spec.program);
        c.args(&spec.argv);
        (c, ConfinementPosture::m0_enforced("none_non_unix", None))
    };

    cmd.env_clear()
        .stdin(Stdio::Null)
        .stdout(Stdio::Pipe)
        .stderr(Stdio::Pipe)
        .kill_on_drop(true);

    #[cfg(unix)]
    {
        cmd.process_group_mode(ProcessGroupMode::NewProcessGroup)
            .signal_target(ProcessSignalTarget::ProcessGroup);
    }

    if let Some(dir) = &spec.working_dir {
        cmd.current_dir(dir);
    }

    for (k, v) in &spec.env {
        cmd.env(k, v);
    }
    let permitted_joined = spec
        .budget
        .permitted_files
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    cmd.env(ENV_PERMITTED_FILES, permitted_joined);
    cmd.env(ENV_OCCURRENCE_ID, spec.occurrence.as_str());
    cmd.env(ENV_VERB_ID, &spec.budget.verb_id);

    (cmd, confinement)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PipeDrainState {
    Pending,
    Progressed,
    Eof,
    Overflow,
}

struct BoundedPipeDrain<R> {
    reader: Option<R>,
    buf: Vec<u8>,
    limit: usize,
}

impl<R: AsyncRead + Unpin> BoundedPipeDrain<R> {
    fn new(reader: Option<R>, limit: usize) -> Self {
        Self {
            reader,
            buf: Vec::new(),
            limit,
        }
    }

    fn is_open(&self) -> bool {
        self.reader.is_some()
    }

    fn drop_reader(&mut self) {
        self.reader = None;
    }

    fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    async fn drain_available(&mut self) -> PipeDrainState {
        if self.reader.is_none() {
            return PipeDrainState::Eof;
        }
        poll_fn(|task_cx| {
            let mut progressed = false;
            loop {
                let Some(reader) = self.reader.as_mut() else {
                    return Poll::Ready(PipeDrainState::Eof);
                };
                if self.buf.len() < self.limit {
                    let remaining = self.limit - self.buf.len();
                    let mut scratch = [0u8; 8192];
                    let to_read = remaining.min(scratch.len());
                    let mut read_buf = ReadBuf::new(&mut scratch[..to_read]);
                    match Pin::new(reader).poll_read(task_cx, &mut read_buf) {
                        Poll::Ready(Ok(())) => {
                            let filled = read_buf.filled();
                            if filled.is_empty() {
                                self.reader = None;
                                return Poll::Ready(if progressed {
                                    PipeDrainState::Progressed
                                } else {
                                    PipeDrainState::Eof
                                });
                            }
                            self.buf.extend_from_slice(filled);
                            progressed = true;
                        }
                        Poll::Pending => {
                            return Poll::Ready(if progressed {
                                PipeDrainState::Progressed
                            } else {
                                PipeDrainState::Pending
                            });
                        }
                        Poll::Ready(Err(err)) if err.kind() == io::ErrorKind::WouldBlock => {
                            return Poll::Ready(if progressed {
                                PipeDrainState::Progressed
                            } else {
                                PipeDrainState::Pending
                            });
                        }
                        Poll::Ready(Err(_)) => {
                            self.reader = None;
                            return Poll::Ready(PipeDrainState::Eof);
                        }
                    }
                } else {
                    // At exact budget ceiling: probe 1 extra byte to distinguish exact-fit EOF
                    // from an output-budget overflow (fail closed, never silent truncation).
                    let mut probe = [0u8; 1];
                    let mut read_buf = ReadBuf::new(&mut probe);
                    match Pin::new(reader).poll_read(task_cx, &mut read_buf) {
                        Poll::Ready(Ok(())) => {
                            if read_buf.filled().is_empty() {
                                self.reader = None;
                                return Poll::Ready(if progressed {
                                    PipeDrainState::Progressed
                                } else {
                                    PipeDrainState::Eof
                                });
                            }
                            self.reader = None;
                            return Poll::Ready(PipeDrainState::Overflow);
                        }
                        Poll::Pending => {
                            return Poll::Ready(if progressed {
                                PipeDrainState::Progressed
                            } else {
                                PipeDrainState::Pending
                            });
                        }
                        Poll::Ready(Err(err)) if err.kind() == io::ErrorKind::WouldBlock => {
                            return Poll::Ready(if progressed {
                                PipeDrainState::Progressed
                            } else {
                                PipeDrainState::Pending
                            });
                        }
                        Poll::Ready(Err(_)) => {
                            self.reader = None;
                            return Poll::Ready(PipeDrainState::Eof);
                        }
                    }
                }
            }
        })
        .await
    }
}

/// Result of running supervised intake through a real OS worker before the ledger
/// publication fence.
#[derive(Clone, Debug)]
pub struct SupervisedIntakeResult {
    pub output: Option<RuntimeOutput>,
    pub witness: Option<ProcessWitness>,
    pub disposition: InterruptionDisposition,
    /// Original pending occurrence ID when `FQUARRY-REF-310` (`PostCommitUnknown`) is returned,
    /// resolved from `cell/RECOVERY` rather than an incoming fresh occurrence ID (§33.5, §35.6).
    pub pending_occurrence: Option<OccurrenceId>,
    pub agg_time_at_head: String,
    pub evidence_cut_at_head: String,
    pub head_before: Option<Value>,
    pub head_after: Option<Value>,
}

/// Execute intake with a supervised worker region bound to the verb row's budgets.
///
/// - If `withhold_ack` is `true`, simulates post-publication witness withholding after
///   the ledger commits, returning `PostCommitUnknown` (`FQUARRY-REF-310`, exit 9, ONLY
///   next action `fquarry action status --occurrence <original id>`) while preserving
///   exact resolution on the original occurrence and holding fresh occurrences for the
///   same intent.
/// - If the worker times out, is cancelled, exceeds its output/resource budget, or fails
///   I/O before entering the publication barrier, terminates and reaps the child and its
///   entire process group before releasing its reservation, proves durable absence on the
///   ledger, preserves `AggTime` and `evidence_cut` (`INV-CORE-3`), and returns
///   `ProvenPreCommitAbort` (`FQUARRY-REF-532`, exit 5).
pub fn execute_supervised_intake(
    root: &Path,
    request: &IntakeRequest,
    spec: WorkerSpec,
    control: ExecutionControl,
    withhold_ack: bool,
) -> Result<SupervisedIntakeResult, RuntimeError> {
    // Capture pre-execution head / AggTime / cut (or detect already-pending Unknown recovery).
    let before_status = match intake::status(root, &request.identity.occurrence) {
        Ok(st) => st,
        Err(err) if err.code() == "FQUARRY-REF-310" => {
            // Cell has a pending RECOVERY marker (Unknown state): hold any fresh occurrence
            // in recovery and direct callers to the ORIGINAL pending occurrence ID (§33.5, G-RT-1).
            let pending_occ = intake::pending_recovery_occurrence(root)
                .unwrap_or_else(|| request.identity.occurrence.clone());
            let disp = classify_interruption(
                &JournalPublicationState::AfterPossiblePublication {
                    witness_present: false,
                    committed: false,
                },
                &pending_occ,
            );
            return Ok(SupervisedIntakeResult {
                output: None,
                witness: None,
                disposition: disp,
                pending_occurrence: Some(pending_occ),
                agg_time_at_head: request.at.to_string(),
                evidence_cut_at_head: "unknown-pending-recovery".into(),
                head_before: None,
                head_after: None,
            });
        }
        Err(err) => return Err(err),
    };

    let head_before = before_status.data.get("head").cloned();
    let agg_before = before_status
        .data
        .get("at")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let cut_before = before_status
        .data
        .get("evidence_cut")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();

    // Run the supervised worker BEFORE any ledger publication barrier.
    let region = WorkerRegion::new(spec)?;
    let worker_outcome = match region.run(&control) {
        Ok(outcome) => outcome,
        Err(err) if err.code() == "FQUARRY-REF-531" => {
            let disp = classify_interruption(
                &JournalPublicationState::OptionalWorkerUnavailableBeforeDispatch,
                &request.identity.occurrence,
            );
            return Ok(SupervisedIntakeResult {
                output: None,
                witness: None,
                disposition: disp,
                pending_occurrence: None,
                agg_time_at_head: agg_before,
                evidence_cut_at_head: cut_before,
                head_before: head_before.clone(),
                head_after: head_before,
            });
        }
        Err(err) if err.code() == "FQUARRY-REF-532" => {
            let after_status = intake::status(root, &request.identity.occurrence)?;
            let durable_absent = after_status.data.get("status").and_then(Value::as_str)
                == Some("AbsentAtHead")
                && after_status.data.get("head") == head_before.as_ref();
            let disp = classify_interruption(
                &JournalPublicationState::BeforePublicationBarrier {
                    durable_absence_proved: durable_absent,
                },
                &request.identity.occurrence,
            );
            return Ok(SupervisedIntakeResult {
                output: None,
                witness: None,
                disposition: disp,
                pending_occurrence: None,
                agg_time_at_head: after_status
                    .data
                    .get("at")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                evidence_cut_at_head: after_status
                    .data
                    .get("evidence_cut")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                head_before,
                head_after: after_status.data.get("head").cloned(),
            });
        }
        Err(err) => return Err(err),
    };

    match worker_outcome {
        SupervisionOutcome::Interrupted { witness, .. } => {
            // Interruption occurred before publication barrier; verify durable absence on ledger.
            let after_status = intake::status(root, &request.identity.occurrence)?;
            let durable_absent = after_status.data.get("status").and_then(Value::as_str)
                == Some("AbsentAtHead")
                && after_status.data.get("head") == head_before.as_ref();
            let pub_state = JournalPublicationState::BeforePublicationBarrier {
                durable_absence_proved: durable_absent,
            };
            let disp = classify_interruption(&pub_state, &request.identity.occurrence);
            verify_supervision_witness(&witness, Some(witness.pid), Some(&pub_state), Some(&disp))?;
            let agg_after = after_status
                .data
                .get("at")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let cut_after = after_status
                .data
                .get("evidence_cut")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            // INV-CORE-3 assertion: host timeout cannot change AggTime or evidence cut.
            if agg_after != agg_before || cut_after != cut_before {
                return Err(RuntimeError::runtime_witness(
                    "INV-CORE-3 violation: host timeout altered AggTime or evidence cut",
                ));
            }
            Ok(SupervisedIntakeResult {
                output: None,
                witness: Some(witness),
                disposition: disp,
                pending_occurrence: None,
                agg_time_at_head: agg_after,
                evidence_cut_at_head: cut_after,
                head_before,
                head_after: after_status.data.get("head").cloned(),
            })
        }
        SupervisionOutcome::Completed { witness, .. } => {
            // Worker completed cleanly; now enter the ledger publication path.
            let mut committed = if withhold_ack {
                match intake::execute_and_deliver_with_control(root, request, control, |_| {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::BrokenPipe,
                        "post-publication acknowledgement withheld",
                    ))
                }) {
                    Ok(out) => out,
                    Err(err) if err.code() == "FQUARRY-REF-310" => {
                        let pending_occ = intake::pending_recovery_occurrence(root)
                            .unwrap_or_else(|| request.identity.occurrence.clone());
                        let pub_state = JournalPublicationState::AfterPossiblePublication {
                            witness_present: false,
                            committed: false,
                        };
                        let disp = classify_interruption(&pub_state, &pending_occ);
                        verify_supervision_witness(
                            &witness,
                            Some(witness.pid),
                            Some(&pub_state),
                            Some(&disp),
                        )?;
                        return Ok(SupervisedIntakeResult {
                            output: None,
                            witness: Some(witness),
                            disposition: disp,
                            pending_occurrence: Some(pending_occ),
                            agg_time_at_head: agg_before,
                            evidence_cut_at_head: cut_before,
                            head_before,
                            head_after: None,
                        });
                    }
                    Err(err) => return Err(err),
                }
            } else {
                intake::execute_with_control(root, request, control)?
            };

            let pub_state = JournalPublicationState::AfterPossiblePublication {
                witness_present: true,
                committed: committed.committed,
            };
            let disp = classify_interruption(&pub_state, &request.identity.occurrence);
            verify_supervision_witness(&witness, Some(witness.pid), Some(&pub_state), Some(&disp))?;

            let head_after = committed.data.get("head").cloned();
            let agg_after = committed
                .data
                .get("at")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let cut_after = committed
                .data
                .get("evidence_cut")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            committed.data["process_witness"] = json!({
                "pid": witness.pid,
                "pgid": witness.pgid,
                "reservation_id": witness.reservation_id,
                "target_triple": witness.target_triple,
                "deadline_ms": witness.deadline_ms,
                "reap_observed": witness.reap_observed,
                "pgid_gone": witness.pgid_gone,
                "reap_seq": witness.reap_seq,
                "reservation_release_seq": witness.reservation_release_seq,
                "confinement": witness.confinement,
                "witness_digest": witness.digest()?,
            });

            Ok(SupervisedIntakeResult {
                output: Some(committed),
                witness: Some(witness),
                disposition: disp,
                pending_occurrence: None,
                agg_time_at_head: agg_after,
                evidence_cut_at_head: cut_after,
                head_before,
                head_after,
            })
        }
    }
}
