//! Integration tests for all six BD-020 `fquarry forecast` routes (`register`, `due`,
//! `show`, `score`, `resolve`, `audit`) and all four §11.6 refusal -> remedy chains
//! (221 -> show, 222 -> audit --show-vintages, 223 -> lanes --show-power, 308 -> due).

use std::fs;
use std::path::Path;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_ledger::forecast_registry::{
    ByteManifestDigest, COMMITMENT_SIGNING_PURPOSE, ExternalAvailabilityBound,
    FORECAST_COMMITMENT_SCHEMA, FORECAST_ROSTER_SCHEMA, ForecastCommitment, FrozenScoringBaseline,
    IntakeWitnessRecord, LeadClass, MirrorSnapshotOutcome, OpportunityRoster, OpportunityRow,
    StreamRole, TimeProofSource, WITNESS_KEY_PREFIX_ED25519, WITNESS_SIGNATURE_ALGORITHM_ED25519,
    WitnessSignature, WitnessTrustConfig,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::envelope::Envelope;
use fquarry_wire::exact::PosixNanos;
use serde_json::Value;
use tempfile::tempdir;

fn invoke(args: &[&str]) -> Envelope<Value> {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    fquarry_cli::run(&owned)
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

fn write_fixture_tape(dir: &Path) -> (String, String) {
    let sk = SigningKey::from_bytes(&[9u8; 32]);
    let vk = sk.verifying_key();
    let trust = WitnessTrustConfig {
        trust_root_id: "trust.cli.test.v1".into(),
        witness_principal: "cli-witness".into(),
        verification_endpoint_or_key: format!(
            "{WITNESS_KEY_PREFIX_ED25519}{}",
            hex_encode(vk.as_bytes())
        ),
        synthetic_fixture_only: false,
    };
    let row = OpportunityRow {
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
        intake_deadline_ns: PosixNanos(200),
        earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
        resolver: "resolver.bls.v1".into(),
        due: true,
    };
    let roster = OpportunityRoster {
        schema: FORECAST_ROSTER_SCHEMA.into(),
        roster_id: "roster.cli.v1".into(),
        roster_principal: "cli-roster-fixer".into(),
        lanes_file_digest: digest_of(b"lanes"),
        synthetic: false,
        rows: vec![row],
    };
    let (roster_bytes, roster_digest) = roster.canonical_bytes_and_digest().unwrap();
    let dist_bytes = b"{\"median_scaled\":\"31250\"}".to_vec();
    let base_bytes = b"{\"median_scaled\":\"31000\"}".to_vec();
    let input_bytes = b"{\"as_of\":\"2026-11-30\"}".to_vec();

    let commitment = ForecastCommitment {
        schema: FORECAST_COMMITMENT_SCHEMA.into(),
        roster_digest,
        opportunity: "opp.bls.cli.1".into(),
        author: "cli-author".into(),
        lane: "RL-AGG-03".into(),
        segment: "seg.cli.1".into(),
        lead_class: LeadClass::RegisteredNowcast,
        unit: "index_points".into(),
        target_vintage: "preliminary_first_print".into(),
        model: digest_of(b"model-cli"),
        distribution_manifest: ByteManifestDigest::from_bytes(StreamRole::Distribution, &dist_bytes),
        baseline: "seasonal_persistence_v1".into(),
        baseline_manifest: ByteManifestDigest::from_bytes(StreamRole::Baseline, &base_bytes),
        input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &input_bytes),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        known_at: ExternalAvailabilityBound {
            lower_bound_ns: Some(PosixNanos(50)),
            upper_bound_ns: Some(PosixNanos(90)),
        },
        resolver: "resolver.bls.v1".into(),
    };
    let (commitment_bytes, commitment_digest) = commitment.canonical_bytes_and_digest().unwrap();
    let mut witness = IntakeWitnessRecord {
        witness_id: "wit.cli.1".into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        commitment_digest: commitment_digest.clone(),
        purpose: COMMITMENT_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(PosixNanos(100)),
        proof_digest: digest_of(b"proof"),
        signature: None,
    };
    let sig = sk.sign(&witness.signing_preimage().unwrap());
    witness.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&sig.to_bytes()),
    });
    let witness_bytes =
        to_jcs_bytes(&witness, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();

    let entry_dir = dir.join("entries/opp_1");
    fs::create_dir_all(&entry_dir).unwrap();
    fs::write(dir.join("roster.json"), roster_bytes).unwrap();
    fs::write(
        dir.join("trust_root.json"),
        to_jcs_bytes(&trust, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap(),
    )
    .unwrap();
    fs::write(entry_dir.join("commitment.json"), commitment_bytes).unwrap();
    fs::write(entry_dir.join("distribution.bin"), dist_bytes).unwrap();
    fs::write(entry_dir.join("baseline.bin"), base_bytes).unwrap();
    fs::write(entry_dir.join("inputs.bin"), input_bytes).unwrap();
    fs::write(entry_dir.join("witness.json"), witness_bytes).unwrap();

    let snap = MirrorSnapshotOutcome {
        opportunity: "opp.bls.cli.1".into(),
        lane: "RL-AGG-03".into(),
        edition: "preliminary_first_print".into(),
        artifact_digest: digest_of(b"snap-first-print"),
        cell: "WPU1321:2026-12".into(),
        publication_witness_id: "pub.cli.1".into(),
        earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
        first_print_available: true,
        actual_value_scaled: Some(31_200),
        forecast_value_scaled: Some(31_250),
        baseline_value_scaled: Some(31_000),
        input_ancestor_upper_bound_ns: Some(PosixNanos(90)),
    };
    let snap_path = dir.join("snap_p1.json");
    fs::write(
        &snap_path,
        to_jcs_bytes(&snap, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap(),
    )
    .unwrap();
    let mut bad_rev = snap;
    bad_rev.edition = "revised_4m".into();
    let bad_rev_path = dir.join("snap_n6.json");
    fs::write(
        &bad_rev_path,
        to_jcs_bytes(&bad_rev, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap(),
    )
    .unwrap();
    (
        commitment_digest.as_str().to_owned(),
        snap_path.to_string_lossy().into_owned(),
    )
}

#[test]
fn all_six_forecast_routes_and_all_four_refusal_remedy_chains() {
    let tmp = tempdir().unwrap();
    let (commit_hex, snap_p1) = write_fixture_tape(tmp.path());
    let tape = tmp.path().to_string_lossy().into_owned();
    let dist = tmp.path().join("entries/opp_1/distribution.bin");
    let dist_s = dist.to_string_lossy().into_owned();
    let snap_n6 = tmp.path().join("snap_n6.json").to_string_lossy().into_owned();

    // 1. forecast due -> exit 0
    let due = invoke(&["forecast", "due", "--lane", "RL-AGG-03", "--tape-dir", &tape, "--json"]);
    assert_eq!(due.exit.as_u8(), 0, "{due:?}");
    assert_eq!(due.data.as_ref().unwrap()["due_count"], 1);

    // 2. forecast show -> exit 0
    let show = invoke(&[
        "forecast",
        "show",
        "--opportunity",
        "opp.bls.cli.1",
        "--tape-dir",
        &tape,
        "--json",
    ]);
    assert_eq!(show.exit.as_u8(), 0, "{show:?}");
    assert_eq!(show.data.as_ref().unwrap()["witness_editable_by_agent"], false);

    // 3. forecast register (positive) -> exit 0, frozen commitment digest matches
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
        "--json",
    ]);
    assert_eq!(reg.exit.as_u8(), 0, "{reg:?}");
    assert_eq!(reg.data.as_ref().unwrap()["frozen_commitment_digest"], commit_hex);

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
        "--json",
    ]);
    assert_eq!(ref221.exit.as_u8(), 6);
    assert_eq!(ref221.refusal.as_ref().unwrap().code, "FQUARRY-REF-221");
    assert_eq!(ref221.next_actions[0].argv[1..3], ["forecast", "show"]);

    // 5. forecast resolve (P1) -> exit 0, scored=true
    let res = invoke(&[
        "forecast",
        "resolve",
        "--lane",
        "RL-AGG-03",
        "--tape-dir",
        &tape,
        "--snapshot-file",
        &snap_p1,
        "--json",
    ]);
    assert_eq!(res.exit.as_u8(), 0, "{res:?}");
    assert_eq!(res.data.as_ref().unwrap()["receipt"]["scored"], true);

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
        "--json",
    ]);
    assert_eq!(ref222.exit.as_u8(), 8);
    assert_eq!(ref222.refusal.as_ref().unwrap().code, "FQUARRY-REF-222");
    assert_eq!(ref222.next_actions[0].argv[1..3], ["forecast", "audit"]);
    let audit = invoke(&[
        "forecast",
        "audit",
        "--lane",
        "RL-AGG-03",
        "--show-vintages",
        "--tape-dir",
        &tape,
        "--json",
    ]);
    assert_eq!(audit.exit.as_u8(), 0, "{audit:?}");
    assert_eq!(audit.data.as_ref().unwrap()["show_vintages"], true);

    // 7. forecast score (monitor) -> exit 0; with --require-promoted -> REF-223 (exit 4) -> remedy `forecast lanes --show-power`
    let score = invoke(&["forecast", "score", "--lane", "RL-AGG-04", "--author", "cli-author", "--json"]);
    assert_eq!(score.exit.as_u8(), 0, "{score:?}");
    let ref223 = invoke(&[
        "forecast",
        "score",
        "--lane",
        "RL-AGG-04",
        "--require-promoted",
        "--json",
    ]);
    assert_eq!(ref223.exit.as_u8(), 4);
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
}
