//! Unit and property tests of the pinned-build rules (`BD-015`, `GATE-VERIFY-03`, `ADR-VERIFY-03`).
//!
//! The builds here are made up. `crates/xtask/examples/pinned_builds_case.rs` applies the same rules to the two real
//! programs, and `tests/e2e/bd-015.sh` runs it.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::{PathDigest, VERIFY_BUDGET};
use fquarry_verify::gates::verdict::Ineligibility;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::oracles::pin_build::{
    BuildDifference, ConformanceEligibility, FA_PIN_COMMIT, FQUARRY_REF_507, FQUARRY_REF_530,
    FRANKENSIM_PIN_COMMIT, MeasuredProgram, PINNED_BUILD_SCHEMA_V1, PinResolutionContext,
    PinResolutionSource, PinnedBuildRecord, RegisteredBuild, compilers_in,
    evaluate_conformance_eligibility, require_fa_event, resolve_source_pin,
    verify_m0_stack_use_record,
};
use fquarry_verify::plan_evidence::{
    ClosureId, DispositionRef, EvidenceStatus, FallbackRowClass, Posture, SourcePin,
    StackLockDecodeError, StackUseRecord, TargetGraphSummary, decode_stack_lock_toml,
    is_valid_full_commit_hex, record_reopens_on_drift,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use proptest::prelude::*;

const COMPILER: &str = "1.100.0-nightly (908501772 2026-08-30)";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn dig(tag: &str) -> WireDigest {
    blake3_wire_digest(tag.as_bytes())
}

fn fa_pin() -> SourcePin {
    SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: FA_PIN_COMMIT.into(),
        archive_bundle: Some(dig("fa-archive")),
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: Some(dig("fa-archive")),
        },
    }
}

fn record() -> PinnedBuildRecord {
    PinnedBuildRecord {
        schema: PINNED_BUILD_SCHEMA_V1.into(),
        component: "fa".into(),
        commit: FA_PIN_COMMIT.into(),
        source: "https://example.org/franken_accounting.git".into(),
        resolution_only_siblings: Vec::new(),
        toolchain: "nightly-2026-08-31".into(),
        rustc: vec![
            format!("rustc {COMPILER}"),
            "host: x86_64-unknown-linux-gnu".into(),
        ],
        target_triple: "x86_64-unknown-linux-gnu".into(),
        profile: "dev, debug=0".into(),
        package: "fa-cli".into(),
        features: vec!["a/default".into(), "b/std".into()],
        packages: 2,
        packages_fetched: 1,
        cargo_lock_sha256: dig("lock"),
        locked: true,
        program_sha256: dig("program"),
        program_bytes: 7,
        runner_host: "a-worker".into(),
    }
}

fn registered() -> RegisteredBuild {
    RegisteredBuild {
        component: "fa".into(),
        commit: FA_PIN_COMMIT.into(),
        toolchain: "nightly-2026-08-31".into(),
        compiler: COMPILER.into(),
        target_triple: "x86_64-unknown-linux-gnu".into(),
        // BLAKE3 of `["a/default","b/std"]`.
        feature_union: blake3_wire_digest(br#"["a/default","b/std"]"#),
    }
}

fn program() -> MeasuredProgram {
    MeasuredProgram {
        sha256: dig("program"),
        compilers: vec![COMPILER.into()],
    }
}

fn is_unpinned(outcome: &ConformanceEligibility) -> bool {
    matches!(
        outcome,
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    )
}

#[test]
fn evidence_status_four_variants_round_trip_and_lock_decoder_refuses_fifth_variant() {
    let variants = vec![
        fa_pin().evidence_status,
        EvidenceStatus::ObservedWorkingTree {
            repo: "franken_accounting".into(),
            tree: dig("dirty-tree"),
        },
        EvidenceStatus::ReportedInCompanion {
            doc: PathDigest {
                path: "MOR_CASE.md".into(),
                digest: dig("mor-case"),
            },
        },
        EvidenceStatus::NotReproducedHere {
            why: "OPEN-PROG-3 pending archive".into(),
        },
    ];
    for v in &variants {
        let jcs = to_jcs_bytes(v, VERIFY_BUDGET).expect("canonical JCS");
        let (back, _): (EvidenceStatus, _) = from_strict_json(&jcs, VERIFY_BUDGET).expect("decode");
        assert_eq!(&back, v);
    }
    assert!(variants[0].supports_fact());
    assert!(!variants[1].supports_fact());
    assert!(variants[2].supports_fact());
    assert!(!variants[3].supports_fact());

    // The real lock, which BD-001.02 wrote.
    let lock_text = fs::read_to_string(repo_root().join("franken-stack.lock")).unwrap();
    let doc = decode_stack_lock_toml(&lock_text).expect("real franken-stack.lock must decode");
    assert!(doc.records.len() >= 10);
    for rec in &doc.records {
        verify_m0_stack_use_record(rec).expect("valid M0 StackUseRecord");
        assert!(rec.plan_evidence_bundle.is_none());
        let jcs = to_jcs_bytes(rec, VERIFY_BUDGET).expect("canonical JCS");
        let (back, _): (StackUseRecord, _) = from_strict_json(&jcs, VERIFY_BUDGET).expect("decode");
        assert_eq!(&back, rec);

        // A row whose pin only the current HEAD, a branch or a short id could resolve.
        for floating in ["HEAD", "origin/main", "455fd0fd"] {
            let mut unpinned = rec.clone();
            unpinned.pin.commit_or_version = floating.into();
            let refusal = verify_m0_stack_use_record(&unpinned).unwrap_err();
            assert_eq!(refusal.code, FQUARRY_REF_530);
        }
    }
    let mut bundled = doc.records[0].clone();
    bundled.plan_evidence_bundle = Some(dig("bundle"));
    let refusal = verify_m0_stack_use_record(&bundled).unwrap_err();
    assert_eq!(refusal.code, FQUARRY_REF_530);

    let mutated_lock = lock_text.replace(
        "[records.pin.evidence_status.NotReproducedHere]",
        "[records.pin.evidence_status.UnregisteredFifthVariant]",
    );
    let err = decode_stack_lock_toml(&mutated_lock).unwrap_err();
    assert_eq!(
        err,
        StackLockDecodeError::UnknownEvidenceStatusVariant("UnregisteredFifthVariant".into())
    );
}

#[test]
fn a_pin_resolves_to_its_commit_in_a_sibling_a_remote_or_the_archive_and_never_to_head() {
    for bad in [
        "455fd0fd",
        "HEAD",
        "origin/main",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
        "=1.2.3",
    ] {
        assert!(!is_valid_full_commit_hex(bad));
        let bad_pin = SourcePin {
            commit_or_version: bad.into(),
            evidence_status: EvidenceStatus::NotReproducedHere { why: "bad".into() },
            ..fa_pin()
        };
        let err = resolve_source_pin(&bad_pin, &PinResolutionContext::default()).unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_530, 8));
    }

    let commit = FA_PIN_COMMIT.to_owned();
    let mut context = PinResolutionContext::default();
    let missing = resolve_source_pin(&fa_pin(), &context).unwrap_err();
    assert_eq!(
        (missing.code.as_str(), missing.exit_code),
        (FQUARRY_REF_530, 8)
    );
    let unarchived = SourcePin {
        archive_bundle: None,
        ..fa_pin()
    };
    assert!(resolve_source_pin(&unarchived, &context).is_err());

    // An archive counts only with the bytes that the pin names.
    let folder = tempfile::tempdir().unwrap();
    let archive = folder.path().join("fa.pack");
    fs::write(&archive, "other bytes").unwrap();
    context
        .register_archive_file(dig("fa-archive"), &archive)
        .unwrap();
    assert!(resolve_source_pin(&fa_pin(), &context).is_err());
    fs::write(&archive, "fa-archive").unwrap();
    context
        .register_archive_file(dig("fa-archive"), &archive)
        .unwrap();
    assert_eq!(
        resolve_source_pin(&fa_pin(), &context).unwrap(),
        PinResolutionSource::BundledArchive {
            commit: commit.clone(),
            archive_digest: dig("fa-archive")
        }
    );

    context
        .verified_remote_commits
        .insert(commit.clone(), "https://example.org/fa.git".into());
    assert_eq!(
        resolve_source_pin(&fa_pin(), &context).unwrap(),
        PinResolutionSource::VerifiedRemote {
            locator: "https://example.org/fa.git".into(),
            commit: commit.clone()
        }
    );
    assert!(!context.probe_local_sibling_commit(folder.path(), &commit));
    context
        .verified_local_commits
        .insert(commit.clone(), "/siblings/franken_accounting".into());
    assert_eq!(
        resolve_source_pin(&fa_pin(), &context).unwrap(),
        PinResolutionSource::LocalSiblingCommit { commit }
    );
}

#[test]
fn a_build_that_differs_from_its_registration_is_refused_or_unpinned() {
    let judge = |record: &PinnedBuildRecord, program: &MeasuredProgram| {
        evaluate_conformance_eligibility(&registered(), record, &record.source_pin(), program)
    };
    assert_eq!(
        judge(&record(), &program()),
        ConformanceEligibility::Eligible {
            component: "fa".into(),
            commit: FA_PIN_COMMIT.into(),
            program_sha256: dig("program"),
        }
    );

    type Change = fn(&mut PinnedBuildRecord, &mut MeasuredProgram);
    let changes: [(BuildDifference, Change); 7] = [
        (BuildDifference::Toolchain, |r, _| {
            r.toolchain = "stable".into();
        }),
        (BuildDifference::Toolchain, |r, _| {
            r.rustc[0] = "rustc 1.0.0".into();
        }),
        (BuildDifference::Toolchain, |r, _| r.rustc.clear()),
        (BuildDifference::Target, |r, _| {
            r.target_triple = "aarch64-apple-darwin".into();
        }),
        (BuildDifference::FeatureUnion, |r, _| {
            r.features.push("c/extra".into());
        }),
        (BuildDifference::RuntimeWitness, |_, p| p.compilers.clear()),
        (BuildDifference::RuntimeWitness, |_, p| {
            p.compilers.push("1.0.0 (abc 2015-05-15)".into());
        }),
    ];
    for (differs, change) in changes {
        let (mut record, mut program) = (record(), program());
        change(&mut record, &mut program);
        match judge(&record, &program) {
            ConformanceEligibility::Refused {
                differs: seen,
                refusal,
            } => {
                assert_eq!(seen, differs);
                assert_eq!(
                    (refusal.code.as_str(), refusal.exit_code),
                    (FQUARRY_REF_530, 8)
                );
            }
            other => panic!("{differs:?} gave {other:?}"),
        }
    }

    let mut other_commit = record();
    other_commit.commit = FRANKENSIM_PIN_COMMIT.into();
    assert!(is_unpinned(&judge(&other_commit, &program())));
    let mut other_component = record();
    other_component.component = "frankensim".into();
    assert!(is_unpinned(&judge(&other_component, &program())));
}

#[test]
fn a_build_record_decodes_strictly() {
    let bytes = serde_json::to_vec(&record()).unwrap();
    assert_eq!(PinnedBuildRecord::decode(&bytes).unwrap(), record());

    let mut unknown = serde_json::to_value(record()).unwrap();
    unknown["eligible"] = true.into();
    let mut other_schema = serde_json::to_value(record()).unwrap();
    other_schema["schema"] = "fquarry.pinned_build.v2".into();
    let mut no_host = serde_json::to_value(record()).unwrap();
    no_host["runner_host"] = " ".into();
    for bad in [unknown, other_schema, no_host] {
        let refusal = PinnedBuildRecord::decode(bad.to_string().as_bytes()).unwrap_err();
        assert_eq!(refusal.code, FQUARRY_REF_530);
    }
}

#[test]
fn a_program_names_each_compiler_that_wrote_a_part_of_it() {
    let mut bytes = b"\x7fELF rustc version unknown\0 rustc version 1.2 without an end".to_vec();
    assert!(compilers_in(&bytes).is_empty());
    for version in [COMPILER, "1.99.0 (abc 2026-07-05)", COMPILER] {
        bytes.extend_from_slice(b"\0rustc version ");
        bytes.extend_from_slice(version.as_bytes());
        bytes.push(0);
    }
    assert_eq!(
        compilers_in(&bytes),
        [COMPILER.to_owned(), "1.99.0 (abc 2026-07-05)".into()]
    );
}

#[test]
fn an_fa_call_without_its_event_has_no_receipt() {
    let event = br#"{"v":1,"event":"version","data":{"version":"0.0.1"}}"#;
    let line = [event.as_slice(), b"\n"].concat();
    assert_eq!(require_fa_event(&line).unwrap()["event"], "version");
    let twice = [line.as_slice(), &line].concat();
    for bad in [
        b"".as_slice(),
        b"fa 0.0.1\n",
        &twice,
        br#"{"v":2,"event":"version","data":{}}"#,
        br#"{"v":1,"data":{}}"#,
    ] {
        let refusal = require_fa_event(bad).unwrap_err();
        assert_eq!(
            (refusal.code.as_str(), refusal.exit_code),
            (FQUARRY_REF_507, 8)
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): a program of a registered build counts if and only if its digest is the recorded one.
    #[test]
    fn prop_conformance_eligible_iff_program_digests_equal(
        recorded in any::<[u8; 32]>(),
        other in any::<[u8; 32]>(),
        force_equal in any::<bool>(),
    ) {
        let measured = if force_equal { recorded } else { other };
        let record = PinnedBuildRecord { program_sha256: blake3_wire_digest(&recorded), ..record() };
        let program = MeasuredProgram { sha256: blake3_wire_digest(&measured), ..program() };
        let outcome =
            evaluate_conformance_eligibility(&registered(), &record, &record.source_pin(), &program);
        let eligible = matches!(outcome, ConformanceEligibility::Eligible { .. });
        prop_assert_eq!(eligible, recorded == measured);
        prop_assert_eq!(is_unpinned(&outcome), recorded != measured);
    }

    /// Property (b): any change to source, graph, feature, build, licence, protocol, or target
    /// in a StackUseRecord triggers `record_reopens_on_drift == true` (§35.4).
    #[test]
    fn prop_any_stack_use_drift_dimension_reopens_row(dim in 0u8..7u8) {
        let base = StackUseRecord {
            consumer: "fquarry-runtime::fa_bridge".into(),
            posture: Posture::Worker,
            closure: ClosureId::Main,
            pin: fa_pin(),
            plan_evidence_bundle: None,
            source_digest: dig("src-1"),
            licence_digest: dig("lic-1"),
            use_scope: "fa --json FMT-FAINTENT-1".into(),
            targets: vec![TargetGraphSummary {
                target_triple: "x86_64-unknown-linux-gnu".into(),
                toolchain: "stable".into(),
                lock_digest: dig("lock-1"),
                graph_digest: dig("graph-1"),
                feature_union: vec!["default".into()],
                build_digest: dig("build-1"),
            }],
            call_site: None,
            admission_witness: None,
            fallback: DispositionRef {
                row_class: FallbackRowClass::Optional,
                fallback: "NotBookedInFA workpapers".into(),
                kill_ref: Some("KILL-FA-BRIDGE".into()),
            },
        };
        prop_assert!(!record_reopens_on_drift(&base, &base));

        let mut drifted = base.clone();
        match dim {
            0 => drifted.source_digest = dig("src-2"),
            1 => drifted.targets[0].graph_digest = dig("graph-2"),
            2 => drifted.targets[0].feature_union.push("extra".into()),
            3 => drifted.targets[0].build_digest = dig("build-2"),
            4 => drifted.licence_digest = dig("lic-2"),
            5 => drifted.use_scope = "fa --json mutated-protocol".into(),
            _ => drifted.targets[0].target_triple = "aarch64-apple-darwin".into(),
        }
        prop_assert!(record_reopens_on_drift(&base, &drifted));
    }

    /// Property (c): a pin that is not `CheckedAtPinnedSource` never gives a run that counts, even with the right
    /// bytes, and of these only a statement in a companion document supports a FACT (ADR-VERIFY-03, INV-VERIFY-4,
    /// INV-VERIFY-8).
    #[test]
    fn prop_non_pinned_evidence_status_never_eligible(which in 0u8..3u8, seed in any::<[u8; 16]>()) {
        let tag = blake3_wire_digest(&seed);
        let evidence_status = match which {
            0 => EvidenceStatus::ObservedWorkingTree { repo: "franken_accounting".into(), tree: tag },
            1 => EvidenceStatus::ReportedInCompanion {
                doc: PathDigest { path: "MOR_CASE.md".into(), digest: tag },
            },
            _ => EvidenceStatus::NotReproducedHere { why: tag.to_string() },
        };
        prop_assert_eq!(evidence_status.supports_fact(), which == 1);
        let pin = SourcePin { evidence_status, ..record().source_pin() };
        let outcome = evaluate_conformance_eligibility(&registered(), &record(), &pin, &program());
        prop_assert!(is_unpinned(&outcome));
    }
}

#[test]
fn the_lock_decoder_rejects_unknown_and_duplicate_keys_unescaped_quotes_and_a_pin_that_disagrees() {
    let mut bad_pin = fa_pin();
    bad_pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
        pin: FRANKENSIM_PIN_COMMIT.into(),
        archive: None,
    };
    assert!(bad_pin.validate().is_err());

    let base = fs::read_to_string(repo_root().join("franken-stack.lock"))
        .expect("read franken-stack.lock");
    assert!(decode_stack_lock_toml(&base).is_ok());
    let consumer = "consumer = \"fquarry-runtime\"";
    for (from, to) in [
        ("targets = []", "targets = []\nsneaky_unknown = \"oops\""),
        (
            consumer,
            "consumer = \"fquarry-runtime\"\nconsumer = \"dup\"",
        ),
        (consumer, "consumer = \"bad\"quote\""),
    ] {
        let mutated = base.replacen(from, to, 1);
        assert_ne!(mutated, base);
        assert!(decode_stack_lock_toml(&mutated).is_err());
    }
}
