//! Unit tests, property tests, negative controls, live OS supervision tests,
//! and the 1,000-seed `LabRuntime` determinism protocol for BD-010 & BD-011 (INT-AS-001).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fquarry_core::ids::OccurrenceId;
use fquarry_core::kernelctl::ComputeBudget;
use fquarry_runtime::intake::{
    ExecutionControl, IntakeRequest, decode_request, execute, provision_synthetic, recover,
    request_example, scenario_example, status,
};
use fquarry_runtime::lab_harness::{
    AdverseSchedulePoint, LabFaultInjection, run_lab_intake_schedule,
    run_lab_intake_schedule_with_fault, run_registered_seed_determinism_protocol,
};
use fquarry_runtime::supervise::{
    ConfinementPosture, InterruptionClass, InterruptionDisposition, InterruptionTrigger,
    JournalPublicationState, ProcessWitness, SupervisionEvent, SupervisionOutcome,
    SupervisionReservationRegistry, WorkerBudget, WorkerRegion, WorkerSpec, classify_interruption,
    current_target_triple, execute_supervised_intake, observe_pid_reaped,
    observe_process_group_reaped, verify_supervision_witness,
};
#[cfg(unix)]
use fquarry_runtime::supervise::{SIGKILL_NUM, SIGTERM_NUM, probe_pgid_absent, send_pgid_signal};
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
    let err = WorkerRegion::new(bad_spec)
        .err()
        .expect("disallowed env key must fail");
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
    let outcome = region
        .run(&ExecutionControl::new(Duration::from_secs(2)))
        .unwrap();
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
    assert!(witness.pgid_gone);
    assert!(witness.reap_seq < witness.reservation_release_seq);
    assert_eq!(witness.signal_sent, None);
    assert_eq!(
        witness.confinement.argv_path_confinement,
        "supervisor_pre_spawn_enforced"
    );
    assert_eq!(
        witness.confinement.filesystem_syscall_sandbox,
        "advisory_no_kernel_fs_sandbox"
    );
    let parsed: Value = serde_json::from_slice(&stdout).unwrap();
    let keys: Vec<&str> = parsed["env_keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(keys.contains(&"FQUARRY_WORKER_TOKEN"));
    assert!(keys.contains(&"FQUARRY_PERMITTED_FILES"));
    assert!(
        !keys.contains(&"HOME"),
        "ambient HOME must be stripped by env_clear"
    );
    assert!(
        !keys.contains(&"SHLVL"),
        "wrapper shell must not leak SHLVL into worker env"
    );

    // 3. Permitted file read -> exit 0; forbidden file in argv -> refused BEFORE spawn (REF-301, exit 7)!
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

    let deny_err = WorkerRegion::new(WorkerSpec {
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
    .err()
    .expect("forbidden argv file must be refused by supervisor before spawn");
    assert_eq!(
        (deny_err.code(), deny_err.exit_code()),
        ("FQUARRY-REF-301", 7)
    );
}

#[cfg(unix)]
#[test]
fn confinement_blocks_non_cooperating_binary_working_dir_and_symlinks_before_spawn() {
    let dir = tempdir().unwrap();
    let allowed_dir = dir.path().join("allowed_dir");
    std::fs::create_dir(&allowed_dir).unwrap();
    let allowed = allowed_dir.join("allowed.txt");
    let forbidden = dir.path().join("secret.txt");
    std::fs::write(&allowed, b"permitted-payload").unwrap();
    std::fs::write(&forbidden, b"top-secret").unwrap();

    // 1. Non-cooperating `/bin/cat <forbidden>` is refused BEFORE spawn (REF-301, exit 7).
    let cat_forbidden = WorkerRegion::new(WorkerSpec {
        program: PathBuf::from("/bin/cat"),
        argv: vec![forbidden.to_string_lossy().into_owned()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-cat-forbidden").unwrap(),
    })
    .err()
    .expect("/bin/cat on forbidden file must be refused before spawn");
    assert_eq!(
        (cat_forbidden.code(), cat_forbidden.exit_code()),
        ("FQUARRY-REF-301", 7)
    );

    // 2. Non-cooperating `/bin/cat /etc/passwd` is refused BEFORE spawn.
    let cat_etc = WorkerRegion::new(WorkerSpec {
        program: PathBuf::from("/bin/cat"),
        argv: vec!["/etc/passwd".into()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-cat-etc").unwrap(),
    })
    .err()
    .expect("/bin/cat /etc/passwd must be refused before spawn");
    assert_eq!(
        (cat_etc.code(), cat_etc.exit_code()),
        ("FQUARRY-REF-301", 7)
    );

    // 3. Non-cooperating `/bin/cat <allowed>` succeeds when allowed IS in permitted_files.
    let cat_ok = WorkerRegion::new(WorkerSpec {
        program: PathBuf::from("/bin/cat"),
        argv: vec![allowed.to_string_lossy().into_owned()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-cat-ok").unwrap(),
    })
    .unwrap();
    match cat_ok.run(&ExecutionControl::default()).unwrap() {
        SupervisionOutcome::Completed {
            exit_code: 0,
            stdout,
            witness,
            ..
        } => {
            assert_eq!(stdout, b"permitted-payload");
            assert_eq!(
                witness.confinement.filesystem_syscall_sandbox,
                "advisory_no_kernel_fs_sandbox"
            );
            assert!(
                witness.confinement.os_rlimit_enforcement == "linux_prlimit_cpu_fsize"
                    || witness.confinement.os_rlimit_enforcement == "posix_ulimit_cpu_fsize"
            );
        }
        other => panic!("expected /bin/cat on permitted file to succeed, got {other:?}"),
    }

    // 4. Symlink inside permitted_dir pointing outside permitted_dir is refused BEFORE spawn!
    let escape_link = allowed_dir.join("escape_link");
    std::os::unix::fs::symlink(&forbidden, &escape_link).unwrap();
    let sym_err = WorkerRegion::new(WorkerSpec {
        program: PathBuf::from("/bin/cat"),
        argv: vec![escape_link.to_string_lossy().into_owned()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![allowed_dir.clone()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-symlink-escape").unwrap(),
    })
    .err()
    .expect("symlink pointing outside permitted_dir must be refused before spawn");
    assert_eq!(
        (sym_err.code(), sym_err.exit_code()),
        ("FQUARRY-REF-301", 7)
    );

    // 5. working_dir outside permitted_files is refused BEFORE spawn!
    let wd_err = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "ok".into()],
        env: BTreeMap::new(),
        working_dir: Some(dir.path().to_path_buf()),
        budget: WorkerBudget::for_intake(2_000, vec![allowed_dir], false).unwrap(),
        occurrence: OccurrenceId::new("occ-bad-wd").unwrap(),
    })
    .err()
    .expect("working_dir outside permitted_files must be refused before spawn");
    assert_eq!((wd_err.code(), wd_err.exit_code()), ("FQUARRY-REF-301", 7));
}

#[cfg(unix)]
#[test]
fn live_os_rlimits_enforce_compute_budget_cpu_and_fsize() {
    // 1. RLIMIT_FSIZE derived from ComputeBudget.pivots_or_iterations (16 * 512 = 8192 bytes)
    //    blocks a 64 KiB file write in the OS kernel!
    let dir = tempdir().unwrap();
    let out_file = dir.path().join("oversized.bin");
    let small_fsize_budget = WorkerBudget::from_verb_row(
        "intake",
        5_000,
        150,
        64 * 1024,
        16 * 1024,
        8,
        vec![],
        vec![dir.path().to_path_buf()],
        false,
        ComputeBudget::new(10_000, 16).unwrap(),
    )
    .unwrap();
    let fsize_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "write-file".into(),
            "--write-file".into(),
            out_file.to_string_lossy().into_owned(),
            "--bytes".into(),
            "65536".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: small_fsize_budget,
        occurrence: OccurrenceId::new("occ-rlimit-fsize").unwrap(),
    })
    .unwrap();
    match fsize_region.run(&ExecutionControl::default()).unwrap() {
        SupervisionOutcome::Interrupted {
            trigger, witness, ..
        } => {
            assert!(
                matches!(
                    trigger,
                    InterruptionTrigger::WorkerResourceLimitOrSignal
                        | InterruptionTrigger::WorkerNonZeroExit
                ),
                "expected OS RLIMIT_FSIZE failure, got {trigger:?}"
            );
            assert_eq!(witness.confinement.fsize_limit_bytes, Some(8_192));
            assert!(witness.reap_observed && witness.pgid_gone);
            let written_len = std::fs::metadata(&out_file).map(|m| m.len()).unwrap_or(0);
            assert!(
                written_len < 65_536,
                "kernel RLIMIT_FSIZE must cap file write below 65536 bytes, got {written_len}"
            );
        }
        other => panic!("expected RLIMIT_FSIZE interruption, got {other:?}"),
    }

    // 2. RLIMIT_CPU derived from ComputeBudget.checked_arithmetic_steps (10_000 -> 1s CPU)
    //    kills a CPU-burning binary LONG BEFORE a 10-second wall-clock deadline!
    let cpu_budget = WorkerBudget::from_verb_row(
        "intake",
        10_000,
        150,
        64 * 1024,
        16 * 1024,
        8,
        vec![],
        vec![],
        false,
        ComputeBudget::new(10_000, 1_000).unwrap(),
    )
    .unwrap();
    let cpu_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "cpu-burn".into()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: cpu_budget,
        occurrence: OccurrenceId::new("occ-rlimit-cpu").unwrap(),
    })
    .unwrap();
    let started = Instant::now();
    match cpu_region
        .run(&ExecutionControl::new(Duration::from_secs(10)))
        .unwrap()
    {
        SupervisionOutcome::Interrupted {
            trigger, witness, ..
        } => {
            let elapsed = started.elapsed();
            assert!(
                elapsed < Duration::from_secs(6),
                "RLIMIT_CPU must kill cpu-burn well before 10s wall timeout (elapsed {elapsed:?})"
            );
            assert_eq!(
                trigger,
                InterruptionTrigger::WorkerResourceLimitOrSignal,
                "expected kernel RLIMIT_CPU signal termination, got {trigger:?} (witness={witness:?})"
            );
            assert!(
                witness.wait_signal.is_some(),
                "expected OS signal (SIGXCPU/SIGKILL) in witness, got {witness:?}"
            );
            assert_eq!(witness.confinement.cpu_limit_seconds, Some(1));
            assert!(witness.reap_observed && witness.pgid_gone);
        }
        other => panic!("expected RLIMIT_CPU kill, got {other:?}"),
    }
}

/// Only a privileged process may raise a hard limit. A supervisor that has tighter ones than its verb's budget still
/// starts the worker, under its own. The test starts itself again under such limits, and there the worker is a
/// `prlimit` that prints the limits it got.
#[cfg(target_os = "linux")]
#[test]
fn a_worker_gets_the_tighter_hard_limits_of_its_supervisor() {
    const LIMITED: &str = "FQUARRY_TEST_LIMITED";
    if std::env::var_os(LIMITED).is_none() {
        let limited = std::process::Command::new("/usr/bin/prlimit")
            .args(["--cpu=7:7", "--fsize=6144:6144", "--"])
            .arg(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_worker_gets_the_tighter_hard_limits_of_its_supervisor",
            ])
            .env(LIMITED, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&limited.stdout);
        assert!(limited.status.success(), "{said}");
        assert!(said.contains("1 passed"), "{said}");
        return;
    }
    let wants_more = WorkerBudget::from_verb_row(
        "intake",
        10_000,
        150,
        64 * 1024,
        16 * 1024,
        8,
        vec![],
        vec![],
        false,
        ComputeBudget::new(10_000_000, 1_000).unwrap(),
    )
    .unwrap();
    let wanted = wants_more.derive_os_rlimits(10_000);
    assert_eq!(
        (wanted.cpu_seconds, wanted.max_file_size_bytes),
        (10, 512_000)
    );
    let region = WorkerRegion::new(WorkerSpec {
        program: PathBuf::from("/usr/bin/prlimit"),
        argv: ["--cpu", "--fsize", "--noheadings"]
            .map(String::from)
            .into(),
        env: BTreeMap::new(),
        working_dir: None,
        budget: wants_more,
        occurrence: OccurrenceId::new("occ-tighter-supervisor").unwrap(),
    })
    .unwrap();
    match region
        .run(&ExecutionControl::new(Duration::from_secs(10)))
        .unwrap()
    {
        SupervisionOutcome::Completed {
            stdout, witness, ..
        } => {
            let printed = String::from_utf8(stdout).unwrap();
            let limits: Vec<Vec<&str>> = printed
                .lines()
                .map(|line| line.split_whitespace().rev().take(3).collect())
                .collect();
            assert_eq!(limits, [["seconds", "7", "7"], ["bytes", "6144", "6144"]]);
            assert_eq!(witness.confinement.cpu_limit_seconds, Some(7));
            assert_eq!(witness.confinement.fsize_limit_bytes, Some(6_144));
        }
        other => panic!("the worker did not run: {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn live_cancel_and_sigterm_ignoring_grandchild_reap_whole_process_group() {
    // 1. Live `ExecutionControl::cancel()` from another thread terminates and reaps cleanly.
    //    The cancel waits for the child's pid file: a fixed delay raced the spawn on a loaded
    //    host and hit the pre-spawn refusal (REF-532) instead of the live path under test.
    let live_dir = tempdir().unwrap();
    let live_pid_file = live_dir.path().join("live_cancel.pid");
    let cancel_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "sleep".into(),
            "--sleep-ms".into(),
            "5000".into(),
            "--pid-file".into(),
            live_pid_file.to_string_lossy().into_owned(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(10_000, vec![live_dir.path().to_path_buf()], false)
            .unwrap(),
        occurrence: OccurrenceId::new("occ-live-cancel").unwrap(),
    })
    .unwrap();
    let control = ExecutionControl::new(Duration::from_secs(10));
    let cancel_handle = control.clone();
    let trigger_pid_file = live_pid_file.clone();
    let trigger_thread = std::thread::spawn(move || {
        let waited = Instant::now();
        while !trigger_pid_file.exists() && waited.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        cancel_handle.cancel();
    });
    let started = Instant::now();
    let cancel_out = cancel_region.run(&control).unwrap();
    trigger_thread.join().unwrap();
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(2),
        "live cancel must terminate promptly (elapsed {elapsed:?})"
    );
    match cancel_out {
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::SupervisorCancelled,
            witness,
            ..
        } => {
            assert!(witness.signal_sent.is_some());
            assert!(witness.reap_observed && witness.pgid_gone);
            assert!(witness.reap_seq < witness.reservation_release_seq);
            let (pid_gone, pgid_gone, _) = observe_process_group_reaped(witness.pid, witness.pgid);
            assert!(pid_gone && pgid_gone);
        }
        other => panic!("expected SupervisorCancelled, got {other:?}"),
    }

    // 2. Live SIGTERM-ignoring grandchild (leader times out): whole `-pgid` must be SIGKILL'd
    //    and reaped, pipes must NOT hang for 30s!
    let dir = tempdir().unwrap();
    let gc_pid_file_timeout = dir.path().join("gc_timeout.pid");
    let timeout_gc_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "spawn-grandchild".into(),
            "--pid-file".into(),
            gc_pid_file_timeout.to_string_lossy().into_owned(),
            "--sleep-ms".into(),
            "5000".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(350, vec![dir.path().to_path_buf()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-gc-timeout").unwrap(),
    })
    .unwrap();
    let started = Instant::now();
    let gc_timeout_out = timeout_gc_region
        .run(&ExecutionControl::new(Duration::from_secs(5)))
        .unwrap();
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(4),
        "grandchild timeout reap must NOT hang on 30s grandchild or open pipes (elapsed {elapsed:?})"
    );
    let gc_timeout_witness = gc_timeout_out.witness();
    assert!(gc_timeout_witness.reap_observed && gc_timeout_witness.pgid_gone);
    assert_eq!(gc_timeout_witness.signal_sent, Some(SIGKILL_NUM));
    let gc_pid: u32 = std::fs::read_to_string(&gc_pid_file_timeout)
        .expect("grandchild must have written its pid file")
        .trim()
        .parse()
        .expect("numeric grandchild pid");
    assert!(
        observe_pid_reaped(gc_pid).0,
        "SIGTERM-ignoring grandchild pid {gc_pid} must be dead after timeout reap"
    );
    assert!(
        probe_pgid_absent(gc_timeout_witness.pgid.unwrap()).0,
        "process group must be completely empty (ESRCH)"
    );

    // 3. Live SIGTERM-ignoring grandchild when LEADER EXITS 0 EARLY:
    //    supervisor must STILL SIGKILL `-pgid`, confirm grandchild dead, and finish draining
    //    pipes promptly without hanging 30s!
    let gc_pid_file_early = dir.path().join("gc_early.pid");
    let early_gc_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "spawn-grandchild".into(),
            "--pid-file".into(),
            gc_pid_file_early.to_string_lossy().into_owned(),
            "--exit-leader".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(5_000, vec![dir.path().to_path_buf()], false).unwrap(),
        occurrence: OccurrenceId::new("occ-gc-early-exit").unwrap(),
    })
    .unwrap();
    let started = Instant::now();
    let early_out = early_gc_region.run(&ExecutionControl::default()).unwrap();
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(3),
        "early-leader-exit grandchild reap must NOT hang on open pipes (elapsed {elapsed:?})"
    );
    match early_out {
        SupervisionOutcome::Completed {
            exit_code: 0,
            stdout,
            witness,
            ..
        } => {
            assert!(witness.reap_observed && witness.pgid_gone);
            assert_eq!(witness.signal_sent, Some(SIGKILL_NUM));
            let parsed: Value = serde_json::from_slice(&stdout).unwrap();
            assert_eq!(parsed["mode"], "spawn-grandchild");
            let gc_pid: u32 = std::fs::read_to_string(&gc_pid_file_early)
                .unwrap()
                .trim()
                .parse()
                .unwrap();
            assert!(
                observe_pid_reaped(gc_pid).0,
                "grandchild pid {gc_pid} surviving early leader exit must be SIGKILL'd"
            );
            assert!(probe_pgid_absent(witness.pgid.unwrap()).0);
        }
        other => panic!("expected Completed after reaping orphaned grandchild, got {other:?}"),
    }
}

#[test]
fn live_large_output_drains_without_deadlock_and_overflow_fails_closed() {
    // 1. 128 KiB stdout (> 64 KiB OS pipe buffer) drains concurrently during wait without deadlock!
    let large_budget = WorkerBudget::from_verb_row(
        "intake",
        5_000,
        150,
        192 * 1024,
        16 * 1024,
        8,
        vec![],
        vec![],
        false,
        ComputeBudget::new(10_000, 1_000).unwrap(),
    )
    .unwrap();
    let large_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "flood-stdout".into(),
            "--bytes".into(),
            "131072".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: large_budget,
        occurrence: OccurrenceId::new("occ-large-stdout").unwrap(),
    })
    .unwrap();
    match large_region.run(&ExecutionControl::default()).unwrap() {
        SupervisionOutcome::Completed {
            exit_code: 0,
            stdout,
            witness,
            ..
        } => {
            assert_eq!(
                stdout.len(),
                131_072,
                "128 KiB stdout must drain completely without pipe deadlock"
            );
            assert!(witness.reap_observed && witness.pgid_gone);
        }
        other => panic!("expected clean completion for 128 KiB stdout, got {other:?}"),
    }

    // 2. Planted negative: stdout exceeding max_stdout_bytes fails CLOSED (OutputBudgetExceeded),
    //    NEVER silently truncated and NEVER Completed!
    let tiny_budget = WorkerBudget::from_verb_row(
        "intake",
        5_000,
        150,
        1024,
        1024,
        8,
        vec![],
        vec![],
        false,
        ComputeBudget::new(10_000, 1_000).unwrap(),
    )
    .unwrap();
    let overflow_stdout_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "flood-stdout".into(),
            "--bytes".into(),
            "8192".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: tiny_budget.clone(),
        occurrence: OccurrenceId::new("occ-overflow-stdout").unwrap(),
    })
    .unwrap();
    match overflow_stdout_region
        .run(&ExecutionControl::default())
        .unwrap()
    {
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::OutputBudgetExceeded,
            witness,
            ..
        } => {
            assert!(witness.reap_observed && witness.pgid_gone);
            assert!(witness.reap_seq < witness.reservation_release_seq);
        }
        other => panic!("expected OutputBudgetExceeded on stdout overflow, got {other:?}"),
    }

    // 3. Planted negative: stderr exceeding max_stderr_bytes also fails CLOSED!
    let overflow_stderr_region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "flood-stderr".into(),
            "--bytes".into(),
            "8192".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        budget: tiny_budget.clone(),
        occurrence: OccurrenceId::new("occ-overflow-stderr").unwrap(),
    })
    .unwrap();
    match overflow_stderr_region
        .run(&ExecutionControl::default())
        .unwrap()
    {
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::OutputBudgetExceeded,
            witness,
            ..
        } => {
            assert!(witness.reap_observed && witness.pgid_gone);
        }
        other => panic!("expected OutputBudgetExceeded on stderr overflow, got {other:?}"),
    }

    // 4. Through execute_supervised_intake, output overflow refuses with FQUARRY-REF-532 (exit 5),
    //    0 committed frames!
    let dir = tempdir().unwrap();
    let root = dir.path().join("scenario");
    let request = provision(&root);
    let res = execute_supervised_intake(
        &root,
        &request,
        WorkerSpec {
            program: fixture_worker_bin(),
            argv: vec![
                "--mode".into(),
                "flood-stdout".into(),
                "--bytes".into(),
                "8192".into(),
            ],
            env: BTreeMap::new(),
            working_dir: None,
            budget: tiny_budget,
            occurrence: request.identity.occurrence.clone(),
        },
        ExecutionControl::default(),
        false,
    )
    .unwrap();
    assert!(res.output.is_none());
    assert_eq!(res.disposition.refusal_code, Some("FQUARRY-REF-532"));
    assert_eq!(res.disposition.exit_code, 5);
    assert_eq!(res.disposition.committed_frame_delta, 0);
}

#[test]
fn live_execution_control_timeout_caps_larger_worker_budget_deadline() {
    let region = WorkerRegion::new(WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec![
            "--mode".into(),
            "sleep".into(),
            "--sleep-ms".into(),
            "5000".into(),
        ],
        env: BTreeMap::new(),
        working_dir: None,
        // Budget timeout is 10s, but ExecutionControl caps it to 80ms!
        budget: WorkerBudget::for_intake(10_000, vec![], false).unwrap(),
        occurrence: OccurrenceId::new("occ-control-timeout").unwrap(),
    })
    .unwrap();

    let started = Instant::now();
    let outcome = region
        .run(&ExecutionControl::new(Duration::from_millis(80)))
        .unwrap();
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(2),
        "ExecutionControl.timeout(80ms) must preempt 10s WorkerBudget (elapsed {elapsed:?})"
    );
    match outcome {
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::HostDeadline,
            witness,
            ..
        } => {
            assert_eq!(
                witness.deadline_ms, 80,
                "witness must record effective min(budget, control) deadline"
            );
            assert!(witness.events.iter().any(|ev| matches!(
                ev,
                SupervisionEvent::InterruptionTriggered {
                    trigger: InterruptionTrigger::HostDeadline,
                    deadline_ms: 80,
                    ..
                }
            )));
            assert!(witness.reap_observed && witness.pgid_gone);
        }
        other => panic!("expected HostDeadline at 80ms, got {other:?}"),
    }
}

#[test]
fn live_scoped_reservation_held_while_child_alive_and_truthful_signal_sent() {
    let registry = SupervisionReservationRegistry::new();
    assert_eq!(registry.active_count(), 0);

    let region = WorkerRegion::with_reservations(
        WorkerSpec {
            program: fixture_worker_bin(),
            argv: vec![
                "--mode".into(),
                "sleep".into(),
                "--sleep-ms".into(),
                "250".into(),
            ],
            env: BTreeMap::new(),
            working_dir: None,
            budget: WorkerBudget::for_intake(2_000, vec![], false).unwrap(),
            occurrence: OccurrenceId::new("occ-res-live").unwrap(),
        },
        registry.clone(),
    )
    .unwrap();

    let observer_reg = registry.clone();
    let worker_handle = std::thread::spawn(move || region.run(&ExecutionControl::default()));

    // Observe the REAL scoped reservation actively held while the child sleeps!
    let mut observed_active_id: Option<String> = None;
    let poll_start = Instant::now();
    while poll_start.elapsed() < Duration::from_secs(2) {
        let active = observer_reg.active_ids();
        if let Some(id) = active.into_iter().next() {
            observed_active_id = Some(id);
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let active_id =
        observed_active_id.expect("must observe active scoped reservation while child is running");

    let outcome = worker_handle.join().unwrap().unwrap();
    let witness = outcome.witness();
    assert_eq!(witness.reservation_id, active_id);
    assert_eq!(registry.active_count(), 0);
    assert!(!registry.is_active(&active_id));
    assert!(registry.is_released(&active_id));
    // Clean exit-0 run sent ZERO signals, so SignalSent must NOT appear!
    assert_eq!(witness.signal_sent, None);
    assert!(
        !witness
            .events
            .iter()
            .any(|ev| matches!(ev, SupervisionEvent::SignalSent { .. }))
    );

    // Planted negative (truthful SignalSent): signaling an already-reaped pgid returns Ok(false) (ESRCH).
    #[cfg(unix)]
    if let Some(reaped_pgid) = witness.pgid {
        assert!(
            !send_pgid_signal(reaped_pgid, SIGTERM_NUM).unwrap(),
            "signaling reaped pgid must report Ok(false) on ESRCH, never fabricate delivery"
        );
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
    assert_eq!(
        res.disposition.classification,
        InterruptionClass::ProvenPreCommitAbort
    );
    assert_eq!(res.disposition.refusal_code, Some("FQUARRY-REF-532"));
    assert_eq!(res.disposition.exit_code, 5);
    assert_eq!(
        res.disposition.next_action.as_deref(),
        Some("fquarry doctor --json")
    );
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
    assert!(witness.reap_observed && witness.pgid_gone);
    assert!(witness.reap_seq < witness.reservation_release_seq);
    let (gone_now, pgid_gone_now, _) = observe_process_group_reaped(witness.pid, witness.pgid);
    assert!(
        gone_now && pgid_gone_now,
        "independent OS check must confirm child pid and pgid are reaped"
    );

    // Fresh preparation on the current cut IS admitted after proven pre-commit abort (§33.5).
    let fresh = execute(&root, &request).unwrap();
    assert!(fresh.committed);
    assert_eq!(fresh.data["at"], "100");
    assert_eq!(fresh.data["evidence_cut"], "synthetic-cut");
}

#[test]
#[cfg(unix)]
fn a_program_that_cannot_be_executed_is_a_failed_spawn_and_no_worker_exit() {
    let dir = tempdir().unwrap();
    let data = dir.path().join("record.json");
    std::fs::write(&data, "{}").unwrap();
    for program in [data, dir.path().to_path_buf()] {
        for optional in [true, false] {
            let error = WorkerRegion::new(WorkerSpec {
                program: program.clone(),
                argv: vec![],
                env: BTreeMap::new(),
                working_dir: None,
                budget: WorkerBudget::for_intake(2_000, vec![], optional).unwrap(),
                occurrence: OccurrenceId::new("not-a-program").unwrap(),
            })
            .unwrap()
            .run(&ExecutionControl::default())
            .unwrap_err();
            assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
        }
    }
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
    assert_eq!(
        opt_res.disposition.classification,
        InterruptionClass::OptionalWorkerUnavailable
    );
    assert_eq!(opt_res.disposition.refusal_code, Some("FQUARRY-REF-531"));
    assert_eq!(opt_res.disposition.exit_code, 4);
    assert_eq!(
        opt_res.disposition.next_action.as_deref(),
        Some("fquarry robot-docs tour")
    );

    // 2. Worker pre-publication I/O failure -> FQUARRY-REF-532 (exit 5), 0 frames committed.
    let io_spec = WorkerSpec {
        program: fixture_worker_bin(),
        argv: vec!["--mode".into(), "io-fail".into()],
        env: BTreeMap::new(),
        working_dir: None,
        budget: WorkerBudget::for_intake(2_000, vec![], false).unwrap(),
        occurrence: request.identity.occurrence.clone(),
    };
    let io_res =
        execute_supervised_intake(&root, &request, io_spec, ExecutionControl::default(), false)
            .unwrap();
    assert_eq!(
        io_res.disposition.classification,
        InterruptionClass::ProvenPreCommitAbort
    );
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
    assert_eq!(
        post_res.disposition.classification,
        InterruptionClass::PostCommitUnknown
    );
    assert_eq!(post_res.disposition.refusal_code, Some("FQUARRY-REF-310"));
    assert_eq!(post_res.disposition.exit_code, 9);
    assert_eq!(
        post_res.disposition.next_action.as_deref(),
        Some("fquarry action status --occurrence reserve-1")
    );
    assert_eq!(
        post_res
            .pending_occurrence
            .as_ref()
            .map(OccurrenceId::as_str),
        Some("reserve-1")
    );
    assert!(post_res.disposition.fresh_occurrence_held);
    assert!(!post_res.disposition.fresh_preparation_allowed);

    // Resolving on original occurrence yields exact 1 effect, 0 duplicates.
    let resolved = status(&root, &request.identity.occurrence).unwrap();
    assert!(resolved.committed);
    assert_eq!(resolved.data["balances"]["stock"]["reserved"], "60");

    // 4. Negative control: while Unknown (pending RECOVERY marker), a fresh occurrence for the
    //    same intent is HELD (exit 9, FQUARRY-REF-310), creates NO second effect, AND directs
    //    next_action to the ORIGINAL pending occurrence (`reserve-1`), NEVER `fresh-while-unknown`!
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
    assert_eq!(
        held_res.disposition.classification,
        InterruptionClass::PostCommitUnknown
    );
    assert_eq!(held_res.disposition.refusal_code, Some("FQUARRY-REF-310"));
    assert_eq!(held_res.disposition.exit_code, 9);
    assert_eq!(
        held_res
            .pending_occurrence
            .as_ref()
            .map(OccurrenceId::as_str),
        Some("reserve-1"),
        "pending_occurrence must identify the original pending occurrence from cell/RECOVERY"
    );
    assert_eq!(
        held_res.disposition.next_action.as_deref(),
        Some("fquarry action status --occurrence reserve-1"),
        "FQUARRY-REF-310 next_action must reference original pending occurrence, not fresh incoming id"
    );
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
        SupervisionEvent::ReservationAcquired {
            seq: 1,
            reservation_id: "res-1-intake-occ-1".into(),
        },
        SupervisionEvent::ChildSpawned {
            seq: 2,
            pid: 42424,
            pgid: Some(42424),
        },
        SupervisionEvent::WaitStatusCaptured {
            seq: 3,
            pid: 42424,
            exit_code: Some(0),
            signal: None,
        },
        SupervisionEvent::ReapObserved {
            seq: 4,
            pid: 42424,
            pgid: Some(42424),
            pid_gone: true,
            pgid_gone: true,
            observer_method: "test".into(),
        },
        SupervisionEvent::ReservationReleased {
            seq: 5,
            reservation_id: "res-1-intake-occ-1".into(),
        },
    ];
    let valid_witness = ProcessWitness {
        schema: ProcessWitness::SCHEMA.into(),
        target_triple: current_target_triple().into(),
        verb_id: "intake".into(),
        occurrence_id: "occ-1".into(),
        reservation_id: "res-1-intake-occ-1".into(),
        pid: 42424,
        pgid: Some(42424),
        deadline_ms: 100,
        signal_sent: None,
        wait_exit_code: Some(0),
        wait_signal: None,
        reap_observed: true,
        pgid_gone: true,
        reap_seq: 4,
        reservation_release_seq: 5,
        observer_method: "test".into(),
        confinement: ConfinementPosture::m0_enforced("test", None),
        events: valid_events,
    };
    assert!(verify_supervision_witness(&valid_witness, Some(42424), None, None).is_ok());

    // Control 1: planted supervisor releasing reservation BEFORE reap is detected (REF-530, exit 8).
    let mut bad_order = valid_witness.clone();
    bad_order.reap_seq = 5;
    bad_order.reservation_release_seq = 4;
    let err = verify_supervision_witness(&bad_order, Some(42424), None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    // Control 2: unconfirmed process-group reap (`pgid_gone = false`) is detected (REF-530, exit 8).
    let mut bad_pgid = valid_witness.clone();
    bad_pgid.pgid_gone = false;
    let err = verify_supervision_witness(&bad_pgid, Some(42424), None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    // Control 3: mismatched reservation_id between acquire and release is detected (REF-530, exit 8).
    let mut bad_res = valid_witness.clone();
    bad_res.events[4] = SupervisionEvent::ReservationReleased {
        seq: 5,
        reservation_id: "res-forged".into(),
    };
    let err = verify_supervision_witness(&bad_res, Some(42424), None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    // Control 4: planted classifier claiming ProvenPreCommitAbort after possible publication is caught!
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

    // Control 5: forged process witness (PID never spawned / mismatches expected pid) is detected!
    let err = verify_supervision_witness(&valid_witness, Some(99999), None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));

    let mut pid_zero = valid_witness;
    pid_zero.pid = 0;
    let err = verify_supervision_witness(&pid_zero, None, None, None).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-530", 8));
}

#[test]
fn lab_runtime_seeds_produce_distinct_interleavings_and_catch_planted_double_commit() {
    // 1. Different seeds genuinely drive DIFFERENT concurrent task interleavings in LabRuntime,
    //    while same-seed replay is bit-for-bit identical and never double-commits.
    let mut distinct_schedules = BTreeSet::new();
    for seed in 0..64u64 {
        let first = run_lab_intake_schedule(seed, AdverseSchedulePoint::NormalCommit, 250);
        let replay = run_lab_intake_schedule(seed, AdverseSchedulePoint::NormalCommit, 250);
        assert_eq!(
            first, replay,
            "same-seed LabRuntime replay must be identical"
        );
        assert!(first.quiescent && first.obligation_leak_oracle_passed);
        assert_eq!(first.committed_effects_after_resolution, 1);
        assert!(!first.interleaving_steps.is_empty());
        distinct_schedules.insert(first.interleaving_steps);
    }
    assert!(
        distinct_schedules.len() > 1,
        "different LabRuntime seeds must explore multiple distinct concurrent interleavings (got {})",
        distinct_schedules.len()
    );

    // 2. Planted negative: removing the single-writer fence across yield_now().await
    //    (`LabFaultInjection::PlantedDoubleCommit`) triggers a real double-commit on interleaving seeds!
    let mut saw_double_commit = false;
    for seed in 0..128u64 {
        let trace = run_lab_intake_schedule_with_fault(
            seed,
            AdverseSchedulePoint::NormalCommit,
            250,
            LabFaultInjection::PlantedDoubleCommit,
        );
        assert!(trace.quiescent && trace.obligation_leak_oracle_passed);
        if trace.committed_effects_after_resolution == 2 {
            saw_double_commit = true;
            break;
        }
    }
    assert!(
        saw_double_commit,
        "LabRuntime seed exploration must expose PlantedDoubleCommit (committed_effects == 2)"
    );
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
        assert!(!trace.interleaving_steps.is_empty());
        assert_eq!(trace.agg_time_ns, 100);
        assert_eq!(trace.evidence_cut, "synthetic-cut");
    }

    // 2. Run the full INT-AS-001 1,000-seed determinism protocol (1,000/1,000 replay pairs).
    let report = run_registered_seed_determinism_protocol(1_000);
    assert_eq!(report.seed_count, 1_000);
    assert_eq!(report.replay_pairs_passed, 1_000);
    assert!(report.deterministic_parity);
    assert_eq!(report.schedules_covered, AdverseSchedulePoint::ALL.len());
    let counted: Vec<_> = report.distinct_orders.iter().map(|p| p.point).collect();
    assert_eq!(counted, AdverseSchedulePoint::ALL);
    assert!(report.distinct_orders.iter().all(|p| p.distinct_orders > 1));
    assert_eq!(report.bound_scope, "over random seeds");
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
