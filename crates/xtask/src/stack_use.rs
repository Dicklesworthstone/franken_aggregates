//! BD-001.02 — Candidate stack lock (`franken-stack.lock`), `TargetGraph` extraction,
//! `xtask check-stack-use` (G-SUB-1), candidate build receipt model, and frozen
//! negative controls (plan §35.4–§35.7, §40.5, Appendix F.1).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::canonical::{Digest, canonical_json_digest, to_canonical_json_bytes};
use crate::scope::{
    CleanBuildManifest, ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, PathDigest, ProducerVerdict,
    RunnerKind, RunnerReceipt, ScopeCheckOptions, TargetTriple, ToolchainDigest,
    find_github_workflows_paths, read_and_validate_toolchain, run_scope_check,
    validate_runner_identity,
};

/// Plan §35.6 refusal code for stack pin, feature union, or runtime witness failure.
pub const REFUSAL_STACK_USE_FAILED: &str = "FQUARRY-REF-530";
/// Plan §35.6 next action for `FQUARRY-REF-530`.
pub const NEXT_ACTION_STACK_USE_FAILED: &str = "fquarry doctor --json";
/// Current schema version for `franken-stack.lock`.
pub const STACK_LOCK_SCHEMA_VERSION: &str = "fquarry.stack_lock.v1";

/// Expected BLAKE3-256 digest of the pinned Franken-suite root `LICENSE` bytes (App. F.1).
pub const SUITE_LICENSE_BLAKE3: &str =
    "1a54e7681c481b4eeeb3f5c324ff4229036e9480b6822ed3b3f310602ece6d7d";

/// Verified BLAKE3-256 digest of `blake3 =1.8.8`'s `LICENSE_CC0` (CC0-1.0, no rider; BD-017).
pub const BLAKE3_CC0_LICENSE_BLAKE3: &str =
    "b7a6a1ef44aa3647db780392b4fa023c613fd9fa482678bb7a729e5fe385ca00";

/// Verified BLAKE3-256 digest of `sha2 =0.10.9`'s `LICENSE-MIT` (MIT OR Apache-2.0, no rider; BD-019.01).
pub const SHA2_MIT_LICENSE_BLAKE3: &str =
    "432c228268bdb80713bd4274eeba18b3cae84ee367505915e67f800c68be5fa0";

/// Verified BLAKE3-256 digest of `ed25519-dalek =2.2.0`'s `LICENSE` (BSD-3-Clause, no rider; BD-019.01).
pub const ED25519_DALEK_BSD3_LICENSE_BLAKE3: &str =
    "34d2b5e4af35ec357da5ec0dadf5c8c5eb87b52be8a9e4c49651c9abee836950";

/// Features banned from `asupersync` in the `main` closure profile (§35.4).
pub const BANNED_ASUPERSYNC_FEATURES: &[&str] = &[
    "sqlite",
    "service-protocols",
    "simd-intrinsics",
    "nightly-outcome-try",
    "default",
    "full-runtime",
    "ci-cross-platform",
];

/// Permitted features in the `main` `asupersync =0.7.0` slim+process profile (§35.4, E508).
pub const ALLOWED_ASUPERSYNC_SLIM_FEATURES: &[&str] = &[
    "slim-runtime-profile",
    "process",
    "runtime-core",
    "native-runtime",
];

/// Sampled `asupersync v0.7.0` feature names (from `asupersync/Cargo.toml@d6364ac47`) for
/// property-test generation (AC #4).
pub const ASUPERSYNC_V070_FEATURES: &[&str] = &[
    "slim-runtime-profile",
    "process",
    "runtime-core",
    "native-runtime",
    "sqlite",
    "service-protocols",
    "simd-intrinsics",
    "nightly-outcome-try",
    "default",
    "proc-macros",
    "http2-streaming",
    "messaging-fabric",
    "waker-profiling",
    "runtime-metrics",
    "deterministic-mode",
    "desktop-runtime-profile",
    "test-internals",
    "compression",
    "zstd",
    "cli",
    "postgres",
    "mysql",
    "quic",
    "http3",
    "kafka",
    "ci-cross-platform",
    "fuzz",
];

/// Ordered IDs of the 6 BD-001.02 negative controls (AC #5).
pub const STACK_NEGATIVE_CONTROL_IDS: &[&str] = &[
    "NC1_transitive_sqlite",
    "NC2_duplicate_asupersync",
    "NC3_short_or_head_commit",
    "NC4_unreachable_checked_pin",
    "NC5_fsqlite_in_main",
    "NC6_feature_union_digest_drift",
];

/// Full 40-hex Git commit ID newtype (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommitId(pub String);

/// Repository reference locator (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RepoRef(pub String);

/// Repo or registry locator (§35.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RepoOrRegistryLocator(pub String);

/// Full 40-hex commit or exact pinned crate version (`=X.Y.Z`) (§35.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FullCommitOrVersion(pub String);

/// Consumer package or module identifier (§35.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConsumerId(pub String);

/// Admitted use-scope description (§35.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct UseScopeRef(pub String);

/// Normal call-site source locator (§35.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SourceLocator(pub String);

/// Admission witness receipt reference (§35.4; `None` until BD-066).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ReceiptRef(pub String);

/// Exact §40.5 `EvidenceStatus` mirror (BD-001.02 AC #11; BD-015 decodes the same four variants).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EvidenceStatus {
    CheckedAtPinnedSource {
        pin: CommitId,
        #[serde(default)]
        archive: Option<Digest>,
    },
    ObservedWorkingTree {
        repo: RepoRef,
        tree: Digest,
    },
    ReportedInCompanion {
        doc: PathDigest,
    },
    NotReproducedHere {
        why: String,
    },
}

/// Dependency posture (§35.4, verbatim enum variants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Posture {
    Consume,
    Lift,
    Data,
    Worker,
    Oracle,
    Pattern,
}

impl fmt::Display for Posture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Consume => "Consume",
            Self::Lift => "Lift",
            Self::Data => "Data",
            Self::Worker => "Worker",
            Self::Oracle => "Oracle",
            Self::Pattern => "Pattern",
        };
        f.write_str(s)
    }
}

/// GATE-STACK-USE-01 row class for BD-066 (§35.7 DESIGN).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RowClass {
    Required,
    Optional,
}

/// Fallback disposition carrying row class (`Required` vs `Optional`, §35.7 DESIGN).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DispositionRef {
    pub row_class: RowClass,
    pub fallback: String,
    #[serde(default)]
    pub kill_ref: Option<String>,
}

/// Pinned source identity (§35.4, verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcePin {
    pub locator: RepoOrRegistryLocator,
    pub commit_or_version: FullCommitOrVersion,
    #[serde(default)]
    pub archive_bundle: Option<Digest>,
    pub evidence_status: EvidenceStatus,
}

/// Per-target resolved dependency graph and feature union (§35.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetGraph {
    pub target: TargetTriple,
    pub toolchain: ToolchainDigest,
    pub runner: RunnerReceipt,
    pub lock_digest: Digest,
    pub graph_digest: Digest,
    pub runtime_package_ids: Vec<String>,
    pub feature_union: BTreeMap<String, Vec<String>>,
    pub feature_union_digest: Digest,
    #[serde(default)]
    pub exceptions: Vec<String>,
}

/// Single stack use record persisted in `franken-stack.lock` (§35.4, verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackUseRecord {
    pub consumer: ConsumerId,
    pub posture: Posture,
    pub closure: ClosureId,
    pub pin: SourcePin,
    #[serde(default)]
    pub plan_evidence_bundle: Option<Digest>,
    pub source_digest: Digest,
    pub licence_digest: Digest,
    pub use_scope: UseScopeRef,
    #[serde(default)]
    pub targets: Vec<TargetGraph>,
    #[serde(default)]
    pub call_site: Option<SourceLocator>,
    #[serde(default)]
    pub admission_witness: Option<ReceiptRef>,
    pub fallback: DispositionRef,
}

/// Top-level `franken-stack.lock` schema.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackLockFile {
    pub schema_version: String,
    pub records: Vec<StackUseRecord>,
}

/// Single package node in a resolved Cargo dependency graph (live metadata or synthetic test input).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedGraphNode {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
}

/// Platform-resolved dependency graph input for `TargetGraph` extraction and `check-stack-use`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolvedGraphInput {
    pub closure: ClosureId,
    pub target: TargetTriple,
    pub lock_digest: Digest,
    pub nodes: Vec<ResolvedGraphNode>,
}

/// Candidate build outcome recorded for BD-066 without claiming admission (§35.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CandidateBuildStatus {
    Succeeded,
    Failed { reason: String },
    PendingRunnerBuild { why: String },
}

/// Per-target candidate build receipt handed off to BD-066 (§35.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateBuildReceipt {
    pub target: TargetTriple,
    pub profile: String,
    pub toolchain: ToolchainDigest,
    pub runner: RunnerReceipt,
    pub build_manifest: CleanBuildManifest,
    pub target_graph: TargetGraph,
    pub status: CandidateBuildStatus,
    pub admitted: bool,
}

/// Evaluation envelope around `CandidateBuildReceipt`: exits 0 ONLY on `Succeeded`;
/// fails with `FQUARRY-REF-530` (exit 8) and explicit violations on `Failed` or `PendingRunnerBuild`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateBuildReport {
    pub verdict: ProducerVerdict,
    pub refusal_code: Option<String>,
    pub exit_code: i32,
    pub next_action: Option<String>,
    pub violations: Vec<StackViolation>,
    pub receipt: CandidateBuildReceipt,
}

/// Explicit admission state reported by `xtask check-stack-use` (G-SUB-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StackAdmissionState {
    CandidateOnly,
    AdmittedWithWitness,
}

/// Structured violation category mapped to `FQUARRY-REF-530` (exit 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StackViolationKind {
    InvalidLockSchema,
    DuplicateStackUseRow,
    ShortOrHeadCommitPin,
    UnreachablePinMarkedChecked,
    WorkingTreePinDisallowed,
    BannedAsupersyncFeature,
    DuplicateRuntimePackageId,
    MissingRuntimePackageId,
    BannedStackEdge,
    FeatureUnionDigestDrift,
    InvalidRunnerIdentity,
    GithubWorkflowsPathDetected,
    MissingRequiredM0Row,
    CandidateBuildFailed,
    CandidateBuildPending,
}

/// Concrete stack-use check violation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackViolation {
    pub kind: StackViolationKind,
    pub detail: String,
}

impl StackViolation {
    pub fn new(kind: StackViolationKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

/// Full output of `xtask check-stack-use`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackCheckReport {
    pub verdict: ProducerVerdict,
    pub admission_state: StackAdmissionState,
    pub refusal_code: Option<String>,
    pub exit_code: i32,
    pub next_action: Option<String>,
    pub lock_digest: Digest,
    pub target_graphs: Vec<TargetGraph>,
    pub violations: Vec<StackViolation>,
}

/// Frozen negative-control fixture specification (`NC1`..`NC6`, BD-001.02 AC #5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StackNegativeControlSpec {
    pub control_id: String,
    pub description: String,
    pub expected_refusal: String,
    pub expected_exit: i32,
    pub expected_violation: StackViolationKind,
    pub lock_file: String,
    #[serde(default)]
    pub graph_file: Option<String>,
}

/// Execution output for one negative control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackNegativeControlExecution {
    pub control_id: String,
    pub description: String,
    pub fixture_digest: Digest,
    pub expected_violation: StackViolationKind,
    pub passed: bool,
    pub report: StackCheckReport,
}

/// Options for running `xtask check-stack-use`.
#[derive(Clone, Debug)]
pub struct StackCheckOptions {
    pub root: PathBuf,
    pub lock_path: PathBuf,
    pub target: TargetTriple,
    pub runner_kind_raw: String,
    pub runner_host: String,
    pub env_map: BTreeMap<String, String>,
    pub graph_override: Option<ResolvedGraphInput>,
    pub metadata_json_path: Option<PathBuf>,
    pub allow_fallback_nightly: bool,
}

impl StackCheckOptions {
    /// Construct default options for checking the repository root and `franken-stack.lock`.
    pub fn for_repo(
        root: PathBuf,
        target: TargetTriple,
        env_map: BTreeMap<String, String>,
    ) -> Self {
        let runner_kind_raw = env_map
            .get("FQUARRY_RUNNER_KIND")
            .cloned()
            .unwrap_or_else(|| "RchWorker".to_string());
        let runner_host = env_map
            .get("FQUARRY_RUNNER_HOST")
            .cloned()
            .unwrap_or_else(|| "rch-stack-check-01".to_string());
        let lock_path = root.join("franken-stack.lock");
        Self {
            root,
            lock_path,
            target,
            runner_kind_raw,
            runner_host,
            env_map,
            graph_override: None,
            metadata_json_path: None,
            allow_fallback_nightly: false,
        }
    }
}

/// Check whether `s` is a valid full 40-character lowercase hexadecimal Git commit SHA.
pub fn is_full_40_hex_commit(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Check whether `s` is a valid 64-character lowercase hexadecimal immutable package checksum
/// (e.g. `Cargo.lock` SHA-256 checksum for a crates.io registry source, plan §35.4).
pub fn is_immutable_64_hex_checksum(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Check whether `s` is an exact Cargo version pin `=MAJOR.MINOR.PATCH` (with optional pre-release).
pub fn is_exact_semver_pin(s: &str) -> bool {
    let Some(ver) = s.strip_prefix('=') else {
        return false;
    };
    let core = ver.split('-').next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Check whether a `RepoOrRegistryLocator` denotes a reachable remote (HTTPS/registry/SSH) rather
/// than a local-only or unpushed path.
pub fn is_remote_reachable_locator(locator: &str) -> bool {
    let trimmed = locator.trim();
    trimmed.starts_with("https://")
        || trimmed.starts_with("registry+https://")
        || trimmed.starts_with("git+https://")
}

/// Strictly parse and validate `franken-stack.lock` (schema, 4-variant `EvidenceStatus`, full
/// commits / exact versions, pin reachability, duplicate rows, and required M0 row presence).
pub fn parse_and_validate_stack_lock(
    toml_text: &str,
) -> Result<StackLockFile, Vec<StackViolation>> {
    let lock: StackLockFile = toml::from_str(toml_text).map_err(|e| {
        vec![StackViolation::new(
            StackViolationKind::InvalidLockSchema,
            format!("franken-stack.lock parse/schema failure: {e}"),
        )]
    })?;

    let mut violations = Vec::new();
    validate_stack_lock(&lock, &mut violations);
    if violations.is_empty() {
        Ok(lock)
    } else {
        Err(violations)
    }
}

/// Validate all structural and INV-SUB-4 invariants on a parsed `StackLockFile`.
pub fn validate_stack_lock(lock: &StackLockFile, violations: &mut Vec<StackViolation>) {
    if lock.schema_version != STACK_LOCK_SCHEMA_VERSION {
        violations.push(StackViolation::new(
            StackViolationKind::InvalidLockSchema,
            format!(
                "unsupported franken-stack.lock schema_version `{}` (expected `{STACK_LOCK_SCHEMA_VERSION}`)",
                lock.schema_version
            ),
        ));
    }

    if lock.records.is_empty() {
        violations.push(StackViolation::new(
            StackViolationKind::InvalidLockSchema,
            "franken-stack.lock must contain at least one StackUseRecord",
        ));
    }

    let mut seen_keys: BTreeSet<(String, Posture, ClosureId, String)> = BTreeSet::new();
    let mut has_required_asupersync = false;

    for (idx, rec) in lock.records.iter().enumerate() {
        let row_label = format!(
            "record[{idx}] (consumer=`{}`, posture={}, closure={})",
            rec.consumer.0, rec.posture, rec.closure
        );

        if rec.consumer.0.trim().is_empty() || rec.use_scope.0.trim().is_empty() {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("{row_label}: consumer and use_scope must be non-empty"),
            ));
        }
        if rec.fallback.fallback.trim().is_empty() {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("{row_label}: fallback disposition text must be non-empty"),
            ));
        }

        let dup_key = (
            rec.consumer.0.clone(),
            rec.posture,
            rec.closure,
            rec.use_scope.0.clone(),
        );
        if !seen_keys.insert(dup_key) {
            violations.push(StackViolation::new(
                StackViolationKind::DuplicateStackUseRow,
                format!("{row_label}: duplicate (consumer, posture, closure, use_scope) row"),
            ));
        }

        // Pin format: never short commit or HEAD/branch-tracking ref (INV-SUB-4).
        let cov = rec.pin.commit_or_version.0.trim();
        let valid_cov = is_full_40_hex_commit(cov) || is_exact_semver_pin(cov);
        if !valid_cov {
            violations.push(StackViolation::new(
                StackViolationKind::ShortOrHeadCommitPin,
                format!(
                    "{row_label}: commit_or_version `{cov}` must be a full 40-hex commit or exact `=X.Y.Z` pin (never short commit or HEAD)"
                ),
            ));
        }

        // Banned crates in locator / use_scope.
        let locator_lower = rec.pin.locator.0.to_ascii_lowercase();
        let scope_lower = rec.use_scope.0.to_ascii_lowercase();
        if contains_globally_banned_crate(&locator_lower)
            || contains_globally_banned_crate(&scope_lower)
        {
            violations.push(StackViolation::new(
                StackViolationKind::BannedStackEdge,
                format!("{row_label}: references globally unadmitted crate (`frankensearch` / `frankengraphdb`)"),
            ));
        }
        if rec.closure == ClosureId::Main
            && rec.posture == Posture::Consume
            && is_banned_main_consume(&locator_lower, &scope_lower)
        {
            violations.push(StackViolation::new(
                StackViolationKind::BannedStackEdge,
                format!(
                    "{row_label}: INV-SUB-1 forbids Consume posture for FA, FrankenSim, or fsqlite in main"
                ),
            ));
        }

        // EvidenceStatus validation (INV-SUB-4, INV-VERIFY-8).
        match &rec.pin.evidence_status {
            EvidenceStatus::CheckedAtPinnedSource { pin, archive } => {
                let is_registry = rec.pin.locator.0.trim().starts_with("registry+");
                let valid_pin = is_full_40_hex_commit(&pin.0)
                    || (is_registry && is_immutable_64_hex_checksum(&pin.0));
                if !valid_pin {
                    violations.push(StackViolation::new(
                        StackViolationKind::ShortOrHeadCommitPin,
                        format!(
                            "{row_label}: CheckedAtPinnedSource.pin `{}` must be a full 40-hex commit (or 64-hex immutable registry package checksum)",
                            pin.0
                        ),
                    ));
                }
                if let (Some(status_arch), Some(pin_arch)) = (archive, rec.pin.archive_bundle)
                    && status_arch != &pin_arch
                {
                    violations.push(StackViolation::new(
                        StackViolationKind::UnreachablePinMarkedChecked,
                        format!(
                            "{row_label}: archive digest mismatch between SourcePin.archive_bundle ({pin_arch}) and EvidenceStatus.archive ({status_arch})"
                        ),
                    ));
                }
                let has_remote = is_remote_reachable_locator(&rec.pin.locator.0);
                let has_archive = rec.pin.archive_bundle.is_some() || archive.is_some();
                if !has_remote && !has_archive {
                    violations.push(StackViolation::new(
                        StackViolationKind::UnreachablePinMarkedChecked,
                        format!(
                            "{row_label}: pin `{}` has neither reachable remote locator nor archive_bundle digest, cannot be marked CheckedAtPinnedSource (INV-SUB-4)",
                            rec.pin.locator.0
                        ),
                    ));
                }
            }
            EvidenceStatus::ObservedWorkingTree { repo, .. } => {
                if repo.0.trim().is_empty() {
                    violations.push(StackViolation::new(
                        StackViolationKind::InvalidLockSchema,
                        format!("{row_label}: ObservedWorkingTree.repo must not be empty"),
                    ));
                }
                if rec.fallback.row_class == RowClass::Required {
                    violations.push(StackViolation::new(
                        StackViolationKind::WorkingTreePinDisallowed,
                        format!(
                            "{row_label}: Required row cannot rely on ObservedWorkingTree (ADR-VERIFY-03, INV-VERIFY-8)"
                        ),
                    ));
                }
            }
            EvidenceStatus::ReportedInCompanion { doc } => {
                if doc.path.trim().is_empty() {
                    violations.push(StackViolation::new(
                        StackViolationKind::InvalidLockSchema,
                        format!("{row_label}: ReportedInCompanion.doc.path must not be empty"),
                    ));
                }
            }
            EvidenceStatus::NotReproducedHere { why } => {
                if why.trim().is_empty() {
                    violations.push(StackViolation::new(
                        StackViolationKind::InvalidLockSchema,
                        format!("{row_label}: NotReproducedHere.why must not be empty"),
                    ));
                }
            }
        }

        // Validate embedded TargetGraph runners if present.
        for tg in &rec.targets {
            let mut scope_viols = Vec::new();
            let empty_env = BTreeMap::new();
            let kind_str = match tg.runner.kind {
                RunnerKind::RchWorker => "RchWorker",
                RunnerKind::DsrHost => "DsrHost",
            };
            let _ =
                validate_runner_identity(kind_str, &tg.runner.host, &empty_env, &mut scope_viols);
            for sv in scope_viols {
                violations.push(StackViolation::new(
                    StackViolationKind::InvalidRunnerIdentity,
                    format!("{row_label} target `{}`: {}", tg.target.0, sv.detail),
                ));
            }
        }

        if rec.closure == ClosureId::Main
            && rec.posture == Posture::Consume
            && rec.consumer.0 == "fquarry-runtime"
            && rec.fallback.row_class == RowClass::Required
            && locator_lower.contains("asupersync")
        {
            has_required_asupersync = true;
        }
    }

    if !has_required_asupersync {
        violations.push(StackViolation::new(
            StackViolationKind::MissingRequiredM0Row,
            "franken-stack.lock must declare the Required M0 `asupersync` Consume row for `fquarry-runtime` in `main` (§35.7)",
        ));
    }
}

/// Parse real `cargo metadata --format-version 1` JSON into a platform-resolved `ResolvedGraphInput`.
pub fn parse_cargo_metadata_json(
    metadata_json: &str,
    closure: ClosureId,
    target: TargetTriple,
    lock_digest: Digest,
) -> Result<ResolvedGraphInput, String> {
    let root: Value = serde_json::from_str(metadata_json)
        .map_err(|e| format!("invalid cargo metadata JSON: {e}"))?;
    let packages = root
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "cargo metadata JSON missing `packages` array".to_string())?;
    let resolve_nodes = root
        .get("resolve")
        .and_then(|r| r.get("nodes"))
        .and_then(Value::as_array)
        .ok_or_else(|| "cargo metadata JSON missing `resolve.nodes` array".to_string())?;

    let mut pkg_meta: BTreeMap<String, (String, String, Option<String>)> = BTreeMap::new();
    for pkg in packages {
        let Some(id) = pkg.get("id").and_then(Value::as_str) else {
            continue;
        };
        let name = pkg
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let version = pkg
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let source = pkg
            .get("source")
            .and_then(Value::as_str)
            .map(ToString::to_string);
        pkg_meta.insert(id.to_string(), (name, version, source));
    }

    let mut nodes = Vec::with_capacity(resolve_nodes.len());
    for rn in resolve_nodes {
        let Some(id) = rn.get("id").and_then(Value::as_str) else {
            continue;
        };
        let (name, version, source) = pkg_meta
            .get(id)
            .cloned()
            .unwrap_or_else(|| (id.to_string(), String::new(), None));
        let features: Vec<String> = rn
            .get("features")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToString::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let dependencies: Vec<String> = rn
            .get("dependencies")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(ToString::to_string)
                    .collect()
            })
            .unwrap_or_default();
        nodes.push(ResolvedGraphNode {
            id: id.to_string(),
            name,
            version,
            source,
            features,
            dependencies,
        });
    }

    Ok(ResolvedGraphInput {
        closure,
        target,
        lock_digest,
        nodes,
    })
}

/// Compute the deterministic BLAKE3 digest of a closure's `Cargo.lock` (or domain-separated
/// digest of its `Cargo.toml` when `Cargo.lock` has not yet been generated).
pub fn compute_cargo_lock_digest(root: &Path, closure: ClosureId) -> Result<Digest, String> {
    let closure_dir = if closure == ClosureId::Main {
        root.to_path_buf()
    } else {
        root.join(closure.rel_dir())
    };
    let lock_path = closure_dir.join("Cargo.lock");
    if lock_path.exists() {
        let bytes = fs::read(&lock_path)
            .map_err(|e| format!("cannot read `{}`: {e}", lock_path.display()))?;
        Ok(Digest::of_bytes(&bytes))
    } else {
        let ws_manifest_path = closure_dir.join("Cargo.toml");
        let ws_bytes = fs::read(&ws_manifest_path)
            .map_err(|e| format!("cannot read `{}`: {e}", ws_manifest_path.display()))?;
        Ok(Digest::of_domain_bytes(
            "fquarry.cargo_lock.absent",
            &ws_bytes,
        ))
    }
}

/// Extract an offline deterministic `ResolvedGraphInput` from a workspace's `Cargo.toml` manifests
/// and `Cargo.lock` (expanding `asupersync` v0.7.0 `slim-runtime-profile` -> `runtime-core` +
/// `native-runtime`, E508).
pub fn extract_offline_workspace_graph(
    root: &Path,
    closure: ClosureId,
    target: TargetTriple,
) -> Result<ResolvedGraphInput, String> {
    let closure_dir = if closure == ClosureId::Main {
        root.to_path_buf()
    } else {
        root.join(closure.rel_dir())
    };
    let ws_manifest_path = closure_dir.join("Cargo.toml");
    let ws_text = fs::read_to_string(&ws_manifest_path)
        .map_err(|e| format!("cannot read `{}`: {e}", ws_manifest_path.display()))?;
    let ws_doc: toml::Value = toml::from_str(&ws_text)
        .map_err(|e| format!("invalid TOML in `{}`: {e}", ws_manifest_path.display()))?;

    let lock_digest = compute_cargo_lock_digest(root, closure)?;

    let mut member_dirs = Vec::new();
    if let Some(members) = ws_doc
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
    {
        for m in members {
            if let Some(rel) = m.as_str() {
                member_dirs.push(closure_dir.join(rel));
            }
        }
    }
    if ws_doc.get("package").is_some() {
        member_dirs.push(closure_dir.clone());
    }

    let mut nodes_by_id: BTreeMap<String, ResolvedGraphNode> = BTreeMap::new();
    let mut dep_features: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut dep_versions: BTreeMap<String, String> = BTreeMap::new();

    // Parse workspace dependencies for default version info.
    if let Some(ws_deps) = ws_doc
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(toml::Value::as_table)
    {
        collect_manifest_dep_entries(ws_deps, &mut dep_versions, &mut dep_features, None);
    }

    for member_dir in member_dirs {
        let mf = member_dir.join("Cargo.toml");
        if !mf.exists() {
            continue;
        }
        let mtext =
            fs::read_to_string(&mf).map_err(|e| format!("cannot read `{}`: {e}", mf.display()))?;
        let mdoc: toml::Value = toml::from_str(&mtext)
            .map_err(|e| format!("invalid TOML in `{}`: {e}", mf.display()))?;
        let Some(pkg) = mdoc.get("package").and_then(toml::Value::as_table) else {
            continue;
        };
        let name = pkg
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or("")
            .to_string();
        let version = pkg
            .get("version")
            .and_then(toml::Value::as_str)
            .unwrap_or("0.1.0")
            .to_string();
        let pkg_id = format!("path+local/{name}@{version}");
        let mut deps = Vec::new();
        for section in ["dependencies", "build-dependencies"] {
            if let Some(tbl) = mdoc.get(section).and_then(toml::Value::as_table) {
                collect_manifest_dep_entries(
                    tbl,
                    &mut dep_versions,
                    &mut dep_features,
                    Some(&mut deps),
                );
            }
        }
        if let Some(targets) = mdoc.get("target").and_then(toml::Value::as_table) {
            for cfg_val in targets.values() {
                if let Some(cfg_tbl) = cfg_val.as_table() {
                    for section in ["dependencies", "build-dependencies"] {
                        if let Some(tbl) = cfg_tbl.get(section).and_then(toml::Value::as_table) {
                            collect_manifest_dep_entries(
                                tbl,
                                &mut dep_versions,
                                &mut dep_features,
                                Some(&mut deps),
                            );
                        }
                    }
                }
            }
        }
        deps.sort();
        deps.dedup();
        nodes_by_id.insert(
            pkg_id.clone(),
            ResolvedGraphNode {
                id: pkg_id,
                name,
                version,
                source: None,
                features: Vec::new(),
                dependencies: deps,
            },
        );
    }

    // Materialize external dependency nodes from collected dependencies.
    for (crate_name, feat_set) in dep_features {
        let already_local = nodes_by_id.values().any(|n| n.name == crate_name);
        if already_local {
            continue;
        }
        let ver = dep_versions
            .get(&crate_name)
            .cloned()
            .unwrap_or_else(|| "0.0.0".to_string());
        let mut expanded = feat_set;
        if crate_name == "asupersync" && expanded.contains("slim-runtime-profile") {
            // Plan §35.4 FACT (E508): slim-runtime-profile at v0.7.0 selects runtime-core + native-runtime.
            expanded.insert("runtime-core".to_string());
            expanded.insert("native-runtime".to_string());
        }
        let id = format!("registry+crates.io/{crate_name}@{ver}");
        nodes_by_id.insert(
            id.clone(),
            ResolvedGraphNode {
                id,
                name: crate_name,
                version: ver,
                source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
                features: expanded.into_iter().collect(),
                dependencies: Vec::new(),
            },
        );
    }

    Ok(ResolvedGraphInput {
        closure,
        target,
        lock_digest,
        nodes: nodes_by_id.into_values().collect(),
    })
}

fn collect_manifest_dep_entries(
    tbl: &toml::map::Map<String, toml::Value>,
    versions: &mut BTreeMap<String, String>,
    features_map: &mut BTreeMap<String, BTreeSet<String>>,
    mut dep_ids_out: Option<&mut Vec<String>>,
) {
    for (key, val) in tbl {
        let mut crate_name = key.clone();
        let mut default_features = true;
        let mut explicit_features = Vec::new();
        let mut version_opt: Option<String> = None;

        if let Some(ver_str) = val.as_str() {
            version_opt = Some(ver_str.trim_start_matches('=').to_string());
        } else if let Some(dt) = val.as_table() {
            if let Some(pkg) = dt.get("package").and_then(toml::Value::as_str) {
                crate_name = pkg.to_string();
            }
            if let Some(ver_str) = dt.get("version").and_then(toml::Value::as_str) {
                version_opt = Some(ver_str.trim_start_matches('=').to_string());
            }
            if let Some(df) = dt
                .get("default-features")
                .or_else(|| dt.get("default_features"))
                .and_then(toml::Value::as_bool)
            {
                default_features = df;
            }
            if let Some(farr) = dt.get("features").and_then(toml::Value::as_array) {
                for item in farr {
                    if let Some(s) = item.as_str() {
                        explicit_features.push(s.to_string());
                    }
                }
            }
            // Workspace inheritance (`foo.workspace = true`) inherits defaults from workspace table.
            if dt.get("workspace").and_then(toml::Value::as_bool) == Some(true)
                && dt.get("default-features").is_none()
                && dt.get("default_features").is_none()
            {
                default_features = false;
            }
        }

        if let Some(v) = version_opt {
            versions.insert(crate_name.clone(), v);
        }
        let entry = features_map.entry(crate_name.clone()).or_default();
        if default_features {
            entry.insert("default".to_string());
        }
        for f in explicit_features {
            entry.insert(f);
        }
        if let Some(out) = dep_ids_out.as_deref_mut() {
            out.push(crate_name);
        }
    }
}

/// Deterministically extract a canonical `TargetGraph` from `ResolvedGraphInput`.
///
/// Pure function of the resolved nodes, lock digest, toolchain, and runner: invariant under
/// arbitrary reordering of nodes, dependencies, or feature lists.
pub fn extract_target_graph(
    input: &ResolvedGraphInput,
    toolchain: ToolchainDigest,
    runner: RunnerReceipt,
) -> Result<TargetGraph, String> {
    #[derive(Serialize)]
    struct CanonicalNode {
        id: String,
        name: String,
        version: String,
        source: Option<String>,
        features: Vec<String>,
        dependencies: Vec<String>,
    }

    let mut canonical_nodes: Vec<CanonicalNode> = input
        .nodes
        .iter()
        .map(|n| {
            let mut features = n.features.clone();
            features.sort();
            features.dedup();
            let mut dependencies = n.dependencies.clone();
            dependencies.sort();
            dependencies.dedup();
            CanonicalNode {
                id: n.id.clone(),
                name: n.name.clone(),
                version: n.version.clone(),
                source: n.source.clone(),
                features,
                dependencies,
            }
        })
        .collect();

    canonical_nodes.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.version.cmp(&b.version))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut feature_sets: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut runtime_ids: BTreeSet<String> = BTreeSet::new();

    for node in &canonical_nodes {
        let entry = feature_sets.entry(node.name.clone()).or_default();
        for f in &node.features {
            entry.insert(f.clone());
        }
        if node.name == "asupersync" {
            runtime_ids.insert(node.id.clone());
        }
    }

    let feature_union: BTreeMap<String, Vec<String>> = feature_sets
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect();

    let graph_payload = to_canonical_json_bytes(&canonical_nodes)?;
    let graph_digest = Digest::of_domain_bytes("fquarry.target_graph.v1", &graph_payload);
    let feature_union_digest = canonical_json_digest(&feature_union)?;

    Ok(TargetGraph {
        target: input.target.clone(),
        toolchain,
        runner,
        lock_digest: input.lock_digest,
        graph_digest,
        runtime_package_ids: runtime_ids.into_iter().collect(),
        feature_union,
        feature_union_digest,
        exceptions: Vec::new(),
    })
}

/// Validate a resolved dependency graph against INV-RT-1, INV-SUB-1, §35.4 feature bans, and
/// `franken-stack.lock` target-graph digests.
pub fn validate_resolved_graph(
    lock: &StackLockFile,
    input: &ResolvedGraphInput,
    target_graph: &TargetGraph,
    require_asupersync_present: bool,
    violations: &mut Vec<StackViolation>,
) {
    // 1. One runtime package ID per target in `main` (INV-RT-1).
    if input.closure == ClosureId::Main {
        if target_graph.runtime_package_ids.len() > 1 {
            violations.push(StackViolation::new(
                StackViolationKind::DuplicateRuntimePackageId,
                format!(
                    "INV-RT-1 violation on `{}`: main resolved {} `asupersync` package IDs ({:?}); exactly 1 allowed",
                    input.target.0,
                    target_graph.runtime_package_ids.len(),
                    target_graph.runtime_package_ids
                ),
            ));
        } else if require_asupersync_present && target_graph.runtime_package_ids.is_empty() {
            violations.push(StackViolation::new(
                StackViolationKind::MissingRuntimePackageId,
                format!(
                    "INV-RT-1 violation on `{}`: main candidate graph resolved 0 `asupersync` package IDs",
                    input.target.0
                ),
            ));
        }
    }

    // 2. Banned `asupersync` features anywhere in the resolved `main` graph (direct or transitive).
    if input.closure == ClosureId::Main
        && let Some(as_feats) = target_graph.feature_union.get("asupersync")
    {
        for feat in as_feats {
            if BANNED_ASUPERSYNC_FEATURES.contains(&feat.as_str()) {
                violations.push(StackViolation::new(
                    StackViolationKind::BannedAsupersyncFeature,
                    format!(
                        "banned feature `{feat}` enabled on `asupersync` in `main` graph for `{}` (§35.4)",
                        input.target.0
                    ),
                ));
            }
        }
    }

    // 3. Banned crates/edges anywhere in the resolved graph (INV-SUB-1, §35.4).
    for node in &input.nodes {
        let lower = node.name.to_ascii_lowercase();
        if contains_globally_banned_crate(&lower) {
            violations.push(StackViolation::new(
                StackViolationKind::BannedStackEdge,
                format!(
                    "unadmitted crate `{}` (`{}`) present in resolved `{}` graph",
                    node.name, node.id, input.closure
                ),
            ));
        }
        if input.closure == ClosureId::Main && is_banned_main_graph_crate(&lower) {
            violations.push(StackViolation::new(
                StackViolationKind::BannedStackEdge,
                format!(
                    "INV-SUB-1 violation: banned crate `{}` (`{}`) present in `main` graph",
                    node.name, node.id
                ),
            ));
        }
        for dep in &node.dependencies {
            let dep_crate = dep_id_to_crate_name(dep).to_ascii_lowercase();
            if contains_globally_banned_crate(&dep_crate) {
                violations.push(StackViolation::new(
                    StackViolationKind::BannedStackEdge,
                    format!(
                        "unadmitted edge `{}` -> `{dep}` present in resolved `{}` graph",
                        node.name, input.closure
                    ),
                ));
            }
            if input.closure == ClosureId::Main && is_banned_main_graph_crate(&dep_crate) {
                violations.push(StackViolation::new(
                    StackViolationKind::BannedStackEdge,
                    format!(
                        "INV-SUB-1 violation: banned edge `{}` -> `{dep}` in `main` graph",
                        node.name
                    ),
                ));
            }
        }
    }

    // 4. Compare recorded TargetGraph digests in `franken-stack.lock` against resolved graph.
    for rec in &lock.records {
        if rec.closure != input.closure {
            continue;
        }
        for recorded_tg in &rec.targets {
            if recorded_tg.target != input.target {
                continue;
            }
            if recorded_tg.feature_union_digest != target_graph.feature_union_digest {
                violations.push(StackViolation::new(
                    StackViolationKind::FeatureUnionDigestDrift,
                    format!(
                        "feature_union_digest drift for consumer `{}` on `{}`: lock records {}, resolved graph computed {}",
                        rec.consumer.0,
                        input.target.0,
                        recorded_tg.feature_union_digest,
                        target_graph.feature_union_digest
                    ),
                ));
            }
        }
    }
}

/// Run the full `xtask check-stack-use` verification (G-SUB-1, FQUARRY-REF-530 exit 8).
pub fn run_stack_use_check(options: &StackCheckOptions) -> StackCheckReport {
    let mut violations = Vec::new();

    // 1. Check zero `.github/workflows` paths (ADR-VERIFY-08).
    if options.root.exists() {
        for rel in find_github_workflows_paths(&options.root) {
            violations.push(StackViolation::new(
                StackViolationKind::GithubWorkflowsPathDetected,
                format!("forbidden `.github/workflows` path detected at `{rel}` (ADR-VERIFY-08)"),
            ));
        }
    }

    // 2. Validate runner identity (`rch` worker or `dsr` host).
    let mut scope_viols = Vec::new();
    let runner_kind = validate_runner_identity(
        &options.runner_kind_raw,
        &options.runner_host,
        &options.env_map,
        &mut scope_viols,
    );
    let toolchain = read_and_validate_toolchain(
        &options.root,
        options.allow_fallback_nightly,
        &mut scope_viols,
    );
    for sv in scope_viols {
        violations.push(StackViolation::new(
            StackViolationKind::InvalidRunnerIdentity,
            sv.detail,
        ));
    }

    let runner = RunnerReceipt {
        kind: runner_kind.unwrap_or(RunnerKind::RchWorker),
        host: options.runner_host.clone(),
        toolchain: toolchain.clone(),
        clean_input_manifest: None,
    };

    // 3. Parse and validate `franken-stack.lock`.
    let (lock_digest, lock_opt) = match fs::read(&options.lock_path) {
        Ok(bytes) => {
            let digest = Digest::of_bytes(&bytes);
            let text = String::from_utf8_lossy(&bytes);
            match parse_and_validate_stack_lock(&text) {
                Ok(lock) => (digest, Some(lock)),
                Err(mut errs) => {
                    violations.append(&mut errs);
                    (digest, None)
                }
            }
        }
        Err(e) => {
            violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("cannot read `{}`: {e}", options.lock_path.display()),
            ));
            (
                Digest::of_domain_bytes("fquarry.stack_lock.missing", b""),
                None,
            )
        }
    };

    // 4. Obtain resolved graph (override, cargo metadata JSON, or offline workspace extraction).
    let graph_res = if let Some(ref g) = options.graph_override {
        Ok(g.clone())
    } else if let Some(ref meta_path) = options.metadata_json_path {
        let cargo_lock_digest =
            compute_cargo_lock_digest(&options.root, ClosureId::Main).unwrap_or(lock_digest);
        fs::read_to_string(meta_path)
            .map_err(|e| format!("cannot read metadata JSON `{}`: {e}", meta_path.display()))
            .and_then(|json| {
                parse_cargo_metadata_json(
                    &json,
                    ClosureId::Main,
                    options.target.clone(),
                    cargo_lock_digest,
                )
            })
    } else {
        extract_offline_workspace_graph(&options.root, ClosureId::Main, options.target.clone())
    };

    let mut target_graphs = Vec::new();
    match graph_res {
        Ok(graph_input) => match extract_target_graph(&graph_input, toolchain, runner) {
            Ok(tg) => {
                if let Some(ref lock) = lock_opt {
                    let has_runtime_crate = graph_input
                        .nodes
                        .iter()
                        .any(|n| n.name == "fquarry-runtime");
                    validate_resolved_graph(
                        lock,
                        &graph_input,
                        &tg,
                        has_runtime_crate,
                        &mut violations,
                    );
                }
                target_graphs.push(tg);
            }
            Err(e) => violations.push(StackViolation::new(
                StackViolationKind::InvalidLockSchema,
                format!("TargetGraph extraction failed: {e}"),
            )),
        },
        Err(e) => violations.push(StackViolation::new(
            StackViolationKind::InvalidLockSchema,
            format!("graph resolution failed: {e}"),
        )),
    }

    let all_have_witness = lock_opt.as_ref().is_some_and(|l| {
        !l.records.is_empty() && l.records.iter().all(|r| r.admission_witness.is_some())
    });
    let admission_state = if all_have_witness {
        StackAdmissionState::AdmittedWithWitness
    } else {
        StackAdmissionState::CandidateOnly
    };

    if violations.is_empty() {
        let evidence_digest = canonical_json_digest(&target_graphs)
            .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.stack_use.ev", b""));
        StackCheckReport {
            verdict: ProducerVerdict::PassSelfVerified {
                evidence: evidence_digest,
            },
            admission_state,
            refusal_code: None,
            exit_code: EXIT_OK,
            next_action: None,
            lock_digest,
            target_graphs,
            violations,
        }
    } else {
        StackCheckReport {
            verdict: ProducerVerdict::Fail {
                refusal_code: REFUSAL_STACK_USE_FAILED.to_string(),
                exit_code: EXIT_VERIFY_FAILURE,
            },
            admission_state,
            refusal_code: Some(REFUSAL_STACK_USE_FAILED.to_string()),
            exit_code: EXIT_VERIFY_FAILURE,
            next_action: Some(NEXT_ACTION_STACK_USE_FAILED.to_string()),
            lock_digest,
            target_graphs,
            violations,
        }
    }
}

/// Parse CLI `--build-status` values (`succeeded`, `failed:<reason>`, or `pending:<why>`).
pub fn parse_candidate_build_status(raw: &str) -> Result<CandidateBuildStatus, String> {
    let trimmed = raw.trim();
    if trimmed == "succeeded" {
        return Ok(CandidateBuildStatus::Succeeded);
    }
    if let Some(reason) = trimmed.strip_prefix("failed:") {
        let reason = reason.trim();
        if reason.is_empty() {
            return Err("`failed:<reason>` requires a non-empty reason".to_string());
        }
        return Ok(CandidateBuildStatus::Failed {
            reason: reason.to_string(),
        });
    }
    if let Some(why) = trimmed.strip_prefix("pending:") {
        let why = why.trim();
        if why.is_empty() {
            return Err("`pending:<why>` requires a non-empty explanation".to_string());
        }
        return Ok(CandidateBuildStatus::PendingRunnerBuild {
            why: why.to_string(),
        });
    }
    Err(format!(
        "invalid `--build-status` value `{raw}`: expected `succeeded`, `failed:<reason>`, or `pending:<why>`"
    ))
}

/// Assemble a `CandidateBuildReceipt` from full `StackCheckOptions` (`admitted` is always `false`).
pub fn build_candidate_receipt_with_options(
    stack_opts: &StackCheckOptions,
    status: CandidateBuildStatus,
) -> Result<CandidateBuildReceipt, String> {
    let mut scope_opts =
        ScopeCheckOptions::bootstrap(stack_opts.root.clone(), stack_opts.env_map.clone());
    scope_opts.runner_kind_raw = stack_opts.runner_kind_raw.clone();
    scope_opts.runner_host = stack_opts.runner_host.clone();
    scope_opts.target = stack_opts.target.clone();
    scope_opts.allow_fallback_nightly = stack_opts.allow_fallback_nightly;
    let scope_report = run_scope_check(&scope_opts);
    let build_manifest = scope_report
        .evidence
        .ok_or_else(|| "CleanBuildManifest capture emitted no evidence".to_string())?
        .build_manifest;

    let stack_report = run_stack_use_check(stack_opts);
    if stack_report.exit_code != EXIT_OK {
        let summary: Vec<String> = stack_report
            .violations
            .iter()
            .map(|v| format!("{:?}: {}", v.kind, v.detail))
            .collect();
        return Err(format!(
            "cannot assemble CandidateBuildReceipt over failing stack check ({}): {}",
            REFUSAL_STACK_USE_FAILED,
            summary.join("; ")
        ));
    }
    let target_graph = stack_report
        .target_graphs
        .into_iter()
        .next()
        .ok_or_else(|| "TargetGraph extraction produced no graph".to_string())?;

    let manifest_digest = canonical_json_digest(&build_manifest)?;
    let mut receipt_runner = build_manifest.runner.clone();
    receipt_runner.clean_input_manifest = Some(manifest_digest);

    Ok(CandidateBuildReceipt {
        target: stack_opts.target.clone(),
        profile: "slim-runtime-profile+process (default-features=false)".to_string(),
        toolchain: build_manifest.toolchain.clone(),
        runner: receipt_runner,
        build_manifest,
        target_graph,
        status,
        admitted: false,
    })
}

/// Assemble a `CandidateBuildReceipt` for BD-066 handoff (`admitted` is always `false`).
pub fn build_candidate_receipt(
    root: &Path,
    target: TargetTriple,
    runner_kind_raw: &str,
    runner_host: &str,
    env_map: BTreeMap<String, String>,
    metadata_json_path: Option<&Path>,
    status: CandidateBuildStatus,
) -> Result<CandidateBuildReceipt, String> {
    let mut stack_opts = StackCheckOptions::for_repo(root.to_path_buf(), target, env_map);
    stack_opts.runner_kind_raw = runner_kind_raw.to_string();
    stack_opts.runner_host = runner_host.to_string();
    stack_opts.metadata_json_path = metadata_json_path.map(Path::to_path_buf);
    build_candidate_receipt_with_options(&stack_opts, status)
}

/// Evaluate a `CandidateBuildReceipt` into a fail-closed `CandidateBuildReport`:
/// exits `0` (`PassSelfVerified`) ONLY when `status == CandidateBuildStatus::Succeeded`;
/// any `Failed` or `PendingRunnerBuild` status emits `FQUARRY-REF-530` (exit `8`) with an
/// explicit typed violation so a failed or unmet build can never pass silently.
pub fn evaluate_candidate_receipt(receipt: CandidateBuildReceipt) -> CandidateBuildReport {
    match &receipt.status {
        CandidateBuildStatus::Succeeded => {
            let evidence = canonical_json_digest(&receipt)
                .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.candidate_receipt.ev", b""));
            CandidateBuildReport {
                verdict: ProducerVerdict::PassSelfVerified { evidence },
                refusal_code: None,
                exit_code: EXIT_OK,
                next_action: None,
                violations: Vec::new(),
                receipt,
            }
        }
        CandidateBuildStatus::Failed { reason } => {
            let violation = StackViolation::new(
                StackViolationKind::CandidateBuildFailed,
                format!(
                    "candidate build failed for `{}`: {reason}",
                    receipt.target.0
                ),
            );
            CandidateBuildReport {
                verdict: ProducerVerdict::Fail {
                    refusal_code: REFUSAL_STACK_USE_FAILED.to_string(),
                    exit_code: EXIT_VERIFY_FAILURE,
                },
                refusal_code: Some(REFUSAL_STACK_USE_FAILED.to_string()),
                exit_code: EXIT_VERIFY_FAILURE,
                next_action: Some(NEXT_ACTION_STACK_USE_FAILED.to_string()),
                violations: vec![violation],
                receipt,
            }
        }
        CandidateBuildStatus::PendingRunnerBuild { why } => {
            let violation = StackViolation::new(
                StackViolationKind::CandidateBuildPending,
                format!(
                    "candidate build not executed on `{}` (AC #2 unmet on this runner): {why}",
                    receipt.target.0
                ),
            );
            CandidateBuildReport {
                verdict: ProducerVerdict::Fail {
                    refusal_code: REFUSAL_STACK_USE_FAILED.to_string(),
                    exit_code: EXIT_VERIFY_FAILURE,
                },
                refusal_code: Some(REFUSAL_STACK_USE_FAILED.to_string()),
                exit_code: EXIT_VERIFY_FAILURE,
                next_action: Some(NEXT_ACTION_STACK_USE_FAILED.to_string()),
                violations: vec![violation],
                receipt,
            }
        }
    }
}

/// Execute one frozen BD-001.02 negative control (`NC1`..`NC6`, AC #5).
pub fn run_stack_negative_control(
    repo_root: &Path,
    controls_dir: &Path,
    control_id: &str,
) -> Result<StackNegativeControlExecution, String> {
    if !STACK_NEGATIVE_CONTROL_IDS.contains(&control_id) {
        return Err(format!(
            "unknown BD-001.02 negative control `{control_id}` (expected one of {STACK_NEGATIVE_CONTROL_IDS:?})"
        ));
    }

    let control_dir = controls_dir.join(control_id);
    let spec_path = control_dir.join("control.toml");
    let spec_bytes =
        fs::read(&spec_path).map_err(|e| format!("cannot read `{}`: {e}", spec_path.display()))?;
    let spec_text = String::from_utf8_lossy(&spec_bytes);
    let spec: StackNegativeControlSpec = toml::from_str(&spec_text)
        .map_err(|e| format!("invalid control spec `{}`: {e}", spec_path.display()))?;
    if spec.control_id != control_id {
        return Err(format!(
            "control id `{}` does not match directory `{control_id}`",
            spec.control_id
        ));
    }

    ensure_safe_fixture_filename(&spec.lock_file)?;
    let lock_path = control_dir.join(&spec.lock_file);
    let lock_bytes = fs::read(&lock_path)
        .map_err(|e| format!("cannot read control lock `{}`: {e}", lock_path.display()))?;

    let mut digest_inputs = vec![
        PathDigest {
            path: "control.toml".to_string(),
            digest: Digest::of_bytes(&spec_bytes),
        },
        PathDigest {
            path: spec.lock_file.clone(),
            digest: Digest::of_bytes(&lock_bytes),
        },
    ];

    let graph_override = if let Some(ref gfile) = spec.graph_file {
        ensure_safe_fixture_filename(gfile)?;
        let gpath = control_dir.join(gfile);
        let gbytes = fs::read(&gpath)
            .map_err(|e| format!("cannot read control graph `{}`: {e}", gpath.display()))?;
        digest_inputs.push(PathDigest {
            path: gfile.clone(),
            digest: Digest::of_bytes(&gbytes),
        });
        let gtext = String::from_utf8_lossy(&gbytes);
        let graph: ResolvedGraphInput = serde_json::from_str(&gtext)
            .map_err(|e| format!("invalid control graph JSON `{}`: {e}", gpath.display()))?;
        Some(graph)
    } else {
        None
    };

    digest_inputs.sort();
    let fixture_bytes = to_canonical_json_bytes(&digest_inputs)?;
    let fixture_digest =
        Digest::of_domain_bytes("fquarry.stack_use_control.fixture.v1", &fixture_bytes);

    let mut env_map = BTreeMap::new();
    env_map.insert("TZ".to_string(), "UTC".to_string());
    env_map.insert("LC_ALL".to_string(), "C".to_string());
    env_map.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    env_map.insert(
        "FQUARRY_RUNNER_HOST".to_string(),
        "rch-stack-control-01".to_string(),
    );

    let target = graph_override
        .as_ref()
        .map(|g| g.target.clone())
        .unwrap_or_else(|| TargetTriple("x86_64-unknown-linux-gnu".to_string()));

    let mut opts = StackCheckOptions::for_repo(repo_root.to_path_buf(), target, env_map);
    opts.lock_path = lock_path;
    opts.graph_override = graph_override;

    let report = run_stack_use_check(&opts);
    let passed = report.exit_code == spec.expected_exit
        && report.refusal_code.as_deref() == Some(spec.expected_refusal.as_str())
        && report
            .violations
            .iter()
            .any(|v| v.kind == spec.expected_violation);

    Ok(StackNegativeControlExecution {
        control_id: spec.control_id,
        description: spec.description,
        fixture_digest,
        expected_violation: spec.expected_violation,
        passed,
        report,
    })
}

/// Run all 6 frozen BD-001.02 negative controls.
pub fn run_all_stack_negative_controls(
    repo_root: &Path,
    controls_dir: &Path,
) -> Result<Vec<StackNegativeControlExecution>, String> {
    let mut out = Vec::with_capacity(STACK_NEGATIVE_CONTROL_IDS.len());
    for &cid in STACK_NEGATIVE_CONTROL_IDS {
        out.push(run_stack_negative_control(repo_root, controls_dir, cid)?);
    }
    Ok(out)
}

fn dep_id_to_crate_name(dep: &str) -> &str {
    // Handle Cargo PkgId v2 (`registry+...#crate@ver` or `path+file:///...#crate@ver`),
    // PkgId v1 (`crate ver (source)`), or bare crate names (`crate`).
    let after_hash = dep.rsplit('#').next().unwrap_or(dep);
    let before_at = after_hash.split('@').next().unwrap_or(after_hash);
    let before_space = before_at.split_whitespace().next().unwrap_or(before_at);
    before_space.rsplit('/').next().unwrap_or(before_space)
}

fn ensure_safe_fixture_filename(name: &str) -> Result<(), String> {
    if name.trim().is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return Err(format!(
            "fixture file reference `{name}` must be a plain filename without path separators"
        ));
    }
    Ok(())
}

fn contains_globally_banned_crate(lower: &str) -> bool {
    lower.contains("frankensearch")
        || lower.contains("franken-search")
        || lower.contains("franken_search")
        || lower.contains("frankengraphdb")
        || lower.contains("franken-graphdb")
        || lower.contains("franken_graphdb")
}

fn is_banned_main_consume(locator_lower: &str, scope_lower: &str) -> bool {
    locator_lower.contains("fsqlite")
        || locator_lower.contains("frankensqlite")
        || locator_lower.contains("franken_accounting")
        || locator_lower.contains("franken-accounting")
        || locator_lower.contains("frankensim")
        || scope_lower.contains("fsqlite")
        || scope_lower.contains("franken_accounting")
        || scope_lower.contains("frankensim")
}

fn is_banned_main_graph_crate(lower: &str) -> bool {
    matches!(
        lower,
        "fsqlite"
            | "frankensqlite"
            | "franken_sqlite"
            | "franken-sqlite"
            | "franken_accounting"
            | "franken-accounting"
            | "fa"
            | "frankensim"
            | "franken_sim"
            | "franken-sim"
    ) || lower.starts_with("fsqlite-")
        || lower.starts_with("fsqlite_")
        || lower.starts_with("frankensim-")
        || lower.starts_with("frankensim_")
        || lower.starts_with("franken_accounting")
        || lower.starts_with("franken-accounting")
}
