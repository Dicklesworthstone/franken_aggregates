#![forbid(unsafe_code)]
//! Runs one step of GATE-WALL-01 for `tests/e2e/bd-022.sh`: a fixture (`W01` to `W16`, `P1` to `P4`, `C1` to `C4`) or a
//! control (`M01` to `M10`). An example, so that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::known_answers::wall::{
    FROZEN_WALL_FIXTURE_FILES, GATE_WALL_01_CUT, GATE_WALL_01_MUTATED_CONTROL_IDS, case_answer,
    control_answer, load_wall_fixture_from_dir,
};

fn run_step(fixtures: &Path, step_id: &str, cut: &str) -> Result<Option<StepOutput>, String> {
    let answer = if GATE_WALL_01_MUTATED_CONTROL_IDS.contains(&step_id) {
        control_answer(step_id, cut)?
    } else if FROZEN_WALL_FIXTURE_FILES
        .iter()
        .any(|(id, ..)| *id == step_id)
    {
        let (fixture, digest) = load_wall_fixture_from_dir(fixtures, step_id)?;
        case_answer(&fixture, &digest, cut)?
    } else {
        return Ok(None);
    };
    let summary = serde_json::from_str(&answer).map_err(|e| e.to_string())?;
    Ok(Some((answer, summary)))
}

fn main() -> ExitCode {
    battery_case::run(GATE_WALL_01_CUT, |fixtures, step_id, cut| {
        run_step(fixtures, step_id, cut).map_err(|e| (8, e))
    })
}
