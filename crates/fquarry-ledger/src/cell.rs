//! Fenced local active-cell publication and explicit recovery (BD-008).
//!
//! This is a local filesystem candidate using file and directory sync_all, not a
//! qualified StorageDurabilityProfile. Receipt access and business admission
//! remain caller-owned. No real-world actuator or FA posting is available here.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

#[cfg(unix)]
type CellLockKey = (u64, u64);
#[cfg(not(unix))]
type CellLockKey = PathBuf;

thread_local! {
    /// Tracks permanent cell lock inodes currently held by this thread so
    /// re-entrant lock acquisition inside an admission or recovery callback
    /// fails closed (`FQUARRY-REF-235`, exit 5) instead of self-deadlocking.
    static HELD_CELL_LOCKS: RefCell<BTreeSet<CellLockKey>> = const { RefCell::new(BTreeSet::new()) };
}

use fquarry_core::contract::authority::AuthorityError;
use fquarry_core::contract::obligation::ObligationError;
use fquarry_core::ids::{EvidenceCutId, OccurrenceId, WorldRef};
use fquarry_core::refusal::RefusalCode;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::ExpectedParent;
use fquarry_wire::{WireDigest, WireError};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::CasError;
use crate::backend::lock_exclusive;
use crate::effect::{
    EffectError, EffectPreflight, EffectRequest, FrameDisposition, StoredDisposition,
};
use crate::fault::{BoundaryFaultHook, InstallBoundaries, PublicationBoundary};
use crate::journal::{
    AppendKind, JournalContext, JournalError, JournalLimits, JournalStore, JournalTip,
    VerifiedJournal,
};
use crate::read_cut::{CutSelector, HeadObservations, ReadCutRequest, ReadSnapshot};
use crate::replay::budget::ReplayBudget;

pub const FQUARRY_REF_310: &str = RefusalCode::Ref310.as_str();
pub const FQUARRY_REF_532: &str = RefusalCode::Ref532.as_str();
const CONTEXT_SCHEMA: &str = "fquarry.cell-context.v1";
const HEAD_SCHEMA: &str = "fquarry.cell-head.v1";
const FENCE_SCHEMA: &str = "fquarry.cell-fence.v1";
const FENCE_RECOVERY_SCHEMA: &str = "fquarry.cell-fence-recovery.v1";
const RECOVERY_SCHEMA: &str = "fquarry.cell-recovery.v1";
const CONTROL_BUDGET: DecodeBudget = DecodeBudget::new(65_536, 65_536, 8, 64);
static STAGE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContextDisk {
    schema: String,
    cell: String,
    world: WorldRef,
    cut: EvidenceCutId,
}

impl ContextDisk {
    fn for_context(context: &JournalContext) -> Result<Self, CasError> {
        let WorldRef::Sim(run, world) = context.world() else {
            return Err(CasError::InvalidConfiguration(
                "active cells require a Sim context",
            ));
        };
        let size = [
            context.cell(),
            context.cut().as_str(),
            run.as_str(),
            world.as_str(),
        ]
        .into_iter()
        .try_fold(0_usize, |sum, value| sum.checked_add(value.len()))
        .ok_or(CasError::BudgetExceeded("cell context byte count overflow"))?;
        if size > CONTROL_BUDGET.max_decoded_bytes {
            return Err(CasError::BudgetExceeded(
                "cell context exceeds control budget",
            ));
        }
        Ok(Self {
            schema: CONTEXT_SCHEMA.into(),
            cell: context.cell().into(),
            world: context.world().clone(),
            cut: context.cut().clone(),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TipDisk {
    digest: WireDigest,
    sequence: ExactU128,
}

impl TipDisk {
    fn from_tip(tip: &JournalTip) -> Self {
        Self {
            digest: tip.digest().clone(),
            sequence: ExactU128(u128::from(tip.sequence())),
        }
    }

    fn to_tip(&self) -> Result<JournalTip, CasError> {
        let sequence = u64::try_from(self.sequence.value())
            .map_err(|_| CasError::Integrity("cell tip sequence exceeds u64"))?;
        Ok(JournalTip::new(self.digest.clone(), sequence))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HeadDisk {
    schema: String,
    tip: Option<TipDisk>,
}

impl HeadDisk {
    fn new(tip: Option<&JournalTip>) -> Self {
        Self {
            schema: HEAD_SCHEMA.into(),
            tip: tip.map(TipDisk::from_tip),
        }
    }

    fn to_tip(&self) -> Result<Option<JournalTip>, CasError> {
        if self.schema != HEAD_SCHEMA {
            return Err(CasError::Integrity("unsupported cell head schema"));
        }
        self.tip.as_ref().map(TipDisk::to_tip).transpose()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FenceDisk {
    schema: String,
    epoch: ExactU128,
}

impl FenceDisk {
    fn new(epoch: u64) -> Self {
        Self {
            schema: FENCE_SCHEMA.into(),
            epoch: ExactU128(u128::from(epoch)),
        }
    }

    fn value(&self) -> Result<u64, CasError> {
        if self.schema != FENCE_SCHEMA {
            return Err(CasError::Integrity("unsupported cell fence schema"));
        }
        u64::try_from(self.epoch.value())
            .map_err(|_| CasError::Integrity("cell writer epoch exceeds u64"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FenceRecoveryDisk {
    schema: String,
    old_epoch: ExactU128,
    candidate_epoch: ExactU128,
}

impl FenceRecoveryDisk {
    fn new(old_epoch: u64, candidate_epoch: u64) -> Self {
        Self {
            schema: FENCE_RECOVERY_SCHEMA.into(),
            old_epoch: ExactU128(u128::from(old_epoch)),
            candidate_epoch: ExactU128(u128::from(candidate_epoch)),
        }
    }

    fn validate(&self) -> Result<(u64, u64), CasError> {
        if self.schema != FENCE_RECOVERY_SCHEMA {
            return Err(CasError::Integrity(
                "unsupported cell fence recovery schema",
            ));
        }
        let old = u64::try_from(self.old_epoch.value())
            .map_err(|_| CasError::Integrity("fence recovery old epoch exceeds u64"))?;
        let candidate = u64::try_from(self.candidate_epoch.value())
            .map_err(|_| CasError::Integrity("fence recovery candidate epoch exceeds u64"))?;
        let expected = old
            .checked_add(1)
            .ok_or(CasError::Integrity("fence recovery epoch overflow"))?;
        if candidate != expected {
            return Err(CasError::Integrity("invalid fence recovery epoch step"));
        }
        Ok((old, candidate))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecoveryDisk {
    schema: String,
    old: Option<TipDisk>,
    candidate: TipDisk,
    occurrence: OccurrenceId,
    epoch: ExactU128,
}

impl RecoveryDisk {
    fn validate(&self) -> Result<(Option<JournalTip>, JournalTip, u64), CasError> {
        if self.schema != RECOVERY_SCHEMA {
            return Err(CasError::Integrity("unsupported cell recovery schema"));
        }
        let old = self.old.as_ref().map(TipDisk::to_tip).transpose()?;
        let candidate = self.candidate.to_tip()?;
        let expected_sequence = match &old {
            Some(tip) => tip
                .sequence()
                .checked_add(1)
                .ok_or(CasError::Integrity("recovery sequence overflow"))?,
            None => 0,
        };
        let epoch = u64::try_from(self.epoch.value())
            .map_err(|_| CasError::Integrity("recovery epoch exceeds u64"))?;
        if candidate.sequence() != expected_sequence || epoch == 0 {
            return Err(CasError::Integrity("invalid recovery successor or epoch"));
        }
        Ok((old, candidate, epoch))
    }
}

/// A successful local commit barrier, including an original or idempotent result.
///
/// cleanup_pending means the committed head is known durable under this local
/// mechanism, but marker cleanup needs recovery. It never means the delta should
/// be retried under a new occurrence. No independent durability receipt is implied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommittedAppend {
    pub base: Option<JournalTip>,
    pub tip: JournalTip,
    pub result: StoredDisposition,
    pub kind: AppendKind,
    pub epoch: u64,
    pub cleanup_pending: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoverySelection {
    NoPending,
    OldHead,
    CandidateHead,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryOutcome {
    pub selection: RecoverySelection,
    pub tip: Option<JournalTip>,
    pub occurrence: Option<OccurrenceId>,
    pub result: Option<StoredDisposition>,
    pub cleanup_pending: bool,
}

/// Every operation opens the same permanent lock inode through a fresh handle.
/// The private directory and its ancestors must remain under trusted OS custody.
#[derive(Clone, Debug)]
pub struct Cell {
    root: PathBuf,
    context: JournalContext,
    context_disk: ContextDisk,
    journal: JournalStore,
}

impl Cell {
    /// Open only a complete, existing cell. This path performs no initialization,
    /// recovery, writes or syncs and is suitable for read-only command handlers.
    /// The returned handle does not grant authority to invoke writer methods.
    pub fn open_existing(
        root: impl AsRef<Path>,
        context: JournalContext,
        limits: JournalLimits,
    ) -> Result<Self, CellError> {
        let context_disk = ContextDisk::for_context(&context)?;
        let journal = JournalStore::open_existing(root.as_ref(), limits)?;
        let root = fs::canonicalize(root.as_ref())
            .map_err(|e| CasError::io("resolve cell directory", e))?;
        let cell = Self {
            root,
            context,
            context_disk,
            journal,
        };
        {
            let _guard = cell.lock(false)?;
            cell.active_locked()?;
        }
        Ok(cell)
    }

    /// Inspect an initialized namespace without creating or repairing anything,
    /// while permitting an unresolved publication marker. The selected prefix
    /// and marker are checked again under the exclusive recovery lock; this
    /// constructor alone supplies neither a disposition nor recovery authority.
    pub fn open_for_recovery(
        root: impl AsRef<Path>,
        context: JournalContext,
        limits: JournalLimits,
    ) -> Result<Self, CellError> {
        let context_disk = ContextDisk::for_context(&context)?;
        let journal = JournalStore::open_existing(root.as_ref(), limits)?;
        let root = fs::canonicalize(root.as_ref())
            .map_err(|e| CasError::io("resolve cell directory", e))?;
        let cell = Self {
            root,
            context,
            context_disk,
            journal,
        };
        {
            let _guard = cell.lock(false)?;
            cell.check_context()?;
            cell.read_control::<HeadDisk>("HEAD")?.to_tip()?;
            cell.read_control::<FenceDisk>("FENCE")?.value()?;
        }
        Ok(cell)
    }

    /// Initialize explicit genesis controls, or open an existing cell.
    ///
    /// CONTEXT is installed last. A missing control in an initialized or partially
    /// initialized cell is an integrity failure, never an invitation to reset it.
    /// Genesis requires a newly created lock and an empty immutable-object store.
    /// A pending recovery marker is preserved; read/commit refuse until recover.
    pub fn open(
        root: impl AsRef<Path>,
        context: JournalContext,
        limits: JournalLimits,
    ) -> Result<Self, CellError> {
        let context_disk = ContextDisk::for_context(&context)?;
        let context_bytes = to_jcs_bytes(&context_disk, CONTROL_BUDGET)?;
        let journal = JournalStore::open(root.as_ref(), limits)?;
        let root = fs::canonicalize(root.as_ref())
            .map_err(|e| CasError::io("resolve cell directory", e))?;
        let cell = Self {
            root,
            context,
            context_disk,
            journal,
        };
        let created_lock = cell.establish_lock()?;
        let _guard = cell.lock(true)?;
        if regular_present(&cell.path("CONTEXT"))? {
            cell.check_context()?;
            let head: HeadDisk = cell.read_control("HEAD")?;
            head.to_tip()?;
            let fence: FenceDisk = cell.read_control("FENCE")?;
            fence.value()?;
        } else {
            if !created_lock {
                return Err(
                    CasError::Integrity("existing cell lock has no initialized context").into(),
                );
            }
            for name in ["HEAD", "FENCE", "RECOVERY", "FENCE_RECOVERY", "ROOTS"] {
                if regular_present(&cell.path(name))? {
                    return Err(
                        CasError::Integrity("incomplete cell controls cannot be reset").into(),
                    );
                }
            }
            let objects = cell.path("objects");
            check_directory(&objects)?;
            if fs::read_dir(&objects)
                .map_err(|e| CasError::io("inspect cell initialization objects", e))?
                .next()
                .transpose()
                .map_err(|e| CasError::io("inspect cell initialization entry", e))?
                .is_some()
            {
                return Err(CasError::Integrity(
                    "retained objects cannot initialize a new genesis",
                )
                .into());
            }
            cell.install_control("HEAD", &encode_control(&HeadDisk::new(None))?)?;
            cell.install_control("FENCE", &encode_control(&FenceDisk::new(0))?)?;
            cell.install_control("CONTEXT", &context_bytes)?;
        }
        // Opening permits explicit recovery but does not discard or trust a marker.
        if !regular_present(&cell.path("RECOVERY"))?
            && !regular_present(&cell.path("FENCE_RECOVERY"))?
        {
            cell.active_locked()?;
        }
        Ok(cell)
    }

    /// Return a verified snapshot of the actual active head under a shared lock.
    pub fn read(&self) -> Result<VerifiedJournal, CellError> {
        let _guard = self.lock(false)?;
        Ok(self.active_locked()?.2)
    }

    /// Return a verified snapshot of the actual active head under an explicit
    /// §13.4 [`ReplayBudget`] (`G-REPLAY-BUDGET-1`).
    pub fn read_with_budget(&self, budget: ReplayBudget) -> Result<VerifiedJournal, CellError> {
        let _guard = self.lock(false)?;
        let (tip, epoch) = self.head_locked()?;
        let verified = self
            .journal
            .verify_with_budget(&self.context, tip.as_ref(), budget)?;
        check_epoch(&verified, epoch)?;
        Ok(verified)
    }

    /// Inspect a receipt only after a current-access check under the reader
    /// lock. The check runs before even an absent/present distinction is served.
    /// It must be side-effect-free and must not recursively enter this cell.
    pub fn status_guarded<G>(
        &self,
        occurrence: &OccurrenceId,
        guard: G,
    ) -> Result<Option<StoredDisposition>, CellError>
    where
        G: FnOnce(&VerifiedJournal) -> Result<(), CellError>,
    {
        let _guard = self.lock(false)?;
        let (_, _, journal) = self.active_locked()?;
        guard(&journal)?;
        Ok(journal.effect_index().lookup(occurrence).cloned())
    }

    /// Select a committed projection under the same shared lock as its active
    /// head. A prepared fork cannot be served as a committed historical read.
    pub fn read_cut(
        &self,
        request: &ReadCutRequest,
        observations: Option<&HeadObservations>,
    ) -> Result<ReadSnapshot, CellError> {
        self.read_cut_guarded(observations, |_| Ok(request.clone()))
    }

    /// Authorize and resolve a stored selector against the same locked active
    /// prefix used to assess the selected read. The callback must be read-only
    /// and must not recursively enter this cell. It runs before a selected
    /// receipt's presence, history or projection can be returned.
    pub fn read_cut_guarded<G>(
        &self,
        observations: Option<&HeadObservations>,
        select: G,
    ) -> Result<ReadSnapshot, CellError>
    where
        G: FnOnce(&VerifiedJournal) -> Result<ReadCutRequest, CellError>,
    {
        let _guard = self.lock(false)?;
        let (request, active, journal) = self.select_locked(select)?;
        Ok(ReadSnapshot::assess(
            journal,
            active.as_ref(),
            &request,
            observations,
        ))
    }

    /// As `read_cut`, for observations that the selected prefix holds itself. They are derived under the
    /// lock of the selection, so they belong to the served head. The callback must be read-only and must
    /// not recursively enter this cell.
    pub fn read_cut_observed<F>(
        &self,
        request: &ReadCutRequest,
        observe: F,
    ) -> Result<ReadSnapshot, CellError>
    where
        F: FnOnce(&VerifiedJournal) -> Result<HeadObservations, CellError>,
    {
        let _guard = self.lock(false)?;
        let (request, active, journal) = self.select_locked(|_| Ok(request.clone()))?;
        let observations = observe(&journal)?;
        Ok(ReadSnapshot::assess(
            journal,
            active.as_ref(),
            &request,
            Some(&observations),
        ))
    }

    /// The caller holds the lock. Returns the request, the active head and the selected prefix.
    fn select_locked<G>(
        &self,
        select: G,
    ) -> Result<(ReadCutRequest, Option<JournalTip>, VerifiedJournal), CellError>
    where
        G: FnOnce(&VerifiedJournal) -> Result<ReadCutRequest, CellError>,
    {
        let (active, _, mut journal) = self.active_locked()?;
        let request = select(&journal)?;
        if let CutSelector::At(selected) = &request.selector
            && selected != &active
        {
            if selected.as_ref().is_some_and(|head| !journal.holds(head)) {
                return Err(CasError::ContextMismatch(
                    "requested head is outside the committed prefix",
                )
                .into());
            }
            journal = self.journal.verify(&self.context, selected.as_ref())?;
        }
        Ok((request, active, journal))
    }

    /// Claim a fresh monotonic epoch. This invalidates older writer handles.
    ///
    /// Installs a durable `FENCE_RECOVERY` barrier before renaming `FENCE` so no
    /// live reader or writer can ever observe an unsynced epoch if the directory
    /// barrier fails or crashes before completion.
    pub fn claim_writer(&self) -> Result<CellWriter, CellError> {
        self.claim_writer_with_barrier(sync_directory)
    }

    fn claim_writer_with_barrier(
        &self,
        barrier: impl FnOnce(&Path) -> Result<(), CasError>,
    ) -> Result<CellWriter, CellError> {
        let _guard = self.lock(true)?;
        let (_, prior, _) = self.active_locked()?;
        let epoch = prior
            .checked_add(1)
            .ok_or(CasError::BudgetExceeded("writer epoch exhausted"))?;
        let fence_marker = encode_control(&FenceRecoveryDisk::new(prior, epoch))?;
        let fence_bytes = encode_control(&FenceDisk::new(epoch))?;
        // Durable fence-recovery marker precedes any possible FENCE rename.
        self.install_control("FENCE_RECOVERY", &fence_marker)?;
        let stage = match stage_control(&self.root, &fence_bytes) {
            Ok(stage) => stage,
            Err(error) => {
                // FENCE rename was never attempted; best-effort remove marker.
                let _ = self.clear_fence_marker();
                return Err(error.into());
            }
        };
        if let Err(error) = fs::rename(&stage.path, self.path("FENCE")) {
            return Err(CellError::unknown(
                "fence replacement outcome is unknown",
                Some(CasError::io("replace cell fence", error).into()),
            ));
        }
        drop(stage);
        if let Err(error) = barrier(&self.root) {
            return Err(CellError::unknown(
                "fence namespace barrier failed",
                Some(error.into()),
            ));
        }
        // FENCE is now durably published; clear the temporary fence marker.
        // If cleanup fails, fail closed (REF-310, exit 9) rather than returning
        // a writer whose commits would immediately refuse on the lingering marker.
        if let Err(error) = self.clear_fence_marker() {
            return Err(CellError::unknown(
                "fence marker cleanup failed; recover cell",
                Some(error.into()),
            ));
        }
        Ok(CellWriter {
            cell: self.clone(),
            epoch,
            suspended: false,
            #[cfg(test)]
            fault: None,
        })
    }

    /// Resolve only the recorded old head or its exact prepared successor.
    /// Recovery never executes admission or applies a resource delta.
    pub fn recover(&self) -> Result<RecoveryOutcome, CellError> {
        self.recover_with_barrier(sync_directory)
    }

    /// Resolve the original occurrence only after current access and domain
    /// validation under the exclusive recovery lock. The guard sees the verified
    /// selected prefix before any object/control sync or marker cleanup, and
    /// must be side-effect-free and non-reentrant. It may additionally bind a
    /// retained request fingerprint through the prefix's effect index.
    ///
    /// A pending marker for another occurrence is refused after the guard. With
    /// no marker, return this occurrence's existing receipt or verified absence.
    /// No admission callback, new frame, writer epoch or business effect is made.
    pub fn recover_occurrence_guarded<G>(
        &self,
        occurrence: &OccurrenceId,
        guard: G,
    ) -> Result<RecoveryOutcome, CellError>
    where
        G: FnOnce(&VerifiedJournal) -> Result<(), CellError>,
    {
        self.recover_with_guard_and_barrier(Some(occurrence), guard, sync_directory)
    }

    fn recover_with_barrier(
        &self,
        barrier: impl FnOnce(&Path) -> Result<(), CasError>,
    ) -> Result<RecoveryOutcome, CellError> {
        self.recover_with_guard_and_barrier(None, |_| Ok(()), barrier)
    }

    fn recover_with_guard_and_barrier(
        &self,
        occurrence: Option<&OccurrenceId>,
        guard: impl FnOnce(&VerifiedJournal) -> Result<(), CellError>,
        barrier: impl FnOnce(&Path) -> Result<(), CasError>,
    ) -> Result<RecoveryOutcome, CellError> {
        let _guard = self.lock(true)?;
        let pending = regular_present(&self.path("RECOVERY"))?;
        let pending_fence = regular_present(&self.path("FENCE_RECOVERY"))?;
        let any_pending = pending || pending_fence;
        self.recover_locked(pending, pending_fence, occurrence, guard, barrier)
            .map_err(|error| {
                if any_pending && error.exit_code() == 5 {
                    CellError::unknown(
                        "recovery could not establish the selected head barrier",
                        Some(error),
                    )
                } else {
                    error
                }
            })
    }

    fn recover_locked(
        &self,
        pending: bool,
        pending_fence: bool,
        expected_occurrence: Option<&OccurrenceId>,
        guard: impl FnOnce(&VerifiedJournal) -> Result<(), CellError>,
        barrier: impl FnOnce(&Path) -> Result<(), CasError>,
    ) -> Result<RecoveryOutcome, CellError> {
        self.check_context()?;
        let head: HeadDisk = self.read_control("HEAD")?;
        let actual = head.to_tip()?;
        let fence: FenceDisk = self.read_control("FENCE")?;
        let epoch = fence.value()?;
        let fence_marker = if pending_fence {
            let fm: FenceRecoveryDisk = self.read_control("FENCE_RECOVERY")?;
            let (old_epoch, candidate_epoch) = fm.validate()?;
            if epoch != old_epoch && epoch != candidate_epoch {
                return Err(
                    CasError::Integrity("active fence is neither fence recovery endpoint").into(),
                );
            }
            Some(fm)
        } else {
            None
        };
        let marker = if pending {
            Some(self.read_control::<RecoveryDisk>("RECOVERY")?)
        } else {
            None
        };
        let verified = self.journal.verify(&self.context, actual.as_ref())?;
        check_epoch(&verified, epoch)?;
        let (selection, occurrence) = match &marker {
            None => (RecoverySelection::NoPending, None),
            Some(marker) => {
                let (old, candidate, expected_epoch) = marker.validate()?;
                if epoch < expected_epoch {
                    return Err(CasError::Integrity("recovery writer epoch exceeds fence").into());
                }
                let expected_parent = old.as_ref().map_or(ExpectedParent::Genesis, |tip| {
                    ExpectedParent::Head(tip.digest().clone())
                });
                let candidate_matches_on_chain = usize::try_from(candidate.sequence())
                    .ok()
                    .and_then(|idx| verified.entries().get(idx))
                    .is_some_and(|entry| {
                        &entry.recorded_at().frame == candidate.digest()
                            && entry.recorded_at().sequence == candidate.sequence()
                            && entry.frame().previous == expected_parent
                            && entry.request().identity().occurrence == marker.occurrence
                            && entry.frame().epoch.value() == u128::from(expected_epoch)
                    });
                if epoch == expected_epoch {
                    if actual == old {
                        if verified.effect_index().lookup(&marker.occurrence).is_some() {
                            return Err(CasError::Integrity(
                                "recovery occurrence already exists in the old head",
                            )
                            .into());
                        }
                        (RecoverySelection::OldHead, Some(marker.occurrence.clone()))
                    } else if actual.as_ref() == Some(&candidate) {
                        if !candidate_matches_on_chain {
                            return Err(CasError::Integrity(
                                "recovery candidate does not bind its prior head and occurrence",
                            )
                            .into());
                        }
                        (
                            RecoverySelection::CandidateHead,
                            Some(marker.occurrence.clone()),
                        )
                    } else {
                        return Err(CasError::Integrity(
                            "active head is neither recovery endpoint",
                        )
                        .into());
                    }
                } else if candidate_matches_on_chain {
                    // Stale RECOVERY marker reappeared after an unsynced unlink and a later
                    // writer advanced FENCE; the candidate frame is cryptographically proved
                    // on the verified chain at its exact sequence, digest, parent, and epoch.
                    (
                        RecoverySelection::CandidateHead,
                        Some(marker.occurrence.clone()),
                    )
                } else if actual == old
                    && verified.effect_index().lookup(&marker.occurrence).is_none()
                {
                    // Stale RECOVERY marker for a prior OldHead outcome reappeared after FENCE
                    // advanced without any subsequent appends.
                    (RecoverySelection::OldHead, Some(marker.occurrence.clone()))
                } else {
                    return Err(
                        CasError::Integrity("recovery writer epoch differs from fence").into(),
                    );
                }
            }
        };
        guard(&verified)?;
        if let (Some(expected), Some(pending)) = (expected_occurrence, occurrence.as_ref())
            && expected != pending
        {
            return Err(EffectError::Conflict(
                "recovery must retain the pending publication's original occurrence",
            )
            .into());
        }
        let occurrence = expected_occurrence.cloned().or(occurrence);
        // Make the selected reachable prefix and control namespace durable before
        // making it visible to readers who require an absent recovery marker.
        self.journal.resync(&self.context, actual.as_ref())?;
        self.sync_control("HEAD")?;
        self.sync_control("FENCE")?;
        self.sync_control("CONTEXT")?;
        barrier(&self.root)?;
        let _ = sweep_stale_cell_staging(&self.root);
        let result = occurrence
            .as_ref()
            .and_then(|id| verified.effect_index().lookup(id).cloned());
        let head_cleanup_pending = marker.is_some() && self.clear_marker().is_err();
        let fence_cleanup_pending = fence_marker.is_some() && self.clear_fence_marker().is_err();
        Ok(RecoveryOutcome {
            selection,
            tip: actual,
            occurrence,
            result,
            cleanup_pending: head_cleanup_pending || fence_cleanup_pending,
        })
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn context(&self) -> &JournalContext {
        &self.context
    }

    pub(crate) fn journal(&self) -> &JournalStore {
        &self.journal
    }

    fn establish_lock(&self) -> Result<bool, CasError> {
        let lock = self.path("LOCK");
        if regular_present(&lock)? {
            return Ok(false);
        }
        for name in [
            "CONTEXT",
            "HEAD",
            "FENCE",
            "RECOVERY",
            "FENCE_RECOVERY",
            "ROOTS",
        ] {
            if regular_present(&self.path(name))? {
                // Another opener may have initialized the namespace after our
                // first check. It must have installed the permanent lock first.
                if regular_present(&lock)? {
                    return Ok(false);
                }
                return Err(CasError::Integrity(
                    "cell lock is missing from existing controls",
                ));
            }
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let created = match options.open(&lock) {
            Ok(file) => {
                file.sync_all()
                    .map_err(|e| CasError::io("sync cell lock", e))?;
                sync_directory(&self.root)?;
                true
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                require_regular(&lock)?;
                false
            }
            Err(error) => return Err(CasError::io("create permanent cell lock", error)),
        };
        Ok(created)
    }

    pub(crate) fn lock(&self, exclusive: bool) -> Result<CellLock, CasError> {
        check_directory(&self.root)?;
        let path = self.path("LOCK");
        require_regular(&path)?;
        let file = OpenOptions::new()
            .read(true)
            .write(exclusive)
            .open(&path)
            .map_err(|e| CasError::io("open permanent cell lock", e))?;
        let metadata = file
            .metadata()
            .map_err(|e| CasError::io("inspect cell lock", e))?;
        if !metadata.is_file() {
            return Err(CasError::Integrity("cell lock is not a regular file"));
        }
        #[cfg(unix)]
        let (lock_key, inserted) = {
            let key: CellLockKey = (metadata.dev(), metadata.ino());
            let inserted = HELD_CELL_LOCKS.with(|held| held.borrow_mut().insert(key));
            (key, inserted)
        };
        #[cfg(not(unix))]
        let (lock_key, inserted) = {
            let key: CellLockKey =
                fs::canonicalize(&path).map_err(|e| CasError::io("canonicalize cell lock", e))?;
            let inserted = HELD_CELL_LOCKS.with(|held| held.borrow_mut().insert(key.clone()));
            (key, inserted)
        };
        if !inserted {
            return Err(CasError::InvalidConfiguration(
                "re-entrant cell lock acquisition on the same thread",
            ));
        }
        let lock_result = if exclusive {
            lock_exclusive(&file, &path)
        } else {
            file.lock_shared()
        };
        if let Err(e) = lock_result {
            HELD_CELL_LOCKS.with(|held| {
                held.borrow_mut().remove(&lock_key);
            });
            return Err(CasError::io("acquire cell lock", e));
        }
        Ok(CellLock {
            _file: file,
            key: lock_key,
        })
    }

    pub(crate) fn active_locked(
        &self,
    ) -> Result<(Option<JournalTip>, u64, VerifiedJournal), CellError> {
        let (tip, epoch) = self.head_locked()?;
        let verified = self.journal.verify(&self.context, tip.as_ref())?;
        check_epoch(&verified, epoch)?;
        Ok((tip, epoch, verified))
    }

    /// The active head and the writer epoch. The caller holds the lock and verifies the head's records.
    pub(crate) fn head_locked(&self) -> Result<(Option<JournalTip>, u64), CellError> {
        self.check_context()?;
        if regular_present(&self.path("RECOVERY"))?
            || regular_present(&self.path("FENCE_RECOVERY"))?
        {
            return Err(CellError::unknown(
                "cell requires explicit occurrence or fence recovery",
                None,
            ));
        }
        let head: HeadDisk = self.read_control("HEAD")?;
        let tip = head.to_tip()?;
        let fence: FenceDisk = self.read_control("FENCE")?;
        Ok((tip, fence.value()?))
    }

    fn check_context(&self) -> Result<(), CasError> {
        let actual: ContextDisk = self.read_control("CONTEXT")?;
        if actual.schema != CONTEXT_SCHEMA {
            return Err(CasError::Integrity("unsupported cell context schema"));
        }
        if actual != self.context_disk {
            return Err(CasError::ContextMismatch("active cell context"));
        }
        Ok(())
    }

    fn read_control<T: DeserializeOwned + Serialize>(&self, name: &str) -> Result<T, CasError> {
        let raw = read_bounded(&self.path(name))?;
        let (value, canonical): (T, Vec<u8>) = from_strict_json(&raw, CONTROL_BUDGET)?;
        if canonical != raw || to_jcs_bytes(&value, CONTROL_BUDGET)? != raw {
            return Err(CasError::Integrity(
                "cell control is not in its canonical wire shape",
            ));
        }
        Ok(value)
    }

    pub(crate) fn read_control_if_present<T: DeserializeOwned + Serialize>(
        &self,
        name: &str,
    ) -> Result<Option<T>, CasError> {
        regular_present(&self.path(name))?
            .then(|| self.read_control(name))
            .transpose()
    }

    /// Put a new version of a control in place. Both versions must be valid after a crash. An error after
    /// the replacement may have happened says so (310), and the same request again settles it.
    pub(crate) fn replace_control<T: Serialize>(
        &self,
        name: &str,
        value: &T,
    ) -> Result<(), CellError> {
        let stage = stage_control(&self.root, &encode_control(value)?)?;
        let unknown = |error: CasError| {
            CellError::unknown(
                "cell control replacement outcome is unknown",
                Some(error.into()),
            )
        };
        fs::rename(&stage.path, self.path(name))
            .map_err(|e| unknown(CasError::io("replace cell control", e)))?;
        sync_directory(&self.root).map_err(unknown)
    }

    /// Make the control that is in place durable, so that nothing older can come back after a crash.
    pub(crate) fn settle_control_if_present(&self, name: &str) -> Result<(), CasError> {
        if regular_present(&self.path(name))? {
            self.sync_control(name)?;
        }
        sync_directory(&self.root)
    }

    fn sync_control(&self, name: &str) -> Result<(), CasError> {
        let path = self.path(name);
        require_regular(&path)?;
        File::open(path)
            .and_then(|file| file.sync_all())
            .map_err(|e| CasError::io("sync cell control", e))
    }

    fn install_control(&self, name: &str, bytes: &[u8]) -> Result<(), CasError> {
        self.install_control_with_fault(name, bytes, None, None)
    }

    fn install_control_with_fault(
        &self,
        name: &str,
        bytes: &[u8],
        boundaries: Option<InstallBoundaries>,
        fault: Option<&BoundaryFaultHook>,
    ) -> Result<(), CasError> {
        if regular_present(&self.path(name))? {
            return Err(CasError::Integrity("new cell control already exists"));
        }
        let staging = boundaries.map(|[write, sync, ..]| (write, sync));
        let mut stage = stage_control_with_fault(&self.root, bytes, staging, fault)?;
        if let (Some(hook), Some([_, _, install, _])) = (fault, boundaries)
            && let Some(err) = hook.inject_error(install, "install new cell control")
        {
            if hook.simulates_process_crash() {
                stage.keep_on_drop = true;
            }
            return Err(err);
        }
        fs::hard_link(&stage.path, self.path(name))
            .map_err(|e| CasError::io("install new cell control", e))?;
        drop(stage);
        if let (Some(hook), Some([_, _, _, dir_sync])) = (fault, boundaries)
            && let Some(err) = hook.inject_error(dir_sync, "sync cell namespace")
        {
            return Err(err);
        }
        sync_directory(&self.root)
    }

    fn clear_fence_marker(&self) -> Result<(), CasError> {
        require_regular(&self.path("FENCE_RECOVERY"))?;
        fs::remove_file(self.path("FENCE_RECOVERY"))
            .map_err(|e| CasError::io("remove completed fence recovery marker", e))?;
        sync_directory(&self.root)
    }

    fn clear_marker(&self) -> Result<(), CasError> {
        self.clear_marker_with_fault(None)
    }

    fn clear_marker_with_fault(&self, fault: Option<&BoundaryFaultHook>) -> Result<(), CasError> {
        require_regular(&self.path("RECOVERY"))?;
        if let Some(err) = fault.and_then(|hook| {
            hook.inject_error(
                PublicationBoundary::RecoveryMarkerCleanup,
                "remove completed recovery marker",
            )
        }) {
            return Err(err);
        }
        fs::remove_file(self.path("RECOVERY"))
            .map_err(|e| CasError::io("remove completed recovery marker", e))?;
        if let Some(err) = fault.and_then(|hook| {
            hook.inject_error(
                PublicationBoundary::RecoveryMarkerCleanupSync,
                "sync cell namespace",
            )
        }) {
            return Err(err);
        }
        sync_directory(&self.root)
    }
}

/// Closing this independently opened descriptor releases its OS lock. The lock
/// pathname is never removed or replaced, including when a process is interrupted.
pub(crate) struct CellLock {
    _file: File,
    key: CellLockKey,
}

impl Drop for CellLock {
    fn drop(&mut self) {
        HELD_CELL_LOCKS.with(|held| {
            held.borrow_mut().remove(&self.key);
        });
    }
}

#[derive(Debug)]
pub struct CellWriter {
    cell: Cell,
    epoch: u64,
    suspended: bool,
    #[cfg(test)]
    fault: Option<FaultPoint>,
}

impl CellWriter {
    /// The cell, to read it between commits. Inside a callback of `commit` it is locked.
    pub fn cell(&self) -> &Cell {
        &self.cell
    }
    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn is_suspended(&self) -> bool {
        self.suspended
    }

    /// Admission is a side-effect-free, non-reentrant derivation from this exact
    /// verified prefix. It runs under the same exclusive lock as publication.
    /// The caller separately verifies current receipt visibility, even on retries.
    pub fn commit<F>(
        &mut self,
        expected: Option<&JournalTip>,
        request: &EffectRequest,
        admit: F,
    ) -> Result<CommittedAppend, CellError>
    where
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, JournalError>,
    {
        self.commit_guarded(
            expected,
            request,
            |_, _| Ok(()),
            |journal, request| admit(journal, request).map_err(CellError::from),
        )
    }

    /// Check current access before resolving occurrence identity, including
    /// exact retries, aliases and conflicting payloads. New-effect admission
    /// then runs under the very same exclusive lock as publication. Neither
    /// callback may cause external effects or recursively enter this cell.
    pub fn commit_guarded<G, F>(
        &mut self,
        expected: Option<&JournalTip>,
        request: &EffectRequest,
        guard: G,
        admit: F,
    ) -> Result<CommittedAppend, CellError>
    where
        G: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<(), CellError>,
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, CellError>,
    {
        self.commit_guarded_with_checkpoint(expected, request, guard, admit, || Ok(()))
    }

    /// As commit_guarded, with one final cancellation/deadline checkpoint after
    /// admission and immutable-object preparation, before publishing RECOVERY.
    /// A rejected checkpoint leaves HEAD unchanged, installs no recovery marker
    /// and does not suspend this writer. Prepared objects remain unreachable.
    ///
    /// The checkpoint must not cause external effects or reenter this cell. Once
    /// it grants publication, this synchronous operation owns the commit barrier to its
    /// conclusion: no later cancellation check can replace a committed or unknown
    /// result. Exact retries return the already stored result without this check.
    pub fn commit_guarded_with_checkpoint<G, F, P>(
        &mut self,
        expected: Option<&JournalTip>,
        request: &EffectRequest,
        guard: G,
        admit: F,
        before_publish: P,
    ) -> Result<CommittedAppend, CellError>
    where
        G: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<(), CellError>,
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, CellError>,
        P: FnOnce() -> Result<(), CellError>,
    {
        self.commit_inner(Some(expected), request, guard, admit, before_publish, None)
    }

    /// Execute the real publication path with a [`BoundaryFaultHook`] threaded through
    /// `CasStore`, `JournalStore::prepare`, and `CellWriter::commit_inner` (`GATE-LEDGER-03`).
    pub fn commit_with_fault_hook<F>(
        &mut self,
        expected: Option<&JournalTip>,
        request: &EffectRequest,
        admit: F,
        fault: &BoundaryFaultHook,
    ) -> Result<CommittedAppend, CellError>
    where
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, JournalError>,
    {
        self.commit_inner(
            Some(expected),
            request,
            |_, _| Ok(()),
            |journal, request| admit(journal, request).map_err(CellError::from),
            || Ok(()),
            Some(fault),
        )
    }

    /// Admit against a scoped read set instead of requiring equality of the
    /// whole journal head. The domain callback must recheck every authority,
    /// scoped version and resource predicate against the locked current prefix.
    /// This permits unrelated appends without admitting a stale business basis.
    pub fn commit_scoped<G, F>(
        &mut self,
        request: &EffectRequest,
        guard: G,
        admit: F,
    ) -> Result<CommittedAppend, CellError>
    where
        G: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<(), CellError>,
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, CellError>,
    {
        self.commit_scoped_with_checkpoint(request, guard, admit, || Ok(()))
    }

    /// Scoped admission with the same pre-publication cancellation boundary as
    /// commit_guarded_with_checkpoint. Current access always precedes identity
    /// lookup; only a newly prepared record reaches the publication checkpoint.
    pub fn commit_scoped_with_checkpoint<G, F, P>(
        &mut self,
        request: &EffectRequest,
        guard: G,
        admit: F,
        before_publish: P,
    ) -> Result<CommittedAppend, CellError>
    where
        G: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<(), CellError>,
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, CellError>,
        P: FnOnce() -> Result<(), CellError>,
    {
        self.commit_inner(None, request, guard, admit, before_publish, None)
    }

    /// Scoped admission with both a pre-publication checkpoint and a
    /// [`BoundaryFaultHook`] threaded through immutable staging, recovery
    /// marker installation, head replacement, and directory barriers
    /// (`GATE-AUTH-01` / `GATE-LEDGER-03`).
    pub fn commit_scoped_with_checkpoint_and_fault<G, F, P>(
        &mut self,
        request: &EffectRequest,
        guard: G,
        admit: F,
        before_publish: P,
        fault: &BoundaryFaultHook,
    ) -> Result<CommittedAppend, CellError>
    where
        G: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<(), CellError>,
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, CellError>,
        P: FnOnce() -> Result<(), CellError>,
    {
        self.commit_inner(None, request, guard, admit, before_publish, Some(fault))
    }

    fn commit_inner<G, F, P>(
        &mut self,
        expected: Option<Option<&JournalTip>>,
        request: &EffectRequest,
        guard: G,
        admit: F,
        before_publish: P,
        fault: Option<&BoundaryFaultHook>,
    ) -> Result<CommittedAppend, CellError>
    where
        G: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<(), CellError>,
        F: FnOnce(&VerifiedJournal, &EffectRequest) -> Result<FrameDisposition, CellError>,
        P: FnOnce() -> Result<(), CellError>,
    {
        if self.suspended {
            return Err(CellError::unknown(
                "writer is suspended; recover and claim a fresh epoch",
                None,
            ));
        }
        let _guard = self.cell.lock(true)?;
        let (base, current_epoch, verified) = self.cell.active_locked()?;
        if current_epoch != self.epoch {
            return Err(CasError::ContextMismatch("writer epoch is fenced out").into());
        }
        guard(&verified, request)?;
        let disposition = match verified.effect_index().preflight(request)? {
            EffectPreflight::ExactRetry(result) => {
                let tip = base
                    .clone()
                    .ok_or(CasError::Integrity("stored occurrence has no active head"))?;
                return Ok(CommittedAppend {
                    base,
                    tip,
                    result,
                    kind: AppendKind::ExactRetry,
                    epoch: self.epoch,
                    cleanup_pending: false,
                });
            }
            EffectPreflight::TransitionRetry(original) => original.disposition,
            EffectPreflight::New => {
                if expected.is_some_and(|expected| base.as_ref() != expected) {
                    return Err(CasError::ContextMismatch("expected active head is stale").into());
                }
                admit(&verified, request)?
            }
        };
        let prepared = self.cell.journal.prepare_with_fault(
            &self.cell.context,
            base.as_ref(),
            self.epoch,
            request,
            disposition,
            fault,
        )?;
        let marker = RecoveryDisk {
            schema: RECOVERY_SCHEMA.into(),
            old: base.as_ref().map(TipDisk::from_tip),
            candidate: TipDisk::from_tip(&prepared.tip),
            occurrence: request.identity().occurrence.clone(),
            epoch: ExactU128(u128::from(self.epoch)),
        };
        let marker_bytes = encode_control(&marker)?;
        let head_bytes = encode_control(&HeadDisk::new(Some(&prepared.tip)))?;
        // Cancellation during admission or immutable staging is still proven
        // before publication. No active occurrence or resource delta exists yet.
        // After this checkpoint, own the synchronous publication to conclusion.
        before_publish()?;
        // The marker's namespace is durable before HEAD can possibly change.
        if let Err(error) = self.cell.install_control_with_fault(
            "RECOVERY",
            &marker_bytes,
            Some(PublicationBoundary::RECOVERY_MARKER),
            fault,
        ) {
            self.suspended = true;
            return Err(error.into());
        }
        let mut stage = match stage_control_with_fault(
            &self.cell.root,
            &head_bytes,
            Some((
                PublicationBoundary::HeadTempWrite,
                PublicationBoundary::HeadTempSync,
            )),
            fault,
        ) {
            Ok(stage) => stage,
            Err(error) => {
                self.suspended = true;
                return Err(error.into());
            }
        };
        #[cfg(test)]
        if self.take_fault(FaultPoint::BeforeHeadReplace) {
            self.suspended = true;
            return Err(CasError::io(
                "injected failure before head replacement",
                io::Error::other("test interruption"),
            )
            .into());
        }
        // From the attempted rename until the HEAD directory barrier, failure is
        // an unknown outcome. The complete durable marker remains reader-visible.
        if let Some(hook) = fault
            && let Some(error) =
                hook.inject_error(PublicationBoundary::HeadAtomicRename, "replace active head")
        {
            if hook.simulates_process_crash() {
                stage.keep_on_drop = true;
            }
            self.suspended = true;
            return Err(CellError::unknown(
                "head replacement outcome is unknown",
                Some(error.into()),
            ));
        }
        if let Err(error) = fs::rename(&stage.path, self.cell.path("HEAD")) {
            self.suspended = true;
            return Err(CellError::unknown(
                "head replacement outcome is unknown",
                Some(CasError::io("replace active head", error).into()),
            ));
        }
        drop(stage);
        #[cfg(test)]
        if self.take_fault(FaultPoint::AfterHeadReplace) {
            self.suspended = true;
            return Err(CellError::unknown(
                "injected loss before the head barrier",
                None,
            ));
        }
        if let Some(hook) = fault
            && let Some(error) =
                hook.inject_error(PublicationBoundary::FinalDirSync, "head namespace barrier")
        {
            self.suspended = true;
            return Err(CellError::unknown(
                "head namespace barrier failed",
                Some(error.into()),
            ));
        }
        if let Err(error) = sync_directory(&self.cell.root) {
            self.suspended = true;
            return Err(CellError::unknown(
                "head namespace barrier failed",
                Some(error.into()),
            ));
        }
        // The active head is now known committed. Cleanup is not the commit
        // barrier: if marker unlink succeeds but its sync fails, readers can
        // safely see this durable head. A retained marker may require recovery.
        #[cfg(test)]
        let cleanup_pending = if self.take_fault(FaultPoint::AfterMarkerRemoval) {
            let _ = fs::remove_file(self.cell.path("RECOVERY"));
            true
        } else {
            self.cell.clear_marker_with_fault(fault).is_err()
        };
        #[cfg(not(test))]
        let cleanup_pending = self.cell.clear_marker_with_fault(fault).is_err();
        Ok(CommittedAppend {
            base,
            tip: prepared.tip,
            result: prepared.result,
            kind: prepared.kind,
            epoch: self.epoch,
            cleanup_pending,
        })
    }

    #[cfg(test)]
    fn take_fault(&mut self, point: FaultPoint) -> bool {
        if self.fault == Some(point) {
            self.fault = None;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FaultPoint {
    BeforeHeadReplace,
    AfterHeadReplace,
    AfterMarkerRemoval,
}

fn check_epoch(journal: &VerifiedJournal, fence: u64) -> Result<(), CasError> {
    if journal
        .entries()
        .last()
        .is_some_and(|entry| entry.frame().epoch.value() > u128::from(fence))
    {
        return Err(CasError::Integrity(
            "active journal epoch exceeds its writer fence",
        ));
    }
    Ok(())
}

fn encode_control<T: Serialize>(value: &T) -> Result<Vec<u8>, CasError> {
    Ok(to_jcs_bytes(value, CONTROL_BUDGET)?)
}

fn regular_present(path: &Path) -> Result<bool, CasError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(true),
        Ok(_) => Err(CasError::Integrity("cell control is not a regular file")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(CasError::io("inspect cell control", error)),
    }
}

fn require_regular(path: &Path) -> Result<(), CasError> {
    if regular_present(path)? {
        Ok(())
    } else {
        Err(CasError::Integrity("required cell control is missing"))
    }
}

fn check_directory(path: &Path) -> Result<(), CasError> {
    let metadata =
        fs::symlink_metadata(path).map_err(|e| CasError::io("inspect cell directory", e))?;
    if !metadata.file_type().is_dir() {
        return Err(CasError::Integrity("cell namespace is not a directory"));
    }
    Ok(())
}

fn sync_directory(path: &Path) -> Result<(), CasError> {
    check_directory(path)?;
    File::open(path)
        .and_then(|file| file.sync_all())
        .map_err(|e| CasError::io("sync cell namespace", e))
}

fn read_bounded(path: &Path) -> Result<Vec<u8>, CasError> {
    require_regular(path)?;
    let mut file = File::open(path).map_err(|e| CasError::io("open cell control", e))?;
    let metadata = file
        .metadata()
        .map_err(|e| CasError::io("inspect open cell control", e))?;
    if !metadata.is_file() {
        return Err(CasError::Integrity(
            "open cell control is not a regular file",
        ));
    }
    if metadata.len() > CONTROL_BUDGET.max_encoded_bytes as u64 {
        return Err(CasError::BudgetExceeded(
            "cell control exceeds encoded budget",
        ));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    Read::by_ref(&mut file)
        .take(CONTROL_BUDGET.max_encoded_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| CasError::io("read cell control", e))?;
    if bytes.len() > CONTROL_BUDGET.max_encoded_bytes {
        return Err(CasError::BudgetExceeded(
            "cell control grew beyond its byte budget",
        ));
    }
    Ok(bytes)
}

struct StagedControl {
    path: PathBuf,
    keep_on_drop: bool,
}

impl Drop for StagedControl {
    fn drop(&mut self) {
        if self.keep_on_drop {
            return;
        }
        // Only the unique name created by this operation is eligible for cleanup.
        let _ = fs::remove_file(&self.path);
    }
}

fn stage_control(root: &Path, bytes: &[u8]) -> Result<StagedControl, CasError> {
    stage_control_with_fault(root, bytes, None, None)
}

fn stage_control_with_fault(
    root: &Path,
    bytes: &[u8],
    boundaries: Option<(PublicationBoundary, PublicationBoundary)>,
    fault: Option<&BoundaryFaultHook>,
) -> Result<StagedControl, CasError> {
    if bytes.len() > CONTROL_BUDGET.max_encoded_bytes {
        return Err(CasError::BudgetExceeded(
            "cell control exceeds encoded budget",
        ));
    }
    for attempt in 0..2 {
        for _ in 0..128 {
            let sequence = STAGE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!(".cell-{}-{sequence}.part", std::process::id()));
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            options.mode(0o600);
            match options.open(&path) {
                Ok(mut file) => {
                    let mut stage = StagedControl {
                        path,
                        keep_on_drop: false,
                    };
                    if let (Some(hook), Some((write_boundary, _))) = (fault, boundaries) {
                        if let Err(err) = hook.write_staged_bytes(
                            write_boundary,
                            &mut file,
                            bytes,
                            "write staged cell control",
                        ) {
                            if hook.simulates_process_crash() {
                                stage.keep_on_drop = true;
                            }
                            return Err(err);
                        }
                    } else {
                        file.write_all(bytes)
                            .map_err(|e| CasError::io("write staged cell control", e))?;
                    }
                    if let (Some(hook), Some((_, sync_boundary))) = (fault, boundaries)
                        && let Some(err) =
                            hook.inject_error(sync_boundary, "sync staged cell control")
                    {
                        if hook.simulates_process_crash() {
                            stage.keep_on_drop = true;
                        }
                        return Err(err);
                    }
                    file.sync_all()
                        .map_err(|e| CasError::io("sync staged cell control", e))?;
                    return Ok(stage);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(CasError::io("create staged cell control", error)),
            }
        }
        // Every caller of stage_control holds the cell's exclusive LOCK_EX, so
        // orphaned `.cell-*.part` regular files in `root` left behind by prior
        // crashes under reused PIDs can be swept once before retrying.
        if attempt == 0 && sweep_stale_cell_staging(root)? > 0 {
            continue;
        }
    }
    Err(CasError::InvalidConfiguration(
        "cell staging names exhausted",
    ))
}

/// Remove orphaned `.cell-*.part` regular files in the cell root directory.
/// Must only be invoked while holding the cell's exclusive `LOCK_EX`.
/// Never touches `objects/`, symlinks, or any permanent cell control file.
fn sweep_stale_cell_staging(root: &Path) -> Result<usize, CasError> {
    let mut removed = 0usize;
    let entries = fs::read_dir(root).map_err(|e| CasError::io("scan cell staging files", e))?;
    for entry in entries {
        let entry = entry.map_err(|e| CasError::io("read cell directory entry", e))?;
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if !name_str.starts_with(".cell-") || !name_str.ends_with(".part") {
            continue;
        }
        let path = entry.path();
        if let Ok(meta) = fs::symlink_metadata(&path)
            && meta.file_type().is_file()
            && fs::remove_file(&path).is_ok()
        {
            removed += 1;
        }
    }
    if removed > 0 {
        let _ = sync_directory(root);
    }
    Ok(removed)
}

#[derive(Debug)]
pub enum CellError {
    Storage(CasError),
    Journal(JournalError),
    Authority(AuthorityError),
    Obligation(ObligationError),
    /// Cancellation/deadline interruption before publishing the prepared record.
    /// Immutable candidate objects may exist; no recovery is required.
    PrePublicationAborted {
        reason: &'static str,
    },
    OutcomeUnknown {
        reason: &'static str,
        source: Option<Box<CellError>>,
    },
}

impl CellError {
    fn unknown(reason: &'static str, source: Option<CellError>) -> Self {
        Self::OutcomeUnknown {
            reason,
            source: source.map(Box::new),
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Storage(error) => error.code(),
            Self::Journal(error) => error.code(),
            Self::Authority(error) => error.code(),
            Self::Obligation(error) => error.code(),
            Self::PrePublicationAborted { .. } => FQUARRY_REF_532,
            Self::OutcomeUnknown { .. } => FQUARRY_REF_310,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Storage(error) => error.exit_code(),
            Self::Journal(error) => error.exit_code(),
            Self::Authority(error) => error.exit_code(),
            Self::Obligation(error) => error.exit_code(),
            Self::PrePublicationAborted { .. } => 5,
            Self::OutcomeUnknown { .. } => 9,
        }
    }
}

impl From<CasError> for CellError {
    fn from(value: CasError) -> Self {
        Self::Storage(value)
    }
}
impl From<AuthorityError> for CellError {
    fn from(value: AuthorityError) -> Self {
        Self::Authority(value)
    }
}
impl From<ObligationError> for CellError {
    fn from(value: ObligationError) -> Self {
        Self::Obligation(value)
    }
}
impl From<JournalError> for CellError {
    fn from(value: JournalError) -> Self {
        Self::Journal(value)
    }
}
impl From<EffectError> for CellError {
    fn from(value: EffectError) -> Self {
        Self::Journal(JournalError::Effect(value))
    }
}
impl From<WireError> for CellError {
    fn from(value: WireError) -> Self {
        Self::Storage(CasError::Wire(value))
    }
}

impl fmt::Display for CellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(error) => error.fmt(f),
            Self::Journal(error) => error.fmt(f),
            Self::Authority(error) => error.fmt(f),
            Self::Obligation(error) => error.fmt(f),
            Self::PrePublicationAborted { reason } => {
                write!(f, "{} (exit 5): {reason}", FQUARRY_REF_532)
            }
            Self::OutcomeUnknown { reason, source } => {
                write!(f, "{} (exit 9): {reason}", FQUARRY_REF_310)?;
                if let Some(source) = source {
                    write!(f, "; {source}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for CellError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            Self::Journal(error) => Some(error),
            Self::Authority(error) => Some(error),
            Self::Obligation(error) => Some(error),
            Self::PrePublicationAborted { .. } => None,
            Self::OutcomeUnknown { source, .. } => source.as_deref().map(|e| e as _),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effect::{EffectIdentity, EffectPhase};
    use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, SimRunId, SimWorldId};

    fn context() -> JournalContext {
        JournalContext::new(
            "test-cell",
            SimRunId::new("run-1").unwrap(),
            SimWorldId::new("world-1").unwrap(),
            EvidenceCutId::new("cut-1").unwrap(),
        )
        .unwrap()
    }

    fn request(occurrence: &str) -> EffectRequest {
        EffectRequest::new(
            EffectIdentity {
                occurrence: OccurrenceId::new(occurrence).unwrap(),
                effect: DomainEffectKey::new("shipment-1").unwrap(),
                transition: EffectTransitionKey::new("ticket-1").unwrap(),
                phase: EffectPhase::Fulfilled,
                predecessor: None,
            },
            br#"{"quantity":"20","unit":"dry-short-ton"}"#,
            DecodeBudget::standard(),
        )
        .unwrap()
    }

    fn cell(temp: &tempfile::TempDir) -> Cell {
        Cell::open(
            temp.path().join("cell"),
            context(),
            JournalLimits::default(),
        )
        .unwrap()
    }

    fn admit(_: &VerifiedJournal, _: &EffectRequest) -> Result<FrameDisposition, JournalError> {
        Ok(FrameDisposition::Committed)
    }

    #[test]
    fn cancellation_during_admission_stops_after_staging_without_publishing() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        let command = request("attempt-1");
        let head_before = fs::read(cell.path("HEAD")).unwrap();
        let canceled = std::cell::Cell::new(false);
        let error = writer
            .commit_guarded_with_checkpoint(
                None,
                &command,
                |_, _| Ok(()),
                |_, _| {
                    canceled.set(true);
                    Ok(FrameDisposition::Committed)
                },
                || {
                    assert!(canceled.get());
                    assert_eq!(fs::read(cell.path("HEAD")).unwrap(), head_before);
                    assert!(!regular_present(&cell.path("RECOVERY")).unwrap());
                    assert!(fs::read_dir(cell.path("objects")).unwrap().next().is_some());
                    Err(CellError::PrePublicationAborted {
                        reason: "cancellation arrived during admission",
                    })
                },
            )
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
        assert!(!writer.is_suspended());
        assert!(!regular_present(&cell.path("RECOVERY")).unwrap());
        assert!(cell.read().unwrap().entries().is_empty());
        assert_eq!(
            cell.status_guarded(&command.identity().occurrence, |_| Ok(()))
                .unwrap(),
            None
        );

        // No recovery or new occurrence is needed. The same fenced writer can
        // publish once, and its stored receipt survives a later canceled retry.
        let committed = writer.commit(None, &command, admit).unwrap();
        let retry = writer
            .commit_guarded_with_checkpoint(
                None,
                &command,
                |_, _| Ok(()),
                |_, _| panic!("exact retry must not readmit"),
                || panic!("a completed occurrence must not be canceled retroactively"),
            )
            .unwrap();
        assert_eq!(retry.kind, AppendKind::ExactRetry);
        assert_eq!(retry.result, committed.result);
        assert_eq!(retry.tip, committed.tip);
        assert_eq!(cell.read().unwrap().entries().len(), 1);
    }

    #[test]
    fn interruption_before_replace_recovers_old_head_without_applying_effect() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::BeforeHeadReplace);
        let error = writer
            .commit(None, &request("attempt-1"), admit)
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-235", 5));
        assert!(writer.is_suspended());
        assert_eq!(cell.read().unwrap_err().exit_code(), 9);
        let reopened = Cell::open_for_recovery(
            temp.path().join("cell"),
            context(),
            JournalLimits::default(),
        )
        .unwrap();
        let occurrence = OccurrenceId::new("attempt-1").unwrap();
        let recovery = reopened
            .recover_occurrence_guarded(&occurrence, |journal| {
                assert!(journal.entries().is_empty());
                Ok(())
            })
            .unwrap();
        assert_eq!(recovery.selection, RecoverySelection::OldHead);
        assert_eq!(recovery.tip, None);
        assert_eq!(recovery.result, None);
        assert_eq!(recovery.occurrence.as_ref(), Some(&occurrence));
        let repeated = reopened
            .recover_occurrence_guarded(&occurrence, |_| Ok(()))
            .unwrap();
        assert_eq!(repeated.selection, RecoverySelection::NoPending);
        assert_eq!(repeated.occurrence.as_ref(), Some(&occurrence));
        assert_eq!(repeated.result, None);
        assert_eq!(cell.read().unwrap().entries().len(), 0);
        assert_eq!(
            writer
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        let mut fresh = cell.claim_writer().unwrap();
        let committed = fresh.commit(None, &request("attempt-1"), admit).unwrap();
        assert_eq!(committed.kind, AppendKind::Original);
        assert_eq!(cell.read().unwrap().entries().len(), 1);
    }

    #[test]
    fn loss_after_replace_hides_head_until_explicit_candidate_recovery() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::AfterHeadReplace);
        let checkpoints = std::cell::Cell::new(0);
        let error = writer
            .commit_guarded_with_checkpoint(
                None,
                &request("attempt-1"),
                |_, _| Ok(()),
                |journal, request| admit(journal, request).map_err(CellError::from),
                || {
                    checkpoints.set(checkpoints.get() + 1);
                    Ok(())
                },
            )
            .unwrap_err();
        assert_eq!(checkpoints.get(), 1);
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-310", 9));
        assert!(writer.is_suspended());
        let reopened = Cell::open_for_recovery(
            temp.path().join("cell"),
            context(),
            JournalLimits::default(),
        )
        .unwrap();
        assert_eq!(reopened.read().unwrap_err().exit_code(), 9);
        assert_eq!(reopened.claim_writer().unwrap_err().exit_code(), 9);
        let occurrence = OccurrenceId::new("attempt-1").unwrap();
        let recovery = reopened
            .recover_occurrence_guarded(&occurrence, |journal| {
                journal.effect_index().preflight(&request("attempt-1"))?;
                Ok(())
            })
            .unwrap();
        assert_eq!(recovery.selection, RecoverySelection::CandidateHead);
        assert_eq!(
            recovery.occurrence,
            Some(OccurrenceId::new("attempt-1").unwrap())
        );
        assert!(recovery.result.is_some());
        assert_eq!(reopened.read().unwrap().entries().len(), 1);
        let repeated = reopened
            .recover_occurrence_guarded(&occurrence, |_| Ok(()))
            .unwrap();
        assert_eq!(repeated.selection, RecoverySelection::NoPending);
        assert_eq!(repeated.result, recovery.result);
        assert_eq!(repeated.tip, recovery.tip);
        assert_eq!(
            writer
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        let mut fresh = reopened.claim_writer().unwrap();
        let retry = fresh
            .commit(None, &request("attempt-1"), |_, _| {
                panic!("retry admission")
            })
            .unwrap();
        assert_eq!(retry.kind, AppendKind::ExactRetry);
        assert_eq!(Some(retry.result), recovery.result);
        assert_eq!(reopened.read().unwrap().entries().len(), 1);
    }

    #[test]
    fn recovery_guard_is_exclusive_and_precedes_occurrence_disclosure_and_repair() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::AfterHeadReplace);
        assert_eq!(
            writer
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        let controls = ["HEAD", "FENCE", "CONTEXT", "RECOVERY"];
        let before = controls.map(|name| fs::read(cell.path(name)).unwrap());
        let wrong = OccurrenceId::new("another-occurrence").unwrap();
        let error = cell
            .recover_with_guard_and_barrier(
                Some(&wrong),
                |journal| {
                    assert_eq!(journal.entries().len(), 1);
                    let contender = File::open(cell.path("LOCK")).unwrap();
                    assert!(matches!(
                        contender.try_lock_shared(),
                        Err(fs::TryLockError::WouldBlock)
                    ));
                    Err(AuthorityError::ScopeUnavailable.into())
                },
                |_| panic!("denied recovery must not reach its publication barrier"),
            )
            .unwrap_err();
        // Access denial wins over the wrong-occurrence distinction.
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-307", 7));
        assert_eq!(
            controls.map(|name| fs::read(cell.path(name)).unwrap()),
            before
        );
        assert_eq!(cell.read().unwrap_err().exit_code(), 9);
        assert_eq!(cell.claim_writer().unwrap_err().exit_code(), 9);
    }

    #[test]
    fn recovery_rejects_rekeying_and_a_guarded_fingerprint_conflict() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let command = request("attempt-1");
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::AfterHeadReplace);
        assert_eq!(
            writer
                .commit(None, &command, admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        let marker = fs::read(cell.path("RECOVERY")).unwrap();
        let head = fs::read(cell.path("HEAD")).unwrap();
        let fence = fs::read(cell.path("FENCE")).unwrap();
        let wrong = OccurrenceId::new("new-attempt").unwrap();
        let error = cell
            .recover_occurrence_guarded(&wrong, |_| Ok(()))
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
        let changed = EffectRequest::new(
            command.identity().clone(),
            br#"{"quantity":"21","unit":"dry-short-ton"}"#,
            DecodeBudget::standard(),
        )
        .unwrap();
        let error = cell
            .recover_occurrence_guarded(&command.identity().occurrence, |journal| {
                journal.effect_index().preflight(&changed)?;
                Ok(())
            })
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
        assert_eq!(fs::read(cell.path("RECOVERY")).unwrap(), marker);
        assert_eq!(fs::read(cell.path("HEAD")).unwrap(), head);
        assert_eq!(fs::read(cell.path("FENCE")).unwrap(), fence);
        let recovered = cell
            .recover_occurrence_guarded(&command.identity().occurrence, |journal| {
                journal.effect_index().preflight(&command)?;
                Ok(())
            })
            .unwrap();
        assert_eq!(recovered.selection, RecoverySelection::CandidateHead);
        assert!(recovered.result.is_some());
        assert_eq!(cell.read().unwrap().entries().len(), 1);
        assert_eq!(fs::read(cell.path("HEAD")).unwrap(), head);
        assert_eq!(fs::read(cell.path("FENCE")).unwrap(), fence);
    }

    #[test]
    fn marker_removal_sync_failure_reports_known_committed_head() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::AfterMarkerRemoval);
        let committed = writer.commit(None, &request("attempt-1"), admit).unwrap();
        assert!(committed.cleanup_pending);
        assert!(!writer.is_suspended());
        assert_eq!(cell.read().unwrap().tip(), Some(&committed.tip));
        let recovery = cell.recover().unwrap();
        assert_eq!(recovery.selection, RecoverySelection::NoPending);
        assert!(!recovery.cleanup_pending);
        assert_eq!(recovery.tip, Some(committed.tip));
    }

    #[test]
    fn forged_marker_cannot_adopt_an_unrelated_valid_candidate() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::AfterHeadReplace);
        assert_eq!(
            writer
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        let mut marker: RecoveryDisk = cell.read_control("RECOVERY").unwrap();
        marker.occurrence = OccurrenceId::new("different-attempt").unwrap();
        // The test owns this synthetic corruption; recovery must retain the marker.
        fs::write(cell.path("RECOVERY"), encode_control(&marker).unwrap()).unwrap();
        let error = cell.recover().unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
        assert_eq!(cell.read().unwrap_err().exit_code(), 9);
    }

    #[test]
    fn pending_recovery_io_failure_keeps_outcome_unknown_and_marker_present() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        writer.fault = Some(FaultPoint::AfterHeadReplace);
        assert_eq!(
            writer
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        let error = cell
            .recover_with_barrier(|_| {
                Err(CasError::io(
                    "injected recovery namespace barrier",
                    io::Error::other("test interruption"),
                ))
            })
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-310", 9));
        assert!(regular_present(&cell.path("RECOVERY")).unwrap());
        assert_eq!(cell.read().unwrap_err().exit_code(), 9);
        assert_eq!(cell.claim_writer().unwrap_err().exit_code(), 9);
        let recovery = cell.recover().unwrap();
        assert_eq!(recovery.selection, RecoverySelection::CandidateHead);
        assert_eq!(
            recovery.occurrence,
            Some(OccurrenceId::new("attempt-1").unwrap())
        );
        assert!(recovery.result.is_some());
        assert_eq!(cell.read().unwrap().entries().len(), 1);
    }

    #[test]
    fn recovery_io_without_pending_commit_remains_an_operational_error() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let error = cell
            .recover_with_barrier(|_| {
                Err(CasError::io(
                    "injected recovery namespace barrier",
                    io::Error::other("test interruption"),
                ))
            })
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-235", 5));
        assert!(!regular_present(&cell.path("RECOVERY")).unwrap());
        assert!(cell.read().unwrap().entries().is_empty());
    }

    #[test]
    fn old_head_recovery_rejects_a_marker_for_an_existing_occurrence() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        let committed = writer.commit(None, &request("attempt-1"), admit).unwrap();
        writer.fault = Some(FaultPoint::BeforeHeadReplace);
        let error = writer
            .commit(Some(&committed.tip), &request("attempt-2"), |_, _| {
                panic!("alias admission")
            })
            .unwrap_err();
        assert_eq!(error.exit_code(), 5);
        let mut marker: RecoveryDisk = cell.read_control("RECOVERY").unwrap();
        marker.occurrence = OccurrenceId::new("attempt-1").unwrap();
        fs::write(cell.path("RECOVERY"), encode_control(&marker).unwrap()).unwrap();
        let error = cell.recover().unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
        assert!(regular_present(&cell.path("RECOVERY")).unwrap());
        assert_eq!(cell.read().unwrap_err().exit_code(), 9);
    }

    #[test]
    fn loss_of_all_commit_controls_cannot_reinitialize_an_old_cell() {
        for preserve_lock in [true, false] {
            let temp = tempfile::tempdir().unwrap();
            let cell = cell(&temp);
            let mut writer = cell.claim_writer().unwrap();
            writer.commit(None, &request("attempt-1"), admit).unwrap();
            for name in ["CONTEXT", "HEAD", "FENCE"] {
                fs::rename(cell.path(name), cell.path(&format!("{name}.quarantined"))).unwrap();
            }
            if !preserve_lock {
                fs::rename(cell.path("LOCK"), cell.path("LOCK.quarantined")).unwrap();
            }
            let error = Cell::open(&cell.root, context(), JournalLimits::default()).unwrap_err();
            assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
            assert!(regular_present(&cell.path("LOCK")).unwrap());
            for name in ["CONTEXT", "HEAD", "FENCE"] {
                assert!(!regular_present(&cell.path(name)).unwrap());
            }
            assert_eq!(cell.read().unwrap_err().code(), "FQUARRY-REF-232");
        }
    }

    #[test]
    fn reentrant_cell_lock_fails_closed_instead_of_deadlocking() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let cell_for_cb =
            Cell::open_existing(cell.root.clone(), context(), JournalLimits::default()).unwrap();
        let mut writer = cell.claim_writer().unwrap();
        let mut callback_ran = false;
        let outcome = writer
            .commit(None, &request("attempt-reentrant"), |_, _| {
                callback_ran = true;
                let err = cell_for_cb.read().unwrap_err();
                assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-235", 5));
                Ok(FrameDisposition::Refused)
            })
            .unwrap();
        assert!(callback_ran);
        assert_eq!(outcome.result.disposition, FrameDisposition::Refused);
        // Lock must have been released cleanly so subsequent operations succeed.
        assert_eq!(cell.read().unwrap().entries().len(), 1);
    }

    #[test]
    fn reappearing_recovery_marker_after_fence_advance_recovers_when_candidate_is_on_chain() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer1 = cell.claim_writer().unwrap();
        writer1.fault = Some(FaultPoint::AfterHeadReplace);
        assert_eq!(
            writer1
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .exit_code(),
            9
        );
        // Save the valid epoch-1 RECOVERY marker as if a crash re-exposed it after unlink.
        let saved_marker = fs::read(cell.path("RECOVERY")).unwrap();
        let rec1 = cell.recover().unwrap();
        assert_eq!(rec1.selection, RecoverySelection::CandidateHead);
        let tip1 = rec1.tip.unwrap();
        // A later writer advances FENCE to epoch 2 and commits a second transition.
        let mut writer2 = cell.claim_writer().unwrap();
        let mut req2_id = request("attempt-2").identity().clone();
        req2_id.effect = fquarry_core::ids::DomainEffectKey::new("effect-2").unwrap();
        req2_id.transition = fquarry_core::ids::EffectTransitionKey::new("transition-2").unwrap();
        let req2 = EffectRequest::new(
            req2_id,
            br#"{"quantity":"10","unit":"dry-short-ton"}"#,
            DecodeBudget::standard(),
        )
        .unwrap();
        let committed2 = writer2.commit(Some(&tip1), &req2, admit).unwrap();
        // Crash re-exposes the stale epoch-1 RECOVERY marker while FENCE=2 and HEAD=tip2.
        fs::write(cell.path("RECOVERY"), &saved_marker).unwrap();
        let rec2 = cell.recover().unwrap();
        assert_eq!(rec2.selection, RecoverySelection::CandidateHead);
        assert_eq!(rec2.tip, Some(committed2.tip));
        assert_eq!(cell.read().unwrap().entries().len(), 2);

        // Negative control: a marker whose epoch EXCEEDS the fence MUST still fail closed (REF-232, exit 8).
        let mut future_marker: RecoveryDisk = serde_json::from_slice(&saved_marker).unwrap();
        future_marker.epoch = ExactU128(99);
        fs::write(
            cell.path("RECOVERY"),
            encode_control(&future_marker).unwrap(),
        )
        .unwrap();
        let err = cell.recover().unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-232", 8));
    }

    #[test]
    fn fence_sync_failure_blocks_unsynced_epoch_until_recovery_seals_barrier() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer1 = cell.claim_writer().unwrap();
        assert_eq!(writer1.epoch(), 1);

        // Inject a directory-fsync failure right after FENCE=2 is renamed in RAM.
        let err = cell
            .claim_writer_with_barrier(|_| {
                Err(CasError::io(
                    "injected fence namespace barrier failure",
                    io::Error::other("power loss before dir sync"),
                ))
            })
            .unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-310", 9));
        assert!(regular_present(&cell.path("FENCE_RECOVERY")).unwrap());

        // Live readers, old writer commits, and new claims MUST fail closed with
        // REF-310 (exit 9) instead of exposing an unsynced FENCE=2 as REF-231!
        let read_err = cell.read().unwrap_err();
        assert_eq!(
            (read_err.code(), read_err.exit_code()),
            ("FQUARRY-REF-310", 9)
        );
        let commit_err = writer1
            .commit(None, &request("attempt-1"), admit)
            .unwrap_err();
        assert_eq!(
            (commit_err.code(), commit_err.exit_code()),
            ("FQUARRY-REF-310", 9)
        );
        let claim_err = cell.claim_writer().unwrap_err();
        assert_eq!(
            (claim_err.code(), claim_err.exit_code()),
            ("FQUARRY-REF-310", 9)
        );

        // Reopening permits explicit recovery without discarding FENCE_RECOVERY.
        let reopened = Cell::open(cell.root.clone(), context(), JournalLimits::default()).unwrap();
        assert_eq!(reopened.read().unwrap_err().code(), "FQUARRY-REF-310");

        // Negative control: forged FENCE_RECOVERY whose endpoints exclude FENCE=2 refuses REF-232.
        let saved = fs::read(cell.path("FENCE_RECOVERY")).unwrap();
        let forged = FenceRecoveryDisk::new(9, 10);
        fs::write(
            cell.path("FENCE_RECOVERY"),
            encode_control(&forged).unwrap(),
        )
        .unwrap();
        let forged_err = reopened.recover().unwrap_err();
        assert_eq!(
            (forged_err.code(), forged_err.exit_code()),
            ("FQUARRY-REF-232", 8)
        );
        assert!(regular_present(&cell.path("FENCE_RECOVERY")).unwrap());

        // Valid FENCE_RECOVERY seals FENCE=2 durably and clears the barrier.
        fs::write(cell.path("FENCE_RECOVERY"), &saved).unwrap();
        let rec = reopened.recover().unwrap();
        assert_eq!(rec.selection, RecoverySelection::NoPending);
        assert!(!rec.cleanup_pending);
        assert!(!regular_present(&cell.path("FENCE_RECOVERY")).unwrap());

        // After recovery, epoch 2 is durable, old writer1 is cleanly fenced out (REF-231),
        // and the next claim advances monotonically to epoch 3.
        assert_eq!(
            writer1
                .commit(None, &request("attempt-1"), admit)
                .unwrap_err()
                .code(),
            "FQUARRY-REF-231"
        );
        let writer3 = reopened.claim_writer().unwrap();
        assert_eq!(writer3.epoch(), 3);
    }

    #[test]
    fn stale_cell_part_files_beyond_128_are_swept_and_never_exhaust_staging() {
        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let pid = std::process::id();
        let base_seq = STAGE_SEQUENCE.load(Ordering::Relaxed);
        // Plant 300 orphaned `.cell-<pid>-<seq>.part` files covering the next 300
        // sequence slots (well past the 128-slot probe window even under parallel tests).
        for offset in 0..300u64 {
            let orphan = cell
                .root
                .join(format!(".cell-{pid}-{}.part", base_seq + offset));
            fs::write(&orphan, b"truncated crash staging bytes").unwrap();
        }
        // Staging a new writer claim sweeps the orphaned `.cell-*.part` files under
        // LOCK_EX instead of permanently failing with "cell staging names exhausted".
        let mut writer = cell.claim_writer().unwrap();
        let committed = writer
            .commit(None, &request("attempt-after-sweep"), admit)
            .unwrap();
        assert_eq!(committed.tip.sequence(), 0);
        let remaining_parts = fs::read_dir(&cell.root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| {
                let n = e.file_name();
                let s = n.to_string_lossy();
                s.starts_with(".cell-") && s.ends_with(".part")
            })
            .count();
        assert_eq!(
            remaining_parts, 0,
            "all orphaned .cell-*.part files must be swept"
        );
    }

    #[cfg(unix)]
    #[test]
    fn read_only_open_and_read_succeed_on_read_only_cell_directory_and_lock() {
        use std::os::unix::fs::PermissionsExt;

        struct RestorePerms {
            dir: PathBuf,
            lock: PathBuf,
        }
        impl Drop for RestorePerms {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o700));
                let _ = fs::set_permissions(&self.lock, fs::Permissions::from_mode(0o600));
            }
        }

        let temp = tempfile::tempdir().unwrap();
        let cell = cell(&temp);
        let mut writer = cell.claim_writer().unwrap();
        let committed = writer.commit(None, &request("attempt-ro"), admit).unwrap();

        let lock_path = cell.path("LOCK");
        let _restore = RestorePerms {
            dir: cell.root.clone(),
            lock: lock_path.clone(),
        };
        fs::set_permissions(&lock_path, fs::Permissions::from_mode(0o444)).unwrap();
        fs::set_permissions(&cell.root, fs::Permissions::from_mode(0o555)).unwrap();

        let ro_cell =
            Cell::open_existing(cell.root.clone(), context(), JournalLimits::default()).unwrap();
        let verified = ro_cell.read().unwrap();
        assert_eq!(verified.tip(), Some(&committed.tip));
        assert_eq!(verified.entries().len(), 1);
    }
}
