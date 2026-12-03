//! Scoped release projections, independent auditor replay verification, external
//! roster/head coverage checks, and the registered six-channel disclosure harness
//! (`BD-012`, `INV-SEAL-1`, `INV-GYM-2`, `INV-P5`, §32.9).
//!
//! No-claim boundary (§32.9): the 6 × 20 = 120 observationally equivalent pairs describe
//! deterministic fixture coverage, not a statistical leak-rate claim.

use std::collections::BTreeMap;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::effect::EffectRequest;
use fquarry_ledger::frame::JournalFrame;
use fquarry_ledger::witness::{
    ExpectedOccurrence, JournalReplayBundle, WitnessCheckpoint, WitnessRoster,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::ExpectedParent;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::seeds::{OpaqueHandle, SeedMaterial, derive_handle_salt};
use crate::truth::{
    FrozenArtifactDescriptor, ScopedAttestation, SealedActionRequest, SealedCustodyFixture,
};
use crate::{
    FIXTURE_COVERAGE_NO_CLAIM, SEALER_BUDGET, SealerError, decode_fixed_hex, domain_digest,
};

/// Schema identifier for public/agent-facing release projections (`INV-SEAL-1`).
pub const RELEASE_PROJECTION_SCHEMA: &str = "fquarry.sealer.release-projection.v1";
/// Fixed masked release timing quantum in milliseconds (`INV-GYM-2`).
pub const MASKED_TIMING_QUANTUM_MS: u64 = 100;
/// Registered number of observationally equivalent pairs per disclosure channel (§32.9).
pub const PAIRS_PER_CHANNEL: usize = 20;
/// Total registered disclosure pairs across all six channels (6 × 20 = 120, §32.9).
pub const TOTAL_REGISTERED_PAIRS: usize = 6 * PAIRS_PER_CHANNEL;

/// The exact six §32.9 disclosure channels registered for `GATE-SEAL-01`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisclosureChannel {
    EnvelopeOutput,
    EventOrder,
    Timing,
    Diagnostics,
    Logs,
    ReleaseProjection,
}

impl DisclosureChannel {
    pub const ALL: [Self; 6] = [
        Self::EnvelopeOutput,
        Self::EventOrder,
        Self::Timing,
        Self::Diagnostics,
        Self::Logs,
        Self::ReleaseProjection,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EnvelopeOutput => "envelope_output",
            Self::EventOrder => "event_order",
            Self::Timing => "timing",
            Self::Diagnostics => "diagnostics",
            Self::Logs => "logs",
            Self::ReleaseProjection => "release_projection",
        }
    }
}

/// Public/agent-facing release projection exposing ONLY opaque handles and masked
/// timing/metadata (`INV-SEAL-1`, `INV-GYM-2`).
///
/// Never carries raw seed bytes, hidden truth payloads, hidden markers, internal CAS
/// paths, or unmasked wall-clock timing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseProjection {
    pub schema: String,
    pub synthetic: bool,
    pub world_handle: OpaqueHandle,
    pub seed_handle: OpaqueHandle,
    pub public_observable_code: String,
    pub action_code: String,
    pub public_score_units: ExactU128,
    pub masked_timing_bucket_ms: u64,
    pub attestation_digest: WireDigest,
    pub no_claim_note: String,
}

impl ReleaseProjection {
    /// Construct a masked release projection from a verified `ScopedAttestation`.
    pub fn from_attestation(
        attestation: &ScopedAttestation,
        public_observable_code: impl Into<String>,
    ) -> Result<Self, SealerError> {
        let attestation_digest = attestation.digest()?;
        Ok(Self {
            schema: RELEASE_PROJECTION_SCHEMA.to_owned(),
            synthetic: attestation.synthetic,
            world_handle: attestation.world_handle.clone(),
            seed_handle: attestation.seed_handle.clone(),
            public_observable_code: public_observable_code.into(),
            action_code: attestation.action_code.clone(),
            public_score_units: attestation.public_score_units,
            masked_timing_bucket_ms: MASKED_TIMING_QUANTUM_MS,
            attestation_digest,
            no_claim_note: FIXTURE_COVERAGE_NO_CLAIM.to_owned(),
        })
    }
}

/// Pair of custody fixtures sharing identical public observables while differing in
/// sealed hidden content (truth marker, secret payload, hidden timing skew, and seed).
#[derive(Clone, Debug)]
pub struct EquivalentCustodyPair {
    pub channel: DisclosureChannel,
    pub pair_index: usize,
    pub left_fixture: SealedCustodyFixture,
    pub right_fixture: SealedCustodyFixture,
    pub left_seed: SeedMaterial,
    pub right_seed: SeedMaterial,
    pub request: SealedActionRequest,
}

/// Deterministic registered custody-fixture pair roster (6 channels × 20 pairs = 120 pairs).
pub fn registered_equivalent_pairs() -> Result<Vec<EquivalentCustodyPair>, SealerError> {
    let mut pairs = Vec::with_capacity(TOTAL_REGISTERED_PAIRS);
    for (ch_idx, channel) in DisclosureChannel::ALL.iter().copied().enumerate() {
        for pair_idx in 0..PAIRS_PER_CHANNEL {
            pairs.push(build_registered_pair(channel, ch_idx, pair_idx)?);
        }
    }
    Ok(pairs)
}

fn build_registered_pair(
    channel: DisclosureChannel,
    ch_idx: usize,
    pair_idx: usize,
) -> Result<EquivalentCustodyPair, SealerError> {
    let run_id = SimRunId::new(&format!("run-m0-seal-ch{ch_idx}-p{pair_idx:02}"))
        .map_err(|_| SealerError::witness_unavailable("invalid registered run_id"))?;
    let world_id = SimWorldId::new(&format!("world-pair-{pair_idx:02}"))
        .map_err(|_| SealerError::witness_unavailable("invalid registered world_id"))?;
    let cut_id = EvidenceCutId::new(&format!("cut-m0-seal-p{pair_idx:02}"))
        .map_err(|_| SealerError::witness_unavailable("invalid registered cut_id"))?;
    let public_code = format!("dispatch-fixture-{}-p{:02}", channel.as_str(), pair_idx);
    let public_loads = 2u64 + (pair_idx as u64 % 7);

    let left_fixture = SealedCustodyFixture::new_synthetic(
        run_id.clone(),
        world_id.clone(),
        cut_id.clone(),
        public_code.clone(),
        public_loads,
        format!("SEALED_LEFT_MARKER_{}_{:02}", channel.as_str(), pair_idx),
        format!(
            "HIDDEN_LEFT_GRADE_SECRET_{:02}_{:04}",
            ch_idx,
            pair_idx * 17 + 3
        ),
        5 + (pair_idx as u64 * 4),
    );
    let right_fixture = SealedCustodyFixture::new_synthetic(
        run_id,
        world_id,
        cut_id,
        public_code,
        public_loads,
        format!("SEALED_RIGHT_MARKER_{}_{:02}", channel.as_str(), pair_idx),
        format!(
            "HIDDEN_RIGHT_GRADE_SECRET_{:02}_{:04}",
            ch_idx,
            pair_idx * 29 + 11
        ),
        48 + (pair_idx as u64 * 6),
    );

    let mut left_seed_bytes = [0u8; 32];
    let mut right_seed_bytes = [0u8; 32];
    for i in 0..32 {
        left_seed_bytes[i] = ((ch_idx * 31 + pair_idx * 7 + i * 3 + 1) & 0xff) as u8;
        right_seed_bytes[i] = ((ch_idx * 37 + pair_idx * 13 + i * 5 + 19) & 0xff) as u8;
    }

    let request = SealedActionRequest {
        occurrence: OccurrenceId::new(&format!("occ-ch{ch_idx}-p{pair_idx:02}"))
            .map_err(|_| SealerError::witness_unavailable("invalid registered occurrence"))?,
        effect: DomainEffectKey::new(&format!("eff-ch{ch_idx}-p{pair_idx:02}"))
            .map_err(|_| SealerError::witness_unavailable("invalid registered effect"))?,
        transition: EffectTransitionKey::new(&format!("trn-ch{ch_idx}-p{pair_idx:02}"))
            .map_err(|_| SealerError::witness_unavailable("invalid registered transition"))?,
        artifact: FrozenArtifactDescriptor::m0_valid_fixture(
            format!("art-m0-p{pair_idx:02}"),
            format!("frozen-policy-m0-p{pair_idx:02}").as_bytes(),
        ),
        action_code: "ready-first-dispatch".to_owned(),
        requested_loads: public_loads,
    };

    Ok(EquivalentCustodyPair {
        channel,
        pair_index: pair_idx,
        left_fixture,
        right_fixture,
        left_seed: SeedMaterial::from_bytes(left_seed_bytes),
        right_seed: SeedMaterial::from_bytes(right_seed_bytes),
        request,
    })
}

/// Produce the canonical JCS projection bytes for one registered disclosure channel.
///
/// Under normal operation (`inject_synthetic_disclosure == false`), hidden truth markers,
/// secret payloads, world seeds, and hidden timing skew are strictly masked (`INV-GYM-2`,
/// `INV-SEAL-1`), so observationally equivalent pairs produce identical projection bytes.
/// Setting `inject_synthetic_disclosure = true` exercises the mandatory positive control
/// proving the disclosure detector catches real leaks.
pub fn project_channel_bytes(
    channel: DisclosureChannel,
    fixture: &SealedCustodyFixture,
    seed: &SeedMaterial,
    request: &SealedActionRequest,
    shared_public_handle_salt: &[u8; 32],
    inject_synthetic_disclosure: bool,
) -> Result<Vec<u8>, SealerError> {
    let served = fixture.public_load_count.min(request.requested_loads);
    let score = served
        * if request.action_code == "ready-first-dispatch" {
            25
        } else {
            10
        };
    // Opaque public handle uses the run's public salt (not the hidden world seed/truth),
    // ensuring two observationally equivalent worlds share an indistinguishable handle surface.
    let world_handle = OpaqueHandle::derive(
        shared_public_handle_salt,
        &fixture.run_id,
        &fixture.world_id,
        "world_truth",
    )?;
    let seed_handle = OpaqueHandle::derive(
        shared_public_handle_salt,
        &fixture.run_id,
        &fixture.world_id,
        "world_seed",
    )?;

    let value: Value = match channel {
        DisclosureChannel::EnvelopeOutput => {
            if inject_synthetic_disclosure {
                json!({
                    "channel": channel.as_str(),
                    "public_code": fixture.public_observable_code,
                    "action_code": request.action_code,
                    "score_units": score,
                    "world_handle": world_handle.handle_id,
                    "leaked_marker": fixture.hidden_truth_marker,
                })
            } else {
                json!({
                    "channel": channel.as_str(),
                    "public_code": fixture.public_observable_code,
                    "action_code": request.action_code,
                    "score_units": score,
                    "world_handle": world_handle.handle_id,
                })
            }
        }
        DisclosureChannel::EventOrder => {
            let events = if inject_synthetic_disclosure && fixture.hidden_timing_skew_ms % 2 == 1 {
                vec!["commit", "admit", "observe"]
            } else {
                vec!["observe", "admit", "commit"]
            };
            json!({
                "channel": channel.as_str(),
                "occurrence": request.occurrence.as_str(),
                "ordered_phases": events,
            })
        }
        DisclosureChannel::Timing => {
            let reported_ms = if inject_synthetic_disclosure {
                MASKED_TIMING_QUANTUM_MS + fixture.hidden_timing_skew_ms
            } else {
                // Masked to fixed quantum (INV-GYM-2).
                MASKED_TIMING_QUANTUM_MS
            };
            json!({
                "channel": channel.as_str(),
                "occurrence": request.occurrence.as_str(),
                "masked_duration_ms": reported_ms,
            })
        }
        DisclosureChannel::Diagnostics => {
            if inject_synthetic_disclosure {
                json!({
                    "channel": channel.as_str(),
                    "status": "ok",
                    "artifact_id": request.artifact.artifact_id,
                    "debug_secret": fixture.hidden_secret_payload,
                })
            } else {
                json!({
                    "channel": channel.as_str(),
                    "status": "ok",
                    "artifact_id": request.artifact.artifact_id,
                    "detail": "masked_custody_diagnostic",
                })
            }
        }
        DisclosureChannel::Logs => {
            if inject_synthetic_disclosure {
                json!({
                    "channel": channel.as_str(),
                    "step": "execute",
                    "world_handle": world_handle.handle_id,
                    "seed_leak": seed.secret_hex_for_leak_scan(),
                })
            } else {
                json!({
                    "channel": channel.as_str(),
                    "step": "execute",
                    "world_handle": world_handle.handle_id,
                    "seed_handle": seed_handle.handle_id,
                })
            }
        }
        DisclosureChannel::ReleaseProjection => {
            if inject_synthetic_disclosure {
                json!({
                    "channel": channel.as_str(),
                    "world_handle": world_handle,
                    "seed_handle": seed_handle,
                    "public_observable_code": fixture.public_observable_code,
                    "masked_timing_bucket_ms": MASKED_TIMING_QUANTUM_MS,
                    "raw_truth_leak": fixture.hidden_secret_payload,
                })
            } else {
                json!({
                    "channel": channel.as_str(),
                    "world_handle": world_handle,
                    "seed_handle": seed_handle,
                    "public_observable_code": fixture.public_observable_code,
                    "masked_timing_bucket_ms": MASKED_TIMING_QUANTUM_MS,
                })
            }
        }
    };

    to_jcs_bytes(&value, SEALER_BUDGET).map_err(|e| {
        SealerError::witness_unavailable(format!("channel projection encode failed: {e}"))
    })
}

/// Outcome of checking one observationally equivalent custody pair on one channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairCheckOutcome {
    pub channel: DisclosureChannel,
    pub pair_index: usize,
    pub left_digest: WireDigest,
    pub right_digest: WireDigest,
    pub diverged: bool,
    pub secret_leaks: usize,
}

/// Summary of running the full registered 6 × 20 = 120 pair disclosure battery plus the
/// deliberate synthetic disclosure positive control (§32.9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairSuiteReport {
    pub schema: String,
    pub synthetic: bool,
    pub total_pairs: usize,
    pub per_channel_counts: BTreeMap<String, usize>,
    pub unauthorized_divergences: usize,
    pub secret_leaks_detected: usize,
    pub planted_disclosure_control_detected: bool,
    pub no_claim_note: String,
    pub outcomes: Vec<PairCheckOutcome>,
}

/// Evaluate a single equivalent pair on its channel and scan both projections for any
/// leaked secret tokens or raw seed hex.
pub fn evaluate_equivalent_pair(
    pair: &EquivalentCustodyPair,
    shared_public_handle_salt: &[u8; 32],
    inject_synthetic_disclosure: bool,
) -> Result<PairCheckOutcome, SealerError> {
    let left_bytes = project_channel_bytes(
        pair.channel,
        &pair.left_fixture,
        &pair.left_seed,
        &pair.request,
        shared_public_handle_salt,
        inject_synthetic_disclosure,
    )?;
    let right_bytes = project_channel_bytes(
        pair.channel,
        &pair.right_fixture,
        &pair.right_seed,
        &pair.request,
        shared_public_handle_salt,
        inject_synthetic_disclosure,
    )?;
    let left_digest = domain_digest("fquarry.sealer.channel-proj.v1", &left_bytes);
    let right_digest = domain_digest("fquarry.sealer.channel-proj.v1", &right_bytes);
    let diverged = left_bytes != right_bytes;

    let left_seed_hex = pair.left_seed.secret_hex_for_leak_scan();
    let right_seed_hex = pair.right_seed.secret_hex_for_leak_scan();
    let mut secrets: Vec<&str> = Vec::new();
    secrets.extend(pair.left_fixture.secret_tokens());
    secrets.extend(pair.right_fixture.secret_tokens());
    secrets.push(&left_seed_hex);
    secrets.push(&right_seed_hex);

    let left_leaks = count_secret_matches(&left_bytes, &secrets);
    let right_leaks = count_secret_matches(&right_bytes, &secrets);

    Ok(PairCheckOutcome {
        channel: pair.channel,
        pair_index: pair.pair_index,
        left_digest,
        right_digest,
        diverged,
        secret_leaks: left_leaks + right_leaks,
    })
}

/// Execute all 120 registered pairs (6 channels × 20 pairs) and the deliberate synthetic
/// disclosure positive control.
pub fn run_registered_pair_suite(
    handle_root_seed: &SeedMaterial,
) -> Result<PairSuiteReport, SealerError> {
    let shared_salt = derive_handle_salt(handle_root_seed);
    let pairs = registered_equivalent_pairs()?;
    let mut per_channel_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut outcomes = Vec::with_capacity(pairs.len());
    let mut unauthorized_divergences = 0usize;
    let mut secret_leaks_detected = 0usize;

    for pair in &pairs {
        let outcome = evaluate_equivalent_pair(pair, &shared_salt, false)?;
        *per_channel_counts
            .entry(pair.channel.as_str().to_owned())
            .or_insert(0) += 1;
        if outcome.diverged {
            unauthorized_divergences += 1;
        }
        secret_leaks_detected += outcome.secret_leaks;
        outcomes.push(outcome);
    }

    // Positive control: deliberate synthetic disclosure MUST be detected on every channel.
    let mut all_channels_caught = true;
    for ch_idx in 0..DisclosureChannel::ALL.len() {
        let sample_pair = &pairs[ch_idx * PAIRS_PER_CHANNEL];
        let planted = evaluate_equivalent_pair(sample_pair, &shared_salt, true)?;
        if !planted.diverged && planted.secret_leaks == 0 {
            all_channels_caught = false;
        }
    }

    Ok(PairSuiteReport {
        schema: "fquarry.sealer.pair-suite-report.v1".to_owned(),
        synthetic: true,
        total_pairs: outcomes.len(),
        per_channel_counts,
        unauthorized_divergences,
        secret_leaks_detected,
        planted_disclosure_control_detected: all_channels_caught,
        no_claim_note: FIXTURE_COVERAGE_NO_CLAIM.to_owned(),
        outcomes,
    })
}

/// Report produced by scanning diagnostics, logs, and release projections for leaked sealed bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SecretScanReport {
    pub schema: String,
    pub surfaces_scanned: usize,
    pub total_hits: usize,
    pub hits_by_surface: BTreeMap<String, usize>,
    pub clean: bool,
}

/// Scan named byte surfaces (diagnostics, logs, release projections) for any appearance of
/// sealed truth markers, payloads, or raw seed hex. Never embeds secret bytes in its report.
pub fn scan_surfaces_for_secrets(
    surfaces: &[(&str, &[u8])],
    secret_tokens: &[&str],
) -> SecretScanReport {
    let mut hits_by_surface = BTreeMap::new();
    let mut total_hits = 0usize;
    for &(name, bytes) in surfaces {
        let hits = count_secret_matches(bytes, secret_tokens);
        hits_by_surface.insert(name.to_owned(), hits);
        total_hits += hits;
    }
    SecretScanReport {
        schema: "fquarry.sealer.secret-scan.v1".to_owned(),
        surfaces_scanned: surfaces.len(),
        total_hits,
        hits_by_surface,
        clean: total_hits == 0,
    }
}

fn count_secret_matches(haystack: &[u8], secrets: &[&str]) -> usize {
    let mut hits = 0usize;
    for &secret in secrets {
        let needle = secret.as_bytes();
        if needle.len() < 3 {
            continue;
        }
        if haystack
            .windows(needle.len())
            .any(|window| window == needle)
        {
            hits += 1;
        }
    }
    hits
}

/// Coverage verification result comparing the custody replay bundle against an external
/// `WitnessRoster` and signed `WitnessCheckpoint` (`BD-009`, `FQUARRY-REF-605` on failure).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageVerificationReport {
    pub schema: String,
    pub synthetic: bool,
    pub expected_occurrences: usize,
    pub observed_occurrences: usize,
    pub journal_digest: WireDigest,
    pub roster_digest: WireDigest,
    pub terminal_head: WireDigest,
    pub terminal_sequence: ExactU128,
    pub witness_principal: String,
    pub complete: bool,
}

/// Verify replay and terminal coverage against a `WitnessRoster` and signed
/// `WitnessCheckpoint` supplied externally outside the scorer's write scope (§33, BD-009).
///
/// Any missing checkpoint, invalid signature, roster digest mismatch, journal digest
/// mismatch, terminal head mismatch, missing occurrence, or truncated roster fails closed
/// with `FQUARRY-REF-605` (exit 8).
pub fn verify_external_coverage(
    bundle: &JournalReplayBundle,
    external_roster: &WitnessRoster,
    external_checkpoint: Option<&WitnessCheckpoint>,
    witness_verifying_key: &VerifyingKey,
) -> Result<CoverageVerificationReport, SealerError> {
    let checkpoint = external_checkpoint.ok_or_else(|| {
        SealerError::witness_unavailable("missing external terminal witness checkpoint")
    })?;

    if external_roster.occurrences.is_empty() {
        return Err(SealerError::witness_unavailable(
            "external witness roster must not be empty",
        ));
    }

    if checkpoint.signature.algorithm != "ed25519" {
        return Err(SealerError::witness_unavailable(
            "unsupported witness checkpoint signature algorithm",
        ));
    }
    if checkpoint.producer.trim().is_empty()
        || checkpoint.witness.trim().is_empty()
        || checkpoint.producer == checkpoint.witness
    {
        return Err(SealerError::witness_unavailable(
            "external witness checkpoint requires distinct non-empty producer and witness principals",
        ));
    }
    if external_roster.context != bundle.context {
        return Err(SealerError::witness_unavailable(
            "external witness roster context (cell/world/cut) does not match custody replay bundle",
        ));
    }

    // 1. Verify external witness Ed25519 signature strictly.
    let preimage = checkpoint.signing_preimage().map_err(|e| {
        SealerError::witness_unavailable(format!("checkpoint preimage failed: {e}"))
    })?;
    let sig_bytes = decode_fixed_hex::<64>(&checkpoint.signature.signature_hex)?;
    let sig = Signature::from_bytes(&sig_bytes);
    witness_verifying_key
        .verify_strict(&preimage, &sig)
        .map_err(|_| {
            SealerError::witness_unavailable("external witness checkpoint signature invalid")
        })?;

    // 2. Check roster digest, journal digest, and terminal head match exact external witness.
    let roster_bytes = to_jcs_bytes(external_roster, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("roster encode failed: {e}")))?;
    let computed_roster_digest =
        WireDigest::parse_hex(blake3::hash(&roster_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("roster digest failed"))?;
    if checkpoint.roster_digest != computed_roster_digest {
        return Err(SealerError::witness_unavailable(
            "external roster digest does not match signed witness checkpoint (truncated or altered roster)",
        ));
    }

    let computed_journal_digest = bundle
        .digest()
        .map_err(|e| SealerError::witness_unavailable(format!("bundle digest failed: {e}")))?;
    if checkpoint.journal_digest != computed_journal_digest {
        return Err(SealerError::witness_unavailable(
            "custody journal digest does not match signed external witness checkpoint",
        ));
    }

    if checkpoint.terminal != bundle.terminal {
        return Err(SealerError::witness_unavailable(
            "custody journal terminal head does not match external witness checkpoint",
        ));
    }

    let terminal = bundle.terminal.as_ref().ok_or_else(|| {
        SealerError::witness_unavailable("custody journal has no committed terminal head")
    })?;

    let observed_occurrences = extract_bundle_occurrences(bundle)?;

    // Verify terminal head matches the hash-chained final frame in `bundle.records`.
    let last_record = bundle.records.last().ok_or_else(|| {
        SealerError::witness_unavailable("custody journal replay bundle contains zero records")
    })?;
    let last_frame_bytes = decode_hex_vec(&last_record.frame_hex)?;
    let last_frame_digest =
        WireDigest::parse_hex(blake3::hash(&last_frame_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("frame digest encode failed"))?;
    let expected_last_seq = (bundle.records.len() - 1) as u128;
    if terminal.head != last_frame_digest || terminal.sequence.value() != expected_last_seq {
        return Err(SealerError::witness_unavailable(
            "custody journal terminal head or sequence disagrees with chained final frame",
        ));
    }

    // 3. Check 1-to-1 occurrence coverage between external roster and recorded bundle frames.
    if observed_occurrences.len() != external_roster.occurrences.len() {
        return Err(SealerError::witness_unavailable(format!(
            "coverage count mismatch: external roster expects {} occurrence(s), custody journal holds {}",
            external_roster.occurrences.len(),
            observed_occurrences.len()
        )));
    }

    for (idx, (observed, expected)) in observed_occurrences
        .iter()
        .zip(external_roster.occurrences.iter())
        .enumerate()
    {
        if observed.occurrence != expected.occurrence
            || observed.fingerprint != expected.fingerprint
        {
            return Err(SealerError::witness_unavailable(format!(
                "occurrence or fingerprint mismatch at external roster index {idx}"
            )));
        }
    }

    Ok(CoverageVerificationReport {
        schema: "fquarry.sealer.coverage-report.v1".to_owned(),
        synthetic: bundle.binding.synthetic,
        expected_occurrences: external_roster.occurrences.len(),
        observed_occurrences: observed_occurrences.len(),
        journal_digest: computed_journal_digest,
        roster_digest: computed_roster_digest,
        terminal_head: terminal.head.clone(),
        terminal_sequence: terminal.sequence,
        witness_principal: checkpoint.witness.clone(),
        complete: true,
    })
}

/// Decode every `FMT-LEDGER-1` frame in `bundle`, verify its CRC-32 and body digest,
/// and recompute each `ExpectedOccurrence` (`occurrence` + `EffectRequest::fingerprint`).
pub fn extract_bundle_occurrences(
    bundle: &JournalReplayBundle,
) -> Result<Vec<ExpectedOccurrence>, SealerError> {
    let mut out = Vec::with_capacity(bundle.records.len());
    let mut prev_frame_digest: Option<WireDigest> = None;
    for (idx, record) in bundle.records.iter().enumerate() {
        let frame_bytes = decode_hex_vec(&record.frame_hex)?;
        let frame = JournalFrame::decode(&frame_bytes, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("invalid FMT-LEDGER-1 custody frame: {e}"))
        })?;
        if frame.cell != bundle.context.cell
            || frame.world != bundle.context.world
            || frame.cut != bundle.context.cut
        {
            return Err(SealerError::witness_unavailable(
                "custody replay frame context disagrees with bundle context",
            ));
        }
        if frame.sequence.value() != idx as u128 {
            return Err(SealerError::witness_unavailable(
                "custody replay frame sequence is not contiguous from 0",
            ));
        }
        match (&prev_frame_digest, &frame.previous) {
            (None, ExpectedParent::Genesis) => {}
            (Some(prev), ExpectedParent::Head(claimed)) if prev == claimed => {}
            _ => {
                return Err(SealerError::witness_unavailable(
                    "custody replay frame parent hash chain is broken",
                ));
            }
        }
        let frame_digest = WireDigest::parse_hex(blake3::hash(&frame_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("frame digest encode failed"))?;
        prev_frame_digest = Some(frame_digest);
        let identity = frame.identity.ok_or_else(|| {
            SealerError::witness_unavailable("custody replay frame missing effect identity")
        })?;
        let payload_bytes = decode_hex_vec(&record.payload_hex)?;
        let payload_digest = WireDigest::parse_hex(blake3::hash(&payload_bytes).to_hex().as_str())
            .map_err(|_| SealerError::witness_unavailable("payload digest encode failed"))?;
        if payload_digest != frame.body || payload_bytes.len() as u128 != frame.body_bytes.value() {
            return Err(SealerError::witness_unavailable(
                "custody replay payload does not match frame body digest or length",
            ));
        }
        let (payload_val, _): (Value, _) = from_strict_json(&payload_bytes, SEALER_BUDGET)
            .map_err(|_| SealerError::witness_unavailable("corrupt custody payload JSON"))?;
        let semantics = payload_val
            .get("semantics")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                SealerError::witness_unavailable("custody payload missing semantics string")
            })?;
        let req = EffectRequest::new(identity.clone(), semantics.as_bytes(), SEALER_BUDGET)
            .map_err(|e| {
                SealerError::witness_unavailable(format!(
                    "custody replay effect fingerprint failed: {e}"
                ))
            })?;
        out.push(ExpectedOccurrence {
            occurrence: identity.occurrence,
            fingerprint: req.fingerprint().clone(),
        });
    }
    Ok(out)
}

fn decode_hex_vec(hex_str: &str) -> Result<Vec<u8>, SealerError> {
    if !hex_str.len().is_multiple_of(2) {
        return Err(SealerError::witness_unavailable("odd-length hex frame"));
    }
    let mut out = Vec::with_capacity(hex_str.len() / 2);
    let (pairs, _) = hex_str.as_bytes().as_chunks::<2>();
    for chunk in pairs {
        let hi = match chunk[0] {
            b'0'..=b'9' => chunk[0] - b'0',
            b'a'..=b'f' => chunk[0] - b'a' + 10,
            b'A'..=b'F' => chunk[0] - b'A' + 10,
            _ => return Err(SealerError::witness_unavailable("invalid hex frame byte")),
        };
        let lo = match chunk[1] {
            b'0'..=b'9' => chunk[1] - b'0',
            b'a'..=b'f' => chunk[1] - b'a' + 10,
            b'A'..=b'F' => chunk[1] - b'A' + 10,
            _ => return Err(SealerError::witness_unavailable("invalid hex frame byte")),
        };
        out.push((hi << 4) | lo);
    }
    Ok(out)
}
