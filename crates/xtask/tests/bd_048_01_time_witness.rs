//! BD-048.01: the witness service's offline half (`xtask time-witness`), and its use for mirror runs
//! (BD-018.03).
//!
//! The `.ots` bytes in the shared fixture were written by the official `opentimestamps` library.

mod mined_chain;

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, SigningKey};
use fquarry_core::data_contract::table_claim::TableClaim;
use fquarry_ledger::forecast_registry as registry;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::commitment_log::{CommitmentKind, CommitmentLog, TimeEvidence};
use fquarry_wire::corpus::pdf_table::{
    PdfColumn, PdfColumnCount, PdfContent, PdfExtractorIdentity, PdfMarginEvidence,
    PdfMarginReport, PdfTableProvenance, PdfTableSelection,
};
use fquarry_wire::corpus::quarantine_worker::{
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerSummary,
};
use fquarry_wire::corpus::table_rows::{
    ACCEPTED_ROWS_SCHEMA, ADOPTION_BUDGET, ADOPTION_SCHEMA, AbsenceReason, AcceptedColumn,
    AcceptedRow, AcceptedRowsHeader, AcceptedRowsWriter, AdoptionRecord, CellValue, Untrusted,
};
use fquarry_wire::corpus::{ArtifactOriginWire, QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::hex::{HexBytes, decode_hex, encode_hex};
use fquarry_wire::time_anchor::{ANCHOR_POLICY, AnchorStep, BlockHeader, TimeAnchorProof};
use mined_chain::{TEST_ANCHOR_POLICY, mine_on, sha256};
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::first_print::{
    FirstPrint, MissedRuns, Proven, ReportList, SignedFirstPrint, witness_first_print,
};
use xtask::forecast_day1::{
    ChronologyVerdict, ForecastError, IntakeWitnessRecord, WitnessTrustConfig,
    decode_commitment_strict, decode_roster_strict, verify_intake_witness,
    witness_signing_preimage,
};
use xtask::time_witness::{
    CompletionReport, CutReport, OtsFile, REGISTRATION_LEAD_NS, RunKind, SUBMISSION_SCHEMA,
    ServiceState, Submission, may_end_retrospective, run_cli, submit_runs, verify_run,
};

const PRINCIPAL: &str = "test-witness";
const BOUND_SECONDS: u32 = 1_800_000_000;

fn fixture() -> Value {
    serde_json::from_str(include_str!(
        "../../fquarry-wire/tests/fixtures/time_anchor_981103.json"
    ))
    .unwrap()
}

fn fixture_ots() -> Vec<u8> {
    decode_hex(fixture()["ots_file"].as_str().unwrap()).unwrap()
}

/// Write a run manifest as `fquarry-mirror` publishes it. The fields the witness does not read are left out.
fn publish_run(runs: &Path, sequence: u64, kind: &str) -> (String, Vec<u8>) {
    let raw = format!(
        r#"{{"schema":"fquarry.mirror_run.v1","sequence":{sequence},"span":{{"kind":"{kind}"}}}}"#
    )
    .into_bytes();
    let name = format!("{sequence:06}_{}.json", encode_hex(&sha256(&raw)));
    fs::write(runs.join(&name), &raw).unwrap();
    (name, raw)
}

#[test]
fn mirror_runs_are_submitted_once_and_proven_from_the_log() {
    let service = Service::new();
    let [runs, openings] = ["runs", "openings"].map(|name| {
        let dir = service.dir.path().join(name);
        fs::create_dir(&dir).unwrap();
        dir
    });
    let submit = || submit_runs(&runs, &openings, "test-mirror", &service.drop_dir());
    let (_, backfill) = publish_run(&runs, 1, "Backfill");
    let (_, run) = publish_run(&runs, 2, "Run");
    let submitted = submit().unwrap();
    let kinds: Vec<_> = submitted.iter().map(|row| (row.run, row.span)).collect();
    assert_eq!(kinds, [(1, RunKind::Backfill), (2, RunKind::Run)]);
    assert_eq!(submit().unwrap(), [], "a second pass submits nothing");
    let forecast = service.submit("forecast", "author-a");

    let report = service.cut("2026-12-22").unwrap();
    assert_eq!((report.entry_count, report.refused.len()), (3, 0));
    let ots_path = service.state.manifest_path(1).with_extension("json.ots");
    let ots = ots_with(&report.subject.0, &ONE_STEP_TO_BLOCK_5);
    fs::write(ots_path, ots).unwrap();
    let headers = mine_on(sha256(&report.subject.0), BOUND_SECONDS);
    let done = service
        .state
        .complete(
            1,
            &headers,
            &service.key,
            &service.trust,
            &TEST_ANCHOR_POLICY,
        )
        .unwrap();
    assert_eq!((done.issued.len(), done.refused.len()), (3, 0));

    let evidence = |raw: &[u8], label: &str| {
        let dir = service.dir.path().join("state/issued");
        let dir = dir.join(encode_hex(&sha256(raw)));
        // Only a forecast gets an intake record; it would say nothing about a mirror run.
        assert_eq!(names(&dir), [format!("{label}.time.json")]);
        fs::read(dir.join(format!("{label}.time.json"))).unwrap()
    };
    let log = service.log();
    let run_evidence = evidence(&run, "mirror-run-000002");
    for (raw, evidence, sequence, span) in [
        (
            &backfill,
            &evidence(&backfill, "mirror-backfill-000001"),
            1,
            RunKind::Backfill,
        ),
        (&run, &run_evidence, 2, RunKind::Run),
    ] {
        let verdict = verify_run(raw, evidence, &log, &TEST_ANCHOR_POLICY).unwrap();
        assert_eq!((verdict.run, verdict.span), (sequence, span));
        assert_eq!(verdict.log_manifest, 1);
        assert_eq!(
            verdict.existed_by_ns.0,
            i128::from(BOUND_SECONDS) * 1_000_000_000
        );
    }

    // The evidence is for one run manifest, one kind of commitment and one log.
    let refused = |raw: &[u8], evidence: &[u8], log: &CommitmentLog, reason: &str| {
        let err = verify_run(raw, evidence, log, &TEST_ANCHOR_POLICY).unwrap_err();
        assert_eq!(err.exit_code, 8);
        assert!(err.message.contains(reason), "{err}");
    };
    let dated = String::from_utf8(run.clone()).unwrap();
    let dated = dated.replace("\"sequence\":2", "\"sequence\":3");
    refused(dated.as_bytes(), &run_evidence, &log, "does not hold");
    let forecast_evidence = service
        .dir
        .path()
        .join("state/issued")
        .join(forecast.commitment_digest.to_string())
        .join("opp-forecast.time.json");
    let forecast_evidence = fs::read(forecast_evidence).unwrap();
    refused(&run, &forecast_evidence, &log, "does not hold");
    let other = Service::new();
    other.submit("other", "author-a");
    other.cut("2026-12-22").unwrap();
    refused(&run, &run_evidence, &other.log(), "another manifest");
}

#[test]
fn a_run_manifest_that_does_not_match_its_name_is_not_submitted() {
    let service = Service::new();
    let runs = service.dir.path().join("runs");
    fs::create_dir(&runs).unwrap();
    let (name, raw) = publish_run(&runs, 1, "Run");
    let submit = || {
        submit_runs(
            &runs,
            service.dir.path(),
            "test-mirror",
            &service.drop_dir(),
        )
    };

    fs::write(runs.join(&name), [raw.as_slice(), b"\n"].concat()).unwrap();
    assert!(submit().unwrap_err().message.contains("verify-runs"));
    fs::write(runs.join(&name), &raw).unwrap();
    fs::rename(runs.join(&name), runs.join(name.replacen('1', "2", 1))).unwrap();
    assert!(submit().unwrap_err().message.contains("verify-runs"));
    assert_eq!(names(&service.drop_dir()), Vec::<String>::new());
}

/// Two synthetic forecasts whose manifests were really stamped on 2026-12-22, with the finished stamps and
/// the public block headers. `stamp.json` was computed by a separate script, not by the code under test.
fn stamped(part: &str, name: &str) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/time_witness");
    fs::read(root.join(part).join(name)).unwrap()
}

/// `.ots` bytes for `subject` with one SHA-256 step and the attestations given as raw tree bytes.
fn ots_with(subject: &[u8; 32], tree: &[u8]) -> Vec<u8> {
    // The first 33 bytes, magic, version and hash operation, come from the official file.
    [&fixture_ots()[..33], subject, tree].concat()
}

const ONE_STEP_TO_BLOCK_5: [u8; 12] = [
    0x08, 0x00, 0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01, 0x01, 0x05,
];

struct Service {
    dir: TempDir,
    state: ServiceState,
    key: SigningKey,
    trust: WitnessTrustConfig,
}

impl Service {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        // The key lies in this folder, so it must be private whatever the umask is.
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let state = ServiceState::open(&dir.path().join("state")).unwrap();
        fs::create_dir(dir.path().join("drop")).unwrap();
        let key = SigningKey::from_bytes(&[0x31; 32]);
        let trust = WitnessTrustConfig {
            trust_root_id: "test-witness-root".to_string(),
            witness_principal: PRINCIPAL.to_string(),
            verification_endpoint_or_key: format!(
                "ed25519:{}",
                encode_hex(key.verifying_key().as_bytes())
            ),
            synthetic_fixture_only: false,
        };
        Self {
            dir,
            state,
            key,
            trust,
        }
    }

    fn drop_dir(&self) -> PathBuf {
        self.dir.path().join("drop")
    }

    fn submit(&self, name: &str, author: &str) -> Submission {
        let submission = Submission {
            schema: SUBMISSION_SCHEMA.to_string(),
            kind: CommitmentKind::Forecast,
            author: author.to_string(),
            label: format!("opp-{name}"),
            commitment_digest: HexBytes(sha256(name.as_bytes())),
            salt: HexBytes(sha256(format!("salt of {name}").as_bytes())),
        };
        let path = self.drop_dir().join(format!("{name}.json"));
        fs::write(path, serde_json::to_vec(&submission).unwrap()).unwrap();
        submission
    }

    fn cut(&self, day: &str) -> Option<CutReport> {
        self.state
            .cut(&self.drop_dir(), day, &self.key, PRINCIPAL)
            .unwrap()
    }

    fn log(&self) -> CommitmentLog {
        let raw = fs::read_to_string(self.state.log_path()).unwrap();
        CommitmentLog::read(&raw, |message, signature| {
            self.key
                .verifying_key()
                .verify_strict(message, &Signature::from_bytes(&signature.0))
                .is_ok()
        })
        .unwrap()
    }

    fn holds(&self, sequence: u64, submission: &Submission) -> bool {
        let log = self.log();
        let (manifest, _) = log.manifest(sequence).unwrap();
        manifest.entries.contains(&submission.entry())
    }

    fn hand_in(&self, kind: CommitmentKind, label: &str, digest: HexBytes<32>) {
        let submission = Submission {
            schema: SUBMISSION_SCHEMA.to_string(),
            kind,
            author: "author-a".to_string(),
            label: label.to_string(),
            commitment_digest: digest,
            salt: HexBytes(sha256(label.as_bytes())),
        };
        let path = self.drop_dir().join(format!("{label}.json"));
        fs::write(path, serde_json::to_vec(&submission).unwrap()).unwrap();
    }

    /// Prove a manifest with a chain whose blocks have the time `seconds`.
    fn complete(
        &self,
        report: &CutReport,
        seconds: u32,
    ) -> Result<CompletionReport, ForecastError> {
        let ots = self
            .state
            .manifest_path(report.sequence)
            .with_extension("json.ots");
        fs::write(ots, ots_with(&report.subject.0, &ONE_STEP_TO_BLOCK_5)).unwrap();
        self.state.complete(
            report.sequence,
            &mine_on(sha256(&report.subject.0), seconds),
            &self.key,
            &self.trust,
            &TEST_ANCHOR_POLICY,
        )
    }

    fn stamp(&self, report: &CutReport, seconds: u32) {
        assert_eq!(self.complete(report, seconds).unwrap().refused, []);
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn official_time_stamp_file_imports_to_the_fixture_proof() {
    let expected = fixture();
    let proof: TimeAnchorProof = serde_json::from_value(expected["proof"].clone()).unwrap();
    let ots = OtsFile::read(&fixture_ots()).unwrap();
    assert_eq!(ots.subject, proof.subject);
    // The file's second branch is a pending calendar attestation, which proves nothing yet.
    assert_eq!(ots.bitcoin.len(), 1);
    assert_eq!(
        ots.bitcoin[0].height,
        expected["ots_height"].as_u64().unwrap()
    );
    assert_eq!(ots.bitcoin[0].steps, proof.steps);
}

#[test]
fn importer_orders_blocks_by_height_and_keeps_each_path() {
    // Two branches: append 0xaa then block 9, or prepend 0xbb then block 5.
    let block = |height: u8| {
        [
            &[0x00, 0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01, 0x01][..],
            &[height],
        ]
        .concat()
    };
    let tree = [
        &[0xff, 0xf0, 0x01, 0xaa][..],
        &block(9),
        &[0xf1, 0x01, 0xbb],
        &block(5),
    ]
    .concat();
    let ots = OtsFile::read(&ots_with(&[1; 32], &tree)).unwrap();
    let found: Vec<(u64, Vec<AnchorStep>)> = ots
        .bitcoin
        .into_iter()
        .map(|path| (path.height, path.steps))
        .collect();
    assert_eq!(
        found,
        [
            (5, vec![AnchorStep::Prepend(vec![0xbb])]),
            (9, vec![AnchorStep::Append(vec![0xaa])]),
        ]
    );
}

#[test]
fn importer_refuses_other_operations_and_malformed_files() {
    let subject = [1u8; 32];
    assert!(OtsFile::read(&ots_with(&subject, &ONE_STEP_TO_BLOCK_5)).is_ok());
    // SHA-1, RIPEMD-160, Keccak-256, reverse and hexlify.
    for operation in [0x02, 0x03, 0x67, 0xf2, 0xf3] {
        let mut tree = ONE_STEP_TO_BLOCK_5;
        tree[0] = operation;
        let err = OtsFile::read(&ots_with(&subject, &tree)).unwrap_err();
        assert!(err.message.contains("operation"), "{operation:02x}: {err}");
    }

    let whole = fixture_ots();
    for length in 0..whole.len() {
        assert!(OtsFile::read(&whole[..length]).is_err(), "cut at {length}");
    }
    let mut trailing = whole.clone();
    trailing.push(0);
    assert!(OtsFile::read(&trailing).is_err());
    let mut other_version = whole;
    other_version[31] = 2;
    assert!(OtsFile::read(&other_version).is_err());

    let mut endless_number = vec![0xf0];
    endless_number.extend([0x80; 20]);
    let deep = vec![0x08; 5_000];
    let mut long_payload = ONE_STEP_TO_BLOCK_5.to_vec();
    long_payload[10] = 2;
    long_payload.push(0);
    for tree in [endless_number, deep, long_payload, vec![0xff; 5_000]] {
        assert!(OtsFile::read(&ots_with(&subject, &tree)).is_err());
    }
}

#[test]
fn a_commitment_that_arrives_after_the_cut_appears_in_the_next_manifest() {
    let service = Service::new();
    let early = service.submit("early", "author-a");
    let first = service.cut("2026-12-22").unwrap();
    assert_eq!((first.sequence, first.entry_count), (1, 1));

    let late = service.submit("late", "author-a");
    assert_eq!(service.cut("2026-12-22"), None, "one manifest per day");
    assert!(!service.holds(1, &late));
    let second = service.cut("2026-12-23").unwrap();
    assert_eq!((second.sequence, second.entry_count), (2, 1));
    assert!(service.holds(1, &early) && service.holds(2, &late));

    // A day without entries still gets a manifest.
    let third = service.cut("2026-12-24").unwrap();
    assert_eq!((third.sequence, third.entry_count), (3, 0));
    assert_eq!(service.log().manifests().count(), 3);
}

#[test]
fn the_witness_cannot_be_the_author_and_bad_files_are_kept_apart() {
    let service = Service::new();
    let own = service.submit("own", PRINCIPAL);
    let good = service.submit("good", "author-a");
    fs::write(service.drop_dir().join("junk.json"), b"{\"a\":1,\"a\":2}").unwrap();
    fs::write(service.drop_dir().join(".unfinished"), b"").unwrap();
    std::os::unix::fs::symlink("/dev/zero", service.drop_dir().join("link.json")).unwrap();

    let report = service.cut("2026-12-22").unwrap();
    assert_eq!(report.entry_count, 1);
    assert!(service.holds(1, &good) && !service.holds(1, &own));
    let refused: Vec<&str> = report
        .refused
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(refused, ["link.json", "junk.json", "own.json"]);
    assert!(report.refused[0].1.contains("not a regular file"));
    assert!(report.refused[2].1.contains("cannot witness its own"));

    let state = service.dir.path().join("state");
    assert_eq!(names(&state.join("refused")), ["junk.json", "own.json"]);
    assert_eq!(names(&service.drop_dir()), [".unfinished", "link.json"]);
    assert!(names(&state.join("inbox")).is_empty());
}

/// On 2026-12-24 the service could not take anything: its unit makes the drop folder and the state folder two mounts,
/// and it renamed from one to the other. A renamed file also stays the one that its author still holds open.
#[test]
fn a_submission_is_copied_out_of_the_drop_folder() {
    let service = Service::new();
    let submission = service.submit("open", "author-a");
    let mut held = fs::OpenOptions::new()
        .append(true)
        .open(service.drop_dir().join("open.json"))
        .unwrap();
    let before = fs::read(service.drop_dir().join("open.json")).unwrap();

    assert_eq!(service.cut("2026-12-22").unwrap().entry_count, 1);
    held.write_all(b"later").unwrap();
    let filed = format!("state/entries/000001/{}.json", submission.entry());
    let filed = service.dir.path().join(filed);
    assert_eq!(fs::read(&filed).unwrap(), before);
    assert!(names(&service.drop_dir()).is_empty());

    // A run that stopped between the copy and the removal leaves the file for the next day, which must not count it
    // again.
    fs::write(service.drop_dir().join("open.json"), &before).unwrap();
    let next = service.cut("2026-12-23").unwrap();
    assert_eq!((next.sequence, next.entry_count), (2, 0));
    assert_eq!(next.refused, []);
    assert_eq!(fs::read(&filed).unwrap(), before);
    assert!(names(&service.drop_dir()).is_empty());
}

#[test]
fn a_cut_that_stopped_after_its_log_line_does_not_log_the_entry_twice() {
    let service = Service::new();
    let submission = service.submit("once", "author-a");
    service.cut("2026-12-22").unwrap();
    // Recreate the state between the log line and the move: the file is still waiting.
    let state = service.dir.path().join("state");
    let filed = state.join(format!("entries/000001/{}.json", submission.entry()));
    fs::rename(&filed, state.join("inbox/once.json")).unwrap();

    let next = service.cut("2026-12-23").unwrap();
    assert_eq!(next.entry_count, 0);
    assert!(filed.exists());
}

#[test]
fn a_damaged_log_stops_the_service() {
    let service = Service::new();
    service.submit("a", "author-a");
    service.cut("2026-12-22").unwrap();
    let raw = fs::read_to_string(service.state.log_path()).unwrap();
    fs::write(service.state.log_path(), raw.replacen(":1,", ":2,", 1)).unwrap();
    let err = service
        .state
        .cut(&service.drop_dir(), "2026-12-23", &service.key, PRINCIPAL)
        .unwrap_err();
    assert_eq!(err.exit_code, 8);
}

#[test]
fn completion_issues_a_signed_record_whose_evidence_verifies() {
    let service = Service::new();
    let submission = service.submit("forecast", "author-a");
    let report = service.cut("2026-12-22").unwrap();
    let headers = mine_on(sha256(&report.subject.0), BOUND_SECONDS);
    let complete = || {
        service.state.complete(
            1,
            &headers,
            &service.key,
            &service.trust,
            &TEST_ANCHOR_POLICY,
        )
    };
    let ots_path = service.state.manifest_path(1).with_extension("json.ots");
    assert_eq!(complete().unwrap_err().exit_code, 5, "no time stamp yet");

    fs::write(&ots_path, ots_with(&[7; 32], &ONE_STEP_TO_BLOCK_5)).unwrap();
    let err = complete().unwrap_err();
    assert!(err.message.contains("stamps another file"), "{err}");

    // A calendar's promise alone is not a proof.
    let pending = [
        0x00, 0x83, 0xdf, 0xe3, 0x0d, 0x2e, 0xf9, 0x0c, 0x8e, 0x01, 0x00,
    ];
    fs::write(&ots_path, ots_with(&report.subject.0, &pending)).unwrap();
    let err = complete().unwrap_err();
    assert!(err.message.contains("not anchored"), "{err}");
    assert!(service.log().proof_digest(1).is_none());

    fs::write(&ots_path, ots_with(&report.subject.0, &ONE_STEP_TO_BLOCK_5)).unwrap();
    let done = complete().unwrap();
    assert_eq!(done.issued.len(), 1);
    assert_eq!(service.log().proof_digest(1), Some(&done.proof_digest));
    let log_before = fs::read(service.state.log_path()).unwrap();
    assert_eq!(complete().unwrap(), done, "a second run changes nothing");
    assert_eq!(fs::read(service.state.log_path()).unwrap(), log_before);

    let record: IntakeWitnessRecord =
        serde_json::from_slice(&fs::read(&done.issued[0]).unwrap()).unwrap();
    let evidence =
        TimeEvidence::decode(&fs::read(done.issued[0].with_extension("time.json")).unwrap())
            .unwrap();
    let verdict = evidence
        .verify(
            CommitmentKind::Forecast,
            &submission.commitment_digest,
            &TEST_ANCHOR_POLICY,
        )
        .unwrap();
    let expected = i128::from(BOUND_SECONDS) * 1_000_000_000;
    assert_eq!(verdict.upper_time_bound.0, expected);
    assert_eq!(record.upper_time_bound_ns.unwrap().0, expected);
    assert_eq!(record.proof_digest.to_hex(), done.proof_digest.to_string());
    let signature = decode_hex(&record.signature.as_ref().unwrap().signature_hex).unwrap();
    service
        .key
        .verifying_key()
        .verify_strict(
            &witness_signing_preimage(&record).unwrap(),
            &Signature::from_slice(&signature).unwrap(),
        )
        .unwrap();
}

/// The hourly service skips a manifest whose proof lies in `proofs`.
#[test]
fn a_completion_that_stopped_is_taken_up_again_and_a_finished_proof_stays() {
    let service = Service::new();
    let submission = service.submit("forecast", "author-a");
    let report = service.cut("2026-12-22").unwrap();
    let complete = |seconds| service.complete(&report, seconds);
    let state = service.dir.path().join("state");
    let finished = || names(&state.join("proofs"));

    // A file where the folder of the evidence has to be: the run stops after its line in the log.
    let in_the_way = state
        .join("issued")
        .join(submission.commitment_digest.to_string());
    fs::write(&in_the_way, b"").unwrap();
    assert_eq!(complete(BOUND_SECONDS).unwrap_err().exit_code, 5);
    let logged = fs::read(service.state.log_path()).unwrap();
    assert!(service.log().proof_digest(1).is_some());
    assert!(finished().is_empty(), "no evidence, so not finished");

    fs::remove_file(&in_the_way).unwrap();
    let done = complete(BOUND_SECONDS).unwrap();
    assert_eq!(done.issued.len(), 1);
    assert_eq!(finished(), ["000001.json"]);
    assert_eq!(fs::read(service.state.log_path()).unwrap(), logged);

    // Another block time makes another proof. The log has the first one, and its file stays.
    let proof = state.join("proofs/000001.json");
    let before = fs::read(&proof).unwrap();
    let err = complete(BOUND_SECONDS + 1).unwrap_err();
    assert!(err.message.contains("has another proof"), "{err}");
    assert_eq!(fs::read(&proof).unwrap(), before);
}

/// The hourly service had stamped a manifest whose line never got into the log.
#[test]
fn a_new_cut_puts_the_stamp_of_an_unlogged_manifest_aside() {
    let cut_beside = |old: &[u8]| {
        let service = Service::new();
        let stamp = service.state.manifest_path(1).with_extension("json.ots");
        fs::write(&stamp, old).unwrap();
        service.submit("forecast", "author-a");
        let report = service.cut("2026-12-22").unwrap();
        (service, report, stamp)
    };
    let of_another = ots_with(&[7; 32], &ONE_STEP_TO_BLOCK_5);
    for old in [&of_another[..], b"no stamp"] {
        let (service, report, stamp) = cut_beside(old);
        assert!(!stamp.exists(), "the service stamps only what has no stamp");
        let aside = stamp.with_extension("ots.unlogged");
        assert_eq!(fs::read(aside).unwrap(), old);
        service.stamp(&report, BOUND_SECONDS);
    }

    // With the same entries it is the same manifest, and the old stamp is its earlier proof.
    let (_, report, _) = cut_beside(&of_another);
    let same = ots_with(&report.subject.0, &ONE_STEP_TO_BLOCK_5);
    let (service, again, stamp) = cut_beside(&same);
    assert_eq!(again.subject, report.subject);
    assert_eq!(fs::read(stamp).unwrap(), same);
    service.stamp(&again, BOUND_SECONDS);
}

/// A cut that stopped after its log line leaves the file in `inbox`. With a finished proof nobody would look for it.
#[test]
fn a_manifest_is_not_finished_while_one_of_its_entries_is_not_filed() {
    let service = Service::new();
    let state = service.dir.path().join("state");
    let filed = service.submit("filed", "author-a");
    let late = service.submit("late", "author-a");
    let report = service.cut("2026-12-22").unwrap();
    let place = state.join(format!("entries/000001/{}.json", late.entry()));
    fs::rename(&place, state.join("inbox/late.json")).unwrap();

    let stopped = service.complete(&report, BOUND_SECONDS).unwrap_err();
    assert_eq!(stopped.exit_code, 5, "{stopped}");
    let issued = || names(&state.join("issued"));
    assert_eq!(issued(), [filed.commitment_digest.to_string()]);
    assert!(names(&state.join("proofs")).is_empty());

    // The next cut files it, and then the manifest can be finished.
    assert_eq!(service.cut("2026-12-23").unwrap().entry_count, 0);
    let done = service.complete(&report, BOUND_SECONDS).unwrap();
    assert_eq!((done.issued.len(), done.refused), (2, vec![]));
    assert_eq!(issued().len(), 2);
    assert_eq!(names(&state.join("proofs")), ["000001.json"]);

    // The same if the cut stopped before it made the folder.
    let only = service.submit("only", "author-a");
    let report = service.cut("2026-12-24").unwrap();
    let folder = state.join("entries/000003");
    let place = folder.join(format!("{}.json", only.entry()));
    fs::rename(&place, state.join("inbox/only.json")).unwrap();
    fs::remove_dir(&folder).unwrap();
    let stopped = service.complete(&report, BOUND_SECONDS).unwrap_err();
    assert_eq!(stopped.exit_code, 5, "{stopped}");
    assert_eq!(names(&state.join("proofs")), ["000001.json"]);
}

/// Such a file is not turned down for good, and the others do not wait for it.
#[test]
fn a_submission_that_cannot_be_read_for_a_moment_is_taken_up_again() {
    let set_mode =
        |path: &Path, mode| fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    let service = Service::new();
    let state = service.dir.path().join("state");

    // Copied by a run that stopped before its manifest.
    let held = service.submit("held", "author-a");
    let copy = state.join("inbox/held.json");
    fs::rename(service.drop_dir().join("held.json"), &copy).unwrap();
    set_mode(&copy, 0);
    if fs::read(&copy).is_ok() {
        eprintln!("NOT RUN: root reads a file whatever its mode is");
        return;
    }
    let first = service.submit("first", "author-a");
    let report = service.cut("2026-12-22").unwrap();
    assert!(service.holds(1, &first) && !service.holds(1, &held));
    let refused: Vec<&str> = report.refused.iter().map(|(name, _)| &**name).collect();
    assert_eq!(refused, ["held.json"]);
    assert_eq!(names(&state.join("inbox")), ["held.json"]);
    assert!(names(&state.join("refused")).is_empty());

    set_mode(&copy, 0o600);
    let second = service.submit("second", "author-a");
    let report = service.cut("2026-12-23").unwrap();
    assert!(service.holds(2, &held) && service.holds(2, &second));

    // The same between the manifest and its proof.
    let entry = state.join(format!("entries/000002/{}.json", held.entry()));
    set_mode(&entry, 0);
    assert_eq!(
        service
            .complete(&report, BOUND_SECONDS)
            .unwrap_err()
            .exit_code,
        5
    );
    let issued = || names(&state.join("issued"));
    assert_eq!(issued(), [second.commitment_digest.to_string()]);
    assert!(names(&state.join("proofs")).is_empty());

    set_mode(&entry, 0o600);
    let done = service.complete(&report, BOUND_SECONDS).unwrap();
    assert_eq!((done.issued.len(), done.refused), (2, vec![]));
    assert_eq!(issued().len(), 2);
    assert_eq!(names(&state.join("proofs")), ["000002.json"]);
}

#[test]
fn real_time_stamps_admit_one_forecast_and_find_the_other_late() {
    let service = Service::new();
    for (sequence, part, day) in [(1, "accepted", "2026-12-22"), (2, "late", "2026-12-23")] {
        let expected: Value = serde_json::from_slice(&stamped(part, "stamp.json")).unwrap();
        fs::write(
            service.drop_dir().join("opening.json"),
            stamped(part, "opening.json"),
        )
        .unwrap();
        let report = service.cut(day).unwrap();
        assert_eq!(report.subject.to_string(), expected["subject"]);

        let ots_path = service
            .state
            .manifest_path(sequence)
            .with_extension("json.ots");
        fs::write(&ots_path, stamped(part, "manifest.ots")).unwrap();
        let headers: Vec<BlockHeader> = String::from_utf8(stamped(part, "headers.txt"))
            .unwrap()
            .lines()
            .map(|line| BlockHeader(HexBytes::parse(line).unwrap()))
            .collect();
        let complete = |headers: &[BlockHeader]| {
            service.state.complete(
                sequence,
                headers,
                &service.key,
                &service.trust,
                &ANCHOR_POLICY,
            )
        };
        // The stamp also holds paths to other blocks. They must not hide what is wrong with these headers.
        assert!(
            OtsFile::read(&stamped(part, "manifest.ots"))
                .unwrap()
                .bitcoin
                .len()
                > 1
        );
        let mut broken = headers.clone();
        broken[6] = broken[5];
        let err = complete(&broken).unwrap_err();
        assert!(
            err.message.contains("does not name the header before it"),
            "{err}"
        );
        broken.reverse();
        let err = complete(&broken).unwrap_err();
        assert!(err.message.contains("Merkle root"), "{err}");

        let done = complete(&headers).unwrap();
        let bound = done.upper_time_bound_ns.0;
        assert_eq!(bound.to_string(), expected["upper_time_bound_ns"]);

        let roster = decode_roster_strict(&stamped(part, "roster.json")).unwrap();
        let (commitment, _, digest) =
            decode_commitment_strict(&stamped(part, "commitment.json")).unwrap();
        let record: IntakeWitnessRecord =
            serde_json::from_slice(&fs::read(&done.issued[0]).unwrap()).unwrap();
        let evidence = fs::read(done.issued[0].with_extension("time.json")).unwrap();
        let verdict = verify_intake_witness(
            &record,
            Some(&evidence),
            &service.trust,
            &ANCHOR_POLICY,
            &commitment,
            digest,
            &roster.rows[0],
        )
        .unwrap();
        let in_time = bound < roster.rows[0].intake_deadline_ns.0;
        assert_eq!(in_time, part == "accepted");
        match verdict {
            ChronologyVerdict::Eligible {
                witness_upper_bound_ns,
                ..
            } => assert!(in_time && witness_upper_bound_ns.0 == bound),
            ChronologyVerdict::Withheld { refusal_code, .. } => {
                assert!(!in_time);
                assert_eq!(refusal_code, "FQUARRY-REF-308");
            }
        }
    }
}

/// `registries/commitment_log.jsonl` is the public copy of the witness service's log.
#[test]
fn the_published_log_is_whole_and_signed_by_the_published_key() {
    let registry = |name: &str| format!("{}/../../registries/{name}", env!("CARGO_MANIFEST_DIR"));
    let check = |log: &str| {
        let trust = registry("witness_trust.json");
        let args = ["check-log", "--log", log, "--witness-config", &trust];
        run_cli(&args.map(str::to_string))
    };
    let log = registry("commitment_log.jsonl");
    assert_eq!(check(&log), 0);

    // Control: the same log under a signature with one changed digit.
    let text = fs::read_to_string(&log).unwrap();
    let at = text.find("\"signature\":\"").unwrap() + "\"signature\":\"".len();
    let digit = if &text[at..=at] == "0" { "1" } else { "0" };
    let dir = TempDir::new().unwrap();
    let forged = dir.path().join("log.jsonl");
    fs::write(&forged, [&text[..at], digit, &text[at + 1..]].concat()).unwrap();
    assert_eq!(check(forged.to_str().unwrap()), 8);
}

#[test]
fn an_entry_changed_after_the_cut_gets_no_signed_record() {
    let service = Service::new();
    let honest = service.submit("honest", "author-a");
    let swapped = service.submit("swapped", "author-a");
    let report = service.cut("2026-12-22").unwrap();
    let filed = service
        .dir
        .path()
        .join(format!("state/entries/000001/{}.json", swapped.entry()));
    let mut better = swapped.clone();
    better.commitment_digest = HexBytes(sha256(b"written after the outcome"));
    fs::write(&filed, serde_json::to_vec(&better).unwrap()).unwrap();

    fs::write(
        service.state.manifest_path(1).with_extension("json.ots"),
        ots_with(&report.subject.0, &ONE_STEP_TO_BLOCK_5),
    )
    .unwrap();
    let done = service
        .state
        .complete(
            1,
            &mine_on(sha256(&report.subject.0), BOUND_SECONDS),
            &service.key,
            &service.trust,
            &TEST_ANCHOR_POLICY,
        )
        .unwrap();
    assert_eq!(done.issued.len(), 1);
    assert!(
        done.issued[0]
            .to_string_lossy()
            .contains(&honest.commitment_digest.to_string())
    );
    assert_eq!(done.refused.len(), 1);
    assert!(done.refused[0].1.contains("does not hold this commitment"));
}

#[test]
fn registration_warns_under_48_hours() {
    let deadline = 2_000_000_000_000_000_000;
    assert!(!may_end_retrospective(
        deadline - REGISTRATION_LEAD_NS,
        deadline
    ));
    assert!(may_end_retrospective(
        deadline - REGISTRATION_LEAD_NS + 1,
        deadline
    ));
    assert!(may_end_retrospective(deadline + 1, deadline));
}

#[test]
fn command_line_makes_a_private_key_cuts_and_applies_only_the_live_policy() {
    let service = Service::new();
    let submission = service.submit("cli", "author-a");
    let root = service.dir.path();
    let text = |name: &str| root.join(name).display().to_string();
    let run = |args: &[&str]| run_cli(&args.iter().map(ToString::to_string).collect::<Vec<_>>());
    let (key, trust, state, drop) = (
        text("witness.key"),
        text("trust.json"),
        text("cli-state"),
        text("drop"),
    );
    let keygen = [
        "keygen",
        "--key",
        &key,
        "--trust-root-id",
        "root",
        "--principal",
        PRINCIPAL,
        "--trust-config-out",
        &trust,
    ];
    assert_eq!(run(&keygen), 0);
    let mode = fs::metadata(&key).unwrap().permissions().mode();
    assert_eq!(mode & 0o7777, 0o400);
    let first_key = fs::read(&key).unwrap();
    assert_eq!(run(&keygen), 5, "an existing key is never replaced");
    assert_eq!(fs::read(&key).unwrap(), first_key);

    // A key is not written where another account could swap it, because signing would then refuse it.
    let shared = root.join("shared");
    fs::create_dir(&shared).unwrap();
    fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).unwrap();
    let (shared_key, shared_trust) = (text("shared/witness.key"), text("shared/trust.json"));
    let mut in_shared = keygen;
    (in_shared[2], in_shared[8]) = (&shared_key, &shared_trust);
    assert_eq!(run(&in_shared), 7);
    assert!(names(&shared).is_empty());

    let signer = ["--key", &key, "--witness-config", &trust];
    let cut = [
        &[
            "cut",
            "--state-dir",
            &state,
            "--drop-dir",
            &drop,
            "--day",
            "2026-12-22",
        ][..],
        &signer,
    ]
    .concat();
    assert_eq!(run(&cut), 0);
    let log = format!("{state}/log.jsonl");
    let check_log = ["check-log", "--log", &log, "--witness-config", &trust];
    assert_eq!(run(&check_log), 0);
    assert!(
        fs::read_to_string(&log)
            .unwrap()
            .contains(&submission.entry().to_string())
    );

    // A cheap chain that the library accepts under the test policy is refused here.
    let state_dir = ServiceState::open(Path::new(&state)).unwrap();
    let subject = sha256(&fs::read(state_dir.manifest_path(1)).unwrap());
    fs::write(
        state_dir.manifest_path(1).with_extension("json.ots"),
        ots_with(&subject, &ONE_STEP_TO_BLOCK_5),
    )
    .unwrap();
    let headers: String = mine_on(sha256(&subject), BOUND_SECONDS)
        .iter()
        .map(|header| format!("{}\n", header.0))
        .collect();
    let headers_path = text("headers.txt");
    fs::write(&headers_path, headers).unwrap();
    let complete = [
        &[
            "complete",
            "--state-dir",
            &state,
            "--sequence",
            "1",
            "--headers",
            &headers_path,
        ][..],
        &signer,
    ]
    .concat();
    assert_eq!(run(&complete), 8);

    assert_eq!(run(&["heights", "--ots", &text("absent.ots")]), 5);
    assert_eq!(run(&["unknown"]), 2);
    assert_eq!(run(&["cut"]), 2);
}

proptest! {
    #[test]
    fn arbitrary_trees_never_panic(tree in prop::collection::vec(any::<u8>(), 0..400)) {
        let _ = OtsFile::read(&ots_with(&[1; 32], &tree));
    }
}

// ---------------------------------------------------------------------------
// First prints (BD-048)
// ---------------------------------------------------------------------------

const DECEMBER: &str = "rl-agg-03.wpu1321.2026-12";
const SERIES: &str = "https://example.org/timeseries/WPU1321";
const TO_NOVEMBER: &[&str] = &[
    "WPU1321|2026|M11|true|563.250|P",
    "WPU1321|2026|M10||563.105|P",
];
const TO_DECEMBER: &[&str] = &[
    "WPU1321|2026|M12|true|564.125|P",
    "WPU1321|2026|M11||563.250|P",
];

const TEXAS: &str = "rl-agg-02.stone.tx.2026q4";
const HUB: &str = "usgs.mis_conagg_hub";
const TO_THIRD_QUARTER: &str = r#"<a href="https://example.org/files/mis-2026q2-conagg.pdf">Second Quarter</a>
    <a href="https://example.org/files/MIS-2026Q3-conag.pdf"><strong>Third Quarter</strong></a>"#;

/// What the runs of the mirror hold for a row about a quarter: first the page that lists the reports, then the
/// report. Every figure and address is invented.
#[derive(Clone)]
struct Report {
    list: &'static str,
    /// The earlier run got the list from its publisher.
    list_came: bool,
    /// The page and the receipt that the witness gets are the captured ones.
    same: [bool; 2],
    heading: &'static str,
    column: &'static str,
}

impl Default for Report {
    fn default() -> Self {
        Self {
            list: TO_THIRD_QUARTER,
            list_came: true,
            same: [true; 2],
            heading: "Crushed stone sold or used by producers",
            column: "QTY_2026_Q4",
        }
    }
}

/// A forecast, and two runs of the mirror that captured the price index or, with `report`, the tons of a quarter.
/// Every capture is invented. Each test changes one thing in it.
struct Story {
    opportunity: &'static str,
    committed: &'static str,
    /// The frozen roster says that its rows are real.
    synthetic_roster: bool,
    /// The days on which the forecast, the earlier and the later run entered the public log.
    logged: [u32; 3],
    runs: [u64; 2],
    spans: [&'static str; 2],
    /// What each run between the two says about the price index. `None`: it was a run of another list.
    between: &'static [Option<&'static str>],
    /// The later manifest names the run before it.
    linked: bool,
    /// `None`: the earlier capture was not adopted, as after a failed fetch.
    earlier_status: Option<&'static str>,
    later_address: &'static str,
    earlier: &'static [&'static str],
    later: &'static [&'static str],
    report: Option<Report>,
}

impl Default for Story {
    fn default() -> Self {
        Self {
            opportunity: DECEMBER,
            committed: DECEMBER,
            synthetic_roster: true,
            logged: [1, 2, 3],
            runs: [7, 8],
            spans: ["Run"; 2],
            between: &[],
            linked: true,
            earlier_status: Some("Live"),
            later_address: SERIES,
            earlier: TO_NOVEMBER,
            later: TO_DECEMBER,
            report: None,
        }
    }
}

/// Stores index numbers as `fquarry-ingest adopt` does, and gives the receipt. `W` is a withheld number.
fn adopt_prices(
    store: &Path,
    name: &str,
    from: (&str, &str),
    captured: i128,
    rows: &[&str],
) -> WireDigest {
    let cell = |text: &str| match text {
        "" => CellValue::Empty,
        "W" => CellValue::Absent {
            raw_token: "W".into(),
            reason: AbsenceReason::AgencySuppressed,
        },
        text => CellValue::Text {
            value: Untrusted::new(text.into()),
        },
    };
    let columns = "SERIES_ID|YEAR|PERIOD|LATEST|VALUE|FOOTNOTE_CODE"
        .split('|')
        .map(|name| (name, None))
        .collect();
    let rows = rows.iter().map(|row| row.split('|').map(cell).collect());
    let table = Table {
        source: ("bls.ppi", "bls_api_json_v1"),
        columns,
        rows: rows.collect(),
        page: None,
    };
    adopt(store, name, from, captured, table)
}

/// Stores a table of tons by state, in thousands of metric tons.
fn adopt_tons(store: &Path, address: &str, captured: i128, report: &Report) -> WireDigest {
    const UNIT: &str = "thousand_mt";
    let states = [("Ohio", 11_100), ("Texas", 47_300)];
    let names = ["STATE", report.column];
    let units = [None, Some(UNIT)];
    let columns: Vec<_> = names.into_iter().zip(units).collect();
    let selection = PdfTableSelection {
        first_page: 1,
        last_page: 1,
        heading: report.heading.into(),
        first_number: None,
        header_end: "State".into(),
        ends: vec![],
        columns: (0..)
            .zip(&columns)
            .map(|(left, (name, unit))| PdfColumn {
                left,
                right: left + 1,
                content: if unit.is_some() {
                    PdfContent::Integer
                } else {
                    PdfContent::Label
                },
                output_header: Some((*name).into()),
                unit: unit.map(str::to_owned),
            })
            .collect(),
        row_column: report.column.into(),
        row_tolerance: 1,
        no_figure: vec![],
        flag: None,
        totals: None,
    };
    let invented = sha256_wire_digest(b"invented");
    let provenance = PdfTableProvenance {
        document_sha256: invented.clone(),
        extractor: PdfExtractorIdentity {
            version: "invented".into(),
            program_sha256: invented.clone(),
            library_sha256: invented.clone(),
        },
        text_sha256: invented,
        rows_per_page: vec![2],
        words_not_extracted: 0,
        columns: names
            .map(|name| PdfColumnCount {
                column: name.into(),
                printed: 2,
                withheld: 0,
                no_figure: 0,
            })
            .into(),
        margins: PdfMarginReport {
            evidence: PdfMarginEvidence::NoMarginEvidence,
            lines: vec![],
            suspect: None,
        },
    };
    let rows = states.map(|(state, value)| {
        vec![
            CellValue::Text {
                value: Untrusted::new(state.into()),
            },
            CellValue::Integer {
                value,
                unit_native: UNIT.into(),
            },
        ]
    });
    let table = Table {
        source: ("usgs.mis_conagg", "usgs_mis_pdf_v1"),
        columns,
        rows: rows.into(),
        page: Some((selection, provenance)),
    };
    adopt(store, "the report", ("Live", address), captured, table)
}

struct Table<'a> {
    /// The source and its dialect.
    source: (&'a str, &'a str),
    /// Names and units.
    columns: Vec<(&'a str, Option<&'a str>)>,
    rows: Vec<Vec<CellValue>>,
    /// Where a table from a PDF file stood.
    page: Option<(PdfTableSelection, PdfTableProvenance)>,
}

/// Stores one table as `fquarry-ingest adopt` does, and gives the receipt.
fn adopt(
    store: &Path,
    name: &str,
    (status, address): (&str, &str),
    captured: i128,
    table: Table<'_>,
) -> WireDigest {
    let Table {
        source: (source_id, dialect_id),
        columns,
        rows,
        page,
    } = table;
    let content_sha256 = sha256_wire_digest(format!("{rows:?}").as_bytes());
    let (pdf_selection, mut pdf_provenance) = page.unzip();
    if let Some(provenance) = &mut pdf_provenance {
        provenance.document_sha256 = content_sha256.clone();
    }
    let count = rows.len() as u64;
    let mut report = QuarantineReportWire {
        source_id: source_id.into(),
        dialect_id: dialect_id.into(),
        rows_in: count,
        rows_accepted: count,
        rows_quarantined: 0,
        rows_excluded: 0,
        rows_dropped: 0,
        structural_subtotals_tagged: 0,
        duplicate_candidates_flagged: 0,
        pii_tokens_detected: 0,
        quarantine_sha256: sha256_wire_digest(b"set below"),
    };
    report.quarantine_sha256 = report.compute_report_sha256().unwrap();
    let header = AcceptedRowsHeader {
        schema: ACCEPTED_ROWS_SCHEMA.into(),
        source_id: source_id.into(),
        dialect_id: dialect_id.into(),
        content_sha256: content_sha256.clone(),
        report_sha256: report.quarantine_sha256.clone(),
        columns: columns
            .into_iter()
            .map(|(name, unit)| AcceptedColumn {
                name: name.into(),
                unit_native: unit.map(str::to_owned),
            })
            .collect(),
        rows: count,
    };
    let mut writer = AcceptedRowsWriter::new(Vec::new(), header).unwrap();
    for (row_number, cells) in (1..).zip(rows) {
        writer
            .push(&AcceptedRow {
                row_number,
                is_duplicate_candidate: false,
                cells,
            })
            .unwrap();
    }
    let rows = writer.finish().unwrap();
    let receipt = sha256_wire_digest(name.as_bytes());
    let record = AdoptionRecord {
        schema: ADOPTION_SCHEMA.into(),
        receipt_sha256: receipt.clone(),
        retrieved_url: address.into(),
        retrieved_at: PosixNanos(captured * 1_000_000_000),
        endpoint_status: status.into(),
        origin: ArtifactOriginWire::SyntheticFixture,
        vintage_tag: "invented".into(),
        terms_sha256: sha256_wire_digest(b"invented terms"),
        rows_sha256: sha256_wire_digest(&rows),
        request: QuarantineWorkerRequest {
            schema: QUARANTINE_WORKER_SCHEMA.into(),
            source_id: source_id.into(),
            dialect_id: dialect_id.into(),
            content_sha256,
            dialect_registry_sha256: sha256_wire_digest(b"invented registry"),
            check_pii: true,
            workbook: None,
            json_table: None,
            pdf_table: pdf_selection,
        },
        summary: QuarantineWorkerSummary {
            report,
            suppressed_cells_count: 0,
            accepted_tons_sum: "0".into(),
            parsed_ole2_biff8: false,
            zip_member: None,
            workbook: None,
            biff8_workbook: None,
            json_table: None,
            pdf_table: pdf_provenance,
            unescaped_quoting: None,
        },
    };
    let adoptions = store.join("adoptions").join(source_id);
    fs::create_dir_all(&adoptions).unwrap();
    fs::create_dir_all(store.join("rows")).unwrap();
    fs::write(store.join("rows").join(record.rows_sha256.as_str()), rows).unwrap();
    let record = to_jcs_bytes(&record, ADOPTION_BUDGET).unwrap();
    fs::write(adoptions.join(format!("{receipt}.json")), record).unwrap();
    receipt
}

/// A run manifest with the fields that the witness reads, as `fquarry-mirror` names them.
fn linked_run(
    (sequence, kind): (u64, &str),
    previous: [u8; 32],
    (source_id, receipt): (&str, &WireDigest),
) -> Vec<u8> {
    let run = json!({
        "schema": "fquarry.mirror_run.v1",
        "sequence": sequence,
        "previous": encode_hex(&previous),
        "span": { "kind": kind },
        "receipts": [
            { "source_id": source_id, "receipt": receipt },
            { "source_id": "bls.qcew", "receipt": sha256_wire_digest(b"another file") },
        ],
    });
    run.to_string().into_bytes()
}

/// What a story leaves behind: the service with its public log, and the files that the command reads.
struct Told {
    service: Service,
    store: PathBuf,
    roster: registry::OpportunityRoster,
    commitment: Proven,
    earlier: Proven,
    later: Proven,
    missed: MissedRuns,
    earlier_list: Option<ReportList>,
}

impl Told {
    fn sign(&self, opportunity: &str) -> Result<SignedFirstPrint, ForecastError> {
        let input = FirstPrint {
            roster: &self.roster,
            opportunity,
            commitment: self.commitment.clone(),
            earlier: self.earlier.clone(),
            later: self.later.clone(),
            missed: self.missed.clone(),
            store: &self.store,
            earlier_list: self.earlier_list.clone(),
            log: &self.service.log(),
        };
        witness_first_print(&input, &self.service.key, &ledger_trust(&self.service))
    }
}

impl Story {
    fn about_a_quarter() -> Self {
        Self {
            opportunity: TEXAS,
            committed: TEXAS,
            runs: [7, 9],
            linked: false,
            later_address: "https://example.org/files/mis-2026q4-conagg.pdf",
            report: Some(Report::default()),
            ..Self::default()
        }
    }

    fn sign(&self) -> Result<SignedFirstPrint, ForecastError> {
        self.tell().sign(self.opportunity)
    }

    fn tell(&self) -> Told {
        let service = Service::new();
        let store = service.dir.path().join("store");
        // Two mornings in January 2027.
        let (morning, next_morning) = (1_799_884_800, 1_799_971_200);
        let (earlier, later, earlier_list) = match &self.report {
            Some(report) => {
                let later = adopt_tons(&store, self.later_address, next_morning, report);
                let (list, digest) = report.captured_list();
                ((HUB, digest), ("usgs.mis_conagg", later), Some(list))
            }
            None => {
                let from = ("Live", self.later_address);
                let name = "the later receipt";
                let later = adopt_prices(&store, name, from, next_morning, self.later);
                let earlier = self.earlier_status.map(|status| {
                    let name = "the earlier receipt";
                    adopt_prices(&store, name, (status, SERIES), morning, self.earlier)
                });
                let none = || sha256_wire_digest(b"a receipt without a file");
                let earlier = earlier.unwrap_or_else(none);
                (("bls.ppi", earlier), ("bls.ppi", later), None)
            }
        };
        let numbered = |at: usize| (self.runs[at], self.spans[at]);
        let earlier = linked_run(numbered(0), [7; 32], (earlier.0, &earlier.1));
        let mut before = sha256(&earlier);
        let mut missed = MissedRuns::default();
        for (number, outcome) in (self.runs[0] + 1..).zip(self.between) {
            let run = if let Some(outcome) = *outcome {
                let receipt = json!({ "run": number, "outcome": { outcome: {} } }).to_string();
                let named = sha256_wire_digest(receipt.as_bytes());
                missed.receipts.push(receipt.into_bytes());
                linked_run((number, "Run"), before, ("bls.ppi", &named))
            } else {
                let exhibit = sha256_wire_digest(b"an exhibit");
                linked_run((number, "Run"), before, ("sec.edgar.exhibit", &exhibit))
            };
            before = sha256(&run);
            missed.manifests.push(run);
        }
        if !self.linked {
            before = [8; 32];
        }
        let later = linked_run(numbered(1), before, (later.0, &later.1));

        let mut roster: registry::OpportunityRoster =
            serde_json::from_str(include_str!("../../../registries/day1_tape/roster.json"))
                .unwrap();
        roster.synthetic = self.synthetic_roster;
        let (_, roster_digest) = roster.canonical_bytes_and_digest(None).unwrap();
        let frozen = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../registries/day1_tape/commitments")
            .join(self.committed)
            .join("commitment.json");
        let (mut commitment, _, _) =
            registry::decode_commitment_strict(&fs::read(frozen).unwrap()).unwrap();
        commitment.roster_digest = roster_digest;
        let (commitment, digest) = commitment.canonical_bytes_and_digest().unwrap();

        let run_label = |sequence: u64| format!("mirror-run-{sequence:06}");
        let documents = [
            (
                CommitmentKind::Forecast,
                self.committed.to_string(),
                HexBytes::parse(digest.as_str()).unwrap(),
                commitment,
            ),
            (
                CommitmentKind::MirrorRun,
                run_label(self.runs[0]),
                HexBytes(sha256(&earlier)),
                earlier,
            ),
            (
                CommitmentKind::MirrorRun,
                run_label(self.runs[1]),
                HexBytes(sha256(&later)),
                later,
            ),
        ];
        for day in 1..=3 {
            let today: Vec<_> = documents
                .iter()
                .zip(self.logged)
                .filter(|(_, logged)| *logged == day)
                .collect();
            for ((kind, label, digest, _), _) in &today {
                service.hand_in(*kind, label, *digest);
            }
            if !today.is_empty() {
                let report = service.cut(&format!("2027-01-0{day}")).unwrap();
                service.stamp(&report, BOUND_SECONDS + day * 86_400);
            }
        }
        let [commitment, earlier, later] = documents.map(|(_, label, digest, bytes)| {
            let issued = service.dir.path().join("state/issued");
            let evidence = issued
                .join(digest.to_string())
                .join(format!("{label}.time.json"));
            Proven {
                bytes,
                evidence: fs::read(evidence).unwrap(),
            }
        });
        Told {
            service,
            store,
            roster,
            commitment,
            earlier,
            later,
            missed,
            earlier_list,
        }
    }
}

impl Report {
    /// The list as the witness gets it, and the digest of the receipt that the earlier run names.
    fn captured_list(&self) -> (ReportList, WireDigest) {
        let outcome = if self.list_came {
            json!({ "Live": { "content_sha256": sha256_wire_digest(self.list.as_bytes()) } })
        } else {
            json!({ "Unavailable": { "reason": "Timeout" } })
        };
        let receipt = json!({ "source_id": HUB, "outcome": outcome }).to_string();
        let digest = sha256_wire_digest(receipt.as_bytes());
        let given = |text: &str, same: bool| {
            if same {
                text.into()
            } else {
                format!("{text} ")
            }
        };
        let list = ReportList {
            page: given(self.list, self.same[0]).into_bytes(),
            receipt: given(&receipt, self.same[1]).into_bytes(),
        };
        (list, digest)
    }
}

/// The service's trust root as the ledger reads it, with the policy for chains mined in a test.
fn ledger_trust(service: &Service) -> registry::WitnessTrustConfig {
    registry::WitnessTrustConfig {
        trust_root_id: service.trust.trust_root_id.clone(),
        witness_principal: service.trust.witness_principal.clone(),
        verification_endpoint_or_key: service.trust.verification_endpoint_or_key.clone(),
        synthetic_fixture_only: false,
        anchor_policy: TEST_ANCHOR_POLICY,
    }
}

#[test]
fn a_month_that_appears_between_two_runs_is_signed_as_its_first_print() {
    let signed = Story::default().sign().unwrap();
    let snapshot = &signed.snapshot;
    assert_eq!(snapshot.actual_value_scaled, Some(564_125));
    assert_eq!(snapshot.edition, "bls.wpu1321.2026-12.first_print");
    assert_eq!(snapshot.cell, "bls.ppi.wpu1321:US:2026-12");
    assert!(snapshot.first_print_available);

    // The ledger accepts the signature, but not for another snapshot or from another witness.
    let witness = snapshot.publication_witness.as_ref().unwrap();
    let trust = ledger_trust(&Service::new());
    let accepted = |trust: &registry::WitnessTrustConfig,
                    snapshot: &registry::MirrorSnapshotOutcome| {
        let checked = witness.verify_against_trust_root(trust, snapshot, false, "RL-AGG-03");
        checked.is_ok()
    };
    assert!(accepted(&trust, snapshot));
    let mut other_file = snapshot.clone();
    other_file.artifact_digest = sha256_wire_digest(b"another claim");
    assert!(!accepted(&trust, &other_file));
    let mut other_key = trust;
    let key = SigningKey::from_bytes(&[0x32; 32]).verifying_key();
    other_key.verification_endpoint_or_key = format!("ed25519:{}", encode_hex(key.as_bytes()));
    assert!(!accepted(&other_key, snapshot));

    // `forecast resolve` looks for the claim beside the snapshot, under its digest.
    let dir = TempDir::new().unwrap();
    let path = signed.write(dir.path()).unwrap();
    let written: registry::MirrorSnapshotOutcome =
        serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(&written, snapshot);
    let claim = fs::read(dir.path().join(format!("{}.json", written.artifact_digest))).unwrap();
    assert_eq!(
        blake3::hash(&claim).to_hex().as_str(),
        written.artifact_digest.as_str()
    );
    let claim: TableClaim = serde_json::from_slice(&claim).unwrap();
    assert_eq!(claim.period.as_deref(), Some("2026-12"));
    assert!(claim.source.synthetic);
    assert!(signed.write(dir.path()).is_err(), "nothing is overwritten");

    // Anybody with the same files gets the same bytes.
    assert_eq!(Story::default().sign().unwrap(), signed);
}

#[test]
fn every_other_story_about_the_first_print_is_refused() {
    const OUT_ALREADY: &[&str] = &[
        "WPU1321|2026|M12|true|564.000|P",
        "WPU1321|2026|M11||563.250|P",
    ];
    const WITHHELD: &[&str] = &["WPU1321|2026|M12|true|W|", "WPU1321|2026|M11||563.250|P"];
    const OTHER_SERIES: &[&str] = &["WPU1322|2026|M11|true|300.000|P"];
    const TO_JANUARY: &[&str] = &[
        "WPU1321|2027|M01|true|565.000|P",
        "WPU1321|2026|M12||564.125|P",
    ];
    let refused = |change: fn(&mut Story), code: &str, exit: i32, words: &str| {
        let mut story = Story::default();
        change(&mut story);
        let error = story.sign().unwrap_err();
        let found = (error.code.as_deref(), error.exit_code);
        assert_eq!(found, (Some(code), exit), "{words}: {error}");
        assert!(error.message.contains(words), "{words}: {error}");
    };
    let other_order =
        |change: fn(&mut Story), words: &str| refused(change, "FQUARRY-REF-222", 8, words);

    // A run is missing between the two, by its number or by its link.
    other_order(|story| story.runs = [6, 8], "do not follow each other");
    other_order(|story| story.linked = false, "do not follow each other");
    // The forecast is not older than the run that did not see the month.
    for spans in [["Backfill", "Run"], ["Run", "Backfill"]] {
        let story = Story {
            spans,
            ..Story::default()
        };
        let error = story.sign().unwrap_err();
        assert!(error.message.contains("backfill"), "{spans:?}: {error}");
    }
    let late = "before the run without the figure";
    other_order(|story| story.logged = [1, 1, 2], late);
    other_order(|story| story.logged = [2, 1, 3], late);
    other_order(|story| story.logged = [3, 1, 2], late);
    other_order(
        |story| story.committed = "rl-agg-03.wpu1321.2027-01",
        "another row or roster",
    );
    // The earlier run saw nothing, or not the publisher's own file.
    refused(
        |story| story.earlier_status = None,
        "FQUARRY-REF-267",
        8,
        "does not hold this receipt",
    );
    other_order(
        |story| story.earlier_status = Some("ArchivedSubstitute"),
        "from its publisher",
    );
    other_order(
        |story| story.later_address = "https://example.org/timeseries/WPU1321?again",
        "different addresses",
    );
    // The month was out before, or the earlier file says nothing about it.
    other_order(|story| story.earlier = OUT_ALREADY, "already has the month");
    refused(
        |story| story.earlier = WITHHELD,
        "FQUARRY-REF-201",
        3,
        "no admissible numeric",
    );
    other_order(|story| story.earlier = OTHER_SERIES, "says nothing");
    // The later file lacks the month, or is too late to show its first print.
    refused(
        |story| story.later = TO_NOVEMBER,
        "FQUARRY-REF-101",
        3,
        "nonempty population",
    );
    other_order(|story| story.later = TO_JANUARY, "first print");
    // Invented captures never close a real row.
    other_order(|story| story.synthetic_roster = false, "invented capture");
    other_order(|story| story.opportunity = "no.such.row", "no such row");
    // A run between the two got the file, or an archived copy of it, so that run is the one to show.
    other_order(
        |story| {
            story.runs = [7, 9];
            story.between = &[Some("Live")];
        },
        "between the two got a file",
    );
    other_order(
        |story| {
            story.runs = [7, 10];
            story.between = &[Some("Unavailable"), Some("ArchivedSubstitute")];
        },
        "between the two got a file",
    );
    // The chain and the numbers tell of different runs, or the month came too late.
    other_order(
        |story| {
            story.runs = [7, 10];
            story.between = &[None];
        },
        "do not follow each other",
    );
    other_order(
        |story| {
            story.runs = [7, 15];
            story.between = &[None; 7];
        },
        "within 7 runs",
    );
}

#[test]
fn runs_without_the_file_may_lie_between_the_two() {
    const FAILED: Option<&str> = Some("Unavailable");
    // A failed fetch, a run of another list, and six runs, which is the most.
    const BETWEEN: [(&[Option<&str>], u64); 3] = [
        (&[FAILED], 9),
        (&[None], 9),
        (&[FAILED, FAILED, None, FAILED, None, FAILED], 14),
    ];
    for (between, later) in BETWEEN {
        let story = Story {
            runs: [7, later],
            between,
            ..Story::default()
        };
        let snapshot = story.sign().unwrap().snapshot;
        assert_eq!(snapshot.actual_value_scaled, Some(564_125));
        let named = format!("first-print.{DECEMBER}.run-{later:06}");
        assert_eq!(snapshot.publication_witness_id, named);
    }

    // Each of them has to be shown, with the receipt of a failed fetch, in any order.
    let (between, later) = BETWEEN[2];
    let story = Story {
        runs: [7, later],
        between,
        ..Story::default()
    };
    let mut told = story.tell();
    told.missed.manifests.reverse();
    told.missed.receipts.reverse();
    told.sign(DECEMBER).unwrap();
    let refused = |told: &Told, words: &str| {
        let error = told.sign(DECEMBER).unwrap_err();
        assert_eq!(error.code.as_deref(), Some("FQUARRY-REF-222"), "{error}");
        assert!(error.message.contains(words), "{words}: {error}");
    };
    let shown = told.missed.clone();
    for at in 0..shown.manifests.len() {
        told.missed.manifests.remove(at);
        refused(&told, "a run between them is not shown");
        told.missed = shown.clone();
    }
    for at in 0..shown.receipts.len() {
        told.missed.receipts[at].push(b' ');
        refused(&told, "names a receipt that is not shown");
        told.missed = shown.clone();
    }
}

#[test]
fn a_report_that_the_earlier_list_does_not_name_is_signed_as_the_first_print_of_its_quarter() {
    // The report comes one or two runs after the list, or seven, which is the most.
    for later in [8, 9, 14] {
        let mut story = Story::about_a_quarter();
        story.runs = [7, later];
        let snapshot = story.sign().unwrap().snapshot;
        // The row counts thousands of metric tons, as the report does.
        assert_eq!(snapshot.actual_value_scaled, Some(47_300));
        assert_eq!(snapshot.edition, "usgs.mis_conagg.2026q4.first_print");
        assert_eq!(
            snapshot.cell,
            "usgs.mis_conagg.crushed_stone.sold_or_used:TX:2026-Q4"
        );
        let witness = snapshot.publication_witness.as_ref().unwrap();
        let trust = ledger_trust(&Service::new());
        witness
            .verify_against_trust_root(&trust, &snapshot, false, "RL-AGG-02")
            .unwrap();
    }
}

#[test]
fn every_other_story_about_a_quarterly_report_is_refused() {
    const LISTED: &str = "mis-2026q3-conag.pdf, https://example.org/files/MIS-2026Q4-conagg.xlsx";
    let refused = |change: fn(&mut Story, &mut Report), code: &str, exit: i32, words: &str| {
        let mut story = Story::about_a_quarter();
        let mut report = story.report.take().unwrap();
        change(&mut story, &mut report);
        story.report = Some(report);
        let error = story.sign().unwrap_err();
        let found = (error.code.as_deref(), error.exit_code);
        assert_eq!(found, (Some(code), exit), "{words}: {error}");
        assert!(error.message.contains(words), "{words}: {error}");
    };
    let other_order = |change: fn(&mut Story, &mut Report), words: &str| {
        refused(change, "FQUARRY-REF-222", 8, words);
    };

    // The report was out before, or the list says nothing about it.
    other_order(|_, report| report.list = LISTED, "already names the report");
    other_order(
        |_, report| report.list = "mis-2026q2-conagg.pdf",
        "says nothing",
    );
    other_order(|_, report| report.list_came = false, "from its publisher");
    // The witness got other files than the mirror.
    other_order(|_, report| report.same[0] = false, "the receipt names");
    other_order(|_, report| report.same[1] = false, "another receipt");
    // The report came too late, or in a run before the list.
    let days = "within 7 runs";
    other_order(|story, _| story.runs = [7, 15], days);
    other_order(|story, _| story.runs = [9, 7], days);
    other_order(|story, _| story.spans[0] = "Backfill", "backfill");
    other_order(
        |story, _| story.logged = [2, 1, 3],
        "before the run without the figure",
    );
    // The next report also prints this quarter, as a revised figure.
    other_order(
        |story, _| story.later_address = "https://example.org/files/mis-2027q1-conag.pdf",
        "another quarter",
    );
    // The same report has a table of sand and gravel, and columns for other quarters.
    let other_table = |change: fn(&mut Story, &mut Report)| {
        refused(change, "FQUARRY-REF-101", 3, "same world, measurand");
    };
    other_table(|_, report| {
        report.heading = "Construction sand and gravel sold or used by producers";
    });
    other_table(|_, report| report.column = "QTY_2026_Q3");
}

#[test]
fn a_list_of_reports_goes_with_a_quarter_and_missed_runs_with_a_month() {
    let mut quarter = Story::about_a_quarter().tell();
    let mut month = Story::default().tell();
    let refused = |told: &Told, opportunity: &str, flag: &str| {
        let error = told.sign(opportunity).unwrap_err();
        assert_eq!(error.exit_code, 2, "{opportunity}: {error}");
        assert!(error.message.contains(flag), "{error}");
    };
    month.earlier_list = quarter.earlier_list.take();
    refused(&quarter, TEXAS, "--earlier-list");
    refused(&month, DECEMBER, "--earlier-list");

    let mut quarter = Story::about_a_quarter().tell();
    quarter.missed.manifests.push(month.later.bytes);
    refused(&quarter, TEXAS, "--missed-run");
}

#[test]
fn the_first_print_command_needs_every_file_and_a_real_time_proof() {
    let told = Story::default().tell();
    let root = told.service.dir.path();
    let file = |name: &str, bytes: &[u8]| {
        let path = root.join(name);
        fs::write(&path, bytes).unwrap();
        path.display().to_string()
    };
    let key = file("witness.key", encode_hex(&[0x31; 32]).as_bytes());
    fs::set_permissions(&key, fs::Permissions::from_mode(0o400)).unwrap();
    let roster = serde_json::to_vec(&told.roster).unwrap();
    let trust = serde_json::to_vec(&told.service.trust).unwrap();
    let out = root.join("out");
    fs::create_dir(&out).unwrap();
    let flags = [
        ("--roster", file("roster.json", &roster)),
        ("--opportunity", DECEMBER.to_string()),
        ("--commitment", file("forecast", &told.commitment.bytes)),
        (
            "--commitment-evidence",
            file("forecast.time", &told.commitment.evidence),
        ),
        ("--earlier-run", file("earlier", &told.earlier.bytes)),
        (
            "--earlier-evidence",
            file("earlier.time", &told.earlier.evidence),
        ),
        ("--run", file("later", &told.later.bytes)),
        ("--evidence", file("later.time", &told.later.evidence)),
        ("--store", told.store.display().to_string()),
        ("--log", told.service.state.log_path().display().to_string()),
        ("--key", key),
        ("--witness-config", file("trust.json", &trust)),
        ("--out-dir", out.display().to_string()),
    ];
    let run = |left_out: Option<&str>| {
        let mut args = vec!["first-print".to_string()];
        for (name, value) in &flags {
            if Some(*name) != left_out {
                args.extend([name.to_string(), value.clone()]);
            }
        }
        run_cli(&args)
    };
    for (name, _) in &flags {
        assert_eq!(run(Some(name)), 2, "without {name}");
    }
    // The library signs this story under the policy for test chains. The command knows only the live policy.
    assert_eq!(run(None), 8);
    assert!(names(&out).is_empty());

    // The list of reports and its receipt come together.
    let lists = ["--earlier-list", "--earlier-list-receipt"];
    let with = |more: &[String]| {
        let mut args = vec!["first-print".to_string()];
        for (name, value) in &flags {
            args.extend([name.to_string(), value.clone()]);
        }
        args.extend_from_slice(more);
        run_cli(&args)
    };
    let given = |names: &[&str]| {
        let each = |name: &&str| [name.to_string(), file("list", b"{}")];
        with(&names.iter().flat_map(each).collect::<Vec<_>>())
    };
    for alone in lists {
        assert_eq!(given(&[alone]), 2, "only {alone}");
    }
    assert_eq!(given(&lists), 8);

    // Runs between the two come any number of times, each with a file that is there.
    for missed in ["--missed-run", "--missed-receipt"] {
        assert_eq!(given(&[missed, missed]), 8, "{missed} twice");
        assert_eq!(with(&[missed.to_string()]), 2, "{missed} without a file");
        let gone = root.join("gone").display().to_string();
        assert_eq!(with(&[missed.to_string(), gone]), 5, "{missed}");
    }
}
