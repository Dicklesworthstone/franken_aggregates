//! Week-2 producer audit (`PassSelfVerified`, NEVER `Pass`; ADJ-R1-3, GATE-DATA-02).
//!
//! Verifies:
//! 1. The roster bytes match the frozen `roster_digest` (detecting any post-freeze addition,
//!    removal, or modification of any roster entry).
//! 2. Attempt coverage (`receipts / roster_entries`) and usable-vintage coverage
//!    (`admitted / roster_entries`) are reported separately.
//! 3. Every admitted payload (`Live` or `ArchivedSubstitute`) passes full CAS readback
//!    (`content_sha256`), terms CAS readback (`terms_sha256`), body-canary re-evaluation,
//!    and dialect schema re-evaluation (`FQUARRY-REF-267` on missing/tampered blobs).
//! 4. Every `Unavailable` receipt carries no admitted payload, names the address of its entry
//!    and records its source as a pending calibration/resolver target.

use crate::canary::evaluate_canary_and_schema;
use crate::cas::MirrorCas;
use crate::roster::FrozenRoster;
use crate::types::{Digest, EndpointStatus, MirrorFailure, MirrorOutcome, RefusalCode};
use serde::{Deserialize, Serialize};

/// Producer audit verdict. Intentionally has NO `Pass` variant: only `fquarry-verify`
/// issues `Pass` (`ADJ-R1-3`, `INV-VERIFY-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProducerAuditVerdict {
    PassSelfVerified,
    Fail,
}

/// Individual failure or anomaly recorded by the Week-2 producer audit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditFinding {
    pub source_id: String,
    pub refusal_code: String,
    pub detail: String,
}

/// Full Week-2 producer audit report handed to parent BD-018 alongside the roster digest
/// and receipt set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProducerAuditReport {
    pub verdict: ProducerAuditVerdict,
    pub claim_ceiling: String,
    pub roster_id: String,
    pub roster_digest_expected: Digest,
    pub roster_digest_observed: Digest,
    pub roster_digest_matches: bool,
    pub roster_entries: usize,
    pub receipts_present: usize,
    pub attempt_coverage_numerator: usize,
    pub attempt_coverage_denominator: usize,
    pub attempt_coverage_ratio: String,
    pub usable_vintage_numerator: usize,
    pub usable_vintage_denominator: usize,
    pub usable_vintage_coverage_ratio: String,
    pub live_count: usize,
    pub archived_substitute_count: usize,
    pub unavailable_count: usize,
    pub admitted_reverified_count: usize,
    pub pending_targets: Vec<String>,
    pub findings: Vec<AuditFinding>,
}

/// Run the Week-2 producer audit over `frozen_roster` and `cas`, comparing against
/// `expected_frozen_digest`.
pub fn run_producer_audit(
    frozen_roster: &FrozenRoster,
    cas: &MirrorCas,
    expected_frozen_digest: Digest,
) -> ProducerAuditReport {
    let mut findings = Vec::new();
    let roster_digest_matches = frozen_roster.raw_digest == expected_frozen_digest;
    if !roster_digest_matches {
        findings.push(AuditFinding {
            source_id: "<roster>".to_string(),
            refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
            detail: format!(
                "roster modified after freeze: expected digest {}, observed {}",
                expected_frozen_digest.to_hex(),
                frozen_roster.raw_digest.to_hex()
            ),
        });
    }

    let total = frozen_roster.roster.sources.len();
    let mut receipts_present = 0usize;
    let mut live_count = 0usize;
    let mut archived_substitute_count = 0usize;
    let mut unavailable_count = 0usize;
    let mut admitted_reverified_count = 0usize;
    let mut pending_targets = Vec::new();

    for entry in &frozen_roster.roster.sources {
        let receipt = match cas.load_mirror_receipt(&entry.source_id) {
            Ok(Some(r)) => r,
            Ok(None) => {
                findings.push(AuditFinding {
                    source_id: entry.source_id.clone(),
                    refusal_code: RefusalCode::EndpointOrCanaryUnavailable
                        .code_str()
                        .to_string(),
                    detail: "missing MirrorReceipt for roster entry (silent skip forbidden)"
                        .to_string(),
                });
                pending_targets.push(entry.source_id.clone());
                continue;
            }
            Err(err) => {
                findings.push(AuditFinding {
                    source_id: entry.source_id.clone(),
                    refusal_code: err.refusal_code,
                    detail: format!("failed to load MirrorReceipt: {}", err.message),
                });
                pending_targets.push(entry.source_id.clone());
                continue;
            }
        };

        receipts_present += 1;

        let (snapshot, route_matches) = match &receipt.outcome {
            MirrorOutcome::Live(snap) => {
                live_count += 1;
                (
                    snap,
                    entry.expected_status != EndpointStatus::ArchivedSubstitute
                        && receipt.requested_url == entry.canonical_url,
                )
            }
            MirrorOutcome::ArchivedSubstitute {
                original_failure,
                archive,
            } => {
                archived_substitute_count += 1;
                (
                    archive,
                    entry.expected_status == EndpointStatus::ArchivedSubstitute
                        && entry.archive_for_url.as_deref() == Some(receipt.requested_url.as_str())
                        && !matches!(
                            original_failure,
                            MirrorFailure::OtherStatus(200)
                                | MirrorFailure::OriginalAvailable
                                | MirrorFailure::TermsUnverified
                        ),
                )
            }
            MirrorOutcome::Unavailable { reason } => {
                unavailable_count += 1;
                pending_targets.push(entry.source_id.clone());
                // It counts as an attempt on this entry, so it must not be one on another address.
                if receipt.requested_url != entry.address_of_failed_attempt(*reason) {
                    findings.push(AuditFinding {
                        source_id: entry.source_id.clone(),
                        refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
                        detail: "the failed attempt names another address than the frozen entry"
                            .into(),
                    });
                }
                continue;
            }
        };
        if !route_matches
            || snapshot.retrieved_url != entry.canonical_url
            || receipt.http_status != Some(200)
        {
            findings.push(AuditFinding {
                source_id: entry.source_id.clone(),
                refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
                detail: "admitted receipt does not match the frozen endpoint and original-failure requirements".into(),
            });
        } else if reverify_admitted_snapshot(entry, snapshot, cas, &mut findings) {
            admitted_reverified_count += 1;
        }
    }

    let usable_numerator = admitted_reverified_count;
    let verdict = if findings.is_empty() && receipts_present == total {
        ProducerAuditVerdict::PassSelfVerified
    } else {
        ProducerAuditVerdict::Fail
    };

    ProducerAuditReport {
        verdict,
        claim_ceiling: "PassSelfVerified producer audit only; never substitutes for independent fquarry-verify GATE-DATA-02 Pass receipt (ADJ-R1-3)".to_string(),
        roster_id: frozen_roster.roster.roster_id.clone(),
        roster_digest_expected: expected_frozen_digest,
        roster_digest_observed: frozen_roster.raw_digest,
        roster_digest_matches,
        roster_entries: total,
        receipts_present,
        attempt_coverage_numerator: receipts_present,
        attempt_coverage_denominator: total,
        attempt_coverage_ratio: format_ratio(receipts_present, total),
        usable_vintage_numerator: usable_numerator,
        usable_vintage_denominator: total,
        usable_vintage_coverage_ratio: format_ratio(usable_numerator, total),
        live_count,
        archived_substitute_count,
        unavailable_count,
        admitted_reverified_count,
        pending_targets,
        findings,
    }
}

fn reverify_admitted_snapshot(
    entry: &crate::roster::RosterEntry,
    snap: &crate::types::AdmittedSnapshot,
    cas: &MirrorCas,
    findings: &mut Vec<AuditFinding>,
) -> bool {
    let mut ok = true;

    // 1. Re-verify raw payload CAS blob and content_sha256 (FQUARRY-REF-267 on missing/tamper).
    let payload_bytes = match cas.read_verified(&snap.cas_uri, &Digest(snap.content_sha256)) {
        Ok(b) => Some(b),
        Err(err) => {
            findings.push(AuditFinding {
                source_id: entry.source_id.clone(),
                refusal_code: err.refusal_code,
                detail: format!("CAS payload verification failed: {}", err.message),
            });
            ok = false;
            None
        }
    };

    // A valid terms blob alone does not establish which endpoint's terms it represents.
    match cas.load_verified_terms_receipt(&entry.source_id) {
        Ok(Some(terms))
            if terms.terms_url == entry.terms_url && terms.terms_sha256 == snap.terms_sha256 => {}
        Ok(_) => {
            findings.push(AuditFinding {
                source_id: entry.source_id.clone(),
                refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
                detail:
                    "missing terms receipt or terms URL/digest differs from roster and snapshot"
                        .to_string(),
            });
            ok = false;
        }
        Err(err) => {
            findings.push(AuditFinding {
                source_id: entry.source_id.clone(),
                refusal_code: err.refusal_code,
                detail: format!("terms receipt verification failed: {}", err.message),
            });
            ok = false;
        }
    }

    // 3. Re-verify body canary and dialect schema against exact admitted bytes & capture time.
    if let Some(bytes) = payload_bytes {
        if (bytes.len() as u64) != snap.raw_bytes {
            findings.push(AuditFinding {
                source_id: entry.source_id.clone(),
                refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
                detail: format!(
                    "raw_bytes mismatch: receipt {}, disk {}",
                    snap.raw_bytes,
                    bytes.len()
                ),
            });
            ok = false;
        }
        match evaluate_canary_and_schema(entry, &bytes, snap.retrieved_utc) {
            Ok(eval) => {
                if eval.canary_receipt != snap.canary_receipt {
                    findings.push(AuditFinding {
                        source_id: entry.source_id.clone(),
                        refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
                        detail: format!(
                            "canary_receipt digest mismatch: receipt {}, recomputed {}",
                            snap.canary_receipt.to_hex(),
                            eval.canary_receipt.to_hex()
                        ),
                    });
                    ok = false;
                }
                if eval.schema_receipt != snap.schema_receipt {
                    findings.push(AuditFinding {
                        source_id: entry.source_id.clone(),
                        refusal_code: RefusalCode::CasIntegrityFailed.code_str().to_string(),
                        detail: format!(
                            "schema_receipt digest mismatch: receipt {}, recomputed {}",
                            snap.schema_receipt.to_hex(),
                            eval.schema_receipt.to_hex()
                        ),
                    });
                    ok = false;
                }
            }
            Err(err) => {
                findings.push(AuditFinding {
                    source_id: entry.source_id.clone(),
                    refusal_code: err.refusal_code,
                    detail: format!("canary/schema re-verification failed: {}", err.message),
                });
                ok = false;
            }
        }
    }

    ok
}

fn format_ratio(num: usize, den: usize) -> String {
    if den == 0 {
        return "0/0 (0.0000)".to_string();
    }
    let pct = (num as f64) / (den as f64);
    format!("{num}/{den} ({pct:.4})")
}
