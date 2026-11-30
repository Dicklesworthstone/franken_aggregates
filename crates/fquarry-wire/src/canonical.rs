//! Strict bounded JSON decoder, RFC 8785 JCS UTF-8 canonicalizer, and
//! `SignedJsonPayload<T>` preimage builder (§12.4, ADR-SURF-04).
//!
//! Boundary rules:
//! - Enforces caller-supplied `DecodeBudget` (encoded bytes, decoded bytes, nesting
//!   depth, total keys) BEFORE building any map or object structure (§13.4).
//! - Rejects duplicate decoded keys at every nesting level (including alternate
//!   `\uXXXX` escapes), invalid UTF-8 / unpaired UTF-16 surrogates, numeric negative
//!   zero (`-0`, `-0.0`, `-0e0`), out-of-range integers outside `±(2^53 - 1)`, and
//!   trailing bytes — all mapped to `FQUARRY-REF-491` (exit 8).
//! - Preserves Unicode scalar sequences verbatim (no NFC/NFD normalization) and
//!   sorts object keys by UTF-16 code units (RFC 8785 §3.2.3).
//! - `SignedJsonPayload<T>` builds canonical JCS bytes and protocol-domain-tagged
//!   signing preimages (`be_u64(tag.len()) || tag || jcs_bytes`) ONLY. It never
//!   performs cryptographic signing or verification.

use std::collections::BTreeSet;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::exact::{MAX_SAFE_JSON_INT, MIN_SAFE_JSON_INT};
use crate::{WireError, WireErrorKind};

/// Canonical JCS codec identifier for `SignedJsonPayload.codec` (§12.4).
pub const CANONICAL_JSON_V1: &str = "rfc8785-jcs-v1";
/// Default fixed protocol domain tag prefix for `SignedJsonPayload` preimages (§12.4 DESIGN).
pub const DEFAULT_PROTOCOL_DOMAIN_TAG: &str = "fquarry.wire.signed-json.v1";

/// Explicit caller-supplied decoding bounds modeled on §13.4 `ReplayBudget`.
///
/// Inputs exceeding any bound are refused with `FQUARRY-REF-491` before any
/// map or unbounded allocation is constructed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeBudget {
    pub max_encoded_bytes: usize,
    pub max_decoded_bytes: usize,
    pub max_nesting: usize,
    pub max_keys: usize,
}

impl DecodeBudget {
    /// Create an explicit bounded decoding budget.
    pub const fn new(
        max_encoded_bytes: usize,
        max_decoded_bytes: usize,
        max_nesting: usize,
        max_keys: usize,
    ) -> Self {
        Self {
            max_encoded_bytes,
            max_decoded_bytes,
            max_nesting,
            max_keys,
        }
    }

    /// Standard generous budget for ordinary CLI/wire envelopes (1 MiB encoded,
    /// 2 MiB decoded strings, depth 32, 16,384 keys). Callers requiring tighter
    /// bounds should construct `DecodeBudget::new(...)` explicitly.
    pub const fn standard() -> Self {
        Self {
            max_encoded_bytes: 1_048_576,
            max_decoded_bytes: 2_097_152,
            max_nesting: 32,
            max_keys: 16_384,
        }
    }
}

/// Strict JSON value produced only after passing duplicate-key, negative-zero,
/// surrogate, safe-integer, and `DecodeBudget` enforcement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StrictJsonValue {
    Null,
    Bool(bool),
    Int(i64),
    String(String),
    Array(Vec<StrictJsonValue>),
    Object(Vec<(String, StrictJsonValue)>),
}

impl StrictJsonValue {
    /// Emit compact RFC 8785 JCS UTF-8 bytes:
    /// - Object keys sorted by UTF-16 code units (RFC 8785 §3.2.3).
    /// - Array element order preserved verbatim.
    /// - Shortest RFC 8785 §3.2.2.2 string escaping; raw UTF-8 scalars preserved verbatim.
    pub fn to_jcs_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write_jcs(&mut out);
        out
    }

    fn write_jcs(&self, out: &mut Vec<u8>) {
        match self {
            StrictJsonValue::Null => out.extend_from_slice(b"null"),
            StrictJsonValue::Bool(true) => out.extend_from_slice(b"true"),
            StrictJsonValue::Bool(false) => out.extend_from_slice(b"false"),
            StrictJsonValue::Int(i) => out.extend_from_slice(i.to_string().as_bytes()),
            StrictJsonValue::String(s) => write_jcs_string(s, out),
            StrictJsonValue::Array(items) => {
                out.push(b'[');
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        out.push(b',');
                    }
                    item.write_jcs(out);
                }
                out.push(b']');
            }
            StrictJsonValue::Object(entries) => {
                let mut sorted: Vec<&(String, StrictJsonValue)> = entries.iter().collect();
                sorted.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
                out.push(b'{');
                for (idx, (k, v)) in sorted.iter().enumerate() {
                    if idx > 0 {
                        out.push(b',');
                    }
                    write_jcs_string(k, out);
                    out.push(b':');
                    v.write_jcs(out);
                }
                out.push(b'}');
            }
        }
    }
}

fn write_jcs_string(s: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    for ch in s.chars() {
        match ch {
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            '\u{0008}' => out.extend_from_slice(b"\\b"),
            '\u{000C}' => out.extend_from_slice(b"\\f"),
            '\n' => out.extend_from_slice(b"\\n"),
            '\r' => out.extend_from_slice(b"\\r"),
            '\t' => out.extend_from_slice(b"\\t"),
            c if (c as u32) < 0x20 => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let byte = c as u8;
                out.extend_from_slice(b"\\u00");
                out.push(HEX[(byte >> 4) as usize]);
                out.push(HEX[(byte & 0x0f) as usize]);
            }
            c => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
    out.push(b'"');
}

struct BoundedJsonParser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
    decoded_bytes: usize,
    key_count: usize,
    budget: DecodeBudget,
}

impl<'a> BoundedJsonParser<'a> {
    fn new(text: &'a str, budget: DecodeBudget) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            pos: 0,
            depth: 0,
            decoded_bytes: 0,
            key_count: 0,
            budget,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn charge_decoded_bytes(&mut self, n: usize) -> Result<(), WireError> {
        self.decoded_bytes = self.decoded_bytes.saturating_add(n);
        if self.decoded_bytes > self.budget.max_decoded_bytes {
            return Err(WireError::new(
                WireErrorKind::DecodeBudgetExceeded,
                format!(
                    "decoded byte count {} exceeds budget {}",
                    self.decoded_bytes, self.budget.max_decoded_bytes
                ),
            ));
        }
        Ok(())
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_root(&mut self) -> Result<StrictJsonValue, WireError> {
        self.skip_ws();
        let val = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
            return Err(WireError::new(
                WireErrorKind::InvalidJsonSyntax,
                format!("trailing bytes after JSON value at offset {}", self.pos),
            ));
        }
        Ok(val)
    }

    fn parse_value(&mut self) -> Result<StrictJsonValue, WireError> {
        self.skip_ws();
        let b = self.peek().ok_or_else(|| {
            WireError::new(WireErrorKind::InvalidJsonSyntax, "unexpected end of JSON")
        })?;
        match b {
            b'n' => self.parse_literal(b"null", StrictJsonValue::Null),
            b't' => self.parse_literal(b"true", StrictJsonValue::Bool(true)),
            b'f' => self.parse_literal(b"false", StrictJsonValue::Bool(false)),
            b'"' => self.parse_string().map(StrictJsonValue::String),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(WireError::new(
                WireErrorKind::InvalidJsonSyntax,
                format!("unexpected JSON byte 0x{other:02x} at offset {}", self.pos),
            )),
        }
    }

    fn parse_literal(
        &mut self,
        expected: &[u8],
        val: StrictJsonValue,
    ) -> Result<StrictJsonValue, WireError> {
        if self.bytes[self.pos..].starts_with(expected) {
            self.pos += expected.len();
            self.charge_decoded_bytes(expected.len())?;
            Ok(val)
        } else {
            Err(WireError::new(
                WireErrorKind::InvalidJsonSyntax,
                format!("invalid JSON literal at offset {}", self.pos),
            ))
        }
    }

    fn parse_array(&mut self) -> Result<StrictJsonValue, WireError> {
        let next_depth = self.depth + 1;
        if next_depth > self.budget.max_nesting {
            return Err(WireError::new(
                WireErrorKind::DecodeBudgetExceeded,
                format!(
                    "JSON nesting depth {next_depth} exceeds budget {}",
                    self.budget.max_nesting
                ),
            ));
        }
        self.depth = next_depth;
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(StrictJsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(StrictJsonValue::Array(items));
                }
                _ => {
                    return Err(WireError::new(
                        WireErrorKind::InvalidJsonSyntax,
                        format!("expected ',' or ']' in array at offset {}", self.pos),
                    ));
                }
            }
        }
    }

    fn parse_object(&mut self) -> Result<StrictJsonValue, WireError> {
        let next_depth = self.depth + 1;
        if next_depth > self.budget.max_nesting {
            return Err(WireError::new(
                WireErrorKind::DecodeBudgetExceeded,
                format!(
                    "JSON nesting depth {next_depth} exceeds budget {}",
                    self.budget.max_nesting
                ),
            ));
        }
        self.depth = next_depth;
        self.pos += 1; // '{'
        self.skip_ws();
        let mut entries = Vec::new();
        let mut seen_keys = BTreeSet::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(StrictJsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(WireError::new(
                    WireErrorKind::InvalidJsonSyntax,
                    format!("expected string key in object at offset {}", self.pos),
                ));
            }
            self.key_count += 1;
            if self.key_count > self.budget.max_keys {
                return Err(WireError::new(
                    WireErrorKind::DecodeBudgetExceeded,
                    format!(
                        "JSON object key count {} exceeds budget {}",
                        self.key_count, self.budget.max_keys
                    ),
                ));
            }
            let key = self.parse_string()?;
            if !seen_keys.insert(key.clone()) {
                return Err(WireError::new(
                    WireErrorKind::DuplicateKey,
                    format!("duplicate JSON key `{key}` rejected before canonicalization"),
                ));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(WireError::new(
                    WireErrorKind::InvalidJsonSyntax,
                    format!("expected ':' after key `{key}` at offset {}", self.pos),
                ));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(StrictJsonValue::Object(entries));
                }
                _ => {
                    return Err(WireError::new(
                        WireErrorKind::InvalidJsonSyntax,
                        format!("expected ',' or '}}' in object at offset {}", self.pos),
                    ));
                }
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, WireError> {
        self.pos += 1; // opening '"'
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = self.peek().ok_or_else(|| {
                        WireError::new(
                            WireErrorKind::InvalidJsonSyntax,
                            "unterminated escape sequence in JSON string",
                        )
                    })?;
                    self.pos += 1;
                    let ch = match esc {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\u{0008}',
                        b'f' => '\u{000C}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.parse_unicode_escape()?,
                        other => {
                            return Err(WireError::new(
                                WireErrorKind::InvalidJsonSyntax,
                                format!("invalid JSON string escape 0x{other:02x}"),
                            ));
                        }
                    };
                    self.charge_decoded_bytes(ch.len_utf8())?;
                    out.push(ch);
                }
                c if c < 0x20 => {
                    return Err(WireError::new(
                        WireErrorKind::InvalidJsonSyntax,
                        format!("unescaped control byte 0x{c:02x} in JSON string"),
                    ));
                }
                b if b < 0x80 => {
                    self.charge_decoded_bytes(1)?;
                    out.push(b as char);
                    self.pos += 1;
                }
                _ => {
                    let rest = self.text.get(self.pos..).ok_or_else(|| {
                        WireError::new(
                            WireErrorKind::InvalidUnicode,
                            "invalid UTF-8 boundary in string",
                        )
                    })?;
                    let ch = rest.chars().next().ok_or_else(|| {
                        WireError::new(WireErrorKind::InvalidJsonSyntax, "unexpected end of string")
                    })?;
                    self.charge_decoded_bytes(ch.len_utf8())?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        Err(WireError::new(
            WireErrorKind::InvalidJsonSyntax,
            "unterminated JSON string",
        ))
    }

    fn parse_unicode_escape(&mut self) -> Result<char, WireError> {
        let first = self.parse_hex4()?;
        if (0xD800..=0xDBFF).contains(&first) {
            if self.pos + 6 > self.bytes.len()
                || self.bytes[self.pos] != b'\\'
                || self.bytes[self.pos + 1] != b'u'
            {
                return Err(WireError::new(
                    WireErrorKind::InvalidUnicode,
                    "unpaired high UTF-16 surrogate in JSON string",
                ));
            }
            self.pos += 2;
            let second = self.parse_hex4()?;
            if !(0xDC00..=0xDFFF).contains(&second) {
                return Err(WireError::new(
                    WireErrorKind::InvalidUnicode,
                    "high surrogate not followed by valid low UTF-16 surrogate",
                ));
            }
            let scalar = 0x10000 + (((first as u32 - 0xD800) << 10) | (second as u32 - 0xDC00));
            char::from_u32(scalar).ok_or_else(|| {
                WireError::new(WireErrorKind::InvalidUnicode, "invalid surrogate pair")
            })
        } else if (0xDC00..=0xDFFF).contains(&first) {
            Err(WireError::new(
                WireErrorKind::InvalidUnicode,
                "unpaired low UTF-16 surrogate in JSON string",
            ))
        } else {
            char::from_u32(first as u32).ok_or_else(|| {
                WireError::new(WireErrorKind::InvalidUnicode, "invalid Unicode escape")
            })
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, WireError> {
        if self.pos + 4 > self.bytes.len() {
            return Err(WireError::new(
                WireErrorKind::InvalidUnicode,
                "truncated \\uXXXX Unicode escape",
            ));
        }
        let mut value = 0u16;
        for _ in 0..4 {
            let b = self.bytes[self.pos];
            self.pos += 1;
            let nibble = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => {
                    return Err(WireError::new(
                        WireErrorKind::InvalidUnicode,
                        "non-hex digit in \\uXXXX escape",
                    ));
                }
            };
            value = (value << 4) | nibble;
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<StrictJsonValue, WireError> {
        let start = self.pos;
        let is_negative = if self.peek() == Some(b'-') {
            self.pos += 1;
            true
        } else {
            false
        };

        let int_start = self.pos;
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(WireError::new(
                        WireErrorKind::InvalidJsonSyntax,
                        "leading zero in JSON number rejected",
                    ));
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => {
                return Err(WireError::new(
                    WireErrorKind::InvalidJsonSyntax,
                    "invalid JSON number syntax",
                ));
            }
        }
        let int_end = self.pos;

        let mut has_frac = false;
        let frac_start;
        let frac_end;
        if self.peek() == Some(b'.') {
            has_frac = true;
            self.pos += 1;
            frac_start = self.pos;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(WireError::new(
                    WireErrorKind::InvalidJsonSyntax,
                    "missing digits after decimal point in JSON number",
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            frac_end = self.pos;
        } else {
            frac_start = self.pos;
            frac_end = self.pos;
        }

        let mut has_exp = false;
        if matches!(self.peek(), Some(b'e' | b'E')) {
            has_exp = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(WireError::new(
                    WireErrorKind::InvalidJsonSyntax,
                    "missing digits in JSON number exponent",
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }

        let token = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| {
            WireError::new(WireErrorKind::InvalidUnicode, "invalid UTF-8 in number")
        })?;
        self.charge_decoded_bytes(token.len())?;

        // §12.4: Reject numeric negative zero BEFORE canonicalization.
        let int_all_zero = self.bytes[int_start..int_end].iter().all(|&b| b == b'0');
        let frac_all_zero = self.bytes[frac_start..frac_end].iter().all(|&b| b == b'0');
        if is_negative && int_all_zero && frac_all_zero {
            return Err(WireError::new(
                WireErrorKind::NegativeZero,
                format!("numeric negative zero `{token}` rejected before canonicalization"),
            ));
        }

        if has_frac || has_exp {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!(
                    "non-integer JSON number `{token}` rejected; exact values must use canonical decimal strings"
                ),
            ));
        }

        let parsed = token.parse::<i64>().map_err(|_| {
            WireError::new(
                WireErrorKind::BoundedCounterOutOfRange,
                format!("JSON number `{token}` exceeds safe interoperable range ±(2^53-1)"),
            )
        })?;
        if !(MIN_SAFE_JSON_INT..=MAX_SAFE_JSON_INT).contains(&parsed) {
            return Err(WireError::new(
                WireErrorKind::BoundedCounterOutOfRange,
                format!("JSON number `{token}` exceeds safe interoperable range ±(2^53-1)"),
            ));
        }
        Ok(StrictJsonValue::Int(parsed))
    }
}

/// Strictly parse UTF-8 JSON bytes under `budget` BEFORE constructing any map or typed DTO.
pub fn parse_strict_json(raw: &[u8], budget: DecodeBudget) -> Result<StrictJsonValue, WireError> {
    if raw.len() > budget.max_encoded_bytes {
        return Err(WireError::new(
            WireErrorKind::DecodeBudgetExceeded,
            format!(
                "encoded JSON length {} exceeds budget {}",
                raw.len(),
                budget.max_encoded_bytes
            ),
        ));
    }
    let text = std::str::from_utf8(raw).map_err(|e| {
        WireError::new(
            WireErrorKind::InvalidUnicode,
            format!("invalid UTF-8 JSON bytes: {e}"),
        )
    })?;
    let mut parser = BoundedJsonParser::new(text, budget);
    parser.parse_root()
}

/// Parse strict bounded JSON bytes and emit compact RFC 8785 JCS UTF-8 bytes.
pub fn canonicalize_jcs(raw: &[u8], budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
    let val = parse_strict_json(raw, budget)?;
    Ok(val.to_jcs_bytes())
}

/// Serialize a Rust value to compact RFC 8785 JCS UTF-8 bytes under `budget`.
pub fn to_jcs_bytes<T: Serialize>(value: &T, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
    let raw = serde_json::to_vec(value).map_err(|e| {
        WireError::new(
            WireErrorKind::InvalidJsonSyntax,
            format!("JSON serialization error: {e}"),
        )
    })?;
    canonicalize_jcs(&raw, budget)
}

/// Strictly parse bounded JSON bytes, canonicalize to RFC 8785 JCS, and deserialize `T`.
///
/// Guarantees duplicate keys (including escaped keys), negative zero, unpaired
/// surrogates, and budget overflows are rejected before `serde_json` runs.
pub fn from_strict_json<T: DeserializeOwned>(
    raw: &[u8],
    budget: DecodeBudget,
) -> Result<(T, Vec<u8>), WireError> {
    let jcs = canonicalize_jcs(raw, budget)?;
    let decoded: T = serde_json::from_slice(&jcs).map_err(|e| classify_serde_error(&e))?;
    Ok((decoded, jcs))
}

fn classify_serde_error(err: &serde_json::Error) -> WireError {
    let msg = err.to_string();
    // Preserve exact WireErrorKind when a custom visitor returned a formatted WireError.
    let kind = if msg.contains("InvalidNoClaimFlags") {
        WireErrorKind::InvalidNoClaimFlags
    } else if msg.contains("InvalidExitCode") {
        WireErrorKind::InvalidExitCode
    } else if msg.contains("NonCanonicalRatio") {
        WireErrorKind::NonCanonicalRatio
    } else if msg.contains("InvalidRatio") {
        WireErrorKind::InvalidRatio
    } else if msg.contains("InvalidTimestamp") {
        WireErrorKind::InvalidTimestamp
    } else if msg.contains("BoundedCounterOutOfRange") {
        WireErrorKind::BoundedCounterOutOfRange
    } else if msg.contains("InvalidDecimalInt") {
        WireErrorKind::InvalidDecimalInt
    } else if msg.contains("DuplicateKey") {
        WireErrorKind::DuplicateKey
    } else if msg.contains("InvalidWorldRef") {
        WireErrorKind::InvalidWorldRef
    } else if msg.contains("InvalidDigest") {
        WireErrorKind::InvalidDigest
    } else if msg.contains("UnknownField") || msg.contains("unknown field") {
        WireErrorKind::UnknownField
    } else if msg.contains("NoClaimFlags") || msg.contains("no-claim") {
        WireErrorKind::InvalidNoClaimFlags
    } else if msg.contains("FMT-ENV-1 exit code") || msg.contains("ExitCode") {
        WireErrorKind::InvalidExitCode
    } else if msg.contains("ExactRatio") {
        WireErrorKind::InvalidRatio
    } else if msg.contains("POSIX-nanosecond") || msg.contains("timestamp") {
        WireErrorKind::InvalidTimestamp
    } else if msg.contains("±(2^53 - 1)") {
        WireErrorKind::BoundedCounterOutOfRange
    } else if msg.contains("canonical base-10 i128") || msg.contains("canonical base-10 u128") {
        WireErrorKind::InvalidDecimalInt
    } else if msg.contains("world strings") {
        WireErrorKind::InvalidWorldRef
    } else if msg.contains("hexadecimal digest") {
        WireErrorKind::InvalidDigest
    } else {
        WireErrorKind::InvalidJsonSyntax
    };
    WireError::new(kind, msg)
}

/// Versioned canonical signed payload (§12.4 verbatim fields).
///
/// Builds canonical RFC 8785 JCS bytes and the domain-separated signing preimage
/// (`be_u64(domain_tag.len()) || domain_tag || jcs_bytes`). Carries NO cryptographic
/// `sign` or `verify` methods — signing and verification belong to `fquarry-sealer`,
/// `fquarry-ledger`, and `fquarry-verify` (§12.4 DESIGN).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedJsonPayload<T> {
    pub codec: String,
    pub schema: String,
    pub purpose: String,
    pub body: T,
}

impl<T> SignedJsonPayload<T> {
    /// Construct a new `SignedJsonPayload` with `codec = "rfc8785-jcs-v1"`.
    pub fn new(
        schema: impl Into<String>,
        purpose: impl Into<String>,
        body: T,
    ) -> Result<Self, WireError> {
        let schema = schema.into();
        let purpose = purpose.into();
        if schema.trim().is_empty() || purpose.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "SignedJsonPayload schema and purpose must be non-empty",
            ));
        }
        Ok(Self {
            codec: CANONICAL_JSON_V1.to_string(),
            schema,
            purpose,
            body,
        })
    }

    /// Validate codec version, non-empty schema/purpose, and expected schema/purpose bindings.
    pub fn validate_header(
        &self,
        expected_schema: &str,
        expected_purpose: &str,
    ) -> Result<(), WireError> {
        if self.codec != CANONICAL_JSON_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported SignedJsonPayload codec `{}`; expected `{CANONICAL_JSON_V1}`",
                    self.codec
                ),
            ));
        }
        if self.schema != expected_schema {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "SignedJsonPayload schema `{}` does not match expected `{expected_schema}`",
                    self.schema
                ),
            ));
        }
        if self.purpose != expected_purpose {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                format!(
                    "SignedJsonPayload purpose `{}` does not match expected `{expected_purpose}`",
                    self.purpose
                ),
            ));
        }
        Ok(())
    }
}

impl<T: Serialize> SignedJsonPayload<T> {
    /// Encode this payload to compact RFC 8785 JCS UTF-8 bytes under `budget`.
    pub fn canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        if self.codec != CANONICAL_JSON_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported SignedJsonPayload codec `{}`; expected `{CANONICAL_JSON_V1}`",
                    self.codec
                ),
            ));
        }
        if self.schema.trim().is_empty() || self.purpose.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "SignedJsonPayload schema and purpose must be non-empty",
            ));
        }
        to_jcs_bytes(self, budget)
    }

    /// Build the exact protocol-domain-tagged signing preimage bytes (§12.4):
    /// `be_u64(domain_tag.len() as u64) || domain_tag.as_bytes() || jcs_bytes`.
    pub fn signing_preimage(
        &self,
        domain_tag: &str,
        budget: DecodeBudget,
    ) -> Result<Vec<u8>, WireError> {
        if domain_tag.is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "protocol domain tag must be non-empty",
            ));
        }
        let jcs = self.canonical_jcs_bytes(budget)?;
        let tag_bytes = domain_tag.as_bytes();
        let mut preimage = Vec::with_capacity(8 + tag_bytes.len() + jcs.len());
        preimage.extend_from_slice(&(tag_bytes.len() as u64).to_be_bytes());
        preimage.extend_from_slice(tag_bytes);
        preimage.extend_from_slice(&jcs);
        Ok(preimage)
    }

    /// Deterministically check header bindings and exact preimage byte equality
    /// against an externally supplied preimage byte slice (non-cryptographic).
    pub fn check_preimage_bytes(
        &self,
        domain_tag: &str,
        expected_schema: &str,
        expected_purpose: &str,
        expected_preimage: &[u8],
        budget: DecodeBudget,
    ) -> Result<(), WireError> {
        self.validate_header(expected_schema, expected_purpose)?;
        let actual = self.signing_preimage(domain_tag, budget)?;
        if actual != expected_preimage {
            return Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                "recomputed SignedJsonPayload preimage bytes differ from expected preimage",
            ));
        }
        Ok(())
    }
}

/// Strictly decode a `SignedJsonPayload<T>` from raw JSON bytes and validate its header.
pub fn decode_signed_payload_strict<T: DeserializeOwned>(
    raw: &[u8],
    expected_schema: &str,
    expected_purpose: &str,
    budget: DecodeBudget,
) -> Result<(SignedJsonPayload<T>, Vec<u8>), WireError> {
    let (payload, jcs): (SignedJsonPayload<T>, Vec<u8>) = from_strict_json(raw, budget)?;
    payload.validate_header(expected_schema, expected_purpose)?;
    Ok((payload, jcs))
}

/// Opaque signature metadata carried strictly OUTSIDE `SignedJsonPayload<T>` (§12.4).
///
/// `fquarry-wire` never signs or verifies these bytes; external signers/verifiers
/// interpret them over `SignedJsonPayload::signing_preimage`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpaqueSignatureMetadata {
    pub algorithm: String,
    pub key_id: String,
    pub signature_opaque: String,
}

/// Carrier pairing a `SignedJsonPayload<T>` with separate opaque signature metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedArtifactCarrier<T> {
    pub payload: SignedJsonPayload<T>,
    pub signature: Option<OpaqueSignatureMetadata>,
}
