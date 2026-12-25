//! Checkpoints, pinned cuts and collection (BD-059, §13.4, §13.7, G-DURABILITY-1). All records are
//! synthetic. A replay from genesis is what every answer is compared with.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::Barrier;
use std::sync::mpsc::{self, TryRecvError};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_core::time::AvailabilityBound;
use fquarry_ledger::CasError;
use fquarry_ledger::cell::{Cell, CellError, CellWriter, CommittedAppend};
use fquarry_ledger::checkpoint::{CheckpointTrust, Collection, LedgerCheckpoint, MAX_PINS};
use fquarry_ledger::effect::{
    EffectIdentity, EffectIndex, EffectPhase, EffectRequest, FrameDisposition,
};
use fquarry_ledger::fault::{BoundaryFaultHook, PublicationBoundary, StorageFailure};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits, JournalTip};
use fquarry_ledger::read_cut::{CutSelector, ReadCutRequest, ReadPurpose};
use fquarry_ledger::replay::interpret::{
    ARCHIVAL_DECODER_V1, InterpretationSpec, RULE_QUANTUM_0_5_ST_V2, RULE_QUANTUM_1_ST_V1,
    UPCAST_IDENTITY_V1, UPCAST_QUANTUM_SPLIT_HALF_ST_V2,
};
use fquarry_ledger::restore::{
    AuthenticatedBackup, create_authenticated_backup, restore_clean_host,
};
use fquarry_ledger::witness::{
    CHECKPOINT_SCHEMA, CheckpointSignature, JournalTerminal, WitnessCheckpoint,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use serde_json::{Value, json};

const READER: &str = "synthetic-reader-1";

fn context(world: &str) -> JournalContext {
    JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:checkpoints").unwrap(),
        SimWorldId::new(world).unwrap(),
        EvidenceCutId::new("cut:checkpoints").unwrap(),
    )
    .unwrap()
}

fn open(root: &Path) -> Cell {
    Cell::open(root, context("world:one"), JournalLimits::default()).unwrap()
}

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn digest(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}

fn whole_tons() -> InterpretationSpec {
    InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![UPCAST_IDENTITY_V1.into()],
        rules: RULE_QUANTUM_1_ST_V1.into(),
    }
}

/// What the witness with key 61 signs about `head`.
fn witnessed(head: Option<&JournalTip>) -> WitnessCheckpoint {
    let mut own = WitnessCheckpoint {
        schema: CHECKPOINT_SCHEMA.into(),
        producer: "synthetic-producer".into(),
        witness: "synthetic-witness".into(),
        journal_digest: digest(b"journal"),
        roster_digest: digest(b"roster"),
        terminal: head.map(JournalTerminal::from),
        intake_upper: None,
        signature: CheckpointSignature {
            algorithm: "ed25519".into(),
            key_id: "synthetic-witness-1".into(),
            signature_hex: String::new(),
        },
    };
    let signature = key(61).sign(&own.signing_preimage().unwrap());
    own.signature.signature_hex = hex(&signature.to_bytes());
    own
}

fn checkpoint(cell: &Cell, head: &JournalTip) -> Result<WireDigest, CellError> {
    let witness = key(61).verifying_key();
    let trust = CheckpointTrust {
        witness: &witness,
        interpretation: &whole_tons(),
    };
    cell.checkpoint(&witnessed(Some(head)), &trust)
}

struct Seen {
    reference: WireDigest,
    checkpoint: LedgerCheckpoint,
    tip: JournalTip,
    tail: usize,
    index: EffectIndex,
}

fn see(cell: &Cell, pin: Option<&str>) -> Result<Option<Seen>, CellError> {
    let witness = key(61).verifying_key();
    let trust = CheckpointTrust {
        witness: &witness,
        interpretation: &whole_tons(),
    };
    let read = cell.read_from_checkpoint(pin, &trust)?;
    Ok(read.map(|own| Seen {
        reference: own.reference().clone(),
        checkpoint: own.checkpoint().clone(),
        tip: own.tip().clone(),
        tail: own.tail().len(),
        index: own.effect_index().clone(),
    }))
}

fn request(occurrence: &str, transition: &str) -> EffectRequest {
    let identity = EffectIdentity {
        occurrence: OccurrenceId::new(occurrence).unwrap(),
        effect: DomainEffectKey::new("effect:tons").unwrap(),
        transition: EffectTransitionKey::new(transition).unwrap(),
        phase: EffectPhase::Reserved,
        predecessor: None,
    };
    let body = json!({"transition": transition}).to_string();
    EffectRequest::new(identity, body.as_bytes(), DecodeBudget::standard()).unwrap()
}

fn attempt(
    writer: &mut CellWriter,
    request: &EffectRequest,
    answer: FrameDisposition,
) -> CommittedAppend {
    let head = writer.cell().read().unwrap().tip().cloned();
    writer
        .commit(head.as_ref(), request, |_, _| Ok(answer))
        .unwrap()
}

/// One committed effect of its own.
fn commit(writer: &mut CellWriter, number: usize) -> JournalTip {
    let own = request(&format!("attempt:{number}"), &format!("ticket:{number}"));
    attempt(writer, &own, FrameDisposition::Committed).tip
}

/// The effect index of a replay from genesis up to `head`.
fn replayed(cell: &Cell, head: &JournalTip) -> EffectIndex {
    let request = ReadCutRequest {
        selector: CutSelector::At(Some(head.clone())),
        purpose: ReadPurpose::Historical,
        required: BTreeMap::new(),
        evaluated_at: AvailabilityBound::Unknown,
    };
    let read = cell.read_cut(&request, None).unwrap();
    assert_eq!(read.journal().tip(), Some(head));
    read.journal().effect_index().clone()
}

fn refusal<T>(result: Result<T, CellError>) -> (&'static str, u8) {
    let Err(error) = result else {
        panic!("this must be refused");
    };
    (error.code(), error.exit_code())
}

const CONFLICT: (&str, u8) = ("FQUARRY-REF-231", 6);
const INTEGRITY: (&str, u8) = ("FQUARRY-REF-232", 8);
const CONFIGURATION: (&str, u8) = ("FQUARRY-REF-235", 5);
const BUDGET: (&str, u8) = ("FQUARRY-REF-236", 8);

/// Put bytes into the object folder under their own name, as an interrupted publication leaves them.
fn stray(root: &Path, bytes: &[u8]) -> WireDigest {
    let own = digest(bytes);
    fs::write(root.join("objects").join(own.as_str()), bytes).unwrap();
    own
}

fn object(root: &Path, own: &WireDigest) -> Value {
    serde_json::from_slice(&fs::read(root.join("objects").join(own.as_str())).unwrap()).unwrap()
}

#[test]
fn a_read_from_a_checkpoint_equals_a_replay_with_every_retry() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    assert!(see(&cell, None).unwrap().is_none());
    let mut writer = cell.claim_writer().unwrap();
    commit(&mut writer, 0);
    let refused = request("attempt:refused", "ticket:1");
    attempt(&mut writer, &refused, FrameDisposition::Refused);
    let middle = commit(&mut writer, 1);
    let first = checkpoint(&cell, &middle).unwrap();

    // At its own head there is no tail, and the state is that of the head, not a later one.
    let at_head = see(&cell, None).unwrap().unwrap();
    assert_eq!((at_head.tail, &at_head.tip), (0, &middle));
    assert_eq!(at_head.index, replayed(&cell, &middle));
    assert_eq!(at_head.index.occurrence_count(), 3);

    // The tail brings a retry of what came before the checkpoint, under another occurrence.
    let again = request("attempt:again", "ticket:0");
    let alias = attempt(&mut writer, &again, FrameDisposition::Committed);
    assert_eq!((alias.kind, alias.result.sequence), (AppendKind::Alias, 0));
    let last = commit(&mut writer, 2);
    let own = see(&cell, None).unwrap().unwrap();
    assert_eq!((own.tail, &own.tip), (2, &last));
    assert_eq!(own.index, replayed(&cell, &last));
    assert_eq!(
        own.index.lookup(&again.identity().occurrence),
        Some(&alias.result)
    );
    let kept = own.index.lookup(&refused.identity().occurrence).unwrap();
    assert_eq!(
        (kept.sequence, kept.disposition),
        (1, FrameDisposition::Refused)
    );
    assert_eq!(
        (&own.reference, own.checkpoint.head.sequence.value()),
        (&first, 2)
    );

    // The same request gives the same checkpoint. A later head gives another one, with the same answer.
    assert_eq!(checkpoint(&cell, &middle).unwrap(), first);
    let second = checkpoint(&cell, &last).unwrap();
    assert_ne!(second, first);
    let whole = see(&cell, None).unwrap().unwrap();
    assert_eq!((whole.tail, whole.index), (0, own.index));
    assert_eq!(
        cell.audit_checkpoints().unwrap().checkpoint,
        Some(second.clone())
    );
    // It cannot be turned back.
    assert_eq!(refusal(checkpoint(&cell, &middle)), CONFLICT);
    assert_eq!(cell.roots().unwrap().checkpoint, Some(second));
}

/// A new writer has a higher epoch. The checkpoint carries that of its own head.
#[test]
fn a_checkpoint_reads_on_across_a_change_of_writers() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut first = cell.claim_writer().unwrap();
    commit(&mut first, 0);
    let mut second = cell.claim_writer().unwrap();
    let head = commit(&mut second, 1);
    let reference = checkpoint(&cell, &head).unwrap();
    assert_eq!(second.epoch(), 2);
    commit(&mut second, 2);
    let fence = fs::read(dir.path().join("FENCE")).unwrap();
    let mut third = cell.claim_writer().unwrap();

    // A record of writer 2 cannot come after one of writer 3.
    let roots = fs::read_to_string(dir.path().join("ROOTS")).unwrap();
    let mut forged = object(dir.path(), &reference);
    forged["epoch"] = json!("3");
    let forged = stray(dir.path(), forged.to_string().as_bytes());
    let control = roots.replace(reference.as_str(), forged.as_str());
    fs::write(dir.path().join("ROOTS"), control).unwrap();
    assert_eq!(refusal(see(&cell, None)), INTEGRITY);
    fs::write(dir.path().join("ROOTS"), roots).unwrap();

    let last = commit(&mut third, 3);
    let own = see(&cell, None).unwrap().unwrap();
    assert_eq!((own.checkpoint.epoch.value(), own.tail), (2, 2));
    assert_eq!(own.index, replayed(&cell, &last));
    // Nor can a record be newer than the fence.
    fs::write(dir.path().join("FENCE"), fence).unwrap();
    assert_eq!(refusal(see(&cell, None)), INTEGRITY);
}

/// A reader's own limits hold for what a checkpoint brings, too.
#[test]
fn a_checkpoint_larger_than_the_limits_of_its_reader_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    commit(&mut writer, 0);
    let limits = JournalLimits {
        max_frames: 2,
        ..JournalLimits::default()
    };
    let small = Cell::open_existing(dir.path(), context("world:one"), limits).unwrap();
    let head = commit(&mut writer, 1);
    checkpoint(&cell, &head).unwrap();
    assert!(see(&small, None).unwrap().is_some());
    // A retry is one more occurrence, though it commits nothing.
    let again = request("attempt:again", "ticket:0");
    let head = attempt(&mut writer, &again, FrameDisposition::Committed).tip;
    checkpoint(&cell, &head).unwrap();
    assert_eq!(refusal(see(&small, None)), BUDGET);
    assert!(see(&cell, None).unwrap().is_some());
}

/// §13.7: an old cut stays pinned while a writer goes on, checkpoints replace each other and the store is
/// collected. After its release the bytes that nothing names can go.
#[test]
fn a_pinned_cut_keeps_its_checkpoint_until_it_is_released() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    commit(&mut writer, 0);
    let covered = commit(&mut writer, 1);
    let old = checkpoint(&cell, &covered).unwrap();
    let cut = commit(&mut writer, 2);
    cell.pin("audit", &cut).unwrap();
    // This cut is older than the checkpoint, so its pin has none.
    let early = JournalTip::new(
        cell.read().unwrap().entries()[0]
            .recorded_at()
            .frame
            .clone(),
        0,
    );
    cell.pin("early", &early).unwrap();
    assert!(see(&cell, Some("early")).unwrap().is_none());

    let last = commit(&mut writer, 3);
    let new = checkpoint(&cell, &last).unwrap();
    let before = (replayed(&cell, &cut), replayed(&cell, &last));
    assert_eq!(cell.collectable().unwrap(), Collection::default());
    assert_eq!(cell.collect().unwrap(), Collection::default());
    let pinned = see(&cell, Some("audit")).unwrap().unwrap();
    assert_eq!(
        (&pinned.reference, &pinned.tip, pinned.tail),
        (&old, &cut, 1)
    );
    assert_eq!(pinned.index, before.0);

    let loose = object(dir.path(), &old);
    assert!(cell.release("audit").unwrap());
    assert!(!cell.release("audit").unwrap());
    assert_eq!(refusal(see(&cell, Some("audit"))), CONFLICT);
    let expected = cell.collectable().unwrap();
    let mut names: Vec<_> = expected.objects.keys().map(WireDigest::as_str).collect();
    let mut wanted = vec![
        old.as_str(),
        loose["anchor"].as_str().unwrap(),
        loose["snapshot"].as_str().unwrap(),
    ];
    names.sort_unstable();
    wanted.sort_unstable();
    assert_eq!(names, wanted);
    for (own, bytes) in &expected.objects {
        let file = dir.path().join("objects").join(own.as_str());
        assert_eq!(fs::metadata(file).unwrap().len(), *bytes);
    }
    assert_eq!(cell.collect().unwrap(), expected);
    assert_eq!(cell.collect().unwrap(), Collection::default());

    // Both cuts read as before, and the writer goes on.
    assert_eq!((replayed(&cell, &cut), replayed(&cell, &last)), before);
    assert_eq!(cell.audit_checkpoints().unwrap().checkpoint, Some(new));
    commit(&mut writer, 4);
    assert_eq!(see(&cell, None).unwrap().unwrap().tail, 1);
}

#[test]
fn a_running_writer_loses_nothing_to_checkpoints_and_collections() {
    const COMMITS: usize = 24;
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    commit(&mut writer, 0);
    // The channel closes when the writer is done, also if it fails.
    let (busy, ended) = mpsc::channel::<()>();
    let answered = std::thread::scope(|scope| {
        let running = scope.spawn(move || {
            let _busy = busy;
            (1..COMMITS)
                .map(|number| commit(&mut writer, number))
                .collect::<Vec<_>>()
        });
        // A second collector, at any moment of what the loop below does.
        let shared = &cell;
        scope.spawn(move || {
            while ended.try_recv() == Err(TryRecvError::Empty) {
                shared.collect().unwrap();
            }
        });
        let mut rounds = 0;
        while !running.is_finished() || rounds == 0 {
            let head = cell.read().unwrap().tip().cloned().unwrap();
            checkpoint(&cell, &head).unwrap();
            cell.pin("latest", &head).unwrap();
            cell.collect().unwrap();
            let pinned = see(&cell, Some("latest")).unwrap().unwrap();
            assert_eq!(pinned.index, replayed(&cell, &head));
            assert!(cell.release("latest").unwrap());
            rounds += 1;
        }
        running.join().unwrap()
    });
    let journal = cell.read().unwrap();
    assert_eq!(journal.entries().len(), COMMITS);
    for tip in &answered {
        let at = usize::try_from(tip.sequence()).unwrap();
        assert_eq!(&journal.entries()[at].recorded_at().frame, tip.digest());
    }
    cell.audit_checkpoints().unwrap();
}

/// A process that dies before the head is replaced leaves objects that nothing names. While the outcome is
/// open nothing is removed.
#[test]
fn an_interrupted_publication_leaves_only_what_can_be_collected() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    let head = commit(&mut writer, 0);
    let next = request("attempt:1", "ticket:1");
    let crash = |writer: &mut CellWriter, at| {
        let hook = BoundaryFaultHook::new(at, StorageFailure::ProcessCrash);
        let admit = |_: &_, _: &_| Ok(FrameDisposition::Committed);
        writer
            .commit_with_fault_hook(Some(&head), &next, admit, &hook)
            .unwrap_err()
    };
    crash(&mut writer, PublicationBoundary::FrameInstall);
    let left = cell.collect().unwrap();
    assert_eq!((left.objects.len(), left.staged, left.foreign), (1, 1, 0));
    assert_eq!(cell.collectable().unwrap(), Collection::default());

    let mut writer = cell.claim_writer().unwrap();
    crash(&mut writer, PublicationBoundary::HeadAtomicRename);
    let unknown = ("FQUARRY-REF-310", 9);
    assert_eq!(refusal(cell.collect()), unknown);
    assert_eq!(refusal(cell.collectable()), unknown);
    assert_eq!(refusal(checkpoint(&cell, &head)), unknown);
    assert_eq!(refusal(cell.pin("cut", &head)), unknown);
    assert_eq!(refusal(cell.release("cut")), unknown);
    assert_eq!(refusal(see(&cell, None)), unknown);
    assert_eq!(refusal(cell.roots()), unknown);
    cell.recover().unwrap();
    cell.collect().unwrap();
    let mut writer = cell.claim_writer().unwrap();
    attempt(&mut writer, &next, FrameDisposition::Committed);
    assert_eq!(cell.read().unwrap().entries().len(), 2);
}

#[test]
fn a_checkpoint_needs_a_signed_head_of_this_journal() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    let head = commit(&mut writer, 0);
    let witness = key(61).verifying_key();
    let spec = whole_tons();
    let trust = CheckpointTrust {
        witness: &witness,
        interpretation: &spec,
    };
    let good = witnessed(Some(&head));
    let ask = |anchor: &WitnessCheckpoint| refusal(cell.checkpoint(anchor, &trust));

    let stranger = key(62).verifying_key();
    let distrust = CheckpointTrust {
        witness: &stranger,
        ..trust
    };
    assert_eq!(refusal(cell.checkpoint(&good, &distrust)), INTEGRITY);
    let mut other = good.clone();
    other.producer = "somebody-else".into();
    assert_eq!(ask(&other), INTEGRITY);
    let mut other = good.clone();
    other.signature.algorithm = "none".into();
    assert_eq!(ask(&other), INTEGRITY);
    // A signature over another schema is good for that schema only.
    let mut other = good.clone();
    other.schema = "fquarry.witness-checkpoint.v2".into();
    let signature = key(61).sign(&other.signing_preimage().unwrap());
    other.signature.signature_hex = hex(&signature.to_bytes());
    assert_eq!(ask(&other), INTEGRITY);

    assert_eq!(ask(&witnessed(None)), CONFIGURATION);
    let elsewhere = JournalTip::new(digest(b"a fork"), 0);
    assert_eq!(ask(&witnessed(Some(&elsewhere))), CONFLICT);
    let beyond = JournalTip::new(head.digest().clone(), 1);
    assert_eq!(ask(&witnessed(Some(&beyond))), CONFLICT);
    let unknown = InterpretationSpec {
        rules: "rules_of_nobody".into(),
        ..whole_tons()
    };
    let unreadable = CheckpointTrust {
        interpretation: &unknown,
        ..trust
    };
    assert_eq!(refusal(cell.checkpoint(&good, &unreadable)), BUDGET);
    // None of these has left a checkpoint or an object.
    assert_eq!(cell.roots().unwrap().checkpoint, None);
    assert_eq!(cell.collectable().unwrap(), Collection::default());

    // A reader who trusts another witness or reads by other rules gets no answer from it.
    cell.checkpoint(&good, &trust).unwrap();
    let half_tons = InterpretationSpec {
        decoder: ARCHIVAL_DECODER_V1.into(),
        upcasts: vec![
            UPCAST_IDENTITY_V1.into(),
            UPCAST_QUANTUM_SPLIT_HALF_ST_V2.into(),
        ],
        rules: RULE_QUANTUM_0_5_ST_V2.into(),
    };
    let revised = CheckpointTrust {
        interpretation: &half_tons,
        ..trust
    };
    assert_eq!(refusal(cell.read_from_checkpoint(None, &revised)), CONFLICT);
    assert_eq!(
        refusal(cell.read_from_checkpoint(None, &distrust)),
        INTEGRITY
    );
    assert!(cell.read_from_checkpoint(None, &trust).unwrap().is_some());
}

#[test]
fn a_pin_has_a_name_and_a_head_of_this_journal() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    let first = commit(&mut writer, 0);
    let second = commit(&mut writer, 1);
    for name in ["", "two words", "bell\u{7}", &"x".repeat(129)] {
        assert_eq!(refusal(cell.pin(name, &first)), CONFIGURATION, "{name:?}");
    }
    let elsewhere = JournalTip::new(digest(b"a fork"), 1);
    assert_eq!(refusal(cell.pin("cut", &elsewhere)), CONFLICT);
    cell.pin("cut", &first).unwrap();
    cell.pin("cut", &first).unwrap();
    assert_eq!(refusal(cell.pin("cut", &second)), CONFLICT);
    let names: Vec<String> = (1..MAX_PINS).map(|own| format!("{own:0>128}")).collect();
    for name in &names {
        cell.pin(name, &second).unwrap();
    }
    // The size limit of the roots file would refuse this pin too, but would not say why.
    let full = cell.pin("one-too-many", &second);
    let reason = full.as_ref().unwrap_err().to_string();
    assert!(reason.contains("no room for another pin"), "{reason}");
    assert_eq!(refusal(full), BUDGET);
    // A pin that is there can be asked for again even then, and keeps the checkpoint it has.
    let reference = checkpoint(&cell, &first).unwrap();
    cell.pin("cut", &first).unwrap();
    assert_eq!(cell.roots().unwrap().pins["cut"].checkpoint, None);
    assert!(cell.release("cut").unwrap());
    cell.pin("cut", &first).unwrap();
    let roots = cell.audit_checkpoints().unwrap();
    assert_eq!(roots.pins.len(), MAX_PINS);
    assert_eq!(roots.pins["cut"].checkpoint, Some(reference));
    assert_eq!(roots.pins["cut"].head, JournalTerminal::from(&first));
}

#[test]
fn pins_that_are_set_at_the_same_time_are_all_kept() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let head = commit(&mut cell.claim_writer().unwrap(), 0);
    let names: Vec<String> = (0..MAX_PINS).map(|own| format!("reader-{own}")).collect();
    std::thread::scope(|scope| {
        for name in &names {
            scope.spawn(|| cell.pin(name, &head).unwrap());
        }
    });
    assert_eq!(cell.roots().unwrap().pins.len(), MAX_PINS);
    std::thread::scope(|scope| {
        for name in &names {
            scope.spawn(|| assert!(cell.release(name).unwrap()));
        }
    });
    assert!(cell.roots().unwrap().pins.is_empty());
}

#[test]
fn of_checkpoints_that_are_made_at_the_same_time_the_newest_stays() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut writer = cell.claim_writer().unwrap();
    for round in 0..8 {
        let numbers = round * 4..round * 4 + 4;
        let heads: Vec<JournalTip> = numbers.map(|own| commit(&mut writer, own)).collect();
        // The newest starts first, so that without the lock an older one would often finish after it.
        std::thread::scope(|scope| {
            for head in heads.iter().rev() {
                scope.spawn(|| {
                    let made = checkpoint(&cell, head);
                    assert!(made.is_ok() || refusal(made) == CONFLICT);
                });
            }
        });
        let read = see(&cell, None).unwrap().unwrap();
        assert_eq!((read.tail, &read.tip), (0, &heads[3]), "round {round}");
    }
    cell.audit_checkpoints().unwrap();
}

/// Damage stops the reader, the audit and the collection alike, and a collection that stops removes nothing.
#[test]
fn a_damaged_checkpoint_is_refused_and_nothing_is_collected() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let cell = open(root);
    let mut writer = cell.claim_writer().unwrap();
    let head = commit(&mut writer, 0);
    let reference = checkpoint(&cell, &head).unwrap();
    let leftover = stray(root, b"left by a crash");
    let own = object(root, &reference);
    let roots = fs::read_to_string(root.join("ROOTS")).unwrap();
    let in_objects = |name: &str| root.join("objects").join(name);
    let all_refuse = |case: &str, expected| {
        assert_eq!(refusal(see(&cell, None)), expected, "{case}: read");
        assert_eq!(refusal(cell.audit_checkpoints()), expected, "{case}: audit");
        assert_eq!(refusal(cell.collect()), expected, "{case}: collect");
        assert!(in_objects(leftover.as_str()).exists(), "{case}");
    };

    for part in [
        reference.as_str(),
        own["anchor"].as_str().unwrap(),
        own["snapshot"].as_str().unwrap(),
    ] {
        let file = in_objects(part);
        let bytes = fs::read(&file).unwrap();
        fs::write(&file, b"{}").unwrap();
        all_refuse("other bytes", INTEGRITY);
        let aside = root.join("aside");
        fs::rename(&file, &aside).unwrap();
        all_refuse("missing", INTEGRITY);
        fs::rename(&aside, &file).unwrap();
        fs::write(&file, bytes).unwrap();
    }

    // Whole objects under their right names, but not what the journal or the witness says.
    let replaced = |field: &str, value: Value| {
        let mut forged = own.clone();
        forged[field] = value;
        let name = stray(root, forged.to_string().as_bytes());
        roots.replace(reference.as_str(), name.as_str())
    };
    let head_of = |sequence: &str| json!({"head": head.digest(), "sequence": sequence});
    let nowhere = json!({"cell": "company:synthetic", "cut": "cut:checkpoints", "world": {}});
    let mut elsewhere = own["context"].clone();
    elsewhere["cut"] = json!("cut:elsewhere");
    let spaced = stray(root, format!("{own} ").as_bytes());
    for (case, control, expected) in [
        (
            "not canonical",
            roots.replace(reference.as_str(), spaced.as_str()),
            INTEGRITY,
        ),
        (
            "schema",
            replaced("schema", json!("fquarry.ledger-checkpoint.v2")),
            INTEGRITY,
        ),
        (
            "policy",
            replaced("retention", json!("drop-everything")),
            INTEGRITY,
        ),
        ("head", replaced("head", head_of("1")), INTEGRITY),
        ("no world", replaced("context", nowhere), INTEGRITY),
        ("another cut", replaced("context", elsewhere), CONFLICT),
        (
            "roots",
            roots.replace("cell-roots.v1", "cell-roots.v2"),
            INTEGRITY,
        ),
        ("spelling", format!("{roots} "), INTEGRITY),
    ] {
        fs::write(root.join("ROOTS"), control).unwrap();
        all_refuse(case, expected);
    }
    // The reader sees that these do not describe the snapshot. The epoch only an audit can tell.
    let mut snapshot = object(
        root,
        &WireDigest::parse_hex(own["snapshot"].as_str().unwrap()).unwrap(),
    );
    snapshot["schema"] = json!("fquarry.ledger-snapshot.v2");
    let snapshot = stray(root, snapshot.to_string().as_bytes());
    for (field, value) in [
        ("snapshot", json!(snapshot)),
        ("exact_effect_index", json!(digest(b"x"))),
        ("reachability", json!(digest(b"x"))),
        ("epoch", json!("0")),
    ] {
        fs::write(root.join("ROOTS"), replaced(field, value)).unwrap();
        assert_eq!(refusal(cell.audit_checkpoints()), INTEGRITY, "{field}");
        if field != "epoch" {
            assert_eq!(refusal(see(&cell, None)), INTEGRITY, "{field}");
        }
    }
    // An epoch above the fence is refused at once.
    fs::write(root.join("ROOTS"), replaced("epoch", json!("9"))).unwrap();
    assert_eq!(refusal(see(&cell, None)), INTEGRITY);

    fs::write(root.join("ROOTS"), &roots).unwrap();
    assert!(see(&cell, None).unwrap().is_some());
    assert!(cell.collect().unwrap().objects.contains_key(&leftover));
}

/// A checkpoint of one cell says nothing about another, even if every record looks alike.
#[test]
fn a_checkpoint_of_another_world_is_refused() {
    let dirs = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let one = open(dirs[0].path());
    let head = commit(&mut one.claim_writer().unwrap(), 0);
    let reference = checkpoint(&one, &head).unwrap();
    let limits = JournalLimits::default();
    let two = Cell::open(dirs[1].path(), context("world:two"), limits).unwrap();
    let own = commit(&mut two.claim_writer().unwrap(), 0);
    checkpoint(&two, &own).unwrap();
    for file in fs::read_dir(dirs[0].path().join("objects")).unwrap() {
        let file = file.unwrap();
        fs::copy(
            file.path(),
            dirs[1].path().join("objects").join(file.file_name()),
        )
        .unwrap();
    }
    fs::copy(dirs[0].path().join("ROOTS"), dirs[1].path().join("ROOTS")).unwrap();
    assert_eq!(two.roots().unwrap().checkpoint, Some(reference));
    assert_eq!(refusal(see(&two, None)), CONFLICT);
    assert_eq!(refusal(two.audit_checkpoints()), CONFLICT);
    assert_eq!(refusal(two.collect()), CONFLICT);
}

/// The journal is shorter than its checkpoint, or another journal has grown from the same start.
#[test]
fn a_head_that_does_not_come_after_the_checkpoint_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let cell = open(root);
    let empty = fs::read(root.join("HEAD")).unwrap();
    let mut writer = cell.claim_writer().unwrap();
    commit(&mut writer, 0);
    let start = fs::read(root.join("HEAD")).unwrap();
    let head = commit(&mut writer, 1);
    let whole = fs::read(root.join("HEAD")).unwrap();
    let place = |control: &[u8]| fs::write(root.join("HEAD"), control).unwrap();

    // A pinned cut is missing. That is enough, without any checkpoint.
    cell.pin("cut", &head).unwrap();
    place(&start);
    assert_eq!(refusal(cell.audit_checkpoints()), CONFLICT);
    assert_eq!(refusal(cell.collect()), CONFLICT);
    place(&whole);
    cell.release("cut").unwrap();
    checkpoint(&cell, &head).unwrap();

    place(&empty);
    assert_eq!(refusal(see(&cell, None)), INTEGRITY);
    assert_eq!(refusal(cell.audit_checkpoints()), CONFLICT);
    assert_eq!(refusal(cell.collect()), CONFLICT);
    place(&start);
    assert_eq!(refusal(see(&cell, None)), CONFLICT);
    // Other records after the same start: as long as the checkpoint, then longer, and still not its journal.
    for number in [7, 8] {
        commit(&mut writer, number);
        assert_eq!(refusal(see(&cell, None)), CONFLICT);
        assert_eq!(refusal(cell.audit_checkpoints()), CONFLICT);
        assert_eq!(refusal(cell.collect()), CONFLICT);
    }
}

#[test]
fn collectors_at_the_same_time_remove_each_leftover_once() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    commit(&mut cell.claim_writer().unwrap(), 0);
    for round in 0..8 {
        let left: Vec<WireDigest> = (0..40)
            .map(|own| stray(dir.path(), format!("left {round} {own}").as_bytes()))
            .collect();
        let start = Barrier::new(4);
        let removed: Vec<WireDigest> = std::thread::scope(|scope| {
            let collectors: Vec<_> = (0..4)
                .map(|_| {
                    scope.spawn(|| {
                        start.wait();
                        cell.collect().unwrap().objects
                    })
                })
                .collect();
            let each = collectors.into_iter().map(|own| own.join().unwrap());
            each.flat_map(BTreeMap::into_keys).collect()
        });
        assert_eq!(removed.len(), left.len(), "round {round}");
        assert_eq!(BTreeSet::from_iter(removed), BTreeSet::from_iter(left));
    }
}

#[test]
fn a_collection_leaves_foreign_names_and_stops_at_what_it_cannot_judge() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let cell = open(root);
    commit(&mut cell.claim_writer().unwrap(), 0);
    let objects = root.join("objects");
    fs::write(objects.join("README"), b"put here by hand").unwrap();
    fs::write(objects.join("notes.part"), b"not a staging name").unwrap();
    fs::write(objects.join(".keep"), b"not a staging name either").unwrap();
    fs::write(objects.join(".half.1.2.part"), b"half").unwrap();
    let leftover = stray(root, b"left by a crash");
    let expected = Collection {
        objects: BTreeMap::from([(leftover.clone(), 15)]),
        staged: 1,
        foreign: 3,
    };
    assert_eq!(cell.collectable().unwrap(), expected);

    // Something in the place of an object that is no file.
    let folder = objects.join(digest(b"a folder").as_str());
    fs::create_dir(&folder).unwrap();
    assert_eq!(refusal(cell.collect()), INTEGRITY);
    fs::remove_dir(&folder).unwrap();
    // An exchange names a body that this module knows nothing about.
    let exchange = root.join("exchanges").join(digest(b"manifest").as_str());
    fs::write(&exchange, b"{}").unwrap();
    assert_eq!(refusal(cell.collect()), CONFIGURATION);
    fs::remove_file(&exchange).unwrap();
    assert!(objects.join(leftover.as_str()).exists());

    assert_eq!(cell.collect().unwrap(), expected);
    assert!(!objects.join(leftover.as_str()).exists());
    assert!(!objects.join(".half.1.2.part").exists());
    for kept in ["README", "notes.part", ".keep"] {
        assert!(objects.join(kept).exists(), "{kept}");
    }
}

#[test]
fn a_new_cell_is_not_started_over_old_roots() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("old");
    let cell = open(&old);
    cell.release("nothing").unwrap();
    let new = dir.path().join("new");
    fs::create_dir(&new).unwrap();
    fs::copy(old.join("ROOTS"), new.join("ROOTS")).unwrap();
    let limits = JournalLimits::default();
    assert_eq!(
        refusal(Cell::open(&new, context("world:one"), limits)),
        INTEGRITY
    );
    // A lock would tell the next opener that somebody has begun to initialize the cell.
    assert!(!new.join("LOCK").exists());
}

fn backup(root: &Path) -> AuthenticatedBackup {
    let readers = vec![READER.to_owned()];
    create_authenticated_backup(root, &context("world:one"), &key(63), "backup-1", readers).unwrap()
}

fn restore(
    backup: &AuthenticatedBackup,
    to: &Path,
    head: &JournalTip,
) -> Result<Cell, (&'static str, u8)> {
    let key = key(63).verifying_key();
    restore_clean_host(
        backup,
        to,
        &context("world:one"),
        &key,
        READER,
        head.digest(),
    )
    .map_err(|error| (error.code, error.exit_code))
}

/// Give a changed backup a valid signature, so that only its content is wrong.
fn signed_again(mut own: AuthenticatedBackup) -> AuthenticatedBackup {
    let files = fquarry_wire::canonical::to_jcs_bytes(
        &own.files_hex,
        DecodeBudget::new(8 * 1024 * 1024, 16 * 1024 * 1024, 16, 65_536),
    );
    own.manifest.raw_bytes = digest(&files.unwrap()).as_str().into();
    let signature = key(63).sign(&own.manifest.signing_preimage().unwrap());
    own.manifest.signature.signature_hex = hex(&signature.to_bytes());
    own
}

#[test]
fn a_restored_cell_has_the_checkpoint_that_its_backup_names() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    let head = commit(&mut writer, 0);
    assert_eq!(backup(&root).manifest.checkpoint, "genesis");
    let reference = checkpoint(&cell, &head).unwrap();
    let last = commit(&mut writer, 1);
    cell.pin("audit", &last).unwrap();
    let own = backup(&root);
    assert_eq!(own.manifest.checkpoint, reference.as_str());

    let restored = restore(&own, &dir.path().join("clean"), &last).unwrap();
    assert_eq!(restored.roots().unwrap(), cell.roots().unwrap());
    let read = see(&restored, None).unwrap().unwrap();
    assert_eq!((read.tail, read.index), (1, replayed(&cell, &last)));
    // An old request gets its old answer and posts nothing.
    let mut writer = restored.claim_writer().unwrap();
    let again = attempt(
        &mut writer,
        &request("attempt:0", "ticket:0"),
        FrameDisposition::Committed,
    );
    assert_eq!(
        (again.kind, again.result.sequence, again.tip),
        (AppendKind::ExactRetry, 0, last.clone())
    );

    let mut other = own.clone();
    other.manifest.checkpoint = "genesis".into();
    let to = |name: &str| dir.path().join(name);
    assert!(matches!(
        restore(&signed_again(other), &to("a"), &last),
        Err(INTEGRITY)
    ));
    let mut other = own.clone();
    other.files_hex.remove("ROOTS").unwrap();
    assert!(matches!(
        restore(&signed_again(other), &to("b"), &last),
        Err(INTEGRITY)
    ));
    let snapshot = object(&root, &reference)["snapshot"].clone();
    let mut other = own.clone();
    let file = format!("objects/{}", snapshot.as_str().unwrap());
    other.files_hex.remove(&file).unwrap();
    assert!(matches!(
        restore(&signed_again(other), &to("c"), &last),
        Err(INTEGRITY)
    ));
    // The witness has seen a later head than the backup holds.
    let later = commit(&mut cell.claim_writer().unwrap(), 2);
    assert!(matches!(
        restore(&own, &to("d"), &later),
        Err(("FQUARRY-REF-233", 8))
    ));
    for name in ["a", "b", "c", "d"] {
        assert!(!to(name).exists());
    }
    // A backup of a damaged checkpoint is not made.
    let file = root.join("objects").join(snapshot.as_str().unwrap());
    fs::write(file, b"{}").unwrap();
    let readers = vec![READER.to_owned()];
    let error =
        create_authenticated_backup(&root, &context("world:one"), &key(63), "backup-1", readers);
    let error = error.unwrap_err();
    assert_eq!((error.code, error.exit_code), INTEGRITY);
}

/// The copied files and the head that the manifest names belong to one moment, whatever a writer does.
#[test]
fn a_backup_beside_a_running_writer_can_be_restored() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    let mut writer = cell.claim_writer().unwrap();
    // Every checkpoint is replayed after the look at the head and before the copy. In that time a writer would
    // come in between if the backup did not hold the lock.
    for number in 0..MAX_PINS {
        let head = commit(&mut writer, number);
        checkpoint(&cell, &head).unwrap();
        cell.pin(&format!("cut-{number}"), &head).unwrap();
    }
    let backups = std::thread::scope(|scope| {
        let running = scope.spawn(|| {
            for number in MAX_PINS..MAX_PINS + 30 {
                commit(&mut writer, number);
            }
        });
        let mut backups = vec![backup(&root)];
        while !running.is_finished() && backups.len() < 8 {
            backups.push(backup(&root));
        }
        running.join().unwrap();
        backups
    });
    for (number, own) in backups.iter().enumerate() {
        let head = JournalTip::new(own.manifest.witnessed_head.clone(), 0);
        let to = dir.path().join(format!("clean-{number}"));
        assert!(restore(own, &to, &head).is_ok(), "backup {number}");
    }
}

#[derive(Clone, Debug)]
enum Step {
    New,
    Refused,
    /// An older effect under a new occurrence.
    Repeat(prop::sample::Index),
    NewWriter,
    Checkpoint(prop::sample::Index),
    Pin(u8, prop::sample::Index),
    Release(u8),
    Collect,
    Leftover,
    Backup,
}

/// INV-LEDGER-1, G-DURABILITY-1: in no order of publications, checkpoints, pins and collections does
/// anything go that a cut still needs, and every checkpoint answers like a replay.
#[test]
fn no_order_of_steps_loses_a_record_or_changes_an_answer() {
    let index = any::<prop::sample::Index>();
    let step = prop_oneof![
        4 => Just(Step::New),
        1 => Just(Step::Refused),
        2 => index.prop_map(Step::Repeat),
        1 => Just(Step::NewWriter),
        3 => any::<prop::sample::Index>().prop_map(Step::Checkpoint),
        2 => (0u8..3, any::<prop::sample::Index>()).prop_map(|(name, at)| Step::Pin(name, at)),
        2 => (0u8..3).prop_map(Step::Release),
        3 => Just(Step::Collect),
        1 => Just(Step::Leftover),
        1 => Just(Step::Backup),
    ];
    let config = ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(32)
    };
    let steps = prop::collection::vec(step, 4..24);
    TestRunner::new(config)
        .run(&steps, |steps| {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().join("cell");
            let cell = open(&root);
            let mut writer = cell.claim_writer().unwrap();
            let mut heads = vec![commit(&mut writer, 0)];
            let mut pinned: BTreeMap<String, JournalTip> = BTreeMap::new();
            let mut covered: Option<usize> = None;
            for (number, step) in steps.iter().enumerate() {
                let occurrence = format!("attempt:step-{number}");
                match step {
                    Step::New | Step::Refused => {
                        let own = request(&occurrence, &format!("ticket:step-{number}"));
                        let answer = match step {
                            Step::New => FrameDisposition::Committed,
                            _ => FrameDisposition::Refused,
                        };
                        heads.push(attempt(&mut writer, &own, answer).tip);
                    }
                    Step::Repeat(which) => {
                        let journal = cell.read().unwrap();
                        let entries = journal.entries();
                        let older = entries[which.index(entries.len())].request().identity();
                        let own = request(&occurrence, older.transition.as_str());
                        let made = attempt(&mut writer, &own, FrameDisposition::Committed);
                        heads.push(made.tip);
                    }
                    Step::NewWriter => writer = cell.claim_writer().unwrap(),
                    Step::Checkpoint(which) => {
                        let at = which.index(heads.len());
                        let made = checkpoint(&cell, &heads[at]);
                        prop_assert_eq!(made.is_ok(), covered.is_none_or(|own| own <= at));
                        covered = covered.max(Some(at));
                    }
                    Step::Pin(name, which) => {
                        let (name, head) =
                            (format!("pin-{name}"), &heads[which.index(heads.len())]);
                        let free = pinned.get(&name).is_none_or(|own| own == head);
                        prop_assert_eq!(cell.pin(&name, head).is_ok(), free);
                        pinned.entry(name).or_insert_with(|| head.clone());
                    }
                    Step::Release(name) => {
                        let name = format!("pin-{name}");
                        let had = pinned.remove(&name).is_some();
                        prop_assert_eq!(cell.release(&name).unwrap(), had);
                    }
                    Step::Collect => {
                        let expected = cell.collectable().unwrap();
                        prop_assert_eq!(cell.collect().unwrap(), expected);
                        prop_assert_eq!(cell.collectable().unwrap(), Collection::default());
                    }
                    Step::Leftover => {
                        stray(&root, occurrence.as_bytes());
                    }
                    Step::Backup => {
                        let to = dir.path().join(format!("clean-{number}"));
                        let restored = restore(&backup(&root), &to, heads.last().unwrap());
                        prop_assert_eq!(restored.unwrap().roots().unwrap(), cell.roots().unwrap());
                    }
                }
                let journal = cell.read().unwrap();
                let frames = journal.entries().iter().map(|own| &own.recorded_at().frame);
                prop_assert!(frames.eq(heads.iter().map(JournalTip::digest)));
                let roots = cell.audit_checkpoints().unwrap();
                prop_assert_eq!(roots.pins.len(), pinned.len());
                prop_assert_eq!(roots.checkpoint.is_some(), covered.is_some());
                if let Some(own) = see(&cell, None).unwrap() {
                    prop_assert_eq!(&own.index, journal.effect_index());
                    prop_assert_eq!(own.tail, heads.len() - 1 - covered.unwrap());
                }
                for (name, head) in &pinned {
                    let index = replayed(&cell, head);
                    if let Some(own) = see(&cell, Some(name)).unwrap() {
                        prop_assert_eq!((&own.tip, &own.index), (head, &index));
                    }
                }
            }
            Ok(())
        })
        .unwrap();
}

/// The storage errors of this module are those of the store below it.
#[test]
fn a_store_without_its_object_folder_is_not_collected() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    commit(&mut cell.claim_writer().unwrap(), 0);
    fs::rename(dir.path().join("objects"), dir.path().join("elsewhere")).unwrap();
    let error = cell.collect().unwrap_err();
    assert!(!matches!(
        error,
        CellError::Storage(CasError::ContextMismatch(_))
    ));
    assert!(matches!(error.exit_code(), 5 | 8));
}
