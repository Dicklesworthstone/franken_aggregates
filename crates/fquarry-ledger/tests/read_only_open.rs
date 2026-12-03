//! Real filesystem controls for non-creating ledger readers (BD-024.02).
//! These checks establish local read behavior, not independent verification.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalStore, JournalTip};
use fquarry_ledger::{CasStore, StoreLimits};
use fquarry_wire::canonical::DecodeBudget;
use tempfile::tempdir;

fn context(run: &str) -> JournalContext {
    JournalContext::new(
        "synthetic-company",
        SimRunId::new(run).unwrap(),
        SimWorldId::new("synthetic-world").unwrap(),
        EvidenceCutId::new("synthetic-cut").unwrap(),
    )
    .unwrap()
}

/// Include directory names as well as bytes so a read cannot repair a namespace.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn visit(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path.strip_prefix(root).unwrap().to_owned();
            if fs::symlink_metadata(&path).unwrap().is_dir() {
                out.insert(relative, None);
                visit(root, &path, out);
            } else {
                out.insert(relative, Some(fs::read(&path).unwrap()));
            }
        }
    }
    let mut result = BTreeMap::new();
    visit(root, root, &mut result);
    result
}

fn populated(root: &Path) -> (JournalContext, JournalTip) {
    let context = context("synthetic-run");
    let cell = Cell::open(root, context.clone(), JournalLimits::default()).unwrap();
    let request = EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new("synthetic-occurrence").unwrap(),
            effect: DomainEffectKey::new("synthetic-shipment").unwrap(),
            transition: EffectTransitionKey::new("synthetic-reservation").unwrap(),
            phase: EffectPhase::Reserved,
            predecessor: None,
        },
        br#"{"amount":"60","synthetic":true,"unit":"dry-short-ton"}"#,
        DecodeBudget::standard(),
    )
    .unwrap();
    let committed = cell
        .claim_writer()
        .unwrap()
        .commit(None, &request, |_, _| Ok(FrameDisposition::Committed))
        .unwrap();
    (context, committed.tip)
}

#[test]
fn missing_store_is_not_created_by_any_existing_opener() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("absent");
    assert!(CasStore::open_existing(&root, StoreLimits::default()).is_err());
    assert!(JournalStore::open_existing(&root, JournalLimits::default()).is_err());
    assert!(
        Cell::open_existing(&root, context("synthetic-run"), JournalLimits::default()).is_err()
    );
    assert!(
        Cell::open_for_recovery(&root, context("synthetic-run"), JournalLimits::default()).is_err()
    );
    assert!(!root.exists());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}

#[test]
fn incomplete_namespaces_are_not_repaired() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("store");
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("objects")).unwrap();
    let before = snapshot(&root);
    assert!(CasStore::open_existing(&root, StoreLimits::default()).is_err());
    assert!(JournalStore::open_existing(&root, JournalLimits::default()).is_err());
    assert_eq!(snapshot(&root), before);
    assert!(!root.join("exchanges").exists());
}

#[test]
fn bare_cas_cannot_be_initialized_as_a_cell_by_a_reader() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("store");
    CasStore::open(&root, StoreLimits::default()).unwrap();
    let before = snapshot(&root);
    assert!(
        Cell::open_existing(&root, context("synthetic-run"), JournalLimits::default()).is_err()
    );
    assert!(
        Cell::open_for_recovery(&root, context("synthetic-run"), JournalLimits::default()).is_err()
    );
    assert_eq!(snapshot(&root), before);
    for name in ["LOCK", "CONTEXT", "HEAD", "FENCE"] {
        assert!(!root.join(name).exists());
    }
}

#[test]
fn complete_cell_and_immutable_journal_reopen_without_mutation() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (context, tip) = populated(&root);
    let before = snapshot(&root);

    CasStore::open_existing(&root, StoreLimits::default()).unwrap();
    let journal = JournalStore::open_existing(&root, JournalLimits::default())
        .unwrap()
        .verify(&context, Some(&tip))
        .unwrap();
    assert_eq!(journal.entries().len(), 1);
    assert_eq!(journal.tip(), Some(&tip));

    let cell = Cell::open_existing(&root, context, JournalLimits::default()).unwrap();
    let first = cell.read().unwrap();
    let second = cell.read().unwrap();
    assert_eq!(first.tip(), Some(&tip));
    assert_eq!(second.tip(), Some(&tip));
    assert_eq!(first.entries().len(), 1);
    assert_eq!(snapshot(&root), before);
}

#[test]
fn wrong_context_and_missing_controls_are_refused_without_repair() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (correct, _) = populated(&root);
    let before = snapshot(&root);
    let error =
        Cell::open_existing(&root, context("different-run"), JournalLimits::default()).unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-231");
    let error = Cell::open_for_recovery(&root, context("different-run"), JournalLimits::default())
        .unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-231");
    assert_eq!(snapshot(&root), before);

    fs::rename(root.join("FENCE"), root.join("FENCE.saved")).unwrap();
    let incomplete = snapshot(&root);
    assert!(Cell::open_existing(&root, correct.clone(), JournalLimits::default()).is_err());
    assert!(Cell::open_for_recovery(&root, correct, JournalLimits::default()).is_err());
    assert_eq!(snapshot(&root), incomplete);
    assert!(!root.join("FENCE").exists());
}

#[test]
fn corrupt_immutable_frame_is_not_repaired_by_existing_cell_open() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (context, tip) = populated(&root);
    fs::write(root.join("objects").join(tip.digest().as_str()), b"corrupt").unwrap();
    let before = snapshot(&root);
    let error = Cell::open_existing(&root, context, JournalLimits::default()).unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-232");
    assert_eq!(error.exit_code(), 8);
    assert_eq!(snapshot(&root), before);
}

#[test]
fn pending_recovery_is_preserved_and_never_run_by_a_reader() {
    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (context, _) = populated(&root);
    fs::write(root.join("RECOVERY"), b"unresolved-marker").unwrap();
    let before = snapshot(&root);
    let error = Cell::open_existing(&root, context.clone(), JournalLimits::default()).unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-310");
    assert_eq!(error.exit_code(), 9);
    let cell = Cell::open_for_recovery(&root, context, JournalLimits::default()).unwrap();
    assert_eq!(cell.read().unwrap_err().exit_code(), 9);
    // Opening permits explicit inspection of a pending cell, but never trusts
    // or cleans the deliberately malformed marker by itself.
    assert_eq!(snapshot(&root), before);
}

#[cfg(unix)]
#[test]
fn shared_cell_reads_require_no_write_access_to_the_lock() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    let (context, tip) = populated(&root);
    fs::set_permissions(root.join("LOCK"), fs::Permissions::from_mode(0o400)).unwrap();
    let before = snapshot(&root);
    let cell = Cell::open_existing(&root, context, JournalLimits::default()).unwrap();
    assert_eq!(cell.read().unwrap().tip(), Some(&tip));
    assert_eq!(snapshot(&root), before);
    assert_eq!(
        fs::metadata(root.join("LOCK"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o400
    );
}

#[cfg(unix)]
#[test]
fn symlinked_store_or_namespace_is_not_followed() {
    use std::os::unix::fs::symlink;

    let directory = tempdir().unwrap();
    let root = directory.path().join("cell");
    populated(&root);
    let link = directory.path().join("link");
    symlink(&root, &link).unwrap();
    assert!(CasStore::open_existing(&link, StoreLimits::default()).is_err());

    let other = directory.path().join("other");
    fs::create_dir(&other).unwrap();
    fs::create_dir(other.join("exchanges")).unwrap();
    symlink(root.join("objects"), other.join("objects")).unwrap();
    assert!(JournalStore::open_existing(&other, JournalLimits::default()).is_err());
    assert!(
        fs::symlink_metadata(other.join("objects"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
}
