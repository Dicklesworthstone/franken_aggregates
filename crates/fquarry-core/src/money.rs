//! Checked ratios and prepared monetary amounts (BD-005, ADR-CORE-02).
//!
//! Rates stay exact until one explicit posting-boundary rounding. These are
//! local prepared amounts, never evidence of booking in franken_accounting.

use std::cmp::Ordering;
use std::fmt;

use fquarry_wire::exact::{ExactI128, ExactRatio as WireRatio, PosixNanos, gcd_u128};
use serde::{Deserialize, Serialize};

use crate::refusal::RefusalCode;

pub const FQUARRY_REF_104: &str = RefusalCode::Ref104.as_str();
pub const FQUARRY_REF_104_EXIT: u8 = 3;

/// Domain arithmetic errors are 104; malformed exact wire encodings remain 491.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoneyError {
    ZeroDenominator,
    Overflow,
    InvalidBasis(&'static str),
    IncompatibleBasis,
    QuantityBasisMismatch,
    UnknownRoundingPolicy,
    InvalidAllocation(&'static str),
}

impl MoneyError {
    pub const fn code(self) -> &'static str {
        FQUARRY_REF_104
    }

    pub const fn exit_code(self) -> u8 {
        FQUARRY_REF_104_EXIT
    }
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{FQUARRY_REF_104} (exit {FQUARRY_REF_104_EXIT}): ")?;
        match self {
            Self::ZeroDenominator => f.write_str("a denominator or divisor is zero"),
            Self::Overflow => f.write_str("exact arithmetic exceeds its integer representation"),
            Self::InvalidBasis(reason) | Self::InvalidAllocation(reason) => f.write_str(reason),
            Self::IncompatibleBasis => {
                f.write_str("money unit, price date, period or basis differs")
            }
            Self::QuantityBasisMismatch => f.write_str("the rate and quantity bases differ"),
            Self::UnknownRoundingPolicy => f.write_str("rounding policy is not registered"),
        }
    }
}

impl std::error::Error for MoneyError {}

/// Minimal exact unsigned 256-bit integer for overflow-free intermediate
/// rational reduction, minor-unit scaling, and allocation remainder comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct U256 {
    hi: u128,
    lo: u128,
}

impl U256 {
    const ZERO: Self = Self { hi: 0, lo: 0 };

    const fn from_u128(lo: u128) -> Self {
        Self { hi: 0, lo }
    }

    const fn is_zero(self) -> bool {
        self.hi == 0 && self.lo == 0
    }

    const fn to_u128(self) -> Option<u128> {
        if self.hi == 0 { Some(self.lo) } else { None }
    }

    fn mul_u128(a: u128, b: u128) -> Self {
        const MASK64: u128 = (1_u128 << 64) - 1;
        let a_lo = a & MASK64;
        let a_hi = a >> 64;
        let b_lo = b & MASK64;
        let b_hi = b >> 64;
        let p0 = a_lo * b_lo;
        let p1 = a_lo * b_hi;
        let p2 = a_hi * b_lo;
        let p3 = a_hi * b_hi;
        let mid = (p0 >> 64) + (p1 & MASK64) + (p2 & MASK64);
        let lo = (p0 & MASK64) | (mid << 64);
        let hi = p3 + (p1 >> 64) + (p2 >> 64) + (mid >> 64);
        Self { hi, lo }
    }

    fn checked_add(self, rhs: Self) -> Option<Self> {
        let (lo, carry) = self.lo.overflowing_add(rhs.lo);
        let hi = self
            .hi
            .checked_add(rhs.hi)?
            .checked_add(u128::from(carry))?;
        Some(Self { hi, lo })
    }

    fn sub(self, rhs: Self) -> Self {
        debug_assert!(self >= rhs);
        let (lo, borrow) = self.lo.overflowing_sub(rhs.lo);
        let hi = self.hi - rhs.hi - u128::from(borrow);
        Self { hi, lo }
    }

    fn div_rem_u128(self, d: u128) -> (Self, u128) {
        debug_assert!(d > 0);
        if self.hi == 0 {
            return (Self::from_u128(self.lo / d), self.lo % d);
        }
        let q_hi = self.hi / d;
        let mut rem = self.hi % d;
        let mut q_lo = 0_u128;
        for bit in (0..128).rev() {
            let carry = (self.lo >> bit) & 1;
            let msb = (rem >> 127) != 0;
            rem = (rem << 1) | carry;
            if msb || rem >= d {
                rem = rem.wrapping_sub(d);
                q_lo |= 1_u128 << bit;
            }
        }
        (Self { hi: q_hi, lo: q_lo }, rem)
    }

    fn gcd_with_u128(self, d: u128) -> u128 {
        if d == 0 {
            return 0;
        }
        let (_, rem) = self.div_rem_u128(d);
        gcd_u128(d, rem)
    }
}

/// Minimal exact signed 256-bit accumulator for key-order-independent `floor_sum`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I256 {
    mag: U256,
    neg: bool,
}

impl I256 {
    const ZERO: Self = Self {
        mag: U256::ZERO,
        neg: false,
    };

    const fn from_i128(v: i128) -> Self {
        Self {
            mag: U256::from_u128(v.unsigned_abs()),
            neg: v < 0,
        }
    }

    fn checked_add(self, rhs: Self) -> Option<Self> {
        if self.neg == rhs.neg {
            let mag = self.mag.checked_add(rhs.mag)?;
            Some(Self {
                mag,
                neg: self.neg && !mag.is_zero(),
            })
        } else if self.mag >= rhs.mag {
            let mag = self.mag.sub(rhs.mag);
            Some(Self {
                mag,
                neg: self.neg && !mag.is_zero(),
            })
        } else {
            let mag = rhs.mag.sub(self.mag);
            Some(Self {
                mag,
                neg: rhs.neg && !mag.is_zero(),
            })
        }
    }

    fn checked_sub(self, rhs: Self) -> Option<Self> {
        self.checked_add(Self {
            mag: rhs.mag,
            neg: !rhs.neg && !rhs.mag.is_zero(),
        })
    }
}

/// Canonical checked domain ratio, using BD-003's decimal-string wire codec.
///
/// Constructors reduce; deserialization rejects noncanonical input. Arithmetic
/// cross-cancels before multiplying and refuses any unrepresentable intermediate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExactRatio(WireRatio);

impl ExactRatio {
    pub fn new(num: i128, den: u128) -> Result<Self, MoneyError> {
        WireRatio::reduced(num, den)
            .map(Self)
            .map_err(|_| MoneyError::ZeroDenominator)
    }

    pub fn from_integer(value: i128) -> Self {
        Self(WireRatio::new_canonical(value, 1).expect("integer over one is canonical"))
    }

    pub const fn num(self) -> i128 {
        self.0.num()
    }

    pub const fn den(self) -> u128 {
        self.0.den()
    }

    pub const fn into_wire(self) -> WireRatio {
        self.0
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, MoneyError> {
        self.combine(rhs, false)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, MoneyError> {
        // Do not negate rhs first: MIN - MIN has the representable result zero.
        self.combine(rhs, true)
    }

    fn combine(self, rhs: Self, subtract: bool) -> Result<Self, MoneyError> {
        let common = gcd_u128(self.den(), rhs.den());
        let left_scale = rhs.den() / common;
        let right_scale = self.den() / common;
        let left = U256::mul_u128(self.num().unsigned_abs(), left_scale);
        let right = U256::mul_u128(rhs.num().unsigned_abs(), right_scale);
        let left_negative = self.num() < 0;
        let right_negative = (rhs.num() < 0) ^ subtract;
        let (magnitude, negative) = if left_negative == right_negative {
            (
                left.checked_add(right).ok_or(MoneyError::Overflow)?,
                left_negative,
            )
        } else if left >= right {
            (left.sub(right), left_negative)
        } else {
            (right.sub(left), right_negative)
        };
        if magnitude.is_zero() {
            return Ok(Self::from_integer(0));
        }
        // Reduce any common factor with `common` in 256-bit arithmetic BEFORE
        // narrowing back to i128/u128 so representable sums like
        // `i128::MAX/2 + (-i128::MAX/3) = i128::MAX/6` never spuriously overflow.
        let reduce = magnitude.gcd_with_u128(common);
        let (reduced_num, rem) = magnitude.div_rem_u128(reduce);
        debug_assert_eq!(rem, 0);
        let num_u128 = reduced_num.to_u128().ok_or(MoneyError::Overflow)?;
        let den = right_scale
            .checked_mul(rhs.den() / reduce)
            .ok_or(MoneyError::Overflow)?;
        Self::from_magnitude(num_u128, negative, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, MoneyError> {
        let left = self.num().unsigned_abs();
        let right = rhs.num().unsigned_abs();
        let cross_left = gcd_u128(left, rhs.den());
        let cross_right = gcd_u128(right, self.den());
        let magnitude = (left / cross_left)
            .checked_mul(right / cross_right)
            .ok_or(MoneyError::Overflow)?;
        let den = (self.den() / cross_right)
            .checked_mul(rhs.den() / cross_left)
            .ok_or(MoneyError::Overflow)?;
        Self::from_magnitude(magnitude, (self.num() < 0) ^ (rhs.num() < 0), den)
    }

    /// Multiply `self` by a nonnegative, already-coprime rational `num / den`
    /// where `num` or `den` may exceed `i128::MAX` or `u128::MAX` (e.g. `q + p`
    /// in moisture basis conversions). Cross-cancels in `U256` before checking
    /// `i128`/`u128` output limits so representable products never overflow.
    pub(crate) fn checked_mul_coprime_u128_sum(
        self,
        num_hi: u128,
        num_lo: u128,
        den_hi: u128,
        den_lo: u128,
    ) -> Result<Self, MoneyError> {
        let num = U256 {
            hi: num_hi,
            lo: num_lo,
        };
        let den = U256 {
            hi: den_hi,
            lo: den_lo,
        };
        if den.is_zero() {
            return Err(MoneyError::ZeroDenominator);
        }
        if num.is_zero() || self.num() == 0 {
            return Ok(Self::from_integer(0));
        }
        let left = self.num().unsigned_abs();
        let cross_left = den.gcd_with_u128(left);
        let cross_right = num.gcd_with_u128(self.den());
        let (r_num256, r_num_rem) = num.div_rem_u128(cross_right);
        let (r_den256, r_den_rem) = den.div_rem_u128(cross_left);
        debug_assert_eq!(r_num_rem, 0);
        debug_assert_eq!(r_den_rem, 0);
        let r_num = r_num256.to_u128().ok_or(MoneyError::Overflow)?;
        let r_den = r_den256.to_u128().ok_or(MoneyError::Overflow)?;
        let magnitude = (left / cross_left)
            .checked_mul(r_num)
            .ok_or(MoneyError::Overflow)?;
        let out_den = (self.den() / cross_right)
            .checked_mul(r_den)
            .ok_or(MoneyError::Overflow)?;
        Self::from_magnitude(magnitude, self.num() < 0, out_den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, MoneyError> {
        if rhs.num() == 0 {
            return Err(MoneyError::ZeroDenominator);
        }
        let left = self.num().unsigned_abs();
        let right = rhs.num().unsigned_abs();
        let cross_num = gcd_u128(left, right);
        let cross_den = gcd_u128(rhs.den(), self.den());
        let magnitude = (left / cross_num)
            .checked_mul(rhs.den() / cross_den)
            .ok_or(MoneyError::Overflow)?;
        let den = (self.den() / cross_den)
            .checked_mul(right / cross_num)
            .ok_or(MoneyError::Overflow)?;
        Self::from_magnitude(magnitude, (self.num() < 0) ^ (rhs.num() < 0), den)
    }

    pub fn checked_neg(self) -> Result<Self, MoneyError> {
        let num = self.num().checked_neg().ok_or(MoneyError::Overflow)?;
        Self::new(num, self.den())
    }

    /// Euclidean comparison cannot overflow, even for boundary numerators.
    pub fn checked_cmp(self, rhs: Self) -> Result<Ordering, MoneyError> {
        Ok(self.cmp(&rhs))
    }

    fn from_magnitude(magnitude: u128, negative: bool, den: u128) -> Result<Self, MoneyError> {
        if den == 0 {
            return Err(MoneyError::ZeroDenominator);
        }
        let common = gcd_u128(magnitude, den);
        let num = signed_magnitude(magnitude / common, negative)?;
        Self::new(num, den / common)
    }
}

impl From<WireRatio> for ExactRatio {
    fn from(value: WireRatio) -> Self {
        Self(value)
    }
}

impl From<ExactRatio> for WireRatio {
    fn from(value: ExactRatio) -> Self {
        value.0
    }
}

impl fmt::Display for ExactRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Ord for ExactRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        let left_negative = self.num() < 0;
        let right_negative = other.num() < 0;
        if left_negative != right_negative {
            return right_negative.cmp(&left_negative);
        }
        let absolute = compare_unsigned_ratios(
            self.num().unsigned_abs(),
            self.den(),
            other.num().unsigned_abs(),
            other.den(),
        );
        if left_negative {
            absolute.reverse()
        } else {
            absolute
        }
    }
}

impl PartialOrd for ExactRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn signed_magnitude(magnitude: u128, negative: bool) -> Result<i128, MoneyError> {
    if negative && magnitude == i128::MIN.unsigned_abs() {
        return Ok(i128::MIN);
    }
    let value = i128::try_from(magnitude).map_err(|_| MoneyError::Overflow)?;
    Ok(if negative { -value } else { value })
}

fn compare_unsigned_ratios(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut reverse = false;
    loop {
        let quotients = (a / b).cmp(&(c / d));
        let remainders = (a % b, c % d);
        let result = if quotients != Ordering::Equal {
            quotients
        } else if remainders.0 == 0 || remainders.1 == 0 {
            remainders.0.cmp(&remainders.1)
        } else {
            (a, b, c, d) = (b, remainders.0, d, remainders.1);
            reverse = !reverse;
            continue;
        };
        return if reverse { result.reverse() } else { result };
    }
}

fn validate_reference(value: &str, reason: &'static str) -> Result<(), MoneyError> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        Err(MoneyError::InvalidBasis(reason))
    } else {
        Ok(())
    }
}

/// A versioned FA unit reference; constructing one does not qualify its FA pin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FaUnitRef {
    id: String,
    version: String,
}

impl FaUnitRef {
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Result<Self, MoneyError> {
        let unit = Self {
            id: id.into(),
            version: version.into(),
        };
        validate_reference(&unit.id, "FA unit id is missing or malformed")?;
        validate_reference(&unit.version, "FA unit version is missing or malformed")?;
        Ok(unit)
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn version(&self) -> &str {
        &self.version
    }
}

impl<'de> Deserialize<'de> for FaUnitRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            id: String,
            version: String,
        }
        let fields = Fields::deserialize(deserializer)?;
        Self::new(fields.id, fields.version).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Currency(String);

impl Currency {
    pub fn new(code: impl Into<String>) -> Result<Self, MoneyError> {
        let code = code.into();
        if code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(MoneyError::InvalidBasis(
                "currency must name a three-letter uppercase code",
            ));
        }
        Ok(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Currency {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// Opaque reference to BD-004's complete registered quantity basis.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct QtyBasisId(String);

impl QtyBasisId {
    pub fn new(id: impl Into<String>) -> Result<Self, MoneyError> {
        let id = id.into();
        validate_reference(&id, "quantity basis reference is missing or malformed")?;
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for QtyBasisId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FreightResponsibility {
    FobPlant,
    Delivered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FreightAdjustment {
    Unadjusted,
    FreightSeparated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PricePerimeter {
    Reported,
    Organic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MixConvention {
    Observed,
    MatchedCohort,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RebateBasis {
    Gross,
    Net,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaxBasis {
    Exclusive,
    Inclusive,
}

/// All comparison axes are explicit; no default chooses FOB or a price perimeter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceBasis {
    pub freight: FreightResponsibility,
    pub freight_adjustment: FreightAdjustment,
    pub perimeter: PricePerimeter,
    pub mix: MixConvention,
    pub rebates: RebateBasis,
    pub tax: TaxBasis,
}

/// Policies admitted by ADR-CORE-02 and the §25.8 Texas known-answer case.
/// This arithmetic selection does not determine whether a tax rule applies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum RoundingPolicy {
    #[default]
    HalfEven,
    TexasHalfUp,
}

impl RoundingPolicy {
    pub const fn id(self) -> &'static str {
        match self {
            Self::HalfEven => "ADR-CORE-02/half-even",
            Self::TexasHalfUp => "KAT-AGG-01-TX/half-up",
        }
    }

    pub fn from_id(id: &str) -> Result<Self, MoneyError> {
        match id {
            "ADR-CORE-02/half-even" => Ok(Self::HalfEven),
            "KAT-AGG-01-TX/half-up" => Ok(Self::TexasHalfUp),
            _ => Err(MoneyError::UnknownRoundingPolicy),
        }
    }

    #[cfg(test)]
    fn round(self, value: ExactRatio) -> Result<i128, MoneyError> {
        self.round_scaled(value, 1)
    }

    fn round_scaled(self, amount: ExactRatio, scale: u128) -> Result<i128, MoneyError> {
        let scaled_mag = U256::mul_u128(amount.num().unsigned_abs(), scale);
        let den = amount.den();
        let (whole256, remainder) = scaled_mag.div_rem_u128(den);
        let whole = whole256.to_u128().ok_or(MoneyError::Overflow)?;
        // Comparing r with d-r avoids overflowing 2*r for a full u128 divisor.
        let half = remainder.cmp(&(den - remainder));
        let increment = half == Ordering::Greater
            || (half == Ordering::Equal && (self == Self::TexasHalfUp || whole % 2 == 1));
        let rounded = whole
            .checked_add(u128::from(increment))
            .ok_or(MoneyError::Overflow)?;
        signed_magnitude(rounded, amount.num() < 0)
    }
}

impl<'de> Deserialize<'de> for RoundingPolicy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match String::deserialize(deserializer)?.as_str() {
            "HalfEven" => Ok(Self::HalfEven),
            "TexasHalfUp" => Ok(Self::TexasHalfUp),
            _ => Err(serde::de::Error::custom(MoneyError::UnknownRoundingPolicy)),
        }
    }
}

/// Immutable money basis. Equality checks all G-MONEY-1 axes before arithmetic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MoneyBasis {
    unit: FaUnitRef,
    currency: Currency,
    decimal_places: u8,
    price_date: PosixNanos,
    period_basis: String,
    price: PriceBasis,
    rounding: RoundingPolicy,
}

impl MoneyBasis {
    pub fn new(
        unit: FaUnitRef,
        currency: Currency,
        decimal_places: u8,
        price_date: PosixNanos,
        period_basis: impl Into<String>,
        price: PriceBasis,
    ) -> Result<Self, MoneyError> {
        let period_basis = period_basis.into();
        validate_reference(&period_basis, "money period basis is missing or malformed")?;
        if decimal_places > 38 {
            return Err(MoneyError::InvalidBasis("minor-unit scale exceeds i128"));
        }
        Ok(Self {
            unit,
            currency,
            decimal_places,
            price_date,
            period_basis,
            price,
            rounding: RoundingPolicy::default(),
        })
    }

    pub fn with_rounding_policy(mut self, policy: RoundingPolicy) -> Self {
        self.rounding = policy;
        self
    }

    pub fn unit(&self) -> &FaUnitRef {
        &self.unit
    }

    pub fn currency(&self) -> &Currency {
        &self.currency
    }

    pub const fn decimal_places(&self) -> u8 {
        self.decimal_places
    }

    pub const fn price_date(&self) -> PosixNanos {
        self.price_date
    }

    pub fn period_basis(&self) -> &str {
        &self.period_basis
    }

    pub const fn price_basis(&self) -> PriceBasis {
        self.price
    }

    pub const fn rounding_policy(&self) -> RoundingPolicy {
        self.rounding
    }

    pub(crate) fn with_matched_mix(&self) -> Self {
        let mut matched = self.clone();
        matched.price.mix = MixConvention::MatchedCohort;
        matched
    }

    fn scale_u128(&self) -> u128 {
        // The constructor bounds the exponent to 38; 10^38 fits u128 and i128.
        10_u128.pow(u32::from(self.decimal_places))
    }

    fn ensure_same(&self, other: &Self) -> Result<(), MoneyError> {
        if self == other {
            Ok(())
        } else {
            Err(MoneyError::IncompatibleBasis)
        }
    }
}

impl<'de> Deserialize<'de> for MoneyBasis {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            unit: FaUnitRef,
            currency: Currency,
            decimal_places: u8,
            price_date: PosixNanos,
            period_basis: String,
            price: PriceBasis,
            rounding: RoundingPolicy,
        }
        let fields = Fields::deserialize(deserializer)?;
        Self::new(
            fields.unit,
            fields.currency,
            fields.decimal_places,
            fields.price_date,
            fields.period_basis,
            fields.price,
        )
        .map(|basis| basis.with_rounding_policy(fields.rounding))
        .map_err(serde::de::Error::custom)
    }
}

/// Prepared minor units on one fully specified basis, with no float constructor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Money {
    basis: MoneyBasis,
    minor_units: ExactI128,
}

impl Money {
    pub fn from_minor_units(basis: MoneyBasis, minor_units: i128) -> Self {
        Self {
            basis,
            minor_units: ExactI128(minor_units),
        }
    }

    pub fn basis(&self) -> &MoneyBasis {
        &self.basis
    }

    pub const fn minor_units(&self) -> i128 {
        self.minor_units.0
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, MoneyError> {
        self.basis.ensure_same(&rhs.basis)?;
        let amount = self
            .minor_units()
            .checked_add(rhs.minor_units())
            .ok_or(MoneyError::Overflow)?;
        Ok(Self::from_minor_units(self.basis.clone(), amount))
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, MoneyError> {
        self.basis.ensure_same(&rhs.basis)?;
        let amount = self
            .minor_units()
            .checked_sub(rhs.minor_units())
            .ok_or(MoneyError::Overflow)?;
        Ok(Self::from_minor_units(self.basis.clone(), amount))
    }
}

impl<'de> Deserialize<'de> for Money {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            basis: MoneyBasis,
            minor_units: ExactI128,
        }
        let fields = Fields::deserialize(deserializer)?;
        Ok(Self::from_minor_units(fields.basis, fields.minor_units.0))
    }
}

/// Exact major-currency amount. Sum these before calling `post`, not the rounded
/// line amounts, so split tickets cannot manufacture or lose a cent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExactMoney {
    basis: MoneyBasis,
    amount: ExactRatio,
}

impl ExactMoney {
    pub fn new(basis: MoneyBasis, amount: ExactRatio) -> Self {
        Self { basis, amount }
    }

    pub fn basis(&self) -> &MoneyBasis {
        &self.basis
    }

    pub const fn amount(&self) -> ExactRatio {
        self.amount
    }

    pub fn checked_add(&self, rhs: &Self) -> Result<Self, MoneyError> {
        self.basis.ensure_same(&rhs.basis)?;
        Ok(Self::new(
            self.basis.clone(),
            self.amount.checked_add(rhs.amount)?,
        ))
    }

    pub fn checked_sub(&self, rhs: &Self) -> Result<Self, MoneyError> {
        self.basis.ensure_same(&rhs.basis)?;
        Ok(Self::new(
            self.basis.clone(),
            self.amount.checked_sub(rhs.amount)?,
        ))
    }

    pub fn post(&self) -> Result<Posting, MoneyError> {
        let minor_units = self
            .basis
            .rounding
            .round_scaled(self.amount, self.basis.scale_u128())?;
        self.with_minor_units(minor_units)
    }

    fn with_minor_units(&self, minor_units: i128) -> Result<Posting, MoneyError> {
        let posted_major = ExactRatio::new(minor_units, self.basis.scale_u128())?;
        Ok(Posting {
            money: Money::from_minor_units(self.basis.clone(), minor_units),
            residual_major: self.amount.checked_sub(posted_major)?,
        })
    }
}

impl<'de> Deserialize<'de> for ExactMoney {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            basis: MoneyBasis,
            amount: ExactRatio,
        }
        let fields = Fields::deserialize(deserializer)?;
        Ok(Self::new(fields.basis, fields.amount))
    }
}

/// Prepared result plus the signed exact residual: input = money + residual.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Posting {
    pub money: Money,
    pub residual_major: ExactRatio,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnitRate {
    amount: ExactRatio,
    money_basis: MoneyBasis,
    quantity_basis: QtyBasisId,
}

impl UnitRate {
    pub fn new(amount: ExactRatio, money_basis: MoneyBasis, quantity_basis: QtyBasisId) -> Self {
        Self {
            amount,
            money_basis,
            quantity_basis,
        }
    }

    pub const fn amount(&self) -> ExactRatio {
        self.amount
    }

    pub fn money_basis(&self) -> &MoneyBasis {
        &self.money_basis
    }

    pub fn quantity_basis(&self) -> &QtyBasisId {
        &self.quantity_basis
    }

    pub fn charge(
        &self,
        quantity: ExactRatio,
        quantity_basis: &QtyBasisId,
    ) -> Result<ExactMoney, MoneyError> {
        if &self.quantity_basis != quantity_basis {
            return Err(MoneyError::QuantityBasisMismatch);
        }
        Ok(ExactMoney::new(
            self.money_basis.clone(),
            self.amount.checked_mul(quantity)?,
        ))
    }
}

impl<'de> Deserialize<'de> for UnitRate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            amount: ExactRatio,
            money_basis: MoneyBasis,
            quantity_basis: QtyBasisId,
        }
        let fields = Fields::deserialize(deserializer)?;
        Ok(Self::new(
            fields.amount,
            fields.money_basis,
            fields.quantity_basis,
        ))
    }
}

/// Separate gross legs are retained even when a consumer later computes margin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FreightSettlement {
    pub product_revenue: Posting,
    pub freight_billing: Posting,
    pub carrier_cost: Posting,
}

impl FreightSettlement {
    pub fn post(
        product_revenue: &ExactMoney,
        freight_billing: &ExactMoney,
        carrier_cost: &ExactMoney,
    ) -> Result<Self, MoneyError> {
        let basis = product_revenue.basis();
        for other in [freight_billing.basis(), carrier_cost.basis()] {
            basis.ensure_same(other)?;
        }
        Ok(Self {
            product_revenue: product_revenue.post()?,
            freight_billing: freight_billing.post()?,
            carrier_cost: carrier_cost.post()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllocationLine {
    pub key: String,
    pub amount: ExactMoney,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AllocationEntry {
    pub key: String,
    pub posting: Posting,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AllocatedPosting {
    pub total: Posting,
    pub entries: Vec<AllocationEntry>,
}

/// Round the exact total once, then assign residual cents by largest remainder.
/// Ties use the unique business key, independent of input ordering. Floor-based
/// remainders also conserve totals for refunds and mixtures of signed amounts.
pub fn allocate_posting(lines: &[AllocationLine]) -> Result<AllocatedPosting, MoneyError> {
    if lines.is_empty() {
        return Err(MoneyError::InvalidAllocation(
            "allocation needs at least one line",
        ));
    }
    let mut sorted: Vec<_> = lines.iter().collect();
    sorted.sort_by(|left, right| left.key.cmp(&right.key));
    if sorted.iter().any(|line| line.key.is_empty())
        || sorted.windows(2).any(|pair| pair[0].key == pair[1].key)
    {
        return Err(MoneyError::InvalidAllocation(
            "allocation keys must be nonempty and unique",
        ));
    }
    let basis = sorted[0].amount.basis();
    for line in &sorted {
        basis.ensure_same(line.amount.basis())?;
    }
    // Sum exact amounts using alternating-sign balancing so cancelling lines
    // near i128::MIN / i128::MAX do not spuriously overflow based on key order.
    let mut pos_lines: Vec<ExactRatio> = sorted
        .iter()
        .filter(|l| l.amount.amount().num() >= 0)
        .map(|l| l.amount.amount())
        .collect();
    let mut neg_lines: Vec<ExactRatio> = sorted
        .iter()
        .filter(|l| l.amount.amount().num() < 0)
        .map(|l| l.amount.amount())
        .collect();
    let mut exact_sum = ExactRatio::from_integer(0);
    while !pos_lines.is_empty() || !neg_lines.is_empty() {
        let next = if exact_sum.num() >= 0 && !neg_lines.is_empty() {
            neg_lines.pop().unwrap()
        } else if exact_sum.num() < 0 && !pos_lines.is_empty() {
            pos_lines.pop().unwrap()
        } else if let Some(v) = pos_lines.pop() {
            v
        } else {
            neg_lines.pop().unwrap()
        };
        exact_sum = exact_sum.checked_add(next)?;
    }
    let exact_total = ExactMoney::new(basis.clone(), exact_sum);
    let scale = basis.scale_u128();
    let mut floors = Vec::with_capacity(lines.len());
    // Store each line's nonnegative fractional remainder in [0, 1) as exact
    // unsigned `(rem, den)` so `den > i128::MAX` (e.g. `-1 / u128::MAX`) never overflows!
    let mut fractions: Vec<(u128, u128)> = Vec::with_capacity(lines.len());
    let mut floor_sum = I256::ZERO;
    for line in &sorted {
        let amt = line.amount.amount();
        let den = amt.den();
        let scaled_mag = U256::mul_u128(amt.num().unsigned_abs(), scale);
        let (whole256, rem) = scaled_mag.div_rem_u128(den);
        let mut whole = whole256.to_u128().ok_or(MoneyError::Overflow)?;
        let negative = amt.num() < 0;
        let frac = if rem == 0 {
            (0_u128, 1_u128)
        } else if negative {
            whole = whole.checked_add(1).ok_or(MoneyError::Overflow)?;
            (den - rem, den)
        } else {
            (rem, den)
        };
        let floor = signed_magnitude(whole, negative)?;
        floor_sum = floor_sum
            .checked_add(I256::from_i128(floor))
            .ok_or(MoneyError::Overflow)?;
        floors.push(floor);
        fractions.push(frac);
    }
    let total = exact_total.post()?;
    let rem_i256 = I256::from_i128(total.money.minor_units())
        .checked_sub(floor_sum)
        .ok_or(MoneyError::Overflow)?;
    if rem_i256.neg {
        return Err(MoneyError::InvalidAllocation(
            "negative allocation remainder",
        ));
    }
    let remaining = rem_i256
        .mag
        .to_u128()
        .and_then(|v| usize::try_from(v).ok())
        .ok_or(MoneyError::InvalidAllocation(
            "allocation remainder exceeds line count",
        ))?;
    if remaining > lines.len() {
        return Err(MoneyError::InvalidAllocation(
            "allocation remainder exceeds line count",
        ));
    }
    let mut order: Vec<_> = (0..lines.len()).collect();
    order.sort_by(|&left, &right| {
        let (lr, ld) = fractions[left];
        let (rr, rd) = fractions[right];
        U256::mul_u128(rr, ld)
            .cmp(&U256::mul_u128(lr, rd))
            .then_with(|| sorted[left].key.cmp(&sorted[right].key))
    });
    for index in order.into_iter().take(remaining) {
        floors[index] = floors[index].checked_add(1).ok_or(MoneyError::Overflow)?;
    }
    let entries = sorted
        .into_iter()
        .zip(floors)
        .map(|(line, amount)| {
            Ok(AllocationEntry {
                key: line.key.clone(),
                posting: line.amount.with_minor_units(amount)?,
            })
        })
        .collect::<Result<_, MoneyError>>()?;
    Ok(AllocatedPosting { total, entries })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn r(num: i128, den: u128) -> ExactRatio {
        ExactRatio::new(num, den).unwrap()
    }

    fn basis() -> MoneyBasis {
        MoneyBasis::new(
            FaUnitRef::new("synthetic/USD", "v1").unwrap(),
            Currency::new("USD").unwrap(),
            2,
            PosixNanos(0),
            "synthetic-period-1",
            PriceBasis {
                freight: FreightResponsibility::FobPlant,
                freight_adjustment: FreightAdjustment::FreightSeparated,
                perimeter: PricePerimeter::Reported,
                mix: MixConvention::Observed,
                rebates: RebateBasis::Net,
                tax: TaxBasis::Exclusive,
            },
        )
        .unwrap()
    }

    fn exact(num: i128, den: u128) -> ExactMoney {
        ExactMoney::new(basis(), r(num, den))
    }

    fn allocation_line(key: &str, num: i128, den: u128) -> AllocationLine {
        AllocationLine {
            key: key.to_owned(),
            amount: exact(num, den),
        }
    }

    #[test]
    fn kat_agg_04_exact_and_literal_chains() {
        // DERIVATION (§25.8): 49,560 - 50,500 = -940 st. Exact depletion
        // 22,000/1,653 USD/st gives -20,680,000/1,653 USD. Once rounded:
        // -1,251,059 cents, residual +527/165,300 USD. Early-rounded 13.309
        // gives -12,510.46 USD exactly, a 13-cent discrepancy.
        let quantity_basis = QtyBasisId::new("synthetic/short-ton/oven-dry/stock").unwrap();
        let rate = UnitRate::new(r(22_000, 1_653), basis(), quantity_basis.clone());
        let quantity = ExactRatio::from_integer(49_560 - 50_500);
        let amount = rate.charge(quantity, &quantity_basis).unwrap();
        assert_eq!(amount.amount(), r(-20_680_000, 1_653));
        let posting = amount.post().unwrap();
        assert_eq!(posting.money.minor_units(), -1_251_059);
        assert_eq!(posting.residual_major, r(527, 165_300));
        let literal = UnitRate::new(r(13_309, 1_000), basis(), quantity_basis.clone())
            .charge(quantity, &quantity_basis)
            .unwrap()
            .post()
            .unwrap();
        assert_eq!(literal.money.minor_units(), -1_251_046);
        assert_eq!(literal.residual_major, r(0, 1));
        assert_eq!(
            literal
                .money
                .checked_sub(&posting.money)
                .unwrap()
                .minor_units(),
            13
        );
        assert_ne!(
            posting.money.minor_units(),
            -1_251_058,
            "truncation is not rounding"
        );
        let texas = ExactMoney::new(
            basis().with_rounding_policy(RoundingPolicy::TexasHalfUp),
            amount.amount(),
        );
        assert_eq!(texas.post().unwrap().money.minor_units(), -1_251_059);
    }

    #[test]
    fn exact_ratio_boundaries_and_wire_round_trip() {
        assert_eq!(r(i128::MIN, 2), r(-(1_i128 << 126), 1));
        assert_eq!(r(i128::MIN, 1_u128 << 127), r(-1, 1));
        assert_eq!(r(0, u128::MAX), r(0, 1));
        assert_eq!(r(1, u128::MAX).den(), u128::MAX);
        for ratio in [
            r(i128::MIN, 1),
            r(i128::MIN, 3),
            r(i128::MAX, 1),
            r(1, u128::MAX),
            r(0, 1),
        ] {
            let encoded = serde_json::to_string(&ratio).unwrap();
            assert_eq!(serde_json::from_str::<ExactRatio>(&encoded).unwrap(), ratio);
            let wire = ratio.into_wire();
            assert_eq!(ExactRatio::from(wire), ratio);
            assert!(encoded.contains(&format!("\"num\":\"{}\"", ratio.num())));
            assert!(encoded.contains(&format!("\"den\":\"{}\"", ratio.den())));
        }
        let money = Money::from_minor_units(basis(), i128::MIN);
        let encoded = serde_json::to_value(money).unwrap();
        assert_eq!(encoded["minor_units"], i128::MIN.to_string());
    }

    #[test]
    fn domain_reduces_but_wire_refuses_noncanonical_ratios() {
        assert_eq!(r(2, 4), r(1, 2));
        for json in [
            r#"{"num":"2","den":"4"}"#,
            r#"{"num":"0","den":"2"}"#,
            r#"{"num":1,"den":"1"}"#,
            r#"{"num":"-0","den":"1"}"#,
        ] {
            assert!(serde_json::from_str::<ExactRatio>(json).is_err());
        }
        let error = serde_json::from_str::<ExactRatio>(r#"{"num":"2","den":"4"}"#).unwrap_err();
        assert!(error.to_string().contains("FQUARRY-REF-491"));
    }

    #[test]
    fn durable_money_and_rate_round_trips_revalidate_their_bases() {
        fn round_trip<T>(value: T)
        where
            T: Serialize + for<'de> Deserialize<'de> + PartialEq + fmt::Debug,
        {
            let json = serde_json::to_string(&value).unwrap();
            assert_eq!(serde_json::from_str::<T>(&json).unwrap(), value);
        }
        round_trip(basis());
        round_trip(basis().with_rounding_policy(RoundingPolicy::TexasHalfUp));
        round_trip(Money::from_minor_units(basis(), i128::MIN));
        round_trip(exact(-20_680_000, 1653));
        round_trip(UnitRate::new(
            r(22_000, 1653),
            basis(),
            QtyBasisId::new("short-ton/dry/stock").unwrap(),
        ));
        for (pointer, replacement) in [
            ("/unit/id", serde_json::json!("")),
            ("/unit/version", serde_json::json!("")),
            ("/currency", serde_json::json!("usd")),
            ("/decimal_places", serde_json::json!(39)),
            ("/price_date", serde_json::json!("-0")),
            ("/period_basis", serde_json::json!("")),
            ("/price/freight", serde_json::json!("Unknown")),
            ("/rounding", serde_json::json!("Truncate")),
        ] {
            let mut value = serde_json::to_value(basis()).unwrap();
            *value.pointer_mut(pointer).unwrap() = replacement;
            assert!(
                serde_json::from_value::<MoneyBasis>(value).is_err(),
                "{pointer}"
            );
        }
        let mut money = serde_json::to_value(Money::from_minor_units(basis(), 42)).unwrap();
        money["minor_units"] = serde_json::json!(42);
        assert!(serde_json::from_value::<Money>(money).is_err());
        let mut amount = serde_json::to_value(exact(1, 2)).unwrap();
        amount["amount"] = serde_json::json!({"num": "2", "den": "4"});
        assert!(serde_json::from_value::<ExactMoney>(amount).is_err());
        let mut rate = serde_json::to_value(UnitRate::new(
            r(1, 2),
            basis(),
            QtyBasisId::new("quantity-v1").unwrap(),
        ))
        .unwrap();
        rate["quantity_basis"] = serde_json::json!("");
        assert!(serde_json::from_value::<UnitRate>(rate).is_err());
        let mut unknown = serde_json::to_value(basis()).unwrap();
        unknown["unrecognized"] = serde_json::json!(true);
        assert!(serde_json::from_value::<MoneyBasis>(unknown).is_err());
    }

    #[test]
    fn ratio_zero_denominator_refuses_104() {
        let error = ExactRatio::new(0, 0).unwrap_err();
        assert_eq!(error, MoneyError::ZeroDenominator);
        assert_eq!(error.code(), "FQUARRY-REF-104");
        assert_eq!(error.exit_code(), 3);
        assert_eq!(r(1, 2).checked_div(r(0, 1)), Err(error));
    }

    #[test]
    fn ratio_overflow_is_a_refusal_never_wraparound() {
        let min = r(i128::MIN, 1);
        let max = r(i128::MAX, 1);
        for result in [
            max.checked_add(r(1, 1)),
            min.checked_sub(r(1, 1)),
            max.checked_mul(r(2, 1)),
            min.checked_div(r(-1, 1)),
            min.checked_neg(),
            r(1, u128::MAX).checked_mul(r(1, 2)),
        ] {
            let error = result.unwrap_err();
            assert_eq!(error, MoneyError::Overflow);
            assert_eq!(error.exit_code(), 3);
        }
        assert_eq!(min.checked_sub(min).unwrap(), r(0, 1));
        assert_eq!(min.checked_div(min).unwrap(), r(1, 1));
        assert_eq!(r(-1, 1).checked_div(min).unwrap(), r(1, 1_u128 << 127));
    }

    #[test]
    fn cancellation_precedes_products_and_denominator_growth() {
        assert_eq!(
            r(i128::MAX, u128::MAX)
                .checked_mul(r(1, i128::MAX as u128))
                .unwrap(),
            r(1, u128::MAX)
        );
        assert_eq!(
            r(1, u128::MAX).checked_div(r(1, u128::MAX)).unwrap(),
            r(1, 1)
        );
        assert_eq!(
            r(i128::MAX, 2).checked_add(r(i128::MAX, 2)).unwrap(),
            r(i128::MAX, 1)
        );
        assert_eq!(
            r(1, u128::MAX).checked_add(r(1, u128::MAX)).unwrap(),
            r(2, u128::MAX)
        );
    }

    #[test]
    fn comparison_handles_large_denominators_without_cross_product_overflow() {
        assert_eq!(
            r(i128::MIN, 1).checked_cmp(r(i128::MAX, 1)).unwrap(),
            Ordering::Less
        );
        assert!(r(1, u128::MAX) > r(0, 1));
        assert!(r(1, u128::MAX) < r(1, i128::MAX as u128));
        assert!(r(-1, u128::MAX) > r(-1, i128::MAX as u128));
        assert!(r(i128::MAX, u128::MAX) < r(1, 2));
        assert_eq!(r(2, 6).checked_cmp(r(1, 3)).unwrap(), Ordering::Equal);
    }

    #[test]
    fn small_ratio_arithmetic_matches_unreduced_integer_reference() {
        // Exhaustive small-domain reference uses unreduced cross-products of
        // the ORIGINAL inputs, independently of candidate reduction/arithmetic.
        for a in -9_i128..=9 {
            for b in 1_i128..=8 {
                for c in -9_i128..=9 {
                    for d in 1_i128..=8 {
                        let left = r(a, b as u128);
                        let right = r(c, d as u128);
                        for (actual, numerator, denominator) in [
                            (left.checked_add(right).unwrap(), a * d + c * b, b * d),
                            (left.checked_sub(right).unwrap(), a * d - c * b, b * d),
                            (left.checked_mul(right).unwrap(), a * c, b * d),
                        ] {
                            assert_eq!(
                                actual.num() * denominator,
                                numerator * actual.den() as i128
                            );
                        }
                        if c != 0 {
                            let actual = left.checked_div(right).unwrap();
                            assert_eq!(actual.num() * b * c, a * d * actual.den() as i128);
                        }
                        assert_eq!(left.cmp(&right), (a * d).cmp(&(c * b)));
                        assert_eq!(left.checked_neg().unwrap(), r(-a, b as u128));
                    }
                }
            }
        }
    }

    #[test]
    fn rounding_known_answers_include_positive_and_negative_authority_ties() {
        // DERIVATION: 20.625 has 2062.5 cents; 20.635 has 2063.5 cents.
        for (num, den, half_even, half_up) in [
            (165, 8, 2062, 2063),
            (4127, 200, 2064, 2064),
            (-165, 8, -2062, -2063),
            (-4127, 200, -2064, -2064),
        ] {
            for (policy, expected) in [
                (RoundingPolicy::HalfEven, half_even),
                (RoundingPolicy::TexasHalfUp, half_up),
            ] {
                let amount = ExactMoney::new(basis().with_rounding_policy(policy), r(num, den));
                let posted = amount.post().unwrap();
                assert_eq!(posted.money.minor_units(), expected);
                assert_eq!(
                    r(expected, 100).checked_add(posted.residual_major).unwrap(),
                    r(num, den)
                );
                assert_eq!(RoundingPolicy::from_id(policy.id()).unwrap(), policy);
            }
        }
        assert_eq!(basis().rounding_policy(), RoundingPolicy::HalfEven);
        assert_eq!(
            RoundingPolicy::from_id("truncate"),
            Err(MoneyError::UnknownRoundingPolicy)
        );
        assert_eq!(
            RoundingPolicy::HalfEven.round(r(i128::MIN, 1)).unwrap(),
            i128::MIN
        );
        assert_eq!(RoundingPolicy::HalfEven.round(r(1, u128::MAX)).unwrap(), 0);
        assert_eq!(
            RoundingPolicy::HalfEven
                .round(r(i128::MAX, u128::MAX))
                .unwrap(),
            0
        );
    }

    #[test]
    fn basis_constructors_require_explicit_valid_identifiers_and_scale() {
        assert!(FaUnitRef::new("", "v1").is_err());
        assert!(FaUnitRef::new("USD", " ").is_err());
        assert!(Currency::new("usd").is_err());
        assert!(Currency::new("US").is_err());
        assert!(QtyBasisId::new(" ").is_err());
        for (scale, period) in [(39, "period"), (2, "")] {
            assert!(
                MoneyBasis::new(
                    FaUnitRef::new("USD", "v1").unwrap(),
                    Currency::new("USD").unwrap(),
                    scale,
                    PosixNanos(0),
                    period,
                    basis().price_basis(),
                )
                .is_err()
            );
        }
        let basis = basis();
        assert_eq!(basis.unit().id(), "synthetic/USD");
        assert_eq!(basis.unit().version(), "v1");
        assert_eq!(basis.currency().as_str(), "USD");
        assert_eq!(basis.decimal_places(), 2);
        assert_eq!(basis.price_date(), PosixNanos(0));
        assert_eq!(basis.period_basis(), "synthetic-period-1");
    }

    #[test]
    fn money_add_and_sub_preserve_minor_units_and_refuse_overflow() {
        let left = Money::from_minor_units(basis(), 400);
        let right = Money::from_minor_units(basis(), -125);
        assert_eq!(left.checked_add(&right).unwrap().minor_units(), 275);
        assert_eq!(left.checked_sub(&right).unwrap().minor_units(), 525);
        let max = Money::from_minor_units(basis(), i128::MAX);
        let one = Money::from_minor_units(basis(), 1);
        assert_eq!(max.checked_add(&one), Err(MoneyError::Overflow));
        let min = Money::from_minor_units(basis(), i128::MIN);
        assert_eq!(min.checked_sub(&one), Err(MoneyError::Overflow));
        assert_eq!(exact(i128::MAX, 1).post(), Err(MoneyError::Overflow));
        assert_eq!(
            exact(5, 3).checked_sub(&exact(2, 3)).unwrap().amount(),
            r(1, 1)
        );
    }

    #[test]
    fn mixed_currency_sum_refuses_104_before_rounding() {
        let mut euro = basis();
        euro.currency = Currency::new("EUR").unwrap();
        let error = Money::from_minor_units(basis(), 1)
            .checked_add(&Money::from_minor_units(euro.clone(), 1))
            .unwrap_err();
        assert_eq!(error.code(), "FQUARRY-REF-104");
        assert_eq!(error.exit_code(), 3);
        assert_eq!(
            exact(1, 200).checked_add(&ExactMoney::new(euro, r(1, 200))),
            Err(error)
        );
    }

    #[test]
    fn all_money_basis_axes_must_match_before_summing() {
        let original = basis();
        let mut variants = Vec::new();
        let mut changed = original.clone();
        changed.unit.id = "other-unit".into();
        variants.push(changed);
        let mut changed = original.clone();
        changed.unit.version = "v2".into();
        variants.push(changed);
        let mut changed = original.clone();
        changed.decimal_places = 3;
        variants.push(changed);
        let mut changed = original.clone();
        changed.price_date = PosixNanos(1);
        variants.push(changed);
        let mut changed = original.clone();
        changed.period_basis = "other-period".into();
        variants.push(changed);
        let mut changed = original.clone();
        changed.price.freight = FreightResponsibility::Delivered;
        variants.push(changed);
        let mut changed = original.clone();
        changed.price.freight_adjustment = FreightAdjustment::Unadjusted;
        variants.push(changed);
        let mut changed = original.clone();
        changed.price.perimeter = PricePerimeter::Organic;
        variants.push(changed);
        let mut changed = original.clone();
        changed.price.mix = MixConvention::MatchedCohort;
        variants.push(changed);
        let mut changed = original.clone();
        changed.price.rebates = RebateBasis::Gross;
        variants.push(changed);
        let mut changed = original.clone();
        changed.price.tax = TaxBasis::Inclusive;
        variants.push(changed);
        variants.push(original.with_rounding_policy(RoundingPolicy::TexasHalfUp));
        for changed in variants {
            let money = Money::from_minor_units(changed.clone(), 1);
            assert_eq!(
                Money::from_minor_units(basis(), 1).checked_add(&money),
                Err(MoneyError::IncompatibleBasis)
            );
            assert_eq!(
                Money::from_minor_units(basis(), 1).checked_sub(&money),
                Err(MoneyError::IncompatibleBasis)
            );
            assert_eq!(
                exact(1, 200).checked_add(&ExactMoney::new(changed, r(1, 200))),
                Err(MoneyError::IncompatibleBasis)
            );
        }
    }

    #[test]
    fn rates_refuse_a_different_quantity_basis() {
        let unit = QtyBasisId::new("short-ton/wet/shipped-external").unwrap();
        let rate = UnitRate::new(r(9, 2), basis(), unit.clone());
        assert_eq!(rate.amount(), r(9, 2));
        assert_eq!(rate.money_basis(), &basis());
        assert_eq!(rate.quantity_basis().as_str(), unit.as_str());
        assert_eq!(rate.charge(r(3, 1), &unit).unwrap().amount(), r(27, 2));
        let other = QtyBasisId::new("metric-tonne/dry/shipped-external").unwrap();
        assert_eq!(
            rate.charge(r(3, 1), &other),
            Err(MoneyError::QuantityBasisMismatch)
        );
    }

    #[test]
    fn rounding_happens_once_on_the_exact_sum() {
        // Two half-cent lines individually round to zero; together they owe 1 cent.
        let half_cent = exact(1, 200);
        assert_eq!(half_cent.post().unwrap().money.minor_units(), 0);
        assert_eq!(
            half_cent
                .checked_add(&half_cent)
                .unwrap()
                .post()
                .unwrap()
                .money
                .minor_units(),
            1
        );
        let allocation =
            allocate_posting(&[allocation_line("b", 1, 200), allocation_line("a", 1, 200)])
                .unwrap();
        assert_eq!(allocation.total.money.minor_units(), 1);
        assert_eq!(allocation.entries[0].key, "a");
        assert_eq!(allocation.entries[0].posting.money.minor_units(), 1);
        assert_eq!(allocation.entries[1].posting.money.minor_units(), 0);
    }

    #[test]
    fn allocation_known_answers_and_signed_remainders() {
        for (sign, expected) in [(1, [34, 33, 33]), (-1, [-33, -33, -34])] {
            let lines: Vec<_> = ["c", "b", "a"]
                .into_iter()
                .map(|key| allocation_line(key, sign, 3))
                .collect();
            let allocated = allocate_posting(&lines).unwrap();
            assert_eq!(allocated.total.money.minor_units(), sign * 100);
            for (entry, expected) in allocated.entries.iter().zip(expected) {
                assert_eq!(entry.posting.money.minor_units(), expected);
            }
        }
        let mixed = allocate_posting(&[
            allocation_line("a", -9, 1000),
            allocation_line("b", 11, 1000),
        ])
        .unwrap();
        assert_eq!(mixed.total.money.minor_units(), 0);
        assert_eq!(mixed.entries[0].posting.money.minor_units(), -1);
        assert_eq!(mixed.entries[1].posting.money.minor_units(), 1);
        assert_eq!(mixed.total.residual_major, r(1, 500));
    }

    #[test]
    fn allocation_conserves_once_rounded_total_for_one_to_sixty_four_splits() {
        for sign in [-1_i128, 1] {
            for count in 1_u128..=64 {
                // DERIVATION: +/-$1.111 posts as +/-111 cents at every split size.
                let mut lines: Vec<_> = (0..count)
                    .map(|i| AllocationLine {
                        key: format!("line-{i:02}"),
                        amount: exact(sign * 1111, 1000 * count),
                    })
                    .collect();
                let forward = allocate_posting(&lines).unwrap();
                assert_eq!(forward.total.money.minor_units(), sign * 111);
                let total: i128 = forward
                    .entries
                    .iter()
                    .map(|x| x.posting.money.minor_units())
                    .sum();
                assert_eq!(total, sign * 111);
                let residual = forward
                    .entries
                    .iter()
                    .try_fold(r(0, 1), |sum, entry| {
                        sum.checked_add(entry.posting.residual_major)
                    })
                    .unwrap();
                assert_eq!(residual, r(sign, 1000));
                lines.reverse();
                assert_eq!(allocate_posting(&lines).unwrap(), forward);
            }
        }
    }

    #[test]
    fn invalid_allocations_and_mixed_basis_refuse() {
        assert!(allocate_posting(&[]).is_err());
        assert!(allocate_posting(&[allocation_line("", 1, 1)]).is_err());
        assert!(
            allocate_posting(&[allocation_line("a", 1, 1), allocation_line("a", 2, 1)]).is_err()
        );
        let mut other = allocation_line("b", 1, 1);
        other.amount.basis.period_basis = "another-period".into();
        assert_eq!(
            allocate_posting(&[allocation_line("a", 1, 1), other]),
            Err(MoneyError::IncompatibleBasis)
        );
    }

    #[test]
    fn freight_keeps_product_bill_and_carrier_cost_as_three_gross_legs() {
        // One synthetic 25-st load: 25*$18 product, 25*$6 billed freight,
        // 25*$5 carrier cost. No 475-dollar net replaces the gross 450/150/125.
        let settlement =
            FreightSettlement::post(&exact(450, 1), &exact(150, 1), &exact(125, 1)).unwrap();
        assert_eq!(settlement.product_revenue.money.minor_units(), 45_000);
        assert_eq!(settlement.freight_billing.money.minor_units(), 15_000);
        assert_eq!(settlement.carrier_cost.money.minor_units(), 12_500);
        let mut incompatible = exact(125, 1);
        incompatible.basis.currency = Currency::new("EUR").unwrap();
        assert_eq!(
            FreightSettlement::post(&exact(450, 1), &exact(150, 1), &incompatible),
            Err(MoneyError::IncompatibleBasis)
        );
        // Regression (BD-005 review #5): legs under different rounding policies or
        // price-basis axes must refuse IncompatibleBasis.
        let mut diff_rounding = exact(125, 1);
        diff_rounding.basis = diff_rounding
            .basis
            .with_rounding_policy(RoundingPolicy::TexasHalfUp);
        assert_eq!(
            FreightSettlement::post(&exact(450, 1), &exact(150, 1), &diff_rounding),
            Err(MoneyError::IncompatibleBasis)
        );
        let mut diff_tax = exact(125, 1);
        diff_tax.basis.price.tax = TaxBasis::Inclusive;
        assert_eq!(
            FreightSettlement::post(&exact(450, 1), &exact(150, 1), &diff_tax),
            Err(MoneyError::IncompatibleBasis)
        );
    }

    #[test]
    fn bd005_review_exact_ratio_combine_dp38_post_and_allocation_extremes() {
        // Regression #1: i128::MAX/2 + (-i128::MAX/3) = i128::MAX/6 without intermediate overflow.
        let sum = r(i128::MAX, 2).checked_add(r(-i128::MAX, 3)).unwrap();
        assert_eq!(sum, r(i128::MAX, 6));

        // Regression #2a: 2/3 at admitted decimal_places=38 posts cleanly without scaling overflow!
        let dp38 = MoneyBasis::new(
            FaUnitRef::new("synthetic/USD", "v1").unwrap(),
            Currency::new("USD").unwrap(),
            38,
            PosixNanos(0),
            "synthetic-dp38",
            basis().price,
        )
        .unwrap();
        let two_thirds = ExactMoney::new(dp38, r(2, 3)).post().unwrap();
        assert_eq!(
            two_thirds.money.minor_units(),
            66_666_666_666_666_666_666_666_666_666_666_666_667_i128
        );
        assert_eq!(
            two_thirds.residual_major,
            r(-1, 300_000_000_000_000_000_000_000_000_000_000_000_000_u128)
        );

        // Regression #2b: coprime KAT-denominator 1653 amount whose minor units
        // fit i128 even though `num * 100 > i128::MAX`. Expected values derived
        // independently via exact rational arithmetic (ADR-VERIFY-04).
        let big_kat = ExactMoney::new(basis(), r(i128::MAX / 2 - 1, 1_653))
            .post()
            .unwrap();
        assert_eq!(
            big_kat.money.minor_units(),
            5_146_436_281_320_908_400_837_486_500_782_943_307_i128
        );
        assert_eq!(big_kat.residual_major, r(-271, 165_300));

        // Regression #3: negative line `-1 / u128::MAX` in allocate_posting (den > i128::MAX).
        let alloc_huge_den = allocate_posting(&[
            allocation_line("a", -1, u128::MAX),
            allocation_line("b", 1, u128::MAX),
        ])
        .unwrap();
        assert_eq!(alloc_huge_den.total.money.minor_units(), 0);
        assert_eq!(alloc_huge_den.entries[0].posting.money.minor_units(), 0);
        assert_eq!(alloc_huge_den.entries[1].posting.money.minor_units(), 0);

        // Regression #4: cancelling lines whose partial sum exceeds i128::MIN
        // (`3 * (-2^126) = -3 * 2^126 < i128::MIN`, cancelling with `2 * (+2^126)`)
        // succeed regardless of key ordering!
        let dp0 = MoneyBasis::new(
            FaUnitRef::new("synthetic/USD", "v1").unwrap(),
            Currency::new("USD").unwrap(),
            0,
            PosixNanos(0),
            "synthetic-dp0",
            basis().price,
        )
        .unwrap();
        let half_min = -(1_i128 << 126);
        let mk = |k: &str, v: i128| AllocationLine {
            key: k.to_owned(),
            amount: ExactMoney::new(dp0.clone(), ExactRatio::from_integer(v)),
        };
        let order1 = allocate_posting(&[
            mk("a", half_min),
            mk("b", half_min),
            mk("c", half_min),
            mk("d", -half_min),
            mk("e", -half_min),
        ])
        .unwrap();
        let order2 = allocate_posting(&[
            mk("a", -half_min),
            mk("b", -half_min),
            mk("c", half_min),
            mk("d", half_min),
            mk("e", half_min),
        ])
        .unwrap();
        assert_eq!(order1.total.money.minor_units(), half_min);
        assert_eq!(order2.total.money.minor_units(), half_min);
    }

    proptest! {
        #[test]
        fn arbitrary_ratio_reduction_is_canonical_and_value_preserving(
            numerator in any::<i128>(), denominator in 1_u128..=u128::MAX,
        ) {
            let ratio = ExactRatio::new(numerator, denominator).unwrap();
            prop_assert!(ratio.den() > 0);
            prop_assert_eq!(gcd_u128(ratio.num().unsigned_abs(), ratio.den()), 1);
            if numerator == 0 {
                prop_assert_eq!(ratio, r(0, 1));
            } else {
                let factor = denominator / ratio.den();
                prop_assert_eq!(denominator % ratio.den(), 0);
                prop_assert_eq!(numerator.unsigned_abs() % factor, 0);
                prop_assert_eq!(numerator.unsigned_abs() / factor, ratio.num().unsigned_abs());
                prop_assert_eq!(numerator.is_negative(), ratio.num().is_negative());
            }
            let json = serde_json::to_string(&ratio).unwrap();
            prop_assert_eq!(serde_json::from_str::<ExactRatio>(&json).unwrap(), ratio);
        }

        #[test]
        fn arbitrary_signed_allocations_conserve_independent_decimal_total(
            tenths_of_cents in proptest::collection::vec(-1_000_000_i64..1_000_000, 1..65),
        ) {
            let total: i128 = tenths_of_cents.iter().map(|&value| i128::from(value)).sum();
            // Independent decimal-digit reference: the last digit is tenths of
            // a cent; 5 ties toward an even retained integer, with odd symmetry.
            let magnitude = total.abs();
            let mut expected_abs = (magnitude + 5) / 10;
            if magnitude % 10 == 5 && (magnitude / 10) % 2 == 0 {
                expected_abs -= 1;
            }
            let expected = if total < 0 { -expected_abs } else { expected_abs };
            let mut lines: Vec<_> = tenths_of_cents.iter().enumerate().map(|(i, &value)| {
                allocation_line(&format!("line-{i:02}"), i128::from(value), 1000)
            }).collect();
            let forward = allocate_posting(&lines).unwrap();
            prop_assert_eq!(forward.total.money.minor_units(), expected);
            let actual: i128 = forward.entries.iter().map(|entry| entry.posting.money.minor_units()).sum();
            prop_assert_eq!(actual, expected);
            let residual = forward.entries.iter().try_fold(r(0, 1), |sum, entry| {
                sum.checked_add(entry.posting.residual_major)
            }).unwrap();
            prop_assert_eq!(residual.num() * 1000, (total - expected * 10) * residual.den() as i128);
            lines.reverse();
            prop_assert_eq!(allocate_posting(&lines).unwrap(), forward);
        }
    }
}
