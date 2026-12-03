//! `BD-052` (`GATE-GEO-04` M0 bounded geo oracle case producer, dev-only `oracle` closure).
//!
//! Compiles the synthetic bounded M0 case (P1 positive + N1..N4 artifact negatives) using the
//! shared `fquarry-wire::exchange::geo` (`FMT-GEO-1`) wire DTOs and `ExchangeManifest`, with
//! protected producer provenance (`ADR-GEO-02`).

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExchangeManifest, ExpectedParent};
use fquarry_wire::exchange::geo::{
    CertificateState, CompiledGeoArtifact, CrsRef, DirectedLane, GEO_ARTIFACT_SCHEMA_V1,
    GeoErrorBudgetRef, GeoNode, GeoProducerRef, HalfOpenIntervalWire, LaneCertificateScopeRef,
    LaneQuantityRefs, ScopedLaneCertificate, SupportMapping, SupportMappingEntry,
    VerticalDatumRef, blake3_bytes,
};

/// Canonical purpose tag for the M0 yard-to-truck-gate firm-supply routing artifact.
pub const M0_GEO_PURPOSE_ROUTING: &str = "firm_supply.yard_to_truck_gate.v1";
/// Wrong purpose used by N3 (valid digest, wrong purpose -> `FQUARRY-REF-207`, exit 8).
pub const M0_GEO_PURPOSE_WRONG: &str = "stockpile_survey.volume_only.v1";

pub const NODE_YARD: &str = "yard-dfw-01";
pub const NODE_UNQUAL_SHORT_ORIGIN: &str = "origin-unqual-short";
pub const NODE_TRUCK_GATE: &str = "gate-truck-01";

/// Cut timestamp inside valid window `[2026-01-01, 2027-01-01)`.
pub const M0_GEO_CUT_NS: i128 = 1_780_000_000_000_000_000;
const VALID_START_NS: i128 = 1_767_225_600_000_000_000; // 2026-01-01T00:00:00Z
const VALID_END_NS: i128 = 1_798_761_600_000_000_000; // 2027-01-01T00:00:00Z
const STALE_END_NS: i128 = 1_770_000_000_000_000_000; // strictly before M0_GEO_CUT_NS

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
pub fn m0_required_predicates_for_lane(lane: &DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)> {
    vec![
        (
            scope("legal", &lane.id, &lane.from, &lane.to, "bridge_posting_80k"),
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

fn m0_producer() -> GeoProducerRef {
    GeoProducerRef {
        producer_id: "fquarry-oracles::geo_m0_compiler@0.1.0".to_owned(),
        software_version: "fquarry-oracles=0.1.0;proj=9.4.1;gdal=3.9.2;pdal=2.7.2".to_owned(),
        tool_digest: blake3_bytes(b"fquarry-oracles:geo-m0:proj-9.4.1:gdal-3.9.2"),
        transform_options: "nad83_tx_nc_ftus_to_meters_exact_mm".to_owned(),
        region_of_applicability: "US-TX-DFW-SYNTHETIC-BOUNDED-M0".to_owned(),
        raw_source_lineage: vec![blake3_bytes(b"synthetic-dfw-yard-gate-topology-m0")],
        acquired_at_ns: PosixNanos(VALID_START_NS),
        synthetic: true,
    }
}

fn m0_support_mapping() -> SupportMapping {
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

fn build_qualified_lane(id: &str, from: &str, to: &str, distance_m: u128, legal_valid: HalfOpenIntervalWire) -> DirectedLane {
    let w = m0_valid_window();
    DirectedLane {
        id: id.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        metrics: LaneQuantityRefs {
            distance_m: ExactU128(distance_m),
            elevation_delta_mm: ExactI128(1_250),
        },
        physical: ScopedLaneCertificate {
            scope: scope("physical", id, from, to, "paved_haul_road_12ft"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:phys:dfw-yard-gate-survey-2026".to_owned(),
                valid: w,
            },
        },
        legal: vec![
            ScopedLaneCertificate {
                scope: scope("legal", id, from, to, "bridge_posting_80k"),
                state: CertificateState::VerifiedTrue {
                    witness: "wit:legal:txdot-bridge-load-2026".to_owned(),
                    valid: legal_valid,
                },
            },
            ScopedLaneCertificate {
                scope: scope("legal", id, from, to, "rail_crossing_clearance"),
                state: CertificateState::NotApplicable {
                    witness: "wit:legal:no-rail-crossing-on-lane".to_owned(),
                    rule: "RULE-TX-NO-GRADE-CROSSING-V1".to_owned(),
                    valid: w,
                },
            },
        ],
        eligible: vec![ScopedLaneCertificate {
            scope: scope("eligible", id, from, to, "dot_approved_source_gate"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:elig:txdot-prod-code-0050317".to_owned(),
                valid: w,
            },
        }],
        operable: vec![ScopedLaneCertificate {
            scope: scope("operable", id, from, to, "scale_house_gate_hours"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:oper:scale-01-calibrated-2026".to_owned(),
                valid: w,
            },
        }],
    }
}

fn build_shorter_unqualified_lane() -> DirectedLane {
    let id = "lane-unqual-short-to-gate";
    let w = m0_valid_window();
    DirectedLane {
        id: id.to_owned(),
        from: NODE_UNQUAL_SHORT_ORIGIN.to_owned(),
        to: NODE_TRUCK_GATE.to_owned(),
        metrics: LaneQuantityRefs {
            distance_m: ExactU128(180), // shorter than 420m qualified lane, MUST be excluded!
            elevation_delta_mm: ExactI128(400),
        },
        physical: ScopedLaneCertificate {
            scope: scope("physical", id, NODE_UNQUAL_SHORT_ORIGIN, NODE_TRUCK_GATE, "unpaved_shortcut"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:phys:shortcut-track".to_owned(),
                valid: w,
            },
        },
        legal: vec![
            ScopedLaneCertificate {
                scope: scope("legal", id, NODE_UNQUAL_SHORT_ORIGIN, NODE_TRUCK_GATE, "bridge_posting_80k"),
                state: CertificateState::VerifiedFalse {
                    witness: "wit:legal:culvert-posted-26k".to_owned(),
                    rule: "RULE-POSTED-CULVERT-26K".to_owned(),
                    valid: w,
                    reason: "culvert posted at 26,000 lb; excludes 80,000 lb class-8 dump".to_owned(),
                },
            },
            ScopedLaneCertificate {
                scope: scope("legal", id, NODE_UNQUAL_SHORT_ORIGIN, NODE_TRUCK_GATE, "rail_crossing_clearance"),
                state: CertificateState::NotApplicable {
                    witness: "wit:legal:no-rail-crossing-shortcut".to_owned(),
                    rule: "RULE-TX-NO-GRADE-CROSSING-V1".to_owned(),
                    valid: w,
                },
            },
        ],
        eligible: vec![ScopedLaneCertificate {
            scope: scope("eligible", id, NODE_UNQUAL_SHORT_ORIGIN, NODE_TRUCK_GATE, "dot_approved_source_gate"),
            state: CertificateState::UnknownUnchecked {
                missing: vec!["txdot_source_approval_for_unqual_origin".to_owned()],
            },
        }],
        operable: vec![ScopedLaneCertificate {
            scope: scope("operable", id, NODE_UNQUAL_SHORT_ORIGIN, NODE_TRUCK_GATE, "scale_house_gate_hours"),
            state: CertificateState::UnknownUnchecked {
                missing: vec!["no_certified_scale_on_shortcut".to_owned()],
            },
        }],
    }
}

fn finalize_case(
    case_id: &str,
    purpose: &str,
    artifact: CompiledGeoArtifact,
) -> Result<CompiledOracleCase, String> {
    let budget = DecodeBudget::standard();
    let body_bytes = artifact
        .to_canonical_jcs_bytes(budget)
        .map_err(|e| e.to_string())?;
    let body_digest = blake3_bytes(&body_bytes);
    let manifest = ExchangeManifest {
        schema: fquarry_wire::exchange::EXCHANGE_SCHEMA_V1.to_owned(),
        bytes: ExactU128(body_bytes.len() as u128),
        body: body_digest,
        purpose: purpose.to_owned(),
        cut: "cut.m0.gate_geo_04.v1".to_owned(),
        parent: ExpectedParent::Genesis,
        producer: "fquarry-oracles::geo_m0_compiler@0.1.0".to_owned(),
        source_access: "synthetic.m0.bounded".to_owned(),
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

fn base_nodes() -> Vec<GeoNode> {
    vec![
        GeoNode {
            id: NODE_YARD.to_owned(),
            role: "Origin".to_owned(),
            label: "DFW Synthetic Limestone Yard 01".to_owned(),
        },
        GeoNode {
            id: NODE_UNQUAL_SHORT_ORIGIN.to_owned(),
            role: "Origin".to_owned(),
            label: "Shorter Unqualified Borrow Pit Origin".to_owned(),
        },
        GeoNode {
            id: NODE_TRUCK_GATE.to_owned(),
            role: "Destination".to_owned(),
            label: "Certified Truck Scale Gate 01".to_owned(),
        },
    ]
}

fn base_artifact(
    crs_horizontal: CrsRef,
    crs_vertical: Option<VerticalDatumRef>,
    geoid_grid: Option<WireDigest>,
    lanes: Vec<DirectedLane>,
) -> CompiledGeoArtifact {
    CompiledGeoArtifact {
        schema: GEO_ARTIFACT_SCHEMA_V1.to_owned(),
        manifest: blake3_bytes(b"manifest-self-ref-placeholder"),
        support_map: "supmap:m0:dfw-yard-gate:v1".to_owned(),
        producer: m0_producer(),
        crs_horizontal,
        crs_vertical,
        geoid_grid,
        transform_digest: blake3_bytes(b"proj:nad83-tx-nc-navd88-geoid18"),
        valid: m0_valid_window(),
        error_budget: GeoErrorBudgetRef {
            horizontal_tol_mm: ExactU128(500),
            vertical_tol_mm: ExactU128(150),
            basis: "synthetic_m0_bounded_error_budget".to_owned(),
        },
        nodes: base_nodes(),
        lanes,
        surveys: Vec::new(),
    }
}

/// P1: Yard connected to its truck gate by 1/1 qualified directed lane (420 m); shorter
/// unqualified origin (180 m) is excluded!
pub fn compile_case_p1_positive() -> Result<CompiledOracleCase, String> {
    let art = base_artifact(
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(blake3_bytes(b"us_noaa_g2018u0.tif")),
        vec![
            build_qualified_lane("lane-yard-to-gate", NODE_YARD, NODE_TRUCK_GATE, 420, m0_valid_window()),
            build_shorter_unqualified_lane(),
        ],
    );
    finalize_case("P1", M0_GEO_PURPOSE_ROUTING, art)
}

/// N1: Wrong datum (`NGVD29` / `EPSG:3857` Web Mercator) -> `FQUARRY-REF-130` (exit 3).
pub fn compile_case_n1_wrong_datum() -> Result<CompiledOracleCase, String> {
    let art = base_artifact(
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
            NODE_YARD,
            NODE_TRUCK_GATE,
            420,
            m0_valid_window(),
        )],
    );
    finalize_case("N1", M0_GEO_PURPOSE_ROUTING, art)
}

/// N2: Reversed direction (`gate-truck-01 -> yard-dfw-01`) with a VALID digest -> `FQUARRY-REF-207` (exit 8).
pub fn compile_case_n2_reversed_direction() -> Result<CompiledOracleCase, String> {
    let art = base_artifact(
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(blake3_bytes(b"us_noaa_g2018u0.tif")),
        vec![build_qualified_lane(
            "lane-gate-to-yard-reversed",
            NODE_TRUCK_GATE,
            NODE_YARD,
            420,
            m0_valid_window(),
        )],
    );
    finalize_case("N2", M0_GEO_PURPOSE_ROUTING, art)
}

/// N3: Wrong-purpose artifact (`stockpile_survey.volume_only.v1`) with a VALID digest -> `FQUARRY-REF-207` (exit 8).
pub fn compile_case_n3_wrong_purpose() -> Result<CompiledOracleCase, String> {
    let art = base_artifact(
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(blake3_bytes(b"us_noaa_g2018u0.tif")),
        vec![build_qualified_lane(
            "lane-yard-to-gate",
            NODE_YARD,
            NODE_TRUCK_GATE,
            420,
            m0_valid_window(),
        )],
    );
    finalize_case("N3", M0_GEO_PURPOSE_WRONG, art)
}

/// N4: Well-formed stale legal restriction (valid interval ended strictly before `M0_GEO_CUT_NS`)
/// -> leaves proof incomplete under `FQUARRY-REF-206` (exit 4).
pub fn compile_case_n4_stale_restriction() -> Result<CompiledOracleCase, String> {
    let stale_window = HalfOpenIntervalWire {
        start_ns: PosixNanos(VALID_START_NS),
        end_ns: PosixNanos(STALE_END_NS),
    };
    let art = base_artifact(
        CrsRef {
            code: "EPSG:2276".to_owned(),
            datum: "NAD83".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NAVD88".to_owned(),
            realization: "GEOID18".to_owned(),
        }),
        Some(blake3_bytes(b"us_noaa_g2018u0.tif")),
        vec![
            build_qualified_lane("lane-yard-to-gate", NODE_YARD, NODE_TRUCK_GATE, 420, stale_window),
            build_shorter_unqualified_lane(),
        ],
    );
    finalize_case("N4", M0_GEO_PURPOSE_ROUTING, art)
}
