//! Bounded native intake through a region-owned `Cx` task (BD-010).
//!
//! Only an explicitly provisioned synthetic Sim root supplies openings, grants,
//! obligation premises and the fixed admission instant. Requests supply proposed
//! transitions, never authenticated authority. The ledger owns publication and
//! retry identity; runtime cancellation is checked before its final barrier.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use asupersync::Cx;
use asupersync::runtime::RuntimeBuilder;
use asupersync::types::CancelKind;
use fquarry_core::contract::authority::{
    AuthorityError, HoldState, ReceiptQuery, UsageAccount, authorize_receipt,
};
use fquarry_core::contract::economic::EconomicEvent;
use fquarry_core::contract::obligation::{ObligationContext, ObligationError};
use fquarry_core::ids::{IdError, OccurrenceId, WorldRef};
use fquarry_core::time::AvailabilityBound;
use fquarry_ledger::CasError;
use fquarry_ledger::authorized_reservation::{
    ObligationAuthoritySnapshot, authorized_reservation_status,
    commit_obligation_checked_reservation_with_economic_check,
    prepare_authorized_reservation_with_economics, replay_authorized_reservations,
};
use fquarry_ledger::cell::{Cell, CellError, RecoverySelection};
use fquarry_ledger::economic_outbox::EconomicDraft;
use fquarry_ledger::effect::{
    EffectError, EffectIdentity, EffectRequest, FrameDisposition, StoredDisposition,
};
use fquarry_ledger::journal::{
    AppendKind, JournalError, JournalLimits, JournalTip, VerifiedJournal,
};
use fquarry_ledger::read_cut::{CutSelector, ReadCutRequest, ReadPurpose, ReadSnapshot};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationError, ReservationLimits, ReservationOperation,
};
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::{WireDigest, WireError};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::scenario::{self, MANDATE, PRINCIPAL, Scenario};
pub use crate::scenario::{ProvisionedScenario, provision_synthetic};

pub const INPUT_SCHEMA: &str = "fquarry.intake.v1";
pub const INPUT_BUDGET: DecodeBudget = DecodeBudget::new(512 * 1024, 512 * 1024, 32, 8192);

/// A proposed action. The owner-provisioned scenario authenticates only modeled
/// synthetic premises, not human identity, real permits or external observations.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntakeRequest {
    pub schema: String,
    pub synthetic: bool,
    pub world: WorldRef,
    pub scenario_digest: WireDigest,
    pub identity: EffectIdentity,
    pub at: PosixNanos,
    pub operation: ReservationOperation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub economics: Vec<EconomicDraft>,
}

#[derive(Clone, Debug)]
pub struct RuntimeOutput {
    pub data: Value,
    pub world: WorldRef,
    pub synthetic: bool,
    pub mandate: String,
    pub principal: String,
    pub occurrence: OccurrenceId,
    pub committed: bool,
    pub disposition: Option<FrameDisposition>,
}

/// Scoped orientation over an existing cell, never an admission or repair.
#[derive(Clone, Debug)]
pub struct CellOverview {
    pub data: Value,
    pub world: WorldRef,
    pub mandate: String,
    pub principal: String,
    pub next_occurrence: Option<OccurrenceId>,
    pub recovery_required: bool,
    pub obligation_hold: HoldState,
}

/// Selection within an owner-provisioned synthetic cell. A receipt resolves to
/// its original durable disposition, including when requested by a retry alias.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerReadSelector {
    Active,
    Genesis,
    Head(WireDigest),
    Receipt(OccurrenceId),
}

/// Current receipt access and the selected journal are checked before this
/// internal view is returned. Its opening remains a stipulated synthetic input;
/// a successful local read supplies no independent observation or gate witness.
#[derive(Debug)]
pub struct StoredLedgerRead {
    pub snapshot: ReadSnapshot,
    pub configuration: ReservationConfig,
    pub scenario_digest: WireDigest,
    pub receipt: Option<StoredDisposition>,
    pub economic_projection: Option<Value>,
}

/// Cancellation is shared with the supervising caller. Deadlines are host time
/// only and never advance the scenario's modeled admission instant.
#[derive(Clone, Debug)]
pub struct ExecutionControl {
    cancelled: Arc<AtomicBool>,
    timeout: Duration,
}

impl Default for ExecutionControl {
    fn default() -> Self {
        Self::new(Duration::from_secs(30))
    }
}

impl ExecutionControl {
    pub fn new(timeout: Duration) -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
            timeout,
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    fn checkpoint(&self, cx: &Cx, started: Instant) -> Result<(), CellError> {
        if self.cancelled.load(Ordering::Acquire) {
            cx.cancel_with(CancelKind::User, Some("intake cancelled by its supervisor"));
        } else if started.elapsed() >= self.timeout {
            cx.cancel_with(CancelKind::Timeout, Some("intake exceeded its host budget"));
        }
        cx.checkpoint()
            .map_err(|_| CellError::PrePublicationAborted {
                reason: "runtime cancelled or exceeded its host budget before publication",
            })
    }
}

/// Errors carry bounded diagnostic text, never source input or local file bytes.
#[derive(Debug)]
pub struct RuntimeError {
    code: &'static str,
    exit: u8,
    message: String,
}

impl RuntimeError {
    fn new(code: &'static str, exit: u8, message: impl AsRef<str>) -> Self {
        Self {
            code,
            exit,
            message: message.as_ref().chars().take(512).collect(),
        }
    }
    pub fn code(&self) -> &'static str {
        self.code
    }
    pub fn exit_code(&self) -> u8 {
        self.exit
    }
    pub(crate) fn encoding(message: &str) -> Self {
        Self::new("FQUARRY-REF-491", 8, message)
    }
    pub(crate) fn integrity(message: &str) -> Self {
        Self::new("FQUARRY-REF-232", 8, message)
    }
    pub(crate) fn denied(message: &str) -> Self {
        Self::new("FQUARRY-REF-301", 7, message)
    }
    pub(crate) fn usage(message: &str) -> Self {
        Self::new("FQUARRY-REF-492", 2, message)
    }
    pub(crate) fn conflict(message: &str) -> Self {
        Self::new("FQUARRY-REF-302", 6, message)
    }
    pub(crate) fn io(message: &str) -> Self {
        Self::new("FQUARRY-REF-235", 5, message)
    }
    pub(crate) fn runtime_witness(message: &str) -> Self {
        Self::new("FQUARRY-REF-530", 8, message)
    }
    pub(crate) fn worker_unavailable(message: &str) -> Self {
        Self::new("FQUARRY-REF-531", 4, message)
    }
    pub(crate) fn worker_io(message: &str) -> Self {
        Self::new("FQUARRY-REF-532", 5, message)
    }
    fn unknown(message: &str) -> Self {
        Self::new("FQUARRY-REF-310", 9, message)
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for RuntimeError {}

macro_rules! domain_error {
    ($($ty:ty),+ $(,)?) => { $(
        impl From<$ty> for RuntimeError {
            fn from(error: $ty) -> Self { Self::new(error.code(), error.exit_code(), error.to_string()) }
        }
    )+ };
}
domain_error!(
    CasError,
    CellError,
    EffectError,
    JournalError,
    ReservationError,
    AuthorityError,
    ObligationError,
    fquarry_core::money::MoneyError,
    crate::fa_bridge::fold::FoldError
);

impl From<WireError> for RuntimeError {
    fn from(_: WireError) -> Self {
        Self::encoding("invalid or over-budget runtime encoding")
    }
}
impl From<IdError> for RuntimeError {
    fn from(_: IdError) -> Self {
        Self::encoding("invalid runtime identifier")
    }
}

pub fn decode_request(bytes: &[u8]) -> Result<IntakeRequest, RuntimeError> {
    let (request, _): (IntakeRequest, _) = from_strict_json(bytes, INPUT_BUDGET)?;
    validate_request(&request)?;
    Ok(request)
}

fn validate_request(request: &IntakeRequest) -> Result<(), RuntimeError> {
    if request.schema != INPUT_SCHEMA {
        return Err(RuntimeError::encoding("unsupported intake schema"));
    }
    if !request.synthetic || !matches!(request.world, WorldRef::Sim(..)) {
        return Err(AuthorityError::WorldEffectDenied.into());
    }
    Ok(())
}

fn bind_request(scenario: &Scenario, request: &IntakeRequest) -> Result<(), RuntimeError> {
    validate_request(request)?;
    if scenario.world() != &request.world {
        return Err(AuthorityError::WorldEffectDenied.into());
    }
    if scenario.digest != request.scenario_digest || scenario.evaluated_at() != request.at {
        return Err(AuthorityError::StaleBasis(
            "request does not bind the provisioned scenario and time",
        )
        .into());
    }
    crate::economics::validate_drafts(
        scenario.economic_scope(),
        &request.operation,
        &request.economics,
    )?;
    Ok(())
}

pub fn execute(root: &Path, request: &IntakeRequest) -> Result<RuntimeOutput, RuntimeError> {
    execute_with_control(root, request, ExecutionControl::default())
}

pub fn execute_with_control(
    root: &Path,
    request: &IntakeRequest,
    control: ExecutionControl,
) -> Result<RuntimeOutput, RuntimeError> {
    execute_native(root, request, control, || {})
}

fn execute_native<P>(
    root: &Path,
    request: &IntakeRequest,
    control: ExecutionControl,
    before_publish: P,
) -> Result<RuntimeOutput, RuntimeError>
where
    P: FnOnce() + Send + 'static,
{
    validate_request(request)?;
    scenario::validate_root(root)?;
    let root = root.to_path_buf();
    let request = request.clone();
    let runtime = RuntimeBuilder::current_thread()
        .build()
        .map_err(|_| RuntimeError::new("FQUARRY-REF-532", 5, "native runtime could not start"))?;
    runtime.block_on(async move {
        let cx = Cx::current().ok_or_else(|| RuntimeError::new(
            "FQUARRY-REF-530", 8, "native runtime context is unavailable"))?;
        let mut task = cx.spawn(move |child| async move {
            let started = Instant::now();
            let scenario = scenario::load(&root)?;
            bind_request(&scenario, &request)?;
            let resource = scenario.config.request(
                request.identity.clone(), request.at, request.operation.clone(), INPUT_BUDGET,
            )?;
            let prepared = prepare_authorized_reservation_with_economics(
                &scenario.config, &resource, &scenario.authority.charter,
                &scenario.authority.path, scenario.actor.clone(), INPUT_BUDGET,
                &request.economics,
            )?;
            let cell = Cell::open_existing(root.join("cell"), scenario.config.context().clone(),
                JournalLimits::default())?;
            if let Err(aborted) = control.checkpoint(&child, started) {
                return resolve_cancelled_request(&root, &scenario, &cell, &prepared, aborted);
            }
            let mut writer = cell.claim_writer()?;
            let economic_refusal = RefCell::new(None);
            let result = commit_obligation_checked_reservation_with_economic_check(
                &mut writer, &scenario.config, &prepared, ReservationLimits::default(), INPUT_BUDGET,
                |_| {
                    // Resolve immutable owner state again at the actual publication fence.
                    let current = scenario::load(&root).map_err(|_| AuthorityError::ScopeUnavailable)?;
                    if current.digest != scenario.digest {
                        return Err(AuthorityError::StaleBasis("scenario changed before admission").into());
                    }
                    Ok(ObligationAuthoritySnapshot {
                        authority: current.authority, obligations: Some(current.obligations),
                    })
                },
                (
                    || { before_publish(); control.checkpoint(&child, started) },
                    |events: &[EconomicEvent]| {
                        crate::economics::project(
                            scenario.economic_scope(), scenario.config.context().cut(), events,
                        ).map(|_| ()).map_err(|error| {
                            economic_refusal.replace(Some(error));
                            CasError::Integrity("prospective economic fold refused").into()
                        })
                    },
                ),
            );
            let committed = result.map_err(|error| {
                economic_refusal.into_inner().unwrap_or_else(|| error.into())
            })?;
            // No cancellation after possible publication. Recover the original identity
            // if any later response construction fails; never report a clean abort.
            let journal = cell.read().map_err(|_| RuntimeError::unknown(
                "publication completed but the response snapshot is unavailable; query the original occurrence"))?;
            let kind = match committed.kind {
                AppendKind::Original => "Original", AppendKind::Alias => "Alias",
                AppendKind::ExactRetry => "ExactRetry",
            };
            let mut output = output(&scenario, &journal, &request.identity.occurrence,
                Some(&committed.result), Some(&request.identity), Some(kind), true)
                .map_err(|_| RuntimeError::unknown(
                    "publication completed but its projection is unavailable; query the original occurrence"))?;
            output.data["cleanup_pending"] = json!(committed.cleanup_pending);
            output.data["appended_frames"] = json!(if committed.kind == AppendKind::ExactRetry { "0" } else { "1" });
            output.data["new_effect"] = json!(committed.kind == AppendKind::Original
                && committed.result.disposition.has_effect());
            output.data["request_fingerprint"] = json!(prepared.fingerprint());
            Ok::<_, RuntimeError>(output)
        }).map_err(|_| RuntimeError::new("FQUARRY-REF-532", 5,
            "runtime could not admit its owned task"))?;
        task.join(&cx).await.map_err(|_| RuntimeError::unknown(
            "runtime task did not return a terminal result; query the original occurrence"))?
    })
}

fn resolve_cancelled_request(
    root: &Path,
    scenario: &Scenario,
    cell: &Cell,
    request: &EffectRequest,
    aborted: CellError,
) -> Result<RuntimeOutput, RuntimeError> {
    // A cancelled retry may have an older durable result. Only a verified absence
    // permits a clean abort; current authority and conflicting payloads still apply.
    let receipt =
        authorized_reservation_status(cell, &scenario.config, request, INPUT_BUDGET, |_| {
            let current = scenario::load(root).map_err(|_| AuthorityError::ScopeUnavailable)?;
            if current.digest != scenario.digest {
                return Err(AuthorityError::ScopeUnavailable.into());
            }
            Ok(current.authority)
        })?;
    let Some(receipt) = receipt else {
        return Err(aborted.into());
    };
    let journal = cell.read().map_err(|_| {
        RuntimeError::unknown(
            "the original occurrence is recorded but its response snapshot is unavailable",
        )
    })?;
    let mut result = output(
        scenario,
        &journal,
        &request.identity().occurrence,
        Some(&receipt),
        Some(request.identity()),
        Some("ExactRetry"),
        true,
    )
    .map_err(|_| {
        RuntimeError::unknown(
            "the original occurrence is recorded but its projection is unavailable",
        )
    })?;
    result.data["new_effect"] = json!(false);
    result.data["request_fingerprint"] = json!(request.fingerprint());
    Ok(result)
}

/// Deliver a durable result across an actual response boundary. A broken writer
/// after publication is an unknown acknowledgement, never permission to re-key.
pub fn execute_and_deliver<F>(
    root: &Path,
    request: &IntakeRequest,
    deliver: F,
) -> Result<RuntimeOutput, RuntimeError>
where
    F: FnOnce(&RuntimeOutput) -> io::Result<()>,
{
    execute_and_deliver_with_control(root, request, ExecutionControl::default(), deliver)
}

/// Honor the caller's host budget before delivery. An expired or cancelled
/// request must still resolve an existing receipt before invoking the callback;
/// proved absence aborts without delivery or publication.
pub fn execute_and_deliver_with_control<F>(
    root: &Path,
    request: &IntakeRequest,
    control: ExecutionControl,
    deliver: F,
) -> Result<RuntimeOutput, RuntimeError>
where
    F: FnOnce(&RuntimeOutput) -> io::Result<()>,
{
    let output = execute_with_control(root, request, control)?;
    deliver(&output).map_err(|_| {
        RuntimeError::unknown(
            "durable result acknowledgement failed; query the original occurrence",
        )
    })?;
    Ok(output)
}

/// Resolve an interrupted publication for its original occurrence. This is an
/// explicit owner operation: it opens no new cell, never admits or re-executes
/// an action, and checks current receipt access before all recovery barriers.
pub fn recover(root: &Path, occurrence: &OccurrenceId) -> Result<RuntimeOutput, RuntimeError> {
    recover_with_control(root, occurrence, ExecutionControl::default())
}

/// Recovery with a caller-selected cooperative host budget or cancellation token.
/// Cancellation is checked under the recovery lock before any repair; an existing
/// pending publication retains its unknown outcome until that recovery succeeds.
pub fn recover_with_control(
    root: &Path,
    occurrence: &OccurrenceId,
    control: ExecutionControl,
) -> Result<RuntimeOutput, RuntimeError> {
    scenario::validate_root(root)?;
    let root = root.to_path_buf();
    let occurrence = occurrence.clone();
    let runtime = RuntimeBuilder::current_thread()
        .build()
        .map_err(|_| RuntimeError::new("FQUARRY-REF-532", 5, "native runtime could not start"))?;
    runtime.block_on(async move {
        let cx = Cx::current().ok_or_else(|| {
            RuntimeError::new("FQUARRY-REF-530", 8, "native runtime context is unavailable")
        })?;
        let mut task = cx
            .spawn(move |child| async move {
                let started = Instant::now();
                let scenario = scenario::load(&root)?;
                let cell = Cell::open_for_recovery(
                    root.join("cell"),
                    scenario.config.context().clone(),
                    JournalLimits::default(),
                )?;
                let snapshot = RefCell::new(None);
                let recovered = cell.recover_occurrence_guarded(&occurrence, |journal| {
                    check_receipt_access(&root, &scenario, &occurrence, journal)?;
                    control.checkpoint(&child, started)?;
                    snapshot.replace(Some(journal.clone()));
                    Ok(())
                })?;
                // The selected prefix is now durable. Neither a later snapshot
                // failure nor cancellation can turn it into a clean abort.
                let journal = snapshot.into_inner().ok_or_else(|| {
                    RuntimeError::unknown(
                        "recovery completed but its response snapshot is unavailable; query the original occurrence",
                    )
                })?;
                let entry = journal
                    .entries()
                    .iter()
                    .find(|entry| entry.request().identity().occurrence == occurrence);
                let mut result = output(
                    &scenario,
                    &journal,
                    &occurrence,
                    recovered.result.as_ref(),
                    entry.map(|entry| entry.request().identity()),
                    Some("Recovery"),
                    true,
                )
                .map_err(|_| {
                    RuntimeError::unknown(
                        "recovery completed but its projection is unavailable; query the original occurrence",
                    )
                })?;
                let selection = match recovered.selection {
                    RecoverySelection::OldHead => "OldHead",
                    RecoverySelection::CandidateHead => "CandidateHead",
                    RecoverySelection::NoPending => "NoPending",
                };
                result.data["recovery"] = json!({
                    "selection":selection, "cleanup_pending":recovered.cleanup_pending,
                });
                result.data["cleanup_pending"] = json!(recovered.cleanup_pending);
                result.data["new_effect"] = json!(false);
                result.data["request_fingerprint"] =
                    json!(entry.map(|entry| entry.request().fingerprint()));
                Ok::<_, RuntimeError>(result)
            })
            .map_err(|_| {
                RuntimeError::new("FQUARRY-REF-532", 5, "runtime could not admit its owned task")
            })?;
        task.join(&cx).await.map_err(|_| {
            RuntimeError::unknown(
                "recovery task did not return a terminal result; query the original occurrence",
            )
        })?
    })
}

fn check_receipt_access(
    root: &Path,
    scenario: &Scenario,
    occurrence: &OccurrenceId,
    journal: &VerifiedJournal,
) -> Result<(), CellError> {
    check_receipt_scope(root, scenario, occurrence)?;
    replay_authorized_reservations(
        &scenario.config,
        journal,
        ReservationLimits::default(),
        INPUT_BUDGET,
    )?;
    Ok(())
}

fn check_receipt_scope(
    root: &Path,
    scenario: &Scenario,
    occurrence: &OccurrenceId,
) -> Result<(), CellError> {
    let current = scenario::load(root).map_err(|_| AuthorityError::ScopeUnavailable)?;
    if current.digest != scenario.digest {
        return Err(AuthorityError::ScopeUnavailable.into());
    }
    let query = ReceiptQuery {
        actor: current.authority.current.authenticated_actor.clone(),
        workload: current.authority.current.authenticated_workload.clone(),
        mandate: current.authority.path[0].fields().id.clone(),
        company: current.authority.current.company.clone(),
        world: current.world().clone(),
        scope: current.authority.current.scope.clone(),
        purpose: current.actor.purpose.clone(),
        class: current.actor.class,
        clock: current.actor.clock,
        occurrence: occurrence.clone(),
        payload: current.digest.clone(),
    };
    authorize_receipt(
        &current.authority.charter,
        &current.authority.path,
        &query,
        &current.authority.current,
    )?;
    Ok(())
}

/// Discover outstanding effects and their original receipts without requiring
/// the caller to already know an occurrence. Current receipt authority is checked
/// before cell existence or recovery controls are inspected, and again under the
/// reader lock. The internal read subject is never stored or reported as a receipt.
pub fn overview(root: &Path) -> Result<CellOverview, RuntimeError> {
    let scenario = scenario::load(root)?;
    let read_subject = OccurrenceId::new("synthetic-cell-overview-read")?;
    let authorize = || -> Result<(), CellError> {
        check_receipt_scope(root, &scenario, &read_subject)
            .map_err(|_| AuthorityError::ScopeUnavailable.into())
    };
    authorize().map_err(RuntimeError::from)?;
    let cell = Cell::open_for_recovery(
        root.join("cell"),
        scenario.config.context().clone(),
        JournalLimits::default(),
    )?;
    let snapshot = RefCell::new(None);
    let recovery_required = match cell.status_guarded(&read_subject, |journal| {
        authorize()?;
        let state = replay_authorized_reservations(
            &scenario.config,
            journal,
            ReservationLimits::default(),
            INPUT_BUDGET,
        )?;
        snapshot.replace(Some((journal.clone(), state)));
        Ok(())
    }) {
        Ok(_) => false,
        Err(CellError::OutcomeUnknown { .. }) => true,
        Err(error) => return Err(error.into()),
    };
    // A pending publication supplies no verified head. Recheck current scope
    // before disclosing even its provisional recovery identity.
    authorize().map_err(RuntimeError::from)?;
    let obligations = scenario.obligations.evaluate(&ObligationContext {
        company: scenario.authority.current.company.clone(),
        world: scenario.world().clone(),
        scope: scenario.authority.current.scope.clone(),
        evidence_cut: scenario.config.context().cut().clone(),
        at: scenario.evaluated_at(),
        interval: scenario.config.scope().interval,
    })?;
    let issues: Vec<_> = obligations
        .issues()
        .iter()
        .map(|issue| {
            json!({
                "case":issue.case, "reason":format!("{:?}", issue.reason),
            })
        })
        .collect();
    let grant = scenario.authority.path[0].fields();
    let terms = grant.terms.fields();
    let mut data = json!({
        "schema":"fquarry.cell-overview.v1", "synthetic":true,
        "world":scenario.world(), "scenario_digest":scenario.digest,
        "configuration_digest":scenario.config.digest(),
        "cut":scenario.config.context().cut(), "at":scenario.evaluated_at(),
        "read_state":if recovery_required {"RecoveryRequired"} else {"VerifiedAtHead"},
        "committed_head":null, "balances":null, "pending_effects":null,
        "economic_projection":null,
        "recorded_occurrences":null, "recorded_effects":null,
        "pending_effect_count":null, "omitted_pending_effects":null,
        "authority_scope":scenario.authority.current.scope,
        "authority_validity":terms.validity, "authority_permissions":terms.permissions,
        "modeled_obligations":{"hold":obligations.hold(), "issues":issues,
            "evidence_digest":scenario.obligations.digest()},
        "source_authentication":"StipulatedSynthetic",
        "observation_freshness":"NotAnExternalObservation",
        "gate_status":"Pending", "independent_verification":false,
        "recovery_occurrence":null, "recovery_identity_binding":null,
    });
    let mut next_occurrence = None;
    if recovery_required {
        next_occurrence = pending_recovery_occurrence(root);
        data["recovery_occurrence"] = json!(next_occurrence);
        data["recovery_identity_binding"] = json!("ControlMarkerRequiresRecoveryValidation");
    } else {
        let (journal, state) = snapshot
            .into_inner()
            .ok_or_else(|| RuntimeError::integrity("cell overview snapshot is missing"))?;
        let usage = state
            .exposure()
            .get(&UsageAccount::Mandate(grant.id.clone()));
        let mut balances = BTreeMap::new();
        for (id, resource) in scenario.config.resources() {
            let balance = state
                .resources()
                .balance(id)
                .ok_or_else(|| RuntimeError::integrity("resource projection is missing"))?;
            let axis = fquarry_core::contract::authority::LimitId::new(id)?;
            let ceiling = terms
                .limits
                .get(&axis)
                .ok_or_else(|| RuntimeError::integrity("authority ceiling is missing"))?
                .value();
            let used = usage
                .and_then(|usage| usage.get(&axis))
                .map_or(0, |used| used.value());
            let remaining = ceiling
                .checked_sub(used)
                .ok_or_else(|| RuntimeError::integrity("authority usage exceeds its ceiling"))?;
            balances.insert(
                id,
                json!({
                    "unit":resource.unit(), "quantum":resource.quantum(),
                    "physical":ExactU128(balance.physical), "reserved":ExactU128(balance.reserved),
                    "free":ExactU128(balance.free), "authority_ceiling":ExactU128(ceiling),
                    "authority_used":ExactU128(used), "authority_remaining":ExactU128(remaining),
                }),
            );
        }
        let mut effects = BTreeMap::new();
        for entry in journal.entries() {
            if entry.result().disposition.has_effect() {
                let identity = entry.request().identity();
                effects
                    .entry(&identity.effect)
                    .or_insert(&identity.occurrence);
            }
        }
        // Bound the orientation reply independently of journal size. All counts
        // cover the verified prefix; omitted rows are explicit, never hidden loss.
        const MAX_PENDING_EFFECTS: usize = 32;
        let mut pending = Vec::new();
        let mut pending_count = 0usize;
        for (effect, occurrence) in &effects {
            let effect_state = state
                .resources()
                .effect_state(effect)
                .ok_or_else(|| RuntimeError::integrity("effect projection is missing"))?;
            if effect_state
                .remaining
                .values()
                .all(|amount| amount.value() == 0)
            {
                continue;
            }
            pending_count += 1;
            if pending.len() < MAX_PENDING_EFFECTS {
                pending.push(json!({
                    "effect":effect, "occurrence":occurrence,
                    "reservation_transition":effect_state.reservation_transition,
                    "remaining":effect_state.remaining,
                }));
                next_occurrence.get_or_insert_with(|| (**occurrence).clone());
            }
        }
        if next_occurrence.is_none() {
            next_occurrence = journal
                .entries()
                .last()
                .map(|entry| entry.request().identity().occurrence.clone());
        }
        data["committed_head"] = json!(journal.tip().map(|tip| json!({
            "digest":tip.digest(), "sequence":ExactU128(u128::from(tip.sequence())),
        })));
        data["balances"] = json!(balances);
        data["economic_projection"] = json!(crate::economics::project(
            scenario.economic_scope(),
            scenario.config.context().cut(),
            state.economic_events(),
        )?);
        data["recorded_occurrences"] = json!(ExactU128(journal.entries().len() as u128));
        data["recorded_effects"] = json!(ExactU128(effects.len() as u128));
        data["pending_effect_count"] = json!(ExactU128(pending_count as u128));
        data["omitted_pending_effects"] = json!(ExactU128((pending_count - pending.len()) as u128));
        data["pending_effects"] = json!(pending);
    }
    Ok(CellOverview {
        data,
        world: scenario.world().clone(),
        mandate: MANDATE.into(),
        principal: PRINCIPAL.into(),
        next_occurrence,
        recovery_required,
        obligation_hold: obligations.hold(),
    })
}

/// Read a named committed cut using the installed scenario's exact resource
/// configuration. Current receipt authority is required even for old cuts and
/// is checked before opening storage, while selecting under the reader lock,
/// and before returning. This path never recovers, claims a writer or appends.
pub fn read_ledger(
    root: &Path,
    selector: &LedgerReadSelector,
    purpose: ReadPurpose,
) -> Result<StoredLedgerRead, RuntimeError> {
    let scenario = scenario::load(root)?;
    let read_subject = match selector {
        LedgerReadSelector::Receipt(occurrence) => occurrence.clone(),
        _ => OccurrenceId::new("synthetic-ledger-read")?,
    };
    let authorize = || -> Result<(), CellError> {
        check_receipt_scope(root, &scenario, &read_subject)
            .map_err(|_| AuthorityError::ScopeUnavailable.into())
    };
    authorize()?;
    let read_error = |error: CellError| match error {
        CellError::OutcomeUnknown { .. } => RuntimeError::new(
            "FQUARRY-REF-238",
            4,
            "cell recovery is required before a committed read cut is available",
        ),
        other => other.into(),
    };
    let cell = Cell::open_existing(
        root.join("cell"),
        scenario.config.context().clone(),
        JournalLimits::default(),
    )
    .map_err(read_error)?;
    let mut receipt = None;
    let snapshot = cell
        .read_cut_guarded(None, |journal| {
            authorize()?;
            let selector = match selector {
                LedgerReadSelector::Active => CutSelector::Active,
                LedgerReadSelector::Genesis => CutSelector::At(None),
                LedgerReadSelector::Head(digest) => {
                    let record = journal
                        .entries()
                        .iter()
                        .map(|entry| entry.recorded_at())
                        .find(|record| &record.frame == digest)
                        .ok_or(CasError::ContextMismatch(
                            "requested head is outside the committed prefix",
                        ))?;
                    CutSelector::At(Some(JournalTip::new(record.frame.clone(), record.sequence)))
                }
                LedgerReadSelector::Receipt(occurrence) => {
                    let original = journal.effect_index().lookup(occurrence).ok_or(
                        CasError::ContextMismatch(
                            "requested receipt is absent from the committed prefix",
                        ),
                    )?;
                    receipt = Some(original.clone());
                    CutSelector::At(Some(JournalTip::new(
                        original.frame.clone(),
                        original.sequence,
                    )))
                }
            };
            Ok(ReadCutRequest {
                selector,
                purpose,
                required: BTreeMap::new(),
                evaluated_at: AvailabilityBound::Unknown,
            })
        })
        .map_err(read_error)?;
    // Historical reconstruction checks the recorded admission math. Current
    // authority authorizes the read, never reauthorizes old effects or turns a
    // modeled obligation hold into a reason to erase their historical receipt.
    let state = replay_authorized_reservations(
        &scenario.config,
        snapshot.journal(),
        ReservationLimits::default(),
        INPUT_BUDGET,
    )?;
    let economic_projection = crate::economics::project(
        scenario.economic_scope(),
        scenario.config.context().cut(),
        state.economic_events(),
    )?;
    authorize()?;
    Ok(StoredLedgerRead {
        snapshot,
        configuration: scenario.config,
        scenario_digest: scenario.digest,
        receipt,
        economic_projection,
    })
}

/// A scoped read of an existing root. It creates no files, claims no writer and
/// performs no repair. A pending publication remains unknown until explicit
/// storage recovery; absence is reported only from a complete verified prefix.
pub fn status(root: &Path, occurrence: &OccurrenceId) -> Result<RuntimeOutput, RuntimeError> {
    let scenario = scenario::load(root)?;
    let cell = Cell::open_existing(
        root.join("cell"),
        scenario.config.context().clone(),
        JournalLimits::default(),
    )?;
    let snapshot = RefCell::new(None);
    let receipt = cell.status_guarded(occurrence, |journal| {
        check_receipt_access(root, &scenario, occurrence, journal)?;
        snapshot.replace(Some(journal.clone()));
        Ok(())
    })?;
    let journal = snapshot
        .into_inner()
        .ok_or_else(|| RuntimeError::integrity("status snapshot is missing"))?;
    let identity = journal
        .entries()
        .iter()
        .find(|entry| &entry.request().identity().occurrence == occurrence)
        .map(|entry| entry.request().identity());
    output(
        &scenario,
        &journal,
        occurrence,
        receipt.as_ref(),
        identity,
        None,
        false,
    )
}

fn output(
    scenario: &Scenario,
    journal: &VerifiedJournal,
    occurrence: &OccurrenceId,
    receipt: Option<&StoredDisposition>,
    identity: Option<&EffectIdentity>,
    kind: Option<&str>,
    live_cx: bool,
) -> Result<RuntimeOutput, RuntimeError> {
    let state = replay_authorized_reservations(
        &scenario.config,
        journal,
        ReservationLimits::default(),
        INPUT_BUDGET,
    )?;
    let mut balances = BTreeMap::new();
    for (id, resource) in scenario.config.resources() {
        let balance = state
            .resources()
            .balance(id)
            .ok_or_else(|| RuntimeError::integrity("resource projection is missing"))?;
        balances.insert(
            id,
            json!({
                "unit":resource.unit(), "quantum":resource.quantum(),
                "physical":ExactU128(balance.physical), "reserved":ExactU128(balance.reserved),
                "free":ExactU128(balance.free),
            }),
        );
    }
    let disposition = receipt.map(|value| value.disposition);
    let effect_state = identity
        .filter(|_| receipt.is_some())
        .and_then(|identity| state.resources().effect_state(&identity.effect));
    let economic_projection = crate::economics::project(
        scenario.economic_scope(),
        scenario.config.context().cut(),
        state.economic_events(),
    )?;
    Ok(RuntimeOutput {
        world: scenario.world().clone(),
        synthetic: true,
        mandate: MANDATE.into(),
        principal: PRINCIPAL.into(),
        occurrence: occurrence.clone(),
        committed: disposition.is_some_and(FrameDisposition::has_effect),
        disposition,
        data: json!({
            "schema":"fquarry.intake-result.v1", "synthetic":true,
            "world":scenario.world(), "scenario_digest":scenario.digest,
            "configuration_digest":scenario.config.digest(),
            "evidence_cut":scenario.config.context().cut(), "cut":scenario.config.context().cut(),
            "at":scenario.evaluated_at(),
            "occurrence":occurrence, "effect":identity.map(|value| &value.effect),
            "identity":identity, "receipt":receipt, "effect_state":effect_state,
            "append_kind":kind, "appended_frames":"0",
            "status":if receipt.is_some() { "Recorded" } else { "AbsentAtHead" },
            "head":journal.tip().map(|tip| json!({"digest":tip.digest(),
                "sequence":ExactU128(u128::from(tip.sequence()))})),
            "balances":balances, "economic_projection":economic_projection,
            "authority_basis":"OwnerProvisionedSyntheticScenario",
            "source_authentication":"StipulatedSynthetic",
            "runtime":{"engine":"asupersync","version":crate::ASUPERSYNC_PIN_VERSION,
                "live_cx":live_cx,"admission":"Pending"},
        }),
    })
}

/// Read-only inspection of an existing cell's pending `RECOVERY` marker to recover
/// the original pending occurrence ID when reporting `FQUARRY-REF-310` (§33.5, §35.6).
///
/// Returns `None` if no valid `fquarry.cell-recovery.v1` marker exists. Never creates,
/// mutates, or deletes any file.
pub fn pending_recovery_occurrence(root: &Path) -> Option<OccurrenceId> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct PendingRecoveryMarker {
        schema: String,
        #[allow(dead_code)]
        old: Option<Value>,
        #[allow(dead_code)]
        candidate: Value,
        occurrence: OccurrenceId,
        #[allow(dead_code)]
        epoch: ExactU128,
    }

    let path = root.join("cell").join("RECOVERY");
    let metadata = std::fs::symlink_metadata(&path).ok()?;
    if !metadata.file_type().is_file() || metadata.len() > INPUT_BUDGET.max_encoded_bytes as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(INPUT_BUDGET.max_encoded_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    let (marker, _): (PendingRecoveryMarker, _) = from_strict_json(&bytes, INPUT_BUDGET).ok()?;
    if marker.schema != "fquarry.cell-recovery.v1" {
        return None;
    }
    Some(marker.occurrence)
}

/// Public, explicitly synthetic setup for robot-docs. Openings and ceilings are
/// independent inputs; the request example is below both each of their limits.
pub fn scenario_example() -> Value {
    json!({
        "schema":scenario::SCENARIO_SCHEMA,"synthetic":true,
        "world":{"Sim":["synthetic-run","synthetic-world"]},
        "company":"synthetic-company","evidence_cut":"synthetic-cut",
        "scope":{"asset":"synthetic-quarry","support":"synthetic-shift",
            "interval":{"start":"0","end":"1000"}},
        "evaluated_at":"100",
        "resources":[
            {"id":"stock","unit":"dry-short-ton","quantum":"one-dry-short-ton",
                "opening":"100","authority_ceiling":"100"},
            {"id":"slots","unit":"minute","quantum":"one-loading-minute",
                "opening":"80","authority_ceiling":"80"},
            {"id":"headroom","unit":"cubic-metre","quantum":"one-cubic-metre",
                "opening":"12","authority_ceiling":"12"}
        ],
        "permit_coverage":"Authorized","permit_enforcement":"NoActiveHold","mandate_revoked":false
    })
}

pub fn request_example(scenario_digest: &WireDigest) -> Value {
    json!({
        "schema":INPUT_SCHEMA,"synthetic":true,
        "world":{"Sim":["synthetic-run","synthetic-world"]},
        "scenario_digest":scenario_digest,
        "identity":{"occurrence":"reserve-1","effect":"shipment-1","transition":"reserve-1",
            "phase":"Reserved","predecessor":null},
        "at":"100", "operation":{"Reserve":{"amounts":{"stock":"60","slots":"45","headroom":"8"}}}
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_at_the_final_barrier_leaves_no_committed_effect() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("scenario");
        let provisioned =
            provision_synthetic(&root, &serde_json::to_vec(&scenario_example()).unwrap()).unwrap();
        let request = decode_request(
            &serde_json::to_vec(&request_example(&provisioned.scenario_digest)).unwrap(),
        )
        .unwrap();
        let control = ExecutionControl::default();
        let cancel = control.clone();
        let error = execute_native(&root, &request, control, move || cancel.cancel()).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-532", 5));
        let status = status(&root, &request.identity.occurrence).unwrap();
        assert_eq!(status.data["status"], "AbsentAtHead");
        assert_eq!(status.data["head"], Value::Null);
        assert_eq!(status.data["balances"]["stock"]["physical"], "100");
        assert_eq!(status.data["at"], "100");
        assert!(execute(&root, &request).unwrap().committed);
    }

    /// `is_a_handle` compiles only for a type that is not `Eq`: for an `Eq` type both impls fit and the marker is open.
    trait Handle<Marker> {
        fn is_a_handle() {}
    }
    impl<T: ?Sized> Handle<()> for T {}
    impl<T: ?Sized + Eq> Handle<u8> for T {}

    fn is_a_value<T: Clone + Eq>() {}

    /// Fixes a function to its exact arguments and requires each of them to be a value that can be compared.
    macro_rules! takes_only_values {
        ($function:path: ($($argument:ty),+) -> $answer:ty) => {
            let _: fn($($argument),+) -> $answer = $function;
            $(is_a_value::<$argument>();)+
        };
    }

    /// The pure functions under the `Cx` task of an intake. A new parameter that is a context, a host handle or a
    /// worker does not compile here. No M0 function takes a `KernelCtl` yet; it is checked because it is the only
    /// control input that a later kernel may take.
    #[test]
    fn the_functions_under_the_cx_task_take_values_and_no_handle() {
        use fquarry_core::contract::authority::{Charter, Mandate};
        use fquarry_core::contract::obligation::{ObligationDecision, ResolvedObligations};
        use fquarry_core::ids::EvidenceCutId;
        use fquarry_ledger::authorized_reservation::ReservationActor;

        use crate::economics::{EconomicScope, project};

        takes_only_values!(ReservationConfig::request: (
            &ReservationConfig, EffectIdentity, PosixNanos, ReservationOperation, DecodeBudget
        ) -> Result<EffectRequest, ReservationError>);
        takes_only_values!(prepare_authorized_reservation_with_economics: (
            &ReservationConfig, &EffectRequest, &Charter, &[Mandate], ReservationActor, DecodeBudget,
            &[EconomicDraft]
        ) -> Result<EffectRequest, CellError>);
        takes_only_values!(ResolvedObligations::evaluate: (
            &ResolvedObligations, &ObligationContext
        ) -> Result<ObligationDecision, ObligationError>);
        takes_only_values!(project: (
            Option<&EconomicScope>, &EvidenceCutId, &[EconomicEvent]
        ) -> Result<Option<Value>, RuntimeError>);
        is_a_value::<fquarry_core::kernelctl::KernelCtl>();

        <Cx as Handle<_>>::is_a_handle();
        <asupersync::runtime::TaskHandle<()> as Handle<_>>::is_a_handle();
        <ExecutionControl as Handle<_>>::is_a_handle();
        <std::fs::File as Handle<_>>::is_a_handle();
        <std::net::TcpStream as Handle<_>>::is_a_handle();
        <std::process::Child as Handle<_>>::is_a_handle();
        <std::thread::JoinHandle<()> as Handle<_>>::is_a_handle();
    }
}
