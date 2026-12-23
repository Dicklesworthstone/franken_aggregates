#![forbid(unsafe_code)]
//! GATE-SURF-01 M0 (BD-024.02, BD-024.03) on the shipped `fquarry`, for `tests/e2e/lib/battery.sh` and for the
//! verifier's rerun.
//!
//! `--pins` is a folder with that program and with `remedy-rules`, the example `gate_surf_02_case` of `fquarry-cli`,
//! which `tests/e2e/bd-024.03.sh` makes. `xtask::external_case` describes the other options. The commands and what each
//! field means are in `gate-surf-01/cases.toml`; the answers are not there, and this program does not know them.

#[allow(
    dead_code,
    reason = "this gate starts no pinned program of another repository"
)]
mod pins;
mod shipped;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, ExitCode, Stdio};

use fquarry_core::refusal::RefusalCode;
use pins::read;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use shipped::{Shipped, code, fill, replace, suggested};
use tempfile::TempDir;
use xtask::canonical::to_canonical_json_bytes;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-surf-01/cases.toml";
/// Its scenario and its reservation make the cell.
const CELL: &str = "crates/fquarry-verify/fixtures/known_answers/gate-surf-02/cases.toml";
const PROGRAM: &str = "fquarry";
const LIBRARY: &str = "remedy-rules";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    inputs: BTreeMap<String, String>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    name: String,
    #[serde(default)]
    cell: bool,
    #[serde(default)]
    damaged: bool,
    #[serde(default)]
    refused: bool,
    /// Whose view the step takes; without a word, that of the person who runs the program.
    #[serde(default = "scoped_read")]
    grant: String,
    #[serde(default)]
    runs: Vec<Run>,
    #[serde(default)]
    library: Vec<Value>,
    #[serde(default)]
    completions: Vec<String>,
}

fn scoped_read() -> String {
    "ScopedRead".to_owned()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    words: String,
    input: Option<String>,
    #[serde(default)]
    change: Vec<[String; 2]>,
    #[serde(default)]
    show: Vec<String>,
    each: Option<String>,
    #[serde(default)]
    once: bool,
    #[serde(default)]
    same: bool,
    #[serde(default)]
    unheard: bool,
}

/// What `gate-surf-02/cases.toml` says about a cell.
#[derive(Deserialize)]
struct CellGiven {
    inputs: BTreeMap<String, String>,
    before: BTreeMap<String, Command>,
}

#[derive(Deserialize)]
struct Command {
    route: String,
    options: Vec<String>,
    input: String,
}

/// What a completion file offers after each beginning of a command.
type Offered = BTreeMap<String, Vec<String>>;

struct Surf {
    shipped: Shipped,
    /// The path of `fquarry`, for a run without a reader.
    program: PathBuf,
    tree: PathBuf,
    given: Given,
    before: BTreeMap<String, Command>,
    /// The answer of `fquarry capabilities`.
    capabilities: Value,
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn toml_file<T: DeserializeOwned>(tree: &Path, name: &str) -> Result<T, String> {
    let given = String::from_utf8(read(&tree.join(name))?).map_err(text)?;
    toml::from_str(&given).map_err(|e| format!("{name}: {e}"))
}

/// Every file below `folder` with its content. A folder that is not there has none.
fn files(folder: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let mut found = BTreeMap::new();
    if !folder.exists() {
        return Ok(found);
    }
    for entry in fs::read_dir(folder).map_err(text)? {
        let path = entry.map_err(text)?.path();
        if path.is_dir() {
            found.extend(files(&path)?);
        } else {
            found.insert(path.clone(), read(&path)?);
        }
    }
    Ok(found)
}

impl Surf {
    fn open(mut options: Options) -> Result<Self, String> {
        let dir = PathBuf::from(options.own.remove(0));
        let mut given: Given = toml_file(&options.tree, GIVEN)?;
        let cell: CellGiven = toml_file(&options.tree, CELL)?;
        given.inputs.extend(cell.inputs);
        let program = dir.join(PROGRAM);
        let shipped = Shipped::open(options.tree.clone(), dir, &[PROGRAM, LIBRARY])?;
        let folder = TempDir::new().map_err(text)?;
        let capabilities = shipped.answer(folder.path(), &["capabilities".to_owned()])?;
        Ok(Self {
            shipped,
            program,
            tree: options.tree,
            given,
            before: cell.before,
            capabilities,
        })
    }

    /// The registry row of each command and alias that the program says it has.
    fn verbs(&self) -> BTreeMap<&str, &Value> {
        let rows = self.capabilities["data"]["verbs"].as_array();
        rows.into_iter()
            .flatten()
            .flat_map(|row| {
                let aliases = row["aliases"].as_array().into_iter().flatten();
                aliases
                    .chain([&row["command"]])
                    .filter_map(Value::as_str)
                    .map(move |path| (path, row))
            })
            .collect()
    }

    /// The rows of the list `each`, one command for each.
    fn rows(&self, each: &str, step: &Step, folder: &Path) -> Result<Vec<String>, String> {
        let refusals = || RefusalCode::ALL.iter().map(|code| code.spec());
        Ok(match each {
            "verbs" => self.verbs().into_keys().map(str::to_owned).collect(),
            "refusals" => refusals().map(|row| row.code_str.to_owned()).collect(),
            "remedies" => refusals()
                .filter(|row| row.remedy_min_milestone.as_str() == "M0")
                .map(|row| row.remedy.trim_start_matches("fquarry ").to_owned())
                .collect(),
            "tour" => {
                let tour = ["robot-docs", "tour"].map(str::to_owned);
                let tour = self.shipped.answer(folder, &tour)?;
                let steps: Vec<Vec<String>> =
                    serde_json::from_value(tour["data"]["steps"].clone()).map_err(text)?;
                steps.iter().map(|argv| argv[1..].join(" ")).collect()
            }
            "completions" => {
                let file = step.completions.first().ok_or("no completion file")?;
                self.offered_flags(&self.offered(file)?.1)?
            }
            other => return Err(format!("no list `{other}`")),
        })
    }

    /// The first line that names a registry, and what the file offers.
    fn offered(&self, file: &str) -> Result<(String, Offered), String> {
        let script = String::from_utf8(read(&self.tree.join(file))?).map_err(text)?;
        let header = script
            .lines()
            .filter_map(|line| line.strip_prefix("# "))
            .find(|line| line.starts_with("Milestone: "))
            .ok_or_else(|| format!("{file} names no registry"))?;
        let mut offered = Offered::new();
        for line in script.lines().map(str::trim) {
            let Some((path, action)) = line
                .strip_prefix('"')
                .and_then(|line| line.split_once("\") "))
            else {
                continue;
            };
            let bash = || {
                let words = action.strip_prefix("COMPREPLY=( $(compgen -W \"")?;
                words.strip_suffix("\" -- \"$cur\") ) ;;")
            };
            let words = action
                .strip_prefix("compadd -- ")
                .and_then(|words| words.strip_suffix(" ;;"))
                .or_else(bash)
                .ok_or_else(|| format!("{file}: `{line}`"))?;
            let mut words: Vec<String> = words.split(' ').map(str::to_owned).collect();
            words.sort();
            if offered.insert(path.to_owned(), words).is_some() {
                return Err(format!("{file} has `{path}` twice"));
            }
        }
        Ok((header.to_owned(), offered))
    }

    /// Every offered flag after its command, with a value where it takes one.
    fn offered_flags(&self, offered: &Offered) -> Result<Vec<String>, String> {
        let verbs = self.verbs();
        let mut commands = Vec::new();
        for (path, words) in offered {
            for word in words {
                let Some(name) = word.strip_prefix("--") else {
                    continue;
                };
                if ["help", "json"].contains(&name) {
                    continue;
                }
                let row = verbs.get(path.as_str());
                let row = row.ok_or_else(|| format!("`{path}` is not a command"))?;
                let named = |option: &&Value| {
                    let aliases = option["aliases"].as_array().into_iter().flatten();
                    aliases.chain([&option["name"]]).any(|each| each == name)
                };
                let option = row["options"].as_array().into_iter().flatten().find(named);
                let value = option.map(|option| {
                    let first = option["values"][0]["value"].as_str().unwrap_or("x");
                    format!(" {first}")
                });
                commands.push(format!("{path} {word}{}", value.unwrap_or_default()));
            }
        }
        Ok(commands)
    }

    /// Run one command, which gets a file with `input` where it has an `@`.
    fn ask(&self, words: &str, input: &str, folder: &Path) -> Result<Value, String> {
        let file = folder.join("input.json");
        fs::write(&file, input).map_err(text)?;
        let words = fill(words.split_whitespace(), &folder.join("cell"), &file);
        self.shipped.answer(folder, &words)
    }

    /// The exit of a command without an input whose answer goes into a pipe that nobody reads.
    fn unheard(&self, words: &str, folder: &Path) -> Result<i32, String> {
        let argv = fill(words.split_whitespace(), &folder.join("cell"), folder);
        let (reader, answer) = std::io::pipe().map_err(text)?;
        drop(reader);
        let status = process::Command::new(&self.program)
            .args(argv)
            .current_dir(folder)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(answer)
            .stderr(Stdio::null())
            .status()
            .map_err(text)?;
        status
            .code()
            .ok_or_else(|| format!("`{words}` ended without an exit code"))
    }

    fn input(&self, name: &str) -> Result<&String, String> {
        let input = self.given.inputs.get(name);
        input.ok_or_else(|| format!("no input `{name}`"))
    }

    /// An initialized cell with one reservation.
    fn make_cell(&self, folder: &Path) -> Result<(), String> {
        for name in ["initialize", "reserve"] {
            let command = self.before.get(name).ok_or("no such command")?;
            let words = format!("{} {}", command.route, command.options.join(" "));
            let answer = self.ask(&words, self.input(&command.input)?, folder)?;
            if answer["exit"] != 0 {
                return Err(format!("`{name}` came to {:?}", code(&answer)));
            }
        }
        Ok(())
    }

    /// The input of a run, from the file of cases or from the first answer of the step.
    fn input_of(&self, run: &Run, first: Option<&Value>) -> Result<String, String> {
        let Some(source) = &run.input else {
            return Ok(String::new());
        };
        let mut input = if source.starts_with('/') {
            let given = first.and_then(|answer| answer.pointer(source));
            given
                .ok_or_else(|| format!("the first answer has no `{source}`"))?
                .to_string()
        } else {
            self.input(source)?.clone()
        };
        for [from, to] in &run.change {
            input = replace(&input, from, to)?;
        }
        Ok(input)
    }

    fn library(&self, question: &Value, folder: &Path) -> Result<Value, String> {
        let file = folder.join("question.json");
        fs::write(&file, question.to_string()).map_err(text)?;
        let words = [file.to_string_lossy().into_owned()];
        let (exit, line) = self.shipped.line(LIBRARY, folder, &words)?;
        if exit != 0 {
            return Err(format!("`{LIBRARY}` ended with {exit} on {question}"));
        }
        serde_json::from_slice(&line).map_err(text)
    }

    fn step(&self, step: &Step) -> Result<Finding, String> {
        let root = TempDir::new().map_err(text)?;
        let folder = root.path();
        let cell = folder.join("cell");
        if step.cell {
            self.make_cell(folder)?;
        }
        if step.damaged {
            self.shipped.damage(folder, &cell)?;
        }
        let before = files(&cell)?;

        let mut found: Vec<Vec<Value>> = Vec::new();
        let (mut first, mut last): (Option<Value>, Value) = (None, Value::Null);
        let mut remedies = None;
        for run in &step.runs {
            let rows = match &run.each {
                Some(each) => self.rows(each, step, folder)?,
                None => vec![String::new()],
            };
            if run.each.as_deref() == Some("remedies") {
                remedies = Some(rows.len());
            }
            let input = self.input_of(run, first.as_ref())?;
            for row in rows {
                let words = run.words.replace("{}", &row);
                if run.unheard {
                    found.push(vec![json!(words), json!(self.unheard(&words, folder)?)]);
                    continue;
                }
                let answer = self.ask(&words, &input, folder)?;
                let mut told = vec![json!(if run.once { &run.words } else { &words })];
                if run.same {
                    let same = if answer == last {
                        "the same"
                    } else {
                        "another"
                    };
                    told.push(json!(format!("{same} answer")));
                } else {
                    told.extend(tell(&answer, &run.show, &cell));
                }
                if !(run.once && found.contains(&told)) {
                    found.push(told);
                }
                first.get_or_insert_with(|| answer.clone());
                last = answer;
            }
        }
        let first = first.unwrap_or_default();
        let ends = step.refused.then_some(&first);
        let exit = ends.and_then(|answer| answer["exit"].as_i64()).unwrap_or(0);
        for question in &step.library {
            found.push(vec![
                question["ask"].clone(),
                self.library(question, folder)?,
            ]);
        }
        for file in &step.completions {
            let (header, offered) = self.offered(file)?;
            found.push(vec![json!(header), json!(offered)]);
        }
        let freshness = [
            "/data/read_evidence/freshness",
            "/data/observation_freshness",
        ];
        let freshness = freshness.iter().find_map(|at| first.pointer(at));
        Ok(Finding {
            exit_code: i32::try_from(exit).map_err(text)?,
            refusal_code: ends.and_then(code).map(str::to_owned),
            found: String::from_utf8(to_canonical_json_bytes(&found)?).map_err(text)?,
            holds: files(&cell)? == before,
            report: json!({
                "grant": step.grant,
                "registry_digest": self.capabilities["data"]["registry"],
                "committed_head": first["as_of"]["committed_head"],
                "freshness": freshness,
                "remedies_checked": remedies,
            }),
        })
    }
}

/// The exit, the code, the command that a refusal suggests, and what `show` points at.
fn tell(answer: &Value, show: &[String], cell: &Path) -> Vec<Value> {
    let next = suggested(answer).join(" ");
    let next = next.replace(&*cell.to_string_lossy(), "%");
    let next = Some(next).filter(|next| answer["refusal"].is_object() && !next.is_empty());
    let mut told = vec![answer["exit"].clone(), json!(code(answer)), json!(next)];
    let shown = |at: &String| answer.pointer(at).cloned();
    told.extend(show.iter().map(|at| shown(at).unwrap_or(json!("absent"))));
    told
}

struct Gate(Result<Surf, String>);

impl Cases for Gate {
    const MODE: &'static str = "gate-surf-01-m0-v1";

    fn names(&self) -> Vec<String> {
        match &self.0 {
            Ok(surf) => surf
                .given
                .steps
                .iter()
                .map(|step| step.name.clone())
                .collect(),
            // `run` then says why there are none.
            Err(_) => vec!["open".to_owned()],
        }
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let surf = self.0.as_ref().map_err(String::clone)?;
        let step = surf.given.steps.iter().find(|step| step.name == case);
        surf.step(step.ok_or_else(|| format!("unknown case `{case}`"))?)
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |options| Gate(Surf::open(options)))
}
