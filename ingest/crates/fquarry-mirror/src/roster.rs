//! Strict `FMT-DATASRC-1` roster schema, App. E.1 abbreviated URL expansion, and freeze validation.
//!
//! `registries/m0_week1_mirror.toml` is written in this exact `FMT-DATASRC-1` byte format.
//! BD-019.02's strict decoder in `fquarry-core::data_contract` decodes the same frozen file
//! unchanged (shared golden fixture).

use crate::types::{Digest, EndpointStatus, LicenceTier, MirrorError, RefusalCode, SnapshotLane};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Canonical format tag for `registries/m0_week1_mirror.toml` and `registries/sources.toml`.
pub const FMT_DATASRC_1: &str = "FMT-DATASRC-1";

/// Source IDs belonging to MVC-0 that are explicitly NOT Week-1 mirror captures (§38.8).
pub const NON_WEEK1_MVC0_EXCLUDED_IDS: [&str; 3] = ["sc.scdot_qpl2", "ia.dot_t203", "atri.costs"];

/// How an endpoint's URL was resolved under Appendix E.1 and §38.8.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionMode {
    /// Exact verbatim URL in Appendix E.
    DirectAppE,
    /// Sibling URL expanded from a parenthesised `.../x` notation by the App. E.1 rule.
    AbbreviatedExpansion,
    /// Member with no exact App. E URL; resolved from the named index page at roster freeze
    /// with its own `MirrorReceipt`, or frozen `Unavailable` until resolved.
    IndexResolveAtFreeze,
    /// Member with no exact App. E URL and no named index page (e.g. PA DEP 2012–2024):
    /// frozen `Unavailable` until a URL read from an official page has its own receipt.
    NoIndexPage,
    /// Retired/discontinued series (App. E.5, e.g. discontinued BLS PPI IDs).
    DiscontinuedSeries,
}

/// Top-level `FMT-DATASRC-1` frozen Week-1 mirror roster.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRoster {
    pub schema_version: String,
    pub roster_id: String,
    pub milestone: String,
    pub frozen_at_utc: String,
    pub catalog_verified_date: String,
    pub sources: Vec<RosterEntry>,
}

/// Single resolved endpoint row in `FMT-DATASRC-1` (App. E.1 rule (1): one `source_id`,
/// one publisher, terms URL, dialect/parser, cadence, `LicenceTier`, `EndpointStatus`, and
/// non-empty `health_body_canary`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterEntry {
    pub source_id: String,
    pub priority_group: String,
    pub canonical_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_for_url: Option<String>,
    pub resolution_mode: ResolutionMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_index_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution_receipt_id: Option<String>,
    pub publisher: String,
    pub terms_url: String,
    pub dialect_id: String,
    pub cadence: String,
    pub licence: LicenceTier,
    pub expected_status: EndpointStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage_annotation: Option<String>,
    pub health_body_canary: String,
    pub guard_rule: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot_lane: Option<SnapshotLane>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sec_bulk_first: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub confidentiality_predicates: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mor_case_refs: Vec<String>,
}

/// Frozen roster paired with its raw-byte SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenRoster {
    pub roster: MirrorRoster,
    pub raw_digest: Digest,
    pub raw_bytes_len: u64,
}

/// Summary emitted by `fquarry-mirror roster-freeze`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterFreezeSummary {
    pub schema_version: String,
    pub roster_id: String,
    pub milestone: String,
    pub roster_digest: Digest,
    pub raw_bytes_len: u64,
    pub entry_count: usize,
    pub live_expected_count: usize,
    pub archived_substitute_expected_count: usize,
    pub unavailable_expected_count: usize,
}

const ALLOWED_CONFIDENTIALITY_PREDICATES: [&str; 6] = [
    "CaPrc2207g",
    "ToarcMunicipal",
    "AgencySuppression",
    "PiiStripRequired",
    "TenantOperatorOnly",
    "DealCleanRoom",
];

/// Expand an Appendix E.1 parenthesised abbreviated URL (`.../x`) against `base_url`.
///
/// Rule (App. E.1): "A parenthesised `.../x` in a URL cell names a sibling endpoint. It stands
/// for the full URL in the same cell with as many trailing path segments replaced as `x` has."
pub fn expand_abbreviated_url(base_url: &str, abbreviated: &str) -> Result<String, MirrorError> {
    let trimmed = abbreviated.trim();
    let suffix = trimmed.strip_prefix(".../").ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            format!("abbreviated URL must start with '.../', got '{abbreviated}'"),
        )
    })?;
    if suffix.is_empty() || suffix.starts_with('/') || suffix.contains("..") {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("invalid abbreviated suffix '{abbreviated}'"),
        ));
    }

    let scheme_end = base_url.find("://").ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            format!("base URL missing scheme: '{base_url}'"),
        )
    })?;
    let after_scheme = &base_url[scheme_end + 3..];
    let path_start_rel = after_scheme.find('/').ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            format!("base URL missing path segments: '{base_url}'"),
        )
    })?;
    let authority = &base_url[..scheme_end + 3 + path_start_rel];
    let path_and_query = &after_scheme[path_start_rel..];
    let path_only = path_and_query
        .split(['?', '#'])
        .next()
        .unwrap_or(path_and_query);

    let mut base_segments: Vec<&str> = path_only
        .trim_start_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();
    let replacement_segments: Vec<&str> = suffix.split('/').filter(|s| !s.is_empty()).collect();
    if replacement_segments.is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("abbreviated URL '{abbreviated}' has no path segments"),
        ));
    }
    if replacement_segments.len() > base_segments.len() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!(
                "abbreviated URL '{abbreviated}' has {} segments, exceeding base path depth {}",
                replacement_segments.len(),
                base_segments.len()
            ),
        ));
    }

    let keep = base_segments.len() - replacement_segments.len();
    base_segments.truncate(keep);
    base_segments.extend_from_slice(&replacement_segments);

    Ok(format!("{authority}/{}", base_segments.join("/")))
}

impl MirrorRoster {
    /// Strictly parse and validate `FMT-DATASRC-1` TOML bytes.
    pub fn from_toml_bytes(bytes: &[u8]) -> Result<FrozenRoster, MirrorError> {
        let text = std::str::from_utf8(bytes).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("roster TOML is not valid UTF-8: {e}"),
            )
        })?;
        let roster: MirrorRoster = toml::from_str(text).map_err(|e| {
            MirrorError::new(
                RefusalCode::UsageError,
                format!("strict FMT-DATASRC-1 decode failed: {e}"),
            )
        })?;
        roster.validate()?;
        Ok(FrozenRoster {
            roster,
            raw_digest: Digest::sha256(bytes),
            raw_bytes_len: bytes.len() as u64,
        })
    }

    /// Load and strictly validate a roster file from disk.
    pub fn load_file(path: &Path) -> Result<FrozenRoster, MirrorError> {
        let bytes = fs::read(path).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to read roster '{}': {e}", path.display()),
            )
        })?;
        Self::from_toml_bytes(&bytes)
    }

    /// Serialize this roster to canonical TOML bytes.
    pub fn to_toml_string(&self) -> Result<String, MirrorError> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|e| {
            MirrorError::new(
                RefusalCode::UsageError,
                format!("failed to encode FMT-DATASRC-1 TOML: {e}"),
            )
        })
    }

    /// Look up a roster entry by exact `source_id`.
    pub fn get(&self, source_id: &str) -> Option<&RosterEntry> {
        self.sources.iter().find(|e| e.source_id == source_id)
    }

    /// Strict schema and semantic validation per App. E.1, §38.4, and §38.8.
    pub fn validate(&self) -> Result<(), MirrorError> {
        if self.schema_version != FMT_DATASRC_1 {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "unsupported roster schema_version '{}'; expected '{}'",
                    self.schema_version, FMT_DATASRC_1
                ),
            ));
        }
        if self.roster_id.trim().is_empty() {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "roster_id must be non-empty",
            ));
        }
        if self.sources.is_empty() {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "roster must contain at least one source entry",
            ));
        }

        let is_week1 = self.roster_id == "m0-week1-priority-mirror";
        let mut seen_ids: BTreeSet<&str> = BTreeSet::new();

        for entry in &self.sources {
            validate_entry(entry, is_week1)?;
            if !seen_ids.insert(entry.source_id.as_str()) {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "duplicate source_id '{}' violates App. E.1 rule (1) (one source_id, one LicenceTier)",
                        entry.source_id
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Build a freeze summary using the exact raw bytes digest.
    pub fn freeze_summary(&self, raw_digest: Digest, raw_bytes_len: u64) -> RosterFreezeSummary {
        let mut live = 0usize;
        let mut archive = 0usize;
        let mut unavail = 0usize;
        for entry in &self.sources {
            match entry.expected_status {
                EndpointStatus::Live => live += 1,
                EndpointStatus::ArchivedSubstitute => archive += 1,
                EndpointStatus::Unavailable => unavail += 1,
            }
        }
        RosterFreezeSummary {
            schema_version: self.schema_version.clone(),
            roster_id: self.roster_id.clone(),
            milestone: self.milestone.clone(),
            roster_digest: raw_digest,
            raw_bytes_len,
            entry_count: self.sources.len(),
            live_expected_count: live,
            archived_substitute_expected_count: archive,
            unavailable_expected_count: unavail,
        }
    }
}

fn validate_entry(entry: &RosterEntry, enforce_week1_exclusions: bool) -> Result<(), MirrorError> {
    if entry.source_id.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            "source_id must be non-empty",
        ));
    }
    if enforce_week1_exclusions && NON_WEEK1_MVC0_EXCLUDED_IDS.contains(&entry.source_id.as_str()) {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!(
                "source_id '{}' is an MVC-0 non-Week-1 source and must be absent from m0_week1_mirror.toml (§38.8)",
                entry.source_id
            ),
        ));
    }
    if entry.priority_group.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!(
                "source '{}': priority_group must be non-empty",
                entry.source_id
            ),
        ));
    }
    if entry.publisher.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("source '{}': publisher must be non-empty", entry.source_id),
        ));
    }
    if entry.terms_url.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("source '{}': terms_url must be non-empty", entry.source_id),
        ));
    }
    if entry.dialect_id.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!(
                "source '{}': dialect_id (parser) must be non-empty",
                entry.source_id
            ),
        ));
    }
    if entry.cadence.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("source '{}': cadence must be non-empty", entry.source_id),
        ));
    }
    if entry.health_body_canary.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!(
                "source '{}': health_body_canary must be non-empty (ADR-DATA-02)",
                entry.source_id
            ),
        ));
    }
    if entry.guard_rule.trim().is_empty() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("source '{}': guard_rule must be non-empty", entry.source_id),
        ));
    }

    // Validate licence tier specifics (App. E.1 rules (2)–(5)).
    match &entry.licence {
        LicenceTier::T1PublicDomain => {
            // App. E.1 rule (2): never infer T1 from .gov; private SEC filer submissions stay T3.
            let url_lower = entry.canonical_url.to_ascii_lowercase();
            let is_sec_filer_domain = url_lower.contains("://www.sec.gov/")
                || url_lower.contains("://efts.sec.gov/")
                || url_lower.contains("://data.sec.gov/");
            let is_sec_filing_id = entry.source_id.starts_with("sec.edgar")
                && entry.source_id != "sec.edgar.rule_1304";
            if is_sec_filer_domain || is_sec_filing_id {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': private SEC filer source cannot be T1PublicDomain (App. E.1 rule 2, P04-C06)",
                        entry.source_id
                    ),
                ));
            }
        }
        LicenceTier::T2OpenAttribution {
            licence_id,
            required_notice,
            ..
        } => {
            if licence_id.trim().is_empty() || required_notice.trim().is_empty() {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': T2OpenAttribution requires non-empty licence_id and required_notice",
                        entry.source_id
                    ),
                ));
            }
        }
        LicenceTier::T3IsolatedOrFactsOnly { .. } => {}
        LicenceTier::T4Banned { .. } => {
            if entry.expected_status != EndpointStatus::Unavailable {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': T4Banned source cannot be scheduled Live/ArchivedSubstitute",
                        entry.source_id
                    ),
                ));
            }
        }
    }

    // Validate resolution mode and reject pattern-built URLs lacking a freeze-time receipt.
    let has_url = !entry.canonical_url.trim().is_empty();
    let has_receipt = entry
        .resolution_receipt_id
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);

    match entry.resolution_mode {
        ResolutionMode::DirectAppE => {
            if !has_url {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': DirectAppE entry must carry a verbatim App. E canonical_url",
                        entry.source_id
                    ),
                ));
            }
        }
        ResolutionMode::AbbreviatedExpansion => {
            if entry
                .resolution_index_url
                .as_deref()
                .map(|s| s.trim().is_empty())
                .unwrap_or(true)
            {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': AbbreviatedExpansion requires resolution_index_url naming the base URL",
                        entry.source_id
                    ),
                ));
            }
            if !has_url && entry.expected_status != EndpointStatus::Unavailable {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': unresolved AbbreviatedExpansion must be Unavailable",
                        entry.source_id
                    ),
                ));
            }
        }
        ResolutionMode::IndexResolveAtFreeze => {
            if entry
                .resolution_index_url
                .as_deref()
                .map(|s| s.trim().is_empty())
                .unwrap_or(true)
            {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': IndexResolveAtFreeze requires resolution_index_url",
                        entry.source_id
                    ),
                ));
            }
            if has_url && !has_receipt {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': URL supplied for IndexResolveAtFreeze without freeze-time resolution_receipt_id (pattern-built or unreceipted URLs are rejected)",
                        entry.source_id
                    ),
                ));
            }
            if !has_url && entry.expected_status != EndpointStatus::Unavailable {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': unresolved IndexResolveAtFreeze entry must be frozen Unavailable",
                        entry.source_id
                    ),
                ));
            }
        }
        ResolutionMode::NoIndexPage => {
            if has_url && !has_receipt {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': URL supplied for NoIndexPage entry without official-page resolution_receipt_id (never build URLs from another file's name, §38.8)",
                        entry.source_id
                    ),
                ));
            }
            if !has_url && entry.expected_status != EndpointStatus::Unavailable {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': unresolved NoIndexPage entry must be frozen Unavailable",
                        entry.source_id
                    ),
                ));
            }
        }
        ResolutionMode::DiscontinuedSeries => {
            if entry.expected_status != EndpointStatus::Unavailable {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': DiscontinuedSeries must have expected_status = Unavailable",
                        entry.source_id
                    ),
                ));
            }
        }
    }

    if entry.expected_status == EndpointStatus::ArchivedSubstitute {
        if !has_url {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "source '{}': ArchivedSubstitute requires non-empty archive canonical_url",
                    entry.source_id
                ),
            ));
        }
        if entry
            .archive_for_url
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
        {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "source '{}': ArchivedSubstitute requires non-empty archive_for_url naming the original failed endpoint",
                    entry.source_id
                ),
            ));
        }
    }

    // Validate canonical confidentiality predicate names (never custom numeric floors).
    for pred in &entry.confidentiality_predicates {
        if !ALLOWED_CONFIDENTIALITY_PREDICATES.contains(&pred.as_str()) {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "source '{}': unknown confidentiality predicate '{}'",
                    entry.source_id, pred
                ),
            ));
        }
    }

    Ok(())
}

/// Returns true if a source entry targets SEC EDGAR and therefore requires the shared
/// `≤ 10 req/s` token bucket and owner-configured `User-Agent` (ADR-DATA-02).
pub fn is_sec_edgar_source(entry: &RosterEntry) -> bool {
    let url = entry.canonical_url.to_ascii_lowercase();
    let idx = entry
        .resolution_index_url
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    entry.priority_group == "sec.edgar_agg" && entry.source_id != "sec.edgar.rule_1304"
        || url.contains("sec.gov/")
        || idx.contains("sec.gov/")
}
