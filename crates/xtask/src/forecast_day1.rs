//! BD-048 — Day-1 witnessed forecast roster, lanes registry check, canonical
//! `ForecastCommitment` manifest writer/recomputer, dual time-inequality checks,
//! disposition coverage audit, and Day-1 tape sealer (WP-09, plan §11.4–§11.7).
//!
//! Design boundaries:
//! - Self-contained (`std`, `blake3`, `serde`, `serde_json`, `toml`, verify-only `ed25519-dalek`
//!   and the leaf crate `fquarry-wire`) so it runs before WP-03 (`fquarry-ledger`) exists and
//!   recomputes identically in BD-020.
//! - Implements strict RFC 8785 JCS UTF-8 canonicalization and strict RFC 8259
//!   decoding: rejects duplicate keys at every nesting level (including escaped
//!   duplicates), rejects numeric negative zero before canonicalization, rejects
//!   unpaired surrogates, preserves Unicode scalar sequences as given, and sorts
//!   object keys by UTF-16 code units (§12.4).
//! - **Owner-gated witness rule (OPEN-FCST-1):** This module NEVER signs as a
//!   witness or fabricates witness credentials. Independent witness trust-root
//!   configuration is read from external owner configuration and verified only.
//!   When absent, live intake refuses with `FQUARRY-REF-308` (exit 8) and marks
//!   the tape retrospective-only / pending per OPEN-FCST-1's fail-closed default.
//! - A live (non-synthetic) trust root admits a witness only on an Ed25519
//!   signature that passes `VerifyingKey::verify_strict` over
//!   [`witness_signing_preimage`], and only with time evidence from which this module
//!   recomputes the signed upper time bound (BD-048.01). The signature says who accepted
//!   the commitment; a holder of the key could still sign an earlier time.
//! - Synthetic fixture trust roots are checked on metadata only and can admit commitments
//!   only on a synthetic-labelled roster.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::commitment_log::{CommitmentKind, TimeEvidence};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{ANCHOR_POLICY, AnchorPolicy};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

// ---------------------------------------------------------------------------
// Protocol constants, schema identifiers and refusal codes (§11.4, §11.6, §12.4)
// ---------------------------------------------------------------------------

pub const FORECAST_LANES_SCHEMA: &str = "fquarry.forecast_lanes.v1";
pub const FORECAST_ROSTER_SCHEMA: &str = "fquarry.forecast_roster.v1";
pub const FORECAST_COMMITMENT_SCHEMA: &str = "fquarry.forecast_commitment.v1";
pub const FORECAST_TAPE_HEADER_SCHEMA: &str = "fquarry.day1_forecast_tape.v1";

pub const CODEC_VERSION: &str = "rfc8785-jcs-v1";
pub const DIGEST_ALGORITHM: &str = "blake3-256";
pub const COMMITMENT_SIGNING_PURPOSE: &str = "forecast_intake_witness";
/// Schema of the §12.4 `SignedJsonPayload` an independent intake witness signs.
pub const INTAKE_WITNESS_SCHEMA: &str = "fquarry.forecast_intake_witness.v1";
/// Protocol domain tag prefixed to the intake-witness signing preimage (§12.4, ADR-SURF-04).
pub const INTAKE_WITNESS_SIGNING_DOMAIN_TAG: &str = "fquarry.forecast.intake_witness.sig.v1";
/// The only accepted witness signature algorithm.
pub const WITNESS_SIGNATURE_ALGORITHM_ED25519: &str = "ed25519";
/// Required prefix of a live `verification_endpoint_or_key`: `ed25519:<64 lowercase hex>`.
pub const WITNESS_KEY_PREFIX_ED25519: &str = "ed25519:";
pub const CLAIM_CEILING_PUBLIC_MONITOR: &str = "PublicMonitorLaneOnly";
pub const WITNESS_CONFIG_ENV_VAR: &str = "FQUARRY_FORECAST_WITNESS_CONFIG";

/// Maximum interoperable JSON integer (`2^53 - 1`, plan §12.4).
pub const MAX_SAFE_JSON_U64: u64 = (1u64 << 53) - 1;
/// Maximum JSON nesting depth accepted by the strict decoder.
const MAX_JSON_DEPTH: usize = 64;

/// Exact set of the five registered Day-1 public monitor lanes (§11.4).
pub const EXPECTED_LANE_IDS: [&str; 5] = [
    "RL-AGG-01",
    "RL-AGG-02",
    "RL-AGG-03",
    "RL-AGG-04",
    "RL-AGG-05",
];

/// Field names explicitly forbidden inside the `ForecastCommitment` preimage (§11.4).
pub const FORBIDDEN_PREIMAGE_FIELDS: &[&str] = &[
    "id",
    "forecast_id",
    "commitment_id",
    "witness",
    "intake_witness",
    "witness_id",
    "receipt",
    "receipt_metadata",
    "evidence_cut",
    "evidence_cut_id",
    "inputs",
    "journal_head",
    "signature",
];

pub const REF_OPPORTUNITY_OR_BASELINE_CONFLICT: &str = "FQUARRY-REF-221";
pub const REF_EDITION_ROSTER_OR_CHRONOLOGY: &str = "FQUARRY-REF-222";
pub const REF_COVERAGE_OR_INFO_MISSING: &str = "FQUARRY-REF-223";
pub const REF_INTAKE_UNWITNESSED_OR_LATE: &str = "FQUARRY-REF-308";
pub const REF_WIRE_VALIDATION: &str = "FQUARRY-REF-491";
pub const REF_CLI_USAGE: &str = "FQUARRY-REF-492";

pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_DEGRADED: i32 = 4;
pub const EXIT_IO: i32 = 5;
pub const EXIT_CONFLICT: i32 = 6;
pub const EXIT_VERIFICATION_FAILURE: i32 = 8;

// ---------------------------------------------------------------------------
// Typed errors mapped directly to §11.6 / §12.4 refusal codes and exit codes
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForecastError {
    pub code: Option<String>,
    pub exit_code: i32,
    pub message: String,
    pub next_action: String,
}

impl ForecastError {
    pub fn baseline_conflict(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_OPPORTUNITY_OR_BASELINE_CONFLICT.to_string()),
            exit_code: EXIT_CONFLICT,
            message: msg.into(),
            next_action: "fquarry forecast show --opportunity ID".to_string(),
        }
    }

    pub fn chronology_or_roster(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_EDITION_ROSTER_OR_CHRONOLOGY.to_string()),
            exit_code: EXIT_VERIFICATION_FAILURE,
            message: msg.into(),
            next_action: "fquarry forecast audit --lane L --show-vintages".to_string(),
        }
    }

    pub fn coverage_missing(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_COVERAGE_OR_INFO_MISSING.to_string()),
            exit_code: EXIT_DEGRADED,
            message: msg.into(),
            next_action: "fquarry forecast lanes --show-power".to_string(),
        }
    }

    pub fn unwitnessed_or_late(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_INTAKE_UNWITNESSED_OR_LATE.to_string()),
            exit_code: EXIT_VERIFICATION_FAILURE,
            message: msg.into(),
            next_action: "fquarry forecast due --lane L".to_string(),
        }
    }

    pub fn wire_invalid(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_WIRE_VALIDATION.to_string()),
            exit_code: EXIT_VERIFICATION_FAILURE,
            message: msg.into(),
            next_action: "fquarry robot-docs refusal FQUARRY-REF-491".to_string(),
        }
    }

    pub fn cli_usage(msg: impl Into<String>) -> Self {
        Self {
            code: Some(REF_CLI_USAGE.to_string()),
            exit_code: EXIT_USAGE,
            message: msg.into(),
            next_action: "fquarry robot-docs tour".to_string(),
        }
    }

    pub fn io(msg: impl Into<String>) -> Self {
        Self {
            code: None,
            exit_code: EXIT_IO,
            message: msg.into(),
            next_action: "fquarry doctor --json".to_string(),
        }
    }
}

impl fmt::Display for ForecastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.code {
            Some(c) => write!(f, "{} (exit {}): {}", c, self.exit_code, self.message),
            None => write!(f, "exit {}: {}", self.exit_code, self.message),
        }
    }
}

impl std::error::Error for ForecastError {}

// ---------------------------------------------------------------------------
// 32-byte BLAKE3-256 Digest & Canonical Base-10 Timestamp (§12.4)
// ---------------------------------------------------------------------------

/// 32-byte BLAKE3-256 digest rendered as 64 lowercase hex characters.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest([u8; 32]);

impl Digest {
    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for &b in &self.0 {
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
        out
    }

    pub fn parse_hex(s: &str) -> Result<Self, ForecastError> {
        if s.len() != 64 {
            return Err(ForecastError::wire_invalid(format!(
                "invalid BLAKE3 hex length: expected 64, got {}",
                s.len()
            )));
        }
        let mut bytes = [0u8; 32];
        let raw = s.as_bytes();
        for i in 0..32 {
            let hi = decode_lower_hex(raw[2 * i])?;
            let lo = decode_lower_hex(raw[2 * i + 1])?;
            bytes[i] = (hi << 4) | lo;
        }
        Ok(Self(bytes))
    }
}

fn decode_lower_hex(b: u8) -> Result<u8, ForecastError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(ForecastError::wire_invalid(format!(
            "invalid lowercase hex byte 0x{b:02x} in digest"
        ))),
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
    type Err = ForecastError;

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

/// Exact signed integral POSIX nanoseconds since Unix epoch (§12.4).
///
/// Serializes strictly as a canonical base-10 string: `"0"`, or optional `"-"`
/// followed by `[1-9][0-9]*`. Rejects JSON numbers, `+1`, `01`, `-0`, whitespace,
/// fractions, exponents and values outside `i128`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ObservationTime(pub i128);

impl ObservationTime {
    pub fn as_nanos(&self) -> i128 {
        self.0
    }

    pub fn parse_canonical_decimal(s: &str) -> Result<Self, ForecastError> {
        if s.is_empty() {
            return Err(ForecastError::wire_invalid(
                "empty canonical decimal timestamp string",
            ));
        }
        let bytes = s.as_bytes();
        if s == "0" {
            return Ok(Self(0));
        }
        let digits = if bytes[0] == b'-' { &bytes[1..] } else { bytes };
        if digits.is_empty() {
            return Err(ForecastError::wire_invalid(format!(
                "invalid canonical decimal integer `{s}`"
            )));
        }
        if digits[0] == b'0' {
            return Err(ForecastError::wire_invalid(format!(
                "non-canonical leading zero or `-0` in `{s}`"
            )));
        }
        if !digits.iter().all(|b| b.is_ascii_digit()) {
            return Err(ForecastError::wire_invalid(format!(
                "non-digit character in canonical decimal integer `{s}`"
            )));
        }
        let parsed = s.parse::<i128>().map_err(|_| {
            ForecastError::wire_invalid(format!("i128 overflow in canonical decimal `{s}`"))
        })?;
        Ok(Self(parsed))
    }
}

impl fmt::Display for ObservationTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Serialize for ObservationTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for ObservationTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct CanonicalI128Visitor;
        impl<'de> serde::de::Visitor<'de> for CanonicalI128Visitor {
            type Value = ObservationTime;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a canonical base-10 i128 string")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                ObservationTime::parse_canonical_decimal(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(CanonicalI128Visitor)
    }
}

/// External availability bounds on when inputs/disclosures could be known (§9, §11.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AvailabilityBound {
    pub lower_bound_ns: Option<ObservationTime>,
    pub upper_bound_ns: Option<ObservationTime>,
}

impl AvailabilityBound {
    pub fn validate(&self) -> Result<(), ForecastError> {
        if let (Some(lo), Some(hi)) = (self.lower_bound_ns, self.upper_bound_ns)
            && lo > hi
        {
            return Err(ForecastError::chronology_or_roster(format!(
                "availability bound inverted: lower {} > upper {}",
                lo.0, hi.0
            )));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Strict RFC 8259 / RFC 8785 JCS JSON parser and canonical serializer (§12.4)
// ---------------------------------------------------------------------------

/// Strict JSON AST used before any object-map construction so duplicate keys
/// (including escaped duplicates), negative zero and unpaired surrogates are
/// rejected deterministically before canonicalization.
#[derive(Clone, Debug, PartialEq)]
pub enum StrictJson {
    Null,
    Bool(bool),
    Int(i64),
    Uint(u64),
    String(String),
    Array(Vec<StrictJson>),
    Object(Vec<(String, StrictJson)>),
}

impl StrictJson {
    /// Serialize to compact RFC 8785 JCS UTF-8 bytes (object keys sorted by UTF-16
    /// code units, shortest string escaping, no insignificant whitespace).
    pub fn to_jcs_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write_jcs(&mut out);
        out
    }

    fn write_jcs(&self, out: &mut Vec<u8>) {
        match self {
            StrictJson::Null => out.extend_from_slice(b"null"),
            StrictJson::Bool(true) => out.extend_from_slice(b"true"),
            StrictJson::Bool(false) => out.extend_from_slice(b"false"),
            StrictJson::Int(i) => out.extend_from_slice(i.to_string().as_bytes()),
            StrictJson::Uint(u) => out.extend_from_slice(u.to_string().as_bytes()),
            StrictJson::String(s) => write_jcs_string(s, out),
            StrictJson::Array(items) => {
                out.push(b'[');
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 {
                        out.push(b',');
                    }
                    item.write_jcs(out);
                }
                out.push(b']');
            }
            StrictJson::Object(entries) => {
                let mut sorted: Vec<&(String, StrictJson)> = entries.iter().collect();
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

/// RFC 8785 §3.2.2.2 string escaping: escape only `"` (`0x22`), `\` (`0x5C`),
/// and control characters `0x00..=0x1F` using standard short escapes or `\u00xx`
/// with lowercase hex. All other Unicode scalars serialize verbatim as UTF-8.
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

struct StrictJsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> StrictJsonParser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
            depth: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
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

    fn parse_root(&mut self) -> Result<StrictJson, ForecastError> {
        self.skip_ws();
        let val = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
            return Err(ForecastError::wire_invalid(format!(
                "trailing JSON bytes at offset {}",
                self.pos
            )));
        }
        Ok(val)
    }

    fn parse_value(&mut self) -> Result<StrictJson, ForecastError> {
        self.skip_ws();
        let b = self
            .peek()
            .ok_or_else(|| ForecastError::wire_invalid("unexpected end of JSON input"))?;
        match b {
            b'n' => self.parse_literal(b"null", StrictJson::Null),
            b't' => self.parse_literal(b"true", StrictJson::Bool(true)),
            b'f' => self.parse_literal(b"false", StrictJson::Bool(false)),
            b'"' => self.parse_string().map(StrictJson::String),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            b'-' | b'0'..=b'9' => self.parse_number(),
            other => Err(ForecastError::wire_invalid(format!(
                "unexpected JSON byte 0x{other:02x} at offset {}",
                self.pos
            ))),
        }
    }

    fn parse_literal(
        &mut self,
        expected: &[u8],
        val: StrictJson,
    ) -> Result<StrictJson, ForecastError> {
        if self.bytes[self.pos..].starts_with(expected) {
            self.pos += expected.len();
            Ok(val)
        } else {
            Err(ForecastError::wire_invalid(format!(
                "invalid JSON literal at offset {}",
                self.pos
            )))
        }
    }

    fn parse_array(&mut self) -> Result<StrictJson, ForecastError> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err(ForecastError::wire_invalid("JSON nesting depth exceeded"));
        }
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(StrictJson::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(StrictJson::Array(items));
                }
                _ => {
                    return Err(ForecastError::wire_invalid(format!(
                        "expected ',' or ']' in array at offset {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_object(&mut self) -> Result<StrictJson, ForecastError> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err(ForecastError::wire_invalid("JSON nesting depth exceeded"));
        }
        self.pos += 1; // '{'
        self.skip_ws();
        let mut entries = Vec::new();
        let mut seen_keys = BTreeSet::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(StrictJson::Object(entries));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(ForecastError::wire_invalid(format!(
                    "expected object string key at offset {}",
                    self.pos
                )));
            }
            let key = self.parse_string()?;
            if !seen_keys.insert(key.clone()) {
                return Err(ForecastError::wire_invalid(format!(
                    "duplicate JSON key `{key}` rejected before canonicalization"
                )));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(ForecastError::wire_invalid(format!(
                    "expected ':' after key `{key}` at offset {}",
                    self.pos
                )));
            }
            self.pos += 1;
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.pos += 1;
                }
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(StrictJson::Object(entries));
                }
                _ => {
                    return Err(ForecastError::wire_invalid(format!(
                        "expected ',' or '}}' in object at offset {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, ForecastError> {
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
                        ForecastError::wire_invalid("unterminated escape in JSON string")
                    })?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code_unit = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&code_unit) {
                                // High surrogate must be followed immediately by \u + low surrogate.
                                if self.pos + 6 > self.bytes.len()
                                    || self.bytes[self.pos] != b'\\'
                                    || self.bytes[self.pos + 1] != b'u'
                                {
                                    return Err(ForecastError::wire_invalid(
                                        "unpaired high UTF-16 surrogate in JSON string",
                                    ));
                                }
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err(ForecastError::wire_invalid(
                                        "invalid low UTF-16 surrogate in JSON string",
                                    ));
                                }
                                let scalar = 0x10000
                                    + (((code_unit as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                let ch = char::from_u32(scalar).ok_or_else(|| {
                                    ForecastError::wire_invalid("invalid surrogate pair scalar")
                                })?;
                                out.push(ch);
                            } else if (0xDC00..=0xDFFF).contains(&code_unit) {
                                return Err(ForecastError::wire_invalid(
                                    "unpaired low UTF-16 surrogate in JSON string",
                                ));
                            } else {
                                let ch = char::from_u32(code_unit as u32).ok_or_else(|| {
                                    ForecastError::wire_invalid("invalid Unicode escape")
                                })?;
                                out.push(ch);
                            }
                        }
                        other => {
                            return Err(ForecastError::wire_invalid(format!(
                                "invalid escape character 0x{other:02x}"
                            )));
                        }
                    }
                }
                c if c < 0x20 => {
                    return Err(ForecastError::wire_invalid(format!(
                        "unescaped control character 0x{c:02x} in JSON string"
                    )));
                }
                _ => {
                    // Valid UTF-8 because the input slice is `&str`.
                    let rest = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| ForecastError::wire_invalid("invalid UTF-8 in string"))?;
                    let ch = rest
                        .chars()
                        .next()
                        .ok_or_else(|| ForecastError::wire_invalid("unexpected end of string"))?;
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        Err(ForecastError::wire_invalid("unterminated JSON string"))
    }

    fn parse_hex4(&mut self) -> Result<u16, ForecastError> {
        if self.pos + 4 > self.bytes.len() {
            return Err(ForecastError::wire_invalid("truncated \\uXXXX escape"));
        }
        let mut val = 0u16;
        for _ in 0..4 {
            let b = self.bytes[self.pos];
            self.pos += 1;
            let nibble = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => {
                    return Err(ForecastError::wire_invalid(
                        "non-hex digit in \\uXXXX escape",
                    ));
                }
            };
            val = (val << 4) | nibble;
        }
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<StrictJson, ForecastError> {
        let start = self.pos;
        let is_negative = if self.peek() == Some(b'-') {
            self.pos += 1;
            true
        } else {
            false
        };

        // Integer part (RFC 8259: "0" or [1-9][0-9]*)
        let int_start = self.pos;
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(ForecastError::wire_invalid(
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
                return Err(ForecastError::wire_invalid("invalid JSON number syntax"));
            }
        }
        let int_end = self.pos;

        // Optional fractional part
        let mut has_frac = false;
        let frac_start;
        let frac_end;
        if self.peek() == Some(b'.') {
            has_frac = true;
            self.pos += 1;
            frac_start = self.pos;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(ForecastError::wire_invalid(
                    "missing fractional digits in JSON number",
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

        // Optional exponent part
        let mut has_exp = false;
        if matches!(self.peek(), Some(b'e' | b'E')) {
            has_exp = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(ForecastError::wire_invalid(
                    "missing exponent digits in JSON number",
                ));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }

        let token = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| ForecastError::wire_invalid("invalid UTF-8 in number"))?;

        // §12.4: Reject numeric negative zero BEFORE canonicalization.
        let int_all_zero = self.bytes[int_start..int_end].iter().all(|&b| b == b'0');
        let frac_all_zero = self.bytes[frac_start..frac_end].iter().all(|&b| b == b'0');
        if is_negative && int_all_zero && frac_all_zero {
            return Err(ForecastError::wire_invalid(format!(
                "numeric negative zero `{token}` rejected before canonicalization"
            )));
        }

        if has_frac || has_exp {
            return Err(ForecastError::wire_invalid(format!(
                "non-integer JSON numeric token `{token}` is not permitted in forecast manifests"
            )));
        }

        if is_negative {
            let val = token.parse::<i64>().map_err(|_| {
                ForecastError::wire_invalid(format!("signed integer out of range: `{token}`"))
            })?;
            if val < -(MAX_SAFE_JSON_U64 as i64) {
                return Err(ForecastError::wire_invalid(format!(
                    "JSON integer `{token}` exceeds safe interoperable range ±(2^53-1)"
                )));
            }
            Ok(StrictJson::Int(val))
        } else {
            let val = token.parse::<u64>().map_err(|_| {
                ForecastError::wire_invalid(format!("unsigned integer out of range: `{token}`"))
            })?;
            if val > MAX_SAFE_JSON_U64 {
                return Err(ForecastError::wire_invalid(format!(
                    "JSON integer `{token}` exceeds safe interoperable range ±(2^53-1)"
                )));
            }
            Ok(StrictJson::Uint(val))
        }
    }
}

/// Strictly parse UTF-8 JSON bytes enforcing §12.4 rules (no duplicate keys at
/// any depth, no escaped duplicate keys, no negative zero, no unpaired surrogates).
pub fn parse_strict_json(raw: &[u8]) -> Result<StrictJson, ForecastError> {
    let text = std::str::from_utf8(raw)
        .map_err(|e| ForecastError::wire_invalid(format!("invalid UTF-8 JSON: {e}")))?;
    let mut parser = StrictJsonParser::new(text);
    parser.parse_root()
}

/// Canonicalize arbitrary strict JSON bytes to RFC 8785 JCS UTF-8 bytes and its
/// BLAKE3-256 digest.
pub fn canonicalize_strict_json_bytes(raw: &[u8]) -> Result<(Vec<u8>, Digest), ForecastError> {
    let ast = parse_strict_json(raw)?;
    let jcs = ast.to_jcs_bytes();
    let digest = Digest::of_bytes(&jcs);
    Ok((jcs, digest))
}

/// Serialize a typed value to strict RFC 8785 JCS UTF-8 bytes and BLAKE3-256 digest.
pub fn encode_jcs_and_digest<T: Serialize>(value: &T) -> Result<(Vec<u8>, Digest), ForecastError> {
    let raw = serde_json::to_vec(value)
        .map_err(|e| ForecastError::wire_invalid(format!("serialize error: {e}")))?;
    canonicalize_strict_json_bytes(&raw)
}

// ---------------------------------------------------------------------------
// `registries/forecast_lanes.toml` schema and standalone registry-check
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeasurandFamily {
    World,
    Contract,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneSpec {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub source_group: String,
    pub measurand_family: MeasurandFamily,
    pub role: String,
    pub target: String,
    pub unit: String,
    pub cutoff_strict_foresight: String,
    pub cutoff_registered_nowcast: String,
    pub vintage_rule: String,
    pub missingness_policy: String,
    pub claim_limit: String,
    pub power_status: String,
    pub power_sensitivity: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastLanesRegistry {
    pub schema_version: String,
    pub operating_skill_claim: bool,
    pub claim_ceiling: String,
    pub lanes: Vec<LaneSpec>,
}

/// Strictly parse and validate `registries/forecast_lanes.toml` bytes.
///
/// Rejects:
/// - unknown fields or malformed TOML;
/// - wrong schema version, `operating_skill_claim != false`, or wrong claim ceiling;
/// - a sixth lane, fewer than five lanes, duplicate lane IDs, or any lane outside `RL-AGG-01..05`;
/// - any lane with an empty target, unit, cutoff, vintage rule, or other required field.
pub fn validate_forecast_lanes_toml(
    raw_bytes: &[u8],
) -> Result<(ForecastLanesRegistry, Digest), ForecastError> {
    let text = std::str::from_utf8(raw_bytes).map_err(|e| {
        ForecastError::chronology_or_roster(format!("forecast_lanes.toml invalid UTF-8: {e}"))
    })?;
    let registry: ForecastLanesRegistry = toml::from_str(text).map_err(|e| {
        ForecastError::chronology_or_roster(format!("forecast_lanes.toml schema error: {e}"))
    })?;

    if registry.schema_version != FORECAST_LANES_SCHEMA {
        return Err(ForecastError::chronology_or_roster(format!(
            "unexpected forecast_lanes schema_version `{}`, expected `{FORECAST_LANES_SCHEMA}`",
            registry.schema_version
        )));
    }
    if registry.operating_skill_claim {
        return Err(ForecastError::chronology_or_roster(
            "operating_skill_claim must be false on public monitor lanes (ADJ-P-6)",
        ));
    }
    if registry.claim_ceiling != CLAIM_CEILING_PUBLIC_MONITOR {
        return Err(ForecastError::chronology_or_roster(format!(
            "claim_ceiling must be `{CLAIM_CEILING_PUBLIC_MONITOR}`, got `{}`",
            registry.claim_ceiling
        )));
    }

    let expected: BTreeSet<&str> = EXPECTED_LANE_IDS.iter().copied().collect();
    let mut seen = BTreeSet::new();

    for lane in &registry.lanes {
        if !seen.insert(lane.id.as_str()) {
            return Err(ForecastError::chronology_or_roster(format!(
                "duplicate lane id `{}` in forecast_lanes.toml",
                lane.id
            )));
        }
        if !expected.contains(lane.id.as_str()) {
            return Err(ForecastError::chronology_or_roster(format!(
                "unregistered lane id `{}` in forecast_lanes.toml (only RL-AGG-01..05 permitted)",
                lane.id
            )));
        }
        if lane.role != "monitor" {
            return Err(ForecastError::chronology_or_roster(format!(
                "lane `{}` role must be `monitor`, got `{}` (ADJ-P-6)",
                lane.id, lane.role
            )));
        }
        let required_fields: [(&str, &str); 11] = [
            ("name", &lane.name),
            ("publisher", &lane.publisher),
            ("source_group", &lane.source_group),
            ("target", &lane.target),
            ("unit", &lane.unit),
            ("cutoff_strict_foresight", &lane.cutoff_strict_foresight),
            ("cutoff_registered_nowcast", &lane.cutoff_registered_nowcast),
            ("vintage_rule", &lane.vintage_rule),
            ("missingness_policy", &lane.missingness_policy),
            ("claim_limit", &lane.claim_limit),
            ("power_sensitivity", &lane.power_sensitivity),
        ];
        for (field, value) in required_fields {
            if value.trim().is_empty() {
                return Err(ForecastError::chronology_or_roster(format!(
                    "lane `{}` missing non-empty `{field}`",
                    lane.id
                )));
            }
        }
        if lane.power_status.trim().is_empty() {
            return Err(ForecastError::chronology_or_roster(format!(
                "lane `{}` missing non-empty `power_status`",
                lane.id
            )));
        }
    }

    if registry.lanes.len() != EXPECTED_LANE_IDS.len() {
        return Err(ForecastError::chronology_or_roster(format!(
            "forecast_lanes.toml must define exactly {} lanes (RL-AGG-01..05), found {}",
            EXPECTED_LANE_IDS.len(),
            registry.lanes.len()
        )));
    }
    for req in EXPECTED_LANE_IDS {
        if !seen.contains(req) {
            return Err(ForecastError::chronology_or_roster(format!(
                "forecast_lanes.toml missing required lane `{req}`"
            )));
        }
    }

    Ok((registry, Digest::of_bytes(raw_bytes)))
}

// ---------------------------------------------------------------------------
// Independent opportunity roster (ADR-FCST-01)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LeadClass {
    StrictForesight,
    RegisteredNowcast,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenScoringBaseline {
    pub baseline_id: String,
    pub scoring_rule: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityRow {
    pub opportunity: String,
    pub lane: String,
    pub publisher: String,
    pub series: String,
    pub period: String,
    pub support: String,
    pub publisher_unit: String,
    pub outcome_vintage: String,
    pub coverage: String,
    pub missingness_policy: String,
    pub scoring_baseline: FrozenScoringBaseline,
    pub lead_class: LeadClass,
    pub intake_deadline_ns: ObservationTime,
    pub earliest_disclosure_lower_bound_ns: Option<ObservationTime>,
    pub resolver: String,
    pub due: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityRoster {
    pub schema: String,
    pub roster_id: String,
    pub roster_principal: String,
    pub lanes_file_digest: Digest,
    pub synthetic: bool,
    pub rows: Vec<OpportunityRow>,
}

impl OpportunityRoster {
    /// Validate every ADR-FCST-01 requirement against the validated lanes file digest.
    pub fn validate(&self, expected_lanes_digest: Option<Digest>) -> Result<(), ForecastError> {
        if self.schema != FORECAST_ROSTER_SCHEMA {
            return Err(ForecastError::chronology_or_roster(format!(
                "unexpected roster schema `{}`, expected `{FORECAST_ROSTER_SCHEMA}`",
                self.schema
            )));
        }
        if self.roster_id.trim().is_empty() || self.roster_principal.trim().is_empty() {
            return Err(ForecastError::chronology_or_roster(
                "roster_id and roster_principal must be non-empty",
            ));
        }
        if let Some(expected) = expected_lanes_digest
            && self.lanes_file_digest != expected
        {
            return Err(ForecastError::chronology_or_roster(format!(
                "roster lanes_file_digest {} does not match forecast_lanes.toml digest {}",
                self.lanes_file_digest, expected
            )));
        }
        if self.rows.is_empty() {
            return Err(ForecastError::chronology_or_roster(
                "opportunity roster must be nonempty (GATE-FCST-01)",
            ));
        }
        let valid_lanes: BTreeSet<&str> = EXPECTED_LANE_IDS.iter().copied().collect();
        let mut seen_opps = BTreeSet::new();
        for row in &self.rows {
            validate_safe_opportunity_id(&row.opportunity)?;
            if !seen_opps.insert(row.opportunity.as_str()) {
                return Err(ForecastError::chronology_or_roster(format!(
                    "duplicate opportunity `{}` in roster",
                    row.opportunity
                )));
            }
            if !valid_lanes.contains(row.lane.as_str()) {
                return Err(ForecastError::chronology_or_roster(format!(
                    "opportunity `{}` references unknown lane `{}`",
                    row.opportunity, row.lane
                )));
            }
            let required: [(&str, &str); 12] = [
                ("publisher", &row.publisher),
                ("series", &row.series),
                ("period", &row.period),
                ("support", &row.support),
                ("publisher_unit", &row.publisher_unit),
                ("outcome_vintage", &row.outcome_vintage),
                ("coverage", &row.coverage),
                ("missingness_policy", &row.missingness_policy),
                (
                    "scoring_baseline.baseline_id",
                    &row.scoring_baseline.baseline_id,
                ),
                (
                    "scoring_baseline.scoring_rule",
                    &row.scoring_baseline.scoring_rule,
                ),
                (
                    "scoring_baseline.description",
                    &row.scoring_baseline.description,
                ),
                ("resolver", &row.resolver),
            ];
            for (field, val) in required {
                if val.trim().is_empty() {
                    return Err(ForecastError::chronology_or_roster(format!(
                        "opportunity `{}` missing required ADR-FCST-01 field `{field}`",
                        row.opportunity
                    )));
                }
            }
        }
        Ok(())
    }

    pub fn row_by_id(&self, opportunity: &str) -> Option<&OpportunityRow> {
        self.rows.iter().find(|r| r.opportunity == opportunity)
    }

    /// Encode canonically as RFC 8785 JCS UTF-8 and compute `roster_digest` (BLAKE3-256).
    pub fn canonical_bytes_and_digest(
        &self,
        expected_lanes_digest: Option<Digest>,
    ) -> Result<(Vec<u8>, Digest), ForecastError> {
        self.validate(expected_lanes_digest)?;
        encode_jcs_and_digest(self)
    }
}

/// Strictly decode an `OpportunityRoster` from raw JSON bytes.
pub fn decode_roster_strict(raw: &[u8]) -> Result<OpportunityRoster, ForecastError> {
    let (jcs, _) = canonicalize_strict_json_bytes(raw)?;
    let roster: OpportunityRoster = serde_json::from_slice(&jcs).map_err(|e| {
        ForecastError::chronology_or_roster(format!("roster schema decode error: {e}"))
    })?;
    roster.validate(None)?;
    Ok(roster)
}

// ---------------------------------------------------------------------------
// Canonical `ForecastCommitment` (§11.4 verbatim fields) & pinned streams
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamRole {
    Distribution,
    Baseline,
    AsOfInputs,
}

/// Role-specific byte-stream manifest pinning raw byte length and BLAKE3-256 digest (§11.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByteManifestDigest {
    pub role: StreamRole,
    pub byte_len: u64,
    pub blake3: Digest,
}

impl ByteManifestDigest {
    pub fn from_bytes(role: StreamRole, bytes: &[u8]) -> Result<Self, ForecastError> {
        let len = bytes.len() as u64;
        if len > MAX_SAFE_JSON_U64 {
            return Err(ForecastError::wire_invalid(format!(
                "stream byte_len {len} exceeds safe JSON integer range"
            )));
        }
        Ok(Self {
            role,
            byte_len: len,
            blake3: Digest::of_bytes(bytes),
        })
    }

    /// Other bytes than the pinned ones refuse with FQUARRY-REF-308: a time proof of the commitment is then one for
    /// different inputs (§11.7).
    pub fn verify_bytes(
        &self,
        expected_role: StreamRole,
        bytes: &[u8],
    ) -> Result<(), ForecastError> {
        if self.role != expected_role {
            return Err(ForecastError::chronology_or_roster(format!(
                "pinned stream role mismatch: manifest has {:?}, expected {:?}",
                self.role, expected_role
            )));
        }
        let actual_len = bytes.len() as u64;
        if actual_len != self.byte_len {
            return Err(ForecastError::unwitnessed_or_late(format!(
                "pinned {:?} stream byte_len mismatch: expected {}, got {}",
                expected_role, self.byte_len, actual_len
            )));
        }
        let actual_digest = Digest::of_bytes(bytes);
        if actual_digest != self.blake3 {
            return Err(ForecastError::unwitnessed_or_late(format!(
                "pinned {:?} stream digest mismatch: expected {}, got {}",
                expected_role, self.blake3, actual_digest
            )));
        }
        Ok(())
    }
}

/// Canonical pre-witness `ForecastCommitment` (§11.4 verbatim field names).
///
/// Forecast ID, commitment ID, intake witness, receipt metadata and any
/// post-import `EvidenceCutId` are strictly excluded from this preimage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastCommitment {
    pub schema: String,
    pub roster_digest: Digest,
    pub opportunity: String,
    pub author: String,
    pub lane: String,
    pub segment: String,
    pub lead_class: LeadClass,
    pub unit: String,
    pub target_vintage: String,
    pub model: Digest,
    pub distribution_manifest: ByteManifestDigest,
    pub baseline: String,
    pub baseline_manifest: ByteManifestDigest,
    pub input_manifest: ByteManifestDigest,
    pub valid_at: ObservationTime,
    pub known_at: AvailabilityBound,
    pub resolver: String,
}

impl ForecastCommitment {
    /// Validate intrinsic commitment invariants (schema, non-empty strings,
    /// lane id, role-specific manifest slots, safe byte lengths, valid availability bound).
    pub fn validate_intrinsic(&self) -> Result<(), ForecastError> {
        if self.schema != FORECAST_COMMITMENT_SCHEMA {
            return Err(ForecastError::chronology_or_roster(format!(
                "unexpected commitment schema `{}`, expected `{FORECAST_COMMITMENT_SCHEMA}`",
                self.schema
            )));
        }
        let non_empty: [(&str, &str); 7] = [
            ("opportunity", &self.opportunity),
            ("author", &self.author),
            ("lane", &self.lane),
            ("segment", &self.segment),
            ("unit", &self.unit),
            ("target_vintage", &self.target_vintage),
            ("resolver", &self.resolver),
        ];
        for (field, val) in non_empty {
            if val.trim().is_empty() {
                return Err(ForecastError::chronology_or_roster(format!(
                    "commitment `{field}` must be non-empty"
                )));
            }
        }
        if self.baseline.trim().is_empty() {
            return Err(ForecastError::baseline_conflict(
                "commitment `baseline` must be non-empty",
            ));
        }
        if !EXPECTED_LANE_IDS.contains(&self.lane.as_str()) {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment references unregistered lane `{}`",
                self.lane
            )));
        }
        if self.distribution_manifest.role != StreamRole::Distribution {
            return Err(ForecastError::chronology_or_roster(
                "distribution_manifest must have role `distribution`",
            ));
        }
        if self.baseline_manifest.role != StreamRole::Baseline {
            return Err(ForecastError::chronology_or_roster(
                "baseline_manifest must have role `baseline`",
            ));
        }
        if self.input_manifest.role != StreamRole::AsOfInputs {
            return Err(ForecastError::chronology_or_roster(
                "input_manifest must have role `as_of_inputs`",
            ));
        }
        for m in [
            &self.distribution_manifest,
            &self.baseline_manifest,
            &self.input_manifest,
        ] {
            if m.byte_len > MAX_SAFE_JSON_U64 {
                return Err(ForecastError::wire_invalid(
                    "manifest byte_len exceeds safe JSON integer range",
                ));
            }
        }
        self.known_at.validate()?;
        Ok(())
    }

    /// Encode to RFC 8785 JCS UTF-8 canonical bytes and compute the BLAKE3-256 commitment digest.
    pub fn canonical_bytes_and_digest(&self) -> Result<(Vec<u8>, Digest), ForecastError> {
        self.validate_intrinsic()?;
        encode_jcs_and_digest(self)
    }

    /// Verify all three role-specific byte streams against their pinned lengths and BLAKE3 digests.
    pub fn verify_pinned_streams(
        &self,
        distribution_bytes: &[u8],
        baseline_bytes: &[u8],
        input_bytes: &[u8],
    ) -> Result<(), ForecastError> {
        self.distribution_manifest
            .verify_bytes(StreamRole::Distribution, distribution_bytes)?;
        self.baseline_manifest
            .verify_bytes(StreamRole::Baseline, baseline_bytes)?;
        self.input_manifest
            .verify_bytes(StreamRole::AsOfInputs, input_bytes)?;
        Ok(())
    }

    /// Verify commitment consistency with the frozen independent opportunity roster.
    ///
    /// Enforces:
    /// - matching `roster_digest`;
    /// - independent roster fixer (`author != roster.roster_principal`);
    /// - matching opportunity, lane, lead_class, unit, target_vintage and resolver (`FQUARRY-REF-222`);
    /// - matching frozen scoring baseline (`FQUARRY-REF-221`, exit 6).
    pub fn validate_against_roster<'a>(
        &self,
        roster: &'a OpportunityRoster,
        expected_roster_digest: Digest,
    ) -> Result<&'a OpportunityRow, ForecastError> {
        self.validate_intrinsic()?;
        if self.roster_digest != expected_roster_digest {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment roster_digest {} does not match frozen roster_digest {}",
                self.roster_digest, expected_roster_digest
            )));
        }
        if self.author == roster.roster_principal {
            return Err(ForecastError::chronology_or_roster(format!(
                "forecast author `{}` matches roster principal `{}`; roster must be fixed independently (ADR-FCST-01)",
                self.author, roster.roster_principal
            )));
        }
        let row = roster.row_by_id(&self.opportunity).ok_or_else(|| {
            ForecastError::chronology_or_roster(format!(
                "opportunity `{}` not present in frozen roster",
                self.opportunity
            ))
        })?;
        if self.baseline != row.scoring_baseline.baseline_id {
            return Err(ForecastError::baseline_conflict(format!(
                "scoring baseline `{}` conflicts with frozen baseline `{}` for `{}`",
                self.baseline, row.scoring_baseline.baseline_id, self.opportunity
            )));
        }
        if self.lane != row.lane {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment lane `{}` does not match roster lane `{}`",
                self.lane, row.lane
            )));
        }
        if self.lead_class != row.lead_class {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment lead_class `{:?}` does not match roster `{:?}`",
                self.lead_class, row.lead_class
            )));
        }
        if self.unit != row.publisher_unit {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment unit `{}` does not match roster unit `{}`",
                self.unit, row.publisher_unit
            )));
        }
        if self.target_vintage != row.outcome_vintage {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment target_vintage `{}` does not match roster `{}`",
                self.target_vintage, row.outcome_vintage
            )));
        }
        if self.resolver != row.resolver {
            return Err(ForecastError::chronology_or_roster(format!(
                "commitment resolver `{}` does not match roster `{}`",
                self.resolver, row.resolver
            )));
        }
        Ok(row)
    }
}

fn find_forbidden_preimage_field(val: &StrictJson) -> Option<&str> {
    match val {
        StrictJson::Object(entries) => {
            for (k, v) in entries {
                if FORBIDDEN_PREIMAGE_FIELDS.contains(&k.as_str()) {
                    return Some(k.as_str());
                }
                if let Some(nested) = find_forbidden_preimage_field(v) {
                    return Some(nested);
                }
            }
            None
        }
        StrictJson::Array(items) => items.iter().find_map(find_forbidden_preimage_field),
        _ => None,
    }
}

/// Strictly decode raw JSON bytes into a `ForecastCommitment`, rejecting:
/// - duplicate keys (including escaped duplicates) at any depth;
/// - numeric negative zero or unpaired surrogates;
/// - any forbidden preimage field (`id`, `forecast_id`, `commitment_id`, `witness`,
///   `intake_witness`, `receipt`, `evidence_cut_id`, `journal_head`, etc.) at any depth;
/// - any unknown field or invalid timestamp encoding.
///
/// Returns `(commitment, canonical_jcs_bytes, commitment_digest)`.
pub fn decode_commitment_strict(
    raw: &[u8],
) -> Result<(ForecastCommitment, Vec<u8>, Digest), ForecastError> {
    let ast = parse_strict_json(raw)?;
    if !matches!(ast, StrictJson::Object(_)) {
        return Err(ForecastError::wire_invalid(
            "ForecastCommitment must be a JSON object",
        ));
    }
    if let Some(forbidden) = find_forbidden_preimage_field(&ast) {
        return Err(ForecastError::chronology_or_roster(format!(
            "forbidden field `{forbidden}` must remain outside the ForecastCommitment preimage (§11.4)"
        )));
    }
    let jcs = ast.to_jcs_bytes();
    let commitment: ForecastCommitment = serde_json::from_slice(&jcs).map_err(|e| {
        ForecastError::wire_invalid(format!("ForecastCommitment decode failed: {e}"))
    })?;
    let (canonical_bytes, digest) = commitment.canonical_bytes_and_digest()?;
    Ok((commitment, canonical_bytes, digest))
}

/// Signed body: every `IntakeWitnessRecord` field except the signature itself.
#[derive(Serialize)]
struct IntakeWitnessSigningBody<'a> {
    witness_id: &'a str,
    witness_principal: &'a str,
    trust_root_id: &'a str,
    commitment_digest: Digest,
    purpose: &'a str,
    time_proof_source: TimeProofSource,
    upper_time_bound_ns: Option<ObservationTime>,
    proof_digest: Digest,
}

/// §12.4 `SignedJsonPayload` shape (`codec`, `schema`, `purpose`, `body`).
#[derive(Serialize)]
struct IntakeWitnessSignedPayload<'a> {
    codec: &'static str,
    schema: &'static str,
    purpose: &'static str,
    body: IntakeWitnessSigningBody<'a>,
}

/// Construct the domain-separated Ed25519 signing preimage of an intake witness record
/// (§11.4, §12.4 `SignedJsonPayload` rule, ADR-SURF-04).
///
/// Format: `be_u64(tag.len()) || tag || jcs`, where `tag` is
/// [`INTAKE_WITNESS_SIGNING_DOMAIN_TAG`] and `jcs` is the RFC 8785 JCS encoding of
/// `{"body":{..},"codec":"rfc8785-jcs-v1","purpose":"forecast_intake_witness",
/// "schema":"fquarry.forecast_intake_witness.v1"}`. The body binds every record field a
/// forger could alter (commitment digest, upper time bound, witness id, principal, trust
/// root, purpose, time-proof source and proof digest), so a genuine signature cannot be
/// replayed onto a backdated or re-identified record. Only `signature` is excluded.
///
/// This constructs the preimage to *verify* against an external witness; this module
/// NEVER produces witness signatures.
pub fn witness_signing_preimage(witness: &IntakeWitnessRecord) -> Result<Vec<u8>, ForecastError> {
    // Exhaustive destructuring: adding a record field fails to compile until it is bound here.
    let IntakeWitnessRecord {
        witness_id,
        witness_principal,
        trust_root_id,
        commitment_digest,
        purpose,
        time_proof_source,
        upper_time_bound_ns,
        proof_digest,
        signature: _,
    } = witness;
    let payload = IntakeWitnessSignedPayload {
        codec: CODEC_VERSION,
        schema: INTAKE_WITNESS_SCHEMA,
        purpose: COMMITMENT_SIGNING_PURPOSE,
        body: IntakeWitnessSigningBody {
            witness_id,
            witness_principal,
            trust_root_id,
            commitment_digest: *commitment_digest,
            purpose,
            time_proof_source: *time_proof_source,
            upper_time_bound_ns: *upper_time_bound_ns,
            proof_digest: *proof_digest,
        },
    };
    let (jcs, _) = encode_jcs_and_digest(&payload)?;
    let tag = INTAKE_WITNESS_SIGNING_DOMAIN_TAG.as_bytes();
    let mut out = Vec::with_capacity(8 + tag.len() + jcs.len());
    out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(&jcs);
    Ok(out)
}

/// Decode exactly `2 * N` lowercase hex characters into `N` bytes; `None` on any deviation
/// (wrong length, uppercase, whitespace or non-hex byte).
fn decode_lower_hex_array<const N: usize>(s: &str) -> Option<[u8; N]> {
    let raw = s.as_bytes();
    if raw.len() != 2 * N {
        return None;
    }
    let mut out = [0u8; N];
    let (pairs, _) = raw.as_chunks::<2>();
    for (slot, &[hi, lo]) in out.iter_mut().zip(pairs) {
        *slot = (decode_lower_hex(hi).ok()? << 4) | decode_lower_hex(lo).ok()?;
    }
    Some(out)
}

/// Parse a live witness verification key, accepted only as `ed25519:<64 lowercase hex>`
/// encoding a valid non-weak compressed Edwards point (`!key.is_weak()`). Anything else
/// (an endpoint URL, a placeholder, another algorithm, uppercase hex, surrounding whitespace,
/// or a small-order torsion point) fails closed with `FQUARRY-REF-308` (exit 8) at parse and
/// config-validation time, before any signature check or disposition-only tape seal.
pub fn parse_ed25519_verification_key(s: &str) -> Result<VerifyingKey, ForecastError> {
    let hex = s.strip_prefix(WITNESS_KEY_PREFIX_ED25519).ok_or_else(|| {
        ForecastError::unwitnessed_or_late(format!(
            "witness verification key must be `{WITNESS_KEY_PREFIX_ED25519}<64 lowercase hex>` (OPEN-FCST-1)"
        ))
    })?;
    let bytes = decode_lower_hex_array::<32>(hex).ok_or_else(|| {
        ForecastError::unwitnessed_or_late(
            "witness verification key must carry exactly 64 lowercase hex characters after `ed25519:`",
        )
    })?;
    let key = VerifyingKey::from_bytes(&bytes).map_err(|e| {
        ForecastError::unwitnessed_or_late(format!(
            "witness verification key is not a valid Ed25519 point: {e}"
        ))
    })?;
    if key.is_weak() {
        return Err(ForecastError::unwitnessed_or_late(
            "witness verification key is a weak small-order Ed25519 point (OPEN-FCST-1)",
        ));
    }
    Ok(key)
}

// ---------------------------------------------------------------------------
// Owner-provisioned independent witness config & dual time inequalities
// (ADR-FCST-02, G-FCST-1, E136, OPEN-FCST-1)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeProofSource {
    IndependentWitness,
    HostClock,
}

/// Trust-root configuration for the independent intake witness (OPEN-FCST-1).
///
/// The owner delegated this decision on 2026-12-22: the trust root is the witness service, which runs
/// as its own OS account on the mirror host. `xtask time-witness keygen` writes this file there, next to
/// a private key that no author account can read. A trust root alone admits nothing: a live witness
/// record also needs time evidence (see [`verify_intake_witness`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessTrustConfig {
    pub trust_root_id: String,
    pub witness_principal: String,
    pub verification_endpoint_or_key: String,
    pub synthetic_fixture_only: bool,
}

impl WitnessTrustConfig {
    pub fn validate(&self, allow_synthetic: bool) -> Result<(), ForecastError> {
        if self.trust_root_id.trim().is_empty()
            || self.witness_principal.trim().is_empty()
            || self.verification_endpoint_or_key.trim().is_empty()
        {
            return Err(ForecastError::unwitnessed_or_late(
                "witness trust configuration has empty required fields (OPEN-FCST-1)",
            ));
        }
        if self.synthetic_fixture_only && !allow_synthetic {
            return Err(ForecastError::unwitnessed_or_late(
                "synthetic fixture witness configuration cannot satisfy live Day-1 capture (OPEN-FCST-1)",
            ));
        }
        if !self.synthetic_fixture_only {
            // A live trust root must name a usable verification key; placeholders fail closed.
            parse_ed25519_verification_key(&self.verification_endpoint_or_key)?;
        }
        Ok(())
    }
}

/// Load owner-provisioned witness trust configuration from an explicit path or
/// `FQUARRY_FORECAST_WITNESS_CONFIG`. Returns `FQUARRY-REF-308` (exit 8) when absent.
pub fn load_witness_trust_config(
    cli_path: Option<&Path>,
    env_path: Option<&str>,
    allow_synthetic: bool,
) -> Result<WitnessTrustConfig, ForecastError> {
    let resolved: PathBuf = match (cli_path, env_path) {
        (Some(p), _) => p.to_path_buf(),
        (None, Some(e)) if !e.trim().is_empty() => PathBuf::from(e),
        _ => {
            return Err(ForecastError::unwitnessed_or_late(format!(
                "owner-gated independent witness trust root is not configured (set --witness-config or {WITNESS_CONFIG_ENV_VAR}); Day-1 capture stays retrospective-only (OPEN-FCST-1)"
            )));
        }
    };
    let bytes = fs::read(&resolved).map_err(|e| {
        ForecastError::unwitnessed_or_late(format!(
            "independent witness trust config `{}` unreadable ({e}); tape stays retrospective-only (OPEN-FCST-1)",
            resolved.display()
        ))
    })?;
    let (jcs, _) = canonicalize_strict_json_bytes(&bytes)?;
    let cfg: WitnessTrustConfig = serde_json::from_slice(&jcs).map_err(|e| {
        ForecastError::unwitnessed_or_late(format!("invalid witness trust config: {e}"))
    })?;
    cfg.validate(allow_synthetic)?;
    Ok(cfg)
}

/// Detached witness signature carried on an `IntakeWitnessRecord`.
///
/// `algorithm` must be exactly `"ed25519"` and `signature_hex` exactly 128 lowercase hex
/// characters (the 64-byte `R || S` encoding). Both are checked at verification time so
/// every malformed signature refuses with `FQUARRY-REF-308` (exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessSignature {
    pub algorithm: String,
    pub signature_hex: String,
}

/// Externally supplied intake witness record kept strictly outside `ForecastCommitment`.
///
/// `signature` is the independent witness's Ed25519 signature over
/// [`witness_signing_preimage`]. A live (non-synthetic) trust root requires it; a
/// `synthetic_fixture_only` trust root ignores it and only checks metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntakeWitnessRecord {
    pub witness_id: String,
    pub witness_principal: String,
    pub trust_root_id: String,
    pub commitment_digest: Digest,
    pub purpose: String,
    pub time_proof_source: TimeProofSource,
    pub upper_time_bound_ns: Option<ObservationTime>,
    pub proof_digest: Digest,
    pub signature: Option<WitnessSignature>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DispositionKind {
    Declined,
    Missing,
    Late,
    Suppressed,
    OutOfFrame,
    Pending,
    Retrospective,
    Unresolved,
    Resolved,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ChronologyVerdict {
    Eligible {
        witness_upper_bound_ns: ObservationTime,
        intake_deadline_ns: ObservationTime,
        earliest_disclosure_lower_bound_ns: ObservationTime,
    },
    Withheld {
        disposition: DispositionKind,
        refusal_code: String,
        exit_code: i32,
        reason: String,
    },
}

impl ChronologyVerdict {
    pub fn is_eligible(&self) -> bool {
        matches!(self, ChronologyVerdict::Eligible { .. })
    }
}

/// Pure dual time-inequality check (ADR-FCST-02, G-FCST-1, E136, OPEN-FCST-1).
///
/// A row is strictly prospective-eligible iff:
/// 1. `time_proof_source == TimeProofSource::IndependentWitness` (never `HostClock`, E136);
/// 2. `witness_principal != author` (independent principal);
/// 3. both `witness_upper_bound_ns` and `earliest_disclosure_lower_bound_ns` are present;
/// 4. `witness_upper_bound_ns < intake_deadline_ns` (equality fails);
/// 5. `witness_upper_bound_ns < earliest_disclosure_lower_bound_ns` (equality fails).
pub fn evaluate_chronology(
    witness_upper_bound_ns: Option<i128>,
    intake_deadline_ns: i128,
    earliest_disclosure_lower_bound_ns: Option<i128>,
    time_proof_source: TimeProofSource,
    author: &str,
    witness_principal: &str,
) -> ChronologyVerdict {
    if time_proof_source != TimeProofSource::IndependentWitness {
        return ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            refusal_code: REF_INTAKE_UNWITNESSED_OR_LATE.to_string(),
            exit_code: EXIT_VERIFICATION_FAILURE,
            reason: "host-clock timestamp is not a valid time proof (E136)".to_string(),
        };
    }
    if witness_principal.trim().is_empty() || witness_principal == author {
        return ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            refusal_code: REF_INTAKE_UNWITNESSED_OR_LATE.to_string(),
            exit_code: EXIT_VERIFICATION_FAILURE,
            reason: "forecast author cannot serve as independent intake witness (ADR-FCST-02)"
                .to_string(),
        };
    }
    let Some(upper) = witness_upper_bound_ns else {
        return ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            refusal_code: REF_INTAKE_UNWITNESSED_OR_LATE.to_string(),
            exit_code: EXIT_VERIFICATION_FAILURE,
            reason: "missing independent witness upper time bound; defaulted retrospective (OPEN-FCST-1)".to_string(),
        };
    };
    let Some(disclosure_lb) = earliest_disclosure_lower_bound_ns else {
        return ChronologyVerdict::Withheld {
            disposition: DispositionKind::Pending,
            refusal_code: REF_EDITION_ROSTER_OR_CHRONOLOGY.to_string(),
            exit_code: EXIT_VERIFICATION_FAILURE,
            reason:
                "missing earliest eligible disclosure lower bound; defaulted pending (OPEN-FCST-1)"
                    .to_string(),
        };
    };
    if upper >= intake_deadline_ns {
        return ChronologyVerdict::Withheld {
            disposition: DispositionKind::Late,
            refusal_code: REF_INTAKE_UNWITNESSED_OR_LATE.to_string(),
            exit_code: EXIT_VERIFICATION_FAILURE,
            reason: format!(
                "witness upper bound {upper} does not strictly precede intake deadline {intake_deadline_ns}"
            ),
        };
    }
    if upper >= disclosure_lb {
        return ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            refusal_code: REF_EDITION_ROSTER_OR_CHRONOLOGY.to_string(),
            exit_code: EXIT_VERIFICATION_FAILURE,
            reason: format!(
                "witness upper bound {upper} does not strictly precede earliest disclosure lower bound {disclosure_lb}"
            ),
        };
    }
    ChronologyVerdict::Eligible {
        witness_upper_bound_ns: ObservationTime(upper),
        intake_deadline_ns: ObservationTime(intake_deadline_ns),
        earliest_disclosure_lower_bound_ns: ObservationTime(disclosure_lb),
    }
}

/// Strictly verify the witness's Ed25519 signature over [`witness_signing_preimage`]
/// against the live trust root's key. Every failure is `FQUARRY-REF-308` (exit 8).
fn verify_witness_signature(
    witness: &IntakeWitnessRecord,
    trust_config: &WitnessTrustConfig,
) -> Result<(), ForecastError> {
    let key = parse_ed25519_verification_key(&trust_config.verification_endpoint_or_key)?;
    let sig = witness.signature.as_ref().ok_or_else(|| {
        ForecastError::unwitnessed_or_late(format!(
            "witness `{}` carries no signature; a live trust root admits only signed witnesses (OPEN-FCST-1)",
            witness.witness_id
        ))
    })?;
    if sig.algorithm != WITNESS_SIGNATURE_ALGORITHM_ED25519 {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "witness signature algorithm `{}` must be `{WITNESS_SIGNATURE_ALGORITHM_ED25519}`",
            sig.algorithm
        )));
    }
    let sig_bytes = decode_lower_hex_array::<64>(&sig.signature_hex).ok_or_else(|| {
        ForecastError::unwitnessed_or_late(
            "witness signature_hex must be exactly 128 lowercase hex characters",
        )
    })?;
    let preimage = witness_signing_preimage(witness)?;
    key.verify_strict(&preimage, &Signature::from_bytes(&sig_bytes))
        .map_err(|e| {
            ForecastError::unwitnessed_or_late(format!(
                "witness `{}` Ed25519 verify_strict failed: {e}",
                witness.witness_id
            ))
        })
}

/// Recompute the upper time bound of a signed record from its time evidence (ADR-FCST-02, BD-048.01).
/// Every failure is `FQUARRY-REF-308` (exit 8).
fn verify_time_evidence(
    witness: &IntakeWitnessRecord,
    evidence: Option<&[u8]>,
    trust_config: &WitnessTrustConfig,
    policy: &AnchorPolicy,
) -> Result<(), ForecastError> {
    let refused = |e: fquarry_wire::WireError| {
        ForecastError::unwitnessed_or_late(format!("time evidence refused: {}", e.message))
    };
    let raw = evidence.ok_or_else(|| {
        ForecastError::unwitnessed_or_late(format!(
            "witness `{}` has no time evidence; its signature alone does not show when the commitment existed",
            witness.witness_id
        ))
    })?;
    let evidence = TimeEvidence::decode(raw).map_err(refused)?;
    let key = parse_ed25519_verification_key(&trust_config.verification_endpoint_or_key)?;
    let preimage = evidence.manifest.signing_preimage().map_err(refused)?;
    key.verify_strict(
        &preimage,
        &Signature::from_bytes(&evidence.manifest_signature.0),
    )
    .map_err(|e| {
        ForecastError::unwitnessed_or_late(format!("time evidence manifest signature: {e}"))
    })?;
    if evidence.proof.digest().map_err(refused)?.0 != *witness.proof_digest.as_bytes() {
        return Err(ForecastError::unwitnessed_or_late(
            "time evidence holds another proof than the one the witness signed",
        ));
    }
    let verdict = evidence
        .verify(
            CommitmentKind::Forecast,
            &HexBytes(*witness.commitment_digest.as_bytes()),
            policy,
        )
        .map_err(refused)?;
    if witness.upper_time_bound_ns != Some(ObservationTime(verdict.upper_time_bound.0)) {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "witness upper time bound differs from the recomputed {}",
            verdict.upper_time_bound.0
        )));
    }
    Ok(())
}

/// Read `<opportunity>.time.json` next to a witness record; `None` when there is no such file.
fn read_time_evidence(witness_path: &Path) -> Result<Option<Vec<u8>>, ForecastError> {
    let path = witness_path.with_extension("time.json");
    match fs::read(&path) {
        Ok(raw) => Ok(Some(raw)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(ForecastError::io(format!("read `{}`: {e}", path.display()))),
    }
}

/// Verify an externally provided `IntakeWitnessRecord` against its trust config,
/// commitment digest, and roster row time bounds. Never produces a witness.
///
/// Validates `trust_config` with the same checks as the loader, sealer and tape verifier
/// (non-empty required fields, plus a valid non-weak Ed25519 key in live mode). Under a live
/// trust root (`synthetic_fixture_only == false`) the record must also carry an Ed25519
/// signature that passes `verify_strict` over [`witness_signing_preimage`] with the key
/// parsed from `verification_endpoint_or_key`; otherwise it refuses with `FQUARRY-REF-308`
/// (exit 8) before any chronology is judged. A record that claims an independent time proof must
/// then come with `evidence`, the bytes of a [`TimeEvidence`] from which its upper bound is
/// recomputed under `policy`. A host-clock record needs none, because it is never eligible (E136).
/// A synthetic fixture trust root checks metadata only.
pub fn verify_intake_witness(
    witness: &IntakeWitnessRecord,
    evidence: Option<&[u8]>,
    trust_config: &WitnessTrustConfig,
    policy: &AnchorPolicy,
    commitment: &ForecastCommitment,
    commitment_digest: Digest,
    row: &OpportunityRow,
) -> Result<ChronologyVerdict, ForecastError> {
    trust_config.validate(trust_config.synthetic_fixture_only)?;
    if witness.witness_id.trim().is_empty() {
        return Err(ForecastError::unwitnessed_or_late(
            "witness_id must be non-empty",
        ));
    }
    if witness.trust_root_id != trust_config.trust_root_id {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "witness trust_root_id `{}` does not match configured trust root `{}`",
            witness.trust_root_id, trust_config.trust_root_id
        )));
    }
    if witness.witness_principal != trust_config.witness_principal {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "witness principal `{}` does not match configured principal `{}`",
            witness.witness_principal, trust_config.witness_principal
        )));
    }
    if witness.commitment_digest != commitment_digest {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "witness commitment_digest {} does not bind commitment {}",
            witness.commitment_digest, commitment_digest
        )));
    }
    if witness.purpose != COMMITMENT_SIGNING_PURPOSE {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "witness purpose `{}` must be `{COMMITMENT_SIGNING_PURPOSE}`",
            witness.purpose
        )));
    }
    if !trust_config.synthetic_fixture_only {
        verify_witness_signature(witness, trust_config)?;
        if witness.time_proof_source == TimeProofSource::IndependentWitness {
            verify_time_evidence(witness, evidence, trust_config, policy)?;
        }
    }
    Ok(evaluate_chronology(
        witness.upper_time_bound_ns.map(|t| t.0),
        row.intake_deadline_ns.0,
        row.earliest_disclosure_lower_bound_ns.map(|t| t.0),
        witness.time_proof_source,
        &commitment.author,
        &witness.witness_principal,
    ))
}

/// [`verify_intake_witness`] in the context of the frozen roster the commitment binds.
///
/// A `synthetic_fixture_only` trust root verifies metadata only, so it may admit a
/// commitment only on a roster that is itself labelled synthetic; on a non-synthetic
/// roster it refuses with `FQUARRY-REF-308` (exit 8) instead of admitting an unsigned witness.
fn verify_intake_witness_for_roster(
    roster: &OpportunityRoster,
    witness: &IntakeWitnessRecord,
    evidence: Option<&[u8]>,
    trust_config: &WitnessTrustConfig,
    policy: &AnchorPolicy,
    commitment: &ForecastCommitment,
    row: &OpportunityRow,
) -> Result<ChronologyVerdict, ForecastError> {
    if trust_config.synthetic_fixture_only && !roster.synthetic {
        return Err(ForecastError::unwitnessed_or_late(format!(
            "synthetic fixture witness configuration cannot admit commitment `{}` on non-synthetic roster `{}` (OPEN-FCST-1)",
            commitment.opportunity, roster.roster_id
        )));
    }
    let (_, commitment_digest) = commitment.canonical_bytes_and_digest()?;
    verify_intake_witness(
        witness,
        evidence,
        trust_config,
        policy,
        commitment,
        commitment_digest,
        row,
    )
}

// ---------------------------------------------------------------------------
// Source dispositions & roster coverage accounting (INV-FCST-2)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowDispositionRecord {
    pub opportunity: String,
    pub kind: DispositionKind,
    pub evidence_summary: String,
    pub evidence_digest: Option<Digest>,
    pub refusal_code: Option<String>,
}

impl RowDispositionRecord {
    pub fn validate(&self) -> Result<(), ForecastError> {
        if self.opportunity.trim().is_empty() {
            return Err(ForecastError::chronology_or_roster(
                "disposition opportunity must be non-empty",
            ));
        }
        if self.evidence_summary.trim().is_empty() {
            return Err(ForecastError::chronology_or_roster(format!(
                "disposition for `{}` must carry non-empty evidence_summary",
                self.opportunity
            )));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterCoverageReport {
    pub due_rows: u64,
    pub committed_rows: u64,
    pub disposition_rows: u64,
    pub open_due_rows: Vec<String>,
    pub duplicate_opportunities: Vec<String>,
    pub unexpected_opportunities: Vec<String>,
    pub complete: bool,
}

/// Audit that every due row in `roster` has either an eligible witnessed commitment
/// or a closed source disposition — each covered exactly once (INV-FCST-2, GATE-FCST-01).
pub fn audit_roster_coverage(
    roster: &OpportunityRoster,
    committed_opportunities: &[String],
    dispositions: &[RowDispositionRecord],
) -> Result<RosterCoverageReport, ForecastError> {
    let roster_ids: BTreeSet<&str> = roster.rows.iter().map(|r| r.opportunity.as_str()).collect();
    let due_ids: BTreeSet<&str> = roster
        .rows
        .iter()
        .filter(|r| r.due)
        .map(|r| r.opportunity.as_str())
        .collect();

    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut unexpected = BTreeSet::new();
    let mut committed_due = 0u64;
    let mut disposition_due = 0u64;

    for opp in committed_opportunities {
        if !roster_ids.contains(opp.as_str()) {
            unexpected.insert(opp.clone());
            continue;
        }
        *counts.entry(opp.as_str()).or_insert(0) += 1;
        if due_ids.contains(opp.as_str()) {
            committed_due += 1;
        }
    }

    for disp in dispositions {
        disp.validate()?;
        if !roster_ids.contains(disp.opportunity.as_str()) {
            unexpected.insert(disp.opportunity.clone());
            continue;
        }
        *counts.entry(disp.opportunity.as_str()).or_insert(0) += 1;
        if due_ids.contains(disp.opportunity.as_str()) {
            disposition_due += 1;
        }
    }

    let mut open_due_rows = Vec::new();
    let mut duplicate_opportunities = Vec::new();
    for &due_id in &due_ids {
        match counts.get(due_id).copied().unwrap_or(0) {
            0 => open_due_rows.push(due_id.to_string()),
            1 => {}
            _ => duplicate_opportunities.push(due_id.to_string()),
        }
    }
    for (opp, cnt) in &counts {
        if *cnt > 1 && !due_ids.contains(opp) {
            duplicate_opportunities.push((*opp).to_string());
        }
    }
    duplicate_opportunities.sort();
    duplicate_opportunities.dedup();

    let unexpected_opportunities: Vec<String> = unexpected.into_iter().collect();
    let complete = !due_ids.is_empty()
        && open_due_rows.is_empty()
        && duplicate_opportunities.is_empty()
        && unexpected_opportunities.is_empty();

    Ok(RosterCoverageReport {
        due_rows: due_ids.len() as u64,
        committed_rows: committed_due,
        disposition_rows: disposition_due,
        open_due_rows,
        duplicate_opportunities,
        unexpected_opportunities,
        complete,
    })
}

// ---------------------------------------------------------------------------
// Day-1 tape header, sealing, and exact-byte recomputation verification
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TapeTrustStatus {
    OwnerWitnessProvisioned,
    RetrospectiveOnlyOwnerWitnessAbsent,
    SyntheticFixtureOnly,
}

impl TapeTrustStatus {
    /// The trust status a tape over a roster with `roster_synthetic` earns under
    /// `witness_config`. Sealing writes it and verification recomputes it, so a header
    /// can never claim more trust than the supplied configuration supports.
    fn for_roster(roster_synthetic: bool, witness_config: Option<&WitnessTrustConfig>) -> Self {
        match (roster_synthetic, witness_config) {
            (true, _) => TapeTrustStatus::SyntheticFixtureOnly,
            (false, Some(cfg)) if !cfg.synthetic_fixture_only => {
                TapeTrustStatus::OwnerWitnessProvisioned
            }
            (false, _) => TapeTrustStatus::RetrospectiveOnlyOwnerWitnessAbsent,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TapeEntryIndex {
    pub opportunity: String,
    pub kind: String, // "commitment" or "disposition"
    pub manifest_path: String,
    pub manifest_digest: Digest,
    pub witness_path: Option<String>,
    pub witness_digest: Option<Digest>,
    pub distribution_path: Option<String>,
    pub baseline_path: Option<String>,
    pub input_path: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Day1TapeHeader {
    pub schema: String,
    pub codec_version: String,
    pub digest_algorithm: String,
    pub lanes_file_digest: Digest,
    pub roster_digest: Digest,
    pub synthetic: bool,
    pub trust_status: TapeTrustStatus,
    pub due_rows: u64,
    pub committed_rows: u64,
    pub disposition_rows: u64,
    pub open_rows: u64,
    pub entries: Vec<TapeEntryIndex>,
}

impl Day1TapeHeader {
    pub fn validate(&self, expected_lanes_digest: Digest) -> Result<(), ForecastError> {
        if self.schema != FORECAST_TAPE_HEADER_SCHEMA {
            return Err(ForecastError::chronology_or_roster(format!(
                "unexpected tape header schema `{}`",
                self.schema
            )));
        }
        if self.codec_version != CODEC_VERSION {
            return Err(ForecastError::chronology_or_roster(format!(
                "unexpected codec_version `{}`, expected `{CODEC_VERSION}`",
                self.codec_version
            )));
        }
        if self.digest_algorithm != DIGEST_ALGORITHM {
            return Err(ForecastError::chronology_or_roster(format!(
                "unexpected digest_algorithm `{}`, expected `{DIGEST_ALGORITHM}`",
                self.digest_algorithm
            )));
        }
        if self.lanes_file_digest != expected_lanes_digest {
            return Err(ForecastError::chronology_or_roster(format!(
                "tape header lanes_file_digest {} != forecast_lanes.toml digest {}",
                self.lanes_file_digest, expected_lanes_digest
            )));
        }
        Ok(())
    }
}

/// Reject path-traversal or control characters in `OpportunityId` values used in tape paths.
pub fn validate_safe_opportunity_id(opp: &str) -> Result<(), ForecastError> {
    if opp.is_empty()
        || opp == "."
        || opp == ".."
        || !opp
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(ForecastError::chronology_or_roster(format!(
            "invalid opportunity id `{opp}`: only [A-Za-z0-9._-] permitted (no path separators or traversal)"
        )));
    }
    Ok(())
}

/// Reject absolute paths, parent-dir (`..`) traversal, or backslashes in tape-relative paths.
fn validate_safe_tape_rel_path(rel: &str) -> Result<&Path, ForecastError> {
    if rel.is_empty() || rel.contains('\\') {
        return Err(ForecastError::chronology_or_roster(format!(
            "invalid tape relative path `{rel}`"
        )));
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(ForecastError::chronology_or_roster(format!(
            "tape path `{rel}` must be relative"
        )));
    }
    for comp in p.components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(ForecastError::chronology_or_roster(format!(
                "tape path `{rel}` contains forbidden path component"
            )));
        }
    }
    Ok(p)
}

/// Write a `ForecastCommitment` and its three pinned byte streams into
/// `<out_dir>/commitments/<opportunity>/` using canonical RFC 8785 JCS bytes.
pub fn write_commitment_artifacts(
    out_dir: &Path,
    commitment: &ForecastCommitment,
    distribution_bytes: &[u8],
    baseline_bytes: &[u8],
    input_bytes: &[u8],
) -> Result<(PathBuf, Digest), ForecastError> {
    validate_safe_opportunity_id(&commitment.opportunity)?;
    commitment.verify_pinned_streams(distribution_bytes, baseline_bytes, input_bytes)?;
    let (canonical_bytes, digest) = commitment.canonical_bytes_and_digest()?;
    let opp_dir = out_dir.join("commitments").join(&commitment.opportunity);
    fs::create_dir_all(&opp_dir)
        .map_err(|e| ForecastError::io(format!("mkdir {}: {e}", opp_dir.display())))?;

    let manifest_path = opp_dir.join("commitment.json");
    fs::write(&manifest_path, &canonical_bytes)
        .map_err(|e| ForecastError::io(format!("write {}: {e}", manifest_path.display())))?;
    fs::write(opp_dir.join("distribution.bin"), distribution_bytes)
        .map_err(|e| ForecastError::io(format!("write distribution.bin: {e}")))?;
    fs::write(opp_dir.join("baseline.bin"), baseline_bytes)
        .map_err(|e| ForecastError::io(format!("write baseline.bin: {e}")))?;
    fs::write(opp_dir.join("as_of_inputs.bin"), input_bytes)
        .map_err(|e| ForecastError::io(format!("write as_of_inputs.bin: {e}")))?;
    Ok((manifest_path, digest))
}

/// Seal a Day-1 tape directory by verifying the lanes file, frozen roster,
/// every commitment + its three pinned streams (+ optional verified witness),
/// every disposition, and overall roster coverage, then emitting `tape_header.json`.
///
/// Under a live trust root each witness `witnesses/<opportunity>.json` needs its time evidence in
/// `witnesses/<opportunity>.time.json`. The header does not list that file: the signed witness record
/// already fixes the proof by digest.
pub fn seal_day1_tape(
    lanes_path: &Path,
    tape_dir: &Path,
    witness_config: Option<&WitnessTrustConfig>,
    allow_synthetic: bool,
) -> Result<(Day1TapeHeader, Vec<u8>, Digest), ForecastError> {
    seal_day1_tape_under(
        &ANCHOR_POLICY,
        lanes_path,
        tape_dir,
        witness_config,
        allow_synthetic,
    )
}

/// [`seal_day1_tape`] under an explicit time-proof policy.
pub fn seal_day1_tape_under(
    policy: &AnchorPolicy,
    lanes_path: &Path,
    tape_dir: &Path,
    witness_config: Option<&WitnessTrustConfig>,
    allow_synthetic: bool,
) -> Result<(Day1TapeHeader, Vec<u8>, Digest), ForecastError> {
    let lanes_bytes = fs::read(lanes_path)
        .map_err(|e| ForecastError::io(format!("read {}: {e}", lanes_path.display())))?;
    let (_lanes_reg, lanes_digest) = validate_forecast_lanes_toml(&lanes_bytes)?;

    let roster_path = tape_dir.join("roster.json");
    let roster_bytes = fs::read(&roster_path)
        .map_err(|e| ForecastError::io(format!("read {}: {e}", roster_path.display())))?;
    let roster = decode_roster_strict(&roster_bytes)?;
    let (_roster_jcs, roster_digest) = roster.canonical_bytes_and_digest(Some(lanes_digest))?;

    if roster.synthetic && !allow_synthetic {
        return Err(ForecastError::chronology_or_roster(
            "synthetic fixture roster requires explicit allow_synthetic mode",
        ));
    }
    if let Some(cfg) = witness_config {
        cfg.validate(allow_synthetic)?;
    }

    let trust_status = TapeTrustStatus::for_roster(roster.synthetic, witness_config);

    let mut entries = Vec::new();
    let mut committed_opps = Vec::new();
    let mut dispositions = Vec::new();
    let known_opps: BTreeSet<&str> = roster.rows.iter().map(|r| r.opportunity.as_str()).collect();

    // Detect stray commitment directories or disposition files outside the frozen roster.
    let comm_root = tape_dir.join("commitments");
    if comm_root.is_dir() {
        for entry in fs::read_dir(&comm_root)
            .map_err(|e| ForecastError::io(format!("read_dir {}: {e}", comm_root.display())))?
        {
            let entry = entry.map_err(|e| ForecastError::io(format!("dir entry: {e}")))?;
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if !known_opps.contains(name_str.as_ref()) {
                return Err(ForecastError::chronology_or_roster(format!(
                    "unexpected commitment directory `{name_str}` not in frozen roster"
                )));
            }
        }
    }
    let disp_root = tape_dir.join("dispositions");
    if disp_root.is_dir() {
        for entry in fs::read_dir(&disp_root)
            .map_err(|e| ForecastError::io(format!("read_dir {}: {e}", disp_root.display())))?
        {
            let entry = entry.map_err(|e| ForecastError::io(format!("dir entry: {e}")))?;
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            let opp = name_str.strip_suffix(".json").unwrap_or(&name_str);
            if !known_opps.contains(opp) {
                return Err(ForecastError::chronology_or_roster(format!(
                    "unexpected disposition file `{name_str}` not in frozen roster"
                )));
            }
        }
    }

    for row in &roster.rows {
        let comm_rel = format!("commitments/{}/commitment.json", row.opportunity);
        let comm_path = tape_dir.join(&comm_rel);
        let disp_rel = format!("dispositions/{}.json", row.opportunity);
        let disp_path = tape_dir.join(&disp_rel);

        if comm_path.exists() {
            let raw_comm = fs::read(&comm_path)
                .map_err(|e| ForecastError::io(format!("read {}: {e}", comm_path.display())))?;
            let (commitment, canonical_bytes, comm_digest) = decode_commitment_strict(&raw_comm)?;
            if raw_comm != canonical_bytes {
                return Err(ForecastError::chronology_or_roster(format!(
                    "stored commitment `{}` is not in canonical RFC 8785 JCS byte form",
                    comm_rel
                )));
            }
            let matched_row = commitment.validate_against_roster(&roster, roster_digest)?;

            let dist_rel = format!("commitments/{}/distribution.bin", row.opportunity);
            let base_rel = format!("commitments/{}/baseline.bin", row.opportunity);
            let inp_rel = format!("commitments/{}/as_of_inputs.bin", row.opportunity);
            let dist_bytes = fs::read(tape_dir.join(&dist_rel))
                .map_err(|e| ForecastError::io(format!("read {dist_rel}: {e}")))?;
            let base_bytes = fs::read(tape_dir.join(&base_rel))
                .map_err(|e| ForecastError::io(format!("read {base_rel}: {e}")))?;
            let inp_bytes = fs::read(tape_dir.join(&inp_rel))
                .map_err(|e| ForecastError::io(format!("read {inp_rel}: {e}")))?;
            commitment.verify_pinned_streams(&dist_bytes, &base_bytes, &inp_bytes)?;

            let wit_rel = format!("witnesses/{}.json", row.opportunity);
            let wit_path = tape_dir.join(&wit_rel);
            let (witness_path_opt, witness_digest_opt) = if wit_path.exists() {
                let Some(cfg) = witness_config else {
                    return Err(ForecastError::unwitnessed_or_late(format!(
                        "witness record `{wit_rel}` cannot be verified without configured trust root (OPEN-FCST-1)"
                    )));
                };
                let raw_wit = fs::read(&wit_path)
                    .map_err(|e| ForecastError::io(format!("read {wit_rel}: {e}")))?;
                let (wit_jcs, wit_digest) = canonicalize_strict_json_bytes(&raw_wit)?;
                let witness: IntakeWitnessRecord =
                    serde_json::from_slice(&wit_jcs).map_err(|e| {
                        ForecastError::unwitnessed_or_late(format!("invalid witness record: {e}"))
                    })?;
                let verdict = verify_intake_witness_for_roster(
                    &roster,
                    &witness,
                    read_time_evidence(&wit_path)?.as_deref(),
                    cfg,
                    policy,
                    &commitment,
                    matched_row,
                )?;
                if !verdict.is_eligible() {
                    return Err(ForecastError::unwitnessed_or_late(format!(
                        "commitment `{}` failed chronology verification: {:?}",
                        row.opportunity, verdict
                    )));
                }
                (Some(wit_rel), Some(wit_digest))
            } else {
                return Err(ForecastError::unwitnessed_or_late(format!(
                    "commitment `{}` lacks independent intake witness `{wit_rel}`; unwitnessed commitments must be recorded as retrospective dispositions (OPEN-FCST-1)",
                    row.opportunity
                )));
            };

            committed_opps.push(row.opportunity.clone());
            entries.push(TapeEntryIndex {
                opportunity: row.opportunity.clone(),
                kind: "commitment".to_string(),
                manifest_path: comm_rel,
                manifest_digest: comm_digest,
                witness_path: witness_path_opt,
                witness_digest: witness_digest_opt,
                distribution_path: Some(dist_rel),
                baseline_path: Some(base_rel),
                input_path: Some(inp_rel),
            });
        }

        if disp_path.exists() {
            let raw_disp = fs::read(&disp_path)
                .map_err(|e| ForecastError::io(format!("read {disp_rel}: {e}")))?;
            let (disp_jcs, disp_digest) = canonicalize_strict_json_bytes(&raw_disp)?;
            let disp: RowDispositionRecord = serde_json::from_slice(&disp_jcs).map_err(|e| {
                ForecastError::chronology_or_roster(format!(
                    "invalid disposition `{disp_rel}`: {e}"
                ))
            })?;
            disp.validate()?;
            if disp.opportunity != row.opportunity {
                return Err(ForecastError::chronology_or_roster(format!(
                    "disposition file `{disp_rel}` binds wrong opportunity `{}`",
                    disp.opportunity
                )));
            }
            dispositions.push(disp);
            entries.push(TapeEntryIndex {
                opportunity: row.opportunity.clone(),
                kind: "disposition".to_string(),
                manifest_path: disp_rel,
                manifest_digest: disp_digest,
                witness_path: None,
                witness_digest: None,
                distribution_path: None,
                baseline_path: None,
                input_path: None,
            });
        }
    }

    entries.sort_by(|a, b| a.opportunity.cmp(&b.opportunity).then(a.kind.cmp(&b.kind)));
    let coverage = audit_roster_coverage(&roster, &committed_opps, &dispositions)?;
    if !coverage.duplicate_opportunities.is_empty() || !coverage.unexpected_opportunities.is_empty()
    {
        return Err(ForecastError::chronology_or_roster(format!(
            "roster coverage integrity error: duplicates={:?}, unexpected={:?}",
            coverage.duplicate_opportunities, coverage.unexpected_opportunities
        )));
    }
    if !coverage.open_due_rows.is_empty() {
        return Err(ForecastError::coverage_missing(format!(
            "open due roster rows remain without commitment or disposition: {:?}",
            coverage.open_due_rows
        )));
    }

    let header = Day1TapeHeader {
        schema: FORECAST_TAPE_HEADER_SCHEMA.to_string(),
        codec_version: CODEC_VERSION.to_string(),
        digest_algorithm: DIGEST_ALGORITHM.to_string(),
        lanes_file_digest: lanes_digest,
        roster_digest,
        synthetic: roster.synthetic,
        trust_status,
        due_rows: coverage.due_rows,
        committed_rows: coverage.committed_rows,
        disposition_rows: coverage.disposition_rows,
        open_rows: coverage.open_due_rows.len() as u64,
        entries,
    };
    let (header_bytes, header_digest) = encode_jcs_and_digest(&header)?;
    fs::write(tape_dir.join("tape_header.json"), &header_bytes)
        .map_err(|e| ForecastError::io(format!("write tape_header.json: {e}")))?;

    Ok((header, header_bytes, header_digest))
}

/// Independently verify an already-sealed Day-1 tape on disk by reading
/// `tape_header.json`, recomputing every digest from raw bytes, and confirming
/// exact byte/digest agreement for lanes, roster, commitments, streams, witnesses
/// and dispositions. The header's `trust_status` is recomputed from
/// `(roster.synthetic, witness_config)` exactly as sealing computes it; any mismatch
/// refuses with `FQUARRY-REF-222` (exit 8), so a returned header carries a verified status.
pub fn verify_day1_tape(
    lanes_path: &Path,
    tape_dir: &Path,
    witness_config: Option<&WitnessTrustConfig>,
    allow_synthetic: bool,
) -> Result<(Day1TapeHeader, Digest), ForecastError> {
    verify_day1_tape_under(
        &ANCHOR_POLICY,
        lanes_path,
        tape_dir,
        witness_config,
        allow_synthetic,
    )
}

/// [`verify_day1_tape`] under an explicit time-proof policy.
pub fn verify_day1_tape_under(
    policy: &AnchorPolicy,
    lanes_path: &Path,
    tape_dir: &Path,
    witness_config: Option<&WitnessTrustConfig>,
    allow_synthetic: bool,
) -> Result<(Day1TapeHeader, Digest), ForecastError> {
    let lanes_bytes = fs::read(lanes_path)
        .map_err(|e| ForecastError::io(format!("read {}: {e}", lanes_path.display())))?;
    let (_, lanes_digest) = validate_forecast_lanes_toml(&lanes_bytes)?;

    let header_path = tape_dir.join("tape_header.json");
    let header_raw = fs::read(&header_path)
        .map_err(|e| ForecastError::io(format!("read {}: {e}", header_path.display())))?;
    let (header_jcs, header_digest) = canonicalize_strict_json_bytes(&header_raw)?;
    if header_raw != header_jcs {
        return Err(ForecastError::chronology_or_roster(
            "tape_header.json is not in canonical RFC 8785 JCS byte form",
        ));
    }
    let stored_header: Day1TapeHeader = serde_json::from_slice(&header_jcs).map_err(|e| {
        ForecastError::chronology_or_roster(format!("invalid tape_header.json: {e}"))
    })?;
    stored_header.validate(lanes_digest)?;

    let roster_bytes = fs::read(tape_dir.join("roster.json"))
        .map_err(|e| ForecastError::io(format!("read roster.json: {e}")))?;
    let roster = decode_roster_strict(&roster_bytes)?;
    let (roster_jcs, roster_digest) = roster.canonical_bytes_and_digest(Some(lanes_digest))?;
    if roster_bytes != roster_jcs {
        return Err(ForecastError::chronology_or_roster(
            "roster.json is not in canonical RFC 8785 JCS byte form",
        ));
    }
    if stored_header.roster_digest != roster_digest {
        return Err(ForecastError::chronology_or_roster(format!(
            "tape header roster_digest {} != recomputed {}",
            stored_header.roster_digest, roster_digest
        )));
    }
    if stored_header.synthetic != roster.synthetic {
        return Err(ForecastError::chronology_or_roster(
            "tape header synthetic flag disagrees with roster.json",
        ));
    }
    if roster.synthetic && !allow_synthetic {
        return Err(ForecastError::chronology_or_roster(
            "synthetic fixture tape requires explicit allow_synthetic mode",
        ));
    }
    if let Some(cfg) = witness_config {
        cfg.validate(allow_synthetic)?;
    }
    // The stored trust_status is a claim; recompute it exactly as sealing does.
    let expected_trust_status = TapeTrustStatus::for_roster(roster.synthetic, witness_config);
    if stored_header.trust_status != expected_trust_status {
        return Err(ForecastError::chronology_or_roster(format!(
            "tape header trust_status {:?} != recomputed {:?} for roster synthetic={} under the supplied witness trust configuration",
            stored_header.trust_status, expected_trust_status, roster.synthetic
        )));
    }

    let mut committed_opps = Vec::new();
    let mut dispositions = Vec::new();
    for entry in &stored_header.entries {
        validate_safe_opportunity_id(&entry.opportunity)?;
        let manifest_rel = validate_safe_tape_rel_path(&entry.manifest_path)?;
        match entry.kind.as_str() {
            "commitment" => {
                let raw_comm = fs::read(tape_dir.join(manifest_rel))
                    .map_err(|e| ForecastError::io(format!("read {}: {e}", entry.manifest_path)))?;
                let (comm, comm_jcs, comm_digest) = decode_commitment_strict(&raw_comm)?;
                if comm.opportunity != entry.opportunity {
                    return Err(ForecastError::chronology_or_roster(format!(
                        "tape entry opportunity `{}` != commitment opportunity `{}`",
                        entry.opportunity, comm.opportunity
                    )));
                }
                if raw_comm != comm_jcs || comm_digest != entry.manifest_digest {
                    return Err(ForecastError::chronology_or_roster(format!(
                        "commitment `{}` digest mismatch (stored {}, recomputed {})",
                        entry.opportunity, entry.manifest_digest, comm_digest
                    )));
                }
                let row = comm.validate_against_roster(&roster, roster_digest)?;
                let dist_p = entry.distribution_path.as_deref().ok_or_else(|| {
                    ForecastError::chronology_or_roster(
                        "commitment entry missing distribution_path",
                    )
                })?;
                let base_p = entry.baseline_path.as_deref().ok_or_else(|| {
                    ForecastError::chronology_or_roster("commitment entry missing baseline_path")
                })?;
                let inp_p = entry.input_path.as_deref().ok_or_else(|| {
                    ForecastError::chronology_or_roster("commitment entry missing input_path")
                })?;
                let dist_bytes = fs::read(tape_dir.join(validate_safe_tape_rel_path(dist_p)?))
                    .map_err(|e| ForecastError::io(format!("read {dist_p}: {e}")))?;
                let base_bytes = fs::read(tape_dir.join(validate_safe_tape_rel_path(base_p)?))
                    .map_err(|e| ForecastError::io(format!("read {base_p}: {e}")))?;
                let inp_bytes = fs::read(tape_dir.join(validate_safe_tape_rel_path(inp_p)?))
                    .map_err(|e| ForecastError::io(format!("read {inp_p}: {e}")))?;
                comm.verify_pinned_streams(&dist_bytes, &base_bytes, &inp_bytes)?;

                let wit_p = entry.witness_path.as_deref().ok_or_else(|| {
                    ForecastError::unwitnessed_or_late("commitment entry missing witness_path")
                })?;
                let expected_wit_digest = entry.witness_digest.ok_or_else(|| {
                    ForecastError::unwitnessed_or_late("commitment entry missing witness_digest")
                })?;
                let cfg = witness_config.ok_or_else(|| {
                    ForecastError::unwitnessed_or_late(
                        "witness_config required to verify witnessed commitments",
                    )
                })?;
                let wit_path = tape_dir.join(validate_safe_tape_rel_path(wit_p)?);
                let raw_wit = fs::read(&wit_path)
                    .map_err(|e| ForecastError::io(format!("read {wit_p}: {e}")))?;
                let (wit_jcs, wit_digest) = canonicalize_strict_json_bytes(&raw_wit)?;
                if wit_digest != expected_wit_digest {
                    return Err(ForecastError::unwitnessed_or_late(format!(
                        "witness digest mismatch for `{}`",
                        entry.opportunity
                    )));
                }
                let witness: IntakeWitnessRecord =
                    serde_json::from_slice(&wit_jcs).map_err(|e| {
                        ForecastError::unwitnessed_or_late(format!("invalid witness record: {e}"))
                    })?;
                let verdict = verify_intake_witness_for_roster(
                    &roster,
                    &witness,
                    read_time_evidence(&wit_path)?.as_deref(),
                    cfg,
                    policy,
                    &comm,
                    row,
                )?;
                if !verdict.is_eligible() {
                    return Err(ForecastError::unwitnessed_or_late(format!(
                        "witness chronology failed on verify for `{}`",
                        entry.opportunity
                    )));
                }
                committed_opps.push(entry.opportunity.clone());
            }
            "disposition" => {
                let raw_disp = fs::read(tape_dir.join(manifest_rel))
                    .map_err(|e| ForecastError::io(format!("read {}: {e}", entry.manifest_path)))?;
                let (disp_jcs, disp_digest) = canonicalize_strict_json_bytes(&raw_disp)?;
                if disp_digest != entry.manifest_digest {
                    return Err(ForecastError::chronology_or_roster(format!(
                        "disposition `{}` digest mismatch",
                        entry.opportunity
                    )));
                }
                let disp: RowDispositionRecord =
                    serde_json::from_slice(&disp_jcs).map_err(|e| {
                        ForecastError::chronology_or_roster(format!("invalid disposition: {e}"))
                    })?;
                disp.validate()?;
                if disp.opportunity != entry.opportunity {
                    return Err(ForecastError::chronology_or_roster(format!(
                        "tape entry opportunity `{}` != disposition opportunity `{}`",
                        entry.opportunity, disp.opportunity
                    )));
                }
                dispositions.push(disp);
            }
            other => {
                return Err(ForecastError::chronology_or_roster(format!(
                    "unknown tape entry kind `{other}`"
                )));
            }
        }
    }

    let coverage = audit_roster_coverage(&roster, &committed_opps, &dispositions)?;
    if !coverage.complete
        || stored_header.due_rows != coverage.due_rows
        || stored_header.committed_rows != coverage.committed_rows
        || stored_header.disposition_rows != coverage.disposition_rows
        || stored_header.open_rows != 0
    {
        return Err(ForecastError::chronology_or_roster(
            "tape header counts disagree with recomputed roster coverage",
        ));
    }
    Ok((stored_header, header_digest))
}

// ---------------------------------------------------------------------------
// Standalone CLI dispatcher (`xtask forecast-day1 <subcommand>`)
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct CliErrorOutput<'a> {
    status: &'static str,
    exit_code: i32,
    refusal_code: Option<&'a str>,
    message: &'a str,
    next_action: &'a str,
}

pub(crate) fn print_error(err: &ForecastError) -> i32 {
    let payload = CliErrorOutput {
        status: "refused",
        exit_code: err.exit_code,
        refusal_code: err.code.as_deref(),
        message: &err.message,
        next_action: &err.next_action,
    };
    match encode_jcs_and_digest(&payload) {
        Ok((bytes, _)) => {
            if let Ok(s) = String::from_utf8(bytes) {
                println!("{s}");
            }
        }
        Err(_) => {
            eprintln!("{err}");
        }
    }
    err.exit_code
}

pub(crate) fn print_ok<T: Serialize>(value: &T) -> i32 {
    match encode_jcs_and_digest(value) {
        Ok((bytes, _)) => match String::from_utf8(bytes) {
            Ok(s) => {
                println!("{s}");
                EXIT_OK
            }
            Err(e) => print_error(&ForecastError::io(format!("utf8 output error: {e}"))),
        },
        Err(e) => print_error(&e),
    }
}

pub(crate) fn parse_flag_value(
    args: &[String],
    flag: &str,
) -> Result<Option<String>, ForecastError> {
    let mut found: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == flag {
            let val = args.get(i + 1).ok_or_else(|| {
                ForecastError::cli_usage(format!("flag `{flag}` requires a value"))
            })?;
            if found.is_some() {
                return Err(ForecastError::cli_usage(format!(
                    "flag `{flag}` supplied more than once"
                )));
            }
            found = Some(val.clone());
            i += 2;
        } else {
            i += 1;
        }
    }
    Ok(found)
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

/// Entry point for `xtask forecast-day1 <subcommand> ...`.
///
/// Subcommands:
/// - `check-lanes --file <path> [--expected-digest <hex>]`
/// - `freeze-roster --lanes <path> --roster <path> --out <path>`
/// - `write-commitment --roster <path> --spec <path> --dist <path> --baseline <path> --inputs <path> --out-dir <dir>`
/// - `check-witness --commitment <path> --roster <path> [--witness-config <path>] [--witness-record <path>] [--time-evidence <path>] [--allow-synthetic-fixture]`
/// - `record-disposition --roster <path> --disposition <path> --out <path>`
/// - `seal-tape --lanes <path> --tape-dir <dir> [--witness-config <path>] [--allow-synthetic-fixture]`
pub fn run_cli(args: &[String]) -> i32 {
    match run_cli_inner(args) {
        Ok(code) => code,
        Err(err) => print_error(&err),
    }
}

fn run_cli_inner(args: &[String]) -> Result<i32, ForecastError> {
    let subcmd = args
        .first()
        .map(String::as_str)
        .ok_or_else(|| {
            ForecastError::cli_usage(
                "missing forecast-day1 subcommand (check-lanes|freeze-roster|write-commitment|check-witness|record-disposition|seal-tape)",
            )
        })?;
    let rest = &args[1..];

    match subcmd {
        "check-lanes" => {
            let file = parse_flag_value(rest, "--file")?
                .unwrap_or_else(|| "registries/forecast_lanes.toml".to_string());
            let expected = parse_flag_value(rest, "--expected-digest")?;
            let bytes =
                fs::read(&file).map_err(|e| ForecastError::io(format!("read `{file}`: {e}")))?;
            let (reg, digest) = validate_forecast_lanes_toml(&bytes)?;
            if let Some(exp_hex) = expected {
                let exp_digest = Digest::parse_hex(&exp_hex)?;
                if digest != exp_digest {
                    return Err(ForecastError::chronology_or_roster(format!(
                        "lanes file digest {} != expected {}",
                        digest, exp_digest
                    )));
                }
            }
            #[derive(Serialize)]
            struct LanesCheckOut {
                status: &'static str,
                schema_version: String,
                lane_count: usize,
                lane_ids: Vec<String>,
                lanes_file_digest: Digest,
                operating_skill_claim: bool,
            }
            let out = LanesCheckOut {
                status: "ok",
                schema_version: reg.schema_version,
                lane_count: reg.lanes.len(),
                lane_ids: reg.lanes.into_iter().map(|l| l.id).collect(),
                lanes_file_digest: digest,
                operating_skill_claim: reg.operating_skill_claim,
            };
            Ok(print_ok(&out))
        }
        "freeze-roster" => {
            let lanes_path = parse_flag_value(rest, "--lanes")?
                .ok_or_else(|| ForecastError::cli_usage("--lanes is required"))?;
            let roster_in = parse_flag_value(rest, "--roster")?
                .ok_or_else(|| ForecastError::cli_usage("--roster is required"))?;
            let out_path = parse_flag_value(rest, "--out")?
                .ok_or_else(|| ForecastError::cli_usage("--out is required"))?;
            let lanes_bytes = fs::read(&lanes_path)
                .map_err(|e| ForecastError::io(format!("read `{lanes_path}`: {e}")))?;
            let (_, lanes_digest) = validate_forecast_lanes_toml(&lanes_bytes)?;
            let raw_roster = fs::read(&roster_in)
                .map_err(|e| ForecastError::io(format!("read `{roster_in}`: {e}")))?;
            let roster = decode_roster_strict(&raw_roster)?;
            let (jcs_bytes, roster_digest) =
                roster.canonical_bytes_and_digest(Some(lanes_digest))?;
            if let Some(parent) = Path::new(&out_path).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent).map_err(|e| ForecastError::io(format!("mkdir: {e}")))?;
            }
            fs::write(&out_path, &jcs_bytes)
                .map_err(|e| ForecastError::io(format!("write `{out_path}`: {e}")))?;
            #[derive(Serialize)]
            struct FreezeOut {
                status: &'static str,
                roster_id: String,
                lanes_file_digest: Digest,
                roster_digest: Digest,
                row_count: usize,
                synthetic: bool,
            }
            Ok(print_ok(&FreezeOut {
                status: "ok",
                roster_id: roster.roster_id,
                lanes_file_digest: lanes_digest,
                roster_digest,
                row_count: roster.rows.len(),
                synthetic: roster.synthetic,
            }))
        }
        "write-commitment" => {
            let roster_path = parse_flag_value(rest, "--roster")?
                .ok_or_else(|| ForecastError::cli_usage("--roster is required"))?;
            let spec_path = parse_flag_value(rest, "--spec")?
                .ok_or_else(|| ForecastError::cli_usage("--spec is required"))?;
            let dist_path = parse_flag_value(rest, "--dist")?
                .ok_or_else(|| ForecastError::cli_usage("--dist is required"))?;
            let base_path = parse_flag_value(rest, "--baseline")?
                .ok_or_else(|| ForecastError::cli_usage("--baseline is required"))?;
            let inp_path = parse_flag_value(rest, "--inputs")?
                .ok_or_else(|| ForecastError::cli_usage("--inputs is required"))?;
            let out_dir = parse_flag_value(rest, "--out-dir")?
                .ok_or_else(|| ForecastError::cli_usage("--out-dir is required"))?;

            let raw_roster = fs::read(&roster_path)
                .map_err(|e| ForecastError::io(format!("read `{roster_path}`: {e}")))?;
            let roster = decode_roster_strict(&raw_roster)?;
            let (_, roster_digest) = roster.canonical_bytes_and_digest(None)?;

            let raw_comm = fs::read(&spec_path)
                .map_err(|e| ForecastError::io(format!("read `{spec_path}`: {e}")))?;
            let (commitment, _, _) = decode_commitment_strict(&raw_comm)?;
            commitment.validate_against_roster(&roster, roster_digest)?;

            let dist_bytes = fs::read(&dist_path)
                .map_err(|e| ForecastError::io(format!("read `{dist_path}`: {e}")))?;
            let base_bytes = fs::read(&base_path)
                .map_err(|e| ForecastError::io(format!("read `{base_path}`: {e}")))?;
            let inp_bytes = fs::read(&inp_path)
                .map_err(|e| ForecastError::io(format!("read `{inp_path}`: {e}")))?;

            let (manifest_path, comm_digest) = write_commitment_artifacts(
                Path::new(&out_dir),
                &commitment,
                &dist_bytes,
                &base_bytes,
                &inp_bytes,
            )?;
            #[derive(Serialize)]
            struct WriteCommOut {
                status: &'static str,
                opportunity: String,
                roster_digest: Digest,
                commitment_digest: Digest,
                manifest_path: String,
            }
            Ok(print_ok(&WriteCommOut {
                status: "ok",
                opportunity: commitment.opportunity,
                roster_digest,
                commitment_digest: comm_digest,
                manifest_path: manifest_path.display().to_string(),
            }))
        }
        "check-witness" => {
            let comm_path = parse_flag_value(rest, "--commitment")?
                .ok_or_else(|| ForecastError::cli_usage("--commitment is required"))?;
            let roster_path = parse_flag_value(rest, "--roster")?
                .ok_or_else(|| ForecastError::cli_usage("--roster is required"))?;
            let witness_cfg_flag = parse_flag_value(rest, "--witness-config")?;
            let witness_rec_flag = parse_flag_value(rest, "--witness-record")?;
            let evidence = parse_flag_value(rest, "--time-evidence")?
                .map(|path| {
                    fs::read(&path).map_err(|e| ForecastError::io(format!("read `{path}`: {e}")))
                })
                .transpose()?;
            let allow_synthetic = has_flag(rest, "--allow-synthetic-fixture");

            let env_cfg = std::env::var(WITNESS_CONFIG_ENV_VAR).ok();
            let trust_cfg = load_witness_trust_config(
                witness_cfg_flag.as_deref().map(Path::new),
                env_cfg.as_deref(),
                allow_synthetic,
            )?;

            let raw_roster = fs::read(&roster_path)
                .map_err(|e| ForecastError::io(format!("read `{roster_path}`: {e}")))?;
            let roster = decode_roster_strict(&raw_roster)?;
            let (_, roster_digest) = roster.canonical_bytes_and_digest(None)?;

            let raw_comm = fs::read(&comm_path)
                .map_err(|e| ForecastError::io(format!("read `{comm_path}`: {e}")))?;
            let (commitment, _, comm_digest) = decode_commitment_strict(&raw_comm)?;
            let row = commitment.validate_against_roster(&roster, roster_digest)?;

            let rec_path = witness_rec_flag.ok_or_else(|| {
                ForecastError::unwitnessed_or_late(
                    "--witness-record is required; this tool never signs as a witness",
                )
            })?;
            let raw_wit = fs::read(&rec_path)
                .map_err(|e| ForecastError::io(format!("read `{rec_path}`: {e}")))?;
            let (wit_jcs, wit_digest) = canonicalize_strict_json_bytes(&raw_wit)?;
            let witness: IntakeWitnessRecord = serde_json::from_slice(&wit_jcs).map_err(|e| {
                ForecastError::unwitnessed_or_late(format!("invalid witness record: {e}"))
            })?;

            let verdict = verify_intake_witness_for_roster(
                &roster,
                &witness,
                evidence.as_deref(),
                &trust_cfg,
                &ANCHOR_POLICY,
                &commitment,
                row,
            )?;
            match verdict {
                ChronologyVerdict::Eligible {
                    witness_upper_bound_ns,
                    intake_deadline_ns,
                    earliest_disclosure_lower_bound_ns,
                } => {
                    #[derive(Serialize)]
                    struct WitnessCheckOut {
                        status: &'static str,
                        witness_id: String,
                        witness_digest: Digest,
                        commitment_digest: Digest,
                        witness_upper_bound_ns: ObservationTime,
                        intake_deadline_ns: ObservationTime,
                        earliest_disclosure_lower_bound_ns: ObservationTime,
                    }
                    Ok(print_ok(&WitnessCheckOut {
                        status: "ok",
                        witness_id: witness.witness_id,
                        witness_digest: wit_digest,
                        commitment_digest: comm_digest,
                        witness_upper_bound_ns,
                        intake_deadline_ns,
                        earliest_disclosure_lower_bound_ns,
                    }))
                }
                ChronologyVerdict::Withheld {
                    refusal_code,
                    exit_code,
                    reason,
                    ..
                } => Err(ForecastError {
                    code: Some(refusal_code),
                    exit_code,
                    message: reason,
                    next_action: "fquarry forecast due --lane L".to_string(),
                }),
            }
        }
        "record-disposition" => {
            let roster_path = parse_flag_value(rest, "--roster")?
                .ok_or_else(|| ForecastError::cli_usage("--roster is required"))?;
            let disp_in = parse_flag_value(rest, "--disposition")?
                .ok_or_else(|| ForecastError::cli_usage("--disposition is required"))?;
            let out_path = parse_flag_value(rest, "--out")?
                .ok_or_else(|| ForecastError::cli_usage("--out is required"))?;

            let raw_roster = fs::read(&roster_path)
                .map_err(|e| ForecastError::io(format!("read `{roster_path}`: {e}")))?;
            let roster = decode_roster_strict(&raw_roster)?;

            let raw_disp = fs::read(&disp_in)
                .map_err(|e| ForecastError::io(format!("read `{disp_in}`: {e}")))?;
            let (disp_jcs, disp_digest) = canonicalize_strict_json_bytes(&raw_disp)?;
            let disp: RowDispositionRecord = serde_json::from_slice(&disp_jcs).map_err(|e| {
                ForecastError::chronology_or_roster(format!("invalid disposition: {e}"))
            })?;
            disp.validate()?;
            if roster.row_by_id(&disp.opportunity).is_none() {
                return Err(ForecastError::chronology_or_roster(format!(
                    "disposition references unknown opportunity `{}`",
                    disp.opportunity
                )));
            }
            if let Some(parent) = Path::new(&out_path).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent).map_err(|e| ForecastError::io(format!("mkdir: {e}")))?;
            }
            fs::write(&out_path, &disp_jcs)
                .map_err(|e| ForecastError::io(format!("write `{out_path}`: {e}")))?;
            #[derive(Serialize)]
            struct DispOut {
                status: &'static str,
                opportunity: String,
                kind: DispositionKind,
                disposition_digest: Digest,
            }
            Ok(print_ok(&DispOut {
                status: "ok",
                opportunity: disp.opportunity,
                kind: disp.kind,
                disposition_digest: disp_digest,
            }))
        }
        "seal-tape" => {
            let lanes_path = parse_flag_value(rest, "--lanes")?
                .ok_or_else(|| ForecastError::cli_usage("--lanes is required"))?;
            let tape_dir = parse_flag_value(rest, "--tape-dir")?
                .ok_or_else(|| ForecastError::cli_usage("--tape-dir is required"))?;
            let witness_cfg_flag = parse_flag_value(rest, "--witness-config")?;
            let allow_synthetic = has_flag(rest, "--allow-synthetic-fixture");

            let env_cfg = std::env::var(WITNESS_CONFIG_ENV_VAR).ok();
            let trust_cfg = if witness_cfg_flag.is_some()
                || env_cfg.as_deref().is_some_and(|s| !s.trim().is_empty())
            {
                Some(load_witness_trust_config(
                    witness_cfg_flag.as_deref().map(Path::new),
                    env_cfg.as_deref(),
                    allow_synthetic,
                )?)
            } else {
                None
            };

            let (header, _, header_digest) = seal_day1_tape(
                Path::new(&lanes_path),
                Path::new(&tape_dir),
                trust_cfg.as_ref(),
                allow_synthetic,
            )?;
            #[derive(Serialize)]
            struct SealOut {
                status: &'static str,
                header_digest: Digest,
                codec_version: String,
                digest_algorithm: String,
                lanes_file_digest: Digest,
                roster_digest: Digest,
                trust_status: TapeTrustStatus,
                due_rows: u64,
                committed_rows: u64,
                disposition_rows: u64,
                open_rows: u64,
            }
            Ok(print_ok(&SealOut {
                status: "ok",
                header_digest,
                codec_version: header.codec_version,
                digest_algorithm: header.digest_algorithm,
                lanes_file_digest: header.lanes_file_digest,
                roster_digest: header.roster_digest,
                trust_status: header.trust_status,
                due_rows: header.due_rows,
                committed_rows: header.committed_rows,
                disposition_rows: header.disposition_rows,
                open_rows: header.open_rows,
            }))
        }
        "verify-tape" => {
            let lanes_path = parse_flag_value(rest, "--lanes")?
                .ok_or_else(|| ForecastError::cli_usage("--lanes is required"))?;
            let tape_dir = parse_flag_value(rest, "--tape-dir")?
                .ok_or_else(|| ForecastError::cli_usage("--tape-dir is required"))?;
            let witness_cfg_flag = parse_flag_value(rest, "--witness-config")?;
            let allow_synthetic = has_flag(rest, "--allow-synthetic-fixture");

            let env_cfg = std::env::var(WITNESS_CONFIG_ENV_VAR).ok();
            let trust_cfg = if witness_cfg_flag.is_some()
                || env_cfg.as_deref().is_some_and(|s| !s.trim().is_empty())
            {
                Some(load_witness_trust_config(
                    witness_cfg_flag.as_deref().map(Path::new),
                    env_cfg.as_deref(),
                    allow_synthetic,
                )?)
            } else {
                None
            };

            let (header, header_digest) = verify_day1_tape(
                Path::new(&lanes_path),
                Path::new(&tape_dir),
                trust_cfg.as_ref(),
                allow_synthetic,
            )?;
            #[derive(Serialize)]
            struct VerifyOut {
                status: &'static str,
                header_digest: Digest,
                codec_version: String,
                digest_algorithm: String,
                lanes_file_digest: Digest,
                roster_digest: Digest,
                trust_status: TapeTrustStatus,
                due_rows: u64,
                committed_rows: u64,
                disposition_rows: u64,
            }
            Ok(print_ok(&VerifyOut {
                status: "ok",
                header_digest,
                codec_version: header.codec_version,
                digest_algorithm: header.digest_algorithm,
                lanes_file_digest: header.lanes_file_digest,
                roster_digest: header.roster_digest,
                // verify_day1_tape refused unless this equals the recomputed status.
                trust_status: header.trust_status,
                due_rows: header.due_rows,
                committed_rows: header.committed_rows,
                disposition_rows: header.disposition_rows,
            }))
        }
        other => Err(ForecastError::cli_usage(format!(
            "unknown forecast-day1 subcommand `{other}`"
        ))),
    }
}
