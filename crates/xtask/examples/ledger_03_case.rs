#![forbid(unsafe_code)]
//! GATE-LEDGER-03 M0 (BD-058) for `tests/e2e/lib/battery.sh` and for the verifier's rerun. `xtask::external_case`
//! describes the options, and the inputs are the registered fault schedule and `gate-ledger-03/cases.toml`.
//!
//! Every commit runs in a process of its own: the program starts itself as `commit DIR JOB`. For a `ProcessCrash` that
//! process stops at the boundary and is killed there, so the lock, the staged files and the writer end as they do in a
//! real crash. The next process then opens what is on disk. The cases:
//! - one for each entry of the schedule (F1 to F5), and its completeness (F6);
//! - `neg-corrupt-…`: one damaged file quarantines the cell;
//! - `restore-and-retry` and the refused restores (R1, R2), against the head that BD-009's witness signed;
//! - `replay-two-rules` (V1), and the replay budgets on both sides of each limit (B1 to B4, P1, P2).

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_core::kernelctl::DeterminismClass;
use fquarry_ledger::cell::{Cell, CellError, FQUARRY_REF_310, RecoverySelection};
use fquarry_ledger::effect::{
    EffectIdentity, EffectPhase, EffectRequest, FrameDisposition, StoredDisposition,
};
use fquarry_ledger::fault::{
    BarrierSide, BoundaryFaultHook, FaultScheduleCase, IndependentFaultSchedule,
    PublicationBoundary, StorageFailure,
};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits, VerifiedJournal};
use fquarry_ledger::replay::budget::{
    CommittedLogicalState, ReplayBudget, ReplayBudgetError, ReplayBudgetMeter,
    apply_transition_group_atomic,
};
use fquarry_ledger::replay::interpret::{
    ArchivedPhysicalEvent, InterpretationSpec, replay_archived_event_from_journal,
};
use fquarry_ledger::restore::{
    AuthenticatedBackup, RestoreError, create_authenticated_backup, restore_clean_host,
};
use fquarry_ledger::witness::{JournalReplayBundle, ReplayBinding};
use fquarry_verify::gates::bundle::{BundleSignature, PrincipalId};
use fquarry_verify::gates::trust_root::{TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey};
use fquarry_verify::journal_replay::{
    CHECKPOINT_SCHEMA, JournalReplayExpectation, REPLAY_EXPECTATION_SCHEMA, ReplayDisposition,
    WITNESS_ROSTER_SCHEMA, WitnessCheckpoint, verify_journal_replay,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactRatio, PosixNanos};
use fquarry_wire::hex::encode_hex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-ledger-03/cases.toml";
const SCHEDULE: &str = "crates/fquarry-ledger/tests/fixtures/bd058_fault_schedule.json";
/// The reader build that a backup admits.
const READER: &str = "fquarry-ledger-0.1.0";
/// What a process prints when it waits at a boundary to be killed.
const HALTED: &str = "halted";
/// The cases that are not in the schedule.
const OTHERS: [&str; 22] = [
    "matrix-complete",
    "neg-missing-case",
    "neg-corrupt-head",
    "neg-corrupt-frame",
    "neg-corrupt-body",
    "neg-corrupt-marker",
    "restore-and-retry",
    "neg-backup-signature",
    "neg-backup-altered",
    "neg-reader-build",
    "neg-head-gap",
    "replay-two-rules",
    "decode-at-limit",
    "neg-decode-over-limit",
    "neg-reference-cycle",
    "arithmetic-at-quota",
    "neg-arithmetic-over-quota",
    "neg-overflow",
    "transitions-at-limit",
    "neg-transitions-over-limit",
    "pivots-at-limit",
    "neg-pivots-over-limit",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    boundaries: Vec<PublicationBoundary>,
    failures: Vec<StorageFailure>,
    scope: Scope,
    increments: Vec<Effect>,
    ticket: Ticket,
    rules: Vec<Rule>,
    budget: ReplayBudget,
    cycle: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    cell: String,
    run: String,
    world: String,
    cut: String,
}

/// One request, and the fingerprint under which the witness expects it.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Effect {
    occurrence: OccurrenceId,
    effect: DomainEffectKey,
    transition: EffectTransitionKey,
    phase: EffectPhase,
    body: String,
    fingerprint: WireDigest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ticket {
    source_id: String,
    short_tons: i64,
    valid_at: PosixNanos,
    observed_at: PosixNanos,
    recorded_at: PosixNanos,
    event: Effect,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    quantum: String,
    decoder: String,
    upcasts: Vec<String>,
    rules: String,
}

impl Scope {
    fn journal(&self) -> Result<JournalContext, String> {
        JournalContext::new(
            &self.cell,
            SimRunId::new(&self.run).map_err(text)?,
            SimWorldId::new(&self.world).map_err(text)?,
            EvidenceCutId::new(&self.cut).map_err(text)?,
        )
        .map_err(text)
    }
}

impl Effect {
    fn request(&self) -> Result<EffectRequest, String> {
        let identity = EffectIdentity {
            occurrence: self.occurrence.clone(),
            effect: self.effect.clone(),
            transition: self.transition.clone(),
            phase: self.phase,
            predecessor: None,
        };
        let budget = DecodeBudget::new(65_536, 65_536, 8, 64);
        EffectRequest::new(identity, self.body.as_bytes(), budget).map_err(text)
    }
}

fn text(error: impl Display) -> String {
    error.to_string()
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// What one committing process has to do.
#[derive(Deserialize, Serialize)]
struct Job {
    scope: Scope,
    effect: Effect,
    fault: Option<(PublicationBoundary, StorageFailure)>,
}

/// What it says before it ends with `exit_code`.
#[derive(Deserialize, Serialize)]
struct Said {
    exit_code: u8,
    refusal_code: Option<String>,
    message: Option<String>,
    /// The head and the stored disposition of an acknowledged commit.
    head: Option<WireDigest>,
    result: Option<StoredDisposition>,
    exact_retry: bool,
    cleanup_pending: bool,
    /// The writer refuses to go on, with the outcome still unknown.
    suspended: bool,
    passed: Vec<PublicationBoundary>,
}

/// Say that the boundary is reached and wait there to be killed. Without its parent the process ends.
fn halt() -> ! {
    println!("{HALTED}");
    let _ = std::io::stdin().read_line(&mut String::new());
    std::process::exit(5)
}

/// `commit DIR JOB`: open or create the cell in DIR, commit one effect, and print what happened.
fn commit(dir: &str, job: &str) -> Result<ExitCode, String> {
    let job: Job = serde_json::from_str(job).map_err(text)?;
    let hook = match job.fault {
        None => BoundaryFaultHook::recording(),
        Some((boundary, StorageFailure::ProcessCrash)) => {
            BoundaryFaultHook::halting_at(boundary, halt)
        }
        Some((boundary, failure)) => BoundaryFaultHook::new(boundary, failure),
    };
    let cell = Cell::open(dir, job.scope.journal()?, JournalLimits::default()).map_err(text)?;
    let base = cell.read().map_err(text)?.tip().cloned();
    let request = job.effect.request()?;
    let mut writer = cell.claim_writer().map_err(text)?;
    let done = writer.commit_with_fault_hook(
        base.as_ref(),
        &request,
        |_, _| Ok(FrameDisposition::Committed),
        &hook,
    );
    let passed = hook.passed();
    let suspended = writer.is_suspended()
        && writer
            .commit(base.as_ref(), &request, |_, _| {
                Ok(FrameDisposition::Committed)
            })
            .is_err_and(|e| unknown_outcome(&e));
    let said = match done {
        Ok(done) => Said {
            exit_code: 0,
            refusal_code: None,
            message: None,
            head: Some(done.tip.digest().clone()),
            result: Some(done.result),
            exact_retry: done.kind == AppendKind::ExactRetry,
            cleanup_pending: done.cleanup_pending,
            suspended,
            passed,
        },
        Err(error) => Said {
            exit_code: error.exit_code(),
            refusal_code: Some(error.code().into()),
            message: Some(text(error)),
            head: None,
            result: None,
            exact_retry: false,
            cleanup_pending: false,
            suspended,
            passed,
        },
    };
    let line = serde_json::to_string(&said).map_err(text)?;
    writeln!(std::io::stdout(), "{line}").map_err(text)?;
    Ok(ExitCode::from(said.exit_code))
}

fn unknown_outcome(error: &CellError) -> bool {
    (error.code(), error.exit_code()) == (FQUARRY_REF_310, 9)
}

/// What the selected head of a cell holds.
struct State {
    head: Option<WireDigest>,
    /// The sum over the committed increments.
    value: i64,
    frames: usize,
}

/// What the log records of a case besides its answer, null where the case has none.
#[derive(Default, Serialize)]
struct Report {
    boundary: Option<PublicationBoundary>,
    side: Option<BarrierSide>,
    failure: Option<StorageFailure>,
    head_before: Option<WireDigest>,
    value_before: Option<i64>,
    head_after: Option<WireDigest>,
    value_after: Option<i64>,
    /// What the committing process said. Null if it was killed.
    committer: Option<Said>,
    recovery: Option<String>,
    retry: Option<Said>,
    /// The frame that holds the one effect, as the retry was told.
    receipt: Option<WireDigest>,
    refused: Option<String>,
}

impl Report {
    fn finding(
        self,
        refusal: Option<(&str, u8)>,
        found: String,
        holds: bool,
    ) -> Result<Finding, String> {
        Ok(Finding {
            exit_code: refusal.map_or(0, |(_, exit)| exit.into()),
            refusal_code: refusal.map(|(code, _)| code.to_owned()),
            found,
            holds,
            report: serde_json::to_value(self).map_err(text)?,
        })
    }
}

/// A source host that no longer exists: its signed backup, what it acknowledged first, and the head that the witness
/// signed.
struct LostHost {
    backup: AuthenticatedBackup,
    first: Said,
    witnessed: WireDigest,
}

struct Battery {
    given: Given,
    schedule: IndependentFaultSchedule,
    /// An increment without a fault: what its process said.
    unfaulted: OnceCell<Said>,
}

impl Battery {
    fn open(tree: &Path) -> Result<Self, String> {
        let given = String::from_utf8(read(&tree.join(GIVEN))?).map_err(text)?;
        Ok(Self {
            given: toml::from_str(&given).map_err(|e| format!("{GIVEN}: {e}"))?,
            schedule: serde_json::from_slice(&read(&tree.join(SCHEDULE))?)
                .map_err(|e| format!("{SCHEDULE}: {e}"))?,
            unfaulted: OnceCell::new(),
        })
    }

    fn increment(&self) -> Result<&Effect, String> {
        self.given
            .increments
            .first()
            .ok_or_else(|| "no increment".into())
    }

    fn cell(&self, dir: &Path) -> Result<Result<Cell, CellError>, String> {
        let context = self.given.scope.journal()?;
        Ok(Cell::open_existing(dir, context, JournalLimits::default()))
    }

    fn state(&self, dir: &Path) -> Result<State, String> {
        let journal = self.journal(dir)?;
        let mut value = 0;
        for entry in journal.entries() {
            if !entry.is_alias() && entry.result().disposition == FrameDisposition::Committed {
                let body: Value = serde_json::from_slice(entry.request().body()).map_err(text)?;
                value += body["delta"].as_i64().ok_or("an increment has no delta")?;
            }
        }
        Ok(State {
            head: journal.tip().map(|tip| tip.digest().clone()),
            value,
            frames: journal.entries().len(),
        })
    }

    fn journal(&self, dir: &Path) -> Result<VerifiedJournal, String> {
        self.cell(dir)?.map_err(text)?.read().map_err(text)
    }

    /// Commit in a process of its own. `None`: it reached the boundary and was killed there.
    fn start(
        &self,
        dir: &Path,
        effect: &Effect,
        fault: Option<(PublicationBoundary, StorageFailure)>,
    ) -> Result<Option<Said>, String> {
        let job = Job {
            scope: self.given.scope.clone(),
            effect: effect.clone(),
            fault,
        };
        let mut process = Command::new(std::env::current_exe().map_err(text)?)
            .arg("commit")
            .arg(dir)
            .arg(serde_json::to_string(&job).map_err(text)?)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(text)?;
        let mut line = String::new();
        let stdout = process.stdout.take().ok_or("no pipe")?;
        BufReader::new(stdout).read_line(&mut line).map_err(text)?;
        let halted = line.trim_end() == HALTED;
        if halted {
            process.kill().map_err(text)?;
        }
        let status = process.wait().map_err(text)?;
        if halted {
            return match status.signal() {
                Some(9) => Ok(None),
                _ => Err(format!("a process to be killed ended with {status}")),
            };
        }
        let said: Said = serde_json::from_str(&line).map_err(|e| format!("{status}: {e}"))?;
        if status.code() != Some(said.exit_code.into()) {
            return Err(format!("{status}, but it said {}", said.exit_code));
        }
        Ok(Some(said))
    }

    /// Commit without a fault, which has to be acknowledged.
    fn acknowledged(&self, dir: &Path, effect: &Effect) -> Result<Said, String> {
        match self.start(dir, effect, None)? {
            Some(said) if said.exit_code == 0 => Ok(said),
            Some(said) => Err(format!("commit refused: {:?}", said.message)),
            None => Err("a commit without a fault halted".into()),
        }
    }

    fn unfaulted(&self) -> Result<&Said, String> {
        if let Some(said) = self.unfaulted.get() {
            return Ok(said);
        }
        let (_folder, dir) = folder()?;
        let said = self.acknowledged(&dir, self.increment()?)?;
        Ok(self.unfaulted.get_or_init(|| said))
    }

    /// Which head is selected: the one before the increment, the one of a complete increment, or another.
    fn head_name(&self, state: &State) -> Result<&'static str, String> {
        Ok(match &state.head {
            None => "old head",
            head if *head == self.unfaulted()?.head => "new head",
            Some(_) => "another head",
        })
    }

    /// Commit the increment again after a recovery or a restore, and say what that did.
    fn retried(&self, dir: &Path) -> Result<(Said, String), String> {
        let retry = self.acknowledged(dir, self.increment()?)?;
        let state = self.state(dir)?;
        let did = if retry.exact_retry {
            "finds the original"
        } else {
            "commits"
        };
        let found = format!(
            "the retry {did}, value {}, frames {}",
            state.value, state.frames
        );
        Ok((retry, found))
    }

    /// F1 to F5: one fault at one boundary of the increment 0 → 1, in a new cell.
    fn fault(&self, case: &FaultScheduleCase) -> Result<Finding, String> {
        let (_folder, dir) = folder()?;
        let increment = self.increment()?;
        let committer = self.start(&dir, increment, Some((case.boundary, case.failure)))?;

        // While the marker is there, no other process may read a head or write one.
        let pending = dir.join("RECOVERY").exists();
        let next = self.cell(&dir)?.err();
        let context = self.given.scope.journal()?;
        let next_writer = Cell::open(&dir, context.clone(), JournalLimits::default())
            .and_then(|cell| cell.claim_writer())
            .err();
        let mut holds = [&next, &next_writer]
            .into_iter()
            .all(|refused| match refused {
                Some(error) => pending && unknown_outcome(error),
                None => !pending,
            });

        let recovery = if pending {
            let recovered = Cell::open_for_recovery(&dir, context, JournalLimits::default())
                .and_then(|cell| cell.recover_occurrence_guarded(&increment.occurrence, |_| Ok(())))
                .map_err(text)?;
            Some(recovered.selection)
        } else {
            None
        };
        let state = self.state(&dir)?;
        let head = self.head_name(&state)?;
        holds &= match recovery {
            None => true,
            Some(RecoverySelection::OldHead) => head == "old head",
            Some(RecoverySelection::CandidateHead) => head == "new head",
            Some(RecoverySelection::NoPending) => false,
        };

        let (retry, retried) = self.retried(&dir)?;
        let (refusal, ended) = match &committer {
            None => (next.as_ref().map(|e| (e.code(), e.exit_code())), "killed"),
            Some(said) => {
                let refusal = said.refusal_code.as_deref();
                let ended = match refusal {
                    // The retry has to give what was acknowledged.
                    None => {
                        holds &= said.cleanup_pending && retry.result == said.result;
                        "acknowledged"
                    }
                    Some(_) => {
                        // After a possible replacement the same writer may not go on (§13.4).
                        holds &= said.suspended || case.side == BarrierSide::BeforeReplacement;
                        "refused"
                    }
                };
                (refusal.map(|code| (code, said.exit_code)), ended)
            }
        };
        let found = format!("{ended}; {head}, value {}; {retried}", state.value);
        let refusal = refusal.map(|(code, exit)| (code.to_owned(), exit));
        Report {
            boundary: Some(case.boundary),
            side: Some(case.side),
            failure: Some(case.failure),
            head_before: None,
            value_before: Some(0),
            head_after: state.head,
            value_after: Some(state.value),
            committer,
            recovery: recovery.map(|selection| format!("{selection:?}")),
            receipt: retry.result.as_ref().map(|result| result.frame.clone()),
            retry: Some(retry),
            refused: next.map(text),
        }
        .finding(
            refusal.as_ref().map(|(code, exit)| (code.as_str(), *exit)),
            found,
            holds,
        )
    }

    /// F6: a commit passes the boundaries of the list and no other, and the schedule has every one with every failure.
    fn complete(&self) -> Result<Finding, String> {
        let passed = &self.unfaulted()?.passed;
        let scheduled: Vec<_> = self
            .schedule
            .cases
            .iter()
            .map(|case| (case.boundary, case.failure))
            .collect();
        let listed: Vec<_> = self
            .given
            .boundaries
            .iter()
            .flat_map(|&boundary| {
                self.given
                    .failures
                    .iter()
                    .map(move |&failure| (boundary, failure))
            })
            .collect();
        let found = format!(
            "{} boundaries in order, {} cases",
            passed.len(),
            scheduled.len()
        );
        let holds = *passed == self.given.boundaries && scheduled == listed;
        Report::default().finding(None, found, holds)
    }

    /// F6: a matrix without one of its cases is refused, whichever it is.
    fn missing_case(&self) -> Result<Finding, String> {
        let all: BTreeSet<_> = self
            .schedule
            .cases
            .iter()
            .map(|case| case.case_id.clone())
            .collect();
        let refused: Vec<_> = all
            .iter()
            .filter_map(|missing| {
                let mut ran = all.clone();
                ran.remove(missing);
                self.schedule.check_completeness(&ran).err()
            })
            .collect();
        let holds = self.schedule.check_completeness(&all).is_ok()
            && refused.windows(2).all(|two| two[0].code == two[1].code);
        let found = format!("{} of {} refused", refused.len(), all.len());
        let refusal = refused.first().map(|e| (e.code, e.exit_code));
        Report::default().finding(refusal, found, holds)
    }

    /// Damage one file of a committed cell. Nothing reads the cell or writes to it then.
    fn corrupt(&self, part: &str) -> Result<Finding, String> {
        let (_folder, dir) = folder()?;
        let increment = self.increment()?;
        let context = self.given.scope.journal()?;
        let limits = JournalLimits::default();
        let path = if part == "marker" {
            // Killed before the head changes, a process leaves its marker behind.
            let fault = (
                PublicationBoundary::HeadTempWrite,
                StorageFailure::ProcessCrash,
            );
            if self.start(&dir, increment, Some(fault))?.is_some() {
                return Err("the process passed its boundary".into());
            }
            dir.join("RECOVERY")
        } else {
            self.acknowledged(&dir, increment)?;
            let journal = self.journal(&dir)?;
            let entry = journal.entries().last().ok_or("no frame")?;
            match part {
                "frame" => dir.join("objects").join(entry.result().frame.as_str()),
                "body" => dir.join("objects").join(entry.frame().body.as_str()),
                _ => dir.join("HEAD"),
            }
        };
        let mut bytes = read(&path)?;
        *bytes.last_mut().ok_or("an empty file")? ^= 1;
        fs::write(&path, bytes).map_err(text)?;

        let refused = if part == "marker" {
            Cell::open_for_recovery(&dir, context.clone(), limits)
                .and_then(|cell| cell.recover().map(|_| ()))
        } else {
            self.cell(&dir)?.and_then(|cell| cell.read().map(|_| ()))
        };
        let writer = Cell::open(&dir, context, limits).and_then(|cell| cell.claim_writer());
        let found = match (&refused, &writer) {
            (Err(_), Err(_)) => "quarantined",
            (Err(_), Ok(_)) => "a writer is admitted",
            (Ok(()), _) => "read",
        };
        let refusal = refused.as_ref().err().map(|e| (e.code(), e.exit_code()));
        Report {
            refused: refused.as_ref().err().map(text),
            ..Report::default()
        }
        .finding(refusal, found.into(), true)
    }

    /// BD-009's witness holds the requests and the head that the committing process acknowledged. It signs that head for
    /// the exported journal, and the verifier's own reader replays the export against the signature.
    fn witnessed(
        &self,
        journal: &VerifiedJournal,
        effects: &[&Effect],
        last: &Said,
    ) -> Result<WireDigest, String> {
        let key = |name: &str, key: &SigningKey| {
            Ok::<_, String>(TrustedPrincipalKey {
                principal: PrincipalId::new(name).map_err(text)?,
                key_id: format!("{name}-key"),
                algorithm: "ed25519".into(),
                public_key_hex: encode_hex(&key.verifying_key().to_bytes()),
            })
        };
        let witness_key = SigningKey::from_bytes(&[2; 32]);
        let producer = key("synthetic-producer", &SigningKey::from_bytes(&[1; 32]))?;
        let witness = key("synthetic-witness", &witness_key)?;

        let binding = ReplayBinding {
            build: blake3_wire_digest(READER.as_bytes()),
            interpretation: blake3_wire_digest(b"increments"),
            class: DeterminismClass::Exact,
            target: "synthetic".into(),
            synthetic: true,
        };
        let export = JournalReplayBundle::from_verified(journal, binding.clone())
            .and_then(|bundle| Ok(bundle.to_canonical_bytes()?))
            .map_err(text)?;

        let scope = &self.given.scope;
        let context = json!({
            "cell": scope.cell, "world": { "Sim": [scope.run, scope.world] }, "cut": scope.cut,
        });
        let requests: Vec<_> = effects
            .iter()
            .map(|e| json!({ "occurrence": e.occurrence, "fingerprint": e.fingerprint }))
            .collect();
        let expected: JournalReplayExpectation = serde_json::from_value(json!({
            "schema": REPLAY_EXPECTATION_SCHEMA,
            "producer": producer.principal,
            "context": context,
            "binding": binding,
            "terminal": { "head": last.head, "sequence": (effects.len() - 1).to_string() },
            "roster": { "schema": WITNESS_ROSTER_SCHEMA, "context": context, "occurrences": requests },
            "requested_class": "Exact",
            "replay_target": "synthetic",
            "chronology": null,
        }))
        .map_err(text)?;
        let mut checkpoint = WitnessCheckpoint {
            schema: CHECKPOINT_SCHEMA.into(),
            producer: producer.principal.clone(),
            witness: witness.principal.clone(),
            journal_digest: blake3_wire_digest(&export),
            roster_digest: expected.roster.digest().map_err(text)?,
            terminal: expected.terminal.clone(),
            intake_upper: None,
            signature: BundleSignature {
                algorithm: "ed25519".into(),
                key_id: witness.key_id.clone(),
                signature_hex: String::new(),
            },
        };
        let signature = witness_key.sign(&checkpoint.signing_preimage().map_err(text)?);
        checkpoint.signature.signature_hex = encode_hex(&signature.to_bytes());
        let trust = TrustRoot {
            schema: TRUST_ROOT_SCHEMA_V1.into(),
            trust_root_id: "synthetic-trust".into(),
            verifier_principal: PrincipalId::new("synthetic-verifier").map_err(text)?,
            external_provenance: None,
            trusted_principals: vec![producer],
            trusted_witness_keys: vec![witness],
            stages: Vec::new(),
        };
        let report =
            verify_journal_replay(&export, &expected, &trust, Some(&checkpoint)).map_err(text)?;
        match report.terminal() {
            Some(terminal) if report.disposition() == ReplayDisposition::VerifiedWithinScope => {
                Ok(terminal.head.clone())
            }
            _ => Err("the witness signed no head".into()),
        }
    }

    /// Commit `effects` on a source host, back it up after the first one, have the last head witnessed, and lose the
    /// host. Only the signed backup, as bytes, and the witness's head are left.
    fn lost_host(&self, effects: &[&Effect]) -> Result<LostHost, String> {
        let (_folder, dir) = folder()?;
        let [first, later @ ..] = effects else {
            return Err("no effect".into());
        };
        let acknowledged = self.acknowledged(&dir, first)?;
        let context = self.given.scope.journal()?;
        let readers = vec![READER.to_owned()];
        let backup = create_authenticated_backup(&dir, &context, &backup_key(), "backup", readers)
            .map_err(text)?;
        let carried = serde_json::to_vec(&backup).map_err(text)?;
        let mut last = None;
        for effect in later {
            last = Some(self.acknowledged(&dir, effect)?);
        }
        let last = last.as_ref().unwrap_or(&acknowledged);
        let witnessed = self.witnessed(&self.journal(&dir)?, effects, last)?;
        Ok(LostHost {
            backup: serde_json::from_slice(&carried).map_err(text)?,
            first: acknowledged,
            witnessed,
        })
    }

    fn restore(
        &self,
        host: &LostHost,
        reader: &str,
        dir: &Path,
    ) -> Result<Result<Cell, RestoreError>, String> {
        Ok(restore_clean_host(
            &host.backup,
            dir,
            &self.given.scope.journal()?,
            &backup_key().verifying_key(),
            reader,
            &host.witnessed,
        ))
    }

    /// R1: the restored host has the witnessed head, and the increment happens no second time.
    fn restored(&self) -> Result<Finding, String> {
        let host = self.lost_host(&[self.increment()?])?;
        let (_folder, dir) = folder()?;
        self.restore(&host, READER, &dir)?.map_err(text)?;
        let state = self.state(&dir)?;
        let head = if state.head.as_ref() == Some(&host.witnessed) {
            "witnessed head"
        } else {
            "another head"
        };
        let (retry, retried) = self.retried(&dir)?;
        let holds = retry.result == host.first.result && retry.head == host.first.head;
        let found = format!("{head}, value {}; {retried}", state.value);
        Report {
            head_before: host.first.head.clone(),
            value_before: Some(1),
            head_after: state.head,
            value_after: Some(state.value),
            receipt: retry.result.as_ref().map(|result| result.frame.clone()),
            retry: Some(retry),
            ..Report::default()
        }
        .finding(None, found, holds)
    }

    /// R2: a backup that is not authentic, a reader that it does not admit, and a backup that ends before the witnessed
    /// head.
    fn refused_restore(&self, case: &str) -> Result<Finding, String> {
        let increments: Vec<_> = self.given.increments.iter().collect();
        let committed = if case == "neg-head-gap" { 2 } else { 1 };
        let mut host = self.lost_host(increments.get(..committed).ok_or("no increment")?)?;
        let mut reader = READER;
        match case {
            "neg-backup-signature" => {
                flip(&mut host.backup.manifest.signature.signature_hex);
            }
            "neg-backup-altered" => {
                host.backup.files_hex.values_mut().for_each(flip);
            }
            "neg-reader-build" => reader = "fquarry-ledger-9.9.9",
            _ => {}
        }
        let (_folder, dir) = folder()?;
        let refused = self.restore(&host, reader, &dir)?.err();
        let found = if dir.exists() {
            "a cell to write to"
        } else {
            "nothing restored"
        };
        let refusal = refused.as_ref().map(|e| (e.code, e.exit_code));
        Report {
            refused: refused.as_ref().map(text),
            ..Report::default()
        }
        .finding(refusal, found.into(), true)
    }

    /// V1: the same archived event under the original and the revised rule, read from the restored archive.
    fn two_rules(&self) -> Result<Finding, String> {
        let ticket = &self.given.ticket;
        let host = self.lost_host(&[&ticket.event])?;
        let (_folder, dir) = folder()?;
        let archive = self.restore(&host, READER, &dir)?.map_err(text)?;
        let journal = archive.read().map_err(text)?;
        let event = ArchivedPhysicalEvent {
            source_id: ticket.source_id.clone(),
            canonical_bytes_hex: encode_hex(ticket.event.body.as_bytes()),
            mass_short_tons: ExactRatio::reduced(ticket.short_tons.into(), 1).map_err(text)?,
            valid_at: ticket.valid_at,
            observed_at: ticket.observed_at,
            recorded_at: ticket.recorded_at,
            original_cut: EvidenceCutId::new(&self.given.scope.cut).map_err(text)?,
        };
        let mut holds = true;
        let mut quanta = Vec::new();
        let mut digests = BTreeSet::new();
        for rule in &self.given.rules {
            let spec = InterpretationSpec {
                decoder: rule.decoder.clone(),
                upcasts: rule.upcasts.clone(),
                rules: rule.rules.clone(),
            };
            let replay = || {
                replay_archived_event_from_journal(
                    &journal,
                    &ticket.event.occurrence,
                    &event,
                    &spec,
                    ReplayBudget::default_ledger(),
                )
                .map_err(text)
            };
            let projection = replay()?;
            let kept = ArchivedPhysicalEvent {
                source_id: projection.source_id.clone(),
                canonical_bytes_hex: projection.canonical_bytes_hex.clone(),
                mass_short_tons: projection.mass_short_tons,
                valid_at: projection.valid_at,
                observed_at: projection.observed_at,
                recorded_at: projection.recorded_at,
                original_cut: projection.original_cut.clone(),
            };
            let quantum = projection.quantum_size_short_tons.to_string();
            holds &= kept == event
                && quantum == rule.quantum
                && projection.interpretation == spec
                && projection.source_head == host.witnessed
                && replay()? == projection;
            quanta.push(format!("{} of {quantum} st", projection.reporting_quanta));
            digests.insert(projection.output_digest.as_str().to_owned());
        }
        let found = format!("{}; {} digests", quanta.join(", "), digests.len());
        Report::default().finding(None, found, holds)
    }

    /// B1 to B4, P1 and P2: the last admitted unit of work of each limit, and the first refused one.
    fn budget(&self, case: &str) -> Result<Finding, String> {
        let budget = self.given.budget;
        let mut meter = ReplayBudgetMeter::new(budget).map_err(text)?;
        match case {
            "decode-at-limit" | "neg-decode-over-limit" => {
                // Runs of one byte: the first fills the limit, the second adds the next byte.
                let limit = u8::try_from(budget.decoded_bytes).map_err(text)?;
                let source = [limit, b'A', 1, b'B'];
                let taken = if case == "decode-at-limit" { 2 } else { 4 };
                let decoded = meter.decode_rle_bounded(&source[..taken]);
                budgeted(decoded.map(|bytes| format!("{} bytes", bytes.len())), true)
            }
            "neg-reference-cycle" => {
                let edges = meter.check_reference_graph(&self.given.cycle);
                budgeted(edges.map(|edges| format!("{edges} references")), true)
            }
            "arithmetic-at-quota" | "neg-arithmetic-over-quota" => {
                let quota = i128::from(budget.checked_arithmetic_steps);
                let mut sum = 0;
                for _ in 0..quota {
                    sum = meter.checked_add_i128(sum, 1).map_err(text)?;
                }
                let last = if case == "arithmetic-at-quota" {
                    Ok(sum)
                } else {
                    meter.checked_add_i128(sum, 1)
                };
                budgeted(last.map(|sum| format!("{sum} operations")), sum == quota)
            }
            "neg-overflow" => {
                let sum = meter.checked_add_i128(i128::MAX, 1);
                budgeted(sum.map(|sum| sum.to_string()), true)
            }
            "transitions-at-limit" | "neg-transitions-over-limit" => {
                let limit = usize::try_from(budget.same_timestamp_transitions).map_err(text)?;
                let mut state = CommittedLogicalState::new(blake3_wire_digest(b"head"), 100);
                let before = state.clone();
                let over = usize::from(case == "neg-transitions-over-limit");
                let group = vec![200; limit + over];
                let done = apply_transition_group_atomic(&mut state, budget, &group);
                let holds = match done {
                    Ok(()) => {
                        state.logical_time_ns == 200 && state.head_digest != before.head_digest
                    }
                    // A failed group leaves the head and the clock as they were.
                    Err(_) => state == before,
                };
                budgeted(
                    done.map(|()| format!("{} transitions", state.applied_transitions)),
                    holds,
                )
            }
            "pivots-at-limit" | "neg-pivots-over-limit" => {
                let registered = ReplayBudget::default_ledger();
                let mut meter = ReplayBudgetMeter::new(registered).map_err(text)?;
                let mut last = Ok(0);
                for _ in 0..registered.pivots_or_iterations {
                    last = Ok(meter.charge_pivot().map_err(text)?);
                }
                if case == "neg-pivots-over-limit" {
                    last = meter.charge_pivot();
                }
                let holds = registered.pivots_or_iterations == budget.pivots_or_iterations;
                budgeted(last.map(|pivots| format!("{pivots} pivots")), holds)
            }
            _ => Err(format!("no case `{case}`")),
        }
    }
}

fn budgeted(done: Result<String, ReplayBudgetError>, holds: bool) -> Result<Finding, String> {
    match done {
        Ok(found) => Report::default().finding(None, found, holds),
        Err(error) => {
            let found = match error.fault {
                Some(fault) => format!("{fault:?}"),
                None => "no replay fault".into(),
            };
            let refusal = Some((error.code, error.exit_code));
            Report {
                refused: Some(text(&error)),
                ..Report::default()
            }
            .finding(refusal, found, holds)
        }
    }
}

/// A new folder, and the path in it where a cell can be made.
fn folder() -> Result<(TempDir, PathBuf), String> {
    let folder = tempfile::tempdir().map_err(text)?;
    let dir = folder.path().join("cell");
    Ok((folder, dir))
}

fn backup_key() -> SigningKey {
    SigningKey::from_bytes(&[11; 32])
}

/// Change the first digit of a hex string.
fn flip(hex: &mut String) {
    let other = if hex.starts_with('0') { "1" } else { "0" };
    if !hex.is_empty() {
        hex.replace_range(..1, other);
    }
}

impl Cases for Battery {
    const MODE: &'static str = "gate-ledger-03-m0-v1";

    fn names(&self) -> Vec<String> {
        let scheduled = self.schedule.cases.iter().map(|case| case.case_id.clone());
        scheduled.chain(OTHERS.map(str::to_owned)).collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let scheduled = self.schedule.cases.iter().find(|each| each.case_id == case);
        match (scheduled, case) {
            (Some(fault), _) => self.fault(fault),
            (_, "matrix-complete") => self.complete(),
            (_, "neg-missing-case") => self.missing_case(),
            (_, "neg-corrupt-head") => self.corrupt("head"),
            (_, "neg-corrupt-frame") => self.corrupt("frame"),
            (_, "neg-corrupt-body") => self.corrupt("body"),
            (_, "neg-corrupt-marker") => self.corrupt("marker"),
            (_, "restore-and-retry") => self.restored(),
            (
                _,
                "neg-backup-signature" | "neg-backup-altered" | "neg-reader-build" | "neg-head-gap",
            ) => self.refused_restore(case),
            (_, "replay-two-rules") => self.two_rules(),
            _ => self.budget(case),
        }
    }
}

fn main() -> ExitCode {
    let words: Vec<_> = std::env::args().skip(1).collect();
    let stop = |message: String| {
        eprintln!("{message}");
        ExitCode::from(5)
    };
    if let [word, dir, job] = words.as_slice()
        && word == "commit"
    {
        return commit(dir, job).unwrap_or_else(stop);
    }
    external_case::run(&[], |options: Options| {
        Battery::open(&options.tree).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
