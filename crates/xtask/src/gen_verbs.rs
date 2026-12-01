//! `FMT-VERBS-1` verb registry validation, `scope.toml` join, effective-version
//! hashing, M0 roster validation, and deterministic `fquarry-cli` verb table
//! code generation (`xtask gen-verbs`, WP-01 / BD-002, plan §34.4, §34.7, §34.8,
//! ADR-SURF-11, ADR-SCOPE-02, App. H.1).
//!
//! Determinism invariant:
//! - Pure function of the canonicalized registry and scope inputs (no wall-clock
//!   time, no ambient env vars, no `cwd`, no randomized hash seeds).
//! - Permuting `[[verbs]]` or `[[aliases]]` row order in `registries/verbs.toml`
//!   produces byte-identical generated Rust source and identical
//!   `effective_version_hash`.
//! - Rows bound above the active milestone or absent from `registries/scope.toml`
//!   are omitted completely from the generated executable table and internal route
//!   list (ADR-SURF-11, §34.7, §34.8).
//! - Option values bound above the active milestone are likewise omitted from the
//!   generated flag value list (§34.7 "forms above the active milestone").

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::canonical::{Digest, to_canonical_json_bytes, to_canonical_json_string};
use crate::scope::{
    EXIT_OK, EXIT_USAGE, EXIT_VERIFY_FAILURE, Milestone, MilestoneScope, NEXT_ACTION_CLI_USAGE,
    NEXT_ACTION_SCOPE_DIVERGENCE, REFUSAL_CLI_USAGE, REFUSAL_SCOPE_DIVERGENCE, VerbId,
    parse_and_validate_scope,
};

/// Canonical `FMT-VERBS-1` schema identifier (§34.4, App. H.1).
pub const VERBS_SCHEMA_V1: &str = "fquarry.verbs.v1";

/// Domain separation tag for `effective_version_hash` (ADR-SURF-11).
pub const EFFECTIVE_VERSION_DOMAIN: &str = "fquarry.verbs.effective.v1";

/// Default binary name for the agent CLI.
pub const PRIMARY_CLI_BINARY: &str = "fquarry";

/// Exact §34.7 M0 verb roster (39 IDs, ADR-SCOPE-02, registered in `registries/scope.toml` by BD-002).
///
/// Out-of-roster verbs (`site.cockpit`, `action.simulate`, `geo.*`, `market.*`) are excluded at M0.
pub const CANONICAL_M0_VERB_ROSTER: &[&str] = &[
    // §34.7 entry points wired by BD-024.03 (rows written by BD-002)
    "triage",
    "next",
    "capabilities",
    "robot-docs.tour",
    "robot-docs.verb",
    "robot-docs.refusal",
    "robot-docs.schemas",
    "doctor",
    // Offline verifier binary entry point wired by BD-013 (row written by BD-002)
    "verify.bundle",
    // §§8.6, 9.6, 13.6 and `forecast lanes` routes wired by BD-024.02 (rows written by BD-024.02)
    "claim.show",
    "claim.explain",
    "claim.trace",
    "claim.absence",
    "unit.explain",
    "time.cut",
    "ledger.show",
    "ledger.trace",
    "ledger.verify",
    "ledger.replay",
    "forecast.lanes",
    // §11.6 remaining forecast routes wired by BD-020 (rows written by BD-020)
    "forecast.register",
    "forecast.due",
    "forecast.show",
    "forecast.score",
    "forecast.resolve",
    "forecast.audit",
    // §38.6 data, corpus and policy routes wired by BD-019's children (rows written by BD-019)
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
    // BD-010 ordinary Sim intake fixture (`action.intake`, DESIGN) and `action.status`
    "action.intake",
    "action.status",
    // Ingest closure mirror fetch wired by BD-018.01
    "mirror.fetch",
];

/// Exact set of `registries/verbs.toml` rows owned and written by BD-002
/// ("Who writes which rows", BD-002 AC #13).
///
/// Specifically excludes `claim.explain` (BD-024.02) and every other route whose
/// owning wiring bead writes its `verbs.toml` row.
pub const BD002_OWNED_VERB_IDS: &[&str] = &[
    "action.simulate",
    "capabilities",
    "doctor",
    "next",
    "robot-docs.refusal",
    "robot-docs.schemas",
    "robot-docs.tour",
    "robot-docs.verb",
    "triage",
    "verify.bundle",
];

fn default_true() -> bool {
    true
}

fn default_primary_binary() -> String {
    PRIMARY_CLI_BINARY.to_string()
}

/// Top-level `FMT-VERBS-1` registry file (`registries/verbs.toml`, §34.4, App. H.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbsRegistryFile {
    pub schema_version: String,
    pub edition: String,
    pub verbs: Vec<VerbSpec>,
    #[serde(default)]
    pub aliases: Vec<AliasDecl>,
}

/// Optional top-level command-path alias declaration referencing a `VerbSpec` by `VerbId`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AliasDecl {
    pub alias: CommandPath,
    pub target_verb: VerbId,
    #[serde(default = "default_primary_binary")]
    pub binary: String,
    #[serde(default)]
    pub milestone: Option<Milestone>,
}

/// Registered CLI command path tokens (e.g. `["robot-docs", "verb"]`, §34.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommandPath(pub Vec<String>);

impl CommandPath {
    /// Join tokens with single ASCII space for human/remedy display.
    pub fn display_spaced(&self) -> String {
        self.0.join(" ")
    }
}

/// Verb functional classification (§34.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerbKind {
    Triage,
    Docs,
    Diagnostic,
    Query,
    Forecast,
    Data,
    Corpus,
    Policy,
    Action,
    Simulate,
    Verify,
    Mirror,
    Cockpit,
    Gym,
    Accounting,
    Market,
    Twin,
    Decision,
    Evidence,
}

impl VerbKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Triage => "triage",
            Self::Docs => "docs",
            Self::Diagnostic => "diagnostic",
            Self::Query => "query",
            Self::Forecast => "forecast",
            Self::Data => "data",
            Self::Corpus => "corpus",
            Self::Policy => "policy",
            Self::Action => "action",
            Self::Simulate => "simulate",
            Self::Verify => "verify",
            Self::Mirror => "mirror",
            Self::Cockpit => "cockpit",
            Self::Gym => "gym",
            Self::Accounting => "accounting",
            Self::Market => "market",
            Self::Twin => "twin",
            Self::Decision => "decision",
            Self::Evidence => "evidence",
        }
    }
}

/// Visibility scope of a verb route (§34.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisibilityScope {
    Public,
    Scoped,
    Tenant,
    VerifierOffline,
    IngestOnly,
}

impl VisibilityScope {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Scoped => "scoped",
            Self::Tenant => "tenant",
            Self::VerifierOffline => "verifier_offline",
            Self::IngestOnly => "ingest_only",
        }
    }
}

/// Dry-run policy for a verb (§34.4: dry-run without explicit draft-save is read-only).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DryRunMode {
    ReadOnly,
    ExplicitFlagReadOnly,
    DraftSaveExplicit,
}

/// Input/output schema and units/basis binding (§34.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputOutputSchema {
    pub input: String,
    pub output: String,
    pub units_basis: String,
}

/// Permitted world bitmask over the four ADR-AUTH-01 worlds (§34.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldMask {
    pub sim: bool,
    pub replay: bool,
    pub shadow: bool,
    pub reality: bool,
}

impl WorldMask {
    /// True iff no world is permitted (always rejected during schema validation).
    pub const fn is_empty(self) -> bool {
        !self.sim && !self.replay && !self.shadow && !self.reality
    }

    /// Compact deterministic bitmask: bit 0 = Sim, bit 1 = Replay, bit 2 = Shadow, bit 3 = Reality.
    pub const fn to_bits(self) -> u8 {
        (if self.sim { 1 } else { 0 })
            | (if self.replay { 2 } else { 0 })
            | (if self.shadow { 4 } else { 0 })
            | (if self.reality { 8 } else { 0 })
    }
}

/// Typed action-class reference (§33, §34.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActionClassId(pub String);

/// Declared effect surfaces across local storage, journal, subprocess, renderer, and outbound sinks (§34.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectSurfaceSet {
    pub local_storage: bool,
    pub journal: bool,
    pub subprocess: bool,
    pub renderer: bool,
    pub outbound_sink: bool,
}

/// Authorization caveats, mandate requirements, dry-run mode, and confirmation digest rule (§34.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityCheckSet {
    pub requires_mandate: bool,
    pub requires_scope: Vec<String>,
    pub dry_run_mode: DryRunMode,
    pub confirmation_digest_rule: String,
}

/// Byte and timeout budgets for a verb (§34.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BudgetSpec {
    pub max_encoded_bytes: u64,
    pub timeout_ms: u64,
}

/// Retry semantics and optional idempotency identity field (§34.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetryRule {
    pub class: String,
    #[serde(default)]
    pub identity_field: Option<String>,
}

/// Allowed exit codes (never 1) and registered refusal codes (§34.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalSetRef {
    pub allowed_exits: Vec<u8>,
    pub refusal_codes: Vec<String>,
}

/// Documentation summary, mode-specific next actions, and safe examples (§34.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocsRef {
    pub summary: String,
    pub next_actions: Vec<String>,
    pub safe_examples: Vec<String>,
}

/// Admitted MCP projection rule (M2 sidecar projection, §34.4, ADR-SURF-13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectionRule {
    pub admitted: bool,
    #[serde(default)]
    pub min_milestone: Option<Milestone>,
    #[serde(default)]
    pub tool_name: Option<String>,
}

/// Allowed discrete option value with optional per-value milestone gating (§34.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionValueSpec {
    pub value: String,
    #[serde(default)]
    pub milestone: Option<Milestone>,
}

/// CLI flag definition with optional milestone gating and per-value milestone gating (§34.4, §34.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlagSpec {
    pub name: String,
    pub takes_value: bool,
    pub repeatable: bool,
    pub single_valued_ref: bool,
    pub required: bool,
    #[serde(default)]
    pub milestone: Option<Milestone>,
    #[serde(default)]
    pub allowed_values: Vec<OptionValueSpec>,
}

/// Positional argument specification (§34.4, §8.6 single-valued reference alias rule).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionalSpec {
    pub name: String,
    pub required: bool,
    pub variadic: bool,
    pub single_valued_ref: bool,
    #[serde(default)]
    pub ref_flag_aliases: Vec<String>,
}

/// Authoritative §34.4 verb specification row in `registries/verbs.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbSpec {
    pub id: VerbId,
    pub name: CommandPath,
    pub binary: String,
    #[serde(default)]
    pub bare_default: bool,
    pub milestone: Milestone,
    pub owner: String,
    pub proof: String,
    #[serde(default = "default_true")]
    pub integration_available: bool,
    #[serde(default)]
    pub aliases: Vec<CommandPath>,
    pub kind: VerbKind,
    pub visibility: VisibilityScope,
    #[serde(default)]
    pub class: Option<ActionClassId>,
    pub schemas: InputOutputSchema,
    pub worlds: WorldMask,
    pub effects: EffectSurfaceSet,
    pub caveats: CapabilityCheckSet,
    pub budgets: BudgetSpec,
    pub retry: RetryRule,
    pub exits: RefusalSetRef,
    pub docs: DocsRef,
    pub mcp: ProjectionRule,
    #[serde(default)]
    pub flags: Vec<FlagSpec>,
    #[serde(default)]
    pub positionals: Vec<PositionalSpec>,
}

/// Typed schema/validation defect category for `FMT-VERBS-1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerbsValidationKind {
    TomlParseOrSchema,
    InvalidSchemaVersion,
    EmptyRegistry,
    InvalidVerbId,
    DuplicateVerbId,
    InvalidCommandPath,
    CommandPathCollision,
    EmptyWorldMask,
    InvalidExitCode,
    InvalidRefusalCode,
    InvalidFlagSpec,
    InvalidPositionalSpec,
    AliasToAbsentVerb,
    MultipleBareDefaults,
    MissingRequiredMetadata,
}

/// Concrete validation error produced while checking `registries/verbs.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerbsValidationError {
    pub kind: VerbsValidationKind,
    pub detail: String,
}

impl VerbsValidationError {
    pub fn new(kind: VerbsValidationKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for VerbsValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}

/// Parse and strictly validate a `FMT-VERBS-1` `registries/verbs.toml` document.
pub fn parse_and_validate_verbs_registry(
    toml_text: &str,
) -> Result<VerbsRegistryFile, Vec<VerbsValidationError>> {
    let reg: VerbsRegistryFile = toml::from_str(toml_text).map_err(|e| {
        vec![VerbsValidationError::new(
            VerbsValidationKind::TomlParseOrSchema,
            format!("FMT-VERBS-1 parse/schema failure: {e}"),
        )]
    })?;

    let mut errors = Vec::new();
    validate_verbs_registry(&reg, &mut errors);
    if errors.is_empty() {
        Ok(reg)
    } else {
        Err(errors)
    }
}

/// Validate all semantic and structural invariants of a parsed `VerbsRegistryFile`.
pub fn validate_verbs_registry(reg: &VerbsRegistryFile, errors: &mut Vec<VerbsValidationError>) {
    if reg.schema_version != VERBS_SCHEMA_V1 {
        errors.push(VerbsValidationError::new(
            VerbsValidationKind::InvalidSchemaVersion,
            format!(
                "unsupported verbs schema_version `{}`; expected `{VERBS_SCHEMA_V1}`",
                reg.schema_version
            ),
        ));
    }
    if reg.edition.trim().is_empty() {
        errors.push(VerbsValidationError::new(
            VerbsValidationKind::InvalidSchemaVersion,
            "verbs registry `edition` must be non-empty",
        ));
    }
    if reg.verbs.is_empty() {
        errors.push(VerbsValidationError::new(
            VerbsValidationKind::EmptyRegistry,
            "verbs registry must contain at least one `[[verbs]]` row",
        ));
        return;
    }

    let mut verbs_by_id: BTreeMap<&str, &VerbSpec> = BTreeMap::new();
    let mut bare_defaults_by_binary: BTreeMap<&str, &str> = BTreeMap::new();
    // Map `(binary, path_tokens)` -> owner label for collision detection across primary paths and aliases.
    let mut claimed_paths: BTreeMap<(&str, Vec<&str>), String> = BTreeMap::new();

    for verb in &reg.verbs {
        let id = verb.id.0.as_str();
        if !is_valid_verb_id(id) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidVerbId,
                format!("invalid VerbId `{id}`"),
            ));
        } else if verbs_by_id.insert(id, verb).is_some() {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::DuplicateVerbId,
                format!("duplicate VerbId `{id}` in registries/verbs.toml"),
            ));
        }

        if verb.binary.trim().is_empty() || verb.binary.chars().any(char::is_whitespace) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::MissingRequiredMetadata,
                format!("verb `{id}` has invalid empty or whitespace binary name"),
            ));
        }
        if verb.owner.trim().is_empty()
            || verb.proof.trim().is_empty()
            || verb.schemas.input.trim().is_empty()
            || verb.schemas.output.trim().is_empty()
            || verb.schemas.units_basis.trim().is_empty()
            || verb.caveats.confirmation_digest_rule.trim().is_empty()
            || verb.retry.class.trim().is_empty()
            || verb.docs.summary.trim().is_empty()
        {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::MissingRequiredMetadata,
                format!(
                    "verb `{id}` is missing required owner/proof/schema/caveat/retry/docs text"
                ),
            ));
        }
        if verb.budgets.max_encoded_bytes == 0 || verb.budgets.timeout_ms == 0 {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::MissingRequiredMetadata,
                format!(
                    "verb `{id}` must specify positive budgets (max_encoded_bytes, timeout_ms)"
                ),
            ));
        }
        if verb.worlds.is_empty() {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::EmptyWorldMask,
                format!("verb `{id}` has an empty world mask (at least one world must be true)"),
            ));
        }
        if verb.bare_default
            && let Some(prev) = bare_defaults_by_binary.insert(verb.binary.as_str(), id)
        {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::MultipleBareDefaults,
                format!(
                    "binary `{}` declares multiple bare_default verbs (`{prev}` and `{id}`)",
                    verb.binary
                ),
            ));
        }

        validate_command_path(id, "primary path", &verb.name, errors);
        if !verb.name.0.is_empty() {
            let key = (
                verb.binary.as_str(),
                verb.name.0.iter().map(String::as_str).collect::<Vec<_>>(),
            );
            if let Some(prev) = claimed_paths.insert(key, format!("verb `{id}`")) {
                errors.push(VerbsValidationError::new(
                    VerbsValidationKind::CommandPathCollision,
                    format!(
                        "command path `{}` in binary `{}` collides between {prev} and verb `{id}`",
                        verb.name.display_spaced(),
                        verb.binary
                    ),
                ));
            }
        }

        for alias in &verb.aliases {
            validate_command_path(id, "alias", alias, errors);
            if !alias.0.is_empty() {
                let key = (
                    verb.binary.as_str(),
                    alias.0.iter().map(String::as_str).collect::<Vec<_>>(),
                );
                if let Some(prev) = claimed_paths.insert(key, format!("alias on `{id}`")) {
                    errors.push(VerbsValidationError::new(
                        VerbsValidationKind::CommandPathCollision,
                        format!(
                            "alias `{}` in binary `{}` collides between {prev} and verb `{id}`",
                            alias.display_spaced(),
                            verb.binary
                        ),
                    ));
                }
            }
        }

        validate_exits_and_refusals(id, &verb.exits, errors);
        validate_flags_and_positionals(verb, errors);
    }

    for decl in &reg.aliases {
        let target_id = decl.target_verb.0.as_str();
        validate_command_path(target_id, "top-level alias", &decl.alias, errors);
        let Some(target) = verbs_by_id.get(target_id) else {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::AliasToAbsentVerb,
                format!(
                    "top-level alias `{}` points to absent VerbId `{target_id}`",
                    decl.alias.display_spaced()
                ),
            ));
            continue;
        };
        if decl.binary != target.binary {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::AliasToAbsentVerb,
                format!(
                    "top-level alias `{}` binary `{}` does not match target `{target_id}` binary `{}`",
                    decl.alias.display_spaced(),
                    decl.binary,
                    target.binary
                ),
            ));
        }
        if let Some(am) = decl.milestone
            && am < target.milestone
        {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::AliasToAbsentVerb,
                format!(
                    "top-level alias `{}` milestone {} precedes target `{target_id}` milestone {}",
                    decl.alias.display_spaced(),
                    am,
                    target.milestone
                ),
            ));
        }
        if !decl.alias.0.is_empty() {
            let key = (
                decl.binary.as_str(),
                decl.alias.0.iter().map(String::as_str).collect::<Vec<_>>(),
            );
            if let Some(prev) =
                claimed_paths.insert(key, format!("top-level alias -> `{target_id}`"))
            {
                errors.push(VerbsValidationError::new(
                    VerbsValidationKind::CommandPathCollision,
                    format!(
                        "top-level alias `{}` in binary `{}` collides with {prev}",
                        decl.alias.display_spaced(),
                        decl.binary
                    ),
                ));
            }
        }
    }
}

fn is_valid_verb_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_')
        })
        && !id.starts_with('.')
        && !id.ends_with('.')
        && !id.contains("..")
}

fn validate_command_path(
    verb_id: &str,
    label: &str,
    path: &CommandPath,
    errors: &mut Vec<VerbsValidationError>,
) {
    if path.0.is_empty() {
        errors.push(VerbsValidationError::new(
            VerbsValidationKind::InvalidCommandPath,
            format!("verb `{verb_id}` {label} must contain at least one path token"),
        ));
        return;
    }
    for tok in &path.0 {
        if tok.is_empty()
            || tok.starts_with('-')
            || tok.chars().any(char::is_whitespace)
            || !tok
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
        {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidCommandPath,
                format!("verb `{verb_id}` {label} contains invalid token `{tok}`"),
            ));
        }
    }
}

fn validate_exits_and_refusals(
    verb_id: &str,
    exits: &RefusalSetRef,
    errors: &mut Vec<VerbsValidationError>,
) {
    if exits.allowed_exits.is_empty() {
        errors.push(VerbsValidationError::new(
            VerbsValidationKind::InvalidExitCode,
            format!("verb `{verb_id}` must declare at least one allowed exit code"),
        ));
    }
    let mut seen_exits = BTreeSet::new();
    for &code in &exits.allowed_exits {
        if code == 1 || code > 9 {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidExitCode,
                format!(
                    "verb `{verb_id}` declares forbidden exit code {code} (valid: 0 or 2..=9; exit 1 forbidden)"
                ),
            ));
        }
        if !seen_exits.insert(code) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidExitCode,
                format!("verb `{verb_id}` repeats allowed exit code {code}"),
            ));
        }
    }
    for code in &exits.refusal_codes {
        if !fquarry_wire::envelope::is_valid_refusal_code(code) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidRefusalCode,
                format!("verb `{verb_id}` declares invalid refusal code `{code}`"),
            ));
        }
    }
}

fn validate_flags_and_positionals(verb: &VerbSpec, errors: &mut Vec<VerbsValidationError>) {
    let id = verb.id.0.as_str();
    let mut declared_flags = BTreeSet::new();
    for flag in &verb.flags {
        if !flag.name.starts_with("--")
            || flag.name.len() <= 2
            || flag.name.contains('=')
            || flag.name.chars().any(char::is_whitespace)
        {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidFlagSpec,
                format!("verb `{id}` declares invalid flag name `{}`", flag.name),
            ));
        }
        if !declared_flags.insert(flag.name.as_str()) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidFlagSpec,
                format!("verb `{id}` declares duplicate flag `{}`", flag.name),
            ));
        }
        if flag.name == "--json" || flag.name == "--world" {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidFlagSpec,
                format!(
                    "verb `{id}` redeclares reserved global CLI flag `{}`",
                    flag.name
                ),
            ));
        }
        let eff_flag_ms = flag.milestone.unwrap_or(verb.milestone);
        if eff_flag_ms < verb.milestone {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidFlagSpec,
                format!(
                    "verb `{id}` flag `{}` milestone {} precedes verb milestone {}",
                    flag.name, eff_flag_ms, verb.milestone
                ),
            ));
        }
        if !flag.takes_value && !flag.allowed_values.is_empty() {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidFlagSpec,
                format!(
                    "verb `{id}` boolean flag `{}` cannot specify allowed_values",
                    flag.name
                ),
            ));
        }
        let mut seen_vals = BTreeSet::new();
        for opt in &flag.allowed_values {
            if opt.value.trim().is_empty() || opt.value.chars().any(char::is_whitespace) {
                errors.push(VerbsValidationError::new(
                    VerbsValidationKind::InvalidFlagSpec,
                    format!(
                        "verb `{id}` flag `{}` contains empty or whitespace option value `{}`",
                        flag.name, opt.value
                    ),
                ));
            }
            if !seen_vals.insert(opt.value.as_str()) {
                errors.push(VerbsValidationError::new(
                    VerbsValidationKind::InvalidFlagSpec,
                    format!(
                        "verb `{id}` flag `{}` contains duplicate option value `{}`",
                        flag.name, opt.value
                    ),
                ));
            }
            let eff_opt_ms = opt.milestone.unwrap_or(eff_flag_ms);
            if eff_opt_ms < eff_flag_ms {
                errors.push(VerbsValidationError::new(
                    VerbsValidationKind::InvalidFlagSpec,
                    format!(
                        "verb `{id}` flag `{}` option value `{}` milestone {} precedes flag milestone {}",
                        flag.name, opt.value, eff_opt_ms, eff_flag_ms
                    ),
                ));
            }
        }
        if flag.required
            && !flag.allowed_values.is_empty()
            && !flag
                .allowed_values
                .iter()
                .any(|opt| opt.milestone.unwrap_or(eff_flag_ms) <= eff_flag_ms)
        {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidFlagSpec,
                format!(
                    "verb `{id}` required flag `{}` at {} has no allowed_values admitted at {}",
                    flag.name, eff_flag_ms, eff_flag_ms
                ),
            ));
        }
    }

    let mut seen_pos = BTreeSet::new();
    for (idx, pos) in verb.positionals.iter().enumerate() {
        if pos.name.trim().is_empty() || pos.name.chars().any(char::is_whitespace) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidPositionalSpec,
                format!("verb `{id}` positional arg at index {idx} has invalid name"),
            ));
        }
        if !seen_pos.insert(pos.name.as_str()) {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidPositionalSpec,
                format!("verb `{id}` declares duplicate positional `{}`", pos.name),
            ));
        }
        if pos.variadic && idx + 1 != verb.positionals.len() {
            errors.push(VerbsValidationError::new(
                VerbsValidationKind::InvalidPositionalSpec,
                format!(
                    "verb `{id}` variadic positional `{}` must be the final positional argument",
                    pos.name
                ),
            ));
        }
        for alias_flag in &pos.ref_flag_aliases {
            if !declared_flags.contains(alias_flag.as_str()) {
                errors.push(VerbsValidationError::new(
                    VerbsValidationKind::InvalidPositionalSpec,
                    format!(
                        "verb `{id}` positional `{}` references undeclared ref_flag_alias `{alias_flag}`",
                        pos.name
                    ),
                ));
            }
        }
    }
}

/// Canonical filtered flag record after joining against the active milestone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinedFlag {
    pub name: String,
    pub takes_value: bool,
    pub repeatable: bool,
    pub single_valued_ref: bool,
    pub required: bool,
    /// `None` = unconstrained value; `Some(values)` = closed set of admitted values.
    pub allowed_values: Option<Vec<String>>,
}

/// Canonical positional record in the joined verb projection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinedPositional {
    pub name: String,
    pub required: bool,
    pub variadic: bool,
    pub single_valued_ref: bool,
    pub ref_flag_aliases: Vec<String>,
}

/// Canonical joined verb record (ordered by `VerbId`, option values & flags milestone-filtered).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinedVerb {
    pub id: String,
    pub name: Vec<String>,
    pub aliases: Vec<Vec<String>>,
    pub binary: String,
    pub bare_default: bool,
    pub milestone: Milestone,
    pub owner: String,
    pub proof: String,
    pub integration_available: bool,
    pub kind: VerbKind,
    pub visibility: VisibilityScope,
    pub schemas: InputOutputSchema,
    pub worlds: WorldMask,
    pub class: Option<String>,
    pub effects: EffectSurfaceSet,
    pub caveats: CapabilityCheckSet,
    pub budgets: BudgetSpec,
    pub retry: RetryRule,
    pub exits: RefusalSetRef,
    pub docs: DocsRef,
    pub mcp: ProjectionRule,
    pub flags: Vec<JoinedFlag>,
    pub positionals: Vec<JoinedPositional>,
}

/// Result of joining `registries/verbs.toml` against `registries/scope.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinedVerbsProjection {
    pub schema_version: String,
    pub edition: String,
    pub active_milestone: Milestone,
    pub registry_digest: Digest,
    pub scope_digest: Digest,
    pub effective_version_hash: Digest,
    pub executable_verbs: Vec<JoinedVerb>,
    pub external_admitted_verbs: Vec<JoinedVerb>,
    pub omitted_verb_ids: Vec<String>,
    pub pending_scope_roster_ids: Vec<String>,
}

/// Join validated `registries/verbs.toml` against validated `registries/scope.toml`,
/// gating verbs, aliases, flags, and option values to `<= scope.milestone`, sorting
/// canonically by `VerbId`, and computing `effective_version_hash` (ADR-SURF-11, ADR-SCOPE-02).
pub fn join_verbs_with_scope(
    registry: &VerbsRegistryFile,
    scope: &MilestoneScope,
    registry_digest: Digest,
    scope_digest: Digest,
) -> JoinedVerbsProjection {
    let active_milestone = scope.milestone;
    let admitted_scope_verbs: BTreeSet<String> = scope.verbs.iter().map(|v| v.0.clone()).collect();

    let mut top_aliases_by_target: BTreeMap<&str, Vec<&AliasDecl>> = BTreeMap::new();
    for decl in &registry.aliases {
        top_aliases_by_target
            .entry(decl.target_verb.0.as_str())
            .or_default()
            .push(decl);
    }

    // Order strictly by VerbId so row permutation in `verbs.toml` is a complete no-op.
    let mut sorted_verbs: Vec<&VerbSpec> = registry.verbs.iter().collect();
    sorted_verbs.sort_by(|a, b| a.id.0.cmp(&b.id.0));

    let mut present_verb_ids: BTreeSet<String> = BTreeSet::new();
    let mut executable_verbs: Vec<JoinedVerb> = Vec::new();
    let mut external_admitted_verbs: Vec<JoinedVerb> = Vec::new();
    let mut omitted_verb_ids: Vec<String> = Vec::new();

    for verb in sorted_verbs {
        present_verb_ids.insert(verb.id.0.clone());

        let admitted =
            verb.milestone <= active_milestone && admitted_scope_verbs.contains(&verb.id.0);
        if !admitted {
            omitted_verb_ids.push(verb.id.0.clone());
            continue;
        }

        let mut aliases_set: BTreeSet<Vec<String>> = BTreeSet::new();
        for a in &verb.aliases {
            aliases_set.insert(a.0.clone());
        }
        if let Some(decls) = top_aliases_by_target.get(verb.id.0.as_str()) {
            for d in decls {
                let eff_ms = d.milestone.unwrap_or(verb.milestone);
                if eff_ms <= active_milestone {
                    aliases_set.insert(d.alias.0.clone());
                }
            }
        }

        let mut flags: Vec<JoinedFlag> = verb
            .flags
            .iter()
            .filter_map(|f| {
                let eff_flag_ms = f.milestone.unwrap_or(verb.milestone);
                if eff_flag_ms > active_milestone {
                    return None;
                }
                let allowed_values = if f.allowed_values.is_empty() {
                    None
                } else {
                    let mut values: Vec<String> = f
                        .allowed_values
                        .iter()
                        .filter(|opt| opt.milestone.unwrap_or(eff_flag_ms) <= active_milestone)
                        .map(|opt| opt.value.clone())
                        .collect();
                    if values.is_empty() {
                        // All declared option values are bound above `active_milestone`:
                        // omit the flag completely so it can never collapse to unconstrained (§34.7).
                        return None;
                    }
                    values.sort();
                    Some(values)
                };
                Some(JoinedFlag {
                    name: f.name.clone(),
                    takes_value: f.takes_value,
                    repeatable: f.repeatable,
                    single_valued_ref: f.single_valued_ref,
                    required: f.required,
                    allowed_values,
                })
            })
            .collect();
        flags.sort_by(|a, b| a.name.cmp(&b.name));

        let active_flag_names: BTreeSet<&str> = flags.iter().map(|f| f.name.as_str()).collect();
        let positionals: Vec<JoinedPositional> = verb
            .positionals
            .iter()
            .map(|p| {
                let mut ref_aliases: Vec<String> = p
                    .ref_flag_aliases
                    .iter()
                    .filter(|alias| active_flag_names.contains(alias.as_str()))
                    .cloned()
                    .collect();
                ref_aliases.sort();
                JoinedPositional {
                    name: p.name.clone(),
                    required: p.required,
                    variadic: p.variadic,
                    single_valued_ref: p.single_valued_ref,
                    ref_flag_aliases: ref_aliases,
                }
            })
            .collect();

        let mut allowed_exits = verb.exits.allowed_exits.clone();
        allowed_exits.sort_unstable();
        let mut refusal_codes = verb.exits.refusal_codes.clone();
        refusal_codes.sort();

        let joined = JoinedVerb {
            id: verb.id.0.clone(),
            name: verb.name.0.clone(),
            aliases: aliases_set.into_iter().collect(),
            binary: verb.binary.clone(),
            bare_default: verb.bare_default,
            milestone: verb.milestone,
            owner: verb.owner.clone(),
            proof: verb.proof.clone(),
            integration_available: verb.integration_available,
            kind: verb.kind,
            visibility: verb.visibility,
            schemas: verb.schemas.clone(),
            worlds: verb.worlds,
            class: verb.class.as_ref().map(|c| c.0.clone()),
            effects: verb.effects,
            caveats: verb.caveats.clone(),
            budgets: verb.budgets,
            retry: verb.retry.clone(),
            exits: RefusalSetRef {
                allowed_exits,
                refusal_codes,
            },
            docs: verb.docs.clone(),
            mcp: verb.mcp.clone(),
            flags,
            positionals,
        };

        if joined.binary == PRIMARY_CLI_BINARY {
            executable_verbs.push(joined);
        } else {
            external_admitted_verbs.push(joined);
        }
    }

    let pending_scope_roster_ids: Vec<String> = admitted_scope_verbs
        .iter()
        .filter(|id| !present_verb_ids.contains(*id))
        .cloned()
        .collect();

    // Canonical sorted effective-version preimage covering every joined row byte and
    // scope binding, invariant under TOML row permutation.
    let mut all_joined: Vec<&JoinedVerb> = executable_verbs
        .iter()
        .chain(external_admitted_verbs.iter())
        .collect();
    all_joined.sort_by(|a, b| a.id.cmp(&b.id));

    #[derive(Serialize)]
    struct EffectiveVersionPreimage<'a> {
        schema_version: &'a str,
        edition: &'a str,
        active_milestone: Milestone,
        scope_edition: &'a str,
        scope_approved_change: &'a str,
        admitted_scope_verbs: Vec<&'a str>,
        joined_verbs: Vec<&'a JoinedVerb>,
    }

    let preimage = EffectiveVersionPreimage {
        schema_version: &registry.schema_version,
        edition: &registry.edition,
        active_milestone,
        scope_edition: &scope.edition.0,
        scope_approved_change: &scope.approved_change.0,
        admitted_scope_verbs: admitted_scope_verbs.iter().map(String::as_str).collect(),
        joined_verbs: all_joined,
    };
    let jcs_bytes = to_canonical_json_bytes(&preimage)
        .expect("JoinedVerbsProjection preimage is strictly JCS-serializable");
    let effective_version_hash = Digest::of_domain_bytes(EFFECTIVE_VERSION_DOMAIN, &jcs_bytes);

    JoinedVerbsProjection {
        schema_version: registry.schema_version.clone(),
        edition: registry.edition.clone(),
        active_milestone,
        registry_digest,
        scope_digest,
        effective_version_hash,
        executable_verbs,
        external_admitted_verbs,
        omitted_verb_ids,
        pending_scope_roster_ids,
    }
}

/// Validation report for `registries/scope.toml` against the exact §34.7 M0 verb roster.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterCheckReport {
    pub milestone: Milestone,
    pub passed: bool,
    pub expected_count: usize,
    pub actual_count: usize,
    pub missing_ids: Vec<String>,
    pub extra_ids: Vec<String>,
    pub duplicate_ids: Vec<String>,
}

/// Validate that `scope.verbs` binds the exact §34.7 M0 verb roster with no missing,
/// extra (e.g. planted `site.cockpit`), or duplicate entries.
pub fn validate_m0_verb_roster(scope: &MilestoneScope) -> RosterCheckReport {
    let expected: BTreeSet<&str> = CANONICAL_M0_VERB_ROSTER.iter().copied().collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut duplicate_ids: BTreeSet<String> = BTreeSet::new();
    for id in &scope.verbs {
        if !seen.insert(id.0.as_str()) {
            duplicate_ids.insert(id.0.clone());
        }
    }

    let missing_ids: Vec<String> = expected
        .iter()
        .filter(|id| !seen.contains(**id))
        .map(|s| (*s).to_string())
        .collect();
    let extra_ids: Vec<String> = seen
        .iter()
        .filter(|id| !expected.contains(**id))
        .map(|s| (*s).to_string())
        .collect();
    let duplicate_ids: Vec<String> = duplicate_ids.into_iter().collect();

    let passed = scope.milestone == Milestone::M0
        && missing_ids.is_empty()
        && extra_ids.is_empty()
        && duplicate_ids.is_empty();

    RosterCheckReport {
        milestone: scope.milestone,
        passed,
        expected_count: expected.len(),
        actual_count: scope.verbs.len(),
        missing_ids,
        extra_ids,
        duplicate_ids,
    }
}

/// Emit the deterministic, `rustfmt --edition 2024`-clean Rust source for
/// `crates/fquarry-cli/src/generated/verbs.rs`.
///
/// Pure function of `JoinedVerbsProjection` (never reads env, time, cwd, or hash seeds;
/// never embeds raw file digests that vary under TOML row permutation; never mentions
/// omitted or above-milestone verbs or option values).
pub fn generate_verbs_module_source(proj: &JoinedVerbsProjection) -> String {
    let mut out = String::with_capacity(16 * 1024);

    out.push_str("// @generated by `xtask gen-verbs` from `registries/verbs.toml` + `registries/scope.toml`.\n");
    out.push_str("// DO NOT EDIT BY HAND — regenerate with `xtask gen-verbs` and verify with `xtask gen-verbs --check`.\n");
    out.push_str("// Determinism invariant (ADR-SURF-11, App. H.1): ordered by VerbId; future-milestone and\n");
    out.push_str("// unadmitted verbs and option values are completely absent from this generated module.\n\n");

    let _ = writeln!(
        out,
        "/// `FMT-VERBS-1` schema identifier.\npub const VERBS_SCHEMA_VERSION: &str = {:?};",
        proj.schema_version
    );
    let _ = writeln!(
        out,
        "/// Verb registry edition.\npub const REGISTRY_EDITION: &str = {:?};",
        proj.edition
    );
    let _ = writeln!(
        out,
        "/// Active milestone locked by `registries/scope.toml`.\npub const ACTIVE_MILESTONE: &str = {:?};",
        proj.active_milestone.to_string()
    );
    let _ = writeln!(
        out,
        "/// Canonical BLAKE3-256 effective-version hash over joined rows and scope bindings.\npub const EFFECTIVE_VERSION_HASH: &str =\n    {:?};\n",
        proj.effective_version_hash.to_hex()
    );

    out.push_str(
        "/// Generated CLI flag specification (option values already gated to `<= ACTIVE_MILESTONE`).\n",
    );
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n");
    out.push_str("pub struct GeneratedFlag {\n");
    out.push_str("    pub name: &'static str,\n");
    out.push_str("    pub takes_value: bool,\n");
    out.push_str("    pub repeatable: bool,\n");
    out.push_str("    pub single_valued_ref: bool,\n");
    out.push_str("    pub required: bool,\n");
    out.push_str(
        "    /// `None` = unconstrained value; `Some(values)` = closed set (`Some(&[])` rejects all values).\n",
    );
    out.push_str("    pub allowed_values: Option<&'static [&'static str]>,\n");
    out.push_str("}\n\n");

    out.push_str("/// Generated positional argument specification.\n");
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n");
    out.push_str("pub struct GeneratedPositional {\n");
    out.push_str("    pub name: &'static str,\n");
    out.push_str("    pub required: bool,\n");
    out.push_str("    pub variadic: bool,\n");
    out.push_str("    pub single_valued_ref: bool,\n");
    out.push_str("    pub ref_flag_aliases: &'static [&'static str],\n");
    out.push_str("}\n\n");

    out.push_str("/// Generated executable verb table entry (ADR-SURF-11, §34.4).\n");
    out.push_str("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n");
    out.push_str("pub struct GeneratedVerb {\n");
    out.push_str("    pub id: &'static str,\n");
    out.push_str("    pub path: &'static [&'static str],\n");
    out.push_str("    pub aliases: &'static [&'static [&'static str]],\n");
    out.push_str("    pub binary: &'static str,\n");
    out.push_str("    pub bare_default: bool,\n");
    out.push_str("    pub milestone: &'static str,\n");
    out.push_str("    pub owner: &'static str,\n");
    out.push_str("    pub proof: &'static str,\n");
    out.push_str("    pub integration_available: bool,\n");
    out.push_str("    pub kind: &'static str,\n");
    out.push_str("    pub visibility: &'static str,\n");
    out.push_str("    pub input_schema: &'static str,\n");
    out.push_str("    pub output_schema: &'static str,\n");
    out.push_str("    pub units_basis: &'static str,\n");
    out.push_str(
        "    /// World bitmask: bit 0 = Sim, bit 1 = Replay, bit 2 = Shadow, bit 3 = Reality.\n",
    );
    out.push_str("    pub world_mask: u8,\n");
    out.push_str("    pub action_class: Option<&'static str>,\n");
    out.push_str("    pub summary: &'static str,\n");
    out.push_str("    pub allowed_exits: &'static [u8],\n");
    out.push_str("    pub refusal_codes: &'static [&'static str],\n");
    out.push_str("    pub next_actions: &'static [&'static str],\n");
    out.push_str("    pub safe_examples: &'static [&'static str],\n");
    out.push_str("    pub flags: &'static [GeneratedFlag],\n");
    out.push_str("    pub positionals: &'static [GeneratedPositional],\n");
    out.push_str("}\n\n");

    out.push_str(
        "/// Admitted executable `fquarry` verbs at `ACTIVE_MILESTONE`, sorted by `id`.\n",
    );
    emit_verb_slice(&mut out, "EXECUTABLE_VERBS", &proj.executable_verbs);
    out.push('\n');

    out.push_str(
        "/// Admitted non-`fquarry` binary verbs (e.g. `fquarry-verify`) at `ACTIVE_MILESTONE`, sorted by `id`.\n",
    );
    emit_verb_slice(
        &mut out,
        "EXTERNAL_ADMITTED_VERBS",
        &proj.external_admitted_verbs,
    );

    out
}

fn emit_verb_slice(out: &mut String, const_name: &str, verbs: &[JoinedVerb]) {
    if verbs.is_empty() {
        let _ = writeln!(out, "pub const {const_name}: &[GeneratedVerb] = &[];");
        return;
    }
    out.push_str("#[rustfmt::skip]\n");
    let _ = writeln!(out, "pub const {const_name}: &[GeneratedVerb] = &[");
    for verb in verbs {
        emit_generated_verb(out, verb);
    }
    out.push_str("];\n");
}

fn emit_generated_verb(out: &mut String, v: &JoinedVerb) {
    out.push_str("    GeneratedVerb {\n");
    let _ = writeln!(out, "        id: {:?},", v.id);
    emit_str_slice_field(out, "path", &v.name);
    emit_nested_str_slice_field(out, "aliases", &v.aliases);
    let _ = writeln!(out, "        binary: {:?},", v.binary);
    let _ = writeln!(out, "        bare_default: {},", v.bare_default);
    let _ = writeln!(out, "        milestone: {:?},", v.milestone.to_string());
    let _ = writeln!(out, "        owner: {:?},", v.owner);
    let _ = writeln!(out, "        proof: {:?},", v.proof);
    let _ = writeln!(
        out,
        "        integration_available: {},",
        v.integration_available
    );
    let _ = writeln!(out, "        kind: {:?},", v.kind.as_str());
    let _ = writeln!(out, "        visibility: {:?},", v.visibility.as_str());
    let _ = writeln!(out, "        input_schema: {:?},", v.schemas.input);
    let _ = writeln!(out, "        output_schema: {:?},", v.schemas.output);
    let _ = writeln!(out, "        units_basis: {:?},", v.schemas.units_basis);
    let _ = writeln!(out, "        world_mask: {},", v.worlds.to_bits());
    match &v.class {
        Some(cls) => {
            let _ = writeln!(out, "        action_class: Some({cls:?}),");
        }
        None => {
            out.push_str("        action_class: None,\n");
        }
    }
    let _ = writeln!(out, "        summary: {:?},", v.docs.summary);
    emit_u8_slice_field(out, "allowed_exits", &v.exits.allowed_exits);
    emit_str_slice_field(out, "refusal_codes", &v.exits.refusal_codes);
    emit_str_slice_field(out, "next_actions", &v.docs.next_actions);
    emit_str_slice_field(out, "safe_examples", &v.docs.safe_examples);
    emit_flags_field(out, &v.flags);
    emit_positionals_field(out, &v.positionals);
    out.push_str("    },\n");
}

fn emit_u8_slice_field(out: &mut String, field: &str, values: &[u8]) {
    if values.is_empty() {
        let _ = writeln!(out, "        {field}: &[],");
        return;
    }
    let rendered: Vec<String> = values.iter().map(u8::to_string).collect();
    let inline = format!("        {field}: &[{}],", rendered.join(", "));
    if inline.len() <= 100 {
        out.push_str(&inline);
        out.push('\n');
    } else {
        let _ = writeln!(out, "        {field}: &[");
        for item in rendered {
            let _ = writeln!(out, "            {item},");
        }
        out.push_str("        ],\n");
    }
}

fn emit_str_slice_field(out: &mut String, field: &str, values: &[String]) {
    emit_str_slice_field_indented(out, "        ", field, values);
}

fn emit_str_slice_field_indented(out: &mut String, indent: &str, field: &str, values: &[String]) {
    if values.is_empty() {
        let _ = writeln!(out, "{indent}{field}: &[],");
        return;
    }
    let rendered: Vec<String> = values.iter().map(|s| format!("{s:?}")).collect();
    let inline = format!("{indent}{field}: &[{}],", rendered.join(", "));
    if inline.len() <= 100 {
        out.push_str(&inline);
        out.push('\n');
    } else {
        let _ = writeln!(out, "{indent}{field}: &[");
        for item in rendered {
            let _ = writeln!(out, "{indent}    {item},");
        }
        let _ = writeln!(out, "{indent}],");
    }
}

fn emit_nested_str_slice_field(out: &mut String, field: &str, lists: &[Vec<String>]) {
    if lists.is_empty() {
        let _ = writeln!(out, "        {field}: &[],");
        return;
    }
    let rendered: Vec<String> = lists
        .iter()
        .map(|inner| {
            let toks: Vec<String> = inner.iter().map(|s| format!("{s:?}")).collect();
            format!("&[{}]", toks.join(", "))
        })
        .collect();
    let inline = format!("        {field}: &[{}],", rendered.join(", "));
    if inline.len() <= 100 {
        out.push_str(&inline);
        out.push('\n');
    } else {
        let _ = writeln!(out, "        {field}: &[");
        for item in rendered {
            let _ = writeln!(out, "            {item},");
        }
        out.push_str("        ],\n");
    }
}

fn emit_flags_field(out: &mut String, flags: &[JoinedFlag]) {
    if flags.is_empty() {
        out.push_str("        flags: &[],\n");
        return;
    }
    out.push_str("        flags: &[\n");
    for f in flags {
        out.push_str("            GeneratedFlag {\n");
        let _ = writeln!(out, "                name: {:?},", f.name);
        let _ = writeln!(out, "                takes_value: {},", f.takes_value);
        let _ = writeln!(out, "                repeatable: {},", f.repeatable);
        let _ = writeln!(
            out,
            "                single_valued_ref: {},",
            f.single_valued_ref
        );
        let _ = writeln!(out, "                required: {},", f.required);
        emit_opt_str_slice_field_indented(
            out,
            "                ",
            "allowed_values",
            f.allowed_values.as_deref(),
        );
        out.push_str("            },\n");
    }
    out.push_str("        ],\n");
}

fn emit_opt_str_slice_field_indented(
    out: &mut String,
    indent: &str,
    field: &str,
    values: Option<&[String]>,
) {
    let Some(values) = values else {
        let _ = writeln!(out, "{indent}{field}: None,");
        return;
    };
    if values.is_empty() {
        let _ = writeln!(out, "{indent}{field}: Some(&[]),");
        return;
    }
    let rendered: Vec<String> = values.iter().map(|s| format!("{s:?}")).collect();
    let inline = format!("{indent}{field}: Some(&[{}]),", rendered.join(", "));
    if inline.len() <= 100 {
        out.push_str(&inline);
        out.push('\n');
    } else {
        let _ = writeln!(out, "{indent}{field}: Some(&[");
        for item in rendered {
            let _ = writeln!(out, "{indent}    {item},");
        }
        let _ = writeln!(out, "{indent}]),");
    }
}

fn emit_positionals_field(out: &mut String, positionals: &[JoinedPositional]) {
    if positionals.is_empty() {
        out.push_str("        positionals: &[],\n");
        return;
    }
    out.push_str("        positionals: &[\n");
    for p in positionals {
        out.push_str("            GeneratedPositional {\n");
        let _ = writeln!(out, "                name: {:?},", p.name);
        let _ = writeln!(out, "                required: {},", p.required);
        let _ = writeln!(out, "                variadic: {},", p.variadic);
        let _ = writeln!(
            out,
            "                single_valued_ref: {},",
            p.single_valued_ref
        );
        emit_str_slice_field_indented(
            out,
            "                ",
            "ref_flag_aliases",
            &p.ref_flag_aliases,
        );
        out.push_str("            },\n");
    }
    out.push_str("        ],\n");
}

/// Execution mode for `xtask gen-verbs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenVerbsOptions {
    pub verbs_path: PathBuf,
    pub scope_path: PathBuf,
    pub out_path: PathBuf,
    pub check_only: bool,
    pub check_roster: bool,
    pub report_output: Option<PathBuf>,
}

impl GenVerbsOptions {
    pub fn for_root(root: &Path) -> Self {
        Self {
            verbs_path: root.join("registries/verbs.toml"),
            scope_path: root.join("registries/scope.toml"),
            out_path: root.join("crates/fquarry-cli/src/generated/verbs.rs"),
            check_only: false,
            check_roster: false,
            report_output: None,
        }
    }
}

/// Canonical JSON output emitted by `xtask gen-verbs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenVerbsReport {
    pub status: String,
    pub mode: String,
    pub exit_code: i32,
    pub refusal_code: Option<String>,
    pub next_action: Option<String>,
    pub active_milestone: Option<Milestone>,
    pub registry_digest: Option<Digest>,
    pub scope_digest: Option<Digest>,
    pub generated_table_digest: Option<Digest>,
    pub effective_version_hash: Option<Digest>,
    pub executable_verb_ids: Vec<String>,
    pub external_admitted_verb_ids: Vec<String>,
    pub omitted_verb_ids: Vec<String>,
    pub pending_scope_roster_ids: Vec<String>,
    pub roster_check: Option<RosterCheckReport>,
    pub errors: Vec<String>,
}

/// Programmatic entry point for `xtask gen-verbs` (used by both the CLI and tests).
pub fn run_gen_verbs(opts: &GenVerbsOptions) -> GenVerbsReport {
    let mode = match (opts.check_only, opts.check_roster) {
        (true, true) => "check+check-roster",
        (true, false) => "check",
        (false, true) => "check-roster",
        (false, false) => "generate",
    }
    .to_string();

    let scope_bytes = match fs::read(&opts.scope_path) {
        Ok(b) => b,
        Err(e) => {
            return failed_report(
                mode,
                vec![format!(
                    "cannot read scope registry `{}`: {e}",
                    opts.scope_path.display()
                )],
            );
        }
    };
    let scope_digest = Digest::of_bytes(&scope_bytes);
    let scope_text = match String::from_utf8(scope_bytes) {
        Ok(s) => s,
        Err(e) => {
            return failed_report(
                mode,
                vec![format!(
                    "scope registry `{}` is not valid UTF-8: {e}",
                    opts.scope_path.display()
                )],
            );
        }
    };
    let scope = match parse_and_validate_scope(&scope_text) {
        Ok(s) => s,
        Err(vs) => {
            return failed_report(
                mode,
                vs.into_iter()
                    .map(|v| format!("{:?}: {}", v.kind, v.detail))
                    .collect(),
            );
        }
    };

    let verbs_bytes = match fs::read(&opts.verbs_path) {
        Ok(b) => b,
        Err(e) => {
            return failed_report(
                mode,
                vec![format!(
                    "cannot read verbs registry `{}`: {e}",
                    opts.verbs_path.display()
                )],
            );
        }
    };
    let registry_digest = Digest::of_bytes(&verbs_bytes);
    let verbs_text = match String::from_utf8(verbs_bytes) {
        Ok(s) => s,
        Err(e) => {
            return failed_report(
                mode,
                vec![format!(
                    "verbs registry `{}` is not valid UTF-8: {e}",
                    opts.verbs_path.display()
                )],
            );
        }
    };
    let registry = match parse_and_validate_verbs_registry(&verbs_text) {
        Ok(r) => r,
        Err(errs) => {
            return failed_report(mode, errs.into_iter().map(|e| e.to_string()).collect());
        }
    };

    let proj = join_verbs_with_scope(&registry, &scope, registry_digest, scope_digest);
    let generated_source = generate_verbs_module_source(&proj);
    let generated_table_digest = Digest::of_bytes(generated_source.as_bytes());

    let mut errors = Vec::new();
    let roster_check = if opts.check_roster {
        let rc = validate_m0_verb_roster(&scope);
        if !rc.passed {
            if rc.milestone != Milestone::M0 {
                errors.push(format!(
                    "M0 roster check requires scope milestone M0, got {}",
                    rc.milestone
                ));
            }
            if !rc.missing_ids.is_empty() {
                errors.push(format!(
                    "scope.toml is missing §34.7 M0 roster verb IDs: {}",
                    rc.missing_ids.join(", ")
                ));
            }
            if !rc.extra_ids.is_empty() {
                errors.push(format!(
                    "scope.toml binds out-of-roster M0 verb IDs: {}",
                    rc.extra_ids.join(", ")
                ));
            }
            if !rc.duplicate_ids.is_empty() {
                errors.push(format!(
                    "scope.toml repeats M0 verb IDs: {}",
                    rc.duplicate_ids.join(", ")
                ));
            }
        }
        Some(rc)
    } else {
        None
    };

    if opts.check_only {
        match fs::read(&opts.out_path) {
            Ok(existing) => {
                if existing != generated_source.as_bytes() {
                    let existing_digest = Digest::of_bytes(&existing);
                    errors.push(format!(
                        "generated verb table drift at `{}`: expected digest {}, found {}",
                        opts.out_path.display(),
                        generated_table_digest.to_hex(),
                        existing_digest.to_hex()
                    ));
                }
            }
            Err(e) => {
                errors.push(format!(
                    "missing or unreadable generated verb table `{}`: {e}",
                    opts.out_path.display()
                ));
            }
        }
    } else if !opts.check_roster {
        if let Some(parent) = opts.out_path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = fs::create_dir_all(parent)
        {
            errors.push(format!(
                "failed creating parent directory `{}`: {e}",
                parent.display()
            ));
        }
        if errors.is_empty()
            && let Err(e) = fs::write(&opts.out_path, generated_source.as_bytes())
        {
            errors.push(format!(
                "failed writing generated verb table `{}`: {e}",
                opts.out_path.display()
            ));
        }
    }

    let ok = errors.is_empty();
    GenVerbsReport {
        status: if ok {
            "pass_self_verified".to_string()
        } else {
            "refused".to_string()
        },
        mode,
        exit_code: if ok { EXIT_OK } else { EXIT_VERIFY_FAILURE },
        refusal_code: if ok {
            None
        } else {
            Some(REFUSAL_SCOPE_DIVERGENCE.to_string())
        },
        next_action: if ok {
            None
        } else {
            Some(NEXT_ACTION_SCOPE_DIVERGENCE.to_string())
        },
        active_milestone: Some(proj.active_milestone),
        registry_digest: Some(proj.registry_digest),
        scope_digest: Some(proj.scope_digest),
        generated_table_digest: Some(generated_table_digest),
        effective_version_hash: Some(proj.effective_version_hash),
        executable_verb_ids: proj.executable_verbs.into_iter().map(|v| v.id).collect(),
        external_admitted_verb_ids: proj
            .external_admitted_verbs
            .into_iter()
            .map(|v| v.id)
            .collect(),
        omitted_verb_ids: proj.omitted_verb_ids,
        pending_scope_roster_ids: proj.pending_scope_roster_ids,
        roster_check,
        errors,
    }
}

fn failed_report(mode: String, errors: Vec<String>) -> GenVerbsReport {
    GenVerbsReport {
        status: "refused".to_string(),
        mode,
        exit_code: EXIT_VERIFY_FAILURE,
        refusal_code: Some(REFUSAL_SCOPE_DIVERGENCE.to_string()),
        next_action: Some(NEXT_ACTION_SCOPE_DIVERGENCE.to_string()),
        active_milestone: None,
        registry_digest: None,
        scope_digest: None,
        generated_table_digest: None,
        effective_version_hash: None,
        executable_verb_ids: Vec::new(),
        external_admitted_verb_ids: Vec::new(),
        omitted_verb_ids: Vec::new(),
        pending_scope_roster_ids: Vec::new(),
        roster_check: None,
        errors,
    }
}

/// CLI handler for `xtask gen-verbs [...]`.
pub fn run_gen_verbs_cli(args: &[String]) -> i32 {
    let mut root = PathBuf::from(".");
    let mut explicit_verbs: Option<PathBuf> = None;
    let mut explicit_scope: Option<PathBuf> = None;
    let mut explicit_out: Option<PathBuf> = None;
    let mut check_only = false;
    let mut check_roster = false;
    let mut report_output: Option<PathBuf> = None;

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--help" | "-h" => {
                println!("Usage:");
                println!(
                    "  xtask gen-verbs [--root <dir>] [--verbs <path>] [--scope <path>] [--out <path>]"
                );
                println!("                  [--check] [--check-roster] [--output <path>]");
                return EXIT_OK;
            }
            "--root" => {
                let Some(v) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--root`");
                };
                root = PathBuf::from(v);
                idx += 2;
            }
            "--verbs" => {
                let Some(v) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--verbs`");
                };
                explicit_verbs = Some(PathBuf::from(v));
                idx += 2;
            }
            "--scope" => {
                let Some(v) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--scope`");
                };
                explicit_scope = Some(PathBuf::from(v));
                idx += 2;
            }
            "--out" => {
                let Some(v) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--out`");
                };
                explicit_out = Some(PathBuf::from(v));
                idx += 2;
            }
            "--output" => {
                let Some(v) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--output`");
                };
                report_output = Some(PathBuf::from(v));
                idx += 2;
            }
            "--check" => {
                check_only = true;
                idx += 1;
            }
            "--check-roster" => {
                check_roster = true;
                idx += 1;
            }
            unknown => {
                return emit_usage(&format!("unknown flag `{unknown}` for `gen-verbs`"));
            }
        }
    }

    let mut opts = GenVerbsOptions::for_root(&root);
    if let Some(p) = explicit_verbs {
        opts.verbs_path = p;
    }
    if let Some(p) = explicit_scope {
        opts.scope_path = p;
    }
    if let Some(p) = explicit_out {
        opts.out_path = p;
    }
    opts.check_only = check_only;
    opts.check_roster = check_roster;
    opts.report_output = report_output.clone();

    let report = run_gen_verbs(&opts);
    let json = match to_canonical_json_string(&report) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("xtask gen-verbs: failed serializing report: {e}");
            return EXIT_VERIFY_FAILURE;
        }
    };

    if let Some(ref out_file) = report_output {
        if let Some(parent) = out_file.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = fs::create_dir_all(parent)
        {
            eprintln!(
                "xtask gen-verbs: failed creating report parent `{}`: {e}",
                parent.display()
            );
            return EXIT_VERIFY_FAILURE;
        }
        if let Err(e) = fs::write(out_file, &json) {
            eprintln!(
                "xtask gen-verbs: failed writing report `{}`: {e}",
                out_file.display()
            );
            return EXIT_VERIFY_FAILURE;
        }
    }

    println!("{json}");
    report.exit_code
}

fn emit_usage(why: &str) -> i32 {
    #[derive(Serialize)]
    struct UsageRefusal<'a> {
        exit_code: i32,
        next_action: &'a str,
        refusal_code: &'a str,
        why: &'a str,
    }
    let payload = UsageRefusal {
        exit_code: EXIT_USAGE,
        next_action: NEXT_ACTION_CLI_USAGE,
        refusal_code: REFUSAL_CLI_USAGE,
        why,
    };
    if let Ok(json) = to_canonical_json_string(&payload) {
        println!("{json}");
    }
    EXIT_USAGE
}
