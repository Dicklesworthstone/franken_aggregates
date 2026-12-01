#![forbid(unsafe_code)]
//! `fquarry-cli` — minimal BD-002 CLI entry point, generated executable verb table,
//! and strict `FMT-ENV-1` (`fquarry.envelope.v1`) exit-2 / exit-4 refusal path
//! (WP-01 / BD-002, plan §12.4, §12.5, §34.4, §34.7, §34.8).
//!
//! Boundary:
//! - Depends solely on `fquarry-wire`, `serde`, and `serde_json` at BD-002.
//! - Uses `NoClaimFlags::FALSE` exclusively (zero Lesson L14 no-claim flag string literals).
//! - Emits exit codes strictly from `fquarry_wire::envelope::ExitCode` (0, 2, 4; never 1).

#[path = "generated/verbs.rs"]
pub mod verbs;

use std::collections::BTreeMap;

use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{
    DegradeReason, ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire,
    NextAction, RefusalKind, RefusalView, RetryClass, ScopeKind, Status,
};
use fquarry_wire::exact::{BoundedCounter, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WorldRef};
use serde::{Deserialize, Serialize};

use crate::verbs::{
    ACTIVE_MILESTONE, EFFECTIVE_VERSION_HASH, EXECUTABLE_VERBS, GeneratedFlag, GeneratedVerb,
    REGISTRY_EDITION, VERBS_SCHEMA_VERSION,
};

/// Typed static refusal constant emitted by the generated CLI parser before BD-007 is upstream.
///
/// Equality between `FQUARRY_REF_492` and BD-007's registered `registries/refusals.toml` row
/// is verified in BD-024.03 (BD-002 AC #11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticRefusalSpec {
    pub code: &'static str,
    pub exit: ExitCode,
    pub kind: RefusalKind,
    pub retry: RetryClass,
    pub default_remedy: &'static str,
    pub docs: &'static str,
}

/// App. I.3 / §12.5 typed constant for CLI usage failures (exit 2).
pub const FQUARRY_REF_492: StaticRefusalSpec = StaticRefusalSpec {
    code: "FQUARRY-REF-492",
    exit: ExitCode::Usage,
    kind: RefusalKind::Usage,
    retry: RetryClass::FixInputAndRetry,
    default_remedy: "fquarry robot-docs verb NAME",
    docs: "CLI usage: unknown verb, flag or argument, or repeated single-valued reference",
};

/// §12.5 DESIGN remedy for an unknown or absent verb.
pub const UNKNOWN_VERB_REMEDY: &str = "fquarry robot-docs tour";

/// §36.6 / §34.7 typed constant for an active parser route whose integration is unavailable (exit 4).
pub const FQUARRY_REF_533: StaticRefusalSpec = StaticRefusalSpec {
    code: "FQUARRY-REF-533",
    exit: ExitCode::Degraded,
    kind: RefusalKind::Integration,
    retry: RetryClass::FixInputAndRetry,
    default_remedy: "fquarry robot-docs tour",
    docs: "Route or integration unavailable at active milestone",
};

/// Successful parse result against a generated verb table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand {
    pub verb: GeneratedVerb,
    pub matched_via_alias: bool,
    pub world: WorldRef,
    pub json_mode: bool,
    pub flags: BTreeMap<String, Vec<String>>,
    pub positionals: BTreeMap<String, Vec<String>>,
}

/// Maximum UTF-8 bytes of a single untrusted argv token echoed into `RefusalView.why` or stderr.
const MAX_DIAG_TOKEN_BYTES: usize = 128;

/// Maximum UTF-8 bytes of a rendered single-line diagnostic `why` string.
const MAX_DIAG_WHY_BYTES: usize = 512;

/// Maximum UTF-8 bytes of a rendered single-line stderr diagnostic.
const MAX_STDERR_LINE_BYTES: usize = 768;

/// Structured CLI usage failure category mapped unconditionally to `FQUARRY-REF-492` (exit 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseFailureKind {
    UnknownVerb,
    UnknownFlag,
    MissingFlagValue,
    UnexpectedFlagValue,
    RepeatedFlag,
    RepeatedSingleValuedRef,
    InvalidOptionValue,
    MissingRequiredFlag,
    UnexpectedArgument,
    MissingRequiredPositional,
    InvalidWorld,
    DisallowedWorld,
    InputBudgetExceeded,
}

/// Structured parse refusal with exact §12.5 recovery `next_action_argv`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseFailure {
    pub kind: ParseFailureKind,
    pub matched_verb_id: Option<&'static str>,
    pub world: WorldRef,
    pub reason: &'static str,
    pub why: String,
    pub next_action_argv: Vec<String>,
}

/// Minimal BD-002 payload returned on exit 0 for an admitted active entry point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MinimalRoutePayload {
    pub handler_stage: String,
    pub verb_id: String,
    pub command_path: Vec<String>,
    pub matched_via_alias: bool,
    pub milestone: String,
    pub registry_schema: String,
    pub registry_edition: String,
    pub effective_version_hash: String,
    pub summary: String,
    pub flags: BTreeMap<String, Vec<String>>,
    pub positionals: BTreeMap<String, Vec<String>>,
    pub registered_executable_verbs: Vec<String>,
}

/// Complete dispatch outcome containing the exact exit code, canonical JCS stdout bytes,
/// and optional bounded stderr diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchOutcome {
    pub exit_code: ExitCode,
    pub refusal_code: Option<&'static str>,
    pub stdout_jcs: String,
    pub stderr_line: Option<String>,
}

/// Exact lookup of a primary command path or alias in `table`.
pub fn lookup_verb_in_table<'a>(
    table: &'a [GeneratedVerb],
    tokens: &[&str],
) -> Option<(&'a GeneratedVerb, bool)> {
    if tokens.is_empty() {
        return table.iter().find(|v| v.bare_default).map(|v| (v, false));
    }
    for verb in table {
        if verb.path == tokens {
            return Some((verb, false));
        }
        for alias in verb.aliases {
            if *alias == tokens {
                return Some((verb, true));
            }
        }
    }
    None
}

/// Exact lookup of a primary command path or alias in the compiled `EXECUTABLE_VERBS` table.
pub fn lookup_verb(tokens: &[&str]) -> Option<(&'static GeneratedVerb, bool)> {
    lookup_verb_in_table(EXECUTABLE_VERBS, tokens)
}

/// Parse `argv` (excluding binary name `argv[0]`) against the compiled `EXECUTABLE_VERBS` table.
pub fn parse_argv(argv: &[String]) -> Result<ParsedCommand, ParseFailure> {
    parse_argv_against(EXECUTABLE_VERBS, argv)
}

/// Parse `argv` (excluding binary name `argv[0]`) against an explicit generated verb table.
pub fn parse_argv_against(
    table: &[GeneratedVerb],
    argv: &[String],
) -> Result<ParsedCommand, ParseFailure> {
    let mut json_mode = false;
    let mut explicit_world_raw: Option<String> = None;
    let mut leading_world_repeated = false;

    // Peel only known global flags (`--json`, `--world`) if supplied before the command path.
    let mut idx = 0usize;
    while idx < argv.len() {
        let tok = argv[idx].as_str();
        if tok == "--json" {
            json_mode = true;
            idx += 1;
        } else if tok == "--world" {
            let Some(val) = argv.get(idx + 1) else {
                return Err(unknown_verb_usage(
                    ParseFailureKind::MissingFlagValue,
                    "missing_flag_value",
                    "missing value for global flag `--world`".to_string(),
                    WorldRef::Reality,
                ));
            };
            if explicit_world_raw.is_some() {
                leading_world_repeated = true;
            } else {
                explicit_world_raw = Some(val.clone());
            }
            idx += 2;
        } else if let Some(val) = tok.strip_prefix("--world=") {
            if explicit_world_raw.is_some() {
                leading_world_repeated = true;
            } else {
                explicit_world_raw = Some(val.to_string());
            }
            idx += 1;
        } else {
            break;
        }
    }

    let tail = &argv[idx..];
    let prefix_end = tail
        .iter()
        .position(|t| t.starts_with('-'))
        .unwrap_or(tail.len());
    let path_candidates: Vec<&str> = tail[..prefix_end].iter().map(String::as_str).collect();

    // Longest-prefix match against primary paths and aliases in `table`.
    let (verb, matched_via_alias, consumed) = if path_candidates.is_empty() {
        if let Some(bare) = table.iter().find(|v| v.bare_default) {
            (*bare, false, 0usize)
        } else {
            let world = parse_world_fallback(explicit_world_raw.as_deref());
            return Err(unknown_verb_usage(
                ParseFailureKind::UnknownVerb,
                "unknown_verb",
                "no bare default verb is registered in the active executable table".to_string(),
                world,
            ));
        }
    } else {
        let mut best: Option<(GeneratedVerb, bool, usize)> = None;
        for candidate in table {
            if candidate.path.len() <= path_candidates.len()
                && candidate.path == &path_candidates[..candidate.path.len()]
                && best.is_none_or(|(_, _, prev_len)| candidate.path.len() > prev_len)
            {
                best = Some((*candidate, false, candidate.path.len()));
            }
            for alias in candidate.aliases {
                if alias.len() <= path_candidates.len()
                    && *alias == &path_candidates[..alias.len()]
                    && best.is_none_or(|(_, _, prev_len)| alias.len() > prev_len)
                {
                    best = Some((*candidate, true, alias.len()));
                }
            }
        }
        match best {
            Some(hit) => hit,
            None => {
                let world = parse_world_fallback(explicit_world_raw.as_deref());
                let attempted = sanitize_joined_tokens(&path_candidates, MAX_DIAG_TOKEN_BYTES);
                return Err(unknown_verb_usage(
                    ParseFailureKind::UnknownVerb,
                    "unknown_verb",
                    format!(
                        "unknown or unavailable command path `{attempted}` at active milestone {ACTIVE_MILESTONE}"
                    ),
                    world,
                ));
            }
        }
    };

    let default_world = default_world_for_mask(verb.world_mask);
    if leading_world_repeated {
        return Err(known_verb_usage(
            verb,
            default_world,
            ParseFailureKind::RepeatedSingleValuedRef,
            "repeated_single_valued_ref",
            "global single-valued flag `--world` was supplied more than once".to_string(),
        ));
    }

    let rest = &tail[consumed..];
    let mut parsed_flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut raw_positionals: Vec<String> = Vec::new();
    let mut after_double_dash = false;

    let mut pos_idx = 0usize;
    while pos_idx < rest.len() {
        let tok = rest[pos_idx].as_str();
        if after_double_dash || !tok.starts_with('-') || tok == "-" {
            raw_positionals.push(tok.to_string());
            pos_idx += 1;
            continue;
        }
        if tok == "--" {
            after_double_dash = true;
            pos_idx += 1;
            continue;
        }

        let (flag_name, inline_val) = match tok.split_once('=') {
            Some((name, val)) => (name, Some(val)),
            None => (tok, None),
        };

        if flag_name == "--json" {
            if inline_val.is_some() {
                return Err(known_verb_usage(
                    verb,
                    default_world,
                    ParseFailureKind::UnexpectedFlagValue,
                    "unexpected_flag_value",
                    "boolean flag `--json` does not take a value".to_string(),
                ));
            }
            json_mode = true;
            pos_idx += 1;
            continue;
        }

        if flag_name == "--world" {
            let val = match inline_val {
                Some(v) => {
                    pos_idx += 1;
                    v.to_string()
                }
                None => {
                    let Some(next) = rest.get(pos_idx + 1) else {
                        return Err(known_verb_usage(
                            verb,
                            default_world,
                            ParseFailureKind::MissingFlagValue,
                            "missing_flag_value",
                            "missing value for `--world`".to_string(),
                        ));
                    };
                    pos_idx += 2;
                    next.clone()
                }
            };
            if explicit_world_raw.is_some() {
                return Err(known_verb_usage(
                    verb,
                    default_world,
                    ParseFailureKind::RepeatedSingleValuedRef,
                    "repeated_single_valued_ref",
                    "global single-valued flag `--world` was supplied more than once".to_string(),
                ));
            }
            explicit_world_raw = Some(val);
            continue;
        }

        let Some(spec) = verb.flags.iter().find(|f| f.name == flag_name) else {
            let safe_flag = sanitize_diagnostic_token(flag_name, MAX_DIAG_TOKEN_BYTES);
            return Err(known_verb_usage(
                verb,
                default_world,
                ParseFailureKind::UnknownFlag,
                "unknown_flag",
                format!(
                    "unknown flag `{safe_flag}` for verb `{}`",
                    verb.path.join(" ")
                ),
            ));
        };

        let val = extract_flag_value(verb, spec, inline_val, rest, &mut pos_idx, default_world)?;

        if let Some(allowed) = spec.allowed_values
            && !allowed.contains(&val.as_str())
        {
            let safe_val = sanitize_diagnostic_token(&val, MAX_DIAG_TOKEN_BYTES);
            return Err(known_verb_usage(
                verb,
                default_world,
                ParseFailureKind::InvalidOptionValue,
                "invalid_option_value",
                format!(
                    "value `{safe_val}` is not admitted for flag `{}` on `{}` at active milestone {ACTIVE_MILESTONE}",
                    spec.name,
                    verb.path.join(" ")
                ),
            ));
        }

        let entry = parsed_flags.entry(spec.name.to_string()).or_default();
        if !spec.repeatable && !entry.is_empty() {
            let (kind, reason) = if spec.single_valued_ref {
                (
                    ParseFailureKind::RepeatedSingleValuedRef,
                    "repeated_single_valued_ref",
                )
            } else {
                (ParseFailureKind::RepeatedFlag, "repeated_flag")
            };
            return Err(known_verb_usage(
                verb,
                default_world,
                kind,
                reason,
                format!(
                    "single-valued flag `{}` was supplied more than once on `{}`",
                    spec.name,
                    verb.path.join(" ")
                ),
            ));
        }
        entry.push(val);
    }

    // Validate `--world` if supplied.
    let world = match explicit_world_raw {
        Some(raw) => match WorldRef::parse_tag(&raw) {
            Ok(w) => {
                if (verb.world_mask & world_bit(w)) == 0 {
                    return Err(known_verb_usage(
                        verb,
                        default_world,
                        ParseFailureKind::DisallowedWorld,
                        "disallowed_world",
                        format!("world `{w}` is not permitted for verb `{}`", verb.id),
                    ));
                }
                w
            }
            Err(_) => {
                let safe_raw = sanitize_diagnostic_token(&raw, MAX_DIAG_TOKEN_BYTES);
                return Err(known_verb_usage(
                    verb,
                    default_world,
                    ParseFailureKind::InvalidWorld,
                    "invalid_world",
                    format!(
                        "invalid world `{safe_raw}`; expected one of Sim, Replay, Shadow, Reality"
                    ),
                ));
            }
        },
        None => default_world,
    };

    // Check required flags.
    for spec in verb.flags {
        if spec.required && !parsed_flags.contains_key(spec.name) {
            return Err(known_verb_usage(
                verb,
                world,
                ParseFailureKind::MissingRequiredFlag,
                "missing_required_flag",
                format!(
                    "missing required flag `{}` for verb `{}`",
                    spec.name,
                    verb.path.join(" ")
                ),
            ));
        }
    }

    // Bind positional arguments and enforce single-valued reference rules (§8.6, §12.5).
    // Pre-collect flag-alias hits for every positional so an already-aliased positional
    // does not steal raw positional arguments meant for subsequent unaliased positionals.
    let alias_hits_all: Vec<Vec<String>> = verb
        .positionals
        .iter()
        .map(|pos_spec| {
            let mut hits = Vec::new();
            for &alias_flag in pos_spec.ref_flag_aliases {
                if let Some(vals) = parsed_flags.get(alias_flag) {
                    hits.extend(vals.iter().cloned());
                }
            }
            hits
        })
        .collect();

    let mut parsed_positionals: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut raw_cursor = 0usize;

    for (pos_idx, pos_spec) in verb.positionals.iter().enumerate() {
        let mut alias_hits = alias_hits_all[pos_idx].clone();
        let raw_remaining = raw_positionals.len() - raw_cursor;
        let later_positionals = &verb.positionals[pos_idx + 1..];
        let later_has_variadic = later_positionals.iter().any(|p| p.variadic);
        let later_unaliased_fixed = later_positionals
            .iter()
            .enumerate()
            .filter(|(off, p)| !p.variadic && alias_hits_all[pos_idx + 1 + off].is_empty())
            .count();

        let mut bound: Vec<String> = Vec::new();
        if pos_spec.variadic {
            while raw_cursor < raw_positionals.len() {
                bound.push(raw_positionals[raw_cursor].clone());
                raw_cursor += 1;
            }
        } else if alias_hits.is_empty() {
            if raw_cursor < raw_positionals.len() {
                bound.push(raw_positionals[raw_cursor].clone());
                raw_cursor += 1;
            }
        } else if !later_has_variadic && raw_remaining > later_unaliased_fixed {
            // Only consume a raw positional into an already-aliased slot when surplus raw
            // arguments exceed the capacity of all subsequent unaliased positional slots.
            bound.push(raw_positionals[raw_cursor].clone());
            raw_cursor += 1;
        }

        if pos_spec.single_valued_ref {
            let total_refs = bound.len() + alias_hits.len();
            if total_refs > 1 {
                return Err(known_verb_usage(
                    verb,
                    world,
                    ParseFailureKind::RepeatedSingleValuedRef,
                    "repeated_single_valued_ref",
                    format!(
                        "single-valued reference `{}` was supplied more than once (positional and/or flag alias) on `{}`",
                        pos_spec.name,
                        verb.path.join(" ")
                    ),
                ));
            }
            if total_refs == 1 {
                // If surplus positionals remain after the final single-valued reference slot,
                // report them explicitly as a repeated single-valued reference.
                if raw_cursor < raw_positionals.len() && pos_idx + 1 == verb.positionals.len() {
                    return Err(known_verb_usage(
                        verb,
                        world,
                        ParseFailureKind::RepeatedSingleValuedRef,
                        "repeated_single_valued_ref",
                        format!(
                            "single-valued reference `{}` was supplied more than once on `{}`",
                            pos_spec.name,
                            verb.path.join(" ")
                        ),
                    ));
                }
                let value = if let Some(v) = bound.pop() {
                    v
                } else {
                    alias_hits.remove(0)
                };
                parsed_positionals.insert(pos_spec.name.to_string(), vec![value]);
            } else if pos_spec.required {
                return Err(known_verb_usage(
                    verb,
                    world,
                    ParseFailureKind::MissingRequiredPositional,
                    "missing_required_positional",
                    format!(
                        "missing required positional argument `<{}>` for verb `{}`",
                        pos_spec.name,
                        verb.path.join(" ")
                    ),
                ));
            }
        } else {
            let mut combined = alias_hits;
            combined.extend(bound);
            if !combined.is_empty() {
                parsed_positionals.insert(pos_spec.name.to_string(), combined);
            } else if pos_spec.required {
                return Err(known_verb_usage(
                    verb,
                    world,
                    ParseFailureKind::MissingRequiredPositional,
                    "missing_required_positional",
                    format!(
                        "missing required positional argument `<{}>` for verb `{}`",
                        pos_spec.name,
                        verb.path.join(" ")
                    ),
                ));
            }
        }
    }

    if let Some(extra) = raw_positionals.get(raw_cursor) {
        let safe_extra = sanitize_diagnostic_token(extra, MAX_DIAG_TOKEN_BYTES);
        return Err(known_verb_usage(
            verb,
            world,
            ParseFailureKind::UnexpectedArgument,
            "unexpected_argument",
            format!(
                "unexpected positional argument `{safe_extra}` for verb `{}`",
                verb.path.join(" ")
            ),
        ));
    }

    Ok(ParsedCommand {
        verb,
        matched_via_alias,
        world,
        json_mode,
        flags: parsed_flags,
        positionals: parsed_positionals,
    })
}

fn extract_flag_value(
    verb: GeneratedVerb,
    spec: &GeneratedFlag,
    inline_val: Option<&str>,
    rest: &[String],
    pos_idx: &mut usize,
    world: WorldRef,
) -> Result<String, ParseFailure> {
    if !spec.takes_value {
        if inline_val.is_some() {
            return Err(known_verb_usage(
                verb,
                world,
                ParseFailureKind::UnexpectedFlagValue,
                "unexpected_flag_value",
                format!(
                    "boolean flag `{}` on `{}` does not accept a value",
                    spec.name,
                    verb.path.join(" ")
                ),
            ));
        }
        *pos_idx += 1;
        return Ok("true".to_string());
    }

    match inline_val {
        Some(v) => {
            *pos_idx += 1;
            Ok(v.to_string())
        }
        None => {
            let Some(next) = rest.get(*pos_idx + 1) else {
                return Err(known_verb_usage(
                    verb,
                    world,
                    ParseFailureKind::MissingFlagValue,
                    "missing_flag_value",
                    format!(
                        "flag `{}` on `{}` requires a value",
                        spec.name,
                        verb.path.join(" ")
                    ),
                ));
            };
            *pos_idx += 2;
            Ok(next.clone())
        }
    }
}

fn sanitize_diagnostic_token(raw: &str, max_bytes: usize) -> String {
    let mut out = String::with_capacity(raw.len().min(max_bytes + 16));
    let mut truncated = false;
    for ch in raw.chars() {
        let escaped: Option<&str> = match ch {
            '\n' => Some("\\n"),
            '\r' => Some("\\r"),
            '\t' => Some("\\t"),
            _ => None,
        };
        if let Some(piece) = escaped {
            if out.len() + piece.len() > max_bytes {
                truncated = true;
                break;
            }
            out.push_str(piece);
        } else if ch.is_control() {
            let piece = format!("\\u{{{:04x}}}", ch as u32);
            if out.len() + piece.len() > max_bytes {
                truncated = true;
                break;
            }
            out.push_str(&piece);
        } else {
            let need = ch.len_utf8();
            if out.len() + need > max_bytes {
                truncated = true;
                break;
            }
            out.push(ch);
        }
    }
    if truncated {
        out.push_str("...(truncated)");
    }
    out
}

fn sanitize_joined_tokens(tokens: &[&str], max_bytes: usize) -> String {
    let mut out = String::new();
    let mut truncated = false;
    for (idx, tok) in tokens.iter().enumerate() {
        if idx > 0 {
            if out.len() + 1 > max_bytes {
                truncated = true;
                break;
            }
            out.push(' ');
        }
        let budget = max_bytes.saturating_sub(out.len());
        if budget == 0 {
            truncated = true;
            break;
        }
        let piece = sanitize_diagnostic_token(tok, budget);
        if piece.ends_with("...(truncated)") {
            out.push_str(&piece);
            return out;
        }
        out.push_str(&piece);
    }
    if truncated {
        out.push_str("...(truncated)");
    }
    out
}

fn unknown_verb_usage(
    kind: ParseFailureKind,
    reason: &'static str,
    why: String,
    world: WorldRef,
) -> ParseFailure {
    ParseFailure {
        kind,
        matched_verb_id: None,
        world,
        reason,
        why: sanitize_diagnostic_token(&why, MAX_DIAG_WHY_BYTES),
        next_action_argv: vec![
            "fquarry".to_string(),
            "robot-docs".to_string(),
            "tour".to_string(),
        ],
    }
}

fn known_verb_usage(
    verb: GeneratedVerb,
    world: WorldRef,
    kind: ParseFailureKind,
    reason: &'static str,
    why: String,
) -> ParseFailure {
    let mut next_action_argv = vec![
        "fquarry".to_string(),
        "robot-docs".to_string(),
        "verb".to_string(),
    ];
    for tok in verb.path {
        next_action_argv.push((*tok).to_string());
    }
    ParseFailure {
        kind,
        matched_verb_id: Some(verb.id),
        world,
        reason,
        why: sanitize_diagnostic_token(&why, MAX_DIAG_WHY_BYTES),
        next_action_argv,
    }
}

const fn world_bit(w: WorldRef) -> u8 {
    match w {
        WorldRef::Sim => 1,
        WorldRef::Replay => 2,
        WorldRef::Shadow => 4,
        WorldRef::Reality => 8,
    }
}

const fn default_world_for_mask(mask: u8) -> WorldRef {
    if (mask & 8) != 0 {
        WorldRef::Reality
    } else if (mask & 2) != 0 {
        WorldRef::Replay
    } else if (mask & 4) != 0 {
        WorldRef::Shadow
    } else {
        WorldRef::Sim
    }
}

fn parse_world_fallback(raw: Option<&str>) -> WorldRef {
    raw.and_then(|s| WorldRef::parse_tag(s).ok())
        .unwrap_or(WorldRef::Reality)
}

/// Dispatch `argv` against the compiled `EXECUTABLE_VERBS` table into a strictly validated
/// `FMT-ENV-1` envelope.
pub fn dispatch_argv(argv: &[String]) -> DispatchOutcome {
    dispatch_argv_against(EXECUTABLE_VERBS, argv)
}

/// Dispatch `argv` against an explicit generated verb table into a strictly validated
/// `FMT-ENV-1` canonical JCS envelope (exit 0, exit 2 `FQUARRY-REF-492`, or exit 4 `FQUARRY-REF-533`).
pub fn dispatch_argv_against(table: &[GeneratedVerb], argv: &[String]) -> DispatchOutcome {
    match parse_argv_against(table, argv) {
        Err(fail) => build_usage_refusal_outcome(&fail),
        Ok(parsed) => {
            if !parsed.verb.integration_available {
                build_unavailable_integration_outcome(&parsed)
            } else {
                build_ok_outcome(table, &parsed)
            }
        }
    }
}

fn static_registry_cut() -> EvidenceCutView {
    EvidenceCutView {
        cut_id: format!("verbs:{EFFECTIVE_VERSION_HASH}"),
        committed_head: EFFECTIVE_VERSION_HASH.to_string(),
        valid_at: PosixNanos(0),
        known_at: PosixNanos(0),
        freshness_lag_ms: BoundedCounter::new(0).expect("0 is within BoundedCounter range"),
        completeness: "static_registry_only".to_string(),
    }
}

fn static_build_digest() -> WireDigest {
    WireDigest::parse_hex(EFFECTIVE_VERSION_HASH)
        .expect("EFFECTIVE_VERSION_HASH is a canonical 64-lowercase-hex BLAKE3 digest")
}

fn build_usage_refusal_outcome(fail: &ParseFailure) -> DispatchOutcome {
    let verb_id = fail.matched_verb_id.unwrap_or("cli.usage").to_string();
    let safe_why = sanitize_diagnostic_token(&fail.why, MAX_DIAG_WHY_BYTES);
    let safe_hint =
        sanitize_diagnostic_token(&fail.next_action_argv.join(" "), MAX_DIAG_TOKEN_BYTES);
    let refusal = RefusalView {
        code: FQUARRY_REF_492.code.to_string(),
        kind: FQUARRY_REF_492.kind,
        why: safe_why.clone(),
        evidence: vec![format!("effective_version_hash:{EFFECTIVE_VERSION_HASH}")],
        scope: format!("milestone:{ACTIVE_MILESTONE}"),
        reason: sanitize_diagnostic_token(fail.reason, MAX_DIAG_TOKEN_BYTES),
        retry: FQUARRY_REF_492.retry,
        hint: Some(safe_hint.clone()),
        docs: FQUARRY_REF_492.docs.to_string(),
    };

    let envelope: Envelope<MinimalRoutePayload> = Envelope {
        schema: ENVELOPE_SCHEMA_V1.to_string(),
        verb: verb_id,
        world: fail.world,
        status: Status::UsageRefused,
        exit: FQUARRY_REF_492.exit,
        as_of: static_registry_cut(),
        build: static_build_digest(),
        mandate: None,
        data: None,
        claims: Vec::new(),
        effect: None,
        refusal: Some(refusal),
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T1PublicDomain,
        synthetic: false,
        next_actions: vec![NextAction {
            argv: fail.next_action_argv.clone(),
            requires: ScopeKind::PublicRead,
        }],
        flags: NoClaimFlags::FALSE,
    };

    let jcs_bytes = envelope
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .expect("bounded BD-002 exit-2 usage envelope must satisfy G-ENV-1");
    let stdout_jcs = String::from_utf8(jcs_bytes).expect("JCS bytes are valid UTF-8");
    let stderr_raw = format!(
        "fquarry: {} (exit {}): {}; next: {}",
        FQUARRY_REF_492.code,
        FQUARRY_REF_492.exit.as_u8(),
        safe_why,
        safe_hint
    );
    let stderr_line = Some(sanitize_diagnostic_token(
        &stderr_raw,
        MAX_STDERR_LINE_BYTES,
    ));

    DispatchOutcome {
        exit_code: FQUARRY_REF_492.exit,
        refusal_code: Some(FQUARRY_REF_492.code),
        stdout_jcs,
        stderr_line,
    }
}

fn build_unavailable_integration_outcome(parsed: &ParsedCommand) -> DispatchOutcome {
    let why = format!(
        "route `{}` is registered in the active parser at {ACTIVE_MILESTONE} but its integration is unavailable",
        parsed.verb.id
    );
    let refusal = RefusalView {
        code: FQUARRY_REF_533.code.to_string(),
        kind: FQUARRY_REF_533.kind,
        why: why.clone(),
        evidence: vec![format!("effective_version_hash:{EFFECTIVE_VERSION_HASH}")],
        scope: format!("milestone:{ACTIVE_MILESTONE}"),
        reason: "integration_unavailable".to_string(),
        retry: FQUARRY_REF_533.retry,
        hint: Some(FQUARRY_REF_533.default_remedy.to_string()),
        docs: FQUARRY_REF_533.docs.to_string(),
    };
    let warnings = vec![DegradeReason {
        code: FQUARRY_REF_533.code.to_string(),
        summary: why.clone(),
    }];

    let envelope: Envelope<MinimalRoutePayload> = Envelope {
        schema: ENVELOPE_SCHEMA_V1.to_string(),
        verb: parsed.verb.id.to_string(),
        world: parsed.world,
        status: Status::Degraded,
        exit: FQUARRY_REF_533.exit,
        as_of: static_registry_cut(),
        build: static_build_digest(),
        mandate: None,
        data: None,
        claims: Vec::new(),
        effect: None,
        refusal: Some(refusal),
        warnings,
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T1PublicDomain,
        synthetic: false,
        next_actions: vec![NextAction {
            argv: vec![
                "fquarry".to_string(),
                "robot-docs".to_string(),
                "tour".to_string(),
            ],
            requires: ScopeKind::PublicRead,
        }],
        flags: NoClaimFlags::FALSE,
    };

    let jcs_bytes = envelope
        .to_canonical_jcs_bytes(DecodeBudget::standard())
        .expect("BD-002 exit-4 integration-unavailable envelope must satisfy G-ENV-1");
    let stdout_jcs = String::from_utf8(jcs_bytes).expect("JCS bytes are valid UTF-8");
    let stderr_line = Some(format!(
        "fquarry: {} (exit {}): {}; next: {}",
        FQUARRY_REF_533.code,
        FQUARRY_REF_533.exit.as_u8(),
        why,
        FQUARRY_REF_533.default_remedy
    ));

    DispatchOutcome {
        exit_code: FQUARRY_REF_533.exit,
        refusal_code: Some(FQUARRY_REF_533.code),
        stdout_jcs,
        stderr_line,
    }
}

fn build_ok_outcome(table: &[GeneratedVerb], parsed: &ParsedCommand) -> DispatchOutcome {
    let payload = MinimalRoutePayload {
        handler_stage: "bd002_minimal_entry_point".to_string(),
        verb_id: parsed.verb.id.to_string(),
        command_path: parsed.verb.path.iter().map(|s| (*s).to_string()).collect(),
        matched_via_alias: parsed.matched_via_alias,
        milestone: parsed.verb.milestone.to_string(),
        registry_schema: VERBS_SCHEMA_VERSION.to_string(),
        registry_edition: REGISTRY_EDITION.to_string(),
        effective_version_hash: EFFECTIVE_VERSION_HASH.to_string(),
        summary: parsed.verb.summary.to_string(),
        flags: parsed.flags.clone(),
        positionals: parsed.positionals.clone(),
        registered_executable_verbs: table.iter().map(|v| v.id.to_string()).collect(),
    };

    let next_actions: Vec<NextAction> = parsed
        .verb
        .next_actions
        .iter()
        .filter_map(|cmd| {
            let toks: Vec<String> = cmd.split_whitespace().map(str::to_string).collect();
            if toks.is_empty() {
                None
            } else {
                Some(NextAction {
                    argv: toks,
                    requires: ScopeKind::PublicRead,
                })
            }
        })
        .collect();

    let envelope = Envelope {
        schema: ENVELOPE_SCHEMA_V1.to_string(),
        verb: parsed.verb.id.to_string(),
        world: parsed.world,
        status: Status::Ok,
        exit: ExitCode::Ok,
        as_of: static_registry_cut(),
        build: static_build_digest(),
        mandate: None,
        data: Some(payload),
        claims: Vec::new(),
        effect: None,
        refusal: None,
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T1PublicDomain,
        synthetic: false,
        next_actions,
        flags: NoClaimFlags::FALSE,
    };

    let jcs_bytes = match envelope.to_canonical_jcs_bytes(DecodeBudget::standard()) {
        Ok(bytes) => bytes,
        Err(err) => {
            let fail = known_verb_usage(
                parsed.verb,
                parsed.world,
                ParseFailureKind::InputBudgetExceeded,
                "input_budget_exceeded",
                format!(
                    "command arguments for `{}` exceed canonical FMT-ENV-1 wire budget: {err}",
                    parsed.verb.path.join(" ")
                ),
            );
            return build_usage_refusal_outcome(&fail);
        }
    };
    let stdout_jcs = String::from_utf8(jcs_bytes).expect("JCS bytes are valid UTF-8");

    DispatchOutcome {
        exit_code: ExitCode::Ok,
        refusal_code: None,
        stdout_jcs,
        stderr_line: None,
    }
}
