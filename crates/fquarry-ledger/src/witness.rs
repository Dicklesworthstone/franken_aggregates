//! Bounded, read-only journal export for an independently provisioned verifier.
//!
//! These are producer-side records, not proofs. A hash-chained prefix and a
//! reporter-supplied roster cannot establish completeness. The offline verifier
//! owns signature, external roster and replay-guarantee checks (BD-009).

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::ids::{EvidenceCutId, OccurrenceId, WorldRef};
use fquarry_core::kernelctl::DeterminismClass;
use fquarry_wire::canonical::{DecodeBudget, SignedJsonPayload, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};

use crate::CasError;
use crate::effect::StoredDisposition;
use crate::journal::{JournalContext, JournalTip, VerifiedJournal};

pub const REPLAY_BUNDLE_SCHEMA: &str = "fquarry.journal-replay.v1";
pub const WITNESS_ROSTER_SCHEMA: &str = "fquarry.journal-roster.v1";
pub const CHECKPOINT_SCHEMA: &str = "fquarry.witness-checkpoint.v1";
pub const CHECKPOINT_DOMAIN: &str = "fquarry.ledger.witness-checkpoint.sig.v1";
pub const CHECKPOINT_PURPOSE: &str = "journal_terminal_witness";
pub const REPLAY_BUDGET: DecodeBudget =
    DecodeBudget::new(4 * 1024 * 1024, 4 * 1024 * 1024, 32, 32768);
pub const MAX_REPLAY_FRAMES: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayContext {
    pub cell: String,
    pub world: WorldRef,
    pub cut: EvidenceCutId,
}

impl From<&JournalContext> for ReplayContext {
    fn from(context: &JournalContext) -> Self {
        Self {
            cell: context.cell().into(),
            world: context.world().clone(),
            cut: context.cut().clone(),
        }
    }
}

/// Build and interpretation metadata must come from the admitted caller. This
/// record cannot discover a build pin or authenticate its own provenance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayBinding {
    pub build: WireDigest,
    pub interpretation: WireDigest,
    pub class: DeterminismClass,
    pub target: String,
    pub synthetic: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalTerminal {
    pub head: WireDigest,
    pub sequence: ExactU128,
}

impl From<&JournalTip> for JournalTerminal {
    fn from(tip: &JournalTip) -> Self {
        Self {
            head: tip.digest().clone(),
            sequence: ExactU128(u128::from(tip.sequence())),
        }
    }
}

impl JournalTerminal {
    pub(crate) fn tip(&self) -> Result<JournalTip, CasError> {
        let sequence = u64::try_from(self.sequence.value())
            .map_err(|_| CasError::Integrity("journal terminal sequence exceeds u64"))?;
        Ok(JournalTip::new(self.head.clone(), sequence))
    }
}

/// Original canonical framed bytes and payload bytes; lowercase hex avoids any
/// platform-dependent byte/string conversion. Neither field is a CAS path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayRecord {
    pub frame_hex: String,
    pub payload_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalReplayBundle {
    pub schema: String,
    pub context: ReplayContext,
    pub binding: ReplayBinding,
    pub terminal: Option<JournalTerminal>,
    pub records: Vec<ReplayRecord>,
}

impl JournalReplayBundle {
    /// Export an already verified immutable prefix without opening or changing
    /// any store. Re-encoding must reproduce each original frame/body digest.
    /// Caller scope checks still govern release of these private journal bytes.
    pub fn from_verified(
        journal: &VerifiedJournal,
        binding: ReplayBinding,
    ) -> Result<Self, CasError> {
        if !binding.synthetic {
            return Err(CasError::InvalidConfiguration(
                "Sim journal export must remain synthetic",
            ));
        }
        if binding.target.is_empty()
            || binding.target.len() > 1024
            || binding
                .target
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(CasError::InvalidConfiguration("invalid replay target"));
        }
        if journal.entries().len() > MAX_REPLAY_FRAMES {
            return Err(CasError::BudgetExceeded(
                "journal export frame budget exhausted",
            ));
        }
        #[derive(Serialize)]
        struct Payload<'a> {
            schema: &'static str,
            semantics: &'a str,
            original: Option<&'a StoredDisposition>,
        }
        let mut records = Vec::with_capacity(journal.entries().len());
        let mut remaining = REPLAY_BUDGET.max_encoded_bytes / 2;
        for entry in journal.entries() {
            // Charge the original raw lengths before allocating their hex copies.
            if entry.frame().body_bytes.value() > remaining as u128 {
                return Err(CasError::BudgetExceeded(
                    "journal export byte budget exhausted",
                ));
            }
            let mut budget = REPLAY_BUDGET;
            budget.max_encoded_bytes = remaining;
            let frame = entry.frame().encode(budget)?;
            let semantics = std::str::from_utf8(entry.request().body())
                .map_err(|_| CasError::Integrity("journal semantics are not UTF-8"))?;
            let payload = to_jcs_bytes(
                &Payload {
                    schema: "fquarry.journal-effect.v1",
                    semantics,
                    original: entry.is_alias().then(|| entry.result()),
                },
                budget,
            )?;
            let raw_bytes = frame
                .len()
                .checked_add(payload.len())
                .ok_or(CasError::BudgetExceeded("journal export length overflow"))?;
            remaining = remaining
                .checked_sub(raw_bytes)
                .ok_or(CasError::BudgetExceeded(
                    "journal export byte budget exhausted",
                ))?;
            if digest(&frame) != entry.recorded_at().frame
                || digest(&payload) != entry.frame().body
                || payload.len() as u128 != entry.frame().body_bytes.value()
            {
                return Err(CasError::Integrity("journal export changed recorded bytes"));
            }
            records.push(ReplayRecord {
                frame_hex: hex(&frame),
                payload_hex: hex(&payload),
            });
        }
        let bundle = Self {
            schema: REPLAY_BUNDLE_SCHEMA.into(),
            context: ReplayContext::from(journal.context()),
            binding,
            terminal: journal.tip().map(JournalTerminal::from),
            records,
        };
        // Includes object metadata and hex expansion in the final fixed ceiling.
        bundle.to_canonical_bytes()?;
        Ok(bundle)
    }

    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, WireError> {
        to_jcs_bytes(self, REPLAY_BUDGET)
    }

    pub fn digest(&self) -> Result<WireDigest, WireError> {
        self.to_canonical_bytes().map(|bytes| digest(&bytes))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedOccurrence {
    pub occurrence: OccurrenceId,
    pub fingerprint: WireDigest,
}

/// Obtained outside the reporter's write scope before verification. It is never
/// synthesized from the submitted journal, which would hide pre-capture omission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessRoster {
    pub schema: String,
    pub context: ReplayContext,
    pub occurrences: Vec<ExpectedOccurrence>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckpointSignature {
    pub algorithm: String,
    pub key_id: String,
    pub signature_hex: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitnessCheckpoint {
    pub schema: String,
    pub producer: String,
    pub witness: String,
    pub journal_digest: WireDigest,
    pub roster_digest: WireDigest,
    pub terminal: Option<JournalTerminal>,
    /// A signed independent upper bound, never a host-clock timestamp.
    pub intake_upper: Option<PosixNanos>,
    pub signature: CheckpointSignature,
}

impl WitnessCheckpoint {
    /// The head that the holder of `key` has signed, or none for an empty journal. Whether a journal has
    /// that head is for its reader to check.
    pub(crate) fn verified_terminal(
        &self,
        key: &VerifyingKey,
    ) -> Result<Option<JournalTip>, CasError> {
        if self.schema != CHECKPOINT_SCHEMA {
            return Err(CasError::Integrity(
                "a witness checkpoint has another schema",
            ));
        }
        let own = &self.signature;
        check_signature(
            key,
            &self.signing_preimage()?,
            &own.algorithm,
            &own.signature_hex,
        )?;
        self.terminal.as_ref().map(JournalTerminal::tip).transpose()
    }

    /// Bytes an external witness signs. No private key or signing operation is
    /// present here. Schema, purpose and key identity are included in the preimage.
    pub fn signing_preimage(&self) -> Result<Vec<u8>, WireError> {
        #[derive(Serialize)]
        struct Body<'a> {
            producer: &'a str,
            witness: &'a str,
            key_id: &'a str,
            journal_digest: &'a WireDigest,
            roster_digest: &'a WireDigest,
            terminal: &'a Option<JournalTerminal>,
            intake_upper: Option<PosixNanos>,
        }
        SignedJsonPayload::new(
            &self.schema,
            CHECKPOINT_PURPOSE,
            Body {
                producer: &self.producer,
                witness: &self.witness,
                key_id: &self.signature.key_id,
                journal_digest: &self.journal_digest,
                roster_digest: &self.roster_digest,
                terminal: &self.terminal,
                intake_upper: self.intake_upper,
            },
        )?
        .signing_preimage(CHECKPOINT_DOMAIN, REPLAY_BUDGET)
    }
}

pub(crate) fn check_signature(
    key: &VerifyingKey,
    preimage: &[u8],
    algorithm: &str,
    signature_hex: &str,
) -> Result<(), CasError> {
    let signed = HexBytes::<64>::parse(signature_hex).is_ok_and(|raw| {
        let signature = Signature::from_bytes(&raw.0);
        algorithm == "ed25519" && key.verify_strict(preimage, &signature).is_ok()
    });
    if !signed {
        return Err(CasError::Integrity(
            "a signature does not belong to its key and bytes",
        ));
    }
    Ok(())
}

pub(crate) fn digest(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str())
        .expect("BLAKE3 emits a canonical digest")
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 15)] as char);
    }
    out
}
