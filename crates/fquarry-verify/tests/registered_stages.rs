//! The verifier's rerun of a battery must give the digests that the battery's `stage.json` registers (BD-068.02).
//!
//! `derive_stages.py` writes `stage.json` from the fixtures' hand-derived or oracle answers and uses no product code,
//! so these tests compare the product with an independent answer. They do not show that the fixtures are right.

use fquarry_verify::exploits::runner;
use fquarry_verify::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use fquarry_verify::gates::steplog_verify::compute_roster_digest;
use fquarry_verify::gates::trust_root::StageRegistration;
use fquarry_verify::gates::verdict::{OperatingCharacteristic, VerifyFailure};
use fquarry_verify::known_answers::{
    acct, blake3_wire_digest, blast, cap, dep, disp, geo_m0, haul, int_num, logi, logi_int, mkt,
    plant, tally, twin, wall,
};
use fquarry_wire::WireDigest;
use serde_json::{Map, Value, json};

type Rerun = fn(&[PinnedInput], &[String]) -> Result<Vec<OutputDigest>, VerifyFailure>;

struct Battery {
    stage_file: &'static str,
    inputs: fn() -> Vec<PinnedInput>,
    controls: fn() -> WireDigest,
    rerun: Rerun,
}

macro_rules! battery {
    ($folder:literal, $inputs:expr, $controls:expr, $rerun:expr) => {
        Battery {
            stage_file: include_str!(concat!(
                "../fixtures/known_answers/",
                $folder,
                "/stage.json"
            )),
            inputs: $inputs,
            controls: $controls,
            rerun: $rerun,
        }
    };
}

const BATTERIES: &[Battery] = &[
    battery!(
        "gate-acct-01",
        acct::gate_acct_01_pinned_inputs,
        acct::gate_acct_01_mutated_controls_digest,
        acct::rerun_gate_acct_01_v1
    ),
    battery!(
        "gate-blast-01",
        blast::gate_blast_01_pinned_inputs,
        blast::gate_blast_01_mutated_controls_digest,
        blast::rerun_gate_blast_01_v1
    ),
    battery!(
        "gate-cap-01",
        cap::gate_cap_01_pinned_inputs,
        cap::gate_cap_01_mutated_controls_digest,
        cap::rerun_gate_cap_01_v1
    ),
    battery!(
        "gate-dep-01",
        dep::gate_dep_01_pinned_inputs,
        dep::gate_dep_01_mutated_controls_digest,
        dep::rerun_gate_dep_01_v1
    ),
    battery!(
        "gate-disp-01",
        disp::gate_disp_01_pinned_inputs,
        disp::gate_disp_01_control_roster_digest,
        disp::rerun_gate_disp_01_v1
    ),
    battery!(
        "gate-geo-04",
        geo_m0::gate_geo_04_m0_pinned_inputs,
        geo_m0::gate_geo_04_m0_mutated_controls_digest,
        geo_m0::rerun_gate_geo_04_m0_v1
    ),
    battery!(
        "gate-gym-03",
        runner::gate_gym_03_m0_pinned_inputs,
        runner::gate_gym_03_m0_mutated_controls_digest,
        runner::rerun_gate_gym_03_m0_v1
    ),
    battery!(
        "gate-haul-01",
        haul::gate_haul_01_pinned_inputs,
        haul::gate_haul_01_mutated_controls_digest,
        haul::rerun_gate_haul_01_v1
    ),
    battery!(
        "gate-logi-01",
        logi::gate_logi_01_pinned_inputs,
        logi::gate_logi_01_mutated_controls_digest,
        logi::rerun_gate_logi_01_v1
    ),
    battery!(
        "gate-logi-02",
        logi_int::gate_logi_02_pinned_inputs,
        logi_int::gate_logi_02_mutated_controls_digest,
        logi_int::rerun_gate_logi_02_v1
    ),
    battery!(
        "gate-mkt-02",
        mkt::gate_mkt_02_pinned_inputs,
        mkt::gate_mkt_02_mutated_controls_digest,
        mkt::rerun_gate_mkt_02_v1
    ),
    battery!(
        "gate-plant-01",
        plant::gate_plant_01_pinned_inputs,
        plant::gate_plant_01_mutated_controls_digest,
        plant::rerun_gate_plant_01_v1
    ),
    battery!(
        "gate-tally-01",
        tally::gate_tally_01_pinned_inputs,
        tally::gate_tally_01_mutated_controls_digest,
        tally::rerun_gate_tally_01_v1
    ),
    battery!(
        "gate-twin-01",
        twin::gate_twin_01_pinned_inputs,
        twin::gate_twin_01_mutated_controls_digest,
        twin::rerun_gate_twin_01_v1
    ),
    battery!(
        "gate-wall-01",
        wall::gate_wall_01_pinned_inputs,
        wall::gate_wall_01_mutated_controls_digest,
        wall::rerun_gate_wall_01_v1
    ),
    battery!(
        "int-num-001",
        int_num::int_num_001_pinned_inputs,
        int_num::int_num_001_mutated_controls_digest,
        int_num::rerun_int_num_001_v1
    ),
];

/// The stage as a trust root holds it. The keys that a measured runner fills in get placeholders.
fn registration(battery: &Battery) -> (Value, StageRegistration) {
    let file: Value = serde_json::from_str(battery.stage_file).expect("stage file");
    let mut stage = file["registration"].clone();
    let unset = json!(blake3_wire_digest(b"filled in by a measured runner"));
    stage["registered_stage"] = unset.clone();
    stage["runner_digest"] = unset;
    stage["allowed_runner_kinds"] = json!([]);
    stage["allowed_runner_hosts"] = json!([]);
    let stage = serde_json::from_value(stage).expect("stage registration");
    (file, stage)
}

fn registered_argv(stage: &StageRegistration) -> Vec<String> {
    stage
        .allowed_args
        .iter()
        .flat_map(|rule| [rule.flag.clone(), rule.allowed_values[0].clone()])
        .collect()
}

#[test]
fn every_rerun_gives_the_registered_digests() {
    for battery in BATTERIES {
        let (_, stage) = registration(battery);
        let gate = stage.gate.as_str();
        let outputs =
            (battery.rerun)(&(battery.inputs)(), &registered_argv(&stage)).expect("rerun");
        assert_eq!(outputs, stage.expected_outputs, "{gate}");

        let steps: Vec<&str> = stage
            .expected_steps
            .iter()
            .map(|s| s.step.as_str())
            .collect();
        let named: Vec<&str> = outputs.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(steps, named, "{gate}: one output for each step, in order");
    }
}

#[test]
fn every_stage_names_the_batterys_fixtures_roster_and_controls() {
    for battery in BATTERIES {
        let (file, stage) = registration(battery);
        let gate = stage.gate.as_str();
        let mut fixtures: Map<String, Value> = (battery.inputs)()
            .into_iter()
            .map(|input| (input.name, json!(input.provenance)))
            .collect();
        // What the derivation reads besides the fixtures. The rerun needs none of it.
        let review_scripts: &[&str] = match gate {
            "GATE-PLANT-01" => &[
                "r2-source-cut",
                "b2-refuters",
                "x5-b2-audit",
                "b1-whiten-circuit-test",
            ],
            "GATE-TWIN-01" => &["b6-twin-refuters", "x6-twin-cross-exam"],
            _ => &[],
        };
        for source in review_scripts.iter().copied().chain(["oracle"]) {
            let known = fixtures.insert(source.into(), json!(FixtureProvenance::ProtocolControl));
            assert!(known.is_none(), "{gate}: {source} is a fixture");
        }
        assert_eq!(file["input_provenance"], Value::Object(fixtures), "{gate}");

        let OperatingCharacteristic::Deterministic {
            expected_roster,
            mutated_controls,
        } = &stage.operating_characteristic
        else {
            panic!("{gate} is not a deterministic battery");
        };
        let roster = compute_roster_digest(&stage.expected_roster, VERIFY_BUDGET).expect("roster");
        assert_eq!(expected_roster, &roster, "{gate}");
        assert_eq!(mutated_controls, &(battery.controls)(), "{gate}");
    }
}
