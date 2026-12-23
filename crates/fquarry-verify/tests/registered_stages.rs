//! The verifier's rerun of a battery must give the digests that the battery's `stage.json` registers (BD-068.02).
//!
//! `derive_stages.py` writes `stage.json` from the fixtures' hand-derived or oracle answers and uses no product code, so
//! these tests compare the product with an independent answer. They do not show that the fixtures themselves are right.

use fquarry_verify::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use fquarry_verify::gates::steplog_verify::compute_roster_digest;
use fquarry_verify::gates::trust_root::StageRegistration;
use fquarry_verify::gates::verdict::{OperatingCharacteristic, VerifyFailure};
use fquarry_verify::known_answers::{acct, blake3_wire_digest, cap, logi};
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
        "gate-cap-01",
        cap::gate_cap_01_pinned_inputs,
        cap::gate_cap_01_mutated_controls_digest,
        cap::rerun_gate_cap_01_v1
    ),
    battery!(
        "gate-logi-01",
        logi::gate_logi_01_pinned_inputs,
        logi::gate_logi_01_mutated_controls_digest,
        logi::rerun_gate_logi_01_v1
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
        fixtures.insert(
            "oracle".to_string(),
            json!(FixtureProvenance::ProtocolControl),
        );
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
