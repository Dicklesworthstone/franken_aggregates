//! `BD-066` (`GATE-SUB-STABLE-01` & `GATE-STACK-USE-01`) unit tests, known-answer fixtures,
//! all 7 negative controls, and property tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use proptest::prelude::*;
use serde_json::{Value, json};
use xtask::canonical::{Digest, canonical_json_digest};
use xtask::scope::{
    CleanBuildManifest, EXIT_OK, EXIT_VERIFY_FAILURE, RunnerKind, RunnerReceipt, TargetTriple,
    ToolchainDigest,
};
use xtask::stack_admission::{
    ARCHIVE_DIGEST_CHECK_GATE, ConsumeRowEvidence, LiveStackAdmissionInput, M0_EFFECTIVE_PROFILE,
    RowAdmissionState, RuntimeWitness, SelectedToolchainPath, evaluate_live_stack_admission,
    reopened_rows_on_lock_change,
};
use xtask::stack_use::{
    CandidateBuildReceipt, CandidateBuildStatus, CommitId, EvidenceStatus,
    FALLBACK_NIGHTLY_CHANNEL, FullCommitOrVersion, REFUSAL_STACK_USE_FAILED, ReceiptRef, RowClass,
    StackLockFile, TargetGraph, parse_and_validate_stack_lock,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn load_real_m0_lock() -> StackLockFile {
    let raw = fs::read_to_string(repo_root().join("franken-stack.lock")).expect("read lock");
    parse_and_validate_stack_lock(&raw).expect("valid M0 franken-stack.lock")
}

fn sample_receipt_and_witness(
    target: &str,
    channel: &str,
    host: &str,
    status: CandidateBuildStatus,
) -> (CandidateBuildReceipt, RuntimeWitness) {
    let toolchain = ToolchainDigest {
        channel: channel.to_owned(),
        digest: Digest::of_domain_bytes("fquarry.tc", channel.as_bytes()),
    };
    let runner = RunnerReceipt {
        kind: RunnerKind::RchWorker,
        host: host.to_owned(),
        toolchain: toolchain.clone(),
        clean_input_manifest: None,
    };
    let lock_digest = Digest::of_domain_bytes("fquarry.lock", b"m0-main-lock");
    let graph_digest =
        Digest::of_domain_bytes("fquarry.graph", format!("{target}:{channel}").as_bytes());
    let mut feature_union = BTreeMap::new();
    feature_union.insert(
        "asupersync".to_owned(),
        vec![
            "native-runtime".to_owned(),
            "process".to_owned(),
            "runtime-core".to_owned(),
            "slim-runtime-profile".to_owned(),
        ],
    );
    let feature_union_digest = canonical_json_digest(&feature_union).expect("feature union digest");

    let target_graph = TargetGraph {
        target: TargetTriple(target.to_owned()),
        toolchain: toolchain.clone(),
        runner: runner.clone(),
        lock_digest,
        graph_digest,
        runtime_package_ids: vec![
            "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0".to_owned(),
        ],
        feature_union,
        feature_union_digest,
        exceptions: Vec::new(),
    };
    let build_manifest = CleanBuildManifest {
        source_tree: Digest::of_domain_bytes("fquarry.src", b"m0-tree"),
        generated_sources: Vec::new(),
        allowlisted_env: Vec::new(),
        build_scripts_and_proc_macros: Vec::new(),
        toolchain: toolchain.clone(),
        lock_checksums: lock_digest,
        feature_union: feature_union_digest,
        runner: runner.clone(),
    };
    let receipt = CandidateBuildReceipt {
        target: TargetTriple(target.to_owned()),
        profile: M0_EFFECTIVE_PROFILE.to_owned(),
        toolchain: toolchain.clone(),
        runner: runner.clone(),
        build_manifest,
        target_graph,
        status,
        admitted: false,
    };
    let mut witness = RuntimeWitness {
        graph: graph_digest,
        target: TargetTriple(target.to_owned()),
        toolchain,
        runner,
        command: "intake".to_owned(),
        occurrence: format!("occ:int-as-001:{target}"),
        effect: format!("eff:int-as-001:{target}"),
        observed: Digest::of_domain_bytes(
            "fquarry.trace",
            format!("trace:{target}:{channel}").as_bytes(),
        ),
        receipt_id: ReceiptRef(String::new()),
        runtime_package_ids: vec![
            "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0".to_owned(),
        ],
        lock_digest,
    };
    witness.receipt_id = witness.own_receipt_id().expect("receipt id");
    (receipt, witness)
}

fn full_passing_m0_input() -> LiveStackAdmissionInput {
    let lock = load_real_m0_lock();
    let (r_mac, w_mac) = sample_receipt_and_witness(
        "aarch64-apple-darwin",
        "stable",
        "mminiold",
        CandidateBuildStatus::Succeeded,
    );
    let (r_lin, w_lin) = sample_receipt_and_witness(
        "x86_64-unknown-linux-gnu",
        "stable",
        "ts1",
        CandidateBuildStatus::Succeeded,
    );
    let row_evidence = vec![
        ConsumeRowEvidence {
            crate_name: "asupersync".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:int-as-001:combined".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "franken-kernel".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:franken-kernel".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "franken-evidence".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:franken-evidence".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "franken-decision".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:franken-decision".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "fsqlite".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:fsqlite".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "blake3".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:blake3".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "toml".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:toml".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "sha2".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:sha2".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "ed25519-dalek".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:ed25519-dalek".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "zip".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:zip".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "roxmltree".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:roxmltree".into())),
            kill_sub_runtime_std_witness: None,
        },
        ConsumeRowEvidence {
            crate_name: "serde_json".into(),
            exact_release_checked: true,
            normal_route_checked: true,
            behavior_witness: Some(ReceiptRef("rcpt:consume:serde_json".into())),
            kill_sub_runtime_std_witness: None,
        },
    ];
    LiveStackAdmissionInput {
        lock,
        stable_receipts: vec![r_mac, r_lin],
        stable_witnesses: vec![w_mac, w_lin],
        nightly_fallback_receipts: Vec::new(),
        nightly_fallback_witnesses: Vec::new(),
        row_evidence,
        registered_runner_hosts: vec!["mminiold".into(), "ts1".into(), "ovh-a".into()],
    }
}

#[test]
fn positive_2of2_stable_and_all_m0_consume_rows_admitted() {
    let input = full_passing_m0_input();
    let report = evaluate_live_stack_admission(&input);

    assert_eq!(report.exit_code, EXIT_OK);
    assert_eq!(report.gate_sub_stable_01.exit_code, EXIT_OK);
    assert_eq!(
        report.gate_sub_stable_01.selected_path,
        SelectedToolchainPath::Stable2Of2
    );
    assert_eq!(report.gate_sub_stable_01.matched_targets.len(), 2);
    assert_eq!(report.gate_stack_use_01.exit_code, EXIT_OK);
    assert_eq!(
        report.gate_stack_use_01.archive_check_gate,
        ARCHIVE_DIGEST_CHECK_GATE
    );

    // Every M0 Consume row judged with plan_evidence_bundle = None and correct §35.7 classification.
    for d in &report.gate_stack_use_01.decisions {
        assert_eq!(d.plan_evidence_bundle, None);
        assert!(matches!(d.state, RowAdmissionState::Admitted { .. }));
        if d.crate_name == "asupersync" {
            assert_eq!(d.judged_class, RowClass::Required);
        }
        if matches!(
            d.crate_name.as_str(),
            "franken-kernel" | "franken-evidence" | "franken-decision" | "fsqlite"
        ) {
            assert_eq!(d.judged_class, RowClass::Optional);
        }
    }
}

#[test]
fn optional_row_missing_stays_candidate_narrow_while_required_blocks_and_nightly_fallback_works() {
    // 1. Optional row (`franken-evidence`) missing witness -> stays CandidateNarrowedScope, gate stays OK.
    let mut opt_input = full_passing_m0_input();
    opt_input
        .row_evidence
        .retain(|e| e.crate_name != "franken-evidence");
    let opt_rep = evaluate_live_stack_admission(&opt_input);
    assert_eq!(opt_rep.exit_code, EXIT_OK);
    assert!(opt_rep.gate_stack_use_01.narrow_scope_active);
    let fe_dec = opt_rep
        .gate_stack_use_01
        .decisions
        .iter()
        .find(|d| d.crate_name == "franken-evidence")
        .expect("franken-evidence decision");
    assert!(matches!(
        fe_dec.state,
        RowAdmissionState::CandidateNarrowedScope { .. }
    ));

    // 2. ADJ-P-2 nightly fallback: stable fails on linux, 2/2 nightly-2026-08-31 succeed with matching witnesses!
    let mut adj_p2 = full_passing_m0_input();
    adj_p2.stable_receipts[1].status = CandidateBuildStatus::Failed {
        reason: "stable rustc ICE on x86_64".into(),
    };
    let (n_mac, nw_mac) = sample_receipt_and_witness(
        "aarch64-apple-darwin",
        FALLBACK_NIGHTLY_CHANNEL,
        "mminiold",
        CandidateBuildStatus::Succeeded,
    );
    let (n_lin, nw_lin) = sample_receipt_and_witness(
        "x86_64-unknown-linux-gnu",
        FALLBACK_NIGHTLY_CHANNEL,
        "ts1",
        CandidateBuildStatus::Succeeded,
    );
    adj_p2.nightly_fallback_receipts = vec![n_mac, n_lin];
    adj_p2.nightly_fallback_witnesses = vec![nw_mac, nw_lin];

    let adj_rep = evaluate_live_stack_admission(&adj_p2);
    assert_eq!(adj_rep.exit_code, EXIT_OK);
    assert!(matches!(
        adj_rep.gate_sub_stable_01.selected_path,
        SelectedToolchainPath::NightlyFallbackAdjP2 {
            ref nightly_channel,
            ref retained_stable_failures,
        } if nightly_channel == FALLBACK_NIGHTLY_CHANNEL && !retained_stable_failures.is_empty()
    ));

    // 3. KILL-SUB-RUNTIME narrow fallback on `asupersync` with witnessed std supervisor.
    let mut kill_rt = full_passing_m0_input();
    kill_rt.stable_receipts[1].status = CandidateBuildStatus::Failed {
        reason: "runtime intake failed".into(),
    };
    if let Some(ev) = kill_rt
        .row_evidence
        .iter_mut()
        .find(|e| e.crate_name == "asupersync")
    {
        ev.kill_sub_runtime_std_witness = Some(ReceiptRef("rcpt:std-supervisor:m0".into()));
    }
    let kill_rep = evaluate_live_stack_admission(&kill_rt);
    assert_eq!(kill_rep.gate_sub_stable_01.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(kill_rep.gate_stack_use_01.exit_code, EXIT_OK);
    let asu_dec = kill_rep
        .gate_stack_use_01
        .decisions
        .iter()
        .find(|d| d.crate_name == "asupersync")
        .expect("asupersync decision");
    assert!(matches!(
        asu_dec.state,
        RowAdmissionState::CandidateNarrowedScope { .. }
    ));
}

#[test]
fn all_seven_bd066_negative_controls_fail_with_ref_530_exit_8() {
    // NC1: Witness from a different graph/lock digest.
    let mut nc1 = full_passing_m0_input();
    nc1.stable_witnesses[0].graph = Digest::of_domain_bytes("fquarry.graph", b"different-graph");
    let r1 = evaluate_live_stack_admission(&nc1);
    assert_eq!(r1.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r1.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    // NC2: Candidate build with NO INT-AS-001 witness.
    let mut nc2 = full_passing_m0_input();
    nc2.stable_witnesses.clear();
    let r2 = evaluate_live_stack_admission(&nc2);
    assert_eq!(r2.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r2.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    // NC3: Drifted feature union (`simd-intrinsics` enabled).
    let mut nc3 = full_passing_m0_input();
    nc3.stable_receipts[0]
        .target_graph
        .feature_union
        .get_mut("asupersync")
        .expect("asupersync")
        .push("simd-intrinsics".into());
    nc3.stable_receipts[0].target_graph.feature_union_digest =
        canonical_json_digest(&nc3.stable_receipts[0].target_graph.feature_union).expect("digest");
    let r3 = evaluate_live_stack_admission(&nc3);
    assert_eq!(r3.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r3.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    // NC4: Two runtime package IDs on one target (`INV-RT-1`).
    let mut nc4 = full_passing_m0_input();
    let second_id =
        "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.6.9".to_owned();
    nc4.stable_receipts[0]
        .target_graph
        .runtime_package_ids
        .push(second_id.clone());
    nc4.stable_witnesses[0].runtime_package_ids.push(second_id);
    let r4 = evaluate_live_stack_admission(&nc4);
    assert_eq!(r4.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r4.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    // NC5: Abbreviated or unreachable pin on a Consume row.
    let mut nc5 = full_passing_m0_input();
    nc5.lock.records[0].pin.commit_or_version = FullCommitOrVersion("d6364ac".into());
    let r5 = evaluate_live_stack_admission(&nc5);
    assert_eq!(r5.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r5.gate_stack_use_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert_eq!(
        r5.gate_stack_use_01.admitted_lock.records[0].admission_witness,
        None
    );

    // NC6: Nightly fallback offered without matching INT-AS-001 witness OR with wrong profile.
    let mut nc6 = full_passing_m0_input();
    nc6.stable_receipts[0].status = CandidateBuildStatus::Failed {
        reason: "stable failed".into(),
    };
    let (n_mac, _) = sample_receipt_and_witness(
        "aarch64-apple-darwin",
        FALLBACK_NIGHTLY_CHANNEL,
        "mminiold",
        CandidateBuildStatus::Succeeded,
    );
    let (mut n_lin, nw_lin) = sample_receipt_and_witness(
        "x86_64-unknown-linux-gnu",
        FALLBACK_NIGHTLY_CHANNEL,
        "ts1",
        CandidateBuildStatus::Succeeded,
    );
    n_lin.profile = "full-runtime (default-features=true)".into();
    nc6.nightly_fallback_receipts = vec![n_mac, n_lin];
    nc6.nightly_fallback_witnesses = vec![nw_lin]; // missing mac witness AND wrong linux profile
    let r6 = evaluate_live_stack_admission(&nc6);
    assert_eq!(r6.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r6.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    // NC7: Unregistered runner host (`G-SUB-1`).
    let mut nc7 = full_passing_m0_input();
    nc7.stable_receipts[0].runner.host = "unregistered-laptop".into();
    nc7.stable_witnesses[0].runner.host = "unregistered-laptop".into();
    let r7 = evaluate_live_stack_admission(&nc7);
    assert_eq!(r7.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        r7.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
}

proptest! {
    /// Property (a): Admission is monotone in evidence — omitting a stable build receipt,
    /// its matching INT-AS-001 witness, or pin reachability prevents `asupersync` from
    /// reaching `Admitted`.
    #[test]
    fn prop_admission_monotone_in_evidence(
        drop_mac_receipt in any::<bool>(),
        drop_lin_receipt in any::<bool>(),
        drop_mac_witness in any::<bool>(),
        drop_lin_witness in any::<bool>(),
        break_pin_reachability in any::<bool>(),
    ) {
        let mut inp = full_passing_m0_input();
        if drop_mac_receipt {
            inp.stable_receipts.retain(|r| r.target.0 != "aarch64-apple-darwin");
        }
        if drop_lin_receipt {
            inp.stable_receipts.retain(|r| r.target.0 != "x86_64-unknown-linux-gnu");
        }
        if drop_mac_witness {
            inp.stable_witnesses.retain(|w| w.target.0 != "aarch64-apple-darwin");
        }
        if drop_lin_witness {
            inp.stable_witnesses.retain(|w| w.target.0 != "x86_64-unknown-linux-gnu");
        }
        if break_pin_reachability {
            inp.lock.records[0].pin.evidence_status = EvidenceStatus::NotReproducedHere {
                why: "unreachable".into(),
            };
            inp.lock.records[0].pin.archive_bundle = None;
        }
        let any_missing = drop_mac_receipt
            || drop_lin_receipt
            || drop_mac_witness
            || drop_lin_witness
            || break_pin_reachability;
        let rep = evaluate_live_stack_admission(&inp);
        let asu = rep
            .gate_stack_use_01
            .decisions
            .iter()
            .find(|d| d.crate_name == "asupersync")
            .expect("asupersync row");
        let is_admitted = matches!(asu.state, RowAdmissionState::Admitted { .. });
        prop_assert_eq!(is_admitted, !any_missing);
    }

    /// Property (b): Any single-field change of source, pin, licence, use_scope, or target on
    /// one M0 lock row reopens EXACTLY that row and NO others (§35.4).
    #[test]
    fn prop_single_field_mutation_reopens_exact_row_only(
        row_seed in any::<usize>(),
        field_which in 0u8..5,
    ) {
        let base = load_real_m0_lock();
        let idx = row_seed % base.records.len();
        let mut mutated = base.clone();
        match field_which {
            0 => mutated.records[idx].source_digest = Digest::of_domain_bytes("mut.src", &[idx as u8]),
            1 => mutated.records[idx].licence_digest = Digest::of_domain_bytes("mut.lic", &[idx as u8]),
            2 => mutated.records[idx].use_scope.0.push_str(" [mutated]"),
            3 => mutated.records[idx].pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
                pin: CommitId("ffffffffffffffffffffffffffffffffffffffff".into()),
                archive: None,
            },
            _ => {
                let (rec, _) = sample_receipt_and_witness(
                    "x86_64-unknown-linux-gnu",
                    "stable",
                    "ts1",
                    CandidateBuildStatus::Succeeded,
                );
                mutated.records[idx].targets.push(rec.target_graph);
            }
        }
        let reopened = reopened_rows_on_lock_change(&base, &mutated);
        prop_assert_eq!(reopened, vec![idx]);
    }
}

/// The fields of a first intake's answer that a witness reads. `bd-010.sh` feeds it the real command's answer.
fn intake_answer() -> Value {
    json!({
        "schema": "fquarry.envelope.v1",
        "verb": "intake",
        "status": "CommittedSim",
        "effect": {"occurrence_id": "reserve-1", "domain_effect_key": "shipment-1"},
        "data": {
            "append_kind": "Original",
            "appended_frames": "1",
            "runtime": {"engine": "asupersync", "version": "0.7.0", "live_cx": true},
        },
    })
}

/// The log of one step in which the real `e2e-log run` observed `/bin/cat` print `answer`.
fn log_of(answer: &str, expect_exit: &str) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = |name: &str| {
        dir.path()
            .join(name)
            .to_str()
            .expect("UTF-8 path")
            .to_owned()
    };
    let (log, roster, output) = (
        path("steps.jsonl"),
        path("roster.json"),
        path("answer.json"),
    );
    let steps = json!({
        "roster_id": "int-as-001-test",
        "schema": "fquarry.step_roster.v1",
        "steps": [{"required_detail_fields": [], "step": "normal", "world": "Sim"}],
    });
    fs::write(&roster, steps.to_string()).expect("write roster");
    fs::write(&output, answer).expect("write answer");
    let common = [
        "--log",
        &log,
        "--roster",
        &roster,
        "--run-id",
        "int-as-001-test-1",
    ];
    for (command, rest) in [
        ("begin", vec![]),
        (
            "run",
            vec![
                "--step",
                "normal",
                "--world",
                "Sim",
                "--expect-exit",
                expect_exit,
                "--",
                "/bin/cat",
                &output,
            ],
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["e2e-log", command])
            .args(common)
            .args(rest)
            .output()
            .expect("spawn xtask");
        let met = command == "begin" || expect_exit == "0";
        assert_eq!(
            out.status.success(),
            met,
            "{command}: {}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
    fs::read_to_string(&log).expect("read log")
}

#[test]
fn a_committed_intake_gives_a_witness_that_no_changed_field_survives() {
    let mut input = full_passing_m0_input();
    let answer = intake_answer().to_string();
    let log = log_of(&answer, "0");
    for (receipt, slot) in input
        .stable_receipts
        .iter()
        .zip(&mut input.stable_witnesses)
    {
        let graph = &receipt.target_graph;
        let witness = RuntimeWitness::from_run(graph, answer.as_bytes(), &log).expect("witness");
        assert_eq!(
            (
                witness.command.as_str(),
                witness.occurrence.as_str(),
                witness.effect.as_str()
            ),
            ("intake", "reserve-1", "shipment-1")
        );
        assert_eq!(
            witness.observed,
            Digest::of_bytes(log.trim_end().as_bytes())
        );
        assert_eq!(witness.differences(graph), []);

        let other = Digest::of_bytes(b"another");
        let edits: [(&str, &dyn Fn(&mut RuntimeWitness)); 11] = [
            ("graph digest", &|w| w.graph = other),
            ("target", &|w| w.target.0.push('x')),
            ("lock digest", &|w| w.lock_digest = other),
            ("toolchain digest", &|w| w.toolchain.digest = other),
            ("runtime_package_ids", &|w| {
                w.runtime_package_ids.push("asupersync@0.6.9".into())
            }),
            ("receipt id", &|w| w.runner.host.push('x')),
            ("receipt id", &|w| w.command.push('x')),
            ("receipt id", &|w| w.occurrence.push('x')),
            ("receipt id", &|w| w.effect.push('x')),
            ("receipt id", &|w| w.observed = other),
            ("receipt id", &|w| w.receipt_id.0.push('x')),
        ];
        for (index, (named, edit)) in edits.into_iter().enumerate() {
            let mut changed = witness.clone();
            edit(&mut changed);
            let details: Vec<_> = changed
                .differences(graph)
                .into_iter()
                .map(|difference| difference.detail)
                .collect();
            assert!(
                details.iter().any(|d| d.contains(named)),
                "edit {index}: {details:?}"
            );
            // Whoever edits a field can recompute the id, but not make the graph agree.
            changed.receipt_id = changed.own_receipt_id().expect("receipt id");
            assert_eq!(
                changed.differences(graph).is_empty(),
                named == "receipt id",
                "edit {index}"
            );
        }
        *slot = witness;
    }
    assert_eq!(evaluate_live_stack_admission(&input).exit_code, EXIT_OK);

    input.stable_witnesses[1].effect.push('x');
    let refused = evaluate_live_stack_admission(&input);
    assert_eq!(refused.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        refused.gate_sub_stable_01.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
}

#[test]
fn no_witness_comes_from_an_answer_that_committed_nothing_or_was_not_observed() {
    let (receipt, _) = sample_receipt_and_witness(
        "x86_64-unknown-linux-gnu",
        "stable",
        "ts1",
        CandidateBuildStatus::Succeeded,
    );
    let mut graph = receipt.target_graph;
    let refusal = |graph: &TargetGraph, answer: &str, log: &str| {
        RuntimeWitness::from_run(graph, answer.as_bytes(), log).expect_err("no witness")
    };
    for (pointer, value, says) in [
        ("/schema", json!("fquarry.envelope.v2"), "`/schema`"),
        ("/verb", json!("action status"), "`/verb`"),
        ("/status", json!("Ok"), "`/status`"),
        ("/effect", Value::Null, "`/effect/occurrence_id`"),
        (
            "/data/append_kind",
            json!("ExactRetry"),
            "`/data/append_kind`",
        ),
        (
            "/data/appended_frames",
            json!("0"),
            "`/data/appended_frames`",
        ),
        ("/data/runtime/live_cx", json!(false), "live `Cx`"),
        ("/data/runtime/version", json!("0.6.9"), "asupersync@0.6.9"),
    ] {
        let mut answer = intake_answer();
        *answer.pointer_mut(pointer).expect("field") = value;
        let answer = answer.to_string();
        let why = refusal(&graph, &answer, &log_of(&answer, "0"));
        assert!(why.contains(says), "{pointer}: {why}");
    }

    let answer = intake_answer().to_string();
    let observed = log_of(&answer, "0");
    let missed = refusal(&graph, &answer, &log_of(&answer, "5"));
    assert!(missed.contains("ExpectationNotMet"), "{missed}");
    let foreign = refusal(&graph, &answer, &log_of("{}", "0"));
    assert!(foreign.contains("no step of the log"), "{foreign}");
    let asserted = observed.replace("xtask e2e-log run", "somebody");
    assert_ne!(asserted, observed);
    let asserted = refusal(&graph, &answer, &asserted);
    assert!(asserted.contains("AssertedNotObserved"), "{asserted}");

    graph
        .runtime_package_ids
        .push("registry+https://example.invalid#asupersync@0.6.9".into());
    let two = refusal(&graph, &answer, &observed);
    assert!(two.contains("the graph resolves"), "{two}");
}

#[test]
fn half_a_witness_request_is_a_usage_error() {
    for flags in [
        &["--witness-answer", "a"][..],
        &["--witness-log", "l"],
        &[
            "--witness-answer",
            "a",
            "--witness-log",
            "l",
            "--check-witness",
            "w",
        ],
        &["--check-witness"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("check-stack-use")
            .args(flags)
            .output()
            .expect("spawn xtask");
        assert_eq!(out.status.code(), Some(2), "{flags:?}");
    }
}

#[test]
fn pass1_audit_regressions_block_working_tree_with_archive_beta_channel_and_skipped_stable_fallback()
 {
    use xtask::stack_use::RepoRef;

    // 1. ObservedWorkingTree MUST be rejected even when archive_bundle is Some(...)!
    let mut wt_with_archive = full_passing_m0_input();
    let asu = wt_with_archive
        .lock
        .records
        .iter_mut()
        .find(|r| r.pin.locator.0.ends_with("#asupersync"))
        .expect("asupersync");
    asu.pin.archive_bundle = Some(Digest::of_domain_bytes("fake", b"archive"));
    asu.pin.evidence_status = EvidenceStatus::ObservedWorkingTree {
        repo: RepoRef("asupersync".into()),
        tree: Digest::of_domain_bytes("wt", b"dirty"),
    };
    let rep1 = evaluate_live_stack_admission(&wt_with_archive);
    assert_eq!(rep1.gate_stack_use_01.exit_code, EXIT_VERIFY_FAILURE);

    // 2. Non-stable `beta` channel on a stable receipt MUST be refused!
    let mut beta_inp = full_passing_m0_input();
    beta_inp.stable_receipts[0].toolchain.channel = "beta".into();
    let rep2 = evaluate_live_stack_admission(&beta_inp);
    assert_eq!(rep2.gate_sub_stable_01.exit_code, EXIT_VERIFY_FAILURE);

    // 3. ADJ-P-2 nightly fallback MUST NOT activate if stable receipts were simply omitted (not Failed)!
    let mut skip_stable = full_passing_m0_input();
    skip_stable.stable_receipts.clear();
    skip_stable.stable_witnesses.clear();
    let (n_mac, nw_mac) = sample_receipt_and_witness(
        "aarch64-apple-darwin",
        FALLBACK_NIGHTLY_CHANNEL,
        "mminiold",
        CandidateBuildStatus::Succeeded,
    );
    let (n_lin, nw_lin) = sample_receipt_and_witness(
        "x86_64-unknown-linux-gnu",
        FALLBACK_NIGHTLY_CHANNEL,
        "ts1",
        CandidateBuildStatus::Succeeded,
    );
    skip_stable.nightly_fallback_receipts = vec![n_mac, n_lin];
    skip_stable.nightly_fallback_witnesses = vec![nw_mac, nw_lin];
    let rep3 = evaluate_live_stack_admission(&skip_stable);
    assert_eq!(rep3.gate_sub_stable_01.exit_code, EXIT_VERIFY_FAILURE);
    assert!(matches!(
        rep3.gate_sub_stable_01.selected_path,
        SelectedToolchainPath::Unmet { .. }
    ));
}
