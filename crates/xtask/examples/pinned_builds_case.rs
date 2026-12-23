#![forbid(unsafe_code)]
//! GATE-VERIFY-03 on two pinned sibling programs (BD-015), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `--pins` is the folder that `tests/e2e/lib/build_pin.sh` filled: `fa`, `frankensim`, a `<component>.build.json` for
//! each, `frankensim.card`, and `fa.working-tree`, the build of FA's working tree that the planning observations used.
//! `xtask::external_case` describes the other options. The cases:
//! - `lock-rows`: the rows of `franken-stack.lock` for both programs;
//! - `fa-build`, `frankensim-build`: each program is the registered build of its pin;
//! - `fa-worker`, `frankensim-oracle`: each answers one real call under the supervisor;
//! - `neg-…`: one thing changed, and the run refuses or does not count.

mod pins;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use fquarry_runtime::intake::{ExecutionControl, RuntimeError};
use fquarry_verify::oracles::pin_build::{
    ConformanceEligibility, MeasuredProgram, PinConformanceRefusal, PinResolutionContext,
    PinnedBuildRecord, require_fa_event, resolve_source_pin, verify_m0_stack_use_record,
};
use fquarry_verify::plan_evidence::{Posture, SourcePin, decode_stack_lock_toml};
use fquarry_wire::WireDigest;
use pins::{Pins, ended, read, sha256};
use serde::Deserialize;
use serde_json::{Value, json};
use xtask::external_case::{self, Cases, Finding, Options};

#[derive(Deserialize)]
struct Unpinned {
    /// SHA-256 of `fa.working-tree`.
    working_tree_fa: WireDigest,
}

fn accepted(found: &str, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found: found.into(),
        holds,
        report,
    }
}

fn refused(code: &str, exit_code: u8, why: &str) -> Finding {
    Finding {
        exit_code: exit_code.into(),
        refusal_code: Some(code.into()),
        found: "Refused".into(),
        holds: true,
        report: json!(why),
    }
}

fn pin_refused(refusal: &PinConformanceRefusal) -> Finding {
    refused(&refusal.code, refusal.exit_code, &refusal.message)
}

fn worker_refused(error: &RuntimeError) -> Finding {
    refused(error.code(), error.exit_code(), &error.to_string())
}

impl Pins {
    /// Whether `program` with `record` is the registered build of `component`.
    fn judge(
        &self,
        component: &str,
        record: &PinnedBuildRecord,
        program: &MeasuredProgram,
    ) -> Result<Finding, String> {
        let outcome = self.eligibility(component, record, program)?;
        let report = json!({
            "outcome": outcome,
            "record": record,
            "program_sha256": program.sha256,
            "compilers": program.compilers,
        });
        // The commit fixes everything that the program links: by its lock, or because all of it is in its own tree.
        let fixed = record.locked || record.packages_fetched == 0;
        Ok(match outcome {
            ConformanceEligibility::Eligible { .. } => accepted("Eligible", fixed, report),
            ConformanceEligibility::Ineligible { .. } => Finding {
                exit_code: 8,
                refusal_code: None,
                found: "Ineligible".into(),
                holds: true,
                report,
            },
            ConformanceEligibility::Refused { differs, refusal } => Finding {
                found: format!("{differs:?}"),
                report,
                ..pin_refused(&refusal)
            },
        })
    }

    fn lock_rows(&self) -> Result<Finding, String> {
        let text = String::from_utf8(read(&self.tree.join("franken-stack.lock"))?)
            .map_err(|e| e.to_string())?;
        let lock = decode_stack_lock_toml(&text).map_err(|e| e.to_string())?;
        let mut commits = BTreeMap::new();
        for (component, repository, consumer, posture) in [
            (
                "fa",
                "franken_accounting",
                "fquarry-runtime::fa_bridge",
                Posture::Worker,
            ),
            (
                "frankensim",
                "frankensim",
                "fquarry-oracles",
                Posture::Oracle,
            ),
        ] {
            let rows: Vec<_> = lock
                .records
                .iter()
                .filter(|row| row.consumer == consumer && row.posture == posture)
                .filter(|row| row.pin.locator.contains(repository))
                .collect();
            let [row] = rows.as_slice() else {
                let number = rows.len();
                return Err(format!(
                    "{number} rows for {repository} in {consumer} as {posture:?}"
                ));
            };
            if let Err(refusal) = verify_m0_stack_use_record(row) {
                return Ok(pin_refused(&refusal));
            }
            commits.insert(component, row.pin.commit_or_version.clone());
        }
        let mut holds = true;
        for (component, commit) in &commits {
            holds &= *commit == self.build(component)?.commit;
        }
        Ok(accepted("Accepted", holds, json!(commits)))
    }

    /// `fa <argv>`: a completed call has to print its event.
    fn fa(&self, program: &str, argv: &[&str], cancel: bool) -> Result<Finding, String> {
        let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
        let control = ExecutionControl::new(Duration::from_secs(10));
        if cancel {
            control.cancel();
        }
        let (exit_code, stdout) = match self.start(program, argv, scratch.path(), &control) {
            Err(error) => return Ok(worker_refused(&error)),
            Ok(outcome) => ended(outcome).map_err(|what| format!("fa: {what}"))?,
        };
        Ok(match require_fa_event(&stdout) {
            Err(refusal) => pin_refused(&refusal),
            Ok(event) => accepted(
                "Answered",
                exit_code == 0
                    && event["event"] == "version"
                    && event["data"]["version"] == "0.0.1",
                event,
            ),
        })
    }

    /// `matdb-pack` on the copper card: each decision admits, and one says that the pack was published.
    fn pack_card(&self) -> Result<Finding, String> {
        let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
        let pack = scratch.path().join("copper-c11000.pack");
        let manifest = self.dir.join("frankensim.card/manifest.tsv");
        let (Some(manifest), Some(output)) = (manifest.to_str(), pack.to_str()) else {
            return Err("a path is not UTF-8".into());
        };
        let argv = ["matdb-pack", "--manifest", manifest, "--out", output];
        let control = ExecutionControl::new(Duration::from_secs(10));
        let (exit_code, stdout) = match self.start("frankensim", &argv, scratch.path(), &control) {
            Err(error) => return Ok(worker_refused(&error)),
            Ok(outcome) => ended(outcome).map_err(|what| format!("matdb-pack: {what}"))?,
        };
        let decisions: Vec<Value> = String::from_utf8_lossy(&stdout)
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .map_err(|e| format!("matdb-pack printed something else than decisions: {e}"))?;
        let published = decisions
            .iter()
            .filter(|decision| decision["reason_code"] == "published_new_verified_artifact")
            .count();
        let holds = exit_code == 0
            && published == 1
            && decisions
                .iter()
                .all(|decision| decision["verdict"] == "admit")
            && std::fs::metadata(&pack).is_ok_and(|file| file.len() > 0);
        Ok(accepted("Answered", holds, json!(decisions)))
    }

    /// FA's pin with an archive that `archive` either lacks or does not match, and no repository that has the commit.
    fn resolve_archive(&self, archive: Option<&Path>) -> Result<Finding, String> {
        let expected = self.build("fa")?.feature_union;
        let mut context = PinResolutionContext::default();
        if let Some(path) = archive {
            context
                .register_archive_file(expected.clone(), path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        let pin = SourcePin {
            archive_bundle: Some(expected),
            ..self.record("fa")?.source_pin()
        };
        Ok(match resolve_source_pin(&pin, &context) {
            Err(refusal) => pin_refused(&refusal),
            Ok(source) => accepted("Resolved", false, json!(source)),
        })
    }
}

impl Cases for Pins {
    const MODE: &'static str = "gate-verify-03-m0-v1";

    fn names(&self) -> Vec<String> {
        [
            "lock-rows",
            "fa-build",
            "frankensim-build",
            "fa-worker",
            "frankensim-oracle",
            "neg-working-tree-fa",
            "neg-features",
            "neg-runtime-witness",
            "neg-missing-archive",
            "neg-altered-archive",
            "neg-worker-absent",
            "neg-worker-spawn",
            "neg-worker-cancelled",
            "neg-missing-receipt",
        ]
        .map(String::from)
        .to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let finding = match case {
            "lock-rows" => self.lock_rows(),
            "fa-build" => self.judge("fa", &self.record("fa")?, self.program("fa")?),
            "frankensim-build" => self.judge(
                "frankensim",
                &self.record("frankensim")?,
                self.program("frankensim")?,
            ),
            "fa-worker" => self.fa("fa", &["--version", "--json"], false),
            "frankensim-oracle" => self.pack_card(),
            "neg-working-tree-fa" => {
                let program = MeasuredProgram {
                    sha256: sha256(&read(&self.dir.join("fa.working-tree"))?)?,
                    ..self.program("fa")?.clone()
                };
                let Unpinned { working_tree_fa } = self.registered()?;
                let finding = self.judge("fa", &self.record("fa")?, &program)?;
                Ok(Finding {
                    holds: finding.holds && program.sha256 == working_tree_fa,
                    ..finding
                })
            }
            "neg-features" => {
                let mut record = self.record("fa")?;
                record.features.pop();
                self.judge("fa", &record, self.program("fa")?)
            }
            // FA's bytes, written by FrankenSim's compiler.
            "neg-runtime-witness" => {
                let program = MeasuredProgram {
                    compilers: self.program("frankensim")?.compilers.clone(),
                    ..self.program("fa")?.clone()
                };
                self.judge("fa", &self.record("fa")?, &program)
            }
            "neg-missing-archive" => self.resolve_archive(None),
            "neg-altered-archive" => self.resolve_archive(Some(&self.dir.join("fa.build.json"))),
            "neg-worker-absent" => self.fa("no-such-program", &["--version", "--json"], false),
            // A file that no kernel can start.
            "neg-worker-spawn" => self.fa("fa.build.json", &["--version", "--json"], false),
            "neg-worker-cancelled" => self.fa("fa", &["--version", "--json"], true),
            // Without `--json`, fa prints a line for people and exits 0.
            "neg-missing-receipt" => self.fa("fa", &["--version"], false),
            other => Err(format!("unknown case `{other}`")),
        }?;
        // The registered build that the case is about, as its runner recorded it.
        let component = if case.starts_with("frankensim") {
            "frankensim"
        } else {
            "fa"
        };
        let build = self.record(component)?;
        Ok(Finding {
            report: json!({
                "pin": build.commit,
                "pinned_binary_digest": build.program_sha256,
                "target_triple": build.target_triple,
                "runner_id": build.runner_host,
                "saw": finding.report,
            }),
            ..finding
        })
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |mut options: Options| {
        let dir = options.own.remove(0).into();
        Pins::new(options.tree, dir)
    })
}
