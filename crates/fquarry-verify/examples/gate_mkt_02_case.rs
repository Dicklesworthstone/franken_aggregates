#![forbid(unsafe_code)]
//! Runs one step of GATE-MKT-02 for `tests/e2e/bd-021.11.sh`: a `ka-agg-01` or `ka-agg-03` case, or
//! `mutated-controls`. An example, so that `fquarry-verify` keeps its single registered verb.

mod battery_case;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use battery_case::StepOutput;
use fquarry_verify::known_answers::mkt::{
    GATE_MKT_02_CUT, MktRefusal, load_roster_from_dir, run_case, run_mutated_controls,
};
use serde_json::json;

fn run_step(fixtures: &Path, step_id: &str, cut: &str) -> Result<Option<StepOutput>, MktRefusal> {
    let by_step: BTreeMap<_, _> = load_roster_from_dir(fixtures)?
        .into_iter()
        .map(|fixture| (fixture.step_id.clone(), fixture))
        .collect();
    if step_id == "mutated-controls" {
        let res = run_mutated_controls(&by_step, cut)?;
        let summary = json!({
            "step_id": step_id,
            "cut": res.cut,
            "control_step_ids": res.control_step_ids,
            "output_digest": res.output_digest.as_str(),
        });
        return Ok(Some((res.canonical_output_json, summary)));
    }
    let Some(fixture) = by_step.get(step_id) else {
        return Ok(None);
    };
    let res = run_case(fixture, cut, Some(&by_step))?;
    let summary = json!({
        "case_id": res.case_id,
        "step_id": res.step_id,
        "cut": res.cut,
        "refusal_code": res.refusal_code,
        "refusal_exit": res.refusal_exit,
        "summary_fields": res.summary_fields,
        "output_digest": res.output_digest.as_str(),
    });
    Ok(Some((res.canonical_output_json, summary)))
}

fn main() -> ExitCode {
    battery_case::run(GATE_MKT_02_CUT, |fixtures, step_id, cut| {
        run_step(fixtures, step_id, cut).map_err(|e| (e.exit_code, e.to_string()))
    })
}
