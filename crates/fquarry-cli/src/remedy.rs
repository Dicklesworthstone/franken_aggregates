#![forbid(unsafe_code)]
//! `G-NEXT-1` remedy validator, cross-registry refusal-remedy join,
//! `FQUARRY-REF-492` parser-vs-registry parity check, and deterministic shell
//! completion emitter (WP-07 / BD-024.03, plan §12.5, §34.3, §34.5, §34.8).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WorldRef;
use fquarry_wire::envelope::{NextAction, ScopeKind};

use crate::catalog::RefusalDoc;
use crate::parser::CLI_USAGE;
use crate::registry::Registry;

/// Owning-route + original-identity pin for exit-9 (`FQUARRY-REF-310`) recovery
/// projections (`INV-SURF-3`, §12.5, §12.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exit9RecoveryPin {
    /// Original occurrence identity that must be preserved verbatim.
    pub original_occurrence: String,
    /// Optional local cell path bound into the Sim intake route.
    pub cell: Option<String>,
    /// Permitted owning recovery routes (at M0: `"action status"` and `"intake"` with `--recover`).
    pub allowed_routes: BTreeSet<String>,
}

impl Exit9RecoveryPin {
    /// M0 Sim intake / `FQUARRY-REF-310` pin (`action status` or `intake --recover`).
    pub fn sim_m0(original_occurrence: impl Into<String>, cell: Option<String>) -> Self {
        Self {
            original_occurrence: original_occurrence.into(),
            cell,
            allowed_routes: BTreeSet::from(["action status".to_owned(), "intake".to_owned()]),
        }
    }
}

/// Active role, world, route-availability, and visibility context evaluated by `G-NEXT-1`.
#[derive(Clone, Debug)]
pub struct RemedyScopeContext {
    pub world: WorldRef,
    pub allowed_scopes: Vec<ScopeKind>,
    pub disabled_routes: BTreeSet<String>,
    pub hidden_refs: BTreeSet<String>,
    pub exit9_pin: Option<Exit9RecoveryPin>,
}

impl RemedyScopeContext {
    /// Default M0 full-scope context for the given world.
    pub fn for_world(world: WorldRef) -> Self {
        let mut allowed_scopes = vec![ScopeKind::PublicRead, ScopeKind::ScopedRead];
        match world {
            WorldRef::Sim => {
                allowed_scopes.push(ScopeKind::SimMandate);
                allowed_scopes.push(ScopeKind::OwnerAction);
            }
            WorldRef::Shadow => {
                allowed_scopes.push(ScopeKind::TenantRead);
            }
            WorldRef::Replay | WorldRef::Reality => {}
        }
        Self {
            world,
            allowed_scopes,
            disabled_routes: BTreeSet::new(),
            hidden_refs: BTreeSet::new(),
            exit9_pin: None,
        }
    }

    /// Minimal public-read-only privilege context (reduced-privilege control).
    pub fn public_read_only(world: WorldRef) -> Self {
        Self {
            world,
            allowed_scopes: vec![ScopeKind::PublicRead],
            disabled_routes: BTreeSet::new(),
            hidden_refs: BTreeSet::new(),
            exit9_pin: None,
        }
    }
}

/// Typed `G-NEXT-1` rejection reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemedyRejection {
    WrongBinary(Option<String>),
    ParseFailed(String),
    RouteNotFound(String),
    RouteDisabled(String),
    WorldNotPermitted {
        route: String,
        world: String,
    },
    ScopeNotPermitted {
        route: String,
        required: ScopeKind,
    },
    HiddenReferenceRedacted {
        route: String,
    },
    UntrustedTextInjection {
        token: String,
    },
    Exit9WrongRoute {
        observed: String,
    },
    Exit9MissingRecoverFlag,
    Exit9SubstitutedIdentity {
        expected: String,
        observed: Option<String>,
    },
    Exit9CellMismatch {
        expected: String,
        observed: Option<String>,
    },
}

impl fmt::Display for RemedyRejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongBinary(bin) => {
                write!(f, "remedy argv must start with `fquarry`, got {bin:?}")
            }
            Self::ParseFailed(msg) => write!(f, "remedy argv failed parser: {msg}"),
            Self::RouteNotFound(id) => write!(f, "remedy verb `{id}` absent from active registry"),
            Self::RouteDisabled(route) => write!(f, "remedy route `{route}` is disabled"),
            Self::WorldNotPermitted { route, world } => {
                write!(f, "remedy route `{route}` not permitted in world `{world}`")
            }
            Self::ScopeNotPermitted { route, required } => {
                write!(
                    f,
                    "remedy route `{route}` requires scope `{required:?}` outside active grant"
                )
            }
            Self::HiddenReferenceRedacted { route } => {
                write!(f, "remedy for `{route}` referenced an out-of-scope object")
            }
            Self::UntrustedTextInjection { token } => {
                write!(
                    f,
                    "remedy token contains untrusted/control syntax: `{token}`"
                )
            }
            Self::Exit9WrongRoute { observed } => {
                write!(f, "exit-9 recovery pointed at wrong route `{observed}`")
            }
            Self::Exit9MissingRecoverFlag => {
                write!(f, "exit-9 intake recovery must include `--recover`")
            }
            Self::Exit9SubstitutedIdentity { expected, observed } => write!(
                f,
                "exit-9 recovery substituted identity: expected `{expected}`, got {observed:?}"
            ),
            Self::Exit9CellMismatch { expected, observed } => write!(
                f,
                "exit-9 recovery cell mismatch: expected `{expected}`, got {observed:?}"
            ),
        }
    }
}

impl std::error::Error for RemedyRejection {}

fn world_label(world: WorldRef) -> &'static str {
    match world {
        WorldRef::Sim => "Sim",
        WorldRef::Replay => "Replay",
        WorldRef::Shadow => "Shadow",
        WorldRef::Reality => "Reality",
    }
}

fn contains_untrusted_shell_syntax(token: &str) -> bool {
    token.chars().any(char::is_control)
        || token.contains("$(")
        || token.contains('`')
        || token.contains("&&")
        || token.contains("||")
        || token.contains(';')
        || token.contains('|')
}

/// Validate one candidate `NextAction` against `G-NEXT-1` (`INV-SURF-3`,
/// `INV-SURF-11`, `INV-SURF-12`, `ADR-SURF-12`, §34.5).
pub fn validate_next_action(
    registry: &Registry,
    action: &NextAction,
    ctx: &RemedyScopeContext,
) -> Result<NextAction, RemedyRejection> {
    if action.argv.first().map(String::as_str) != Some("fquarry") {
        return Err(RemedyRejection::WrongBinary(action.argv.first().cloned()));
    }
    for token in &action.argv {
        if contains_untrusted_shell_syntax(token) {
            return Err(RemedyRejection::UntrustedTextInjection {
                token: token.clone(),
            });
        }
    }
    let parsed = registry
        .parse(&action.argv[1..])
        .map_err(RemedyRejection::ParseFailed)?;
    let verb = registry
        .find(&parsed.id)
        .ok_or_else(|| RemedyRejection::RouteNotFound(parsed.id.clone()))?;

    if !verb.handler_available
        || ctx.disabled_routes.contains(&verb.path)
        || ctx.disabled_routes.contains(&verb.id)
    {
        return Err(RemedyRejection::RouteDisabled(verb.path.clone()));
    }

    let active_world = world_label(ctx.world);
    if !verb.worlds.iter().any(|w| w == active_world) {
        return Err(RemedyRejection::WorldNotPermitted {
            route: verb.path.clone(),
            world: active_world.to_owned(),
        });
    }

    if !ctx.allowed_scopes.contains(&action.requires) {
        return Err(RemedyRejection::ScopeNotPermitted {
            route: verb.path.clone(),
            required: action.requires,
        });
    }

    // Redact any remedy carrying an out-of-scope / hidden reference (`INV-SURF-12`),
    // scanning parsed option values, positionals, AND raw argv tokens.
    for hidden in &ctx.hidden_refs {
        if hidden.is_empty() {
            continue;
        }
        let leaked_in_opt = parsed
            .options
            .values()
            .any(|v| v == hidden || v.contains(hidden.as_str()));
        let leaked_in_pos = parsed
            .positional
            .iter()
            .any(|v| v == hidden || v.contains(hidden.as_str()));
        let leaked_in_raw = action
            .argv
            .iter()
            .any(|v| v == hidden || v.contains(hidden.as_str()));
        if leaked_in_opt || leaked_in_pos || leaked_in_raw {
            return Err(RemedyRejection::HiddenReferenceRedacted {
                route: verb.path.clone(),
            });
        }
    }

    // Enforce exit-9 owning-route and exact original-identity pinning (`INV-SURF-3`).
    if let Some(pin) = &ctx.exit9_pin {
        if !pin.allowed_routes.contains(&parsed.path) {
            return Err(RemedyRejection::Exit9WrongRoute {
                observed: parsed.path,
            });
        }
        if parsed.path == "intake" && !parsed.flags.contains("recover") {
            return Err(RemedyRejection::Exit9MissingRecoverFlag);
        }
        let observed_occ = parsed.options.get("occurrence").cloned();
        if observed_occ.as_deref() != Some(pin.original_occurrence.as_str()) {
            return Err(RemedyRejection::Exit9SubstitutedIdentity {
                expected: pin.original_occurrence.clone(),
                observed: observed_occ,
            });
        }
        if let Some(expected_cell) = &pin.cell {
            let observed_cell = parsed.options.get("cell").cloned();
            if observed_cell.as_deref() != Some(expected_cell.as_str()) {
                return Err(RemedyRejection::Exit9CellMismatch {
                    expected: expected_cell.clone(),
                    observed: observed_cell,
                });
            }
        }
    }

    Ok(action.clone())
}

/// Filter a vector of candidate `NextAction`s under `G-NEXT-1`, keeping only
/// actions that parse, match world/role visibility, carry no hidden references,
/// and satisfy any exit-9 identity pin.
pub fn filter_next_actions(
    registry: &Registry,
    actions: Vec<NextAction>,
    ctx: &RemedyScopeContext,
) -> Vec<NextAction> {
    actions
        .into_iter()
        .filter_map(|action| validate_next_action(registry, &action, ctx).ok())
        .collect()
}

/// Report returned by the `BD-002` ↔ `BD-007` cross-registry M0 remedy join.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemedyJoinReport {
    pub total_refusals: usize,
    pub m0_remedies_checked: usize,
    pub contextual_cell_remedies: Vec<String>,
    pub checked_codes: Vec<String>,
}

/// Failure discovered while joining `registries/refusals.toml` to `registries/verbs.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemedyJoinFailure {
    pub code: String,
    pub remedy: String,
    pub detail: String,
}

impl fmt::Display for RemedyJoinFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (`{}`): {}", self.code, self.remedy, self.detail)
    }
}

fn instantiate_placeholder(token: &str) -> String {
    match token {
        "NAME" => "triage".to_owned(),
        "ID" | "<id>" => "example-id".to_owned(),
        "<ref>" => "example-ref".to_owned(),
        "<path>" | "<p>" | "<manifest>" => "/tmp/example.json".to_owned(),
        "HEAD" => "0".repeat(64),
        "L" => "RL-AGG-01".to_owned(),
        other if other.starts_with('<') && other.ends_with('>') => "example-arg".to_owned(),
        other => other.to_owned(),
    }
}

/// Cross-registry join (`BD-024.03`, `INV-SURF-11`, `G-SCOPE-1`):
/// verify that EVERY M0-admitted refusal row's `remedy` template parses cleanly
/// under `registry.parse` and resolves to `row.remedy_route`.
pub fn check_m0_refusal_remedy_join(
    registry: &Registry,
    refusals: &BTreeMap<String, RefusalDoc>,
) -> Result<RemedyJoinReport, Vec<RemedyJoinFailure>> {
    let mut checked_codes = Vec::new();
    let mut contextual_cell_remedies = Vec::new();
    let mut failures = Vec::new();

    for (code, row) in refusals {
        if row.remedy_min_milestone != "M0" {
            continue;
        }
        let raw_tokens: Vec<String> = row
            .remedy
            .split_whitespace()
            .map(instantiate_placeholder)
            .collect();
        if raw_tokens.first().map(String::as_str) != Some("fquarry") {
            failures.push(RemedyJoinFailure {
                code: code.clone(),
                remedy: row.remedy.clone(),
                detail: "M0 refusal remedy must begin with `fquarry`".into(),
            });
            continue;
        }
        let mut argv: Vec<String> = raw_tokens[1..].to_vec();
        // `action.status` requires `--cell DIR` at the local CLI parser boundary
        // while `refusals.toml` carries the abstract plan template
        // `fquarry action status --occurrence <id>` (§33.7). Supply the explicit
        // synthetic cell flag only for `action.status` and record it transparently.
        if row.remedy_route == "action.status"
            && !argv
                .iter()
                .any(|a| a == "--cell" || a.starts_with("--cell="))
        {
            argv.push("--cell".to_owned());
            argv.push("/synthetic-cell".to_owned());
            contextual_cell_remedies.push(code.clone());
        }
        match registry.parse(&argv) {
            Ok(parsed) => {
                if parsed.id != row.remedy_route {
                    failures.push(RemedyJoinFailure {
                        code: code.clone(),
                        remedy: row.remedy.clone(),
                        detail: format!(
                            "parsed verb `{}` != registered remedy_route `{}`",
                            parsed.id, row.remedy_route
                        ),
                    });
                } else if registry
                    .find(&parsed.id)
                    .is_none_or(|verb| !verb.handler_available)
                {
                    failures.push(RemedyJoinFailure {
                        code: code.clone(),
                        remedy: row.remedy.clone(),
                        detail: format!("route `{}` has handler_available=false at M0", parsed.id),
                    });
                } else {
                    checked_codes.push(code.clone());
                }
            }
            Err(err) => {
                failures.push(RemedyJoinFailure {
                    code: code.clone(),
                    remedy: row.remedy.clone(),
                    detail: format!("failed to parse under active M0 parser: {err}"),
                });
            }
        }
    }

    if !failures.is_empty() {
        return Err(failures);
    }

    Ok(RemedyJoinReport {
        total_refusals: refusals.len(),
        m0_remedies_checked: checked_codes.len(),
        contextual_cell_remedies,
        checked_codes,
    })
}

/// Check `BD-002` ↔ `BD-007` parity for `FQUARRY-REF-492` (`BD-024.03`):
/// parser constant code/exit and remedy templates equal the registered row.
pub fn check_ref492_parity(refusals: &BTreeMap<String, RefusalDoc>) -> Result<(), String> {
    if CLI_USAGE.code != "FQUARRY-REF-492" || CLI_USAGE.exit != 2 {
        return Err(format!(
            "parser CLI_USAGE constant drifted: code=`{}`, exit={}",
            CLI_USAGE.code, CLI_USAGE.exit
        ));
    }
    let row = refusals
        .get(CLI_USAGE.code)
        .ok_or_else(|| "FQUARRY-REF-492 absent from refusal registry".to_owned())?;
    if row.exit != CLI_USAGE.exit {
        return Err(format!(
            "FQUARRY-REF-492 exit mismatch: parser={}, registry={}",
            CLI_USAGE.exit, row.exit
        ));
    }
    if row.remedy != "fquarry robot-docs verb NAME" {
        return Err(format!(
            "FQUARRY-REF-492 remedy mismatch: expected `fquarry robot-docs verb NAME`, got `{}`",
            row.remedy
        ));
    }
    if row.remedy_route != "robot-docs.verb" {
        return Err(format!(
            "FQUARRY-REF-492 remedy_route mismatch: expected `robot-docs.verb`, got `{}`",
            row.remedy_route
        ));
    }
    if row.docs != "fquarry robot-docs refusal FQUARRY-REF-492" {
        return Err(format!("FQUARRY-REF-492 docs mismatch: got `{}`", row.docs));
    }
    Ok(())
}

/// Supported shell completion targets (`ADR-SURF-11`, `BD-024.03`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionShell {
    Bash,
    Zsh,
}

/// Active command paths and their accepted flags/options extracted strictly from
/// the active milestone `Registry` (never future or other-binary verbs).
pub fn active_completion_entries(registry: &Registry) -> BTreeMap<String, Vec<String>> {
    let mut entries = BTreeMap::new();
    for verb in registry.verbs() {
        let mut opts = BTreeSet::new();
        for flag in &verb.flags {
            opts.insert(flag.clone());
        }
        for opt in &verb.options {
            for name in std::iter::once(&opt.name).chain(&opt.aliases) {
                opts.insert(format!("--{name}"));
            }
        }
        let sorted: Vec<String> = opts.into_iter().collect();
        entries.insert(verb.path.clone(), sorted.clone());
        for alias in &verb.aliases {
            entries.insert(alias.clone(), sorted.clone());
        }
    }
    entries
}

/// Generate deterministic, byte-stable shell completion output directly from the
/// active milestone `Registry` (`ADR-SURF-11`, `BD-024.03`).
///
/// Only verbs admitted at the active milestone appear in the output; future or
/// excluded verbs (`action simulate`, `gym confirm status`, `site cockpit`) are
/// never emitted.
pub fn generate_completions(registry: &Registry, shell: CompletionShell) -> String {
    let entries = active_completion_entries(registry);
    let mut top_level = BTreeSet::new();
    for path in entries.keys() {
        if let Some(first) = path.split_whitespace().next() {
            top_level.insert(first.to_owned());
        }
    }
    let top_words: Vec<String> = top_level.into_iter().collect();
    let digest_val = registry.digest();
    let digest = digest_val.as_str();
    let milestone = format!("{:?}", registry.milestone());

    match shell {
        CompletionShell::Bash => {
            let mut out = String::new();
            out.push_str("# Generated by fquarry-cli::remedy (ADR-SURF-11, BD-024.03)\n");
            out.push_str(&format!(
                "# Milestone: {milestone} | Registry digest: {digest}\n"
            ));
            out.push_str("_fquarry_completions() {\n");
            out.push_str("  local cur=\"${COMP_WORDS[COMP_CWORD]}\"\n");
            out.push_str("  local cmd=\"${COMP_WORDS[*]:1:COMP_CWORD-1}\"\n");
            out.push_str("  case \"$cmd\" in\n");
            out.push_str(&format!(
                "    \"\") COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") ) ;;\n",
                top_words.join(" ")
            ));
            for (path, opts) in &entries {
                out.push_str(&format!(
                    "    \"{path}\") COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") ) ;;\n",
                    opts.join(" ")
                ));
            }
            // Subcommand discovery for multi-word prefixes (e.g. `claim`, `data`, `forecast`, `ledger`, `robot-docs`).
            let mut prefixes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for path in entries.keys() {
                let parts: Vec<&str> = path.split_whitespace().collect();
                for split in 1..parts.len() {
                    let prefix = parts[..split].join(" ");
                    let next = parts[split].to_owned();
                    prefixes.entry(prefix).or_default().insert(next);
                }
            }
            for (prefix, subs) in prefixes {
                if !entries.contains_key(&prefix) {
                    let list: Vec<String> = subs.into_iter().collect();
                    out.push_str(&format!(
                        "    \"{prefix}\") COMPREPLY=( $(compgen -W \"{}\" -- \"$cur\") ) ;;\n",
                        list.join(" ")
                    ));
                }
            }
            out.push_str("    *) COMPREPLY=() ;;\n");
            out.push_str("  esac\n");
            out.push_str("}\n");
            out.push_str("complete -F _fquarry_completions fquarry\n");
            out
        }
        CompletionShell::Zsh => {
            let mut out = String::new();
            out.push_str("#compdef fquarry\n");
            out.push_str("# Generated by fquarry-cli::remedy (ADR-SURF-11, BD-024.03)\n");
            out.push_str(&format!(
                "# Milestone: {milestone} | Registry digest: {digest}\n"
            ));
            out.push_str("_fquarry() {\n");
            out.push_str("  local prefix=\"${words[2,CURRENT-1]}\"\n");
            out.push_str("  case \"$prefix\" in\n");
            out.push_str(&format!(
                "    \"\") compadd -- {} ;;\n",
                top_words.join(" ")
            ));
            for (path, opts) in &entries {
                out.push_str(&format!(
                    "    \"{path}\") compadd -- {} ;;\n",
                    opts.join(" ")
                ));
            }
            let mut prefixes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for path in entries.keys() {
                let parts: Vec<&str> = path.split_whitespace().collect();
                for split in 1..parts.len() {
                    let prefix = parts[..split].join(" ");
                    let next = parts[split].to_owned();
                    prefixes.entry(prefix).or_default().insert(next);
                }
            }
            for (prefix, subs) in prefixes {
                if !entries.contains_key(&prefix) {
                    let list: Vec<String> = subs.into_iter().collect();
                    out.push_str(&format!(
                        "    \"{prefix}\") compadd -- {} ;;\n",
                        list.join(" ")
                    ));
                }
            }
            out.push_str("    *) ;;\n");
            out.push_str("  esac\n");
            out.push_str("}\n");
            out.push_str("compdef _fquarry fquarry\n");
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    #[test]
    fn m0_refusal_remedy_join_and_ref492_parity_pass_on_embedded_registries() {
        let registry = Registry::embedded().expect("embedded registry");
        let refusals = catalog::refusals().expect("refusals");
        let report = check_m0_refusal_remedy_join(&registry, &refusals)
            .expect("every M0 refusal remedy parses cleanly");
        assert!(report.m0_remedies_checked >= 50);
        assert_eq!(report.total_refusals, 143);
        check_ref492_parity(&refusals).expect("FQUARRY-REF-492 parity");
    }

    #[test]
    fn planted_unparseable_remedy_and_mutated_ref492_exit_are_caught() {
        let registry = Registry::embedded().expect("embedded registry");
        let mut refusals = catalog::refusals().expect("refusals");
        refusals.get_mut("FQUARRY-REF-202").unwrap().remedy =
            "fquarry action simulate --bogus-flag".to_owned();
        let errs = check_m0_refusal_remedy_join(&registry, &refusals)
            .expect_err("planted unparseable remedy must fail");
        assert!(errs.iter().any(|e| e.code == "FQUARRY-REF-202"));

        let mut bad492 = catalog::refusals().expect("refusals");
        bad492.get_mut("FQUARRY-REF-492").unwrap().exit = 4;
        assert!(check_ref492_parity(&bad492).is_err());
    }

    #[test]
    fn g_next_1_enforces_privilege_disabled_route_hidden_ref_and_exit9_pin() {
        let registry = Registry::embedded().expect("embedded registry");

        // Hidden ref redacted
        let mut ctx = RemedyScopeContext::for_world(WorldRef::Sim);
        ctx.hidden_refs.insert("secret-claim-77".into());
        let hidden = NextAction {
            argv: vec![
                "fquarry".into(),
                "claim".into(),
                "explain".into(),
                "--ref".into(),
                "secret-claim-77".into(),
            ],
            requires: ScopeKind::ScopedRead,
        };
        assert_eq!(
            validate_next_action(&registry, &hidden, &ctx),
            Err(RemedyRejection::HiddenReferenceRedacted {
                route: "claim explain".into()
            })
        );

        // Inline `--ref=...` hidden ref is also caught via raw argv scan
        let inline_hidden = NextAction {
            argv: vec![
                "fquarry".into(),
                "claim".into(),
                "explain".into(),
                "--ref=secret-claim-77".into(),
            ],
            requires: ScopeKind::ScopedRead,
        };
        assert_eq!(
            validate_next_action(&registry, &inline_hidden, &ctx),
            Err(RemedyRejection::HiddenReferenceRedacted {
                route: "claim explain".into()
            })
        );

        // Reduced privilege blocks ScopedRead
        let low = RemedyScopeContext::public_read_only(WorldRef::Reality);
        let scoped = NextAction {
            argv: vec![
                "fquarry".into(),
                "claim".into(),
                "explain".into(),
                "--ref".into(),
                "public-ok".into(),
            ],
            requires: ScopeKind::ScopedRead,
        };
        assert!(matches!(
            validate_next_action(&registry, &scoped, &low),
            Err(RemedyRejection::ScopeNotPermitted { .. })
        ));

        // Disabled route rejected
        let mut dis = RemedyScopeContext::for_world(WorldRef::Reality);
        dis.disabled_routes.insert("forecast lanes".into());
        let fl = NextAction {
            argv: vec!["fquarry".into(), "forecast".into(), "lanes".into()],
            requires: ScopeKind::PublicRead,
        };
        assert!(matches!(
            validate_next_action(&registry, &fl, &dis),
            Err(RemedyRejection::RouteDisabled(_))
        ));

        // Exit-9 pin accepts exact original occurrence and rejects wrong route or substituted ID
        let mut e9 = RemedyScopeContext::for_world(WorldRef::Sim);
        e9.exit9_pin = Some(Exit9RecoveryPin::sim_m0(
            "occ-orig-1",
            Some("/synthetic-cell".into()),
        ));
        let ok_e9 = NextAction {
            argv: vec![
                "fquarry".into(),
                "action".into(),
                "status".into(),
                "--cell".into(),
                "/synthetic-cell".into(),
                "--occurrence".into(),
                "occ-orig-1".into(),
            ],
            requires: ScopeKind::ScopedRead,
        };
        assert!(validate_next_action(&registry, &ok_e9, &e9).is_ok());

        let wrong_route = NextAction {
            argv: vec!["fquarry".into(), "doctor".into(), "--json".into()],
            requires: ScopeKind::PublicRead,
        };
        assert!(matches!(
            validate_next_action(&registry, &wrong_route, &e9),
            Err(RemedyRejection::Exit9WrongRoute { .. })
        ));

        let subst_id = NextAction {
            argv: vec![
                "fquarry".into(),
                "action".into(),
                "status".into(),
                "--cell".into(),
                "/synthetic-cell".into(),
                "--occurrence".into(),
                "occ-substituted-2".into(),
            ],
            requires: ScopeKind::ScopedRead,
        };
        assert!(matches!(
            validate_next_action(&registry, &subst_id, &e9),
            Err(RemedyRejection::Exit9SubstitutedIdentity { .. })
        ));
    }

    #[test]
    fn completions_are_byte_stable_and_omit_absent_future_verbs() {
        let registry = Registry::embedded().expect("embedded registry");
        for shell in [CompletionShell::Bash, CompletionShell::Zsh] {
            let a = generate_completions(&registry, shell);
            let b = generate_completions(&registry, shell);
            assert_eq!(a, b);
            assert!(!a.contains("action simulate"));
            assert!(!a.contains("gym confirm status"));
            assert!(!a.contains("site cockpit"));
            assert!(a.contains("forecast lanes"));
            assert!(a.contains("claim explain"));
            // Intermediate multi-word prefixes complete subcommands in BOTH Bash and Zsh
            assert!(a.contains("\"data dialect\""));
            assert!(a.contains("\"forecast\""));
            assert!(a.contains("\"robot-docs\""));
        }
        let zsh = generate_completions(&registry, CompletionShell::Zsh);
        assert!(!zsh.contains("local -a commands"));
        assert!(zsh.contains("local prefix=\"${words[2,CURRENT-1]}\""));
    }

    #[test]
    fn remedy_join_handles_inline_cell_equals_syntax_for_action_status() {
        let registry = Registry::embedded().expect("embedded registry");
        let mut refusals = catalog::refusals().expect("refusals");
        refusals.get_mut("FQUARRY-REF-310").unwrap().remedy =
            "fquarry action status --cell=/custom-cell --occurrence <id>".to_owned();
        let report = check_m0_refusal_remedy_join(&registry, &refusals)
            .expect("inline --cell= must not duplicate --cell");
        assert!(
            !report
                .contextual_cell_remedies
                .iter()
                .any(|c| c == "FQUARRY-REF-310")
        );
    }
}
