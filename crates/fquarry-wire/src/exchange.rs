//! FMT-EXCHANGE-1 v1 leaf DTO and strict canonical decoder (§13.4, BD-008).
//!
//! Identifiers are wire projections. Storage, scope admission, producer authentication
//! and source-access authorization belong to consumers, never to this leaf crate.

pub mod geo;

use serde::{Deserialize, Serialize};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::exact::ExactU128;
use crate::{WireDigest, WireError, WireErrorKind};

pub const EXCHANGE_SCHEMA_V1: &str = "fquarry.exchange.v1";

/// The body is preserved byte for byte. CanonicalJson additionally requires JCS.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyEncoding {
    Opaque,
    CanonicalJson,
}

/// Genesis is explicit; an omitted parent never silently means an empty history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "digest",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum ExpectedParent {
    Genesis,
    Head(WireDigest),
}

/// A scoped exchange manifest; its digest alone confers no right to reuse the body.
///
/// The eight §13.4 fields are retained. body_encoding pins whether the body is
/// opaque captured bytes or already canonical JSON; it never requests a rewrite.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExchangeManifest {
    pub schema: String,
    /// Exact decimal string on the wire, restricted to the §13.4 u64 length domain.
    pub bytes: ExactU128,
    pub body: WireDigest,
    pub purpose: String,
    pub cut: String,
    pub parent: ExpectedParent,
    pub producer: String,
    pub source_access: String,
    pub body_encoding: BodyEncoding,
}

impl ExchangeManifest {
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema != EXCHANGE_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                "unsupported exchange manifest schema",
            ));
        }
        if self.bytes.value() > u64::MAX as u128 {
            return Err(WireError::new(
                WireErrorKind::BoundedCounterOutOfRange,
                "exchange body byte count exceeds u64",
            ));
        }
        for (name, value) in [
            ("purpose", self.purpose.as_str()),
            ("cut", self.cut.as_str()),
            ("producer", self.producer.as_str()),
            ("source_access", self.source_access.as_str()),
        ] {
            if value.is_empty()
                || value.len() > 1024
                || value.chars().any(|c| c.is_whitespace() || c.is_control())
            {
                return Err(WireError::new(
                    WireErrorKind::InvalidPayloadHeader,
                    format!("exchange {name} must be a nonempty identifier of at most 1024 bytes"),
                ));
            }
        }
        Ok(())
    }

    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, budget)
    }
}

/// Decode already canonical manifest bytes with bounds enforced before typed decoding.
///
/// Refuses duplicate or unknown fields, noncanonical JSON, numeric lengths, invalid
/// digests, missing references and unsupported versions. This verifies the wire
/// contract only; a storage consumer must separately check its trusted context.
pub fn decode_exchange_manifest(
    raw: &[u8],
    budget: DecodeBudget,
) -> Result<ExchangeManifest, WireError> {
    let (manifest, canonical): (ExchangeManifest, Vec<u8>) = from_strict_json(raw, budget)?;
    if canonical != raw {
        return Err(WireError::new(
            WireErrorKind::InvalidPayloadHeader,
            "exchange manifest is not canonical JCS",
        ));
    }
    manifest.validate()?;
    if manifest.to_canonical_jcs_bytes(budget)? != raw {
        return Err(WireError::new(
            WireErrorKind::InvalidPayloadHeader,
            "exchange manifest does not use its canonical wire shape",
        ));
    }
    Ok(manifest)
}
