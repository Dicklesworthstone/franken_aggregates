#![forbid(unsafe_code)]
//! Runs one step of GATE-GEO-04 at M0 for `tests/e2e/bd-052.sh`: an exchange (`P1`, `N1` to `N4`) or a control (`M01`
//! to `M11`). It ends with the reader's own exit: 0, 3, 4 or 8. An example, so that `fquarry-verify` keeps its single
//! registered verb.

mod battery_case;

use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::known_answers::geo_m0::{GATE_GEO_04_M0_CUT, answer_from_folder};

fn run_step(fixtures: &Path, step_id: &str, cut: &str) -> Result<Option<StepOutput>, (u8, String)> {
    let failed = |message: String| (5, message);
    let Some(answer) = answer_from_folder(fixtures, step_id, cut).map_err(failed)? else {
        return Ok(None);
    };
    let canonical = answer.canonical().map_err(failed)?;
    if answer.exit_code != 0 {
        // `battery_case` prints a refused answer on stderr only, and the step log copies its fields from stdout.
        println!("{canonical}");
        return Err((answer.exit_code, canonical));
    }
    let summary = serde_json::from_str(&canonical).map_err(|e| failed(e.to_string()))?;
    Ok(Some((canonical, summary)))
}

fn main() -> ExitCode {
    battery_case::run(GATE_GEO_04_M0_CUT, run_step)
}
