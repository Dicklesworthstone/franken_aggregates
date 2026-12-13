//! FMT-EXCHANGE-1 v1 leaf DTO and strict canonical decoder (§13.4, BD-008).
//!
//! Identifiers are wire projections. Storage, scope admission, producer authentication
//! and source-access authorization belong to consumers, never to this leaf crate.

pub mod geo;

use std::fmt;

use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::exact::ExactU128;
use crate::{WireDigest, WireError, WireErrorKind};

pub const EXCHANGE_SCHEMA_V1: &str = "fquarry.exchange.v1";

/// The body is preserved byte for byte. CanonicalJson additionally requires JCS.
///
/// Decoding accepts only the canonical strings `"opaque"` and `"canonical_json"`; the
/// map form `{"opaque":null}` that a derived decoder would also accept is refused, so
/// one value has exactly one wire spelling (review #34(2)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BodyEncoding {
    Opaque,
    CanonicalJson,
}

/// Genesis is explicit; an omitted parent never silently means an empty history.
///
/// Wire form: `{"kind":"genesis"}` or `{"digest":"<hex>","kind":"head"}`. Decoding refuses
/// the positional `["genesis",null]`, a `"digest":null` on genesis, a head without a
/// digest and any other key (review #34(2)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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
/// Decoding accepts only the JSON object form; a positional array is refused (#34(2)).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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

fn shape_error<E: de::Error>(kind: WireErrorKind, message: impl Into<String>) -> E {
    E::custom(WireError::new(kind, message))
}

impl<'de> Deserialize<'de> for BodyEncoding {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BodyEncodingVisitor;
        impl Visitor<'_> for BodyEncodingVisitor {
            type Value = BodyEncoding;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("the body encoding string \"opaque\" or \"canonical_json\"")
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                match v {
                    "opaque" => Ok(BodyEncoding::Opaque),
                    "canonical_json" => Ok(BodyEncoding::CanonicalJson),
                    other => Err(shape_error(
                        WireErrorKind::InvalidPayloadHeader,
                        format!("unknown exchange body encoding `{other}`"),
                    )),
                }
            }
        }
        deserializer.deserialize_str(BodyEncodingVisitor)
    }
}

impl<'de> Deserialize<'de> for ExpectedParent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ExpectedParentVisitor;
        impl<'de> Visitor<'de> for ExpectedParentVisitor {
            type Value = ExpectedParent;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "an expected-parent object {\"kind\":\"genesis\"} or {\"digest\":\"<hex>\",\"kind\":\"head\"}",
                )
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut kind: Option<String> = None;
                let mut digest: Option<WireDigest> = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "kind" if kind.is_none() => kind = Some(map.next_value()?),
                        "digest" if digest.is_none() => digest = Some(map.next_value()?),
                        "kind" | "digest" => {
                            return Err(shape_error(
                                WireErrorKind::DuplicateKey,
                                format!("duplicate `{key}` field in ExpectedParent"),
                            ));
                        }
                        other => {
                            return Err(shape_error(
                                WireErrorKind::UnknownField,
                                format!("unknown field `{other}` in ExpectedParent"),
                            ));
                        }
                    }
                }
                match (kind.as_deref(), digest) {
                    (Some("genesis"), None) => Ok(ExpectedParent::Genesis),
                    (Some("head"), Some(digest)) => Ok(ExpectedParent::Head(digest)),
                    (Some("genesis"), Some(_)) => Err(shape_error(
                        WireErrorKind::InvalidPayloadHeader,
                        "a genesis parent carries no digest",
                    )),
                    (Some("head"), None) => Err(shape_error(
                        WireErrorKind::InvalidPayloadHeader,
                        "a head parent requires its digest",
                    )),
                    (Some(other), _) => Err(shape_error(
                        WireErrorKind::InvalidPayloadHeader,
                        format!("unknown expected-parent kind `{other}`"),
                    )),
                    (None, _) => Err(shape_error(
                        WireErrorKind::InvalidPayloadHeader,
                        "missing `kind` field in ExpectedParent",
                    )),
                }
            }
        }
        deserializer.deserialize_map(ExpectedParentVisitor)
    }
}

impl<'de> Deserialize<'de> for ExchangeManifest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The derived field decoder runs only behind visit_map, so the positional form
        // a derived struct decoder would also accept never reaches it.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            schema: String,
            bytes: ExactU128,
            body: WireDigest,
            purpose: String,
            cut: String,
            parent: ExpectedParent,
            producer: String,
            source_access: String,
            body_encoding: BodyEncoding,
        }
        struct ExchangeManifestVisitor;
        impl<'de> Visitor<'de> for ExchangeManifestVisitor {
            type Value = ExchangeManifest;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an exchange manifest object")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                let f = Fields::deserialize(de::value::MapAccessDeserializer::new(map))?;
                Ok(ExchangeManifest {
                    schema: f.schema,
                    bytes: f.bytes,
                    body: f.body,
                    purpose: f.purpose,
                    cut: f.cut,
                    parent: f.parent,
                    producer: f.producer,
                    source_access: f.source_access,
                    body_encoding: f.body_encoding,
                })
            }
        }
        deserializer.deserialize_map(ExchangeManifestVisitor)
    }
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
