//! `BD-057` (`GATE-VERIFY-04`, `ADR-VERIFY-07`, `INV-VERIFY-8`) unit, known-answer,
//! clean-host reproduction, mutated-control, single-owner, and property tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_verify::gates::bundle::{FixtureProvenance, PathDigest, PinnedInput, VERIFY_BUDGET};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::plan_evidence::{
    CleanBuildManifestRef, CleanHostContext, ClosureId, EvidenceStatus, FA_PIN_FULL_COMMIT,
    FRANKENSIM_PIN_FULL_COMMIT, GATE_VERIFY_04_M0_CUT, M0_REPRODUCED_BATTERIES,
    PinResolutionSource, PlanEvidenceBundle, PlanEvidenceError, PremiseEntry, PremiseLabel,
    PremiseRef, REQUIRED_M0_COVERED_IDS, ReproduciblePin, SourceReceiptRef,
    assemble_m0_plan_evidence_bundle, decode_stack_lock_toml, gate_verify_04_m0_roster_digest,
    materialize_missing_source_premise, reproduce_plan_evidence_bundle_clean_host,
    rerun_gate_verify_04_m0_v1, resolve_pin, validate_premises_and_sources,
    verify_three_mutated_controls,
};
use proptest::prelude::*;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

#[test]
fn plan_evidence_bundle_canonical_round_trip_and_repo_reproduction() {
    let root = repo_root();
    let (bundle, ctx) =
        assemble_m0_plan_evidence_bundle(Some(&root), "clean-host-ts1-m0").expect("assemble");

    // Canonical JCS round-trip for PlanEvidenceBundle, ReproduciblePin, EvidenceStatus.
    let jcs = bundle
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .expect("canonical JCS");
    let decoded = PlanEvidenceBundle::decode_strict(&jcs, VERIFY_BUDGET).expect("decode strict");
    assert_eq!(decoded, bundle);

    // Every ADR-VERIFY-07 section is populated from the real repository.
    assert!(bundle.research_scripts.len() >= 10);
    assert!(bundle.registries.len() >= 10);
    assert_eq!(bundle.known_answers.len(), 16);

    // Full clean-host reproduction of all 15 BD-021 M0 batteries + BD-016 GATE-FA-01.
    let report =
        reproduce_plan_evidence_bundle_clean_host(&bundle, &ctx).expect("clean-host repro");
    assert!(report.clean_host_absence_checked);
    assert_eq!(
        report.reproduced_batteries.len(),
        M0_REPRODUCED_BATTERIES.len()
    );
    assert!(report.reproduced_batteries.iter().all(|b| b.matched_expected));
    assert!(report.covered_ids_count >= REQUIRED_M0_COVERED_IDS.len());

    // FA and FrankenSim resolve from bundled archives under OPEN-PROG-3 default.
    assert!(matches!(
        report.resolved_pins.get("franken_accounting"),
        Some(PinResolutionSource::BundledArchive { resolved_commit_or_version, .. })
            if resolved_commit_or_version == FA_PIN_FULL_COMMIT
    ));
    assert!(matches!(
        report.resolved_pins.get("FrankenSim"),
        Some(PinResolutionSource::BundledArchive { resolved_commit_or_version, .. })
            if resolved_commit_or_version == FRANKENSIM_PIN_FULL_COMMIT
    ));

    // All 3 §41.2 mutated controls must fail.
    let controls = verify_three_mutated_controls(&bundle, &ctx).expect("3/3 controls fail");
    assert!(controls.mc1_substituted_head_failed);
    assert!(controls.mc2_missing_archive_failed);
    assert!(controls.mc3_altered_compile_input_failed);

    // Non-clean host fails immediately.
    let mut dirty_ctx = ctx.clone();
    dirty_ctx.working_repo_absent = false;
    assert!(matches!(
        reproduce_plan_evidence_bundle_clean_host(&bundle, &dirty_ctx),
        Err(PlanEvidenceError::HostNotClean(_))
    ));
}

#[test]
fn pin_resolution_order_archive_mismatch_and_never_head() {
    let commit = "0123456789abcdef0123456789abcdef01234567".to_string();
    let other_commit = "fedcba9876543210fedcba9876543210fedcba98".to_string();
    let archive_bytes = b"real-archive-bytes".to_vec();
    let archive_digest = blake3_wire_digest(&archive_bytes);

    let pin_both = ReproduciblePin {
        pin_id: "sample_pin".into(),
        commit_or_version: commit.clone(),
        remote_locator: Some("https://example.invalid/repo.git".into()),
        archive_bundle: Some(PathDigest {
            path: "archives/sample.bundle".into(),
            digest: archive_digest.clone(),
        }),
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: commit.clone(),
            archive: Some(archive_digest.clone()),
        },
        reference_only: false,
    };

    // 1. Verified remote wins over archive when available and matching.
    let mut ctx = CleanHostContext {
        host_id: "h1".into(),
        working_repo_absent: true,
        sibling_repos_absent: true,
        no_working_repo_network_route: true,
        verified_remote_commits: BTreeMap::from([(
            ("sample_pin".into(), "https://example.invalid/repo.git".into()),
            commit.clone(),
        )]),
        archive_blobs: BTreeMap::from([("archives/sample.bundle".into(), archive_bytes.clone())]),
        archive_commit_ids: BTreeMap::from([("archives/sample.bundle".into(), commit.clone())]),
        build_files: BTreeMap::new(),
    };
    let res1 = resolve_pin(&pin_both, &ctx).expect("verified remote resolves first");
    assert!(matches!(res1, PinResolutionSource::VerifiedRemote { .. }));

    // 2. When remote is unavailable, falls back to bundled archive digest.
    ctx.verified_remote_commits.clear();
    let res2 = resolve_pin(&pin_both, &ctx).expect("archive resolves second");
    assert!(matches!(res2, PinResolutionSource::BundledArchive { .. }));

    // 3. Archive digest mismatch is refused.
    let mut bad_archive_ctx = ctx.clone();
    bad_archive_ctx
        .archive_blobs
        .insert("archives/sample.bundle".into(), b"tampered-bytes".to_vec());
    assert!(matches!(
        resolve_pin(&pin_both, &bad_archive_ctx),
        Err(PlanEvidenceError::ArchiveDigestMismatch { .. })
    ));

    // 4. Remote returning a different commit (HEAD substitution) is refused.
    let mut bad_remote_ctx = ctx.clone();
    bad_remote_ctx.verified_remote_commits.insert(
        ("sample_pin".into(), "https://example.invalid/repo.git".into()),
        other_commit,
    );
    assert!(matches!(
        resolve_pin(&pin_both, &bad_remote_ctx),
        Err(PlanEvidenceError::SubstitutedHead { .. })
    ));

    // 5. Pin literal `HEAD` is refused.
    let mut head_pin = pin_both;
    head_pin.commit_or_version = "HEAD".into();
    assert!(matches!(
        resolve_pin(&head_pin, &ctx),
        Err(PlanEvidenceError::SubstitutedHead { .. })
    ));
}

#[test]
fn premise_validation_inv_verify_8_and_missing_source_handling() {
    let valid_fact = PremiseEntry {
        premise: PremiseRef {
            premise_id: "P1".into(),
            label: PremiseLabel::Fact,
            anchor: "§39.1".into(),
            source_id: None,
            summary: "verified at pin".into(),
        },
        status: Some(EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_FULL_COMMIT.into(),
            archive: None,
        }),
    };

    // Untagged premise fails.
    let untagged = PremiseEntry {
        premise: PremiseRef {
            premise_id: "P2".into(),
            label: PremiseLabel::Design,
            anchor: "§40.5".into(),
            source_id: None,
            summary: "missing status".into(),
        },
        status: None,
    };
    assert!(matches!(
        validate_premises_and_sources(&[valid_fact.clone(), untagged], &[]),
        Err(PlanEvidenceError::UntaggedPremise(_))
    ));

    // FACT with ObservedWorkingTree fails INV-VERIFY-8.
    let fact_wt = PremiseEntry {
        premise: PremiseRef {
            premise_id: "P3".into(),
            label: PremiseLabel::Fact,
            anchor: "§39.1".into(),
            source_id: None,
            summary: "working tree fact".into(),
        },
        status: Some(EvidenceStatus::ObservedWorkingTree {
            repo: "franken_accounting".into(),
            tree: blake3_wire_digest(b"wt"),
        }),
    };
    assert!(matches!(
        validate_premises_and_sources(&[fact_wt], &[]),
        Err(PlanEvidenceError::FactUnsupportedEvidenceStatus { .. })
    ));

    // FACT with NotReproducedHere fails INV-VERIFY-8.
    let fact_nr = PremiseEntry {
        premise: PremiseRef {
            premise_id: "P4".into(),
            label: PremiseLabel::Fact,
            anchor: "§39.1".into(),
            source_id: None,
            summary: "not reproduced fact".into(),
        },
        status: Some(EvidenceStatus::NotReproducedHere {
            why: "missing archive".into(),
        }),
    };
    assert!(matches!(
        validate_premises_and_sources(&[fact_nr], &[]),
        Err(PlanEvidenceError::FactUnsupportedEvidenceStatus { .. })
    ));

    // Missing source without an explicit unresolved premise fails; materializing it passes.
    let missing_src = SourceReceiptRef {
        source_id: "SRC-ABSENT-01".into(),
        locator: "mirror://absent/source".into(),
        licence_tier: "T1PublicDomain".into(),
        receipt_digest: None,
        present: false,
    };
    assert!(matches!(
        validate_premises_and_sources(std::slice::from_ref(&valid_fact), std::slice::from_ref(&missing_src)),
        Err(PlanEvidenceError::UnrecordedMissingSource(_))
    ));
    let unresolved_premise = materialize_missing_source_premise(&missing_src);
    let missing_list =
        validate_premises_and_sources(&[valid_fact, unresolved_premise], &[missing_src])
            .expect("explicit unresolved premise satisfies missing source");
    assert_eq!(missing_list, vec!["SRC-ABSENT-01".to_string()]);
}

#[test]
fn single_evidence_status_owner_and_builtin_gate_verify_04_rerun() {
    let root = repo_root();

    // Verify only ONE `pub enum EvidenceStatus` exists in `crates/fquarry-verify/src/`.
    let mut definitions = Vec::new();
    let mut stack = vec![root.join("crates/fquarry-verify/src")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).expect("read dir").flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().and_then(|s| s.to_str()) == Some("rs") {
                let text = fs::read_to_string(&p).expect("read rs");
                if text.contains("pub enum EvidenceStatus") {
                    definitions.push(p);
                }
            }
        }
    }
    assert_eq!(
        definitions.len(),
        1,
        "expected exactly one public EvidenceStatus definition in fquarry-verify, found {definitions:?}"
    );
    assert!(definitions[0].ends_with("crates/fquarry-verify/src/plan_evidence.rs"));

    // Confirm real `franken-stack.lock` uses ONLY the four §40.5 EvidenceStatus variants.
    let lock_text = fs::read_to_string(root.join("franken-stack.lock")).expect("read lock");
    let doc = decode_stack_lock_toml(&lock_text).expect("decode franken-stack.lock");
    assert!(!doc.records.is_empty());

    // Confirm BuiltinGateVerify04M0V1 runs cleanly offline with zero working-repo access.
    let out1 = rerun_gate_verify_04_m0_v1(
        &[PinnedInput {
            name: "gate_verify_04_roster".into(),
            digest: gate_verify_04_m0_roster_digest(),
            provenance: FixtureProvenance::SealedGenerated,
        }],
        &[
            "--mode".into(),
            "gate-verify-04-m0-v1".into(),
            "--cut".into(),
            GATE_VERIFY_04_M0_CUT.into(),
        ],
    )
    .expect("builtin GATE-VERIFY-04 rerun");
    let out2 = rerun_gate_verify_04_m0_v1(
        &[PinnedInput {
            name: "gate_verify_04_roster".into(),
            digest: gate_verify_04_m0_roster_digest(),
            provenance: FixtureProvenance::SealedGenerated,
        }],
        &[
            "--mode".into(),
            "gate-verify-04-m0-v1".into(),
            "--cut".into(),
            GATE_VERIFY_04_M0_CUT.into(),
        ],
    )
    .expect("second deterministic rerun");
    assert_eq!(out1, out2);
    assert_eq!(out1.len(), 3);
}

fn arb_premise_label() -> impl Strategy<Value = PremiseLabel> {
    prop_oneof![
        Just(PremiseLabel::Fact),
        Just(PremiseLabel::Design),
        Just(PremiseLabel::Hypothesis),
        Just(PremiseLabel::Target),
        Just(PremiseLabel::Open),
    ]
}

fn arb_opt_status() -> impl Strategy<Value = Option<EvidenceStatus>> {
    prop_oneof![
        Just(None),
        Just(Some(EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_FULL_COMMIT.into(),
            archive: None,
        })),
        Just(Some(EvidenceStatus::ObservedWorkingTree {
            repo: "r".into(),
            tree: blake3_wire_digest(b"wt"),
        })),
        Just(Some(EvidenceStatus::ReportedInCompanion {
            doc: PathDigest {
                path: "MOR_CASE.md".into(),
                digest: blake3_wire_digest(b"mor"),
            },
        })),
        Just(Some(EvidenceStatus::NotReproducedHere {
            why: "absent".into(),
        })),
    ]
}

proptest! {
    /// Property (a): for any generated premise set and status assignment, validation passes IFF
    /// every premise has a status and NO `FACT` premise carries `ObservedWorkingTree` or
    /// `NotReproducedHere` (`INV-VERIFY-8`).
    #[test]
    fn prop_premises_pass_iff_all_tagged_and_no_fact_unsupported(
        items in prop::collection::vec((arb_premise_label(), arb_opt_status()), 1..12)
    ) {
        let entries: Vec<PremiseEntry> = items
            .iter()
            .enumerate()
            .map(|(idx, (label, status))| PremiseEntry {
                premise: PremiseRef {
                    premise_id: format!("P-{idx}"),
                    label: *label,
                    anchor: format!("§40.{idx}"),
                    source_id: None,
                    summary: format!("premise {idx}"),
                },
                status: status.clone(),
            })
            .collect();

        let should_pass = entries.iter().all(|e| match &e.status {
            None => false,
            Some(st) => e.premise.label != PremiseLabel::Fact || st.supports_fact(),
        });

        let res = validate_premises_and_sources(&entries, &[]);
        prop_assert_eq!(res.is_ok(), should_pass);
    }

    /// Property (b): for any generated 40-hex pin and offered remote/archive commit, resolution
    /// NEVER returns a commit other than the recorded full ID.
    #[test]
    fn prop_pin_resolution_never_returns_non_recorded_commit(
        recorded_bytes in prop::array::uniform20(any::<u8>()),
        offered_bytes in prop::array::uniform20(any::<u8>()),
        use_remote in any::<bool>(),
    ) {
        let hex = |b: &[u8; 20]| -> String {
            let mut s = String::with_capacity(40);
            for byte in b {
                s.push_str(&format!("{byte:02x}"));
            }
            s
        };
        let recorded = hex(&recorded_bytes);
        let offered = hex(&offered_bytes);
        let archive_bytes = format!("bundle:{offered}").into_bytes();
        let archive_digest = blake3_wire_digest(&archive_bytes);

        let pin = ReproduciblePin {
            pin_id: "gen_pin".into(),
            commit_or_version: recorded.clone(),
            remote_locator: use_remote.then(|| "https://example.invalid/r.git".into()),
            archive_bundle: (!use_remote).then(|| PathDigest {
                path: "archives/gen.bundle".into(),
                digest: archive_digest.clone(),
            }),
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: recorded.clone(),
                archive: (!use_remote).then_some(archive_digest),
            },
            reference_only: false,
        };
        let mut ctx = CleanHostContext {
            host_id: "h-prop".into(),
            working_repo_absent: true,
            sibling_repos_absent: true,
            no_working_repo_network_route: true,
            verified_remote_commits: BTreeMap::new(),
            archive_blobs: BTreeMap::new(),
            archive_commit_ids: BTreeMap::new(),
            build_files: BTreeMap::new(),
        };
        if use_remote {
            ctx.verified_remote_commits.insert(
                ("gen_pin".into(), "https://example.invalid/r.git".into()),
                offered.clone(),
            );
        } else {
            ctx.archive_blobs.insert("archives/gen.bundle".into(), archive_bytes);
            ctx.archive_commit_ids.insert("archives/gen.bundle".into(), offered.clone());
        }

        match resolve_pin(&pin, &ctx) {
            Ok(src) => {
                prop_assert_eq!(src.resolved_id(), recorded.as_str());
                prop_assert_eq!(recorded, offered);
            }
            Err(_) => {
                prop_assert_ne!(recorded, offered);
            }
        }
    }

    /// Property (c): for any single-byte change to an archive, a Cargo.lock, or a generated
    /// compile input, the rebuilt digest differs from the bundled digest and verification fails.
    #[test]
    fn prop_single_byte_change_to_archive_lock_or_compile_input_changes_digest(
        lock_bytes in prop::collection::vec(any::<u8>(), 1..128),
        compile_bytes in prop::collection::vec(any::<u8>(), 1..128),
        archive_bytes in prop::collection::vec(any::<u8>(), 1..128),
        target_which in 0u8..3,
        pos_seed in any::<usize>(),
        xor_mask in 1u8..=255u8,
    ) {
        let mut build = CleanBuildManifestRef {
            closure: ClosureId::Main,
            target_triple: "x86_64-unknown-linux-gnu".into(),
            toolchain: "stable".into(),
            cargo_lock: PathDigest {
                path: "Cargo.lock".into(),
                digest: blake3_wire_digest(&lock_bytes),
            },
            feature_union: vec!["process".into(), "slim-runtime-profile".into()],
            compile_inputs: vec![PathDigest {
                path: "crates/fquarry-core/src/refusal/generated.rs".into(),
                digest: blake3_wire_digest(&compile_bytes),
            }],
            manifest_digest: blake3_wire_digest(b"pending"),
        };
        build.manifest_digest = build.compute_manifest_digest().expect("digest");

        match target_which {
            0 => {
                // Mutate 1 byte of Cargo.lock.
                let mut mutated = lock_bytes.clone();
                let idx = pos_seed % mutated.len();
                mutated[idx] ^= xor_mask;
                let files = BTreeMap::from([
                    ("Cargo.lock".into(), mutated),
                    ("crates/fquarry-core/src/refusal/generated.rs".into(), compile_bytes),
                ]);
                prop_assert!(build.verify_against_files(&files).is_err());
            }
            1 => {
                // Mutate 1 byte of generated compile input.
                let mut mutated = compile_bytes.clone();
                let idx = pos_seed % mutated.len();
                mutated[idx] ^= xor_mask;
                let files = BTreeMap::from([
                    ("Cargo.lock".into(), lock_bytes),
                    ("crates/fquarry-core/src/refusal/generated.rs".into(), mutated),
                ]);
                prop_assert!(build.verify_against_files(&files).is_err());
            }
            _ => {
                // Mutate 1 byte of archive blob.
                let mut mutated = archive_bytes.clone();
                let idx = pos_seed % mutated.len();
                mutated[idx] ^= xor_mask;
                let commit = FA_PIN_FULL_COMMIT.to_string();
                let archive_digest = blake3_wire_digest(&archive_bytes);
                let pin = ReproduciblePin {
                    pin_id: "franken_accounting".into(),
                    commit_or_version: commit.clone(),
                    remote_locator: None,
                    archive_bundle: Some(PathDigest {
                        path: "archives/fa.bundle".into(),
                        digest: archive_digest.clone(),
                    }),
                    evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                        pin: commit.clone(),
                        archive: Some(archive_digest),
                    },
                    reference_only: false,
                };
                let ctx = CleanHostContext {
                    host_id: "h-prop".into(),
                    working_repo_absent: true,
                    sibling_repos_absent: true,
                    no_working_repo_network_route: true,
                    verified_remote_commits: BTreeMap::new(),
                    archive_blobs: BTreeMap::from([("archives/fa.bundle".into(), mutated)]),
                    archive_commit_ids: BTreeMap::from([("archives/fa.bundle".into(), commit)]),
                    build_files: BTreeMap::new(),
                };
                prop_assert!(resolve_pin(&pin, &ctx).is_err());
            }
        }
    }
}
