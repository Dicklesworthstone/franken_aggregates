//! Bounded replay budgets, streaming decode guard, active-path cycle detection,
//! checked-arithmetic vs overflow separation, pivot budget, and same-timestamp cascade
//! guard (`INV-LEDGER-6`, `G-REPLAY-BUDGET-1`, Controls B1–B4 & P1–P2, BD-058).
//!
//! Owns the canonical §13.4 `ReplayBudget` and `ReplayFault` types (single workspace owner).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::{Deserialize, Serialize};

pub const FQUARRY_REF_104: &str = "FQUARRY-REF-104";
pub const FQUARRY_REF_236: &str = "FQUARRY-REF-236";
pub const FQUARRY_REF_237: &str = "FQUARRY-REF-237";

/// Verbatim §13.4 `ReplayBudget` (8 positive ceilings; single workspace owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayBudget {
    pub encoded_bytes: u64,
    pub decoded_bytes: u64,
    pub nesting: u32,
    pub references_per_node: u32,
    pub total_references: u64,
    pub checked_arithmetic_steps: u64,
    pub pivots_or_iterations: u64,
    pub same_timestamp_transitions: u64,
}

impl ReplayBudget {
    pub fn validate(&self) -> Result<(), ReplayBudgetError> {
        if self.encoded_bytes == 0
            || self.decoded_bytes == 0
            || self.nesting == 0
            || self.references_per_node == 0
            || self.total_references == 0
            || self.checked_arithmetic_steps == 0
            || self.pivots_or_iterations == 0
            || self.same_timestamp_transitions == 0
        {
            return Err(ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                "every ReplayBudget limit must be strictly positive",
            ));
        }
        Ok(())
    }

    pub fn canonical_jcs_bytes(&self) -> Result<Vec<u8>, fquarry_wire::WireError> {
        to_jcs_bytes(self, DecodeBudget::new(65536, 65536, 16, 1024))
    }
}

/// Verbatim §13.4 `ReplayFault` (5 variants; single workspace owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplayFault {
    DecodeBudget,
    ReferenceCycle,
    ArithmeticBudget,
    IterationBudget,
    SameTimestampProgress,
}

impl ReplayFault {
    pub const fn refusal_code(self) -> &'static str {
        match self {
            Self::DecodeBudget | Self::ReferenceCycle => FQUARRY_REF_236,
            Self::ArithmeticBudget | Self::IterationBudget | Self::SameTimestampProgress => {
                FQUARRY_REF_237
            }
        }
    }

    pub const fn exit_code(self) -> u8 {
        match self {
            Self::DecodeBudget | Self::ReferenceCycle => 8,
            Self::ArithmeticBudget | Self::IterationBudget | Self::SameTimestampProgress => 3,
        }
    }
}

/// Typed error distinguishing `G-REPLAY-BUDGET-1` faults (`236`/8, `237`/3) from
/// checked arithmetic overflow (`FQUARRY-REF-104`/3, Control B4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayBudgetError {
    pub fault: Option<ReplayFault>,
    pub code: &'static str,
    pub exit_code: u8,
    pub message: String,
}

impl ReplayBudgetError {
    pub fn from_fault(fault: ReplayFault, msg: impl Into<String>) -> Self {
        Self {
            fault: Some(fault),
            code: fault.refusal_code(),
            exit_code: fault.exit_code(),
            message: msg.into(),
        }
    }

    /// Separate checked arithmetic overflow refusal (`FQUARRY-REF-104`, exit 3; NEVER `237`!).
    pub fn arithmetic_overflow(msg: impl Into<String>) -> Self {
        Self {
            fault: None,
            code: FQUARRY_REF_104,
            exit_code: 3,
            message: msg.into(),
        }
    }
}

impl fmt::Display for ReplayBudgetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): {}", self.code, self.exit_code, self.message)
    }
}

impl std::error::Error for ReplayBudgetError {}

/// Live `G-REPLAY-BUDGET-1` meter charging work BEFORE allocation or execution.
#[derive(Clone, Debug)]
pub struct ReplayBudgetMeter {
    budget: ReplayBudget,
    arith_used: u64,
    pivots_used: u64,
    last_timestamp: Option<i128>,
    same_ts_used: u64,
}

impl ReplayBudgetMeter {
    pub fn new(budget: ReplayBudget) -> Result<Self, ReplayBudgetError> {
        budget.validate()?;
        Ok(Self {
            budget,
            arith_used: 0,
            pivots_used: 0,
            last_timestamp: None,
            same_ts_used: 0,
        })
    }

    pub const fn budget(&self) -> ReplayBudget {
        self.budget
    }

    /// Control B1: streaming bounded decode of a run-length compressed byte stream
    /// (`[count: u8, byte: u8]*`), checking encoded length BEFORE allocation and decoded
    /// size WHILE streaming so allocation NEVER exceeds `budget.decoded_bytes`!
    pub fn decode_rle_bounded(&self, encoded: &[u8]) -> Result<Vec<u8>, ReplayBudgetError> {
        if encoded.len() as u64 > self.budget.encoded_bytes {
            return Err(ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                format!(
                    "encoded length {} exceeds budget {}",
                    encoded.len(),
                    self.budget.encoded_bytes
                ),
            ));
        }
        if !encoded.len().is_multiple_of(2) {
            return Err(ReplayBudgetError::from_fault(
                ReplayFault::DecodeBudget,
                "malformed odd-length RLE stream",
            ));
        }
        let max_dec = usize::try_from(self.budget.decoded_bytes).unwrap_or(usize::MAX);
        let mut out = Vec::with_capacity(max_dec.min(4096));
        for &[count_u8, byte] in encoded.as_chunks::<2>().0 {
            let count = usize::from(count_u8);
            let next_len = out
                .len()
                .checked_add(count)
                .ok_or_else(|| {
                    ReplayBudgetError::from_fault(
                        ReplayFault::DecodeBudget,
                        "decoded byte count overflow",
                    )
                })?;
            if next_len > max_dec {
                return Err(ReplayBudgetError::from_fault(
                    ReplayFault::DecodeBudget,
                    format!(
                        "streaming decoded byte {} exceeds decoded_bytes limit {}",
                        next_len, self.budget.decoded_bytes
                    ),
                ));
            }
            for _ in 0..count {
                out.push(byte);
            }
        }
        Ok(out)
    }

    /// Control B2: active-path cycle detection + traversal budget check (`nesting`,
    /// `references_per_node`, `total_references`) on an arbitrary reference graph.
    pub fn check_reference_graph(
        &self,
        graph: &BTreeMap<String, Vec<String>>,
    ) -> Result<u64, ReplayBudgetError> {
        let mut total_edges = 0u64;
        for (node, refs) in graph {
            if refs.len() as u32 > self.budget.references_per_node {
                return Err(ReplayBudgetError::from_fault(
                    ReplayFault::DecodeBudget,
                    format!(
                        "node `{node}` has {} references > references_per_node {}",
                        refs.len(),
                        self.budget.references_per_node
                    ),
                ));
            }
        }
        let mut visited = BTreeSet::new();
        let mut active = BTreeSet::new();

        fn dfs<'a>(
            node: &'a str,
            depth: u32,
            graph: &'a BTreeMap<String, Vec<String>>,
            budget: &ReplayBudget,
            visited: &mut BTreeSet<&'a str>,
            active: &mut BTreeSet<&'a str>,
            total_edges: &mut u64,
        ) -> Result<(), ReplayBudgetError> {
            if active.contains(node) {
                return Err(ReplayBudgetError::from_fault(
                    ReplayFault::ReferenceCycle,
                    format!("reference cycle detected at node `{node}`"),
                ));
            }
            if depth > budget.nesting {
                return Err(ReplayBudgetError::from_fault(
                    ReplayFault::DecodeBudget,
                    format!("reference nesting depth {depth} exceeds limit {}", budget.nesting),
                ));
            }
            if visited.contains(node) {
                return Ok(());
            }
            active.insert(node);
            if let Some(children) = graph.get(node) {
                for child in children {
                    *total_edges = total_edges.saturating_add(1);
                    if *total_edges > budget.total_references {
                        return Err(ReplayBudgetError::from_fault(
                            ReplayFault::DecodeBudget,
                            format!(
                                "total traversed references {} exceeds budget {}",
                                *total_edges, budget.total_references
                            ),
                        ));
                    }
                    dfs(
                        child.as_str(),
                        depth + 1,
                        graph,
                        budget,
                        visited,
                        active,
                        total_edges,
                    )?;
                }
            }
            active.remove(node);
            visited.insert(node);
            Ok(())
        }

        for node in graph.keys() {
            dfs(
                node.as_str(),
                0,
                graph,
                &self.budget,
                &mut visited,
                &mut active,
                &mut total_edges,
            )?;
        }
        Ok(total_edges)
    }

    /// Controls B3 & B4: charge 1 checked-arithmetic step BEFORE execution, then execute
    /// checked `i128` addition!
    /// - Exceeding `checked_arithmetic_steps` -> `ReplayFault::ArithmeticBudget` (`FQUARRY-REF-237`, exit 3).
    /// - `i128` overflow (`i128::MAX + 1`) -> **`FQUARRY-REF-104` (exit 3)**, NEVER `237`!
    pub fn checked_add_i128(&mut self, a: i128, b: i128) -> Result<i128, ReplayBudgetError> {
        if self.arith_used >= self.budget.checked_arithmetic_steps {
            return Err(ReplayBudgetError::from_fault(
                ReplayFault::ArithmeticBudget,
                format!(
                    "checked-arithmetic step {} exceeds quota {}",
                    self.arith_used + 1,
                    self.budget.checked_arithmetic_steps
                ),
            ));
        }
        self.arith_used += 1;
        a.checked_add(b).ok_or_else(|| {
            ReplayBudgetError::arithmetic_overflow(format!(
                "checked i128 overflow: {a} + {b} exceeds i128 bounds"
            ))
        })
    }

    /// Control P2: charge 1 pivot/iteration BEFORE running it (`FQUARRY-REF-237`, exit 3 at limit+1).
    pub fn charge_pivot(&mut self) -> Result<u64, ReplayBudgetError> {
        if self.pivots_used >= self.budget.pivots_or_iterations {
            return Err(ReplayBudgetError::from_fault(
                ReplayFault::IterationBudget,
                format!(
                    "pivot/iteration {} exceeds budget {}",
                    self.pivots_used + 1,
                    self.budget.pivots_or_iterations
                ),
            ));
        }
        self.pivots_used += 1;
        Ok(self.pivots_used)
    }

    /// Control P1: charge 1 transition at logical timestamp `ts` (`FQUARRY-REF-237`, exit 3 at
    /// `same_timestamp_transitions + 1`).
    pub fn charge_transition_at(&mut self, ts: i128) -> Result<u64, ReplayBudgetError> {
        if self.last_timestamp == Some(ts) {
            if self.same_ts_used >= self.budget.same_timestamp_transitions {
                return Err(ReplayBudgetError::from_fault(
                    ReplayFault::SameTimestampProgress,
                    format!(
                        "same-timestamp cascade at ts={ts}: transition {} exceeds limit {}",
                        self.same_ts_used + 1,
                        self.budget.same_timestamp_transitions
                    ),
                ));
            }
            self.same_ts_used += 1;
        } else {
            self.last_timestamp = Some(ts);
            self.same_ts_used = 1;
        }
        Ok(self.same_ts_used)
    }
}

/// Atomic same-timestamp transition-group runner (Control P1): commits the entire group ONLY
/// if every transition stays within `same_timestamp_transitions`; on failure leaves the
/// committed head digest and logical clock strictly unchanged and returns the fault separately!
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommittedLogicalState {
    pub head_digest: WireDigest,
    pub logical_time_ns: i128,
    pub applied_transitions: u64,
}

pub fn apply_transition_group_atomic(
    state: &mut CommittedLogicalState,
    budget: ReplayBudget,
    timestamps: &[i128],
) -> Result<(), ReplayBudgetError> {
    if timestamps.is_empty() {
        budget.validate()?;
        return Ok(());
    }
    let mut meter = ReplayBudgetMeter::new(budget)?;
    let mut next_ts = state.logical_time_ns;
    let mut hasher = blake3::Hasher::new();
    hasher.update(state.head_digest.as_str().as_bytes());
    for &ts in timestamps {
        if ts < next_ts {
            return Err(ReplayBudgetError::from_fault(
                ReplayFault::SameTimestampProgress,
                format!(
                    "non-monotonic logical timestamp {ts} < prior {next_ts} in transition group"
                ),
            ));
        }
        meter.charge_transition_at(ts)?;
        next_ts = ts;
        hasher.update(&ts.to_le_bytes());
    }
    // Commit ONLY after every transition in the group succeeds!
    state.head_digest = WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .expect("BLAKE3 emits canonical digest");
    state.logical_time_ns = next_ts;
    state.applied_transitions += timestamps.len() as u64;
    Ok(())
}
