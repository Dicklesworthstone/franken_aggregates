//! Direct registry and argv controls for the ordinary executable surface.

use fquarry_cli::parser::CLI_USAGE;
use fquarry_cli::registry::Registry;
use proptest::prelude::*;

const VERBS: &str = include_str!("../../../registries/verbs.toml");
const SCOPE: &str = include_str!("../../../registries/scope.toml");

fn args(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| (*part).to_owned()).collect()
}

fn load() -> Registry {
    Registry::embedded().expect("embedded command registry")
}

fn mutated(mut edit: impl FnMut(&mut toml::Value)) -> String {
    let mut document: toml::Value = toml::from_str(VERBS).unwrap();
    edit(&mut document);
    toml::to_string(&document).unwrap()
}

#[test]
fn positive_route_and_alias_spellings_share_one_command_identity() {
    let registry = load();
    let direct = registry
        .parse(&args(&[
            "claim",
            "explain",
            "--ref",
            "example",
            "--input",
            "claim.json",
        ]))
        .unwrap();
    for spelling in [
        args(&["claim", "explain", "example", "--input", "claim.json"]),
        args(&[
            "claim",
            "explain",
            "--id",
            "example",
            "--input",
            "claim.json",
        ]),
        args(&["claim", "why", "example", "--input=claim.json"]),
        args(&["claim", "why", "--id=example", "--input=claim.json"]),
    ] {
        assert_eq!(registry.parse(&spelling).unwrap(), direct);
    }
    assert_eq!(direct.path, "claim explain");
    assert_eq!(direct.options["ref"], "example");
    assert!(direct.positional.is_empty());
    assert_eq!(registry.parse(&[]).unwrap().id, "triage");
    assert_eq!(registry.parse(&args(&["--json"])).unwrap().id, "triage");
    assert_eq!(CLI_USAGE.code, "FQUARRY-REF-492");
    assert_eq!(CLI_USAGE.exit, 2);
}

#[test]
fn repeated_references_and_unknown_arguments_are_usage_errors() {
    let registry = load();
    for invalid in [
        args(&["claim", "explain", "example", "--ref", "example"]),
        args(&["claim", "explain", "--ref", "one", "--ref=two"]),
        args(&["claim", "explain", "--ref", "one", "--id", "one"]),
        args(&["claim", "explain", "one", "--id", "one"]),
        args(&["claim", "show", "--input"]),
        args(&["claim", "show", "--input", "--json"]),
        args(&["claim", "show", "--input="]),
        args(&["forecast", "lanes", "--json", "--json"]),
        args(&["forecast", "lanes", "--json=true"]),
        args(&["forecast", "lanes", "--unknown"]),
        args(&["forecast", "lanes", "unexpected"]),
        args(&["forecast", "lanes", "-j"]),
        args(&["unit", "explain", "--input", "a\nb"]),
        args(&["ledger", "show", "--historical", "--require-current"]),
    ] {
        assert!(registry.parse(&invalid).is_err(), "{invalid:?}");
    }
}

#[test]
fn an_option_alias_names_one_argument_of_its_command() {
    let with_alias = |alias: &str| {
        mutated(|document| {
            let rows = document["verbs"].as_array_mut().unwrap();
            let show = rows
                .iter_mut()
                .find(|row| row["id"].as_str() == Some("claim.show"))
                .unwrap();
            let options = show["options"].as_array_mut().unwrap();
            let reference = options
                .iter_mut()
                .find(|option| option["name"].as_str() == Some("ref"))
                .unwrap();
            let aliases = toml::Value::Array(vec![alias.into()]);
            reference
                .as_table_mut()
                .unwrap()
                .insert("aliases".into(), aliases);
        })
    };
    assert!(Registry::from_toml(&with_alias("claim-id"), SCOPE).is_ok());
    for taken in ["ref", "input", "json", "--id", "a.b", ""] {
        assert!(
            Registry::from_toml(&with_alias(taken), SCOPE).is_err(),
            "{taken:?}"
        );
    }
}

#[test]
fn future_routes_and_other_binaries_never_enter_the_main_parser() {
    let registry = load();
    assert!(registry.find("action.simulate").is_none());
    assert!(registry.find("verify.bundle").is_none());
    assert!(registry.find("mirror.fetch").is_none());
    for invalid in [
        args(&["action", "simulate"]),
        args(&["site", "cockpit"]),
        args(&["bundle", "--trust", "root", "bundle"]),
        args(&["fetch"]),
        args(&["no-such-noun", "no-such-verb"]),
    ] {
        assert!(registry.parse(&invalid).is_err());
    }
    let known = registry
        .parse(&args(&[
            "action",
            "status",
            "--cell",
            "/synthetic-cell",
            "--occurrence",
            "original",
        ]))
        .unwrap();
    assert!(registry.find(&known.id).unwrap().handler_available);
}

#[test]
fn argv_budget_and_literal_values_do_not_expand_commands() {
    let registry = load();
    let parsed = registry
        .parse(&args(&[
            "unit",
            "explain",
            "--input",
            "$(echo unsafe);literal.json",
        ]))
        .unwrap();
    assert_eq!(parsed.options["input"], "$(echo unsafe);literal.json");
    assert!(registry.parse(&vec!["--json".to_owned(); 129]).is_err());
    assert!(
        registry
            .parse(&args(&["unit", "explain", "--input", &"x".repeat(4097)]))
            .is_err()
    );
    let positional = registry
        .parse(&args(&["claim", "why", "--", "-literal"]))
        .unwrap();
    assert_eq!(positional.options["ref"], "-literal");
}

#[test]
fn digest_is_stable_for_comments_and_row_order_but_binds_metadata() {
    let registry = load();
    let reversed = mutated(|document| {
        document["verbs"].as_array_mut().unwrap().reverse();
    });
    assert_eq!(
        registry.digest(),
        Registry::from_toml(&reversed, SCOPE).unwrap().digest()
    );
    assert_eq!(
        registry.digest(),
        Registry::from_toml(&format!("# different comment\n{VERBS}"), SCOPE)
            .unwrap()
            .digest()
    );
    let changed = mutated(|document| {
        let row = document["verbs"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["id"].as_str() == Some("doctor"))
            .unwrap();
        row["summary"] = toml::Value::String("changed operational meaning".into());
    });
    assert_ne!(
        registry.digest(),
        Registry::from_toml(&changed, SCOPE).unwrap().digest()
    );
}

#[test]
fn invalid_versions_fields_id_collisions_and_aliases_are_rejected() {
    let bad_version = VERBS.replacen("fquarry.verbs.v1", "fquarry.verbs.v2", 1);
    assert!(Registry::from_toml(&bad_version, SCOPE).is_err());
    let no_version = VERBS.replacen("schema = \"fquarry.verbs.v1\"\n", "", 1);
    assert!(Registry::from_toml(&no_version, SCOPE).is_err());
    let unknown = VERBS.replacen("handler_available =", "invented_field =", 1);
    assert!(Registry::from_toml(&unknown, SCOPE).is_err());
    let duplicated_key = format!("schema = \"fquarry.verbs.v1\"\n{VERBS}");
    assert!(Registry::from_toml(&duplicated_key, SCOPE).is_err());

    let duplicate = mutated(|document| {
        let rows = document["verbs"].as_array_mut().unwrap();
        rows.push(rows[0].clone());
    });
    assert!(Registry::from_toml(&duplicate, SCOPE).is_err());
    let collision = mutated(|document| {
        let rows = document["verbs"].as_array_mut().unwrap();
        let a = rows
            .iter()
            .find(|row| row["id"].as_str() == Some("doctor"))
            .unwrap()["command"]
            .clone();
        let b = rows
            .iter_mut()
            .find(|row| row["id"].as_str() == Some("triage"))
            .unwrap();
        b["aliases"] = toml::Value::Array(vec![a]);
    });
    assert!(Registry::from_toml(&collision, SCOPE).is_err());
    let orphan_alias = format!(
        "{VERBS}\n[[aliases]]\nalias = \"orphan\"\ntarget_verb = \"missing\"\nactive = true\n"
    );
    assert!(Registry::from_toml(&orphan_alias, SCOPE).is_err());
    let duplicate_table = format!("{VERBS}\n[aliases]\nunknown = true\n");
    assert!(Registry::from_toml(&duplicate_table, SCOPE).is_err());
}

#[test]
fn invalid_worlds_milestones_and_argument_schema_are_rejected() {
    for (field, value) in [
        ("worlds", toml::Value::Array(vec![])),
        (
            "worlds",
            toml::Value::Array(vec![toml::Value::String("Actuator".into())]),
        ),
        ("unlock_milestone", toml::Value::String("M5".into())),
        (
            "flags",
            toml::Value::Array(vec![
                toml::Value::String("--json".into()),
                toml::Value::String("--json".into()),
            ]),
        ),
    ] {
        let invalid = mutated(|document| {
            document["verbs"].as_array_mut().unwrap()[0][field] = value.clone();
        });
        assert!(Registry::from_toml(&invalid, SCOPE).is_err(), "{field}");
    }
    let malformed = VERBS.replacen("minimum = 0, maximum = 0", "minimum = 2, maximum = 0", 1);
    assert!(Registry::from_toml(&malformed, SCOPE).is_err());
}

#[test]
fn scope_filters_unbound_routes_and_reports_roster_rows_not_yet_present() {
    let mut scope: toml::Value = toml::from_str(SCOPE).unwrap();
    let rows = scope["verbs"].as_array_mut().unwrap();
    rows.retain(|id| id.as_str() != Some("doctor"));
    rows.push(toml::Value::String("future.missing".into()));
    let scoped = Registry::from_toml(VERBS, &toml::to_string(&scope).unwrap()).unwrap();
    assert!(scoped.find("doctor").is_none());
    assert_eq!(scoped.missing_bindings(), &["future.missing".to_owned()]);
    assert!(scoped.parse(&args(&["doctor"])).is_err());
    assert_ne!(load().digest(), scoped.digest());
}

#[test]
fn option_values_are_filtered_independently_by_milestone() {
    let bounded = mutated(|document| {
        let unit = document["verbs"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row["id"].as_str() == Some("unit.explain"))
            .unwrap();
        let options = unit["options"].as_array_mut().unwrap();
        let data: toml::Value = toml::from_str(
            "name = \"tier\"\nvalue_name = \"TIER\"\nrequired = true\nvalues = [{ value = \"t0\", milestone = \"M0\" }, { value = \"t1\", milestone = \"M1\" }]"
        ).unwrap();
        options.push(data);
    });
    let registry = Registry::from_toml(&bounded, SCOPE).unwrap();
    assert!(
        registry
            .parse(&args(&["unit", "explain", "--tier", "t0"]))
            .is_ok()
    );
    assert!(
        registry
            .parse(&args(&["unit", "explain", "--tier", "t1"]))
            .is_err()
    );
    assert!(registry.parse(&args(&["unit", "explain"])).is_err());
    let option = registry
        .find("unit.explain")
        .unwrap()
        .options
        .iter()
        .find(|option| option.name == "tier")
        .unwrap();
    assert_eq!(option.values.as_ref().unwrap().len(), 1);
}

proptest! {
    #[test]
    fn arbitrary_reference_values_keep_alias_parity(reference in "[a-z][a-z0-9-]{0,63}") {
        let registry = load();
        let explicit = registry.parse(&args(&["claim", "explain", "--ref", &reference])).unwrap();
        let positional = registry.parse(&args(&["claim", "why", &reference])).unwrap();
        prop_assert_eq!(explicit, positional);
    }

    #[test]
    fn unknown_verb_suffixes_never_reach_a_registered_handler(suffix in "[a-z]{1,32}") {
        let registry = load();
        prop_assert!(registry.parse(&args(&["unregistered", &suffix, "--json"])).is_err());
    }
}

#[test]
fn standard_input_marker_is_an_explicit_input_value() {
    let command = load()
        .parse(&args(&["unit", "explain", "--input", "-", "--json"]))
        .unwrap();
    assert_eq!(command.options["input"], "-");
    assert!(command.flags.contains("json"));
    assert!(
        load()
            .parse(&args(&["unit", "explain", "--input", "--json"]))
            .is_err()
    );
}

#[test]
fn help_is_declared_and_usable_without_required_positionals() {
    let registry = load();
    for row in registry.verbs() {
        for path in std::iter::once(&row.path).chain(&row.aliases) {
            let mut input: Vec<String> = path.split(' ').map(str::to_owned).collect();
            input.push("--help".into());
            let parsed = registry.parse(&input).unwrap();
            assert_eq!(parsed.id, row.id);
            assert!(parsed.flags.contains("help"));
        }
    }
    assert!(registry.parse(&args(&["robot-docs", "verb"])).is_err());
    assert!(
        registry
            .parse(&args(&["robot-docs", "verb", "--help"]))
            .is_ok()
    );
    assert_eq!(registry.parse(&args(&["--help"])).unwrap().id, "triage");
}

#[test]
fn unit_plan_claim_selector_is_supported_without_duplicate_reference_forms() {
    let registry = load();
    let parsed = registry
        .parse(&args(&[
            "unit",
            "explain",
            "--claim",
            "short-ton",
            "--show-card",
        ]))
        .unwrap();
    assert_eq!(parsed.options["claim"], "short-ton");
    assert!(
        registry
            .parse(&args(&[
                "unit",
                "explain",
                "--claim",
                "short-ton",
                "--ref",
                "short-ton",
            ]))
            .is_err()
    );
}

#[test]
fn bd049_03_m1_obligation_verbs_absent_at_m0_and_admitted_at_m1() {
    // At M0: `obligation list`, `obligation explain`, and `evidence request` stay out of the
    // active parser (exit 2 / FQUARRY-REF-492) and appear only in future_verbs (INV-SCOPE-1).
    let m0 = load();
    for (id, argv) in [
        (
            "obligation.list",
            args(&["obligation", "list", "--as-of", "cut:1", "--json"]),
        ),
        (
            "obligation.explain",
            args(&["obligation", "explain", "--case", "obl:1", "--json"]),
        ),
        (
            "evidence.request",
            args(&[
                "evidence", "request", "--draft", "--case", "obl:1", "--json",
            ]),
        ),
    ] {
        assert!(m0.find(id).is_none(), "{id} must not be active at M0");
        assert!(
            m0.parse(&argv).is_err(),
            "{argv:?} must fail with CLI usage at M0"
        );
    }
    assert!(m0.find_future_verb("obligation list").is_some());
    assert!(m0.find_future_verb("obligation explain").is_some());
    assert!(m0.find_future_verb("evidence request").is_some());

    // At M1 (with milestone="M1", active=true, and M1 scope bindings): all three resolve cleanly!
    let m1_verbs = mutated(|doc| {
        for row in doc["verbs"].as_array_mut().unwrap() {
            if matches!(
                row["id"].as_str(),
                Some("obligation.list" | "obligation.explain" | "evidence.request")
            ) {
                row["active"] = toml::Value::Boolean(true);
            }
        }
    });
    let mut scope_doc: toml::Value = toml::from_str(SCOPE).unwrap();
    scope_doc["milestone"] = toml::Value::String("M1".into());
    let scope_verbs = scope_doc["verbs"].as_array_mut().unwrap();
    for id in ["obligation.list", "obligation.explain", "evidence.request"] {
        scope_verbs.push(toml::Value::String(id.into()));
    }
    let m1_scope = toml::to_string(&scope_doc).unwrap();
    let m1 = Registry::from_toml(&m1_verbs, &m1_scope).expect("M1 registry parses");

    let p_list = m1
        .parse(&args(&[
            "obligation",
            "list",
            "--as-of",
            "cut:m1-1",
            "--json",
        ]))
        .unwrap();
    assert_eq!(p_list.id, "obligation.list");
    assert_eq!(p_list.options["as-of"], "cut:m1-1");

    let p_exp = m1
        .parse(&args(&[
            "obligation",
            "explain",
            "--case",
            "obl:held-01",
            "--json",
        ]))
        .unwrap();
    assert_eq!(p_exp.id, "obligation.explain");
    assert_eq!(p_exp.options["case"], "obl:held-01");

    let p_req = m1
        .parse(&args(&[
            "evidence",
            "request",
            "--draft",
            "--case",
            "obl:held-01",
            "--json",
        ]))
        .unwrap();
    assert_eq!(p_req.id, "evidence.request");
    assert!(p_req.flags.contains("draft"));
    assert_eq!(p_req.options["case"], "obl:held-01");
}

/// `verbs.toml` with another row for `doctor`.
fn doctor_with(edit: impl Fn(&mut toml::Table)) -> String {
    mutated(|document| {
        let rows = document["verbs"].as_array_mut().unwrap();
        let doctor = rows
            .iter_mut()
            .find(|row| row["id"].as_str() == Some("doctor"));
        edit(doctor.unwrap().as_table_mut().unwrap());
    })
}

#[test]
fn the_program_holds_the_table_of_the_registries() {
    assert_eq!(load(), Registry::from_toml(VERBS, SCOPE).unwrap());
}

#[test]
fn a_row_without_a_required_field_is_rejected() {
    for field in [
        "id",
        "command",
        "unlock_milestone",
        "active",
        "owner",
        "proof",
        "summary",
        "binary",
        "worlds",
        "handler_available",
        "effects",
        "input_schema",
        "output_schema",
    ] {
        let without = doctor_with(|row| assert!(row.remove(field).is_some(), "{field}"));
        let why = Registry::from_toml(&without, SCOPE).unwrap_err();
        assert!(
            why.contains(&format!("missing field `{field}`")),
            "{field}: {why}"
        );
    }
}

#[test]
fn the_digest_binds_every_field_of_a_row_and_of_the_scope() {
    let digest = |verbs: &str, scope: &str| Registry::from_toml(verbs, scope).unwrap().digest();
    let right = digest(VERBS, SCOPE);
    // Another valid value for each field. `output_schema` has only one.
    let others: toml::Table = toml::from_str(
        r#"
        id = "doctor.other"
        command = "check"
        unlock_milestone = "M1"
        active = false
        owner = "WP-99/BD-999"
        proof = "GATE-OTHER-01"
        summary = "Other."
        binary = "fquarry-verify"
        worlds = ["Sim"]
        handler_available = false
        effects = ["stdout"]
        input_schema = "other.v1"
        flags = ["--json"]
        options = []
        positionals = { name = "x", minimum = 0, maximum = 1 }
        aliases = ["check"]
        mutually_exclusive = [["json", "cell"]]
        examples = []
        "#,
    )
    .unwrap();
    doctor_with(|row| {
        let missing: Vec<_> = row.keys().filter(|k| !others.contains_key(*k)).collect();
        assert_eq!(missing, ["output_schema"]);
    });
    for (field, value) in &others {
        let changed = doctor_with(|row| {
            let old = row.insert(field.clone(), value.clone());
            assert_ne!(old.as_ref(), Some(value), "{field}");
        });
        assert_ne!(digest(&changed, SCOPE), right, "{field}");
    }
    for option in [
        r#"{ name = "other", value_name = "DIR" }"#,
        r#"{ name = "cell", value_name = "OTHER" }"#,
        r#"{ name = "cell", value_name = "DIR", required = true }"#,
        r#"{ name = "cell", value_name = "DIR", aliases = ["other"] }"#,
        r#"{ name = "cell", value_name = "DIR", values = [{ value = "a", milestone = "M0" }] }"#,
    ] {
        let options: toml::Table = toml::from_str(&format!("options = [{option}]")).unwrap();
        let changed = doctor_with(|row| {
            row.insert("options".into(), options["options"].clone());
        });
        assert_ne!(digest(&changed, SCOPE), right, "{option}");
    }

    let edition = VERBS.replacen("edition = \"", "edition = \"other-", 1);
    assert_ne!(digest(&edition, SCOPE), right);
    for (from, to) in [
        ("edition = \"", "edition = \"other-"),
        ("verbs = [", "verbs = [\n    \"not.yet-described\","),
        ("milestone = \"M0\"", "milestone = \"M1\""),
    ] {
        let scope = SCOPE.replacen(from, to, 1);
        assert_ne!(scope, SCOPE);
        assert_ne!(digest(VERBS, &scope), right, "{to}");
    }
}

#[test]
fn a_row_of_m1_is_admitted_at_m1_only_with_its_own_binding() {
    let verbs = mutated(|document| {
        let rows = document["verbs"].as_array_mut().unwrap();
        let simulate = rows
            .iter_mut()
            .find(|row| row["id"].as_str() == Some("action.simulate"));
        simulate.unwrap()["active"] = true.into();
    });
    let unbound = SCOPE.replacen("milestone = \"M0\"", "milestone = \"M1\"", 1);
    let bound = unbound.replacen("verbs = [", "verbs = [\n    \"action.simulate\",", 1);
    let asked = args(&["action", "simulate", "--json"]);
    let at = |scope: &str| Registry::from_toml(&verbs, scope).unwrap();
    assert_eq!(at(&bound).parse(&asked).unwrap().id, "action.simulate");
    assert!(at(&unbound).find("action.simulate").is_none());
    assert!(at(&unbound).parse(&asked).is_err());
    // The same row and binding do nothing before M1.
    let early = SCOPE.replacen("verbs = [", "verbs = [\n    \"action.simulate\",", 1);
    assert!(at(&early).parse(&asked).is_err());
}

/// One or two words over a small alphabet, so that paths often share a beginning.
fn path() -> impl Strategy<Value = String> {
    "[a-c]{1,2}( [a-c]{1,2})?"
}

proptest! {
    #[test]
    fn only_the_paths_of_the_table_reach_a_command(
        rows in proptest::collection::vec(
            (path(), proptest::collection::vec(path(), 0..3), 0..5_usize, any::<bool>(), any::<bool>()),
            1..=64,
        ),
        asked in proptest::collection::vec(path(), 1..16),
        active in 0..5_usize,
    ) {
        let (mut verbs, mut bound) = (String::from("schema = \"fquarry.verbs.v1\"\nedition = \"made\"\n"), Vec::new());
        // Path to row id, or None for a row that the table must not hold.
        let mut expected = std::collections::BTreeMap::new();
        for (n, (command, aliases, milestone, is_active, is_bound)) in rows.into_iter().enumerate() {
            if expected.contains_key(&command) {
                continue;
            }
            let id = format!("row{n}");
            let reached = (is_active && is_bound && milestone <= active).then(|| id.clone());
            expected.insert(command.clone(), reached.clone());
            let mut own = Vec::new();
            for alias in aliases {
                if !expected.contains_key(&alias) {
                    expected.insert(alias.clone(), reached.clone());
                    own.push(alias);
                }
            }
            verbs += &format!(
                "\n[[verbs]]\nid = \"{id}\"\ncommand = \"{command}\"\nunlock_milestone = \"M{milestone}\"\n\
                 active = {is_active}\nowner = \"made\"\nproof = \"made\"\nsummary = \"made\"\n\
                 binary = \"fquarry\"\nworlds = [\"Sim\"]\nhandler_available = true\neffects = []\n\
                 input_schema = \"made\"\noutput_schema = \"fquarry.envelope.v1\"\naliases = {own:?}\n"
            );
            if is_bound {
                bound.push(id);
            }
        }
        let scope = format!(
            "milestone = \"M{active}\"\nedition = \"made\"\napproved_change = \"made\"\nverbs = {bound:?}\n\
             required_exit_stages = []\npackages = []\n"
        );
        let registry = Registry::from_toml(&verbs, &scope).unwrap();
        for path in expected.keys().cloned().chain(asked) {
            let words: Vec<_> = path.split(' ').map(str::to_owned).collect();
            let found = registry.parse(&words).ok().map(|command| command.id);
            prop_assert_eq!(&found, expected.get(&path).unwrap_or(&None), "{}", path);
        }
    }
}
