#![forbid(unsafe_code)]
//! Unit tests and frozen 1 + 12 GATE-SCOPE-01 control suite tests for BD-001.01 (`xtask`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use proptest::sample::select;
use serde_json::json;
use tempfile::TempDir;

use xtask::allowlist::{ALLOWED_XTASK_COMMANDS, lookup_command, validate_command_allowlist};
use xtask::canonical::{Digest, canonical_json_digest, to_canonical_json_string};
use xtask::controls::{
    FROZEN_CONTROL_IDS, run_all_frozen_controls_with_staging, run_frozen_control_with_staging,
};
use xtask::scope::{
    BoundaryOracleCase, ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, IndependenceClaim,
    IndependenceContext, Milestone, ObservationRef, OracleRef, PrincipalId, ProducerVerdict,
    REFUSAL_SCOPE_DIVERGENCE, ResolvedDependency, RunnerKind, ScopeCheckOptions, ScopeCheckReport,
    StorageRef, VerbEntry, ViolationKind, classify_dependency_edge, evaluate_boundary_oracle_cases,
    find_github_workflows_paths, parse_and_validate_remedy, parse_and_validate_scope,
    run_scope_check, validate_independence_claims, validate_membership, validate_runner_identity,
};
use xtask::smokelog::{SMOKE_LOG_REQUIRED_FIELDS, SmokeLogRecord};

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .expect("crates/xtask sits two levels below repo root")
        .to_path_buf()
}

fn controls_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/scope_controls")
}

fn isolated_tempdir() -> TempDir {
    let canon_root = fs::canonicalize(repo_root()).unwrap_or_else(|_| repo_root());
    let cand = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let cand_inside_repo = cand.starts_with(&canon_root)
        || cand
            .ancestors()
            .find(|a| a.exists())
            .and_then(|a| fs::canonicalize(a).ok())
            .is_some_and(|c| c.starts_with(&canon_root));
    let base = if !cand_inside_repo {
        cand
    } else {
        let sys_tmp = std::env::temp_dir();
        let canon_sys = fs::canonicalize(&sys_tmp).unwrap_or_else(|_| sys_tmp.clone());
        if canon_sys.starts_with(&canon_root) {
            PathBuf::from("/tmp")
        } else {
            sys_tmp
        }
    };
    fs::create_dir_all(&base).expect("create isolated staging base");
    let dir = tempfile::tempdir_in(&base).expect("tempdir outside repo_root");
    let canon_dir = fs::canonicalize(dir.path()).unwrap_or_else(|_| dir.path().to_path_buf());
    assert!(
        !canon_dir.starts_with(&canon_root),
        "isolated tempdir `{}` must not live under repo root `{}`",
        canon_dir.display(),
        canon_root.display(),
    );
    dir
}

fn clean_allowlisted_env() -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("TZ".to_string(), "UTC".to_string());
    env.insert("LC_ALL".to_string(), "C".to_string());
    env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    env.insert("FQUARRY_RUNNER_HOST".to_string(), "rch-unit-01".to_string());
    env.insert(
        "FQUARRY_TARGET".to_string(),
        "aarch64-apple-darwin".to_string(),
    );
    env
}

fn copy_dir_all(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create target dir");
    for entry in fs::read_dir(src).expect("read src dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_all(&path, &target);
        } else {
            fs::copy(&path, &target).expect("copy fixture file");
        }
    }
}

#[test]
fn current_repo_tree_passes_in_bootstrap_mode_and_emits_clean_build_manifest() {
    let root = repo_root();
    let mut opts = ScopeCheckOptions::bootstrap(root, clean_allowlisted_env());
    opts.strict_env_allowlist = true;

    let report = run_scope_check(&opts);
    assert_eq!(
        report.exit_code, EXIT_OK,
        "bootstrap check on repo tree failed: {:?}",
        report.violations
    );
    assert_eq!(report.refusal_code, None);
    assert!(report.violations.is_empty());
    assert!(matches!(
        report.verdict,
        ProducerVerdict::PassSelfVerified { .. }
    ));

    let evidence = report
        .evidence
        .expect("bootstrap check must emit ScopeCheckEvidence");
    assert_eq!(evidence.passed, 1);
    assert_eq!(evidence.attempted, 1);
    assert_eq!(evidence.required, 1);
    assert_eq!(evidence.build_manifest.toolchain.channel, "1.100.0");
    assert_eq!(evidence.build_manifest.runner.kind, RunnerKind::RchWorker);
    assert_eq!(evidence.build_manifest.runner.clean_input_manifest, None);

    // Canonical JSON must render runner.clean_input_manifest as explicit null (§40.5).
    let json_str = to_canonical_json_string(&evidence).expect("canonical json");
    assert!(json_str.contains("\"clean_input_manifest\":null"));
}

#[test]
fn current_repo_tree_passes_exact_m0_allowlist_and_stage_registry() {
    let root = repo_root();
    let mut opts = ScopeCheckOptions::bootstrap(root.clone(), clean_allowlisted_env());
    opts.exact_milestone = Some(Milestone::M0);
    opts.stage_registry_path = Some(root.join("registries/m0_stage_keys.toml"));
    opts.strict_env_allowlist = true;

    let report = run_scope_check(&opts);
    assert_eq!(
        report.exit_code, EXIT_OK,
        "exact M0 scope check against registries/m0_stage_keys.toml must pass with zero violations: {:?}",
        report.violations
    );
    assert!(report.violations.is_empty(), "{:?}", report.violations);
    assert!(matches!(
        report.verdict,
        ProducerVerdict::PassSelfVerified { .. }
    ));
}

#[test]
fn xtask_command_allowlist_validates_and_registers_check_allowlist() {
    validate_command_allowlist().expect("static xtask command allowlist must be valid");
    assert!(!ALLOWED_XTASK_COMMANDS.is_empty());
    let cmd = lookup_command("check-allowlist").expect("check-allowlist must be registered");
    assert_eq!(cmd.gate, "GATE-SCOPE-01");
    assert!(!cmd.kill_criterion.trim().is_empty());
    assert!(lookup_command("unregistered-command").is_none());
}

#[test]
fn canonical_json_and_digest_roundtrip_and_jcs_ordering() {
    let a = json!({"z": 1, "a": 2, "m": {"b": true, "a": false}});
    let b = json!({"m": {"a": false, "b": true}, "a": 2, "z": 1});
    let ja = to_canonical_json_string(&a).expect("jcs a");
    let jb = to_canonical_json_string(&b).expect("jcs b");
    assert_eq!(ja, jb);
    assert_eq!(ja, r#"{"a":2,"m":{"a":false,"b":true},"z":1}"#);

    let da = canonical_json_digest(&a).expect("digest a");
    let db = canonical_json_digest(&b).expect("digest b");
    assert_eq!(da, db);
    assert_eq!(Digest::parse_hex(&da.to_hex()).expect("parse hex"), da);
    assert!(Digest::parse_hex("not-hex").is_err());
    assert!(Digest::parse_hex(&da.to_hex().to_uppercase()).is_err());
}

#[test]
fn smoke_log_record_schema_matches_section_40_3_fields() {
    let mut outputs = BTreeMap::new();
    outputs.insert("evidence".to_string(), Digest::of_bytes(b"ev"));
    let rec = SmokeLogRecord {
        run_id: "bd-001.01-test".to_string(),
        step: "check-tree".to_string(),
        world: "Sim".to_string(),
        command: "xtask check-allowlist".to_string(),
        argv_digest: Digest::of_bytes(b"xtask check-allowlist"),
        exit_code: 0,
        refusal_code: None,
        duration_ms: 12,
        output_digests: outputs,
        detail: json!({"mode": "bootstrap"}),
    };
    rec.validate().expect("valid smoke log record");
    let val = serde_json::to_value(&rec).expect("serialize smoke log record");
    let obj = val.as_object().expect("must serialize as object");
    for field in SMOKE_LOG_REQUIRED_FIELDS {
        assert!(obj.contains_key(*field), "missing §40.3 field `{field}`");
    }

    let mut bad = rec;
    bad.exit_code = 1;
    assert!(bad.validate().is_err(), "exit code 1 must be refused");
}

#[test]
fn isolated_tempdir_root_is_outside_repo_root() {
    let tmp = isolated_tempdir();
    let canon_root = fs::canonicalize(repo_root()).expect("canonicalize repo root");
    let canon_tmp = fs::canonicalize(tmp.path()).expect("canonicalize tempdir");
    assert!(!canon_tmp.starts_with(&canon_root));
}

#[test]
fn frozen_control_suite_accepts_p1_and_detects_all_12_negatives() {
    let dir = controls_dir();
    let staging = isolated_tempdir();
    let suite = run_all_frozen_controls_with_staging(&dir, Some(staging.path()))
        .expect("frozen control suite must run");
    assert_eq!(
        suite.positive_passed, 1,
        "P1 failed: {:?}",
        suite.executions[0].report.violations
    );
    assert_eq!(suite.positive_required, 1);
    assert_eq!(suite.negative_required, 12);

    for exec in &suite.executions {
        assert!(
            exec.result.passed,
            "control `{}` did not match expectation: expected={} observed={} exit={} refusal={:?} manifest_changed={:?} violations={:?}",
            exec.control_id,
            exec.result.expected_detection,
            exec.result.observed_detection,
            exec.report.exit_code,
            exec.report.refusal_code,
            exec.manifest_digest_changed_from_p1,
            exec.report.violations,
        );
        assert!(exec.report.evidence.is_some());
    }

    assert_eq!(suite.negative_detected, 12);
    assert!(suite.all_passed);
    assert_eq!(suite.summary_evidence.passed, 13);
    assert_eq!(suite.summary_evidence.attempted, 13);
    assert_eq!(suite.summary_evidence.required, 13);
    assert_eq!(
        suite.summary_evidence.controls.len(),
        FROZEN_CONTROL_IDS.len()
    );

    // Explicitly assert N9 and N10 changed CleanBuildManifest digest relative to P1.
    let n9 = suite
        .executions
        .iter()
        .find(|e| e.control_id == "N9")
        .expect("N9 present");
    assert_eq!(n9.manifest_digest_changed_from_p1, Some(true));
    let n10 = suite
        .executions
        .iter()
        .find(|e| e.control_id == "N10")
        .expect("N10 present");
    assert_eq!(n10.manifest_digest_changed_from_p1, Some(true));

    // Verify single-control invocation matches suite invocation deterministically.
    let p1_single = run_frozen_control_with_staging(&dir, "P1", None, Some(staging.path()))
        .expect("run P1 standalone");
    assert_eq!(p1_single.build_manifest_digest, suite.p1_manifest_digest);
    assert_eq!(p1_single.report.exit_code, EXIT_OK);
}

/// The members of the known-good tree P1, each with the folder of its workspace.
const P1_MEMBERS: [(&str, &str); 11] = [
    (".", "crates/fquarry-wire"),
    (".", "crates/fquarry-core"),
    (".", "crates/fquarry-ledger"),
    (".", "crates/fquarry-runtime"),
    (".", "crates/fquarry-sealer"),
    (".", "crates/fquarry-verify"),
    (".", "crates/fquarry-cli"),
    (".", "crates/xtask"),
    ("ingest", "fquarry-mirror"),
    ("ingest", "fquarry-ingest"),
    ("oracle", "fquarry-oracles"),
];

/// One change of the tree P1 that the M0 scope does not allow.
#[derive(Clone, Debug)]
enum Change {
    /// A package of this name in the workspace of this folder.
    Add(&'static str, String),
    Remove((&'static str, &'static str)),
    /// A `.github/workflows` file below this folder.
    Workflow(String),
}

fn change() -> impl Strategy<Value = Change> {
    let name = prop_oneof![
        Just("fquarry-materials".to_owned()), // in the atlas, but not before M1
        "fquarry-x[a-z]{0,8}",
        "other[a-z]{0,8}",
    ];
    prop_oneof![
        (select(vec![".", "ingest", "oracle"]), name)
            .prop_map(|(workspace, name)| Change::Add(workspace, name)),
        select(P1_MEMBERS.to_vec()).prop_map(Change::Remove),
        "([a-f]{1,3}/){0,3}".prop_map(Change::Workflow),
    ]
}

/// `check-allowlist --milestone M0` on a copy of P1 with one change, whose workspaces list `members` in this order.
fn verdict_on_p1(members: &[(&str, &str)], change: Option<&Change>) -> ScopeCheckReport {
    let dir = isolated_tempdir();
    let root = dir.path();
    copy_dir_all(&controls_dir().join("P1/tree"), root);
    let mut members = members.to_vec();
    match change {
        None => {}
        Some(Change::Add(workspace, name)) => {
            let folder = root.join(workspace).join(name);
            fs::create_dir(&folder).expect("a new folder");
            let manifest =
                format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n");
            fs::write(folder.join("Cargo.toml"), manifest).expect("write");
            members.push((*workspace, name.as_str()));
        }
        Some(Change::Remove(member)) => members.retain(|kept| kept != member),
        Some(Change::Workflow(folder)) => {
            let folder = root.join(folder).join(".github/workflows");
            fs::create_dir_all(&folder).expect("folder");
            fs::write(folder.join("ci.yml"), "name: ci\n").expect("write");
        }
    }
    for (workspace, exclude) in [
        (".", "exclude = [\"ingest\", \"mcp\", \"oracle\"]\n"),
        ("ingest", ""),
        ("oracle", ""),
    ] {
        let listed: Vec<&str> = members
            .iter()
            .filter(|(of, _)| *of == workspace)
            .map(|(_, member)| *member)
            .collect();
        let manifest = format!("[workspace]\nresolver = \"2\"\nmembers = {listed:?}\n{exclude}");
        fs::write(root.join(workspace).join("Cargo.toml"), manifest).expect("write");
    }
    let mut options = ScopeCheckOptions::bootstrap(root.to_path_buf(), clean_allowlisted_env());
    options.exact_milestone = Some(Milestone::M0);
    options.strict_env_allowlist = true;
    run_scope_check(&options)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// The order of the workspace members decides nothing. One added package, one missing package or one workflow file
    /// is a refusal, and the same one in every order.
    #[test]
    fn prop_tree_verdict_ignores_member_order_and_refuses_any_single_change(
        members in Just(P1_MEMBERS.to_vec()).prop_shuffle(),
        change in change(),
    ) {
        let whole = verdict_on_p1(&members, None);
        prop_assert_eq!((whole.exit_code, whole.violations), (EXIT_OK, Vec::new()));

        let changed = verdict_on_p1(&members, Some(&change));
        prop_assert_eq!(changed.exit_code, EXIT_VERIFY_FAILURE);
        prop_assert_eq!(changed.refusal_code.as_deref(), Some(REFUSAL_SCOPE_DIVERGENCE));
        let kind = match &change {
            Change::Add(..) => ViolationKind::UnscheduledLocalCrate,
            Change::Remove(_) => ViolationKind::MissingRequiredCrate,
            Change::Workflow(_) => ViolationKind::GithubWorkflowsPathDetected,
        };
        prop_assert!(changed.violations.iter().any(|v| v.kind == kind), "{:?}", changed.violations);
        let in_order = verdict_on_p1(&P1_MEMBERS, Some(&change));
        prop_assert_eq!(changed.violations, in_order.violations);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    /// No frozen control depends on one that ran before it: in any order each gives the result that it has in the suite.
    #[test]
    fn prop_frozen_controls_give_the_same_results_in_any_order(
        order in Just(FROZEN_CONTROL_IDS.to_vec()).prop_shuffle(),
    ) {
        let (controls, staging) = (controls_dir(), isolated_tempdir());
        let suite = run_all_frozen_controls_with_staging(&controls, Some(staging.path())).expect("suite");
        for id in order {
            let baseline = (id != "P1").then_some(suite.p1_manifest_digest);
            let alone = run_frozen_control_with_staging(&controls, id, baseline, Some(staging.path()))
                .expect("control");
            let listed = suite.executions.iter().find(|each| each.control_id == id).expect("listed");
            prop_assert_eq!(&alone.result, &listed.result);
        }
    }
}

#[test]
fn scope_toml_refuses_unknown_field() {
    let raw = r#"
milestone = "M0"
edition = "2026.11.29-m0"
approved_change = "ADR-SCOPE-02"
required_exit_stages = []
verbs = []
unexpected_extra_key = true
packages = []
"#;
    let errs = parse_and_validate_scope(raw).expect_err("unknown field must be refused");
    assert!(
        errs.iter()
            .any(|v| v.kind == ViolationKind::InvalidScopeSchema)
    );
}

#[test]
fn scope_toml_refuses_duplicate_package() {
    let raw = r#"
milestone = "M0"
edition = "2026.11.29-m0"
approved_change = "ADR-SCOPE-02"
required_exit_stages = []
verbs = []

[[packages]]
name = "fquarry-wire"
closure = "main"
unlock_milestone = "M0"
counted = true
owner = "WP-02"
consumer = "all"
required_evidence = "GATE-SCOPE-01"

[[packages]]
name = "fquarry-wire"
closure = "main"
unlock_milestone = "M0"
counted = true
owner = "WP-02"
consumer = "all"
required_evidence = "GATE-SCOPE-01"
"#;
    let errs = parse_and_validate_scope(raw).expect_err("duplicate package must be refused");
    assert!(
        errs.iter()
            .any(|v| v.kind == ViolationKind::InvalidScopeSchema)
    );
}

#[test]
fn scope_toml_refuses_package_outside_atlas() {
    let raw = r#"
milestone = "M0"
edition = "2026.11.29-m0"
approved_change = "ADR-SCOPE-02"
required_exit_stages = []
verbs = []

[[packages]]
name = "fquarry-unlisted-crate"
closure = "main"
unlock_milestone = "M0"
counted = true
owner = "WP-99"
consumer = "none"
required_evidence = "NONE"
"#;
    let errs = parse_and_validate_scope(raw).expect_err("non-atlas package must be refused");
    assert!(
        errs.iter()
            .any(|v| v.kind == ViolationKind::UnscheduledLocalCrate)
    );
}

#[test]
fn scope_toml_refuses_milestone_outside_m0_to_m4() {
    let raw = r#"
milestone = "M5"
edition = "2026.11.29-m5"
approved_change = "ADR-SCOPE-02"
required_exit_stages = []
verbs = []
packages = []
"#;
    let errs = parse_and_validate_scope(raw).expect_err("milestone M5 must be refused");
    assert!(
        errs.iter()
            .any(|v| v.kind == ViolationKind::InvalidScopeSchema)
    );
}

#[test]
fn exact_membership_m0_counts_7_main_excluding_xtask_and_2_ingest() {
    let p1_scope_text = fs::read_to_string(controls_dir().join("P1/tree/registries/scope.toml"))
        .expect("read P1 scope.toml");
    let scope = parse_and_validate_scope(&p1_scope_text).expect("P1 scope valid");

    let mut present = BTreeMap::new();
    present.insert(
        ClosureId::Main,
        vec![
            "fquarry-wire".to_string(),
            "fquarry-core".to_string(),
            "fquarry-ledger".to_string(),
            "fquarry-runtime".to_string(),
            "fquarry-sealer".to_string(),
            "fquarry-verify".to_string(),
            "fquarry-cli".to_string(),
            "xtask".to_string(),
        ],
    );
    present.insert(
        ClosureId::Ingest,
        vec!["fquarry-mirror".to_string(), "fquarry-ingest".to_string()],
    );
    present.insert(ClosureId::Oracle, vec!["fquarry-oracles".to_string()]);

    let mut stage_keys = BTreeSet::new();
    for d in &scope.required_exit_stages {
        stage_keys.insert(*d);
    }

    let mut violations = Vec::new();
    validate_membership(
        &scope,
        &present,
        Some(Milestone::M0),
        Some(&stage_keys),
        &mut violations,
    );
    assert!(
        violations.is_empty(),
        "expected clean M0 exact membership: {violations:?}"
    );
}

#[test]
fn exact_membership_m0_refuses_empty_required_exit_stages() {
    let p1_scope_text = fs::read_to_string(controls_dir().join("P1/tree/registries/scope.toml"))
        .expect("read P1 scope.toml");
    let mut scope = parse_and_validate_scope(&p1_scope_text).expect("P1 scope valid");
    scope.required_exit_stages.clear();

    let mut present = BTreeMap::new();
    present.insert(
        ClosureId::Main,
        vec![
            "fquarry-wire".to_string(),
            "fquarry-core".to_string(),
            "fquarry-ledger".to_string(),
            "fquarry-runtime".to_string(),
            "fquarry-sealer".to_string(),
            "fquarry-verify".to_string(),
            "fquarry-cli".to_string(),
            "xtask".to_string(),
        ],
    );
    present.insert(
        ClosureId::Ingest,
        vec!["fquarry-mirror".to_string(), "fquarry-ingest".to_string()],
    );
    present.insert(ClosureId::Oracle, vec!["fquarry-oracles".to_string()]);

    let mut violations = Vec::new();
    validate_membership(&scope, &present, Some(Milestone::M0), None, &mut violations);
    assert!(
        violations
            .iter()
            .any(|v| v.kind == ViolationKind::MissingRequiredExitStages)
    );
}

#[test]
fn exact_membership_m0_refuses_missing_stage_registry_row() {
    let p1_scope_text = fs::read_to_string(controls_dir().join("P1/tree/registries/scope.toml"))
        .expect("read P1 scope.toml");
    let scope = parse_and_validate_scope(&p1_scope_text).expect("P1 scope valid");

    let mut present = BTreeMap::new();
    present.insert(
        ClosureId::Main,
        vec![
            "fquarry-wire".to_string(),
            "fquarry-core".to_string(),
            "fquarry-ledger".to_string(),
            "fquarry-runtime".to_string(),
            "fquarry-sealer".to_string(),
            "fquarry-verify".to_string(),
            "fquarry-cli".to_string(),
            "xtask".to_string(),
        ],
    );
    present.insert(
        ClosureId::Ingest,
        vec!["fquarry-mirror".to_string(), "fquarry-ingest".to_string()],
    );
    present.insert(ClosureId::Oracle, vec!["fquarry-oracles".to_string()]);

    let mut stage_keys: BTreeSet<Digest> = scope.required_exit_stages.iter().copied().collect();
    stage_keys.insert(
        Digest::parse_hex("3333333333333333333333333333333333333333333333333333333333333333")
            .expect("valid digest"),
    );

    let mut violations = Vec::new();
    validate_membership(
        &scope,
        &present,
        Some(Milestone::M0),
        Some(&stage_keys),
        &mut violations,
    );
    assert!(
        violations
            .iter()
            .any(|v| v.kind == ViolationKind::MissingRequiredExitStages)
    );
}

#[test]
fn exact_membership_m1_ceiling_accepts_12_and_refuses_13th_main_crate() {
    let n1_scope_text = fs::read_to_string(controls_dir().join("N1/tree/registries/scope.toml"))
        .expect("read N1 M1 scope.toml");
    let scope = parse_and_validate_scope(&n1_scope_text).expect("M1 scope valid");

    let mut present = BTreeMap::new();
    let main_12 = vec![
        "fquarry-wire".to_string(),
        "fquarry-core".to_string(),
        "fquarry-ledger".to_string(),
        "fquarry-runtime".to_string(),
        "fquarry-sealer".to_string(),
        "fquarry-verify".to_string(),
        "fquarry-cli".to_string(),
        "fquarry-materials".to_string(),
        "fquarry-plant".to_string(),
        "fquarry-tally".to_string(),
        "fquarry-market".to_string(),
        "fquarry-gym".to_string(),
        "xtask".to_string(),
    ];
    present.insert(ClosureId::Main, main_12.clone());
    present.insert(
        ClosureId::Ingest,
        vec!["fquarry-mirror".to_string(), "fquarry-ingest".to_string()],
    );
    present.insert(ClosureId::Oracle, vec!["fquarry-oracles".to_string()]);

    let mut violations = Vec::new();
    validate_membership(&scope, &present, Some(Milestone::M1), None, &mut violations);
    assert!(
        violations.is_empty(),
        "12 main + xtask must pass M1: {violations:?}"
    );

    // Add 13th counted main member.
    let mut main_13 = main_12;
    main_13.push("fquarry-logistics".to_string());
    present.insert(ClosureId::Main, main_13);

    let mut violations_13 = Vec::new();
    validate_membership(
        &scope,
        &present,
        Some(Milestone::M1),
        None,
        &mut violations_13,
    );
    assert!(
        violations_13
            .iter()
            .any(|v| v.kind == ViolationKind::UnscheduledLocalCrate)
    );
    assert!(
        violations_13
            .iter()
            .any(|v| v.kind == ViolationKind::CrateCeilingExceeded)
    );
}

#[test]
fn bootstrap_mode_refuses_unscheduled_8th_main_crate_at_m0() {
    let p1_scope_text = fs::read_to_string(controls_dir().join("P1/tree/registries/scope.toml"))
        .expect("read P1 scope.toml");
    let scope = parse_and_validate_scope(&p1_scope_text).expect("P1 scope valid");

    let mut present = BTreeMap::new();
    present.insert(
        ClosureId::Main,
        vec![
            "fquarry-wire".to_string(),
            "fquarry-core".to_string(),
            "fquarry-ledger".to_string(),
            "fquarry-runtime".to_string(),
            "fquarry-sealer".to_string(),
            "fquarry-verify".to_string(),
            "fquarry-cli".to_string(),
            "fquarry-materials".to_string(),
            "xtask".to_string(),
        ],
    );

    let mut violations = Vec::new();
    validate_membership(&scope, &present, None, None, &mut violations);
    assert!(
        violations
            .iter()
            .any(|v| v.kind == ViolationKind::UnscheduledLocalCrate)
    );
    assert!(
        violations
            .iter()
            .any(|v| v.kind == ViolationKind::CrateCeilingExceeded)
    );
}

#[test]
fn edge_classification_refuses_inv_sub_1_fa_frankensim_and_fsqlite_in_main() {
    for banned in [
        "franken_accounting",
        "fa",
        "frankensim",
        "fsqlite",
        "fsqlite-core",
    ] {
        let dep = ResolvedDependency {
            crate_name: banned.to_string(),
            section: "dependencies".to_string(),
            default_features: true,
            features: vec![],
        };
        let v = classify_dependency_edge("fquarry-ledger", ClosureId::Main, &dep)
            .unwrap_or_else(|| panic!("expected INV-SUB-1 violation for `{banned}` in main"));
        assert_eq!(v.kind, ViolationKind::ForbiddenDependencyEdge);
    }

    // fsqlite IS permitted in ingest closure.
    let fsqlite_dep = ResolvedDependency {
        crate_name: "fsqlite".to_string(),
        section: "dependencies".to_string(),
        default_features: true,
        features: vec![],
    };
    assert!(classify_dependency_edge("fquarry-ingest", ClosureId::Ingest, &fsqlite_dep).is_none());
}

#[test]
fn edge_classification_refuses_wire_to_core_or_runtime_and_back_edges() {
    for target in ["fquarry-core", "fquarry-runtime", "fquarry-ledger"] {
        let dep = ResolvedDependency {
            crate_name: target.to_string(),
            section: "dependencies".to_string(),
            default_features: true,
            features: vec![],
        };
        let v = classify_dependency_edge("fquarry-wire", ClosureId::Main, &dep)
            .expect("wire cannot depend on core/runtime/ledger");
        assert_eq!(v.kind, ViolationKind::ForbiddenDependencyEdge);
    }

    // Back-edges: core -> ledger, ledger -> runtime, runtime -> cli, core -> cli.
    for (from, to) in [
        ("fquarry-core", "fquarry-ledger"),
        ("fquarry-ledger", "fquarry-runtime"),
        ("fquarry-runtime", "fquarry-cli"),
        ("fquarry-core", "fquarry-cli"),
        ("fquarry-ledger", "asupersync"),
    ] {
        let dep = ResolvedDependency {
            crate_name: to.to_string(),
            section: "dependencies".to_string(),
            default_features: false,
            features: vec![],
        };
        let v = classify_dependency_edge(from, ClosureId::Main, &dep)
            .unwrap_or_else(|| panic!("expected forbidden edge `{from}` -> `{to}`"));
        assert_eq!(v.kind, ViolationKind::ForbiddenDependencyEdge);
    }

    // Forward edge `fquarry-cli -> fquarry-runtime` is permitted.
    let ok_dep = ResolvedDependency {
        crate_name: "fquarry-runtime".to_string(),
        section: "dependencies".to_string(),
        default_features: true,
        features: vec![],
    };
    assert!(classify_dependency_edge("fquarry-cli", ClosureId::Main, &ok_dep).is_none());
}

#[test]
fn clean_build_manifest_captures_all_input_classes_and_build_scripts_proc_macros() {
    let tmp = isolated_tempdir();
    copy_dir_all(&controls_dir().join("P1/tree"), tmp.path());

    // Add a real build script to fquarry-core and mark fquarry-verify as a proc-macro crate for test.
    fs::write(
        tmp.path().join("crates/fquarry-core/build.rs"),
        "fn main() { println!(\"cargo:rerun-if-changed=build.rs\"); }\n",
    )
    .expect("write build.rs");
    fs::write(
        tmp.path().join("crates/fquarry-verify/Cargo.toml"),
        "[package]\nname = \"fquarry-verify\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\nproc-macro = true\n\n[dependencies]\nfquarry-wire = { path = \"../fquarry-wire\" }\n",
    )
    .expect("write proc-macro manifest");
    fs::create_dir_all(tmp.path().join("crates/fquarry-verify/src")).expect("mkdir src");
    fs::write(
        tmp.path().join("crates/fquarry-verify/src/lib.rs"),
        "pub fn marker() -> u32 { 1 }\n",
    )
    .expect("write proc-macro src");

    let mut opts = ScopeCheckOptions::bootstrap(tmp.path().to_path_buf(), clean_allowlisted_env());
    opts.exact_milestone = Some(Milestone::M0);
    opts.strict_env_allowlist = true;

    let report = run_scope_check(&opts);
    assert_eq!(
        report.exit_code, EXIT_OK,
        "violations: {:?}",
        report.violations
    );
    let manifest = report.evidence.expect("evidence").build_manifest;

    assert!(
        manifest
            .generated_sources
            .iter()
            .any(|p| p.path == "generated/verbs_table.rs")
    );
    assert!(
        manifest
            .build_scripts_and_proc_macros
            .iter()
            .any(|p| p.path == "crates/fquarry-core/build.rs")
    );
    assert!(
        manifest
            .build_scripts_and_proc_macros
            .iter()
            .any(|p| p.path == "crates/fquarry-verify/src/lib.rs")
    );
    assert!(!manifest.allowlisted_env.is_empty());
    assert_eq!(manifest.toolchain.channel, "1.100.0");
    assert_eq!(manifest.runner.clean_input_manifest, None);
}

#[test]
fn runner_identity_accepts_rch_and_dsr_and_refuses_github_or_unknown() {
    let clean_env = clean_allowlisted_env();

    let mut v_rch = Vec::new();
    assert_eq!(
        validate_runner_identity("RchWorker", "rch-worker-01", &clean_env, &mut v_rch),
        Some(RunnerKind::RchWorker)
    );
    assert!(v_rch.is_empty());

    let mut v_dsr = Vec::new();
    assert_eq!(
        validate_runner_identity("DsrHost", "dsr-release-01", &clean_env, &mut v_dsr),
        Some(RunnerKind::DsrHost)
    );
    assert!(v_dsr.is_empty());

    let mut v_bad_kind = Vec::new();
    assert_eq!(
        validate_runner_identity(
            "github-actions",
            "ubuntu-latest",
            &clean_env,
            &mut v_bad_kind
        ),
        None
    );
    assert!(
        v_bad_kind
            .iter()
            .any(|v| v.kind == ViolationKind::InvalidRunnerIdentity)
    );

    let mut ci_env = clean_env;
    ci_env.insert("GITHUB_ACTIONS".to_string(), "true".to_string());
    let mut v_ci = Vec::new();
    let _ = validate_runner_identity("RchWorker", "rch-worker-01", &ci_env, &mut v_ci);
    assert!(
        v_ci.iter()
            .any(|v| v.kind == ViolationKind::InvalidRunnerIdentity)
    );
}

#[test]
fn github_workflows_detected_at_root_and_nested_depths() {
    let tmp = isolated_tempdir();
    let nested = tmp.path().join("sub/deep/.github/workflows");
    fs::create_dir_all(&nested).expect("mkdir nested workflows");
    fs::write(nested.join("ci.yml"), "name: bad\n").expect("write nested ci.yml");

    let found = find_github_workflows_paths(tmp.path());
    assert_eq!(found, vec!["sub/deep/.github/workflows".to_string()]);
}

#[test]
fn independence_claim_rejects_uid_only_implementation_and_empirical() {
    let source = Digest::of_bytes(b"producer-src");
    let ctx = IndependenceContext {
        producer_uid: 1000,
        verifier_uid: 2001,
        uid_only_rerun: true,
        producer_source_digest: Some(source),
        oracle_uses_producer_code: false,
        observation_from_sut: false,
        observation_synthetic: false,
        claims: vec![
            IndependenceClaim::Custody {
                principal: PrincipalId("uid:2001".to_string()),
                storage: StorageRef("cas://verify".to_string()),
            },
            IndependenceClaim::Implementation {
                oracle: OracleRef("oracle".to_string()),
                derivation: Digest::of_bytes(b"independent"),
            },
            IndependenceClaim::EmpiricalMeasurement {
                observation: ObservationRef("obs-1".to_string()),
            },
        ],
    };
    let mut violations = Vec::new();
    validate_independence_claims(&ctx, &mut violations);
    assert_eq!(violations.len(), 2);
    assert!(
        violations
            .iter()
            .all(|v| v.kind == ViolationKind::InvalidIndependenceClaim)
    );
}

#[test]
fn boundary_oracle_accepts_exact_and_catches_defective_helpers() {
    let good = vec![
        BoundaryOracleCase::WetToDrySplit {
            case_id: "good-wet-dry".to_string(),
            wet_mass_quanta: 2500,
            moisture_num: 4,
            moisture_den: 100,
            reported_dry_quanta: 2400,
            reported_water_quanta: 100,
        },
        BoundaryOracleCase::ShortTonToMetricTonne {
            case_id: "good-st-t".to_string(),
            short_tons_num: 1,
            short_tons_den: 1,
            reported_tonnes_num: 45_359_237,
            reported_tonnes_den: 50_000_000,
        },
    ];
    let mut v_good = Vec::new();
    evaluate_boundary_oracle_cases(&good, &mut v_good);
    assert!(v_good.is_empty());

    let bad = vec![BoundaryOracleCase::WetToDrySplit {
        case_id: "bad-wet-dry".to_string(),
        wet_mass_quanta: 2500,
        moisture_num: 4,
        moisture_den: 100,
        reported_dry_quanta: 2404,
        reported_water_quanta: 96,
    }];
    let mut v_bad = Vec::new();
    evaluate_boundary_oracle_cases(&bad, &mut v_bad);
    assert_eq!(v_bad.len(), 1);
    assert_eq!(
        v_bad[0].kind,
        ViolationKind::DefectiveSharedHelperCaughtByOracle
    );
}

#[test]
fn remedy_parser_accepts_valid_and_rejects_malformed_or_unavailable() {
    let mut verbs = BTreeMap::new();
    verbs.insert(
        "doctor".to_string(),
        VerbEntry {
            id: "doctor".to_string(),
            command: "doctor".to_string(),
            unlock_milestone: Milestone::M0,
            active: true,
            owner: "WP-07".to_string(),
            proof: "GATE-SURF-01".to_string(),
            flags: vec!["--json".to_string()],
            aliases: vec![],
            summary: None,
            binary: None,
            worlds: vec![],
            handler_available: None,
            effects: vec![],
            input_schema: None,
            output_schema: None,
            options: vec![],
            positionals: None,
            mutually_exclusive: vec![],
            examples: vec![],
        },
    );

    assert!(parse_and_validate_remedy("fquarry doctor --json", &verbs).is_ok());
    assert!(parse_and_validate_remedy("fquarry doctor --unknown", &verbs).is_err());
    assert!(parse_and_validate_remedy("fquarry doctor \"unclosed", &verbs).is_err());
    assert!(parse_and_validate_remedy("fquarry doctor --json; rm -rf /", &verbs).is_err());
    assert!(parse_and_validate_remedy("fquarry plant optimize", &verbs).is_err());
}

#[test]
fn n9_and_n10_fail_closed_without_p1_manifest_digest_and_pass_with_p1_baseline() {
    let dir = controls_dir();
    let staging = isolated_tempdir();
    let p1 = run_frozen_control_with_staging(&dir, "P1", None, Some(staging.path()))
        .expect("run P1 baseline");

    for cid in ["N9", "N10"] {
        // Planted negative: omitting P1 baseline digest must fail closed, never pass.
        let without_p1 = run_frozen_control_with_staging(&dir, cid, None, Some(staging.path()))
            .unwrap_or_else(|e| panic!("run {cid} without P1 digest: {e}"));
        assert_eq!(without_p1.manifest_digest_changed_from_p1, None);
        assert!(
            !without_p1.result.passed,
            "{cid} must fail closed when p1_manifest_digest is omitted"
        );

        // Positive contrast: supplying P1 baseline confirms refusal + manifest delta.
        let with_p1 = run_frozen_control_with_staging(
            &dir,
            cid,
            Some(p1.build_manifest_digest),
            Some(staging.path()),
        )
        .unwrap_or_else(|e| panic!("run {cid} with P1 digest: {e}"));
        assert_eq!(with_p1.manifest_digest_changed_from_p1, Some(true));
        assert!(with_p1.result.passed, "{cid} should pass with P1 baseline");

        // Unchanged digest contrast: matching baseline digest fails closed.
        let unchanged = run_frozen_control_with_staging(
            &dir,
            cid,
            Some(with_p1.build_manifest_digest),
            Some(staging.path()),
        )
        .unwrap_or_else(|e| panic!("run {cid} with unchanged digest: {e}"));
        assert_eq!(unchanged.manifest_digest_changed_from_p1, Some(false));
        assert!(
            !unchanged.result.passed,
            "{cid} must fail closed when manifest digest equals baseline"
        );
    }
}

#[test]
fn scope_check_refuses_missing_runner_identity_without_fabricating_placeholder() {
    let opts = ScopeCheckOptions::bootstrap(repo_root(), BTreeMap::new());
    assert!(
        opts.runner_kind_raw.is_empty(),
        "unset FQUARRY_RUNNER_KIND must not fabricate placeholder kind, got: `{}`",
        opts.runner_kind_raw
    );
    assert!(
        opts.runner_host.is_empty(),
        "unset FQUARRY_RUNNER_HOST must not fabricate placeholder host, got: `{}`",
        opts.runner_host
    );

    let report = run_scope_check(&opts);
    assert_eq!(report.exit_code, EXIT_VERIFY_FAILURE);
    assert_eq!(
        report.refusal_code.as_deref(),
        Some(REFUSAL_SCOPE_DIVERGENCE)
    );
    assert!(
        report
            .violations
            .iter()
            .any(|v| v.kind == ViolationKind::InvalidRunnerIdentity),
        "missing runner identity must fail with InvalidRunnerIdentity, got: {:?}",
        report.violations
    );
    assert!(
        report.evidence.is_none(),
        "must never emit ScopeCheckEvidence carrying a fabricated RunnerReceipt"
    );
}

#[test]
fn production_verb_registry_metadata_remains_in_scope_inventory() {
    let registry: xtask::scope::VerbsRegistryFixture =
        toml::from_str(include_str!("../../../registries/verbs.toml"))
            .expect("production registry parses under scope contract");
    assert_eq!(registry.schema.as_deref(), Some("fquarry.verbs.v1"));
    let claim = registry
        .verbs
        .iter()
        .find(|verb| verb.id == "claim.explain")
        .expect("claim explain row");
    assert_eq!(claim.aliases, vec!["claim why"]);
    assert!(claim.options.iter().any(|option| option.name == "input"));
    assert_eq!(
        claim.positionals.as_ref().unwrap().bind_option.as_deref(),
        Some("ref")
    );
    let mut verbs = BTreeMap::new();
    verbs.insert(claim.id.clone(), claim.clone());
    assert!(
        parse_and_validate_remedy("fquarry claim explain --ref example --show-flip", &verbs)
            .is_ok()
    );
    let unknown = include_str!("../../../registries/verbs.toml").replacen(
        "handler_available =",
        "invented_metadata =",
        1,
    );
    assert!(toml::from_str::<xtask::scope::VerbsRegistryFixture>(&unknown).is_err());
}
