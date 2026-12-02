//! GATE-SCOPE-01 scope types, registry validation, clean-build manifest capture,
//! dependency-graph checks, route/alias/remedy validation, independence checks,
//! and independent boundary oracle verification (plan §36, §40.5, BD-001.01).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::canonical::{Digest, canonical_json_digest, to_canonical_json_bytes};

/// Plan §36.6 refusal code for active scope, clean build, or evidence divergence.
pub const REFUSAL_SCOPE_DIVERGENCE: &str = "FQUARRY-REF-534";
/// Plan §12.4 / §34 refusal code for CLI usage or unregistered xtask subcommand.
pub const REFUSAL_CLI_USAGE: &str = "FQUARRY-REF-492";
/// Plan §36.6 next action for `FQUARRY-REF-534`.
pub const NEXT_ACTION_SCOPE_DIVERGENCE: &str = "fquarry doctor --json";
/// Plan §36.6 next action for `FQUARRY-REF-492`.
pub const NEXT_ACTION_CLI_USAGE: &str = "fquarry robot-docs tour";

/// Plan §12.4 exit codes (exit 1 is never emitted).
pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_VERIFY_FAILURE: i32 = 8;

/// Allowlisted deterministic build environment variables recorded in `CleanBuildManifest`.
pub const ALLOWLISTED_BUILD_ENV_VARS: &[&str] = &[
    "CARGO_TERM_COLOR",
    "FQUARRY_RUNNER_HOST",
    "FQUARRY_RUNNER_KIND",
    "FQUARRY_TARGET",
    "LANG",
    "LC_ALL",
    "TZ",
];

/// Build-affecting ambient environment variables rejected even in non-strict shell mode (INV-SCOPE-2).
/// Note: Cargo/rustup-injected runtime vars (`RUSTUP_TOOLCHAIN`, `RUSTC`, `CARGO_INCREMENTAL`,
/// `RUSTC_WRAPPER`) are permitted in default shell bootstrap mode so `cargo run -p xtask` works
/// cleanly on developer and `rch` hosts; in `strict_env_allowlist = true` mode (used by all
/// frozen controls and property tests), EVERY variable outside `ALLOWLISTED_BUILD_ENV_VARS` is rejected.
const BANNED_AMBIENT_ENV_EXACT: &[&str] = &[
    "AR",
    "CARGO_BUILD_RUSTFLAGS",
    "CARGO_BUILD_TARGET",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_RUSTFLAGS",
    "CC",
    "CFLAGS",
    "CPPFLAGS",
    "CXX",
    "CXXFLAGS",
    "DYLD_INSERT_LIBRARIES",
    "GITHUB_ACTIONS",
    "GITHUB_RUN_ID",
    "GITHUB_WORKFLOW",
    "LD",
    "LDFLAGS",
    "LD_PRELOAD",
    "OPENSSL_DIR",
    "OPENSSL_LIB_DIR",
    "PKG_CONFIG_PATH",
    "PKG_CONFIG_SYSROOT_DIR",
    "RANLIB",
    "RUSTDOCFLAGS",
    "RUSTFLAGS",
];

const BANNED_AMBIENT_ENV_PREFIXES: &[&str] = &[
    "CARGO_CFG_",
    "CARGO_PROFILE_",
    "FQUARRY_AMBIENT_",
    "FQUARRY_BUILD_",
    "FQUARRY_OVERRIDE_",
];

/// Directory names excluded from `source_tree` hashing (build, VCS, runtime, data lanes).
/// Note: `.github/workflows` is ALWAYS checked BEFORE any directory skip (except `.git`).
const SOURCE_TREE_SKIP_DIRS: &[&str] = &[
    ".beads",
    ".bv",
    ".ee",
    ".git",
    ".ntm",
    ".rch",
    "__pycache__",
    "cas",
    "data",
    "downloads",
    "mirror",
    "mirrors",
    "out",
    "private",
    "runs",
    "site_data",
    "target",
    "tenancy",
    "tenant",
    "tenants",
    "ws",
];

/// Program milestones (plan §S3, §45).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Milestone {
    M0,
    M1,
    M2,
    M3,
    M4,
}

impl fmt::Display for Milestone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::M0 => "M0",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
        };
        f.write_str(s)
    }
}

impl FromStr for Milestone {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "M0" => Ok(Self::M0),
            "M1" => Ok(Self::M1),
            "M2" => Ok(Self::M2),
            "M3" => Ok(Self::M3),
            "M4" => Ok(Self::M4),
            other => Err(format!(
                "invalid milestone `{other}`: expected one of M0, M1, M2, M3, M4"
            )),
        }
    }
}

/// Separate Cargo workspace closures (plan §35.3 ADR-SUB-02, §36.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClosureId {
    Main,
    Ingest,
    Mcp,
    Oracle,
}

impl ClosureId {
    /// Relative directory of this closure's workspace root within the repository.
    pub fn rel_dir(self) -> &'static str {
        match self {
            Self::Main => ".",
            Self::Ingest => "ingest",
            Self::Mcp => "mcp",
            Self::Oracle => "oracle",
        }
    }
}

impl fmt::Display for ClosureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Main => "main",
            Self::Ingest => "ingest",
            Self::Mcp => "mcp",
            Self::Oracle => "oracle",
        };
        f.write_str(s)
    }
}

impl FromStr for ClosureId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "main" => Ok(Self::Main),
            "ingest" => Ok(Self::Ingest),
            "mcp" => Ok(Self::Mcp),
            "oracle" => Ok(Self::Oracle),
            other => Err(format!(
                "invalid closure `{other}`: expected main, ingest, mcp, or oracle"
            )),
        }
    }
}

/// Scope registry edition string (§36.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Edition(pub String);

/// Registered verb identifier (§34, §36.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VerbId(pub String);

/// Rust compilation target triple (e.g. `aarch64-apple-darwin`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TargetTriple(pub String);

/// Plan architecture decision reference (e.g. `ADR-SCOPE-02`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DecisionRef(pub String);

/// Authenticated principal identifier (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PrincipalId(pub String);

/// Custody storage locator reference (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StorageRef(pub String);

/// Independent oracle identifier (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OracleRef(pub String);

/// External empirical observation reference (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ObservationRef(pub String);

/// Relative path paired with its BLAKE3-256 content digest (§36.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathDigest {
    pub path: String,
    pub digest: Digest,
}

/// Toolchain identity pinned from `rust-toolchain.toml` (§36.4, §40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolchainDigest {
    pub channel: String,
    pub digest: Digest,
}

/// Package entry in `registries/scope.toml` (ADR-SCOPE-02, §36.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClosurePackage {
    pub name: String,
    pub closure: ClosureId,
    pub unlock_milestone: Milestone,
    pub counted: bool,
    pub owner: String,
    pub consumer: String,
    pub required_evidence: String,
}

/// Milestone-locked crate, verb, and exit-stage scope (§36.4, verbatim field names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MilestoneScope {
    pub milestone: Milestone,
    pub edition: Edition,
    pub packages: Vec<ClosurePackage>,
    pub verbs: Vec<VerbId>,
    pub required_exit_stages: Vec<Digest>,
    pub approved_change: DecisionRef,
}

/// Verification runner class (§40.5, ADR-VERIFY-08; never hosted CI).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RunnerKind {
    RchWorker,
    DsrHost,
}

impl FromStr for RunnerKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "rch" | "RchWorker" => Ok(Self::RchWorker),
            "dsr" | "DsrHost" => Ok(Self::DsrHost),
            other => Err(format!(
                "invalid runner kind `{other}`: expected `rch`/`RchWorker` or `dsr`/`DsrHost`"
            )),
        }
    }
}

/// Verification runner provenance receipt (§40.5, INV-VERIFY-7).
///
/// `clean_input_manifest` is `Some` inside a `VerifyBundle` and `None` (`null` in JSON)
/// inside a `CleanBuildManifest` (because a manifest cannot carry its own digest).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunnerReceipt {
    pub kind: RunnerKind,
    pub host: String,
    pub toolchain: ToolchainDigest,
    pub clean_input_manifest: Option<Digest>,
}

/// Clean immutable compile-time input manifest (§36.4, ADR-SCOPE-04, ADJ-E1-41).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanBuildManifest {
    pub source_tree: Digest,
    pub generated_sources: Vec<PathDigest>,
    pub allowlisted_env: Vec<(String, String)>,
    pub build_scripts_and_proc_macros: Vec<PathDigest>,
    pub toolchain: ToolchainDigest,
    pub lock_checksums: Digest,
    pub feature_union: Digest,
    pub runner: RunnerReceipt,
}

/// Typed independence claim asserted by a receipt (§40.5, ADR-VERIFY-06).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum IndependenceClaim {
    Custody {
        principal: PrincipalId,
        storage: StorageRef,
    },
    Recomputation {
        pinned_inputs: Digest,
    },
    Implementation {
        oracle: OracleRef,
        derivation: Digest,
    },
    EmpiricalMeasurement {
        observation: ObservationRef,
    },
}

/// Per-control outcome inside `ScopeCheckEvidence` (BD-001.01 DESIGN).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlResult {
    pub control_id: String,
    pub expected_detection: String,
    pub observed_detection: String,
    pub refusal_code: Option<String>,
    pub exit_code: i32,
    pub passed: bool,
    pub receipt_digest: Digest,
}

/// Scope measurement payload bound into a §40.5 `VerifyBundle` (§36.4, verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeCheckEvidence {
    pub scope: Digest,
    pub target: TargetTriple,
    pub build_manifest: CleanBuildManifest,
    pub passed: u64,
    pub attempted: u64,
    pub required: u64,
    pub controls: Vec<ControlResult>,
    pub route_inventory: Digest,
    pub independence: Vec<IndependenceClaim>,
}

/// Producer-side status for `xtask check-allowlist` (never `Pass`, ADJ-R1-3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProducerVerdict {
    PassSelfVerified {
        evidence: Digest,
    },
    Fail {
        refusal_code: String,
        exit_code: i32,
    },
}

/// Structured machine-readable scope violation category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ViolationKind {
    InvalidScopeSchema,
    UnscheduledLocalCrate,
    MissingRequiredCrate,
    CrateCeilingExceeded,
    MissingRequiredExitStages,
    OutOfMilestoneVerb,
    ForbiddenDependencyEdge,
    DriftedFeatureManifest,
    SilentStandInForMissingRealInput,
    ActiveAliasToUnavailableRoute,
    UnparseableRefusalRemedy,
    GithubWorkflowsPathDetected,
    MutatedUntrackedGeneratedSource,
    AmbientEnvBuildInput,
    InvalidRunnerIdentity,
    InvalidToolchainPin,
    InvalidIndependenceClaim,
    DefectiveSharedHelperCaughtByOracle,
    MissingWorkspaceExclusion,
    InvalidLockfile,
}

/// Individual concrete scope check failure mapped to `FQUARRY-REF-534` (exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeViolation {
    pub kind: ViolationKind,
    pub detail: String,
}

impl ScopeViolation {
    pub fn new(kind: ViolationKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

/// Full output returned by `check_allowlist`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeCheckReport {
    pub verdict: ProducerVerdict,
    pub refusal_code: Option<String>,
    pub exit_code: i32,
    pub next_action: Option<String>,
    pub violations: Vec<ScopeViolation>,
    pub evidence: Option<ScopeCheckEvidence>,
}

/// Authoritative §36.4 / §S9 crate atlas specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasEntry {
    pub name: &'static str,
    pub closure: ClosureId,
    pub unlock: Milestone,
    pub counted: bool,
    /// Dependency layer: 0=wire, 1=core, 2=domain/ledger, 3=runtime/custody/verify, 4=drivers.
    pub layer: u8,
}

/// Complete §36.4 cumulative crate atlas. No crate outside this table is admitted.
pub const CRATE_ATLAS: &[AtlasEntry] = &[
    // Main M0 (7 counted + xtask uncounted)
    AtlasEntry {
        name: "fquarry-wire",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 0,
    },
    AtlasEntry {
        name: "fquarry-core",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 1,
    },
    AtlasEntry {
        name: "fquarry-ledger",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-runtime",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 3,
    },
    AtlasEntry {
        name: "fquarry-sealer",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 3,
    },
    AtlasEntry {
        name: "fquarry-verify",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 3,
    },
    AtlasEntry {
        name: "fquarry-cli",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: true,
        layer: 4,
    },
    AtlasEntry {
        name: "xtask",
        closure: ClosureId::Main,
        unlock: Milestone::M0,
        counted: false,
        layer: 4,
    },
    // Main M1 (+5 counted = 12)
    AtlasEntry {
        name: "fquarry-materials",
        closure: ClosureId::Main,
        unlock: Milestone::M1,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-plant",
        closure: ClosureId::Main,
        unlock: Milestone::M1,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-tally",
        closure: ClosureId::Main,
        unlock: Milestone::M1,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-market",
        closure: ClosureId::Main,
        unlock: Milestone::M1,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-gym",
        closure: ClosureId::Main,
        unlock: Milestone::M1,
        counted: true,
        layer: 2,
    },
    // Main M2 unlocks
    AtlasEntry {
        name: "fquarry-logistics",
        closure: ClosureId::Main,
        unlock: Milestone::M2,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-twin",
        closure: ClosureId::Main,
        unlock: Milestone::M2,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-authz",
        closure: ClosureId::Main,
        unlock: Milestone::M2,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-field",
        closure: ClosureId::Main,
        unlock: Milestone::M2,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-decide",
        closure: ClosureId::Main,
        unlock: Milestone::M2,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-claim",
        closure: ClosureId::Main,
        unlock: Milestone::M2,
        counted: true,
        layer: 1,
    },
    // Main M3 unlocks
    AtlasEntry {
        name: "fquarry-wash",
        closure: ClosureId::Main,
        unlock: Milestone::M3,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-tui",
        closure: ClosureId::Main,
        unlock: Milestone::M3,
        counted: true,
        layer: 4,
    },
    // Main M4 unlocks
    AtlasEntry {
        name: "fquarry-capital",
        closure: ClosureId::Main,
        unlock: Milestone::M4,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-fa-bridge",
        closure: ClosureId::Main,
        unlock: Milestone::M4,
        counted: true,
        layer: 3,
    },
    // Ingest M0 (<= 2 through M1) + M2 conditional fquarry-geo
    AtlasEntry {
        name: "fquarry-mirror",
        closure: ClosureId::Ingest,
        unlock: Milestone::M0,
        counted: true,
        layer: 4,
    },
    AtlasEntry {
        name: "fquarry-ingest",
        closure: ClosureId::Ingest,
        unlock: Milestone::M0,
        counted: true,
        layer: 2,
    },
    AtlasEntry {
        name: "fquarry-geo",
        closure: ClosureId::Ingest,
        unlock: Milestone::M2,
        counted: true,
        layer: 2,
    },
    // MCP M2
    AtlasEntry {
        name: "fquarry-mcp",
        closure: ClosureId::Mcp,
        unlock: Milestone::M2,
        counted: true,
        layer: 4,
    },
    // Oracle M0 (dev-only)
    AtlasEntry {
        name: "fquarry-oracles",
        closure: ClosureId::Oracle,
        unlock: Milestone::M0,
        counted: true,
        layer: 4,
    },
];

/// Look up a package in the §36.4 crate atlas.
pub fn atlas_lookup(name: &str) -> Option<&'static AtlasEntry> {
    CRATE_ATLAS.iter().find(|entry| entry.name == name)
}

/// Counted package ceiling per closure and milestone (INV-SCOPE-1, §36.4).
pub fn counted_ceiling(closure: ClosureId, milestone: Milestone) -> usize {
    match closure {
        ClosureId::Main => match milestone {
            Milestone::M0 => 7,
            Milestone::M1 => 12,
            Milestone::M2 => 18,
            Milestone::M3 => 20,
            Milestone::M4 => 22,
        },
        ClosureId::Ingest => match milestone {
            Milestone::M0 | Milestone::M1 => 2,
            Milestone::M2 | Milestone::M3 | Milestone::M4 => 3,
        },
        ClosureId::Mcp => match milestone {
            Milestone::M0 | Milestone::M1 => 0,
            Milestone::M2 | Milestone::M3 | Milestone::M4 => 1,
        },
        ClosureId::Oracle => 1,
    }
}

/// Strictly parse and validate `registries/scope.toml` into `MilestoneScope`.
pub fn parse_and_validate_scope(toml_text: &str) -> Result<MilestoneScope, Vec<ScopeViolation>> {
    let scope: MilestoneScope = toml::from_str(toml_text).map_err(|e| {
        vec![ScopeViolation::new(
            ViolationKind::InvalidScopeSchema,
            format!("registries/scope.toml parse/schema failure: {e}"),
        )]
    })?;

    let mut violations = Vec::new();
    validate_milestone_scope(&scope, &mut violations);
    if violations.is_empty() {
        Ok(scope)
    } else {
        Err(violations)
    }
}

/// Validate invariants on a parsed `MilestoneScope`.
pub fn validate_milestone_scope(scope: &MilestoneScope, violations: &mut Vec<ScopeViolation>) {
    if scope.edition.0.trim().is_empty() {
        violations.push(ScopeViolation::new(
            ViolationKind::InvalidScopeSchema,
            "scope.edition must not be empty",
        ));
    }
    if scope.approved_change.0.trim().is_empty() {
        violations.push(ScopeViolation::new(
            ViolationKind::InvalidScopeSchema,
            "scope.approved_change must not be empty",
        ));
    }

    let mut seen_packages = BTreeSet::new();
    let mut counted_per_closure: BTreeMap<ClosureId, usize> = BTreeMap::new();

    for pkg in &scope.packages {
        if !seen_packages.insert(pkg.name.clone()) {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("duplicate package `{}` in registries/scope.toml", pkg.name),
            ));
            continue;
        }
        let Some(atlas) = atlas_lookup(&pkg.name) else {
            violations.push(ScopeViolation::new(
                ViolationKind::UnscheduledLocalCrate,
                format!("package `{}` is outside the §36.4 crate atlas", pkg.name),
            ));
            continue;
        };
        if pkg.closure != atlas.closure {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!(
                    "package `{}` declares closure `{}` but §36.4 atlas assigns `{}`",
                    pkg.name, pkg.closure, atlas.closure
                ),
            ));
        }
        if pkg.unlock_milestone < atlas.unlock {
            violations.push(ScopeViolation::new(
                ViolationKind::UnscheduledLocalCrate,
                format!(
                    "package `{}` unlocks at {} in §36.4 atlas, cannot unlock early at {}",
                    pkg.name, atlas.unlock, pkg.unlock_milestone
                ),
            ));
        }
        if pkg.unlock_milestone > scope.milestone {
            violations.push(ScopeViolation::new(
                ViolationKind::UnscheduledLocalCrate,
                format!(
                    "package `{}` unlocks at {} which exceeds active milestone {}",
                    pkg.name, pkg.unlock_milestone, scope.milestone
                ),
            ));
        }
        if pkg.counted != atlas.counted {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!(
                    "package `{}` has counted={} but §36.4 atlas requires counted={}",
                    pkg.name, pkg.counted, atlas.counted
                ),
            ));
        }
        if pkg.owner.trim().is_empty()
            || pkg.consumer.trim().is_empty()
            || pkg.required_evidence.trim().is_empty()
        {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!(
                    "package `{}` must declare non-empty owner, consumer, and required_evidence",
                    pkg.name
                ),
            ));
        }
        if pkg.counted {
            *counted_per_closure.entry(pkg.closure).or_insert(0) += 1;
        }
    }

    for (closure, count) in counted_per_closure {
        let ceiling = counted_ceiling(closure, scope.milestone);
        if count > ceiling {
            violations.push(ScopeViolation::new(
                ViolationKind::CrateCeilingExceeded,
                format!(
                    "closure `{closure}` declares {count} counted packages at {}, exceeding ceiling {ceiling}",
                    scope.milestone
                ),
            ));
        }
    }

    let mut seen_verbs = BTreeSet::new();
    for verb in &scope.verbs {
        if verb.0.trim().is_empty() {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                "scope.verbs contains an empty verb id",
            ));
        } else if !seen_verbs.insert(verb.0.clone()) {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("duplicate verb `{}` in scope.verbs", verb.0),
            ));
        }
    }

    let mut seen_stages = BTreeSet::new();
    for stage in &scope.required_exit_stages {
        if !seen_stages.insert(*stage) {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("duplicate required_exit_stages digest `{stage}`"),
            ));
        }
    }
}

/// Resolved package metadata from a Cargo workspace member manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedPackage {
    pub name: String,
    pub closure: ClosureId,
    pub manifest_rel_path: String,
    pub dependencies: Vec<ResolvedDependency>,
    pub declared_features: BTreeMap<String, Vec<String>>,
    pub build_script_rel_paths: Vec<String>,
    pub is_proc_macro: bool,
}

/// Resolved dependency edge from a package manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedDependency {
    pub crate_name: String,
    pub section: String,
    pub default_features: bool,
    pub features: Vec<String>,
}

/// Resolved workspace closure state from `Cargo.toml` manifests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedClosure {
    pub closure: ClosureId,
    pub excludes: Vec<String>,
    pub packages: Vec<ResolvedPackage>,
    pub workspace_dependencies: Vec<ResolvedDependency>,
}

/// Classify a single dependency edge `(from_pkg, from_closure) -> dep` against INV-SUB-1 and §36.4.
pub fn classify_dependency_edge(
    from_pkg: &str,
    from_closure: ClosureId,
    dep: &ResolvedDependency,
) -> Option<ScopeViolation> {
    let target = dep.crate_name.as_str();
    let lower = target.to_ascii_lowercase();

    // Self-dependency is never valid.
    if target == from_pkg {
        return Some(ScopeViolation::new(
            ViolationKind::ForbiddenDependencyEdge,
            format!("package `{from_pkg}` depends on itself"),
        ));
    }

    // INV-SUB-1: main carries no FA, FrankenSim, or fsqlite dependency, nor unadmitted suite crates.
    if from_closure == ClosureId::Main && is_banned_main_external_crate(&lower) {
        return Some(ScopeViolation::new(
            ViolationKind::ForbiddenDependencyEdge,
            format!(
                "INV-SUB-1 violation: main package `{from_pkg}` depends on forbidden crate `{target}` (in {})",
                dep.section
            ),
        ));
    }

    // ADR-RT-01 / INV-RT-1: only `fquarry-runtime` in main may depend on `asupersync`.
    if from_closure == ClosureId::Main && lower == "asupersync" && from_pkg != "fquarry-runtime" {
        return Some(ScopeViolation::new(
            ViolationKind::ForbiddenDependencyEdge,
            format!(
                "INV-RT-1 violation: main package `{from_pkg}` depends directly on `asupersync` (sole owner is `fquarry-runtime`)"
            ),
        ));
    }

    // Check banned features on asupersync in main (§35.4: slim-runtime-profile + process, defaults off;
    // sqlite and simd-intrinsics stay out).
    if from_closure == ClosureId::Main && lower == "asupersync" {
        if dep.default_features {
            return Some(ScopeViolation::new(
                ViolationKind::DriftedFeatureManifest,
                format!(
                    "package `{from_pkg}` enables default features on `asupersync` (defaults must be off)"
                ),
            ));
        }
        for feat in &dep.features {
            if feat == "sqlite" || feat == "simd-intrinsics" {
                return Some(ScopeViolation::new(
                    ViolationKind::DriftedFeatureManifest,
                    format!("package `{from_pkg}` enables banned feature `{feat}` on `asupersync`"),
                ));
            }
        }
    }

    // Local atlas edge rules.
    if let Some(target_atlas) = atlas_lookup(target) {
        // `fquarry-wire` must not depend on `fquarry-core`, `fquarry-runtime`, or any other local crate.
        if from_pkg == "fquarry-wire" {
            return Some(ScopeViolation::new(
                ViolationKind::ForbiddenDependencyEdge,
                format!(
                    "§36.4 violation: `fquarry-wire` cannot depend on local package `{target}`"
                ),
            ));
        }

        // Cross-closure isolation: only `fquarry-wire` crosses closures.
        if target_atlas.closure != from_closure && target != "fquarry-wire" {
            return Some(ScopeViolation::new(
                ViolationKind::ForbiddenDependencyEdge,
                format!(
                    "cross-closure violation: `{from_pkg}` ({from_closure}) cannot depend on `{target}` ({})",
                    target_atlas.closure
                ),
            ));
        }

        // Dependency direction inside main: Drivers(4) -> Runtime/Sealer/Verify(3) -> Domain(2) -> Core(1) -> Wire(0).
        if from_closure == ClosureId::Main
            && let Some(from_atlas) = atlas_lookup(from_pkg)
            && target_atlas.layer > from_atlas.layer
        {
            return Some(ScopeViolation::new(
                ViolationKind::ForbiddenDependencyEdge,
                format!(
                    "dependency back-edge: `{from_pkg}` (layer {}) cannot depend on `{target}` (layer {})",
                    from_atlas.layer, target_atlas.layer
                ),
            ));
        }
    }

    None
}

fn is_banned_main_external_crate(lower_name: &str) -> bool {
    matches!(
        lower_name,
        "fsqlite"
            | "franken_sqlite"
            | "franken-sqlite"
            | "franken_accounting"
            | "franken-accounting"
            | "fa"
            | "frankensim"
            | "franken_sim"
            | "franken-sim"
            | "frankensearch"
            | "franken_search"
            | "franken-search"
            | "frankengraphdb"
            | "franken_graphdb"
            | "franken-graphdb"
    ) || lower_name.starts_with("fsqlite-")
        || lower_name.starts_with("fsqlite_")
        || lower_name.starts_with("frankensim-")
        || lower_name.starts_with("frankensim_")
        || lower_name.starts_with("franken_accounting")
        || lower_name.starts_with("franken-accounting")
}

/// Validate workspace package membership for a synthetic or resolved package set.
///
/// Used both by `check_allowlist` and directly by unit/property tests.
pub fn validate_membership(
    scope: &MilestoneScope,
    present_by_closure: &BTreeMap<ClosureId, Vec<String>>,
    exact_milestone: Option<Milestone>,
    stage_keys: Option<&BTreeSet<Digest>>,
    violations: &mut Vec<ScopeViolation>,
) {
    let active_milestone = exact_milestone.unwrap_or(scope.milestone);
    if let Some(req_m) = exact_milestone
        && req_m != scope.milestone
    {
        violations.push(ScopeViolation::new(
            ViolationKind::InvalidScopeSchema,
            format!(
                "requested --milestone {req_m} does not match registries/scope.toml milestone {}",
                scope.milestone
            ),
        ));
    }

    let allowed: BTreeMap<(ClosureId, String), &ClosurePackage> = scope
        .packages
        .iter()
        .map(|p| ((p.closure, p.name.clone()), p))
        .collect();

    for (closure, present) in present_by_closure {
        let mut counted_present = 0usize;
        let mut seen = BTreeSet::new();
        for pkg_name in present {
            if !seen.insert(pkg_name.clone()) {
                violations.push(ScopeViolation::new(
                    ViolationKind::InvalidScopeSchema,
                    format!("duplicate workspace member `{pkg_name}` in closure `{closure}`"),
                ));
                continue;
            }
            match allowed.get(&(*closure, pkg_name.clone())) {
                Some(entry) => {
                    if entry.unlock_milestone > active_milestone {
                        violations.push(ScopeViolation::new(
                            ViolationKind::UnscheduledLocalCrate,
                            format!(
                                "crate `{pkg_name}` in `{closure}` unlocks at {}, not admitted at {active_milestone}",
                                entry.unlock_milestone
                            ),
                        ));
                    }
                    if entry.counted {
                        counted_present += 1;
                    }
                }
                None => {
                    violations.push(ScopeViolation::new(
                        ViolationKind::UnscheduledLocalCrate,
                        format!(
                            "unscheduled local crate `{pkg_name}` in closure `{closure}` is not in {active_milestone} scope"
                        ),
                    ));
                    if pkg_name != "xtask" {
                        counted_present += 1;
                    }
                }
            }
        }

        let ceiling = counted_ceiling(*closure, active_milestone);
        if counted_present > ceiling {
            violations.push(ScopeViolation::new(
                ViolationKind::CrateCeilingExceeded,
                format!(
                    "closure `{closure}` has {counted_present} counted packages at {active_milestone}, exceeding ceiling {ceiling}"
                ),
            ));
        }
    }

    // Exact membership + required_exit_stages enforcement in `--milestone <M>` mode.
    if exact_milestone.is_some() {
        for expected in &scope.packages {
            if expected.unlock_milestone <= active_milestone {
                let present_in_closure = present_by_closure
                    .get(&expected.closure)
                    .map(|v| v.iter().any(|n| n == &expected.name))
                    .unwrap_or(false);
                if !present_in_closure {
                    violations.push(ScopeViolation::new(
                        ViolationKind::MissingRequiredCrate,
                        format!(
                            "exact {active_milestone} membership missing required crate `{}` in closure `{}`",
                            expected.name, expected.closure
                        ),
                    ));
                }
            }
        }

        if scope.required_exit_stages.is_empty() {
            violations.push(ScopeViolation::new(
                ViolationKind::MissingRequiredExitStages,
                format!(
                    "registries/scope.toml `required_exit_stages` is empty in exact --milestone {active_milestone} mode"
                ),
            ));
        }

        if let Some(expected_stages) = stage_keys {
            let declared: BTreeSet<Digest> = scope.required_exit_stages.iter().copied().collect();
            for stage_digest in expected_stages {
                if !declared.contains(stage_digest) {
                    violations.push(ScopeViolation::new(
                        ViolationKind::MissingRequiredExitStages,
                        format!(
                            "registries/scope.toml `required_exit_stages` is missing registered stage `{stage_digest}`"
                        ),
                    ));
                }
            }
        }
    }
}

/// Optional verb registry schema (`registries/verbs.toml`) consumed by G-SCOPE-1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbsRegistryFixture {
    #[serde(default)]
    pub verbs: Vec<VerbEntry>,
    #[serde(default)]
    pub aliases: Vec<AliasEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbEntry {
    pub id: String,
    pub command: String,
    pub unlock_milestone: Milestone,
    pub active: bool,
    pub owner: String,
    pub proof: String,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AliasEntry {
    pub alias: String,
    pub target_verb: String,
    pub active: bool,
}

/// Optional refusal registry schema (`registries/refusals.toml`) consumed by G-SCOPE-1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalsRegistryFixture {
    #[serde(default)]
    pub refusals: Vec<RefusalRemedyEntry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalRemedyEntry {
    pub code: String,
    pub exit: i32,
    pub remedy: String,
}

/// Optional stage-key registry file (`--stage-registry <path>`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageKeyRegistryFile {
    pub milestone: Milestone,
    pub exit_stages: Vec<Digest>,
}

/// Optional scope check context (used by frozen controls and fixture verification).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeCheckContext {
    #[serde(default)]
    pub expected_features: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default)]
    pub expected_generated_sources: Option<Vec<PathDigest>>,
    #[serde(default)]
    pub real_inputs: Vec<RealInputEntry>,
    #[serde(default)]
    pub independence: Option<IndependenceContext>,
    #[serde(default)]
    pub boundary_oracle_cases: Vec<BoundaryOracleCase>,
    #[serde(default)]
    pub env_override: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub strict_env_allowlist: bool,
    #[serde(default)]
    pub runner_kind: Option<String>,
    #[serde(default)]
    pub runner_host: Option<String>,
    #[serde(default)]
    pub stage_registry_path: Option<String>,
}

/// Real-input evidence entry checked against silent synthetic/stand-in substitution (Control N5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealInputEntry {
    pub id: String,
    pub path: String,
    pub lane: String,
    pub required_real: bool,
    pub synthetic: bool,
    pub stand_in: bool,
    pub origin: String,
    pub expected_digest: Digest,
}

/// Independence receipt context checked by G-SCOPE-2 / ADR-VERIFY-06 (Control N11).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependenceContext {
    pub producer_uid: u32,
    pub verifier_uid: u32,
    pub uid_only_rerun: bool,
    #[serde(default)]
    pub producer_source_digest: Option<Digest>,
    #[serde(default)]
    pub oracle_uses_producer_code: bool,
    #[serde(default)]
    pub observation_from_sut: bool,
    #[serde(default)]
    pub observation_synthetic: bool,
    pub claims: Vec<IndependenceClaim>,
}

/// Candidate shared domain helper outputs evaluated against `xtask`'s independent oracle (Control N12).
///
/// Fields serialize as `i64` for TOML 1.0 compatibility and widen to checked `i128` inside the oracle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
pub enum BoundaryOracleCase {
    /// Plan §9 exact wet-basis moisture split: `dry = wet * (1 - w)`, `water = wet * w`.
    WetToDrySplit {
        case_id: String,
        wet_mass_quanta: i64,
        moisture_num: i64,
        moisture_den: i64,
        reported_dry_quanta: i64,
        reported_water_quanta: i64,
    },
    /// Plan §9 exact conversion: `1 short ton = 0.90718474 t = 45_359_237 / 50_000_000 t`.
    ShortTonToMetricTonne {
        case_id: String,
        short_tons_num: i64,
        short_tons_den: i64,
        reported_tonnes_num: i64,
        reported_tonnes_den: i64,
    },
}

/// Options governing a single `check_allowlist` execution.
#[derive(Clone, Debug)]
pub struct ScopeCheckOptions {
    pub root: PathBuf,
    pub exact_milestone: Option<Milestone>,
    pub stage_registry_path: Option<PathBuf>,
    pub context_path: Option<PathBuf>,
    pub runner_kind_raw: String,
    pub runner_host: String,
    pub target: TargetTriple,
    pub env_map: BTreeMap<String, String>,
    pub strict_env_allowlist: bool,
    pub allow_fallback_nightly: bool,
}

impl ScopeCheckOptions {
    /// Construct default bootstrap options for a repository root and explicit env map.
    ///
    /// Runner identity is NEVER fabricated: if `FQUARRY_RUNNER_KIND` or `FQUARRY_RUNNER_HOST`
    /// is unset in `env_map` (and not supplied via CLI flags or context file), both fields
    /// remain empty so `run_scope_check` fails closed with `InvalidRunnerIdentity`
    /// (`FQUARRY-REF-534`, exit 8).
    pub fn bootstrap(root: PathBuf, env_map: BTreeMap<String, String>) -> Self {
        let runner_kind_raw = env_map
            .get("FQUARRY_RUNNER_KIND")
            .cloned()
            .unwrap_or_default();
        let runner_host = env_map
            .get("FQUARRY_RUNNER_HOST")
            .cloned()
            .unwrap_or_default();
        let target_str = env_map
            .get("FQUARRY_TARGET")
            .cloned()
            .unwrap_or_else(default_host_target);
        Self {
            root,
            exact_milestone: None,
            stage_registry_path: None,
            context_path: None,
            runner_kind_raw,
            runner_host,
            target: TargetTriple(target_str),
            env_map,
            strict_env_allowlist: false,
            allow_fallback_nightly: false,
        }
    }
}

/// Detect the compile-time host target triple cleanly.
pub fn default_host_target() -> String {
    match (std::env::consts::ARCH, std::env::consts::OS) {
        ("aarch64", "macos") => "aarch64-apple-darwin".to_string(),
        ("x86_64", "linux") => "x86_64-unknown-linux-gnu".to_string(),
        ("aarch64", "linux") => "aarch64-unknown-linux-gnu".to_string(),
        ("x86_64", "macos") => "x86_64-apple-darwin".to_string(),
        (arch, os) => format!("{arch}-unknown-{os}"),
    }
}

/// Run the full `xtask check-allowlist` inspection against `options.root`.
pub fn run_scope_check(options: &ScopeCheckOptions) -> ScopeCheckReport {
    let mut violations = Vec::new();

    // Load optional context file if supplied or if `scope_check_context.toml` sits in root.
    let loaded_context = load_optional_context(&options.root, options.context_path.as_deref());
    let context = match loaded_context {
        Ok(ctx) => ctx,
        Err(v) => {
            violations.push(v);
            None
        }
    };

    let effective_env = context
        .as_ref()
        .and_then(|c| c.env_override.clone())
        .unwrap_or_else(|| options.env_map.clone());
    let strict_env = options.strict_env_allowlist
        || context
            .as_ref()
            .is_some_and(|c| c.strict_env_allowlist || c.env_override.is_some());
    let runner_kind_raw = context
        .as_ref()
        .and_then(|c| c.runner_kind.clone())
        .unwrap_or_else(|| options.runner_kind_raw.clone());
    let runner_host = context
        .as_ref()
        .and_then(|c| c.runner_host.clone())
        .unwrap_or_else(|| options.runner_host.clone());

    // 1. Check .github/workflows at ANY depth (INV-SCOPE-1, ADR-VERIFY-08).
    let workflow_paths = find_github_workflows_paths(&options.root);
    for rel in workflow_paths {
        violations.push(ScopeViolation::new(
            ViolationKind::GithubWorkflowsPathDetected,
            format!("forbidden `.github/workflows` path detected at `{rel}` (ADR-VERIFY-08)"),
        ));
    }

    // 2. Parse and validate `registries/scope.toml`.
    let scope_path = options.root.join("registries/scope.toml");
    let scope_opt = match fs::read_to_string(&scope_path) {
        Ok(text) => match parse_and_validate_scope(&text) {
            Ok(s) => Some(s),
            Err(mut errs) => {
                violations.append(&mut errs);
                None
            }
        },
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("cannot read `{}`: {e}", scope_path.display()),
            ));
            None
        }
    };

    // 3. Validate runner identity and build environment.
    let runner_viol_before = violations.len();
    let runner_kind = validate_runner_identity(
        &runner_kind_raw,
        &runner_host,
        &effective_env,
        &mut violations,
    );
    let validated_runner_kind = if violations.len() == runner_viol_before {
        runner_kind
    } else {
        None
    };
    let allowlisted_env = filter_and_validate_env(&effective_env, strict_env, &mut violations);

    // 4. Parse and validate `rust-toolchain.toml`.
    let toolchain = read_and_validate_toolchain(
        &options.root,
        options.allow_fallback_nightly,
        &mut violations,
    );

    // 5. Resolve per-closure Cargo manifests (`main`, `ingest`, `mcp`, `oracle`).
    let closures = resolve_all_closures(&options.root, &mut violations);

    // 6. Validate closure exclusions on `main`.
    if let Some(main_closure) = closures.get(&ClosureId::Main) {
        for required_excl in ["ingest", "mcp", "oracle"] {
            if !main_closure.excludes.iter().any(|e| e == required_excl) {
                violations.push(ScopeViolation::new(
                    ViolationKind::MissingWorkspaceExclusion,
                    format!(
                        "root Cargo.toml `[workspace].exclude` must exclude separate closure `{required_excl}`"
                    ),
                ));
            }
        }
    }

    // 7. Validate membership & ceilings against `registries/scope.toml`.
    let present_by_closure: BTreeMap<ClosureId, Vec<String>> = closures
        .iter()
        .map(|(cid, rc)| (*cid, rc.packages.iter().map(|p| p.name.clone()).collect()))
        .collect();

    let stage_keys = load_stage_keys(
        &options.root,
        options.stage_registry_path.as_deref(),
        context
            .as_ref()
            .and_then(|c| c.stage_registry_path.as_deref()),
        options.exact_milestone,
        &mut violations,
    );

    if let Some(ref scope) = scope_opt {
        validate_membership(
            scope,
            &present_by_closure,
            options.exact_milestone,
            stage_keys.as_ref(),
            &mut violations,
        );
    }

    // 8. Validate dependency edges (INV-SUB-1, wire isolation, back-edges, asupersync ownership).
    for (closure_id, resolved) in &closures {
        for ws_dep in &resolved.workspace_dependencies {
            if *closure_id == ClosureId::Main
                && is_banned_main_external_crate(&ws_dep.crate_name.to_ascii_lowercase())
            {
                violations.push(ScopeViolation::new(
                    ViolationKind::ForbiddenDependencyEdge,
                    format!(
                        "INV-SUB-1 violation: main `[workspace.dependencies]` declares forbidden crate `{}`",
                        ws_dep.crate_name
                    ),
                ));
            }
        }
        for pkg in &resolved.packages {
            for dep in &pkg.dependencies {
                if let Some(v) = classify_dependency_edge(&pkg.name, *closure_id, dep) {
                    violations.push(v);
                }
            }
        }
    }

    // 9. Compute feature union and check against declared feature manifest (Control N4).
    let feature_map = compute_feature_map(&closures);
    if let Some(expected_features) = context.as_ref().and_then(|c| c.expected_features.as_ref()) {
        check_feature_manifest_drift(&feature_map, expected_features, &mut violations);
    }
    let feature_union = canonical_json_digest(&feature_map)
        .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.feature_union.err", b""));

    // 10. Capture CleanBuildManifest (source tree, generated sources, build scripts/proc macros, locks).
    let source_tree = hash_source_tree(&options.root, &mut violations);
    let generated_sources = collect_generated_sources(
        &options.root,
        closures
            .get(&ClosureId::Main)
            .map(|c| c.excludes.as_slice())
            .unwrap_or(&[]),
        context
            .as_ref()
            .and_then(|c| c.expected_generated_sources.as_deref()),
        &mut violations,
    );
    let build_scripts_and_proc_macros =
        collect_build_scripts_and_proc_macros(&options.root, &closures, &mut violations);
    let lock_checksums = hash_lockfiles(
        &options.root,
        options.exact_milestone.is_some(),
        &mut violations,
    );

    let build_manifest_opt = validated_runner_kind.map(|kind| CleanBuildManifest {
        source_tree,
        generated_sources,
        allowlisted_env,
        build_scripts_and_proc_macros,
        toolchain: toolchain.clone(),
        lock_checksums,
        feature_union,
        runner: RunnerReceipt {
            kind,
            host: runner_host,
            toolchain,
            clean_input_manifest: None,
        },
    });

    // 11. Route, alias, and refusal-remedy inventory checks (Controls N2, N6, N7).
    let route_inventory =
        check_routes_and_remedies(&options.root, scope_opt.as_ref(), &mut violations);

    // 12. Real-input / silent stand-in check (Control N5).
    if let Some(ref ctx) = context {
        check_real_inputs(&options.root, &ctx.real_inputs, &mut violations);
    }

    // 13. Independence-claim check (G-SCOPE-2, ADR-VERIFY-06, Control N11).
    let independence = if let Some(ind_ctx) = context.as_ref().and_then(|c| c.independence.as_ref())
    {
        validate_independence_claims(ind_ctx, &mut violations);
        ind_ctx.claims.clone()
    } else {
        vec![IndependenceClaim::Recomputation {
            pinned_inputs: source_tree,
        }]
    };

    // 14. Independent boundary oracle check (ADJ-E1-41, Control N12).
    if let Some(ref ctx) = context {
        evaluate_boundary_oracle_cases(&ctx.boundary_oracle_cases, &mut violations);
    }

    // 15. Assemble `ScopeCheckEvidence` (omitted when runner identity is absent/invalid so no
    //     fabricated `RunnerReceipt` is ever emitted).
    let scope_digest = scope_opt
        .as_ref()
        .and_then(|s| canonical_json_digest(s).ok())
        .unwrap_or_else(|| Digest::of_domain_bytes("fquarry.scope.invalid", b""));

    let ok = violations.is_empty();
    let evidence_opt = build_manifest_opt.map(|build_manifest| ScopeCheckEvidence {
        scope: scope_digest,
        target: options.target.clone(),
        build_manifest,
        passed: u64::from(ok),
        attempted: 1,
        required: 1,
        controls: Vec::new(),
        route_inventory,
        independence,
    });

    if let (true, Some(evidence)) = (ok, evidence_opt.as_ref()) {
        let ev_digest = canonical_json_digest(evidence)
            .unwrap_or_else(|_| Digest::of_domain_bytes("fquarry.evidence.err", b""));
        ScopeCheckReport {
            verdict: ProducerVerdict::PassSelfVerified {
                evidence: ev_digest,
            },
            refusal_code: None,
            exit_code: EXIT_OK,
            next_action: None,
            violations,
            evidence: evidence_opt,
        }
    } else {
        ScopeCheckReport {
            verdict: ProducerVerdict::Fail {
                refusal_code: REFUSAL_SCOPE_DIVERGENCE.to_string(),
                exit_code: EXIT_VERIFY_FAILURE,
            },
            refusal_code: Some(REFUSAL_SCOPE_DIVERGENCE.to_string()),
            exit_code: EXIT_VERIFY_FAILURE,
            next_action: Some(NEXT_ACTION_SCOPE_DIVERGENCE.to_string()),
            violations,
            evidence: evidence_opt,
        }
    }
}

/// Detect any `.github/workflows` path at any depth under `root` (skipping only `.git`).
pub fn find_github_workflows_paths(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    scan_for_github_workflows(root, root, &mut found);
    found.sort();
    found
}

fn scan_for_github_workflows(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|de| de.path())).collect();
    paths.sort();

    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == ".git" || name == "target" {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path);
        if has_github_workflows_segment(rel) {
            out.push(to_posix_rel(rel));
            continue;
        }
        if path.is_dir() {
            scan_for_github_workflows(root, &path, out);
        }
    }
}

fn has_github_workflows_segment(rel: &Path) -> bool {
    let comps: Vec<&str> = rel
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect();
    comps
        .windows(2)
        .any(|w| w[0] == ".github" && w[1] == "workflows")
}

/// Validate verification runner identity (`rch` worker or `dsr` host; zero hosted CI).
pub fn validate_runner_identity(
    kind_raw: &str,
    host: &str,
    env_map: &BTreeMap<String, String>,
    violations: &mut Vec<ScopeViolation>,
) -> Option<RunnerKind> {
    for ci_var in ["GITHUB_ACTIONS", "GITHUB_WORKFLOW", "GITHUB_RUN_ID"] {
        if env_map.contains_key(ci_var) {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidRunnerIdentity,
                format!("hosted CI environment variable `{ci_var}` is forbidden (ADR-VERIFY-08)"),
            ));
        }
    }

    let trimmed_host = host.trim();
    let lower_host = trimmed_host.to_ascii_lowercase();
    if trimmed_host.is_empty()
        || lower_host.contains("github")
        || lower_host.contains("gha-")
        || lower_host.contains("azure-pipelines")
    {
        violations.push(ScopeViolation::new(
            ViolationKind::InvalidRunnerIdentity,
            format!("invalid runner host `{host}`: must name a registered rch worker or dsr host"),
        ));
    }

    match RunnerKind::from_str(kind_raw) {
        Ok(k) => Some(k),
        Err(msg) => {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidRunnerIdentity,
                msg,
            ));
            None
        }
    }
}

/// Filter allowlisted environment variables and reject any ambient build-affecting env input.
pub fn filter_and_validate_env(
    env_map: &BTreeMap<String, String>,
    strict_env_allowlist: bool,
    violations: &mut Vec<ScopeViolation>,
) -> Vec<(String, String)> {
    let mut allowlisted = Vec::new();
    for (k, v) in env_map {
        if ALLOWLISTED_BUILD_ENV_VARS.contains(&k.as_str()) {
            allowlisted.push((k.clone(), v.clone()));
            continue;
        }
        if strict_env_allowlist || is_banned_ambient_build_env(k) {
            violations.push(ScopeViolation::new(
                ViolationKind::AmbientEnvBuildInput,
                format!(
                    "non-allowlisted ambient build environment variable `{k}` cannot enter a clean build (INV-SCOPE-2)"
                ),
            ));
        }
    }
    allowlisted.sort();
    allowlisted
}

fn is_banned_ambient_build_env(key: &str) -> bool {
    if BANNED_AMBIENT_ENV_EXACT.contains(&key) {
        return true;
    }
    if BANNED_AMBIENT_ENV_PREFIXES
        .iter()
        .any(|p| key.starts_with(p))
    {
        return true;
    }
    key.starts_with("CARGO_TARGET_")
        && (key.ends_with("_RUSTFLAGS") || key.ends_with("_LINKER") || key.ends_with("_RUNNER"))
}

/// Read and validate `rust-toolchain.toml` (stable on main; recorded M0 fallback `nightly-2026-08-31`).
pub fn read_and_validate_toolchain(
    root: &Path,
    allow_fallback_nightly: bool,
    violations: &mut Vec<ScopeViolation>,
) -> ToolchainDigest {
    let path = root.join("rust-toolchain.toml");
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidToolchainPin,
                format!("cannot read `{}`: {e}", path.display()),
            ));
            return ToolchainDigest {
                channel: String::new(),
                digest: Digest::of_domain_bytes("fquarry.toolchain.missing", b""),
            };
        }
    };

    let text = String::from_utf8_lossy(&bytes);
    let parsed: toml::Value = match toml::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidToolchainPin,
                format!("invalid TOML in `rust-toolchain.toml`: {e}"),
            ));
            return ToolchainDigest {
                channel: String::new(),
                digest: Digest::of_bytes(&bytes),
            };
        }
    };

    let channel = parsed
        .get("toolchain")
        .and_then(|t| t.get("channel"))
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string();

    let allowed_channel = channel == "stable"
        || is_stable_semver(&channel)
        || (allow_fallback_nightly && channel == "nightly-2026-08-31");
    if !allowed_channel {
        violations.push(ScopeViolation::new(
            ViolationKind::InvalidToolchainPin,
            format!(
                "main toolchain channel `{channel}` must be `stable` (or recorded M0 fallback `nightly-2026-08-31` when explicitly admitted, ADR-SUB-03)"
            ),
        ));
    }

    ToolchainDigest {
        channel,
        digest: Digest::of_bytes(&bytes),
    }
}

fn is_stable_semver(channel: &str) -> bool {
    let parts: Vec<&str> = channel.split('.').collect();
    (parts.len() == 2 || parts.len() == 3)
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn resolve_all_closures(
    root: &Path,
    violations: &mut Vec<ScopeViolation>,
) -> BTreeMap<ClosureId, ResolvedClosure> {
    let mut out = BTreeMap::new();
    for closure in [
        ClosureId::Main,
        ClosureId::Ingest,
        ClosureId::Mcp,
        ClosureId::Oracle,
    ] {
        let dir = if closure == ClosureId::Main {
            root.to_path_buf()
        } else {
            root.join(closure.rel_dir())
        };
        let manifest_path = dir.join("Cargo.toml");
        if !manifest_path.exists() {
            if closure == ClosureId::Main {
                violations.push(ScopeViolation::new(
                    ViolationKind::InvalidScopeSchema,
                    format!("missing root main manifest `{}`", manifest_path.display()),
                ));
            }
            continue;
        }
        if let Some(resolved) = resolve_closure(root, &dir, closure, violations) {
            out.insert(closure, resolved);
        }
    }
    out
}

fn resolve_closure(
    repo_root: &Path,
    closure_dir: &Path,
    closure: ClosureId,
    violations: &mut Vec<ScopeViolation>,
) -> Option<ResolvedClosure> {
    let manifest_path = closure_dir.join("Cargo.toml");
    let text = match fs::read_to_string(&manifest_path) {
        Ok(t) => t,
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("cannot read `{}`: {e}", manifest_path.display()),
            ));
            return None;
        }
    };
    let doc: toml::Value = match toml::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("invalid TOML in `{}`: {e}", manifest_path.display()),
            ));
            return None;
        }
    };

    let mut excludes = Vec::new();
    let mut workspace_dependencies = Vec::new();
    let mut member_dirs = Vec::new();

    if let Some(ws) = doc.get("workspace").and_then(|w| w.as_table()) {
        if let Some(ex) = ws.get("exclude").and_then(|v| v.as_array()) {
            for item in ex {
                if let Some(s) = item.as_str() {
                    excludes.push(s.to_string());
                }
            }
        }
        if let Some(ws_deps) = ws.get("dependencies").and_then(|v| v.as_table()) {
            extract_deps_from_table(
                ws_deps,
                "workspace.dependencies",
                &mut workspace_dependencies,
            );
        }
        if let Some(members) = ws.get("members").and_then(|v| v.as_array()) {
            for item in members {
                if let Some(pattern) = item.as_str() {
                    expand_member_pattern(closure_dir, pattern, &mut member_dirs, violations);
                }
            }
        }
    }

    let mut packages = Vec::new();
    let mut seen_manifests = BTreeSet::new();

    if doc.get("package").is_some() {
        seen_manifests.insert(manifest_path.clone());
        if let Some(pkg) = parse_package_manifest(repo_root, &manifest_path, closure, &doc) {
            packages.push(pkg);
        }
    }

    for member_dir in member_dirs {
        let member_manifest = member_dir.join("Cargo.toml");
        if !seen_manifests.insert(member_manifest.clone()) {
            continue;
        }
        match fs::read_to_string(&member_manifest) {
            Ok(member_text) => match toml::from_str::<toml::Value>(&member_text) {
                Ok(member_doc) => {
                    if let Some(pkg) =
                        parse_package_manifest(repo_root, &member_manifest, closure, &member_doc)
                    {
                        packages.push(pkg);
                    } else {
                        violations.push(ScopeViolation::new(
                            ViolationKind::InvalidScopeSchema,
                            format!(
                                "workspace member `{}` has no `[package]` table",
                                member_manifest.display()
                            ),
                        ));
                    }
                }
                Err(e) => violations.push(ScopeViolation::new(
                    ViolationKind::InvalidScopeSchema,
                    format!("invalid TOML in `{}`: {e}", member_manifest.display()),
                )),
            },
            Err(e) => violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!(
                    "cannot read workspace member manifest `{}`: {e}",
                    member_manifest.display()
                ),
            )),
        }
    }

    packages.sort_by(|a, b| a.name.cmp(&b.name));
    Some(ResolvedClosure {
        closure,
        excludes,
        packages,
        workspace_dependencies,
    })
}

fn expand_member_pattern(
    closure_dir: &Path,
    pattern: &str,
    out: &mut Vec<PathBuf>,
    violations: &mut Vec<ScopeViolation>,
) {
    if let Some(prefix) = pattern.strip_suffix("/*") {
        let parent = closure_dir.join(prefix);
        match fs::read_dir(&parent) {
            Ok(entries) => {
                let mut dirs: Vec<PathBuf> = entries
                    .filter_map(|e| e.ok().map(|de| de.path()))
                    .filter(|p| p.is_dir() && p.join("Cargo.toml").exists())
                    .collect();
                dirs.sort();
                out.extend(dirs);
            }
            Err(e) => violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("cannot expand workspace glob `{pattern}`: {e}"),
            )),
        }
    } else {
        out.push(closure_dir.join(pattern));
    }
}

fn parse_package_manifest(
    repo_root: &Path,
    manifest_path: &Path,
    closure: ClosureId,
    doc: &toml::Value,
) -> Option<ResolvedPackage> {
    let pkg_table = doc.get("package")?.as_table()?;
    let name = pkg_table.get("name")?.as_str()?.to_string();
    let pkg_dir = manifest_path.parent().unwrap_or(repo_root);
    let manifest_rel = to_posix_rel(
        manifest_path
            .strip_prefix(repo_root)
            .unwrap_or(manifest_path),
    );

    let mut dependencies = Vec::new();
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(tbl) = doc.get(section).and_then(|v| v.as_table()) {
            extract_deps_from_table(tbl, section, &mut dependencies);
        }
    }
    if let Some(targets) = doc.get("target").and_then(|v| v.as_table()) {
        for (cfg_key, cfg_val) in targets {
            if let Some(cfg_tbl) = cfg_val.as_table() {
                for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
                    if let Some(tbl) = cfg_tbl.get(section).and_then(|v| v.as_table()) {
                        let label = format!("target.{cfg_key}.{section}");
                        extract_deps_from_table(tbl, &label, &mut dependencies);
                    }
                }
            }
        }
    }

    let mut declared_features = BTreeMap::new();
    if let Some(feat_tbl) = doc.get("features").and_then(|v| v.as_table()) {
        for (fname, fval) in feat_tbl {
            let mut items: Vec<String> = fval
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default();
            items.sort();
            declared_features.insert(fname.clone(), items);
        }
    }

    let mut build_script_rel_paths = Vec::new();
    match pkg_table.get("build") {
        Some(toml::Value::Boolean(false)) => {}
        Some(toml::Value::String(custom)) => {
            let bp = pkg_dir.join(custom);
            if bp.exists() {
                build_script_rel_paths
                    .push(to_posix_rel(bp.strip_prefix(repo_root).unwrap_or(&bp)));
            }
        }
        _ => {
            let default_bp = pkg_dir.join("build.rs");
            if default_bp.exists() {
                build_script_rel_paths.push(to_posix_rel(
                    default_bp.strip_prefix(repo_root).unwrap_or(&default_bp),
                ));
            }
        }
    }

    let is_proc_macro = doc
        .get("lib")
        .and_then(|l| l.get("proc-macro"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    Some(ResolvedPackage {
        name,
        closure,
        manifest_rel_path: manifest_rel,
        dependencies,
        declared_features,
        build_script_rel_paths,
        is_proc_macro,
    })
}

fn extract_deps_from_table(
    tbl: &toml::map::Map<String, toml::Value>,
    section: &str,
    out: &mut Vec<ResolvedDependency>,
) {
    for (dep_key, dep_val) in tbl {
        let mut crate_name = dep_key.clone();
        let mut default_features = true;
        let mut features = Vec::new();

        if let Some(dt) = dep_val.as_table() {
            if let Some(real_pkg) = dt.get("package").and_then(|v| v.as_str()) {
                crate_name = real_pkg.to_string();
            }
            if let Some(df) = dt
                .get("default-features")
                .or_else(|| dt.get("default_features"))
                .and_then(|v| v.as_bool())
            {
                default_features = df;
            }
            if let Some(farr) = dt.get("features").and_then(|v| v.as_array()) {
                for item in farr {
                    if let Some(s) = item.as_str() {
                        features.push(s.to_string());
                    }
                }
            }
        }
        features.sort();
        features.dedup();
        out.push(ResolvedDependency {
            crate_name,
            section: section.to_string(),
            default_features,
            features,
        });
    }
}

fn compute_feature_map(
    closures: &BTreeMap<ClosureId, ResolvedClosure>,
) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (cid, rc) in closures {
        for dep in &rc.workspace_dependencies {
            let entry = map
                .entry(format!("{cid}:workspace:{}", dep.crate_name))
                .or_default();
            if dep.default_features {
                entry.insert("default".to_string());
            }
            for f in &dep.features {
                entry.insert(f.clone());
            }
        }
        for pkg in &rc.packages {
            let pkg_entry = map.entry(format!("{cid}:{}", pkg.name)).or_default();
            for fname in pkg.declared_features.keys() {
                pkg_entry.insert(format!("declared:{fname}"));
            }
            for dep in &pkg.dependencies {
                let dep_entry = map
                    .entry(format!("{cid}:{}:{}", pkg.name, dep.crate_name))
                    .or_default();
                if dep.default_features {
                    dep_entry.insert("default".to_string());
                }
                for f in &dep.features {
                    dep_entry.insert(f.clone());
                }
            }
        }
    }
    map.into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect()
}

fn check_feature_manifest_drift(
    actual: &BTreeMap<String, Vec<String>>,
    expected: &BTreeMap<String, Vec<String>>,
    violations: &mut Vec<ScopeViolation>,
) {
    let mut expected_norm: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (k, v) in expected {
        let mut sorted = v.clone();
        sorted.sort();
        sorted.dedup();
        expected_norm.insert(k.clone(), sorted);
    }

    for (k, actual_feats) in actual {
        match expected_norm.get(k) {
            None => violations.push(ScopeViolation::new(
                ViolationKind::DriftedFeatureManifest,
                format!("undeclared feature entry `{k}` ({actual_feats:?}) drifted from manifest"),
            )),
            Some(exp_feats) if exp_feats != actual_feats => violations.push(ScopeViolation::new(
                ViolationKind::DriftedFeatureManifest,
                format!(
                    "feature drift on `{k}`: expected {exp_feats:?}, observed {actual_feats:?}"
                ),
            )),
            _ => {}
        }
    }
    for k in expected_norm.keys() {
        if !actual.contains_key(k) {
            violations.push(ScopeViolation::new(
                ViolationKind::DriftedFeatureManifest,
                format!("expected feature manifest entry `{k}` missing from resolved workspace"),
            ));
        }
    }
}

/// Hash all tracked-class files under `root` deterministically.
pub fn hash_source_tree(root: &Path, violations: &mut Vec<ScopeViolation>) -> Digest {
    let mut entries = Vec::new();
    collect_source_files(root, root, &mut entries, violations);
    entries.sort();
    let payload = to_canonical_json_bytes(&entries).unwrap_or_default();
    Digest::of_domain_bytes("fquarry.clean_build.source_tree.v1", &payload)
}

fn collect_source_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<PathDigest>,
    violations: &mut Vec<ScopeViolation>,
) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|de| de.path())).collect();
    paths.sort();

    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if path.is_dir() {
            if SOURCE_TREE_SKIP_DIRS.contains(&name) {
                continue;
            }
            collect_source_files(root, &path, out, violations);
        } else if path.is_file() {
            if name == ".DS_Store" {
                continue;
            }
            let rel = to_posix_rel(path.strip_prefix(root).unwrap_or(&path));
            match fs::read(&path) {
                Ok(bytes) => out.push(PathDigest {
                    path: rel,
                    digest: Digest::of_bytes(&bytes),
                }),
                Err(e) => violations.push(ScopeViolation::new(
                    ViolationKind::InvalidScopeSchema,
                    format!("cannot hash source file `{rel}`: {e}"),
                )),
            }
        }
    }
}

fn collect_generated_sources(
    root: &Path,
    excluded_rel_prefixes: &[String],
    expected_generated: Option<&[PathDigest]>,
    violations: &mut Vec<ScopeViolation>,
) -> Vec<PathDigest> {
    let mut found_map: BTreeMap<String, Digest> = BTreeMap::new();
    scan_generated_files(
        root,
        root,
        excluded_rel_prefixes,
        &mut found_map,
        violations,
    );

    if let Some(expected_list) = expected_generated {
        let mut expected_map: BTreeMap<String, Digest> = BTreeMap::new();
        for item in expected_list {
            expected_map.insert(item.path.clone(), item.digest);
            let full = root.join(&item.path);
            match fs::read(&full) {
                Ok(bytes) => {
                    let actual_digest = Digest::of_bytes(&bytes);
                    found_map.insert(item.path.clone(), actual_digest);
                    if actual_digest != item.digest {
                        violations.push(ScopeViolation::new(
                            ViolationKind::MutatedUntrackedGeneratedSource,
                            format!(
                                "generated source `{}` digest drifted: expected {}, observed {}",
                                item.path, item.digest, actual_digest
                            ),
                        ));
                    }
                }
                Err(_) => violations.push(ScopeViolation::new(
                    ViolationKind::MutatedUntrackedGeneratedSource,
                    format!("expected generated source `{}` is missing", item.path),
                )),
            }
        }
        for (path, digest) in &found_map {
            if !expected_map.contains_key(path) {
                violations.push(ScopeViolation::new(
                    ViolationKind::MutatedUntrackedGeneratedSource,
                    format!(
                        "untracked generated source `{path}` (digest {digest}) found outside declared projections"
                    ),
                ));
            }
        }
    }

    found_map
        .into_iter()
        .map(|(path, digest)| PathDigest { path, digest })
        .collect()
}

fn scan_generated_files(
    root: &Path,
    dir: &Path,
    excluded_rel_prefixes: &[String],
    out: &mut BTreeMap<String, Digest>,
    violations: &mut Vec<ScopeViolation>,
) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|de| de.path())).collect();
    paths.sort();

    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let rel = to_posix_rel(path.strip_prefix(root).unwrap_or(&path));
        if excluded_rel_prefixes
            .iter()
            .any(|p| p == "crates/xtask/tests/scope_controls" && rel == *p)
        {
            continue;
        }
        if path.is_dir() {
            if SOURCE_TREE_SKIP_DIRS.contains(&name) {
                continue;
            }
            scan_generated_files(root, &path, excluded_rel_prefixes, out, violations);
        } else if path.is_file() && is_generated_source_path(&rel, name) {
            match fs::read(&path) {
                Ok(bytes) => {
                    out.insert(rel, Digest::of_bytes(&bytes));
                }
                Err(e) => violations.push(ScopeViolation::new(
                    ViolationKind::MutatedUntrackedGeneratedSource,
                    format!("cannot read generated source `{rel}`: {e}"),
                )),
            }
        }
    }
}

fn is_generated_source_path(rel_posix: &str, file_name: &str) -> bool {
    rel_posix.starts_with("generated/")
        || rel_posix.contains("/generated/")
        || file_name.starts_with("generated_") && file_name.ends_with(".rs")
        || file_name.ends_with("_generated.rs")
}

fn collect_build_scripts_and_proc_macros(
    root: &Path,
    closures: &BTreeMap<ClosureId, ResolvedClosure>,
    violations: &mut Vec<ScopeViolation>,
) -> Vec<PathDigest> {
    let mut map: BTreeMap<String, Digest> = BTreeMap::new();
    for rc in closures.values() {
        for pkg in &rc.packages {
            for bp in &pkg.build_script_rel_paths {
                let full = root.join(bp);
                match fs::read(&full) {
                    Ok(bytes) => {
                        map.insert(bp.clone(), Digest::of_bytes(&bytes));
                    }
                    Err(e) => violations.push(ScopeViolation::new(
                        ViolationKind::InvalidScopeSchema,
                        format!("cannot hash build script `{bp}`: {e}"),
                    )),
                }
            }
            if pkg.is_proc_macro {
                let manifest_full = root.join(&pkg.manifest_rel_path);
                if let Ok(bytes) = fs::read(&manifest_full) {
                    map.insert(pkg.manifest_rel_path.clone(), Digest::of_bytes(&bytes));
                }
                if let Some(pkg_dir) = manifest_full.parent() {
                    let src_dir = pkg_dir.join("src");
                    if src_dir.is_dir() {
                        collect_rs_files_under(root, &src_dir, &mut map);
                    }
                }
            }
        }
    }
    map.into_iter()
        .map(|(path, digest)| PathDigest { path, digest })
        .collect()
}

fn collect_rs_files_under(root: &Path, dir: &Path, out: &mut BTreeMap<String, Digest>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|de| de.path())).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_rs_files_under(root, &path, out);
        } else if path.is_file()
            && path.extension().and_then(|e| e.to_str()) == Some("rs")
            && let Ok(bytes) = fs::read(&path)
        {
            let rel = to_posix_rel(path.strip_prefix(root).unwrap_or(&path));
            out.insert(rel, Digest::of_bytes(&bytes));
        }
    }
}

fn hash_lockfiles(
    root: &Path,
    require_main_lock: bool,
    violations: &mut Vec<ScopeViolation>,
) -> Digest {
    let candidates = [
        "Cargo.lock",
        "ingest/Cargo.lock",
        "mcp/Cargo.lock",
        "oracle/Cargo.lock",
    ];
    let mut entries = Vec::new();
    for rel in candidates {
        let full = root.join(rel);
        if full.exists() {
            match fs::read(&full) {
                Ok(bytes) => entries.push(PathDigest {
                    path: rel.to_string(),
                    digest: Digest::of_bytes(&bytes),
                }),
                Err(e) => violations.push(ScopeViolation::new(
                    ViolationKind::InvalidLockfile,
                    format!("cannot read lockfile `{rel}`: {e}"),
                )),
            }
        } else if rel == "Cargo.lock" && require_main_lock {
            violations.push(ScopeViolation::new(
                ViolationKind::InvalidLockfile,
                "required main `Cargo.lock` missing in exact --milestone mode",
            ));
        }
    }
    let payload = to_canonical_json_bytes(&entries).unwrap_or_default();
    Digest::of_domain_bytes("fquarry.clean_build.lock_checksums.v1", &payload)
}

#[derive(Clone, Debug)]
struct ActiveFlagConstraint {
    takes_value: bool,
    allowed_values: Option<BTreeSet<String>>,
}

fn check_routes_and_remedies(
    root: &Path,
    scope: Option<&MilestoneScope>,
    violations: &mut Vec<ScopeViolation>,
) -> Digest {
    let verbs_path = root.join("registries/verbs.toml");
    let refusals_path = root.join("registries/refusals.toml");

    let mut active_verbs: BTreeMap<String, VerbEntry> = BTreeMap::new();
    let mut active_flag_constraints: BTreeMap<String, BTreeMap<String, ActiveFlagConstraint>> =
        BTreeMap::new();
    let mut active_aliases: BTreeMap<String, String> = BTreeMap::new();
    let mut parsed_remedies: BTreeMap<String, String> = BTreeMap::new();

    if verbs_path.exists() {
        match fs::read_to_string(&verbs_path) {
            Ok(text) => {
                let is_fmt_verbs_v1 = toml::from_str::<toml::Value>(&text)
                    .ok()
                    .and_then(|v| v.as_table().map(|t| t.contains_key("schema_version")))
                    .unwrap_or(false);
                if is_fmt_verbs_v1 {
                    match crate::gen_verbs::parse_and_validate_verbs_registry(&text) {
                        Ok(reg) => {
                            let allowed_verbs: BTreeSet<&str> = scope
                                .map(|s| s.verbs.iter().map(|v| v.0.as_str()).collect())
                                .unwrap_or_default();
                            let active_milestone =
                                scope.map(|s| s.milestone).unwrap_or(Milestone::M0);

                            let mut verbs_by_id: BTreeMap<&str, &crate::gen_verbs::VerbSpec> =
                                BTreeMap::new();
                            for v in &reg.verbs {
                                verbs_by_id.insert(v.id.0.as_str(), v);
                            }

                            for v in &reg.verbs {
                                let in_scope_allowlist = allowed_verbs.contains(v.id.0.as_str());
                                if in_scope_allowlist && v.milestone > active_milestone {
                                    violations.push(ScopeViolation::new(
                                        ViolationKind::OutOfMilestoneVerb,
                                        format!(
                                            "scope.toml binds verb `{}` whose milestone {} exceeds active milestone {active_milestone}",
                                            v.id.0, v.milestone
                                        ),
                                    ));
                                    continue;
                                }
                                let admitted =
                                    v.milestone <= active_milestone && in_scope_allowlist;
                                if !admitted {
                                    continue;
                                }

                                let aliases: Vec<String> =
                                    v.aliases.iter().map(|a| a.display_spaced()).collect();

                                // Only `fquarry` binary verbs enter `active_verbs` for `fquarry ...`
                                // refusal-remedy validation; non-`fquarry` binaries (e.g. `fquarry-verify`)
                                // must never validate as `fquarry <subcommand>` remedies.
                                if v.binary != crate::gen_verbs::PRIMARY_CLI_BINARY {
                                    for a in aliases {
                                        active_aliases
                                            .insert(format!("{} {a}", v.binary), v.id.0.clone());
                                    }
                                    continue;
                                }

                                let mut flags: Vec<String> = Vec::new();
                                let mut constraints: BTreeMap<String, ActiveFlagConstraint> =
                                    BTreeMap::new();
                                for f in &v.flags {
                                    let eff_flag_ms = f.milestone.unwrap_or(v.milestone);
                                    if eff_flag_ms > active_milestone {
                                        continue;
                                    }
                                    let allowed_values = if f.allowed_values.is_empty() {
                                        None
                                    } else {
                                        let vals: BTreeSet<String> = f
                                            .allowed_values
                                            .iter()
                                            .filter(|opt| {
                                                opt.milestone.unwrap_or(eff_flag_ms)
                                                    <= active_milestone
                                            })
                                            .map(|opt| opt.value.clone())
                                            .collect();
                                        if vals.is_empty() {
                                            // Match gen_verbs: omit flags whose declared allowed_values
                                            // all exceed active_milestone.
                                            continue;
                                        }
                                        Some(vals)
                                    };
                                    flags.push(f.name.clone());
                                    constraints.insert(
                                        f.name.clone(),
                                        ActiveFlagConstraint {
                                            takes_value: f.takes_value,
                                            allowed_values,
                                        },
                                    );
                                }

                                flags.push("--json".to_string());
                                constraints.insert(
                                    "--json".to_string(),
                                    ActiveFlagConstraint {
                                        takes_value: false,
                                        allowed_values: None,
                                    },
                                );

                                let mut world_vals = BTreeSet::new();
                                if v.worlds.sim {
                                    world_vals.insert("Sim".to_string());
                                }
                                if v.worlds.replay {
                                    world_vals.insert("Replay".to_string());
                                }
                                if v.worlds.shadow {
                                    world_vals.insert("Shadow".to_string());
                                }
                                if v.worlds.reality {
                                    world_vals.insert("Reality".to_string());
                                }
                                flags.push("--world".to_string());
                                constraints.insert(
                                    "--world".to_string(),
                                    ActiveFlagConstraint {
                                        takes_value: true,
                                        allowed_values: Some(world_vals),
                                    },
                                );

                                flags.sort();
                                flags.dedup();

                                let entry = VerbEntry {
                                    id: v.id.0.clone(),
                                    command: v.name.display_spaced(),
                                    unlock_milestone: v.milestone,
                                    active: true,
                                    owner: v.owner.clone(),
                                    proof: v.proof.clone(),
                                    flags,
                                    aliases: aliases.clone(),
                                };
                                for a in aliases {
                                    active_aliases.insert(a, v.id.0.clone());
                                }
                                active_flag_constraints.insert(v.id.0.clone(), constraints);
                                active_verbs.insert(v.id.0.clone(), entry);
                            }

                            for alias in &reg.aliases {
                                let target_opt =
                                    verbs_by_id.get(alias.target_verb.0.as_str()).copied();
                                // Match gen_verbs: an alias with omitted milestone inherits its target's milestone.
                                let alias_ms = alias
                                    .milestone
                                    .or_else(|| target_opt.map(|t| t.milestone))
                                    .unwrap_or(Milestone::M0);
                                if alias_ms > active_milestone {
                                    continue;
                                }
                                let target_admitted = target_opt.is_some_and(|t| {
                                    t.milestone <= active_milestone
                                        && allowed_verbs.contains(t.id.0.as_str())
                                        && t.binary == alias.binary
                                });
                                if target_admitted {
                                    let alias_key = if alias.binary
                                        == crate::gen_verbs::PRIMARY_CLI_BINARY
                                    {
                                        alias.alias.display_spaced()
                                    } else {
                                        format!("{} {}", alias.binary, alias.alias.display_spaced())
                                    };
                                    active_aliases.insert(alias_key, alias.target_verb.0.clone());
                                } else {
                                    violations.push(ScopeViolation::new(
                                        ViolationKind::ActiveAliasToUnavailableRoute,
                                        format!(
                                            "active alias `{}` (binary `{}`) points to unavailable route `{}` at {active_milestone}",
                                            alias.alias.display_spaced(),
                                            alias.binary,
                                            alias.target_verb.0
                                        ),
                                    ));
                                }
                            }

                            // Verify `crates/fquarry-cli/src/generated/verbs.rs` matches `xtask gen-verbs`
                            // byte-for-byte whenever the CLI crate or generated table is present in the tree.
                            if let Some(scope_ref) = scope {
                                let generated_rel = "crates/fquarry-cli/src/generated/verbs.rs";
                                let generated_path = root.join(generated_rel);
                                let cli_manifest_path = root.join("crates/fquarry-cli/Cargo.toml");
                                if generated_path.exists() || cli_manifest_path.exists() {
                                    let reg_digest = Digest::of_bytes(text.as_bytes());
                                    let scope_digest = fs::read(root.join("registries/scope.toml"))
                                        .map(|b| Digest::of_bytes(&b))
                                        .unwrap_or_else(|_| {
                                            canonical_json_digest(scope_ref).unwrap_or_else(|_| {
                                                Digest::of_domain_bytes(
                                                    "fquarry.scope.invalid",
                                                    b"",
                                                )
                                            })
                                        });
                                    let proj = crate::gen_verbs::join_verbs_with_scope(
                                        &reg,
                                        scope_ref,
                                        reg_digest,
                                        scope_digest,
                                    );
                                    let expected_src =
                                        crate::gen_verbs::generate_verbs_module_source(&proj);
                                    match fs::read(&generated_path) {
                                        Ok(actual_bytes) => {
                                            if actual_bytes != expected_src.as_bytes() {
                                                let expected_digest =
                                                    Digest::of_bytes(expected_src.as_bytes());
                                                let actual_digest = Digest::of_bytes(&actual_bytes);
                                                violations.push(ScopeViolation::new(
                                                    ViolationKind::MutatedUntrackedGeneratedSource,
                                                    format!(
                                                        "generated CLI verb table `{generated_rel}` drifted from `xtask gen-verbs` output (expected {expected_digest}, found {actual_digest})"
                                                    ),
                                                ));
                                            }
                                        }
                                        Err(e) => {
                                            violations.push(ScopeViolation::new(
                                                ViolationKind::MutatedUntrackedGeneratedSource,
                                                format!(
                                                    "missing or unreadable generated CLI verb table `{generated_rel}`: {e}"
                                                ),
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                        Err(errs) => {
                            for err in errs {
                                violations.push(ScopeViolation::new(
                                    ViolationKind::InvalidScopeSchema,
                                    format!("invalid `registries/verbs.toml` (FMT-VERBS-1): {err}"),
                                ));
                            }
                        }
                    }
                } else {
                    match toml::from_str::<VerbsRegistryFixture>(&text) {
                        Ok(reg) => {
                            let allowed_verbs: BTreeSet<&str> = scope
                                .map(|s| s.verbs.iter().map(|v| v.0.as_str()).collect())
                                .unwrap_or_default();
                            let active_milestone =
                                scope.map(|s| s.milestone).unwrap_or(Milestone::M0);

                            let mut verbs_by_id: BTreeMap<String, &VerbEntry> = BTreeMap::new();
                            for v in &reg.verbs {
                                verbs_by_id.insert(v.id.clone(), v);
                                if v.active {
                                    if v.unlock_milestone > active_milestone {
                                        violations.push(ScopeViolation::new(
                                            ViolationKind::OutOfMilestoneVerb,
                                            format!(
                                                "active verb `{}` unlocks at {}, not admitted at {active_milestone}",
                                                v.id, v.unlock_milestone
                                            ),
                                        ));
                                    }
                                    if !allowed_verbs.contains(v.id.as_str()) {
                                        violations.push(ScopeViolation::new(
                                            ViolationKind::OutOfMilestoneVerb,
                                            format!(
                                                "active verb `{}` is absent from registries/scope.toml `verbs` allowlist",
                                                v.id
                                            ),
                                        ));
                                    }
                                    if v.owner.trim().is_empty() || v.proof.trim().is_empty() {
                                        violations.push(ScopeViolation::new(
                                            ViolationKind::OutOfMilestoneVerb,
                                            format!(
                                                "active verb `{}` is missing required owner or proof binding (G-SCOPE-1)",
                                                v.id
                                            ),
                                        ));
                                    }
                                    active_verbs.insert(v.id.clone(), v.clone());
                                    for alias in &v.aliases {
                                        active_aliases.insert(alias.clone(), v.id.clone());
                                    }
                                }
                            }

                            for alias in &reg.aliases {
                                if !alias.active {
                                    continue;
                                }
                                let valid_target =
                                    verbs_by_id.get(&alias.target_verb).is_some_and(|tv| {
                                        tv.active
                                            && tv.unlock_milestone <= active_milestone
                                            && allowed_verbs.contains(tv.id.as_str())
                                    });
                                if !valid_target {
                                    violations.push(ScopeViolation::new(
                                        ViolationKind::ActiveAliasToUnavailableRoute,
                                        format!(
                                            "active alias `{}` points to unavailable route `{}` at {active_milestone}",
                                            alias.alias, alias.target_verb
                                        ),
                                    ));
                                } else {
                                    active_aliases
                                        .insert(alias.alias.clone(), alias.target_verb.clone());
                                }
                            }
                        }
                        Err(e) => violations.push(ScopeViolation::new(
                            ViolationKind::InvalidScopeSchema,
                            format!("invalid `registries/verbs.toml`: {e}"),
                        )),
                    }
                }
            }
            Err(e) => violations.push(ScopeViolation::new(
                ViolationKind::InvalidScopeSchema,
                format!("cannot read `registries/verbs.toml`: {e}"),
            )),
        }
    }

    if refusals_path.exists() {
        match fs::read_to_string(&refusals_path) {
            Ok(text) => match toml::from_str::<RefusalsRegistryFixture>(&text) {
                Ok(reg) => {
                    for entry in &reg.refusals {
                        if entry.exit == 1 {
                            violations.push(ScopeViolation::new(
                                ViolationKind::UnparseableRefusalRemedy,
                                format!("refusal `{}` uses forbidden exit code 1", entry.code),
                            ));
                        }
                        if let Err(reason) = parse_and_validate_remedy_with_constraints(
                            &entry.remedy,
                            &active_verbs,
                            (!active_flag_constraints.is_empty())
                                .then_some(&active_flag_constraints),
                        ) {
                            violations.push(ScopeViolation::new(
                                ViolationKind::UnparseableRefusalRemedy,
                                format!(
                                    "refusal `{}` remedy `{}` failed validation: {reason}",
                                    entry.code, entry.remedy
                                ),
                            ));
                        } else {
                            parsed_remedies.insert(entry.code.clone(), entry.remedy.clone());
                        }
                    }
                }
                Err(e) => violations.push(ScopeViolation::new(
                    ViolationKind::UnparseableRefusalRemedy,
                    format!("invalid `registries/refusals.toml`: {e}"),
                )),
            },
            Err(e) => violations.push(ScopeViolation::new(
                ViolationKind::UnparseableRefusalRemedy,
                format!("cannot read `registries/refusals.toml`: {e}"),
            )),
        }
    }

    #[derive(Serialize)]
    struct RouteInventorySnapshot<'a> {
        verbs: &'a BTreeMap<String, VerbEntry>,
        aliases: &'a BTreeMap<String, String>,
        remedies: &'a BTreeMap<String, String>,
    }

    let snap = RouteInventorySnapshot {
        verbs: &active_verbs,
        aliases: &active_aliases,
        remedies: &parsed_remedies,
    };
    let bytes = to_canonical_json_bytes(&snap).unwrap_or_default();
    Digest::of_domain_bytes("fquarry.route_inventory.v1", &bytes)
}

/// Strictly parse and validate a refusal remedy CLI string against active admitted verbs.
pub fn parse_and_validate_remedy(
    remedy: &str,
    active_verbs: &BTreeMap<String, VerbEntry>,
) -> Result<(), String> {
    parse_and_validate_remedy_with_constraints(remedy, active_verbs, None)
}

fn parse_and_validate_remedy_with_constraints(
    remedy: &str,
    active_verbs: &BTreeMap<String, VerbEntry>,
    flag_constraints: Option<&BTreeMap<String, BTreeMap<String, ActiveFlagConstraint>>>,
) -> Result<(), String> {
    let tokens = tokenize_remedy_command(remedy)?;
    if tokens.len() < 2 {
        return Err("remedy must invoke `fquarry <route>...`".to_string());
    }
    if tokens[0] != "fquarry" {
        return Err(format!(
            "remedy executable must be `fquarry`, got `{}`",
            tokens[0]
        ));
    }

    // Match longest active verb command prefix (e.g., `robot-docs refusal` before `robot-docs`).
    let mut matched: Option<(&VerbEntry, usize)> = None;
    for verb in active_verbs.values() {
        let cmd_tokens: Vec<&str> = verb.command.split_whitespace().collect();
        if cmd_tokens.is_empty() || tokens.len() < 1 + cmd_tokens.len() {
            continue;
        }
        let matches = cmd_tokens
            .iter()
            .enumerate()
            .all(|(i, tok)| tokens[1 + i] == *tok);
        if matches {
            let replace = matched.is_none_or(|(_, prev_len)| cmd_tokens.len() > prev_len);
            if replace {
                matched = Some((verb, cmd_tokens.len()));
            }
        }
    }

    let Some((verb, consumed)) = matched else {
        return Err(format!(
            "remedy `{remedy}` does not match any active admitted verb route"
        ));
    };

    let allowed_flags: BTreeSet<&str> = verb.flags.iter().map(String::as_str).collect();
    let verb_constraints = flag_constraints.and_then(|all| all.get(&verb.id));
    let rest = &tokens[1 + consumed..];
    let mut idx = 0usize;
    while idx < rest.len() {
        let tok = rest[idx].as_str();
        if tok == "--" {
            break;
        }
        if tok.starts_with('-') && tok != "-" {
            let (flag_name, inline_val) = match tok.split_once('=') {
                Some((name, val)) => (name, Some(val)),
                None => (tok, None),
            };
            if !allowed_flags.contains(flag_name) {
                return Err(format!(
                    "flag `{flag_name}` is not declared for active verb `{}`",
                    verb.id
                ));
            }
            if let Some(constraint) = verb_constraints.and_then(|m| m.get(flag_name)) {
                if !constraint.takes_value {
                    if inline_val.is_some() {
                        return Err(format!(
                            "boolean flag `{flag_name}` on active verb `{}` does not accept a value",
                            verb.id
                        ));
                    }
                    idx += 1;
                } else {
                    let val = match inline_val {
                        Some(v) => {
                            idx += 1;
                            v
                        }
                        None => {
                            let Some(next) = rest.get(idx + 1) else {
                                return Err(format!(
                                    "flag `{flag_name}` on active verb `{}` requires a value",
                                    verb.id
                                ));
                            };
                            idx += 2;
                            next.as_str()
                        }
                    };
                    if let Some(ref allowed_vals) = constraint.allowed_values
                        && !allowed_vals.contains(val)
                    {
                        return Err(format!(
                            "value `{val}` is not admitted for flag `{flag_name}` on active verb `{}`",
                            verb.id
                        ));
                    }
                }
            } else {
                idx += 1;
            }
        } else {
            idx += 1;
        }
    }
    Ok(())
}

fn tokenize_remedy_command(input: &str) -> Result<Vec<String>, String> {
    if input.trim().is_empty() {
        return Err("empty remedy command".to_string());
    }
    if input.chars().any(|c| c.is_control()) {
        return Err("control characters rejected in remedy command".to_string());
    }

    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else {
                    current.push(c);
                }
            }
            None => match c {
                '\'' | '"' => quote = Some(c),
                ';' | '|' | '&' | '`' => {
                    return Err(format!("shell metacharacter `{c}` forbidden in remedy"));
                }
                '$' if chars.peek() == Some(&'(') => {
                    return Err("command substitution `$()` forbidden in remedy".to_string());
                }
                c if c.is_whitespace() => {
                    if !current.is_empty() {
                        tokens.push(std::mem::take(&mut current));
                    }
                }
                _ => current.push(c),
            },
        }
    }

    if let Some(q) = quote {
        return Err(format!("unclosed quote `{q}` in remedy command"));
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    Ok(tokens)
}

fn check_real_inputs(root: &Path, inputs: &[RealInputEntry], violations: &mut Vec<ScopeViolation>) {
    for input in inputs {
        if !input.required_real {
            continue;
        }
        if input.synthetic
            || input.stand_in
            || input.lane.eq_ignore_ascii_case("synthetic")
            || input.origin == "RealEntityAnalog"
            || input.origin == "Transferred"
        {
            violations.push(ScopeViolation::new(
                ViolationKind::SilentStandInForMissingRealInput,
                format!(
                    "real input `{}` uses forbidden stand-in/synthetic provenance (lane={}, origin={}, synthetic={}, stand_in={})",
                    input.id, input.lane, input.origin, input.synthetic, input.stand_in
                ),
            ));
            continue;
        }
        let full = root.join(&input.path);
        match fs::read(&full) {
            Ok(bytes) => {
                let actual = Digest::of_bytes(&bytes);
                if actual != input.expected_digest {
                    violations.push(ScopeViolation::new(
                        ViolationKind::SilentStandInForMissingRealInput,
                        format!(
                            "real input `{}` at `{}` digest mismatch: expected {}, observed {}",
                            input.id, input.path, input.expected_digest, actual
                        ),
                    ));
                }
            }
            Err(_) => violations.push(ScopeViolation::new(
                ViolationKind::SilentStandInForMissingRealInput,
                format!(
                    "required real input `{}` missing at `{}` (no stand-in permitted)",
                    input.id, input.path
                ),
            )),
        }
    }
}

/// Validate typed independence claims (G-SCOPE-2, INV-SCOPE-2, ADR-VERIFY-06).
///
/// A UID change alone supplies `Custody` only, never `Implementation` or `EmpiricalMeasurement`.
pub fn validate_independence_claims(
    ctx: &IndependenceContext,
    violations: &mut Vec<ScopeViolation>,
) {
    for claim in &ctx.claims {
        match claim {
            IndependenceClaim::Custody { principal, storage } => {
                if principal.0.trim().is_empty() || storage.0.trim().is_empty() {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "Custody independence claim requires non-empty principal and storage",
                    ));
                }
                if ctx.producer_uid == ctx.verifier_uid {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "Custody independence claim requires distinct producer and verifier UIDs",
                    ));
                }
            }
            IndependenceClaim::Recomputation { .. } => {}
            IndependenceClaim::Implementation { oracle, derivation } => {
                if ctx.uid_only_rerun {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "UID-only rerun cannot claim `Implementation` independence (ADR-VERIFY-06)",
                    ));
                }
                if oracle.0.trim().is_empty() {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "`Implementation` independence requires a non-empty independent oracle ref",
                    ));
                }
                if ctx.oracle_uses_producer_code {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "`Implementation` independence violated: oracle derives from producer code",
                    ));
                }
                if ctx.producer_source_digest == Some(*derivation) {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "`Implementation` independence violated: derivation digest matches producer source digest",
                    ));
                }
            }
            IndependenceClaim::EmpiricalMeasurement { observation } => {
                if ctx.uid_only_rerun {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "UID-only rerun cannot claim `EmpiricalMeasurement` independence (ADR-VERIFY-06)",
                    ));
                }
                if observation.0.trim().is_empty() {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "`EmpiricalMeasurement` independence requires a non-empty observation ref",
                    ));
                }
                if ctx.observation_from_sut || ctx.observation_synthetic {
                    violations.push(ScopeViolation::new(
                        ViolationKind::InvalidIndependenceClaim,
                        "`EmpiricalMeasurement` independence violated: observation is synthetic or produced by SUT",
                    ));
                }
            }
        }
    }
}

/// Evaluate candidate shared domain helper outputs against `xtask`'s independent exact-integer
/// boundary oracle (ADJ-E1-41, Control N12, plan §9).
pub fn evaluate_boundary_oracle_cases(
    cases: &[BoundaryOracleCase],
    violations: &mut Vec<ScopeViolation>,
) {
    // Exact conversion: 1 short ton = 0.90718474 t = 45_359_237 / 50_000_000 t (plan §9).
    const SHORT_TON_TO_TONNE_NUM: i128 = 45_359_237;
    const SHORT_TON_TO_TONNE_DEN: i128 = 50_000_000;

    for case in cases {
        match case {
            BoundaryOracleCase::WetToDrySplit {
                case_id,
                wet_mass_quanta,
                moisture_num,
                moisture_den,
                reported_dry_quanta,
                reported_water_quanta,
            } => {
                let wet = i128::from(*wet_mass_quanta);
                let m_num = i128::from(*moisture_num);
                let m_den = i128::from(*moisture_den);
                let rep_dry = i128::from(*reported_dry_quanta);
                let rep_water = i128::from(*reported_water_quanta);
                if wet < 0 || m_den <= 0 || m_num < 0 || m_num > m_den {
                    violations.push(ScopeViolation::new(
                        ViolationKind::DefectiveSharedHelperCaughtByOracle,
                        format!("boundary oracle case `{case_id}` has invalid wet/moisture domain"),
                    ));
                    continue;
                }
                let lhs = rep_water.checked_mul(m_den);
                let rhs = wet.checked_mul(m_num);
                let sum = rep_dry.checked_add(rep_water);
                let exact_match = lhs.is_some()
                    && lhs == rhs
                    && sum == Some(wet)
                    && rep_dry >= 0
                    && rep_water >= 0;
                if !exact_match {
                    violations.push(ScopeViolation::new(
                        ViolationKind::DefectiveSharedHelperCaughtByOracle,
                        format!(
                            "independent boundary oracle caught defective shared helper in `{case_id}`: wet={wet} at {m_num}/{m_den} wet-basis reported dry={rep_dry}, water={rep_water}"
                        ),
                    ));
                }
            }
            BoundaryOracleCase::ShortTonToMetricTonne {
                case_id,
                short_tons_num,
                short_tons_den,
                reported_tonnes_num,
                reported_tonnes_den,
            } => {
                let st_num = i128::from(*short_tons_num);
                let st_den = i128::from(*short_tons_den);
                let rt_num = i128::from(*reported_tonnes_num);
                let rt_den = i128::from(*reported_tonnes_den);
                if st_den <= 0 || rt_den <= 0 {
                    violations.push(ScopeViolation::new(
                        ViolationKind::DefectiveSharedHelperCaughtByOracle,
                        format!("boundary oracle case `{case_id}` has non-positive denominator"),
                    ));
                    continue;
                }
                let lhs = rt_num
                    .checked_mul(st_den)
                    .and_then(|v| v.checked_mul(SHORT_TON_TO_TONNE_DEN));
                let rhs = st_num
                    .checked_mul(SHORT_TON_TO_TONNE_NUM)
                    .and_then(|v| v.checked_mul(rt_den));
                if lhs.is_none() || lhs != rhs {
                    violations.push(ScopeViolation::new(
                        ViolationKind::DefectiveSharedHelperCaughtByOracle,
                        format!(
                            "independent boundary oracle caught defective shared helper in `{case_id}`: {st_num}/{st_den} st reported as {rt_num}/{rt_den} t"
                        ),
                    ));
                }
            }
        }
    }
}

fn load_optional_context(
    root: &Path,
    explicit_path: Option<&Path>,
) -> Result<Option<ScopeCheckContext>, ScopeViolation> {
    let path = match explicit_path {
        Some(p) => p.to_path_buf(),
        None => {
            let default_path = root.join("scope_check_context.toml");
            if !default_path.exists() {
                return Ok(None);
            }
            default_path
        }
    };
    let text = fs::read_to_string(&path).map_err(|e| {
        ScopeViolation::new(
            ViolationKind::InvalidScopeSchema,
            format!("cannot read scope context `{}`: {e}", path.display()),
        )
    })?;
    let ctx: ScopeCheckContext = toml::from_str(&text).map_err(|e| {
        ScopeViolation::new(
            ViolationKind::InvalidScopeSchema,
            format!("invalid scope context `{}`: {e}", path.display()),
        )
    })?;
    Ok(Some(ctx))
}

fn load_stage_keys(
    root: &Path,
    explicit_path: Option<&Path>,
    context_rel_path: Option<&str>,
    exact_milestone: Option<Milestone>,
    violations: &mut Vec<ScopeViolation>,
) -> Option<BTreeSet<Digest>> {
    let path = match (explicit_path, context_rel_path) {
        (Some(p), _) => p.to_path_buf(),
        (None, Some(rel)) => root.join(rel),
        (None, None) => return None,
    };
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::MissingRequiredExitStages,
                format!("cannot read stage-key registry `{}`: {e}", path.display()),
            ));
            return None;
        }
    };
    match toml::from_str::<StageKeyRegistryFile>(&text) {
        Ok(reg) => {
            if let Some(m) = exact_milestone
                && reg.milestone != m
            {
                violations.push(ScopeViolation::new(
                    ViolationKind::MissingRequiredExitStages,
                    format!(
                        "stage-key registry milestone {} does not match requested --milestone {m}",
                        reg.milestone
                    ),
                ));
            }
            Some(reg.exit_stages.into_iter().collect())
        }
        Err(e) => {
            violations.push(ScopeViolation::new(
                ViolationKind::MissingRequiredExitStages,
                format!("invalid stage-key registry `{}`: {e}", path.display()),
            ));
            None
        }
    }
}

fn to_posix_rel(path: &Path) -> String {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}
