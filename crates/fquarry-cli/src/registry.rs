//! Editioned command data joined to the milestone allowlist (BD-002).
//!
//! The parser and documentation use the same compiled view. Registry comments
//! and row order are digest-neutral; every effective typed field is bound.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::{Deserialize, Serialize};

pub const REGISTRY_SCHEMA: &str = "fquarry.verbs.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Milestone {
    M0,
    M1,
    M2,
    M3,
    M4,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionValue {
    pub value: String,
    pub milestone: Milestone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionSpec {
    /// Bare long-option name, without the leading two hyphens.
    pub name: String,
    /// Other spellings of the same argument, bare like `name`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    pub value_name: String,
    #[serde(default)]
    pub required: bool,
    /// None admits an arbitrary string; an empty Some admits no value.
    #[serde(default)]
    pub values: Option<Vec<OptionValue>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionalSpec {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub minimum: u8,
    #[serde(default)]
    pub maximum: u8,
    /// Normalize the single positional spelling into this option.
    #[serde(default)]
    pub bind_option: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbSpec {
    pub id: String,
    #[serde(rename = "command")]
    pub path: String,
    #[serde(rename = "unlock_milestone")]
    pub milestone: Milestone,
    pub active: bool,
    pub owner: String,
    /// Planned gate binding, not a passing verdict.
    pub proof: String,
    pub summary: String,
    pub binary: String,
    pub worlds: Vec<String>,
    pub handler_available: bool,
    pub effects: Vec<String>,
    pub input_schema: String,
    pub output_schema: String,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub options: Vec<OptionSpec>,
    #[serde(default)]
    pub positionals: PositionalSpec,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub mutually_exclusive: Vec<Vec<String>>,
    #[serde(default)]
    pub examples: Vec<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AliasBinding {
    alias: String,
    target_verb: String,
    active: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegistryDocument {
    schema: String,
    edition: String,
    verbs: Vec<VerbSpec>,
    #[serde(default)]
    aliases: Vec<AliasBinding>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeDocument {
    milestone: Milestone,
    edition: String,
    approved_change: String,
    verbs: Vec<String>,
    required_exit_stages: Vec<String>,
    packages: Vec<ScopePackage>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopePackage {
    name: String,
    closure: String,
    unlock_milestone: Milestone,
    counted: bool,
    owner: String,
    consumer: String,
    required_evidence: String,
}

/// Validated, active fquarry routes only. Future routes and other binaries
/// cannot be reached through this registry's parser. Future `fquarry` verbs
/// registered above the active milestone are kept separately for `INV-SCOPE-1`
/// unavailable-only documentation lookup in `robot-docs verb`.
#[derive(Clone, Debug)]
pub struct Registry {
    verbs: Vec<VerbSpec>,
    future_verbs: Vec<VerbSpec>,
    digest: WireDigest,
    milestone: Milestone,
    missing_bindings: Vec<String>,
}

impl Registry {
    pub fn embedded() -> Result<Self, String> {
        Self::from_toml(
            include_str!("../../../registries/verbs.toml"),
            include_str!("../../../registries/scope.toml"),
        )
    }

    pub fn from_toml(verbs: &str, scope: &str) -> Result<Self, String> {
        if verbs.len() > 1_048_576 || scope.len() > 1_048_576 {
            return Err("registry exceeds its one MiB input budget".into());
        }
        let document: RegistryDocument =
            toml::from_str(verbs).map_err(|e| format!("invalid verb registry: {e}"))?;
        let scope: ScopeDocument =
            toml::from_str(scope).map_err(|e| format!("invalid scope registry: {e}"))?;
        if document.schema != REGISTRY_SCHEMA || document.edition.trim().is_empty() {
            return Err("unsupported verb registry schema or missing edition".into());
        }
        if scope.edition.trim().is_empty() || scope.approved_change.trim().is_empty() {
            return Err("scope must bind its edition and approved decision".into());
        }
        validate_scope_packages(&scope)?;
        let bindings: BTreeSet<_> = scope.verbs.iter().cloned().collect();
        if bindings.len() != scope.verbs.len() || bindings.iter().any(|id| !valid_id(id)) {
            return Err("scope has a duplicate or invalid verb ID".into());
        }
        if document.verbs.len() > 1_024 {
            return Err("verb registry exceeds its 1024-row budget".into());
        }
        let mut rows = BTreeMap::new();
        for mut row in document.verbs {
            validate_verb(&mut row)?;
            if rows.insert(row.id.clone(), row).is_some() {
                return Err("duplicate verb ID".into());
            }
        }
        for alias in document.aliases {
            let target = rows
                .get_mut(&alias.target_verb)
                .ok_or("alias targets an absent verb")?;
            if !valid_path(&alias.alias) {
                return Err("invalid alias command path".into());
            }
            if alias.active {
                target.aliases.push(alias.alias);
            }
        }
        let mut paths = BTreeSet::new();
        for row in rows.values_mut() {
            row.aliases.sort();
            for path in std::iter::once(&row.path).chain(&row.aliases) {
                if !paths.insert((row.binary.clone(), path.clone())) {
                    return Err("command path or alias collision".into());
                }
            }
        }
        let missing_bindings = bindings
            .iter()
            .filter(|id| !rows.contains_key(*id))
            .cloned()
            .collect();
        let mut effective = Vec::new();
        let mut future_verbs = Vec::new();
        for mut row in rows.into_values() {
            if row.active && row.milestone <= scope.milestone && bindings.contains(&row.id) {
                for option in &mut row.options {
                    if let Some(values) = &mut option.values {
                        values.retain(|v| v.milestone <= scope.milestone);
                    }
                }
                effective.push(row);
            } else if row.binary == "fquarry" && row.milestone > scope.milestone {
                future_verbs.push(row);
            }
        }
        #[derive(Serialize)]
        struct Effective<'a> {
            schema: &'a str,
            edition: &'a str,
            scope_edition: &'a str,
            milestone: Milestone,
            bindings: &'a BTreeSet<String>,
            verbs: &'a [VerbSpec],
        }
        let canonical = to_jcs_bytes(
            &Effective {
                schema: REGISTRY_SCHEMA,
                edition: &document.edition,
                scope_edition: &scope.edition,
                milestone: scope.milestone,
                bindings: &bindings,
                verbs: &effective,
            },
            DecodeBudget::standard(),
        )
        .map_err(|e| format!("cannot encode effective registry: {e}"))?;
        let digest = WireDigest::parse_hex(blake3::hash(&canonical).to_hex().as_str())
            .map_err(|e| e.to_string())?;
        effective.retain(|row| row.binary == "fquarry");
        Ok(Self {
            verbs: effective,
            future_verbs,
            digest,
            milestone: scope.milestone,
            missing_bindings,
        })
    }

    pub fn verbs(&self) -> &[VerbSpec] {
        &self.verbs
    }

    /// Verbs registered in `verbs.toml` for `fquarry` above the active milestone.
    /// Never admitted to `parse()` or `find()`, and exposed by `robot-docs verb`
    /// only with unavailable status and `fquarry robot-docs tour` (`INV-SCOPE-1`).
    pub fn future_verbs(&self) -> &[VerbSpec] {
        &self.future_verbs
    }

    pub fn find_future_verb(&self, path: &str) -> Option<&VerbSpec> {
        self.future_verbs
            .iter()
            .find(|verb| verb.path == path || verb.aliases.iter().any(|a| a == path))
    }

    pub fn find(&self, id: &str) -> Option<&VerbSpec> {
        self.verbs.iter().find(|verb| verb.id == id)
    }

    pub fn digest(&self) -> WireDigest {
        self.digest.clone()
    }

    pub fn milestone(&self) -> Milestone {
        self.milestone
    }

    pub fn missing_bindings(&self) -> &[String] {
        &self.missing_bindings
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.as_bytes()[0].is_ascii_lowercase()
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.'))
}

fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 128
        && path
            .split(' ')
            .all(|part| valid_id(part) && !part.contains('.'))
}

fn validate_scope_packages(scope: &ScopeDocument) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for package in &scope.packages {
        if !valid_id(&package.name)
            || !matches!(
                package.closure.as_str(),
                "main" | "ingest" | "mcp" | "oracle"
            )
            || package.owner.trim().is_empty()
            || package.consumer.trim().is_empty()
            || package.required_evidence.trim().is_empty()
            || !names.insert((&package.closure, &package.name))
        {
            return Err("invalid or duplicate scope package binding".into());
        }
        // Membership admission remains xtask's responsibility. Reading a future
        // package here must not silently change the active route milestone.
        let _ = (package.unlock_milestone, package.counted);
    }
    for stage in &scope.required_exit_stages {
        WireDigest::parse_hex(stage).map_err(|e| format!("invalid exit stage binding: {e}"))?;
    }
    Ok(())
}

fn validate_verb(row: &mut VerbSpec) -> Result<(), String> {
    if !valid_id(&row.id)
        || !valid_path(&row.path)
        || !matches!(
            row.binary.as_str(),
            "fquarry" | "fquarry-verify" | "fquarry-mirror"
        )
        || row.owner.trim().is_empty()
        || row.proof.trim().is_empty()
        || row.summary.trim().is_empty()
        || row.input_schema.trim().is_empty()
        || row.output_schema != "fquarry.envelope.v1"
    {
        return Err(format!("invalid verb metadata for '{}'", row.id));
    }
    if row.worlds.is_empty()
        || row
            .worlds
            .iter()
            .any(|w| !matches!(w.as_str(), "Sim" | "Replay" | "Shadow" | "Reality"))
        || row.worlds.iter().collect::<BTreeSet<_>>().len() != row.worlds.len()
        || row.aliases.iter().any(|a| !valid_path(a))
    {
        return Err(format!("invalid world mask or alias for '{}'", row.id));
    }
    let mut names = BTreeSet::new();
    for flag in &row.flags {
        let name = flag.strip_prefix("--").ok_or("flag must start with --")?;
        if !valid_id(name) || name.contains('.') || !names.insert(name.to_owned()) {
            return Err("invalid or duplicate boolean flag".into());
        }
    }
    for option in &mut row.options {
        if !valid_id(&option.name)
            || option.name.contains('.')
            || option.value_name.trim().is_empty()
            || !names.insert(option.name.clone())
        {
            return Err("invalid or duplicate value option".into());
        }
        if let Some(values) = &mut option.values {
            let mut seen = BTreeSet::new();
            if values
                .iter()
                .any(|v| v.value.is_empty() || !seen.insert(v.value.clone()))
            {
                return Err("invalid or duplicate option value".into());
            }
            values.sort_by(|a, b| a.value.cmp(&b.value));
        }
    }
    if row.positionals.minimum > row.positionals.maximum
        || row.positionals.maximum > 16
        || (row.positionals.maximum > 0 && row.positionals.name.is_empty())
        || row.positionals.bind_option.as_ref().is_some_and(|name| {
            row.positionals.minimum != 0
                || row.positionals.maximum != 1
                || !row.options.iter().any(|option| &option.name == name)
        })
    {
        return Err("invalid positional argument schema".into());
    }
    for group in &row.mutually_exclusive {
        if group.len() < 2
            || group.iter().collect::<BTreeSet<_>>().len() != group.len()
            || group.iter().any(|name| !names.contains(name))
        {
            return Err("invalid mutually exclusive argument group".into());
        }
    }
    // After the groups, which name an option by its own name.
    for alias in row.options.iter().flat_map(|option| &option.aliases) {
        if !valid_id(alias) || alias.contains('.') || !names.insert(alias.clone()) {
            return Err("invalid or duplicate option alias".into());
        }
    }
    row.flags.sort();
    row.options.sort_by(|a, b| a.name.cmp(&b.name));
    row.worlds.sort();
    row.effects.sort();
    Ok(())
}
