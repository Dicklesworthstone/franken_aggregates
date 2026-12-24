#![forbid(unsafe_code)]
//! BD-021: its fifteen batteries again, all from one build, for `tests/e2e/lib/battery.sh` and for the verifier's
//! rerun.
//!
//! `xtask::external_case` describes the common options. `--pins` is the folder with the pinned `frankensim` and with
//! `fquarry-oracles` of this build, `--rows` the one with the adopted TxDOT tables, and the case programs of BD-021.07,
//! .08 and .15 lie beside this one. What each battery must answer is in its own `stage.json` in the exported commit.
//!
//! - `bd-021.NN`: the whole battery runs, and it gives every registered answer in the registered order. A difference
//!   refuses with FQUARRY-REF-233, exit 8, and names the battery and the cases;
//! - `known-answers`: each known answer has one battery that owns it and one registered case there;
//! - `neg-…`: a battery is missing, there twice, or registers another answer.

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::plan_evidence::assemble::{AssemblyInputs, assemble_plan_evidence_bundle};
use fquarry_verify::plan_evidence::{
    KnownAnswerArtifactRef, PlanEvidenceBundle, PlanEvidenceError, REQUIRED_M0_ANSWERS,
    reproduce_battery, require_m0_answers,
};
use serde_json::{Map, Value, json};
use xtask::canonical::canonical_json_digest;
use xtask::external_case::{self, Cases, Finding, Options};

mod rerun;
use rerun::programs;

const FIRST: &str = "BD-021.01";
const LAST: &str = "BD-021.15";

struct Combined {
    tree: PathBuf,
    runner_kind: String,
    runner_host: String,
    pins: String,
    rows: String,
}

impl Combined {
    /// What the exported commit registers for each battery. The build and the archives of GATE-VERIFY-04 are not here.
    fn registered(&self) -> Result<PlanEvidenceBundle, String> {
        assemble_plan_evidence_bundle(&self.tree, &AssemblyInputs::default())
            .map_err(|e| e.to_string())
    }

    fn battery(&self, name: &str) -> Result<Finding, String> {
        let bundle = self.registered()?;
        let runner = [self.runner_kind.as_str(), &self.runner_host];
        let programs = programs(name, &self.tree, runner, &self.pins, &self.rows)?;
        Ok(match reproduce_battery(&bundle, name, &programs) {
            Ok(run) => {
                let found = format!("{} answers, {}", run.output_count, run.outputs_digest);
                done(found, true, json!(run))
            }
            Err(refusal) => refused(&refusal, false),
        })
    }

    fn known_answers(&self) -> Result<Finding, String> {
        let bundle = self.registered()?;
        if let Err(refusal) = require_m0_answers(&bundle) {
            return Ok(refused(&refusal, false));
        }
        let batteries: Vec<&KnownAnswerArtifactRef> = children(&bundle).collect();
        let mut table = Map::new();
        for (answer, owner, case) in REQUIRED_M0_ANSWERS {
            for battery in batteries.iter().filter(|each| each.battery_id == owner) {
                for output in battery.expected_outputs.iter().filter(|o| o.name == case) {
                    if table
                        .insert(answer.to_owned(), json!([owner, case, output.digest]))
                        .is_some()
                    {
                        return Err(format!("{answer} has two answers"));
                    }
                }
            }
        }
        let every: usize = batteries.iter().map(|b| b.expected_outputs.len()).sum();
        let found = format!(
            "{} known answers among {every} answers of {} batteries, {}",
            table.len(),
            batteries.len(),
            canonical_json_digest(&table)?
        );
        Ok(done(found, true, json!(table)))
    }

    /// The registered answers with one change that `spoil` makes must not pass `check`.
    fn control(
        &self,
        spoil: impl FnOnce(&mut Vec<KnownAnswerArtifactRef>),
        check: impl Fn(&PlanEvidenceBundle) -> Result<(), PlanEvidenceError>,
    ) -> Result<Finding, String> {
        let mut bundle = self.registered()?;
        let before = check(&bundle).is_ok();
        spoil(&mut bundle.known_answers);
        Ok(match check(&bundle) {
            Ok(()) => done("accepted".into(), false, Value::Null),
            Err(refusal) => refused(&refusal, before),
        })
    }
}

fn children(bundle: &PlanEvidenceBundle) -> impl Iterator<Item = &KnownAnswerArtifactRef> {
    let of_bd_021 = |each: &&KnownAnswerArtifactRef| each.battery_id.starts_with("BD-021.");
    bundle.known_answers.iter().filter(of_bd_021)
}

fn done(found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found,
        holds,
        report,
    }
}

fn refused(refusal: &PlanEvidenceError, holds: bool) -> Finding {
    let found = match refusal {
        PlanEvidenceError::Incomplete(what) => what.clone(),
        PlanEvidenceError::BatteryOutputMismatch {
            battery_id,
            differing,
        } => format!("{battery_id}: {}", differing.join(", ")),
        other => other.to_string(),
    };
    Finding {
        exit_code: 8,
        refusal_code: Some(refusal.refusal_code().to_owned()),
        found,
        holds,
        report: json!({ "why": refusal.to_string() }),
    }
}

impl Cases for Combined {
    const MODE: &'static str = "bd-021-combined-m0-v1";

    fn names(&self) -> Vec<String> {
        let batteries = (1..=15).map(|number| format!("bd-021.{number:02}"));
        let others = [
            "known-answers",
            "neg-missing-battery",
            "neg-doubled-battery",
            "neg-altered-answer",
        ];
        batteries.chain(others.map(String::from)).collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        match case {
            "known-answers" => self.known_answers(),
            "neg-missing-battery" => self.control(
                |answers| answers.retain(|each| each.battery_id != LAST),
                require_m0_answers,
            ),
            "neg-doubled-battery" => self.control(
                |answers| answers.push(answers[0].clone()),
                require_m0_answers,
            ),
            "neg-altered-answer" => self.control(
                |answers| {
                    for each in answers.iter_mut().filter(|each| each.battery_id == FIRST) {
                        each.expected_outputs[0].digest = blake3_wire_digest(b"another answer");
                    }
                },
                |bundle| reproduce_battery(bundle, FIRST, &Default::default()).map(drop),
            ),
            _ => self.battery(&case.to_uppercase()),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins", "--rows"], |mut options: Options| {
        let rows = options.own.pop().expect("one value for each flag");
        let pins = options.own.pop().expect("one value for each flag");
        Combined {
            tree: options.tree,
            runner_kind: options.runner_kind,
            runner_host: options.runner_host,
            pins,
            rows,
        }
    })
}
