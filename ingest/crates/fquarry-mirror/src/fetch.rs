//! Non-agent HTTP/HTTPS fetcher, terms-before-payload ordering (`P04-C15`), body canary
//! admission, `ArchivedSubstitute` fallback with `original_failure`, and `RL-AGG-01..05`
//! bitemporal snapshot-lane recording (`ADR-DATA-02`, `ADR-DATA-07`, `INV-DATA-3`).

use crate::canary::evaluate_canary_and_schema;
use crate::cas::MirrorCas;
use crate::custody::{ExecutionPrincipal, MirrorConfig, enforce_mirror_custody};
use crate::roster::{RosterEntry, is_sec_edgar_source};
use crate::sec_budget::SharedSecRateLimiter;
use crate::types::{
    AdmittedSnapshot, AvailabilityBound, Digest, EndpointStatus, HalfOpenInterval,
    LaneSnapshotRecord, LicenceTier, MAX_FETCH_BYTES, MirrorError, MirrorFailure, MirrorOutcome,
    MirrorReceipt, RefusalCode, SnapshotLane, TermsReceipt, now_utc_secs,
};
use std::io::{ErrorKind, Read};
use std::time::{Duration, Instant};

/// A body may take this many times the time limit of a single read. With the 60 s of the daily run that is ten
/// minutes. The slowest body of its runs in December 2026 took less than four.
const BODY_TIME: u64 = 10;

/// Generic non-personal User-Agent for non-SEC public fetches (AGENTS.md: never put a real
/// person's name or email in a header; SEC uses the owner-configured `sec_user_agent`).
const GENERIC_NON_SEC_USER_AGENT: &str = "fquarry-mirror/0.1";

/// The hosts of the Bureau of Labor Statistics that the roster uses.
const BLS_HOSTS: [&str; 4] = [
    "www.bls.gov",
    "api.bls.gov",
    "data.bls.gov",
    "download.bls.gov",
];

/// Whether a request needs an SEC rate permit, and the client name it sends. SEC gets the owner's own string, and
/// without one there is no request. A BLS host gets the configured contact string, every other host the generic name.
fn identify<'a>(
    url: &str,
    sec_source: bool,
    config: &'a MirrorConfig,
) -> Result<(bool, &'a str), MirrorError> {
    let parsed = ureq::get(url).request_url().ok();
    let host = parsed
        .as_ref()
        .map_or("", |parsed| parsed.host().trim_end_matches('.'));
    // The original of an archived source can be on SEC even when the registered archive is elsewhere.
    if sec_source || host == "sec.gov" || host.ends_with(".sec.gov") {
        return Ok((true, config.require_sec_user_agent()?));
    }
    let contact = config
        .bls_user_agent
        .as_deref()
        .filter(|_| BLS_HOSTS.contains(&host));
    Ok((false, contact.unwrap_or(GENERIC_NON_SEC_USER_AGENT)))
}

/// Options controlling a single `fquarry-mirror fetch` invocation.
#[derive(Clone, Debug)]
pub struct FetchOptions {
    pub snapshot_lane: Option<SnapshotLane>,
    pub validity: Option<HalfOpenInterval>,
    pub availability_bound: AvailabilityBound,
    pub vintage_tag: Option<String>,
    /// If true, require a pre-existing verified `TermsReceipt` in CAS and refuse with
    /// `MirrorFailure::TermsUnverified` when absent (proves strict terms-before-payload ordering).
    pub require_preexisting_terms: bool,
    pub sec_max_wait_ms: u64,
    pub max_fetch_bytes: u64,
    /// Optional explicit UTC timestamp for deterministic testing of time-sensitive canaries.
    pub reference_utc_override: Option<i64>,
}

impl Default for FetchOptions {
    fn default() -> Self {
        Self {
            snapshot_lane: None,
            validity: None,
            availability_bound: AvailabilityBound::UnknownRetrospectiveOnly,
            vintage_tag: None,
            require_preexisting_terms: false,
            sec_max_wait_ms: 10_000,
            max_fetch_bytes: MAX_FETCH_BYTES,
            reference_utc_override: None,
        }
    }
}

/// Result of a fetch attempt, carrying the persisted `MirrorReceipt`, optional lane snapshot,
/// and any typed refusal code (e.g., `FQUARRY-REF-255` exit 5 when `Unavailable`).
#[derive(Clone, Debug)]
pub struct FetchResult {
    pub receipt: MirrorReceipt,
    pub lane_snapshot: Option<LaneSnapshotRecord>,
    /// Pins the complete archive, including its source contract, terms and time bounds.
    pub lane_snapshot_digest: Option<Digest>,
    pub refusal: Option<MirrorError>,
}

#[derive(Debug)]
enum HttpFetchOutcome {
    Ok {
        status: u16,
        body: Vec<u8>,
    },
    Failed {
        status: Option<u16>,
        failure: MirrorFailure,
        detail: String,
    },
}

impl HttpFetchOutcome {
    /// Nothing came back, or a gateway said so (502, 504). Every other status is the server's own answer.
    fn unanswered(&self) -> bool {
        use MirrorFailure::{OtherStatus, Timeout};
        matches!(
            self,
            Self::Failed {
                failure: Timeout | OtherStatus(502 | 504),
                ..
            }
        )
    }
}

/// Requests `url` under the client name for its host, and once more if no answer came. SEC gets a single request,
/// because its permit covers only one.
fn request(
    url: &str,
    sec_source: bool,
    cas: &MirrorCas,
    config: &MirrorConfig,
    sec_max_wait_ms: u64,
    max_bytes: u64,
) -> Result<HttpFetchOutcome, MirrorError> {
    let (needs_sec_permit, user_agent) = identify(url, sec_source, config)?;
    let get = || http_get_bounded(url, user_agent, config.effective_timeout_ms(), max_bytes);
    if needs_sec_permit {
        SharedSecRateLimiter::new(cas.state_dir())?.acquire_blocking(sec_max_wait_ms)?;
        return Ok(get());
    }
    let first = get();
    Ok(if first.unanswered() { get() } else { first })
}

/// Capture and persist `terms_url` into CAS BEFORE a source's first payload (`P04-C15`).
pub fn capture_terms(
    entry: &RosterEntry,
    cas: &MirrorCas,
    principal: &ExecutionPrincipal,
    config: &MirrorConfig,
    sec_max_wait_ms: u64,
    reference_utc_override: Option<i64>,
) -> Result<TermsReceipt, MirrorError> {
    enforce_mirror_custody(principal, config, Some(&entry.terms_url))?;

    let sec_source =
        is_sec_edgar_source(entry) || entry.terms_url.to_ascii_lowercase().contains("sec.gov/");
    let attempted_utc = reference_utc_override.unwrap_or_else(now_utc_secs);
    match request(
        &entry.terms_url,
        sec_source,
        cas,
        config,
        sec_max_wait_ms,
        MAX_FETCH_BYTES,
    )? {
        HttpFetchOutcome::Ok { status, body } => {
            if body.is_empty() {
                return Err(MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!(
                        "terms snapshot for '{}' at '{}' returned empty body",
                        entry.source_id, entry.terms_url
                    ),
                ));
            }
            let (digest, cas_uri) = cas.put_bytes_verified(&body, principal, config)?;
            let receipt = TermsReceipt {
                source_id: entry.source_id.clone(),
                terms_url: entry.terms_url.clone(),
                captured_utc: attempted_utc,
                http_status: status,
                raw_bytes: body.len() as u64,
                terms_sha256: *digest.as_bytes(),
                cas_uri,
            };
            cas.save_terms_receipt(&receipt, principal, config)?;
            Ok(receipt)
        }
        HttpFetchOutcome::Failed {
            status,
            failure,
            detail,
        } => Err(MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!(
                "failed to capture terms for '{}' from '{}' (status={status:?}, failure={failure:?}): {detail}",
                entry.source_id, entry.terms_url
            ),
        )),
    }
}

/// Fetch one roster entry under non-agent mirror custody, enforcing:
/// 1. Non-agent mirror OS principal (`INV-DATA-3`, `FQUARRY-REF-301`, exit 7).
/// 2. `T4Banned` never fetched.
/// 3. SEC EDGAR owner-configured `User-Agent` (no default; `FQUARRY-REF-255`, exit 5) and
///    shared durable `≤ 10 req/s` token bucket (`ADR-DATA-02`).
/// 4. `terms_sha256` captured and verified in CAS BEFORE the first payload (`P04-C15`).
/// 5. Explicit `EndpointStatus` (`Live`, `ArchivedSubstitute`, `Unavailable`), body canary,
///    schema receipt, CAS write-then-verify, and zero admitted payload on `Unavailable`.
/// 6. Optional bitemporal `RL-AGG-01..05` snapshot-lane archival (`ADR-DATA-07`).
pub fn fetch_source(
    entry: &RosterEntry,
    cas: &MirrorCas,
    principal: &ExecutionPrincipal,
    config: &MirrorConfig,
    opts: &FetchOptions,
) -> Result<FetchResult, MirrorError> {
    let target_url = if !entry.canonical_url.trim().is_empty() {
        Some(entry.canonical_url.as_str())
    } else {
        entry.resolution_index_url.as_deref()
    };
    enforce_mirror_custody(principal, config, target_url)?;

    if matches!(entry.licence, LicenceTier::T4Banned { .. }) {
        return Err(MirrorError::new(
            RefusalCode::CustodyPrincipalDenied,
            format!(
                "source '{}' is T4Banned and must never be fetched (App. E.1)",
                entry.source_id
            ),
        ));
    }

    let attempted_utc = opts.reference_utc_override.unwrap_or_else(now_utc_secs);
    let is_sec = is_sec_edgar_source(entry);

    // SEC User-Agent check runs BEFORE any network request or token acquisition (ADR-DATA-02).
    if is_sec {
        config.require_sec_user_agent()?;
    }

    // Unresolved freeze-time member or discontinued series with no canonical_url:
    // record explicit Unavailable receipt with zero admitted payload.
    if entry.canonical_url.trim().is_empty() {
        let requested = entry
            .resolution_index_url
            .clone()
            .unwrap_or_else(|| format!("unresolved:{}", entry.source_id));
        let receipt = MirrorReceipt {
            source_id: entry.source_id.clone(),
            requested_url: requested,
            attempted_utc,
            http_status: None,
            outcome: MirrorOutcome::Unavailable {
                reason: MirrorFailure::NotFound,
            },
        };
        cas.save_mirror_receipt(&receipt, principal, config)?;
        return Ok(FetchResult {
            receipt,
            lane_snapshot: None,
            lane_snapshot_digest: None,
            refusal: Some(MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "source '{}' has no resolved URL at roster freeze and remains Unavailable",
                    entry.source_id
                ),
            )),
        });
    }

    // Step 1 (P04-C15): Require verified terms snapshot BEFORE first payload.
    let terms_receipt = match cas
        .load_verified_terms_receipt(&entry.source_id)?
        .filter(|terms| terms.terms_url == entry.terms_url)
    {
        Some(existing) => existing,
        None => {
            if opts.require_preexisting_terms {
                let receipt = MirrorReceipt {
                    source_id: entry.source_id.clone(),
                    requested_url: entry.canonical_url.clone(),
                    attempted_utc,
                    http_status: None,
                    outcome: MirrorOutcome::Unavailable {
                        reason: MirrorFailure::TermsUnverified,
                    },
                };
                cas.save_mirror_receipt(&receipt, principal, config)?;
                return Ok(FetchResult {
                    receipt,
                    lane_snapshot: None,
                    lane_snapshot_digest: None,
                    refusal: Some(MirrorError::new(
                        RefusalCode::EndpointOrCanaryUnavailable,
                        format!(
                            "source '{}': terms_sha256 must be captured before first payload (TermsUnverified, P04-C15)",
                            entry.source_id
                        ),
                    )),
                });
            }
            match capture_terms(
                entry,
                cas,
                principal,
                config,
                opts.sec_max_wait_ms,
                opts.reference_utc_override,
            ) {
                Ok(tr) => tr,
                Err(err) => {
                    let receipt = MirrorReceipt {
                        source_id: entry.source_id.clone(),
                        requested_url: entry.canonical_url.clone(),
                        attempted_utc,
                        http_status: None,
                        outcome: MirrorOutcome::Unavailable {
                            reason: MirrorFailure::TermsUnverified,
                        },
                    };
                    cas.save_mirror_receipt(&receipt, principal, config)?;
                    return Ok(FetchResult {
                        receipt,
                        lane_snapshot: None,
                        lane_snapshot_digest: None,
                        refusal: Some(err),
                    });
                }
            }
        }
    };

    let fetch_payload = |url: &str| {
        request(
            url,
            is_sec,
            cas,
            config,
            opts.sec_max_wait_ms,
            opts.max_fetch_bytes,
        )
    };

    // Step 2: Handle ArchivedSubstitute (verify original failure, then capture & admit archive).
    if entry.expected_status == EndpointStatus::ArchivedSubstitute {
        let orig_url = entry
            .archive_for_url
            .as_deref()
            .unwrap_or(&entry.canonical_url);
        enforce_mirror_custody(principal, config, Some(orig_url))?;
        let original_failure = match fetch_payload(orig_url)? {
            HttpFetchOutcome::Failed { failure, .. } => failure,
            HttpFetchOutcome::Ok { status, body } => {
                match evaluate_canary_and_schema(
                    &entry.source_id,
                    &entry.health_body_canary,
                    &entry.dialect_id,
                    &body,
                    attempted_utc,
                ) {
                    Err(_) => MirrorFailure::SoftError,
                    Ok(_) => {
                        // This roster row licenses the archive, not the recovered original.
                        let receipt = MirrorReceipt {
                            source_id: entry.source_id.clone(),
                            requested_url: orig_url.to_string(),
                            attempted_utc,
                            http_status: Some(status),
                            outcome: MirrorOutcome::Unavailable {
                                reason: MirrorFailure::OriginalAvailable,
                            },
                        };
                        cas.save_mirror_receipt(&receipt, principal, config)?;
                        return Ok(FetchResult {
                            receipt,
                            lane_snapshot: None,
                            lane_snapshot_digest: None,
                            refusal: Some(MirrorError::new(
                                RefusalCode::EndpointOrCanaryUnavailable,
                                format!(
                                    "original for '{}' passed its canary; register the recovered endpoint and its terms before admission",
                                    entry.source_id
                                ),
                            )),
                        });
                    }
                }
            }
        };

        let (receipt, refusal) = match fetch_payload(&entry.canonical_url)? {
            HttpFetchOutcome::Ok { status, body } => {
                match evaluate_canary_and_schema(
                    &entry.source_id,
                    &entry.health_body_canary,
                    &entry.dialect_id,
                    &body,
                    attempted_utc,
                ) {
                    Ok(eval) => {
                        let (digest, cas_uri) = cas.put_bytes_verified(&body, principal, config)?;
                        let snapshot = AdmittedSnapshot {
                            retrieved_url: entry.canonical_url.clone(),
                            retrieved_utc: attempted_utc,
                            raw_bytes: body.len() as u64,
                            content_sha256: *digest.as_bytes(),
                            terms_sha256: terms_receipt.terms_sha256,
                            cas_uri,
                            canary_receipt: eval.canary_receipt,
                            schema_receipt: eval.schema_receipt,
                        };
                        (
                            MirrorReceipt {
                                source_id: entry.source_id.clone(),
                                requested_url: orig_url.to_string(),
                                attempted_utc,
                                http_status: Some(status),
                                outcome: MirrorOutcome::ArchivedSubstitute {
                                    original_failure,
                                    archive: snapshot,
                                },
                            },
                            None,
                        )
                    }
                    Err(err) => (
                        MirrorReceipt {
                            source_id: entry.source_id.clone(),
                            requested_url: entry.canonical_url.clone(),
                            attempted_utc,
                            http_status: Some(status),
                            outcome: MirrorOutcome::Unavailable {
                                reason: MirrorFailure::SoftError,
                            },
                        },
                        Some(err),
                    ),
                }
            }
            HttpFetchOutcome::Failed {
                status,
                failure,
                detail,
            } => (
                MirrorReceipt {
                    source_id: entry.source_id.clone(),
                    requested_url: entry.canonical_url.clone(),
                    attempted_utc,
                    http_status: status,
                    outcome: MirrorOutcome::Unavailable { reason: failure },
                },
                Some(MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!(
                        "archive substitute fetch failed for '{}' ({failure:?}): {detail}",
                        entry.source_id
                    ),
                )),
            ),
        };

        cas.save_mirror_receipt(&receipt, principal, config)?;
        let (lane_snapshot, lane_snapshot_digest) = maybe_record_lane_snapshot(
            entry,
            &receipt,
            cas,
            principal,
            config,
            opts,
            &terms_receipt,
        )?;
        return Ok(FetchResult {
            receipt,
            lane_snapshot,
            lane_snapshot_digest,
            refusal,
        });
    }

    // Step 3: Standard fetch (Live or explicit Unavailable endpoint check).

    let (receipt, refusal) = match fetch_payload(&entry.canonical_url)? {
        HttpFetchOutcome::Ok { status, body } => {
            match evaluate_canary_and_schema(
                &entry.source_id,
                &entry.health_body_canary,
                &entry.dialect_id,
                &body,
                attempted_utc,
            ) {
                Ok(eval) => {
                    let (digest, cas_uri) = cas.put_bytes_verified(&body, principal, config)?;
                    let snapshot = AdmittedSnapshot {
                        retrieved_url: entry.canonical_url.clone(),
                        retrieved_utc: attempted_utc,
                        raw_bytes: body.len() as u64,
                        content_sha256: *digest.as_bytes(),
                        terms_sha256: terms_receipt.terms_sha256,
                        cas_uri,
                        canary_receipt: eval.canary_receipt,
                        schema_receipt: eval.schema_receipt,
                    };
                    (
                        MirrorReceipt {
                            source_id: entry.source_id.clone(),
                            requested_url: entry.canonical_url.clone(),
                            attempted_utc,
                            http_status: Some(status),
                            outcome: MirrorOutcome::Live(snapshot),
                        },
                        None,
                    )
                }
                Err(err) => (
                    MirrorReceipt {
                        source_id: entry.source_id.clone(),
                        requested_url: entry.canonical_url.clone(),
                        attempted_utc,
                        http_status: Some(status),
                        outcome: MirrorOutcome::Unavailable {
                            reason: MirrorFailure::SoftError,
                        },
                    },
                    Some(err),
                ),
            }
        }
        HttpFetchOutcome::Failed {
            status,
            failure,
            detail,
        } => (
            MirrorReceipt {
                source_id: entry.source_id.clone(),
                requested_url: entry.canonical_url.clone(),
                attempted_utc,
                http_status: status,
                outcome: MirrorOutcome::Unavailable { reason: failure },
            },
            Some(MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "endpoint fetch unavailable for '{}' at '{}' (status={status:?}, failure={failure:?}): {detail}",
                    entry.source_id, entry.canonical_url
                ),
            )),
        ),
    };

    cas.save_mirror_receipt(&receipt, principal, config)?;
    let (lane_snapshot, lane_snapshot_digest) = maybe_record_lane_snapshot(
        entry,
        &receipt,
        cas,
        principal,
        config,
        opts,
        &terms_receipt,
    )?;

    Ok(FetchResult {
        receipt,
        lane_snapshot,
        lane_snapshot_digest,
        refusal,
    })
}

fn maybe_record_lane_snapshot(
    entry: &RosterEntry,
    receipt: &MirrorReceipt,
    cas: &MirrorCas,
    principal: &ExecutionPrincipal,
    config: &MirrorConfig,
    opts: &FetchOptions,
    terms: &TermsReceipt,
) -> Result<(Option<LaneSnapshotRecord>, Option<Digest>), MirrorError> {
    let recorded_utc = receipt.attempted_utc;
    let lane = match opts.snapshot_lane.or(entry.snapshot_lane) {
        Some(l) => l,
        None => return Ok((None, None)),
    };
    let Some(snapshot) = receipt.admitted_snapshot() else {
        // Unavailable attempts NEVER emit lane snapshots or calibration rows.
        return Ok((None, None));
    };

    let validity = match opts.validity {
        Some(v) => v,
        None => HalfOpenInterval::new(
            recorded_utc,
            recorded_utc.checked_add(86_400).ok_or_else(|| {
                MirrorError::new(RefusalCode::UsageError, "capture interval overflows UTC")
            })?,
        )?,
    };
    let vintage_tag = opts
        .vintage_tag
        .clone()
        .unwrap_or_else(|| format!("v-{}", recorded_utc));
    let receipt_digest = receipt.receipt_digest()?;

    let record = LaneSnapshotRecord {
        lane,
        source_id: entry.source_id.clone(),
        vintage_tag,
        validity,
        first_available: opts.availability_bound.clone(),
        recorded_utc,
        revision_seq: 0,
        snapshot: snapshot.clone(),
        receipt_digest,
    };
    let (saved, digest) = cas.append_lane_snapshot(record, entry, terms, principal, config)?;
    Ok((Some(saved), Some(digest)))
}

/// Bounded HTTP/HTTPS GET using `ureq 2.12`.
///
/// Redirects are strictly disabled (`.redirects(0)`) so neither loopback test servers nor
/// external endpoints can redirect a fetch to an unchecked or non-loopback host (`ADR-DATA-02`).
/// Any HTTP 3xx status is recorded as a typed `MirrorFailure::OtherStatus(code)` failure.
fn http_get_bounded(
    url: &str,
    user_agent: &str,
    timeout_ms: u64,
    max_bytes: u64,
) -> HttpFetchOutcome {
    let agent = http_agent(timeout_ms).build();
    let body_limit = Duration::from_millis(timeout_ms.saturating_mul(BODY_TIME));
    http_get(&agent, url, user_agent, max_bytes, body_limit)
}

fn http_agent(timeout_ms: u64) -> ureq::AgentBuilder {
    let timeout = Duration::from_millis(timeout_ms);
    ureq::AgentBuilder::new()
        .timeout_connect(timeout)
        .timeout_read(timeout)
        .timeout_write(timeout)
        .redirects(0)
}

/// Reads a body to its end, or one byte past `max_bytes`. The agent's time limit holds for each single read, so only
/// `limit` ends the body of a server that sends a few bytes now and then.
fn read_body(body: impl Read, max_bytes: u64, limit: Duration) -> std::io::Result<Vec<u8>> {
    let started = Instant::now();
    let mut body = body.take(max_bytes.saturating_add(1));
    let (mut read, mut part) = (Vec::new(), vec![0; 64 * 1024]);
    while started.elapsed() < limit {
        match body.read(&mut part) {
            Ok(0) => return Ok(read),
            Ok(count) => read.extend_from_slice(&part[..count]),
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Err(ErrorKind::TimedOut.into())
}

fn http_get(
    agent: &ureq::Agent,
    url: &str,
    user_agent: &str,
    max_bytes: u64,
    body_limit: Duration,
) -> HttpFetchOutcome {
    let call_res = agent.get(url).set("User-Agent", user_agent).call();
    match call_res {
        Ok(resp) => {
            let status = resp.status();
            if status != 200 {
                return HttpFetchOutcome::Failed {
                    status: Some(status),
                    failure: MirrorFailure::from_http_status(status),
                    detail: format!("non-200 HTTP status {status}"),
                };
            }
            match read_body(resp.into_reader(), max_bytes, body_limit) {
                Ok(buf) => {
                    if (buf.len() as u64) > max_bytes {
                        HttpFetchOutcome::Failed {
                            status: Some(status),
                            failure: MirrorFailure::TooLarge,
                            detail: format!("response exceeded max_fetch_bytes ({max_bytes})"),
                        }
                    } else {
                        HttpFetchOutcome::Ok { status, body: buf }
                    }
                }
                Err(e) => HttpFetchOutcome::Failed {
                    status: Some(status),
                    failure: MirrorFailure::Timeout,
                    detail: format!("body read failed / timed out: {e}"),
                },
            }
        }
        Err(ureq::Error::Status(code, _)) => HttpFetchOutcome::Failed {
            status: Some(code),
            failure: MirrorFailure::from_http_status(code),
            detail: format!("HTTP status {code}"),
        },
        Err(ureq::Error::Transport(t)) => HttpFetchOutcome::Failed {
            status: None,
            failure: MirrorFailure::Timeout,
            detail: format!("transport failure / timeout: {t}"),
        },
    }
}

/// Helper to execute a single SEC-budgeted loopback probe GET (used by `sec-budget-probe` CLI
/// and concurrency tests to verify shared multi-worker SEC throttling end-to-end).
pub fn sec_budgeted_probe_get(
    url: &str,
    cas: &MirrorCas,
    principal: &ExecutionPrincipal,
    config: &MirrorConfig,
    max_wait_ms: u64,
    window_ms_override: Option<u64>,
) -> Result<(u16, crate::sec_budget::SecPermit), MirrorError> {
    enforce_mirror_custody(principal, config, Some(url))?;
    let ua = config.require_sec_user_agent()?;
    let limiter = match window_ms_override {
        Some(w) => SharedSecRateLimiter::with_params(
            cas.state_dir(),
            crate::sec_budget::SEC_MAX_REQUESTS_PER_WINDOW,
            w,
        )?,
        None => SharedSecRateLimiter::new(cas.state_dir())?,
    };
    let permit = limiter.acquire_blocking(max_wait_ms)?;
    match http_get_bounded(url, ua, config.effective_timeout_ms(), 1024 * 1024) {
        HttpFetchOutcome::Ok { status, .. } => Ok((status, permit)),
        HttpFetchOutcome::Failed {
            status,
            failure,
            detail,
        } => Err(MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!("SEC probe GET failed (status={status:?}, failure={failure:?}): {detail}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    const CONTACT: &str = "fquarry-mirror/0.1 (+https://franken-aggregates.com)";

    /// Send one request per address with the name `identify` chose, all to a local server whatever the host, and return
    /// each host with the name that arrived there.
    fn names_received(urls: &[&str], config: &MirrorConfig) -> Vec<(String, String)> {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let local = listener.local_addr().expect("address");
        let expected = urls.len();
        let server = std::thread::spawn(move || {
            let mut seen = Vec::new();
            for stream in listener.incoming().take(expected) {
                let mut stream = stream.expect("connection");
                let reader = BufReader::new(stream.try_clone().expect("clone"));
                let (mut host, mut name) = (String::new(), String::new());
                for line in reader.lines().map_while(Result::ok) {
                    match line.split_once(": ") {
                        _ if line.is_empty() => break,
                        Some((key, value)) if key.eq_ignore_ascii_case("host") => {
                            value.clone_into(&mut host);
                        }
                        Some((key, value)) if key.eq_ignore_ascii_case("user-agent") => {
                            value.clone_into(&mut name);
                        }
                        _ => {}
                    }
                }
                stream
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                    )
                    .expect("answer");
                seen.push((host, name));
            }
            seen
        });
        let agent = http_agent(5_000)
            .resolver(move |_: &str| Ok(vec![local]))
            .build();
        for url in urls {
            let (_, name) = identify(url, false, config).expect("a client name");
            let outcome = http_get(&agent, url, name, 100, Duration::from_secs(5));
            assert!(
                matches!(outcome, HttpFetchOutcome::Ok { .. }),
                "{url}: {outcome:?}"
            );
        }
        server.join().expect("server")
    }

    #[test]
    fn a_body_that_does_not_end_is_cut_off() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let url = format!("http://{}/", listener.local_addr().expect("address"));
        // Each byte comes well within the limit of a single read. The server stops once nobody listens.
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("connection");
            let head = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n";
            stream.write_all(head).expect("head");
            while stream.write_all(b"x").is_ok() {
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        let agent = http_agent(5_000).build();
        let outcome = http_get(&agent, &url, "test", u64::MAX, Duration::from_millis(200));
        assert!(
            matches!(
                outcome,
                HttpFetchOutcome::Failed {
                    status: Some(200),
                    failure: MirrorFailure::Timeout,
                    ..
                }
            ),
            "{outcome:?}"
        );
        server.join().expect("server");
    }

    #[test]
    fn each_host_receives_its_own_client_name() {
        let config = MirrorConfig {
            sec_user_agent: Some("fixture for SEC".into()),
            bls_user_agent: Some(CONTACT.into()),
            ..MirrorConfig::default()
        };
        let urls = [
            "http://www.bls.gov/bls/blsterms.htm",
            "http://api.bls.gov/publicAPI/v1/timeseries/data/WPU1321",
            "http://www.sec.gov/files/company_tickers.json",
            "http://www.eia.gov/petroleum/gasdiesel/",
        ];
        let pairs =
            |rows: [(&str, &str); 4]| rows.map(|(host, name)| (host.to_owned(), name.to_owned()));
        assert_eq!(
            names_received(&urls, &config),
            pairs([
                ("www.bls.gov", CONTACT),
                ("api.bls.gov", CONTACT),
                ("www.sec.gov", "fixture for SEC"),
                ("www.eia.gov", "fquarry-mirror/0.1"),
            ])
        );
        // Without the key, BLS receives what every other host does.
        let today = MirrorConfig {
            bls_user_agent: None,
            ..config
        };
        assert_eq!(
            names_received(&urls[..1], &today)[0].1,
            "fquarry-mirror/0.1"
        );
    }

    #[test]
    fn only_the_exact_bls_hosts_count_as_bls() {
        let config = MirrorConfig {
            sec_user_agent: Some("fixture for SEC".into()),
            bls_user_agent: Some(CONTACT.into()),
            ..MirrorConfig::default()
        };
        for (url, sec, name) in [
            (
                "https://data.bls.gov/cew/data/api/2026/1/industry/212312.csv",
                false,
                CONTACT,
            ),
            (
                "https://download.bls.gov/pub/time.series/wp/",
                false,
                CONTACT,
            ),
            ("https://WWW.BLS.GOV./", false, CONTACT),
            ("https://bls.gov/", false, "fquarry-mirror/0.1"),
            (
                "https://www.bls.gov.example.org/",
                false,
                "fquarry-mirror/0.1",
            ),
            (
                "https://www.bls.gov@example.org/",
                false,
                "fquarry-mirror/0.1",
            ),
            (
                "https://example.org/?from=https://www.bls.gov/",
                false,
                "fquarry-mirror/0.1",
            ),
            ("not an address", false, "fquarry-mirror/0.1"),
            ("https://data.sec.gov/submissions/", true, "fixture for SEC"),
            ("https://notsec.gov/", false, "fquarry-mirror/0.1"),
        ] {
            assert_eq!(
                identify(url, false, &config).expect(url),
                (sec, name),
                "{url}"
            );
        }
        // The owner's string is never replaced by another one.
        let without = MirrorConfig {
            sec_user_agent: None,
            ..config
        };
        let error = identify("https://www.sec.gov/", false, &without).expect_err("no string");
        assert_eq!((error.code(), error.exit_code), ("FQUARRY-REF-255", 5));
        assert!(identify("https://www.bls.gov/", true, &without).is_err());
    }
}
