//! BD-057 (GATE-VERIFY-04, ADR-VERIFY-07, INV-VERIFY-8): the assembler, pin resolution, premises, builds, the three
//! mutated controls of §41.2 and the rerun of each committed M0 battery.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::{
    CleanBuildManifest, PathDigest, RunnerKind, RunnerReceipt, ToolchainDigest, VERIFY_BUDGET,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::plan_evidence::assemble::{
    ASSEMBLER_PATH, AssemblyInputs, MOR_CASE_PATH, MeasuredBuild, PLAN_PATH, STACK_LOCK_PATH,
    assemble_plan_evidence_bundle,
};
use fquarry_verify::plan_evidence::{
    BatteryProgram, CleanHostContext, ClosureId, EvidenceStatus, FA_MANIFEST_REFERENCE_COMMIT,
    FA_PIN_FULL_COMMIT, FRANKENSIM_PIN_FULL_COMMIT, HostObservation, M0_REPRODUCED_BATTERIES,
    MeasuredArchive, PinResolutionSource, PlanEvidenceBundle, PlanEvidenceError, PremiseEntry,
    PremiseLabel, PremiseRef, REQUIRED_M0_ANSWERS, ReproduciblePin, SourceReceiptRef,
    missing_source_premise, reproduce_battery, reproduce_on_clean_host, require_m0_answers,
    resolve_pin, validate_premises_and_sources,
};
use proptest::prelude::*;

const FA_ARCHIVE: &str = "archives/franken_accounting.pack";
const GENERATED: &str = "src/generated.rs";
const RULING_PATH: &str = "planning/brenner/analyses/ADJ_lead_X1-X8.md";

/// Four FACTs, one for each kind of evidence that the bundle can hold, then statements that need none.
const PLAN: &str = "\
# A plan

- FACT. A row says so (E001).
- FACT. The pinned source says so (`src/lib.rs:3@455fd0f`), and a row
  agrees (E001).
- FACT. The lead ruled so (ADJ-X7-1).

**FACT.** A script computes it (`python3 -I tools/oc/suite.py --check`).

```text
FACT. An example in a code block states nothing (E999).
```

DESIGN. A choice needs no evidence (E999).
";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

fn write(tree: &Path, path: &str, bytes: impl AsRef<[u8]>) {
    let path = tree.join(path);
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, bytes).expect("write");
}

fn source_row(id: &str, tier: &str) -> String {
    format!(
        "[[sources]]\nsource_id = \"{id}\"\ncanonical_url = \"https://example.org/{id}\"\n\
         licence = {{ tier = \"{tier}\" }}\n\n"
    )
}

/// A small tree with every file that the assembler reads. Its stack lock is the repository's.
fn small_tree() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().expect("tempdir");
    let tree = tmp.path();
    write(tree, PLAN_PATH, PLAN);
    write(
        tree,
        MOR_CASE_PATH,
        "| Id | Status |\n|---|---|\n| E001 | FACT |\n",
    );
    write(tree, RULING_PATH, "- **ADJ-X7-1 (binary).** A ruling.\n");
    write(tree, ASSEMBLER_PATH, "print('assembled')\n");
    write(tree, "tools/oc/suite.py", "print('checked')\n");
    write(
        tree,
        "planning/brenner/deliverables/scripts/probe.py",
        "print('probed')\n",
    );
    let lock = fs::read(repo_root().join(STACK_LOCK_PATH)).expect("the stack lock");
    write(tree, STACK_LOCK_PATH, lock);
    write(
        tree,
        "registries/sources.toml",
        source_row("one", "T1PublicDomain") + &source_row("banned", "T4Banned"),
    );
    write(
        tree,
        "registries/m0_week1_mirror_r2.toml",
        source_row("one", "T1PublicDomain") + &source_row("two", "T2OpenAttribution"),
    );
    write(
        tree,
        "registries/dr3_mirror.toml",
        source_row("report", "T1PublicDomain"),
    );
    write(
        tree,
        "registries/day1_tape/vmc_sources.toml",
        source_row("filing", "T3IsolatedOrFactsOnly"),
    );
    write(
        tree,
        "crates/fquarry-verify/fixtures/known_answers/README.md",
        "No battery here.\n",
    );
    write(tree, "Cargo.lock", "version = 4\n");
    write(tree, GENERATED, "pub const N: u8 = 1;\n");
    tmp
}

fn tree_files(tree: &Path, folder: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
    for entry in fs::read_dir(folder).expect("read_dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            tree_files(tree, &path, out);
        } else {
            let name = path.strip_prefix(tree).expect("inside").to_str();
            out.insert(
                name.expect("utf-8").to_owned(),
                fs::read(&path).expect("read"),
            );
        }
    }
}

fn manifest_of(tree: &Path) -> CleanBuildManifest {
    let mut files = BTreeMap::new();
    tree_files(tree, tree, &mut files);
    let digests: BTreeMap<_, _> = files
        .iter()
        .map(|(path, bytes)| (path.clone(), blake3_wire_digest(bytes)))
        .collect();
    let toolchain = ToolchainDigest {
        channel: "1.100.0".into(),
        digest: blake3_wire_digest(b"toolchain"),
    };
    CleanBuildManifest {
        source_tree: CleanBuildManifest::compute_source_tree_digest(&digests).expect("digest"),
        generated_sources: vec![PathDigest {
            path: GENERATED.into(),
            digest: digests[GENERATED].clone(),
        }],
        allowlisted_env: vec![],
        build_scripts_and_proc_macros: vec![],
        toolchain: toolchain.clone(),
        lock_checksums: digests["Cargo.lock"].clone(),
        feature_union: blake3_wire_digest(b"features"),
        runner: RunnerReceipt {
            kind: RunnerKind::RchWorker,
            host: "worker-1".into(),
            toolchain,
            clean_input_manifest: None,
        },
    }
}

fn fa_archive() -> MeasuredArchive {
    MeasuredArchive {
        digest: blake3_wire_digest(b"the FA archive"),
        identity: FA_PIN_FULL_COMMIT.into(),
    }
}

/// The bundle of the small tree, and a clean host on which every pin resolves.
fn small_bundle(tree: &Path) -> (PlanEvidenceBundle, CleanHostContext) {
    let inputs = AssemblyInputs {
        archives: [(FA_ARCHIVE.to_owned(), fa_archive())].into(),
        builds: vec![MeasuredBuild {
            closure: ClosureId::Main,
            target_triple: "x86_64-unknown-linux-gnu".into(),
            cargo_lock: "Cargo.lock".into(),
            manifest: manifest_of(tree),
        }],
        receipts: ["one", "report", "filing"]
            .map(|id| (id.to_owned(), blake3_wire_digest(id.as_bytes())))
            .into(),
    };
    let bundle = assemble_plan_evidence_bundle(tree, &inputs).expect("assemble");
    let remotes = bundle
        .pins
        .iter()
        .filter_map(|pin| {
            let locator = pin.remote_locator.clone()?;
            Some(((pin.pin_id.clone(), locator), pin.identity()?))
        })
        .collect();
    let ctx = CleanHostContext {
        host: HostObservation {
            host_id: "clean-1".into(),
            ..HostObservation::default()
        },
        remotes,
        archives: inputs.archives,
        programs: BTreeMap::new(),
        tree: tree.to_owned(),
    };
    (bundle, ctx)
}

fn resealed(mut bundle: PlanEvidenceBundle) -> PlanEvidenceBundle {
    bundle.bundle_digest = bundle.compute_bundle_digest().expect("digest");
    bundle
}

fn pin<'a>(bundle: &'a PlanEvidenceBundle, id: &str) -> &'a ReproduciblePin {
    let found = bundle.pins.iter().find(|pin| pin.pin_id == id);
    found.unwrap_or_else(|| panic!("no pin {id}"))
}

fn doc(tree: &Path, path: &str) -> EvidenceStatus {
    EvidenceStatus::ReportedInCompanion {
        doc: PathDigest {
            path: path.into(),
            digest: blake3_wire_digest(&fs::read(tree.join(path)).expect("read")),
        },
    }
}

#[test]
fn assembler_tags_each_fact_with_the_evidence_that_it_names() {
    let tmp = small_tree();
    let (bundle, _) = small_bundle(tmp.path());
    let tagged: Vec<(&str, &str, &EvidenceStatus)> = bundle
        .premises
        .iter()
        .map(|entry| {
            let status = entry.status.as_ref().expect("tagged");
            (
                entry.premise.premise_id.as_str(),
                entry.premise.anchor.as_str(),
                status,
            )
        })
        .collect();
    let pinned = EvidenceStatus::CheckedAtPinnedSource {
        pin: FA_PIN_FULL_COMMIT.into(),
        archive: Some(fa_archive().digest),
    };
    let no_receipt = EvidenceStatus::NotReproducedHere {
        why: "no receipt in the bundle".into(),
    };
    assert_eq!(
        tagged,
        [
            ("plan:3", "E001", &doc(tmp.path(), MOR_CASE_PATH)),
            ("plan:4", "src/lib.rs:3@455fd0f", &pinned),
            ("plan:6", "ADJ-X7-1", &doc(tmp.path(), RULING_PATH)),
            (
                "plan:8",
                "tools/oc/suite.py",
                &doc(tmp.path(), "tools/oc/suite.py")
            ),
            ("source:two", "https://example.org/two", &no_receipt),
        ]
    );
    let sources: Vec<(&str, bool)> = bundle
        .sources
        .iter()
        .map(|source| (source.source_id.as_str(), source.receipt_digest.is_some()))
        .collect();
    assert_eq!(
        sources,
        [
            ("filing", true),
            ("one", true),
            ("report", true),
            ("two", false)
        ]
    );
    assert_eq!(
        validate_premises_and_sources(&bundle.premises, &bundle.sources).expect("valid"),
        ["two"]
    );
}

#[test]
fn a_receipt_of_a_source_without_a_usable_row_stops_the_assembly() {
    let tmp = small_tree();
    for id in ["unknown", "banned"] {
        let inputs = AssemblyInputs {
            receipts: [(id.to_owned(), blake3_wire_digest(b"receipt"))].into(),
            ..AssemblyInputs::default()
        };
        assert_eq!(
            assemble_plan_evidence_bundle(tmp.path(), &inputs).err(),
            Some(PlanEvidenceError::Incomplete(format!(
                "a registry row for the source `{id}`, which has a receipt"
            )))
        );
    }
}

/// A FACT whose anchor leads nowhere, or that gives only a URL, stops the gate by its id.
#[test]
fn facts_without_evidence_in_the_bundle_are_refused_by_name() {
    let tmp = small_tree();
    let plan = "FACT. No such row (E002).\n\nFACT. No such pin, though a row exists (`a.rs:1@deadbee`, E001).\n\n\
                FACT. A page says so (https://example.org, accessed 2026-11-28).\n\nFACT. A row says so (E001).\n";
    write(tmp.path(), PLAN_PATH, plan);
    let (bundle, _) = small_bundle(tmp.path());
    assert_eq!(
        validate_premises_and_sources(&bundle.premises, &bundle.sources),
        Err(PlanEvidenceError::UnsupportedFacts(
            ["plan:1", "plan:3", "plan:5"].map(String::from).into()
        ))
    );
}

#[test]
fn assembler_takes_every_pin_of_the_lock_and_the_cited_commits() {
    let tmp = small_tree();
    let (bundle, _) = small_bundle(tmp.path());
    let ids: Vec<&str> = bundle.pins.iter().map(|pin| pin.pin_id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "asupersync@0.7.0",
            "blake3@1.8.8",
            "ed25519-dalek@2.2.0",
            "franken-decision@0.7.0",
            "franken-evidence@0.7.0",
            "franken-kernel@0.7.0",
            "franken_accounting@455fd0fd",
            "franken_accounting@f32c64a6",
            "franken_aggregates@a597fdfd",
            "franken_mining@f3134cb2",
            "franken_networkx@0.4.1",
            "franken_networkx@16d42659",
            "frankenscipy@0.5.1",
            "frankensim@1db0c116",
            "fsqlite@0.5.1",
            "roxmltree@0.20.0",
            "serde_json@1.0.154",
            "sha2@0.10.9",
            "toml@0.8.23",
            "zip@2.6.1",
        ]
    );
    let reference_only: Vec<&str> = bundle
        .pins
        .iter()
        .filter(|pin| pin.reference_only)
        .map(|pin| pin.commit_or_version.as_str())
        .collect();
    assert_eq!(
        reference_only,
        [
            FA_MANIFEST_REFERENCE_COMMIT,
            "a597fdfda24642172b0f9502b94f45d4208211f1"
        ]
    );

    // The archive proves the FA pin, which the lock could not resolve.
    let fa = pin(&bundle, "franken_accounting@455fd0fd");
    assert_eq!(fa.remote_locator, None);
    assert_eq!(
        fa.evidence_status,
        EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_FULL_COMMIT.into(),
            archive: Some(fa_archive().digest)
        }
    );
    let identity = |id| pin(&bundle, id).identity().expect("identity");
    assert_eq!(identity("blake3@1.8.8"), "blake3 =1.8.8");
    assert_eq!(identity("frankensim@1db0c116"), FRANKENSIM_PIN_FULL_COMMIT);
    assert_eq!(
        identity("franken_networkx@0.4.1"),
        "9b566128fc0feedc18b610b77cf5029d84f974fd"
    );
}

#[test]
fn bundle_round_trips_in_its_canonical_encoding_only() {
    let tmp = small_tree();
    let (bundle, _) = small_bundle(tmp.path());
    let bytes = bundle.to_canonical_jcs_bytes(VERIFY_BUDGET).expect("JCS");
    let decoded = PlanEvidenceBundle::decode_strict(&bytes, VERIFY_BUDGET).expect("decode");
    assert_eq!(decoded, bundle);

    let spaced = serde_json::to_vec_pretty(&bundle).expect("json");
    assert!(matches!(
        PlanEvidenceBundle::decode_strict(&spaced, VERIFY_BUDGET),
        Err(PlanEvidenceError::Canonicalization(_))
    ));
    let mut changed = bundle.clone();
    changed.pins.pop();
    assert!(matches!(
        changed.to_canonical_jcs_bytes(VERIFY_BUDGET),
        Err(PlanEvidenceError::BundleDigestMismatch { .. })
    ));
    changed = bundle;
    changed.schema = "fquarry.plan_evidence_bundle.v2".into();
    assert!(matches!(
        resealed(changed).verify_bundle_integrity(),
        Err(PlanEvidenceError::UnsupportedSchema(_))
    ));
}

/// First the remote, then the archive, and nothing else.
#[test]
fn pin_resolution_uses_the_remote_then_the_archive() {
    let digest = blake3_wire_digest(b"archive");
    let locator = "https://example.org/repo.git";
    let mut pin = ReproduciblePin {
        pin_id: "repo".into(),
        commit_or_version: FA_PIN_FULL_COMMIT.into(),
        remote_locator: Some(locator.into()),
        archive_bundle: Some(PathDigest {
            path: "repo.pack".into(),
            digest: digest.clone(),
        }),
        evidence_status: EvidenceStatus::NotReproducedHere { why: "new".into() },
        reference_only: false,
    };
    let remote = ("repo".to_owned(), locator.to_owned());
    let mut ctx = CleanHostContext::default();
    ctx.archives.insert(
        "repo.pack".into(),
        MeasuredArchive {
            digest: digest.clone(),
            identity: FA_PIN_FULL_COMMIT.into(),
        },
    );
    ctx.remotes
        .insert(remote.clone(), FA_PIN_FULL_COMMIT.into());
    assert_eq!(
        resolve_pin(&pin, &ctx),
        Ok(PinResolutionSource::VerifiedRemote {
            locator: locator.into(),
            resolved_commit_or_version: FA_PIN_FULL_COMMIT.into()
        })
    );
    ctx.remotes.clear();
    assert_eq!(
        resolve_pin(&pin, &ctx),
        Ok(PinResolutionSource::BundledArchive {
            archive_path: "repo.pack".into(),
            archive_digest: digest.clone(),
            resolved_commit_or_version: FA_PIN_FULL_COMMIT.into()
        })
    );

    // A remote that answers with its current head is refused, even though the archive would do.
    ctx.remotes
        .insert(remote, FRANKENSIM_PIN_FULL_COMMIT.into());
    let refused = resolve_pin(&pin, &ctx).expect_err("another commit");
    assert!(matches!(refused, PlanEvidenceError::SubstitutedHead { .. }));
    ctx.remotes.clear();

    // So is an archive that holds another commit.
    let archive = ctx.archives.get_mut("repo.pack").expect("archive");
    archive.identity = FRANKENSIM_PIN_FULL_COMMIT.into();
    let refused = resolve_pin(&pin, &ctx).expect_err("another commit");
    assert!(matches!(refused, PlanEvidenceError::SubstitutedHead { .. }));

    // And an archive with other bytes, a missing archive, and a pin with neither.
    let archive = ctx.archives.get_mut("repo.pack").expect("archive");
    archive.digest = blake3_wire_digest(b"other bytes");
    let refused = resolve_pin(&pin, &ctx).expect_err("other bytes");
    assert!(matches!(
        refused,
        PlanEvidenceError::ArchiveDigestMismatch { .. }
    ));
    assert_eq!(refused.refusal_code(), "FQUARRY-REF-232");
    ctx.archives.clear();
    let refused = resolve_pin(&pin, &ctx).expect_err("no archive");
    assert!(matches!(refused, PlanEvidenceError::MissingArchive { .. }));
    assert_eq!(refused.refusal_code(), "FQUARRY-REF-233");
    pin.archive_bundle = None;
    assert_eq!(
        resolve_pin(&pin, &ctx),
        Err(PlanEvidenceError::UnresolvedPin("repo".into()))
    );
}

#[test]
fn a_pin_is_a_full_commit_or_an_exact_version() {
    let pin = |id: &str| ReproduciblePin {
        pin_id: "repo".into(),
        commit_or_version: id.into(),
        remote_locator: None,
        archive_bundle: None,
        evidence_status: EvidenceStatus::NotReproducedHere { why: "new".into() },
        reference_only: false,
    };
    for id in [FA_PIN_FULL_COMMIT, "=1.2.3"] {
        assert_eq!(pin(id).validate(), Ok(()));
    }
    for id in ["HEAD", "head", "refs/remotes/origin/HEAD"] {
        assert!(matches!(
            pin(id).validate(),
            Err(PlanEvidenceError::SubstitutedHead { .. })
        ));
    }
    for id in ["455fd0fd", "main", "1.2.3", ""] {
        assert!(matches!(
            pin(id).validate(),
            Err(PlanEvidenceError::InvalidPin { .. })
        ));
    }
    let mut elsewhere = pin(FA_PIN_FULL_COMMIT);
    elsewhere.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
        pin: FRANKENSIM_PIN_FULL_COMMIT.into(),
        archive: None,
    };
    assert!(matches!(
        elsewhere.validate(),
        Err(PlanEvidenceError::InvalidPin { .. })
    ));
}

fn premise(id: &str, label: PremiseLabel, status: Option<EvidenceStatus>) -> PremiseEntry {
    PremiseEntry {
        premise: PremiseRef {
            premise_id: id.into(),
            label,
            anchor: "E001".into(),
            source_id: None,
            summary: "a statement".into(),
        },
        status,
    }
}

#[test]
fn every_premise_needs_one_status_and_a_fact_needs_one_that_supports_it() {
    let not_here = || EvidenceStatus::NotReproducedHere {
        why: "no copy".into(),
    };
    let working_tree = EvidenceStatus::ObservedWorkingTree {
        repo: "franken_accounting".into(),
        tree: blake3_wire_digest(b"tree"),
    };
    let check = |premises: &[PremiseEntry]| validate_premises_and_sources(premises, &[]);
    let open = premise("p1", PremiseLabel::Open, Some(not_here()));
    assert_eq!(check(std::slice::from_ref(&open)), Ok(vec![]));
    assert_eq!(
        check(&[]),
        Err(PlanEvidenceError::Incomplete("premises".into()))
    );
    assert_eq!(
        check(&[premise("p1", PremiseLabel::Design, None)]),
        Err(PlanEvidenceError::UntaggedPremise("p1".into()))
    );
    assert_eq!(
        check(&[open.clone(), open]),
        Err(PlanEvidenceError::DuplicatePremise("p1".into()))
    );
    for status in [not_here(), working_tree] {
        assert_eq!(
            check(&[premise("p1", PremiseLabel::Fact, Some(status))]),
            Err(PlanEvidenceError::UnsupportedFacts(vec!["p1".into()]))
        );
    }
}

#[test]
fn a_source_without_a_receipt_is_an_explicit_unresolved_premise() {
    let source = SourceReceiptRef {
        source_id: "msha.mines".into(),
        locator: "https://example.org/mines".into(),
        licence_tier: "T1PublicDomain".into(),
        receipt_digest: None,
    };
    let sources = std::slice::from_ref(&source);
    let unresolved = missing_source_premise(&source);
    assert_eq!(unresolved.premise.label, PremiseLabel::Open);
    assert_eq!(
        validate_premises_and_sources(&[unresolved], sources),
        Ok(vec!["msha.mines".into()])
    );
    let other = premise(
        "p1",
        PremiseLabel::Open,
        Some(EvidenceStatus::NotReproducedHere { why: "?".into() }),
    );
    assert_eq!(
        validate_premises_and_sources(&[other], sources),
        Err(PlanEvidenceError::UnrecordedMissingSource(
            "msha.mines".into()
        ))
    );
}

/// On a clean host the small bundle passes every check up to the batteries, which its tree does not have.
#[test]
fn reproduction_checks_host_files_builds_pins_and_premises_before_the_batteries() {
    let tmp = small_tree();
    let (bundle, ctx) = small_bundle(tmp.path());
    assert_eq!(
        reproduce_on_clean_host(&bundle, &ctx),
        Err(PlanEvidenceError::Incomplete(
            "battery BD-021.01 (GATE-ACCT-01)".into()
        ))
    );
    for dirty in ["network", "repository", "credential"] {
        let mut ctx = ctx.clone();
        let list = match dirty {
            "network" => &mut ctx.host.network_interfaces,
            "repository" => &mut ctx.host.repositories,
            _ => &mut ctx.host.credentials,
        };
        list.push(dirty.into());
        assert_eq!(
            reproduce_on_clean_host(&bundle, &ctx),
            Err(PlanEvidenceError::HostNotClean(dirty.into()))
        );
    }
    let mut unnamed = ctx.clone();
    unnamed.host.host_id.clear();
    assert!(matches!(
        reproduce_on_clean_host(&bundle, &unnamed),
        Err(PlanEvidenceError::HostNotClean(_))
    ));
    write(tmp.path(), MOR_CASE_PATH, "| E001 | CORRECTED |\n");
    assert!(matches!(
        reproduce_on_clean_host(&bundle, &ctx),
        Err(PlanEvidenceError::FileDigestMismatch { path, .. }) if path == MOR_CASE_PATH
    ));
}

/// §41.2: a HEAD substituted for a pin, a removed archive and an altered generated compile input must each fail.
#[test]
fn the_three_mutated_controls_fail() {
    let tmp = small_tree();
    let (bundle, ctx) = small_bundle(tmp.path());

    let mut head = bundle.clone();
    let fa = head
        .pins
        .iter_mut()
        .find(|pin| pin.commit_or_version == FA_PIN_FULL_COMMIT)
        .expect("the FA pin");
    fa.commit_or_version = "HEAD".into();
    let refused = reproduce_on_clean_host(&resealed(head), &ctx).expect_err("HEAD");
    assert!(
        matches!(&refused, PlanEvidenceError::SubstitutedHead { observed, .. } if observed == "HEAD")
    );
    assert_eq!(refused.refusal_code(), "FQUARRY-REF-232");

    let mut without_archive = ctx.clone();
    without_archive.archives.clear();
    let refused = reproduce_on_clean_host(&bundle, &without_archive).expect_err("no archive");
    assert!(
        matches!(&refused, PlanEvidenceError::MissingArchive { archive_path, .. } if archive_path == FA_ARCHIVE)
    );
    assert_eq!(refused.refusal_code(), "FQUARRY-REF-233");

    write(tmp.path(), GENERATED, "pub const N: u8 = 2;\n");
    let refused = reproduce_on_clean_host(&bundle, &ctx).expect_err("altered input");
    assert!(
        matches!(&refused, PlanEvidenceError::FileDigestMismatch { path, .. } if path == GENERATED)
    );
    assert_eq!(refused.refusal_code(), "FQUARRY-REF-232");

    // An untracked file beside the recorded ones changes the tree digest.
    write(tmp.path(), GENERATED, "pub const N: u8 = 1;\n");
    write(tmp.path(), "src/untracked.rs", "pub const M: u8 = 1;\n");
    assert!(matches!(
        reproduce_on_clean_host(&bundle, &ctx),
        Err(PlanEvidenceError::BuildTreeMismatch { .. })
    ));
}

/// The bundle of this repository: every FACT of the plan has evidence, and every committed battery gives the answers
/// that `derive_stages.py` derived without product code.
#[test]
fn this_repository_has_evidence_for_every_fact_and_reproduces_its_batteries() {
    let root = repo_root();
    let bundle = assemble_plan_evidence_bundle(&root, &AssemblyInputs::default()).expect("bundle");
    bundle.verify_files(&root).expect("files");
    let missing = validate_premises_and_sources(&bundle.premises, &bundle.sources).expect("facts");
    assert_eq!(missing.len(), bundle.sources.len());
    let facts = bundle
        .premises
        .iter()
        .filter(|entry| entry.premise.label == PremiseLabel::Fact)
        .count();
    assert!(facts > 50, "the plan has {facts} FACTs");

    // The mirror captures from any of these files, and each receipt needs its row.
    let held: BTreeSet<&str> = bundle
        .sources
        .iter()
        .map(|source| source.source_id.as_str())
        .collect();
    let mut registries = BTreeMap::new();
    tree_files(&root, &root.join("registries"), &mut registries);
    registries.retain(|path, _| path.ends_with(".toml"));
    for (path, bytes) in &registries {
        let text = std::str::from_utf8(bytes).expect("utf-8");
        for row in text.split("\n[[sources]]\n").skip(1) {
            let id = row
                .split("source_id = \"")
                .nth(1)
                .and_then(|id| id.split('"').next());
            let id = id.expect("each row has an id");
            let banned = row.contains("tier = \"T4Banned\"");
            assert!(
                banned || held.contains(id),
                "{path}: the bundle lacks `{id}`"
            );
        }
    }

    let committed: BTreeSet<&str> = bundle
        .known_answers
        .iter()
        .map(|battery| battery.battery_id.as_str())
        .collect();
    // `cargo test` has no pinned program, no captured table and no `oracle` closure: these run in tests/e2e/bd-016.sh,
    // bd-021.07.sh, bd-021.08.sh and bd-021.15.sh.
    let elsewhere = ["BD-016", "BD-021.07", "BD-021.08", "BD-021.15"];
    assert!(committed.contains("BD-021.01") && elsewhere.iter().all(|id| committed.contains(id)));
    for battery in committed
        .iter()
        .filter(|battery| !elsewhere.contains(battery))
    {
        let run =
            reproduce_battery(&bundle, battery, &BTreeMap::new()).unwrap_or_else(|e| panic!("{e}"));
        assert!(run.output_count > 0);
    }
    // The gate stays open until each M0 battery has its stage file.
    let first_absent = M0_REPRODUCED_BATTERIES
        .iter()
        .find(|(battery, _)| !committed.contains(battery));
    assert_eq!(
        require_m0_answers(&bundle),
        first_absent.map_or(Ok(()), |(battery, gate)| {
            Err(PlanEvidenceError::Incomplete(format!(
                "battery {battery} ({gate})"
            )))
        })
    );
}

/// A battery whose registered answer differs is refused by the name of that answer.
#[test]
fn a_battery_that_answers_differently_is_refused() {
    let mut bundle =
        assemble_plan_evidence_bundle(&repo_root(), &AssemblyInputs::default()).expect("bundle");
    let battery = bundle
        .known_answers
        .iter_mut()
        .find(|battery| battery.battery_id == "BD-021.01")
        .expect("GATE-ACCT-01");
    battery.expected_outputs[0].digest = blake3_wire_digest(b"another answer");
    let name = battery.expected_outputs[0].name.clone();
    assert_eq!(
        reproduce_battery(&bundle, "BD-021.01", &BTreeMap::new()),
        Err(PlanEvidenceError::BatteryOutputMismatch {
            battery_id: "BD-021.01".into(),
            differing: vec![name]
        })
    );
    assert!(matches!(
        reproduce_battery(&bundle, "BD-099", &BTreeMap::new()),
        Err(PlanEvidenceError::Incomplete(_))
    ));
}

/// BD-021: each known answer of M0 has one battery that owns it and one registered case there. A set of batteries with
/// one missing or doubled is refused by name, and so is a battery that registers a case twice.
#[test]
fn each_known_answer_has_one_battery_and_one_registered_case() {
    let whole =
        assemble_plan_evidence_bundle(&repo_root(), &AssemblyInputs::default()).expect("bundle");
    let ids: BTreeSet<&str> = REQUIRED_M0_ANSWERS.iter().map(|(id, ..)| *id).collect();
    assert_eq!(ids.len(), REQUIRED_M0_ANSWERS.len());
    assert_eq!(ids.iter().filter(|id| id.starts_with("KA")).count(), 33);
    for (id, owner, case) in REQUIRED_M0_ANSWERS {
        let batteries = whole.known_answers.iter().filter(|b| b.battery_id == owner);
        let cases = batteries.flat_map(|b| &b.expected_outputs);
        assert_eq!(
            cases.filter(|output| output.name == case).count(),
            1,
            "{id}"
        );
    }

    for index in 0..whole.known_answers.len() {
        let mut fewer = whole.clone();
        let gone = fewer.known_answers.remove(index);
        let named = format!("battery {} ({})", gone.battery_id, gone.gate_id);
        assert_eq!(
            require_m0_answers(&fewer),
            Err(PlanEvidenceError::Incomplete(named))
        );
        let mut more = whole.clone();
        more.known_answers.push(gone);
        assert_eq!(
            require_m0_answers(&more),
            Err(PlanEvidenceError::Incomplete(
                "one entry per battery".into()
            ))
        );
    }

    let mut doubled = whole;
    let battery = &mut doubled.known_answers[0];
    let first = battery.expected_outputs[0].clone();
    battery.expected_outputs.push(first);
    let id = battery.battery_id.clone();
    assert!(matches!(
        reproduce_battery(&doubled, &id, &BTreeMap::new()),
        Err(PlanEvidenceError::BatteryOutputMismatch { battery_id, .. }) if battery_id == id
    ));
}

/// BD-016's battery is the program that the host names, with the registered arguments and then the host's own.
#[cfg(unix)]
#[test]
fn a_battery_with_its_own_program_is_refused_without_it_and_runs_the_measured_one() {
    use std::os::unix::fs::PermissionsExt;

    let bundle =
        assemble_plan_evidence_bundle(&repo_root(), &AssemblyInputs::default()).expect("bundle");
    let run = |programs: &BTreeMap<String, BatteryProgram>| {
        reproduce_battery(&bundle, "BD-016", programs)
    };
    let failed = |result| match result {
        Err(PlanEvidenceError::BatteryRerunFailed { detail, .. }) => detail,
        other => panic!("{other:?}"),
    };
    assert!(failed(run(&BTreeMap::new())).contains("no case program"));

    // A stand-in that says which arguments it got, as the name of its only output.
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("stand-in");
    let script = "#!/bin/sh\nprintf '[{\"digest\":\"%064d\",\"name\":\"%s\"}]' 0 \"$*\"\n";
    fs::write(&path, script).expect("write");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).expect("chmod");
    let mut program = BatteryProgram {
        executable_path: path.to_str().expect("UTF-8").into(),
        binary_digest: blake3_wire_digest(script.as_bytes()),
        host_args: vec!["--pins".into(), "/pins".into()],
    };
    let programs = BTreeMap::from([("BD-016".to_owned(), program.clone())]);
    let Err(PlanEvidenceError::BatteryOutputMismatch { differing, .. }) = run(&programs) else {
        panic!("the stand-in gives none of the registered answers");
    };
    let argv = "--mode gate-fa-01-m0-v1 --cut cut.m0.gate_fa_01.v1 --pins /pins";
    assert!(differing.iter().any(|name| name == argv), "{differing:?}");
    assert!(differing.iter().any(|name| name == "kat16-rows-111"));

    program.binary_digest = blake3_wire_digest(b"another program");
    let programs = BTreeMap::from([("BD-016".to_owned(), program)]);
    assert!(failed(run(&programs)).contains("UnregisteredRunner"));
}

/// §40.5: BD-015 owns `EvidenceStatus`, and the verifier has no second definition.
#[test]
fn evidence_status_has_one_definition() {
    let mut sources = BTreeMap::new();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    tree_files(&src, &src, &mut sources);
    let owners: Vec<&String> = sources
        .iter()
        .filter(|(_, bytes)| String::from_utf8_lossy(bytes).contains("enum EvidenceStatus"))
        .map(|(path, _)| path)
        .collect();
    assert_eq!(owners, ["plan_evidence.rs"]);
}

fn any_status() -> impl Strategy<Value = Option<EvidenceStatus>> {
    prop_oneof![
        Just(None),
        Just(Some(EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_FULL_COMMIT.into(),
            archive: None
        })),
        Just(Some(EvidenceStatus::ObservedWorkingTree {
            repo: "repo".into(),
            tree: blake3_wire_digest(b"tree")
        })),
        Just(Some(EvidenceStatus::ReportedInCompanion {
            doc: PathDigest {
                path: MOR_CASE_PATH.into(),
                digest: blake3_wire_digest(b"doc")
            }
        })),
        Just(Some(EvidenceStatus::NotReproducedHere { why: "?".into() })),
    ]
}

proptest! {
    /// The premises pass only if each has one status and no FACT rests on a working tree or on nothing.
    #[test]
    fn premises_pass_only_with_one_supporting_status_each(
        rows in prop::collection::vec((0u8..12, any::<bool>(), any_status()), 0..8)
    ) {
        let premises: Vec<PremiseEntry> = rows
            .iter()
            .map(|(id, fact, status)| {
                let label = if *fact { PremiseLabel::Fact } else { PremiseLabel::Target };
                premise(&format!("p{id}"), label, status.clone())
            })
            .collect();
        let ids: BTreeSet<u8> = rows.iter().map(|(id, ..)| *id).collect();
        let sound = !rows.is_empty()
            && ids.len() == rows.len()
            && rows.iter().all(|(_, fact, status)| match status {
                None => false,
                Some(EvidenceStatus::ObservedWorkingTree { .. } | EvidenceStatus::NotReproducedHere { .. }) => !fact,
                Some(_) => true,
            });
        prop_assert_eq!(validate_premises_and_sources(&premises, &[]).is_ok(), sound);
    }

    /// Whatever a remote or an archive holds, a pin resolves to its recorded commit or not at all.
    #[test]
    fn a_pin_never_resolves_to_another_commit(
        recorded in "[0-9a-f]{40}",
        observed in prop_oneof!["[0-9a-f]{40}", Just("HEAD".to_owned())],
        same in any::<bool>(),
        by_remote in any::<bool>(),
    ) {
        let identity = if same { recorded.clone() } else { observed };
        let digest = blake3_wire_digest(b"archive");
        let pin = ReproduciblePin {
            pin_id: "repo".into(),
            commit_or_version: recorded.clone(),
            remote_locator: Some("https://example.org/repo.git".into()),
            archive_bundle: Some(PathDigest { path: "repo.pack".into(), digest: digest.clone() }),
            evidence_status: EvidenceStatus::NotReproducedHere { why: "new".into() },
            reference_only: false,
        };
        let mut ctx = CleanHostContext::default();
        if by_remote {
            let key = ("repo".to_owned(), "https://example.org/repo.git".to_owned());
            ctx.remotes.insert(key, identity.clone());
        } else {
            let measured = MeasuredArchive { digest, identity: identity.clone() };
            ctx.archives.insert("repo.pack".into(), measured);
        }
        match resolve_pin(&pin, &ctx) {
            Ok(source) => prop_assert!(source.resolved_id() == recorded && identity == recorded),
            Err(e) => {
                let substituted = matches!(e, PlanEvidenceError::SubstitutedHead { .. });
                prop_assert!(substituted && identity != recorded);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// One changed byte in an archive, the lock file or a generated input is refused, and the manifest measured on the
    /// changed tree is another one.
    #[test]
    fn one_changed_byte_is_refused(at in any::<prop::sample::Index>(), flip in 1u8..) {
        let changed = |bytes: &[u8]| {
            let mut bytes = bytes.to_vec();
            let at = at.index(bytes.len());
            bytes[at] ^= flip;
            bytes
        };
        let tmp = small_tree();
        let (bundle, mut ctx) = small_bundle(tmp.path());
        for path in ["Cargo.lock", GENERATED] {
            let bytes = fs::read(tmp.path().join(path)).expect("read");
            write(tmp.path(), path, changed(&bytes));
            let build = &bundle.builds[0];
            let refused = build.verify_tree(tmp.path());
            let named = matches!(&refused, Err(PlanEvidenceError::FileDigestMismatch { path: p, .. }) if p == path);
            prop_assert!(named, "{:?}", refused);
            prop_assert_ne!(manifest_of(tmp.path()).digest().expect("digest"), build.manifest_digest.clone());
            write(tmp.path(), path, bytes);
        }
        prop_assert_eq!(bundle.builds[0].verify_tree(tmp.path()), Ok(()));
        let archive = ctx.archives.get_mut(FA_ARCHIVE).expect("archive");
        archive.digest = blake3_wire_digest(&changed(b"the FA archive"));
        let refused = resolve_pin(pin(&bundle, "franken_accounting@455fd0fd"), &ctx);
        let named = matches!(refused, Err(PlanEvidenceError::ArchiveDigestMismatch { .. }));
        prop_assert!(named);
    }
}
