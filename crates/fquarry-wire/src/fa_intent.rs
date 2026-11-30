//! FMT-FAINTENT-1 v1 wire DTOs (`FaIntentEnvelope` and `PostSlotKey`, §39.4).
//!
//! Boundary (§39.4, BD-003):
//! - Carries the exact v1 §39.4 fields with `world` and `site` as wire projections
//!   and exact counters (`generation`) encoded strictly as canonical decimal strings.
//! - Zero dependency on `fquarry-core`, `fquarry-runtime`, or `franken_accounting`.
//! - `PostSlot`, `PostSlotState`, `VerifiedFaReceipt`, `FaCapabilityEvidence`, and
//!   `FaPopulationManifestEval` belong to BD-042.02 (`fquarry-runtime::fa_bridge`).

use serde::{Deserialize, Serialize};

use crate::canonical::{DecodeBudget, SignedJsonPayload, from_strict_json, to_jcs_bytes};
use crate::exact::ExactU128;
use crate::{WireDigest, WireError, WireErrorKind, WorldRef};

/// Canonical schema identifier for `FMT-FAINTENT-1` v1 (§39.4).
pub const FA_INTENT_SCHEMA_V1: &str = "fquarry.fa_intent.v1";
/// Registered purpose string when wrapping `FaIntentEnvelope` in `SignedJsonPayload`.
pub const FA_INTENT_SIGN_PURPOSE: &str = "fa_outbox_intent_v1";

/// Stable accounting post-slot coordinates (`FMT-FAINTENT-1`, §39.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostSlotKey {
    pub book: String,
    pub branch: String,
    pub owner: String,
    /// Wire projection of `SiteId` (no `fquarry-core` dependency).
    pub site: String,
    pub family: String,
    pub period: String,
    /// Exact generation counter encoded strictly as a canonical base-10 string (§12.4).
    pub generation: ExactU128,
    pub part: String,
}

impl PostSlotKey {
    /// Validate that every identifier component is non-empty.
    pub fn validate(&self) -> Result<(), WireError> {
        let fields: [(&str, &str); 7] = [
            ("book", &self.book),
            ("branch", &self.branch),
            ("owner", &self.owner),
            ("site", &self.site),
            ("family", &self.family),
            ("period", &self.period),
            ("part", &self.part),
        ];
        for (name, val) in fields {
            if val.trim().is_empty() {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!("PostSlotKey.{name} must be non-empty"),
                ));
            }
        }
        Ok(())
    }
}

/// Versioned `FMT-FAINTENT-1` v1 outbox intent envelope (§39.4 verbatim fields).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaIntentEnvelope {
    pub schema: String,
    pub key: PostSlotKey,
    pub world: WorldRef,
    pub cutoff: String,
    pub policy: WireDigest,
    pub source_root: WireDigest,
    pub effects: String,
    pub gross_fold: WireDigest,
    pub intent_body: String,
}

impl FaIntentEnvelope {
    /// Validate `FMT-FAINTENT-1` v1 schema version, slot key, and required references.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema != FA_INTENT_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported FaIntentEnvelope schema `{}`; expected `{FA_INTENT_SCHEMA_V1}`",
                    self.schema
                ),
            ));
        }
        self.key.validate()?;
        for (name, val) in [
            ("cutoff", self.cutoff.as_str()),
            ("effects", self.effects.as_str()),
            ("intent_body", self.intent_body.as_str()),
        ] {
            if val.trim().is_empty() {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!("FaIntentEnvelope.{name} must be non-empty"),
                ));
            }
        }
        Ok(())
    }

    /// Encode to canonical RFC 8785 JCS UTF-8 bytes after validating v1 invariants.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, budget)
    }

    /// Wrap this validated intent inside a `SignedJsonPayload` for external signing.
    pub fn into_signed_payload(self) -> Result<SignedJsonPayload<Self>, WireError> {
        self.validate()?;
        SignedJsonPayload::new(FA_INTENT_SCHEMA_V1, FA_INTENT_SIGN_PURPOSE, self)
    }
}

/// Strictly decode an `FaIntentEnvelope` from raw JSON bytes under `budget`.
///
/// Rejects unknown fields, duplicate keys, numeric `generation` counters,
/// unsupported schema versions, and invalid digests with `FQUARRY-REF-491` (exit 8).
pub fn decode_fa_intent_strict(
    raw: &[u8],
    budget: DecodeBudget,
) -> Result<(FaIntentEnvelope, Vec<u8>), WireError> {
    let (intent, jcs): (FaIntentEnvelope, Vec<u8>) = from_strict_json(raw, budget)?;
    intent.validate()?;
    Ok((intent, jcs))
}
