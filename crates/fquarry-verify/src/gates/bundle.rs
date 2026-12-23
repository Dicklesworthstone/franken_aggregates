//! `VerifyBundle`, `IndependenceClaim`, `RunnerReceipt`, `RunnerKind`, `CleanBuildManifest`,
//! and Ed25519 producer signature verification (`gates::bundle`, plan §§36.4, 40.5).
//!
//! `RunnerKind`, `RunnerReceipt`, and `CleanBuildManifest` mirror the exact JSON schema
//! written by `xtask` (BD-001.01, `crates/xtask/src/scope.rs`); any unknown field or
//! alternate shape is refused with `FQUARRY-REF-491` (exit 8).

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::canonical::{DecodeBudget, SignedJsonPayload, from_strict_json, to_jcs_bytes};
use fquarry_wire::{WireDigest, WireError, WireErrorKind};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::gates::steplog_verify::VerifierStepRecord;
use crate::gates::verdict::EvidenceSupportLevel;
use crate::known_answers::blake3_wire_digest;
use crate::monitors::CoverageWitness;

/// Canonical schema version for `VerifyBundle` (§40.5).
pub const BUNDLE_SCHEMA_V1: &str = "fquarry.verify_bundle.v1";

/// Protocol domain tag for `VerifyBundle` producer signatures (§12.4, §40.5).
pub const BUNDLE_SIGN_DOMAIN_TAG: &str = "fquarry.verify.bundle.sig.v1";

/// Registered signing purpose bound into `SignedJsonPayload` for bundle authentication.
pub const BUNDLE_SIGN_PURPOSE: &str = "verify_bundle_producer_attestation_v1";

/// Bounded decode/canonicalization budget for verification bundles and manifests (16 MiB).
pub const VERIFY_BUDGET: DecodeBudget =
    DecodeBudget::new(16 * 1024 * 1024, 32 * 1024 * 1024, 64, 131_072);

/// Domain tag of the BD-001.01 `CleanBuildManifest.source_tree` digest
/// (`xtask::scope::hash_source_tree`).
pub const SOURCE_TREE_DIGEST_DOMAIN: &str = "fquarry.clean_build.source_tree.v1";

/// Directory names skipped at any depth when hashing a clean source tree (build, VCS, runtime
/// and data lanes). An independent copy of the producer's `xtask::scope::SOURCE_TREE_SKIP_DIRS`:
/// a change on either side breaks the shared known-answer test in both crates.
pub const SOURCE_TREE_SKIP_DIRS: &[&str] = &[
    ".beads",
    ".bv",
    ".ee",
    ".git",
    ".ntm",
    ".rch",
    ".rch-go",
    ".rch-tmp",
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

/// File names skipped at any depth when hashing a clean source tree (producer parity).
pub const SOURCE_TREE_SKIP_FILES: &[&str] = &[".DS_Store", ".rch-clean-overlay-base.tar"];

/// Gate identifier newtype (e.g. `GATE-VERIFY-01`, `GATE-GYM-03`).
///
/// Enforces `validate_nonempty_id` on both construction and JSON deserialization
/// (no whitespace, control characters, empty strings, or >1024 bytes).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct GateId(String);

impl GateId {
    pub fn new(id: impl Into<String>) -> Result<Self, WireError> {
        let s = id.into();
        validate_nonempty_id(&s, "GateId")?;
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for GateId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::new(s).map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for GateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Authenticated principal identifier (§40.5; producer vs verifier principal).
///
/// Enforces `validate_nonempty_id` on both construction and JSON deserialization
/// (no whitespace, control characters, empty strings, or >1024 bytes).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct PrincipalId(String);

impl PrincipalId {
    pub fn new(id: impl Into<String>) -> Result<Self, WireError> {
        let s = id.into();
        validate_nonempty_id(&s, "PrincipalId")?;
        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for PrincipalId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::new(s).map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for PrincipalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Custody storage locator reference (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StorageRef(pub String);

impl StorageRef {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Independent oracle identifier (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OracleRef(pub String);

impl OracleRef {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// External empirical observation reference (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ObservationRef(pub String);

impl ObservationRef {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Relative path paired with its BLAKE3-256 digest (matches `xtask::scope::PathDigest` verbatim).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathDigest {
    pub path: String,
    pub digest: WireDigest,
}

/// Toolchain identity pinned from `rust-toolchain.toml` (matches `xtask::scope::ToolchainDigest` verbatim).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolchainDigest {
    pub channel: String,
    pub digest: WireDigest,
}

/// Verification runner kind (§40.5, ADR-VERIFY-08; never hosted CI).
///
/// Custom `Deserialize` accepts strictly `"RchWorker"` or `"DsrHost"` string tokens
/// (refusing alternate object spellings like `{"RchWorker":null}` or hosted CI runners).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RunnerKind {
    RchWorker,
    DsrHost,
}

impl RunnerKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RchWorker => "RchWorker",
            Self::DsrHost => "DsrHost",
        }
    }
}

impl Serialize for RunnerKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RunnerKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RunnerKindVisitor;
        impl<'de> serde::de::Visitor<'de> for RunnerKindVisitor {
            type Value = RunnerKind;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one of \"RchWorker\" or \"DsrHost\"")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                match v {
                    "RchWorker" => Ok(RunnerKind::RchWorker),
                    "DsrHost" => Ok(RunnerKind::DsrHost),
                    other => Err(E::custom(format!(
                        "invalid RunnerKind `{other}`; expected RchWorker or DsrHost"
                    ))),
                }
            }
        }
        deserializer.deserialize_str(RunnerKindVisitor)
    }
}

/// Verification runner provenance receipt (§40.5, INV-VERIFY-7; matches `xtask::scope::RunnerReceipt`).
///
/// `clean_input_manifest` is `Some` inside a `VerifyBundle` and `None` (`null` in JSON)
/// inside a `CleanBuildManifest` (a manifest cannot carry its own digest).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunnerReceipt {
    pub kind: RunnerKind,
    pub host: String,
    pub toolchain: ToolchainDigest,
    pub clean_input_manifest: Option<WireDigest>,
}

impl RunnerReceipt {
    /// Compute canonical runner identity digest binding `(kind, host, toolchain)` for trust-root matching.
    pub fn identity_digest(&self) -> Result<WireDigest, WireError> {
        #[derive(Serialize)]
        struct RunnerIdentity<'a> {
            host: &'a str,
            kind: RunnerKind,
            toolchain: &'a ToolchainDigest,
        }
        let jcs = to_jcs_bytes(
            &RunnerIdentity {
                host: &self.host,
                kind: self.kind,
                toolchain: &self.toolchain,
            },
            VERIFY_BUDGET,
        )?;
        Ok(blake3_wire_digest(&jcs))
    }
}

/// Clean immutable compile-time input manifest (§36.4, ADR-SCOPE-04, ADJ-E1-41).
/// Exact JSON parity with `crates/xtask/src/scope.rs::CleanBuildManifest`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanBuildManifest {
    pub source_tree: WireDigest,
    pub generated_sources: Vec<PathDigest>,
    pub allowlisted_env: Vec<(String, String)>,
    pub build_scripts_and_proc_macros: Vec<PathDigest>,
    pub toolchain: ToolchainDigest,
    pub lock_checksums: WireDigest,
    pub feature_union: WireDigest,
    pub runner: RunnerReceipt,
}

impl CleanBuildManifest {
    /// Compute BLAKE3-256 digest of the canonical RFC 8785 JCS UTF-8 encoding of this manifest.
    pub fn digest(&self) -> Result<WireDigest, WireError> {
        let jcs = to_jcs_bytes(self, VERIFY_BUDGET)?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Decode a `CleanBuildManifest` strictly, enforcing `runner.clean_input_manifest.is_none()`.
    pub fn decode_strict(raw: &[u8], budget: DecodeBudget) -> Result<Self, WireError> {
        let (manifest, _jcs): (Self, Vec<u8>) = from_strict_json(raw, budget)?;
        if manifest.runner.clean_input_manifest.is_some() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "CleanBuildManifest.runner.clean_input_manifest must be null (§40.5)",
            ));
        }
        if manifest.runner.host.trim().is_empty() || manifest.toolchain.channel.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "CleanBuildManifest requires non-empty runner host and toolchain channel",
            ));
        }
        Ok(manifest)
    }

    /// Compute the BD-001.01 `source_tree` digest over a sorted relative-path -> file-digest map:
    /// `BLAKE3(u64_be(len(domain)) || domain || JCS([{digest, path}, ...]))` with
    /// `domain = SOURCE_TREE_DIGEST_DOMAIN`, entries in byte order of `path`. This is the
    /// producer's `xtask::scope::hash_source_tree` construction (`Digest::of_domain_bytes`),
    /// re-implemented here without linking `xtask`; both crates pin it to the same
    /// independently derived known answer (`tests/fixtures/README.md`).
    pub fn compute_source_tree_digest(
        files: &BTreeMap<String, WireDigest>,
    ) -> Result<WireDigest, WireError> {
        let entries: Vec<PathDigest> = files
            .iter()
            .map(|(path, digest)| PathDigest {
                path: path.clone(),
                digest: digest.clone(),
            })
            .collect();
        let jcs = to_jcs_bytes(&entries, VERIFY_BUDGET)?;
        let domain = SOURCE_TREE_DIGEST_DOMAIN.as_bytes();
        let mut preimage = Vec::with_capacity(8 + domain.len() + jcs.len());
        preimage.extend_from_slice(&(domain.len() as u64).to_be_bytes());
        preimage.extend_from_slice(domain);
        preimage.extend_from_slice(&jcs);
        Ok(blake3_wire_digest(&preimage))
    }

    /// Scan a clean source directory on disk and verify that its exact tree digest equals
    /// `self.source_tree` (INV-VERIFY-7). Directories named in `SOURCE_TREE_SKIP_DIRS` and
    /// files named in `SOURCE_TREE_SKIP_FILES` are skipped at any depth, as the producer skips
    /// them. Any untracked file added outside those lanes changes the tree digest and is refused.
    /// Stricter than the producer, and refused rather than hashed: symlinks (except a symlinked
    /// skip lane, which the producer also skips) and non-UTF-8 names.
    pub fn verify_directory_tree(&self, tree_root: &Path) -> Result<WireDigest, String> {
        let mut files = BTreeMap::new();
        collect_tree_digests(tree_root, tree_root, &mut files)?;
        let observed = Self::compute_source_tree_digest(&files).map_err(|e| e.to_string())?;
        if observed != self.source_tree {
            return Err(format!(
                "source tree digest {} differs from CleanBuildManifest.source_tree {} (untracked or mutated compile input)",
                observed, self.source_tree
            ));
        }
        Ok(observed)
    }
}

fn collect_tree_digests(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, WireDigest>,
) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("read dir {}: {e}", dir.display()))?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry {}: {e}", dir.display()))?;
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        let meta =
            fs::symlink_metadata(&path).map_err(|e| format!("stat {}: {e}", path.display()))?;
        // The producer silently skips a non-UTF-8 name, so its manifest would not cover that
        // file; refuse instead of verifying a tree the manifest does not describe.
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return Err(format!(
                "non-UTF-8 file name disallowed in clean source tree: {}",
                path.display()
            ));
        };
        if meta.file_type().is_symlink() {
            // The producer follows symlinks (`Path::is_dir` / `is_file`), so a symlinked skip
            // lane (e.g. `target -> /fast-disk/...`) is skipped there and never hashed: skip it
            // here too. Every other symlink is refused, never followed or hashed.
            let skipped_lane = fs::metadata(&path).is_ok_and(|m| {
                (m.is_dir() && SOURCE_TREE_SKIP_DIRS.contains(&name))
                    || (m.is_file() && SOURCE_TREE_SKIP_FILES.contains(&name))
            });
            if skipped_lane {
                continue;
            }
            return Err(format!(
                "symlink disallowed in clean source tree: {}",
                path.display()
            ));
        }
        if meta.is_dir() {
            if SOURCE_TREE_SKIP_DIRS.contains(&name) {
                continue;
            }
            collect_tree_digests(root, &path, out)?;
        } else if meta.is_file() {
            if SOURCE_TREE_SKIP_FILES.contains(&name) {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("strip prefix {}: {e}", path.display()))?
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
            out.insert(rel, blake3_wire_digest(&bytes));
        }
    }
    Ok(())
}

/// Typed independence claim asserted by a receipt (§40.5, ADR-VERIFY-06).
/// Exact variant and field parity with `xtask::scope::IndependenceClaim`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum IndependenceClaim {
    Custody {
        principal: PrincipalId,
        storage: StorageRef,
    },
    Recomputation {
        pinned_inputs: WireDigest,
    },
    Implementation {
        oracle: OracleRef,
        derivation: WireDigest,
    },
    EmpiricalMeasurement {
        observation: ObservationRef,
    },
}

/// Commit + binary pin entry inside `PinSet` (§40.5, ADR-VERIFY-03).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedComponent {
    pub name: String,
    pub commit: String,
    pub binary_digest: Option<WireDigest>,
}

/// Pinned build metadata carried by a `VerifyBundle` (§40.5, ADR-VERIFY-03).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinSet {
    pub toolchain: ToolchainDigest,
    pub components: Vec<PinnedComponent>,
    /// Explicitly true when any artifact came from an unpinned working tree (ADR-VERIFY-03).
    pub unpinned: bool,
}

impl PinSet {
    /// Returns `true` iff `components` is non-empty, `toolchain.channel` is non-empty,
    /// `toolchain.digest` is non-zero, every component carries a full 40-lowercase-hex
    /// commit (or exact `=X.Y.Z`), and `unpinned == false`.
    pub fn is_fully_pinned(&self) -> bool {
        if self.unpinned
            || self.components.is_empty()
            || self.toolchain.channel.trim().is_empty()
            || self.toolchain.digest.as_str().bytes().all(|b| b == b'0')
        {
            return false;
        }
        self.components.iter().all(|c| {
            !c.name.trim().is_empty()
                && (is_full_40_hex(&c.commit) || is_exact_semver_pin(&c.commit))
        })
    }
}

/// Provenance class of a pinned input (ADR-VERIFY-04: stand-ins never satisfy a real gate).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FixtureProvenance {
    /// Deterministic protocol control with independently derived expected values.
    ProtocolControl,
    /// Sealed-world generated draw.
    SealedGenerated,
    /// Pinned public source or approved tenant data.
    PinnedEmpirical,
    /// Synthetic stand-in fixture (ineligible for real gates, ADR-VERIFY-04 / ANTI-4).
    StandIn,
}

impl FixtureProvenance {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ProtocolControl => "protocol_control",
            Self::SealedGenerated => "sealed_generated",
            Self::PinnedEmpirical => "pinned_empirical",
            Self::StandIn => "stand_in",
        }
    }
}

impl Serialize for FixtureProvenance {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for FixtureProvenance {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ProvVisitor;
        impl<'de> serde::de::Visitor<'de> for ProvVisitor {
            type Value = FixtureProvenance;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one of \"protocol_control\", \"sealed_generated\", \"pinned_empirical\", \"stand_in\"")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                match v {
                    "protocol_control" => Ok(FixtureProvenance::ProtocolControl),
                    "sealed_generated" => Ok(FixtureProvenance::SealedGenerated),
                    "pinned_empirical" => Ok(FixtureProvenance::PinnedEmpirical),
                    "stand_in" => Ok(FixtureProvenance::StandIn),
                    other => Err(E::custom(format!("unknown FixtureProvenance `{other}`"))),
                }
            }
        }
        deserializer.deserialize_str(ProvVisitor)
    }
}

/// Pinned input digest entry inside `VerifyBundle.inputs` (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedInput {
    pub name: String,
    pub digest: WireDigest,
    pub provenance: FixtureProvenance,
}

/// Named output digest entry inside `VerifyBundle.outputs` and `StageRegistration.expected_outputs`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputDigest {
    pub name: String,
    pub digest: WireDigest,
}

/// Detached Ed25519 producer signature over `bundle_id` and `BUNDLE_SIGN_PURPOSE` (§40.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleSignature {
    pub algorithm: String,
    pub key_id: String,
    pub signature_hex: String,
}

/// Canonical payload hashed to compute `VerifyBundle.bundle_id` (excludes `bundle_id` and `signature`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifyBundlePayload<'a> {
    pub schema: &'a str,
    pub gate: &'a GateId,
    pub registered_stage: &'a WireDigest,
    pub coverage_witness: &'a WireDigest,
    pub witness_payload: &'a CoverageWitness,
    pub pins: &'a PinSet,
    pub inputs: &'a [PinnedInput],
    pub steps: &'a [VerifierStepRecord],
    pub outputs: &'a [OutputDigest],
    pub producer: &'a PrincipalId,
    pub independence: &'a [IndependenceClaim],
    pub runner: &'a RunnerReceipt,
    pub clean_build_manifest: &'a Option<CleanBuildManifest>,
    pub declared_support: EvidenceSupportLevel,
    pub argv: &'a [String],
}

/// Domain tag of the bundle-content preimage signed by the coverage witness (B2 content binding).
pub const BUNDLE_CONTENT_SCHEMA_V1: &str = "fquarry.verify_bundle.content.v1";

/// Canonical bundle-content preimage attested by the coverage witness (B2 content binding).
///
/// Exactly the `bundle_id` payload minus `coverage_witness` and `witness_payload` (and, like
/// that payload, without `bundle_id` and `signature`), tagged with `content_schema`. Leaving
/// out the two witness fields is what avoids a digest cycle: the witness signs this digest,
/// and `bundle_id` then hashes the signed witness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifyBundleContentPayload<'a> {
    pub content_schema: &'static str,
    pub schema: &'a str,
    pub gate: &'a GateId,
    pub registered_stage: &'a WireDigest,
    pub pins: &'a PinSet,
    pub inputs: &'a [PinnedInput],
    pub steps: &'a [VerifierStepRecord],
    pub outputs: &'a [OutputDigest],
    pub producer: &'a PrincipalId,
    pub independence: &'a [IndependenceClaim],
    pub runner: &'a RunnerReceipt,
    pub clean_build_manifest: &'a Option<CleanBuildManifest>,
    pub declared_support: EvidenceSupportLevel,
    pub argv: &'a [String],
}

/// Signed bundle-id attestation wrapped inside `SignedJsonPayload` for Ed25519 signing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BundleSignBody {
    bundle_id: WireDigest,
    gate: GateId,
    producer: PrincipalId,
    registered_stage: WireDigest,
}

/// Versioned §40.5 verification bundle consumed offline by `fquarry-verify`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyBundle {
    pub schema: String,
    pub bundle_id: WireDigest,
    pub gate: GateId,
    pub registered_stage: WireDigest,
    pub coverage_witness: WireDigest,
    pub witness_payload: CoverageWitness,
    pub pins: PinSet,
    pub inputs: Vec<PinnedInput>,
    pub steps: Vec<VerifierStepRecord>,
    pub outputs: Vec<OutputDigest>,
    pub producer: PrincipalId,
    pub independence: Vec<IndependenceClaim>,
    pub runner: RunnerReceipt,
    pub clean_build_manifest: Option<CleanBuildManifest>,
    pub declared_support: EvidenceSupportLevel,
    pub argv: Vec<String>,
    pub signature: BundleSignature,
}

impl VerifyBundle {
    /// Borrow the exact canonical payload covered by `bundle_id` (excluding `bundle_id` and `signature`).
    pub fn payload(&self) -> VerifyBundlePayload<'_> {
        VerifyBundlePayload {
            schema: &self.schema,
            gate: &self.gate,
            registered_stage: &self.registered_stage,
            coverage_witness: &self.coverage_witness,
            witness_payload: &self.witness_payload,
            pins: &self.pins,
            inputs: &self.inputs,
            steps: &self.steps,
            outputs: &self.outputs,
            producer: &self.producer,
            independence: &self.independence,
            runner: &self.runner,
            clean_build_manifest: &self.clean_build_manifest,
            declared_support: self.declared_support,
            argv: &self.argv,
        }
    }

    /// Compute `bundle_id` = BLAKE3-256 over the versioned canonical JCS payload excluding
    /// `bundle_id` and `signature` (§40.5).
    pub fn compute_bundle_id(&self) -> Result<WireDigest, WireError> {
        let jcs = to_jcs_bytes(&self.payload(), VERIFY_BUDGET)?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Borrow the bundle-content preimage the coverage witness attests (B2 content binding).
    pub fn content_payload(&self) -> VerifyBundleContentPayload<'_> {
        VerifyBundleContentPayload {
            content_schema: BUNDLE_CONTENT_SCHEMA_V1,
            schema: &self.schema,
            gate: &self.gate,
            registered_stage: &self.registered_stage,
            pins: &self.pins,
            inputs: &self.inputs,
            steps: &self.steps,
            outputs: &self.outputs,
            producer: &self.producer,
            independence: &self.independence,
            runner: &self.runner,
            clean_build_manifest: &self.clean_build_manifest,
            declared_support: self.declared_support,
            argv: &self.argv,
        }
    }

    /// BLAKE3-256 over the canonical JCS of `content_payload()`: the digest a coverage witness
    /// signs as `bundle_content_digest` (B2 content binding).
    pub fn compute_content_digest(&self) -> Result<WireDigest, WireError> {
        let jcs = to_jcs_bytes(&self.content_payload(), VERIFY_BUDGET)?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Compute canonical digest over the bundle's `inputs` slice (for `IndependenceClaim::Recomputation`).
    pub fn compute_pinned_inputs_digest(&self) -> Result<WireDigest, WireError> {
        let jcs = to_jcs_bytes(&self.inputs, VERIFY_BUDGET)?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Build the protocol-domain-tagged Ed25519 signing preimage binding `bundle_id`, `gate`,
    /// `producer`, `registered_stage`, and `BUNDLE_SIGN_PURPOSE` (§12.4, §40.5).
    pub fn signing_preimage(&self) -> Result<Vec<u8>, WireError> {
        let sign_body = BundleSignBody {
            bundle_id: self.bundle_id.clone(),
            gate: self.gate.clone(),
            producer: self.producer.clone(),
            registered_stage: self.registered_stage.clone(),
        };
        let payload = SignedJsonPayload::new(BUNDLE_SCHEMA_V1, BUNDLE_SIGN_PURPOSE, sign_body)?;
        payload.signing_preimage(BUNDLE_SIGN_DOMAIN_TAG, VERIFY_BUDGET)
    }

    /// Verify `self.signature` against `verifying_key` using audited `VerifyingKey::verify_strict`.
    pub fn verify_signature(&self, verifying_key: &VerifyingKey) -> Result<(), String> {
        if self.signature.algorithm != "ed25519" {
            return Err(format!(
                "unsupported bundle signature algorithm `{}`; expected `ed25519`",
                self.signature.algorithm
            ));
        }
        let sig_bytes = decode_fixed_hex::<64>(&self.signature.signature_hex)?;
        let signature = Signature::from_bytes(&sig_bytes);
        let preimage = self.signing_preimage().map_err(|e| e.to_string())?;
        verifying_key
            .verify_strict(&preimage, &signature)
            .map_err(|e| format!("Ed25519 verify_strict failed: {e}"))
    }

    /// Encode this bundle to canonical RFC 8785 JCS UTF-8 bytes under `budget`.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        if self.schema != BUNDLE_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported VerifyBundle schema `{}`; expected `{BUNDLE_SCHEMA_V1}`",
                    self.schema
                ),
            ));
        }
        to_jcs_bytes(self, budget)
    }

    /// Strictly decode a `VerifyBundle` from UTF-8 JSON bytes under `budget`.
    /// Rejects positional arrays, duplicate keys, unknown fields, non-object JSON, and bad schema.
    pub fn decode_strict(raw: &[u8], budget: DecodeBudget) -> Result<Self, WireError> {
        // Reject non-object top-level JSON (e.g. positional arrays) before re-serialization.
        let trimmed = raw
            .iter()
            .copied()
            .find(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r'));
        if trimmed != Some(b'{') {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "VerifyBundle must be a JSON object",
            ));
        }
        let (bundle, _jcs): (Self, Vec<u8>) = from_strict_json(raw, budget)?;
        if bundle.schema != BUNDLE_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported VerifyBundle schema `{}`; expected `{BUNDLE_SCHEMA_V1}`",
                    bundle.schema
                ),
            ));
        }
        Ok(bundle)
    }
}

pub(crate) fn validate_nonempty_id(value: &str, name: &str) -> Result<(), WireError> {
    if value.is_empty()
        || value.len() > 1024
        || value.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(WireError::new(
            WireErrorKind::InvalidPayloadHeader,
            format!(
                "{name} must be a non-empty identifier of at most 1024 bytes without whitespace or control chars"
            ),
        ));
    }
    Ok(())
}

pub(crate) fn is_full_40_hex(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(crate) fn is_exact_semver_pin(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('=') else {
        return false;
    };
    let mut parts = rest.split('.');
    let (Some(maj), Some(min), Some(pat), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    [maj, min, pat]
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

pub(crate) fn decode_fixed_hex<const N: usize>(hex: &str) -> Result<[u8; N], String> {
    if hex.len() != N * 2 {
        return Err(format!(
            "expected {} lowercase hex chars, got {}",
            N * 2,
            hex.len()
        ));
    }
    let mut out = [0u8; N];
    let raw = hex.as_bytes();
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = hex_nibble(raw[2 * i])?;
        let lo = hex_nibble(raw[2 * i + 1])?;
        *slot = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(format!("invalid lowercase hex byte 0x{b:02x}")),
    }
}
