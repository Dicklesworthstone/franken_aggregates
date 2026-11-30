//! Hash-linked e2e step-log library (`fquarry-wire::steplog`, WP-02 / BD-017, plan §40.3, §47).
//!
//! Writes one envelope-conformant RFC 8785 JCS JSONL record per e2e step with:
//! - Exact §40.3 bootstrap snake_case field names (`run_id`, `step`, `world`, `command`,
//!   `argv_digest`, `exit_code`, `refusal_code`, `duration_ms`, `output_digests`, `detail`),
//! - Plus contiguous sequence number `seq` (canonical base-10 decimal string from `"0"`)
//!   and BLAKE3-256 hash link `prev` over the previous record's RFC 8785 JCS UTF-8 bytes.
//! - Record `seq = 0` links to the genesis digest over `run_id` and the declared step roster's
//!   canonical JCS digest.
//!
//! Independence rule (ADR-VERIFY-06, §40.3):
//! - `check_log` is an offline producer/diagnostic checker ONLY.
//! - `fquarry-verify` (BD-013) implements its own independent step-log verification against
//!   its own verifier-owned step roster and NEVER links `check_log`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::Write;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::canonical::{
    DecodeBudget, StrictJsonValue, from_strict_json, parse_strict_json, to_jcs_bytes,
};
use crate::envelope::{ExitCode, is_valid_refusal_code};
use crate::exact::ExactU128;
use crate::{FQUARRY_REF_491, WireDigest, WireError, WireErrorKind, WorldRef};

/// Canonical schema identifier for a declared step roster (`StepRoster`, BD-017).
pub const STEP_ROSTER_SCHEMA_V1: &str = "fquarry.step_roster.v1";

/// Canonical schema identifier for the `seq = 0` genesis preimage (`genesis_prev_bytes`).
pub const STEPLOG_GENESIS_SCHEMA_V1: &str = "fquarry.steplog.genesis.v1";

/// Exit code emitted by the offline checker CLI on any `LogDefect` (§12.4, §40.3).
pub const STEPLOG_DEFECT_EXIT: u8 = 8;

/// Exact 10 snake_case field names established by BD-001.01 bootstrap smoke logs (§40.3).
pub const STEPLOG_BOOTSTRAP_FIELDS: [&str; 10] = [
    "argv_digest",
    "command",
    "detail",
    "duration_ms",
    "exit_code",
    "output_digests",
    "refusal_code",
    "run_id",
    "step",
    "world",
];

/// Exact 12 snake_case field names of a BD-017 `StepRecord` (the 10 bootstrap fields + `prev`, `seq`).
pub const STEPLOG_RECORD_FIELDS: [&str; 12] = [
    "argv_digest",
    "command",
    "detail",
    "duration_ms",
    "exit_code",
    "output_digests",
    "prev",
    "refusal_code",
    "run_id",
    "seq",
    "step",
    "world",
];

/// Compute the canonical 64-lowercase-hex BLAKE3-256 `WireDigest` over `bytes`.
pub fn blake3_digest(bytes: &[u8]) -> WireDigest {
    let hex = blake3::hash(bytes).to_hex().to_string();
    WireDigest::parse_hex(&hex).expect("blake3::Hash::to_hex always emits 64 lowercase hex chars")
}

/// One step entry in a preregistered e2e step roster (ADR-VERIFY-01, §40.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredStep {
    pub step: String,
    #[serde(default)]
    pub world: Option<WorldRef>,
    #[serde(default)]
    pub required_detail_fields: Vec<String>,
}

impl DeclaredStep {
    /// Construct a declared step with no optional world or required-detail constraints.
    pub fn named(step: impl Into<String>) -> Self {
        Self {
            step: step.into(),
            world: None,
            required_detail_fields: Vec::new(),
        }
    }

    /// Validate that the step name and every declared detail field name are non-empty.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.step.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "DeclaredStep.step must be non-empty",
            ));
        }
        let mut seen_fields = BTreeSet::new();
        for field in &self.required_detail_fields {
            if field.trim().is_empty() {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "DeclaredStep `{}` contains an empty required_detail_fields entry",
                        self.step
                    ),
                ));
            }
            if !seen_fields.insert(field.as_str()) {
                return Err(WireError::new(
                    WireErrorKind::DuplicateKey,
                    format!(
                        "DeclaredStep `{}` lists duplicate required_detail_fields entry `{field}`",
                        self.step
                    ),
                ));
            }
        }
        Ok(())
    }
}

/// Preregistered ordered step roster governing one e2e script run (§40.3, INV-VERIFY-2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRoster {
    pub schema: String,
    pub roster_id: String,
    pub steps: Vec<DeclaredStep>,
}

impl StepRoster {
    /// Construct and validate a `StepRoster` with `schema = "fquarry.step_roster.v1"`.
    pub fn new(roster_id: impl Into<String>, steps: Vec<DeclaredStep>) -> Result<Self, WireError> {
        let roster = Self {
            schema: STEP_ROSTER_SCHEMA_V1.to_string(),
            roster_id: roster_id.into(),
            steps,
        };
        roster.validate()?;
        Ok(roster)
    }

    /// Convenience constructor from an ordered list of step names.
    pub fn from_step_names<I, S>(roster_id: impl Into<String>, names: I) -> Result<Self, WireError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let steps = names.into_iter().map(DeclaredStep::named).collect();
        Self::new(roster_id, steps)
    }

    /// Validate schema version, non-empty roster ID, non-empty steps, and unique step names.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema != STEP_ROSTER_SCHEMA_V1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "unsupported StepRoster schema `{}`; expected `{STEP_ROSTER_SCHEMA_V1}`",
                    self.schema
                ),
            ));
        }
        if self.roster_id.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "StepRoster.roster_id must be non-empty",
            ));
        }
        if self.steps.is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "StepRoster.steps must contain at least one declared step",
            ));
        }
        let mut seen = BTreeSet::new();
        for step in &self.steps {
            step.validate()?;
            if !seen.insert(step.step.as_str()) {
                return Err(WireError::new(
                    WireErrorKind::DuplicateKey,
                    format!(
                        "StepRoster `{}` declares duplicate step name `{}`",
                        self.roster_id, step.step
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Encode this validated roster to canonical RFC 8785 JCS UTF-8 bytes.
    pub fn canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, budget)
    }

    /// Compute the BLAKE3-256 digest of this roster's canonical RFC 8785 JCS UTF-8 bytes.
    pub fn roster_digest(&self, budget: DecodeBudget) -> Result<WireDigest, WireError> {
        let jcs = self.canonical_jcs_bytes(budget)?;
        Ok(blake3_digest(&jcs))
    }

    /// Strictly decode and validate a `StepRoster` from UTF-8 JSON bytes under `budget`.
    pub fn from_strict_json(raw: &[u8], budget: DecodeBudget) -> Result<Self, WireError> {
        let (roster, _): (StepRoster, Vec<u8>) = from_strict_json(raw, budget)?;
        roster.validate()?;
        Ok(roster)
    }
}

#[derive(Serialize)]
struct GenesisPreimage<'a> {
    roster_digest: &'a str,
    run_id: &'a str,
    schema: &'static str,
}

/// Canonical RFC 8785 JCS UTF-8 bytes of the genesis preimage linking `seq = 0` to
/// `run_id` and `roster_digest` (§40.3, BD-017 DESIGN).
pub fn genesis_prev_bytes(
    run_id: &str,
    roster_digest: &WireDigest,
    budget: DecodeBudget,
) -> Result<Vec<u8>, WireError> {
    if run_id.trim().is_empty() {
        return Err(WireError::new(
            WireErrorKind::EnvelopeContractViolation,
            "step log `run_id` must be non-empty",
        ));
    }
    let preimage = GenesisPreimage {
        roster_digest: roster_digest.as_str(),
        run_id,
        schema: STEPLOG_GENESIS_SCHEMA_V1,
    };
    to_jcs_bytes(&preimage, budget)
}

/// BLAKE3-256 genesis `prev` digest for `seq = 0` over `run_id` and `roster_digest`.
pub fn genesis_prev(
    run_id: &str,
    roster_digest: &WireDigest,
    budget: DecodeBudget,
) -> Result<WireDigest, WireError> {
    let bytes = genesis_prev_bytes(run_id, roster_digest, budget)?;
    Ok(blake3_digest(&bytes))
}

/// Caller-supplied per-step record fields before `StepLogWriter` assigns `seq` and `prev`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRecordInput {
    pub step: String,
    pub world: WorldRef,
    pub command: String,
    pub argv_digest: WireDigest,
    pub exit_code: ExitCode,
    pub refusal_code: Option<String>,
    pub duration_ms: ExactU128,
    pub output_digests: BTreeMap<String, WireDigest>,
    pub detail: BTreeMap<String, Value>,
}

/// One hash-linked, envelope-conformant §40.3 JSONL step record (BD-017).
///
/// Top-level JSON field names equal the exact 10 BD-001.01 bootstrap smoke-log fields
/// (`run_id`, `step`, `world`, `command`, `argv_digest`, `exit_code`, `refusal_code`,
/// `duration_ms`, `output_digests`, `detail`) plus `seq` and `prev`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRecord {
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

impl StepRecord {
    /// Validate record-level invariants (non-empty strings, valid refusal code if present).
    pub fn validate(&self) -> Result<(), WireError> {
        if self.run_id.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "StepRecord.run_id must be non-empty",
            ));
        }
        if self.step.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "StepRecord.step must be non-empty",
            ));
        }
        if self.command.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "StepRecord.command must be non-empty",
            ));
        }
        if let Some(ref code) = self.refusal_code
            && !is_valid_refusal_code(code)
        {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!("StepRecord.refusal_code `{code}` is not a valid `FQUARRY-REF-nnn` code"),
            ));
        }
        Ok(())
    }

    /// Encode this validated record to compact RFC 8785 JCS UTF-8 bytes under `budget`.
    pub fn to_canonical_jcs_bytes(&self, budget: DecodeBudget) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, budget)
    }

    /// Compute the BLAKE3-256 digest of this record's canonical RFC 8785 JCS UTF-8 bytes.
    pub fn record_digest(&self, budget: DecodeBudget) -> Result<WireDigest, WireError> {
        let jcs = self.to_canonical_jcs_bytes(budget)?;
        Ok(blake3_digest(&jcs))
    }

    /// Strictly decode a `StepRecord` through BD-003's bounded strict JSON/JCS codec.
    pub fn from_strict_json(
        raw: &[u8],
        budget: DecodeBudget,
    ) -> Result<(Self, Vec<u8>), WireError> {
        let (record, jcs): (StepRecord, Vec<u8>) = from_strict_json(raw, budget)?;
        record.validate()?;
        Ok((record, jcs))
    }
}

/// Streaming hash-linked JSONL writer that assigns contiguous `seq` from `0`,
/// links `prev` over each previous record's RFC 8785 JCS bytes, refuses undeclared
/// or out-of-order steps, and flushes after every record (BD-017 DESIGN).
pub struct StepLogWriter<W: Write> {
    writer: W,
    run_id: String,
    roster: StepRoster,
    roster_digest: WireDigest,
    genesis_digest: WireDigest,
    budget: DecodeBudget,
    next_seq: usize,
    prev: WireDigest,
}

impl<W: Write> StepLogWriter<W> {
    /// Start a new step-log stream at `seq = 0` linked to `genesis_prev(run_id, roster_digest)`.
    pub fn new(
        writer: W,
        run_id: impl Into<String>,
        roster: StepRoster,
        budget: DecodeBudget,
    ) -> Result<Self, WireError> {
        let run_id = run_id.into();
        if run_id.trim().is_empty() {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                "StepLogWriter requires a non-empty run_id",
            ));
        }
        roster.validate()?;
        let roster_digest = roster.roster_digest(budget)?;
        let genesis_digest = genesis_prev(&run_id, &roster_digest, budget)?;
        Ok(Self {
            writer,
            run_id,
            roster,
            roster_digest,
            genesis_digest: genesis_digest.clone(),
            budget,
            next_seq: 0,
            prev: genesis_digest,
        })
    }

    /// Resume appending to an existing partial JSONL log after validating every prior line
    /// against `run_id` and `roster`.
    pub fn resume_from_existing<S: AsRef<str>>(
        writer: W,
        run_id: impl Into<String>,
        roster: StepRoster,
        existing_lines: &[S],
        budget: DecodeBudget,
    ) -> Result<Self, WireError> {
        let mut state = Self::new(writer, run_id, roster, budget)?;
        for (idx, raw_line) in existing_lines.iter().enumerate() {
            let expected_step = state.roster.steps.get(idx).ok_or_else(|| {
                WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "existing log has {idx} or more lines, exceeding roster length {}",
                        state.roster.steps.len()
                    ),
                )
            })?;
            let (rec, jcs) = StepRecord::from_strict_json(raw_line.as_ref().as_bytes(), budget)?;
            if rec.run_id != state.run_id {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "existing record at seq {idx} has run_id `{}` != `{}`",
                        rec.run_id, state.run_id
                    ),
                ));
            }
            if rec.seq.0 != idx as u128 {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "existing record at line {idx} has seq {} != {idx}",
                        rec.seq.0
                    ),
                ));
            }
            if rec.step != expected_step.step {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "existing record at seq {idx} has step `{}` != declared `{}`",
                        rec.step, expected_step.step
                    ),
                ));
            }
            if rec.prev != state.prev {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "existing record at seq {idx} has broken prev link `{}` != expected `{}`",
                        rec.prev, state.prev
                    ),
                ));
            }
            state.prev = blake3_digest(&jcs);
            state.next_seq = idx + 1;
        }
        Ok(state)
    }

    /// Validate, hash-link, emit canonical RFC 8785 JCS JSONL line, and flush immediately.
    ///
    /// Refuses undeclared steps, out-of-order steps, world mismatches, missing required
    /// detail fields, or invalid record payloads with `FQUARRY-REF-491` before writing bytes.
    pub fn write_step(&mut self, input: StepRecordInput) -> Result<StepRecord, WireError> {
        let declared_names: BTreeSet<&str> =
            self.roster.steps.iter().map(|s| s.step.as_str()).collect();
        if !declared_names.contains(input.step.as_str()) {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "undeclared step `{}` refused by roster `{}`",
                    input.step, self.roster.roster_id
                ),
            ));
        }

        let Some(expected) = self.roster.steps.get(self.next_seq) else {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "step `{}` refused: roster `{}` already completed all {} declared steps",
                    input.step,
                    self.roster.roster_id,
                    self.roster.steps.len()
                ),
            ));
        };

        if input.step != expected.step {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "out-of-order step `{}` at seq {}; expected declared step `{}`",
                    input.step, self.next_seq, expected.step
                ),
            ));
        }

        if let Some(required_world) = expected.world
            && input.world != required_world
        {
            return Err(WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!(
                    "step `{}` at seq {} reported world `{}`; roster requires `{}`",
                    input.step, self.next_seq, input.world, required_world
                ),
            ));
        }

        for req_field in &expected.required_detail_fields {
            if !input.detail.contains_key(req_field) {
                return Err(WireError::new(
                    WireErrorKind::EnvelopeContractViolation,
                    format!(
                        "step `{}` at seq {} missing required detail field `{req_field}`",
                        input.step, self.next_seq
                    ),
                ));
            }
        }

        let record = StepRecord {
            run_id: self.run_id.clone(),
            step: input.step,
            world: input.world,
            command: input.command,
            argv_digest: input.argv_digest,
            exit_code: input.exit_code,
            refusal_code: input.refusal_code,
            duration_ms: input.duration_ms,
            output_digests: input.output_digests,
            detail: input.detail,
            seq: ExactU128(self.next_seq as u128),
            prev: self.prev.clone(),
        };

        let jcs = record.to_canonical_jcs_bytes(self.budget)?;
        let digest = blake3_digest(&jcs);

        self.writer.write_all(&jcs).map_err(|e| {
            WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!("failed writing step record at seq {}: {e}", self.next_seq),
            )
        })?;
        self.writer.write_all(b"\n").map_err(|e| {
            WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!("failed writing newline at seq {}: {e}", self.next_seq),
            )
        })?;
        self.writer.flush().map_err(|e| {
            WireError::new(
                WireErrorKind::EnvelopeContractViolation,
                format!("failed flushing step record at seq {}: {e}", self.next_seq),
            )
        })?;

        self.prev = digest;
        self.next_seq += 1;
        Ok(record)
    }

    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    pub fn roster(&self) -> &StepRoster {
        &self.roster
    }

    pub fn roster_digest(&self) -> &WireDigest {
        &self.roster_digest
    }

    pub fn genesis_digest(&self) -> &WireDigest {
        &self.genesis_digest
    }

    pub fn last_digest(&self) -> &WireDigest {
        &self.prev
    }

    pub fn next_seq(&self) -> usize {
        self.next_seq
    }

    pub fn is_complete(&self) -> bool {
        self.next_seq == self.roster.steps.len()
    }

    pub fn into_inner(self) -> W {
        self.writer
    }
}

/// Typed defect taxonomy returned by `check_log` (§40.3, BD-017 DESIGN).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogDefectKind {
    Gap,
    Reorder,
    Duplicate,
    BrokenLink,
    Truncated,
    ExtraStep,
    NonCanonicalEncoding,
}

/// Offline step-log defect with the exact first failing `seq` and exit code `8`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogDefect {
    pub kind: LogDefectKind,
    pub first_failing_seq: ExactU128,
    pub exit_code: u8,
    pub refusal_code: Option<String>,
    pub detail: String,
}

impl LogDefect {
    pub fn new(kind: LogDefectKind, first_failing_seq: u128, detail: impl Into<String>) -> Self {
        let refusal_code = if kind == LogDefectKind::NonCanonicalEncoding {
            Some(FQUARRY_REF_491.to_string())
        } else {
            None
        };
        Self {
            kind,
            first_failing_seq: ExactU128(first_failing_seq),
            exit_code: STEPLOG_DEFECT_EXIT,
            refusal_code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for LogDefect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at seq {} (exit {}): {}",
            self.kind, self.first_failing_seq.0, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for LogDefect {}

/// Summary returned by `check_log` when every declared step is present in order with
/// unbroken BLAKE3-256 JCS hash links.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogSummary {
    pub run_id: String,
    pub roster_id: String,
    pub roster_digest: WireDigest,
    pub genesis_digest: WireDigest,
    pub record_count: ExactU128,
    pub record_digests: Vec<WireDigest>,
    pub tail_digest: WireDigest,
}

/// Offline checker for a BD-017 step log against `declared_roster`.
///
/// Detects and reports the earliest failing `seq` across all seven defect classes:
/// `Gap`, `Reorder`, `Duplicate`, `BrokenLink`, `Truncated`, `ExtraStep`, and
/// `NonCanonicalEncoding`.
///
/// NOTE (ADR-VERIFY-06): `fquarry-verify` (BD-013) MUST NEVER link this checker; it
/// implements its own independent check against its own verifier-owned step roster.
pub fn check_log<S: AsRef<str>>(
    lines: &[S],
    declared_roster: &StepRoster,
    budget: DecodeBudget,
) -> Result<LogSummary, LogDefect> {
    declared_roster.validate().map_err(|e| {
        LogDefect::new(
            LogDefectKind::NonCanonicalEncoding,
            0,
            format!("invalid declared step roster: {e}"),
        )
    })?;
    let roster_digest = declared_roster.roster_digest(budget).map_err(|e| {
        LogDefect::new(
            LogDefectKind::NonCanonicalEncoding,
            0,
            format!("failed canonicalizing declared step roster: {e}"),
        )
    })?;

    if lines.is_empty() {
        return Err(LogDefect::new(
            LogDefectKind::Truncated,
            0,
            format!(
                "empty step log: 0 of {} declared steps present",
                declared_roster.steps.len()
            ),
        ));
    }

    let roster_index: BTreeMap<&str, usize> = declared_roster
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| (s.step.as_str(), i))
        .collect();

    // Phase 1: strictly parse every line via BD-003's canonical decoder so Phase 2 can
    // distinguish a Reorder (expected seq/step appears later) from a true Gap (absent).
    let mut parsed: Vec<Result<(StepRecord, Vec<u8>), String>> = Vec::with_capacity(lines.len());
    let mut present_seqs = BTreeSet::new();
    let mut present_steps = BTreeSet::new();

    for raw in lines {
        let s = raw.as_ref();
        match StepRecord::from_strict_json(s.as_bytes(), budget) {
            Ok((rec, jcs)) => {
                present_seqs.insert(rec.seq.0);
                present_steps.insert(rec.step.clone());
                parsed.push(Ok((rec, jcs)));
            }
            Err(err) => {
                parsed.push(Err(err.to_string()));
            }
        }
    }

    // Phase 2: walk lines in order and report the first failing seq.
    let mut seen_seqs = BTreeSet::new();
    let mut seen_steps = BTreeSet::new();
    let mut run_id: Option<String> = None;
    let mut genesis_digest: Option<WireDigest> = None;
    let mut expected_prev: Option<WireDigest> = None;
    let mut record_digests = Vec::with_capacity(lines.len());

    for (idx, item) in parsed.iter().enumerate() {
        let expected_seq = idx as u128;
        let (rec, jcs) = match item {
            Ok(pair) => pair,
            Err(msg) => {
                return Err(LogDefect::new(
                    LogDefectKind::NonCanonicalEncoding,
                    expected_seq,
                    format!("strict wire decode failed at seq {expected_seq}: {msg}"),
                ));
            }
        };

        // 1. Undeclared step -> ExtraStep.
        let Some(&declared_pos) = roster_index.get(rec.step.as_str()) else {
            return Err(LogDefect::new(
                LogDefectKind::ExtraStep,
                expected_seq,
                format!(
                    "undeclared step `{}` at seq {expected_seq} is not in roster `{}`",
                    rec.step, declared_roster.roster_id
                ),
            ));
        };

        // 2. Already seen seq or step -> Duplicate.
        if seen_seqs.contains(&rec.seq.0) || seen_steps.contains(rec.step.as_str()) {
            return Err(LogDefect::new(
                LogDefectKind::Duplicate,
                expected_seq,
                format!(
                    "duplicate step `{}` (seq {}) encountered at position {expected_seq}",
                    rec.step, rec.seq.0
                ),
            ));
        }

        // 3. Sequence / roster-order mismatch -> Reorder vs Gap.
        if rec.seq.0 != expected_seq || declared_pos as u128 != expected_seq {
            let expected_step_name = declared_roster.steps.get(idx).map(|s| s.step.as_str());

            if rec.seq.0 > expected_seq {
                if present_seqs.contains(&expected_seq) {
                    return Err(LogDefect::new(
                        LogDefectKind::Reorder,
                        expected_seq,
                        format!(
                            "reordered record: found seq {} (`{}`) at position {expected_seq} while seq {expected_seq} appears later",
                            rec.seq.0, rec.step
                        ),
                    ));
                }
                return Err(LogDefect::new(
                    LogDefectKind::Gap,
                    expected_seq,
                    format!(
                        "missing seq {expected_seq}: jumped to seq {} (`{}`)",
                        rec.seq.0, rec.step
                    ),
                ));
            }

            if rec.seq.0 < expected_seq {
                return Err(LogDefect::new(
                    LogDefectKind::Reorder,
                    expected_seq,
                    format!(
                        "out-of-order seq {} (`{}`) at position {expected_seq}",
                        rec.seq.0, rec.step
                    ),
                ));
            }

            // rec.seq.0 == expected_seq, but declared_pos != expected_seq (renumbered swap or skipped step).
            if let Some(exp_name) = expected_step_name {
                if present_steps.contains(exp_name) {
                    return Err(LogDefect::new(
                        LogDefectKind::Reorder,
                        expected_seq,
                        format!(
                            "reordered step at seq {expected_seq}: got `{}` (roster index {declared_pos}), expected `{exp_name}` which appears elsewhere",
                            rec.step
                        ),
                    ));
                }
                return Err(LogDefect::new(
                    LogDefectKind::Gap,
                    expected_seq,
                    format!(
                        "missing declared step `{exp_name}` at seq {expected_seq}; found `{}`",
                        rec.step
                    ),
                ));
            }

            return Err(LogDefect::new(
                LogDefectKind::ExtraStep,
                expected_seq,
                format!(
                    "extra record `{}` at seq {expected_seq} beyond declared roster length {}",
                    rec.step,
                    declared_roster.steps.len()
                ),
            ));
        }

        // 4. Roster world and required_detail_fields constraints.
        let declared = &declared_roster.steps[idx];
        if let Some(req_world) = declared.world
            && rec.world != req_world
        {
            return Err(LogDefect::new(
                LogDefectKind::NonCanonicalEncoding,
                expected_seq,
                format!(
                    "step `{}` at seq {expected_seq} has world `{}`; roster requires `{req_world}`",
                    rec.step, rec.world
                ),
            ));
        }
        for req_field in &declared.required_detail_fields {
            if !rec.detail.contains_key(req_field) {
                return Err(LogDefect::new(
                    LogDefectKind::NonCanonicalEncoding,
                    expected_seq,
                    format!(
                        "step `{}` at seq {expected_seq} missing required detail field `{req_field}`",
                        rec.step
                    ),
                ));
            }
        }

        // 5. Run ID & BLAKE3-256 JCS hash-link verification.
        if idx == 0 {
            let expected_genesis =
                genesis_prev(&rec.run_id, &roster_digest, budget).map_err(|e| {
                    LogDefect::new(
                        LogDefectKind::NonCanonicalEncoding,
                        0,
                        format!("failed computing genesis prev digest: {e}"),
                    )
                })?;
            if rec.prev != expected_genesis {
                return Err(LogDefect::new(
                    LogDefectKind::BrokenLink,
                    0,
                    format!(
                        "seq 0 prev digest `{}` does not match genesis digest `{expected_genesis}` for run `{}`",
                        rec.prev, rec.run_id
                    ),
                ));
            }
            run_id = Some(rec.run_id.clone());
            genesis_digest = Some(expected_genesis);
        } else {
            let expected_run = run_id.as_deref().unwrap_or("");
            if rec.run_id != expected_run {
                return Err(LogDefect::new(
                    LogDefectKind::BrokenLink,
                    expected_seq,
                    format!(
                        "record at seq {expected_seq} belongs to run `{}` != `{expected_run}`",
                        rec.run_id
                    ),
                ));
            }
            let exp_prev = expected_prev.as_ref().expect("set at idx >= 0");
            if &rec.prev != exp_prev {
                return Err(LogDefect::new(
                    LogDefectKind::BrokenLink,
                    expected_seq,
                    format!(
                        "broken hash link at seq {expected_seq}: prev `{}` != expected `{exp_prev}`",
                        rec.prev
                    ),
                ));
            }
        }

        // `jcs` returned by `StepRecord::from_strict_json` is already canonical RFC 8785 JCS
        // UTF-8 (invariant under key permutation and alternate escapes).
        let rec_digest = blake3_digest(jcs);
        seen_seqs.insert(rec.seq.0);
        seen_steps.insert(rec.step.clone());
        expected_prev = Some(rec_digest.clone());
        record_digests.push(rec_digest);
    }

    // 6. Truncation check: all declared steps must be covered (INV-VERIFY-2).
    if lines.len() < declared_roster.steps.len() {
        return Err(LogDefect::new(
            LogDefectKind::Truncated,
            lines.len() as u128,
            format!(
                "truncated log: {} of {} declared steps present; first missing seq is {}",
                lines.len(),
                declared_roster.steps.len(),
                lines.len()
            ),
        ));
    }

    let tail_digest = record_digests
        .last()
        .cloned()
        .expect("lines non-empty checked above");
    Ok(LogSummary {
        run_id: run_id.expect("set at idx 0"),
        roster_id: declared_roster.roster_id.clone(),
        roster_digest,
        genesis_digest: genesis_digest.expect("set at idx 0"),
        record_count: ExactU128(record_digests.len() as u128),
        record_digests,
        tail_digest,
    })
}

/// Convenience wrapper splitting a JSONL string into lines before calling `check_log`.
///
/// Trims a single trailing `\n` (or `\r\n`), and passes every remaining line verbatim so
/// blank interior lines are caught as `NonCanonicalEncoding` rather than silently skipped.
pub fn check_jsonl_str(
    jsonl: &str,
    declared_roster: &StepRoster,
    budget: DecodeBudget,
) -> Result<LogSummary, LogDefect> {
    if jsonl.is_empty() {
        let empty: [&str; 0] = [];
        return check_log(&empty, declared_roster, budget);
    }
    let trimmed = jsonl
        .strip_suffix("\r\n")
        .or_else(|| jsonl.strip_suffix('\n'))
        .unwrap_or(jsonl);
    if trimmed.is_empty() {
        let empty: [&str; 0] = [];
        return check_log(&empty, declared_roster, budget);
    }
    let lines: Vec<&str> = trimmed
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    check_log(&lines, declared_roster, budget)
}

/// Verify field-name parity between a BD-001.01 bootstrap smoke-log JSON object and
/// `StepRecord` (AC 9):
/// - The bootstrap record's top-level keys MUST equal the exact 10 `STEPLOG_BOOTSTRAP_FIELDS`.
/// - Adding `"seq"` and `"prev"` MUST equal the exact 12 `STEPLOG_RECORD_FIELDS` serialized
///   by `StepRecord`.
///
/// Any renamed, missing, or extra top-level field (for example `exit` instead of `exit_code`)
/// is refused with `FQUARRY-REF-491` (exit 8).
pub fn check_bootstrap_field_parity(
    bootstrap_record_json: &[u8],
    budget: DecodeBudget,
) -> Result<(), WireError> {
    let parsed = parse_strict_json(bootstrap_record_json, budget)?;
    let StrictJsonValue::Object(entries) = parsed else {
        return Err(WireError::new(
            WireErrorKind::EnvelopeContractViolation,
            "bootstrap smoke-log record must be a JSON object",
        ));
    };

    let observed: BTreeSet<String> = entries.into_iter().map(|(k, _)| k).collect();
    let expected_bootstrap: BTreeSet<String> = STEPLOG_BOOTSTRAP_FIELDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    if observed != expected_bootstrap {
        let missing: Vec<&String> = expected_bootstrap.difference(&observed).collect();
        let unexpected: Vec<&String> = observed.difference(&expected_bootstrap).collect();
        return Err(WireError::new(
            WireErrorKind::UnknownField,
            format!(
                "bootstrap smoke-log field-name parity mismatch: missing={missing:?}, unexpected={unexpected:?}"
            ),
        ));
    }

    let mut with_chain = observed;
    with_chain.insert("seq".to_string());
    with_chain.insert("prev".to_string());
    let expected_full: BTreeSet<String> = STEPLOG_RECORD_FIELDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    if with_chain != expected_full {
        return Err(WireError::new(
            WireErrorKind::EnvelopeContractViolation,
            "STEPLOG_RECORD_FIELDS diverged from bootstrap fields + seq/prev",
        ));
    }
    Ok(())
}
