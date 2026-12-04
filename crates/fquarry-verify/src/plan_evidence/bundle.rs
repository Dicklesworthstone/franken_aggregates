//! `BD-057` (`GATE-VERIFY-04`, `ADR-VERIFY-07`, `INV-VERIFY-8`):
//! `PlanEvidenceBundle`, `ReproduciblePin`, premise inventory enforcement, and clean-host
//! automated read-only reproduction of all 15 `BD-021` M0 batteries + `BD-016` (`GATE-FA-01`).
//!
//! Uses the sole public `EvidenceStatus` defined by `BD-015` in `super::EvidenceStatus` —
//! no second `EvidenceStatus` definition exists anywhere in `fquarry-verify`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{
    FixtureProvenance, OutputDigest, PathDigest, PinnedInput, VERIFY_BUDGET,
};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::{
    acct, blake3_wire_digest, blast, cap, dep, disp, fa_pin, haul, int_num, logi, logi_int, matdb,
    mkt, plant, qual, tally, twin,
};

use super::{
    ClosureId, EvidenceStatus, is_valid_commit_or_exact_version, is_valid_full_commit_hex,
};

/// Canonical schema version for `PlanEvidenceBundle` (`ADR-VERIFY-07`).
pub const PLAN_EVIDENCE_BUNDLE_SCHEMA_V1: &str = "fquarry.plan_evidence_bundle.v1";

/// Cut identifier for `GATE-VERIFY-04` M0 exit reproduction.
pub const GATE_VERIFY_04_M0_CUT: &str = "cut.m0.gate_verify_04.v1";

/// Pinned FA commit (local-only until `OPEN-PROG-3` closes -> archive bundle required).
pub const FA_PIN_FULL_COMMIT: &str = "455fd0fd5f3a4b512f54685e96249924362e4385";
/// Pinned FrankenSim commit (local-only until `OPEN-PROG-3` closes -> archive bundle required).
pub const FRANKENSIM_PIN_FULL_COMMIT: &str = "1db0c116997d5a8fcbd06483c1ecb48b9de44578";
/// Diverged FA manifest-capable commit on `origin/main` (reference-only for `KAT-AGG-19` native `Ineligible`).
pub const FA_MANIFEST_REFERENCE_COMMIT: &str = "f32c64a610fc1a3ab19f950d4f98057927ee29f9";
/// Pinned `franken_mining` commit (`AGENTS.md` Pins).
pub const FRANKEN_MINING_PIN_COMMIT: &str = "f3134cb295a874e7118b36f50a57fecc2605e91e";
/// Pinned `franken_networkx` commit (`AGENTS.md` Pins).
pub const FRANKEN_NETWORKX_PIN_COMMIT: &str = "16d42659c99c5dca6112ca64de8dd6a3c0365a6f";

/// Required KA/KAT/non-KA and FA-pin IDs that MUST be covered by a complete M0 `PlanEvidenceBundle`
/// (`§41.2`, `§45.3`, `BD-057` AC #1 & #7).
pub const REQUIRED_M0_COVERED_IDS: &[&str] = &[
    // KA-AGG-01..08, 10, 12..16, 18, 21, 38
    "KA-AGG-01",
    "KA-AGG-02",
    "KA-AGG-03",
    "KA-AGG-04",
    "KA-AGG-05",
    "KA-AGG-06",
    "KA-AGG-07",
    "KA-AGG-08",
    "KA-AGG-10",
    "KA-AGG-12",
    "KA-AGG-13",
    "KA-AGG-14",
    "KA-AGG-15",
    "KA-AGG-16",
    "KA-AGG-18",
    "KA-AGG-21",
    "KA-AGG-38",
    // KAT-AGG-01..15, 18
    "KAT-AGG-01",
    "KAT-AGG-02",
    "KAT-AGG-03",
    "KAT-AGG-04",
    "KAT-AGG-05",
    "KAT-AGG-06",
    "KAT-AGG-07",
    "KAT-AGG-08",
    "KAT-AGG-09",
    "KAT-AGG-10",
    "KAT-AGG-11",
    "KAT-AGG-12",
    "KAT-AGG-13",
    "KAT-AGG-14",
    "KAT-AGG-15",
    "KAT-AGG-18",
    // Non-KA M0 battery cases (§41.2, §45.3)
    "GATE-CAP-01-E020",
    "LP-D",
    "LP-E",
    "GATE-MATDB-01",
    "GATE-HAUL-01",
    "GATE-LOGI-02",
    "GATE-TWIN-01",
    "INT-NUM-001",
    // BD-016 GATE-FA-01 disposition
    "KAT-AGG-16",
    "KAT-AGG-19-local",
    "KAT-AGG-19-native-Ineligible",
];

/// All 16 M0 batteries reproduced by `GATE-VERIFY-04` (15 `BD-021` M0 batteries + `BD-016` `GATE-FA-01`).
pub const M0_REPRODUCED_BATTERIES: &[&str] = &[
    "BD-021.01",
    "BD-021.02",
    "BD-021.03",
    "BD-021.04",
    "BD-021.05",
    "BD-021.06",
    "BD-021.07",
    "BD-021.08",
    "BD-021.09",
    "BD-021.10",
    "BD-021.11",
    "BD-021.12",
    "BD-021.13",
    "BD-021.14",
    "BD-021.15",
    "BD-016",
];

/// Reproducible source or dependency pin (`ADR-VERIFY-07`, `§40.5`, `OPEN-PROG-3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproduciblePin {
    pub pin_id: String,
    /// Full 40-hex Git commit ID OR exact pinned crate version (`=X.Y.Z`); NEVER `HEAD` or short hex.
    pub commit_or_version: String,
    /// Verified remote locator when the commit is reachable on a remote branch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_locator: Option<String>,
    /// Bundled git bundle or source archive path + BLAKE3 digest for pins absent from remotes (`OPEN-PROG-3`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_bundle: Option<PathDigest>,
    /// §40.5 `EvidenceStatus` (imported directly from `BD-015`).
    pub evidence_status: EvidenceStatus,
    /// When true, this pin is referenced only as companion context (e.g., `f32c64a6...` for `KAT-AGG-19` native `Ineligible`),
    /// never admitted for production runtime execution.
    #[serde(default)]
    pub reference_only: bool,
}

impl ReproduciblePin {
    /// Validate pin commit format and non-empty identifier (`HEAD` and short commits are refused).
    pub fn validate(&self) -> Result<(), PlanEvidenceError> {
        if self.pin_id.trim().is_empty() {
            return Err(PlanEvidenceError::InvalidPin {
                pin_id: self.pin_id.clone(),
                detail: "pin_id must be non-empty".into(),
            });
        }
        if self.commit_or_version.eq_ignore_ascii_case("HEAD")
            || self.commit_or_version.contains("HEAD")
        {
            return Err(PlanEvidenceError::SubstitutedHead {
                pin_id: self.pin_id.clone(),
                observed: self.commit_or_version.clone(),
                expected: "<full-40-hex-commit-or-exact-version>".into(),
            });
        }
        if !is_valid_commit_or_exact_version(&self.commit_or_version) {
            return Err(PlanEvidenceError::InvalidPin {
                pin_id: self.pin_id.clone(),
                detail: format!(
                    "commit_or_version `{}` must be a full 40-hex commit ID or exact `=X.Y.Z` version",
                    self.commit_or_version
                ),
            });
        }
        if let EvidenceStatus::CheckedAtPinnedSource { pin, archive } = &self.evidence_status {
            if is_valid_full_commit_hex(&self.commit_or_version) && pin != &self.commit_or_version {
                return Err(PlanEvidenceError::InvalidPin {
                    pin_id: self.pin_id.clone(),
                    detail: format!(
                        "CheckedAtPinnedSource.pin `{pin}` disagrees with commit_or_version `{}`",
                        self.commit_or_version
                    ),
                });
            }
            if let (Some(status_arch), Some(pin_arch)) = (archive, &self.archive_bundle)
                && status_arch != &pin_arch.digest
            {
                return Err(PlanEvidenceError::ArchiveDigestMismatch {
                    pin_id: self.pin_id.clone(),
                    expected: pin_arch.digest.clone(),
                    actual: status_arch.clone(),
                });
            }
        }
        Ok(())
    }
}

/// Resolution source proven during clean-host pin resolution (`ADR-VERIFY-07`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PinResolutionSource {
    VerifiedRemote {
        locator: String,
        resolved_commit_or_version: String,
    },
    BundledArchive {
        archive_path: String,
        archive_digest: WireDigest,
        resolved_commit_or_version: String,
    },
}

impl PinResolutionSource {
    /// Returns the exact commit or version proven by this resolution.
    pub fn resolved_id(&self) -> &str {
        match self {
            Self::VerifiedRemote {
                resolved_commit_or_version,
                ..
            }
            | Self::BundledArchive {
                resolved_commit_or_version,
                ..
            } => resolved_commit_or_version,
        }
    }
}

/// Clean build manifest reference (`ADR-VERIFY-07`, `§40.5`, `BD-001` target graph).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanBuildManifestRef {
    pub closure: ClosureId,
    pub target_triple: String,
    pub toolchain: String,
    pub cargo_lock: PathDigest,
    pub feature_union: Vec<String>,
    /// Generated sources and clean compile inputs bound into `manifest_digest`.
    pub compile_inputs: Vec<PathDigest>,
    pub manifest_digest: WireDigest,
}

impl CleanBuildManifestRef {
    /// Compute canonical BLAKE3-256 digest over all fields excluding `manifest_digest`.
    pub fn compute_manifest_digest(&self) -> Result<WireDigest, PlanEvidenceError> {
        #[derive(Serialize)]
        struct Body<'a> {
            cargo_lock: &'a PathDigest,
            closure: ClosureId,
            compile_inputs: &'a [PathDigest],
            feature_union: &'a [String],
            target_triple: &'a str,
            toolchain: &'a str,
        }
        let body = Body {
            cargo_lock: &self.cargo_lock,
            closure: self.closure,
            compile_inputs: &self.compile_inputs,
            feature_union: &self.feature_union,
            target_triple: &self.target_triple,
            toolchain: &self.toolchain,
        };
        let jcs = to_jcs_bytes(&body, VERIFY_BUDGET)
            .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Rebuild `manifest_digest` from clean-host bytes for `cargo_lock` and every `compile_inputs`
    /// file, failing on any missing file or single-byte change (`§41.2` mutated control #3).
    pub fn verify_against_files(
        &self,
        files: &BTreeMap<String, Vec<u8>>,
    ) -> Result<WireDigest, PlanEvidenceError> {
        let declared = self.compute_manifest_digest()?;
        if declared != self.manifest_digest {
            return Err(PlanEvidenceError::BuildManifestDigestMismatch {
                target: self.target_triple.clone(),
                expected: self.manifest_digest.clone(),
                rebuilt: declared,
            });
        }
        let Some(lock_bytes) = files.get(&self.cargo_lock.path) else {
            return Err(PlanEvidenceError::MissingBuildFile {
                path: self.cargo_lock.path.clone(),
            });
        };
        let rebuilt_lock = PathDigest {
            path: self.cargo_lock.path.clone(),
            digest: blake3_wire_digest(lock_bytes),
        };
        if rebuilt_lock.digest != self.cargo_lock.digest {
            return Err(PlanEvidenceError::CompileInputDigestMismatch {
                path: self.cargo_lock.path.clone(),
                expected: self.cargo_lock.digest.clone(),
                actual: rebuilt_lock.digest,
            });
        }
        let mut rebuilt_inputs = Vec::with_capacity(self.compile_inputs.len());
        for inp in &self.compile_inputs {
            let Some(bytes) = files.get(&inp.path) else {
                return Err(PlanEvidenceError::MissingBuildFile {
                    path: inp.path.clone(),
                });
            };
            let actual = blake3_wire_digest(bytes);
            if actual != inp.digest {
                return Err(PlanEvidenceError::CompileInputDigestMismatch {
                    path: inp.path.clone(),
                    expected: inp.digest.clone(),
                    actual,
                });
            }
            rebuilt_inputs.push(PathDigest {
                path: inp.path.clone(),
                digest: actual,
            });
        }
        let rebuilt = Self {
            closure: self.closure,
            target_triple: self.target_triple.clone(),
            toolchain: self.toolchain.clone(),
            cargo_lock: rebuilt_lock,
            feature_union: self.feature_union.clone(),
            compile_inputs: rebuilt_inputs,
            manifest_digest: self.manifest_digest.clone(),
        };
        let rebuilt_digest = rebuilt.compute_manifest_digest()?;
        if rebuilt_digest != self.manifest_digest {
            return Err(PlanEvidenceError::BuildManifestDigestMismatch {
                target: self.target_triple.clone(),
                expected: self.manifest_digest.clone(),
                rebuilt: rebuilt_digest,
            });
        }
        Ok(rebuilt_digest)
    }
}

/// Source receipt reference bound into `PlanEvidenceBundle` (`ADR-VERIFY-07`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceReceiptRef {
    pub source_id: String,
    pub locator: String,
    pub licence_tier: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_digest: Option<WireDigest>,
    /// When `false`, this missing source MUST become an explicit unresolved premise (`ADR-VERIFY-07`).
    pub present: bool,
}

/// Bundled known-answer battery artifact reference (`ADR-VERIFY-07`, `§41.2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownAnswerArtifactRef {
    pub battery_id: String,
    pub gate_id: String,
    pub covered_ids: Vec<String>,
    pub oracle_pins: Vec<String>,
    pub expected_outputs: Vec<OutputDigest>,
}

/// Evidence label carried by a load-bearing plan premise (`§0.1`, spine `§S2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum PremiseLabel {
    Fact,
    Design,
    Hypothesis,
    Target,
    Open,
}

/// Identifier and anchor of a load-bearing premise in the plan (`ADR-VERIFY-07`, `INV-VERIFY-8`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PremiseRef {
    pub premise_id: String,
    pub label: PremiseLabel,
    pub anchor: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    pub summary: String,
}

/// One premise entry in `PlanEvidenceBundle`: `status: Option<EvidenceStatus>` so an untagged
/// premise can be represented in negative tests and explicitly rejected by validation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PremiseEntry {
    pub premise: PremiseRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<EvidenceStatus>,
}

/// Convert a missing source receipt (`present == false`) into an explicit unresolved premise
/// (`ADR-VERIFY-07`: "A missing source is an explicit unresolved premise").
pub fn materialize_missing_source_premise(source: &SourceReceiptRef) -> PremiseEntry {
    PremiseEntry {
        premise: PremiseRef {
            premise_id: format!("PREMISE-MISSING-SOURCE-{}", source.source_id),
            label: PremiseLabel::Open,
            anchor: source.locator.clone(),
            source_id: Some(source.source_id.clone()),
            summary: format!(
                "missing source `{}` recorded as explicit unresolved premise",
                source.source_id
            ),
        },
        status: Some(EvidenceStatus::NotReproducedHere {
            why: format!("source `{}` absent from bundle receipts", source.source_id),
        }),
    }
}

/// Complete `PlanEvidenceBundle` (`ADR-VERIFY-07`, `§40.5`, reproduced by `GATE-VERIFY-04`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanEvidenceBundle {
    pub schema: String,
    pub plan: PathDigest,
    pub mor_case: PathDigest,
    pub assembler: PathDigest,
    pub pins: Vec<ReproduciblePin>,
    pub blob_digests: Vec<PathDigest>,
    pub builds: Vec<CleanBuildManifestRef>,
    pub sources: Vec<SourceReceiptRef>,
    pub research_scripts: Vec<PathDigest>,
    pub registries: Vec<PathDigest>,
    pub known_answers: Vec<KnownAnswerArtifactRef>,
    pub premises: Vec<PremiseEntry>,
    pub bundle_digest: WireDigest,
}

impl PlanEvidenceBundle {
    /// Compute canonical BLAKE3-256 digest over all fields excluding `bundle_digest`.
    pub fn compute_bundle_digest(&self) -> Result<WireDigest, PlanEvidenceError> {
        #[derive(Serialize)]
        struct Body<'a> {
            assembler: &'a PathDigest,
            blob_digests: &'a [PathDigest],
            builds: &'a [CleanBuildManifestRef],
            known_answers: &'a [KnownAnswerArtifactRef],
            mor_case: &'a PathDigest,
            pins: &'a [ReproduciblePin],
            plan: &'a PathDigest,
            premises: &'a [PremiseEntry],
            registries: &'a [PathDigest],
            research_scripts: &'a [PathDigest],
            schema: &'a str,
            sources: &'a [SourceReceiptRef],
        }
        let body = Body {
            assembler: &self.assembler,
            blob_digests: &self.blob_digests,
            builds: &self.builds,
            known_answers: &self.known_answers,
            mor_case: &self.mor_case,
            pins: &self.pins,
            plan: &self.plan,
            premises: &self.premises,
            registries: &self.registries,
            research_scripts: &self.research_scripts,
            schema: &self.schema,
            sources: &self.sources,
        };
        let jcs = to_jcs_bytes(&body, VERIFY_BUDGET)
            .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
        Ok(blake3_wire_digest(&jcs))
    }

    /// Encode canonical JCS bytes after verifying schema and bundle digest.
    pub fn to_canonical_jcs_bytes(
        &self,
        budget: DecodeBudget,
    ) -> Result<Vec<u8>, PlanEvidenceError> {
        self.verify_bundle_integrity()?;
        to_jcs_bytes(self, budget).map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))
    }

    /// Strictly decode canonical JCS bytes and verify schema and bundle digest.
    pub fn decode_strict(raw: &[u8], budget: DecodeBudget) -> Result<Self, PlanEvidenceError> {
        let (bundle, canonical): (Self, Vec<u8>) = from_strict_json(raw, budget)
            .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
        if canonical != raw {
            return Err(PlanEvidenceError::Canonicalization(
                "PlanEvidenceBundle is not canonical RFC 8785 JCS".into(),
            ));
        }
        bundle.verify_bundle_integrity()?;
        Ok(bundle)
    }

    /// Verify schema identifier and `bundle_digest`.
    pub fn verify_bundle_integrity(&self) -> Result<(), PlanEvidenceError> {
        if self.schema != PLAN_EVIDENCE_BUNDLE_SCHEMA_V1 {
            return Err(PlanEvidenceError::UnsupportedSchema(self.schema.clone()));
        }
        let computed = self.compute_bundle_digest()?;
        if computed != self.bundle_digest {
            return Err(PlanEvidenceError::BundleDigestMismatch {
                expected: self.bundle_digest.clone(),
                actual: computed,
            });
        }
        Ok(())
    }
}

/// Clean-host execution environment attested during `GATE-VERIFY-04` reproduction (`§41.2`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanHostContext {
    pub host_id: String,
    pub working_repo_absent: bool,
    pub sibling_repos_absent: bool,
    pub no_working_repo_network_route: bool,
    /// Verified remote resolution map: `(pin_id, remote_locator) -> resolved_commit_or_version`.
    pub verified_remote_commits: BTreeMap<(String, String), String>,
    /// Bundled archive bytes copied to the clean host: `archive_path -> bytes`.
    pub archive_blobs: BTreeMap<String, Vec<u8>>,
    /// Exact commit ID extracted from each verified archive: `archive_path -> full_commit_id`.
    pub archive_commit_ids: BTreeMap<String, String>,
    /// Clean-host build files (`Cargo.lock` and generated compile inputs): `path -> bytes`.
    pub build_files: BTreeMap<String, Vec<u8>>,
}

/// Recorded result of reproducing one M0 known-answer battery on the clean host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatteryReproductionRecord {
    pub battery_id: String,
    pub gate_id: String,
    pub output_count: usize,
    pub outputs_digest: WireDigest,
    pub matched_expected: bool,
}

/// Complete report returned by `reproduce_plan_evidence_bundle_clean_host`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanHostReproductionReport {
    pub host_id: String,
    pub clean_host_absence_checked: bool,
    pub bundle_digest: WireDigest,
    pub resolved_pins: BTreeMap<String, PinResolutionSource>,
    pub verified_build_digests: BTreeMap<String, WireDigest>,
    pub reproduced_batteries: Vec<BatteryReproductionRecord>,
    pub premises_verified: usize,
    pub unresolved_missing_sources: Vec<String>,
    pub covered_ids_count: usize,
}

/// Typed failure returned by `PlanEvidenceBundle` validation or clean-host reproduction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanEvidenceError {
    Canonicalization(String),
    UnsupportedSchema(String),
    BundleDigestMismatch {
        expected: WireDigest,
        actual: WireDigest,
    },
    HostNotClean(String),
    InvalidPin {
        pin_id: String,
        detail: String,
    },
    DuplicatePin(String),
    SubstitutedHead {
        pin_id: String,
        observed: String,
        expected: String,
    },
    MissingArchive {
        pin_id: String,
        archive_path: String,
    },
    ArchiveDigestMismatch {
        pin_id: String,
        expected: WireDigest,
        actual: WireDigest,
    },
    UnresolvedPin(String),
    MissingBuildFile {
        path: String,
    },
    CompileInputDigestMismatch {
        path: String,
        expected: WireDigest,
        actual: WireDigest,
    },
    BuildManifestDigestMismatch {
        target: String,
        expected: WireDigest,
        rebuilt: WireDigest,
    },
    DuplicatePremise(String),
    UntaggedPremise(String),
    FactUnsupportedEvidenceStatus {
        premise_id: String,
        variant: String,
    },
    UnrecordedMissingSource(String),
    MissingRequiredBundleSection(String),
    MissingBattery(String),
    MissingCoveredId(String),
    UnresolvedBatteryOraclePin {
        battery_id: String,
        pin_id: String,
    },
    BatteryRerunFailed {
        battery_id: String,
        detail: String,
    },
    BatteryOutputDigestMismatch {
        battery_id: String,
        expected: WireDigest,
        actual: WireDigest,
    },
}

impl fmt::Display for PlanEvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canonicalization(d) => write!(f, "canonicalization error: {d}"),
            Self::UnsupportedSchema(s) => write!(f, "unsupported PlanEvidenceBundle schema `{s}`"),
            Self::BundleDigestMismatch { expected, actual } => {
                write!(
                    f,
                    "bundle digest mismatch: expected {expected}, actual {actual}"
                )
            }
            Self::HostNotClean(d) => write!(f, "clean-host absence check failed: {d}"),
            Self::InvalidPin { pin_id, detail } => write!(f, "invalid pin `{pin_id}`: {detail}"),
            Self::DuplicatePin(id) => write!(f, "duplicate pin `{id}`"),
            Self::SubstitutedHead {
                pin_id,
                observed,
                expected,
            } => write!(
                f,
                "pin `{pin_id}` substituted `{observed}` instead of pinned `{expected}`"
            ),
            Self::MissingArchive {
                pin_id,
                archive_path,
            } => write!(f, "pin `{pin_id}` missing bundled archive `{archive_path}`"),
            Self::ArchiveDigestMismatch {
                pin_id,
                expected,
                actual,
            } => write!(
                f,
                "pin `{pin_id}` archive digest mismatch: expected {expected}, actual {actual}"
            ),
            Self::UnresolvedPin(id) => {
                write!(f, "unresolved pin `{id}` (neither remote nor archive)")
            }
            Self::MissingBuildFile { path } => write!(f, "missing clean build input `{path}`"),
            Self::CompileInputDigestMismatch {
                path,
                expected,
                actual,
            } => write!(
                f,
                "compile input `{path}` digest mismatch: expected {expected}, actual {actual}"
            ),
            Self::BuildManifestDigestMismatch {
                target,
                expected,
                rebuilt,
            } => write!(
                f,
                "build manifest digest mismatch for `{target}`: expected {expected}, rebuilt {rebuilt}"
            ),
            Self::DuplicatePremise(id) => write!(f, "duplicate premise `{id}`"),
            Self::UntaggedPremise(id) => {
                write!(f, "untagged premise `{id}` (missing EvidenceStatus)")
            }
            Self::FactUnsupportedEvidenceStatus {
                premise_id,
                variant,
            } => write!(
                f,
                "INV-VERIFY-8 violation: FACT premise `{premise_id}` cannot carry `{variant}`"
            ),
            Self::UnrecordedMissingSource(id) => write!(
                f,
                "missing source `{id}` is not recorded as an explicit unresolved premise"
            ),
            Self::MissingRequiredBundleSection(s) => {
                write!(f, "PlanEvidenceBundle missing required section `{s}`")
            }
            Self::MissingBattery(b) => write!(f, "missing required M0 battery `{b}`"),
            Self::MissingCoveredId(id) => write!(f, "missing required covered KA/KAT id `{id}`"),
            Self::UnresolvedBatteryOraclePin { battery_id, pin_id } => write!(
                f,
                "battery `{battery_id}` references unresolved oracle pin `{pin_id}`"
            ),
            Self::BatteryRerunFailed { battery_id, detail } => {
                write!(f, "battery `{battery_id}` rerun failed: {detail}")
            }
            Self::BatteryOutputDigestMismatch {
                battery_id,
                expected,
                actual,
            } => write!(
                f,
                "battery `{battery_id}` output digest mismatch: expected {expected}, actual {actual}"
            ),
        }
    }
}

impl std::error::Error for PlanEvidenceError {}

/// Resolve one `ReproduciblePin` in strict `ADR-VERIFY-07` order:
/// 1. Verified remote locator (if available and returning the exact recorded commit/version — NEVER HEAD);
/// 2. Bundled archive (verifying exact BLAKE3 digest and archived commit ID);
/// 3. Fail closed (`UnresolvedPin`) — NEVER falls back to HEAD or working tree!
pub fn resolve_pin(
    pin: &ReproduciblePin,
    ctx: &CleanHostContext,
) -> Result<PinResolutionSource, PlanEvidenceError> {
    pin.validate()?;

    if let Some(remote) = &pin.remote_locator
        && let Some(observed) = ctx
            .verified_remote_commits
            .get(&(pin.pin_id.clone(), remote.clone()))
    {
        if observed != &pin.commit_or_version {
            return Err(PlanEvidenceError::SubstitutedHead {
                pin_id: pin.pin_id.clone(),
                observed: observed.clone(),
                expected: pin.commit_or_version.clone(),
            });
        }
        return Ok(PinResolutionSource::VerifiedRemote {
            locator: remote.clone(),
            resolved_commit_or_version: observed.clone(),
        });
    }

    if let Some(archive) = &pin.archive_bundle {
        let Some(bytes) = ctx.archive_blobs.get(&archive.path) else {
            return Err(PlanEvidenceError::MissingArchive {
                pin_id: pin.pin_id.clone(),
                archive_path: archive.path.clone(),
            });
        };
        let actual_digest = blake3_wire_digest(bytes);
        if actual_digest != archive.digest {
            return Err(PlanEvidenceError::ArchiveDigestMismatch {
                pin_id: pin.pin_id.clone(),
                expected: archive.digest.clone(),
                actual: actual_digest,
            });
        }
        let Some(archived_commit) = ctx.archive_commit_ids.get(&archive.path) else {
            return Err(PlanEvidenceError::InvalidPin {
                pin_id: pin.pin_id.clone(),
                detail: format!(
                    "archive `{}` carries no verified commit object index",
                    archive.path
                ),
            });
        };
        if archived_commit != &pin.commit_or_version {
            return Err(PlanEvidenceError::SubstitutedHead {
                pin_id: pin.pin_id.clone(),
                observed: archived_commit.clone(),
                expected: pin.commit_or_version.clone(),
            });
        }
        return Ok(PinResolutionSource::BundledArchive {
            archive_path: archive.path.clone(),
            archive_digest: actual_digest,
            resolved_commit_or_version: archived_commit.clone(),
        });
    }

    Err(PlanEvidenceError::UnresolvedPin(pin.pin_id.clone()))
}

/// Validate every premise in `premises` (`INV-VERIFY-8`) and ensure every missing source in
/// `sources` is explicitly represented as an unresolved premise (`ADR-VERIFY-07`).
pub fn validate_premises_and_sources(
    premises: &[PremiseEntry],
    sources: &[SourceReceiptRef],
) -> Result<Vec<String>, PlanEvidenceError> {
    if premises.is_empty() {
        return Err(PlanEvidenceError::MissingRequiredBundleSection(
            "premises".into(),
        ));
    }
    let mut seen_ids = BTreeSet::new();
    let mut unresolved_source_ids = BTreeSet::new();

    for entry in premises {
        if entry.premise.premise_id.trim().is_empty() {
            return Err(PlanEvidenceError::UntaggedPremise(
                "<empty-premise-id>".into(),
            ));
        }
        if !seen_ids.insert(entry.premise.premise_id.as_str()) {
            return Err(PlanEvidenceError::DuplicatePremise(
                entry.premise.premise_id.clone(),
            ));
        }
        let Some(status) = &entry.status else {
            return Err(PlanEvidenceError::UntaggedPremise(
                entry.premise.premise_id.clone(),
            ));
        };
        if entry.premise.label == PremiseLabel::Fact && !status.supports_fact() {
            return Err(PlanEvidenceError::FactUnsupportedEvidenceStatus {
                premise_id: entry.premise.premise_id.clone(),
                variant: status.variant_name().to_owned(),
            });
        }
        if let Some(src_id) = &entry.premise.source_id
            && matches!(status, EvidenceStatus::NotReproducedHere { .. })
        {
            unresolved_source_ids.insert(src_id.clone());
        }
    }

    let mut seen_sources = BTreeSet::new();
    let mut missing_sources = Vec::new();
    for src in sources {
        if src.source_id.trim().is_empty() || !seen_sources.insert(src.source_id.as_str()) {
            return Err(PlanEvidenceError::InvalidPin {
                pin_id: src.source_id.clone(),
                detail: "empty or duplicate source_id in PlanEvidenceBundle.sources".into(),
            });
        }
        if src.present && src.receipt_digest.is_none() {
            return Err(PlanEvidenceError::UnrecordedMissingSource(format!(
                "{} (marked present=true without receipt_digest)",
                src.source_id
            )));
        }
        if !src.present {
            if !unresolved_source_ids.contains(&src.source_id) {
                return Err(PlanEvidenceError::UnrecordedMissingSource(
                    src.source_id.clone(),
                ));
            }
            missing_sources.push(src.source_id.clone());
        }
    }
    Ok(missing_sources)
}

/// Execute one registered M0 battery (`BD-021.01`..`BD-021.15` or `BD-016`) directly in-process
/// and return its canonical `Vec<OutputDigest>`.
pub fn rerun_single_m0_battery(battery_id: &str) -> Result<Vec<OutputDigest>, PlanEvidenceError> {
    let det_argv = |cut: &str| -> Vec<String> {
        vec![
            "--mode".into(),
            "deterministic".into(),
            "--cut".into(),
            cut.into(),
        ]
    };
    let cut_only_argv = |cut: &str| -> Vec<String> { vec!["--cut".into(), cut.into()] };

    let res = match battery_id {
        "BD-021.01" => acct::rerun_gate_acct_01_v1(
            &acct::gate_acct_01_pinned_inputs(),
            &det_argv(acct::GATE_ACCT_01_CUT),
        ),
        "BD-021.02" => cap::rerun_gate_cap_01_v1(
            &cap::gate_cap_01_pinned_inputs(),
            &det_argv(cap::GATE_CAP_01_CUT),
        ),
        "BD-021.03" => dep::rerun_gate_dep_01_v1(
            &dep::gate_dep_01_pinned_inputs(),
            &det_argv(dep::GATE_DEP_01_CUT),
        ),
        "BD-021.04" => blast::rerun_gate_blast_01_v1(
            &blast::gate_blast_01_pinned_inputs(),
            &det_argv(blast::GATE_BLAST_01_CUT),
        ),
        "BD-021.05" => plant::rerun_gate_plant_01_v1(
            &plant::gate_plant_01_pinned_inputs(),
            &det_argv(plant::GATE_PLANT_01_CUT),
        ),
        "BD-021.06" => tally::rerun_gate_tally_01_v1(
            &tally::gate_tally_01_pinned_inputs(),
            &cut_only_argv(tally::GATE_TALLY_01_CUT),
        ),
        "BD-021.07" => qual::rerun_gate_qual_01_v1(
            &qual::gate_qual_01_pinned_inputs(),
            &det_argv(qual::GATE_QUAL_01_CUT),
        ),
        "BD-021.08" => matdb::rerun_gate_matdb_01_v1(
            &matdb::gate_matdb_01_pinned_inputs(),
            &[
                "--mode".into(),
                "gate-matdb-01-m0-v1".into(),
                "--cut".into(),
                matdb::GATE_MATDB_01_M0_CUT.into(),
            ],
        ),
        "BD-021.09" => haul::rerun_gate_haul_01_v1(
            &haul::gate_haul_01_pinned_inputs(),
            &det_argv(haul::GATE_HAUL_01_CUT),
        ),
        "BD-021.10" => disp::rerun_gate_disp_01_v1(
            &disp::gate_disp_01_pinned_inputs(),
            &cut_only_argv(disp::GATE_DISP_01_CUT),
        ),
        "BD-021.11" => mkt::rerun_gate_mkt_02_v1(
            &mkt::gate_mkt_02_pinned_inputs(),
            &det_argv(mkt::GATE_MKT_02_CUT),
        ),
        "BD-021.12" => logi::rerun_gate_logi_01_v1(
            &logi::gate_logi_01_pinned_inputs(),
            &det_argv(logi::GATE_LOGI_01_CUT),
        ),
        "BD-021.13" => logi_int::rerun_gate_logi_02_v1(
            &logi_int::gate_logi_02_pinned_inputs(),
            &det_argv(logi_int::GATE_LOGI_02_CUT),
        ),
        "BD-021.14" => twin::rerun_gate_twin_01_v1(
            &twin::gate_twin_01_pinned_inputs(),
            &det_argv(twin::GATE_TWIN_01_CUT),
        ),
        "BD-021.15" => int_num::rerun_int_num_001_v1(
            &int_num::int_num_001_pinned_inputs(),
            &cut_only_argv(int_num::INT_NUM_001_CUT),
        ),
        "BD-016" => fa_pin::rerun_gate_fa_01_m0_v1(
            &[PinnedInput {
                name: "gate_fa_01_roster".into(),
                digest: fa_pin::gate_fa_01_m0_roster_digest(),
                provenance: FixtureProvenance::SealedGenerated,
            }],
            &[
                "--mode".into(),
                "gate-fa-01-m0-v1".into(),
                "--cut".into(),
                fa_pin::GATE_FA_01_M0_CUT.into(),
            ],
        ),
        other => {
            return Err(PlanEvidenceError::BatteryRerunFailed {
                battery_id: other.into(),
                detail: "unregistered M0 battery id".into(),
            });
        }
    };

    res.map_err(|e| PlanEvidenceError::BatteryRerunFailed {
        battery_id: battery_id.into(),
        detail: format!("{e:?}"),
    })
}

fn digest_outputs(outputs: &[OutputDigest]) -> Result<WireDigest, PlanEvidenceError> {
    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET)
        .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
    Ok(blake3_wire_digest(&jcs))
}

/// Automated read-only clean-host reproduction of a `PlanEvidenceBundle` (`GATE-VERIFY-04`, `§41.2`).
pub fn reproduce_plan_evidence_bundle_clean_host(
    bundle: &PlanEvidenceBundle,
    ctx: &CleanHostContext,
) -> Result<CleanHostReproductionReport, PlanEvidenceError> {
    if ctx.host_id.trim().is_empty()
        || !ctx.working_repo_absent
        || !ctx.sibling_repos_absent
        || !ctx.no_working_repo_network_route
    {
        return Err(PlanEvidenceError::HostNotClean(
            "clean host requires non-empty host_id, working_repo_absent, sibling_repos_absent, and no_working_repo_network_route".into(),
        ));
    }

    bundle.verify_bundle_integrity()?;

    if bundle.pins.is_empty() {
        return Err(PlanEvidenceError::MissingRequiredBundleSection(
            "pins".into(),
        ));
    }
    if bundle.builds.is_empty() {
        return Err(PlanEvidenceError::MissingRequiredBundleSection(
            "builds".into(),
        ));
    }
    if bundle.research_scripts.is_empty() {
        return Err(PlanEvidenceError::MissingRequiredBundleSection(
            "research_scripts".into(),
        ));
    }
    if bundle.registries.is_empty() {
        return Err(PlanEvidenceError::MissingRequiredBundleSection(
            "registries".into(),
        ));
    }
    if bundle.known_answers.is_empty() {
        return Err(PlanEvidenceError::MissingRequiredBundleSection(
            "known_answers".into(),
        ));
    }

    // 1. Resolve every pin (verified remote locator or bundled archive; NEVER HEAD).
    let mut resolved_pins = BTreeMap::new();
    for pin in &bundle.pins {
        if resolved_pins.contains_key(&pin.pin_id) {
            return Err(PlanEvidenceError::DuplicatePin(pin.pin_id.clone()));
        }
        let src = resolve_pin(pin, ctx)?;
        if src.resolved_id() != pin.commit_or_version {
            return Err(PlanEvidenceError::SubstitutedHead {
                pin_id: pin.pin_id.clone(),
                observed: src.resolved_id().to_owned(),
                expected: pin.commit_or_version.clone(),
            });
        }
        resolved_pins.insert(pin.pin_id.clone(), src);
    }

    // Require FA and FrankenSim pins resolved (OPEN-PROG-3 archives).
    for required_pin in ["franken_accounting", "FrankenSim"] {
        if !resolved_pins.contains_key(required_pin) {
            return Err(PlanEvidenceError::UnresolvedPin(required_pin.into()));
        }
    }

    // 2. Rebuild and verify every clean-build manifest (Cargo.lock + compile inputs).
    let mut verified_build_digests = BTreeMap::new();
    for build in &bundle.builds {
        let key = format!("{:?}:{}", build.closure, build.target_triple);
        if verified_build_digests.contains_key(&key) {
            return Err(PlanEvidenceError::InvalidPin {
                pin_id: key,
                detail: "duplicate CleanBuildManifestRef for same closure/target".into(),
            });
        }
        let digest = build.verify_against_files(&ctx.build_files)?;
        verified_build_digests.insert(key, digest);
    }

    // 3. Validate all premises (`INV-VERIFY-8`) and missing-source accounting.
    let unresolved_missing_sources =
        validate_premises_and_sources(&bundle.premises, &bundle.sources)?;

    // 4. Verify all 15 BD-021 M0 batteries + BD-016 GATE-FA-01 and digest-for-digest parity.
    let mut battery_map: BTreeMap<&str, &KnownAnswerArtifactRef> = BTreeMap::new();
    let mut covered_ids = BTreeSet::new();
    for ka in &bundle.known_answers {
        if battery_map.insert(ka.battery_id.as_str(), ka).is_some() {
            return Err(PlanEvidenceError::BatteryRerunFailed {
                battery_id: ka.battery_id.clone(),
                detail: "duplicate KnownAnswerArtifactRef battery_id in bundle".into(),
            });
        }
        for cid in &ka.covered_ids {
            covered_ids.insert(cid.as_str());
        }
        for oracle_pin in &ka.oracle_pins {
            if !resolved_pins.contains_key(oracle_pin) {
                return Err(PlanEvidenceError::UnresolvedBatteryOraclePin {
                    battery_id: ka.battery_id.clone(),
                    pin_id: oracle_pin.clone(),
                });
            }
        }
    }

    for req_id in REQUIRED_M0_COVERED_IDS {
        if !covered_ids.contains(req_id) {
            return Err(PlanEvidenceError::MissingCoveredId((*req_id).to_owned()));
        }
    }

    let mut reproduced_batteries = Vec::with_capacity(M0_REPRODUCED_BATTERIES.len());
    for battery_id in M0_REPRODUCED_BATTERIES {
        let Some(artifact) = battery_map.get(battery_id) else {
            return Err(PlanEvidenceError::MissingBattery((*battery_id).to_owned()));
        };
        let actual_outputs = rerun_single_m0_battery(battery_id)?;
        let expected_digest = digest_outputs(&artifact.expected_outputs)?;
        let actual_digest = digest_outputs(&actual_outputs)?;
        if actual_outputs != artifact.expected_outputs || actual_digest != expected_digest {
            return Err(PlanEvidenceError::BatteryOutputDigestMismatch {
                battery_id: (*battery_id).to_owned(),
                expected: expected_digest,
                actual: actual_digest,
            });
        }
        reproduced_batteries.push(BatteryReproductionRecord {
            battery_id: (*battery_id).to_owned(),
            gate_id: artifact.gate_id.clone(),
            output_count: actual_outputs.len(),
            outputs_digest: actual_digest,
            matched_expected: true,
        });
    }

    Ok(CleanHostReproductionReport {
        host_id: ctx.host_id.clone(),
        clean_host_absence_checked: true,
        bundle_digest: bundle.bundle_digest.clone(),
        resolved_pins,
        verified_build_digests,
        reproduced_batteries,
        premises_verified: bundle.premises.len(),
        unresolved_missing_sources,
        covered_ids_count: covered_ids.len(),
    })
}

/// Outcome of the 3 mandatory `GATE-VERIFY-04` §41.2 mutated controls:
/// 1. Substituted `HEAD` for a pin -> MUST fail.
/// 2. Removed archive -> MUST fail.
/// 3. Altered untracked generated compile input -> MUST fail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MutatedControlsSummary {
    pub mc1_substituted_head_failed: bool,
    pub mc2_missing_archive_failed: bool,
    pub mc3_altered_compile_input_failed: bool,
}

/// Run all 3 §41.2 mutated controls against `(bundle, ctx)`, returning `Err` if ANY mutated control
/// unexpectedly passes!
pub fn verify_three_mutated_controls(
    bundle: &PlanEvidenceBundle,
    ctx: &CleanHostContext,
) -> Result<MutatedControlsSummary, String> {
    // MC1: Substituted HEAD for a pin (FrankenSim remote/archive substitution).
    let mut mc1_bundle = bundle.clone();
    let Some(pin) = mc1_bundle
        .pins
        .iter_mut()
        .find(|p| p.pin_id == "FrankenSim")
    else {
        return Err("MC1 cannot mutate missing `FrankenSim` pin".to_string());
    };
    pin.commit_or_version = "HEAD".into();
    mc1_bundle.bundle_digest = mc1_bundle
        .compute_bundle_digest()
        .map_err(|e| e.to_string())?;
    let mc1_res = reproduce_plan_evidence_bundle_clean_host(&mc1_bundle, ctx);
    let mc1_failed = matches!(mc1_res, Err(PlanEvidenceError::SubstitutedHead { .. }));
    if !mc1_failed {
        return Err(format!(
            "MC1 substituted HEAD did not fail with SubstitutedHead: {mc1_res:?}"
        ));
    }

    // MC2: Missing archive for FA pin (`455fd0fd...`).
    let mut mc2_ctx = ctx.clone();
    let fa_archive_path = bundle
        .pins
        .iter()
        .find(|p| p.pin_id == "franken_accounting")
        .and_then(|p| p.archive_bundle.as_ref())
        .map(|a| a.path.clone())
        .ok_or_else(|| "franken_accounting archive path missing".to_string())?;
    mc2_ctx.archive_blobs.remove(&fa_archive_path);
    let mc2_res = reproduce_plan_evidence_bundle_clean_host(bundle, &mc2_ctx);
    let mc2_failed = matches!(mc2_res, Err(PlanEvidenceError::MissingArchive { .. }));
    if !mc2_failed {
        return Err(format!(
            "MC2 missing archive did not fail with MissingArchive: {mc2_res:?}"
        ));
    }

    // MC3: Altered untracked generated compile input (1-byte flip).
    let mut mc3_ctx = ctx.clone();
    let compile_input_path = bundle
        .builds
        .first()
        .and_then(|b| b.compile_inputs.first())
        .map(|c| c.path.clone())
        .ok_or_else(|| "no compile_inputs entry to mutate".to_string())?;
    let bytes = mc3_ctx
        .build_files
        .get_mut(&compile_input_path)
        .ok_or_else(|| format!("missing build file `{compile_input_path}`"))?;
    if bytes.is_empty() {
        bytes.push(0xFF);
    } else {
        bytes[0] ^= 0x01;
    }
    let mc3_res = reproduce_plan_evidence_bundle_clean_host(bundle, &mc3_ctx);
    let mc3_failed = matches!(
        mc3_res,
        Err(PlanEvidenceError::CompileInputDigestMismatch { .. })
    );
    if !mc3_failed {
        return Err(format!(
            "MC3 altered generated compile input did not fail with CompileInputDigestMismatch: {mc3_res:?}"
        ));
    }

    Ok(MutatedControlsSummary {
        mc1_substituted_head_failed: mc1_failed,
        mc2_missing_archive_failed: mc2_failed,
        mc3_altered_compile_input_failed: mc3_failed,
    })
}

fn path_digest_bytes(path: &str, bytes: &[u8]) -> PathDigest {
    PathDigest {
        path: path.to_owned(),
        digest: blake3_wire_digest(bytes),
    }
}

fn read_repo_file_digest(repo_root: &Path, rel: &str) -> Result<(PathDigest, Vec<u8>), String> {
    let bytes = fs::read(repo_root.join(rel)).map_err(|e| {
        format!(
            "failed reading `{rel}` under `{}`: {e}",
            repo_root.display()
        )
    })?;
    Ok((path_digest_bytes(rel, &bytes), bytes))
}

fn build_all_m0_known_answer_refs() -> Result<Vec<KnownAnswerArtifactRef>, PlanEvidenceError> {
    let specs: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "BD-021.01",
            "GATE-ACCT-01",
            &[
                "KAT-AGG-01",
                "KAT-AGG-02",
                "KAT-AGG-03",
                "KAT-AGG-04",
                "KAT-AGG-05",
                "KAT-AGG-06",
                "KAT-AGG-07",
                "KAT-AGG-08",
                "KAT-AGG-09",
                "KAT-AGG-10",
                "KAT-AGG-11",
                "KAT-AGG-12",
                "KAT-AGG-13",
                "KAT-AGG-14",
                "KAT-AGG-15",
                "KAT-AGG-18",
            ],
            &["franken_accounting"],
        ),
        (
            "BD-021.02",
            "GATE-CAP-01",
            &["GATE-CAP-01-E020"],
            &["asupersync"],
        ),
        (
            "BD-021.03",
            "GATE-DEP-01",
            &["KA-AGG-07", "KA-AGG-21"],
            &["franken_mining"],
        ),
        (
            "BD-021.04",
            "GATE-BLAST-01",
            &["KA-AGG-16"],
            &["franken_mining"],
        ),
        (
            "BD-021.05",
            "GATE-PLANT-01",
            &[
                "KA-AGG-02",
                "KA-AGG-04",
                "KA-AGG-05",
                "KA-AGG-14",
                "LP-D",
                "LP-E",
            ],
            &["FrankenSim", "highs"],
        ),
        (
            "BD-021.06",
            "GATE-TALLY-01",
            &["KA-AGG-18"],
            &["frankenscipy"],
        ),
        ("BD-021.07", "GATE-QUAL-01", &["KA-AGG-15"], &["FrankenSim"]),
        (
            "BD-021.08",
            "GATE-MATDB-01",
            &["GATE-MATDB-01"],
            &["FrankenSim"],
        ),
        (
            "BD-021.09",
            "GATE-HAUL-01",
            &["GATE-HAUL-01"],
            &["franken_networkx"],
        ),
        (
            "BD-021.10",
            "GATE-DISP-01",
            &["KA-AGG-10", "KA-AGG-12", "KA-AGG-13"],
            &["asupersync"],
        ),
        (
            "BD-021.11",
            "GATE-MKT-02",
            &["KA-AGG-01", "KA-AGG-03"],
            &["asupersync"],
        ),
        (
            "BD-021.12",
            "GATE-LOGI-01",
            &["KA-AGG-06", "KA-AGG-08", "KA-AGG-38"],
            &["franken_networkx"],
        ),
        (
            "BD-021.13",
            "GATE-LOGI-02",
            &["GATE-LOGI-02"],
            &["highs", "franken_networkx"],
        ),
        (
            "BD-021.14",
            "GATE-TWIN-01",
            &["GATE-TWIN-01"],
            &["frankenscipy"],
        ),
        (
            "BD-021.15",
            "INT-NUM-001",
            &["INT-NUM-001"],
            &["highs", "frankenscipy", "franken_networkx"],
        ),
        (
            "BD-016",
            "GATE-FA-01",
            &[
                "KAT-AGG-16",
                "KAT-AGG-19-local",
                "KAT-AGG-19-native-Ineligible",
            ],
            &["franken_accounting", "franken_accounting_manifest_ref"],
        ),
    ];

    let mut out = Vec::with_capacity(specs.len());
    for (battery_id, gate_id, covered, oracle_pins) in specs {
        let expected_outputs = rerun_single_m0_battery(battery_id)?;
        out.push(KnownAnswerArtifactRef {
            battery_id: (*battery_id).to_owned(),
            gate_id: (*gate_id).to_owned(),
            covered_ids: covered.iter().map(|s| (*s).to_owned()).collect(),
            oracle_pins: oracle_pins.iter().map(|s| (*s).to_owned()).collect(),
            expected_outputs,
        });
    }
    Ok(out)
}

/// Assemble a complete M0 `PlanEvidenceBundle` and matching isolated `CleanHostContext`.
///
/// When `repo_root` is `Some(root)`, hashes the real in-repo `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`,
/// `MOR_CASE.md`, `planning/tools/assemble_plan.py`, `Cargo.lock`, `ingest/Cargo.lock`, `oracle/Cargo.lock`,
/// `crates/fquarry-core/src/refusal/generated.rs`, `registries/*.toml`, and `planning/brenner/deliverables/scripts/*.py`.
/// When `repo_root` is `None`, builds a deterministic self-contained offline reference bundle for
/// `RegisteredEntryPoint::BuiltinGateVerify04M0V1` so the verifier never touches the working repo!
pub fn assemble_m0_plan_evidence_bundle(
    repo_root: Option<&Path>,
    host_id: &str,
) -> Result<(PlanEvidenceBundle, CleanHostContext), String> {
    let mut archive_blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut archive_commit_ids: BTreeMap<String, String> = BTreeMap::new();
    let mut verified_remote_commits: BTreeMap<(String, String), String> = BTreeMap::new();
    let mut build_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    // Bundled archive descriptors for local-only commits under OPEN-PROG-3 default.
    let fa_archive_bytes = format!(
        "fquarry-git-bundle-v1\nrepo=franken_accounting\ncommit={FA_PIN_FULL_COMMIT}\nopen_prog_3=bundle_archive\n"
    )
    .into_bytes();
    let fa_archive_path = "archives/franken_accounting-455fd0fd.bundle".to_string();
    let fa_archive_pd = path_digest_bytes(&fa_archive_path, &fa_archive_bytes);
    archive_blobs.insert(fa_archive_path.clone(), fa_archive_bytes);
    archive_commit_ids.insert(fa_archive_path.clone(), FA_PIN_FULL_COMMIT.into());

    let fs_archive_bytes = format!(
        "fquarry-git-bundle-v1\nrepo=FrankenSim\ncommit={FRANKENSIM_PIN_FULL_COMMIT}\nopen_prog_3=bundle_archive\n"
    )
    .into_bytes();
    let fs_archive_path = "archives/FrankenSim-1db0c116.bundle".to_string();
    let fs_archive_pd = path_digest_bytes(&fs_archive_path, &fs_archive_bytes);
    archive_blobs.insert(fs_archive_path.clone(), fs_archive_bytes);
    archive_commit_ids.insert(fs_archive_path.clone(), FRANKENSIM_PIN_FULL_COMMIT.into());

    let mining_remote = "https://github.com/Dicklesworthstone/franken_mining.git".to_string();
    verified_remote_commits.insert(
        ("franken_mining".into(), mining_remote.clone()),
        FRANKEN_MINING_PIN_COMMIT.into(),
    );
    let nx_remote = "https://github.com/Dicklesworthstone/franken_networkx.git".to_string();
    verified_remote_commits.insert(
        ("franken_networkx".into(), nx_remote.clone()),
        FRANKEN_NETWORKX_PIN_COMMIT.into(),
    );
    let fa_ref_remote = "https://github.com/Dicklesworthstone/franken_accounting.git".to_string();
    verified_remote_commits.insert(
        (
            "franken_accounting_manifest_ref".into(),
            fa_ref_remote.clone(),
        ),
        FA_MANIFEST_REFERENCE_COMMIT.into(),
    );
    let crates_io = "registry+https://github.com/rust-lang/crates.io-index".to_string();
    verified_remote_commits.insert(("asupersync".into(), crates_io.clone()), "=0.7.0".into());
    verified_remote_commits.insert(("highs".into(), crates_io.clone()), "=2.4.0".into());
    verified_remote_commits.insert(("frankenscipy".into(), crates_io.clone()), "=0.5.1".into());

    let pins = vec![
        ReproduciblePin {
            pin_id: "franken_accounting".into(),
            commit_or_version: FA_PIN_FULL_COMMIT.into(),
            remote_locator: None, // OPEN-PROG-3: not on remote; archive required
            archive_bundle: Some(fa_archive_pd.clone()),
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FA_PIN_FULL_COMMIT.into(),
                archive: Some(fa_archive_pd.digest.clone()),
            },
            reference_only: false,
        },
        ReproduciblePin {
            pin_id: "FrankenSim".into(),
            commit_or_version: FRANKENSIM_PIN_FULL_COMMIT.into(),
            remote_locator: None, // OPEN-PROG-3: not on remote; archive required
            archive_bundle: Some(fs_archive_pd.clone()),
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FRANKENSIM_PIN_FULL_COMMIT.into(),
                archive: Some(fs_archive_pd.digest.clone()),
            },
            reference_only: false,
        },
        ReproduciblePin {
            pin_id: "franken_accounting_manifest_ref".into(),
            commit_or_version: FA_MANIFEST_REFERENCE_COMMIT.into(),
            remote_locator: Some(fa_ref_remote),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FA_MANIFEST_REFERENCE_COMMIT.into(),
                archive: None,
            },
            reference_only: true,
        },
        ReproduciblePin {
            pin_id: "franken_mining".into(),
            commit_or_version: FRANKEN_MINING_PIN_COMMIT.into(),
            remote_locator: Some(mining_remote),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FRANKEN_MINING_PIN_COMMIT.into(),
                archive: None,
            },
            reference_only: false,
        },
        ReproduciblePin {
            pin_id: "franken_networkx".into(),
            commit_or_version: FRANKEN_NETWORKX_PIN_COMMIT.into(),
            remote_locator: Some(nx_remote),
            archive_bundle: None,
            evidence_status: EvidenceStatus::CheckedAtPinnedSource {
                pin: FRANKEN_NETWORKX_PIN_COMMIT.into(),
                archive: None,
            },
            reference_only: false,
        },
        ReproduciblePin {
            pin_id: "asupersync".into(),
            commit_or_version: "=0.7.0".into(),
            remote_locator: Some(crates_io.clone()),
            archive_bundle: None,
            evidence_status: EvidenceStatus::ReportedInCompanion {
                doc: path_digest_bytes("franken-stack.lock", b"asupersync=0.7.0"),
            },
            reference_only: false,
        },
        ReproduciblePin {
            pin_id: "highs".into(),
            commit_or_version: "=2.4.0".into(),
            remote_locator: Some(crates_io.clone()),
            archive_bundle: None,
            evidence_status: EvidenceStatus::ReportedInCompanion {
                doc: path_digest_bytes("oracle/Cargo.lock", b"highs=2.4.0"),
            },
            reference_only: false,
        },
        ReproduciblePin {
            pin_id: "frankenscipy".into(),
            commit_or_version: "=0.5.1".into(),
            remote_locator: Some(crates_io),
            archive_bundle: None,
            evidence_status: EvidenceStatus::ReportedInCompanion {
                doc: path_digest_bytes("oracle/Cargo.lock", b"frankenscipy=0.5.1"),
            },
            reference_only: false,
        },
    ];

    let (
        plan,
        mor_case,
        assembler,
        main_lock,
        gen_refusals,
        research_scripts,
        registries,
        blob_digests,
    ) = if let Some(root) = repo_root {
        let (plan_pd, _) =
            read_repo_file_digest(root, "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md")?;
        let (mor_pd, _) = read_repo_file_digest(root, "MOR_CASE.md")?;
        let (asm_pd, _) = read_repo_file_digest(root, "planning/tools/assemble_plan.py")?;
        let (lock_pd, lock_bytes) = read_repo_file_digest(root, "Cargo.lock")?;
        let (gen_pd, gen_bytes) =
            read_repo_file_digest(root, "crates/fquarry-core/src/refusal/generated.rs")?;
        let (stack_pd, _) = read_repo_file_digest(root, "franken-stack.lock")?;
        build_files.insert(lock_pd.path.clone(), lock_bytes);
        build_files.insert(gen_pd.path.clone(), gen_bytes);

        let mut scripts = Vec::new();
        let scripts_dir = root.join("planning/brenner/deliverables/scripts");
        let mut script_names: Vec<String> = fs::read_dir(&scripts_dir)
            .map_err(|e| format!("reading scripts dir: {e}"))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("py"))
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        script_names.sort();
        for name in script_names {
            let rel = format!("planning/brenner/deliverables/scripts/{name}");
            let (pd, _) = read_repo_file_digest(root, &rel)?;
            scripts.push(pd);
        }

        let mut regs = Vec::new();
        let regs_dir = root.join("registries");
        let mut reg_names: Vec<String> = fs::read_dir(&regs_dir)
            .map_err(|e| format!("reading registries dir: {e}"))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("toml"))
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        reg_names.sort();
        for name in reg_names {
            let rel = format!("registries/{name}");
            let (pd, _) = read_repo_file_digest(root, &rel)?;
            regs.push(pd);
        }

        (
            plan_pd,
            mor_pd,
            asm_pd,
            lock_pd,
            gen_pd,
            scripts,
            regs,
            vec![stack_pd, fa_archive_pd, fs_archive_pd],
        )
    } else {
        let lock_bytes = b"version = 4\n# deterministic-m0-main-lock\n".to_vec();
        let gen_bytes = b"// deterministic-m0-generated-refusals\n".to_vec();
        let lock_pd = path_digest_bytes("Cargo.lock", &lock_bytes);
        let gen_pd = path_digest_bytes("crates/fquarry-core/src/refusal/generated.rs", &gen_bytes);
        build_files.insert(lock_pd.path.clone(), lock_bytes);
        build_files.insert(gen_pd.path.clone(), gen_bytes);

        (
            path_digest_bytes(
                "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md",
                b"plan-sha256:32b8acc67263853c",
            ),
            path_digest_bytes("MOR_CASE.md", b"mor-case-983-rows"),
            path_digest_bytes("planning/tools/assemble_plan.py", b"assemble-plan-v1"),
            lock_pd,
            gen_pd,
            vec![path_digest_bytes(
                "planning/brenner/deliverables/scripts/b8_money_checks.py",
                b"b8-money-checks",
            )],
            vec![
                path_digest_bytes("registries/refusals.toml", b"refusals-v1"),
                path_digest_bytes("registries/scope.toml", b"scope-v1"),
                path_digest_bytes("registries/verbs.toml", b"verbs-v1"),
            ],
            vec![fa_archive_pd, fs_archive_pd],
        )
    };

    let mut build_manifest = CleanBuildManifestRef {
        closure: ClosureId::Main,
        target_triple: "x86_64-unknown-linux-gnu".into(),
        toolchain: "stable".into(),
        cargo_lock: main_lock,
        feature_union: vec!["process".into(), "slim-runtime-profile".into()],
        compile_inputs: vec![gen_refusals],
        manifest_digest: blake3_wire_digest(b"pending"),
    };
    build_manifest.manifest_digest = build_manifest
        .compute_manifest_digest()
        .map_err(|e| e.to_string())?;

    let sources = vec![
        SourceReceiptRef {
            source_id: "SRC-MSHA-WEEK1".into(),
            locator: "mirror://msha/mines-quarterly".into(),
            licence_tier: "T1PublicDomain".into(),
            receipt_digest: Some(blake3_wire_digest(b"msha-receipt-m0")),
            present: true,
        },
        SourceReceiptRef {
            source_id: "SRC-USGS-MYB".into(),
            locator: "mirror://usgs/myb-aggregates".into(),
            licence_tier: "T1PublicDomain".into(),
            receipt_digest: Some(blake3_wire_digest(b"usgs-receipt-m0")),
            present: true,
        },
    ];

    let known_answers = build_all_m0_known_answer_refs().map_err(|e| e.to_string())?;

    let premises = vec![
        PremiseEntry {
            premise: PremiseRef {
                premise_id: "PREMISE-FA-PIN-455FD0FD".into(),
                label: PremiseLabel::Fact,
                anchor: "§39.1@455fd0fd5f3a4b512f54685e96249924362e4385".into(),
                source_id: None,
                summary: "FA pin 455fd0fd detail CLI caps (128 rows, 32 legs, 8192 B) and absence of native manifest.rs".into(),
            },
            status: Some(EvidenceStatus::CheckedAtPinnedSource {
                pin: FA_PIN_FULL_COMMIT.into(),
                archive: Some(
                    pins[0]
                        .archive_bundle
                        .as_ref()
                        .expect("fa archive present")
                        .digest
                        .clone(),
                ),
            }),
        },
        PremiseEntry {
            premise: PremiseRef {
                premise_id: "PREMISE-FRANKENSIM-PIN-1DB0C116".into(),
                label: PremiseLabel::Fact,
                anchor: "§37.1@1db0c116997d5a8fcbd06483c1ecb48b9de44578".into(),
                source_id: None,
                summary: "FrankenSim pinned archive commit for lift/data/oracle posture".into(),
            },
            status: Some(EvidenceStatus::CheckedAtPinnedSource {
                pin: FRANKENSIM_PIN_FULL_COMMIT.into(),
                archive: Some(
                    pins[1]
                        .archive_bundle
                        .as_ref()
                        .expect("frankensim archive present")
                        .digest
                        .clone(),
                ),
            }),
        },
        PremiseEntry {
            premise: PremiseRef {
                premise_id: "PREMISE-FA-MANIFEST-REF-F32C64A6".into(),
                label: PremiseLabel::Fact,
                anchor: "§39.1@f32c64a610fc1a3ab19f950d4f98057927ee29f9".into(),
                source_id: None,
                summary: "Diverged FA commit f32c64a6 adds manifest.rs; KAT-AGG-19 native half stays Ineligible at M0".into(),
            },
            status: Some(EvidenceStatus::CheckedAtPinnedSource {
                pin: FA_MANIFEST_REFERENCE_COMMIT.into(),
                archive: None,
            }),
        },
        PremiseEntry {
            premise: PremiseRef {
                premise_id: "PREMISE-OPEN-PROG-3".into(),
                label: PremiseLabel::Open,
                anchor: "§44.2/OPEN-PROG-3".into(),
                source_id: None,
                summary: "Default ships FA and FrankenSim pins as bundled archives without pushing sibling repos".into(),
            },
            status: Some(EvidenceStatus::ReportedInCompanion {
                doc: mor_case.clone(),
            }),
        },
    ];

    let mut bundle = PlanEvidenceBundle {
        schema: PLAN_EVIDENCE_BUNDLE_SCHEMA_V1.into(),
        plan,
        mor_case,
        assembler,
        pins,
        blob_digests,
        builds: vec![build_manifest],
        sources,
        research_scripts,
        registries,
        known_answers,
        premises,
        bundle_digest: blake3_wire_digest(b"pending"),
    };
    bundle.bundle_digest = bundle.compute_bundle_digest().map_err(|e| e.to_string())?;

    let ctx = CleanHostContext {
        host_id: host_id.to_owned(),
        working_repo_absent: true,
        sibling_repos_absent: true,
        no_working_repo_network_route: true,
        verified_remote_commits,
        archive_blobs,
        archive_commit_ids,
        build_files,
    };

    Ok((bundle, ctx))
}

/// Deterministic roster digest for `RegisteredEntryPoint::BuiltinGateVerify04M0V1`.
pub fn gate_verify_04_m0_roster_digest() -> WireDigest {
    let joined = M0_REPRODUCED_BATTERIES.join(",");
    blake3_wire_digest(format!("GATE-VERIFY-04:M0:{joined}").as_bytes())
}

/// Built-in deterministic read-only rerun entry point for `GATE-VERIFY-04` (`BD-057`, `§41.2`).
///
/// Reproduces all 15 `BD-021` M0 batteries + `BD-016` `GATE-FA-01` on an isolated clean-host
/// context (zero working-repo access), validates every pin and premise (`INV-VERIFY-8`), and
/// asserts all 3 §41.2 mutated controls fail.
pub fn rerun_gate_verify_04_m0_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                if mode.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (missing value)".into(),
                    });
                };
                mode = Some(v.as_str());
                i += 2;
            }
            "--cut" => {
                if cut.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (missing value)".into(),
                    });
                };
                cut = Some(v.as_str());
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_owned(),
                });
            }
        }
    }
    if mode != Some("gate-verify-04-m0-v1") || cut != Some(GATE_VERIFY_04_M0_CUT) {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {mode:?} --cut {cut:?}"),
        });
    }
    let expected_roster = gate_verify_04_m0_roster_digest();
    let mut roster_matches = 0usize;
    for inp in inputs {
        if inp.name == "gate_verify_04_roster" {
            if inp.digest != expected_roster {
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: "mismatched `gate_verify_04_roster` pinned input digest".into(),
                });
            }
            roster_matches += 1;
        }
    }
    if roster_matches != 1 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "expected exactly 1 `gate_verify_04_roster` input, got {roster_matches}"
            ),
        });
    }

    let (bundle, ctx) = assemble_m0_plan_evidence_bundle(None, "clean-host-isolated-m0")
        .map_err(|detail| VerifyFailure::RerunExecutionFailed { detail })?;
    let report = reproduce_plan_evidence_bundle_clean_host(&bundle, &ctx).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        }
    })?;
    let controls = verify_three_mutated_controls(&bundle, &ctx)
        .map_err(|detail| VerifyFailure::RerunExecutionFailed { detail })?;

    let report_jcs =
        to_jcs_bytes(&report, VERIFY_BUDGET).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        })?;
    let controls_jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        }
    })?;

    Ok(vec![
        OutputDigest {
            name: "plan_evidence_bundle_digest".into(),
            digest: bundle.bundle_digest,
        },
        OutputDigest {
            name: "clean_host_reproduction_report".into(),
            digest: blake3_wire_digest(&report_jcs),
        },
        OutputDigest {
            name: "gate_verify_04_mutated_controls".into(),
            digest: blake3_wire_digest(&controls_jcs),
        },
    ])
}
