//! Canonical JSON (RFC 8785 JCS) and BLAKE3-256 digest helpers.
//!
//! JCS canonicalization delegates directly to `fquarry_wire::canonical` (single shared
//! RFC 8785 JCS codec across the workspace, BD-003/BD-017) with zero duplicated JSON
//! canonicalization logic. All `Digest` values serialize as 64 lowercase hexadecimal chars.

use std::fmt;
use std::str::FromStr;

pub use fquarry_wire::canonical::{
    CANONICAL_JSON_V1, DEFAULT_PROTOCOL_DOMAIN_TAG, DecodeBudget, SignedJsonPayload,
    StrictJsonValue, canonicalize_jcs, from_strict_json, parse_strict_json, to_jcs_bytes,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Bounded decode/canonicalization budget for `xtask` evidence manifests and reports.
pub const XTASK_CANONICAL_BUDGET: DecodeBudget =
    DecodeBudget::new(16 * 1024 * 1024, 32 * 1024 * 1024, 64, 131_072);

/// 32-byte BLAKE3-256 digest rendered as 64 lowercase hexadecimal characters.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest([u8; 32]);

impl Digest {
    /// Compute the BLAKE3-256 digest of raw bytes.
    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    /// Compute the BLAKE3-256 digest of a domain-separated canonical payload.
    ///
    /// Prefix format: big-endian `u64` domain length + domain UTF-8 bytes + payload bytes.
    pub fn of_domain_bytes(domain: &str, payload: &[u8]) -> Self {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&(domain.len() as u64).to_be_bytes());
        hasher.update(domain.as_bytes());
        hasher.update(payload);
        Self(*hasher.finalize().as_bytes())
    }

    /// Return the underlying 32 bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Render as 64 lowercase hexadecimal characters.
    pub fn to_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for &b in &self.0 {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
        out
    }

    /// Strictly parse 64 lowercase hexadecimal characters.
    pub fn parse_hex(s: &str) -> Result<Self, String> {
        if s.len() != 64 {
            return Err(format!(
                "invalid BLAKE3 hex digest length: expected 64, got {}",
                s.len()
            ));
        }
        let mut bytes = [0u8; 32];
        let raw = s.as_bytes();
        // `s.len() == 64` above guarantees `raw[2 * i + 1]` is in bounds for every `i < 32`.
        for (i, slot) in bytes.iter_mut().enumerate() {
            let hi = decode_lower_hex(raw[2 * i])?;
            let lo = decode_lower_hex(raw[2 * i + 1])?;
            *slot = (hi << 4) | lo;
        }
        Ok(Self(bytes))
    }
}

fn decode_lower_hex(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(format!(
            "invalid lowercase hex byte 0x{b:02x} in BLAKE3 digest"
        )),
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Digest({})", self.to_hex())
    }
}

impl FromStr for Digest {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_hex(s)
    }
}

impl Serialize for Digest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Digest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse_hex(&s).map_err(serde::de::Error::custom)
    }
}

/// Encode any `Serialize` value into compact deterministic RFC 8785 JCS UTF-8 JSON bytes
/// via `fquarry_wire::canonical::to_jcs_bytes`.
pub fn to_canonical_json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    to_jcs_bytes(value, XTASK_CANONICAL_BUDGET).map_err(|e| e.to_string())
}

/// Encode any `Serialize` value into compact deterministic RFC 8785 JCS UTF-8 JSON string
/// via `fquarry_wire::canonical::to_jcs_bytes`.
pub fn to_canonical_json_string<T: Serialize>(value: &T) -> Result<String, String> {
    let bytes = to_canonical_json_bytes(value)?;
    String::from_utf8(bytes).map_err(|e| format!("utf8 encode error: {e}"))
}

/// Compute BLAKE3-256 over the canonical JSON bytes of `value`.
pub fn canonical_json_digest<T: Serialize>(value: &T) -> Result<Digest, String> {
    let bytes = to_canonical_json_bytes(value)?;
    Ok(Digest::of_bytes(&bytes))
}
