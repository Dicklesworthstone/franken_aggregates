//! Unit, negative-control, treatment, shared-row, M1-parameterized, assembly,
//! BD-067 scope-invariant, and property tests for BD-068.01 (`fquarry-verify::gates::collect`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::gates::bundle::RunnerKind;
use fquarry_verify::gates::collect::{
    BootstrapSmokeLogSpec, CollectedStageOutcome, CollectionReceipt, CollectionTrust,
    CutFreezeRecord, DeliveredCapabilityReport, FallbackRule, FrozenMilestoneRoster,
    InputReceiptStatus, MilestoneId, MilestoneStageSlot, NarrowFallbackClaim, OutputComparisonMode,
    ReceiptIndependenceClaim, StageReceiptInput, StageTreatment, SyntheticTreeManifest,
    assemble_milestone_bundle, collect_milestone, evaluate_synthetic_tree_scope,
    is_never_on_a_fallback_gate, make_unsigned_test_standin_receipt, verify_bootstrap_smoke_log,
};
use fquarry_verify::gates::stage_design::{parse_section_45_3_rows, parse_stage_designs_toml};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::WireDigest;
use proptest::prelude::*;

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn sign_stage_receipt(r: &mut StageReceiptInput, sk: &SigningKey) {
    let pre = r
        .signing_preimage()
        .expect("stage receipt signing preimage");
    let sig = sk.sign(&pre);
    r.signature_hex = hex_encode(&sig.to_bytes());
}

fn sign_collection_receipt(c: &mut CollectionReceipt, sk: &SigningKey) {
    let pre = c
        .signing_preimage()
        .expect("collection receipt signing preimage");
    let sig = sk.sign(&pre);
    c.signature_hex = hex_encode(&sig.to_bytes());
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn d(tag: &str) -> WireDigest {
    blake3_wire_digest(tag.as_bytes())
}

fn make_trust(sk: &SigningKey) -> CollectionTrust {
    let mut hosts = BTreeSet::new();
    hosts.insert("ts1".to_owned());
    hosts.insert("hz4".to_owned());
    CollectionTrust {
        verifier_principal: "fquarry-verifier".into(),
        verifier_verifying_key: sk.verifying_key(),
        allowed_runner_hosts: hosts,
        registered_bootstrap_logs: Vec::new(),
    }
}

fn make_slot(
    stage_tag: &str,
    gate: &str,
    ms: &str,
    treatment: StageTreatment,
    fallback: FallbackRule,
) -> MilestoneStageSlot {
    let mut expected_out = BTreeMap::new();
    expected_out.insert("artifact".into(), d(&format!("out:{stage_tag}")));
    MilestoneStageSlot {
        registered_stage: d(stage_tag),
        gate: gate.into(),
        scope: format!("scope:{gate}"),
        milestone_spec: ms.into(),
        treatment,
        fallback,
        sub_rosters: Vec::new(),
        is_collector_output: false,
        expected_step_order: vec!["s1".into(), "s2".into()],
        expected_output_digests: expected_out,
        output_mode: OutputComparisonMode::PortableExactDigest,
    }
}

fn make_signed_receipt(
    slot: &MilestoneStageSlot,
    receipt_id: &str,
    sub_roster: Option<&str>,
    cut: &WireDigest,
    sk: &SigningKey,
) -> StageReceiptInput {
    let mut r = StageReceiptInput {
        receipt_id: receipt_id.into(),
        registered_stage: slot.registered_stage.clone(),
        sub_roster: sub_roster.map(ToOwned::to_owned),
        gate: slot.gate.clone(),
        scope: slot.scope.clone(),
        producer: "producer-agent".into(),
        verifier: "fquarry-verifier".into(),
        build_cut_digest: cut.clone(),
        runner_kind: RunnerKind::RchWorker,
        runner_host: "ts1".into(),
        status: InputReceiptStatus::Pass,
        independence: vec![
            ReceiptIndependenceClaim::Custody {
                principal: "fquarry-verifier".into(),
                storage: "verifier-root".into(),
            },
            ReceiptIndependenceClaim::Recomputation {
                pinned_inputs: cut.clone(),
            },
        ],
        step_log_order: slot.expected_step_order.clone(),
        output_digests: slot.expected_output_digests.clone(),
        observed_micro_units: None,
        sealer_key_id: None,
        sealed_attestation_digest: None,
        narrow_fallback: None,
        signature_hex: String::new(),
    };
    sign_stage_receipt(&mut r, sk);
    r
}

#[test]
fn frozen_real_m0_roster_matches_section_45_3_and_excludes_collector_and_m0_m1() {
    let root = repo_root();
    let plan =
        fs::read_to_string(root.join("COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md")).unwrap();
    let rows = parse_section_45_3_rows(&plan);
    let _designs = parse_stage_designs_toml(
        &fs::read_to_string(root.join("registries/stage_designs.toml")).unwrap(),
    )
    .unwrap();

    let slots: Vec<MilestoneStageSlot> = rows
        .iter()
        .map(|r| MilestoneStageSlot {
            registered_stage: r.stage_key.clone(),
            gate: r.gate.clone(),
            scope: r.scope.clone(),
            milestone_spec: r.milestone.clone(),
            treatment: match r.treatment.as_str() {
                "exit" => StageTreatment::Exit,
                "capability" => StageTreatment::Capability,
                "monitor" => StageTreatment::Monitor,
                other => panic!("unexpected treatment {other}"),
            },
            fallback: FallbackRule::DateMoves,
            sub_rosters: Vec::new(),
            is_collector_output: r.milestone == "M0"
                && r.gate == "GATE-VERIFY-01"
                && r.bead == "BD-068",
            expected_step_order: vec!["run".into()],
            expected_output_digests: BTreeMap::new(),
            output_mode: OutputComparisonMode::PortableExactDigest,
        })
        .collect();

    let m0_roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots).unwrap();
    // 47 M0 rows = 1 collector output (BD-068 GATE-VERIFY-01) + 46 input slots (39 exits + 6 capabilities + 1 monitor).
    assert!(m0_roster.collector_output_stage.is_some());
    assert_eq!(m0_roster.input_slots.len(), 46);
    assert_eq!(m0_roster.required_exit_stages().len(), 40);
    // M0-M1 window (GATE-AUTH-01) MUST NOT be claimed at M0!
    assert!(
        !m0_roster
            .input_slots
            .iter()
            .any(|s| s.gate == "GATE-AUTH-01")
    );

    // Determinism of roster digest across re-freeze.
    let m0_roster_2 = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots).unwrap();
    assert_eq!(m0_roster.roster_digest, m0_roster_2.roster_digest);

    // At M1, M0-M1 window GATE-AUTH-01 IS claimed!
    let m1_roster = FrozenMilestoneRoster::freeze(MilestoneId::M1, &slots).unwrap();
    assert!(
        m1_roster
            .input_slots
            .iter()
            .any(|s| s.gate == "GATE-AUTH-01")
    );
}

#[test]
fn collection_all_negative_controls_and_reproduction_clears_hold() {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let trust = make_trust(&sk);
    let cut = d("frozen-release-cut-1");

    let s1 = make_slot(
        "stage:core",
        "GATE-CORE-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let s2 = make_slot(
        "stage:claim",
        "GATE-CLAIM-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let mut own = make_slot(
        "stage:collect",
        "GATE-VERIFY-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    own.is_collector_output = true;

    let roster =
        FrozenMilestoneRoster::freeze(MilestoneId::M0, &[s1.clone(), s2.clone(), own.clone()])
            .unwrap();
    let r1 = make_signed_receipt(&s1, "rcpt-1", None, &cut, &sk);
    let r2 = make_signed_receipt(&s2, "rcpt-2", None, &cut, &sk);
    let boot = BTreeMap::new();

    // Baseline pass + canonical byte stability across two identical runs (emitted unsigned)!
    let c1 = collect_milestone(&trust, &roster, &cut, &[r1.clone(), r2.clone()], &boot).unwrap();
    let c2 = collect_milestone(&trust, &roster, &cut, &[r2.clone(), r1.clone()], &boot).unwrap();
    assert!(
        !c1.is_signed(),
        "collect_milestone must emit an unsigned receipt (AC 10)"
    );
    assert_eq!(
        c1.canonical_jcs_bytes().unwrap(),
        c2.canonical_jcs_bytes().unwrap()
    );

    // 1. Omitted stage -> exit 8
    let err_omit =
        collect_milestone(&trust, &roster, &cut, std::slice::from_ref(&r1), &boot).unwrap_err();
    assert_eq!(err_omit.exit_code, 8);
    assert!(err_omit.reason.contains("omitted"));
    assert_eq!(
        err_omit.valid_unaffected_stages,
        vec![s1.registered_stage.clone()]
    );

    // 2. Reordered steps -> exit 8
    let mut bad_order = r2.clone();
    bad_order.step_log_order = vec!["s2".into(), "s1".into()];
    sign_stage_receipt(&mut bad_order, &sk);
    let err_ord =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), bad_order], &boot).unwrap_err();
    assert_eq!(err_ord.exit_code, 8);
    assert!(err_ord.reason.contains("step order"));

    // 3. Duplicate step -> exit 8
    let mut dup_step = r2.clone();
    dup_step.step_log_order = vec!["s1".into(), "s1".into()];
    sign_stage_receipt(&mut dup_step, &sk);
    let err_dup_s =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), dup_step], &boot).unwrap_err();
    assert_eq!(err_dup_s.exit_code, 8);
    assert!(err_dup_s.reason.contains("duplicate step"));

    // 4. Wrong-cut receipt -> exit 8, invalidates ONLY s2; re-supplying reproduced r2 clears hold!
    let wrong_cut = make_signed_receipt(&s2, "rcpt-2-wrong", None, &d("other-cut"), &sk);
    let err_cut =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), wrong_cut], &boot).unwrap_err();
    assert_eq!(err_cut.exit_code, 8);
    assert!(err_cut.reason.contains("wrong-cut"));
    assert_eq!(
        err_cut.stages_to_reproduce,
        vec![s2.registered_stage.as_str().to_owned()]
    );
    assert_eq!(
        err_cut.valid_unaffected_stages,
        vec![s1.registered_stage.clone()]
    );
    // Re-supply reproduced receipt on same cut -> clears hold!
    assert!(collect_milestone(&trust, &roster, &cut, &[r1.clone(), r2.clone()], &boot).is_ok());

    // 5. Unregistered runner -> exit 8
    let mut bad_runner = r2.clone();
    bad_runner.runner_host = "rogue-ci-runner".into();
    sign_stage_receipt(&mut bad_runner, &sk);
    let err_run =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), bad_runner], &boot).unwrap_err();
    assert_eq!(err_run.exit_code, 8);
    assert!(err_run.reason.contains("unregistered runner"));

    // 6. Substituted principal (producer == verifier) -> exit 8
    let mut sub_princ = r2.clone();
    sub_princ.producer = "fquarry-verifier".into();
    sign_stage_receipt(&mut sub_princ, &sk);
    let err_pr =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), sub_princ], &boot).unwrap_err();
    assert_eq!(err_pr.exit_code, 8);
    assert!(err_pr.reason.contains("substituted principal"));

    // 7. One receipt supplied in two stage slots (duplicate receipt_id) -> exit 8
    let mut reused = r2.clone();
    reused.receipt_id = r1.receipt_id.clone();
    sign_stage_receipt(&mut reused, &sk);
    let err_reuse =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), reused], &boot).unwrap_err();
    assert_eq!(err_reuse.exit_code, 8);
    assert!(err_reuse.reason.contains("duplicate receipt_id"));

    // The same receipt in both slots -> the stage whose slot it took is named as omitted (BD-067, D1)
    let err_two_slots =
        collect_milestone(&trust, &roster, &cut, &[r1.clone(), r1.clone()], &boot).unwrap_err();
    assert_eq!(err_two_slots.exit_code, 8);
    assert!(
        err_two_slots
            .reason
            .contains("omitted required exit stage GATE-CLAIM-01")
    );
    assert_eq!(
        err_two_slots.stages_to_reproduce,
        [&s1, &s2].map(|slot| slot.registered_stage.as_str().to_owned())
    );

    // 8. Collector's own output stage injected in input roster -> exit 8
    let own_rcpt = make_signed_receipt(&own, "rcpt-own", None, &cut, &sk);
    let err_own = collect_milestone(&trust, &roster, &cut, &[r1, r2, own_rcpt], &boot).unwrap_err();
    assert_eq!(err_own.exit_code, 8);
    assert!(err_own.reason.contains("collector's own"));
}

#[test]
fn treatments_fallbacks_optional_dispositions_output_modes_and_bootstrap() {
    let sk = SigningKey::from_bytes(&[9u8; 32]);
    let mut trust = make_trust(&sk);
    let cut = d("cut-treatments");

    // Verify §45.1 never-on-a-fallback list membership.
    for g in [
        "GATE-SCOPE-01",
        "GATE-WALL-01",
        "GATE-GYM-03",
        "GATE-LEDGER-03",
    ] {
        assert!(is_never_on_a_fallback_gate(g));
    }

    // 1. Narrow fallback accepted ONLY on narrow-registered non-safety gate with independent narrow receipt!
    let s_fa = make_slot(
        "s:fa",
        "GATE-FA-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::Narrow {
            allowed_narrow_scope: "NotBookedInFA".into(),
        },
    );
    // 2. Mixed row (GATE-MATDB-01): narrows on pack_parity_failure, refuses on licence_failure!
    let s_matdb = make_slot(
        "s:matdb",
        "GATE-MATDB-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::Mixed {
            safety_failure_tags: vec!["licence_failure".into(), "custody_failure".into()],
            allowed_narrow_scope: "local_cards_only".into(),
        },
    );
    // 3. Never-on-a-fallback gate (GATE-WALL-01) refuses ANY fallback!
    let s_wall = make_slot(
        "s:wall",
        "GATE-WALL-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    // 4. Tolerance output mode + Sealed attestation output mode!
    let mut s_tol = make_slot(
        "s:tol",
        "GATE-TALLY-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    s_tol.output_mode = OutputComparisonMode::ToleranceMicroUnits {
        expected_micro_units: 1_000_000,
        max_abs_delta_micro_units: 50,
    };
    let mut s_seal = make_slot(
        "s:seal",
        "GATE-SEAL-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    s_seal.output_mode = OutputComparisonMode::SealedAttestation {
        required_sealer_key_id: "sealer-k1".into(),
        expected_attestation_digest: d("sealed-att-1"),
    };
    // 5. Optional capability (failed -> withheld) + missing capability (-> NotYetEvaluatedAtCut) + monitor (never blocks!)
    let s_cap_fail = make_slot(
        "s:cap1",
        "GATE-GEO-04",
        "M0",
        StageTreatment::Capability,
        FallbackRule::WithholdCapability,
    );
    let s_cap_miss = make_slot(
        "s:cap2",
        "INT-SLICE-001",
        "M0",
        StageTreatment::Capability,
        FallbackRule::WithholdCapability,
    );
    let s_mon = make_slot(
        "s:mon",
        "GATE-FCST-03",
        "M0",
        StageTreatment::Monitor,
        FallbackRule::MonitorOnly,
    );

    // Bootstrap smoke log spec (never grants gate/milestone credit alone!).
    trust.registered_bootstrap_logs.push(BootstrapSmokeLogSpec {
        bead_id: "BD-001".into(),
        expected_steps: vec!["step-a".into(), "step-b".into()],
        issues_stage_receipt: false,
    });
    let good_boot = format!(
        "{{\"run_id\":\"r1\",\"step\":\"step-a\",\"world\":\"Replay\",\"command\":\"xtask a\",\"argv_digest\":\"{}\",\"exit_code\":0,\"duration_ms\":5,\"output_digests\":{{}}}}\n\
         {{\"run_id\":\"r1\",\"step\":\"step-b\",\"world\":\"Replay\",\"command\":\"xtask b\",\"argv_digest\":\"{}\",\"exit_code\":0,\"duration_ms\":6,\"output_digests\":{{}}}}\n",
        d("a"),
        d("b")
    );
    let boot_chk =
        verify_bootstrap_smoke_log(&trust.registered_bootstrap_logs[0], &good_boot).unwrap();
    assert!(!boot_chk.credit_granted);
    // Reordered bootstrap log fails!
    let bad_boot = format!(
        "{{\"run_id\":\"r1\",\"step\":\"step-b\",\"world\":\"Replay\",\"command\":\"xtask b\",\"argv_digest\":\"{}\",\"exit_code\":0,\"duration_ms\":6,\"output_digests\":{{}}}}\n\
         {{\"run_id\":\"r1\",\"step\":\"step-a\",\"world\":\"Replay\",\"command\":\"xtask a\",\"argv_digest\":\"{}\",\"exit_code\":0,\"duration_ms\":5,\"output_digests\":{{}}}}\n",
        d("b"),
        d("a")
    );
    assert!(verify_bootstrap_smoke_log(&trust.registered_bootstrap_logs[0], &bad_boot).is_err());

    let roster = FrozenMilestoneRoster::freeze(
        MilestoneId::M0,
        &[
            s_fa.clone(),
            s_matdb.clone(),
            s_wall.clone(),
            s_tol.clone(),
            s_seal.clone(),
            s_cap_fail.clone(),
            s_cap_miss.clone(),
            s_mon.clone(),
        ],
    )
    .unwrap();

    let mut r_fa = make_signed_receipt(&s_fa, "r-fa", None, &cut, &sk);
    r_fa.status = InputReceiptStatus::Fail;
    r_fa.narrow_fallback = Some(NarrowFallbackClaim {
        failed_verdict_receipt_id: "fail-fa-1".into(),
        failure_tag: "fa_bridge_unavailable".into(),
        narrowed_scope: "NotBookedInFA".into(),
        independent_narrow_receipt_id: "narrow-fa-1".into(),
    });
    sign_stage_receipt(&mut r_fa, &sk);

    let mut r_matdb = make_signed_receipt(&s_matdb, "r-matdb", None, &cut, &sk);
    r_matdb.status = InputReceiptStatus::Fail;
    r_matdb.narrow_fallback = Some(NarrowFallbackClaim {
        failed_verdict_receipt_id: "fail-matdb-1".into(),
        failure_tag: "pack_parity_failure".into(),
        narrowed_scope: "local_cards_only".into(),
        independent_narrow_receipt_id: "narrow-matdb-1".into(),
    });
    sign_stage_receipt(&mut r_matdb, &sk);

    let r_wall = make_signed_receipt(&s_wall, "r-wall", None, &cut, &sk);

    let mut r_tol = make_signed_receipt(&s_tol, "r-tol", None, &cut, &sk);
    r_tol.observed_micro_units = Some(1_000_025);
    sign_stage_receipt(&mut r_tol, &sk);

    let mut r_seal = make_signed_receipt(&s_seal, "r-seal", None, &cut, &sk);
    r_seal.sealer_key_id = Some("sealer-k1".into());
    r_seal.sealed_attestation_digest = Some(d("sealed-att-1"));
    sign_stage_receipt(&mut r_seal, &sk);

    let mut r_cap_fail = make_signed_receipt(&s_cap_fail, "r-cap1", None, &cut, &sk);
    r_cap_fail.status = InputReceiptStatus::Fail;
    sign_stage_receipt(&mut r_cap_fail, &sk);

    let mut r_mon = make_signed_receipt(&s_mon, "r-mon", None, &cut, &sk);
    r_mon.status = InputReceiptStatus::Pending;
    sign_stage_receipt(&mut r_mon, &sk);

    let mut boot_map = BTreeMap::new();
    boot_map.insert("BD-001".into(), good_boot);

    let coll = collect_milestone(
        &trust,
        &roster,
        &cut,
        &[
            r_fa.clone(),
            r_matdb.clone(),
            r_wall.clone(),
            r_tol.clone(),
            r_seal.clone(),
            r_cap_fail.clone(),
            r_mon.clone(),
        ],
        &boot_map,
    )
    .unwrap();

    // Confirm narrowed outcomes, withheld capability, NotYetEvaluatedAtCut, and MonitorReported!
    assert!(coll.stage_records.iter().any(|r| matches!(
        &r.outcome,
        CollectedStageOutcome::PassedNarrowed { admitted_scope, .. } if admitted_scope == "NotBookedInFA"
    )));
    assert!(
        coll.stage_records
            .iter()
            .any(|r| matches!(&r.outcome, CollectedStageOutcome::WithheldCapability { .. }))
    );
    assert!(
        coll.stage_records
            .iter()
            .any(|r| matches!(&r.outcome, CollectedStageOutcome::NotYetEvaluatedAtCut))
    );
    assert!(
        coll.stage_records
            .iter()
            .any(|r| matches!(&r.outcome, CollectedStageOutcome::MonitorReported { .. }))
    );

    // Safety tag on mixed row -> REFUSED (exit 8)!
    let mut bad_mixed = r_matdb;
    bad_mixed.narrow_fallback.as_mut().unwrap().failure_tag = "licence_failure".into();
    sign_stage_receipt(&mut bad_mixed, &sk);
    let err_mix = collect_milestone(
        &trust,
        &roster,
        &cut,
        &[
            r_fa.clone(),
            bad_mixed,
            r_wall.clone(),
            r_tol.clone(),
            r_seal.clone(),
        ],
        &boot_map,
    )
    .unwrap_err();
    assert_eq!(err_mix.exit_code, 8);
    assert!(err_mix.reason.contains("safety predicate"));

    // Never-on-a-fallback gate (GATE-WALL-01) offered fallback -> REFUSED (exit 8)!
    let mut bad_wall = r_wall;
    bad_wall.status = InputReceiptStatus::Fail;
    bad_wall.narrow_fallback = Some(NarrowFallbackClaim {
        failed_verdict_receipt_id: "f".into(),
        failure_tag: "minor".into(),
        narrowed_scope: "narrow".into(),
        independent_narrow_receipt_id: "n".into(),
    });
    sign_stage_receipt(&mut bad_wall, &sk);
    let err_wall = collect_milestone(
        &trust,
        &roster,
        &cut,
        &[
            r_fa,
            make_signed_receipt(&s_matdb, "r-m-ok", None, &cut, &sk),
            bad_wall,
            r_tol,
            r_seal,
        ],
        &boot_map,
    )
    .unwrap_err();
    assert_eq!(err_wall.exit_code, 8);
    assert!(err_wall.reason.contains("never-on-a-fallback"));
}

#[test]
fn m1_parameterized_shared_rows_dual_slots_and_assembly_check() {
    let sk = SigningKey::from_bytes(&[13u8; 32]);
    let trust = make_trust(&sk);
    let cut = d("m1-frozen-cut");

    // M1 roster: qualification window ending at M1 (GATE-AUTH-01, M0–M1),
    // two distinct slots of INT-NUM-001 (BD-031 and BD-029),
    // two-bead shared row GATE-HAUL-02 (BD-061 and BD-035),
    // plus BD-065 collector output stage!
    let s_auth = make_slot(
        "m1:auth01",
        "GATE-AUTH-01",
        "M0–M1",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let s_num1 = make_slot(
        "m1:num:bd031",
        "INT-NUM-001",
        "M1",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let s_num2 = make_slot(
        "m1:num:bd029",
        "INT-NUM-001",
        "M1",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let mut s_haul = make_slot(
        "m1:haul02",
        "GATE-HAUL-02",
        "M1",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    s_haul.sub_rosters = vec!["BD-061".into(), "BD-035".into()];
    let mut s_coll = make_slot(
        "m1:collect",
        "GATE-VERIFY-01",
        "M1",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    s_coll.is_collector_output = true;

    let all = vec![
        s_auth.clone(),
        s_num1.clone(),
        s_num2.clone(),
        s_haul.clone(),
        s_coll.clone(),
    ];
    let m1_roster = FrozenMilestoneRoster::freeze(MilestoneId::M1, &all).unwrap();
    assert_eq!(m1_roster.input_slots.len(), 4);
    assert_eq!(m1_roster.required_exit_stages().len(), 5);

    let r_auth = make_signed_receipt(&s_auth, "r-auth", None, &cut, &sk);
    let r_num1 = make_signed_receipt(&s_num1, "r-num1", None, &cut, &sk);
    let r_num2 = make_signed_receipt(&s_num2, "r-num2", None, &cut, &sk);
    let r_h61 = make_signed_receipt(&s_haul, "r-h61", Some("BD-061"), &cut, &sk);
    let r_h35 = make_signed_receipt(&s_haul, "r-h35", Some("BD-035"), &cut, &sk);
    let boot = BTreeMap::new();

    // Missing one sub-roster (BD-035) on shared row -> holds exit naming BD-035!
    let err_sub = collect_milestone(
        &trust,
        &m1_roster,
        &cut,
        &[
            r_auth.clone(),
            r_num1.clone(),
            r_num2.clone(),
            r_h61.clone(),
        ],
        &boot,
    )
    .unwrap_err();
    assert_eq!(err_sub.exit_code, 8);
    assert!(err_sub.reason.contains("BD-035"));

    // Feeding one receipt into both INT-NUM-001 slots -> fails!
    let mut dup_slot = r_num2.clone();
    dup_slot.receipt_id = r_num1.receipt_id.clone();
    sign_stage_receipt(&mut dup_slot, &sk);
    let err_dual = collect_milestone(
        &trust,
        &m1_roster,
        &cut,
        &[
            r_auth.clone(),
            r_num1.clone(),
            dup_slot,
            r_h61.clone(),
            r_h35.clone(),
        ],
        &boot,
    )
    .unwrap_err();
    assert_eq!(err_dual.exit_code, 8);

    // Full M1 collection succeeds (unsigned), then external signing -> BD-044 / BD-025 assembly check succeeds!
    let mut coll = collect_milestone(
        &trust,
        &m1_roster,
        &cut,
        &[r_auth, r_num1, r_num2, r_h61, r_h35],
        &boot,
    )
    .unwrap();
    assert!(!coll.is_signed());
    sign_collection_receipt(&mut coll, &sk);

    let cap_report = DeliveredCapabilityReport {
        milestone: MilestoneId::M1,
        admitted_capabilities: vec![],
        withheld_or_pending_capabilities: vec![],
    };
    let req_stages = m1_roster.required_exit_stages();
    let ms_rcpt = assemble_milestone_bundle(
        &coll,
        &cut,
        &d("scope-toml-m1"),
        &req_stages,
        cap_report.clone(),
        &sk.verifying_key(),
    )
    .unwrap();
    assert!(!ms_rcpt.issues_stage_verdicts);
    assert_eq!(ms_rcpt.required_exit_stages.len(), 5);

    // Assembly with one required exit stage missing from collection -> holds exit (exit 8)!
    let mut extra_req = req_stages;
    extra_req.push(d("missing-extra-stage"));
    let err_asm = assemble_milestone_bundle(
        &coll,
        &cut,
        &d("scope-toml-m1"),
        &extra_req,
        cap_report,
        &sk.verifying_key(),
    )
    .unwrap_err();
    assert_eq!(err_asm.exit_code, 8);
    assert_eq!(err_asm.missing_exit_stages, vec![d("missing-extra-stage")]);

    // BD-067 cut-freeze + D1 test-key stand-in receipt rejected by real verifier key!
    let freeze = CutFreezeRecord {
        milestone: MilestoneId::M0,
        git_commit_hex: "397a6ce".into(),
        clean_build_manifest_digest: cut.clone(),
        scope_toml_digest: d("scope"),
        stage_registry_digest: d("stage-reg"),
    };
    assert_eq!(freeze.cut_digest().unwrap(), freeze.cut_digest().unwrap());
    let untrusted_sk = SigningKey::from_bytes(&[99u8; 32]);
    let mut standin = make_unsigned_test_standin_receipt(
        &s_auth.registered_stage,
        "GATE-AUTH-01",
        &s_auth.scope,
        &cut,
    );
    sign_stage_receipt(&mut standin, &untrusted_sk);
    let err_d1 = collect_milestone(&trust, &m1_roster, &cut, &[standin], &boot).unwrap_err();
    assert_eq!(err_d1.exit_code, 8);

    // Fresh-eyes audit regressions:
    // (1) Bootstrap smoke log rejects forbidden exit_code 1 and invalid world!
    let boot_spec = BootstrapSmokeLogSpec {
        bead_id: "BD-REG".into(),
        expected_steps: vec!["s1".into()],
        issues_stage_receipt: false,
    };
    let bad_exit1 = format!(
        "{{\"run_id\":\"r1\",\"step\":\"s1\",\"world\":\"Replay\",\"command\":\"x\",\"argv_digest\":\"{}\",\"exit_code\":1,\"duration_ms\":1,\"output_digests\":{{}}}}\n",
        d("a")
    );
    assert!(verify_bootstrap_smoke_log(&boot_spec, &bad_exit1).is_err());
    let bad_world = format!(
        "{{\"run_id\":\"r1\",\"step\":\"s1\",\"world\":\"Bogus\",\"command\":\"x\",\"argv_digest\":\"{}\",\"exit_code\":0,\"duration_ms\":1,\"output_digests\":{{}}}}\n",
        d("a")
    );
    assert!(verify_bootstrap_smoke_log(&boot_spec, &bad_world).is_err());

    // (2) Assembly rejects mismatched schema, duplicate required_exit_stages, and wrong capability milestone!
    let mut bad_schema = coll.clone();
    bad_schema.schema = "fquarry.wrong_schema.v0".into();
    assert!(
        assemble_milestone_bundle(
            &bad_schema,
            &cut,
            &d("scope-toml-m1"),
            &m1_roster.required_exit_stages(),
            DeliveredCapabilityReport {
                milestone: MilestoneId::M1,
                admitted_capabilities: vec![],
                withheld_or_pending_capabilities: vec![],
            },
            &sk.verifying_key(),
        )
        .is_err()
    );
    let mut dup_req = m1_roster.required_exit_stages();
    dup_req.push(dup_req[0].clone());
    assert!(
        assemble_milestone_bundle(
            &coll,
            &cut,
            &d("scope-toml-m1"),
            &dup_req,
            DeliveredCapabilityReport {
                milestone: MilestoneId::M1,
                admitted_capabilities: vec![],
                withheld_or_pending_capabilities: vec![],
            },
            &sk.verifying_key(),
        )
        .is_err()
    );
    assert!(
        assemble_milestone_bundle(
            &coll,
            &cut,
            &d("scope-toml-m1"),
            &m1_roster.required_exit_stages(),
            DeliveredCapabilityReport {
                milestone: MilestoneId::M0,
                admitted_capabilities: vec![],
                withheld_or_pending_capabilities: vec![],
            },
            &sk.verifying_key(),
        )
        .is_err()
    );

    // (3) Custody principal spoofing & self-citing narrow fallback refused!
    let mut spoof_custody = make_signed_receipt(&s_auth, "r-spoof-cust", None, &cut, &sk);
    spoof_custody.independence = vec![
        ReceiptIndependenceClaim::Custody {
            principal: "producer-agent".into(),
            storage: "verifier-root".into(),
        },
        ReceiptIndependenceClaim::Recomputation {
            pinned_inputs: cut.clone(),
        },
    ];
    sign_stage_receipt(&mut spoof_custody, &sk);
    assert!(collect_milestone(&trust, &m1_roster, &cut, &[spoof_custody], &boot).is_err());

    let s_narrow = make_slot(
        "s:narrow-reg",
        "GATE-FA-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::Narrow {
            allowed_narrow_scope: "NotBookedInFA".into(),
        },
    );
    let r_narrow_roster =
        FrozenMilestoneRoster::freeze(MilestoneId::M0, std::slice::from_ref(&s_narrow)).unwrap();
    let mut self_narrow = make_signed_receipt(&s_narrow, "r-self-narrow", None, &cut, &sk);
    self_narrow.status = InputReceiptStatus::Fail;
    self_narrow.narrow_fallback = Some(NarrowFallbackClaim {
        failed_verdict_receipt_id: "same-id".into(),
        failure_tag: "fa_down".into(),
        narrowed_scope: "NotBookedInFA".into(),
        independent_narrow_receipt_id: "same-id".into(),
    });
    sign_stage_receipt(&mut self_narrow, &sk);
    assert!(collect_milestone(&trust, &r_narrow_roster, &cut, &[self_narrow], &boot).is_err());
}

/// AC 10 planted negatives:
/// 1. `collect_milestone` emits an unsigned `CollectionReceipt` that `verify_signature` and
///    `assemble_milestone_bundle` MUST refuse (exit 8).
/// 2. A `CollectionReceipt` signed by a different key MUST be refused (exit 8).
/// 3. Signing the exact unsigned receipt with the trusted verifier key succeeds.
#[test]
fn ac10_collect_emits_unsigned_and_assemble_refuses_unsigned_or_wrong_key_receipt() {
    let trusted_sk = SigningKey::from_bytes(&[31u8; 32]);
    let wrong_sk = SigningKey::from_bytes(&[88u8; 32]);
    let trust = make_trust(&trusted_sk);
    let cut = d("ac10-cut");

    let s1 = make_slot(
        "ac10:s1",
        "GATE-CORE-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, std::slice::from_ref(&s1)).unwrap();
    let r1 = make_signed_receipt(&s1, "rcpt-ac10-1", None, &cut, &trusted_sk);
    let boot = BTreeMap::new();

    let unsigned = collect_milestone(&trust, &roster, &cut, &[r1], &boot).unwrap();
    assert!(!unsigned.is_signed());
    assert!(unsigned.signature_hex.is_empty());

    // Unsigned receipt refused by verify_signature and assemble_milestone_bundle.
    let err_sig = unsigned
        .verify_signature(&trusted_sk.verifying_key())
        .expect_err("unsigned receipt must fail verify_signature");
    assert!(err_sig.contains("unsigned"), "{err_sig}");

    let cap = DeliveredCapabilityReport {
        milestone: MilestoneId::M0,
        admitted_capabilities: vec![],
        withheld_or_pending_capabilities: vec![],
    };
    let req = roster.required_exit_stages();
    let err_unsigned = assemble_milestone_bundle(
        &unsigned,
        &cut,
        &d("scope-ac10"),
        &req,
        cap.clone(),
        &trusted_sk.verifying_key(),
    )
    .expect_err("unsigned receipt must be refused by assemble_milestone_bundle");
    assert_eq!(err_unsigned.exit_code, 8);
    assert!(
        err_unsigned.reason.contains("unsigned"),
        "{}",
        err_unsigned.reason
    );

    // Planted negative: signed by a DIFFERENT key -> refused (exit 8).
    let mut wrong_signed = unsigned.clone();
    sign_collection_receipt(&mut wrong_signed, &wrong_sk);
    assert!(
        wrong_signed
            .verify_signature(&trusted_sk.verifying_key())
            .is_err()
    );
    let err_wrong_key = assemble_milestone_bundle(
        &wrong_signed,
        &cut,
        &d("scope-ac10"),
        &req,
        cap.clone(),
        &trusted_sk.verifying_key(),
    )
    .expect_err("wrong-key signed receipt must be refused");
    assert_eq!(err_wrong_key.exit_code, 8);
    assert!(
        err_wrong_key
            .reason
            .contains("signature verification failed"),
        "{}",
        err_wrong_key.reason
    );

    // Control: signed by the trusted key -> succeeds!
    let mut right_signed = unsigned;
    sign_collection_receipt(&mut right_signed, &trusted_sk);
    right_signed
        .verify_signature(&trusted_sk.verifying_key())
        .expect("trusted signature verifies");
    let assembled = assemble_milestone_bundle(
        &right_signed,
        &cut,
        &d("scope-ac10"),
        &req,
        cap,
        &trusted_sk.verifying_key(),
    )
    .expect("trusted signed receipt assembles");
    assert!(!assembled.issues_stage_verdicts);
}

/// Live CLI roundtrip for AC 10:
/// - `fquarry-verify collect` refuses legacy `verifier_signing_key_hex` in its input JSON (exit 8).
/// - `fquarry-verify collect` with `verifier_public_key_hex` emits unsigned canonical JCS bytes (exit 0).
/// - `fquarry-verify assemble` refuses the unsigned receipt (exit 8) and a wrong-key signed receipt (exit 8).
/// - When `xtask` is present (`BD068_01_XTASK_BIN` or sibling binary in `target/debug`), signs the
///   exact `fquarry-verify collect` output through `xtask sign-collection-receipt` under 0600 custody
///   and verifies it end-to-end in `fquarry-verify assemble` (exit 0 + wrong-key exit 8 + 0644 exit 7).
#[test]
fn ac10_cli_collect_refuses_secret_key_and_roundtrips_through_signer_to_assemble() {
    let verify_bin = PathBuf::from(env!("CARGO_BIN_EXE_fquarry-verify"));
    let tmp = tempfile::tempdir().expect("tempdir");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700)).expect("chmod dir");
    }

    let trusted_sk = SigningKey::from_bytes(&[41u8; 32]);
    let wrong_sk = SigningKey::from_bytes(&[77u8; 32]);
    let trusted_vk_hex = hex_encode(trusted_sk.verifying_key().as_bytes());
    let cut = d("ac10-cli-cut");
    let scope_digest = d("ac10-cli-scope");

    let s1 = make_slot(
        "ac10-cli:s1",
        "GATE-CORE-01",
        "M0",
        StageTreatment::Exit,
        FallbackRule::DateMoves,
    );
    let r1 = make_signed_receipt(&s1, "rcpt-ac10-cli-1", None, &cut, &trusted_sk);

    // 1. Secret key in verifier input file MUST be refused (exit 8).
    let secret_input_path = tmp.path().join("collect_with_secret.json");
    let secret_payload = serde_json::json!({
        "verifier_principal": "fquarry-verifier",
        "verifier_signing_key_hex": hex_encode(&trusted_sk.to_bytes()),
        "allowed_runner_hosts": ["ts1"],
        "build_cut_digest": cut,
        "slots": [&s1],
        "receipts": [&r1],
    });
    fs::write(
        &secret_input_path,
        serde_json::to_vec(&secret_payload).unwrap(),
    )
    .unwrap();
    let bad_collect = Command::new(&verify_bin)
        .args([
            "collect",
            "--milestone",
            "M0",
            "--input",
            secret_input_path.to_str().unwrap(),
        ])
        .output()
        .expect("run fquarry-verify collect with secret");
    assert_eq!(
        bad_collect.status.code(),
        Some(8),
        "verifier must refuse secret key input: {}",
        String::from_utf8_lossy(&bad_collect.stdout)
    );

    // 2. Public-key-only input -> collect succeeds (exit 0) and writes unsigned receipt.
    let pub_input_path = tmp.path().join("collect_pub.json");
    let unsigned_out_path = tmp.path().join("collection_unsigned.json");
    let pub_payload = serde_json::json!({
        "verifier_principal": "fquarry-verifier",
        "verifier_public_key_hex": trusted_vk_hex,
        "allowed_runner_hosts": ["ts1"],
        "build_cut_digest": cut,
        "slots": [&s1],
        "receipts": [&r1],
    });
    fs::write(&pub_input_path, serde_json::to_vec(&pub_payload).unwrap()).unwrap();
    let ok_collect = Command::new(&verify_bin)
        .args([
            "collect",
            "--milestone",
            "M0",
            "--input",
            pub_input_path.to_str().unwrap(),
            "--out",
            unsigned_out_path.to_str().unwrap(),
        ])
        .output()
        .expect("run fquarry-verify collect");
    assert_eq!(
        ok_collect.status.code(),
        Some(0),
        "collect failed: stdout={} stderr={}",
        String::from_utf8_lossy(&ok_collect.stdout),
        String::from_utf8_lossy(&ok_collect.stderr)
    );
    let unsigned_receipt: CollectionReceipt =
        serde_json::from_slice(&fs::read(&unsigned_out_path).unwrap()).unwrap();
    assert!(!unsigned_receipt.is_signed());

    let run_assemble_with = |receipt_val: serde_json::Value, name: &str| -> std::process::Output {
        let path = tmp.path().join(name);
        let payload = serde_json::json!({
            "verifier_public_key_hex": trusted_vk_hex,
            "scope_gate_receipt_cut": cut,
            "scope_allowlist_digest": scope_digest,
            "required_exit_stages": [s1.registered_stage],
            "delivered_capabilities": {
                "milestone": "M0",
                "admitted_capabilities": [],
                "withheld_or_pending_capabilities": []
            },
            "collection_receipt": receipt_val,
        });
        fs::write(&path, serde_json::to_vec(&payload).unwrap()).unwrap();
        Command::new(&verify_bin)
            .args([
                "assemble",
                "--milestone",
                "M0",
                "--input",
                path.to_str().unwrap(),
            ])
            .output()
            .expect("run fquarry-verify assemble")
    };

    // 3. Unsigned receipt refused by `fquarry-verify assemble` (exit 8).
    let asm_unsigned = run_assemble_with(
        serde_json::from_slice(&fs::read(&unsigned_out_path).unwrap()).unwrap(),
        "assemble_unsigned.json",
    );
    assert_eq!(asm_unsigned.status.code(), Some(8));

    // 4. Sign via out-of-process `xtask sign-collection-receipt` when available (mandatory if BD068_01_XTASK_BIN is set).
    let xtask_bin = match std::env::var("BD068_01_XTASK_BIN") {
        Ok(p) => {
            let pb = PathBuf::from(p);
            assert!(
                pb.is_file(),
                "BD068_01_XTASK_BIN={} does not exist",
                pb.display()
            );
            Some(pb)
        }
        Err(_) => {
            let sibling = verify_bin.parent().unwrap().join("xtask");
            sibling.is_file().then_some(sibling)
        }
    };

    if let Some(xtask) = xtask_bin {
        let trusted_key_file = tmp.path().join("trusted.key");
        let wrong_key_file = tmp.path().join("wrong.key");
        fs::write(
            &trusted_key_file,
            format!("{}\n", hex_encode(&trusted_sk.to_bytes())),
        )
        .unwrap();
        fs::write(
            &wrong_key_file,
            format!("{}\n", hex_encode(&wrong_sk.to_bytes())),
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&trusted_key_file, fs::Permissions::from_mode(0o600)).unwrap();
            fs::set_permissions(&wrong_key_file, fs::Permissions::from_mode(0o600)).unwrap();
        }

        // 4a. Custody check: 0644 key refused with exit 7.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&trusted_key_file, fs::Permissions::from_mode(0o644)).unwrap();
            let bad_perm = Command::new(&xtask)
                .args([
                    "sign-collection-receipt",
                    "--key",
                    trusted_key_file.to_str().unwrap(),
                    "--input",
                    unsigned_out_path.to_str().unwrap(),
                ])
                .output()
                .expect("run xtask bad perm");
            assert_eq!(
                bad_perm.status.code(),
                Some(7),
                "xtask={} stdout={} stderr={}",
                xtask.display(),
                String::from_utf8_lossy(&bad_perm.stdout),
                String::from_utf8_lossy(&bad_perm.stderr)
            );
            fs::set_permissions(&trusted_key_file, fs::Permissions::from_mode(0o600)).unwrap();
        }

        // 4b. Wrong key signs -> `fquarry-verify assemble` refuses (exit 8)!
        let wrong_signed_path = tmp.path().join("signed_wrong.json");
        let sign_wrong = Command::new(&xtask)
            .args([
                "sign-collection-receipt",
                "--key",
                wrong_key_file.to_str().unwrap(),
                "--input",
                unsigned_out_path.to_str().unwrap(),
                "--out",
                wrong_signed_path.to_str().unwrap(),
            ])
            .output()
            .expect("run xtask wrong key");
        assert_eq!(sign_wrong.status.code(), Some(0));
        let asm_wrong = run_assemble_with(
            serde_json::from_slice(&fs::read(&wrong_signed_path).unwrap()).unwrap(),
            "assemble_wrong_xtask.json",
        );
        assert_eq!(asm_wrong.status.code(), Some(8));

        // 4c. Trusted key signs -> `fquarry-verify assemble` accepts (exit 0)!
        let trusted_signed_path = tmp.path().join("signed_trusted.json");
        let sign_ok = Command::new(&xtask)
            .args([
                "sign-collection-receipt",
                "--key",
                trusted_key_file.to_str().unwrap(),
                "--input",
                unsigned_out_path.to_str().unwrap(),
                "--out",
                trusted_signed_path.to_str().unwrap(),
            ])
            .output()
            .expect("run xtask trusted key");
        assert_eq!(
            sign_ok.status.code(),
            Some(0),
            "xtask sign failed: {}",
            String::from_utf8_lossy(&sign_ok.stdout)
        );
        let asm_ok = run_assemble_with(
            serde_json::from_slice(&fs::read(&trusted_signed_path).unwrap()).unwrap(),
            "assemble_ok_xtask.json",
        );
        assert_eq!(
            asm_ok.status.code(),
            Some(0),
            "assemble failed on xtask-signed receipt: {}",
            String::from_utf8_lossy(&asm_ok.stdout)
        );
    } else {
        // Fallback when running isolated without built `xtask`: still verify wrong-key vs right-key on CLI!
        let mut wrong_signed = unsigned_receipt.clone();
        sign_collection_receipt(&mut wrong_signed, &wrong_sk);
        let asm_wrong = run_assemble_with(
            serde_json::to_value(&wrong_signed).unwrap(),
            "assemble_wrong_local.json",
        );
        assert_eq!(asm_wrong.status.code(), Some(8));

        let mut right_signed = unsigned_receipt;
        sign_collection_receipt(&mut right_signed, &trusted_sk);
        let asm_ok = run_assemble_with(
            serde_json::to_value(&right_signed).unwrap(),
            "assemble_ok_local.json",
        );
        assert_eq!(asm_ok.status.code(), Some(0));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    // Property (a) & (b): any permutation of 3..=24 receipts gives identical collection receipt bytes;
    // removing, duplicating, or re-cutting any single receipt yields exit 8 naming that stage!
    #[test]
    fn prop_collection_permutation_invariant_and_single_mutation_fails(
        n in 3usize..=20,
        rot in 0usize..20,
        mut_kind in 0u8..3,
        mut_idx in 0usize..20,
    ) {
        let sk = SigningKey::from_bytes(&[21u8; 32]);
        let trust = make_trust(&sk);
        let cut = d("prop-cut");
        let mut slots = Vec::with_capacity(n);
        let mut receipts = Vec::with_capacity(n);
        for i in 0..n {
            let s = make_slot(&format!("ps:{i}"), &format!("GATE-P-{i:02}"), "M0", StageTreatment::Exit, FallbackRule::DateMoves);
            let r = make_signed_receipt(&s, &format!("pr-{i}"), None, &cut, &sk);
            slots.push(s);
            receipts.push(r);
        }
        let roster = FrozenMilestoneRoster::freeze(MilestoneId::M0, &slots).unwrap();
        let boot = BTreeMap::new();

        let base = collect_milestone(&trust, &roster, &cut, &receipts, &boot).unwrap();
        let mut permuted = receipts.clone();
        permuted.rotate_left(rot % n);
        permuted.reverse();
        let perm = collect_milestone(&trust, &roster, &cut, &permuted, &boot).unwrap();
        prop_assert_eq!(base.canonical_jcs_bytes().unwrap(), perm.canonical_jcs_bytes().unwrap());

        // Single mutation (0 = remove, 1 = duplicate, 2 = re-cut) -> exit 8 naming that stage!
        let idx = mut_idx % n;
        let target_stage = receipts[idx].registered_stage.as_str().to_owned();
        let mut mutated = receipts;
        match mut_kind {
            0 => {
                mutated.remove(idx);
            }
            1 => {
                let dup = mutated[idx].clone();
                mutated.push(dup);
            }
            _ => {
                mutated[idx].build_cut_digest = d("other-prop-cut");
                sign_stage_receipt(&mut mutated[idx], &sk);
            }
        }
        let err = collect_milestone(&trust, &roster, &cut, &mutated, &boot).unwrap_err();
        prop_assert_eq!(err.exit_code, 8);
        prop_assert!(
            err.first_failure_stage == target_stage
                || err.stages_to_reproduce.iter().any(|s| s == &target_stage)
        );
    }

    // BD-067 property: synthetic tree verdict is invariant under member/control permutations and
    // flips to exit 8 on any added package, removed required package, or added .github/workflows path!
    #[test]
    fn prop_bd067_tree_verdict_permutation_invariant_and_mutation_sensitive(
        n in 2usize..=10,
        rot in 0usize..10,
        mut_kind in 0u8..3,
    ) {
        let req: Vec<String> = (0..n).map(|i| format!("fquarry-crate-{i}")).collect();
        let mut pres_perm = req.clone();
        pres_perm.rotate_left(rot % n);
        pres_perm.reverse();
        let ctrls = vec!["C1".into(), "C2".into(), "C3".into()];
        let mut ctrls_perm = ctrls.clone();
        ctrls_perm.reverse();

        let v1 = evaluate_synthetic_tree_scope(&SyntheticTreeManifest {
            required_packages: req.clone(),
            present_packages: req.clone(),
            workflow_paths: vec![],
            control_ids: ctrls.clone(),
        });
        let v2 = evaluate_synthetic_tree_scope(&SyntheticTreeManifest {
            required_packages: req.clone(),
            present_packages: pres_perm,
            workflow_paths: vec![],
            control_ids: ctrls_perm,
        });
        prop_assert_eq!(v1.exit_code, 0);
        prop_assert_eq!(v1, v2);

        let mut mut_manifest = SyntheticTreeManifest {
            required_packages: req.clone(),
            present_packages: req,
            workflow_paths: vec![],
            control_ids: ctrls,
        };
        match mut_kind {
            0 => mut_manifest.present_packages.push("fquarry-rogue".into()),
            1 => {
                mut_manifest.present_packages.pop();
            }
            _ => mut_manifest.workflow_paths.push(".github/workflows/ci.yml".into()),
        }
        let v_mut = evaluate_synthetic_tree_scope(&mut_manifest);
        prop_assert_eq!(v_mut.exit_code, 8);
        prop_assert_eq!(v_mut.refusal_code.as_deref(), Some("FQUARRY-REF-534"));
    }
}
