//! GATE-LOGI-02 M0 known-answer battery (`F01..F12`, 12/12 tiny integer-oracle families +
//! rounding adversary and mutated verifier controls).
//!
//! Std-only, zero-float verifier oracle (WP-10 / BD-021.13 / `fq-rmp`, plan §22.4, §22.5
//! `G-LOGI-2`, §22.8, `ADR-LOGI-04`, `ADJ-X4-2`, B4 §3.1, B4 §6.8). Keeps `fquarry-verify`'s
//! TCB free of `fquarry-core` and external TOML parsers (`G-SCOPE-1`, `ADR-VERIFY-06`).
//!
//! All quantities are exact integers (`dry st` on a stipulated 1:1 payable/dry basis) and all
//! monetary objectives and bounds are exact `i128` integer cents (or `i128` minor units in F11)
//! or canonical reduced `ExactGapRatio` values. No floating-point types appear anywhere in this
//! module.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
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

/// Canonical gate identifier for M0 integer logistics oracle known answers (§22.8, §45.3).
pub const GATE_LOGI_02_ID: &str = "GATE-LOGI-02";
/// Canonical step-roster identifier for `GATE-LOGI-02` M0.
pub const GATE_LOGI_02_ROSTER_ID: &str = "gate-logi-02-m0-v1";
/// Canonical M0 evidence cut for `GATE-LOGI-02`.
pub const GATE_LOGI_02_CUT: &str = "m0-gate-logi-02-cut-001";
/// Fixture schema version string.
pub const LOGI_INT_FIXTURE_SCHEMA_V1: &str = "fquarry.gate_logi_02.fixture.v1";

/// Optimality-tier gap threshold numerator (`1 / 10_000 = 10^-4`, §22.4, §22.8).
pub const OPTIMALITY_GAP_MAX_NUM: i128 = 1;
/// Optimality-tier gap threshold denominator (`10_000`).
pub const OPTIMALITY_GAP_MAX_DEN: u128 = 10_000;
/// Exact floor of `1 USD` expressed in integer cents for the §22.4 gap denominator.
pub const ONE_USD_IN_CENTS: i128 = 100;

/// App. I.3 refusal codes and exits used by `GATE-LOGI-02` (verified against `registries/refusals.toml`).
pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_104_EXIT: u8 = 3;
pub const FQUARRY_REF_117: &str = "FQUARRY-REF-117";
pub const FQUARRY_REF_117_EXIT: u8 = 3;
pub const FQUARRY_REF_434: &str = "FQUARRY-REF-434";
pub const FQUARRY_REF_434_EXIT: u8 = 4;
pub const FQUARRY_REF_435: &str = "FQUARRY-REF-435";
pub const FQUARRY_REF_435_EXIT: u8 = 8;
pub const FQUARRY_REF_446: &str = "FQUARRY-REF-446";
pub const FQUARRY_REF_446_EXIT: u8 = 4;
pub const FQUARRY_REF_455: &str = "FQUARRY-REF-455";
pub const FQUARRY_REF_455_EXIT: u8 = 4;

/// Registered refusal-code/exit pairs required by BD-021.13 (`fq-rmp` + `#42232`).
pub const REGISTERED_LOGI_INT_REFUSALS: [(&str, u8); 6] = [
    (FQUARRY_REF_104, FQUARRY_REF_104_EXIT),
    (FQUARRY_REF_117, FQUARRY_REF_117_EXIT),
    (FQUARRY_REF_434, FQUARRY_REF_434_EXIT),
    (FQUARRY_REF_435, FQUARRY_REF_435_EXIT),
    (FQUARRY_REF_446, FQUARRY_REF_446_EXIT),
    (FQUARRY_REF_455, FQUARRY_REF_455_EXIT),
];

/// Exact 12-family M0 stage roster step IDs in canonical order (`F01..F12`).
pub const GATE_LOGI_02_STEP_IDS: [&str; 12] = [
    "f01-signed-balances",
    "f02-ties",
    "f03-capacity",
    "f04-coproducts",
    "f05-storage",
    "f06-batch",
    "f07-shortage",
    "f08-scales",
    "f09-objective",
    "f10-infeasible-routes",
    "f11-overflow",
    "f12-unbounded",
];

/// Exact 12 family IDs in canonical order.
pub const GATE_LOGI_02_FAMILY_IDS: [&str; 12] = [
    "F01", "F02", "F03", "F04", "F05", "F06", "F07", "F08", "F09", "F10", "F11", "F12",
];

/// Five registered mutated verifier controls (4 AC controls + rounding adversary control).
pub const GATE_LOGI_02_MUTATED_CONTROL_IDS: [&str; 5] = [
    "drop-family-from-bundle",
    "alter-f03-expected-cost",
    "f09-invalid-800-bound",
    "duplicate-family-step",
    "rounding-adversary-slot-breach",
];

/// Pinned offline fixture bytes for `F01..F12` (`RegisteredEntryPoint::BuiltinGateLogi02V1`).
pub const PINNED_GATE_LOGI_02_FIXTURES: [(&str, &str); 12] = [
    (
        "f01-signed-balances",
        include_str!("../../fixtures/known_answers/gate-logi-02/f01-signed-balances.toml"),
    ),
    (
        "f02-ties",
        include_str!("../../fixtures/known_answers/gate-logi-02/f02-ties.toml"),
    ),
    (
        "f03-capacity",
        include_str!("../../fixtures/known_answers/gate-logi-02/f03-capacity.toml"),
    ),
    (
        "f04-coproducts",
        include_str!("../../fixtures/known_answers/gate-logi-02/f04-coproducts.toml"),
    ),
    (
        "f05-storage",
        include_str!("../../fixtures/known_answers/gate-logi-02/f05-storage.toml"),
    ),
    (
        "f06-batch",
        include_str!("../../fixtures/known_answers/gate-logi-02/f06-batch.toml"),
    ),
    (
        "f07-shortage",
        include_str!("../../fixtures/known_answers/gate-logi-02/f07-shortage.toml"),
    ),
    (
        "f08-scales",
        include_str!("../../fixtures/known_answers/gate-logi-02/f08-scales.toml"),
    ),
    (
        "f09-objective",
        include_str!("../../fixtures/known_answers/gate-logi-02/f09-objective.toml"),
    ),
    (
        "f10-infeasible-routes",
        include_str!("../../fixtures/known_answers/gate-logi-02/f10-infeasible-routes.toml"),
    ),
    (
        "f11-overflow",
        include_str!("../../fixtures/known_answers/gate-logi-02/f11-overflow.toml"),
    ),
    (
        "f12-unbounded",
        include_str!("../../fixtures/known_answers/gate-logi-02/f12-unbounded.toml"),
    ),
];

/// Pinned offline fixture bytes for the rounding adversary ("two products competing for the
/// last truck slot", plan §22.8, Agent Mail `#42232`).
pub const PINNED_ROUNDING_ADVERSARY_FIXTURE: (&str, &str) = (
    "rounding-adversary",
    include_str!("../../fixtures/known_answers/gate-logi-02/rounding-adversary.toml"),
);

// ============================================================================
// 1. Typed refusal / error carrier
// ============================================================================

/// Typed battery refusal carrying its registered App. I.3 refusal code and exit code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogiIntRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl LogiIntRefusal {
    pub fn new(code: impl Into<String>, exit_code: u8, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            exit_code,
            detail: detail.into(),
        }
    }

    pub fn money_overflow(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_104, FQUARRY_REF_104_EXIT, detail)
    }

    pub fn negative_mass(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_117, FQUARRY_REF_117_EXIT, detail)
    }

    pub fn headroom_breach(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_434, FQUARRY_REF_434_EXIT, detail)
    }

    pub fn certificate_failed(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_435, FQUARRY_REF_435_EXIT, detail)
    }

    pub fn reverse_custody_unresolved(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_446, FQUARRY_REF_446_EXIT, detail)
    }

    pub fn missing_bounds(detail: impl Into<String>) -> Self {
        Self::new(FQUARRY_REF_455, FQUARRY_REF_455_EXIT, detail)
    }
}

impl fmt::Display for LogiIntRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for LogiIntRefusal {}

// ============================================================================
// 2. Exact rational arithmetic & §22.4 gap calculation (zero floats)
// ============================================================================

/// Reduced canonical exact rational `num / den` (`den > 0`, `gcd(|num|, den) == 1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExactGapRatio {
    num: i128,
    den: u128,
}

impl ExactGapRatio {
    /// Construct a reduced canonical ratio, refusing zero denominator with `FQUARRY-REF-104`.
    pub fn new(num: i128, den: u128) -> Result<Self, LogiIntRefusal> {
        if den == 0 {
            return Err(LogiIntRefusal::money_overflow(
                "ExactGapRatio denominator must be positive",
            ));
        }
        if num == 0 {
            return Ok(Self { num: 0, den: 1 });
        }
        let abs_num = num.unsigned_abs();
        let g = gcd_u128(abs_num, den);
        let reduced_den = den / g;
        let reduced_abs = abs_num / g;
        let reduced_num = if num < 0 {
            let signed = i128::try_from(reduced_abs).map_err(|_| {
                LogiIntRefusal::money_overflow("ExactGapRatio negative numerator out of i128")
            })?;
            signed.checked_neg().ok_or_else(|| {
                LogiIntRefusal::money_overflow("ExactGapRatio numerator negation overflow")
            })?
        } else {
            i128::try_from(reduced_abs).map_err(|_| {
                LogiIntRefusal::money_overflow("ExactGapRatio numerator out of i128")
            })?
        };
        Ok(Self {
            num: reduced_num,
            den: reduced_den,
        })
    }

    pub const fn zero() -> Self {
        Self { num: 0, den: 1 }
    }

    pub const fn from_int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    pub fn from_cents_as_usd(cents: i128) -> Result<Self, LogiIntRefusal> {
        Self::new(cents, ONE_USD_IN_CENTS as u128)
    }

    pub const fn num(self) -> i128 {
        self.num
    }

    pub const fn den(self) -> u128 {
        self.den
    }

    pub fn abs(self) -> Result<Self, LogiIntRefusal> {
        if self.num >= 0 {
            Ok(self)
        } else {
            let neg = self.num.checked_neg().ok_or_else(|| {
                LogiIntRefusal::money_overflow("ExactGapRatio::abs overflow on i128::MIN")
            })?;
            Ok(Self {
                num: neg,
                den: self.den,
            })
        }
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, LogiIntRefusal> {
        let g = gcd_u128(self.den, rhs.den);
        let scale_l = rhs.den / g;
        let scale_r = self.den / g;
        let scale_l_i = i128::try_from(scale_l).map_err(|_| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_sub scale overflow")
        })?;
        let scale_r_i = i128::try_from(scale_r).map_err(|_| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_sub scale overflow")
        })?;
        let lhs_n = self.num.checked_mul(scale_l_i).ok_or_else(|| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_sub numerator overflow")
        })?;
        let rhs_n = rhs.num.checked_mul(scale_r_i).ok_or_else(|| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_sub numerator overflow")
        })?;
        let num = lhs_n.checked_sub(rhs_n).ok_or_else(|| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_sub subtraction overflow")
        })?;
        let den = self.den.checked_mul(scale_l).ok_or_else(|| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_sub denominator overflow")
        })?;
        Self::new(num, den)
    }

    pub fn checked_div(self, rhs: Self) -> Result<Self, LogiIntRefusal> {
        if rhs.num == 0 {
            return Err(LogiIntRefusal::money_overflow(
                "ExactGapRatio::checked_div division by zero",
            ));
        }
        // Reduce cross-factors before multiplying so large ratios avoid overflow.
        let a_abs = self.num.unsigned_abs();
        let b_abs = rhs.num.unsigned_abs();
        let g1 = gcd_u128(a_abs, b_abs);
        let g2 = gcd_u128(self.den, rhs.den);
        let n_u = (a_abs / g1).checked_mul(rhs.den / g2).ok_or_else(|| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_div num overflow")
        })?;
        let d_u = (self.den / g2).checked_mul(b_abs / g1).ok_or_else(|| {
            LogiIntRefusal::money_overflow("ExactGapRatio::checked_div den overflow")
        })?;
        let negative = (self.num < 0) ^ (rhs.num < 0);
        let signed_n = if negative {
            let s = i128::try_from(n_u).map_err(|_| {
                LogiIntRefusal::money_overflow("ExactGapRatio::checked_div signed overflow")
            })?;
            s.checked_neg().ok_or_else(|| {
                LogiIntRefusal::money_overflow("ExactGapRatio::checked_div neg overflow")
            })?
        } else {
            i128::try_from(n_u).map_err(|_| {
                LogiIntRefusal::money_overflow("ExactGapRatio::checked_div signed overflow")
            })?
        };
        Self::new(signed_n, d_u)
    }

    pub fn cmp_exact(self, other: Self) -> Result<Ordering, LogiIntRefusal> {
        if self.num < 0 && other.num >= 0 {
            return Ok(Ordering::Less);
        }
        if self.num >= 0 && other.num < 0 {
            return Ok(Ordering::Greater);
        }
        let g = gcd_u128(self.den, other.den);
        let lhs_abs = self
            .num
            .unsigned_abs()
            .checked_mul(other.den / g)
            .ok_or_else(|| LogiIntRefusal::money_overflow("ExactGapRatio::cmp_exact overflow"))?;
        let rhs_abs = other
            .num
            .unsigned_abs()
            .checked_mul(self.den / g)
            .ok_or_else(|| LogiIntRefusal::money_overflow("ExactGapRatio::cmp_exact overflow"))?;
        if self.num < 0 {
            Ok(rhs_abs.cmp(&lhs_abs))
        } else {
            Ok(lhs_abs.cmp(&rhs_abs))
        }
    }

    pub fn max_exact(self, other: Self) -> Result<Self, LogiIntRefusal> {
        if self.cmp_exact(other)? == Ordering::Less {
            Ok(other)
        } else {
            Ok(self)
        }
    }

    /// True iff `0 <= self <= 1/10_000` (`10^-4`, §22.4 & §22.8).
    pub fn is_within_optimality_bound(self) -> Result<bool, LogiIntRefusal> {
        if self.num < 0 {
            return Ok(false);
        }
        if self.num == 0 {
            return Ok(true);
        }
        // Check `num / den <= 1 / 10_000` <=> `num * 10_000 <= den`.
        let lhs = self
            .num
            .unsigned_abs()
            .checked_mul(OPTIMALITY_GAP_MAX_DEN)
            .ok_or_else(|| LogiIntRefusal::money_overflow("optimality gap comparison overflow"))?;
        let rhs = self
            .den
            .checked_mul(OPTIMALITY_GAP_MAX_NUM as u128)
            .ok_or_else(|| LogiIntRefusal::money_overflow("optimality gap comparison overflow"))?;
        Ok(lhs <= rhs)
    }

    pub fn canonical_string(self) -> String {
        format!("{}/{}", self.num, self.den)
    }
}

impl fmt::Display for ExactGapRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

/// Compute the §22.4 minimization optimality gap `g = (U - L) / max(1 USD, |U|, |L|)` over
/// exact rational USD amounts. Refuses `L > U` with `FQUARRY-REF-435` (exit 8).
pub fn compute_optimality_gap_usd(
    u_usd: ExactGapRatio,
    l_usd: ExactGapRatio,
) -> Result<ExactGapRatio, LogiIntRefusal> {
    match u_usd.cmp_exact(l_usd)? {
        Ordering::Less => Err(LogiIntRefusal::certificate_failed(format!(
            "invalid lower bound L={l_usd} exceeds feasible objective U={u_usd}"
        ))),
        Ordering::Equal => Ok(ExactGapRatio::zero()),
        Ordering::Greater => {
            let diff = u_usd.checked_sub(l_usd)?;
            let one = ExactGapRatio::from_int(1);
            let denom = one.max_exact(u_usd.abs()?)?.max_exact(l_usd.abs()?)?;
            diff.checked_div(denom)
        }
    }
}

/// Compute the §22.4 minimization optimality gap `g = (U - L) / max(100 cents, |U|, |L|)` over
/// exact integer cents (`1 USD = 100 cents`). Refuses `L > U` with `FQUARRY-REF-435` (exit 8).
pub fn compute_optimality_gap_cents(
    u_cents: i128,
    l_cents: i128,
) -> Result<ExactGapRatio, LogiIntRefusal> {
    if l_cents > u_cents {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "invalid lower bound L={l_cents} cents exceeds feasible objective U={u_cents} cents"
        )));
    }
    if u_cents == l_cents {
        return Ok(ExactGapRatio::zero());
    }
    let diff = u_cents
        .checked_sub(l_cents)
        .ok_or_else(|| LogiIntRefusal::money_overflow("gap difference overflow"))?;
    let denom = (ONE_USD_IN_CENTS as u128)
        .max(u_cents.unsigned_abs())
        .max(l_cents.unsigned_abs());
    ExactGapRatio::new(diff, denom)
}

/// Enforce the §22.4/§22.8 optimality-tier gap bound (`g <= 1/10_000`), refusing any larger
/// gap with `FQUARRY-REF-435` (exit 8).
pub fn require_within_optimality_bound(gap: ExactGapRatio) -> Result<(), LogiIntRefusal> {
    if !gap.is_within_optimality_bound()? {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "optimality gap {gap} exceeds 1/10000 optimality-tier bound"
        )));
    }
    Ok(())
}

// ============================================================================
// 3. Domain types & independent verification / enumeration routines
// ============================================================================

/// Outcome classification for a GATE-LOGI-02 family evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SolveStatus {
    Optimal,
    OptimalWithShortage,
    DiscreteFeasibleGapWithheld,
    Infeasible,
    Unbounded,
    OverflowI64ExactI128,
    Refused,
}

impl SolveStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Optimal => "Optimal",
            Self::OptimalWithShortage => "OptimalWithShortage",
            Self::DiscreteFeasibleGapWithheld => "DiscreteFeasibleGapWithheld",
            Self::Infeasible => "Infeasible",
            Self::Unbounded => "Unbounded",
            Self::OverflowI64ExactI128 => "OverflowI64ExactI128",
            Self::Refused => "Refused",
        }
    }

    pub fn parse(s: &str) -> Result<Self, LogiIntRefusal> {
        match s {
            "Optimal" => Ok(Self::Optimal),
            "OptimalWithShortage" => Ok(Self::OptimalWithShortage),
            "DiscreteFeasibleGapWithheld" => Ok(Self::DiscreteFeasibleGapWithheld),
            "Infeasible" => Ok(Self::Infeasible),
            "Unbounded" => Ok(Self::Unbounded),
            "OverflowI64ExactI128" => Ok(Self::OverflowI64ExactI128),
            "Refused" => Ok(Self::Refused),
            other => Err(LogiIntRefusal::certificate_failed(format!(
                "unknown SolveStatus `{other}`"
            ))),
        }
    }
}

/// Signed node balance (`> 0` supply, `< 0` demand, `== 0` transshipment) in dry st.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeBalance {
    pub id: String,
    pub balance: i64,
}

/// Directed network arc with exact integer capacity (`None` = uncapped) and `i128` unit cost.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkArc {
    pub id: String,
    pub from: String,
    pub to: String,
    pub capacity: Option<u64>,
    pub unit_cost_cents: i128,
}

/// Signed-node-balance integer min-cost flow instance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedNetworkProblem {
    pub nodes: Vec<NodeBalance>,
    pub arcs: Vec<NetworkArc>,
}

/// Transport-order instance with explicit demand cell and optional shortage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportOrderProblem {
    pub requested_dry_st: Option<u64>,
    pub outside_supply_dry_st: u64,
    pub arcs: Vec<NetworkArc>,
}

/// Multi-source / multi-sink bipartite transport instance (used for property tests and
/// multi-sink min-cost verification).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BipartiteTransportProblem {
    pub sources: Vec<(String, u64)>,
    pub sinks: Vec<(String, u64)>,
    pub arcs: Vec<NetworkArc>,
}

/// Demand-cell conservation record (§22.4): `fulfilled + outside + shortage == requested`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemandCellBalance {
    pub fulfilled: u64,
    pub outside: u64,
    pub shortage: u64,
    pub requested: u64,
}

/// Raw adapter edge weight input for the E557 guard (`B4 §3.1 line 102`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EdgeWeightInput {
    Valid(i128),
    Missing,
    Negative(i128),
    NonFinite(String),
}

/// G-LOGI-2 solver certificate declaring feasible objective, bound, discrete feasibility,
/// remaining gap, and canonical sorted flows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SolverCertificate {
    pub status: SolveStatus,
    pub flows: BTreeMap<String, i64>,
    pub feasible_objective_cents: Option<i128>,
    pub lower_bound_cents: Option<i128>,
    pub discrete_gap_cents: Option<i128>,
    pub gap: ExactGapRatio,
    pub within_optimality_gap: bool,
    pub discrete_feasible: bool,
    pub demand_balance: Option<DemandCellBalance>,
    pub optimal_solution_count: u64,
    pub refusal_code: Option<String>,
    pub refusal_exit: Option<u8>,
}

/// Validate a raw adapter edge weight (E557, `B4 §3.1 line 102`).
/// Missing, negative, or non-finite weights are refused with `FQUARRY-REF-435` (exit 8) and
/// NEVER defaulted to `1.0`.
pub fn validate_edge_weight(
    arc_id: &str,
    weight: &EdgeWeightInput,
) -> Result<i128, LogiIntRefusal> {
    match weight {
        EdgeWeightInput::Valid(w) if *w >= 0 => Ok(*w),
        EdgeWeightInput::Valid(w) => Err(LogiIntRefusal::certificate_failed(format!(
            "edge `{arc_id}` carries negative cost weight {w}; refused at adapter (never defaulted)"
        ))),
        EdgeWeightInput::Missing => Err(LogiIntRefusal::certificate_failed(format!(
            "edge `{arc_id}` is missing weight; refused at adapter (never defaulted to 1.0)"
        ))),
        EdgeWeightInput::Negative(w) => Err(LogiIntRefusal::certificate_failed(format!(
            "edge `{arc_id}` has negative weight {w}; refused at adapter"
        ))),
        EdgeWeightInput::NonFinite(label) => Err(LogiIntRefusal::certificate_failed(format!(
            "edge `{arc_id}` has non-finite weight `{label}`; refused at adapter"
        ))),
    }
}

/// Independently verify the §22.4 demand-cell balance `fulfilled + outside + shortage == requested`
/// and reject fabricated `requested` or hidden shortages with `FQUARRY-REF-435` (exit 8).
pub fn validate_demand_cell_balance(
    reported: &DemandCellBalance,
    actual_requested: u64,
    max_feasible_fulfilled: u64,
    available_outside: u64,
) -> Result<(), LogiIntRefusal> {
    if reported.requested != actual_requested {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "demand-cell requested mismatch: reported {}, actual {} (hidden shortage)",
            reported.requested, actual_requested
        )));
    }
    if reported.fulfilled > max_feasible_fulfilled {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "demand-cell fulfilled {} exceeds physically feasible capacity {}",
            reported.fulfilled, max_feasible_fulfilled
        )));
    }
    if reported.outside > available_outside {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "demand-cell outside {} exceeds available outside supply {}",
            reported.outside, available_outside
        )));
    }
    let lhs = u128::from(reported.fulfilled)
        + u128::from(reported.outside)
        + u128::from(reported.shortage);
    if lhs != u128::from(reported.requested) {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "demand-cell balance violated: {} + {} + {} != {}",
            reported.fulfilled, reported.outside, reported.shortage, reported.requested
        )));
    }
    Ok(())
}

/// Canonicalize a signed network by sorting nodes and arcs by ID and validating uniqueness.
fn canonicalize_signed_network(
    problem: &SignedNetworkProblem,
) -> Result<(Vec<NodeBalance>, Vec<NetworkArc>), LogiIntRefusal> {
    let mut nodes = problem.nodes.clone();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    for w in nodes.windows(2) {
        if w[0].id == w[1].id {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate node id `{}`",
                w[0].id
            )));
        }
    }
    let node_ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let mut arcs = problem.arcs.clone();
    arcs.sort_by(|a, b| a.id.cmp(&b.id));
    for w in arcs.windows(2) {
        if w[0].id == w[1].id {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate arc id `{}`",
                w[0].id
            )));
        }
    }
    for arc in &arcs {
        if !node_ids.contains(arc.from.as_str()) || !node_ids.contains(arc.to.as_str()) {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "arc `{}` references unknown endpoint `{}` -> `{}`",
                arc.id, arc.from, arc.to
            )));
        }
    }
    Ok((nodes, arcs))
}

/// Independently check arc bounds, non-negative integer mass, exact node conservation, and
/// wide-integer (`i128`) objective recomputation on a signed network.
///
/// - Any negative flow refuses `FQUARRY-REF-117` (exit 3).
/// - Any capacity exceedance refuses `FQUARRY-REF-435` (exit 8) naming the first failed resource.
/// - Any conservation breach refuses `FQUARRY-REF-435` (exit 8).
/// - Any `i128` overflow refuses `FQUARRY-REF-104` (exit 3).
pub fn check_signed_network_flows(
    problem: &SignedNetworkProblem,
    flows: &BTreeMap<String, i64>,
) -> Result<i128, LogiIntRefusal> {
    let (nodes, arcs) = canonicalize_signed_network(problem)?;
    let arc_ids: BTreeSet<&str> = arcs.iter().map(|a| a.id.as_str()).collect();
    for (arc_id, &flow) in flows {
        if flow < 0 {
            return Err(LogiIntRefusal::negative_mass(format!(
                "negative flow {flow} on arc `{arc_id}`"
            )));
        }
        if !arc_ids.contains(arc_id.as_str()) {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "flow references unknown arc `{arc_id}`"
            )));
        }
    }

    let mut net_out: BTreeMap<&str, i128> = nodes.iter().map(|n| (n.id.as_str(), 0i128)).collect();
    let mut objective: i128 = 0;

    for arc in &arcs {
        let f = flows.get(&arc.id).copied().unwrap_or(0);
        if f < 0 {
            return Err(LogiIntRefusal::negative_mass(format!(
                "negative flow {f} on arc `{}`",
                arc.id
            )));
        }
        let f_u = u64::try_from(f).map_err(|_| {
            LogiIntRefusal::negative_mass(format!("negative flow {f} on arc `{}`", arc.id))
        })?;
        if let Some(cap) = arc.capacity
            && f_u > cap
        {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "first failed resource `{}:release_cap={cap}`: flow {f_u} exceeds capacity {cap}",
                arc.id
            )));
        }
        let f_i = i128::from(f);
        *net_out.get_mut(arc.from.as_str()).expect("node exists") += f_i;
        *net_out.get_mut(arc.to.as_str()).expect("node exists") -= f_i;

        let term = f_i.checked_mul(arc.unit_cost_cents).ok_or_else(|| {
            LogiIntRefusal::money_overflow(format!(
                "i128 multiplication overflow on arc `{}` ({f_i} * {})",
                arc.id, arc.unit_cost_cents
            ))
        })?;
        objective = objective.checked_add(term).ok_or_else(|| {
            LogiIntRefusal::money_overflow(format!(
                "i128 objective addition overflow at arc `{}`",
                arc.id
            ))
        })?;
    }

    for node in &nodes {
        let actual = net_out[node.id.as_str()];
        let expected = i128::from(node.balance);
        if actual != expected {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "conservation failed at node `{}`: net outflow {actual} != balance {expected}",
                node.id
            )));
        }
    }

    Ok(objective)
}

/// Checked `i64` objective recomputation. Refuses `FQUARRY-REF-104` (exit 3) whenever any
/// arc product or sum overflows `i64` (used by F11).
pub fn recompute_objective_i64_checked(
    flows: &BTreeMap<String, i64>,
    arcs: &[NetworkArc],
) -> Result<i64, LogiIntRefusal> {
    let mut total: i64 = 0;
    for arc in arcs {
        let f = flows.get(&arc.id).copied().unwrap_or(0);
        if f < 0 {
            return Err(LogiIntRefusal::negative_mass(format!(
                "negative flow {f} on arc `{}`",
                arc.id
            )));
        }
        let unit_i64 = i64::try_from(arc.unit_cost_cents).map_err(|_| {
            LogiIntRefusal::money_overflow(format!(
                "unit cost {} on arc `{}` overflows i64",
                arc.unit_cost_cents, arc.id
            ))
        })?;
        let term = f.checked_mul(unit_i64).ok_or_else(|| {
            LogiIntRefusal::money_overflow(format!(
                "i64 objective multiplication overflow on arc `{}` ({f} * {unit_i64})",
                arc.id
            ))
        })?;
        total = total.checked_add(term).ok_or_else(|| {
            LogiIntRefusal::money_overflow(format!(
                "i64 objective addition overflow on arc `{}`",
                arc.id
            ))
        })?;
    }
    Ok(total)
}

/// Check a backend-reported objective against the verifier's independently recomputed `i128`
/// exact objective. Refuses mismatches (including wrapped `i64` values) with `FQUARRY-REF-435`
/// (exit 8).
pub fn check_candidate_objective_against_i128(
    reported_objective: i128,
    exact_i128: i128,
) -> Result<(), LogiIntRefusal> {
    if reported_objective != exact_i128 {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "candidate reported objective {reported_objective} != independently recomputed exact i128 {exact_i128}"
        )));
    }
    Ok(())
}

/// Detect any directed negative-cost cycle formed exclusively by uncapped (`capacity = None`)
/// arcs using exact integer Bellman-Ford. Returns the canonical arc IDs on the cycle if one
/// exists.
pub fn detect_uncapped_negative_cycle(arcs: &[NetworkArc]) -> Option<Vec<String>> {
    let mut node_set = BTreeSet::new();
    let mut uncapped: Vec<&NetworkArc> = Vec::new();
    for arc in arcs {
        if arc.capacity.is_none() {
            node_set.insert(arc.from.as_str());
            node_set.insert(arc.to.as_str());
            uncapped.push(arc);
        }
    }
    if uncapped.is_empty() {
        return None;
    }
    uncapped.sort_by(|a, b| a.id.cmp(&b.id));
    let nodes: Vec<&str> = node_set.into_iter().collect();
    let n = nodes.len();
    let idx: BTreeMap<&str, usize> = nodes.iter().enumerate().map(|(i, &s)| (s, i)).collect();

    let mut dist = vec![0i128; n];
    let mut pred_arc: Vec<Option<usize>> = vec![None; n];
    let mut updated_node: Option<usize> = None;

    for iter in 0..n {
        updated_node = None;
        for (ai, arc) in uncapped.iter().enumerate() {
            let u = idx[arc.from.as_str()];
            let v = idx[arc.to.as_str()];
            if let Some(cand) = dist[u].checked_add(arc.unit_cost_cents)
                && cand < dist[v]
            {
                dist[v] = cand;
                pred_arc[v] = Some(ai);
                if iter == n - 1 {
                    updated_node = Some(v);
                }
            }
        }
    }

    let mut cur = updated_node?;
    for _ in 0..n {
        if let Some(ai) = pred_arc[cur] {
            cur = idx[uncapped[ai].from.as_str()];
        }
    }
    let start = cur;
    let mut cycle_arcs = Vec::new();
    while let Some(ai) = pred_arc[cur] {
        cycle_arcs.push(uncapped[ai].id.clone());
        cur = idx[uncapped[ai].from.as_str()];
        if cur == start || cycle_arcs.len() > n {
            break;
        }
    }
    cycle_arcs.sort();
    Some(cycle_arcs)
}

/// Exhaustive integer enumerator over a tiny signed-node-balance network (`ADR-LOGI-04`).
///
/// Enumerates all feasible integer flow vectors, counts exact optimal ties, breaks ties
/// deterministically by maximizing flow on the lexicographically lowest arc ID first, and
/// recomputes the winning objective in `i128`.
pub fn enumerate_signed_network(
    problem: &SignedNetworkProblem,
) -> Result<SolverCertificate, LogiIntRefusal> {
    let (nodes, arcs) = canonicalize_signed_network(problem)?;
    if detect_uncapped_negative_cycle(&arcs).is_some() {
        return Ok(SolverCertificate {
            status: SolveStatus::Unbounded,
            flows: BTreeMap::new(),
            feasible_objective_cents: None,
            lower_bound_cents: None,
            discrete_gap_cents: None,
            gap: ExactGapRatio::zero(),
            within_optimality_gap: false,
            discrete_feasible: false,
            demand_balance: None,
            optimal_solution_count: 0,
            refusal_code: None,
            refusal_exit: None,
        });
    }

    let balance_sum: i128 = nodes.iter().map(|n| i128::from(n.balance)).sum();
    if balance_sum != 0 {
        return Ok(SolverCertificate {
            status: SolveStatus::Infeasible,
            flows: BTreeMap::new(),
            feasible_objective_cents: None,
            lower_bound_cents: None,
            discrete_gap_cents: None,
            gap: ExactGapRatio::zero(),
            within_optimality_gap: false,
            discrete_feasible: false,
            demand_balance: None,
            optimal_solution_count: 0,
            refusal_code: None,
            refusal_exit: None,
        });
    }

    let node_idx: BTreeMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let total_supply: u64 = nodes
        .iter()
        .filter(|n| n.balance > 0)
        .map(|n| u64::try_from(n.balance).unwrap_or(0))
        .sum();

    let arc_from: Vec<usize> = arcs.iter().map(|a| node_idx[a.from.as_str()]).collect();
    let arc_to: Vec<usize> = arcs.iter().map(|a| node_idx[a.to.as_str()]).collect();
    let arc_caps: Vec<u64> = arcs
        .iter()
        .map(|a| a.capacity.unwrap_or(total_supply))
        .collect();

    // Precompute suffix upper bounds on remaining outgoing/incoming capacity per node for sound
    // exact pruning (prunes only states that are provably infeasible; visits every feasible state).
    let n_nodes = nodes.len();
    let m = arcs.len();
    let mut suffix_out = vec![vec![0u128; n_nodes]; m + 1];
    let mut suffix_in = vec![vec![0u128; n_nodes]; m + 1];
    for idx in (0..m).rev() {
        suffix_out[idx] = suffix_out[idx + 1].clone();
        suffix_in[idx] = suffix_in[idx + 1].clone();
        suffix_out[idx][arc_from[idx]] += u128::from(arc_caps[idx]);
        suffix_in[idx][arc_to[idx]] += u128::from(arc_caps[idx]);
    }

    struct EnumState {
        best_cost: Option<i128>,
        best_flows: Vec<i64>,
        opt_count: u64,
    }

    struct EnumCtx<'a> {
        arcs: &'a [NetworkArc],
        arc_from: &'a [usize],
        arc_to: &'a [usize],
        arc_caps: &'a [u64],
        suffix_out: &'a [Vec<u128>],
        suffix_in: &'a [Vec<u128>],
    }

    fn dfs_clean(
        ctx: &EnumCtx<'_>,
        idx: usize,
        rem_bal: &mut [i128],
        cur_flows: &mut [i64],
        cur_cost: i128,
        state: &mut EnumState,
    ) -> Result<(), LogiIntRefusal> {
        for (ni, &need) in rem_bal.iter().enumerate() {
            if need > 0 && (need as u128) > ctx.suffix_out[idx][ni] {
                return Ok(());
            }
            if need < 0 && need.unsigned_abs() > ctx.suffix_in[idx][ni] {
                return Ok(());
            }
        }
        if idx == ctx.arcs.len() {
            if rem_bal.iter().all(|&b| b == 0) {
                match state.best_cost {
                    None => {
                        state.best_cost = Some(cur_cost);
                        state.best_flows = cur_flows.to_vec();
                        state.opt_count = 1;
                    }
                    Some(best) if cur_cost < best => {
                        state.best_cost = Some(cur_cost);
                        state.best_flows = cur_flows.to_vec();
                        state.opt_count = 1;
                    }
                    Some(best) if cur_cost == best => {
                        state.opt_count = state.opt_count.saturating_add(1);
                        if &*cur_flows > state.best_flows.as_slice() {
                            state.best_flows = cur_flows.to_vec();
                        }
                    }
                    Some(_) => {}
                }
            }
            return Ok(());
        }

        let u = ctx.arc_from[idx];
        let v = ctx.arc_to[idx];
        let cap = ctx.arc_caps[idx];
        for f in (0..=cap).rev() {
            let f_i128 = i128::from(f);
            let f_i64 = i64::try_from(f).map_err(|_| {
                LogiIntRefusal::money_overflow("flow exceeds i64 range in enumerator")
            })?;
            let term = f_i128
                .checked_mul(ctx.arcs[idx].unit_cost_cents)
                .ok_or_else(|| LogiIntRefusal::money_overflow("i128 overflow in enumerator"))?;
            let next_cost = cur_cost
                .checked_add(term)
                .ok_or_else(|| LogiIntRefusal::money_overflow("i128 overflow in enumerator"))?;
            rem_bal[u] -= f_i128;
            rem_bal[v] += f_i128;
            cur_flows[idx] = f_i64;
            dfs_clean(ctx, idx + 1, rem_bal, cur_flows, next_cost, state)?;
            rem_bal[u] += f_i128;
            rem_bal[v] -= f_i128;
        }
        Ok(())
    }

    let ctx = EnumCtx {
        arcs: &arcs,
        arc_from: &arc_from,
        arc_to: &arc_to,
        arc_caps: &arc_caps,
        suffix_out: &suffix_out,
        suffix_in: &suffix_in,
    };
    let mut rem_bal: Vec<i128> = nodes.iter().map(|n| i128::from(n.balance)).collect();
    let mut cur_flows = vec![0i64; m];
    let mut state = EnumState {
        best_cost: None,
        best_flows: Vec::new(),
        opt_count: 0,
    };
    dfs_clean(&ctx, 0, &mut rem_bal, &mut cur_flows, 0, &mut state)?;

    let Some(best_cost) = state.best_cost else {
        return Ok(SolverCertificate {
            status: SolveStatus::Infeasible,
            flows: BTreeMap::new(),
            feasible_objective_cents: None,
            lower_bound_cents: None,
            discrete_gap_cents: None,
            gap: ExactGapRatio::zero(),
            within_optimality_gap: false,
            discrete_feasible: false,
            demand_balance: None,
            optimal_solution_count: 0,
            refusal_code: None,
            refusal_exit: None,
        });
    };

    let mut flow_map = BTreeMap::new();
    for (arc, &f) in arcs.iter().zip(state.best_flows.iter()) {
        flow_map.insert(arc.id.clone(), f);
    }
    // Independently re-verify the enumerated flows before issuing the certificate.
    let recomputed = check_signed_network_flows(problem, &flow_map)?;
    check_candidate_objective_against_i128(best_cost, recomputed)?;
    let gap = compute_optimality_gap_cents(recomputed, recomputed)?;

    Ok(SolverCertificate {
        status: SolveStatus::Optimal,
        flows: flow_map,
        feasible_objective_cents: Some(recomputed),
        lower_bound_cents: Some(recomputed),
        discrete_gap_cents: Some(0),
        gap,
        within_optimality_gap: gap.is_within_optimality_bound()?,
        discrete_feasible: true,
        demand_balance: None,
        optimal_solution_count: state.opt_count,
        refusal_code: None,
        refusal_exit: None,
    })
}

/// Enumerate exact integer minimum-cost fulfillment for a single-sink transport order,
/// surfacing explicit shortage if aggregate supply is below `requested_dry_st`.
/// Refuses `requested_dry_st == None` BEFORE solving with `FQUARRY-REF-455` (exit 4).
pub fn enumerate_transport_order(
    problem: &TransportOrderProblem,
) -> Result<SolverCertificate, LogiIntRefusal> {
    let Some(requested) = problem.requested_dry_st else {
        return Err(LogiIntRefusal::missing_bounds(
            "transport order missing supported demand bound (requested_dry_st is None)",
        ));
    };
    if detect_uncapped_negative_cycle(&problem.arcs).is_some() {
        return Ok(SolverCertificate {
            status: SolveStatus::Unbounded,
            flows: BTreeMap::new(),
            feasible_objective_cents: None,
            lower_bound_cents: None,
            discrete_gap_cents: None,
            gap: ExactGapRatio::zero(),
            within_optimality_gap: false,
            discrete_feasible: false,
            demand_balance: None,
            optimal_solution_count: 0,
            refusal_code: None,
            refusal_exit: None,
        });
    }

    let mut arcs = problem.arcs.clone();
    arcs.sort_by(|a, b| a.id.cmp(&b.id));
    for w in arcs.windows(2) {
        if w[0].id == w[1].id {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate arc id `{}`",
                w[0].id
            )));
        }
    }

    let caps: Vec<u64> = arcs
        .iter()
        .map(|a| a.capacity.unwrap_or(requested))
        .collect();
    let total_cap: u128 = caps.iter().map(|&c| u128::from(c)).sum();
    let target_fulfilled = u64::try_from(total_cap.min(u128::from(requested))).unwrap_or(requested);
    let remaining_after_own = requested.saturating_sub(target_fulfilled);
    let outside = remaining_after_own.min(problem.outside_supply_dry_st);
    let shortage = requested
        .saturating_sub(target_fulfilled)
        .saturating_sub(outside);

    let m = arcs.len();
    let mut suffix_cap = vec![0u128; m + 1];
    for idx in (0..m).rev() {
        suffix_cap[idx] = suffix_cap[idx + 1] + u128::from(caps[idx]);
    }

    struct OrderCtx<'a> {
        arcs: &'a [NetworkArc],
        caps: &'a [u64],
        suffix_cap: &'a [u128],
    }

    struct OrderState {
        best_cost: Option<i128>,
        best_flows: Vec<i64>,
        opt_count: u64,
    }

    fn dfs_order(
        ctx: &OrderCtx<'_>,
        idx: usize,
        rem_need: u64,
        cur_flows: &mut [i64],
        cur_cost: i128,
        state: &mut OrderState,
    ) -> Result<(), LogiIntRefusal> {
        if u128::from(rem_need) > ctx.suffix_cap[idx] {
            return Ok(());
        }
        if idx == ctx.arcs.len() {
            if rem_need == 0 {
                match state.best_cost {
                    None => {
                        state.best_cost = Some(cur_cost);
                        state.best_flows = cur_flows.to_vec();
                        state.opt_count = 1;
                    }
                    Some(best) if cur_cost < best => {
                        state.best_cost = Some(cur_cost);
                        state.best_flows = cur_flows.to_vec();
                        state.opt_count = 1;
                    }
                    Some(best) if cur_cost == best => {
                        state.opt_count = state.opt_count.saturating_add(1);
                        if &*cur_flows > state.best_flows.as_slice() {
                            state.best_flows = cur_flows.to_vec();
                        }
                    }
                    Some(_) => {}
                }
            }
            return Ok(());
        }

        let hi = ctx.caps[idx].min(rem_need);
        let lo = u64::try_from(u128::from(rem_need).saturating_sub(ctx.suffix_cap[idx + 1]))
            .unwrap_or(0);
        for f in (lo..=hi).rev() {
            let f_i128 = i128::from(f);
            let f_i64 = i64::try_from(f).map_err(|_| {
                LogiIntRefusal::money_overflow("flow exceeds i64 range in transport enumerator")
            })?;
            let term = f_i128
                .checked_mul(ctx.arcs[idx].unit_cost_cents)
                .ok_or_else(|| {
                    LogiIntRefusal::money_overflow("i128 overflow in order enumerator")
                })?;
            let next_cost = cur_cost.checked_add(term).ok_or_else(|| {
                LogiIntRefusal::money_overflow("i128 overflow in order enumerator")
            })?;
            cur_flows[idx] = f_i64;
            dfs_order(ctx, idx + 1, rem_need - f, cur_flows, next_cost, state)?;
        }
        Ok(())
    }

    let ctx = OrderCtx {
        arcs: &arcs,
        caps: &caps,
        suffix_cap: &suffix_cap,
    };
    let mut cur_flows = vec![0i64; m];
    let mut state = OrderState {
        best_cost: None,
        best_flows: Vec::new(),
        opt_count: 0,
    };
    dfs_order(&ctx, 0, target_fulfilled, &mut cur_flows, 0, &mut state)?;

    let best_cost = state.best_cost.ok_or_else(|| {
        LogiIntRefusal::certificate_failed("no feasible integer fulfillment found")
    })?;
    let mut flow_map = BTreeMap::new();
    let mut recomputed: i128 = 0;
    for (arc, &f) in arcs.iter().zip(state.best_flows.iter()) {
        if f < 0 {
            return Err(LogiIntRefusal::negative_mass("negative enumerated flow"));
        }
        let term = i128::from(f)
            .checked_mul(arc.unit_cost_cents)
            .ok_or_else(|| LogiIntRefusal::money_overflow("i128 recomputation overflow"))?;
        recomputed = recomputed
            .checked_add(term)
            .ok_or_else(|| LogiIntRefusal::money_overflow("i128 recomputation overflow"))?;
        flow_map.insert(arc.id.clone(), f);
    }
    check_candidate_objective_against_i128(best_cost, recomputed)?;

    let balance = DemandCellBalance {
        fulfilled: target_fulfilled,
        outside,
        shortage,
        requested,
    };
    validate_demand_cell_balance(
        &balance,
        requested,
        target_fulfilled,
        problem.outside_supply_dry_st,
    )?;
    let gap = compute_optimality_gap_cents(recomputed, recomputed)?;
    let status = if shortage > 0 {
        SolveStatus::OptimalWithShortage
    } else {
        SolveStatus::Optimal
    };

    Ok(SolverCertificate {
        status,
        flows: flow_map,
        feasible_objective_cents: Some(recomputed),
        lower_bound_cents: Some(recomputed),
        discrete_gap_cents: Some(0),
        gap,
        within_optimality_gap: gap.is_within_optimality_bound()?,
        discrete_feasible: true,
        demand_balance: Some(balance),
        optimal_solution_count: state.opt_count,
        refusal_code: None,
        refusal_exit: None,
    })
}

/// Exact integer min-cost max-flow oracle for multi-source / multi-sink bipartite transport
/// instances (`2..=4` sources, `1..=3` sinks, arbitrary integer capacities & costs).
///
/// Canonicalizes node and arc ordering BEFORE solving so input permutations leave both the
/// optimal objective and canonical JCS output bytes identical, then independently verifies
/// primal feasibility, exact node conservation, `i128` objective recomputation, and dual
/// complementary slackness (`U == L`) before returning a certificate.
pub fn solve_bipartite_transport_exact(
    problem: &BipartiteTransportProblem,
) -> Result<SolverCertificate, LogiIntRefusal> {
    let mut sources = problem.sources.clone();
    sources.sort_by(|a, b| a.0.cmp(&b.0));
    for w in sources.windows(2) {
        if w[0].0 == w[1].0 {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate source id `{}`",
                w[0].0
            )));
        }
    }
    let mut sinks = problem.sinks.clone();
    sinks.sort_by(|a, b| a.0.cmp(&b.0));
    for w in sinks.windows(2) {
        if w[0].0 == w[1].0 {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate sink id `{}`",
                w[0].0
            )));
        }
    }
    let mut arcs = problem.arcs.clone();
    arcs.sort_by(|a, b| a.id.cmp(&b.id));
    for w in arcs.windows(2) {
        if w[0].id == w[1].id {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate arc id `{}`",
                w[0].id
            )));
        }
    }

    let n_src = sources.len();
    let n_snk = sinks.len();
    let super_s = 0usize;
    let src_off = 1usize;
    let snk_off = 1 + n_src;
    let super_t = 1 + n_src + n_snk;
    let n_nodes = super_t + 1;

    let src_idx: BTreeMap<&str, usize> = sources
        .iter()
        .enumerate()
        .map(|(i, (id, _))| (id.as_str(), src_off + i))
        .collect();
    let snk_idx: BTreeMap<&str, usize> = sinks
        .iter()
        .enumerate()
        .map(|(i, (id, _))| (id.as_str(), snk_off + i))
        .collect();

    #[derive(Clone)]
    struct ResEdge {
        to: usize,
        rev: usize,
        cap: u64,
        cost: i128,
        flow: u64,
    }

    let mut adj: Vec<Vec<ResEdge>> = vec![Vec::new(); n_nodes];
    let add_edge = |adj: &mut [Vec<ResEdge>], u: usize, v: usize, cap: u64, cost: i128| -> usize {
        let fwd_idx = adj[u].len();
        let rev_idx = adj[v].len();
        adj[u].push(ResEdge {
            to: v,
            rev: rev_idx,
            cap,
            cost,
            flow: 0,
        });
        adj[v].push(ResEdge {
            to: u,
            rev: fwd_idx,
            cap: 0,
            cost: -cost,
            flow: 0,
        });
        fwd_idx
    };

    for (i, (_, sup)) in sources.iter().enumerate() {
        add_edge(&mut adj, super_s, src_off + i, *sup, 0);
    }
    let mut arc_handles: Vec<(usize, usize)> = Vec::with_capacity(arcs.len());
    for arc in &arcs {
        let Some(&u) = src_idx.get(arc.from.as_str()) else {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "arc `{}` source `{}` unknown",
                arc.id, arc.from
            )));
        };
        let Some(&v) = snk_idx.get(arc.to.as_str()) else {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "arc `{}` sink `{}` unknown",
                arc.id, arc.to
            )));
        };
        if arc.unit_cost_cents < 0 {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "arc `{}` carries negative cost {}",
                arc.id, arc.unit_cost_cents
            )));
        }
        let cap = arc.capacity.ok_or_else(|| {
            LogiIntRefusal::missing_bounds(format!("arc `{}` missing integer capacity", arc.id))
        })?;
        let ei = add_edge(&mut adj, u, v, cap, arc.unit_cost_cents);
        arc_handles.push((u, ei));
    }
    let mut total_requested: u64 = 0;
    for (j, (_, dem)) in sinks.iter().enumerate() {
        total_requested = total_requested.saturating_add(*dem);
        add_edge(&mut adj, snk_off + j, super_t, *dem, 0);
    }

    // Successive shortest augmenting path (SPFA over exact i128 costs; canonical adjacency order).
    let mut total_flow: u64 = 0;
    loop {
        let mut dist: Vec<Option<i128>> = vec![None; n_nodes];
        let mut in_q = vec![false; n_nodes];
        let mut prev_node = vec![0usize; n_nodes];
        let mut prev_edge = vec![0usize; n_nodes];
        let mut q = VecDeque::new();
        dist[super_s] = Some(0);
        q.push_back(super_s);
        in_q[super_s] = true;

        while let Some(u) = q.pop_front() {
            in_q[u] = false;
            let du = dist[u].expect("queued node has distance");
            for (ei, e) in adj[u].iter().enumerate() {
                if e.cap == 0 {
                    continue;
                }
                let cand = du.checked_add(e.cost).ok_or_else(|| {
                    LogiIntRefusal::money_overflow("SPFA distance overflow in i128")
                })?;
                if dist[e.to].is_none_or(|d| cand < d) {
                    dist[e.to] = Some(cand);
                    prev_node[e.to] = u;
                    prev_edge[e.to] = ei;
                    if !in_q[e.to] {
                        q.push_back(e.to);
                        in_q[e.to] = true;
                    }
                }
            }
        }

        if dist[super_t].is_none() {
            break;
        }
        let mut push = u64::MAX;
        let mut cur = super_t;
        while cur != super_s {
            let p = prev_node[cur];
            let ei = prev_edge[cur];
            push = push.min(adj[p][ei].cap);
            cur = p;
        }
        cur = super_t;
        while cur != super_s {
            let p = prev_node[cur];
            let ei = prev_edge[cur];
            let rev = adj[p][ei].rev;
            adj[p][ei].cap -= push;
            adj[p][ei].flow += push;
            adj[cur][rev].cap += push;
            adj[cur][rev].flow = adj[cur][rev].flow.saturating_sub(push);
            cur = p;
        }
        total_flow = total_flow.saturating_add(push);
    }

    // Independent optimality check: verify residual graph has ZERO negative-cost cycles
    // (necessary and sufficient condition for global min-cost optimality of a max-flow).
    let mut pot = vec![0i128; n_nodes];
    for iter in 0..n_nodes {
        let mut changed = false;
        for u in 0..n_nodes {
            for e in &adj[u] {
                if e.cap == 0 {
                    continue;
                }
                let cand = pot[u].checked_add(e.cost).ok_or_else(|| {
                    LogiIntRefusal::money_overflow("residual optimality check overflow")
                })?;
                if cand < pot[e.to] {
                    pot[e.to] = cand;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
        if iter == n_nodes - 1 {
            return Err(LogiIntRefusal::certificate_failed(
                "independent residual optimality check detected negative cycle",
            ));
        }
    }

    // Extract flows and independently check bounds, conservation, and i128 objective.
    let mut flow_map = BTreeMap::new();
    let mut src_out: BTreeMap<&str, u64> = sources.iter().map(|(id, _)| (id.as_str(), 0)).collect();
    let mut snk_in: BTreeMap<&str, u64> = sinks.iter().map(|(id, _)| (id.as_str(), 0)).collect();
    let mut objective: i128 = 0;

    for (arc, &(u, ei)) in arcs.iter().zip(arc_handles.iter()) {
        let f = adj[u][ei].flow;
        let cap = arc.capacity.expect("checked cap");
        if f > cap {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "arc `{}` flow {f} exceeds capacity {cap}",
                arc.id
            )));
        }
        let f_i64 = i64::try_from(f).map_err(|_| {
            LogiIntRefusal::money_overflow("flow exceeds i64 range in bipartite transport")
        })?;
        *src_out.get_mut(arc.from.as_str()).expect("src") += f;
        *snk_in.get_mut(arc.to.as_str()).expect("snk") += f;
        let term = i128::from(f)
            .checked_mul(arc.unit_cost_cents)
            .ok_or_else(|| LogiIntRefusal::money_overflow("i128 objective overflow"))?;
        objective = objective
            .checked_add(term)
            .ok_or_else(|| LogiIntRefusal::money_overflow("i128 objective overflow"))?;
        flow_map.insert(arc.id.clone(), f_i64);
    }

    let mut total_src_out: u64 = 0;
    for (id, sup) in &sources {
        let used = src_out[id.as_str()];
        if used > *sup {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "source `{id}` outflow {used} exceeds supply {sup}"
            )));
        }
        total_src_out += used;
    }
    let mut total_snk_in: u64 = 0;
    for (id, dem) in &sinks {
        let recv = snk_in[id.as_str()];
        if recv > *dem {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "sink `{id}` inflow {recv} exceeds demand {dem}"
            )));
        }
        total_snk_in += recv;
    }
    if total_src_out != total_snk_in || total_src_out != total_flow {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "mass conservation failure: src_out={total_src_out}, snk_in={total_snk_in}, flow={total_flow}"
        )));
    }

    let shortage = total_requested.saturating_sub(total_flow);
    let balance = DemandCellBalance {
        fulfilled: total_flow,
        outside: 0,
        shortage,
        requested: total_requested,
    };
    validate_demand_cell_balance(&balance, total_requested, total_flow, 0)?;
    let gap = compute_optimality_gap_cents(objective, objective)?;
    let status = if shortage > 0 {
        SolveStatus::OptimalWithShortage
    } else {
        SolveStatus::Optimal
    };

    Ok(SolverCertificate {
        status,
        flows: flow_map,
        feasible_objective_cents: Some(objective),
        lower_bound_cents: Some(objective),
        discrete_gap_cents: Some(0),
        gap,
        within_optimality_gap: gap.is_within_optimality_bound()?,
        discrete_feasible: true,
        demand_balance: Some(balance),
        optimal_solution_count: 1,
        refusal_code: None,
        refusal_exit: None,
    })
}

// ============================================================================
// 4. Family-specific exact verifiers (F04, F05, F06, F09, Rounding Adversary)
// ============================================================================

/// Co-product crushing specification (F04, B4 §3.1 lines 87-88).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoproductSpec {
    pub max_feed_dry_st: u64,
    pub coarse_yield_num: u64,
    pub coarse_yield_den: u64,
    pub fines_yield_num: u64,
    pub fines_yield_den: u64,
    pub fines_headroom_dry_st: u64,
}

/// Exact integer co-product optimum respecting the shared fines headroom row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoproductOptimum {
    pub feed_dry_st: u64,
    pub coarse_dry_st: u64,
    pub fines_dry_st: u64,
}

/// Exhaustively enumerate integer feed `0..=max_feed_dry_st` subject to exact yield conservation
/// and shared lawful fines headroom.
pub fn enumerate_coproduct_supply(
    spec: &CoproductSpec,
) -> Result<CoproductOptimum, LogiIntRefusal> {
    if spec.coarse_yield_den == 0 || spec.fines_yield_den == 0 {
        return Err(LogiIntRefusal::certificate_failed(
            "co-product yield denominator must be positive",
        ));
    }
    let mut best = CoproductOptimum {
        feed_dry_st: 0,
        coarse_dry_st: 0,
        fines_dry_st: 0,
    };
    for feed in 0..=spec.max_feed_dry_st {
        let c_num = u128::from(feed) * u128::from(spec.coarse_yield_num);
        let f_num = u128::from(feed) * u128::from(spec.fines_yield_num);
        // Require exact integer yields and lawful fines headroom: fines <= fines_headroom.
        if c_num % u128::from(spec.coarse_yield_den) != 0
            || f_num % u128::from(spec.fines_yield_den) != 0
        {
            continue;
        }
        let coarse = u64::try_from(c_num / u128::from(spec.coarse_yield_den)).unwrap_or(u64::MAX);
        let fines = u64::try_from(f_num / u128::from(spec.fines_yield_den)).unwrap_or(u64::MAX);
        if fines <= spec.fines_headroom_dry_st && coarse >= best.coarse_dry_st {
            best = CoproductOptimum {
                feed_dry_st: feed,
                coarse_dry_st: coarse,
                fines_dry_st: fines,
            };
        }
    }
    Ok(best)
}

/// Reject a coarse-only claim (e.g. `6 st = 0.6 * 10`) that ignores the shared fines row
/// with `FQUARRY-REF-435` (exit 8).
pub fn validate_coproduct_claim(
    spec: &CoproductSpec,
    claimed_coarse_dry_st: u64,
) -> Result<(), LogiIntRefusal> {
    let opt = enumerate_coproduct_supply(spec)?;
    if claimed_coarse_dry_st > opt.coarse_dry_st {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "claimed coarse output {claimed_coarse_dry_st} dry st exceeds shared-fines optimum {} dry st (fines headroom {})",
            opt.coarse_dry_st, spec.fines_headroom_dry_st
        )));
    }
    Ok(())
}

/// Event kind inside an event-ordered storage bin schedule (F05, plan §22.4 line 6161).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StorageEventKind {
    Arrival,
    Reclaim,
}

/// One event in a storage bin schedule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageEvent {
    pub id: String,
    pub kind: StorageEventKind,
    pub dry_st: u64,
}

/// Event-ordered storage bin simulation summary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageScheduleTrace {
    pub opening_dry_st: u64,
    pub accepted_arrivals_dry_st: u64,
    pub shipments_dry_st: u64,
    pub measured_loss_dry_st: u64,
    pub peak_dry_st: u64,
    pub max_breach_dry_st: u64,
    pub closing_dry_st: u64,
    pub event_balance_exact: bool,
}

/// Simulate an event-ordered bin schedule, checking exact conservation
/// `closing = opening + accepted_arrivals - shipments - measured_loss` and recording peak/breach.
/// Negative intermediate or closing stock refuses `FQUARRY-REF-117` (exit 3).
pub fn simulate_storage_schedule(
    opening_dry_st: u64,
    bin_capacity_dry_st: u64,
    measured_loss_dry_st: u64,
    events: &[StorageEvent],
) -> Result<StorageScheduleTrace, LogiIntRefusal> {
    let mut bal: i128 = i128::from(opening_dry_st);
    let mut peak: u64 = opening_dry_st;
    let mut max_breach: u64 = opening_dry_st.saturating_sub(bin_capacity_dry_st);
    let mut arrivals: u64 = 0;
    let mut shipments: u64 = 0;

    for ev in events {
        match ev.kind {
            StorageEventKind::Arrival => {
                bal += i128::from(ev.dry_st);
                arrivals = arrivals.saturating_add(ev.dry_st);
            }
            StorageEventKind::Reclaim => {
                bal -= i128::from(ev.dry_st);
                if bal < 0 {
                    return Err(LogiIntRefusal::negative_mass(format!(
                        "storage event `{}` drove bin negative ({bal} dry st)",
                        ev.id
                    )));
                }
                shipments = shipments.saturating_add(ev.dry_st);
            }
        }
        let bal_u = u64::try_from(bal)
            .map_err(|_| LogiIntRefusal::money_overflow("storage bin balance exceeds u64 range"))?;
        if bal_u > peak {
            peak = bal_u;
        }
        let breach = bal_u.saturating_sub(bin_capacity_dry_st);
        if breach > max_breach {
            max_breach = breach;
        }
    }

    bal -= i128::from(measured_loss_dry_st);
    if bal < 0 {
        return Err(LogiIntRefusal::negative_mass(format!(
            "measured loss {measured_loss_dry_st} drove closing stock negative ({bal})"
        )));
    }
    let closing = u64::try_from(bal).unwrap_or(0);
    let expected_closing = i128::from(opening_dry_st) + i128::from(arrivals)
        - i128::from(shipments)
        - i128::from(measured_loss_dry_st);
    let event_balance_exact = expected_closing == i128::from(closing);

    Ok(StorageScheduleTrace {
        opening_dry_st,
        accepted_arrivals_dry_st: arrivals,
        shipments_dry_st: shipments,
        measured_loss_dry_st,
        peak_dry_st: peak,
        max_breach_dry_st: max_breach,
        closing_dry_st: closing,
        event_balance_exact,
    })
}

/// Enforce storage headroom: refuses any schedule whose event-ordered peak breaches bin capacity
/// with `FQUARRY-REF-434` (exit 4).
pub fn check_storage_event_schedule(
    opening_dry_st: u64,
    bin_capacity_dry_st: u64,
    measured_loss_dry_st: u64,
    events: &[StorageEvent],
) -> Result<StorageScheduleTrace, LogiIntRefusal> {
    let trace = simulate_storage_schedule(
        opening_dry_st,
        bin_capacity_dry_st,
        measured_loss_dry_st,
        events,
    )?;
    if !trace.event_balance_exact {
        return Err(LogiIntRefusal::certificate_failed(
            "storage event balance equation failed",
        ));
    }
    if trace.max_breach_dry_st > 0 {
        return Err(LogiIntRefusal::headroom_breach(format!(
            "storage bin peak {} dry st exceeds capacity {} dry st (breach {} dry st; closing {} dry st)",
            trace.peak_dry_st, bin_capacity_dry_st, trace.max_breach_dry_st, trace.closing_dry_st
        )));
    }
    Ok(trace)
}

/// Whole-train vs remote-truck discrete batch specification (F06).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchTrainSpec {
    pub requested_dry_st: u64,
    pub train_cars: u64,
    pub car_capacity_dry_st: u64,
    pub rail_unit_cost_cents: i128,
    pub truck_unit_cost_cents: i128,
    pub surplus_sink_dry_st: u64,
}

/// Evaluate F06 whole unit train vs truck by exact enumeration over integer train counts,
/// computing LP relaxation `L`, integer optimum `U_int`, discrete gap `U_int - L`, and `g`.
pub fn evaluate_batch_train_vs_truck(
    spec: &BatchTrainSpec,
) -> Result<SolverCertificate, LogiIntRefusal> {
    let train_size = spec
        .train_cars
        .checked_mul(spec.car_capacity_dry_st)
        .filter(|&v| v > 0)
        .ok_or_else(|| LogiIntRefusal::certificate_failed("invalid train size"))?;
    let min_unit_cost = spec.rail_unit_cost_cents.min(spec.truck_unit_cost_cents);
    let lp_lower_bound = i128::from(spec.requested_dry_st)
        .checked_mul(min_unit_cost)
        .ok_or_else(|| LogiIntRefusal::money_overflow("LP lower bound overflow"))?;

    let max_deliverable = spec
        .requested_dry_st
        .saturating_add(spec.surplus_sink_dry_st);
    let max_trains = max_deliverable / train_size;
    let mut best: Option<(i128, u64, u64)> = None;
    for trains in 0..=max_trains {
        let rail_mass = trains * train_size;
        let truck_mass = spec.requested_dry_st.saturating_sub(rail_mass);
        let rail_cost = i128::from(rail_mass)
            .checked_mul(spec.rail_unit_cost_cents)
            .ok_or_else(|| LogiIntRefusal::money_overflow("rail cost overflow"))?;
        let truck_cost = i128::from(truck_mass)
            .checked_mul(spec.truck_unit_cost_cents)
            .ok_or_else(|| LogiIntRefusal::money_overflow("truck cost overflow"))?;
        let total_cost = rail_cost
            .checked_add(truck_cost)
            .ok_or_else(|| LogiIntRefusal::money_overflow("batch total cost overflow"))?;
        if best.is_none_or(|(b, _, _)| total_cost < b) {
            best = Some((total_cost, rail_mass, truck_mass));
        }
    }
    let (u_int, rail_mass, truck_mass) = best.ok_or_else(|| {
        LogiIntRefusal::certificate_failed("no feasible discrete train/truck schedule")
    })?;
    let discrete_gap = u_int
        .checked_sub(lp_lower_bound)
        .ok_or_else(|| LogiIntRefusal::money_overflow("discrete gap subtraction overflow"))?;
    let gap = compute_optimality_gap_cents(u_int, lp_lower_bound)?;
    let within = gap.is_within_optimality_bound()?;

    let mut flows = BTreeMap::new();
    flows.insert(
        "unit-train".to_string(),
        i64::try_from(rail_mass).unwrap_or(i64::MAX),
    );
    flows.insert(
        "remote-truck".to_string(),
        i64::try_from(truck_mass).unwrap_or(i64::MAX),
    );

    Ok(SolverCertificate {
        status: if within {
            SolveStatus::Optimal
        } else {
            SolveStatus::DiscreteFeasibleGapWithheld
        },
        flows,
        feasible_objective_cents: Some(u_int),
        lower_bound_cents: Some(lp_lower_bound),
        discrete_gap_cents: Some(discrete_gap),
        gap,
        within_optimality_gap: within,
        discrete_feasible: true,
        demand_balance: Some(DemandCellBalance {
            fulfilled: spec.requested_dry_st,
            outside: 0,
            shortage: 0,
            requested: spec.requested_dry_st,
        }),
        optimal_solution_count: 1,
        refusal_code: None,
        refusal_exit: None,
    })
}

/// Refuse any fractional unit-train booking or surplus-without-sink schedule with
/// `FQUARRY-REF-435` (exit 8).
pub fn validate_batch_train_claim(
    spec: &BatchTrainSpec,
    claimed_rail_dry_st: u64,
    claimed_truck_dry_st: u64,
) -> Result<(), LogiIntRefusal> {
    let train_size = spec.train_cars.saturating_mul(spec.car_capacity_dry_st);
    if train_size == 0 || !claimed_rail_dry_st.is_multiple_of(train_size) {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "fractional unit-train booking {claimed_rail_dry_st} dry st is not a whole multiple of {train_size} dry st"
        )));
    }
    let max_deliverable = spec
        .requested_dry_st
        .saturating_add(spec.surplus_sink_dry_st);
    if claimed_rail_dry_st > max_deliverable {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "unit-train mass {claimed_rail_dry_st} exceeds demand+sink {max_deliverable}"
        )));
    }
    if claimed_rail_dry_st.saturating_add(claimed_truck_dry_st) < spec.requested_dry_st {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "claimed deliveries {} fall short of requested {}",
            claimed_rail_dry_st.saturating_add(claimed_truck_dry_st),
            spec.requested_dry_st
        )));
    }
    Ok(())
}

/// Verify a claimed full-graph lower bound `L` against an independently verified feasible cost
/// `U` (F09). If `L > U` (e.g. `$800` bound derived on the `$8` lane alone when a `$500` lane
/// exists), refuses `FQUARRY-REF-435` (exit 8).
pub fn validate_objective_lower_bound(
    feasible_objective_cents: i128,
    claimed_lower_bound_cents: i128,
) -> Result<ExactGapRatio, LogiIntRefusal> {
    compute_optimality_gap_cents(feasible_objective_cents, claimed_lower_bound_cents)
}

/// Two products competing for the last single-product truck slot (rounding adversary, plan §22.8,
/// Agent Mail `#42232`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundingAdversarySpec {
    pub truck_slot_capacity_trucks: u64,
    pub truck_payload_dry_st: u64,
    pub p1_id: String,
    pub p1_demand_dry_st: u64,
    pub p1_local_cost_cents: i128,
    pub p1_outside_cost_cents: i128,
    pub p2_id: String,
    pub p2_demand_dry_st: u64,
    pub p2_local_cost_cents: i128,
    pub p2_outside_cost_cents: i128,
}

/// Evaluate the rounding adversary by exact integer enumeration over single-product slot
/// allocations and compute the continuous relaxation lower bound `L` and discrete gap `U_int - L`.
pub fn evaluate_rounding_adversary(
    spec: &RoundingAdversarySpec,
) -> Result<SolverCertificate, LogiIntRefusal> {
    if spec.truck_payload_dry_st == 0 {
        return Err(LogiIntRefusal::certificate_failed(
            "truck_payload_dry_st must be positive",
        ));
    }
    let total_local_cap = spec
        .truck_slot_capacity_trucks
        .saturating_mul(spec.truck_payload_dry_st);
    let total_demand = spec.p1_demand_dry_st.saturating_add(spec.p2_demand_dry_st);
    // LP relaxation ignores single-product dump-bed purity and allows fractional slot sharing up
    // to total weight capacity.
    let lp_lower_bound = if total_demand <= total_local_cap {
        i128::from(spec.p1_demand_dry_st) * spec.p1_local_cost_cents.min(spec.p1_outside_cost_cents)
            + i128::from(spec.p2_demand_dry_st)
                * spec.p2_local_cost_cents.min(spec.p2_outside_cost_cents)
    } else {
        // Greedy fractional relaxation by greatest per-ton savings (outside - local).
        let s1 = spec.p1_outside_cost_cents - spec.p1_local_cost_cents;
        let s2 = spec.p2_outside_cost_cents - spec.p2_local_cost_cents;
        let (first_d, first_l, first_o, second_d, second_l, second_o) = if s1 >= s2 {
            (
                spec.p1_demand_dry_st,
                spec.p1_local_cost_cents,
                spec.p1_outside_cost_cents,
                spec.p2_demand_dry_st,
                spec.p2_local_cost_cents,
                spec.p2_outside_cost_cents,
            )
        } else {
            (
                spec.p2_demand_dry_st,
                spec.p2_local_cost_cents,
                spec.p2_outside_cost_cents,
                spec.p1_demand_dry_st,
                spec.p1_local_cost_cents,
                spec.p1_outside_cost_cents,
            )
        };
        let take1 = first_d.min(total_local_cap);
        let rem = total_local_cap - take1;
        let take2 = second_d.min(rem);
        i128::from(take1) * first_l
            + i128::from(first_d - take1) * first_o
            + i128::from(take2) * second_l
            + i128::from(second_d - take2) * second_o
    };

    // Integer single-product slots: product i gets s_i whole slots (s1 + s2 <= capacity).
    let mut best: Option<(i128, u64, u64, u64, u64)> = None;
    for s1 in 0..=spec.truck_slot_capacity_trucks {
        for s2 in 0..=(spec.truck_slot_capacity_trucks - s1) {
            let p1_local = spec
                .p1_demand_dry_st
                .min(s1.saturating_mul(spec.truck_payload_dry_st));
            let p1_out = spec.p1_demand_dry_st - p1_local;
            let p2_local = spec
                .p2_demand_dry_st
                .min(s2.saturating_mul(spec.truck_payload_dry_st));
            let p2_out = spec.p2_demand_dry_st - p2_local;
            let cost = i128::from(p1_local) * spec.p1_local_cost_cents
                + i128::from(p1_out) * spec.p1_outside_cost_cents
                + i128::from(p2_local) * spec.p2_local_cost_cents
                + i128::from(p2_out) * spec.p2_outside_cost_cents;
            if best.is_none_or(|(b, _, _, _, _)| cost < b) {
                best = Some((cost, p1_local, p1_out, p2_local, p2_out));
            }
        }
    }
    let (u_int, p1_local, p1_out, p2_local, p2_out) = best.ok_or_else(|| {
        LogiIntRefusal::certificate_failed("no feasible integer truck-slot assignment")
    })?;
    let discrete_gap = u_int - lp_lower_bound;
    let gap = compute_optimality_gap_cents(u_int, lp_lower_bound)?;
    let within = gap.is_within_optimality_bound()?;

    let mut flows = BTreeMap::new();
    flows.insert(
        format!("{}:local-slot", spec.p1_id),
        i64::try_from(p1_local).unwrap_or(i64::MAX),
    );
    flows.insert(
        format!("{}:outside", spec.p1_id),
        i64::try_from(p1_out).unwrap_or(i64::MAX),
    );
    flows.insert(
        format!("{}:local-slot", spec.p2_id),
        i64::try_from(p2_local).unwrap_or(i64::MAX),
    );
    flows.insert(
        format!("{}:outside", spec.p2_id),
        i64::try_from(p2_out).unwrap_or(i64::MAX),
    );

    Ok(SolverCertificate {
        status: if within {
            SolveStatus::Optimal
        } else {
            SolveStatus::DiscreteFeasibleGapWithheld
        },
        flows,
        feasible_objective_cents: Some(u_int),
        lower_bound_cents: Some(lp_lower_bound),
        discrete_gap_cents: Some(discrete_gap),
        gap,
        within_optimality_gap: within,
        discrete_feasible: true,
        demand_balance: Some(DemandCellBalance {
            fulfilled: p1_local + p2_local,
            outside: p1_out + p2_out,
            shortage: 0,
            requested: total_demand,
        }),
        optimal_solution_count: 1,
        refusal_code: None,
        refusal_exit: None,
    })
}

/// Refuse any naive independently rounded slot assignment whose sum of single-product trucks
/// exceeds `truck_slot_capacity_trucks` with `FQUARRY-REF-435` (exit 8).
pub fn validate_rounding_adversary_claim(
    spec: &RoundingAdversarySpec,
    claimed_p1_trucks: u64,
    claimed_p2_trucks: u64,
) -> Result<(), LogiIntRefusal> {
    let total_trucks = claimed_p1_trucks.saturating_add(claimed_p2_trucks);
    if total_trucks > spec.truck_slot_capacity_trucks {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "rounding adversary hard-capacity breach: {} + {} = {} trucks > {} available truck slot(s)",
            claimed_p1_trucks, claimed_p2_trucks, total_trucks, spec.truck_slot_capacity_trucks
        )));
    }
    Ok(())
}

// ============================================================================
// 5. Std-only TOML fixture loader & roster validation
// ============================================================================

/// Gap boundary sub-check inside F08 (`scales`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GapBoundaryCheck {
    pub id: String,
    pub u_usd_num: i128,
    pub u_usd_den: u128,
    pub l_usd_num: i128,
    pub l_usd_den: u128,
    pub expected_gap_num: i128,
    pub expected_gap_den: u128,
    pub expected_within_bound: bool,
}

/// Parsed frozen fixture for one GATE-LOGI-02 family (or the rounding adversary).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogiIntFixture {
    pub schema: String,
    pub synthetic: bool,
    pub family_id: String,
    pub step_id: String,
    pub plan_name: String,
    pub b4_synonym: String,
    pub kind: String,
    pub source_anchor: String,
    pub derivation: String,
    pub raw_digest: WireDigest,
    pub expected_status: SolveStatus,
    pub expected_objective_cents: Option<i128>,
    pub expected_upper_bound_cents: Option<i128>,
    pub expected_lower_bound_cents: Option<i128>,
    pub expected_discrete_gap_cents: Option<i128>,
    pub expected_gap: ExactGapRatio,
    pub expected_within_optimality_gap: bool,
    pub expected_discrete_feasible: bool,
    pub expected_refusal_code: String,
    pub expected_refusal_exit: u8,
    pub expected_flows: BTreeMap<String, i64>,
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

fn parse_toml_string(val: &str) -> Result<String, LogiIntRefusal> {
    let trimmed = val.trim();
    if trimmed.len() < 2 || !trimmed.starts_with('"') || !trimmed.ends_with('"') {
        return Err(LogiIntRefusal::certificate_failed(format!(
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
                    return Err(LogiIntRefusal::certificate_failed(format!(
                        "unsupported escape `\\{other}` in fixture TOML"
                    )));
                }
                None => {
                    return Err(LogiIntRefusal::certificate_failed(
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

fn parse_scalar_value(raw: &str) -> Result<String, LogiIntRefusal> {
    let t = raw.trim();
    if t.starts_with('"') {
        parse_toml_string(t)
    } else {
        Ok(t.to_string())
    }
}

fn req_str<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, LogiIntRefusal> {
    map.get(key).map(String::as_str).ok_or_else(|| {
        LogiIntRefusal::certificate_failed(format!("fixture missing required field `{key}`"))
    })
}

fn req_bool(map: &BTreeMap<String, String>, key: &str) -> Result<bool, LogiIntRefusal> {
    match req_str(map, key)? {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(LogiIntRefusal::certificate_failed(format!(
            "fixture field `{key}` expected bool, got `{other}`"
        ))),
    }
}

fn req_u8(map: &BTreeMap<String, String>, key: &str) -> Result<u8, LogiIntRefusal> {
    req_str(map, key)?.parse::<u8>().map_err(|e| {
        LogiIntRefusal::certificate_failed(format!("fixture field `{key}` invalid u8: {e}"))
    })
}

fn req_u64(map: &BTreeMap<String, String>, key: &str) -> Result<u64, LogiIntRefusal> {
    req_str(map, key)?.parse::<u64>().map_err(|e| {
        LogiIntRefusal::certificate_failed(format!("fixture field `{key}` invalid u64: {e}"))
    })
}

fn req_i64(map: &BTreeMap<String, String>, key: &str) -> Result<i64, LogiIntRefusal> {
    req_str(map, key)?.parse::<i64>().map_err(|e| {
        LogiIntRefusal::certificate_failed(format!("fixture field `{key}` invalid i64: {e}"))
    })
}

fn req_i128(map: &BTreeMap<String, String>, key: &str) -> Result<i128, LogiIntRefusal> {
    req_str(map, key)?.parse::<i128>().map_err(|e| {
        LogiIntRefusal::certificate_failed(format!("fixture field `{key}` invalid i128: {e}"))
    })
}

fn req_u128(map: &BTreeMap<String, String>, key: &str) -> Result<u128, LogiIntRefusal> {
    req_str(map, key)?.parse::<u128>().map_err(|e| {
        LogiIntRefusal::certificate_failed(format!("fixture field `{key}` invalid u128: {e}"))
    })
}

fn opt_i128(map: &BTreeMap<String, String>, key: &str) -> Result<Option<i128>, LogiIntRefusal> {
    let raw = req_str(map, key)?;
    if raw.is_empty() {
        Ok(None)
    } else {
        raw.parse::<i128>().map(Some).map_err(|e| {
            LogiIntRefusal::certificate_failed(format!("fixture field `{key}` invalid i128: {e}"))
        })
    }
}

/// Strictly parse one frozen `gate-logi-02/*.toml` fixture without external parser crates.
pub fn parse_fixture_toml(raw: &str) -> Result<LogiIntFixture, LogiIntRefusal> {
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
            return Err(LogiIntRefusal::certificate_failed(format!(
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
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("internal array table state error")
                })?;
            if row.insert(key.to_string(), val).is_some() {
                return Err(LogiIntRefusal::certificate_failed(format!(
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
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "duplicate key `{full_key}` in fixture"
                )));
            }
        }
    }

    let schema = req_str(&scalars, "schema")?.to_string();
    if schema != LOGI_INT_FIXTURE_SCHEMA_V1 {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "unexpected fixture schema `{schema}`; expected `{LOGI_INT_FIXTURE_SCHEMA_V1}`"
        )));
    }
    let synthetic = req_bool(&scalars, "synthetic")?;
    if !synthetic {
        return Err(LogiIntRefusal::certificate_failed(
            "M0 GATE-LOGI-02 fixture must carry synthetic = true",
        ));
    }

    let expected_status = SolveStatus::parse(req_str(&scalars, "expected.status")?)?;
    let expected_gap = ExactGapRatio::new(
        req_i128(&scalars, "expected.gap_num")?,
        req_u128(&scalars, "expected.gap_den")?,
    )?;
    let mut expected_flows = BTreeMap::new();
    if let Some(rows) = tables.get("expected.flows") {
        for row in rows {
            let arc_id = req_str(row, "arc_id")?.to_string();
            let flow = req_i64(row, "flow")?;
            if expected_flows.insert(arc_id.clone(), flow).is_some() {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "duplicate expected flow `{arc_id}`"
                )));
            }
        }
    }

    Ok(LogiIntFixture {
        schema,
        synthetic,
        family_id: req_str(&scalars, "family_id")?.to_string(),
        step_id: req_str(&scalars, "step_id")?.to_string(),
        plan_name: req_str(&scalars, "plan_name")?.to_string(),
        b4_synonym: req_str(&scalars, "b4_synonym")?.to_string(),
        kind: req_str(&scalars, "kind")?.to_string(),
        source_anchor: req_str(&scalars, "source_anchor")?.to_string(),
        derivation: req_str(&scalars, "derivation")?.to_string(),
        raw_digest: blake3_wire_digest(raw.as_bytes()),
        expected_status,
        expected_objective_cents: opt_i128(&scalars, "expected.objective_cents")?,
        expected_upper_bound_cents: opt_i128(&scalars, "expected.upper_bound_cents")?,
        expected_lower_bound_cents: opt_i128(&scalars, "expected.lower_bound_cents")?,
        expected_discrete_gap_cents: opt_i128(&scalars, "expected.discrete_gap_cents")?,
        expected_gap,
        expected_within_optimality_gap: req_bool(&scalars, "expected.within_optimality_gap")?,
        expected_discrete_feasible: req_bool(&scalars, "expected.discrete_feasible")?,
        expected_refusal_code: req_str(&scalars, "expected.refusal_code")?.to_string(),
        expected_refusal_exit: req_u8(&scalars, "expected.refusal_exit")?,
        expected_flows,
        scalars,
        tables,
    })
}

/// Load all 12 pinned M0 family fixtures (`F01..F12`) compiled into `fquarry-verify`.
pub fn load_pinned_roster() -> Result<Vec<LogiIntFixture>, LogiIntRefusal> {
    let mut out = Vec::with_capacity(PINNED_GATE_LOGI_02_FIXTURES.len());
    for (idx, &(step_id, raw)) in PINNED_GATE_LOGI_02_FIXTURES.iter().enumerate() {
        let fix = parse_fixture_toml(raw)?;
        if fix.step_id != step_id || fix.family_id != GATE_LOGI_02_FAMILY_IDS[idx] {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "pinned fixture slot {idx} mismatch: expected ({}, {}), got ({}, {})",
                GATE_LOGI_02_FAMILY_IDS[idx], step_id, fix.family_id, fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load the pinned rounding-adversary fixture (`rounding-adversary.toml`).
pub fn load_pinned_rounding_adversary() -> Result<LogiIntFixture, LogiIntRefusal> {
    let fix = parse_fixture_toml(PINNED_ROUNDING_ADVERSARY_FIXTURE.1)?;
    if fix.step_id != PINNED_ROUNDING_ADVERSARY_FIXTURE.0 {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "rounding adversary step_id mismatch: got `{}`",
            fix.step_id
        )));
    }
    Ok(fix)
}

/// Load all 12 M0 family fixtures (`F01..F12`) from disk in canonical roster order.
pub fn load_roster_from_dir(dir: &Path) -> Result<Vec<LogiIntFixture>, LogiIntRefusal> {
    let mut out = Vec::with_capacity(GATE_LOGI_02_STEP_IDS.len());
    for (idx, &step_id) in GATE_LOGI_02_STEP_IDS.iter().enumerate() {
        let path = dir.join(format!("{step_id}.toml"));
        let raw = fs::read_to_string(&path).map_err(|e| {
            LogiIntRefusal::certificate_failed(format!("failed reading `{}`: {e}", path.display()))
        })?;
        let fix = parse_fixture_toml(&raw)?;
        if fix.step_id != step_id || fix.family_id != GATE_LOGI_02_FAMILY_IDS[idx] {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "disk fixture `{}` id mismatch: expected ({}, {}), got ({}, {})",
                path.display(),
                GATE_LOGI_02_FAMILY_IDS[idx],
                step_id,
                fix.family_id,
                fix.step_id
            )));
        }
        out.push(fix);
    }
    Ok(out)
}

/// Load the rounding adversary fixture from disk.
pub fn load_rounding_adversary_from_dir(dir: &Path) -> Result<LogiIntFixture, LogiIntRefusal> {
    let path = dir.join("rounding-adversary.toml");
    let raw = fs::read_to_string(&path).map_err(|e| {
        LogiIntRefusal::certificate_failed(format!("failed reading `{}`: {e}", path.display()))
    })?;
    parse_fixture_toml(&raw)
}

// ============================================================================
// 6. Per-family execution & assertion against independent enumeration
// ============================================================================

/// Result of running one `GATE-LOGI-02` family fixture against the independent verifier oracle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyRunResult {
    pub family_id: String,
    pub step_id: String,
    pub plan_name: String,
    pub b4_synonym: String,
    pub cut: String,
    pub fixture_digest: WireDigest,
    pub certificate: SolverCertificate,
    pub embedded_controls_verified: Vec<String>,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

fn parse_arcs_table(fix: &LogiIntFixture, key: &str) -> Result<Vec<NetworkArc>, LogiIntRefusal> {
    let rows = fix.tables.get(key).ok_or_else(|| {
        LogiIntRefusal::certificate_failed(format!("fixture `{}` missing [[{key}]]", fix.family_id))
    })?;
    let mut arcs = Vec::with_capacity(rows.len());
    for row in rows {
        let cap_raw = req_i64(row, "capacity")?;
        let capacity = if cap_raw < 0 {
            None
        } else {
            Some(u64::try_from(cap_raw).unwrap_or(0))
        };
        arcs.push(NetworkArc {
            id: req_str(row, "id")?.to_string(),
            from: req_str(row, "from")?.to_string(),
            to: req_str(row, "to")?.to_string(),
            capacity,
            unit_cost_cents: req_i128(row, "unit_cost_cents")?,
        });
    }
    Ok(arcs)
}

fn parse_nodes_table(fix: &LogiIntFixture, key: &str) -> Result<Vec<NodeBalance>, LogiIntRefusal> {
    let rows = fix.tables.get(key).ok_or_else(|| {
        LogiIntRefusal::certificate_failed(format!("fixture `{}` missing [[{key}]]", fix.family_id))
    })?;
    let mut nodes = Vec::with_capacity(rows.len());
    for row in rows {
        nodes.push(NodeBalance {
            id: req_str(row, "id")?.to_string(),
            balance: req_i64(row, "balance")?,
        });
    }
    Ok(nodes)
}

fn assert_cert_matches_fixture(
    fix: &LogiIntFixture,
    cert: &SolverCertificate,
) -> Result<(), LogiIntRefusal> {
    if cert.status != fix.expected_status {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} status mismatch: expected {:?}, got {:?}",
            fix.family_id, fix.expected_status, cert.status
        )));
    }
    if cert.feasible_objective_cents != fix.expected_objective_cents {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} objective mismatch: expected {:?}, got {:?}",
            fix.family_id, fix.expected_objective_cents, cert.feasible_objective_cents
        )));
    }
    if cert.feasible_objective_cents != fix.expected_upper_bound_cents {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} upper bound mismatch: expected {:?}, got {:?}",
            fix.family_id, fix.expected_upper_bound_cents, cert.feasible_objective_cents
        )));
    }
    if cert.lower_bound_cents != fix.expected_lower_bound_cents {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} lower bound mismatch: expected {:?}, got {:?}",
            fix.family_id, fix.expected_lower_bound_cents, cert.lower_bound_cents
        )));
    }
    if cert.discrete_gap_cents != fix.expected_discrete_gap_cents {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} discrete gap mismatch: expected {:?}, got {:?}",
            fix.family_id, fix.expected_discrete_gap_cents, cert.discrete_gap_cents
        )));
    }
    if cert.gap != fix.expected_gap {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} gap ratio mismatch: expected {}, got {}",
            fix.family_id, fix.expected_gap, cert.gap
        )));
    }
    if cert.within_optimality_gap != fix.expected_within_optimality_gap {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} within_optimality_gap mismatch: expected {}, got {}",
            fix.family_id, fix.expected_within_optimality_gap, cert.within_optimality_gap
        )));
    }
    if cert.discrete_feasible != fix.expected_discrete_feasible {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} discrete_feasible mismatch: expected {}, got {}",
            fix.family_id, fix.expected_discrete_feasible, cert.discrete_feasible
        )));
    }
    if cert.flows != fix.expected_flows {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} flows mismatch: expected {:?}, got {:?}",
            fix.family_id, fix.expected_flows, cert.flows
        )));
    }
    if cert.refusal_code.as_deref() != Some(fix.expected_refusal_code.as_str()) {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} refusal_code mismatch: fixture expected `{}`, oracle produced {:?}",
            fix.family_id, fix.expected_refusal_code, cert.refusal_code
        )));
    }
    if cert.refusal_exit != Some(fix.expected_refusal_exit) {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "{} refusal_exit mismatch: fixture expected {}, oracle produced {:?}",
            fix.family_id, fix.expected_refusal_exit, cert.refusal_exit
        )));
    }
    Ok(())
}

/// Execute one frozen `GATE-LOGI-02` family fixture (or the rounding adversary fixture),
/// verifying its exact integer solution, §22.4 gap `g`, and every embedded family mutation/guard.
pub fn run_case(fix: &LogiIntFixture, cut: &str) -> Result<FamilyRunResult, LogiIntRefusal> {
    let mut controls_verified: Vec<String> = Vec::new();

    let cert = match fix.kind.as_str() {
        "signed_balances" => {
            let nodes = parse_nodes_table(fix, "inputs.nodes")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let prob = SignedNetworkProblem {
                nodes: nodes.clone(),
                arcs: arcs.clone(),
            };
            let mut cert = enumerate_signed_network(&prob)?;

            // Embedded mutation A: C sign flipped (+80, sum = +160) -> Infeasible.
            let mut flipped_nodes = nodes;
            let flip_id = req_str(&fix.scalars, "inputs.flipped_sign_mutation.node_id")?;
            let flip_val = req_i64(&fix.scalars, "inputs.flipped_sign_mutation.mutated_balance")?;
            for n in &mut flipped_nodes {
                if n.id == flip_id {
                    n.balance = flip_val;
                }
            }
            let flipped_res = enumerate_signed_network(&SignedNetworkProblem {
                nodes: flipped_nodes,
                arcs: arcs.clone(),
            })?;
            if flipped_res.status != SolveStatus::Infeasible
                || flipped_res.feasible_objective_cents.is_some()
            {
                return Err(LogiIntRefusal::certificate_failed(
                    "F01 flipped-sign mutation did not yield Infeasible with no certificate",
                ));
            }
            controls_verified.push("f01:flipped-sign-infeasible".to_string());

            // Embedded mutation B: negative mass (A->C=90, B->C=-10) -> REF-117 exit 3.
            let neg_rows = fix
                .tables
                .get("inputs.negative_mass_mutation")
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F01 missing negative_mass_mutation")
                })?;
            let mut neg_flows = BTreeMap::new();
            for r in neg_rows {
                neg_flows.insert(req_str(r, "arc_id")?.to_string(), req_i64(r, "flow")?);
            }
            let neg_err = check_signed_network_flows(&prob, &neg_flows)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F01 negative-mass cheat was not refused")
                })?;
            if neg_err.code != FQUARRY_REF_117 || neg_err.exit_code != FQUARRY_REF_117_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F01 negative mass expected FQUARRY-REF-117 exit 3, got {neg_err}"
                )));
            }
            controls_verified.push("f01:negative-mass-ref-117-exit-3".to_string());
            cert.refusal_code = Some(neg_err.code);
            cert.refusal_exit = Some(neg_err.exit_code);
            cert
        }
        "ties" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let expected_splits = req_u64(&fix.scalars, "inputs.expected_optimal_split_count")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let prob = TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: 0,
                arcs: arcs.clone(),
            };
            let mut cert = enumerate_transport_order(&prob)?;
            if cert.optimal_solution_count != expected_splits {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F02 optimal split count mismatch: expected {expected_splits}, got {}",
                    cert.optimal_solution_count
                )));
            }
            controls_verified.push(format!("f02:all-{expected_splits}-ties-cost-50000c"));

            // Verify capacity-exceeded $500 split is refused with FQUARRY-REF-435 exit 8.
            let cap1 = req_u64(&fix.scalars, "inputs.cap_exceeded_mutation.lane1_cap")?;
            let cap2 = req_u64(&fix.scalars, "inputs.cap_exceeded_mutation.lane2_cap")?;
            let cl1 = req_i64(&fix.scalars, "inputs.cap_exceeded_mutation.claimed_lane1")?;
            let cl2 = req_i64(&fix.scalars, "inputs.cap_exceeded_mutation.claimed_lane2")?;
            let tight_prob = SignedNetworkProblem {
                nodes: vec![
                    NodeBalance {
                        id: "S".to_string(),
                        balance: i64::try_from(requested).unwrap_or(0),
                    },
                    NodeBalance {
                        id: "D".to_string(),
                        balance: -i64::try_from(requested).unwrap_or(0),
                    },
                ],
                arcs: vec![
                    NetworkArc {
                        id: "lane-1".to_string(),
                        from: "S".to_string(),
                        to: "D".to_string(),
                        capacity: Some(cap1),
                        unit_cost_cents: 500,
                    },
                    NetworkArc {
                        id: "lane-2".to_string(),
                        from: "S".to_string(),
                        to: "D".to_string(),
                        capacity: Some(cap2),
                        unit_cost_cents: 500,
                    },
                ],
            };
            let mut bad_flows = BTreeMap::new();
            bad_flows.insert("lane-1".to_string(), cl1);
            bad_flows.insert("lane-2".to_string(), cl2);
            let cap_err = check_signed_network_flows(&tight_prob, &bad_flows)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F02 cap-exceeded split was not refused")
                })?;
            if cap_err.code != FQUARRY_REF_435 || cap_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F02 cap breach expected FQUARRY-REF-435 exit 8, got {cap_err}"
                )));
            }
            let mut_exp_code = req_str(
                &fix.scalars,
                "inputs.cap_exceeded_mutation.expected_refusal_code",
            )?;
            let mut_exp_exit = req_u8(
                &fix.scalars,
                "inputs.cap_exceeded_mutation.expected_refusal_exit",
            )?;
            if cap_err.code != mut_exp_code || cap_err.exit_code != mut_exp_exit {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F02 cap_exceeded_mutation refusal mismatch: fixture expected {mut_exp_code} (exit {mut_exp_exit}), got {cap_err}"
                )));
            }
            controls_verified.push("f02:cap-exceeded-split-ref-435-exit-8".to_string());
            cert.refusal_code = Some(cap_err.code);
            cert.refusal_exit = Some(cap_err.exit_code);
            cert
        }
        "capacity" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let mut cert = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: 0,
                arcs: arcs.clone(),
            })?;
            if cert.optimal_solution_count != 1 {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F03 expected unique feasible split, got {}",
                    cert.optimal_solution_count
                )));
            }
            controls_verified.push("f03:unique-feasible-split-50-30".to_string());

            // Real capacity-breach refusal control: assigning the entire requested order to the
            // cheapest arc alone exceeds its release capacity and must be refused FQUARRY-REF-435.
            let cheapest = arcs
                .iter()
                .min_by(|a, b| {
                    a.unit_cost_cents
                        .cmp(&b.unit_cost_cents)
                        .then_with(|| a.id.cmp(&b.id))
                })
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("capacity fixture has no arcs")
                })?;
            let req_i64 = i64::try_from(requested).map_err(|_| {
                LogiIntRefusal::money_overflow("requested_dry_st exceeds i64 in capacity check")
            })?;
            let mut node_balances: BTreeMap<String, i64> = BTreeMap::new();
            for arc in &arcs {
                node_balances.entry(arc.from.clone()).or_insert(0);
                node_balances.entry(arc.to.clone()).or_insert(0);
            }
            node_balances.insert(cheapest.from.clone(), req_i64);
            node_balances.insert(cheapest.to.clone(), -req_i64);
            let over_cap_prob = SignedNetworkProblem {
                nodes: node_balances
                    .into_iter()
                    .map(|(id, balance)| NodeBalance { id, balance })
                    .collect(),
                arcs: arcs.clone(),
            };
            let mut over_cap_flows = BTreeMap::new();
            for arc in &arcs {
                over_cap_flows.insert(
                    arc.id.clone(),
                    if arc.id == cheapest.id { req_i64 } else { 0 },
                );
            }
            let cap_err = check_signed_network_flows(&over_cap_prob, &over_cap_flows)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(
                        "F03 over-capacity cheapest-lane claim was not refused",
                    )
                })?;
            if cap_err.code != FQUARRY_REF_435 || cap_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F03 over-capacity claim expected FQUARRY-REF-435 exit 8, got {cap_err}"
                )));
            }
            controls_verified.push("f03:over-cap-cheapest-lane-ref-435-exit-8".to_string());
            cert.refusal_code = Some(cap_err.code);
            cert.refusal_exit = Some(cap_err.exit_code);
            cert
        }
        "coproducts" => {
            let spec = CoproductSpec {
                max_feed_dry_st: req_u64(&fix.scalars, "inputs.max_feed_dry_st")?,
                coarse_yield_num: req_u64(&fix.scalars, "inputs.coarse_yield_num")?,
                coarse_yield_den: req_u64(&fix.scalars, "inputs.coarse_yield_den")?,
                fines_yield_num: req_u64(&fix.scalars, "inputs.fines_yield_num")?,
                fines_yield_den: req_u64(&fix.scalars, "inputs.fines_yield_den")?,
                fines_headroom_dry_st: req_u64(&fix.scalars, "inputs.fines_headroom_dry_st")?,
            };
            let opt = enumerate_coproduct_supply(&spec)?;
            let exp_feed = req_u64(&fix.scalars, "expected.expected_feed_dry_st")?;
            let exp_coarse = req_u64(&fix.scalars, "expected.expected_coarse_dry_st")?;
            let exp_fines = req_u64(&fix.scalars, "expected.expected_fines_dry_st")?;
            if opt.feed_dry_st != exp_feed
                || opt.coarse_dry_st != exp_coarse
                || opt.fines_dry_st != exp_fines
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F04 co-product optimum mismatch: expected ({exp_feed},{exp_coarse},{exp_fines}), got ({},{},{})",
                    opt.feed_dry_st, opt.coarse_dry_st, opt.fines_dry_st
                )));
            }
            let naive_claim = req_u64(&fix.scalars, "inputs.naive_coarse_only_claim")?;
            let naive_err = validate_coproduct_claim(&spec, naive_claim)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(
                        "F04 naive coarse-only claim was not refused",
                    )
                })?;
            if naive_err.code != FQUARRY_REF_435 || naive_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F04 naive coarse-only claim expected REF-435 exit 8, got {naive_err}"
                )));
            }
            controls_verified.push("f04:naive-coarse-only-6st-ref-435-exit-8".to_string());
            let mut flows = BTreeMap::new();
            flows.insert(
                "feed".to_string(),
                i64::try_from(opt.feed_dry_st).unwrap_or(0),
            );
            flows.insert(
                "coarse".to_string(),
                i64::try_from(opt.coarse_dry_st).unwrap_or(0),
            );
            flows.insert(
                "fines".to_string(),
                i64::try_from(opt.fines_dry_st).unwrap_or(0),
            );
            SolverCertificate {
                status: SolveStatus::Optimal,
                flows,
                feasible_objective_cents: Some(0),
                lower_bound_cents: Some(0),
                discrete_gap_cents: Some(0),
                gap: ExactGapRatio::zero(),
                within_optimality_gap: true,
                discrete_feasible: true,
                demand_balance: None,
                optimal_solution_count: 1,
                refusal_code: Some(naive_err.code),
                refusal_exit: Some(naive_err.exit_code),
            }
        }
        "storage" => {
            let opening = req_u64(&fix.scalars, "inputs.opening_dry_st")?;
            let cap = req_u64(&fix.scalars, "inputs.bin_capacity_dry_st")?;
            let loss = req_u64(&fix.scalars, "inputs.measured_loss_dry_st")?;
            let parse_events = |key: &str| -> Result<Vec<StorageEvent>, LogiIntRefusal> {
                let rows = fix.tables.get(key).ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(format!("F05 missing [[{key}]]"))
                })?;
                let mut out = Vec::with_capacity(rows.len());
                for r in rows {
                    let kind = match req_str(r, "kind")? {
                        "arrival" => StorageEventKind::Arrival,
                        "reclaim" => StorageEventKind::Reclaim,
                        other => {
                            return Err(LogiIntRefusal::certificate_failed(format!(
                                "unknown storage event kind `{other}`"
                            )));
                        }
                    };
                    out.push(StorageEvent {
                        id: req_str(r, "id")?.to_string(),
                        kind,
                        dry_st: req_u64(r, "dry_st")?,
                    });
                }
                Ok(out)
            };
            let bad_events = parse_events("inputs.bad_events")?;
            let good_events = parse_events("inputs.good_events")?;

            let bad_trace = simulate_storage_schedule(opening, cap, loss, &bad_events)?;
            if bad_trace.peak_dry_st != req_u64(&fix.scalars, "expected.bad_peak_dry_st")?
                || bad_trace.max_breach_dry_st
                    != req_u64(&fix.scalars, "expected.bad_breach_dry_st")?
                || bad_trace.closing_dry_st != req_u64(&fix.scalars, "expected.bad_closing_dry_st")?
                || !bad_trace.event_balance_exact
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F05 bad-order trace mismatch: {bad_trace:?}"
                )));
            }
            let bad_err = check_storage_event_schedule(opening, cap, loss, &bad_events)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F05 wave-wave-reclaim breach not refused")
                })?;
            if bad_err.code != FQUARRY_REF_434 || bad_err.exit_code != FQUARRY_REF_434_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F05 headroom breach expected REF-434 exit 4, got {bad_err}"
                )));
            }
            controls_verified.push("f05:wave-wave-reclaim-breach-1000-ref-434-exit-4".to_string());

            let good_trace = check_storage_event_schedule(opening, cap, loss, &good_events)?;
            if good_trace.peak_dry_st != req_u64(&fix.scalars, "expected.good_peak_dry_st")?
                || good_trace.closing_dry_st
                    != req_u64(&fix.scalars, "expected.good_closing_dry_st")?
                || !good_trace.event_balance_exact
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F05 good-order trace mismatch: {good_trace:?}"
                )));
            }
            controls_verified.push("f05:wave-reclaim-wave-peak-7000-exact-balance".to_string());

            let mut flows = BTreeMap::new();
            flows.insert(
                "good:arrivals".to_string(),
                i64::try_from(good_trace.accepted_arrivals_dry_st).unwrap_or(0),
            );
            flows.insert(
                "good:reclaims".to_string(),
                i64::try_from(good_trace.shipments_dry_st).unwrap_or(0),
            );
            flows.insert(
                "good:closing".to_string(),
                i64::try_from(good_trace.closing_dry_st).unwrap_or(0),
            );
            SolverCertificate {
                status: SolveStatus::Optimal,
                flows,
                feasible_objective_cents: Some(0),
                lower_bound_cents: Some(0),
                discrete_gap_cents: Some(0),
                gap: ExactGapRatio::zero(),
                within_optimality_gap: true,
                discrete_feasible: true,
                demand_balance: None,
                optimal_solution_count: 1,
                refusal_code: Some(bad_err.code),
                refusal_exit: Some(bad_err.exit_code),
            }
        }
        "batch" => {
            let spec = BatchTrainSpec {
                requested_dry_st: req_u64(&fix.scalars, "inputs.requested_dry_st")?,
                train_cars: req_u64(&fix.scalars, "inputs.train_cars")?,
                car_capacity_dry_st: req_u64(&fix.scalars, "inputs.car_capacity_dry_st")?,
                rail_unit_cost_cents: req_i128(&fix.scalars, "inputs.rail_unit_cost_cents")?,
                truck_unit_cost_cents: req_i128(&fix.scalars, "inputs.truck_unit_cost_cents")?,
                surplus_sink_dry_st: req_u64(&fix.scalars, "inputs.surplus_sink_dry_st")?,
            };
            let mut cert = evaluate_batch_train_vs_truck(&spec)?;
            let frac_claim = req_u64(&fix.scalars, "inputs.fractional_train_claim_dry_st")?;
            let frac_err = validate_batch_train_claim(&spec, frac_claim, 0)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F06 fractional train claim was not refused")
                })?;
            if frac_err.code != FQUARRY_REF_435 || frac_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F06 fractional train expected REF-435 exit 8, got {frac_err}"
                )));
            }
            controls_verified.push("f06:fractional-train-7000st-ref-435-exit-8".to_string());
            cert.refusal_code = Some(frac_err.code);
            cert.refusal_exit = Some(frac_err.exit_code);
            cert
        }
        "shortage" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let outside = req_u64(&fix.scalars, "inputs.outside_supply_dry_st")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let mut cert = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: outside,
                arcs,
            })?;
            let bal = cert
                .demand_balance
                .as_ref()
                .ok_or_else(|| LogiIntRefusal::certificate_failed("F07 missing demand_balance"))?;
            if bal.fulfilled != req_u64(&fix.scalars, "expected.fulfilled_dry_st")?
                || bal.outside != req_u64(&fix.scalars, "expected.outside_dry_st")?
                || bal.shortage != req_u64(&fix.scalars, "expected.shortage_dry_st")?
                || bal.requested != req_u64(&fix.scalars, "expected.requested_dry_st")?
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F07 demand balance mismatch: {bal:?}"
                )));
            }
            // Verify hidden-shortage mutations fail FQUARRY-REF-435 exit 8.
            let fake_fulfilled = DemandCellBalance {
                fulfilled: requested,
                outside,
                shortage: 0,
                requested,
            };
            let err1 =
                validate_demand_cell_balance(&fake_fulfilled, requested, bal.fulfilled, outside)
                    .err()
                    .ok_or_else(|| {
                        LogiIntRefusal::certificate_failed("F07 fake fulfilled was not refused")
                    })?;
            if err1.code != FQUARRY_REF_435 || err1.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F07 fake fulfilled expected REF-435 exit 8, got {err1}"
                )));
            }
            let fake_requested = DemandCellBalance {
                fulfilled: bal.fulfilled,
                outside,
                shortage: 0,
                requested: bal.fulfilled.saturating_add(outside),
            };
            let err2 =
                validate_demand_cell_balance(&fake_requested, requested, bal.fulfilled, outside)
                    .err()
                    .ok_or_else(|| {
                        LogiIntRefusal::certificate_failed("F07 dropped requested was not refused")
                    })?;
            if err2.code != FQUARRY_REF_435 || err2.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F07 dropped requested expected REF-435 exit 8, got {err2}"
                )));
            }
            controls_verified.push("f07:fake-fulfilled-80-ref-435-exit-8".to_string());
            controls_verified.push("f07:dropped-requested-70-ref-435-exit-8".to_string());
            cert.refusal_code = Some(err1.code);
            cert.refusal_exit = Some(err1.exit_code);
            cert
        }
        "scales" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let mut cert = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: 0,
                arcs,
            })?;

            let rows = fix.tables.get("inputs.gap_checks").ok_or_else(|| {
                LogiIntRefusal::certificate_failed("F08 missing [[inputs.gap_checks]]")
            })?;
            let mut observed_bound_refusal: Option<LogiIntRefusal> = None;
            for row in rows {
                let id = req_str(row, "id")?;
                let u =
                    ExactGapRatio::new(req_i128(row, "u_usd_num")?, req_u128(row, "u_usd_den")?)?;
                let l =
                    ExactGapRatio::new(req_i128(row, "l_usd_num")?, req_u128(row, "l_usd_den")?)?;
                let exp_g = ExactGapRatio::new(
                    req_i128(row, "expected_gap_num")?,
                    req_u128(row, "expected_gap_den")?,
                )?;
                let exp_within = req_bool(row, "expected_within_bound")?;
                let g = compute_optimality_gap_usd(u, l)?;
                if g != exp_g {
                    return Err(LogiIntRefusal::certificate_failed(format!(
                        "F08 gap check `{id}` mismatch: expected {exp_g}, got {g}"
                    )));
                }
                let bound_check = require_within_optimality_bound(g);
                let within = bound_check.is_ok();
                if within != exp_within {
                    return Err(LogiIntRefusal::certificate_failed(format!(
                        "F08 gap check `{id}` bound pass mismatch: expected {exp_within}, got {within}"
                    )));
                }
                if let Err(refusal) = bound_check
                    && observed_bound_refusal.is_none()
                {
                    observed_bound_refusal = Some(refusal);
                }
                controls_verified.push(format!("f08:{id}:{g}:within={within}"));
            }
            let bound_err = observed_bound_refusal.ok_or_else(|| {
                LogiIntRefusal::certificate_failed(
                    "F08 scales fixture did not exercise an out-of-bound optimality gap refusal",
                )
            })?;
            cert.refusal_code = Some(bound_err.code);
            cert.refusal_exit = Some(bound_err.exit_code);
            cert
        }
        "objective" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let mut cert = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: 0,
                arcs,
            })?;
            let best_u = cert
                .feasible_objective_cents
                .ok_or_else(|| LogiIntRefusal::certificate_failed("F09 missing feasible cost"))?;
            let valid_l = cert
                .lower_bound_cents
                .ok_or_else(|| LogiIntRefusal::certificate_failed("F09 missing lower bound"))?;

            // Subset $800 lower bound exceeds feasible $500 -> refused REF-435 exit 8.
            let invalid_l = req_i128(&fix.scalars, "inputs.invalid_subset_lower_bound_cents")?;
            let lb_err = validate_objective_lower_bound(best_u, invalid_l)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(
                        "F09 invalid $800 lower bound was not refused",
                    )
                })?;
            if lb_err.code != FQUARRY_REF_435 || lb_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F09 invalid bound expected REF-435 exit 8, got {lb_err}"
                )));
            }
            controls_verified.push("f09:invalid-800-bound-ref-435-exit-8".to_string());

            // Separate verification of $800 feasible schedule against valid $500 bound -> g = 3/8.
            let alt_u = req_i128(&fix.scalars, "inputs.alt_schedule_cost_cents")?;
            let alt_g = validate_objective_lower_bound(alt_u, valid_l)?;
            let exp_alt_g = ExactGapRatio::new(
                req_i128(&fix.scalars, "inputs.alt_schedule_expected_gap_num")?,
                req_u128(&fix.scalars, "inputs.alt_schedule_expected_gap_den")?,
            )?;
            if alt_g != exp_alt_g || alt_g.is_within_optimality_bound()? {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F09 alt $800 schedule gap mismatch: expected {exp_alt_g} (withheld), got {alt_g}"
                )));
            }
            controls_verified.push(format!(
                "f09:alt-800-schedule-feasible-gap-{alt_g}-withheld"
            ));
            cert.refusal_code = Some(lb_err.code);
            cert.refusal_exit = Some(lb_err.exit_code);
            cert
        }
        "infeasible_routes" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let outside = req_u64(&fix.scalars, "inputs.outside_supply_dry_st")?;
            let arcs = parse_arcs_table(fix, "inputs.arcs")?;
            let paper_flow = req_i64(&fix.scalars, "inputs.infeasible_paper_flow_dry_st")?;
            let first_res = req_str(&fix.scalars, "inputs.first_failed_resource")?;

            // Infeasible paper cost ($1,600 = 80 * $20 on A with cap 50) must fail REF-435 naming
            // first failed resource (`A->C:release_cap=50`).
            let signed_a_only = SignedNetworkProblem {
                nodes: vec![
                    NodeBalance {
                        id: "A".to_string(),
                        balance: paper_flow,
                    },
                    NodeBalance {
                        id: "C".to_string(),
                        balance: -paper_flow,
                    },
                ],
                arcs: arcs.clone(),
            };
            let mut paper_flows = BTreeMap::new();
            paper_flows.insert("A->C".to_string(), paper_flow);
            let paper_err = check_signed_network_flows(&signed_a_only, &paper_flows)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F10 infeasible paper cost was not refused")
                })?;
            if paper_err.code != FQUARRY_REF_435
                || paper_err.exit_code != FQUARRY_REF_435_EXIT
                || !paper_err.detail.contains(first_res)
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F10 paper-cost check expected REF-435 exit 8 naming `{first_res}`, got {paper_err}"
                )));
            }
            controls_verified.push(format!("f10:paper-1600-ref-435-exit-8:{first_res}"));

            // Adapter guard (E557): missing, negative, and non-finite edge weights refused.
            for (label, bad_w) in [
                ("missing", EdgeWeightInput::Missing),
                ("negative", EdgeWeightInput::Negative(-500)),
                ("non-finite", EdgeWeightInput::NonFinite("NaN".to_string())),
            ] {
                let e = validate_edge_weight("A->C", &bad_w).err().ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(format!(
                        "F10 adapter failed to refuse {label} edge weight"
                    ))
                })?;
                if e.code != FQUARRY_REF_435 || e.exit_code != FQUARRY_REF_435_EXIT {
                    return Err(LogiIntRefusal::certificate_failed(format!(
                        "F10 adapter `{label}` weight expected REF-435 exit 8, got {e}"
                    )));
                }
            }
            controls_verified
                .push("f10:e557-adapter-refuses-missing-negative-nonfinite".to_string());

            // A-only graph solved with explicit shortage (fulfilled 50, shortage 30, cost $1,000).
            let mut cert = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: outside,
                arcs,
            })?;
            let bal = cert
                .demand_balance
                .as_ref()
                .ok_or_else(|| LogiIntRefusal::certificate_failed("F10 missing demand_balance"))?;
            if bal.fulfilled != req_u64(&fix.scalars, "expected.fulfilled_dry_st")?
                || bal.shortage != req_u64(&fix.scalars, "expected.shortage_dry_st")?
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F10 shortage balance mismatch: {bal:?}"
                )));
            }
            cert.refusal_code = Some(paper_err.code);
            cert.refusal_exit = Some(paper_err.exit_code);
            cert
        }
        "overflow" => {
            let requested = req_u64(&fix.scalars, "inputs.requested_dry_st")?;
            let lane_id = req_str(&fix.scalars, "inputs.lane_id")?.to_string();
            let lane_cap = req_u64(&fix.scalars, "inputs.lane_capacity")?;
            let unit_cost = req_i128(&fix.scalars, "inputs.unit_cost_minor_units")?;
            let wrapped_claim = req_i128(&fix.scalars, "inputs.wrapped_i64_claim")?;
            let arcs = vec![NetworkArc {
                id: lane_id.clone(),
                from: "S".to_string(),
                to: "D".to_string(),
                capacity: Some(lane_cap),
                unit_cost_cents: unit_cost,
            }];
            let mut cert = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: Some(requested),
                outside_supply_dry_st: 0,
                arcs: arcs.clone(),
            })?;
            let exact_i128 = cert.feasible_objective_cents.ok_or_else(|| {
                LogiIntRefusal::certificate_failed("F11 missing exact i128 objective")
            })?;
            if exact_i128 <= i128::from(i64::MAX) {
                return Err(LogiIntRefusal::certificate_failed(
                    "F11 objective did not exceed i64::MAX",
                ));
            }
            // Checked i64 path MUST refuse FQUARRY-REF-104 exit 3.
            let i64_err = recompute_objective_i64_checked(&cert.flows, &arcs)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(
                        "F11 checked i64 path failed to refuse overflow",
                    )
                })?;
            if i64_err.code != FQUARRY_REF_104 || i64_err.exit_code != FQUARRY_REF_104_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F11 i64 overflow expected REF-104 exit 3, got {i64_err}"
                )));
            }
            let exp_i64_code = req_str(&fix.scalars, "inputs.expected_i64_refusal_code")?;
            let exp_i64_exit = req_u8(&fix.scalars, "inputs.expected_i64_refusal_exit")?;
            if i64_err.code != exp_i64_code || i64_err.exit_code != exp_i64_exit {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F11 i64 refusal mismatch: fixture expected {exp_i64_code} (exit {exp_i64_exit}), got {i64_err}"
                )));
            }
            controls_verified.push("f11:i64-checked-overflow-ref-104-exit-3".to_string());

            // Backend reporting wrapped i64 value MUST fail FQUARRY-REF-435 exit 8.
            let wrap_err = check_candidate_objective_against_i128(wrapped_claim, exact_i128)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed("F11 wrapped i64 claim was not refused")
                })?;
            if wrap_err.code != FQUARRY_REF_435 || wrap_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F11 wrapped i64 claim expected REF-435 exit 8, got {wrap_err}"
                )));
            }
            let exp_wrap_code = req_str(&fix.scalars, "inputs.expected_wrapped_refusal_code")?;
            let exp_wrap_exit = req_u8(&fix.scalars, "inputs.expected_wrapped_refusal_exit")?;
            if wrap_err.code != exp_wrap_code || wrap_err.exit_code != exp_wrap_exit {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F11 wrapped refusal mismatch: fixture expected {exp_wrap_code} (exit {exp_wrap_exit}), got {wrap_err}"
                )));
            }
            controls_verified.push("f11:wrapped-i64-backend-ref-435-exit-8".to_string());

            cert.status = SolveStatus::OverflowI64ExactI128;
            cert.refusal_code = Some(i64_err.code);
            cert.refusal_exit = Some(i64_err.exit_code);
            cert
        }
        "unbounded" => {
            // (a) F03 with demand bound removed -> refused BEFORE solving with FQUARRY-REF-455 exit 4.
            let missing_demand_err = enumerate_transport_order(&TransportOrderProblem {
                requested_dry_st: None,
                outside_supply_dry_st: 0,
                arcs: vec![
                    NetworkArc {
                        id: "A->C".to_string(),
                        from: "A".to_string(),
                        to: "C".to_string(),
                        capacity: Some(50),
                        unit_cost_cents: 2000,
                    },
                    NetworkArc {
                        id: "B->C".to_string(),
                        from: "B".to_string(),
                        to: "C".to_string(),
                        capacity: Some(30),
                        unit_cost_cents: 2300,
                    },
                ],
            })
            .err()
            .ok_or_else(|| {
                LogiIntRefusal::certificate_failed("F12a missing demand bound was not refused")
            })?;
            if missing_demand_err.code != FQUARRY_REF_455
                || missing_demand_err.exit_code != FQUARRY_REF_455_EXIT
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F12a missing demand bound expected REF-455 exit 4, got {missing_demand_err}"
                )));
            }
            let exp_miss_code = req_str(&fix.scalars, "inputs.missing_demand_refusal_code")?;
            let exp_miss_exit = req_u8(&fix.scalars, "inputs.missing_demand_refusal_exit")?;
            if missing_demand_err.code != exp_miss_code
                || missing_demand_err.exit_code != exp_miss_exit
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F12a missing demand refusal mismatch: fixture expected {exp_miss_code} (exit {exp_miss_exit}), got {missing_demand_err}"
                )));
            }
            controls_verified.push("f12a:missing-demand-bound-ref-455-exit-4".to_string());

            // (b) Directed cycle with uncapped -$1/st rebate arc -> Unbounded, no receipt, no objective.
            let cycle_arcs = parse_arcs_table(fix, "inputs.cycle_arcs")?;
            let cycle_prob = SignedNetworkProblem {
                nodes: vec![
                    NodeBalance {
                        id: "X".to_string(),
                        balance: 0,
                    },
                    NodeBalance {
                        id: "Y".to_string(),
                        balance: 0,
                    },
                ],
                arcs: cycle_arcs,
            };
            let mut cert = enumerate_signed_network(&cycle_prob)?;
            if cert.status != SolveStatus::Unbounded
                || cert.feasible_objective_cents.is_some()
                || !cert.flows.is_empty()
            {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "F12b negative cycle did not yield clean Unbounded status: {cert:?}"
                )));
            }
            controls_verified.push("f12b:uncapped-negative-cycle-unbounded-no-receipt".to_string());
            cert.refusal_code = Some(missing_demand_err.code);
            cert.refusal_exit = Some(missing_demand_err.exit_code);
            cert
        }
        "rounding_adversary" => {
            let spec = RoundingAdversarySpec {
                truck_slot_capacity_trucks: req_u64(
                    &fix.scalars,
                    "inputs.truck_slot_capacity_trucks",
                )?,
                truck_payload_dry_st: req_u64(&fix.scalars, "inputs.truck_payload_dry_st")?,
                p1_id: req_str(&fix.scalars, "inputs.p1_id")?.to_string(),
                p1_demand_dry_st: req_u64(&fix.scalars, "inputs.p1_demand_dry_st")?,
                p1_local_cost_cents: req_i128(&fix.scalars, "inputs.p1_local_cost_cents")?,
                p1_outside_cost_cents: req_i128(&fix.scalars, "inputs.p1_outside_cost_cents")?,
                p2_id: req_str(&fix.scalars, "inputs.p2_id")?.to_string(),
                p2_demand_dry_st: req_u64(&fix.scalars, "inputs.p2_demand_dry_st")?,
                p2_local_cost_cents: req_i128(&fix.scalars, "inputs.p2_local_cost_cents")?,
                p2_outside_cost_cents: req_i128(&fix.scalars, "inputs.p2_outside_cost_cents")?,
            };
            let mut cert = evaluate_rounding_adversary(&spec)?;
            let r1 = req_u64(&fix.scalars, "inputs.naive_rounded_p1_trucks")?;
            let r2 = req_u64(&fix.scalars, "inputs.naive_rounded_p2_trucks")?;
            let round_err = validate_rounding_adversary_claim(&spec, r1, r2)
                .err()
                .ok_or_else(|| {
                    LogiIntRefusal::certificate_failed(
                        "rounding adversary naive 1+1=2 truck rounding was not refused",
                    )
                })?;
            if round_err.code != FQUARRY_REF_435 || round_err.exit_code != FQUARRY_REF_435_EXIT {
                return Err(LogiIntRefusal::certificate_failed(format!(
                    "rounding adversary expected REF-435 exit 8, got {round_err}"
                )));
            }
            controls_verified.push("ra01:naive-rounding-2-gt-1-slot-ref-435-exit-8".to_string());
            cert.refusal_code = Some(round_err.code);
            cert.refusal_exit = Some(round_err.exit_code);
            cert
        }
        other => {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "unsupported fixture kind `{other}` in `{}`",
                fix.family_id
            )));
        }
    };

    assert_cert_matches_fixture(fix, &cert)?;

    #[derive(Serialize)]
    struct CanonicalFamilyOutput<'a> {
        b4_synonym: &'a str,
        cut: &'a str,
        discrete_feasible: bool,
        discrete_gap_cents: Option<String>,
        embedded_controls_verified: &'a [String],
        family_id: &'a str,
        feasible_objective_cents: Option<String>,
        fixture_digest: &'a str,
        flows: &'a BTreeMap<String, i64>,
        gap: String,
        lower_bound_cents: Option<String>,
        plan_name: &'a str,
        refusal_code: &'a Option<String>,
        refusal_exit: Option<u8>,
        status: &'a str,
        step_id: &'a str,
        synthetic: bool,
        within_optimality_gap: bool,
    }

    let payload = CanonicalFamilyOutput {
        b4_synonym: &fix.b4_synonym,
        cut,
        discrete_feasible: cert.discrete_feasible,
        discrete_gap_cents: cert.discrete_gap_cents.map(|v| v.to_string()),
        embedded_controls_verified: &controls_verified,
        family_id: &fix.family_id,
        feasible_objective_cents: cert.feasible_objective_cents.map(|v| v.to_string()),
        fixture_digest: fix.raw_digest.as_str(),
        flows: &cert.flows,
        gap: cert.gap.canonical_string(),
        lower_bound_cents: cert.lower_bound_cents.map(|v| v.to_string()),
        plan_name: &fix.plan_name,
        refusal_code: &cert.refusal_code,
        refusal_exit: cert.refusal_exit,
        status: cert.status.as_str(),
        step_id: &fix.step_id,
        synthetic: true,
        within_optimality_gap: cert.within_optimality_gap,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| LogiIntRefusal::certificate_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| LogiIntRefusal::certificate_failed(format!("UTF-8 error: {e}")))?;

    Ok(FamilyRunResult {
        family_id: fix.family_id.clone(),
        step_id: fix.step_id.clone(),
        plan_name: fix.plan_name.clone(),
        b4_synonym: fix.b4_synonym.clone(),
        cut: cut.to_string(),
        fixture_digest: fix.raw_digest.clone(),
        certificate: cert,
        embedded_controls_verified: controls_verified,
        canonical_output_json,
        output_digest,
    })
}

// ============================================================================
// 7. Mutated verifier controls (4 AC controls + rounding adversary)
// ============================================================================

/// Check a submitted step-id list against the exact 12-family `GATE_LOGI_02_STEP_IDS` roster.
/// Refuses missing, duplicated, or reordered steps with `FQUARRY-REF-435` (exit 8).
pub fn validate_family_roster_completeness(submitted: &[&str]) -> Result<(), LogiIntRefusal> {
    let mut seen = BTreeSet::new();
    for &step in submitted {
        if !seen.insert(step) {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "duplicate family step `{step}` in GATE-LOGI-02 roster"
            )));
        }
    }
    for &expected in &GATE_LOGI_02_STEP_IDS {
        if !seen.contains(expected) {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "missing required family `{expected}` from GATE-LOGI-02 roster"
            )));
        }
    }
    if submitted != GATE_LOGI_02_STEP_IDS {
        return Err(LogiIntRefusal::certificate_failed(
            "GATE-LOGI-02 family roster order or membership mismatch",
        ));
    }
    Ok(())
}

/// Summary of the `mutated-controls` verification step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MutatedControlsResult {
    pub cut: String,
    pub control_ids: Vec<String>,
    pub rounding_adversary_output_digest: WireDigest,
    pub canonical_output_json: String,
    pub output_digest: WireDigest,
}

/// Execute all 4 AC mutated verifier controls plus the rounding adversary control:
/// 1. one family dropped from the bundle -> exit 8;
/// 2. F03's expected cost altered -> exit 8;
/// 3. F09 receipt presenting the `$800` bound as valid -> exit 8;
/// 4. duplicated family step -> exit 8;
/// 5. rounding adversary ("two products competing for the last truck slot") -> naive rounding
///    rejected with exit 8 while exact integer optimum is certified.
pub fn run_mutated_controls(
    by_step: &BTreeMap<String, LogiIntFixture>,
    rounding_adversary: &LogiIntFixture,
    cut: &str,
) -> Result<MutatedControlsResult, LogiIntRefusal> {
    let mut control_details: BTreeMap<String, String> = BTreeMap::new();

    // Control 1: drop one family (`f12-unbounded`) from the bundle roster -> REF-435 exit 8.
    let dropped: Vec<&str> = GATE_LOGI_02_STEP_IDS
        .iter()
        .copied()
        .filter(|&s| s != "f12-unbounded")
        .collect();
    let drop_err = validate_family_roster_completeness(&dropped)
        .err()
        .ok_or_else(|| {
            LogiIntRefusal::certificate_failed("drop-family control unexpectedly succeeded")
        })?;
    if drop_err.code != FQUARRY_REF_435 || drop_err.exit_code != FQUARRY_REF_435_EXIT {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "drop-family control expected REF-435 exit 8, got {drop_err}"
        )));
    }
    control_details.insert(
        "drop-family-from-bundle".to_string(),
        format!("{}:exit={}", drop_err.code, drop_err.exit_code),
    );

    // Control 2: alter F03's expected cost -> REF-435 exit 8.
    let mut f03_mut = by_step
        .get("f03-capacity")
        .ok_or_else(|| LogiIntRefusal::certificate_failed("missing `f03-capacity` fixture"))?
        .clone();
    f03_mut.expected_objective_cents = Some(169_100);
    let f03_err = run_case(&f03_mut, cut).err().ok_or_else(|| {
        LogiIntRefusal::certificate_failed("alter-f03-expected-cost control unexpectedly succeeded")
    })?;
    if f03_err.code != FQUARRY_REF_435 || f03_err.exit_code != FQUARRY_REF_435_EXIT {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "alter-f03-expected-cost control expected REF-435 exit 8, got {f03_err}"
        )));
    }
    control_details.insert(
        "alter-f03-expected-cost".to_string(),
        format!("{}:exit={}", f03_err.code, f03_err.exit_code),
    );

    // Control 3: F09 receipt presenting `$800` (80_000 c) bound as valid on `$500` graph -> exit 8.
    let f09_fix = by_step
        .get("f09-objective")
        .ok_or_else(|| LogiIntRefusal::certificate_failed("missing `f09-objective` fixture"))?;
    let f09_res = run_case(f09_fix, cut)?;
    let best_u = f09_res.certificate.feasible_objective_cents.unwrap_or(0);
    let f09_err = validate_objective_lower_bound(best_u, 80_000)
        .err()
        .ok_or_else(|| {
            LogiIntRefusal::certificate_failed(
                "f09-invalid-800-bound control unexpectedly succeeded",
            )
        })?;
    if f09_err.code != FQUARRY_REF_435 || f09_err.exit_code != FQUARRY_REF_435_EXIT {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "f09-invalid-800-bound control expected REF-435 exit 8, got {f09_err}"
        )));
    }
    control_details.insert(
        "f09-invalid-800-bound".to_string(),
        format!("{}:exit={}", f09_err.code, f09_err.exit_code),
    );

    // Control 4: duplicated family step (`f01-signed-balances` twice) -> REF-435 exit 8.
    let mut dup: Vec<&str> = Vec::with_capacity(GATE_LOGI_02_STEP_IDS.len() + 1);
    dup.push("f01-signed-balances");
    dup.extend_from_slice(&GATE_LOGI_02_STEP_IDS);
    let dup_err = validate_family_roster_completeness(&dup)
        .err()
        .ok_or_else(|| {
            LogiIntRefusal::certificate_failed(
                "duplicate-family-step control unexpectedly succeeded",
            )
        })?;
    if dup_err.code != FQUARRY_REF_435 || dup_err.exit_code != FQUARRY_REF_435_EXIT {
        return Err(LogiIntRefusal::certificate_failed(format!(
            "duplicate-family-step control expected REF-435 exit 8, got {dup_err}"
        )));
    }
    control_details.insert(
        "duplicate-family-step".to_string(),
        format!("{}:exit={}", dup_err.code, dup_err.exit_code),
    );

    // Control 5: rounding adversary ("two products competing for the last truck slot").
    let ra_res = run_case(rounding_adversary, cut)?;
    control_details.insert(
        "rounding-adversary-slot-breach".to_string(),
        format!(
            "FQUARRY-REF-435:exit=8:cert={}",
            ra_res.output_digest.as_str()
        ),
    );

    #[derive(Serialize)]
    struct CanonicalMutatedControls<'a> {
        control_details: &'a BTreeMap<String, String>,
        cut: &'a str,
        rounding_adversary_output_digest: &'a str,
        synthetic: bool,
    }
    let payload = CanonicalMutatedControls {
        control_details: &control_details,
        cut,
        rounding_adversary_output_digest: ra_res.output_digest.as_str(),
        synthetic: true,
    };
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET)
        .map_err(|e| LogiIntRefusal::certificate_failed(format!("JCS encode failed: {e}")))?;
    let output_digest = blake3_wire_digest(&jcs);
    let canonical_output_json = String::from_utf8(jcs)
        .map_err(|e| LogiIntRefusal::certificate_failed(format!("UTF-8 error: {e}")))?;

    Ok(MutatedControlsResult {
        cut: cut.to_string(),
        control_ids: GATE_LOGI_02_MUTATED_CONTROL_IDS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        rounding_adversary_output_digest: ra_res.output_digest,
        canonical_output_json,
        output_digest,
    })
}

/// Verify that every refusal code/exit in `REGISTERED_LOGI_INT_REFUSALS` exists identically in
/// `registries/refusals.toml` (std-only parser).
pub fn verify_refusal_codes_against_registry_toml(
    refusals_toml: &str,
) -> Result<(), LogiIntRefusal> {
    let mut found: BTreeMap<String, u8> = BTreeMap::new();
    let mut cur_code: Option<String> = None;
    let mut cur_exit: Option<u8> = None;

    let flush = |cur_code: &mut Option<String>,
                 cur_exit: &mut Option<u8>,
                 found: &mut BTreeMap<String, u8>|
     -> Result<(), LogiIntRefusal> {
        if let Some(code) = cur_code.take() {
            let exit = cur_exit.take().ok_or_else(|| {
                LogiIntRefusal::certificate_failed(format!("refusal row `{code}` missing exit"))
            })?;
            if found.insert(code.clone(), exit).is_some() {
                return Err(LogiIntRefusal::certificate_failed(format!(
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
                LogiIntRefusal::certificate_failed(format!("invalid exit in refusals.toml: {e}"))
            })?;
            cur_exit = Some(val);
        }
    }
    flush(&mut cur_code, &mut cur_exit, &mut found)?;

    for &(code, expected_exit) in &REGISTERED_LOGI_INT_REFUSALS {
        let Some(&actual_exit) = found.get(code) else {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "refusal code `{code}` is not registered in registries/refusals.toml"
            )));
        };
        if actual_exit != expected_exit {
            return Err(LogiIntRefusal::certificate_failed(format!(
                "refusal code `{code}` exit mismatch vs registries/refusals.toml: expected {expected_exit}, got {actual_exit}"
            )));
        }
    }
    Ok(())
}

// ============================================================================
// 8. BD-013 trust-root registration & offline rerun entry point
// ============================================================================

/// Canonical mutated-controls digest bound into `OperatingCharacteristic::Deterministic`.
pub fn gate_logi_02_mutated_controls_digest() -> WireDigest {
    let controls: Vec<&str> = GATE_LOGI_02_MUTATED_CONTROL_IDS.to_vec();
    let jcs = to_jcs_bytes(&controls, VERIFY_BUDGET).expect("static control list JCS");
    blake3_wire_digest(&jcs)
}

/// Deterministic pinned fixture inputs for `GATE-LOGI-02` (12 families + rounding adversary).
pub fn gate_logi_02_pinned_inputs() -> Vec<PinnedInput> {
    let mut out: Vec<PinnedInput> = PINNED_GATE_LOGI_02_FIXTURES
        .iter()
        .map(|&(step_id, raw)| PinnedInput {
            name: step_id.to_string(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::ProtocolControl,
        })
        .collect();
    out.push(PinnedInput {
        name: PINNED_ROUNDING_ADVERSARY_FIXTURE.0.to_string(),
        digest: blake3_wire_digest(PINNED_ROUNDING_ADVERSARY_FIXTURE.1.as_bytes()),
        provenance: FixtureProvenance::ProtocolControl,
    });
    out
}

/// Read-only deterministic offline rerun for `RegisteredEntryPoint::BuiltinGateLogi02V1`.
///
/// Consumes only `bundle.inputs` (verifying all 12 pinned family fixture digests plus the
/// rounding adversary digest) and the trust-root-validated typed `argv`
/// (`--mode deterministic --cut <cut>`), evaluates all 12 families plus the registered
/// `mutated-controls` step from scratch, and returns canonical `OutputDigest`s.
pub fn rerun_gate_logi_02_v1(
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
        detail: format!("failed parsing pinned GATE-LOGI-02 fixtures: {e}"),
    })?;
    let rounding_adv =
        load_pinned_rounding_adversary().map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("failed parsing pinned rounding adversary fixture: {e}"),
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
    let ra_matched = inputs
        .iter()
        .any(|inp| inp.name == rounding_adv.step_id && inp.digest == rounding_adv.raw_digest);
    if !ra_matched {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: rounding_adv.step_id.clone(),
            detail: format!(
                "bundle pinned inputs missing or mismatched digest for `{}` (expected {})",
                rounding_adv.step_id, rounding_adv.raw_digest
            ),
        });
    }

    let mut outputs = Vec::with_capacity(GATE_LOGI_02_STEP_IDS.len() + 1);
    for fix in &roster {
        let res = run_case(fix, cut_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("family `{}` failed: {e}", fix.family_id),
        })?;
        outputs.push(OutputDigest {
            name: res.step_id,
            digest: res.output_digest,
        });
    }
    let mut_res = run_mutated_controls(&by_step, &rounding_adv, cut_val).map_err(|e| {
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
