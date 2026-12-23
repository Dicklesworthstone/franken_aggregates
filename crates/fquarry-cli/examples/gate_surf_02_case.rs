#![forbid(unsafe_code)]
//! The remedy rules of `fquarry-cli` for what the shipped program has no option for: another role, a disabled route or
//! planted registry rows (GATE-SURF-01 M0, BD-024.03).
//!
//! `crates/xtask/examples/surf_01_case.rs` starts it as `remedy-rules` with the path of one question in JSON. It prints
//! the answer in one line of JSON.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_cli::catalog::{self, RefusalDoc};
use fquarry_cli::registry::Registry;
use fquarry_cli::remedy::{
    RemedyScopeContext, check_m0_refusal_remedy_join, check_ref492_parity, filter_next_actions,
};
use fquarry_core::refusal::RefusalCode;
use fquarry_wire::WorldRef;
use fquarry_wire::envelope::NextAction;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(tag = "ask", rename_all = "kebab-case", deny_unknown_fields)]
enum Question {
    /// For which codes someone still sees the M0 remedy.
    Permitted {
        world: WorldRef,
        #[serde(default)]
        public_read_only: bool,
        #[serde(default)]
        disabled_routes: BTreeSet<String>,
        #[serde(default)]
        hidden: BTreeSet<String>,
    },
    /// For which codes the M0 remedy does not reach its route.
    Failing {
        #[serde(default)]
        plant: BTreeMap<String, Planted>,
    },
    /// Whether the row for a usage error says what the parser does.
    UsageRow {
        #[serde(default)]
        plant: BTreeMap<String, Planted>,
    },
    /// Whether the verb registry is accepted, with this text at its end.
    Registry {
        #[serde(default)]
        append_to_verbs: String,
    },
}

/// What replaces a field of a refusal row.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Planted {
    exit: Option<u8>,
    remedy: Option<String>,
}

fn planted(plant: BTreeMap<String, Planted>) -> Result<BTreeMap<String, RefusalDoc>, String> {
    let mut rows = catalog::refusals()?;
    for (code, planted) in plant {
        let row = rows.get_mut(&code).ok_or("no such refusal")?;
        row.exit = planted.exit.unwrap_or(row.exit);
        row.remedy = planted.remedy.unwrap_or_else(|| row.remedy.clone());
    }
    Ok(rows)
}

fn answer(question: Question) -> Result<Value, String> {
    let registry = Registry::embedded()?;
    Ok(match question {
        Question::Permitted {
            world,
            public_read_only,
            disabled_routes,
            hidden,
        } => {
            let mut context = if public_read_only {
                RemedyScopeContext::public_read_only(world)
            } else {
                RemedyScopeContext::for_world(world)
            };
            context.disabled_routes = disabled_routes;
            context.hidden_refs = hidden;
            let seen = |code: &&RefusalCode| {
                let row = code.spec();
                let mut argv: Vec<String> = row.remedy.split(' ').map(str::to_owned).collect();
                if row.remedy_route == "action.status" {
                    argv.extend(["--cell", "cell"].map(str::to_owned));
                }
                let action = NextAction {
                    argv,
                    requires: row.remedy_scope,
                };
                row.remedy_min_milestone.as_str() == "M0"
                    && !filter_next_actions(&registry, vec![action], &context).is_empty()
            };
            let codes = RefusalCode::ALL.iter().filter(seen);
            json!(codes.map(|code| code.as_str()).collect::<Vec<_>>())
        }
        Question::Failing { plant } => {
            let failures = check_m0_refusal_remedy_join(&registry, &planted(plant)?).err();
            let failures = failures.into_iter().flatten();
            json!(failures.map(|failure| failure.code).collect::<Vec<_>>())
        }
        Question::UsageRow { plant } => json!(check_ref492_parity(&planted(plant)?).is_ok()),
        Question::Registry { append_to_verbs } => {
            let verbs = include_str!("../../../registries/verbs.toml").to_owned();
            let scope = include_str!("../../../registries/scope.toml");
            json!(Registry::from_toml(&(verbs + &append_to_verbs), scope).is_ok())
        }
    })
}

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).ok_or("usage: remedy-rules FILE")?;
    let question = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
    let question = serde_json::from_slice(&question).map_err(|e| format!("{path}: {e}"))?;
    println!("{}", answer(question)?);
    Ok(())
}
