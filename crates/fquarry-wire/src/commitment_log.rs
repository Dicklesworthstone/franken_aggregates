//! Daily commitment manifest, its public log and the evidence for one entry (BD-048.01).
//!
//! A time proof shows that a manifest existed, not that it was the only one: somebody could anchor two
//! opposite forecasts and later show the better one. The manifests are therefore numbered and chained,
//! and the log of all of them is public. "This was the only forecast" can be claimed from the first
//! public push that contains the entry, and not before.
//!
//! This module hashes and compares. It never signs, and it leaves signature checks to its callers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::canonical::{DecodeBudget, to_jcs_bytes};
use crate::hex::HexBytes;
use crate::time_anchor::{
    AnchorPolicy, AnchorVerdict, TimeAnchorProof, decode_canonical, verify_time_anchor,
};
use crate::{WireError, WireErrorKind};

pub const COMMITMENT_MANIFEST_SCHEMA: &str = "fquarry.commitment_manifest.v1";
pub const TIME_EVIDENCE_SCHEMA: &str = "fquarry.time_evidence.v1";
const ENTRY_DOMAIN_TAG: &str = "fquarry.commitment_entry.v1";
const MANIFEST_SIGNING_DOMAIN_TAG: &str = "fquarry.commitment_manifest.sig.v1";

pub const MAX_MANIFEST_ENTRIES: usize = 4_096;
const LOG_BUDGET: DecodeBudget = DecodeBudget::new(1 << 20, 1 << 20, 6, 64);
const EVIDENCE_BUDGET: DecodeBudget = DecodeBudget::new(1 << 21, 1 << 21, 6, 2_048);

/// What a commitment is. The name is hashed into the entry, so one kind never passes for another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommitmentKind {
    Forecast,
    PolicyFreeze,
    MirrorRun,
}

impl CommitmentKind {
    const fn name(self) -> &'static str {
        match self {
            Self::Forecast => "Forecast",
            Self::PolicyFreeze => "PolicyFreeze",
            Self::MirrorRun => "MirrorRun",
        }
    }
}

/// The public form of one commitment.
///
/// `salt` is 256 random bits that the author keeps until the commitment is opened. A forecast has few
/// likely values, so without the salt anybody could hash all of them and read it early.
pub fn commitment_entry(
    kind: CommitmentKind,
    salt: &HexBytes<32>,
    commitment: &HexBytes<32>,
) -> HexBytes<32> {
    let mut hasher = Sha256::new();
    for part in [
        ENTRY_DOMAIN_TAG.as_bytes(),
        kind.name().as_bytes(),
        &salt.0,
        &commitment.0,
    ] {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part);
    }
    HexBytes(hasher.finalize().into())
}

/// One day's entries. A day without entries still gets a manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitmentManifest {
    pub schema: String,
    /// 1 for the first manifest, then one more each time.
    pub sequence: u64,
    /// [`CommitmentManifest::subject`] of the manifest before this one.
    pub previous: Option<HexBytes<32>>,
    pub entry_count: u64,
    /// Ascending and unique, so the order says nothing about arrival.
    pub entries: Vec<HexBytes<32>>,
}

impl CommitmentManifest {
    /// Build the manifest that follows `previous`.
    pub fn after(
        previous: Option<&Self>,
        mut entries: Vec<HexBytes<32>>,
    ) -> Result<Self, WireError> {
        entries.sort_unstable();
        entries.dedup();
        let manifest = Self {
            schema: COMMITMENT_MANIFEST_SCHEMA.to_string(),
            sequence: previous.map_or(0, |manifest| manifest.sequence) + 1,
            previous: previous.map(Self::subject).transpose()?,
            entry_count: entries.len() as u64,
            entries,
        };
        manifest.check()?;
        Ok(manifest)
    }

    pub fn check(&self) -> Result<(), WireError> {
        let problem = if self.schema != COMMITMENT_MANIFEST_SCHEMA {
            "its schema is unknown"
        } else if self.sequence == 0 || (self.sequence == 1) != self.previous.is_none() {
            "only manifest 1 has no predecessor"
        } else if self.entries.len() > MAX_MANIFEST_ENTRIES {
            "it holds too many entries"
        } else if self.entry_count != self.entries.len() as u64 {
            "its entry count is wrong"
        } else if !self.entries.is_sorted_by(|a, b| a < b) {
            "its entries are not in ascending order without repeats"
        } else {
            return Ok(());
        };
        Err(WireError::new(
            WireErrorKind::ManifestInvalid,
            format!("commitment manifest {}: {problem}", self.sequence),
        ))
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, WireError> {
        to_jcs_bytes(self, LOG_BUDGET)
    }

    /// SHA-256 of the canonical bytes: what gets time-stamped and what the next manifest names.
    pub fn subject(&self) -> Result<HexBytes<32>, WireError> {
        Ok(HexBytes(Sha256::digest(self.to_bytes()?).into()))
    }

    /// `be_u64(tag.len()) || tag || jcs`, as for every other signed payload (§12.4).
    pub fn signing_preimage(&self) -> Result<Vec<u8>, WireError> {
        let tag = MANIFEST_SIGNING_DOMAIN_TAG.as_bytes();
        let mut out = (tag.len() as u64).to_be_bytes().to_vec();
        out.extend_from_slice(tag);
        out.extend_from_slice(&self.to_bytes()?);
        Ok(out)
    }
}

/// One fact in the public log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum LogRecord {
    Manifest {
        manifest: CommitmentManifest,
        /// Ed25519 over [`CommitmentManifest::signing_preimage`].
        signature: HexBytes<64>,
    },
    /// Written when the time proof of an earlier manifest is complete, so no old line ever changes.
    Proof {
        sequence: u64,
        proof_digest: HexBytes<32>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LogLine {
    /// SHA-256 of the line before this one, without its newline.
    previous_line: Option<HexBytes<32>>,
    record: LogRecord,
}

/// The checked content of `registries/commitment_log.jsonl`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommitmentLog {
    manifests: Vec<(CommitmentManifest, HexBytes<64>)>,
    proofs: BTreeMap<u64, HexBytes<32>>,
    head: Option<HexBytes<32>>,
}

impl CommitmentLog {
    /// Read and check a whole log. `verify` checks one signature over one signing preimage.
    ///
    /// Reordered, edited, repeated and missing lines are refused. Lines missing from the end leave a
    /// shorter log that is valid by itself: compare [`CommitmentLog::head`] with a copy to see them.
    pub fn read(
        raw: &str,
        verify: impl Fn(&[u8], &HexBytes<64>) -> bool,
    ) -> Result<Self, WireError> {
        let mut log = Self::default();
        if !raw.is_empty() && !raw.ends_with('\n') {
            return Err(log_error("the last line has no newline"));
        }
        for line in raw.lines() {
            let decoded: LogLine = decode_canonical(line.as_bytes(), LOG_BUDGET)?;
            if decoded.previous_line != log.head {
                return Err(log_error("a line does not name the line before it"));
            }
            if let LogRecord::Manifest {
                manifest,
                signature,
            } = &decoded.record
                && !verify(&manifest.signing_preimage()?, signature)
            {
                return Err(log_error("a manifest signature does not verify"));
            }
            log.admit(decoded.record)?;
            log.head = Some(HexBytes(Sha256::digest(line).into()));
        }
        Ok(log)
    }

    /// Admit `record` and return the line to append, with its newline.
    pub fn append(&mut self, record: LogRecord) -> Result<String, WireError> {
        let line = to_jcs_bytes(
            &LogLine {
                previous_line: self.head,
                record: record.clone(),
            },
            LOG_BUDGET,
        )?;
        let mut line = String::from_utf8(line)
            .map_err(|_| log_error("a canonical line is not valid UTF-8"))?;
        self.admit(record)?;
        self.head = Some(HexBytes(Sha256::digest(&line).into()));
        line.push('\n');
        Ok(line)
    }

    fn admit(&mut self, record: LogRecord) -> Result<(), WireError> {
        match record {
            LogRecord::Manifest {
                manifest,
                signature,
            } => {
                manifest.check()?;
                let last = self.manifests.last().map(|(manifest, _)| manifest);
                let expected = last.map_or(0, |last| last.sequence) + 1;
                if manifest.sequence != expected {
                    return Err(WireError::new(
                        WireErrorKind::LogSequence,
                        format!(
                            "commitment log expects manifest {expected}, found {}",
                            manifest.sequence
                        ),
                    ));
                }
                if manifest.previous != last.map(CommitmentManifest::subject).transpose()? {
                    return Err(log_error("a manifest does not name the manifest before it"));
                }
                self.manifests.push((manifest, signature));
            }
            LogRecord::Proof {
                sequence,
                proof_digest,
            } => {
                if self.manifest(sequence).is_none() {
                    return Err(log_error("a proof belongs to no earlier manifest"));
                }
                if self.proofs.insert(sequence, proof_digest).is_some() {
                    return Err(log_error("a manifest has two proofs"));
                }
            }
        }
        Ok(())
    }

    pub fn manifest(&self, sequence: u64) -> Option<&(CommitmentManifest, HexBytes<64>)> {
        let index = usize::try_from(sequence.checked_sub(1)?).ok()?;
        self.manifests.get(index)
    }

    pub fn manifests(&self) -> impl Iterator<Item = &CommitmentManifest> {
        self.manifests.iter().map(|(manifest, _)| manifest)
    }

    pub fn proof_digest(&self, sequence: u64) -> Option<&HexBytes<32>> {
        self.proofs.get(&sequence)
    }

    /// SHA-256 of the last line.
    pub fn head(&self) -> Option<HexBytes<32>> {
        self.head
    }
}

fn log_error(problem: &str) -> WireError {
    WireError::new(
        WireErrorKind::LogChainBroken,
        format!("commitment log: {problem}"),
    )
}

/// Everything needed to check, offline, when one commitment existed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeEvidence {
    pub schema: String,
    pub manifest: CommitmentManifest,
    pub manifest_signature: HexBytes<64>,
    pub salt: HexBytes<32>,
    pub proof: TimeAnchorProof,
}

impl TimeEvidence {
    pub fn to_bytes(&self) -> Result<Vec<u8>, WireError> {
        to_jcs_bytes(self, EVIDENCE_BUDGET)
    }

    pub fn decode(raw: &[u8]) -> Result<Self, WireError> {
        decode_canonical(raw, EVIDENCE_BUDGET)
    }

    /// Check that the manifest holds the commitment and that the proof covers the manifest.
    /// The caller still has to check `manifest_signature`.
    pub fn verify(
        &self,
        kind: CommitmentKind,
        commitment: &HexBytes<32>,
        policy: &AnchorPolicy,
    ) -> Result<AnchorVerdict, WireError> {
        if self.schema != TIME_EVIDENCE_SCHEMA {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!("time evidence schema must be `{TIME_EVIDENCE_SCHEMA}`"),
            ));
        }
        self.manifest.check()?;
        let entry = commitment_entry(kind, &self.salt, commitment);
        if self.manifest.entries.binary_search(&entry).is_err() {
            return Err(WireError::new(
                WireErrorKind::EntryNotInManifest,
                format!(
                    "manifest {} does not hold this commitment",
                    self.manifest.sequence
                ),
            ));
        }
        if self.proof.subject != self.manifest.subject()? {
            return Err(WireError::new(
                WireErrorKind::AnchorSubjectMismatch,
                format!(
                    "the time proof is not for manifest {}",
                    self.manifest.sequence
                ),
            ));
        }
        verify_time_anchor(&self.proof, policy)
    }
}
