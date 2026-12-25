//! Events that an offline collector brings in parts (BD-059.01, §13.4, ADR-LEDGER-09).
//!
//! A source numbers its events and signs every part that it hands over. The cell keeps one frame per part
//! that brought something new. What is missing, what came twice and which number was used for two contents
//! all follow from those frames, so an import that was cut off goes on where the evidence ends, and a part
//! that comes again posts nothing again. A read for a current decision stays withheld while a number is
//! missing or stands for two contents.
//!
//! A signature shows who numbered the events. It does not show that the source saw everything, or when.

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, GapSetRef, IdError, OccurrenceId, SupportId,
    WitnessRef,
};
use fquarry_core::time::{AvailabilityBound, CutCompleteness};
use fquarry_wire::canonical::{DecodeBudget, SignedJsonPayload, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::hex::HexBytes;
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::CasError;
use crate::cell::{Cell, CellError, CellWriter, CommittedAppend};
use crate::effect::{EffectError, EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use crate::journal::{JournalEntry, VerifiedJournal};
use crate::read_cut::{HeadObservations, ReadCutRequest, ReadSnapshot, SupportObservation};
use crate::restore::DetachedSignature;
use crate::witness::{CHECKPOINT_SCHEMA, WitnessCheckpoint};

pub const IMPORT_PART_SCHEMA: &str = "fquarry.import-part.v1";
const PART_PURPOSE: &str = "offline_collector_part";
const PART_DOMAIN: &str = "fquarry.ledger.import-part.sig.v1";
const FRAME_SCHEMA: &str = "fquarry.import-frame.v1";
/// The effect keys of this module start with it.
const PREFIX: &str = "import:";
/// What the default `JournalLimits` admit for one frame. A larger export comes in several parts.
const BUDGET: DecodeBudget = DecodeBudget::new(512 * 1024, 512 * 1024, 32, 16_384);

/// One event, with the number that its source gave it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceEvent {
    pub number: ExactU128,
    /// The earlier event of the same source that this one corrects.
    pub corrects: Option<ExactU128>,
    pub content: Value,
}

/// Some events of a source, and how far its numbers and its view went when it wrote this part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportPart {
    pub schema: String,
    pub synthetic: bool,
    pub source: EntityId,
    pub export: EntityId,
    pub support: SupportId,
    /// The last number that the source had given out. `None`: it had no event yet.
    pub through: Option<ExactU128>,
    /// The source has seen everything up to this instant.
    pub observed_through: AvailabilityBound,
    pub available_at: AvailabilityBound,
    pub events: Vec<SourceEvent>,
}

impl ImportPart {
    /// The bytes that the source signs. This module holds no private key.
    pub fn signing_preimage(&self, key_id: &str) -> Result<Vec<u8>, WireError> {
        #[derive(Serialize)]
        struct Body<'a> {
            key_id: &'a str,
            part: &'a ImportPart,
        }
        SignedJsonPayload::new(&self.schema, PART_PURPOSE, Body { key_id, part: self })?
            .signing_preimage(PART_DOMAIN, BUDGET)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedPart {
    pub part: ImportPart,
    pub signature: DetachedSignature,
}

/// Who may speak for a support, and the number at which its evidence starts. This comes from the reader's
/// own trusted roster. A part cannot move its start, so it cannot hide what is missing before it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportSource {
    pub source: EntityId,
    pub support: SupportId,
    pub first: ExactU128,
    pub key_id: String,
    /// Ed25519.
    pub public_key: HexBytes<32>,
}

impl ImportSource {
    /// The digest of a part that this source has signed for its own support.
    fn authenticate(&self, signed: &SignedPart) -> Result<WireDigest, CellError> {
        let SignedPart { part, signature } = signed;
        if !part.synthetic {
            return Err(
                CasError::ContextMismatch("a Sim cell takes synthetic exports only").into(),
            );
        }
        if part.support != self.support {
            return Err(CasError::ContextMismatch("import support").into());
        }
        if part.schema != IMPORT_PART_SCHEMA || signature.key_id != self.key_id {
            return Err(CasError::Integrity("an import part has another schema or key").into());
        }
        let key = VerifyingKey::from_bytes(&self.public_key.0).map_err(|_| {
            CasError::InvalidConfiguration("an import roster has a malformed public key")
        })?;
        let preimage = part.signing_preimage(&self.key_id)?;
        check_signature(
            &key,
            &preimage,
            &signature.algorithm,
            &signature.signature_hex,
        )?;
        Ok(digest(&preimage))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportFrame {
    schema: String,
    admitted_at: AvailabilityBound,
    signed: SignedPart,
}

/// The statement of a source that reaches furthest.
#[derive(Clone, Debug, PartialEq, Eq)]
struct View {
    through: Option<u128>,
    observed_through: AvailabilityBound,
    available_at: AvailabilityBound,
    admitted_at: AvailabilityBound,
    part: WireDigest,
}

/// What the journal holds of one source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCoverage {
    support: SupportId,
    first: u128,
    events: BTreeMap<u128, SourceEvent>,
    /// Other contents that came later under a number that was taken.
    reused: BTreeMap<u128, BTreeSet<WireDigest>>,
    view: Option<View>,
    /// When the last part that brought an event was available, and when it was admitted.
    events_in: Option<(AvailabilityBound, AvailabilityBound)>,
}

/// What a part adds to a coverage.
#[derive(Debug, Default)]
struct Added {
    new: usize,
    repeated: usize,
    conflicts: Vec<u128>,
    needs_a_frame: bool,
}

impl SourceCoverage {
    fn new(source: &ImportSource) -> Self {
        Self {
            support: source.support.clone(),
            first: source.first.value(),
            events: BTreeMap::new(),
            reused: BTreeMap::new(),
            view: None,
            events_in: None,
        }
    }

    pub fn support(&self) -> &SupportId {
        &self.support
    }

    /// The events in the order of their numbers, each once. The content that came first stands.
    pub fn events(&self) -> impl Iterator<Item = &SourceEvent> {
        self.events.values()
    }

    /// The last number that the source is known to have given out.
    pub fn high_water(&self) -> Option<u128> {
        self.view.as_ref().and_then(|view| view.through)
    }

    /// The missing numbers, as ranges with both ends included.
    pub fn gaps(&self) -> Vec<(u128, u128)> {
        let mut gaps = Vec::new();
        let mut next = self.first;
        for &number in self.events.keys() {
            if next < number {
                gaps.push((next, number - 1));
            }
            next = number + 1;
        }
        if let Some(last) = self.high_water().filter(|last| next <= *last) {
            gaps.push((next, last));
        }
        gaps
    }

    pub fn missing(&self) -> u128 {
        let gaps = self.gaps();
        gaps.iter().map(|(from, to)| to - from + 1).sum()
    }

    /// Each correction with the number that it corrects. The corrected event may still be missing.
    pub fn corrections(&self) -> impl Iterator<Item = (u128, u128)> {
        let link = |own: &SourceEvent| Some((own.number.value(), own.corrects?.value()));
        self.events.values().filter_map(link)
    }

    /// The numbers that stand for more than one content and that no later event corrects. A correction
    /// settles its number whichever content was meant, unless its own number is in conflict too.
    pub fn open_conflicts(&self) -> Vec<u128> {
        let settled: BTreeSet<_> = self
            .corrections()
            .filter(|(own, _)| !self.reused.contains_key(own))
            .map(|(_, corrected)| corrected)
            .collect();
        let numbers = self.reused.keys().copied();
        numbers.filter(|own| !settled.contains(own)).collect()
    }

    /// The first number that the source has to send next.
    pub fn resume_at(&self) -> u128 {
        let after = self.high_water().map_or(self.first, |last| last + 1);
        self.gaps()
            .first()
            .map_or(after.max(self.first), |gap| gap.0)
    }

    fn add(
        &mut self,
        part: &ImportPart,
        digest: WireDigest,
        admitted_at: &AvailabilityBound,
    ) -> Result<Added, CellError> {
        let times = [&part.observed_through, &part.available_at, admitted_at];
        let known: Vec<_> = times
            .iter()
            .filter_map(|time| time.instant().ok())
            .collect();
        if !known.is_sorted() {
            return Err(CasError::Integrity("the times of an import part run backwards").into());
        }
        let through = part.through.map(ExactU128::value);
        if through.is_some_and(|last| last > u128::from(u64::MAX)) {
            return Err(CasError::BudgetExceeded("an import counts past 64 bits").into());
        }
        let mut added = Added::default();
        for event in &part.events {
            let number = event.number.value();
            let corrects_an_earlier_one = event.corrects.is_none_or(|own| own.value() < number);
            if number < self.first
                || through.is_none_or(|last| last < number)
                || !corrects_an_earlier_one
            {
                return Err(CasError::Integrity(
                    "an imported event stands outside the count of its source",
                )
                .into());
            }
            match self.events.get(&number) {
                None => {
                    self.events.insert(number, event.clone());
                    added.new += 1;
                }
                Some(own) if own == event => added.repeated += 1,
                Some(_) => {
                    added.conflicts.push(number);
                    let content = digest_of(event)?;
                    let unseen = self.reused.entry(number).or_default().insert(content);
                    added.needs_a_frame |= unseen;
                }
            }
        }
        if added.new > 0 {
            let (available, admitted) = match &self.events_in {
                None => (part.available_at.clone(), admitted_at.clone()),
                Some(own) => (
                    latest(&own.0, &part.available_at),
                    latest(&own.1, admitted_at),
                ),
            };
            self.events_in = Some((available, admitted));
        }
        let reach = |through, seen: &AvailabilityBound| (through, seen.instant().ok());
        let further = self.view.as_ref().is_none_or(|own| {
            reach(through, &part.observed_through) > reach(own.through, &own.observed_through)
        });
        if further {
            self.view = Some(View {
                through,
                observed_through: part.observed_through.clone(),
                available_at: part.available_at.clone(),
                admitted_at: admitted_at.clone(),
                part: digest,
            });
        }
        added.needs_a_frame |= added.new > 0 || further;
        Ok(added)
    }

    /// The cut was usable once its last part was in, and its evidence was all available when the last of it
    /// was. The lag lies between these two instants. The delay of the source shows in the age.
    fn observation(&self, source: &EntityId) -> Result<Option<SupportObservation>, CellError> {
        let Some(view) = &self.view else {
            return Ok(None);
        };
        let (available_at, admitted_at) = match &self.events_in {
            None => (view.available_at.clone(), view.admitted_at.clone()),
            Some(own) => (
                latest(&own.0, &view.available_at),
                latest(&own.1, &view.admitted_at),
            ),
        };
        let open = (self.gaps(), self.open_conflicts());
        let completeness = if open.0.is_empty() && open.1.is_empty() {
            let stated = format!("{PREFIX}{source}:{}", view.part);
            CutCompleteness::Verified {
                witness: WitnessRef::new(&stated).map_err(unnamed)?,
            }
        } else {
            let text = |number: u128| number.to_string();
            let gaps: Vec<_> = open
                .0
                .iter()
                .map(|gap| [text(gap.0), text(gap.1)])
                .collect();
            let conflicts: Vec<_> = open.1.iter().map(|own| text(*own)).collect();
            let named = format!("{PREFIX}{source}:{}", digest_of(&(gaps, conflicts))?);
            CutCompleteness::Partial {
                gaps: GapSetRef::new(&named).map_err(unnamed)?,
            }
        };
        Ok(Some(SupportObservation {
            observed_through: view.observed_through.clone(),
            available_at,
            admitted_at,
            completeness,
        }))
    }
}

/// What the import frames of a verified prefix hold, for the sources of one roster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportState {
    sources: BTreeMap<EntityId, SourceCoverage>,
}

impl ImportState {
    /// Every signature is checked again. Frames of other modules, and imports of a source that the roster
    /// does not name, are passed over: their supports then have no observation.
    pub fn replay(journal: &VerifiedJournal, roster: &[ImportSource]) -> Result<Self, CellError> {
        Self::fold(journal.entries(), roster)
    }

    fn fold(entries: &[JournalEntry], roster: &[ImportSource]) -> Result<Self, CellError> {
        let supports: BTreeSet<_> = roster.iter().map(|own| &own.support).collect();
        let sources: BTreeMap<_, _> = roster
            .iter()
            .map(|own| (own.source.clone(), SourceCoverage::new(own)))
            .collect();
        if supports.len() != roster.len() || sources.len() != roster.len() {
            return Err(CasError::InvalidConfiguration(
                "an import roster names one source per support, each once",
            )
            .into());
        }
        let mut state = Self { sources };
        for entry in entries.iter().filter(|entry| entry.applies_effect()) {
            let request = entry.request();
            if !request.identity().effect.as_str().starts_with(PREFIX) {
                continue;
            }
            let (frame, _): (ImportFrame, _) = from_strict_json(request.body(), BUDGET)?;
            if frame.schema != FRAME_SCHEMA {
                return Err(CasError::Integrity("an import frame has another schema").into());
            }
            let name = &frame.signed.part.source;
            if let Some(source) = roster.iter().find(|own| own.source == *name) {
                state.add(source, &frame.signed, &frame.admitted_at)?;
            }
        }
        Ok(state)
    }

    fn add(
        &mut self,
        source: &ImportSource,
        signed: &SignedPart,
        admitted_at: &AvailabilityBound,
    ) -> Result<(Added, WireDigest), CellError> {
        let digest = source.authenticate(signed)?;
        let coverage = self
            .sources
            .entry(source.source.clone())
            .or_insert_with(|| SourceCoverage::new(source));
        let added = coverage.add(&signed.part, digest.clone(), admitted_at)?;
        Ok((added, digest))
    }

    pub fn sources(&self) -> &BTreeMap<EntityId, SourceCoverage> {
        &self.sources
    }

    /// The observations of the head that this state was replayed from.
    fn observations(&self, journal: &VerifiedJournal) -> Result<HeadObservations, CellError> {
        let mut supports = BTreeMap::new();
        for (source, coverage) in &self.sources {
            if let Some(observation) = coverage.observation(source)? {
                supports.insert(coverage.support.clone(), observation);
            }
        }
        Ok(HeadObservations {
            context: journal.context().clone(),
            head: journal.tip().cloned(),
            supports,
        })
    }
}

#[derive(Clone, Debug)]
pub struct ImportReceipt {
    pub new: usize,
    pub repeated: usize,
    /// Numbers of this part that already stand for another content. That content still stands.
    pub conflicts: Vec<u128>,
    /// `None`: the part brought nothing new, so the journal is unchanged.
    pub appended: Option<CommittedAppend>,
    pub coverage: SourceCoverage,
}

impl ImportReceipt {
    /// FQUARRY-REF-306 if the source used a number again for something else. The other events of the part
    /// are in the journal all the same.
    pub fn require_no_conflict(&self) -> Result<(), EffectError> {
        if self.conflicts.is_empty() {
            return Ok(());
        }
        Err(EffectError::Conflict(
            "an import number stands for two contents",
        ))
    }
}

/// Bring one part into the writer's cell.
///
/// The part is held against a replay of the committed head, and the commit is refused if that head has moved
/// since. After a crash or an unknown outcome, recover the cell and import the same part again.
pub fn import(
    writer: &mut CellWriter,
    roster: &[ImportSource],
    signed: &SignedPart,
    admitted_at: AvailabilityBound,
) -> Result<ImportReceipt, CellError> {
    let journal = writer.cell().read()?;
    let mut state = ImportState::replay(&journal, roster)?;
    let name = &signed.part.source;
    let Some(source) = roster.iter().find(|own| own.source == *name) else {
        return Err(CasError::ContextMismatch("import source").into());
    };
    let (added, digest) = state.add(source, signed, &admitted_at)?;
    let appended = if added.needs_a_frame {
        let key = format!("{PREFIX}{name}:{digest}");
        let identity = EffectIdentity {
            occurrence: OccurrenceId::new(&key).map_err(unnamed)?,
            effect: DomainEffectKey::new(&key).map_err(unnamed)?,
            transition: EffectTransitionKey::new(&key).map_err(unnamed)?,
            phase: EffectPhase::Fulfilled,
            predecessor: None,
        };
        let frame = ImportFrame {
            schema: FRAME_SCHEMA.into(),
            admitted_at,
            signed: signed.clone(),
        };
        let request = EffectRequest::new(identity, &to_jcs_bytes(&frame, BUDGET)?, BUDGET)?;
        let admit = |_: &_, _: &_| Ok(FrameDisposition::Committed);
        Some(writer.commit(journal.tip(), &request, admit)?)
    } else {
        None
    };
    Ok(ImportReceipt {
        new: added.new,
        repeated: added.repeated,
        conflicts: added.conflicts,
        appended,
        coverage: state.sources[name].clone(),
    })
}

/// `Cell::read_cut`, with the observations that the imports up to the served head support. Both come from
/// one prefix, under one lock.
pub fn read_imported_cut(
    cell: &Cell,
    roster: &[ImportSource],
    request: &ReadCutRequest,
) -> Result<(ReadSnapshot, ImportState), CellError> {
    let mut state = ImportState::fold(&[], roster)?;
    let snapshot = cell.read_cut_observed(request, |journal| {
        state = ImportState::replay(journal, roster)?;
        state.observations(journal)
    })?;
    Ok((snapshot, state))
}

/// Where each source has to start again: at the first number that the journal did not hold when an outside
/// witness last signed its head. What was imported after that comes again and posts nothing twice. Without a
/// checkpoint every source starts at its first number.
///
/// Only the signature and the place of the head are checked here. Whether the witness saw every occurrence
/// is decided by the offline verifier against its own roster.
pub fn resume_from(
    journal: &VerifiedJournal,
    roster: &[ImportSource],
    witnessed: Option<(&WitnessCheckpoint, &VerifyingKey)>,
) -> Result<BTreeMap<EntityId, u128>, CellError> {
    let mut seen = 0;
    if let Some((checkpoint, key)) = witnessed {
        if checkpoint.schema != CHECKPOINT_SCHEMA {
            return Err(CasError::Integrity("a witness checkpoint has another schema").into());
        }
        let own = &checkpoint.signature;
        let preimage = checkpoint.signing_preimage()?;
        check_signature(key, &preimage, &own.algorithm, &own.signature_hex)?;
        if let Some(terminal) = &checkpoint.terminal {
            let at = usize::try_from(terminal.sequence.value()).ok();
            let entry = at.and_then(|at| journal.entries().get(at));
            if entry.map(|own| &own.recorded_at().frame) != Some(&terminal.head) {
                return Err(
                    CasError::ContextMismatch("the journal lacks the witnessed head").into(),
                );
            }
            seen = at.map_or(0, |at| at + 1);
        }
    }
    let state = ImportState::fold(&journal.entries()[..seen], roster)?;
    let starts = state.sources.iter();
    Ok(starts
        .map(|(name, own)| (name.clone(), own.resume_at()))
        .collect())
}

fn check_signature(
    key: &VerifyingKey,
    preimage: &[u8],
    algorithm: &str,
    signature_hex: &str,
) -> Result<(), CellError> {
    let signed = HexBytes::<64>::parse(signature_hex).is_ok_and(|raw| {
        let signature = Signature::from_bytes(&raw.0);
        algorithm == "ed25519" && key.verify_strict(preimage, &signature).is_ok()
    });
    if !signed {
        return Err(CasError::Integrity("a signature does not belong to its key and bytes").into());
    }
    Ok(())
}

/// The later of two instants. If one is unknown, so is the later one.
fn latest(first: &AvailabilityBound, second: &AvailabilityBound) -> AvailabilityBound {
    match (first.instant(), second.instant()) {
        (Ok(one), Ok(other)) if one >= other => first.clone(),
        (Ok(_), Ok(_)) => second.clone(),
        _ => AvailabilityBound::Unknown,
    }
}

fn unnamed(_: IdError) -> CellError {
    CasError::Integrity("an import has no name for the journal").into()
}

fn digest(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str())
        .expect("BLAKE3 emits a canonical digest")
}

fn digest_of<T: Serialize>(value: &T) -> Result<WireDigest, CellError> {
    Ok(digest(&to_jcs_bytes(value, BUDGET)?))
}
