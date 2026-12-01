//! Property tests for `xtask::gen_verbs` (`FMT-VERBS-1`, WP-01 / BD-002).
//!
//! Covers BD-002 AC #3 (generator side; CLI parser exit-2 / `FQUARRY-REF-492` property
//! testing over random 1..=64 registries lives in `crates/fquarry-cli/tests/cli_verbs.rs`):
//! 1. Pure determinism across 10 varied `(TZ, LANG, working directory, hash seed)` runs;
//! 2. Permutation invariance of `[[verbs]]` AND `[[aliases]]` row order in `verbs.toml`
//!    (ordered strictly by `VerbId`);
//! 3. Strict milestone gating of verbs, top-level aliases, flags, option values (including
//!    omission of flags whose declared `allowed_values` all exceed the active milestone),
//!    and `ref_flag_aliases` over random valid registries of 1..=64 rows.

use std::collections::BTreeSet;
use std::fs;
use std::process::Command;

use proptest::prelude::*;
use tempfile::TempDir;
use xtask::canonical::Digest;
use xtask::gen_verbs::{
    AliasDecl, BudgetSpec, CapabilityCheckSet, CommandPath, DocsRef, DryRunMode, EffectSurfaceSet,
    FlagSpec, InputOutputSchema, OptionValueSpec, PositionalSpec, ProjectionRule, RefusalSetRef,
    RetryRule, VERBS_SCHEMA_V1, VerbKind, VerbSpec, VerbsRegistryFile, VisibilityScope, WorldMask,
    generate_verbs_module_source, join_verbs_with_scope, parse_and_validate_verbs_registry,
};
use xtask::scope::{Milestone, VerbId, parse_and_validate_scope};

fn arb_milestone() -> impl Strategy<Value = Milestone> {
    prop_oneof![
        Just(Milestone::M0),
        Just(Milestone::M1),
        Just(Milestone::M2),
        Just(Milestone::M3),
        Just(Milestone::M4),
    ]
}

fn next_milestone(ms: Milestone) -> Option<Milestone> {
    match ms {
        Milestone::M0 => Some(Milestone::M1),
        Milestone::M1 => Some(Milestone::M2),
        Milestone::M2 => Some(Milestone::M3),
        Milestone::M3 => Some(Milestone::M4),
        Milestone::M4 => None,
    }
}

fn arb_world_mask() -> impl Strategy<Value = WorldMask> {
    (1u8..=15u8).prop_map(|bits| WorldMask {
        sim: (bits & 1) != 0,
        replay: (bits & 2) != 0,
        shadow: (bits & 4) != 0,
        reality: (bits & 8) != 0,
    })
}

fn arb_token() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9]{1,7}".prop_map(|s| s)
}

#[derive(Clone, Debug)]
struct SyntheticRegistryInput {
    active_milestone: Milestone,
    verbs: Vec<VerbSpec>,
    top_aliases: Vec<AliasDecl>,
    admitted_ids: Vec<VerbId>,
    shuffle_seed: u64,
}

fn arb_synthetic_registry() -> impl Strategy<Value = SyntheticRegistryInput> {
    (
        arb_milestone(),
        1usize..=64usize,
        any::<u64>(),
        prop::collection::vec(
            (
                arb_token(),
                arb_token(),
                0u8..3u8, // 0=no alias, 1=inline alias, 2=top-level alias
                arb_milestone(),
                arb_world_mask(),
                any::<bool>(), // admit_in_scope
                0u8..3u8, // 0=no flags, 1=mixed-milestone enum, 2=all-future enum + future ref alias
            ),
            64..=64,
        ),
    )
        .prop_map(|(active_milestone, count, shuffle_seed, raw_rows)| {
            let mut verbs = Vec::with_capacity(count);
            let mut top_aliases = Vec::new();
            let mut admitted_ids = Vec::new();

            for (i, (noun, act, alias_mode, ms, worlds, admit_in_scope, flag_mode)) in
                raw_rows.into_iter().take(count).enumerate()
            {
                let id = format!("r{i:02}.{noun}.{act}");
                let primary = vec![format!("n{i:02}{noun}"), format!("v{i:02}{act}")];

                let mut inline_aliases = Vec::new();
                if alias_mode == 1 {
                    inline_aliases.push(CommandPath(vec![
                        format!("a{i:02}{noun}"),
                        format!("x{i:02}{act}"),
                    ]));
                } else if alias_mode == 2 {
                    let alias_ms = next_milestone(ms);
                    top_aliases.push(AliasDecl {
                        alias: CommandPath(vec![format!("t{i:02}{noun}"), format!("y{i:02}{act}")]),
                        target_verb: VerbId(id.clone()),
                        binary: "fquarry".to_string(),
                        milestone: alias_ms,
                    });
                }

                if admit_in_scope {
                    admitted_ids.push(VerbId(id.clone()));
                }

                let mut flags = Vec::new();
                let mut positionals = Vec::new();
                if flag_mode == 1 {
                    let mut opts = vec![OptionValueSpec {
                        value: format!("cur{i:02}"),
                        milestone: Some(ms),
                    }];
                    if let Some(future_ms) = next_milestone(ms) {
                        opts.push(OptionValueSpec {
                            value: format!("fut{i:02}"),
                            milestone: Some(future_ms),
                        });
                    }
                    flags.push(FlagSpec {
                        name: format!("--tier-{i:02}"),
                        takes_value: true,
                        repeatable: false,
                        single_valued_ref: false,
                        required: false,
                        milestone: Some(ms),
                        allowed_values: opts,
                    });
                } else if flag_mode == 2
                    && let Some(future_ms) = next_milestone(ms)
                {
                    let fut_flag = format!("--futflag-{i:02}");
                    let fut_enum = format!("--futenum-{i:02}");
                    flags.push(FlagSpec {
                        name: fut_flag.clone(),
                        takes_value: true,
                        repeatable: false,
                        single_valued_ref: true,
                        required: false,
                        milestone: Some(future_ms),
                        allowed_values: Vec::new(),
                    });
                    flags.push(FlagSpec {
                        name: fut_enum.clone(),
                        takes_value: true,
                        repeatable: false,
                        single_valued_ref: true,
                        required: false,
                        milestone: Some(ms),
                        allowed_values: vec![OptionValueSpec {
                            value: format!("onlyfut{i:02}"),
                            milestone: Some(future_ms),
                        }],
                    });
                    positionals.push(PositionalSpec {
                        name: "ref_id".to_string(),
                        required: false,
                        variadic: false,
                        single_valued_ref: true,
                        ref_flag_aliases: vec![fut_flag, fut_enum],
                    });
                }

                verbs.push(VerbSpec {
                    id: VerbId(id),
                    name: CommandPath(primary),
                    binary: "fquarry".to_string(),
                    bare_default: i == 0,
                    milestone: ms,
                    owner: "WP-01/BD-002".to_string(),
                    proof: "GATE-SCOPE-01".to_string(),
                    integration_available: true,
                    aliases: inline_aliases,
                    kind: VerbKind::Query,
                    visibility: VisibilityScope::Public,
                    schemas: InputOutputSchema {
                        input: format!("fquarry.prop.r{i:02}.req.v1"),
                        output: "fquarry.envelope.v1".to_string(),
                        units_basis: "none".to_string(),
                    },
                    worlds,
                    class: None,
                    effects: EffectSurfaceSet {
                        local_storage: false,
                        journal: false,
                        subprocess: false,
                        renderer: true,
                        outbound_sink: false,
                    },
                    caveats: CapabilityCheckSet {
                        requires_mandate: false,
                        requires_scope: vec!["public_read".to_string()],
                        dry_run_mode: DryRunMode::ReadOnly,
                        confirmation_digest_rule: "none".to_string(),
                    },
                    budgets: BudgetSpec {
                        max_encoded_bytes: 65536,
                        timeout_ms: 5000,
                    },
                    retry: RetryRule {
                        class: "fix_input_and_retry".to_string(),
                        identity_field: None,
                    },
                    exits: RefusalSetRef {
                        allowed_exits: vec![0, 2, 4, 8],
                        refusal_codes: vec!["FQUARRY-REF-492".to_string()],
                    },
                    docs: DocsRef {
                        summary: format!("Synthetic verb {i:02}"),
                        next_actions: vec!["fquarry robot-docs tour".to_string()],
                        safe_examples: vec![format!("fquarry n{i:02}{noun} v{i:02}{act}")],
                    },
                    mcp: ProjectionRule {
                        admitted: false,
                        min_milestone: None,
                        tool_name: None,
                    },
                    flags,
                    positionals,
                });
            }

            SyntheticRegistryInput {
                active_milestone,
                verbs,
                top_aliases,
                admitted_ids,
                shuffle_seed,
            }
        })
}

fn scope_toml_for(input: &SyntheticRegistryInput) -> String {
    let verbs_lit: Vec<String> = input
        .admitted_ids
        .iter()
        .map(|v| format!("{:?}", v.0))
        .collect();
    format!(
        r#"milestone = {:?}
edition = "2026.11.30-prop"
approved_change = "ADR-SCOPE-02"
required_exit_stages = []
verbs = [{}]

[[packages]]
name = "fquarry-wire"
closure = "main"
unlock_milestone = "M0"
counted = true
owner = "WP-02/BD-003"
consumer = "main"
required_evidence = "GATE-SURF-02"
"#,
        input.active_milestone.to_string(),
        verbs_lit.join(", ")
    )
}

fn deterministic_permute<T>(items: &mut [T], mut seed: u64) {
    let n = items.len();
    if n <= 1 {
        return;
    }
    for i in (1..n).rev() {
        // SplitMix64 step for deterministic permutation independent of HashMap seed.
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        let j = (z as usize) % (i + 1);
        items.swap(i, j);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn row_permutation_and_varied_contexts_preserve_exact_generated_bytes(
        input in arb_synthetic_registry()
    ) {
        let scope_toml = scope_toml_for(&input);
        let scope = parse_and_validate_scope(&scope_toml).expect("valid synthetic scope");
        let scope_digest = Digest::of_bytes(scope_toml.as_bytes());

        let reg_orig = VerbsRegistryFile {
            schema_version: VERBS_SCHEMA_V1.to_string(),
            edition: "2026.11.30-prop".to_string(),
            verbs: input.verbs.clone(),
            aliases: input.top_aliases.clone(),
        };
        let toml_orig = toml::to_string(&reg_orig).expect("serialize orig verbs");
        let parsed_orig = parse_and_validate_verbs_registry(&toml_orig)
            .expect("generated registry must validate");
        let proj_orig = join_verbs_with_scope(
            &parsed_orig,
            &scope,
            Digest::of_bytes(toml_orig.as_bytes()),
            scope_digest,
        );
        let src_orig = generate_verbs_module_source(&proj_orig);

        // Permute BOTH `[[verbs]]` and `[[aliases]]` row order and re-serialize through TOML.
        let mut permuted_verbs = input.verbs.clone();
        deterministic_permute(&mut permuted_verbs, input.shuffle_seed);
        let mut permuted_aliases = input.top_aliases.clone();
        deterministic_permute(&mut permuted_aliases, input.shuffle_seed ^ 0x55aa_55aa_55aa_55aa);
        let reg_perm = VerbsRegistryFile {
            schema_version: VERBS_SCHEMA_V1.to_string(),
            edition: "2026.11.30-prop".to_string(),
            verbs: permuted_verbs,
            aliases: permuted_aliases,
        };
        let toml_perm = toml::to_string(&reg_perm).expect("serialize permuted verbs");
        let parsed_perm = parse_and_validate_verbs_registry(&toml_perm)
            .expect("permuted registry must validate");
        let proj_perm = join_verbs_with_scope(
            &parsed_perm,
            &scope,
            Digest::of_bytes(toml_perm.as_bytes()),
            scope_digest,
        );
        let src_perm = generate_verbs_module_source(&proj_perm);

        // AC #3: permuting row/alias order changes ZERO generated bytes and preserves effective_version_hash.
        prop_assert_eq!(&src_orig, &src_perm);
        prop_assert_eq!(proj_orig.effective_version_hash, proj_perm.effective_version_hash);

        // Every above-milestone or unadmitted verb, alias, flag, option value, and ref_flag_alias
        // must be absent from executable_verbs and generated Rust source.
        let active_paths: BTreeSet<Vec<String>> = proj_orig
            .executable_verbs
            .iter()
            .flat_map(|v| {
                std::iter::once(v.name.clone()).chain(v.aliases.iter().cloned())
            })
            .collect();

        for verb in &input.verbs {
            let admitted = verb.milestone <= input.active_milestone
                && input.admitted_ids.iter().any(|id| id == &verb.id);
            if !admitted {
                prop_assert!(!active_paths.contains(&verb.name.0));
                let verb_id_needle = format!("id: {:?}", verb.id.0);
                prop_assert!(
                    !src_orig.contains(&verb_id_needle),
                    "generated source still contains unadmitted verb {verb_id_needle}"
                );
                continue;
            }
            prop_assert!(active_paths.contains(&verb.name.0));
            for alias in &verb.aliases {
                prop_assert!(active_paths.contains(&alias.0));
            }
            let joined = proj_orig
                .executable_verbs
                .iter()
                .find(|v| v.id == verb.id.0)
                .expect("admitted verb present in executable_verbs");
            let active_flag_names: BTreeSet<&str> =
                joined.flags.iter().map(|f| f.name.as_str()).collect();
            for flag in &verb.flags {
                let eff_flag_ms = flag.milestone.unwrap_or(verb.milestone);
                let surviving_vals: Vec<&str> = flag
                    .allowed_values
                    .iter()
                    .filter(|opt| opt.milestone.unwrap_or(eff_flag_ms) <= input.active_milestone)
                    .map(|opt| opt.value.as_str())
                    .collect();
                let flag_should_exist = eff_flag_ms <= input.active_milestone
                    && (flag.allowed_values.is_empty() || !surviving_vals.is_empty());
                prop_assert_eq!(active_flag_names.contains(flag.name.as_str()), flag_should_exist);
                if !flag_should_exist {
                    let flag_needle = format!("{:?}", flag.name);
                    prop_assert!(
                        !src_orig.contains(&flag_needle),
                        "generated source still contains inactive flag {flag_needle}"
                    );
                }
                for opt in &flag.allowed_values {
                    if opt.milestone.unwrap_or(eff_flag_ms) > input.active_milestone {
                        let opt_needle = format!("{:?}", opt.value);
                        prop_assert!(
                            !src_orig.contains(&opt_needle),
                            "generated source still contains future option value {opt_needle}"
                        );
                    }
                }
            }
            for pos in &joined.positionals {
                for alias_ref in &pos.ref_flag_aliases {
                    prop_assert!(
                        active_flag_names.contains(alias_ref.as_str()),
                        "ref_flag_alias `{alias_ref}` leaked for inactive flag"
                    );
                }
            }
        }

        for top_alias in &input.top_aliases {
            let target = input
                .verbs
                .iter()
                .find(|v| v.id == top_alias.target_verb)
                .expect("target verb exists");
            let eff_ms = top_alias.milestone.unwrap_or(target.milestone);
            let target_admitted = target.milestone <= input.active_milestone
                && input.admitted_ids.iter().any(|id| id == &target.id);
            let expected_present = target_admitted && eff_ms <= input.active_milestone;
            prop_assert_eq!(active_paths.contains(&top_alias.alias.0), expected_present);
        }
    }
}

#[test]
fn ten_runs_across_varied_tz_lang_cwd_and_seed_emit_identical_bytes() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf();
    let verbs_path = root.join("registries/verbs.toml");
    let scope_path = root.join("registries/scope.toml");
    let xtask_bin = env!("CARGO_BIN_EXE_xtask");

    let contexts = [
        ("UTC", "C", 1u64),
        ("America/New_York", "en_US.UTF-8", 2),
        ("Asia/Tokyo", "C.UTF-8", 3),
        ("Europe/London", "en_GB.UTF-8", 4),
        ("America/Chicago", "POSIX", 5),
        ("Pacific/Auckland", "en_US.UTF-8", 6),
        ("UTC+5", "C", 7),
        ("America/Los_Angeles", "en_US.UTF-8", 8),
        ("Europe/Berlin", "C.UTF-8", 9),
        ("Etc/GMT-3", "POSIX", 10),
    ];

    let mut reference_bytes: Option<Vec<u8>> = None;
    let mut reference_hash: Option<String> = None;

    for (run_idx, (tz, lang, seed)) in contexts.iter().enumerate() {
        let tmp = TempDir::new().expect("tempdir");
        let work_dir = tmp.path().join(format!("run_{run_idx}_{seed}"));
        fs::create_dir_all(&work_dir).expect("create run dir");
        let out_path = work_dir.join("verbs.rs");

        // Copy inputs into a different working directory per run, with permuted verbs.toml order.
        let verbs_text = fs::read_to_string(&verbs_path).expect("read verbs");
        let mut reg = parse_and_validate_verbs_registry(&verbs_text).expect("parse verbs");
        deterministic_permute(&mut reg.verbs, *seed);
        let permuted_toml = toml::to_string(&reg).expect("serialize permuted");
        let local_verbs = work_dir.join("verbs.toml");
        let local_scope = work_dir.join("scope.toml");
        fs::write(&local_verbs, permuted_toml).expect("write local verbs");
        fs::copy(&scope_path, &local_scope).expect("copy local scope");

        // Fresh subprocess per run varies OS HashMap random seed alongside TZ, LANG, LC_ALL, and cwd.
        let output = Command::new(xtask_bin)
            .current_dir(&work_dir)
            .env("TZ", tz)
            .env("LANG", lang)
            .env("LC_ALL", lang)
            .args([
                "gen-verbs",
                "--verbs",
                local_verbs.to_str().expect("utf8 path"),
                "--scope",
                local_scope.to_str().expect("utf8 path"),
                "--out",
                out_path.to_str().expect("utf8 path"),
            ])
            .output()
            .expect("spawn xtask gen-verbs");

        assert_eq!(
            output.status.code(),
            Some(0),
            "run {run_idx} (TZ={tz}, LANG={lang}, seed={seed}) failed: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let parsed_json: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("valid JSON report");
        let eff_hash = parsed_json["effective_version_hash"]
            .as_str()
            .expect("effective_version_hash present")
            .to_string();

        let bytes = fs::read(&out_path).expect("read generated output");
        if let Some(ref expected) = reference_bytes {
            assert_eq!(
                &bytes, expected,
                "output bytes drifted on run {run_idx} (TZ={tz}, LANG={lang}, seed={seed})"
            );
            assert_eq!(Some(eff_hash), reference_hash);
        } else {
            reference_bytes = Some(bytes);
            reference_hash = Some(eff_hash);
        }
    }
}
