#![forbid(unsafe_code)]
//! Audit negative controls and positive contrasts for BD-001.02 (`fq-9fw`, #42209):
//! 1. `allow_fallback_nightly`: `nightly-2026-08-31` is accepted only with the flag,
//!    any other nightly is refused, and the exact stable pin requires no flag.
//! 2. The 4 previously uncovered `StackViolationKind` variants (`WorkingTreePinDisallowed`,
//!    `MissingRuntimePackageId`, `MissingRequiredM0Row`, `GithubWorkflowsPathDetected`),
//!    each asserting `FQUARRY-REF-530` exit `8` with a positive contrast.
//! 3. `tests/e2e/bd-001.02.sh` planted negatives:
//!    - native stable failure + `nightly-2026-08-31` fallback success keeps the failed stable
//!      receipt recorded, never overwrites it, records the fallback receipt with `admitted=false`,
//!      and exits `8`;
//!    - unset `FQUARRY_RUNNER_KIND` / `--runner-kind` fails closed without fabricating `RchWorker`
//!      or `rch-bd-001-02`.
//! 4. BD-001.03: both stable closures name one exact release with rustfmt and clippy; a floating
//!    or incomplete pin refuses `FQUARRY-REF-530` exit `8`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use proptest::prelude::*;

use xtask::canonical::Digest;
use xtask::scope::{ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, TargetTriple};
use xtask::stack_use::{
    FALLBACK_NIGHTLY_CHANNEL, REFUSAL_STACK_USE_FAILED, REQUIRED_TOOLCHAIN_COMPONENTS,
    ResolvedGraphInput, ResolvedGraphNode, SUITE_LICENSE_BLAKE3, StackCheckOptions,
    StackCheckReport, StackViolationKind, build_candidate_receipt_with_options,
    check_exact_toolchain_pin, run_stack_use_check,
};

const PINNED_CHANNEL: &str = "1.100.0";

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("crates/xtask sits two levels below repo root")
        .to_path_buf()
}

fn isolated_tempdir_outside_repo() -> tempfile::TempDir {
    let root = repo_root();
    let canon_root = fs::canonicalize(&root).unwrap_or(root);
    let candidate_base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let base = match fs::canonicalize(&candidate_base) {
        Ok(canon) if !canon.starts_with(&canon_root) => canon,
        _ => {
            let sys_tmp = std::env::temp_dir();
            let canon_sys = fs::canonicalize(&sys_tmp).unwrap_or(sys_tmp);
            if !canon_sys.starts_with(&canon_root) {
                canon_sys
            } else {
                PathBuf::from("/tmp")
            }
        }
    };
    let dir = tempfile::tempdir_in(&base).expect("tempdir outside repo root");
    let canon_dir = fs::canonicalize(dir.path()).unwrap_or_else(|_| dir.path().to_path_buf());
    assert!(
        !canon_dir.starts_with(&canon_root),
        "isolated tempdir `{}` must not live under repo root `{}`",
        canon_dir.display(),
        canon_root.display()
    );
    dir
}

fn clean_env() -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("TZ".to_string(), "UTC".to_string());
    env.insert("LC_ALL".to_string(), "C".to_string());
    env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    env.insert(
        "FQUARRY_RUNNER_HOST".to_string(),
        "rch-audit-01".to_string(),
    );
    env
}

fn clean_asupersync_graph() -> ResolvedGraphInput {
    ResolvedGraphInput {
        closure: ClosureId::Main,
        target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        lock_digest: Digest::of_bytes(b"audit-cargo-lock"),
        nodes: vec![
            ResolvedGraphNode {
                id: "path+local/fquarry-runtime@0.1.0".to_string(),
                name: "fquarry-runtime".to_string(),
                version: "0.1.0".to_string(),
                source: None,
                checksum: None,
                features: vec![],
                dependencies: vec![
                    "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0"
                        .to_string(),
                ],
            },
            ResolvedGraphNode {
                id: "registry+https://github.com/rust-lang/crates.io-index#asupersync@0.7.0"
                    .to_string(),
                name: "asupersync".to_string(),
                version: "0.7.0".to_string(),
                source: Some("registry+https://github.com/rust-lang/crates.io-index".to_string()),
                checksum: None,
                features: vec![
                    "slim-runtime-profile".to_string(),
                    "process".to_string(),
                    "runtime-core".to_string(),
                    "native-runtime".to_string(),
                ],
                dependencies: vec![],
            },
        ],
    }
}

fn required_asupersync_lock_toml() -> String {
    format!(
        r#"schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "{SUITE_LICENSE_BLAKE3}"
use_scope = "asupersync slim+process"
call_site = "crates/fquarry-runtime/src/lib.rs"
targets = []

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Required"
fallback = "Bounded std supervisor"
kill_ref = "KILL-SUB-RUNTIME"
"#
    )
}

fn toolchain_text(channel: &str) -> String {
    format!("[toolchain]\nchannel = \"{channel}\"\ncomponents = [\"rustfmt\", \"clippy\"]\n")
}

fn stage_isolated_stack_dir(toolchain_channel: &str, lock_toml: &str) -> tempfile::TempDir {
    let tmp = isolated_tempdir_outside_repo();
    fs::write(
        tmp.path().join("rust-toolchain.toml"),
        toolchain_text(toolchain_channel),
    )
    .expect("write rust-toolchain.toml");
    fs::write(tmp.path().join("franken-stack.lock"), lock_toml).expect("write franken-stack.lock");
    tmp
}

#[test]
fn allow_fallback_nightly_accepts_only_recorded_pin_with_flag_and_exact_stable_needs_no_flag() {
    let lock_toml = required_asupersync_lock_toml();

    // 1. The exact stable pin succeeds without `--allow-fallback-nightly`.
    let stable_dir = stage_isolated_stack_dir(PINNED_CHANNEL, &lock_toml);
    let mut stable_opts = StackCheckOptions::for_repo(
        stable_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    stable_opts.graph_override = Some(clean_asupersync_graph());
    let stable_rep = run_stack_use_check(&stable_opts);
    assert_eq!(
        stable_rep.exit_code, EXIT_OK,
        "stable toolchain needs no fallback flag: {:?}",
        stable_rep.violations
    );
    assert_eq!(
        stable_rep.target_graphs[0].toolchain.channel,
        PINNED_CHANNEL
    );

    // 2. Recorded pin `nightly-2026-08-31` is REFUSED without `allow_fallback_nightly`.
    let nightly_dir = stage_isolated_stack_dir(FALLBACK_NIGHTLY_CHANNEL, &lock_toml);
    let mut denied_opts = StackCheckOptions::for_repo(
        nightly_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    denied_opts.graph_override = Some(clean_asupersync_graph());
    let denied_rep = run_stack_use_check(&denied_opts);
    assert_eq!(denied_rep.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        denied_rep.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        denied_rep
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::InvalidRunnerIdentity
                && v.detail.contains(FALLBACK_NIGHTLY_CHANNEL)),
        "nightly-2026-08-31 without allow_fallback_nightly must be refused: {:?}",
        denied_rep.violations
    );

    // 3. Recorded pin `nightly-2026-08-31` is ACCEPTED when `allow_fallback_nightly = true`.
    let mut admitted_opts = denied_opts;
    admitted_opts.allow_fallback_nightly = true;
    let admitted_rep = run_stack_use_check(&admitted_opts);
    assert_eq!(
        admitted_rep.exit_code, EXIT_OK,
        "nightly-2026-08-31 with allow_fallback_nightly must pass: {:?}",
        admitted_rep.violations
    );
    assert_eq!(
        admitted_rep.target_graphs[0].toolchain.channel,
        FALLBACK_NIGHTLY_CHANNEL
    );

    // 4. Any OTHER nightly channel is REFUSED even when `allow_fallback_nightly = true`.
    for other_nightly in ["nightly-2026-08-25", "nightly", "nightly-2026-07-06"] {
        let other_dir = stage_isolated_stack_dir(other_nightly, &lock_toml);
        let mut other_opts = StackCheckOptions::for_repo(
            other_dir.path().to_path_buf(),
            TargetTriple("x86_64-unknown-linux-gnu".to_string()),
            clean_env(),
        );
        other_opts.allow_fallback_nightly = true;
        other_opts.graph_override = Some(clean_asupersync_graph());
        let other_rep = run_stack_use_check(&other_opts);
        assert_eq!(
            other_rep.exit_code, EXIT_VERIFY_FAILURE,
            "unrecorded nightly `{other_nightly}` must be refused even with allow_fallback_nightly"
        );
        assert_eq!(
            other_rep.refusal_code.as_deref(),
            Some(REFUSAL_STACK_USE_FAILED)
        );
        assert!(
            other_rep
                .violations
                .iter()
                .any(|v| v.kind == StackViolationKind::InvalidRunnerIdentity
                    && v.detail.contains(other_nightly)),
            "expected InvalidRunnerIdentity naming `{other_nightly}`, got: {:?}",
            other_rep.violations
        );
    }

    // 5. Fallback toolchain override on a stable repo: refused without flag, accepted with flag
    //    only for `nightly-2026-08-31`, and refused for any other channel.
    let mut override_no_flag = stable_opts.clone();
    override_no_flag.fallback_toolchain_override = Some(FALLBACK_NIGHTLY_CHANNEL.to_string());
    let rep_override_no_flag = run_stack_use_check(&override_no_flag);
    assert_eq!(rep_override_no_flag.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        rep_override_no_flag.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    let mut override_with_flag = override_no_flag;
    override_with_flag.allow_fallback_nightly = true;
    let rep_override_ok = run_stack_use_check(&override_with_flag);
    assert_eq!(
        rep_override_ok.exit_code, EXIT_OK,
        "nightly-2026-08-31 override with allow_fallback_nightly must pass: {:?}",
        rep_override_ok.violations
    );
    assert_eq!(
        rep_override_ok.target_graphs[0].toolchain.channel,
        FALLBACK_NIGHTLY_CHANNEL
    );

    let mut override_bad_channel = override_with_flag;
    override_bad_channel.fallback_toolchain_override = Some("nightly-2026-08-25".to_string());
    let rep_override_bad = run_stack_use_check(&override_bad_channel);
    assert_eq!(rep_override_bad.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        rep_override_bad.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );

    // 6. On the live repo, a fallback candidate receipt attests `nightly-2026-08-31` while
    //    `build_manifest.toolchain` keeps the exact stable pin and `admitted` stays `false`.
    let mut live_fallback_opts = StackCheckOptions::for_repo(
        repo_root(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    live_fallback_opts.allow_fallback_nightly = true;
    live_fallback_opts.fallback_toolchain_override = Some(FALLBACK_NIGHTLY_CHANNEL.to_string());
    let receipt = build_candidate_receipt_with_options(
        &live_fallback_opts,
        xtask::stack_use::CandidateBuildStatus::Succeeded,
    )
    .expect("live fallback candidate receipt must assemble");
    assert_eq!(receipt.toolchain.channel, FALLBACK_NIGHTLY_CHANNEL);
    assert_eq!(
        receipt.target_graph.toolchain.channel,
        FALLBACK_NIGHTLY_CHANNEL
    );
    assert_eq!(receipt.build_manifest.toolchain.channel, PINNED_CHANNEL);
    assert!(!receipt.admitted);
}

#[test]
fn working_tree_pin_disallowed_on_required_row_refuses_ref_530_with_positive_contrast() {
    // Negative: Required `asupersync` row marked `ObservedWorkingTree` must fail with
    // `WorkingTreePinDisallowed` (`FQUARRY-REF-530`, exit 8).
    let bad_lock = format!(
        r#"schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-runtime"
posture = "Consume"
closure = "main"
source_digest = "d8463f62b30e774a34cdda652b0ce09c21489263be675a018328b69910fe0558"
licence_digest = "{SUITE_LICENSE_BLAKE3}"
use_scope = "asupersync slim+process"
targets = []

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#asupersync"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.ObservedWorkingTree]
repo = "asupersync"
tree = "1111111111111111111111111111111111111111111111111111111111111111"

[records.fallback]
row_class = "Required"
fallback = "Bounded std supervisor"
kill_ref = "KILL-SUB-RUNTIME"
"#
    );
    let neg_dir = stage_isolated_stack_dir(PINNED_CHANNEL, &bad_lock);
    let mut neg_opts = StackCheckOptions::for_repo(
        neg_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    neg_opts.graph_override = Some(clean_asupersync_graph());
    let neg_rep = run_stack_use_check(&neg_opts);
    assert_eq!(neg_rep.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        neg_rep.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        neg_rep
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::WorkingTreePinDisallowed),
        "Required row with ObservedWorkingTree must emit WorkingTreePinDisallowed: {:?}",
        neg_rep.violations
    );

    // Positive contrast: Required row uses `CheckedAtPinnedSource` (and Optional row may carry
    // `ObservedWorkingTree` with non-empty repo) -> exit 0.
    let good_lock = format!(
        r#"{}
[[records]]
consumer = "fquarry-core"
posture = "Pattern"
closure = "main"
source_digest = "62fc96fe81e9f3070eeccf33a46334869e9066a54182701b29943966960797ec"
licence_digest = "{SUITE_LICENSE_BLAKE3}"
use_scope = "optional pattern inspection"
targets = []

[records.pin]
locator = "local://franken_mining"
commit_or_version = "f3134cb295a874e7118b36f50a57fecc2605e91e"

[records.pin.evidence_status.ObservedWorkingTree]
repo = "franken_mining"
tree = "2222222222222222222222222222222222222222222222222222222222222222"

[records.fallback]
row_class = "Optional"
fallback = "Owned architecture patterns"
"#,
        required_asupersync_lock_toml()
    );
    let pos_dir = stage_isolated_stack_dir(PINNED_CHANNEL, &good_lock);
    let mut pos_opts = StackCheckOptions::for_repo(
        pos_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    pos_opts.graph_override = Some(clean_asupersync_graph());
    let pos_rep = run_stack_use_check(&pos_opts);
    assert_eq!(
        pos_rep.exit_code, EXIT_OK,
        "CheckedAtPinnedSource Required row + ObservedWorkingTree Optional row must pass: {:?}",
        pos_rep.violations
    );
}

#[test]
fn missing_runtime_package_id_refuses_ref_530_with_positive_contrast() {
    let dir = stage_isolated_stack_dir(PINNED_CHANNEL, &required_asupersync_lock_toml());

    // Negative: `fquarry-runtime` is present in `main` graph, but 0 `asupersync` nodes resolved.
    let missing_runtime_graph = ResolvedGraphInput {
        closure: ClosureId::Main,
        target: TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        lock_digest: Digest::of_bytes(b"audit-cargo-lock"),
        nodes: vec![ResolvedGraphNode {
            id: "path+local/fquarry-runtime@0.1.0".to_string(),
            name: "fquarry-runtime".to_string(),
            version: "0.1.0".to_string(),
            source: None,
            checksum: None,
            features: vec![],
            dependencies: vec![],
        }],
    };
    let mut neg_opts = StackCheckOptions::for_repo(
        dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    neg_opts.graph_override = Some(missing_runtime_graph);
    let neg_rep = run_stack_use_check(&neg_opts);
    assert_eq!(neg_rep.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        neg_rep.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        neg_rep
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::MissingRuntimePackageId),
        "0 asupersync nodes with fquarry-runtime must emit MissingRuntimePackageId: {:?}",
        neg_rep.violations
    );

    // Positive contrast: single `asupersync@0.7.0` node present -> exit 0.
    let mut pos_opts = neg_opts;
    pos_opts.graph_override = Some(clean_asupersync_graph());
    let pos_rep = run_stack_use_check(&pos_opts);
    assert_eq!(
        pos_rep.exit_code, EXIT_OK,
        "single asupersync runtime package ID must pass: {:?}",
        pos_rep.violations
    );
    assert_eq!(pos_rep.target_graphs[0].runtime_package_ids.len(), 1);
}

#[test]
fn missing_required_m0_row_refuses_ref_530_with_positive_contrast() {
    // Negative: lock contains only an Optional row (omits Required `asupersync` Consume row).
    let optional_only_lock = format!(
        r#"schema_version = "fquarry.stack_lock.v1"

[[records]]
consumer = "fquarry-core"
posture = "Consume"
closure = "main"
source_digest = "c00c21129a233e57bb932be97f2ef6969ced36ea2b4f4f420505ddea2f0a2df9"
licence_digest = "{SUITE_LICENSE_BLAKE3}"
use_scope = "franken-kernel optional candidate"
targets = []

[records.pin]
locator = "registry+https://github.com/rust-lang/crates.io-index#franken-kernel"
commit_or_version = "=0.7.0"

[records.pin.evidence_status.CheckedAtPinnedSource]
pin = "d6364ac476b51b5dea9abeb10d7897d96ac8fba3"

[records.fallback]
row_class = "Optional"
fallback = "Owned core contract types"
"#
    );
    let neg_dir = stage_isolated_stack_dir(PINNED_CHANNEL, &optional_only_lock);
    let mut neg_opts = StackCheckOptions::for_repo(
        neg_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    neg_opts.graph_override = Some(clean_asupersync_graph());
    let neg_rep = run_stack_use_check(&neg_opts);
    assert_eq!(neg_rep.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        neg_rep.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        neg_rep
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::MissingRequiredM0Row),
        "omitting Required M0 asupersync row must emit MissingRequiredM0Row: {:?}",
        neg_rep.violations
    );

    // Positive contrast: Required M0 `asupersync` row present -> exit 0.
    let pos_dir = stage_isolated_stack_dir(PINNED_CHANNEL, &required_asupersync_lock_toml());
    let mut pos_opts = StackCheckOptions::for_repo(
        pos_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    pos_opts.graph_override = Some(clean_asupersync_graph());
    let pos_rep = run_stack_use_check(&pos_opts);
    assert_eq!(
        pos_rep.exit_code, EXIT_OK,
        "lock declaring Required M0 asupersync row must pass: {:?}",
        pos_rep.violations
    );
}

#[test]
fn github_workflows_path_detected_in_stack_check_refuses_ref_530_with_positive_contrast() {
    let dir = stage_isolated_stack_dir(PINNED_CHANNEL, &required_asupersync_lock_toml());
    let workflows_dir = dir.path().join(".github/workflows");
    fs::create_dir_all(&workflows_dir).expect("mkdir .github/workflows");
    fs::write(workflows_dir.join("ci.yml"), "name: disallowed\n").expect("write ci.yml");

    // Negative: `.github/workflows` present under root -> `GithubWorkflowsPathDetected` (REF-530, exit 8).
    let mut neg_opts = StackCheckOptions::for_repo(
        dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    neg_opts.graph_override = Some(clean_asupersync_graph());
    let neg_rep = run_stack_use_check(&neg_opts);
    assert_eq!(neg_rep.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        neg_rep.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        neg_rep
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::GithubWorkflowsPathDetected),
        "presence of .github/workflows must emit GithubWorkflowsPathDetected: {:?}",
        neg_rep.violations
    );

    // Positive contrast: clean isolated directory without `.github/workflows` -> exit 0.
    let clean_dir = stage_isolated_stack_dir(PINNED_CHANNEL, &required_asupersync_lock_toml());
    let mut pos_opts = StackCheckOptions::for_repo(
        clean_dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    pos_opts.graph_override = Some(clean_asupersync_graph());
    let pos_rep = run_stack_use_check(&pos_opts);
    assert_eq!(
        pos_rep.exit_code, EXIT_OK,
        "clean tree without .github/workflows must pass: {:?}",
        pos_rep.violations
    );
}

#[cfg(unix)]
fn observed_hostname() -> String {
    let short = Command::new("hostname")
        .arg("-s")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(h) = short {
        return h;
    }
    let full = Command::new("hostname")
        .output()
        .expect("hostname command")
        .stdout;
    String::from_utf8_lossy(&full).trim().to_string()
}

#[cfg(unix)]
fn clean_smoke_command(script: &Path) -> Command {
    let mut cmd = Command::new("bash");
    for (k, _) in std::env::vars() {
        if k.starts_with("CARGO_PROFILE_")
            || k.starts_with("CARGO_CFG_")
            || k.starts_with("BD00102_")
            || matches!(
                k.as_str(),
                "RUSTFLAGS"
                    | "CARGO_BUILD_RUSTFLAGS"
                    | "CARGO_ENCODED_RUSTFLAGS"
                    | "CARGO_RUSTFLAGS"
                    | "RUSTDOCFLAGS"
                    | "FQUARRY_RUNNER_KIND"
                    | "FQUARRY_RUNNER_HOST"
                    | "RCH_CARGO_WRAPPER_BYPASS"
            )
        {
            cmd.env_remove(&k);
        }
    }
    cmd.arg(script);
    cmd
}

#[cfg(unix)]
#[test]
fn smoke_script_records_nightly_2026_08_31_fallback_without_overwriting_failed_stable_build() {
    use std::os::unix::fs::PermissionsExt;

    let root = repo_root();
    let tmp = isolated_tempdir_outside_repo();

    // Planted cargo wrapper: fails on stable (`build -p fquarry-runtime`), succeeds on
    // `+nightly-2026-08-31 build -p fquarry-runtime`.
    let fake_cargo = tmp.path().join("planted_stable_fail_nightly_pass_cargo.sh");
    fs::write(
        &fake_cargo,
        "#!/usr/bin/env bash\n\
         if [[ \"${1:-}\" == \"+nightly-2026-08-31\" ]]; then\n\
           echo 'Finished dev profile on nightly-2026-08-31 fallback candidate' >&2\n\
           exit 0\n\
         fi\n\
         echo 'error[E0433]: planted stable build failure (must stay recorded)' >&2\n\
         exit 101\n",
    )
    .expect("write planted cargo wrapper");
    let mut perms = fs::metadata(&fake_cargo).expect("stat").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&fake_cargo, perms).expect("chmod +x");

    let smoke_log = tmp.path().join("planted_fallback.jsonl");
    let expected_host = observed_hostname();
    let mut cmd = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"));
    let output = cmd
        .arg("--runner-kind")
        .arg("RchWorker")
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &smoke_log)
        .env("BD00102_CARGO_BIN", &fake_cargo)
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .output()
        .expect("run bd-001.02.sh with planted stable fail + nightly pass");

    // Failed stable build MUST keep overall exit 8 even when nightly fallback succeeds.
    assert_eq!(
        output.status.code(),
        Some(EXIT_VERIFY_FAILURE),
        "failed stable build must keep overall exit 8; stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let log_text = fs::read_to_string(&smoke_log).expect("read smoke log");
    let records: Vec<serde_json::Value> = log_text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid jsonl"))
        .collect();
    // 11 base steps + 1 recorded nightly-2026-08-31 fallback step immediately after native build.
    assert_eq!(
        records.len(),
        12,
        "expected 12 records (11 base + 1 fallback)"
    );

    let native_step = if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
        "build-aarch64"
    } else {
        "build-x86_64"
    };
    let nightly_step = format!("{native_step}-{FALLBACK_NIGHTLY_CHANNEL}");

    // Verify observed hostname was used (never fabricated `rch-bd-001-02`).
    let lock_rec = &records[0];
    assert_eq!(lock_rec["step"].as_str(), Some("lock-check"));
    assert_eq!(lock_rec["exit_code"].as_i64(), Some(i64::from(EXIT_OK)));
    let expected_runner_id = format!("RchWorker@{expected_host}");
    assert_eq!(
        lock_rec["detail"]["runner_receipt_id"].as_str(),
        Some(expected_runner_id.as_str()),
        "RUNNER_HOST must default to real observed hostname, not fabricated placeholder"
    );

    // Stable build record stays intact as Failed (exit 8, REF-530, stable toolchain).
    let stable_idx = records
        .iter()
        .position(|r| r["step"].as_str() == Some(native_step))
        .expect("native stable build step present");
    let stable_rec = &records[stable_idx];
    assert_eq!(
        stable_rec["exit_code"].as_i64(),
        Some(i64::from(EXIT_VERIFY_FAILURE))
    );
    assert_eq!(
        stable_rec["refusal_code"].as_str(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        stable_rec["detail"]["toolchain_identity"]
            .as_str()
            .is_some_and(|s| s.starts_with(&format!("{PINNED_CHANNEL}:"))),
        "stable step must record the exact pinned toolchain: {}",
        stable_rec["detail"]["toolchain_identity"]
    );
    assert!(
        stable_rec["detail"]["build_status"].get("Failed").is_some(),
        "failed stable build status must stay recorded, never overwritten: {}",
        stable_rec["detail"]["build_status"]
    );
    let stable_log = tmp
        .path()
        .join(format!("planted_fallback.{native_step}.cargo.log"));
    assert!(
        fs::read_to_string(&stable_log)
            .expect("stable cargo log")
            .contains("planted stable build failure")
    );

    // Nightly fallback record sits immediately after stable build with Succeeded + admitted=false.
    let nightly_rec = &records[stable_idx + 1];
    assert_eq!(nightly_rec["step"].as_str(), Some(nightly_step.as_str()));
    assert_eq!(nightly_rec["exit_code"].as_i64(), Some(i64::from(EXIT_OK)));
    assert!(nightly_rec["refusal_code"].is_null());
    assert_eq!(
        nightly_rec["detail"]["build_status"].as_str(),
        Some("Succeeded")
    );
    assert_eq!(nightly_rec["detail"]["admitted"].as_bool(), Some(false));
    assert!(
        nightly_rec["detail"]["toolchain_identity"]
            .as_str()
            .is_some_and(|s| s.starts_with("nightly-2026-08-31:")),
        "fallback step must record nightly-2026-08-31 toolchain: {}",
        nightly_rec["detail"]["toolchain_identity"]
    );
    assert_eq!(
        nightly_rec["detail"]["runner_receipt_id"].as_str(),
        Some(expected_runner_id.as_str())
    );
    let nightly_log = tmp
        .path()
        .join(format!("planted_fallback.{nightly_step}.cargo.log"));
    assert!(
        fs::read_to_string(&nightly_log)
            .expect("nightly fallback cargo log")
            .contains("nightly-2026-08-31 fallback candidate")
    );
}

#[cfg(unix)]
#[test]
fn smoke_script_refuses_unset_runner_kind_without_fabricating_rch_worker() {
    let root = repo_root();
    let tmp = isolated_tempdir_outside_repo();
    let smoke_log = tmp.path().join("unset_runner_kind.jsonl");

    // Invoke bd-001.02.sh with FQUARRY_RUNNER_KIND and FQUARRY_RUNNER_HOST stripped and no
    // --runner-kind CLI flag (offline mode so no cargo build runs).
    let mut cmd = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"));
    let output = cmd
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &smoke_log)
        .env("BD00102_OFFLINE", "1")
        .output()
        .expect("run bd-001.02.sh without runner kind");

    assert_eq!(
        output.status.code(),
        Some(EXIT_VERIFY_FAILURE),
        "unset runner kind must fail closed with exit 8; stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let log_text = fs::read_to_string(&smoke_log).expect("read smoke log");
    let records: Vec<serde_json::Value> = log_text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid jsonl"))
        .collect();
    assert_eq!(records.len(), 11);

    let lock_rec = &records[0];
    assert_eq!(lock_rec["step"].as_str(), Some("lock-check"));
    assert_eq!(
        lock_rec["exit_code"].as_i64(),
        Some(i64::from(EXIT_VERIFY_FAILURE))
    );
    assert_eq!(
        lock_rec["refusal_code"].as_str(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        lock_rec["detail"]["runner_receipt_id"].is_null(),
        "must never fabricate RchWorker runner_receipt_id when runner kind is unset: {}",
        lock_rec["detail"]["runner_receipt_id"]
    );
    let violations = lock_rec["detail"]["violations"]
        .as_array()
        .expect("violations array");
    assert!(
        violations
            .iter()
            .any(|v| v["kind"].as_str() == Some("InvalidRunnerIdentity")),
        "expected InvalidRunnerIdentity violation on unset runner kind: {violations:?}"
    );
    assert!(
        !log_text.contains("rch-bd-001-02"),
        "smoke log must never contain legacy fabricated host `rch-bd-001-02`"
    );
}

#[test]
fn candidate_receipt_refuses_wrong_target_triple_even_when_build_status_succeeded() {
    let root = repo_root();
    let mut opts = StackCheckOptions::for_repo(
        root.clone(),
        TargetTriple("x86_64-pc-windows-msvc".to_string()),
        clean_env(),
    );
    opts.runner_kind_raw = "RchWorker".to_string();
    opts.runner_host = "rch-audit-01".to_string();

    let err = build_candidate_receipt_with_options(
        &opts,
        xtask::stack_use::CandidateBuildStatus::Succeeded,
    )
    .expect_err("wrong target triple must never produce a Succeeded CandidateBuildReceipt");
    assert!(
        err.contains("unsupported candidate target triple"),
        "unexpected error: {err}"
    );

    // Same check through the live `xtask` CLI binary: exits 8 with FQUARRY-REF-530 and no receipt.
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&root)
        .args([
            "check-stack-use",
            "--root",
            root.to_str().expect("utf-8 root"),
            "--target",
            "bogus-unknown-triple",
            "--runner-kind",
            "RchWorker",
            "--runner-host",
            "rch-audit-01",
            "--candidate-receipt",
            "--build-status",
            "succeeded",
        ])
        .output()
        .expect("run xtask check-stack-use with wrong target triple");
    assert_eq!(output.status.code(), Some(EXIT_VERIFY_FAILURE));
    let doc: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid JSON refusal envelope");
    assert_eq!(doc["refusal_code"].as_str(), Some(REFUSAL_STACK_USE_FAILED));
    assert!(doc.get("receipt").is_none());
}

#[cfg(unix)]
#[test]
fn smoke_script_dispatches_via_rch_with_explicit_target_and_records_worker_ids() {
    use std::os::unix::fs::PermissionsExt;

    let root = repo_root();
    let tmp = isolated_tempdir_outside_repo();

    // Stub `rch` asserting strict remote flags, clean-overlay, locked `-p fquarry-runtime --target`,
    // and zero RCH_CARGO_WRAPPER_BYPASS=1; routes darwin -> mminiold and linux -> ts1. The first linux
    // dispatch answers that every worker is busy (103), so the script has to submit it again.
    let fake_rch = tmp.path().join("fake_rch_ok.sh");
    fs::write(
        &fake_rch,
        "#!/usr/bin/env bash\n\
         set -euo pipefail\n\
         if [[ \"${RCH_REQUIRE_REMOTE:-}\" != \"1\" ]]; then\n\
           echo 'missing RCH_REQUIRE_REMOTE=1' >&2; exit 2\n\
         fi\n\
         if [[ -n \"${RCH_CARGO_WRAPPER_BYPASS:-}\" ]]; then\n\
           echo 'forbidden RCH_CARGO_WRAPPER_BYPASS set' >&2; exit 2\n\
         fi\n\
         args=\"$*\"\n\
         case \"$args\" in\n\
           *\"exec --clean-overlay --base \"*\"--no-overlay -- cargo build --locked -j 1 -p fquarry-runtime --target aarch64-apple-darwin\"*)\n\
             echo '   Compiling fquarry-runtime v0.1.0'\n\
             echo '[RCH] remote mminiold (1.2s)'\n\
             exit 0\n\
             ;;\n\
           *\"exec --clean-overlay --base \"*\"--no-overlay -- cargo build --locked -j 1 -p fquarry-runtime --target x86_64-unknown-linux-gnu\"*)\n\
             if [[ ! -e \"$0.busy\" ]]; then\n\
               : >\"$0.busy\"\n\
               echo '[RCH] remote required; refusing local fallback (all workers at capacity)' >&2\n\
               exit 103\n\
             fi\n\
             echo '   Compiling fquarry-runtime v0.1.0'\n\
             echo '[RCH] remote ts1 (2.3s)'\n\
             exit 0\n\
             ;;\n\
           *)\n\
             echo \"unexpected rch argv: $args\" >&2\n\
             exit 2\n\
             ;;\n\
         esac\n",
    )
    .expect("write fake rch ok");
    let mut perms = fs::metadata(&fake_rch).expect("stat").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&fake_rch, perms).expect("chmod +x");

    let smoke_log = tmp.path().join("rch_dispatch_ok.jsonl");
    let mut cmd = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"));
    // The host that runs the script is no worker: it answers for the checks, the workers for the builds.
    let output = cmd
        .args(["--runner-kind", "DsrHost", "--runner-host", "script-host"])
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &smoke_log)
        .env("BD00102_RCH_BIN", &fake_rch)
        .env(
            "BD00102_RCH_BASE",
            "09e8ba2c7dca655c41203222842d61a2b6bb1167",
        )
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .env("BD00102_DISPATCH_PAUSE_SECS", "0")
        .output()
        .expect("run bd-001.02.sh via fake rch");

    assert_eq!(
        output.status.code(),
        Some(EXIT_OK),
        "rch-dispatched smoke run must exit 0; stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let log_text = fs::read_to_string(&smoke_log).expect("read smoke log");
    let records: Vec<serde_json::Value> = log_text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid jsonl"))
        .collect();
    assert_eq!(records.len(), 11);
    assert_eq!(records[0]["step"].as_str(), Some("lock-check"));
    assert_eq!(
        records[0]["detail"]["runner_receipt_id"].as_str(),
        Some("DsrHost@script-host")
    );

    let aarch64 = records
        .iter()
        .find(|r| r["step"].as_str() == Some("build-aarch64"))
        .expect("build-aarch64 step");
    assert_eq!(aarch64["exit_code"].as_i64(), Some(i64::from(EXIT_OK)));
    assert_eq!(
        aarch64["detail"]["build_status"].as_str(),
        Some("Succeeded")
    );
    assert_eq!(
        aarch64["detail"]["runner_receipt_id"].as_str(),
        Some("RchWorker@mminiold")
    );

    let x86_64 = records
        .iter()
        .find(|r| r["step"].as_str() == Some("build-x86_64"))
        .expect("build-x86_64 step");
    assert_eq!(x86_64["exit_code"].as_i64(), Some(i64::from(EXIT_OK)));
    assert_eq!(x86_64["detail"]["build_status"].as_str(), Some("Succeeded"));
    assert_eq!(
        x86_64["detail"]["runner_receipt_id"].as_str(),
        Some("RchWorker@ts1")
    );
    assert!(tmp.path().join("fake_rch_ok.sh.busy").exists());

    // Both receipts stay beside the log, because BD-066 admits them.
    for (step, target) in [
        ("build-aarch64", "aarch64-apple-darwin"),
        ("build-x86_64", "x86_64-unknown-linux-gnu"),
    ] {
        let path = tmp
            .path()
            .join(format!("rch_dispatch_ok.{step}.receipt.json"));
        let kept: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).expect("kept receipt")).expect("receipt JSON");
        assert_eq!(kept["receipt"]["target"].as_str(), Some(target));
        assert_eq!(kept["receipt"]["status"].as_str(), Some("Succeeded"));
    }
}

#[cfg(unix)]
#[test]
fn smoke_script_planted_negatives_wrong_triple_dispatch_failure_local_fallback_and_rch_unavailable()
{
    use std::os::unix::fs::PermissionsExt;

    let root = repo_root();
    let tmp = isolated_tempdir_outside_repo();

    // Helper: stub `rch` that fails dispatch on aarch64 (exit 103) and succeeds on x86_64.
    let fake_rch_fail = tmp.path().join("fake_rch_dispatch_fail.sh");
    fs::write(
        &fake_rch_fail,
        "#!/usr/bin/env bash\n\
         case \"$*\" in\n\
           *\"--target aarch64-apple-darwin\"*)\n\
             echo '[RCH] remote required; refusing local fallback ([RCH-I001] no admissible workers)' >&2\n\
             exit 103\n\
             ;;\n\
           *\"--target x86_64-unknown-linux-gnu\"*)\n\
             echo '[RCH] remote ts1 (1.1s)'\n\
             exit 0\n\
             ;;\n\
           *) exit 2 ;;\n\
         esac\n",
    )
    .expect("write fake_rch_fail");
    let mut perms = fs::metadata(&fake_rch_fail).expect("stat").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&fake_rch_fail, perms).expect("chmod +x");

    // (a) Wrong triple planted negative: must exit 8 and NEVER produce Succeeded.
    let wrong_triple_log = tmp.path().join("planted_wrong_triple.jsonl");
    let wrong_out = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"))
        .arg("--runner-kind")
        .arg("RchWorker")
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &wrong_triple_log)
        .env("BD00102_RCH_BIN", &fake_rch_fail)
        .env(
            "BD00102_RCH_BASE",
            "09e8ba2c7dca655c41203222842d61a2b6bb1167",
        )
        .env("BD00102_TARGET_AARCH64", "x86_64-pc-windows-msvc")
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .output()
        .expect("run wrong-triple planted negative");
    assert_eq!(wrong_out.status.code(), Some(EXIT_VERIFY_FAILURE));
    let wt_recs: Vec<serde_json::Value> = fs::read_to_string(&wrong_triple_log)
        .expect("read wrong triple log")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    let wt_a64 = wt_recs
        .iter()
        .find(|r| r["step"].as_str() == Some("build-aarch64"))
        .expect("build-aarch64");
    assert_eq!(
        wt_a64["exit_code"].as_i64(),
        Some(i64::from(EXIT_VERIFY_FAILURE))
    );
    assert_eq!(
        wt_a64["refusal_code"].as_str(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert_ne!(wt_a64["detail"]["build_status"].as_str(), Some("Succeeded"));

    // (b) Dispatch failure (exit 103): must exit 8 and NEVER produce Succeeded on aarch64.
    let fail_log = tmp.path().join("planted_dispatch_fail.jsonl");
    let fail_out = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"))
        .arg("--runner-kind")
        .arg("RchWorker")
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &fail_log)
        .env("BD00102_RCH_BIN", &fake_rch_fail)
        .env(
            "BD00102_RCH_BASE",
            "09e8ba2c7dca655c41203222842d61a2b6bb1167",
        )
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .env("BD00102_DISPATCH_ATTEMPTS", "1")
        .output()
        .expect("run dispatch-failure planted negative");
    assert_eq!(fail_out.status.code(), Some(EXIT_VERIFY_FAILURE));
    let fail_recs: Vec<serde_json::Value> = fs::read_to_string(&fail_log)
        .expect("read fail log")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    let f_a64 = fail_recs
        .iter()
        .find(|r| r["step"].as_str() == Some("build-aarch64"))
        .expect("build-aarch64");
    assert_eq!(
        f_a64["exit_code"].as_i64(),
        Some(i64::from(EXIT_VERIFY_FAILURE))
    );
    assert_eq!(
        f_a64["refusal_code"].as_str(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(f_a64["detail"]["build_status"].get("Failed").is_some());
    let f_x64 = fail_recs
        .iter()
        .find(|r| r["step"].as_str() == Some("build-x86_64"))
        .expect("build-x86_64");
    assert_eq!(f_x64["detail"]["build_status"].as_str(), Some("Succeeded"));
    assert_eq!(
        f_x64["detail"]["runner_receipt_id"].as_str(),
        Some("RchWorker@ts1")
    );

    // (c) Silent local fallback (`[RCH] local (...)` with exit 0): MUST NOT produce Succeeded!
    let fake_rch_local = tmp.path().join("fake_rch_local.sh");
    fs::write(
        &fake_rch_local,
        "#!/usr/bin/env bash\necho '[RCH] local (fallback)'\nexit 0\n",
    )
    .expect("write fake_rch_local");
    let mut perms2 = fs::metadata(&fake_rch_local).expect("stat").permissions();
    perms2.set_mode(0o755);
    fs::set_permissions(&fake_rch_local, perms2).expect("chmod +x");
    let local_log = tmp.path().join("planted_local_fallback.jsonl");
    let local_out = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"))
        .arg("--runner-kind")
        .arg("RchWorker")
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &local_log)
        .env("BD00102_RCH_BIN", &fake_rch_local)
        .env(
            "BD00102_RCH_BASE",
            "09e8ba2c7dca655c41203222842d61a2b6bb1167",
        )
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .output()
        .expect("run silent-local-fallback planted negative");
    assert_eq!(local_out.status.code(), Some(EXIT_VERIFY_FAILURE));
    let local_recs: Vec<serde_json::Value> = fs::read_to_string(&local_log)
        .expect("read local log")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    for step in ["build-aarch64", "build-x86_64"] {
        let rec = local_recs
            .iter()
            .find(|r| r["step"].as_str() == Some(step))
            .expect(step);
        assert_eq!(
            rec["exit_code"].as_i64(),
            Some(i64::from(EXIT_VERIFY_FAILURE))
        );
        assert!(rec["detail"]["build_status"].get("Failed").is_some());
    }

    // (d) `rch` unavailable (`BD00102_USE_RCH=0`): keeps PendingRunnerBuild, zero local builds.
    let unavail_log = tmp.path().join("planted_rch_unavail.jsonl");
    let unavail_out = clean_smoke_command(&root.join("tests/e2e/bd-001.02.sh"))
        .arg("--runner-kind")
        .arg("RchWorker")
        .current_dir(&root)
        .env("CARGO_TARGET_TMPDIR", tmp.path())
        .env("XTASK_BIN", env!("CARGO_BIN_EXE_xtask"))
        .env("SMOKE_LOG_PATH", &unavail_log)
        .env("BD00102_USE_RCH", "0")
        .env("BD00102_SKIP_METADATA", "1")
        .env("BD00102_OFFLINE", "0")
        .output()
        .expect("run rch-unavailable check");
    assert_eq!(unavail_out.status.code(), Some(EXIT_VERIFY_FAILURE));
    let unavail_recs: Vec<serde_json::Value> = fs::read_to_string(&unavail_log)
        .expect("read unavail log")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect();
    for step in ["build-aarch64", "build-x86_64"] {
        let rec = unavail_recs
            .iter()
            .find(|r| r["step"].as_str() == Some(step))
            .expect(step);
        assert_eq!(
            rec["exit_code"].as_i64(),
            Some(i64::from(EXIT_VERIFY_FAILURE))
        );
        assert!(
            rec["detail"]["build_status"]
                .get("PendingRunnerBuild")
                .is_some(),
            "expected PendingRunnerBuild for {step}, got {}",
            rec["detail"]["build_status"]
        );
    }
}

/// Run the stack check on a clean staged tree whose toolchain files hold the given texts.
fn check_with_toolchain(main: Option<&str>, ingest: Option<&str>) -> StackCheckReport {
    let dir = stage_isolated_stack_dir(PINNED_CHANNEL, &required_asupersync_lock_toml());
    let main_path = dir.path().join("rust-toolchain.toml");
    match main {
        Some(text) => fs::write(&main_path, text).expect("write main pin"),
        None => fs::remove_file(&main_path).expect("remove staged main pin"),
    }
    if let Some(text) = ingest {
        fs::create_dir(dir.path().join("ingest")).expect("mkdir ingest");
        fs::write(dir.path().join("ingest/Cargo.toml"), "[workspace]\n").expect("write manifest");
        fs::write(dir.path().join("ingest/rust-toolchain.toml"), text).expect("write ingest pin");
    }
    let mut options = StackCheckOptions::for_repo(
        dir.path().to_path_buf(),
        TargetTriple("x86_64-unknown-linux-gnu".to_string()),
        clean_env(),
    );
    options.graph_override = Some(clean_asupersync_graph());
    run_stack_use_check(&options)
}

fn assert_pin_refused(report: &StackCheckReport, file: &str) {
    assert_eq!(report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        report.refusal_code.as_deref(),
        Some(REFUSAL_STACK_USE_FAILED)
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.kind == StackViolationKind::FloatingToolchainPin
                && v.detail.starts_with(&format!("`{file}`"))),
        "no pin violation for `{file}`: {:?}",
        report.violations
    );
}

#[test]
fn exact_toolchain_pin_is_accepted_in_both_stable_closures() {
    let good = toolchain_text(PINNED_CHANNEL);
    let report = check_with_toolchain(Some(&good), Some(&good));
    assert_eq!(report.exit_code, EXIT_OK, "{:?}", report.violations);
    for file in ["rust-toolchain.toml", "ingest/rust-toolchain.toml"] {
        let text = fs::read_to_string(repo_root().join(file)).expect(file);
        assert_eq!(
            check_exact_toolchain_pin(&text).as_deref(),
            Ok(PINNED_CHANNEL),
            "{file}"
        );
    }
}

#[test]
fn floating_or_incomplete_toolchain_pin_refuses_ref_530() {
    let good = toolchain_text(PINNED_CHANNEL);
    // The main file as it stood before BD-001.03.
    let before =
        "# Main targets stable Rust (GATE-SUB-STABLE-01).\n[toolchain]\nchannel = \"stable\"\n";
    let mut bad: Vec<String> = [
        "stable",
        "beta",
        "1.98",
        "1.100.0-beta.1",
        "01.100.0",
        "",
        "nightly-2026-08-31",
    ]
    .iter()
    .map(|channel| toolchain_text(channel))
    .collect();
    bad.extend([
        before.to_string(),
        "[toolchain]\ncomponents = [\"rustfmt\", \"clippy\"]\n".to_string(),
        "channel = \"1.100.0\"\n".to_string(),
        "[toolchain\n".to_string(),
        "[toolchain]\nchannel = \"1.100.0\"\n".to_string(),
    ]);
    for missing in REQUIRED_TOOLCHAIN_COMPONENTS {
        bad.push(good.replace(&format!("\"{missing}\""), "\"rust-src\""));
    }
    for text in &bad {
        assert_pin_refused(
            &check_with_toolchain(Some(text), None),
            "rust-toolchain.toml",
        );
        assert_pin_refused(
            &check_with_toolchain(Some(&good), Some(text)),
            "ingest/rust-toolchain.toml",
        );
    }
    assert_pin_refused(&check_with_toolchain(None, None), "rust-toolchain.toml");
}

proptest! {
    #[test]
    fn only_full_releases_are_exact_pins(
        parts in prop::collection::vec("[0-9]{1,3}|[a-z]{0,2}", 1..=4),
        suffix in prop_oneof![4 => Just(""), 1 => Just("-beta"), 1 => Just("."), 1 => Just(" ")],
    ) {
        let channel = format!("{}{suffix}", parts.join("."));
        // Independent oracle: three numbers that print back to the same text.
        let numbers: Vec<u32> = channel.split('.').filter_map(|part| part.parse().ok()).collect();
        let exact = numbers.len() == 3
            && format!("{}.{}.{}", numbers[0], numbers[1], numbers[2]) == channel;
        prop_assert_eq!(check_exact_toolchain_pin(&toolchain_text(&channel)).is_ok(), exact);
    }
}
