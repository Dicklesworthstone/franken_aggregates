#![forbid(unsafe_code)]
//! Runs one step of GATE-DEP-01 for `tests/e2e/bd-021.03.sh`: a `dep-*` fixture or a `neg-*` control. An example, so
//! that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::known_answers::dep::{
    DepRefusal, GATE_DEP_01_CUT, GATE_DEP_01_NEGATIVE_CONTROL_IDS, load_roster_from_dir, run_case,
    run_negative_control,
};
use serde_json::json;

fn run_step(fixtures: &Path, step_id: &str, cut: &str) -> Result<Option<StepOutput>, DepRefusal> {
    let roster = load_roster_from_dir(fixtures)?;
    if GATE_DEP_01_NEGATIVE_CONTROL_IDS.contains(&step_id) {
        let report = run_negative_control(&roster, step_id, cut)?;
        return Ok(Some((report.canonical_payload.clone(), json!(report))));
    }
    let Some(fixture) = roster.iter().find(|fixture| fixture.step_id == step_id) else {
        return Ok(None);
    };
    let report = run_case(fixture, cut)?;
    Ok(Some((report.canonical_payload.clone(), json!(report))))
}

fn main() -> ExitCode {
    battery_case::run(GATE_DEP_01_CUT, |fixtures, step_id, cut| {
        run_step(fixtures, step_id, cut).map_err(|e| (e.exit_code, e.to_string()))
    })
}
