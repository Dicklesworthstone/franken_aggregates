#![forbid(unsafe_code)]
//! Property tests for BD-001.02: `TargetGraph` and `feature_union` digest purity under
//! manifest reordering, banned-feature detection across synthetic 1..=32 package graphs
//! using `asupersync v0.7.0` + random feature names, and single-runtime-ID enforcement.

use proptest::prelude::*;

use xtask::canonical::Digest;
use xtask::scope::{ClosureId, RunnerKind, RunnerReceipt, TargetTriple, ToolchainDigest};
use xtask::stack_use::{
    ASUPERSYNC_V070_FEATURES, BANNED_ASUPERSYNC_FEATURES, CommitId, ConsumerId, DispositionRef,
    EvidenceStatus, FullCommitOrVersion, Posture, RepoOrRegistryLocator, ResolvedGraphInput,
    ResolvedGraphNode, RowClass, STACK_LOCK_SCHEMA_VERSION, SUITE_LICENSE_BLAKE3, SourcePin,
    StackLockFile, StackUseRecord, StackViolationKind, UseScopeRef, extract_target_graph,
    validate_resolved_graph,
};

fn sample_toolchain() -> ToolchainDigest {
    ToolchainDigest {
        channel: "stable".to_string(),
        digest: Digest::of_bytes(b"[toolchain]\nchannel = \"stable\"\n"),
    }
}

fn sample_runner() -> RunnerReceipt {
    RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "rch-prop-stack-01".to_string(),
        toolchain: sample_toolchain(),
        clean_input_manifest: None,
    }
}

fn valid_lock() -> StackLockFile {
    StackLockFile {
        schema_version: STACK_LOCK_SCHEMA_VERSION.to_string(),
        records: vec![StackUseRecord {
            consumer: ConsumerId("fquarry-runtime".to_string()),
            posture: Posture::Consume,
            closure: ClosureId::Main,
            pin: SourcePin {
                locator: RepoOrRegistryLocator(
                    "registry+https://github.com/rust-lang/crates.io-index#asupersync".to_string(),
                ),
                commit_or_version: FullCommitOrVersion("=0.7.0".to_string()),
                archive_bundle: None,
                evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                    pin: CommitId("d6364ac476b51b5dea9abeb10d7897d96ac8fba3".to_string()),
                    archive: None,
                },
            },
            plan_evidence_bundle: None,
            source_digest: Digest::of_bytes(b"asupersync-v0.7.0"),
            licence_digest: Digest::parse_hex(SUITE_LICENSE_BLAKE3).expect("valid license digest"),
            use_scope: UseScopeRef("asupersync slim+process".to_string()),
            targets: Vec::new(),
            call_site: None,
            admission_witness: None,
            fallback: DispositionRef {
                row_class: RowClass::Required,
                fallback: "Bounded std supervisor".to_string(),
                kill_ref: Some("KILL-SUB-RUNTIME".to_string()),
            },
        }],
    }
}

fn feature_name_strategy() -> impl Strategy<Value = String> {
    let known: Vec<String> = ASUPERSYNC_V070_FEATURES
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    prop_oneof![proptest::sample::select(known), "[a-z]{3,10}(-[a-z]{2,8})?",]
}

fn synthetic_package_name() -> impl Strategy<Value = String> {
    "[a-z]{3,8}-[a-z]{3,8}".prop_map(|s| format!("pkg-{s}"))
}

fn synthetic_graph_nodes() -> impl Strategy<Value = Vec<ResolvedGraphNode>> {
    prop::collection::vec(
        (
            synthetic_package_name(),
            prop::collection::vec(feature_name_strategy(), 0..=6),
        ),
        1..=32,
    )
    .prop_map(|items| {
        items
            .into_iter()
            .enumerate()
            .map(|(idx, (name, features))| ResolvedGraphNode {
                id: format!("registry+crates.io/{name}@0.1.{idx}"),
                name,
                version: format!("0.1.{idx}"),
                source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
                checksum: None,
                features,
                dependencies: Vec::new(),
            })
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// `graph_digest` and `feature_union_digest` are pure deterministic functions of the
    /// resolved graph and lock, strictly invariant under reordering of nodes, features, and deps.
    #[test]
    fn prop_graph_and_feature_union_digests_are_invariant_under_reordering(
        mut nodes in synthetic_graph_nodes(),
        rotate_by in 0usize..32,
    ) {
        let lock_digest = Digest::of_bytes(b"prop-lock");
        let input_a = ResolvedGraphInput {
            closure: ClosureId::Main,
            target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
            lock_digest,
            nodes: nodes.clone(),
        };

        // Reorder nodes, reverse features and dependencies.
        let rot = rotate_by % nodes.len();
        nodes.rotate_left(rot);
        nodes.reverse();
        for n in &mut nodes {
            n.features.reverse();
            n.dependencies.reverse();
        }
        let input_b = ResolvedGraphInput {
            closure: ClosureId::Main,
            target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
            lock_digest,
            nodes,
        };

        let tg_a = extract_target_graph(&input_a, sample_toolchain(), sample_runner()).expect("a");
        let tg_b = extract_target_graph(&input_b, sample_toolchain(), sample_runner()).expect("b");
        prop_assert_eq!(tg_a.graph_digest, tg_b.graph_digest);
        prop_assert_eq!(tg_a.feature_union_digest, tg_b.feature_union_digest);
        prop_assert_eq!(tg_a.feature_union, tg_b.feature_union);
    }

    /// Enabling any banned feature anywhere on `asupersync` inside a generated 1..=32 package
    /// graph is always detected with `BannedAsupersyncFeature`.
    #[test]
    fn prop_enabling_any_banned_feature_anywhere_on_asupersync_is_detected(
        extra_nodes in synthetic_graph_nodes(),
        as_features in prop::collection::vec(feature_name_strategy(), 1..=8),
    ) {
        let lock = valid_lock();
        let has_banned = as_features
            .iter()
            .any(|f| BANNED_ASUPERSYNC_FEATURES.contains(&f.as_str()));

        let mut nodes = extra_nodes;
        nodes.truncate(31);
        nodes.push(ResolvedGraphNode {
            id: "registry+crates.io/asupersync@0.7.0".to_string(),
            name: "asupersync".to_string(),
            version: "0.7.0".to_string(),
            source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
            checksum: None,
            features: as_features,
            dependencies: Vec::new(),
        });

        let input = ResolvedGraphInput {
            closure: ClosureId::Main,
            target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
            lock_digest: Digest::of_bytes(b"prop-lock"),
            nodes,
        };
        let tg = extract_target_graph(&input, sample_toolchain(), sample_runner()).expect("tg");
        let mut violations = Vec::new();
        validate_resolved_graph(&lock, &input, &tg, true, &mut violations);

        let flagged = violations
            .iter()
            .any(|v| v.kind == StackViolationKind::BannedAsupersyncFeature);
        prop_assert_eq!(flagged, has_banned);
    }

    /// Any generated `main` graph resolving two distinct `asupersync` package IDs on one target
    /// is always rejected with `DuplicateRuntimePackageId` (INV-RT-1).
    #[test]
    fn prop_two_asupersync_package_ids_on_one_target_are_always_rejected(
        extra_nodes in synthetic_graph_nodes(),
        second_minor in 0u8..7,
        second_patch in 0u8..20,
    ) {
        let lock = valid_lock();
        let mut nodes = extra_nodes;
        nodes.truncate(30);
        nodes.push(ResolvedGraphNode {
            id: "registry+crates.io/asupersync@0.7.0".to_string(),
            name: "asupersync".to_string(),
            version: "0.7.0".to_string(),
            source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
            checksum: None,
            features: vec!["slim-runtime-profile".to_string(), "process".to_string()],
            dependencies: Vec::new(),
        });
        let ver2 = format!("0.{second_minor}.{second_patch}");
        nodes.push(ResolvedGraphNode {
            id: format!("registry+crates.io/asupersync@{ver2}"),
            name: "asupersync".to_string(),
            version: ver2,
            source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
            checksum: None,
            features: vec!["process".to_string()],
            dependencies: Vec::new(),
        });

        let input = ResolvedGraphInput {
            closure: ClosureId::Main,
            target: TargetTriple("aarch64-apple-darwin".to_string()),
            lock_digest: Digest::of_bytes(b"prop-lock"),
            nodes,
        };
        let tg = extract_target_graph(&input, sample_toolchain(), sample_runner()).expect("tg");
        prop_assert_eq!(tg.runtime_package_ids.len(), 2);

        let mut violations = Vec::new();
        validate_resolved_graph(&lock, &input, &tg, true, &mut violations);
        prop_assert!(
            violations
                .iter()
                .any(|v| v.kind == StackViolationKind::DuplicateRuntimePackageId)
        );
    }
}
