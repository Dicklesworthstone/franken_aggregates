//! Model-conditional economics over the same committed synthetic resource prefix.
//!
//! The owner supplies the book coordinate and classified policy premise. Neither
//! resource quantities nor a matching digest establish an accounting policy,
//! publisher authenticity, a complete external population, or an FA booking.

use fquarry_core::contract::economic::{EconomicEvent, PolicyRef};
use fquarry_core::ids::{EntityId, EvidenceCutId};
use fquarry_core::money::MoneyBasis;
use fquarry_ledger::economic_outbox::EconomicDraft;
use fquarry_ledger::reservation::ReservationOperation;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::ExactU128;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::fa_bridge::fold::{BookCoordinate, fold_economic_events};
use crate::intake::{INPUT_BUDGET, RuntimeError};

/// Explicit, immutable owner premises for one synthetic book coordinate. The
/// supplied policy digest is bound by the scenario, not independently verified.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomicScope {
    pub coordinate: BookCoordinate,
    pub money_basis: MoneyBasis,
    pub policy: PolicyRef,
    pub policy_digest: WireDigest,
}

/// Explicit synthetic inputs for robot-docs. The $25 amount is a stipulated
/// example, never an inferred price, unit conversion, or accounting endorsement.
pub fn examples() -> Value {
    use fquarry_core::contract::economic::{
        AccountCode, EconomicEventLeg, EconomicLegAmount, EconomicLegKind, PostingSide,
    };
    use fquarry_core::money::{
        Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility,
        MixConvention, PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
    };
    use fquarry_wire::exact::PosixNanos;

    let basis = MoneyBasis::new(
        FaUnitRef::new("synthetic/USD", "v1").expect("static unit"),
        Currency::new("USD").expect("static currency"),
        2,
        PosixNanos(100),
        "synthetic-period",
        PriceBasis {
            freight: FreightResponsibility::FobPlant,
            freight_adjustment: FreightAdjustment::FreightSeparated,
            perimeter: PricePerimeter::Reported,
            mix: MixConvention::Observed,
            rebates: RebateBasis::Net,
            tax: TaxBasis::Exclusive,
        },
    )
    .expect("static synthetic money basis");
    let policy = PolicyRef::new("synthetic-policy").expect("static policy");
    let scope = EconomicScope {
        coordinate: BookCoordinate::new(
            EntityId::new("synthetic-company").expect("static company"),
            "synthetic-classified-inputs",
            "synthetic-period",
        )
        .expect("static coordinate"),
        money_basis: basis.clone(),
        policy: policy.clone(),
        policy_digest: WireDigest::parse_hex(&"11".repeat(32)).expect("static stipulated digest"),
    };
    let leg = |side, account: &str| EconomicEventLeg {
        leg_id: account.into(),
        kind: EconomicLegKind::Product,
        side,
        account: AccountCode::new(account).expect("static account"),
        amount: EconomicLegAmount::Exact(ExactMoney::new(
            basis.clone(),
            ExactRatio::from_integer(25),
        )),
        freight_role: None,
        carrier: None,
        freight_leg_class: None,
        lot: None,
    };
    let draft = EconomicDraft {
        purpose: "product-recognition".into(),
        policy,
        legs: vec![
            leg(PostingSide::Debit, "receivable"),
            leg(PostingSide::Credit, "revenue"),
        ],
        custody: None,
        control_transfer_point: None,
        transfer_title_cutoff: None,
    };
    json!({"economic_scope":scope,"economics":[draft]})
}

impl EconomicScope {
    pub(crate) fn validate(&self, company: &EntityId) -> Result<(), RuntimeError> {
        self.coordinate.validate()?;
        if self.money_basis.decimal_places() != 2 {
            return Err(RuntimeError::encoding(
                "the synthetic economic fold requires an explicit two-decimal money basis",
            ));
        }
        if &self.coordinate.entity != company {
            return Err(RuntimeError::encoding(
                "economic book coordinate must name the scenario company",
            ));
        }
        for value in [
            self.coordinate.book_basis.as_str(),
            self.coordinate.period_id.as_str(),
            self.policy.as_str(),
        ] {
            if value.len() > 256 || value.trim() != value || value.chars().any(char::is_control) {
                return Err(RuntimeError::encoding(
                    "invalid or over-budget economic scope",
                ));
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_drafts(
    scope: Option<&EconomicScope>,
    operation: &ReservationOperation,
    drafts: &[EconomicDraft],
) -> Result<(), RuntimeError> {
    let Some(scope) = scope else {
        return if drafts.is_empty() {
            Ok(())
        } else {
            Err(RuntimeError::usage(
                "economic drafts require an owner-provisioned economic_scope",
            ))
        };
    };
    match operation {
        ReservationOperation::Fulfil { .. } | ReservationOperation::Correct { .. } => {
            if drafts.is_empty() {
                return Err(RuntimeError::usage(
                    "this scenario requires classified economics for every fulfilment and correction",
                ));
            }
        }
        ReservationOperation::Reserve { .. } | ReservationOperation::Release { .. } => {
            if !drafts.is_empty() {
                return Err(RuntimeError::usage(
                    "economic drafts are supported only on fulfilment and correction",
                ));
            }
        }
    }
    if drafts.iter().any(|draft| draft.policy != scope.policy) {
        return Err(RuntimeError::conflict(
            "economic drafts do not bind the provisioned classification policy",
        ));
    }
    for draft in drafts {
        for leg in &draft.legs {
            if leg.amount.post()?.money.basis() != &scope.money_basis {
                return Err(RuntimeError::conflict(
                    "economic legs do not bind the provisioned money basis",
                ));
            }
        }
    }
    Ok(())
}

/// A bounded projection; individual event/leg populations remain in the journal.
/// Run this on the prospective outbox under the writer fence before publication,
/// so exact arithmetic or fold-encoding exhaustion cannot strand a committed cut.
pub(crate) fn project(
    scope: Option<&EconomicScope>,
    cut: &EvidenceCutId,
    events: &[EconomicEvent],
) -> Result<Option<Value>, RuntimeError> {
    let Some(scope) = scope else {
        return if events.is_empty() {
            Ok(None)
        } else {
            Err(RuntimeError::integrity(
                "committed economic events have no provisioned book scope",
            ))
        };
    };
    if events.iter().any(|event| event.policy != scope.policy) {
        return Err(RuntimeError::integrity(
            "committed economic policy differs from the provisioned scope",
        ));
    }
    for event in events {
        for leg in &event.legs {
            if leg.amount.exact_money()?.basis() != &scope.money_basis {
                return Err(RuntimeError::integrity(
                    "committed economic money basis differs from the provisioned scope",
                ));
            }
        }
    }
    let folded = fold_economic_events(&scope.coordinate, cut, &scope.policy_digest, events)?;
    let gross = &folded.gross_fold;
    let projection = json!({
        "schema": "fquarry.economic-projection.v1",
        "scope": scope,
        "book_status": gross.book_status,
        "classification": "OwnerProvidedSyntheticPremise",
        "coverage": "CommittedJournalPrefixOnly",
        "independent_qualification": "Pending",
        "money_basis": scope.money_basis,
        "recorded_event_count": ExactU128(events.len() as u128),
        "active_event_count": gross.active_event_count,
        "superseded_event_count": ExactU128(gross.superseded_event_ids.len() as u128),
        "gross_debits_cents": gross.gross_debits_cents,
        "gross_credits_cents": gross.gross_credits_cents,
        "net_cents": gross.net_cents,
        "balanced": gross.balanced,
        "leg_families": gross.leg_families,
        "source_root": gross.source_root,
        "fold_digest": folded.fold_digest,
        "close_cell": folded.close_cell,
    });
    to_jcs_bytes(&projection, INPUT_BUDGET)?;
    Ok(Some(projection))
}
