#![forbid(unsafe_code)]
//! INT-AS-001, the part of BD-010 (§35.7): an ordinary intake through the one `Cx` call site of the shipped
//! `fquarry`, for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `--pins` is a folder with `fquarry`, `xtask` and their build records, which `tests/e2e/bd-010.sh stage` makes, and
//! `xtask::external_case` describes the other options. The inputs are in `int-as-001-intake/cases.toml`.

#[allow(
    dead_code,
    reason = "this gate starts no pinned program of another repository"
)]
mod pins;
#[allow(
    dead_code,
    reason = "the paths of this gate's commands need no template"
)]
mod shipped;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_runtime::lab_harness::{
    AdverseSchedulePoint, LabFaultInjection, LabIntakeTrace, check_lab_trace,
    run_lab_intake_schedule_with_fault, run_registered_seed_determinism_protocol,
};
use fquarry_runtime::lab_search::{
    Coverage, ScheduleSearchLimits, ScheduleSearchReport, replay_schedule, search_point,
};
use pins::{read, sha256};
use serde::Deserialize;
use serde_json::{Value, json};
use shipped::{Shipped, code, suggested};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};
use xtask::scope::{ClosureId, EXIT_VERIFY_FAILURE, TargetTriple};
use xtask::stack_admission::RuntimeWitness;
use xtask::stack_use::{
    ALLOWED_CANDIDATE_TARGETS, REFUSAL_STACK_USE_FAILED, ResolvedGraphInput, StackCheckOptions,
    StackCheckReport, TargetGraph, extract_offline_workspace_graph, run_stack_use_check,
};

const FOLDER: &str = "crates/fquarry-verify/fixtures/known_answers";
/// The host deadline of a lab run. Lab time never reaches it, so it cannot decide anything.
const LAB_DEADLINE_MS: u64 = 250;

/// `cases.toml` says what each of these is.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    seeds: String,
    adverse_seeds: String,
    search_runs: String,
    retries: String,
    delivery: BTreeMap<String, Value>,
    changed: Changed,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Changed {
    occurrence: String,
    stock: String,
}

/// The part of `gate-surf-02/cases.toml` that this gate uses as well.
#[derive(Deserialize)]
struct Shared {
    inputs: BTreeMap<String, String>,
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// The log copies `witness` from each case's report, so every case has the member.
fn finding(found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found,
        holds,
        report: json!({ "witness": null, "detail": report }),
    }
}

/// What the stack rules refuse, and otherwise a finding without a refusal.
fn stack_finding(refused: bool, found: String, report: Value) -> Finding {
    let mut finding = finding(found, true, report);
    if refused {
        finding.exit_code = EXIT_VERIFY_FAILURE;
        finding.refusal_code = Some(REFUSAL_STACK_USE_FAILED.to_owned());
    }
    finding
}

/// The stock that an answer reports.
fn stock(answer: &Value) -> String {
    let of = |member| {
        answer["data"]["balances"]["stock"][member]
            .as_str()
            .unwrap_or("?")
    };
    format!(
        "{} in stock, {} reserved, {} free",
        of("physical"),
        of("reserved"),
        of("free")
    )
}

/// The content of every file of a cell, or nothing if there is no such folder. `FENCE` is left out: it is the epoch
/// that every claim of a writer advances, a refused one too, and no part of the journal (§13.5, G-HEAD-1).
fn journal(path: &Path) -> Result<Option<BTreeMap<PathBuf, String>>, String> {
    if !path.exists() {
        return Ok(None);
    }
    let (mut found, mut folders) = (BTreeMap::new(), vec![path.to_path_buf()]);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).map_err(text)? {
            let path = entry.map_err(text)?.path();
            if path.is_dir() {
                folders.push(path);
            } else if !path.ends_with("FENCE") {
                let digest = sha256(&read(&path)?)?.as_str().to_owned();
                found.insert(path, digest);
            }
        }
    }
    Ok(Some(found))
}

/// A folder of its own for the cell and the requests of one case.
struct Cell<'a> {
    shipped: &'a Shipped,
    folder: TempDir,
}

impl Cell<'_> {
    fn path(&self) -> PathBuf {
        self.folder.path().join("cell")
    }

    fn save(&self, name: &str, value: &Value) -> Result<String, String> {
        let path = self.folder.path().join(name);
        fs::write(&path, value.to_string()).map_err(text)?;
        Ok(path.to_string_lossy().into_owned())
    }

    fn ask(&self, words: &[&str]) -> Result<Value, String> {
        let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
        self.shipped.answer(self.folder.path(), &words)
    }

    /// `fquarry <route> --cell <this cell> <more> --json`
    fn on(&self, route: &str, more: &[&str]) -> Result<Value, String> {
        let cell = self.path();
        let mut words: Vec<&str> = route.split(' ').collect();
        words.extend(["--cell", cell.to_str().ok_or("the path is not UTF-8")?]);
        words.extend(more);
        words.push("--json");
        self.ask(&words)
    }

    fn intake(&self, request: &Value, more: &[&str]) -> Result<Value, String> {
        let request = self.save("request.json", request)?;
        self.on("intake", &[&["--input", request.as_str()], more].concat())
    }

    /// How many effects the journal holds and in how many frames, then the stock that its replay gives.
    fn journal(&self) -> Result<(String, Value), String> {
        let replay = self.on("ledger replay", &[])?;
        let data = &replay["data"];
        let projected = json!({ "data": data["reservation_projection"] });
        let count = |member: &str| data[member].as_str().unwrap_or("?").to_owned();
        let found = format!(
            "{} effects in {} frames, {}",
            count("original_effects"),
            count("frames"),
            stock(&projected)
        );
        Ok((found, replay))
    }
}

struct Intake {
    shipped: Shipped,
    options: Options,
    pins: PathBuf,
    given: Given,
    scenario: Value,
    reservation: Value,
}

impl Intake {
    fn open(mut options: Options) -> Result<Self, String> {
        let pins = PathBuf::from(options.own.remove(0));
        let file = |gate: &str| {
            let path = options.tree.join(FOLDER).join(gate).join("cases.toml");
            String::from_utf8(read(&path)?).map_err(text)
        };
        let given = toml::from_str(&file("int-as-001-intake")?).map_err(text)?;
        let shared: Shared = toml::from_str(&file("gate-surf-02")?).map_err(text)?;
        let input = |name: &str| {
            let input = shared.inputs.get(name).ok_or("a shared input is missing")?;
            serde_json::from_str(input).map_err(text)
        };
        Ok(Self {
            shipped: Shipped::open(options.tree.clone(), pins.clone(), &["fquarry", "xtask"])?,
            scenario: input("scenario")?,
            reservation: input("reservation")?,
            options,
            pins,
            given,
        })
    }

    fn cell(&self) -> Result<Cell<'_>, String> {
        Ok(Cell {
            shipped: &self.shipped,
            folder: TempDir::new().map_err(text)?,
        })
    }

    /// A cell with the scenario's opening stock.
    fn opened(&self) -> Result<Cell<'_>, String> {
        let cell = self.cell()?;
        let scenario = cell.save("scenario.json", &self.scenario)?;
        let answer = cell.on("intake", &["--initialize", &scenario])?;
        match answer["exit"].as_u64() {
            Some(0) => Ok(cell),
            _ => Err(format!("the cell was not opened: {}", answer["refusal"])),
        }
    }

    /// A cell in which the reservation is committed.
    fn reserved(&self) -> Result<Cell<'_>, String> {
        let cell = self.opened()?;
        let answer = cell.intake(&self.reservation, &[])?;
        match answer["status"].as_str() {
            Some("CommittedSim") => Ok(cell),
            _ => Err(format!("nothing was reserved: {}", answer["refusal"])),
        }
    }

    fn delivery(&self) -> Value {
        let mut request = self.reservation.clone();
        for (member, value) in &self.given.delivery {
            request[member] = value.clone();
        }
        request
    }

    fn target(own: bool) -> Result<TargetTriple, String> {
        let is_own = |target: &str| target.starts_with(std::env::consts::ARCH);
        let mut targets = ALLOWED_CANDIDATE_TARGETS.iter();
        let target = targets.find(|target| is_own(target) == own);
        target
            .map(|&target| TargetTriple(target.to_owned()))
            .ok_or_else(|| "this host is none of the two native targets".to_owned())
    }

    fn resolved(&self, target: &TargetTriple) -> Result<ResolvedGraphInput, String> {
        extract_offline_workspace_graph(&self.options.tree, ClosureId::Main, target.clone())
    }

    /// `check-stack-use` of the tree for one target, or of `graph` in place of the tree's own.
    fn stack(&self, target: &TargetTriple, graph: Option<ResolvedGraphInput>) -> StackCheckReport {
        let mut options = StackCheckOptions::for_repo(
            self.options.tree.clone(),
            target.clone(),
            std::env::vars().collect(),
        );
        options
            .runner_kind_raw
            .clone_from(&self.options.runner_kind);
        options.runner_host.clone_from(&self.options.runner_host);
        options.graph_override = graph;
        run_stack_use_check(&options)
    }

    fn graph_of(&self, target: &TargetTriple) -> Result<TargetGraph, String> {
        let mut report = self.stack(target, None);
        match (report.exit_code, report.target_graphs.pop()) {
            (0, Some(graph)) => Ok(graph),
            _ => Err(format!("{}: {:?}", target.0, report.violations)),
        }
    }

    /// For each target the runtime packages and the crates that depend on one of them.
    fn graph(&self) -> Result<Finding, String> {
        let (mut found, mut graphs) = (Vec::new(), Vec::new());
        for &target in ALLOWED_CANDIDATE_TARGETS {
            let target = TargetTriple(target.to_owned());
            let graph = self.graph_of(&target)?;
            let ids = &graph.runtime_package_ids;
            let packages: Vec<_> = ids
                .iter()
                .map(|id| id.rsplit('#').next().unwrap_or(id))
                .collect();
            let users: BTreeSet<_> = self
                .resolved(&target)?
                .nodes
                .into_iter()
                .filter(|node| node.dependencies.iter().any(|id| ids.contains(id)))
                .map(|node| node.name)
                .collect();
            let users: Vec<_> = users.into_iter().collect();
            found.push(format!(
                "{}: {} in {}",
                target.0,
                packages.join(" and "),
                users.join(" and ")
            ));
            graphs.push(graph);
        }
        found.sort();
        Ok(finding(found.join(", "), true, json!(graphs)))
    }

    /// The tree's graph with a second runtime package beside the one it has.
    fn second_runtime(&self) -> Result<Finding, String> {
        let target = Self::target(true)?;
        let mut graph = self.resolved(&target)?;
        let mut second = graph
            .nodes
            .iter()
            .find(|node| node.name == "asupersync")
            .cloned()
            .ok_or("the graph has no asupersync")?;
        second.id.push_str("-second");
        second.version.push_str("-second");
        graph.nodes.push(second);
        let report = self.stack(&target, Some(graph));
        let kinds: Vec<_> = report
            .violations
            .iter()
            .map(|violation| format!("{:?}", violation.kind))
            .collect();
        Ok(Finding {
            exit_code: report.exit_code,
            refusal_code: report.refusal_code,
            ..finding(kinds.join(", "), true, json!(report.violations))
        })
    }

    fn lab_seeds(&self) -> Result<Finding, String> {
        let count = self.given.seeds.parse().map_err(text)?;
        // The protocol panics at the first seed whose two runs differ or whose trace breaks a requirement.
        let protocol = std::panic::catch_unwind(|| run_registered_seed_determinism_protocol(count))
            .map_err(|_| "a seed broke the protocol")?;
        let found = format!(
            "{} of {count} pairs over {} schedules, zero-miss bound {:.7} {}",
            protocol.replay_pairs_passed,
            protocol.schedules_covered,
            protocol.one_sided_95_zero_miss_bound,
            protocol.bound_scope
        );
        let orders = json!(protocol.distinct_orders);
        Ok(finding(found, protocol.deterministic_parity, orders))
    }

    /// What each adverse schedule leaves: effects, refusal, exit code. With a planted defect, the first requirement
    /// that a trace breaks.
    fn lab_adverse(&self, fault: LabFaultInjection) -> Result<Finding, String> {
        let seeds: u64 = self.given.adverse_seeds.parse().map_err(text)?;
        let (mut ends, mut violated, mut head_last, mut report) =
            (Vec::new(), None, true, Vec::new());
        for &point in AdverseSchedulePoint::ALL {
            let mut seen = BTreeSet::new();
            for seed in 0..seeds {
                let trace = run_lab_intake_schedule_with_fault(seed, point, LAB_DEADLINE_MS, fault);
                seen.insert(end_of(&trace));
                head_last &= is_head_last(&trace);
                let broken = check_lab_trace(&trace).err();
                if seed == 0 || (broken.is_some() && violated.is_none()) {
                    report.push(json!({ "point": point, "seed": seed, "violated": broken,
                                        "steps": trace.interleaving_steps }));
                }
                violated = violated.or(broken);
            }
            let seen: Vec<_> = seen.into_iter().collect();
            ends.push(format!("{point:?} {}", seen.join(" or ")));
        }
        let planted = fault != LabFaultInjection::None;
        Ok(match violated {
            Some(violated) => stack_finding(true, violated, json!(report)),
            None if planted => finding("no trace shows the defect".into(), true, json!(report)),
            None => finding(ends.join(", "), head_last, json!(report)),
        })
    }

    fn search_limits(&self) -> Result<ScheduleSearchLimits, String> {
        Ok(ScheduleSearchLimits {
            max_runs: self.given.search_runs.parse().map_err(text)?,
            ..ScheduleSearchLimits::REGISTERED
        })
    }

    /// The schedules of every point one by one, each of them once and under the requirements of the seeds.
    fn lab_search(&self) -> Result<Finding, String> {
        let limits = self.search_limits()?;
        let search = |&point| Ok(search_point(limits, point, LabFaultInjection::None)?.0);
        let points: Result<Vec<_>, String> = AdverseSchedulePoint::ALL.iter().map(search).collect();
        let report = ScheduleSearchReport::new(limits, points?);
        let reached: BTreeSet<_> = report
            .points
            .iter()
            .map(|each| {
                let coverage = match each.search.coverage {
                    Coverage::Exhausted => "exhausted",
                    Coverage::Bounded => "bounded",
                };
                let schedules = each.search.completed_schedules;
                format!("{schedules} schedules each, {coverage}")
            })
            .collect();
        let reached: Vec<_> = reached.into_iter().collect();
        Ok(match report.check() {
            Ok(()) => finding(
                format!(
                    "{} points, {}, none fails",
                    report.points.len(),
                    reached.join(" or ")
                ),
                true,
                json!(report),
            ),
            Err(why) => stack_finding(true, why, json!(report)),
        })
    }

    /// The same search in a program that releases the reservation before it reaps the worker, in one order only. The
    /// search has to meet that order, and the schedule that it saves has to replay the defect, and nothing without it.
    fn lab_search_planted(&self) -> Result<Finding, String> {
        let point = AdverseSchedulePoint::NormalCommit;
        let fault = LabFaultInjection::PlantedReleaseBeforeReap;
        let (search, failing) = search_point(self.search_limits()?, point, fault)?;
        let Some(failing) = failing else {
            let found = "no schedule shows the defect".to_owned();
            return Ok(finding(found, true, json!(search)));
        };
        let saved = failing
            .schedule
            .to_canonical_bytes()
            .map_err(|refused| format!("the schedule could not be saved: {refused:?}"))?;
        let again = replay_schedule(&saved, point, fault)?.err();
        let without = replay_schedule(&saved, point, LabFaultInjection::None)?.err();
        let holds = again.as_ref() == Some(&failing.message) && without.is_none();
        let report = json!({ "search": search, "found_in_run": failing.run, "replayed": again,
                             "replayed_without_the_defect": without });
        Ok(Finding {
            holds,
            ..stack_finding(true, failing.message, report)
        })
    }

    fn normal(&self) -> Result<Finding, String> {
        let cell = self.opened()?;
        let answer = cell.intake(&self.reservation, &[])?;
        let data = &answer["data"];
        let runtime = &data["runtime"];
        let found = format!(
            "{} {}, {} frame, {}@{}, {}",
            answer["status"].as_str().unwrap_or("?"),
            data["append_kind"].as_str().unwrap_or("?"),
            data["appended_frames"].as_str().unwrap_or("?"),
            runtime["engine"].as_str().unwrap_or("?"),
            runtime["version"].as_str().unwrap_or("?"),
            stock(&answer)
        );
        let holds = answer["exit"] == 0 && runtime["live_cx"] == true && data["new_effect"] == true;
        Ok(finding(found, holds, answer))
    }

    /// Deliver the reserved tons, lose the acknowledgement, ask with the command that the answer suggests, and send
    /// the same delivery again and again.
    fn lost_ack(&self) -> Result<Finding, String> {
        let (cell, delivery) = (self.reserved()?, self.delivery());
        let lost = cell.intake(&delivery, &["--withhold-ack"])?;
        let words = suggested(&lost);
        let told = self.shipped.answer(cell.folder.path(), &words)?;
        let settled = words.starts_with(&["action".to_owned(), "status".to_owned()])
            && told["data"]["identity"] == delivery["identity"]
            && told["data"]["appended_frames"] == "0";
        let tries: u64 = self.given.retries.parse().map_err(text)?;
        let mut same = 0;
        for _ in 0..tries {
            let again = cell.intake(&delivery, &[])?;
            let (data, first) = (&again["data"], &told["data"]);
            let retried = again["exit"] == 0
                && data["append_kind"] == "ExactRetry"
                && data["appended_frames"] == "0"
                && data["new_effect"] == false
                && data["head"] == first["head"]
                && data["receipt"] == first["receipt"];
            same += u64::from(retried);
        }
        let (journal, replay) = cell.journal()?;
        let found = format!(
            "{} {}, then {} is {}, {same} of {tries} exact retries, {journal}",
            lost["exit"],
            code(&lost).unwrap_or("?"),
            told["data"]["identity"]["occurrence"]
                .as_str()
                .unwrap_or("?"),
            told["data"]["status"].as_str().unwrap_or("?"),
        );
        let report = json!({ "lost": lost, "told": told, "replay": replay });
        Ok(finding(found, settled, report))
    }

    /// The delivery under a new occurrence: a record of its own, and no second debit.
    fn new_occurrence(&self) -> Result<Finding, String> {
        let (cell, mut delivery) = (self.reserved()?, self.delivery());
        let first = cell.intake(&delivery, &[])?;
        delivery["identity"]["occurrence"] = json!(self.given.changed.occurrence);
        let second = cell.intake(&delivery, &[])?;
        let (journal, _) = cell.journal()?;
        let kind = second["data"]["append_kind"].as_str().unwrap_or("?");
        let holds = second["data"]["new_effect"] == false
            && first["data"]["receipt"] == second["data"]["receipt"]
            && first["data"]["receipt"].is_object();
        Ok(finding(format!("{kind}, {journal}"), holds, second))
    }

    /// The answer that `e2e-log run` of the shipped `xtask` observed, bound to the graph of this host's target, and
    /// then compared with the graph of the target `own` or the other one.
    fn witness(&self, own: bool) -> Result<Finding, String> {
        let cell = self.opened()?;
        let folder = cell.folder.path();
        let path = |name: &str| folder.join(name).to_string_lossy().into_owned();
        let roster = json!({ "schema": "fquarry.step_roster.v1", "roster_id": "int-as-001-intake.witness",
                             "steps": [{ "step": "intake", "world": "Sim", "required_detail_fields": [] }] });
        let roster = cell.save("roster.json", &roster)?;
        let request = cell.save("request.json", &self.reservation)?;
        let (log, answer) = (path("steps.jsonl"), path("answer.json"));
        let program = self.pins.join("fquarry").to_string_lossy().into_owned();
        let logger = |verb: &str, more: &[&str]| {
            let common = [
                "e2e-log", verb, "--log", &log, "--roster", &roster, "--run-id",
            ];
            let words = [&common, &["int-as-001-intake"][..], more].concat();
            let words: Vec<String> = words.into_iter().map(str::to_owned).collect();
            match self.shipped.output("xtask", folder, &words)? {
                (0, ..) => Ok(()),
                (exit, stdout, _) => Err(format!(
                    "e2e-log {verb} came to {exit}: {}",
                    String::from_utf8_lossy(&stdout)
                )),
            }
        };
        logger("begin", &[])?;
        let input = format!("request={request}");
        let step = [
            "--step",
            "intake",
            "--world",
            "Sim",
            "--expect-exit",
            "0",
            "--input",
            &input,
            "--stdout-file",
            &answer,
            "--",
            &program,
            "intake",
            "--cell",
            &path("cell"),
            "--input",
            &request,
            "--json",
        ];
        logger("run", &step)?;
        let log = String::from_utf8(read(Path::new(&log))?).map_err(text)?;
        let graph = self.graph_of(&Self::target(true)?)?;
        let witness = RuntimeWitness::from_run(&graph, &read(Path::new(&answer))?, &log)?;
        let differences = witness.differences(&self.graph_of(&Self::target(own)?)?);
        let of_target = differences
            .iter()
            .any(|difference| difference.detail.contains("witness target"));
        let found = if of_target {
            "the witness is of another target".to_owned()
        } else {
            let package = graph.runtime_package_ids[0]
                .rsplit('#')
                .next()
                .unwrap_or("?");
            format!(
                "{} {} {} on {package}",
                witness.command, witness.occurrence, witness.effect
            )
        };
        let mut finding = stack_finding(!differences.is_empty(), found, json!(differences));
        finding.report["witness"] = json!(witness);
        Ok(finding)
    }

    /// A command that `fquarry` refuses, and whether the journal, or its absence, is the same afterwards.
    fn refused(&self, case: &str) -> Result<Finding, String> {
        let cell = match case {
            "missing-cell" | "scenario-not-synthetic" => self.cell()?,
            _ => self.reserved()?,
        };
        if case == "damaged-frame" {
            self.shipped.damage(cell.folder.path(), &cell.path())?;
        }
        let before = journal(&cell.path())?;
        let answer = match case {
            "changed-payload" => {
                let mut request = self.reservation.clone();
                request["operation"]["Reserve"]["amounts"]["stock"] =
                    json!(self.given.changed.stock);
                cell.intake(&request, &[])?
            }
            "scenario-not-synthetic" => {
                let mut scenario = self.scenario.clone();
                scenario["synthetic"] = json!(false);
                let scenario = cell.save("scenario.json", &scenario)?;
                cell.on("intake", &["--initialize", &scenario])?
            }
            "unregistered-verb" => cell.on("intake again", &[])?,
            _ => cell.intake(&self.reservation, &[])?,
        };
        let found = if journal(&cell.path())? == before {
            "the journal is the same"
        } else {
            "the journal changed"
        };
        let exit = answer["exit"]
            .as_i64()
            .and_then(|exit| exit.try_into().ok());
        Ok(Finding {
            exit_code: exit.ok_or("the answer has no exit code")?,
            refusal_code: answer["refusal"]["code"].as_str().map(str::to_owned),
            ..finding(found.to_owned(), true, answer)
        })
    }
}

/// How a lab run ended: its effects, its refusal and its exit code.
fn end_of(trace: &LabIntakeTrace) -> String {
    let refusal = trace.refusal_code.as_deref().unwrap_or("accepted");
    let effects = trace.committed_effects_after_resolution;
    format!("{effects} {refusal} {}", trace.exit_code)
}

/// Whether the head was replaced after everything that it names and before anybody was told.
fn is_head_last(trace: &LabIntakeTrace) -> bool {
    match (trace.object_write_seq, trace.head_replace_seq) {
        (Some(object), Some(head)) => object < head && trace.ack_seq.is_none_or(|ack| head < ack),
        (None, None) => trace.ack_seq.is_none(),
        _ => false,
    }
}

struct Gate(Result<Intake, String>);

impl Cases for Gate {
    const MODE: &'static str = "int-as-001-intake-m0-v1";

    fn names(&self) -> Vec<String> {
        [
            "graph",
            "second-runtime",
            "lab-seeds",
            "lab-adverse",
            "lab-root-first",
            "lab-double-commit",
            "lab-search",
            "lab-search-planted",
            "normal",
            "witness",
            "witness-of-another-target",
            "lost-ack",
            "new-occurrence",
            "changed-payload",
            "missing-cell",
            "scenario-not-synthetic",
            "damaged-frame",
            "unregistered-verb",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let intake = self.0.as_ref().map_err(String::clone)?;
        match case {
            "graph" => intake.graph(),
            "second-runtime" => intake.second_runtime(),
            "lab-seeds" => intake.lab_seeds(),
            "lab-adverse" => intake.lab_adverse(LabFaultInjection::None),
            "lab-root-first" => intake.lab_adverse(LabFaultInjection::PlantedRootFirst),
            "lab-double-commit" => intake.lab_adverse(LabFaultInjection::PlantedDoubleCommit),
            "lab-search" => intake.lab_search(),
            "lab-search-planted" => intake.lab_search_planted(),
            "normal" => intake.normal(),
            "witness" => intake.witness(true),
            "witness-of-another-target" => intake.witness(false),
            "lost-ack" => intake.lost_ack(),
            "new-occurrence" => intake.new_occurrence(),
            "changed-payload"
            | "missing-cell"
            | "scenario-not-synthetic"
            | "damaged-frame"
            | "unregistered-verb" => intake.refused(case),
            other => Err(format!("unknown case `{other}`")),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |options| Gate(Intake::open(options)))
}
