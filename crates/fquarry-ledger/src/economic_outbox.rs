//! Classified synthetic economics carried by the same journal frame as a resource effect.
//!
//! The source transition, original occurrence and company/cut are ledger-derived. Drafts
//! supply modeled recognition policy and exact legs, never externally booked money.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::contract::economic::{
    ControlTransferPoint, CustodyTransferEventRef, EconomicEvent, EconomicEventLeg,
    EconomicEventRef, PolicyRef, PostingMode, SourceEventRef, TransferTitleCutoff,
};
use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, EntityId};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::CasError;
use crate::cell::CellError;
use crate::effect::EffectRequest;
use crate::reservation::{ReservationCommand, ReservationConfig, ReservationOperation};

pub const MAX_ECONOMIC_DRAFTS: usize = 32;
pub const MAX_ECONOMIC_LEGS: usize = 128;
pub const MAX_OUTBOX_EVENTS: usize = 4096;
const MAX_OUTBOX_LEGS: usize = 32_768;
const MAX_OUTBOX_BYTES: usize = 16 * 1024 * 1024;

/// Explicit preclassified recognition on one physical source transition. The runtime
/// must bind its policy to owner-provisioned synthetic premises before admission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomicDraft {
    pub purpose: String,
    pub policy: PolicyRef,
    pub legs: Vec<EconomicEventLeg>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custody: Option<CustodyTransferEventRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_transfer_point: Option<ControlTransferPoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_title_cutoff: Option<TransferTitleCutoff>,
}

fn invalid(reason: &'static str) -> CellError {
    CasError::Integrity(reason).into()
}

fn exhausted(reason: &'static str) -> CellError {
    CasError::BudgetExceeded(reason).into()
}

pub(crate) fn normalize_drafts(
    drafts: &[EconomicDraft],
    budget: DecodeBudget,
) -> Result<Vec<EconomicDraft>, CellError> {
    if drafts.len() > MAX_ECONOMIC_DRAFTS {
        return Err(exhausted("economic draft count exceeds transition budget"));
    }
    let mut purposes = BTreeSet::new();
    for draft in drafts {
        if draft.purpose.is_empty()
            || draft.purpose.len() > 256
            || draft
                .purpose
                .chars()
                .any(|c| c.is_control() || c.is_whitespace())
            || !purposes.insert(draft.purpose.as_str())
        {
            return Err(invalid(
                "economic recognition purposes must be bounded and unique",
            ));
        }
        if draft.legs.is_empty() || draft.legs.len() > MAX_ECONOMIC_LEGS {
            return Err(exhausted("economic leg count exceeds event budget"));
        }
    }
    // Check the complete caller-owned representation before copying its strings.
    to_jcs_bytes(&drafts, budget)?;
    let mut normalized = drafts.to_vec();
    normalized.sort_by(|a, b| a.purpose.cmp(&b.purpose));
    for draft in &mut normalized {
        draft.legs.sort_by(|a, b| a.leg_id.cmp(&b.leg_id));
    }
    Ok(normalized)
}

fn event_for(
    config: &ReservationConfig,
    resource: &EffectRequest,
    command: &ReservationCommand,
    draft: &EconomicDraft,
    supersedes: Option<EconomicEventRef>,
    budget: DecodeBudget,
) -> Result<EconomicEvent, CellError> {
    // §25.3: source transition × legal entity × recognition purpose. The Sim
    // world is a namespace; period, route, occurrence and policy are not new effects.
    let binding = to_jcs_bytes(
        &(
            config.context().world(),
            config.context().cell(),
            &resource.identity().transition,
            &draft.purpose,
        ),
        budget,
    )?;
    let mut hash = blake3::Hasher::new();
    hash.update(b"fquarry.book-recognition.v1\0");
    hash.update(&binding);
    let digest = hash.finalize().to_hex();
    let event = EconomicEvent {
        event_id: EconomicEventRef::new(&format!("economic:{digest}"))
            .map_err(|_| invalid("derived economic event identity is invalid"))?,
        effect_key: DomainEffectKey::new(&format!("book:{digest}"))
            .map_err(|_| invalid("derived book effect identity is invalid"))?,
        transition_key: resource.identity().transition.clone(),
        occurrence: resource.identity().occurrence.clone(),
        entity: EntityId::new(config.context().cell())
            .map_err(|_| invalid("economic entity is invalid"))?,
        source: SourceEventRef::new(resource.identity().transition.as_str())
            .map_err(|_| invalid("economic source transition is invalid"))?,
        custody: draft.custody.clone(),
        effective: command.at(),
        recorded_cut: config.context().cut().clone(),
        policy: draft.policy.clone(),
        supersedes,
        posting_mode: if matches!(command.operation(), ReservationOperation::Correct { .. }) {
            PostingMode::Adjustment
        } else {
            PostingMode::Standard
        },
        control_transfer_point: draft.control_transfer_point,
        transfer_title_cutoff: draft.transfer_title_cutoff,
        legs: draft.legs.clone(),
    };
    event
        .validate()
        .map_err(|_| invalid("invalid classified economic event"))?;
    Ok(event)
}

pub(crate) fn validate_drafts(
    config: &ReservationConfig,
    resource: &EffectRequest,
    command: &ReservationCommand,
    drafts: &[EconomicDraft],
    budget: DecodeBudget,
) -> Result<(), CellError> {
    if !drafts.is_empty()
        && !matches!(
            command.operation(),
            ReservationOperation::Fulfil { .. } | ReservationOperation::Correct { .. }
        )
    {
        return Err(invalid(
            "economic drafts require a fulfilment or ticket correction",
        ));
    }
    if normalize_drafts(drafts, budget)? != drafts {
        return Err(invalid(
            "economic drafts are not in canonical recognition order",
        ));
    }
    for draft in drafts {
        event_for(config, resource, command, draft, None, budget)?;
    }
    Ok(())
}

/// Preserve old authority payloads for legacy resource-only records; an attached
/// recognition becomes part of the authorization payload as well as retry identity.
pub(crate) fn authority_payload(
    resource: &EffectRequest,
    drafts: &[EconomicDraft],
    budget: DecodeBudget,
) -> Result<WireDigest, CellError> {
    if drafts.is_empty() {
        return Ok(resource.fingerprint().clone());
    }
    let bytes = to_jcs_bytes(&(resource.fingerprint(), drafts), budget)?;
    let mut hash = blake3::Hasher::new();
    hash.update(b"fquarry.resource-economic-payload.v1\0");
    hash.update(&bytes);
    Ok(WireDigest::parse_hex(hash.finalize().to_hex().as_str())?)
}

/// Disposable projection of applied original frames, including superseded records.
#[derive(Clone, Debug, Default)]
pub(crate) struct EconomicOutbox {
    events: Vec<EconomicEvent>,
    ids: BTreeSet<EconomicEventRef>,
    current: BTreeMap<(DomainEffectKey, EffectTransitionKey), BTreeMap<String, usize>>,
    retained_legs: usize,
    retained_bytes: usize,
}

impl EconomicOutbox {
    pub(crate) fn events(&self) -> &[EconomicEvent] {
        &self.events
    }

    /// Called only after a new resource transition succeeds. A correction replaces
    /// every recognition on its current ticket revision; it cannot erase a purpose.
    pub(crate) fn apply_new(
        &mut self,
        config: &ReservationConfig,
        resource: &EffectRequest,
        command: &ReservationCommand,
        drafts: &[EconomicDraft],
        budget: DecodeBudget,
    ) -> Result<(), CellError> {
        validate_drafts(config, resource, command, drafts, budget)?;
        let (ticket, correction) = match command.operation() {
            ReservationOperation::Fulfil { .. } => (&resource.identity().transition, false),
            ReservationOperation::Correct { ticket, .. } => (ticket, true),
            ReservationOperation::Reserve { .. } | ReservationOperation::Release { .. } => {
                return Ok(());
            }
        };
        let key = (resource.identity().effect.clone(), ticket.clone());
        let previous = self.current.get(&key);
        if correction {
            let old_purposes: Vec<_> = previous.into_iter().flat_map(|map| map.keys()).collect();
            let new_purposes: Vec<_> = drafts.iter().map(|draft| &draft.purpose).collect();
            if old_purposes != new_purposes {
                return Err(invalid(
                    "ticket correction must preserve its complete economic purpose roster",
                ));
            }
        } else if previous.is_some() {
            return Err(invalid("economic ticket was already recognized"));
        }
        if drafts.is_empty() {
            return Ok(());
        }
        let count = self
            .events
            .len()
            .checked_add(drafts.len())
            .ok_or_else(|| exhausted("economic outbox event count overflow"))?;
        if count > MAX_OUTBOX_EVENTS {
            return Err(exhausted("economic outbox event budget exhausted"));
        }
        let mut additions = Vec::with_capacity(drafts.len());
        let mut current = BTreeMap::new();
        let mut retained_legs = self.retained_legs;
        let mut retained_bytes = self.retained_bytes;
        for draft in drafts {
            let supersedes = if correction {
                let index = previous
                    .and_then(|map| map.get(&draft.purpose))
                    .ok_or_else(|| invalid("economic predecessor is missing"))?;
                let prior = &self.events[*index];
                if prior.policy != draft.policy {
                    return Err(invalid(
                        "ticket correction cannot change recognition policy",
                    ));
                }
                if Some(&prior.transition_key) != resource.identity().predecessor.as_ref() {
                    return Err(invalid(
                        "economic correction does not name the current ticket revision",
                    ));
                }
                Some(prior.event_id.clone())
            } else {
                None
            };
            let event = event_for(config, resource, command, draft, supersedes, budget)?;
            if self.ids.contains(&event.event_id) {
                return Err(invalid(
                    "economic source transition and purpose were already recognized",
                ));
            }
            retained_legs = retained_legs
                .checked_add(event.legs.len())
                .ok_or_else(|| exhausted("economic outbox leg count overflow"))?;
            retained_bytes = retained_bytes
                .checked_add(to_jcs_bytes(&event, budget)?.len())
                .ok_or_else(|| exhausted("economic outbox byte count overflow"))?;
            if retained_legs > MAX_OUTBOX_LEGS || retained_bytes > MAX_OUTBOX_BYTES {
                return Err(exhausted("economic outbox retention budget exhausted"));
            }
            current.insert(draft.purpose.clone(), self.events.len() + additions.len());
            additions.push(event);
        }
        // Every check finishes before this disposable state is changed.
        self.ids
            .extend(additions.iter().map(|event| event.event_id.clone()));
        self.events.extend(additions);
        self.current.insert(key, current);
        self.retained_legs = retained_legs;
        self.retained_bytes = retained_bytes;
        Ok(())
    }
}
