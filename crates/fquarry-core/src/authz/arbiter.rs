//! `BD-049.02` (`GATE-AUTH-02` capability, plan §33.1 / §33.5 / §33.9) —
//! Pooled arbiter candidate, disjoint & parent baselines, independently derived
//! exact feasible oracle (`ADR-VERIFY-04`), and per-stratum `KILL-AUTH-2` evaluation.
//!
//! Pure deterministic domain arithmetic (`u128`/`i128` + `ExactRatio`, zero floats,
//! zero I/O, zero wall-clock reads). Producer evaluation yields `PassSelfVerified`
//! or `WithheldKillAuth2`; formal capability admission requires an independent
//! `fquarry-verify` `Pass` receipt (§40.5).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

use crate::money::ExactRatio;
use crate::refusal::RefusalCode;

pub const FQUARRY_REF_304: &str = RefusalCode::Ref304.as_str();
pub const FQUARRY_REF_305: &str = RefusalCode::Ref305.as_str();
pub const FQUARRY_REF_491: &str = RefusalCode::Ref491.as_str();

const NANOS_PER_MINUTE: u128 = 60_000_000_000;
const TRACE_DOMAIN_TAG: &[u8] = b"fquarry.gate-auth-02.trace.v1\0";
const MAX_EXACT_ORACLE_BATCH_SIZE: usize = 20;

/// Typed errors for arbiter validation and arithmetic overflow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArbiterError {
    InvalidTrace(&'static str),
    Overflow(&'static str),
    BatchTooLargeForExactOracle { batch_id: String, count: usize },
    Wire(String),
}

impl ArbiterError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidTrace(_) | Self::Wire(_) => FQUARRY_REF_491,
            Self::Overflow(_) => RefusalCode::Ref104.as_str(),
            Self::BatchTooLargeForExactOracle { .. } => RefusalCode::Ref236.as_str(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::InvalidTrace(_) | Self::Wire(_) => 8,
            Self::Overflow(_) => 3,
            Self::BatchTooLargeForExactOracle { .. } => 8,
        }
    }
}

impl fmt::Display for ArbiterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): ", self.code(), self.exit_code())?;
        match self {
            Self::InvalidTrace(reason) | Self::Overflow(reason) => f.write_str(reason),
            Self::BatchTooLargeForExactOracle { batch_id, count } => write!(
                f,
                "batch `{batch_id}` has {count} eligible opportunities exceeding exact oracle bound {MAX_EXACT_ORACLE_BATCH_SIZE}"
            ),
            Self::Wire(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for ArbiterError {}

/// Coupled three-axis physical resource vector (`dry_st`, `slot_minutes`, `headroom_m3`).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct ResourceVector {
    pub dry_st: ExactU128,
    pub slot_minutes: ExactU128,
    pub headroom_m3: ExactU128,
}

impl ResourceVector {
    pub const ZERO: Self = Self {
        dry_st: ExactU128(0),
        slot_minutes: ExactU128(0),
        headroom_m3: ExactU128(0),
    };

    pub const fn new(dry_st: u128, slot_minutes: u128, headroom_m3: u128) -> Self {
        Self {
            dry_st: ExactU128(dry_st),
            slot_minutes: ExactU128(slot_minutes),
            headroom_m3: ExactU128(headroom_m3),
        }
    }

    pub const fn is_zero(self) -> bool {
        self.dry_st.value() == 0 && self.slot_minutes.value() == 0 && self.headroom_m3.value() == 0
    }

    pub const fn fits_within(self, cap: Self) -> bool {
        self.dry_st.value() <= cap.dry_st.value()
            && self.slot_minutes.value() <= cap.slot_minutes.value()
            && self.headroom_m3.value() <= cap.headroom_m3.value()
    }

    pub fn checked_add(self, rhs: Self) -> Result<Self, ArbiterError> {
        Ok(Self::new(
            self.dry_st
                .value()
                .checked_add(rhs.dry_st.value())
                .ok_or(ArbiterError::Overflow("dry_st overflow"))?,
            self.slot_minutes
                .value()
                .checked_add(rhs.slot_minutes.value())
                .ok_or(ArbiterError::Overflow("slot_minutes overflow"))?,
            self.headroom_m3
                .value()
                .checked_add(rhs.headroom_m3.value())
                .ok_or(ArbiterError::Overflow("headroom_m3 overflow"))?,
        ))
    }

    pub fn checked_sub(self, rhs: Self) -> Result<Self, ArbiterError> {
        Ok(Self::new(
            self.dry_st
                .value()
                .checked_sub(rhs.dry_st.value())
                .ok_or(ArbiterError::Overflow("dry_st underflow"))?,
            self.slot_minutes
                .value()
                .checked_sub(rhs.slot_minutes.value())
                .ok_or(ArbiterError::Overflow("slot_minutes underflow"))?,
            self.headroom_m3
                .value()
                .checked_sub(rhs.headroom_m3.value())
                .ok_or(ArbiterError::Overflow("headroom_m3 underflow"))?,
        ))
    }
}

/// Hard contract priority vs discretionary spot request (§33.5 step 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PriorityClass {
    FirmContract,
    Discretionary,
}

/// Allocation lane under test or baseline comparison.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AllocationLane {
    Pooled,
    Disjoint,
    ParentFifo,
}

/// Authorized fallback lane under `KILL-AUTH-2` (§33.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FallbackLane {
    DisjointPreallocation,
    ParentOperatedBaseline,
}

/// Single durable disposition per opportunity (`INV-AUTH-2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ArbiterDispositionKind {
    Committed,
    RefusedCapacity,
    HeldObligation,
    DroppedIneligible,
}

impl ArbiterDispositionKind {
    pub const fn refusal_code(self) -> Option<&'static str> {
        match self {
            Self::Committed | Self::DroppedIneligible => None,
            Self::RefusedCapacity => Some(FQUARRY_REF_304),
            Self::HeldObligation => Some(FQUARRY_REF_305),
        }
    }
}

/// One frozen opportunity with arrival, registered decision deadline, and disposition clock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArbiterOpportunity {
    pub id: String,
    pub batch_id: String,
    pub desk: String,
    pub stratum: String,
    pub priority: PriorityClass,
    pub demand: ResourceVector,
    pub unit_contribution_cents: ExactU128,
    pub arrival_ns: PosixNanos,
    pub deadline_ns: PosixNanos,
    pub disposition_ns: PosixNanos,
    pub held: bool,
    pub ineligible_reason: Option<String>,
}

impl ArbiterOpportunity {
    pub fn total_contribution_cents(&self) -> Result<u128, ArbiterError> {
        self.demand
            .dry_st
            .value()
            .checked_mul(self.unit_contribution_cents.value())
            .ok_or(ArbiterError::Overflow("contribution_cents overflow"))
    }

    pub const fn is_eligible(&self) -> bool {
        !self.held && self.ineligible_reason.is_none() && self.demand.dry_st.value() > 0
    }

    pub const fn is_timely(&self) -> bool {
        self.disposition_ns.0 <= self.deadline_ns.0
    }

    pub fn latency_ns(&self) -> Result<u128, ArbiterError> {
        let diff = self
            .disposition_ns
            .0
            .checked_sub(self.arrival_ns.0)
            .ok_or(ArbiterError::InvalidTrace("disposition precedes arrival"))?;
        u128::try_from(diff).map_err(|_| ArbiterError::InvalidTrace("disposition precedes arrival"))
    }
}

/// Resource pool and disjoint desk quotas for one shift/slot batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatchPool {
    pub batch_id: String,
    pub pooled_capacity: ResourceVector,
    pub disjoint_quotas: BTreeMap<String, ResourceVector>,
}

impl BatchPool {
    /// Residual pooled capacity after deducting already-committed peer debits at the
    /// shared company-cell fence in the same batch (`BD-049.02` AC #5).
    /// Returns `None` (`FQUARRY-REF-304`) if cumulative peer debits exceed pooled capacity
    /// on any axis.
    pub fn residual_after_peer_debits(
        &self,
        peer_debits: &[ResourceVector],
    ) -> Result<Option<ResourceVector>, ArbiterError> {
        let mut total_peer = ResourceVector::ZERO;
        for debit in peer_debits {
            total_peer = total_peer.checked_add(*debit)?;
        }
        if !total_peer.fits_within(self.pooled_capacity) {
            return Ok(None);
        }
        self.pooled_capacity.checked_sub(total_peer).map(Some)
    }
}

/// Frozen synthetic opportunity trace with predeclared strata and deadline/tie rules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrozenTrace {
    pub trace_id: String,
    pub synthetic: bool,
    pub deadline_rule: String,
    pub tie_order_rule: String,
    pub required_strata: Vec<String>,
    pub batches: Vec<BatchPool>,
    pub opportunities: Vec<ArbiterOpportunity>,
}

impl FrozenTrace {
    pub fn validate(&self) -> Result<(), ArbiterError> {
        if !self.synthetic {
            return Err(ArbiterError::InvalidTrace(
                "GATE-AUTH-02 M0-M1 traces must carry synthetic=true",
            ));
        }
        if self.trace_id.trim().is_empty()
            || self.deadline_rule.trim().is_empty()
            || self.tie_order_rule.trim().is_empty()
            || self.required_strata.is_empty()
            || self.required_strata.iter().any(|s| s.trim().is_empty())
        {
            return Err(ArbiterError::InvalidTrace(
                "trace_id, deadline_rule, tie_order_rule, and non-empty required_strata are required",
            ));
        }
        let mut seen_strata = BTreeSet::new();
        for stratum in &self.required_strata {
            if !seen_strata.insert(stratum.as_str()) {
                return Err(ArbiterError::InvalidTrace(
                    "duplicate entry in required_strata",
                ));
            }
        }
        let mut batch_map = BTreeMap::new();
        for batch in &self.batches {
            if batch.batch_id.trim().is_empty() {
                return Err(ArbiterError::InvalidTrace("batch_id must be non-empty"));
            }
            if batch_map.insert(batch.batch_id.as_str(), batch).is_some() {
                return Err(ArbiterError::InvalidTrace("duplicate batch_id in trace"));
            }
            let mut sum = ResourceVector::ZERO;
            for (desk, quota) in &batch.disjoint_quotas {
                if desk.trim().is_empty() {
                    return Err(ArbiterError::InvalidTrace(
                        "disjoint_quotas desk name must be non-empty",
                    ));
                }
                sum = sum.checked_add(*quota)?;
            }
            if !sum.fits_within(batch.pooled_capacity) {
                return Err(ArbiterError::InvalidTrace(
                    "sum of disjoint desk quotas exceeds pooled_capacity",
                ));
            }
        }
        let mut seen_ids = BTreeSet::new();
        for op in &self.opportunities {
            if op.id.trim().is_empty() || op.desk.trim().is_empty() || op.stratum.trim().is_empty()
            {
                return Err(ArbiterError::InvalidTrace(
                    "opportunity id, desk, and stratum must be non-empty",
                ));
            }
            if op.held && op.ineligible_reason.is_some() {
                return Err(ArbiterError::InvalidTrace(
                    "opportunity cannot be both held and marked ineligible",
                ));
            }
            if op
                .ineligible_reason
                .as_deref()
                .is_some_and(|r| r.trim().is_empty())
            {
                return Err(ArbiterError::InvalidTrace(
                    "ineligible_reason must be non-empty when present",
                ));
            }
            if !seen_ids.insert(op.id.as_str()) {
                return Err(ArbiterError::InvalidTrace(
                    "duplicate OpportunityId in trace",
                ));
            }
            if !batch_map.contains_key(op.batch_id.as_str()) {
                return Err(ArbiterError::InvalidTrace(
                    "opportunity references unknown batch_id",
                ));
            }
            if op.deadline_ns.0 < op.arrival_ns.0 || op.disposition_ns.0 < op.arrival_ns.0 {
                return Err(ArbiterError::InvalidTrace(
                    "deadline_ns and disposition_ns must be >= arrival_ns",
                ));
            }
            let _ = op.total_contribution_cents()?;
        }
        Ok(())
    }

    /// Canonical domain-separated BLAKE3-256 digest of the frozen trace.
    pub fn digest(&self) -> Result<WireDigest, ArbiterError> {
        self.validate()?;
        let canonical = to_jcs_bytes(
            self,
            DecodeBudget::new(4 * 1024 * 1024, 4 * 1024 * 1024, 32, 8192),
        )
        .map_err(|e| ArbiterError::Wire(e.to_string()))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(TRACE_DOMAIN_TAG);
        hasher.update(&canonical);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|e| ArbiterError::Wire(e.to_string()))
    }
}

/// Per-opportunity outcome produced by an allocator or oracle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpportunityDecision {
    pub id: String,
    pub batch_id: String,
    pub desk: String,
    pub stratum: String,
    pub priority: PriorityClass,
    pub disposition: ArbiterDispositionKind,
    pub refusal_code: Option<String>,
    pub fulfilled_dry_st: ExactU128,
    pub contribution_cents: ExactU128,
    pub timely: bool,
    pub latency_ns: ExactU128,
}

/// Complete allocation result on one trace under one lane.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllocationOutcome {
    pub trace_id: String,
    pub lane: AllocationLane,
    pub decisions: Vec<OpportunityDecision>,
    pub total_fulfilled_dry_st: ExactU128,
    pub total_contribution_cents: ExactU128,
}

/// Independent exact feasible oracle solution on one trace (`ADR-VERIFY-04`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExactOracleSolution {
    pub trace_id: String,
    pub committed_ids: BTreeSet<String>,
    pub total_feasible_dry_st: ExactU128,
    pub total_contribution_cents: ExactU128,
    pub per_stratum_dry_st: BTreeMap<String, ExactU128>,
    pub per_stratum_contribution_cents: BTreeMap<String, ExactU128>,
}

impl ExactOracleSolution {
    pub fn digest(&self) -> Result<WireDigest, ArbiterError> {
        let canonical = to_jcs_bytes(
            self,
            DecodeBudget::new(2 * 1024 * 1024, 2 * 1024 * 1024, 32, 4096),
        )
        .map_err(|e| ArbiterError::Wire(e.to_string()))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"fquarry.gate-auth-02.oracle.v1\0");
        hasher.update(&canonical);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|e| ArbiterError::Wire(e.to_string()))
    }
}

/// Stable tie order for pooled discretionary allocation:
/// 1. `unit_contribution_cents` descending (rank-aware value density),
/// 2. `arrival_ns` ascending,
/// 3. `OpportunityId` ascending (total deterministic tie-break).
fn pooled_discretionary_cmp(a: &&ArbiterOpportunity, b: &&ArbiterOpportunity) -> Ordering {
    b.unit_contribution_cents
        .value()
        .cmp(&a.unit_contribution_cents.value())
        .then_with(|| a.arrival_ns.0.cmp(&b.arrival_ns.0))
        .then_with(|| a.id.cmp(&b.id))
}

/// Stable tie order for firm-priority and parent-FIFO allocation:
/// `(arrival_ns ascending, OpportunityId ascending)`.
fn stable_arrival_cmp(a: &&ArbiterOpportunity, b: &&ArbiterOpportunity) -> Ordering {
    a.arrival_ns
        .0
        .cmp(&b.arrival_ns.0)
        .then_with(|| a.id.cmp(&b.id))
}

fn make_decision(
    op: &ArbiterOpportunity,
    disposition: ArbiterDispositionKind,
) -> Result<OpportunityDecision, ArbiterError> {
    let latency = op.latency_ns()?;
    let (fulfilled_dry_st, contribution_cents) = if disposition == ArbiterDispositionKind::Committed
    {
        (op.demand.dry_st.value(), op.total_contribution_cents()?)
    } else {
        (0, 0)
    };
    Ok(OpportunityDecision {
        id: op.id.clone(),
        batch_id: op.batch_id.clone(),
        desk: op.desk.clone(),
        stratum: op.stratum.clone(),
        priority: op.priority,
        disposition,
        refusal_code: disposition.refusal_code().map(str::to_owned),
        fulfilled_dry_st: ExactU128(fulfilled_dry_st),
        contribution_cents: ExactU128(contribution_cents),
        timely: op.is_eligible() && op.is_timely(),
        latency_ns: ExactU128(latency),
    })
}

/// Registered feasible pooled allocator (§33.5 step 3):
/// 1. Held and ineligible opportunities receive explicit typed dispositions without consuming resources.
/// 2. Established `FirmContract` priorities are served first in `(arrival_ns, id)` order.
/// 3. Remaining `Discretionary` requests are served from the shared pool in rank-aware
///    `(unit_contribution_cents desc, arrival_ns asc, id asc)` order under joint 3-axis feasibility.
pub fn allocate_pooled(trace: &FrozenTrace) -> Result<AllocationOutcome, ArbiterError> {
    allocate_with_lane(trace, AllocationLane::Pooled, None)
}

/// Pooled allocation at the shared company-cell fence after deducting concurrent
/// peer debits already committed in the same batch (`BD-049.02` AC #5).
/// Refuses unknown batch IDs or peer debits exceeding batch capacity.
pub fn allocate_pooled_with_peer_debits(
    trace: &FrozenTrace,
    peer_debits_by_batch: &BTreeMap<String, Vec<ResourceVector>>,
) -> Result<AllocationOutcome, ArbiterError> {
    allocate_with_lane(trace, AllocationLane::Pooled, Some(peer_debits_by_batch))
}

/// Disjoint per-desk preallocation baseline on the exact same cut (`KILL-AUTH-2` primary fallback).
pub fn allocate_disjoint(trace: &FrozenTrace) -> Result<AllocationOutcome, ArbiterError> {
    allocate_with_lane(trace, AllocationLane::Disjoint, None)
}

/// Parent-operated FIFO baseline on the exact same cut (`KILL-AUTH-2` secondary fallback).
pub fn allocate_parent_fifo(trace: &FrozenTrace) -> Result<AllocationOutcome, ArbiterError> {
    allocate_with_lane(trace, AllocationLane::ParentFifo, None)
}

fn allocate_with_lane(
    trace: &FrozenTrace,
    lane: AllocationLane,
    peer_debits_by_batch: Option<&BTreeMap<String, Vec<ResourceVector>>>,
) -> Result<AllocationOutcome, ArbiterError> {
    trace.validate()?;
    let batch_map: BTreeMap<&str, &BatchPool> = trace
        .batches
        .iter()
        .map(|b| (b.batch_id.as_str(), b))
        .collect();
    if let Some(peer_map) = peer_debits_by_batch {
        for batch_id in peer_map.keys() {
            if !batch_map.contains_key(batch_id.as_str()) {
                return Err(ArbiterError::InvalidTrace(
                    "peer debit references unknown batch_id",
                ));
            }
        }
    }
    let mut by_batch: BTreeMap<&str, Vec<&ArbiterOpportunity>> = BTreeMap::new();
    for op in &trace.opportunities {
        by_batch.entry(op.batch_id.as_str()).or_default().push(op);
    }

    let mut decisions_by_id: BTreeMap<String, OpportunityDecision> = BTreeMap::new();
    let mut total_dry = 0_u128;
    let mut total_contrib = 0_u128;

    for (batch_id, ops) in by_batch {
        let pool = batch_map[batch_id];
        let mut remaining_pool = if let Some(peer_map) = peer_debits_by_batch
            && let Some(debits) = peer_map.get(batch_id)
        {
            pool.residual_after_peer_debits(debits)?
                .ok_or(ArbiterError::InvalidTrace(
                    "peer debits exceed batch pooled_capacity",
                ))?
        } else {
            pool.pooled_capacity
        };
        let mut remaining_desks = pool.disjoint_quotas.clone();

        let mut firm = Vec::new();
        let mut disc = Vec::new();
        for &op in &ops {
            if op.held {
                let dec = make_decision(op, ArbiterDispositionKind::HeldObligation)?;
                decisions_by_id.insert(op.id.clone(), dec);
            } else if op.ineligible_reason.is_some() || op.demand.dry_st.value() == 0 {
                let dec = make_decision(op, ArbiterDispositionKind::DroppedIneligible)?;
                decisions_by_id.insert(op.id.clone(), dec);
            } else {
                match op.priority {
                    PriorityClass::FirmContract => firm.push(op),
                    PriorityClass::Discretionary => disc.push(op),
                }
            }
        }

        firm.sort_by(stable_arrival_cmp);
        match lane {
            AllocationLane::Pooled => disc.sort_by(pooled_discretionary_cmp),
            AllocationLane::Disjoint | AllocationLane::ParentFifo => {
                disc.sort_by(stable_arrival_cmp);
            }
        }

        for op in firm.into_iter().chain(disc) {
            let admitted = match lane {
                AllocationLane::Pooled | AllocationLane::ParentFifo => {
                    if op.demand.fits_within(remaining_pool) {
                        remaining_pool = remaining_pool.checked_sub(op.demand)?;
                        true
                    } else {
                        false
                    }
                }
                AllocationLane::Disjoint => {
                    let desk_rem = remaining_desks
                        .get(&op.desk)
                        .copied()
                        .unwrap_or(ResourceVector::ZERO);
                    if op.demand.fits_within(desk_rem) && op.demand.fits_within(remaining_pool) {
                        let new_desk = desk_rem.checked_sub(op.demand)?;
                        remaining_desks.insert(op.desk.clone(), new_desk);
                        remaining_pool = remaining_pool.checked_sub(op.demand)?;
                        true
                    } else {
                        false
                    }
                }
            };

            let kind = if admitted {
                ArbiterDispositionKind::Committed
            } else {
                ArbiterDispositionKind::RefusedCapacity
            };
            let dec = make_decision(op, kind)?;
            total_dry = total_dry
                .checked_add(dec.fulfilled_dry_st.value())
                .ok_or(ArbiterError::Overflow("total fulfilled_dry_st overflow"))?;
            total_contrib = total_contrib
                .checked_add(dec.contribution_cents.value())
                .ok_or(ArbiterError::Overflow("total contribution_cents overflow"))?;
            decisions_by_id.insert(op.id.clone(), dec);
        }
    }

    Ok(AllocationOutcome {
        trace_id: trace.trace_id.clone(),
        lane,
        decisions: decisions_by_id.into_values().collect(),
        total_fulfilled_dry_st: ExactU128(total_dry),
        total_contribution_cents: ExactU128(total_contrib),
    })
}

/// Independently derived exact feasible oracle (`ADR-VERIFY-04`):
/// Exact branch-and-bound integer solver over each batch's eligible opportunities.
/// Maximizes lexicographically `(firm_dry_st, total_dry_st, total_contribution_cents)`
/// subject to exact 3-axis coupled `pooled_capacity`, with deterministic tie-breaking
/// on canonical opportunity IDs. Completely independent of the greedy pooled allocator.
pub fn solve_exact_feasible_oracle(
    trace: &FrozenTrace,
) -> Result<ExactOracleSolution, ArbiterError> {
    trace.validate()?;
    let batch_map: BTreeMap<&str, &BatchPool> = trace
        .batches
        .iter()
        .map(|b| (b.batch_id.as_str(), b))
        .collect();
    let mut by_batch: BTreeMap<&str, Vec<&ArbiterOpportunity>> = BTreeMap::new();
    for op in &trace.opportunities {
        if op.is_eligible() {
            by_batch.entry(op.batch_id.as_str()).or_default().push(op);
        }
    }

    let mut committed_ids = BTreeSet::new();
    let mut total_dry = 0_u128;
    let mut total_contrib = 0_u128;
    let mut per_stratum_dry: BTreeMap<String, u128> = BTreeMap::new();
    let mut per_stratum_contrib: BTreeMap<String, u128> = BTreeMap::new();

    for (batch_id, mut ops) in by_batch {
        if ops.len() > MAX_EXACT_ORACLE_BATCH_SIZE {
            return Err(ArbiterError::BatchTooLargeForExactOracle {
                batch_id: batch_id.to_owned(),
                count: ops.len(),
            });
        }
        ops.sort_by(|a, b| a.id.cmp(&b.id));
        let cap = batch_map[batch_id].pooled_capacity;
        let contribs: Vec<u128> = ops
            .iter()
            .map(|o| o.total_contribution_cents())
            .collect::<Result<_, _>>()?;

        // Suffix sums for admissible branch-and-bound pruning.
        let n = ops.len();
        let mut suf_firm_dry = vec![0_u128; n + 1];
        let mut suf_dry = vec![0_u128; n + 1];
        let mut suf_contrib = vec![0_u128; n + 1];
        for i in (0..n).rev() {
            let d = ops[i].demand.dry_st.value();
            suf_dry[i] = suf_dry[i + 1]
                .checked_add(d)
                .ok_or(ArbiterError::Overflow("oracle suffix dry overflow"))?;
            suf_firm_dry[i] = suf_firm_dry[i + 1]
                .checked_add(if ops[i].priority == PriorityClass::FirmContract {
                    d
                } else {
                    0
                })
                .ok_or(ArbiterError::Overflow("oracle suffix firm dry overflow"))?;
            suf_contrib[i] = suf_contrib[i + 1]
                .checked_add(contribs[i])
                .ok_or(ArbiterError::Overflow("oracle suffix contrib overflow"))?;
        }

        struct SearchState<'a> {
            ops: &'a [&'a ArbiterOpportunity],
            contribs: &'a [u128],
            suf_firm_dry: &'a [u128],
            suf_dry: &'a [u128],
            suf_contrib: &'a [u128],
            best_score: (u128, u128, u128),
            best_mask: u32,
        }

        fn dfs(
            st: &mut SearchState<'_>,
            idx: usize,
            rem: ResourceVector,
            firm_dry: u128,
            dry: u128,
            contrib: u128,
            mask: u32,
        ) {
            if idx == st.ops.len() {
                let score = (firm_dry, dry, contrib);
                if score > st.best_score {
                    st.best_score = score;
                    st.best_mask = mask;
                }
                return;
            }
            // Admissible upper bound check: even taking every remaining item cannot beat best_score.
            let max_firm = firm_dry + st.suf_firm_dry[idx];
            if max_firm < st.best_score.0 {
                return;
            }
            if max_firm == st.best_score.0 {
                let max_dry = dry + st.suf_dry[idx];
                if max_dry < st.best_score.1 {
                    return;
                }
                if max_dry == st.best_score.1 && contrib + st.suf_contrib[idx] <= st.best_score.2 {
                    return;
                }
            }

            let op = st.ops[idx];
            if op.demand.fits_within(rem) {
                let next_rem = rem.checked_sub(op.demand).expect("fits_within checked");
                let add_dry = op.demand.dry_st.value();
                let add_firm = if op.priority == PriorityClass::FirmContract {
                    add_dry
                } else {
                    0
                };
                dfs(
                    st,
                    idx + 1,
                    next_rem,
                    firm_dry + add_firm,
                    dry + add_dry,
                    contrib + st.contribs[idx],
                    mask | (1_u32 << idx),
                );
            }
            dfs(st, idx + 1, rem, firm_dry, dry, contrib, mask);
        }

        let mut state = SearchState {
            ops: &ops,
            contribs: &contribs,
            suf_firm_dry: &suf_firm_dry,
            suf_dry: &suf_dry,
            suf_contrib: &suf_contrib,
            best_score: (0, 0, 0),
            best_mask: 0,
        };
        dfs(&mut state, 0, cap, 0, 0, 0, 0);

        for (i, op) in ops.iter().enumerate() {
            if (state.best_mask & (1_u32 << i)) != 0 {
                committed_ids.insert(op.id.clone());
                let d = op.demand.dry_st.value();
                let c = contribs[i];
                total_dry = total_dry
                    .checked_add(d)
                    .ok_or(ArbiterError::Overflow("oracle total_dry overflow"))?;
                total_contrib = total_contrib
                    .checked_add(c)
                    .ok_or(ArbiterError::Overflow("oracle total_contrib overflow"))?;
                let sd = per_stratum_dry.entry(op.stratum.clone()).or_insert(0);
                *sd = sd
                    .checked_add(d)
                    .ok_or(ArbiterError::Overflow("stratum oracle dry overflow"))?;
                let sc = per_stratum_contrib.entry(op.stratum.clone()).or_insert(0);
                *sc = sc
                    .checked_add(c)
                    .ok_or(ArbiterError::Overflow("stratum oracle contrib overflow"))?;
            }
        }
    }

    Ok(ExactOracleSolution {
        trace_id: trace.trace_id.clone(),
        committed_ids,
        total_feasible_dry_st: ExactU128(total_dry),
        total_contribution_cents: ExactU128(total_contrib),
        per_stratum_dry_st: per_stratum_dry
            .into_iter()
            .map(|(k, v)| (k, ExactU128(v)))
            .collect(),
        per_stratum_contribution_cents: per_stratum_contrib
            .into_iter()
            .map(|(k, v)| (k, ExactU128(v)))
            .collect(),
    })
}

/// Comparison availability status when exact oracle dry st may be zero (§33.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComparisonStatus {
    Available,
    /// Zero oracle fulfilment marks the comparison unavailable and requires state inspection.
    UnavailableZeroOracleInspectState,
}

/// Per-stratum or per-trace disposition (`PassSelfVerified` is never an independent `Pass`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StratumDisposition {
    PassSelfVerified,
    Fail,
    UnavailableInspectState,
}

/// Exact metrics for one trace overall or one predeclared critical stratum (§33.9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StratumMetrics {
    pub scope: String,
    pub total_count: ExactU128,
    pub eligible_count: ExactU128,
    pub committed_count: ExactU128,
    pub refused_count: ExactU128,
    pub held_count: ExactU128,
    pub dropped_count: ExactU128,
    pub timely_count: ExactU128,
    pub late_count: ExactU128,
    pub fulfilled_dry_st: ExactU128,
    pub oracle_feasible_dry_st: ExactU128,
    pub contribution_cents: ExactU128,
    pub oracle_contribution_cents: ExactU128,
    pub regret_cents: ExactU128,
    pub p95_latency_ns: ExactU128,
    pub p95_minutes: ExactRatio,
    pub comparison_status: ComparisonStatus,
    pub timely_passed: bool,
    pub fulfilment_passed: Option<bool>,
    pub disposition: StratumDisposition,
}

fn compute_p95_ns(latencies: &mut [u128]) -> u128 {
    if latencies.is_empty() {
        return 0;
    }
    latencies.sort_unstable();
    // Nearest-rank 95th percentile: ceil(0.95 * N) - 1, exact in u128 integer math.
    let n = latencies.len();
    let rank = ((n as u128) * 95).div_ceil(100) as usize;
    latencies[rank.saturating_sub(1).min(n - 1)]
}

fn compute_scope_metrics(
    scope: &str,
    decisions: &[&OpportunityDecision],
    oracle_dry: u128,
    oracle_contrib: u128,
) -> Result<StratumMetrics, ArbiterError> {
    let total_count = decisions.len() as u128;
    let mut eligible_count = 0_u128;
    let mut committed_count = 0_u128;
    let mut refused_count = 0_u128;
    let mut held_count = 0_u128;
    let mut dropped_count = 0_u128;
    let mut timely_count = 0_u128;
    let mut late_count = 0_u128;
    let mut fulfilled_dry_st = 0_u128;
    let mut contribution_cents = 0_u128;
    let mut eligible_latencies = Vec::new();

    for d in decisions {
        match d.disposition {
            ArbiterDispositionKind::Committed => {
                eligible_count += 1;
                committed_count += 1;
                eligible_latencies.push(d.latency_ns.value());
                if d.timely {
                    timely_count += 1;
                } else {
                    late_count += 1;
                }
            }
            ArbiterDispositionKind::RefusedCapacity => {
                eligible_count += 1;
                refused_count += 1;
                eligible_latencies.push(d.latency_ns.value());
                if d.timely {
                    timely_count += 1;
                } else {
                    late_count += 1;
                }
            }
            ArbiterDispositionKind::HeldObligation => {
                held_count += 1;
            }
            ArbiterDispositionKind::DroppedIneligible => {
                dropped_count += 1;
            }
        }
        fulfilled_dry_st = fulfilled_dry_st
            .checked_add(d.fulfilled_dry_st.value())
            .ok_or(ArbiterError::Overflow("scope fulfilled_dry_st overflow"))?;
        contribution_cents = contribution_cents
            .checked_add(d.contribution_cents.value())
            .ok_or(ArbiterError::Overflow("scope contribution_cents overflow"))?;
    }

    let p95_ns = compute_p95_ns(&mut eligible_latencies);
    let p95_ns_i128 = i128::try_from(p95_ns)
        .map_err(|_| ArbiterError::Overflow("p95_latency_ns exceeds i128"))?;
    let p95_minutes = ExactRatio::new(p95_ns_i128, NANOS_PER_MINUTE)
        .map_err(|_| ArbiterError::Overflow("p95_minutes exact ratio overflow"))?;

    let timely_lhs = timely_count
        .checked_mul(100)
        .ok_or(ArbiterError::Overflow("timely_count * 100 overflow"))?;
    let timely_rhs = eligible_count
        .checked_mul(95)
        .ok_or(ArbiterError::Overflow("eligible_count * 95 overflow"))?;
    let timely_passed = eligible_count > 0 && timely_lhs >= timely_rhs;
    let (comparison_status, fulfilment_passed, disposition) = if oracle_dry == 0 {
        (
            ComparisonStatus::UnavailableZeroOracleInspectState,
            None,
            StratumDisposition::UnavailableInspectState,
        )
    } else {
        let f_lhs = fulfilled_dry_st
            .checked_mul(100)
            .ok_or(ArbiterError::Overflow("fulfilled_dry_st * 100 overflow"))?;
        let f_rhs = oracle_dry
            .checked_mul(95)
            .ok_or(ArbiterError::Overflow("oracle_dry * 95 overflow"))?;
        let f_ok = f_lhs >= f_rhs;
        let disp = if timely_passed && f_ok {
            StratumDisposition::PassSelfVerified
        } else {
            StratumDisposition::Fail
        };
        (ComparisonStatus::Available, Some(f_ok), disp)
    };

    Ok(StratumMetrics {
        scope: scope.to_owned(),
        total_count: ExactU128(total_count),
        eligible_count: ExactU128(eligible_count),
        committed_count: ExactU128(committed_count),
        refused_count: ExactU128(refused_count),
        held_count: ExactU128(held_count),
        dropped_count: ExactU128(dropped_count),
        timely_count: ExactU128(timely_count),
        late_count: ExactU128(late_count),
        fulfilled_dry_st: ExactU128(fulfilled_dry_st),
        oracle_feasible_dry_st: ExactU128(oracle_dry),
        contribution_cents: ExactU128(contribution_cents),
        oracle_contribution_cents: ExactU128(oracle_contrib),
        regret_cents: ExactU128(oracle_contrib.saturating_sub(contribution_cents)),
        p95_latency_ns: ExactU128(p95_ns),
        p95_minutes,
        comparison_status,
        timely_passed,
        fulfilment_passed,
        disposition,
    })
}

/// Complete trace comparison on the exact same cut across pooled, disjoint, and parent-FIFO.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceEvaluation {
    pub trace_id: String,
    pub trace_digest: WireDigest,
    pub oracle_digest: WireDigest,
    pub pooled_overall: StratumMetrics,
    pub pooled_strata: BTreeMap<String, StratumMetrics>,
    pub disjoint_overall: StratumMetrics,
    pub disjoint_strata: BTreeMap<String, StratumMetrics>,
    pub parent_fifo_overall: StratumMetrics,
    pub parent_fifo_strata: BTreeMap<String, StratumMetrics>,
}

/// Preserved missed-denominator record required by `KILL-AUTH-2` (§33.9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissedDenominator {
    pub trace_id: String,
    pub scope: String,
    pub timely_count: ExactU128,
    pub eligible_count: ExactU128,
    pub fulfilled_dry_st: ExactU128,
    pub oracle_feasible_dry_st: ExactU128,
    pub disposition: StratumDisposition,
}

/// Capability disposition for `GATE-AUTH-02` (`KILL-AUTH-2` on any failure).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArbiterCapabilityDisposition {
    /// Producer self-verification only; formal admission needs independent `fquarry-verify` `Pass`.
    PassSelfVerifiedPooledCandidate,
    /// Pooled arbitration withheld under `KILL-AUTH-2`; milestone may proceed on the named fallback.
    WithheldKillAuth2 {
        repair_cycles_attempted: u8,
        authorized_fallback: FallbackLane,
    },
}

/// Full `GATE-AUTH-02` report preserving all trace comparisons, strata, and missed denominators.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateAuth02Report {
    pub synthetic: bool,
    pub no_claim_flags: NoClaimFlags,
    pub traces: Vec<TraceEvaluation>,
    pub missed_denominators: Vec<MissedDenominator>,
    pub authorized_fallback: FallbackLane,
    pub capability_disposition: ArbiterCapabilityDisposition,
}

fn verify_oracle_against_trace(
    trace: &FrozenTrace,
    oracle: &ExactOracleSolution,
) -> Result<(), ArbiterError> {
    if oracle.trace_id != trace.trace_id {
        return Err(ArbiterError::InvalidTrace(
            "oracle trace_id does not match frozen trace",
        ));
    }
    let batch_map: BTreeMap<&str, &BatchPool> = trace
        .batches
        .iter()
        .map(|b| (b.batch_id.as_str(), b))
        .collect();
    let op_map: BTreeMap<&str, &ArbiterOpportunity> = trace
        .opportunities
        .iter()
        .map(|o| (o.id.as_str(), o))
        .collect();

    let mut used_by_batch: BTreeMap<&str, ResourceVector> = BTreeMap::new();
    let mut recomputed_dry = 0_u128;
    let mut recomputed_contrib = 0_u128;
    let mut recomputed_stratum_dry: BTreeMap<String, ExactU128> = BTreeMap::new();
    let mut recomputed_stratum_contrib: BTreeMap<String, ExactU128> = BTreeMap::new();

    for id in &oracle.committed_ids {
        let Some(&op) = op_map.get(id.as_str()) else {
            return Err(ArbiterError::InvalidTrace(
                "oracle committed_ids contains unknown opportunity id",
            ));
        };
        if !op.is_eligible() {
            return Err(ArbiterError::InvalidTrace(
                "oracle committed_ids contains held or ineligible opportunity",
            ));
        }
        let used = used_by_batch
            .entry(op.batch_id.as_str())
            .or_insert(ResourceVector::ZERO);
        *used = used.checked_add(op.demand)?;
        let cap = batch_map[op.batch_id.as_str()].pooled_capacity;
        if !used.fits_within(cap) {
            return Err(ArbiterError::InvalidTrace(
                "oracle committed_ids exceeds batch pooled_capacity",
            ));
        }
        let d = op.demand.dry_st.value();
        let c = op.total_contribution_cents()?;
        recomputed_dry = recomputed_dry
            .checked_add(d)
            .ok_or(ArbiterError::Overflow("oracle verify total_dry overflow"))?;
        recomputed_contrib = recomputed_contrib
            .checked_add(c)
            .ok_or(ArbiterError::Overflow(
                "oracle verify total_contrib overflow",
            ))?;
        let sd = recomputed_stratum_dry
            .entry(op.stratum.clone())
            .or_insert(ExactU128(0));
        sd.0 =
            sd.0.checked_add(d)
                .ok_or(ArbiterError::Overflow("oracle verify stratum dry overflow"))?;
        let sc = recomputed_stratum_contrib
            .entry(op.stratum.clone())
            .or_insert(ExactU128(0));
        sc.0 = sc.0.checked_add(c).ok_or(ArbiterError::Overflow(
            "oracle verify stratum contrib overflow",
        ))?;
    }

    if oracle.total_feasible_dry_st.value() != recomputed_dry
        || oracle.total_contribution_cents.value() != recomputed_contrib
        || oracle.per_stratum_dry_st != recomputed_stratum_dry
        || oracle.per_stratum_contribution_cents != recomputed_stratum_contrib
    {
        return Err(ArbiterError::InvalidTrace(
            "oracle summary totals do not match committed_ids",
        ));
    }
    Ok(())
}

/// Evaluate one trace across pooled, disjoint, and parent-FIFO lanes against the exact oracle.
pub fn evaluate_trace(
    trace: &FrozenTrace,
    oracle: &ExactOracleSolution,
) -> Result<TraceEvaluation, ArbiterError> {
    let trace_digest = trace.digest()?;
    let oracle_digest = oracle.digest()?;
    verify_oracle_against_trace(trace, oracle)?;

    let pooled = allocate_pooled(trace)?;
    let disjoint = allocate_disjoint(trace)?;
    let parent_fifo = allocate_parent_fifo(trace)?;

    let pooled_refs: Vec<&OpportunityDecision> = pooled.decisions.iter().collect();
    let disjoint_refs: Vec<&OpportunityDecision> = disjoint.decisions.iter().collect();
    let parent_refs: Vec<&OpportunityDecision> = parent_fifo.decisions.iter().collect();

    let pooled_overall = compute_scope_metrics(
        "overall",
        &pooled_refs,
        oracle.total_feasible_dry_st.value(),
        oracle.total_contribution_cents.value(),
    )?;
    let disjoint_overall = compute_scope_metrics(
        "overall",
        &disjoint_refs,
        oracle.total_feasible_dry_st.value(),
        oracle.total_contribution_cents.value(),
    )?;
    let parent_fifo_overall = compute_scope_metrics(
        "overall",
        &parent_refs,
        oracle.total_feasible_dry_st.value(),
        oracle.total_contribution_cents.value(),
    )?;

    let mut strata_names: BTreeSet<&str> =
        trace.required_strata.iter().map(String::as_str).collect();
    for op in &trace.opportunities {
        strata_names.insert(op.stratum.as_str());
    }

    let mut pooled_strata = BTreeMap::new();
    let mut disjoint_strata = BTreeMap::new();
    let mut parent_fifo_strata = BTreeMap::new();
    for s in strata_names {
        let s_oracle_dry = oracle
            .per_stratum_dry_st
            .get(s)
            .copied()
            .map_or(0, ExactU128::value);
        let s_oracle_contrib = oracle
            .per_stratum_contribution_cents
            .get(s)
            .copied()
            .map_or(0, ExactU128::value);

        let p_dec: Vec<&OpportunityDecision> =
            pooled.decisions.iter().filter(|d| d.stratum == s).collect();
        let d_dec: Vec<&OpportunityDecision> = disjoint
            .decisions
            .iter()
            .filter(|d| d.stratum == s)
            .collect();
        let f_dec: Vec<&OpportunityDecision> = parent_fifo
            .decisions
            .iter()
            .filter(|d| d.stratum == s)
            .collect();

        pooled_strata.insert(
            s.to_owned(),
            compute_scope_metrics(s, &p_dec, s_oracle_dry, s_oracle_contrib)?,
        );
        disjoint_strata.insert(
            s.to_owned(),
            compute_scope_metrics(s, &d_dec, s_oracle_dry, s_oracle_contrib)?,
        );
        parent_fifo_strata.insert(
            s.to_owned(),
            compute_scope_metrics(s, &f_dec, s_oracle_dry, s_oracle_contrib)?,
        );
    }

    Ok(TraceEvaluation {
        trace_id: trace.trace_id.clone(),
        trace_digest,
        oracle_digest,
        pooled_overall,
        pooled_strata,
        disjoint_overall,
        disjoint_strata,
        parent_fifo_overall,
        parent_fifo_strata,
    })
}

/// Evaluate `GATE-AUTH-02` across all registered traces and strata, recording `KILL-AUTH-2`
/// and preserving every missed denominator whenever any trace or required stratum fails.
pub fn evaluate_gate_auth_02(
    traces: &[FrozenTrace],
    disjoint_fallback_verified: bool,
    repair_cycles_attempted: u8,
) -> Result<GateAuth02Report, ArbiterError> {
    if traces.is_empty() {
        return Err(ArbiterError::InvalidTrace(
            "GATE-AUTH-02 requires at least one frozen trace",
        ));
    }
    let mut evaluations = Vec::with_capacity(traces.len());
    let mut missed = Vec::new();

    for trace in traces {
        let oracle = solve_exact_feasible_oracle(trace)?;
        let eval = evaluate_trace(trace, &oracle)?;

        if eval.pooled_overall.disposition != StratumDisposition::PassSelfVerified {
            missed.push(MissedDenominator {
                trace_id: eval.trace_id.clone(),
                scope: "overall".into(),
                timely_count: eval.pooled_overall.timely_count,
                eligible_count: eval.pooled_overall.eligible_count,
                fulfilled_dry_st: eval.pooled_overall.fulfilled_dry_st,
                oracle_feasible_dry_st: eval.pooled_overall.oracle_feasible_dry_st,
                disposition: eval.pooled_overall.disposition,
            });
        }
        for (stratum, metrics) in &eval.pooled_strata {
            if metrics.disposition != StratumDisposition::PassSelfVerified {
                missed.push(MissedDenominator {
                    trace_id: eval.trace_id.clone(),
                    scope: stratum.clone(),
                    timely_count: metrics.timely_count,
                    eligible_count: metrics.eligible_count,
                    fulfilled_dry_st: metrics.fulfilled_dry_st,
                    oracle_feasible_dry_st: metrics.oracle_feasible_dry_st,
                    disposition: metrics.disposition,
                });
            }
        }
        evaluations.push(eval);
    }

    let authorized_fallback = if disjoint_fallback_verified {
        FallbackLane::DisjointPreallocation
    } else {
        FallbackLane::ParentOperatedBaseline
    };
    let capability_disposition = if missed.is_empty() {
        ArbiterCapabilityDisposition::PassSelfVerifiedPooledCandidate
    } else {
        ArbiterCapabilityDisposition::WithheldKillAuth2 {
            repair_cycles_attempted,
            authorized_fallback,
        }
    };

    Ok(GateAuth02Report {
        synthetic: true,
        no_claim_flags: NoClaimFlags::FALSE,
        traces: evaluations,
        missed_denominators: missed,
        authorized_fallback,
        capability_disposition,
    })
}

/// Known-answer scenario from `b7_agency_refuters.py` (`refute_fixed_partition`, §33.1 FACT):
/// Four demand scenarios `((80, 20), (20, 80), (60, 40), (40, 60))` st against 100-st pool
/// vs 50/50 disjoint quotas -> disjoint fulfils 320/400 st, pooled fulfils 400/400 st.
/// Uses 10-st divisible lots per desk demand so discrete all-or-nothing allocation matches
/// the exact 320 vs 400 st partition bound.
pub fn b7_fixed_vs_pooled_known_answer_trace() -> FrozenTrace {
    let scenarios = [
        ("s1", 80_u128, 20_u128),
        ("s2", 20, 80),
        ("s3", 60, 40),
        ("s4", 40, 60),
    ];
    let mut batches = Vec::new();
    let mut opportunities = Vec::new();
    let mut seq = 0_u64;

    for (sid, a_st, b_st) in scenarios {
        batches.push(BatchPool {
            batch_id: sid.into(),
            pooled_capacity: ResourceVector::new(100, 100, 100),
            disjoint_quotas: BTreeMap::from([
                ("desk-a".into(), ResourceVector::new(50, 50, 50)),
                ("desk-b".into(), ResourceVector::new(50, 50, 50)),
            ]),
        });
        for (desk, tons) in [("desk-a", a_st), ("desk-b", b_st)] {
            let chunks = tons / 10;
            for c in 0..chunks {
                seq += 1;
                let arr = (seq as i128) * 1_000_000_000;
                opportunities.push(ArbiterOpportunity {
                    id: format!("{sid}-{desk}-{c:02}"),
                    batch_id: sid.into(),
                    desk: desk.into(),
                    stratum: desk.into(),
                    priority: PriorityClass::Discretionary,
                    demand: ResourceVector::new(10, 10, 10),
                    unit_contribution_cents: ExactU128(500),
                    arrival_ns: PosixNanos(arr),
                    deadline_ns: PosixNanos(arr + 5 * NANOS_PER_MINUTE as i128),
                    disposition_ns: PosixNanos(arr + NANOS_PER_MINUTE as i128),
                    held: false,
                    ineligible_reason: None,
                });
            }
        }
    }

    FrozenTrace {
        trace_id: "ka-b7-fixed-vs-pooled-320-vs-400-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m dispatch decision clock".into(),
        tie_order_rule: "unit_contribution_cents desc, arrival_ns asc, OpportunityId asc".into(),
        required_strata: vec!["desk-a".into(), "desk-b".into()],
        batches,
        opportunities,
    }
}

/// Frozen 100-opportunity Trace 1 (balanced load with firm contracts, routine desks,
/// and rare specialty stratum across 10 shift batches of 10 opportunities each).
pub fn frozen_trace_1_balanced() -> FrozenTrace {
    let mut batches = Vec::new();
    let mut opportunities = Vec::new();

    for b in 0..10_u64 {
        let batch_id = format!("t1-shift-{b:02}");
        batches.push(BatchPool {
            batch_id: batch_id.clone(),
            pooled_capacity: ResourceVector::new(200, 160, 24),
            disjoint_quotas: BTreeMap::from([
                ("desk-a".into(), ResourceVector::new(100, 80, 12)),
                ("desk-b".into(), ResourceVector::new(100, 80, 12)),
            ]),
        });
        let base_t = (b as i128) * 3_600_000_000_000;
        let surge_a = b % 2 == 0;

        // 2 FirmContract opportunities (25 st each = 50 st total per shift)
        for f in 0..2_u64 {
            let desk = if f == 0 { "desk-a" } else { "desk-b" };
            let arr = base_t + (f as i128) * 10_000_000_000;
            opportunities.push(ArbiterOpportunity {
                id: format!("t1-b{b:02}-firm-{f}"),
                batch_id: batch_id.clone(),
                desk: desk.into(),
                stratum: "firm-contract".into(),
                priority: PriorityClass::FirmContract,
                demand: ResourceVector::new(25, 18, 3),
                unit_contribution_cents: ExactU128(600),
                arrival_ns: PosixNanos(arr),
                deadline_ns: PosixNanos(arr + 5 * NANOS_PER_MINUTE as i128),
                disposition_ns: PosixNanos(arr + 60_000_000_000),
                held: false,
                ineligible_reason: None,
            });
        }

        // 1 rare-specialty high-value opportunity (20 st, $12/st)
        let rare_desk = if surge_a { "desk-a" } else { "desk-b" };
        let rare_arr = base_t + 30_000_000_000;
        opportunities.push(ArbiterOpportunity {
            id: format!("t1-b{b:02}-rare-0"),
            batch_id: batch_id.clone(),
            desk: rare_desk.into(),
            stratum: "rare-specialty".into(),
            priority: PriorityClass::Discretionary,
            demand: ResourceVector::new(20, 14, 2),
            unit_contribution_cents: ExactU128(1_200),
            arrival_ns: PosixNanos(rare_arr),
            deadline_ns: PosixNanos(rare_arr + 5 * NANOS_PER_MINUTE as i128),
            disposition_ns: PosixNanos(rare_arr + 90_000_000_000),
            held: false,
            ineligible_reason: None,
        });

        // 7 routine opportunities split asymmetrically (5 on surging desk, 2 on quiet desk):
        // 5 * 20 = 100 st + 2 * 15 = 30 st => 130 st discretionary + 70 st firm/rare = 200 st exact fit!
        // Under disjoint 50/50 (100 st/desk), the surging desk wants 25+20+100=145 st > 100 st!
        for r in 0..7_u64 {
            let on_surge = r < 5;
            let desk = if on_surge == surge_a {
                "desk-a"
            } else {
                "desk-b"
            };
            let stratum = if desk == "desk-a" {
                "desk-a-routine"
            } else {
                "desk-b-routine"
            };
            let tons = if on_surge { 20 } else { 15 };
            let slots = if on_surge { 16 } else { 12 };
            let head = 2;
            let arr = base_t + ((r + 4) as i128) * 10_000_000_000;
            // Plant 1 realistic late-tail observation out of 100 (99% timely >= 95%).
            let late = b == 9 && r == 6;
            let disp = if late {
                arr + 6 * NANOS_PER_MINUTE as i128
            } else {
                arr + 120_000_000_000
            };
            opportunities.push(ArbiterOpportunity {
                id: format!("t1-b{b:02}-rout-{r}"),
                batch_id: batch_id.clone(),
                desk: desk.into(),
                stratum: stratum.into(),
                priority: PriorityClass::Discretionary,
                demand: ResourceVector::new(tons, slots, head),
                unit_contribution_cents: ExactU128(if on_surge { 800 } else { 700 }),
                arrival_ns: PosixNanos(arr),
                deadline_ns: PosixNanos(arr + 5 * NANOS_PER_MINUTE as i128),
                disposition_ns: PosixNanos(disp),
                held: false,
                ineligible_reason: None,
            });
        }
    }

    FrozenTrace {
        trace_id: "trace-auth02-01-balanced-100-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m §33.4 dispatch slot boundary".into(),
        tie_order_rule: "FirmContract first (arrival_ns, id); Discretionary (unit_contribution_cents desc, arrival_ns asc, id asc)".into(),
        required_strata: vec![
            "firm-contract".into(),
            "desk-a-routine".into(),
            "desk-b-routine".into(),
            "rare-specialty".into(),
        ],
        batches,
        opportunities,
    }
}

/// Frozen 100-opportunity Trace 2 (peak stress with scarce pooled capacity, asymmetric desk
/// surges, held obligations, low-margin crowding requests that FIFO admits wrongly, and
/// protected rare-specialty + firm-contract strata across 10 shift batches).
pub fn frozen_trace_2_peak_stress() -> FrozenTrace {
    let mut batches = Vec::new();
    let mut opportunities = Vec::new();

    for b in 0..10_u64 {
        let batch_id = format!("t2-peak-{b:02}");
        // Tight pool: 180 st, 150 slot-min, 22 m^3; total eligible demand per batch = 210 st.
        // Pooled arbiter serves firm (40 st) + rare (20 st) + high-margin routine (120 st) = 180 st (100% of oracle!)
        // while refusing 30 st low-margin crowding demand (`FQUARRY-REF-304`).
        batches.push(BatchPool {
            batch_id: batch_id.clone(),
            pooled_capacity: ResourceVector::new(180, 150, 22),
            disjoint_quotas: BTreeMap::from([
                ("desk-a".into(), ResourceVector::new(90, 75, 11)),
                ("desk-b".into(), ResourceVector::new(90, 75, 11)),
            ]),
        });
        let base_t = (b as i128) * 3_600_000_000_000;
        let surge_a = b % 2 == 0;

        // 1 early low-margin crowding request (30 st @ $2/st) that arrives FIRST —
        // Parent FIFO admits it and starves higher-value demand, whereas pooled rank-aware refuses it!
        let crowd_desk = if surge_a { "desk-b" } else { "desk-a" };
        let crowd_stratum = if crowd_desk == "desk-a" {
            "desk-a-routine"
        } else {
            "desk-b-routine"
        };
        opportunities.push(ArbiterOpportunity {
            id: format!("t2-b{b:02}-crowd-0"),
            batch_id: batch_id.clone(),
            desk: crowd_desk.into(),
            stratum: crowd_stratum.into(),
            priority: PriorityClass::Discretionary,
            demand: ResourceVector::new(30, 25, 4),
            unit_contribution_cents: ExactU128(200),
            arrival_ns: PosixNanos(base_t + 5_000_000_000),
            deadline_ns: PosixNanos(base_t + 5_000_000_000 + 5 * NANOS_PER_MINUTE as i128),
            disposition_ns: PosixNanos(base_t + 5_000_000_000 + 90_000_000_000),
            held: false,
            ineligible_reason: None,
        });

        // 2 FirmContract opportunities (20 st each = 40 st total)
        for f in 0..2_u64 {
            let desk = if f == 0 { "desk-a" } else { "desk-b" };
            let arr = base_t + ((f + 2) as i128) * 10_000_000_000;
            opportunities.push(ArbiterOpportunity {
                id: format!("t2-b{b:02}-firm-{f}"),
                batch_id: batch_id.clone(),
                desk: desk.into(),
                stratum: "firm-contract".into(),
                priority: PriorityClass::FirmContract,
                demand: ResourceVector::new(20, 15, 2),
                unit_contribution_cents: ExactU128(650),
                arrival_ns: PosixNanos(arr),
                deadline_ns: PosixNanos(arr + 5 * NANOS_PER_MINUTE as i128),
                disposition_ns: PosixNanos(arr + 60_000_000_000),
                held: false,
                ineligible_reason: None,
            });
        }

        // 1 rare-specialty opportunity (20 st @ $14/st)
        let rare_desk = if surge_a { "desk-a" } else { "desk-b" };
        let rare_arr = base_t + 40_000_000_000;
        opportunities.push(ArbiterOpportunity {
            id: format!("t2-b{b:02}-rare-0"),
            batch_id: batch_id.clone(),
            desk: rare_desk.into(),
            stratum: "rare-specialty".into(),
            priority: PriorityClass::Discretionary,
            demand: ResourceVector::new(20, 15, 2),
            unit_contribution_cents: ExactU128(1_400),
            arrival_ns: PosixNanos(rare_arr),
            deadline_ns: PosixNanos(rare_arr + 5 * NANOS_PER_MINUTE as i128),
            disposition_ns: PosixNanos(rare_arr + 90_000_000_000),
            held: false,
            ineligible_reason: None,
        });

        // 6 high-margin routine opportunities (20 st each = 120 st total; 4 on surge desk, 2 on quiet desk;
        // 2 held obligation cases planted on quiet-desk slots in batches 8 and 9 to verify held accounting).
        for r in 0..6_u64 {
            let on_surge = r < 4;
            let desk = if on_surge == surge_a {
                "desk-a"
            } else {
                "desk-b"
            };
            let stratum = if desk == "desk-a" {
                "desk-a-routine"
            } else {
                "desk-b-routine"
            };
            let arr = base_t + ((r + 5) as i128) * 10_000_000_000;
            let held = b >= 8 && r == 5;
            let late = b == 0 && r == 4;
            let disp = if late {
                arr + 6 * NANOS_PER_MINUTE as i128
            } else {
                arr + 150_000_000_000
            };
            opportunities.push(ArbiterOpportunity {
                id: format!("t2-b{b:02}-rout-{r}"),
                batch_id: batch_id.clone(),
                desk: desk.into(),
                stratum: stratum.into(),
                priority: PriorityClass::Discretionary,
                demand: ResourceVector::new(20, 16, 2),
                unit_contribution_cents: ExactU128(900),
                arrival_ns: PosixNanos(arr),
                deadline_ns: PosixNanos(arr + 5 * NANOS_PER_MINUTE as i128),
                disposition_ns: PosixNanos(disp),
                held,
                ineligible_reason: None,
            });
        }
    }

    FrozenTrace {
        trace_id: "trace-auth02-02-peak-stress-100-v1".into(),
        synthetic: true,
        deadline_rule: "arrival + 5m §33.4 dispatch slot boundary".into(),
        tie_order_rule: "FirmContract first (arrival_ns, id); Discretionary (unit_contribution_cents desc, arrival_ns asc, id asc)".into(),
        required_strata: vec![
            "firm-contract".into(),
            "desk-a-routine".into(),
            "desk-b-routine".into(),
            "rare-specialty".into(),
        ],
        batches,
        opportunities,
    }
}
