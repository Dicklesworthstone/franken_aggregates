//! `xtask gen-verbs` (BD-002): the same registries give the same table, a changed table is found, and the scope binds
//! the command roster that the plan lists for M0.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use fquarry_core::verbs::VerbRegistry;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::Value;
use tempfile::TempDir;
use xtask::gen_verbs::{DEFAULT_GENERATED_VERBS_REL, generate_verbs_module_source, table_drift};

const VERBS: &str = include_str!("../../../registries/verbs.toml");
const SCOPE: &str = include_str!("../../../registries/scope.toml");

/// Plan §34.7, "DESIGN (M0 verb roster, ADR-SCOPE-02)", copied by hand.
const ROSTER_34_7: [&str; 40] = [
    // The entry points of the table, without `site cockpit`.
    "triage",
    "next",
    "capabilities",
    "robot-docs.tour",
    "robot-docs.verb",
    "robot-docs.refusal",
    "robot-docs.schemas",
    "doctor",
    "claim.explain",
    "verify.bundle",
    "verify.journal",
    // The routes of §§8.6, 9.6 and 13.6, and `forecast lanes`.
    "claim.show",
    "claim.trace",
    "claim.absence",
    "unit.explain",
    "time.cut",
    "ledger.show",
    "ledger.trace",
    "ledger.verify",
    "ledger.replay",
    "forecast.lanes",
    // §11.6
    "forecast.register",
    "forecast.due",
    "forecast.show",
    "forecast.score",
    "forecast.resolve",
    "forecast.audit",
    // §38.6
    "data.catalog",
    "data.dialect.list",
    "data.export",
    "data.license-check",
    "data.notice",
    "data.quarantine",
    "data.verify",
    "corpus.audit",
    "corpus.build",
    "policy.rider-status",
    // BD-010, and the mirror's command in the ingest closure.
    "intake",
    "action.status",
    "mirror.fetch",
];

/// The rows that BD-002 writes, one owner per row: the entry points that BD-024.03 wires, the verifier's bundle
/// command, and the M1 row that has to stay unreachable at M0.
const ROWS_OF_BD_002: [&str; 10] = [
    "triage",
    "next",
    "capabilities",
    "robot-docs.tour",
    "robot-docs.verb",
    "robot-docs.refusal",
    "robot-docs.schemas",
    "doctor",
    "verify.bundle",
    "action.simulate",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gen_verbs(words: &[&str], cwd: &Path, env: &[(&str, &str)]) -> (i32, Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("gen-verbs")
        .args(words)
        .current_dir(cwd)
        .envs(env.iter().copied())
        .output()
        .expect("xtask starts");
    let report = serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output.status.code().expect("an exit code"), report)
}

/// A tree with the two registries and a table made from them.
fn tree() -> TempDir {
    let tree = tempfile::tempdir().unwrap();
    fs::create_dir(tree.path().join("registries")).unwrap();
    fs::write(tree.path().join("registries/verbs.toml"), VERBS).unwrap();
    fs::write(tree.path().join("registries/scope.toml"), SCOPE).unwrap();
    let (exit, report) = gen_verbs(&[], tree.path(), &[]);
    assert_eq!((exit, &report["status"]), (0, &Value::from("written")));
    tree
}

#[test]
fn the_table_in_the_tree_is_the_one_of_the_registries() {
    let root = repo();
    let (exit, report) = gen_verbs(&["--check"], &root, &[]);
    assert_eq!((exit, &report["status"]), (0, &Value::from("up_to_date")));
    assert_eq!(report["refusal_code"], Value::Null);
    assert_eq!(report["missing_bindings"], Value::Array(Vec::new()));
    let view = VerbRegistry::from_toml(VERBS, SCOPE).unwrap();
    assert_eq!(report["executable"], view.verbs().len());
    assert_eq!(report["effective_digest"], view.digest().as_str());
    assert_eq!(table_drift(&root), None);
}

#[test]
fn ten_runs_under_other_environments_write_the_same_bytes() {
    let source = tree();
    let expected = fs::read(source.path().join(DEFAULT_GENERATED_VERBS_REL)).unwrap();
    let root = source.path().to_str().unwrap();
    let zones = [
        "UTC",
        "Pacific/Kiritimati",
        "America/Chicago",
        "Asia/Kathmandu",
        "",
    ];
    let languages = ["C", "de_DE.UTF-8", "tr_TR.UTF-8"];
    // Each run is a process of its own, so each has another hash seed.
    for run in 0..10 {
        let cwd = tempfile::tempdir().unwrap();
        let env = [
            ("TZ", zones[run % zones.len()]),
            ("LANG", languages[run % languages.len()]),
            ("LC_ALL", languages[run % languages.len()]),
        ];
        let (exit, _) = gen_verbs(&["--root", root, "--out", "table.rs"], cwd.path(), &env);
        assert_eq!(exit, 0);
        assert_eq!(
            fs::read(cwd.path().join("table.rs")).unwrap(),
            expected,
            "run {run}"
        );
    }
}

#[test]
fn a_changed_or_missing_table_is_found_and_left_as_it_is() {
    let tree = tree();
    let table = tree.path().join(DEFAULT_GENERATED_VERBS_REL);
    let right = fs::read_to_string(&table).unwrap();
    assert_eq!(table_drift(tree.path()), None);
    // The first command gets another effect; a row of M1 says that it is one of M0; the file loses its last byte.
    let (before, simulate) = right.split_at(right.find("id: \"action.simulate\"").unwrap());
    for changed in [
        right.replacen("\"stdout\"", "\"journal\"", 1),
        before.to_owned() + &simulate.replacen("milestone: M1", "milestone: M0", 1),
        right[..right.len() - 1].to_owned(),
    ] {
        assert_ne!(changed, right);
        fs::write(&table, &changed).unwrap();
        let (exit, report) = gen_verbs(&["--check"], tree.path(), &[]);
        assert_eq!((exit, &report["status"]), (8, &Value::from("drift")));
        assert_eq!(report["refusal_code"], "FQUARRY-REF-534");
        assert_ne!(report["found_digest"], report["table_digest"]);
        assert!(table_drift(tree.path()).unwrap().contains("drifted"));
        assert_eq!(fs::read_to_string(&table).unwrap(), changed);
    }
    let (exit, report) = gen_verbs(&["--check", "--out", "nothing.rs"], tree.path(), &[]);
    assert_eq!((exit, &report["status"]), (8, &Value::from("missing")));
    assert!(!tree.path().join("nothing.rs").exists());
}

#[test]
fn an_unreadable_registry_an_invalid_one_and_a_wrong_flag_each_have_their_exit() {
    let tree = tree();
    let refused = |words: &[&str]| {
        let (exit, report) = gen_verbs(words, tree.path(), &[]);
        (exit, report["refusal_code"].as_str().unwrap().to_owned())
    };
    assert_eq!(
        refused(&["--registry", "no-such.toml"]),
        (5, "FQUARRY-REF-235".to_owned())
    );
    fs::write(
        tree.path().join("invalid.toml"),
        VERBS.replacen("\"Sim\"", "\"Mars\"", 1),
    )
    .unwrap();
    assert_eq!(
        refused(&["--registry", "invalid.toml"]),
        (8, "FQUARRY-REF-534".to_owned())
    );
    for words in [&["--frobnicate"][..], &["--out"], &["--root"]] {
        assert_eq!(refused(words), (2, "FQUARRY-REF-492".to_owned()));
    }
}

/// What a scope binds that the roster does not have, and what it lacks.
fn roster_faults(scope: &str) -> (Vec<String>, Vec<String>) {
    let scope: toml::Value = toml::from_str(scope).unwrap();
    let bound: BTreeSet<_> = scope["verbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_owned())
        .collect();
    let roster: BTreeSet<_> = ROSTER_34_7.iter().map(|id| (*id).to_owned()).collect();
    assert_eq!(roster.len(), ROSTER_34_7.len());
    (
        bound.difference(&roster).cloned().collect(),
        roster.difference(&bound).cloned().collect(),
    )
}

#[test]
fn the_scope_binds_the_roster_of_the_plan() {
    let none = Vec::<String>::new();
    assert_eq!(roster_faults(SCOPE), (none.clone(), none.clone()));
    let planted = SCOPE.replacen("verbs = [", "verbs = [\n    \"site.cockpit\",", 1);
    assert_eq!(
        roster_faults(&planted),
        (vec!["site.cockpit".to_owned()], none.clone())
    );
    // A roster id without a row is also what the generator reports.
    assert_eq!(
        VerbRegistry::from_toml(VERBS, &planted)
            .unwrap()
            .missing_bindings(),
        ["site.cockpit"]
    );
    let removed = SCOPE.replacen("\"claim.explain\",", "", 1);
    assert_eq!(
        roster_faults(&removed),
        (none, vec!["claim.explain".to_owned()])
    );
    let view = VerbRegistry::from_toml(VERBS, &removed).unwrap();
    assert!(view.find("claim.explain").is_none());
}

#[test]
fn each_row_belongs_to_the_bead_that_wires_it() {
    let registry: toml::Value = toml::from_str(VERBS).unwrap();
    let owners: BTreeMap<_, _> = registry["verbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["id"].as_str().unwrap(), row["owner"].as_str().unwrap()))
        .collect();
    let bead = |id: &str| owners[id].split_once('/').unwrap().1;
    // BD-024.03 wires the entry points, BD-013 the verifier's command, and BD-049.01 the M1 command.
    let written_here: BTreeSet<_> = owners
        .keys()
        .copied()
        .filter(|id| matches!(bead(id), "BD-024.03" | "BD-013" | "BD-049.01"))
        .collect();
    assert_eq!(written_here, ROWS_OF_BD_002.into_iter().collect());
    assert_eq!(bead("claim.explain"), "BD-024.02");
}

#[derive(Clone, Debug)]
struct Row {
    milestone: usize,
    active: bool,
    bound: bool,
    worlds: Vec<&'static str>,
    aliases: usize,
    late_value: bool,
}

fn row() -> impl Strategy<Value = Row> {
    (
        0..5_usize,
        any::<bool>(),
        any::<bool>(),
        proptest::sample::subsequence(vec!["Sim", "Replay", "Shadow", "Reality"], 1..=4),
        0..3_usize,
        any::<bool>(),
    )
        .prop_map(
            |(milestone, active, bound, worlds, aliases, late_value)| Row {
                milestone,
                active,
                bound,
                worlds,
                aliases,
                late_value,
            },
        )
}

/// The row numbered `n`. Its own number keeps ids and paths apart.
fn row_toml(n: usize, row: &Row) -> String {
    let aliases: Vec<_> = (0..row.aliases)
        .map(|a| format!("\"other{a} noun{n}\""))
        .collect();
    let late = if row.late_value {
        ", { value = \"t4\", milestone = \"M4\" }"
    } else {
        ""
    };
    format!(
        "[[verbs]]\nid = \"noun{n}.verb\"\ncommand = \"noun{n} verb\"\nunlock_milestone = \"M{}\"\nactive = {}\n\
         owner = \"WP-01/BD-002\"\nproof = \"GATE-SCOPE-01\"\nsummary = \"Says \\\"{n}\\\".\"\nbinary = \"fquarry\"\n\
         worlds = {:?}\nhandler_available = false\neffects = [\"stdout\"]\ninput_schema = \"fquarry.argv.v1\"\n\
         output_schema = \"fquarry.envelope.v1\"\naliases = [{}]\noptions = [{{ name = \"tier\", value_name = \"TIER\", \
         values = [{{ value = \"t0\", milestone = \"M0\" }}{late}] }}]\n",
        row.milestone,
        row.active,
        row.worlds,
        aliases.join(", ")
    )
}

fn registry_toml(rows: impl Iterator<Item = String>) -> String {
    let rows: Vec<_> = rows.collect();
    format!(
        "schema = \"fquarry.verbs.v1\"\nedition = \"made\"\n\n{}",
        rows.join("\n")
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn the_order_of_the_rows_changes_no_byte(
        (rows, order) in vec(row(), 1..=64).prop_flat_map(|rows| {
            let order: Vec<_> = (0..rows.len()).collect();
            (Just(rows), Just(order).prop_shuffle())
        }),
        active in 0..5_usize,
    ) {
        let bound: Vec<_> = (0..rows.len())
            .filter(|n| rows[*n].bound)
            .map(|n| format!("\"noun{n}.verb\""))
            .collect();
        let scope = format!(
            "milestone = \"M{active}\"\nedition = \"made\"\napproved_change = \"made\"\nverbs = [{}]\n\
             required_exit_stages = []\npackages = []\n",
            bound.join(", ")
        );
        let table = |order: &[usize]| {
            let toml = registry_toml(order.iter().map(|n| row_toml(*n, &rows[*n])));
            VerbRegistry::from_toml(&toml, &scope).unwrap()
        };
        let straight: Vec<_> = (0..rows.len()).collect();
        let view = table(&straight);
        let source = generate_verbs_module_source(&view);
        prop_assert_eq!(&source, &generate_verbs_module_source(&table(&order)));

        // The table holds a command exactly if it is active, bound and not above the milestone.
        let reachable: BTreeSet<_> = view.verbs().iter().map(|verb| verb.id.clone()).collect();
        for (n, row) in rows.iter().enumerate() {
            let id = format!("noun{n}.verb");
            prop_assert_eq!(
                reachable.contains(&id),
                row.active && row.bound && row.milestone <= active
            );
        }
        let (executable, above) = source.split_once("future_verbs: vec![").unwrap();
        prop_assert_eq!(executable.matches("VerbSpec {\n").count(), reachable.len());
        prop_assert_eq!(
            above.matches("VerbSpec {\n").count(),
            rows.iter().filter(|row| row.milestone > active).count()
        );
        // A value of M4 is in the table of M4 only.
        prop_assert!(active == 4 || !executable.contains("\"t4\""));
    }
}
