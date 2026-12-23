//! GATE-GEO-04 at M0 (BD-052): what the reader says about the compiled exchanges, and what the rerun refuses.

use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::PinnedInput;
use fquarry_verify::gates::verdict::VerifyFailure;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::geo_m0::{
    GATE_GEO_04_M0_CUT, GeoAnswer, answer_from_folder, gate_geo_04_m0_pinned_inputs,
    gate_geo_04_m0_steps, rerun_gate_geo_04_m0_v1,
};
use tempfile::tempdir;

fn repo_root() -> PathBuf {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    crates.and_then(Path::parent).expect("repo root").to_owned()
}

fn fixtures() -> PathBuf {
    repo_root().join("crates/fquarry-verify/fixtures/known_answers/gate-geo-04")
}

fn answer(step: &str) -> GeoAnswer {
    answer_from_folder(&fixtures(), step, GATE_GEO_04_M0_CUT)
        .expect("readable fixtures")
        .expect("a registered step")
}

fn argv() -> Vec<String> {
    ["--mode", "gate-geo-04-m0-v1", "--cut", GATE_GEO_04_M0_CUT]
        .map(String::from)
        .to_vec()
}

const YARD_LANE: &str = "lane-yard-to-gate";
const SHORT_LANE: &str = "lane-unqual-short-to-gate";

/// The outcomes of plan §10.7, and for each control the outcome that its change calls for.
#[test]
fn each_exchange_is_admitted_or_refused_as_the_plan_says() {
    // Step, exit, refusal code, qualified lanes.
    let expected: [(&str, u8, Option<&str>, &[&str]); 16] = [
        ("P1", 0, None, &[YARD_LANE]),
        ("N1", 3, Some("FQUARRY-REF-130"), &[]),
        ("N2", 8, Some("FQUARRY-REF-207"), &[]),
        ("N3", 8, Some("FQUARRY-REF-207"), &[]),
        ("N4", 4, Some("FQUARRY-REF-206"), &[]),
        ("M01", 8, Some("FQUARRY-REF-207"), &[]),
        ("M02", 0, None, &[YARD_LANE]),
        ("M03", 0, None, &["lane-gate-to-yard-reversed"]),
        ("M04", 0, None, &[YARD_LANE]),
        ("M05", 0, None, &[YARD_LANE]),
        ("M06", 0, None, &[YARD_LANE, SHORT_LANE]),
        ("M07", 4, Some("FQUARRY-REF-206"), &[]),
        ("M08", 8, Some("FQUARRY-REF-207"), &[]),
        ("M09", 4, Some("FQUARRY-REF-206"), &[]),
        ("M10", 4, Some("FQUARRY-REF-206"), &[]),
        ("M11", 8, Some("FQUARRY-REF-207"), &[]),
    ];
    let steps: Vec<&str> = expected.iter().map(|(step, ..)| *step).collect();
    assert_eq!(gate_geo_04_m0_steps(), steps);
    for (step, exit, code, qualified) in expected {
        let says = answer(step);
        assert_eq!(says.exit_code, exit, "{step}");
        assert_eq!(says.refusal_code.as_deref(), code, "{step}");
        assert_eq!(says.qualified_lanes, qualified, "{step}");
        let remedy = code.map(|code| format!("fquarry robot-docs refusal {code}"));
        assert_eq!(says.next_actions, Vec::from_iter(remedy), "{step}");
        for lane in &says.lanes {
            let admitted = qualified.contains(&lane.lane_id.as_str());
            assert_eq!(lane.firm_supply, admitted, "{step} {}", lane.lane_id);
            let excluded = says.excluded_lanes.contains(&lane.lane_id);
            assert_eq!(excluded, !admitted, "{step} {}", lane.lane_id);
        }
    }
}

#[test]
fn the_shorter_origin_is_left_out_and_every_certificate_state_is_shown() {
    let says = answer("P1");
    assert_eq!(says.excluded_lanes, [SHORT_LANE]);
    let [yard, short] = &says.lanes[..] else {
        panic!("P1 has two lanes: {says:?}");
    };
    assert!(short.distance_m.value() < yard.distance_m.value());
    assert_eq!(yard.physical, ["paved_haul_road_12ft:VerifiedTrue"]);
    let rail = "rail_crossing_clearance:NotApplicable";
    assert_eq!(yard.legal, ["bridge_posting_80k:VerifiedTrue", rail]);
    assert_eq!(yard.eligible, ["dot_approved_source_gate:VerifiedTrue"]);
    assert_eq!(yard.operable, ["scale_house_gate_hours:VerifiedTrue"]);
    assert_eq!(short.physical, ["unpaved_shortcut:VerifiedTrue"]);
    assert_eq!(short.legal, ["bridge_posting_80k:VerifiedFalse", rail]);
    assert_eq!(
        short.eligible,
        ["dot_approved_source_gate:UnknownUnchecked"]
    );
    assert_eq!(short.operable, ["scale_house_gate_hours:UnknownUnchecked"]);
    // A refused exchange still shows what it claims, and none of it is admitted.
    for step in ["N1", "N2", "N3", "N4"] {
        assert_eq!(answer(step).lanes.len(), 1, "{step}");
    }
}

#[test]
fn a_changed_file_is_refused_and_a_missing_file_is_an_error() {
    let folder = tempdir().expect("temporary folder");
    for file in fs::read_dir(fixtures()).expect("fixtures") {
        let file = file.expect("fixture");
        fs::copy(file.path(), folder.path().join(file.file_name())).expect("copy");
    }
    let body = folder.path().join("p1.body.jcs.json");
    let mut bytes = fs::read(&body).expect("body");
    let last = bytes.len() - 2;
    bytes[last] ^= 0x01;
    fs::write(&body, bytes).expect("changed body");
    let says = answer_from_folder(folder.path(), "P1", GATE_GEO_04_M0_CUT)
        .expect("readable")
        .expect("a step");
    assert_eq!(says.exit_code, 8);
    assert_eq!(says.refusal_code.as_deref(), Some("FQUARRY-REF-207"));
    assert!(says.lanes.is_empty() && says.qualified_lanes.is_empty());

    fs::rename(&body, folder.path().join("elsewhere")).expect("move the body away");
    assert!(answer_from_folder(folder.path(), "P1", GATE_GEO_04_M0_CUT).is_err());
}

#[test]
fn the_rerun_needs_every_exchange_file_and_its_own_arguments() {
    let pinned = gate_geo_04_m0_pinned_inputs();
    let outputs = rerun_gate_geo_04_m0_v1(&pinned, &argv()).expect("rerun");
    assert_eq!(outputs.len(), gate_geo_04_m0_steps().len());

    for left_out in 0..pinned.len() {
        let mut fewer = pinned.clone();
        let name = fewer.remove(left_out).name;
        assert!(rerun_gate_geo_04_m0_v1(&fewer, &argv()).is_err(), "{name}");
        fewer.push(PinnedInput {
            digest: blake3_wire_digest(b"another file"),
            ..pinned[left_out].clone()
        });
        assert!(rerun_gate_geo_04_m0_v1(&fewer, &argv()).is_err(), "{name}");
    }

    let mut other_cut = argv();
    other_cut[3] = "cut.m0.another".to_owned();
    let twice = [argv(), argv()].concat();
    for wrong in [vec![], argv()[..2].to_vec(), other_cut, twice] {
        assert!(matches!(
            rerun_gate_geo_04_m0_v1(&pinned, &wrong),
            Err(VerifyFailure::DisallowedArgument { .. })
        ));
    }
}

fn definitions(root: &Path, needle: &str) -> Vec<PathBuf> {
    let mut hits = Vec::new();
    let mut stack = vec![root.join("crates"), root.join("oracle/crates")];
    while let Some(folder) = stack.pop() {
        for entry in fs::read_dir(&folder).expect("source folder") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "tests") {
                    stack.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs")
                && fs::read_to_string(&path).is_ok_and(|text| text.contains(needle))
            {
                hits.push(path);
            }
        }
    }
    hits
}

#[test]
fn each_geography_type_is_defined_once() {
    for needle in [
        "pub struct SupportSpec",
        "pub enum SupportRole",
        "pub struct SupportMapping ",
        "pub struct CompiledGeoArtifact",
        "pub struct DirectedLane",
        "pub struct ScopedLaneCertificate",
        "pub enum CertificateState",
    ] {
        let found = definitions(&repo_root(), needle);
        assert_eq!(found.len(), 1, "`{needle}` is defined in {found:?}");
    }
    // `fquarry_core::ids` makes this one with its macro for identifiers.
    for needle in ["struct GeoArtifactId", "type GeoArtifactId"] {
        let found = definitions(&repo_root(), needle);
        assert!(found.is_empty(), "`{needle}` is defined in {found:?}");
    }
}
