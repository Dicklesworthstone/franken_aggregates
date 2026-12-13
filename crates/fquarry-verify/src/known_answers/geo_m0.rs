//! `BD-052` (`GATE-GEO-04` M0) independent verifier-side rerun battery.
//!
//! Uses `fquarry_wire::exchange::geo` (`FMT-GEO-1` DTOs, `SupportMapping`, and std-only reader
//! `geo_show`, `geo_explain`, `geo_verify`) with zero GIS/PROJ/GDAL/PDAL dependencies (`INV-GEO-2`)
//! and ZERO duplicated inline artifact builder code: every case (`P1`, `N1..N4`) is decoded
//! verbatim from compiled `FMT-GEO-1` exchange files produced by `fquarry-oracles::geo_m0`!
//! Verifies 1/1 positive (P1: yard -> truck gate qualified, shorter unqualified origin excluded)
//! and 4/4 artifact negatives (N1 `REF-130` exit 3, N2 `REF-207` exit 8, N3 `REF-207` exit 8,
//! N4 `REF-206` exit 4) with `next_actions = ["fquarry robot-docs refusal <code>"]` at M0.

use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::exchange::ExchangeManifest;
use fquarry_wire::exchange::geo::{
    DirectedLane, FQUARRY_REF_130, FQUARRY_REF_206, FQUARRY_REF_207, GeoQueryContext, GeoRefusal,
    LaneCertificateLog, LaneCertificateScopeRef, SupportMapping, geo_explain, geo_show, geo_verify,
};
use serde::Serialize;

use crate::gates::bundle::{OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

pub const GATE_GEO_04_ID: &str = "GATE-GEO-04";
pub const GATE_GEO_04_M0_CUT: &str = "cut.m0.gate_geo_04.v1";
pub const GATE_GEO_04_ROSTER_ID: &str = "bd-052.verify-bundle.v1";
pub const GATE_GEO_04_ROSTER_INPUT_NAME: &str = "gate_geo_04_roster";

const PURPOSE_ROUTING: &str = "firm_supply.yard_to_truck_gate.v1";
const NODE_YARD: &str = "yard-dfw-01";
const NODE_GATE: &str = "gate-truck-01";
const CUT_NS: i128 = 1_780_000_000_000_000_000;

/// Pinned `FMT-GEO-1` compiled exchange files emitted verbatim by `fquarry-oracles::geo_m0`.
const FIXTURE_SUPPORT_MAPPING: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/support_mapping.json");
const FIXTURE_P1_MANIFEST: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/p1.manifest.json");
const FIXTURE_P1_BODY: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/p1.body.jcs.json");
const FIXTURE_N1_MANIFEST: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n1.manifest.json");
const FIXTURE_N1_BODY: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n1.body.jcs.json");
const FIXTURE_N2_MANIFEST: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n2.manifest.json");
const FIXTURE_N2_BODY: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n2.body.jcs.json");
const FIXTURE_N3_MANIFEST: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n3.manifest.json");
const FIXTURE_N3_BODY: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n3.body.jcs.json");
const FIXTURE_N4_MANIFEST: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n4.manifest.json");
const FIXTURE_N4_BODY: &[u8] =
    include_bytes!("../../fixtures/known_answers/gate-geo-04/n4.body.jcs.json");

const EMBEDDED_EXCHANGE_FILES: [(&str, &[u8]); 11] = [
    ("support_mapping.json", FIXTURE_SUPPORT_MAPPING),
    ("p1.manifest.json", FIXTURE_P1_MANIFEST),
    ("p1.body.jcs.json", FIXTURE_P1_BODY),
    ("n1.manifest.json", FIXTURE_N1_MANIFEST),
    ("n1.body.jcs.json", FIXTURE_N1_BODY),
    ("n2.manifest.json", FIXTURE_N2_MANIFEST),
    ("n2.body.jcs.json", FIXTURE_N2_BODY),
    ("n3.manifest.json", FIXTURE_N3_MANIFEST),
    ("n3.body.jcs.json", FIXTURE_N3_BODY),
    ("n4.manifest.json", FIXTURE_N4_MANIFEST),
    ("n4.body.jcs.json", FIXTURE_N4_BODY),
];

fn scope(kind: &str, route_id: &str, from: &str, to: &str, pred: &str) -> LaneCertificateScopeRef {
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
            false,
        ),
    ]
}

fn m0_query_context() -> GeoQueryContext<'static> {
    GeoQueryContext {
        expected_purpose: PURPOSE_ROUTING,
        expected_from: NODE_YARD,
        expected_to: NODE_GATE,
        cut_ns: PosixNanos(CUT_NS),
        budget: VERIFY_BUDGET,
    }
}

/// BLAKE3-256 digest over all 11 compiled `FMT-GEO-1` exchange files produced by `fquarry-oracles`.
pub fn gate_geo_04_m0_roster_digest() -> WireDigest {
    let mut preimage = Vec::new();
    preimage.extend_from_slice(b"fquarry.gate_geo_04.m0.exchange_pack.v1\0");
    for (name, bytes) in EMBEDDED_EXCHANGE_FILES {
        preimage.extend_from_slice(&(name.len() as u64).to_be_bytes());
        preimage.extend_from_slice(name.as_bytes());
        preimage.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        preimage.extend_from_slice(bytes);
    }
    blake3_wire_digest(&preimage)
}

/// Compute the identical BLAKE3-256 digest over an on-disk `exchange/` directory containing all 11
/// compiled `FMT-GEO-1` files.
pub fn hash_exchange_dir(dir: &Path) -> Result<WireDigest, String> {
    let mut preimage = Vec::new();
    preimage.extend_from_slice(b"fquarry.gate_geo_04.m0.exchange_pack.v1\0");
    for (name, _) in EMBEDDED_EXCHANGE_FILES {
        let bytes = fs::read(dir.join(name))
            .map_err(|e| format!("unable to read `{}/{name}`: {e}", dir.display()))?;
        preimage.extend_from_slice(&(name.len() as u64).to_be_bytes());
        preimage.extend_from_slice(name.as_bytes());
        preimage.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        preimage.extend_from_slice(&bytes);
    }
    Ok(blake3_wire_digest(&preimage))
}

fn decode_manifest(raw: &[u8], label: &str) -> Result<ExchangeManifest, VerifyFailure> {
    let (m, canonical): (ExchangeManifest, Vec<u8>) = from_strict_json(raw, VERIFY_BUDGET)
        .map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("failed strict decode of `{label}` manifest: {e}"),
        })?;
    if canonical != raw {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("`{label}` manifest fixture is not canonical RFC 8785 JCS"),
        });
    }
    Ok(m)
}

fn decode_support_mapping(raw: &[u8]) -> Result<SupportMapping, VerifyFailure> {
    let (sm, canonical): (SupportMapping, Vec<u8>) =
        from_strict_json(raw, VERIFY_BUDGET).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("failed strict decode of support_mapping.json: {e}"),
        })?;
    if canonical != raw {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "support_mapping.json fixture is not canonical RFC 8785 JCS".into(),
        });
    }
    Ok(sm)
}

/// Structured output emitted by `read_case_from_exchange_dir` for live E2E / CLI inspection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GeoCaseReadOutput {
    pub case_id: String,
    pub inputs_digest: WireDigest,
    pub artifact_digest: WireDigest,
    pub producer_pin: String,
    pub qualified_lanes: Vec<String>,
    pub excluded_lanes: Vec<(String, String)>,
    pub lane_states: Vec<LaneCertificateLog>,
    pub refusal: Option<GeoRefusal>,
    pub exit_code: u8,
    pub next_actions: Vec<String>,
}

/// Read one compiled `FMT-GEO-1` case (`P1`, `N1`, `N2`, `N3`, or `N4`) from an on-disk
/// `exchange/` directory using the std-only `fquarry-wire::exchange::geo` reader.
pub fn read_case_from_exchange_dir(dir: &Path, case_id: &str) -> Result<GeoCaseReadOutput, String> {
    let stem = match case_id {
        "P1" | "p1" => "p1",
        "N1" | "n1" => "n1",
        "N2" | "n2" => "n2",
        "N3" | "n3" => "n3",
        "N4" | "n4" => "n4",
        other => return Err(format!("unknown GATE-GEO-04 case `{other}`")),
    };
    let inputs_digest = hash_exchange_dir(dir)?;
    let supmap_raw = fs::read(dir.join("support_mapping.json"))
        .map_err(|e| format!("read support_mapping.json: {e}"))?;
    let (supmap, _): (SupportMapping, Vec<u8>) =
        from_strict_json(&supmap_raw, VERIFY_BUDGET).map_err(|e| e.to_string())?;

    let manifest_raw = fs::read(dir.join(format!("{stem}.manifest.json")))
        .map_err(|e| format!("read {stem}.manifest.json: {e}"))?;
    let (manifest, _): (ExchangeManifest, Vec<u8>) =
        from_strict_json(&manifest_raw, VERIFY_BUDGET).map_err(|e| e.to_string())?;
    let body_raw = fs::read(dir.join(format!("{stem}.body.jcs.json")))
        .map_err(|e| format!("read {stem}.body.jcs.json: {e}"))?;

    let ctx = m0_query_context();
    let show_opt = geo_show(&manifest, &body_raw, &ctx, m0_required_predicates_for_lane).ok();
    let explain_opt = geo_explain(&manifest, &body_raw, &ctx, m0_required_predicates_for_lane).ok();

    let producer_pin = show_opt
        .as_ref()
        .map(|s| s.software_version.clone())
        .unwrap_or_else(|| manifest.producer.clone());
    let lane_states = show_opt
        .as_ref()
        .map(|s| s.lane_states.clone())
        .unwrap_or_default();
    let excluded_lanes = explain_opt
        .as_ref()
        .map(|e| e.excluded_lanes.clone())
        .unwrap_or_default();

    match geo_verify(
        &manifest,
        &body_raw,
        &supmap,
        &ctx,
        m0_required_predicates_for_lane,
    ) {
        Ok(report) => Ok(GeoCaseReadOutput {
            case_id: case_id.to_ascii_uppercase(),
            inputs_digest,
            artifact_digest: report.artifact_digest,
            producer_pin,
            qualified_lanes: report.qualified_lanes,
            excluded_lanes,
            lane_states: report.lane_states,
            refusal: None,
            exit_code: 0,
            next_actions: Vec::new(),
        }),
        Err(refusal) => Ok(GeoCaseReadOutput {
            case_id: case_id.to_ascii_uppercase(),
            inputs_digest,
            artifact_digest: manifest.body,
            producer_pin,
            qualified_lanes: Vec::new(),
            excluded_lanes,
            lane_states,
            exit_code: refusal.exit_code,
            next_actions: refusal.next_actions.clone(),
            refusal: Some(refusal),
        }),
    }
}

/// Built-in deterministic read-only rerun for `GATE-GEO-04` M0 (`BD-052`).
///
/// Decodes and verifies ONLY the compiled `FMT-GEO-1` exchange files produced by
/// `fquarry-oracles::geo_m0` (zero inline producer builders) and strictly enforces exact
/// `inputs.len() == 1` so unexpected extra `PinnedInput` entries fail closed.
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

    // Defect #9: strictly enforce exact pinned input set (reject extra unexpected inputs!).
    let expected = gate_geo_04_m0_roster_digest();
    if inputs.len() != 1
        || inputs[0].name != GATE_GEO_04_ROSTER_INPUT_NAME
        || inputs[0].digest != expected
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "expected exactly 1 pinned input `{GATE_GEO_04_ROSTER_INPUT_NAME}` matching exchange-pack digest `{expected}`, got {} input(s)",
                inputs.len()
            ),
        });
    }

    let supmap = decode_support_mapping(FIXTURE_SUPPORT_MAPPING)?;
    let qctx = m0_query_context();

    // P1: 1/1 qualified connection (420 m), shorter unqualified origin (180 m) excluded,
    // honest software_version & propagated error budget!
    let m_p1 = decode_manifest(FIXTURE_P1_MANIFEST, "p1")?;
    let show_p1 = geo_show(
        &m_p1,
        FIXTURE_P1_BODY,
        &qctx,
        m0_required_predicates_for_lane,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })?;
    let explain_p1 = geo_explain(
        &m_p1,
        FIXTURE_P1_BODY,
        &qctx,
        m0_required_predicates_for_lane,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })?;
    let verify_p1 = geo_verify(
        &m_p1,
        FIXTURE_P1_BODY,
        &supmap,
        &qctx,
        m0_required_predicates_for_lane,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })?;
    if verify_p1.qualified_lanes != vec!["lane-yard-to-gate".to_owned()]
        || explain_p1.excluded_lanes.len() != 1
        || explain_p1.excluded_lanes[0].0 != "lane-unqual-short-to-gate"
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "P1 failed to admit exactly 1/1 qualified lane and exclude shorter unqualified origin".into(),
        });
    }
    if show_p1.software_version.contains("proj=")
        || show_p1.software_version.contains("gdal=")
        || show_p1.software_version.contains("pdal=")
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "P1 software_version contains unverified GIS tool claims: `{}`",
                show_p1.software_version
            ),
        });
    }

    // N1: Wrong datum -> FQUARRY-REF-130 (exit 3).
    let m_n1 = decode_manifest(FIXTURE_N1_MANIFEST, "n1")?;
    let Err(n1_err) = geo_verify(
        &m_n1,
        FIXTURE_N1_BODY,
        &supmap,
        &qctx,
        m0_required_predicates_for_lane,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N1 (wrong datum) unexpectedly succeeded".into(),
        });
    };
    if n1_err.refusal_code != FQUARRY_REF_130
        || n1_err.exit_code != 3
        || n1_err.next_actions != vec!["fquarry robot-docs refusal FQUARRY-REF-130"]
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N1 expected REF-130 exit 3 with M0 remedy, got {n1_err:?}"),
        });
    }

    // N2: Reversed direction (valid digest) -> FQUARRY-REF-207 (exit 8).
    let m_n2 = decode_manifest(FIXTURE_N2_MANIFEST, "n2")?;
    let Err(n2_err) = geo_verify(
        &m_n2,
        FIXTURE_N2_BODY,
        &supmap,
        &qctx,
        m0_required_predicates_for_lane,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N2 (reversed direction) unexpectedly succeeded".into(),
        });
    };
    if n2_err.refusal_code != FQUARRY_REF_207
        || n2_err.exit_code != 8
        || n2_err.next_actions != vec!["fquarry robot-docs refusal FQUARRY-REF-207"]
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N2 expected REF-207 exit 8 with M0 remedy, got {n2_err:?}"),
        });
    }

    // N3: Wrong purpose (valid digest) -> FQUARRY-REF-207 (exit 8).
    let m_n3 = decode_manifest(FIXTURE_N3_MANIFEST, "n3")?;
    let Err(n3_err) = geo_verify(
        &m_n3,
        FIXTURE_N3_BODY,
        &supmap,
        &qctx,
        m0_required_predicates_for_lane,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N3 (wrong purpose) unexpectedly succeeded".into(),
        });
    };
    if n3_err.refusal_code != FQUARRY_REF_207
        || n3_err.exit_code != 8
        || n3_err.next_actions != vec!["fquarry robot-docs refusal FQUARRY-REF-207"]
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N3 expected REF-207 exit 8 with M0 remedy, got {n3_err:?}"),
        });
    }

    // N4: Well-formed stale restriction -> FQUARRY-REF-206 (exit 4).
    let m_n4 = decode_manifest(FIXTURE_N4_MANIFEST, "n4")?;
    let Err(n4_err) = geo_verify(
        &m_n4,
        FIXTURE_N4_BODY,
        &supmap,
        &qctx,
        m0_required_predicates_for_lane,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "N4 (stale restriction) unexpectedly succeeded".into(),
        });
    };
    if n4_err.refusal_code != FQUARRY_REF_206
        || n4_err.exit_code != 4
        || n4_err.next_actions != vec!["fquarry robot-docs refusal FQUARRY-REF-206"]
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("N4 expected REF-206 exit 4 with M0 remedy, got {n4_err:?}"),
        });
    }

    let p1_bytes =
        to_jcs_bytes(&(&show_p1, &explain_p1, &verify_p1), VERIFY_BUDGET).map_err(|e| {
            VerifyFailure::RerunExecutionFailed {
                detail: e.to_string(),
            }
        })?;
    let neg_bytes =
        to_jcs_bytes(&(&n1_err, &n2_err, &n3_err, &n4_err), VERIFY_BUDGET).map_err(|e| {
            VerifyFailure::RerunExecutionFailed {
                detail: e.to_string(),
            }
        })?;

    Ok(vec![
        OutputDigest {
            name: "gate_geo_04_exchange_pack".into(),
            digest: expected,
        },
        OutputDigest {
            name: "gate_geo_04_p1_positive".into(),
            digest: blake3_wire_digest(&p1_bytes),
        },
        OutputDigest {
            name: "gate_geo_04_n1_n4_negatives".into(),
            digest: blake3_wire_digest(&neg_bytes),
        },
    ])
}
