//! Operating-characteristic validation and §13.4 determinism-class rules (`scores`, §40.5, INV-VERIFY-3).

use fquarry_wire::exact::ExactRatio;
use serde::{Deserialize, Serialize};

use crate::gates::verdict::{Ineligibility, OperatingCharacteristic};

/// §13.4 determinism classes admitted for replay and verification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum DeterminismClass {
    Exact,
    BitwisePortable,
    DeterministicPerIsa,
    ThreadVariant,
}

impl DeterminismClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "Exact",
            Self::BitwisePortable => "BitwisePortable",
            Self::DeterministicPerIsa => "DeterministicPerIsa",
            Self::ThreadVariant => "ThreadVariant",
        }
    }

    /// §13.4: `ThreadVariant` is exploration-only and never eligible for gate certification.
    pub const fn is_certifiable(self) -> bool {
        !matches!(self, Self::ThreadVariant)
    }
}

impl<'de> Deserialize<'de> for DeterminismClass {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DeterminismClassVisitor;
        impl<'de> serde::de::Visitor<'de> for DeterminismClassVisitor {
            type Value = DeterminismClass;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("one of \"Exact\", \"BitwisePortable\", \"DeterministicPerIsa\", \"ThreadVariant\"")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                match v {
                    "Exact" => Ok(DeterminismClass::Exact),
                    "BitwisePortable" => Ok(DeterminismClass::BitwisePortable),
                    "DeterministicPerIsa" => Ok(DeterminismClass::DeterministicPerIsa),
                    "ThreadVariant" => Ok(DeterminismClass::ThreadVariant),
                    other => Err(E::custom(format!("unknown DeterminismClass `{other}`"))),
                }
            }
        }
        deserializer.deserialize_str(DeterminismClassVisitor)
    }
}

/// Validate a registered `OperatingCharacteristic` under INV-VERIFY-3 and ADR-VERIFY-02.
///
/// - `Deterministic`: requires non-zero `expected_roster` and `mutated_controls` digests.
/// - `Statistical`: requires non-empty `power_calculation.path`, probabilities in `[0, 1]`,
///   and `p_pass_at_good > p_pass_at_bad` (strict power separation).
pub fn validate_operating_characteristic(
    oc: &OperatingCharacteristic,
) -> Result<(), Ineligibility> {
    match oc {
        OperatingCharacteristic::Deterministic {
            expected_roster,
            mutated_controls,
        } => {
            if expected_roster.as_str().bytes().all(|b| b == b'0')
                || mutated_controls.as_str().bytes().all(|b| b == b'0')
            {
                return Err(Ineligibility::MissingOperatingCharacteristic {
                    detail: "Deterministic operating characteristic requires non-placeholder roster and mutated-control digests".to_string(),
                });
            }
            Ok(())
        }
        OperatingCharacteristic::Statistical {
            registered_design,
            p_pass_at_good,
            p_pass_at_bad,
            power_calculation,
        } => {
            if registered_design.as_str().bytes().all(|b| b == b'0') {
                return Err(Ineligibility::MissingOperatingCharacteristic {
                    detail: "Statistical operating characteristic requires non-placeholder registered_design digest".to_string(),
                });
            }
            if power_calculation.path.trim().is_empty() {
                return Err(Ineligibility::MissingOperatingCharacteristic {
                    detail: "Statistical operating characteristic requires pinned power_calculation script path".to_string(),
                });
            }
            if !is_unit_interval(*p_pass_at_good) || !is_unit_interval(*p_pass_at_bad) {
                return Err(Ineligibility::MissingOperatingCharacteristic {
                    detail: "Statistical operating characteristic probabilities must lie in [0, 1]"
                        .to_string(),
                });
            }
            if !ratio_gt(*p_pass_at_good, *p_pass_at_bad) {
                return Err(Ineligibility::MissingOperatingCharacteristic {
                    detail: "Statistical operating characteristic must satisfy p_pass_at_good > p_pass_at_bad".to_string(),
                });
            }
            Ok(())
        }
    }
}

/// Check that a ratio `r = num / den` satisfies `0 <= r <= 1`.
fn is_unit_interval(r: ExactRatio) -> bool {
    r.num() >= 0 && r.num().unsigned_abs() <= r.den()
}

/// Exact overflow-free comparison `a > b` for non-negative `ExactRatio` values in `[0, 1]`.
fn ratio_gt(a: ExactRatio, b: ExactRatio) -> bool {
    // Compare using continued-fraction Euclidean loop on unsigned magnitudes (no u128 overflow).
    let (mut n1, mut d1) = (a.num().unsigned_abs(), a.den());
    let (mut n2, mut d2) = (b.num().unsigned_abs(), b.den());
    let mut reverse = false;
    loop {
        let q1 = n1 / d1;
        let q2 = n2 / d2;
        if q1 != q2 {
            let gt = q1 > q2;
            return if reverse { !gt } else { gt };
        }
        let r1 = n1 % d1;
        let r2 = n2 % d2;
        if r1 == 0 && r2 == 0 {
            return false;
        }
        if r1 == 0 {
            // a == q1, b > q1
            return reverse;
        }
        if r2 == 0 {
            // a > q1, b == q1
            return !reverse;
        }
        n1 = d1;
        d1 = r1;
        n2 = d2;
        d2 = r2;
        reverse = !reverse;
    }
}
