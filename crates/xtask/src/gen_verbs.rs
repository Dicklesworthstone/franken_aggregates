//! `xtask gen-verbs`: writes the command table that the `fquarry` program is built with (BD-002, ADR-SURF-11).
//!
//! The table is `registries/verbs.toml` joined to `registries/scope.toml` by [`VerbRegistry::from_toml`]. The text
//! depends on those two files only: rows come in the order of their ids, and no time, folder, locale or hash seed
//! enters it. `--check` compares the table in the tree with a new one and writes nothing.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::verbs::{OptionSpec, REGISTRY_SCHEMA, VerbRegistry, VerbSpec};
use serde::Serialize;

use crate::canonical::{Digest, to_canonical_json_string};
use crate::scope::{
    EXIT_OK, EXIT_USAGE, EXIT_VERIFY_FAILURE, NEXT_ACTION_CLI_USAGE, NEXT_ACTION_SCOPE_DIVERGENCE,
    REFUSAL_CLI_USAGE, REFUSAL_SCOPE_DIVERGENCE,
};

pub const DEFAULT_VERBS_REGISTRY_REL: &str = "registries/verbs.toml";
pub const DEFAULT_SCOPE_REGISTRY_REL: &str = "registries/scope.toml";
pub const DEFAULT_GENERATED_VERBS_REL: &str = "crates/fquarry-cli/src/registry/generated.rs";

const EXIT_IO: i32 = 5;
const REFUSAL_IO: &str = "FQUARRY-REF-235";
const USAGE: &str = "Usage: xtask gen-verbs [--root <dir>] [--registry <path>] [--scope <path>] [--out <path>] \
                     [--check] [--json]";

/// What a run did, on stdout as one canonical JSON line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GenVerbsReport {
    pub schema: String,
    pub edition: String,
    pub scope_edition: String,
    pub milestone: String,
    /// `written`, `up_to_date`, `drift` or `missing`.
    pub status: String,
    pub exit_code: i32,
    pub refusal_code: Option<String>,
    pub output_path: String,
    /// Commands that the parser can reach.
    pub executable: usize,
    /// Registered for a later milestone, and therefore out of the parser.
    pub above_milestone: usize,
    /// Ids that the scope admits and no row describes yet.
    pub missing_bindings: Vec<String>,
    /// BLAKE3 of the two input files, of the effective view, and of the table that belongs to them.
    pub registry_digest: String,
    pub scope_digest: String,
    pub effective_digest: String,
    pub table_digest: String,
    /// BLAKE3 of the file that `--check` found.
    pub found_digest: Option<String>,
}

#[derive(Serialize)]
struct Refused<'a> {
    refusal_code: &'a str,
    exit_code: i32,
    why: &'a str,
    next_action: &'a str,
}

/// The table as Rust source.
pub fn generate_verbs_module_source(registry: &VerbRegistry) -> String {
    let table = registry.table();
    let mut out = String::with_capacity(64 * 1024);
    out.push_str(
        "//! GENERATED FILE. DO NOT EDIT BY HAND.\n\
         //!\n\
         //! `cargo run -p xtask -- gen-verbs` writes this file from `registries/verbs.toml` and `registries/scope.toml`\n\
         //! (BD-002, ADR-SURF-11). `xtask gen-verbs --check` and `xtask check-allowlist` refuse any other text.\n\
         \n\
         use fquarry_core::registry::ScopeMilestone::*;\n\
         use fquarry_core::verbs::{OptionSpec, PositionalSpec, VerbSpec, VerbTable};\n\
         \n\
         fn texts(words: &[&str]) -> Vec<String> {\n\
         \x20   words.iter().map(|word| (*word).to_owned()).collect()\n\
         }\n\
         \n\
         pub(super) fn table() -> VerbTable {\n\
         \x20   VerbTable {\n",
    );
    line(
        &mut out,
        2,
        &format!("edition: {}.to_owned(),", text(&table.edition)),
    );
    line(
        &mut out,
        2,
        &format!("scope_edition: {}.to_owned(),", text(&table.scope_edition)),
    );
    line(&mut out, 2, &format!("milestone: {},", table.milestone));
    line(
        &mut out,
        2,
        &format!("digest: {}.to_owned(),", text(&table.digest)),
    );
    verbs(&mut out, "verbs", &table.verbs);
    verbs(&mut out, "future_verbs", &table.future_verbs);
    line(
        &mut out,
        2,
        &format!("missing_bindings: {},", texts(&table.missing_bindings)),
    );
    out.push_str("    }\n}\n");
    out
}

fn verbs(out: &mut String, field: &str, rows: &[VerbSpec]) {
    line(out, 2, &format!("{field}: vec!["));
    for row in rows {
        verb(out, row);
    }
    line(out, 2, "],");
}

/// Every field by name, so that a new field of [`VerbSpec`] does not compile before it is written here.
fn verb(out: &mut String, row: &VerbSpec) {
    let VerbSpec {
        id,
        path,
        milestone,
        active,
        owner,
        proof,
        summary,
        binary,
        worlds,
        handler_available,
        effects,
        input_schema,
        output_schema,
        flags,
        options,
        positionals,
        aliases,
        mutually_exclusive,
        examples,
    } = row;
    line(out, 3, "VerbSpec {");
    for (name, value) in [("id", id), ("path", path)] {
        line(out, 4, &format!("{name}: {}.to_owned(),", text(value)));
    }
    line(out, 4, &format!("milestone: {milestone},"));
    line(out, 4, &format!("active: {active},"));
    for (name, value) in [
        ("owner", owner),
        ("proof", proof),
        ("summary", summary),
        ("binary", binary),
    ] {
        line(out, 4, &format!("{name}: {}.to_owned(),", text(value)));
    }
    line(out, 4, &format!("worlds: {},", texts(worlds)));
    line(out, 4, &format!("handler_available: {handler_available},"));
    line(out, 4, &format!("effects: {},", texts(effects)));
    for (name, value) in [
        ("input_schema", input_schema),
        ("output_schema", output_schema),
    ] {
        line(out, 4, &format!("{name}: {}.to_owned(),", text(value)));
    }
    line(out, 4, &format!("flags: {},", texts(flags)));
    line(out, 4, "options: vec![");
    for option in options {
        line(out, 5, &format!("{},", option_source(option)));
    }
    line(out, 4, "],");
    line(
        out,
        4,
        &format!(
            "positionals: PositionalSpec {{ name: {}.to_owned(), minimum: {}, maximum: {}, bind_option: {} }},",
            text(&positionals.name),
            positionals.minimum,
            positionals.maximum,
            positionals
                .bind_option
                .as_ref()
                .map_or("None".to_owned(), |name| format!(
                    "Some({}.to_owned())",
                    text(name)
                )),
        ),
    );
    line(out, 4, &format!("aliases: {},", texts(aliases)));
    for (name, lists) in [
        ("mutually_exclusive", mutually_exclusive),
        ("examples", examples),
    ] {
        let lists: Vec<_> = lists.iter().map(|words| texts(words)).collect();
        line(out, 4, &format!("{name}: vec![{}],", lists.join(", ")));
    }
    line(out, 3, "},");
}

fn option_source(option: &OptionSpec) -> String {
    let OptionSpec {
        name,
        aliases,
        value_name,
        required,
        values,
    } = option;
    let values = values.as_ref().map_or("None".to_owned(), |values| {
        let values: Vec<_> = values
            .iter()
            .map(|v| {
                format!(
                    "fquarry_core::verbs::OptionValue {{ value: {}.to_owned(), milestone: {} }}",
                    text(&v.value),
                    v.milestone
                )
            })
            .collect();
        format!("Some(vec![{}])", values.join(", "))
    });
    format!(
        "OptionSpec {{ name: {}.to_owned(), aliases: {}, value_name: {}.to_owned(), required: {required}, \
         values: {values} }}",
        text(name),
        texts(aliases),
        text(value_name),
    )
}

fn line(out: &mut String, depth: usize, text: &str) {
    let _ = writeln!(out, "{:width$}{text}", "", width = depth * 4);
}

/// A Rust string literal. `Debug` escapes quotes, backslashes and control characters as Rust reads them.
fn text(value: &str) -> String {
    format!("{value:?}")
}

fn texts(words: &[String]) -> String {
    if words.is_empty() {
        return "vec![]".to_owned();
    }
    let words: Vec<_> = words.iter().map(|word| text(word)).collect();
    format!("texts(&[{}])", words.join(", "))
}

/// Why the table in `root` is not the one of its registries, or `None`. A tree without either file has nothing to say.
pub fn table_drift(root: &Path) -> Option<String> {
    let generated = root.join(DEFAULT_GENERATED_VERBS_REL);
    let verbs = root.join(DEFAULT_VERBS_REGISTRY_REL);
    if !generated.exists() || !verbs.exists() {
        return None;
    }
    let read = |path: &Path| {
        fs::read_to_string(path).map_err(|e| format!("cannot read `{}`: {e}", path.display()))
    };
    let compare = || -> Result<Option<String>, String> {
        let registry = VerbRegistry::from_toml(
            &read(&verbs)?,
            &read(&root.join(DEFAULT_SCOPE_REGISTRY_REL))?,
        )?;
        let expected = generate_verbs_module_source(&registry);
        let found = read(&generated)?;
        Ok((found != expected).then(|| {
            format!(
                "generated command table `{DEFAULT_GENERATED_VERBS_REL}` drifted from `xtask gen-verbs` output \
                 (expected {}, found {})",
                Digest::of_bytes(expected.as_bytes()),
                Digest::of_bytes(found.as_bytes())
            )
        }))
    };
    compare().unwrap_or_else(Some)
}

pub fn run_cli(args: &[String]) -> i32 {
    let mut root = PathBuf::from(".");
    let (mut registry, mut scope, mut out) = (None, None, None);
    let mut check = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut path = || args.next().map(PathBuf::from);
        let slot = match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return EXIT_OK;
            }
            "--check" => {
                check = true;
                continue;
            }
            "--json" => continue,
            "--root" => match path() {
                Some(value) => {
                    root = value;
                    continue;
                }
                None => return usage("missing value for `--root`"),
            },
            "--registry" => &mut registry,
            "--scope" => &mut scope,
            "--out" => &mut out,
            other => return usage(&format!("unknown flag `{other}` for `gen-verbs`")),
        };
        match path() {
            Some(value) => *slot = Some(value),
            None => return usage(&format!("missing value for `{arg}`")),
        }
    }
    let registry = registry.unwrap_or_else(|| root.join(DEFAULT_VERBS_REGISTRY_REL));
    let scope = scope.unwrap_or_else(|| root.join(DEFAULT_SCOPE_REGISTRY_REL));
    let out = out.unwrap_or_else(|| root.join(DEFAULT_GENERATED_VERBS_REL));

    let [registry_text, scope_text] = match [&registry, &scope].map(fs::read_to_string) {
        [Ok(registry), Ok(scope)] => [registry, scope],
        [Err(e), _] => return io(&format!("cannot read `{}`: {e}", registry.display())),
        [_, Err(e)] => return io(&format!("cannot read `{}`: {e}", scope.display())),
    };
    let view = match VerbRegistry::from_toml(&registry_text, &scope_text) {
        Ok(view) => view,
        Err(why) => {
            return refuse(
                REFUSAL_SCOPE_DIVERGENCE,
                EXIT_VERIFY_FAILURE,
                &why,
                NEXT_ACTION_SCOPE_DIVERGENCE,
            );
        }
    };
    let source = generate_verbs_module_source(&view);
    let mut found_digest = None;
    let status = if check {
        match fs::read(&out) {
            Ok(found) if found == source.as_bytes() => "up_to_date",
            Ok(found) => {
                found_digest = Some(Digest::of_bytes(&found).to_string());
                "drift"
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing",
            Err(e) => return io(&format!("cannot read `{}`: {e}", out.display())),
        }
    } else {
        let written = out
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&out, &source));
        if let Err(e) = written {
            return io(&format!("cannot write `{}`: {e}", out.display()));
        }
        "written"
    };
    let holds = matches!(status, "written" | "up_to_date");
    let table = view.table();
    let report = GenVerbsReport {
        schema: REGISTRY_SCHEMA.to_owned(),
        edition: table.edition.clone(),
        scope_edition: table.scope_edition.clone(),
        milestone: table.milestone.to_string(),
        status: status.to_owned(),
        exit_code: if holds { EXIT_OK } else { EXIT_VERIFY_FAILURE },
        refusal_code: (!holds).then(|| REFUSAL_SCOPE_DIVERGENCE.to_owned()),
        output_path: out.display().to_string(),
        executable: table.verbs.len(),
        above_milestone: table.future_verbs.len(),
        missing_bindings: table.missing_bindings.clone(),
        registry_digest: Digest::of_bytes(registry_text.as_bytes()).to_string(),
        scope_digest: Digest::of_bytes(scope_text.as_bytes()).to_string(),
        effective_digest: table.digest.clone(),
        table_digest: Digest::of_bytes(source.as_bytes()).to_string(),
        found_digest,
    };
    print(&report, report.exit_code)
}

fn usage(why: &str) -> i32 {
    refuse(REFUSAL_CLI_USAGE, EXIT_USAGE, why, NEXT_ACTION_CLI_USAGE)
}

fn io(why: &str) -> i32 {
    refuse(REFUSAL_IO, EXIT_IO, why, NEXT_ACTION_SCOPE_DIVERGENCE)
}

fn refuse(refusal_code: &str, exit_code: i32, why: &str, next_action: &str) -> i32 {
    print(
        &Refused {
            refusal_code,
            exit_code,
            why,
            next_action,
        },
        exit_code,
    )
}

fn print<T: Serialize>(value: &T, exit_code: i32) -> i32 {
    match to_canonical_json_string(value) {
        Ok(json) => println!("{json}"),
        Err(e) => {
            eprintln!("cannot encode the report: {e}");
            return EXIT_IO;
        }
    }
    exit_code
}
