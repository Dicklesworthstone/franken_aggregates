#![forbid(unsafe_code)]
//! `fquarry-wire` — leaf wire interchange crate (BD-003, BD-008, BD-017).
//!
//! Owns `FMT-ENV-1` (`envelope`), `NoClaimFlags` (`noclaim`), `FMT-FAINTENT-1` v1
//! (`fa_intent`), the exact decimal-string & reduced-ratio codec (`exact`), the
//! strict bounded JSON / RFC 8785 JCS / `SignedJsonPayload` preimage codec (`canonical`),
//! and the hash-linked e2e step-log writer and offline checker (`steplog`, BD-017).
//! `exchange` owns the context-bound `FMT-EXCHANGE-1` manifest DTO and canonical decoder.
//! `time_anchor` checks an outside proof of time and `commitment_log` the daily commitment
//! manifests that such proofs cover (BD-048.01).
//!
//! Boundary (§12.4, §36.4):
//! - Depends solely on `std`, `serde`, `serde_json`, `blake3` and `sha2` (no `fquarry-core`,
//!   no `fquarry-runtime`, no signing/verification cryptography). `sha2` serves `time_anchor` and
//!   `commitment_log`: Bitcoin proof of work is defined over SHA-256.
//! - Never signs or verifies signatures; builds JCS bytes and signing preimages and
//!   carries signature material strictly as opaque metadata.

pub mod canonical;
pub mod commitment_log;
pub mod corpus;
pub mod envelope;
pub mod exact;
pub mod exchange;
pub mod fa_intent;
pub mod hex;
pub mod noclaim;
pub mod steplog;
pub mod time_anchor;

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Refusal code emitted for every wire validation failure (§12.5, App. I.3).
pub const FQUARRY_REF_491: &str = "FQUARRY-REF-491";
/// Exit code associated with `FQUARRY-REF-491` (§12.4: verification failure).
pub const FQUARRY_REF_491_EXIT: u8 = 8;
/// Registered remedy for `FQUARRY-REF-491` (§12.5).
pub const FQUARRY_REF_491_NEXT_ACTION: &str = "fquarry robot-docs refusal FQUARRY-REF-491";

/// Typed classification for `FQUARRY-REF-491` wire validation failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireErrorKind {
    InvalidDecimalInt,
    InvalidRatio,
    NonCanonicalRatio,
    InvalidTimestamp,
    BoundedCounterOutOfRange,
    DuplicateKey,
    NegativeZero,
    InvalidUnicode,
    InvalidJsonSyntax,
    DecodeBudgetExceeded,
    UnknownField,
    UnsupportedSchemaVersion,
    InvalidNoClaimFlags,
    InvalidExitCode,
    StatusExitMismatch,
    EnvelopeContractViolation,
    InvalidDigest,
    InvalidWorldRef,
    InvalidPayloadHeader,
    PreimageMismatch,
    AnchorEmpty,
    AnchorTooManySteps,
    AnchorStepLength,
    AnchorHeaderCount,
    AnchorRootMismatch,
    AnchorLinkBroken,
    AnchorTargetTooEasy,
    AnchorWorkMissing,
    AnchorSubjectMismatch,
    ManifestInvalid,
    LogSequence,
    LogChainBroken,
    EntryNotInManifest,
}

/// Typed wire validation error mapped unconditionally to `FQUARRY-REF-491` (exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireError {
    pub code: String,
    pub exit_code: u8,
    pub kind: WireErrorKind,
    pub message: String,
    pub next_action: String,
}

impl WireError {
    /// Construct a `FQUARRY-REF-491` (exit 8) wire validation error.
    pub fn new(kind: WireErrorKind, message: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_491.to_string(),
            exit_code: FQUARRY_REF_491_EXIT,
            kind,
            message: message.into(),
            next_action: FQUARRY_REF_491_NEXT_ACTION.to_string(),
        }
    }
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}, {:?}): {}",
            self.code, self.exit_code, self.kind, self.message
        )
    }
}

impl std::error::Error for WireError {}

/// Canonical 64-lowercase-hex wire digest representation (32 bytes, e.g. BLAKE3-256).
///
/// `fquarry-wire` validates syntax only and performs no cryptographic hashing at BD-003.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WireDigest(String);

impl WireDigest {
    /// Validate and construct a canonical 64-character lowercase hexadecimal digest string.
    pub fn parse_hex(s: &str) -> Result<Self, WireError> {
        if s.len() != 64 {
            return Err(WireError::new(
                WireErrorKind::InvalidDigest,
                format!(
                    "wire digest must be 64 lowercase hex chars, got {}",
                    s.len()
                ),
            ));
        }
        if !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(WireError::new(
                WireErrorKind::InvalidDigest,
                "wire digest contains non-lowercase-hex character",
            ));
        }
        Ok(Self(s.to_string()))
    }

    /// Borrow the canonical 64-hex string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for WireDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for WireDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WireDigest({})", self.0)
    }
}

impl FromStr for WireDigest {
    type Err = WireError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_hex(s)
    }
}

impl Serialize for WireDigest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for WireDigest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct WireDigestVisitor;
        impl<'de> serde::de::Visitor<'de> for WireDigestVisitor {
            type Value = WireDigest;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a 64-character lowercase hexadecimal digest string")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                WireDigest::parse_hex(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(WireDigestVisitor)
    }
}

/// Wire projection of the four FrankenAggregates worlds (ADR-AUTH-01, §33.4 DESIGN).
///
/// `fquarry-core::ids` owns the domain `WorldRef` (BD-004) and projects into this wire
/// DTO so `Envelope.world` and `FaIntentEnvelope.world` carry one identical canonical tag
/// without introducing a `fquarry-wire -> fquarry-core` dependency edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorldRef {
    Sim,
    Replay,
    Shadow,
    Reality,
}

impl WorldRef {
    pub const fn as_str(self) -> &'static str {
        match self {
            WorldRef::Sim => "Sim",
            WorldRef::Replay => "Replay",
            WorldRef::Shadow => "Shadow",
            WorldRef::Reality => "Reality",
        }
    }

    pub fn parse_tag(s: &str) -> Result<Self, WireError> {
        match s {
            "Sim" => Ok(WorldRef::Sim),
            "Replay" => Ok(WorldRef::Replay),
            "Shadow" => Ok(WorldRef::Shadow),
            "Reality" => Ok(WorldRef::Reality),
            other => Err(WireError::new(
                WireErrorKind::InvalidWorldRef,
                format!("unknown world tag `{other}`; expected Sim, Replay, Shadow, or Reality"),
            )),
        }
    }
}

impl fmt::Display for WorldRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WorldRef {
    type Err = WireError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_tag(s)
    }
}

impl Serialize for WorldRef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for WorldRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct WorldRefVisitor;
        impl<'de> serde::de::Visitor<'de> for WorldRefVisitor {
            type Value = WorldRef;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one of the world strings \"Sim\", \"Replay\", \"Shadow\", \"Reality\"")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                WorldRef::parse_tag(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(WorldRefVisitor)
    }
}
