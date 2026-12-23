//! Strict `FMT-DATASRC-1` decoders for `registries/sources.toml` and
//! `registries/m0_week1_mirror.toml` (`BD-019.02`, `ADR-DATA-01`, App. E.1, App. F.2).
//!
//! Enforces:
//! - One `source_id`, one `LicenceTier` (App. E.1 rule (1)).
//! - `#[serde(deny_unknown_fields)]`: any unknown field — including a row attempting to
//!   override statutory floors (`min_operations`) or disable differencing (`differencing_enabled`)
//!   — fails strict decoding with `FQUARRY-REF-252` (exit 7, GATE-DATA-01 control (5)).
//! - `T1PublicDomain` is NEVER inferred from a `.gov` host: private SEC filer exhibits
//!   (`sec.gov` private EDGAR filings) and state merger complaints (`E791` NJ AG complaint)
//!   refuse `T1PublicDomain` and stay `T3IsolatedOrFactsOnly`.
//! - Decodes BD-018.01's frozen `registries/m0_week1_mirror.toml` unchanged (shared golden).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use serde::{Deserialize, Serialize};

use crate::data_contract::rights::{
    DATA_CONTRACT_BUDGET, DataContractError, DataSourceRecord, EndpointStatus, FMT_DATASRC_1,
    FQUARRY_REF_251, FQUARRY_REF_252, FQUARRY_REF_253, FQUARRY_REF_264, IsolationBoundary,
    LicenceTier, blake3_domain_digest, is_valid_non_zero_64_hex,
};

/// Allowed confidentiality predicate kind tags in `FMT-DATASRC-1` catalog rows.
const ALLOWED_CONFIDENTIALITY_TAGS: [&str; 6] = [
    "CaPrc2207g",
    "ToarcMunicipal",
    "AgencySuppression",
    "PiiStripRequired",
    "TenantOperatorOnly",
    "DealCleanRoom",
];

/// Resolution mode in BD-018.01's `registries/m0_week1_mirror.toml` (`FMT-DATASRC-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionMode {
    DirectAppE,
    AbbreviatedExpansion,
    IndexResolveAtFreeze,
    NoIndexPage,
    DiscontinuedSeries,
}

/// Snapshot lane identifiers in `registries/m0_week1_mirror.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapshotLane {
    #[serde(rename = "RL-AGG-01")]
    RlAgg01,
    #[serde(rename = "RL-AGG-02")]
    RlAgg02,
    #[serde(rename = "RL-AGG-03")]
    RlAgg03,
    #[serde(rename = "RL-AGG-04")]
    RlAgg04,
    #[serde(rename = "RL-AGG-05")]
    RlAgg05,
}

/// Top-level `FMT-DATASRC-1` frozen Week-1 mirror roster (`registries/m0_week1_mirror.toml`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRosterFile {
    pub schema_version: String,
    pub roster_id: String,
    pub milestone: String,
    pub frozen_at_utc: String,
    pub catalog_verified_date: String,
    /// Present in a roster that corrects an earlier one. `fquarry-mirror roster-freeze` compares the two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<MirrorRosterRevision>,
    pub sources: Vec<MirrorRosterEntry>,
}

/// What a corrected roster says about the one before it (BD-018.04 wire shape).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRosterRevision {
    pub predecessor_sha256: WireDigest,
    pub reason: String,
    /// Addresses of added sources that App. E of the plan gives word for word.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan_urls: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_urls: Vec<MirrorRosterNewUrl>,
}

/// An address the earlier roster does not have, and the receipt of the captured page that links to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRosterNewUrl {
    pub url: String,
    pub index_url: String,
    pub index_receipt: WireDigest,
}

/// Single endpoint row in `registries/m0_week1_mirror.toml` (BD-018.01 wire shape).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRosterEntry {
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

/// Top-level `FMT-DATASRC-1` source-rights catalog (`registries/sources.toml`, BD-019.02).
///
/// Holds curated source definitions (`sources`) with licence tiers, clean alternatives for
/// `T4Banned` rows, and optional adopted `DataSourceRecord` snapshots (`admitted_snapshots`,
/// added by BD-019.03 after mirror adoption).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourcesRegistryFile {
    pub schema_version: String,
    pub registry_id: String,
    pub milestone: String,
    pub sources: Vec<SourceCatalogRow>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admitted_snapshots: Vec<DataSourceRecord>,
}

/// Single curated source row in `registries/sources.toml` (`FMT-DATASRC-1`).
///
/// Intentionally carries NO `min_operations` count-floor field and NO `differencing`
/// switch: any row supplying either fails strict decoding with `FQUARRY-REF-252` (exit 7,
/// GATE-DATA-01 control (5)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceCatalogRow {
    pub source_id: String,
    pub display_group: String,
    pub canonical_url: String,
    pub publisher: String,
    pub terms_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms_sha256: Option<String>,
    pub dialect_id: String,
    pub cadence: String,
    pub licence: LicenceTier,
    pub expected_status: EndpointStatus,
    pub health_body_canary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clean_alternative: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub confidentiality_predicates: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mor_case_refs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage_annotation: Option<String>,
    /// True when the URL/document is a private filer exhibit (e.g. SEC EDGAR 10-K/Ex.96)
    /// or non-federal state/agency filing inside a `.gov` host or mixed display group.
    #[serde(default)]
    pub private_or_nonfederal_work: bool,
}

/// Strictly decode and validate BD-018.01's `registries/m0_week1_mirror.toml` (`FMT-DATASRC-1`).
pub fn decode_mirror_roster_strict(
    toml_str: &str,
) -> Result<(MirrorRosterFile, WireDigest), DataContractError> {
    let parsed: MirrorRosterFile = toml::from_str(toml_str).map_err(|err| {
        DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "strict_fmt_datasrc_1_decode_failed",
            format!("strict FMT-DATASRC-1 mirror roster decode failed: {err}"),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        )
    })?;
    if parsed.schema_version != FMT_DATASRC_1 {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "unsupported_schema_version",
            format!(
                "expected schema_version `{FMT_DATASRC_1}`, found `{}`",
                parsed.schema_version
            ),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        ));
    }

    let mut seen_ids = BTreeSet::new();
    for row in &parsed.sources {
        let allow_empty_url = matches!(
            row.resolution_mode,
            ResolutionMode::IndexResolveAtFreeze
                | ResolutionMode::NoIndexPage
                | ResolutionMode::DiscontinuedSeries
        );
        validate_source_id_and_tier(
            &row.source_id,
            &row.canonical_url,
            &row.publisher,
            &row.terms_url,
            &row.health_body_canary,
            &row.licence,
            &row.confidentiality_predicates,
            is_private_or_nonfederal_source(&row.source_id, &row.canonical_url, &row.publisher),
            allow_empty_url,
            &mut seen_ids,
        )?;
    }

    let jcs = to_jcs_bytes(&parsed, DATA_CONTRACT_BUDGET).map_err(|e| {
        DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "roster_canonicalize_failed",
            format!("cannot canonicalize mirror roster: {e}"),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        )
    })?;
    let digest = blake3_domain_digest("fquarry.registry.fmt_datasrc_1.mirror.v1", &jcs);
    Ok((parsed, digest))
}

/// Strictly decode and validate `registries/sources.toml` (`FMT-DATASRC-1`, BD-019.02).
pub fn decode_sources_registry_strict(
    toml_str: &str,
) -> Result<(SourcesRegistryFile, WireDigest), DataContractError> {
    let parsed: SourcesRegistryFile = toml::from_str(toml_str).map_err(|err| {
        DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "strict_sources_toml_decode_failed",
            format!("strict FMT-DATASRC-1 sources.toml decode failed (unknown field, custom count floor, or differencing switch refused): {err}"),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        )
    })?;
    if parsed.schema_version != FMT_DATASRC_1 {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "unsupported_schema_version",
            format!(
                "expected schema_version `{FMT_DATASRC_1}`, found `{}`",
                parsed.schema_version
            ),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        ));
    }

    let mut seen_ids = BTreeSet::new();
    for row in &parsed.sources {
        let nonfederal = row.private_or_nonfederal_work
            || is_private_or_nonfederal_source(&row.source_id, &row.canonical_url, &row.publisher);
        validate_source_id_and_tier(
            &row.source_id,
            &row.canonical_url,
            &row.publisher,
            &row.terms_url,
            &row.health_body_canary,
            &row.licence,
            &row.confidentiality_predicates,
            nonfederal,
            false,
            &mut seen_ids,
        )?;
        if let Some(ref terms_sha) = row.terms_sha256
            && !is_valid_non_zero_64_hex(terms_sha)
        {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "invalid_terms_sha256",
                format!(
                    "source `{}` terms_sha256 `{terms_sha}` must be a non-zero 64-char lowercase hex digest",
                    row.source_id
                ),
                format!("fquarry data license-check --source {}", row.source_id),
                None,
            ));
        }
        // Enforce E791 NJ AG complaint isolation rule even inside federal merger display groups.
        if row.mor_case_refs.iter().any(|r| r == "E791")
            && !matches!(
                row.licence,
                LicenceTier::T3IsolatedOrFactsOnly {
                    boundary: IsolationBoundary::FactsOnlyNoRawExport,
                    ..
                }
            )
        {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "e791_nj_ag_must_be_t3",
                format!(
                    "source `{}` (E791 NJ AG complaint) must remain T3IsolatedOrFactsOnly(FactsOnlyNoRawExport) despite federal documents in its display group",
                    row.source_id
                ),
                "fquarry data export --corpus mvc-0 --mode derived-claims-only",
                None,
            ));
        }
    }

    // Validate any adopted snapshot records against the curated source catalog,
    // non-zero digests, App. E.1 rules, and ConfidentialityPredicateSet invariants.
    let catalog_by_id: BTreeMap<&str, &SourceCatalogRow> = parsed
        .sources
        .iter()
        .map(|row| (row.source_id.as_str(), row))
        .collect();
    let mut seen_snapshot_ids = BTreeSet::new();
    for snap in &parsed.admitted_snapshots {
        if snap.licence.is_banned() {
            return Err(DataContractError::new(
                FQUARRY_REF_251,
                7,
                "G-DATA-LIC",
                "banned_adopted_snapshot",
                format!(
                    "adopted snapshot `{}` carries T4Banned licence",
                    snap.source_id
                ),
                format!(
                    "fquarry data license-check --source {} --show-clean-alternative",
                    snap.source_id
                ),
                None,
            ));
        }
        let Some(catalog_row) = catalog_by_id.get(snap.source_id.as_str()) else {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "unknown_snapshot_source_id",
                format!(
                    "adopted snapshot `{}` references unregistered source_id absent from sources catalog",
                    snap.source_id
                ),
                "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                None,
            ));
        };
        if catalog_row.licence.is_banned() {
            return Err(DataContractError::new(
                FQUARRY_REF_251,
                7,
                "G-DATA-LIC",
                "banned_catalog_snapshot",
                format!(
                    "adopted snapshot `{}` references T4Banned catalog source",
                    snap.source_id
                ),
                format!(
                    "fquarry data license-check --source {} --show-clean-alternative",
                    snap.source_id
                ),
                catalog_row.clean_alternative.clone(),
            ));
        }
        if snap.licence.key() != catalog_row.licence.key() {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "snapshot_tier_mismatch",
                format!(
                    "adopted snapshot `{}` tier {:?} does not match catalog tier {:?} (App. E.1 rule 1)",
                    snap.source_id,
                    snap.licence.key(),
                    catalog_row.licence.key()
                ),
                format!("fquarry data license-check --source {}", snap.source_id),
                None,
            ));
        }
        if snap.vintage_tag.trim().is_empty() {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "empty_snapshot_vintage",
                format!(
                    "adopted snapshot `{}` requires non-empty vintage_tag",
                    snap.source_id
                ),
                "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                None,
            ));
        }
        if snap.content_sha256 == [0u8; 32] || snap.terms_sha256 == [0u8; 32] {
            return Err(DataContractError::new(
                FQUARRY_REF_253,
                7,
                "G-DATA-LIC",
                "zero_snapshot_digest",
                format!(
                    "adopted snapshot `{}` vintage `{}` carries an all-zero content_sha256 or terms_sha256",
                    snap.source_id, snap.vintage_tag
                ),
                format!("fquarry data license-check --source {}", snap.source_id),
                None,
            ));
        }
        let nonfederal = catalog_row.private_or_nonfederal_work
            || is_private_or_nonfederal_source(
                &snap.source_id,
                &snap.canonical_url,
                &snap.publisher,
            );
        if matches!(snap.licence, LicenceTier::T1PublicDomain) && nonfederal {
            return Err(DataContractError::new(
                FQUARRY_REF_264,
                7,
                "G-DATA-LIC",
                "t1_inferred_for_nonfederal_or_private_snapshot",
                format!(
                    "adopted snapshot `{}` ({}) is a private filer exhibit or non-federal work and cannot carry T1PublicDomain",
                    snap.source_id, snap.canonical_url
                ),
                format!("fquarry data license-check --source {}", snap.source_id),
                None,
            ));
        }
        if extract_url_host(&snap.canonical_url).is_none()
            || extract_url_host(&snap.terms_url).is_none()
            || snap.publisher.trim().is_empty()
            || snap.health_body_canary.trim().is_empty()
        {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "invalid_snapshot_metadata",
                format!(
                    "adopted snapshot `{}` requires valid http(s) canonical_url/terms_url and non-empty publisher/canary",
                    snap.source_id
                ),
                format!("fquarry data license-check --source {}", snap.source_id),
                None,
            ));
        }
        snap.confidentiality.validate()?;
        if !seen_snapshot_ids.insert((snap.source_id.clone(), snap.vintage_tag.clone())) {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "duplicate_adopted_snapshot",
                format!(
                    "duplicate admitted snapshot for source `{}` vintage `{}`",
                    snap.source_id, snap.vintage_tag
                ),
                "fquarry data license-check --corpus mvc-0 --check-joint-diff",
                None,
            ));
        }
    }

    let jcs = to_jcs_bytes(&parsed, DATA_CONTRACT_BUDGET).map_err(|e| {
        DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "sources_canonicalize_failed",
            format!("cannot canonicalize sources registry: {e}"),
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        )
    })?;
    let digest = blake3_domain_digest("fquarry.registry.fmt_datasrc_1.sources.v1", &jcs);
    Ok((parsed, digest))
}

#[allow(clippy::too_many_arguments)]
fn validate_source_id_and_tier(
    source_id: &str,
    canonical_url: &str,
    publisher: &str,
    terms_url: &str,
    health_body_canary: &str,
    licence: &LicenceTier,
    conf_tags: &[String],
    private_or_nonfederal: bool,
    allow_empty_canonical_url: bool,
    seen_ids: &mut BTreeSet<String>,
) -> Result<(), DataContractError> {
    if source_id.trim().is_empty()
        || source_id
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "invalid_source_id",
            "source_id must be non-empty without whitespace or control characters",
            "fquarry data license-check --corpus mvc-0 --check-joint-diff",
            None,
        ));
    }
    if !seen_ids.insert(source_id.to_owned()) {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "duplicate_source_id",
            format!(
                "App. E.1 rule (1) violation: duplicate source_id `{source_id}` (one source_id, one LicenceTier)"
            ),
            format!("fquarry data license-check --source {source_id}"),
            None,
        ));
    }
    if publisher.trim().is_empty()
        || terms_url.trim().is_empty()
        || health_body_canary.trim().is_empty()
    {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "missing_source_metadata",
            format!(
                "source `{source_id}` requires non-empty publisher, terms_url, and health_body_canary"
            ),
            format!("fquarry data license-check --source {source_id}"),
            None,
        ));
    }
    if extract_url_host(terms_url).is_none() {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "invalid_terms_url",
            format!("source `{source_id}` terms_url `{terms_url}` must be a valid http(s) URL"),
            format!("fquarry data license-check --source {source_id}"),
            None,
        ));
    }
    if (!allow_empty_canonical_url || !canonical_url.is_empty())
        && extract_url_host(canonical_url).is_none()
    {
        return Err(DataContractError::new(
            FQUARRY_REF_252,
            7,
            "G-DATA-CONF",
            "invalid_canonical_url",
            format!(
                "source `{source_id}` canonical_url `{canonical_url}` must be a valid http(s) URL"
            ),
            format!("fquarry data license-check --source {source_id}"),
            None,
        ));
    }

    // App. E.1 rule (2): T1PublicDomain is NEVER inferred from `.gov` for private SEC filer
    // exhibits or non-federal state records (P04-C06).
    if matches!(licence, LicenceTier::T1PublicDomain) && private_or_nonfederal {
        return Err(DataContractError::new(
            FQUARRY_REF_264,
            7,
            "G-DATA-LIC",
            "t1_inferred_for_nonfederal_or_private_work",
            format!(
                "source `{source_id}` ({canonical_url}) is a private filer exhibit or non-federal work and cannot be assigned T1PublicDomain (App. E.1 rule 2, P04-C06)"
            ),
            format!("fquarry data license-check --source {source_id}"),
            None,
        ));
    }

    for tag in conf_tags {
        if !ALLOWED_CONFIDENTIALITY_TAGS.contains(&tag.as_str()) {
            return Err(DataContractError::new(
                FQUARRY_REF_252,
                7,
                "G-DATA-CONF",
                "unknown_confidentiality_predicate",
                format!("source `{source_id}` carries unknown confidentiality predicate `{tag}`"),
                format!("fquarry data license-check --source {source_id}"),
                None,
            ));
        }
    }

    Ok(())
}

/// Extract the exact lowercase ASCII host from an `http://` or `https://` URL.
/// Returns `None` for non-http(s) schemes, empty hosts, or strings containing whitespace/controls.
pub fn extract_url_host(url: &str) -> Option<String> {
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() {
        return None;
    }
    let host_port = authority.rsplit('@').next()?;
    let host = if host_port.starts_with('[') {
        host_port.split(']').next()?.trim_start_matches('[')
    } else {
        host_port.split(':').next()?
    };
    let normalized = host.trim_end_matches('.').to_ascii_lowercase();
    if normalized.is_empty()
        || !normalized
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.' || b == b':')
    {
        return None;
    }
    Some(normalized)
}

fn host_matches_domain(host: Option<&str>, domain: &str) -> bool {
    match host {
        Some(h) => {
            h == domain
                || (h.len() > domain.len()
                    && h.ends_with(domain)
                    && h.as_bytes()[h.len() - domain.len() - 1] == b'.')
        }
        None => false,
    }
}

/// Detect private SEC filer exhibits and non-federal state works that must NEVER be assigned
/// `T1PublicDomain` even when hosted on `.gov` domains (App. E.1 rule (2), P04-C06, E791).
pub fn is_private_or_nonfederal_source(
    source_id: &str,
    canonical_url: &str,
    publisher: &str,
) -> bool {
    let id_l = source_id.to_ascii_lowercase();
    let pub_l = publisher.to_ascii_lowercase();
    let host = extract_url_host(canonical_url);

    // Federal CFR regulation text hosted directly on exact host `ecfr.gov` / `www.ecfr.gov`
    // is a U.S. federal government work (17 U.S.C. §105), NOT a private filer exhibit.
    // Query-string or source_id substrings (`?ref=ecfr.gov`, `.rule_`) NEVER grant this exemption.
    if matches!(host.as_deref(), Some("ecfr.gov" | "www.ecfr.gov")) {
        return false;
    }

    // Any host on `sec.gov` / `*.sec.gov` (including `data.sec.gov`, `www.sec.gov`, `efts.sec.gov`)
    // or any `sec.edgar*` / `sec.exhibit*` source is treated fail-closed as private filer material.
    let is_sec_private = id_l.starts_with("sec.edgar")
        || id_l.contains("sec.exhibit")
        || host_matches_domain(host.as_deref(), "sec.gov");

    // State AG complaints (e.g. NJ AG E791) or copyrighted reports without open licence.
    let is_nj_ag = id_l.contains("nj_ag")
        || id_l.contains("nj.ag")
        || id_l.contains("nj_asphalt")
        || pub_l.contains("new jersey")
        || pub_l.contains("nj attorney general")
        || host_matches_domain(host.as_deref(), "naag.org");
    let is_copyrighted_report = id_l.contains("cgs_ms52")
        || id_l == "ca.cgs"
        || id_l.contains("toarc")
        || id_l.contains("bc_potential")
        || id_l.contains("bc.potential");

    is_sec_private || is_nj_ag || is_copyrighted_report
}
