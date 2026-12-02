//! Frozen GATE-SCOPE-01 control suite runner (1 positive + 12 negative controls, §36.7).
//!
//! Each control fixture lives under `crates/xtask/tests/scope_controls/<ID>/` with a
//! `control.toml` specification and a `tree/` workspace directory. Controls execute the
//! exact same `scope::run_scope_check` engine without hard-coded control-id branches.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::canonical::{Digest, canonical_json_digest, to_canonical_json_bytes};
use crate::scope::{
    ControlResult, Milestone, PathDigest, ScopeCheckEvidence, ScopeCheckOptions, ScopeCheckReport,
    ViolationKind, default_host_target, run_scope_check,
};

/// Ordered canonical control IDs for GATE-SCOPE-01 (§36.7, BD-001.01).
pub const FROZEN_CONTROL_IDS: &[&str] = &[
    "P1", "N1", "N2", "N3", "N4", "N5", "N6", "N7", "N8", "N9", "N10", "N11", "N12",
];

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Optional file materialized into a temporary copy of `tree/` when running a control.
///
/// Used by Control N8 so the repository itself never contains a `.github/workflows` path
/// (INV-SCOPE-1, ADR-VERIFY-08), while the unmodified checker inspects a real
/// `.github/workflows/...` file on disk inside an ephemeral staging workspace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InjectedFile {
    pub source_rel: String,
    pub target_rel: String,
}

/// Frozen control specification stored in `<controls_dir>/<ID>/control.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlManifest {
    pub control_id: String,
    pub description: String,
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default)]
    pub exact_milestone: Option<Milestone>,
    pub expect_pass: bool,
    #[serde(default)]
    pub expected_refusal: Option<String>,
    pub expected_exit: i32,
    #[serde(default)]
    pub expected_violation: Option<ViolationKind>,
    #[serde(default)]
    pub require_manifest_digest_change_from_p1: bool,
    #[serde(default)]
    pub inject_files: Vec<InjectedFile>,
}

/// Result of running one frozen GATE-SCOPE-01 control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlExecution {
    pub control_id: String,
    pub description: String,
    pub fixture_digest: Digest,
    pub build_manifest_digest: Digest,
    pub scope_evidence_digest: Digest,
    pub manifest_digest_changed_from_p1: Option<bool>,
    pub result: ControlResult,
    pub report: ScopeCheckReport,
}

/// Full result of running the frozen 1 + 12 GATE-SCOPE-01 control suite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlSuiteReport {
    pub all_passed: bool,
    pub positive_passed: u64,
    pub positive_required: u64,
    pub negative_detected: u64,
    pub negative_required: u64,
    pub p1_manifest_digest: Digest,
    pub executions: Vec<ControlExecution>,
    pub summary_evidence: ScopeCheckEvidence,
}

/// RAII staging directory removed automatically on drop (never creates `.git`).
struct StagingTempDir {
    path: PathBuf,
}

impl StagingTempDir {
    fn create(
        prefix: &str,
        staging_root: Option<&Path>,
        controls_dir: &Path,
    ) -> Result<Self, String> {
        let base = resolve_staging_base(staging_root, controls_dir);
        fs::create_dir_all(&base)
            .map_err(|e| format!("failed creating staging base `{}`: {e}", base.display()))?;
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = base.join(format!("fquarry_xtask_{prefix}_{pid}_{seq}"));
        if path.exists() {
            fs::remove_dir_all(&path)
                .map_err(|e| format!("failed clearing stale temp dir `{}`: {e}", path.display()))?;
        }
        fs::create_dir_all(&path)
            .map_err(|e| format!("failed creating temp dir `{}`: {e}", path.display()))?;
        Ok(Self { path })
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

fn is_within_repo(candidate: &Path, canon_repo: Option<&Path>) -> bool {
    let Some(repo) = canon_repo else {
        return false;
    };
    if candidate.starts_with(repo) {
        return true;
    }
    if let Ok(canon) = fs::canonicalize(candidate) {
        return canon.starts_with(repo);
    }
    // For not-yet-created subdirectories (e.g. `$CARGO_TARGET_DIR/tmp`), check nearest existing ancestor.
    for anc in candidate.ancestors() {
        if anc.exists() {
            return fs::canonicalize(anc)
                .map(|c| c.starts_with(repo))
                .unwrap_or(false);
        }
    }
    false
}

fn resolve_staging_base(staging_root: Option<&Path>, controls_dir: &Path) -> PathBuf {
    if let Some(root) = staging_root {
        return root.to_path_buf();
    }
    let canon_repo = infer_repo_root(controls_dir)
        .map(|repo_root| fs::canonicalize(&repo_root).unwrap_or(repo_root));
    if let Some(dir) = std::env::var_os("CARGO_TARGET_TMPDIR")
        && !dir.is_empty()
    {
        let cand = PathBuf::from(dir);
        if !is_within_repo(&cand, canon_repo.as_deref()) {
            return cand;
        }
    }
    if let Some(dir) = std::env::var_os("CARGO_TARGET_DIR")
        && !dir.is_empty()
    {
        let cand = PathBuf::from(dir).join("tmp");
        if !is_within_repo(&cand, canon_repo.as_deref()) {
            return cand;
        }
    }
    let sys_tmp = std::env::temp_dir();
    if is_within_repo(&sys_tmp, canon_repo.as_deref()) {
        return PathBuf::from("/tmp");
    }
    sys_tmp
}

fn infer_repo_root(start: &Path) -> Option<PathBuf> {
    let abs = fs::canonicalize(start).ok()?;
    for anc in abs.ancestors() {
        if anc.join("Cargo.toml").is_file() && anc.join("registries/scope.toml").is_file() {
            return Some(anc.to_path_buf());
        }
    }
    None
}

impl Drop for StagingTempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Compute a deterministic BLAKE3-256 digest over all files inside a frozen control directory.
pub fn hash_control_fixture(control_dir: &Path) -> Result<Digest, String> {
    let mut entries = Vec::new();
    collect_fixture_files(control_dir, control_dir, &mut entries)?;
    entries.sort();
    let bytes = to_canonical_json_bytes(&entries)?;
    Ok(Digest::of_domain_bytes(
        "fquarry.scope_control.fixture.v1",
        &bytes,
    ))
}

fn collect_fixture_files(base: &Path, dir: &Path, out: &mut Vec<PathDigest>) -> Result<(), String> {
    let rd = fs::read_dir(dir)
        .map_err(|e| format!("cannot read control dir `{}`: {e}", dir.display()))?;
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|de| de.path())).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_fixture_files(base, &path, out)?;
        } else if path.is_file() {
            let rel = to_posix_rel(path.strip_prefix(base).unwrap_or(&path));
            let bytes =
                fs::read(&path).map_err(|e| format!("cannot read fixture file `{rel}`: {e}"))?;
            out.push(PathDigest {
                path: rel,
                digest: Digest::of_bytes(&bytes),
            });
        }
    }
    Ok(())
}

/// Execute a single frozen control (`P1` or `N1`..`N12`).
pub fn run_frozen_control(
    controls_dir: &Path,
    control_id: &str,
    p1_manifest_digest: Option<Digest>,
) -> Result<ControlExecution, String> {
    run_frozen_control_with_staging(controls_dir, control_id, p1_manifest_digest, None)
}

/// Execute a single frozen control (`P1` or `N1`..`N12`) using an optional isolated staging root
/// outside the repository tree (e.g. `CARGO_TARGET_TMPDIR`).
pub fn run_frozen_control_with_staging(
    controls_dir: &Path,
    control_id: &str,
    p1_manifest_digest: Option<Digest>,
    staging_root: Option<&Path>,
) -> Result<ControlExecution, String> {
    if !FROZEN_CONTROL_IDS.contains(&control_id) {
        return Err(format!(
            "unknown GATE-SCOPE-01 control `{control_id}` (expected one of {FROZEN_CONTROL_IDS:?})"
        ));
    }

    let control_dir = controls_dir.join(control_id);
    let manifest_path = control_dir.join("control.toml");
    let manifest_text = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("cannot read `{}`: {e}", manifest_path.display()))?;
    let manifest: ControlManifest = toml::from_str(&manifest_text).map_err(|e| {
        format!(
            "invalid control manifest `{}`: {e}",
            manifest_path.display()
        )
    })?;
    if manifest.control_id != control_id {
        return Err(format!(
            "control manifest id `{}` does not match directory `{control_id}`",
            manifest.control_id
        ));
    }

    let fixture_digest = hash_control_fixture(&control_dir)?;
    let tree_src = control_dir.join("tree");

    let _staging_guard: Option<StagingTempDir>;
    let exec_root: PathBuf;

    if manifest.base.is_none() && manifest.inject_files.is_empty() {
        if !tree_src.is_dir() {
            return Err(format!(
                "missing `tree/` directory in control `{control_id}` at `{}`",
                tree_src.display()
            ));
        }
        _staging_guard = None;
        exec_root = tree_src;
    } else {
        let staging = StagingTempDir::create(control_id, staging_root, controls_dir)?;
        if let Some(ref base_id) = manifest.base {
            let base_tree = controls_dir.join(base_id).join("tree");
            if !base_tree.is_dir() {
                return Err(format!(
                    "control `{control_id}` references missing base tree `{}`",
                    base_tree.display()
                ));
            }
            copy_dir_recursive(&base_tree, staging.path())?;
        }
        if tree_src.is_dir() {
            copy_dir_recursive(&tree_src, staging.path())?;
        }
        for inj in &manifest.inject_files {
            ensure_safe_relative_path(&inj.source_rel)?;
            ensure_safe_relative_path(&inj.target_rel)?;
            let src = control_dir.join(&inj.source_rel);
            let dst = staging.path().join(&inj.target_rel);
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    format!(
                        "failed creating injected parent `{}`: {e}",
                        parent.display()
                    )
                })?;
            }
            fs::copy(&src, &dst).map_err(|e| {
                format!(
                    "failed injecting `{}` -> `{}`: {e}",
                    src.display(),
                    dst.display()
                )
            })?;
        }
        exec_root = staging.path().to_path_buf();
        _staging_guard = Some(staging);
    }

    let mut env_map = BTreeMap::new();
    env_map.insert("TZ".to_string(), "UTC".to_string());
    env_map.insert("LC_ALL".to_string(), "C".to_string());
    env_map.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    env_map.insert(
        "FQUARRY_RUNNER_HOST".to_string(),
        "rch-scope-control-01".to_string(),
    );
    env_map.insert("FQUARRY_TARGET".to_string(), default_host_target());

    let mut opts = ScopeCheckOptions::bootstrap(exec_root, env_map);
    opts.exact_milestone = manifest.exact_milestone;
    opts.strict_env_allowlist = true;

    let report = run_scope_check(&opts);
    let evidence = report
        .evidence
        .as_ref()
        .ok_or_else(|| format!("control `{control_id}` emitted no ScopeCheckEvidence"))?;

    let build_manifest_digest = canonical_json_digest(&evidence.build_manifest)?;
    let scope_evidence_digest = canonical_json_digest(evidence)?;

    let manifest_changed = p1_manifest_digest.map(|p1| build_manifest_digest != p1);

    let exit_ok = report.exit_code == manifest.expected_exit;
    let refusal_ok = report.refusal_code == manifest.expected_refusal;
    let violation_ok = match manifest.expected_violation {
        None => report.violations.is_empty(),
        Some(expected_kind) => report.violations.iter().any(|v| v.kind == expected_kind),
    };
    let manifest_delta_ok = if manifest.require_manifest_digest_change_from_p1 {
        manifest_changed.unwrap_or(false)
    } else {
        true
    };

    // Plan §36.7 controls 9 and 10: "each must fail or change the manifest digest".
    // When `require_manifest_digest_change_from_p1` is set, enforce BOTH refusal and manifest delta;
    // omitting the P1 baseline digest fails closed instead of defaulting to pass.
    let control_passed = exit_ok && refusal_ok && violation_ok && manifest_delta_ok;

    let expected_detection = match manifest.expected_violation {
        Some(k) => format!("{k:?}"),
        None => "Accepted".to_string(),
    };
    let observed_detection = if report.violations.is_empty() {
        "Accepted".to_string()
    } else {
        report
            .violations
            .iter()
            .map(|v| format!("{:?}", v.kind))
            .collect::<Vec<_>>()
            .join(",")
    };

    let result = ControlResult {
        control_id: manifest.control_id.clone(),
        expected_detection,
        observed_detection,
        refusal_code: report.refusal_code.clone(),
        exit_code: report.exit_code,
        passed: control_passed,
        receipt_digest: scope_evidence_digest,
    };

    Ok(ControlExecution {
        control_id: manifest.control_id,
        description: manifest.description,
        fixture_digest,
        build_manifest_digest,
        scope_evidence_digest,
        manifest_digest_changed_from_p1: manifest_changed,
        result,
        report,
    })
}

/// Run the entire frozen 1 + 12 GATE-SCOPE-01 control suite (`P1`, `N1`..`N12`).
pub fn run_all_frozen_controls(controls_dir: &Path) -> Result<ControlSuiteReport, String> {
    run_all_frozen_controls_with_staging(controls_dir, None)
}

/// Run the entire frozen 1 + 12 GATE-SCOPE-01 control suite using an optional isolated staging root
/// outside the repository tree (e.g. `CARGO_TARGET_TMPDIR`).
pub fn run_all_frozen_controls_with_staging(
    controls_dir: &Path,
    staging_root: Option<&Path>,
) -> Result<ControlSuiteReport, String> {
    let p1 = run_frozen_control_with_staging(controls_dir, "P1", None, staging_root)?;
    let p1_manifest_digest = p1.build_manifest_digest;

    let mut executions = Vec::with_capacity(FROZEN_CONTROL_IDS.len());
    let mut control_results = Vec::with_capacity(FROZEN_CONTROL_IDS.len());
    let positive_passed = u64::from(p1.result.passed);
    let mut negative_detected = 0u64;

    let mut summary_evidence = p1
        .report
        .evidence
        .clone()
        .ok_or_else(|| "P1 produced no ScopeCheckEvidence".to_string())?;

    control_results.push(p1.result.clone());
    executions.push(p1);

    for &cid in &FROZEN_CONTROL_IDS[1..] {
        let exec = run_frozen_control_with_staging(
            controls_dir,
            cid,
            Some(p1_manifest_digest),
            staging_root,
        )?;
        if exec.result.passed {
            negative_detected += 1;
        }
        control_results.push(exec.result.clone());
        executions.push(exec);
    }

    let total_passed = positive_passed + negative_detected;
    let total_required = FROZEN_CONTROL_IDS.len() as u64;
    let all_passed = positive_passed == 1 && negative_detected == 12;

    summary_evidence.passed = total_passed;
    summary_evidence.attempted = total_required;
    summary_evidence.required = total_required;
    summary_evidence.controls = control_results;

    Ok(ControlSuiteReport {
        all_passed,
        positive_passed,
        positive_required: 1,
        negative_detected,
        negative_required: 12,
        p1_manifest_digest,
        executions,
        summary_evidence,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("failed creating dir `{}`: {e}", dst.display()))?;
    let rd =
        fs::read_dir(src).map_err(|e| format!("failed reading dir `{}`: {e}", src.display()))?;
    let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|de| de.path())).collect();
    entries.sort();

    for entry in entries {
        let Some(name) = entry.file_name() else {
            continue;
        };
        let target = dst.join(name);
        if entry.is_dir() {
            copy_dir_recursive(&entry, &target)?;
        } else if entry.is_file() {
            fs::copy(&entry, &target).map_err(|e| {
                format!(
                    "failed copying `{}` -> `{}`: {e}",
                    entry.display(),
                    target.display()
                )
            })?;
        }
    }
    Ok(())
}

fn ensure_safe_relative_path(rel: &str) -> Result<(), String> {
    let p = Path::new(rel);
    if rel.trim().is_empty() || p.is_absolute() {
        return Err(format!(
            "injected path `{rel}` must be relative and non-empty"
        ));
    }
    for comp in p.components() {
        match comp {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "injected path `{rel}` must not escape staging directory"
                ));
            }
        }
    }
    Ok(())
}

fn to_posix_rel(path: &Path) -> String {
    path.components()
        .filter_map(|c| match c {
            Component::Normal(s) => s.to_str(),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}
