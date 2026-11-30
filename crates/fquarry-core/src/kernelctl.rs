//! Pure-kernel control and deterministic identity contracts (BD-004, §13.4).
//!
//! These types contain domain time and logical budgets, never host clocks, I/O
//! handles or `Cx`. They describe prospective draws, not an RNG implementation.
//! A referenced parallel profile still needs independent runtime admission.

use std::fmt;
use std::num::NonZeroU16;

use fquarry_wire::exact::ExactU128;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::ids::{
    AccumulatorProofRef, DeterministicParallelProfileRef, EntityId, ExogenousProcessId,
    LogicalCancellationRuleRef, LogicalPartitionSpecRef, RealizationId, ReductionTreeRef,
    RngNamespaceId, ScenarioOpportunityId, SiteCalendarId, VerificationReceiptId,
};
use crate::time::AggTime;

/// Classification eligibility is necessary, not proof of parity or certification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum DeterminismClass {
    Exact,
    BitwisePortable,
    DeterministicPerIsa,
    ThreadVariant,
}

impl DeterminismClass {
    pub const fn permits_certification(self) -> bool {
        !matches!(self, Self::ThreadVariant)
    }

    pub const fn permits_confirmation(self) -> bool {
        !matches!(self, Self::ThreadVariant)
    }
}

/// Exogenous innovations and policy choices never share a counter identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RngNamespaceKind {
    Exogenous,
    Policy,
}

/// Scenario-defined draw slot, encoded as a canonical unsigned decimal string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DrawSlotIndex(ExactU128);

impl DrawSlotIndex {
    pub const fn new(index: u128) -> Self {
        Self(ExactU128(index))
    }

    pub const fn value(self) -> u128 {
        self.0.value()
    }
}

/// A shared innovation is addressed by scenario facts, never call order or time sequence.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExogenousDrawKey {
    pub realization: RealizationId,
    pub process: ExogenousProcessId,
    pub entity: EntityId,
    pub opportunity: ScenarioOpportunityId,
    pub slot: DrawSlotIndex,
}

/// Domain-separated counter description; BD-036 owns the pinned Philox mapping.
///
/// The variant is part of equality, ordering and encoding. Identical bare
/// namespace strings and slots cannot make a policy counter an exogenous one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CounterIdentity {
    Exogenous {
        namespace: RngNamespaceId,
        key: ExogenousDrawKey,
    },
    Policy {
        namespace: RngNamespaceId,
        slot: DrawSlotIndex,
    },
}

/// Registered identity order, independent of input iteration and worker order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TieBreakPolicy {
    LexicographicIdentity,
}

/// Positive logical work ceilings; the executing kernel must charge before work.
/// Runtime timeouts cannot advance `AggTime` or change these allowances.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "BudgetFields")]
pub struct ComputeBudget {
    checked_arithmetic_steps: ExactU128,
    pivots_or_iterations: ExactU128,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BudgetFields {
    checked_arithmetic_steps: ExactU128,
    pivots_or_iterations: ExactU128,
}

impl ComputeBudget {
    pub fn new(
        checked_arithmetic_steps: u128,
        pivots_or_iterations: u128,
    ) -> Result<Self, KernelControlError> {
        if checked_arithmetic_steps == 0 {
            return Err(KernelControlError::EmptyBudget("checked_arithmetic_steps"));
        }
        if pivots_or_iterations == 0 {
            return Err(KernelControlError::EmptyBudget("pivots_or_iterations"));
        }
        Ok(Self {
            checked_arithmetic_steps: ExactU128(checked_arithmetic_steps),
            pivots_or_iterations: ExactU128(pivots_or_iterations),
        })
    }

    pub const fn checked_arithmetic_steps(self) -> u128 {
        self.checked_arithmetic_steps.value()
    }
    pub const fn pivots_or_iterations(self) -> u128 {
        self.pivots_or_iterations.value()
    }
}

impl TryFrom<BudgetFields> for ComputeBudget {
    type Error = KernelControlError;
    fn try_from(fields: BudgetFields) -> Result<Self, Self::Error> {
        Self::new(
            fields.checked_arithmetic_steps.value(),
            fields.pivots_or_iterations.value(),
        )
    }
}

/// A descriptor carries a profile reference, not an independently verified admission.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum KernelExecution {
    SerialReference,
    AdmittedParallel {
        profile: DeterministicParallelProfileRef,
    },
}

/// Evidence references for thread-independent partitioning and reduction.
/// Resolving them and checking scope belongs to the admitting runtime.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeterministicParallelProfile {
    pub partitions: LogicalPartitionSpecRef,
    pub reductions: ReductionTreeRef,
    pub accumulator_range: AccumulatorProofRef,
    pub tie_break: TieBreakPolicy,
    pub cancellation: LogicalCancellationRuleRef,
    pub parity: VerificationReceiptId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelControlError {
    SerialReferenceThreads(u16),
    EmptyBudget(&'static str),
    NamespaceMismatch {
        expected: RngNamespaceKind,
        actual: RngNamespaceKind,
    },
}

impl fmt::Display for KernelControlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SerialReferenceThreads(threads) => write!(
                f,
                "serial reference requires one thread, requested {threads}"
            ),
            Self::EmptyBudget(field) => write!(f, "logical budget {field} must be positive"),
            Self::NamespaceMismatch { expected, actual } => write!(
                f,
                "draw requires {expected:?} namespace, received {actual:?}"
            ),
        }
    }
}

impl std::error::Error for KernelControlError {}

/// Immutable pure-kernel input, validated at construction and decode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KernelCtl {
    determinism: DeterminismClass,
    time: AggTime,
    calendar: SiteCalendarId,
    rng_namespace: RngNamespaceId,
    rng_kind: RngNamespaceKind,
    budget: ComputeBudget,
    tie_break: TieBreakPolicy,
    #[serde(serialize_with = "serialize_threads")]
    max_threads: NonZeroU16,
    execution: KernelExecution,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KernelCtlFields {
    determinism: DeterminismClass,
    time: AggTime,
    calendar: SiteCalendarId,
    rng_namespace: RngNamespaceId,
    rng_kind: RngNamespaceKind,
    budget: ComputeBudget,
    tie_break: TieBreakPolicy,
    #[serde(deserialize_with = "deserialize_threads")]
    max_threads: NonZeroU16,
    execution: KernelExecution,
}

fn serialize_threads<S: Serializer>(
    threads: &NonZeroU16,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    ExactU128(u128::from(threads.get())).serialize(serializer)
}

fn deserialize_threads<'de, D: Deserializer<'de>>(deserializer: D) -> Result<NonZeroU16, D::Error> {
    let raw = ExactU128::deserialize(deserializer)?.value();
    u16::try_from(raw)
        .ok()
        .and_then(NonZeroU16::new)
        .ok_or_else(|| serde::de::Error::custom("max_threads must be an integer in 1..=65535"))
}

impl KernelCtl {
    /// Construct the serial reference; never infer parallelism from the host.
    pub fn serial(
        determinism: DeterminismClass,
        time: AggTime,
        calendar: SiteCalendarId,
        rng_namespace: RngNamespaceId,
        rng_kind: RngNamespaceKind,
        budget: ComputeBudget,
        tie_break: TieBreakPolicy,
    ) -> Self {
        Self {
            determinism,
            time,
            calendar,
            rng_namespace,
            rng_kind,
            budget,
            tie_break,
            max_threads: NonZeroU16::MIN,
            execution: KernelExecution::SerialReference,
        }
    }

    /// Name an execution profile without attesting its admission.
    pub fn with_execution(
        mut self,
        execution: KernelExecution,
        max_threads: NonZeroU16,
    ) -> Result<Self, KernelControlError> {
        if matches!(execution, KernelExecution::SerialReference) && max_threads.get() != 1 {
            return Err(KernelControlError::SerialReferenceThreads(
                max_threads.get(),
            ));
        }
        self.execution = execution;
        self.max_threads = max_threads;
        Ok(self)
    }

    pub const fn determinism(&self) -> DeterminismClass {
        self.determinism
    }
    pub const fn time(&self) -> AggTime {
        self.time
    }
    pub fn calendar(&self) -> &SiteCalendarId {
        &self.calendar
    }
    pub fn rng_namespace(&self) -> &RngNamespaceId {
        &self.rng_namespace
    }
    pub const fn rng_kind(&self) -> RngNamespaceKind {
        self.rng_kind
    }
    pub const fn budget(&self) -> ComputeBudget {
        self.budget
    }
    pub const fn tie_break(&self) -> TieBreakPolicy {
        self.tie_break
    }
    pub const fn max_threads(&self) -> NonZeroU16 {
        self.max_threads
    }
    pub fn execution(&self) -> &KernelExecution {
        &self.execution
    }

    pub fn exogenous_counter(
        &self,
        key: ExogenousDrawKey,
    ) -> Result<CounterIdentity, KernelControlError> {
        self.require_namespace(RngNamespaceKind::Exogenous)?;
        Ok(CounterIdentity::Exogenous {
            namespace: self.rng_namespace.clone(),
            key,
        })
    }

    pub fn policy_counter(
        &self,
        slot: DrawSlotIndex,
    ) -> Result<CounterIdentity, KernelControlError> {
        self.require_namespace(RngNamespaceKind::Policy)?;
        Ok(CounterIdentity::Policy {
            namespace: self.rng_namespace.clone(),
            slot,
        })
    }

    fn require_namespace(&self, expected: RngNamespaceKind) -> Result<(), KernelControlError> {
        if self.rng_kind == expected {
            Ok(())
        } else {
            Err(KernelControlError::NamespaceMismatch {
                expected,
                actual: self.rng_kind,
            })
        }
    }
}

impl<'de> Deserialize<'de> for KernelCtl {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let fields = KernelCtlFields::deserialize(deserializer)?;
        Self::serial(
            fields.determinism,
            fields.time,
            fields.calendar,
            fields.rng_namespace,
            fields.rng_kind,
            fields.budget,
            fields.tie_break,
        )
        .with_execution(fields.execution, fields.max_threads)
        .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::EventPhase;
    use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
    use proptest::prelude::*;

    fn control(kind: RngNamespaceKind, sequence: u128) -> KernelCtl {
        KernelCtl::serial(
            DeterminismClass::Exact,
            AggTime {
                tick: ExactU128(7),
                phase: EventPhase::Observation,
                sequence: ExactU128(sequence),
            },
            SiteCalendarId::new("calendar-1").unwrap(),
            RngNamespaceId::new("same-namespace-id").unwrap(),
            kind,
            ComputeBudget::new(1000, 100).unwrap(),
            TieBreakPolicy::LexicographicIdentity,
        )
    }

    fn draw_key() -> ExogenousDrawKey {
        ExogenousDrawKey {
            realization: RealizationId::new("world-a").unwrap(),
            process: ExogenousProcessId::new("demand").unwrap(),
            entity: EntityId::new("truck-7").unwrap(),
            opportunity: ScenarioOpportunityId::new("demand-4").unwrap(),
            slot: DrawSlotIndex::new(9_007_199_254_740_993),
        }
    }

    #[test]
    fn serial_control_rejects_extra_threads_in_construction_and_decode() {
        let ctl = control(RngNamespaceKind::Exogenous, 0);
        assert_eq!(ctl.max_threads().get(), 1);
        assert_eq!(ctl.execution(), &KernelExecution::SerialReference);
        assert_eq!(
            ctl.clone().with_execution(
                KernelExecution::SerialReference,
                NonZeroU16::new(4).unwrap()
            ),
            Err(KernelControlError::SerialReferenceThreads(4))
        );
        let mut json = serde_json::to_value(&ctl).unwrap();
        for value in [
            serde_json::json!("0"),
            serde_json::json!("4"),
            serde_json::json!("65536"),
            serde_json::json!(1),
        ] {
            json["max_threads"] = value;
            assert!(serde_json::from_value::<KernelCtl>(json.clone()).is_err());
        }
        json["max_threads"] = serde_json::json!("1");
        assert_eq!(serde_json::from_value::<KernelCtl>(json).unwrap(), ctl);
    }

    #[test]
    fn kernel_control_and_parallel_profile_round_trip_canonically() {
        let ctl = control(RngNamespaceKind::Exogenous, 9_007_199_254_740_993)
            .with_execution(
                KernelExecution::AdmittedParallel {
                    profile: DeterministicParallelProfileRef::new("parallel-1").unwrap(),
                },
                NonZeroU16::new(4).unwrap(),
            )
            .unwrap();
        let bytes = to_jcs_bytes(&ctl, DecodeBudget::standard()).unwrap();
        let (decoded, canonical): (KernelCtl, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!(decoded, ctl);
        assert_eq!(bytes, canonical);
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["max_threads"], "4");
        assert_eq!(json["time"]["sequence"], "9007199254740993");
        let profile = DeterministicParallelProfile {
            partitions: LogicalPartitionSpecRef::new("partitions-1").unwrap(),
            reductions: ReductionTreeRef::new("tree-1").unwrap(),
            accumulator_range: AccumulatorProofRef::new("range-1").unwrap(),
            tie_break: TieBreakPolicy::LexicographicIdentity,
            cancellation: LogicalCancellationRuleRef::new("cancel-1").unwrap(),
            parity: VerificationReceiptId::new("parity-1").unwrap(),
        };
        let bytes = to_jcs_bytes(&profile, DecodeBudget::standard()).unwrap();
        let (decoded, _): (DeterministicParallelProfile, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!(decoded, profile);
    }

    #[test]
    fn thread_variant_is_ineligible_for_certification_and_confirmation() {
        for class in [
            DeterminismClass::Exact,
            DeterminismClass::BitwisePortable,
            DeterminismClass::DeterministicPerIsa,
            DeterminismClass::ThreadVariant,
        ] {
            let expected = class != DeterminismClass::ThreadVariant;
            assert_eq!(class.permits_certification(), expected);
            assert_eq!(class.permits_confirmation(), expected);
            let bytes = to_jcs_bytes(&class, DecodeBudget::standard()).unwrap();
            let (decoded, _): (DeterminismClass, _) =
                from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
            assert_eq!(decoded, class);
        }
    }

    #[test]
    fn exact_draw_identity_has_known_bytes_and_rejects_call_order_fields() {
        let bytes = to_jcs_bytes(&draw_key(), DecodeBudget::standard()).unwrap();
        assert_eq!(bytes, br#"{"entity":"truck-7","opportunity":"demand-4","process":"demand","realization":"world-a","slot":"9007199254740993"}"#);
        let (decoded, _): (ExogenousDrawKey, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!(decoded, draw_key());
        let mut json = serde_json::to_value(draw_key()).unwrap();
        json["sequence"] = serde_json::json!("1");
        assert!(serde_json::from_value::<ExogenousDrawKey>(json).is_err());
        assert!(serde_json::from_str::<DrawSlotIndex>("9007199254740993").is_err());
        assert_eq!(
            serde_json::from_str::<DrawSlotIndex>(&format!("\"{}\"", u128::MAX))
                .unwrap()
                .value(),
            u128::MAX
        );
    }

    #[test]
    fn namespace_kind_is_part_of_counter_identity_and_wrong_kind_is_refused() {
        let exogenous = control(RngNamespaceKind::Exogenous, 1);
        let policy = control(RngNamespaceKind::Policy, 1);
        let key = draw_key();
        let shared = exogenous.exogenous_counter(key.clone()).unwrap();
        let local = policy.policy_counter(key.slot).unwrap();
        assert_ne!(shared, local);
        assert_ne!(
            to_jcs_bytes(&shared, DecodeBudget::standard()).unwrap(),
            to_jcs_bytes(&local, DecodeBudget::standard()).unwrap()
        );
        assert!(policy.exogenous_counter(key.clone()).is_err());
        assert!(exogenous.policy_counter(key.slot).is_err());
        assert_eq!(
            control(RngNamespaceKind::Exogenous, 999)
                .exogenous_counter(key)
                .unwrap(),
            shared
        );
    }

    #[test]
    fn logical_budget_is_positive_and_exact_on_decode() {
        assert!(ComputeBudget::new(0, 1).is_err());
        assert!(ComputeBudget::new(1, 0).is_err());
        let budget = ComputeBudget::new(u128::MAX, 9_007_199_254_740_993).unwrap();
        let bytes = to_jcs_bytes(&budget, DecodeBudget::standard()).unwrap();
        let (decoded, _): (ComputeBudget, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!(decoded.checked_arithmetic_steps(), u128::MAX);
        assert_eq!(decoded.pivots_or_iterations(), 9_007_199_254_740_993);
        for raw in [
            r#"{"checked_arithmetic_steps":"0","pivots_or_iterations":"1"}"#,
            r#"{"checked_arithmetic_steps":1,"pivots_or_iterations":"1"}"#,
            r#"{"checked_arithmetic_steps":"1","pivots_or_iterations":"1","deadline":"1"}"#,
        ] {
            assert!(serde_json::from_str::<ComputeBudget>(raw).is_err());
        }
    }

    proptest! {
        #[test]
        fn exogenous_identity_is_invariant_under_random_call_orders(
            rows in prop::collection::vec(
                (any::<u64>(), any::<u64>(), any::<u64>(), any::<u64>(), any::<u128>(), any::<u64>()), 1..65),
        ) {
            let make_key = |row: &(u64, u64, u64, u64, u128, u64)| ExogenousDrawKey {
                realization: RealizationId::new(&format!("realization-{}", row.0)).unwrap(),
                process: ExogenousProcessId::new(&format!("process-{}", row.1)).unwrap(),
                entity: EntityId::new(&format!("entity-{}", row.2)).unwrap(),
                opportunity: ScenarioOpportunityId::new(&format!("opportunity-{}", row.3)).unwrap(),
                slot: DrawSlotIndex::new(row.4),
            };
            let expected: Vec<_> = rows.iter().enumerate().map(|(sequence, row)| {
                control(RngNamespaceKind::Exogenous, sequence as u128).exogenous_counter(make_key(row)).unwrap()
            }).collect();
            let mut order: Vec<_> = (0..rows.len()).collect();
            order.sort_by_key(|&index| (rows[index].5, index));
            for (sequence, index) in order.into_iter().enumerate() {
                let actual = control(RngNamespaceKind::Exogenous, sequence as u128 + 100)
                    .exogenous_counter(make_key(&rows[index])).unwrap();
                prop_assert_eq!(&actual, &expected[index]);
            }
        }
    }
}
