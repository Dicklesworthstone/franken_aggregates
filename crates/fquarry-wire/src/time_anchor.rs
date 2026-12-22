//! Outside proof of time (BD-048.01, ADR-FCST-02).
//!
//! A proof shows that 32 bytes existed before a Bitcoin block was mined, and bounds that moment from
//! above with the headers of the blocks that followed. The check needs SHA-256 and nothing else: no
//! network, no clock, no file and no trusted party.
//!
//! It does not return the block height, because headers alone do not prove one, and it gives no lower
//! bound: the 32 bytes may be older than the block.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::exact::PosixNanos;
use crate::hex::HexBytes;
use crate::{WireError, WireErrorKind};

pub const TIME_ANCHOR_SCHEMA: &str = "fquarry.time_anchor.v1";

/// Number of later headers whose times are ranked. The result is wrong only if 6 of these 11 miners
/// stamped their blocks early.
const MEDIAN_SPAN: usize = 11;
/// The 12th header after the anchor. BD-037.01 uses its hash as public randomness.
const LATER_BLOCK: usize = 12;

const PROOF_BUDGET: DecodeBudget = DecodeBudget::new(1 << 20, 1 << 20, 4, 1_024);

/// The policy for every live check. `17085c24` is one quarter of the difficulty of the blocks mined
/// on 2026-12-22 (`17021709`, block 981103): without a floor, a cheap private chain would pass.
pub const ANCHOR_POLICY: AnchorPolicy = AnchorPolicy {
    easiest_target: CompactBits(0x1708_5c24),
    later_headers: 12,
    max_steps: 256,
    max_step_bytes: 4_096,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnchorPolicy {
    pub easiest_target: CompactBits,
    pub later_headers: u8,
    pub max_steps: u16,
    pub max_step_bytes: u16,
}

/// The `nBits` form of a proof-of-work target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompactBits(pub u32);

impl CompactBits {
    /// The target as a big-endian number. Zero, negative and overlong encodings have none.
    fn target(self) -> Option<[u8; 32]> {
        let [exponent, mantissa @ ..] = self.0.to_be_bytes();
        let end = usize::from(exponent);
        if mantissa == [0; 3] || mantissa[0] & 0x80 != 0 || !(3..=32).contains(&end) {
            return None;
        }
        let mut target = [0u8; 32];
        target[32 - end..35 - end].copy_from_slice(&mantissa);
        Some(target)
    }
}

/// One 80-byte Bitcoin block header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockHeader(pub HexBytes<80>);

impl BlockHeader {
    fn field<const N: usize>(&self, start: usize) -> [u8; N] {
        std::array::from_fn(|i| self.0.0[start + i])
    }

    fn previous(&self) -> [u8; 32] {
        self.field(4)
    }

    fn merkle_root(&self) -> [u8; 32] {
        self.field(36)
    }

    fn time(&self) -> u32 {
        u32::from_le_bytes(self.field(68))
    }

    fn bits(&self) -> CompactBits {
        CompactBits(u32::from_le_bytes(self.field(72)))
    }

    /// Double SHA-256 in header byte order. Block explorers print these bytes reversed.
    fn hash(&self) -> [u8; 32] {
        Sha256::digest(Sha256::digest(self.0.0)).into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorStep {
    Append(#[serde(with = "crate::hex::vec")] Vec<u8>),
    Prepend(#[serde(with = "crate::hex::vec")] Vec<u8>),
    Sha256,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeAnchorProof {
    pub schema: String,
    /// SHA-256 of the canonical manifest bytes.
    pub subject: HexBytes<32>,
    /// From `subject` to the Merkle root of `headers[0]`.
    pub steps: Vec<AnchorStep>,
    /// The anchoring block and the blocks after it.
    pub headers: Vec<BlockHeader>,
}

impl TimeAnchorProof {
    pub fn to_bytes(&self) -> Result<Vec<u8>, WireError> {
        to_jcs_bytes(self, PROOF_BUDGET)
    }

    /// Decode a stored proof. Bytes in any other than canonical form are refused.
    pub fn decode(raw: &[u8]) -> Result<Self, WireError> {
        decode_canonical(raw, PROOF_BUDGET)
    }

    /// BLAKE3 of the canonical proof bytes: the `proof_digest` that a witness signs.
    pub fn digest(&self) -> Result<HexBytes<32>, WireError> {
        Ok(HexBytes(*blake3::hash(&self.to_bytes()?).as_bytes()))
    }
}

/// Strictly decode `raw` and refuse it unless it is already canonical RFC 8785 JSON.
///
/// The decoded value is encoded again, so an omitted `null` field is refused as well.
pub(crate) fn decode_canonical<T: Serialize + serde::de::DeserializeOwned>(
    raw: &[u8],
    budget: DecodeBudget,
) -> Result<T, WireError> {
    let (value, _) = from_strict_json(raw, budget)?;
    if to_jcs_bytes(&value, budget)? != raw {
        return Err(WireError::new(
            WireErrorKind::PreimageMismatch,
            "stored JSON is not in canonical RFC 8785 form",
        ));
    }
    Ok(value)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnchorVerdict {
    /// The subject existed before this moment.
    pub upper_time_bound: PosixNanos,
    /// Hash of the anchoring block, in header byte order.
    pub anchor_block: HexBytes<32>,
    /// Hash of the 12th block after it, in header byte order.
    pub later_block: HexBytes<32>,
}

/// Check a proof against `policy`. Sizes are checked before anything is hashed.
pub fn verify_time_anchor(
    proof: &TimeAnchorProof,
    policy: &AnchorPolicy,
) -> Result<AnchorVerdict, WireError> {
    let refuse = |kind, message: String| Err(WireError::new(kind, message));
    if proof.schema != TIME_ANCHOR_SCHEMA {
        return refuse(
            WireErrorKind::UnsupportedSchemaVersion,
            format!("time proof schema must be `{TIME_ANCHOR_SCHEMA}`"),
        );
    }
    if proof.steps.is_empty() || proof.headers.is_empty() {
        return refuse(
            WireErrorKind::AnchorEmpty,
            "a time proof needs at least one step and one header".to_string(),
        );
    }
    if proof.steps.len() > usize::from(policy.max_steps) {
        return refuse(
            WireErrorKind::AnchorTooManySteps,
            format!("{} steps exceed {}", proof.steps.len(), policy.max_steps),
        );
    }
    let step_bytes = 1..=usize::from(policy.max_step_bytes);
    for (index, step) in proof.steps.iter().enumerate() {
        if let AnchorStep::Append(bytes) | AnchorStep::Prepend(bytes) = step
            && !step_bytes.contains(&bytes.len())
        {
            return refuse(
                WireErrorKind::AnchorStepLength,
                format!("step {index} carries {} bytes", bytes.len()),
            );
        }
    }
    let later_headers = usize::from(policy.later_headers);
    if later_headers < LATER_BLOCK || proof.headers.len() != later_headers + 1 {
        return refuse(
            WireErrorKind::AnchorHeaderCount,
            format!(
                "{} headers, but the rule needs the anchor and {} later ones",
                proof.headers.len(),
                later_headers.max(LATER_BLOCK)
            ),
        );
    }

    let mut message = proof.subject.0.to_vec();
    for step in &proof.steps {
        match step {
            AnchorStep::Append(bytes) => message.extend_from_slice(bytes),
            AnchorStep::Prepend(bytes) => message = [bytes.as_slice(), &message].concat(),
            AnchorStep::Sha256 => message = Sha256::digest(&message).to_vec(),
        }
    }
    if message != proof.headers[0].merkle_root() {
        return refuse(
            WireErrorKind::AnchorRootMismatch,
            "the steps do not lead to the Merkle root of the first header".to_string(),
        );
    }

    let easiest = policy.easiest_target.target();
    let mut hashes = Vec::with_capacity(proof.headers.len());
    for (index, header) in proof.headers.iter().enumerate() {
        if hashes.last().is_some_and(|last| *last != header.previous()) {
            return refuse(
                WireErrorKind::AnchorLinkBroken,
                format!("header {index} does not name the header before it"),
            );
        }
        // `None` sorts below every target, so an unreadable policy admits nothing.
        let target = match header.bits().target() {
            Some(target) if Some(target) <= easiest => target,
            _ => {
                return refuse(
                    WireErrorKind::AnchorTargetTooEasy,
                    format!("header {index} claims a target easier than the policy allows"),
                );
            }
        };
        let hash = header.hash();
        if !hash.iter().rev().le(target.iter()) {
            return refuse(
                WireErrorKind::AnchorWorkMissing,
                format!("header {index} misses its own target"),
            );
        }
        hashes.push(hash);
    }

    let mut times: Vec<u32> = proof.headers[1..=MEDIAN_SPAN]
        .iter()
        .map(BlockHeader::time)
        .collect();
    times.sort_unstable();
    Ok(AnchorVerdict {
        upper_time_bound: PosixNanos(i128::from(times[MEDIAN_SPAN / 2]) * 1_000_000_000),
        anchor_block: HexBytes(hashes[0]),
        later_block: HexBytes(hashes[LATER_BLOCK]),
    })
}
