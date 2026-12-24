#![forbid(unsafe_code)]
//! Integration tests for all six BD-020 `fquarry forecast` routes (`register`, `due`,
//! `show`, `score`, `resolve`, `audit`), all four §11.6 refusal -> remedy chains
//! (221 -> show, 222 -> audit --show-vintages, 223 -> lanes --show-power, 308 -> due),
//! and planted negatives for Defects #1, #2, #3, #4, #6, and #7 (`fq-fys`).

#[path = "../../xtask/tests/mined_chain/mod.rs"]
mod mined_chain;
#[path = "../../xtask/tests/mined_evidence/mod.rs"]
mod mined_evidence;

use std::fs;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::cas::{ExchangeExpectation, ExchangeRef};
use fquarry_ledger::forecast_registry::{
    BRIER_EXACT_RATIO_RULE, ByteManifestDigest, CODEC_VERSION, COMMITMENT_SIGNING_PURPOSE,
    CRPS_DISCRETE_EXACT_RULE, DIGEST_ALGORITHM, Day1TapeHeader, ExternalAvailabilityBound,
    FORECAST_COMMITMENT_SCHEMA, FORECAST_ROSTER_SCHEMA, FORECAST_TAPE_HEADER_SCHEMA,
    ForecastCommitment, ForecastTapeStore, FrozenScoringBaseline, IntakeWitnessRecord, LeadClass,
    MirrorSnapshotOutcome, OpportunityRoster, OpportunityRow, PUBLICATION_SIGNING_PURPOSE,
    PublicationWitnessRecord, StreamRole, TapeEntryIndex, TapeTrustStatus, TimeProofSource,
    WITNESS_KEY_PREFIX_ED25519, WITNESS_SIGNATURE_ALGORITHM_ED25519, WitnessSignature,
    WitnessTrustConfig, canonical_forecast_lanes_digest, read_bd048_tape_dir,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::envelope::Envelope;
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::ANCHOR_POLICY;
use mined_chain::TEST_ANCHOR_POLICY;
use mined_evidence::mined_time_evidence;
use serde_json::Value;
use tempfile::tempdir;

/// The program's entry point, except that it accepts the short chains these fixtures mine.
fn invoke(args: &[&str]) -> Envelope<Value> {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    fquarry_cli::run_with_anchor_policy(&owned, &TEST_ANCHOR_POLICY)
}

/// Run the remedy of a refusal exactly as the envelope words it.
fn follow(refused: &Envelope<Value>) -> Envelope<Value> {
    let mut argv = refused.next_actions[0].argv[1..].to_vec();
    argv.push("--json".into());
    fquarry_cli::run_with_anchor_policy(&argv, &TEST_ANCHOR_POLICY)
}

/// Fixture times are small whole seconds: a time proof is no finer than the second of a block.
fn at(seconds: i128) -> PosixNanos {
    PosixNanos(seconds * 1_000_000_000)
}

fn digest_of(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

struct CliFixture {
    tape_dir: PathBuf,
    external_trust_path: PathBuf,
    commit_bls_hex: String,
    dist_bls_path: PathBuf,
    snap_p1_path: PathBuf,
    snap_p1_artifact_hex: String,
    snap_n6_path: PathBuf,
    snap_rl04_path: PathBuf,
}

fn pending_registration_fixture(root: &Path) -> (CliFixture, PathBuf) {
    let fixture = write_bd048_cli_fixture(root);
    let entry_dir = root.join("witnessed_registration");
    fs::create_dir(&entry_dir).unwrap();
    let original = fixture.tape_dir.join("commitments/opp.bls.cli.1");
    for name in [
        "commitment.json",
        "distribution.bin",
        "baseline.bin",
        "as_of_inputs.bin",
    ] {
        fs::copy(original.join(name), entry_dir.join(name)).unwrap();
    }
    let witnesses = fixture.tape_dir.join("witnesses");
    fs::copy(
        witnesses.join("opp.bls.cli.1.json"),
        entry_dir.join("witness.json"),
    )
    .unwrap();
    fs::copy(
        witnesses.join("opp.bls.cli.1.time.json"),
        entry_dir.join("witness.time.json"),
    )
    .unwrap();
    let header_path = fixture.tape_dir.join("tape_header.json");
    let mut header: Day1TapeHeader =
        serde_json::from_slice(&fs::read(&header_path).unwrap()).unwrap();
    header
        .entries
        .retain(|entry| entry.opportunity != "opp.bls.cli.1");
    header.committed_rows = 1;
    header.open_rows = 1;
    fs::write(
        header_path,
        to_jcs_bytes(
            &header,
            DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384),
        )
        .unwrap(),
    )
    .unwrap();
    (fixture, entry_dir)
}

#[test]
fn forecast_register_appends_new_witnessed_entry_then_scores_it_after_restart() {
    let dir = tempdir().unwrap();
    let (fixture, entry_dir) = pending_registration_fixture(dir.path());
    let tape = fixture.tape_dir.to_str().unwrap();
    let trust = fixture.external_trust_path.to_str().unwrap();
    let entry = entry_dir.to_str().unwrap();
    let original_header = fs::read(fixture.tape_dir.join("tape_header.json")).unwrap();
    let args = [
        "forecast",
        "register",
        "--opportunity",
        "opp.bls.cli.1",
        "--entry-dir",
        entry,
        "--baseline",
        "seasonal_persistence_v1",
        "--dist",
        fixture.dist_bls_path.to_str().unwrap(),
        "--tape-dir",
        tape,
        "--witness-config",
        trust,
        "--json",
    ];
    let result = invoke(&args);
    assert_eq!(result.exit.as_u8(), 0, "{result:?}");
    let data = result.data.as_ref().unwrap();
    assert_eq!(data["registration_action"], "Appended");
    assert_eq!(data["journal_seq"], 1);
    assert_eq!(data["frozen_commitment_digest"], fixture.commit_bls_hex);
    assert!(
        data["evidence_cut"]
            .as_str()
            .unwrap()
            .starts_with("cut.bd020.registration.")
    );
    let admitted_head = data["journal_head"].clone();
    let retry = invoke(&args);
    assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
    assert_eq!(
        retry.data.as_ref().unwrap()["registration_action"],
        "ExactRetry"
    );
    assert_eq!(retry.data.as_ref().unwrap()["journal_head"], admitted_head);
    assert_eq!(
        fs::read(fixture.tape_dir.join("tape_header.json")).unwrap(),
        original_header
    );

    let resolved = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-03",
        "--snapshot",
        &fixture.snap_p1_artifact_hex,
        "--snapshot-file",
        fixture.snap_p1_path.to_str().unwrap(),
        "--tape-dir",
        tape,
        "--witness-config",
        trust,
        "--json",
    ]);
    assert_eq!(resolved.exit.as_u8(), 0, "{resolved:?}");
    let shown = invoke(&[
        "forecast",
        "show",
        "--opportunity",
        "opp.bls.cli.1",
        "--tape-dir",
        tape,
        "--json",
    ]);
    assert_eq!(shown.exit.as_u8(), 0, "{shown:?}");
    let receipt = &shown.data.as_ref().unwrap()["receipt"];
    assert_eq!(receipt["abs_error_forecast_scaled"], "50");
    assert_eq!(receipt["abs_error_baseline_scaled"], "200");
    assert_eq!(receipt["closure"], "resolved");
    let scored = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-03",
        "--author",
        "cli-author",
        "--tape-dir",
        tape,
        "--witness-config",
        trust,
        "--json",
    ]);
    assert_eq!(scored.exit.as_u8(), 0, "{scored:?}");
    assert_eq!(
        scored.data.as_ref().unwrap()["sum_abs_error_forecast_scaled"],
        "50"
    );
    assert_eq!(
        scored.data.as_ref().unwrap()["sum_abs_error_baseline_scaled"],
        "200"
    );
    let retry = invoke(&args);
    assert_eq!(retry.exit.as_u8(), 0, "{retry:?}");
    assert_eq!(
        retry.data.as_ref().unwrap()["registration_action"],
        "ExactRetry"
    );
    assert_eq!(retry.data.as_ref().unwrap()["journal_seq"], 2);
}

/// `fquarry_cli::run` is what the program calls. It has no option that would make it accept a chain
/// that is easier to mine than Bitcoin's, and a registration without its time proof adds nothing.
#[test]
fn forecast_register_refuses_a_missing_time_proof_and_a_chain_mined_for_the_test() {
    let dir = tempdir().unwrap();
    let (fixture, entry_dir) = pending_registration_fixture(dir.path());
    let args = [
        "forecast",
        "register",
        "--opportunity",
        "opp.bls.cli.1",
        "--entry-dir",
        entry_dir.to_str().unwrap(),
        "--baseline",
        "seasonal_persistence_v1",
        "--dist",
        fixture.dist_bls_path.to_str().unwrap(),
        "--tape-dir",
        fixture.tape_dir.to_str().unwrap(),
        "--witness-config",
        fixture.external_trust_path.to_str().unwrap(),
        "--json",
    ];
    let refused = |result: &Envelope<Value>, reason: &str| {
        assert_eq!(result.exit.as_u8(), 8, "{result:?}");
        let refusal = result.refusal.as_ref().unwrap();
        assert_eq!(refusal.code, "FQUARRY-REF-308");
        assert!(refusal.why.contains(reason), "{reason}: {}", refusal.why);
    };

    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    refused(&fquarry_cli::run(&owned), "easier than the policy");
    let store_dir = ForecastTapeStore::store_dir_for_tape(&fixture.tape_dir);
    assert!(!store_dir.join("journal.jsonl").exists());

    let proof = entry_dir.join("witness.time.json");
    let set_aside = dir.path().join("witness.time.json");
    fs::rename(&proof, &set_aside).unwrap();
    refused(&invoke(&args), "absent");
    let store = ForecastTapeStore::open_existing(&store_dir).unwrap();
    assert_eq!(store.head().seq, 0);
    assert!(!store.state().registrations.contains_key("opp.bls.cli.1"));

    fs::rename(&set_aside, &proof).unwrap();
    let admitted = invoke(&args);
    assert_eq!(admitted.exit.as_u8(), 0, "{admitted:?}");
    // The store keeps the proof itself, so a later reader can check it again.
    let store = ForecastTapeStore::open_existing(&store_dir).unwrap();
    let registration = &store.state().registrations["opp.bls.cli.1"];
    let stored = registration.cas_time_evidence_ref.clone().unwrap();
    assert_eq!(
        admitted.data.as_ref().unwrap()["cas_refs"]["time_evidence"],
        stored.as_str()
    );
    let expected = ExchangeExpectation::new(
        "forecast_time_evidence_raw",
        &registration.inputs,
        ExpectedParent::Head(store.state().roster_cas_ref.digest().clone()),
        "bd020-importer",
        "public-monitor-lane",
        BodyEncoding::Opaque,
    )
    .unwrap();
    let kept = store
        .cas()
        .get_exchange(&ExchangeRef::from_digest(stored), &expected)
        .unwrap();
    assert_eq!(kept.body, fs::read(&proof).unwrap());
}

#[test]
fn forecast_register_checks_asserted_opportunity_baseline_and_distribution_before_append() {
    let dir = tempdir().unwrap();
    let (fixture, entry_dir) = pending_registration_fixture(dir.path());
    let tape = fixture.tape_dir.to_str().unwrap();
    let trust = fixture.external_trust_path.to_str().unwrap();
    let entry = entry_dir.to_str().unwrap();
    let other_dist = dir.path().join("different_distribution.json");
    fs::write(&other_dist, br#"{"median_scaled":"1"}"#).unwrap();
    for (opportunity, baseline, distribution, code, exit) in [
        (
            "opp.dot.cli.1",
            "seasonal_persistence_v1",
            fixture.dist_bls_path.as_path(),
            "FQUARRY-REF-221",
            6,
        ),
        (
            "opp.bls.cli.1",
            "different_baseline",
            fixture.dist_bls_path.as_path(),
            "FQUARRY-REF-221",
            6,
        ),
        (
            "opp.bls.cli.1",
            "seasonal_persistence_v1",
            other_dist.as_path(),
            "FQUARRY-REF-308",
            8,
        ),
    ] {
        let result = invoke(&[
            "forecast",
            "register",
            "--opportunity",
            opportunity,
            "--entry-dir",
            entry,
            "--baseline",
            baseline,
            "--dist",
            distribution.to_str().unwrap(),
            "--tape-dir",
            tape,
            "--witness-config",
            trust,
            "--json",
        ]);
        assert_eq!(result.exit.as_u8(), exit, "{result:?}");
        assert_eq!(result.refusal.as_ref().unwrap().code, code);
        let store = ForecastTapeStore::open_existing(ForecastTapeStore::store_dir_for_tape(
            &fixture.tape_dir,
        ))
        .unwrap();
        assert_eq!(store.head().seq, 0);
        assert!(!store.state().registrations.contains_key("opp.bls.cli.1"));
    }
}

/// Signing key of the fixture's witness; the fixture's trust file holds its public half.
const FIXTURE_KEY: [u8; 32] = [9; 32];

fn sign_publication(sk: &SigningKey, witness: &mut PublicationWitnessRecord) {
    let signature = sk.sign(&witness.signing_preimage().unwrap());
    witness.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&signature.to_bytes()),
    });
}

fn write_bd048_cli_fixture(root: &Path) -> CliFixture {
    write_bd048_cli_fixture_with_rows(root, |_| {})
}

fn write_bd048_cli_fixture_with_rows(
    root: &Path,
    customize: impl FnOnce(&mut Vec<OpportunityRow>),
) -> CliFixture {
    let budget = DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);
    let tape_dir = root.join("bd048_tape");
    let snaps_dir = root.join("snapshots");
    fs::create_dir_all(&tape_dir).unwrap();
    fs::create_dir_all(&snaps_dir).unwrap();

    let sk = SigningKey::from_bytes(&FIXTURE_KEY);
    let vk = sk.verifying_key();
    let trust = WitnessTrustConfig {
        trust_root_id: "trust.cli.external.v1".into(),
        witness_principal: "cli-independent-witness".into(),
        verification_endpoint_or_key: format!(
            "{WITNESS_KEY_PREFIX_ED25519}{}",
            hex_encode(vk.as_bytes())
        ),
        synthetic_fixture_only: false,
        anchor_policy: TEST_ANCHOR_POLICY,
    };
    // External trust root strictly OUTSIDE `tape_dir`!
    let external_trust_path = root.join("external_trust_root.json");
    fs::write(&external_trust_path, to_jcs_bytes(&trust, budget).unwrap()).unwrap();

    // Two opportunities across two lanes (`RL-AGG-03` & `RL-AGG-04`) with DISTINCT baselines
    // to prove `--baseline` is scoped per opportunity (Defect #7c).
    let row_bls = OpportunityRow {
        opportunity: "opp.bls.cli.1".into(),
        lane: "RL-AGG-03".into(),
        publisher: "BLS".into(),
        series: "WPU1321".into(),
        period: "2026-12".into(),
        support: "US".into(),
        publisher_unit: "index_points".into(),
        outcome_vintage: "preliminary_first_print".into(),
        coverage: "full".into(),
        missingness_policy: "withheld".into(),
        scoring_baseline: FrozenScoringBaseline {
            baseline_id: "seasonal_persistence_v1".into(),
            scoring_rule: "mae_exact_scaled".into(),
            description: "12-month seasonal persistence".into(),
        },
        lead_class: LeadClass::RegisteredNowcast,
        intake_deadline_ns: at(200),
        earliest_disclosure_lower_bound_ns: Some(at(300)),
        resolver: "resolver.bls.v1".into(),
        due: true,
    };
    let row_dot = OpportunityRow {
        opportunity: "opp.dot.cli.1".into(),
        lane: "RL-AGG-04".into(),
        publisher: "TxDOT".into(),
        series: "ITEM-247".into(),
        period: "2026-12".into(),
        support: "TX".into(),
        publisher_unit: "USD/short_ton".into(),
        outcome_vintage: "first_bid_tab".into(),
        coverage: "full".into(),
        missingness_policy: "withheld".into(),
        scoring_baseline: FrozenScoringBaseline {
            baseline_id: "dot_seasonal_baseline_v1".into(),
            scoring_rule: "mae_exact_scaled".into(),
            description: "DOT seasonal persistence".into(),
        },
        lead_class: LeadClass::StrictForesight,
        intake_deadline_ns: at(200),
        earliest_disclosure_lower_bound_ns: Some(at(300)),
        resolver: "resolver.dot.v1".into(),
        due: true,
    };

    let lanes_digest = canonical_forecast_lanes_digest();
    let mut rows = vec![row_bls, row_dot];
    customize(&mut rows);
    let roster = OpportunityRoster {
        schema: FORECAST_ROSTER_SCHEMA.into(),
        roster_id: "roster.cli.v1".into(),
        roster_principal: "cli-roster-fixer".into(),
        lanes_file_digest: lanes_digest.clone(),
        synthetic: false,
        rows,
    };
    let (roster_bytes, roster_digest) = roster
        .canonical_bytes_and_digest(Some(&lanes_digest))
        .unwrap();
    fs::write(tape_dir.join("roster.json"), &roster_bytes).unwrap();
    fs::create_dir_all(tape_dir.join("commitments")).unwrap();
    fs::create_dir_all(tape_dir.join("witnesses")).unwrap();
    fs::create_dir_all(tape_dir.join("dispositions")).unwrap();

    let mut header_entries = Vec::new();
    let mut commit_bls_hex = String::new();
    let mut dist_bls_path = PathBuf::new();

    for row in &roster.rows {
        let opp = row.opportunity.as_str();
        let (dist_val, base_val) = if opp == "opp.bls.cli.1" {
            ("31250", "31000")
        } else {
            ("2450", "2600")
        };
        let (dist_bytes, base_bytes) = match row.scoring_baseline.scoring_rule.as_str() {
            BRIER_EXACT_RATIO_RULE => (
                b"{\"probability\":{\"num\":\"9\",\"den\":\"10\"}}".to_vec(),
                b"{\"probability\":{\"num\":\"1\",\"den\":\"2\"}}".to_vec(),
            ),
            CRPS_DISCRETE_EXACT_RULE => (
                br#"{"atoms":[{"value_scaled":"0","weight":{"num":"1","den":"2"}},{"value_scaled":"2","weight":{"num":"1","den":"2"}}]}"#.to_vec(),
                br#"{"atoms":[{"value_scaled":"2","weight":{"num":"1","den":"1"}}]}"#.to_vec(),
            ),
            _ => (
                format!("{{\"median_scaled\":\"{dist_val}\"}}").into_bytes(),
                format!("{{\"median_scaled\":\"{base_val}\"}}").into_bytes(),
            ),
        };
        let input_bytes = b"{\"as_of\":\"2026-11-30\"}".to_vec();
        let comm = ForecastCommitment {
            schema: FORECAST_COMMITMENT_SCHEMA.into(),
            roster_digest: roster_digest.clone(),
            opportunity: opp.into(),
            author: "cli-author".into(),
            lane: row.lane.clone(),
            segment: format!("seg.cli.{:?}", row.lead_class),
            lead_class: row.lead_class,
            unit: row.publisher_unit.clone(),
            target_vintage: row.outcome_vintage.clone(),
            model: digest_of(b"model-cli"),
            distribution_manifest: ByteManifestDigest::from_bytes(
                StreamRole::Distribution,
                &dist_bytes,
            ),
            baseline: row.scoring_baseline.baseline_id.clone(),
            baseline_manifest: ByteManifestDigest::from_bytes(StreamRole::Baseline, &base_bytes),
            input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &input_bytes),
            valid_at: at(250),
            known_at: ExternalAvailabilityBound {
                lower_bound_ns: Some(at(50)),
                upper_bound_ns: Some(at(90)),
            },
            resolver: row.resolver.clone(),
        };
        let (comm_bytes, comm_dig) = comm.canonical_bytes_and_digest().unwrap();
        let intake = at(100);
        let evidence = mined_time_evidence(
            &sk,
            HexBytes::parse(comm_dig.as_str()).unwrap(),
            intake.as_nanos(),
        );
        let mut wit = IntakeWitnessRecord {
            witness_id: format!("wit.{opp}"),
            witness_principal: trust.witness_principal.clone(),
            trust_root_id: trust.trust_root_id.clone(),
            commitment_digest: comm_dig.clone(),
            purpose: COMMITMENT_SIGNING_PURPOSE.into(),
            time_proof_source: TimeProofSource::IndependentWitness,
            upper_time_bound_ns: Some(intake),
            proof_digest: WireDigest::parse_hex(&evidence.proof.digest().unwrap().to_string())
                .unwrap(),
            signature: None,
        };
        let sig = sk.sign(&wit.signing_preimage().unwrap());
        wit.signature = Some(WitnessSignature {
            algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
            signature_hex: hex_encode(&sig.to_bytes()),
        });
        let wit_bytes = to_jcs_bytes(&wit, budget).unwrap();

        let opp_dir = tape_dir.join("commitments").join(opp);
        fs::create_dir_all(&opp_dir).unwrap();
        fs::write(opp_dir.join("commitment.json"), &comm_bytes).unwrap();
        fs::write(opp_dir.join("distribution.bin"), &dist_bytes).unwrap();
        fs::write(opp_dir.join("baseline.bin"), &base_bytes).unwrap();
        fs::write(opp_dir.join("as_of_inputs.bin"), &input_bytes).unwrap();
        let wit_rel = format!("witnesses/{opp}.json");
        fs::write(tape_dir.join(&wit_rel), &wit_bytes).unwrap();
        fs::write(
            tape_dir.join(format!("witnesses/{opp}.time.json")),
            evidence.to_bytes().unwrap(),
        )
        .unwrap();

        if opp == "opp.bls.cli.1" {
            commit_bls_hex = comm_dig.as_str().to_owned();
            dist_bls_path = opp_dir.join("distribution.bin");
        }
        header_entries.push(TapeEntryIndex {
            opportunity: opp.into(),
            kind: "commitment".into(),
            manifest_path: format!("commitments/{opp}/commitment.json"),
            manifest_digest: comm_dig,
            witness_path: Some(wit_rel),
            witness_digest: Some(digest_of(&wit_bytes)),
            distribution_path: Some(format!("commitments/{opp}/distribution.bin")),
            baseline_path: Some(format!("commitments/{opp}/baseline.bin")),
            input_path: Some(format!("commitments/{opp}/as_of_inputs.bin")),
        });
    }

    let header = Day1TapeHeader {
        schema: FORECAST_TAPE_HEADER_SCHEMA.into(),
        codec_version: CODEC_VERSION.into(),
        digest_algorithm: DIGEST_ALGORITHM.into(),
        lanes_file_digest: lanes_digest,
        roster_digest,
        synthetic: false,
        trust_status: TapeTrustStatus::OwnerWitnessProvisioned,
        due_rows: u64::try_from(roster.rows.len()).unwrap(),
        committed_rows: u64::try_from(roster.rows.len()).unwrap(),
        disposition_rows: 0,
        open_rows: 0,
        entries: header_entries,
    };
    fs::write(
        tape_dir.join("tape_header.json"),
        to_jcs_bytes(&header, budget).unwrap(),
    )
    .unwrap();

    let write_snap = |name: &str, opp: &str, lane: &str, edition: &str, actual: i128| {
        let art_bytes = format!("{{\"actual_value_scaled\":\"{actual}\"}}").into_bytes();
        let art_dig = digest_of(&art_bytes);
        fs::write(
            snaps_dir.join(format!("{}.json", art_dig.as_str())),
            &art_bytes,
        )
        .unwrap();
        let mut pw = PublicationWitnessRecord {
            witness_id: format!("pub.{name}"),
            witness_principal: trust.witness_principal.clone(),
            trust_root_id: trust.trust_root_id.clone(),
            opportunity: opp.into(),
            cell: format!("{opp}:2026-12"),
            artifact_digest: art_dig.clone(),
            edition: edition.into(),
            first_print_available: true,
            purpose: PUBLICATION_SIGNING_PURPOSE.into(),
            time_proof_source: TimeProofSource::IndependentWitness,
            earliest_disclosure_lower_bound_ns: Some(at(300)),
            proof_digest: digest_of(format!("pub-proof.{name}").as_bytes()),
            signature: None,
        };
        sign_publication(&sk, &mut pw);
        let snap = MirrorSnapshotOutcome {
            opportunity: opp.into(),
            lane: lane.into(),
            edition: edition.into(),
            artifact_digest: art_dig.clone(),
            cell: format!("{opp}:2026-12"),
            publication_witness_id: format!("pub.{name}"),
            publication_witness: Some(pw),
            earliest_disclosure_lower_bound_ns: Some(at(300)),
            first_print_available: true,
            actual_value_scaled: Some(actual),
            input_ancestor_upper_bound_ns: Some(at(90)),
        };
        let path = snaps_dir.join(format!("{name}.json"));
        fs::write(&path, to_jcs_bytes(&snap, budget).unwrap()).unwrap();
        (path, art_dig.as_str().to_owned())
    };

    let bls_row = roster.row_by_id("opp.bls.cli.1").unwrap();
    let dot_row = roster.row_by_id("opp.dot.cli.1").unwrap();
    let (snap_p1_path, snap_p1_artifact_hex) = write_snap(
        "snap_p1",
        "opp.bls.cli.1",
        &bls_row.lane,
        &bls_row.outcome_vintage,
        match bls_row.scoring_baseline.scoring_rule.as_str() {
            BRIER_EXACT_RATIO_RULE => 0,
            CRPS_DISCRETE_EXACT_RULE => 1,
            _ => 31_200,
        },
    );
    let (snap_n6_path, _) = write_snap(
        "snap_n6",
        "opp.bls.cli.1",
        "RL-AGG-03",
        "revised_4m",
        31_200,
    );
    let (snap_rl04_path, _) = write_snap(
        "snap_rl04",
        "opp.dot.cli.1",
        &dot_row.lane,
        &dot_row.outcome_vintage,
        match dot_row.scoring_baseline.scoring_rule.as_str() {
            BRIER_EXACT_RATIO_RULE => 0,
            CRPS_DISCRETE_EXACT_RULE => 1,
            _ => 2_400,
        },
    );

    CliFixture {
        tape_dir,
        external_trust_path,
        commit_bls_hex,
        dist_bls_path,
        snap_p1_path,
        snap_p1_artifact_hex,
        snap_n6_path,
        snap_rl04_path,
    }
}

#[test]
fn all_six_forecast_routes_all_four_remedies_and_planted_cli_negatives() {
    let tmp = tempdir().unwrap();
    let fx = write_bd048_cli_fixture(tmp.path());
    let tape = fx.tape_dir.to_string_lossy().into_owned();
    let trust_s = fx.external_trust_path.to_string_lossy().into_owned();
    let dist_s = fx.dist_bls_path.to_string_lossy().into_owned();
    let snap_p1 = fx.snap_p1_path.to_string_lossy().into_owned();
    let snap_n6 = fx.snap_n6_path.to_string_lossy().into_owned();
    let snap_rl04 = fx.snap_rl04_path.to_string_lossy().into_owned();

    // Planted negative (Defect #2): attacker plants `tape_dir/trust_root.json` and omits
    // `--witness-config` -> MUST refuse FQUARRY-REF-308 (exit 8)!
    fs::copy(&fx.external_trust_path, fx.tape_dir.join("trust_root.json")).unwrap();
    let ref_untrusted_dir = invoke(&[
        "forecast",
        "register",
        "--opportunity",
        "opp.bls.cli.1",
        "--dist",
        &dist_s,
        "--baseline",
        "seasonal_persistence_v1",
        "--tape-dir",
        &tape,
        "--json",
    ]);
    assert_eq!(ref_untrusted_dir.exit.as_u8(), 8, "{ref_untrusted_dir:?}");
    assert_eq!(
        ref_untrusted_dir.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-308"
    );

    // Planted negative (Defect #7d): `forecast show` without `--tape-dir` refuses (never echoes bogus ID).
    let show_no_tape = invoke(&[
        "forecast",
        "show",
        "--opportunity",
        "DOES_NOT_EXIST",
        "--json",
    ]);
    assert_eq!(show_no_tape.exit.as_u8(), 8);
    assert_eq!(
        show_no_tape.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-222"
    );
    assert_eq!(follow(&show_no_tape).exit.as_u8(), 0);

    // A name that the roster does not have: the next action lists its names, and asks for no trust root.
    let unknown = [
        "forecast",
        "show",
        "--opportunity",
        "opp.bls.cli",
        "--tape-dir",
        &tape,
        "--json",
    ];
    let listed = |refused: &Envelope<Value>| {
        assert_eq!(refused.refusal.as_ref().unwrap().code, "FQUARRY-REF-222");
        assert_eq!(refused.exit.as_u8(), 8, "{refused:?}");
        let due = follow(refused);
        assert_eq!(due.exit.as_u8(), 0, "{due:?}");
        let mut rows = due.data.unwrap()["opportunities"].take();
        for row in rows.as_array_mut().unwrap() {
            let disposition = row.as_object_mut().unwrap().remove("disposition");
            assert!(disposition.is_some(), "{row}");
        }
        assert!(
            rows.as_array()
                .unwrap()
                .iter()
                .any(|row| row["opportunity"] == "opp.bls.cli.1"),
            "{rows}"
        );
        rows
    };
    let without_journal = listed(&invoke(&unknown));

    // 1. forecast due -> exit 0 (2 due across all lanes, 1 in RL-AGG-03)
    let due = invoke(&[
        "forecast",
        "due",
        "--lane",
        "RL-AGG-03",
        "--tape-dir",
        &tape,
        "--json",
    ]);
    assert_eq!(due.exit.as_u8(), 0, "{due:?}");
    assert_eq!(due.data.as_ref().unwrap()["due_count"], 1);

    // 2. forecast show -> exit 0
    let show_args = [
        "forecast",
        "show",
        "--opportunity",
        "opp.bls.cli.1",
        "--tape-dir",
        &tape,
        "--json",
    ];
    let show = invoke(&show_args);
    assert_eq!(show.exit.as_u8(), 0, "{show:?}");
    assert_eq!(
        show.data.as_ref().unwrap()["witness_editable_by_agent"],
        false
    );
    // No forecast is read out before the witnesses are checked, and an absolute-error row has no distribution.
    let no_numbers = |shown: &Envelope<Value>, because: &str| {
        let data = shown.data.as_ref().unwrap();
        assert!(data["forecast"].is_null(), "{data}");
        let reason = data["forecast_absent_because"].as_str().unwrap();
        assert!(reason.contains(because), "{reason}");
    };
    no_numbers(&show, "forecast audit --tape-dir DIR --witness-config FILE");

    // 3. forecast register (positive on multi-opportunity BD-048 tape with distinct baselines + external trust config)
    let reg = invoke(&[
        "forecast",
        "register",
        "--opportunity",
        "opp.bls.cli.1",
        "--dist",
        &dist_s,
        "--baseline",
        "seasonal_persistence_v1",
        "--tape-dir",
        &tape,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(reg.exit.as_u8(), 0, "{reg:?}");
    assert_eq!(
        reg.data.as_ref().unwrap()["frozen_commitment_digest"],
        fx.commit_bls_hex
    );
    // Now from the tape's journal: the same rows in the same shape.
    assert_eq!(listed(&invoke(&unknown)), without_journal);
    no_numbers(&invoke(&show_args), "scoring rule");

    let pending_score = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-03",
        "--tape-dir",
        &tape,
        "--json",
    ]);
    assert_eq!(pending_score.exit.as_u8(), 0, "{pending_score:?}");
    let pending_data = pending_score.data.as_ref().unwrap();
    assert_eq!(pending_data["pending_count"], 1);
    assert_eq!(pending_data["score_cohort_count"], 1);
    assert!(pending_data["net_mae_improvement_scaled"].is_null());

    // 4. REF-221 (exit 6) on alternate --baseline -> remedy `forecast show`
    let ref221 = invoke(&[
        "forecast",
        "register",
        "--opportunity",
        "opp.bls.cli.1",
        "--dist",
        &dist_s,
        "--baseline",
        "wrong_baseline",
        "--tape-dir",
        &tape,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(ref221.exit.as_u8(), 6);
    assert_eq!(ref221.refusal.as_ref().unwrap().code, "FQUARRY-REF-221");
    assert_eq!(ref221.next_actions[0].argv[1..3], ["forecast", "show"]);
    assert_eq!(follow(&ref221).exit.as_u8(), 0);

    // Planted negative (Defect #7b): `--lane RL-AGG-01` vs RL-AGG-03 snapshot refuses REF-222!
    let bad_lane_res = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-01",
        "--tape-dir",
        &tape,
        "--snapshot-file",
        &snap_p1,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(bad_lane_res.exit.as_u8(), 8);
    assert_eq!(
        bad_lane_res.refusal.as_ref().unwrap().code,
        "FQUARRY-REF-222"
    );

    // 5. forecast resolve (P1) with --snapshot digest check -> exit 0, scored strictly from CAS!
    let res = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-03",
        "--tape-dir",
        &tape,
        "--snapshot",
        &fx.snap_p1_artifact_hex,
        "--snapshot-file",
        &snap_p1,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(res.exit.as_u8(), 0, "{res:?}");
    let rcpt = &res.data.as_ref().unwrap()["receipt"];
    assert_eq!(rcpt["scored"], true);
    assert_eq!(rcpt["forecast_value_scaled"], "31250");
    assert_eq!(rcpt["baseline_value_scaled"], "31000");
    assert_eq!(rcpt["abs_error_forecast_scaled"], "50");
    assert_eq!(rcpt["abs_error_baseline_scaled"], "200");

    // Planted negative (Defect #3a): SECOND `forecast resolve` on same opportunity MUST refuse
    // REF-222 (exit 8) because resolution persisted to append-only journal!
    let res_dup = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-03",
        "--tape-dir",
        &tape,
        "--snapshot-file",
        &snap_p1,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(res_dup.exit.as_u8(), 8);
    assert_eq!(res_dup.refusal.as_ref().unwrap().code, "FQUARRY-REF-222");

    // 6. REF-222 (exit 8) on wrong revision N6 -> remedy `forecast audit --lane RL-AGG-03 --show-vintages`
    let ref222 = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-03",
        "--tape-dir",
        &tape,
        "--snapshot-file",
        &snap_n6,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(ref222.exit.as_u8(), 8);
    assert_eq!(ref222.refusal.as_ref().unwrap().code, "FQUARRY-REF-222");
    assert_eq!(ref222.next_actions[0].argv[1..3], ["forecast", "audit"]);
    assert_eq!(follow(&ref222).exit.as_u8(), 0);

    // Persisted audit shows RL-AGG-03 closed_dispositions == 1, closed_ratio_equals_one == true!
    let audit = invoke(&[
        "forecast",
        "audit",
        "--lane",
        "RL-AGG-03",
        "--show-vintages",
        "--tape-dir",
        &tape,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(audit.exit.as_u8(), 0, "{audit:?}");
    assert_eq!(audit.data.as_ref().unwrap()["show_vintages"], true);
    assert_eq!(
        audit.data.as_ref().unwrap()["coverage"]["closed_dispositions"],
        1
    );
    assert_eq!(
        audit.data.as_ref().unwrap()["coverage"]["closed_ratio_equals_one"],
        true
    );

    // Resolve RL-AGG-04 opportunity so `forecast score` observes 1 real scored RL-AGG-04 item!
    let res_dot = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-04",
        "--tape-dir",
        &tape,
        "--snapshot-file",
        &snap_rl04,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(res_dot.exit.as_u8(), 0, "{res_dot:?}");

    // 7. Planted negatives & positives for `forecast score` (Defect #7a):
    //    - nonexistent --tape-dir -> exit 5
    //    - RL-AGG-03 computes real persisted score (net_mae_improvement = 150) & dot_monitor = null
    //    - the default scopes to DOT only, and raw rows never certify effective information
    //    - explicit external trust is required for fresh witness verification
    //    - RL-AGG-04 --require-promoted WITH verified tape (<341 items) -> REF-223 (exit 4) -> lanes --show-power
    //    - RL-AGG-04 --require-promoted WITHOUT tape/witness -> REF-308 (exit 8) -> due
    let score_missing_dir = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-04",
        "--tape-dir",
        "/nonexistent/path/bd020",
        "--json",
    ]);
    assert_eq!(score_missing_dir.exit.as_u8(), 5);

    let default_score = invoke(&["forecast", "score", "--tape-dir", &tape, "--json"]);
    assert_eq!(default_score.exit.as_u8(), 0, "{default_score:?}");
    let default_data = default_score.data.as_ref().unwrap();
    assert_eq!(default_data["lane"], "RL-AGG-04");
    assert_eq!(default_data["registered_count"], 1);
    assert_eq!(default_data["scored_count"], 1);
    assert_eq!(default_data["net_mae_improvement_scaled"], "150");
    assert_eq!(default_data["coverage"]["due_roster_rows"], 1);
    assert_eq!(default_data["witness_verified"], false);
    assert_eq!(
        default_data["witness_assurance"],
        "RecordedAtImportNotReverified"
    );

    let score_bls = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-03",
        "--author",
        "cli-author",
        "--tape-dir",
        &tape,
        "--json",
    ]);
    assert_eq!(score_bls.exit.as_u8(), 0, "{score_bls:?}");
    assert_eq!(score_bls.data.as_ref().unwrap()["scored_count"], 1);
    assert_eq!(
        score_bls.data.as_ref().unwrap()["net_mae_improvement_scaled"],
        "150"
    );
    assert!(score_bls.data.as_ref().unwrap()["dot_monitor"].is_null());

    let score_dot = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-04",
        "--author",
        "cli-author",
        "--tape-dir",
        &tape,
        "--witness-config",
        &trust_s,
        "--json",
    ]);
    assert_eq!(score_dot.exit.as_u8(), 0, "{score_dot:?}");
    assert_eq!(score_dot.data.as_ref().unwrap()["witness_verified"], true);
    assert_eq!(score_dot.data.as_ref().unwrap()["raw_scored_items"], 1);
    assert_eq!(
        score_dot.data.as_ref().unwrap()["dot_monitor"]["audited_effective_items"],
        0
    );
    assert!(score_dot.data.as_ref().unwrap()["audited_effective_items"].is_null());
    assert_eq!(
        score_dot.data.as_ref().unwrap()["dot_monitor"]["skill_claim_status"],
        "Pending"
    );

    let ref223 = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-04",
        "--tape-dir",
        &tape,
        "--witness-config",
        &trust_s,
        "--require-promoted",
        "--json",
    ]);
    assert_eq!(ref223.exit.as_u8(), 4, "{ref223:?}");
    assert_eq!(ref223.refusal.as_ref().unwrap().code, "FQUARRY-REF-223");
    assert_eq!(
        ref223.next_actions[0].argv,
        ["fquarry", "forecast", "lanes", "--show-power"]
    );
    let lanes = invoke(&["forecast", "lanes", "--show-power", "--json"]);
    assert_eq!(lanes.exit.as_u8(), 0);

    // 8. REF-308 (exit 8) on unwitnessed register -> remedy `forecast due --lane RL-AGG-01`
    let ref308 = invoke(&[
        "forecast",
        "register",
        "--opportunity",
        "opp.unwitnessed",
        "--json",
    ]);
    assert_eq!(ref308.exit.as_u8(), 8);
    assert_eq!(ref308.refusal.as_ref().unwrap().code, "FQUARRY-REF-308");
    assert_eq!(ref308.next_actions[0].argv[1..3], ["forecast", "due"]);
    assert_eq!(follow(&ref308).exit.as_u8(), 0);
}

#[test]
fn scores_pool_only_matching_target_units_supports_and_baselines() {
    // Both rows have forecast loss 50 and baseline loss 200. The combined improvement
    // is 300 only when their declared scoring scopes match.
    for difference in ["none", "unit", "support", "baseline", "series"] {
        let tmp = tempdir().unwrap();
        let fx = write_bd048_cli_fixture_with_rows(tmp.path(), |rows| {
            let opportunity = rows[0].opportunity.clone();
            rows[0] = rows[1].clone();
            rows[0].opportunity = opportunity;
            match difference {
                "none" => {}
                "unit" => rows[0].publisher_unit = "USD/cubic_yard".into(),
                "support" => rows[0].support = "TX:other-project".into(),
                "baseline" => rows[0].scoring_baseline.baseline_id = "other-frozen-baseline".into(),
                "series" => rows[0].series = "ITEM-340".into(),
                _ => unreachable!(),
            }
        });
        let tape = fx.tape_dir.to_string_lossy().into_owned();
        let trust = fx.external_trust_path.to_string_lossy().into_owned();
        for snapshot in [&fx.snap_p1_path, &fx.snap_rl04_path] {
            let snapshot = snapshot.to_string_lossy().into_owned();
            let result = invoke(&[
                "forecast",
                "resolve",
                "--lane",
                "RL-AGG-04",
                "--tape-dir",
                &tape,
                "--snapshot-file",
                &snapshot,
                "--witness-config",
                &trust,
                "--json",
            ]);
            assert_eq!(result.exit.as_u8(), 0, "{difference}: {result:?}");
        }
        let args = [
            "forecast",
            "score",
            "--lane",
            "RL-AGG-04",
            "--tape-dir",
            &tape,
            "--json",
        ];
        let result = invoke(&args);
        assert_eq!(result.exit.as_u8(), 0, "{difference}: {result:?}");
        let data = result.data.as_ref().unwrap();
        assert_eq!(data["scored_count"], 2);
        assert_eq!(data["coverage"]["due_roster_rows"], 2);
        if difference == "none" {
            assert_eq!(data["score_cohort_count"], 1);
            assert_eq!(data["sum_abs_error_forecast_scaled"], "100");
            assert_eq!(data["sum_abs_error_baseline_scaled"], "400");
            assert_eq!(data["net_mae_improvement_scaled"], "300");
        } else {
            assert_eq!(data["score_cohort_count"], 2);
            assert!(data["sum_abs_error_forecast_scaled"].is_null());
            assert!(data["sum_abs_error_baseline_scaled"].is_null());
            assert!(data["net_mae_improvement_scaled"].is_null());
            for cohort in data["score_cohorts"].as_array().unwrap() {
                assert_eq!(cohort["scored_count"], 1);
                assert_eq!(cohort["net_mae_improvement_scaled"], "150");
            }
        }
        let repeated = invoke(&args);
        assert_eq!(
            repeated.data.as_ref().unwrap()["score_cohorts"],
            data["score_cohorts"]
        );
    }
}

#[test]
fn exact_brier_scores_survive_replay_and_never_mix_with_point_losses() {
    // For an event that did not occur: .9^2 = .81, .5^2 = .25, d = -.56.
    // Two matching rows therefore sum to 1.62 and .50, with mean d = -.56.
    for mixed_rules in [false, true] {
        let tmp = tempdir().unwrap();
        let fx = write_bd048_cli_fixture_with_rows(tmp.path(), |rows| {
            let opportunity = rows[0].opportunity.clone();
            rows[0] = rows[1].clone();
            rows[0].opportunity = opportunity;
            rows[0].publisher_unit = "binary_event_indicator".into();
            rows[0].scoring_baseline.scoring_rule = BRIER_EXACT_RATIO_RULE.into();
            if !mixed_rules {
                rows[1].publisher_unit = "binary_event_indicator".into();
                rows[1].scoring_baseline.scoring_rule = BRIER_EXACT_RATIO_RULE.into();
            }
        });
        let tape = fx.tape_dir.to_string_lossy().into_owned();
        let trust = fx.external_trust_path.to_string_lossy().into_owned();
        let pending = invoke(&[
            "forecast",
            "score",
            "--lane",
            "RL-AGG-04",
            "--tape-dir",
            &tape,
            "--witness-config",
            &trust,
            "--json",
        ]);
        assert_eq!(pending.exit.as_u8(), 0, "{pending:?}");
        assert!(pending.data.as_ref().unwrap()["brier_score_totals"].is_null());
        assert_eq!(pending.data.as_ref().unwrap()["scored_count"], 0);

        let conflict = invoke(&[
            "forecast",
            "register",
            "--opportunity",
            "opp.bls.cli.1",
            "--baseline",
            "alternate-probability-baseline",
            "--tape-dir",
            &tape,
            "--witness-config",
            &trust,
            "--json",
        ]);
        assert_eq!(conflict.exit.as_u8(), 6, "{conflict:?}");
        assert_eq!(conflict.refusal.as_ref().unwrap().code, "FQUARRY-REF-221");

        for (index, snapshot) in [&fx.snap_p1_path, &fx.snap_rl04_path].iter().enumerate() {
            let snapshot = snapshot.to_string_lossy().into_owned();
            let resolved = invoke(&[
                "forecast",
                "resolve",
                "--lane",
                "RL-AGG-04",
                "--tape-dir",
                &tape,
                "--snapshot-file",
                &snapshot,
                "--witness-config",
                &trust,
                "--json",
            ]);
            assert_eq!(resolved.exit.as_u8(), 0, "{resolved:?}");
            let receipt = &resolved.data.as_ref().unwrap()["receipt"];
            if index == 0 || !mixed_rules {
                assert_eq!(receipt["brier_score"]["actual_outcome"], false);
                assert_eq!(
                    receipt["brier_score"]["improvement"],
                    serde_json::json!({"num":"-14","den":"25"})
                );
                for field in [
                    "forecast_value_scaled",
                    "baseline_value_scaled",
                    "actual_value_scaled",
                    "abs_error_forecast_scaled",
                    "abs_error_baseline_scaled",
                ] {
                    assert!(receipt[field].is_null(), "Brier must not populate {field}");
                }
            } else {
                assert!(receipt.get("brier_score").is_none());
            }
        }

        // No trust argument: reopen and replay the retained commitments and outcomes.
        let score = invoke(&[
            "forecast",
            "score",
            "--lane",
            "RL-AGG-04",
            "--tape-dir",
            &tape,
            "--json",
        ]);
        assert_eq!(score.exit.as_u8(), 0, "{score:?}");
        let data = score.data.as_ref().unwrap();
        assert_eq!(data["scored_count"], 2);
        assert!(data["sum_abs_error_forecast_scaled"].is_null());
        assert!(data["sum_abs_error_baseline_scaled"].is_null());
        assert!(data["net_mae_improvement_scaled"].is_null());
        assert_eq!(data["dot_monitor"]["skill_claim_status"], "Pending");
        assert_eq!(data["dot_monitor"]["audited_effective_items"], 0);
        assert!(data["audited_effective_items"].is_null());
        let cohorts = data["score_cohorts"].as_array().unwrap();
        if mixed_rules {
            assert_eq!(cohorts.len(), 2);
            assert!(data["brier_score_totals"].is_null());
            let point = cohorts
                .iter()
                .find(|c| c["scope"]["scoring_rule"] == "mae_exact_scaled")
                .unwrap();
            assert_eq!(point["net_mae_improvement_scaled"], "150");
            assert!(point["brier_score_totals"].is_null());
        } else {
            assert_eq!(cohorts.len(), 1);
            assert_eq!(
                data["brier_score_totals"]["sum_forecast_loss"],
                serde_json::json!({"num":"81","den":"50"})
            );
            assert_eq!(
                data["brier_score_totals"]["sum_baseline_loss"],
                serde_json::json!({"num":"1","den":"2"})
            );
            assert_eq!(
                data["brier_score_totals"]["net_improvement"],
                serde_json::json!({"num":"-28","den":"25"})
            );
        }
        let brier = cohorts
            .iter()
            .find(|c| c["scope"]["scoring_rule"] == BRIER_EXACT_RATIO_RULE)
            .unwrap();
        assert!(brier["sum_abs_error_forecast_scaled"].is_null());
        assert_eq!(
            brier["brier_score_totals"]["mean_forecast_loss"],
            serde_json::json!({"num":"81","den":"100"})
        );
        assert_eq!(
            brier["brier_score_totals"]["mean_baseline_loss"],
            serde_json::json!({"num":"1","den":"4"})
        );
        assert_eq!(
            brier["brier_score_totals"]["mean_improvement"],
            serde_json::json!({"num":"-14","den":"25"})
        );
    }
}

#[test]
fn exact_crps_scores_survive_replay_and_keep_distinct_loss_units() {
    // X assigns half its mass to each of 0 and 2, and y=1. Independently,
    // E|X-y| - E|X-X'|/2 = 1 - 1/2 = 1/2. The point baseline at 2 loses 1.
    for other_rule in [
        CRPS_DISCRETE_EXACT_RULE,
        "mae_exact_scaled",
        BRIER_EXACT_RATIO_RULE,
    ] {
        let tmp = tempdir().unwrap();
        let fx = write_bd048_cli_fixture_with_rows(tmp.path(), |rows| {
            let opportunity = rows[0].opportunity.clone();
            rows[0] = rows[1].clone();
            rows[0].opportunity = opportunity;
            rows[0].scoring_baseline.scoring_rule = CRPS_DISCRETE_EXACT_RULE.into();
            rows[1].scoring_baseline.scoring_rule = other_rule.into();
            if other_rule == BRIER_EXACT_RATIO_RULE {
                rows[1].publisher_unit = "binary_event_indicator".into();
            }
        });
        let tape = fx.tape_dir.to_string_lossy().into_owned();
        let trust = fx.external_trust_path.to_string_lossy().into_owned();
        let pending = invoke(&[
            "forecast",
            "score",
            "--tape-dir",
            &tape,
            "--witness-config",
            &trust,
            "--json",
        ]);
        assert_eq!(pending.exit.as_u8(), 0, "{pending:?}");
        assert_eq!(pending.data.as_ref().unwrap()["scored_count"], 0);
        assert!(pending.data.as_ref().unwrap()["crps_score_totals"].is_null());
        assert!(pending.data.as_ref().unwrap()["interval_calibration"].is_null());

        // The same X read out: F(0) = 1/2, so the lower middle value 0 is the median, and every central range is 0..2.
        let shown = invoke(&[
            "forecast",
            "show",
            "--opportunity",
            "opp.bls.cli.1",
            "--tape-dir",
            &tape,
            "--json",
        ]);
        assert_eq!(shown.exit.as_u8(), 0, "{other_rule}: {shown:?}");
        let shown = shown.data.as_ref().unwrap();
        assert!(shown["forecast_absent_because"].is_null());
        let forecast = &shown["forecast"];
        assert_eq!(forecast["unit"], shown["opportunity"]["publisher_unit"]);
        let range = |num: &str, den: &str, lower: &str| {
            serde_json::json!({
                "nominal_coverage": {"num": num, "den": den},
                "lower_scaled": lower,
                "upper_scaled": "2",
            })
        };
        let ranges = |lower: &str| {
            serde_json::json!([
                range("1", "2", lower),
                range("4", "5", lower),
                range("19", "20", lower)
            ])
        };
        assert_eq!(
            forecast["committed"],
            serde_json::json!({
                "distinct_values": 2,
                "lowest_scaled": "0",
                "median_scaled": "0",
                "highest_scaled": "2",
                "central_ranges": ranges("0"),
            })
        );
        assert_eq!(
            forecast["baseline"],
            serde_json::json!({
                "distinct_values": 1,
                "lowest_scaled": "2",
                "median_scaled": "2",
                "highest_scaled": "2",
                "central_ranges": ranges("2"),
            })
        );

        for (index, snapshot) in [&fx.snap_p1_path, &fx.snap_rl04_path].iter().enumerate() {
            let snapshot = snapshot.to_string_lossy().into_owned();
            let resolved = invoke(&[
                "forecast",
                "resolve",
                "--lane",
                "RL-AGG-04",
                "--tape-dir",
                &tape,
                "--snapshot-file",
                &snapshot,
                "--witness-config",
                &trust,
                "--json",
            ]);
            assert_eq!(resolved.exit.as_u8(), 0, "{other_rule}: {resolved:?}");
            let receipt = &resolved.data.as_ref().unwrap()["receipt"];
            if index == 0 || other_rule == CRPS_DISCRETE_EXACT_RULE {
                assert_eq!(
                    receipt["crps_score"],
                    serde_json::json!({
                        "actual_value_scaled": "1",
                        "forecast_loss_scaled": {"num":"1","den":"2"},
                        "baseline_loss_scaled": {"num":"1","den":"1"},
                        "improvement_scaled": {"num":"1","den":"2"},
                    })
                );
                assert!(receipt.get("brier_score").is_none());
                for field in [
                    "forecast_value_scaled",
                    "baseline_value_scaled",
                    "actual_value_scaled",
                    "abs_error_forecast_scaled",
                    "abs_error_baseline_scaled",
                ] {
                    assert!(receipt[field].is_null(), "CRPS must not populate {field}");
                }
            } else {
                assert!(receipt.get("crps_score").is_none());
            }
        }

        // This new invocation replays retained commitments and archived outcomes.
        let score = invoke(&["forecast", "score", "--tape-dir", &tape, "--json"]);
        assert_eq!(score.exit.as_u8(), 0, "{other_rule}: {score:?}");
        let data = score.data.as_ref().unwrap();
        assert_eq!(data["lane"], "RL-AGG-04");
        assert_eq!(data["scored_count"], 2);
        assert_eq!(data["coverage"]["due_roster_rows"], 2);
        assert!(data["sum_abs_error_forecast_scaled"].is_null());
        assert!(data["brier_score_totals"].is_null());
        assert!(data["audited_effective_items"].is_null());
        assert_eq!(data["dot_monitor"]["audited_effective_items"], 0);
        assert_eq!(data["dot_monitor"]["skill_claim_status"], "Pending");
        let cohorts = data["score_cohorts"].as_array().unwrap();
        let crps = cohorts
            .iter()
            .find(|c| c["scope"]["scoring_rule"] == CRPS_DISCRETE_EXACT_RULE)
            .unwrap();
        assert!(crps["sum_abs_error_forecast_scaled"].is_null());
        assert!(crps["brier_score_totals"].is_null());
        let totals = &crps["crps_score_totals"];
        assert_eq!(
            totals["mean_forecast_loss_scaled"],
            serde_json::json!({"num":"1","den":"2"})
        );
        assert_eq!(
            totals["mean_baseline_loss_scaled"],
            serde_json::json!({"num":"1","den":"1"})
        );
        assert_eq!(
            totals["mean_improvement_scaled"],
            serde_json::json!({"num":"1","den":"2"})
        );
        let calibration = &crps["interval_calibration"];
        let count = if other_rule == CRPS_DISCRETE_EXACT_RULE {
            2u64
        } else {
            1
        };
        assert_eq!(calibration["schema"], "fquarry.discrete_calibration.v1");
        assert_eq!(calibration["denominator"], count);
        assert_eq!(calibration["unscored_registered_count"], 0);
        assert_eq!(calibration["score_status"], "AvailableCaseDescriptiveOnly");
        assert_eq!(calibration["quantile_rule"], "InverseCdfEqualTailed");
        assert_eq!(calibration["coverage_rule"], "InclusiveEndpoints");
        for (level, penalty) in calibration["levels"]
            .as_array()
            .unwrap()
            .iter()
            .zip([4, 10, 40])
        {
            assert_eq!(level["denominator"], count);
            assert_eq!(
                level["forecast"]["coverage"],
                serde_json::json!({"num":"1","den":"1"})
            );
            assert_eq!(
                level["baseline"]["coverage"],
                serde_json::json!({"num":"0","den":"1"})
            );
            assert_eq!(
                level["forecast"]["sum_width_scaled"],
                (2 * count).to_string()
            );
            assert_eq!(level["baseline"]["sum_width_scaled"], "0");
            assert_eq!(
                level["forecast"]["sum_interval_score_scaled"],
                (2 * count).to_string()
            );
            assert_eq!(
                level["baseline"]["sum_interval_score_scaled"],
                (penalty * count).to_string()
            );
            assert_eq!(
                level["net_interval_score_improvement_scaled"],
                ((penalty - 2) * count).to_string()
            );
        }
        for observation in calibration["observations"].as_array().unwrap() {
            assert_eq!(observation["actual_value_scaled"], "1");
            assert_eq!(
                observation["forecast"]["pit_lower"],
                serde_json::json!({"num":"1","den":"2"})
            );
            assert_eq!(
                observation["forecast"]["pit_upper"],
                serde_json::json!({"num":"1","den":"2"})
            );
            assert_eq!(
                observation["baseline"]["pit_lower"],
                serde_json::json!({"num":"0","den":"1"})
            );
            assert_eq!(
                observation["baseline"]["pit_upper"],
                serde_json::json!({"num":"0","den":"1"})
            );
        }
        if other_rule == CRPS_DISCRETE_EXACT_RULE {
            assert_eq!(cohorts.len(), 1);
            assert_eq!(&data["crps_score_totals"], totals);
            assert_eq!(&data["interval_calibration"], calibration);
            assert_eq!(
                totals["sum_forecast_loss_scaled"],
                serde_json::json!({"num":"1","den":"1"})
            );
            assert_eq!(
                totals["sum_baseline_loss_scaled"],
                serde_json::json!({"num":"2","den":"1"})
            );
            assert_eq!(
                totals["net_improvement_scaled"],
                serde_json::json!({"num":"1","den":"1"})
            );
        } else {
            assert_eq!(cohorts.len(), 2);
            assert!(data["crps_score_totals"].is_null());
            assert!(data["interval_calibration"].is_null());
            assert_eq!(
                totals["sum_forecast_loss_scaled"],
                serde_json::json!({"num":"1","den":"2"})
            );
            assert_eq!(
                totals["sum_baseline_loss_scaled"],
                serde_json::json!({"num":"1","den":"1"})
            );
            assert_eq!(
                totals["net_improvement_scaled"],
                serde_json::json!({"num":"1","den":"2"})
            );
            let other = cohorts
                .iter()
                .find(|c| c["scope"]["scoring_rule"] == other_rule)
                .unwrap();
            assert!(other["crps_score_totals"].is_null());
            assert!(other["interval_calibration"].is_null());
        }
    }
}

#[test]
fn interval_calibration_keeps_pending_coverage_and_repeated_reads_at_the_same_head() {
    let tmp = tempdir().unwrap();
    let fx = write_bd048_cli_fixture_with_rows(tmp.path(), |rows| {
        let opportunity = rows[0].opportunity.clone();
        rows[0] = rows[1].clone();
        rows[0].opportunity = opportunity;
        for row in rows {
            row.scoring_baseline.scoring_rule = CRPS_DISCRETE_EXACT_RULE.into();
        }
    });
    let tape = fx.tape_dir.to_string_lossy().into_owned();
    let trust = fx.external_trust_path.to_string_lossy().into_owned();
    let snapshot = fx.snap_p1_path.to_string_lossy().into_owned();
    let resolved = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-04",
        "--tape-dir",
        &tape,
        "--snapshot-file",
        &snapshot,
        "--witness-config",
        &trust,
        "--json",
    ]);
    assert_eq!(resolved.exit.as_u8(), 0, "{resolved:?}");
    let resolved_head = &resolved.data.as_ref().unwrap()["journal_head"];
    let args = ["forecast", "score", "--tape-dir", &tape, "--json"];
    let first = invoke(&args);
    assert_eq!(first.exit.as_u8(), 0, "{first:?}");
    let data = first.data.as_ref().unwrap();
    assert_eq!(data["registered_count"], 2);
    assert_eq!(data["scored_count"], 1);
    assert_eq!(data["pending_count"], 1);
    assert_eq!(data["coverage"]["due_roster_rows"], 2);
    assert_eq!(data["interval_calibration"]["denominator"], 1);
    assert_eq!(data["interval_calibration"]["unscored_registered_count"], 1);
    assert_eq!(
        data["interval_calibration"]["observations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(&data["journal_head"], resolved_head);
    assert_eq!(invoke(&args).data, first.data);
    assert_eq!(data["dot_monitor"]["skill_claim_status"], "Pending");
    assert!(data["audited_effective_items"].is_null());
}

/// The refusal must not suggest `forecast audit` again: without a tape that answers the same.
#[test]
fn audit_without_a_tape_is_a_usage_error() {
    let refused = invoke(&["forecast", "audit", "--show-vintages", "--json"]);
    assert_eq!(refused.exit.as_u8(), 2, "{refused:?}");
    let refusal = refused.refusal.as_ref().unwrap();
    assert_eq!(refusal.code, "FQUARRY-REF-492");
    assert!(refusal.why.contains("--tape-dir"), "{refusal:?}");
    assert_ne!(refused.next_actions[0].argv[1..3], ["forecast", "audit"]);
}

/// Without a tape there is nothing that a trust root could verify, so the option must not pass unnoticed.
#[test]
fn score_refuses_a_witness_config_without_a_tape() {
    let tmp = tempdir().unwrap();
    let missing = tmp.path().join("no-such-trust.json");
    let missing = missing.to_string_lossy().into_owned();
    let refused = invoke(&["forecast", "score", "--witness-config", &missing, "--json"]);
    assert_eq!(refused.exit.as_u8(), 2, "{refused:?}");
    let refusal = refused.refusal.as_ref().unwrap();
    assert_eq!(refusal.code, "FQUARRY-REF-492");
    assert!(refused.data.is_none(), "{refused:?}");
    let plain = invoke(&["forecast", "score", "--json"]);
    assert_eq!(plain.exit.as_u8(), 0, "{plain:?}");
    assert_eq!(
        plain.data.as_ref().unwrap()["witness_assurance"],
        "NoTapeLoaded"
    );
}

#[test]
fn raw_dot_panel_at_information_target_stays_descriptive() {
    let tmp = tempdir().unwrap();
    let fx = write_bd048_cli_fixture_with_rows(tmp.path(), |rows| {
        let template = rows[1].clone();
        for index in 1..341 {
            let mut row = template.clone();
            row.opportunity = format!("opp.dot.cli.extra.{index}");
            rows.push(row);
        }
    });
    let mut trust: WitnessTrustConfig =
        serde_json::from_slice(&fs::read(&fx.external_trust_path).unwrap()).unwrap();
    // A trust file cannot name a policy: what is read from one always asks for Bitcoin's own work.
    assert_eq!(trust.anchor_policy, ANCHOR_POLICY);
    trust.anchor_policy = TEST_ANCHOR_POLICY;
    let tape = read_bd048_tape_dir(&fx.tape_dir, &trust, false, None).unwrap();
    let cut = EvidenceCutId::new("cut.bd020.day1-import").unwrap();
    let mut store = ForecastTapeStore::import_or_verify(
        ForecastTapeStore::store_dir_for_tape(&fx.tape_dir),
        &tape,
        &trust,
        &cut,
        false,
        None,
    )
    .unwrap();
    let snapshot: MirrorSnapshotOutcome =
        serde_json::from_slice(&fs::read(&fx.snap_rl04_path).unwrap()).unwrap();
    let artifact = fs::read(
        fx.snap_rl04_path
            .parent()
            .unwrap()
            .join(format!("{}.json", snapshot.artifact_digest.as_str())),
    )
    .unwrap();
    let opportunities: Vec<_> = store
        .state()
        .registrations
        .values()
        .filter(|registration| registration.lane == "RL-AGG-04")
        .map(|registration| registration.opportunity.clone())
        .collect();
    assert_eq!(opportunities.len(), 341);
    for opportunity in opportunities {
        let mut outcome = snapshot.clone();
        outcome.cell = format!("{opportunity}:2026-12");
        outcome.opportunity = opportunity;
        // One signed witness covers one row, so every row of the panel gets its own.
        let witness = outcome.publication_witness.as_mut().unwrap();
        witness.cell.clone_from(&outcome.cell);
        witness.opportunity.clone_from(&outcome.opportunity);
        sign_publication(&SigningKey::from_bytes(&FIXTURE_KEY), witness);
        store
            .resolve_against_snapshot(&outcome, &artifact, &trust, false)
            .unwrap();
    }
    let tape_dir = fx.tape_dir.to_string_lossy().into_owned();
    let trust_path = fx.external_trust_path.to_string_lossy().into_owned();
    let result = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-04",
        "--tape-dir",
        &tape_dir,
        "--witness-config",
        &trust_path,
        "--json",
    ]);
    assert_eq!(result.exit.as_u8(), 0, "{result:?}");
    let data = result.data.as_ref().unwrap();
    assert_eq!(data["raw_scored_items"], 341);
    assert_eq!(data["witness_verified"], true);
    assert_eq!(data["dot_monitor"]["audited_effective_items"], 0);
    assert_eq!(data["dot_monitor"]["skill_claim_status"], "Pending");
    assert!(data["audited_effective_items"].is_null());
    let promotion = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-04",
        "--tape-dir",
        &tape_dir,
        "--witness-config",
        &trust_path,
        "--require-promoted",
        "--json",
    ]);
    assert_eq!(promotion.exit.as_u8(), 4, "{promotion:?}");
    assert_eq!(promotion.refusal.as_ref().unwrap().code, "FQUARRY-REF-223");
}
