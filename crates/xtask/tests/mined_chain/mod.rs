//! Mines short block chains at Bitcoin's regression-test target, which takes microseconds.
//! The live policy refuses them: they only exercise the rules around a proof.

use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{ANCHOR_POLICY, AnchorPolicy, BlockHeader, CompactBits};
use sha2::{Digest, Sha256};

const EASY_BITS: u32 = 0x207f_ffff;

/// Accepts chains from [`mine_on`]. Never a live policy.
pub const TEST_ANCHOR_POLICY: AnchorPolicy = AnchorPolicy {
    easiest_target: CompactBits(EASY_BITS),
    ..ANCHOR_POLICY
};

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// 13 linked headers above `merkle_root`, one second apart, whose headers 1 to 11 have the median time
/// `median`.
pub fn mine_on(merkle_root: [u8; 32], median: u32) -> Vec<BlockHeader> {
    let mut previous = [0u8; 32];
    let mut headers = Vec::new();
    for index in 0u32..13 {
        let mut raw = [0u8; 80];
        raw[4..36].copy_from_slice(&previous);
        raw[36..68].copy_from_slice(&merkle_root);
        raw[68..72].copy_from_slice(&(median - 6 + index).to_le_bytes());
        raw[72..76].copy_from_slice(&EASY_BITS.to_le_bytes());
        previous = (0u32..)
            .find_map(|nonce| {
                raw[76..80].copy_from_slice(&nonce.to_le_bytes());
                let hash = sha256(&sha256(&raw));
                (hash[31] < 0x7f).then_some(hash)
            })
            .unwrap();
        headers.push(BlockHeader(HexBytes(raw)));
    }
    headers
}
