//! `PlanEvidenceBundle` (ADR-VERIFY-07): what a reader without our repositories needs to check the plan, and the
//! clean-host reproduction that GATE-VERIFY-04 runs on it (§41.2).
//!
//! Nothing here asserts a fact about a host, an archive or a build. The caller measures them and passes them in as
//! [`HostObservation`], [`MeasuredArchive`] and a source tree on disk. [`super::assemble`] builds the bundle.
//! `EvidenceStatus` is BD-015's; this module defines no second one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{
    CleanBuildManifest, OracleRef, OutputDigest, PathDigest, VERIFY_BUDGET,
};
use crate::gates::verify::{DEFAULT_RERUN_TIMEOUT, execute_external_binary};
use crate::known_answers::{
    acct, blake3_wire_digest, blast, cap, dep, disp, haul, logi, logi_int, mkt, plant, tally, twin,
};

use super::{
    ClosureId, EvidenceStatus, is_valid_commit_or_exact_version, is_valid_full_commit_hex,
};

/// Schema of [`PlanEvidenceBundle`].
pub const PLAN_EVIDENCE_BUNDLE_SCHEMA_V1: &str = "fquarry.plan_evidence_bundle.v1";

/// The pinned `franken_accounting` commit.
pub const FA_PIN_FULL_COMMIT: &str = "455fd0fd5f3a4b512f54685e96249924362e4385";
/// The pinned FrankenSim commit.
pub const FRANKENSIM_PIN_FULL_COMMIT: &str = "1db0c116997d5a8fcbd06483c1ecb48b9de44578";
/// The manifest-capable `franken_accounting` commit. It is not admitted; KAT-AGG-19's native half cites it.
pub const FA_MANIFEST_REFERENCE_COMMIT: &str = "f32c64a610fc1a3ab19f950d4f98057927ee29f9";

/// The M0 batteries that the clean host reruns, with the gate of each.
pub const M0_REPRODUCED_BATTERIES: [(&str, &str); 16] = [
    ("BD-021.01", "GATE-ACCT-01"),
    ("BD-021.02", "GATE-CAP-01"),
    ("BD-021.03", "GATE-DEP-01"),
    ("BD-021.04", "GATE-BLAST-01"),
    ("BD-021.05", "GATE-PLANT-01"),
    ("BD-021.06", "GATE-TALLY-01"),
    ("BD-021.07", "GATE-QUAL-01"),
    ("BD-021.08", "GATE-MATDB-01"),
    ("BD-021.09", "GATE-HAUL-01"),
    ("BD-021.10", "GATE-DISP-01"),
    ("BD-021.11", "GATE-MKT-02"),
    ("BD-021.12", "GATE-LOGI-01"),
    ("BD-021.13", "GATE-LOGI-02"),
    ("BD-021.14", "GATE-TWIN-01"),
    ("BD-021.15", "INT-NUM-001"),
    ("BD-016", "GATE-FA-01"),
];

/// Each answer that §45.3's GATE-VERIFY-04 row names, with the battery and the registered output that hold it.
/// The rosters it names as a whole (GATE-MATDB-01, GATE-HAUL-01, GATE-LOGI-02, GATE-TWIN-01, INT-NUM-001 and
/// GATE-FA-01) are covered by [`M0_REPRODUCED_BATTERIES`].
pub const REQUIRED_M0_ANSWERS: [(&str, &str, &str); 36] = [
    ("KA-AGG-01", "BD-021.11", "ka-agg-01"),
    ("KA-AGG-02", "BD-021.05", "ka-agg-02-04-05"),
    ("KA-AGG-03", "BD-021.11", "ka-agg-03"),
    ("KA-AGG-04", "BD-021.05", "ka-agg-02-04-05"),
    ("KA-AGG-05", "BD-021.05", "ka-agg-02-04-05"),
    ("KA-AGG-06", "BD-021.12", "ka-agg-06"),
    ("KA-AGG-07", "BD-021.03", "dep-05-ka-agg-07"),
    ("KA-AGG-08", "BD-021.12", "ka-agg-08"),
    ("KA-AGG-10", "BD-021.10", "ka-agg-10"),
    ("KA-AGG-12", "BD-021.10", "ka-agg-12"),
    ("KA-AGG-13", "BD-021.10", "ka-agg-13"),
    ("KA-AGG-14", "BD-021.05", "ka-agg-14-whiten"),
    ("KA-AGG-15", "BD-021.07", "ka-agg-15"),
    ("KA-AGG-16", "BD-021.04", "blast-02-ka16-window-4ms"),
    ("KA-AGG-18", "BD-021.06", "tally-11"),
    ("KA-AGG-21", "BD-021.03", "dep-02-ka-agg-21"),
    ("KA-AGG-38", "BD-021.12", "ka-agg-38"),
    ("KAT-AGG-01", "BD-021.01", "kat-agg-01"),
    ("KAT-AGG-02", "BD-021.01", "kat-agg-02"),
    ("KAT-AGG-03", "BD-021.01", "kat-agg-03"),
    ("KAT-AGG-04", "BD-021.01", "kat-agg-04"),
    ("KAT-AGG-05", "BD-021.01", "kat-agg-05"),
    ("KAT-AGG-06", "BD-021.01", "kat-agg-06"),
    ("KAT-AGG-07", "BD-021.01", "kat-agg-07"),
    ("KAT-AGG-08", "BD-021.01", "kat-agg-08"),
    ("KAT-AGG-09", "BD-021.01", "kat-agg-09"),
    ("KAT-AGG-10", "BD-021.01", "kat-agg-10"),
    ("KAT-AGG-11", "BD-021.01", "kat-agg-11"),
    ("KAT-AGG-12", "BD-021.01", "kat-agg-12"),
    ("KAT-AGG-13", "BD-021.01", "kat-agg-13"),
    ("KAT-AGG-14", "BD-021.01", "kat-agg-14"),
    ("KAT-AGG-15", "BD-021.01", "kat-agg-15"),
    ("KAT-AGG-18", "BD-021.01", "kat-agg-18"),
    ("E020", "BD-021.02", "e020-dcf"),
    ("LP Case D", "BD-021.05", "lp-case-d"),
    ("LP Case E", "BD-021.05", "lp-case-e"),
];

/// One source or dependency pin that a reader can resolve (ADR-VERIFY-07, §40.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReproduciblePin {
    pub pin_id: String,
    /// The full 40-hex commit id or the exact crate version (`=X.Y.Z`), never `HEAD` or a short id.
    pub commit_or_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote_locator: Option<String>,
    /// The archive that the bundle carries for this pin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_bundle: Option<PathDigest>,
    pub evidence_status: EvidenceStatus,
    /// Cited for context only and never admitted.
    #[serde(default)]
    pub reference_only: bool,
}

impl ReproduciblePin {
    /// What a remote or an archive has to prove: the commit; `name =X.Y.Z` for a crate of a registry; or, for a version
    /// of a git repository, the commit that the version was checked at.
    pub fn identity(&self) -> Option<String> {
        if is_valid_full_commit_hex(&self.commit_or_version) {
            return Some(self.commit_or_version.clone());
        }
        if let Some((_, name)) = self.remote_locator.as_deref()?.split_once('#') {
            return Some(format!("{name} {}", self.commit_or_version));
        }
        self.commit().map(str::to_owned)
    }

    /// The commit that the pin names or was checked at.
    pub fn commit(&self) -> Option<&str> {
        let checked = match &self.evidence_status {
            EvidenceStatus::CheckedAtPinnedSource { pin, .. } => pin,
            _ => &self.commit_or_version,
        };
        [&self.commit_or_version, checked]
            .into_iter()
            .map(String::as_str)
            .find(|id| is_valid_full_commit_hex(id))
    }

    pub fn validate(&self) -> Result<(), PlanEvidenceError> {
        let invalid = |detail: String| {
            Err(PlanEvidenceError::InvalidPin {
                pin_id: self.pin_id.clone(),
                detail,
            })
        };
        if self.pin_id.trim().is_empty() {
            return invalid("pin_id must be non-empty".into());
        }
        if self.commit_or_version.to_ascii_uppercase().contains("HEAD") {
            return Err(PlanEvidenceError::SubstitutedHead {
                pin_id: self.pin_id.clone(),
                observed: self.commit_or_version.clone(),
                expected: "a full commit id or an exact version".into(),
            });
        }
        if !is_valid_commit_or_exact_version(&self.commit_or_version) {
            return invalid(format!(
                "`{}` is neither a full 40-hex commit id nor an exact `=X.Y.Z` version",
                self.commit_or_version
            ));
        }
        if let EvidenceStatus::CheckedAtPinnedSource { pin, archive } = &self.evidence_status {
            if is_valid_full_commit_hex(&self.commit_or_version) && pin != &self.commit_or_version {
                return invalid(format!(
                    "checked at `{pin}`, but the pin is `{}`",
                    self.commit_or_version
                ));
            }
            if let (Some(checked), Some(carried)) = (archive, &self.archive_bundle)
                && checked != &carried.digest
            {
                return Err(PlanEvidenceError::ArchiveDigestMismatch {
                    pin_id: self.pin_id.clone(),
                    expected: carried.digest.clone(),
                    actual: checked.clone(),
                });
            }
        }
        Ok(())
    }
}

/// How a pin was resolved.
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

/// The measured `CleanBuildManifest` (BD-001) of one build, and its lock file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildRecord {
    pub closure: ClosureId,
    pub target_triple: String,
    pub cargo_lock: PathDigest,
    pub manifest: CleanBuildManifest,
    pub manifest_digest: WireDigest,
}

impl BuildRecord {
    /// Check that `tree` is the source tree that the manifest was measured on. A changed lock file or compile input is
    /// named; any other changed, missing or untracked file changes the tree digest.
    pub fn verify_tree(&self, tree: &Path) -> Result<(), PlanEvidenceError> {
        let actual = self
            .manifest
            .digest()
            .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
        if actual != self.manifest_digest {
            return Err(PlanEvidenceError::BuildTreeMismatch {
                target: self.target_triple.clone(),
                detail: format!(
                    "the manifest has digest {actual}, not {}",
                    self.manifest_digest
                ),
            });
        }
        verify_file(tree, &self.cargo_lock)?;
        for input in self
            .manifest
            .generated_sources
            .iter()
            .chain(&self.manifest.build_scripts_and_proc_macros)
        {
            verify_file(tree, input)?;
        }
        self.manifest
            .verify_directory_tree(tree)
            .map(|_| ())
            .map_err(|detail| PlanEvidenceError::BuildTreeMismatch {
                target: self.target_triple.clone(),
                detail,
            })
    }
}

/// A source endpoint of the mirror roster and the latest receipt the bundle has for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceReceiptRef {
    pub source_id: String,
    pub locator: String,
    pub licence_tier: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_digest: Option<WireDigest>,
}

/// One known-answer battery, as its committed stage file registers it. The expected outputs were derived from the
/// fixtures without product code (`fixtures/known_answers/derive_stages.py`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownAnswerArtifactRef {
    pub battery_id: String,
    pub gate_id: String,
    pub stage: PathDigest,
    pub argv: Vec<String>,
    pub oracles: Vec<OracleRef>,
    pub expected_outputs: Vec<OutputDigest>,
}

/// Label of a plan statement (§0.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum PremiseLabel {
    Fact,
    Design,
    Hypothesis,
    Target,
    Open,
}

/// One load-bearing premise and where the plan states it.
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

/// A premise with its status. The status is optional so that an untagged premise can be read and refused.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PremiseEntry {
    pub premise: PremiseRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<EvidenceStatus>,
}

/// The unresolved premise that stands for a source without a receipt (ADR-VERIFY-07).
pub fn missing_source_premise(source: &SourceReceiptRef) -> PremiseEntry {
    PremiseEntry {
        premise: PremiseRef {
            premise_id: format!("source:{}", source.source_id),
            label: PremiseLabel::Open,
            anchor: source.locator.clone(),
            source_id: Some(source.source_id.clone()),
            summary: format!("the bundle has no receipt for `{}`", source.source_id),
        },
        status: Some(EvidenceStatus::NotReproducedHere {
            why: "no receipt in the bundle".into(),
        }),
    }
}

/// What is released with the plan and with every milestone report (ADR-VERIFY-07, §40.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanEvidenceBundle {
    pub schema: String,
    pub plan: PathDigest,
    pub mor_case: PathDigest,
    pub assembler: PathDigest,
    pub pins: Vec<ReproduciblePin>,
    pub blob_digests: Vec<PathDigest>,
    pub builds: Vec<BuildRecord>,
    pub sources: Vec<SourceReceiptRef>,
    pub research_scripts: Vec<PathDigest>,
    pub registries: Vec<PathDigest>,
    pub known_answers: Vec<KnownAnswerArtifactRef>,
    pub premises: Vec<PremiseEntry>,
    /// BLAKE3 of the canonical encoding of the other fields.
    pub bundle_digest: WireDigest,
}

impl PlanEvidenceBundle {
    pub fn compute_bundle_digest(&self) -> Result<WireDigest, PlanEvidenceError> {
        let canonical = |e: &dyn fmt::Display| PlanEvidenceError::Canonicalization(e.to_string());
        let mut body = serde_json::to_value(self).map_err(|e| canonical(&e))?;
        if let Some(fields) = body.as_object_mut() {
            fields.remove("bundle_digest");
        }
        let jcs = to_jcs_bytes(&body, VERIFY_BUDGET).map_err(|e| canonical(&e))?;
        Ok(blake3_wire_digest(&jcs))
    }

    pub fn to_canonical_jcs_bytes(
        &self,
        budget: DecodeBudget,
    ) -> Result<Vec<u8>, PlanEvidenceError> {
        self.verify_bundle_integrity()?;
        to_jcs_bytes(self, budget).map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))
    }

    pub fn decode_strict(raw: &[u8], budget: DecodeBudget) -> Result<Self, PlanEvidenceError> {
        let (bundle, canonical): (Self, Vec<u8>) = from_strict_json(raw, budget)
            .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
        if canonical != raw {
            return Err(PlanEvidenceError::Canonicalization(
                "the bundle is not in its canonical encoding".into(),
            ));
        }
        bundle.verify_bundle_integrity()?;
        Ok(bundle)
    }

    pub fn verify_bundle_integrity(&self) -> Result<(), PlanEvidenceError> {
        if self.schema != PLAN_EVIDENCE_BUNDLE_SCHEMA_V1 {
            return Err(PlanEvidenceError::UnsupportedSchema(self.schema.clone()));
        }
        let actual = self.compute_bundle_digest()?;
        if actual != self.bundle_digest {
            return Err(PlanEvidenceError::BundleDigestMismatch {
                expected: self.bundle_digest.clone(),
                actual,
            });
        }
        Ok(())
    }

    /// Check every file that the bundle names against the copy in `tree`.
    pub fn verify_files(&self, tree: &Path) -> Result<usize, PlanEvidenceError> {
        let files: Vec<&PathDigest> = [&self.plan, &self.mor_case, &self.assembler]
            .into_iter()
            .chain(&self.blob_digests)
            .chain(&self.research_scripts)
            .chain(&self.registries)
            .chain(self.known_answers.iter().map(|battery| &battery.stage))
            .collect();
        files.iter().try_for_each(|file| verify_file(tree, file))?;
        Ok(files.len())
    }
}

fn verify_file(tree: &Path, file: &PathDigest) -> Result<(), PlanEvidenceError> {
    let bytes = fs::read(tree.join(&file.path)).map_err(|e| PlanEvidenceError::FileUnreadable {
        path: file.path.clone(),
        detail: e.to_string(),
    })?;
    let actual = blake3_wire_digest(&bytes);
    if actual != file.digest {
        return Err(PlanEvidenceError::FileDigestMismatch {
            path: file.path.clone(),
            expected: file.digest.clone(),
            actual,
        });
    }
    Ok(())
}

/// What the caller found on the host that runs the reproduction. Each list must be empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostObservation {
    pub host_id: String,
    /// Network interfaces other than loopback.
    pub network_interfaces: Vec<String>,
    /// Git repositories that this user can see.
    pub repositories: Vec<String>,
    /// Environment variables and files that can hold a credential.
    pub credentials: Vec<String>,
}

impl HostObservation {
    pub fn require_clean(&self) -> Result<(), PlanEvidenceError> {
        let found: Vec<&str> = [
            &self.network_interfaces,
            &self.repositories,
            &self.credentials,
        ]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
        if self.host_id.trim().is_empty() {
            return Err(PlanEvidenceError::HostNotClean("it has no id".into()));
        }
        if !found.is_empty() {
            return Err(PlanEvidenceError::HostNotClean(found.join(", ")));
        }
        Ok(())
    }
}

/// What the caller measured on one archive file: its digest, and the [`ReproduciblePin::identity`] that its content
/// proves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuredArchive {
    pub digest: WireDigest,
    pub identity: String,
}

/// The case program of a battery that starts pinned programs, as this host built it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryProgram {
    pub executable_path: String,
    pub binary_digest: WireDigest,
    /// What this host adds to the registered arguments, such as the folder with the pinned programs.
    pub host_args: Vec<String>,
}

/// Everything the reproduction may use besides the bundle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanHostContext {
    pub host: HostObservation,
    /// `(pin_id, locator)` to the [`ReproduciblePin::identity`] that the remote returned for the pin.
    pub remotes: BTreeMap<(String, String), String>,
    /// Archive path in the bundle to its measurement.
    pub archives: BTreeMap<String, MeasuredArchive>,
    /// Battery id to its case program, for each battery that needs one.
    pub programs: BTreeMap<String, BatteryProgram>,
    /// The export of the commit that the bundle describes.
    pub tree: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatteryReproduction {
    pub battery_id: String,
    pub gate_id: String,
    pub output_count: usize,
    pub outputs_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanHostReproduction {
    pub host_id: String,
    pub bundle_digest: WireDigest,
    pub files_verified: usize,
    pub resolved_pins: BTreeMap<String, PinResolutionSource>,
    pub batteries: Vec<BatteryReproduction>,
    pub premises: usize,
    pub sources_without_receipt: Vec<String>,
}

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
    FileUnreadable {
        path: String,
        detail: String,
    },
    /// A file whose content the assembler cannot use.
    Malformed {
        path: String,
        detail: String,
    },
    FileDigestMismatch {
        path: String,
        expected: WireDigest,
        actual: WireDigest,
    },
    BuildTreeMismatch {
        target: String,
        detail: String,
    },
    DuplicatePremise(String),
    UntaggedPremise(String),
    /// FACT premises whose status cannot support a FACT (INV-VERIFY-8), by id.
    UnsupportedFacts(Vec<String>),
    UnrecordedMissingSource(String),
    /// A section, battery or answer that a complete M0 bundle has.
    Incomplete(String),
    BatteryRerunFailed {
        battery_id: String,
        detail: String,
    },
    BatteryOutputMismatch {
        battery_id: String,
        differing: Vec<String>,
    },
}

impl PlanEvidenceError {
    /// FQUARRY-REF-232 for bytes or identities that are not the recorded ones, FQUARRY-REF-233 for missing coverage.
    pub fn refusal_code(&self) -> &'static str {
        match self {
            Self::HostNotClean(_)
            | Self::MissingArchive { .. }
            | Self::UnresolvedPin(_)
            | Self::FileUnreadable { .. }
            | Self::DuplicatePremise(_)
            | Self::UntaggedPremise(_)
            | Self::UnsupportedFacts(_)
            | Self::UnrecordedMissingSource(_)
            | Self::Incomplete(_)
            | Self::BatteryRerunFailed { .. }
            | Self::BatteryOutputMismatch { .. } => "FQUARRY-REF-233",
            Self::Canonicalization(_)
            | Self::UnsupportedSchema(_)
            | Self::BundleDigestMismatch { .. }
            | Self::InvalidPin { .. }
            | Self::SubstitutedHead { .. }
            | Self::ArchiveDigestMismatch { .. }
            | Self::Malformed { .. }
            | Self::FileDigestMismatch { .. }
            | Self::BuildTreeMismatch { .. } => "FQUARRY-REF-232",
        }
    }
}

impl fmt::Display for PlanEvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Canonicalization(detail) => write!(f, "canonical encoding: {detail}"),
            Self::UnsupportedSchema(schema) => write!(f, "unsupported bundle schema `{schema}`"),
            Self::BundleDigestMismatch { expected, actual } => {
                write!(f, "the bundle has digest {actual}, not {expected}")
            }
            Self::HostNotClean(found) => write!(f, "the host is not clean: {found}"),
            Self::InvalidPin { pin_id, detail } => write!(f, "pin `{pin_id}`: {detail}"),
            Self::SubstitutedHead {
                pin_id,
                observed,
                expected,
            } => write!(f, "pin `{pin_id}`: `{observed}` stands in for {expected}"),
            Self::MissingArchive {
                pin_id,
                archive_path,
            } => write!(f, "pin `{pin_id}`: the archive `{archive_path}` is missing"),
            Self::ArchiveDigestMismatch {
                pin_id,
                expected,
                actual,
            } => write!(
                f,
                "pin `{pin_id}`: the archive has digest {actual}, not {expected}"
            ),
            Self::UnresolvedPin(id) => write!(f, "pin `{id}` has no remote and no archive"),
            Self::FileUnreadable { path, detail } => write!(f, "cannot read `{path}`: {detail}"),
            Self::Malformed { path, detail } => write!(f, "`{path}`: {detail}"),
            Self::FileDigestMismatch {
                path,
                expected,
                actual,
            } => write!(f, "`{path}` has digest {actual}, not {expected}"),
            Self::BuildTreeMismatch { target, detail } => {
                write!(f, "the build for {target}: {detail}")
            }
            Self::DuplicatePremise(id) => write!(f, "premise `{id}` is there twice"),
            Self::UntaggedPremise(id) => write!(f, "premise `{id}` has no evidence status"),
            Self::UnsupportedFacts(ids) => write!(
                f,
                "FACT premises without evidence in the bundle: {}",
                ids.join(", ")
            ),
            Self::UnrecordedMissingSource(id) => write!(
                f,
                "source `{id}` has no receipt and no unresolved premise says so"
            ),
            Self::Incomplete(what) => write!(f, "the bundle lacks {what}"),
            Self::BatteryRerunFailed { battery_id, detail } => {
                write!(f, "battery `{battery_id}` did not run: {detail}")
            }
            Self::BatteryOutputMismatch {
                battery_id,
                differing,
            } if differing.is_empty() => write!(
                f,
                "battery `{battery_id}` gave its registered answers in another order or number"
            ),
            Self::BatteryOutputMismatch {
                battery_id,
                differing,
            } => write!(
                f,
                "battery `{battery_id}` answered differently: {}",
                differing.join(", ")
            ),
        }
    }
}

impl std::error::Error for PlanEvidenceError {}

/// Resolve a pin from its verified remote, else from its archive, and never from `HEAD` or a working tree.
pub fn resolve_pin(
    pin: &ReproduciblePin,
    ctx: &CleanHostContext,
) -> Result<PinResolutionSource, PlanEvidenceError> {
    pin.validate()?;
    let Some(identity) = pin.identity() else {
        return Err(PlanEvidenceError::UnresolvedPin(pin.pin_id.clone()));
    };
    let require = |observed: &str| {
        if observed == identity {
            return Ok(pin.commit_or_version.clone());
        }
        Err(PlanEvidenceError::SubstitutedHead {
            pin_id: pin.pin_id.clone(),
            observed: observed.to_owned(),
            expected: identity.clone(),
        })
    };
    if let Some(locator) = &pin.remote_locator
        && let Some(observed) = ctx.remotes.get(&(pin.pin_id.clone(), locator.clone()))
    {
        return Ok(PinResolutionSource::VerifiedRemote {
            locator: locator.clone(),
            resolved_commit_or_version: require(observed)?,
        });
    }
    let Some(archive) = &pin.archive_bundle else {
        return Err(PlanEvidenceError::UnresolvedPin(pin.pin_id.clone()));
    };
    let Some(measured) = ctx.archives.get(&archive.path) else {
        return Err(PlanEvidenceError::MissingArchive {
            pin_id: pin.pin_id.clone(),
            archive_path: archive.path.clone(),
        });
    };
    if measured.digest != archive.digest {
        return Err(PlanEvidenceError::ArchiveDigestMismatch {
            pin_id: pin.pin_id.clone(),
            expected: archive.digest.clone(),
            actual: measured.digest.clone(),
        });
    }
    Ok(PinResolutionSource::BundledArchive {
        archive_path: archive.path.clone(),
        archive_digest: measured.digest.clone(),
        resolved_commit_or_version: require(&measured.identity)?,
    })
}

/// Check INV-VERIFY-8 and that an unresolved premise stands for each source without a receipt. Returns those sources.
pub fn validate_premises_and_sources(
    premises: &[PremiseEntry],
    sources: &[SourceReceiptRef],
) -> Result<Vec<String>, PlanEvidenceError> {
    if premises.is_empty() {
        return Err(PlanEvidenceError::Incomplete("premises".into()));
    }
    let (mut ids, mut unresolved, mut unsupported) = (BTreeSet::new(), BTreeSet::new(), Vec::new());
    for PremiseEntry { premise, status } in premises {
        let id = &premise.premise_id;
        if !ids.insert(id.as_str()) {
            return Err(PlanEvidenceError::DuplicatePremise(id.clone()));
        }
        let (Some(status), false) = (status, id.trim().is_empty()) else {
            return Err(PlanEvidenceError::UntaggedPremise(id.clone()));
        };
        if premise.label == PremiseLabel::Fact && !status.supports_fact() {
            unsupported.push(id.clone());
        }
        if let (Some(source), EvidenceStatus::NotReproducedHere { .. }) =
            (&premise.source_id, status)
        {
            unresolved.insert(source.as_str());
        }
    }
    if !unsupported.is_empty() {
        return Err(PlanEvidenceError::UnsupportedFacts(unsupported));
    }
    let mut missing = Vec::new();
    for source in sources.iter().filter(|s| s.receipt_digest.is_none()) {
        if !unresolved.contains(source.source_id.as_str()) {
            return Err(PlanEvidenceError::UnrecordedMissingSource(
                source.source_id.clone(),
            ));
        }
        missing.push(source.source_id.clone());
    }
    Ok(missing)
}

/// Rerun one battery and compare each output with the registered one. BD-016 runs the pinned `fa`, BD-021.08 the pinned
/// `matdb-pack`, BD-021.15 the program of the `oracle` closure, and BD-021.07 reads tables that stay on the mirror
/// host, so each of these is a program of its own from `programs`. Every other battery is part of this verifier.
pub fn reproduce_battery(
    bundle: &PlanEvidenceBundle,
    battery_id: &str,
    programs: &BTreeMap<String, BatteryProgram>,
) -> Result<BatteryReproduction, PlanEvidenceError> {
    let Some(battery) = bundle
        .known_answers
        .iter()
        .find(|battery| battery.battery_id == battery_id)
    else {
        return Err(PlanEvidenceError::Incomplete(format!(
            "battery {battery_id}"
        )));
    };
    let argv = &battery.argv;
    let outputs = match battery_id {
        "BD-021.01" => acct::rerun_gate_acct_01_v1(&acct::gate_acct_01_pinned_inputs(), argv),
        "BD-021.02" => cap::rerun_gate_cap_01_v1(&cap::gate_cap_01_pinned_inputs(), argv),
        "BD-021.03" => dep::rerun_gate_dep_01_v1(&dep::gate_dep_01_pinned_inputs(), argv),
        "BD-021.04" => blast::rerun_gate_blast_01_v1(&blast::gate_blast_01_pinned_inputs(), argv),
        "BD-021.05" => plant::rerun_gate_plant_01_v1(&plant::gate_plant_01_pinned_inputs(), argv),
        "BD-021.06" => tally::rerun_gate_tally_01_v1(&tally::gate_tally_01_pinned_inputs(), argv),
        "BD-021.09" => haul::rerun_gate_haul_01_v1(&haul::gate_haul_01_pinned_inputs(), argv),
        "BD-021.10" => disp::rerun_gate_disp_01_v1(&disp::gate_disp_01_pinned_inputs(), argv),
        "BD-021.11" => mkt::rerun_gate_mkt_02_v1(&mkt::gate_mkt_02_pinned_inputs(), argv),
        "BD-021.12" => logi::rerun_gate_logi_01_v1(&logi::gate_logi_01_pinned_inputs(), argv),
        "BD-021.13" => {
            logi_int::rerun_gate_logi_02_v1(&logi_int::gate_logi_02_pinned_inputs(), argv)
        }
        "BD-021.14" => twin::rerun_gate_twin_01_v1(&twin::gate_twin_01_pinned_inputs(), argv),
        "BD-016" | "BD-021.07" | "BD-021.08" | "BD-021.15" => {
            let Some(program) = programs.get(battery_id) else {
                return Err(PlanEvidenceError::BatteryRerunFailed {
                    battery_id: battery_id.into(),
                    detail: "this host has no case program for it".into(),
                });
            };
            execute_external_binary(
                &program.executable_path,
                &program.binary_digest,
                &[argv.as_slice(), &program.host_args].concat(),
                VERIFY_BUDGET,
                DEFAULT_RERUN_TIMEOUT,
            )
        }
        _ => {
            return Err(PlanEvidenceError::BatteryRerunFailed {
                battery_id: battery_id.into(),
                detail: "it is not an M0 battery".into(),
            });
        }
    }
    .map_err(|e| PlanEvidenceError::BatteryRerunFailed {
        battery_id: battery_id.into(),
        detail: format!("{e:?}"),
    })?;
    if outputs != battery.expected_outputs {
        let by_name = |list: &[OutputDigest]| -> BTreeMap<String, WireDigest> {
            list.iter()
                .map(|output| (output.name.clone(), output.digest.clone()))
                .collect()
        };
        let (actual, expected) = (by_name(&outputs), by_name(&battery.expected_outputs));
        let names: BTreeSet<&String> = actual.keys().chain(expected.keys()).collect();
        return Err(PlanEvidenceError::BatteryOutputMismatch {
            battery_id: battery_id.into(),
            differing: names
                .into_iter()
                .filter(|name| actual.get(*name) != expected.get(*name))
                .cloned()
                .collect(),
        });
    }
    let jcs = to_jcs_bytes(&outputs, VERIFY_BUDGET)
        .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?;
    Ok(BatteryReproduction {
        battery_id: battery_id.into(),
        gate_id: battery.gate_id.clone(),
        output_count: outputs.len(),
        outputs_digest: blake3_wire_digest(&jcs),
    })
}

/// Check that the bundle holds every M0 battery and every answer that §45.3's row names.
pub fn require_m0_answers(bundle: &PlanEvidenceBundle) -> Result<(), PlanEvidenceError> {
    let batteries: BTreeMap<&str, &KnownAnswerArtifactRef> = bundle
        .known_answers
        .iter()
        .map(|battery| (battery.battery_id.as_str(), battery))
        .collect();
    if batteries.len() != bundle.known_answers.len() {
        return Err(PlanEvidenceError::Incomplete(
            "one entry per battery".into(),
        ));
    }
    for (battery_id, gate) in M0_REPRODUCED_BATTERIES {
        if batteries.get(battery_id).map(|b| b.gate_id.as_str()) != Some(gate) {
            return Err(PlanEvidenceError::Incomplete(format!(
                "battery {battery_id} ({gate})"
            )));
        }
    }
    for (answer, battery_id, output) in REQUIRED_M0_ANSWERS {
        let held = batteries
            .get(battery_id)
            .is_some_and(|b| b.expected_outputs.iter().any(|o| o.name == output));
        if !held {
            return Err(PlanEvidenceError::Incomplete(format!(
                "{answer} (`{output}` of {battery_id})"
            )));
        }
    }
    Ok(())
}

/// The whole reproduction of §41.2: the host, every file, every build and pin, every premise and every battery.
pub fn reproduce_on_clean_host(
    bundle: &PlanEvidenceBundle,
    ctx: &CleanHostContext,
) -> Result<CleanHostReproduction, PlanEvidenceError> {
    ctx.host.require_clean()?;
    bundle.verify_bundle_integrity()?;
    for (section, empty) in [
        ("builds", bundle.builds.is_empty()),
        ("research scripts", bundle.research_scripts.is_empty()),
        ("registries", bundle.registries.is_empty()),
        ("sources", bundle.sources.is_empty()),
    ] {
        if empty {
            return Err(PlanEvidenceError::Incomplete(section.into()));
        }
    }
    for pin in &bundle.pins {
        pin.validate()?;
    }
    let files_verified = bundle.verify_files(&ctx.tree)?;
    for build in &bundle.builds {
        build.verify_tree(&ctx.tree)?;
    }
    let mut resolved_pins = BTreeMap::new();
    for pin in &bundle.pins {
        let source = resolve_pin(pin, ctx)?;
        if resolved_pins.insert(pin.pin_id.clone(), source).is_some() {
            return Err(PlanEvidenceError::InvalidPin {
                pin_id: pin.pin_id.clone(),
                detail: "it is there twice".into(),
            });
        }
    }
    for commit in [FA_PIN_FULL_COMMIT, FRANKENSIM_PIN_FULL_COMMIT] {
        if !resolved_pins
            .values()
            .any(|pin| pin.resolved_id() == commit)
        {
            return Err(PlanEvidenceError::UnresolvedPin(commit.into()));
        }
    }
    let sources_without_receipt = validate_premises_and_sources(&bundle.premises, &bundle.sources)?;
    require_m0_answers(bundle)?;
    let batteries = M0_REPRODUCED_BATTERIES
        .iter()
        .map(|(battery_id, _)| reproduce_battery(bundle, battery_id, &ctx.programs))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CleanHostReproduction {
        host_id: ctx.host.host_id.clone(),
        bundle_digest: bundle.bundle_digest.clone(),
        files_verified,
        resolved_pins,
        batteries,
        premises: bundle.premises.len(),
        sources_without_receipt,
    })
}
