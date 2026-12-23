#![forbid(unsafe_code)]
//! GATE-AUTH-04 M0 (BD-009) for `tests/e2e/lib/battery.sh` and for the verifier's rerun. `xtask::external_case`
//! describes the options, and the inputs are in `gate-auth-04/cases.toml`.
//!
//! Each case has three parties:
//! - the reporter commits its forecasts or its shipment into a real ledger cell, exports the journal and, for
//!   forecasts, writes its scorecard. That is all it hands over;
//! - the witness has a folder and a key of its own. It keeps the trust root, the roster, the panel and the releases,
//!   all from the fixture, and signs the end of the journal it was shown;
//! - the verifier is this program again, started as `verify REPORTER WITNESS` with an empty environment. It reads the
//!   two folders and nothing else, prints its verdict and ends with the exit code of the outcome.
//!
//! In a negative case the reporter hands over another journal than the witness signed, or the witness holds something
//! that contradicts the scorecard. `provisioned-roots` shows which roster, panel and releases the verifier used.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs::{self, Permissions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId, UnitId,
};
use fquarry_core::kernelctl::DeterminismClass;
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::admit_reservation;
use fquarry_ledger::witness::{JournalReplayBundle, ReplayBinding};
use fquarry_verify::forecast_replay::{
    ForecastReplayError, ForecastReplayReport, decode_forecast_input, verify_forecast_replay,
};
use fquarry_verify::gates::bundle::{BundleSignature, PrincipalId};
use fquarry_verify::gates::trust_root::{
    TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey, load_trust_root,
};
use fquarry_verify::journal_replay::{
    CHECKPOINT_SCHEMA, JournalReplayExpectation, JournalReplayReport, REPLAY_BUDGET,
    REPLAY_EXPECTATION_SCHEMA, WITNESS_ROSTER_SCHEMA, WitnessCheckpoint, decode_checkpoint,
    decode_expectation, verify_journal_replay,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::resource_replay::{
    ResourceConfiguration, ResourceReplayReport, decode_resource_configuration,
    verify_resource_replay,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::hex::encode_hex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-auth-04/cases.toml";
const ROOTS: &str = "provisioned-roots";
/// The target that the synthetic build names. A `DeterministicPerIsa` replay has to ask for the same one.
const TARGET: &str = "synthetic-target";
/// What the reporter hands over.
const JOURNAL: &str = "journal.json";
const SCORECARD: &str = "scorecard.json";
/// What the witness keeps.
const TRUST: &str = "trust.json";
const EXPECTATION: &str = "expectation.json";
const CHECKPOINT: &str = "checkpoint.json";
const PANEL: &str = "panel.json";
const RELEASES: &str = "releases.json";
const CONFIGURATION: &str = "configuration.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    scope: Scope,
    panel: Value,
    releases: BTreeMap<String, Value>,
    scores: BTreeMap<String, Value>,
    reservation: Value,
    journals: BTreeMap<String, Vec<String>>,
    records: BTreeMap<String, Record>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    cell: String,
    run: String,
    world: String,
    cut: String,
    class: DeterminismClass,
}

/// One request, and the fingerprint under which the witness expects it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    occurrence: OccurrenceId,
    effect: DomainEffectKey,
    transition: EffectTransitionKey,
    phase: EffectPhase,
    predecessor: Option<EffectTransitionKey>,
    body: String,
    /// The reporter's ledger refuses this forecast.
    #[serde(default)]
    refused: bool,
    fingerprint: WireDigest,
}

/// The fixture says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    listed: String,
    signed: Option<String>,
    shown: String,
    payloads: Option<String>,
    intake: Option<PosixNanos>,
    releases: Option<String>,
    scores: Option<String>,
    world: Option<String>,
    class: Option<DeterminismClass>,
    outcome: String,
}

impl Record {
    fn request(&self) -> Result<EffectRequest, String> {
        let identity = EffectIdentity {
            occurrence: self.occurrence.clone(),
            effect: self.effect.clone(),
            transition: self.transition.clone(),
            phase: self.phase,
            predecessor: self.predecessor.clone(),
        };
        EffectRequest::new(identity, self.body.as_bytes(), DecodeBudget::standard()).map_err(text)
    }
}

fn text(error: impl Display) -> String {
    error.to_string()
}

fn canonical(value: &impl Serialize) -> Result<Vec<u8>, String> {
    to_jcs_bytes(value, REPLAY_BUDGET).map_err(text)
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// A folder that only its owner can use, whatever the umask. The verifier takes a trust root from no other.
fn private_folder() -> Result<TempDir, String> {
    tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()
        .map_err(text)
}

fn keep(folder: &TempDir, name: &str, bytes: &[u8]) -> Result<(), String> {
    let path = folder.path().join(name);
    fs::write(&path, bytes)
        .and_then(|()| fs::set_permissions(&path, Permissions::from_mode(0o600)))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Every file below `dir` with its bytes.
fn contents(dir: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let mut files = BTreeMap::new();
    let mut open = vec![dir.to_owned()];
    while let Some(dir) = open.pop() {
        for entry in fs::read_dir(&dir).map_err(text)? {
            let path = entry.map_err(text)?.path();
            if path.is_dir() {
                open.push(path);
            } else {
                files.insert(path.clone(), read(&path)?);
            }
        }
    }
    Ok(files)
}

/// What the verifying process says before it ends with `exit_code`.
#[derive(Deserialize, Serialize)]
struct Verdict {
    exit_code: u8,
    refusal_code: Option<String>,
    /// The §33.5 outcome, or null if an input could not be read at all.
    outcome: Option<String>,
    /// The outcome and everything else that the gate predicts of it.
    found: String,
    message: Option<String>,
    report: Value,
}

fn forecast_words(report: &ForecastReplayReport) -> String {
    let scores = report.scores().iter().map(|s| {
        let (author, opportunity) = (&s.author, &s.opportunity);
        format!("{author} on {opportunity} {}, gain {}; ", s.brier, s.gain)
    });
    format!("{}refused {}", scores.collect::<String>(), report.refused())
}

fn resource_words(report: &ResourceReplayReport) -> String {
    let stocks = report.balances().values().map(|stock| {
        let (opening, left) = (stock.opening.value(), stock.physical.value());
        let reserved = stock.reserved.value();
        format!("{} {opening} to {left}, {reserved} reserved, ", stock.unit)
    });
    format!("{}tickets {}", stocks.collect::<String>(), report.tickets())
}

fn verified(
    journal: &JournalReplayReport,
    words: &str,
    report: &impl Serialize,
) -> Result<Verdict, String> {
    let outcome = format!("{:?}", journal.disposition());
    let end = journal.terminal().ok_or("an empty journal")?;
    let found = format!(
        "{outcome} at {}: {words}; frames {}, retries {}",
        end.head.as_str(),
        end.sequence.value() + 1,
        journal.aliases()
    );
    Ok(Verdict {
        exit_code: 0,
        refusal_code: None,
        outcome: Some(outcome),
        found,
        message: None,
        report: serde_json::to_value(report).map_err(text)?,
    })
}

/// `verify REPORTER WITNESS`: replay what the reporter handed over against what the witness kept.
fn verify(reporter: &Path, witness: &Path) -> Result<ExitCode, String> {
    let journal = read(&reporter.join(JOURNAL))?;
    let trust = load_trust_root(&witness.join(TRUST), REPLAY_BUDGET)
        .map_err(|error| format!("{TRUST}: {error:?}"))?;
    let expected = decode_expectation(&read(&witness.join(EXPECTATION))?).map_err(text)?;
    let checkpoint = match fs::read(witness.join(CHECKPOINT)) {
        Ok(raw) => Some(decode_checkpoint(&raw).map_err(text)?),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(format!("{CHECKPOINT}: {error}")),
    };
    let checkpoint = checkpoint.as_ref();

    let checked = if witness.join(PANEL).exists() {
        let panel = decode_forecast_input(&read(&witness.join(PANEL))?).map_err(text)?;
        let releases = decode_forecast_input(&read(&witness.join(RELEASES))?).map_err(text)?;
        let scores = decode_forecast_input(&read(&reporter.join(SCORECARD))?).map_err(text)?;
        verify_forecast_replay(
            &journal, &expected, &trust, checkpoint, &panel, &releases, &scores,
        )
        .map(|report| verified(report.journal(), &forecast_words(&report), &report))
    } else {
        let configuration =
            decode_resource_configuration(&read(&witness.join(CONFIGURATION))?).map_err(text)?;
        let digest = configuration.digest().map_err(text)?;
        verify_resource_replay(
            &journal,
            &expected,
            &trust,
            checkpoint,
            &configuration,
            &digest,
        )
        .map(|report| verified(report.journal(), &resource_words(&report), &report))
        .map_err(ForecastReplayError::from)
    };
    let verdict = match checked {
        Ok(verdict) => verdict?,
        Err(error) => {
            let outcome = error.outcome().map(str::to_owned);
            let mut found = outcome.clone().unwrap_or_else(|| text(&error));
            if checkpoint.is_none() {
                // Without a witness the journal is still whole, and that is all that anybody can say of it.
                let alone =
                    verify_journal_replay(&journal, &expected, &trust, None).map_err(text)?;
                found = format!("{found}, {:?}", alone.disposition());
            }
            Verdict {
                exit_code: error.exit_code(),
                refusal_code: Some(error.code().into()),
                outcome,
                found,
                message: Some(text(error)),
                report: Value::Null,
            }
        }
    };
    let line = serde_json::to_string(&verdict).map_err(text)?;
    writeln!(std::io::stdout(), "{line}").map_err(text)?;
    Ok(ExitCode::from(verdict.exit_code))
}

struct Battery {
    given: Given,
}

impl Battery {
    fn open(tree: &Path) -> Result<Self, String> {
        let path = tree.join(GIVEN);
        let given = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let given = toml::from_str(&given).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self { given })
    }

    fn records(&self, journal: &str) -> Result<Vec<&Record>, String> {
        let names = self.given.journals.get(journal);
        names
            .ok_or_else(|| format!("no journal `{journal}`"))?
            .iter()
            .map(|name| {
                let record = self.given.records.get(name);
                record.ok_or_else(|| format!("no record `{name}`"))
            })
            .collect()
    }

    fn context(&self) -> Result<JournalContext, String> {
        let scope = &self.given.scope;
        JournalContext::new(
            &scope.cell,
            SimRunId::new(&scope.run).map_err(text)?,
            SimWorldId::new(&scope.world).map_err(text)?,
            EvidenceCutId::new(&scope.cut).map_err(text)?,
        )
        .map_err(text)
    }

    /// The shipment's opening stock for the ledger, which has to write it down as the fixture does.
    fn reservation(&self) -> Result<ReservationConfig, String> {
        let given = &self.given.reservation;
        let parsed: ResourceConfiguration = serde_json::from_value(given.clone()).map_err(text)?;
        let scope: ReservationScope =
            serde_json::from_value(given["scope"].clone()).map_err(text)?;
        let resources = parsed.resources.values().map(|r| {
            let unit = UnitId::new(&r.unit).map_err(text)?;
            ResourceSpec::new(&r.id, unit, &r.quantum, r.opening.value()).map_err(text)
        });
        let resources = resources.collect::<Result<Vec<_>, String>>()?;
        let config = ReservationConfig::new(self.context()?, scope, resources).map_err(text)?;
        if config.configuration_bytes().map_err(text)? != canonical(given)? {
            return Err("the ledger writes the reservation down in another way".into());
        }
        Ok(config)
    }

    /// The export of a journal that the reporter's ledger really committed, and whether the ledger kept its promises:
    /// the same request again adds no frame and gets the first answer, a known transition under a new name is an alias,
    /// and the export leaves every file of the cell as it was.
    fn committed(
        &self,
        journal: &str,
        stock: Option<&ReservationConfig>,
    ) -> Result<(JournalReplayBundle, bool), String> {
        let folder = private_folder()?;
        let dir = folder.path().join("cell");
        let cell = Cell::open(&dir, self.context()?, JournalLimits::default()).map_err(text)?;
        let mut writer = cell.claim_writer().map_err(text)?;
        let mut answers = BTreeMap::new();
        let mut done = BTreeSet::new();
        let mut tip = None;
        let mut sound = true;
        for record in self.records(journal)? {
            let committed = writer
                .commit(
                    tip.as_ref(),
                    &record.request()?,
                    |journal, request| match stock {
                        Some(stock) => {
                            let limits = ReservationLimits::default();
                            let budget = DecodeBudget::standard();
                            admit_reservation(stock, journal, request, limits, budget)
                        }
                        None if record.refused => Ok(FrameDisposition::Refused),
                        None => Ok(FrameDisposition::Committed),
                    },
                )
                .map_err(text)?;
            sound &= match answers.get(&record.occurrence) {
                Some(first) => {
                    committed.kind == AppendKind::ExactRetry
                        && *first == committed.result
                        && tip.as_ref() == Some(&committed.tip)
                }
                None if done.contains(&record.transition) => committed.kind == AppendKind::Alias,
                None => committed.kind == AppendKind::Original,
            };
            if !record.refused {
                done.insert(&record.transition);
            }
            answers
                .entry(&record.occurrence)
                .or_insert(committed.result);
            tip = Some(committed.tip);
        }
        drop(writer);

        let before = contents(&dir)?;
        let binding = ReplayBinding {
            build: blake3_wire_digest(b"synthetic build"),
            interpretation: blake3_wire_digest(b"synthetic rules"),
            class: self.given.scope.class,
            target: TARGET.into(),
            synthetic: true,
        };
        let journal = cell.read().map_err(text)?;
        let bundle = JournalReplayBundle::from_verified(&journal, binding).map_err(text)?;
        sound &= contents(&dir)? == before;
        Ok((bundle, sound))
    }

    /// Let the three parties do their part, and report what the verifying process said.
    fn check(&self, case: &Case) -> Result<Finding, String> {
        let stock = match case.scores {
            Some(_) => None,
            None => Some(self.reservation()?),
        };
        let export = |bundle: &JournalReplayBundle| bundle.to_canonical_bytes().map_err(text);

        // The reporter.
        let reporter = private_folder()?;
        let (mut shown, mut sound) = self.committed(&case.shown, stock.as_ref())?;
        if let Some(other) = &case.payloads {
            let (other, _) = self.committed(other, stock.as_ref())?;
            for (record, other) in shown.records.iter_mut().zip(other.records) {
                record.payload_hex = other.payload_hex;
            }
        }
        keep(&reporter, JOURNAL, &export(&shown)?)?;
        if let Some(scores) = &case.scores {
            let scores = self.given.scores.get(scores).ok_or("no such scorecard")?;
            keep(&reporter, SCORECARD, &canonical(scores)?)?;
        }

        // The witness.
        let witness = private_folder()?;
        let signed = match &case.signed {
            Some(signed) => {
                let (signed, kept) = self.committed(signed, stock.as_ref())?;
                sound &= kept;
                Some(signed)
            }
            None => None,
        };
        let roots = self.witness(&witness, case, &shown, signed.as_ref())?;

        // The verifier.
        let program = std::env::current_exe().map_err(text)?;
        let said = Command::new(program)
            .arg("verify")
            .args([reporter.path(), witness.path()])
            .env_clear()
            .output()
            .map_err(text)?;
        let verdict: Verdict = serde_json::from_slice(&said.stdout)
            .map_err(|_| String::from_utf8_lossy(&said.stderr).trim().to_owned())?;
        let receipt = match &verdict.report {
            Value::Null => None,
            report => Some(blake3_wire_digest(&canonical(report)?)),
        };
        let head = shown.terminal.as_ref().map(|end| &end.head);
        Ok(Finding {
            exit_code: verdict.exit_code.into(),
            holds: sound && said.status.code() == Some(verdict.exit_code.into()),
            report: json!({
                "expected": case.outcome,
                "observed": verdict.outcome,
                "message": verdict.message,
                "roster_digest": roots.expected.roster.digest().map_err(text)?,
                "journal_head": head,
                "trust_root": roots.trust.trust_root_id,
                "producer_key": roots.trust.trusted_principals[0].key_id,
                "witness_key": roots.trust.trusted_witness_keys[0].key_id,
                "receipt_id": receipt,
                "verified": verdict.report,
            }),
            refusal_code: verdict.refusal_code,
            found: verdict.found,
        })
    }

    /// Fill the witness's folder. The roster has the fixture's fingerprints, and only the end of the journal comes from
    /// the reporter. Where nobody signed, the caller can only take that end as it is.
    fn witness(
        &self,
        folder: &TempDir,
        case: &Case,
        shown: &JournalReplayBundle,
        signed: Option<&JournalReplayBundle>,
    ) -> Result<Roots, String> {
        let trusted = |name: &str, key: &SigningKey| {
            Ok::<_, String>(TrustedPrincipalKey {
                principal: PrincipalId::new(name).map_err(text)?,
                key_id: format!("{name}-key"),
                algorithm: "ed25519".into(),
                public_key_hex: encode_hex(&key.verifying_key().to_bytes()),
            })
        };
        let key = SigningKey::from_bytes(&[2; 32]);
        let producer = trusted("synthetic-reporter", &SigningKey::from_bytes(&[1; 32]))?;
        let witness = trusted("synthetic-witness", &key)?;

        let scope = &self.given.scope;
        let world = json!({ "Sim": [scope.run, case.world.as_ref().unwrap_or(&scope.world)] });
        let context = json!({ "cell": scope.cell, "world": world, "cut": scope.cut });
        let mut names = BTreeSet::new();
        let listed = self.records(&case.listed)?.into_iter();
        let occurrences: Vec<_> = listed
            .filter(|record| names.insert(&record.occurrence))
            .map(|r| json!({ "occurrence": r.occurrence, "fingerprint": r.fingerprint }))
            .collect();
        let expected: JournalReplayExpectation = serde_json::from_value(json!({
            "schema": REPLAY_EXPECTATION_SCHEMA,
            "producer": producer.principal,
            "context": context,
            "binding": shown.binding,
            "terminal": signed.unwrap_or(shown).terminal,
            "roster": { "schema": WITNESS_ROSTER_SCHEMA, "context": context, "occurrences": occurrences },
            "requested_class": case.class.unwrap_or(scope.class),
            "replay_target": TARGET,
            "chronology": null,
        }))
        .map_err(text)?;
        keep(folder, EXPECTATION, &canonical(&expected)?)?;

        if let Some(signed) = signed {
            let mut checkpoint = WitnessCheckpoint {
                schema: CHECKPOINT_SCHEMA.into(),
                producer: producer.principal.clone(),
                witness: witness.principal.clone(),
                journal_digest: blake3_wire_digest(&signed.to_canonical_bytes().map_err(text)?),
                roster_digest: expected.roster.digest().map_err(text)?,
                terminal: expected.terminal.clone(),
                intake_upper: case.intake,
                signature: BundleSignature {
                    algorithm: "ed25519".into(),
                    key_id: witness.key_id.clone(),
                    signature_hex: String::new(),
                },
            };
            let signature = key.sign(&checkpoint.signing_preimage().map_err(text)?);
            checkpoint.signature.signature_hex = encode_hex(&signature.to_bytes());
            keep(folder, CHECKPOINT, &canonical(&checkpoint)?)?;
        }

        match &case.releases {
            Some(releases) => {
                let releases = self
                    .given
                    .releases
                    .get(releases)
                    .ok_or("no such releases")?;
                keep(folder, PANEL, &canonical(&self.given.panel)?)?;
                keep(folder, RELEASES, &canonical(releases)?)?;
            }
            None => {
                let mut configuration = self.given.reservation.clone();
                configuration["world"] = world;
                keep(folder, CONFIGURATION, &canonical(&configuration)?)?;
            }
        }

        let trust = TrustRoot {
            schema: TRUST_ROOT_SCHEMA_V1.into(),
            trust_root_id: "synthetic-witness-root".into(),
            verifier_principal: PrincipalId::new("synthetic-verifier").map_err(text)?,
            external_provenance: None,
            trusted_principals: vec![producer],
            trusted_witness_keys: vec![witness],
            stages: Vec::new(),
        };
        keep(folder, TRUST, &canonical(&trust)?)?;
        Ok(Roots { expected, trust })
    }

    /// The identities of the roster, the panel and the releases of the first case, as the verifying process read them.
    fn roots(&self) -> Result<Finding, String> {
        let mut finding = self.check(self.given.cases.first().ok_or("no case")?)?;
        let used = |pointer: &str| {
            let digest = finding.report.pointer(pointer).and_then(Value::as_str);
            digest.unwrap_or("unknown").to_owned()
        };
        finding.found = format!(
            "roster {}, panel {}, releases {}",
            used("/verified/journal/roster_digest"),
            used("/verified/panel_digest"),
            used("/verified/archive_digest")
        );
        Ok(finding)
    }
}

/// What the witness provisioned, for the log.
struct Roots {
    expected: JournalReplayExpectation,
    trust: TrustRoot,
}

impl Cases for Battery {
    const MODE: &'static str = "gate-auth-04-m0-v1";

    fn names(&self) -> Vec<String> {
        let cases = self.given.cases.iter().map(|case| case.name.clone());
        std::iter::once(ROOTS.to_owned()).chain(cases).collect()
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        if name == ROOTS {
            return self.roots();
        }
        let case = self.given.cases.iter().find(|case| case.name == name);
        self.check(case.ok_or_else(|| format!("no case `{name}`"))?)
    }
}

fn main() -> ExitCode {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    if let [word, reporter, witness] = words.as_slice()
        && word == "verify"
    {
        return verify(Path::new(reporter), Path::new(witness)).unwrap_or_else(|message| {
            eprintln!("{message}");
            ExitCode::from(5)
        });
    }
    external_case::run(&[], |options: Options| {
        Battery::open(&options.tree).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
