//! Whole-milestone collection and bundle assembly (BD-068.01, plan §§41.2, 45.1, 45.3, 46.3).
//!
//! Test keys sign the receipts, and their stages are made up, so no pass here says anything about a gate. Only the
//! tests of `milestone_slots` read the real registry of this tree.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::{
    CleanBuildManifest, OutputDigest, RunnerKind, RunnerReceipt, ToolchainDigest, VERIFY_BUDGET,
};
use fquarry_verify::gates::collect::{
    BootstrapSmokeLogSpec, CapabilityStatement, CollectedStageOutcome, CollectionFailure,
    CollectionReceipt, CollectionTrust, CutFreezeRecord, DeliveredCapabilityReport, FallbackRule,
    FrozenMilestoneRoster, InputReceiptStatus, MilestoneId, MilestoneStageSlot,
    NarrowFallbackClaim, OutputComparisonMode, ReceiptIndependenceClaim, RegisteredStage,
    STAGE_RECEIPT_SCHEMA_V1, StageReceiptInput, StageTreatment, assemble_milestone_bundle,
    bootstrap_log_specs, collect_milestone, collect_row, make_unsigned_test_standin_receipt,
    milestone_slots, required_exit_stages, verify_bootstrap_smoke_log,
};
use fquarry_verify::gates::stage_design::{
    StageDesignKind, compute_stage_key, parse_section_45_3_rows, parse_stage_designs_toml,
};
use fquarry_verify::gates::trust_root::{StageRegistration, TRUST_ROOT_SCHEMA_V1, TrustRoot};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::WireDigest;
use proptest::prelude::*;
use serde_json::{Value, json};

const VERIFIER: &str = "fquarry-verifier";
const PRODUCER: &str = "producer-agent";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn d(tag: &str) -> WireDigest {
    blake3_wire_digest(tag.as_bytes())
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(tree: &Path, name: &str) -> String {
    fs::read_to_string(tree.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn stage(tag: &str, bead: &str) -> RegisteredStage {
    RegisteredStage {
        registered_stage: d(tag),
        bead: bead.into(),
        scope: format!("scope of {tag}"),
        runner_hosts: vec!["ts1".into(), "hz4".into()],
        require_implementation: false,
        require_empirical_measurement: false,
        expected_step_order: vec!["s1".into(), "s2".into()],
        expected_output_digests: [("artifact".to_owned(), d(&format!("answer of {tag}")))].into(),
        output_mode: OutputComparisonMode::PortableExactDigest,
    }
}

/// An M0 row with one stage.
fn row(gate: &str, treatment: StageTreatment) -> MilestoneStageSlot {
    MilestoneStageSlot {
        stage_key: d(&format!("row {gate}")),
        gate: gate.into(),
        milestone_spec: "M0".into(),
        treatment,
        fallback: match treatment {
            StageTreatment::Exit => FallbackRule::DateMoves,
            StageTreatment::Capability => FallbackRule::WithholdCapability,
            StageTreatment::Monitor => FallbackRule::MonitorOnly,
        },
        stages: vec![stage(gate, "BD-900")],
        unregistered: Vec::new(),
        is_collector_output: false,
    }
}

fn exit(gate: &str) -> MilestoneStageSlot {
    row(gate, StageTreatment::Exit)
}

fn collector_row() -> MilestoneStageSlot {
    MilestoneStageSlot {
        is_collector_output: true,
        ..exit("GATE-VERIFY-01")
    }
}

/// A frozen roster and the verifier's key.
struct Bench {
    key: SigningKey,
    trust: CollectionTrust,
    cut: WireDigest,
    roster: FrozenMilestoneRoster,
}

impl Bench {
    fn new(milestone: MilestoneId, rows: &[MilestoneStageSlot]) -> Self {
        let key = SigningKey::from_bytes(&[7; 32]);
        Self {
            trust: CollectionTrust {
                verifier_principal: VERIFIER.into(),
                verifier_verifying_key: key.verifying_key(),
                registered_bootstrap_logs: Vec::new(),
            },
            key,
            cut: d("frozen release cut"),
            roster: FrozenMilestoneRoster::freeze(milestone, rows).expect("roster"),
        }
    }

    /// The receipt of a `Pass`, with the claims that the verifier admits in a real bundle: the producer keeps custody,
    /// and the pinned inputs are the bundle's own.
    fn pass(&self, gate: &str, stage: &RegisteredStage) -> StageReceiptInput {
        self.signed(StageReceiptInput {
            schema: STAGE_RECEIPT_SCHEMA_V1.into(),
            receipt_id: format!("receipt of {}", stage.scope),
            registered_stage: stage.registered_stage.clone(),
            gate: gate.into(),
            scope: stage.scope.clone(),
            producer: PRODUCER.into(),
            verifier: VERIFIER.into(),
            build_cut_digest: self.cut.clone(),
            runner_kind: RunnerKind::RchWorker,
            runner_host: "ts1".into(),
            status: InputReceiptStatus::Pass,
            independence: vec![
                ReceiptIndependenceClaim::Custody {
                    principal: PRODUCER.into(),
                    storage: "file:///srv/bundles".into(),
                },
                ReceiptIndependenceClaim::Recomputation {
                    pinned_inputs: d("inputs of the bundle"),
                },
            ],
            step_log_order: stage.expected_step_order.clone(),
            output_digests: stage.expected_output_digests.clone(),
            observed_micro_units: None,
            sealer_key_id: None,
            sealed_attestation_digest: None,
            narrow_fallback: None,
            signature_hex: String::new(),
        })
    }

    fn signed(&self, mut receipt: StageReceiptInput) -> StageReceiptInput {
        let preimage = receipt.signing_preimage().expect("preimage");
        receipt.signature_hex = hex(&self.key.sign(&preimage).to_bytes());
        receipt
    }

    /// The same receipt with a change that the verifier signed.
    fn changed(
        &self,
        receipt: &StageReceiptInput,
        change: impl FnOnce(&mut StageReceiptInput),
    ) -> StageReceiptInput {
        let mut receipt = receipt.clone();
        change(&mut receipt);
        self.signed(receipt)
    }

    /// A `Pass` for every stage of every input row, in roster order.
    fn passes(&self) -> Vec<StageReceiptInput> {
        self.roster
            .input_slots
            .iter()
            .flat_map(|row| row.stages.iter().map(|stage| self.pass(&row.gate, stage)))
            .collect()
    }

    fn collect(
        &self,
        receipts: &[StageReceiptInput],
    ) -> Result<CollectionReceipt, Box<CollectionFailure>> {
        collect_milestone(
            &self.trust,
            &self.roster,
            &self.cut,
            receipts,
            &BTreeMap::new(),
        )
    }

    fn refused(&self, receipts: &[StageReceiptInput], why: &str) -> CollectionFailure {
        let failure = self.collect(receipts).expect_err(why);
        assert_eq!(
            (failure.exit_code, failure.refusal_code.as_str()),
            (8, "FQUARRY-REF-233")
        );
        assert!(failure.reason.contains(why), "{}", failure.reason);
        *failure
    }

    fn collection(&self, receipts: &[StageReceiptInput]) -> CollectionReceipt {
        let mut receipt = self.collect(receipts).expect("collection");
        self.sign_collection(&mut receipt, &self.key);
        receipt
    }

    fn sign_collection(&self, receipt: &mut CollectionReceipt, key: &SigningKey) {
        let preimage = receipt.signing_preimage().expect("preimage");
        receipt.signature_hex = hex(&key.sign(&preimage).to_bytes());
    }
}

/// Three exit rows with a receipt each, in roster order, and the collector's own row. None of the three is on the
/// list of §45.1, so that which of them comes second changes no reason.
fn three() -> (Bench, Vec<StageReceiptInput>) {
    let bench = Bench::new(
        MilestoneId::M0,
        &[
            exit("GATE-CORE-01"),
            exit("GATE-CLAIM-01"),
            exit("GATE-SURF-01"),
            collector_row(),
        ],
    );
    let receipts = bench.passes();
    (bench, receipts)
}

/// The second receipt is spoilt: only its stage has to be reproduced, and its reproduced receipt clears the hold.
fn only_the_second_is_refused(change: impl FnOnce(&mut StageReceiptInput), why: &str) {
    let (bench, good) = three();
    let mut receipts = good.clone();
    receipts[1] = bench.changed(&good[1], change);
    let failure = bench.refused(&receipts, why);
    assert_eq!(
        failure.first_failure_stage,
        good[1].registered_stage.as_str()
    );
    assert_eq!(
        failure.stages_to_reproduce,
        [good[1].registered_stage.as_str()]
    );
    assert_eq!(
        failure.valid_unaffected_stages,
        [&good[0], &good[2]].map(|receipt| receipt.registered_stage.clone())
    );
    bench
        .collect(&good)
        .expect("the reproduced receipt clears it");
}

// The eight negative controls of the collection, one test each.

#[test]
fn an_omitted_stage_is_refused() {
    let (bench, good) = three();
    let failure = bench.refused(
        &[good[0].clone(), good[2].clone()],
        "omitted required exit stage",
    );
    assert_eq!(
        failure.stages_to_reproduce,
        [good[1].registered_stage.as_str()]
    );
    assert_eq!(
        failure.valid_unaffected_stages,
        [&good[0], &good[2]].map(|receipt| receipt.registered_stage.clone())
    );
}

#[test]
fn reordered_steps_are_refused() {
    only_the_second_is_refused(
        |receipt| receipt.step_log_order = vec!["s2".into(), "s1".into()],
        "step order",
    );
}

#[test]
fn a_duplicate_step_is_refused() {
    only_the_second_is_refused(
        |receipt| receipt.step_log_order = vec!["s1".into(), "s1".into(), "s2".into()],
        "duplicate step",
    );
}

#[test]
fn a_receipt_of_another_cut_is_refused() {
    only_the_second_is_refused(
        |receipt| receipt.build_cut_digest = d("another cut"),
        "wrong-cut receipt",
    );
}

#[test]
fn a_runner_that_the_stage_does_not_register_is_refused() {
    only_the_second_is_refused(
        |receipt| receipt.runner_host = "another-runner".into(),
        "unregistered runner",
    );
}

#[test]
fn a_substituted_principal_is_refused() {
    only_the_second_is_refused(
        |receipt| receipt.producer = VERIFIER.into(),
        "substituted principal",
    );
    only_the_second_is_refused(
        |receipt| receipt.verifier = "another-verifier".into(),
        "substituted principal",
    );
}

#[test]
fn one_receipt_in_two_slots_is_refused_and_the_empty_slot_is_named() {
    let (bench, good) = three();
    let stages = [&good[0], &good[1]].map(|receipt| receipt.registered_stage.as_str());

    let failure = bench.refused(
        &[good[0].clone(), good[0].clone(), good[2].clone()],
        "duplicate receipt_id",
    );
    assert!(
        failure
            .reason
            .contains(&format!("omitted required exit stage {} of", good[1].gate)),
        "{}",
        failure.reason
    );
    assert_eq!(failure.stages_to_reproduce, stages);

    // The same id under the name of the second stage is one receipt too.
    let renamed = bench.changed(&good[1], |receipt| {
        receipt.receipt_id.clone_from(&good[0].receipt_id)
    });
    bench.refused(
        &[good[0].clone(), renamed, good[2].clone()],
        "duplicate receipt_id",
    );
}

#[test]
fn a_receipt_for_the_collectors_own_stage_is_refused() {
    let (bench, mut receipts) = three();
    let own = collector_row();
    receipts.push(bench.pass(&own.gate, &own.stages[0]));
    let failure = bench.refused(&receipts, "collector's own");
    assert_eq!(
        failure.stages_to_reproduce,
        [own.stages[0].registered_stage.as_str()]
    );
}

#[test]
fn a_receipt_must_be_the_one_that_the_verifier_signed() {
    let (bench, good) = three();
    let refused = |receipt: StageReceiptInput, why: &str| {
        bench.refused(&[good[0].clone(), receipt, good[2].clone()], why);
    };
    let mut reworded = good[1].clone();
    reworded.runner_host = "hz4".into();
    refused(reworded, "invalid Ed25519 signature");
    let mut unsigned = good[1].clone();
    unsigned.signature_hex.clear();
    refused(unsigned, "malformed signature");

    // BD-067's control d1: a stand-in that names everything rightly but is signed with an untrusted key.
    let mut stand_in = make_unsigned_test_standin_receipt(
        &good[1].registered_stage,
        &good[1].gate,
        &good[1].scope,
        &bench.cut,
    );
    stand_in.verifier = VERIFIER.into();
    let untrusted = SigningKey::from_bytes(&[99; 32]);
    stand_in.signature_hex = hex(&untrusted
        .sign(&stand_in.signing_preimage().expect("preimage"))
        .to_bytes());
    refused(stand_in, "invalid Ed25519 signature");

    only_the_second_is_refused(|receipt| receipt.schema = "v0".into(), "schema/gate/scope");
    only_the_second_is_refused(|receipt| receipt.scope = "all".into(), "schema/gate/scope");
    only_the_second_is_refused(
        |receipt| receipt.gate = "GATE-OTHER".into(),
        "schema/gate/scope",
    );
}

#[test]
fn independence_claims_must_be_the_ones_that_the_verifier_admits() {
    // Custody by the verifier itself is no separate custody (ADR-VERIFY-06).
    only_the_second_is_refused(
        |receipt| {
            receipt.independence[0] = ReceiptIndependenceClaim::Custody {
                principal: VERIFIER.into(),
                storage: "file:///srv/bundles".into(),
            }
        },
        "Custody by another principal",
    );
    only_the_second_is_refused(
        |receipt| receipt.independence.truncate(1),
        "claim Recomputation",
    );

    let mut asks_for_more = exit("GATE-CORE-01");
    asks_for_more.stages[0].require_implementation = true;
    asks_for_more.stages[0].require_empirical_measurement = true;
    let bench = Bench::new(MilestoneId::M0, &[asks_for_more]);
    let [plain] = <[_; 1]>::try_from(bench.passes()).expect("one receipt");
    bench.refused(std::slice::from_ref(&plain), "claim Implementation");
    let second_program = bench.changed(&plain, |receipt| {
        receipt
            .independence
            .push(ReceiptIndependenceClaim::Implementation {
                oracle: "b3sum".into(),
                derivation: d("derivation"),
            });
    });
    bench.refused(
        std::slice::from_ref(&second_program),
        "claim EmpiricalMeasurement",
    );
    let measured = bench.changed(&second_program, |receipt| {
        receipt
            .independence
            .push(ReceiptIndependenceClaim::EmpiricalMeasurement {
                observation: "scale ticket".into(),
            });
    });
    bench.collect(&[measured]).expect("all four claims");
}

#[test]
fn outputs_are_compared_by_the_rule_that_the_stage_registers() {
    only_the_second_is_refused(
        |receipt| {
            receipt
                .output_digests
                .insert("artifact".into(), d("another"));
        },
        "output digest mismatch",
    );

    let mut tolerance = exit("GATE-TALLY-01");
    tolerance.stages[0].output_mode = OutputComparisonMode::ToleranceMicroUnits {
        expected_micro_units: 1_000_000,
        max_abs_delta_micro_units: 50,
    };
    let bench = Bench::new(MilestoneId::M0, &[tolerance]);
    let [plain] = <[_; 1]>::try_from(bench.passes()).expect("one receipt");
    bench.refused(std::slice::from_ref(&plain), "missing observed_micro_units");
    for (observed, holds) in [
        (999_949, false),
        (999_950, true),
        (1_000_050, true),
        (1_000_051, false),
    ] {
        let receipt = bench.changed(&plain, |receipt| {
            receipt.observed_micro_units = Some(observed)
        });
        assert_eq!(bench.collect(&[receipt]).is_ok(), holds, "{observed}");
    }

    let mut sealed = exit("GATE-SEAL-01");
    sealed.stages[0].output_mode = OutputComparisonMode::SealedAttestation {
        required_sealer_key_id: "sealer-1".into(),
        expected_attestation_digest: d("attestation"),
    };
    let bench = Bench::new(MilestoneId::M0, &[sealed]);
    let [plain] = <[_; 1]>::try_from(bench.passes()).expect("one receipt");
    for (sealer, attestation, holds) in [
        ("sealer-1", "attestation", true),
        ("sealer-2", "attestation", false),
        ("sealer-1", "another", false),
    ] {
        let receipt = bench.changed(&plain, |receipt| {
            receipt.sealer_key_id = Some(sealer.into());
            receipt.sealed_attestation_digest = Some(d(attestation));
        });
        assert_eq!(
            bench.collect(&[receipt]).is_ok(),
            holds,
            "{sealer} {attestation}"
        );
    }
}

/// A row that may narrow, its failed receipt and the `Pass` of its narrowed stage.
fn narrowing(gate: &str, mixed: bool) -> (Bench, StageReceiptInput, StageReceiptInput) {
    let mut narrow = exit(gate);
    let narrowed = Box::new(stage(&format!("{gate} narrowed"), "BD-900"));
    narrow.fallback = if mixed {
        FallbackRule::Mixed {
            admitted_failure: "pack_parity".into(),
            stage: narrowed.clone(),
        }
    } else {
        FallbackRule::Narrow {
            stage: narrowed.clone(),
        }
    };
    let bench = Bench::new(MilestoneId::M0, std::slice::from_ref(&narrow));
    let proof = bench.pass(gate, &narrowed);
    let failed = bench.changed(&bench.pass(gate, &narrow.stages[0]), |receipt| {
        receipt.status = InputReceiptStatus::Fail;
        receipt.narrow_fallback = Some(NarrowFallbackClaim {
            failure_tag: "pack_parity".into(),
            independent_narrow_receipt_id: proof.receipt_id.clone(),
        });
    });
    (bench, failed, proof)
}

#[test]
fn a_failed_exit_closes_only_on_the_pass_of_its_registered_narrowed_stage() {
    for mixed in [false, true] {
        let (bench, failed, proof) = narrowing("GATE-MATDB-01", mixed);
        let closed = bench
            .collect(&[failed.clone(), proof.clone()])
            .expect("narrowed");
        assert_eq!(
            closed.stage_records[0].outcome,
            CollectedStageOutcome::PassedNarrowed {
                failed_verdict_receipt_id: failed.receipt_id.clone(),
                narrow_receipt_id: proof.receipt_id.clone(),
                receipt_ids: Vec::new(),
                admitted_scopes: vec![proof.scope.clone()],
            }
        );

        // The receipt that the claim cites must be there, pass, and be of this cut.
        bench.refused(std::slice::from_ref(&failed), "needs the receipt");
        let pending = bench.changed(&proof, |receipt| {
            receipt.status = InputReceiptStatus::Pending
        });
        bench.refused(&[failed.clone(), pending], "needs the receipt");
        let other_cut = bench.changed(&proof, |receipt| receipt.build_cut_digest = d("another"));
        bench.refused(&[failed.clone(), other_cut], "wrong-cut receipt");
        let cites_itself = bench.changed(&failed, |receipt| {
            receipt
                .narrow_fallback
                .as_mut()
                .expect("claim")
                .independent_narrow_receipt_id
                .clone_from(&failed.receipt_id);
        });
        bench.refused(&[cites_itself, proof.clone()], "needs the receipt");
        // A narrowed stage alone says nothing: the failed verdict has to stay on record.
        bench.refused(std::slice::from_ref(&proof), "omitted required exit stage");
        let row = &bench.roster.input_slots[0];
        let passed = bench.pass(&row.gate, &row.stages[0]);
        bench.refused(&[passed, proof], "of which no stage failed");
    }
}

#[test]
fn a_mixed_row_narrows_only_for_the_failure_that_it_names() {
    let (bench, failed, proof) = narrowing("GATE-MATDB-01", true);
    let licence = bench.changed(&failed, |receipt| {
        receipt.narrow_fallback.as_mut().expect("claim").failure_tag = "licence".into();
    });
    bench.refused(&[licence, proof], "does not narrow the failure `licence`");
}

#[test]
fn rows_without_a_narrowed_stage_and_safety_gates_never_narrow() {
    let (bench, good) = three();
    let failed = bench.changed(&good[1], |receipt| {
        receipt.status = InputReceiptStatus::Fail;
        receipt.narrow_fallback = Some(NarrowFallbackClaim {
            failure_tag: "pack_parity".into(),
            independent_narrow_receipt_id: good[0].receipt_id.clone(),
        });
    });
    bench.refused(&[good[0].clone(), failed, good[2].clone()], "date moves");

    // Even a registered narrowed stage does not help a gate that never closes on a fallback.
    for gate in [
        "GATE-SCOPE-01",
        "GATE-SEAL-01",
        "GATE-WALL-01",
        "GATE-DATA-01",
        "GATE-LEDGER-01",
        "GATE-LEDGER-03",
        "GATE-GYM-03",
        "GATE-SURF-02",
    ] {
        let (bench, failed, proof) = narrowing(gate, false);
        bench.refused(&[failed, proof], "never-on-a-fallback");
    }
}

#[test]
fn pending_ineligible_and_failed_exits_hold_the_milestone() {
    for (status, why) in [
        (
            InputReceiptStatus::Pending,
            "Pending (neither failure nor pass",
        ),
        (InputReceiptStatus::Ineligible, "is Ineligible"),
        (
            InputReceiptStatus::Fail,
            "failed without an independent narrowed",
        ),
    ] {
        only_the_second_is_refused(|receipt| receipt.status = status, why);
    }
}

#[test]
fn optional_rows_are_recorded_as_they_stand_and_never_hold_the_exit() {
    let capability = |gate: &str| row(gate, StageTreatment::Capability);
    let mut half = capability("INT-SLICE-002");
    half.stages.push(stage("the other half", "BD-901"));
    let rows = [
        exit("GATE-CORE-01"),
        capability("GATE-GEO-04"),
        capability("INT-SLICE-001"),
        half.clone(),
        capability("INT-SLICE-003"),
        row("GATE-FCST-03", StageTreatment::Monitor),
        row("GATE-FCST-04", StageTreatment::Monitor),
    ];
    let bench = Bench::new(MilestoneId::M0, &rows);
    let receipt = |row: &MilestoneStageSlot, status| {
        bench.changed(&bench.pass(&row.gate, &row.stages[0]), |receipt| {
            receipt.status = status;
        })
    };
    let receipts = [
        receipt(&rows[0], InputReceiptStatus::Pass),
        receipt(&rows[1], InputReceiptStatus::Pass),
        receipt(&rows[2], InputReceiptStatus::Fail),
        receipt(&rows[3], InputReceiptStatus::Pass),
        receipt(&rows[5], InputReceiptStatus::Fail),
    ];
    let collected = bench.collect(&receipts).expect("optional rows never hold");
    let outcome = |gate: &str| {
        &collected
            .stage_records
            .iter()
            .find(|record| record.gate == gate)
            .expect("a record for every row")
            .outcome
    };
    assert!(matches!(
        outcome("GATE-GEO-04"),
        CollectedStageOutcome::Passed { .. }
    ));
    let withheld = |gate: &str| match outcome(gate) {
        CollectedStageOutcome::WithheldCapability { reason, .. } => reason.clone(),
        other => panic!("{gate}: {other:?}"),
    };
    assert!(withheld("INT-SLICE-001").contains("Fail"));
    assert!(withheld("INT-SLICE-002").contains("BD-901"));
    assert_eq!(
        outcome("INT-SLICE-003"),
        &CollectedStageOutcome::NotYetEvaluatedAtCut
    );
    assert_eq!(
        outcome("GATE-FCST-03"),
        &CollectedStageOutcome::MonitorReported {
            receipt_id: Some(receipts[4].receipt_id.clone()),
            status: "Fail".into(),
        }
    );
    assert_eq!(
        outcome("GATE-FCST-04"),
        &CollectedStageOutcome::NotYetEvaluatedAtCut
    );

    // The milestone report says the same of them, and nothing of the exit.
    let report = |statement| DeliveredCapabilityReport::new(statement, &collected);
    let delivered = report(statement(MilestoneId::M0)).expect("report");
    assert_eq!(
        delivered.admitted_capabilities,
        [format!("GATE-GEO-04: {}", rows[1].stages[0].scope)]
    );
    let mut withheld_gates: Vec<&str> = delivered
        .withheld_or_pending_capabilities
        .iter()
        .map(|line| line.split(':').next().expect("gate"))
        .collect();
    withheld_gates.sort_unstable();
    assert_eq!(
        withheld_gates,
        [
            "GATE-FCST-03",
            "GATE-FCST-04",
            "INT-SLICE-001",
            "INT-SLICE-002",
            "INT-SLICE-003"
        ]
    );
    let mut silent = statement(MilestoneId::M0);
    silent.unresolved_inputs = " ".into();
    let failure = report(silent).expect_err("a blank topic");
    assert!(
        failure.reason.contains("unresolved_inputs"),
        "{}",
        failure.reason
    );

    // A receipt that is supplied has to hold, also for a row that could do without one.
    let mut spoilt = receipts.to_vec();
    spoilt[1] = bench.changed(&spoilt[1], |receipt| {
        receipt.build_cut_digest = d("another")
    });
    bench.refused(&spoilt, "wrong-cut receipt");
}

/// The M1 rows of §45.3 in small: a window that ends at M1, two rows of one gate, and a row that two beads share.
fn m1() -> Bench {
    let window = MilestoneStageSlot {
        milestone_spec: "M0–M1".into(),
        ..exit("GATE-AUTH-01")
    };
    let mut other_num = exit("INT-NUM-001");
    other_num.stage_key = d("row INT-NUM-001 of BD-029");
    other_num.stages = vec![stage("INT-NUM-001 of BD-029", "BD-029")];
    let mut shared = exit("GATE-HAUL-02");
    shared.stages = vec![
        stage("GATE-HAUL-02 of BD-061", "BD-061"),
        stage("GATE-HAUL-02 of BD-035", "BD-035"),
    ];
    let mut rows = [
        window,
        exit("INT-NUM-001"),
        other_num,
        shared,
        collector_row(),
    ];
    for row in &mut rows[1..] {
        row.milestone_spec = "M1".into();
    }
    Bench::new(MilestoneId::M1, &rows)
}

#[test]
fn m1_collects_windows_two_rows_of_one_gate_and_every_half_of_a_shared_row() {
    let bench = m1();
    assert_eq!(bench.roster.input_slots.len(), 4);
    assert_eq!(bench.roster.required_exit_stages().len(), 5);
    let good = bench.passes();
    assert_eq!(good.len(), 5);
    bench.collect(&good).expect("every half has its receipt");

    let without = |scope: &str| -> Vec<StageReceiptInput> {
        let left: Vec<_> = good
            .iter()
            .filter(|receipt| !receipt.scope.contains(scope))
            .cloned()
            .collect();
        assert_eq!(left.len(), 4, "{scope}");
        left
    };
    for bead in ["BD-061", "BD-035"] {
        bench.refused(
            &without(bead),
            &format!("omitted required exit stage GATE-HAUL-02 of {bead}"),
        );
    }

    // One receipt in both rows of INT-NUM-001: the row that is left empty is named.
    let mut twice = without("INT-NUM-001 of BD-029");
    let first = twice
        .iter()
        .find(|receipt| receipt.gate == "INT-NUM-001")
        .expect("the other row's receipt")
        .clone();
    twice.push(first);
    let failure = bench.refused(&twice, "duplicate receipt_id");
    assert!(
        failure
            .stages_to_reproduce
            .contains(&d("INT-NUM-001 of BD-029").as_str().to_owned())
    );
}

#[test]
fn a_row_alone_gets_the_verdict_that_it_has_in_the_collection() {
    let bench = m1();
    let alone = |receipts: &[StageReceiptInput], key: &WireDigest| {
        collect_row(&bench.trust, &bench.roster, &bench.cut, receipts, key)
    };
    let good = bench.passes();
    for record in bench.collect(&good).expect("collection").stage_records {
        let row = alone(&good, &record.stage_key).expect("a row of the roster");
        assert_eq!(row.expect("passes"), record);
    }

    // One half of the shared row is missing: that row fails as the collection does, and the others stand.
    let left: Vec<_> = good
        .iter()
        .filter(|receipt| !receipt.scope.contains("BD-035"))
        .cloned()
        .collect();
    let whole = bench.refused(&left, "omitted required exit stage GATE-HAUL-02 of BD-035");
    for slot in &bench.roster.input_slots {
        let row = alone(&left, &slot.stage_key).expect("a row of the roster");
        if slot.gate == "GATE-HAUL-02" {
            let failure = row.expect_err("the other half is missing");
            assert_eq!(failure.reason, whole.reason);
            assert_eq!(failure.stages_to_reproduce, whole.stages_to_reproduce);
        } else {
            row.expect("the other rows stand");
        }
    }

    let own = bench.roster.collector_output_stage.clone().expect("own");
    for key in [own, d("no such row")] {
        assert!(alone(&good, &key).is_none(), "{key}");
    }
}

#[test]
fn a_roster_names_every_row_and_every_stage_once() {
    let refused = |rows: &[MilestoneStageSlot], why: &str| {
        let error = FrozenMilestoneRoster::freeze(MilestoneId::M0, rows).expect_err(why);
        assert!(error.contains(why), "{error}");
    };
    let core = exit("GATE-CORE-01");
    refused(&[core.clone(), core.clone()], "duplicate stage_key");
    let mut same_stage = exit("GATE-CLAIM-01");
    same_stage.stages = core.stages.clone();
    refused(&[core.clone(), same_stage], "duplicate registered_stage");
    let mut narrows_to_itself = core.clone();
    narrows_to_itself.fallback = FallbackRule::Narrow {
        stage: Box::new(core.stages[0].clone()),
    };
    refused(&[narrows_to_itself], "duplicate registered_stage");
    let mut empty = core;
    empty.stages.clear();
    refused(&[empty], "names neither a stage nor what it lacks");
    let mut second = collector_row();
    second.stage_key = d("another collector row");
    second.stages.clear();
    refused(&[collector_row(), second], "multiple collector output rows");
}

#[test]
fn collection_bytes_and_failures_do_not_depend_on_the_order_of_receipts() {
    let (bench, good) = three();
    let collected = bench.collect(&good).expect("collection");
    assert!(!collected.is_signed(), "the collector holds no key");
    let mut reversed = good.clone();
    reversed.reverse();
    assert_eq!(
        collected.canonical_jcs_bytes().expect("bytes"),
        bench
            .collect(&reversed)
            .expect("collection")
            .canonical_jcs_bytes()
            .expect("bytes")
    );

    let mut spoilt: Vec<_> = good
        .iter()
        .map(|receipt| bench.changed(receipt, |receipt| receipt.runner_host = "another".into()))
        .collect();
    let failure = bench.refused(&spoilt, "unregistered runner");
    assert_eq!(failure.stages_to_reproduce.len(), 3);
    spoilt.reverse();
    assert_eq!(failure, bench.refused(&spoilt, "unregistered runner"));
}

// The roster of this tree.

/// Give a registration the digest of its own definition, as the trust root does.
fn sealed(mut stage: StageRegistration) -> StageRegistration {
    stage.registered_stage = stage.compute_stage_digest().expect("stage digest");
    stage
}

/// A committed `stage.json` as a registration for the runner `ts1`. A stage whose program is no part of the verifier
/// gets the path and digest of a made-up one, as `battery.sh` adds those of the real one.
fn registration(stage_file: &str) -> StageRegistration {
    let mut file: Value = serde_json::from_str(stage_file).expect("stage file");
    let mut registration = file["registration"].take();
    if registration["registered_entrypoint"]["kind"] == "external_binary" {
        registration["registered_entrypoint"]["executable_path"] = json!("/a/case/program");
        registration["registered_entrypoint"]["binary_digest"] = json!(d("a case program"));
    }
    registration["registered_stage"] = json!(d("sealed below"));
    registration["runner_digest"] = json!(d("runner"));
    registration["allowed_runner_kinds"] = json!(["RchWorker"]);
    registration["allowed_runner_hosts"] = json!(["ts1"]);
    sealed(serde_json::from_value(registration).expect("registration"))
}

fn trust_root(stages: Vec<StageRegistration>) -> TrustRoot {
    TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.into(),
        trust_root_id: "test-root".into(),
        verifier_principal: serde_json::from_value(json!(VERIFIER)).expect("principal"),
        external_provenance: None,
        trusted_principals: Vec::new(),
        trusted_witness_keys: Vec::new(),
        stages,
    }
}

/// Every stage file that the design registry of `tree` names.
fn stage_files(tree: &Path) -> BTreeSet<String> {
    parse_stage_designs_toml(&read(tree, "registries/stage_designs.toml"))
        .expect("stage designs")
        .into_iter()
        .filter_map(|row| match row.design {
            StageDesignKind::Deterministic {
                expected_roster, ..
            }
            | StageDesignKind::ProducerRegistered {
                expected_roster, ..
            } => Some(expected_roster),
            StageDesignKind::Statistical { .. } | StageDesignKind::ProducerSlot { .. } => None,
        })
        .flat_map(|rosters| {
            rosters
                .split(", ")
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|path| path.ends_with("/stage.json"))
        .collect()
}

#[test]
fn frozen_real_m0_roster_matches_section_45_3_and_excludes_collector_and_m0_m1() {
    let tree = repo_root();
    let stages = stage_files(&tree)
        .iter()
        .map(|path| registration(&read(&tree, path)))
        .collect();
    let root = trust_root(stages);
    let slots = milestone_slots(MilestoneId::M0, &tree, &root).expect("slots");
    let roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots).expect("roster");

    // The plan's M0 rows are the roster's rows, with the same gate and treatment.
    let row_of = |key: &WireDigest, gate: &str, treatment: &str| {
        (
            key.as_str().to_owned(),
            gate.to_owned(),
            treatment.to_owned(),
        )
    };
    let plan: BTreeSet<_> =
        parse_section_45_3_rows(&read(&tree, "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md"))
            .iter()
            .filter(|row| row.milestone == "M0")
            .map(|row| row_of(&row.stage_key, &row.gate, &row.treatment))
            .collect();
    let frozen: BTreeSet<_> = slots
        .iter()
        .map(|slot| {
            let treatment = match slot.treatment {
                StageTreatment::Exit => "exit",
                StageTreatment::Capability => "capability",
                StageTreatment::Monitor => "monitor",
            };
            row_of(&slot.stage_key, &slot.gate, treatment)
        })
        .collect();
    assert_eq!(plan, frozen);

    // 47 rows: the collector's own and 46 inputs, of which 39 are exits. The digest is that of the 47 sorted keys, one
    // per line, and was made with b3sum 1.8.7 from registries/stage_designs.toml.
    assert_eq!(roster.input_slots.len(), 46);
    let keys: String = frozen
        .iter()
        .map(|(key, _, _)| format!("{key}\n"))
        .collect();
    assert_eq!(
        d(&keys).as_str(),
        "3397059e668b892e10fc499b97ae2d8bb54a8676a4da30ad68b8cc05707989e8"
    );
    let mut in_scope = required_exit_stages(MilestoneId::M0, &read(&tree, "registries/scope.toml"))
        .expect("scope.toml");
    in_scope.sort();
    assert_eq!(in_scope.len(), 40);
    assert_eq!(roster.required_exit_stages(), in_scope);

    // The window M0–M1 is claimed at M1 only.
    let has_auth_01 =
        |slots: &[MilestoneStageSlot]| slots.iter().any(|slot| slot.gate == "GATE-AUTH-01");
    assert!(!has_auth_01(&slots));
    assert!(has_auth_01(
        &milestone_slots(MilestoneId::M1, &tree, &root).expect("M1 slots")
    ));

    // The trust root holds every stage that a row names, so what is missing is only what no bead has registered yet.
    for gap in slots.iter().flat_map(|slot| &slot.unregistered) {
        assert!(gap.ends_with("names no stage.json"), "{gap}");
    }
    // The two beads of GATE-FCST-01 share a row; the stage of BD-020 is found for BD-020.
    let shared = slots
        .iter()
        .find(|slot| slot.gate == "GATE-FCST-01")
        .expect("GATE-FCST-01");
    assert!(shared.stages.iter().any(|stage| stage.bead == "BD-020"));

    // Without one of its stages the trust root leaves that row unregistered, which holds the exit.
    let mut short = root.clone();
    short
        .stages
        .retain(|stage| stage.gate.as_str() != "GATE-PLANT-01");
    let slots = milestone_slots(MilestoneId::M0, &tree, &short).expect("slots");
    let plant = slots
        .iter()
        .find(|slot| slot.gate == "GATE-PLANT-01")
        .expect("row")
        .clone();
    assert!(plant.stages.is_empty());
    let key = plant.stage_key.as_str().to_owned();
    let failure = Bench::new(MilestoneId::M0, &[plant])
        .refused(&[], "the trust root holds 0 stages for GATE-PLANT-01");
    assert_eq!(failure.stages_to_reproduce, [key]);
}

#[test]
fn required_exit_stages_are_read_only_from_the_scope_of_the_milestone() {
    let key = d("a row").as_str().to_owned();
    let scope = |milestone: &str, entry: &str| {
        format!(
            "milestone = \"{milestone}\"\nedition = \"e\"\nrequired_exit_stages = [\n    {entry}\n]\nverbs = []\n"
        )
    };
    let quoted = format!("\"{key}\", # GATE-X (BD-900)");
    assert_eq!(
        required_exit_stages(MilestoneId::M0, &scope("M0", &quoted)),
        Ok(vec![d("a row")])
    );
    for (text, why) in [
        (scope("M1", &quoted), "not the scope of M0"),
        ("milestone = \"M0\"\n".to_owned(), "no list"),
        (scope("M0", &format!("{key},")), "no quoted stage key"),
        (scope("M0", "\"abc\","), "abc"),
    ] {
        let error = required_exit_stages(MilestoneId::M0, &text).expect_err(why);
        assert!(error.contains(why), "{error}");
    }
}

// The assembly.

fn statement(milestone: MilestoneId) -> CapabilityStatement {
    let says = |topic: &str| format!("made up for this test: {topic}");
    CapabilityStatement {
        milestone,
        person_can: says("the job of a person"),
        agent_can: says("the job of an agent"),
        decision_coverage: says("coverage"),
        unresolved_inputs: says("inputs"),
        runtime_and_inference_cost: says("cost"),
        guarantee_earned: says("guarantee"),
        acceptance_receipts: says("none issued"),
        against_target: says("comparison"),
    }
}

#[test]
fn the_assembly_needs_one_accepted_stage_for_every_required_exit() {
    let bench = m1();
    let receipt = bench.collection(&bench.passes());
    let required = bench.roster.required_exit_stages();
    let assemble = |receipt: &CollectionReceipt, required: &[WireDigest], milestone| {
        assemble_milestone_bundle(
            receipt,
            &bench.cut,
            &d("scope.toml"),
            required,
            statement(milestone),
            &bench.key.verifying_key(),
        )
    };
    let assembled = assemble(&receipt, &required, MilestoneId::M1).expect("assembly");
    assert!(!assembled.issues_stage_verdicts);
    assert_eq!(assembled.required_exit_stages, required);

    let refused = |receipt: &CollectionReceipt, required: &[WireDigest], milestone, why: &str| {
        let failure = assemble(receipt, required, milestone).expect_err(why);
        assert_eq!(
            (failure.exit_code, failure.refusal_code.as_str()),
            (8, "FQUARRY-REF-233")
        );
        assert!(failure.reason.contains(why), "{}", failure.reason);
        failure.missing_exit_stages
    };
    let mut one_more = required.clone();
    one_more.push(d("a stage without a receipt"));
    assert_eq!(
        refused(
            &receipt,
            &one_more,
            MilestoneId::M1,
            "missing 1 required exit stage"
        ),
        [d("a stage without a receipt")]
    );
    refused(&receipt, &required[1..], MilestoneId::M1, "unexpected exit");
    let twice = [required.clone(), vec![required[0].clone()]].concat();
    refused(&receipt, &twice, MilestoneId::M1, "duplicate stage");
    refused(&receipt, &[], MilestoneId::M1, "cannot be empty");
    refused(
        &receipt,
        &required,
        MilestoneId::M0,
        "does not match collection",
    );
    let mut other_schema = receipt.clone();
    other_schema.schema = "fquarry.collection_receipt.v0".into();
    refused(&other_schema, &required, MilestoneId::M1, "unsupported");
    let mut other_cut = receipt;
    other_cut.build_cut_digest = d("another cut");
    bench.sign_collection(&mut other_cut, &bench.key);
    refused(&other_cut, &required, MilestoneId::M1, "differs from");
}

#[test]
fn ac10_collect_emits_unsigned_and_assemble_refuses_unsigned_or_wrong_key_receipt() {
    let (bench, good) = three();
    let unsigned = bench.collect(&good).expect("collection");
    let assemble = |receipt: &CollectionReceipt| {
        assemble_milestone_bundle(
            receipt,
            &bench.cut,
            &d("scope.toml"),
            &bench.roster.required_exit_stages(),
            statement(MilestoneId::M0),
            &bench.key.verifying_key(),
        )
    };
    let refused = |receipt: &CollectionReceipt, why: &str| {
        let failure = assemble(receipt).expect_err(why);
        assert_eq!(failure.exit_code, 8);
        assert!(failure.reason.contains(why), "{}", failure.reason);
    };
    refused(&unsigned, "unsigned");
    let mut wrong_key = unsigned.clone();
    bench.sign_collection(&mut wrong_key, &SigningKey::from_bytes(&[88; 32]));
    refused(&wrong_key, "signature verification failed");
    let mut trusted = unsigned;
    bench.sign_collection(&mut trusted, &bench.key);
    assemble(&trusted).expect("the trusted key signed it");
    trusted.stage_records.pop();
    refused(&trusted, "signature verification failed");
}

#[test]
fn a_narrowed_close_stays_visible_in_the_milestone_receipt() {
    let (bench, failed, proof) = narrowing("GATE-MATDB-01", false);
    let receipt = bench.collection(&[failed, proof.clone()]);
    let assembled = assemble_milestone_bundle(
        &receipt,
        &bench.cut,
        &d("scope.toml"),
        &bench.roster.required_exit_stages(),
        statement(MilestoneId::M0),
        &bench.key.verifying_key(),
    )
    .expect("assembly");
    assert_eq!(
        assembled.narrowed_stages,
        [format!("GATE-MATDB-01:{}", proof.scope)]
    );
}

#[test]
fn bootstrap_logs_are_checked_step_by_step_and_grant_no_credit() {
    let spec = BootstrapSmokeLogSpec {
        bead_id: "BD-001".into(),
        steps: vec![("a".into(), 0), ("b".into(), 8)],
    };
    let line = |step: &str, world: &str, exit_code: i32| {
        json!({
            "run_id": "r1", "step": step, "world": world, "command": "xtask", "argv_digest": d(step),
            "exit_code": exit_code, "duration_ms": 5, "output_digests": {},
        })
        .to_string()
    };
    let (a, b) = (line("a", "Replay", 0), line("b", "Replay", 8));
    let good = format!("{a}\n{b}\n");
    let checked = verify_bootstrap_smoke_log(&spec, &good).expect("the declared steps");
    assert_eq!((checked.step_count, checked.credit_granted), (2, false));
    for (log, why) in [
        (format!("{b}\n{a}\n"), "step mismatch"),
        (format!("{a}\n"), "step mismatch"),
        (format!("{a}\n{a}\n"), "duplicate step"),
        (format!("{a}\n{}\n", line("b", "Bogus", 8)), "invalid world"),
        (format!("{a}\n{}\n", line("b", "Replay", 1)), "exit code 1"),
        // The steps are right, but one of them did not end as it had to.
        (
            format!("{}\n{b}\n", line("a", "Replay", 8)),
            "mismatch at step 1",
        ),
        (
            format!("{a}\n{}\n", line("b", "Replay", 0)),
            "mismatch at step 2",
        ),
        (format!("{good}{}\n", line("c", "Replay", 0)), "at step 3"),
    ] {
        let error = verify_bootstrap_smoke_log(&spec, &log).expect_err(why);
        assert!(error.contains(why), "{error}");
    }
    let unregistered = BootstrapSmokeLogSpec {
        bead_id: "BD-048".into(),
        steps: Vec::new(),
    };
    for log in ["", good.as_str()] {
        let error = verify_bootstrap_smoke_log(&unregistered, log).expect_err("an empty list");
        assert!(error.contains("no steps are registered"), "{error}");
    }

    // A registered log is needed, and it replaces no stage receipt.
    let (mut bench, receipts) = three();
    bench.trust.registered_bootstrap_logs.push(spec);
    let collect = |receipts: &[StageReceiptInput], logs: &BTreeMap<String, String>| {
        collect_milestone(&bench.trust, &bench.roster, &bench.cut, receipts, logs)
    };
    let logs = BTreeMap::from([("BD-001".to_owned(), good)]);
    assert_eq!(
        collect(&receipts, &logs)
            .expect("collection")
            .bootstrap_checks,
        [checked]
    );
    let failure = collect(&receipts, &BTreeMap::new()).expect_err("no log");
    assert!(failure.reason.contains("missing preregistered bootstrap"));
    assert!(collect(&receipts[1..], &logs).is_err());
}

/// The registry of this repository: the logs that BD-068 has to check, each with its steps. Where a script's log is
/// committed, it matches its list, which was written from the script.
#[test]
fn the_registered_bootstrap_logs_are_those_of_bd_068() {
    let tree = repo_root();
    let specs = bootstrap_log_specs(MilestoneId::M0, &tree).expect("registry");
    let beads: Vec<&str> = specs.iter().map(|spec| spec.bead_id.as_str()).collect();
    assert_eq!(
        beads,
        [
            "BD-001",
            "BD-001.01",
            "BD-001.02",
            "BD-003",
            "BD-004",
            "BD-005",
            "BD-006",
            "BD-008",
            "BD-017",
            "BD-018.01",
            "BD-048"
        ]
    );
    for spec in &specs {
        // The capture's log is the one against its own server on the loopback. The forecast tape is not sealed yet.
        let log = match spec.bead_id.as_str() {
            "BD-018.01" => "bd-018.01.loopback".to_owned(),
            "BD-048" => continue,
            bead => bead.to_lowercase(),
        };
        let text = read(&tree, &format!("tests/e2e/logs/{log}.smoke.jsonl"));
        let checked = verify_bootstrap_smoke_log(spec, &text).expect("the committed log");
        assert_eq!(checked.step_count, spec.steps.len());
    }
    assert_eq!(bootstrap_log_specs(MilestoneId::M1, &tree), Ok(Vec::new()));

    let folder = tempfile::tempdir().expect("temp folder");
    fs::create_dir(folder.path().join("registries")).expect("folder");
    let refused = |text: &str| {
        fs::write(folder.path().join("registries/bootstrap_logs.json"), text).expect("write");
        bootstrap_log_specs(MilestoneId::M0, folder.path()).expect_err(text)
    };
    let one = r#"{"bead_id":"BD-001","steps":[["a",0]]}"#;
    for (text, why) in [
        (
            format!(r#"{{"schema":"other","milestones":{{"M0":[{one}]}}}}"#),
            "unknown schema",
        ),
        (
            format!(
                r#"{{"schema":"fquarry.bootstrap_logs.v1","milestones":{{"M0":[{one},{one}]}}}}"#
            ),
            "two lists",
        ),
    ] {
        let error = refused(&text);
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn a_cut_freeze_record_names_one_cut() {
    let record = |scope: &str| CutFreezeRecord {
        milestone: MilestoneId::M0,
        source_tree: d("tree"),
        clean_build_manifest_digest: d("manifest"),
        scope_toml_digest: d(scope),
        stage_registry_digest: d("stages"),
    };
    let digest = |scope: &str| record(scope).cut_digest().expect("digest");
    assert_eq!(digest("scope"), digest("scope"));
    assert_ne!(digest("scope"), digest("another scope"));
}

// The program, over a frozen tree on disk.

/// A tree with one exit row and the collector's row, the manifest that describes it, and a trust root for both.
struct Frozen {
    dir: tempfile::TempDir,
    key: SigningKey,
    receipt: StageReceiptInput,
}

impl Frozen {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("temp folder");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("chmod");
        }
        // The committed stage of GATE-VERIFY-02 lends its form; the row is made up.
        let tree = repo_root();
        let own = "crates/fquarry-verify/fixtures/known_answers/gate-verify-02/stage.json";
        let stage = read(&tree, own);
        let registered = registration(&stage);
        let gate = registered.gate.as_str().to_owned();
        let row = |gate: &str, bead: &str, roster: &str| {
            let key = compute_stage_key("M0", gate, "a made-up row", "exit", bead);
            let row = format!(
                "[[stages]]\nstage_key = \"{key}\"\nmilestone = \"M0\"\ngate = \"{gate}\"\ntreatment = \"exit\"\n\
                 wp = \"WP-06\"\nbead = \"{bead}\"\nfallback = \"date moves\"\nkind = \"deterministic\"\n\
                 expected_roster = \"{roster}\"\nmutated_controls = \"none\"\n"
            );
            (key, row)
        };
        let (key, first) = row(&gate, "BD-900", "stages/one/stage.json");
        let (own_key, own_row) = row("GATE-VERIFY-01", "BD-068", "none");
        let scope = format!(
            "milestone = \"M0\"\nrequired_exit_stages = [\n    \"{key}\", # {gate}\n    \"{own_key}\", # own\n]\n"
        );
        let mut files = BTreeMap::new();
        for (name, text) in [
            ("registries/scope.toml", scope),
            (
                "registries/stage_designs.toml",
                format!("{first}\n{own_row}"),
            ),
            (
                "registries/bootstrap_logs.json",
                r#"{"milestones":{},"schema":"fquarry.bootstrap_logs.v1"}"#.into(),
            ),
            ("stages/one/stage.json", stage),
        ] {
            let path = dir.path().join("tree").join(name);
            fs::create_dir_all(path.parent().expect("folder")).expect("folder");
            fs::write(path, &text).expect("write");
            files.insert(name.to_owned(), blake3_wire_digest(text.as_bytes()));
        }
        let toolchain = ToolchainDigest {
            channel: "1.100.0".into(),
            digest: d("toolchain"),
        };
        let manifest = CleanBuildManifest {
            source_tree: CleanBuildManifest::compute_source_tree_digest(&files).expect("tree"),
            generated_sources: Vec::new(),
            allowlisted_env: Vec::new(),
            build_scripts_and_proc_macros: Vec::new(),
            toolchain: toolchain.clone(),
            lock_checksums: d("Cargo.lock"),
            feature_union: d("features"),
            runner: RunnerReceipt {
                kind: RunnerKind::RchWorker,
                host: "ts1".into(),
                toolchain,
                clean_input_manifest: None,
            },
        };

        // The library signs a receipt for the registered stage; the program has to find that stage by itself.
        let mut bench = Bench::new(MilestoneId::M0, &[exit("GATE-CORE-01")]);
        bench.cut = manifest.digest().expect("cut");
        let mut passed = self::stage("one", "BD-900");
        passed.registered_stage = registered.registered_stage.clone();
        passed.scope.clone_from(&registered.scope);
        passed.expected_step_order = registered
            .expected_steps
            .iter()
            .map(|step| step.step.clone())
            .collect();
        passed.expected_output_digests = registered
            .expected_outputs
            .iter()
            .map(|OutputDigest { name, digest }| (name.clone(), digest.clone()))
            .collect();
        let frozen = Self {
            dir,
            receipt: bench.pass(&gate, &passed),
            key: bench.key,
        };
        frozen.write("manifest.json", &json!(manifest));
        let root = trust_root(vec![registered]);
        let bytes = root.to_canonical_jcs_bytes(VERIFY_BUDGET).expect("JCS");
        frozen.write("root.json", &serde_json::from_slice(&bytes).expect("JSON"));
        frozen
    }

    fn write(&self, name: &str, value: &Value) {
        let path = self.dir.path().join(name);
        fs::write(&path, value.to_string()).expect("write");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).expect("chmod");
        }
    }

    /// Run `fquarry-verify COMMAND` on the frozen tree: its exit code and what it printed.
    fn run(&self, command: &str, input: &Value, more: &[&str]) -> (i32, Value) {
        self.write("input.json", input);
        let key = hex(self.key.verifying_key().as_bytes());
        let mut args = vec![command, "--milestone", "M0", "--source-tree", "tree"];
        args.extend(["--manifest", "manifest.json", "--verifier-key", &key]);
        args.extend(["--input", "input.json"]);
        if command == "collect" {
            args.extend(["--trust", "root.json"]);
        }
        args.extend(more);
        let out = Command::new(env!("CARGO_BIN_EXE_fquarry-verify"))
            .current_dir(self.dir.path())
            .args(args)
            .output()
            .expect("run fquarry-verify");
        let answer = serde_json::from_slice(&out.stdout).expect("one JSON answer");
        (out.status.code().expect("exit code"), answer)
    }
}

#[test]
fn ac10_cli_collects_from_tree_and_trust_root_and_assembles_the_signed_receipt() {
    let frozen = Frozen::new();
    let receipts = json!({ "receipts": [frozen.receipt] });
    let (code, collected) = frozen.run("collect", &receipts, &["--out", "collection.json"]);
    assert_eq!(code, 0, "{collected}");
    assert_eq!(collected["signature_hex"], "");
    let written = fs::read(frozen.dir.path().join("collection.json")).expect("read");
    assert_eq!(
        serde_json::from_slice::<Value>(&written).expect("JSON"),
        collected
    );
    let (code, _) = frozen.run("collect", &receipts, &["--out", "collection.json"]);
    assert_eq!(code, 5, "a receipt never replaces another one");

    // The roster, the cut, the verifier and its key are not the input's to say.
    for (name, value) in [
        ("slots", json!([])),
        ("build_cut_digest", json!(d("another cut"))),
        ("verifier_principal", json!("another-verifier")),
        ("verifier_public_key_hex", json!("00")),
        ("verifier_signing_key_hex", json!("00")),
    ] {
        let mut input = receipts.clone();
        input[name] = value;
        let (code, answer) = frozen.run("collect", &input, &[]);
        assert_eq!(code, 8, "{name}: {answer}");
    }
    let (code, failure) = frozen.run("collect", &json!({ "receipts": [] }), &[]);
    assert_eq!(code, 8);
    assert_eq!(
        failure["first_failure_stage"],
        frozen.receipt.registered_stage.as_str()
    );

    let mut receipt: CollectionReceipt = serde_json::from_value(collected).expect("receipt");
    let assembly = |receipt: &CollectionReceipt| json!({ "collection_receipt": receipt, "statement": statement(MilestoneId::M0) });
    let (code, _) = frozen.run("assemble", &assembly(&receipt), &[]);
    assert_eq!(code, 8, "unsigned");
    let preimage = receipt.signing_preimage().expect("preimage");
    receipt.signature_hex = hex(&frozen.key.sign(&preimage).to_bytes());
    let (code, assembled) = frozen.run("assemble", &assembly(&receipt), &[]);
    assert_eq!(code, 0, "{assembled}");
    let scope = fs::read(frozen.dir.path().join("tree/registries/scope.toml")).expect("scope");
    assert_eq!(
        assembled["scope_allowlist_digest"],
        json!(blake3_wire_digest(&scope))
    );
    for name in [
        "required_exit_stages",
        "delivered_capabilities",
        "admitted_capabilities",
    ] {
        let mut own_list = assembly(&receipt);
        own_list[name] = json!([]);
        let (code, _) = frozen.run("assemble", &own_list, &[]);
        assert_eq!(code, 8, "{name} is not the input's to say");
    }
    let unstated = json!({ "collection_receipt": receipt });
    let (code, _) = frozen.run("assemble", &unstated, &[]);
    assert_eq!(code, 8, "a milestone receipt needs the statement");

    // Each part alone, which a driver logs as a step: the same answers as in the two receipts.
    let part = |command: &str, input: &Value, only: &str| {
        let (code, answer) = frozen.run(command, input, &["--only", only]);
        assert_eq!(code, 0, "{command} --only {only}: {answer}");
        answer
    };
    let (none, cut) = (json!({}), part("collect", &json!({}), "cut"));
    assert_eq!(
        cut["clean_build_manifest_digest"],
        json!(receipt.build_cut_digest)
    );
    assert_eq!(cut["scope_toml_digest"], json!(blake3_wire_digest(&scope)));
    assert_eq!(part("assemble", &none, "cut"), cut);
    let roster = part("collect", &none, "roster");
    assert_eq!(roster["roster_digest"], json!(receipt.roster_digest));
    let key = roster["input_slots"][0]["stage_key"].as_str().expect("key");
    let own = roster["collector_output_stage"].as_str().expect("own key");
    let record = json!(receipt.stage_records[0]);
    assert_eq!(part("collect", &receipts, key), record);
    assert_eq!(part("collect", &receipts, "bootstrap-logs"), json!([]));
    assert_eq!(part("assemble", &unstated, key), record);
    let checked = part("assemble", &unstated, own);
    for name in ["collection_receipt_digest", "required_exit_stages"] {
        assert_eq!(checked[name], assembled[name]);
    }
    assert_eq!(
        part("assemble", &assembly(&receipt), "capabilities"),
        assembled["delivered_capabilities"]
    );
    let mut unsigned = receipt.clone();
    unsigned.signature_hex.clear();
    let unsigned = json!({ "collection_receipt": unsigned });
    for (command, input, only, expected) in [
        ("collect", &json!({ "receipts": [] }), key, 8),
        ("collect", &receipts, own, 2),
        ("collect", &receipts, "capabilities", 2),
        ("assemble", &unsigned, key, 8),
        ("assemble", &unsigned, own, 8),
        ("assemble", &unstated, "capabilities", 8),
        ("assemble", &unstated, "roster", 2),
    ] {
        let (code, answer) = frozen.run(command, input, &["--only", only]);
        assert_eq!(code, expected, "{command} --only {only}: {answer}");
    }

    // A tree that the manifest does not describe is not the frozen cut.
    fs::write(frozen.dir.path().join("tree/added.rs"), "").expect("write");
    for (command, input) in [("collect", &receipts), ("assemble", &assembly(&receipt))] {
        for more in [&[][..], &["--only", "cut"]] {
            let (code, answer) = frozen.run(command, input, more);
            assert_eq!(code, 8, "{command} {more:?}: {answer}");
        }
    }
}

#[test]
fn cli_flags_are_needed_and_given_once() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_fquarry-verify"))
            .args(args)
            .output()
            .expect("run fquarry-verify")
            .status
            .code()
    };
    for args in [
        &["collect"][..],
        &["collect", "--milestone", "M9"],
        &["collect", "--milestone", "M0", "--milestone", "M0"],
        &["collect", "--milestone", "M0", "--verifier-key", "00"],
        &["collect", "--slots", "x"],
        &["collect", "--only", "cut", "--only", "roster"],
        &["assemble", "--milestone"],
        &["assemble", "--milestone", "M0", "--trust", "root.json"],
        &["bundle", "--stage-receipt"],
        &["bundle", "--stage-receipt", "a", "--stage-receipt", "b"],
    ] {
        assert_eq!(run(args), Some(2), "{args:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Any order of 3 to 40 receipts gives the same bytes; one receipt that is lost, repeated or of another cut holds
    /// the exit and names its stage.
    #[test]
    fn prop_collection_permutation_invariant_and_single_mutation_fails(
        (order, spoilt) in (3_usize..=40).prop_flat_map(|n| {
            (Just((0..n).collect::<Vec<_>>()).prop_shuffle(), 0..n)
        }),
        mutation in 0_u8..3,
    ) {
        let rows: Vec<_> = (0..order.len()).map(|i| exit(&format!("GATE-P-{i:02}"))).collect();
        let bench = Bench::new(MilestoneId::M0, &rows);
        let good = bench.passes();
        let collected = bench.collect(&good).expect("collection");
        let mut shuffled: Vec<_> = order.iter().map(|&i| good[i].clone()).collect();
        prop_assert_eq!(
            collected.canonical_jcs_bytes(),
            bench.collect(&shuffled).expect("collection").canonical_jcs_bytes()
        );

        let named = shuffled[spoilt].registered_stage.as_str().to_owned();
        match mutation {
            0 => {
                shuffled.remove(spoilt);
            }
            1 => shuffled.push(shuffled[spoilt].clone()),
            _ => {
                shuffled[spoilt] =
                    bench.changed(&shuffled[spoilt], |receipt| receipt.build_cut_digest = d("another"));
            }
        }
        let failure = bench.collect(&shuffled).expect_err("one receipt is spoilt");
        prop_assert_eq!(failure.exit_code, 8);
        prop_assert_eq!(&failure.stages_to_reproduce, &[named]);
    }
}
