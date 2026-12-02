//! Strict typed TOML registry loader and canonical `RegistryCutRef` digest
//! (`fquarry-core::registry`, WP-02 / BD-007, plan §34.4, §36.4, App. H.1, ADR-SURF-11).
//!
//! Boundary & guarantees:
//! - Pure and zero-I/O: operates strictly on caller-provided UTF-8 `&str` or raw `&[u8]`
//!   bytes (never touches `std::fs`, environment variables, host clocks, or network).
//! - Rejects inputs exceeding `MAX_REGISTRY_BYTES`, invalid UTF-8, duplicate keys,
//!   tables defined twice, invalid TOML syntax, missing `schema_version`, non-string
//!   `schema_version`, unsupported `schema_version`, unknown fields (at any nesting
//!   depth when the target type uses `#[serde(deny_unknown_fields)]`), and schema
//!   validation violations — returning a typed `RegistryLoadError` (never introducing a
//!   new `FQUARRY-REF-*` code).
//! - Records the canonical content digest in `RegistryCutRef`: domain-separated
//!   BLAKE3-256 (`be_u64(tag.len()) || "fquarry.registry.cut.v1" || jcs_bytes`) over
//!   the RFC 8785 JCS UTF-8 encoding of `{ registry_id, schema_version, body }`.
//! - **Whitespace & comment rule (DESIGN, App. H.1 / BD-007):** because `content_digest`
//!   commits to the canonical JCS serialization of the parsed typed rows rather than raw
//!   source formatting, whitespace-only and comment-only edits in a TOML registry are
//!   strictly **digest-neutral**, while any semantic change (even one byte in a row
//!   value, key, or array element order) changes `content_digest`.

use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::envelope::{RefusalKind, RetryClass, ScopeKind};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Bounded registry input size ceiling (8 MiB, §13.4 bounded decoding).
pub const MAX_REGISTRY_BYTES: usize = 8 * 1024 * 1024;

/// Protocol domain-separation tag for `RegistryCutRef.content_digest` (App. H.1, §34.4).
pub const REGISTRY_CUT_DOMAIN: &str = "fquarry.registry.cut.v1";

/// Protocol domain-separation tag for `ActiveScope.cut_digest` (ADR-SCOPE-02, INV-SURF-11).
pub const SCOPE_CUT_DOMAIN: &str = "fquarry.scope.cut.v1";

/// Logical registry ID for `registries/refusals.toml` (App. H.1, BD-007).
pub const REFUSAL_REGISTRY_ID: &str = "refusals";

/// Canonical schema version for `registries/refusals.toml` (App. H.1, BD-007).
pub const REFUSAL_REGISTRY_SCHEMA_VERSION: &str = "fquarry.refusals.v1";

/// Canonical RFC 8785 JCS budget for registry canonicalization.
pub const fn registry_decode_budget() -> DecodeBudget {
    DecodeBudget::new(MAX_REGISTRY_BYTES, MAX_REGISTRY_BYTES, 32, 65_536)
}

/// Trait implemented by every versioned TOML registry under `registries/` (App. H.1).
pub trait VersionedRegistry: DeserializeOwned + Serialize {
    /// Logical registry identifier (e.g., `"refusals"` for `registries/refusals.toml`).
    const REGISTRY_ID: &'static str;

    /// Exact schema version required by this typed loader (e.g., `"fquarry.refusals.v1"`).
    const EXPECTED_SCHEMA_VERSION: &'static str;

    /// Return the parsed `schema_version` field from this registry document.
    fn schema_version(&self) -> &str;
}

/// Typed classification for strict registry loading failures.
///
/// Per BD-007 / App. H.1, load failures are typed loader errors and never mint a new
/// `FQUARRY-REF-*` code. Callers that project a load failure onto the wire select an
/// existing App. I.3 code appropriate to their boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RegistryLoadErrorKind {
    InputTooLarge { byte_len: usize, max_bytes: usize },
    InvalidUtf8,
    InvalidRegistryId,
    DuplicateKey,
    DuplicateTable,
    InvalidTomlSyntax,
    MissingSchemaVersion,
    InvalidSchemaVersionType,
    UnsupportedSchemaVersion { expected: String, found: String },
    UnknownField,
    SchemaViolation,
    CanonicalizationFailed,
}

/// Structured error returned by `fquarry-core::registry` on any strict load failure.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryLoadError {
    pub registry_id: String,
    pub kind: RegistryLoadErrorKind,
    pub detail: String,
}

impl RegistryLoadError {
    pub fn new(
        registry_id: impl Into<String>,
        kind: RegistryLoadErrorKind,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            registry_id: registry_id.into(),
            kind,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for RegistryLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "registry `{}` load failed ({:?}): {}",
            self.registry_id, self.kind, self.detail
        )
    }
}

impl std::error::Error for RegistryLoadError {}

/// Immutable content-addressed reference to a strictly loaded registry cut
/// (§34.4, App. H.1, ADR-SURF-11).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryCutRef {
    pub registry_id: String,
    pub schema_version: String,
    pub content_digest: WireDigest,
}

impl RegistryCutRef {
    /// Validate and construct a `RegistryCutRef` from precomputed parts.
    pub fn new(
        registry_id: impl Into<String>,
        schema_version: impl Into<String>,
        content_digest: WireDigest,
    ) -> Result<Self, RegistryLoadError> {
        let registry_id = registry_id.into();
        let schema_version = schema_version.into();
        validate_identifier(&registry_id, "registry_id", &registry_id)?;
        validate_identifier(&schema_version, "schema_version", &registry_id)?;
        Ok(Self {
            registry_id,
            schema_version,
            content_digest,
        })
    }

    /// Compute the canonical `RegistryCutRef` and RFC 8785 JCS UTF-8 bytes for a
    /// typed, already-validated registry payload.
    pub fn compute_for_body<T: Serialize>(
        registry_id: &str,
        schema_version: &str,
        body: &T,
    ) -> Result<(Self, Vec<u8>), RegistryLoadError> {
        validate_identifier(registry_id, "registry_id", registry_id)?;
        validate_identifier(schema_version, "schema_version", registry_id)?;

        #[derive(Serialize)]
        struct CanonicalRegistryCut<'a, B: Serialize> {
            registry_id: &'a str,
            schema_version: &'a str,
            body: &'a B,
        }

        let envelope = CanonicalRegistryCut {
            registry_id,
            schema_version,
            body,
        };
        let canonical_jcs_bytes =
            to_jcs_bytes(&envelope, registry_decode_budget()).map_err(|err| {
                RegistryLoadError::new(
                    registry_id,
                    RegistryLoadErrorKind::CanonicalizationFailed,
                    format!("canonical JCS serialization failed: {err}"),
                )
            })?;
        let content_digest = domain_blake3_digest(REGISTRY_CUT_DOMAIN, &canonical_jcs_bytes)
            .map_err(|err| {
                RegistryLoadError::new(
                    registry_id,
                    RegistryLoadErrorKind::CanonicalizationFailed,
                    format!("registry cut digest failed: {err}"),
                )
            })?;

        let cut = Self {
            registry_id: registry_id.to_owned(),
            schema_version: schema_version.to_owned(),
            content_digest,
        };
        Ok((cut, canonical_jcs_bytes))
    }
}

/// Strictly loaded typed registry paired with its `RegistryCutRef` and canonical JCS bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedRegistry<T> {
    pub data: T,
    pub cut: RegistryCutRef,
    pub canonical_jcs_bytes: Vec<u8>,
}

impl<T> LoadedRegistry<T> {
    pub fn data(&self) -> &T {
        &self.data
    }

    pub fn cut(&self) -> &RegistryCutRef {
        &self.cut
    }

    pub fn canonical_jcs_bytes(&self) -> &[u8] {
        &self.canonical_jcs_bytes
    }

    pub fn into_parts(self) -> (T, RegistryCutRef, Vec<u8>) {
        (self.data, self.cut, self.canonical_jcs_bytes)
    }
}

/// Strictly load a versioned TOML registry from raw UTF-8 bytes.
pub fn load_registry_toml_bytes<T: VersionedRegistry>(
    raw: &[u8],
) -> Result<LoadedRegistry<T>, RegistryLoadError> {
    if raw.len() > MAX_REGISTRY_BYTES {
        return Err(RegistryLoadError::new(
            T::REGISTRY_ID,
            RegistryLoadErrorKind::InputTooLarge {
                byte_len: raw.len(),
                max_bytes: MAX_REGISTRY_BYTES,
            },
            format!(
                "registry payload is {} bytes, exceeding bound of {} bytes",
                raw.len(),
                MAX_REGISTRY_BYTES
            ),
        ));
    }
    let text = std::str::from_utf8(raw).map_err(|err| {
        RegistryLoadError::new(
            T::REGISTRY_ID,
            RegistryLoadErrorKind::InvalidUtf8,
            format!("registry bytes are not valid UTF-8: {err}"),
        )
    })?;
    load_registry_toml_str(text)
}

/// Strictly load a versioned TOML registry from a `&str`.
///
/// Loading proceeds in four strict phases:
/// 1. Input size bound (`MAX_REGISTRY_BYTES`).
/// 2. Full TOML 1.0 parse into `toml::Table`, classifying duplicate keys vs. tables
///    defined twice vs. general TOML syntax errors.
/// 3. Explicit top-level `schema_version` presence, string-type, and exact-version
///    check BEFORE typed deserialization so an unsupported v2 document reports
///    `UnsupportedSchemaVersion` rather than `UnknownField`.
/// 4. Strict typed deserialization into `T` (which enforces `#[serde(deny_unknown_fields)]`),
///    plus canonical RFC 8785 JCS + domain-separated BLAKE3-256 digest computation.
pub fn load_registry_toml_str<T: VersionedRegistry>(
    input: &str,
) -> Result<LoadedRegistry<T>, RegistryLoadError> {
    load_registry_toml_str_with(input, T::REGISTRY_ID, T::EXPECTED_SCHEMA_VERSION)
}

/// Strict loader entry point allowing an explicit `registry_id` and
/// `expected_schema_version` override (useful for negative-control and multi-version tests).
pub fn load_registry_toml_str_with<T: VersionedRegistry>(
    input: &str,
    registry_id: &str,
    expected_schema_version: &str,
) -> Result<LoadedRegistry<T>, RegistryLoadError> {
    validate_identifier(registry_id, "registry_id", registry_id)?;
    validate_identifier(expected_schema_version, "schema_version", registry_id)?;

    if input.len() > MAX_REGISTRY_BYTES {
        return Err(RegistryLoadError::new(
            registry_id,
            RegistryLoadErrorKind::InputTooLarge {
                byte_len: input.len(),
                max_bytes: MAX_REGISTRY_BYTES,
            },
            format!(
                "registry payload is {} bytes, exceeding bound of {} bytes",
                input.len(),
                MAX_REGISTRY_BYTES
            ),
        ));
    }

    // Phase 1: full TOML 1.0 parse into `toml::Table` to reject duplicate keys,
    // duplicate `[table]` definitions, and syntax errors cleanly before schema decoding.
    let table: toml::Table = toml::from_str(input)
        .map_err(|err| classify_toml_syntax_error(registry_id, input, &err))?;

    // Phase 2: explicit top-level `schema_version` verification before typed decoding.
    let found_version = match table.get("schema_version") {
        None => {
            return Err(RegistryLoadError::new(
                registry_id,
                RegistryLoadErrorKind::MissingSchemaVersion,
                "missing required top-level `schema_version` key",
            ));
        }
        Some(val) => match val.as_str() {
            Some(s) => s,
            None => {
                return Err(RegistryLoadError::new(
                    registry_id,
                    RegistryLoadErrorKind::InvalidSchemaVersionType,
                    format!(
                        "`schema_version` must be a string, got TOML type `{}`",
                        val.type_str()
                    ),
                ));
            }
        },
    };
    if found_version != expected_schema_version {
        return Err(RegistryLoadError::new(
            registry_id,
            RegistryLoadErrorKind::UnsupportedSchemaVersion {
                expected: expected_schema_version.to_owned(),
                found: found_version.to_owned(),
            },
            format!(
                "unsupported schema_version `{found_version}`; expected `{expected_schema_version}`"
            ),
        ));
    }

    // Phase 3: strict typed deserialization into `T` (`#[serde(deny_unknown_fields)]`).
    let data: T =
        toml::from_str(input).map_err(|err| classify_typed_decode_error(registry_id, &err))?;

    if data.schema_version() != expected_schema_version {
        return Err(RegistryLoadError::new(
            registry_id,
            RegistryLoadErrorKind::UnsupportedSchemaVersion {
                expected: expected_schema_version.to_owned(),
                found: data.schema_version().to_owned(),
            },
            format!(
                "decoded schema_version `{}` disagrees with expected `{expected_schema_version}`",
                data.schema_version()
            ),
        ));
    }

    // Phase 4: canonical RFC 8785 JCS bytes and domain-separated `RegistryCutRef`.
    let (cut, canonical_jcs_bytes) =
        RegistryCutRef::compute_for_body(registry_id, data.schema_version(), &data)?;

    Ok(LoadedRegistry {
        data,
        cut,
        canonical_jcs_bytes,
    })
}

/// Ordered FrankenAggregates release milestones (ADR-SCOPE-02, INV-SURF-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ScopeMilestone {
    M0,
    M1,
    M2,
    M3,
    M4,
}

impl ScopeMilestone {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M0 => "M0",
            Self::M1 => "M1",
            Self::M2 => "M2",
            Self::M3 => "M3",
            Self::M4 => "M4",
        }
    }
}

impl fmt::Display for ScopeMilestone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ScopeMilestone {
    type Err = RegistryLoadError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "M0" => Ok(Self::M0),
            "M1" => Ok(Self::M1),
            "M2" => Ok(Self::M2),
            "M3" => Ok(Self::M3),
            "M4" => Ok(Self::M4),
            other => Err(RegistryLoadError::new(
                "scope",
                RegistryLoadErrorKind::SchemaViolation,
                format!("unknown milestone `{other}`; expected M0, M1, M2, M3, or M4"),
            )),
        }
    }
}

/// Active milestone and bound verb set parsed from `registries/scope.toml`
/// (or constructed explicitly for milestone-gating fixtures; ADR-SCOPE-02, INV-SURF-11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveScope {
    milestone: ScopeMilestone,
    edition: String,
    bound_verbs: BTreeSet<String>,
    cut_digest: WireDigest,
}

impl ActiveScope {
    /// Construct an `ActiveScope` explicitly (e.g., an M1 fixture binding `gym.policy.check`).
    pub fn new(
        milestone: ScopeMilestone,
        edition: impl Into<String>,
        bound_verbs: impl IntoIterator<Item = impl Into<String>>,
    ) -> Result<Self, RegistryLoadError> {
        let edition = edition.into();
        validate_identifier(&edition, "edition", "scope")?;
        let mut verbs = BTreeSet::new();
        for verb in bound_verbs {
            let v = verb.into();
            validate_identifier(&v, "verb", "scope")?;
            if !verbs.insert(v.clone()) {
                return Err(RegistryLoadError::new(
                    "scope",
                    RegistryLoadErrorKind::SchemaViolation,
                    format!("duplicate verb `{v}` in ActiveScope"),
                ));
            }
        }
        let cut_digest = compute_scope_cut_digest(milestone, &edition, &verbs)?;
        Ok(Self {
            milestone,
            edition,
            bound_verbs: verbs,
            cut_digest,
        })
    }

    /// Strictly parse `registries/scope.toml` (BD-001.01/BD-002 schema) into an `ActiveScope`.
    ///
    /// Rejects duplicate keys, duplicate tables, unknown fields, duplicate verb IDs, and
    /// invalid milestone tags.
    pub fn from_scope_toml_str(input: &str) -> Result<Self, RegistryLoadError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ScopeTomlPackage {
            name: String,
            closure: String,
            unlock_milestone: ScopeMilestone,
            counted: bool,
            owner: String,
            consumer: String,
            required_evidence: String,
        }

        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct ScopeTomlFile {
            milestone: ScopeMilestone,
            edition: String,
            approved_change: String,
            #[serde(default)]
            required_exit_stages: Vec<String>,
            #[serde(default)]
            verbs: Vec<String>,
            #[serde(default)]
            packages: Vec<ScopeTomlPackage>,
        }

        if input.len() > MAX_REGISTRY_BYTES {
            return Err(RegistryLoadError::new(
                "scope",
                RegistryLoadErrorKind::InputTooLarge {
                    byte_len: input.len(),
                    max_bytes: MAX_REGISTRY_BYTES,
                },
                format!(
                    "scope.toml payload is {} bytes, exceeding bound of {} bytes",
                    input.len(),
                    MAX_REGISTRY_BYTES
                ),
            ));
        }

        let _table: toml::Table = toml::from_str(input)
            .map_err(|err| classify_toml_syntax_error("scope", input, &err))?;
        let parsed: ScopeTomlFile =
            toml::from_str(input).map_err(|err| classify_typed_decode_error("scope", &err))?;

        validate_identifier(&parsed.approved_change, "approved_change", "scope")?;
        for stage in &parsed.required_exit_stages {
            validate_identifier(stage, "required_exit_stages", "scope")?;
        }
        let mut seen_packages = BTreeSet::new();
        for pkg in &parsed.packages {
            validate_identifier(&pkg.name, "packages.name", "scope")?;
            validate_identifier(&pkg.closure, "packages.closure", "scope")?;
            let _ = (pkg.unlock_milestone, pkg.counted);
            if pkg.owner.trim().is_empty()
                || pkg.consumer.trim().is_empty()
                || pkg.required_evidence.trim().is_empty()
            {
                return Err(RegistryLoadError::new(
                    "scope",
                    RegistryLoadErrorKind::SchemaViolation,
                    format!(
                        "package `{}` in scope.toml has empty owner, consumer, or required_evidence",
                        pkg.name
                    ),
                ));
            }
            if !seen_packages.insert(pkg.name.as_str()) {
                return Err(RegistryLoadError::new(
                    "scope",
                    RegistryLoadErrorKind::SchemaViolation,
                    format!("duplicate package `{}` in scope.toml", pkg.name),
                ));
            }
        }

        Self::new(parsed.milestone, parsed.edition, parsed.verbs)
    }

    pub const fn milestone(&self) -> ScopeMilestone {
        self.milestone
    }

    pub fn edition(&self) -> &str {
        &self.edition
    }

    pub fn bound_verbs(&self) -> &BTreeSet<String> {
        &self.bound_verbs
    }

    pub fn is_verb_bound(&self, verb_id: &str) -> bool {
        self.bound_verbs.contains(verb_id)
    }

    /// True iff `verb_id` is bound in this scope AND the active milestone is at least
    /// `min_milestone` (INV-SURF-11).
    pub fn is_route_available(&self, verb_id: &str, min_milestone: ScopeMilestone) -> bool {
        self.milestone >= min_milestone && self.bound_verbs.contains(verb_id)
    }

    pub fn cut_digest(&self) -> &WireDigest {
        &self.cut_digest
    }
}

fn compute_scope_cut_digest(
    milestone: ScopeMilestone,
    edition: &str,
    verbs: &BTreeSet<String>,
) -> Result<WireDigest, RegistryLoadError> {
    #[derive(Serialize)]
    struct CanonicalScopeCut<'a> {
        milestone: ScopeMilestone,
        edition: &'a str,
        verbs: Vec<&'a str>,
    }
    let payload = CanonicalScopeCut {
        milestone,
        edition,
        verbs: verbs.iter().map(String::as_str).collect(),
    };
    let jcs = to_jcs_bytes(&payload, registry_decode_budget()).map_err(|err| {
        RegistryLoadError::new(
            "scope",
            RegistryLoadErrorKind::CanonicalizationFailed,
            format!("canonical scope serialization failed: {err}"),
        )
    })?;
    domain_blake3_digest(SCOPE_CUT_DOMAIN, &jcs).map_err(|err| {
        RegistryLoadError::new(
            "scope",
            RegistryLoadErrorKind::CanonicalizationFailed,
            format!("scope cut digest failed: {err}"),
        )
    })
}

fn validate_identifier(
    value: &str,
    field_name: &str,
    registry_id: &str,
) -> Result<(), RegistryLoadError> {
    if value.is_empty() || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(RegistryLoadError::new(
            registry_id,
            RegistryLoadErrorKind::InvalidRegistryId,
            format!("`{field_name}` must be non-empty without whitespace or control characters"),
        ));
    }
    Ok(())
}

pub(crate) fn domain_blake3_digest(domain_tag: &str, payload: &[u8]) -> Result<WireDigest, String> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&(domain_tag.len() as u64).to_be_bytes());
    hasher.update(domain_tag.as_bytes());
    hasher.update(payload);
    let hex = hasher.finalize().to_hex();
    WireDigest::parse_hex(hex.as_str()).map_err(|e| e.to_string())
}

fn classify_toml_syntax_error(
    registry_id: &str,
    input: &str,
    err: &toml::de::Error,
) -> RegistryLoadError {
    let msg = err.message();
    let lower = msg.to_ascii_lowercase();
    let is_duplicate = lower.contains("duplicate key")
        || lower.contains("redefinition")
        || lower.contains("already defined");

    let kind = if is_duplicate {
        if is_table_header_span(input, err.span()) || lower.contains("redefinition of table") {
            RegistryLoadErrorKind::DuplicateTable
        } else {
            RegistryLoadErrorKind::DuplicateKey
        }
    } else if lower.contains("table") && lower.contains("conflict") {
        RegistryLoadErrorKind::DuplicateTable
    } else {
        RegistryLoadErrorKind::InvalidTomlSyntax
    };

    RegistryLoadError::new(registry_id, kind, err.to_string())
}

fn is_table_header_span(input: &str, span: Option<std::ops::Range<usize>>) -> bool {
    let Some(range) = span else {
        return false;
    };
    let offset = range.start.min(input.len());
    let prefix = &input[..offset];
    let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
    let line_end = input[offset..]
        .find('\n')
        .map_or(input.len(), |rel| offset + rel);
    let trimmed = input[line_start..line_end].trim_start();
    trimmed.starts_with('[') && !trimmed.starts_with("[[")
}

fn classify_typed_decode_error(registry_id: &str, err: &toml::de::Error) -> RegistryLoadError {
    let lower = err.message().to_ascii_lowercase();
    let kind = if lower.contains("unknown field") {
        RegistryLoadErrorKind::UnknownField
    } else {
        RegistryLoadErrorKind::SchemaViolation
    };
    RegistryLoadError::new(registry_id, kind, err.to_string())
}

/// Strictly typed row of `registries/refusals.toml` (`fquarry.refusals.v1`, App. H.1 / I.3, BD-007).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalRegistryRow {
    pub code: String,
    pub statement: String,
    pub defined_in: String,
    pub kind: RefusalKind,
    pub exit: u8,
    pub retry: RetryClass,
    pub remedy: String,
    pub remedy_route: String,
    pub remedy_scope: ScopeKind,
    pub remedy_min_milestone: ScopeMilestone,
    pub remedy_args: Vec<String>,
    pub docs: String,
}

/// Strictly typed top-level document for `registries/refusals.toml` (`fquarry.refusals.v1`, BD-007).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusalRegistryFile {
    pub schema_version: String,
    pub edition: String,
    pub refusals: Vec<RefusalRegistryRow>,
}

impl VersionedRegistry for RefusalRegistryFile {
    const REGISTRY_ID: &'static str = REFUSAL_REGISTRY_ID;
    const EXPECTED_SCHEMA_VERSION: &'static str = REFUSAL_REGISTRY_SCHEMA_VERSION;

    fn schema_version(&self) -> &str {
        &self.schema_version
    }
}

/// Strictly load `registries/refusals.toml` from a `&str` through `fquarry-core::registry`.
pub fn load_refusals_registry_str(
    input: &str,
) -> Result<LoadedRegistry<RefusalRegistryFile>, RegistryLoadError> {
    load_registry_toml_str::<RefusalRegistryFile>(input)
}

/// Strictly load `registries/refusals.toml` from raw UTF-8 bytes through `fquarry-core::registry`.
pub fn load_refusals_registry_bytes(
    raw: &[u8],
) -> Result<LoadedRegistry<RefusalRegistryFile>, RegistryLoadError> {
    load_registry_toml_bytes::<RefusalRegistryFile>(raw)
}
