//! GATE-MKT-02 M0 known-answer battery (`KA-AGG-01` delivered cost race on true cycle basis +
//! `KA-AGG-03` price-volume tradeoff with stranded shift step + mutations and B5 input-swap
//! controls).
//!
//! Std-only, zero-float verifier oracle (WP-10 / BD-021.11 / `fq-93y`, plan §21.3 `ADR-MKT-01`,
//! §21.5 `INV-MKT-1`, §21.8, `ADJ-X2-3`, `PX-AGG-07`, DR1:332, DR1:334). Keeps `fquarry-verify`'s
//! TCB free of `fquarry-core` and external TOML parsers (`G-SCOPE-1`, `ADR-VERIFY-06`).
//!
//! Types defined here (`UnitRate`, `Quantity`, `SourceApprovalRecord`, `SlotBindingState`, etc.)
//! are fixture-local verifier mirrors of §9.4 / §18.6 / §21.8 / §33 only; they are never
//! production `fquarry-materials` or `fquarry-market` types (M1).
//!
//! Every emitted output field is computed strictly from fixture `[inputs]` by general pure
//! functions (zero case-ID branching, zero fixture-echoing) and then strictly compared against
//! fixture `[expected]` values.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::gcd_u128;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

/// Canonical gate identifier for M0 delivered & price-volume known answers (§21.8, §45.3).
pub const GATE_MKT_02_ID: &str = "GATE-MKT-02";
/// Canonical step-roster identifier for `GATE-MKT-02` M0.
pub const GATE_MKT_02_ROSTER_ID: &str = "gate-mkt-02-m0-v1";
/// Canonical M0 evidence cut for `GATE-MKT-02`.
pub const GATE_MKT_02_CUT: &str = "m0-gate-mkt-02-cut-001";
/// Fixture schema version string.
pub const MKT_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_mkt_02.fixture.v1";

/// Exact NIST international-pound metric tonnes per U.S. short ton: `45,359,237 / 50,000,000`.
pub const METRIC_TONNES_PER_SHORT_TON_NUM: i128 = 45_359_237;
/// Exact denominator of metric tonnes per U.S. short ton.
pub const METRIC_TONNES_PER_SHORT_TON_DEN: u128 = 50_000_000;

/// App. I.3 refusal codes and exits used by `GATE-MKT-02` (verified against `registries/refusals.toml`).
pub const FQUARRY_REF_102: &str = "FQUARRY-REF-102";
pub const FQUARRY_REF_102_EXIT: u8 = 3;
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_304: &str = "FQUARRY-REF-304";
pub const FQUARRY_REF_304_EXIT: u8 = 6;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_870: &str = "FQUARRY-REF-870";
pub const FQUARRY_REF_870_EXIT: u8 = 3;

/// Registered refusal-code/exit pairs required by BD-021.11 (`fq-93y`).
pub const REGISTERED_MKT_REFUSALS: [(&str, u8); 5] = [
    (FQUARRY_REF_102, FQUARRY_REF_102_EXIT),
    (FQUARRY_REF_104, FQUARRY_REF_104_EXIT),
    (FQUARRY_REF_304, FQUARRY_REF_304_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_870, FQUARRY_REF_870_EXIT),
];

/// Exact 8-fixture M0 stage roster step IDs in canonical order.
pub const GATE_MKT_02_STEP_IDS: [&str; 8] = [
    "ka-agg-01",
    "ka-agg-01-mut-expiry",
    "ka-agg-01-mut-slot-exhausted",
    "ka-agg-01-mut-slot-unbound",
    "ka-agg-01-mut-cycle",
    "ka-agg-03",
    "ka-agg-03-mut-b5-swap",
    "ka-agg-03-mut-step-unit",
];

/// Exact 8 case IDs in canonical order.
pub const GATE_MKT_02_CASE_IDS: [&str; 8] = [
    "KA-AGG-01",
    "KA-AGG-01-MUT-EXPIRY",
    "KA-AGG-01-MUT-SLOT-EXHAUSTED",
    "KA-AGG-01-MUT-SLOT-UNBOUND",
    "KA-AGG-01-MUT-CYCLE",
    "KA-AGG-03",
    "KA-AGG-03-MUT-B5-SWAP",
    "KA-AGG-03-MUT-STEP-UNIT",
];

/// Registered mutated verifier control identifiers bound into `OperatingCharacteristic::Deterministic`.
pub const GATE_MKT_02_MUTATED_CONTROL_IDS: [&str; 6] = [
    "ka-agg-01-mut-expiry",
    "ka-agg-01-mut-slot-exhausted",
    "ka-agg-01-mut-slot-unbound",
    "ka-agg-01-mut-cycle",
    "ka-agg-03-mut-b5-swap",
    "ka-agg-03-mut-step-unit",
];

/// Pinned offline fixture bytes for `RegisteredEntryPoint::BuiltinGateMkt02V1`.
pub const PINNED_GATE_MKT_02_FIXTURES: [(&str, &str); 8] = [
    (
        "ka-agg-01",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-01.toml"),
    ),
    (
        "ka-agg-01-mut-expiry",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-01-mut-expiry.toml"),
    ),
    (
        "ka-agg-01-mut-slot-exhausted",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-01-mut-slot-exhausted.toml"),
    ),
    (
        "ka-agg-01-mut-slot-unbound",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-01-mut-slot-unbound.toml"),
    ),
    (
        "ka-agg-01-mut-cycle",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-01-mut-cycle.toml"),
    ),
    (
        "ka-agg-03",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-03.toml"),
    ),
    (
        "ka-agg-03-mut-b5-swap",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-03-mut-b5-swap.toml"),
    ),
    (
        "ka-agg-03-mut-step-unit",
        include_str!("../../fixtures/known_answers/gate-mkt-02/ka-agg-03-mut-step-unit.toml"),
    ),
];

// ============================================================================
// 1. Typed refusal carrier
// ============================================================================

/// Typed battery refusal carrying its registered App. I.3 refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MktRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl MktRefusal {
    pub fn new(code: impl Into<String>, exit_code: u8, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            exit_code,
            detail: detail.into(),
        }
    }

    pub fn unit_basis_mismatch(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_102, FQUARRY_REF_102_EXIT, detail)
    }

    pub fn money_basis_or_ratio(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_104, FQUARRY_REF_104_EXIT, detail)
    }

    pub fn slot_exhausted(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_304, FQUARRY_REF_304_EXIT, detail)
    }

    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_439, FQUARRY_REF_439_EXIT, detail)
    }

    pub fn approval_invalid(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_870, FQUARRY_REF_870_EXIT, detail)
    }
}

impl fmt::Display for MktRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for MktRefusal {}

// ============================================================================
// 2. Exact rational arithmetic & single-boundary cent rounding (zero floats)
// ============================================================================

/// Canonical reduced exact rational `num / den` (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MktRatio {
    num: i128,
    den: u128,
}

impl MktRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, MktRefusal> {
        if den == 0 {
            return Err(MktRefusal::money_basis_or_ratio(
                "MktRatio denominator must be positive",
            ));
        }
        if num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let abs_n = num.unsigned_abs();
        let g = gcd_u128(abs_n, den);
        let red_den = den / g;
        let red_abs = abs_n / g;
        let red_num = if num < 0 {
            let s = i128::try_from(red_abs).map_err(|_| {
                MktRefusal::money_basis_or_ratio("MktRatio negative numerator exceeds i128")
            })?;
            s.checked_neg().ok_or_else(|| {
                MktRefusal::money_basis_or_ratio("MktRatio numerator negation overflow")
            })?
        } else {
            i128::try_from(red_abs)
                .map_err(|_| MktRefusal::money_basis_or_ratio("MktRatio numerator exceeds i128"))?
        };
        Ok(Self {
            num: red_num,
            den: red_den,
        })
    }

    pub const fn zero() -> Self {
        Self { num: 0, den: 1 }
    }

    pub const fn from_int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    pub const fn num(self) -> i128 {
        self.num
    }

    pub const fn den(self) -> u128 {
        self.den
    }

    pub fn canonical_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, MktRefusal> {
        self.combine(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, MktRefusal> {
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, MktRefusal> {
        let g = gcd_u128(self.den, rhs.den);
        let ls = rhs.den / g;
        let rs = self.den / g;
        let lhs_abs = self
            .num
            .unsigned_abs()
            .checked_mul(ls)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio add/sub overflow"))?;
        let rhs_abs = rhs
            .num
            .unsigned_abs()
            .checked_mul(rs)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio add/sub overflow"))?;
        let l_neg = self.num < 0;
        let r_neg = (rhs.num < 0) ^ subtract;
        let (mag, neg) = if l_neg == r_neg {
            (
                lhs_abs
                    .checked_add(rhs_abs)
                    .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio sum overflow"))?,
                l_neg,
            )
        } else if lhs_abs >= rhs_abs {
            (lhs_abs - rhs_abs, l_neg)
        } else {
            (rhs_abs - lhs_abs, r_neg)
        };
        if mag == 0 {
            return Ok(Self::zero());
        }
        let red = gcd_u128(mag, g);
        let den = rs
            .checked_mul(rhs.den / red)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio den overflow"))?;
        let num = signed_from_mag(mag / red, neg)?;
        Self::new(num, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, MktRefusal> {
        let a = self.num.unsigned_abs();
        let b = rhs.num.unsigned_abs();
        let g1 = gcd_u128(a, rhs.den);
        let g2 = gcd_u128(b, self.den);
        let mag = (a / g1)
            .checked_mul(b / g2)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio mul num overflow"))?;
        let den = (self.den / g2)
            .checked_mul(rhs.den / g1)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio mul den overflow"))?;
        let num = signed_from_mag(mag, (self.num < 0) ^ (rhs.num < 0))?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, MktRefusal> {
        if rhs.num == 0 {
            return Err(MktRefusal::money_basis_or_ratio(
                "MktRatio division by zero",
            ));
        }
        let a = self.num.unsigned_abs();
        let b = rhs.num.unsigned_abs();
        let g1 = gcd_u128(a, b);
        let g2 = gcd_u128(self.den, rhs.den);
        let mag = (a / g1)
            .checked_mul(rhs.den / g2)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio div num overflow"))?;
        let den = (self.den / g2)
            .checked_mul(b / g1)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio div den overflow"))?;
        let num = signed_from_mag(mag, (self.num < 0) ^ (rhs.num < 0))?;
        Self::new(num, den)
    }

    /// Round exact USD ratio to integer cents once at the posting/display boundary (half-to-even,
    /// `ADR-CORE-02`).
    pub fn round_to_cents_half_even(self) -> Result<i128, MktRefusal> {
        let scaled = self.checked_mul(Self::from_int(100))?;
        let neg = scaled.num < 0;
        let n = scaled.num.unsigned_abs();
        let d = scaled.den;
        let q = n / d;
        let r = n % d;
        let twice_r = r
            .checked_mul(2)
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("half-even remainder overflow"))?;
        let rounded_mag = match twice_r.cmp(&d) {
            Ordering::Less => q,
            Ordering::Greater => q
                .checked_add(1)
                .ok_or_else(|| MktRefusal::money_basis_or_ratio("cent rounding overflow"))?,
            Ordering::Equal => {
                if q.is_multiple_of(2) {
                    q
                } else {
                    q.checked_add(1)
                        .ok_or_else(|| MktRefusal::money_basis_or_ratio("cent rounding overflow"))?
                }
            }
        };
        signed_from_mag(rounded_mag, neg)
    }
}

fn signed_from_mag(mag: u128, negative: bool) -> Result<i128, MktRefusal> {
    if mag == 0 {
        return Ok(0);
    }
    let val = i128::try_from(mag)
        .map_err(|_| MktRefusal::money_basis_or_ratio("MktRatio magnitude exceeds i128"))?;
    if negative {
        val.checked_neg()
            .ok_or_else(|| MktRefusal::money_basis_or_ratio("MktRatio negation overflow"))
    } else {
        Ok(val)
    }
}

fn compare_unsigned_ratios(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut reverse = false;
    loop {
        let quotients = (a / b).cmp(&(c / d));
        let rem = (a % b, c % d);
        let res = if quotients != Ordering::Equal {
            quotients
        } else if rem.0 == 0 || rem.1 == 0 {
            rem.0.cmp(&rem.1)
        } else {
            (a, b, c, d) = (b, rem.0, d, rem.1);
            reverse = !reverse;
            continue;
        };
        return if reverse { res.reverse() } else { res };
    }
}

impl Ord for MktRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        let l_neg = self.num < 0;
        let r_neg = other.num < 0;
        if l_neg != r_neg {
            return r_neg.cmp(&l_neg);
        }
        let abs_ord = compare_unsigned_ratios(
            self.num.unsigned_abs(),
            self.den,
            other.num.unsigned_abs(),
            other.den,
        );
        if l_neg { abs_ord.reverse() } else { abs_ord }
    }
}

impl PartialOrd for MktRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for MktRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

// ============================================================================
// 3. Domain mirrors: bases, UnitRate, Money, approval & slot predicates
// ============================================================================

/// Mass quantity basis (short ton vs metric tonne; implicit conversion is forbidden).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MassUnitBasis {
    PayableShortTon,
    PayableMetricTonne,
}

impl MassUnitBasis {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PayableShortTon => "payable_short_ton",
            Self::PayableMetricTonne => "payable_metric_tonne",
        }
    }

    pub fn parse(s: &str) -> Result<Self, MktRefusal> {
        match s {
            "payable_short_ton" => Ok(Self::PayableShortTon),
            "payable_metric_tonne" => Ok(Self::PayableMetricTonne),
            other => Err(MktRefusal::unit_basis_mismatch(format!(
                "unregistered quantity unit_basis `{other}`"
            ))),
        }
    }
}

/// Price basis kind (`PX-AGG-07`: FOB gate price and delivered cost NEVER share a basis ID).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PriceBasisKind {
    FobGate,
    DeliveredCost,
    RealizedPrice,
    VariableCost,
}

impl PriceBasisKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FobGate => "fob_gate",
            Self::DeliveredCost => "delivered_cost",
            Self::RealizedPrice => "realized_price",
            Self::VariableCost => "variable_cost",
        }
    }
}

/// Typed exact quantity carrying its explicit mass unit basis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quantity {
    pub amount: MktRatio,
    pub unit_basis: MassUnitBasis,
}

impl Quantity {
    pub fn new(amount: MktRatio, unit_basis: MassUnitBasis) -> Self {
        Self { amount, unit_basis }
    }

    /// Explicit NIST exact conversion `payable_short_ton -> payable_metric_tonne`.
    pub fn convert_to_metric_tonnes(&self) -> Result<Self, MktRefusal> {
        match self.unit_basis {
            MassUnitBasis::PayableMetricTonne => Ok(self.clone()),
            MassUnitBasis::PayableShortTon => {
                let factor = MktRatio::new(
                    METRIC_TONNES_PER_SHORT_TON_NUM,
                    METRIC_TONNES_PER_SHORT_TON_DEN,
                )?;
                Ok(Self {
                    amount: self.amount.checked_mul(factor)?,
                    unit_basis: MassUnitBasis::PayableMetricTonne,
                })
            }
        }
    }
}

/// Typed exact unit rate carrying currency, price basis kind, and quantity unit basis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitRate {
    pub amount: MktRatio,
    pub price_basis: PriceBasisKind,
    pub unit_basis: MassUnitBasis,
    pub currency: String,
}

impl UnitRate {
    pub fn new(
        amount: MktRatio,
        price_basis: PriceBasisKind,
        unit_basis: MassUnitBasis,
        currency: impl Into<String>,
    ) -> Result<Self, MktRefusal> {
        let cur = currency.into();
        if cur != "USD" {
            return Err(MktRefusal::money_basis_or_ratio(format!(
                "unsupported currency `{cur}`; expected USD"
            )));
        }
        Ok(Self {
            amount,
            price_basis,
            unit_basis,
            currency: cur,
        })
    }

    /// Canonical basis identifier proving FOB gate and delivered cost never share a basis ID.
    pub fn basis_id(&self) -> String {
        format!(
            "{}/{}/{}",
            self.currency,
            self.price_basis.as_str(),
            self.unit_basis.as_str()
        )
    }

    /// Explicit NIST exact rate conversion `$/st -> $/t` (`rate_per_t = rate_per_st / (t/st)`).
    pub fn convert_to_metric_tonne_rate(&self) -> Result<Self, MktRefusal> {
        match self.unit_basis {
            MassUnitBasis::PayableMetricTonne => Ok(self.clone()),
            MassUnitBasis::PayableShortTon => {
                let factor = MktRatio::new(
                    METRIC_TONNES_PER_SHORT_TON_NUM,
                    METRIC_TONNES_PER_SHORT_TON_DEN,
                )?;
                Ok(Self {
                    amount: self.amount.checked_div(factor)?,
                    price_basis: self.price_basis,
                    unit_basis: MassUnitBasis::PayableMetricTonne,
                    currency: self.currency.clone(),
                })
            }
        }
    }
}

/// Exact posted integer-cent monetary amount (mirror of BD-005 `Money(i128)`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    pub cents: i128,
    pub currency: String,
}

impl Money {
    pub fn from_exact_usd(amount_usd: MktRatio, currency: &str) -> Result<Self, MktRefusal> {
        if currency != "USD" {
            return Err(MktRefusal::money_basis_or_ratio(format!(
                "unsupported currency `{currency}`; expected USD"
            )));
        }
        Ok(Self {
            cents: amount_usd.round_to_cents_half_even()?,
            currency: currency.to_string(),
        })
    }
}

/// Exact delivered cost breakdown produced by [`delivered`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveredBreakdown {
    pub freight_per_unit: MktRatio,
    pub delivered_rate: UnitRate,
    pub delivered_money: Money,
}

/// Compute exact delivered cost `gate + truck_rate * cycle_h / payload` on a named payable
/// quantity basis, strictly stamping the returned rate as `PriceBasisKind::DeliveredCost`
/// (distinct from `PriceBasisKind::FobGate`, `PX-AGG-07`).
pub fn delivered(
    gate: &UnitRate,
    truck_rate_usd_per_h: MktRatio,
    cycle_h: MktRatio,
    payload: &Quantity,
) -> Result<DeliveredBreakdown, MktRefusal> {
    if gate.price_basis != PriceBasisKind::FobGate {
        return Err(MktRefusal::money_basis_or_ratio(format!(
            "delivered() requires FobGate price basis, got {}",
            gate.price_basis.as_str()
        )));
    }
    if gate.unit_basis != payload.unit_basis {
        return Err(MktRefusal::unit_basis_mismatch(format!(
            "gate basis `{}` differs from payload basis `{}`",
            gate.unit_basis.as_str(),
            payload.unit_basis.as_str()
        )));
    }
    if payload.amount <= MktRatio::zero() {
        return Err(MktRefusal::money_basis_or_ratio(
            "payload must be strictly positive",
        ));
    }
    if truck_rate_usd_per_h < MktRatio::zero() || cycle_h < MktRatio::zero() {
        return Err(MktRefusal::money_basis_or_ratio(
            "truck_rate and cycle_h must be non-negative",
        ));
    }
    let freight = truck_rate_usd_per_h
        .checked_mul(cycle_h)?
        .checked_div(payload.amount)?;
    let total = gate.amount.checked_add(freight)?;
    let delivered_rate = UnitRate::new(
        total,
        PriceBasisKind::DeliveredCost,
        gate.unit_basis,
        gate.currency.clone(),
    )?;
    let delivered_money = Money::from_exact_usd(total, &gate.currency)?;
    Ok(DeliveredBreakdown {
        freight_per_unit: freight,
        delivered_rate,
        delivered_money,
    })
}

/// Compute exact tie cycle `(target_delivered - challenger_gate) * payload / truck_rate`
/// at which a challenger ties a target delivered cost.
pub fn tie_cycle_for_challenger(
    target_delivered: &UnitRate,
    challenger_gate: &UnitRate,
    truck_rate_usd_per_h: MktRatio,
    payload: &Quantity,
) -> Result<MktRatio, MktRefusal> {
    if target_delivered.price_basis != PriceBasisKind::DeliveredCost {
        return Err(MktRefusal::money_basis_or_ratio(
            "target must carry DeliveredCost basis",
        ));
    }
    if challenger_gate.price_basis != PriceBasisKind::FobGate {
        return Err(MktRefusal::money_basis_or_ratio(
            "challenger gate must carry FobGate basis",
        ));
    }
    if target_delivered.unit_basis != challenger_gate.unit_basis
        || target_delivered.unit_basis != payload.unit_basis
    {
        return Err(MktRefusal::unit_basis_mismatch(
            "tie_cycle_for_challenger requires identical mass unit basis across target, gate, and payload",
        ));
    }
    if truck_rate_usd_per_h <= MktRatio::zero() || payload.amount <= MktRatio::zero() {
        return Err(MktRefusal::money_basis_or_ratio(
            "truck_rate and payload must be strictly positive",
        ));
    }
    target_delivered
        .amount
        .checked_sub(challenger_gate.amount)?
        .checked_mul(payload.amount)?
        .checked_div(truck_rate_usd_per_h)
}

/// Exact EBITDA calculation `volume * (price - var_cost) - fixed - step` on a single matched
/// quantity basis. Refuses one-sided unit conversion with `FQUARRY-REF-102` (exit 3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EbitdaResult {
    pub exact_usd: MktRatio,
    pub money: Money,
    pub unit_basis: MassUnitBasis,
}

pub fn ebitda(
    volume: &Quantity,
    price: &UnitRate,
    var_cost: &UnitRate,
    fixed_usd: MktRatio,
    step_usd: MktRatio,
) -> Result<EbitdaResult, MktRefusal> {
    if price.price_basis != PriceBasisKind::RealizedPrice {
        return Err(MktRefusal::money_basis_or_ratio(format!(
            "ebitda() price must carry RealizedPrice basis, got {}",
            price.price_basis.as_str()
        )));
    }
    if var_cost.price_basis != PriceBasisKind::VariableCost {
        return Err(MktRefusal::money_basis_or_ratio(format!(
            "ebitda() var_cost must carry VariableCost basis, got {}",
            var_cost.price_basis.as_str()
        )));
    }
    if volume.unit_basis != price.unit_basis || volume.unit_basis != var_cost.unit_basis {
        return Err(MktRefusal::unit_basis_mismatch(format!(
            "mixed mass unit basis in ebitda(): volume={}, price={}, var_cost={}",
            volume.unit_basis.as_str(),
            price.unit_basis.as_str(),
            var_cost.unit_basis.as_str()
        )));
    }
    if price.currency != var_cost.currency {
        return Err(MktRefusal::money_basis_or_ratio(
            "currency mismatch between price and var_cost",
        ));
    }
    let margin = price.amount.checked_sub(var_cost.amount)?;
    let gross = volume.amount.checked_mul(margin)?;
    let exact_usd = gross.checked_sub(fixed_usd)?.checked_sub(step_usd)?;
    let money = Money::from_exact_usd(exact_usd, &price.currency)?;
    Ok(EbitdaResult {
        exact_usd,
        money,
        unit_basis: volume.unit_basis,
    })
}

/// Compute exact breakeven repriced volume `base_vol * (base_price - var_cost) / (new_price - var_cost)`
/// (no fixed-cost step) above which repriced EBITDA strictly exceeds base EBITDA.
pub fn breakeven_repriced_volume(
    base_volume: &Quantity,
    base_price: &UnitRate,
    repriced_price: &UnitRate,
    var_cost: &UnitRate,
) -> Result<MktRatio, MktRefusal> {
    if base_volume.unit_basis != base_price.unit_basis
        || base_volume.unit_basis != repriced_price.unit_basis
        || base_volume.unit_basis != var_cost.unit_basis
    {
        return Err(MktRefusal::unit_basis_mismatch(
            "breakeven_repriced_volume requires a single mass unit basis",
        ));
    }
    let base_margin = base_price.amount.checked_sub(var_cost.amount)?;
    let new_margin = repriced_price.amount.checked_sub(var_cost.amount)?;
    if new_margin <= MktRatio::zero() {
        return Err(MktRefusal::money_basis_or_ratio(
            "repriced unit contribution margin must be strictly positive",
        ));
    }
    base_volume
        .amount
        .checked_mul(base_margin)?
        .checked_div(new_margin)
}

/// Fixture-local source approval record for §18.6 qualification checks (`FQUARRY-REF-870`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceApprovalRecord {
    pub source_id: String,
    pub program_id: String,
    pub product_use: String,
    pub valid_from_day: u32,
    pub valid_to_day: u32,
    pub suspended: bool,
}

/// Validate a source approval revision against the required product use and ship day.
/// Refuses expired, not-yet-valid, suspended, or wrong-use approvals with `FQUARRY-REF-870` (exit 3).
pub fn check_source_approval(
    rec: &SourceApprovalRecord,
    required_use: &str,
    ship_day: u32,
) -> Result<(), MktRefusal> {
    if rec.suspended {
        return Err(MktRefusal::approval_invalid(format!(
            "source `{}` approval `{}` is suspended",
            rec.source_id, rec.program_id
        )));
    }
    if rec.product_use != required_use {
        return Err(MktRefusal::approval_invalid(format!(
            "source `{}` approval use `{}` does not match required use `{required_use}`",
            rec.source_id, rec.product_use
        )));
    }
    if ship_day < rec.valid_from_day || ship_day > rec.valid_to_day {
        return Err(MktRefusal::approval_invalid(format!(
            "source `{}` approval `{}` expired/outside window [{}..={}] at ship_day {ship_day}",
            rec.source_id, rec.program_id, rec.valid_from_day, rec.valid_to_day
        )));
    }
    Ok(())
}

/// Fixture-local truck and load-out slot binding state (§21.8, §33, `FQUARRY-REF-304`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotBindingState {
    BoundAvailable { slot_id: String },
    Exhausted { slot_id: String },
    Unbound,
}

/// Firmness status returned by [`check_slot_binding`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotFirmness {
    Firm,
    NotFirm,
}

/// Check truck/load-out slot binding. An exhausted joint slot refuses with `FQUARRY-REF-304`
/// (exit 6); an unbound slot returns `SlotFirmness::NotFirm` (no firm ranking issued).
pub fn check_slot_binding(
    source_id: &str,
    state: &SlotBindingState,
) -> Result<SlotFirmness, MktRefusal> {
    match state {
        SlotBindingState::BoundAvailable { slot_id } => {
            if slot_id.trim().is_empty() {
                return Err(MktRefusal::slot_exhausted(format!(
                    "source `{source_id}` bound_available slot missing slot_id"
                )));
            }
            Ok(SlotFirmness::Firm)
        }
        SlotBindingState::Unbound => Ok(SlotFirmness::NotFirm),
        SlotBindingState::Exhausted { slot_id } => Err(MktRefusal::slot_exhausted(format!(
            "source `{source_id}` joint truck/load-out slot `{slot_id}` exhausted; no firm ranking"
        ))),
    }
}

/// One candidate quarry in a matched-use delivered race.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceCandidateInput {
    pub source_id: String,
    pub gate: UnitRate,
    pub cycle_h: MktRatio,
    pub approval: SourceApprovalRecord,
    pub slot: SlotBindingState,
}

/// Evaluated qualified candidate inside a delivered race.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvaluatedCandidate {
    pub source_id: String,
    pub delivered: MktRatio,
    pub delivered_cents: i128,
    pub freight: MktRatio,
    pub firm: bool,
}

/// Full result of evaluating a matched-use delivered race via [`evaluate_delivered_race`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaceEvaluation {
    pub qualified: Vec<EvaluatedCandidate>,
    pub firm_ranking: bool,
    pub winner: Option<String>,
    pub spread: MktRatio,
    pub spread_cents: i128,
    pub freight_delta: MktRatio,
    pub refusal: Option<MktRefusal>,
}

/// Evaluate a matched-use delivered race strictly from candidate inputs, source approvals, and
/// slot bindings (ADR-MKT-01).
pub fn evaluate_delivered_race(
    candidates: &[RaceCandidateInput],
    required_use: &str,
    ship_day: u32,
    truck_rate_usd_per_h: MktRatio,
    payload: &Quantity,
) -> Result<RaceEvaluation, MktRefusal> {
    let mut qualified = Vec::new();
    let mut first_refusal: Option<MktRefusal> = None;
    let mut all_firm = true;

    for cand in candidates {
        if let Err(app_err) = check_source_approval(&cand.approval, required_use, ship_day) {
            if first_refusal.is_none() {
                first_refusal = Some(app_err);
            }
            continue;
        }
        let firm = match check_slot_binding(&cand.source_id, &cand.slot) {
            Ok(SlotFirmness::Firm) => true,
            Ok(SlotFirmness::NotFirm) => {
                all_firm = false;
                false
            }
            Err(slot_err) => {
                all_firm = false;
                if first_refusal.is_none() {
                    first_refusal = Some(slot_err);
                }
                false
            }
        };
        let bd = delivered(&cand.gate, truck_rate_usd_per_h, cand.cycle_h, payload)?;
        qualified.push(EvaluatedCandidate {
            source_id: cand.source_id.clone(),
            delivered: bd.delivered_rate.amount,
            delivered_cents: bd.delivered_money.cents,
            freight: bd.freight_per_unit,
            firm,
        });
    }

    qualified.sort_by(|a, b| a.source_id.cmp(&b.source_id));

    if qualified.is_empty() || !all_firm {
        return Ok(RaceEvaluation {
            qualified,
            firm_ranking: false,
            winner: None,
            spread: MktRatio::zero(),
            spread_cents: 0,
            freight_delta: MktRatio::zero(),
            refusal: first_refusal,
        });
    }

    if qualified.len() == 1 {
        let only = &qualified[0];
        return Ok(RaceEvaluation {
            winner: Some(only.source_id.clone()),
            qualified,
            firm_ranking: true,
            spread: MktRatio::zero(),
            spread_cents: 0,
            freight_delta: MktRatio::zero(),
            refusal: first_refusal,
        });
    }

    // Rank by ascending exact delivered cost.
    let mut ranked = qualified.clone();
    ranked.sort_by(|a, b| {
        a.delivered
            .cmp(&b.delivered)
            .then_with(|| a.source_id.cmp(&b.source_id))
    });
    let best = &ranked[0];
    let second = &ranked[1];
    let spread = second.delivered.checked_sub(best.delivered)?;
    let spread_cents = spread.round_to_cents_half_even()?;
    let freight_delta = second.freight.checked_sub(best.freight)?;
    let winner = if spread == MktRatio::zero() {
        Some("Tie".to_string())
    } else {
        Some(best.source_id.clone())
    };

    Ok(RaceEvaluation {
        qualified,
        firm_ranking: true,
        winner,
        spread,
        spread_cents,
        freight_delta,
        refusal: first_refusal,
    })
}

/// Verify that candidate inputs match a registered canonical inputs digest (`ADJ-X2-3`, X2
/// locator audit row 20). Refuses mismatched inputs with `FQUARRY-REF-439` (exit 8) even if a
/// headline dollar output coincides.
pub fn verify_inputs_digest_binding(
    expected_inputs_digest: &WireDigest,
    candidate_inputs_jcs: &[u8],
) -> Result<(), MktRefusal> {
    let actual = blake3_wire_digest(candidate_inputs_jcs);
    if &actual != expected_inputs_digest {
        return Err(MktRefusal::proof_failed(format!(
            "inputs digest mismatch (B5/unmatched input swap rejected): expected {expected_inputs_digest}, got {actual}"
        )));
    }
    Ok(())
}

// ============================================================================
// 4. Std-only TOML fixture parser & roster loaders
// ============================================================================

/// Parsed frozen fixture for one `GATE-MKT-02` case or mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MktFixture {
    pub schema: String,
    pub synthetic: bool,
    pub case_id: String,
    pub step_id: String,
    pub kind: String,
    pub source_anchor: String,
    pub derivation: String,
    pub raw_digest: WireDigest,
    pub inputs_digest: WireDigest,
    pub scalars: BTreeMap<String, String>,
    pub tables: BTreeMap<String, Vec<BTreeMap<String, String>>>,
}

fn strip_comment_outside_quotes(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return &line[..idx];
        }
    }
    line
}

fn parse_toml_string(val: &str) -> Result<String, MktRefusal> {
    let trimmed = val.trim();
    if trimmed.len() < 2 || !trimmed.starts_with('"') || !trimmed.ends_with('"') {
        return Err(MktRefusal::proof_failed(format!(
            "expected quoted TOML string, got `{trimmed}`"
        )));
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => {
                    return Err(MktRefusal::proof_failed(format!(
                        "unsupported escape `\\{other}` in fixture TOML"
                    )));
                }
                None => {
                    return Err(MktRefusal::proof_failed(
                        "trailing backslash in fixture TOML string",
                    ));
                }
            }
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

fn parse_scalar_value(raw: &str) -> Result<String, MktRefusal> {
    let t = raw.trim();
    if t.starts_with('"') {
        parse_toml_string(t)
    } else {
        Ok(t.to_string())
    }
}

fn req_str<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, MktRefusal> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| MktRefusal::proof_failed(format!("fixture missing required field `{key}`")))
}

fn req_bool(map: &BTreeMap<String, String>, key: &str) -> Result<bool, MktRefusal> {
    match req_str(map, key)? {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(MktRefusal::proof_failed(format!(
            "fixture field `{key}` expected bool, got `{other}`"
        ))),
    }
}

fn req_u8(map: &BTreeMap<String, String>, key: &str) -> Result<u8, MktRefusal> {
    req_str(map, key)?
        .parse::<u8>()
        .map_err(|e| MktRefusal::proof_failed(format!("fixture field `{key}` invalid u8: {e}")))
}

fn req_u32(map: &BTreeMap<String, String>, key: &str) -> Result<u32, MktRefusal> {
    req_str(map, key)?
        .parse::<u32>()
        .map_err(|e| MktRefusal::proof_failed(format!("fixture field `{key}` invalid u32: {e}")))
}

fn req_usize(map: &BTreeMap<String, String>, key: &str) -> Result<usize, MktRefusal> {
    req_str(map, key)?
        .parse::<usize>()
        .map_err(|e| MktRefusal::proof_failed(format!("fixture field `{key}` invalid usize: {e}")))
}

fn req_i128(map: &BTreeMap<String, String>, key: &str) -> Result<i128, MktRefusal> {
    req_str(map, key)?
        .parse::<i128>()
        .map_err(|e| MktRefusal::proof_failed(format!("fixture field `{key}` invalid i128: {e}")))
}

fn req_u128(map: &BTreeMap<String, String>, key: &str) -> Result<u128, MktRefusal> {
    req_str(map, key)?
        .parse::<u128>()
        .map_err(|e| MktRefusal::proof_failed(format!("fixture field `{key}` invalid u128: {e}")))
}

fn req_ratio(map: &BTreeMap<String, String>, prefix: &str) -> Result<MktRatio, MktRefusal> {
    MktRatio::new(
        req_i128(map, &format!("{prefix}_num"))?,
        req_u128(map, &format!("{prefix}_den"))?,
    )
}

/// Strictly parse one frozen `gate-mkt-02/*.toml` fixture without external parser crates.
pub fn parse_fixture_toml(raw: &str) -> Result<MktFixture, MktRefusal> {
    let mut scalars: BTreeMap<String, String> = BTreeMap::new();
    let mut tables: BTreeMap<String, Vec<BTreeMap<String, String>>> = BTreeMap::new();
    let mut current_section = String::new();
    let mut current_array_table: Option<String> = None;

    for (line_no, raw_line) in raw.lines().enumerate() {
        let line = strip_comment_outside_quotes(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            let name = line[2..line.len() - 2].trim().to_string();
            tables
                .entry(name.clone())
                .or_default()
                .push(BTreeMap::new());
            current_array_table = Some(name);
            current_section.clear();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_section = line[1..line.len() - 1].trim().to_string();
            current_array_table = None;
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(MktRefusal::proof_failed(format!(
                "malformed TOML line {}: `{line}`",
                line_no + 1
            )));
        };
        let key = k.trim();
        let val = parse_scalar_value(v)?;
        if let Some(arr_name) = &current_array_table {
            let row = tables
                .get_mut(arr_name)
                .and_then(|v| v.last_mut())
                .ok_or_else(|| MktRefusal::proof_failed("internal array table state error"))?;
            if row.insert(key.to_string(), val).is_some() {
                return Err(MktRefusal::proof_failed(format!(
                    "duplicate key `{key}` in [[{arr_name}]]"
                )));
            }
        } else {
            let full_key = if current_section.is_empty() {
                key.to_string()
            } else {
                format!("{current_section}.{key}")
            };
            if scalars.insert(full_key.clone(), val).is_some() {
                return Err(MktRefusal::proof_failed(format!(
                    "duplicate key `{full_key}` in fixture"
                )));
            }
        }
    }

    let schema = req_str(&scalars, "schema")?.to_string();
    if schema != MKT_FIXTURE_SCHEMA_V1 {
        return Err(MktRefusal::proof_failed(format!(
            "unexpected fixture schema `{schema}`; expected `{MKT_FIXTURE_SCHEMA_V1}`"
        )));
    }
    let synthetic = req_bool(&scalars, "synthetic")?;
    if !synthetic {
        return Err(MktRefusal::proof_failed(
            "M0 GATE-MKT-02 fixture must carry synthetic = true",
        ));
    }

    // Compute canonical inputs digest strictly over `[inputs]` scalars + `[[inputs.*]]` tables.
    let input_scalars: BTreeMap<&str, &str> = scalars
        .iter()
        .filter(|(k, _)| k.starts_with("inputs."))
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let input_tables: BTreeMap<&str, &Vec<BTreeMap<String, String>>> = tables
        .iter()
        .filter(|(k, _)| k.starts_with("inputs."))
        .map(|(k, v)| (k.as_str(), v))
        .collect();
    #[derive(Serialize)]
    struct CanonicalInputs<'a> {
        scalars: &'a BTreeMap<&'a str, &'a str>,
        tables: &'a BTreeMap<&'a str, &'a Vec<BTreeMap<String, String>>>,
    }
    let inputs_jcs = to_jcs_bytes(
        &CanonicalInputs {
            scalars: &input_scalars,
            tables: &input_tables,
        },
        VERIFY_BUDGET,
    )
    .map_err(|e| MktRefusal::proof_failed(format!("inputs JCS encode failed: {e}")))?;

    Ok(MktFixture {
        schema,
        synthetic,
        case_id: req_str(&scalars, "case_id")?.to_string(),
        step_id: req_str(&scalars, "step_id")?.to_string(),
        kind: req_str(&scalars, "kind")?.to_string(),
        source_anchor: req_str(&scalars, "source_anchor")?.to_string(),
        derivation: req_str(&scalars, "derivation")?.to_string(),
        raw_digest: blake3_wire_digest(raw.as_bytes()),
        inputs_digest: blake3_wire_digest(&inputs_jcs),
        scalars,
        tables,
    })
}

/// Load all 8 pinned M0 fixtures compiled into `fquarry-verify`.
pub fn load_pinned_roster() -> Result<Vec<MktFixture>, MktRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_MKT_02_FIXTURES.len());
    for (idx, &(step_id, raw)) in PINNED_GATE_MKT_02_FIXTURES.iter().enumerate() {
        let fix = parse_fixture_toml(raw)?;
        if fix.step_id != step_id || fix.case_id != GATE_MKT_02_CASE_IDS[idx] {
            return Err(MktRefusal::proof_failed(format!(
                "pinned fixture slot {idx} mismatch: expected ({}, {}), got ({}, {})",
                GATE_MKT_02_CASE_IDS[idx], step_id, fix.case_id, fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load all 8 M0 fixtures from disk in canonical roster order.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<MktFixture>, MktRefusal> {
    let mut out = Vec::with_capacity(GATE_MKT_02_STEP_IDS.len());
    for (idx, &step_id) in GATE_MKT_02_STEP_IDS.iter().enumerate() {
        let path = dir.join(format!("{step_id}.toml"));
        let raw = fs::read_to_string(&path).map_err(|e| {
            MktRefusal::proof_failed(format!("failed reading `{}`: {e}", path.display()))
        })?;
        let fix = parse_fixture_toml(&raw)?;
        if fix.step_id != step_id || fix.case_id != GATE_MKT_02_CASE_IDS[idx] {
            return Err(MktRefusal::proof_failed(format!(
                "disk fixture `{}` id mismatch: expected ({}, {}), got ({}, {})",
                path.display(),
                GATE_MKT_02_CASE_IDS[idx],
                step_id,
                fix.case_id,
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

// ============================================================================
// 5. Case execution & strict computed-vs-expected verification (zero echo)
// ============================================================================

/// Result of executing one frozen `GATE-MKT-02` fixture against the independent oracle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MktCaseResult {
    pub case_id: String,
    pub step_id: String,
    pub kind: String,
    pub cut: String,
    pub fixture_digest: WireDigest,
    pub inputs_digest: WireDigest,
    pub refusal_code: Option<String>,
    pub refusal_exit: Option<u8>,
    pub summary_fields: BTreeMap<String, String>,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

fn parse_race_candidates(
    fix: &MktFixture,
    unit_basis: MassUnitBasis,
    currency: &str,
) -> Result<Vec<RaceCandidateInput>, MktRefusal> {
    let rows = fix.tables.get("inputs.candidates").ok_or_else(|| {
        MktRefusal::proof_failed(format!(
            "fixture `{}` missing [[inputs.candidates]]",
            fix.case_id
        ))
    })?;
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let source_id = req_str(r, "source_id")?.to_string();
        let gate_ratio = req_ratio(r, "gate")?;
        let cycle_h = req_ratio(r, "cycle_h")?;
        let gate = UnitRate::new(gate_ratio, PriceBasisKind::FobGate, unit_basis, currency)?;
        let approval = SourceApprovalRecord {
            source_id: source_id.clone(),
            program_id: req_str(r, "approval_program")?.to_string(),
            product_use: req_str(r, "approval_use")?.to_string(),
            valid_from_day: req_u32(r, "approval_valid_from")?,
            valid_to_day: req_u32(r, "approval_valid_to")?,
            suspended: req_bool(r, "approval_suspended")?,
        };
        let slot_id = req_str(r, "slot_id")?.to_string();
        let slot = match req_str(r, "slot_state")? {
            "bound_available" => SlotBindingState::BoundAvailable { slot_id },
            "exhausted" => SlotBindingState::Exhausted { slot_id },
            "unbound" => SlotBindingState::Unbound,
            other => {
                return Err(MktRefusal::proof_failed(format!(
                    "unknown slot_state `{other}` in `{}`",
                    fix.case_id
                )));
            }
        };
        out.push(RaceCandidateInput {
            source_id,
            gate,
            cycle_h,
            approval,
            slot,
        });
    }
    Ok(out)
}

/// Run one `GATE-MKT-02` fixture strictly from `[inputs]` and compare every computed result
/// against `[expected]` (zero echoing, zero case-ID branching).
pub fn run_case(
    fix: &MktFixture,
    cut: &str,
    peer_by_step: Option<&BTreeMap<String, MktFixture>>,
) -> Result<MktCaseResult, MktRefusal> {
    let mut summary: BTreeMap<String, String> = BTreeMap::new();
    let mut observed_refusal: Option<MktRefusal> = None;

    match fix.kind.as_str() {
        "delivered_race" => {
            let unit_basis = MassUnitBasis::parse(req_str(&fix.scalars, "inputs.unit_basis")?)?;
            let currency = req_str(&fix.scalars, "inputs.currency")?;
            let required_use = req_str(&fix.scalars, "inputs.product_use")?;
            let ship_day = req_u32(&fix.scalars, "inputs.ship_day")?;
            let truck_rate = req_ratio(&fix.scalars, "inputs.truck_rate")?;
            let payload = Quantity::new(req_ratio(&fix.scalars, "inputs.payload")?, unit_basis);
            let cands = parse_race_candidates(fix, unit_basis, currency)?;

            let eval =
                evaluate_delivered_race(&cands, required_use, ship_day, truck_rate, &payload)?;

            // Verify every computed field against fixture [expected] strictly (no echoing).
            let exp_firm = req_bool(&fix.scalars, "expected.firm_ranking")?;
            if eval.firm_ranking != exp_firm {
                return Err(MktRefusal::proof_failed(format!(
                    "{} firm_ranking mismatch: fixture expected {exp_firm}, oracle computed {}",
                    fix.case_id, eval.firm_ranking
                )));
            }
            let exp_winner = req_str(&fix.scalars, "expected.winner")?;
            let actual_winner = eval.winner.as_deref().unwrap_or("");
            if actual_winner != exp_winner {
                return Err(MktRefusal::proof_failed(format!(
                    "{} winner mismatch: fixture expected `{exp_winner}`, oracle computed `{actual_winner}`",
                    fix.case_id
                )));
            }
            let exp_qcount = req_usize(&fix.scalars, "expected.qualified_count")?;
            if eval.qualified.len() != exp_qcount {
                return Err(MktRefusal::proof_failed(format!(
                    "{} qualified_count mismatch: fixture expected {exp_qcount}, oracle computed {}",
                    fix.case_id,
                    eval.qualified.len()
                )));
            }
            let exp_spread = req_ratio(&fix.scalars, "expected.spread")?;
            let exp_spread_cents = req_i128(&fix.scalars, "expected.spread_cents")?;
            let exp_fdelta = req_ratio(&fix.scalars, "expected.freight_delta")?;
            if eval.spread != exp_spread
                || eval.spread_cents != exp_spread_cents
                || eval.freight_delta != exp_fdelta
            {
                return Err(MktRefusal::proof_failed(format!(
                    "{} spread/freight_delta mismatch: expected ({exp_spread}, {exp_spread_cents}c, {exp_fdelta}), got ({}, {}c, {})",
                    fix.case_id, eval.spread, eval.spread_cents, eval.freight_delta
                )));
            }

            // Strictly compare refusal code and exit against what evaluate_delivered_race produced.
            let exp_ref_code = req_str(&fix.scalars, "expected.refusal_code")?;
            let exp_ref_exit = req_u8(&fix.scalars, "expected.refusal_exit")?;
            let actual_ref_code = eval.refusal.as_ref().map(|r| r.code.as_str()).unwrap_or("");
            let actual_ref_exit = eval.refusal.as_ref().map(|r| r.exit_code).unwrap_or(0);
            if actual_ref_code != exp_ref_code || actual_ref_exit != exp_ref_exit {
                return Err(MktRefusal::proof_failed(format!(
                    "{} refusal mismatch: fixture expected (`{exp_ref_code}`, exit {exp_ref_exit}), oracle produced (`{actual_ref_code}`, exit {actual_ref_exit})",
                    fix.case_id
                )));
            }

            // Strictly compare every qualified candidate's delivered ratio, cents, and freight.
            let exp_rows = fix.tables.get("expected.candidates").ok_or_else(|| {
                MktRefusal::proof_failed(format!("{} missing [[expected.candidates]]", fix.case_id))
            })?;
            if exp_rows.len() != eval.qualified.len() {
                return Err(MktRefusal::proof_failed(format!(
                    "{} expected.candidates len {} != qualified len {}",
                    fix.case_id,
                    exp_rows.len(),
                    eval.qualified.len()
                )));
            }
            let by_src: BTreeMap<&str, &EvaluatedCandidate> = eval
                .qualified
                .iter()
                .map(|c| (c.source_id.as_str(), c))
                .collect();
            for er in exp_rows {
                let sid = req_str(er, "source_id")?;
                let actual = by_src.get(sid).ok_or_else(|| {
                    MktRefusal::proof_failed(format!(
                        "{} expected qualified source `{sid}` missing from oracle output",
                        fix.case_id
                    ))
                })?;
                let exp_del = req_ratio(er, "delivered")?;
                let exp_cents = req_i128(er, "delivered_cents")?;
                let exp_fr = req_ratio(er, "freight")?;
                if actual.delivered != exp_del
                    || actual.delivered_cents != exp_cents
                    || actual.freight != exp_fr
                {
                    return Err(MktRefusal::proof_failed(format!(
                        "{} candidate `{sid}` mismatch: expected ({exp_del}, {exp_cents}c, {exp_fr}), got ({}, {}c, {})",
                        fix.case_id, actual.delivered, actual.delivered_cents, actual.freight
                    )));
                }
                summary.insert(
                    format!("cand:{sid}:delivered"),
                    actual.delivered.canonical_string(),
                );
                summary.insert(
                    format!("cand:{sid}:delivered_cents"),
                    actual.delivered_cents.to_string(),
                );
                summary.insert(
                    format!("cand:{sid}:freight"),
                    actual.freight.canonical_string(),
                );
            }

            summary.insert("firm_ranking".to_string(), eval.firm_ranking.to_string());
            summary.insert("winner".to_string(), actual_winner.to_string());
            summary.insert(
                "qualified_count".to_string(),
                eval.qualified.len().to_string(),
            );
            summary.insert("spread".to_string(), eval.spread.canonical_string());
            summary.insert("spread_cents".to_string(), eval.spread_cents.to_string());
            summary.insert(
                "freight_delta".to_string(),
                eval.freight_delta.canonical_string(),
            );
            observed_refusal = eval.refusal;
        }
        "delivered_cycle_metamorphic" => {
            let unit_basis = MassUnitBasis::parse(req_str(&fix.scalars, "inputs.unit_basis")?)?;
            let currency = req_str(&fix.scalars, "inputs.currency")?;
            let truck_rate = req_ratio(&fix.scalars, "inputs.truck_rate")?;
            let payload = Quantity::new(req_ratio(&fix.scalars, "inputs.payload")?, unit_basis);
            let a_gate = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.a_gate")?,
                PriceBasisKind::FobGate,
                unit_basis,
                currency,
            )?;
            let a_cycle = req_ratio(&fix.scalars, "inputs.a_cycle_h")?;
            let b_gate = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.b_gate")?,
                PriceBasisKind::FobGate,
                unit_basis,
                currency,
            )?;
            let b_fast_cycle = req_ratio(&fix.scalars, "inputs.b_fast_cycle_h")?;
            let gate_shift = req_ratio(&fix.scalars, "inputs.gate_shift")?;

            let a_bd = delivered(&a_gate, truck_rate, a_cycle, &payload)?;
            // Confirm FOB gate and delivered cost carry distinct basis IDs (PX-AGG-07).
            if a_gate.basis_id() == a_bd.delivered_rate.basis_id() {
                return Err(MktRefusal::money_basis_or_ratio(
                    "FOB gate and delivered cost must never share a basis_id",
                ));
            }
            let tie_cycle =
                tie_cycle_for_challenger(&a_bd.delivered_rate, &b_gate, truck_rate, &payload)?;
            let b_tie_bd = delivered(&b_gate, truck_rate, tie_cycle, &payload)?;
            if b_tie_bd.delivered_rate.amount != a_bd.delivered_rate.amount {
                return Err(MktRefusal::proof_failed(
                    "tie cycle did not equalize B and A delivered cost",
                ));
            }

            let b_fast_bd = delivered(&b_gate, truck_rate, b_fast_cycle, &payload)?;
            let b_fast_spread = a_bd
                .delivered_rate
                .amount
                .checked_sub(b_fast_bd.delivered_rate.amount)?;
            let b_fast_winner = match b_fast_bd
                .delivered_rate
                .amount
                .cmp(&a_bd.delivered_rate.amount)
            {
                Ordering::Less => "B",
                Ordering::Greater => "A",
                Ordering::Equal => "Tie",
            };

            // Metamorphic 1: constant gate shift leaves ranking unchanged.
            let a_shift_gate = UnitRate::new(
                a_gate.amount.checked_add(gate_shift)?,
                PriceBasisKind::FobGate,
                unit_basis,
                currency,
            )?;
            let b_shift_gate = UnitRate::new(
                b_gate.amount.checked_add(gate_shift)?,
                PriceBasisKind::FobGate,
                unit_basis,
                currency,
            )?;
            let a_shift_bd = delivered(&a_shift_gate, truck_rate, a_cycle, &payload)?;
            let b_shift_bd = delivered(&b_shift_gate, truck_rate, b_fast_cycle, &payload)?;
            let shift_invariant = a_shift_bd
                .delivered_rate
                .amount
                .cmp(&b_shift_bd.delivered_rate.amount)
                == a_bd
                    .delivered_rate
                    .amount
                    .cmp(&b_fast_bd.delivered_rate.amount);

            // Metamorphic 2: st <-> t rescaling leaves ranking unchanged.
            let a_mt_gate = a_gate.convert_to_metric_tonne_rate()?;
            let b_mt_gate = b_gate.convert_to_metric_tonne_rate()?;
            let mt_payload = payload.convert_to_metric_tonnes()?;
            let a_mt_bd = delivered(&a_mt_gate, truck_rate, a_cycle, &mt_payload)?;
            let b_mt_bd = delivered(&b_mt_gate, truck_rate, b_fast_cycle, &mt_payload)?;
            let unit_rescale_invariant = a_mt_bd
                .delivered_rate
                .amount
                .cmp(&b_mt_bd.delivered_rate.amount)
                == a_bd
                    .delivered_rate
                    .amount
                    .cmp(&b_fast_bd.delivered_rate.amount);

            // Strict comparisons against [expected].
            if tie_cycle != req_ratio(&fix.scalars, "expected.tie_cycle_h")?
                || b_tie_bd.delivered_rate.amount
                    != req_ratio(&fix.scalars, "expected.tie_delivered")?
                || b_fast_bd.delivered_rate.amount
                    != req_ratio(&fix.scalars, "expected.b_fast_delivered")?
                || b_fast_bd.delivered_money.cents
                    != req_i128(&fix.scalars, "expected.b_fast_delivered_cents")?
                || b_fast_winner != req_str(&fix.scalars, "expected.b_fast_winner")?
                || b_fast_spread != req_ratio(&fix.scalars, "expected.b_fast_spread")?
                || shift_invariant != req_bool(&fix.scalars, "expected.shift_invariant")?
                || unit_rescale_invariant
                    != req_bool(&fix.scalars, "expected.unit_rescale_invariant")?
            {
                return Err(MktRefusal::proof_failed(format!(
                    "{} cycle metamorphic mismatch vs expected",
                    fix.case_id
                )));
            }

            summary.insert("tie_cycle_h".to_string(), tie_cycle.canonical_string());
            summary.insert(
                "tie_delivered".to_string(),
                b_tie_bd.delivered_rate.amount.canonical_string(),
            );
            summary.insert(
                "b_fast_delivered".to_string(),
                b_fast_bd.delivered_rate.amount.canonical_string(),
            );
            summary.insert(
                "b_fast_delivered_cents".to_string(),
                b_fast_bd.delivered_money.cents.to_string(),
            );
            summary.insert("b_fast_winner".to_string(), b_fast_winner.to_string());
            summary.insert(
                "b_fast_spread".to_string(),
                b_fast_spread.canonical_string(),
            );
            summary.insert("shift_invariant".to_string(), shift_invariant.to_string());
            summary.insert(
                "unit_rescale_invariant".to_string(),
                unit_rescale_invariant.to_string(),
            );
        }
        "price_volume_ebitda" => {
            let unit_basis = MassUnitBasis::parse(req_str(&fix.scalars, "inputs.unit_basis")?)?;
            let currency = req_str(&fix.scalars, "inputs.currency")?;
            let base_vol =
                Quantity::new(req_ratio(&fix.scalars, "inputs.base_volume")?, unit_basis);
            let base_price = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.base_price")?,
                PriceBasisKind::RealizedPrice,
                unit_basis,
                currency,
            )?;
            let rep_vol = Quantity::new(
                req_ratio(&fix.scalars, "inputs.repriced_volume")?,
                unit_basis,
            );
            let rep_price = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.repriced_price")?,
                PriceBasisKind::RealizedPrice,
                unit_basis,
                currency,
            )?;
            let var_cost = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.var_cost")?,
                PriceBasisKind::VariableCost,
                unit_basis,
                currency,
            )?;
            let fixed = req_ratio(&fix.scalars, "inputs.fixed_cost")?;
            let step = req_ratio(&fix.scalars, "inputs.stranded_step")?;

            let r_base = ebitda(&base_vol, &base_price, &var_cost, fixed, MktRatio::zero())?;
            let r_no_step = ebitda(&rep_vol, &rep_price, &var_cost, fixed, MktRatio::zero())?;
            let r_with_step = ebitda(&rep_vol, &rep_price, &var_cost, fixed, step)?;
            let be_vol = breakeven_repriced_volume(&base_vol, &base_price, &rep_price, &var_cost)?;
            let no_step_delta_cents = r_no_step.money.cents - r_base.money.cents;
            let with_step_delta_cents = r_with_step.money.cents - r_base.money.cents;

            if r_base.exact_usd != req_ratio(&fix.scalars, "expected.base_ebitda")?
                || r_base.money.cents != req_i128(&fix.scalars, "expected.base_ebitda_cents")?
                || r_no_step.exact_usd != req_ratio(&fix.scalars, "expected.repriced_no_step")?
                || r_no_step.money.cents
                    != req_i128(&fix.scalars, "expected.repriced_no_step_cents")?
                || no_step_delta_cents
                    != req_i128(&fix.scalars, "expected.repriced_no_step_delta_cents")?
                || r_with_step.exact_usd != req_ratio(&fix.scalars, "expected.repriced_with_step")?
                || r_with_step.money.cents
                    != req_i128(&fix.scalars, "expected.repriced_with_step_cents")?
                || with_step_delta_cents
                    != req_i128(&fix.scalars, "expected.repriced_with_step_delta_cents")?
                || be_vol != req_ratio(&fix.scalars, "expected.breakeven_volume")?
            {
                return Err(MktRefusal::proof_failed(format!(
                    "{} EBITDA path mismatch vs expected",
                    fix.case_id
                )));
            }

            summary.insert(
                "base_ebitda".to_string(),
                r_base.exact_usd.canonical_string(),
            );
            summary.insert(
                "base_ebitda_cents".to_string(),
                r_base.money.cents.to_string(),
            );
            summary.insert(
                "repriced_no_step".to_string(),
                r_no_step.exact_usd.canonical_string(),
            );
            summary.insert(
                "repriced_no_step_cents".to_string(),
                r_no_step.money.cents.to_string(),
            );
            summary.insert(
                "repriced_no_step_delta_cents".to_string(),
                no_step_delta_cents.to_string(),
            );
            summary.insert(
                "repriced_with_step".to_string(),
                r_with_step.exact_usd.canonical_string(),
            );
            summary.insert(
                "repriced_with_step_cents".to_string(),
                r_with_step.money.cents.to_string(),
            );
            summary.insert(
                "repriced_with_step_delta_cents".to_string(),
                with_step_delta_cents.to_string(),
            );
            summary.insert("breakeven_volume".to_string(), be_vol.canonical_string());
        }
        "b5_input_swap_control" => {
            let unit_basis = MassUnitBasis::parse(req_str(&fix.scalars, "inputs.unit_basis")?)?;
            let currency = req_str(&fix.scalars, "inputs.currency")?;
            let a_del = req_ratio(&fix.scalars, "inputs.b5_ka01_a_gate")?.checked_add(
                req_ratio(&fix.scalars, "inputs.b5_ka01_a_miles")?
                    .checked_mul(req_ratio(&fix.scalars, "inputs.b5_ka01_a_rate_per_mile")?)?,
            )?;
            let b_del = req_ratio(&fix.scalars, "inputs.b5_ka01_b_gate")?.checked_add(
                req_ratio(&fix.scalars, "inputs.b5_ka01_b_miles")?
                    .checked_mul(req_ratio(&fix.scalars, "inputs.b5_ka01_b_rate_per_mile")?)?,
            )?;

            let b5_vol = Quantity::new(
                req_ratio(&fix.scalars, "inputs.b5_ka03_volume")?,
                unit_basis,
            );
            let b5_price = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.b5_ka03_price")?,
                PriceBasisKind::RealizedPrice,
                unit_basis,
                currency,
            )?;
            let b5_vc = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.b5_ka03_var_cost")?,
                PriceBasisKind::VariableCost,
                unit_basis,
                currency,
            )?;
            let b5_fixed = req_ratio(&fix.scalars, "inputs.b5_ka03_fixed")?;
            let b5_ebitda = ebitda(&b5_vol, &b5_price, &b5_vc, b5_fixed, MktRatio::zero())?;

            // Prove inputs-digest binding rejects both B5 table input swaps against the canonical
            // KA-AGG-01 and KA-AGG-03 fixtures (even where B prints $25.60/st!).
            let b5_ka01_payload = to_jcs_bytes(
                &serde_json::json!({
                    "a_delivered": a_del.canonical_string(),
                    "b_delivered": b_del.canonical_string(),
                    "source": "b5-mileage-table"
                }),
                VERIFY_BUDGET,
            )
            .map_err(|e| MktRefusal::proof_failed(format!("JCS error: {e}")))?;
            let b5_ka03_payload = to_jcs_bytes(
                &serde_json::json!({
                    "var_cost": b5_vc.amount.canonical_string(),
                    "base_ebitda": b5_ebitda.exact_usd.canonical_string(),
                    "source": "b5-15usd-table"
                }),
                VERIFY_BUDGET,
            )
            .map_err(|e| MktRefusal::proof_failed(format!("JCS error: {e}")))?;

            let ka01_ref_digest = peer_by_step
                .and_then(|m| m.get("ka-agg-01"))
                .map(|f| f.inputs_digest.clone())
                .unwrap_or_else(|| fix.inputs_digest.clone());
            let ka03_ref_digest = peer_by_step
                .and_then(|m| m.get("ka-agg-03"))
                .map(|f| f.inputs_digest.clone())
                .unwrap_or_else(|| fix.inputs_digest.clone());

            let err_ka01 = verify_inputs_digest_binding(&ka01_ref_digest, &b5_ka01_payload)
                .err()
                .ok_or_else(|| {
                    MktRefusal::proof_failed("B5 KA-AGG-01 input swap unexpectedly matched digest")
                })?;
            let err_ka03 = verify_inputs_digest_binding(&ka03_ref_digest, &b5_ka03_payload)
                .err()
                .ok_or_else(|| {
                    MktRefusal::proof_failed("B5 KA-AGG-03 input swap unexpectedly matched digest")
                })?;
            if err_ka01.code != err_ka03.code || err_ka01.exit_code != err_ka03.exit_code {
                return Err(MktRefusal::proof_failed(
                    "B5 swap refusals disagreed between KA-AGG-01 and KA-AGG-03",
                ));
            }

            if a_del != req_ratio(&fix.scalars, "expected.b5_ka01_a_delivered")?
                || b_del != req_ratio(&fix.scalars, "expected.b5_ka01_b_delivered")?
                || b5_ebitda.exact_usd != req_ratio(&fix.scalars, "expected.b5_ka03_base_ebitda")?
                || b5_ebitda.money.cents
                    != req_i128(&fix.scalars, "expected.b5_ka03_base_ebitda_cents")?
            {
                return Err(MktRefusal::proof_failed(format!(
                    "{} B5 swap values mismatch vs expected",
                    fix.case_id
                )));
            }
            let exp_ref_code = req_str(&fix.scalars, "expected.refusal_code")?;
            let exp_ref_exit = req_u8(&fix.scalars, "expected.refusal_exit")?;
            if err_ka01.code != exp_ref_code || err_ka01.exit_code != exp_ref_exit {
                return Err(MktRefusal::proof_failed(format!(
                    "{} refusal mismatch: fixture expected (`{exp_ref_code}`, exit {exp_ref_exit}), oracle produced {err_ka01}",
                    fix.case_id
                )));
            }

            summary.insert("b5_ka01_a_delivered".to_string(), a_del.canonical_string());
            summary.insert("b5_ka01_b_delivered".to_string(), b_del.canonical_string());
            summary.insert(
                "b5_ka03_base_ebitda".to_string(),
                b5_ebitda.exact_usd.canonical_string(),
            );
            summary.insert(
                "b5_ka03_base_ebitda_cents".to_string(),
                b5_ebitda.money.cents.to_string(),
            );
            observed_refusal = Some(err_ka01);
        }
        "ebitda_mutation_control" => {
            let unit_basis = MassUnitBasis::parse(req_str(&fix.scalars, "inputs.unit_basis")?)?;
            let mismatched_basis = MassUnitBasis::parse(req_str(
                &fix.scalars,
                "inputs.mismatched_volume_unit_basis",
            )?)?;
            let currency = req_str(&fix.scalars, "inputs.currency")?;
            let rep_vol = Quantity::new(
                req_ratio(&fix.scalars, "inputs.repriced_volume")?,
                unit_basis,
            );
            let rep_price = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.repriced_price")?,
                PriceBasisKind::RealizedPrice,
                unit_basis,
                currency,
            )?;
            let var_cost = UnitRate::new(
                req_ratio(&fix.scalars, "inputs.var_cost")?,
                PriceBasisKind::VariableCost,
                unit_basis,
                currency,
            )?;
            let fixed = req_ratio(&fix.scalars, "inputs.fixed_cost")?;
            let step = req_ratio(&fix.scalars, "inputs.stranded_step")?;

            // Control 1: dropping the stranded step on the with-step path diverges from expected.
            let with_step = ebitda(&rep_vol, &rep_price, &var_cost, fixed, step)?;
            let dropped_step = ebitda(&rep_vol, &rep_price, &var_cost, fixed, MktRatio::zero())?;
            let dropped_err = if dropped_step.exact_usd == with_step.exact_usd {
                return Err(MktRefusal::proof_failed(
                    "dropped stranded step unexpectedly equaled with-step EBITDA",
                ));
            } else {
                MktRefusal::proof_failed(format!(
                    "dropped stranded step yielded {} != with-step {}",
                    dropped_step.exact_usd, with_step.exact_usd
                ))
            };
            let exp_drop_code = req_str(&fix.scalars, "expected.dropped_step_refusal_code")?;
            let exp_drop_exit = req_u8(&fix.scalars, "expected.dropped_step_refusal_exit")?;
            if dropped_err.code != exp_drop_code || dropped_err.exit_code != exp_drop_exit {
                return Err(MktRefusal::proof_failed(format!(
                    "{} dropped-step refusal mismatch: expected (`{exp_drop_code}`, exit {exp_drop_exit}), got {dropped_err}",
                    fix.case_id
                )));
            }

            // Control 2: one-sided short-ton -> metric-tonne conversion on volume ONLY refuses REF-102.
            let one_sided_vol =
                Quantity::new(rep_vol.convert_to_metric_tonnes()?.amount, mismatched_basis);
            let unit_err = ebitda(&one_sided_vol, &rep_price, &var_cost, fixed, step)
                .err()
                .ok_or_else(|| {
                    MktRefusal::proof_failed("one-sided st -> t unit conversion was not refused")
                })?;
            let exp_unit_code = req_str(&fix.scalars, "expected.one_sided_unit_refusal_code")?;
            let exp_unit_exit = req_u8(&fix.scalars, "expected.one_sided_unit_refusal_exit")?;
            if unit_err.code != exp_unit_code || unit_err.exit_code != exp_unit_exit {
                return Err(MktRefusal::proof_failed(format!(
                    "{} one-sided unit refusal mismatch: expected (`{exp_unit_code}`, exit {exp_unit_exit}), got {unit_err}",
                    fix.case_id
                )));
            }

            summary.insert(
                "dropped_step_refusal".to_string(),
                format!("{}:exit={}", dropped_err.code, dropped_err.exit_code),
            );
            summary.insert(
                "one_sided_unit_refusal".to_string(),
                format!("{}:exit={}", unit_err.code, unit_err.exit_code),
            );
            observed_refusal = Some(unit_err);
        }
        other => {
            return Err(MktRefusal::proof_failed(format!(
                "unsupported fixture kind `{other}` in `{}`",
                fix.case_id
            )));
        }
    }

    let refusal_code = observed_refusal.as_ref().map(|r| r.code.clone());
    let refusal_exit = observed_refusal.as_ref().map(|r| r.exit_code);

    #[derive(Serialize)]
    struct CanonicalCaseOutput<'a> {
        case_id: &'a str,
        cut: &'a str,
        fixture_digest: &'a str,
        inputs_digest: &'a str,
        kind: &'a str,
        refusal_code: &'a Option<String>,
        refusal_exit: Option<u8>,
        step_id: &'a str,
        summary_fields: &'a BTreeMap<String, String>,
        synthetic: bool,
    }
    let payload = CanonicalCaseOutput {
        case_id: &fix.case_id,
        cut,
        fixture_digest: fix.raw_digest.as_str(),
        inputs_digest: fix.inputs_digest.as_str(),
        kind: &fix.kind,
        refusal_code: &refusal_code,
        refusal_exit,
        step_id: &fix.step_id,
        summary_fields: &summary,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| MktRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| MktRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(MktCaseResult {
        case_id: fix.case_id.clone(),
        step_id: fix.step_id.clone(),
        kind: fix.kind.clone(),
        cut: cut.to_string(),
        fixture_digest: fix.raw_digest.clone(),
        inputs_digest: fix.inputs_digest.clone(),
        refusal_code,
        refusal_exit,
        summary_fields: summary,
        canonical_output_json,
        output_digest,
    })
}

/// Summary of executing all registered `GATE-MKT-02` mutated controls together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutatedControlsResult {
    pub cut: String,
    pub control_step_ids: Vec<String>,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Run all 6 registered `GATE-MKT-02` mutated controls plus FOB-vs-delivered basis isolation check.
pub fn run_mutated_controls(
    by_step: &BTreeMap<String, MktFixture>,
    cut: &str,
) -> Result<MutatedControlsResult, MktRefusal> {
    let mut control_digests: BTreeMap<String, String> = BTreeMap::new();
    let mut control_step_ids = Vec::with_capacity(GATE_MKT_02_MUTATED_CONTROL_IDS.len());

    for &step_id in &GATE_MKT_02_MUTATED_CONTROL_IDS {
        let fix = by_step.get(step_id).ok_or_else(|| {
            MktRefusal::proof_failed(format!("missing mutated control fixture `{step_id}`"))
        })?;
        let res = run_case(fix, cut, Some(by_step))?;
        control_digests.insert(step_id.to_string(), res.output_digest.as_str().to_string());
        control_step_ids.push(step_id.to_string());
    }

    // Verify FOB gate and delivered cost basis IDs stay strictly distinct (`PX-AGG-07`).
    let fob = UnitRate::new(
        MktRatio::from_int(18),
        PriceBasisKind::FobGate,
        MassUnitBasis::PayableShortTon,
        "USD",
    )?;
    let del = delivered(
        &fob,
        MktRatio::from_int(120),
        MktRatio::new(7, 5)?,
        &Quantity::new(MktRatio::from_int(25), MassUnitBasis::PayableShortTon),
    )?;
    if fob.basis_id() == del.delivered_rate.basis_id() {
        return Err(MktRefusal::money_basis_or_ratio(
            "FOB gate and delivered cost shared a basis_id",
        ));
    }

    #[derive(Serialize)]
    struct CanonicalMutated<'a> {
        control_digests: &'a BTreeMap<String, String>,
        cut: &'a str,
        fob_vs_delivered_basis_distinct: bool,
        synthetic: bool,
    }
    let payload = CanonicalMutated {
        control_digests: &control_digests,
        cut,
        fob_vs_delivered_basis_distinct: true,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| MktRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| MktRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(MutatedControlsResult {
        cut: cut.to_string(),
        control_step_ids,
        canonical_output_json,
        output_digest,
    })
}

/// Verify that every refusal code/exit in `REGISTERED_MKT_REFUSALS` exists identically in
/// `registries/refusals.toml` (std-only parser).
pub fn verify_refusal_codes_against_registry_toml(refusals_toml: &str) -> Result<(), MktRefusal> {
    let mut found: BTreeMap<String, u8> = BTreeMap::new();
    let mut cur_code: Option<String> = None;
    let mut cur_exit: Option<u8> = None;

    let flush = |cur_code: &mut Option<String>,
                 cur_exit: &mut Option<u8>,
                 found: &mut BTreeMap<String, u8>|
     -> Result<(), MktRefusal> {
        if let Some(code) = cur_code.take() {
            let exit = cur_exit.take().ok_or_else(|| {
                MktRefusal::proof_failed(format!("refusal row `{code}` missing exit"))
            })?;
            if found.insert(code.clone(), exit).is_some() {
                return Err(MktRefusal::proof_failed(format!(
                    "duplicate refusal code `{code}` in refusals.toml"
                )));
            }
        }
        Ok(())
    };

    for raw_line in refusals_toml.lines() {
        let line = strip_comment_outside_quotes(raw_line).trim();
        if line == "[[refusals]]" {
            flush(&mut cur_code, &mut cur_exit, &mut found)?;
            continue;
        }
        if let Some(rest) = line.strip_prefix("code")
            && let Some(rhs) = rest.trim_start().strip_prefix('=')
        {
            cur_code = Some(parse_toml_string(rhs.trim())?);
        } else if let Some(rest) = line.strip_prefix("exit")
            && let Some(rhs) = rest.trim_start().strip_prefix('=')
        {
            let val = rhs.trim().parse::<u8>().map_err(|e| {
                MktRefusal::proof_failed(format!("invalid exit in refusals.toml: {e}"))
            })?;
            cur_exit = Some(val);
        }
    }
    flush(&mut cur_code, &mut cur_exit, &mut found)?;

    for &(code, expected_exit) in &REGISTERED_MKT_REFUSALS {
        let Some(&actual_exit) = found.get(code) else {
            return Err(MktRefusal::proof_failed(format!(
                "refusal code `{code}` is not registered in registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(MktRefusal::proof_failed(format!(
                "refusal code `{code}` exit mismatch vs registries/refusals.toml: expected {expected_exit}, got {actual_exit}"
            )));
        }
    }
    Ok(())
}

/// Check a submitted step-id list against the exact 8-fixture `GATE_MKT_02_STEP_IDS` roster.
pub fn validate_mkt_roster_completeness(submitted: &[&str]) -> Result<(), MktRefusal> {
    let mut seen = BTreeSet::new();
    for &step in submitted {
        if !seen.insert(step) {
            return Err(MktRefusal::proof_failed(format!(
                "duplicate step `{step}` in GATE-MKT-02 roster"
            )));
        }
    }
    if submitted != GATE_MKT_02_STEP_IDS {
        return Err(MktRefusal::proof_failed(
            "GATE-MKT-02 roster membership or order mismatch",
        ));
    }
    Ok(())
}

// ============================================================================
// 6. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_mkt_02_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_MKT_02_MUTATED_CONTROL_IDS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-MKT-02` (8 frozen fixtures).
pub fn gate_mkt_02_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_MKT_02_FIXTURES
        .iter()
        .map(|&(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateMkt02V1`.
///
/// Consumes only `bundle.inputs` (verifying all 8 pinned fixture digests) and the trust-root-
/// validated typed `argv` (`--mode deterministic --cut <cut>`), evaluates all 8 fixtures plus
/// `mutated-controls` from scratch, and returns 9 canonical `OutputDigest`s.
pub fn rerun_gate_mkt_02_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                mode = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            "--cut" => {
                cut = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_string(),
                });
            }
        }
    }
    if mode != Some("deterministic") {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {}", mode.unwrap_or("<missing>")),
        });
    }
    let cut_val = cut.ok_or_else(|| VerifyFailure::DisallowedArgument {
        arg: "--cut <missing>".to_string(),
    })?;

    let roster = load_pinned_roster().map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: format!("failed parsing pinned GATE-MKT-02 fixtures: {e}"),
    })?;
    let mut by_step = BTreeMap::new();
    for fix in &roster {
        let matched = inputs
            .iter()
            .any(|inp| inp.name == fix.step_id && inp.digest == fix.raw_digest);
        if !matched {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: fix.step_id.clone(),
                detail: format!(
                    "bundle pinned inputs missing or mismatched digest for `{}` (expected {})",
                    fix.step_id, fix.raw_digest
                ),
            });
        }
        by_step.insert(fix.step_id.clone(), fix.clone());
    }

    let mut outputs = Vec::with_capacity(GATE_MKT_02_STEP_IDS.len() + 1);
    for fix in &roster {
        let res = run_case(fix, cut_val, Some(&by_step)).map_err(|e| {
            VerifyFailure::RerunExecutionFailed {
                detail: format!("case `{}` failed: {e}", fix.case_id),
            }
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    let mut_res = run_mutated_controls(&by_step, cut_val).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: format!("mutated-controls step failed: {e}"),
        }
    })?;
    outputs.push(OutputDigest {
        name: "mutated-controls".to_string(),
        digest: mut_res.output_digest,
    });
    Ok(outputs)
}
