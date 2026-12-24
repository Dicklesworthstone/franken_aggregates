#![forbid(unsafe_code)]
//! GATE-SUB-STABLE-01 and GATE-STACK-USE-01 at M0 (BD-066), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `xtask::external_case` describes the common options. `--archives` is the folder that `tests/e2e/bd-066.sh evidence`
//! filled: `inputs.json` with the digest of each file, and for each native target what `bd-066.sh here` saw there, the
//! intake of BD-010 in `intake/` and the builds and commands in `native/`. The locks, the graphs and the toolchain come
//! from the tree under test. No case starts a program, so any machine can judge both targets.
//!
//! The cases are the steps of BD-066. One that needs something from a native run holds only if that run was at this
//! very tree. `cases.toml` names the registered runners, the step that ran each crate, and the fault of each control.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::ExitCode as Ended;
use fquarry_wire::steplog::{StepRecord, StepRoster, blake3_digest, check_jsonl_str};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use xtask::canonical::canonical_json_digest;
use xtask::external_case::{self, Cases, Finding, Options};
use xtask::scope::{ClosureId, TargetTriple, hash_source_tree};
use xtask::stack_admission::{
    ARCHIVE_DIGEST_CHECK_GATE, ConsumeRowEvidence, LiveStackAdmissionInput,
    LiveStackAdmissionReport, RowAdmissionState, RuntimeWitness, SelectedToolchainPath,
    crate_name_from_record, evaluate_live_stack_admission,
};
use xtask::stack_use::{
    ALLOWED_CANDIDATE_TARGETS, CandidateBuildReceipt, CandidateBuildStatus, Posture,
    REFUSAL_STACK_USE_FAILED, ReceiptRef, ResolvedGraphInput, StackCheckOptions, StackViolation,
    TargetGraph, extract_offline_workspace_graph, parse_and_validate_stack_lock,
    run_stack_use_check,
};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-sub-stable-01/cases.toml";
const INTAKE_ROSTER: &str = "crates/fquarry-runtime/tests/fixtures/bd010_roster.json";
const NATIVE_ROSTER: &str = "crates/xtask/tests/fixtures/bd066_native_roster.json";

const CASES: [&str; 8] = [
    "load-lock",
    "build-stable-aarch64",
    "build-stable-x86_64",
    "feature-union",
    "match-witness-aarch64",
    "match-witness-x86_64",
    "check-stack-use",
    "admit-rows",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    runners: BTreeMap<String, String>,
    seen_by: BTreeMap<String, String>,
    controls: Vec<Control>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Control {
    name: String,
    #[serde(default)]
    copy: BTreeMap<String, String>,
    set: BTreeMap<String, Value>,
    says: Vec<String>,
}

/// What one native target left, and its graph in the tree under test.
struct Native {
    graph: TargetGraph,
    receipt: CandidateBuildReceipt,
    /// The receipt as `candidate` printed it.
    printed: Vec<u8>,
    log: String,
    steps: BTreeMap<String, (StepRecord, ReceiptRef)>,
    witness: RuntimeWitness,
    /// The answer of the intake that the witness is about, its log up to there, and the whole log.
    intake: (Vec<u8>, String, String),
}

struct Gate {
    options: Options,
    given: Given,
    /// In the order of `ALLOWED_CANDIDATE_TARGETS`.
    natives: Vec<Native>,
    /// The graphs of the tree, main closure first.
    live: Vec<ResolvedGraphInput>,
    good: LiveStackAdmissionInput,
}

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn utf8(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes).map_err(text)
}

fn json_of<T: DeserializeOwned>(what: &str, bytes: &[u8]) -> Result<T, String> {
    serde_json::from_slice(bytes).map_err(|e| format!("{what}: {e}"))
}

/// An error unless `log` holds every step of the roster in order and each record links to the one before it.
fn complete(tree: &Path, roster: &str, log: &str) -> Result<(), String> {
    let budget = DecodeBudget::standard();
    let roster = StepRoster::from_strict_json(&read(&tree.join(roster))?, budget).map_err(text)?;
    check_jsonl_str(log, &roster, budget)
        .map(|_| ())
        .map_err(text)
}

impl Native {
    fn open(tree: &Path, folder: &Path, target: &str, host: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Listed {
            files: BTreeMap<String, String>,
        }
        #[derive(Deserialize)]
        struct Printed {
            receipt: CandidateBuildReceipt,
        }
        let listed: Listed = json_of("inputs.json", &read(&folder.join("inputs.json"))?)?;
        let file = |name: &str| {
            let name = format!("{target}/{name}");
            let bytes = read(&folder.join(&name))?;
            let digest = blake3_digest(&bytes);
            if listed.files.get(&name).map(String::as_str) != Some(digest.as_str()) {
                return Err(format!("{name} is not the file that inputs.json lists"));
            }
            Ok(bytes)
        };

        let budget = DecodeBudget::standard();
        let log = utf8(file("native/steps.jsonl")?)?;
        let mut steps = BTreeMap::new();
        for line in log.lines() {
            let (record, _) =
                StepRecord::from_strict_json(line.as_bytes(), budget).map_err(text)?;
            let digest = record.record_digest(budget).map_err(text)?;
            steps.insert(
                record.step.clone(),
                (record, ReceiptRef(format!("step:{digest}"))),
            );
        }
        let printed = file("native/candidate.json")?;
        let checked = run_stack_use_check(&check_options(tree, target, host));
        Ok(Self {
            graph: checked.target_graphs.into_iter().next().ok_or_else(|| {
                format!(
                    "the tree gives no graph of {target}: {:?}",
                    checked.violations
                )
            })?,
            receipt: json_of::<Printed>("candidate.json", &printed)?.receipt,
            printed,
            log,
            steps,
            witness: json_of("witness.json", &file("native/witness.json")?)?,
            intake: (
                file("intake/normal.json")?,
                utf8(file("intake/steps-before-witness.jsonl")?)?,
                utf8(file("intake/smoke_log.jsonl")?)?,
            ),
        })
    }

    /// What the record of `step` says of its inputs' digests.
    fn read_by(&self, step: &str) -> Vec<&str> {
        self.steps
            .get(step)
            .and_then(|(record, _)| record.detail.get("observation")?.get("input_digests"))
            .and_then(Value::as_object)
            .map(|inputs| inputs.values().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    }

    /// The report of a case about this target. The records of the smoke log copy its fields.
    fn report(&self, fields: Value) -> Value {
        let graph = &self.graph;
        let mut report = json!({
            "target": graph.target,
            "toolchain": graph.toolchain,
            "lock_digest": graph.lock_digest,
            "graph_digest": graph.graph_digest,
            "feature_union_digest": graph.feature_union_digest,
            "runtime_package_ids": graph.runtime_package_ids.len(),
            "receipt_id": self.witness.receipt_id,
            "rows": null,
        });
        if let (Some(report), Value::Object(fields)) = (report.as_object_mut(), fields) {
            report.extend(fields);
        }
        report
    }

    /// A finding that holds if every claim does. The report names the others.
    fn judged(&self, found: String, claims: &[(&str, bool)]) -> Finding {
        let untrue: Vec<&str> = claims
            .iter()
            .filter(|(_, holds)| !holds)
            .map(|(claim, _)| *claim)
            .collect();
        Finding {
            exit_code: if untrue.is_empty() { 0 } else { 8 },
            refusal_code: None,
            found,
            holds: untrue.is_empty(),
            report: self.report(json!({ "not_true": untrue })),
        }
    }

    /// The candidate build succeeded on the registered runner, at this tree, in a log without a gap.
    fn build(&self, tree: &Path, host: &str, live: &[ResolvedGraphInput]) -> Finding {
        let receipt = &self.receipt;
        let mut unreadable = Vec::new();
        let source = hash_source_tree(tree, &mut unreadable);
        let ran = |step: &str| self.steps.get(step).map(|(record, _)| record);
        let built = ran("build").is_some_and(|build| {
            build.command.starts_with("cargo build --locked ")
                && build.command.ends_with(" -p fquarry-runtime")
        });
        let locks = self.read_by("build");
        let printed = blake3_digest(&self.printed);
        let claims = [
            (
                "the native log is complete",
                complete(tree, NATIVE_ROSTER, &self.log).is_ok(),
            ),
            (
                "every native step ended with exit 0",
                self.steps
                    .values()
                    .all(|(record, _)| record.exit_code == Ended::Ok),
            ),
            ("`build` built the runtime from the lock", built),
            (
                "`build` read both locks of this tree",
                live.iter()
                    .all(|graph| locks.contains(&graph.lock_digest.to_hex().as_str())),
            ),
            (
                "the receipt is what `candidate` printed",
                ran("candidate")
                    .is_some_and(|step| step.output_digests.values().any(|d| *d == printed)),
            ),
            (
                "the build was of this tree",
                unreadable.is_empty() && receipt.build_manifest.source_tree == source,
            ),
            (
                "the build has the graph of this tree",
                receipt.target_graph == self.graph,
            ),
            (
                "the build ran on the registered runner",
                receipt.runner.host == host,
            ),
        ];
        let status = match &receipt.status {
            CandidateBuildStatus::Succeeded => "Succeeded".to_owned(),
            other => format!("{other:?}"),
        };
        let channel = &receipt.toolchain.channel;
        self.judged(format!("{status}, {channel}, {}", receipt.profile), &claims)
    }

    /// The witness is the one that the recorded intake gives for the graph of this tree.
    fn witnessed(&self, tree: &Path) -> Finding {
        let (answer, before, whole) = &self.intake;
        let rebuilt = RuntimeWitness::from_run(&self.graph, answer, before);
        let claims = [
            (
                "the intake log is complete",
                complete(tree, INTAKE_ROSTER, whole).is_ok(),
            ),
            (
                "the witness follows the first steps of that log",
                whole.starts_with(before.as_str()),
            ),
            (
                "the recorded intake gives this witness for the graph of this tree",
                rebuilt.as_ref() == Ok(&self.witness),
            ),
            (
                "the witness is for the graph of the build",
                self.witness
                    .differences(&self.receipt.target_graph)
                    .is_empty(),
            ),
        ];
        self.judged(self.witness.runtime_package_ids.join(", "), &claims)
    }
}

fn check_options(tree: &Path, target: &str, host: &str) -> StackCheckOptions {
    let target = TargetTriple(target.to_owned());
    let mut options = StackCheckOptions::for_repo(tree.to_path_buf(), target, BTreeMap::new());
    options.runner_kind_raw = "rch".to_owned();
    options.runner_host = host.to_owned();
    options
}

/// The kinds of these violations, or that there is none.
fn kinds(violations: &[StackViolation]) -> String {
    let kinds: BTreeSet<String> = violations
        .iter()
        .map(|violation| format!("{:?}", violation.kind))
        .collect();
    if kinds.is_empty() {
        return "holds".to_owned();
    }
    kinds.into_iter().collect::<Vec<_>>().join(", ")
}

impl Gate {
    fn open(options: Options) -> Result<Self, String> {
        let tree = options.tree.as_path();
        let folder = Path::new(options.own.first().ok_or("no --archives")?);
        let given: Given = toml::from_str(&utf8(read(&tree.join(GIVEN))?)?)
            .map_err(|e| format!("{GIVEN}: {e}"))?;
        let natives = ALLOWED_CANDIDATE_TARGETS
            .iter()
            .map(|target| {
                let host = given
                    .runners
                    .get(*target)
                    .ok_or_else(|| format!("no runner of {target} is registered"))?;
                Native::open(tree, folder, target, host)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let last = natives.last().ok_or("no target")?;
        // One lockfile per closure: which target is named changes no direct dependency.
        let live = [ClosureId::Main, ClosureId::Ingest]
            .into_iter()
            .map(|closure| {
                extract_offline_workspace_graph(tree, closure, last.graph.target.clone())
            })
            .collect::<Result<Vec<_>, _>>()?;
        let lock = utf8(read(&tree.join("franken-stack.lock"))?)?;
        let good = LiveStackAdmissionInput {
            lock: parse_and_validate_stack_lock(&lock).map_err(|found| format!("{found:?}"))?,
            stable_receipts: natives.iter().map(|each| each.receipt.clone()).collect(),
            stable_witnesses: natives.iter().map(|each| each.witness.clone()).collect(),
            nightly_fallback_receipts: Vec::new(),
            nightly_fallback_witnesses: Vec::new(),
            row_evidence: given
                .seen_by
                .iter()
                .map(|(row, step)| ConsumeRowEvidence {
                    row_id: row.clone(),
                    behavior_witness: last.steps.get(step).map(|(_, record)| record.clone()),
                    kill_sub_runtime_std_witness: None,
                })
                .collect(),
            step_logs: natives.iter().map(|each| each.log.clone()).collect(),
            registered_runner_hosts: given.runners.values().cloned().collect(),
        };
        Ok(Self {
            options,
            given,
            natives,
            live,
            good,
        })
    }

    fn native(&self, case: &str) -> Result<&Native, String> {
        let arch = case.rsplit('-').next().unwrap_or(case);
        self.natives
            .iter()
            .find(|native| native.graph.target.0.starts_with(arch))
            .ok_or_else(|| format!("no target for `{case}`"))
    }

    fn last(&self) -> Result<&Native, String> {
        self.natives.last().ok_or_else(|| "no target".to_owned())
    }

    fn lock(&self) -> Result<Finding, String> {
        let mut rows: Vec<String> = self
            .good
            .lock
            .records
            .iter()
            .filter(|row| row.posture == Posture::Consume)
            .map(|row| {
                let (name, class) = (crate_name_from_record(row), row.fallback.row_class);
                format!("{}:{name} {class:?}", row.consumer.0)
            })
            .collect();
        rows.sort();
        Ok(self.last()?.judged(rows.join(", "), &[]))
    }

    fn features(&self) -> Result<Finding, String> {
        let unions: BTreeSet<Vec<&str>> = self
            .natives
            .iter()
            .flat_map(|native| [&native.graph, &native.receipt.target_graph])
            .map(|graph| {
                let union = graph.feature_union.get("asupersync");
                union.into_iter().flatten().map(String::as_str).collect()
            })
            .collect();
        let found: Vec<String> = unions.iter().map(|union| union.join(", ")).collect();
        Ok(self.last()?.judged(found.join(" or "), &[]))
    }

    fn check(&self) -> Result<Finding, String> {
        let mut found = Vec::new();
        let mut violations = Vec::new();
        for (target, host) in &self.given.runners {
            let checked = run_stack_use_check(&check_options(&self.options.tree, target, host));
            found.push(format!("{target} {}", kinds(&checked.violations)));
            violations.extend(checked.violations);
        }
        let sound = violations.is_empty();
        Ok(Finding {
            exit_code: if sound { 0 } else { 8 },
            refusal_code: (!sound).then(|| REFUSAL_STACK_USE_FAILED.to_owned()),
            found: found.join("; "),
            holds: sound,
            report: self.last()?.report(json!({ "violations": violations })),
        })
    }

    /// Each row as `<consumer>:<crate> by <step>`, or that it is withheld or blocked.
    fn rows(&self, report: &LiveStackAdmissionReport) -> Result<Vec<String>, String> {
        let native = self.last()?;
        let mut rows: Vec<String> = report
            .gate_stack_use_01
            .decisions
            .iter()
            .map(|decision| {
                let state = match &decision.state {
                    RowAdmissionState::Admitted {
                        admission_witness, ..
                    } => {
                        let step = native
                            .steps
                            .iter()
                            .find(|(_, (_, record))| record == admission_witness)
                            .map(|(step, _)| step);
                        let run = self
                            .natives
                            .iter()
                            .find(|each| each.witness.receipt_id == *admission_witness)
                            .map(|each| &each.witness.command);
                        match step.or(run) {
                            Some(by) => format!("by {by}"),
                            None => format!("by the unknown {}", admission_witness.0),
                        }
                    }
                    RowAdmissionState::CandidateNarrowedScope { .. } => "withheld".to_owned(),
                    RowAdmissionState::BlockedRequired { .. } => "blocked".to_owned(),
                };
                format!("{} {state}", decision.row_id)
            })
            .collect();
        rows.sort();
        Ok(rows)
    }

    fn admission(&self) -> Result<Finding, String> {
        let report = evaluate_live_stack_admission(&self.good, &self.live);
        let (stable, stack) = (&report.gate_sub_stable_01, &report.gate_stack_use_01);
        let rows = self.rows(&report)?;
        let claims = [
            (
                "both stable targets matched",
                stable.selected_path == SelectedToolchainPath::Stable2Of2
                    && stable.matched_targets == ALLOWED_CANDIDATE_TARGETS,
            ),
            (
                "no row waits for an evidence bundle, and the record names the later archive check",
                stack
                    .decisions
                    .iter()
                    .all(|row| row.plan_evidence_bundle.is_none())
                    && stack.archive_check_gate == ARCHIVE_DIGEST_CHECK_GATE,
            ),
            ("both gates accept", report.exit_code == 0),
        ];
        let mut finding = self.last()?.judged(rows.join(", "), &claims);
        finding.report["receipt_id"] = json!(stable.matched_witness_ids);
        finding.report["rows"] = json!(rows);
        finding.report["violations"] = json!([stable.violations, stack.violations]);
        Ok(finding)
    }

    /// The good input with the control's fault, and with every id and digest that depends on it made to fit.
    fn planted(&self, control: &Control) -> Result<LiveStackAdmissionInput, String> {
        let mut input = serde_json::to_value(&self.good).map_err(text)?;
        let missing = |place: &str| format!("{}: the input has no `{place}`", control.name);
        for (to, from) in &control.copy {
            let value = input.pointer(from).cloned().ok_or_else(|| missing(from))?;
            *input.pointer_mut(to).ok_or_else(|| missing(to))? = value;
        }
        for (place, value) in &control.set {
            let old = input.pointer_mut(place).ok_or_else(|| missing(place))?;
            if old == value {
                return Err(format!("{}: `{place}` is that already", control.name));
            }
            *old = value.clone();
        }
        let mut input: LiveStackAdmissionInput = serde_json::from_value(input).map_err(text)?;
        for receipt in input
            .stable_receipts
            .iter_mut()
            .chain(&mut input.nightly_fallback_receipts)
        {
            let graph = &mut receipt.target_graph;
            graph.feature_union_digest = canonical_json_digest(&graph.feature_union)?;
        }
        for witness in input
            .stable_witnesses
            .iter_mut()
            .chain(&mut input.nightly_fallback_witnesses)
        {
            witness.receipt_id = witness.own_receipt_id()?;
        }
        Ok(input)
    }

    fn control(&self, control: &Control) -> Result<Finding, String> {
        let report = evaluate_live_stack_admission(&self.planted(control)?, &self.live);
        let (stable, stack) = (&report.gate_sub_stable_01, &report.gate_stack_use_01);
        let rows = self.rows(&report)?;
        let blocked: Vec<&str> = rows
            .iter()
            .filter_map(|row| row.strip_suffix(" blocked"))
            .collect();
        let details: Vec<&str> = [&stable.violations, &stack.violations]
            .into_iter()
            .flatten()
            .map(|violation| violation.detail.as_str())
            .collect();
        Ok(Finding {
            exit_code: report.exit_code,
            refusal_code: stable
                .refusal_code
                .clone()
                .or_else(|| stack.refusal_code.clone()),
            found: format!(
                "{} {}; {} {}; blocked: {}",
                stable.gate,
                kinds(&stable.violations),
                stack.gate,
                kinds(&stack.violations),
                blocked.join(", ")
            ),
            holds: control
                .says
                .iter()
                .all(|word| details.iter().any(|detail| detail.contains(word))),
            report: self
                .last()?
                .report(json!({ "rows": rows, "violations": details })),
        })
    }
}

/// The gate, or why it could not be opened: then every case ends with exit 5.
struct StackAdmission(Result<Gate, String>);

impl Cases for StackAdmission {
    const MODE: &'static str = "bd-066-m0-v1";

    fn names(&self) -> Vec<String> {
        let Ok(Gate { given, .. }) = &self.0 else {
            return vec![String::new()];
        };
        let controls = given.controls.iter().map(|control| control.name.clone());
        CASES
            .map(str::to_owned)
            .into_iter()
            .chain(controls)
            .collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let gate = self.0.as_ref().map_err(String::clone)?;
        let tree = gate.options.tree.as_path();
        match case {
            "load-lock" => gate.lock(),
            "build-stable-aarch64" | "build-stable-x86_64" => {
                let native = gate.native(case)?;
                let host = &gate.given.runners[&native.graph.target.0];
                Ok(native.build(tree, host, &gate.live))
            }
            "feature-union" => gate.features(),
            "match-witness-aarch64" | "match-witness-x86_64" => {
                Ok(gate.native(case)?.witnessed(tree))
            }
            "check-stack-use" => gate.check(),
            "admit-rows" => gate.admission(),
            _ => gate.control(
                gate.given
                    .controls
                    .iter()
                    .find(|control| control.name == case)
                    .ok_or_else(|| format!("no case `{case}`"))?,
            ),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--archives"], |options| {
        StackAdmission(Gate::open(options))
    })
}
