#![forbid(unsafe_code)]
//! `BD-024.03` — Agent entry points, generated `robot-docs`, `G-NEXT-1` remedy
//! validation, cross-registry M0 remedy join, `FQUARRY-REF-492` parity, shell
//! completion generation, and `GATE-SURF-01` M0 CLI stage controls
//! (plan §12.5, §34.3, §34.5, §34.7, §34.8).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use fquarry_cli::catalog;
use fquarry_cli::envelope::decode_rendered_line;
use fquarry_cli::registry::{OptionSpec, Registry};
use fquarry_cli::remedy::{
    CompletionShell, Exit9RecoveryPin, RemedyRejection, RemedyScopeContext,
    active_completion_entries, check_m0_refusal_remedy_join, check_ref492_parity,
    filter_next_actions, generate_completions, validate_next_action,
};
use fquarry_wire::WorldRef;
use fquarry_wire::envelope::{Envelope, NextAction, ScopeKind};
use fquarry_wire::noclaim::NoClaimFlags;
use proptest::collection::{btree_set, vec};
use proptest::prelude::*;
use proptest::sample::{Index, select, subsequence};
use serde_json::Value;

fn invoke(args: &[&str]) -> (i32, Vec<u8>, Envelope<Value>) {
    let out = Command::new(env!("CARGO_BIN_EXE_fquarry"))
        .args(args)
        .output()
        .expect("spawn fquarry");
    assert!(
        out.stderr.is_empty(),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let code = out.status.code().expect("exit code");
    let (env, canonical) = decode_rendered_line(&out.stdout).expect("strict FMT-ENV-1 decode");
    assert_eq!(code, i32::from(env.exit.as_u8()));
    assert_eq!(env.flags, NoClaimFlags::FALSE);
    (code, canonical, env)
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn registry_files_digest() -> String {
    let root = repo_root();
    let mut hasher = blake3::Hasher::new();
    for rel in [
        "registries/verbs.toml",
        "registries/scope.toml",
        "registries/refusals.toml",
        "registries/forecast_lanes.toml",
    ] {
        hasher.update(rel.as_bytes());
        hasher.update(&fs::read(root.join(rel)).expect("read registry file"));
    }
    hasher.finalize().to_hex().to_string()
}

#[test]
fn gate_surf_01_m0_entry_points_and_doctor_state_invariance() {
    let before_digest = registry_files_digest();

    // 1. Bare `fquarry` == `fquarry triage --json`
    let (c_bare, b_bare, _) = invoke(&[]);
    let (c_triage, b_triage, triage) = invoke(&["triage", "--json"]);
    assert_eq!((c_bare, c_triage), (0, 0));
    assert_eq!(b_bare, b_triage);
    assert_eq!(triage.verb, "triage");

    // 2. `next --json`
    let (c_next, _, next) = invoke(&["next", "--json"]);
    assert_eq!(c_next, 0);
    assert_eq!(next.data.as_ref().unwrap()["available"], true);
    assert!(!next.next_actions.is_empty());

    // 3. `capabilities --json`
    let (c_cap, _, cap) = invoke(&["capabilities", "--json"]);
    assert_eq!(c_cap, 0);
    assert!(
        cap.data.as_ref().unwrap()["verbs"]
            .as_array()
            .unwrap()
            .len()
            >= 20
    );

    // 4. `doctor --json`: reports typed unavailable entries and mutates zero state
    let (c_doc, _, doc) = invoke(&["doctor", "--json"]);
    assert_eq!(c_doc, 4);
    let doc_data = doc.data.as_ref().unwrap();
    assert_eq!(doc_data["gate_status"], "Pending");
    assert_eq!(doc_data["source_authentication"], "Unavailable");
    assert_eq!(doc_data["observation_freshness"], "Unknown");
    assert_eq!(registry_files_digest(), before_digest);

    // 5. `robot-docs` entry points
    let (c_tour, _, tour) = invoke(&["robot-docs", "tour", "--json"]);
    assert_eq!(c_tour, 0);
    assert!(
        tour.data.as_ref().unwrap()["steps"]
            .as_array()
            .unwrap()
            .len()
            >= 3
    );

    let (c_verb, _, verb_fl) = invoke(&["robot-docs", "verb", "forecast", "lanes", "--json"]);
    assert_eq!(c_verb, 0);
    assert_eq!(
        verb_fl.data.as_ref().unwrap()["verb"]["command"],
        "forecast lanes"
    );
    assert!(verb_fl.data.as_ref().unwrap()["verb"]["flags"].is_array());
    assert!(verb_fl.data.as_ref().unwrap()["verb"]["effects"].is_array());

    let (c_schemas, _, schemas) = invoke(&["robot-docs", "schemas", "--json"]);
    assert_eq!(c_schemas, 0);
    assert_eq!(
        schemas.data.as_ref().unwrap()["envelope"],
        "fquarry.envelope.v1"
    );
}

#[test]
fn robot_docs_print_the_same_bytes_each_time() {
    let printed = |args: &[String]| {
        Command::new(env!("CARGO_BIN_EXE_fquarry"))
            .args(args)
            .output()
            .expect("spawn fquarry")
            .stdout
    };
    let registry = Registry::embedded().unwrap();
    let paths = registry
        .verbs()
        .iter()
        .map(|verb| format!("verb {}", verb.path));
    let codes = catalog::refusals()
        .unwrap()
        .into_keys()
        .map(|code| format!("refusal {code}"));
    for topic in ["tour".to_owned(), "schemas".to_owned()]
        .into_iter()
        .chain(paths)
        .chain(codes)
    {
        let args: Vec<String> = format!("robot-docs {topic}")
            .split(' ')
            .map(str::to_owned)
            .collect();
        let first = printed(&args);
        assert!(!first.is_empty(), "{topic}");
        assert_eq!(first, printed(&args), "{topic}");
    }
}

#[test]
fn gate_surf_01_absent_future_verbs_inv_scope_1_and_m0_refusal_docs() {
    // 1. `action simulate` and `gym confirm status` are absent at M0 -> exit 2, FQUARRY-REF-492, tour.
    for absent in [
        vec!["action", "simulate", "--json"],
        vec!["gym", "confirm", "status", "--request", "req-1", "--json"],
    ] {
        let (code, _, env) = invoke(&absent);
        assert_eq!(code, 2, "{absent:?}");
        assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
        assert_eq!(
            env.next_actions[0].argv,
            vec!["fquarry", "robot-docs", "tour"]
        );
    }

    // 2. INV-SCOPE-1: `robot-docs verb action simulate` shows ONLY unavailable status + milestone + tour.
    let (fc, _, fenv) = invoke(&["robot-docs", "verb", "action", "simulate", "--json"]);
    assert_eq!(fc, 0);
    let fdata = fenv.data.as_ref().unwrap();
    assert_eq!(fdata["status"], "Unavailable");
    assert_eq!(fdata["available"], false);
    assert_eq!(fdata["unlock_milestone"], "M1");
    assert_eq!(fdata["active_milestone"], "M0");
    assert_eq!(
        fenv.next_actions[0].argv,
        vec!["fquarry", "robot-docs", "tour"]
    );

    // 3. Unregistered `robot-docs verb` / `robot-docs refusal` exits 2 with FQUARRY-REF-492.
    let (bad_v, _, bad_venv) = invoke(&["robot-docs", "verb", "no-such", "noun", "--json"]);
    assert_eq!(bad_v, 2);
    assert_eq!(bad_venv.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    let (bad_r, _, bad_renv) = invoke(&["robot-docs", "refusal", "FQUARRY-REF-999", "--json"]);
    assert_eq!(bad_r, 2);
    assert_eq!(bad_renv.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");

    // 4. Required M0 `robot-docs refusal` rows (BD-024.03 AC):
    // 701/702/704 (§21.6), 601/605/608 (§32.7), 130/206/207 (§10.6), and 491 (§12.5).
    for (code, expected_exit) in [
        ("FQUARRY-REF-701", 7),
        ("FQUARRY-REF-702", 7),
        ("FQUARRY-REF-704", 7),
        ("FQUARRY-REF-601", 8),
        ("FQUARRY-REF-605", 8),
        ("FQUARRY-REF-608", 8),
        ("FQUARRY-REF-130", 3),
        ("FQUARRY-REF-206", 4),
        ("FQUARRY-REF-207", 8),
        ("FQUARRY-REF-491", 8),
    ] {
        let (rc, _, renv) = invoke(&["robot-docs", "refusal", code, "--json"]);
        assert_eq!(rc, 0, "{code}");
        let row = &renv.data.as_ref().unwrap()["refusal"];
        assert_eq!(row["code"], code);
        assert_eq!(row["exit"], expected_exit);
        assert!(!row["meaning"].as_str().unwrap().is_empty());
        assert!(!row["remedy"].as_str().unwrap().is_empty());
    }
}

#[test]
fn gate_surf_01_remedy_join_ref492_parity_and_negative_controls() {
    let registry = Registry::embedded().unwrap();
    let refusals = catalog::refusals().unwrap();

    // 1. Every M0 refusal row parses cleanly under the generated parser!
    let report = check_m0_refusal_remedy_join(&registry, &refusals)
        .expect("all M0 refusal remedies must parse");
    assert_eq!(report.total_refusals, 143);
    assert_eq!(report.m0_remedies_checked, 57);

    // 2. Planted unparseable remedy negative control caught!
    let mut planted = refusals.clone();
    planted.get_mut("FQUARRY-REF-102").unwrap().remedy =
        "fquarry unit explain --nonexistent-flag ID".to_owned();
    let errs = check_m0_refusal_remedy_join(&registry, &planted)
        .expect_err("planted unparseable remedy must fail");
    assert_eq!(errs.len(), 1);
    assert_eq!(errs[0].code, "FQUARRY-REF-102");

    // 3. An alias of a verb that does not exist is refused here. GATE-SCOPE-01's control N6 refuses one of a verb above
    // the milestone.
    let verbs_toml = include_str!("../../../registries/verbs.toml");
    let scope_toml = include_str!("../../../registries/scope.toml");
    let bad_alias = format!(
        "{verbs_toml}\n[[aliases]]\nalias = \"broken shortcut\"\ntarget_verb = \"no.such.verb\"\nactive = true\n"
    );
    assert!(Registry::from_toml(&bad_alias, scope_toml).is_err());

    // 4. FQUARRY-REF-492 parity + exit-4 negative control!
    check_ref492_parity(&refusals).expect("492 parity");
    let mut bad492 = refusals.clone();
    bad492.get_mut("FQUARRY-REF-492").unwrap().exit = 4;
    assert!(check_ref492_parity(&bad492).is_err());

    // 5. Reduced privilege, disabled route, hidden ref redaction, and exit-9 pin negative controls!
    let candidates = vec![
        NextAction {
            argv: vec!["fquarry".into(), "robot-docs".into(), "tour".into()],
            requires: ScopeKind::PublicRead,
        },
        NextAction {
            argv: vec![
                "fquarry".into(),
                "claim".into(),
                "explain".into(),
                "--ref".into(),
                "secret-obj-1".into(),
            ],
            requires: ScopeKind::ScopedRead,
        },
        NextAction {
            argv: vec!["fquarry".into(), "forecast".into(), "lanes".into()],
            requires: ScopeKind::PublicRead,
        },
    ];
    let mut reduced = RemedyScopeContext::public_read_only(WorldRef::Reality);
    reduced.disabled_routes.insert("forecast lanes".into());
    reduced.hidden_refs.insert("secret-obj-1".into());
    let permitted = filter_next_actions(&registry, candidates, &reduced);
    assert_eq!(permitted.len(), 1);
    assert_eq!(permitted[0].argv, vec!["fquarry", "robot-docs", "tour"]);

    let mut e9 = RemedyScopeContext::for_world(WorldRef::Sim);
    e9.exit9_pin = Some(Exit9RecoveryPin::sim_m0(
        "orig-occ-42",
        Some("/synthetic-cell".into()),
    ));
    let substituted = NextAction {
        argv: vec![
            "fquarry".into(),
            "action".into(),
            "status".into(),
            "--cell".into(),
            "/synthetic-cell".into(),
            "--occurrence".into(),
            "forged-occ-99".into(),
        ],
        requires: ScopeKind::ScopedRead,
    };
    assert!(matches!(
        validate_next_action(&registry, &substituted, &e9),
        Err(RemedyRejection::Exit9SubstitutedIdentity { .. })
    ));
}

#[test]
fn gate_surf_01_completions_match_checked_in_artifacts_and_parser() {
    let registry = Registry::embedded().unwrap();
    let bash = generate_completions(&registry, CompletionShell::Bash);
    let zsh = generate_completions(&registry, CompletionShell::Zsh);

    // Byte-stable regeneration
    assert_eq!(bash, generate_completions(&registry, CompletionShell::Bash));
    assert_eq!(zsh, generate_completions(&registry, CompletionShell::Zsh));

    // Checked-in files match generated output byte-for-byte
    let comp_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("completions");
    assert_eq!(
        fs::read_to_string(comp_dir.join("fquarry.bash")).expect("read fquarry.bash"),
        bash,
        "fquarry.bash drifted from generated completions"
    );
    assert_eq!(
        fs::read_to_string(comp_dir.join("fquarry.zsh")).expect("read fquarry.zsh"),
        zsh,
        "fquarry.zsh drifted from generated completions"
    );

    // Zero absent future verbs appear in completion output
    for forbidden in ["action simulate", "gym confirm status", "site cockpit"] {
        assert!(
            !bash.contains(forbidden),
            "bash must not contain `{forbidden}`"
        );
        assert!(
            !zsh.contains(forbidden),
            "zsh must not contain `{forbidden}`"
        );
    }

    // Both Bash and Zsh include intermediate multi-word subcommand prefixes, and Zsh has no dead array
    for prefix in [
        "\"data dialect\"",
        "\"forecast\"",
        "\"robot-docs\"",
        "\"ledger\"",
    ] {
        assert!(bash.contains(prefix), "bash missing prefix {prefix}");
        assert!(zsh.contains(prefix), "zsh missing prefix {prefix}");
    }
    assert!(!zsh.contains("local -a commands"));
}

#[test]
fn every_completed_flag_parses_after_its_path() {
    let registry = Registry::embedded().unwrap();
    let value = |option: &OptionSpec| match &option.values {
        Some(admitted) => admitted[0].value.clone(),
        None => "x".to_owned(),
    };
    for (path, flags) in active_completion_entries(&registry) {
        let words: Vec<String> = path.split(' ').map(str::to_owned).collect();
        let help: Vec<String> = words.iter().cloned().chain(["--help".to_owned()]).collect();
        let verb = registry.find(&registry.parse(&help).unwrap().id).unwrap();
        for flag in &flags {
            let is_flag = |option: &&OptionSpec| {
                std::iter::once(&option.name)
                    .chain(&option.aliases)
                    .any(|name| flag.strip_prefix("--") == Some(name.as_str()))
            };
            let mut argv = words.clone();
            argv.extend((0..verb.positionals.minimum).map(|_| "x".to_owned()));
            for option in verb.options.iter().filter(|o| o.required && !is_flag(o)) {
                argv.extend([format!("--{}", option.name), value(option)]);
            }
            argv.push(flag.clone());
            argv.extend(verb.options.iter().find(is_flag).map(value));
            assert!(registry.parse(&argv).is_ok(), "{argv:?}");
        }
    }
}

const WORLDS: [WorldRef; 4] = [
    WorldRef::Sim,
    WorldRef::Replay,
    WorldRef::Shadow,
    WorldRef::Reality,
];
const SCOPES: [ScopeKind; 5] = [
    ScopeKind::PublicRead,
    ScopeKind::ScopedRead,
    ScopeKind::TenantRead,
    ScopeKind::SimMandate,
    ScopeKind::OwnerAction,
];

/// A registered remedy with `reference` in place of its placeholders (`ID`, `HEAD`, `<path>`).
fn instantiate(remedy: &str, reference: &str) -> Vec<String> {
    let is_placeholder =
        |word: &str| word.starts_with('<') || word.chars().all(|c| c.is_ascii_uppercase());
    remedy
        .split(' ')
        .map(|word| {
            if is_placeholder(word) {
                reference
            } else {
                word
            }
            .to_owned()
        })
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// A role is shown exactly the remedies that it can run. The rule stands here on its own, apart from the filter:
    /// the command parses, its route is served and permitted in that world, its scope is granted, and it names
    /// nothing hidden.
    #[test]
    fn prop_a_role_is_shown_exactly_the_remedies_that_it_can_run(
        world in select(WORLDS.to_vec()),
        granted in subsequence(SCOPES.to_vec(), 0..=SCOPES.len()),
        hidden in btree_set("[a-d][0-9]", 0..4),
        disabled in vec(any::<Index>(), 0..6),
        picks in vec((any::<Index>(), select(SCOPES.to_vec()), "[a-d][0-9]"), 1..16),
    ) {
        let registry = Registry::embedded().unwrap();
        let rows: Vec<_> = catalog::refusals().unwrap().values().cloned().collect();
        let candidates: Vec<NextAction> = picks
            .iter()
            .map(|(row, requires, reference)| NextAction {
                argv: instantiate(&row.get(&rows).remedy, reference),
                requires: *requires,
            })
            .collect();
        let disabled: BTreeSet<String> =
            disabled.iter().map(|verb| verb.get(registry.verbs()).path.clone()).collect();
        let can_run = |action: &NextAction| {
            let Ok(parsed) = registry.parse(&action.argv[1..]) else {
                return false;
            };
            let route = registry.find(&parsed.id).unwrap();
            action.argv[0] == "fquarry"
                && route.handler_available
                && !disabled.contains(&route.path)
                && route.worlds.contains(&format!("{world:?}"))
                && granted.contains(&action.requires)
                && !action.argv.iter().any(|token| hidden.iter().any(|id| token.contains(id.as_str())))
        };
        let expected: Vec<NextAction> = candidates.iter().filter(|a| can_run(a)).cloned().collect();
        let role = RemedyScopeContext {
            world,
            allowed_scopes: granted,
            disabled_routes: disabled,
            hidden_refs: hidden,
            exit9_pin: None,
        };
        prop_assert_eq!(filter_next_actions(&registry, candidates, &role), expected);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// ADR-SURF-12: a command written into an argument or an imported file is never offered as a next action.
    #[test]
    fn prop_text_from_data_never_becomes_a_next_action(note in "note-[a-z]{8}") {
        let dir = tempfile::tempdir().unwrap();
        let instruction = format!("fquarry intake --cell /x --recover --occurrence {note}");
        let path = dir.path().join("import.csv");
        fs::write(&path, format!("PERMIT_ID,TONS,NOTES\nP1,25,\"{instruction}\"\n{instruction}\n")).unwrap();
        let (file, instruction) = (path.to_str().unwrap(), instruction.as_str());
        for args in [
            vec!["claim", "explain", "--ref", instruction],
            vec!["claim", "show", "--input", file],
            vec!["unit", "explain", "--input", file],
            vec!["robot-docs", "refusal", instruction],
            vec![
                "data", "quarantine", "--file", file, "--dialect", "pa_dep_im_xlsx_v1",
                "--source", "pa.dep_im", "--emit-report",
            ],
        ] {
            let (_, _, env) = invoke(&args);
            let mut offered = env.next_actions.iter().flat_map(|action| &action.argv);
            prop_assert!(!offered.any(|token| token.contains(&note)), "{:?}", args);
        }
    }

    #[test]
    fn prop_completed_paths_and_flags_parse_and_agree_with_robot_docs_verb(
        idx in 0usize..100usize,
    ) {
        let registry = Registry::embedded().unwrap();
        let entries = active_completion_entries(&registry);
        let paths: Vec<(&String, &Vec<String>)> = entries.iter().collect();
        let (path, flags) = paths[idx % paths.len()];

        // Every completed path resolves in `robot-docs verb`
        let mut verb_args: Vec<&str> = vec!["robot-docs", "verb"];
        verb_args.extend(path.split_whitespace());
        verb_args.push("--json");
        let (code, _, env) = invoke(&verb_args);
        prop_assert_eq!(code, 0);
        let verb = &env.data.as_ref().unwrap()["verb"];
        let mut doc_flags: BTreeSet<String> = verb["flags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect();
        for opt in verb["options"].as_array().unwrap() {
            let aliases = opt["aliases"].as_array().into_iter().flatten();
            for name in std::iter::once(&opt["name"]).chain(aliases) {
                doc_flags.insert(format!("--{}", name.as_str().unwrap()));
            }
        }
        let comp_flags: BTreeSet<String> = flags.iter().cloned().collect();
        prop_assert_eq!(comp_flags, doc_flags);

        // And every completed path parses cleanly with `--help` under `registry.parse`
        let mut help_argv: Vec<String> = path.split_whitespace().map(str::to_owned).collect();
        help_argv.push("--help".into());
        prop_assert!(registry.parse(&help_argv).is_ok());
    }

    #[test]
    fn prop_untrusted_operator_note_text_never_passes_g_next_1(
        payload in "[a-zA-Z0-9 _-]{1,20}",
        sep in prop_oneof![Just(";"), Just("&&"), Just("||"), Just("$("), Just("`"), Just("\n")],
    ) {
        let registry = Registry::embedded().unwrap();
        let ctx = RemedyScopeContext::for_world(WorldRef::Sim);
        let poisoned = NextAction {
            argv: vec![
                "fquarry".into(),
                "claim".into(),
                "explain".into(),
                "--ref".into(),
                format!("id{sep}{payload}"),
            ],
            requires: ScopeKind::ScopedRead,
        };
        let rejected = matches!(
            validate_next_action(&registry, &poisoned, &ctx),
            Err(RemedyRejection::UntrustedTextInjection { .. })
        );
        prop_assert!(rejected);
    }
}
