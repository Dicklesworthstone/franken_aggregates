//! Strict `FMT-DATASRC-1` roster schema, App. E.1 abbreviated URL expansion, and freeze validation.
//!
//! `registries/m0_week1_mirror.toml` is written in this exact `FMT-DATASRC-1` byte format.
//! BD-019.02's strict decoder in `fquarry-core::data_contract` decodes the same frozen file
//! unchanged (shared golden fixture).

use crate::cas::MirrorCas;
use crate::types::{
    Digest, EndpointStatus, LicenceTier, MirrorError, MirrorFailure, RefusalCode, SnapshotLane,
};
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
    /// Present in a roster that corrects an earlier one. The first roster has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<RosterRevision>,
    pub sources: Vec<RosterEntry>,
}

/// What a corrected roster says about the one before it, which stays as it was frozen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterRevision {
    pub predecessor_sha256: Digest,
    pub reason: String,
    /// Addresses that App. E of the plan gives word for word, for sources that the earlier roster does not have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan_urls: Vec<String>,
    /// The other addresses the earlier roster does not have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_urls: Vec<NewUrl>,
}

/// An address and the captured page that links to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewUrl {
    pub url: String,
    /// The `canonical_url` of a source of the earlier roster, or of a new source whose address stands before this one.
    pub index_url: String,
    /// The receipt of that source's capture.
    pub index_receipt: Digest,
}

/// The sources a revision touches, by `source_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterChanges {
    pub changed: Vec<String>,
    pub added: Vec<String>,
    pub unchanged: usize,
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

impl RosterEntry {
    /// What a failed attempt on this entry names as its address. An entry without one names the page that should lead
    /// to it. Where an archived copy was not needed, the original answered, so the attempt names the original.
    pub fn address_of_failed_attempt(&self, reason: MirrorFailure) -> String {
        if reason == MirrorFailure::OriginalAvailable
            && let Some(original) = &self.archive_for_url
        {
            return original.clone();
        }
        if !self.canonical_url.trim().is_empty() {
            return self.canonical_url.clone();
        }
        let index = self.resolution_index_url.clone();
        index.unwrap_or_else(|| format!("unresolved:{}", self.source_id))
    }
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
    /// What a revision changes, once it was compared with the roster it names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<RosterChanges>,
    /// True once every new address was found as a link in its captured page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_urls_checked: Option<bool>,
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
        // The first frozen roster names a notice as the terms of its BLS sources and stays as it is. A revision may not.
        if self.revision.is_some() {
            let is_notice = |url: &str| {
                self.sources
                    .iter()
                    .any(|e| e.dialect_id.contains("_notice_") && e.canonical_url == url)
            };
            if let Some(entry) = self.sources.iter().find(|entry| {
                entry.expected_status != EndpointStatus::Unavailable && is_notice(&entry.terms_url)
            }) {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!(
                        "source '{}': terms_url '{}' is a notice and not the publisher's terms",
                        entry.source_id, entry.terms_url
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
            changes: None,
            new_urls_checked: None,
        }
    }
}

/// Every address an entry carries.
fn addresses(entry: &RosterEntry) -> impl Iterator<Item = &str> {
    [
        Some(entry.canonical_url.as_str()),
        Some(entry.terms_url.as_str()),
        entry.archive_for_url.as_deref(),
        entry.resolution_index_url.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|address| !address.is_empty())
}

/// Whether `new` asks the BLS API for one series: the address `base` of the API and a series id, as in
/// `…/timeseries/data/WPU1321`. On any other site, a name added to an address would be a guess.
fn names_bls_series(base: &RosterEntry, new: &RosterEntry) -> bool {
    [base, new]
        .iter()
        .all(|entry| entry.dialect_id == "bls_api_json_v1")
        && base.canonical_url.ends_with('/')
        && new
            .canonical_url
            .strip_prefix(&base.canonical_url)
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric()))
}

/// Whether `new` asks for the rows of what `base` describes: of a layer of a map server (`…/FeatureServer/0/query?…`)
/// or of a data set of a Socrata portal (`…/resource/ID.json?…` for `…/api/views/ID.json`). The server forms that
/// address from the address of the description, so it is no guess. The query has to name its columns one by one: then
/// the list says what was asked for, and a column with personal data is never captured by accident. It asks for every
/// row: `where=1%3D1` at a map server, and at a portal, which gives 1,000 rows if nobody asks for more, a number. Any
/// other parameter could leave out rows without a word, so only those that cannot are allowed, each once.
fn asks_for_rows_of(base: &RosterEntry, new: &RosterEntry) -> bool {
    let described = base.canonical_url.as_str();
    let Some((address, query)) = new.canonical_url.split_once('?') else {
        return false;
    };
    let given = |name: &str| {
        let mut all = query.split('&').filter_map(|part| part.split_once('='));
        all.find(|part| part.0 == name).map(|part| part.1)
    };
    let asks_only = |allowed: &[&str]| {
        let mut seen = BTreeSet::new();
        query.split('&').all(|part| {
            let (name, _) = part.split_once('=').unwrap_or((part, ""));
            allowed.contains(&name) && seen.insert(name)
        })
    };
    // "Every column" can be written as `*`, `%2A` or `:*`, so a column has to be a plain name.
    let is_column = |own: &str| {
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
        !own.is_empty() && own.bytes().all(plain)
    };
    let names_columns = |name: &str| given(name).is_some_and(|all| all.split(',').all(is_column));
    let is_layer = described.rsplit_once('/').is_some_and(|(server, layer)| {
        (server.ends_with("/FeatureServer") || server.ends_with("/MapServer"))
            && !layer.is_empty()
            && layer.bytes().all(|byte| byte.is_ascii_digit())
    });
    let of_layer = is_layer
        && address.strip_prefix(described) == Some("/query")
        && asks_only(&[
            "where",
            "outFields",
            "returnGeometry",
            "orderByFields",
            "resultType",
            "f",
        ])
        && given("where") == Some("1%3D1")
        && names_columns("outFields")
        && given("f") == Some("json");
    let of_data_set = described.contains("/api/views/")
        && address == described.replacen("/api/views/", "/resource/", 1)
        && asks_only(&["$select", "$order", "$limit"])
        && names_columns("$select")
        && given("$limit").is_some_and(|rows| rows.parse::<u32>().is_ok());
    of_layer || of_data_set
}

impl FrozenRoster {
    /// Check that this roster revises `before` and rewrites none of its history. It names `before` by digest and was
    /// frozen later. Every earlier source keeps its place, publisher, licence, group, dialect and lane, and a
    /// discontinued series stays exactly as it is. An address is either known from `before`, one series of the BLS API
    /// that `before` has, the rows of what the same source described in `before`, or listed with the captured page it
    /// was read from. An added source may also have an address that the revision lists as one of App. E.
    pub fn check_revises(&self, before: &FrozenRoster) -> Result<RosterChanges, MirrorError> {
        let refuse = |detail: String| {
            MirrorError::new(
                RefusalCode::UsageError,
                format!("not a revision of roster {}: {detail}", before.raw_digest),
            )
        };
        let (new, old) = (&self.roster, &before.roster);
        let Some(revision) = &new.revision else {
            return Err(refuse("it names no predecessor".into()));
        };
        if revision.predecessor_sha256 != before.raw_digest {
            return Err(refuse(format!(
                "its predecessor is {}",
                revision.predecessor_sha256
            )));
        }
        if (&new.roster_id, &new.milestone) != (&old.roster_id, &old.milestone) {
            return Err(refuse("it changes roster_id or milestone".into()));
        }
        let comparable = |time: &str| time.len() == 20 && time.ends_with('Z');
        if !comparable(&new.frozen_at_utc)
            || !comparable(&old.frozen_at_utc)
            || new.frozen_at_utc <= old.frozen_at_utc
        {
            return Err(refuse(format!(
                "frozen_at_utc '{}' is not later than '{}'",
                new.frozen_at_utc, old.frozen_at_utc
            )));
        }

        let mut known: BTreeSet<&str> = old.sources.iter().flat_map(addresses).collect();
        for listed in &revision.new_urls {
            let index = listed.index_url.as_str();
            let is_source = |roster: &MirrorRoster| {
                let mut sources = roster.sources.iter();
                sources.any(|e| e.canonical_url == index)
            };
            // A page read from a captured page may link to the next address, once it is a captured source itself.
            if !is_source(old) && !(known.contains(index) && is_source(new)) {
                return Err(refuse(format!(
                    "'{}' was read from '{index}', which is no source of that roster and no page listed before it",
                    listed.url
                )));
            }
            known.insert(&listed.url);
        }

        let mut changes = RosterChanges::default();
        for (place, earlier) in old.sources.iter().enumerate() {
            let id = &earlier.source_id;
            let Some(entry) = new.sources.get(place).filter(|e| e.source_id == *id) else {
                return Err(refuse(format!("source '{id}' is not in its place")));
            };
            if entry == earlier {
                changes.unchanged += 1;
                continue;
            }
            if earlier.resolution_mode == ResolutionMode::DiscontinuedSeries {
                return Err(refuse(format!(
                    "source '{id}' is discontinued and stays as it is"
                )));
            }
            for (field, same) in [
                ("publisher", entry.publisher == earlier.publisher),
                ("licence", entry.licence == earlier.licence),
                (
                    "priority_group",
                    entry.priority_group == earlier.priority_group,
                ),
                ("dialect_id", entry.dialect_id == earlier.dialect_id),
                (
                    "snapshot_lane",
                    entry.snapshot_lane == earlier.snapshot_lane,
                ),
            ] {
                if !same {
                    return Err(refuse(format!("source '{id}' changes its {field}")));
                }
            }
            changes.changed.push(id.clone());
        }
        for entry in new.sources.iter().skip(old.sources.len()) {
            changes.added.push(entry.source_id.clone());
        }
        for (place, entry) in new.sources.iter().enumerate() {
            let is_added = place >= old.sources.len();
            for address in addresses(entry) {
                let is_series = address == entry.canonical_url
                    && old.sources.iter().any(|base| names_bls_series(base, entry));
                let is_rows = address == entry.canonical_url
                    && old
                        .sources
                        .get(place)
                        .is_some_and(|base| asks_for_rows_of(base, entry));
                let in_plan = is_added && revision.plan_urls.iter().any(|url| url == address);
                if !is_series && !is_rows && !in_plan && !known.contains(address) {
                    return Err(refuse(format!(
                        "source '{}' has the address '{address}' and no page it was read from",
                        entry.source_id
                    )));
                }
            }
        }
        Ok(changes)
    }

    /// Check in the store that every new address stands as a link in the page it is said to be read from.
    pub fn check_new_urls(&self, cas: &MirrorCas) -> Result<(), MirrorError> {
        let listed = self.roster.revision.iter().flat_map(|r| &r.new_urls);
        for new in listed {
            let refuse = |detail: &str| {
                MirrorError::new(
                    RefusalCode::CasIntegrityFailed,
                    format!("address '{}': {detail} '{}'", new.url, new.index_url),
                )
            };
            let index = self
                .roster
                .sources
                .iter()
                .find(|entry| entry.canonical_url == new.index_url)
                .ok_or_else(|| refuse("the roster has no source for"))?;
            let receipt =
                cas.load_mirror_receipt_by_digest(&index.source_id, &new.index_receipt)?;
            let page = receipt
                .admitted_snapshot()
                .filter(|page| page.retrieved_url == new.index_url)
                .ok_or_else(|| refuse("its receipt admitted no copy of"))?;
            let bytes = cas.read_verified(&page.cas_uri, &Digest(page.content_sha256))?;
            let text = String::from_utf8_lossy(&bytes);
            // A page names another page of its own host from the root, and one below its own folder from there.
            let origin = |url: &str| url.splitn(4, '/').take(3).collect::<Vec<_>>().join("/");
            let own_host = origin(&new.url) == origin(&new.index_url);
            let from_root = new.url[origin(&new.url).len()..].to_owned();
            let page_path = new.index_url.split(['?', '#']).next().unwrap_or_default();
            let folder = page_path.rfind('/').map_or("", |end| &page_path[..=end]);
            let from_folder = new.url.strip_prefix(folder).unwrap_or_default();
            let is_link = |target: &str| {
                ['"', '\'']
                    .iter()
                    .any(|quote| text.contains(&format!("{quote}{target}{quote}")))
            };
            let is_local_link = (from_root.len() > 1 && is_link(&from_root))
                || (!from_folder.is_empty() && is_link(from_folder));
            if !is_link(&new.url) && !(own_host && is_local_link) {
                return Err(refuse("no link to it in the captured copy of"));
            }
        }
        Ok(())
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
