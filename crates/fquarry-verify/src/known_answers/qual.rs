//! Deterministic `GATE-QUAL-01` M0 item-1 known-answer battery (`known_answers::qual`,
//! BD-021.07 / fq-tph, plan §§18.4, 18.8, §40.5, §41.2).
//!
//! Scope boundary (ITEM 1 ONLY — synthetic, offline, zero real DOT bytes):
//! 1. `KA-AGG-15` washed fines vs Sand Equivalent vs clay mass (`QUAL-01..03`, ADR-QUAL-02,
//!    INV-QUAL-2, G-QUAL-2): ASTM C117 washed minus-75-um fines (`60@1/5 + 40@1/20 = 7/50`)
//!    strictly separated from dry ASTM C136 (`FQUARRY-REF-115`); Sand Equivalent (`30` and `60`)
//!    refusing naive `42` (`FQUARRY-REF-115` + next action); measured clay mass (`3 + 1 = 4/100 = 1/25`).
//! 2. Response indices & non-plastic coercion (`QUAL-04`, ADR-QUAL-02 item 7): PI, MBV, and
//!    organic impurities averaging refuse `FQUARRY-REF-115`; coercing `PlasticityIndex::NonPlastic`
//!    to numeric `0` refuses `FQUARRY-REF-116`.
//! 3. ASTM D4791 flat/elongated shape on eligible denominator (`QUAL-05`, ADJ-X5-6):
//!    `40@1/4 + 20@1/20 = 11/60` on `ShapeBasis::Mass`; `Mass` vs `Count` and `5:1` vs `3:1`
//!    basis mixing refuse `FQUARRY-REF-115`.
//! 4. Bulk specific gravity & absorption (`QUAL-06`, ADJ-X5-6, `x5_b2_audit.py` §6):
//!    exact displacement volume `V = 3400/91`, `G_sb,OD = 91/34`, `M_SSD = 509/5`, `A_blend = 9/500`,
//!    `G_sb,SSD = 46319/17000`, identity `G_sb,SSD == G_sb,OD * (1 + A_blend)`, `G_sb,OD <= G_sb,SSD`;
//!    OD-weighted harmonic mean of SSD gravities (`946673/347600`) and `M_OD` numerator mislabelled
//!    as `Ssd` both refuse `FQUARRY-REF-115`.
//! 5. Durability & false-friend cross-method swaps (`QUAL-07`): LA abrasion, sulfate soundness,
//!    Micro-Deval, and ASR averaging refuse `FQUARRY-REF-115`; swapping `C131<->C535`,
//!    `Na2SO4<->MgSO4`, and `C1260->C1293` refuses `FQUARRY-REF-116`.
//! 6. Zero-sized `NoClaimFlags::FALSE` qualification receipt & honest deferral record (`QUAL-13`,
//!    INV-QUAL-4, Lesson L14).
//!
//! Deferred / out-of-scope stages (NOT claimed here; `fq-tph` remains open):
//! - Item 2 (`QUAL-08..12`: WSDOT `PS-B-344`, TxDOT `CRSQC`/`BRSQC`, ADOT, KYTC real-bytes DOT
//!   fixtures) is blocked on owner-gated `BD-018` (Week-1 mirror capture) and `BD-019` (T3
//!   `FactsOnlyNoRawExport` admission, `FQUARRY-REF-264`). Zero raw DOT bytes appear here.
//! - M1 Items 3–4 (`shipment-cut`, `KA-AGG-19`) and production §18.4 types belong to `BD-027`
//!   (`BD-027.01` / `BD-027.02`) and `BD-026`.
//!
//! Architecture & independence invariants (ADR-VERIFY-04, ADR-VERIFY-06, `G-SCOPE-1`):
//! - Std-only, exact rational arithmetic with zero binary floating-point types,
//!   `#![forbid(unsafe_code)]`, zero `fquarry-core` / `toml` dependency.
//! - Zero refusal-code echoing and zero case-ID branching: every emitted value and refusal comes
//!   solely from evaluating the typed oracle functions and is checked strictly against `[expected]`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::gcd_u128;
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;

/// Canonical gate identifier for `GATE-QUAL-01`.
pub const GATE_QUAL_01_ID: &str = "GATE-QUAL-01";
/// Canonical M0 item-1 roster identifier for `GATE-QUAL-01`.
pub const GATE_QUAL_01_ROSTER_ID: &str = "gate-qual-01-m0-item1-v1";
/// Canonical M0 item-1 evidence cut bound into trust-root registrations and step logs.
pub const GATE_QUAL_01_CUT: &str = "m0-gate-qual-01-item1-cut-001";

/// Canonical refusal codes and exit codes verified against `registries/refusals.toml`.
pub const FQUARRY_REF_115: &str = "FQUARRY-REF-115";
pub const FQUARRY_REF_115_EXIT: u8 = 3;
pub const FQUARRY_REF_116: &str = "FQUARRY-REF-116";
pub const FQUARRY_REF_116_EXIT: u8 = 3;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_870: &str = "FQUARRY-REF-870";
pub const FQUARRY_REF_870_EXIT: u8 = 3;
pub const FQUARRY_REF_871: &str = "FQUARRY-REF-871";
pub const FQUARRY_REF_871_EXIT: u8 = 4;
pub const FQUARRY_REF_872: &str = "FQUARRY-REF-872";
pub const FQUARRY_REF_872_EXIT: u8 = 3;

/// Complete list of refusal codes and exit codes that `GATE-QUAL-01` binds to
/// `registries/refusals.toml` (includes `870`/`871`/`872` for full quality-registry parity).
pub const REGISTERED_QUAL_REFUSALS: [(&str, u8); 6] = [
    (FQUARRY_REF_115, FQUARRY_REF_115_EXIT),
    (FQUARRY_REF_116, FQUARRY_REF_116_EXIT),
    (FQUARRY_REF_439, FQUARRY_REF_439_EXIT),
    (FQUARRY_REF_870, FQUARRY_REF_870_EXIT),
    (FQUARRY_REF_871, FQUARRY_REF_871_EXIT),
    (FQUARRY_REF_872, FQUARRY_REF_872_EXIT),
];

/// Canonical next-action remedy matching `registries/refusals.toml` for `FQUARRY-REF-115`.
pub const NON_ADDITIVE_NEXT_ACTION: &str = "Obtain a representative blend lab test or admitted response curve; inspect via: fquarry quality preview-blend --lots ID:QTY,... --spec ID";

/// Ordered step IDs of all 8 frozen `GATE-QUAL-01` M0 item-1 synthetic fixtures.
pub const GATE_QUAL_01_STEP_IDS: [&str; 8] = [
    "qual-01-c117-fines",
    "qual-02-sand-equivalent",
    "qual-03-clay-mass",
    "qual-04-response-indices",
    "qual-05-d4791-shape",
    "qual-06-specific-gravity",
    "qual-07-durability-false-friends",
    "qual-13-no-claim-flags",
];

/// Subset of frozen item-1 fixtures carrying explicit mutated/negative refusal controls.
pub const GATE_QUAL_01_MUTATED_CONTROL_IDS: [&str; 6] = [
    "qual-01-c117-fines",
    "qual-02-sand-equivalent",
    "qual-04-response-indices",
    "qual-05-d4791-shape",
    "qual-06-specific-gravity",
    "qual-07-durability-false-friends",
];

/// All 8 frozen synthetic item-1 fixture payloads embedded at compile time.
pub const PINNED_GATE_QUAL_01_FIXTURES: [(&str, &str); 8] = [
    (
        "qual-01-c117-fines",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-01-c117-fines.toml"),
    ),
    (
        "qual-02-sand-equivalent",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-02-sand-equivalent.toml"),
    ),
    (
        "qual-03-clay-mass",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-03-clay-mass.toml"),
    ),
    (
        "qual-04-response-indices",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-04-response-indices.toml"),
    ),
    (
        "qual-05-d4791-shape",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-05-d4791-shape.toml"),
    ),
    (
        "qual-06-specific-gravity",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-06-specific-gravity.toml"),
    ),
    (
        "qual-07-durability-false-friends",
        include_str!(
            "../../fixtures/known_answers/gate-qual-01/qual-07-durability-false-friends.toml"
        ),
    ),
    (
        "qual-13-no-claim-flags",
        include_str!("../../fixtures/known_answers/gate-qual-01/qual-13-no-claim-flags.toml"),
    ),
];

/// Honest deferral record for Item 2 real-bytes DOT fixtures (`QUAL-08..12`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeferredItem2Stage {
    pub fixture_id: String,
    pub dot_source: String,
    pub blocked_by: Vec<String>,
    pub claimed_in_m0_item_1: bool,
}

/// Returns the 5 Item-2 real-bytes DOT stages explicitly deferred pending `BD-018`/`BD-019`.
pub fn item_2_deferred_stages() -> Vec<DeferredItem2Stage> {
    let blockers = vec!["BD-018".to_string(), "BD-019".to_string()];
    vec![
        DeferredItem2Stage {
            fixture_id: "QUAL-08".to_string(),
            dot_source: "WSDOT ASA PS-B-344 (real mirror bytes)".to_string(),
            blocked_by: blockers.clone(),
            claimed_in_m0_item_1: false,
        },
        DeferredItem2Stage {
            fixture_id: "QUAL-09".to_string(),
            dot_source: "TxDOT CRSQC/BRSQC Tables 1-9 vs 10-11 (real mirror bytes)".to_string(),
            blocked_by: blockers.clone(),
            claimed_in_m0_item_1: false,
        },
        DeferredItem2Stage {
            fixture_id: "QUAL-10".to_string(),
            dot_source: "ADOT Environmental-cleared-only non-APL (real mirror bytes)".to_string(),
            blocked_by: blockers.clone(),
            claimed_in_m0_item_1: false,
        },
        DeferredItem2Stage {
            fixture_id: "QUAL-11".to_string(),
            dot_source: "KYTC Aggregate Source Directory non-APL (real mirror bytes)".to_string(),
            blocked_by: blockers.clone(),
            claimed_in_m0_item_1: false,
        },
        DeferredItem2Stage {
            fixture_id: "QUAL-12".to_string(),
            dot_source: "DOT catalogue row-order & expiry real-bytes controls".to_string(),
            blocked_by: blockers,
            claimed_in_m0_item_1: false,
        },
    ]
}

/// Honest scope reservation for M1 `GATE-QUAL-01` stages owned by `BD-027`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservedM1Stage {
    pub item_name: String,
    pub milestone: String,
    pub owner_bead: String,
    pub claimed_in_m0: bool,
}

/// Returns the M1-reserved items (Items 3–4: `shipment-cut` and `KA-AGG-19`, owned by `BD-027`).
pub fn m1_reserved_stages() -> Vec<ReservedM1Stage> {
    vec![
        ReservedM1Stage {
            item_name: "item-3-shipment-cut-qualification".to_string(),
            milestone: "M1".to_string(),
            owner_bead: "BD-027".to_string(),
            claimed_in_m0: false,
        },
        ReservedM1Stage {
            item_name: "item-4-ka-agg-19-lot-quarantine-and-retest".to_string(),
            milestone: "M1".to_string(),
            owner_bead: "BD-027".to_string(),
            claimed_in_m0: false,
        },
    ]
}

// ============================================================================
// 1. Typed refusal & exact zero-float rational arithmetic (`QualRatio`)
// ============================================================================

/// Typed refusal returned by the `GATE-QUAL-01` oracle and fixture harness.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
    pub next_action: Option<String>,
}

impl QualRefusal {
    pub fn basis_or_blend_error(detail: impl Into<String>, next_action: Option<String>) -> Self {
        Self {
            code: FQUARRY_REF_115.to_string(),
            exit_code: FQUARRY_REF_115_EXIT,
            detail: detail.into(),
            next_action,
        }
    }

    pub fn method_or_approval_error(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_116.to_string(),
            exit_code: FQUARRY_REF_116_EXIT,
            detail: detail.into(),
            next_action: Some(
                "Query admitted test methods via: fquarry aggdb query --property KEY --list-methods"
                    .to_string(),
            ),
        }
    }

    pub fn proof_failed(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_439.to_string(),
            exit_code: FQUARRY_REF_439_EXIT,
            detail: detail.into(),
            next_action: None,
        }
    }

    pub fn approval_expired(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_870.to_string(),
            exit_code: FQUARRY_REF_870_EXIT,
            detail: detail.into(),
            next_action: Some(
                "Renew or substitute an active approved source before certifying shipment eligibility"
                    .to_string(),
            ),
        }
    }

    pub fn missing_observation(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_871.to_string(),
            exit_code: FQUARRY_REF_871_EXIT,
            detail: detail.into(),
            next_action: Some(
                "Supply a measured quality observation with matching method and basis".to_string(),
            ),
        }
    }

    pub fn catalog_basis_error(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_872.to_string(),
            exit_code: FQUARRY_REF_872_EXIT,
            detail: detail.into(),
            next_action: None,
        }
    }
}

impl fmt::Display for QualRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for QualRefusal {}

/// Exact reduced rational number `num / den` (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QualRatio {
    num: i128,
    den: u128,
}

impl QualRatio {
    pub const fn zero() -> Self {
        Self { num: 0, den: 1 }
    }

    pub const fn one() -> Self {
        Self { num: 1, den: 1 }
    }

    pub const fn from_int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    pub fn new(num: i128, den: u128) -> Result<Self, QualRefusal> {
        if den == 0 {
            return Err(QualRefusal::proof_failed("zero denominator in QualRatio"));
        }
        if num == 0 {
            return Ok(Self::zero());
        }
        let g = gcd_u128(num.unsigned_abs(), den);
        let g_i128 = i128::try_from(g)
            .map_err(|_| QualRefusal::proof_failed("gcd exceeds i128 in QualRatio"))?;
        Ok(Self {
            num: num / g_i128,
            den: den / g,
        })
    }

    pub const fn num(self) -> i128 {
        self.num
    }

    pub const fn den(self) -> u128 {
        self.den
    }

    pub const fn is_zero(self) -> bool {
        self.num == 0
    }

    pub const fn is_negative(self) -> bool {
        self.num < 0
    }

    pub const fn is_positive(self) -> bool {
        self.num > 0
    }

    pub fn parse(raw: &str) -> Result<Self, QualRefusal> {
        let s = raw.trim();
        if let Some((n_str, d_str)) = s.split_once('/') {
            let n = n_str
                .trim()
                .parse::<i128>()
                .map_err(|e| QualRefusal::proof_failed(format!("invalid numerator `{s}`: {e}")))?;
            let d = d_str.trim().parse::<u128>().map_err(|e| {
                QualRefusal::proof_failed(format!("invalid denominator `{s}`: {e}"))
            })?;
            Self::new(n, d)
        } else {
            let n = s
                .parse::<i128>()
                .map_err(|e| QualRefusal::proof_failed(format!("invalid integer `{s}`: {e}")))?;
            Ok(Self::from_int(n))
        }
    }

    pub fn checked_neg(self) -> Result<Self, QualRefusal> {
        let n = self
            .num
            .checked_neg()
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio negation overflow"))?;
        Ok(Self {
            num: n,
            den: self.den,
        })
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, QualRefusal> {
        if self.num == 0 {
            return Ok(rhs);
        }
        if rhs.num == 0 {
            return Ok(self);
        }
        let g = gcd_u128(self.den, rhs.den);
        let d1 = i128::try_from(self.den / g)
            .map_err(|_| QualRefusal::proof_failed("QualRatio add denominator overflow"))?;
        let d2 = i128::try_from(rhs.den / g)
            .map_err(|_| QualRefusal::proof_failed("QualRatio add denominator overflow"))?;
        let left = self
            .num
            .checked_mul(d2)
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio add lhs overflow"))?;
        let right = rhs
            .num
            .checked_mul(d1)
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio add rhs overflow"))?;
        let num = left
            .checked_add(right)
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio add numerator overflow"))?;
        let den = (self.den / g)
            .checked_mul(rhs.den)
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio add lcm overflow"))?;
        Self::new(num, den)
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, QualRefusal> {
        self.checked_add(rhs.checked_neg()?)
    }

    pub fn checked_mul(self, rhs: Self) -> Result<Self, QualRefusal> {
        if self.num == 0 || rhs.num == 0 {
            return Ok(Self::zero());
        }
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den);
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den);
        let g1_i = i128::try_from(g1)
            .map_err(|_| QualRefusal::proof_failed("QualRatio mul gcd overflow"))?;
        let g2_i = i128::try_from(g2)
            .map_err(|_| QualRefusal::proof_failed("QualRatio mul gcd overflow"))?;
        let n1 = self.num / g1_i;
        let n2 = rhs.num / g2_i;
        let d1 = self.den / g2;
        let d2 = rhs.den / g1;
        let num = n1
            .checked_mul(n2)
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio mul numerator overflow"))?;
        let den = d1
            .checked_mul(d2)
            .ok_or_else(|| QualRefusal::proof_failed("QualRatio mul denominator overflow"))?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, QualRefusal> {
        if rhs.num == 0 {
            return Err(QualRefusal::proof_failed("QualRatio division by zero"));
        }
        let inv_num = i128::try_from(rhs.den)
            .map_err(|_| QualRefusal::proof_failed("QualRatio reciprocal numerator overflow"))?;
        let (n, d) = if rhs.num < 0 {
            (-inv_num, rhs.num.unsigned_abs())
        } else {
            (inv_num, rhs.num.unsigned_abs())
        };
        self.checked_mul(Self { num: n, den: d })
    }
}

/// Exact overflow-free comparison of positive fractions `a / b` vs `c / d`
/// using Euclidean continued-fraction quotients.
fn cmp_pos_u128_frac(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    let mut flip = false;
    loop {
        let q1 = a / b;
        let q2 = c / d;
        match q1.cmp(&q2) {
            Ordering::Equal => {}
            ord => return if flip { ord.reverse() } else { ord },
        }
        let r1 = a % b;
        let r2 = c % d;
        if r1 == 0 && r2 == 0 {
            return Ordering::Equal;
        }
        if r1 == 0 {
            return if flip {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        if r2 == 0 {
            return if flip {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        a = b;
        b = r1;
        c = d;
        d = r2;
        flip = !flip;
    }
}

impl Ord for QualRatio {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.num.cmp(&0), other.num.cmp(&0)) {
            (Ordering::Less, Ordering::Equal | Ordering::Greater) => Ordering::Less,
            (Ordering::Equal | Ordering::Greater, Ordering::Less) => Ordering::Greater,
            (Ordering::Equal, Ordering::Equal) => Ordering::Equal,
            (Ordering::Equal, Ordering::Greater) => Ordering::Less,
            (Ordering::Greater, Ordering::Equal) => Ordering::Greater,
            (Ordering::Greater, Ordering::Greater) => cmp_pos_u128_frac(
                self.num.unsigned_abs(),
                self.den,
                other.num.unsigned_abs(),
                other.den,
            ),
            (Ordering::Less, Ordering::Less) => cmp_pos_u128_frac(
                other.num.unsigned_abs(),
                other.den,
                self.num.unsigned_abs(),
                self.den,
            ),
        }
    }
}

impl PartialOrd for QualRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for QualRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

// ============================================================================
// 2. Fixture-local mirrors of §18.4 quality contract types
// ============================================================================

/// ASTM D4791 flat/elongated measurement basis (ADJ-X5-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ShapeBasis {
    Mass,
    Count,
}

impl ShapeBasis {
    pub fn parse(raw: &str) -> Result<Self, QualRefusal> {
        match raw.trim() {
            "Mass" => Ok(Self::Mass),
            "Count" => Ok(Self::Count),
            other => Err(QualRefusal::basis_or_blend_error(
                format!("unknown ShapeBasis `{other}`"),
                None,
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mass => "Mass",
            Self::Count => "Count",
        }
    }
}

/// Bulk specific gravity numerator basis (`G_sb,OD` vs `G_sb,SSD`, ADJ-X5-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SgNumeratorBasis {
    OvenDry,
    Ssd,
}

impl SgNumeratorBasis {
    pub fn parse(raw: &str) -> Result<Self, QualRefusal> {
        match raw.trim() {
            "OvenDry" => Ok(Self::OvenDry),
            "Ssd" => Ok(Self::Ssd),
            other => Err(QualRefusal::basis_or_blend_error(
                format!("unknown SgNumeratorBasis `{other}`"),
                None,
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OvenDry => "OvenDry",
            Self::Ssd => "Ssd",
        }
    }
}

/// Non-additive quality response & durability properties (ADR-QUAL-02, INV-QUAL-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NonAdditivePropertyKind {
    SandEquivalent,
    PlasticityIndex,
    MethyleneBlueValue,
    OrganicImpurities,
    LaAbrasion,
    SulfateSoundness,
    MicroDeval,
    AlkaliSilicaReactivity,
}

impl NonAdditivePropertyKind {
    pub const ALL: [Self; 8] = [
        Self::SandEquivalent,
        Self::PlasticityIndex,
        Self::MethyleneBlueValue,
        Self::OrganicImpurities,
        Self::LaAbrasion,
        Self::SulfateSoundness,
        Self::MicroDeval,
        Self::AlkaliSilicaReactivity,
    ];

    pub fn parse(raw: &str) -> Result<Self, QualRefusal> {
        match raw.trim() {
            "SandEquivalent" => Ok(Self::SandEquivalent),
            "PlasticityIndex" => Ok(Self::PlasticityIndex),
            "MethyleneBlueValue" => Ok(Self::MethyleneBlueValue),
            "OrganicImpurities" => Ok(Self::OrganicImpurities),
            "LaAbrasion" => Ok(Self::LaAbrasion),
            "SulfateSoundness" => Ok(Self::SulfateSoundness),
            "MicroDeval" => Ok(Self::MicroDeval),
            "AlkaliSilicaReactivity" => Ok(Self::AlkaliSilicaReactivity),
            other => Err(QualRefusal::basis_or_blend_error(
                format!("unknown NonAdditivePropertyKind `{other}`"),
                None,
            )),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SandEquivalent => "SandEquivalent",
            Self::PlasticityIndex => "PlasticityIndex",
            Self::MethyleneBlueValue => "MethyleneBlueValue",
            Self::OrganicImpurities => "OrganicImpurities",
            Self::LaAbrasion => "LaAbrasion",
            Self::SulfateSoundness => "SulfateSoundness",
            Self::MicroDeval => "MicroDeval",
            Self::AlkaliSilicaReactivity => "AlkaliSilicaReactivity",
        }
    }
}

/// Typed blend mixture law (ADR-QUAL-02, ADJ-X5-6, INV-QUAL-2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MixtureLaw {
    ExtensiveComponentMass {
        method_id: String,
        denominator_basis: String,
    },
    RatioWithEligibleDenominator {
        shape_basis: ShapeBasis,
        aspect_ratio_spec: String,
        size_grouping: String,
    },
    DisplacementHarmonic {
        numerator_basis: SgNumeratorBasis,
    },
    NonAdditive {
        property_kind: NonAdditivePropertyKind,
        admitted_response: Option<String>,
    },
}

/// Atterberg Plasticity Index — keeps `NonPlastic` strictly distinct from numeric `0`
/// (ADR-QUAL-02 item 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlasticityIndex {
    Numeric(QualRatio),
    NonPlastic,
}

/// Refuses coercing `PlasticityIndex::NonPlastic` to numeric `0` (`FQUARRY-REF-116` exit 3).
pub fn coerce_plasticity_index_to_numeric(pi: &PlasticityIndex) -> Result<QualRatio, QualRefusal> {
    match pi {
        PlasticityIndex::Numeric(v) => Ok(*v),
        PlasticityIndex::NonPlastic => Err(QualRefusal::method_or_approval_error(
            "cannot coerce PlasticityIndex::NonPlastic to numeric 0 (ADR-QUAL-02 item 7)",
        )),
    }
}

/// Registered standard test method identifiers used by `GATE-QUAL-01` false-friend controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum QualMethodId {
    AstmC117,
    AstmC136Dry,
    AstmC142MeasuredClay,
    AstmD2419,
    AstmD4791,
    AstmC127,
    AstmC128,
    AstmC131,
    AstmC535,
    AstmC88Na2So4,
    AstmC88MgSo4,
    AstmD6928,
    AstmC1260,
    AstmC1293,
    AstmD4318,
    AstmC40,
    AashtoT330,
}

impl QualMethodId {
    pub fn parse(raw: &str) -> Result<Self, QualRefusal> {
        match raw.trim() {
            "ASTM_C117" => Ok(Self::AstmC117),
            "ASTM_C136_DRY" => Ok(Self::AstmC136Dry),
            "ASTM_C142_MEASURED_CLAY" => Ok(Self::AstmC142MeasuredClay),
            "ASTM_D2419" => Ok(Self::AstmD2419),
            "ASTM_D4791" => Ok(Self::AstmD4791),
            "ASTM_C127" => Ok(Self::AstmC127),
            "ASTM_C128" => Ok(Self::AstmC128),
            "ASTM_C131" => Ok(Self::AstmC131),
            "ASTM_C535" => Ok(Self::AstmC535),
            "ASTM_C88_NA2SO4" => Ok(Self::AstmC88Na2So4),
            "ASTM_C88_MGSO4" => Ok(Self::AstmC88MgSo4),
            "ASTM_D6928" => Ok(Self::AstmD6928),
            "ASTM_C1260" => Ok(Self::AstmC1260),
            "ASTM_C1293" => Ok(Self::AstmC1293),
            "ASTM_D4318" => Ok(Self::AstmD4318),
            "ASTM_C40" => Ok(Self::AstmC40),
            "AASHTO_T330" => Ok(Self::AashtoT330),
            other => Err(QualRefusal::method_or_approval_error(format!(
                "unregistered test method `{other}`"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AstmC117 => "ASTM_C117",
            Self::AstmC136Dry => "ASTM_C136_DRY",
            Self::AstmC142MeasuredClay => "ASTM_C142_MEASURED_CLAY",
            Self::AstmD2419 => "ASTM_D2419",
            Self::AstmD4791 => "ASTM_D4791",
            Self::AstmC127 => "ASTM_C127",
            Self::AstmC128 => "ASTM_C128",
            Self::AstmC131 => "ASTM_C131",
            Self::AstmC535 => "ASTM_C535",
            Self::AstmC88Na2So4 => "ASTM_C88_NA2SO4",
            Self::AstmC88MgSo4 => "ASTM_C88_MGSO4",
            Self::AstmD6928 => "ASTM_D6928",
            Self::AstmC1260 => "ASTM_C1260",
            Self::AstmC1293 => "ASTM_C1293",
            Self::AstmD4318 => "ASTM_D4318",
            Self::AstmC40 => "ASTM_C40",
            Self::AashtoT330 => "AASHTO_T330",
        }
    }
}

/// Three-valued spec evaluation outcome (`Pass`, `Fail`, or `Indeterminate` on missing evidence).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecCheckOutcome {
    Pass,
    Fail,
    Indeterminate {
        refusal_code: String,
        refusal_exit: u8,
    },
}

/// Synthetic approval-list state distinguishing true active APL approval from non-APL
/// environmental clearances and directories (ADR-QUAL-03).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApprovalState {
    ApprovedActive { expires_on_day: u32 },
    Expired { expired_on_day: u32 },
    EnvironmentalClearedOnly,
    DirectoryOnly,
}

/// Small synthetic catalogue row for testing leading-zero string code preservation,
/// `*` display stripping for comparison only, and Tables 1–9 vs 10–11 filtering.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SyntheticCatalogRow {
    pub table_no: u8,
    pub source_code_raw: String,
    pub source_name: String,
    pub observed_value: Option<QualRatio>,
}

/// Synthetic M0 item-1 qualification receipt carrying zero-sized `NoClaimFlags::FALSE`
/// and explicit Item-2 / M1 deferral metadata (INV-QUAL-4, Lesson L14).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualificationReceipt {
    pub receipt_id: String,
    pub lot_id: String,
    pub spec_id: String,
    pub synthetic: bool,
    pub no_claim: NoClaimFlags,
    pub item_2_deferred: Vec<DeferredItem2Stage>,
    pub m1_reserved: Vec<ReservedM1Stage>,
}

// ============================================================================
// 3. Independent exact-rational quality blend & control evaluators
// ============================================================================

/// One component in an `ExtensiveComponentMass` blend (e.g., ASTM C117 washed minus-75-um fines).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensiveComponentInput {
    pub lot_id: String,
    pub dry_mass_st: QualRatio,
    pub fraction: QualRatio,
    pub method_id: QualMethodId,
    pub denominator_basis: String,
}

/// Result of an exact `ExtensiveComponentMass` blend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensiveBlendResult {
    pub component_mass_st: QualRatio,
    pub denominator_mass_st: QualRatio,
    pub blend_fraction: QualRatio,
    pub law: MixtureLaw,
}

/// Evaluate an exact `ExtensiveComponentMass` blend on compatible method and denominator basis.
/// Mixing incompatible methods (e.g., `ASTM_C117` washed fines with `ASTM_C136_DRY` sieve fines)
/// or incompatible denominator bases refuses `FQUARRY-REF-115` (exit 3).
pub fn evaluate_extensive_component_mass(
    expected_method: QualMethodId,
    expected_denominator_basis: &str,
    components: &[ExtensiveComponentInput],
) -> Result<ExtensiveBlendResult, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::basis_or_blend_error(
            "extensive component blend requires at least one component",
            None,
        ));
    }
    if expected_denominator_basis.trim().is_empty() {
        return Err(QualRefusal::basis_or_blend_error(
            "extensive component blend requires a non-empty denominator_basis",
            None,
        ));
    }
    let mut total_component_mass = QualRatio::zero();
    let mut total_denom_mass = QualRatio::zero();

    for c in components {
        if !c.dry_mass_st.is_positive() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` dry_mass_st must be > 0", c.lot_id),
                None,
            ));
        }
        if c.fraction.is_negative() || c.fraction > QualRatio::one() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` fraction must be in [0, 1]", c.lot_id),
                None,
            ));
        }
        if c.method_id != expected_method {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "incompatible test method `{}` on lot `{}`; expected `{}` (never mix washed C117 with dry C136)",
                    c.method_id.as_str(),
                    c.lot_id,
                    expected_method.as_str()
                ),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
        if c.denominator_basis != expected_denominator_basis {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "incompatible denominator_basis `{}` on lot `{}`; expected `{expected_denominator_basis}`",
                    c.denominator_basis, c.lot_id
                ),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
        let comp_mass = c.dry_mass_st.checked_mul(c.fraction)?;
        total_component_mass = total_component_mass.checked_add(comp_mass)?;
        total_denom_mass = total_denom_mass.checked_add(c.dry_mass_st)?;
    }

    let blend_fraction = total_component_mass.checked_div(total_denom_mass)?;
    Ok(ExtensiveBlendResult {
        component_mass_st: total_component_mass,
        denominator_mass_st: total_denom_mass,
        blend_fraction,
        law: MixtureLaw::ExtensiveComponentMass {
            method_id: expected_method.as_str().to_string(),
            denominator_basis: expected_denominator_basis.to_string(),
        },
    })
}

/// One component in a measured extensive clay-mass blend (`QUAL-03`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClayMassComponentInput {
    pub lot_id: String,
    pub dry_mass_st: QualRatio,
    pub clay_mass_st: QualRatio,
    pub method_id: QualMethodId,
    pub denominator_basis: String,
}

/// Result of an exact extensive measured clay-mass blend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClayBlendResult {
    pub total_clay_mass_st: QualRatio,
    pub denominator_mass_st: QualRatio,
    pub blend_clay_fraction: QualRatio,
}

/// Evaluate measured clay mass divided by total compatible dry mass (`QUAL-03`).
pub fn evaluate_extensive_clay_mass(
    expected_method: QualMethodId,
    expected_denominator_basis: &str,
    components: &[ClayMassComponentInput],
) -> Result<ClayBlendResult, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::basis_or_blend_error(
            "extensive clay-mass blend requires at least one component",
            None,
        ));
    }
    let mut total_clay = QualRatio::zero();
    let mut total_dry = QualRatio::zero();
    for c in components {
        if !c.dry_mass_st.is_positive() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` dry_mass_st must be > 0", c.lot_id),
                None,
            ));
        }
        if c.clay_mass_st.is_negative() || c.clay_mass_st > c.dry_mass_st {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "component `{}` clay_mass_st out of [0, dry_mass_st]",
                    c.lot_id
                ),
                None,
            ));
        }
        if c.method_id != expected_method || c.denominator_basis != expected_denominator_basis {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "incompatible clay method or denominator basis on lot `{}`",
                    c.lot_id
                ),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
        total_clay = total_clay.checked_add(c.clay_mass_st)?;
        total_dry = total_dry.checked_add(c.dry_mass_st)?;
    }
    let blend_clay_fraction = total_clay.checked_div(total_dry)?;
    Ok(ClayBlendResult {
        total_clay_mass_st: total_clay,
        denominator_mass_st: total_dry,
        blend_clay_fraction,
    })
}

/// One component for a non-additive property blend refusal check (`QUAL-02`, `QUAL-04`, `QUAL-07`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NonAdditiveComponentInput {
    pub lot_id: String,
    pub dry_mass_st: QualRatio,
    pub observed_value: QualRatio,
}

/// Evaluate a non-additive blend under `MixtureLaw::NonAdditive`.
/// Refuses multi-component linear averaging unconditionally with `FQUARRY-REF-115` (exit 3)
/// and a non-empty `next_action`; never emits or returns the naive mass-weighted average.
pub fn evaluate_non_additive_blend(
    property_kind: NonAdditivePropertyKind,
    admitted_response: Option<&str>,
    components: &[NonAdditiveComponentInput],
) -> Result<QualRatio, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::basis_or_blend_error(
            "non-additive blend check requires at least one component",
            Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
        ));
    }
    for c in components {
        if !c.dry_mass_st.is_positive() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` dry_mass_st must be > 0", c.lot_id),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
    }
    if components.len() == 1 {
        return Ok(components[0].observed_value);
    }
    let detail = match admitted_response {
        None => format!(
            "property `{}` is MixtureLaw::NonAdditive with no admitted response curve; mass-weighted averaging across {} components is forbidden",
            property_kind.as_str(),
            components.len()
        ),
        Some(curve_id) => format!(
            "property `{}` response curve `{curve_id}` is not verified in M0 offline oracle; refusing linear-average fallback",
            property_kind.as_str()
        ),
    };
    Err(QualRefusal::basis_or_blend_error(
        detail,
        Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
    ))
}

/// Diagnostic helper used strictly to verify the forbidden naive average (`42/1` in `QUAL-02`)
/// that `evaluate_non_additive_blend` MUST refuse to emit.
pub fn compute_forbidden_naive_average_diagnostic(
    components: &[NonAdditiveComponentInput],
) -> Result<QualRatio, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::proof_failed(
            "forbidden naive average diagnostic requires at least one component",
        ));
    }
    let mut weighted = QualRatio::zero();
    let mut total_mass = QualRatio::zero();
    for c in components {
        if !c.dry_mass_st.is_positive() {
            return Err(QualRefusal::proof_failed(
                "forbidden naive average diagnostic requires positive mass",
            ));
        }
        weighted = weighted.checked_add(c.dry_mass_st.checked_mul(c.observed_value)?)?;
        total_mass = total_mass.checked_add(c.dry_mass_st)?;
    }
    weighted.checked_div(total_mass)
}

/// One component in an ASTM D4791 eligible-denominator shape blend (`QUAL-05`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeComponentInput {
    pub lot_id: String,
    pub eligible_dry_mass_st: QualRatio,
    pub flagged_fraction: QualRatio,
    pub shape_basis: ShapeBasis,
    pub aspect_ratio_spec: String,
    pub size_grouping: String,
}

/// Result of an exact ASTM D4791 eligible-denominator shape blend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeBlendResult {
    pub flagged_mass_st: QualRatio,
    pub eligible_denominator_st: QualRatio,
    pub blend_shape_fraction: QualRatio,
    pub law: MixtureLaw,
}

/// Evaluate ASTM D4791 flat/elongated shape over its eligible denominator (`QUAL-05`).
/// Refuses `FQUARRY-REF-115` (exit 3) whenever `ShapeBasis` (`Mass` vs `Count`),
/// `aspect_ratio_spec` (`5:1` vs `3:1`), or `size_grouping` differ across components.
pub fn evaluate_ratio_eligible_denominator(
    expected_basis: ShapeBasis,
    expected_aspect_ratio: &str,
    expected_size_grouping: &str,
    components: &[ShapeComponentInput],
) -> Result<ShapeBlendResult, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::basis_or_blend_error(
            "D4791 eligible-denominator blend requires at least one component",
            None,
        ));
    }
    let mut total_flagged = QualRatio::zero();
    let mut total_eligible = QualRatio::zero();

    for c in components {
        if !c.eligible_dry_mass_st.is_positive() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` eligible_dry_mass_st must be > 0", c.lot_id),
                None,
            ));
        }
        if c.flagged_fraction.is_negative() || c.flagged_fraction > QualRatio::one() {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "component `{}` flagged_fraction must be in [0, 1]",
                    c.lot_id
                ),
                None,
            ));
        }
        if c.shape_basis != expected_basis {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "ASTM D4791 ShapeBasis mismatch on lot `{}`: got `{}`, expected `{}`",
                    c.lot_id,
                    c.shape_basis.as_str(),
                    expected_basis.as_str()
                ),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
        if c.aspect_ratio_spec != expected_aspect_ratio {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "ASTM D4791 aspect_ratio_spec mismatch on lot `{}`: got `{}`, expected `{expected_aspect_ratio}`",
                    c.lot_id, c.aspect_ratio_spec
                ),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
        if c.size_grouping != expected_size_grouping {
            return Err(QualRefusal::basis_or_blend_error(
                format!(
                    "ASTM D4791 size_grouping mismatch on lot `{}`: got `{}`, expected `{expected_size_grouping}`",
                    c.lot_id, c.size_grouping
                ),
                Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
            ));
        }
        total_flagged =
            total_flagged.checked_add(c.eligible_dry_mass_st.checked_mul(c.flagged_fraction)?)?;
        total_eligible = total_eligible.checked_add(c.eligible_dry_mass_st)?;
    }

    let blend_shape_fraction = total_flagged.checked_div(total_eligible)?;
    Ok(ShapeBlendResult {
        flagged_mass_st: total_flagged,
        eligible_denominator_st: total_eligible,
        blend_shape_fraction,
        law: MixtureLaw::RatioWithEligibleDenominator {
            shape_basis: expected_basis,
            aspect_ratio_spec: expected_aspect_ratio.to_string(),
            size_grouping: expected_size_grouping.to_string(),
        },
    })
}

/// One component in an exact bulk specific gravity & absorption blend (`QUAL-06`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SgComponentInput {
    pub lot_id: String,
    pub m_od_st: QualRatio,
    pub g_sb_od: QualRatio,
    pub absorption: QualRatio,
}

/// Exact displacement-volume specific gravity & absorption blend result (`QUAL-06`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SgBlendResult {
    pub bulk_displacement_v: QualRatio,
    pub m_od_total: QualRatio,
    pub m_ssd_total: QualRatio,
    pub blend_absorption: QualRatio,
    pub g_sb_od: QualRatio,
    pub g_sb_ssd: QualRatio,
    pub identity_holds: bool,
    pub od_le_ssd: bool,
}

/// Evaluate exact displacement-volume specific gravity & absorption (`QUAL-06`, ADJ-X5-6):
/// `V = sum_i (m_od_i / g_sb_od_i)`, `G_sb,OD = M_OD / V`, `M_SSD = sum_i m_od_i * (1 + a_i)`,
/// `A_blend = (M_SSD - M_OD) / M_OD`, `G_sb,SSD = M_SSD / V == G_sb,OD * (1 + A_blend)`.
pub fn evaluate_displacement_harmonic_sg(
    components: &[SgComponentInput],
) -> Result<SgBlendResult, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::basis_or_blend_error(
            "specific gravity blend requires at least one component",
            None,
        ));
    }
    let mut bulk_displacement_v = QualRatio::zero();
    let mut m_od_total = QualRatio::zero();
    let mut m_ssd_total = QualRatio::zero();

    for c in components {
        if !c.m_od_st.is_positive() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` m_od_st must be > 0", c.lot_id),
                None,
            ));
        }
        if !c.g_sb_od.is_positive() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` g_sb_od must be > 0", c.lot_id),
                None,
            ));
        }
        if c.absorption.is_negative() {
            return Err(QualRefusal::basis_or_blend_error(
                format!("component `{}` absorption must be >= 0", c.lot_id),
                None,
            ));
        }
        let v_i = c.m_od_st.checked_div(c.g_sb_od)?;
        let one_plus_a = QualRatio::one().checked_add(c.absorption)?;
        let m_ssd_i = c.m_od_st.checked_mul(one_plus_a)?;
        bulk_displacement_v = bulk_displacement_v.checked_add(v_i)?;
        m_od_total = m_od_total.checked_add(c.m_od_st)?;
        m_ssd_total = m_ssd_total.checked_add(m_ssd_i)?;
    }

    let g_sb_od = m_od_total.checked_div(bulk_displacement_v)?;
    let g_sb_ssd = m_ssd_total.checked_div(bulk_displacement_v)?;
    let absorbed_water = m_ssd_total.checked_sub(m_od_total)?;
    let blend_absorption = absorbed_water.checked_div(m_od_total)?;
    let rhs_identity = g_sb_od.checked_mul(QualRatio::one().checked_add(blend_absorption)?)?;
    let identity_holds = g_sb_ssd == rhs_identity;
    let od_le_ssd = g_sb_od <= g_sb_ssd;

    Ok(SgBlendResult {
        bulk_displacement_v,
        m_od_total,
        m_ssd_total,
        blend_absorption,
        g_sb_od,
        g_sb_ssd,
        identity_holds,
        od_le_ssd,
    })
}

/// Evaluate specific gravity with explicit declared vs actual numerator basis.
/// Labelling an `OvenDry` numerator (`M_OD`) as `Ssd` (or vice versa) refuses `FQUARRY-REF-115` (exit 3).
pub fn evaluate_sg_with_explicit_numerator_basis(
    components: &[SgComponentInput],
    declared_basis: SgNumeratorBasis,
    actual_numerator_basis: SgNumeratorBasis,
) -> Result<QualRatio, QualRefusal> {
    if declared_basis != actual_numerator_basis {
        return Err(QualRefusal::basis_or_blend_error(
            format!(
                "specific gravity numerator basis mismatch: declared `{}`, actual numerator is `{}`",
                declared_basis.as_str(),
                actual_numerator_basis.as_str()
            ),
            Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
        ));
    }
    let res = evaluate_displacement_harmonic_sg(components)?;
    Ok(match declared_basis {
        SgNumeratorBasis::OvenDry => res.g_sb_od,
        SgNumeratorBasis::Ssd => res.g_sb_ssd,
    })
}

/// Diagnostic helper computing the WRONG OD-mass-weighted harmonic mean of component `G_sb,SSD`
/// values: `M_OD / sum_i (m_od_i / (g_sb_od_i * (1 + a_i)))` (`946673/347600` on `QUAL-06`).
pub fn compute_wrong_od_harmonic_of_ssd_diagnostic(
    components: &[SgComponentInput],
) -> Result<QualRatio, QualRefusal> {
    if components.is_empty() {
        return Err(QualRefusal::proof_failed(
            "wrong OD-harmonic diagnostic requires at least one component",
        ));
    }
    let mut m_od_total = QualRatio::zero();
    let mut wrong_denom = QualRatio::zero();
    for c in components {
        if !c.m_od_st.is_positive() || !c.g_sb_od.is_positive() || c.absorption.is_negative() {
            return Err(QualRefusal::proof_failed(
                "wrong OD-harmonic diagnostic received non-positive mass/sg or negative absorption",
            ));
        }
        let g_ssd_i = c
            .g_sb_od
            .checked_mul(QualRatio::one().checked_add(c.absorption)?)?;
        m_od_total = m_od_total.checked_add(c.m_od_st)?;
        wrong_denom = wrong_denom.checked_add(c.m_od_st.checked_div(g_ssd_i)?)?;
    }
    m_od_total.checked_div(wrong_denom)
}

/// Refuses computing `G_sb,SSD` via an OD-mass-weighted harmonic mean of component `G_sb,SSD`
/// values (`FQUARRY-REF-115` exit 3), because `m_od_i / G_sb,SSD_i != V_i`.
pub fn reject_od_weighted_harmonic_of_ssd(
    components: &[SgComponentInput],
) -> Result<QualRatio, QualRefusal> {
    let _ = evaluate_displacement_harmonic_sg(components)?;
    Err(QualRefusal::basis_or_blend_error(
        "computing G_sb,SSD via OD-mass-weighted harmonic mean of component G_sb,SSD violates bulk-volume displacement conservation; use M_SSD / sum(m_od_i / G_sb,OD_i)",
        Some(NON_ADDITIVE_NEXT_ACTION.to_string()),
    ))
}

/// Check whether substituting `from` method results for a `to` method requirement is allowed.
/// Only identical methods pass; every false-friend or cross-method swap (`C131<->C535`,
/// `Na2SO4<->MgSO4`, `C1260<->C1293`, `C117<->C136_DRY`, etc.) refuses `FQUARRY-REF-116` (exit 3).
pub fn check_method_substitution(from: QualMethodId, to: QualMethodId) -> Result<(), QualRefusal> {
    if from == to {
        return Ok(());
    }
    Err(QualRefusal::method_or_approval_error(format!(
        "forbidden cross-method substitution `{}` -> `{}` (G-QUAL-2 false-friend guard)",
        from.as_str(),
        to.as_str()
    )))
}

/// Three-valued spec bound evaluation (`Pass`, `Fail`, or `Indeterminate` with `FQUARRY-REF-871`).
/// Exact equality at `min_inclusive` or `max_inclusive` returns `Pass`.
pub fn evaluate_synthetic_spec_check(
    observed: Option<QualRatio>,
    min_inclusive: Option<QualRatio>,
    max_inclusive: Option<QualRatio>,
) -> SpecCheckOutcome {
    let Some(val) = observed else {
        return SpecCheckOutcome::Indeterminate {
            refusal_code: FQUARRY_REF_871.to_string(),
            refusal_exit: FQUARRY_REF_871_EXIT,
        };
    };
    if let Some(lo) = min_inclusive
        && val < lo
    {
        return SpecCheckOutcome::Fail;
    }
    if let Some(hi) = max_inclusive
        && val > hi
    {
        return SpecCheckOutcome::Fail;
    }
    SpecCheckOutcome::Pass
}

/// Validate DOT source approval status: non-APL clearances (`EnvironmentalClearedOnly`,
/// `DirectoryOnly`) refuse `FQUARRY-REF-116` (exit 3); expired approvals refuse
/// `FQUARRY-REF-870` (exit 3).
pub fn check_approval_validity(state: &ApprovalState, as_of_day: u32) -> Result<(), QualRefusal> {
    match *state {
        ApprovalState::ApprovedActive { expires_on_day } => {
            if as_of_day <= expires_on_day {
                Ok(())
            } else {
                Err(QualRefusal::approval_expired(format!(
                    "approval expired on day {expires_on_day} (as_of_day={as_of_day})"
                )))
            }
        }
        ApprovalState::Expired { expired_on_day } => Err(QualRefusal::approval_expired(format!(
            "approval expired on day {expired_on_day}"
        ))),
        ApprovalState::EnvironmentalClearedOnly => Err(QualRefusal::method_or_approval_error(
            "environmental-cleared-only listing is not an active DOT APL approval",
        )),
        ApprovalState::DirectoryOnly => Err(QualRefusal::method_or_approval_error(
            "source directory listing is not an active DOT APL approval",
        )),
    }
}

/// Normalize a source code string ONLY for comparison keys: preserves leading zeroes verbatim
/// (never parses as an integer) and strips trailing `*` footnote markers only for the join key.
pub fn normalize_catalog_join_key(raw_code: &str) -> String {
    raw_code.trim().trim_end_matches('*').to_string()
}

/// Join synthetic catalogue rows from Tables 1..=9 keyed by `normalize_catalog_join_key`,
/// ignoring Table 10/11 summary rows and sorting per-key rows canonically for row-order invariance.
pub fn join_synthetic_catalog_tables(
    rows: &[SyntheticCatalogRow],
) -> BTreeMap<String, Vec<SyntheticCatalogRow>> {
    let mut grouped: BTreeMap<String, Vec<SyntheticCatalogRow>> = BTreeMap::new();
    for row in rows {
        if !(1..=9).contains(&row.table_no) {
            continue;
        }
        let key = normalize_catalog_join_key(&row.source_code_raw);
        grouped.entry(key).or_default().push(row.clone());
    }
    for bucket in grouped.values_mut() {
        bucket.sort();
    }
    grouped
}

/// Build the synthetic M0 item-1 `QualificationReceipt` carrying zero-sized `NoClaimFlags::FALSE`
/// and explicit Item-2 / M1 deferral metadata.
pub fn build_synthetic_qualification_receipt(
    receipt_id: impl Into<String>,
    lot_id: impl Into<String>,
    spec_id: impl Into<String>,
) -> QualificationReceipt {
    QualificationReceipt {
        receipt_id: receipt_id.into(),
        lot_id: lot_id.into(),
        spec_id: spec_id.into(),
        synthetic: true,
        no_claim: NoClaimFlags::FALSE,
        item_2_deferred: item_2_deferred_stages(),
        m1_reserved: m1_reserved_stages(),
    }
}

// ============================================================================
// 4. Minimal std-only TOML fixture parser (zero external `toml` dependency)
// ============================================================================

/// Parsed `GATE-QUAL-01` M0 item-1 fixture with independent raw and inputs-only digests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualFixture {
    pub case_id: String,
    pub step_id: String,
    pub kind: String,
    pub synthetic: bool,
    pub source_anchor: String,
    pub derivation: String,
    pub scalars: BTreeMap<String, String>,
    pub tables: BTreeMap<String, Vec<BTreeMap<String, String>>>,
    pub raw_digest: WireDigest,
    pub inputs_digest: WireDigest,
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

fn parse_toml_string(raw: &str) -> Result<String, QualRefusal> {
    let s = raw.trim();
    if !s.starts_with('"') || !s.ends_with('"') || s.len() < 2 {
        return Err(QualRefusal::proof_failed(format!(
            "expected quoted TOML string, got `{s}`"
        )));
    }
    let inner = &s[1..s.len() - 1];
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
                    return Err(QualRefusal::proof_failed(format!(
                        "unsupported escape `\\{other}` in TOML string"
                    )));
                }
                None => {
                    return Err(QualRefusal::proof_failed(
                        "unterminated escape in TOML string",
                    ));
                }
            }
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

fn parse_toml_value(raw: &str) -> Result<String, QualRefusal> {
    let s = raw.trim();
    if s.starts_with('"') {
        parse_toml_string(s)
    } else if s == "true" || s == "false" || s.parse::<i128>().is_ok() {
        Ok(s.to_string())
    } else {
        Err(QualRefusal::proof_failed(format!(
            "unsupported TOML value `{s}`"
        )))
    }
}

/// Parse one `GATE-QUAL-01` frozen TOML fixture from raw UTF-8 text.
pub fn parse_fixture_toml(raw: &str) -> Result<QualFixture, QualRefusal> {
    let mut scalars: BTreeMap<String, String> = BTreeMap::new();
    let mut tables: BTreeMap<String, Vec<BTreeMap<String, String>>> = BTreeMap::new();
    let mut current_section = String::new();
    let mut current_array: Option<String> = None;

    for (line_no, raw_line) in raw.lines().enumerate() {
        let line = strip_comment_outside_quotes(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            let name = line[2..line.len() - 2].trim().to_string();
            if name.is_empty() {
                return Err(QualRefusal::proof_failed(format!(
                    "empty array table header at line {}",
                    line_no + 1
                )));
            }
            tables
                .entry(name.clone())
                .or_default()
                .push(BTreeMap::new());
            current_array = Some(name);
            current_section.clear();
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim().to_string();
            if name.is_empty() {
                return Err(QualRefusal::proof_failed(format!(
                    "empty table header at line {}",
                    line_no + 1
                )));
            }
            current_section = name;
            current_array = None;
            continue;
        }
        let Some((lhs, rhs)) = line.split_once('=') else {
            return Err(QualRefusal::proof_failed(format!(
                "expected key = value at line {}",
                line_no + 1
            )));
        };
        let key = lhs.trim();
        if key.is_empty() {
            return Err(QualRefusal::proof_failed(format!(
                "empty key at line {}",
                line_no + 1
            )));
        }
        let val = parse_toml_value(rhs)?;
        if let Some(arr_name) = &current_array {
            let row = tables
                .get_mut(arr_name)
                .and_then(|v| v.last_mut())
                .ok_or_else(|| QualRefusal::proof_failed("array table row missing"))?;
            if row.insert(key.to_string(), val).is_some() {
                return Err(QualRefusal::proof_failed(format!(
                    "duplicate key `{key}` in [[{arr_name}]] at line {}",
                    line_no + 1
                )));
            }
        } else {
            let full_key = if current_section.is_empty() {
                key.to_string()
            } else {
                format!("{current_section}.{key}")
            };
            if scalars.insert(full_key.clone(), val).is_some() {
                return Err(QualRefusal::proof_failed(format!(
                    "duplicate key `{full_key}` at line {}",
                    line_no + 1
                )));
            }
        }
    }

    let case_id = req_str(&scalars, "case_id")?.to_string();
    let step_id = req_str(&scalars, "step_id")?.to_string();
    let kind = req_str(&scalars, "kind")?.to_string();
    let synthetic = req_bool(&scalars, "synthetic")?;
    if !synthetic {
        return Err(QualRefusal::proof_failed(format!(
            "fixture `{case_id}` must set synthetic = true for M0 item 1"
        )));
    }
    let source_anchor = req_str(&scalars, "source_anchor")?.to_string();
    let derivation = req_str(&scalars, "derivation")?.to_string();

    let raw_digest = blake3_wire_digest(raw.as_bytes());
    let input_scalars: BTreeMap<&String, &String> = scalars
        .iter()
        .filter(|(k, _)| k.starts_with("inputs."))
        .collect();
    let input_tables: BTreeMap<&String, &Vec<BTreeMap<String, String>>> = tables
        .iter()
        .filter(|(k, _)| k.starts_with("inputs."))
        .collect();
    let inputs_jcs = to_jcs_bytes(
        &(&case_id, &step_id, &kind, &input_scalars, &input_tables),
        VERIFY_BUDGET,
    )
    .map_err(|e| QualRefusal::proof_failed(format!("inputs JCS error: {e}")))?;
    let inputs_digest = blake3_wire_digest(&inputs_jcs);

    Ok(QualFixture {
        case_id,
        step_id,
        kind,
        synthetic,
        source_anchor,
        derivation,
        scalars,
        tables,
        raw_digest,
        inputs_digest,
    })
}

fn req_str<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, QualRefusal> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| QualRefusal::proof_failed(format!("missing required fixture key `{key}`")))
}

fn req_bool(map: &BTreeMap<String, String>, key: &str) -> Result<bool, QualRefusal> {
    match req_str(map, key)? {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(QualRefusal::proof_failed(format!(
            "invalid boolean `{other}` for `{key}`"
        ))),
    }
}

fn req_u8(map: &BTreeMap<String, String>, key: &str) -> Result<u8, QualRefusal> {
    req_str(map, key)?
        .parse::<u8>()
        .map_err(|e| QualRefusal::proof_failed(format!("invalid u8 for `{key}`: {e}")))
}

fn req_usize(map: &BTreeMap<String, String>, key: &str) -> Result<usize, QualRefusal> {
    req_str(map, key)?
        .parse::<usize>()
        .map_err(|e| QualRefusal::proof_failed(format!("invalid usize for `{key}`: {e}")))
}

fn req_ratio(map: &BTreeMap<String, String>, key: &str) -> Result<QualRatio, QualRefusal> {
    QualRatio::parse(req_str(map, key)?)
}

fn check_ratio_eq(label: &str, actual: QualRatio, expected: QualRatio) -> Result<(), QualRefusal> {
    if actual != expected {
        return Err(QualRefusal::proof_failed(format!(
            "{label} mismatch: oracle computed {actual}, fixture expected {expected}"
        )));
    }
    Ok(())
}

fn check_refusal_eq(
    label: &str,
    actual: &QualRefusal,
    expected_code: &str,
    expected_exit: u8,
) -> Result<(), QualRefusal> {
    if actual.code != expected_code || actual.exit_code != expected_exit {
        return Err(QualRefusal::proof_failed(format!(
            "{label} refusal mismatch: oracle returned {} (exit {}), fixture expected {expected_code} (exit {expected_exit})",
            actual.code, actual.exit_code
        )));
    }
    Ok(())
}

/// Load all 8 compiled-in pinned `GATE-QUAL-01` M0 item-1 fixtures in canonical step order.
pub fn load_pinned_roster() -> Result<Vec<QualFixture>, QualRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_QUAL_01_FIXTURES.len());
    for &(expected_step_id, raw) in &PINNED_GATE_QUAL_01_FIXTURES {
        let fix = parse_fixture_toml(raw)?;
        if fix.step_id != expected_step_id {
            return Err(QualRefusal::proof_failed(format!(
                "pinned fixture step_id mismatch: expected `{expected_step_id}`, got `{}`",
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load all 8 frozen `GATE-QUAL-01` M0 item-1 fixtures from disk in canonical step order.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<QualFixture>, QualRefusal> {
    let mut out = Vec::with_capacity(GATE_QUAL_01_STEP_IDS.len());
    for &step_id in &GATE_QUAL_01_STEP_IDS {
        let path = dir.join(format!("{step_id}.toml"));
        let raw = fs::read_to_string(&path).map_err(|e| {
            QualRefusal::proof_failed(format!("failed reading fixture `{}`: {e}", path.display()))
        })?;
        let fix = parse_fixture_toml(&raw)?;
        if fix.step_id != step_id {
            return Err(QualRefusal::proof_failed(format!(
                "fixture `{}` step_id mismatch: expected `{step_id}`, got `{}`",
                path.display(),
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

// ============================================================================
// 5. Case execution & mutated-controls runner (zero echo, zero case-ID branch)
// ============================================================================

/// Canonical result of running one `GATE-QUAL-01` M0 item-1 fixture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualCaseResult {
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

/// Execute one `GATE-QUAL-01` fixture strictly by `fix.kind`, computing every output and refusal
/// from the independent exact-rational oracle and checking every `[expected]` assertion.
pub fn run_case(fix: &QualFixture, cut: &str) -> Result<QualCaseResult, QualRefusal> {
    let mut summary: BTreeMap<String, String> = BTreeMap::new();
    let mut observed_refusal: Option<QualRefusal> = None;

    match fix.kind.as_str() {
        "extensive_component_mass" => {
            let property_key = req_str(&fix.scalars, "inputs.property_key")?;
            let method = QualMethodId::parse(req_str(&fix.scalars, "inputs.method_id")?)?;
            let incompatible_method =
                QualMethodId::parse(req_str(&fix.scalars, "inputs.incompatible_method_id")?)?;
            let denom_basis = req_str(&fix.scalars, "inputs.denominator_basis")?;
            let rows = fix.tables.get("inputs.components").ok_or_else(|| {
                QualRefusal::proof_failed("missing [[inputs.components]] in extensive fixture")
            })?;
            let mut comps = Vec::with_capacity(rows.len());
            for r in rows {
                comps.push(ExtensiveComponentInput {
                    lot_id: req_str(r, "lot_id")?.to_string(),
                    dry_mass_st: req_ratio(r, "dry_mass_st")?,
                    fraction: req_ratio(r, "fraction")?,
                    method_id: QualMethodId::parse(req_str(r, "method_id")?)?,
                    denominator_basis: denom_basis.to_string(),
                });
            }

            let res = evaluate_extensive_component_mass(method, denom_basis, &comps)?;
            check_ratio_eq(
                "component_mass_st",
                res.component_mass_st,
                req_ratio(&fix.scalars, "expected.component_mass_st")?,
            )?;
            check_ratio_eq(
                "denominator_mass_st",
                res.denominator_mass_st,
                req_ratio(&fix.scalars, "expected.denominator_mass_st")?,
            )?;
            check_ratio_eq(
                "blend_fraction",
                res.blend_fraction,
                req_ratio(&fix.scalars, "expected.blend_fraction")?,
            )?;

            // Mutated control: swap last component's method to `incompatible_method` (C136 dry).
            let mut mutated = comps.clone();
            let last = mutated.last_mut().ok_or_else(|| {
                QualRefusal::proof_failed("extensive fixture requires at least one component")
            })?;
            last.method_id = incompatible_method;
            let mix_err = evaluate_extensive_component_mass(method, denom_basis, &mutated)
                .err()
                .ok_or_else(|| {
                    QualRefusal::proof_failed("mutated C117/C136 method mix unexpectedly passed")
                })?;
            check_refusal_eq(
                "c136_mix",
                &mix_err,
                req_str(&fix.scalars, "expected.c136_mix_refusal_code")?,
                req_u8(&fix.scalars, "expected.c136_mix_refusal_exit")?,
            )?;
            check_refusal_eq(
                "primary_refusal",
                &mix_err,
                req_str(&fix.scalars, "expected.refusal_code")?,
                req_u8(&fix.scalars, "expected.refusal_exit")?,
            )?;

            summary.insert("property_key".to_string(), property_key.to_string());
            summary.insert("method_id".to_string(), method.as_str().to_string());
            summary.insert(
                "component_mass_st".to_string(),
                res.component_mass_st.to_string(),
            );
            summary.insert(
                "denominator_mass_st".to_string(),
                res.denominator_mass_st.to_string(),
            );
            summary.insert("blend_fraction".to_string(), res.blend_fraction.to_string());
            summary.insert(
                "c136_mix_refusal".to_string(),
                format!("{}:exit={}", mix_err.code, mix_err.exit_code),
            );
            observed_refusal = Some(mix_err);
        }

        "non_additive_response" => {
            let property_kind =
                NonAdditivePropertyKind::parse(req_str(&fix.scalars, "inputs.property_kind")?)?;
            let method = QualMethodId::parse(req_str(&fix.scalars, "inputs.method_id")?)?;
            let admitted_present = req_bool(&fix.scalars, "inputs.admitted_response_present")?;
            let admitted_curve = if admitted_present {
                Some("unverified-curve")
            } else {
                None
            };
            let rows = fix.tables.get("inputs.components").ok_or_else(|| {
                QualRefusal::proof_failed("missing [[inputs.components]] in non-additive fixture")
            })?;
            let mut comps = Vec::with_capacity(rows.len());
            for r in rows {
                comps.push(NonAdditiveComponentInput {
                    lot_id: req_str(r, "lot_id")?.to_string(),
                    dry_mass_st: req_ratio(r, "dry_mass_st")?,
                    observed_value: req_ratio(r, "observed_value")?,
                });
            }

            let err = evaluate_non_additive_blend(property_kind, admitted_curve, &comps)
                .err()
                .ok_or_else(|| {
                    QualRefusal::proof_failed("non-additive blend unexpectedly emitted a value")
                })?;
            check_refusal_eq(
                "non_additive_blend",
                &err,
                req_str(&fix.scalars, "expected.refusal_code")?,
                req_u8(&fix.scalars, "expected.refusal_exit")?,
            )?;
            let has_next_action = err
                .next_action
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
            if has_next_action != req_bool(&fix.scalars, "expected.has_next_action")? {
                return Err(QualRefusal::proof_failed(
                    "non-additive refusal next_action presence mismatch",
                ));
            }
            let forbidden_avg = compute_forbidden_naive_average_diagnostic(&comps)?;
            check_ratio_eq(
                "forbidden_naive_average",
                forbidden_avg,
                req_ratio(&fix.scalars, "expected.forbidden_naive_average")?,
            )?;

            summary.insert(
                "property_kind".to_string(),
                property_kind.as_str().to_string(),
            );
            summary.insert("method_id".to_string(), method.as_str().to_string());
            summary.insert(
                "forbidden_naive_average_refused".to_string(),
                forbidden_avg.to_string(),
            );
            summary.insert("has_next_action".to_string(), has_next_action.to_string());
            observed_refusal = Some(err);
        }

        "extensive_clay_mass" => {
            let property_key = req_str(&fix.scalars, "inputs.property_key")?;
            let method = QualMethodId::parse(req_str(&fix.scalars, "inputs.method_id")?)?;
            let denom_basis = req_str(&fix.scalars, "inputs.denominator_basis")?;
            let rows = fix.tables.get("inputs.components").ok_or_else(|| {
                QualRefusal::proof_failed("missing [[inputs.components]] in clay fixture")
            })?;
            let mut comps = Vec::with_capacity(rows.len());
            for r in rows {
                comps.push(ClayMassComponentInput {
                    lot_id: req_str(r, "lot_id")?.to_string(),
                    dry_mass_st: req_ratio(r, "dry_mass_st")?,
                    clay_mass_st: req_ratio(r, "clay_mass_st")?,
                    method_id: method,
                    denominator_basis: denom_basis.to_string(),
                });
            }

            let res = evaluate_extensive_clay_mass(method, denom_basis, &comps)?;
            check_ratio_eq(
                "total_clay_mass_st",
                res.total_clay_mass_st,
                req_ratio(&fix.scalars, "expected.total_clay_mass_st")?,
            )?;
            check_ratio_eq(
                "denominator_mass_st",
                res.denominator_mass_st,
                req_ratio(&fix.scalars, "expected.denominator_mass_st")?,
            )?;
            check_ratio_eq(
                "blend_clay_fraction",
                res.blend_clay_fraction,
                req_ratio(&fix.scalars, "expected.blend_clay_fraction")?,
            )?;

            summary.insert("property_key".to_string(), property_key.to_string());
            summary.insert("method_id".to_string(), method.as_str().to_string());
            summary.insert(
                "total_clay_mass_st".to_string(),
                res.total_clay_mass_st.to_string(),
            );
            summary.insert(
                "denominator_mass_st".to_string(),
                res.denominator_mass_st.to_string(),
            );
            summary.insert(
                "blend_clay_fraction".to_string(),
                res.blend_clay_fraction.to_string(),
            );
        }

        "response_indices_control" => {
            let ma = req_ratio(&fix.scalars, "inputs.mass_a_st")?;
            let mb = req_ratio(&fix.scalars, "inputs.mass_b_st")?;

            let pi_err = evaluate_non_additive_blend(
                NonAdditivePropertyKind::PlasticityIndex,
                None,
                &[
                    NonAdditiveComponentInput {
                        lot_id: "lot-a".to_string(),
                        dry_mass_st: ma,
                        observed_value: req_ratio(&fix.scalars, "inputs.pi_a")?,
                    },
                    NonAdditiveComponentInput {
                        lot_id: "lot-b".to_string(),
                        dry_mass_st: mb,
                        observed_value: req_ratio(&fix.scalars, "inputs.pi_b")?,
                    },
                ],
            )
            .err()
            .ok_or_else(|| QualRefusal::proof_failed("PI averaging unexpectedly passed"))?;
            check_refusal_eq(
                "pi_avg",
                &pi_err,
                req_str(&fix.scalars, "expected.pi_avg_refusal_code")?,
                req_u8(&fix.scalars, "expected.pi_avg_refusal_exit")?,
            )?;

            let mbv_err = evaluate_non_additive_blend(
                NonAdditivePropertyKind::MethyleneBlueValue,
                None,
                &[
                    NonAdditiveComponentInput {
                        lot_id: "lot-a".to_string(),
                        dry_mass_st: ma,
                        observed_value: req_ratio(&fix.scalars, "inputs.mbv_a")?,
                    },
                    NonAdditiveComponentInput {
                        lot_id: "lot-b".to_string(),
                        dry_mass_st: mb,
                        observed_value: req_ratio(&fix.scalars, "inputs.mbv_b")?,
                    },
                ],
            )
            .err()
            .ok_or_else(|| QualRefusal::proof_failed("MBV averaging unexpectedly passed"))?;
            check_refusal_eq(
                "mbv_avg",
                &mbv_err,
                req_str(&fix.scalars, "expected.mbv_avg_refusal_code")?,
                req_u8(&fix.scalars, "expected.mbv_avg_refusal_exit")?,
            )?;

            let org_err = evaluate_non_additive_blend(
                NonAdditivePropertyKind::OrganicImpurities,
                None,
                &[
                    NonAdditiveComponentInput {
                        lot_id: "lot-a".to_string(),
                        dry_mass_st: ma,
                        observed_value: req_ratio(&fix.scalars, "inputs.organic_plate_a")?,
                    },
                    NonAdditiveComponentInput {
                        lot_id: "lot-b".to_string(),
                        dry_mass_st: mb,
                        observed_value: req_ratio(&fix.scalars, "inputs.organic_plate_b")?,
                    },
                ],
            )
            .err()
            .ok_or_else(|| QualRefusal::proof_failed("organic averaging unexpectedly passed"))?;
            check_refusal_eq(
                "organic_avg",
                &org_err,
                req_str(&fix.scalars, "expected.organic_avg_refusal_code")?,
                req_u8(&fix.scalars, "expected.organic_avg_refusal_exit")?,
            )?;

            let np_err = coerce_plasticity_index_to_numeric(&PlasticityIndex::NonPlastic)
                .err()
                .ok_or_else(|| {
                    QualRefusal::proof_failed("NonPlastic->0 coercion unexpectedly passed")
                })?;
            check_refusal_eq(
                "non_plastic_zero",
                &np_err,
                req_str(&fix.scalars, "expected.non_plastic_zero_refusal_code")?,
                req_u8(&fix.scalars, "expected.non_plastic_zero_refusal_exit")?,
            )?;
            check_refusal_eq(
                "primary_refusal",
                &pi_err,
                req_str(&fix.scalars, "expected.refusal_code")?,
                req_u8(&fix.scalars, "expected.refusal_exit")?,
            )?;

            summary.insert(
                "pi_avg_refusal".to_string(),
                format!("{}:exit={}", pi_err.code, pi_err.exit_code),
            );
            summary.insert(
                "mbv_avg_refusal".to_string(),
                format!("{}:exit={}", mbv_err.code, mbv_err.exit_code),
            );
            summary.insert(
                "organic_avg_refusal".to_string(),
                format!("{}:exit={}", org_err.code, org_err.exit_code),
            );
            summary.insert(
                "non_plastic_zero_refusal".to_string(),
                format!("{}:exit={}", np_err.code, np_err.exit_code),
            );
            observed_refusal = Some(pi_err);
        }

        "ratio_eligible_denominator" => {
            let basis = ShapeBasis::parse(req_str(&fix.scalars, "inputs.shape_basis")?)?;
            let aspect = req_str(&fix.scalars, "inputs.aspect_ratio_spec")?;
            let grouping = req_str(&fix.scalars, "inputs.size_grouping")?;
            let incompat_basis =
                ShapeBasis::parse(req_str(&fix.scalars, "inputs.incompatible_basis")?)?;
            let incompat_aspect = req_str(&fix.scalars, "inputs.incompatible_aspect_ratio")?;
            let rows = fix.tables.get("inputs.components").ok_or_else(|| {
                QualRefusal::proof_failed("missing [[inputs.components]] in D4791 fixture")
            })?;
            let mut comps = Vec::with_capacity(rows.len());
            for r in rows {
                comps.push(ShapeComponentInput {
                    lot_id: req_str(r, "lot_id")?.to_string(),
                    eligible_dry_mass_st: req_ratio(r, "eligible_dry_mass_st")?,
                    flagged_fraction: req_ratio(r, "flagged_fraction")?,
                    shape_basis: basis,
                    aspect_ratio_spec: aspect.to_string(),
                    size_grouping: grouping.to_string(),
                });
            }

            let res = evaluate_ratio_eligible_denominator(basis, aspect, grouping, &comps)?;
            check_ratio_eq(
                "flagged_mass_st",
                res.flagged_mass_st,
                req_ratio(&fix.scalars, "expected.flagged_mass_st")?,
            )?;
            check_ratio_eq(
                "eligible_denominator_st",
                res.eligible_denominator_st,
                req_ratio(&fix.scalars, "expected.eligible_denominator_st")?,
            )?;
            check_ratio_eq(
                "blend_shape_fraction",
                res.blend_shape_fraction,
                req_ratio(&fix.scalars, "expected.blend_shape_fraction")?,
            )?;

            // Mutated control 1: Mass vs Count mix.
            let mut basis_mix = comps.clone();
            if let Some(last) = basis_mix.last_mut() {
                last.shape_basis = incompat_basis;
            }
            let basis_err =
                evaluate_ratio_eligible_denominator(basis, aspect, grouping, &basis_mix)
                    .err()
                    .ok_or_else(|| {
                        QualRefusal::proof_failed("D4791 Mass vs Count mix unexpectedly passed")
                    })?;
            check_refusal_eq(
                "basis_mix",
                &basis_err,
                req_str(&fix.scalars, "expected.basis_mix_refusal_code")?,
                req_u8(&fix.scalars, "expected.basis_mix_refusal_exit")?,
            )?;

            // Mutated control 2: 5:1 vs 3:1 aspect ratio mix.
            let mut ratio_mix = comps.clone();
            if let Some(last) = ratio_mix.last_mut() {
                last.aspect_ratio_spec = incompat_aspect.to_string();
            }
            let ratio_err =
                evaluate_ratio_eligible_denominator(basis, aspect, grouping, &ratio_mix)
                    .err()
                    .ok_or_else(|| {
                        QualRefusal::proof_failed("D4791 5:1 vs 3:1 aspect mix unexpectedly passed")
                    })?;
            check_refusal_eq(
                "ratio_mix",
                &ratio_err,
                req_str(&fix.scalars, "expected.ratio_mix_refusal_code")?,
                req_u8(&fix.scalars, "expected.ratio_mix_refusal_exit")?,
            )?;
            check_refusal_eq(
                "primary_refusal",
                &basis_err,
                req_str(&fix.scalars, "expected.refusal_code")?,
                req_u8(&fix.scalars, "expected.refusal_exit")?,
            )?;

            summary.insert("shape_basis".to_string(), basis.as_str().to_string());
            summary.insert("aspect_ratio_spec".to_string(), aspect.to_string());
            summary.insert(
                "flagged_mass_st".to_string(),
                res.flagged_mass_st.to_string(),
            );
            summary.insert(
                "eligible_denominator_st".to_string(),
                res.eligible_denominator_st.to_string(),
            );
            summary.insert(
                "blend_shape_fraction".to_string(),
                res.blend_shape_fraction.to_string(),
            );
            summary.insert(
                "basis_mix_refusal".to_string(),
                format!("{}:exit={}", basis_err.code, basis_err.exit_code),
            );
            summary.insert(
                "ratio_mix_refusal".to_string(),
                format!("{}:exit={}", ratio_err.code, ratio_err.exit_code),
            );
            observed_refusal = Some(basis_err);
        }

        "displacement_harmonic_sg" => {
            let basis_od =
                SgNumeratorBasis::parse(req_str(&fix.scalars, "inputs.numerator_basis_od")?)?;
            let basis_ssd =
                SgNumeratorBasis::parse(req_str(&fix.scalars, "inputs.numerator_basis_ssd")?)?;
            let rows = fix.tables.get("inputs.components").ok_or_else(|| {
                QualRefusal::proof_failed("missing [[inputs.components]] in SG fixture")
            })?;
            let mut comps = Vec::with_capacity(rows.len());
            for r in rows {
                comps.push(SgComponentInput {
                    lot_id: req_str(r, "lot_id")?.to_string(),
                    m_od_st: req_ratio(r, "m_od_st")?,
                    g_sb_od: req_ratio(r, "g_sb_od")?,
                    absorption: req_ratio(r, "absorption")?,
                });
            }

            let res = evaluate_displacement_harmonic_sg(&comps)?;
            check_ratio_eq(
                "bulk_displacement_v",
                res.bulk_displacement_v,
                req_ratio(&fix.scalars, "expected.bulk_displacement_v")?,
            )?;
            check_ratio_eq(
                "m_od_total",
                res.m_od_total,
                req_ratio(&fix.scalars, "expected.m_od_total")?,
            )?;
            check_ratio_eq(
                "m_ssd_total",
                res.m_ssd_total,
                req_ratio(&fix.scalars, "expected.m_ssd_total")?,
            )?;
            check_ratio_eq(
                "blend_absorption",
                res.blend_absorption,
                req_ratio(&fix.scalars, "expected.blend_absorption")?,
            )?;
            check_ratio_eq(
                "g_sb_od",
                res.g_sb_od,
                req_ratio(&fix.scalars, "expected.g_sb_od")?,
            )?;
            check_ratio_eq(
                "g_sb_ssd",
                res.g_sb_ssd,
                req_ratio(&fix.scalars, "expected.g_sb_ssd")?,
            )?;
            if res.identity_holds != req_bool(&fix.scalars, "expected.identity_holds")? {
                return Err(QualRefusal::proof_failed(
                    "G_sb,SSD == G_sb,OD * (1 + A_blend) identity flag mismatch",
                ));
            }
            if res.od_le_ssd != req_bool(&fix.scalars, "expected.od_le_ssd")? {
                return Err(QualRefusal::proof_failed(
                    "G_sb,OD <= G_sb,SSD flag mismatch",
                ));
            }

            // Explicit matched basis calls must agree with exact blend outputs.
            let od_direct = evaluate_sg_with_explicit_numerator_basis(&comps, basis_od, basis_od)?;
            let ssd_direct =
                evaluate_sg_with_explicit_numerator_basis(&comps, basis_ssd, basis_ssd)?;
            check_ratio_eq("g_sb_od_direct", od_direct, res.g_sb_od)?;
            check_ratio_eq("g_sb_ssd_direct", ssd_direct, res.g_sb_ssd)?;

            // Negative 1: OD-weighted harmonic of SSD gravities disagrees with true G_sb,SSD and refuses.
            let wrong_ssd = compute_wrong_od_harmonic_of_ssd_diagnostic(&comps)?;
            check_ratio_eq(
                "wrong_od_harmonic_of_ssd",
                wrong_ssd,
                req_ratio(&fix.scalars, "expected.wrong_od_harmonic_of_ssd")?,
            )?;
            if wrong_ssd == res.g_sb_ssd {
                return Err(QualRefusal::proof_failed(
                    "QUAL-06 negative control failed to distinguish wrong OD-harmonic from true G_sb,SSD",
                ));
            }
            let wrong_err = reject_od_weighted_harmonic_of_ssd(&comps)
                .err()
                .ok_or_else(|| {
                    QualRefusal::proof_failed("wrong OD-weighted harmonic unexpectedly passed")
                })?;
            check_refusal_eq(
                "wrong_harmonic",
                &wrong_err,
                req_str(&fix.scalars, "expected.wrong_harmonic_refusal_code")?,
                req_u8(&fix.scalars, "expected.wrong_harmonic_refusal_exit")?,
            )?;

            // Negative 2: M_OD numerator mislabelled as Ssd refuses FQUARRY-REF-115.
            let mislabel_err =
                evaluate_sg_with_explicit_numerator_basis(&comps, basis_ssd, basis_od)
                    .err()
                    .ok_or_else(|| {
                        QualRefusal::proof_failed("mislabeled M_OD as Ssd unexpectedly passed")
                    })?;
            check_refusal_eq(
                "mislabeled_numerator",
                &mislabel_err,
                req_str(&fix.scalars, "expected.mislabeled_numerator_refusal_code")?,
                req_u8(&fix.scalars, "expected.mislabeled_numerator_refusal_exit")?,
            )?;
            check_refusal_eq(
                "primary_refusal",
                &wrong_err,
                req_str(&fix.scalars, "expected.refusal_code")?,
                req_u8(&fix.scalars, "expected.refusal_exit")?,
            )?;

            summary.insert(
                "bulk_displacement_v".to_string(),
                res.bulk_displacement_v.to_string(),
            );
            summary.insert("m_od_total".to_string(), res.m_od_total.to_string());
            summary.insert("m_ssd_total".to_string(), res.m_ssd_total.to_string());
            summary.insert(
                "blend_absorption".to_string(),
                res.blend_absorption.to_string(),
            );
            summary.insert("g_sb_od".to_string(), res.g_sb_od.to_string());
            summary.insert("g_sb_ssd".to_string(), res.g_sb_ssd.to_string());
            summary.insert(
                "wrong_od_harmonic_of_ssd".to_string(),
                wrong_ssd.to_string(),
            );
            summary.insert(
                "wrong_harmonic_refusal".to_string(),
                format!("{}:exit={}", wrong_err.code, wrong_err.exit_code),
            );
            summary.insert(
                "mislabeled_numerator_refusal".to_string(),
                format!("{}:exit={}", mislabel_err.code, mislabel_err.exit_code),
            );
            observed_refusal = Some(wrong_err);
        }

        "durability_and_false_friends" => {
            let ma = req_ratio(&fix.scalars, "inputs.mass_a_st")?;
            let mb = req_ratio(&fix.scalars, "inputs.mass_b_st")?;

            let dur_checks = [
                (
                    "la_avg",
                    NonAdditivePropertyKind::LaAbrasion,
                    "inputs.la_a",
                    "inputs.la_b",
                    "expected.la_avg_refusal_code",
                    "expected.la_avg_refusal_exit",
                ),
                (
                    "soundness_avg",
                    NonAdditivePropertyKind::SulfateSoundness,
                    "inputs.soundness_a",
                    "inputs.soundness_b",
                    "expected.soundness_avg_refusal_code",
                    "expected.soundness_avg_refusal_exit",
                ),
                (
                    "micro_deval_avg",
                    NonAdditivePropertyKind::MicroDeval,
                    "inputs.micro_deval_a",
                    "inputs.micro_deval_b",
                    "expected.micro_deval_avg_refusal_code",
                    "expected.micro_deval_avg_refusal_exit",
                ),
                (
                    "asr_avg",
                    NonAdditivePropertyKind::AlkaliSilicaReactivity,
                    "inputs.asr_a",
                    "inputs.asr_b",
                    "expected.asr_avg_refusal_code",
                    "expected.asr_avg_refusal_exit",
                ),
            ];
            for (label, prop_kind, ka, kb, exp_code_k, exp_exit_k) in dur_checks {
                let err = evaluate_non_additive_blend(
                    prop_kind,
                    None,
                    &[
                        NonAdditiveComponentInput {
                            lot_id: "lot-a".to_string(),
                            dry_mass_st: ma,
                            observed_value: req_ratio(&fix.scalars, ka)?,
                        },
                        NonAdditiveComponentInput {
                            lot_id: "lot-b".to_string(),
                            dry_mass_st: mb,
                            observed_value: req_ratio(&fix.scalars, kb)?,
                        },
                    ],
                )
                .err()
                .ok_or_else(|| {
                    QualRefusal::proof_failed(format!("{label} averaging unexpectedly passed"))
                })?;
                check_refusal_eq(
                    label,
                    &err,
                    req_str(&fix.scalars, exp_code_k)?,
                    req_u8(&fix.scalars, exp_exit_k)?,
                )?;
                summary.insert(
                    format!("{label}_refusal"),
                    format!("{}:exit={}", err.code, err.exit_code),
                );
            }

            let swaps = fix.tables.get("inputs.false_friend_swaps").ok_or_else(|| {
                QualRefusal::proof_failed("missing [[inputs.false_friend_swaps]] table")
            })?;
            if swaps.is_empty() {
                return Err(QualRefusal::proof_failed(
                    "[[inputs.false_friend_swaps]] must be non-empty",
                ));
            }
            let exp_ff_code = req_str(&fix.scalars, "expected.false_friend_refusal_code")?;
            let exp_ff_exit = req_u8(&fix.scalars, "expected.false_friend_refusal_exit")?;
            let mut last_ff_err: Option<QualRefusal> = None;

            for row in swaps {
                let label = req_str(row, "label")?;
                let from = QualMethodId::parse(req_str(row, "from_method")?)?;
                let to = QualMethodId::parse(req_str(row, "to_method")?)?;
                let ff_err = check_method_substitution(from, to).err().ok_or_else(|| {
                    QualRefusal::proof_failed(format!(
                        "false-friend swap `{label}` ({} -> {}) unexpectedly passed",
                        from.as_str(),
                        to.as_str()
                    ))
                })?;
                check_refusal_eq(label, &ff_err, exp_ff_code, exp_ff_exit)?;
                summary.insert(
                    format!("swap_{label}"),
                    format!("{}:exit={}", ff_err.code, ff_err.exit_code),
                );
                last_ff_err = Some(ff_err);
            }
            let primary_err = last_ff_err
                .ok_or_else(|| QualRefusal::proof_failed("no false-friend swaps evaluated"))?;
            check_refusal_eq(
                "primary_refusal",
                &primary_err,
                req_str(&fix.scalars, "expected.refusal_code")?,
                req_u8(&fix.scalars, "expected.refusal_exit")?,
            )?;
            observed_refusal = Some(primary_err);
        }

        "no_claim_receipt_check" => {
            let receipt_id = req_str(&fix.scalars, "inputs.receipt_id")?;
            let lot_id = req_str(&fix.scalars, "inputs.lot_id")?;
            let spec_id = req_str(&fix.scalars, "inputs.spec_id")?;
            let receipt = build_synthetic_qualification_receipt(receipt_id, lot_id, spec_id);

            let zst_bytes = std::mem::size_of::<NoClaimFlags>();
            let flag_count = NoClaimFlags::flag_names().len();
            let serialized_flags = serde_json::to_value(receipt.no_claim)
                .map_err(|e| QualRefusal::proof_failed(format!("NoClaimFlags JSON error: {e}")))?;
            let flag_obj = serialized_flags.as_object().ok_or_else(|| {
                QualRefusal::proof_failed("NoClaimFlags did not serialize to JSON object")
            })?;
            let all_flags_false = flag_obj.len() == flag_count
                && flag_obj.values().all(|v| v.as_bool() == Some(false));
            let item2_claimed = receipt
                .item_2_deferred
                .iter()
                .any(|s| s.claimed_in_m0_item_1);
            let m1_claimed = receipt.m1_reserved.iter().any(|s| s.claimed_in_m0);

            if zst_bytes != req_usize(&fix.scalars, "expected.no_claim_zst_size_bytes")? {
                return Err(QualRefusal::proof_failed(format!(
                    "NoClaimFlags size_of mismatch: got {zst_bytes}"
                )));
            }
            if flag_count != req_usize(&fix.scalars, "expected.no_claim_flag_count")? {
                return Err(QualRefusal::proof_failed(format!(
                    "NoClaimFlags count mismatch: got {flag_count}"
                )));
            }
            if all_flags_false != req_bool(&fix.scalars, "expected.all_flags_false")? {
                return Err(QualRefusal::proof_failed(
                    "NoClaimFlags all_flags_false mismatch",
                ));
            }
            if item2_claimed != req_bool(&fix.scalars, "expected.item2_claimed_in_item1")? {
                return Err(QualRefusal::proof_failed("item2_claimed_in_item1 mismatch"));
            }
            if m1_claimed != req_bool(&fix.scalars, "expected.m1_claimed_in_m0")? {
                return Err(QualRefusal::proof_failed("m1_claimed_in_m0 mismatch"));
            }

            summary.insert("receipt_id".to_string(), receipt.receipt_id);
            summary.insert("lot_id".to_string(), receipt.lot_id);
            summary.insert("spec_id".to_string(), receipt.spec_id);
            summary.insert("no_claim_zst_size_bytes".to_string(), zst_bytes.to_string());
            summary.insert("no_claim_flag_count".to_string(), flag_count.to_string());
            summary.insert("all_flags_false".to_string(), all_flags_false.to_string());
            summary.insert(
                "item2_deferred_count".to_string(),
                receipt.item_2_deferred.len().to_string(),
            );
            summary.insert(
                "item2_claimed_in_item1".to_string(),
                item2_claimed.to_string(),
            );
            summary.insert("m1_claimed_in_m0".to_string(), m1_claimed.to_string());
        }

        other => {
            return Err(QualRefusal::proof_failed(format!(
                "unsupported GATE-QUAL-01 fixture kind `{other}` in `{}`",
                fix.case_id
            )));
        }
    }

    if observed_refusal.is_none()
        && (fix.scalars.contains_key("expected.refusal_code")
            || fix.scalars.contains_key("expected.refusal_exit"))
    {
        return Err(QualRefusal::proof_failed(format!(
            "{} fixture declared expected refusal but oracle passed",
            fix.case_id
        )));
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
        .map_err(|e| QualRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| QualRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(QualCaseResult {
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

/// Summary of executing all 6 registered `GATE-QUAL-01` M0 item-1 mutated/negative controls
/// plus Item-2 (`BD-018`/`BD-019`) and M1 (`BD-027`) honest deferral assertions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutatedControlsResult {
    pub cut: String,
    pub control_step_ids: Vec<String>,
    pub item_2_deferred: Vec<DeferredItem2Stage>,
    pub m1_reserved: Vec<ReservedM1Stage>,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Execute every registered `GATE-QUAL-01` item-1 mutated/negative control from scratch.
pub fn run_mutated_controls(
    by_step: &BTreeMap<String, QualFixture>,
    cut: &str,
) -> Result<MutatedControlsResult, QualRefusal> {
    let mut control_digests: BTreeMap<String, String> = BTreeMap::new();
    let mut control_step_ids = Vec::with_capacity(GATE_QUAL_01_MUTATED_CONTROL_IDS.len());

    for &step_id in &GATE_QUAL_01_MUTATED_CONTROL_IDS {
        let fix = by_step.get(step_id).ok_or_else(|| {
            QualRefusal::proof_failed(format!("missing mutated control fixture `{step_id}`"))
        })?;
        let res = run_case(fix, cut)?;
        control_digests.insert(step_id.to_string(), res.output_digest.as_str().to_string());
        control_step_ids.push(step_id.to_string());
    }

    // Verify synthetic non-APL approval & expired approval guards (`FQUARRY-REF-116` / `870`)
    // and indeterminate spec outcome (`FQUARRY-REF-871`).
    let env_err = check_approval_validity(&ApprovalState::EnvironmentalClearedOnly, 100)
        .err()
        .ok_or_else(|| {
            QualRefusal::proof_failed("EnvironmentalClearedOnly unexpectedly passed approval check")
        })?;
    check_refusal_eq(
        "env_cleared_non_apl",
        &env_err,
        FQUARRY_REF_116,
        FQUARRY_REF_116_EXIT,
    )?;

    let dir_err = check_approval_validity(&ApprovalState::DirectoryOnly, 100)
        .err()
        .ok_or_else(|| {
            QualRefusal::proof_failed("DirectoryOnly unexpectedly passed approval check")
        })?;
    check_refusal_eq(
        "directory_only_non_apl",
        &dir_err,
        FQUARRY_REF_116,
        FQUARRY_REF_116_EXIT,
    )?;

    let exp_err =
        check_approval_validity(&ApprovalState::ApprovedActive { expires_on_day: 90 }, 100)
            .err()
            .ok_or_else(|| {
                QualRefusal::proof_failed("expired approval unexpectedly passed approval check")
            })?;
    check_refusal_eq(
        "expired_approval",
        &exp_err,
        FQUARRY_REF_870,
        FQUARRY_REF_870_EXIT,
    )?;

    let indet = evaluate_synthetic_spec_check(None, None, Some(QualRatio::new(1, 5)?));
    if indet
        != (SpecCheckOutcome::Indeterminate {
            refusal_code: FQUARRY_REF_871.to_string(),
            refusal_exit: FQUARRY_REF_871_EXIT,
        })
    {
        return Err(QualRefusal::proof_failed(
            "missing observation did not yield Indeterminate with FQUARRY-REF-871",
        ));
    }

    let item_2_deferred = item_2_deferred_stages();
    if item_2_deferred.len() != 5 || item_2_deferred.iter().any(|s| s.claimed_in_m0_item_1) {
        return Err(QualRefusal::proof_failed(
            "Item 2 real-bytes DOT deferral invariant violated",
        ));
    }
    let m1_reserved = m1_reserved_stages();
    if m1_reserved.is_empty() || m1_reserved.iter().any(|s| s.claimed_in_m0) {
        return Err(QualRefusal::proof_failed(
            "M1 BD-027 reservation invariant violated",
        ));
    }

    #[derive(Serialize)]
    struct CanonicalMutated<'a> {
        control_digests: &'a BTreeMap<String, String>,
        cut: &'a str,
        directory_non_apl_refusal: String,
        env_non_apl_refusal: String,
        expired_approval_refusal: String,
        item_2_deferred: &'a [DeferredItem2Stage],
        m1_reserved: &'a [ReservedM1Stage],
        missing_obs_outcome: &'a SpecCheckOutcome,
        synthetic: bool,
    }
    let payload = CanonicalMutated {
        control_digests: &control_digests,
        cut,
        directory_non_apl_refusal: format!("{}:exit={}", dir_err.code, dir_err.exit_code),
        env_non_apl_refusal: format!("{}:exit={}", env_err.code, env_err.exit_code),
        expired_approval_refusal: format!("{}:exit={}", exp_err.code, exp_err.exit_code),
        item_2_deferred: &item_2_deferred,
        m1_reserved: &m1_reserved,
        missing_obs_outcome: &indet,
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| QualRefusal::proof_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| QualRefusal::proof_failed(format!("UTF-8 error: {e}")))?;

    Ok(MutatedControlsResult {
        cut: cut.to_string(),
        control_step_ids,
        item_2_deferred,
        m1_reserved,
        canonical_output_json,
        output_digest,
    })
}

/// Verify that every refusal code/exit in `REGISTERED_QUAL_REFUSALS` matches `registries/refusals.toml`.
pub fn verify_refusal_codes_against_registry_toml(refusals_toml: &str) -> Result<(), QualRefusal> {
    let mut found: BTreeMap<String, u8> = BTreeMap::new();
    let mut cur_code: Option<String> = None;
    let mut cur_exit: Option<u8> = None;

    let flush = |cur_code: &mut Option<String>,
                 cur_exit: &mut Option<u8>,
                 found: &mut BTreeMap<String, u8>|
     -> Result<(), QualRefusal> {
        if let Some(code) = cur_code.take() {
            let exit = cur_exit.take().ok_or_else(|| {
                QualRefusal::proof_failed(format!("refusal row `{code}` missing exit"))
            })?;
            if found.insert(code.clone(), exit).is_some() {
                return Err(QualRefusal::proof_failed(format!(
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
                QualRefusal::proof_failed(format!("invalid exit in refusals.toml: {e}"))
            })?;
            cur_exit = Some(val);
        }
    }
    flush(&mut cur_code, &mut cur_exit, &mut found)?;

    for &(code, expected_exit) in &REGISTERED_QUAL_REFUSALS {
        let Some(&actual_exit) = found.get(code) else {
            return Err(QualRefusal::proof_failed(format!(
                "refusal code `{code}` is not registered in registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(QualRefusal::proof_failed(format!(
                "refusal code `{code}` exit mismatch vs registries/refusals.toml: expected {expected_exit}, got {actual_exit}"
            )));
        }
    }
    Ok(())
}

/// Check a submitted step-id list against the exact 8-fixture `GATE_QUAL_01_STEP_IDS` item-1 roster.
pub fn validate_qual_roster_completeness(submitted: &[&str]) -> Result<(), QualRefusal> {
    let mut seen = BTreeSet::new();
    for &step in submitted {
        if !seen.insert(step) {
            return Err(QualRefusal::proof_failed(format!(
                "duplicate step `{step}` in GATE-QUAL-01 roster"
            )));
        }
    }
    if submitted != GATE_QUAL_01_STEP_IDS {
        return Err(QualRefusal::proof_failed(
            "GATE-QUAL-01 item-1 roster membership or order mismatch",
        ));
    }
    Ok(())
}

// ============================================================================
// 6. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_qual_01_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_QUAL_01_MUTATED_CONTROL_IDS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-QUAL-01` M0 item 1 (8 frozen synthetic fixtures).
pub fn gate_qual_01_pinned_inputs() -> Vec<PinnedInput> {
    PINNED_GATE_QUAL_01_FIXTURES
        .iter()
        .map(|&(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect()
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateQual01V1`.
///
/// Consumes only `bundle.inputs` (verifying all 8 pinned item-1 fixture digests) and the
/// trust-root-validated typed `argv` (`--mode deterministic --cut <cut>`), evaluates all 8
/// item-1 fixtures plus `mutated-controls` from scratch, and returns 9 canonical `OutputDigest`s.
pub fn rerun_gate_qual_01_v1(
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
        detail: format!("failed parsing pinned GATE-QUAL-01 item-1 fixtures: {e}"),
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

    let mut outputs = Vec::with_capacity(GATE_QUAL_01_STEP_IDS.len() + 1);
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("case `{}` failed: {e}", fix.case_id),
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
