//! Subprocess supervision, verb-row worker budgets, deadline/cancellation handling,
//! interruption classification, and independent reap witnesses (BD-011, plan §35.4–§35.7).
//!
//! Rules enforced:
//! - Sole process spawning path uses the already-pinned `asupersync::process::Command`
//!   (`slim-runtime-profile` + `process`; zero additional process crates, G-SUB-1).
//! - `WorkerRegion` binds argv, cleared+allowlisted environment, permitted files,
//!   host deadline, and bounded exit capture from the verb row's budgets (§34.4, §35.4).
//! - `G-RT-1` (§35.5): observe child termination and independent OS reap strictly BEFORE
//!   releasing any reservation (`reap_seq < reservation_release_seq`).
//! - `INV-CORE-3` (§9.5): a host timeout never changes `AggTime` or moves an observation
//!   into an earlier evidence cut.
//! - Interruption classification (§12.4, §33.5, §35.6):
//!   - Optional worker unavailable before dispatch -> `FQUARRY-REF-531` (exit 4),
//!     next action `fquarry robot-docs tour`.
//!   - Spawn/I/O failure, deadline, or cancellation proven before any publication barrier
//!     with durable absence proved -> `FQUARRY-REF-532` (exit 5), next action
//!     `fquarry doctor --json`; fresh preparation on a current cut is allowed.
//!   - Interruption after possible publication with witness missing -> `Unknown` preserved,
//!     `FQUARRY-REF-310` (exit 9), ONLY next action
//!     `fquarry action status --occurrence <original id>`; fresh occurrence for the same
//!     intent is held in recovery with zero duplicate effects.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
#[cfg(all(unix, not(target_os = "linux")))]
use std::process as std_probe;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use asupersync::Cx;
use asupersync::io::{AsyncRead, AsyncReadExt};
use asupersync::process::{Command, ProcessError, ProcessGroupMode, ProcessSignalTarget, Stdio};
use asupersync::runtime::RuntimeBuilder;
use fquarry_core::ids::OccurrenceId;
use fquarry_core::kernelctl::ComputeBudget;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::intake::{
    self, ExecutionControl, IntakeRequest, RuntimeError, RuntimeOutput,
};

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
            if !path.is_absolute() {
                return Err(RuntimeError::usage(
                    "permitted_files entries must be absolute paths",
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
    WorkerSpawnOrIoFailure,
    WorkerNonZeroExit,
}

/// Sequence-numbered lifecycle event recorded by [`WorkerRegion`] (G-RT-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", deny_unknown_fields)]
pub enum SupervisionEvent {
    ReservationAcquired {
        seq: u64,
    },
    ChildSpawned {
        seq: u64,
        pid: u32,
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
        pid_gone: bool,
        observer_method: String,
    },
    ReservationReleased {
        seq: u64,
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
    pub pid: u32,
    pub deadline_ms: u64,
    pub signal_sent: Option<i32>,
    pub wait_exit_code: Option<i32>,
    pub wait_signal: Option<i32>,
    pub reap_observed: bool,
    pub reap_seq: u64,
    pub reservation_release_seq: u64,
    pub observer_method: String,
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
    if let Some(expected_pid) = expected_spawned_pid
        && witness.pid != expected_pid
    {
        return Err(RuntimeError::runtime_witness(
            "forged process witness: pid does not match spawned child",
        ));
    }
    if !witness.reap_observed {
        return Err(RuntimeError::runtime_witness(
            "G-RT-1 violation: child reap was not independently observed",
        ));
    }
    if witness.reap_seq == 0 || witness.reservation_release_seq <= witness.reap_seq {
        return Err(RuntimeError::runtime_witness(
            "G-RT-1 violation: reservation released before child reap was observed",
        ));
    }

    // Verify strictly monotonic sequence numbers and strict causal ordering:
    // acquire < spawn < wait < reap < release (G-RT-1).
    let mut prev_seq = 0u64;
    let mut saw_acquired: Option<u64> = None;
    let mut saw_spawned: Option<(u64, u32)> = None;
    let mut saw_wait: Option<u64> = None;
    let mut saw_reap: Option<u64> = None;
    let mut saw_released: Option<u64> = None;
    for ev in &witness.events {
        let seq = match ev {
            SupervisionEvent::ReservationAcquired { seq } => {
                saw_acquired = Some(*seq);
                *seq
            }
            SupervisionEvent::ChildSpawned { seq, pid } => {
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
                ..
            } => {
                if *pid != witness.pid || !*pid_gone {
                    return Err(RuntimeError::runtime_witness(
                        "forged or incomplete ReapObserved event",
                    ));
                }
                saw_reap = Some(*seq);
                *seq
            }
            SupervisionEvent::ReservationReleased { seq } => {
                saw_released = Some(*seq);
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
        (Some(acq), Some((sp, pid)), Some(w), Some(r), Some(rel))
            if pid == witness.pid
                && r == witness.reap_seq
                && rel == witness.reservation_release_seq
                && acq < sp
                && sp < w
                && w < r
                && r < rel => {}
        _ => {
            return Err(RuntimeError::runtime_witness(
                "G-RT-1 violation: witness lifecycle does not prove acquire < spawn < wait < reap < release",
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
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    || e.raw_os_error() == Some(3) =>
            {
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

/// Worker region scoping argv, environment, permitted files, deadline, and exit capture (§35.4).
pub struct WorkerRegion {
    spec: WorkerSpec,
    seq: AtomicU64,
}

impl WorkerRegion {
    /// Validate a [`WorkerSpec`] against its verb-row [`WorkerBudget`] and bind the region.
    pub fn new(spec: WorkerSpec) -> Result<Self, RuntimeError> {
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
        if let Some(dir) = &spec.working_dir
            && !dir.is_absolute()
        {
            return Err(RuntimeError::usage(
                "worker working_dir must be an absolute path",
            ));
        }
        Ok(Self {
            spec,
            seq: AtomicU64::new(0),
        })
    }

    pub fn spec(&self) -> &WorkerSpec {
        &self.spec
    }

    fn next_seq(&self) -> u64 {
        self.seq.fetch_add(1, Ordering::SeqCst) + 1
    }

    /// Execute the supervised child process under an active `asupersync::Cx` and `ExecutionControl`.
    ///
    /// Guarantees (`G-RT-1`):
    /// - Optional worker missing before dispatch -> `FQUARRY-REF-531` (exit 4).
    /// - Required worker missing or spawn/I/O error before effect -> `FQUARRY-REF-532` (exit 5).
    /// - On host deadline or `control.cancel()`: sends termination signal (`SIGTERM` then
    ///   `SIGKILL` after grace on Unix), calls blocking `wait()` to capture exit status and
    ///   reap the child, independently verifies PID absence via [`observe_pid_reaped`], and
    ///   ONLY THEN records `ReservationReleased` (`reap_seq < reservation_release_seq`).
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
        let mut events = Vec::with_capacity(8);
        events.push(SupervisionEvent::ReservationAcquired {
            seq: self.next_seq(),
        });

        let mut cmd = Command::new(&self.spec.program);
        cmd.args(&self.spec.argv)
            .env_clear()
            .stdin(Stdio::Null)
            .stdout(Stdio::Pipe)
            .stderr(Stdio::Pipe)
            .kill_on_drop(true);

        #[cfg(unix)]
        {
            cmd.process_group_mode(ProcessGroupMode::NewProcessGroup)
                .signal_target(ProcessSignalTarget::ProcessGroup);
        }

        if let Some(dir) = &self.spec.working_dir {
            cmd.current_dir(dir);
        }

        for (k, v) in &self.spec.env {
            cmd.env(k, v);
        }
        let permitted_joined = self
            .spec
            .budget
            .permitted_files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        cmd.env(ENV_PERMITTED_FILES, permitted_joined);
        cmd.env(ENV_OCCURRENCE_ID, self.spec.occurrence.as_str());
        cmd.env(ENV_VERB_ID, &self.spec.budget.verb_id);

        let started = Instant::now();
        let deadline = Duration::from_millis(self.spec.budget.timeout_ms);

        // Pre-spawn cancellation check.
        if control.is_cancelled() || cx.checkpoint().is_err() {
            return Err(RuntimeError::worker_io(
                "worker cancelled before child spawn (proven pre-commit abort)",
            ));
        }

        let mut child = cmd.spawn().map_err(|err| match err {
            ProcessError::NotFound(_) if self.spec.budget.optional_worker => {
                RuntimeError::worker_unavailable("optional worker not found at dispatch")
            }
            _ => RuntimeError::worker_io("worker spawn failed before publication"),
        })?;

        let pid = child.id().ok_or_else(|| {
            let _ = child.kill();
            let _ = child.wait();
            RuntimeError::runtime_witness("spawned child did not expose an OS pid")
        })?;
        events.push(SupervisionEvent::ChildSpawned {
            seq: self.next_seq(),
            pid,
        });

        let stdout_pipe = child.stdout();
        let stderr_pipe = child.stderr();

        let mut trigger: Option<InterruptionTrigger> = None;
        let mut signal_sent: Option<i32> = None;
        let wait_status = loop {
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
                    deadline_ms: self.spec.budget.timeout_ms,
                });

                #[cfg(unix)]
                {
                    let _ = child.signal(SIGTERM_NUM);
                    signal_sent = Some(SIGTERM_NUM);
                    events.push(SupervisionEvent::SignalSent {
                        seq: self.next_seq(),
                        pid,
                        signal: SIGTERM_NUM,
                    });
                    let grace_start = Instant::now();
                    let grace = Duration::from_millis(self.spec.budget.kill_grace_ms);
                    let mut exited = None;
                    while grace_start.elapsed() < grace {
                        if let Ok(Some(st)) = child.try_wait() {
                            exited = Some(st);
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    if let Some(st) = exited {
                        break st;
                    }
                    let _ = child.kill();
                    signal_sent = Some(SIGKILL_NUM);
                    events.push(SupervisionEvent::SignalSent {
                        seq: self.next_seq(),
                        pid,
                        signal: SIGKILL_NUM,
                    });
                }
                #[cfg(not(unix))]
                {
                    let _ = child.kill();
                    signal_sent = Some(9);
                    events.push(SupervisionEvent::SignalSent {
                        seq: self.next_seq(),
                        pid,
                        signal: 9,
                    });
                }

                break child.wait().map_err(|_| {
                    RuntimeError::worker_io("failed waiting on terminated worker child")
                })?;
            }
            std::thread::sleep(Duration::from_millis(5));
        };

        let wait_exit_code = wait_status.code();
        let wait_signal = wait_status.signal();
        events.push(SupervisionEvent::WaitStatusCaptured {
            seq: self.next_seq(),
            pid,
            exit_code: wait_exit_code,
            signal: wait_signal,
        });

        // Bounded drain of stdout/stderr after child exit (pipes EOF promptly).
        let stdout =
            read_bounded_pipe(stdout_pipe, self.spec.budget.max_stdout_bytes).await;
        let stderr =
            read_bounded_pipe(stderr_pipe, self.spec.budget.max_stderr_bytes).await;

        // G-RT-1: independently observe that the OS PID is reaped (no live proc / no zombie)
        // strictly BEFORE releasing the reservation.
        let mut pid_gone = false;
        let mut observer_method = "unobserved";
        for _ in 0..40 {
            let (gone, method) = observe_pid_reaped(pid);
            observer_method = method;
            if gone {
                pid_gone = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let reap_seq = self.next_seq();
        events.push(SupervisionEvent::ReapObserved {
            seq: reap_seq,
            pid,
            pid_gone,
            observer_method: observer_method.into(),
        });

        // Only AFTER reap is observed do we release the reservation.
        let release_seq = self.next_seq();
        events.push(SupervisionEvent::ReservationReleased { seq: release_seq });

        let witness = ProcessWitness {
            schema: ProcessWitness::SCHEMA.into(),
            target_triple: current_target_triple().into(),
            verb_id: self.spec.budget.verb_id.clone(),
            occurrence_id: self.spec.occurrence.as_str().into(),
            pid,
            deadline_ms: self.spec.budget.timeout_ms,
            signal_sent,
            wait_exit_code,
            wait_signal,
            reap_observed: pid_gone,
            reap_seq,
            reservation_release_seq: release_seq,
            observer_method: observer_method.into(),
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

        match wait_exit_code {
            Some(0) => Ok(SupervisionOutcome::Completed {
                exit_code: 0,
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
}

async fn read_bounded_pipe<R: AsyncRead + Unpin>(
    reader: Option<R>,
    limit: usize,
) -> Vec<u8> {
    let Some(reader) = reader else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut limited = reader.take(limit as u64);
    let _ = limited.read_to_end(&mut out).await;
    out
}

/// Result of running supervised intake through a real OS worker before the ledger
/// publication fence.
#[derive(Clone, Debug)]
pub struct SupervisedIntakeResult {
    pub output: Option<RuntimeOutput>,
    pub witness: Option<ProcessWitness>,
    pub disposition: InterruptionDisposition,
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
/// - If the worker times out, is cancelled, or fails I/O before entering the publication
///   barrier, terminates and reaps the child before releasing its reservation, proves
///   durable absence on the ledger, preserves `AggTime` and `evidence_cut` (`INV-CORE-3`),
///   and returns `ProvenPreCommitAbort` (`FQUARRY-REF-532`, exit 5).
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
            // in recovery and never emit a second effect (§33.5, G-RT-1).
            let disp = classify_interruption(
                &JournalPublicationState::AfterPossiblePublication {
                    witness_present: false,
                    committed: false,
                },
                &request.identity.occurrence,
            );
            return Ok(SupervisedIntakeResult {
                output: None,
                witness: None,
                disposition: disp,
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
                agg_time_at_head: agg_after,
                evidence_cut_at_head: cut_after,
                head_before,
                head_after: after_status.data.get("head").cloned(),
            })
        }
        SupervisionOutcome::Completed { witness, .. } => {
            // Worker completed cleanly; now enter the ledger publication path.
            let mut committed = if withhold_ack {
                match intake::execute_and_deliver(root, request, |_| {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::BrokenPipe,
                        "post-publication acknowledgement withheld",
                    ))
                }) {
                    Ok(out) => out,
                    Err(err) if err.code() == "FQUARRY-REF-310" => {
                        let pub_state = JournalPublicationState::AfterPossiblePublication {
                            witness_present: false,
                            committed: false,
                        };
                        let disp = classify_interruption(&pub_state, &request.identity.occurrence);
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
                "target_triple": witness.target_triple,
                "deadline_ms": witness.deadline_ms,
                "reap_observed": witness.reap_observed,
                "reap_seq": witness.reap_seq,
                "reservation_release_seq": witness.reservation_release_seq,
                "witness_digest": witness.digest()?,
            });

            Ok(SupervisedIntakeResult {
                output: Some(committed),
                witness: Some(witness),
                disposition: disp,
                agg_time_at_head: agg_after,
                evidence_cut_at_head: cut_after,
                head_before,
                head_after,
            })
        }
    }
}
