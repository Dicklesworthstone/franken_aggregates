//! Immutable journal preparation and bounded replay (BD-008, ADR-LEDGER-01/02).
//!
//! Preparing a tip persists verified bytes, not a business commit. A separate
//! fenced publisher must compare the base, activate the head and establish its
//! durability. Verification is scoped to the caller's independently selected tip;
//! it cannot establish source coverage, authority or current-head freshness.

use std::fmt;
use std::path::Path;

use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId, WorldRef};
use fquarry_core::time::{
    Eligibility, EvidenceCut, JournalPosition, RecordedMembership, TemporalStamp, TimeError,
};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::ExpectedParent;
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};

use crate::effect::{
    EffectError, EffectIndex, EffectPreflight, EffectRequest, FrameDisposition, StoredDisposition,
};
use crate::frame::{JOURNAL_FRAME_SCHEMA_V1, JournalFrame, frame_digest};
use crate::{CasError, CasStore, StoreLimits};

const PAYLOAD_SCHEMA: &str = "fquarry.journal-effect.v1";

/// Trusted immutable context supplied by the consumer, never inferred from storage.
/// This business-effect preparation interface is deliberately confined to Sim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalContext {
    cell: String,
    world: WorldRef,
    cut: EvidenceCutId,
}

impl JournalContext {
    pub fn new(
        cell: &str,
        run: SimRunId,
        world: SimWorldId,
        cut: EvidenceCutId,
    ) -> Result<Self, CasError> {
        if cell.is_empty()
            || cell.len() > 1024
            || cell.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(CasError::InvalidConfiguration(
                "invalid journal cell identity",
            ));
        }
        Ok(Self {
            cell: cell.to_owned(),
            world: WorldRef::Sim(run, world),
            cut,
        })
    }

    pub fn cell(&self) -> &str {
        &self.cell
    }

    pub fn world(&self) -> &WorldRef {
        &self.world
    }

    pub fn cut(&self) -> &EvidenceCutId {
        &self.cut
    }

    fn check(&self, frame: &JournalFrame) -> Result<(), CasError> {
        if frame.cell != self.cell {
            return Err(CasError::ContextMismatch("journal cell"));
        }
        if frame.world != self.world {
            return Err(CasError::ContextMismatch("journal world"));
        }
        if frame.cut != self.cut {
            return Err(CasError::ContextMismatch("journal evidence cut"));
        }
        Ok(())
    }
}

/// A complete expected terminal, including the number of preceding records.
/// It is an internal scoped identity, not a public digest or a witness receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalTip {
    digest: WireDigest,
    sequence: u64,
}

impl JournalTip {
    pub fn new(digest: WireDigest, sequence: u64) -> Self {
        Self { digest, sequence }
    }

    pub fn digest(&self) -> &WireDigest {
        &self.digest
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}

#[derive(Clone, Copy, Debug)]
pub struct JournalLimits {
    pub frame: DecodeBudget,
    pub payload: DecodeBudget,
    pub semantics: DecodeBudget,
    pub max_frames: usize,
    /// Sum of all frame and payload bytes traversed, charged before payload reads.
    pub max_replay_bytes: usize,
}

impl Default for JournalLimits {
    fn default() -> Self {
        Self {
            frame: DecodeBudget::new(64 * 1024, 64 * 1024, 16, 128),
            payload: DecodeBudget::new(1024 * 1024, 1024 * 1024, 8, 32),
            semantics: DecodeBudget::new(512 * 1024, 512 * 1024, 32, 16_384),
            max_frames: 4096,
            max_replay_bytes: 16 * 1024 * 1024,
        }
    }
}

impl JournalLimits {
    fn validate(self) -> Result<(), CasError> {
        for budget in [self.frame, self.payload, self.semantics] {
            if budget.max_encoded_bytes == 0
                || budget.max_encoded_bytes == usize::MAX
                || budget.max_encoded_bytes as u128 >= u64::MAX as u128
                || budget.max_decoded_bytes == 0
                || budget.max_nesting == 0
                || budget.max_keys == 0
            {
                return Err(CasError::InvalidConfiguration(
                    "invalid journal decode budget",
                ));
            }
        }
        if self.max_frames == 0 || self.max_replay_bytes == 0 {
            return Err(CasError::InvalidConfiguration(
                "invalid journal replay budget",
            ));
        }
        Ok(())
    }

    fn charge(self, used: usize, added: usize) -> Result<usize, CasError> {
        let total = used.checked_add(added).ok_or(CasError::BudgetExceeded(
            "journal replay byte count overflow",
        ))?;
        if total > self.max_replay_bytes {
            return Err(CasError::BudgetExceeded(
                "journal replay byte budget exhausted",
            ));
        }
        Ok(total)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppendKind {
    Original,
    Alias,
    ExactRetry,
}

/// The new tip is prepared immutable data; this value never activates a head.
/// ExactRetry returns the unchanged supplied tip and the original disposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedAppend {
    pub base: Option<JournalTip>,
    pub tip: JournalTip,
    pub result: StoredDisposition,
    pub kind: AppendKind,
}

#[derive(Clone, Debug)]
pub struct JournalEntry {
    frame: JournalFrame,
    request: EffectRequest,
    recorded_at: StoredDisposition,
    original: Option<StoredDisposition>,
}

impl JournalEntry {
    pub fn frame(&self) -> &JournalFrame {
        &self.frame
    }

    pub fn request(&self) -> &EffectRequest {
        &self.request
    }

    /// The location of this record, distinct from an alias's original result.
    pub fn recorded_at(&self) -> &StoredDisposition {
        &self.recorded_at
    }

    pub fn result(&self) -> &StoredDisposition {
        self.original.as_ref().unwrap_or(&self.recorded_at)
    }

    pub fn is_alias(&self) -> bool {
        self.original.is_some()
    }

    /// A reducer must not apply an alias's successful original delta again.
    pub fn applies_effect(&self) -> bool {
        !self.is_alias() && self.recorded_at.disposition.has_effect()
    }
}

/// A freshly verified prefix and its disposable effect index.
/// No method mutates a company balance, activates a head or authenticates a grant.
#[derive(Clone, Debug)]
pub struct VerifiedJournal {
    context: JournalContext,
    tip: Option<JournalTip>,
    entries: Vec<JournalEntry>,
    index: EffectIndex,
    replay_bytes: usize,
}

impl VerifiedJournal {
    /// Independently supplied context, retained even for an empty prefix.
    pub fn context(&self) -> &JournalContext {
        &self.context
    }

    pub fn tip(&self) -> Option<&JournalTip> {
        self.tip.as_ref()
    }

    pub fn entries(&self) -> &[JournalEntry] {
        &self.entries
    }

    /// Bind core bitemporal selection to the frames verified for this exact
    /// world and read head. The journal context's cut records the input to
    /// business effects; the query cut can look back at their resulting head.
    pub fn bind_evidence_cut<'a>(
        &self,
        cut: &'a EvidenceCut,
    ) -> Result<JournalEvidenceView<'a>, TimeError> {
        if self.context.world() != &cut.fields().world {
            return Err(TimeError::Unverified(
                "evidence cut belongs to a different world",
            ));
        }
        let tip = self
            .tip()
            .ok_or(TimeError::Unverified("journal has no recorded head"))?;
        if tip.digest() != &cut.fields().recorded_head {
            return Err(TimeError::Unverified(
                "evidence cut selects a different journal head",
            ));
        }
        let positions = self.entries().iter().map(|entry| {
            let record = entry.recorded_at();
            JournalPosition {
                sequence: ExactU128(u128::from(record.sequence)),
                frame: record.frame.clone(),
            }
        });
        let membership = RecordedMembership::new(tip.digest().clone(), positions)?;
        Ok(JournalEvidenceView { cut, membership })
    }

    pub fn effect_index(&self) -> &EffectIndex {
        &self.index
    }
}

/// A cut-bound view for selecting temporal observations over a verified prefix.
pub struct JournalEvidenceView<'a> {
    cut: &'a EvidenceCut,
    membership: RecordedMembership,
}

impl JournalEvidenceView<'_> {
    /// Individual eligibility is available on partial cuts. An exhaustive
    /// consumer must also require source completeness on its EvidenceCut.
    pub fn eligibility(&self, stamp: &TemporalStamp) -> Result<Eligibility, TimeError> {
        self.cut.eligibility(stamp, &self.membership)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct JournalPayload {
    schema: String,
    /// Canonical semantic JSON as exact UTF-8 text; never reinterpreted as a delta.
    semantics: String,
    /// Present only for a durable alias record; always points to an original.
    original: Option<StoredDisposition>,
}

/// Uses the existing private CAS and its verified immutable publication barriers.
/// Every read starts from the supplied tip; no mutable global current-head cache.
#[derive(Clone, Debug)]
pub struct JournalStore {
    cas: CasStore,
    limits: JournalLimits,
}

impl JournalStore {
    /// Open an existing immutable journal without initializing or repairing it.
    pub fn open_existing(root: impl AsRef<Path>, limits: JournalLimits) -> Result<Self, CasError> {
        limits.validate()?;
        let max_object = limits
            .frame
            .max_encoded_bytes
            .max(limits.payload.max_encoded_bytes);
        let mut store_limits = StoreLimits::default();
        store_limits.body.max_encoded_bytes = max_object;
        Ok(Self {
            cas: CasStore::open_existing(root, store_limits)?,
            limits,
        })
    }

    pub fn open(root: impl AsRef<Path>, limits: JournalLimits) -> Result<Self, CasError> {
        limits.validate()?;
        let max_object = limits
            .frame
            .max_encoded_bytes
            .max(limits.payload.max_encoded_bytes);
        let mut store_limits = StoreLimits::default();
        store_limits.body.max_encoded_bytes = max_object;
        Ok(Self {
            cas: CasStore::open(root, store_limits)?,
            limits,
        })
    }

    /// Re-read the complete expected prefix, verify every frame and body, and
    /// rebuild original and alias identities in chronological order.
    pub fn verify(
        &self,
        context: &JournalContext,
        tip: Option<&JournalTip>,
    ) -> Result<VerifiedJournal, JournalError> {
        let mut verified = VerifiedJournal {
            context: context.clone(),
            tip: tip.cloned(),
            entries: Vec::new(),
            index: EffectIndex::new(self.limits.max_frames, self.limits.max_frames),
            replay_bytes: 0,
        };
        let Some(tip) = tip else {
            return Ok(verified);
        };
        if u128::from(tip.sequence) + 1 > self.limits.max_frames as u128 {
            return Err(CasError::BudgetExceeded("journal frame budget exhausted").into());
        }
        let mut expected_digest = tip.digest.clone();
        let mut expected_sequence = tip.sequence;
        let mut newer_epoch = None;

        loop {
            let remaining = self.limits.max_replay_bytes - verified.replay_bytes;
            let raw = self.cas.read_journal_object(
                &expected_digest,
                self.limits.frame.max_encoded_bytes.min(remaining),
            )?;
            verified.replay_bytes = self.limits.charge(verified.replay_bytes, raw.len())?;
            let frame = JournalFrame::decode(&raw, self.limits.frame)?;
            context.check(&frame)?;
            if frame.sequence.value() != u128::from(expected_sequence) {
                return Err(CasError::Integrity("journal sequence gap or reorder").into());
            }
            let epoch = frame.epoch.value();
            if newer_epoch.is_some_and(|newer| epoch > newer) {
                return Err(CasError::Integrity("journal writer epoch regressed").into());
            }
            newer_epoch = Some(epoch);

            let body_bytes = usize::try_from(frame.body_bytes.value()).map_err(|_| {
                CasError::BudgetExceeded("journal body length is not representable")
            })?;
            if body_bytes > self.limits.payload.max_encoded_bytes {
                return Err(CasError::BudgetExceeded("journal payload exceeds byte budget").into());
            }
            verified.replay_bytes = self.limits.charge(verified.replay_bytes, body_bytes)?;
            let body = self
                .cas
                .read_journal_object(&frame.body, body_bytes)
                .map_err(|error| match error {
                    CasError::BudgetExceeded(_) => {
                        CasError::Integrity("stored journal body exceeds its declared byte length")
                    }
                    other => other,
                })?;
            if body.len() != body_bytes {
                return Err(
                    CasError::Integrity("journal body byte count differs from frame").into(),
                );
            }
            let (payload, canonical): (JournalPayload, Vec<u8>) =
                from_strict_json(&body, self.limits.payload)?;
            if canonical != body || to_jcs_bytes(&payload, self.limits.payload)? != body {
                return Err(CasError::Integrity(
                    "journal payload is not in its canonical wire shape",
                )
                .into());
            }
            if payload.schema != PAYLOAD_SCHEMA {
                return Err(CasError::Integrity("unsupported journal effect schema").into());
            }
            let identity = frame
                .identity
                .clone()
                .ok_or(CasError::Integrity("effect journal record has no identity"))?;
            let request = EffectRequest::new(
                identity,
                payload.semantics.as_bytes(),
                self.limits.semantics,
            )
            .map_err(replay_error)?;
            if request.body() != payload.semantics.as_bytes() {
                return Err(
                    CasError::Integrity("persisted semantic payload is not canonical").into(),
                );
            }
            if let Some(original) = &payload.original
                && original.disposition != frame.disposition
            {
                return Err(
                    CasError::Integrity("alias frame and original disposition differ").into(),
                );
            }
            let previous = frame.previous.clone();
            let recorded_at = StoredDisposition {
                frame: expected_digest.clone(),
                sequence: expected_sequence,
                disposition: frame.disposition,
            };
            verified.entries.push(JournalEntry {
                frame,
                request,
                recorded_at,
                original: payload.original,
            });
            match previous {
                ExpectedParent::Genesis => break,
                ExpectedParent::Head(parent) => {
                    expected_sequence = expected_sequence
                        .checked_sub(1)
                        .ok_or(CasError::Integrity("journal extends before genesis"))?;
                    expected_digest = parent;
                }
            }
        }

        verified.entries.reverse();
        for entry in &verified.entries {
            match &entry.original {
                Some(original) => verified
                    .index
                    .record_alias(&entry.request, original)
                    .map_err(replay_error)?,
                None => verified
                    .index
                    .record(&entry.request, &entry.recorded_at)
                    .map_err(replay_error)?,
            }
        }
        Ok(verified)
    }

    /// Re-establish file and namespace barriers for an already valid prefix.
    /// Recovery never reconstructs missing evidence or adopts an unselected tip.
    pub(crate) fn resync(
        &self,
        context: &JournalContext,
        tip: Option<&JournalTip>,
    ) -> Result<VerifiedJournal, JournalError> {
        let verified = self.verify(context, tip)?;
        for entry in &verified.entries {
            let body = self
                .cas
                .read_journal_object(&entry.frame.body, self.limits.payload.max_encoded_bytes)?;
            self.cas.put_journal_object(&body)?;
            let frame = self.cas.read_journal_object(
                &entry.recorded_at.frame,
                self.limits.frame.max_encoded_bytes,
            )?;
            self.cas.put_journal_object(&frame)?;
        }
        Ok(verified)
    }

    /// Validate against a freshly read prefix and persist an immutable candidate.
    ///
    /// The caller owns authority and resource admission. Epoch monotonicity here
    /// detects inconsistent history; it is not a writer fence. The returned base
    /// must still be compared under the publisher's exclusive fence.
    pub fn prepare(
        &self,
        context: &JournalContext,
        base: Option<&JournalTip>,
        epoch: u64,
        request: &EffectRequest,
        disposition: FrameDisposition,
    ) -> Result<PreparedAppend, JournalError> {
        let mut verified = self.verify(context, base)?;
        let (kind, original) = match verified.index.preflight(request)? {
            EffectPreflight::ExactRetry(result) => {
                let tip = base.cloned().ok_or(CasError::Integrity(
                    "stored occurrence without a journal tip",
                ))?;
                return Ok(PreparedAppend {
                    base: base.cloned(),
                    tip,
                    result,
                    kind: AppendKind::ExactRetry,
                });
            }
            EffectPreflight::TransitionRetry(original) => (AppendKind::Alias, Some(original)),
            EffectPreflight::New => (AppendKind::Original, None),
        };
        if verified.entries.len() >= self.limits.max_frames {
            return Err(CasError::BudgetExceeded("journal frame budget exhausted").into());
        }
        if epoch == 0
            || verified
                .entries
                .last()
                .is_some_and(|entry| u128::from(epoch) < entry.frame.epoch.value())
        {
            return Err(CasError::ContextMismatch("journal writer epoch").into());
        }
        // Recheck requests constructed under a more generous caller budget.
        let bounded_request = EffectRequest::new(
            request.identity().clone(),
            request.body(),
            self.limits.semantics,
        )?;
        let payload = JournalPayload {
            schema: PAYLOAD_SCHEMA.to_owned(),
            semantics: std::str::from_utf8(bounded_request.body())
                .map_err(|_| CasError::Integrity("semantic payload is not UTF-8"))?
                .to_owned(),
            original: original.clone(),
        };
        let body = to_jcs_bytes(&payload, self.limits.payload)?;
        let sequence = match base {
            Some(tip) => tip
                .sequence
                .checked_add(1)
                .ok_or(CasError::BudgetExceeded("journal sequence overflow"))?,
            None => 0,
        };
        let disposition = original
            .as_ref()
            .map_or(disposition, |receipt| receipt.disposition);
        let frame = JournalFrame {
            schema: JOURNAL_FRAME_SCHEMA_V1.to_owned(),
            cell: context.cell.clone(),
            world: context.world.clone(),
            cut: context.cut.clone(),
            epoch: ExactU128(u128::from(epoch)),
            sequence: ExactU128(u128::from(sequence)),
            previous: base.map_or(ExpectedParent::Genesis, |tip| {
                ExpectedParent::Head(tip.digest.clone())
            }),
            body: frame_digest(&body)?,
            body_bytes: ExactU128(body.len() as u128),
            disposition,
            identity: Some(bounded_request.identity().clone()),
        };
        let encoded = frame.encode(self.limits.frame)?;
        let digest = frame_digest(&encoded)?;
        let receipt = StoredDisposition {
            frame: digest.clone(),
            sequence,
            disposition,
        };
        // This projection is private. Validate every effect/index condition before
        // publishing even an unreferenced body, and expose no partially changed index.
        let result = match original {
            Some(original) => {
                verified.index.record_alias(&bounded_request, &original)?;
                original
            }
            None => {
                verified.index.record(&bounded_request, &receipt)?;
                receipt
            }
        };
        let with_body = self.limits.charge(verified.replay_bytes, body.len())?;
        self.limits.charge(with_body, encoded.len())?;
        let tip = JournalTip::new(digest, sequence);
        if self.cas.has_journal_object(tip.digest())? {
            // Existing candidate frames already reference their bodies. A retry
            // must not silently repair missing or corrupt retained evidence.
            self.verify(context, Some(&tip))?;
        }
        self.cas.put_journal_object(&body)?;
        self.cas.put_journal_object(&encoded)?;
        Ok(PreparedAppend {
            base: base.cloned(),
            tip,
            result,
            kind,
        })
    }
}

fn replay_error(error: EffectError) -> CasError {
    if error.code() == crate::FQUARRY_REF_236 {
        CasError::BudgetExceeded("journal effect projection exceeds budget")
    } else {
        CasError::Integrity("invalid original or alias in journal effect history")
    }
}

#[derive(Debug)]
pub enum JournalError {
    Storage(CasError),
    Effect(EffectError),
}

impl JournalError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Storage(error) => error.code(),
            Self::Effect(error) => error.code(),
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Storage(error) => error.exit_code(),
            Self::Effect(error) => error.exit_code(),
        }
    }
}

impl From<CasError> for JournalError {
    fn from(value: CasError) -> Self {
        Self::Storage(value)
    }
}

impl From<EffectError> for JournalError {
    fn from(value: EffectError) -> Self {
        Self::Effect(value)
    }
}

impl From<WireError> for JournalError {
    fn from(value: WireError) -> Self {
        Self::Storage(CasError::Wire(value))
    }
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(error) => error.fmt(f),
            Self::Effect(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for JournalError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Storage(error) => Some(error),
            Self::Effect(error) => Some(error),
        }
    }
}
