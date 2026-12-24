#![forbid(unsafe_code)]
//! GATE-FCST-01 M0 (BD-020) for `tests/e2e/lib/battery.sh` and for the verifier's rerun. `xtask::external_case`
//! describes the options, and the inputs are in `gate-fcst-01/cases.toml`.
//!
//! `original-tape` imports the tape that BD-048 captured on Day 1 and sealed. Every other case is made for this test and
//! has three parties:
//! - the forecaster commits to three forecasts and hands over a tape folder (§11.4), in most negative cases with one
//!   change that the witness did not sign;
//! - the witness has a test key. It signs a record of every commitment, the manifest that Bitcoin carries and what the
//!   archive holds of each release;
//! - the registry reads the folder and the witness's trust file and keeps a store of its own. That is opened from disk
//!   again before every release, as the next command would find it.
//!
//! `fcst_case tapes TREE FOLDER` writes the files of every case for commands that take them: `trust.json`, and per case
//! `<case>/tape` and `<case>/release-<n>.json` with its artifact.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::forecast_registry::{
    CODEC_VERSION, COMMITMENT_SIGNING_PURPOSE, DIGEST_ALGORITHM, Day1TapeHeader,
    FORECAST_TAPE_HEADER_SCHEMA, ForecastRegistryError, ForecastTapeStore, IntakeWitnessRecord,
    MirrorSnapshotOutcome, PUBLICATION_SIGNING_PURPOSE, PublicationWitnessRecord, RawTapeEntry,
    ResolutionReceipt, TapeEntryIndex, TapeTrustStatus, TimeProofSource,
    WITNESS_KEY_PREFIX_ED25519, WITNESS_SIGNATURE_ALGORITHM_ED25519, WitnessSignature,
    WitnessTrustConfig, audit_roster_coverage, canonical_forecast_lanes_digest,
    load_external_witness_trust_config, read_bd048_tape_dir, register_gate_fcst_03_dot_monitor,
};
use fquarry_wire::WireDigest;
use fquarry_wire::commitment_log::{
    CommitmentKind, CommitmentManifest, TIME_EVIDENCE_SCHEMA, TimeEvidence, commitment_entry,
};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::hex::{HexBytes, encode_hex};
use fquarry_wire::time_anchor::{ANCHOR_POLICY, TimeAnchorProof};
use serde::Deserialize;
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::canonical::{Digest, to_canonical_json_bytes};
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-fcst-01/cases.toml";
const PROOF: &str = "crates/fquarry-ledger/examples/gate_fcst_01_time_proof.json";
/// The original tape and the witness that BD-048 used for it.
const DAY1_TAPE: &str = "registries/day1_tape";
const DAY1_TRUST: &str = "registries/witness_trust.json";
const ORIGINAL: &str = "original-tape";
const PROVISIONED: &str = "provisioned-tape";
const MONITOR: &str = "dot-monitor";
const TRUST: &str = "trust.json";
const TAPE: &str = "tape";
const STORE: &str = "store";
/// The witness of the fixture. It signs nothing else.
const WITNESS_KEY: [u8; 32] = [0x21; 32];
const OTHER_INPUTS: &str = r#"{"as_of":"2026-12-31"}"#;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    trust: Trust,
    proof: Stamp,
    roster: Value,
    commitment: Says,
    forecasts: Vec<Forecast>,
    monitor: Monitor,
    tapes: Vec<Dates>,
    releases: BTreeMap<String, Release>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trust {
    id: String,
    principal: String,
}

/// What Bitcoin carries, and the moment before which it did.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    subject: String,
    upper_bound: PosixNanos,
}

/// What every commitment says besides its roster row.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Says {
    schema: String,
    author: String,
    /// By lead class.
    segments: BTreeMap<String, String>,
    model: String,
    inputs: String,
    known_from: String,
    valid_at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Forecast {
    distribution: String,
    baseline: String,
}

/// The plan's other numbers for the monitor are for whoever derives the answer. The registry has to know them itself.
#[derive(Deserialize)]
struct Monitor {
    audited_items: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dates {
    name: String,
    /// For all its forecasts, in place of those in `Says`.
    segment: Option<String>,
    intake_deadline: String,
    earliest_disclosure: String,
    known_until: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    opportunity: String,
    cell: String,
    edition: String,
    first_print_available: bool,
    disclosed: PosixNanos,
    value: String,
}

impl Release {
    fn artifact(&self) -> Vec<u8> {
        format!(r#"{{"actual_value_scaled":"{}"}}"#, self.value).into_bytes()
    }
}

/// The fixture says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    tape: Option<String>,
    change: Option<Change>,
    #[serde(default)]
    releases: Vec<String>,
    #[serde(default)]
    audit: bool,
    refused: Option<Refused>,
    /// What the case has to come to. The stage holds it, and the program only prints what it found.
    #[serde(rename = "outcome")]
    _outcome: Option<String>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Change {
    NoTrustFile,
    OtherInputs,
    OtherForecast,
    WitnessOfTheNextRow,
    LastRowOmitted,
    NoTimeProof,
    ProofOfAnotherDay,
    EarlierTime,
    OtherReleaseWitnessed,
    ReleaseUnwitnessed,
    FirstPrintDenied,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Refused {
    /// Several refusals share a code, so each has to give this reason.
    because: String,
    #[serde(rename = "step")]
    _step: String,
    #[serde(rename = "code")]
    _code: u16,
}

fn text(error: impl Display) -> String {
    error.to_string()
}

fn wire(bytes: &[u8]) -> Result<WireDigest, String> {
    WireDigest::parse_hex(&Digest::of_bytes(bytes).to_hex()).map_err(text)
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn private_folder() -> Result<TempDir, String> {
    tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir()
        .map_err(text)
}

/// The bytes of every file below `folder`.
fn contents(folder: &Path) -> Result<BTreeSet<Vec<u8>>, String> {
    let mut files = BTreeSet::new();
    let mut open = vec![folder.to_owned()];
    while let Some(folder) = open.pop() {
        for entry in fs::read_dir(&folder).map_err(text)? {
            let path = entry.map_err(text)?.path();
            if path.is_dir() {
                open.push(path);
            } else {
                files.insert(fs::read(&path).map_err(text)?);
            }
        }
    }
    Ok(files)
}

fn stream(role: &str, bytes: &str) -> Value {
    let digest = Digest::of_bytes(bytes.as_bytes()).to_hex();
    json!({ "role": role, "byte_len": bytes.len(), "blake3": digest })
}

/// What the forecaster hands over, with the opportunity of each forecast.
struct Tape {
    roster: Vec<u8>,
    entries: Vec<(String, RawTapeEntry)>,
}

impl Tape {
    /// The folder that a sealed tape is (§11.4).
    fn write(&self, folder: &Path, trust: &WitnessTrustConfig) -> Result<(), String> {
        write(&folder.join("roster.json"), &self.roster)?;
        let mut index = Vec::new();
        for (opportunity, entry) in &self.entries {
            let forecast = format!("commitments/{opportunity}");
            let paths = [
                ("commitment.json", &entry.commitment_raw_bytes),
                ("distribution.bin", &entry.distribution_bytes),
                ("baseline.bin", &entry.baseline_bytes),
                ("as_of_inputs.bin", &entry.input_bytes),
            ];
            for (name, bytes) in paths {
                write(&folder.join(&forecast).join(name), bytes)?;
            }
            let witness = format!("witnesses/{opportunity}.json");
            write(&folder.join(&witness), &entry.witness_raw_bytes)?;
            if let Some(evidence) = &entry.time_evidence {
                let path = format!("witnesses/{opportunity}.time.json");
                write(&folder.join(path), evidence)?;
            }
            index.push(TapeEntryIndex {
                opportunity: opportunity.clone(),
                kind: "commitment".into(),
                manifest_path: format!("{forecast}/commitment.json"),
                manifest_digest: wire(&entry.commitment_raw_bytes)?,
                witness_path: Some(witness),
                witness_digest: Some(wire(&entry.witness_raw_bytes)?),
                distribution_path: Some(format!("{forecast}/distribution.bin")),
                baseline_path: Some(format!("{forecast}/baseline.bin")),
                input_path: Some(format!("{forecast}/as_of_inputs.bin")),
            });
        }
        let committed = index.len() as u64;
        let header = Day1TapeHeader {
            schema: FORECAST_TAPE_HEADER_SCHEMA.into(),
            codec_version: CODEC_VERSION.into(),
            digest_algorithm: DIGEST_ALGORITHM.into(),
            lanes_file_digest: canonical_forecast_lanes_digest(),
            roster_digest: wire(&self.roster)?,
            synthetic: false,
            trust_status: TapeTrustStatus::for_roster(false, Some(trust)),
            due_rows: committed,
            committed_rows: committed,
            disposition_rows: 0,
            open_rows: 0,
            entries: index,
        };
        write(
            &folder.join("tape_header.json"),
            &to_canonical_json_bytes(&header)?,
        )
    }
}

struct Battery {
    tree: PathBuf,
    given: Given,
    cut: EvidenceCutId,
    key: SigningKey,
    trust: WitnessTrustConfig,
    /// The commitments of all tapes, which is what was stamped.
    manifest: CommitmentManifest,
    proof: TimeAnchorProof,
}

/// What a case came to.
enum End {
    Outcome(String),
    /// The step that refused it, why, and what is left then.
    Refused(&'static str, ForecastRegistryError, String),
}

impl Battery {
    fn open(tree: &Path, cut: &str) -> Result<Self, String> {
        let read = |path: &str| fs::read(tree.join(path)).map_err(|e| format!("{path}: {e}"));
        let given = String::from_utf8(read(GIVEN)?).map_err(text)?;
        let given: Given = toml::from_str(&given).map_err(|e| format!("{GIVEN}: {e}"))?;
        let key = SigningKey::from_bytes(&WITNESS_KEY);
        let public = encode_hex(key.verifying_key().as_bytes());
        let trust = WitnessTrustConfig {
            trust_root_id: given.trust.id.clone(),
            witness_principal: given.trust.principal.clone(),
            verification_endpoint_or_key: format!("{WITNESS_KEY_PREFIX_ED25519}{public}"),
            synthetic_fixture_only: false,
            anchor_policy: ANCHOR_POLICY,
        };

        let mut entries = Vec::new();
        for dates in &given.tapes {
            for commitment in documents(&given, dates)?.1 {
                entries.push(entry(&to_canonical_json_bytes(&commitment)?));
            }
        }
        let manifest = CommitmentManifest::after(None, entries).map_err(text)?;
        let subject = manifest.subject().map_err(text)?.to_string();
        if subject != given.proof.subject {
            return Err(format!(
                "the commitments of {GIVEN} give the manifest {subject}, which nobody stamped"
            ));
        }
        Ok(Self {
            tree: tree.to_owned(),
            cut: EvidenceCutId::new(cut).map_err(text)?,
            key,
            trust,
            manifest,
            proof: TimeAnchorProof::decode(&read(PROOF)?).map_err(text)?,
            given,
        })
    }

    fn sign(&self, message: &[u8]) -> WitnessSignature {
        WitnessSignature {
            algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
            signature_hex: encode_hex(&self.key.sign(message).to_bytes()),
        }
    }

    /// What the witness hands out for a commitment: its record, which states a time, and the evidence for that.
    fn witnessed(
        &self,
        opportunity: &str,
        commitment: &[u8],
        manifest: &CommitmentManifest,
        time: PosixNanos,
    ) -> Result<(Vec<u8>, Vec<u8>), String> {
        let signed = self.key.sign(&manifest.signing_preimage().map_err(text)?);
        let evidence = TimeEvidence {
            schema: TIME_EVIDENCE_SCHEMA.into(),
            manifest: manifest.clone(),
            manifest_signature: HexBytes(signed.to_bytes()),
            salt: salt(commitment),
            proof: self.proof.clone(),
        };
        let proof = evidence.proof.digest().map_err(text)?.to_string();
        let mut record = IntakeWitnessRecord {
            witness_id: format!("wit.{opportunity}"),
            witness_principal: self.trust.witness_principal.clone(),
            trust_root_id: self.trust.trust_root_id.clone(),
            commitment_digest: wire(commitment)?,
            purpose: COMMITMENT_SIGNING_PURPOSE.into(),
            time_proof_source: TimeProofSource::IndependentWitness,
            upper_time_bound_ns: Some(time),
            proof_digest: WireDigest::parse_hex(&proof).map_err(text)?,
            signature: None,
        };
        record.signature = Some(self.sign(&record.signing_preimage().map_err(text)?));
        let evidence = evidence.to_bytes().map_err(text)?;
        Ok((to_canonical_json_bytes(&record)?, evidence))
    }

    /// The tape of a case. Every change is made after the witness has signed.
    fn tape(&self, name: Option<&str>, change: Option<Change>) -> Result<Tape, String> {
        let name = name.unwrap_or("main");
        let dates = self.given.tapes.iter().find(|tape| tape.name == name);
        let dates = dates.ok_or_else(|| format!("no tape `{name}`"))?;
        let (roster, mut commitments) = documents(&self.given, dates)?;
        let time = self.given.proof.upper_bound;
        let mut entries = Vec::new();
        for (commitment, forecast) in commitments.iter().zip(&self.given.forecasts) {
            let opportunity = word(commitment, "opportunity")?;
            let commitment = to_canonical_json_bytes(commitment)?;
            let (record, evidence) =
                self.witnessed(&opportunity, &commitment, &self.manifest, time)?;
            entries.push((
                opportunity,
                RawTapeEntry {
                    commitment_raw_bytes: commitment,
                    distribution_bytes: forecast.distribution.clone().into_bytes(),
                    baseline_bytes: forecast.baseline.clone().into_bytes(),
                    input_bytes: self.given.commitment.inputs.clone().into_bytes(),
                    witness_raw_bytes: record,
                    time_evidence: Some(evidence),
                },
            ));
        }

        let second = entries.get(1).map(|(_, entry)| entry.clone());
        let (opportunity, first) = entries.first_mut().ok_or("no forecast")?;
        match change {
            Some(Change::OtherInputs) => {
                let commitment = commitments.first_mut().ok_or("no commitment")?;
                commitment["input_manifest"] = stream("as_of_inputs", OTHER_INPUTS);
                first.commitment_raw_bytes = to_canonical_json_bytes(commitment)?;
                first.input_bytes = OTHER_INPUTS.into();
            }
            Some(Change::OtherForecast) => {
                let digit = first
                    .distribution_bytes
                    .iter()
                    .rposition(u8::is_ascii_digit);
                first.distribution_bytes[digit.ok_or("no digit")?] ^= 1; // 0 and 1, 2 and 3, and so on
            }
            Some(Change::WitnessOfTheNextRow) => {
                let second = second.ok_or("no second forecast")?;
                first.witness_raw_bytes = second.witness_raw_bytes;
                first.time_evidence = second.time_evidence;
            }
            Some(Change::NoTimeProof) => first.time_evidence = None,
            Some(Change::ProofOfAnotherDay) => {
                let entries = vec![entry(&first.commitment_raw_bytes)];
                let next = CommitmentManifest::after(Some(&self.manifest), entries);
                let (record, evidence) = self.witnessed(
                    opportunity,
                    &first.commitment_raw_bytes,
                    &next.map_err(text)?,
                    time,
                )?;
                (first.witness_raw_bytes, first.time_evidence) = (record, Some(evidence));
            }
            Some(Change::EarlierTime) => {
                let earlier = PosixNanos(time.as_nanos() - 1_000_000_000);
                let (record, _) = self.witnessed(
                    opportunity,
                    &first.commitment_raw_bytes,
                    &self.manifest,
                    earlier,
                )?;
                first.witness_raw_bytes = record;
            }
            Some(Change::LastRowOmitted) => {
                entries.pop();
            }
            // The importer's and the releases' changes.
            Some(
                Change::NoTrustFile
                | Change::OtherReleaseWitnessed
                | Change::ReleaseUnwitnessed
                | Change::FirstPrintDenied,
            )
            | None => {}
        }
        Ok(Tape {
            roster: to_canonical_json_bytes(&roster)?,
            entries,
        })
    }

    /// What the witness signs about a release.
    fn publication(&self, release: &Release) -> Result<PublicationWitnessRecord, String> {
        let mut record = PublicationWitnessRecord {
            witness_id: format!("pub.{}.{}", release.cell, release.edition),
            witness_principal: self.trust.witness_principal.clone(),
            trust_root_id: self.trust.trust_root_id.clone(),
            opportunity: release.opportunity.clone(),
            cell: release.cell.clone(),
            artifact_digest: wire(&release.artifact())?,
            edition: release.edition.clone(),
            first_print_available: release.first_print_available,
            purpose: PUBLICATION_SIGNING_PURPOSE.into(),
            time_proof_source: TimeProofSource::IndependentWitness,
            earliest_disclosure_lower_bound_ns: Some(release.disclosed),
            // Names no proof: the registry checks who signed a release, not yet how they knew (OPEN-FCST-1).
            proof_digest: wire(b"")?,
            signature: None,
        };
        record.signature = Some(self.sign(&record.signing_preimage().map_err(text)?));
        Ok(record)
    }

    /// A release as the archive hands it to the registry, and its bytes.
    fn release(
        &self,
        name: &str,
        change: Option<Change>,
    ) -> Result<(MirrorSnapshotOutcome, Vec<u8>), String> {
        let find = |name: &str| {
            let release = self.given.releases.get(name);
            release.ok_or_else(|| format!("no release `{name}`"))
        };
        let release = find(name)?;
        let signed = self.publication(match change {
            Some(Change::OtherReleaseWitnessed) => find("archive")?,
            _ => release,
        })?;
        let rows = self.given.roster["rows"].as_array().ok_or("no rows")?;
        let row = rows
            .iter()
            .find(|row| row["opportunity"] == release.opportunity.as_str());
        let artifact = release.artifact();
        let snapshot = MirrorSnapshotOutcome {
            opportunity: release.opportunity.clone(),
            lane: word(row.ok_or("a release of no row")?, "lane")?,
            edition: release.edition.clone(),
            artifact_digest: wire(&artifact)?,
            cell: release.cell.clone(),
            publication_witness_id: signed.witness_id.clone(),
            publication_witness: (change != Some(Change::ReleaseUnwitnessed)).then_some(signed),
            earliest_disclosure_lower_bound_ns: Some(release.disclosed),
            first_print_available: release.first_print_available
                && change != Some(Change::FirstPrintDenied),
            actual_value_scaled: Some(release.value.parse::<i128>().map_err(text)?),
            input_ancestor_upper_bound_ns: None,
        };
        Ok((snapshot, artifact))
    }

    /// The releases of a case. A change of a release applies to the last one.
    fn releases(&self, case: &Case) -> Result<Vec<(MirrorSnapshotOutcome, Vec<u8>)>, String> {
        let last = case.releases.len();
        let releases = case.releases.iter().zip(1..);
        releases
            .map(|(name, number)| self.release(name, case.change.filter(|_| number == last)))
            .collect()
    }

    /// Write the files of a case below `folder`. The trust file is beside the tape, never in it.
    fn lay_out(&self, folder: &Path, tape: &Tape) -> Result<(), String> {
        tape.write(&folder.join(TAPE), &self.trust)?;
        write(&folder.join(TRUST), &to_canonical_json_bytes(&self.trust)?)
    }

    /// Import a tape folder into a new store.
    fn import(
        &self,
        tape: &Path,
        trust: Option<&Path>,
        store: &Path,
    ) -> Result<WitnessTrustConfig, ForecastRegistryError> {
        let trust = load_external_witness_trust_config(trust, None, false, "RL-AGG-03")?;
        let tape = read_bd048_tape_dir(tape, &trust, false, None)?;
        ForecastTapeStore::import_or_verify(store, &tape, &trust, &self.cut, false, None)?;
        Ok(trust)
    }

    fn end(&self, case: &Case, tape: &Tape) -> Result<End, String> {
        let folder = private_folder()?;
        let folder = folder.path();
        self.lay_out(folder, tape)?;
        let (file, store) = (folder.join(TRUST), folder.join(STORE));
        let told = (case.change != Some(Change::NoTrustFile)).then_some(file.as_path());
        let trust = match self.import(&folder.join(TAPE), told, &store) {
            Ok(trust) => trust,
            Err(error) => {
                let stored = store.exists();
                let left = if stored {
                    "a store is left"
                } else {
                    "nothing is stored"
                };
                return Ok(End::Refused("import", error, left.into()));
            }
        };

        let open = || ForecastTapeStore::open_existing(&store).map_err(text);
        let mut last = None;
        for (snapshot, artifact) in self.releases(case)? {
            let mut store = open()?;
            let before = store.state().clone();
            match store.resolve_against_snapshot(&snapshot, &artifact, &trust, false) {
                Ok(receipt) => last = Some(receipt),
                Err(error) => {
                    let mut store = open()?;
                    let closed = before.receipts.get(&snapshot.opportunity);
                    let left = if store.state() != &before {
                        "the refused release changed the store".into()
                    } else if let Some(receipt) = closed {
                        format!("the row stays {:?}", receipt.closure)
                    } else {
                        let (first, artifact) = self.release("first", None)?;
                        match store.resolve_against_snapshot(&first, &artifact, &trust, false) {
                            Ok(receipt) => format!("the first print still {}", scores(&receipt)),
                            Err(error) => format!("the first print is refused too: {error}"),
                        }
                    };
                    return Ok(End::Refused("resolve", error, left));
                }
            }
        }

        let store = open()?;
        let state = store.state();
        if !case.audit {
            let receipt = last.ok_or("neither a release nor an audit")?;
            return Ok(End::Outcome(resolved(&receipt)));
        }
        let count = audit_roster_coverage(state, None, false).map_err(text)?;
        let count = format!(
            "{} of {} due rows closed",
            count.closed_dispositions, count.due_roster_rows
        );
        Ok(match audit_roster_coverage(state, None, true) {
            Err(error) => End::Refused("audit", error, count),
            Ok(_) => {
                let rows = state.roster.rows.iter();
                let closed: Vec<_> = rows
                    .map(|row| match state.dispositions.get(&row.opportunity) {
                        Some(disposition) => format!("{disposition:?}"),
                        None => "none".into(),
                    })
                    .collect();
                End::Outcome(format!("{count}: {}", closed.join(", ")))
            }
        })
    }

    /// What the registry keeps of the tape as it was stamped. Every byte string has to be in the store unchanged.
    fn provisioned(&self) -> Result<Finding, String> {
        let folder = private_folder()?;
        let folder = folder.path();
        let tape = self.tape(None, None)?;
        self.lay_out(folder, &tape)?;
        let store = folder.join(STORE);
        self.import(&folder.join(TAPE), Some(&folder.join(TRUST)), &store)
            .map_err(text)?;
        let store = ForecastTapeStore::open_existing(store).map_err(text)?;
        let state = store.state();
        let mut commitments = Vec::new();
        let mut times = BTreeSet::new();
        for row in &state.roster.rows {
            let kept = state.registrations.get(&row.opportunity);
            let kept = kept.ok_or_else(|| format!("{} is not registered", row.opportunity))?;
            commitments.push(kept.commitment.to_string());
            times.insert(kept.witness_upper_bound_ns.as_nanos().to_string());
        }

        let stored = contents(&folder.join(STORE))?;
        let holds = stored.contains(&tape.roster)
            && tape.entries.iter().all(|(_, entry)| {
                let streams = [
                    &entry.commitment_raw_bytes,
                    &entry.distribution_bytes,
                    &entry.baseline_bytes,
                    &entry.input_bytes,
                    &entry.witness_raw_bytes,
                ];
                streams
                    .into_iter()
                    .chain(&entry.time_evidence)
                    .all(|bytes| stored.contains(bytes))
            });
        Ok(Finding {
            exit_code: 0,
            refusal_code: None,
            found: format!(
                "roster {}, commitments {}, manifest {}, proven before {}",
                state.roster_digest,
                commitments.join(", "),
                self.manifest.subject().map_err(text)?,
                times.into_iter().collect::<Vec<_>>().join(" or ")
            ),
            holds,
            report: self.report(&tape, None)?,
        })
    }

    /// The original Day-1 tape, which BD-048 captured and sealed, with the trust file of its witness: what the registry
    /// records of every row, and that it keeps each file of the tape unchanged. Nothing is resolved at intake.
    fn original(&self) -> Result<Finding, String> {
        let folder = private_folder()?;
        let (tape, store) = (self.tree.join(DAY1_TAPE), folder.path().join(STORE));
        self.import(&tape, Some(&self.tree.join(DAY1_TRUST)), &store)
            .map_err(text)?;
        let opened = ForecastTapeStore::open_existing(&store).map_err(text)?;
        let state = opened.state();
        let rows = state.roster.rows.iter().map(|row| {
            let name = &row.opportunity;
            match state.registrations.get(name) {
                Some(kept) => format!(
                    "{name} {} before {}",
                    kept.commitment,
                    kept.witness_upper_bound_ns.as_nanos()
                ),
                None => format!("{name} without a forecast"),
            }
        });
        let rows = rows.collect::<Vec<_>>().join(", ");
        let count = audit_roster_coverage(state, None, false).map_err(text)?;

        let mut files = contents(&tape.join("commitments"))?;
        files.append(&mut contents(&tape.join("witnesses"))?);
        files.insert(fs::read(tape.join("roster.json")).map_err(text)?);
        let first = state.registrations.values().next().ok_or("no forecast")?;
        Ok(Finding {
            exit_code: 0,
            refusal_code: None,
            found: format!(
                "roster {}: {rows}; {} of {} due rows closed",
                state.roster_digest, count.closed_dispositions, count.due_roster_rows
            ),
            holds: count.is_original_capture
                && state.evidence_cut == self.cut
                && files.is_subset(&contents(&store)?),
            report: json!({
                "roster_digest": state.roster_digest,
                "commitment_digest": first.commitment,
                "witness_id": first.witness,
                "evidence_cut_id": state.evidence_cut,
            }),
        })
    }

    /// GATE-FCST-03: where the claim of skill in the DOT lane stands, and what the monitor answers to a promotion and to
    /// a score that nobody witnessed. No tape is involved.
    fn monitor(&self) -> Result<Finding, String> {
        let audited = self.given.monitor.audited_items;
        let monitor = register_gate_fcst_03_dot_monitor(audited).map_err(text)?;
        let answer = |witnessed| match monitor.evaluate_promotion_eligibility(witnessed) {
            Ok(()) => "granted",
            Err(error) => error.code(),
        };
        Ok(Finding {
            exit_code: 0,
            refusal_code: None,
            found: format!(
                "skill claim {}: {} of {} effective items audited, at least {} a month for {} months needed; \
                 promotion {}, score without a witness {}; a panel of {} passes with at most {}, then {}",
                monitor.skill_claim_status,
                monitor.audited_effective_items,
                monitor.target_effective_items,
                monitor.min_monthly_items_required,
                monitor.horizon_months,
                answer(true),
                answer(false),
                monitor.first_panel_n,
                monitor.first_panel_cutoff_j1,
                monitor.first_panel_cutoff_j2
            ),
            holds: (&*monitor.gate_id, &*monitor.lane, &*monitor.kill_rule)
                == ("GATE-FCST-03", "RL-AGG-04", "KILL-FCST-1")
                && !monitor.monitor_blocks_milestone,
            report: json!({
                "roster_digest": null,
                "commitment_digest": null,
                "witness_id": null,
                "evidence_cut_id": self.cut,
                "monitor": monitor,
            }),
        })
    }

    /// For the log. No digest covers it.
    fn report(
        &self,
        tape: &Tape,
        refusal: Option<&ForecastRegistryError>,
    ) -> Result<Value, String> {
        let (opportunity, first) = tape.entries.first().ok_or("no forecast")?;
        Ok(json!({
            "roster_digest": wire(&tape.roster)?,
            "commitment_digest": wire(&first.commitment_raw_bytes)?,
            "witness_id": format!("wit.{opportunity}"),
            "evidence_cut_id": self.cut,
            "refused_because": refusal.map(ForecastRegistryError::message),
            "next_action": refusal.map(ForecastRegistryError::next_action),
        }))
    }
}

/// Nothing in a fixture is secret, so each commitment is its own salt.
fn salt(commitment: &[u8]) -> HexBytes<32> {
    HexBytes(*Digest::of_bytes(commitment).as_bytes())
}

fn entry(commitment: &[u8]) -> HexBytes<32> {
    let digest = salt(commitment);
    commitment_entry(CommitmentKind::Forecast, &digest, &digest)
}

fn word(value: &Value, key: &str) -> Result<String, String> {
    let word = value[key].as_str();
    Ok(word.ok_or_else(|| format!("no `{key}`"))?.to_owned())
}

/// A tape's roster and the commitments of its forecasts (§11.4).
fn documents(given: &Given, dates: &Dates) -> Result<(Value, Vec<Value>), String> {
    let mut roster = given.roster.clone();
    let rows = roster["rows"].as_array_mut().ok_or("no rows")?;
    for row in rows {
        row["intake_deadline_ns"] = json!(dates.intake_deadline);
        row["earliest_disclosure_lower_bound_ns"] = json!(dates.earliest_disclosure);
    }
    let digest = Digest::of_bytes(&to_canonical_json_bytes(&roster)?).to_hex();
    let (says, rows) = (
        &given.commitment,
        roster["rows"].as_array().ok_or("no rows")?,
    );
    let commitments = rows.iter().zip(&given.forecasts).map(|(row, forecast)| {
        let of_its_class = row["lead_class"]
            .as_str()
            .and_then(|class| says.segments.get(class));
        json!({
            "schema": says.schema,
            "roster_digest": digest,
            "opportunity": row["opportunity"],
            "author": says.author,
            "lane": row["lane"],
            "segment": dates.segment.as_ref().or(of_its_class),
            "lead_class": row["lead_class"],
            "unit": row["publisher_unit"],
            "target_vintage": row["outcome_vintage"],
            "model": says.model,
            "distribution_manifest": stream("distribution", &forecast.distribution),
            "baseline": row["scoring_baseline"]["baseline_id"],
            "baseline_manifest": stream("baseline", &forecast.baseline),
            "input_manifest": stream("as_of_inputs", &says.inputs),
            "valid_at": says.valid_at,
            "known_at": { "lower_bound_ns": says.known_from, "upper_bound_ns": dates.known_until },
            "resolver": row["resolver"],
        })
    });
    let commitments = commitments.collect();
    Ok((roster, commitments))
}

fn shown(value: Option<impl Display>) -> String {
    value.map_or_else(|| "nothing".into(), |value| value.to_string())
}

fn scores(receipt: &ResolutionReceipt) -> String {
    format!(
        "scores {} against {}",
        shown(receipt.abs_error_forecast_scaled),
        shown(receipt.abs_error_baseline_scaled)
    )
}

fn resolved(receipt: &ResolutionReceipt) -> String {
    let numbers = [
        receipt.forecast_value_scaled.is_some(),
        receipt.actual_value_scaled.is_some(),
        receipt.abs_error_forecast_scaled.is_some(),
        receipt.abs_error_baseline_scaled.is_some(),
        receipt.scored,
    ];
    if numbers == [false; 5] {
        return format!("{:?}: score withheld", receipt.closure);
    }
    format!(
        "{:?}: misses {} by {}, the baseline by {}",
        receipt.closure,
        shown(receipt.actual_value_scaled),
        shown(receipt.abs_error_forecast_scaled),
        shown(receipt.abs_error_baseline_scaled)
    )
}

impl Cases for Battery {
    const MODE: &'static str = "gate-fcst-01-m0-v2";

    fn names(&self) -> Vec<String> {
        let cases = self.given.cases.iter().map(|case| case.name.clone());
        [ORIGINAL.to_owned(), PROVISIONED.to_owned()]
            .into_iter()
            .chain(cases)
            .chain([MONITOR.to_owned()])
            .collect()
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        match name {
            ORIGINAL => return self.original(),
            PROVISIONED => return self.provisioned(),
            MONITOR => return self.monitor(),
            _ => {}
        }
        let case = self.given.cases.iter().find(|case| case.name == name);
        let case = case.ok_or_else(|| format!("no case `{name}`"))?;
        let tape = self.tape(case.tape.as_deref(), case.change)?;
        Ok(match self.end(case, &tape)? {
            End::Outcome(found) => Finding {
                exit_code: 0,
                refusal_code: None,
                found,
                holds: true,
                report: self.report(&tape, None)?,
            },
            End::Refused(step, error, left) => {
                let reason = case.refused.as_ref().map(|refused| &*refused.because);
                let reason = reason.filter(|reason| error.message().contains(reason));
                Finding {
                    exit_code: error.exit_code().into(),
                    refusal_code: Some(error.code().into()),
                    found: format!(
                        "{step} refused: {}; {left}",
                        reason.unwrap_or(error.message())
                    ),
                    holds: true,
                    report: self.report(&tape, Some(&error))?,
                }
            }
        })
    }
}

/// `tapes TREE FOLDER`.
fn write_tapes(tree: &Path, folder: &Path) -> Result<(), String> {
    let battery = Battery::open(tree, "cut.bd020.tapes")?;
    for case in &battery.given.cases {
        let folder = folder.join(&case.name);
        let tape = battery.tape(case.tape.as_deref(), case.change)?;
        tape.write(&folder.join(TAPE), &battery.trust)?;
        for ((snapshot, artifact), number) in battery.releases(case)?.iter().zip(1..) {
            let release = folder.join(format!("release-{number}.json"));
            write(&release, &to_canonical_json_bytes(snapshot)?)?;
            write(&release.with_extension("json.artifact.json"), artifact)?;
        }
    }
    let trust = to_canonical_json_bytes(&battery.trust)?;
    write(&folder.join(TRUST), &trust)
}

fn main() -> ExitCode {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    if let [word, tree, folder] = words.as_slice()
        && word == "tapes"
    {
        return match write_tapes(Path::new(tree), Path::new(folder)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(5)
            }
        };
    }
    external_case::run(&[], |options: Options| {
        Battery::open(&options.tree, &options.cut).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
