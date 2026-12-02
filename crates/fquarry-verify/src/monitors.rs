//! Cryptographically authenticated coverage-witness chronology, terminal-position,
//! and witnessed-shortfall checks (`monitors`, §40.5, INV-VERIFY-2).
//!
//! Every `CoverageWitness` carries a detached Ed25519 signature over its canonical
//! protocol-domain-tagged `SignedJsonPayload` preimage (`COVERAGE_WITNESS_SIGN_DOMAIN_TAG`),
//! verified via `VerifyingKey::verify_strict` against a trust-root-registered witness key
//! belonging to a principal strictly distinct from `bundle.producer`.
//!
//! Run and content binding (B2, DESIGN; schema `fquarry.coverage_witness.v2`): the signed
//! payload carries
//! - the §40.3 step-log `run_id` and `step_log_head`, the BLAKE3-256 of the canonical JCS bytes
//!   of the run's final step record (the hash-chain head, which transitively commits to every
//!   record and, through the genesis `prev`, to `run_id` and the roster digest); and
//! - `bundle_content_digest` = `VerifyBundle::compute_content_digest()`, the BLAKE3-256 of the
//!   bundle payload minus `coverage_witness`, `witness_payload`, `bundle_id` and `signature`
//!   (pins, inputs, steps, outputs, producer, independence, runner, clean-build manifest,
//!   declared support and argv).
//!
//! All three exist before the witness signs. `bundle_id` is deliberately NOT bound: it hashes
//! `witness_payload`, so binding it here would be a digest cycle; the content digest leaves out
//! exactly the witness fields for the same reason. `verify_bundle` checks the run binding with
//! `check_witness_run_binding` once the step log has verified, and the content binding with
//! `check_witness_content_binding` once the rerun has matched (before any `Pending` or `Pass`),
//! so a witness signed for one run or one bundle cannot be replayed into another bundle.

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::canonical::{DecodeBudget, SignedJsonPayload, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{
    BundleSignature, PrincipalId, VERIFY_BUDGET, VerifyBundle, decode_fixed_hex,
};
use crate::gates::steplog_verify::{VerifierStepRecord, compute_step_log_head};
use crate::gates::verdict::{EvidenceNeed, VerifyFailure};

/// Canonical schema tag for a §40.5 `CoverageWitness`. `v2` added the required run and
/// content binding fields (`run_id`, `step_log_head`, `bundle_content_digest`); `v1` witnesses
/// are refused.
pub const COVERAGE_WITNESS_SCHEMA_V2: &str = "fquarry.coverage_witness.v2";

/// Protocol domain tag for `CoverageWitness` Ed25519 witness signatures (§12.4, §40.5).
pub const COVERAGE_WITNESS_SIGN_DOMAIN_TAG: &str = "fquarry.verify.coverage_witness.sig.v1";

/// Registered signing purpose bound into `SignedJsonPayload` for witness attestation.
pub const COVERAGE_WITNESS_SIGN_PURPOSE: &str = "coverage_witness_attestation_v1";

/// Canonical unsigned payload of a `CoverageWitness` covered by `signature`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CoverageWitnessPayload<'a> {
    pub schema: &'a str,
    pub expected_roster_digest: &'a WireDigest,
    pub window_start: PosixNanos,
    pub window_end: PosixNanos,
    pub observed_at: PosixNanos,
    pub terminal_position: ExactU128,
    pub information_target: ExactU128,
    pub information_observed: ExactU128,
    pub witness_principal: &'a PrincipalId,
    pub pending_needs: &'a [EvidenceNeed],
    pub run_id: &'a str,
    pub step_log_head: &'a WireDigest,
    pub bundle_content_digest: &'a WireDigest,
}

/// Cryptographically signed coverage witness bound by `VerifyBundle.coverage_witness`
/// (§40.5, ADR-VERIFY-01, INV-VERIFY-2).
///
/// Must be signed by an independent witness principal registered in
/// `TrustRoot.trusted_witness_keys` with `witness_principal != bundle.producer`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageWitness {
    pub schema: String,
    pub expected_roster_digest: WireDigest,
    pub window_start: PosixNanos,
    pub window_end: PosixNanos,
    pub observed_at: PosixNanos,
    pub terminal_position: ExactU128,
    pub information_target: ExactU128,
    pub information_observed: ExactU128,
    pub witness_principal: PrincipalId,
    /// Optional explicit shortfall evidence items when `information_observed < information_target`.
    #[serde(default)]
    pub pending_needs: Vec<EvidenceNeed>,
    /// §40.3 `run_id` of the observed run (B2 run binding; must equal every `steps[i].run_id`).
    pub run_id: String,
    /// BLAKE3-256 of the canonical JCS bytes of the observed run's final step record
    /// (B2 run binding; must equal `compute_step_log_head(bundle.steps)`).
    pub step_log_head: WireDigest,
    /// `VerifyBundle::compute_content_digest()` of the attested bundle (B2 content binding).
    pub bundle_content_digest: WireDigest,
    /// Detached Ed25519 signature over `signing_preimage()` from a trust-root-registered witness key.
    pub signature: BundleSignature,
}

impl CoverageWitness {
    /// Borrow the exact canonical payload covered by `signature`.
    pub fn payload(&self) -> CoverageWitnessPayload<'_> {
        CoverageWitnessPayload {
            schema: &self.schema,
            expected_roster_digest: &self.expected_roster_digest,
            window_start: self.window_start,
            window_end: self.window_end,
            observed_at: self.observed_at,
            terminal_position: self.terminal_position,
            information_target: self.information_target,
            information_observed: self.information_observed,
            witness_principal: &self.witness_principal,
            pending_needs: &self.pending_needs,
            run_id: &self.run_id,
            step_log_head: &self.step_log_head,
            bundle_content_digest: &self.bundle_content_digest,
        }
    }

    /// Build the protocol-domain-tagged Ed25519 signing preimage over `self.payload()`.
    pub fn signing_preimage(&self) -> Result<Vec<u8>, WireError> {
        let signed = SignedJsonPayload::new(
            COVERAGE_WITNESS_SCHEMA_V2,
            COVERAGE_WITNESS_SIGN_PURPOSE,
            self.payload(),
        )?;
        signed.signing_preimage(COVERAGE_WITNESS_SIGN_DOMAIN_TAG, VERIFY_BUDGET)
    }

    /// Verify `self.signature` against `verifying_key` using audited `VerifyingKey::verify_strict`.
    pub fn verify_signature(&self, verifying_key: &VerifyingKey) -> Result<(), String> {
        if self.signature.algorithm != "ed25519" {
            return Err(format!(
                "unsupported coverage witness signature algorithm `{}`; expected `ed25519`",
                self.signature.algorithm
            ));
        }
        let sig_bytes = decode_fixed_hex::<64>(&self.signature.signature_hex)?;
        let signature = Signature::from_bytes(&sig_bytes);
        let preimage = self.signing_preimage().map_err(|e| e.to_string())?;
        verifying_key
            .verify_strict(&preimage, &signature)
            .map_err(|e| format!("coverage witness Ed25519 verify_strict failed: {e}"))
    }

    /// Compute canonical RFC 8785 JCS UTF-8 bytes and BLAKE3-256 digest of this signed witness.
    pub fn digest(&self) -> Result<WireDigest, String> {
        let jcs = to_jcs_bytes(self, VERIFY_BUDGET).map_err(|e| e.to_string())?;
        let hex = blake3::hash(&jcs).to_hex().to_string();
        WireDigest::parse_hex(&hex).map_err(|e| e.to_string())
    }

    /// Encode this witness to canonical JCS bytes under `budget`.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, String> {
        to_jcs_bytes(self, budget).map_err(|e| e.to_string())
    }
}

/// Disposition of checking a `CoverageWitness` against the bundle and trust root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WitnessCheckOutcome {
    /// Witness signature, digest, chronology, roster binding, terminal position, and target all pass.
    Satisfied,
    /// Witness is authentic and valid, but observed information has not yet reached target (exit 4 `Pending`).
    PendingShortfall(Vec<EvidenceNeed>),
}

/// Verify witness principal independence (`witness != producer`), Ed25519 `verify_strict`
/// against a trust-root-registered witness key, digest binding, chronology
/// (`window_start < window_end` and `window_start <= observed_at <= window_end`),
/// expected roster digest, terminal position, and information shortfall.
pub fn check_coverage_witness(
    witness: &CoverageWitness,
    producer: &PrincipalId,
    witness_verifying_key: Option<&VerifyingKey>,
    expected_witness_digest: &WireDigest,
    expected_roster_digest: &WireDigest,
    expected_terminal_position: u128,
) -> Result<WitnessCheckOutcome, VerifyFailure> {
    if witness.schema != COVERAGE_WITNESS_SCHEMA_V2 {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "unsupported coverage witness schema `{}`; expected `{COVERAGE_WITNESS_SCHEMA_V2}`",
                witness.schema
            ),
        });
    }
    if &witness.witness_principal == producer {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness principal `{}` cannot equal bundle producer `{producer}`",
                witness.witness_principal
            ),
        });
    }
    let Some(verifying_key) = witness_verifying_key else {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness principal `{}` with key_id `{}` is not registered in trust_root.trusted_witness_keys",
                witness.witness_principal, witness.signature.key_id
            ),
        });
    };
    if let Err(detail) = witness.verify_signature(verifying_key) {
        return Err(VerifyFailure::WitnessInvalid { detail });
    }
    let computed = witness
        .digest()
        .map_err(|detail| VerifyFailure::WitnessInvalid { detail })?;
    if &computed != expected_witness_digest {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness digest mismatch: bundle binds {}, computed {}",
                expected_witness_digest, computed
            ),
        });
    }
    if witness.window_start.as_nanos() >= witness.window_end.as_nanos() {
        return Err(VerifyFailure::WitnessChronologyViolation {
            detail: format!(
                "witness window_start ({}) must strictly precede window_end ({})",
                witness.window_start, witness.window_end
            ),
        });
    }
    if witness.observed_at.as_nanos() < witness.window_start.as_nanos()
        || witness.observed_at.as_nanos() > witness.window_end.as_nanos()
    {
        return Err(VerifyFailure::WitnessChronologyViolation {
            detail: format!(
                "witness observed_at ({}) outside [window_start={}, window_end={}]",
                witness.observed_at, witness.window_start, witness.window_end
            ),
        });
    }
    if &witness.expected_roster_digest != expected_roster_digest {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness roster digest {} differs from trust root roster digest {}",
                witness.expected_roster_digest, expected_roster_digest
            ),
        });
    }
    if witness.terminal_position.value() != expected_terminal_position {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness terminal_position {} differs from trust root terminal_position {}",
                witness.terminal_position, expected_terminal_position
            ),
        });
    }

    // INV-VERIFY-2: an independently witnessed information shortfall yields Pending (exit 4), never Pass.
    if witness.information_observed.value() < witness.information_target.value() {
        let mut missing = witness.pending_needs.clone();
        if missing.is_empty() {
            missing.push(EvidenceNeed {
                item: "information_target".to_string(),
                detail: format!(
                    "witnessed information shortfall: observed {} < target {}",
                    witness.information_observed, witness.information_target
                ),
            });
        }
        return Ok(WitnessCheckOutcome::PendingShortfall(missing));
    }

    Ok(WitnessCheckOutcome::Satisfied)
}

/// Verify that an authenticated witness attests exactly the run carried by `steps` (B2):
/// `witness.run_id == steps[0].run_id` and `witness.step_log_head` equals the hash-chain head
/// of `steps`. Call only after `verify_step_log_and_roster` has accepted `steps`.
pub fn check_witness_run_binding(
    witness: &CoverageWitness,
    steps: &[VerifierStepRecord],
) -> Result<(), VerifyFailure> {
    let Some(first) = steps.first() else {
        return Err(VerifyFailure::WitnessInvalid {
            detail: "coverage witness cannot be bound to an empty step log".to_string(),
        });
    };
    if witness.run_id != first.run_id {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness is not bound to this run: witness run_id `{}` != step-log run_id `{}`",
                witness.run_id, first.run_id
            ),
        });
    }
    let head =
        compute_step_log_head(steps, VERIFY_BUDGET).map_err(|e| VerifyFailure::WitnessInvalid {
            detail: format!("failed computing step-log head for witness binding: {e}"),
        })?;
    if witness.step_log_head != head {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness is not bound to this run: witness step_log_head {} != step-log head {}",
                witness.step_log_head, head
            ),
        });
    }
    Ok(())
}

/// Verify that an authenticated witness attests exactly this bundle's content (B2):
/// `witness.bundle_content_digest` must equal `bundle.compute_content_digest()`, which covers
/// pins, inputs, steps, outputs, producer, independence, runner, clean-build manifest, declared
/// support and argv. A witness signed for bundle A therefore cannot be transplanted into a
/// bundle B with different content, even together with A's step log.
pub fn check_witness_content_binding(
    witness: &CoverageWitness,
    bundle: &VerifyBundle,
) -> Result<(), VerifyFailure> {
    let computed = bundle
        .compute_content_digest()
        .map_err(|e| VerifyFailure::WitnessInvalid {
            detail: format!("failed computing bundle content digest for witness binding: {e}"),
        })?;
    if witness.bundle_content_digest != computed {
        return Err(VerifyFailure::WitnessInvalid {
            detail: format!(
                "coverage witness is not bound to this bundle's content: witness bundle_content_digest {} != computed {}",
                witness.bundle_content_digest, computed
            ),
        });
    }
    Ok(())
}
