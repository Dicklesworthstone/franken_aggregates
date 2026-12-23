#![forbid(unsafe_code)]
//! GATE-SCOPE-01 on one source tree (BD-067), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `--fixtures <tree> --cut <cut> --runner-kind <kind> --runner-host <host> [--output <file>] case|control <case>` runs
//! one case, prints its report, saves its answer and ends with the exit code of the check:
//! - `tree-check`: the exact M0 scope of that tree;
//! - `p1`, `n1` to `n12`: a frozen control of plan §36.7;
//! - `d1`: the milestone collector gets one receipt for each M0 exit stage, except that GATE-TALLY-01's slot holds
//!   GATE-PLANT-01's receipt again. The receipts are stand-ins, signed with a key that no trust root holds.
//!
//! With `--mode gate-scope-01-m0-v1` instead of a case, it runs all of them and prints the digest of each answer.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::collect::{
    CollectionTrust, FallbackRule, FrozenMilestoneRoster, MilestoneId, MilestoneStageSlot,
    OutputComparisonMode, StageReceiptInput, StageTreatment, collect_milestone,
    make_unsigned_test_standin_receipt,
};
use fquarry_verify::gates::stage_design::parse_section_45_3_rows;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::hex::encode_hex;
use serde_json::{Value, json};
use xtask::canonical::to_canonical_json_bytes;
use xtask::controls::{ControlExecution, FROZEN_CONTROL_IDS, run_frozen_control};
use xtask::scope::{Milestone, ScopeCheckOptions, run_scope_check};

const MODE: &str = "gate-scope-01-m0-v1";
const USAGE: &str = "usage: --fixtures <tree> --cut <cut> --runner-kind <kind> --runner-host <host> \
                     (--mode gate-scope-01-m0-v1 | [--output <file>] case|control <case>)";

struct Finding {
    exit_code: i32,
    refusal_code: Option<String>,
    /// What the check found: `Accepted`, or the violation or omission that the control plants.
    found: String,
    /// Whether everything else about the case holds as well.
    holds: bool,
    report: Value,
}

struct Scope {
    tree: PathBuf,
    cut: String,
    runner_kind: String,
    runner_host: String,
    p1: OnceCell<ControlExecution>,
}

impl Scope {
    fn run(&self, case: &str) -> Result<Finding, String> {
        match case {
            "tree-check" => self.tree_check(),
            "d1" => self.receipt_in_two_slots(),
            _ => self.frozen_control(&case.to_uppercase()),
        }
    }

    fn answer(&self, case: &str, finding: &Finding) -> Result<Vec<u8>, String> {
        to_canonical_json_bytes(&json!({
            "case": case,
            "cut": self.cut,
            "exit_code": finding.exit_code,
            "found": finding.found,
            "holds": finding.holds,
            "refusal_code": finding.refusal_code,
        }))
    }

    fn tree_check(&self) -> Result<Finding, String> {
        let mut options =
            ScopeCheckOptions::bootstrap(self.tree.clone(), std::env::vars().collect());
        options.exact_milestone = Some(Milestone::M0);
        options.stage_registry_path = Some(self.tree.join("registries/m0_stage_keys.toml"));
        options.runner_kind_raw = self.runner_kind.clone();
        options.runner_host = self.runner_host.clone();
        let report = run_scope_check(&options);
        let found: Vec<String> = report
            .violations
            .iter()
            .map(|v| format!("{:?}", v.kind))
            .collect();
        Ok(Finding {
            exit_code: report.exit_code,
            refusal_code: report.refusal_code.clone(),
            holds: found.is_empty(),
            found: if found.is_empty() {
                "Accepted".into()
            } else {
                found.join(",")
            },
            report: serde_json::to_value(&report).map_err(|e| e.to_string())?,
        })
    }

    fn frozen_control(&self, id: &str) -> Result<Finding, String> {
        let controls = self.tree.join("crates/xtask/tests/scope_controls");
        if self.p1.get().is_none() {
            let _ = self.p1.set(run_frozen_control(&controls, "P1", None)?);
        }
        let p1 = self.p1.get().ok_or("P1 was not kept")?;
        // N9 and N10 also have to change the build manifest that P1 has.
        let run = match id {
            "P1" => p1.clone(),
            _ => run_frozen_control(&controls, id, Some(p1.build_manifest_digest))?,
        };
        let planted = &run.result.expected_detection;
        let seen = run
            .report
            .violations
            .iter()
            .any(|v| format!("{:?}", v.kind) == *planted);
        let found = if seen {
            planted
        } else {
            &run.result.observed_detection
        };
        Ok(Finding {
            exit_code: run.result.exit_code,
            refusal_code: run.result.refusal_code.clone(),
            found: found.clone(),
            holds: run.result.passed,
            report: serde_json::to_value(&run).map_err(|e| e.to_string())?,
        })
    }

    fn receipt_in_two_slots(&self) -> Result<Finding, String> {
        let path = self
            .tree
            .join("COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md");
        let plan =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let slots: Vec<MilestoneStageSlot> = parse_section_45_3_rows(&plan)
            .into_iter()
            .filter(|row| row.milestone == "M0")
            .map(|row| {
                Ok(MilestoneStageSlot {
                    is_collector_output: row.gate == "GATE-VERIFY-01" && row.bead == "BD-068",
                    treatment: match row.treatment.as_str() {
                        "exit" => StageTreatment::Exit,
                        "capability" => StageTreatment::Capability,
                        "monitor" => StageTreatment::Monitor,
                        other => return Err(format!("{}: unknown treatment `{other}`", row.gate)),
                    },
                    registered_stage: row.stage_key,
                    gate: row.gate,
                    scope: row.scope,
                    milestone_spec: row.milestone,
                    fallback: FallbackRule::DateMoves,
                    sub_rosters: Vec::new(),
                    expected_step_order: vec!["d1-standin-step".into()],
                    expected_output_digests: BTreeMap::new(),
                    output_mode: OutputComparisonMode::PortableExactDigest,
                })
            })
            .collect::<Result<_, String>>()?;
        let roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots)?;

        let key = SigningKey::from_bytes(&[67; 32]);
        let cut = blake3_wire_digest(self.cut.as_bytes());
        let mut receipts = Vec::new();
        for slot in roster
            .input_slots
            .iter()
            .filter(|slot| slot.treatment == StageTreatment::Exit)
        {
            let mut receipt = make_unsigned_test_standin_receipt(
                &slot.registered_stage,
                &slot.gate,
                &slot.scope,
                &cut,
            );
            receipt.receipt_id = format!("standin-d1-{}", slot.registered_stage);
            receipt.signature_hex = encode_hex(&key.sign(&receipt.signing_preimage()?).to_bytes());
            receipts.push(receipt);
        }
        let first = receipts.first().ok_or("the plan has no M0 exit stage")?;
        let trust = CollectionTrust {
            verifier_principal: first.verifier.clone(),
            verifier_verifying_key: key.verifying_key(),
            allowed_runner_hosts: [first.runner_host.clone()].into(),
            registered_bootstrap_logs: Vec::new(),
        };
        let collect = |receipts: &[StageReceiptInput]| {
            collect_milestone(&trust, &roster, &cut, receipts, &BTreeMap::new())
        };
        // With every receipt in its own slot the same collection succeeds, so the refusal is the duplicate's doing.
        let complete = collect(&receipts).is_ok();

        let slot_of = |gate: &str| {
            receipts
                .iter()
                .position(|receipt| receipt.gate == gate)
                .ok_or_else(|| format!("the plan has no M0 exit stage {gate}"))
        };
        let (plant, tally) = (slot_of("GATE-PLANT-01")?, slot_of("GATE-TALLY-01")?);
        let tally_key = receipts[tally].registered_stage.as_str().to_owned();
        receipts[tally] = receipts[plant].clone();
        let Err(failure) = collect(&receipts) else {
            return Err("the collector accepted one receipt in two slots".into());
        };
        let omitted: Vec<&str> = slots
            .iter()
            .map(|slot| slot.gate.as_str())
            .filter(|gate| {
                failure
                    .reason
                    .contains(&format!("omitted required exit stage {gate} ("))
            })
            .collect();
        Ok(Finding {
            exit_code: failure.exit_code.into(),
            refusal_code: Some(failure.refusal_code.clone()),
            found: format!("omitted {}", omitted.join(",")),
            holds: complete && failure.stages_to_reproduce.contains(&tally_key),
            report: json!({ "receipts": receipts.len(), "collects_without_the_duplicate": complete, "failure": failure }),
        })
    }

    /// Every case's answer digest, as the verifier compares them.
    fn rerun(&self) -> Result<Vec<u8>, String> {
        let frozen = FROZEN_CONTROL_IDS.iter().map(|id| id.to_lowercase());
        let cases = ["tree-check".to_owned()]
            .into_iter()
            .chain(frozen)
            .chain(["d1".to_owned()]);
        let outputs = cases
            .map(|case| {
                let answer = self.answer(&case, &self.run(&case)?)?;
                Ok(json!({ "name": case, "digest": blake3_wire_digest(&answer) }))
            })
            .collect::<Result<Vec<Value>, String>>()?;
        to_canonical_json_bytes(&outputs)
    }
}

fn main() -> ExitCode {
    let fail = |code: u8, message: &str| {
        eprintln!("{message}");
        ExitCode::from(code)
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (options, case) = match args.as_slice() {
        [options @ .., kind, case] if kind == "case" || kind == "control" => (options, Some(case)),
        options => (options, None),
    };
    let (pairs, []) = options.as_chunks::<2>() else {
        return fail(2, USAGE);
    };
    let mut given: BTreeMap<&str, &str> = pairs
        .iter()
        .map(|[k, v]| (k.as_str(), v.as_str()))
        .collect();
    let mut take = |flag| given.remove(flag).map(str::to_owned);
    let (output, mode) = (take("--output"), take("--mode"));
    let (Some(tree), Some(cut), Some(runner_kind), Some(runner_host)) = (
        take("--fixtures"),
        take("--cut"),
        take("--runner-kind"),
        take("--runner-host"),
    ) else {
        return fail(2, USAGE);
    };
    let scope = Scope {
        tree: tree.into(),
        cut,
        runner_kind,
        runner_host,
        p1: OnceCell::new(),
    };
    if !given.is_empty() {
        return fail(2, USAGE);
    }

    let Some(case) = case else {
        if mode.as_deref() != Some(MODE) || output.is_some() {
            return fail(2, USAGE);
        }
        return match scope.rerun() {
            Ok(outputs) => {
                println!("{}", String::from_utf8_lossy(&outputs));
                ExitCode::SUCCESS
            }
            Err(message) => fail(8, &message),
        };
    };
    let (finding, answer) = match scope
        .run(case)
        .and_then(|f| scope.answer(case, &f).map(|a| (f, a)))
    {
        Ok(result) => result,
        Err(message) => return fail(5, &message),
    };
    if let Some(path) = output
        && let Err(e) = std::fs::write(&path, &answer)
    {
        return fail(5, &format!("cannot write `{path}`: {e}"));
    }
    println!(
        "{}",
        json!({ "case": case, "found": finding.found, "report": finding.report })
    );
    ExitCode::from(u8::try_from(finding.exit_code).unwrap_or(5))
}
