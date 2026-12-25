//! Imports that were cut off, came twice or contradict each other, and reads for a decision on them
//! (BD-059.01, §13.7, G-READ-CUT-1). All events and times are synthetic.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId, SimRunId,
    SimWorldId, SupportId, WitnessRef,
};
use fquarry_core::time::{AvailabilityBound, CutCompleteness};
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::import::{
    IMPORT_PART_SCHEMA, ImportPart, ImportReceipt, ImportSource, ImportState, SignedPart,
    SourceEvent, import, read_imported_cut, resume_from,
};
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_ledger::read_cut::{
    CutSelector, FreshnessLimits, ObservationFreshness, ReadCutRequest, ReadDegradation,
    ReadPurpose, ReadSnapshot,
};
use fquarry_ledger::restore::DetachedSignature;
use fquarry_ledger::witness::{
    CHECKPOINT_SCHEMA, CheckpointSignature, JournalTerminal, WitnessCheckpoint,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::hex::HexBytes;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use serde_json::json;

const MINUTE: i128 = 60_000_000_000;
const SOURCE: &str = "synthetic:dispatch-export";
const SUPPORT: &str = "synthetic:dispatch";
const KEY: &str = "synthetic-collector-1";

fn minute(at: i128) -> AvailabilityBound {
    AvailabilityBound::Witnessed {
        at: PosixNanos(at * MINUTE),
        witness: WitnessRef::new("synthetic:clock").unwrap(),
    }
}

fn open(root: &Path) -> Cell {
    let context = JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:imports").unwrap(),
        SimWorldId::new("world:imports").unwrap(),
        EvidenceCutId::new("cut:imports").unwrap(),
    );
    Cell::open(root, context.unwrap(), JournalLimits::default()).unwrap()
}

fn key() -> SigningKey {
    SigningKey::from_bytes(&[59; 32])
}

/// The source of the fixture. Its evidence starts at number 10.
fn roster() -> Vec<ImportSource> {
    vec![ImportSource {
        source: EntityId::new(SOURCE).unwrap(),
        support: SupportId::new(SUPPORT).unwrap(),
        first: ExactU128(10),
        key_id: KEY.into(),
        public_key: HexBytes(key().verifying_key().to_bytes()),
    }]
}

fn event(number: u128) -> SourceEvent {
    SourceEvent {
        number: ExactU128(number),
        corrects: None,
        content: json!({"ticket": number.to_string(), "event": "Synthetic"}),
    }
}

fn other_content(number: u128) -> SourceEvent {
    SourceEvent {
        content: json!({"ticket": number.to_string(), "event": "SomethingElse"}),
        ..event(number)
    }
}

fn correction(number: u128, corrects: u128) -> SourceEvent {
    SourceEvent {
        corrects: Some(ExactU128(corrects)),
        ..event(number)
    }
}

/// A part that was observed up to `observed` and available at `available`, both in minutes.
fn part(through: u128, observed: i128, available: i128, events: Vec<SourceEvent>) -> ImportPart {
    ImportPart {
        schema: IMPORT_PART_SCHEMA.into(),
        synthetic: true,
        source: EntityId::new(SOURCE).unwrap(),
        export: EntityId::new("synthetic:export-1").unwrap(),
        support: SupportId::new(SUPPORT).unwrap(),
        through: Some(ExactU128(through)),
        observed_through: minute(observed),
        available_at: minute(available),
        events,
    }
}

fn sign_with(key: &SigningKey, key_id: &str, part: ImportPart) -> SignedPart {
    let signature = key.sign(&part.signing_preimage(key_id).unwrap());
    SignedPart {
        part,
        signature: DetachedSignature {
            algorithm: "ed25519".into(),
            key_id: key_id.into(),
            signature_hex: hex(&signature.to_bytes()),
        },
    }
}

fn sign(part: ImportPart) -> SignedPart {
    sign_with(&key(), KEY, part)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bring(cell: &Cell, part: ImportPart, admitted: i128) -> ImportReceipt {
    let mut writer = cell.claim_writer().unwrap();
    import(&mut writer, &roster(), &sign(part), minute(admitted)).unwrap()
}

/// A decision at `at` that takes evidence up to `age` minutes old and up to two minutes of lag.
fn decision(at: AvailabilityBound, age: u128) -> ReadCutRequest {
    let limits = FreshnessLimits {
        max_age_ns: age * MINUTE.unsigned_abs(),
        max_processing_lag_ns: 2 * MINUTE.unsigned_abs(),
    };
    ReadCutRequest {
        selector: CutSelector::Active,
        purpose: ReadPurpose::CurrentDecision,
        required: BTreeMap::from([(SupportId::new(SUPPORT).unwrap(), Some(limits))]),
        evaluated_at: at,
    }
}

fn read(cell: &Cell, request: &ReadCutRequest) -> ReadSnapshot {
    read_imported_cut(cell, &roster(), request).unwrap().0
}

/// The read is served, but not for a decision, and it says why.
fn withheld(read: &ReadSnapshot) -> (ReadDegradation, ObservationFreshness) {
    let refusal = read.current_journal().unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.exit_code()),
        ("FQUARRY-REF-238", 4)
    );
    (refusal.0, read.evidence().freshness())
}

fn minutes_of(read: &ReadSnapshot) -> (Option<u128>, Option<u128>) {
    let evidence = &read.evidence().supports()[&SupportId::new(SUPPORT).unwrap()];
    let minutes = |ns: Option<u128>| ns.map(|ns| ns / MINUTE.unsigned_abs());
    (
        minutes(evidence.age_ns),
        minutes(evidence.processing_lag_ns),
    )
}

fn numbers(state: &ImportState) -> Vec<u128> {
    let own = &state.sources()[&EntityId::new(SOURCE).unwrap()];
    own.events().map(|event| event.number.value()).collect()
}

fn frames(cell: &Cell) -> usize {
    cell.read().unwrap().entries().len()
}

/// §13.7: 10, 12, 12 and later 11 are three events, and nothing is current before 11 is there.
#[test]
fn an_interrupted_export_is_withheld_until_its_missing_number_arrives() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let cut_off = part(12, 0, 1, vec![event(10), event(12), event(12)]);
    let first = bring(&cell, cut_off.clone(), 2);
    assert_eq!((first.new, first.repeated), (2, 1));
    assert!(first.conflicts.is_empty());
    let own = &first.coverage;
    assert_eq!((own.gaps(), own.missing()), (vec![(11, 11)], 1));
    assert_eq!((own.high_water(), own.resume_at()), (Some(12), 11));
    let request = decision(minute(3), 5);
    let gap = read(&cell, &request);
    assert_eq!(
        withheld(&gap),
        (ReadDegradation::CoverageGap, ObservationFreshness::Stale)
    );
    // What is there can still be read.
    let held = ImportState::replay(gap.journal(), &roster()).unwrap();
    assert_eq!(numbers(&held), [10, 12]);

    let rest = part(12, 0, 1, vec![event(11)]);
    let second = bring(&cell, rest.clone(), 2);
    assert_eq!((second.new, second.repeated), (1, 0));
    let own = &second.coverage;
    assert_eq!((own.gaps(), own.missing()), (vec![], 0));
    assert_eq!(own.resume_at(), 13);
    let whole = read(&cell, &request);
    assert_eq!(whole.evidence().freshness(), ObservationFreshness::Current);
    let held = ImportState::replay(whole.current_journal().unwrap(), &roster()).unwrap();
    assert_eq!(numbers(&held), [10, 11, 12]);

    // Both parts once more: nothing is posted, whatever the order.
    let head = cell.read().unwrap().tip().cloned();
    for again in [rest, cut_off] {
        let receipt = bring(&cell, again, 9);
        assert_eq!(receipt.new, 0);
        assert!(receipt.appended.is_none());
    }
    assert_eq!(cell.read().unwrap().tip().cloned(), head);
    assert_eq!(frames(&cell), 2);
}

/// §13.7: observed at minute 0, available at 1, usable at 2. Asked at 3 and 8 with a limit of 5 minutes.
#[test]
fn a_cut_ages_from_its_observation_however_fast_it_is_served() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let receipt = bring(&cell, part(10, 0, 1, vec![event(10)]), 2);
    let head = receipt.appended.unwrap().tip;
    let cached = |mut request: ReadCutRequest| {
        request.selector = CutSelector::At(Some(head.clone()));
        request
    };
    let fresh = decision(minute(3), 5);
    let old = decision(minute(8), 5);
    for (request, age) in [(fresh.clone(), 3), (cached(fresh), 3)] {
        let served = read(&cell, &request);
        assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);
        assert_eq!(served.current_journal().unwrap().tip(), Some(&head));
        assert_eq!(minutes_of(&served), (Some(age), Some(1)));
    }
    for request in [old.clone(), cached(old.clone())] {
        let served = read(&cell, &request);
        assert_eq!(
            withheld(&served),
            (ReadDegradation::TooOld, ObservationFreshness::Stale)
        );
        assert_eq!(served.evidence().committed_head(), Some(&head));
        assert_eq!(minutes_of(&served), (Some(8), Some(1)));
    }
    // History keeps its name, however young it is.
    let mut history = cached(decision(minute(3), 5));
    history.purpose = ReadPurpose::Historical;
    assert_eq!(
        withheld(&read(&cell, &history)),
        (
            ReadDegradation::HistoricalRequest,
            ObservationFreshness::Historical
        )
    );
    let unknown = decision(AvailabilityBound::Unknown, 5);
    assert_eq!(
        withheld(&read(&cell, &unknown)),
        (
            ReadDegradation::UnknownTiming,
            ObservationFreshness::Unknown
        )
    );
    // A later part moves the head. The old cut is then superseded, whatever its age.
    bring(&cell, part(11, 7, 7, vec![event(11)]), 7);
    assert_eq!(
        withheld(&read(&cell, &cached(old.clone()))),
        (ReadDegradation::SupersededHead, ObservationFreshness::Stale)
    );
    let served = read(&cell, &old);
    assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);
    assert_eq!(minutes_of(&served), (Some(1), Some(0)));
}

#[test]
fn an_unknown_watermark_never_becomes_a_known_one() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let mut unseen = part(10, 0, 1, vec![event(10)]);
    unseen.observed_through = AvailabilityBound::Unknown;
    bring(&cell, unseen, 2);
    let request = decision(minute(3), 5);
    let unknown = (
        ReadDegradation::UnknownTiming,
        ObservationFreshness::Unknown,
    );
    assert_eq!(withheld(&read(&cell, &request)), unknown);
    // The same count with a known view is a better statement.
    bring(&cell, part(10, 1, 1, vec![]), 2);
    let served = read(&cell, &request);
    assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);
    assert_eq!(minutes_of(&served), (Some(2), Some(1)));

    // An event whose arrival is unknown leaves the lag of the cut unknown.
    let mut late = part(11, 2, 2, vec![event(11)]);
    late.available_at = AvailabilityBound::Unknown;
    bring(&cell, late, 2);
    bring(&cell, part(11, 3, 3, vec![]), 3);
    assert_eq!(withheld(&read(&cell, &request)), unknown);
}

/// The evidence of a cut is usable when its last part is in, not when the newest statement is.
#[test]
fn a_part_that_comes_late_counts_as_lag_and_does_not_turn_back_the_view() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    bring(&cell, part(12, 6, 6, vec![event(10), event(12)]), 6);
    let late = bring(&cell, part(11, 0, 1, vec![event(11)]), 9);
    assert_eq!(late.coverage.high_water(), Some(12));
    let served = read(&cell, &decision(minute(9), 5));
    assert_eq!(minutes_of(&served), (Some(3), Some(3)));
    assert_eq!(
        withheld(&served),
        (ReadDegradation::ProcessingLag, ObservationFreshness::Stale)
    );
}

/// The lag lies between the last availability and the last admission, whichever parts they belong to.
#[test]
fn the_lag_counts_the_last_arrival_of_all_parts() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(&dir.path().join("events"));
    bring(&cell, part(13, 6, 6, vec![event(10), event(12)]), 6);
    bring(&cell, part(11, 0, 8, vec![event(11)]), 9);
    // Ready long before, and brought in by a clock that is a minute behind.
    bring(&cell, part(13, 0, 1, vec![event(13)]), 8);
    let request = decision(minute(9), 5);
    let served = read(&cell, &request);
    assert_eq!(minutes_of(&served), (Some(3), Some(1)));
    assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);

    // A statement without events moves the view, and it arrives like any other part.
    let cell = open(&dir.path().join("statement"));
    bring(&cell, part(10, 0, 1, vec![event(10)]), 2);
    bring(&cell, part(10, 6, 6, vec![]), 8);
    assert_eq!(minutes_of(&read(&cell, &request)), (Some(3), Some(2)));
}

#[test]
fn a_source_without_events_is_covered_by_its_own_statement() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let request = decision(minute(3), 5);
    let nothing_yet = withheld(&read(&cell, &request));
    assert_eq!(nothing_yet.0, ReadDegradation::MissingSupport);

    let mut idle = part(0, 0, 1, vec![]);
    idle.through = None;
    let receipt = bring(&cell, idle, 2);
    assert_eq!((receipt.new, receipt.coverage.missing()), (0, 0));
    assert_eq!(receipt.coverage.resume_at(), 10);
    assert!(receipt.appended.is_some());
    let served = read(&cell, &request);
    assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);

    // A count that has not reached the reader's start leaves nothing open.
    let early = bring(&cell, part(4, 1, 1, vec![]), 2).coverage;
    assert_eq!((early.missing(), early.resume_at()), (0, 10));

    // The count alone shows what is missing, before any event of it arrived.
    let counted = bring(&cell, part(14, 1, 1, vec![]), 2);
    assert_eq!(counted.coverage.gaps(), [(10, 14)]);
    assert_eq!(counted.coverage.missing(), 5);
    assert_eq!(
        withheld(&read(&cell, &request)).0,
        ReadDegradation::CoverageGap
    );
}

/// The content that came first stands. A later event of the source settles the matter.
#[test]
fn a_number_with_two_contents_is_shown_and_posted_once() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    bring(&cell, part(11, 0, 1, vec![event(10), event(11)]), 2);
    let clash = part(12, 0, 1, vec![other_content(11), event(12)]);
    let receipt = bring(&cell, clash.clone(), 2);
    let refusal = receipt.require_no_conflict().unwrap_err();
    assert_eq!(
        (refusal.code(), refusal.exit_code()),
        ("FQUARRY-REF-306", 6)
    );
    assert_eq!((receipt.new, receipt.conflicts), (1, vec![11]));
    let own = &receipt.coverage;
    assert_eq!((own.missing(), own.open_conflicts()), (0, vec![11]));
    let events: Vec<_> = own.events().cloned().collect();
    assert_eq!(events, [event(10), event(11), event(12)]);
    let request = decision(minute(3), 5);
    assert_eq!(
        withheld(&read(&cell, &request)).0,
        ReadDegradation::CoverageGap
    );
    // The same clash again is reported again, and nothing more is written.
    let again = bring(&cell, clash, 2);
    assert_eq!((again.new, again.conflicts), (0, vec![11]));
    assert!(again.appended.is_none());

    // A correction that is itself disputed settles nothing.
    let fix = correction(13, 11);
    bring(&cell, part(13, 0, 1, vec![fix.clone(), event(13)]), 2);
    let state = ImportState::replay(&cell.read().unwrap(), &roster()).unwrap();
    let own = &state.sources()[&EntityId::new(SOURCE).unwrap()];
    assert_eq!(own.open_conflicts(), [11, 13]);

    let settled = bring(&cell, part(14, 0, 1, vec![correction(14, 13)]), 2);
    // 14 settles 13, and 13 is still no safe correction of 11.
    assert_eq!(settled.coverage.open_conflicts(), [11]);
    let settled = bring(&cell, part(15, 0, 1, vec![correction(15, 11)]), 2);
    assert!(settled.coverage.open_conflicts().is_empty());
    let links: Vec<_> = settled.coverage.corrections().collect();
    assert_eq!(links, [(13, 11), (14, 13), (15, 11)]);
    let served = read(&cell, &request);
    assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);
    // The corrected event is still there.
    assert_eq!(settled.coverage.events().nth(1), Some(&event(11)));

    // A part that holds nothing but a number in use leaves its trace as well.
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    bring(&cell, part(10, 0, 1, vec![event(10)]), 2);
    let alone = bring(&cell, part(10, 0, 1, vec![other_content(10)]), 2);
    assert_eq!((alone.new, alone.conflicts), (0, vec![10]));
    assert!(alone.appended.is_some());
    assert_eq!(
        withheld(&read(&cell, &request)).0,
        ReadDegradation::CoverageGap
    );
}

fn refused(cell: &Cell, roster: &[ImportSource], signed: &SignedPart) -> (&'static str, u8) {
    let before = frames(cell);
    let mut writer = cell.claim_writer().unwrap();
    let error = import(&mut writer, roster, signed, minute(2)).unwrap_err();
    drop(writer);
    assert_eq!(frames(cell), before);
    (error.code(), error.exit_code())
}

#[test]
fn a_part_counts_only_with_the_signature_of_the_source_that_the_reader_named() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let good = part(10, 0, 1, vec![event(10)]);
    let (integrity, other_context) = (("FQUARRY-REF-232", 8), ("FQUARRY-REF-231", 6));

    let mut changed = sign(good.clone());
    changed.part.events[0] = other_content(10);
    let mut extended = sign(good.clone());
    extended.part.through = Some(ExactU128(11));
    let mut algorithm = sign(good.clone());
    algorithm.signature.algorithm = "none".into();
    let mut short = sign(good.clone());
    short.signature.signature_hex.truncate(126);
    let mut renamed = sign(good.clone());
    renamed.signature.key_id = "synthetic-collector-2".into();
    let stranger = sign_with(&SigningKey::from_bytes(&[60; 32]), KEY, good.clone());
    // Signed by the right key under a name that the reader does not trust.
    let other_name = sign_with(&key(), "synthetic-collector-2", good.clone());
    let schema = ImportPart {
        schema: "fquarry.import-part.v2".into(),
        ..good.clone()
    };
    for signed in [
        changed,
        extended,
        algorithm,
        short,
        renamed,
        stranger,
        other_name,
        sign(schema),
    ] {
        assert_eq!(refused(&cell, &roster(), &signed), integrity);
    }
    let real = ImportPart {
        synthetic: false,
        ..good.clone()
    };
    let source = ImportPart {
        source: EntityId::new("synthetic:other-export").unwrap(),
        ..good.clone()
    };
    let support = ImportPart {
        support: SupportId::new("synthetic:laboratory").unwrap(),
        ..good.clone()
    };
    for foreign in [real, source, support] {
        assert_eq!(refused(&cell, &roster(), &sign(foreign)), other_context);
    }

    // One support, two sources: the reader's own list is wrong.
    let mut two = roster();
    two.push(ImportSource {
        source: EntityId::new("synthetic:other-export").unwrap(),
        ..two[0].clone()
    });
    let own_list = ("FQUARRY-REF-235", 5);
    assert_eq!(refused(&cell, &two, &sign(good.clone())), own_list);
    let mut twice = roster();
    twice.push(ImportSource {
        support: SupportId::new("synthetic:laboratory").unwrap(),
        ..twice[0].clone()
    });
    assert_eq!(refused(&cell, &twice, &sign(good.clone())), own_list);
    let is_no_point = |byte: &u8| VerifyingKey::from_bytes(&[*byte; 32]).is_err();
    let mut no_key = roster();
    no_key[0].public_key = HexBytes([(0..=255).find(is_no_point).unwrap(); 32]);
    assert_eq!(refused(&cell, &no_key, &sign(good)), own_list);
}

#[test]
fn a_part_that_does_not_fit_its_own_count_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let integrity = ("FQUARRY-REF-232", 8);
    let mut uncounted = part(0, 0, 1, vec![event(10)]);
    uncounted.through = None;
    for bad in [
        part(12, 0, 1, vec![event(10), event(9)]),
        part(12, 0, 1, vec![event(13)]),
        part(12, 0, 1, vec![correction(11, 11)]),
        part(12, 0, 1, vec![correction(11, 12)]),
        uncounted,
        // Available before it was observed, and available after it was admitted.
        part(12, 2, 1, vec![event(10)]),
        part(12, 0, 3, vec![event(10)]),
    ] {
        assert_eq!(refused(&cell, &roster(), &sign(bad)), integrity);
    }
    let past = u128::from(u64::MAX) + 1;
    let budget = ("FQUARRY-REF-236", 8);
    let counted = sign(part(past, 0, 1, vec![event(10)]));
    assert_eq!(refused(&cell, &roster(), &counted), budget);
    let last = bring(&cell, part(past - 1, 0, 1, vec![event(past - 1)]), 2);
    assert_eq!(last.coverage.missing(), past - 11);
    // One event is more than a frame may hold.
    let mut huge = event(10);
    huge.content = json!("x".repeat(600 * 1024));
    let raw = part(10, 0, 1, vec![huge]);
    assert!(raw.signing_preimage(KEY).is_err());
}

/// Other modules and other sources share the cell. They neither help nor hurt.
#[test]
fn frames_of_others_are_passed_over_and_a_source_without_a_reader_supports_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let commit = |name: &str, body: &serde_json::Value| {
        let identity = EffectIdentity {
            occurrence: OccurrenceId::new(name).unwrap(),
            effect: DomainEffectKey::new(name).unwrap(),
            transition: EffectTransitionKey::new(name).unwrap(),
            phase: EffectPhase::Fulfilled,
            predecessor: None,
        };
        let raw = serde_json::to_vec(body).unwrap();
        let request = EffectRequest::new(identity, &raw, DecodeBudget::standard()).unwrap();
        let mut writer = cell.claim_writer().unwrap();
        let head = cell.read().unwrap().tip().cloned();
        let admit = |_: &_, _: &_| Ok(FrameDisposition::Committed);
        writer.commit(head.as_ref(), &request, admit).unwrap();
    };
    commit("sale:1", &json!({"tons": "25"}));
    bring(&cell, part(10, 0, 1, vec![event(10)]), 2);
    let request = decision(minute(3), 5);
    let (served, state) = read_imported_cut(&cell, &roster(), &request).unwrap();
    assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);
    assert_eq!(served.journal().entries().len(), 2);
    assert_eq!(numbers(&state), [10]);

    let other = vec![ImportSource {
        source: EntityId::new("synthetic:other-export").unwrap(),
        ..roster()[0].clone()
    }];
    let (served, state) = read_imported_cut(&cell, &other, &request).unwrap();
    assert_eq!(
        withheld(&served),
        (
            ReadDegradation::MissingSupport,
            ObservationFreshness::Unknown
        )
    );
    assert_eq!(state.sources().len(), 1);
    assert!(
        state
            .sources()
            .values()
            .all(|own| own.events().count() == 0)
    );

    // A frame under the name of this module that it cannot read is an error, not somebody else's.
    let later = json!({
        "schema": "fquarry.import-frame.v2", "admitted_at": minute(2),
        "signed": sign(part(11, 0, 1, vec![event(11)])),
    });
    commit("import:later", &later);
    let error = read_imported_cut(&cell, &roster(), &request).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
}

fn checkpoint(terminal: Option<JournalTerminal>, key: &SigningKey) -> WitnessCheckpoint {
    let digest = |byte: &str| WireDigest::parse_hex(&byte.repeat(32)).unwrap();
    let mut own = WitnessCheckpoint {
        schema: CHECKPOINT_SCHEMA.into(),
        producer: "synthetic-producer".into(),
        witness: "synthetic-witness".into(),
        journal_digest: digest("1a"),
        roster_digest: digest("2b"),
        terminal,
        intake_upper: Some(PosixNanos(MINUTE)),
        signature: CheckpointSignature {
            algorithm: "ed25519".into(),
            key_id: "synthetic-witness-1".into(),
            signature_hex: String::new(),
        },
    };
    own.signature.signature_hex = hex(&key.sign(&own.signing_preimage().unwrap()).to_bytes());
    own
}

/// Whatever came after the last witnessed head is asked for again, and nothing is posted twice.
#[test]
fn an_import_goes_on_where_the_last_witnessed_head_ends() {
    let dir = tempfile::tempdir().unwrap();
    let cell = open(dir.path());
    let witness = SigningKey::from_bytes(&[61; 32]);
    let trusted = witness.verifying_key();
    let source = EntityId::new(SOURCE).unwrap();
    let first = bring(&cell, part(14, 0, 1, vec![event(10), event(12)]), 2);
    let head = first.appended.unwrap().tip;
    let terminal = JournalTerminal {
        head: head.digest().clone(),
        sequence: ExactU128(u128::from(head.sequence())),
    };
    let second = bring(&cell, part(14, 0, 1, vec![event(11), event(13)]), 2);
    assert_eq!(second.coverage.resume_at(), 14);
    drop(cell);

    let cell = open(dir.path());
    let journal = cell.read().unwrap();
    let from = |own: Option<&WitnessCheckpoint>| {
        let start = resume_from(&journal, &roster(), own.map(|own| (own, &trusted)));
        start.map(|start| start[&source])
    };
    assert_eq!(from(None).unwrap(), 10);
    assert_eq!(from(Some(&checkpoint(None, &witness))).unwrap(), 10);
    let witnessed = checkpoint(Some(terminal.clone()), &witness);
    assert_eq!(from(Some(&witnessed)).unwrap(), 11);
    let rest = (11..=14).map(event).collect();
    let resumed = bring(&cell, part(14, 0, 1, rest), 3);
    assert_eq!((resumed.new, resumed.repeated), (1, 3));
    assert_eq!(resumed.coverage.missing(), 0);

    let code = |own: &WitnessCheckpoint| {
        let error: CellError = from(Some(own)).unwrap_err();
        (error.code(), error.exit_code())
    };
    let integrity = ("FQUARRY-REF-232", 8);
    let stranger = checkpoint(Some(terminal.clone()), &SigningKey::from_bytes(&[62; 32]));
    assert_eq!(code(&stranger), integrity);
    let mut moved = witnessed.clone();
    moved.terminal.as_mut().unwrap().sequence = ExactU128(1);
    assert_eq!(code(&moved), integrity);
    let mut schema = witnessed.clone();
    schema.schema = "fquarry.witness-checkpoint.v2".into();
    let signature = witness.sign(&schema.signing_preimage().unwrap());
    schema.signature.signature_hex = hex(&signature.to_bytes());
    assert_eq!(code(&schema), integrity);
    // A witness that signed heads of another journal, or more heads than this one has.
    for (head, sequence) in [(terminal.head.clone(), 1), (terminal.head, 7)] {
        let sequence = ExactU128(sequence);
        let foreign = checkpoint(Some(JournalTerminal { head, sequence }), &witness);
        assert_eq!(code(&foreign), ("FQUARRY-REF-231", 6));
    }
}

/// A burst is one part with many events. A long history is many parts. No time limit is set (§13.7).
#[test]
fn a_burst_and_a_long_history_give_the_same_coverage() {
    let dir = tempfile::tempdir().unwrap();
    let all = 10..=1_209;
    let burst = open(&dir.path().join("burst"));
    let receipt = bring(
        &burst,
        part(1_209, 0, 1, all.clone().map(event).collect()),
        2,
    );
    assert_eq!((receipt.new, frames(&burst)), (1_200, 1));

    let history = open(&dir.path().join("history"));
    let numbered: Vec<u128> = all.collect();
    let mut last = None;
    for own in numbered.chunks(30) {
        let through = *own.last().unwrap();
        let events = own.iter().copied().map(event).collect();
        last = Some(bring(&history, part(through, 0, 1, events), 2));
    }
    assert_eq!(frames(&history), 40);
    let long = last.unwrap().coverage;
    assert!(long.events().eq(receipt.coverage.events()));
    assert_eq!(long.missing(), 0);
    let request = decision(minute(3), 5);
    for cell in [&burst, &history] {
        let served = read(cell, &request);
        assert_eq!(served.evidence().freshness(), ObservationFreshness::Current);
        assert_eq!(minutes_of(&served), (Some(3), Some(1)));
    }
}

fn runner(cases: u32) -> TestRunner {
    TestRunner::new(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(cases)
    })
}

/// Parts in any order, with repeats, with a restart in between: each number is one event, and exactly the
/// numbers that never came are missing.
#[test]
fn no_order_or_repetition_of_the_parts_changes_the_coverage() {
    let numbers_of_a_part = prop::collection::vec(10u128..40, 0..8);
    let parts = prop::collection::vec((numbers_of_a_part, 0u128..3), 1..6);
    let cases = (parts, any::<prop::sample::Index>(), any::<u64>());
    runner(40)
        .run(&cases, |(parts, restart, seed)| {
            let made: Vec<ImportPart> = parts
                .iter()
                .map(|(own, beyond)| {
                    let last = own.iter().max().map_or(10, |last| last + beyond);
                    part(last, 0, 1, own.iter().copied().map(event).collect())
                })
                .collect();
            let came: BTreeSet<u128> = parts.iter().flat_map(|own| own.0.clone()).collect();
            let last = made
                .iter()
                .map(|own| own.through.unwrap().value())
                .max()
                .unwrap();
            let missing: Vec<u128> = (10..=last).filter(|own| !came.contains(own)).collect();

            let mut shuffled = made.clone();
            shuffled.extend(made.iter().take(2).cloned());
            // A fixed order that depends on the seed alone.
            shuffled.sort_by_key(|own| {
                let raw = own.signing_preimage(&seed.to_string()).unwrap();
                *blake3::hash(&raw).as_bytes()
            });
            let pause = restart.index(shuffled.len());
            for order in [&made, &shuffled] {
                let dir = tempfile::tempdir().unwrap();
                let mut cell = open(dir.path());
                let mut posted = 0;
                for (at, own) in order.iter().enumerate() {
                    if at == pause {
                        drop(cell);
                        cell = open(dir.path());
                    }
                    posted += bring(&cell, own.clone(), 2).new;
                }
                prop_assert_eq!(posted, came.len());
                let state = ImportState::replay(&cell.read().unwrap(), &roster()).unwrap();
                let own = &state.sources()[&EntityId::new(SOURCE).unwrap()];
                prop_assert!(
                    own.events()
                        .map(|event| event.number.value())
                        .eq(came.clone())
                );
                prop_assert_eq!(own.high_water(), Some(last));
                let listed = own.gaps().into_iter().flat_map(|(from, to)| from..=to);
                prop_assert!(listed.eq(missing.iter().copied()));
                prop_assert_eq!(own.missing(), missing.len() as u128);
                let next = missing.first().copied().unwrap_or(last + 1);
                prop_assert_eq!(own.resume_at(), next);
                let served = read(&cell, &decision(minute(3), 5));
                let current = served.evidence().freshness() == ObservationFreshness::Current;
                prop_assert_eq!(current, missing.is_empty());
            }
            Ok(())
        })
        .unwrap();
}

/// G-READ-CUT-1 on a grid of whole minutes: older is never fresher, and a cached cut is as old as it is.
#[test]
fn freshness_falls_with_age_and_is_the_same_from_a_cache() {
    let times = (0i128..20, 0i128..4, 0i128..4, 0u128..12);
    runner(40)
        .run(&times, |(observed, until_there, until_in, limit)| {
            let dir = tempfile::tempdir().unwrap();
            let cell = open(dir.path());
            let available = observed + until_there;
            let admitted = available + until_in;
            let mut writer = cell.claim_writer().unwrap();
            let signed = sign(part(10, observed, available, vec![event(10)]));
            let receipt = import(&mut writer, &roster(), &signed, minute(admitted)).unwrap();
            drop(writer);
            let head = receipt.appended.unwrap().tip;
            let mut was_current = true;
            for asked in admitted..admitted + 16 {
                let age = (asked - observed).unsigned_abs();
                let expected = age <= limit && until_in <= 2;
                prop_assert!(was_current || !expected);
                was_current = expected;
                let mut request = decision(minute(asked), limit);
                for selector in [CutSelector::Active, CutSelector::At(Some(head.clone()))] {
                    request.selector = selector;
                    let served = read(&cell, &request);
                    let current = served.current_journal().is_ok();
                    prop_assert_eq!(current, expected);
                    prop_assert_eq!(served.evidence().committed_head(), Some(&head));
                    let lag = until_in.unsigned_abs();
                    prop_assert_eq!(minutes_of(&served), (Some(age), Some(lag)));
                }
            }
            Ok(())
        })
        .unwrap();
}

/// The witness of a complete cut is the statement of its source, and the name of a gap follows the gap.
#[test]
fn completeness_names_the_statement_or_the_gap_behind_it() {
    let named = |parts: &[ImportPart]| {
        let dir = tempfile::tempdir().unwrap();
        let cell = open(dir.path());
        for own in parts {
            bring(&cell, own.clone(), 2);
        }
        let served = read(&cell, &decision(minute(3), 5));
        let own = &served.evidence().supports()[&SupportId::new(SUPPORT).unwrap()];
        own.observation.clone().unwrap().completeness
    };
    let whole = named(&[part(11, 0, 1, vec![event(10), event(11)])]);
    let CutCompleteness::Verified { witness } = &whole else {
        panic!("{whole:?}");
    };
    assert!(
        witness
            .as_str()
            .starts_with("import:synthetic:dispatch-export:")
    );
    let without_11 = named(&[part(11, 0, 1, vec![event(10)])]);
    assert!(matches!(without_11, CutCompleteness::Partial { .. }));
    let same_gap = named(&[part(11, 0, 1, vec![]), part(11, 0, 1, vec![event(10)])]);
    assert_eq!(same_gap, without_11);
    assert_ne!(named(&[part(12, 0, 1, vec![event(10)])]), without_11);
    let clash_at = |number| {
        let events = vec![event(10), event(11), other_content(number)];
        named(&[part(11, 0, 1, events)])
    };
    assert_ne!(clash_at(11), without_11);
    assert_ne!(clash_at(11), clash_at(10));
    // The same events under a later statement.
    let later = named(&[part(11, 1, 1, vec![event(10), event(11)])]);
    assert!(matches!(later, CutCompleteness::Verified { .. }));
    assert_ne!(later, whole);
}
