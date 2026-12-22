#![forbid(unsafe_code)]
//! Property tests for BD-001.01: `CleanBuildManifest` purity/sensitivity and
//! milestone package membership invariants over synthetic workspaces (`1..=16` packages)
//! and random environment maps.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use tempfile::TempDir;

use xtask::canonical::canonical_json_digest;
use xtask::scope::{
    ALLOWLISTED_BUILD_ENV_VARS, CRATE_ATLAS, ClosureId, EXIT_OK, EXIT_VERIFY_FAILURE, Milestone,
    REFUSAL_SCOPE_DIVERGENCE, ScopeCheckOptions, ViolationKind, parse_and_validate_scope,
    run_scope_check, validate_membership,
};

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
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&base).expect("create CARGO_TARGET_TMPDIR");
    // Cargo's own folder lies inside the repository when the target directory does.
    let base = match fs::canonicalize(&base) {
        Ok(canon) if !canon.starts_with(&canon_root) => canon,
        _ => std::env::temp_dir(),
    };
    let dir = tempfile::tempdir_in(&base).expect("tempdir outside the repository");
    let canon_dir = fs::canonicalize(dir.path()).unwrap_or_else(|_| dir.path().to_path_buf());
    assert!(
        !canon_dir.starts_with(&canon_root),
        "isolated tempdir `{}` must not live under repo root `{}`",
        canon_dir.display(),
        canon_root.display(),
    );
    dir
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

fn base_allowlisted_env() -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("TZ".to_string(), "UTC".to_string());
    env.insert("LC_ALL".to_string(), "C".to_string());
    env.insert("FQUARRY_RUNNER_KIND".to_string(), "RchWorker".to_string());
    env.insert("FQUARRY_RUNNER_HOST".to_string(), "rch-prop-01".to_string());
    env.insert(
        "FQUARRY_TARGET".to_string(),
        "aarch64-apple-darwin".to_string(),
    );
    env
}

fn atlas_or_random_crate_name() -> impl Strategy<Value = String> {
    let atlas_names: Vec<String> = CRATE_ATLAS.iter().map(|e| e.name.to_string()).collect();
    prop_oneof![
        proptest::sample::select(atlas_names),
        "[a-z]{3,8}-[a-z]{3,8}".prop_map(|s| format!("fquarry-rand-{s}")),
    ]
}

fn random_non_allowlisted_env_key() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("RUSTFLAGS".to_string()),
        Just("CARGO_ENCODED_RUSTFLAGS".to_string()),
        Just("CC".to_string()),
        Just("CFLAGS".to_string()),
        Just("FQUARRY_AMBIENT_INJECT".to_string()),
        "[A-Z]{3,10}_[A-Z]{3,8}".prop_filter("must not collide with allowlist", |k| {
            !ALLOWLISTED_BUILD_ENV_VARS.contains(&k.as_str())
        }),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// `CleanBuildManifest` is a pure deterministic function of its inputs: identical inputs
    /// give identical digests, and changing any one input class (generated source, build script,
    /// proc macro, lock checksum, feature, or allowlisted env value) strictly changes the digest.
    #[test]
    fn prop_clean_build_manifest_is_pure_and_sensitive_to_every_input_class(
        mutation_salt in "[a-z0-9]{4,16}",
        tz_alt in prop_oneof![Just("America/New_York"), Just("Europe/London"), Just("Asia/Tokyo")],
    ) {
        let tmp = isolated_tempdir();
        copy_dir_all(&controls_dir().join("P1/tree"), tmp.path());

        // Add baseline build script and proc-macro crate so all 6 input classes exist in baseline.
        fs::write(
            tmp.path().join("crates/fquarry-core/build.rs"),
            "fn main() {}\n",
        ).expect("write build.rs");
        fs::write(
            tmp.path().join("crates/fquarry-verify/Cargo.toml"),
            "[package]\nname = \"fquarry-verify\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\nproc-macro = true\n\n[dependencies]\nfquarry-wire = { path = \"../fquarry-wire\" }\n",
        ).expect("write proc-macro manifest");
        fs::create_dir_all(tmp.path().join("crates/fquarry-verify/src")).expect("mkdir src");
        fs::write(
            tmp.path().join("crates/fquarry-verify/src/lib.rs"),
            "pub fn base_macro() -> u32 { 0 }\n",
        ).expect("write proc-macro src");

        let env = base_allowlisted_env();
        let make_opts = |env_map: BTreeMap<String, String>| {
            let mut opts = ScopeCheckOptions::bootstrap(tmp.path().to_path_buf(), env_map);
            opts.exact_milestone = Some(Milestone::M0);
            opts.strict_env_allowlist = true;
            opts
        };

        // Purity: two independent captures on identical inputs yield identical manifest digest.
        let r1 = run_scope_check(&make_opts(env.clone()));
        let r2 = run_scope_check(&make_opts(env.clone()));
        prop_assert_eq!(r1.exit_code, EXIT_OK);
        let d1 = canonical_json_digest(&r1.evidence.as_ref().expect("ev1").build_manifest)
            .expect("digest 1");
        let d2 = canonical_json_digest(&r2.evidence.as_ref().expect("ev2").build_manifest)
            .expect("digest 2");
        prop_assert_eq!(d1, d2);

        // 1) Mutate allowlisted env value -> manifest digest changes.
        let mut env_alt = env.clone();
        env_alt.insert("TZ".to_string(), tz_alt.to_string());
        let r_env = run_scope_check(&make_opts(env_alt));
        let d_env = canonical_json_digest(&r_env.evidence.as_ref().expect("ev").build_manifest)
            .expect("digest env");
        prop_assert_ne!(d1, d_env);

        // 2) Mutate generated source -> manifest digest changes.
        let gen_path = tmp.path().join("generated/verbs_table.rs");
        let gen_orig = fs::read(&gen_path).expect("read gen");
        fs::write(&gen_path, format!("// mutated {mutation_salt}\n")).expect("write gen");
        let r_gen = run_scope_check(&make_opts(env.clone()));
        let d_gen = canonical_json_digest(&r_gen.evidence.as_ref().expect("ev").build_manifest)
            .expect("digest gen");
        prop_assert_ne!(d1, d_gen);
        fs::write(&gen_path, gen_orig).expect("restore gen");

        // 3) Mutate build script -> manifest digest changes.
        let bs_path = tmp.path().join("crates/fquarry-core/build.rs");
        let bs_orig = fs::read(&bs_path).expect("read bs");
        fs::write(&bs_path, format!("fn main() {{ let _ = \"{mutation_salt}\"; }}\n"))
            .expect("write bs");
        let r_bs = run_scope_check(&make_opts(env.clone()));
        let d_bs = canonical_json_digest(&r_bs.evidence.as_ref().expect("ev").build_manifest)
            .expect("digest bs");
        prop_assert_ne!(d1, d_bs);
        fs::write(&bs_path, bs_orig).expect("restore bs");

        // 4) Mutate proc-macro source -> manifest digest changes.
        let pm_path = tmp.path().join("crates/fquarry-verify/src/lib.rs");
        let pm_orig = fs::read(&pm_path).expect("read pm");
        fs::write(&pm_path, format!("pub fn base_macro() -> &'static str {{ \"{mutation_salt}\" }}\n"))
            .expect("write pm");
        let r_pm = run_scope_check(&make_opts(env.clone()));
        let d_pm = canonical_json_digest(&r_pm.evidence.as_ref().expect("ev").build_manifest)
            .expect("digest pm");
        prop_assert_ne!(d1, d_pm);
        fs::write(&pm_path, pm_orig).expect("restore pm");

        // 5) Mutate Cargo.lock -> manifest digest changes.
        let lock_path = tmp.path().join("Cargo.lock");
        let lock_orig = fs::read(&lock_path).expect("read lock");
        fs::write(&lock_path, format!("# lock {mutation_salt}\nversion = 4\n"))
            .expect("write lock");
        let r_lock = run_scope_check(&make_opts(env.clone()));
        let d_lock = canonical_json_digest(&r_lock.evidence.as_ref().expect("ev").build_manifest)
            .expect("digest lock");
        prop_assert_ne!(d1, d_lock);
        fs::write(&lock_path, lock_orig).expect("restore lock");

        // 6) Mutate feature declaration -> manifest digest changes.
        let feat_path = tmp.path().join("crates/fquarry-core/Cargo.toml");
        let feat_orig = fs::read(&feat_path).expect("read feat");
        fs::write(
            &feat_path,
            format!(
                "[package]\nname = \"fquarry-core\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\nfeat_{mutation_salt} = []\n\n[dependencies]\nfquarry-wire = {{ path = \"../fquarry-wire\" }}\n"
            ),
        ).expect("write feat");
        let r_feat = run_scope_check(&make_opts(env));
        let d_feat = canonical_json_digest(&r_feat.evidence.as_ref().expect("ev").build_manifest)
            .expect("digest feat");
        prop_assert_ne!(d1, d_feat);
        fs::write(&feat_path, feat_orig).expect("restore feat");
    }

    /// Any non-allowlisted environment variable in a random env map never enters a successful
    /// build silently: `run_scope_check` refuses with `FQUARRY-REF-534`, exit 8.
    #[test]
    fn prop_non_allowlisted_env_never_enters_successful_build_silently(
        bad_key in random_non_allowlisted_env_key(),
        bad_val in "[a-zA-Z0-9_=-]{1,24}",
    ) {
        let mut env = base_allowlisted_env();
        env.insert(bad_key, bad_val);

        let mut opts = ScopeCheckOptions::bootstrap(controls_dir().join("P1/tree"), env);
        opts.exact_milestone = Some(Milestone::M0);
        opts.strict_env_allowlist = true;

        let report = run_scope_check(&opts);
        prop_assert_eq!(report.exit_code, EXIT_VERIFY_FAILURE);
        prop_assert_eq!(report.refusal_code.as_deref(), Some(REFUSAL_SCOPE_DIVERGENCE));
        prop_assert!(
            report
                .violations
                .iter()
                .any(|v| v.kind == ViolationKind::AmbientEnvBuildInput)
        );
    }

    /// Over synthetic workspace manifests of 1..=16 packages drawn from the atlas plus random names,
    /// adding any package outside the milestone scope makes `validate_membership` fail.
    #[test]
    fn prop_adding_unscheduled_package_fails_scope_check(
        synthetic_pkgs in prop::collection::vec(atlas_or_random_crate_name(), 1..=16),
    ) {
        let p1_scope_text = fs::read_to_string(
            controls_dir().join("P1/tree/registries/scope.toml"),
        )
        .expect("read P1 scope.toml");
        let scope = parse_and_validate_scope(&p1_scope_text).expect("valid M0 scope");

        let allowed_main: BTreeSet<&str> = scope
            .packages
            .iter()
            .filter(|p| p.closure == ClosureId::Main)
            .map(|p| p.name.as_str())
            .collect();

        // Deduplicate synthetic names while keeping 1..=16 entries.
        let deduped: Vec<String> = synthetic_pkgs
            .into_iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        let has_unscheduled = deduped.iter().any(|n| !allowed_main.contains(n.as_str()));

        let mut present = BTreeMap::new();
        present.insert(ClosureId::Main, deduped);

        let mut violations = Vec::new();
        validate_membership(&scope, &present, None, None, &mut violations);

        if has_unscheduled {
            prop_assert!(
                violations
                    .iter()
                    .any(|v| v.kind == ViolationKind::UnscheduledLocalCrate),
                "unscheduled package must be rejected; violations={violations:?}"
            );
        } else {
            prop_assert!(
                violations.is_empty(),
                "pure subset of allowed M0 main packages must pass bootstrap ceiling: {violations:?}"
            );
        }
    }

    /// In `--milestone` exact mode, removing any required package from a complete M0 or M1
    /// workspace causes `validate_membership` to fail with `MissingRequiredCrate`.
    #[test]
    fn prop_exact_milestone_mode_fails_when_any_required_package_removed(
        use_m1 in any::<bool>(),
        drop_mask in prop::collection::vec(any::<bool>(), 1..=16),
    ) {
        let (milestone, scope_rel) = if use_m1 {
            (Milestone::M1, "N1/tree/registries/scope.toml")
        } else {
            (Milestone::M0, "P1/tree/registries/scope.toml")
        };
        let scope_text = fs::read_to_string(controls_dir().join(scope_rel)).expect("read scope");
        let scope = parse_and_validate_scope(&scope_text).expect("valid scope");

        let mut present: BTreeMap<ClosureId, Vec<String>> = BTreeMap::new();
        let mut dropped_any = false;

        for (idx, pkg) in scope.packages.iter().enumerate() {
            let should_drop = drop_mask.get(idx).copied().unwrap_or(false);
            if should_drop {
                dropped_any = true;
            } else {
                present
                    .entry(pkg.closure)
                    .or_default()
                    .push(pkg.name.clone());
            }
        }

        let mut violations = Vec::new();
        validate_membership(&scope, &present, Some(milestone), None, &mut violations);

        if dropped_any {
            prop_assert!(
                violations
                    .iter()
                    .any(|v| v.kind == ViolationKind::MissingRequiredCrate),
                "missing required package must fail exact {milestone} mode: {violations:?}"
            );
        } else {
            prop_assert!(
                violations.is_empty(),
                "complete exact {milestone} membership must pass: {violations:?}"
            );
        }
    }
}
