//! The command line that the `gate_*_case` examples share: run one step of a battery and save its output.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;

/// A step's canonical output bytes and a summary of them.
pub type StepOutput = (String, Value);

/// Runs `--fixtures <dir> [--cut <cut>] [--output <file>] case|control <step-id>`.
///
/// `--output` saves the canonical output bytes, so that the step logger can digest them itself. What the step must
/// answer is in the gate's `stage.json`, not here. `run_step` gives `None` for an unknown step, and an exit code and a
/// message for a refusal. A gate that registers a step as refused gives the step's answer as that message.
pub fn run(
    default_cut: &str,
    run_step: impl Fn(&Path, &str, &str) -> Result<Option<StepOutput>, (u8, String)>,
) -> ExitCode {
    let fail = |code: u8, message: &str| {
        eprintln!("{message}");
        ExitCode::from(code)
    };
    let usage = "usage: --fixtures <dir> [--cut <cut>] [--output <file>] case|control <step-id>";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (options, step_id) = match args.as_slice() {
        [options @ .., command, step_id] if command == "case" || command == "control" => {
            (options, step_id)
        }
        _ => return fail(2, usage),
    };
    let mut fixtures: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut cut = default_cut;
    for option in options.chunks(2) {
        match option {
            [flag, value] if flag == "--fixtures" => fixtures = Some(PathBuf::from(value)),
            [flag, value] if flag == "--output" => output = Some(PathBuf::from(value)),
            [flag, value] if flag == "--cut" => cut = value,
            _ => return fail(2, usage),
        }
    }
    let Some(fixtures) = fixtures else {
        return fail(2, usage);
    };

    let result = match run_step(&fixtures, step_id, cut) {
        Ok(Some(answer)) => Ok(answer),
        Ok(None) => return fail(2, &format!("unknown step `{step_id}`")),
        Err(refusal) => Err(refusal),
    };
    let (Ok((canonical, _)) | Err((_, canonical))) = &result;
    if let Some(path) = output
        && let Err(e) = std::fs::write(&path, canonical)
    {
        return fail(5, &format!("cannot write `{}`: {e}", path.display()));
    }
    match result {
        Ok((_, summary)) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        // A registered refusal has an answer, which belongs on stdout like any other.
        Err((code, answer)) if answer.starts_with('{') => {
            println!("{answer}");
            ExitCode::from(code)
        }
        Err((code, message)) => fail(code, &message),
    }
}
