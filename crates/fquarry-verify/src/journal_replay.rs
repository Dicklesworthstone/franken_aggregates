//! Independent immutable-journal replay and terminal-witness checks (BD-009).
//!
//! Mirrors the durable wire shapes without linking core, ledger or runtime. The
//! expectation and trust root must be provisioned outside the reporter's write
//! scope. This module establishes byte integrity, identity and declared roster
//! coverage; it does not issue a gate Pass or verify domain resource arithmetic.

use std::collections::BTreeMap;
use std::fmt;

use ed25519_dalek::Signature;
use fquarry_wire::canonical::{
    DecodeBudget, SignedJsonPayload, canonicalize_jcs, from_strict_json, to_jcs_bytes,
};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::exchange::ExpectedParent;
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::gates::bundle::{BundleSignature, PrincipalId, decode_fixed_hex};
use crate::gates::trust_root::TrustRoot;
use crate::known_answers::blake3_wire_digest;
use crate::scores::DeterminismClass;

pub const REPLAY_BUNDLE_SCHEMA: &str = "fquarry.journal-replay.v1";
pub const WITNESS_ROSTER_SCHEMA: &str = "fquarry.journal-roster.v1";
pub const CHECKPOINT_SCHEMA: &str = "fquarry.witness-checkpoint.v1";
pub const REPLAY_EXPECTATION_SCHEMA: &str = "fquarry.journal-replay-expectation.v1";
pub const REPLAY_BUDGET: DecodeBudget =
    DecodeBudget::new(4 * 1024 * 1024, 4 * 1024 * 1024, 32, 32768);
const MAX_FRAMES: usize = 4096;

/// This slice admits existing Sim journals only. Both tuple members are checked;
/// an equal world label in another run is a different world.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplayWorld {
    Sim(String, String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayContext {
    pub cell: String,
    pub world: ReplayWorld,
    pub cut: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayBinding {
    pub build: WireDigest,
    pub interpretation: WireDigest,
    pub class: DeterminismClass,
    pub target: String,
    pub synthetic: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalTerminal {
    pub head: WireDigest,
    pub sequence: ExactU128,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplayRecord {
    frame_hex: String,
    payload_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct JournalReplayBundle {
    schema: String,
    context: ReplayContext,
    binding: ReplayBinding,
    terminal: Option<JournalTerminal>,
    records: Vec<ReplayRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedOccurrence {
    pub occurrence: String,
    pub fingerprint: WireDigest,
}

/// The complete independent opportunity roster, including refused requests and
/// fresh-occurrence aliases. Exact retries do not create new journal records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessRoster {
    pub schema: String,
    pub context: ReplayContext,
    pub occurrences: Vec<ExpectedOccurrence>,
}

impl WitnessRoster {
    pub fn digest(&self) -> Result<WireDigest, JournalReplayError> {
        Ok(blake3_wire_digest(&to_jcs_bytes(self, REPLAY_BUDGET)?))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChronologyBounds {
    pub deadline: PosixNanos,
    pub first_disclosure_lower: PosixNanos,
    /// Independently admitted publication evidence, never a later fetch time.
    pub publication_witness: String,
}

/// Loaded separately from the reporter's bundle. A caller who derives this from
/// the candidate has supplied a local comparison, not independent coverage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalReplayExpectation {
    pub schema: String,
    pub producer: PrincipalId,
    pub context: ReplayContext,
    pub binding: ReplayBinding,
    pub terminal: Option<JournalTerminal>,
    pub roster: WitnessRoster,
    pub requested_class: DeterminismClass,
    pub replay_target: String,
    pub chronology: Option<ChronologyBounds>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessCheckpoint {
    pub schema: String,
    pub producer: PrincipalId,
    pub witness: PrincipalId,
    pub journal_digest: WireDigest,
    pub roster_digest: WireDigest,
    pub terminal: Option<JournalTerminal>,
    pub intake_upper: Option<PosixNanos>,
    pub signature: BundleSignature,
}

impl WitnessCheckpoint {
    pub fn signing_preimage(&self) -> Result<Vec<u8>, WireError> {
        #[derive(Serialize)]
        struct Body<'a> {
            producer: &'a PrincipalId,
            witness: &'a PrincipalId,
            key_id: &'a str,
            journal_digest: &'a WireDigest,
            roster_digest: &'a WireDigest,
            terminal: &'a Option<JournalTerminal>,
            intake_upper: Option<PosixNanos>,
        }
        SignedJsonPayload::new(
            &self.schema,
            "journal_terminal_witness",
            Body {
                producer: &self.producer,
                witness: &self.witness,
                key_id: &self.signature.key_id,
                journal_digest: &self.journal_digest,
                roster_digest: &self.roster_digest,
                terminal: &self.terminal,
                intake_upper: self.intake_upper,
            },
        )?
        .signing_preimage("fquarry.ledger.witness-checkpoint.sig.v1", REPLAY_BUDGET)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ReplayDisposition {
    VerifiedWithinScope,
    LocalHistorical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ChronologyDisposition {
    WitnessedBeforeBothBounds,
    NotRequested,
    UnwitnessedTime,
}

/// A scoped read result, deliberately separate from the sealed gate Pass type.
/// Private fields prevent a caller from constructing a successful live report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct JournalReplayReport {
    schema: String,
    disposition: ReplayDisposition,
    chronology: ChronologyDisposition,
    journal_digest: WireDigest,
    context: ReplayContext,
    binding: ReplayBinding,
    terminal: Option<JournalTerminal>,
    requested_class: DeterminismClass,
    replay_target: String,
    roster_digest: WireDigest,
    occurrences: ExactU128,
    original_effects: ExactU128,
    aliases: ExactU128,
    appended_frames: ExactU128,
}

impl JournalReplayReport {
    pub fn disposition(&self) -> ReplayDisposition {
        self.disposition
    }
    pub fn chronology(&self) -> ChronologyDisposition {
        self.chronology
    }
    pub fn terminal(&self) -> Option<&JournalTerminal> {
        self.terminal.as_ref()
    }
    pub fn original_effects(&self) -> u128 {
        self.original_effects.value()
    }
    pub fn aliases(&self) -> u128 {
        self.aliases.value()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalReplayError {
    Integrity(&'static str),
    Coverage(&'static str),
    Chronology(&'static str),
    Budget,
    Wire,
}

impl JournalReplayError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Integrity(_) => "FQUARRY-REF-232",
            Self::Coverage(_) => "FQUARRY-REF-233",
            Self::Chronology(_) => "FQUARRY-REF-308",
            Self::Budget => "FQUARRY-REF-236",
            Self::Wire => "FQUARRY-REF-491",
        }
    }
    pub const fn exit_code(&self) -> u8 {
        8
    }
    pub const fn reason(&self) -> &'static str {
        match self {
            Self::Integrity(reason) | Self::Coverage(reason) | Self::Chronology(reason) => reason,
            Self::Budget => "journal replay input exceeds its fixed budget",
            Self::Wire => "journal replay encoding is invalid",
        }
    }
}

impl fmt::Display for JournalReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code(), self.reason())
    }
}
impl std::error::Error for JournalReplayError {}
impl From<WireError> for JournalReplayError {
    fn from(error: WireError) -> Self {
        if error.kind == fquarry_wire::WireErrorKind::DecodeBudgetExceeded {
            Self::Budget
        } else {
            Self::Wire
        }
    }
}

pub fn decode_expectation(raw: &[u8]) -> Result<JournalReplayExpectation, JournalReplayError> {
    strict(raw)
}

pub fn decode_checkpoint(raw: &[u8]) -> Result<WitnessCheckpoint, JournalReplayError> {
    strict(raw)
}

/// The end that the reporter's bundle gives for its journal. Nothing has checked it yet.
pub(crate) fn claimed_terminal(
    raw_bundle: &[u8],
) -> Result<Option<JournalTerminal>, JournalReplayError> {
    Ok(strict::<JournalReplayBundle>(raw_bundle)?.terminal)
}

pub(crate) fn strict<T: DeserializeOwned + Serialize>(raw: &[u8]) -> Result<T, JournalReplayError> {
    let (value, canonical): (T, _) = from_strict_json(raw, REPLAY_BUDGET)?;
    if raw != canonical || to_jcs_bytes(&value, REPLAY_BUDGET)? != raw {
        return Err(JournalReplayError::Wire);
    }
    Ok(value)
}

pub(crate) fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 1024
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn validate_context(context: &ReplayContext) -> bool {
    let ReplayWorld::Sim(run, world) = &context.world;
    [&context.cell, &context.cut, run, world]
        .into_iter()
        .all(|s| identifier(s))
}

/// Verify every original frame and payload, unique effects/aliases and the full
/// separately supplied roster, then verify a signed terminal if one is supplied.
/// No file is opened, no process is launched and no journal can be written here.
pub fn verify_journal_replay(
    raw_bundle: &[u8],
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    checkpoint: Option<&WitnessCheckpoint>,
) -> Result<JournalReplayReport, JournalReplayError> {
    verify_with_record_checks(raw_bundle, expected, trust, checkpoint, |_| Ok(()))
}

/// Crate-private resource reconstruction observes validated identity and bytes.
/// Observations are tentative until terminal and witness checks also succeed;
/// the resource consumer keeps all reconstruction state private until then.
#[derive(Clone, Copy)]
pub(crate) struct ReplayRecordView<'a> {
    pub occurrence: &'a str,
    pub effect: &'a str,
    pub transition: &'a str,
    pub phase: Phase,
    pub predecessor: Option<&'a str>,
    pub semantics: &'a [u8],
    pub applies_effect: bool,
}

pub(crate) fn verify_with_record_checks(
    raw_bundle: &[u8],
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    checkpoint: Option<&WitnessCheckpoint>,
    mut check_record: impl FnMut(ReplayRecordView<'_>) -> Result<(), JournalReplayError>,
) -> Result<JournalReplayReport, JournalReplayError> {
    use JournalReplayError::{Coverage, Integrity};
    let bundle: JournalReplayBundle = strict(raw_bundle)?;
    if bundle.records.len() > MAX_FRAMES || expected.roster.occurrences.len() > MAX_FRAMES {
        return Err(JournalReplayError::Budget);
    }
    if bundle.schema != REPLAY_BUNDLE_SCHEMA
        || expected.schema != REPLAY_EXPECTATION_SCHEMA
        || expected.roster.schema != WITNESS_ROSTER_SCHEMA
        || !validate_context(&expected.context)
        || !identifier(expected.producer.as_str())
        || !identifier(&expected.binding.target)
        || !identifier(&expected.replay_target)
    {
        return Err(JournalReplayError::Wire);
    }
    trust
        .validate()
        .map_err(|_| Integrity("journal witness trust root is invalid"))?;
    if let Some(bounds) = &expected.chronology
        && !identifier(&bounds.publication_witness)
    {
        return Err(JournalReplayError::Chronology(
            "first disclosure has no independently admitted witness",
        ));
    }
    if !bundle.binding.synthetic || !expected.binding.synthetic {
        return Err(Coverage("Sim replay cannot shed its synthetic provenance"));
    }
    if bundle.context != expected.context
        || expected.roster.context != expected.context
        || bundle.binding != expected.binding
    {
        return Err(Coverage(
            "journal scope, build or interpretation differs from the requested replay",
        ));
    }
    let class_admitted = match (bundle.binding.class, expected.requested_class) {
        (DeterminismClass::Exact, _) => true,
        (
            DeterminismClass::BitwisePortable,
            DeterminismClass::BitwisePortable
            | DeterminismClass::DeterministicPerIsa
            | DeterminismClass::ThreadVariant,
        ) => true,
        (
            DeterminismClass::DeterministicPerIsa,
            DeterminismClass::DeterministicPerIsa | DeterminismClass::ThreadVariant,
        ) => bundle.binding.target == expected.replay_target,
        _ => false,
    };
    if !class_admitted || bundle.binding.class == DeterminismClass::ThreadVariant {
        return Err(Coverage(
            "recorded determinism cannot meet the replay guarantee",
        ));
    }
    let mut roster = BTreeMap::new();
    for occurrence in &expected.roster.occurrences {
        if !identifier(&occurrence.occurrence)
            || roster
                .insert(occurrence.occurrence.as_str(), &occurrence.fingerprint)
                .is_some()
        {
            return Err(Coverage(
                "external occurrence roster is invalid or duplicated",
            ));
        }
    }
    if bundle.records.len() != roster.len() {
        return Err(Coverage(
            "journal does not contain the full external occurrence roster",
        ));
    }
    let mut occurrences = BTreeMap::new();
    let mut transitions: BTreeMap<String, IndexedTransition> = BTreeMap::new();
    let mut terminal = None;
    let mut previous = ExpectedParent::Genesis;
    let mut epoch = 0_u128;
    let mut original_effects = 0_u128;
    let mut aliases = 0_u128;
    for (index, record) in bundle.records.iter().enumerate() {
        let raw_frame = unhex(&record.frame_hex)?;
        let frame = decode_frame(&raw_frame)?;
        let frame_hash = blake3_wire_digest(&raw_frame);
        if frame.cell != expected.context.cell
            || frame.world != expected.context.world
            || frame.cut != expected.context.cut
            || frame.previous != previous
            || frame.sequence.value() != index as u128
            || frame.epoch.value() < epoch
        {
            return Err(Integrity(
                "journal frame context, parent, sequence or epoch mismatch",
            ));
        }
        epoch = frame.epoch.value();
        let raw_payload = unhex(&record.payload_hex)?;
        if raw_payload.len() as u128 != frame.body_bytes.value()
            || blake3_wire_digest(&raw_payload) != frame.body
        {
            return Err(Integrity("journal payload digest or byte length mismatch"));
        }
        let payload: Payload = strict(&raw_payload)?;
        if payload.schema != "fquarry.journal-effect.v1"
            || canonicalize_jcs(payload.semantics.as_bytes(), REPLAY_BUDGET)?
                != payload.semantics.as_bytes()
        {
            return Err(Integrity("journal semantic payload is not canonical"));
        }
        let identity = frame
            .identity
            .as_ref()
            .ok_or(Integrity("journal identity is missing"))?;
        validate_identity(identity)?;
        let fingerprint = fingerprint(identity, payload.semantics.as_bytes())?;
        if roster.get(identity.occurrence.as_str()).copied() != Some(&fingerprint) {
            return Err(Coverage(
                "journal occurrence is missing, changed or outside the external roster",
            ));
        }
        if occurrences
            .insert(identity.occurrence.clone(), fingerprint.clone())
            .is_some()
        {
            return Err(Integrity("journal contains a duplicate occurrence"));
        }
        let disposition = RecordedDisposition {
            frame: frame_hash.clone(),
            sequence: frame.sequence,
            disposition: frame.disposition,
        };
        match &payload.original {
            Some(original) => {
                let prior = transitions
                    .get(&identity.transition)
                    .ok_or(Integrity("alias has no original successful transition"))?;
                if prior.fingerprint != fingerprint
                    || prior.receipt != *original
                    || original.disposition != frame.disposition
                {
                    return Err(Integrity("alias does not bind its original disposition"));
                }
                aliases += 1;
            }
            None => {
                if transitions.contains_key(&identity.transition) {
                    return Err(Integrity(
                        "duplicate transition was recorded as a new original",
                    ));
                }
                if frame.disposition != Disposition::Refused {
                    if (identity.phase == Phase::Corrected)
                        != (frame.disposition == Disposition::Compensated)
                    {
                        return Err(Integrity("effect phase and disposition disagree"));
                    }
                    if identity.phase == Phase::Corrected && identity.predecessor.is_none() {
                        return Err(Integrity("correction has no predecessor"));
                    }
                    if let Some(predecessor) = &identity.predecessor {
                        let prior = transitions
                            .get(predecessor)
                            .ok_or(Integrity("transition predecessor is not committed"))?;
                        if prior.effect != identity.effect || predecessor == &identity.transition {
                            return Err(Integrity(
                                "transition predecessor has a different business effect",
                            ));
                        }
                    }
                    transitions.insert(
                        identity.transition.clone(),
                        IndexedTransition {
                            effect: identity.effect.clone(),
                            fingerprint,
                            receipt: disposition,
                        },
                    );
                    original_effects += 1;
                }
            }
        }
        check_record(ReplayRecordView {
            occurrence: &identity.occurrence,
            effect: &identity.effect,
            transition: &identity.transition,
            phase: identity.phase,
            predecessor: identity.predecessor.as_deref(),
            semantics: payload.semantics.as_bytes(),
            applies_effect: payload.original.is_none() && frame.disposition != Disposition::Refused,
        })?;
        terminal = Some(JournalTerminal {
            head: frame_hash.clone(),
            sequence: frame.sequence,
        });
        previous = ExpectedParent::Head(frame_hash);
    }
    if terminal != bundle.terminal || terminal != expected.terminal {
        return Err(Coverage(
            "journal terminal differs from independently selected head",
        ));
    }
    let journal_digest = blake3_wire_digest(raw_bundle);
    let roster_digest = expected.roster.digest()?;
    let (disposition, chronology) = match checkpoint {
        None => (
            ReplayDisposition::LocalHistorical,
            ChronologyDisposition::UnwitnessedTime,
        ),
        Some(checkpoint) => {
            check_checkpoint(checkpoint, expected, trust, &journal_digest, &roster_digest)?;
            (
                ReplayDisposition::VerifiedWithinScope,
                if expected.chronology.is_some() {
                    ChronologyDisposition::WitnessedBeforeBothBounds
                } else {
                    ChronologyDisposition::NotRequested
                },
            )
        }
    };
    Ok(JournalReplayReport {
        schema: "fquarry.journal-replay-report.v1".into(),
        disposition,
        chronology,
        journal_digest,
        context: bundle.context,
        binding: bundle.binding,
        terminal,
        requested_class: expected.requested_class,
        replay_target: expected.replay_target.clone(),
        roster_digest,
        occurrences: ExactU128(occurrences.len() as u128),
        original_effects: ExactU128(original_effects),
        aliases: ExactU128(aliases),
        appended_frames: ExactU128(0),
    })
}

fn check_checkpoint(
    checkpoint: &WitnessCheckpoint,
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    journal_digest: &WireDigest,
    roster_digest: &WireDigest,
) -> Result<(), JournalReplayError> {
    use JournalReplayError::{Chronology, Coverage};
    authenticate_checkpoint(checkpoint, expected, trust)?;
    if &checkpoint.journal_digest != journal_digest
        || &checkpoint.roster_digest != roster_digest
        || checkpoint.terminal != expected.terminal
    {
        return Err(Coverage(
            "checkpoint is bound to another journal, roster or terminal",
        ));
    }
    if let Some(bounds) = &expected.chronology {
        if !identifier(&bounds.publication_witness) {
            return Err(Chronology(
                "first disclosure has no independently admitted witness",
            ));
        }
        let upper = checkpoint
            .intake_upper
            .ok_or(Chronology("checkpoint lacks an intake upper bound"))?;
        if upper.as_nanos() >= bounds.deadline.as_nanos()
            || upper.as_nanos() >= bounds.first_disclosure_lower.as_nanos()
        {
            return Err(Chronology(
                "intake does not strictly precede both independent bounds",
            ));
        }
    }
    Ok(())
}

/// Whether a registered witness of this producer signed the checkpoint, whatever it says.
pub(crate) fn authenticate_checkpoint(
    checkpoint: &WitnessCheckpoint,
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
) -> Result<(), JournalReplayError> {
    use JournalReplayError::Integrity;
    trust
        .validate()
        .map_err(|_| Integrity("journal witness trust root is invalid"))?;
    if checkpoint.schema != CHECKPOINT_SCHEMA
        || checkpoint.producer != expected.producer
        || checkpoint.witness == checkpoint.producer
        || !identifier(checkpoint.witness.as_str())
        || !identifier(&checkpoint.signature.key_id)
        || checkpoint.signature.algorithm != "ed25519"
        || !trust
            .trusted_principals
            .iter()
            .any(|key| key.principal == expected.producer)
    {
        return Err(Integrity(
            "checkpoint producer, witness or signature identity is invalid",
        ));
    }
    let key = trust
        .lookup_witness_key(&checkpoint.witness, &checkpoint.signature.key_id)
        .ok_or(Integrity(
            "checkpoint witness key is not independently trusted",
        ))?
        .verifying_key()
        .map_err(|_| Integrity("invalid witness verification key"))?;
    if key.is_weak() {
        return Err(Integrity("weak witness verification key"));
    }
    let signature = Signature::from_bytes(
        &decode_fixed_hex::<64>(&checkpoint.signature.signature_hex)
            .map_err(|_| Integrity("invalid witness signature encoding"))?,
    );
    key.verify_strict(&checkpoint.signing_preimage()?, &signature)
        .map_err(|_| Integrity("checkpoint signature failed"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Phase {
    Reserved,
    Fulfilled,
    Settled,
    Released,
    Corrected,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Disposition {
    Committed,
    Refused,
    Compensated,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Identity {
    occurrence: String,
    effect: String,
    transition: String,
    phase: Phase,
    predecessor: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordedDisposition {
    frame: WireDigest,
    sequence: ExactU128,
    disposition: Disposition,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frame {
    schema: String,
    cell: String,
    world: ReplayWorld,
    cut: String,
    epoch: ExactU128,
    sequence: ExactU128,
    previous: ExpectedParent,
    body: WireDigest,
    body_bytes: ExactU128,
    disposition: Disposition,
    identity: Option<Identity>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    schema: String,
    semantics: String,
    original: Option<RecordedDisposition>,
}
struct IndexedTransition {
    effect: String,
    fingerprint: WireDigest,
    receipt: RecordedDisposition,
}

fn validate_identity(identity: &Identity) -> Result<(), JournalReplayError> {
    if [&identity.occurrence, &identity.effect, &identity.transition]
        .into_iter()
        .any(|id| !identifier(id))
        || identity
            .predecessor
            .as_ref()
            .is_some_and(|id| !identifier(id))
    {
        return Err(JournalReplayError::Integrity(
            "invalid journal effect identity",
        ));
    }
    Ok(())
}

fn fingerprint(identity: &Identity, semantics: &[u8]) -> Result<WireDigest, JournalReplayError> {
    #[derive(Serialize)]
    struct Binding<'a> {
        effect: &'a str,
        transition: &'a str,
        phase: Phase,
        predecessor: &'a Option<String>,
    }
    let binding = to_jcs_bytes(
        &Binding {
            effect: &identity.effect,
            transition: &identity.transition,
            phase: identity.phase,
            predecessor: &identity.predecessor,
        },
        REPLAY_BUDGET,
    )?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"fquarry.effect-fingerprint.v1\0");
    hasher.update(&(binding.len() as u64).to_be_bytes());
    hasher.update(&binding);
    hasher.update(semantics);
    WireDigest::parse_hex(hasher.finalize().to_hex().as_str()).map_err(JournalReplayError::from)
}

fn unhex(encoded: &str) -> Result<Vec<u8>, JournalReplayError> {
    if !encoded.len().is_multiple_of(2) {
        return Err(JournalReplayError::Wire);
    }
    if encoded.len() > REPLAY_BUDGET.max_encoded_bytes {
        return Err(JournalReplayError::Budget);
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        _ => Err(JournalReplayError::Wire),
    };
    encoded
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| Ok((digit(pair[0])? << 4) | digit(pair[1])?))
        .collect()
}

fn decode_frame(raw: &[u8]) -> Result<Frame, JournalReplayError> {
    use JournalReplayError::Integrity;
    if raw.len() < 18 || &raw[..4] != b"FQRY" || raw[4..6] != [0, 1] {
        return Err(Integrity("journal frame header is invalid"));
    }
    let length = u64::from_be_bytes(raw[6..14].try_into().expect("checked header length"));
    if u128::from(length) + 18 != raw.len() as u128 {
        return Err(Integrity("journal frame length is invalid"));
    }
    let trailer = raw.len() - 4;
    let supplied = u32::from_be_bytes(raw[trailer..].try_into().expect("checked trailer length"));
    let mut crc = !0_u32;
    for &byte in &raw[..trailer] {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xedb8_8320
            } else {
                crc >> 1
            };
        }
    }
    if !crc != supplied {
        return Err(Integrity("journal frame checksum mismatch"));
    }
    let frame: Frame = strict(&raw[14..trailer])?;
    if frame.schema != "fquarry.journal-frame.v1"
        || frame.epoch.value() == 0
        || frame.epoch.value() > u64::MAX as u128
        || frame.sequence.value() > u64::MAX as u128
        || frame.body_bytes.value() > u64::MAX as u128
        || (frame.sequence.value() == 0) != matches!(frame.previous, ExpectedParent::Genesis)
    {
        return Err(Integrity(
            "journal frame schema, counter or genesis is invalid",
        ));
    }
    Ok(frame)
}
