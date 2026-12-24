#![forbid(unsafe_code)]
//! The audit of the Week-1 capture, GATE-DATA-02 M0 (BD-018), for `tests/e2e/lib/battery.sh` and for the verifier's
//! rerun. `xtask::external_case` describes the common options.
//!
//! - `--pins`: the folder that `tests/e2e/lib/ship.sh` filled with `fquarry-mirror`.
//!
//! `gate-data-02/cases.toml` says what the evidence is and holds the altered captures. Every endpoint of the frozen
//! roster is a case of its own, so an endpoint without a receipt is a missing step. This program knows none of the
//! answers: `derive_stages.py` works them out from the same files, and `stage.json` holds them.

use std::collections::BTreeMap;
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use fquarry_wire::WireDigest;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tempfile::TempDir;
use xtask::canonical::{canonical_json_digest, to_canonical_json_bytes};
use xtask::capture_audit::{Capture, Endpoint, Evidence, Failure, Outcome, Refusal, Status};
use xtask::external_case::{self, Cases, Finding, Options};

#[allow(dead_code, reason = "this gate has no pinned sibling program")]
mod pins;
#[allow(dead_code, reason = "this gate starts only the mirror")]
mod shipped;

use pins::{read, sha256};
use shipped::Shipped;

const FOLDER: &str = "crates/fquarry-verify/fixtures/known_answers/gate-data-02";
const ROSTER: &str = "registries/m0_week1_mirror.toml";
const MIRROR: &str = "fquarry-mirror";
/// The cases on the capture as a whole, before those of `cases.toml` and the endpoints.
const WHOLE: [&str; 7] = [
    "complete",
    "roster",
    "run",
    "coverage",
    "outcomes",
    "held",
    "status-table",
];
const BUDGETED: &str = "sec-budget";
const UNBUDGETED: &str = "sec-without-budget";
const CHAIN: &str = "run-chain";
/// The exit code that `registries/refusals.toml` gives each code of `capture_audit`.
const NOT_VERIFIED: i32 = 8;
const RATE_LIMITED: (&str, i32) = ("FQUARRY-REF-255", 5);

/// `cases.toml` says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    frozen_roster: WireDigest,
    sec: Sec,
    stand_ins: Vec<StandIn>,
    chain: Chain,
    altered: Vec<Altered>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sec {
    processes: usize,
    workers: usize,
    each: usize,
    limit: usize,
    window_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StandIn {
    name: String,
    source: String,
    kind: String,
    /// What a refusal has to say. The stage holds it, and the program only prints what it found.
    #[serde(default, rename = "refused")]
    _refused: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chain {
    roster: String,
    sources: Vec<String>,
    /// Start and end of each run.
    spans: Vec<[i64; 2]>,
    changed: Vec<Changed>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Changed {
    name: String,
    change: Change,
    #[serde(rename = "refused")]
    _refused: IgnoredAny,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Change {
    DropSecond,
    SwapSecondAndThird,
    SecondNamesAnother,
    EditReceipt,
}

/// A run manifest in the one spelling that the mirror reads.
#[derive(Serialize)]
struct Run<'a> {
    schema: &'a str,
    sequence: usize,
    previous: Option<&'a str>,
    span: Span<'a>,
    receipts: &'a [Named<'a>],
}

#[derive(Serialize)]
struct Span<'a> {
    kind: &'a str,
    roster_digest: &'a str,
    started_utc: i64,
    ended_utc: i64,
}

#[derive(Serialize)]
struct Named<'a> {
    source_id: &'a str,
    receipt: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Altered {
    name: String,
    drop: Option<String>,
    pass_off: Option<[String; 2]>,
    #[serde(default)]
    of: Vec<String>,
    #[serde(default)]
    set: BTreeMap<String, Value>,
    remove: Option<String>,
    #[serde(default)]
    later_roster: bool,
    #[serde(default)]
    old_names: bool,
    #[serde(rename = "refused")]
    _refused: IgnoredAny,
}

struct Audit {
    tree: PathBuf,
    pins: PathBuf,
    given: Given,
    evidence: Evidence,
    capture: Capture,
}

fn json_in<T: DeserializeOwned>(raw: &[u8]) -> Result<T, String> {
    serde_json::from_slice(raw).map_err(|e| e.to_string())
}

/// `found` as one line of canonical JSON.
fn line(found: &impl Serialize) -> Result<String, String> {
    String::from_utf8(to_canonical_json_bytes(found)?).map_err(|e| e.to_string())
}

fn accepted(found: String) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found,
        holds: true,
        report: Value::Null,
    }
}

fn refused((code, exit_code): (&str, i32), found: String) -> Finding {
    Finding {
        exit_code,
        refusal_code: Some(code.to_owned()),
        ..accepted(found)
    }
}

/// The object that holds the field `pointer` names, and the name of that field.
fn field<'a, 'b>(
    value: &'a mut Value,
    pointer: &'b str,
) -> Result<(&'a mut Map<String, Value>, &'b str), String> {
    let (parent, name) = pointer.rsplit_once('/').ok_or("no JSON pointer")?;
    let fields = value.pointer_mut(parent).and_then(Value::as_object_mut);
    Ok((fields.ok_or_else(|| format!("no `{parent}`"))?, name))
}

/// A server on this computer that answers every request with 200, and the times at which they came in.
fn serve() -> io::Result<(u16, mpsc::Receiver<Instant>)> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let (came_in, times) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if came_in.send(Instant::now()).is_err() {
                break;
            }
            // A client that breaks off gets no answer, and its case then fails.
            let _ = reply(&stream);
        }
    });
    Ok((port, times))
}

fn reply(mut stream: &TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut lines = BufReader::new(stream).lines();
    while lines
        .next()
        .transpose()?
        .is_some_and(|line| !line.is_empty())
    {}
    stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
}

/// One request without any budget.
fn ask(port: u16) -> io::Result<()> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))?;
    stream.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")?;
    stream.read_to_end(&mut Vec::new()).map(|_| ())
}

impl Audit {
    fn open(options: Options) -> Result<Self, String> {
        let [pins]: [String; 1] = options.own.try_into().map_err(|_| "one folder, `--pins`")?;
        let file = |name: &str| read(&options.tree.join(FOLDER).join(name));
        let given = String::from_utf8(file("cases.toml")?).map_err(|e| e.to_string())?;
        let given: Given = toml::from_str(&given).map_err(|e| format!("cases.toml: {e}"))?;
        let evidence = Evidence {
            roster: read(&options.tree.join(ROSTER))?,
            run: file("run.json")?,
            receipts: file("receipts.jsonl")?
                .split(|byte| *byte == b'\n')
                .filter(|line| !line.is_empty())
                .map(<[u8]>::to_vec)
                .collect(),
            blobs: file("blobs.json")?,
            terms: file("terms.json")?,
            audit: file("audit.json")?,
        };
        let capture = evidence
            .judge(&given.frozen_roster)
            .map_err(|refusal| refusal.to_string())?;
        Ok(Self {
            tree: options.tree,
            pins: pins.into(),
            given,
            evidence,
            capture,
        })
    }

    fn whole(&self, name: &str) -> Result<Finding, String> {
        let Self {
            evidence, capture, ..
        } = self;
        if name == "complete" {
            return Ok(judged(capture.pass(evidence)));
        }
        let coverage = capture.coverage();
        let share =
            |of: usize| json!({ "num": of.to_string(), "den": coverage.entries.to_string() });
        let found = match name {
            "roster" => json!({ "digest": capture.roster_digest, "entries": coverage.entries }),
            "run" => json!({
                "digest": capture.run_digest,
                "sequence": capture.sequence,
                "receipts": evidence.receipts.len(),
            }),
            "coverage" => {
                json!({ "attempted": share(coverage.attempted), "usable": share(coverage.usable) })
            }
            "outcomes" => json!({
                "live": capture.with_status(Status::Live).len(),
                "archived_substitute": capture.with_status(Status::ArchivedSubstitute),
                "timeout": capture.unavailable_for(Failure::Timeout),
                "soft_failure": capture.unavailable_for(Failure::SoftError),
            }),
            "held" => capture
                .endpoints
                .iter()
                .filter_map(
                    |Endpoint {
                         source_id, outcome, ..
                     }| match outcome {
                        Outcome::Unavailable { reason } => Some(json!([source_id, reason])),
                        _ => None,
                    },
                )
                .collect(),
            "status-table" => canonical_json_digest(&capture.status_table())?
                .to_string()
                .into(),
            _ => return Err(format!("no case `{name}`")),
        };
        Ok(accepted(line(&found)?))
    }

    /// The evidence with one change.
    fn alter(&self, change: &Altered) -> Result<Evidence, String> {
        let mut evidence = self.evidence.clone();
        let mut run: Value = json_in(&evidence.run)?;
        let mut names: Vec<String> = run["receipts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|each| each["source_id"].as_str().map(str::to_owned))
            .collect();
        let at = |names: &[String], id: &str| {
            let place = names.iter().position(|name| name == id);
            place.ok_or_else(|| format!("the run has no `{id}`"))
        };
        if let Some(id) = &change.drop {
            let gone = at(&names, id)?;
            names.remove(gone);
            evidence.receipts.remove(gone);
        }
        if let Some([from, to]) = &change.pass_off {
            let mut receipt: Value = json_in(&evidence.receipts[at(&names, from)?])?;
            receipt["source_id"] = json!(to);
            let receipt = receipt.to_string().into_bytes();
            if let Ok(place) = at(&names, to) {
                evidence.receipts[place] = receipt;
            } else {
                names.push(to.clone());
                evidence.receipts.push(receipt);
            }
        }
        for name in &change.of {
            let document = match name.as_str() {
                "audit" => &mut evidence.audit,
                "blobs" => &mut evidence.blobs,
                id => &mut evidence.receipts[at(&names, id)?],
            };
            let mut value: Value = json_in(document)?;
            for (pointer, new) in &change.set {
                let (fields, last) = field(&mut value, pointer)?;
                fields.insert(last.to_owned(), new.clone());
            }
            if let Some(pointer) = &change.remove {
                let (fields, last) = field(&mut value, pointer)?;
                fields
                    .remove(last)
                    .ok_or_else(|| format!("no `{pointer}`"))?;
            }
            *document = value.to_string().into_bytes();
        }
        if change.later_roster {
            evidence.roster.extend_from_slice(b"# one more line\n");
            run["span"]["roster_digest"] = json!(sha256(&evidence.roster)?);
        }
        if !change.old_names {
            let mut receipts = Vec::new();
            for (name, raw) in names.iter().zip(&evidence.receipts) {
                receipts.push(json!({ "source_id": name, "receipt": sha256(raw)? }));
            }
            run["receipts"] = receipts.into();
            evidence.run = run.to_string().into_bytes();
        }
        Ok(evidence)
    }

    /// What the shipped mirror says to a file of this kind.
    fn stand_in(&self, offer: &StandIn) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(|e| format!("a folder for the run: {e}"))?;
        let words = [
            "check-standin",
            "--source",
            &offer.source,
            "--kind",
            &offer.kind,
        ];
        let (exit_code, answer) = answer(&self.tree, &self.pins, folder.path(), &words)?;
        let refusal_code = answer["refusal_code"].as_str().map(str::to_owned);
        Ok(Finding {
            exit_code,
            found: offer.kind.clone(),
            holds: answer["ok"] == refusal_code.is_none(),
            refusal_code,
            report: answer,
        })
    }

    /// What `verify-runs` of the shipped mirror says to the store of `Chain`, or to that store with one change.
    fn chained(&self, change: Option<Change>) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(|e| format!("a folder for the run: {e}"))?;
        let store = folder.path().join("mirror");
        self.store(&store, change)
            .map_err(|e| format!("{}: {e}", store.display()))?;
        let words = ["verify-runs", "--mirror-dir", &store.to_string_lossy()];
        let (exit_code, answer) = answer(&self.tree, &self.pins, folder.path(), &words)?;
        let refusal_code = answer["refusal_code"].as_str().map(str::to_owned);
        let found = match answer["message"].as_str() {
            Some(message) => message.to_owned(),
            None => line(&json!({
                "receipts": answer["receipts"],
                "runs": answer["runs"].as_array().into_iter().flatten()
                    .map(|run| &run["digest"]).collect::<Vec<_>>(),
            }))?,
        };
        Ok(Finding {
            exit_code,
            found,
            holds: answer["ok"] == refusal_code.is_none(),
            refusal_code,
            report: answer,
        })
    }

    fn store(&self, store: &Path, change: Option<Change>) -> Result<(), String> {
        let blob = |digest: &str| store.join("cas/sha256").join(&digest[..2]).join(digest);
        let write = |path: PathBuf, raw: &[u8]| {
            let folder = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
            std::fs::create_dir_all(folder)?;
            std::fs::write(path, raw)
        };
        let keep = |raw: &[u8]| -> Result<String, String> {
            let digest = sha256(raw)?.as_str().to_owned();
            write(blob(&digest), raw).map_err(|e| e.to_string())?;
            Ok(digest)
        };
        let chain = &self.given.chain;
        let roster = keep(chain.roster.as_bytes())?;
        let mut receipts = Vec::new();
        for source in &chain.sources {
            let mut endpoints = self.capture.endpoints.iter();
            let place = endpoints
                .position(|each| each.source_id == *source)
                .ok_or_else(|| format!("no receipt of `{source}`"))?;
            receipts.push(Named {
                source_id: source,
                receipt: keep(&self.evidence.receipts[place])?,
            });
        }
        let another = sha256(b"another manifest")?;
        let another = another.as_str();
        let mut previous: Option<String> = None;
        for (sequence, &[started_utc, ended_utc]) in (1..).zip(&chain.spans) {
            let forged = change == Some(Change::SecondNamesAnother) && sequence == 2;
            let run = Run {
                schema: "fquarry.mirror_run.v1",
                sequence,
                previous: previous
                    .as_deref()
                    .map(|digest| if forged { another } else { digest }),
                span: Span {
                    kind: "Run",
                    roster_digest: &roster,
                    started_utc,
                    ended_utc,
                },
                receipts: &receipts,
            };
            let raw = serde_json::to_vec(&run).map_err(|e| e.to_string())?;
            let digest = keep(&raw)?;
            let number = match (change, sequence) {
                (Some(Change::DropSecond), 2) => None,
                (Some(Change::SwapSecondAndThird), 2 | 3) => Some(5 - sequence),
                _ => Some(sequence),
            };
            if let Some(number) = number {
                let path = store
                    .join("runs")
                    .join(format!("{number:06}_{digest}.json"));
                write(path, &raw).map_err(|e| e.to_string())?;
            }
            previous = Some(digest);
        }
        if change == Some(Change::EditReceipt) {
            let path = blob(&receipts[0].receipt);
            let mut raw = read(&path)?;
            raw.push(b' ');
            write(path, &raw).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// All requests at once from runs of the shipped mirror that share a store, or without the mirror and its budget.
    /// Judged by the times at which they reached the server.
    fn paced(&self, budgeted: bool) -> Result<Finding, String> {
        let sec = self.given.sec;
        let requests = sec.processes * sec.workers * sec.each;
        let (port, times) = serve().map_err(|e| format!("a server on this computer: {e}"))?;
        let mut answers = Vec::new();
        if budgeted {
            answers = self.probes(port)?;
        } else {
            for _ in 0..requests {
                ask(port).map_err(|e| format!("a request on this computer: {e}"))?;
            }
        }
        let times: Vec<Instant> = times.try_iter().collect();
        let [first, .., last] = times.as_slice() else {
            return Err("fewer than two requests came in".into());
        };
        // Of 32 requests at 10 in any second, the 31st leaves 3 seconds after the first at the earliest. The first
        // may take its time to come in: half a second.
        let windows = u64::try_from((requests - 1) / sec.limit).map_err(|e| e.to_string())?;
        let least = Duration::from_millis(windows * sec.window_ms - sec.window_ms / 2);
        let took = last.duration_since(*first);
        let mut finding = if times.len() == requests && took >= least {
            accepted(line(
                &json!({ "requests": times.len(), "processes": sec.processes }),
            )?)
        } else {
            refused(RATE_LIMITED, "more_than_the_budget".into())
        };
        finding.holds = answers.iter().all(|answer| {
            answer["ok"] == true
                && answer["requests_completed"] == sec.workers * sec.each
                && answer["limit"] == sec.limit
                && answer["window_ms"] == sec.window_ms
        });
        finding.report = json!({ "took_ms": took.as_millis().to_string(), "answers": answers });
        Ok(finding)
    }

    fn probes(&self, port: u16) -> Result<Vec<Value>, String> {
        let folder = TempDir::new().map_err(|e| format!("a folder for the run: {e}"))?;
        let user = Command::new("/usr/bin/id")
            .arg("-un")
            .output()
            .map_err(|e| format!("/usr/bin/id: {e}"))?;
        let user = String::from_utf8(user.stdout).map_err(|e| format!("/usr/bin/id: {e}"))?;
        let config = folder.path().join("config.toml");
        let text = format!(
            "mirror_user = \"{}\"\nsec_user_agent = \"loopback fixture\"\nloopback_test_mode = true\n",
            user.trim_end()
        );
        std::fs::write(&config, text).map_err(|e| format!("{}: {e}", config.display()))?;
        let Sec {
            processes,
            workers,
            each,
            ..
        } = self.given.sec;
        let (config, store) = (config.to_string_lossy(), folder.path().join("mirror"));
        let (workers, each) = (workers.to_string(), each.to_string());
        let url = format!("http://127.0.0.1:{port}/");
        let words = [
            "sec-budget-probe",
            "--mirror-dir",
            &store.to_string_lossy(),
            "--config",
            &config,
            "--url",
            &url,
            "--workers",
            &workers,
            "--requests-per-worker",
            &each,
        ];
        let (tree, pins) = (&self.tree, &self.pins);
        let (at, words) = (folder.path(), &words);
        thread::scope(|scope| {
            let runs: Vec<_> = (0..processes)
                .map(|_| scope.spawn(move || answer(tree, pins, at, words)))
                .collect();
            runs.into_iter()
                .map(|run| match run.join() {
                    Ok(answered) => answered.map(|(_, answer)| answer),
                    Err(_) => Err("a run of the mirror panicked".into()),
                })
                .collect()
        })
    }
}

/// The exit code and the JSON answer of a run of the shipped mirror.
fn answer(tree: &Path, pins: &Path, folder: &Path, words: &[&str]) -> Result<(i32, Value), String> {
    let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
    let mirror = Shipped::open(tree.to_owned(), pins.to_owned(), &[MIRROR])?;
    let (exit, stdout, stderr) = mirror.output(MIRROR, folder, &words)?;
    let answer = json_in(&stdout).map_err(|e| {
        let stderr = String::from_utf8_lossy(&stderr);
        format!("ended with {exit} and no JSON: {e}: {stderr}")
    })?;
    Ok((exit, answer))
}

fn judged(verdict: Result<(), Refusal>) -> Finding {
    match verdict {
        Ok(()) => accepted("Accepted".into()),
        Err(Refusal { code, because }) => refused((code, NOT_VERIFIED), because),
    }
}

impl Cases for Audit {
    const MODE: &'static str = "gate-data-02-m0-v1";

    fn names(&self) -> Vec<String> {
        let whole = WHOLE.into_iter().chain([BUDGETED, UNBUDGETED]);
        whole
            .map(str::to_owned)
            .chain(self.given.stand_ins.iter().map(|each| each.name.clone()))
            .chain([CHAIN.to_owned()])
            .chain(
                self.given
                    .chain
                    .changed
                    .iter()
                    .map(|each| each.name.clone()),
            )
            .chain(self.given.altered.iter().map(|each| each.name.clone()))
            .chain(
                self.capture
                    .endpoints
                    .iter()
                    .map(|each| each.source_id.clone()),
            )
            .collect()
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        let mut finding =
            if let Some(offer) = self.given.stand_ins.iter().find(|each| each.name == name) {
                self.stand_in(offer)?
            } else if let Some(changed) = self
                .given
                .chain
                .changed
                .iter()
                .find(|each| each.name == name)
            {
                self.chained(Some(changed.change))?
            } else if name == CHAIN {
                self.chained(None)?
            } else if let Some(change) = self.given.altered.iter().find(|each| each.name == name) {
                let evidence = self.alter(change)?;
                let judge = || evidence.judge(&self.given.frozen_roster)?.pass(&evidence);
                judged(judge())
            } else if let Some(endpoint) = self
                .capture
                .endpoints
                .iter()
                .find(|each| each.source_id == name)
            {
                accepted(line(&endpoint.row())?)
            } else if [BUDGETED, UNBUDGETED].contains(&name) {
                self.paced(name == BUDGETED)?
            } else {
                self.whole(name)?
            };
        finding.report = json!({
            "roster_digest": self.capture.roster_digest,
            "run_digest": self.capture.run_digest,
            "observed": finding.report,
        });
        Ok(finding)
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |options| {
        Audit::open(options).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
