//! The shipped `fquarry` under test, for the case programs of its gates.
//!
//! A folder holds the programs of a run, each with its `<program>.build.json`. A command runs in a process of its own
//! without any environment, as the runtime starts every worker. Its answer has to be one line of canonical JSON that
//! the strict decoder of `fquarry-wire` takes, with the exit code of the process in it.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use fquarry_runtime::intake::ExecutionControl;
use fquarry_runtime::supervise::SupervisionOutcome;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::decode_envelope_strict;
use serde_json::Value;

use crate::pins::{Pins, ended, read, sha256};

const PROGRAM: &str = "fquarry";

pub struct Shipped(Pins);

impl Shipped {
    /// The folder `dir`, if each of `programs` in it is the one that its build record names.
    pub fn open(tree: PathBuf, dir: PathBuf, programs: &[&str]) -> Result<Self, String> {
        for program in programs {
            let record: Value =
                serde_json::from_slice(&read(&dir.join(format!("{program}.build.json")))?)
                    .map_err(|e| format!("{program}.build.json: {e}"))?;
            let digest = sha256(&read(&dir.join(program))?)?;
            if record["program_sha256"] != digest.as_str() {
                return Err(format!(
                    "`{program}` is {digest}, which is not the recorded program"
                ));
            }
        }
        Ok(Self(Pins::new(tree, dir)))
    }

    /// Run a program of the folder in `folder`: its exit code, and what it wrote to stdout and to stderr.
    pub fn output(
        &self,
        program: &str,
        folder: &Path,
        words: &[String],
    ) -> Result<(i32, Vec<u8>, Vec<u8>), String> {
        let argv: Vec<&str> = words.iter().map(String::as_str).collect();
        let failed = |why: String| format!("`{program} {}`: {why}", argv.join(" "));
        let outcome = self
            .0
            .start(program, &argv, folder, &ExecutionControl::default())
            .map_err(|e| failed(format!("{e:?}")))?;
        let (SupervisionOutcome::Completed { stderr, .. }
        | SupervisionOutcome::Interrupted { stderr, .. }) = &outcome;
        let stderr = stderr.clone();
        let (exit, stdout) = ended(outcome).map_err(failed)?;
        Ok((exit, stdout, stderr))
    }

    /// Run a program of the folder in `folder`: its exit code and the one line that it wrote.
    pub fn line(
        &self,
        program: &str,
        folder: &Path,
        words: &[String],
    ) -> Result<(i32, Vec<u8>), String> {
        let (exit, stdout, _) = self.output(program, folder, words)?;
        let line =
            one_line(&stdout).map_err(|why| format!("`{program} {}`: {why}", words.join(" ")))?;
        Ok((exit, line.to_vec()))
    }

    /// The answer of `fquarry` to a command.
    pub fn answer(&self, folder: &Path, words: &[String]) -> Result<Value, String> {
        let (exit, line) = self.line(PROGRAM, folder, words)?;
        envelope(exit, &line).map_err(|why| format!("`{PROGRAM} {}`: {why}", words.join(" ")))
    }

    /// Overwrite the journal frame at the head of a sound cell.
    pub fn damage(&self, folder: &Path, cell: &Path) -> Result<(), String> {
        let verify = ["ledger", "verify", "--cell", &cell.to_string_lossy()].map(str::to_owned);
        let sound = self.answer(folder, &verify)?;
        let head = sound["data"]["head"]["digest"]
            .as_str()
            .ok_or("the sound cell has no head")?;
        let frame = cell.join("cell/objects").join(head);
        OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&frame)
            .and_then(|mut file| file.write_all(b"damaged"))
            .map_err(|e| format!("{}: {e}", frame.display()))
    }
}

/// The one line in `stdout`, without its end.
pub fn one_line(stdout: &[u8]) -> Result<&[u8], String> {
    match stdout.strip_suffix(b"\n") {
        Some(line) if !line.contains(&b'\n') => Ok(line),
        _ => Err("stdout is not one line".into()),
    }
}

/// The line that `fquarry` wrote before it ended with `exit`, if that is an answer.
pub fn envelope(exit: i32, line: &[u8]) -> Result<Value, String> {
    let (_, canonical) =
        decode_envelope_strict::<Value>(line, DecodeBudget::standard()).map_err(|e| e.message)?;
    if canonical != line {
        return Err("the answer is not in its canonical form".into());
    }
    let answer: Value = serde_json::from_slice(line).map_err(|e| e.to_string())?;
    if answer["exit"] != exit {
        return Err(format!("ended with {exit} and says {}", answer["exit"]));
    }
    Ok(answer)
}

/// The code of the refusal or of the first warning.
pub fn code(answer: &Value) -> Option<&str> {
    [&answer["refusal"]["code"], &answer["warnings"][0]["code"]]
        .into_iter()
        .find_map(Value::as_str)
}

/// The words of the first command that an answer suggests, after the name of the program.
pub fn suggested(answer: &Value) -> Vec<String> {
    let argv: Vec<String> =
        serde_json::from_value(answer["next_actions"][0]["argv"].clone()).unwrap_or_default();
    match argv.split_first() {
        Some((program, words)) if program == PROGRAM => words.to_vec(),
        _ => Vec::new(),
    }
}

/// `text` with `from`, which must occur exactly once, replaced.
pub fn replace(text: &str, from: &str, to: &str) -> Result<String, String> {
    match text.matches(from).count() {
        1 => Ok(text.replace(from, to)),
        found => Err(format!("`{from}` occurs {found} times")),
    }
}

/// Words of a `cases.toml`, with the paths of this run: `@` is the file with the input and `%` the folder of the cell.
pub fn fill<'a>(
    words: impl IntoIterator<Item = &'a str>,
    cell: &Path,
    input: &Path,
) -> Vec<String> {
    let fill = |word: &str| match word {
        "@" => input.to_string_lossy().into_owned(),
        word => word.replace('%', &cell.to_string_lossy()),
    };
    words.into_iter().map(fill).collect()
}
