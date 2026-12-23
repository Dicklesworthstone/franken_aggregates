//! Durable `ObligationCase` persistence with immutable assessment history and
//! normal §33 release-reducer admission on a real fenced `fquarry-ledger::Cell`
//! (`BD-049.03`, `GATE-AUTH-03`, `KA-AGG-29`, `ADR-OBL-01..03`).
//!
//! Every case upsert, known-at correction, `KILL-AUTH-3` pack freeze/reopen, and
//! modeled release attempt is committed as canonical JCS bytes inside an
//! `EffectRequest` under `CellWriter::commit`. Independent replay walks the
//! verified journal prefix from genesis and reconstructs held scope, `m^3`,
//! `acres`, and `USD` on the fixture bases without mutating prior receipts.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;

use fquarry_core::authz::obligation::{
    AssessmentHistoryEntry, FixtureBasisQuantities, KillAuth3State, ObligationCase,
    ObligationCaseRef, ObligationLifecycleState, PackError, PackEvaluationOutcome, PackFamily,
    PackReopenProof, ReleaseEvaluationRequest, evaluate_obligation_pack,
};
use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, OccurrenceId};
use fquarry_core::refusal::RefusalCode;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde::{Deserialize, Serialize};

use crate::CasError;
use crate::cell::{CellError, CellWriter, CommittedAppend};
use crate::effect::{EffectError, EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use crate::journal::{JournalTip, VerifiedJournal};

const SCHEMA: &str = "fquarry.obligation-ledger.v1";

fn wire_budget() -> DecodeBudget {
    DecodeBudget::new(2 * 1024 * 1024, 2 * 1024 * 1024, 32, 4096)
}

/// Canonical command persisted inside a `fquarry-ledger::Cell` journal frame.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationEnvelope {
    pub schema: String,
    pub command: ObligationLedgerCommand,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObligationLedgerCommand {
    UpsertCase(Box<ObligationCase>),
    AppendHistory {
        case_id: ObligationCaseRef,
        next_lifecycle: Option<ObligationLifecycleState>,
        entry: AssessmentHistoryEntry,
    },
    RecordKillAuth3Freeze {
        family: PackFamily,
        case_id: ObligationCaseRef,
        held_output_refs: Vec<String>,
    },
    ReopenKillAuth3Pack {
        family: PackFamily,
        proof: PackReopenProof,
    },
    EvaluateRelease(Box<ReleaseEvaluationRequest>),
}

/// Durable release receipt reconstructed deterministically during journal replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayedReleaseReceipt {
    pub sequence: ExactU128,
    pub occurrence: OccurrenceId,
    pub disposition: FrameDisposition,
    pub outcome: Option<PackEvaluationOutcome>,
    pub refusal_code: Option<String>,
    pub refusal_reason: Option<String>,
    pub exit_code: u8,
}

/// Complete replayed projection of an obligation company cell.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObligationStoreState {
    pub cases: BTreeMap<ObligationCaseRef, ObligationCase>,
    pub kill_state: KillAuth3State,
    pub release_receipts: Vec<ReplayedReleaseReceipt>,
    pub held_quantities: FixtureBasisQuantities,
    pub released_quantities: FixtureBasisQuantities,
}

#[derive(Debug)]
pub enum ObligationStoreError {
    Cell(CellError),
    Effect(EffectError),
    Pack(PackError),
    Codec(String),
}

impl ObligationStoreError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Cell(e) => e.code(),
            Self::Effect(e) => e.code(),
            Self::Pack(e) => e.code(),
            Self::Codec(_) => crate::FQUARRY_REF_232,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Cell(e) => e.exit_code(),
            Self::Effect(e) => e.exit_code(),
            Self::Pack(e) => e.exit_code(),
            Self::Codec(_) => 8,
        }
    }
}

impl fmt::Display for ObligationStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cell(e) => write!(f, "{e}"),
            Self::Effect(e) => write!(f, "{e}"),
            Self::Pack(e) => write!(f, "{e}"),
            Self::Codec(m) => write!(f, "{} (exit 8): {m}", self.code()),
        }
    }
}

impl std::error::Error for ObligationStoreError {}

impl From<CellError> for ObligationStoreError {
    fn from(value: CellError) -> Self {
        Self::Cell(value)
    }
}

impl From<EffectError> for ObligationStoreError {
    fn from(value: EffectError) -> Self {
        Self::Effect(value)
    }
}

impl From<PackError> for ObligationStoreError {
    fn from(value: PackError) -> Self {
        Self::Pack(value)
    }
}

fn add_quantities(
    acc: &mut FixtureBasisQuantities,
    delta: FixtureBasisQuantities,
) -> Result<(), ObligationStoreError> {
    acc.water_m3 = ExactU128(
        acc.water_m3
            .value()
            .checked_add(delta.water_m3.value())
            .ok_or(PackError::Overflow("water_m3 replay sum overflow"))?,
    );
    acc.acres_hundredths = ExactU128(
        acc.acres_hundredths
            .value()
            .checked_add(delta.acres_hundredths.value())
            .ok_or(PackError::Overflow("acres replay sum overflow"))?,
    );
    acc.usd_cents = ExactU128(
        acc.usd_cents
            .value()
            .checked_add(delta.usd_cents.value())
            .ok_or(PackError::Overflow("usd replay sum overflow"))?,
    );
    Ok(())
}

fn decode_envelope(bytes: &[u8]) -> Result<ObligationEnvelope, ObligationStoreError> {
    let (env, _): (ObligationEnvelope, _) = from_strict_json(bytes, wire_budget())
        .map_err(|e| ObligationStoreError::Codec(e.to_string()))?;
    if env.schema != SCHEMA {
        return Err(ObligationStoreError::Codec(format!(
            "unexpected obligation ledger schema `{}`",
            env.schema
        )));
    }
    Ok(env)
}

fn encode_request(
    occurrence: &str,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    command: ObligationLedgerCommand,
) -> Result<EffectRequest, ObligationStoreError> {
    let env = ObligationEnvelope {
        schema: SCHEMA.into(),
        command,
    };
    let bytes = to_jcs_bytes(&env, wire_budget())
        .map_err(|e| ObligationStoreError::Codec(e.to_string()))?;
    let identity = EffectIdentity {
        occurrence: OccurrenceId::new(occurrence)
            .map_err(|e| ObligationStoreError::Codec(e.to_string()))?,
        effect: DomainEffectKey::new(effect)
            .map_err(|e| ObligationStoreError::Codec(e.to_string()))?,
        transition: EffectTransitionKey::new(transition)
            .map_err(|e| ObligationStoreError::Codec(e.to_string()))?,
        phase,
        predecessor: None,
    };
    EffectRequest::new(identity, &bytes, wire_budget()).map_err(Into::into)
}

impl ObligationStoreState {
    /// Independent deterministic replay of the entire verified journal prefix from genesis.
    pub fn replay(journal: &VerifiedJournal) -> Result<Self, ObligationStoreError> {
        Self::replay_filtered(journal, None)
    }

    /// Reconstruct the historical view as of an explicit `known_at` instant (`INV-OBL-2`):
    /// history entries whose `first_available` exceeds `known_at` are invisible at that cut,
    /// keeping prior known-at views byte-identical after late corrections are appended.
    pub fn replay_as_of_known_at(
        journal: &VerifiedJournal,
        known_at: PosixNanos,
    ) -> Result<Self, ObligationStoreError> {
        Self::replay_filtered(journal, Some(known_at))
    }

    fn replay_filtered(
        journal: &VerifiedJournal,
        known_at_cut: Option<PosixNanos>,
    ) -> Result<Self, ObligationStoreError> {
        let mut state = Self {
            cases: BTreeMap::new(),
            kill_state: KillAuth3State::new(1),
            release_receipts: Vec::new(),
            held_quantities: FixtureBasisQuantities::default(),
            released_quantities: FixtureBasisQuantities::default(),
        };

        for entry in journal.entries() {
            if entry.is_alias() {
                continue;
            }
            let env = decode_envelope(entry.request().body())?;
            let disp = entry.result().disposition;
            match env.command {
                ObligationLedgerCommand::UpsertCase(mut case) => {
                    if !disp.has_effect() {
                        continue;
                    }
                    if let Some(cut) = known_at_cut {
                        case.history.retain(|h| {
                            h.first_available
                                .instant()
                                .is_ok_and(|t| t.0 <= cut.0)
                        });
                    }
                    state.cases.insert(case.case_id.clone(), *case);
                }
                ObligationLedgerCommand::AppendHistory {
                    case_id,
                    next_lifecycle,
                    entry: hist_entry,
                } => {
                    if !disp.has_effect() {
                        continue;
                    }
                    if let Some(cut) = known_at_cut
                        && !hist_entry
                            .first_available
                            .instant()
                            .is_ok_and(|t| t.0 <= cut.0)
                    {
                        continue;
                    }
                    if let Some(existing) = state.cases.get_mut(&case_id) {
                        if let Some(next_lc) = next_lifecycle {
                            existing.transition_lifecycle(next_lc, hist_entry)?;
                        } else {
                            hist_entry.validate()?;
                            existing.history.push(hist_entry);
                        }
                    }
                }
                ObligationLedgerCommand::RecordKillAuth3Freeze {
                    family,
                    case_id,
                    held_output_refs,
                } => {
                    if disp.has_effect() {
                        state
                            .kill_state
                            .record_false_release(family, case_id, held_output_refs);
                    }
                }
                ObligationLedgerCommand::ReopenKillAuth3Pack { family, proof } => {
                    if disp.has_effect() {
                        state.kill_state.attempt_reopen(family, &proof)?;
                    }
                }
                ObligationLedgerCommand::EvaluateRelease(req) => {
                    if let Some(cut) = known_at_cut
                        && req.known_at.0 > cut.0
                    {
                        continue;
                    }
                    let cases_vec: Vec<ObligationCase> = state.cases.values().cloned().collect();
                    match evaluate_obligation_pack(&cases_vec, &req, &state.kill_state) {
                        Ok(outcome) => {
                            if outcome.released {
                                add_quantities(
                                    &mut state.released_quantities,
                                    outcome.affected_quantities,
                                )?;
                            } else {
                                add_quantities(
                                    &mut state.held_quantities,
                                    outcome.affected_quantities,
                                )?;
                            }
                            let ref_code = outcome.refusal_code.clone();
                            let ec = outcome.exit_code;
                            state.release_receipts.push(ReplayedReleaseReceipt {
                                sequence: entry.frame().sequence,
                                occurrence: entry.request().identity().occurrence.clone(),
                                disposition: disp,
                                outcome: Some(outcome),
                                refusal_code: ref_code,
                                refusal_reason: None,
                                exit_code: ec,
                            });
                        }
                        Err(err) => {
                            let reason_msg = match &err {
                                PackError::WorldEffectDenied(m)
                                | PackError::SourceCutUnavailable(m)
                                | PackError::LegalConstraintPricedAway(m)
                                | PackError::InvalidPack(m) => m.clone(),
                                PackError::ObligationEvidenceRequired { reason, .. } => {
                                    reason.clone()
                                }
                                PackError::Overflow(m) => (*m).to_owned(),
                            };
                            state.release_receipts.push(ReplayedReleaseReceipt {
                                sequence: entry.frame().sequence,
                                occurrence: entry.request().identity().occurrence.clone(),
                                disposition: disp,
                                outcome: None,
                                refusal_code: Some(err.code().into()),
                                refusal_reason: Some(reason_msg),
                                exit_code: err.exit_code(),
                            });
                        }
                    }
                }
            }
        }
        Ok(state)
    }

    pub fn digest(&self) -> Result<WireDigest, ObligationStoreError> {
        let bytes = to_jcs_bytes(self, wire_budget())
            .map_err(|e| ObligationStoreError::Codec(e.to_string()))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"fquarry.obligation-store-state.v1\0");
        hasher.update(&bytes);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|e| ObligationStoreError::Codec(e.to_string()))
    }
}

/// Durable receipt returned by `commit_obligation_release` through the fenced `CellWriter`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationReleaseCommit {
    pub append: CommittedAppend,
    pub outcome: Result<PackEvaluationOutcome, PackError>,
}

/// Durably upsert an `ObligationCase` into the fenced company cell.
pub fn commit_upsert_case(
    writer: &mut CellWriter,
    expected: Option<&JournalTip>,
    occurrence: &str,
    case: ObligationCase,
) -> Result<CommittedAppend, ObligationStoreError> {
    case.validate()?;
    let eff = format!("obl-case:{}", case.case_id.as_str());
    let trans = format!("upsert:{occurrence}");
    let req = encode_request(
        occurrence,
        &eff,
        &trans,
        EffectPhase::Reserved,
        ObligationLedgerCommand::UpsertCase(Box::new(case)),
    )?;
    writer
        .commit_guarded(
            expected,
            &req,
            |_, _| Ok(()),
            |_, _| Ok(FrameDisposition::Committed),
        )
        .map_err(Into::into)
}

/// Durably append a known-at correction / amendment / review entry (`INV-OBL-2`).
pub fn commit_append_history(
    writer: &mut CellWriter,
    expected: Option<&JournalTip>,
    occurrence: &str,
    case_id: ObligationCaseRef,
    next_lifecycle: Option<ObligationLifecycleState>,
    entry: AssessmentHistoryEntry,
) -> Result<CommittedAppend, ObligationStoreError> {
    entry.validate()?;
    let eff = format!("obl-case:{}", case_id.as_str());
    let trans = format!("history:{occurrence}");
    let req = encode_request(
        occurrence,
        &eff,
        &trans,
        EffectPhase::Settled,
        ObligationLedgerCommand::AppendHistory {
            case_id: case_id.clone(),
            next_lifecycle,
            entry: entry.clone(),
        },
    )?;
    writer
        .commit_guarded(
            expected,
            &req,
            |_, _| Ok(()),
            move |journal, _| {
                let state = ObligationStoreState::replay(journal)
                    .map_err(|_| CellError::Storage(CasError::Integrity("obligation replay error")))?;
                let Some(existing) = state.cases.get(&case_id) else {
                    return Ok(FrameDisposition::Refused);
                };
                if let Some(next_lc) = next_lifecycle
                    && !existing.assessment.lifecycle.can_transition_to(next_lc)
                {
                    return Ok(FrameDisposition::Refused);
                }
                Ok(FrameDisposition::Committed)
            },
        )
        .map_err(Into::into)
}

/// Durably freeze an affected pack under `KILL-AUTH-3` on any false release.
pub fn commit_kill_auth_3_freeze(
    writer: &mut CellWriter,
    expected: Option<&JournalTip>,
    occurrence: &str,
    family: PackFamily,
    case_id: ObligationCaseRef,
    held_output_refs: Vec<String>,
) -> Result<CommittedAppend, ObligationStoreError> {
    let eff = format!("kill-auth-3:{family:?}");
    let trans = format!("freeze:{occurrence}");
    let req = encode_request(
        occurrence,
        &eff,
        &trans,
        EffectPhase::Settled,
        ObligationLedgerCommand::RecordKillAuth3Freeze {
            family,
            case_id,
            held_output_refs,
        },
    )?;
    writer
        .commit_guarded(
            expected,
            &req,
            |_, _| Ok(()),
            |_, _| Ok(FrameDisposition::Committed),
        )
        .map_err(Into::into)
}

/// Durably reopen a frozen pack under `KILL-AUTH-3` only when the full reopen proof holds.
pub fn commit_kill_auth_3_reopen(
    writer: &mut CellWriter,
    expected: Option<&JournalTip>,
    occurrence: &str,
    family: PackFamily,
    proof: PackReopenProof,
) -> Result<CommittedAppend, ObligationStoreError> {
    let eff = format!("kill-auth-3:{family:?}");
    let trans = format!("reopen:{occurrence}");
    let req = encode_request(
        occurrence,
        &eff,
        &trans,
        EffectPhase::Settled,
        ObligationLedgerCommand::ReopenKillAuth3Pack {
            family,
            proof: proof.clone(),
        },
    )?;
    writer
        .commit_guarded(
            expected,
            &req,
            |_, _| Ok(()),
            move |journal, _| {
                let mut state = ObligationStoreState::replay(journal)
                    .map_err(|_| CellError::Storage(CasError::Integrity("obligation replay error")))?;
                if state.kill_state.attempt_reopen(family, &proof).is_ok() {
                    Ok(FrameDisposition::Committed)
                } else {
                    Ok(FrameDisposition::Refused)
                }
            },
        )
        .map_err(Into::into)
}

/// Run a release request through the normal §33 release reducer under the exclusive cell fence!
/// Replays current obligation cases and `KILL-AUTH-3` state at the exact committed prefix:
/// - Clear -> publishes `FrameDisposition::Committed`
/// - Held (`FQUARRY-REF-305`) or refused (`301`/`309`/`454`) -> publishes `FrameDisposition::Refused`
pub fn commit_obligation_release(
    writer: &mut CellWriter,
    expected: Option<&JournalTip>,
    occurrence: &str,
    effect: &str,
    request: ReleaseEvaluationRequest,
) -> Result<ObligationReleaseCommit, ObligationStoreError> {
    let trans = format!("release:{occurrence}");
    let wire_req = encode_request(
        occurrence,
        effect,
        &trans,
        EffectPhase::Released,
        ObligationLedgerCommand::EvaluateRelease(Box::new(request.clone())),
    )?;

    let captured: RefCell<Option<Result<PackEvaluationOutcome, PackError>>> = RefCell::new(None);
    let occ_for_retry = wire_req.identity().occurrence.clone();
    let append = writer.commit_guarded(
        expected,
        &wire_req,
        |journal, _| {
            if journal.effect_index().lookup(&occ_for_retry).is_some() {
                let state = ObligationStoreState::replay(journal)
                    .map_err(|_| CellError::Storage(CasError::Integrity("obligation replay error")))?;
                if let Some(rcpt) = state
                    .release_receipts
                    .into_iter()
                    .find(|r| r.occurrence == occ_for_retry)
                {
                    let prior = match rcpt.outcome {
                        Some(out) => Ok(out),
                        None => {
                            let msg = rcpt
                                .refusal_reason
                                .unwrap_or_else(|| "replayed obligation refusal".into());
                            let code = rcpt.refusal_code.as_deref();
                            match code.and_then(RefusalCode::from_code_str) {
                                Some(RefusalCode::Ref301) => Err(PackError::WorldEffectDenied(msg)),
                                Some(RefusalCode::Ref309) => {
                                    Err(PackError::SourceCutUnavailable(msg))
                                }
                                Some(RefusalCode::Ref454) => {
                                    Err(PackError::LegalConstraintPricedAway(msg))
                                }
                                Some(RefusalCode::Ref491) => Err(PackError::InvalidPack(msg)),
                                Some(RefusalCode::Ref104) => {
                                    Err(PackError::Overflow("obligation arithmetic overflow"))
                                }
                                _ => Err(PackError::ObligationEvidenceRequired {
                                    case: None,
                                    reason: msg,
                                }),
                            }
                        }
                    };
                    *captured.borrow_mut() = Some(prior);
                }
            }
            Ok(())
        },
        |journal, _| {
            let state = ObligationStoreState::replay(journal)
                .map_err(|_| CellError::Storage(CasError::Integrity("obligation replay error")))?;
            let cases_vec: Vec<ObligationCase> = state.cases.values().cloned().collect();
            let eval = evaluate_obligation_pack(&cases_vec, &request, &state.kill_state);
            let disp = match &eval {
                Ok(out) if out.released => FrameDisposition::Committed,
                Ok(_) | Err(_) => FrameDisposition::Refused,
            };
            *captured.borrow_mut() = Some(eval);
            Ok(disp)
        },
    )?;

    let outcome = captured.into_inner().ok_or_else(|| {
        ObligationStoreError::Codec("missing obligation outcome after commit".into())
    })?;
    Ok(ObligationReleaseCommit { append, outcome })
}
