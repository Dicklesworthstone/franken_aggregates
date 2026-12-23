#![forbid(unsafe_code)]
//! Runs one step of INT-NUM-001 for `tests/e2e/bd-021.15.sh`: a fixture, part P's statement or a control. An example,
//! so that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::int_num::{
    INT_NUM_001_CONTROLS, INT_NUM_001_CUT, INT_NUM_001_STEP_IDS, IntNumRefusal,
    part_p_m0_serial_disposition, run_case, run_control,
};
use fquarry_wire::canonical::to_jcs_bytes;
use serde::Serialize;
use serde_json::json;

fn answer(report: &impl Serialize) -> Result<Option<StepOutput>, IntNumRefusal> {
    let canonical = to_jcs_bytes(report, VERIFY_BUDGET)
        .map_err(|e| IntNumRefusal::proof_failed(e.to_string()))?;
    let canonical = String::from_utf8(canonical).expect("canonical JSON is UTF-8");
    Ok(Some((canonical, json!(report))))
}

fn run_step(fixtures: &Path, step_id: &str) -> Result<Option<StepOutput>, IntNumRefusal> {
    let serial = part_p_m0_serial_disposition();
    if INT_NUM_001_STEP_IDS.contains(&step_id) {
        answer(&run_case(fixtures, step_id)?)
    } else if INT_NUM_001_CONTROLS.contains(&step_id) {
        answer(&run_control(fixtures, step_id)?)
    } else if step_id == serial.step_id {
        answer(&serial)
    } else {
        Ok(None)
    }
}

fn main() -> ExitCode {
    battery_case::run(INT_NUM_001_CUT, |fixtures, step_id, _cut| {
        run_step(fixtures, step_id).map_err(|e| (e.exit_code, e.to_string()))
    })
}
