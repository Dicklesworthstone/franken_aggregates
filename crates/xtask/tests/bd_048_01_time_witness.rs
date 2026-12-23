//! BD-048.01: the witness service's offline half (`xtask time-witness`), and its use for mirror runs
//! (BD-018.03).
//!
//! The `.ots` bytes in the shared fixture were written by the official `opentimestamps` library.

mod mined_chain;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, SigningKey};
use fquarry_wire::commitment_log::{CommitmentKind, CommitmentLog, TimeEvidence};
use fquarry_wire::hex::{HexBytes, decode_hex, encode_hex};
use fquarry_wire::time_anchor::{ANCHOR_POLICY, AnchorStep, BlockHeader, TimeAnchorProof};
use mined_chain::{TEST_ANCHOR_POLICY, mine_on, sha256};
use proptest::prelude::*;
use serde_json::Value;
use tempfile::TempDir;
use xtask::forecast_day1::{
    ChronologyVerdict, IntakeWitnessRecord, WitnessTrustConfig, decode_commitment_strict,
    decode_roster_strict, verify_intake_witness, witness_signing_preimage,
};
use xtask::time_witness::{
    CutReport, OtsFile, REGISTRATION_LEAD_NS, RunKind, SUBMISSION_SCHEMA, ServiceState, Submission,
    may_end_retrospective, run_cli, submit_runs, verify_run,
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
    assert_eq!(refused, ["junk.json", "link.json", "own.json"]);
    assert!(report.refused[2].1.contains("cannot witness its own"));

    let state = service.dir.path().join("state");
    assert_eq!(names(&state.join("refused")), refused);
    assert_eq!(names(&service.drop_dir()), [".unfinished"]);
    assert!(names(&state.join("inbox")).is_empty());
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
        broken[6] = broken[5].clone();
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
