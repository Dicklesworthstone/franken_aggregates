//! Exact sales-cohort arithmetic (C111, §9.4). The caller resolves ticket
//! identity, common price basis and comparable strata before invoking the kernel.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Qty, TonDenominator, UnitsError, require_comparable_prices, sum_priced_quantities};
use crate::contract::{ClaimError, CountedActivityId};
use crate::ids::SalesStratumId;
use crate::money::{ExactMoney, ExactRatio, MixConvention, UnitRate};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaleLine {
    pub activity: CountedActivityId,
    /// None keeps the line in raw totals without claiming a comparable price.
    pub comparable_stratum: Option<SalesStratumId>,
    pub quantity: Qty,
    pub price: UnitRate,
    pub variable_cost: UnitRate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SalesTotals {
    pub quantity: Qty,
    pub revenue: ExactMoney,
    pub contribution: ExactMoney,
    pub asp: UnitRate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SalesComparison {
    pub original: SalesTotals,
    pub current: SalesTotals,
    pub contribution_change: ExactMoney,
    /// Coverage by external shipped mass on each side.
    pub original_matched_share: ExactRatio,
    pub current_matched_share: ExactRatio,
    /// Original matched quantities weight the within-stratum unit price changes.
    pub matched_price_change: Option<UnitRate>,
}

pub struct SalesCohort {
    totals: SalesTotals,
    strata: BTreeMap<SalesStratumId, (Qty, ExactMoney)>,
}

impl SalesCohort {
    pub fn totals(&self) -> &SalesTotals {
        &self.totals
    }

    pub fn from_lines(lines: &[SaleLine]) -> Result<Self, ClaimError> {
        // Stable ticket order also makes bounded arithmetic deterministic.
        let mut tickets = BTreeMap::new();
        for line in lines {
            if tickets.insert(&line.activity, line).is_some() {
                return Err(ClaimError::DuplicateActivity);
            }
            if line.quantity.basis().denominator != TonDenominator::ShippedExternal
                || line.price.money_basis().price_basis().mix != MixConvention::Observed
            {
                return Err(UnitsError::IncompatibleBasis(
                    "raw sales require externally shipped quantity and observed price mix",
                )
                .into());
            }
            if line.quantity.amount().num() < 0 {
                return Err(ClaimError::InvalidWitness(
                    "negative shipped quantity in sales cohort",
                ));
            }
            require_comparable_prices(line.price.money_basis(), line.variable_cost.money_basis())?;
        }
        let (quantity, revenue) =
            sum_priced_quantities(tickets.values().map(|line| (&line.quantity, &line.price)))?;
        if quantity.amount().num() == 0 {
            return Err(ClaimError::NoNumericRepresentation);
        }
        let (_, costs) = sum_priced_quantities(
            tickets
                .values()
                .map(|line| (&line.quantity, &line.variable_cost)),
        )?;
        let asp = UnitRate::new(
            revenue.amount().checked_div(quantity.amount())?,
            revenue.basis().clone(),
            quantity.basis().id()?,
        );

        let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for line in tickets.into_values() {
            if let Some(key) = &line.comparable_stratum {
                groups
                    .entry(key)
                    .or_default()
                    .push((&line.quantity, &line.price));
            }
        }
        let mut strata = BTreeMap::new();
        for (key, group) in groups {
            strata.insert(key.clone(), sum_priced_quantities(group)?);
        }
        let contribution = revenue.checked_sub(&costs)?;
        Ok(Self {
            totals: SalesTotals {
                quantity,
                revenue,
                contribution,
                asp,
            },
            strata,
        })
    }

    /// Compare at a common price and quantity basis, retaining unmatched sales
    /// in the full-population totals. Source qualification stays with the caller.
    pub fn compare(&self, current: &Self) -> Result<SalesComparison, ClaimError> {
        self.totals
            .quantity
            .require_same_basis(current.totals.quantity)?;
        require_comparable_prices(self.totals.revenue.basis(), current.totals.revenue.basis())?;
        let contribution_change = current
            .totals
            .contribution
            .checked_sub(&self.totals.contribution)?;
        let zero = ExactRatio::from_integer(0);
        let mut original_matched = zero;
        let mut current_matched = zero;
        let mut price_effect = zero;
        for (stratum, (old_qty, old_revenue)) in &self.strata {
            let Some((new_qty, new_revenue)) = current.strata.get(stratum) else {
                continue;
            };
            if old_qty.amount() == zero || new_qty.amount() == zero {
                continue;
            }
            let current_price = new_revenue.amount().checked_div(new_qty.amount())?;
            let repriced = current_price.checked_mul(old_qty.amount())?;
            price_effect = price_effect.checked_add(repriced.checked_sub(old_revenue.amount())?)?;
            original_matched = original_matched.checked_add(old_qty.amount())?;
            current_matched = current_matched.checked_add(new_qty.amount())?;
        }
        let matched_price_change = if original_matched == zero {
            None
        } else {
            Some(UnitRate::new(
                price_effect.checked_div(original_matched)?,
                self.totals.revenue.basis().with_matched_mix(),
                self.totals.quantity.basis().id()?,
            ))
        };
        Ok(SalesComparison {
            original: self.totals.clone(),
            current: current.totals.clone(),
            contribution_change,
            original_matched_share: original_matched.checked_div(self.totals.quantity.amount())?,
            current_matched_share: current_matched.checked_div(current.totals.quantity.amount())?,
            matched_price_change,
        })
    }
}
