#![forbid(unsafe_code)]
//! GATE-SCOPE-01 on one source tree (BD-067), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `xtask::external_case` describes the options. The cases:
//! - `tree-check`: the exact M0 scope of that tree;
//! - `p1`, `n1` to `n12`: a frozen control of plan §36.7. It finds `Accepted`, or the violation that it plants;
//! - `d1`: the milestone collector gets one receipt for each M0 exit stage, except that GATE-TALLY-01's slot holds
//!   GATE-PLANT-01's receipt again. The receipts are stand-ins, signed with a key that no trust root holds;
//! - `d2`: the command table of the `fquarry` program with one word changed. A folder that holds only the table and
//!   its two registries is checked before and after the change, and the change adds one violation: the drifted table.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::collect::{
    CollectionTrust, FallbackRule, FrozenMilestoneRoster, MilestoneId, MilestoneStageSlot,
    OutputComparisonMode, RegisteredStage, StageReceiptInput, StageTreatment, collect_milestone,
    make_unsigned_test_standin_receipt,
};
use fquarry_verify::gates::stage_design::parse_section_45_3_rows;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::hex::encode_hex;
use serde_json::json;
use xtask::controls::{ControlExecution, FROZEN_CONTROL_IDS, run_frozen_control};
use xtask::external_case::{self, Cases, Finding, Options};
use xtask::gen_verbs::{
    DEFAULT_GENERATED_VERBS_REL, DEFAULT_SCOPE_REGISTRY_REL, DEFAULT_VERBS_REGISTRY_REL,
};
use xtask::scope::{Milestone, ScopeCheckOptions, ScopeViolation, run_scope_check};

struct Scope {
    options: Options,
    p1: OnceCell<ControlExecution>,
}

impl Scope {
    fn tree_check(&self) -> Result<Finding, String> {
        let tree = &self.options.tree;
        let mut options = ScopeCheckOptions::bootstrap(tree.clone(), std::env::vars().collect());
        options.exact_milestone = Some(Milestone::M0);
        options.stage_registry_path = Some(tree.join("registries/m0_stage_keys.toml"));
        options.runner_kind_raw = self.options.runner_kind.clone();
        options.runner_host = self.options.runner_host.clone();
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
        let controls = self.options.tree.join("crates/xtask/tests/scope_controls");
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
            .options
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
                    // One made-up stage for each row; the stand-in receipts name its only step and its host.
                    stages: vec![RegisteredStage {
                        registered_stage: row.stage_key.clone(),
                        bead: row.bead,
                        scope: row.scope,
                        runner_hosts: vec!["ts1".into()],
                        require_implementation: false,
                        require_empirical_measurement: false,
                        expected_step_order: vec!["d1-standin-step".into()],
                        expected_output_digests: BTreeMap::new(),
                        output_mode: OutputComparisonMode::PortableExactDigest,
                    }],
                    unregistered: Vec::new(),
                    stage_key: row.stage_key,
                    gate: row.gate,
                    milestone_spec: row.milestone,
                    fallback: FallbackRule::DateMoves,
                })
            })
            .collect::<Result<_, String>>()?;
        let roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots)?;

        let key = SigningKey::from_bytes(&[67; 32]);
        let cut = blake3_wire_digest(self.options.cut.as_bytes());
        let mut receipts = Vec::new();
        for (gate, stage) in roster
            .input_slots
            .iter()
            .filter(|slot| slot.treatment == StageTreatment::Exit)
            .flat_map(|slot| slot.stages.iter().map(|stage| (&slot.gate, stage)))
        {
            let digest = &stage.registered_stage;
            let mut receipt = make_unsigned_test_standin_receipt(digest, gate, &stage.scope, &cut);
            receipt.receipt_id = format!("standin-d1-{digest}");
            receipt.signature_hex = encode_hex(&key.sign(&receipt.signing_preimage()?).to_bytes());
            receipts.push(receipt);
        }
        let first = receipts.first().ok_or("the plan has no M0 exit stage")?;
        let trust = CollectionTrust {
            verifier_principal: first.verifier.clone(),
            verifier_verifying_key: key.verifying_key(),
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
                    .contains(&format!("omitted required exit stage {gate} of "))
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

    fn changed_command_table(&self) -> Result<Finding, String> {
        let staged = tempfile::tempdir().map_err(|e| e.to_string())?;
        for relative in [
            DEFAULT_SCOPE_REGISTRY_REL,
            DEFAULT_VERBS_REGISTRY_REL,
            DEFAULT_GENERATED_VERBS_REL,
        ] {
            let to = staged.path().join(relative);
            let folder = to.parent().ok_or("a staged file has no folder")?;
            std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
            std::fs::copy(self.options.tree.join(relative), &to)
                .map_err(|e| format!("{relative}: {e}"))?;
        }
        let check = || {
            let mut options =
                ScopeCheckOptions::bootstrap(staged.path().to_path_buf(), BTreeMap::new());
            options.exact_milestone = Some(Milestone::M0);
            options.runner_kind_raw = self.options.runner_kind.clone();
            options.runner_host = self.options.runner_host.clone();
            run_scope_check(&options)
        };

        let names_the_table =
            |violation: &ScopeViolation| violation.detail.contains(DEFAULT_GENERATED_VERBS_REL);
        let before = check();
        if before.violations.iter().any(names_the_table) {
            return Err("the command table of this commit is not the one of its registries".into());
        }
        let table = staged.path().join(DEFAULT_GENERATED_VERBS_REL);
        let source = std::fs::read_to_string(&table).map_err(|e| e.to_string())?;
        let changed = source.replacen("GATE-SURF-01", "GATE-SURF-02", 1);
        if changed == source {
            return Err("the command table has no word to change".into());
        }
        std::fs::write(&table, changed).map_err(|e| e.to_string())?;
        let after = check();

        let added: Vec<_> = after
            .violations
            .iter()
            .filter(|violation| !before.violations.contains(violation))
            .collect();
        Ok(Finding {
            exit_code: after.exit_code,
            refusal_code: after.refusal_code.clone(),
            found: added
                .iter()
                .map(|violation| format!("{:?}", violation.kind))
                .collect::<Vec<_>>()
                .join(","),
            holds: after.violations.len() == before.violations.len() + 1
                && added.iter().all(|violation| names_the_table(violation)),
            report: json!({ "added": added }),
        })
    }
}

impl Cases for Scope {
    const MODE: &'static str = "gate-scope-01-m0-v1";

    fn names(&self) -> Vec<String> {
        let frozen = FROZEN_CONTROL_IDS.iter().map(|id| id.to_lowercase());
        ["tree-check".to_owned()]
            .into_iter()
            .chain(frozen)
            .chain(["d1".to_owned(), "d2".to_owned()])
            .collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        match case {
            "tree-check" => self.tree_check(),
            "d1" => self.receipt_in_two_slots(),
            "d2" => self.changed_command_table(),
            _ => self.frozen_control(&case.to_uppercase()),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&[], |options| Scope {
        options,
        p1: OnceCell::new(),
    })
}
