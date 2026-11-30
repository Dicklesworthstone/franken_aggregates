//! Canonical JSON (RFC 8785 JCS-compatible) and BLAKE3-256 digest helpers.
//!
//! All `Digest` values serialize as 64 lowercase hexadecimal characters.
//! Canonical JSON sorts object keys by UTF-16 code units, emits compact UTF-8,
//! and rejects non-finite numbers and negative zero.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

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

/// Encode any `Serialize` value into compact deterministic RFC 8785 JCS UTF-8 JSON bytes.
pub fn to_canonical_json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let val = serde_json::to_value(value).map_err(|e| format!("json serialize error: {e}"))?;
    let mut buf = Vec::new();
    write_canonical_value(&val, &mut buf)?;
    Ok(buf)
}

/// Encode any `Serialize` value into compact deterministic RFC 8785 JCS UTF-8 JSON string.
pub fn to_canonical_json_string<T: Serialize>(value: &T) -> Result<String, String> {
    let bytes = to_canonical_json_bytes(value)?;
    String::from_utf8(bytes).map_err(|e| format!("utf8 encode error: {e}"))
}

/// Compute BLAKE3-256 over the canonical JSON bytes of `value`.
pub fn canonical_json_digest<T: Serialize>(value: &T) -> Result<Digest, String> {
    let bytes = to_canonical_json_bytes(value)?;
    Ok(Digest::of_bytes(&bytes))
}

fn write_canonical_value(value: &Value, out: &mut Vec<u8>) -> Result<(), String> {
    match value {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(true) => out.extend_from_slice(b"true"),
        Value::Bool(false) => out.extend_from_slice(b"false"),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                out.extend_from_slice(i.to_string().as_bytes());
            } else if let Some(u) = n.as_u64() {
                out.extend_from_slice(u.to_string().as_bytes());
            } else if let Some(f) = n.as_f64() {
                if !f.is_finite() {
                    return Err("non-finite float rejected in canonical JSON".to_string());
                }
                if f == 0.0 && f.is_sign_negative() {
                    return Err("negative zero rejected in canonical JSON".to_string());
                }
                let s = serde_json::to_string(n)
                    .map_err(|e| format!("number serialization failed: {e}"))?;
                out.extend_from_slice(s.as_bytes());
            } else {
                return Err(format!("unsupported JSON number: {n}"));
            }
        }
        Value::String(s) => {
            let encoded =
                serde_json::to_string(s).map_err(|e| format!("string encode failed: {e}"))?;
            out.extend_from_slice(encoded.as_bytes());
        }
        Value::Array(items) => {
            out.push(b'[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(b',');
                }
                write_canonical_value(item, out)?;
            }
            out.push(b']');
        }
        Value::Object(map) => {
            // RFC 8785 JCS §3.2.3: sort property names by UTF-16 code units.
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
            out.push(b'{');
            for (idx, (k, v)) in entries.iter().enumerate() {
                if idx > 0 {
                    out.push(b',');
                }
                let key_encoded =
                    serde_json::to_string(k).map_err(|e| format!("key encode failed: {e}"))?;
                out.extend_from_slice(key_encoded.as_bytes());
                out.push(b':');
                write_canonical_value(v, out)?;
            }
            out.push(b'}');
        }
    }
    Ok(())
}
