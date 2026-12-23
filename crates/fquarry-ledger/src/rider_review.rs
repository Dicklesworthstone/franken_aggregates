//! The owner's signature on a licence disposition (BD-019.01, `FMT-RIDER-1`).
//!
//! `fquarry-core` holds the disposition and its admission rule and has no cryptography. `xtask check-rider` and
//! `fquarry policy rider-status` both check the signature here, so they cannot answer differently.

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::data_contract::rider::{
    GateEvaluationMode, ReviewSignatureCheck, RiderDisposition, RiderRefusal, RiderRefusalReason,
    SignatureStatus, TrustRootClass, TrustedReviewIdentity,
};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::steplog::blake3_digest;

/// The owner's review identity in the text of `registries/rider_trust.json`, or none while that file holds `null`.
/// A test key is refused with FQUARRY-REF-269.
pub fn owner_review_identity(json: &[u8]) -> Result<Option<TrustedReviewIdentity>, RiderRefusal> {
    let (identity, _): (Option<TrustedReviewIdentity>, _) =
        from_strict_json(json, DecodeBudget::standard()).map_err(|e| {
            RiderRefusal::new(
                RiderRefusalReason::SchemaOrDecodeError,
                format!("strict trusted review identity JSON decode failed: {e}"),
            )
        })?;
    if let Some(identity) = &identity {
        identity.require_owner_trust_root()?;
    }
    Ok(identity)
}

/// Check the review signature of `disposition` with the key of `trusted_identity`, if there is one.
///
/// The signed message starts with a domain tag of the identity's trust class. A signature of a test key therefore never
/// verifies under an owner identity, not even if somebody clears `is_test_trust_root`. In `ProductionOwnerOnly` a test
/// identity is rejected before its key is used.
pub fn verify_disposition_signature_for_mode(
    disposition: &RiderDisposition,
    trusted_identity: Option<&TrustedReviewIdentity>,
    mode: GateEvaluationMode,
) -> ReviewSignatureCheck {
    let review = &disposition.review_signature;
    let Some(trust) = trusted_identity.filter(|_| review.status == SignatureStatus::Signed) else {
        return ReviewSignatureCheck::UnsignedOrPending;
    };
    let trust_class = trust.trust_class();
    if mode == GateEvaluationMode::ProductionOwnerOnly
        && trust_class == TrustRootClass::EphemeralTestOnly
    {
        return ReviewSignatureCheck::TestTrustRootRejected {
            key_id: trust.key_id.clone(),
        };
    }
    if review.key_id != trust.key_id {
        return ReviewSignatureCheck::UntrustedKey {
            key_id: review.key_id.clone(),
        };
    }
    if trust.algorithm != "ed25519" || review.algorithm != "ed25519" {
        return ReviewSignatureCheck::InvalidSignature {
            detail: format!(
                "unsupported signature algorithm `{}` (expected `ed25519`)",
                review.algorithm
            ),
        };
    }
    match verified_preimage(disposition, trust, trust_class) {
        Ok(preimage) => ReviewSignatureCheck::Verified {
            key_id: trust.key_id.clone(),
            signature_hex: review.signature_hex.clone(),
            preimage_blake3: blake3_digest(&preimage),
            trust_class,
        },
        Err(detail) => ReviewSignatureCheck::InvalidSignature { detail },
    }
}

/// The message that the signature covers, if the signature is right.
fn verified_preimage(
    disposition: &RiderDisposition,
    trust: &TrustedReviewIdentity,
    trust_class: TrustRootClass,
) -> Result<Vec<u8>, String> {
    let preimage = disposition
        .canonical_signing_preimage_for_trust_class(trust_class)
        .map_err(|e| format!("failed building signing preimage: {}", e.message))?;
    let key = HexBytes::<32>::parse(&trust.public_key_hex)
        .map_err(|e| format!("invalid trusted Ed25519 public key: {e}"))?;
    let key = VerifyingKey::from_bytes(&key.0)
        .map_err(|e| format!("malformed Ed25519 public key: {e}"))?;
    let signature = HexBytes::<64>::parse(&disposition.review_signature.signature_hex)
        .map_err(|e| format!("invalid Ed25519 signature hex: {e}"))?;
    key.verify_strict(&preimage, &Signature::from_bytes(&signature.0))
        .map_err(|e| format!("Ed25519 strict signature verification failed: {e}"))?;
    Ok(preimage)
}
