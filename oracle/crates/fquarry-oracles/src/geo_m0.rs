//! `BD-052` (`GATE-GEO-04` M0 bounded geo oracle case producer, dev-only `oracle` closure).
//!
//! Compiles the synthetic bounded M0 case (P1 positive + N1..N4 artifact negatives) from
//! pinned NAD83 / Texas North Central (`EPSG:2276`, US Survey Foot = `1200 / 3937` m exact)
//! and `NAVD88` survey point coordinates + a synthetic DFW `GEOID18` undulation grid table,
//! computing exact lane horizontal distances, vertical elevation deltas, propagated 2-sigma
//! error budgets, honest provenance digests (zero fabricated PROJ/GDAL/PDAL version strings),
//! and non-circular `ExchangeManifest` context digests (`FMT-GEO-1`, `ADR-GEO-02`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::geo::{
    CertificateState, CompiledGeoArtifact, CrsRef, DirectedLane, GEO_ARTIFACT_SCHEMA_V1,
    GeoErrorBudgetRef, GeoNode, GeoProducerRef, HalfOpenIntervalWire, LaneCertificateScopeRef,
    LaneQuantityRefs, ScopedLaneCertificate, SupportMapping, SupportMappingEntry, VerticalDatumRef,
    blake3_bytes, compute_geo_manifest_context_digest,
};
use fquarry_wire::exchange::{BodyEncoding, EXCHANGE_SCHEMA_V1, ExchangeManifest, ExpectedParent};
use serde::{Deserialize, Serialize};

/// Canonical purpose tag for the M0 yard-to-truck-gate firm-supply routing artifact.
pub const M0_GEO_PURPOSE_ROUTING: &str = "firm_supply.yard_to_truck_gate.v1";
/// Wrong purpose used by N3 (valid digest, wrong purpose -> `FQUARRY-REF-207`, exit 8).
pub const M0_GEO_PURPOSE_WRONG: &str = "stockpile_survey.volume_only.v1";
/// Cut identifier pinned on all M0 `GATE-GEO-04` exchange manifests.
pub const M0_GEO_CUT_ID: &str = "cut.m0.gate_geo_04.v1";
/// Producer identity shared identically between `ExchangeManifest.producer` and `GeoProducerRef.producer_id`.
pub const M0_GEO_PRODUCER_ID: &str = "fquarry-oracles::geo_m0_compiler@0.1.0";
/// Honest software version describing the actual exact coordinate kernel (no fabricated PROJ/GDAL/PDAL strings).
pub const M0_GEO_SOFTWARE_VERSION: &str = "fquarry-oracles=0.1.0;kernel=epsg2276-ftus-lcc-exact-v1";
/// Source access tag for the synthetic M0 bounded case.
pub const M0_GEO_SOURCE_ACCESS: &str = "synthetic.m0.bounded";

pub const NODE_YARD: &str = "yard-dfw-01";
pub const NODE_UNQUAL_SHORT_ORIGIN: &str = "origin-unqual-short";
pub const NODE_TRUCK_GATE: &str = "gate-truck-01";

/// Cut timestamp inside valid window `[2026-01-01, 2027-01-01)`.
pub const M0_GEO_CUT_NS: i128 = 1_780_000_000_000_000_000;
const VALID_START_NS: i128 = 1_767_225_600_000_000_000; // 2026-01-01T00:00:00Z
const VALID_END_NS: i128 = 1_798_761_600_000_000_000; // 2027-01-01T00:00:00Z
const STALE_END_NS: i128 = 1_770_000_000_000_000_000; // strictly before M0_GEO_CUT_NS

/// Exact NIST/NGS SP 811 US Survey Foot factor (`1 ftUS = 1200 / 3937 m`).
const US_SURVEY_FOOT_NUM: f64 = 1_200.0;
const US_SURVEY_FOOT_DEN: f64 = 3_937.0;
/// Bounded LCC projection scale-factor distortion for Texas North Central (`1:10,000` = 100 ppm).
const LCC_SCALE_BOUND_PPM: f64 = 100.0;
/// Synthetic DFW GEOID18 model 1-sigma uncertainty in millimeters.
const GEOID18_MODEL_SIGMA_MM: f64 = 25.0;
/// Confidence multiplier (`k = 2` for bounded 95% error budget).
const ERROR_BUDGET_K: f64 = 2.0;

/// Pinned synthetic survey point in NAD83 / Texas North Central (`EPSG:2276`, milli-ftUS) +
/// `NAVD88` orthometric height (milli-ftUS) with explicit 1-sigma horizontal/vertical survey
/// uncertainty in millimeters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntheticSurveyPoint {
    pub node_id: String,
    pub role: String,
    pub label: String,
    /// Easting in milli-US-survey-feet (`ftUS * 1000`).
    pub easting_mftus: ExactI128,
    /// Northing in milli-US-survey-feet (`ftUS * 1000`).
    pub northing_mftus: ExactI128,
    /// NAVD88 orthometric elevation in milli-US-survey-feet (`ftUS * 1000`).
    pub navd88_elev_mftus: ExactI128,
    /// 1-sigma horizontal position uncertainty in millimeters.
    pub sigma_xy_mm: ExactU128,
    /// 1-sigma vertical elevation uncertainty in millimeters.
    pub sigma_z_mm: ExactU128,
}

/// Synthetic DFW GEOID18 undulation grid node (`N` in millimeters) hashed into `geoid_grid`
/// and `raw_source_lineage` instead of a placeholder filename string.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntheticGeoidNode {
    /// Latitude in micro-degrees.
    pub lat_udeg: ExactI128,
    /// Longitude in micro-degrees.
    pub lon_udeg: ExactI128,
    /// Geoid undulation `N = h - H` in millimeters.
    pub undulation_mm: ExactI128,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntheticGeoidGridTable {
    pub grid_id: String,
    pub realization: String,
    pub synthetic: bool,
    pub sigma_mm: ExactU128,
    pub nodes: Vec<SyntheticGeoidNode>,
}

/// Canonical pinned synthetic DFW survey coordinates in `EPSG:2276` (ftUS) + `NAVD88`.
///
/// Exact geometric derivation (`1 ftUS = 1200 / 3937 m`):
/// - `yard-dfw-01 -> gate-truck-01`: `dE = 1102.360 ftUS`, `dN = 826.770 ftUS`,
///   `d = 1377.950 ftUS = 419.99999... m -> 420 m`; `dH = +4.101 ftUS = +1249.987 mm -> +1250 mm`.
/// - `origin-unqual-short -> gate-truck-01`: `dE = 472.360 ftUS`, `dN = 354.270 ftUS`,
///   `d = 590.450 ftUS = 179.969... m -> 180 m`; `dH = +1.312 ftUS = +399.9... mm -> +400 mm`.
pub fn m0_synthetic_survey_points() -> Vec<SyntheticSurveyPoint> {
    vec![
        SyntheticSurveyPoint {
            node_id: NODE_YARD.to_owned(),
            role: "Origin".to_owned(),
            label: "DFW Synthetic Limestone Yard 01".to_owned(),
            easting_mftus: ExactI128(2_412_500_000),
            northing_mftus: ExactI128(7_014_200_000),
            navd88_elev_mftus: ExactI128(642_000),
            sigma_xy_mm: ExactU128(180),
            sigma_z_mm: ExactU128(55),
        },
        SyntheticSurveyPoint {
            node_id: NODE_UNQUAL_SHORT_ORIGIN.to_owned(),
            role: "Origin".to_owned(),
            label: "Shorter Unqualified Borrow Pit Origin".to_owned(),
            easting_mftus: ExactI128(2_413_130_000),
            northing_mftus: ExactI128(7_014_672_500),
            navd88_elev_mftus: ExactI128(644_789),
            sigma_xy_mm: ExactU128(220),
            sigma_z_mm: ExactU128(70),
        },
        SyntheticSurveyPoint {
            node_id: NODE_TRUCK_GATE.to_owned(),
            role: "Destination".to_owned(),
            label: "Certified Truck Scale Gate 01".to_owned(),
            easting_mftus: ExactI128(2_413_602_360),
            northing_mftus: ExactI128(7_015_026_770),
            navd88_elev_mftus: ExactI128(646_101),
            sigma_xy_mm: ExactU128(180),
            sigma_z_mm: ExactU128(55),
        },
    ]
}

/// Pinned synthetic DFW GEOID18 calibration table bytes hashed into `geoid_grid` and lineage.
pub fn m0_synthetic_geoid_grid_table() -> SyntheticGeoidGridTable {
    SyntheticGeoidGridTable {
        grid_id: "synthetic:dfw-geoid18-subgrid-m0-v1".to_owned(),
        realization: "GEOID18".to_owned(),
        synthetic: true,
        sigma_mm: ExactU128(25),
        nodes: vec![
            SyntheticGeoidNode {
                lat_udeg: ExactI128(32_700_000),
                lon_udeg: ExactI128(-97_400_000),
                undulation_mm: ExactI128(-27_180),
            },
            SyntheticGeoidNode {
                lat_udeg: ExactI128(32_700_000),
                lon_udeg: ExactI128(-97_200_000),
                undulation_mm: ExactI128(-27_120),
            },
            SyntheticGeoidNode {
                lat_udeg: ExactI128(32_900_000),
                lon_udeg: ExactI128(-97_400_000),
                undulation_mm: ExactI128(-27_210),
            },
            SyntheticGeoidNode {
                lat_udeg: ExactI128(32_900_000),
                lon_udeg: ExactI128(-97_200_000),
                undulation_mm: ExactI128(-27_150),
            },
        ],
    }
}

/// Deterministic metric computation from two `EPSG:2276` (ftUS) + `NAVD88` survey points using
/// the exact US Survey Foot factor `1200 / 3937` m.
pub fn compute_lane_metrics_from_points(
    from: &SyntheticSurveyPoint,
    to: &SyntheticSurveyPoint,
) -> LaneQuantityRefs {
    let de_ftus = (to.easting_mftus.value() - from.easting_mftus.value()) as f64 / 1_000.0;
    let dn_ftus = (to.northing_mftus.value() - from.northing_mftus.value()) as f64 / 1_000.0;
    let dist_ftus = de_ftus.hypot(dn_ftus);
    let dist_m = (dist_ftus * US_SURVEY_FOOT_NUM / US_SURVEY_FOOT_DEN).round() as u128;

    let dh_ftus = (to.navd88_elev_mftus.value() - from.navd88_elev_mftus.value()) as f64 / 1_000.0;
    let dh_mm = (dh_ftus * (US_SURVEY_FOOT_NUM * 1_000.0) / US_SURVEY_FOOT_DEN).round() as i128;

    LaneQuantityRefs {
        distance_m: ExactU128(dist_m),
        elevation_delta_mm: ExactI128(dh_mm),
    }
}

/// Compute propagated 2-sigma horizontal and vertical error budgets directly from endpoint
/// survey uncertainties, LCC scale-factor bound (`100 ppm`), and `GEOID18` grid uncertainty.
pub fn compute_propagated_error_budget(
    points_by_id: &BTreeMap<String, SyntheticSurveyPoint>,
    lane_endpoints: &[(&str, &str)],
) -> Result<GeoErrorBudgetRef, String> {
    if lane_endpoints.is_empty() {
        return Err("cannot compute error budget for empty lane set".into());
    }
    let mut max_horiz_mm: u128 = 0;
    let mut max_vert_mm: u128 = 0;
    for &(from_id, to_id) in lane_endpoints {
        let a = points_by_id
            .get(from_id)
            .ok_or_else(|| format!("missing survey point `{from_id}`"))?;
        let b = points_by_id
            .get(to_id)
            .ok_or_else(|| format!("missing survey point `{to_id}`"))?;
        let metrics = compute_lane_metrics_from_points(a, b);
        let sigma_xy = (a.sigma_xy_mm.value() as f64).hypot(b.sigma_xy_mm.value() as f64);
        let scale_err_mm = (metrics.distance_m.value() as f64) * LCC_SCALE_BOUND_PPM / 1_000.0;
        let horiz_mm = (ERROR_BUDGET_K * sigma_xy + scale_err_mm).ceil() as u128;

        let sigma_z = (a.sigma_z_mm.value() as f64).hypot(b.sigma_z_mm.value() as f64);
        let vert_mm = (ERROR_BUDGET_K * sigma_z + GEOID18_MODEL_SIGMA_MM).ceil() as u128;

        max_horiz_mm = max_horiz_mm.max(horiz_mm);
        max_vert_mm = max_vert_mm.max(vert_mm);
    }
    Ok(GeoErrorBudgetRef {
        horizontal_tol_mm: ExactU128(max_horiz_mm),
        vertical_tol_mm: ExactU128(max_vert_mm),
        basis: "rss_2sigma_endpoint_plus_lcc_100ppm_scale_and_25mm_geoid18_v1".to_owned(),
    })
}

/// Compiled oracle artifact package emitted by the external producer (`fquarry-oracles`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledOracleCase {
    pub case_id: String,
    pub manifest: ExchangeManifest,
    pub body_bytes: Vec<u8>,
    pub support_mapping: SupportMapping,
}

fn scope(
    kind: &str,
    route_id: &str,
    from: &str,
    to: &str,
    service_predicate: &str,
) -> LaneCertificateScopeRef {
    LaneCertificateScopeRef {
        predicate_kind: kind.to_owned(),
        route_id: route_id.to_owned(),
        direction_from: from.to_owned(),
        direction_to: to.to_owned(),
        vehicle_class: "class8_5axle_dump_80k".to_owned(),
        product_use: "txdot_item_247_flex_base".to_owned(),
        service_predicate: service_predicate.to_owned(),
    }
}

/// Required predicates checked by the independent reader for each lane in the M0 bounded case.
pub fn m0_required_predicates_for_lane(
    lane: &DirectedLane,
) -> Vec<(LaneCertificateScopeRef, bool)> {
    vec![
        (
            scope(
                "legal",
                &lane.id,
                &lane.from,
                &lane.to,
                "bridge_posting_80k",
            ),
            true,
        ),
        (
            scope(
                "eligible",
                &lane.id,
                &lane.from,
                &lane.to,
                "dot_approved_source_gate",
            ),
            true,
        ),
        (
            scope(
                "operable",
                &lane.id,
                &lane.from,
                &lane.to,
                "scale_house_gate_hours",
            ),
            true,
        ),
        (
            scope(
                "legal",
                &lane.id,
                &lane.from,
                &lane.to,
                "rail_crossing_clearance",
            ),
            false, // inapplicable on this truck-only lane -> requires validated NotApplicable
        ),
    ]
}

fn m0_valid_window() -> HalfOpenIntervalWire {
    HalfOpenIntervalWire {
        start_ns: PosixNanos(VALID_START_NS),
        end_ns: PosixNanos(VALID_END_NS),
    }
}

fn canonical_jcs_digest_of<T: Serialize>(v: &T) -> Result<WireDigest, String> {
    let bytes = to_jcs_bytes(v, DecodeBudget::standard()).map_err(|e| e.to_string())?;
    Ok(blake3_bytes(&bytes))
}

fn compute_compiler_tool_digest() -> Result<WireDigest, String> {
    #[derive(Serialize)]
    struct ToolParams<'a> {
        compiler: &'a str,
        software_version: &'a str,
        ftus_numerator: u32,
        ftus_denominator: u32,
        ellipsoid: &'a str,
        lcc_scale_bound_ppm: u32,
        confidence_k: u32,
    }
    canonical_jcs_digest_of(&ToolParams {
        compiler: M0_GEO_PRODUCER_ID,
        software_version: M0_GEO_SOFTWARE_VERSION,
        ftus_numerator: 1_200,
        ftus_denominator: 3_937,
        ellipsoid: "GRS80",
        lcc_scale_bound_ppm: 100,
        confidence_k: 2,
    })
}

fn compute_transform_digest(
    crs_horizontal: &CrsRef,
    crs_vertical: &Option<VerticalDatumRef>,
    geoid_grid: &Option<WireDigest>,
) -> Result<WireDigest, String> {
    #[derive(Serialize)]
    struct TransformParams<'a> {
        crs_horizontal: &'a CrsRef,
        crs_vertical: &'a Option<VerticalDatumRef>,
        geoid_grid: &'a Option<WireDigest>,
        ftus_to_m: &'a str,
        projection_formula: &'a str,
    }
    canonical_jcs_digest_of(&TransformParams {
        crs_horizontal,
        crs_vertical,
        geoid_grid,
        ftus_to_m: "1200/3937",
        projection_formula: "state_plane_euclidean_ftus_to_meters_and_navd88_mm",
    })
}

fn m0_geoid_grid_digest() -> Result<WireDigest, String> {
    canonical_jcs_digest_of(&m0_synthetic_geoid_grid_table())
}

fn m0_producer(
    survey_points: &[SyntheticSurveyPoint],
    geoid_digest: Option<&WireDigest>,
) -> Result<GeoProducerRef, String> {
    let mut lineage = vec![canonical_jcs_digest_of(&survey_points)?];
    if let Some(g) = geoid_digest {
        lineage.push(g.clone());
    }
    Ok(GeoProducerRef {
        producer_id: M0_GEO_PRODUCER_ID.to_owned(),
        software_version: M0_GEO_SOFTWARE_VERSION.to_owned(),
        tool_digest: compute_compiler_tool_digest()?,
        transform_options: "epsg2276_ftus_1200_over_3937_to_m_and_navd88_mm".to_owned(),
        region_of_applicability: "US-TX-DFW-SYNTHETIC-BOUNDED-M0".to_owned(),
        raw_source_lineage: lineage,
        acquired_at_ns: PosixNanos(VALID_START_NS),
        synthetic: true,
    })
}

pub fn m0_support_mapping() -> SupportMapping {
    SupportMapping {
        mapping_id: "supmap:m0:dfw-yard-gate:v1".to_owned(),
        purpose: M0_GEO_PURPOSE_ROUTING.to_owned(),
        version: "1.0.0".to_owned(),
        entries: vec![
            SupportMappingEntry {
                support_id: "support:origin:yard-dfw-01".to_owned(),
                role: "Origin".to_owned(),
                geo_node_id: NODE_YARD.to_owned(),
                geo_artifact_id: "geo:m0:dfw-bounded:v1".to_owned(),
            },
            SupportMappingEntry {
                support_id: "support:origin:unqual-short".to_owned(),
                role: "Origin".to_owned(),
                geo_node_id: NODE_UNQUAL_SHORT_ORIGIN.to_owned(),
                geo_artifact_id: "geo:m0:dfw-bounded:v1".to_owned(),
            },
            SupportMappingEntry {
                support_id: "support:dest:gate-truck-01".to_owned(),
                role: "Destination".to_owned(),
                geo_node_id: NODE_TRUCK_GATE.to_owned(),
                geo_artifact_id: "geo:m0:dfw-bounded:v1".to_owned(),
            },
        ],
        require_disjoint_supports: true,
    }
}

fn build_qualified_lane(
    id: &str,
    from: &SyntheticSurveyPoint,
    to: &SyntheticSurveyPoint,
    legal_valid: HalfOpenIntervalWire,
) -> DirectedLane {
    let w = m0_valid_window();
    let metrics = compute_lane_metrics_from_points(from, to);
    DirectedLane {
        id: id.to_owned(),
        from: from.node_id.clone(),
        to: to.node_id.clone(),
        metrics,
        physical: ScopedLaneCertificate {
            scope: scope(
                "physical",
                id,
                &from.node_id,
                &to.node_id,
                "paved_haul_road_12ft",
            ),
            state: CertificateState::VerifiedTrue {
                witness: "wit:phys:dfw-yard-gate-survey-2026".to_owned(),
                valid: w,
            },
        },
        legal: vec![
            ScopedLaneCertificate {
                scope: scope(
                    "legal",
                    id,
                    &from.node_id,
                    &to.node_id,
                    "bridge_posting_80k",
                ),
                state: CertificateState::VerifiedTrue {
                    witness: "wit:legal:txdot-bridge-load-2026".to_owned(),
                    valid: legal_valid,
                },
            },
            ScopedLaneCertificate {
                scope: scope(
                    "legal",
                    id,
                    &from.node_id,
                    &to.node_id,
                    "rail_crossing_clearance",
                ),
                state: CertificateState::NotApplicable {
                    witness: "wit:legal:no-rail-crossing-on-lane".to_owned(),
                    rule: "RULE-TX-NO-GRADE-CROSSING-V1".to_owned(),
                    valid: w,
                },
            },
        ],
        eligible: vec![ScopedLaneCertificate {
            scope: scope(
                "eligible",
                id,
                &from.node_id,
                &to.node_id,
                "dot_approved_source_gate",
            ),
            state: CertificateState::VerifiedTrue {
                witness: "wit:elig:txdot-prod-code-0050317".to_owned(),
                valid: w,
            },
        }],
        operable: vec![ScopedLaneCertificate {
            scope: scope(
                "operable",
                id,
                &from.node_id,
                &to.node_id,
                "scale_house_gate_hours",
            ),
            state: CertificateState::VerifiedTrue {
                witness: "wit:oper:scale-01-calibrated-2026".to_owned(),
                valid: w,
            },
        }],
    }
}

fn build_shorter_unqualified_lane(
    from: &SyntheticSurveyPoint,
    to: &SyntheticSurveyPoint,
) -> DirectedLane {
    let id = "lane-unqual-short-to-gate";
    let w = m0_valid_window();
    let metrics = compute_lane_metrics_from_points(from, to);
    DirectedLane {
        id: id.to_owned(),
        from: from.node_id.clone(),
        to: to.node_id.clone(),
        metrics,
        physical: ScopedLaneCertificate {
            scope: scope(
                "physical",
                id,
                &from.node_id,
                &to.node_id,
                "unpaved_shortcut",
            ),
            state: CertificateState::VerifiedTrue {
                witness: "wit:phys:shortcut-track".to_owned(),
                valid: w,
            },
        },
        legal: vec![
            ScopedLaneCertificate {
                scope: scope(
                    "legal",
                    id,
                    &from.node_id,
                    &to.node_id,
                    "bridge_posting_80k",
                ),
                state: CertificateState::VerifiedFalse {
                    witness: "wit:legal:culvert-posted-26k".to_owned(),
                    rule: "RULE-POSTED-CULVERT-26K".to_owned(),
                    valid: w,
                    reason: "culvert posted at 26,000 lb; excludes 80,000 lb class-8 dump"
                        .to_owned(),
                },
            },
            ScopedLaneCertificate {
                scope: scope(
                    "legal",
                    id,
                    &from.node_id,
                    &to.node_id,
                    "rail_crossing_clearance",
                ),
                state: CertificateState::NotApplicable {
                    witness: "wit:legal:no-rail-crossing-shortcut".to_owned(),
                    rule: "RULE-TX-NO-GRADE-CROSSING-V1".to_owned(),
                    valid: w,
                },
            },
        ],
        eligible: vec![ScopedLaneCertificate {
            scope: scope(
                "eligible",
                id,
                &from.node_id,
                &to.node_id,
                "dot_approved_source_gate",
            ),
            state: CertificateState::UnknownUnchecked {
                missing: vec!["txdot_source_approval_for_unqual_origin".to_owned()],
            },
        }],
        operable: vec![ScopedLaneCertificate {
            scope: scope(
                "operable",
                id,
                &from.node_id,
                &to.node_id,
                "scale_house_gate_hours",
            ),
            state: CertificateState::UnknownUnchecked {
                missing: vec!["no_certified_scale_on_shortcut".to_owned()],
            },
        }],
    }
}

fn finalize_case(
    case_id: &str,
    purpose: &str,
    points: &[SyntheticSurveyPoint],
    crs_horizontal: CrsRef,
    crs_vertical: Option<VerticalDatumRef>,
    geoid_grid: Option<WireDigest>,
    lanes: Vec<DirectedLane>,
) -> Result<CompiledOracleCase, String> {
    let points_by_id: BTreeMap<String, SyntheticSurveyPoint> = points
        .iter()
        .cloned()
        .map(|p| (p.node_id.clone(), p))
        .collect();
    let lane_pairs: Vec<(&str, &str)> = lanes
        .iter()
        .map(|l| (l.from.as_str(), l.to.as_str()))
        .collect();
    let error_budget = compute_propagated_error_budget(&points_by_id, &lane_pairs)?;
    let manifest_ctx = compute_geo_manifest_context_digest(
        purpose,
        M0_GEO_CUT_ID,
        &ExpectedParent::Genesis,
        M0_GEO_PRODUCER_ID,
        M0_GEO_SOURCE_ACCESS,
        BodyEncoding::CanonicalJson,
    )
    .map_err(|e| e.to_string())?;
    let transform_digest = compute_transform_digest(&crs_horizontal, &crs_vertical, &geoid_grid)?;
    let producer = m0_producer(points, geoid_grid.as_ref())?;
    let nodes: Vec<GeoNode> = points
        .iter()
        .map(|p| GeoNode {
            id: p.node_id.clone(),
            role: p.role.clone(),
            label: p.label.clone(),
        })
        .collect();

    let artifact = CompiledGeoArtifact {
        schema: GEO_ARTIFACT_SCHEMA_V1.to_owned(),
        manifest: manifest_ctx,
        support_map: "supmap:m0:dfw-yard-gate:v1".to_owned(),
        producer,
        crs_horizontal,
        crs_vertical,
        geoid_grid,
        transform_digest,
        valid: m0_valid_window(),
        error_budget,
        nodes,
        lanes,
        surveys: Vec::new(),
    };

    let budget = DecodeBudget::standard();
    let body_bytes = artifact
        .to_canonical_jcs_bytes(budget)
        .map_err(|e| e.to_string())?;
    let body_digest = blake3_bytes(&body_bytes);
    let manifest = ExchangeManifest {
        schema: EXCHANGE_SCHEMA_V1.to_owned(),
        bytes: ExactU128(body_bytes.len() as u128),
        body: body_digest,
        purpose: purpose.to_owned(),
        cut: M0_GEO_CUT_ID.to_owned(),
        parent: ExpectedParent::Genesis,
        producer: M0_GEO_PRODUCER_ID.to_owned(),
        source_access: M0_GEO_SOURCE_ACCESS.to_owned(),
        body_encoding: BodyEncoding::CanonicalJson,
    };
    manifest.validate().map_err(|e| e.to_string())?;
    Ok(CompiledOracleCase {
        case_id: case_id.to_owned(),
        manifest,
        body_bytes,
        support_mapping: m0_support_mapping(),
    })
}

fn find_point<'a>(
    points: &'a [SyntheticSurveyPoint],
    id: &str,
) -> Result<&'a SyntheticSurveyPoint, String> {
    points
        .iter()
        .find(|p| p.node_id == id)
        .ok_or_else(|| format!("missing survey point `{id}`"))
}

/// Compile P1 from an explicit survey point table (enabling coordinate-perturbation sensitivity tests).
pub fn compile_case_p1_from_points(
    points: &[SyntheticSurveyPoint],
) -> Result<CompiledOracleCase, String> {
    let yard = find_point(points, NODE_YARD)?;
    let unqual = find_point(points, NODE_UNQUAL_SHORT_ORIGIN)?;
    let gate = find_point(points, NODE_TRUCK_GATE)?;
    finalize_case(
        "P1",
        M0_GEO_PURPOSE_ROUTING,
        points,
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(m0_geoid_grid_digest()?),
        vec![
            build_qualified_lane("lane-yard-to-gate", yard, gate, m0_valid_window()),
            build_shorter_unqualified_lane(unqual, gate),
        ],
    )
}

/// P1: Yard connected to its truck gate by 1/1 qualified directed lane (computed 420 m / +1250 mm
/// from pinned `EPSG:2276` + `NAVD88` coordinates); shorter unqualified origin (computed 180 m /
/// +400 mm) is excluded!
pub fn compile_case_p1_positive() -> Result<CompiledOracleCase, String> {
    compile_case_p1_from_points(&m0_synthetic_survey_points())
}

/// N1: Wrong datum (`NGVD29` / `EPSG:3857` Web Mercator) -> `FQUARRY-REF-130` (exit 3).
pub fn compile_case_n1_wrong_datum() -> Result<CompiledOracleCase, String> {
    let points = m0_synthetic_survey_points();
    let yard = find_point(&points, NODE_YARD)?;
    let gate = find_point(&points, NODE_TRUCK_GATE)?;
    finalize_case(
        "N1",
        M0_GEO_PURPOSE_ROUTING,
        &points,
        CrsRef {
            code: "EPSG:3857".to_owned(),
            datum: "WGS84_SPHERICAL_MERCATOR".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NGVD29".to_owned(),
            realization: "LEGACY_UNCONVERTED".to_owned(),
        }),
        None,
        vec![build_qualified_lane(
            "lane-yard-to-gate",
            yard,
            gate,
            m0_valid_window(),
        )],
    )
}

/// N2: Reversed direction (`gate-truck-01 -> yard-dfw-01`) with a VALID digest -> `FQUARRY-REF-207` (exit 8).
pub fn compile_case_n2_reversed_direction() -> Result<CompiledOracleCase, String> {
    let points = m0_synthetic_survey_points();
    let yard = find_point(&points, NODE_YARD)?;
    let gate = find_point(&points, NODE_TRUCK_GATE)?;
    finalize_case(
        "N2",
        M0_GEO_PURPOSE_ROUTING,
        &points,
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(m0_geoid_grid_digest()?),
        vec![build_qualified_lane(
            "lane-gate-to-yard-reversed",
            gate,
            yard,
            m0_valid_window(),
        )],
    )
}

/// N3: Wrong-purpose artifact (`stockpile_survey.volume_only.v1`) with a VALID digest -> `FQUARRY-REF-207` (exit 8).
pub fn compile_case_n3_wrong_purpose() -> Result<CompiledOracleCase, String> {
    let points = m0_synthetic_survey_points();
    let yard = find_point(&points, NODE_YARD)?;
    let gate = find_point(&points, NODE_TRUCK_GATE)?;
    finalize_case(
        "N3",
        M0_GEO_PURPOSE_WRONG,
        &points,
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(m0_geoid_grid_digest()?),
        vec![build_qualified_lane(
            "lane-yard-to-gate",
            yard,
            gate,
            m0_valid_window(),
        )],
    )
}

/// N4: Well-formed stale restriction (`bridge_posting_80k` valid window ended before `M0_GEO_CUT_NS`)
/// -> `FQUARRY-REF-206` (exit 4).
pub fn compile_case_n4_stale_restriction() -> Result<CompiledOracleCase, String> {
    let points = m0_synthetic_survey_points();
    let yard = find_point(&points, NODE_YARD)?;
    let gate = find_point(&points, NODE_TRUCK_GATE)?;
    let stale_legal = HalfOpenIntervalWire {
        start_ns: PosixNanos(VALID_START_NS),
        end_ns: PosixNanos(STALE_END_NS),
    };
    finalize_case(
        "N4",
        M0_GEO_PURPOSE_ROUTING,
        &points,
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(m0_geoid_grid_digest()?),
        vec![build_qualified_lane(
            "lane-yard-to-gate",
            yard,
            gate,
            stale_legal,
        )],
    )
}

/// Compile all five bounded M0 cases (`P1`, `N1`, `N2`, `N3`, `N4`) in deterministic order.
pub fn compile_all_m0_cases() -> Result<Vec<CompiledOracleCase>, String> {
    Ok(vec![
        compile_case_p1_positive()?,
        compile_case_n1_wrong_datum()?,
        compile_case_n2_reversed_direction()?,
        compile_case_n3_wrong_purpose()?,
        compile_case_n4_stale_restriction()?,
    ])
}

/// Write canonical `FMT-GEO-1` exchange files (`support_mapping.json` + `<case>.manifest.json`
/// and `<case>.body.jcs.json` for `p1`, `n1`, `n2`, `n3`, `n4`) to `out_dir`.
pub fn write_all_m0_cases_to_dir(out_dir: &Path) -> Result<Vec<CompiledOracleCase>, String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("create_dir_all {}: {e}", out_dir.display()))?;
    let budget = DecodeBudget::standard();
    let cases = compile_all_m0_cases()?;

    let supmap_bytes = to_jcs_bytes(&m0_support_mapping(), budget).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("support_mapping.json"), &supmap_bytes)
        .map_err(|e| format!("write support_mapping.json: {e}"))?;

    for case in &cases {
        let stem = case.case_id.to_ascii_lowercase();
        let manifest_bytes = to_jcs_bytes(&case.manifest, budget).map_err(|e| e.to_string())?;
        fs::write(
            out_dir.join(format!("{stem}.manifest.json")),
            &manifest_bytes,
        )
        .map_err(|e| format!("write {stem}.manifest.json: {e}"))?;
        fs::write(
            out_dir.join(format!("{stem}.body.jcs.json")),
            &case.body_bytes,
        )
        .map_err(|e| format!("write {stem}.body.jcs.json: {e}"))?;
    }
    Ok(cases)
}
