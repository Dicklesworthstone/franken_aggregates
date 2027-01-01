//! `xtask time-witness` — daily commitment manifest, witness signatures and time proofs (BD-048.01).
//!
//! The witness service on the mirror host runs `cut` and `complete` as the `fqauditor` account. This
//! module opens no socket: stamping and the header download are a separate process
//! (`tools/witness/fquarry_witness.py`), and what that process fetches is checked here by proof of
//! work before it is used.
//!
//! The signature says which service accepted a commitment. The proof says when. A service clock is
//! never written into a record.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_wire::WireErrorKind;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::commitment_log::{
    CommitmentKind, CommitmentLog, CommitmentManifest, LogRecord, MAX_MANIFEST_ENTRIES,
    TIME_EVIDENCE_SCHEMA, TimeEvidence, commitment_entry,
};
use fquarry_wire::hex::{HexBytes, encode_hex};
use fquarry_wire::time_anchor::{
    ANCHOR_POLICY, AnchorPolicy, AnchorStep, AnchorVerdict, BlockHeader, TIME_ANCHOR_SCHEMA,
    TimeAnchorProof, verify_time_anchor,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest as _, Sha256};

use crate::first_print::{self, FirstPrint, MissedRuns, Proven, ReportList};
use crate::forecast_day1::{
    COMMITMENT_SIGNING_PURPOSE, Digest, EXIT_IO, EXIT_OK, ForecastError, IntakeWitnessRecord,
    ObservationTime, TimeProofSource, WITNESS_KEY_PREFIX_ED25519,
    WITNESS_SIGNATURE_ALGORITHM_ED25519, WitnessSignature, WitnessTrustConfig,
    decode_commitment_strict, decode_roster_strict, encode_jcs_and_digest,
    load_witness_trust_config, parse_ed25519_verification_key, parse_flag_value, print_error,
    print_ok, validate_safe_opportunity_id, witness_signing_preimage,
};
use crate::sign_collection::{KeyLoadError, check_new_key_location, load_signing_key};

pub const SUBMISSION_SCHEMA: &str = "fquarry.commitment_submission.v1";
/// An entry can wait a day for the next manifest, and its proof then takes hours.
pub const REGISTRATION_LEAD_NS: i128 = 48 * 3_600 * 1_000_000_000;

const MAX_SMALL_FILE: u64 = 1 << 16;
const MAX_LOG_FILE: u64 = 1 << 28;
const MAX_RUN_FILE: u64 = 1 << 24;
const MAX_EVIDENCE_FILE: u64 = 1 << 21;
const SUBMISSION_BUDGET: DecodeBudget = DecodeBudget::new(4_096, 4_096, 2, 8);

type Result<T, E = ForecastError> = std::result::Result<T, E>;

/// What an author hands to the service. The author keeps a copy: `salt` opens the entry later.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub schema: String,
    pub kind: CommitmentKind,
    pub author: String,
    /// The opportunity of a forecast; for the other kinds, a name of the author's choice.
    pub label: String,
    pub commitment_digest: HexBytes<32>,
    pub salt: HexBytes<32>,
}

impl Submission {
    pub fn entry(&self) -> HexBytes<32> {
        commitment_entry(self.kind, &self.salt, &self.commitment_digest)
    }
}

/// Whether a commitment registered at `now_ns` may get its proof only after `deadline_ns`.
pub fn may_end_retrospective(now_ns: i128, deadline_ns: i128) -> bool {
    deadline_ns - now_ns < REGISTRATION_LEAD_NS
}

/// The service's private folder.
pub struct ServiceState {
    root: PathBuf,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CutReport {
    pub sequence: u64,
    pub entry_count: u64,
    pub subject: HexBytes<32>,
    pub manifest: PathBuf,
    /// File name and reason of every submission that was turned down.
    pub refused: Vec<(String, String)>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CompletionReport {
    pub sequence: u64,
    pub upper_time_bound_ns: ObservationTime,
    pub proof_digest: HexBytes<32>,
    pub issued: Vec<PathBuf>,
    /// File name and reason of every entry that got no record.
    pub refused: Vec<(String, String)>,
}

impl ServiceState {
    pub fn open(root: &Path) -> Result<Self> {
        for dir in [
            "inbox",
            "refused",
            "entries",
            "manifests",
            "proofs",
            "issued",
            "days",
        ] {
            fs::create_dir_all(root.join(dir)).map_err(|e| io_error("create", root, &e))?;
        }
        Ok(Self {
            root: root.to_path_buf(),
        })
    }

    pub fn log_path(&self) -> PathBuf {
        self.root.join("log.jsonl")
    }

    pub fn manifest_path(&self, sequence: u64) -> PathBuf {
        self.root.join(format!("manifests/{sequence:06}.json"))
    }

    fn read_log(&self, key: &VerifyingKey) -> Result<CommitmentLog> {
        let path = self.log_path();
        if !path.exists() {
            return Ok(CommitmentLog::default());
        }
        read_log_file(&path, key)
    }

    fn append_log(&self, log: &mut CommitmentLog, record: LogRecord) -> Result<()> {
        let line = log.append(record).map_err(refused)?;
        let path = self.log_path();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| io_error("open", &path, &e))?;
        file.write_all(line.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|e| io_error("append", &path, &e))
    }

    /// Take the waiting submissions, then write, sign and log the next manifest.
    ///
    /// `day` only stops a second manifest on the same day. It is not evidence of time.
    /// The log line is the commit point: a submission leaves `inbox` after it, never before.
    pub fn cut(
        &self,
        drop_dir: &Path,
        day: &str,
        key: &SigningKey,
        principal: &str,
    ) -> Result<Option<CutReport>> {
        validate_safe_opportunity_id(day)?;
        let day_path = self.root.join("days").join(day);
        let mut log = self.read_log(&key.verifying_key())?;
        if day_path.exists() {
            return Ok(None);
        }

        // Copied and not renamed: the unit makes the two folders separate mounts, which no rename crosses. Whoever
        // handed a file in cannot change the copy either. What cannot be read stays where it is.
        let inbox = self.root.join("inbox");
        let mut turned_down = Vec::new();
        for name in file_names(drop_dir)? {
            let from = drop_dir.join(&name);
            match read_file(&from, SUBMISSION_BUDGET.max_encoded_bytes as u64) {
                Ok(raw) => {
                    write_replacing(&inbox.join(&name), &raw)?;
                    fs::remove_file(&from).map_err(|e| io_error("remove", &from, &e))?;
                }
                Err(reason) => turned_down.push((name, reason.message)),
            }
        }
        let mut waiting = Vec::new();
        for name in file_names(&inbox)? {
            let path = inbox.join(&name);
            match read_submission(&path, principal) {
                Ok(submission) => {
                    let entry = submission.entry();
                    // An earlier run may have stopped between its log line and this move.
                    let logged = log
                        .manifests()
                        .find(|manifest| manifest.entries.binary_search(&entry).is_ok());
                    match logged {
                        Some(manifest) => self.file_entry(&path, manifest.sequence, &entry)?,
                        None => waiting.push((path, entry)),
                    }
                }
                Err(reason) => {
                    // A file that could not be read has no fault of its own. It waits here for the next day.
                    if reason.exit_code != EXIT_IO {
                        rename(&path, &self.root.join("refused").join(&name))?;
                    }
                    turned_down.push((name, reason.message));
                }
            }
        }
        waiting.truncate(MAX_MANIFEST_ENTRIES);

        let entries = waiting.iter().map(|(_, entry)| *entry).collect();
        let manifest =
            CommitmentManifest::after(log.manifests().last(), entries).map_err(refused)?;
        let signature = key.sign(&manifest.signing_preimage().map_err(refused)?);
        let manifest_path = self.manifest_path(manifest.sequence);
        write_replacing(&manifest_path, &manifest.to_bytes().map_err(refused)?)?;
        // The hourly service stamps every manifest it finds, also one whose log line could not be written. If this cut
        // holds the same entries, that stamp is its earlier proof and stays. Any other would keep this manifest from
        // ever getting its own.
        let subject = manifest.subject().map_err(refused)?;
        let fits = |raw: Vec<u8>| OtsFile::read(&raw).is_ok_and(|ots| ots.subject == subject);
        let stamp = manifest_path.with_extension("json.ots");
        if stamp.exists() && !read_file(&stamp, MAX_SMALL_FILE).is_ok_and(fits) {
            rename(&stamp, &stamp.with_extension("ots.unlogged"))?;
        }
        let report = CutReport {
            sequence: manifest.sequence,
            entry_count: manifest.entry_count,
            subject,
            manifest: manifest_path,
            refused: turned_down,
        };
        self.append_log(
            &mut log,
            LogRecord::Manifest {
                manifest,
                signature: HexBytes(signature.to_bytes()),
            },
        )?;
        for (path, entry) in waiting {
            self.file_entry(&path, report.sequence, &entry)?;
        }
        write_replacing(&day_path, format!("{}\n", report.sequence).as_bytes())?;
        Ok(Some(report))
    }

    fn entry_dir(&self, sequence: u64) -> PathBuf {
        self.root.join(format!("entries/{sequence:06}"))
    }

    fn file_entry(&self, path: &Path, sequence: u64, entry: &HexBytes<32>) -> Result<()> {
        let dir = self.entry_dir(sequence);
        fs::create_dir_all(&dir).map_err(|e| io_error("create", &dir, &e))?;
        rename(path, &dir.join(format!("{entry}.json")))
    }

    /// Turn the finished `.ots` file of one manifest plus 13 downloaded headers into a proof, log it,
    /// and issue the time evidence of every entry in that manifest. A forecast also gets a signed witness
    /// record, because only a forecast has an intake deadline to meet.
    ///
    /// The file in `proofs` is written last. The hourly service skips a manifest that has it, so a run that stopped
    /// before it is taken up again and issues what is missing.
    pub fn complete(
        &self,
        sequence: u64,
        headers: &[BlockHeader],
        key: &SigningKey,
        trust: &WitnessTrustConfig,
        policy: &AnchorPolicy,
    ) -> Result<CompletionReport> {
        let mut log = self.read_log(&key.verifying_key())?;
        let (manifest, manifest_signature) = log
            .manifest(sequence)
            .cloned()
            .ok_or_else(|| refuse(format!("the log holds no manifest {sequence}")))?;
        let subject = manifest.subject().map_err(refused)?;
        let ots_path = self.manifest_path(sequence).with_extension("json.ots");
        let ots = OtsFile::read(&read_file(&ots_path, MAX_SMALL_FILE)?)?;
        if ots.subject != subject {
            return Err(refuse(format!(
                "`{}` stamps another file than manifest {sequence}",
                ots_path.display()
            )));
        }

        let mut result = Err(refuse("the time stamp is not anchored in a block yet"));
        let mut fits = false;
        for path in ots.bitcoin {
            let proof = TimeAnchorProof {
                schema: TIME_ANCHOR_SCHEMA.to_string(),
                subject,
                steps: path.steps,
                headers: headers.to_vec(),
            };
            match verify_time_anchor(&proof, policy) {
                Ok(verdict) => {
                    result = Ok((proof, verdict));
                    break;
                }
                // Each calendar's path leads to its own block. One that leads to another block says nothing about
                // these headers, so it must not hide what is wrong with them.
                Err(error) => {
                    let other_block = error.kind == WireErrorKind::AnchorRootMismatch;
                    if !(fits && other_block) {
                        result = Err(refused(error));
                    }
                    fits |= !other_block;
                }
            }
        }
        let (proof, verdict) = result?;
        let proof_digest = proof.digest().map_err(refused)?;
        match log.proof_digest(sequence) {
            None => self.append_log(
                &mut log,
                LogRecord::Proof {
                    sequence,
                    proof_digest,
                },
            )?,
            Some(logged) if *logged == proof_digest => {}
            Some(_) => return Err(refuse(format!("manifest {sequence} has another proof"))),
        }

        let mut issued = Vec::new();
        let mut turned_down = Vec::new();
        let dir = self.entry_dir(sequence);
        let mut all_read = Ok(());
        // The manifest says what has to be there, not the folder: a cut that stopped may not have filed everything yet.
        for entry in &manifest.entries {
            let name = format!("{entry}.json");
            let submission = match read_submission(&dir.join(&name), &trust.witness_principal) {
                Ok(submission) => submission,
                Err(reason) if reason.exit_code == EXIT_IO => {
                    all_read = Err(reason);
                    continue;
                }
                Err(reason) => {
                    turned_down.push((name, reason.message));
                    continue;
                }
            };
            let evidence = TimeEvidence {
                schema: TIME_EVIDENCE_SCHEMA.to_string(),
                manifest: manifest.clone(),
                manifest_signature,
                salt: submission.salt,
                proof: proof.clone(),
            };
            // The author may have had the file open since before the cut and may have changed it.
            let commitment = &submission.commitment_digest;
            if let Err(e) = evidence.verify(submission.kind, commitment, policy) {
                turned_down.push((name, e.message));
                continue;
            }
            let out = self
                .root
                .join("issued")
                .join(submission.commitment_digest.to_string());
            fs::create_dir_all(&out).map_err(|e| io_error("create", &out, &e))?;
            let evidence_path = out.join(format!("{}.time.json", submission.label));
            write_replacing(&evidence_path, &evidence.to_bytes().map_err(refused)?)?;
            if submission.kind != CommitmentKind::Forecast {
                issued.push(evidence_path);
                continue;
            }
            let record = witness_record(&submission, &verdict, proof_digest, sequence, key, trust)?;
            let record_path = out.join(format!("{}.json", submission.label));
            write_replacing(&record_path, &encode_jcs_and_digest(&record)?.0)?;
            issued.push(record_path);
        }
        // The others have their evidence. The next run tries the missing and the unread ones again.
        all_read?;
        write_replacing(
            &self.root.join(format!("proofs/{sequence:06}.json")),
            &proof.to_bytes().map_err(refused)?,
        )?;
        Ok(CompletionReport {
            sequence,
            upper_time_bound_ns: ObservationTime(verdict.upper_time_bound.0),
            proof_digest,
            issued,
            refused: turned_down,
        })
    }
}

fn witness_record(
    submission: &Submission,
    verdict: &AnchorVerdict,
    proof_digest: HexBytes<32>,
    sequence: u64,
    key: &SigningKey,
    trust: &WitnessTrustConfig,
) -> Result<IntakeWitnessRecord> {
    let mut record = IntakeWitnessRecord {
        witness_id: format!("{}.{sequence}.{}", trust.trust_root_id, submission.entry()),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        commitment_digest: Digest::parse_hex(&submission.commitment_digest.to_string())?,
        purpose: COMMITMENT_SIGNING_PURPOSE.to_string(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(ObservationTime(verdict.upper_time_bound.0)),
        proof_digest: Digest::parse_hex(&proof_digest.to_string())?,
        signature: None,
    };
    let signature = key.sign(&witness_signing_preimage(&record)?);
    record.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.to_string(),
        signature_hex: encode_hex(&signature.to_bytes()),
    });
    Ok(record)
}

fn read_submission(path: &Path, principal: &str) -> Result<Submission> {
    let raw = read_file(path, SUBMISSION_BUDGET.max_encoded_bytes as u64)?;
    let (submission, _): (Submission, _) =
        from_strict_json(&raw, SUBMISSION_BUDGET).map_err(refused)?;
    validate_safe_opportunity_id(&submission.label)?;
    if submission.schema != SUBMISSION_SCHEMA {
        return Err(refuse("unknown submission schema"));
    }
    if submission.author.trim().is_empty() || submission.author == principal {
        return Err(refuse("the witness cannot witness its own commitment"));
    }
    Ok(submission)
}

// ---------------------------------------------------------------------------
// Importer for detached OpenTimestamps files, version 1
// ---------------------------------------------------------------------------

/// One path from the stamped file to a Bitcoin block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtsPath {
    pub height: u64,
    pub steps: Vec<AnchorStep>,
}

/// The parts of a detached `.ots` file that a time proof uses.
///
/// Layout read in `opentimestamps` 0.5.0 (`core/timestamp.py`, `core/op.py`, `core/notary.py`): magic,
/// version, hash operation, file digest, then a tree. A node is a list of items, each but the last
/// preceded by `ff`. An item is `00` and an attestation, or an operation and the node after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtsFile {
    pub subject: HexBytes<32>,
    /// Lowest block first.
    pub bitcoin: Vec<OtsPath>,
}

const OTS_MAGIC: &[u8] = b"\x00OpenTimestamps\x00\x00Proof\x00\xbf\x89\xe2\xe8\x84\xe8\x92\x94\x01";
const OTS_BITCOIN: [u8; 8] = [0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01];
const OTS_MAX_DEPTH: usize = 256;
const OTS_MAX_ARGUMENT: usize = 4_096;
const OTS_MAX_ATTESTATION: usize = 8_192;
const OTS_MAX_ANCHORS: usize = 16;

impl OtsFile {
    /// Read a file. Only append, prepend and SHA-256 are accepted; any other operation refuses it all.
    pub fn read(raw: &[u8]) -> Result<Self> {
        let mut reader = OtsReader {
            rest: raw,
            steps: Vec::new(),
            anchors: Vec::new(),
        };
        if reader.take(OTS_MAGIC.len())? != OTS_MAGIC || reader.byte()? != 0x08 {
            return Err(refuse(
                "not a version 1 time stamp of a SHA-256 file digest",
            ));
        }
        let subject = HexBytes(reader.array()?);
        reader.node()?;
        if !reader.rest.is_empty() {
            return Err(refuse("the time stamp has bytes after its end"));
        }
        reader.anchors.sort_by_key(|path| path.height);
        Ok(Self {
            subject,
            bitcoin: reader.anchors,
        })
    }
}

struct OtsReader<'a> {
    rest: &'a [u8],
    steps: Vec<AnchorStep>,
    anchors: Vec<OtsPath>,
}

impl<'a> OtsReader<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let (head, rest) = self
            .rest
            .split_at_checked(len)
            .ok_or_else(|| refuse("the time stamp ends too early"))?;
        self.rest = rest;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let bytes = self.take(N)?;
        Ok(std::array::from_fn(|i| bytes[i]))
    }

    fn byte(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }

    /// Little-endian base 128, at most 9 bytes.
    fn varuint(&mut self) -> Result<u64> {
        let mut value = 0u64;
        for shift in (0..63).step_by(7) {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(refuse("a number in the time stamp is too long"))
    }

    fn varbytes(&mut self, max: usize) -> Result<&'a [u8]> {
        match usize::try_from(self.varuint()?) {
            Ok(len) if len <= max => self.take(len),
            _ => Err(refuse("a field in the time stamp is too long")),
        }
    }

    fn node(&mut self) -> Result<()> {
        loop {
            let tag = self.byte()?;
            if tag != 0xff {
                return self.item(tag);
            }
            let tag = self.byte()?;
            self.item(tag)?;
        }
    }

    fn item(&mut self, tag: u8) -> Result<()> {
        let step = match tag {
            0x00 => return self.attestation(),
            0x08 => AnchorStep::Sha256,
            0xf0 => AnchorStep::Append(self.varbytes(OTS_MAX_ARGUMENT)?.to_vec()),
            0xf1 => AnchorStep::Prepend(self.varbytes(OTS_MAX_ARGUMENT)?.to_vec()),
            other => {
                return Err(refuse(format!(
                    "time stamp operation 0x{other:02x} is not append, prepend or SHA-256"
                )));
            }
        };
        if self.steps.len() == OTS_MAX_DEPTH {
            return Err(refuse("the time stamp is nested too deeply"));
        }
        self.steps.push(step);
        self.node()?;
        self.steps.pop();
        Ok(())
    }

    fn attestation(&mut self) -> Result<()> {
        let tag: [u8; 8] = self.array()?;
        let payload = self.varbytes(OTS_MAX_ATTESTATION)?;
        if tag != OTS_BITCOIN {
            return Ok(());
        }
        let after = std::mem::replace(&mut self.rest, payload);
        let height = self.varuint()?;
        if !std::mem::replace(&mut self.rest, after).is_empty() || height > u64::from(u32::MAX) {
            return Err(refuse("a block attestation in the time stamp is malformed"));
        }
        if self.anchors.len() == OTS_MAX_ANCHORS {
            return Err(refuse("the time stamp has too many block attestations"));
        }
        self.anchors.push(OtsPath {
            height,
            steps: self.steps.clone(),
        });
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Files
// ---------------------------------------------------------------------------

fn refuse(message: impl Into<String>) -> ForecastError {
    ForecastError::unwitnessed_or_late(message)
}

fn refused(error: fquarry_wire::WireError) -> ForecastError {
    refuse(error.message)
}

fn io_error(what: &str, path: &Path, error: &io::Error) -> ForecastError {
    ForecastError::io(format!("{what} `{}`: {error}", path.display()))
}

/// Read a regular file, never through a symbolic link, up to `max` bytes.
fn read_file(path: &Path, max: u64) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path).map_err(|e| io_error("stat", path, &e))?;
    if !meta.is_file() {
        return Err(refuse(format!(
            "`{}` is not a regular file",
            path.display()
        )));
    }
    let file = File::open(path).map_err(|e| io_error("open", path, &e))?;
    let opened = file.metadata().map_err(|e| io_error("stat", path, &e))?;
    if (opened.dev(), opened.ino()) != (meta.dev(), meta.ino()) {
        return Err(refuse(format!(
            "`{}` was replaced while it was opened",
            path.display()
        )));
    }
    let mut raw = Vec::new();
    file.take(max + 1)
        .read_to_end(&mut raw)
        .map_err(|e| io_error("read", path, &e))?;
    if raw.len() as u64 > max {
        return Err(refuse(format!("`{}` is too long", path.display())));
    }
    Ok(raw)
}

fn read_log_file(path: &Path, key: &VerifyingKey) -> Result<CommitmentLog> {
    let raw = String::from_utf8(read_file(path, MAX_LOG_FILE)?)
        .map_err(|_| refuse("the commitment log is not UTF-8"))?;
    CommitmentLog::read(&raw, |message, signature| {
        key.verify_strict(message, &Signature::from_bytes(&signature.0))
            .is_ok()
    })
    .map_err(refused)
}

/// Names in `dir`, sorted. Names that start with a dot are unfinished writes.
fn file_names(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| io_error("list", dir, &e))? {
        let entry = entry.map_err(|e| io_error("list", dir, &e))?;
        match entry.file_name().into_string() {
            Ok(name) if name.starts_with('.') => {}
            Ok(name) => names.push(name),
            Err(name) => eprintln!("time-witness: ignored a file with an unreadable name {name:?}"),
        }
    }
    names.sort_unstable();
    Ok(names)
}

fn rename(from: &Path, to: &Path) -> Result<()> {
    fs::rename(from, to).map_err(|e| io_error("move", from, &e))
}

fn write_replacing(path: &Path, bytes: &[u8]) -> Result<()> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let unfinished = path.with_file_name(format!(".{name}.new"));
    File::create(&unfinished)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .map_err(|e| io_error("write", &unfinished, &e))?;
    rename(&unfinished, path)
}

pub(crate) fn write_new(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(path)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .map_err(|e| io_error("create", path, &e))
}

fn key_refused(e: KeyLoadError) -> ForecastError {
    ForecastError {
        code: Some(e.refusal_code().to_string()),
        exit_code: e.exit_code(),
        message: e.message().to_string(),
        next_action: "fquarry doctor --json".to_string(),
    }
}

pub(crate) fn random_32() -> Result<[u8; 32]> {
    let mut out = [0u8; 32];
    let source = Path::new("/dev/urandom");
    File::open(source)
        .and_then(|mut file| file.read_exact(&mut out))
        .map_err(|e| io_error("read", source, &e))?;
    Ok(out)
}

fn read_headers(path: &Path) -> Result<Vec<BlockHeader>> {
    let raw = String::from_utf8(read_file(path, MAX_SMALL_FILE)?)
        .map_err(|_| refuse("the header file is not text"))?;
    raw.lines()
        .map(|line| HexBytes::parse(line).map(BlockHeader).map_err(refused))
        .collect()
}

// ---------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------

const USAGE: &str = "xtask time-witness \
    <keygen|submit|submit-runs|cut|heights|complete|check-log|verify|verify-run|first-print>";

/// Entry point for `xtask time-witness <subcommand> ...`.
///
/// - `keygen --key <new file> --trust-root-id <id> --principal <name> --trust-config-out <new file>`
/// - `submit --commitment <path> --roster <path> --drop-dir <dir> --opening-out <new file>`
/// - `submit-runs --runs-dir <dir> --openings-dir <dir> --author <name> --drop-dir <dir>`
/// - `cut --state-dir <dir> --drop-dir <dir> --day <YYYY-MM-DD> --key <path> --witness-config <path>`
/// - `heights --ots <path>`
/// - `complete --state-dir <dir> --sequence <n> --headers <path> --key <path> --witness-config <path>`
/// - `check-log --log <path> --witness-config <path>`
/// - `verify --log <path> --sequence <n> --proof <path> --witness-config <path>`
/// - `verify-run --run <path> --evidence <path> --log <path> --witness-config <path>`
/// - `first-print --roster <path> --opportunity <id> --commitment <path> --commitment-evidence <path>
///   --earlier-run <path> --earlier-evidence <path> --run <path> --evidence <path> --store <dir>
///   --log <path> --key <path> --witness-config <path> --out-dir <existing dir>
///   [--missed-run <path>]... [--missed-receipt <path>]...
///   [--earlier-list <path> --earlier-list-receipt <path>]`, the last two for a row about a quarter and the two
///   before them for one about a month
pub fn run_cli(args: &[String]) -> i32 {
    match run_cli_inner(args) {
        Ok(code) => code,
        Err(err) => print_error(&err),
    }
}

fn run_cli_inner(args: &[String]) -> Result<i32> {
    let (command, rest) = args
        .split_first()
        .ok_or_else(|| ForecastError::cli_usage(USAGE))?;
    let flag = |name: &str| {
        parse_flag_value(rest, name)?
            .ok_or_else(|| ForecastError::cli_usage(format!("{name} is required")))
    };
    let path = |name: &str| flag(name).map(PathBuf::from);
    let trust = || load_witness_trust_config(Some(&path("--witness-config")?), None, false);
    let sequence = || {
        flag("--sequence")?
            .parse::<u64>()
            .map_err(|_| ForecastError::cli_usage("--sequence needs a whole number"))
    };
    let signer = || {
        let key = load_signing_key(&path("--key")?).map_err(key_refused)?;
        let trust = trust()?;
        if parse_ed25519_verification_key(&trust.verification_endpoint_or_key)?
            != key.verifying_key()
        {
            return Err(refuse("the signing key is not the trust root's key"));
        }
        Ok((key, trust))
    };

    match command.as_str() {
        "keygen" => {
            let key_path = path("--key")?;
            check_new_key_location(&key_path).map_err(key_refused)?;
            let seed = random_32()?;
            let public = SigningKey::from_bytes(&seed).verifying_key();
            let config = WitnessTrustConfig {
                trust_root_id: flag("--trust-root-id")?,
                witness_principal: flag("--principal")?,
                verification_endpoint_or_key: format!(
                    "{WITNESS_KEY_PREFIX_ED25519}{}",
                    encode_hex(public.as_bytes())
                ),
                synthetic_fixture_only: false,
            };
            config.validate(false)?;
            write_new(&key_path, encode_hex(&seed).as_bytes(), 0o400)?;
            write_new(
                &path("--trust-config-out")?,
                &encode_jcs_and_digest(&config)?.0,
                0o644,
            )?;
            Ok(print_ok(&json!({ "status": "ok", "trust_config": config })))
        }
        "submit" => submit(
            &path("--commitment")?,
            &path("--roster")?,
            &path("--drop-dir")?,
            &path("--opening-out")?,
        ),
        "submit-runs" => {
            let submitted = submit_runs(
                &path("--runs-dir")?,
                &path("--openings-dir")?,
                &flag("--author")?,
                &path("--drop-dir")?,
            )?;
            Ok(print_ok(&json!({ "status": "ok", "submitted": submitted })))
        }
        "cut" => {
            let (key, trust) = signer()?;
            let state = ServiceState::open(&path("--state-dir")?)?;
            let report = state.cut(
                &path("--drop-dir")?,
                &flag("--day")?,
                &key,
                &trust.witness_principal,
            )?;
            Ok(print_ok(&json!({ "status": "ok", "cut": report })))
        }
        "heights" => {
            let ots = OtsFile::read(&read_file(&path("--ots")?, MAX_SMALL_FILE)?)?;
            let heights: Vec<u64> = ots.bitcoin.iter().map(|path| path.height).collect();
            Ok(print_ok(
                &json!({ "status": "ok", "subject": ots.subject, "heights": heights }),
            ))
        }
        "complete" => {
            let (key, trust) = signer()?;
            let state = ServiceState::open(&path("--state-dir")?)?;
            let headers = read_headers(&path("--headers")?)?;
            let report = state.complete(sequence()?, &headers, &key, &trust, &ANCHOR_POLICY)?;
            Ok(print_ok(&json!({ "status": "ok", "completed": report })))
        }
        "check-log" => {
            let key = parse_ed25519_verification_key(&trust()?.verification_endpoint_or_key)?;
            let log = read_log_file(&path("--log")?, &key)?;
            let manifests = log.manifests().count() as u64;
            let without_proof: Vec<u64> = (1..=manifests)
                .filter(|sequence| log.proof_digest(*sequence).is_none())
                .collect();
            Ok(print_ok(&json!({
                "status": "ok",
                "manifests": manifests,
                "entries": log.manifests().map(|manifest| manifest.entry_count).sum::<u64>(),
                "without_proof": without_proof,
                "head": log.head(),
                "uniqueness_starts_at": "the first public push that contains the entry",
            })))
        }
        "verify" => {
            let key = parse_ed25519_verification_key(&trust()?.verification_endpoint_or_key)?;
            let log = read_log_file(&path("--log")?, &key)?;
            let sequence = sequence()?;
            let (manifest, _) = log
                .manifest(sequence)
                .ok_or_else(|| refuse(format!("the log holds no manifest {sequence}")))?;
            let proof = TimeAnchorProof::decode(&read_file(&path("--proof")?, MAX_SMALL_FILE)?)
                .map_err(refused)?;
            if proof.subject != manifest.subject().map_err(refused)? {
                return Err(refuse(format!("the proof is not for manifest {sequence}")));
            }
            if log.proof_digest(sequence) != Some(&proof.digest().map_err(refused)?) {
                return Err(refuse(format!(
                    "the log names another proof for {sequence}"
                )));
            }
            let verdict = verify_time_anchor(&proof, &ANCHOR_POLICY).map_err(refused)?;
            Ok(print_ok(&json!({
                "status": "ok",
                "sequence": sequence,
                "entry_count": manifest.entry_count,
                "upper_time_bound_ns": ObservationTime(verdict.upper_time_bound.0),
                "anchor_block": verdict.anchor_block,
            })))
        }
        "verify-run" => {
            let key = parse_ed25519_verification_key(&trust()?.verification_endpoint_or_key)?;
            let verdict = verify_run(
                &read_file(&path("--run")?, MAX_RUN_FILE)?,
                &read_file(&path("--evidence")?, MAX_EVIDENCE_FILE)?,
                &read_log_file(&path("--log")?, &key)?,
                &ANCHOR_POLICY,
            )?;
            Ok(print_ok(&json!({ "status": "ok", "verified": verdict })))
        }
        "first-print" => {
            let (key, _) = signer()?;
            let (roster, trust) = first_print::read_roster_and_trust(
                &read_file(&path("--roster")?, MAX_LOG_FILE)?,
                &path("--witness-config")?,
            )?;
            let proven = |document: &str, evidence: &str| -> Result<Proven> {
                Ok(Proven {
                    bytes: read_file(&path(document)?, MAX_RUN_FILE)?,
                    evidence: read_file(&path(evidence)?, MAX_EVIDENCE_FILE)?,
                })
            };
            // The files of a flag that may come any number of times.
            let every = |name: &str, most: u64| -> Result<Vec<Vec<u8>>> {
                let given = rest.iter().enumerate().filter(|(_, arg)| *arg == name);
                given
                    .map(|(at, _)| {
                        let file = rest.get(at + 1).ok_or_else(|| {
                            ForecastError::cli_usage(format!("flag `{name}` requires a value"))
                        })?;
                        read_file(Path::new(file), most)
                    })
                    .collect()
            };
            let out_dir = path("--out-dir")?;
            let list = ["--earlier-list", "--earlier-list-receipt"];
            let given = list.iter().any(|name| rest.iter().any(|arg| arg == name));
            let input = FirstPrint {
                roster: &roster,
                opportunity: &flag("--opportunity")?,
                commitment: proven("--commitment", "--commitment-evidence")?,
                earlier: proven("--earlier-run", "--earlier-evidence")?,
                later: proven("--run", "--evidence")?,
                missed: MissedRuns {
                    manifests: every("--missed-run", MAX_RUN_FILE)?,
                    receipts: every("--missed-receipt", MAX_SMALL_FILE)?,
                },
                store: &path("--store")?,
                earlier_list: given
                    .then(|| -> Result<ReportList> {
                        Ok(ReportList {
                            page: read_file(&path(list[0])?, MAX_RUN_FILE)?,
                            receipt: read_file(&path(list[1])?, MAX_SMALL_FILE)?,
                        })
                    })
                    .transpose()?,
                log: &read_log_file(&path("--log")?, &key.verifying_key())?,
            };
            let signed = first_print::witness_first_print(&input, &key, &trust)?;
            let snapshot = signed.write(&out_dir)?;
            Ok(print_ok(&json!({
                "status": "ok",
                "snapshot": snapshot,
                "artifact_digest": signed.snapshot.artifact_digest,
            })))
        }
        _ => Err(ForecastError::cli_usage(USAGE)),
    }
}

/// Hand one submission to the service.
fn drop_submission(drop_dir: &Path, submission: &Submission, bytes: &[u8]) -> Result<HexBytes<32>> {
    let entry = submission.entry();
    let unfinished = drop_dir.join(format!(".{entry}.new"));
    write_new(&unfinished, bytes, 0o640)?;
    // The service reads the file through the drop folder's group, whatever the author's umask is.
    fs::set_permissions(&unfinished, Permissions::from_mode(0o640))
        .map_err(|e| io_error("set the mode of", &unfinished, &e))?;
    rename(&unfinished, &drop_dir.join(format!("{entry}.json")))?;
    Ok(entry)
}

// ---------------------------------------------------------------------------
// Mirror runs (BD-018.03)
// ---------------------------------------------------------------------------

/// `Backfill` marks receipts of runs before the first run manifest: they existed by the proven time, and
/// nothing shows since when.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunKind {
    Run,
    Backfill,
}

/// The fields of a mirror run manifest that the witness names. `fquarry-mirror` owns the format and
/// checks everything else in it (`verify-runs`).
#[derive(Deserialize)]
struct RunHeader {
    schema: String,
    sequence: u64,
    span: RunSpanHeader,
}

#[derive(Deserialize)]
struct RunSpanHeader {
    kind: RunKind,
}

impl RunHeader {
    fn read(raw: &[u8]) -> Result<Self> {
        let header: Self = serde_json::from_slice(raw)
            .map_err(|e| refuse(format!("not a mirror run manifest: {e}")))?;
        if header.schema != "fquarry.mirror_run.v1" {
            return Err(refuse("unknown mirror run schema"));
        }
        Ok(header)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SubmittedRun {
    pub run: u64,
    pub span: RunKind,
    pub entry: HexBytes<32>,
}

/// Author side: drop every run manifest of the mirror that has no opening yet.
///
/// The opening is written after the drop, so a crash between the two submits the same run again under
/// another salt. Both entries are then valid. The other order could lose a run for good.
pub fn submit_runs(
    runs_dir: &Path,
    openings_dir: &Path,
    author: &str,
    drop_dir: &Path,
) -> Result<Vec<SubmittedRun>> {
    let mut submitted = Vec::new();
    for name in file_names(runs_dir)? {
        let opening = openings_dir.join(&name);
        if opening.exists() {
            continue;
        }
        let raw = read_file(&runs_dir.join(&name), MAX_RUN_FILE)?;
        let header = RunHeader::read(&raw)?;
        let digest = HexBytes(Sha256::digest(&raw).into());
        if name != format!("{:06}_{digest}.json", header.sequence) {
            return Err(refuse(format!(
                "`{name}` does not hold what its name says; run `fquarry-mirror verify-runs`"
            )));
        }
        let label = match header.span.kind {
            RunKind::Run => "mirror-run",
            RunKind::Backfill => "mirror-backfill",
        };
        let submission = Submission {
            schema: SUBMISSION_SCHEMA.to_string(),
            kind: CommitmentKind::MirrorRun,
            author: author.to_string(),
            label: format!("{label}-{:06}", header.sequence),
            commitment_digest: digest,
            salt: HexBytes(random_32()?),
        };
        let bytes = to_jcs_bytes(&submission, SUBMISSION_BUDGET).map_err(refused)?;
        let entry = drop_submission(drop_dir, &submission, &bytes)?;
        write_replacing(&opening, &bytes)?;
        submitted.push(SubmittedRun {
            run: header.sequence,
            span: header.span.kind,
            entry,
        });
    }
    Ok(submitted)
}

/// What the public log proves about one mirror run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RunVerdict {
    pub run: u64,
    pub span: RunKind,
    /// The run manifest, and so every receipt digest in it, existed by this time. No other time is
    /// proven: the start and end inside a `Run` come from the mirror host's clock.
    pub existed_by_ns: ObservationTime,
    pub log_manifest: u64,
}

/// Check time evidence offline, and that the log holds its manifest and names its proof.
pub(crate) fn logged_evidence(
    evidence: &[u8],
    kind: CommitmentKind,
    commitment: &HexBytes<32>,
    log: &CommitmentLog,
    policy: &AnchorPolicy,
) -> Result<(TimeEvidence, AnchorVerdict)> {
    let evidence = TimeEvidence::decode(evidence).map_err(refused)?;
    let verdict = evidence.verify(kind, commitment, policy).map_err(refused)?;
    let sequence = evidence.manifest.sequence;
    let logged = log.manifest(sequence).map(|(manifest, _)| manifest);
    if logged != Some(&evidence.manifest) {
        return Err(refuse(format!("the log holds another manifest {sequence}")));
    }
    if log.proof_digest(sequence) != Some(&evidence.proof.digest().map_err(refused)?) {
        return Err(refuse(format!(
            "the log names another proof for {sequence}"
        )));
    }
    Ok((evidence, verdict))
}

/// Check, offline, that the log holds this run manifest, and by when it existed.
pub fn verify_run(
    run: &[u8],
    evidence: &[u8],
    log: &CommitmentLog,
    policy: &AnchorPolicy,
) -> Result<RunVerdict> {
    let header = RunHeader::read(run)?;
    let commitment = HexBytes(Sha256::digest(run).into());
    let (evidence, verdict) = logged_evidence(
        evidence,
        CommitmentKind::MirrorRun,
        &commitment,
        log,
        policy,
    )?;
    Ok(RunVerdict {
        run: header.sequence,
        span: header.span.kind,
        existed_by_ns: ObservationTime(verdict.upper_time_bound.0),
        log_manifest: evidence.manifest.sequence,
    })
}

/// Author side: salt one forecast commitment, keep the opening, and drop a copy for the service.
fn submit(commitment: &Path, roster: &Path, drop_dir: &Path, opening: &Path) -> Result<i32> {
    let roster = decode_roster_strict(&read_file(roster, MAX_LOG_FILE)?)?;
    let (_, roster_digest) = roster.canonical_bytes_and_digest(None)?;
    let (commitment, _, digest) = decode_commitment_strict(&read_file(commitment, MAX_LOG_FILE)?)?;
    let deadline = commitment
        .validate_against_roster(&roster, roster_digest)?
        .intake_deadline_ns;
    let submission = Submission {
        schema: SUBMISSION_SCHEMA.to_string(),
        kind: CommitmentKind::Forecast,
        author: commitment.author.clone(),
        label: commitment.opportunity.clone(),
        commitment_digest: HexBytes(*digest.as_bytes()),
        salt: HexBytes(random_32()?),
    };
    let bytes = to_jcs_bytes(&submission, SUBMISSION_BUDGET).map_err(refused)?;
    write_new(opening, &bytes, 0o600)?;
    let entry = drop_submission(drop_dir, &submission, &bytes)?;

    // The local clock only decides whether to warn. It never enters a record.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as i128);
    let late = may_end_retrospective(now, deadline.0);
    if late {
        eprintln!(
            "warning: less than 48 hours are left before the deadline of `{}`; its time proof may \
             come too late, and the forecast would then count as retrospective",
            submission.label
        );
    }
    print_ok(&json!({
        "status": "ok",
        "entry": entry,
        "commitment_digest": submission.commitment_digest,
        "may_end_retrospective": late,
    }));
    Ok(EXIT_OK)
}
