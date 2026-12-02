//! Independent §40.3 JSONL step-log hash-chain and roster-coverage verifier
//! (`gates::steplog_verify`, ADR-VERIFY-05, ADR-VERIFY-06, INV-VERIFY-2).
//!
//! Implementation independence rule (BD-013 AC 10, BD-017 DESIGN):
//! This module implements its own §40.3 `StepRecord` decoding, BLAKE3 genesis/link
//! recomputation, and roster-coverage validation and NEVER imports or calls
//! `fquarry_wire::steplog::*` (specifically NEVER links `check_log`).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{ExitCode, is_valid_refusal_code};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::{WireDigest, WireError, WireErrorKind, WorldRef};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gates::bundle::{OutputDigest, VERIFY_BUDGET};
use crate::known_answers::blake3_wire_digest;

/// Canonical schema identifier for a declared §40.3 step roster.
pub const VERIFIER_STEP_ROSTER_SCHEMA_V1: &str = "fquarry.step_roster.v1";

/// Canonical schema identifier for the `seq = 0` step-log genesis preimage.
pub const VERIFIER_STEPLOG_GENESIS_SCHEMA_V1: &str = "fquarry.steplog.genesis.v1";

/// One step declaration inside `VerifierStepRoster` (wire-compatible with BD-017 JSON).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifierDeclaredStep {
    pub step: String,
    #[serde(default)]
    pub world: Option<WorldRef>,
    #[serde(default)]
    pub required_detail_fields: Vec<String>,
}

/// Ordered declared step roster independently stored in the verifier trust root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifierStepRoster {
    pub schema: String,
    pub roster_id: String,
    pub steps: Vec<VerifierDeclaredStep>,
}

impl VerifierStepRoster {
    /// Construct and validate a verifier-owned step roster.
    pub fn new(
        roster_id: impl Into<String>,
        steps: Vec<VerifierDeclaredStep>,
    ) -> Result<Self, WireError> {
        let roster = Self {
            schema: VERIFIER_STEP_ROSTER_SCHEMA_V1.to_string(),
            roster_id: roster_id.into(),
            steps,
        };
        roster.validate()?;
        Ok(roster)
    }

    /// Validate schema, non-empty roster_id, non-empty unique steps.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema != VERIFIER_STEP_ROSTER_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported step roster schema `{}`; expected `{VERIFIER_STEP_ROSTER_SCHEMA_V1}`",
                    self.schema
                ),
            ));
        }
        if self.roster_id.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "VerifierStepRoster.roster_id must be non-empty",
            ));
        }
        if self.steps.is_empty() {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "VerifierStepRoster.steps must be non-empty",
            ));
        }
        let mut seen = BTreeSet::new();
        for s in &self.steps {
            if s.step.trim().is_empty() {
                return Err(WireError::new(
                    WireErrorKind::InvalidPayloadHeader,
                    "declared step name must be non-empty",
                ));
            }
            if !seen.insert(s.step.as_str()) {
                return Err(WireError::new(
                    WireErrorKind::DuplicateKey,
                    format!("duplicate step `{}` in VerifierStepRoster", s.step),
                ));
            }
        }
        Ok(())
    }
}

/// Expected per-step roster entry bound in `StageRegistration.expected_steps` (includes expected cut).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpectedStep {
    pub step: String,
    pub expected_cut: String,
    #[serde(default)]
    pub expected_world: Option<WorldRef>,
    /// Expected step exit code; defaults to `ExitCode::Ok` (`0`) when omitted.
    #[serde(default)]
    pub expected_exit_code: Option<ExitCode>,
}

/// Independent verifier-owned §40.3 JSONL `StepRecord` schema (10 §40.3 fields + `seq` + `prev`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifierStepRecord {
    pub run_id: String,
    pub step: String,
    pub world: WorldRef,
    pub command: String,
    pub argv_digest: WireDigest,
    pub exit_code: ExitCode,
    pub refusal_code: Option<String>,
    pub duration_ms: ExactU128,
    pub output_digests: BTreeMap<String, WireDigest>,
    pub detail: BTreeMap<String, Value>,
    pub seq: ExactU128,
    pub prev: WireDigest,
}

impl VerifierStepRecord {
    /// Extract the declared build/evidence cut bound in `detail["cut"]`, if present as a string.
    pub fn cut(&self) -> Option<&str> {
        self.detail.get("cut").and_then(Value::as_str)
    }

    /// Encode this record to canonical RFC 8785 JCS UTF-8 bytes.
    pub fn canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        to_jcs_bytes(self, budget)
    }
}

/// Typed classification of a step-log or roster-coverage failure (INV-VERIFY-2, ADR-VERIFY-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepLogFailureKind {
    EmptyLog,
    OmittedStep,
    ReorderedStep,
    DuplicateStep,
    ExtraStep,
    WrongCut,
    WrongWorld,
    StepFailed,
    SequenceGap,
    SequenceReorder,
    SequenceDuplicate,
    BrokenHashLink,
    InconsistentRunId,
    MissingRequiredDetail,
    MalformedRecord,
    /// A step's logged `output_digests[name]` differs from the bundle's declared output `name`.
    OutputDigestMismatch,
}

/// Concrete first failing step discovered during independent step-log and roster verification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepLogFailure {
    pub kind: StepLogFailureKind,
    pub first_failure_index: usize,
    pub first_failure_step: String,
    pub detail: String,
}

/// Independently compute BLAKE3-256 over the canonical JCS bytes of `roster`.
pub fn compute_roster_digest(
    roster: &VerifierStepRoster,
    budget: DecodeBudget,
) -> Result<WireDigest, WireError> {
    roster.validate()?;
    let jcs = to_jcs_bytes(roster, budget)?;
    Ok(blake3_wire_digest(&jcs))
}

/// Independently compute the `seq = 0` genesis `prev` digest over `run_id` and `roster_digest`.
pub fn compute_genesis_prev(
    run_id: &str,
    roster_digest: &WireDigest,
    budget: DecodeBudget,
) -> Result<WireDigest, WireError> {
    if run_id.trim().is_empty() {
        return Err(WireError::new(
            WireErrorKind::InvalidPayloadHeader,
            "run_id must be non-empty for genesis prev calculation",
        ));
    }
    #[derive(Serialize)]
    struct GenesisObj<'a> {
        roster_digest: &'a str,
        run_id: &'a str,
        schema: &'static str,
    }
    let jcs = to_jcs_bytes(
        &GenesisObj {
            roster_digest: roster_digest.as_str(),
            run_id,
            schema: VERIFIER_STEPLOG_GENESIS_SCHEMA_V1,
        },
        budget,
    )?;
    Ok(blake3_wire_digest(&jcs))
}

/// Independently compute the step-log hash-chain head: BLAKE3-256 over the canonical JCS bytes
/// of the final record (the `prev` a further record would carry). Refuses an empty log.
pub fn compute_step_log_head(
    steps: &[VerifierStepRecord],
    budget: DecodeBudget,
) -> Result<WireDigest, WireError> {
    let Some(last) = steps.last() else {
        return Err(WireError::new(
            WireErrorKind::InvalidPayloadHeader,
            "step log is empty; no hash-chain head exists",
        ));
    };
    Ok(blake3_wire_digest(&last.canonical_jcs_bytes(budget)?))
}

/// Require every output digest a step logged under a name the bundle also declares to equal the
/// bundle's digest for that name (B2): the step log must describe the run whose outputs the
/// bundle carries. Logged names the bundle does not declare are intermediate outputs and are not
/// compared. Per-step `argv_digest` is deliberately NOT compared with `VerifyBundle.argv`: it
/// commits to that step's own command argv (ADR-VERIFY-05), whereas `VerifyBundle.argv` is the
/// typed argv of the verifier's registered rerun entry point, and no rule maps one onto the other;
/// both are covered by the coverage witness's `bundle_content_digest` instead.
pub fn verify_step_outputs_match_bundle(
    steps: &[VerifierStepRecord],
    outputs: &[OutputDigest],
) -> Result<(), StepLogFailure> {
    for (idx, rec) in steps.iter().enumerate() {
        for (name, logged) in &rec.output_digests {
            if let Some(declared) = outputs.iter().find(|o| &o.name == name)
                && &declared.digest != logged
            {
                return Err(StepLogFailure {
                    kind: StepLogFailureKind::OutputDigestMismatch,
                    first_failure_index: idx,
                    first_failure_step: rec.step.clone(),
                    detail: format!(
                        "step `{}` logged output `{name}` digest {logged}, but the bundle declares {}",
                        rec.step, declared.digest
                    ),
                });
            }
        }
    }
    Ok(())
}

/// Strictly parse newline-delimited JSONL step records into `Vec<VerifierStepRecord>`.
pub fn parse_jsonl_records(
    jsonl: &str,
    budget: DecodeBudget,
) -> Result<Vec<VerifierStepRecord>, StepLogFailure> {
    let mut records = Vec::new();
    for (idx, line) in jsonl.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::MalformedRecord,
                first_failure_index: idx,
                first_failure_step: format!("line:{idx}"),
                detail: format!("blank line at JSONL line {idx} is disallowed"),
            });
        }
        if !trimmed.starts_with('{') {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::MalformedRecord,
                first_failure_index: idx,
                first_failure_step: format!("line:{idx}"),
                detail: format!("JSONL line {idx} must be a JSON object"),
            });
        }
        let (rec, _jcs): (VerifierStepRecord, Vec<u8>) =
            from_strict_json(trimmed.as_bytes(), budget).map_err(|e| StepLogFailure {
                kind: StepLogFailureKind::MalformedRecord,
                first_failure_index: idx,
                first_failure_step: format!("line:{idx}"),
                detail: format!("malformed step record at line {idx}: {e}"),
            })?;
        records.push(rec);
    }
    Ok(records)
}

/// Independently verify `steps` against the verifier's own `roster` and `expected_steps`.
///
/// Checks in strict order from position `0` (INV-VERIFY-2, ADR-VERIFY-05):
/// 1. Non-empty step list (`EmptyLog` at index `0`); consistent non-empty `run_id`.
/// 2. At each position `i`:
///    - Roster match against `expected_steps[i]`: detects `DuplicateStep`, `ExtraStep`,
///      `OmittedStep`, `ReorderedStep`, `WrongCut`, and `WrongWorld` (checking both
///      `expected_steps[i].expected_world` and `roster.steps[i].world`).
///    - Record integrity: non-empty `command`, valid `refusal_code` (`FQUARRY-REF-nnn` and
///      absent on exit 0), and expected step `exit_code` (defaults to `ExitCode::Ok`).
///    - Required detail fields declared in `roster.steps[i]`.
///    - Monotonic contiguous `seq == i` (distinguishing `SequenceDuplicate`, `SequenceReorder`,
///      and `SequenceGap`).
///    - BLAKE3-256 `prev` hash-chain link (`seq == 0` -> `compute_genesis_prev`, `seq == i` ->
///      `BLAKE3(JCS(steps[i - 1]))`).
/// 3. Tail length check: missing trailing steps -> `OmittedStep` at `steps.len()`;
///    extra trailing steps -> `DuplicateStep` or `ExtraStep` at `expected_steps.len()`.
pub fn verify_step_log_and_roster(
    steps: &[VerifierStepRecord],
    roster: &VerifierStepRoster,
    expected_steps: &[ExpectedStep],
    check_hash_chain: bool,
) -> Result<(), StepLogFailure> {
    if expected_steps.is_empty() {
        return Err(StepLogFailure {
            kind: StepLogFailureKind::MalformedRecord,
            first_failure_index: 0,
            first_failure_step: "<empty_roster>".to_string(),
            detail: "trust root expected_steps cannot be empty".to_string(),
        });
    }
    if steps.is_empty() {
        return Err(StepLogFailure {
            kind: StepLogFailureKind::EmptyLog,
            first_failure_index: 0,
            first_failure_step: expected_steps[0].step.clone(),
            detail: format!(
                "step log is empty; first expected step `{}` is missing",
                expected_steps[0].step
            ),
        });
    }

    let expected_name_set: BTreeSet<&str> =
        expected_steps.iter().map(|s| s.step.as_str()).collect();
    let submitted_name_set: BTreeSet<&str> = steps.iter().map(|s| s.step.as_str()).collect();
    let mut seen_steps: BTreeSet<&str> = BTreeSet::new();
    let mut seen_seqs: BTreeSet<u128> = BTreeSet::new();

    let run_id = steps[0].run_id.as_str();
    if run_id.trim().is_empty() {
        return Err(StepLogFailure {
            kind: StepLogFailureKind::InconsistentRunId,
            first_failure_index: 0,
            first_failure_step: steps[0].step.clone(),
            detail: "step record 0 has empty run_id".to_string(),
        });
    }

    let roster_digest = if check_hash_chain {
        Some(
            compute_roster_digest(roster, VERIFY_BUDGET).map_err(|e| StepLogFailure {
                kind: StepLogFailureKind::MalformedRecord,
                first_failure_index: 0,
                first_failure_step: expected_steps[0].step.clone(),
                detail: format!("invalid trust-root step roster: {e}"),
            })?,
        )
    } else {
        None
    };

    let mut expected_prev: Option<WireDigest> = if let Some(ref rd) = roster_digest {
        Some(
            compute_genesis_prev(run_id, rd, VERIFY_BUDGET).map_err(|e| StepLogFailure {
                kind: StepLogFailureKind::MalformedRecord,
                first_failure_index: 0,
                first_failure_step: steps[0].step.clone(),
                detail: format!("failed computing genesis prev: {e}"),
            })?,
        )
    } else {
        None
    };

    let min_len = steps.len().min(expected_steps.len());
    for i in 0..min_len {
        let rec = &steps[i];
        let exp = &expected_steps[i];

        if rec.run_id != run_id {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::InconsistentRunId,
                first_failure_index: i,
                first_failure_step: rec.step.clone(),
                detail: format!(
                    "step `{}` at index {i} has run_id `{}` != `{run_id}`",
                    rec.step, rec.run_id
                ),
            });
        }

        // 1. Check step identity at position `i`.
        if rec.step != exp.step {
            let (kind, failing_step, detail) = if seen_steps.contains(rec.step.as_str()) {
                (
                    StepLogFailureKind::DuplicateStep,
                    rec.step.clone(),
                    format!(
                        "duplicate step `{}` at index {i} (expected `{}`)",
                        rec.step, exp.step
                    ),
                )
            } else if !expected_name_set.contains(rec.step.as_str()) {
                (
                    StepLogFailureKind::ExtraStep,
                    rec.step.clone(),
                    format!(
                        "undeclared extra step `{}` at index {i} (expected `{}`)",
                        rec.step, exp.step
                    ),
                )
            } else if !submitted_name_set.contains(exp.step.as_str()) {
                (
                    StepLogFailureKind::OmittedStep,
                    exp.step.clone(),
                    format!(
                        "required step `{}` omitted at index {i} (got `{}`)",
                        exp.step, rec.step
                    ),
                )
            } else {
                (
                    StepLogFailureKind::ReorderedStep,
                    exp.step.clone(),
                    format!(
                        "reordered step at index {i}: expected `{}`, got `{}`",
                        exp.step, rec.step
                    ),
                )
            };
            return Err(StepLogFailure {
                kind,
                first_failure_index: i,
                first_failure_step: failing_step,
                detail,
            });
        }
        seen_steps.insert(rec.step.as_str());

        // 2. Check cut binding at position `i` (INV-VERIFY-2 wrong-cut detection).
        if !exp.expected_cut.is_empty() {
            match rec.cut() {
                Some(actual_cut) if actual_cut == exp.expected_cut => {}
                actual => {
                    return Err(StepLogFailure {
                        kind: StepLogFailureKind::WrongCut,
                        first_failure_index: i,
                        first_failure_step: exp.step.clone(),
                        detail: format!(
                            "wrong cut at index {i} step `{}`: expected `{}`, got `{:?}`",
                            exp.step, exp.expected_cut, actual
                        ),
                    });
                }
            }
        }

        // 3. Check expected world binding from both `expected_steps[i]` and `roster.steps[i]`.
        if let Some(exp_world) = exp.expected_world
            && rec.world != exp_world
        {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::WrongWorld,
                first_failure_index: i,
                first_failure_step: exp.step.clone(),
                detail: format!(
                    "wrong world at index {i} step `{}`: expected `{}`, got `{}`",
                    exp.step, exp_world, rec.world
                ),
            });
        }
        if let Some(roster_world) = roster.steps.get(i).and_then(|d| d.world)
            && rec.world != roster_world
        {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::WrongWorld,
                first_failure_index: i,
                first_failure_step: exp.step.clone(),
                detail: format!(
                    "wrong world at index {i} step `{}`: roster requires `{}`, got `{}`",
                    exp.step, roster_world, rec.world
                ),
            });
        }

        // 4. Validate §40.3 record semantics: non-empty command, valid refusal_code, expected exit_code.
        if rec.command.trim().is_empty() {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::MalformedRecord,
                first_failure_index: i,
                first_failure_step: exp.step.clone(),
                detail: format!("step `{}` at index {i} has empty command", exp.step),
            });
        }
        if let Some(ref code) = rec.refusal_code {
            if !is_valid_refusal_code(code) {
                return Err(StepLogFailure {
                    kind: StepLogFailureKind::MalformedRecord,
                    first_failure_index: i,
                    first_failure_step: exp.step.clone(),
                    detail: format!(
                        "step `{}` at index {i} carries invalid refusal_code `{code}`",
                        exp.step
                    ),
                });
            }
            if rec.exit_code == ExitCode::Ok {
                return Err(StepLogFailure {
                    kind: StepLogFailureKind::MalformedRecord,
                    first_failure_index: i,
                    first_failure_step: exp.step.clone(),
                    detail: format!(
                        "step `{}` at index {i} carries refusal_code `{code}` with exit_code 0",
                        exp.step
                    ),
                });
            }
        }
        let expected_exit = exp.expected_exit_code.unwrap_or(ExitCode::Ok);
        if rec.exit_code != expected_exit {
            return Err(StepLogFailure {
                kind: StepLogFailureKind::StepFailed,
                first_failure_index: i,
                first_failure_step: exp.step.clone(),
                detail: format!(
                    "step `{}` at index {i} exited with {} (expected {})",
                    exp.step, rec.exit_code, expected_exit
                ),
            });
        }

        // 5. Check required detail fields from the verifier roster if present.
        if let Some(decl) = roster.steps.get(i) {
            for req_field in &decl.required_detail_fields {
                if !rec.detail.contains_key(req_field) {
                    return Err(StepLogFailure {
                        kind: StepLogFailureKind::MissingRequiredDetail,
                        first_failure_index: i,
                        first_failure_step: exp.step.clone(),
                        detail: format!(
                            "step `{}` at index {i} missing required detail field `{req_field}`",
                            exp.step
                        ),
                    });
                }
            }
        }

        // 6. Check BD-017 sequence contiguity (`seq == i`).
        let expected_seq = i as u128;
        let actual_seq = rec.seq.value();
        if actual_seq != expected_seq {
            let kind = if seen_seqs.contains(&actual_seq) {
                StepLogFailureKind::SequenceDuplicate
            } else if actual_seq < expected_seq {
                StepLogFailureKind::SequenceReorder
            } else {
                let has_later_expected =
                    steps[i + 1..].iter().any(|s| s.seq.value() == expected_seq);
                if has_later_expected {
                    StepLogFailureKind::SequenceReorder
                } else {
                    StepLogFailureKind::SequenceGap
                }
            };
            return Err(StepLogFailure {
                kind,
                first_failure_index: i,
                first_failure_step: rec.step.clone(),
                detail: format!(
                    "step-log sequence defect at index {i} (`{}`): expected seq {expected_seq}, got {actual_seq}",
                    rec.step
                ),
            });
        }
        seen_seqs.insert(actual_seq);

        // 7. Check BLAKE3-256 hash-chain link (`prev`).
        if let Some(ref exp_prev) = expected_prev {
            if &rec.prev != exp_prev {
                return Err(StepLogFailure {
                    kind: StepLogFailureKind::BrokenHashLink,
                    first_failure_index: i,
                    first_failure_step: rec.step.clone(),
                    detail: format!(
                        "broken step-log prev hash link at index {i} (`{}`): expected {exp_prev}, got {}",
                        rec.step, rec.prev
                    ),
                });
            }
            let rec_jcs = rec
                .canonical_jcs_bytes(VERIFY_BUDGET)
                .map_err(|e| StepLogFailure {
                    kind: StepLogFailureKind::MalformedRecord,
                    first_failure_index: i,
                    first_failure_step: rec.step.clone(),
                    detail: format!("failed canonicalizing step record {i}: {e}"),
                })?;
            expected_prev = Some(blake3_wire_digest(&rec_jcs));
        }
    }

    // 8. Trailing omission or extra/duplicate step check.
    if steps.len() < expected_steps.len() {
        let missing = &expected_steps[steps.len()];
        return Err(StepLogFailure {
            kind: StepLogFailureKind::OmittedStep,
            first_failure_index: steps.len(),
            first_failure_step: missing.step.clone(),
            detail: format!(
                "step log truncated at index {}: required step `{}` omitted",
                steps.len(),
                missing.step
            ),
        });
    }
    if steps.len() > expected_steps.len() {
        let extra = &steps[expected_steps.len()];
        let kind = if seen_steps.contains(extra.step.as_str()) {
            StepLogFailureKind::DuplicateStep
        } else {
            StepLogFailureKind::ExtraStep
        };
        return Err(StepLogFailure {
            kind,
            first_failure_index: expected_steps.len(),
            first_failure_step: extra.step.clone(),
            detail: format!(
                "unexpected trailing step `{}` at index {} (roster has {} steps)",
                extra.step,
                expected_steps.len(),
                expected_steps.len()
            ),
        });
    }

    Ok(())
}
