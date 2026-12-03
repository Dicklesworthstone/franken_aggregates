//! Unit tests, property tests, negative controls, known-answer timeout/reap fixtures,
//! and the 1,000-seed `LabRuntime` determinism protocol for BD-010 & BD-011 (INT-AS-001).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use fquarry_core::ids::OccurrenceId;
use fquarry_runtime::intake::{
    ExecutionControl, IntakeRequest, decode_request, execute, provision_synthetic, recover,
    request_example, scenario_example, status,
};
use fquarry_runtime::lab_harness::{
    AdverseSchedulePoint, run_lab_intake_schedule, run_registered_seed_determinism_protocol,
};
use fquarry_runtime::supervise::{
    InterruptionClass, InterruptionDisposition, InterruptionTrigger, JournalPublicationState,
    ProcessWitness, SupervisionEvent, SupervisionOutcome, WorkerBudget, WorkerRegion, WorkerSpec,
    classify_interruption, current_target_triple, execute_supervised_intake, observe_pid_reaped,
    verify_supervision_witness,
};
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::tempdir;

fn fixture_worker_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_fquarry-test-worker"))
}

fn provision(root: &Path) -> IntakeRequest {
    let initialized =
        provision_synthetic(root, &serde_json::to_vec(&scenario_example()).unwrap()).unwrap();
    decode_request(&serde_json::to_vec(&request_example(&initialized.scenario_digest)).unwrap())
        .unwrap()
}

fn make_pending_recovery(root: &Path, old_head: &[u8], request: &IntakeRequest) {
    let cell = root.join("cell");
    let old: Value = serde_json::from_slice(old_head).unwrap();
    let candidate: Value =
        serde_json::from_slice(&std::fs::read(cell.join("HEAD")).unwrap()).unwrap();
    let fence: Value = serde_json::from_slice(&std::fs::read(cell.join("FENCE")).unwrap()).unwrap();
    let marker = json!({
        "schema": "fquarry.cell-recovery.v1",
        "old": old["tip"],
        "candidate": candidate["tip"],
        "occurrence": request.identity.occurrence,
        "epoch": fence["epoch"],
    });
    std::fs::write(
        cell.join("RECOVERY"),
        fquarry_wire::canonical::to_jcs_bytes(&marker, fquarry_runtime::intake::INPUT_BUDGET)
            .unwrap(),
    )
    .unwrap();
}

#[test]
fn worker_region_scopes_env_and_enforces_permitted_file_allowlist() {
    let dir = tempdir().unwrap();
    let allowed = dir.path().join("allowed.txt");
    let forbidden = dir.path().join("secret.txt");
    std::fs::write(&allowed, b"ok-content").unwrap();
    std::fs::write(&forbidden, b"do-not-read").unwrap();

    // 1. Disallowed environment variable key is refused before spawn (exit 7 / REF-301).
    let mut bad_env = BTreeMap::new();
    bad_env.insert("AWS_SECRET_ACCESS_KEY".to_owned(), "leak".to_owned());
    let bad_spec = WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "echo-env".into()],
        env: bad_env,
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-env-bad").unwrap(),
    };
    let err = WorkerRegion::new(bad_spec).err().expect("disallowed env key must fail");
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-301", 7));

    // 2. Allowed env key + cleared ambient environment: worker sees ONLY allowed + region vars.
    let mut ok_env = BTreeMap::new();
    ok_env.insert("FQUARRY_WORKER_TOKEN".to_owned(), "tok-1".to_owned());
    let env_spec = WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "echo-env".into()],
        env: ok_env,
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-env-ok").unwrap(),
    };
    let region = WorkerRegion::new(env_spec).unwrap();
    let outcome = region.run(&ExecutionControl::new(Duration::from_secs(2))).unwrap();
    let SupervisionOutcome::Completed {
        exit_code,
        stdout,
        witness,
        ..
    } = outcome
    else {
        panic!("expected clean completion");
    };
    assert_eq!(exit_code, 0);
    assert!(witness.reap_observed);
    assert!(witness.reap_seq < witness.reservation_release_seq);
    let parsed: Value = serde_json::from_slice(&stdout).unwrap();
    let keys: Vec<&str> = parsed["env_keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(keys.contains(&"FQUARRY_WORKER_TOKEN"));
    assert!(keys.contains(&"FQUARRY_PERMITTED_FILES"));
    assert!(!keys.contains(&"HOME"), "ambient HOME must be stripped by env_clear");

    // 3. Worker reads permitted file -> exit 0; attempts forbidden file -> refused (exit 77).
    let ok_file_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "ok".into(),
            "--read-file".into(),
            allowed.to_string_lossy().into_owned(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-file-ok").unwrap(),
    })
    .unwrap();
    assert!(matches!(
        ok_file_region.run(&ExecutionControl::default()).unwrap(),
        SupervisionOutcome::Completed { exit_code: 0, .. }
    ));

    let deny_file_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "ok".into(),
            "--read-file".into(),
            forbidden.to_string_lossy().into_owned(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed], false).unwrap(),
        occurrence: OccurrenceId::new("occ-file-deny").unwrap(),
    })
    .unwrap();
    match deny_file_region.run(&ExecutionControl::default()).unwrap() {
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::WorkerNonZeroExit,
            witness,
            ..
        } => {
            assert_eq!(witness.wait_exit_code, Some(77));
            assert!(witness.reap_observed);
            assert!(witness.reap_seq < witness.reservation_release_seq);
        }
        other => panic!("expected refused forbidden file read, got {other:?}"),
    }
}

#[test]
fn native_timeout_terminates_captures_exit_observes_reap_before_release_and_preserves_aggtime() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root);

    let spec = WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "sleep".into(),
            "--sleep-ms".into(),
            "5000".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(80, vec![], false).unwrap(),
        occurrence: request.identity.occurrence.clone(),
    };

    let res = execute_supervised_intake(
        &root,
        &request,
        spec,
        ExecutionControl::new(Duration::from_millis(80)),
        false,
    )
    .unwrap();

    // Proven pre-commit abort: FQUARRY-REF-532 (exit 5), zero committed frames, head unchanged.
    assert!(res.output.is_none());
    assert_eq!(res.disposition.classification, InterruptionClass::ProvenPreCommitAbort);
    assert_eq!(res.disposition.refusal_code, Some("FQUARRY-REF-532"));
    assert_eq!(res.disposition.exit_code, 5);
    assert_eq!(res.disposition.next_action.as_deref(), Some("fquarry doctor --json"));
    assert_eq!(res.disposition.committed_frame_delta, 0);
    assert!(res.disposition.fresh_preparation_allowed);
    assert_eq!(res.head_before, res.head_after);

    // INV-CORE-3: AggTime & evidence cut unchanged by host timeout!
    assert_eq!(res.agg_time_at_head, "100");
    assert_eq!(res.evidence_cut_at_head, "synthetic-cut");

    // G-RT-1: termination signal sent, exit captured, reap independently observed BEFORE release.
    let witness = res.witness.expect("must emit process witness");
    assert_eq!(witness.target_triple, current_target_triple());
    assert!(witness.pid > 0);
    assert!(witness.signal_sent.is_some());
    assert!(witness.reap_observed);
    assert!(witness.reap_seq < witness.reservation_release_seq);
    let (gone_now, _) = observe_pid_reaped(witness.pid);
    assert!(gone_now, "independent OS check must confirm child pid is reaped");

    // Fresh preparation on the current cut IS admitted after proven pre-commit abort (§33.5).
    let fresh = execute(&root, &request).unwrap();
    assert!(fresh.committed);
    assert_eq!(fresh.data["at"], "100");
    assert_eq!(fresh.data["evidence_cut"], "synthetic-cut");
}

#[test]
fn classifier_refusals_optional_531_io_532_post_pub_310_and_fresh_while_unknown_held() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root);

    // 1. Optional worker unavailable before dispatch -> FQUARRY-REF-531 (exit 4).
    let opt_spec = WorkerSpec {
        program: dir.path().join("missing-optional-worker"),
        argv: vec![],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(500, vec![], true).unwrap(),
        occurrence: request.identity.occurrence.clone(),
    };
    let opt_res = execute_supervised_intake(
        &root,
        &request,
        opt_spec,
        ExecutionControl::default(),
        false,
    )
    .unwrap();
    assert_eq!(opt_res.disposition.classification, InterruptionClass::OptionalWorkerUnavailable);
    assert_eq!(opt_res.disposition.refusal_code, Some("FQUARRY-REF-531"));
    assert_eq!(opt_res.disposition.exit_code, 4);
    assert_eq!(opt_res.disposition.next_action.as_deref(), Some("fquarry robot-docs tour"));

    // 2. Worker pre-publication I/O failure -> FQUARRY-REF-532 (exit 5), 0 frames committed.
    let io_spec = WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "io-fail".into()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![], false).unwrap(),
        occurrence: request.identity.occurrence.clone(),
    };
    let io_res = execute_supervised_intake(
        &root,
        &request,
        io_spec,
        ExecutionControl::default(),
        false,
    )
    .unwrap();
    assert_eq!(io_res.disposition.classification, InterruptionClass::ProvenPreCommitAbort);
    assert_eq!(io_res.disposition.refusal_code, Some("FQUARRY-REF-532"));
    assert_eq!(io_res.disposition.exit_code, 5);
    assert_eq!(io_res.head_before, io_res.head_after);

    // 3. Post-publication witness withheld -> Unknown preserved, FQUARRY-REF-310 (exit 9),
    //    ONLY next action `fquarry action status --occurrence <original id>`, resolves to 1 effect.
    let old_head = std::fs::read(root.join("cell/HEAD")).unwrap();
    let ok_spec = WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "ok".into()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![], false).unwrap(),
        occurrence: request.identity.occurrence.clone(),
    };
    let post_res = execute_supervised_intake(
        &root,
        &request,
        ok_spec.clone(),
        ExecutionControl::default(),
        true, // withhold post-publication witness!
    )
    .unwrap();
    assert_eq!(post_res.disposition.classification, InterruptionClass::PostCommitUnknown);
    assert_eq!(post_res.disposition.refusal_code, Some("FQUARRY-REF-310"));
    assert_eq!(post_res.disposition.exit_code, 9);
    assert_eq!(
        post_res.disposition.next_action.as_deref(),
        Some("fquarry action status --occurrence reserve-1")
    );
    assert!(post_res.disposition.fresh_occurrence_held);
    assert!(!post_res.disposition.fresh_preparation_allowed);

    // Resolving on original occurrence yields exact 1 effect, 0 duplicates.
    let resolved = status(&root, &request.identity.occurrence).unwrap();
    assert!(resolved.committed);
    assert_eq!(resolved.data["balances"]["stock"]["reserved"], "60");

    // 4. Negative control: while Unknown (pending RECOVERY marker), a fresh occurrence for the
    //    same intent is HELD (exit 9, FQUARRY-REF-310) and creates NO second effect.
    make_pending_recovery(&root, &old_head, &request);
    let mut fresh_val = serde_json::to_value(&request).unwrap();
    fresh_val["identity"]["occurrence"] = json!("fresh-while-unknown");
    let fresh_req = decode_request(&serde_json::to_vec(&fresh_val).unwrap()).unwrap();
    let held_res = execute_supervised_intake(
        &root,
        &fresh_req,
        ok_spec,
        ExecutionControl::default(),
        false,
    )
    .unwrap();
    assert_eq!(held_res.disposition.classification, InterruptionClass::PostCommitUnknown);
    assert_eq!(held_res.disposition.refusal_code, Some("FQUARRY-REF-310"));
    assert_eq!(held_res.disposition.exit_code, 9);
    assert!(held_res.disposition.fresh_occurrence_held);
    assert!(held_res.output.is_none());

    // Recover original occurrence -> still exactly 1 effect (stock reserved = 60, never 120).
    let rec = recover(&root, &request.identity.occurrence).unwrap();
    assert_eq!(rec.data["balances"]["stock"]["reserved"], "60");
    assert_eq!(rec.data["head"]["sequence"], "0");
}

#[test]
fn negative_controls_detect_release_before_reap_planted_classifier_and_forged_pid() {
    let valid_events = vec![
        SupervisionEvent::ReservationAcquired { seq: 1 },
        SupervisionEvent::ChildSpawned { seq: 2, pid: 42424 },
        SupervisionEvent::WaitStatusCaptured {
            seq: 3,
            pid: 42424,
            exit_code: Some(0),
            signal: None,
        },
        SupervisionEvent::ReapObserved {
            seq: 4,
            pid: 42424,
            pid_gone: true,
            observer_method: "test".into(),
        },
        SupervisionEvent::ReservationReleased { seq: 5 },
    ];
    let valid_witness = ProcessWitness {
        schema: ProcessWitness::SCHEMA.into(),
        target_triple: current_target_triple().into(),
        verb_id: "intake".into(),
        occurrence_id: "occ-1".into(),
        pid: 42424,
        deadline_ms: 100,
        signal_sent: None,
        wait_exit_code: Some(0),
        wait_signal: None,
        reap_observed: true,
        reap_seq: 4,
        reservation_release_seq: 5,
        observer_method: "test".into(),
        events: valid_events,
    };
    assert!(verify_supervision_witness(&valid_witness, Some(42424), None, None).is_ok());

    // Control 1: planted supervisor releasing reservation BEFORE reap is detected (REF-530, exit 8).
    let mut bad_order = valid_witness.clone();
    bad_order.reap_seq = 5;
    bad_order.reservation_release_seq = 4;
    let err = verify_supervision_witness(&bad_order, Some(42424), None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    // Control 2: planted classifier claiming ProvenPreCommitAbort after possible publication is caught!
    let post_pub = JournalPublicationState::AfterPossiblePublication {
        witness_present: false,
        committed: true,
    };
    let planted_abort = InterruptionDisposition {
        classification: InterruptionClass::ProvenPreCommitAbort,
        refusal_code: Some("FQUARRY-REF-532"),
        exit_code: 5,
        next_action: Some("fquarry doctor --json".into()),
        committed_frame_delta: 0,
        fresh_preparation_allowed: true,
        fresh_occurrence_held: false,
    };
    let err = verify_supervision_witness(
        &valid_witness,
        Some(42424),
        Some(&post_pub),
        Some(&planted_abort),
    )
    .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    // Control 3: forged process witness (PID never spawned / mismatches expected pid) is detected!
    let err = verify_supervision_witness(&valid_witness, Some(99999), None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    let mut pid_zero = valid_witness;
    pid_zero.pid = 0;
    let err = verify_supervision_witness(&pid_zero, None, None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));
}

#[test]
fn lab_runtime_1000_seed_determinism_protocol_and_all_adverse_schedules() {
    // 1. Verify all 9 registered adverse schedules individually with obligation-leak oracle.
    for (idx, &point) in AdverseSchedulePoint::ALL.iter().enumerate() {
        let trace = run_lab_intake_schedule(100 + idx as u64, point, 250);
        assert!(trace.quiescent, "schedule {point:?} must reach quiescence");
        assert!(
            trace.obligation_leak_oracle_passed,
            "schedule {point:?} leaked an asupersync obligation"
        );
        assert!(trace.worker_reap_seq < trace.reservation_release_seq);
        assert!(trace.root_last_verified);
        assert_eq!(trace.agg_time_ns, 100);
        assert_eq!(trace.evidence_cut, "synthetic-cut");
    }

    // 2. Run the full INT-AS-001 1,000-seed determinism protocol (1,000/1,000 replay pairs).
    let report = run_registered_seed_determinism_protocol(1_000);
    assert_eq!(report.seed_count, 1_000);
    assert_eq!(report.replay_pairs_passed, 1_000);
    assert!(report.deterministic_parity);
    assert_eq!(report.schedules_covered, AdverseSchedulePoint::ALL.len());
    // One-sided 95% zero-miss bound: 1 - 0.05^(1/1000) ~= 0.0029912...
    assert!((report.one_sided_95_zero_miss_bound - 0.0029912).abs() < 1e-5);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn prop_every_adverse_schedule_and_deadline_preserves_effects_reap_order_and_aggtime(
        seed in 0u64..10_000,
        sched_idx in 0usize..AdverseSchedulePoint::ALL.len(),
        deadline_ms in 0u64..=30_000,
    ) {
        let point = AdverseSchedulePoint::ALL[sched_idx];
        let baseline = run_lab_intake_schedule(seed, AdverseSchedulePoint::NormalCommit, 30_000);
        let trace = run_lab_intake_schedule(seed, point, deadline_ms);

        prop_assert!(trace.quiescent);
        prop_assert!(trace.obligation_leak_oracle_passed);
        prop_assert!(trace.worker_reap_seq > 0);
        prop_assert!(trace.worker_reap_seq < trace.reservation_release_seq);
        prop_assert!(trace.root_last_verified);
        prop_assert!(trace.committed_effects_after_resolution <= 1);
        // INV-CORE-3: AggTime & evidence cut identical with and without host timeout.
        prop_assert_eq!(trace.agg_time_ns, baseline.agg_time_ns);
        prop_assert_eq!(trace.evidence_cut, baseline.evidence_cut);

        if point.is_pre_publication_interruption() {
            prop_assert_eq!(trace.committed_effects_initial, 0);
            prop_assert_eq!(trace.committed_effects_after_resolution, 0);
            prop_assert_eq!(trace.refusal_code.as_deref(), Some("FQUARRY-REF-532"));
            prop_assert_eq!(trace.exit_code, 5);
        } else if point.is_post_publication_unknown() {
            prop_assert!(trace.unknown_preserved);
            prop_assert!(trace.fresh_occurrence_blocked_while_unknown);
            prop_assert_eq!(trace.refusal_code.as_deref(), Some("FQUARRY-REF-310"));
            prop_assert_eq!(trace.exit_code, 9);
        }
    }

    #[test]
    fn prop_classifier_never_turns_unwitnessed_unknown_into_clean_abort(
        witness_present in any::<bool>(),
        committed in any::<bool>(),
    ) {
        let occ = OccurrenceId::new("prop-occ").unwrap();
        let state = JournalPublicationState::AfterPossiblePublication {
            witness_present,
            committed,
        };
        let disp = classify_interruption(&state, &occ);
        if !witness_present {
            prop_assert_eq!(disp.classification, InterruptionClass::PostCommitUnknown);
            prop_assert_eq!(disp.refusal_code, Some("FQUARRY-REF-310"));
            prop_assert_eq!(disp.exit_code, 9);
            prop_assert!(disp.fresh_occurrence_held);
            prop_assert!(!disp.fresh_preparation_allowed);
        } else {
            prop_assert_eq!(disp.classification, InterruptionClass::PostCommitWitnessed);
            prop_assert!(disp.committed_frame_delta <= 1);
        }
    }
}
