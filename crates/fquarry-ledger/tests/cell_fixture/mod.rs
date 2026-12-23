//! One synthetic cell, its shipment requests and a checked stock reducer, shared by `cell_commits.rs` and
//! `gate_ledger_01.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_ledger::CasError;
use fquarry_ledger::cell::{Cell, CellError};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{JournalContext, JournalError, JournalLimits, VerifiedJournal};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::ExactU128;
use serde::Deserialize;

pub fn context() -> JournalContext {
    JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:fixture").unwrap(),
        SimWorldId::new("world:fixture").unwrap(),
        EvidenceCutId::new("cut:fixture").unwrap(),
    )
    .unwrap()
}

pub fn open(root: &Path) -> Cell {
    Cell::open(root, context(), JournalLimits::default()).unwrap()
}

pub fn request(
    occurrence: &str,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
    quantity: u64,
) -> EffectRequest {
    let body = serde_json::to_vec(&serde_json::json!({
        "event": transition,
        "quantity": quantity.to_string(),
        "unit": "dry-short-ton",
        "synthetic": true
    }))
    .unwrap();
    EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new(occurrence).unwrap(),
            effect: DomainEffectKey::new(effect).unwrap(),
            transition: EffectTransitionKey::new(transition).unwrap(),
            phase,
            predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
        },
        &body,
        DecodeBudget::standard(),
    )
    .unwrap()
}

pub fn reserve(occurrence: &str, quantity: u64) -> EffectRequest {
    request(
        occurrence,
        "shipment:1",
        "lease:1",
        EffectPhase::Reserved,
        None,
        quantity,
    )
}

pub fn fulfil(occurrence: &str, quantity: u64) -> EffectRequest {
    request(
        occurrence,
        "shipment:1",
        "ticket:1@1",
        EffectPhase::Fulfilled,
        Some("lease:1"),
        quantity,
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Quantity {
    event: String,
    quantity: ExactU128,
    unit: String,
    synthetic: bool,
}

/// A checked single-product synthetic domain adapter. The independent expected
/// answers of its users are 100 - 60 = 40, and 100 - 20 = 80 dry short tons.
pub struct Inventory {
    stock: u64,
    reservations: BTreeMap<DomainEffectKey, u64>,
}

impl Inventory {
    pub fn from_journal(journal: &VerifiedJournal) -> Result<Self, JournalError> {
        let mut inventory = Self {
            stock: 100,
            reservations: BTreeMap::new(),
        };
        for entry in journal
            .entries()
            .iter()
            .filter(|entry| entry.applies_effect())
        {
            if !inventory.apply(entry.request())? {
                return Err(CasError::Integrity("recorded synthetic effect is infeasible").into());
            }
        }
        Ok(inventory)
    }

    pub fn summary(&self) -> Result<(u64, u64, u64), JournalError> {
        let reserved = self
            .reservations
            .values()
            .try_fold(0_u64, |sum, quantity| sum.checked_add(*quantity))
            .ok_or(CasError::Integrity("synthetic reserved quantity overflow"))?;
        let free = self
            .stock
            .checked_sub(reserved)
            .ok_or(CasError::Integrity("synthetic reservations exceed stock"))?;
        Ok((self.stock, reserved, free))
    }

    fn apply(&mut self, request: &EffectRequest) -> Result<bool, JournalError> {
        let payload: Quantity = serde_json::from_slice(request.body())
            .map_err(|_| CasError::Integrity("invalid synthetic quantity body"))?;
        if payload.unit != "dry-short-ton"
            || !payload.synthetic
            || payload.event != request.identity().transition.as_str()
        {
            return Err(CasError::Integrity("synthetic quantity basis or event changed").into());
        }
        let quantity = u64::try_from(payload.quantity.value())
            .map_err(|_| CasError::Integrity("synthetic quantity exceeds u64"))?;
        if quantity == 0 {
            return Ok(false);
        }
        let effect = &request.identity().effect;
        match request.identity().phase {
            EffectPhase::Reserved => {
                if self.reservations.contains_key(effect) || quantity > self.summary()?.2 {
                    return Ok(false);
                }
                self.reservations.insert(effect.clone(), quantity);
            }
            EffectPhase::Fulfilled => {
                let Some(reserved) = self.reservations.get(effect).copied() else {
                    return Ok(false);
                };
                let Some(residual) = reserved.checked_sub(quantity) else {
                    return Ok(false);
                };
                let Some(stock) = self.stock.checked_sub(quantity) else {
                    return Ok(false);
                };
                self.stock = stock;
                if residual == 0 {
                    self.reservations.remove(effect);
                } else {
                    self.reservations.insert(effect.clone(), residual);
                }
            }
            _ => return Err(CasError::Integrity("unsupported synthetic phase").into()),
        }
        Ok(true)
    }
}

pub fn admit(
    journal: &VerifiedJournal,
    request: &EffectRequest,
) -> Result<FrameDisposition, JournalError> {
    let mut inventory = Inventory::from_journal(journal)?;
    Ok(if inventory.apply(request)? {
        FrameDisposition::Committed
    } else {
        FrameDisposition::Refused
    })
}

pub fn summary(cell: &Cell) -> (u64, u64, u64) {
    Inventory::from_journal(&cell.read().unwrap())
        .unwrap()
        .summary()
        .unwrap()
}

pub fn assert_error(error: CellError, code: &str, exit: u8) {
    assert_eq!((error.code(), error.exit_code()), (code, exit), "{error}");
}
