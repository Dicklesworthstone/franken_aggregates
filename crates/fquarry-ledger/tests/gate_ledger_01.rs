//! GATE-LEDGER-01, M0 fixture (plan §13.7 and §33.5): one business effect through interruption and retry.
//!
//! `cargo test -p fquarry-ledger --test gate_ledger_01 <case> -- --exact` runs one row of `TABLE`. Each case
//! prints one `gate_ledger_01 {json}` line, which `tests/e2e/bd-008.sh` compares with values of its own.
//! These are producer checks on synthetic stock. They are not the independent gate receipt.

mod cell_fixture;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use cell_fixture::{admit, assert_error, context, fulfil, open, request, reserve, summary};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_core::kernelctl::DeterminismClass;
use fquarry_ledger::cas::{CasStore, ExchangeExpectation, StoreLimits};
use fquarry_ledger::cell::{Cell, CellError, CommittedAppend, RecoveryOutcome, RecoverySelection};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::fault::{BoundaryFaultHook, PublicationBoundary, StorageFailure};
use fquarry_ledger::frame::{JournalFrame, frame_digest};
use fquarry_ledger::journal::{
    AppendKind, JournalContext, JournalEntry, JournalError, JournalLimits, JournalStore,
    JournalTip, VerifiedJournal,
};
use fquarry_ledger::witness::{JournalReplayBundle, ReplayBinding};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use proptest::prelude::*;
use proptest::test_runner::{RngAlgorithm, TestCaseError, TestError, TestRng, TestRunner};
use tempfile::TempDir;

const OPENING_ST: u64 = 100;
const COMMITTED: Option<FrameDisposition> = Some(FrameDisposition::Committed);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Row {
    case: &'static str,
    stock: u64,
    reserved: u64,
    debited: u64,
    frames: usize,
    effects: usize,
    head_moved: bool,
    disposition: Option<FrameDisposition>,
    refusal: Option<(&'static str, u8)>,
}

const fn row(
    case: &'static str,
    (stock, reserved, debited): (u64, u64, u64),
    (frames, effects, head_moved): (usize, usize, bool),
    disposition: Option<FrameDisposition>,
    refusal: Option<(&'static str, u8)>,
) -> Row {
    Row {
        case,
        stock,
        reserved,
        debited,
        frames,
        effects,
        head_moved,
        disposition,
        refusal,
    }
}

/// By hand from §13.7 and §33.5: the cell opens with 100 st, one shipment takes 60 st (or 20 st) once, and
/// no repeat takes it again. `head_moved` compares the head before and after the last request of the case.
const TABLE: [Row; 11] = [
    row("open_empty_cell", (100, 0, 0), (0, 0, false), None, None),
    row("cas_put_and_verify", (100, 0, 0), (0, 0, false), None, None),
    row("reserve_sixty", (100, 60, 0), (1, 1, true), COMMITTED, None),
    row(
        "reserve_and_fulfil_sixty",
        (40, 0, 60),
        (2, 2, true),
        COMMITTED,
        None,
    ),
    row(
        "interrupted_before_head_replacement",
        (40, 0, 60),
        (2, 2, true),
        COMMITTED,
        Some(("FQUARRY-REF-235", 5)),
    ),
    row(
        "lost_acknowledgement",
        (40, 0, 60),
        (2, 2, true),
        COMMITTED,
        Some(("FQUARRY-REF-310", 9)),
    ),
    row("exact_retry", (40, 0, 60), (2, 2, false), COMMITTED, None),
    row(
        "changed_payload",
        (40, 0, 60),
        (2, 2, false),
        None,
        Some(("FQUARRY-REF-306", 6)),
    ),
    row(
        "new_occurrence_same_transition",
        (40, 0, 60),
        (3, 2, true),
        COMMITTED,
        None,
    ),
    row(
        "twenty_ton_ticket_accepted_twice",
        (80, 0, 20),
        (3, 2, true),
        COMMITTED,
        None,
    ),
    row(
        "verify_final_head",
        (40, 0, 60),
        (2, 2, false),
        COMMITTED,
        None,
    ),
];

type Applies = fn(&JournalEntry) -> bool;

/// The §33.5 defect: an alias carries its original's successful result, and this reducer debits it again.
fn debits_aliases(entry: &JournalEntry) -> bool {
    entry.result().disposition.has_effect()
}

fn debited(journal: &VerifiedJournal, applies: Applies) -> u64 {
    journal
        .entries()
        .iter()
        .filter(|entry| {
            applies(entry) && entry.request().identity().phase == EffectPhase::Fulfilled
        })
        .map(|entry| {
            let body: serde_json::Value = serde_json::from_slice(entry.request().body()).unwrap();
            body["quantity"].as_str().unwrap().parse::<u64>().unwrap()
        })
        .sum()
}

fn expected(case: &str) -> Row {
    *TABLE.iter().find(|row| row.case == case).unwrap()
}

fn observe(
    case: &str,
    cell: &Cell,
    before: Option<&JournalTip>,
    disposition: Option<FrameDisposition>,
    refusal: Option<&CellError>,
    applies: Applies,
) -> Row {
    let journal = cell.read().unwrap();
    let debited = debited(&journal, applies);
    let row = Row {
        case: expected(case).case,
        stock: OPENING_ST - debited,
        reserved: summary(cell).1,
        debited,
        frames: journal.entries().len(),
        effects: journal
            .entries()
            .iter()
            .filter(|entry| entry.applies_effect())
            .count(),
        head_moved: journal.tip() != before,
        disposition,
        refusal: refusal.map(|error| (error.code(), error.exit_code())),
    };
    let digest = |tip: Option<&JournalTip>| tip.map(|tip| tip.digest().as_str().to_owned());
    println!(
        "gate_ledger_01 {}",
        serde_json::json!({
            "case": case,
            "stock_st": row.stock.to_string(),
            "reserved_st": row.reserved.to_string(),
            "debited_st": row.debited.to_string(),
            "frames": row.frames,
            "effects": row.effects,
            "head_before": digest(before),
            "head_after": digest(journal.tip()),
            "disposition": disposition.map(|value| format!("{value:?}")),
            "refusal_code": row.refusal.map(|(code, _)| code),
            "exit_code": row.refusal.map_or(0, |(_, exit)| exit),
        })
    );
    row
}

/// Compare the cell with the case's row, and the row's stock with the checked reducer that admission uses.
fn settle(
    case: &str,
    cell: &Cell,
    before: Option<&JournalTip>,
    disposition: Option<FrameDisposition>,
    refusal: Option<&CellError>,
) {
    let row = observe(
        case,
        cell,
        before,
        disposition,
        refusal,
        JournalEntry::applies_effect,
    );
    assert_eq!(row, expected(case));
    assert_eq!(
        summary(cell),
        (row.stock, row.reserved, row.stock - row.reserved)
    );
}

fn new_cell() -> (TempDir, PathBuf, Cell) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("cell");
    let cell = open(&root);
    (dir, root, cell)
}

fn commit(cell: &Cell, base: Option<&JournalTip>, request: &EffectRequest) -> CommittedAppend {
    cell.claim_writer()
        .unwrap()
        .commit(base, request, admit)
        .unwrap()
}

/// Commit something the cell has already decided. Reaching admission again is a failure.
fn repeat(
    cell: &Cell,
    base: &JournalTip,
    request: &EffectRequest,
) -> Result<CommittedAppend, CellError> {
    cell.claim_writer()
        .unwrap()
        .commit(Some(base), request, |_, _| {
            panic!("a repeated effect reached admission")
        })
}

/// Reserve and fulfil one shipment; the result is both commits.
fn ship(cell: &Cell, quantity: u64) -> (CommittedAppend, CommittedAppend) {
    let reserved = commit(cell, None, &reserve("reserve:1", quantity));
    let fulfilled = commit(cell, Some(&reserved.tip), &fulfil("fulfil:1", quantity));
    assert_eq!(fulfilled.kind, AppendKind::Original);
    (reserved, fulfilled)
}

/// Stop the real publication at one boundary, the way a killed process does.
fn interrupt(
    cell: &Cell,
    base: Option<&JournalTip>,
    request: &EffectRequest,
    boundary: PublicationBoundary,
) -> CellError {
    let hook = BoundaryFaultHook::new(boundary, StorageFailure::ProcessCrash);
    let mut writer = cell.claim_writer().unwrap();
    let error = writer
        .commit_with_fault_hook(base, request, admit, &hook)
        .unwrap_err();
    assert!(hook.fired_at(boundary) && writer.is_suspended());
    assert_eq!(cell.read().unwrap_err().exit_code(), 9);
    error
}

fn recover(root: &Path, request: &EffectRequest) -> RecoveryOutcome {
    Cell::open_for_recovery(root, context(), JournalLimits::default())
        .unwrap()
        .recover_occurrence_guarded(&request.identity().occurrence, |_| Ok(()))
        .unwrap()
}

#[test]
fn open_empty_cell() {
    let (_dir, _root, cell) = new_cell();
    settle("open_empty_cell", &cell, None, None, None);
}

#[test]
fn cas_put_and_verify() {
    let (dir, _root, cell) = new_cell();
    let root = dir.path().join("store");
    let body = br#"{"mass_short_tons":"20","ticket":"fixture-001"}"#;
    let expectation = purpose("synthetic_ticket_v1", BodyEncoding::CanonicalJson);
    let manifest = expectation.manifest_for(body).unwrap();
    let reference = CasStore::open(&root, StoreLimits::default())
        .unwrap()
        .put_exchange(body, &manifest, &expectation)
        .unwrap();
    let store = CasStore::open_existing(&root, StoreLimits::default()).unwrap();
    let loaded = store.get_exchange(&reference, &expectation).unwrap();
    assert_eq!(
        (loaded.body.as_slice(), &loaded.manifest),
        (&body[..], &manifest)
    );
    assert_eq!(manifest.body.as_str(), blake3::hash(body).to_hex().as_str());
    fs::write(root.join("objects").join(manifest.body.as_str()), b"{}").unwrap();
    let error = store.get_exchange(&reference, &expectation).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
    settle("cas_put_and_verify", &cell, None, None, None);
}

#[test]
fn reserve_sixty() {
    let (_dir, _root, cell) = new_cell();
    let reserved = commit(&cell, None, &reserve("reserve:1", 60));
    let disposition = Some(reserved.result.disposition);
    settle("reserve_sixty", &cell, None, disposition, None);
}

#[test]
fn reserve_and_fulfil_sixty() {
    let (_dir, _root, cell) = new_cell();
    let (reserved, fulfilled) = ship(&cell, 60);
    settle(
        "reserve_and_fulfil_sixty",
        &cell,
        Some(&reserved.tip),
        Some(fulfilled.result.disposition),
        None,
    );
}

#[test]
fn interrupted_before_head_replacement() {
    let (_dir, root, cell) = new_cell();
    let reserved = commit(&cell, None, &reserve("reserve:1", 60));
    let ticket = fulfil("fulfil:1", 60);
    let error = interrupt(
        &cell,
        Some(&reserved.tip),
        &ticket,
        PublicationBoundary::HeadTempWrite,
    );
    let recovered = recover(&root, &ticket);
    assert_eq!(recovered.selection, RecoverySelection::OldHead);
    assert_eq!(recovered.tip.as_ref(), Some(&reserved.tip));
    assert_eq!(recovered.result, None);
    assert_eq!(summary(&cell), (100, 60, 40));
    let retried = commit(&cell, Some(&reserved.tip), &ticket);
    assert_eq!(retried.kind, AppendKind::Original);
    settle(
        "interrupted_before_head_replacement",
        &cell,
        Some(&reserved.tip),
        Some(retried.result.disposition),
        Some(&error),
    );
}

#[test]
fn lost_acknowledgement() {
    let (_dir, root, cell) = new_cell();
    let reserved = commit(&cell, None, &reserve("reserve:1", 60));
    let ticket = fulfil("fulfil:1", 60);
    let error = interrupt(
        &cell,
        Some(&reserved.tip),
        &ticket,
        PublicationBoundary::FinalDirSync,
    );
    let recovered = recover(&root, &ticket);
    assert_eq!(recovered.selection, RecoverySelection::CandidateHead);
    let stored = recovered.result.unwrap();
    let journal = cell.read().unwrap();
    assert_eq!(
        journal.effect_index().lookup(&ticket.identity().occurrence),
        Some(&stored)
    );
    let again = repeat(&cell, &reserved.tip, &ticket).unwrap();
    assert_eq!(
        (again.kind, &again.result),
        (AppendKind::ExactRetry, &stored)
    );
    settle(
        "lost_acknowledgement",
        &cell,
        Some(&reserved.tip),
        Some(stored.disposition),
        Some(&error),
    );
}

#[test]
fn exact_retry() {
    let (_dir, _root, cell) = new_cell();
    let (reserved, fulfilled) = ship(&cell, 60);
    for (request, original) in [
        (reserve("reserve:1", 60), &reserved),
        (fulfil("fulfil:1", 60), &fulfilled),
    ] {
        let again = repeat(&cell, &fulfilled.tip, &request).unwrap();
        assert_eq!(again.kind, AppendKind::ExactRetry);
        assert_eq!(
            (&again.result, &again.tip),
            (&original.result, &fulfilled.tip)
        );
    }
    let disposition = Some(fulfilled.result.disposition);
    settle(
        "exact_retry",
        &cell,
        Some(&fulfilled.tip),
        disposition,
        None,
    );
}

#[test]
fn changed_payload() {
    let (_dir, _root, cell) = new_cell();
    let (_, fulfilled) = ship(&cell, 60);
    let fresh = repeat(&cell, &fulfilled.tip, &fulfil("fulfil:2", 59)).unwrap_err();
    assert_error(fresh, "FQUARRY-REF-306", 6);
    let same = repeat(&cell, &fulfilled.tip, &fulfil("fulfil:1", 59)).unwrap_err();
    settle(
        "changed_payload",
        &cell,
        Some(&fulfilled.tip),
        None,
        Some(&same),
    );
}

#[test]
fn new_occurrence_same_transition() {
    let (_dir, _root, cell) = new_cell();
    let (_, fulfilled) = ship(&cell, 60);
    let alias = repeat(&cell, &fulfilled.tip, &fulfil("fulfil:2", 60)).unwrap();
    assert_eq!(
        (alias.kind, &alias.result),
        (AppendKind::Alias, &fulfilled.result)
    );
    settle(
        "new_occurrence_same_transition",
        &cell,
        Some(&fulfilled.tip),
        Some(alias.result.disposition),
        None,
    );
}

fn ticket_accepted_twice() -> (TempDir, Cell, CommittedAppend, CommittedAppend) {
    let (dir, _root, cell) = new_cell();
    let (_, first) = ship(&cell, 20);
    let second = repeat(&cell, &first.tip, &fulfil("fulfil:2", 20)).unwrap();
    assert_eq!(
        (second.kind, &second.result),
        (AppendKind::Alias, &first.result)
    );
    (dir, cell, first, second)
}

#[test]
fn twenty_ton_ticket_accepted_twice() {
    let (_dir, cell, first, second) = ticket_accepted_twice();
    settle(
        "twenty_ton_ticket_accepted_twice",
        &cell,
        Some(&first.tip),
        Some(second.result.disposition),
        None,
    );
}

#[test]
fn verify_final_head() {
    let (_dir, root, cell) = new_cell();
    let (reserved, fulfilled) = ship(&cell, 60);
    drop(cell);
    let cell = Cell::open_existing(&root, context(), JournalLimits::default()).unwrap();
    let head = cell.read().unwrap().tip().cloned();
    assert_eq!(head.as_ref(), Some(&fulfilled.tip));
    let store = JournalStore::open_existing(&root, JournalLimits::default()).unwrap();
    let journal = store.verify(&context(), head.as_ref()).unwrap();
    assert_eq!(
        journal.entries()[1].frame().previous,
        ExpectedParent::Head(reserved.tip.digest().clone())
    );
    let path = object(&root, fulfilled.tip.digest());
    let committed = fs::read(&path).unwrap();
    let mut altered = committed.clone();
    altered[committed.len() / 2] ^= 1;
    fs::write(&path, altered).unwrap();
    assert_error(cell.read().unwrap_err(), "FQUARRY-REF-232", 8);
    fs::write(&path, committed).unwrap();
    let disposition = Some(fulfilled.result.disposition);
    settle("verify_final_head", &cell, head.as_ref(), disposition, None);
}

fn object(root: &Path, digest: &WireDigest) -> PathBuf {
    root.join("objects").join(digest.as_str())
}

fn objects(root: &Path) -> BTreeSet<PathBuf> {
    fs::read_dir(root.join("objects"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

/// Every file below `root` with its bytes.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                found.insert(path, bytes);
            }
        }
    }
    found
}

fn config(cases: u32) -> ProptestConfig {
    ProptestConfig {
        cases,
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}

fn journal_context() -> JournalContext {
    JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:frames").unwrap(),
        SimWorldId::new("world:frames").unwrap(),
        EvidenceCutId::new("cut:frames").unwrap(),
    )
    .unwrap()
}

/// One effect whose JSON body is `size` bytes long. `{}` stands for every size below the 10 bytes that
/// `{"pad":""}` takes, because a request body must be JSON.
fn padded(position: usize, size: usize, seed: u64) -> EffectRequest {
    let mut noise = vec![0_u8; 2048];
    blake3::Hasher::new()
        .update(&seed.to_be_bytes())
        .finalize_xof()
        .fill(&mut noise);
    let pad: String = noise.iter().map(|byte| format!("{byte:02x}")).collect();
    let body = match size.checked_sub(10) {
        Some(length) => format!(r#"{{"pad":"{}"}}"#, &pad[..length]),
        None => "{}".to_owned(),
    };
    EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new(&format!("attempt:{position}")).unwrap(),
            effect: DomainEffectKey::new(&format!("effect:{position}")).unwrap(),
            transition: EffectTransitionKey::new(&format!("transition:{position}")).unwrap(),
            phase: EffectPhase::Reserved,
            predecessor: None,
        },
        body.as_bytes(),
        JournalLimits::default().semantics,
    )
    .unwrap()
}

/// Hash these frames again in this order, each naming the one before it, as a forger with the codec would.
fn relink(root: &Path, frames: Vec<JournalFrame>) -> JournalTip {
    let mut tip: Option<JournalTip> = None;
    for mut frame in frames {
        frame.previous = tip.as_ref().map_or(ExpectedParent::Genesis, |tip| {
            ExpectedParent::Head(tip.digest().clone())
        });
        let raw = frame.encode(JournalLimits::default().frame).unwrap();
        let digest = frame_digest(&raw).unwrap();
        fs::write(object(root, &digest), &raw).unwrap();
        let sequence = u64::try_from(frame.sequence.value()).unwrap();
        tip = Some(JournalTip::new(digest, sequence));
    }
    tip.unwrap()
}

fn refuses_as_altered(
    result: Result<VerifiedJournal, JournalError>,
    change: &str,
) -> Result<(), TestCaseError> {
    let Err(error) = result else {
        return Err(TestCaseError::fail(format!("{change} was accepted")));
    };
    prop_assert_eq!(
        (error.code(), error.exit_code()),
        ("FQUARRY-REF-232", 8),
        "{}: {}",
        change,
        error
    );
    Ok(())
}

proptest! {
    #![proptest_config(config(24))]

    /// BD-008 property (a).
    #[test]
    fn every_change_to_a_committed_frame_is_refused(
        bodies in prop::collection::vec((0_usize..=4096, any::<u64>()), 1..=64),
        chosen in any::<prop::sample::Index>(),
        other in any::<prop::sample::Index>(),
        offset in any::<prop::sample::Index>(),
        flip in 1_u8..=255,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("journal");
        let store = JournalStore::open(&root, JournalLimits::default()).unwrap();
        let mut tip = None;
        for (position, (size, seed)) in bodies.iter().enumerate() {
            let request = padded(position, *size, *seed);
            let disposition = FrameDisposition::Committed;
            let next = store.prepare(&journal_context(), tip.as_ref(), 1, &request, disposition);
            tip = Some(next.unwrap().tip);
        }
        let verify = |tip: &JournalTip| store.verify(&journal_context(), Some(tip));
        let tip = tip.unwrap();
        let journal = verify(&tip).unwrap();
        prop_assert_eq!(journal.entries().len(), bodies.len());
        let frames: Vec<_> = journal.entries().iter().map(|entry| entry.frame().clone()).collect();
        let paths: Vec<_> = journal
            .entries()
            .iter()
            .map(|entry| object(&root, &entry.recorded_at().frame))
            .collect();
        let k = chosen.index(frames.len());

        for (path, change) in [
            (&paths[k], "a flipped frame byte"),
            (&object(&root, &frames[k].body), "a flipped body byte"),
        ] {
            let original = fs::read(path).unwrap();
            let mut altered = original.clone();
            altered[offset.index(original.len())] ^= flip;
            fs::write(path, altered).unwrap();
            refuses_as_altered(verify(&tip), change)?;
            fs::write(path, original).unwrap();
        }

        let aside = paths[k].with_extension("aside");
        fs::rename(&paths[k], &aside).unwrap();
        refuses_as_altered(verify(&tip), "a dropped frame")?;
        fs::rename(&aside, &paths[k]).unwrap();

        let j = other.index(frames.len());
        if j != k {
            let (first, second) = (fs::read(&paths[j]).unwrap(), fs::read(&paths[k]).unwrap());
            fs::write(&paths[k], &first).unwrap();
            refuses_as_altered(verify(&tip), "a frame stored twice")?;
            fs::write(&paths[j], &second).unwrap();
            refuses_as_altered(verify(&tip), "two frames stored in each other's place")?;
            fs::write(&paths[j], &first).unwrap();
            fs::write(&paths[k], &second).unwrap();
        }

        // The same changes by a forger who rehashes the chain and supplies its new tip.
        let mut twice = frames.clone();
        twice.insert(k + 1, frames[k].clone());
        for (position, frame) in twice.iter_mut().enumerate() {
            frame.sequence = ExactU128(position as u128);
        }
        refuses_as_altered(verify(&relink(&root, twice)), "a rehashed duplicate")?;
        if frames.len() >= 3 {
            let inner = 1 + chosen.index(frames.len() - 2);
            let mut dropped = frames.clone();
            dropped.remove(inner);
            refuses_as_altered(verify(&relink(&root, dropped)), "a rehashed gap")?;
            let mut swapped = frames.clone();
            swapped.swap(inner, inner + 1);
            refuses_as_altered(verify(&relink(&root, swapped)), "a rehashed reordering")?;
        }
        prop_assert!(verify(&tip).is_ok());
    }
}

/// BD-008 property (b), exhaustively: the unpublished tail is the interrupted request's body and frame. Each is
/// cut at every byte offset, after an empty head, a reservation and a fulfilment.
#[test]
fn a_tail_torn_at_any_byte_recovers_the_committed_head() {
    let requests = [
        reserve("reserve:1", 60),
        fulfil("fulfil:1", 60),
        fulfil("fulfil:2", 60),
    ];
    for committed in 0..requests.len() {
        let (_dir, root, cell) = new_cell();
        let mut head = None;
        for request in &requests[..committed] {
            head = Some(commit(&cell, head.as_ref(), request).tip);
        }
        let stock = summary(&cell);
        let published = objects(&root);
        let tail = &requests[committed];
        interrupt(
            &cell,
            head.as_ref(),
            tail,
            PublicationBoundary::HeadTempWrite,
        );
        let marker = fs::read(root.join("RECOVERY")).unwrap();
        let recorded: serde_json::Value = serde_json::from_slice(&marker).unwrap();
        let candidate = JournalTip::new(
            WireDigest::parse_hex(recorded["candidate"]["digest"].as_str().unwrap()).unwrap(),
            committed as u64,
        );
        let store = JournalStore::open_existing(&root, JournalLimits::default()).unwrap();
        assert!(store.verify(&context(), Some(&candidate)).is_ok());
        let torn: Vec<_> = objects(&root).difference(&published).cloned().collect();
        assert_eq!(torn.len(), 2, "one body and one frame");
        for path in torn {
            let whole = fs::read(&path).unwrap();
            for cut in 0..whole.len() {
                fs::write(&path, &whole[..cut]).unwrap();
                fs::write(root.join("RECOVERY"), &marker).unwrap();
                let recovered = recover(&root, tail);
                assert_eq!(recovered.selection, RecoverySelection::OldHead);
                assert_eq!((&recovered.tip, recovered.result), (&head, None));
                let journal = cell.read().unwrap();
                assert_eq!(journal.tip(), head.as_ref());
                assert_eq!(journal.entries().len(), committed);
                let error = store.verify(&context(), Some(&candidate)).unwrap_err();
                assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
            }
            fs::write(&path, whole).unwrap();
        }
        assert_eq!(summary(&cell), stock);
        commit(&cell, head.as_ref(), tail);
        assert_eq!(cell.read().unwrap().entries().len(), committed + 1);
    }
}

#[derive(Clone, Debug)]
enum Op {
    Reserve(u64),
    Fulfil(u8, u64),
    /// Send an earlier request again, unchanged.
    Retry(usize),
    /// Send an earlier request's content under a new occurrence id.
    Fresh(usize),
}

fn ops() -> impl Strategy<Value = Vec<Op>> {
    prop::collection::vec(
        prop_oneof![
            2 => (1_u64..=120).prop_map(Op::Reserve),
            4 => (0_u8..4, 1_u64..=60).prop_map(|(ticket, quantity)| Op::Fulfil(ticket, quantity)),
            2 => any::<usize>().prop_map(Op::Retry),
            3 => any::<usize>().prop_map(Op::Fresh),
        ],
        1..=32,
    )
}

#[derive(Clone)]
struct Sent {
    occurrence: String,
    transition: String,
    quantity: u64,
    /// The stored disposition; `None` until the ledger has recorded this occurrence.
    stored: Option<FrameDisposition>,
}

/// BD-008 property (c), INV-LEDGER-2. The model knows only transitions and quantities: a transition is
/// authorized once, while it fits the 100-st opening stock or what is left of the reservation.
fn debit_is_the_sum_of_distinct_transitions(
    ops: &[Op],
    applies: Applies,
) -> Result<(), TestCaseError> {
    const LEASE: &str = "lease:1";
    let (_dir, _root, cell) = new_cell();
    let mut writer = cell.claim_writer().unwrap();
    let mut tip: Option<JournalTip> = None;
    let mut sent: Vec<Sent> = Vec::new();
    let mut authorized: BTreeMap<String, u64> = BTreeMap::new();
    for (attempt, op) in ops.iter().enumerate() {
        let new = |transition: String, quantity| Sent {
            occurrence: format!("attempt:{attempt}"),
            transition,
            quantity,
            stored: None,
        };
        let mut next = match op {
            Op::Reserve(quantity) => new(LEASE.to_owned(), *quantity),
            Op::Fulfil(ticket, quantity) => new(format!("ticket:{ticket}"), *quantity),
            Op::Retry(_) | Op::Fresh(_) if sent.is_empty() => continue,
            Op::Retry(index) => sent[index % sent.len()].clone(),
            Op::Fresh(index) => {
                let earlier = &sent[index % sent.len()];
                new(earlier.transition.clone(), earlier.quantity)
            }
        };
        let lease = next.transition == LEASE;
        let fulfilled: u64 = authorized
            .iter()
            .filter(|(transition, _)| transition.as_str() != LEASE)
            .map(|(_, quantity)| quantity)
            .sum();
        let reserved = authorized.get(LEASE).copied();
        let expected = match (next.stored, authorized.get(&next.transition)) {
            (Some(stored), _) => Ok(stored),
            (None, Some(quantity)) if *quantity == next.quantity => Ok(FrameDisposition::Committed),
            (None, Some(_)) => Err(("FQUARRY-REF-306", 6)),
            (None, None) => {
                let room = if lease {
                    OPENING_ST
                } else {
                    reserved.map_or(0, |reserved| reserved - fulfilled)
                };
                if next.quantity <= room {
                    authorized.insert(next.transition.clone(), next.quantity);
                    Ok(FrameDisposition::Committed)
                } else {
                    Ok(FrameDisposition::Refused)
                }
            }
        };
        let effect = if lease {
            reserve(&next.occurrence, next.quantity)
        } else {
            request(
                &next.occurrence,
                "shipment:1",
                &next.transition,
                EffectPhase::Fulfilled,
                Some(LEASE),
                next.quantity,
            )
        };
        let actual = match writer.commit(tip.as_ref(), &effect, admit) {
            Ok(committed) => {
                tip = Some(committed.tip);
                Ok(committed.result.disposition)
            }
            Err(error) => Err((error.code(), error.exit_code())),
        };
        prop_assert_eq!(actual, expected, "attempt {} {:?}", attempt, op);
        next.stored = actual.ok();
        sent.push(next);

        let reserved = authorized.get(LEASE).copied().unwrap_or(0);
        let distinct = authorized.values().sum::<u64>() - reserved;
        let debit = debited(&cell.read().unwrap(), applies);
        prop_assert_eq!(debit, distinct, "after attempt {}", attempt);
        prop_assert!(debit <= reserved);
        prop_assert_eq!(
            summary(&cell),
            (
                OPENING_ST - distinct,
                reserved - distinct,
                OPENING_ST - reserved
            )
        );
    }
    Ok(())
}

proptest! {
    #![proptest_config(config(24))]

    #[test]
    fn total_debit_is_the_sum_of_distinct_authorized_transitions(sequence in ops()) {
        debit_is_the_sum_of_distinct_transitions(&sequence, JournalEntry::applies_effect)?;
    }

    /// BD-009 property (c), INV-LEDGER-4: reading and exporting a journal that holds retries, aliases and
    /// refusals leaves its head, effect index, balances and every stored byte as they were.
    #[test]
    fn replaying_a_committed_journal_changes_nothing(
        sent in prop::collection::vec((0_u8..8, 0_u8..4, 1_u64..=60), 0..=32),
    ) {
        let (_dir, root, cell) = new_cell();
        let mut writer = cell.claim_writer().unwrap();
        let mut tip = writer.commit(None, &reserve("reserve:1", 100), admit).unwrap().tip;
        for (attempt, ticket, quantity) in sent {
            let effect = request(
                &format!("attempt:{attempt}"),
                "shipment:1",
                &format!("ticket:{ticket}"),
                EffectPhase::Fulfilled,
                Some("lease:1"),
                quantity,
            );
            match writer.commit(Some(&tip), &effect, admit) {
                Ok(committed) => tip = committed.tip,
                Err(error) => assert_error(error, "FQUARRY-REF-306", 6),
            }
        }
        let binding = || ReplayBinding {
            build: frame_digest(b"build").unwrap(),
            interpretation: frame_digest(b"interpretation").unwrap(),
            class: DeterminismClass::Exact,
            target: "synthetic".into(),
            synthetic: true,
        };
        let export = |journal: &VerifiedJournal| {
            let bundle = JournalReplayBundle::from_verified(journal, binding()).unwrap();
            bundle.to_canonical_bytes().unwrap()
        };
        let (stored, journal, balances) = (files(&root), cell.read().unwrap(), summary(&cell));
        let exported = export(&journal);

        let reopened = open(&root);
        let replayed = reopened.read().unwrap();
        prop_assert_eq!(export(&replayed), exported);
        prop_assert_eq!(replayed.tip(), Some(&tip));
        prop_assert_eq!(replayed.entries().len(), journal.entries().len());
        prop_assert!(replayed.effect_index() == journal.effect_index());
        prop_assert_eq!(summary(&reopened), balances);
        prop_assert!(files(&root) == stored, "a replay wrote to the cell");
    }
}

#[test]
fn a_reducer_that_debits_an_alias_fails_the_eighty_ton_row_and_the_debit_property() {
    let case = "twenty_ton_ticket_accepted_twice";
    let (_dir, cell, first, second) = ticket_accepted_twice();
    let disposition = Some(second.result.disposition);
    let wrong = observe(
        case,
        &cell,
        Some(&first.tip),
        disposition,
        None,
        debits_aliases,
    );
    assert_eq!((wrong.stock, expected(case).stock), (60, 80));

    // The same generator and check as the property above, with a fixed seed.
    let settings = ProptestConfig {
        max_shrink_iters: 0,
        ..config(64)
    };
    let seed = TestRng::deterministic_rng(RngAlgorithm::ChaCha);
    let outcome = TestRunner::new_with_rng(settings, seed).run(&ops(), |ops| {
        debit_is_the_sum_of_distinct_transitions(&ops, debits_aliases)
    });
    let Err(TestError::Fail(reason, _)) = outcome else {
        panic!("64 request sequences never exposed the broken reducer: {outcome:?}");
    };
    assert!(reason.message().contains("after attempt"), "{reason}");
}

fn purpose(name: &str, encoding: BodyEncoding) -> ExchangeExpectation {
    ExchangeExpectation::new(
        name,
        &EvidenceCutId::new("cut:fixture").unwrap(),
        ExpectedParent::Genesis,
        "fixture-producer-v1",
        "project-authored-access-v1",
        encoding,
    )
    .unwrap()
}

proptest! {
    #![proptest_config(config(64))]

    /// BD-008 property (d).
    #[test]
    fn equal_canonical_bytes_share_a_reference_and_never_cross_purposes(
        fields in prop::collection::btree_map("[a-z]{1,8}", "[ -~]{0,32}", 0..16),
    ) {
        let member = |(key, value): (&String, &String)| {
            format!("{} : {}", serde_json::json!(key), serde_json::json!(value))
        };
        let forward: Vec<_> = fields.iter().map(member).collect();
        let backward: Vec<_> = fields.iter().rev().map(member).collect();
        let canonical = |members: Vec<String>, separator: &str| {
            let spelled = format!("{{{}}}", members.join(separator));
            canonicalize_jcs(spelled.as_bytes(), DecodeBudget::standard()).unwrap()
        };
        let (first, second) = (canonical(forward, ",\n"), canonical(backward, " , "));
        prop_assert_eq!(&first, &second);

        let ticket = purpose("synthetic_ticket_v1", BodyEncoding::CanonicalJson);
        let forecast = purpose("synthetic_forecast_v1", BodyEncoding::CanonicalJson);
        let dir = tempfile::tempdir().unwrap();
        let store = |name: &str| CasStore::open(dir.path().join(name), StoreLimits::default()).unwrap();
        let (one, two) = (store("one"), store("two"));
        let put = |store: &CasStore, body: &[u8], purpose: &ExchangeExpectation| {
            let manifest = purpose.manifest_for(body).unwrap();
            (store.put_exchange(body, &manifest, purpose).unwrap(), manifest.body)
        };
        let (reference, body) = put(&one, &first, &ticket);
        prop_assert_eq!(&(reference.clone(), body.clone()), &put(&two, &second, &ticket));
        let hash = blake3::hash(&first).to_hex();
        prop_assert_eq!(body.as_str(), hash.as_str());

        let refused = |store: &CasStore| {
            let error = store.get_exchange(&reference, &forecast).unwrap_err();
            (error.code(), error.exit_code())
        };
        prop_assert_eq!(refused(&one), ("FQUARRY-REF-231", 6));
        // The forecast may hold the same bytes, under a reference of its own that opens nothing else.
        let (other, same_body) = put(&one, &first, &forecast);
        prop_assert_eq!(&same_body, &body);
        prop_assert_ne!(&other, &reference);
        prop_assert_eq!(refused(&one), ("FQUARRY-REF-231", 6));
        prop_assert_eq!(one.get_exchange(&reference, &ticket).unwrap().body, first);
    }
}
