#![forbid(unsafe_code)]
//! Unit tests and frozen 6-negative-control suite for BD-001.02 (`franken-stack.lock`,
//! `TargetGraph`, `xtask check-stack-use`, and §40.5 `EvidenceStatus` mirror).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::allowlist::lookup_command;
use xtask::canonical::{Digest, canonical_json_digest, to_canonical_json_bytes};
use xtask::scope::{
    ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, ProducerVerdict, RunnerKind, RunnerReceipt,
    TargetTriple, ToolchainDigest,
};
use xtask::stack_use::{
    BANNED_ASUPERSYNC_FEATURES, BLAKE3_CC0_LICENSE_BLAKE3, CandidateBuildStatus, CommitId,
    ConsumerId, DispositionRef, ED25519_DALEK_BSD3_LICENSE_BLAKE3, EvidenceStatus,
    FullCommitOrVersion, Posture, REFUSAL_STACK_USE_FAILED, ROXMLTREE_MIT_LICENSE_BLAKE3,
    RepoOrRegistryLocator, ResolvedGraphInput, ResolvedGraphNode, RowClass,
    SERDE_JSON_MIT_LICENSE_BLAKE3, SHA2_MIT_LICENSE_BLAKE3, STACK_LOCK_SCHEMA_VERSION,
    STACK_NEGATIVE_CONTROL_IDS, SUITE_LICENSE_BLAKE3, SourcePin, StackAdmissionState,
    StackCheckOptions, StackLockFile, StackUseRecord, StackViolationKind, TOML_MIT_LICENSE_BLAKE3,
    UseScopeRef, ZIP_MIT_LICENSE_BLAKE3, build_candidate_receipt, evaluate_candidate_receipt,
    extract_target_graph, parse_and_validate_stack_lock, parse_candidate_build_status,
    parse_cargo_metadata_json, run_all_stack_negative_controls, run_stack_use_check,
    validate_resolved_graph,
};

/// Exact reviewed `registry+...` locator -> expected LICENSE BLAKE3-256 digest table.
///
/// Any `registry+...` row absent from this table panics in `expected_licence_digest_for_locator`
/// so an unreviewed registry dependency can never slip past GATE-STACK-USE-01.
const EXPECTED_REGISTRY_LICENSE_DIGESTS: &[(&str, &str)] = &[
    (
        "registry+https://github.com/rust-lang/crates.io-index#asupersync",
        SUITE_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#franken-kernel",
        SUITE_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#franken-evidence",
        SUITE_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#franken-decision",
        SUITE_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#fsqlite",
        SUITE_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#blake3",
        BLAKE3_CC0_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#sha2",
        SHA2_MIT_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#ed25519-dalek",
        ED25519_DALEK_BSD3_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#toml",
        TOML_MIT_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#zip",
        ZIP_MIT_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#roxmltree",
        ROXMLTREE_MIT_LICENSE_BLAKE3,
    ),
    (
        "registry+https://github.com/rust-lang/crates.io-index#serde_json",
        SERDE_JSON_MIT_LICENSE_BLAKE3,
    ),
];

fn expected_licence_digest_for_locator(locator: &str, consumer: &str) -> &'static str {
    if locator.starts_with("registry+") {
        EXPECTED_REGISTRY_LICENSE_DIGESTS
            .iter()
            .find(|(loc, _)| *loc == locator)
            .map(|(_, digest)| *digest)
            .unwrap_or_else(|| {
                panic!(
                    "unreviewed registry locator `{locator}` (consumer `{consumer}`) has no pinned expected licence digest constant"
                )
            })
    } else {
        SUITE_LICENSE_BLAKE3
    }
}

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("crates/xtask sits two levels below repo root")
        .to_path_buf()
}

fn stack_controls_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stack_use_controls")
}

fn clean_env() -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("TZ".to_string(), "UTC".to_string());
    env.insert("LC_ALL".to_string(), "C".to_string());
    env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    env.insert("FQUARRY_RUNNER_HOST".to_string(), "rch-unit-01".to_string());
    env
}

fn sample_toolchain() -> ToolchainDigest {
    ToolchainDigest {
        channel: "stable".to_string(),
        digest: Digest::of_bytes(b"[toolchain]\nchannel = \"stable\"\n"),
    }
}

fn sample_runner() -> RunnerReceipt {
    RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: "rch-unit-01".to_string(),
        toolchain: sample_toolchain(),
        clean_input_manifest: None,
    }
}

fn minimal_valid_lock() -> StackLockFile {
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

#[test]
fn live_franken_stack_lock_parses_passes_check_stack_use_and_reports_candidate_only() {
    let root = repo_root();
    let opts = StackCheckOptions::for_repo(
        root,
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    let report = run_stack_use_check(&opts);
    assert_eq!(
        report.exit_code, EXIT_OK,
        "live franken-stack.lock check failed: {:?}",
        report.violations
    );
    assert_eq!(report.refusal_code, None);
    assert!(report.violations.is_empty());
    assert_eq!(report.admission_state, StackAdmissionState::CandidateOnly);
    assert!(matches!(
        report.verdict,
        ProducerVerdict::PassSelfVerified { .. }
    ));
    assert_eq!(report.target_graphs.len(), 1);
    let tg = &report.target_graphs[0];
    assert_eq!(tg.runtime_package_ids.len(), 1);
    let as_feats = tg
        .feature_union
        .get("asupersync")
        .expect("asupersync features recorded");
    assert!(as_feats.contains(&"slim-runtime-profile".to_string()));
    assert!(as_feats.contains(&"process".to_string()));
    assert!(as_feats.contains(&"runtime-core".to_string()));
    assert!(as_feats.contains(&"native-runtime".to_string()));
    for banned in BANNED_ASUPERSYNC_FEATURES {
        assert!(
            !as_feats.iter().any(|f| f == banned),
            "banned feature `{banned}` leaked into candidate graph"
        );
    }
}

#[test]
fn live_franken_stack_lock_contains_verified_mining_and_networkx_lift_commits_and_none_bundle() {
    let text = fs::read_to_string(repo_root().join("franken-stack.lock"))
        .expect("read franken-stack.lock");
    let lock = parse_and_validate_stack_lock(&text).expect("valid franken-stack.lock");

    // Every M0 record has plan_evidence_bundle = None and admission_witness = None (AC #1, #10).
    for rec in &lock.records {
        assert_eq!(rec.plan_evidence_bundle, None);
        assert_eq!(rec.admission_witness, None);
        let expected_licence =
            expected_licence_digest_for_locator(&rec.pin.locator.0, &rec.consumer.0);
        assert_eq!(
            rec.licence_digest.to_hex(),
            expected_licence,
            "licence_digest mismatch for consumer `{}` locator `{}`",
            rec.consumer.0,
            rec.pin.locator.0
        );
    }

    // Verify BD-017 `blake3 =1.8.8` use record for `fquarry-wire`.
    let blake3_row = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "fquarry-wire" && r.pin.locator.0.ends_with("#blake3"))
        .expect("blake3 =1.8.8 row present for fquarry-wire");
    assert_eq!(blake3_row.posture, Posture::Consume);
    assert_eq!(blake3_row.closure, ClosureId::Main);
    assert_eq!(blake3_row.pin.commit_or_version.0, "=1.8.8");
    assert_eq!(
        blake3_row.source_digest.to_hex(),
        "64c0e36294adc8db531500e3f2b8ec75c4af9177271e9c6d33f93609d56e57cd"
    );

    // Verify BD-007 `toml =0.8.23` use record for `fquarry-core::registry`.
    let toml_row = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "fquarry-core" && r.pin.locator.0.ends_with("#toml"))
        .expect("toml =0.8.23 row present for fquarry-core");
    assert_eq!(toml_row.posture, Posture::Consume);
    assert_eq!(toml_row.closure, ClosureId::Main);
    assert_eq!(toml_row.pin.commit_or_version.0, "=0.8.23");
    assert_eq!(
        toml_row.source_digest.to_hex(),
        "dc1beb996b9d83529a9e75c17a1686767d148d70663143c7854d8b4a09ced362"
    );
    assert_eq!(toml_row.licence_digest.to_hex(), TOML_MIT_LICENSE_BLAKE3);
    assert!(toml_row.admission_witness.is_none());

    // Verify BD-019.01 `sha2 =0.10.9` and `ed25519-dalek =2.2.0` use records for `xtask`.
    let sha2_row = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "xtask" && r.pin.locator.0.ends_with("#sha2"))
        .expect("sha2 =0.10.9 row present for xtask");
    assert_eq!(sha2_row.posture, Posture::Consume);
    assert_eq!(sha2_row.closure, ClosureId::Main);
    assert_eq!(sha2_row.pin.commit_or_version.0, "=0.10.9");
    assert_eq!(
        sha2_row.source_digest.to_hex(),
        "a7507d819769d01a365ab707794a4084392c824f54a7a6a7862f8c3d0892b283"
    );
    assert_eq!(sha2_row.licence_digest.to_hex(), SHA2_MIT_LICENSE_BLAKE3);

    let ed25519_row = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "xtask" && r.pin.locator.0.ends_with("#ed25519-dalek"))
        .expect("ed25519-dalek =2.2.0 row present for xtask");
    assert_eq!(ed25519_row.posture, Posture::Consume);
    assert_eq!(ed25519_row.closure, ClosureId::Main);
    assert_eq!(ed25519_row.pin.commit_or_version.0, "=2.2.0");
    assert_eq!(
        ed25519_row.source_digest.to_hex(),
        "70e796c081cee67dc755e1a36a0a172b897fab85fc3f6bc48307991f64e4eca9"
    );
    assert_eq!(
        ed25519_row.licence_digest.to_hex(),
        ED25519_DALEK_BSD3_LICENSE_BLAKE3
    );

    // AC #9: verify exact full 40-hex commits for mining and networkx lifts (App. F.1).
    let mining_lift = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "fquarry-tally" && r.posture == Posture::Lift)
        .expect("franken_mining lift row present");
    assert_eq!(
        mining_lift.pin.commit_or_version.0,
        "f3134cb295a874e7118b36f50a57fecc2605e91e"
    );

    let networkx_lift = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "fquarry-market" && r.posture == Posture::Lift)
        .expect("franken_networkx lift row present");
    assert_eq!(
        networkx_lift.pin.commit_or_version.0,
        "16d42659c99c5dca6112ca64de8dd6a3c0365a6f"
    );

    // AC #1: verify Required vs Optional M0 row classes (§35.7).
    let asupersync_row = lock
        .records
        .iter()
        .find(|r| r.consumer.0 == "fquarry-runtime" && r.posture == Posture::Consume)
        .expect("asupersync row present");
    assert_eq!(asupersync_row.fallback.row_class, RowClass::Required);

    for opt_locator_substr in [
        "franken-kernel",
        "franken-evidence",
        "franken-decision",
        "fsqlite",
    ] {
        let row = lock
            .records
            .iter()
            .find(|r| r.pin.locator.0.contains(opt_locator_substr))
            .unwrap_or_else(|| panic!("missing M0 optional row `{opt_locator_substr}`"));
        assert_eq!(row.fallback.row_class, RowClass::Optional);
    }

    // Not M0 rows: fastmcp-rust (M2), ftui (M3), franken_markdown (after M1) must stay out.
    for future_crate in ["fastmcp", "frankentui", "ftui", "franken_markdown"] {
        assert!(
            !lock
                .records
                .iter()
                .any(|r| r.pin.locator.0.contains(future_crate)),
            "future crate `{future_crate}` must not appear in M0 franken-stack.lock"
        );
    }
}

#[test]
#[should_panic(expected = "unreviewed registry locator")]
fn unreviewed_registry_locator_panics_in_licence_table_lookup() {
    let _ = expected_licence_digest_for_locator(
        "registry+https://github.com/rust-lang/crates.io-index#unreviewed-crate",
        "xtask",
    );
}

#[test]
fn evidence_status_mirror_has_exact_four_section_40_5_variants_and_refuses_unknown() {
    // Round-trip all 4 exact §40.5 variants (AC #11).
    let variants = [
        EvidenceStatus::CheckedAtPinnedSource {
            pin: CommitId("d6364ac476b51b5dea9abeb10d7897d96ac8fba3".to_string()),
            archive: Some(Digest::of_bytes(b"bundle")),
        },
        EvidenceStatus::ObservedWorkingTree {
            repo: xtask::stack_use::RepoRef("franken_accounting".to_string()),
            tree: Digest::of_bytes(b"tree"),
        },
        EvidenceStatus::ReportedInCompanion {
            doc: xtask::scope::PathDigest {
                path: "MOR_CASE.md".to_string(),
                digest: Digest::of_bytes(b"mor"),
            },
        },
        EvidenceStatus::NotReproducedHere {
            why: "absent from remote".to_string(),
        },
    ];
    for v in &variants {
        let json = serde_json::to_string(v).expect("serialize EvidenceStatus");
        let back: EvidenceStatus = serde_json::from_str(&json).expect("deserialize EvidenceStatus");
        assert_eq!(&back, v);
    }

    // Refuse any 5th/unknown variant name in a lock row (AC #11).
    let bad_lock = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.UnverifiedAssumed]
note = "bogus 5th variant"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    let errs = parse_and_validate_stack_lock(bad_lock)
        .expect_err("unknown EvidenceStatus variant must be refused");
    assert!(
        errs.iter()
            .any(|v| v.kind == StackViolationKind::InvalidLockSchema)
    );
}

#[test]
fn stack_lock_refuses_missing_evidence_status_short_commit_unknown_posture_and_duplicate_row() {
    // 1. Missing EvidenceStatus.
    let missing_status = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    let errs = parse_and_validate_stack_lock(missing_status).expect_err("missing evidence_status");
    assert!(
        errs.iter()
            .any(|v| v.kind == StackViolationKind::InvalidLockSchema)
    );

    // 2. Unknown posture.
    let bad_posture = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Vendored"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    let errs = parse_and_validate_stack_lock(bad_posture).expect_err("unknown posture");
    assert!(
        errs.iter()
            .any(|v| v.kind == StackViolationKind::InvalidLockSchema)
    );

    // 3. Short commit.
    let short_commit = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "https://github.com/Dicklesworthstone/asupersync.git"
commit_or_version = "d6364ac47"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac47"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    let errs = parse_and_validate_stack_lock(short_commit).expect_err("short commit");
    assert!(
        errs.iter()
            .any(|v| v.kind == StackViolationKind::ShortOrHeadCommitPin)
    );

    // 4. Duplicate consumer/use row.
    let dup_row = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    let errs = parse_and_validate_stack_lock(dup_row).expect_err("duplicate row");
    assert!(
        errs.iter()
            .any(|v| v.kind == StackViolationKind::DuplicateStackUseRow)
    );
}

#[test]
fn target_graph_extraction_is_stable_and_parses_cargo_metadata_json() {
    let metadata_json = r#"{
      "packages": [
        {"id": "path+file:///repo/crates/fquarry-runtime#0.1.0", "name": "fquarry-runtime", "version": "0.1.0", "source": null},
        {"id": "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0", "name": "asupersync", "version": "0.7.0", "source": "registry+https://github.com/rust-lang/crates.io-index"}
      ],
      "resolve": {
        "nodes": [
          {
            "id": "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0",
            "features": ["process", "slim-runtime-profile", "native-runtime", "runtime-core"],
            "dependencies": []
          },
          {
            "id": "path+file:///repo/crates/fquarry-runtime#0.1.0",
            "features": [],
            "dependencies": ["registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0"]
          }
        ]
      }
    }"#;

    let lock_digest = Digest::of_bytes(b"lock");
    let g1 = parse_cargo_metadata_json(
        metadata_json,
        ClosureId::Main,
        TargetTriple("aarch64-apple-darwin".to_string()),
        lock_digest,
    )
    .expect("parse metadata");
    let mut g2 = g1.clone();
    g2.nodes.reverse();
    for n in &mut g2.nodes {
        n.features.reverse();
    }

    let tg1 = extract_target_graph(&g1, sample_toolchain(), sample_runner()).expect("tg1");
    let tg2 = extract_target_graph(&g2, sample_toolchain(), sample_runner()).expect("tg2");
    assert_eq!(tg1.graph_digest, tg2.graph_digest);
    assert_eq!(tg1.feature_union_digest, tg2.feature_union_digest);
    assert_eq!(
        tg1.runtime_package_ids,
        vec!["registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0".to_string()]
    );
}

#[test]
fn feature_union_captures_optional_transitive_features_and_rejects_all_banned_features() {
    let lock = minimal_valid_lock();
    for banned in [
        "sqlite",
        "service-protocols",
        "simd-intrinsics",
        "nightly-outcome-try",
    ] {
        let input = ResolvedGraphInput {
            closure: ClosureId::Main,
            target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
            lock_digest: Digest::of_bytes(b"lock"),
            nodes: vec![
                ResolvedGraphNode {
                    id: "path+local/fquarry-runtime@0.1.0".to_string(),
                    name: "fquarry-runtime".to_string(),
                    version: "0.1.0".to_string(),
                    source: None,
                    checksum: None,
                    features: vec![],
                    dependencies: vec!["transitive-helper".to_string()],
                },
                ResolvedGraphNode {
                    id: "registry+crates.io/asupersync@0.7.0".to_string(),
                    name: "asupersync".to_string(),
                    version: "0.7.0".to_string(),
                    source: Some(
                        "registry+https://github.com/rust-lang/crates.io-index".to_string(),
                    ),
                    checksum: None,
                    features: vec![
                        "slim-runtime-profile".to_string(),
                        "process".to_string(),
                        banned.to_string(),
                    ],
                    dependencies: vec![],
                },
            ],
        };
        let tg = extract_target_graph(&input, sample_toolchain(), sample_runner()).expect("tg");
        assert!(
            tg.feature_union
                .get("asupersync")
                .is_some_and(|fs| fs.iter().any(|f| f == banned))
        );
        let mut violations = Vec::new();
        validate_resolved_graph(&lock, &input, &tg, true, &mut violations);
        assert!(
            violations
                .iter()
                .any(|v| v.kind == StackViolationKind::BannedAsupersyncFeature),
            "banned feature `{banned}` must be rejected"
        );
    }
}

#[test]
fn runtime_package_id_check_enforces_exact_single_asupersync_per_target() {
    let lock = minimal_valid_lock();
    let dup_input = ResolvedGraphInput {
        closure: ClosureId::Main,
        target: TargetTriple("aarch64-apple-darwin".to_string()),
        lock_digest: Digest::of_bytes(b"lock"),
        nodes: vec![
            ResolvedGraphNode {
                id: "registry+crates.io/asupersync@0.7.0".to_string(),
                name: "asupersync".to_string(),
                version: "0.7.0".to_string(),
                source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
                checksum: None,
                features: vec!["slim-runtime-profile".to_string(), "process".to_string()],
                dependencies: vec![],
            },
            ResolvedGraphNode {
                id: "registry+crates.io/asupersync@0.6.2".to_string(),
                name: "asupersync".to_string(),
                version: "0.6.2".to_string(),
                source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
                checksum: None,
                features: vec!["process".to_string()],
                dependencies: vec![],
            },
        ],
    };
    let tg = extract_target_graph(&dup_input, sample_toolchain(), sample_runner()).expect("tg");
    let mut violations = Vec::new();
    validate_resolved_graph(&lock, &dup_input, &tg, true, &mut violations);
    assert!(
        violations
            .iter()
            .any(|v| v.kind == StackViolationKind::DuplicateRuntimePackageId)
    );
}

#[test]
fn banned_edges_refuse_fa_frankensim_fsqlite_in_main_and_frankensearch_frankengraphdb_anywhere() {
    let lock = minimal_valid_lock();
    for banned in ["franken_accounting", "fa", "frankensim", "fsqlite"] {
        let input = ResolvedGraphInput {
            closure: ClosureId::Main,
            target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
            lock_digest: Digest::of_bytes(b"lock"),
            nodes: vec![
                ResolvedGraphNode {
                    id: "registry+crates.io/asupersync@0.7.0".to_string(),
                    name: "asupersync".to_string(),
                    version: "0.7.0".to_string(),
                    source: None,
                    checksum: None,
                    features: vec!["slim-runtime-profile".to_string(), "process".to_string()],
                    dependencies: vec![],
                },
                ResolvedGraphNode {
                    id: format!("registry+crates.io/{banned}@0.1.0"),
                    name: banned.to_string(),
                    version: "0.1.0".to_string(),
                    source: None,
                    checksum: None,
                    features: vec![],
                    dependencies: vec![],
                },
            ],
        };
        let tg = extract_target_graph(&input, sample_toolchain(), sample_runner()).expect("tg");
        let mut violations = Vec::new();
        validate_resolved_graph(&lock, &input, &tg, true, &mut violations);
        assert!(
            violations
                .iter()
                .any(|v| v.kind == StackViolationKind::BannedStackEdge),
            "banned crate `{banned}` in main must be refused"
        );
    }

    for global_banned in ["frankensearch", "frankengraphdb"] {
        for closure in [ClosureId::Main, ClosureId::Ingest, ClosureId::Oracle] {
            let input = ResolvedGraphInput {
                closure,
                target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
                lock_digest: Digest::of_bytes(b"lock"),
                nodes: vec![ResolvedGraphNode {
                    id: format!("registry+crates.io/{global_banned}@0.1.0"),
                    name: global_banned.to_string(),
                    version: "0.1.0".to_string(),
                    source: None,
                    checksum: None,
                    features: vec![],
                    dependencies: vec![],
                }],
            };
            let tg = extract_target_graph(&input, sample_toolchain(), sample_runner()).expect("tg");
            let mut violations = Vec::new();
            validate_resolved_graph(&lock, &input, &tg, false, &mut violations);
            assert!(
                violations
                    .iter()
                    .any(|v| v.kind == StackViolationKind::BannedStackEdge),
                "globally banned crate `{global_banned}` in `{closure}` must be refused"
            );
        }
    }
}

#[test]
fn pin_reachability_accepts_remote_or_archive_bundle_and_refuses_unbacked_checked_pin() {
    let with_archive = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "local-archive://asupersync"
commit_or_version = "=0.7.0"
archive_bundle = "1111111111111111111111111111111111111111111111111111111111111111"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"
archive = "1111111111111111111111111111111111111111111111111111111111111111"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    assert!(parse_and_validate_stack_lock(with_archive).is_ok());

    let unbacked = r#"
schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d"
use_scope = "asupersync"

[records.pin]
locator = "local-unpushed://asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Required"
fallback = "std supervisor"
"#;
    let errs = parse_and_validate_stack_lock(unbacked)
        .expect_err("unbacked local pin marked CheckedAtPinnedSource must be refused");
    assert!(
        errs.iter()
            .any(|v| v.kind == StackViolationKind::UnreachablePinMarkedChecked)
    );
}

#[test]
fn candidate_build_receipt_captures_target_graph_and_never_claims_admission() {
    let receipt = build_candidate_receipt(
        &repo_root(),
        TargetTriple("aarch64-apple-darwin".to_string()),
        "RchWorker",
        "rch-unit-01",
        clean_env(),
        None,
        CandidateBuildStatus::PendingRunnerBuild {
            why: "unit test candidate receipt capture".to_string(),
        },
    )
    .expect("candidate receipt must build");
    assert!(!receipt.admitted);
    assert_eq!(receipt.target.0, "aarch64-apple-darwin");
    assert_eq!(
        receipt.runner.clean_input_manifest,
        Some(canonical_json_digest(&receipt.build_manifest).expect("manifest digest"))
    );
    assert_eq!(receipt.build_manifest.runner.clean_input_manifest, None);
}

#[test]
fn all_six_frozen_stack_use_negative_controls_exit_8_with_ref_530() {
    let results = run_all_stack_negative_controls(&repo_root(), &stack_controls_dir())
        .expect("all 6 negative controls must execute");
    assert_eq!(results.len(), STACK_NEGATIVE_CONTROL_IDS.len());
    for exec in &results {
        assert!(
            exec.passed,
            "control `{}` failed: expected={:?} exit={} refusal={:?} violations={:?}",
            exec.control_id,
            exec.expected_violation,
            exec.report.exit_code,
            exec.report.refusal_code,
            exec.report.violations
        );
        assert_eq!(exec.report.exit_code, EXIT_VERIFY_FAILURE);
        assert_eq!(
            exec.report.refusal_code.as_deref(),
            Some(REFUSAL_STACK_USE_FAILED)
        );
    }
}

#[test]
fn check_stack_use_is_registered_in_allowlist_and_parses_build_status_variants() {
    let spec = lookup_command("check-stack-use").expect("check-stack-use registered");
    assert_eq!(spec.gate, "GATE-STACK-USE-01");
    assert!(!spec.kill_criterion.is_empty());

    assert_eq!(
        parse_candidate_build_status("succeeded").expect("succeeded"),
        CandidateBuildStatus::Succeeded
    );
    assert_eq!(
        parse_candidate_build_status("failed:compiler error").expect("failed"),
        CandidateBuildStatus::Failed {
            reason: "compiler error".to_string()
        }
    );
    assert_eq!(
        parse_candidate_build_status("pending:cross-os runner").expect("pending"),
        CandidateBuildStatus::PendingRunnerBuild {
            why: "cross-os runner".to_string()
        }
    );
    assert!(parse_candidate_build_status("failed:").is_err());
    assert!(parse_candidate_build_status("pending:   ").is_err());
    assert!(parse_candidate_build_status("admitted").is_err());

    // BD-017 `e2e-log` is registered in the xtask command allowlist with GATE-VERIFY-01.
    let e2e = lookup_command("e2e-log").expect("e2e-log registered");
    assert_eq!(e2e.gate, "GATE-VERIFY-01");
    assert!(!e2e.kill_criterion.is_empty());
}

#[test]
fn canonical_json_delegates_to_fquarry_wire_jcs_codec_byte_identically() {
    let sample = serde_json::json!({"z": 7, "a": {"b": true, "a": "caf\u{00e9}"}, "m": [1, 2, 3]});
    let via_xtask = to_canonical_json_bytes(&sample).expect("xtask canonical bytes");
    let via_wire = fquarry_wire::canonical::to_jcs_bytes(
        &sample,
        fquarry_wire::canonical::DecodeBudget::standard(),
    )
    .expect("wire canonical bytes");
    assert_eq!(via_xtask, via_wire);
}

#[test]
fn candidate_build_report_exits_0_only_on_succeeded_and_refuses_failed_or_pending() {
    let ok_receipt = build_candidate_receipt(
        &repo_root(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        "RchWorker",
        "rch-unit-01",
        clean_env(),
        None,
        CandidateBuildStatus::Succeeded,
    )
    .expect("succeeded receipt");
    let ok_report = evaluate_candidate_receipt(ok_receipt);
    assert_eq!(ok_report.exit_code, EXIT_OK);
    assert_eq!(ok_report.refusal_code, None);
    assert!(ok_report.violations.is_empty());
    assert!(!ok_report.receipt.admitted);

    let failed_receipt = build_candidate_receipt(
        &repo_root(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        "RchWorker",
        "rch-unit-01",
        clean_env(),
        None,
        CandidateBuildStatus::Failed {
            reason: "planted compiler error E0433".to_string(),
        },
    )
    .expect("failed receipt");
    let failed_report = evaluate_candidate_receipt(failed_receipt);
    assert_eq!(failed_report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        failed_report.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        failed_report
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::CandidateBuildFailed)
    );

    let pending_receipt = build_candidate_receipt(
        &repo_root(),
        TargetTriple("aarch64-apple-darwin".to_string()),
        "RchWorker",
        "rch-unit-01",
        clean_env(),
        None,
        CandidateBuildStatus::PendingRunnerBuild {
            why: "cross-os target unmet on Linux runner".to_string(),
        },
    )
    .expect("pending receipt");
    let pending_report = evaluate_candidate_receipt(pending_receipt);
    assert_eq!(pending_report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        pending_report.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        pending_report
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::CandidateBuildPending)
    );
}

#[cfg(unix)]
#[test]
fn smoke_script_fails_step_and_run_with_exit_8_on_planted_candidate_build_failure() {
    use std::os::unix::fs::PermissionsExt;

    let root = repo_root();
    let base = {
        let cand = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        if cand.starts_with(&root) {
            PathBuf::from("/tmp")
        } else {
            cand
        }
    };
    let tmp = tempfile::tempdir_in(&base).expect("tempdir outside repo_root");
    assert!(!tmp.path().starts_with(&root));

    let fake_cargo = tmp.path().join("planted_failing_cargo.sh");
    fs::write(
        &fake_cargo,
        "#!/usr/bin/env bash\n\
         echo 'error[E0433]: planted candidate build failure for negative control' >&2\n\
         exit 101\n",
    )
    .expect("write fake cargo");
    let mut perms = fs::metadata(&fake_cargo).expect("stat").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&fake_cargo, perms).expect("chmod +x fake cargo");

    let smoke_log = tmp.path().join("planted_bd00102.jsonl");
    let xtask_bin = env!("CARGO_BIN_EXE_xtask");
    let mut cmd = Command::new("bash");
    for (k, _) in std::env::vars() {
        if k.starts_with("CARGO_PROFILE_")
            || k.starts_with("CARGO_CFG_")
            || matches!(
                k.as_str(),
                "RUSTFLAGS"
                    | "CARGO_BUILD_RUSTFLAGS"
                    | "CARGO_ENCODED_RUSTFLAGS"
                    | "CARGO_RUSTFLAGS"
                    | "RUSTDOCFLAGS"
                    | "FQUARRY_RUNNER_KIND"
                    | "FQUARRY_RUNNER_HOST"
            )
        {
            cmd.env_remove(&k);
        }
    }
    let output = cmd
        .arg(root.join("tests/e2e/bd-001.02.sh"))
        .arg("--runner-kind")
        .arg("RchWorker")
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", xtask_bin)
        .env("SMOKE_LOG_PATH", &smoke_log)
        .env("BD00102_CARGO_BIN", &fake_cargo)
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .output()
        .expect("run bd-001.02.sh with planted failing build");

    assert_eq!(
        output.status.code(),
        Some(EXIT_VERIFY_FAILURE),
        "planted build failure must fail smoke run with exit 8; stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let log_text = fs::read_to_string(&smoke_log).expect("read smoke log");
    let records: Vec<serde_json::Value> = log_text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid jsonl line"))
        .collect();
    // Script continues through all 11 base steps plus the recorded nightly-2026-08-31 fallback
    // step triggered by the native stable failure before failing overall with exit 8.
    assert_eq!(records.len(), 12);

    let native_step = if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
        "build-aarch64"
    } else {
        "build-x86_64"
    };
    let nightly_step = format!("{native_step}-nightly-2026-08-31");
    let native_idx = records
        .iter()
        .position(|r| r.get("step").and_then(serde_json::Value::as_str) == Some(native_step))
        .expect("native build step record present");
    let native_rec = &records[native_idx];
    assert_eq!(
        native_rec
            .get("exit_code")
            .and_then(serde_json::Value::as_i64),
        Some(i64::from(EXIT_VERIFY_FAILURE))
    );
    assert_eq!(
        native_rec
            .get("refusal_code")
            .and_then(serde_json::Value::as_str),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    let detail = native_rec.get("detail").expect("detail object");
    let runner_id = detail
        .get("runner_receipt_id")
        .and_then(serde_json::Value::as_str)
        .expect("observed runner_receipt_id populated");
    assert!(
        runner_id.starts_with("RchWorker@") && !runner_id.contains("rch-bd-001-02"),
        "expected real observed hostname with RchWorker, got: {runner_id}"
    );
    let stderr_excerpt = detail
        .get("stderr")
        .and_then(serde_json::Value::as_str)
        .expect("bounded cargo stderr captured in detail.stderr");
    assert!(
        stderr_excerpt.contains("planted candidate build failure"),
        "expected planted error in detail.stderr, got: {stderr_excerpt}"
    );
    let violations = detail
        .get("violations")
        .and_then(serde_json::Value::as_array)
        .expect("detail.violations populated");
    assert!(violations.iter().any(|v| {
        v.get("kind").and_then(serde_json::Value::as_str) == Some("CandidateBuildFailed")
    }));
    let persisted_log = tmp
        .path()
        .join(format!("planted_bd00102.{native_step}.cargo.log"));
    let persisted_text = fs::read_to_string(&persisted_log)
        .expect("bounded cargo log persisted beside SMOKE_LOG_PATH");
    assert!(persisted_text.contains("planted candidate build failure"));

    // Verify the nightly-2026-08-31 fallback receipt was also attempted and recorded right after
    // the failed stable build without overwriting the stable failure or its cargo log.
    let nightly_rec = &records[native_idx + 1];
    assert_eq!(
        nightly_rec.get("step").and_then(serde_json::Value::as_str),
        Some(nightly_step.as_str())
    );
    assert_eq!(
        nightly_rec
            .get("exit_code")
            .and_then(serde_json::Value::as_i64),
        Some(i64::from(EXIT_VERIFY_FAILURE))
    );
    assert_eq!(
        nightly_rec
            .get("refusal_code")
            .and_then(serde_json::Value::as_str),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    let nightly_detail = nightly_rec.get("detail").expect("nightly detail object");
    assert!(
        nightly_detail
            .get("toolchain_identity")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|s| s.starts_with("nightly-2026-08-31:")),
        "fallback step must record nightly-2026-08-31 toolchain: {nightly_detail}"
    );
    assert_eq!(
        nightly_detail
            .get("admitted")
            .and_then(serde_json::Value::as_bool),
        Some(false)
    );
    let nightly_log = tmp
        .path()
        .join(format!("planted_bd00102.{nightly_step}.cargo.log"));
    assert!(
        fs::read_to_string(&nightly_log)
            .expect("nightly fallback cargo log persisted beside SMOKE_LOG_PATH")
            .contains("planted candidate build failure")
    );
}

fn isolated_tempdir_outside_repo() -> tempfile::TempDir {
    let root = repo_root();
    let canon_root = fs::canonicalize(&root).unwrap_or(root);
    let candidate_base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let base = match fs::canonicalize(&candidate_base) {
        Ok(canon) if !canon.starts_with(&canon_root) => canon,
        _ => {
            let sys_tmp = std::env::temp_dir();
            let canon_sys = fs::canonicalize(&sys_tmp).unwrap_or(sys_tmp);
            if !canon_sys.starts_with(&canon_root) {
                canon_sys
            } else {
                PathBuf::from("/tmp")
            }
        }
    };
    let dir = tempfile::tempdir_in(&base).expect("tempdir outside repo root");
    let canon_dir = fs::canonicalize(dir.path()).unwrap_or_else(|_| dir.path().to_path_buf());
    assert!(
        !canon_dir.starts_with(&canon_root),
        "isolated tempdir `{}` must not live under repo root `{}`",
        canon_dir.display(),
        canon_root.display(),
    );
    dir
}

fn minimal_stack_lock_toml(witness_line: Option<&str>) -> String {
    let witness = witness_line.unwrap_or("");
    format!(
        r#"schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "{SUITE_LICENSE_BLAKE3}"
use_scope = "asupersync slim+process"
call_site = "crates/fquarry-runtime/src/lib.rs"
{witness}targets = []

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Required"
fallback = "Bounded std supervisor"
kill_ref = "KILL-SUB-RUNTIME"
"#
    )
}

fn stage_minimal_offline_workspace(
    cargo_lock: Option<&str>,
    runtime_manifest: &str,
    stack_lock: &str,
) -> tempfile::TempDir {
    let tmp = isolated_tempdir_outside_repo();
    fs::write(
        tmp.path().join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.100.0\"\ncomponents = [\"rustfmt\", \"clippy\"]\n",
    )
    .expect("write rust-toolchain.toml");
    fs::write(
        tmp.path().join("Cargo.toml"),
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/fquarry-runtime\"]\n",
    )
    .expect("write root Cargo.toml");
    fs::create_dir_all(tmp.path().join("crates/fquarry-runtime/src"))
        .expect("mkdir fquarry-runtime");
    fs::write(
        tmp.path().join("crates/fquarry-runtime/Cargo.toml"),
        runtime_manifest,
    )
    .expect("write fquarry-runtime Cargo.toml");
    fs::write(
        tmp.path().join("crates/fquarry-runtime/src/lib.rs"),
        "pub fn touch() {}\n",
    )
    .expect("write lib.rs");
    if let Some(lock_text) = cargo_lock {
        fs::write(tmp.path().join("Cargo.lock"), lock_text).expect("write Cargo.lock");
    }
    fs::write(tmp.path().join("franken-stack.lock"), stack_lock).expect("write franken-stack.lock");
    tmp
}

#[test]
fn offline_graph_refuses_missing_cargo_lock_and_catches_duplicate_asupersync_transitive_fsqlite_and_dev_dep_features()
 {
    let clean_stack_lock = minimal_stack_lock_toml(None);
    let clean_runtime_manifest = r#"[package]
name = "fquarry-runtime"
version = "0.1.0"
edition = "2024"

[dependencies]
asupersync = { version = "=0.7.0", default-features = false, features = ["slim-runtime-profile", "process"] }
"#;

    // 1. Missing Cargo.lock must fail closed (never synthesize a flat Cargo.toml-only graph).
    let tmp_no_lock =
        stage_minimal_offline_workspace(None, clean_runtime_manifest, &clean_stack_lock);
    let err = xtask::stack_use::extract_offline_workspace_graph(
        tmp_no_lock.path(),
        ClosureId::Main,
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
    )
    .expect_err("missing Cargo.lock must fail closed");
    assert!(
        err.contains("Cargo.lock"),
        "missing lock error must name Cargo.lock, got: {err}"
    );
    let rep_no_lock = run_stack_use_check(&StackCheckOptions::for_repo(
        tmp_no_lock.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    ));
    assert_eq!(rep_no_lock.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        rep_no_lock.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        rep_no_lock
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::InvalidLockSchema
                && v.detail.contains("Cargo.lock")),
        "missing Cargo.lock must emit InvalidLockSchema, got: {:?}",
        rep_no_lock.violations
    );

    // 2. Duplicate `asupersync` versions in Cargo.lock (0.7.0 + transitive 0.6.2) must NOT be
    //    collapsed by name: offline check must emit DuplicateRuntimePackageId (INV-RT-1).
    let manifest_with_helper = r#"[package]
name = "fquarry-runtime"
version = "0.1.0"
edition = "2024"

[dependencies]
asupersync = { version = "=0.7.0", default-features = false, features = ["slim-runtime-profile", "process"] }
helper = "0.1.0"
"#;
    let dup_cargo_lock = r#"version = 4

[[package]]
name = "fquarry-runtime"
version = "0.1.0"
dependencies = [
 "asupersync 0.7.0",
 "helper",
]

[[package]]
name = "helper"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = [
 "asupersync 0.6.2",
]

[[package]]
name = "asupersync"
version = "0.7.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "asupersync"
version = "0.6.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
    let tmp_dup = stage_minimal_offline_workspace(
        Some(dup_cargo_lock),
        manifest_with_helper,
        &clean_stack_lock,
    );
    let rep_dup = run_stack_use_check(&StackCheckOptions::for_repo(
        tmp_dup.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    ));
    assert_eq!(rep_dup.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        rep_dup.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        rep_dup
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::DuplicateRuntimePackageId),
        "duplicate asupersync in Cargo.lock must emit DuplicateRuntimePackageId, got: {:?}",
        rep_dup.violations
    );
    assert_eq!(rep_dup.target_graphs[0].runtime_package_ids.len(), 2);

    // 3. Transitive banned crate (`fsqlite`) pulled only by external `helper` in Cargo.lock must
    //    be caught offline as BannedStackEdge (INV-SUB-1).
    let transitive_fsqlite_lock = r#"version = 4

[[package]]
name = "fquarry-runtime"
version = "0.1.0"
dependencies = [
 "asupersync",
 "helper",
]

[[package]]
name = "helper"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = [
 "fsqlite",
]

[[package]]
name = "fsqlite"
version = "0.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "asupersync"
version = "0.7.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
    let tmp_fsqlite = stage_minimal_offline_workspace(
        Some(transitive_fsqlite_lock),
        manifest_with_helper,
        &clean_stack_lock,
    );
    let rep_fsqlite = run_stack_use_check(&StackCheckOptions::for_repo(
        tmp_fsqlite.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    ));
    assert_eq!(rep_fsqlite.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        rep_fsqlite.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        rep_fsqlite
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::BannedStackEdge && v.detail.contains("fsqlite")),
        "transitive fsqlite in Cargo.lock must emit BannedStackEdge, got: {:?}",
        rep_fsqlite.violations
    );

    // 4. Banned `asupersync` feature (`sqlite`) activated ONLY in `[dev-dependencies]` must be
    //    captured offline and refused with BannedAsupersyncFeature.
    let dev_dep_sqlite_manifest = r#"[package]
name = "fquarry-runtime"
version = "0.1.0"
edition = "2024"

[dependencies]
asupersync = { version = "=0.7.0", default-features = false, features = ["slim-runtime-profile", "process"] }

[dev-dependencies]
asupersync = { version = "=0.7.0", default-features = false, features = ["sqlite"] }
"#;
    let clean_cargo_lock = r#"version = 4

[[package]]
name = "fquarry-runtime"
version = "0.1.0"
dependencies = [
 "asupersync",
]

[[package]]
name = "asupersync"
version = "0.7.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;
    let tmp_dev_sqlite = stage_minimal_offline_workspace(
        Some(clean_cargo_lock),
        dev_dep_sqlite_manifest,
        &clean_stack_lock,
    );
    let rep_dev_sqlite = run_stack_use_check(&StackCheckOptions::for_repo(
        tmp_dev_sqlite.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    ));
    assert_eq!(rep_dev_sqlite.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        rep_dev_sqlite.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        rep_dev_sqlite
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::BannedAsupersyncFeature
                && v.detail.contains("sqlite")),
        "dev-dependency asupersync sqlite feature must emit BannedAsupersyncFeature, got: {:?}",
        rep_dev_sqlite.violations
    );

    // 5. Stale Cargo.lock (manifest declares dependency absent from Cargo.lock) fails closed.
    let tmp_stale = stage_minimal_offline_workspace(
        Some(clean_cargo_lock),
        manifest_with_helper,
        &clean_stack_lock,
    );
    let stale_err = xtask::stack_use::extract_offline_workspace_graph(
        tmp_stale.path(),
        ClosureId::Main,
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
    )
    .expect_err("stale Cargo.lock missing declared dependency must fail closed");
    assert!(
        stale_err.contains("stale Cargo.lock"),
        "expected stale Cargo.lock diagnostic, got: {stale_err}"
    );

    // 6. Clean positive contrast: single resolved asupersync 0.7.0 passes offline.
    let tmp_clean = stage_minimal_offline_workspace(
        Some(clean_cargo_lock),
        clean_runtime_manifest,
        &clean_stack_lock,
    );
    let rep_clean = run_stack_use_check(&StackCheckOptions::for_repo(
        tmp_clean.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    ));
    assert_eq!(
        rep_clean.exit_code, EXIT_OK,
        "clean minimal offline workspace must pass: {:?}",
        rep_clean.violations
    );
    assert_eq!(
        rep_clean.target_graphs[0].runtime_package_ids,
        vec!["registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0".to_string()]
    );
}

#[test]
fn stack_use_refuses_missing_runner_identity_without_fabricating_placeholder() {
    let opts = StackCheckOptions::for_repo(
        repo_root(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        BTreeMap::new(),
    );
    assert!(
        opts.runner_kind_raw.is_empty(),
        "unset FQUARRY_RUNNER_KIND must not fabricate placeholder kind, got: `{}`",
        opts.runner_kind_raw
    );
    assert!(
        opts.runner_host.is_empty(),
        "unset FQUARRY_RUNNER_HOST must not fabricate placeholder host, got: `{}`",
        opts.runner_host
    );

    let report = run_stack_use_check(&opts);
    assert_eq!(report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        report.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::InvalidRunnerIdentity),
        "missing runner identity must fail with InvalidRunnerIdentity, got: {:?}",
        report.violations
    );
    assert!(
        report.target_graphs.is_empty(),
        "must never emit a TargetGraph carrying a fabricated runner receipt"
    );

    let receipt_err = xtask::stack_use::build_candidate_receipt_with_options(
        &opts,
        CandidateBuildStatus::Succeeded,
    )
    .expect_err("candidate receipt must refuse when runner identity is missing");
    assert!(
        receipt_err.contains("InvalidRunnerIdentity"),
        "expected InvalidRunnerIdentity in receipt refusal, got: {receipt_err}"
    );
}

#[test]
fn candidate_build_receipt_refuses_when_scope_check_fails_even_with_valid_stack_lock() {
    // Pollute env with a banned ambient build variable so `run_scope_check` fails
    // (`AmbientEnvBuildInput`, `FQUARRY-REF-534`) while `scope_report.evidence` is still `Some`
    // and `run_stack_use_check` alone passes on the live repo.
    let mut polluted_env = clean_env();
    polluted_env.insert("RUSTFLAGS".to_string(), "-C target-cpu=native".to_string());

    let opts = StackCheckOptions::for_repo(
        repo_root(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        polluted_env,
    );
    let stack_report = run_stack_use_check(&opts);
    assert_eq!(
        stack_report.exit_code, EXIT_OK,
        "stack check alone must pass so this test isolates failing scope_report: {:?}",
        stack_report.violations
    );

    let err = xtask::stack_use::build_candidate_receipt_with_options(
        &opts,
        CandidateBuildStatus::Succeeded,
    )
    .expect_err("build_candidate_receipt_with_options must refuse when run_scope_check fails");
    assert!(
        err.contains(xtask::scope::REFUSAL_SCOPE_DIVERGENCE)
            && err.contains("AmbientEnvBuildInput"),
        "expected failing scope check error citing FQUARRY-REF-534 and AmbientEnvBuildInput, got: {err}"
    );
}

#[test]
fn empty_or_whitespace_admission_witness_is_refused_and_never_sets_admitted_with_witness() {
    // 1. Empty and whitespace-only admission_witness are refused at lock validation.
    for blank in ["", "   ", "\t\n"] {
        let lock_toml =
            minimal_stack_lock_toml(Some(&format!("admission_witness = \"{blank}\"\n")));
        let errs = parse_and_validate_stack_lock(&lock_toml)
            .expect_err("empty/whitespace admission_witness must be refused");
        assert!(
            errs.iter()
                .any(|v| v.kind == StackViolationKind::InvalidLockSchema
                    && v.detail.contains("admission_witness")),
            "expected InvalidLockSchema for blank admission_witness `{blank:?}`, got: {errs:?}"
        );
    }

    // 2. Empty/whitespace call_site is also refused at lock validation.
    let blank_call_site = minimal_stack_lock_toml(None).replace(
        "call_site = \"crates/fquarry-runtime/src/lib.rs\"",
        "call_site = \"   \"",
    );
    let cs_errs = parse_and_validate_stack_lock(&blank_call_site)
        .expect_err("whitespace-only call_site must be refused");
    assert!(
        cs_errs
            .iter()
            .any(|v| v.kind == StackViolationKind::InvalidLockSchema
                && v.detail.contains("call_site")),
        "expected InvalidLockSchema for blank call_site, got: {cs_errs:?}"
    );

    // 3. Running `run_stack_use_check` on a lock with whitespace-only witness fails with exit 8
    //    and reports `CandidateOnly` (never `AdmittedWithWitness`).
    let clean_graph = ResolvedGraphInput {
        closure: ClosureId::Main,
        target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        lock_digest: Digest::of_bytes(b"lock"),
        nodes: vec![
            ResolvedGraphNode {
                id: "path+local/fquarry-runtime@0.1.0".to_string(),
                name: "fquarry-runtime".to_string(),
                version: "0.1.0".to_string(),
                source: None,
                checksum: None,
                features: vec![],
                dependencies: vec![
                    "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0"
                        .to_string(),
                ],
            },
            ResolvedGraphNode {
                id: "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0"
                    .to_string(),
                name: "asupersync".to_string(),
                version: "0.7.0".to_string(),
                source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
                checksum: None,
                features: vec![
                    "slim-runtime-profile".to_string(),
                    "process".to_string(),
                    "runtime-core".to_string(),
                    "native-runtime".to_string(),
                ],
                dependencies: vec![],
            },
        ],
    };

    let tmp = isolated_tempdir_outside_repo();
    fs::write(
        tmp.path().join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.100.0\"\ncomponents = [\"rustfmt\", \"clippy\"]\n",
    )
    .expect("write rust-toolchain.toml");

    let ws_lock_path = tmp.path().join("ws_witness.lock");
    fs::write(
        &ws_lock_path,
        minimal_stack_lock_toml(Some("admission_witness = \"   \"\n")),
    )
    .expect("write ws_witness.lock");
    let mut ws_opts = StackCheckOptions::for_repo(
        tmp.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    ws_opts.lock_path = ws_lock_path;
    ws_opts.graph_override = Some(clean_graph.clone());
    let ws_report = run_stack_use_check(&ws_opts);
    assert_eq!(ws_report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        ws_report.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert_eq!(
        ws_report.admission_state,
        StackAdmissionState::CandidateOnly
    );

    // 4. Even with a non-empty witness on every row, a failing check (e.g., banned fsqlite edge)
    //    must report `CandidateOnly`, never `AdmittedWithWitness`.
    let valid_witness_lock_path = tmp.path().join("valid_witness.lock");
    fs::write(
        &valid_witness_lock_path,
        minimal_stack_lock_toml(Some("admission_witness = \"receipt:bd066-witness-01\"\n")),
    )
    .expect("write valid_witness.lock");
    let mut failing_graph = clean_graph.clone();
    failing_graph.nodes.push(ResolvedGraphNode {
        id: "registry+https://github.com/rust-lang/crates.io-index#fsqlite@0.5.1".to_string(),
        name: "fsqlite".to_string(),
        version: "0.5.1".to_string(),
        source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
        checksum: None,
        features: vec![],
        dependencies: vec![],
    });
    let mut fail_opts = StackCheckOptions::for_repo(
        tmp.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    fail_opts.lock_path = valid_witness_lock_path.clone();
    fail_opts.graph_override = Some(failing_graph);
    let fail_report = run_stack_use_check(&fail_opts);
    assert_eq!(fail_report.exit_code, EXIT_VERIFY_FAILURE);
    assert!(
        fail_report
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::BannedStackEdge)
    );
    assert_eq!(
        fail_report.admission_state,
        StackAdmissionState::CandidateOnly,
        "failing stack check must never report AdmittedWithWitness"
    );

    // 5. Positive contrast: passing check with non-empty witness on every row reports AdmittedWithWitness.
    let mut pass_opts = StackCheckOptions::for_repo(
        tmp.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    pass_opts.lock_path = valid_witness_lock_path;
    pass_opts.graph_override = Some(clean_graph);
    let pass_report = run_stack_use_check(&pass_opts);
    assert_eq!(
        pass_report.exit_code, EXIT_OK,
        "passing lock with valid witness must exit 0: {:?}",
        pass_report.violations
    );
    assert_eq!(
        pass_report.admission_state,
        StackAdmissionState::AdmittedWithWitness
    );
}
