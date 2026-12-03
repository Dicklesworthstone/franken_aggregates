//! `FMT-CORPUS-1` (`ValidationCorpusManifest`), `FMT-DIALECT-1`, `QuarantineReportWire`,
//! and `LineageRole`-typed wire DTOs crossing `ingest/` → `main` (`BD-019.03`, `ADR-DATA-04..06`,
//! `INV-DATA-4..6`, §38.4).
//!
//! Boundary: pure wire DTOs depending solely on `std`, `serde`, `serde_json`, and `blake3`.

use serde::{Deserialize, Serialize};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::{WireDigest, WireError, WireErrorKind};

/// Canonical format tag for `FMT-CORPUS-1`.
pub const FMT_CORPUS_1: &str = "FMT-CORPUS-1";
/// Canonical format tag for `FMT-DIALECT-1`.
pub const FMT_DIALECT_1: &str = "FMT-DIALECT-1";

/// Bounded decode/canonicalization budget for corpus and quarantine manifests (4 MiB).
pub const CORPUS_WIRE_BUDGET: DecodeBudget =
    DecodeBudget::new(4 * 1024 * 1024, 8 * 1024 * 1024, 32, 32_768);

/// Three-tier Minimum Validation Corpus classification (`ADR-DATA-06`, §38.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CorpusTier {
    #[serde(rename = "MVC-0")]
    Mvc0,
    #[serde(rename = "MVC-1")]
    Mvc1,
    #[serde(rename = "MVC-2")]
    Mvc2,
}

impl CorpusTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mvc0 => "MVC-0",
            Self::Mvc1 => "MVC-1",
            Self::Mvc2 => "MVC-2",
        }
    }

    pub fn parse_cli(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "mvc-0" | "mvc0" => Some(Self::Mvc0),
            "mvc-1" | "mvc1" => Some(Self::Mvc1),
            "mvc-2" | "mvc2" => Some(Self::Mvc2),
            _ => None,
        }
    }
}

/// Origin kind tracked at the synthetic partition boundary (`INV-DATA-6`, `FQUARRY-REF-259`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ArtifactOriginWire {
    RealPublicCapture,
    RealTenantExport,
    SyntheticFixture,
    RealEntityAnalog,
    OracleLaneTransferred,
}

impl ArtifactOriginWire {
    /// True iff this origin is forbidden from satisfying any real-data gate (`FQUARRY-REF-259`).
    pub const fn is_non_real_substitute(self) -> bool {
        matches!(
            self,
            Self::SyntheticFixture | Self::RealEntityAnalog | Self::OracleLaneTransferred
        )
    }
}

/// Typed measurement-lineage edge role (`ADR-DATA-04`, `ADJ-E1-21`, `KA-AGG-33`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LineageRoleWire {
    ExactArithmeticDependency,
    EstimatorInput,
    SharedMeasurementError,
    SharedSamplingUnit,
    CommonPhysicalDriver,
    MetadataOnly,
}

/// Directed measurement-lineage edge between scoped `(source_snapshot, field, vintage, support)` nodes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineageEdgeWire {
    pub target: String,
    pub role: LineageRoleWire,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness: Option<WireDigest>,
}

/// Witnessed residual decomposition contract `Y = X + Z` (`KA-AGG-33`, `ADJ-E1-21`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResidualWitnessWire {
    pub witness_id: String,
    pub observed_component_node: String,
    pub independent_residual_node: String,
    pub total_node: String,
    pub subtraction_witness_digest: WireDigest,
    pub residual_independence_digest: WireDigest,
}

/// Measurement lineage declaration for a single series field/vintage node (`§38.4`, `INV-DATA-5`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementLineageWire {
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measurement_group: Option<String>,
    #[serde(default)]
    pub edges: Vec<LineageEdgeWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual_witness: Option<ResidualWitnessWire>,
    /// `false` means ancestry is unproved; typing never implies independence (`INV-DATA-5`).
    pub ancestry_complete: bool,
}

/// Quarantine row-conservation and privacy report (`ADR-DATA-05`, `INV-DATA-4`, §38.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineReportWire {
    pub source_id: String,
    pub dialect_id: String,
    pub rows_in: u64,
    pub rows_accepted: u64,
    pub rows_quarantined: u64,
    pub rows_excluded: u64,
    /// MUST be 0; `rows_in == rows_accepted + rows_quarantined + rows_excluded` (`FQUARRY-REF-261`).
    pub rows_dropped: u64,
    /// Structural workbook/tabular subtotal rows tagged without substring `"total"` matching.
    pub structural_subtotals_tagged: u64,
    /// Multi-permit duplicate candidates preserved unadjudicated (e.g. PA Gettysburg Quarry).
    pub duplicate_candidates_flagged: u64,
    /// Residual PII tokens (`>=3` chars) detected after column drop; `> 0` => `FQUARRY-REF-265`.
    pub pii_tokens_detected: u64,
    /// Canonical lowercase 64-hex SHA-256 of the quarantine report payload.
    pub quarantine_sha256: WireDigest,
}

impl QuarantineReportWire {
    /// True iff exact row conservation holds with zero dropped rows (`INV-DATA-4`).
    pub const fn conserves_rows(&self) -> bool {
        self.rows_dropped == 0
            && self.rows_in
                == self
                    .rows_accepted
                    .saturating_add(self.rows_quarantined)
                    .saturating_add(self.rows_excluded)
    }
}

/// One adopted, verified source entry inside an `FMT-CORPUS-1` manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledSourceRef {
    pub source_id: String,
    pub dialect_id: String,
    pub vintage_tag: String,
    pub licence_tier: String,
    pub origin: ArtifactOriginWire,
    pub content_sha256: WireDigest,
    pub terms_sha256: WireDigest,
    pub quarantine_sha256: WireDigest,
    pub unit_native: String,
    #[serde(default)]
    pub suppressed_cells_count: u64,
    #[serde(default)]
    pub zero_coerced_suppressions: u64,
    #[serde(default)]
    pub week1_roster_member: bool,
}

/// `FMT-CORPUS-1` compiled validation corpus manifest crossing `ingest/` → `main` (`§38.4`).
///
/// Notice `synthetic: bool` carries NO `#[serde(default)]`: it is unremovable on the wire,
/// so any manifest omitting `synthetic` fails strict decoding (`FQUARRY-REF-491`, exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationCorpusManifest {
    pub schema_version: String,
    pub corpus_id: String,
    pub tier: CorpusTier,
    /// Unremovable synthetic flag (`false` required by every real-data gate, `FQUARRY-REF-259`).
    pub synthetic: bool,
    pub sources: Vec<CompiledSourceRef>,
    pub licence_manifest_sha256: WireDigest,
    pub grants_digest: WireDigest,
    pub notice_bundle_sha256: WireDigest,
    pub predicate_set_digest: WireDigest,
    pub calibration_nodes: Vec<String>,
    pub holdout_nodes: Vec<String>,
    #[serde(default)]
    pub lineage_graph: Vec<MeasurementLineageWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage_proof: Option<WireDigest>,
    #[serde(default)]
    pub compiled_geo_digests: Vec<WireDigest>,
    pub manifest_sha256: WireDigest,
}

#[derive(Serialize)]
struct ManifestBodyForHash<'a> {
    schema_version: &'a str,
    corpus_id: &'a str,
    tier: CorpusTier,
    synthetic: bool,
    sources: &'a [CompiledSourceRef],
    licence_manifest_sha256: &'a WireDigest,
    grants_digest: &'a WireDigest,
    notice_bundle_sha256: &'a WireDigest,
    predicate_set_digest: &'a WireDigest,
    calibration_nodes: &'a [String],
    holdout_nodes: &'a [String],
    lineage_graph: &'a [MeasurementLineageWire],
    #[serde(skip_serializing_if = "Option::is_none")]
    lineage_proof: Option<&'a WireDigest>,
    compiled_geo_digests: &'a [WireDigest],
}

impl ValidationCorpusManifest {
    /// Compute the deterministic BLAKE3-256 canonical manifest digest over all content fields.
    pub fn compute_manifest_digest(&self) -> Result<WireDigest, WireError> {
        let body = ManifestBodyForHash {
            schema_version: &self.schema_version,
            corpus_id: &self.corpus_id,
            tier: self.tier,
            synthetic: self.synthetic,
            sources: &self.sources,
            licence_manifest_sha256: &self.licence_manifest_sha256,
            grants_digest: &self.grants_digest,
            notice_bundle_sha256: &self.notice_bundle_sha256,
            predicate_set_digest: &self.predicate_set_digest,
            calibration_nodes: &self.calibration_nodes,
            holdout_nodes: &self.holdout_nodes,
            lineage_graph: &self.lineage_graph,
            lineage_proof: self.lineage_proof.as_ref(),
            compiled_geo_digests: &self.compiled_geo_digests,
        };
        let bytes = to_jcs_bytes(&body, CORPUS_WIRE_BUDGET)?;
        let mut h = blake3::Hasher::new();
        h.update(b"fquarry.fmt_corpus_1.manifest.v1\0");
        h.update(&bytes);
        WireDigest::parse_hex(h.finalize().to_hex().as_str())
    }

    /// Verify schema tag, non-empty `corpus_id`, and exact `manifest_sha256` match.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema_version != FMT_CORPUS_1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "expected corpus manifest schema_version `{FMT_CORPUS_1}`, found `{}`",
                    self.schema_version
                ),
            ));
        }
        if self.corpus_id.trim().is_empty()
            || self
                .corpus_id
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "corpus_id must be non-empty without whitespace or control characters",
            ));
        }
        let expected = self.compute_manifest_digest()?;
        if expected != self.manifest_sha256 {
            return Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                format!(
                    "FMT-CORPUS-1 manifest_sha256 mismatch: expected {}, recorded {}",
                    expected.as_str(),
                    self.manifest_sha256.as_str()
                ),
            ));
        }
        Ok(())
    }

    pub fn to_canonical_jcs_bytes(&self) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, CORPUS_WIRE_BUDGET)
    }
}

/// Strictly decode and verify an `FMT-CORPUS-1` `ValidationCorpusManifest`.
pub fn decode_corpus_manifest_strict(raw: &[u8]) -> Result<ValidationCorpusManifest, WireError> {
    let (manifest, _): (ValidationCorpusManifest, Vec<u8>) =
        from_strict_json(raw, CORPUS_WIRE_BUDGET)?;
    manifest.validate()?;
    Ok(manifest)
}
