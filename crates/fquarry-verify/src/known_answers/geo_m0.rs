//! `GATE-GEO-04` at M0 (BD-052): one small compiled geography, read by a reader that has no GIS code (`INV-GEO-2`).
//!
//! `fquarry-oracles::geo_m0` compiled the five `FMT-GEO-1` exchanges in `fixtures/known_answers/gate-geo-04/` from
//! synthetic survey points. `fquarry_wire::exchange::geo` reads them here: `P1` connects the yard to its truck gate and
//! leaves out a shorter origin without approvals, and `N1` to `N4` are refused. Each control changes one thing in one
//! of them. `N1` to `N4` with their only defect repaired must qualify, so a reader that refuses everything fails too.

use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::ExchangeManifest;
use fquarry_wire::exchange::geo::{
    CertificateState, CompiledGeoArtifact, DirectedLane, GeoQueryContext, LaneCertificateScopeRef,
    ScopedLaneCertificate, SupportMapping, geo_explain, geo_manifest_context_digest_for, geo_show,
    geo_verify,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::{blake3_wire_digest, require_pinned_inputs};

pub const GATE_GEO_04_M0_CUT: &str = "cut.m0.gate_geo_04.v1";
const MODE: &str = "gate-geo-04-m0-v1";

/// The question that the case answers: what may go from this yard to this gate, for this use, at this time?
const PURPOSE: &str = "firm_supply.yard_to_truck_gate.v1";
const YARD: &str = "yard-dfw-01";
const GATE: &str = "gate-truck-01";
const READ_AT: PosixNanos = PosixNanos(1_780_000_000_000_000_000);
const VEHICLE: &str = "class8_5axle_dump_80k";
const PRODUCT: &str = "txdot_item_247_flex_base";

const BRIDGE_POSTING: &str = "bridge_posting_80k";
const SOURCE_APPROVAL: &str = "dot_approved_source_gate";
const GATE_HOURS: &str = "scale_house_gate_hours";
const RAIL_CROSSING: &str = "rail_crossing_clearance";

macro_rules! exchange_files {
    ($($name:literal),+ $(,)?) => {
        [$((
            $name,
            include_bytes!(concat!("../../fixtures/known_answers/gate-geo-04/", $name, ".json")) as &[u8],
        )),+]
    };
}

/// Each file as the producer wrote it, under its name without `.json`.
static FILES: [(&str, &[u8]); 11] = exchange_files![
    "support_mapping",
    "p1.manifest",
    "p1.body.jcs",
    "n1.manifest",
    "n1.body.jcs",
    "n2.manifest",
    "n2.body.jcs",
    "n3.manifest",
    "n3.body.jcs",
    "n4.manifest",
    "n4.body.jcs",
];

const CASES: [&str; 5] = ["P1", "N1", "N2", "N3", "N4"];

/// An exchange taken apart, and when it is read.
struct Parts {
    manifest: ExchangeManifest,
    artifact: CompiledGeoArtifact,
    mapping: SupportMapping,
    read_at: PosixNanos,
}

struct Control {
    id: &'static str,
    base: &'static str,
    change: &'static str,
    /// Whether the producer signs for the change, so that the manifest's digest is valid again.
    resealed: bool,
    /// Makes the change. The second argument is `P1`'s artifact.
    apply: fn(&mut Parts, &CompiledGeoArtifact),
}

static CONTROLS: [Control; 11] = [
    Control {
        id: "M01",
        base: "P1",
        change: "the body says one meter more than the body that the manifest digests",
        resealed: false,
        apply: |parts, _| {
            for lane in &mut parts.artifact.lanes {
                lane.metrics.distance_m = ExactU128(lane.metrics.distance_m.value() + 1);
            }
        },
    },
    Control {
        id: "M02",
        base: "N1",
        change: "compiled in P1's reference systems",
        resealed: true,
        apply: |parts, p1| {
            parts.artifact.crs_horizontal = p1.crs_horizontal.clone();
            parts.artifact.crs_vertical = p1.crs_vertical.clone();
            parts.artifact.geoid_grid = p1.geoid_grid.clone();
        },
    },
    Control {
        id: "M03",
        base: "N2",
        change: "the lane and its certificates turned around",
        resealed: true,
        apply: |parts, _| {
            for lane in &mut parts.artifact.lanes {
                std::mem::swap(&mut lane.from, &mut lane.to);
                let rise = lane.metrics.elevation_delta_mm.value();
                lane.metrics.elevation_delta_mm = ExactI128(-rise);
                for certificate in certificates(lane) {
                    let scope = &mut certificate.scope;
                    std::mem::swap(&mut scope.direction_from, &mut scope.direction_to);
                }
            }
        },
    },
    Control {
        id: "M04",
        base: "N3",
        change: "compiled for the purpose that is asked for",
        resealed: true,
        apply: |parts, _| parts.manifest.purpose = PURPOSE.to_owned(),
    },
    Control {
        id: "M05",
        base: "N4",
        change: "the bridge posting renewed until the artifact ends",
        resealed: true,
        apply: |parts, _| {
            let until = parts.artifact.valid;
            for lane in &mut parts.artifact.lanes {
                for certificate in certificates(lane) {
                    if certificate.scope.service_predicate == BRIDGE_POSTING
                        && let CertificateState::VerifiedTrue { valid, .. } = &mut certificate.state
                    {
                        valid.end_ns = until.end_ns;
                    }
                }
            }
        },
    },
    Control {
        id: "M06",
        base: "P1",
        change: "the shorter origin has every certificate that it lacked",
        resealed: true,
        apply: |parts, _| {
            let valid = parts.artifact.valid;
            for lane in &mut parts.artifact.lanes {
                for certificate in certificates(lane) {
                    if matches!(
                        certificate.state,
                        CertificateState::VerifiedFalse { .. }
                            | CertificateState::UnknownUnchecked { .. }
                    ) {
                        certificate.state = CertificateState::VerifiedTrue {
                            witness: "wit:control".to_owned(),
                            valid,
                        };
                    }
                }
            }
        },
    },
    Control {
        id: "M07",
        base: "P1",
        change: "the rail crossing is called clear, not inapplicable by a rule",
        resealed: true,
        apply: |parts, _| {
            for lane in &mut parts.artifact.lanes {
                for certificate in certificates(lane) {
                    if let CertificateState::NotApplicable { witness, valid, .. } =
                        &certificate.state
                    {
                        certificate.state = CertificateState::VerifiedTrue {
                            witness: witness.clone(),
                            valid: *valid,
                        };
                    }
                }
            }
        },
    },
    Control {
        id: "M08",
        base: "P1",
        change: "a second certificate denies the yard's bridge posting",
        resealed: true,
        apply: |parts, _| {
            let valid = parts.artifact.valid;
            for lane in &mut parts.artifact.lanes {
                if lane.from == YARD {
                    let scope = scope(lane, "legal", BRIDGE_POSTING);
                    lane.legal.push(ScopedLaneCertificate {
                        scope,
                        state: CertificateState::VerifiedFalse {
                            witness: "wit:control".to_owned(),
                            rule: "RULE-CONTROL".to_owned(),
                            valid,
                            reason: "posted at 40,000 lb".to_owned(),
                        },
                    });
                }
            }
        },
    },
    Control {
        id: "M09",
        base: "P1",
        change: "the sources are approved for another product",
        resealed: true,
        apply: |parts, _| {
            for lane in &mut parts.artifact.lanes {
                for certificate in &mut lane.eligible {
                    certificate.scope.product_use = "concrete_coarse_aggregate".to_owned();
                }
            }
        },
    },
    Control {
        id: "M10",
        base: "P1",
        change: "read at the instant its validity ends",
        resealed: true,
        apply: |parts, _| parts.read_at = parts.artifact.valid.end_ns,
    },
    Control {
        id: "M11",
        base: "P1",
        change: "the mapping calls the truck gate an origin",
        resealed: true,
        apply: |parts, _| {
            for entry in &mut parts.mapping.entries {
                if entry.geo_node_id == GATE {
                    entry.role = "Origin".to_owned();
                }
            }
        },
    },
];

fn certificates(lane: &mut DirectedLane) -> impl Iterator<Item = &mut ScopedLaneCertificate> {
    std::iter::once(&mut lane.physical)
        .chain(&mut lane.legal)
        .chain(&mut lane.eligible)
        .chain(&mut lane.operable)
}

fn scope(lane: &DirectedLane, kind: &str, predicate: &str) -> LaneCertificateScopeRef {
    LaneCertificateScopeRef {
        predicate_kind: kind.to_owned(),
        route_id: lane.id.clone(),
        direction_from: lane.from.clone(),
        direction_to: lane.to.clone(),
        vehicle_class: VEHICLE.to_owned(),
        product_use: PRODUCT.to_owned(),
        service_predicate: predicate.to_owned(),
    }
}

/// What firm supply over a lane needs besides a passable road, and whether it applies to a lane by truck alone.
fn required_predicates(lane: &DirectedLane) -> Vec<(LaneCertificateScopeRef, bool)> {
    vec![
        (scope(lane, "legal", BRIDGE_POSTING), true),
        (scope(lane, "eligible", SOURCE_APPROVAL), true),
        (scope(lane, "operable", GATE_HOURS), true),
        (scope(lane, "legal", RAIL_CROSSING), false),
    ]
}

/// A lane as the artifact claims it, each certificate as `predicate:state`, and whether the reader admits it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaneAnswer {
    pub lane_id: String,
    pub from: String,
    pub to: String,
    pub distance_m: ExactU128,
    pub elevation_delta_mm: ExactI128,
    pub physical: Vec<String>,
    pub legal: Vec<String>,
    pub eligible: Vec<String>,
    pub operable: Vec<String>,
    pub firm_supply: bool,
}

/// What a control changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Changed {
    pub base: &'static str,
    pub change: &'static str,
}

/// What the reader says about one exchange. `lanes` is empty if the body is not the one that the manifest digests.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GeoAnswer {
    pub step: String,
    pub cut: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control: Option<Changed>,
    pub artifact_digest: WireDigest,
    pub producer: String,
    pub purpose: String,
    pub lanes: Vec<LaneAnswer>,
    pub qualified_lanes: Vec<String>,
    pub excluded_lanes: Vec<String>,
    pub refusal_code: Option<String>,
    pub exit_code: u8,
    pub next_actions: Vec<String>,
}

impl GeoAnswer {
    pub fn canonical(&self) -> Result<String, String> {
        let bytes = to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.to_string())?;
        String::from_utf8(bytes).map_err(|e| e.to_string())
    }
}

fn read(
    manifest: &ExchangeManifest,
    body: &[u8],
    mapping: &SupportMapping,
    read_at: PosixNanos,
    (step, cut, control): (&str, &str, Option<Changed>),
) -> GeoAnswer {
    let question = GeoQueryContext {
        expected_purpose: PURPOSE,
        expected_from: YARD,
        expected_to: GATE,
        cut_ns: read_at,
        budget: VERIFY_BUDGET,
    };
    let verdict = geo_verify(manifest, body, mapping, &question, required_predicates);
    let shown = geo_show(manifest, body, &question, required_predicates);
    let explained = geo_explain(manifest, body, &question, required_predicates);

    let claimed = if blake3_wire_digest(body) == manifest.body {
        CompiledGeoArtifact::decode_strict(body, VERIFY_BUDGET)
            .map(|artifact| artifact.lanes)
            .unwrap_or_default()
    } else {
        vec![]
    };
    let admitted = |lane: &DirectedLane| {
        verdict.is_ok()
            && shown.as_ref().is_ok_and(|report| {
                let mut states = report.lane_states.iter();
                states.any(|state| state.lane_id == lane.id && state.firm_supply_admitted)
            })
    };
    let states = |certificates: &[ScopedLaneCertificate]| -> Vec<String> {
        let words = |c: &ScopedLaneCertificate| {
            format!("{}:{}", c.scope.service_predicate, c.state.label())
        };
        certificates.iter().map(words).collect()
    };
    let lanes = claimed
        .iter()
        .map(|lane| LaneAnswer {
            lane_id: lane.id.clone(),
            from: lane.from.clone(),
            to: lane.to.clone(),
            distance_m: lane.metrics.distance_m,
            elevation_delta_mm: lane.metrics.elevation_delta_mm,
            physical: states(std::slice::from_ref(&lane.physical)),
            legal: states(&lane.legal),
            eligible: states(&lane.eligible),
            operable: states(&lane.operable),
            firm_supply: admitted(lane),
        })
        .collect();
    let excluded_lanes = match (&verdict, explained) {
        (Ok(_), Ok(report)) => report
            .excluded_lanes
            .into_iter()
            .map(|(id, _)| id)
            .collect(),
        _ => claimed.iter().map(|lane| lane.id.clone()).collect(),
    };
    let (qualified_lanes, refusal) = match verdict {
        Ok(report) => (report.qualified_lanes, None),
        Err(refusal) => (vec![], Some(refusal)),
    };
    GeoAnswer {
        step: step.to_owned(),
        cut: cut.to_owned(),
        control,
        artifact_digest: manifest.body.clone(),
        producer: manifest.producer.clone(),
        purpose: manifest.purpose.clone(),
        lanes,
        qualified_lanes,
        excluded_lanes,
        exit_code: refusal.as_ref().map_or(0, |r| r.exit_code),
        next_actions: refusal
            .as_ref()
            .map(|r| r.next_actions.clone())
            .unwrap_or_default(),
        refusal_code: refusal.map(|r| r.refusal_code),
    }
}

/// The bytes of a file by its name without `.json`.
type FileReader<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

fn decode<T: DeserializeOwned>(file: FileReader<'_>, name: &str) -> Result<T, String> {
    let raw = file(name)?;
    let (value, canonical): (T, Vec<u8>) =
        from_strict_json(&raw, VERIFY_BUDGET).map_err(|e| format!("{name}: {e}"))?;
    if canonical != raw {
        return Err(format!("{name} is not canonical RFC 8785 JSON"));
    }
    Ok(value)
}

fn answer(file: FileReader<'_>, step: &str, cut: &str) -> Result<Option<GeoAnswer>, String> {
    let manifest_of = |case: &str| -> Result<ExchangeManifest, String> {
        decode(file, &format!("{}.manifest", case.to_lowercase()))
    };
    let body_of = |case: &str| file(&format!("{}.body.jcs", case.to_lowercase()));
    let artifact_of = |case: &str| {
        CompiledGeoArtifact::decode_strict(&body_of(case)?, VERIFY_BUDGET)
            .map_err(|e| format!("{case}: {e}"))
    };
    let mapping: SupportMapping = decode(file, "support_mapping")?;
    if CASES.contains(&step) {
        let (manifest, body) = (manifest_of(step)?, body_of(step)?);
        let label = (step, cut, None);
        return Ok(Some(read(&manifest, &body, &mapping, READ_AT, label)));
    }
    let Some(control) = CONTROLS.iter().find(|control| control.id == step) else {
        return Ok(None);
    };
    let mut parts = Parts {
        manifest: manifest_of(control.base)?,
        artifact: artifact_of(control.base)?,
        mapping,
        read_at: READ_AT,
    };
    (control.apply)(&mut parts, &artifact_of("P1")?);
    if control.resealed {
        parts.artifact.manifest =
            geo_manifest_context_digest_for(&parts.manifest).map_err(|e| e.to_string())?;
    }
    let body = parts
        .artifact
        .to_canonical_jcs_bytes(VERIFY_BUDGET)
        .map_err(|e| e.to_string())?;
    if control.resealed {
        parts.manifest.bytes = ExactU128(body.len() as u128);
        parts.manifest.body = blake3_wire_digest(&body);
    }
    let changed = Changed {
        base: control.base,
        change: control.change,
    };
    let label = (step, cut, Some(changed));
    Ok(Some(read(
        &parts.manifest,
        &body,
        &parts.mapping,
        parts.read_at,
        label,
    )))
}

/// Runs one step, a case or a control, on the exchange files in `folder`. `None` if there is no such step.
pub fn answer_from_folder(
    folder: &Path,
    step: &str,
    cut: &str,
) -> Result<Option<GeoAnswer>, String> {
    let file = |name: &str| {
        let path = folder.join(format!("{name}.json"));
        fs::read(&path).map_err(|e| format!("cannot read `{}`: {e}", path.display()))
    };
    answer(&file, step, cut)
}

/// Every step in order: the five cases, then the controls.
pub fn gate_geo_04_m0_steps() -> Vec<&'static str> {
    let controls = CONTROLS.iter().map(|control| control.id);
    CASES.into_iter().chain(controls).collect()
}

pub fn gate_geo_04_m0_pinned_inputs() -> Vec<PinnedInput> {
    FILES
        .iter()
        .map(|(name, bytes)| PinnedInput {
            name: (*name).to_owned(),
            digest: blake3_wire_digest(bytes),
            provenance: FixtureProvenance::SealedGenerated,
        })
        .collect()
}

pub fn gate_geo_04_m0_mutated_controls_digest() -> WireDigest {
    let ids: Vec<&str> = CONTROLS.iter().map(|control| control.id).collect();
    let roster = to_jcs_bytes(&ids, VERIFY_BUDGET);
    blake3_wire_digest(&roster.expect("canonical control roster"))
}

/// The verifier's rerun: one digest for each step, from the exchange files built into the verifier.
pub fn rerun_gate_geo_04_m0_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    if *argv != ["--mode", MODE, "--cut", GATE_GEO_04_M0_CUT] {
        return Err(VerifyFailure::DisallowedArgument {
            arg: argv.join(" "),
        });
    }
    require_pinned_inputs(inputs, gate_geo_04_m0_pinned_inputs())?;
    let file = |name: &str| {
        let found = FILES.iter().find(|(known, _)| *known == name);
        found
            .map(|(_, bytes)| bytes.to_vec())
            .ok_or_else(|| format!("no exchange file `{name}`"))
    };
    gate_geo_04_m0_steps()
        .into_iter()
        .map(|step| {
            let canonical = answer(&file, step, GATE_GEO_04_M0_CUT)
                .and_then(|answer| {
                    answer
                        .ok_or_else(|| format!("no step `{step}`"))?
                        .canonical()
                })
                .map_err(|detail| VerifyFailure::RerunExecutionFailed { detail })?;
            Ok(OutputDigest {
                name: step.to_owned(),
                digest: blake3_wire_digest(canonical.as_bytes()),
            })
        })
        .collect()
}
