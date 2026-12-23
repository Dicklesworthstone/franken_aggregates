#![forbid(unsafe_code)]
//! Runs one step of GATE-TALLY-01 for `tests/e2e/bd-021.06.sh`: a `tally-*` fixture, the simulation of `tally-05` or a
//! `neg-*` or `foil-*` control. An example, so that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::tally::{
    GATE_TALLY_01_CONTROLS, GATE_TALLY_01_CUT, GATE_TALLY_01_STEP_IDS, TallyRefusal, run_case,
    run_control,
};
use fquarry_wire::canonical::to_jcs_bytes;
use serde_json::{Value, json};

const SIMULATION: &str = "tally-05-boundary-mc-replication";

fn run_step(fixtures: &Path, step_id: &str, cut: &str) -> Result<Option<StepOutput>, TallyRefusal> {
    if cut != GATE_TALLY_01_CUT {
        return Ok(None);
    }
    let report: Value = if step_id == SIMULATION {
        json!(run_case(fixtures, "tally-05")?.mc_replication)
    } else if GATE_TALLY_01_STEP_IDS.contains(&step_id) {
        json!(run_case(fixtures, step_id)?)
    } else if GATE_TALLY_01_CONTROLS.contains(&step_id) {
        json!(run_control(fixtures, step_id)?)
    } else {
        return Ok(None);
    };
    let bytes = to_jcs_bytes(&report, VERIFY_BUDGET).expect("a report has a canonical form");
    let canonical = String::from_utf8(bytes).expect("canonical JSON is UTF-8");
    Ok(Some((canonical, report)))
}

fn main() -> ExitCode {
    battery_case::run(GATE_TALLY_01_CUT, |fixtures, step_id, cut| {
        run_step(fixtures, step_id, cut).map_err(|e| (e.exit_code, e.to_string()))
    })
}
