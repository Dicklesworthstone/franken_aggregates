//! Exact decimal-string integer, reduced ratio, POSIX-nanosecond timestamp, and
//! bounded counter codecs (§12.4, §9.4).
//!
//! Every malformed encoding, out-of-range integer, non-canonical spelling, or
//! non-reduced ratio fails wire decode with `FQUARRY-REF-491` (exit 8).

use std::fmt;
use std::str::FromStr;

use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{WireError, WireErrorKind};

/// Maximum interoperable IEEE-754 safe JSON integer (`2^53 - 1`, §12.4).
pub const MAX_SAFE_JSON_INT: i64 = (1i64 << 53) - 1;
/// Minimum interoperable IEEE-754 safe JSON integer (`-(2^53 - 1)`, §12.4).
pub const MIN_SAFE_JSON_INT: i64 = -MAX_SAFE_JSON_INT;

/// Exact Euclidean GCD over `u128` without overflow.
pub const fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Exact `i128` encoded strictly as a canonical base-10 ASCII string (§12.4).
///
/// Grammar: `"0"`, or optional `"-"` followed by `[1-9][0-9]*`.
/// Rejects `+1`, `01`, `-0`, `-01`, whitespace, fractions, exponents, JSON
/// numeric tokens, and values outside `i128::MIN..=i128::MAX`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ExactI128(pub i128);

impl ExactI128 {
    pub const fn value(self) -> i128 {
        self.0
    }

    pub fn parse_canonical(s: &str) -> Result<Self, WireError> {
        if s.is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                "empty canonical i128 decimal string",
            ));
        }
        if s == "0" {
            return Ok(Self(0));
        }
        let bytes = s.as_bytes();
        let digits = if bytes[0] == b'-' { &bytes[1..] } else { bytes };
        if digits.is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("malformed canonical i128 string `{s}`"),
            ));
        }
        if digits[0] == b'0' {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("leading zero or `-0` rejected in canonical i128 `{s}`"),
            ));
        }
        if !digits.iter().all(|b| b.is_ascii_digit()) {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("invalid character in canonical i128 `{s}`"),
            ));
        }
        let val = s.parse::<i128>().map_err(|_| {
            WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("i128 range overflow in `{s}`"),
            )
        })?;
        Ok(Self(val))
    }

    pub fn to_canonical_string(self) -> String {
        self.0.to_string()
    }
}

impl fmt::Display for ExactI128 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for ExactI128 {
    type Err = WireError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_canonical(s)
    }
}

impl Serialize for ExactI128 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for ExactI128 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ExactI128Visitor;
        impl<'de> Visitor<'de> for ExactI128Visitor {
            type Value = ExactI128;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a canonical base-10 i128 string")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                ExactI128::parse_canonical(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(ExactI128Visitor)
    }
}

/// Exact `u128` encoded strictly as a canonical base-10 ASCII string (§12.4).
///
/// Grammar: `"0"`, or `[1-9][0-9]*`.
/// Rejects `-1`, `-0`, `+1`, `01`, whitespace, fractions, exponents, JSON
/// numeric tokens, and values above `u128::MAX`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct ExactU128(pub u128);

impl ExactU128 {
    pub const fn value(self) -> u128 {
        self.0
    }

    pub fn parse_canonical(s: &str) -> Result<Self, WireError> {
        if s.is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                "empty canonical u128 decimal string",
            ));
        }
        if s == "0" {
            return Ok(Self(0));
        }
        let bytes = s.as_bytes();
        if bytes[0] == b'0' {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("leading zero rejected in canonical u128 `{s}`"),
            ));
        }
        if !bytes.iter().all(|b| b.is_ascii_digit()) {
            return Err(WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("invalid character in canonical u128 `{s}`"),
            ));
        }
        let val = s.parse::<u128>().map_err(|_| {
            WireError::new(
                WireErrorKind::InvalidDecimalInt,
                format!("u128 range overflow in `{s}`"),
            )
        })?;
        Ok(Self(val))
    }

    pub fn to_canonical_string(self) -> String {
        self.0.to_string()
    }
}

impl fmt::Display for ExactU128 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for ExactU128 {
    type Err = WireError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_canonical(s)
    }
}

impl Serialize for ExactU128 {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for ExactU128 {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ExactU128Visitor;
        impl<'de> Visitor<'de> for ExactU128Visitor {
            type Value = ExactU128;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a canonical base-10 u128 string")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                ExactU128::parse_canonical(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(ExactU128Visitor)
    }
}

/// Canonical exact rational wire object `{"num":"<i128>","den":"<u128>"}` (§12.4, §9.4).
///
/// Invariants:
/// - `den > 0`
/// - `num == 0 => den == 1` (canonical `0/1`)
/// - `gcd(num.unsigned_abs(), den) == 1`
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExactRatio {
    num: ExactI128,
    den: ExactU128,
}

impl ExactRatio {
    /// Construct from already-canonical `(num, den)`, refusing zero denominator or
    /// any non-reduced spelling (e.g. `2/4`, `0/2`) with `FQUARRY-REF-491`.
    pub fn new_canonical(num: i128, den: u128) -> Result<Self, WireError> {
        if den == 0 {
            return Err(WireError::new(
                WireErrorKind::InvalidRatio,
                "ExactRatio denominator must be > 0",
            ));
        }
        if num == 0 {
            if den != 1 {
                return Err(WireError::new(
                    WireErrorKind::NonCanonicalRatio,
                    format!("non-canonical zero ratio 0/{den}; must be 0/1"),
                ));
            }
            return Ok(Self {
                num: ExactI128(0),
                den: ExactU128(1),
            });
        }
        let g = gcd_u128(num.unsigned_abs(), den);
        if g != 1 {
            return Err(WireError::new(
                WireErrorKind::NonCanonicalRatio,
                format!("non-reduced ratio {num}/{den} (gcd={g}); must be reduced"),
            ));
        }
        Ok(Self {
            num: ExactI128(num),
            den: ExactU128(den),
        })
    }

    /// Construct the reduced canonical `ExactRatio` from any `(num, den)` with `den > 0`.
    pub fn reduced(num: i128, den: u128) -> Result<Self, WireError> {
        if den == 0 {
            return Err(WireError::new(
                WireErrorKind::InvalidRatio,
                "ExactRatio denominator must be > 0",
            ));
        }
        if num == 0 {
            return Ok(Self {
                num: ExactI128(0),
                den: ExactU128(1),
            });
        }
        let abs_num = num.unsigned_abs();
        let g = gcd_u128(abs_num, den);
        let red_abs = abs_num / g;
        let red_den = den / g;
        let red_num = if num < 0 {
            if red_abs == (i128::MIN.unsigned_abs()) {
                i128::MIN
            } else {
                -(red_abs as i128)
            }
        } else {
            red_abs as i128
        };
        Ok(Self {
            num: ExactI128(red_num),
            den: ExactU128(red_den),
        })
    }

    pub const fn num(self) -> i128 {
        self.num.0
    }

    pub const fn den(self) -> u128 {
        self.den.0
    }
}

impl fmt::Display for ExactRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num.0, self.den.0)
    }
}

impl Serialize for ExactRatio {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Struct field order follows §12.4 (`num`, `den`); RFC 8785 JCS sorts keys (`den`, `num`).
        let mut st = serializer.serialize_struct("ExactRatio", 2)?;
        st.serialize_field("num", &self.num)?;
        st.serialize_field("den", &self.den)?;
        st.end()
    }
}

impl<'de> Deserialize<'de> for ExactRatio {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ExactRatioVisitor;
        impl<'de> Visitor<'de> for ExactRatioVisitor {
            type Value = ExactRatio;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an ExactRatio object {\"num\":\"<i128>\",\"den\":\"<u128>\"}")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut num: Option<ExactI128> = None;
                let mut den: Option<ExactU128> = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "num" => {
                            if num.is_some() {
                                return Err(serde::de::Error::custom(WireError::new(
                                    WireErrorKind::DuplicateKey,
                                    "duplicate `num` field in ExactRatio",
                                )));
                            }
                            num = Some(map.next_value()?);
                        }
                        "den" => {
                            if den.is_some() {
                                return Err(serde::de::Error::custom(WireError::new(
                                    WireErrorKind::DuplicateKey,
                                    "duplicate `den` field in ExactRatio",
                                )));
                            }
                            den = Some(map.next_value()?);
                        }
                        other => {
                            return Err(serde::de::Error::custom(WireError::new(
                                WireErrorKind::UnknownField,
                                format!("unknown field `{other}` in ExactRatio"),
                            )));
                        }
                    }
                }
                let n = num.ok_or_else(|| {
                    serde::de::Error::custom(WireError::new(
                        WireErrorKind::InvalidRatio,
                        "missing `num` field in ExactRatio",
                    ))
                })?;
                let d = den.ok_or_else(|| {
                    serde::de::Error::custom(WireError::new(
                        WireErrorKind::InvalidRatio,
                        "missing `den` field in ExactRatio",
                    ))
                })?;
                ExactRatio::new_canonical(n.0, d.0).map_err(serde::de::Error::custom)
            }
        }
        deserializer.deserialize_map(ExactRatioVisitor)
    }
}

/// Exact wall timestamp: signed integral POSIX nanoseconds since the Unix epoch (§12.4).
///
/// Always encoded as a canonical base-10 decimal string. Rejects numeric JSON tokens,
/// non-canonical spellings, and alternate time bases with `FQUARRY-REF-491`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct PosixNanos(pub i128);

impl PosixNanos {
    pub const fn as_nanos(self) -> i128 {
        self.0
    }

    pub fn parse_canonical(s: &str) -> Result<Self, WireError> {
        ExactI128::parse_canonical(s)
            .map(|v| Self(v.0))
            .map_err(|e| WireError::new(WireErrorKind::InvalidTimestamp, e.message))
    }
}

impl fmt::Display for PosixNanos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for PosixNanos {
    type Err = WireError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_canonical(s)
    }
}

impl Serialize for PosixNanos {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for PosixNanos {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PosixNanosVisitor;
        impl<'de> Visitor<'de> for PosixNanosVisitor {
            type Value = PosixNanos;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a canonical base-10 POSIX-nanosecond timestamp string")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                PosixNanos::parse_canonical(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(PosixNanosVisitor)
    }
}

/// Bounded JSON integer counter strictly within `±(2^53 - 1)` (§12.4).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct BoundedCounter(i64);

impl BoundedCounter {
    pub fn new(value: i64) -> Result<Self, WireError> {
        if !(MIN_SAFE_JSON_INT..=MAX_SAFE_JSON_INT).contains(&value) {
            return Err(WireError::new(
                WireErrorKind::BoundedCounterOutOfRange,
                format!("bounded counter {value} outside ±(2^53-1)"),
            ));
        }
        Ok(Self(value))
    }

    pub const fn value(self) -> i64 {
        self.0
    }
}

impl Serialize for BoundedCounter {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for BoundedCounter {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BoundedCounterVisitor;
        impl<'de> Visitor<'de> for BoundedCounterVisitor {
            type Value = BoundedCounter;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON integer within ±(2^53 - 1)")
            }

            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                BoundedCounter::new(v).map_err(E::custom)
            }

            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                let signed = i64::try_from(v).map_err(|_| {
                    E::custom(WireError::new(
                        WireErrorKind::BoundedCounterOutOfRange,
                        format!("bounded counter {v} outside ±(2^53-1)"),
                    ))
                })?;
                BoundedCounter::new(signed).map_err(E::custom)
            }
        }
        deserializer.deserialize_any(BoundedCounterVisitor)
    }
}
