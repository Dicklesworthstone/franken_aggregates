//! `FMT-GEO-1` leaf wire DTOs (`BD-008`, plan §10.4) and std-only independent reader/validator +
//! `SupportMapping` (`BD-052`, `GATE-GEO-04`, `INV-GEO-1..3`, `ADR-GEO-01..03`).
//!
//! Strictly std + `serde` + `blake3` only — ZERO PROJ, GDAL, PDAL, or GIS dependencies (`INV-GEO-2`).
//! Every refusal record emitted at M0 names `fquarry robot-docs refusal <code>` in `next_actions`
//! (`§10.6 DESIGN (remedy milestones)`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::exact::{ExactI128, ExactU128, PosixNanos};
use crate::exchange::{BodyEncoding, ExchangeManifest};
use crate::{WireDigest, WireError, WireErrorKind};

/// Canonical schema identifier for `FMT-GEO-1` (`CompiledGeoArtifact`).
pub const GEO_ARTIFACT_SCHEMA_V1: &str = "fquarry.geo.v1";

/// Refusal codes defined by §10.6 (`FQUARRY-REF-130`, `-206`, `-207`).
pub const FQUARRY_REF_130: &str = "FQUARRY-REF-130"; // exit 3: unsuitable CRS, datum, transform or geometry
pub const FQUARRY_REF_206: &str = "FQUARRY-REF-206"; // exit 4: gate, extent or route proof incomplete
pub const FQUARRY_REF_207: &str = "FQUARRY-REF-207"; // exit 8: compiled bytes or producer claim fails validation

/// Admitted horizontal CRS codes for U.S. aggregates compiled geography (`INV-GEO-2`).
pub const ADMITTED_HORIZONTAL_CRS: &[&str] = &[
    "EPSG:4269",  // NAD83 geographic
    "EPSG:6318",  // NAD83(2011) geographic
    "EPSG:2276",  // NAD83 / Texas North Central (ftUS) — DFW metro
    "EPSG:6584",  // NAD83(2011) / Texas North Central (ftUS)
    "EPSG:5070",  // NAD83 / Conus Albers
];

/// Admitted vertical datums for U.S. aggregates compiled geography (`INV-GEO-2`).
pub const ADMITTED_VERTICAL_DATUMS: &[&str] = &[
    "NAVD88",
    "EPSG:5703", // NAVD88 height
    "EPSG:6360", // NAVD88 height (ftUS)
];

/// Half-open validity interval `[start_ns, end_ns)` on the wire (`§10.4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HalfOpenIntervalWire {
    pub start_ns: PosixNanos,
    pub end_ns: PosixNanos,
}

impl HalfOpenIntervalWire {
    pub fn is_valid(&self) -> bool {
        self.start_ns.as_nanos() < self.end_ns.as_nanos()
    }

    pub fn contains(&self, cut_ns: PosixNanos) -> bool {
        self.is_valid()
            && cut_ns.as_nanos() >= self.start_ns.as_nanos()
            && cut_ns.as_nanos() < self.end_ns.as_nanos()
    }
}

/// Protected external producer provenance (`ADR-GEO-02`, `§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoProducerRef {
    pub producer_id: String,
    pub software_version: String,
    pub tool_digest: WireDigest,
    pub transform_options: String,
    pub region_of_applicability: String,
    pub raw_source_lineage: Vec<WireDigest>,
    pub acquired_at_ns: PosixNanos,
    pub synthetic: bool,
}

/// Horizontal CRS reference (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrsRef {
    pub code: String,
    pub datum: String,
}

/// Vertical datum reference (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerticalDatumRef {
    pub code: String,
    pub realization: String,
}

/// Declared numeric error budget reference (`§10.4`, `OPEN-GEO-1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoErrorBudgetRef {
    pub horizontal_tol_mm: ExactU128,
    pub vertical_tol_mm: ExactU128,
    pub basis: String,
}

/// Topological node in a compiled geography (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoNode {
    pub id: String,
    pub role: String,
    pub label: String,
}

/// Survey volume enclosure (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VolumeEnclosure {
    pub id: String,
    pub footprint_id: String,
    pub acquired: HalfOpenIntervalWire,
    pub volume_cubic_meters_milli: ExactU128,
}

/// Bounded metric quantities carried on a `DirectedLane` (`ADR-GEO-02`, `§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneQuantityRefs {
    /// Exact integer length in meters (no floating-point coordinates in main).
    pub distance_m: ExactU128,
    /// Exact integer vertical rise/fall in millimeters.
    pub elevation_delta_mm: ExactI128,
}

/// Exact operand scope bound to a `ScopedLaneCertificate` (`INV-GEO-3`, `§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneCertificateScopeRef {
    pub predicate_kind: String, // "physical" | "legal" | "eligible" | "operable"
    pub route_id: String,
    pub direction_from: String,
    pub direction_to: String,
    pub vehicle_class: String,
    pub product_use: String,
    pub service_predicate: String,
}

/// Verbatim §10.4 `CertificateState` variants.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum CertificateState {
    VerifiedTrue {
        witness: String,
        valid: HalfOpenIntervalWire,
    },
    VerifiedFalse {
        witness: String,
        rule: String,
        valid: HalfOpenIntervalWire,
        reason: String,
    },
    UnknownUnchecked {
        missing: Vec<String>,
    },
    Expired {
        expired_at: PosixNanos,
        prior_witness: String,
    },
    NotApplicable {
        witness: String,
        rule: String,
        valid: HalfOpenIntervalWire,
    },
}

impl CertificateState {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::VerifiedTrue { .. } => "VerifiedTrue",
            Self::VerifiedFalse { .. } => "VerifiedFalse",
            Self::UnknownUnchecked { .. } => "UnknownUnchecked",
            Self::Expired { .. } => "Expired",
            Self::NotApplicable { .. } => "NotApplicable",
        }
    }
}

/// Certificate bound to its exact operand scope (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopedLaneCertificate {
    pub scope: LaneCertificateScopeRef,
    pub state: CertificateState,
}

/// Directed topological lane carrying physical, legal, eligible, and operable certificates (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectedLane {
    pub id: String,
    pub from: String,
    pub to: String,
    pub metrics: LaneQuantityRefs,
    pub physical: ScopedLaneCertificate,
    pub legal: Vec<ScopedLaneCertificate>,
    pub eligible: Vec<ScopedLaneCertificate>,
    pub operable: Vec<ScopedLaneCertificate>,
}

/// Complete `FMT-GEO-1` compiled geography artifact (`§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledGeoArtifact {
    pub schema: String,
    pub manifest: WireDigest,
    pub support_map: String,
    pub producer: GeoProducerRef,
    pub crs_horizontal: CrsRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crs_vertical: Option<VerticalDatumRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geoid_grid: Option<WireDigest>,
    pub transform_digest: WireDigest,
    pub valid: HalfOpenIntervalWire,
    pub error_budget: GeoErrorBudgetRef,
    pub nodes: Vec<GeoNode>,
    pub lanes: Vec<DirectedLane>,
    #[serde(default)]
    pub surveys: Vec<VolumeEnclosure>,
}

impl CompiledGeoArtifact {
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        if self.schema != GEO_ARTIFACT_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!("unsupported FMT-GEO-1 schema `{}`", self.schema),
            ));
        }
        to_jcs_bytes(self, budget)
    }

    pub fn decode_strict(raw: &[u8], budget: DecodeBudget) -> Result<Self, WireError> {
        let (art, canonical): (Self, Vec<u8>) = from_strict_json(raw, budget)?;
        if canonical != raw {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "CompiledGeoArtifact is not canonical RFC 8785 JCS",
            ));
        }
        if art.schema != GEO_ARTIFACT_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!("unsupported FMT-GEO-1 schema `{}`", art.schema),
            ));
        }
        Ok(art)
    }
}

/// One mapping row binding a domain support identity to a compiled geography node (`BD-052`, `§10.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportMappingEntry {
    pub support_id: String,
    pub role: String,
    pub geo_node_id: String,
    pub geo_artifact_id: String,
}

/// `SupportMapping` owned by `BD-052` (`§10.4`, `INV-GEO-1`: purpose, version, coverage, disjointness).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportMapping {
    pub mapping_id: String,
    pub purpose: String,
    pub version: String,
    pub entries: Vec<SupportMappingEntry>,
    pub require_disjoint_supports: bool,
}

impl SupportMapping {
    /// Enforce `INV-GEO-1`: non-empty purpose/version, non-empty coverage, no duplicate support IDs
    /// when disjointness is required, and every mapped `geo_node_id` exists in `artifact.nodes`.
    pub fn validate_against_artifact(&self, artifact: &CompiledGeoArtifact) -> Result<(), GeoRefusal> {
        if self.mapping_id.trim().is_empty()
            || self.purpose.trim().is_empty()
            || self.version.trim().is_empty()
        {
            return Err(GeoRefusal::ref_207(
                "SupportMapping requires non-empty mapping_id, purpose, and version (INV-GEO-1)",
            ));
        }
        if self.entries.is_empty() {
            return Err(GeoRefusal::ref_207(
                "SupportMapping coverage cannot be empty (INV-GEO-1)",
            ));
        }
        let node_ids: BTreeSet<&str> = artifact.nodes.iter().map(|n| n.id.as_str()).collect();
        let mut seen_supports = BTreeSet::new();
        for entry in &self.entries {
            if entry.support_id.trim().is_empty()
                || entry.role.trim().is_empty()
                || entry.geo_artifact_id.trim().is_empty()
            {
                return Err(GeoRefusal::ref_207(
                    "SupportMappingEntry contains empty support_id, role, or geo_artifact_id",
                ));
            }
            if self.require_disjoint_supports && !seen_supports.insert(entry.support_id.as_str()) {
                return Err(GeoRefusal::ref_207(format!(
                    "SupportMapping violates disjointness on duplicate support_id `{}` (INV-GEO-1)",
                    entry.support_id
                )));
            }
            if !node_ids.contains(entry.geo_node_id.as_str()) {
                return Err(GeoRefusal::ref_207(format!(
                    "SupportMapping references missing geo node `{}`",
                    entry.geo_node_id
                )));
            }
        }
        Ok(())
    }
}

/// Typed `FMT-GEO-1` refusal with M0 `next_actions` remedy (`§10.6 DESIGN (remedy milestones)`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoRefusal {
    pub refusal_code: String,
    pub exit_code: u8,
    pub detail: String,
    pub next_actions: Vec<String>,
}

impl GeoRefusal {
    pub fn ref_130(detail: impl Into<String>) -> Self {
        Self {
            refusal_code: FQUARRY_REF_130.to_owned(),
            exit_code: 3,
            detail: detail.into(),
            next_actions: vec![format!("fquarry robot-docs refusal {FQUARRY_REF_130}")],
        }
    }

    pub fn ref_206(detail: impl Into<String>) -> Self {
        Self {
            refusal_code: FQUARRY_REF_206.to_owned(),
            exit_code: 4,
            detail: detail.into(),
            next_actions: vec![format!("fquarry robot-docs refusal {FQUARRY_REF_206}")],
        }
    }

    pub fn ref_207(detail: impl Into<String>) -> Self {
        Self {
            refusal_code: FQUARRY_REF_207.to_owned(),
            exit_code: 8,
            detail: detail.into(),
            next_actions: vec![format!("fquarry robot-docs refusal {FQUARRY_REF_207}")],
        }
    }
}

impl fmt::Display for GeoRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.refusal_code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for GeoRefusal {}

/// Logged four-category certificate states per lane (`BD-052` AC #2 & #6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneCertificateLog {
    pub lane_id: String,
    pub from: String,
    pub to: String,
    pub distance_m: ExactU128,
    pub physical: String,
    pub legal: Vec<String>,
    pub eligible: Vec<String>,
    pub operable: Vec<String>,
    pub firm_supply_admitted: bool,
}

/// Output of the independent reader's `geo_show` operation (`§10.6`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoShowReport {
    pub artifact_digest: WireDigest,
    pub purpose: String,
    pub producer_id: String,
    pub software_version: String,
    pub tool_digest: WireDigest,
    pub crs_horizontal: CrsRef,
    pub crs_vertical: Option<VerticalDatumRef>,
    pub error_budget: GeoErrorBudgetRef,
    pub support_map: String,
    pub cut_ns: PosixNanos,
    pub lane_states: Vec<LaneCertificateLog>,
}

/// Output of the independent reader's `geo_explain` operation (`§10.6`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoExplainReport {
    pub artifact_digest: WireDigest,
    pub qualified_lanes: Vec<String>,
    pub excluded_lanes: Vec<(String, String)>,
    pub lane_states: Vec<LaneCertificateLog>,
    pub gaps: Vec<String>,
}

/// Output of the independent reader's `geo_verify` operation (`§10.6`, `BD-052`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeoVerifyReport {
    pub artifact_digest: WireDigest,
    pub qualified_lanes: Vec<String>,
    pub lane_states: Vec<LaneCertificateLog>,
    pub refusal: Option<GeoRefusal>,
}

/// Compute BLAKE3-256 `WireDigest` of arbitrary raw bytes.
pub fn blake3_bytes(bytes: &[u8]) -> WireDigest {
    let hash = blake3::hash(bytes);
    WireDigest::parse_hex(hash.to_hex().as_str()).expect("blake3 hex is always 64 lowercase hex")
}

/// Validate one certificate witness structure (`NotApplicable` is validated identically to positive/negative witnesses).
fn validate_certificate_structure(
    cert: &ScopedLaneCertificate,
    lane: &DirectedLane,
    expected_kind: &str,
) -> Result<(), GeoRefusal> {
    if cert.scope.predicate_kind != expected_kind {
        return Err(GeoRefusal::ref_207(format!(
            "lane `{}` certificate scope predicate_kind `{}` != expected `{expected_kind}`",
            lane.id, cert.scope.predicate_kind
        )));
    }
    if cert.scope.route_id != lane.id {
        return Err(GeoRefusal::ref_207(format!(
            "lane `{}` certificate scope route_id `{}` != lane.id `{}`",
            lane.id, cert.scope.route_id, lane.id
        )));
    }
    if cert.scope.direction_from != lane.from || cert.scope.direction_to != lane.to {
        return Err(GeoRefusal::ref_207(format!(
            "lane `{}` certificate direction ({} -> {}) conflicts with lane direction ({} -> {})",
            lane.id, cert.scope.direction_from, cert.scope.direction_to, lane.from, lane.to
        )));
    }
    if cert.scope.vehicle_class.trim().is_empty()
        || cert.scope.product_use.trim().is_empty()
        || cert.scope.service_predicate.trim().is_empty()
    {
        return Err(GeoRefusal::ref_207(format!(
            "lane `{}` certificate scope carries empty operand field",
            lane.id
        )));
    }
    match &cert.state {
        CertificateState::VerifiedTrue { witness, valid } => {
            if witness.trim().is_empty() || !valid.is_valid() {
                return Err(GeoRefusal::ref_207(format!(
                    "lane `{}` VerifiedTrue witness empty or invalid half-open interval",
                    lane.id
                )));
            }
        }
        CertificateState::VerifiedFalse {
            witness,
            rule,
            valid,
            reason,
        } => {
            if witness.trim().is_empty()
                || rule.trim().is_empty()
                || reason.trim().is_empty()
                || !valid.is_valid()
            {
                return Err(GeoRefusal::ref_207(format!(
                    "lane `{}` VerifiedFalse missing witness/rule/reason or invalid interval",
                    lane.id
                )));
            }
        }
        CertificateState::NotApplicable {
            witness,
            rule,
            valid,
        } => {
            // `NotApplicable` MUST be validated like any other witness (§10.4)!
            if witness.trim().is_empty() || rule.trim().is_empty() || !valid.is_valid() {
                return Err(GeoRefusal::ref_207(format!(
                    "lane `{}` NotApplicable witness missing witness/rule or invalid interval",
                    lane.id
                )));
            }
        }
        CertificateState::UnknownUnchecked { missing } => {
            if missing.is_empty() || missing.iter().any(|m| m.trim().is_empty()) {
                return Err(GeoRefusal::ref_207(format!(
                    "lane `{}` UnknownUnchecked must name at least one missing evidence need",
                    lane.id
                )));
            }
        }
        CertificateState::Expired { prior_witness, .. } => {
            if prior_witness.trim().is_empty() {
                return Err(GeoRefusal::ref_207(format!(
                    "lane `{}` Expired state missing prior_witness",
                    lane.id
                )));
            }
        }
    }
    Ok(())
}

/// Query context supplied to `geo_show`, `geo_explain`, and `geo_verify` (`BD-052`).
#[derive(Clone, Copy, Debug)]
pub struct GeoQueryContext<'a> {
    pub expected_purpose: &'a str,
    pub expected_from: &'a str,
    pub expected_to: &'a str,
    pub cut_ns: PosixNanos,
    pub budget: DecodeBudget,
}

/// Validate structural integrity, CRS/datum (`REF-130`), manifest digest/purpose/direction binding
/// (`REF-207`), and conflicting active certificate rejection (`REF-207`).
pub fn validate_geo_envelope_and_structure(
    manifest: &ExchangeManifest,
    raw_body: &[u8],
    ctx: &GeoQueryContext<'_>,
) -> Result<CompiledGeoArtifact, GeoRefusal> {
    let GeoQueryContext {
        expected_purpose,
        expected_from,
        expected_to,
        cut_ns,
        budget,
    } = *ctx;
    manifest
        .validate()
        .map_err(|e| GeoRefusal::ref_207(format!("invalid ExchangeManifest: {e}")))?;

    if manifest.body_encoding != BodyEncoding::CanonicalJson {
        return Err(GeoRefusal::ref_207(
            "FMT-GEO-1 requires CanonicalJson body_encoding",
        ));
    }
    if manifest.bytes.value() != raw_body.len() as u128 {
        return Err(GeoRefusal::ref_207(format!(
            "manifest bytes ({}) != actual body length ({})",
            manifest.bytes.value(),
            raw_body.len()
        )));
    }
    let body_digest = blake3_bytes(raw_body);
    if body_digest != manifest.body {
        return Err(GeoRefusal::ref_207(format!(
            "body digest ({body_digest}) != manifest.body ({})",
            manifest.body
        )));
    }

    let artifact = CompiledGeoArtifact::decode_strict(raw_body, budget)
        .map_err(|e| GeoRefusal::ref_207(format!("strict FMT-GEO-1 decode failed: {e}")))?;

    // N3: Wrong-purpose artifact fails binding under FQUARRY-REF-207 DESPITE a valid digest!
    if manifest.purpose != expected_purpose {
        return Err(GeoRefusal::ref_207(format!(
            "manifest purpose `{}` != expected purpose `{expected_purpose}` (valid digest does not widen purpose)",
            manifest.purpose
        )));
    }

    // Validate protected external producer provenance (ADR-GEO-02).
    if artifact.producer.producer_id.trim().is_empty()
        || artifact.producer.software_version.trim().is_empty()
        || artifact.producer.transform_options.trim().is_empty()
        || artifact.producer.region_of_applicability.trim().is_empty()
        || artifact.producer.raw_source_lineage.is_empty()
    {
        return Err(GeoRefusal::ref_207(
            "CompiledGeoArtifact producer provenance is incomplete (ADR-GEO-02)",
        ));
    }

    // N1: CRS, vertical datum, and transform validation -> FQUARRY-REF-130 (exit 3)!
    if !ADMITTED_HORIZONTAL_CRS.contains(&artifact.crs_horizontal.code.as_str()) {
        return Err(GeoRefusal::ref_130(format!(
            "unsuitable horizontal CRS `{}` (admitted: {:?})",
            artifact.crs_horizontal.code, ADMITTED_HORIZONTAL_CRS
        )));
    }
    if !artifact.crs_horizontal.datum.starts_with("NAD83") {
        return Err(GeoRefusal::ref_130(format!(
            "unsuitable horizontal datum `{}` for admitted NAD83 CRS `{}`",
            artifact.crs_horizontal.datum, artifact.crs_horizontal.code
        )));
    }
    if let Some(ref vert) = artifact.crs_vertical {
        if !ADMITTED_VERTICAL_DATUMS.contains(&vert.code.as_str()) {
            return Err(GeoRefusal::ref_130(format!(
                "unsuitable vertical datum `{}` (admitted: {:?})",
                vert.code, ADMITTED_VERTICAL_DATUMS
            )));
        }
        if artifact.geoid_grid.is_none() {
            return Err(GeoRefusal::ref_130(
                "vertical datum declared without required pinned geoid_grid digest",
            ));
        }
    }
    if artifact.transform_digest.as_str().bytes().all(|b| b == b'0') {
        return Err(GeoRefusal::ref_130(
            "all-zero placeholder transform_digest is unsuitable",
        ));
    }
    if !artifact.valid.is_valid() {
        return Err(GeoRefusal::ref_130(
            "CompiledGeoArtifact.valid is not a valid half-open interval",
        ));
    }

    // Topology integrity & conflicting active certificate check.
    let node_ids: BTreeSet<&str> = artifact.nodes.iter().map(|n| n.id.as_str()).collect();
    if node_ids.len() != artifact.nodes.len() || artifact.nodes.is_empty() {
        return Err(GeoRefusal::ref_207(
            "CompiledGeoArtifact nodes must be non-empty and unique",
        ));
    }

    let mut has_expected_forward = false;
    let mut has_only_reversed = false;
    let mut seen_lane_ids = BTreeSet::new();

    for lane in &artifact.lanes {
        if lane.id.trim().is_empty() || !seen_lane_ids.insert(lane.id.as_str()) {
            return Err(GeoRefusal::ref_207(format!(
                "CompiledGeoArtifact contains empty or duplicate lane id `{}`",
                lane.id
            )));
        }
        if !node_ids.contains(lane.from.as_str()) || !node_ids.contains(lane.to.as_str()) {
            return Err(GeoRefusal::ref_207(format!(
                "lane `{}` references undeclared node ({} -> {})",
                lane.id, lane.from, lane.to
            )));
        }
        if lane.from == expected_from && lane.to == expected_to {
            has_expected_forward = true;
        } else if lane.from == expected_to && lane.to == expected_from {
            has_only_reversed = true;
        }

        validate_certificate_structure(&lane.physical, lane, "physical")?;
        for (kind, list) in [
            ("legal", &lane.legal),
            ("eligible", &lane.eligible),
            ("operable", &lane.operable),
        ] {
            // Reject two conflicting active certificates for the same scope at `cut_ns`!
            let mut active_by_scope: BTreeMap<&LaneCertificateScopeRef, &CertificateState> =
                BTreeMap::new();
            for cert in list {
                validate_certificate_structure(cert, lane, kind)?;
                let is_active_at_cut = match &cert.state {
                    CertificateState::VerifiedTrue { valid, .. }
                    | CertificateState::VerifiedFalse { valid, .. }
                    | CertificateState::NotApplicable { valid, .. } => valid.contains(cut_ns),
                    CertificateState::UnknownUnchecked { .. }
                    | CertificateState::Expired { .. } => false,
                };
                if is_active_at_cut
                    && let Some(prev) = active_by_scope.insert(&cert.scope, &cert.state)
                    && prev != &cert.state
                {
                    return Err(GeoRefusal::ref_207(format!(
                        "lane `{}` has conflicting active `{kind}` certificates for identical scope `{}`",
                        lane.id, cert.scope.service_predicate
                    )));
                }
            }
        }
    }

    // N2: Reversed direction fails binding under FQUARRY-REF-207 DESPITE a valid digest!
    if !has_expected_forward && has_only_reversed {
        return Err(GeoRefusal::ref_207(format!(
            "reversed lane direction ({expected_to} -> {expected_from} instead of {expected_from} -> {expected_to}); binding fails despite valid digest"
        )));
    }

    Ok(artifact)
}

/// Evaluate `INV-GEO-3` on a single `DirectedLane` at `cut_ns` for a requested set of
/// `(scope, is_applicable)` predicate requirements:
/// - Applicable predicate MUST have a scope-matched `VerifiedTrue` valid at `cut_ns`.
/// - Inapplicable predicate MUST have a scope-matched `NotApplicable` valid at `cut_ns` (with valid witness & rule).
/// - An absent scope yields `UnknownUnchecked` -> `FQUARRY-REF-206` (exit 4).
/// - Expired / stale / not-yet-valid / `VerifiedFalse` -> `FQUARRY-REF-206` (exit 4).
pub fn evaluate_lane_firm_supply(
    lane: &DirectedLane,
    required_predicates: &[(LaneCertificateScopeRef, bool)],
    cut_ns: PosixNanos,
) -> Result<(), GeoRefusal> {
    // Physical predicate must be valid VerifiedTrue at cut_ns.
    match &lane.physical.state {
        CertificateState::VerifiedTrue { valid, .. } if valid.contains(cut_ns) => {}
        CertificateState::VerifiedTrue { valid, .. } => {
            return Err(GeoRefusal::ref_206(format!(
                "lane `{}` physical certificate outside cut validity [{}, {})",
                lane.id,
                valid.start_ns.as_nanos(),
                valid.end_ns.as_nanos()
            )));
        }
        other => {
            return Err(GeoRefusal::ref_206(format!(
                "lane `{}` physical state `{}` leaves firm supply unproved",
                lane.id,
                other.label()
            )));
        }
    }

    for (req_scope, is_applicable) in required_predicates {
        let bucket: &[ScopedLaneCertificate] = match req_scope.predicate_kind.as_str() {
            "legal" => &lane.legal,
            "eligible" => &lane.eligible,
            "operable" => &lane.operable,
            "physical" => std::slice::from_ref(&lane.physical),
            other => {
                return Err(GeoRefusal::ref_207(format!(
                    "unknown predicate_kind `{other}` in requested scope"
                )));
            }
        };

        let matching: Vec<&ScopedLaneCertificate> =
            bucket.iter().filter(|c| &c.scope == req_scope).collect();
        if matching.is_empty() {
            // Absent scope yields UnknownUnchecked and withholds firm supply under REF-206 (exit 4).
            return Err(GeoRefusal::ref_206(format!(
                "lane `{}` absent certificate for scope `{}:{}` (UnknownUnchecked)",
                lane.id, req_scope.predicate_kind, req_scope.service_predicate
            )));
        }

        // Check active certificate validity at cut_ns (also catches stale / not-yet-valid).
        let mut active: Vec<&ScopedLaneCertificate> = Vec::new();
        let mut stale_or_expired_reason: Option<String> = None;
        for cert in &matching {
            match &cert.state {
                CertificateState::VerifiedTrue { valid, .. }
                | CertificateState::VerifiedFalse { valid, .. }
                | CertificateState::NotApplicable { valid, .. } => {
                    if valid.contains(cut_ns) {
                        active.push(cert);
                    } else {
                        stale_or_expired_reason = Some(format!(
                            "lane `{}` certificate `{}:{}` not valid at cut {} (valid [{}, {}))",
                            lane.id,
                            req_scope.predicate_kind,
                            req_scope.service_predicate,
                            cut_ns.as_nanos(),
                            valid.start_ns.as_nanos(),
                            valid.end_ns.as_nanos()
                        ));
                    }
                }
                CertificateState::Expired { expired_at, .. } => {
                    stale_or_expired_reason = Some(format!(
                        "lane `{}` certificate `{}:{}` expired at {}",
                        lane.id,
                        req_scope.predicate_kind,
                        req_scope.service_predicate,
                        expired_at.as_nanos()
                    ));
                }
                CertificateState::UnknownUnchecked { missing } => {
                    stale_or_expired_reason = Some(format!(
                        "lane `{}` certificate `{}:{}` UnknownUnchecked (missing {:?})",
                        lane.id, req_scope.predicate_kind, req_scope.service_predicate, missing
                    ));
                }
            }
        }

        if active.is_empty() {
            return Err(GeoRefusal::ref_206(stale_or_expired_reason.unwrap_or_else(
                || {
                    format!(
                        "lane `{}` has no active certificate for `{}:{}` at cut",
                        lane.id, req_scope.predicate_kind, req_scope.service_predicate
                    )
                },
            )));
        }

        // Check conflicting active certificates for the same scope.
        let first_state = &active[0].state;
        if active.iter().any(|c| &c.state != first_state) {
            return Err(GeoRefusal::ref_207(format!(
                "lane `{}` conflicting active certificates for `{}:{}`",
                lane.id, req_scope.predicate_kind, req_scope.service_predicate
            )));
        }

        if *is_applicable {
            if !matches!(first_state, CertificateState::VerifiedTrue { .. }) {
                return Err(GeoRefusal::ref_206(format!(
                    "lane `{}` applicable predicate `{}:{}` has state `{}` (requires VerifiedTrue)",
                    lane.id,
                    req_scope.predicate_kind,
                    req_scope.service_predicate,
                    first_state.label()
                )));
            }
        } else if !matches!(first_state, CertificateState::NotApplicable { .. }) {
            return Err(GeoRefusal::ref_206(format!(
                "lane `{}` inapplicable predicate `{}:{}` has state `{}` (requires validated NotApplicable)",
                lane.id,
                req_scope.predicate_kind,
                req_scope.service_predicate,
                first_state.label()
            )));
        }
    }

    Ok(())
}

fn summarize_lane_states(
    artifact: &CompiledGeoArtifact,
    required_predicates_for_lane: impl Fn(&DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)>,
    cut_ns: PosixNanos,
) -> Vec<LaneCertificateLog> {
    artifact
        .lanes
        .iter()
        .map(|lane| {
            let reqs = required_predicates_for_lane(lane);
            let admitted = evaluate_lane_firm_supply(lane, &reqs, cut_ns).is_ok();
            LaneCertificateLog {
                lane_id: lane.id.clone(),
                from: lane.from.clone(),
                to: lane.to.clone(),
                distance_m: lane.metrics.distance_m,
                physical: lane.physical.state.label().to_owned(),
                legal: lane
                    .legal
                    .iter()
                    .map(|c| c.state.label().to_owned())
                    .collect(),
                eligible: lane
                    .eligible
                    .iter()
                    .map(|c| c.state.label().to_owned())
                    .collect(),
                operable: lane
                    .operable
                    .iter()
                    .map(|c| c.state.label().to_owned())
                    .collect(),
                firm_supply_admitted: admitted,
            }
        })
        .collect()
}

/// Independent reader `show` library operation (`§10.6`, `BD-052`).
pub fn geo_show(
    manifest: &ExchangeManifest,
    raw_body: &[u8],
    ctx: &GeoQueryContext<'_>,
    required_predicates_for_lane: impl Fn(&DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)>,
) -> Result<GeoShowReport, GeoRefusal> {
    let artifact = validate_geo_envelope_and_structure(manifest, raw_body, ctx)?;
    let lane_states = summarize_lane_states(&artifact, required_predicates_for_lane, ctx.cut_ns);
    Ok(GeoShowReport {
        artifact_digest: manifest.body.clone(),
        purpose: manifest.purpose.clone(),
        producer_id: artifact.producer.producer_id,
        software_version: artifact.producer.software_version,
        tool_digest: artifact.producer.tool_digest,
        crs_horizontal: artifact.crs_horizontal,
        crs_vertical: artifact.crs_vertical,
        error_budget: artifact.error_budget,
        support_map: artifact.support_map,
        cut_ns: ctx.cut_ns,
        lane_states,
    })
}

/// Independent reader `explain` library operation (`§10.6`, `BD-052`).
pub fn geo_explain(
    manifest: &ExchangeManifest,
    raw_body: &[u8],
    ctx: &GeoQueryContext<'_>,
    required_predicates_for_lane: impl Fn(&DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)>,
) -> Result<GeoExplainReport, GeoRefusal> {
    let artifact = validate_geo_envelope_and_structure(manifest, raw_body, ctx)?;
    let mut qualified_lanes = Vec::new();
    let mut excluded_lanes = Vec::new();
    let mut gaps = Vec::new();

    for lane in &artifact.lanes {
        let reqs = required_predicates_for_lane(lane);
        match evaluate_lane_firm_supply(lane, &reqs, ctx.cut_ns) {
            Ok(()) => qualified_lanes.push(lane.id.clone()),
            Err(refusal) => {
                excluded_lanes.push((lane.id.clone(), refusal.detail.clone()));
                gaps.push(format!("{}: {}", lane.id, refusal.detail));
            }
        }
    }
    let lane_states = summarize_lane_states(&artifact, required_predicates_for_lane, ctx.cut_ns);
    Ok(GeoExplainReport {
        artifact_digest: manifest.body.clone(),
        qualified_lanes,
        excluded_lanes,
        lane_states,
        gaps,
    })
}

/// Independent reader `verify` library operation (`§10.6`, `BD-052`).
///
/// Requires the primary target directed lane (`expected_from -> expected_to`) to pass `INV-GEO-3`
/// at `cut_ns`; if the target lane fails (e.g., N4 stale restriction), returns `Err(GeoRefusal)`
/// with `FQUARRY-REF-206` (exit 4) and `fquarry robot-docs refusal FQUARRY-REF-206`!
pub fn geo_verify(
    manifest: &ExchangeManifest,
    raw_body: &[u8],
    support_mapping: &SupportMapping,
    ctx: &GeoQueryContext<'_>,
    required_predicates_for_lane: impl Fn(&DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)>,
) -> Result<GeoVerifyReport, GeoRefusal> {
    let artifact = validate_geo_envelope_and_structure(manifest, raw_body, ctx)?;
    support_mapping.validate_against_artifact(&artifact)?;
    if support_mapping.mapping_id != artifact.support_map {
        return Err(GeoRefusal::ref_207(format!(
            "SupportMapping mapping_id `{}` != artifact.support_map `{}`",
            support_mapping.mapping_id, artifact.support_map
        )));
    }
    if support_mapping.purpose != manifest.purpose {
        return Err(GeoRefusal::ref_207(format!(
            "SupportMapping purpose `{}` != manifest.purpose `{}`",
            support_mapping.purpose, manifest.purpose
        )));
    }

    if !artifact.valid.contains(ctx.cut_ns) {
        return Err(GeoRefusal::ref_206(format!(
            "CompiledGeoArtifact validity [{}, {}) does not cover cut {}",
            artifact.valid.start_ns.as_nanos(),
            artifact.valid.end_ns.as_nanos(),
            ctx.cut_ns.as_nanos()
        )));
    }

    let target_lanes: Vec<&DirectedLane> = artifact
        .lanes
        .iter()
        .filter(|l| l.from == ctx.expected_from && l.to == ctx.expected_to)
        .collect();
    if target_lanes.is_empty() {
        return Err(GeoRefusal::ref_206(format!(
            "no directed lane connecting `{}` -> `{}`",
            ctx.expected_from, ctx.expected_to
        )));
    }
    let mut target_qualified = false;
    let mut first_target_refusal: Option<GeoRefusal> = None;
    for lane in target_lanes {
        let reqs = required_predicates_for_lane(lane);
        match evaluate_lane_firm_supply(lane, &reqs, ctx.cut_ns) {
            Ok(()) => target_qualified = true,
            Err(r) => {
                if first_target_refusal.is_none() {
                    first_target_refusal = Some(r);
                }
            }
        }
    }
    if !target_qualified {
        return Err(first_target_refusal.unwrap_or_else(|| {
            GeoRefusal::ref_206("no target-direction lane qualified for firm supply")
        }));
    }

    let mut qualified_lanes = Vec::new();
    for lane in &artifact.lanes {
        let reqs = required_predicates_for_lane(lane);
        if evaluate_lane_firm_supply(lane, &reqs, ctx.cut_ns).is_ok() {
            qualified_lanes.push(lane.id.clone());
        }
    }
    let lane_states = summarize_lane_states(&artifact, required_predicates_for_lane, ctx.cut_ns);

    Ok(GeoVerifyReport {
        artifact_digest: manifest.body.clone(),
        qualified_lanes,
        lane_states,
        refusal: None,
    })
}
