//! Deterministic publication-barrier fault injection matrix for GATE-LEDGER-03 M0
//! (BD-058, WP-03, plan §13.4 & §13.7).
//!
//! M0 honesty rule ("Qualify loss classes only on corresponding evidence", §13.7):
//! - M0 witnesses `ProcessCrash`, `NoSpace`, and `IoError` on the foundation fixture's
//!   named local file backend.
//! - `KernelCrash`, `PowerLoss`, and `DiskLoss` stay explicitly `UnwitnessedAtM0` until
//!   BD-059 supplies independent M1 OS/device profile witnesses.

use std::collections::BTreeSet;
use std::error::Error as StdError;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::cell::{Cell, CellError, FQUARRY_REF_310, RecoverySelection};
use crate::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use crate::journal::{JournalContext, JournalLimits};
use crate::{CasError, FQUARRY_REF_232, FQUARRY_REF_233, FQUARRY_REF_235};

/// Verbatim §13.4 `StorageFailure` taxonomy (single workspace owner; reused by BD-059).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StorageFailure {
    ProcessCrash,
    KernelCrash,
    PowerLoss,
    NoSpace,
    IoError,
    Corruption,
    DiskLoss,
}

/// M0-scoped durability disposition for a [`StorageFailure`] class (§13.4, §13.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum M0DurabilityDisposition {
    /// Restores last acknowledged head or fully validated descendant; exit 9 while ambiguous.
    WitnessedRecoverableOrUnknown,
    /// Pre-replacement refuses with `FQUARRY-REF-235` (exit 5) preserving old head;
    /// post-replacement suspends writer and returns exit 9 (`FQUARRY-REF-310`) until reconciled.
    WitnessedPreExit5OrPostSuspendExit9,
    /// Quarantines the lane and fails verification with `FQUARRY-REF-232` (exit 8).
    QuarantineLaneExit8,
    /// Not qualified by M0 foundation tests (deferred to BD-059 M1 profiles).
    UnwitnessedAtM0,
}

impl StorageFailure {
    /// Map a [`StorageFailure`] to its honest M0 durability disposition.
    pub const fn m0_disposition(self) -> M0DurabilityDisposition {
        match self {
            Self::ProcessCrash => M0DurabilityDisposition::WitnessedRecoverableOrUnknown,
            Self::NoSpace | Self::IoError => {
                M0DurabilityDisposition::WitnessedPreExit5OrPostSuspendExit9
            }
            Self::Corruption => M0DurabilityDisposition::QuarantineLaneExit8,
            Self::KernelCrash | Self::PowerLoss | Self::DiskLoss => {
                M0DurabilityDisposition::UnwitnessedAtM0
            }
        }
    }

    pub const fn witnessed_at_m0(self) -> bool {
        !matches!(
            self.m0_disposition(),
            M0DurabilityDisposition::UnwitnessedAtM0
        )
    }
}

/// Named write, flush, link, rename, unlink and sync boundaries of BD-008's local file publication path, in the order in
/// which a commit passes them. A fault at a boundary happens in place of that operation, so a crash after an operation
/// is the crash at the next boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PublicationBoundary {
    BodyWrite,
    BodySync,
    BodyInstall,
    BodyDirSync,
    FrameWrite,
    FrameSync,
    FrameInstall,
    FrameDirSync,
    RecoveryMarkerWrite,
    RecoveryMarkerSync,
    RecoveryMarkerInstall,
    RecoveryMarkerDirSync,
    HeadTempWrite,
    HeadTempSync,
    HeadAtomicRename,
    FinalDirSync,
    RecoveryMarkerCleanup,
    RecoveryMarkerCleanupSync,
}

/// Write, sync, link and directory sync: how a publication installs a new file.
pub(crate) type InstallBoundaries = [PublicationBoundary; 4];

impl PublicationBoundary {
    pub(crate) const BODY: InstallBoundaries = [
        Self::BodyWrite,
        Self::BodySync,
        Self::BodyInstall,
        Self::BodyDirSync,
    ];
    pub(crate) const FRAME: InstallBoundaries = [
        Self::FrameWrite,
        Self::FrameSync,
        Self::FrameInstall,
        Self::FrameDirSync,
    ];
    pub(crate) const RECOVERY_MARKER: InstallBoundaries = [
        Self::RecoveryMarkerWrite,
        Self::RecoveryMarkerSync,
        Self::RecoveryMarkerInstall,
        Self::RecoveryMarkerDirSync,
    ];

    pub const fn side(self) -> BarrierSide {
        match self {
            Self::BodyWrite
            | Self::BodySync
            | Self::BodyInstall
            | Self::BodyDirSync
            | Self::FrameWrite
            | Self::FrameSync
            | Self::FrameInstall
            | Self::FrameDirSync
            | Self::RecoveryMarkerWrite
            | Self::RecoveryMarkerSync
            | Self::RecoveryMarkerInstall
            | Self::RecoveryMarkerDirSync
            | Self::HeadTempWrite
            | Self::HeadTempSync => BarrierSide::BeforeReplacement,
            Self::HeadAtomicRename | Self::FinalDirSync => {
                BarrierSide::BetweenReplacementAndFinalDurability
            }
            Self::RecoveryMarkerCleanup | Self::RecoveryMarkerCleanupSync => BarrierSide::AfterAck,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BarrierSide {
    BeforeReplacement,
    BetweenReplacementAndFinalDurability,
    AfterAck,
}

/// Real fault-injection hook threaded through `LocalFs`/`CasStore`, `JournalStore::prepare`,
/// and `CellWriter::commit_inner` at every [`PublicationBoundary`] seam.
///
/// Tracks actual trigger counts, fired boundaries, and truncated/torn bytes written so
/// [`FaultCaseOutcome::fault_fired_at_boundary`] is never fabricated.
#[derive(Debug)]
pub struct BoundaryFaultHook {
    target: Option<PublicationBoundary>,
    failure: StorageFailure,
    halt: Option<fn() -> !>,
    fired_count: AtomicU64,
    truncated_bytes_written: AtomicU64,
    fired_boundaries: Mutex<Vec<PublicationBoundary>>,
    passed: Mutex<Vec<PublicationBoundary>>,
}

impl BoundaryFaultHook {
    /// Return `failure` at `target`. A `ProcessCrash` is only simulated: the error returns through a live process.
    pub fn new(target: PublicationBoundary, failure: StorageFailure) -> Self {
        Self {
            target: Some(target),
            failure,
            halt: None,
            fired_count: AtomicU64::new(0),
            truncated_bytes_written: AtomicU64::new(0),
            fired_boundaries: Mutex::new(Vec::new()),
            passed: Mutex::new(Vec::new()),
        }
    }

    /// Call `halt` at `target`, for a process that is to be killed there.
    pub fn halting_at(target: PublicationBoundary, halt: fn() -> !) -> Self {
        Self {
            halt: Some(halt),
            ..Self::new(target, StorageFailure::ProcessCrash)
        }
    }

    /// No fault. The hook only records the boundaries that a publication passes.
    pub fn recording() -> Self {
        Self {
            target: None,
            ..Self::new(PublicationBoundary::BodyWrite, StorageFailure::IoError)
        }
    }

    /// The boundaries that the publication reached, in order.
    pub fn passed(&self) -> Vec<PublicationBoundary> {
        self.passed
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// Record that the publication reached `boundary`, and whether the fault is to happen here.
    fn fires_at(&self, boundary: PublicationBoundary) -> bool {
        if let Ok(mut guard) = self.passed.lock() {
            guard.push(boundary);
        }
        self.target == Some(boundary)
    }

    pub const fn target(&self) -> Option<PublicationBoundary> {
        self.target
    }

    pub const fn failure(&self) -> StorageFailure {
        self.failure
    }

    pub fn trigger_count(&self) -> u64 {
        self.fired_count.load(Ordering::SeqCst)
    }

    pub fn truncated_bytes_written(&self) -> u64 {
        self.truncated_bytes_written.load(Ordering::SeqCst)
    }

    pub fn fired_at(&self, boundary: PublicationBoundary) -> bool {
        self.fired_boundaries
            .lock()
            .map(|guard| guard.contains(&boundary))
            .unwrap_or(false)
    }

    pub(crate) const fn simulates_process_crash(&self) -> bool {
        matches!(self.failure, StorageFailure::ProcessCrash)
    }

    fn record_and_build_error(
        &self,
        boundary: PublicationBoundary,
        operation: &'static str,
    ) -> CasError {
        self.fired_count.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut guard) = self.fired_boundaries.lock() {
            guard.push(boundary);
        }
        if let Some(halt) = self.halt {
            halt();
        }
        let source = match self.failure {
            StorageFailure::NoSpace => io::Error::new(
                io::ErrorKind::StorageFull,
                format!("No space left on device (ENOSPC) at {boundary:?}"),
            ),
            StorageFailure::IoError => {
                io::Error::other(format!("I/O error on flush/sync/write at {boundary:?}"))
            }
            StorageFailure::ProcessCrash => io::Error::new(
                io::ErrorKind::Interrupted,
                format!("simulated abrupt process crash at {boundary:?}"),
            ),
            other => io::Error::other(format!("injected {other:?} at {boundary:?}")),
        };
        CasError::Io { operation, source }
    }

    pub(crate) fn inject_error(
        &self,
        boundary: PublicationBoundary,
        operation: &'static str,
    ) -> Option<CasError> {
        if !self.fires_at(boundary) {
            return None;
        }
        Some(self.record_and_build_error(boundary, operation))
    }

    /// Write either the full staged bytes (when this boundary is not targeted) or a real
    /// truncated/torn prefix followed by the injected storage error when targeted.
    pub(crate) fn write_staged_bytes(
        &self,
        boundary: PublicationBoundary,
        file: &mut File,
        bytes: &[u8],
        operation: &'static str,
    ) -> Result<(), CasError> {
        if !self.fires_at(boundary) {
            return file
                .write_all(bytes)
                .map_err(|source| CasError::Io { operation, source });
        }
        // Perform a genuine torn/truncated prefix write onto the staged file before failing.
        let cut = if bytes.len() >= 2 { bytes.len() / 2 } else { 0 };
        if cut > 0 {
            file.write_all(&bytes[..cut])
                .map_err(|source| CasError::Io { operation, source })?;
            file.flush()
                .map_err(|source| CasError::Io { operation, source })?;
        }
        self.truncated_bytes_written
            .fetch_add(cut as u64, Ordering::SeqCst);
        Err(self.record_and_build_error(boundary, operation))
    }
}

/// One scheduled case in the independently registered GATE-LEDGER-03 M0 fault schedule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaultScheduleCase {
    pub case_id: String,
    pub control: String,
    pub boundary: PublicationBoundary,
    pub side: BarrierSide,
    pub failure: StorageFailure,
}

/// Independently registered fault schedule (never generated by the candidate under test).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependentFaultSchedule {
    pub schema: String,
    pub schedule_id: String,
    pub cases: Vec<FaultScheduleCase>,
}

impl IndependentFaultSchedule {
    pub const SCHEMA: &'static str = "fquarry.ledger_fault_schedule.v1";

    pub fn digest(&self) -> Result<WireDigest, FaultError> {
        let bytes = to_jcs_bytes(self, DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096))
            .map_err(|e| FaultError::integrity(e.message))?;
        Ok(
            WireDigest::parse_hex(blake3::hash(&bytes).to_hex().as_str())
                .expect("BLAKE3 emits canonical digest"),
        )
    }

    /// Check matrix completeness (Control F6): every scheduled case must appear in `executed_ids`.
    /// Any missing case fails with `FQUARRY-REF-233` (exit 8, ADR-VERIFY-05).
    pub fn check_completeness(&self, executed_ids: &BTreeSet<String>) -> Result<(), FaultError> {
        let mut missing = Vec::new();
        for c in &self.cases {
            if !executed_ids.contains(&c.case_id) {
                missing.push(c.case_id.as_str());
            }
        }
        if !missing.is_empty() {
            return Err(FaultError {
                code: FQUARRY_REF_233,
                exit_code: 8,
                message: format!(
                    "fault matrix incomplete (F6): missing scheduled cases: {}",
                    missing.join(", ")
                ),
            });
        }
        Ok(())
    }
}

/// Observed outcome of executing one fault-injected increment (`0 -> 1`) case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaultCaseOutcome {
    pub case_id: String,
    pub boundary: PublicationBoundary,
    pub side: BarrierSide,
    pub failure: StorageFailure,
    pub fault_fired_at_boundary: bool,
    pub hook_trigger_count: u64,
    pub truncated_bytes_written: u64,
    pub head_before: Option<WireDigest>,
    pub value_before: u64,
    pub immediate_exit_code: u8,
    pub immediate_refusal_code: Option<String>,
    pub writer_suspended_while_ambiguous: bool,
    pub live_writer_suspended: bool,
    pub cleanup_pending: bool,
    pub head_after_recovery: Option<WireDigest>,
    pub value_after_recovery: u64,
    pub recovery_selection: Option<String>,
    pub acknowledged: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaultError {
    pub code: &'static str,
    pub exit_code: u8,
    pub message: String,
}

impl FaultError {
    pub fn integrity(msg: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_232,
            exit_code: 8,
            message: msg.into(),
        }
    }
}

impl fmt::Display for FaultError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.message
        )
    }
}

impl std::error::Error for FaultError {}

/// Helper context for the synthetic `0 -> 1` increment fixture on a real BD-008 [`Cell`].
pub fn increment_fixture_context() -> JournalContext {
    JournalContext::new(
        "synthetic-ledger-company",
        SimRunId::new("bd058-run").expect("valid run"),
        SimWorldId::new("bd058-world").expect("valid world"),
        EvidenceCutId::new("cut.bd058.m0").expect("valid cut"),
    )
    .expect("valid context")
}

/// Build an exact synthetic increment `EffectRequest` (`0 -> 1`, or index `n`).
pub fn increment_request(idx: u64) -> EffectRequest {
    let id = EffectIdentity {
        occurrence: OccurrenceId::new(&format!("inc-occ-{idx}")).expect("occ"),
        effect: DomainEffectKey::new(&format!("counter-inc-{idx}")).expect("effect"),
        transition: EffectTransitionKey::new(&format!("inc-{idx}")).expect("transition"),
        phase: EffectPhase::Settled,
        predecessor: None,
    };
    let body = format!("{{\"delta\":1,\"step\":{idx}}}");
    EffectRequest::new(id, body.as_bytes(), DecodeBudget::new(65536, 65536, 8, 64))
        .expect("valid request")
}

/// Count committed increment effects present at the verified journal head.
pub fn committed_increment_value(cell: &Cell) -> Result<u64, CellError> {
    let journal = cell.read()?;
    let count = journal
        .entries()
        .iter()
        .filter(|e| !e.is_alias() && e.result().disposition == FrameDisposition::Committed)
        .count() as u64;
    Ok(count)
}

fn error_chain_has_io_kind(error: &(dyn StdError + 'static), kind: io::ErrorKind) -> bool {
    let mut current: Option<&(dyn StdError + 'static)> = Some(error);
    while let Some(err) = current {
        if let Some(io_err) = err.downcast_ref::<io::Error>()
            && io_err.kind() == kind
        {
            return true;
        }
        current = err.source();
    }
    false
}

/// Execute one scheduled fault case on a fresh real BD-008 [`Cell`] directory (`0 -> 1` increment),
/// injecting the real fault at `case.boundary` through `CasStore`, `JournalStore::prepare`, and
/// `CellWriter::commit_inner`.
pub fn run_fault_case_on_cell(
    cell_dir: &Path,
    case: &FaultScheduleCase,
) -> Result<FaultCaseOutcome, FaultError> {
    let hook = BoundaryFaultHook::new(case.boundary, case.failure);
    run_fault_case_with_hook(cell_dir, case, &hook)
}

/// Execute one scheduled fault case with an explicitly supplied [`BoundaryFaultHook`], failing
/// closed if the hook fails to trigger at `case.boundary`.
pub fn run_fault_case_with_hook(
    cell_dir: &Path,
    case: &FaultScheduleCase,
    hook: &BoundaryFaultHook,
) -> Result<FaultCaseOutcome, FaultError> {
    if case.boundary.side() != case.side {
        return Err(FaultError::integrity(format!(
            "schedule mismatch: boundary {:?} belongs to {:?}, not {:?}",
            case.boundary,
            case.boundary.side(),
            case.side
        )));
    }
    if !case.failure.witnessed_at_m0() {
        return Err(FaultError {
            code: FQUARRY_REF_235,
            exit_code: 5,
            message: format!(
                "loss class {:?} is UnwitnessedAtM0 (deferred to BD-059 M1 profiles)",
                case.failure
            ),
        });
    }

    let ctx = increment_fixture_context();
    let cell = Cell::open(cell_dir, ctx.clone(), JournalLimits::default())
        .map_err(|e| FaultError::integrity(e.to_string()))?;
    let req = increment_request(1);
    let head_before_tip = cell
        .read()
        .map_err(|e| FaultError::integrity(e.to_string()))?
        .tip()
        .cloned();
    let head_before = head_before_tip.as_ref().map(|t| t.digest().clone());
    let value_before =
        committed_increment_value(&cell).map_err(|e| FaultError::integrity(e.to_string()))?;

    // Corruption lane quarantine control across HEAD, frame object, body object, and RECOVERY.
    if case.failure == StorageFailure::Corruption {
        let mut writer = cell
            .claim_writer()
            .map_err(|e| FaultError::integrity(e.to_string()))?;
        let committed = writer
            .commit(head_before_tip.as_ref(), &req, |_, _| {
                Ok(FrameDisposition::Committed)
            })
            .map_err(|e| FaultError::integrity(e.to_string()))?;
        drop(writer);

        let journal = cell
            .read()
            .map_err(|e| FaultError::integrity(e.to_string()))?;
        let tip_entry = journal
            .entries()
            .last()
            .ok_or_else(|| FaultError::integrity("committed cell unexpectedly empty"))?;
        let body_digest = tip_entry.frame().body.as_str().to_owned();
        let frame_digest = committed.tip.digest().as_str().to_owned();

        let (mutated_bytes, recovery_corrupted) = match case.boundary {
            PublicationBoundary::BodyWrite
            | PublicationBoundary::BodySync
            | PublicationBoundary::BodyInstall
            | PublicationBoundary::BodyDirSync => {
                let target = cell_dir.join("objects").join(&body_digest);
                let mut bytes =
                    fs::read(&target).map_err(|e| FaultError::integrity(e.to_string()))?;
                let cut = bytes.len() / 2;
                bytes.truncate(cut);
                fs::write(&target, &bytes).map_err(|e| FaultError::integrity(e.to_string()))?;
                (cut.max(1) as u64, false)
            }
            PublicationBoundary::FrameWrite
            | PublicationBoundary::FrameSync
            | PublicationBoundary::FrameInstall
            | PublicationBoundary::FrameDirSync => {
                let target = cell_dir.join("objects").join(&frame_digest);
                let mut bytes =
                    fs::read(&target).map_err(|e| FaultError::integrity(e.to_string()))?;
                let cut = bytes.len() / 2;
                bytes.truncate(cut);
                fs::write(&target, &bytes).map_err(|e| FaultError::integrity(e.to_string()))?;
                (cut.max(1) as u64, false)
            }
            PublicationBoundary::RecoveryMarkerWrite
            | PublicationBoundary::RecoveryMarkerSync
            | PublicationBoundary::RecoveryMarkerInstall
            | PublicationBoundary::RecoveryMarkerDirSync
            | PublicationBoundary::RecoveryMarkerCleanup
            | PublicationBoundary::RecoveryMarkerCleanupSync => {
                let torn = b"{\"schema\":\"fquarry.cell-recovery.v1\"";
                fs::write(cell_dir.join("RECOVERY"), torn)
                    .map_err(|e| FaultError::integrity(e.to_string()))?;
                (torn.len() as u64, true)
            }
            PublicationBoundary::HeadTempWrite
            | PublicationBoundary::HeadTempSync
            | PublicationBoundary::HeadAtomicRename
            | PublicationBoundary::FinalDirSync => {
                let head_path = cell_dir.join("HEAD");
                let mut bytes =
                    fs::read(&head_path).map_err(|e| FaultError::integrity(e.to_string()))?;
                if let Some(last) = bytes.last_mut() {
                    *last ^= 0xFF;
                }
                fs::write(&head_path, &bytes).map_err(|e| FaultError::integrity(e.to_string()))?;
                (1u64, false)
            }
        };

        let read_err = if recovery_corrupted {
            // Corrupt RECOVERY must block normal opens (exit 9) AND quarantine recovery (REF-232, exit 8).
            let open_err = Cell::open_existing(cell_dir, ctx.clone(), JournalLimits::default())
                .err()
                .ok_or_else(|| {
                    FaultError::integrity("corrupted RECOVERY unexpectedly allowed open_existing")
                })?;
            if open_err.exit_code() != 9 {
                return Err(FaultError::integrity(format!(
                    "expected exit 9 on pending corrupted RECOVERY open, got {}",
                    open_err.exit_code()
                )));
            }
            Cell::open_for_recovery(cell_dir, ctx.clone(), JournalLimits::default())
                .and_then(|c| c.recover().map(|_| ()))
                .err()
                .ok_or_else(|| {
                    FaultError::integrity("corrupted RECOVERY must fail recovery with REF-232")
                })?
        } else {
            Cell::open_existing(cell_dir, ctx.clone(), JournalLimits::default())
                .and_then(|reopened| reopened.read().map(|_| ()))
                .err()
                .ok_or_else(|| {
                    FaultError::integrity("corrupted cell must quarantine lane with REF-232")
                })?
        };
        let writer_blocked = Cell::open(cell_dir, ctx, JournalLimits::default())
            .and_then(|reopened| reopened.claim_writer().map(|_| ()))
            .is_err();

        return Ok(FaultCaseOutcome {
            case_id: case.case_id.clone(),
            boundary: case.boundary,
            side: case.side,
            failure: case.failure,
            fault_fired_at_boundary: mutated_bytes > 0,
            hook_trigger_count: u64::from(mutated_bytes > 0),
            truncated_bytes_written: mutated_bytes,
            head_before,
            value_before,
            immediate_exit_code: read_err.exit_code(),
            immediate_refusal_code: Some(read_err.code().to_owned()),
            writer_suspended_while_ambiguous: writer_blocked,
            live_writer_suspended: writer_blocked,
            cleanup_pending: false,
            head_after_recovery: None,
            value_after_recovery: 0,
            recovery_selection: Some("Quarantined".into()),
            acknowledged: false,
        });
    }

    let mut writer = cell
        .claim_writer()
        .map_err(|e| FaultError::integrity(e.to_string()))?;
    let commit_res = writer.commit_with_fault_hook(
        head_before_tip.as_ref(),
        &req,
        |_, _| Ok(FrameDisposition::Committed),
        hook,
    );

    let hook_trigger_count = hook.trigger_count();
    let truncated_bytes_written = hook.truncated_bytes_written();
    let fault_fired_at_boundary = hook.fired_at(case.boundary) && hook_trigger_count == 1;
    if !fault_fired_at_boundary {
        return Err(FaultError::integrity(format!(
            "fault hook did not fire at scheduled boundary {:?} (trigger_count={hook_trigger_count})",
            case.boundary
        )));
    }

    let live_writer_suspended = if writer.is_suspended() {
        let retry_err = writer
            .commit(head_before_tip.as_ref(), &req, |_, _| {
                Ok(FrameDisposition::Committed)
            })
            .err()
            .ok_or_else(|| {
                FaultError::integrity("suspended live CellWriter unexpectedly allowed commit")
            })?;
        retry_err.code() == FQUARRY_REF_310 && retry_err.exit_code() == 9
    } else {
        false
    };
    drop(writer);

    match case.side {
        BarrierSide::BeforeReplacement => {
            let err = commit_res.err().ok_or_else(|| {
                FaultError::integrity("pre-replacement fault hook did not abort commit")
            })?;
            if case.failure == StorageFailure::NoSpace
                && !error_chain_has_io_kind(&err, io::ErrorKind::StorageFull)
            {
                return Err(FaultError::integrity(
                    "ENOSPC fault did not propagate StorageFull I/O error",
                ));
            }

            let recovery_present = cell_dir.join("RECOVERY").exists();
            let (recovery_selection, writer_suspended_while_ambiguous) = if recovery_present {
                // HeadTempWrite/HeadTempSync occur after RECOVERY is installed on disk:
                // verify live writer suspended, normal open refuses exit 9, and recovery
                // resolves strictly to OldHead.
                let open_err = Cell::open_existing(cell_dir, ctx.clone(), JournalLimits::default())
                    .err()
                    .ok_or_else(|| {
                        FaultError::integrity(
                            "pending RECOVERY after HeadTemp failure must refuse open_existing",
                        )
                    })?;
                if open_err.exit_code() != 9 || !live_writer_suspended {
                    return Err(FaultError::integrity(
                        "HeadTemp failure with pending RECOVERY did not enforce exit 9 suspension",
                    ));
                }
                let rec_cell =
                    Cell::open_for_recovery(cell_dir, ctx.clone(), JournalLimits::default())
                        .map_err(|e| FaultError::integrity(e.to_string()))?;
                let recovered = rec_cell
                    .recover_occurrence_guarded(&req.identity().occurrence, |_| Ok(()))
                    .map_err(|e| FaultError::integrity(e.to_string()))?;
                let sel = match recovered.selection {
                    RecoverySelection::OldHead => "OldHead",
                    RecoverySelection::CandidateHead => "CandidateHead",
                    RecoverySelection::NoPending => "NoPending",
                };
                (sel, true)
            } else {
                ("OldHeadUnchanged", live_writer_suspended)
            };

            let reopened = Cell::open_existing(cell_dir, ctx, JournalLimits::default())
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            let head_after = reopened
                .read()
                .map_err(|e| FaultError::integrity(e.to_string()))?
                .tip()
                .map(|t| t.digest().clone());
            let val_after = committed_increment_value(&reopened)
                .map_err(|e| FaultError::integrity(e.to_string()))?;

            let (imm_code, imm_exit) = match case.failure {
                StorageFailure::ProcessCrash => (None, 0),
                StorageFailure::NoSpace | StorageFailure::IoError => {
                    (Some(err.code().to_owned()), err.exit_code())
                }
                _ => unreachable!(),
            };
            Ok(FaultCaseOutcome {
                case_id: case.case_id.clone(),
                boundary: case.boundary,
                side: case.side,
                failure: case.failure,
                fault_fired_at_boundary,
                hook_trigger_count,
                truncated_bytes_written,
                head_before,
                value_before,
                immediate_exit_code: imm_exit,
                immediate_refusal_code: imm_code,
                writer_suspended_while_ambiguous,
                live_writer_suspended,
                cleanup_pending: false,
                head_after_recovery: head_after,
                value_after_recovery: val_after,
                recovery_selection: Some(recovery_selection.into()),
                acknowledged: false,
            })
        }
        BarrierSide::BetweenReplacementAndFinalDurability => {
            let err = commit_res.err().ok_or_else(|| {
                FaultError::integrity(
                    "BetweenReplacementAndFinalDurability fault hook did not return unknown outcome",
                )
            })?;
            if err.code() != FQUARRY_REF_310 || err.exit_code() != 9 {
                return Err(FaultError::integrity(format!(
                    "expected FQUARRY-REF-310 exit 9 at {:?}, got {} (exit {})",
                    case.boundary,
                    err.code(),
                    err.exit_code()
                )));
            }
            if case.failure == StorageFailure::NoSpace
                && !error_chain_has_io_kind(&err, io::ErrorKind::StorageFull)
            {
                return Err(FaultError::integrity(
                    "F5 ENOSPC did not propagate StorageFull through unknown outcome source",
                ));
            }

            let open_existing_err =
                Cell::open_existing(cell_dir, ctx.clone(), JournalLimits::default())
                    .err()
                    .ok_or_else(|| {
                        FaultError::integrity(
                            "open_existing with pending RECOVERY must refuse with exit 9",
                        )
                    })?;
            let reopened = Cell::open(cell_dir, ctx.clone(), JournalLimits::default())
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            let read_err = reopened.read().err().ok_or_else(|| {
                FaultError::integrity("possibly published head must refuse reads with exit 9")
            })?;
            let writer_err = reopened.claim_writer().err().ok_or_else(|| {
                FaultError::integrity(
                    "writer claim must remain suspended until exact occurrence reconciliation",
                )
            })?;
            let suspended = live_writer_suspended
                && open_existing_err.exit_code() == 9
                && read_err.exit_code() == 9
                && writer_err.exit_code() == 9;

            // Reconcile on the original occurrence!
            let rec_cell = Cell::open_for_recovery(cell_dir, ctx.clone(), JournalLimits::default())
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            let recovered = rec_cell
                .recover_occurrence_guarded(&req.identity().occurrence, |_| Ok(()))
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            let sel = match recovered.selection {
                RecoverySelection::OldHead => "OldHead",
                RecoverySelection::CandidateHead => "CandidateHead",
                RecoverySelection::NoPending => "NoPending",
            };
            let after_cell = Cell::open_existing(cell_dir, ctx, JournalLimits::default())
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            let head_after = after_cell
                .read()
                .map_err(|e| FaultError::integrity(e.to_string()))?
                .tip()
                .map(|t| t.digest().clone());
            let val_after = committed_increment_value(&after_cell)
                .map_err(|e| FaultError::integrity(e.to_string()))?;

            Ok(FaultCaseOutcome {
                case_id: case.case_id.clone(),
                boundary: case.boundary,
                side: case.side,
                failure: case.failure,
                fault_fired_at_boundary,
                hook_trigger_count,
                truncated_bytes_written,
                head_before,
                value_before,
                immediate_exit_code: err.exit_code(),
                immediate_refusal_code: Some(err.code().to_owned()),
                writer_suspended_while_ambiguous: suspended,
                live_writer_suspended,
                cleanup_pending: false,
                head_after_recovery: head_after,
                value_after_recovery: val_after,
                recovery_selection: Some(sel.into()),
                acknowledged: false,
            })
        }
        BarrierSide::AfterAck => {
            // F3: commit succeeds and acknowledges durability even when marker cleanup fails,
            // surfacing cleanup_pending == true; post-ACK recovery cleans up the marker and
            // preserves value_before + 1.
            let committed = commit_res.map_err(|e| FaultError::integrity(e.to_string()))?;
            if !committed.cleanup_pending {
                return Err(FaultError::integrity(
                    "RecoveryMarkerCleanup fault fired without setting cleanup_pending",
                ));
            }
            if cell_dir.join("RECOVERY").exists() {
                let rec_cell =
                    Cell::open_for_recovery(cell_dir, ctx.clone(), JournalLimits::default())
                        .map_err(|e| FaultError::integrity(e.to_string()))?;
                let recovered = rec_cell
                    .recover_occurrence_guarded(&req.identity().occurrence, |_| Ok(()))
                    .map_err(|e| FaultError::integrity(e.to_string()))?;
                if recovered.selection != RecoverySelection::CandidateHead {
                    return Err(FaultError::integrity(
                        "post-ACK recovery did not select the acknowledged CandidateHead",
                    ));
                }
            }
            let reopened = Cell::open_existing(cell_dir, ctx, JournalLimits::default())
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            let head_after = reopened
                .read()
                .map_err(|e| FaultError::integrity(e.to_string()))?
                .tip()
                .map(|t| t.digest().clone());
            let val_after = committed_increment_value(&reopened)
                .map_err(|e| FaultError::integrity(e.to_string()))?;
            Ok(FaultCaseOutcome {
                case_id: case.case_id.clone(),
                boundary: case.boundary,
                side: case.side,
                failure: case.failure,
                fault_fired_at_boundary,
                hook_trigger_count,
                truncated_bytes_written,
                head_before,
                value_before,
                immediate_exit_code: 0,
                immediate_refusal_code: None,
                writer_suspended_while_ambiguous: false,
                live_writer_suspended,
                cleanup_pending: committed.cleanup_pending,
                head_after_recovery: head_after,
                value_after_recovery: val_after,
                recovery_selection: Some(format!("{:?}", committed.kind)),
                acknowledged: true,
            })
        }
    }
}
