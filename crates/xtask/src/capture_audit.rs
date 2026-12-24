//! Judges one recorded run of the mirror against the frozen roster (GATE-DATA-02, BD-018).
//!
//! The evidence is what `tests/e2e/lib/capture_evidence.py` exported on the mirror host: the run manifest, its
//! receipts, the terms receipts, the report of the mirror's own audit, and for every admitted file its size and
//! SHA-256, both worked out from the stored bytes. A document with any other field is refused, so no captured byte
//! can travel along. The types are this module's own and not those of `fquarry-mirror`, whose run is under judgement.
//!
//! No claim:
//! - This module never sees a captured file. That the sizes and digests are those of the stored files is what the
//!   export measured.
//! - The receipts of canary and schema are digests that only a reader of the files can work out. The mirror's audit
//!   did; here its report has to agree with the receipts.
//! - All times come from the mirror host's clock. They order the attempts of a run and prove no date.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::from_strict_json;
use fquarry_wire::corpus::sha256_wire_digest;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::canonical::XTASK_CANONICAL_BUDGET;

pub const RUN_SCHEMA: &str = "fquarry.mirror_run.v1";

/// Why a capture does not pass. `because` starts with the name of the broken rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub because: String,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.because)
    }
}

type Result<T, E = Refusal> = std::result::Result<T, E>;

/// Attempts or answers are missing, or too many.
fn coverage(because: impl Into<String>) -> Refusal {
    refusal("FQUARRY-REF-233", because)
}

/// Something is not what a digest, a size or an address says it is.
fn mismatch(because: impl Into<String>) -> Refusal {
    refusal("FQUARRY-REF-267", because)
}

/// A document that does not have its form, or a receipt that contradicts itself.
fn invalid(because: impl Into<String>) -> Refusal {
    refusal("FQUARRY-REF-491", because)
}

fn refusal(code: &'static str, because: impl Into<String>) -> Refusal {
    let because = because.into();
    Refusal { code, because }
}

/// The exported documents, as stored.
#[derive(Clone, Debug)]
pub struct Evidence {
    /// The roster file under test.
    pub roster: Vec<u8>,
    pub run: Vec<u8>,
    /// One receipt each, in the order of the run.
    pub receipts: Vec<Vec<u8>>,
    pub blobs: Vec<u8>,
    pub terms: Vec<u8>,
    pub audit: Vec<u8>,
}

/// The fields of the roster that decide what a receipt must say. `fquarry-mirror` reads all of them.
#[derive(Deserialize)]
struct Roster {
    sources: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    source_id: String,
    canonical_url: String,
    terms_url: String,
    expected_status: Status,
    archive_for_url: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Status {
    Live,
    ArchivedSubstitute,
    Unavailable,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    schema: String,
    sequence: u64,
    previous: Option<WireDigest>,
    span: Span,
    receipts: Vec<Named>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Span {
    Run {
        roster_digest: WireDigest,
        started_utc: i64,
        ended_utc: i64,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Named {
    source_id: String,
    receipt: WireDigest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    source_id: String,
    requested_url: String,
    attempted_utc: i64,
    http_status: Option<u16>,
    outcome: Outcome,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Outcome {
    Live(Snapshot),
    ArchivedSubstitute {
        original_failure: Failure,
        archive: Snapshot,
    },
    Unavailable {
        reason: Failure,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Failure {
    NotFound,
    Blocked,
    TooLarge,
    SoftError,
    Timeout,
    OtherStatus(u16),
    TermsUnverified,
    OriginalAvailable,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub retrieved_url: String,
    pub retrieved_utc: i64,
    pub raw_bytes: u64,
    pub content_sha256: WireDigest,
    pub terms_sha256: WireDigest,
    pub cas_uri: String,
    pub canary_receipt: WireDigest,
    pub schema_receipt: WireDigest,
}

/// What the export measured of a stored file.
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Blob {
    bytes: u64,
    sha256: WireDigest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Terms {
    source_id: String,
    terms_url: String,
    captured_utc: i64,
    http_status: u16,
    raw_bytes: u64,
    terms_sha256: WireDigest,
    cas_uri: String,
}

/// What the mirror's audit has to state. Attempts and usable vintages are figures of their own, so a report with one
/// figure for both does not decode.
#[derive(Deserialize)]
struct AuditReport {
    verdict: String,
    roster_digest_observed: WireDigest,
    attempt_coverage_numerator: usize,
    attempt_coverage_denominator: usize,
    usable_vintage_numerator: usize,
    usable_vintage_denominator: usize,
    live_count: usize,
    archived_substitute_count: usize,
    unavailable_count: usize,
    admitted_reverified_count: usize,
    pending_targets: Vec<String>,
    findings: Vec<Value>,
}

/// One entry of the roster with what its attempt gave.
#[derive(Clone, Debug)]
pub struct Endpoint {
    pub source_id: String,
    pub receipt: WireDigest,
    pub http_status: Option<u16>,
    pub outcome: Outcome,
}

/// A run whose every receipt is sound. [`Capture::pass`] says whether the run is also complete.
#[derive(Clone, Debug)]
pub struct Capture {
    pub roster_digest: WireDigest,
    pub run_digest: WireDigest,
    pub sequence: u64,
    /// In the order of the roster.
    pub endpoints: Vec<Endpoint>,
    /// The entries of the roster without a receipt.
    pub missing: Vec<String>,
    /// Whether the export lists a file or terms that no receipt admitted.
    pub unclaimed_files: bool,
}

/// How many entries of the roster were attempted, and for how many of them a usable file came back. The two figures
/// are never merged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub entries: usize,
    pub attempted: usize,
    pub usable: usize,
}

fn decode<T: DeserializeOwned>(raw: &[u8], because: &str) -> Result<T> {
    from_strict_json(raw, XTASK_CANONICAL_BUDGET)
        .map(|(value, _)| value)
        .map_err(|_| invalid(because))
}

impl Endpoint {
    #[must_use]
    pub fn status(&self) -> Status {
        match self.outcome {
            Outcome::Live(_) => Status::Live,
            Outcome::ArchivedSubstitute { .. } => Status::ArchivedSubstitute,
            Outcome::Unavailable { .. } => Status::Unavailable,
        }
    }

    /// The admitted file. An `Unavailable` attempt has none.
    #[must_use]
    pub fn admitted(&self) -> Option<&Snapshot> {
        match &self.outcome {
            Outcome::Live(snapshot)
            | Outcome::ArchivedSubstitute {
                archive: snapshot, ..
            } => Some(snapshot),
            Outcome::Unavailable { .. } => None,
        }
    }

    /// Status, receipt and digests, without any address or time. An endpoint without a file is held: nothing may be
    /// taken in its place.
    #[must_use]
    pub fn row(&self) -> Value {
        let mut row = json!({
            "status": self.status(),
            "http": self.http_status,
            "receipt": self.receipt,
        });
        match &self.outcome {
            Outcome::Live(_) => {}
            Outcome::ArchivedSubstitute {
                original_failure, ..
            } => row["original_failure"] = json!(original_failure),
            Outcome::Unavailable { reason } => {
                row["reason"] = json!(reason);
                row["lane"] = json!("held");
            }
        }
        if let Some(snapshot) = self.admitted() {
            row["bytes"] = json!(snapshot.raw_bytes);
            row["content"] = json!(snapshot.content_sha256);
            row["terms"] = json!(snapshot.terms_sha256);
            row["canary"] = json!(snapshot.canary_receipt);
            row["schema"] = json!(snapshot.schema_receipt);
        }
        row
    }
}

/// The HTTP status that an attempt with this reason can have.
fn status_fits(reason: Failure, http_status: Option<u16>) -> bool {
    match reason {
        // An address that was never resolved is not found either, and no request was made for it.
        Failure::NotFound => matches!(http_status, None | Some(404)),
        Failure::Blocked => http_status == Some(403),
        Failure::SoftError | Failure::TooLarge => http_status == Some(200),
        Failure::Timeout | Failure::TermsUnverified => http_status.is_none(),
        Failure::OtherStatus(status) => status != 200 && http_status == Some(status),
        // Only an archive substitute can fail because its original works.
        Failure::OriginalAvailable => false,
    }
}

impl Evidence {
    /// Check every receipt of the run against the roster, the stored files and the terms. `frozen` is the digest of
    /// the roster that was written down before the first attempt. A roster entry without a receipt is only noted.
    pub fn judge(&self, frozen: &WireDigest) -> Result<Capture> {
        let run: Run = decode(&self.run, "not_a_run")?;
        let Span::Run {
            roster_digest,
            started_utc,
            ended_utc,
        } = run.span;
        // The first run of a mirror has no predecessor, and every other one names it.
        if run.schema != RUN_SCHEMA || (run.sequence == 1) != run.previous.is_none() {
            return Err(invalid("not_a_run"));
        }
        if sha256_wire_digest(&self.roster) != *frozen || roster_digest != *frozen {
            return Err(mismatch("roster_is_not_the_frozen_one"));
        }
        let roster: Roster = std::str::from_utf8(&self.roster)
            .ok()
            .and_then(|text| toml::from_str(text).ok())
            .ok_or_else(|| invalid("not_a_roster"))?;
        let blobs: BTreeMap<WireDigest, Blob> = decode(&self.blobs, "not_only_digests")?;
        let terms: BTreeMap<String, Terms> = decode(&self.terms, "not_terms_receipts")?;

        let listed: BTreeSet<&str> = roster
            .sources
            .iter()
            .map(|entry| entry.source_id.as_str())
            .collect();
        let mut attempts = BTreeMap::new();
        if run.receipts.len() != self.receipts.len() {
            return Err(coverage("receipts_are_not_those_of_the_run"));
        }
        for (named, raw) in run.receipts.into_iter().zip(&self.receipts) {
            let id = named.source_id;
            if !listed.contains(id.as_str()) {
                return Err(coverage(format!("not_on_the_roster: {id}")));
            }
            if sha256_wire_digest(raw) != named.receipt {
                return Err(mismatch(format!("not_the_receipt_of_the_run: {id}")));
            }
            let receipt: Receipt = decode(raw, &format!("not_a_receipt: {id}"))?;
            if receipt.source_id != id {
                return Err(mismatch(format!("not_the_receipt_of_the_run: {id}")));
            }
            if !(started_utc..=ended_utc).contains(&receipt.attempted_utc) {
                return Err(coverage(format!("attempt_outside_the_run: {id}")));
            }
            if attempts
                .insert(id.clone(), (named.receipt, receipt))
                .is_some()
            {
                return Err(coverage(format!("second_receipt: {id}")));
            }
        }

        let (mut endpoints, mut missing) = (Vec::new(), Vec::new());
        for entry in &roster.sources {
            let Some((digest, receipt)) = attempts.remove(&entry.source_id) else {
                missing.push(entry.source_id.clone());
                continue;
            };
            check_attempt(entry, &receipt, &blobs, &terms)?;
            endpoints.push(Endpoint {
                source_id: receipt.source_id,
                receipt: digest,
                http_status: receipt.http_status,
                outcome: receipt.outcome,
            });
        }

        let admitted = || endpoints.iter().filter_map(Endpoint::admitted);
        let files: BTreeSet<&WireDigest> = admitted()
            .flat_map(|snapshot| [&snapshot.content_sha256, &snapshot.terms_sha256])
            .collect();
        let unclaimed_files = files.len() != blobs.len() || terms.len() != admitted().count();
        Ok(Capture {
            roster_digest,
            run_digest: sha256_wire_digest(&self.run),
            sequence: run.sequence,
            endpoints,
            missing,
            unclaimed_files,
        })
    }
}

fn check_attempt(
    entry: &Entry,
    receipt: &Receipt,
    blobs: &BTreeMap<WireDigest, Blob>,
    terms: &BTreeMap<String, Terms>,
) -> Result<()> {
    let id = &entry.source_id;
    let archives = entry.expected_status == Status::ArchivedSubstitute;
    let (snapshot, asked) = match &receipt.outcome {
        Outcome::Unavailable { reason } => {
            return if status_fits(*reason, receipt.http_status) {
                Ok(())
            } else {
                Err(invalid(format!("status_contradicts_the_reason: {id}")))
            };
        }
        Outcome::Live(snapshot) if !archives => (snapshot, Some(entry.canonical_url.as_str())),
        Outcome::ArchivedSubstitute {
            original_failure,
            archive,
        } if archives
            && !matches!(
                original_failure,
                Failure::OriginalAvailable | Failure::TermsUnverified | Failure::OtherStatus(200)
            ) =>
        {
            (archive, entry.archive_for_url.as_deref())
        }
        _ => {
            return Err(invalid(format!(
                "outcome_does_not_fit_the_roster_entry: {id}"
            )));
        }
    };
    if receipt.http_status != Some(200) {
        return Err(invalid(format!("status_contradicts_the_reason: {id}")));
    }
    if asked != Some(receipt.requested_url.as_str())
        || snapshot.retrieved_url != entry.canonical_url
    {
        return Err(mismatch(format!("another_address: {id}")));
    }
    let stored = |digest: &WireDigest, bytes: u64, uri: &str| {
        uri == format!("cas://sha256/{digest}")
            && blobs
                .get(digest)
                .is_some_and(|blob| blob.sha256 == *digest && blob.bytes == bytes)
    };
    if !stored(
        &snapshot.content_sha256,
        snapshot.raw_bytes,
        &snapshot.cas_uri,
    ) {
        return Err(mismatch(format!("content_differs: {id}")));
    }
    let page = terms
        .get(id)
        .filter(|page| page.source_id == *id && page.http_status == 200)
        .filter(|page| page.terms_url == entry.terms_url)
        .filter(|page| page.terms_sha256 == snapshot.terms_sha256)
        .filter(|page| page.captured_utc <= snapshot.retrieved_utc)
        .filter(|page| stored(&page.terms_sha256, page.raw_bytes, &page.cas_uri));
    if page.is_none() {
        return Err(mismatch(format!("terms_differ: {id}")));
    }
    Ok(())
}

impl Capture {
    #[must_use]
    pub fn coverage(&self) -> Coverage {
        Coverage {
            entries: self.endpoints.len() + self.missing.len(),
            attempted: self.endpoints.len(),
            usable: self
                .endpoints
                .iter()
                .filter(|endpoint| endpoint.admitted().is_some())
                .count(),
        }
    }

    /// The endpoints with this status, in the order of the roster.
    #[must_use]
    pub fn with_status(&self, status: Status) -> Vec<&str> {
        self.those(|endpoint| endpoint.status() == status)
    }

    /// The endpoints whose attempt ended for this reason, in the order of the roster.
    #[must_use]
    pub fn unavailable_for(&self, wanted: Failure) -> Vec<&str> {
        self.those(|endpoint| {
            matches!(endpoint.outcome, Outcome::Unavailable { reason } if reason == wanted)
        })
    }

    fn those(&self, wanted: impl Fn(&Endpoint) -> bool) -> Vec<&str> {
        self.endpoints
            .iter()
            .filter(|endpoint| wanted(endpoint))
            .map(|endpoint| endpoint.source_id.as_str())
            .collect()
    }

    /// The status table: `[source, status, receipt]` for each endpoint, in the order of the roster.
    #[must_use]
    pub fn status_table(&self) -> Value {
        self.endpoints
            .iter()
            .map(|endpoint| json!([endpoint.source_id, endpoint.status(), endpoint.receipt]))
            .collect()
    }

    /// Whether every entry has a receipt, each of the four outcomes of §38.9 occurred, and the mirror's own audit
    /// counted the same.
    pub fn pass(&self, evidence: &Evidence) -> Result<()> {
        if let Some(id) = self.missing.first() {
            return Err(coverage(format!("no_receipt: {id}")));
        }
        if self.unclaimed_files {
            return Err(coverage("file_without_an_admitted_receipt"));
        }
        for (outcome, seen) in [
            ("Live", self.with_status(Status::Live)),
            (
                "ArchivedSubstitute",
                self.with_status(Status::ArchivedSubstitute),
            ),
            ("Timeout", self.unavailable_for(Failure::Timeout)),
            ("SoftError", self.unavailable_for(Failure::SoftError)),
        ] {
            if seen.is_empty() {
                return Err(coverage(format!("outcome_not_exercised: {outcome}")));
            }
        }
        let report: AuditReport = decode(&evidence.audit, "not_an_audit_report")?;
        let Coverage {
            entries,
            attempted,
            usable,
        } = self.coverage();
        let agrees = report.verdict == "PassSelfVerified"
            && report.findings.is_empty()
            && report.roster_digest_observed == self.roster_digest
            && (
                report.attempt_coverage_numerator,
                report.attempt_coverage_denominator,
            ) == (attempted, entries)
            && (
                report.usable_vintage_numerator,
                report.usable_vintage_denominator,
            ) == (usable, entries)
            && report.admitted_reverified_count == usable
            && report.live_count == self.with_status(Status::Live).len()
            && report.archived_substitute_count
                == self.with_status(Status::ArchivedSubstitute).len()
            && report.unavailable_count == self.with_status(Status::Unavailable).len()
            && report.pending_targets == self.with_status(Status::Unavailable);
        if agrees {
            Ok(())
        } else {
            Err(coverage("audit_counts_differently"))
        }
    }
}
