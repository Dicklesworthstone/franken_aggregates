#![forbid(unsafe_code)]
//! Runs one step of GATE-GYM-03 at M0 for `tests/e2e/bd-023.sh`: a probe (`PX-AGG-01` to `PX-AGG-21`), `suite`, or a
//! control. An example, so that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::exploits::runner::step_answer;
use fquarry_verify::exploits::{GATE_GYM_03_M0_CUT, PxRoster};
use fquarry_verify::known_answers::blake3_wire_digest;
use serde_json::json;

fn run_step(fixtures: &Path, step_id: &str, cut: &str) -> Result<Option<StepOutput>, (u8, String)> {
    let path = fixtures.join("px-roster.json");
    let raw =
        std::fs::read(&path).map_err(|e| (5, format!("cannot read `{}`: {e}", path.display())))?;
    let roster = PxRoster::parse(&raw).map_err(|e| (8, e))?;
    let answer = step_answer(&roster, &blake3_wire_digest(&raw), step_id, cut);
    let Some(answer) = answer.map_err(|e| (8, e))? else {
        return Ok(None);
    };
    // The step log copies these fields. They are null for a step that is not one probe.
    let probe = answer.outcome.as_ref();
    let summary = json!({
        "case_id": step_id,
        "detector": probe.map(|probe| probe.detector),
        "applicability": probe.map(|probe| probe.applicability),
        "escaped": probe.map(|probe| probe.escaped),
        "positive_control_fired": probe.map(|probe| probe.positive_control_fired),
    });
    match answer.refused {
        None => Ok(Some((answer.canonical, summary))),
        // `battery_case` prints the answer to a refused step on stderr and nothing on stdout.
        Some(exit) => {
            println!("{summary}");
            Err((exit, answer.canonical))
        }
    }
}

fn main() -> ExitCode {
    battery_case::run(GATE_GYM_03_M0_CUT, run_step)
}
