//! FMT-LEDGER-1 framing and canonical journal metadata (BD-008, §13.4).
//!
//! The CRC detects incomplete or damaged framing; it is not authentication.
//! A journal reader must also check the full BLAKE3 address, body bytes, sequence,
//! predecessor, writer epoch and independently expected context.

use fquarry_core::ids::{EvidenceCutId, WorldRef};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::ExpectedParent;
use serde::{Deserialize, Serialize};

use crate::CasError;
use crate::effect::{EffectIdentity, EffectPhase, FrameDisposition};

pub const JOURNAL_FRAME_SCHEMA_V1: &str = "fquarry.journal-frame.v1";
pub const FRAME_MAGIC: &[u8; 4] = b"FQRY";
pub const FRAME_VERSION: u16 = 1;
pub const FRAME_HEADER_BYTES: usize = 14;
pub const FRAME_OVERHEAD_BYTES: usize = FRAME_HEADER_BYTES + 4;

/// Immutable metadata whose body remains separately content addressed.
///
/// Exact counters are canonical decimal strings in the JCS payload, constrained
/// to u64. Sequence zero has an explicit genesis parent. The CRC lives in the
/// binary trailer, outside this payload, to avoid a self-referential checksum.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalFrame {
    pub schema: String,
    pub cell: String,
    pub world: WorldRef,
    pub cut: EvidenceCutId,
    pub epoch: ExactU128,
    pub sequence: ExactU128,
    pub previous: ExpectedParent,
    pub body: WireDigest,
    pub body_bytes: ExactU128,
    pub disposition: FrameDisposition,
    pub identity: Option<EffectIdentity>,
}

impl JournalFrame {
    /// Check local schema and shape invariants. This does not admit an effect or
    /// establish the validity of a parent, epoch, scope, or body on disk.
    pub fn validate(&self) -> Result<(), CasError> {
        if self.schema != JOURNAL_FRAME_SCHEMA_V1 {
            return Err(CasError::Integrity("unsupported journal frame schema"));
        }
        if self.cell.is_empty()
            || self.cell.len() > 1024
            || self
                .cell
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(CasError::Integrity("invalid journal cell identity"));
        }
        if self.epoch.value() == 0 || self.epoch.value() > u64::MAX as u128 {
            return Err(CasError::Integrity("writer epoch is outside 1..=u64::MAX"));
        }
        if self.sequence.value() > u64::MAX as u128 || self.body_bytes.value() > u64::MAX as u128 {
            return Err(CasError::Integrity("journal counter exceeds u64"));
        }
        if (self.sequence.value() == 0) != matches!(self.previous, ExpectedParent::Genesis) {
            return Err(CasError::Integrity(
                "journal sequence and genesis parent disagree",
            ));
        }
        if self.disposition == FrameDisposition::Compensated && self.identity.is_none() {
            return Err(CasError::Integrity("compensation has no effect identity"));
        }
        if let Some(identity) = &self.identity
            && self.disposition.has_effect()
        {
            if (identity.phase == EffectPhase::Corrected)
                != (self.disposition == FrameDisposition::Compensated)
            {
                return Err(CasError::Integrity(
                    "journal effect phase and disposition disagree",
                ));
            }
            if identity.phase == EffectPhase::Corrected && identity.predecessor.is_none() {
                return Err(CasError::Integrity("compensation has no predecessor"));
            }
            if identity.predecessor.as_ref() == Some(&identity.transition) {
                return Err(CasError::Integrity("journal effect is its own predecessor"));
            }
        }
        Ok(())
    }

    /// Encode magic, version and payload length, then JCS metadata and CRC-32.
    /// The encoded-byte budget includes all eighteen framing bytes.
    pub fn encode(&self, budget: DecodeBudget) -> Result<Vec<u8>, CasError> {
        self.validate()?;
        let payload_budget = payload_budget(budget)?;
        self.check_field_strings(payload_budget)?;
        let payload = to_jcs_bytes(self, payload_budget)?;
        let payload_length = u64::try_from(payload.len())
            .map_err(|_| CasError::BudgetExceeded("frame payload length exceeds u64"))?;
        let total = payload
            .len()
            .checked_add(FRAME_OVERHEAD_BYTES)
            .ok_or(CasError::BudgetExceeded("frame byte count overflow"))?;
        if total > budget.max_encoded_bytes {
            return Err(CasError::BudgetExceeded("frame exceeds its byte budget"));
        }
        let mut encoded = Vec::with_capacity(total);
        encoded.extend_from_slice(FRAME_MAGIC);
        encoded.extend_from_slice(&FRAME_VERSION.to_be_bytes());
        encoded.extend_from_slice(&payload_length.to_be_bytes());
        encoded.extend_from_slice(&payload);
        let crc = crc32_iso_hdlc(&encoded);
        encoded.extend_from_slice(&crc.to_be_bytes());
        Ok(encoded)
    }

    /// Decode exactly one complete frame. No prefix recovery or tail skipping is
    /// permitted here; the journal decides whether a tail was ever committed.
    pub fn decode(raw: &[u8], budget: DecodeBudget) -> Result<Self, CasError> {
        if raw.len() > budget.max_encoded_bytes {
            return Err(CasError::BudgetExceeded("frame exceeds its byte budget"));
        }
        if raw.len() < FRAME_OVERHEAD_BYTES {
            return Err(CasError::Integrity("truncated journal frame"));
        }
        if &raw[..4] != FRAME_MAGIC {
            return Err(CasError::Integrity("invalid journal frame magic"));
        }
        if u16::from_be_bytes([raw[4], raw[5]]) != FRAME_VERSION {
            return Err(CasError::Integrity("unsupported journal frame version"));
        }
        let declared = u64::from_be_bytes([
            raw[6], raw[7], raw[8], raw[9], raw[10], raw[11], raw[12], raw[13],
        ]);
        let payload_length = usize::try_from(declared)
            .map_err(|_| CasError::BudgetExceeded("frame length is not representable"))?;
        let expected = payload_length
            .checked_add(FRAME_OVERHEAD_BYTES)
            .ok_or(CasError::BudgetExceeded("frame length overflow"))?;
        if expected > budget.max_encoded_bytes {
            return Err(CasError::BudgetExceeded(
                "declared frame exceeds its byte budget",
            ));
        }
        if expected != raw.len() {
            return Err(CasError::Integrity("journal frame byte length mismatch"));
        }
        let crc_start = raw.len() - 4;
        let supplied_crc = u32::from_be_bytes([
            raw[crc_start],
            raw[crc_start + 1],
            raw[crc_start + 2],
            raw[crc_start + 3],
        ]);
        if crc32_iso_hdlc(&raw[..crc_start]) != supplied_crc {
            return Err(CasError::Integrity("journal frame checksum mismatch"));
        }
        let payload = &raw[FRAME_HEADER_BYTES..crc_start];
        let payload_budget = payload_budget(budget)?;
        let (frame, canonical): (Self, Vec<u8>) = from_strict_json(payload, payload_budget)?;
        if canonical != payload {
            return Err(CasError::Integrity(
                "journal frame payload is not canonical JCS",
            ));
        }
        frame.validate()?;
        // serde may accept positional structs or alternate enum spellings. A
        // single wire shape is required for each immutable metadata value.
        if to_jcs_bytes(&frame, payload_budget)? != payload {
            return Err(CasError::Integrity(
                "journal frame has a noncanonical wire shape",
            ));
        }
        Ok(frame)
    }

    fn check_field_strings(&self, budget: DecodeBudget) -> Result<(), CasError> {
        // Core IDs intentionally have no global length limit. Bound their total
        // storage and JSON escaping before the serializer copies any of them.
        // Fixed field names, punctuation and bounded counters are subsequently
        // checked by the canonical codec's exact encoded/decoded budgets.
        let mut decoded = 0_usize;
        let mut encoded = 0_usize;
        let mut charge = |value: &str| -> Result<(), CasError> {
            decoded = decoded
                .checked_add(value.len())
                .ok_or(CasError::BudgetExceeded(
                    "journal string byte count overflow",
                ))?;
            if decoded > budget.max_decoded_bytes || decoded > budget.max_encoded_bytes {
                return Err(CasError::BudgetExceeded(
                    "journal field strings exceed budget",
                ));
            }
            let escaped = value.bytes().try_fold(2_usize, |total, byte| {
                let width = match byte {
                    b'"' | b'\\' => 2,
                    0..=0x1f => 6,
                    _ => 1,
                };
                total.checked_add(width)
            });
            encoded = encoded
                .checked_add(escaped.ok_or(CasError::BudgetExceeded(
                    "journal escaped string byte count overflow",
                ))?)
                .ok_or(CasError::BudgetExceeded(
                    "journal escaped byte count overflow",
                ))?;
            if encoded > budget.max_encoded_bytes {
                return Err(CasError::BudgetExceeded(
                    "journal escaped strings exceed budget",
                ));
            }
            Ok(())
        };
        for value in [
            self.schema.as_str(),
            self.cell.as_str(),
            self.cut.as_str(),
            self.body.as_str(),
        ] {
            charge(value)?;
        }
        match &self.world {
            WorldRef::Sim(run, world) => {
                charge(run.as_str())?;
                charge(world.as_str())?;
            }
            WorldRef::Replay(cut) => charge(cut.as_str())?,
            WorldRef::Shadow(tenant, grant) => {
                charge(tenant.as_str())?;
                charge(grant.as_str())?;
            }
            WorldRef::Reality(cut) => charge(cut.as_str())?,
        }
        if let ExpectedParent::Head(parent) = &self.previous {
            charge(parent.as_str())?;
        }
        if let Some(identity) = &self.identity {
            charge(identity.occurrence.as_str())?;
            charge(identity.effect.as_str())?;
            charge(identity.transition.as_str())?;
            if let Some(predecessor) = &identity.predecessor {
                charge(predecessor.as_str())?;
            }
        }
        Ok(())
    }
}

/// Full BLAKE3-256 identity of the complete framed bytes, including the CRC.
/// Computing an address alone neither validates a frame nor authenticates it.
pub fn frame_digest(encoded: &[u8]) -> Result<WireDigest, CasError> {
    WireDigest::parse_hex(blake3::hash(encoded).to_hex().as_str()).map_err(CasError::from)
}

fn payload_budget(mut budget: DecodeBudget) -> Result<DecodeBudget, CasError> {
    budget.max_encoded_bytes = budget
        .max_encoded_bytes
        .checked_sub(FRAME_OVERHEAD_BYTES)
        .ok_or(CasError::BudgetExceeded(
            "frame budget cannot hold its header",
        ))?;
    Ok(budget)
}

/// CRC-32/ISO-HDLC: reflected polynomial 0xedb88320, init and xorout 0xffffffff.
fn crc32_iso_hdlc(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320_u32 & 0_u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::crc32_iso_hdlc;

    #[test]
    fn crc32_matches_iso_hdlc_check_vector() {
        // Published CRC-32/ISO-HDLC check value; not derived from this codec.
        assert_eq!(crc32_iso_hdlc(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32_iso_hdlc(b""), 0);
    }
}
