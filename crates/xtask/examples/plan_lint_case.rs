#![forbid(unsafe_code)]
//! GATE-VERIFY-02 at M0 on one source tree (BD-014), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `xtask::external_case` describes the options. Every case puts that tree's plan, stage designs, power register and
//! MOR_CASE.md before the verifier's own lint:
//! - `lint-m0-plan-cut`: as they are, and once more with a trust root that holds every registered stage;
//! - `neg-unregistered-producers`: for each stage that its producer registers, a trust root without that stage;
//! - every other `neg-*`: one passage of one file changed. The report shows the change, so that `tests/e2e/bd-014.sh`
//!   can put the same one before `tools/oc/plan_lint.py`, which shares no code with this lint.
//!
//! A case finds `Accepted` or every defect that the lint names, each with the stage it is about.

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_verify::gates::stage_design::{
    PlanLintIssue, Section45StageRow, StageDesignKind, lint_fact_anchors, lint_plan_stages,
    parse_mor_case_ids, parse_power_register_toml, parse_section_45_3_rows,
    parse_stage_designs_toml,
};
use serde_json::{Value, json};
use xtask::external_case::{self, Cases, Finding};

const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md";
const DESIGNS: &str = "registries/stage_designs.toml";
const POWER: &str = "registries/power_register.toml";
const MOR_CASE: &str = "MOR_CASE.md";
const TABLE: &str = "[[stages]]\n";

const CASES: [&str; 11] = [
    "lint-m0-plan-cut",
    "neg-unanchored-fact",
    "neg-bad-mor-case-e-id",
    "neg-undated-url",
    "neg-removed-stage-design",
    "neg-script-digest-mismatch",
    "neg-missing-roster",
    "neg-unknown-control",
    "neg-later-stage-without-producer",
    "neg-later-stage-without-milestone",
    "neg-unregistered-producers",
];

/// One passage of one file, and what stands there instead.
struct Change {
    file: &'static str,
    old: String,
    new: String,
}

struct PlanLint {
    tree: PathBuf,
}

/// The four files of one lint.
struct Files {
    plan: String,
    designs: String,
    power: String,
    mor_case: String,
}

impl Files {
    /// The change made. A passage that is not there exactly once would plant nothing, or more than one defect.
    fn with(mut self, change: &Change) -> Result<Self, String> {
        let text = match change.file {
            PLAN => &mut self.plan,
            DESIGNS => &mut self.designs,
            other => return Err(format!("no case changes `{other}`")),
        };
        let times = text.matches(&change.old).count();
        if times != 1 || change.new == change.old {
            return Err(format!(
                "`{}` holds the passage to change {times} times: {}",
                change.file, change.old
            ));
        }
        *text = text.replace(&change.old, &change.new);
        Ok(self)
    }

    /// The registered design of the first stage that `wanted` accepts, as it stands in the file.
    fn design(&self, wanted: impl Fn(&Section45StageRow) -> bool) -> Result<&str, String> {
        let rows = parse_section_45_3_rows(&self.plan);
        let row = rows.iter().find(|row| wanted(row));
        let key = &row.ok_or("the plan has no such stage")?.stage_key;
        let line = format!("stage_key = \"{key}\"");
        let mut tables = self.designs.split(TABLE);
        tables
            .find(|table| table.contains(&line))
            .ok_or_else(|| format!("no design for {key}"))
    }
}

/// A defect in words that hold for every edition of the plan: without line numbers, and with the stage for its key.
fn in_words(issue: &PlanLintIssue, rows: &[Section45StageRow]) -> String {
    let about = match rows
        .iter()
        .find(|row| row.stage_key.as_str() == issue.target)
    {
        Some(row) => format!(" {} {} {}", row.milestone, row.gate, row.bead),
        None => match issue.detail.split_once(": ") {
            Some((_, anchor)) => format!(" {anchor}"),
            None => String::new(),
        },
    };
    format!("{}{about}", issue.category)
}

impl PlanLint {
    fn files(&self) -> Result<Files, String> {
        let read = |file: &str| {
            std::fs::read_to_string(self.tree.join(file)).map_err(|e| format!("{file}: {e}"))
        };
        Ok(Files {
            plan: read(PLAN)?,
            designs: read(DESIGNS)?,
            power: read(POWER)?,
            mor_case: read(MOR_CASE)?,
        })
    }

    /// Every defect that the verifier's lint names, with or without a trust root that holds `registered`.
    fn defects(&self, files: &Files, registered: Option<&[Value]>) -> Result<Vec<String>, String> {
        let rows = parse_section_45_3_rows(&files.plan);
        let designs = match parse_stage_designs_toml(&files.designs) {
            Ok(designs) => designs,
            // `stages[<number>] missing required field ...`: the number changes with every new row.
            Err(e) => {
                let why = e.split_once("] ").map_or(e.as_str(), |(_, why)| why);
                return Ok(vec![format!("unreadable_design {why}")]);
            }
        };
        let power = parse_power_register_toml(&files.power)?;
        let mut issues =
            lint_plan_stages(&rows, &designs, &power, &self.tree, "M0", registered).issues;
        issues.extend(lint_fact_anchors(
            &files.plan,
            &parse_mor_case_ids(&files.mor_case),
        ));
        Ok(issues.iter().map(|issue| in_words(issue, &rows)).collect())
    }

    /// The stage that each M0 design registers, and whether its producer has to put it into the trust root.
    fn registrations(&self, files: &Files) -> Result<Vec<(Value, bool)>, String> {
        let mut found = Vec::new();
        for entry in parse_stage_designs_toml(&files.designs)? {
            let (roster, by_producer) = match &entry.design {
                StageDesignKind::Deterministic {
                    expected_roster, ..
                } => (expected_roster, false),
                StageDesignKind::ProducerRegistered {
                    expected_roster, ..
                } => (expected_roster, true),
                _ => continue,
            };
            let files = roster.split(',').map(str::trim);
            for file in files.filter(|file| file.ends_with("/stage.json")) {
                let bytes = std::fs::read(self.tree.join(file))
                    .map_err(|e| format!("cannot read `{file}`: {e}"))?;
                let mut stage: Value =
                    serde_json::from_slice(&bytes).map_err(|e| format!("{file}: {e}"))?;
                found.push((stage["registration"].take(), by_producer));
            }
        }
        Ok(found)
    }

    fn as_it_stands(&self) -> Result<Finding, String> {
        let files = self.files()?;
        let registered = self.registrations(&files)?;
        let stages: Vec<Value> = registered.into_iter().map(|(stage, _)| stage).collect();
        let defects = self.defects(&files, None)?;
        let with_trust_root = self.defects(&files, Some(&stages))?;
        let report =
            json!({ "registered_stages": stages.len(), "with_trust_root": with_trust_root });
        Ok(finding(defects, with_trust_root.is_empty(), report))
    }

    fn unregistered_producers(&self) -> Result<Finding, String> {
        let files = self.files()?;
        let registered = self.registrations(&files)?;
        let mut defects = Vec::new();
        let mut one_each = true;
        for (left_out, _) in registered.iter().filter(|(_, by_producer)| *by_producer) {
            let others: Vec<Value> = registered
                .iter()
                .filter(|(stage, _)| stage != left_out)
                .map(|(stage, _)| stage.clone())
                .collect();
            let found = self.defects(&files, Some(&others))?;
            one_each &= found.len() == 1;
            defects.extend(found);
        }
        defects.sort();
        Ok(finding(defects, one_each, json!({})))
    }

    fn change(&self, case: &str, files: &Files) -> Result<Change, String> {
        let m0 = |gate: &'static str, bead: &'static str| {
            files.design(move |row| row.milestone == "M0" && row.gate == gate && row.bead == bead)
        };
        let anchors = "; each row names its own anchors, from E017 to E963";
        let source = "usgs-aggregates-time-series-data-state-type-and-end-use)";
        // In a design, `old` becomes `new`; the whole design is the passage, because other designs may hold `old` too.
        let in_design = |design: &str, old: &str, new: &str| Change {
            file: DESIGNS,
            old: design.to_owned(),
            new: design.replacen(old, new, 1),
        };
        let in_plan = |old: String, new: String| Change {
            file: PLAN,
            old,
            new,
        };
        let without = |field: &str| -> Result<Change, String> {
            let slot = files.design(|row| row.milestone == "M1" && row.bead == "BD-065")?;
            let start = format!("\n{field} = \"");
            let value = slot
                .split_once(&start)
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(value, _)| value)
                .ok_or_else(|| format!("the slot of BD-065 has no `{field}`"))?;
            let line = format!("{start}{value}\"");
            Ok(in_design(slot, &line, &format!("{start}\"")))
        };
        Ok(match case {
            "neg-unanchored-fact" => in_plan(anchors.into(), String::new()),
            "neg-bad-mor-case-e-id" => in_plan(anchors.into(), anchors.replace("E963", "E000")),
            "neg-undated-url" => in_plan(
                format!("{source},\naccessed 2026-11-28."),
                format!("{source}."),
            ),
            "neg-removed-stage-design" => Change {
                file: DESIGNS,
                old: format!("{TABLE}{}", m0("GATE-SCOPE-01", "BD-067")?),
                new: String::new(),
            },
            "neg-script-digest-mismatch" => {
                let start = "script_digest = \"";
                let design = m0("GATE-FCST-03", "BD-020")?;
                let first = design
                    .split_once(start)
                    .and_then(|(_, digest)| digest.chars().next())
                    .ok_or("the design of GATE-FCST-03 pins no script")?;
                let other = if first == '0' { '1' } else { '0' };
                in_design(
                    design,
                    &format!("{start}{first}"),
                    &format!("{start}{other}"),
                )
            }
            "neg-missing-roster" => in_design(
                m0("GATE-SCOPE-01", "BD-067")?,
                "bd067_roster.json",
                "bd067_absent.json",
            ),
            "neg-unknown-control" => in_design(
                m0("GATE-VERIFY-01", "BD-013")?,
                "verify-omitted-step",
                "verify-absent-step",
            ),
            "neg-later-stage-without-producer" => without("producer")?,
            "neg-later-stage-without-milestone" => without("design_milestone")?,
            other => return Err(format!("unknown case `{other}`")),
        })
    }
}

fn finding(defects: Vec<String>, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: if defects.is_empty() { 0 } else { 8 },
        refusal_code: None,
        found: if defects.is_empty() {
            "Accepted".into()
        } else {
            defects.join("; ")
        },
        holds,
        report,
    }
}

impl Cases for PlanLint {
    const MODE: &'static str = "gate-verify-02-m0-v1";

    fn names(&self) -> Vec<String> {
        CASES.map(str::to_owned).to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        match case {
            "lint-m0-plan-cut" => self.as_it_stands(),
            "neg-unregistered-producers" => self.unregistered_producers(),
            _ => {
                let files = self.files()?;
                let change = self.change(case, &files)?;
                let defects = self.defects(&files.with(&change)?, None)?;
                let planted = json!({ "file": change.file, "old": change.old, "new": change.new });
                Ok(finding(defects, true, json!({ "planted": planted })))
            }
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&[], |options| PlanLint { tree: options.tree })
}
