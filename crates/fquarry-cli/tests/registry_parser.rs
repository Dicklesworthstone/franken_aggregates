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
        .parse(&args(&["claim", "explain", "--ref", "example", "--input", "claim.json"]))
        .unwrap();
    for spelling in [
        args(&["claim", "explain", "example", "--input", "claim.json"]),
        args(&["claim", "why", "example", "--input=claim.json"]),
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
    let known = registry.parse(&args(&["action", "status", "--cell", "/synthetic-cell", "--occurrence", "original"])).unwrap();
    assert!(registry.find(&known.id).unwrap().handler_available);
}

#[test]
fn argv_budget_and_literal_values_do_not_expand_commands() {
    let registry = load();
    let parsed = registry.parse(&args(&[
        "unit", "explain", "--input", "$(echo unsafe);literal.json",
    ])).unwrap();
    assert_eq!(parsed.options["input"], "$(echo unsafe);literal.json");
    assert!(registry.parse(&vec!["--json".to_owned(); 129]).is_err());
    assert!(registry.parse(&args(&["unit", "explain", "--input", &"x".repeat(4097)])).is_err());
    let positional = registry.parse(&args(&["claim", "why", "--", "-literal"])).unwrap();
    assert_eq!(positional.options["ref"], "-literal");
}

#[test]
fn digest_is_stable_for_comments_and_row_order_but_binds_metadata() {
    let registry = load();
    let reversed = mutated(|document| {
        document["verbs"].as_array_mut().unwrap().reverse();
    });
    assert_eq!(registry.digest(), Registry::from_toml(&reversed, SCOPE).unwrap().digest());
    assert_eq!(
        registry.digest(),
        Registry::from_toml(&format!("# different comment\n{VERBS}"), SCOPE).unwrap().digest()
    );
    let changed = mutated(|document| {
        let row = document["verbs"].as_array_mut().unwrap()
            .iter_mut().find(|row| row["id"].as_str() == Some("doctor")).unwrap();
        row["summary"] = toml::Value::String("changed operational meaning".into());
    });
    assert_ne!(registry.digest(), Registry::from_toml(&changed, SCOPE).unwrap().digest());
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
        let a = rows.iter().find(|row| row["id"].as_str() == Some("doctor")).unwrap()["command"].clone();
        let b = rows.iter_mut().find(|row| row["id"].as_str() == Some("triage")).unwrap();
        b["aliases"] = toml::Value::Array(vec![a]);
    });
    assert!(Registry::from_toml(&collision, SCOPE).is_err());
    let orphan_alias = format!("{VERBS}\n[[aliases]]\nalias = \"orphan\"\ntarget_verb = \"missing\"\nactive = true\n");
    assert!(Registry::from_toml(&orphan_alias, SCOPE).is_err());
    let duplicate_table = format!("{VERBS}\n[aliases]\nunknown = true\n");
    assert!(Registry::from_toml(&duplicate_table, SCOPE).is_err());
}

#[test]
fn invalid_worlds_milestones_and_argument_schema_are_rejected() {
    for (field, value) in [
        ("worlds", toml::Value::Array(vec![])),
        ("worlds", toml::Value::Array(vec![toml::Value::String("Actuator".into())])),
        ("unlock_milestone", toml::Value::String("M5".into())),
        ("flags", toml::Value::Array(vec![
            toml::Value::String("--json".into()), toml::Value::String("--json".into()),
        ])),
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
        let unit = document["verbs"].as_array_mut().unwrap()
            .iter_mut().find(|row| row["id"].as_str() == Some("unit.explain")).unwrap();
        let options = unit["options"].as_array_mut().unwrap();
        let data: toml::Value = toml::from_str(
            "name = \"tier\"\nvalue_name = \"TIER\"\nrequired = true\nvalues = [{ value = \"t0\", milestone = \"M0\" }, { value = \"t1\", milestone = \"M1\" }]"
        ).unwrap();
        options.push(data);
    });
    let registry = Registry::from_toml(&bounded, SCOPE).unwrap();
    assert!(registry.parse(&args(&["unit", "explain", "--tier", "t0"])).is_ok());
    assert!(registry.parse(&args(&["unit", "explain", "--tier", "t1"])).is_err());
    assert!(registry.parse(&args(&["unit", "explain"])).is_err());
    let option = registry.find("unit.explain").unwrap().options.iter()
        .find(|option| option.name == "tier").unwrap();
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
    let command = load().parse(&args(&["unit", "explain", "--input", "-", "--json"])).unwrap();
    assert_eq!(command.options["input"], "-");
    assert!(command.flags.contains("json"));
    assert!(load().parse(&args(&["unit", "explain", "--input", "--json"])).is_err());
}

#[test]
fn help_is_declared_and_usable_without_required_positionals() {
    let registry = load();
    for row in registry.verbs() {
        let mut input: Vec<String> = row.path.split(' ').map(str::to_owned).collect();
        input.push("--help".into());
        let parsed = registry.parse(&input).unwrap();
        assert_eq!(parsed.id, row.id);
        assert!(parsed.flags.contains("help"));
    }
    assert!(registry.parse(&args(&["robot-docs", "verb"])).is_err());
    assert!(registry.parse(&args(&["robot-docs", "verb", "--help"])).is_ok());
    assert_eq!(registry.parse(&args(&["--help"])).unwrap().id, "triage");
}

#[test]
fn unit_plan_claim_selector_is_supported_without_duplicate_reference_forms() {
    let registry = load();
    let parsed = registry.parse(&args(&["unit", "explain", "--claim", "short-ton", "--show-card"])).unwrap();
    assert_eq!(parsed.options["claim"], "short-ton");
    assert!(registry.parse(&args(&[
        "unit", "explain", "--claim", "short-ton", "--ref", "short-ton",
    ])).is_err());
}
