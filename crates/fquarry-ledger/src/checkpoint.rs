//! Checkpoints of a cell, pinned cuts and the removal of what nothing names any more (BD-059, §13.4).
//!
//! A checkpoint stores what a replay up to a witnessed head has given, so that a reader needs only the
//! records after that head. It does not shorten the journal. No frame and no body is ever removed, a
//! writer still replays from genesis, and a read from a checkpoint has its own type, because the records
//! before the checkpoint are not in it.
//!
//! The control file ROOTS names the current checkpoint and the pins. Objects are written first and ROOTS
//! last, so an interrupted checkpoint leaves only objects that nothing names.

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::VerifyingKey;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::backend::Listing;
use crate::cell::{Cell, CellError};
use crate::effect::{EffectIndex, StoredIndex};
use crate::journal::{JournalEntry, JournalError, JournalTip, ReplayBase, VerifiedJournal};
use crate::replay::budget::{ReplayBudgetError, ReplayFault};
use crate::replay::interpret::InterpretationSpec;
use crate::witness::{JournalTerminal, ReplayContext, WitnessCheckpoint, digest};
use crate::{CasError, CasStore, StoreLimits};

pub const LEDGER_CHECKPOINT_SCHEMA: &str = "fquarry.ledger-checkpoint.v1";
/// The one retention policy so far: the journal stays whole, only checkpoints that nothing names may go.
pub const KEEP_JOURNAL: &str = "fquarry.retention.keep-journal.v1";
/// ROOTS is a small control file like HEAD. This many pins fit into its decode budget.
pub const MAX_PINS: usize = 12;

const ROOTS: &str = "ROOTS";
const ROOTS_SCHEMA: &str = "fquarry.cell-roots.v1";
const SNAPSHOT_SCHEMA: &str = "fquarry.ledger-snapshot.v1";
const RECORD_BUDGET: DecodeBudget = DecodeBudget::new(64 * 1024, 64 * 1024, 8, 64);
/// 4,096 frames give at most 57,344 keys in the effect index.
const SNAPSHOT_BUDGET: DecodeBudget =
    DecodeBudget::new(8 * 1024 * 1024, 16 * 1024 * 1024, 8, 65_536);

/// §13.4 `LedgerCheckpoint`. Every reference is the digest of an object in the cell's own store, or of a
/// part of the snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerCheckpoint {
    pub schema: String,
    pub context: ReplayContext,
    /// The witness checkpoint that names `head`.
    pub anchor: WireDigest,
    pub head: JournalTerminal,
    /// The writer epoch of the frame at `head`.
    pub epoch: ExactU128,
    pub interpretation: WireDigest,
    pub snapshot: WireDigest,
    /// The part of the snapshot that answers a retry.
    pub exact_effect_index: WireDigest,
    /// The part of the snapshot that lists every frame and body up to `head`.
    pub reachability: WireDigest,
    pub retention: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema: String,
    effect_index: StoredIndex,
    reachable: BTreeSet<WireDigest>,
}

/// A cut that somebody still reads, and the checkpoint that was current when it was pinned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub head: JournalTerminal,
    pub checkpoint: Option<WireDigest>,
}

/// What a cell keeps besides its journal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellRoots {
    pub schema: String,
    pub checkpoint: Option<WireDigest>,
    pub pins: BTreeMap<String, Pin>,
}

/// What a checkpoint has to match. The reader brings both; neither is taken from the cell.
#[derive(Clone, Copy, Debug)]
pub struct CheckpointTrust<'a> {
    pub witness: &'a VerifyingKey,
    pub interpretation: &'a InterpretationSpec,
}

impl CheckpointTrust<'_> {
    fn interpretation(&self) -> Result<WireDigest, CellError> {
        self.interpretation.validate().map_err(|reason| {
            JournalError::from(ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                reason,
            ))
        })?;
        Ok(self.interpretation.digest()?)
    }
}

/// A head that was read from a checkpoint. It has no `entries()`: whoever folds the journal from genesis
/// needs `Cell::read`.
#[derive(Clone, Debug)]
pub struct CheckpointRead {
    reference: WireDigest,
    checkpoint: LedgerCheckpoint,
    tip: JournalTip,
    tail: Vec<JournalEntry>,
    index: EffectIndex,
}

impl CheckpointRead {
    pub fn reference(&self) -> &WireDigest {
        &self.reference
    }

    pub fn checkpoint(&self) -> &LedgerCheckpoint {
        &self.checkpoint
    }

    pub fn tip(&self) -> &JournalTip {
        &self.tip
    }

    /// The records after the checkpoint, up to `tip`.
    pub fn tail(&self) -> &[JournalEntry] {
        &self.tail
    }

    /// The disposition of every occurrence up to `tip`, including those before the checkpoint.
    pub fn effect_index(&self) -> &EffectIndex {
        &self.index
    }
}

/// What `Cell::collect` has removed, or would remove.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collection {
    /// Each object that nothing names, with its size in bytes.
    pub objects: BTreeMap<WireDigest, u64>,
    /// How many staging files of interrupted puts.
    pub staged: usize,
    /// How many names that no version of this store writes. They stay.
    pub foreign: usize,
}

impl From<&Listing> for Collection {
    fn from(listed: &Listing) -> Self {
        Self {
            objects: listed.objects.clone(),
            staged: listed.staged.len(),
            foreign: listed.foreign,
        }
    }
}

impl Cell {
    pub fn roots(&self) -> Result<CellRoots, CellError> {
        let _guard = self.lock(false)?;
        self.head_locked()?;
        self.roots_locked()
    }

    /// Replay the journal up to the head that `anchor` names, store the result and make it the current
    /// checkpoint. The same request again gives the same checkpoint. Writers wait meanwhile, but no epoch
    /// is claimed and the head does not move.
    ///
    /// The witness has signed the head. It has not seen the snapshot: `audit_checkpoints` compares that
    /// with the journal.
    pub fn checkpoint(
        &self,
        anchor: &WitnessCheckpoint,
        trust: &CheckpointTrust<'_>,
    ) -> Result<WireDigest, CellError> {
        let interpretation = trust.interpretation()?;
        let head =
            anchor
                .verified_terminal(trust.witness)?
                .ok_or(CasError::InvalidConfiguration(
                    "an empty journal has nothing to checkpoint",
                ))?;
        let _guard = self.lock(true)?;
        let (_, _, active) = self.active_locked()?;
        let folded = self.fold(&active, &head)?;
        let store = self.checkpoint_store()?;
        let mut roots = self.roots_locked()?;
        if let Some(current) = &roots.checkpoint
            && self
                .load_checkpoint(&store, current)?
                .0
                .head
                .tip()?
                .sequence()
                > head.sequence()
        {
            return Err(
                CasError::ContextMismatch("the current checkpoint is newer than this one").into(),
            );
        }
        let anchor_bytes = to_jcs_bytes(anchor, RECORD_BUDGET)?;
        let (own, snapshot) = describe(&folded, digest(&anchor_bytes), interpretation)?;
        store.put_journal_object(&anchor_bytes)?;
        store.put_journal_object(&snapshot)?;
        let reference = store.put_journal_object(&to_jcs_bytes(&own, RECORD_BUDGET)?)?;
        roots.checkpoint = Some(reference.clone());
        self.replace_control(ROOTS, &roots)?;
        Ok(reference)
    }

    /// Read the active head, or the head of a pin, from its checkpoint and the records after it. `None`
    /// means that no checkpoint covers it; `read` and `read_cut` replay from genesis.
    ///
    /// The records before the checkpoint are not looked at. `audit_checkpoints` and every writer do that.
    pub fn read_from_checkpoint(
        &self,
        pin: Option<&str>,
        trust: &CheckpointTrust<'_>,
    ) -> Result<Option<CheckpointRead>, CellError> {
        let interpretation = trust.interpretation()?;
        let _guard = self.lock(false)?;
        let (active, fence) = self.head_locked()?;
        let mut roots = self.roots_locked()?;
        let (tip, reference) = match pin {
            None => (active, roots.checkpoint),
            Some(name) => {
                let own = roots
                    .pins
                    .remove(name)
                    .ok_or(CasError::ContextMismatch("no pin has this name"))?;
                (Some(own.head.tip()?), own.checkpoint)
            }
        };
        let Some(reference) = reference else {
            return Ok(None);
        };
        let tip = tip.ok_or(CasError::Integrity("a checkpoint is ahead of its journal"))?;
        let store = self.checkpoint_store()?;
        let (checkpoint, anchor) = self.load_checkpoint(&store, &reference)?;
        anchor.verified_terminal(trust.witness)?;
        if checkpoint.interpretation != interpretation {
            return Err(CasError::ContextMismatch("checkpoint interpretation").into());
        }
        let snapshot: Snapshot = load(&store, &checkpoint.snapshot, SNAPSHOT_BUDGET)?;
        if snapshot.schema != SNAPSHOT_SCHEMA
            || digest_of(&snapshot.effect_index)? != checkpoint.exact_effect_index
            || digest_of(&snapshot.reachable)? != checkpoint.reachability
        {
            return Err(CasError::Integrity("a checkpoint does not describe its snapshot").into());
        }
        let epoch = u64::try_from(checkpoint.epoch.value())
            .map_err(|_| CasError::Integrity("checkpoint epoch exceeds u64"))?;
        let max = self.journal().limits().max_frames;
        let base = ReplayBase {
            head: checkpoint.head.tip()?,
            epoch,
            index: EffectIndex::from_stored(snapshot.effect_index, max, max)?,
        };
        let (tail, index) = self.journal().verify_after(self.context(), base, &tip)?;
        let newest = tail
            .last()
            .map_or(checkpoint.epoch, |own| own.frame().epoch);
        if newest.value() > u128::from(fence) {
            return Err(
                CasError::Integrity("active journal epoch exceeds its writer fence").into(),
            );
        }
        Ok(Some(CheckpointRead {
            reference,
            checkpoint,
            tip,
            tail,
            index,
        }))
    }

    /// Keep the cut at `head` until `release`. If the current checkpoint covers the cut, the pin keeps it
    /// too, also after a newer one has replaced it. A name stands for one head at a time.
    pub fn pin(&self, name: &str, head: &JournalTip) -> Result<(), CellError> {
        if name.is_empty()
            || name.len() > 128
            || name.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(CasError::InvalidConfiguration("invalid pin name").into());
        }
        let _guard = self.lock(true)?;
        let (_, _, active) = self.active_locked()?;
        require_held(&active, head)?;
        let mut roots = self.roots_locked()?;
        let head_disk = JournalTerminal::from(head);
        match roots.pins.get(name) {
            Some(own) if own.head != head_disk => {
                return Err(CasError::ContextMismatch("this pin holds another head").into());
            }
            Some(_) => {}
            None if roots.pins.len() >= MAX_PINS => {
                return Err(CasError::BudgetExceeded("a cell has no room for another pin").into());
            }
            None => {
                let checkpoint = match &roots.checkpoint {
                    Some(current) => {
                        let (own, _) = self.load_checkpoint(&self.checkpoint_store()?, current)?;
                        (own.head.sequence <= head_disk.sequence).then(|| current.clone())
                    }
                    None => None,
                };
                let own = Pin {
                    head: head_disk,
                    checkpoint,
                };
                roots.pins.insert(name.to_owned(), own);
            }
        }
        self.replace_control(ROOTS, &roots)
    }

    /// Give up a pin. `false` means that there was none, for instance because an earlier call has removed
    /// it whose outcome was unknown.
    pub fn release(&self, name: &str) -> Result<bool, CellError> {
        let _guard = self.lock(true)?;
        self.head_locked()?;
        let mut roots = self.roots_locked()?;
        let found = roots.pins.remove(name).is_some();
        self.replace_control(ROOTS, &roots)?;
        Ok(found)
    }

    /// Compare every checkpoint that the cell keeps with a replay from genesis: its statements about the
    /// journal, the snapshot with the state of every retry, and the head that its witness names. The
    /// witness's signature is checked by whoever reads from the checkpoint.
    pub fn audit_checkpoints(&self) -> Result<CellRoots, CellError> {
        let _guard = self.lock(false)?;
        let (_, _, active) = self.active_locked()?;
        self.audit_locked(&active)
    }

    /// The same under a lock that the caller holds.
    pub(crate) fn audit_locked(&self, active: &VerifiedJournal) -> Result<CellRoots, CellError> {
        let roots = self.roots_locked()?;
        let store = self.checkpoint_store()?;
        for reference in rooted(&roots) {
            let (own, _) = self.load_checkpoint(&store, reference)?;
            let folded = self.fold(active, &own.head.tip()?)?;
            let (expected, _) = describe(&folded, own.anchor.clone(), own.interpretation.clone())?;
            if own != expected {
                return Err(CasError::Integrity("a checkpoint differs from its journal").into());
            }
            store.read_journal_object(&own.snapshot, SNAPSHOT_BUDGET.max_encoded_bytes)?;
        }
        for pin in roots.pins.values() {
            require_held(active, &pin.head.tip()?)?;
        }
        Ok(roots)
    }

    /// What `collect` would remove now.
    pub fn collectable(&self) -> Result<Collection, CellError> {
        let _guard = self.lock(false)?;
        Ok(Collection::from(&self.unreferenced()?))
    }

    /// Remove the objects that neither the journal nor ROOTS names: superseded checkpoints and what
    /// interrupted publications have left. The exclusive lock keeps writers, checkpoints, pins and readers
    /// out from the first look to the last removal. If it stops halfway, it can be repeated.
    pub fn collect(&self) -> Result<Collection, CellError> {
        let _guard = self.lock(true)?;
        let listed = self.unreferenced()?;
        // An older ROOTS that came back after a power cut would name objects that are gone.
        self.settle_control_if_present(ROOTS)?;
        self.checkpoint_store()?.remove(&listed)?;
        Ok(Collection::from(&listed))
    }

    /// The caller holds the lock. Anything damaged or out of place is an error, and nothing is removed.
    fn unreferenced(&self) -> Result<Listing, CellError> {
        let (_, _, active) = self.active_locked()?;
        let roots = self.roots_locked()?;
        let store = self.checkpoint_store()?;
        let mut referenced = records(&active);
        for pin in roots.pins.values() {
            require_held(&active, &pin.head.tip()?)?;
        }
        for reference in rooted(&roots) {
            let (own, _) = self.load_checkpoint(&store, reference)?;
            require_held(&active, &own.head.tip()?)?;
            store.read_journal_object(&own.snapshot, SNAPSHOT_BUDGET.max_encoded_bytes)?;
            referenced.extend([reference.clone(), own.anchor, own.snapshot]);
        }
        Ok(store.unreferenced(&referenced)?)
    }

    fn roots_locked(&self) -> Result<CellRoots, CellError> {
        let roots = self
            .read_control_if_present(ROOTS)?
            .unwrap_or_else(|| CellRoots {
                schema: ROOTS_SCHEMA.into(),
                checkpoint: None,
                pins: BTreeMap::new(),
            });
        if roots.schema != ROOTS_SCHEMA {
            return Err(CasError::Integrity("unsupported cell roots schema").into());
        }
        Ok(roots)
    }

    /// The journal's own store with room for a snapshot.
    fn checkpoint_store(&self) -> Result<CasStore, CasError> {
        let mut limits = StoreLimits::default();
        limits.body.max_encoded_bytes = SNAPSHOT_BUDGET.max_encoded_bytes;
        CasStore::open_existing(self.root(), limits)
    }

    fn load_checkpoint(
        &self,
        store: &CasStore,
        reference: &WireDigest,
    ) -> Result<(LedgerCheckpoint, WitnessCheckpoint), CasError> {
        let own: LedgerCheckpoint = load(store, reference, RECORD_BUDGET)?;
        if own.schema != LEDGER_CHECKPOINT_SCHEMA || own.retention != KEEP_JOURNAL {
            return Err(CasError::Integrity(
                "unsupported checkpoint schema or retention policy",
            ));
        }
        if own.context != ReplayContext::from(self.context()) {
            return Err(CasError::ContextMismatch("ledger checkpoint context"));
        }
        let anchor: WitnessCheckpoint = load(store, &own.anchor, RECORD_BUDGET)?;
        if anchor.terminal.as_ref() != Some(&own.head) {
            return Err(CasError::Integrity(
                "a checkpoint's witness names another head",
            ));
        }
        Ok((own, anchor))
    }

    /// The active journal up to `head`.
    fn fold(
        &self,
        active: &VerifiedJournal,
        head: &JournalTip,
    ) -> Result<VerifiedJournal, CellError> {
        require_held(active, head)?;
        Ok(self.journal().verify(self.context(), Some(head))?)
    }
}

/// The checkpoint of a replayed journal, and the bytes of its snapshot.
fn describe(
    journal: &VerifiedJournal,
    anchor: WireDigest,
    interpretation: WireDigest,
) -> Result<(LedgerCheckpoint, Vec<u8>), CellError> {
    let (Some(tip), Some(last)) = (journal.tip(), journal.entries().last()) else {
        return Err(CasError::Integrity("a checkpoint needs a journal head").into());
    };
    let snapshot = Snapshot {
        schema: SNAPSHOT_SCHEMA.into(),
        effect_index: journal.effect_index().to_stored(),
        reachable: records(journal),
    };
    let bytes = to_jcs_bytes(&snapshot, SNAPSHOT_BUDGET)?;
    let own = LedgerCheckpoint {
        schema: LEDGER_CHECKPOINT_SCHEMA.into(),
        context: ReplayContext::from(journal.context()),
        anchor,
        head: JournalTerminal::from(tip),
        epoch: last.frame().epoch,
        interpretation,
        snapshot: digest(&bytes),
        exact_effect_index: digest_of(&snapshot.effect_index)?,
        reachability: digest_of(&snapshot.reachable)?,
        retention: KEEP_JOURNAL.into(),
    };
    Ok((own, bytes))
}

/// Every frame and every body of the journal.
fn records(journal: &VerifiedJournal) -> BTreeSet<WireDigest> {
    let entries = journal.entries().iter();
    entries
        .flat_map(|own| [own.recorded_at().frame.clone(), own.frame().body.clone()])
        .collect()
}

/// The checkpoints that must stay: the current one and those of the pins.
fn rooted(roots: &CellRoots) -> BTreeSet<&WireDigest> {
    let pinned = roots
        .pins
        .values()
        .filter_map(|own| own.checkpoint.as_ref());
    roots.checkpoint.iter().chain(pinned).collect()
}

fn require_held(journal: &VerifiedJournal, head: &JournalTip) -> Result<(), CasError> {
    if !journal.holds(head) {
        return Err(CasError::ContextMismatch(
            "the journal lacks the named head",
        ));
    }
    Ok(())
}

fn load<T: DeserializeOwned + Serialize>(
    store: &CasStore,
    object: &WireDigest,
    budget: DecodeBudget,
) -> Result<T, CasError> {
    let raw = store.read_journal_object(object, budget.max_encoded_bytes)?;
    let (value, _): (T, Vec<u8>) = from_strict_json(&raw, budget)?;
    if to_jcs_bytes(&value, budget)? != raw {
        return Err(CasError::Integrity(
            "a checkpoint object is not in its canonical wire shape",
        ));
    }
    Ok(value)
}

fn digest_of<T: Serialize>(part: &T) -> Result<WireDigest, CasError> {
    Ok(digest(&to_jcs_bytes(part, SNAPSHOT_BUDGET)?))
}
