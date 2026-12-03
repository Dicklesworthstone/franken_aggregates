//! `BD-052` (`GATE-GEO-04` M0) independent verifier-side rerun battery.
//!
//! Uses `fquarry_wire::exchange::geo` (`FMT-GEO-1` DTOs, `SupportMapping`, and std-only reader
//! `geo_show`, `geo_explain`, `geo_verify`) with zero GIS/PROJ/GDAL/PDAL dependencies (`INV-GEO-2`).
//! Verifies 1/1 positive (P1: yard -> truck gate qualified, shorter unqualified origin excluded)
//! and 4/4 artifact negatives (N1 `REF-130` exit 3, N2 `REF-207` exit 8, N3 `REF-207` exit 8,
//! N4 `REF-206` exit 4) with `next_actions = ["fquarry robot-docs refusal <code>"]` at M0.

use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExchangeManifest, ExpectedParent};
use fquarry_wire::exchange::geo::{
    CertificateState, CompiledGeoArtifact, CrsRef, DirectedLane, FQUARRY_REF_130, FQUARRY_REF_206,
    FQUARRY_REF_207, GEO_ARTIFACT_SCHEMA_V1, GeoErrorBudgetRef, GeoNode, GeoProducerRef,
    GeoQueryContext, HalfOpenIntervalWire, LaneCertificateScopeRef, LaneQuantityRefs,
    ScopedLaneCertificate, SupportMapping, SupportMappingEntry, VerticalDatumRef, blake3_bytes,
    geo_explain, geo_show, geo_verify,
};
use fquarry_wire::WireDigest;

use crate::gates::bundle::{OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

pub const GATE_GEO_04_M0_CUT: &str = "cut.m0.gate_geo_04.v1";
const PURPOSE_ROUTING: &str = "firm_supply.yard_to_truck_gate.v1";
const PURPOSE_WRONG: &str = "stockpile_survey.volume_only.v1";
const NODE_YARD: &str = "yard-dfw-01";
const NODE_SHORT_UNQUAL: &str = "origin-unqual-short";
const NODE_GATE: &str = "gate-truck-01";

const VALID_START_NS: i128 = 1_767_225_600_000_000_000;
const VALID_END_NS: i128 = 1_798_761_600_000_000_000;
const STALE_END_NS: i128 = 1_770_000_000_000_000_000;
const CUT_NS: i128 = 1_780_000_000_000_000_000;

fn scope(
    kind: &str,
    route_id: &str,
    from: &str,
    to: &str,
    pred: &str,
) -> LaneCertificateScopeRef {
    LaneCertificateScopeRef {
        predicate_kind: kind.to_owned(),
        route_id: route_id.to_owned(),
        direction_from: from.to_owned(),
        direction_to: to.to_owned(),
        vehicle_class: "class8_5axle_dump_80k".to_owned(),
        product_use: "txdot_item_247_flex_base".to_owned(),
        service_predicate: pred.to_owned(),
    }
}

fn required_predicates(lane: &DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)> {
    vec![
        (scope("legal", &lane.id, &lane.from, &lane.to, "bridge_posting_80k"), true),
        (scope("eligible", &lane.id, &lane.from, &lane.to, "dot_approved_source_gate"), true),
        (scope("operable", &lane.id, &lane.from, &lane.to, "scale_house_gate_hours"), true),
        (scope("legal", &lane.id, &lane.from, &lane.to, "rail_crossing_clearance"), false),
    ]
}

fn valid_window() -> HalfOpenIntervalWire {
    HalfOpenIntervalWire {
        start_ns: PosixNanos(VALID_START_NS),
        end_ns: PosixNanos(VALID_END_NS),
    }
}

fn support_mapping() -> SupportMapping {
    SupportMapping {
        mapping_id: "supmap:m0:dfw-yard-gate:v1".to_owned(),
        purpose: PURPOSE_ROUTING.to_owned(),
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
                geo_node_id: NODE_SHORT_UNQUAL.to_owned(),
                geo_artifact_id: "geo:m0:dfw-bounded:v1".to_owned(),
            },
            SupportMappingEntry {
                support_id: "support:dest:gate-truck-01".to_owned(),
                role: "Destination".to_owned(),
                geo_node_id: NODE_GATE.to_owned(),
                geo_artifact_id: "geo:m0:dfw-bounded:v1".to_owned(),
            },
        ],
        require_disjoint_supports: true,
    }
}

fn make_lane(id: &str, from: &str, to: &str, dist_m: u128, legal_valid: HalfOpenIntervalWire) -> DirectedLane {
    let w = valid_window();
    DirectedLane {
        id: id.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        metrics: LaneQuantityRefs {
            distance_m: ExactU128(dist_m),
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

fn make_short_unqualified_lane() -> DirectedLane {
    let id = "lane-unqual-short-to-gate";
    let w = valid_window();
    DirectedLane {
        id: id.to_owned(),
        from: NODE_SHORT_UNQUAL.to_owned(),
        to: NODE_GATE.to_owned(),
        metrics: LaneQuantityRefs {
            distance_m: ExactU128(180),
            elevation_delta_mm: ExactI128(400),
        },
        physical: ScopedLaneCertificate {
            scope: scope("physical", id, NODE_SHORT_UNQUAL, NODE_GATE, "unpaved_shortcut"),
            state: CertificateState::VerifiedTrue {
                witness: "wit:phys:shortcut-track".to_owned(),
                valid: w,
            },
        },
        legal: vec![
            ScopedLaneCertificate {
                scope: scope("legal", id, NODE_SHORT_UNQUAL, NODE_GATE, "bridge_posting_80k"),
                state: CertificateState::VerifiedFalse {
                    witness: "wit:legal:culvert-posted-26k".to_owned(),
                    rule: "RULE-POSTED-CULVERT-26K".to_owned(),
                    valid: w,
                    reason: "culvert posted at 26,000 lb".to_owned(),
                },
            },
            ScopedLaneCertificate {
                scope: scope("legal", id, NODE_SHORT_UNQUAL, NODE_GATE, "rail_crossing_clearance"),
                state: CertificateState::NotApplicable {
                    witness: "wit:legal:no-rail-crossing-shortcut".to_owned(),
                    rule: "RULE-TX-NO-GRADE-CROSSING-V1".to_owned(),
                    valid: w,
                },
            },
        ],
        eligible: vec![ScopedLaneCertificate {
            scope: scope("eligible", id, NODE_SHORT_UNQUAL, NODE_GATE, "dot_approved_source_gate"),
            state: CertificateState::UnknownUnchecked {
                missing: vec!["txdot_source_approval_for_unqual_origin".to_owned()],
            },
        }],
        operable: vec![ScopedLaneCertificate {
            scope: scope("operable", id, NODE_SHORT_UNQUAL, NODE_GATE, "scale_house_gate_hours"),
            state: CertificateState::UnknownUnchecked {
                missing: vec!["no_certified_scale_on_shortcut".to_owned()],
            },
        }],
    }
}

fn package_case(
    purpose: &str,
    crs_h: CrsRef,
    crs_v: Option<VerticalDatumRef>,
    geoid: Option<WireDigest>,
    lanes: Vec<DirectedLane>,
) -> Result<(ExchangeManifest, Vec<u8>), VerifyFailure> {
    let art = CompiledGeoArtifact {
        schema: GEO_ARTIFACT_SCHEMA_V1.to_owned(),
        manifest: blake3_bytes(b"manifest-self-ref-placeholder"),
        support_map: "supmap:m0:dfw-yard-gate:v1".to_owned(),
        producer: GeoProducerRef {
            producer_id: "fquarry-oracles::geo_m0_compiler@0.1.0".to_owned(),
            software_version: "fquarry-oracles=0.1.0;proj=9.4.1;gdal=3.9.2;pdal=2.7.2".to_owned(),
            tool_digest: blake3_bytes(b"fquarry-oracles:geo-m0:proj-9.4.1:gdal-3.9.2"),
            transform_options: "nad83_tx_nc_ftus_to_meters_exact_mm".to_owned(),
            region_of_applicability: "US-TX-DFW-SYNTHETIC-BOUNDED-M0".to_owned(),
            raw_source_lineage: vec![blake3_bytes(b"synthetic-dfw-yard-gate-topology-m0")],
            acquired_at_ns: PosixNanos(VALID_START_NS),
            synthetic: true,
        },
        crs_horizontal: crs_h,
        crs_vertical: crs_v,
        geoid_grid: geoid,
        transform_digest: blake3_bytes(b"proj:nad83-tx-nc-navd88-geoid18"),
        valid: valid_window(),
        error_budget: GeoErrorBudgetRef {
            horizontal_tol_mm: ExactU128(500),
            vertical_tol_mm: ExactU128(150),
            basis: "synthetic_m0_bounded_error_budget".to_owned(),
        },
        nodes: vec![
            GeoNode {
                id: NODE_YARD.to_owned(),
                role: "Origin".to_owned(),
                label: "DFW Synthetic Limestone Yard 01".to_owned(),
            },
            GeoNode {
                id: NODE_SHORT_UNQUAL.to_owned(),
                role: "Origin".to_owned(),
                label: "Shorter Unqualified Borrow Pit Origin".to_owned(),
            },
            GeoNode {
                id: NODE_GATE.to_owned(),
                role: "Destination".to_owned(),
                label: "Certified Truck Scale Gate 01".to_owned(),
            },
        ],
        lanes,
        surveys: Vec::new(),
    };
    let bytes = art
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.to_string() })?;
    let manifest = ExchangeManifest {
        schema: fquarry_wire::exchange::EXCHANGE_SCHEMA_V1.to_owned(),
        bytes: ExactU128(bytes.len() as u128),
        body: blake3_bytes(&bytes),
        purpose: purpose.to_owned(),
        cut: GATE_GEO_04_M0_CUT.to_owned(),
        parent: ExpectedParent::Genesis,
        producer: "fquarry-oracles::geo_m0_compiler@0.1.0".to_owned(),
        source_access: "synthetic.m0.bounded".to_owned(),
        body_encoding: BodyEncoding::CanonicalJson,
    };
    Ok((manifest, bytes))
}

pub fn gate_geo_04_m0_roster_digest() -> WireDigest {
    blake3_wire_digest(b"GATE-GEO-04:M0:P1,N1,N2,N3,N4")
}

/// Built-in deterministic read-only rerun for `GATE-GEO-04` M0 (`BD-052`).
pub fn rerun_gate_geo_04_m0_v1(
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
    if mode != Some("gate-geo-04-m0-v1") || cut != Some(GATE_GEO_04_M0_CUT) {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {mode:?} --cut {cut:?}"),
        });
    }
    let expected = gate_geo_04_m0_roster_digest();
    let mut roster_matches = 0usize;
    for inp in inputs {
        if inp.name == "gate_geo_04_roster" {
            if inp.digest != expected {
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: "mismatched `gate_geo_04_roster` pinned input digest".into(),
                });
            }
            roster_matches += 1;
        }
    }
    if roster_matches != 1 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("expected exactly 1 `gate_geo_04_roster` input, got {roster_matches}"),
        });
    }

    let supmap = support_mapping();
    let qctx = GeoQueryContext {
        expected_purpose: PURPOSE_ROUTING,
        expected_from: NODE_YARD,
        expected_to: NODE_GATE,
        cut_ns: PosixNanos(CUT_NS),
        budget: VERIFY_BUDGET,
    };
    let good_crs = CrsRef {
        code: "EPSG:2276".to_owned(),
        datum: "NAD83".to_owned(),
    };
    let good_vert = Some(VerticalDatumRef {
        code: "NAVD88".to_owned(),
        realization: "GEOID18".to_owned(),
    });
    let good_geoid = Some(blake3_bytes(b"us_noaa_g2018u0.tif"));

    // P1: 1/1 qualified connection, shorter unqualified origin excluded!
    let (m_p1, b_p1) = package_case(
        PURPOSE_ROUTING,
        good_crs.clone(),
        good_vert.clone(),
        good_geoid.clone(),
        vec![
            make_lane("lane-yard-to-gate", NODE_YARD, NODE_GATE, 420, valid_window()),
            make_short_unqualified_lane(),
        ],
    )?;
    let show_p1 = geo_show(&m_p1, &b_p1, &qctx, required_predicates)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.to_string() })?;
    let explain_p1 = geo_explain(&m_p1, &b_p1, &qctx, required_predicates)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.to_string() })?;
    let verify_p1 = geo_verify(&m_p1, &b_p1, &supmap, &qctx, required_predicates)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.to_string() })?;
    if verify_p1.qualified_lanes != vec!["lane-yard-to-gate".to_owned()]
        || explain_p1.excluded_lanes.len() != 1
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "P1 failed to admit exactly 1/1 qualified lane and exclude shorter unqualified origin".into(),
        });
    }

    // N1: Wrong datum -> FQUARRY-REF-130 (exit 3).
    let (m_n1, b_n1) = package_case(
        PURPOSE_ROUTING,
        CrsRef {
            code: "EPSG:3857".to_owned(),
            datum: "WGS84_SPHERICAL_MERCATOR".to_owned(),
        },
        Some(VerticalDatumRef {
            code: "NGVD29".to_owned(),
            realization: "LEGACY".to_owned(),
        }),
        None,
        vec![make_lane("lane-yard-to-gate", NODE_YARD, NODE_GATE, 420, valid_window())],
    )?;
    let Err(n1_err) = geo_verify(&m_n1, &b_n1, &supmap, &qctx, required_predicates) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N1 (wrong datum) unexpectedly succeeded".into(),
        });
    };
    if n1_err.refusal_code != FQUARRY_REF_130 || n1_err.exit_code != 3 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N1 expected REF-130 exit 3, got {n1_err}"),
        });
    }

    // N2: Reversed direction (valid digest) -> FQUARRY-REF-207 (exit 8).
    let (m_n2, b_n2) = package_case(
        PURPOSE_ROUTING,
        good_crs.clone(),
        good_vert.clone(),
        good_geoid.clone(),
        vec![make_lane("lane-reversed", NODE_GATE, NODE_YARD, 420, valid_window())],
    )?;
    let Err(n2_err) = geo_verify(&m_n2, &b_n2, &supmap, &qctx, required_predicates) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N2 (reversed direction) unexpectedly succeeded".into(),
        });
    };
    if n2_err.refusal_code != FQUARRY_REF_207 || n2_err.exit_code != 8 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N2 expected REF-207 exit 8, got {n2_err}"),
        });
    }

    // N3: Wrong purpose (valid digest) -> FQUARRY-REF-207 (exit 8).
    let (m_n3, b_n3) = package_case(
        PURPOSE_WRONG,
        good_crs.clone(),
        good_vert.clone(),
        good_geoid.clone(),
        vec![make_lane("lane-yard-to-gate", NODE_YARD, NODE_GATE, 420, valid_window())],
    )?;
    let Err(n3_err) = geo_verify(&m_n3, &b_n3, &supmap, &qctx, required_predicates) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N3 (wrong purpose) unexpectedly succeeded".into(),
        });
    };
    if n3_err.refusal_code != FQUARRY_REF_207 || n3_err.exit_code != 8 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N3 expected REF-207 exit 8, got {n3_err}"),
        });
    }

    // N4: Well-formed stale restriction -> FQUARRY-REF-206 (exit 4).
    let stale_valid = HalfOpenIntervalWire {
        start_ns: PosixNanos(VALID_START_NS),
        end_ns: PosixNanos(STALE_END_NS),
    };
    let (m_n4, b_n4) = package_case(
        PURPOSE_ROUTING,
        good_crs,
        good_vert,
        good_geoid,
        vec![
            make_lane("lane-yard-to-gate", NODE_YARD, NODE_GATE, 420, stale_valid),
            make_short_unqualified_lane(),
        ],
    )?;
    let Err(n4_err) = geo_verify(&m_n4, &b_n4, &supmap, &qctx, required_predicates) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N4 (stale restriction) unexpectedly succeeded".into(),
        });
    };
    if n4_err.refusal_code != FQUARRY_REF_206 || n4_err.exit_code != 4 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N4 expected REF-206 exit 4, got {n4_err}"),
        });
    }

    let p1_jcs = to_jcs_bytes(&(&show_p1, &explain_p1, &verify_p1), VERIFY_BUDGET)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.to_string() })?;
    let neg_jcs = to_jcs_bytes(&(&n1_err, &n2_err, &n3_err, &n4_err), VERIFY_BUDGET)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.to_string() })?;

    Ok(vec![
        OutputDigest {
            name: "gate_geo_04_p1_positive".into(),
            digest: blake3_wire_digest(&p1_jcs),
        },
        OutputDigest {
            name: "gate_geo_04_n1_n4_negatives".into(),
            digest: blake3_wire_digest(&neg_jcs),
        },
    ])
}
