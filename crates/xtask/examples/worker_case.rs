#![forbid(unsafe_code)]
//! INT-AS-001 M0, the part of BD-011, for `tests/e2e/lib/battery.sh` and for the verifier's rerun: what the shipped
//! `fquarry intake` does when its worker or its caller stops (§35.6, §35.7).
//!
//! `--pins` is a folder with `fquarry`, `fquarry-test-worker` and `intake-schedules`, each with its build record, which
//! `tests/e2e/bd-011.sh` makes. `xtask::external_case` describes the other options, and `int-as-001-worker/cases.toml`
//! has the inputs. Two things are seen from outside the program under test: a thread here reads the process table
//! while a worker runs, and one publication is killed once its recovery marker is on disk.

#[allow(
    dead_code,
    reason = "this gate starts no pinned program of another repository"
)]
mod pins;
#[allow(dead_code, reason = "other gates use the rest")]
mod shipped;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use fquarry_core::ids::OccurrenceId;
use fquarry_runtime::intake::RuntimeError;
use fquarry_runtime::supervise::{
    JournalPublicationState, ProcessWitness, classify_interruption, verify_supervision_witness,
};
use pins::read;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Value, json};
use shipped::{Shipped, code, replace, suggested};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/int-as-001-worker/cases.toml";
const FQUARRY: &str = "fquarry";
const WORKER: &str = "fquarry-test-worker";
const SCHEDULES: &str = "intake-schedules";

/// `cases.toml` says what each of these is. A field with an underscore is for `derive_stages.py` alone: this program
/// must not know the answers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    scenario: String,
    reservation: String,
    fresh: Change,
    occurrence: String,
    timeout_ms: u32,
    lab: Lab,
    #[serde(rename = "expected")]
    _expected: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    from: String,
    to: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lab {
    seeds: u32,
    max_runs: u32,
    points: Vec<String>,
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// What `fquarry` said: the exit code, the code of its refusal and how it classified the interruption.
fn said(answer: &Value) -> String {
    [
        answer["exit"].to_string(),
        code(answer).unwrap_or("no refusal").to_owned(),
        answer["data"]["classification"]
            .as_str()
            .unwrap_or("unclassified")
            .to_owned(),
    ]
    .join(" ")
}

fn finding(found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found,
        holds,
        report,
    }
}

/// A control: a witness that does not hold, and what the runtime's check says about it.
fn witness_control(checked: Result<(), RuntimeError>, holds: bool) -> Finding {
    match checked {
        Ok(()) => finding("accepted".into(), false, Value::Null),
        Err(refused) => Finding {
            exit_code: i32::from(refused.exit_code()),
            refusal_code: Some(refused.code().to_owned()),
            ..finding("refused".into(), holds, json!(refused.to_string()))
        },
    }
}

/// What the process table said about one worker while a command ran.
struct Observed {
    /// Its process and process group.
    seen: Option<(u32, i32)>,
    /// Whether the table no longer had it after the command.
    gone: bool,
}

/// The processes of `worker` with `mark` among their arguments.
fn running(worker: &str, mark: &str) -> Result<Vec<(u32, i32)>, String> {
    let table = Command::new("/bin/ps")
        .args(["-axww", "-o", "pid=", "-o", "pgid=", "-o", "command="])
        .output()
        .map_err(|e| format!("/bin/ps: {e}"))?;
    let table = String::from_utf8_lossy(&table.stdout);
    let row = |line: &str| {
        let (pid, rest) = line.trim_start().split_once(char::is_whitespace)?;
        let (pgid, command) = rest.trim_start().split_once(char::is_whitespace)?;
        let ours = command.trim_start().starts_with(worker)
            && command.split_whitespace().any(|word| word == mark);
        ours.then(|| Some((pid.parse().ok()?, pgid.parse().ok()?)))?
    };
    Ok(table.lines().filter_map(row).collect())
}

fn observe(worker: &str, mark: &str, ended: &AtomicBool) -> Result<Observed, String> {
    let mut seen = None;
    loop {
        let last = ended.load(Ordering::SeqCst);
        let now = running(worker, mark)?;
        seen = seen.or_else(|| now.first().copied());
        if last {
            let gone = now.is_empty();
            return Ok(Observed { seen, gone });
        }
        thread::sleep(Duration::from_millis(20));
    }
}

struct Gate {
    shipped: Shipped,
    dir: PathBuf,
    given: Given,
}

/// A new cell, opened from the scenario, in a folder of its own.
struct Cell<'a> {
    gate: &'a Gate,
    folder: TempDir,
}

impl Cell<'_> {
    fn path(&self) -> PathBuf {
        self.folder.path().join("cell")
    }

    fn words(&self, words: &[&str]) -> Vec<String> {
        let mut all: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
        all.extend(["--cell".into(), self.path().display().to_string()]);
        all.push("--json".into());
        all
    }

    fn answer(&self, words: &[&str]) -> Result<Value, String> {
        self.gate
            .shipped
            .answer(self.folder.path(), &self.words(words))
    }

    fn input(&self, name: &str) -> String {
        self.folder.path().join(name).display().to_string()
    }

    /// `intake` with the reservation, or with the fresh one, whose worker runs in `mode`.
    fn supervised(&self, request: &str, mode: &str, more: &[&str]) -> Result<Value, String> {
        let (input, worker) = (self.input(request), self.gate.program(WORKER));
        let mut words = vec!["intake", "--input", &input, "--worker-bin", &worker];
        words.extend(["--worker-mode", mode]);
        words.extend(more);
        self.answer(&words)
    }

    fn status(&self) -> Result<Value, String> {
        let occurrence = format!("--occurrence={}", self.gate.given.occurrence);
        self.answer(&["action", "status", &occurrence])
    }

    /// How often the reservation was made: the frames of the journal, if the stock says the same.
    fn effects(&self) -> Result<u64, String> {
        let status = self.status()?;
        let data = &status["data"];
        let number = |value: &Value| value.as_str().and_then(|text| text.parse::<u64>().ok());
        let frames = match &data["head"] {
            Value::Null => 0,
            head => 1 + number(&head["sequence"]).ok_or("a head without a sequence")?,
        };
        let request: Value =
            serde_json::from_slice(&read(&self.folder.path().join("reservation"))?)
                .map_err(text)?;
        let tons = number(&request["operation"]["Reserve"]["amounts"]["stock"])
            .ok_or("the reservation names no stock")?;
        let reserved = number(&data["balances"]["stock"]["reserved"]);
        let recorded = data["status"] == "Recorded";
        if reserved != Some(frames * tons) || recorded != (frames > 0) {
            return Err(format!("{frames} frames, and the status is {data}"));
        }
        Ok(frames)
    }

    /// Whether the answer suggests one command, `action status` on the reservation, and nothing else.
    fn suggests_status(&self, answer: &Value) -> bool {
        let occurrence = format!("--occurrence={}", self.gate.given.occurrence);
        let path = self.path().display().to_string();
        let wanted = ["action", "status", "--cell", &path, &occurrence, "--json"];
        answer["next_actions"].as_array().map(Vec::len) == Some(1) && suggested(answer) == wanted
    }
}

impl Gate {
    fn open(mut options: Options) -> Result<Self, String> {
        let dir = PathBuf::from(options.own.remove(0));
        let given = String::from_utf8(read(&options.tree.join(GIVEN))?).map_err(text)?;
        Ok(Self {
            given: toml::from_str(&given).map_err(|e| format!("{GIVEN}: {e}"))?,
            shipped: Shipped::open(options.tree, dir.clone(), &[FQUARRY, WORKER, SCHEDULES])?,
            dir,
        })
    }

    fn program(&self, name: &str) -> String {
        self.dir.join(name).display().to_string()
    }

    fn cell(&self) -> Result<Cell<'_>, String> {
        let folder = TempDir::new().map_err(text)?;
        let Given {
            scenario,
            reservation,
            fresh,
            ..
        } = &self.given;
        let fresh = replace(reservation, &fresh.from, &fresh.to)?;
        for (name, content) in [
            ("scenario", scenario),
            ("reservation", reservation),
            ("fresh", &fresh),
        ] {
            fs::write(folder.path().join(name), content).map_err(text)?;
        }
        let cell = Cell { gate: self, folder };
        let opened = cell.answer(&["intake", "--initialize", &cell.input("scenario")])?;
        match opened["exit"].as_i64() {
            Some(0) => Ok(cell),
            _ => Err(format!("the cell was not opened: {}", said(&opened))),
        }
    }

    /// The answer about a worker that sleeps far beyond the deadline, and what the process table said meanwhile. The
    /// odd time of sleep marks this worker among all others.
    fn timed_out(&self, cell: &Cell) -> Result<(Value, Observed), String> {
        let mark = (60_000 + std::process::id()).to_string();
        let ended = Arc::new(AtomicBool::new(false));
        let observer = thread::spawn({
            let (worker, mark, ended) = (self.program(WORKER), mark.clone(), Arc::clone(&ended));
            move || observe(&worker, &mark, &ended)
        });
        let timeout = self.given.timeout_ms.to_string();
        let more = ["--worker-sleep-ms", &mark, "--timeout-ms", &timeout];
        let answer = cell.supervised("reservation", "sleep", &more);
        ended.store(true, Ordering::SeqCst);
        let observed = observer.join().map_err(|_| "the observer panicked")??;
        Ok((answer?, observed))
    }

    fn timeout_reap(&self) -> Result<Finding, String> {
        let cell = self.cell()?;
        let (answer, observed) = self.timed_out(&cell)?;
        let witness = witness(&answer)?;
        let data = &answer["data"]["process_witness"];
        let mut order: Vec<&str> = data["events"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|event| event["event"].as_str())
            .collect();
        // A worker that ignores the first signal gets a second one.
        order.dedup();
        let holds = observed.gone
            && observed.seen == witness.pgid.map(|pgid| (witness.pid, pgid))
            && witness.deadline_ms <= u64::from(self.given.timeout_ms)
            && witness.wait_exit_code.is_none()
            && witness.wait_signal.is_some()
            && witness.wait_signal == witness.signal_sent;
        let effects = cell.effects()?;
        let found = format!("{}, effects {effects}: {}", said(&answer), order.join(", "));
        let seen = observed
            .seen
            .map(|(pid, pgid)| [i64::from(pid), i64::from(pgid)]);
        Ok(finding(
            found,
            holds,
            json!({ "seen": seen, "gone": observed.gone, "witness": data }),
        ))
    }

    /// The host's deadline is over before the publication starts.
    fn cancel_pre(&self) -> Result<Finding, String> {
        let cell = self.cell()?;
        let input = cell.input("reservation");
        let answer = cell.answer(&["intake", "--input", &input, "--timeout-ms", "0"])?;
        let found = format!(
            "{} {}, effects {}",
            answer["exit"],
            code(&answer).unwrap_or("no refusal"),
            cell.effects()?
        );
        Ok(finding(found, true, answer))
    }

    /// The reservation is published and nobody hears of it. The command that the answer suggests settles it.
    fn cancel_post(&self) -> Result<Finding, String> {
        let cell = self.cell()?;
        let answer = cell.supervised("reservation", "ok", &["--withhold-ack"])?;
        let status = self
            .shipped
            .answer(cell.folder.path(), &suggested(&answer))?;
        let status = status["data"]["status"].as_str().unwrap_or("no status");
        let found = format!(
            "{}, then {status}, effects {}",
            said(&answer),
            cell.effects()?
        );
        Ok(finding(found, cell.suggests_status(&answer), answer))
    }

    /// A cell whose publication was killed after its recovery marker was on disk. The process may be faster than the
    /// kill, so it is tried on new cells.
    fn crashed(&self) -> Result<Cell<'_>, String> {
        for _ in 0..200 {
            let cell = self.cell()?;
            let marker = cell.path().join("cell/RECOVERY");
            let mut intake = Command::new(self.program(FQUARRY))
                .args(cell.words(&["intake", "--input", &cell.input("reservation")]))
                .env_clear()
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(text)?;
            while intake.try_wait().map_err(text)?.is_none() && !marker.exists() {}
            intake.kill().map_err(text)?;
            intake.wait().map_err(text)?;
            if marker.exists() {
                return Ok(cell);
            }
        }
        Err("no publication could be interrupted".into())
    }

    /// While the outcome is unknown no other reservation is taken. The recovery finds the old or the new head, and the
    /// retry of the reservation then leaves exactly one.
    fn crash(&self) -> Result<Finding, String> {
        let cell = self.crashed()?;
        let fresh = cell.supervised("fresh", "ok", &[])?;
        let occurrence = format!("--occurrence={}", self.given.occurrence);
        let recovered = cell.answer(&["intake", "--recover", &occurrence])?;
        let selection = recovered["data"]["recovery"]["selection"].as_str();
        let settled = cell.effects()?;
        let retry = cell.answer(&["intake", "--input", &cell.input("reservation")])?;
        let holds = cell.suggests_status(&fresh)
            && recovered["exit"] == 0
            && matches!(
                (selection, settled),
                (Some("OldHead"), 0) | (Some("CandidateHead"), 1)
            );
        let found = format!(
            "{}, then the retry ends {}, effects {}",
            said(&fresh),
            retry["exit"],
            cell.effects()?
        );
        Ok(finding(found, holds, json!({ "selection": selection })))
    }

    /// A worker that fails by itself, or that cannot be started, before anything is published.
    fn failed(&self, words: &[&str]) -> Result<Finding, String> {
        let cell = self.cell()?;
        let input = cell.input("reservation");
        let mut intake = vec!["intake", "--input", &input];
        intake.extend(words);
        let answer = cell.answer(&intake)?;
        let ended = &answer["data"]["process_witness"]["wait_exit_code"];
        let found = format!("{}, effects {}", said(&answer), cell.effects()?);
        Ok(finding(found, true, json!({ "worker_ended": ended })))
    }

    /// The time and the cut of the cell, after a deadline of the host and after a commit.
    fn agg_time(&self) -> Result<Finding, String> {
        let cell = self.cell()?;
        let mut found = Vec::new();
        for step in ["opened", "timed out", "committed"] {
            match step {
                "timed out" => drop(self.timed_out(&cell)?),
                "committed" => drop(cell.supervised("reservation", "ok", &[])?),
                _ => {}
            }
            let status = cell.status()?;
            let (at, cut) = (&status["data"]["at"], &status["data"]["evidence_cut"]);
            let (at, cut) = (at.as_str().unwrap_or("?"), cut.as_str().unwrap_or("?"));
            found.push(format!(
                "{step}: at {at}, {cut}, effects {}",
                cell.effects()?
            ));
        }
        Ok(finding(found.join("; "), true, Value::Null))
    }

    /// The runtime accepts the witness of the worker that was seen, and not one that names a process nobody saw.
    fn forged_witness(&self) -> Result<Finding, String> {
        let cell = self.cell()?;
        let (answer, observed) = self.timed_out(&cell)?;
        let seen = observed.seen.map(|(pid, _)| pid);
        let sound = witness(&answer)?;
        let holds = seen.is_some() && verify_supervision_witness(&sound, seen, None, None).is_ok();
        let other = sound.pid + 1;
        let forged: ProcessWitness = serde_json::from_value(renamed(
            &answer["data"]["process_witness"],
            sound.pid,
            other,
        ))
        .map_err(text)?;
        let itself = verify_supervision_witness(&forged, Some(other), None, None).is_ok();
        let checked = verify_supervision_witness(&forged, seen, None, None);
        Ok(witness_control(checked, holds && itself))
    }

    /// An abort is claimed although the reservation may have been published: a fresh one could then double it.
    fn abort_after_publication(&self) -> Result<Finding, String> {
        let cell = self.cell()?;
        let answer = cell.supervised("reservation", "ok", &["--withhold-ack"])?;
        let witness = witness(&answer)?;
        let occurrence = OccurrenceId::new(&self.given.occurrence).map_err(text)?;
        let unknown = JournalPublicationState::AfterPossiblePublication {
            witness_present: false,
            committed: true,
        };
        let abort = JournalPublicationState::BeforePublicationBarrier {
            durable_absence_proved: true,
        };
        let check = |claimed: &JournalPublicationState| {
            let claimed = classify_interruption(claimed, &occurrence);
            verify_supervision_witness(&witness, None, Some(&unknown), Some(&claimed))
        };
        let holds = check(&unknown).is_ok() && cell.effects()? == 1;
        Ok(witness_control(check(&abort), holds))
    }

    /// Every point of the schedules under the registered seeds.
    fn schedules(&self) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(text)?;
        let words = ["adverse", "None", &self.given.lab.seeds.to_string()].map(str::to_owned);
        let (exit, line) = self.shipped.line(SCHEDULES, folder.path(), &words)?;
        let report: Value = serde_json::from_slice(&line).map_err(text)?;
        let points = report["points"].as_array().cloned().unwrap_or_default();
        let sound = |point: &&Value| point.get("first_failing") == Some(&Value::Null);
        let correct = points.iter().filter(sound).count();
        let names: Vec<_> = points.iter().filter_map(|p| p["point"].as_str()).collect();
        let found = format!("{correct} of {} points hold", points.len());
        Ok(finding(
            found,
            exit == 0 && names == self.given.lab.points,
            report,
        ))
    }

    /// A supervisor that gives its reservation back before the worker is reaped, planted in one order of the steps.
    fn early_release(&self) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(text)?;
        let run = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            let (exit, line) = self.shipped.line(SCHEDULES, folder.path(), &words)?;
            let report = serde_json::from_slice::<Value>(&line).map_err(text)?;
            Ok::<_, String>((exit, report))
        };
        let (_, registered) = run(&["limits"])?;
        let mut limits = registered["limits"].clone();
        limits["max_runs"] = json!(self.given.lab.max_runs);
        let path = folder.path().join("limits.json");
        fs::write(&path, limits.to_string()).map_err(text)?;
        let saved = folder.path().join("schedule");
        let words = [path.as_path(), saved.as_path()].map(Path::to_string_lossy);
        let (exit_code, report) = run(&["planted", &words[0], &words[1]])?;
        Ok(Finding {
            exit_code,
            refusal_code: report["refusal_code"].as_str().map(str::to_owned),
            found: report["violated"].as_str().unwrap_or("nothing").to_owned(),
            holds: true,
            report,
        })
    }
}

fn witness(answer: &Value) -> Result<ProcessWitness, String> {
    serde_json::from_value(answer["data"]["process_witness"].clone())
        .map_err(|e| format!("no process witness in the answer: {e}"))
}

/// The witness with another process in every place that names it.
fn renamed(witness: &Value, from: u32, to: u32) -> Value {
    match witness {
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| match name.as_str() {
                "pid" if *value == json!(from) => (name.clone(), json!(to)),
                _ => (name.clone(), renamed(value, from, to)),
            })
            .collect(),
        Value::Array(items) => items.iter().map(|item| renamed(item, from, to)).collect(),
        other => other.clone(),
    }
}

struct Worker(Result<Gate, String>);

impl Cases for Worker {
    const MODE: &'static str = "int-as-001-worker-m0-v1";

    fn names(&self) -> Vec<String> {
        [
            "schedules",
            "timeout-reap",
            "cancel-pre",
            "cancel-post",
            "crash",
            "io-failure",
            "no-worker",
            "agg-time",
            "neg-early-release",
            "neg-forged-witness",
            "neg-abort-after-publication",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let gate = self.0.as_ref().map_err(String::clone)?;
        // A missing worker too is named in the programs folder: `Shipped` lets no command name a path elsewhere.
        let (worker, missing) = (gate.program(WORKER), gate.program("no-such-worker"));
        match case {
            "schedules" => gate.schedules(),
            "timeout-reap" => gate.timeout_reap(),
            "cancel-pre" => gate.cancel_pre(),
            "cancel-post" => gate.cancel_post(),
            "crash" => gate.crash(),
            "io-failure" => gate.failed(&["--worker-bin", &worker, "--worker-mode", "io-fail"]),
            "no-worker" => gate.failed(&["--worker-bin", &missing, "--optional-worker"]),
            "agg-time" => gate.agg_time(),
            "neg-early-release" => gate.early_release(),
            "neg-forged-witness" => gate.forged_witness(),
            "neg-abort-after-publication" => gate.abort_after_publication(),
            other => Err(format!("unknown case `{other}`")),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |options| Worker(Gate::open(options)))
}
