//! Refusal registry validation (`xtask registry-check`) and deterministic code
//! generation (`xtask gen-refusals`) for `registries/refusals.toml`
//! (WP-02 / BD-007, plan §§12, 34.4, App. H.1, App. I).
//!
//! Boundary & guarantees:
//! - Loads `registries/refusals.toml` directly through
//!   `fquarry_core::registry::load_refusals_registry_str` so generated
//!   `REFUSAL_REGISTRY_CANONICAL_DIGEST` matches `RegistryCutRef.content_digest`
//!   byte-for-byte.
//! - Enforces all five BD-007 negative controls:
//!   1. `NC1_exit_1`: exit code `1` (or any exit outside `2..=9`) is refused;
//!   2. `NC2_duplicate_code`: duplicate `FQUARRY-REF-nnn` code is refused;
//!   3. `NC3_code_outside_block`: code outside its App. I.2 numeric block (or
//!      mismatched `RefusalKind`) is refused;
//!   4. `NC4_exit9_non_read_remedy`: exit-9 row whose remedy is not the owning
//!      route's authorized read-side status query on the original identity is
//!      refused (§12.5, INV-SURF-3);
//!   5. `NC5_free_text_in_remedy_argv`: remedy template interpolating free text
//!      or shell metacharacters into command argv is refused (§34.4).
//! - Deterministic generation: pure function of the strictly loaded registry
//!   cut (zero wall-clock time, ambient env vars, `cwd`, or randomized hash
//!   seeds). Two regenerations produce byte-identical Rust source and digests.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::refusal::{
    ActiveScope, REFUSAL_REGISTRY_CANONICAL_DIGEST, RefusalCode, RefusalProjectionInput,
    RemedyArgSpec, RemedyArgType, ScopedEvidenceRef, ScopedHint, StructuredReason, TypedRemedyArg,
    VisibilityLevel, VisibilityScope, build_refusal_envelope, decode_and_verify_refusal_envelope,
    project_refusal,
};
use fquarry_core::registry::{
    LoadedRegistry, REFUSAL_REGISTRY_ID, REFUSAL_REGISTRY_SCHEMA_VERSION, RefusalRegistryFile,
    RefusalRegistryRow, ScopeMilestone, load_refusals_registry_str,
};
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::envelope::{
    EvidenceCutView, ExitCode, LicenceTierWire, RefusalKind, RetryClass, ScopeKind, Status,
};
use fquarry_wire::exact::{BoundedCounter, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{FQUARRY_REF_491, WireDigest, WorldRef};
use serde::Serialize;

use crate::canonical::{Digest, to_canonical_json_string};
use crate::scope::{
    EXIT_OK, EXIT_USAGE, EXIT_VERIFY_FAILURE, NEXT_ACTION_CLI_USAGE, NEXT_ACTION_SCOPE_DIVERGENCE,
    REFUSAL_CLI_USAGE, REFUSAL_SCOPE_DIVERGENCE,
};

/// Default repository-relative path for the refusal registry TOML.
pub const DEFAULT_REFUSALS_REGISTRY_REL: &str = "registries/refusals.toml";

/// Default repository-relative path for the generated Rust refusal module.
pub const DEFAULT_GENERATED_REFUSALS_REL: &str = "crates/fquarry-core/src/refusal/generated.rs";

/// Exact read-side status remedies mandated for registered exit-9 codes (§12.5, INV-SURF-3).
pub const EXIT_9_MANDATED_REMEDIES: &[(u16, &str, &str)] = &[
    (
        310,
        "action.status",
        "fquarry action status --occurrence ID",
    ),
    (
        508,
        "acct.reconcile",
        "fquarry acct reconcile --slot ID --json",
    ),
    (
        606,
        "gym.confirm.status",
        "fquarry gym confirm status --request ID",
    ),
];

/// Allowed typed argument types for `remedy_args` (`PLACEHOLDER|KEY|ARG_TYPE`).
/// Free-text types are intentionally absent (§34.4).
const ALLOWED_REMEDY_ARG_TYPES: &[(&str, &str)] = &[
    ("identifier", "Identifier"),
    ("digest", "Digest"),
    ("path", "Path"),
    ("timestamp", "Timestamp"),
    ("date", "Date"),
    ("window", "Window"),
    ("period", "Period"),
    ("token", "Token"),
    ("exact_number", "ExactNumber"),
    ("verb_name", "VerbName"),
    ("lot_qty_list", "LotQtyList"),
];

/// Forbidden placeholder / key names indicating untrusted free-text interpolation (§34.4).
const FORBIDDEN_FREE_TEXT_NAMES: &[&str] = &[
    "arbitrary",
    "body",
    "comment",
    "desc",
    "description",
    "detail",
    "details",
    "err",
    "error",
    "free",
    "free_text",
    "freetext",
    "message",
    "msg",
    "note",
    "notes",
    "prompt",
    "raw",
    "raw_text",
    "reason",
    "string",
    "text",
    "untrusted",
    "user_input",
    "why",
];

/// Literal uppercase tokens that are fixed CLI constants rather than placeholders.
const LITERAL_UPPERCASE_REMEDY_TOKENS: &[&str] = &["DFW", "OPEN-LIC-1"];

/// Mutating route segments prohibited in exit-9 recovery remedies (§12.5, INV-SURF-3).
const FORBIDDEN_EXIT_9_ROUTE_SEGMENTS: &[&str] = &[
    "apply", "commit", "create", "delete", "execute", "intake", "mutate", "post", "prepare",
    "retry", "run", "send", "set", "submit", "write",
];

/// Typed violation kinds reported by `xtask registry-check` and `xtask gen-refusals`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalViolationKind {
    RegistryLoadFailed,
    EmptyRegistry,
    InvalidHeader,
    InvalidCodeFormat,
    DuplicateCode,
    ForbiddenExitCode,
    CodeOutsideBlock,
    InvalidExit9Remedy,
    FreeTextRemedyInterpolation,
    InvalidRemedyTemplate,
    InvalidDocsPointer,
    InvalidRowField,
    /// A mirror roster and `registries/dialects.toml` disagree (BD-019.07).
    RosterDisagreement,
}

/// Structured violation produced during refusal registry validation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RefusalRegistryViolation {
    pub kind: RefusalViolationKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    pub detail: String,
}

impl RefusalRegistryViolation {
    fn new(kind: RefusalViolationKind, code: Option<&str>, detail: impl Into<String>) -> Self {
        Self {
            kind,
            code: code.map(str::to_owned),
            detail: detail.into(),
        }
    }
}

/// Parsed typed argument specification from a row's `remedy_args` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedRemedyArg {
    pub placeholder: String,
    pub key: String,
    pub arg_type_snake: String,
    pub arg_type_variant: &'static str,
}

/// Validated refusal row enriched with parsed numeric code, `ExitCode`, `Status`, and args.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedRefusalRow {
    pub numeric: u16,
    pub row: RefusalRegistryRow,
    pub exit: ExitCode,
    pub status: Status,
    pub parsed_args: Vec<ParsedRemedyArg>,
}

/// Strictly loaded and semantically validated refusal registry cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedRefusalsRegistry {
    pub loaded: LoadedRegistry<RefusalRegistryFile>,
    pub raw_digest: Digest,
    /// Rows sorted deterministically by ascending numeric code (`101..877`).
    pub sorted_rows: Vec<ValidatedRefusalRow>,
    pub exit_histogram: BTreeMap<u8, usize>,
}

/// Named BD-007 `registry-check` negative controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalNegativeControlId {
    Nc1Exit1,
    Nc2DuplicateCode,
    Nc3CodeOutsideBlock,
    Nc4Exit9NonReadRemedy,
    Nc5FreeTextInRemedyArgv,
}

impl RefusalNegativeControlId {
    pub const ALL: [Self; 5] = [
        Self::Nc1Exit1,
        Self::Nc2DuplicateCode,
        Self::Nc3CodeOutsideBlock,
        Self::Nc4Exit9NonReadRemedy,
        Self::Nc5FreeTextInRemedyArgv,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nc1Exit1 => "NC1_exit_1",
            Self::Nc2DuplicateCode => "NC2_duplicate_code",
            Self::Nc3CodeOutsideBlock => "NC3_code_outside_block",
            Self::Nc4Exit9NonReadRemedy => "NC4_exit9_non_read_remedy",
            Self::Nc5FreeTextInRemedyArgv => "NC5_free_text_in_remedy_argv",
        }
    }

    pub const fn expected_violation(self) -> RefusalViolationKind {
        match self {
            Self::Nc1Exit1 => RefusalViolationKind::ForbiddenExitCode,
            Self::Nc2DuplicateCode => RefusalViolationKind::DuplicateCode,
            Self::Nc3CodeOutsideBlock => RefusalViolationKind::CodeOutsideBlock,
            Self::Nc4Exit9NonReadRemedy => RefusalViolationKind::InvalidExit9Remedy,
            Self::Nc5FreeTextInRemedyArgv => RefusalViolationKind::FreeTextRemedyInterpolation,
        }
    }

    pub fn parse_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "nc1" | "nc1_exit_1" | "exit_1" | "exit-1" => Some(Self::Nc1Exit1),
            "nc2" | "nc2_duplicate_code" | "duplicate_code" | "duplicate-code" => {
                Some(Self::Nc2DuplicateCode)
            }
            "nc3" | "nc3_code_outside_block" | "code_outside_block" | "code-outside-block" => {
                Some(Self::Nc3CodeOutsideBlock)
            }
            "nc4"
            | "nc4_exit9_non_read_remedy"
            | "exit9_non_read_remedy"
            | "exit9-non-read-remedy" => Some(Self::Nc4Exit9NonReadRemedy),
            "nc5"
            | "nc5_free_text_in_remedy_argv"
            | "free_text_in_remedy_argv"
            | "free-text-in-remedy-argv" => Some(Self::Nc5FreeTextInRemedyArgv),
            _ => None,
        }
    }
}

/// Canonical JSON report emitted by `xtask gen-refusals`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GenRefusalsReport {
    pub schema_version: String,
    pub edition: String,
    pub verdict: String,
    pub status: String,
    pub exit_code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal_code: Option<String>,
    pub registry_path: String,
    pub output_path: String,
    pub code_count: usize,
    pub exit_histogram: BTreeMap<u8, usize>,
    pub registry_raw_digest: String,
    pub registry_canonical_digest: String,
    pub generated_source_digest: String,
    pub violations: Vec<RefusalRegistryViolation>,
}

/// Canonical JSON report emitted by `xtask registry-check`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RegistryCheckReport {
    pub registry_id: String,
    pub schema_version: String,
    pub edition: String,
    pub verdict: String,
    pub exit_code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal_code: Option<String>,
    pub registry_path: String,
    pub code_count: usize,
    pub exit_histogram: BTreeMap<u8, usize>,
    pub registry_raw_digest: String,
    pub registry_canonical_digest: String,
    /// What the mirror rosters hold (BD-019.07). Absent when a check failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roster_agreement: Option<crate::roster_agreement::RosterAgreementReport>,
    pub violations: Vec<RefusalRegistryViolation>,
}

/// Single negative-control evaluation record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NegativeControlOutcome {
    pub control_id: String,
    pub expected_violation: RefusalViolationKind,
    pub rejected_as_expected: bool,
    pub exit_code: i32,
    pub refusal_code: String,
    pub violations: Vec<RefusalRegistryViolation>,
}

/// Suite report emitted by `xtask registry-check --run-controls`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NegativeControlSuiteReport {
    pub registry_id: String,
    pub verdict: String,
    pub exit_code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal_code: Option<String>,
    pub live_registry_valid: bool,
    pub registry_canonical_digest: String,
    pub all_controls_detected: bool,
    pub controls: Vec<NegativeControlOutcome>,
}

/// Report emitted by `xtask registry-check --verify-fixture <FQUARRY-REF-nnn>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CodeFixtureVerifyReport {
    pub code_under_test: String,
    pub expected_exit: u8,
    pub observed_exit: u8,
    pub status: Status,
    pub kind: RefusalKind,
    pub retry: RetryClass,
    pub docs: String,
    pub remedy_fell_back_to_docs: bool,
    pub envelope_jcs_digest: String,
    pub registry_canonical_digest: String,
    pub verdict: String,
    pub exit_code: i32,
}

/// Report emitted by `xtask registry-check --verify-wire-exit-mismatch`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WireExitMismatchReport {
    pub control_id: String,
    pub code_under_test: String,
    pub expected_exit: i32,
    pub observed_exit: i32,
    pub refusal_code: String,
    pub rejected_as_expected: bool,
    pub detail: String,
    pub registry_canonical_digest: String,
    pub exit_code: i32,
}

#[derive(Serialize)]
struct CliErrorEnvelope<'a> {
    refusal_code: &'a str,
    exit_code: i32,
    why: String,
    next_action: &'a str,
}

/// Canonical App. I.2 block-to-`RefusalKind` mapping (BD-007 DESIGN).
pub const fn expected_kind_for_number(num: u16) -> Option<RefusalKind> {
    match num {
        100..=199 => Some(RefusalKind::DomainLaw),
        200..=249 => Some(RefusalKind::Evidence),
        250..=299 => Some(RefusalKind::DataLane),
        300..=399 => Some(RefusalKind::Authority),
        400..=489 => Some(RefusalKind::ClaimLimit),
        492 => Some(RefusalKind::Usage),
        490..=499 => Some(RefusalKind::WireValidation),
        500..=599 => Some(RefusalKind::Integration),
        600..=699 => Some(RefusalKind::Gym),
        700..=799 => Some(RefusalKind::CompetitionWall),
        800..=899 => Some(RefusalKind::PlantAndQuality),
        _ => None,
    }
}

/// Canonical G-ENV-1 refusal `ExitCode` -> `Status` mapping (§12.4).
pub const fn status_for_refusal_exit(exit: ExitCode) -> Option<Status> {
    match exit {
        ExitCode::Ok => None,
        ExitCode::Usage => Some(Status::UsageRefused),
        ExitCode::DomainRefusal => Some(Status::DomainRefused),
        ExitCode::Degraded => Some(Status::Degraded),
        ExitCode::FoundationIo => Some(Status::FoundationIoFailed),
        ExitCode::ConflictOrStale => Some(Status::ConflictOrStale),
        ExitCode::SafetyOrAuthDenied => Some(Status::AuthorizationDenied),
        ExitCode::VerificationFailure => Some(Status::VerificationFailed),
        ExitCode::DurableOutcomeUnknown => Some(Status::OutcomeUnknown),
    }
}

/// Parse a refusal code string `FQUARRY-REF-nnn` into its numeric value (`0..=999`).
pub fn parse_refusal_code_number(code: &str) -> Option<u16> {
    let suffix = code.strip_prefix("FQUARRY-REF-")?;
    if suffix.len() != 3 || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    suffix.parse::<u16>().ok()
}

/// Strictly load `registries/refusals.toml` via `fquarry_core::registry::load_refusals_registry_str`
/// and validate every BD-007 / App. H.1 / App. I / §12.5 / §34.4 invariant.
pub fn parse_and_validate_refusals_registry(
    raw: &str,
) -> Result<ValidatedRefusalsRegistry, Vec<RefusalRegistryViolation>> {
    let raw_digest = Digest::of_bytes(raw.as_bytes());
    let loaded = load_refusals_registry_str(raw).map_err(|err| {
        vec![RefusalRegistryViolation::new(
            RefusalViolationKind::RegistryLoadFailed,
            None,
            err.to_string(),
        )]
    })?;

    let mut violations = Vec::new();
    let file = &loaded.data;

    if file.edition.is_empty()
        || file
            .edition
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidHeader,
            None,
            "`edition` must be non-empty without whitespace or control characters",
        ));
    }

    if file.refusals.is_empty() {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::EmptyRegistry,
            None,
            "`refusals` table array must contain at least one row",
        ));
    }

    let mut seen_codes: BTreeSet<String> = BTreeSet::new();
    let mut seen_nums: BTreeSet<u16> = BTreeSet::new();
    let mut validated_rows: Vec<ValidatedRefusalRow> = Vec::with_capacity(file.refusals.len());
    let mut exit_histogram: BTreeMap<u8, usize> = BTreeMap::new();

    for row in &file.refusals {
        let code_str = row.code.as_str();

        // 1. Code syntax + duplicate code check (NC2).
        if !seen_codes.insert(row.code.clone()) {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::DuplicateCode,
                Some(code_str),
                format!("duplicate refusal code `{code_str}`"),
            ));
        }

        let numeric_opt = parse_refusal_code_number(code_str);
        let numeric = match numeric_opt {
            Some(n) => {
                if !seen_nums.insert(n) {
                    violations.push(RefusalRegistryViolation::new(
                        RefusalViolationKind::DuplicateCode,
                        Some(code_str),
                        format!("duplicate numeric refusal code {n}"),
                    ));
                }
                n
            }
            None => {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::InvalidCodeFormat,
                    Some(code_str),
                    format!(
                        "refusal code `{code_str}` must match `FQUARRY-REF-nnn` (3 ASCII digits)"
                    ),
                ));
                0
            }
        };

        // 2. Exit code check: 2..=9 only, never 0 or 1 (NC1).
        let exit_opt = match row.exit {
            2..=9 => ExitCode::from_u8(row.exit).ok(),
            1 => {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::ForbiddenExitCode,
                    Some(code_str),
                    format!("refusal `{code_str}` uses forbidden exit code 1 (plan §12.4)"),
                ));
                None
            }
            other => {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::ForbiddenExitCode,
                    Some(code_str),
                    format!("refusal `{code_str}` uses invalid exit code {other}; valid refusal exits are 2..=9"),
                ));
                None
            }
        };

        // 3. App. I.2 block-to-kind consistency check (NC3).
        if numeric_opt.is_some() {
            match expected_kind_for_number(numeric) {
                Some(expected_kind) => {
                    if row.kind != expected_kind {
                        violations.push(RefusalRegistryViolation::new(
                            RefusalViolationKind::CodeOutsideBlock,
                            Some(code_str),
                            format!(
                                "refusal `{code_str}` (numeric {numeric}) has kind `{:?}`, but App. I.2 block requires `{:?}`",
                                row.kind, expected_kind
                            ),
                        ));
                    }
                }
                None => {
                    violations.push(RefusalRegistryViolation::new(
                        RefusalViolationKind::CodeOutsideBlock,
                        Some(code_str),
                        format!(
                            "refusal `{code_str}` (numeric {numeric}) falls outside all App. I.2 numeric blocks (100..=899)"
                        ),
                    ));
                }
            }
        }

        // 4. Statement, defined_in, and docs invariants.
        if row.statement.trim().is_empty() || row.statement.chars().any(|c| c.is_control()) {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidRowField,
                Some(code_str),
                format!("refusal `{code_str}` has empty or control-character statement"),
            ));
        }

        if !row.defined_in.starts_with('§')
            || row.defined_in.len() <= '§'.len_utf8()
            || row
                .defined_in
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
        {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidRowField,
                Some(code_str),
                format!(
                    "refusal `{code_str}` defined_in `{}` must name a plan section starting with `§`",
                    row.defined_in
                ),
            ));
        }

        let expected_docs = format!("fquarry robot-docs refusal {code_str}");
        if row.docs != expected_docs {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidDocsPointer,
                Some(code_str),
                format!(
                    "refusal `{code_str}` docs `{}` must equal `{expected_docs}`",
                    row.docs
                ),
            ));
        }

        // 5. Remedy template syntax, typed argument holes, and free-text prohibition (NC5).
        let parsed_args = validate_remedy_and_args(row, &mut violations);

        // 6. Exit-9 read-side status invariant (NC4; §12.5, INV-SURF-3).
        if row.exit == 9 {
            validate_exit_9_row(numeric, row, &mut violations);
        }

        if let Some(exit) = exit_opt
            && let Some(status) = status_for_refusal_exit(exit)
            && numeric_opt.is_some()
        {
            *exit_histogram.entry(row.exit).or_insert(0) += 1;
            validated_rows.push(ValidatedRefusalRow {
                numeric,
                row: row.clone(),
                exit,
                status,
                parsed_args,
            });
        }
    }

    if !violations.is_empty() {
        return Err(violations);
    }

    validated_rows.sort_by_key(|r| r.numeric);

    Ok(ValidatedRefusalsRegistry {
        loaded,
        raw_digest,
        sorted_rows: validated_rows,
        exit_histogram,
    })
}

fn validate_remedy_and_args(
    row: &RefusalRegistryRow,
    violations: &mut Vec<RefusalRegistryViolation>,
) -> Vec<ParsedRemedyArg> {
    let code_str = row.code.as_str();
    let remedy = row.remedy.as_str();
    let mut parsed_args = Vec::with_capacity(row.remedy_args.len());

    // Reject empty, control characters, or shell/template injection markers.
    if remedy.trim().is_empty() {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidRemedyTemplate,
            Some(code_str),
            format!("refusal `{code_str}` has an empty remedy template"),
        ));
        return parsed_args;
    }

    if remedy.chars().any(|c| c.is_control()) {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::FreeTextRemedyInterpolation,
            Some(code_str),
            format!("refusal `{code_str}` remedy contains forbidden control characters"),
        ));
    }

    for forbidden_seq in [";", "|", "&", "`", "$(", "\\", "\"", "'", "${", "{", "}"] {
        if remedy.contains(forbidden_seq) {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::FreeTextRemedyInterpolation,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy `{remedy}` contains forbidden interpolation or shell token `{forbidden_seq}` (§34.4)"
                ),
            ));
        }
    }

    // Validate `remedy_route` syntax.
    let route_ok = !row.remedy_route.is_empty()
        && row.remedy_route.split('.').all(|seg| {
            !seg.is_empty()
                && seg
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        });
    if !route_ok {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidRemedyTemplate,
            Some(code_str),
            format!(
                "refusal `{code_str}` has invalid remedy_route `{}`",
                row.remedy_route
            ),
        ));
    }

    let tokens: Vec<&str> = remedy.split_whitespace().collect();
    if tokens.len() < 2 || tokens[0] != "fquarry" {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidRemedyTemplate,
            Some(code_str),
            format!("refusal `{code_str}` remedy `{remedy}` must start with `fquarry <route>`"),
        ));
        return parsed_args;
    }

    if route_ok {
        let route_tokens: Vec<&str> = row.remedy_route.split('.').collect();
        let prefix_matches = tokens.len() > route_tokens.len()
            && route_tokens
                .iter()
                .enumerate()
                .all(|(idx, seg)| tokens[1 + idx] == *seg);
        if !prefix_matches {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidRemedyTemplate,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy `{remedy}` does not start with declared remedy_route `fquarry {}`",
                    route_tokens.join(" ")
                ),
            ));
        }
    }

    // Validate every declared `remedy_args` entry ("PLACEHOLDER|KEY|ARG_TYPE") and match left-to-right.
    let mut search_from = 1usize;
    let mut matched_token_indices: BTreeSet<usize> = BTreeSet::new();

    for entry in &row.remedy_args {
        let parts: Vec<&str> = entry.split('|').collect();
        if parts.len() != 3 {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidRemedyTemplate,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy_args entry `{entry}` must have format `PLACEHOLDER|KEY|ARG_TYPE`"
                ),
            ));
            continue;
        }
        let (placeholder, key, arg_type) = (parts[0], parts[1], parts[2]);

        // Reject forbidden free-text names in arg_type, key, or placeholder (§34.4).
        let arg_variant_opt = ALLOWED_REMEDY_ARG_TYPES
            .iter()
            .find(|(snake, _)| *snake == arg_type)
            .map(|(_, variant)| *variant);

        if is_forbidden_free_text_identifier(arg_type)
            || is_forbidden_free_text_identifier(key)
            || is_forbidden_free_text_identifier(placeholder)
        {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::FreeTextRemedyInterpolation,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy_args entry `{entry}` attempts to interpolate free text into argv (§34.4)"
                ),
            ));
            continue;
        }

        let Some(arg_variant) = arg_variant_opt else {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::FreeTextRemedyInterpolation,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy_args entry `{entry}` uses unregistered argument type `{arg_type}` (only typed non-free-text slots are permitted)"
                ),
            ));
            continue;
        };

        let key_ok = !key.is_empty()
            && key.as_bytes()[0].is_ascii_lowercase()
            && key
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        if !key_ok {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidRemedyTemplate,
                Some(code_str),
                format!("refusal `{code_str}` remedy_args key `{key}` must be snake_case"),
            ));
            continue;
        }

        if let Some(rel_idx) = tokens[search_from..].iter().position(|t| *t == placeholder) {
            let abs_idx = search_from + rel_idx;
            matched_token_indices.insert(abs_idx);
            search_from = abs_idx + 1;
            parsed_args.push(ParsedRemedyArg {
                placeholder: placeholder.to_owned(),
                key: key.to_owned(),
                arg_type_snake: arg_type.to_owned(),
                arg_type_variant: arg_variant,
            });
        } else {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidRemedyTemplate,
                Some(code_str),
                format!(
                    "refusal `{code_str}` declared placeholder `{placeholder}` not found in left-to-right order in remedy `{remedy}`"
                ),
            ));
        }
    }

    // Scan ALL remedy tokens for undeclared placeholders, stray angle brackets, or free-text flags/values.
    for (idx, tok) in tokens.iter().enumerate().skip(1) {
        if matched_token_indices.contains(&idx) {
            continue;
        }

        // Stray `<` or `>` (redirection or undeclared `<placeholder>`).
        if tok.contains('<') || tok.contains('>') {
            let is_angle_ph = tok.starts_with('<') && tok.ends_with('>') && tok.len() > 2;
            let inner = tok.trim_start_matches('<').trim_end_matches('>');
            if is_angle_ph && is_forbidden_free_text_identifier(inner) {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::FreeTextRemedyInterpolation,
                    Some(code_str),
                    format!(
                        "refusal `{code_str}` remedy `{remedy}` interpolates free-text placeholder `{tok}` into argv (§34.4)"
                    ),
                ));
            } else {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::FreeTextRemedyInterpolation,
                    Some(code_str),
                    format!(
                        "refusal `{code_str}` remedy `{remedy}` contains undeclared placeholder or redirection token `{tok}`"
                    ),
                ));
            }
            continue;
        }

        // Inline `--flag=<val>` or `--flag={val}` or `--why` / `--message` free-text flags.
        if let Some(flag_body) = tok.strip_prefix("--") {
            let (flag_name, inline_val) = match flag_body.split_once('=') {
                Some((k, v)) => (k, Some(v)),
                None => (flag_body, None),
            };
            if is_forbidden_free_text_identifier(flag_name) {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::FreeTextRemedyInterpolation,
                    Some(code_str),
                    format!(
                        "refusal `{code_str}` remedy `{remedy}` carries free-text flag `--{flag_name}` (§34.4)"
                    ),
                ));
            }
            if let Some(val) = inline_val
                && (val.contains('<')
                    || val.contains('>')
                    || val.contains('{')
                    || val.contains('}')
                    || val.contains('$')
                    || is_forbidden_free_text_identifier(val))
            {
                violations.push(RefusalRegistryViolation::new(
                    RefusalViolationKind::FreeTextRemedyInterpolation,
                    Some(code_str),
                    format!(
                        "refusal `{code_str}` remedy `{remedy}` interpolates untrusted inline argument `{tok}` (§34.4)"
                    ),
                ));
            }
            continue;
        }

        // Reject `$VAR` style shell interpolation.
        if tok.contains('$') {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::FreeTextRemedyInterpolation,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy `{remedy}` contains shell variable interpolation `{tok}` (§34.4)"
                ),
            ));
            continue;
        }

        // Reject undeclared uppercase placeholder tokens (except known constants).
        if is_uppercase_placeholder_token(tok) {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::FreeTextRemedyInterpolation,
                Some(code_str),
                format!(
                    "refusal `{code_str}` remedy `{remedy}` contains undeclared placeholder token `{tok}`"
                ),
            ));
        }
    }

    parsed_args
}

fn is_forbidden_free_text_identifier(raw: &str) -> bool {
    let cleaned = raw
        .trim()
        .trim_matches(|c| matches!(c, '<' | '>' | '{' | '}' | '$' | '"'))
        .to_ascii_lowercase()
        .replace('-', "_");
    FORBIDDEN_FREE_TEXT_NAMES.contains(&cleaned.as_str())
}

fn is_uppercase_placeholder_token(tok: &str) -> bool {
    if LITERAL_UPPERCASE_REMEDY_TOKENS.contains(&tok) || tok.starts_with("FQUARRY-REF-") {
        return false;
    }
    !tok.is_empty()
        && tok.as_bytes()[0].is_ascii_uppercase()
        && tok.bytes().all(|b| {
            b.is_ascii_uppercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b':' | b',')
        })
}

fn validate_exit_9_row(
    numeric: u16,
    row: &RefusalRegistryRow,
    violations: &mut Vec<RefusalRegistryViolation>,
) {
    let code_str = row.code.as_str();

    if row.retry != RetryClass::ReconcileOriginalIdentity {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidExit9Remedy,
            Some(code_str),
            format!(
                "exit-9 refusal `{code_str}` must use retry class `reconcile_original_identity`, got `{:?}` (§12.5, App. I.1)",
                row.retry
            ),
        ));
    }

    if matches!(
        row.remedy_scope,
        ScopeKind::SimMandate | ScopeKind::OwnerAction
    ) {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidExit9Remedy,
            Some(code_str),
            format!(
                "exit-9 refusal `{code_str}` remedy must be read-only, not `{:?}` (§12.5, INV-SURF-3)",
                row.remedy_scope
            ),
        ));
    }

    // For the three App. I.3 exit-9 codes, enforce exact mandated read-side query on original identity.
    if let Some(&(_, expected_route, expected_remedy)) = EXIT_9_MANDATED_REMEDIES
        .iter()
        .find(|&&(num, _, _)| num == numeric)
    {
        if row.remedy != expected_remedy || row.remedy_route != expected_route {
            violations.push(RefusalRegistryViolation::new(
                RefusalViolationKind::InvalidExit9Remedy,
                Some(code_str),
                format!(
                    "exit-9 refusal `{code_str}` must carry exact read-side status remedy `{expected_remedy}` (route `{expected_route}`), got `{}` (route `{}`)",
                    row.remedy, row.remedy_route
                ),
            ));
        }
        return;
    }

    // For any other exit-9 code (e.g., future or negative-control fixture), enforce structural
    // read-side status/reconcile on original identity.
    let route_segments: Vec<&str> = row.remedy_route.split('.').collect();
    let has_status_or_reconcile = route_segments
        .iter()
        .any(|seg| matches!(*seg, "status" | "reconcile"));
    let has_mutating_segment = route_segments
        .iter()
        .any(|seg| FORBIDDEN_EXIT_9_ROUTE_SEGMENTS.contains(seg));
    let has_identity_flag = row.remedy.contains("--occurrence ")
        || row.remedy.contains("--slot ")
        || row.remedy.contains("--request ");

    if !has_status_or_reconcile || has_mutating_segment || !has_identity_flag {
        violations.push(RefusalRegistryViolation::new(
            RefusalViolationKind::InvalidExit9Remedy,
            Some(code_str),
            format!(
                "exit-9 refusal `{code_str}` remedy `{}` (route `{}`) is not an authorized read-side status/reconcile query on original identity (§12.5, INV-SURF-3)",
                row.remedy, row.remedy_route
            ),
        ));
    }
}

/// Pure deterministic Rust code generator producing `crates/fquarry-core/src/refusal/generated.rs`.
///
/// Formats output cleanly to satisfy `rustfmt --edition 2024 --check` and `clippy -D warnings`
/// with zero `#[allow(...)]` and zero `unsafe`.
pub fn generate_refusals_module_source(validated: &ValidatedRefusalsRegistry) -> String {
    let mut out = String::with_capacity(64 * 1024);
    let rows = &validated.sorted_rows;
    let count = rows.len();

    out.push_str(
        "//! GENERATED FILE — DO NOT EDIT BY HAND.\n\
         //!\n\
         //! Regenerated deterministically from `registries/refusals.toml` by\n\
         //! `cargo run -p xtask -- gen-refusals` (WP-02 / BD-007, App. H.1, App. I).\n\
         //! Drift is refused by `xtask gen-refusals --check` and `xtask check-allowlist`.\n\
         \n\
         use std::fmt;\n\
         \n\
         use fquarry_wire::envelope::{ExitCode, RefusalKind, RetryClass, ScopeKind, Status};\n\
         use serde::de::{self, Visitor};\n\
         use serde::{Deserialize, Deserializer, Serialize, Serializer};\n\
         \n\
         use crate::registry::ScopeMilestone;\n\
         \n",
    );

    let _ = writeln!(
        out,
        "/// Canonical schema version of `registries/refusals.toml` (`{}`).",
        validated.loaded.cut.schema_version
    );
    let _ = writeln!(
        out,
        "pub const REFUSAL_REGISTRY_SCHEMA_VERSION: &str = {};",
        rust_str_lit(&validated.loaded.cut.schema_version)
    );
    out.push('\n');

    out.push_str("/// Edition tag of `registries/refusals.toml`.\n");
    let _ = writeln!(
        out,
        "pub const REFUSAL_REGISTRY_EDITION: &str = {};",
        rust_str_lit(&validated.loaded.data.edition)
    );
    out.push('\n');

    out.push_str(
        "/// Canonical `RegistryCutRef.content_digest` (domain-separated BLAKE3-256 over RFC 8785 JCS)\n\
         /// matching `fquarry_core::registry::load_refusals_registry_str` byte-for-byte.\n",
    );
    let _ = writeln!(
        out,
        "pub const REFUSAL_REGISTRY_CANONICAL_DIGEST: &str =\n    {};",
        rust_str_lit(validated.loaded.cut.content_digest.as_str())
    );
    out.push('\n');

    out.push_str("/// Total number of registered `FQUARRY-REF-*` codes.\n");
    let _ = writeln!(out, "pub const REFUSAL_CODE_COUNT: usize = {count};");
    out.push('\n');

    out.push_str(
        r#"/// Minimum milestone required before a home-section remedy route is bound (INV-SURF-11).
pub type RemedyMilestone = ScopeMilestone;

/// Typed argument slot class permitted inside a refusal remedy template (§12.4, §34.4).
///
/// Untrusted free text is structurally unrepresentable by this enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemedyArgType {
    Identifier,
    Digest,
    Path,
    Timestamp,
    Date,
    Window,
    Period,
    Token,
    ExactNumber,
    VerbName,
    LotQtyList,
}

impl RemedyArgType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Identifier => "identifier",
            Self::Digest => "digest",
            Self::Path => "path",
            Self::Timestamp => "timestamp",
            Self::Date => "date",
            Self::Window => "window",
            Self::Period => "period",
            Self::Token => "token",
            Self::ExactNumber => "exact_number",
            Self::VerbName => "verb_name",
            Self::LotQtyList => "lot_qty_list",
        }
    }

    pub fn from_str_name(raw: &str) -> Option<Self> {
        match raw {
            "identifier" => Some(Self::Identifier),
            "digest" => Some(Self::Digest),
            "path" => Some(Self::Path),
            "timestamp" => Some(Self::Timestamp),
            "date" => Some(Self::Date),
            "window" => Some(Self::Window),
            "period" => Some(Self::Period),
            "token" => Some(Self::Token),
            "exact_number" => Some(Self::ExactNumber),
            "verb_name" => Some(Self::VerbName),
            "lot_qty_list" => Some(Self::LotQtyList),
            _ => None,
        }
    }
}

/// One typed placeholder slot inside a home-section refusal remedy template (§12.4, §34.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RemedyArgSpec {
    pub placeholder: &'static str,
    pub key: &'static str,
    pub arg_type: RemedyArgType,
}

/// Static specification row for one registered `FQUARRY-REF-*` code (App. H.1, App. I.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefusalSpec {
    pub code: RefusalCode,
    pub code_str: &'static str,
    pub numeric: u16,
    pub statement: &'static str,
    pub defined_in: &'static str,
    pub kind: RefusalKind,
    pub exit: ExitCode,
    pub status: Status,
    pub retry: RetryClass,
    pub remedy: &'static str,
    pub remedy_route: &'static str,
    pub remedy_scope: ScopeKind,
    pub remedy_min_milestone: RemedyMilestone,
    pub remedy_args: &'static [RemedyArgSpec],
    pub docs: &'static str,
}

/// Exhaustive typed catalogue of registered `FQUARRY-REF-*` codes (App. I.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum RefusalCode {
"#,
    );

    for item in rows {
        let _ = writeln!(out, "    Ref{} = {},", item.numeric, item.numeric);
    }
    out.push_str("}\n\n");

    // Emit `impl RefusalCode`
    out.push_str("impl RefusalCode {\n");
    out.push_str("    /// All registered refusal codes in ascending numeric order.\n");
    out.push_str("    pub const ALL: [RefusalCode; REFUSAL_CODE_COUNT] = [\n");
    for item in rows {
        let _ = writeln!(out, "        Self::Ref{},", item.numeric);
    }
    out.push_str("    ];\n\n");

    out.push_str("    /// Full static specification table ordered identically to `ALL`.\n");
    out.push_str("    pub const SPECS: [RefusalSpec; REFUSAL_CODE_COUNT] = [\n");
    for item in rows {
        let r = &item.row;
        out.push_str("        RefusalSpec {\n");
        let _ = writeln!(out, "            code: Self::Ref{},", item.numeric);
        let _ = writeln!(out, "            code_str: {},", rust_str_lit(&r.code));
        let _ = writeln!(out, "            numeric: {},", item.numeric);
        let _ = writeln!(
            out,
            "            statement: {},",
            rust_str_lit(&r.statement)
        );
        let _ = writeln!(
            out,
            "            defined_in: {},",
            rust_str_lit(&r.defined_in)
        );
        let _ = writeln!(
            out,
            "            kind: RefusalKind::{},",
            refusal_kind_variant(r.kind)
        );
        let _ = writeln!(
            out,
            "            exit: ExitCode::{},",
            exit_code_variant(item.exit)
        );
        let _ = writeln!(
            out,
            "            status: Status::{},",
            status_variant(item.status)
        );
        let _ = writeln!(
            out,
            "            retry: RetryClass::{},",
            retry_class_variant(r.retry)
        );
        let _ = writeln!(out, "            remedy: {},", rust_str_lit(&r.remedy));
        let _ = writeln!(
            out,
            "            remedy_route: {},",
            rust_str_lit(&r.remedy_route)
        );
        let _ = writeln!(
            out,
            "            remedy_scope: ScopeKind::{},",
            scope_kind_variant(r.remedy_scope)
        );
        let _ = writeln!(
            out,
            "            remedy_min_milestone: RemedyMilestone::{},",
            milestone_variant(r.remedy_min_milestone)
        );
        match item.parsed_args.as_slice() {
            [] => {
                out.push_str("            remedy_args: &[],\n");
            }
            [arg] => {
                out.push_str("            remedy_args: &[RemedyArgSpec {\n");
                let _ = writeln!(
                    out,
                    "                placeholder: {},",
                    rust_str_lit(&arg.placeholder)
                );
                let _ = writeln!(out, "                key: {},", rust_str_lit(&arg.key));
                let _ = writeln!(
                    out,
                    "                arg_type: RemedyArgType::{},",
                    arg.arg_type_variant
                );
                out.push_str("            }],\n");
            }
            many => {
                out.push_str("            remedy_args: &[\n");
                for arg in many {
                    out.push_str("                RemedyArgSpec {\n");
                    let _ = writeln!(
                        out,
                        "                    placeholder: {},",
                        rust_str_lit(&arg.placeholder)
                    );
                    let _ = writeln!(out, "                    key: {},", rust_str_lit(&arg.key));
                    let _ = writeln!(
                        out,
                        "                    arg_type: RemedyArgType::{},",
                        arg.arg_type_variant
                    );
                    out.push_str("                },\n");
                }
                out.push_str("            ],\n");
            }
        }
        let _ = writeln!(out, "            docs: {},", rust_str_lit(&r.docs));
        out.push_str("        },\n");
    }
    out.push_str("    ];\n\n");

    // Table index lookup
    out.push_str("    const fn table_index(self) -> usize {\n");
    out.push_str("        match self {\n");
    for (idx, item) in rows.iter().enumerate() {
        let _ = writeln!(out, "            Self::Ref{} => {idx},", item.numeric);
    }
    out.push_str("        }\n");
    out.push_str("    }\n\n");

    out.push_str(
        r#"    pub const fn as_u16(self) -> u16 {
        self as u16
    }

    pub const fn spec(self) -> &'static RefusalSpec {
        &Self::SPECS[self.table_index()]
    }

    pub const fn as_str(self) -> &'static str {
        self.spec().code_str
    }

    pub const fn kind(self) -> RefusalKind {
        self.spec().kind
    }

    pub const fn exit(self) -> ExitCode {
        self.spec().exit
    }

    pub const fn status(self) -> Status {
        self.spec().status
    }

    pub const fn retry(self) -> RetryClass {
        self.spec().retry
    }

    pub const fn remedy(self) -> &'static str {
        self.spec().remedy
    }

    pub const fn remedy_route(self) -> &'static str {
        self.spec().remedy_route
    }

    pub const fn remedy_scope(self) -> ScopeKind {
        self.spec().remedy_scope
    }

    pub const fn remedy_min_milestone(self) -> RemedyMilestone {
        self.spec().remedy_min_milestone
    }

    pub const fn remedy_args(self) -> &'static [RemedyArgSpec] {
        self.spec().remedy_args
    }

    pub const fn docs(self) -> &'static str {
        self.spec().docs
    }

"#,
    );

    out.push_str("    pub const fn from_u16(num: u16) -> Option<Self> {\n");
    out.push_str("        match num {\n");
    for item in rows {
        let _ = writeln!(
            out,
            "            {} => Some(Self::Ref{}),",
            item.numeric, item.numeric
        );
    }
    out.push_str("            _ => None,\n");
    out.push_str("        }\n");
    out.push_str("    }\n\n");

    out.push_str(
        r#"    pub fn from_code_str(code: &str) -> Option<Self> {
        let suffix = code.strip_prefix("FQUARRY-REF-")?;
        if suffix.len() != 3 || !suffix.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let num = suffix.parse::<u16>().ok()?;
        Self::from_u16(num)
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RefusalCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RefusalCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct RefusalCodeVisitor;

        impl<'de> Visitor<'de> for RefusalCodeVisitor {
            type Value = RefusalCode;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a registered FQUARRY-REF-nnn code string")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                RefusalCode::from_code_str(v)
                    .ok_or_else(|| E::custom(format!("unknown refusal code `{v}`")))
            }
        }

        deserializer.deserialize_str(RefusalCodeVisitor)
    }
}
"#,
    );

    out
}

fn rust_str_lit(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

const fn refusal_kind_variant(kind: RefusalKind) -> &'static str {
    match kind {
        RefusalKind::Usage => "Usage",
        RefusalKind::DomainLaw => "DomainLaw",
        RefusalKind::Evidence => "Evidence",
        RefusalKind::DataLane => "DataLane",
        RefusalKind::Authority => "Authority",
        RefusalKind::ClaimLimit => "ClaimLimit",
        RefusalKind::WireValidation => "WireValidation",
        RefusalKind::Integration => "Integration",
        RefusalKind::Gym => "Gym",
        RefusalKind::CompetitionWall => "CompetitionWall",
        RefusalKind::PlantAndQuality => "PlantAndQuality",
    }
}

const fn exit_code_variant(exit: ExitCode) -> &'static str {
    match exit {
        ExitCode::Ok => "Ok",
        ExitCode::Usage => "Usage",
        ExitCode::DomainRefusal => "DomainRefusal",
        ExitCode::Degraded => "Degraded",
        ExitCode::FoundationIo => "FoundationIo",
        ExitCode::ConflictOrStale => "ConflictOrStale",
        ExitCode::SafetyOrAuthDenied => "SafetyOrAuthDenied",
        ExitCode::VerificationFailure => "VerificationFailure",
        ExitCode::DurableOutcomeUnknown => "DurableOutcomeUnknown",
    }
}

const fn status_variant(status: Status) -> &'static str {
    match status {
        Status::Ok => "Ok",
        Status::Indeterminate => "Indeterminate",
        Status::Prepared => "Prepared",
        Status::CommittedSim => "CommittedSim",
        Status::UsageRefused => "UsageRefused",
        Status::DomainRefused => "DomainRefused",
        Status::Degraded => "Degraded",
        Status::FoundationIoFailed => "FoundationIoFailed",
        Status::ConflictOrStale => "ConflictOrStale",
        Status::AuthorizationDenied => "AuthorizationDenied",
        Status::VerificationFailed => "VerificationFailed",
        Status::OutcomeUnknown => "OutcomeUnknown",
    }
}

const fn retry_class_variant(retry: RetryClass) -> &'static str {
    match retry {
        RetryClass::NeverBlindRetry => "NeverBlindRetry",
        RetryClass::FixInputAndRetry => "FixInputAndRetry",
        RetryClass::RefreshCutAndRetry => "RefreshCutAndRetry",
        RetryClass::ReconcileOriginalIdentity => "ReconcileOriginalIdentity",
        RetryClass::EscalateToOwner => "EscalateToOwner",
        RetryClass::TransientAfterBackoff => "TransientAfterBackoff",
    }
}

const fn scope_kind_variant(scope: ScopeKind) -> &'static str {
    match scope {
        ScopeKind::PublicRead => "PublicRead",
        ScopeKind::ScopedRead => "ScopedRead",
        ScopeKind::TenantRead => "TenantRead",
        ScopeKind::SimMandate => "SimMandate",
        ScopeKind::OwnerAction => "OwnerAction",
    }
}

const fn milestone_variant(ms: ScopeMilestone) -> &'static str {
    match ms {
        ScopeMilestone::M0 => "M0",
        ScopeMilestone::M1 => "M1",
        ScopeMilestone::M2 => "M2",
        ScopeMilestone::M3 => "M3",
        ScopeMilestone::M4 => "M4",
    }
}

/// Build the mutated TOML fixture for one of the five BD-007 `registry-check` negative controls.
pub fn build_negative_control_toml(
    base_file: &RefusalRegistryFile,
    control: RefusalNegativeControlId,
) -> Result<String, String> {
    let mut mutated = base_file.clone();
    if mutated.refusals.is_empty() {
        return Err("cannot construct negative control from empty refusals registry".to_owned());
    }

    match control {
        RefusalNegativeControlId::Nc1Exit1 => {
            mutated.refusals[0].exit = 1;
        }
        RefusalNegativeControlId::Nc2DuplicateCode => {
            let dup = mutated.refusals[0].clone();
            mutated.refusals.push(dup);
        }
        RefusalNegativeControlId::Nc3CodeOutsideBlock => {
            // FQUARRY-REF-101 belongs to DomainLaw (100..=199); assign Gym (600..=699).
            let target_idx = mutated
                .refusals
                .iter()
                .position(|r| r.code == "FQUARRY-REF-101")
                .unwrap_or(0);
            let target = &mut mutated.refusals[target_idx];
            target.kind = if target.kind == RefusalKind::Gym {
                RefusalKind::DomainLaw
            } else {
                RefusalKind::Gym
            };
        }
        RefusalNegativeControlId::Nc4Exit9NonReadRemedy => {
            // Mutate FQUARRY-REF-310 (exit 9) away from its read-side status remedy onto a mutating intake command.
            let target = mutated
                .refusals
                .iter_mut()
                .find(|r| r.exit == 9)
                .ok_or_else(|| "base refusals registry has no exit-9 row".to_owned())?;
            target.remedy = "fquarry action intake --occurrence ID".to_owned();
            target.remedy_route = "action.intake".to_owned();
            target.remedy_scope = ScopeKind::SimMandate;
            target.remedy_args = vec!["ID|occurrence_id|identifier".to_owned()];
        }
        RefusalNegativeControlId::Nc5FreeTextInRemedyArgv => {
            let target = &mut mutated.refusals[0];
            target.remedy = format!("{} --note <free_text>", target.remedy);
            target
                .remedy_args
                .push("<free_text>|free_text|free_text".to_owned());
        }
    }

    toml::to_string(&mutated)
        .map_err(|err| format!("failed to serialize mutated negative-control TOML: {err}"))
}

/// Evaluate one named negative control against a strictly valid base registry.
pub fn run_refusal_negative_control(
    base_file: &RefusalRegistryFile,
    control: RefusalNegativeControlId,
) -> Result<NegativeControlOutcome, String> {
    let mutated_toml = build_negative_control_toml(base_file, control)?;
    let expected = control.expected_violation();
    match parse_and_validate_refusals_registry(&mutated_toml) {
        Ok(_) => Ok(NegativeControlOutcome {
            control_id: control.as_str().to_owned(),
            expected_violation: expected,
            rejected_as_expected: false,
            exit_code: EXIT_OK,
            refusal_code: String::new(),
            violations: Vec::new(),
        }),
        Err(violations) => {
            let rejected = violations.iter().any(|v| v.kind == expected);
            Ok(NegativeControlOutcome {
                control_id: control.as_str().to_owned(),
                expected_violation: expected,
                rejected_as_expected: rejected,
                exit_code: EXIT_VERIFY_FAILURE,
                refusal_code: REFUSAL_SCOPE_DIVERGENCE.to_owned(),
                violations,
            })
        }
    }
}

/// Evaluate all five required BD-007 `registry-check` negative controls.
pub fn run_all_refusal_negative_controls(
    raw: &str,
) -> Result<NegativeControlSuiteReport, Vec<RefusalRegistryViolation>> {
    let validated = parse_and_validate_refusals_registry(raw)?;
    let mut outcomes = Vec::with_capacity(RefusalNegativeControlId::ALL.len());
    for cid in RefusalNegativeControlId::ALL {
        match run_refusal_negative_control(&validated.loaded.data, cid) {
            Ok(outcome) => outcomes.push(outcome),
            Err(err) => {
                return Err(vec![RefusalRegistryViolation::new(
                    RefusalViolationKind::RegistryLoadFailed,
                    None,
                    err,
                )]);
            }
        }
    }
    let all_detected = outcomes.iter().all(|o| o.rejected_as_expected);
    Ok(NegativeControlSuiteReport {
        registry_id: REFUSAL_REGISTRY_ID.to_owned(),
        verdict: if all_detected {
            "pass_self_verified".to_owned()
        } else {
            "fail".to_owned()
        },
        exit_code: if all_detected {
            EXIT_OK
        } else {
            EXIT_VERIFY_FAILURE
        },
        refusal_code: (!all_detected).then(|| REFUSAL_SCOPE_DIVERGENCE.to_owned()),
        live_registry_valid: true,
        registry_canonical_digest: validated.loaded.cut.content_digest.as_str().to_owned(),
        all_controls_detected: all_detected,
        controls: outcomes,
    })
}

/// CLI entrypoint for `xtask gen-refusals`.
pub fn run_gen_refusals_cli(args: &[String]) -> i32 {
    let mut root = PathBuf::from(".");
    let mut registry_path: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut report_out: Option<PathBuf> = None;
    let mut check_only = false;
    let mut print_source = false;

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--help" | "-h" => {
                println!(
                    "Usage: xtask gen-refusals [--root <dir>] [--registry <path>] [--out <path>] [--check] [--print-source] [--output <path>] [--json]"
                );
                return EXIT_OK;
            }
            "--root" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--root`");
                };
                root = PathBuf::from(val);
                idx += 2;
            }
            "--registry" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--registry`");
                };
                registry_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--out" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--out`");
                };
                out_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--output" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--output`");
                };
                report_out = Some(PathBuf::from(val));
                idx += 2;
            }
            "--check" => {
                check_only = true;
                idx += 1;
            }
            "--print-source" => {
                print_source = true;
                idx += 1;
            }
            "--json" => {
                idx += 1;
            }
            unknown => {
                return emit_usage(&format!("unknown flag `{unknown}` for `gen-refusals`"));
            }
        }
    }

    if check_only && print_source {
        return emit_usage("cannot pass both `--check` and `--print-source`");
    }

    let reg_file = registry_path.unwrap_or_else(|| root.join(DEFAULT_REFUSALS_REGISTRY_REL));
    let target_file = out_path.unwrap_or_else(|| root.join(DEFAULT_GENERATED_REFUSALS_REL));

    let raw = match fs::read_to_string(&reg_file) {
        Ok(s) => s,
        Err(err) => {
            return emit_verify_error(format!(
                "cannot read refusal registry `{}`: {err}",
                reg_file.display()
            ));
        }
    };

    let validated = match parse_and_validate_refusals_registry(&raw) {
        Ok(v) => v,
        Err(violations) => {
            let report = GenRefusalsReport {
                schema_version: REFUSAL_REGISTRY_SCHEMA_VERSION.to_owned(),
                edition: String::new(),
                verdict: "fail".to_owned(),
                status: "invalid".to_owned(),
                exit_code: EXIT_VERIFY_FAILURE,
                refusal_code: Some(REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                registry_path: reg_file.display().to_string(),
                output_path: target_file.display().to_string(),
                code_count: 0,
                exit_histogram: BTreeMap::new(),
                registry_raw_digest: Digest::of_bytes(raw.as_bytes()).to_string(),
                registry_canonical_digest: String::new(),
                generated_source_digest: String::new(),
                violations,
            };
            return emit_json_and_return(&report, report_out.as_deref(), EXIT_VERIFY_FAILURE);
        }
    };

    let generated_source = generate_refusals_module_source(&validated);
    if print_source {
        print!("{generated_source}");
        return EXIT_OK;
    }
    let generated_digest = Digest::of_bytes(generated_source.as_bytes());

    let (status, exit_code, refusal_code, violations) = if check_only {
        match fs::read(&target_file) {
            Ok(actual_bytes) if actual_bytes == generated_source.as_bytes() => {
                ("up_to_date".to_owned(), EXIT_OK, None, Vec::new())
            }
            Ok(actual_bytes) => {
                let actual_digest = Digest::of_bytes(&actual_bytes);
                (
                    "drift".to_owned(),
                    EXIT_VERIFY_FAILURE,
                    Some(REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                    vec![RefusalRegistryViolation::new(
                        RefusalViolationKind::InvalidRowField,
                        None,
                        format!(
                            "generated refusal module `{}` drifted from `xtask gen-refusals` output (expected {generated_digest}, found {actual_digest})",
                            target_file.display()
                        ),
                    )],
                )
            }
            Err(err) => (
                "missing".to_owned(),
                EXIT_VERIFY_FAILURE,
                Some(REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                vec![RefusalRegistryViolation::new(
                    RefusalViolationKind::InvalidRowField,
                    None,
                    format!(
                        "missing or unreadable generated refusal module `{}`: {err}",
                        target_file.display()
                    ),
                )],
            ),
        }
    } else {
        if let Some(parent) = target_file.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            return emit_verify_error(format!(
                "cannot create parent directory `{}`: {err}",
                parent.display()
            ));
        }
        if let Err(err) = fs::write(&target_file, generated_source.as_bytes()) {
            return emit_verify_error(format!(
                "cannot write generated refusal module `{}`: {err}",
                target_file.display()
            ));
        }
        ("written".to_owned(), EXIT_OK, None, Vec::new())
    };

    let report = GenRefusalsReport {
        schema_version: validated.loaded.cut.schema_version.clone(),
        edition: validated.loaded.data.edition.clone(),
        verdict: if exit_code == EXIT_OK {
            "pass_self_verified".to_owned()
        } else {
            "fail".to_owned()
        },
        status,
        exit_code,
        refusal_code,
        registry_path: reg_file.display().to_string(),
        output_path: target_file.display().to_string(),
        code_count: validated.sorted_rows.len(),
        exit_histogram: validated.exit_histogram,
        registry_raw_digest: validated.raw_digest.to_string(),
        registry_canonical_digest: validated.loaded.cut.content_digest.as_str().to_owned(),
        generated_source_digest: generated_digest.to_string(),
        violations,
    };

    emit_json_and_return(&report, report_out.as_deref(), exit_code)
}

/// CLI entrypoint for `xtask registry-check`.
pub fn run_registry_check_cli(args: &[String]) -> i32 {
    let mut root = PathBuf::from(".");
    let mut registry_path: Option<PathBuf> = None;
    let mut report_out: Option<PathBuf> = None;
    let mut run_controls = false;
    let mut single_control: Option<RefusalNegativeControlId> = None;
    let mut verify_fixture_code: Option<String> = None;
    let mut verify_wire_mismatch = false;

    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--help" | "-h" => {
                println!(
                    "Usage: xtask registry-check [--root <dir>] [--registry <path>] [--run-controls | --control <NC1..NC5> | --verify-fixture <FQUARRY-REF-nnn> | --verify-wire-exit-mismatch] [--output <path>] [--json]"
                );
                return EXIT_OK;
            }
            "--root" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--root`");
                };
                root = PathBuf::from(val);
                idx += 2;
            }
            "--registry" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--registry`");
                };
                registry_path = Some(PathBuf::from(val));
                idx += 2;
            }
            "--output" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--output`");
                };
                report_out = Some(PathBuf::from(val));
                idx += 2;
            }
            "--run-controls" => {
                run_controls = true;
                idx += 1;
            }
            "--control" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--control`");
                };
                let Some(cid) = RefusalNegativeControlId::parse_id(val) else {
                    return emit_usage(&format!(
                        "unknown registry-check negative control `{val}` (expected NC1..NC5)"
                    ));
                };
                single_control = Some(cid);
                idx += 2;
            }
            "--verify-fixture" => {
                let Some(val) = args.get(idx + 1) else {
                    return emit_usage("missing value for `--verify-fixture`");
                };
                verify_fixture_code = Some(val.clone());
                idx += 2;
            }
            "--verify-wire-exit-mismatch" => {
                verify_wire_mismatch = true;
                idx += 1;
            }
            "--json" => {
                idx += 1;
            }
            unknown => {
                return emit_usage(&format!("unknown flag `{unknown}` for `registry-check`"));
            }
        }
    }

    let mode_count = usize::from(run_controls)
        + usize::from(single_control.is_some())
        + usize::from(verify_fixture_code.is_some())
        + usize::from(verify_wire_mismatch);
    if mode_count > 1 {
        return emit_usage(
            "pass at most one of `--run-controls`, `--control`, `--verify-fixture`, or `--verify-wire-exit-mismatch`",
        );
    }

    if let Some(code_arg) = verify_fixture_code {
        return run_verify_code_fixture(&root, &code_arg, report_out.as_deref());
    }

    if verify_wire_mismatch {
        return run_verify_wire_exit_mismatch(&root, report_out.as_deref());
    }

    let reg_file = registry_path.unwrap_or_else(|| root.join(DEFAULT_REFUSALS_REGISTRY_REL));
    let raw = match fs::read_to_string(&reg_file) {
        Ok(s) => s,
        Err(err) => {
            return emit_verify_error(format!(
                "cannot read refusal registry `{}`: {err}",
                reg_file.display()
            ));
        }
    };

    if run_controls {
        return match run_all_refusal_negative_controls(&raw) {
            Ok(suite) => {
                let exit_code = suite.exit_code;
                emit_json_and_return(&suite, report_out.as_deref(), exit_code)
            }
            Err(violations) => {
                let report = RegistryCheckReport {
                    registry_id: REFUSAL_REGISTRY_ID.to_owned(),
                    schema_version: REFUSAL_REGISTRY_SCHEMA_VERSION.to_owned(),
                    edition: String::new(),
                    verdict: "fail".to_owned(),
                    exit_code: EXIT_VERIFY_FAILURE,
                    refusal_code: Some(REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                    registry_path: reg_file.display().to_string(),
                    code_count: 0,
                    exit_histogram: BTreeMap::new(),
                    registry_raw_digest: Digest::of_bytes(raw.as_bytes()).to_string(),
                    registry_canonical_digest: String::new(),
                    roster_agreement: None,
                    violations,
                };
                emit_json_and_return(&report, report_out.as_deref(), EXIT_VERIFY_FAILURE)
            }
        };
    }

    if let Some(cid) = single_control {
        let validated = match parse_and_validate_refusals_registry(&raw) {
            Ok(v) => v,
            Err(violations) => {
                let report = RegistryCheckReport {
                    registry_id: REFUSAL_REGISTRY_ID.to_owned(),
                    schema_version: REFUSAL_REGISTRY_SCHEMA_VERSION.to_owned(),
                    edition: String::new(),
                    verdict: "fail".to_owned(),
                    exit_code: EXIT_VERIFY_FAILURE,
                    refusal_code: Some(REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                    registry_path: reg_file.display().to_string(),
                    code_count: 0,
                    exit_histogram: BTreeMap::new(),
                    registry_raw_digest: Digest::of_bytes(raw.as_bytes()).to_string(),
                    registry_canonical_digest: String::new(),
                    roster_agreement: None,
                    violations,
                };
                return emit_json_and_return(&report, report_out.as_deref(), EXIT_VERIFY_FAILURE);
            }
        };
        return match run_refusal_negative_control(&validated.loaded.data, cid) {
            Ok(outcome) => {
                let code = outcome.exit_code;
                emit_json_and_return(&outcome, report_out.as_deref(), code)
            }
            Err(err) => emit_verify_error(err),
        };
    }

    match parse_and_validate_refusals_registry(&raw) {
        Ok(validated) => {
            let (roster_agreement, violations) = match crate::roster_agreement::check(&root) {
                Ok(agreement) => (Some(agreement), Vec::new()),
                Err(found) => {
                    let kind = RefusalViolationKind::RosterDisagreement;
                    let found = found.into_iter();
                    let violation = |detail| RefusalRegistryViolation::new(kind, None, detail);
                    (None, found.map(violation).collect())
                }
            };
            let (verdict, exit_code) = if violations.is_empty() {
                ("pass_self_verified", EXIT_OK)
            } else {
                ("fail", EXIT_VERIFY_FAILURE)
            };
            let report = RegistryCheckReport {
                registry_id: REFUSAL_REGISTRY_ID.to_owned(),
                schema_version: validated.loaded.cut.schema_version,
                edition: validated.loaded.data.edition,
                verdict: verdict.to_owned(),
                exit_code,
                refusal_code: (exit_code != EXIT_OK).then(|| REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                registry_path: reg_file.display().to_string(),
                code_count: validated.sorted_rows.len(),
                exit_histogram: validated.exit_histogram,
                registry_raw_digest: validated.raw_digest.to_string(),
                registry_canonical_digest: validated.loaded.cut.content_digest.as_str().to_owned(),
                roster_agreement,
                violations,
            };
            emit_json_and_return(&report, report_out.as_deref(), exit_code)
        }
        Err(violations) => {
            let report = RegistryCheckReport {
                registry_id: REFUSAL_REGISTRY_ID.to_owned(),
                schema_version: REFUSAL_REGISTRY_SCHEMA_VERSION.to_owned(),
                edition: String::new(),
                verdict: "fail".to_owned(),
                exit_code: EXIT_VERIFY_FAILURE,
                refusal_code: Some(REFUSAL_SCOPE_DIVERGENCE.to_owned()),
                registry_path: reg_file.display().to_string(),
                code_count: 0,
                exit_histogram: BTreeMap::new(),
                registry_raw_digest: Digest::of_bytes(raw.as_bytes()).to_string(),
                registry_canonical_digest: String::new(),
                roster_agreement: None,
                violations,
            };
            emit_json_and_return(&report, report_out.as_deref(), EXIT_VERIFY_FAILURE)
        }
    }
}

fn emit_json_and_return<T: Serialize>(value: &T, out_path: Option<&Path>, code: i32) -> i32 {
    let json = match to_canonical_json_string(value) {
        Ok(j) => j,
        Err(err) => {
            return emit_verify_error(format!("canonical JSON serialization failed: {err}"));
        }
    };
    if let Some(path) = out_path {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(err) = fs::create_dir_all(parent)
        {
            return emit_verify_error(format!(
                "cannot create output directory `{}`: {err}",
                parent.display()
            ));
        }
        if let Err(err) = fs::write(path, format!("{json}\n")) {
            return emit_verify_error(format!("cannot write `{}`: {err}", path.display()));
        }
    }
    println!("{json}");
    code
}

fn emit_usage(why: &str) -> i32 {
    let env = CliErrorEnvelope {
        refusal_code: REFUSAL_CLI_USAGE,
        exit_code: EXIT_USAGE,
        why: why.to_owned(),
        next_action: NEXT_ACTION_CLI_USAGE,
    };
    if let Ok(json) = to_canonical_json_string(&env) {
        println!("{json}");
    }
    EXIT_USAGE
}

fn emit_verify_error(why: String) -> i32 {
    let env = CliErrorEnvelope {
        refusal_code: REFUSAL_SCOPE_DIVERGENCE,
        exit_code: EXIT_VERIFY_FAILURE,
        why,
        next_action: NEXT_ACTION_SCOPE_DIVERGENCE,
    };
    if let Ok(json) = to_canonical_json_string(&env) {
        println!("{json}");
    }
    EXIT_VERIFY_FAILURE
}

fn fixture_sample_arg(spec: &RemedyArgSpec, ordinal: usize) -> Result<TypedRemedyArg, String> {
    let raw = match spec.arg_type {
        RemedyArgType::Identifier => format!("id-{}-{ordinal}", spec.key.replace('_', "-")),
        RemedyArgType::Digest => {
            let nibble = char::from_digit((ordinal % 16) as u32, 16).unwrap_or('a');
            std::iter::repeat_n(nibble, 64).collect()
        }
        RemedyArgType::Path => format!("fixtures/refusal_{ordinal}.json"),
        RemedyArgType::Timestamp => "2026-12-02T05:00:00Z".to_owned(),
        RemedyArgType::Date => "2026-12-02".to_owned(),
        RemedyArgType::Window => "2026-12-01..2026-12-02".to_owned(),
        RemedyArgType::Period => "2026-Q4".to_owned(),
        RemedyArgType::Token => format!("tok_{ordinal}"),
        RemedyArgType::ExactNumber => format!("{}", 100 + ordinal),
        RemedyArgType::VerbName => "robot-docs.refusal".to_owned(),
        RemedyArgType::LotQtyList => format!("lot_{ordinal}:25,lot_b:50/2"),
    };
    TypedRemedyArg::parse_for_type(spec.arg_type, &raw)
        .map_err(|e| format!("failed constructing fixture arg `{}`: {e}", spec.key))
}

fn build_fixture_evidence_cut() -> Result<(EvidenceCutView, WireDigest), String> {
    let ts = PosixNanos::parse_canonical("1796160000000000000")
        .map_err(|e| format!("invalid fixture timestamp: {e}"))?;
    let lag = BoundedCounter::new(0).map_err(|e| format!("invalid fixture lag: {e}"))?;
    // Construct via canonical JSON so the fixture stays valid across both the
    // pre-BD-024.01 non-Option fields and BD-024.01 Option<T> fields on `EvidenceCutView`.
    let cut: EvidenceCutView = serde_json::from_value(serde_json::json!({
        "cut_id": "cut:m0-bd007-e2e",
        "committed_head": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "valid_at": ts,
        "known_at": ts,
        "freshness_lag_ms": lag,
        "completeness": "complete",
    }))
    .map_err(|e| format!("invalid fixture EvidenceCutView: {e}"))?;
    let build =
        WireDigest::parse_hex("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
            .map_err(|e| format!("invalid fixture build digest: {e}"))?;
    Ok((cut, build))
}

fn run_verify_code_fixture(root: &Path, code_arg: &str, report_out: Option<&Path>) -> i32 {
    let Some(code) = RefusalCode::from_code_str(code_arg) else {
        return emit_verify_error(format!("unregistered refusal code `{code_arg}`"));
    };
    let scope_raw = match fs::read_to_string(root.join("registries/scope.toml")) {
        Ok(s) => s,
        Err(err) => {
            return emit_verify_error(format!("cannot read `registries/scope.toml`: {err}"));
        }
    };
    let active_scope = match ActiveScope::from_scope_toml_str(&scope_raw) {
        Ok(s) => s,
        Err(err) => return emit_verify_error(format!("invalid `registries/scope.toml`: {err}")),
    };

    let reason = match StructuredReason::new("bd007_fixture_check", VisibilityLevel::Public, None)
        .and_then(|r| r.with_subject(code.as_str()))
    {
        Ok(r) => r,
        Err(err) => return emit_verify_error(format!("fixture reason failed: {err}")),
    };
    let ev = match ScopedEvidenceRef::new(
        format!("ev:fixture:{}", code.as_u16()),
        VisibilityLevel::Public,
        None,
    ) {
        Ok(e) => e,
        Err(err) => return emit_verify_error(format!("fixture evidence failed: {err}")),
    };
    let hint = match ScopedHint::new(
        format!("Inspect {}", code.docs()),
        VisibilityLevel::Public,
        None,
    ) {
        Ok(h) => h,
        Err(err) => return emit_verify_error(format!("fixture hint failed: {err}")),
    };

    let mut input = RefusalProjectionInput::new(code, reason)
        .with_evidence(vec![ev])
        .with_hint(hint);
    for (idx, arg_spec) in code.remedy_args().iter().enumerate() {
        let val = match fixture_sample_arg(arg_spec, idx) {
            Ok(v) => v,
            Err(err) => return emit_verify_error(err),
        };
        input = input.with_remedy_arg(arg_spec.key, val);
    }

    let projected = match project_refusal(&input, &active_scope, &VisibilityScope::owner()) {
        Ok(p) => p,
        Err(err) => return emit_verify_error(format!("projection failed for {code}: {err}")),
    };
    let (cut, build) = match build_fixture_evidence_cut() {
        Ok(pair) => pair,
        Err(err) => return emit_verify_error(err),
    };
    let envelope = match build_refusal_envelope(
        "robot-docs.refusal",
        WorldRef::Reality,
        cut,
        build,
        LicenceTierWire::T1PublicDomain,
        true,
        &projected,
    ) {
        Ok(e) => e,
        Err(err) => return emit_verify_error(format!("envelope build failed for {code}: {err}")),
    };
    let jcs_bytes = match to_jcs_bytes(&envelope, DecodeBudget::standard()) {
        Ok(b) => b,
        Err(err) => return emit_verify_error(format!("JCS encode failed for {code}: {err}")),
    };
    let (decoded, _) =
        match decode_and_verify_refusal_envelope::<()>(&jcs_bytes, DecodeBudget::standard()) {
            Ok(pair) => pair,
            Err(err) => return emit_verify_error(format!("wire decode failed for {code}: {err}")),
        };

    let expected_docs = format!("fquarry robot-docs refusal {}", code.as_str());
    let Some(ref rv) = decoded.refusal else {
        return emit_verify_error(format!("decoded envelope for {code} missing refusal view"));
    };
    if rv.code != code.as_str()
        || rv.kind != code.kind()
        || rv.why.is_empty()
        || rv.evidence.is_empty()
        || rv.scope.is_empty()
        || rv.reason.is_empty()
        || rv.retry != code.retry()
        || rv.hint.is_none()
        || rv.docs != expected_docs
        || decoded.exit != code.exit()
        || !decoded.status.matches_exit(decoded.exit)
        || decoded.flags != NoClaimFlags::FALSE
    {
        return emit_verify_error(format!(
            "decoded refusal fixture invariant failed for {code} (exit={}, status={:?})",
            decoded.exit, decoded.status
        ));
    }

    let report = CodeFixtureVerifyReport {
        code_under_test: code.as_str().to_owned(),
        expected_exit: code.exit().as_u8(),
        observed_exit: decoded.exit.as_u8(),
        status: decoded.status,
        kind: rv.kind,
        retry: rv.retry,
        docs: rv.docs.clone(),
        remedy_fell_back_to_docs: projected.remedy_fell_back_to_docs,
        envelope_jcs_digest: Digest::of_bytes(&jcs_bytes).to_string(),
        registry_canonical_digest: REFUSAL_REGISTRY_CANONICAL_DIGEST.to_owned(),
        verdict: "pass_self_verified".to_owned(),
        exit_code: EXIT_OK,
    };
    emit_json_and_return(&report, report_out, EXIT_OK)
}

fn run_verify_wire_exit_mismatch(root: &Path, report_out: Option<&Path>) -> i32 {
    let scope_raw = match fs::read_to_string(root.join("registries/scope.toml")) {
        Ok(s) => s,
        Err(err) => {
            return emit_verify_error(format!("cannot read `registries/scope.toml`: {err}"));
        }
    };
    let active_scope = match ActiveScope::from_scope_toml_str(&scope_raw) {
        Ok(s) => s,
        Err(err) => return emit_verify_error(format!("invalid `registries/scope.toml`: {err}")),
    };
    let code = RefusalCode::Ref101;
    let reason =
        match StructuredReason::new("bd007_exit_mismatch_probe", VisibilityLevel::Public, None) {
            Ok(r) => r,
            Err(err) => return emit_verify_error(format!("probe reason failed: {err}")),
        };
    let mut input = RefusalProjectionInput::new(code, reason);
    for (idx, arg_spec) in code.remedy_args().iter().enumerate() {
        let val = match fixture_sample_arg(arg_spec, idx) {
            Ok(v) => v,
            Err(err) => return emit_verify_error(err),
        };
        input = input.with_remedy_arg(arg_spec.key, val);
    }
    let projected = match project_refusal(&input, &active_scope, &VisibilityScope::owner()) {
        Ok(p) => p,
        Err(err) => return emit_verify_error(format!("probe projection failed: {err}")),
    };
    let (cut, build) = match build_fixture_evidence_cut() {
        Ok(pair) => pair,
        Err(err) => return emit_verify_error(err),
    };
    let envelope = match build_refusal_envelope(
        "robot-docs.refusal",
        WorldRef::Reality,
        cut,
        build,
        LicenceTierWire::T1PublicDomain,
        true,
        &projected,
    ) {
        Ok(e) => e,
        Err(err) => return emit_verify_error(format!("probe envelope failed: {err}")),
    };
    let mut val = match serde_json::to_value(&envelope) {
        Ok(v) => v,
        Err(err) => return emit_verify_error(format!("probe JSON failed: {err}")),
    };
    // Mutate exit from registered 3 -> 8 (with matching VerificationFailed status so only code-exit parity fails).
    val["exit"] = serde_json::json!(8);
    val["status"] = serde_json::json!("VerificationFailed");
    let mutated_bytes = match serde_json::to_vec(&val) {
        Ok(b) => b,
        Err(err) => return emit_verify_error(format!("mutated JSON failed: {err}")),
    };

    match decode_and_verify_refusal_envelope::<()>(&mutated_bytes, DecodeBudget::standard()) {
        Err(err) if err.code == FQUARRY_REF_491 && err.exit_code == 8 => {
            let report = WireExitMismatchReport {
                control_id: "NC6_wire_exit_mismatch".to_owned(),
                code_under_test: code.as_str().to_owned(),
                expected_exit: EXIT_VERIFY_FAILURE,
                observed_exit: i32::from(err.exit_code),
                refusal_code: err.code,
                rejected_as_expected: true,
                detail: err.message,
                registry_canonical_digest: REFUSAL_REGISTRY_CANONICAL_DIGEST.to_owned(),
                exit_code: EXIT_VERIFY_FAILURE,
            };
            emit_json_and_return(&report, report_out, EXIT_VERIFY_FAILURE)
        }
        Err(err) => emit_verify_error(format!(
            "wire exit mismatch returned wrong error code `{}` exit {}",
            err.code, err.exit_code
        )),
        Ok(_) => {
            let report = WireExitMismatchReport {
                control_id: "NC6_wire_exit_mismatch".to_owned(),
                code_under_test: code.as_str().to_owned(),
                expected_exit: EXIT_VERIFY_FAILURE,
                observed_exit: EXIT_OK,
                refusal_code: String::new(),
                rejected_as_expected: false,
                detail: "wire decoder unexpectedly accepted mismatched exit code".to_owned(),
                registry_canonical_digest: REFUSAL_REGISTRY_CANONICAL_DIGEST.to_owned(),
                exit_code: EXIT_OK,
            };
            emit_json_and_return(&report, report_out, EXIT_OK)
        }
    }
}
