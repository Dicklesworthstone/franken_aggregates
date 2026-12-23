#![forbid(unsafe_code)]
//! Runs one step of GATE-LOGI-02 for `tests/e2e/bd-021.13.sh`: a family, `f01-signed-balances` to
//! `f12-unbounded`, or `mutated-controls`. An example, so that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::known_answers::logi_int::{
    GATE_LOGI_02_CUT, LogiIntRefusal, load_roster_from_dir, load_rounding_adversary_from_dir,
    run_case, run_mutated_controls,
};
use serde_json::Value;

fn run_step(
    fixtures: &Path,
    step_id: &str,
    cut: &str,
) -> Result<Option<StepOutput>, LogiIntRefusal> {
    let by_step: BTreeMap<_, _> = load_roster_from_dir(fixtures)?
        .into_iter()
        .map(|fixture| (fixture.step_id.clone(), fixture))
        .collect();
    let (canonical, digest) = if step_id == "mutated-controls" {
        let adversary = load_rounding_adversary_from_dir(fixtures)?;
        let res = run_mutated_controls(&by_step, &adversary, cut)?;
        (res.canonical_output_json, res.output_digest)
    } else {
        let Some(fixture) = by_step.get(step_id) else {
            return Ok(None);
        };
        let res = run_case(fixture, cut)?;
        (res.canonical_output_json, res.output_digest)
    };
    let mut summary: Value = serde_json::from_str(&canonical).expect("canonical output is JSON");
    summary["output_digest"] = Value::from(digest.as_str());
    Ok(Some((canonical, summary)))
}

fn main() -> ExitCode {
    battery_case::run(GATE_LOGI_02_CUT, |fixtures, step_id, cut| {
        run_step(fixtures, step_id, cut).map_err(|e| (e.exit_code, e.to_string()))
    })
}
