//! Occurrence and business-transition identity for the journal (BD-008, §33.5).
//!
//! This is a bounded, rebuildable projection, not durable storage or admission.
//! Apply records only from a verified committed journal prefix. In particular,
//! a fresh occurrence retry needs a durable alias record before `record_alias`:
//! returning an old receipt alone would leave that occurrence free for reuse.

use std::collections::BTreeMap;
use std::fmt;

use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, OccurrenceId};
use fquarry_core::refusal::RefusalCode;
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs, to_jcs_bytes};
use fquarry_wire::{WireDigest, WireError, WireErrorKind};
use serde::{Deserialize, Serialize};

use crate::{FQUARRY_REF_231, FQUARRY_REF_232, FQUARRY_REF_236};

pub const FQUARRY_REF_306: &str = RefusalCode::Ref306.as_str();
const FINGERPRINT_DOMAIN: &[u8] = b"fquarry.effect-fingerprint.v1\0";
const DEFAULT_INDEX_ENTRIES: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffectPhase {
    Reserved,
    Fulfilled,
    Settled,
    Released,
    Corrected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameDisposition {
    Committed,
    Refused,
    Compensated,
}

impl FrameDisposition {
    pub const fn has_effect(self) -> bool {
        matches!(self, Self::Committed | Self::Compensated)
    }
}

/// These keys are supplied by the domain adapter after resolving business identity.
/// Their possession is neither an authority grant nor proof of resource feasibility.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectIdentity {
    pub occurrence: OccurrenceId,
    pub effect: DomainEffectKey,
    pub transition: EffectTransitionKey,
    pub phase: EffectPhase,
    pub predecessor: Option<EffectTransitionKey>,
}

/// A request with bounded canonical semantic bytes and a versioned fingerprint.
///
/// The adapter must include units, scope and the authoritative event/revision in
/// the semantic body. JSON canonicalization removes transport spelling only; it
/// does not resolve aliases, convert units, or infer equivalent business events.
/// Occurrence, current writer epoch and expected journal head are not fingerprint
/// inputs. A journal must persist the identity and body and recompute on replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectRequest {
    identity: EffectIdentity,
    body: Vec<u8>,
    fingerprint: WireDigest,
}

#[derive(Serialize)]
struct FingerprintBinding<'a> {
    effect: &'a DomainEffectKey,
    transition: &'a EffectTransitionKey,
    phase: EffectPhase,
    predecessor: Option<&'a EffectTransitionKey>,
}

impl EffectRequest {
    pub fn new(
        identity: EffectIdentity,
        semantic_json: &[u8],
        budget: DecodeBudget,
    ) -> Result<Self, EffectError> {
        // Bound caller-owned identifiers before serializing a second copy.
        let id_bytes = [
            identity.occurrence.as_str(),
            identity.effect.as_str(),
            identity.transition.as_str(),
            identity
                .predecessor
                .as_ref()
                .map_or("", EffectTransitionKey::as_str),
        ]
        .into_iter()
        .try_fold(0_usize, |total, id| total.checked_add(id.len()))
        .ok_or(EffectError::BudgetExceeded("identity byte count overflow"))?;
        if id_bytes > budget.max_encoded_bytes || id_bytes > budget.max_decoded_bytes {
            return Err(EffectError::BudgetExceeded(
                "effect identity exceeds budget",
            ));
        }
        let body = canonicalize_jcs(semantic_json, budget)?;
        let binding = to_jcs_bytes(
            &FingerprintBinding {
                effect: &identity.effect,
                transition: &identity.transition,
                phase: identity.phase,
                predecessor: identity.predecessor.as_ref(),
            },
            budget,
        )?;
        let binding_len = u64::try_from(binding.len())
            .map_err(|_| EffectError::BudgetExceeded("fingerprint binding is too large"))?;
        let mut hash = blake3::Hasher::new();
        hash.update(FINGERPRINT_DOMAIN);
        hash.update(&binding_len.to_be_bytes());
        hash.update(&binding);
        hash.update(&body);
        let fingerprint = WireDigest::parse_hex(hash.finalize().to_hex().as_str())?;
        Ok(Self {
            identity,
            body,
            fingerprint,
        })
    }

    pub fn identity(&self) -> &EffectIdentity {
        &self.identity
    }

    pub fn body(&self) -> &[u8] {
        &self.body
    }

    pub fn fingerprint(&self) -> &WireDigest {
        &self.fingerprint
    }
}

/// The original journal disposition, also returned by all accepted retry aliases.
/// Its frame and sequence must be checked by the journal reader, not this index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoredDisposition {
    pub frame: WireDigest,
    #[serde(with = "sequence_codec")]
    pub sequence: u64,
    pub disposition: FrameDisposition,
}

mod sequence_codec {
    use fquarry_wire::exact::ExactU128;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(value: &u64, serializer: S) -> Result<S::Ok, S::Error> {
        ExactU128(u128::from(*value)).serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
        let value = ExactU128::deserialize(deserializer)?.value();
        u64::try_from(value).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectPreflight {
    New,
    ExactRetry(StoredDisposition),
    /// The new occurrence still needs a durable alias record. No new effect applies.
    TransitionRetry(StoredDisposition),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IndexedEffect {
    effect: DomainEffectKey,
    fingerprint: WireDigest,
    receipt: StoredDisposition,
}

/// The index as a checkpoint stores it (BD-059). Limits belong to a reader and are not stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoredIndex {
    occurrences: BTreeMap<OccurrenceId, IndexedEffect>,
    transitions: BTreeMap<EffectTransitionKey, IndexedEffect>,
}

/// A disposable projection of verified journal records with caller-selected limits.
///
/// Occurrences retain every disposition, including refusals. Only successful
/// transitions reserve transition keys, so a refused attempt cannot prevent a
/// later admitted attempt on a new occurrence. No method changes state on error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectIndex {
    occurrences: BTreeMap<OccurrenceId, IndexedEffect>,
    transitions: BTreeMap<EffectTransitionKey, IndexedEffect>,
    max_occurrences: usize,
    max_transitions: usize,
}

impl Default for EffectIndex {
    fn default() -> Self {
        Self::new(DEFAULT_INDEX_ENTRIES, DEFAULT_INDEX_ENTRIES)
    }
}

impl EffectIndex {
    /// Zero is a valid read-only limit; no implicit eviction can forget a debit.
    pub fn new(max_occurrences: usize, max_transitions: usize) -> Self {
        Self {
            occurrences: BTreeMap::new(),
            transitions: BTreeMap::new(),
            max_occurrences,
            max_transitions,
        }
    }

    pub(crate) fn to_stored(&self) -> StoredIndex {
        StoredIndex {
            occurrences: self.occurrences.clone(),
            transitions: self.transitions.clone(),
        }
    }

    /// The caller has checked where the stored index comes from. Its size is checked here.
    pub(crate) fn from_stored(
        stored: StoredIndex,
        max_occurrences: usize,
        max_transitions: usize,
    ) -> Result<Self, EffectError> {
        if stored.occurrences.len() > max_occurrences || stored.transitions.len() > max_transitions
        {
            return Err(EffectError::BudgetExceeded(
                "stored effect index exceeds its limits",
            ));
        }
        Ok(Self {
            occurrences: stored.occurrences,
            transitions: stored.transitions,
            max_occurrences,
            max_transitions,
        })
    }

    pub fn occurrence_count(&self) -> usize {
        self.occurrences.len()
    }

    pub fn transition_count(&self) -> usize {
        self.transitions.len()
    }

    pub fn lookup(&self, occurrence: &OccurrenceId) -> Option<&StoredDisposition> {
        self.occurrences.get(occurrence).map(|entry| &entry.receipt)
    }

    /// Resolve identity before evaluating a new attempt's admission conditions.
    /// Historical exact retries keep their old disposition even if admission has
    /// changed. Current receipt access must still be checked by the caller.
    pub fn preflight(&self, request: &EffectRequest) -> Result<EffectPreflight, EffectError> {
        let identity = request.identity();
        if let Some(entry) = self.occurrences.get(&identity.occurrence) {
            if entry.fingerprint != *request.fingerprint() {
                return Err(EffectError::Conflict(
                    "occurrence has different semantic content",
                ));
            }
            return Ok(EffectPreflight::ExactRetry(entry.receipt.clone()));
        }
        if let Some(entry) = self.transitions.get(&identity.transition) {
            if entry.fingerprint != *request.fingerprint() {
                return Err(EffectError::Conflict(
                    "transition has different semantic content",
                ));
            }
            return Ok(EffectPreflight::TransitionRetry(entry.receipt.clone()));
        }
        Ok(EffectPreflight::New)
    }

    /// Index one new original disposition from the committed journal prefix.
    ///
    /// For prepublication validation, apply this to a clone and install that clone
    /// only after publication. Repeated originals are invalid replay records;
    /// use `preflight` to return an exact retry or `record_alias` for an alias.
    pub fn record(
        &mut self,
        request: &EffectRequest,
        receipt: &StoredDisposition,
    ) -> Result<(), EffectError> {
        if self.preflight(request)? != EffectPreflight::New {
            return Err(EffectError::Integrity(
                "duplicate original disposition in journal",
            ));
        }
        let identity = request.identity();
        if receipt.disposition.has_effect() {
            if (identity.phase == EffectPhase::Corrected)
                != (receipt.disposition == FrameDisposition::Compensated)
            {
                return Err(EffectError::Integrity("phase and disposition do not agree"));
            }
            self.check_predecessor(identity)?;
            if self.transitions.len() >= self.max_transitions {
                return Err(EffectError::BudgetExceeded(
                    "transition index budget exhausted",
                ));
            }
        }
        if self.occurrences.len() >= self.max_occurrences {
            return Err(EffectError::BudgetExceeded(
                "occurrence index budget exhausted",
            ));
        }
        let entry = IndexedEffect {
            effect: identity.effect.clone(),
            fingerprint: request.fingerprint().clone(),
            receipt: receipt.clone(),
        };
        // All fallible checks precede both insertions.
        if receipt.disposition.has_effect() {
            self.transitions
                .insert(identity.transition.clone(), entry.clone());
        }
        self.occurrences.insert(identity.occurrence.clone(), entry);
        Ok(())
    }

    /// Bind a fresh occurrence to the original successful disposition.
    ///
    /// The caller persists an alias frame identifying `original` before calling
    /// this method. Replaying that alias uses the same method and never reapplies
    /// a resource delta. Alias receipts always refer directly to an original.
    pub fn record_alias(
        &mut self,
        request: &EffectRequest,
        original: &StoredDisposition,
    ) -> Result<(), EffectError> {
        match self.preflight(request)? {
            EffectPreflight::TransitionRetry(expected) if expected == *original => {}
            _ => {
                return Err(EffectError::Integrity(
                    "alias does not bind a fresh occurrence to its original",
                ));
            }
        }
        if self.occurrences.len() >= self.max_occurrences {
            return Err(EffectError::BudgetExceeded(
                "occurrence index budget exhausted",
            ));
        }
        self.occurrences.insert(
            request.identity().occurrence.clone(),
            IndexedEffect {
                effect: request.identity().effect.clone(),
                fingerprint: request.fingerprint().clone(),
                receipt: original.clone(),
            },
        );
        Ok(())
    }

    pub(crate) fn check_predecessor(&self, identity: &EffectIdentity) -> Result<(), EffectError> {
        if identity.phase == EffectPhase::Corrected && identity.predecessor.is_none() {
            return Err(EffectError::Predecessor(
                "correction requires a predecessor",
            ));
        }
        if let Some(predecessor) = &identity.predecessor {
            if predecessor == &identity.transition {
                return Err(EffectError::Predecessor(
                    "transition is its own predecessor",
                ));
            }
            let prior = self
                .transitions
                .get(predecessor)
                .ok_or(EffectError::Predecessor(
                    "predecessor has no successful disposition",
                ))?;
            if prior.effect != identity.effect {
                return Err(EffectError::Predecessor(
                    "predecessor belongs to another effect",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectError {
    Conflict(&'static str),
    Predecessor(&'static str),
    Integrity(&'static str),
    BudgetExceeded(&'static str),
    Wire(WireError),
}

impl EffectError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Conflict(_) => FQUARRY_REF_306,
            Self::Predecessor(_) => FQUARRY_REF_231,
            Self::BudgetExceeded(_) => FQUARRY_REF_236,
            Self::Wire(error) if error.kind == WireErrorKind::DecodeBudgetExceeded => {
                FQUARRY_REF_236
            }
            Self::Integrity(_) | Self::Wire(_) => FQUARRY_REF_232,
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Conflict(_) | Self::Predecessor(_) => 6,
            _ => 8,
        }
    }
}

impl From<WireError> for EffectError {
    fn from(value: WireError) -> Self {
        Self::Wire(value)
    }
}

impl fmt::Display for EffectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): ", self.code(), self.exit_code())?;
        match self {
            Self::Conflict(reason)
            | Self::Predecessor(reason)
            | Self::Integrity(reason)
            | Self::BudgetExceeded(reason) => f.write_str(reason),
            Self::Wire(_) => f.write_str("invalid canonical effect payload"),
        }
    }
}

impl std::error::Error for EffectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Wire(error) => Some(error),
            _ => None,
        }
    }
}
