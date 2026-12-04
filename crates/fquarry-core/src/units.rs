//! Exact mass quantities and explicit moisture conversions (BD-004, ADR-CORE-01).
//!
//! These are reporting and conversion quantities, not the integer custody ledger
//! owned by `fquarry-tally` (BD-028). A conversion neither creates custody stock nor
//! qualifies a material for sale. Method cards remain evidence inputs; arithmetic
//! does not establish the truth of the supplied moisture observation.

pub mod sales;

use std::fmt;

use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};

use crate::ids::{
    CardId, ClaimId, CountedFlowId, EvidenceCutId, MethodEditionId, SieveSeriesId, SupportId,
};
use crate::money::{ExactMoney, ExactRatio, MoneyBasis, MoneyError, QtyBasisId, UnitRate};
use crate::time::HalfOpenInterval;

pub const FQUARRY_REF_102: &str = "FQUARRY-REF-102";
pub const FQUARRY_REF_103: &str = "FQUARRY-REF-103";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitsError {
    MissingBasis(&'static str),
    IncompatibleBasis(&'static str),
    InvalidMoisture(&'static str),
    UnqualifiedConversion(&'static str),
    Arithmetic(MoneyError),
}

impl UnitsError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingBasis(_) | Self::IncompatibleBasis(_) | Self::InvalidMoisture(_) => {
                FQUARRY_REF_102
            }
            Self::UnqualifiedConversion(_) => FQUARRY_REF_103,
            Self::Arithmetic(error) => error.code(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        3
    }
}

impl fmt::Display for UnitsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: ", self.code())?;
        match self {
            Self::MissingBasis(reason)
            | Self::IncompatibleBasis(reason)
            | Self::InvalidMoisture(reason)
            | Self::UnqualifiedConversion(reason) => formatter.write_str(reason),
            Self::Arithmetic(error) => fmt::Display::fmt(error, formatter),
        }
    }
}

impl std::error::Error for UnitsError {}

impl From<MoneyError> for UnitsError {
    fn from(error: MoneyError) -> Self {
        Self::Arithmetic(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TonUnit {
    Short,
    Metric,
}

impl TonUnit {
    /// The international pound definition gives exactly 45359237/50000000 t/st.
    /// Signed amounts are admitted for reporting deltas, without display rounding.
    pub fn convert(self, amount: ExactRatio, to: Self) -> Result<ExactRatio, UnitsError> {
        if self == to {
            return Ok(amount);
        }
        let metric_per_short = ExactRatio::new(45_359_237, 50_000_000)?;
        Ok(match (self, to) {
            (Self::Short, Self::Metric) => amount.checked_mul(metric_per_short)?,
            (Self::Metric, Self::Short) => amount.checked_div(metric_per_short)?,
            _ => amount,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MassState {
    AsWeighedWet,
    OvenDry,
    Ssd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TonDenominator {
    Extracted,
    RawFeed,
    SaleableProduced,
    ShippedExternal,
    ShippedInternal,
    Consumed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RateBasis {
    Elapsed,
    Staffed,
    Running,
}

/// Physical throughput rate bound to BOTH its `QtyBasis` and its `RateBasis`
/// (`Elapsed`, `Staffed`, or `Running`, §9.4 / `INV-CORE-1` / `G-BASIS-1`).
/// Rates on distinct time or mass bases never combine implicitly (`FQUARRY-REF-102`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThroughputRate {
    tons_per_hour: ExactRatio,
    qty_basis: QtyBasis,
    rate_basis: RateBasis,
}

impl ThroughputRate {
    pub fn new(
        tons_per_hour: ExactRatio,
        qty_basis: Option<QtyBasis>,
        rate_basis: Option<RateBasis>,
    ) -> Result<Self, UnitsError> {
        Ok(Self {
            tons_per_hour,
            qty_basis: qty_basis.ok_or(UnitsError::MissingBasis(
                "throughput rate requires an explicit quantity basis",
            ))?,
            rate_basis: rate_basis.ok_or(UnitsError::MissingBasis(
                "throughput rate requires an explicit rate basis (Elapsed, Staffed, or Running)",
            ))?,
        })
    }

    pub const fn with_bases(
        tons_per_hour: ExactRatio,
        qty_basis: QtyBasis,
        rate_basis: RateBasis,
    ) -> Self {
        Self {
            tons_per_hour,
            qty_basis,
            rate_basis,
        }
    }

    pub const fn tons_per_hour(self) -> ExactRatio {
        self.tons_per_hour
    }

    pub const fn qty_basis(self) -> QtyBasis {
        self.qty_basis
    }

    pub const fn rate_basis(self) -> RateBasis {
        self.rate_basis
    }

    fn require_same_bases(self, other: Self) -> Result<(), UnitsError> {
        if self.qty_basis != other.qty_basis || self.rate_basis != other.rate_basis {
            return Err(UnitsError::IncompatibleBasis(
                "throughput arithmetic requires identical quantity basis and rate basis",
            ));
        }
        Ok(())
    }

    pub fn checked_add(self, other: Self) -> Result<Self, UnitsError> {
        self.require_same_bases(other)?;
        Ok(Self {
            tons_per_hour: self.tons_per_hour.checked_add(other.tons_per_hour)?,
            ..self
        })
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, UnitsError> {
        self.require_same_bases(other)?;
        Ok(Self {
            tons_per_hour: self.tons_per_hour.checked_sub(other.tons_per_hour)?,
            ..self
        })
    }

    pub fn convert_unit(self, unit: TonUnit) -> Result<Self, UnitsError> {
        Ok(Self {
            tons_per_hour: self.qty_basis.unit.convert(self.tons_per_hour, unit)?,
            qty_basis: QtyBasis {
                unit,
                ..self.qty_basis
            },
            rate_basis: self.rate_basis,
        })
    }

    /// Compute exact mass over `hours` measured on the matching `RateBasis`.
    pub fn tons_over_hours(
        self,
        hours: ExactRatio,
        hours_basis: RateBasis,
    ) -> Result<Qty, UnitsError> {
        if self.rate_basis != hours_basis {
            return Err(UnitsError::IncompatibleBasis(
                "hours basis (Elapsed, Staffed, or Running) must match throughput rate basis",
            ));
        }
        if hours.num() < 0 {
            return Err(UnitsError::IncompatibleBasis(
                "elapsed, staffed, or running duration cannot be negative",
            ));
        }
        Ok(Qty::with_basis(
            self.tons_per_hour.checked_mul(hours)?,
            self.qty_basis,
        ))
    }
}

/// Registered sieve designation carrying its `SieveSeriesId`, positive nominal
/// aperture in microns, and non-empty label (`ADR-CORE-01`, `INV-CORE-1`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "SieveSpecInput")]
pub struct SieveSpec {
    pub series: SieveSeriesId,
    pub aperture_microns: u32,
    pub label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SieveSpecInput {
    series: SieveSeriesId,
    aperture_microns: u32,
    label: String,
}

impl TryFrom<SieveSpecInput> for SieveSpec {
    type Error = UnitsError;

    fn try_from(input: SieveSpecInput) -> Result<Self, Self::Error> {
        Self::new(input.series, input.aperture_microns, input.label)
    }
}

impl SieveSpec {
    pub fn new(
        series: SieveSeriesId,
        aperture_microns: u32,
        label: impl Into<String>,
    ) -> Result<Self, UnitsError> {
        let label = label.into();
        if aperture_microns == 0 || label.trim().is_empty() {
            return Err(UnitsError::MissingBasis(
                "sieve spec requires a positive aperture in microns and non-empty label",
            ));
        }
        Ok(Self {
            series,
            aperture_microns,
            label,
        })
    }
}

/// Registered, method-bound crosswalk between two `SieveSpec` designations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SieveCrosswalk {
    pub card: CardId,
    pub method: MethodEditionId,
    pub valid: HalfOpenInterval,
    pub from: SieveSpec,
    pub to: SieveSpec,
}

/// Registry of admitted sieve-series crosswalks; any unregistered or expired
/// crosswalk refuses `FQUARRY-REF-103` (exit 3, `ADR-CORE-01`, `INV-CORE-1`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SieveCrosswalkRegistry {
    crosswalks: Vec<SieveCrosswalk>,
}

impl SieveCrosswalkRegistry {
    pub fn new(crosswalks: Vec<SieveCrosswalk>) -> Self {
        Self { crosswalks }
    }

    pub fn lookup(
        &self,
        from: &SieveSpec,
        to: &SieveSpec,
        method: &MethodEditionId,
        at: PosixNanos,
    ) -> Result<Option<&SieveCrosswalk>, UnitsError> {
        if from == to {
            return Ok(None);
        }
        self.crosswalks
            .iter()
            .find(|cw| {
                &cw.from == from && &cw.to == to && &cw.method == method && cw.valid.contains(at)
            })
            .map(Some)
            .ok_or(UnitsError::UnqualifiedConversion(
                "unregistered, wrong-method, or expired sieve-series crosswalk",
            ))
    }
}

/// Every mass axis is required. This type cannot encode an unknown denominator or
/// silently treat an as-weighed amount as oven-dry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QtyBasis {
    pub unit: TonUnit,
    pub state: MassState,
    pub denominator: TonDenominator,
}

impl QtyBasis {
    /// Stable, versioned identity for these physical axes. The registry can refer
    /// to this identity without accepting a caller's label for a different unit.
    pub fn id(self) -> Result<QtyBasisId, UnitsError> {
        let unit = match self.unit {
            TonUnit::Short => "short-ton",
            TonUnit::Metric => "metric-tonne",
        };
        let state = match self.state {
            MassState::AsWeighedWet => "as-weighed-wet",
            MassState::OvenDry => "oven-dry",
            MassState::Ssd => "ssd",
        };
        let denominator = match self.denominator {
            TonDenominator::Extracted => "extracted",
            TonDenominator::RawFeed => "raw-feed",
            TonDenominator::SaleableProduced => "saleable-produced",
            TonDenominator::ShippedExternal => "shipped-external",
            TonDenominator::ShippedInternal => "shipped-internal",
            TonDenominator::Consumed => "consumed",
        };
        Ok(QtyBasisId::new(format!(
            "fquarry.qty-basis.v1/{unit}/{state}/{denominator}"
        ))?)
    }

    /// A price per tonne changes by the reciprocal of the ton conversion. Every
    /// other physical and money axis stays fixed; this never adjusts freight.
    pub fn convert_rate_unit(self, rate: &UnitRate, unit: TonUnit) -> Result<UnitRate, UnitsError> {
        if rate.quantity_basis() != &self.id()? {
            return Err(UnitsError::IncompatibleBasis(
                "rate must name the quantity basis being converted",
            ));
        }
        let factor = self.unit.convert(ExactRatio::from_integer(1), unit)?;
        let basis = Self { unit, ..self };
        Ok(UnitRate::new(
            rate.amount().checked_div(factor)?,
            rate.money_basis().clone(),
            basis.id()?,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Qty {
    amount: ExactRatio,
    basis: QtyBasis,
}

impl Qty {
    /// Boundary constructor gives the domain refusal for absent basis metadata.
    pub fn new(
        amount: ExactRatio,
        unit: Option<TonUnit>,
        state: Option<MassState>,
        denominator: Option<TonDenominator>,
    ) -> Result<Self, UnitsError> {
        Ok(Self::with_basis(
            amount,
            QtyBasis {
                unit: unit.ok_or(UnitsError::MissingBasis("mass unit is required"))?,
                state: state.ok_or(UnitsError::MissingBasis("mass state is required"))?,
                denominator: denominator.ok_or(UnitsError::MissingBasis(
                    "counted ton denominator is required",
                ))?,
            },
        ))
    }

    pub const fn with_basis(amount: ExactRatio, basis: QtyBasis) -> Self {
        Self { amount, basis }
    }

    pub const fn amount(self) -> ExactRatio {
        self.amount
    }

    pub const fn basis(self) -> QtyBasis {
        self.basis
    }

    /// Charge the amount on its actual typed basis, rather than a caller-supplied
    /// basis label. A price for dry short tons cannot charge wet tons or tonnes.
    pub fn charge(self, rate: &UnitRate) -> Result<ExactMoney, UnitsError> {
        let basis = self.basis.id()?;
        if rate.quantity_basis() != &basis {
            return Err(UnitsError::IncompatibleBasis(
                "rate and quantity must have identical ton unit, state, and denominator",
            ));
        }
        Ok(rate.charge(self.amount, &basis)?)
    }

    pub fn checked_add(self, other: Self) -> Result<Self, UnitsError> {
        self.require_same_basis(other)?;
        Ok(Self::with_basis(
            self.amount.checked_add(other.amount)?,
            self.basis,
        ))
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, UnitsError> {
        self.require_same_basis(other)?;
        Ok(Self::with_basis(
            self.amount.checked_sub(other.amount)?,
            self.basis,
        ))
    }

    /// This changes only the ton unit. Moisture state and counted flow are retained.
    pub fn convert_unit(self, unit: TonUnit) -> Result<Self, UnitsError> {
        Ok(Self::with_basis(
            self.basis.unit.convert(self.amount, unit)?,
            QtyBasis { unit, ..self.basis },
        ))
    }

    fn require_same_basis(self, other: Self) -> Result<(), UnitsError> {
        if self.basis != other.basis {
            return Err(UnitsError::IncompatibleBasis(
                "addition or subtraction requires identical ton unit, state, and denominator",
            ));
        }
        Ok(())
    }
}

fn require_comparable_prices(left: &MoneyBasis, right: &MoneyBasis) -> Result<(), UnitsError> {
    if left.price_basis() != right.price_basis() {
        return Err(UnitsError::IncompatibleBasis(
            "freight, adjustment, perimeter, mix, rebate, and tax axes must match before comparing prices",
        ));
    }
    if left != right {
        return Err(MoneyError::IncompatibleBasis.into());
    }
    Ok(())
}

/// Same-basis quantity and unrounded revenue totals for ASP and contribution
/// calculations. The caller supplies the cohort; this does not certify coverage
/// or deduplicate tickets. An empty cohort supplies no basis and is refused.
pub fn sum_priced_quantities<'a>(
    lines: impl IntoIterator<Item = (&'a Qty, &'a UnitRate)>,
) -> Result<(Qty, ExactMoney), UnitsError> {
    let mut lines = lines.into_iter();
    let (first_quantity, first_rate) = lines.next().ok_or(UnitsError::MissingBasis(
        "a priced cohort must have a declared basis",
    ))?;
    let mut quantity = *first_quantity;
    let mut amount = quantity.charge(first_rate)?;
    for (next_quantity, rate) in lines {
        require_comparable_prices(first_rate.money_basis(), rate.money_basis())?;
        quantity = quantity.checked_add(*next_quantity)?;
        amount = amount.checked_add(&next_quantity.charge(rate)?)?;
    }
    Ok((quantity, amount))
}

/// Matching amounts alone do not establish a checked wet/dry pair. The evidence
/// support, immutable cut, and actual counted flow must also coincide.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuantityRecord {
    pub quantity: Qty,
    pub support: SupportId,
    pub cut: EvidenceCutId,
    pub counted_flow: CountedFlowId,
}

impl QuantityRecord {
    fn require_same_context(&self, other: &Self) -> Result<(), UnitsError> {
        if self.support != other.support
            || self.cut != other.cut
            || self.counted_flow != other.counted_flow
        {
            return Err(UnitsError::IncompatibleBasis(
                "quantities must name the same support, evidence cut, and counted flow",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MoistureFractionBasis {
    WetBasis,
    DryBasis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MoistureFractionInput")]
pub struct MoistureFraction {
    amount: ExactRatio,
    basis: MoistureFractionBasis,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MoistureFractionInput {
    amount: ExactRatio,
    basis: Option<MoistureFractionBasis>,
}

impl TryFrom<MoistureFractionInput> for MoistureFraction {
    type Error = UnitsError;

    fn try_from(input: MoistureFractionInput) -> Result<Self, Self::Error> {
        Self::new(input.amount, input.basis)
    }
}

impl MoistureFraction {
    pub fn new(
        amount: ExactRatio,
        basis: Option<MoistureFractionBasis>,
    ) -> Result<Self, UnitsError> {
        let basis = basis.ok_or(UnitsError::MissingBasis(
            "moisture must identify water/wet mass or water/dry mass",
        ))?;
        if amount.num() < 0 {
            return Err(UnitsError::InvalidMoisture(
                "moisture fraction cannot be negative",
            ));
        }
        // Compare unsigned magnitudes to support the full denominator range.
        if basis == MoistureFractionBasis::WetBasis && amount.num().unsigned_abs() >= amount.den() {
            return Err(UnitsError::InvalidMoisture(
                "water/wet mass must be less than one for a material containing dry solids",
            ));
        }
        Ok(Self { amount, basis })
    }

    pub const fn amount(self) -> ExactRatio {
        self.amount
    }

    pub const fn basis(self) -> MoistureFractionBasis {
        self.basis
    }

    pub fn to_basis(self, basis: MoistureFractionBasis) -> Result<Self, UnitsError> {
        if basis == self.basis {
            return Ok(self);
        }
        // Compute p / (q - p) or p / (q + p) directly in u128 so representable
        // fractions across the full denominator range (including q > i128::MAX)
        // never spuriously overflow an intermediate `1 - w` or `1 + d` in i128.
        let p = self.amount.num();
        let p_abs = p.unsigned_abs();
        let q = self.amount.den();
        let amount = match self.basis {
            MoistureFractionBasis::WetBasis => {
                // Guaranteed `0 <= p_abs < q`, so `q - p_abs >= 1` fits in u128.
                ExactRatio::new(p, q - p_abs)?
            }
            MoistureFractionBasis::DryBasis => {
                let den = q.checked_add(p_abs).ok_or(MoneyError::Overflow)?;
                ExactRatio::new(p, den)?
            }
        };
        Self::new(amount, Some(basis))
    }

    fn dry_from_wet(self, wet: ExactRatio) -> Result<ExactRatio, UnitsError> {
        if wet.num() == 0 {
            return Ok(ExactRatio::from_integer(0));
        }
        let p_abs = self.amount.num().unsigned_abs();
        let q = self.amount.den();
        Ok(match self.basis {
            MoistureFractionBasis::WetBasis => {
                let dry_num = q - p_abs;
                if let Ok(dry_num_i) = i128::try_from(dry_num) {
                    wet.checked_mul(ExactRatio::new(dry_num_i, q)?)?
                } else {
                    // Fallback when q - p > i128::MAX: dry = wet - wet * w.
                    wet.checked_sub(wet.checked_mul(self.amount)?)?
                }
            }
            MoistureFractionBasis::DryBasis => {
                if let (Ok(q_i), Some(den)) = (i128::try_from(q), q.checked_add(p_abs)) {
                    wet.checked_mul(ExactRatio::new(q_i, den)?)?
                } else {
                    let wet_basis = self.to_basis(MoistureFractionBasis::WetBasis)?;
                    wet_basis.dry_from_wet(wet)?
                }
            }
        })
    }

    fn wet_from_dry(self, dry: ExactRatio) -> Result<ExactRatio, UnitsError> {
        if dry.num() == 0 {
            return Ok(ExactRatio::from_integer(0));
        }
        let p_abs = self.amount.num().unsigned_abs();
        let q = self.amount.den();
        Ok(match self.basis {
            MoistureFractionBasis::WetBasis => {
                let dry_den = q - p_abs;
                if let Ok(q_i) = i128::try_from(q) {
                    dry.checked_mul(ExactRatio::new(q_i, dry_den)?)?
                } else {
                    // Fallback when q > i128::MAX: wet = dry + dry * d.
                    let dry_basis = self.to_basis(MoistureFractionBasis::DryBasis)?;
                    dry.checked_add(dry.checked_mul(dry_basis.amount)?)?
                }
            }
            MoistureFractionBasis::DryBasis => {
                if let Some(wet_num) = q.checked_add(p_abs)
                    && let Ok(wet_num_i) = i128::try_from(wet_num)
                {
                    dry.checked_mul(ExactRatio::new(wet_num_i, q)?)?
                } else {
                    dry.checked_add(dry.checked_mul(self.amount)?)?
                }
            }
        })
    }
}

/// A supplied, method-bound moisture observation. The caller admits this card's
/// evidence; the kernel checks its scope and half-open validity at every use.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConversionCard {
    pub id: CardId,
    pub moisture_claim: ClaimId,
    pub method: MethodEditionId,
    pub valid: HalfOpenInterval,
    pub support: SupportId,
    pub cut: EvidenceCutId,
    pub counted_flow: CountedFlowId,
    pub fraction: MoistureFraction,
}

impl ConversionCard {
    fn validate_for(
        &self,
        quantity: &QuantityRecord,
        method: &MethodEditionId,
        at: PosixNanos,
    ) -> Result<(), UnitsError> {
        if self.method != *method || !self.valid.contains(at) {
            return Err(UnitsError::UnqualifiedConversion(
                "moisture card method must match and its half-open validity must include the observation",
            ));
        }
        if self.support != quantity.support
            || self.cut != quantity.cut
            || self.counted_flow != quantity.counted_flow
        {
            return Err(UnitsError::IncompatibleBasis(
                "moisture card must cover this support, evidence cut, and counted flow",
            ));
        }
        if quantity.quantity.amount.num() < 0 {
            return Err(UnitsError::InvalidMoisture(
                "a physical wet/dry conversion cannot have negative mass",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MoistureBridgeInput")]
pub struct MoistureBasisBridge {
    from: MassState,
    to: MassState,
    card: ConversionCard,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MoistureBridgeInput {
    from: MassState,
    to: MassState,
    card: ConversionCard,
}

impl TryFrom<MoistureBridgeInput> for MoistureBasisBridge {
    type Error = UnitsError;

    fn try_from(input: MoistureBridgeInput) -> Result<Self, Self::Error> {
        Self::new(input.from, input.to, input.card)
    }
}

impl MoistureBasisBridge {
    /// SSD requires its own method evidence; a wet/dry moisture card does not
    /// identify absorbed versus surface water and therefore cannot convert SSD.
    pub fn new(from: MassState, to: MassState, card: ConversionCard) -> Result<Self, UnitsError> {
        if !matches!(
            (from, to),
            (MassState::AsWeighedWet, MassState::OvenDry)
                | (MassState::OvenDry, MassState::AsWeighedWet)
        ) {
            return Err(UnitsError::UnqualifiedConversion(
                "this moisture card admits only as-weighed wet and oven-dry conversion",
            ));
        }
        Ok(Self { from, to, card })
    }

    pub fn card(&self) -> &ConversionCard {
        &self.card
    }

    pub fn convert(
        &self,
        source: &QuantityRecord,
        method: &MethodEditionId,
        at: PosixNanos,
    ) -> Result<QuantityRecord, UnitsError> {
        self.card.validate_for(source, method, at)?;
        if source.quantity.basis.state != self.from {
            return Err(UnitsError::IncompatibleBasis(
                "source mass state does not match the declared conversion direction",
            ));
        }
        let amount = match self.from {
            MassState::AsWeighedWet => self.card.fraction.dry_from_wet(source.quantity.amount)?,
            MassState::OvenDry => self.card.fraction.wet_from_dry(source.quantity.amount)?,
            MassState::Ssd => {
                return Err(UnitsError::UnqualifiedConversion(
                    "SSD requires a method-specific conversion",
                ));
            }
        };
        let mut converted = source.clone();
        converted.quantity = Qty::with_basis(
            amount,
            QtyBasis {
                state: self.to,
                ..source.quantity.basis
            },
        );
        Ok(converted)
    }

    pub fn mass_pair(
        &self,
        source: &QuantityRecord,
        method: &MethodEditionId,
        at: PosixNanos,
    ) -> Result<MassBasisPair, UnitsError> {
        let converted = self.convert(source, method, at)?;
        let (wet, dry) = match self.from {
            MassState::AsWeighedWet => (source.clone(), converted),
            _ => (converted, source.clone()),
        };
        MassBasisPair::new(wet, dry, self.card.moisture_claim.clone())
    }
}

/// Water is an exact component in the shared ton unit, support, cut and counted
/// flow of this pair. It is not mislabeled as an oven-dry material quantity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "MassBasisPairInput")]
pub struct MassBasisPair {
    wet: QuantityRecord,
    dry: QuantityRecord,
    water: ExactRatio,
    moisture: ClaimId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MassBasisPairInput {
    wet: QuantityRecord,
    dry: QuantityRecord,
    water: ExactRatio,
    moisture: ClaimId,
}

impl TryFrom<MassBasisPairInput> for MassBasisPair {
    type Error = UnitsError;

    fn try_from(input: MassBasisPairInput) -> Result<Self, Self::Error> {
        let pair = Self::new(input.wet, input.dry, input.moisture)?;
        if pair.water != input.water {
            return Err(UnitsError::InvalidMoisture(
                "water component does not close wet = dry + water exactly",
            ));
        }
        Ok(pair)
    }
}

impl MassBasisPair {
    pub fn new(
        wet: QuantityRecord,
        dry: QuantityRecord,
        moisture: ClaimId,
    ) -> Result<Self, UnitsError> {
        wet.require_same_context(&dry)?;
        if wet.quantity.basis.state != MassState::AsWeighedWet
            || dry.quantity.basis.state != MassState::OvenDry
            || wet.quantity.basis.unit != dry.quantity.basis.unit
            || wet.quantity.basis.denominator != dry.quantity.basis.denominator
        {
            return Err(UnitsError::IncompatibleBasis(
                "pair requires wet and oven-dry amounts in the same unit and ton denominator",
            ));
        }
        // Validate signs BEFORE subtraction so `wet=i128::MAX, dry=-1` refuses
        // `InvalidMoisture` (FQUARRY-REF-102) rather than overflow (FQUARRY-REF-104).
        if wet.quantity.amount.num() < 0 || dry.quantity.amount.num() < 0 {
            return Err(UnitsError::InvalidMoisture(
                "wet, dry, and derived water masses must all be nonnegative",
            ));
        }
        // Match `MoistureFraction`'s physical rule: water/wet mass must be < 1
        // whenever wet mass is positive (a positive wet load must contain dry solids).
        if wet.quantity.amount.num() > 0 && dry.quantity.amount.num() == 0 {
            return Err(UnitsError::InvalidMoisture(
                "positive wet mass cannot have zero oven-dry solids (water/wet mass must be less than one)",
            ));
        }
        let water = wet.quantity.amount.checked_sub(dry.quantity.amount)?;
        if water.num() < 0 {
            return Err(UnitsError::InvalidMoisture(
                "wet, dry, and derived water masses must all be nonnegative",
            ));
        }
        Ok(Self {
            wet,
            dry,
            water,
            moisture,
        })
    }

    pub fn wet(&self) -> &QuantityRecord {
        &self.wet
    }

    pub fn dry(&self) -> &QuantityRecord {
        &self.dry
    }

    pub const fn water_amount(&self) -> ExactRatio {
        self.water
    }

    pub fn moisture_claim(&self) -> &ClaimId {
        &self.moisture
    }

    pub fn convert_unit(&self, unit: TonUnit) -> Result<Self, UnitsError> {
        let mut wet = self.wet.clone();
        wet.quantity = wet.quantity.convert_unit(unit)?;
        let mut dry = self.dry.clone();
        dry.quantity = dry.quantity.convert_unit(unit)?;
        Self::new(wet, dry, self.moisture.clone())
    }
}

/// An explicit pound amount for vehicle/load specifications (§14.4). Reporting
/// deltas can be signed; this type alone grants no legal payload or load authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pounds(pub ExactRatio);

impl Pounds {
    pub fn to_tons(self, unit: TonUnit) -> Result<ExactRatio, UnitsError> {
        let short = self.0.checked_div(ExactRatio::from_integer(2_000))?;
        TonUnit::Short.convert(short, unit)
    }

    pub fn from_tons(amount: ExactRatio, unit: TonUnit) -> Result<Self, UnitsError> {
        let short = unit.convert(amount, TonUnit::Short)?;
        Ok(Self(short.checked_mul(ExactRatio::from_integer(2_000))?))
    }
}
