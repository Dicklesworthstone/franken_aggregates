//! Pure upcasts and versioned archival interpretation with interpretation-bound
//! output digests (`ADR-LEDGER-08`, Control V1, BD-058).
//!
//! Owns the canonical §13.4 `InterpretationSpec` type (single workspace owner).

use std::collections::BTreeSet;

use fquarry_core::ids::{EvidenceCutId, OccurrenceId};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use serde::{Deserialize, Serialize};

use crate::journal::VerifiedJournal;
use crate::replay::budget::{ReplayBudget, ReplayBudgetError, ReplayBudgetMeter, ReplayFault};

pub const ARCHIVAL_DECODER_V1: &str = "fquarry-ledger-reader-0.1.0";
pub const UPCAST_IDENTITY_V1: &str = "identity_v1";
pub const UPCAST_QUANTUM_SPLIT_HALF_ST_V2: &str = "quantum_split_half_st_v2";
pub const RULE_QUANTUM_1_ST_V1: &str = "reporting_quantum_1_st_v1";
pub const RULE_QUANTUM_0_5_ST_V2: &str = "reporting_quantum_0_5_st_v2";

/// Verbatim §13.4 `InterpretationSpec` (single workspace owner).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterpretationSpec {
    pub decoder: String,
    pub upcasts: Vec<String>,
    pub rules: String,
}

impl InterpretationSpec {
    pub fn canonical_jcs_bytes(&self) -> Result<Vec<u8>, fquarry_wire::WireError> {
        to_jcs_bytes(self, DecodeBudget::new(65536, 65536, 16, 1024))
    }

    pub fn digest(&self) -> Result<WireDigest, fquarry_wire::WireError> {
        let bytes = self.canonical_jcs_bytes()?;
        Ok(
            WireDigest::parse_hex(blake3::hash(&bytes).to_hex().as_str())
                .expect("BLAKE3 emits canonical digest"),
        )
    }

    /// Validate decoder identity, pure upcast chain, and consistency with economic rules.
    pub fn validate(&self) -> Result<ExactRatio, &'static str> {
        if self.decoder != ARCHIVAL_DECODER_V1 {
            return Err("unknown or unsupported archival decoder version");
        }
        if self.upcasts.is_empty() {
            return Err("archival interpretation requires at least one registered upcast");
        }
        let mut seen = BTreeSet::new();
        for upcast in &self.upcasts {
            if !seen.insert(upcast.as_str()) {
                return Err("duplicate archival upcast in InterpretationSpec");
            }
            match upcast.as_str() {
                UPCAST_IDENTITY_V1 | UPCAST_QUANTUM_SPLIT_HALF_ST_V2 => {}
                _ => return Err("unknown archival upcast step"),
            }
        }
        match self.rules.as_str() {
            RULE_QUANTUM_1_ST_V1 => {
                if self.upcasts.len() != 1 || self.upcasts[0] != UPCAST_IDENTITY_V1 {
                    return Err("upcast chain does not match reporting_quantum_1_st_v1 rules");
                }
                ExactRatio::reduced(1, 1).map_err(|_| "ratio")
            }
            RULE_QUANTUM_0_5_ST_V2 => {
                if self.upcasts.len() != 2
                    || self.upcasts[0] != UPCAST_IDENTITY_V1
                    || self.upcasts[1] != UPCAST_QUANTUM_SPLIT_HALF_ST_V2
                {
                    return Err("upcast chain does not match reporting_quantum_0_5_st_v2 rules");
                }
                ExactRatio::reduced(1, 2).map_err(|_| "ratio")
            }
            _ => Err("unknown archival economic rule version"),
        }
    }
}

/// Immutable archived physical event whose source ID, canonical bytes, validity,
/// observed/recorded times, and known-at cut are strictly preserved by pure upcasts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivedPhysicalEvent {
    pub source_id: String,
    pub canonical_bytes_hex: String,
    pub mass_short_tons: ExactRatio,
    pub valid_at: PosixNanos,
    pub observed_at: PosixNanos,
    pub recorded_at: PosixNanos,
    pub original_cut: EvidenceCutId,
}

/// Interpretation-bound projection output (`ADR-LEDGER-08`, Control V1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VersionedReplayProjection {
    pub source_id: String,
    pub canonical_bytes_hex: String,
    pub mass_short_tons: ExactRatio,
    pub valid_at: PosixNanos,
    pub observed_at: PosixNanos,
    pub recorded_at: PosixNanos,
    pub original_cut: EvidenceCutId,
    pub source_head: WireDigest,
    pub interpretation: InterpretationSpec,
    pub quantum_size_short_tons: ExactRatio,
    pub reporting_quanta: u128,
    pub output_digest: WireDigest,
}

/// Strict canonical payload encoded inside `ArchivedPhysicalEvent.canonical_bytes_hex`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct CanonicalPhysicalPayload {
    /// Exact integer short tons (`{"st":3}`).
    st: i128,
}

/// Decode and authenticate `event.canonical_bytes_hex` under `budget`, returning the exact
/// decoded bytes and physical mass derived solely from those canonical bytes.
fn decode_and_authenticate_canonical_bytes(
    event: &ArchivedPhysicalEvent,
    budget: ReplayBudget,
) -> Result<(Vec<u8>, ExactRatio), ReplayBudgetError> {
    if event.source_id.trim().is_empty() {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "archived event source_id must be non-empty",
        ));
    }
    let hex_raw = event.canonical_bytes_hex.as_bytes();
    if hex_raw.is_empty() || !hex_raw.len().is_multiple_of(2) {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "archived canonical_bytes_hex must be non-empty even-length lowercase hex",
        ));
    }
    if hex_raw.len() as u64 > budget.encoded_bytes {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            format!(
                "archived canonical_bytes_hex length {} exceeds encoded_bytes budget {}",
                hex_raw.len(),
                budget.encoded_bytes
            ),
        ));
    }
    let decoded_len = hex_raw.len() / 2;
    if decoded_len as u64 > budget.decoded_bytes {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            format!(
                "archived decoded byte length {decoded_len} exceeds decoded_bytes budget {}",
                budget.decoded_bytes
            ),
        ));
    }

    let mut decoded = Vec::with_capacity(decoded_len);
    for i in 0..decoded_len {
        let hi = hex_nibble(hex_raw[2 * i]).ok_or_else(|| {
            ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                "invalid lowercase hex digit in canonical_bytes_hex",
            )
        })?;
        let lo = hex_nibble(hex_raw[2 * i + 1]).ok_or_else(|| {
            ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                "invalid lowercase hex digit in canonical_bytes_hex",
            )
        })?;
        decoded.push((hi << 4) | lo);
    }

    let wire_budget = DecodeBudget::new(
        usize::try_from(budget.encoded_bytes)
            .unwrap_or(usize::MAX)
            .min(256 * 1024),
        usize::try_from(budget.decoded_bytes)
            .unwrap_or(usize::MAX)
            .min(256 * 1024),
        usize::try_from(budget.nesting)
            .unwrap_or(usize::MAX)
            .min(32),
        1024,
    );
    let (payload, canonical): (CanonicalPhysicalPayload, Vec<u8>) =
        from_strict_json(&decoded, wire_budget).map_err(|e| {
            ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                format!(
                    "archived canonical_bytes_hex failed strict JSON decode: {}",
                    e.message
                ),
            )
        })?;
    if canonical != decoded {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "archived canonical_bytes_hex is not in canonical JCS form",
        ));
    }
    if payload.st < 0 {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "negative archived mass in canonical bytes",
        ));
    }
    let decoded_mass = ExactRatio::reduced(payload.st, 1).map_err(|_| {
        ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "invalid ratio from decoded canonical mass",
        )
    })?;
    if decoded_mass != event.mass_short_tons {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            format!(
                "archived mass_short_tons ({}) does not match decoded canonical_bytes_hex ({})",
                event.mass_short_tons.num(),
                payload.st
            ),
        ));
    }
    Ok((decoded, decoded_mass))
}

/// Replay an archived physical event under a named [`InterpretationSpec`] and explicit
/// [`ReplayBudget`] (`ADR-LEDGER-08`, `G-REPLAY-BUDGET-1`).
///
/// Decodes and authenticates `event.canonical_bytes_hex`, derives the physical quantity
/// strictly from those decoded bytes (rejecting any mismatch with `event.mass_short_tons`),
/// validates `spec.decoder` and `spec.upcasts`, executes the pure upcast chain under the
/// checked-arithmetic budget, and binds `(interpretation, source_head, original_cut, event,
/// reporting_quanta)` into the output BLAKE3 digest.
pub fn replay_archived_event_with_budget(
    event: &ArchivedPhysicalEvent,
    spec: &InterpretationSpec,
    source_head: &WireDigest,
    budget: ReplayBudget,
) -> Result<VersionedReplayProjection, ReplayBudgetError> {
    let mut meter = ReplayBudgetMeter::new(budget)?;
    let quantum_size = spec
        .validate()
        .map_err(|msg| ReplayBudgetError::from_fault(ReplayFault::DecodeBudget, msg))?;

    let (_decoded_bytes, decoded_mass) = decode_and_authenticate_canonical_bytes(event, budget)?;

    // Execute the validated pure upcast chain on the decoded physical mass (charging checked arithmetic).
    let mut reporting_quanta_i128 = decoded_mass.num();
    for upcast in &spec.upcasts {
        match upcast.as_str() {
            UPCAST_IDENTITY_V1 => {
                reporting_quanta_i128 = meter.checked_add_i128(reporting_quanta_i128, 0)?;
            }
            UPCAST_QUANTUM_SPLIT_HALF_ST_V2 => {
                reporting_quanta_i128 =
                    meter.checked_add_i128(reporting_quanta_i128, reporting_quanta_i128)?;
            }
            _ => {
                return Err(ReplayBudgetError::from_fault(
                    ReplayFault::DecodeBudget,
                    "unknown archival upcast step",
                ));
            }
        }
    }

    // Cross-check exact ratio division against the upcast result.
    let num = (decoded_mass.num() as u128)
        .checked_mul(quantum_size.den())
        .ok_or_else(|| ReplayBudgetError::arithmetic_overflow("quantum numerator overflow"))?;
    let den = decoded_mass
        .den()
        .checked_mul(quantum_size.num() as u128)
        .ok_or_else(|| ReplayBudgetError::arithmetic_overflow("quantum denominator overflow"))?;
    if den == 0 || !num.is_multiple_of(den) {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "archived mass is not an exact integer multiple of reporting quantum",
        ));
    }
    let reporting_quanta = num / den;
    if u128::try_from(reporting_quanta_i128).ok() != Some(reporting_quanta) {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "upcast quanta output disagrees with exact rule ratio",
        ));
    }

    #[derive(Serialize)]
    struct DigestPreimage<'a> {
        source_id: &'a str,
        canonical_bytes_hex: &'a str,
        mass_short_tons: ExactRatio,
        valid_at: PosixNanos,
        observed_at: PosixNanos,
        recorded_at: PosixNanos,
        original_cut: &'a EvidenceCutId,
        source_head: &'a WireDigest,
        interpretation: &'a InterpretationSpec,
        quantum_size_short_tons: ExactRatio,
        reporting_quanta: u128,
    }
    let preimage_bytes = to_jcs_bytes(
        &DigestPreimage {
            source_id: &event.source_id,
            canonical_bytes_hex: &event.canonical_bytes_hex,
            mass_short_tons: decoded_mass,
            valid_at: event.valid_at,
            observed_at: event.observed_at,
            recorded_at: event.recorded_at,
            original_cut: &event.original_cut,
            source_head,
            interpretation: spec,
            quantum_size_short_tons: quantum_size,
            reporting_quanta,
        },
        DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096),
    )
    .map_err(|_| {
        ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "projection digest encoding failed",
        )
    })?;
    let output_digest = WireDigest::parse_hex(blake3::hash(&preimage_bytes).to_hex().as_str())
        .expect("BLAKE3 emits canonical digest");

    Ok(VersionedReplayProjection {
        source_id: event.source_id.clone(),
        canonical_bytes_hex: event.canonical_bytes_hex.clone(),
        mass_short_tons: decoded_mass,
        valid_at: event.valid_at,
        observed_at: event.observed_at,
        recorded_at: event.recorded_at,
        original_cut: event.original_cut.clone(),
        source_head: source_head.clone(),
        interpretation: spec.clone(),
        quantum_size_short_tons: quantum_size,
        reporting_quanta,
        output_digest,
    })
}

/// Replay an archived physical event under a named [`InterpretationSpec`] (`ADR-LEDGER-08`)
/// using the default ledger [`ReplayBudget`].
pub fn replay_archived_event(
    event: &ArchivedPhysicalEvent,
    spec: &InterpretationSpec,
    source_head: &WireDigest,
) -> Result<VersionedReplayProjection, &'static str> {
    replay_archived_event_with_budget(event, spec, source_head, ReplayBudget::default_ledger())
        .map_err(|err| {
            // Preserve concise static error diagnostics for legacy `&'static str` callers.
            if err.message.contains("decoder") {
                "unknown or unsupported archival decoder version"
            } else if err.message.contains("upcast") {
                "invalid archival upcast chain"
            } else if err.message.contains("rule version") {
                "unknown archival economic rule version"
            } else if err.message.contains("does not match decoded") {
                "archived mass_short_tons does not match decoded canonical_bytes_hex"
            } else if err.message.contains("negative") {
                "negative archived mass"
            } else if err.message.contains("canonical_bytes_hex") {
                "invalid or non-canonical archived canonical_bytes_hex"
            } else if err.message.contains("multiple of reporting quantum") {
                "archived mass is not an exact integer multiple of reporting quantum"
            } else {
                "archival replay failed validation or budget check"
            }
        })
}

/// Replay an archived physical event authenticated directly against a [`VerifiedJournal`]
/// frame at `occurrence`: verifies the journal cut, binds `source_head` to the verified tip,
/// confirms the journal frame's canonical semantic payload bytes match `canonical_bytes_hex`,
/// and enforces `budget`.
pub fn replay_archived_event_from_journal(
    journal: &VerifiedJournal,
    occurrence: &OccurrenceId,
    event: &ArchivedPhysicalEvent,
    spec: &InterpretationSpec,
    budget: ReplayBudget,
) -> Result<VersionedReplayProjection, ReplayBudgetError> {
    let tip = journal.tip().ok_or_else(|| {
        ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "verified journal has no committed head for archival replay",
        )
    })?;
    if journal.context().cut() != &event.original_cut {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "archived event original_cut differs from verified journal context cut",
        ));
    }
    let entry = journal
        .entries()
        .iter()
        .find(|e| !e.is_alias() && &e.request().identity().occurrence == occurrence)
        .ok_or_else(|| {
            ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                "archived occurrence not found in verified journal prefix",
            )
        })?;
    let (decoded_bytes, _) = decode_and_authenticate_canonical_bytes(event, budget)?;
    if entry.request().body() != decoded_bytes.as_slice() {
        return Err(ReplayBudgetError::from_fault(
            ReplayFault::DecodeBudget,
            "archived canonical_bytes_hex does not match verified journal frame semantic bytes",
        ));
    }
    replay_archived_event_with_budget(event, spec, tip.digest(), budget)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}
