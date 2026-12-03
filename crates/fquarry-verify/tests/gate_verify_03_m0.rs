//! Unit, real `franken-stack.lock` decode, pin-resolution, UNPINNED negative, refusal-map,
//! built-in verifier rerun, and property tests for `BD-015` (`GATE-VERIFY-03`, `ADR-VERIFY-03`).

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::{FixtureProvenance, PathDigest, PinnedInput, VERIFY_BUDGET};
use fquarry_verify::gates::verdict::Ineligibility;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::oracles::pin_build::{
    ConformanceEligibility, FA_PIN_COMMIT, FQUARRY_REF_507, FQUARRY_REF_530, FQUARRY_REF_531,
    FQUARRY_REF_532, FRANKENSIM_PIN_COMMIT, GATE_VERIFY_03_M0_CUT, PinResolutionContext,
    PinResolutionSource, WorkerInvocationState, check_worker_invocation,
    evaluate_conformance_eligibility, gate_verify_03_m0_roster_digest, m0_gate_verify_03_fixtures,
    rerun_gate_verify_03_m0_v1, resolve_source_pin, verify_m0_stack_use_record,
};
use fquarry_verify::plan_evidence::{
    ClosureId, DispositionRef, EvidenceStatus, FallbackRowClass, Posture, SourcePin,
    StackLockDecodeError, StackUseRecord, TargetGraphSummary, decode_stack_lock_toml,
    is_valid_full_commit_hex, record_reopens_on_drift,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use proptest::prelude::*;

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

#[test]
fn evidence_status_four_variants_round_trip_and_lock_decoder_refuses_fifth_variant() {
    let variants = vec![
        EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: Some(dig("fa-archive")),
        },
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

    // Decode the REAL repo `franken-stack.lock` written by BD-001.02 without mutating it!
    let lock_text = fs::read_to_string(repo_root().join("franken-stack.lock")).unwrap();
    let doc = decode_stack_lock_toml(&lock_text).expect("real franken-stack.lock must decode");
    assert!(doc.records.len() >= 10);
    for rec in &doc.records {
        // Every M0 row in franken-stack.lock must have plan_evidence_bundle = None!
        verify_m0_stack_use_record(rec).expect("valid M0 StackUseRecord");
        assert!(rec.plan_evidence_bundle.is_none());
    }

    // Mutated lock row with an illegal 5th EvidenceStatus variant MUST fail decoding!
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
fn pin_resolution_order_rejects_short_head_missing_archive_and_checks_all_refusals() {
    // Reject short commit, non-hex, and HEAD refs.
    for bad in ["455fd0fd", "HEAD", "origin/main", "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"] {
        assert!(!is_valid_full_commit_hex(bad));
        let bad_pin = SourcePin {
            locator: "local://fa".into(),
            commit_or_version: bad.into(),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: bad.into(),
                archive: None,
            },
        };
        assert!(bad_pin.validate().is_err());
        let err = resolve_source_pin(&bad_pin, &PinResolutionContext::default()).unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_530, 8));
    }

    // Resolution priority: local commit -> remote -> bundled archive -> NEVER HEAD!
    let archive_dig = dig("fa-tar-zst");
    let pin = SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: FA_PIN_COMMIT.into(),
        archive_bundle: Some(archive_dig.clone()),
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: Some(archive_dig.clone()),
        },
    };

    // 1. Local sibling commit resolves first.
    let mut ctx_local = PinResolutionContext::default();
    ctx_local
        .verified_local_commits
        .insert(FA_PIN_COMMIT.into(), "/siblings/franken_accounting".into());
    ctx_local
        .available_archives
        .insert(archive_dig.clone(), archive_dig.clone());
    assert_eq!(
        resolve_source_pin(&pin, &ctx_local).unwrap(),
        PinResolutionSource::LocalSiblingCommit {
            commit: FA_PIN_COMMIT.into()
        }
    );

    // 2. Without local commit, bundled archive with matching digest resolves.
    let mut ctx_arch = PinResolutionContext::default();
    ctx_arch
        .available_archives
        .insert(archive_dig.clone(), archive_dig.clone());
    assert_eq!(
        resolve_source_pin(&pin, &ctx_arch).unwrap(),
        PinResolutionSource::BundledArchive {
            commit: FA_PIN_COMMIT.into(),
            archive_digest: archive_dig.clone()
        }
    );

    // 3. Corrupted archive digest or removed archive refuses FQUARRY-REF-530 (NEVER HEAD!).
    let mut ctx_bad_arch = PinResolutionContext::default();
    ctx_bad_arch
        .available_archives
        .insert(archive_dig, dig("tampered-archive"));
    let bad_err = resolve_source_pin(&pin, &ctx_bad_arch).unwrap_err();
    assert_eq!((bad_err.code.as_str(), bad_err.exit_code), (FQUARRY_REF_530, 8));

    let missing_err = resolve_source_pin(&pin, &PinResolutionContext::default()).unwrap_err();
    assert_eq!((missing_err.code.as_str(), missing_err.exit_code), (FQUARRY_REF_530, 8));

    // 4. All worker invocation outcomes & refusal codes (507, 531, 532) — missing receipt never OK!
    let ok_dig = dig("verified-worker-receipt");
    assert_eq!(
        check_worker_invocation(&WorkerInvocationState::VerifiedReceipt {
            receipt_digest: ok_dig.clone()
        })
        .unwrap(),
        ok_dig
    );
    let e507 = check_worker_invocation(&WorkerInvocationState::MissingReceipt).unwrap_err();
    assert_eq!((e507.code.as_str(), e507.exit_code), (FQUARRY_REF_507, 8));
    let e531 = check_worker_invocation(&WorkerInvocationState::OptionalUnavailableBeforeDispatch {
        detail: "optional oracle binary unavailable".into(),
    })
    .unwrap_err();
    assert_eq!((e531.code.as_str(), e531.exit_code), (FQUARRY_REF_531, 4));
    let e532 = check_worker_invocation(&WorkerInvocationState::PreEffectAbort {
        detail: "worker cancelled before possible effect".into(),
    })
    .unwrap_err();
    assert_eq!((e532.code.as_str(), e532.exit_code), (FQUARRY_REF_532, 5));
}

#[test]
fn gate_verify_03_m0_positive_unpinned_negative_and_builtin_rerun() {
    let fx = m0_gate_verify_03_fixtures();
    assert_eq!(fx.fa_pinned.pin.commit_or_version, FA_PIN_COMMIT);
    assert_eq!(fx.frankensim_pinned.pin.commit_or_version, FRANKENSIM_PIN_COMMIT);

    // Pinned FA & FrankenSim positives are Eligible.
    assert!(matches!(
        evaluate_conformance_eligibility(
            &fx.fa_pinned,
            &fx.fa_pinned.binary_digest,
            &fx.fa_pinned.features,
            true,
        ),
        ConformanceEligibility::Eligible { .. }
    ));
    assert!(matches!(
        evaluate_conformance_eligibility(
            &fx.frankensim_pinned,
            &fx.frankensim_pinned.binary_digest,
            &fx.frankensim_pinned.features,
            true,
        ),
        ConformanceEligibility::Eligible { .. }
    ));

    // Unpinned working-tree `franken_accounting/target/debug/fa` negative -> Ineligible { UNPINNED }!
    let unpinned = evaluate_conformance_eligibility(
        &fx.fa_pinned,
        &fx.unpinned_working_tree_fa_digest,
        &fx.fa_pinned.features,
        true,
    );
    assert!(matches!(
        unpinned,
        ConformanceEligibility::Ineligible {
            reason: Ineligibility::UnpinnedBuild { .. }
        }
    ));

    // Runtime witness failure -> FQUARRY-REF-530 (exit 8).
    let rt_bad = evaluate_conformance_eligibility(
        &fx.fa_pinned,
        &fx.fa_pinned.binary_digest,
        &fx.fa_pinned.features,
        false,
    );
    assert!(matches!(
        rt_bad,
        ConformanceEligibility::Refused { ref refusal } if refusal.code == FQUARRY_REF_530 && refusal.exit_code == 8
    ));

    // Built-in verifier rerun passes deterministically.
    let inputs = vec![PinnedInput {
        name: "gate_verify_03_roster".into(),
        digest: gate_verify_03_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }];
    let argv = vec![
        "--mode".into(),
        "gate-verify-03-m0-v1".into(),
        "--cut".into(),
        GATE_VERIFY_03_M0_CUT.into(),
    ];
    let o1 = rerun_gate_verify_03_m0_v1(&inputs, &argv).expect("builtin rerun ok");
    let o2 = rerun_gate_verify_03_m0_v1(&inputs, &argv).expect("deterministic");
    assert_eq!(o1, o2);
    assert_eq!(o1.len(), 4);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Property (a): for any pair (recorded_pinned_digest, executable_digest), conformance is
    /// eligible iff the two binary digests are strictly equal.
    #[test]
    fn prop_conformance_eligible_iff_binary_digests_equal(
        a in any::<[u8; 32]>(),
        b in any::<[u8; 32]>(),
        force_equal in any::<bool>(),
    ) {
        let mut rec = m0_gate_verify_03_fixtures().fa_pinned;
        let d_a = blake3_wire_digest(&a);
        let d_b = if force_equal { d_a.clone() } else { blake3_wire_digest(&b) };
        rec.binary_digest = d_a.clone();
        let res = evaluate_conformance_eligibility(&rec, &d_b, &rec.features, true);
        let eligible = matches!(res, ConformanceEligibility::Eligible { .. });
        prop_assert_eq!(eligible, d_a == d_b);
    }

    /// Property (b): any change to source, graph, feature, build, licence, protocol, or target
    /// in a StackUseRecord triggers `record_reopens_on_drift == true` (§35.4).
    #[test]
    fn prop_any_stack_use_drift_dimension_reopens_row(dim in 0u8..7u8) {
        let base = StackUseRecord {
            consumer: "fquarry-runtime::fa_bridge".into(),
            posture: Posture::Worker,
            closure: ClosureId::Main,
            pin: SourcePin {
                locator: "local-unpushed://franken_accounting".into(),
                commit_or_version: FA_PIN_COMMIT.into(),
                archive_bundle: Some(dig("arch-1")),
                evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                    pin: FA_PIN_COMMIT.into(),
                    archive: Some(dig("arch-1")),
                },
            },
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

    /// Property (c): no SourcePin with ObservedWorkingTree or NotReproducedHere ever yields
    /// an eligible conformance run (ADR-VERIFY-03, INV-VERIFY-4, INV-VERIFY-8).
    #[test]
    fn prop_non_pinned_evidence_status_never_eligible(
        use_working_tree in any::<bool>(),
        seed in any::<[u8; 16]>(),
    ) {
        let mut rec = m0_gate_verify_03_fixtures().fa_pinned;
        rec.pin.evidence_status = if use_working_tree {
            EvidenceStatus::ObservedWorkingTree {
                repo: "franken_accounting".into(),
                tree: blake3_wire_digest(&seed),
            }
        } else {
            EvidenceStatus::NotReproducedHere {
                why: "missing archive".into(),
            }
        };
        let res = evaluate_conformance_eligibility(&rec, &rec.binary_digest, &rec.features, true);
        let is_unpinned = matches!(
            res,
            ConformanceEligibility::Ineligible {
                reason: Ineligibility::UnpinnedBuild { .. }
            }
        );
        prop_assert!(is_unpinned);
    }
}

#[test]
fn pass1_audit_regressions_reject_unknown_or_duplicate_toml_keys_and_pin_status_mismatch() {
    use fquarry_verify::plan_evidence::decode_stack_lock_toml;

    // 1. SourcePin with CheckedAtPinnedSource.pin != commit_or_version must fail validation.
    let mut bad_pin = m0_gate_verify_03_fixtures().fa_pinned.pin;
    bad_pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
        pin: "1db0c116997d5a8fcbd06483c1ecb48b9de44578".into(),
        archive: None,
    };
    assert!(bad_pin.validate().is_err());

    // 2. Strict TOML decoder rejects unknown keys, duplicate keys, and unescaped internal quotes.
    let base = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("franken-stack.lock"),
    )
    .expect("read franken-stack.lock");
    assert!(decode_stack_lock_toml(&base).is_ok());

    let with_unknown = base.replacen(
        "targets = []",
        "targets = []\nsneaky_unknown = \"oops\"",
        1,
    );
    assert!(decode_stack_lock_toml(&with_unknown).is_err());

    let with_dup = base.replacen("consumer = \"fquarry-runtime\"", "consumer = \"fquarry-runtime\"\nconsumer = \"dup\"", 1);
    assert!(decode_stack_lock_toml(&with_dup).is_err());

    let with_unescaped_quote = base.replacen("consumer = \"fquarry-runtime\"", "consumer = \"bad\"quote\"", 1);
    assert!(decode_stack_lock_toml(&with_unescaped_quote).is_err());
}
