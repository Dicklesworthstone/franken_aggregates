//! Pure upcasts and versioned archival interpretation with interpretation-bound
//! output digests (`ADR-LEDGER-08`, Control V1, BD-058).
//!
//! Owns the canonical §13.4 `InterpretationSpec` type (single workspace owner).

use fquarry_core::ids::EvidenceCutId;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use serde::{Deserialize, Serialize};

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
        Ok(WireDigest::parse_hex(blake3::hash(&bytes).to_hex().as_str())
            .expect("BLAKE3 emits canonical digest"))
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

/// Replay an archived physical event under a named [`InterpretationSpec`] (`ADR-LEDGER-08`).
///
/// Pure upcast rules:
/// - `rules == "reporting_quantum_1_st_v1"` -> `1 st / quantum` (`3 st -> 3 quanta`)
/// - `rules == "reporting_quantum_0_5_st_v2"` -> `1/2 st / quantum` (`3 st -> 6 quanta`)
///
/// Preserves exact source ID, canonical bytes, validity/observed/recorded times, and original
/// cut, and binds `(interpretation, source_head, original_cut, event, reporting_quanta)` into
/// the output BLAKE3 digest!
pub fn replay_archived_event(
    event: &ArchivedPhysicalEvent,
    spec: &InterpretationSpec,
    source_head: &WireDigest,
) -> Result<VersionedReplayProjection, &'static str> {
    let quantum_size = match spec.rules.as_str() {
        "reporting_quantum_1_st_v1" => ExactRatio::reduced(1, 1).map_err(|_| "ratio")?,
        "reporting_quantum_0_5_st_v2" => ExactRatio::reduced(1, 2).map_err(|_| "ratio")?,
        _ => return Err("unknown archival economic rule version"),
    };

    // Exact division: (mass_num / mass_den) / (q_num / q_den) = (mass_num * q_den) / (mass_den * q_num)
    if event.mass_short_tons.num() < 0 {
        return Err("negative archived mass");
    }
    let num = (event.mass_short_tons.num() as u128)
        .checked_mul(quantum_size.den())
        .ok_or("quantum numerator overflow")?;
    let den = event
        .mass_short_tons
        .den()
        .checked_mul(quantum_size.num() as u128)
        .ok_or("quantum denominator overflow")?;
    if den == 0 || !num.is_multiple_of(den) {
        return Err("archived mass is not an exact integer multiple of reporting quantum");
    }
    let reporting_quanta = num / den;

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
            mass_short_tons: event.mass_short_tons,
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
    .map_err(|_| "projection digest encoding failed")?;
    let output_digest = WireDigest::parse_hex(blake3::hash(&preimage_bytes).to_hex().as_str())
        .expect("BLAKE3 emits canonical digest");

    Ok(VersionedReplayProjection {
        source_id: event.source_id.clone(),
        canonical_bytes_hex: event.canonical_bytes_hex.clone(),
        mass_short_tons: event.mass_short_tons,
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
