//! `BD-066` (`GATE-SUB-STABLE-01` & `GATE-STACK-USE-01`) unit tests, known-answer fixtures,
//! all 7 negative controls, and property tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use proptest::prelude::*;
use serde_json::{Value, json};
use xtask::canonical::{Digest, canonical_json_digest};
use xtask::scope::{
    CleanBuildManifest, ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, RunnerKind, RunnerReceipt,
    TargetTriple, ToolchainDigest,
};
use xtask::stack_admission::{
    ARCHIVE_DIGEST_CHECK_GATE, ConsumeRowEvidence, LiveStackAdmissionInput,
    LiveStackAdmissionReport, M0_EFFECTIVE_PROFILE, RowAdmissionState, RuntimeWitness,
    SelectedToolchainPath, crate_name_from_record, evaluate_live_stack_admission,
    reopened_rows_on_lock_change,
};
use xtask::stack_use::{
    CandidateBuildReceipt, CandidateBuildStatus, CommitId, EvidenceStatus,
    FALLBACK_NIGHTLY_CHANNEL, FullCommitOrVersion, Posture, REFUSAL_STACK_USE_FAILED, ReceiptRef,
    ResolvedGraphInput, ResolvedGraphNode, RowClass, StackLockFile, StackUseRecord, StackViolation,
    TargetGraph, extract_offline_workspace_graph, parse_and_validate_stack_lock,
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
    let lock_digest = live()[0].lock_digest;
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

/// The graphs of this tree, main closure first.
fn live() -> &'static [ResolvedGraphInput] {
    static LIVE: OnceLock<Vec<ResolvedGraphInput>> = OnceLock::new();
    LIVE.get_or_init(|| {
        [ClosureId::Main, ClosureId::Ingest]
            .into_iter()
            .map(|closure| {
                let target = TargetTriple("x86_64-unknown-linux-gnu".to_owned());
                extract_offline_workspace_graph(&repo_root(), closure, target).expect("live graph")
            })
            .collect()
    })
}

fn evaluate(input: &LiveStackAdmissionInput) -> LiveStackAdmissionReport {
    evaluate_live_stack_admission(input, live())
}

/// One step that the real `e2e-log run` observed to exit 0.
fn passing_log() -> &'static str {
    static LOG: OnceLock<String> = OnceLock::new();
    LOG.get_or_init(|| log_of("the crate's answer", "0"))
}

/// How a row cites the only step of `log`.
fn step_of(log: &str) -> ReceiptRef {
    ReceiptRef(format!(
        "step:{}",
        Digest::of_bytes(log.trim_end().as_bytes())
    ))
}

fn state_of<'a>(report: &'a LiveStackAdmissionReport, row_id: &str) -> &'a RowAdmissionState {
    let decisions = &report.gate_stack_use_01.decisions;
    let decision = decisions.iter().find(|d| d.row_id == row_id);
    &decision.expect("a decision for the row").state
}

fn row_id(record: &StackUseRecord) -> String {
    format!("{}:{}", record.consumer.0, crate_name_from_record(record))
}

/// The rows that a report admits, by their place in the lock.
fn admitted(report: &LiveStackAdmissionReport) -> Vec<usize> {
    let decisions = report.gate_stack_use_01.decisions.iter();
    decisions
        .filter(|d| matches!(d.state, RowAdmissionState::Admitted { .. }))
        .map(|d| d.row_index)
        .collect()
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
    // Every row cites a step, also the optional rows whose crate nobody depends on yet.
    let row_evidence = lock
        .records
        .iter()
        .filter(|r| r.posture == Posture::Consume && !r.pin.locator.0.ends_with("#asupersync"))
        .map(|r| ConsumeRowEvidence {
            row_id: row_id(r),
            behavior_witness: Some(step_of(passing_log())),
            kill_sub_runtime_std_witness: None,
        })
        .collect();
    LiveStackAdmissionInput {
        lock,
        stable_receipts: vec![r_mac, r_lin],
        stable_witnesses: vec![w_mac, w_lin],
        nightly_fallback_receipts: Vec::new(),
        nightly_fallback_witnesses: Vec::new(),
        row_evidence,
        step_logs: vec![passing_log().to_owned()],
        registered_runner_hosts: vec!["mminiold".into(), "ts1".into(), "ovh-a".into()],
    }
}

#[test]
fn positive_2of2_stable_and_all_m0_consume_rows_admitted() {
    let input = full_passing_m0_input();
    let report = evaluate(&input);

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

    // By hand: the ten Required rows of `main` and the three of `ingest`, next to asupersync. No crate of this tree
    // depends on the four Optional ones, so the step they cite admits none of them.
    let (mut admitted, mut narrowed) = (Vec::new(), Vec::new());
    for d in &report.gate_stack_use_01.decisions {
        assert_eq!(d.plan_evidence_bundle, None);
        let (class, rows) = match &d.state {
            RowAdmissionState::Admitted { command, .. } => {
                let runtime = d.crate_name == "asupersync";
                assert_eq!(command == "intake", runtime, "{}: {command}", d.row_id);
                (RowClass::Required, &mut admitted)
            }
            RowAdmissionState::CandidateNarrowedScope { reason, .. } => {
                assert!(reason.contains("does not depend on"), "{reason}");
                (RowClass::Optional, &mut narrowed)
            }
            RowAdmissionState::BlockedRequired { reason, .. } => panic!("{}: {reason}", d.row_id),
        };
        assert_eq!(d.judged_class, class, "{}", d.row_id);
        rows.push(d.row_id.as_str());
    }
    admitted.sort_unstable();
    narrowed.sort_unstable();
    assert_eq!(
        admitted,
        [
            "fquarry-core:toml",
            "fquarry-ingest:roxmltree",
            "fquarry-ingest:serde_json",
            "fquarry-ingest:zip",
            "fquarry-ledger:ed25519-dalek",
            "fquarry-runtime:asupersync",
            "fquarry-sealer:blake3",
            "fquarry-sealer:ed25519-dalek",
            "fquarry-verify:blake3",
            "fquarry-verify:ed25519-dalek",
            "fquarry-wire:blake3",
            "fquarry-wire:sha2",
            "xtask:ed25519-dalek",
            "xtask:sha2",
        ]
    );
    assert_eq!(
        narrowed,
        [
            "fquarry-core:franken-decision",
            "fquarry-core:franken-evidence",
            "fquarry-core:franken-kernel",
            "fquarry-ingest:fsqlite",
        ]
    );
}

#[test]
fn optional_row_missing_stays_candidate_narrow_while_required_blocks_and_nightly_fallback_works() {
    // 1. An optional row is admitted once its consumer depends on the crate and a step shows it at work. Without the
    //    step it stays a narrowed candidate, and the gate stays OK.
    let row = "fquarry-core:franken-evidence";
    let mut linked = live().to_vec();
    linked[0]
        .nodes
        .iter_mut()
        .find(|n| n.name == "fquarry-core")
        .expect("fquarry-core")
        .dependencies
        .push(
            "registry+https://github.com/rust-lang/crates.io-index#franken-evidence@0.7.0".into(),
        );
    let mut opt_input = full_passing_m0_input();
    let used = evaluate_live_stack_admission(&opt_input, &linked);
    assert_eq!(used.exit_code, EXIT_OK);
    assert!(matches!(
        state_of(&used, row),
        RowAdmissionState::Admitted { .. }
    ));
    opt_input.row_evidence.retain(|e| e.row_id != row);
    let opt_rep = evaluate_live_stack_admission(&opt_input, &linked);
    assert_eq!(opt_rep.exit_code, EXIT_OK);
    assert!(opt_rep.gate_stack_use_01.narrow_scope_active);
    assert!(matches!(
        state_of(&opt_rep, row),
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

    let adj_rep = evaluate(&adj_p2);
    assert_eq!(adj_rep.exit_code, EXIT_OK);
    assert!(matches!(
        adj_rep.gate_sub_stable_01.selected_path,
        SelectedToolchainPath::NightlyFallbackAdjP2 {
            ref nightly_channel,
            ref retained_stable_failures,
        } if nightly_channel == FALLBACK_NIGHTLY_CHANNEL && !retained_stable_failures.is_empty()
    ));

    // 3. KILL-SUB-RUNTIME: only a std supervisor that a step shows at work narrows `asupersync`.
    let row = "fquarry-runtime:asupersync";
    let mut kill_rt = full_passing_m0_input();
    kill_rt.stable_receipts[1].status = CandidateBuildStatus::Failed {
        reason: "runtime intake failed".into(),
    };
    for (std_witness, exit) in [
        (step_of(passing_log()), EXIT_OK),
        (
            ReceiptRef("rcpt:std-supervisor:m0".into()),
            EXIT_VERIFY_FAILURE,
        ),
    ] {
        let mut input = kill_rt.clone();
        input.row_evidence.push(ConsumeRowEvidence {
            row_id: row.into(),
            behavior_witness: None,
            kill_sub_runtime_std_witness: Some(std_witness),
        });
        let report = evaluate(&input);
        assert_eq!(report.gate_sub_stable_01.exit_code, EXIT_VERIFY_FAILURE);
        assert_eq!(report.gate_stack_use_01.exit_code, exit);
        assert_eq!(
            matches!(
                state_of(&report, row),
                RowAdmissionState::CandidateNarrowedScope { .. }
            ),
            exit == EXIT_OK
        );
    }
}

#[test]
fn nothing_the_caller_says_admits_a_row() {
    type Edit<'a> = &'a dyn Fn(&mut LiveStackAdmissionInput, &mut Vec<ResolvedGraphInput>);
    let refused = |row: &str, says: &str, edit: Edit<'_>| {
        let (mut input, mut graphs) = (full_passing_m0_input(), live().to_vec());
        edit(&mut input, &mut graphs);
        let report = evaluate_live_stack_admission(&input, &graphs);
        let gate = &report.gate_stack_use_01;
        assert_eq!(gate.exit_code, EXIT_VERIFY_FAILURE, "{says}");
        assert!(
            matches!(
                state_of(&report, row),
                RowAdmissionState::BlockedRequired { .. }
            ),
            "{says}"
        );
        assert!(
            gate.violations.iter().any(|v| v.detail.contains(says)),
            "{says}: {:?}",
            gate.violations
        );
    };
    let cite = |input: &mut LiveStackAdmissionInput, row: &str, step: ReceiptRef| {
        input.row_evidence.retain(|e| e.row_id != row);
        input.row_evidence.push(ConsumeRowEvidence {
            row_id: row.into(),
            behavior_witness: Some(step),
            kill_sub_runtime_std_witness: None,
        });
    };
    let (blake3, asupersync) = ("fquarry-wire:blake3", "fquarry-runtime:asupersync");

    // A name for evidence, a step that failed as it was expected to, and a record that somebody wrote by hand.
    refused(blake3, "is not a step", &|input, _| {
        cite(input, blake3, ReceiptRef("rcpt:consume:blake3".into()));
    });
    let failed = observed_log("5", &["/bin/sh", "-c", "exit 5"], true);
    refused(blake3, "is not a step", &|input, _| {
        input.step_logs.push(failed.clone());
        cite(input, blake3, step_of(&failed));
    });
    let asserted = passing_log().replace("xtask e2e-log run", "somebody");
    refused(blake3, "AssertedNotObserved", &|input, _| {
        input.step_logs.push(asserted.clone());
        cite(input, blake3, step_of(&asserted));
    });
    refused(blake3, "no step is cited", &|input, _| {
        input.row_evidence.retain(|e| e.row_id != blake3);
    });

    // A release that the tree does not resolve, a crate that its consumer dropped, and a closure without a graph.
    refused(blake3, "blake3@1.8.7", &|input, _| {
        let pinned = |r: &&mut StackUseRecord| {
            r.consumer.0 == "fquarry-wire" && r.pin.locator.0.ends_with("#blake3")
        };
        let row = input.lock.records.iter_mut().find(pinned).expect("row");
        row.pin.commit_or_version = FullCommitOrVersion("=1.8.7".into());
    });
    refused(blake3, "`fquarry-wire` does not depend on", &|_, graphs| {
        let wire = |n: &&mut ResolvedGraphNode| n.name == "fquarry-wire";
        let node = graphs[0].nodes.iter_mut().find(wire).expect("node");
        node.dependencies.retain(|d| !d.contains("#blake3@"));
    });
    refused("fquarry-ingest:zip", "no live graph", &|_, graphs| {
        graphs.truncate(1);
    });
    // Another package under the pinned name and version, in the row and in the tree.
    for row in [asupersync, blake3, "fquarry-ingest:zip"] {
        let other = Digest::of_bytes(b"another package");
        refused(row, "is not the checksum of", &|input, _| {
            let rows = &mut input.lock.records;
            let record = rows.iter_mut().find(|r| row_id(r) == row).expect("row");
            record.source_digest = other;
        });
        refused(row, "is not the checksum of", &|_, graphs| {
            let name = row.rsplit(':').next().expect("crate");
            let packages = graphs.iter_mut().flat_map(|graph| &mut graph.nodes);
            for package in packages.filter(|p| p.name == name) {
                package.checksum = None;
            }
        });
    }

    // The runtime: a step is no substitute for the witness, and a later Cargo.lock needs a new one.
    refused(asupersync, "matched no runtime witness", &|input, _| {
        input.stable_witnesses.clear();
        cite(input, asupersync, step_of(passing_log()));
    });
    for row in [asupersync, blake3] {
        refused(row, "the live Cargo.lock", &|_, graphs| {
            graphs[0].lock_digest = Digest::of_bytes(b"a later Cargo.lock");
        });
    }

    // Evidence for a row that does not exist, or twice for one row.
    for (row, says) in [
        ("fquarry-wire:blake2", "has no Consume row"),
        (blake3, "duplicate"),
    ] {
        let mut input = full_passing_m0_input();
        let mut again = input.row_evidence[0].clone();
        again.row_id = row.into();
        input.row_evidence.push(again);
        let gate = evaluate(&input).gate_stack_use_01;
        assert_eq!(gate.exit_code, EXIT_VERIFY_FAILURE, "{says}");
        assert!(gate.violations[0].detail.contains(says), "{gate:?}");
    }
}

#[test]
fn the_command_reads_the_graphs_of_the_tree_it_is_pointed_at() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("admission.json");
    let run = |input: &LiveStackAdmissionInput| {
        fs::write(&path, serde_json::to_string(input).expect("input")).expect("write input");
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["check-stack-use", "--runner-kind", "rch", "--root"])
            .arg(repo_root())
            .arg("--admit-input")
            .arg(&path)
            .output()
            .expect("spawn xtask");
        let report: LiveStackAdmissionReport =
            serde_json::from_slice(&out.stdout).expect("a report on stdout");
        (out.status.code(), report)
    };
    let mut input = full_passing_m0_input();
    assert_eq!(run(&input), (Some(0), evaluate(&input)));
    input.step_logs.clear();
    assert_eq!(run(&input), (Some(8), evaluate(&input)));
}

/// Each control plants one fault, and the gate names this fault and nothing else.
#[test]
fn each_negative_control_is_refused_for_its_own_fault() {
    type Edit<'a> = &'a dyn Fn(&mut LiveStackAdmissionInput);
    let refused = |says: &[&str], edit: Edit<'_>| {
        let mut input = full_passing_m0_input();
        edit(&mut input);
        // A changed witness gets its own receipt id again, or the id alone would give it away.
        let fallback = &mut input.nightly_fallback_witnesses;
        for witness in input.stable_witnesses.iter_mut().chain(fallback) {
            witness.receipt_id = witness.own_receipt_id().expect("receipt id");
        }
        let report = evaluate(&input);
        assert_eq!(report.exit_code, EXIT_VERIFY_FAILURE, "{says:?}");
        let (stable, rows) = (report.gate_sub_stable_01, report.gate_stack_use_01);
        let (code, found) = if stable.exit_code == EXIT_OK {
            (rows.refusal_code, rows.violations)
        } else {
            (stable.refusal_code, stable.violations)
        };
        assert_eq!(code.as_deref(), Some(REFUSAL_STACK_USE_FAILED), "{says:?}");
        let named = |(v, says): (&StackViolation, &&str)| v.detail.contains(says);
        assert!(
            found.len() == says.len() && found.iter().zip(says).all(named),
            "{says:?}: {found:?}"
        );
    };

    // A witness of another graph or lock, and none at all.
    refused(&["witness graph digest"], &|input| {
        input.stable_witnesses[0].graph = Digest::of_bytes(b"another graph");
    });
    refused(&["witness lock digest"], &|input| {
        input.stable_witnesses[0].lock_digest = Digest::of_bytes(b"another Cargo.lock");
    });
    let unseen = "without matching INT-AS-001 RuntimeWitness";
    refused(&[unseen, unseen], &|input| input.stable_witnesses.clear());

    // A drifted feature union, and a second runtime package on one target (INV-RT-1).
    for feature in ["simd-intrinsics", "default"] {
        let says = format!("asupersync feature `{feature}`");
        refused(&[says.as_str()], &|input| {
            let graph = &mut input.stable_receipts[0].target_graph;
            let features = graph.feature_union.get_mut("asupersync");
            features.expect("asupersync").push(feature.into());
            graph.feature_union_digest =
                canonical_json_digest(&graph.feature_union).expect("digest");
        });
    }
    refused(&["resolved 2 runtime package IDs"], &|input| {
        let second = "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.6.9";
        let graph = &mut input.stable_receipts[0].target_graph;
        graph.runtime_package_ids.push(second.into());
        let witness = &mut input.stable_witnesses[0];
        witness.runtime_package_ids.push(second.into());
    });

    // An abbreviated pin and an unreachable one (INV-SUB-4).
    refused(&["abbreviated or unpinned"], &|input| {
        let pin = &mut input.lock.records[0].pin;
        pin.commit_or_version = FullCommitOrVersion("d6364ac".into());
    });
    refused(&["resolves through neither"], &|input| {
        let pin = &mut input.lock.records[0].pin;
        pin.evidence_status = EvidenceStatus::NotReproducedHere {
            why: "unreachable".into(),
        };
        pin.archive_bundle = None;
    });

    // A runner that nobody registered (G-SUB-1).
    let laptop = ["candidate runner host", "witness runner host"];
    refused(&laptop, &|input| {
        input.stable_receipts[0].runner.host = "unregistered-laptop".into();
        input.stable_witnesses[0].runner.host = "unregistered-laptop".into();
    });

    // The nightly fallback after a failed stable build (ADJ-P-2): both targets, the one nightly, the same profile and
    // a witness for each. The stable failure stays on record.
    let fallback = |fault: &str, edit: Edit<'_>| {
        refused(&["build failed", fault], &|input| {
            input.stable_receipts[0].status = CandidateBuildStatus::Failed {
                reason: "stable failed".into(),
            };
            for (target, host) in [
                ("aarch64-apple-darwin", "mminiold"),
                ("x86_64-unknown-linux-gnu", "ts1"),
            ] {
                let built = CandidateBuildStatus::Succeeded;
                let (receipt, witness) =
                    sample_receipt_and_witness(target, FALLBACK_NIGHTLY_CHANNEL, host, built);
                input.nightly_fallback_receipts.push(receipt);
                input.nightly_fallback_witnesses.push(witness);
            }
            edit(input);
        });
    };
    fallback(unseen, &|input| {
        input.nightly_fallback_witnesses.remove(0);
    });
    fallback("candidate profile `full-runtime", &|input| {
        input.nightly_fallback_receipts[1].profile = "full-runtime (default-features=true)".into();
    });
    fallback("missing native build receipt", &|input| {
        input.nightly_fallback_receipts.remove(1);
    });
    fallback("fallback toolchain channel", &|input| {
        input.nightly_fallback_receipts[1].toolchain.channel = "nightly-2026-08-30".into();
    });
}

/// §35.4: one changed field of one row reopens this row and no other, for every row of the lock and every field that the
/// section names. The lock holds no measured graph yet, so each row gets one here.
#[test]
fn one_changed_field_reopens_exactly_its_row() {
    type Edit = fn(&mut StackUseRecord);
    fn other() -> Digest {
        Digest::of_bytes(b"another one")
    }
    let edits: [(&str, Edit); 9] = [
        ("source", |row| row.source_digest = other()),
        ("release", |row| row.pin.commit_or_version.0.push('9')),
        ("evidence", |row| {
            row.pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
                pin: CommitId("f".repeat(40)),
                archive: None,
            };
        }),
        ("licence", |row| row.licence_digest = other()),
        ("protocol", |row| row.use_scope.0.push_str(" [changed]")),
        ("graph", |row| row.targets[0].graph_digest = other()),
        ("feature", |row| {
            row.targets[0].feature_union_digest = other();
        }),
        ("build", |row| row.targets[0].toolchain.digest = other()),
        ("target", |row| {
            row.targets[0].target = TargetTriple("x86_64-unknown-linux-gnu".into());
        }),
    ];
    let mut base = load_real_m0_lock();
    let built = CandidateBuildStatus::Succeeded;
    let (receipt, _) =
        sample_receipt_and_witness("aarch64-apple-darwin", "stable", "mminiold", built);
    for row in &mut base.records {
        row.targets = vec![receipt.target_graph.clone()];
    }
    assert!(reopened_rows_on_lock_change(&base, &base).is_empty());
    for index in 0..base.records.len() {
        for (field, edit) in &edits {
            let mut changed = base.clone();
            edit(&mut changed.records[index]);
            let reopened = reopened_rows_on_lock_change(&base, &changed);
            assert_eq!(reopened, [index], "{field} of row {index}");
        }
    }
}

proptest! {
    /// Property (a): admission is monotone in evidence. Whatever part of it is missing, the rows that stay admitted are
    /// those whose own evidence is whole: a stable build with its witness on both targets for `asupersync`, the cited
    /// step for any other row, and a reachable pin for each.
    #[test]
    fn prop_admission_monotone_in_evidence(
        gone in any::<[bool; 4]>(),
        unseen in any::<u32>(),
        unreachable in any::<u32>(),
    ) {
        let mut inp = full_passing_m0_input();
        let whole = admitted(&evaluate(&inp));
        let targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu"];
        for (index, target) in targets.into_iter().enumerate() {
            if gone[index] {
                inp.stable_receipts.retain(|r| r.target.0 != target);
            }
            if gone[index + 2] {
                inp.stable_witnesses.retain(|w| w.target.0 != target);
            }
        }
        let mut expected = Vec::new();
        for (index, record) in inp.lock.records.iter_mut().enumerate() {
            let [unseen, unreachable] = [unseen, unreachable].map(|bits| (bits >> index) & 1 == 1);
            let row = row_id(record);
            if unseen {
                inp.row_evidence.retain(|e| e.row_id != row);
            }
            if unreachable {
                record.pin.evidence_status = EvidenceStatus::NotReproducedHere {
                    why: "unreachable".into(),
                };
                record.pin.archive_bundle = None;
            }
            let seen = if row == "fquarry-runtime:asupersync" { gone == [false; 4] } else { !unseen };
            if whole.contains(&index) && seen && !unreachable {
                expected.push(index);
            }
        }
        prop_assert_eq!(admitted(&evaluate(&inp)), expected);
    }

    /// Property (c): the live judgment itself. A row whose source, release, crate or closure no longer fits the tree
    /// loses its admission, and it is the only one.
    #[test]
    fn prop_only_the_row_that_no_longer_fits_the_tree_loses_admission(
        which in any::<prop::sample::Index>(),
        field in 0u8..4,
    ) {
        let mut inp = full_passing_m0_input();
        let mut rows = admitted(&evaluate(&inp));
        let index = rows.remove(which.index(rows.len()));
        let record = &mut inp.lock.records[index];
        match field {
            0 => record.source_digest = Digest::of_domain_bytes("mut.src", &[index as u8]),
            1 => record.pin.commit_or_version.0.push('9'),
            2 => record.pin.locator.0.push_str("-other"),
            // Not the other closure: `fquarry-wire` is in both graphs, with the same releases.
            _ => record.closure = ClosureId::Mcp,
        }
        prop_assert_eq!(admitted(&evaluate(&inp)), rows);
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
    let output = dir.path().join("answer.json");
    fs::write(&output, answer).expect("write answer");
    let output = output.to_str().expect("UTF-8 path");
    observed_log(expect_exit, &["/bin/cat", output], expect_exit == "0")
}

/// The log of the one step that runs `command`; `met` says whether it exits with `expect_exit`.
fn observed_log(expect_exit: &str, command: &[&str], met: bool) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = |name: &str| dir.path().join(name).display().to_string();
    let (log, roster) = (path("steps.jsonl"), path("roster.json"));
    let steps = json!({
        "roster_id": "int-as-001-test",
        "schema": "fquarry.step_roster.v1",
        "steps": [{"required_detail_fields": [], "step": "normal", "world": "Sim"}],
    });
    fs::write(&roster, steps.to_string()).expect("write roster");
    let lock =
        |closure: &str, file: &str| format!("{closure}={}", repo_root().join(file).display());
    let (main, ingest) = (
        lock("main", "Cargo.lock"),
        lock("ingest", "ingest/Cargo.lock"),
    );
    let mut step = vec!["--step", "normal", "--world", "Sim", "--input", &main];
    step.extend(["--input", &ingest, "--expect-exit", expect_exit, "--"]);
    for (action, rest, met) in [
        ("begin", vec![], true),
        ("run", [step.as_slice(), command].concat(), met),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["e2e-log", action, "--log", &log, "--roster", &roster])
            .args(["--run-id", "int-as-001-test-1"])
            .args(rest)
            .output()
            .expect("spawn xtask");
        assert_eq!(
            out.status.success(),
            met,
            "{action}: {}",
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
        let bytes = serde_json::to_vec(&witness).expect("encode");
        let decoded: RuntimeWitness = serde_json::from_slice(&bytes).expect("decode");
        assert_eq!(decoded, witness);

        let other = Digest::of_bytes(b"another");
        type Edit<'a> = &'a dyn Fn(&mut RuntimeWitness);
        let edits: [(&str, Edit); 11] = [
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
    assert_eq!(evaluate(&input).exit_code, EXIT_OK);

    input.stable_witnesses[1].effect.push('x');
    let refused = evaluate(&input);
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
    let rep1 = evaluate(&wt_with_archive);
    assert_eq!(rep1.gate_stack_use_01.exit_code, EXIT_VERIFY_FAILURE);

    // 2. Non-stable `beta` channel on a stable receipt MUST be refused!
    let mut beta_inp = full_passing_m0_input();
    beta_inp.stable_receipts[0].toolchain.channel = "beta".into();
    let rep2 = evaluate(&beta_inp);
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
    let rep3 = evaluate(&skip_stable);
    assert_eq!(rep3.gate_sub_stable_01.exit_code, EXIT_VERIFY_FAILURE);
    assert!(matches!(
        rep3.gate_sub_stable_01.selected_path,
        SelectedToolchainPath::Unmet { .. }
    ));
}
