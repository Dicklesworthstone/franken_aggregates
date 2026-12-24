#![forbid(unsafe_code)]
//! Unit tests, GATE-FCST-01 controls (P1 + N1–N8), GATE-FCST-03 DOT monitor,
//! shared inferential/alarm type tests, exact-binomial cutoff tests, property tests,
//! and planted negatives for all 9 BD-020 review defects (`fq-fys`, `#43313`).

#[path = "../../xtask/tests/mined_chain/mod.rs"]
mod mined_chain;
#[path = "../../xtask/tests/mined_evidence/mod.rs"]
mod mined_evidence;

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::Barrier;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::cas::{CasStore, ExchangeExpectation, StoreLimits};
use fquarry_ledger::forecast_registry::{
    AlarmEventSpec, BRIER_EXACT_RATIO_RULE, ByteManifestDigest, CODEC_VERSION,
    COMMITMENT_SIGNING_PURPOSE, CRPS_DISCRETE_EXACT_RULE, CalibrationEligibility,
    CalibrationRecord, CalibrationRegistry, ClaimFamilyId, ClaimFamilyRegistry, ClaimFamilySpec,
    DIGEST_ALGORITHM, Day1TapeHeader, DiscreteForecast, DiscreteForecastAtom, EProcessSpec,
    ExternalAvailabilityBound, FORECAST_BUDGET, FORECAST_COMMITMENT_SCHEMA, FORECAST_ROSTER_SCHEMA,
    FORECAST_TAPE_HEADER_SCHEMA, ForecastCommitment, ForecastInvestigation, ForecastRegistryError,
    ForecastTapeStore, FrozenScoringBaseline, InferentialDisposition, IntakeWitnessRecord,
    LeadClass, MAX_CRPS_ATOMS, MirrorSnapshotOutcome, NullFamilySpec, NullScope,
    OpportunityDisposition, OpportunityRoster, OpportunityRow, PUBLICATION_SIGNING_PURPOSE,
    PublicationWitnessRecord, RawDay1Tape, RawTapeEntry, RowDispositionRecord,
    SelectionCalibrationSupport, SpendEntry, StreamRole, TapeEntryIndex, TapeTrustStatus,
    TimeProofSource, WITNESS_KEY_PREFIX_ED25519, WITNESS_SIGNATURE_ALGORITHM_ED25519,
    WitnessSignature, WitnessTrustConfig, alpha_for_index, audit_roster_coverage, binomial_cdf,
    canonical_forecast_lanes_digest, decode_archived_outcome, decode_commitment_strict,
    decode_committed_discrete_distribution, decode_committed_probability,
    diagnose_discrete_forecast, dot_effective_observations, dot_min_monthly_items,
    exact_binomial_cutoff, forecast_tape_genesis_prev, import_day1_tape_into_cas,
    load_external_witness_trust_config, outcome_request, read_bd048_tape_dir,
    register_gate_fcst_03_dot_monitor, resolve_against_snapshot, score_brier_exact,
    score_crps_exact, summarize_discrete_forecast,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::commitment_log::TimeEvidence;
use fquarry_wire::exact::{ExactI128, ExactRatio, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::ANCHOR_POLICY;
use mined_chain::TEST_ANCHOR_POLICY;
use mined_evidence::mined_time_evidence;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::tempdir;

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

/// Fixture times are small whole seconds: a time proof is no finer than the second of a block.
fn at(seconds: i128) -> PosixNanos {
    PosixNanos(seconds * 1_000_000_000)
}

/// Prove and sign the bound that `witness` states for its commitment. Returns the bytes of the
/// record and of its time evidence.
fn attest(sk: &SigningKey, witness: &mut IntakeWitnessRecord) -> (Vec<u8>, Option<Vec<u8>>) {
    let evidence = mined_time_evidence(
        sk,
        HexBytes::parse(witness.commitment_digest.as_str()).unwrap(),
        witness.upper_time_bound_ns.unwrap().as_nanos(),
    );
    witness.proof_digest =
        WireDigest::parse_hex(&evidence.proof.digest().unwrap().to_string()).unwrap();
    (
        sign_witness(sk, witness),
        Some(evidence.to_bytes().unwrap()),
    )
}

fn sign_witness(sk: &SigningKey, witness: &mut IntakeWitnessRecord) -> Vec<u8> {
    witness.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&sk.sign(&witness.signing_preimage().unwrap()).to_bytes()),
    });
    to_jcs_bytes(witness, FORECAST_BUDGET).unwrap()
}

fn fixture_keypair() -> (SigningKey, WitnessTrustConfig) {
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let vk = sk.verifying_key();
    let trust = WitnessTrustConfig {
        trust_root_id: "trust.independent.day1.v1".into(),
        witness_principal: "independent-witness-principal".into(),
        verification_endpoint_or_key: format!(
            "{WITNESS_KEY_PREFIX_ED25519}{}",
            hex_encode(vk.as_bytes())
        ),
        synthetic_fixture_only: false,
        anchor_policy: TEST_ANCHOR_POLICY,
    };
    (sk, trust)
}

fn make_signed_pub_witness(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    witness_id: &str,
    artifact_digest: &WireDigest,
    spec: &SnapshotSpec<'_>,
) -> PublicationWitnessRecord {
    let mut pw = PublicationWitnessRecord {
        witness_id: witness_id.into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        opportunity: spec.opp.into(),
        cell: spec.cell.into(),
        artifact_digest: artifact_digest.clone(),
        edition: spec.edition.into(),
        first_print_available: spec.first_print_available,
        purpose: PUBLICATION_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        earliest_disclosure_lower_bound_ns: spec.disclosure_lo.map(at),
        proof_digest: digest_of(b"pub-witness-proof"),
        signature: None,
    };
    let sig = sk.sign(&pw.signing_preimage().unwrap());
    pw.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&sig.to_bytes()),
    });
    pw
}

struct SnapshotSpec<'a> {
    opp: &'a str,
    cell: &'a str,
    lane: &'a str,
    edition: &'a str,
    disclosure_lo: Option<i128>,
    first_print_available: bool,
    actual_scaled: i128,
    ancestor_upper: Option<i128>,
}

impl SnapshotSpec<'static> {
    fn bls_first_print() -> Self {
        Self {
            opp: "opp.bls.wpu1321.2026-12",
            cell: "WPU1321:2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(300),
            first_print_available: true,
            actual_scaled: 31_200,
            ancestor_upper: Some(90),
        }
    }
}

fn make_snapshot_and_artifact(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    spec: SnapshotSpec<'_>,
) -> (MirrorSnapshotOutcome, Vec<u8>) {
    let artifact = format!("{{\"actual_value_scaled\":\"{}\"}}", spec.actual_scaled);
    make_snapshot_of(sk, trust, spec, artifact.into_bytes())
}

fn make_snapshot_of(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    spec: SnapshotSpec<'_>,
    artifact_bytes: Vec<u8>,
) -> (MirrorSnapshotOutcome, Vec<u8>) {
    let artifact_digest = digest_of(&artifact_bytes);
    let pub_wit =
        make_signed_pub_witness(sk, trust, "pub.bls.2026-12.first", &artifact_digest, &spec);
    let snap = MirrorSnapshotOutcome {
        opportunity: spec.opp.into(),
        lane: spec.lane.into(),
        edition: spec.edition.into(),
        artifact_digest,
        cell: spec.cell.into(),
        publication_witness_id: "pub.bls.2026-12.first".into(),
        publication_witness: Some(pub_wit),
        earliest_disclosure_lower_bound_ns: spec.disclosure_lo.map(at),
        first_print_available: spec.first_print_available,
        actual_value_scaled: Some(spec.actual_scaled),
        input_ancestor_upper_bound_ns: spec.ancestor_upper.map(at),
    };
    (snap, artifact_bytes)
}

fn build_signed_tape(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    witness_upper: i128,
    deadline: i128,
    disclosure_lo: Option<i128>,
    known_at_upper: Option<i128>,
) -> (RawDay1Tape, WireDigest, WireDigest) {
    let row = OpportunityRow {
        opportunity: "opp.bls.wpu1321.2026-12".into(),
        lane: "RL-AGG-03".into(),
        publisher: "BLS".into(),
        series: "WPU1321".into(),
        period: "2026-12".into(),
        support: "US".into(),
        publisher_unit: "index_points".into(),
        outcome_vintage: "preliminary_first_print".into(),
        coverage: "full".into(),
        missingness_policy: "withheld_never_imputed".into(),
        scoring_baseline: FrozenScoringBaseline {
            baseline_id: "seasonal_persistence_v1".into(),
            scoring_rule: "mae_exact_scaled".into(),
            description: "12-month seasonal persistence".into(),
        },
        lead_class: LeadClass::RegisteredNowcast,
        intake_deadline_ns: at(deadline),
        earliest_disclosure_lower_bound_ns: disclosure_lo.map(at),
        resolver: "resolver.bls.wpu1321.v1".into(),
        due: true,
    };
    let lanes_digest = canonical_forecast_lanes_digest();
    let roster = OpportunityRoster {
        schema: FORECAST_ROSTER_SCHEMA.into(),
        roster_id: "roster.day1.fixture.v1".into(),
        roster_principal: "independent-roster-fixer".into(),
        lanes_file_digest: lanes_digest.clone(),
        synthetic: false,
        rows: vec![row],
    };
    let (roster_raw_bytes, roster_digest) = roster
        .canonical_bytes_and_digest(Some(&lanes_digest))
        .unwrap();

    let dist_bytes = b"{\"median_scaled\":\"31250\"}".to_vec();
    let base_bytes = b"{\"median_scaled\":\"31000\"}".to_vec();
    let input_bytes = b"{\"as_of\":\"2026-11-30\"}".to_vec();

    let commitment = ForecastCommitment {
        schema: FORECAST_COMMITMENT_SCHEMA.into(),
        roster_digest: roster_digest.clone(),
        opportunity: "opp.bls.wpu1321.2026-12".into(),
        author: "forecaster-alpha".into(),
        lane: "RL-AGG-03".into(),
        segment: "seg.2026.q4".into(),
        lead_class: LeadClass::RegisteredNowcast,
        unit: "index_points".into(),
        target_vintage: "preliminary_first_print".into(),
        model: digest_of(b"model-v1"),
        distribution_manifest: ByteManifestDigest::from_bytes(
            StreamRole::Distribution,
            &dist_bytes,
        ),
        baseline: "seasonal_persistence_v1".into(),
        baseline_manifest: ByteManifestDigest::from_bytes(StreamRole::Baseline, &base_bytes),
        input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &input_bytes),
        valid_at: PosixNanos(1_796_000_000_000_000_000),
        known_at: ExternalAvailabilityBound {
            lower_bound_ns: Some(at(50)),
            upper_bound_ns: known_at_upper.map(at),
        },
        resolver: "resolver.bls.wpu1321.v1".into(),
    };
    let (commitment_raw_bytes, commitment_digest) =
        commitment.canonical_bytes_and_digest().unwrap();

    let mut witness = IntakeWitnessRecord {
        witness_id: "wit.day1.001".into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        commitment_digest: commitment_digest.clone(),
        purpose: COMMITMENT_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(at(witness_upper)),
        proof_digest: digest_of(b"set by attest"),
        signature: None,
    };
    let (witness_raw_bytes, time_evidence) = attest(sk, &mut witness);

    let tape = RawDay1Tape {
        roster_raw_bytes,
        entries: vec![RawTapeEntry {
            commitment_raw_bytes,
            distribution_bytes: dist_bytes,
            baseline_bytes: base_bytes,
            input_bytes,
            witness_raw_bytes,
            time_evidence,
        }],
        explicit_dispositions: BTreeMap::new(),
        is_original_capture: true,
    };
    (tape, roster_digest, commitment_digest)
}

fn build_signed_two_opportunity_tape(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    second_vintage: &str,
) -> RawDay1Tape {
    let (mut tape, _, _) = build_signed_tape(sk, trust, 100, 200, Some(300), Some(90));
    let mut roster: OpportunityRoster = serde_json::from_slice(&tape.roster_raw_bytes).unwrap();
    let mut second = roster.rows[0].clone();
    second.opportunity = "opp.bls.wpu1321.2027-01".into();
    second.period = "2027-01".into();
    second.outcome_vintage = second_vintage.into();
    roster.rows.push(second);
    let (roster_bytes, roster_digest) = roster.canonical_bytes_and_digest(None).unwrap();
    tape.roster_raw_bytes = roster_bytes;
    tape.entries.push(tape.entries[0].clone());
    for (index, (entry, row)) in tape.entries.iter_mut().zip(&roster.rows).enumerate() {
        let (mut commitment, _, _) = decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
        commitment.roster_digest = roster_digest.clone();
        commitment.opportunity = row.opportunity.clone();
        commitment.target_vintage = row.outcome_vintage.clone();
        let (bytes, digest) = commitment.canonical_bytes_and_digest().unwrap();
        entry.commitment_raw_bytes = bytes;
        let mut witness: IntakeWitnessRecord =
            serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
        witness.witness_id = format!("wit.day1.{index}");
        witness.commitment_digest = digest;
        (entry.witness_raw_bytes, entry.time_evidence) = attest(sk, &mut witness);
    }
    tape
}

#[test]
fn witnessed_registration_appends_replays_scores_and_preserves_day1_genesis() {
    let (sk, trust) = fixture_keypair();
    let complete = build_signed_two_opportunity_tape(&sk, &trust, "preliminary_first_print");
    let mut day1 = complete.clone();
    let pending = day1.entries.pop().unwrap();
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let cut = EvidenceCutId::new("cut.registration.day1").unwrap();
    let mut store =
        ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    let original_head = store.head().head_digest.clone();
    let (registration, was_new) = store
        .register_witnessed_entry(&pending, &trust, false)
        .unwrap();
    assert!(was_new);
    assert_eq!(store.head().seq, 1);
    assert_eq!(store.state().registrations.len(), 2);
    assert_eq!(
        registration.inputs.as_str(),
        format!("cut.bd020.registration.{original_head}")
    );
    assert_eq!(store.state().evidence_cut, cut);
    let admitted_head = store.head().clone();

    let (retry, was_new) = store
        .register_witnessed_entry(&pending, &trust, false)
        .unwrap();
    assert!(!was_new);
    assert_eq!(retry, registration);
    assert_eq!(store.head(), &admitted_head);
    let reopened = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!(
        reopened.state().registrations[&registration.opportunity],
        registration
    );

    // The immutable source tape still reimports after registrations have grown; moving the new
    // registration into genesis would rewrite the original Day-1 history and must refuse.
    let reimported =
        ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    assert_eq!(reimported.head(), &admitted_head);
    let error = ForecastTapeStore::import_or_verify(&root, &complete, &trust, &cut, false, None)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));

    let (snapshot, artifact) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.wpu1321.2027-01",
            ..SnapshotSpec::bls_first_print()
        },
    );
    let receipt = store
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap();
    // Independent known answer: |31,250 - 31,200| = 50; |31,000 - 31,200| = 200.
    assert_eq!(receipt.abs_error_forecast_scaled, Some(50));
    assert_eq!(receipt.abs_error_baseline_scaled, Some(200));
    let resolved_head = store.head().clone();
    assert_eq!(
        ForecastTapeStore::open_existing(&root)
            .unwrap()
            .state()
            .receipts[&registration.opportunity],
        receipt
    );
    let (retry, was_new) = store
        .register_witnessed_entry(&pending, &trust, false)
        .unwrap();
    assert!(!was_new);
    assert_eq!(retry, registration);
    assert_eq!(store.head(), &resolved_head);
}

#[test]
fn witnessed_registration_rejects_late_unwitnessed_and_substituted_bytes_without_writes() {
    let (sk, trust) = fixture_keypair();
    let (complete, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut day1 = complete.clone();
    day1.entries.clear();
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let cut = EvidenceCutId::new("cut.registration.negatives").unwrap();
    let mut store =
        ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    let before_head = fs::read(root.join("head.json")).unwrap();
    let before_journal = fs::read(root.join("journal.jsonl")).unwrap();
    let before_objects = fs::read_dir(root.join("cas/objects")).unwrap().count();
    for case in 0..4 {
        let mut entry = complete.entries[0].clone();
        if case == 0 {
            entry.distribution_bytes.push(b' ');
        } else if case == 1 {
            let mut witness: IntakeWitnessRecord =
                serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
            witness.signature = None;
            entry.witness_raw_bytes = to_jcs_bytes(&witness, FORECAST_BUDGET).unwrap();
        } else if case == 2 {
            let (late, _, _) = build_signed_tape(&sk, &trust, 200, 200, Some(300), Some(90));
            entry = late.entries[0].clone();
        } else {
            let (mut commitment, _, _) =
                decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
            commitment.opportunity = "opp.not.in.frozen.roster".into();
            let (raw, digest) = commitment.canonical_bytes_and_digest().unwrap();
            entry.commitment_raw_bytes = raw;
            let mut witness: IntakeWitnessRecord =
                serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
            witness.commitment_digest = digest;
            (entry.witness_raw_bytes, entry.time_evidence) = attest(&sk, &mut witness);
        }
        let error = store
            .register_witnessed_entry(&entry, &trust, false)
            .unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            (
                if case == 3 {
                    "FQUARRY-REF-222"
                } else {
                    "FQUARRY-REF-308"
                },
                8
            )
        );
        assert_eq!(fs::read(root.join("head.json")).unwrap(), before_head);
        assert_eq!(
            fs::read(root.join("journal.jsonl")).unwrap(),
            before_journal
        );
        assert_eq!(
            fs::read_dir(root.join("cas/objects")).unwrap().count(),
            before_objects
        );
        assert!(store.state().registrations.is_empty());
    }
    assert!(
        store
            .register_witnessed_entry(&complete.entries[0], &trust, false)
            .unwrap()
            .1
    );
}

/// The import and the later registration both recompute the upper time bound from the proof bytes,
/// offline, before anything is written (BD-020). The signed record alone proves no time.
#[test]
fn the_time_bound_is_recomputed_from_the_proof_before_anything_is_written() {
    let (sk, trust) = fixture_keypair();
    let live_trust = WitnessTrustConfig {
        anchor_policy: ANCHOR_POLICY,
        ..trust.clone()
    };
    let (honest, _, commitment_digest) =
        build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let honest_witness: IntakeWitnessRecord =
        serde_json::from_slice(&honest.entries[0].witness_raw_bytes).unwrap();
    let honest_bytes = honest.entries[0].time_evidence.clone().unwrap();
    let honest_evidence = TimeEvidence::decode(&honest_bytes).unwrap();
    let commitment = HexBytes::parse(commitment_digest.as_str()).unwrap();
    let other_day = mined_time_evidence(
        &sk,
        HexBytes(*blake3::hash(b"another day").as_bytes()),
        100_000_000_000,
    );

    // A witness that signs exactly the proof it is given, so that only the named fault remains.
    let entry_with = |evidence: &TimeEvidence, stated: PosixNanos| {
        let mut witness = honest_witness.clone();
        witness.upper_time_bound_ns = Some(stated);
        witness.proof_digest =
            WireDigest::parse_hex(&evidence.proof.digest().unwrap().to_string()).unwrap();
        RawTapeEntry {
            witness_raw_bytes: sign_witness(&sk, &mut witness),
            time_evidence: Some(evidence.to_bytes().unwrap()),
            ..honest.entries[0].clone()
        }
    };
    let without_evidence = RawTapeEntry {
        time_evidence: None,
        ..honest.entries[0].clone()
    };
    let mut other_proof = honest_evidence.clone();
    other_proof.proof = other_day.proof.clone();
    let stranger = mined_time_evidence(
        &SigningKey::from_bytes(&[8u8; 32]),
        commitment,
        100_000_000_000,
    );
    let unsigned_proof = RawTapeEntry {
        time_evidence: Some(
            mined_time_evidence(&sk, commitment, 99_000_000_000)
                .to_bytes()
                .unwrap(),
        ),
        ..honest.entries[0].clone()
    };

    let refusals = [
        (without_evidence, &trust, "absent"),
        (
            entry_with(&other_day, at(100)),
            &trust,
            "does not hold this commitment",
        ),
        (
            entry_with(&other_proof, at(100)),
            &trust,
            "the time proof is not for manifest 1",
        ),
        (
            entry_with(&honest_evidence, at(99)),
            &trust,
            "the stated upper bound differs from the recomputed 100000000000",
        ),
        (
            entry_with(&honest_evidence, PosixNanos(100_000_000_001)),
            &trust,
            "the stated upper bound differs from the recomputed 100000000000",
        ),
        (
            unsigned_proof,
            &trust,
            "another proof than the one the witness signed",
        ),
        (entry_with(&stranger, at(100)), &trust, "manifest signature"),
        (
            honest.entries[0].clone(),
            &live_trust,
            "easier than the policy",
        ),
    ];

    let dir = tempdir().unwrap();
    let cut = EvidenceCutId::new("cut.time-evidence").unwrap();
    let cas_dir = dir.path().join("cas");
    let cas = CasStore::open(&cas_dir, StoreLimits::default()).unwrap();
    let mut day1 = honest.clone();
    day1.entries.clear();
    let root = dir.path().join("store");
    let mut store =
        ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    let journal = fs::read(root.join("journal.jsonl")).unwrap();
    let count = |path: &str| fs::read_dir(dir.path().join(path)).unwrap().count();
    let stored = count("store/cas/objects");

    for (entry, root_of_trust, reason) in refusals {
        let mut tape = honest.clone();
        tape.entries = vec![entry.clone()];
        let imported =
            import_day1_tape_into_cas(&cas, &tape, root_of_trust, &cut, None, false, None)
                .map(drop);
        let registered = store
            .register_witnessed_entry(&entry, root_of_trust, false)
            .map(drop);
        for error in [imported.unwrap_err(), registered.unwrap_err()] {
            assert_eq!(
                (error.code(), error.exit_code()),
                ("FQUARRY-REF-308", 8),
                "{reason}"
            );
            assert!(
                error.message().contains(reason),
                "{reason}: {}",
                error.message()
            );
        }
        assert_eq!(
            (count("cas/objects"), count("cas/exchanges")),
            (0, 0),
            "{reason}"
        );
        assert_eq!(count("store/cas/objects"), stored, "{reason}");
        assert_eq!(
            fs::read(root.join("journal.jsonl")).unwrap(),
            journal,
            "{reason}"
        );
    }

    // The unaltered entry passes both ways in, and its proof bytes are stored as they came.
    import_day1_tape_into_cas(&cas, &honest, &trust, &cut, None, false, None).unwrap();
    let (registration, appended) = store
        .register_witnessed_entry(&honest.entries[0], &trust, false)
        .unwrap();
    assert!(appended);
    assert_eq!(registration.witness_upper_bound_ns, at(100));
    let body = digest_of(&honest_bytes);
    let stored =
        |path: &str, digest: &WireDigest| fs::read(root.join(path).join(digest.as_str())).unwrap();
    assert_eq!(stored("cas/objects", &body), honest_bytes);
    let exchange = stored(
        "cas/exchanges",
        &registration.cas_time_evidence_ref.unwrap(),
    );
    assert!(String::from_utf8(exchange).unwrap().contains(body.as_str()));

    // Each later import proves the recorded bound again from the stored bytes.
    ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    let error = ForecastTapeStore::import_or_verify(&root, &day1, &live_trust, &cut, false, None)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-308", 8));
    assert!(
        error.message().contains("easier than the policy"),
        "{}",
        error.message()
    );
}

#[test]
fn witnessed_registration_cannot_rewrite_a_closed_disposition_or_committed_witness() {
    let (sk, trust) = fixture_keypair();
    let (complete, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let dir = tempdir().unwrap();
    let cut = EvidenceCutId::new("cut.registration.closed").unwrap();
    let mut closed = complete.clone();
    closed.entries.clear();
    let opportunity = "opp.bls.wpu1321.2026-12";
    closed.explicit_dispositions.insert(
        opportunity.into(),
        RowDispositionRecord {
            opportunity: opportunity.into(),
            kind: OpportunityDisposition::Declined,
            evidence_summary: "Synthetic test: author declined before capture".into(),
            evidence_digest: Some(digest_of(b"synthetic-decline-evidence")),
            refusal_code: None,
        },
    );
    let mut store = ForecastTapeStore::import_or_verify(
        dir.path().join("closed"),
        &closed,
        &trust,
        &cut,
        false,
        None,
    )
    .unwrap();
    let error = store
        .register_witnessed_entry(&complete.entries[0], &trust, false)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-221", 6));
    assert_eq!(store.head().seq, 0);

    let mut store = ForecastTapeStore::import_or_verify(
        dir.path().join("committed"),
        &complete,
        &trust,
        &cut,
        false,
        None,
    )
    .unwrap();
    assert!(
        !store
            .register_witnessed_entry(&complete.entries[0], &trust, false)
            .unwrap()
            .1
    );
    let (different_witness, _, _) = build_signed_tape(&sk, &trust, 101, 200, Some(300), Some(90));
    let error = store
        .register_witnessed_entry(&different_witness.entries[0], &trust, false)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-221", 6));
    assert_eq!(store.head().seq, 0);
}

#[test]
fn concurrent_witnessed_registrations_preserve_both_admissions() {
    let (sk, trust) = fixture_keypair();
    let complete = build_signed_two_opportunity_tape(&sk, &trust, "preliminary_first_print");
    let mut day1 = complete.clone();
    day1.entries.clear();
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let cut = EvidenceCutId::new("cut.registration.concurrent").unwrap();
    ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    let mut first = ForecastTapeStore::open_existing(&root).unwrap();
    let mut second = ForecastTapeStore::open_existing(&root).unwrap();
    let barrier = Barrier::new(2);
    std::thread::scope(|scope| {
        let a = scope.spawn(|| {
            barrier.wait();
            first
                .register_witnessed_entry(&complete.entries[0], &trust, false)
                .unwrap()
        });
        let b = scope.spawn(|| {
            barrier.wait();
            second
                .register_witnessed_entry(&complete.entries[1], &trust, false)
                .unwrap()
        });
        assert!(a.join().unwrap().1);
        assert!(b.join().unwrap().1);
    });
    let store = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!(store.head().seq, 2);
    assert_eq!(store.state().registrations.len(), 2);
    assert_ne!(
        store.state().registrations.values().next().unwrap().inputs,
        store
            .state()
            .registrations
            .values()
            .next_back()
            .unwrap()
            .inputs
    );
    assert_eq!(
        ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None)
            .unwrap()
            .head(),
        store.head()
    );
}

#[test]
fn appended_registration_replay_refuses_rehashed_input_cut_and_metadata_changes() {
    let (sk, trust) = fixture_keypair();
    let (complete, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut day1 = complete.clone();
    day1.entries.clear();
    let cut = EvidenceCutId::new("cut.registration.rehash").unwrap();
    for field in ["author", "inputs", "witness", "unit"] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
        store
            .register_witnessed_entry(&complete.entries[0], &trust, false)
            .unwrap();
        rewrite_forecast_journal(&root, |frames| {
            frames[1]["event"]["registration"][field] = json!("forged-field");
        });
        let error = ForecastTapeStore::open_existing(&root).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{field}"
        );
    }
}

#[test]
fn live_reimport_reverifies_witnesses_of_later_registrations() {
    let (sk, trust) = fixture_keypair();
    let (complete, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut day1 = complete.clone();
    day1.entries.clear();
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let cut = EvidenceCutId::new("cut.registration.trust").unwrap();
    let mut store =
        ForecastTapeStore::import_or_verify(&root, &day1, &trust, &cut, false, None).unwrap();
    store
        .register_witnessed_entry(&complete.entries[0], &trust, false)
        .unwrap();
    let mut wrong_trust = trust.clone();
    wrong_trust.verification_endpoint_or_key = format!(
        "{WITNESS_KEY_PREFIX_ED25519}{}",
        hex_encode(SigningKey::from_bytes(&[8; 32]).verifying_key().as_bytes())
    );
    let error = ForecastTapeStore::import_or_verify(&root, &day1, &wrong_trust, &cut, false, None)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-308", 8));
}

/// Committed stream bytes as a submitter could send them. Our canonical encoder refuses floats,
/// so malformed fixtures fall back to plain JSON: the reader must refuse them, not the fixture.
fn submitted_bytes(value: &Value) -> Vec<u8> {
    to_jcs_bytes(value, FORECAST_BUDGET).unwrap_or_else(|_| serde_json::to_vec(value).unwrap())
}

fn build_signed_brier_tape(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    forecast_probability: Value,
    baseline_probability: Value,
    edition: &str,
) -> RawDay1Tape {
    let (mut tape, _, _) = build_signed_tape(sk, trust, 100, 200, Some(300), Some(90));
    let mut roster: OpportunityRoster = serde_json::from_slice(&tape.roster_raw_bytes).unwrap();
    let row = &mut roster.rows[0];
    row.scoring_baseline.scoring_rule = BRIER_EXACT_RATIO_RULE.into();
    row.scoring_baseline.description = "Probability that the registered print exceeds 100".into();
    row.series = "WPU1321_above_100".into();
    row.publisher_unit = "binary_event".into();
    row.outcome_vintage = edition.into();
    row.resolver = "resolver.bls.wpu1321.binary.v1".into();
    let (roster_bytes, roster_digest) = roster.canonical_bytes_and_digest(None).unwrap();
    tape.roster_raw_bytes = roster_bytes;

    let entry = &mut tape.entries[0];
    entry.distribution_bytes = submitted_bytes(&json!({"probability": forecast_probability}));
    entry.baseline_bytes = submitted_bytes(&json!({"probability": baseline_probability}));
    let (mut commitment, _, _) = decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
    commitment.roster_digest = roster_digest;
    commitment.unit = "binary_event".into();
    commitment.target_vintage = edition.into();
    commitment.resolver = "resolver.bls.wpu1321.binary.v1".into();
    commitment.distribution_manifest =
        ByteManifestDigest::from_bytes(StreamRole::Distribution, &entry.distribution_bytes);
    commitment.baseline_manifest =
        ByteManifestDigest::from_bytes(StreamRole::Baseline, &entry.baseline_bytes);
    let (commitment_bytes, commitment_digest) = commitment.canonical_bytes_and_digest().unwrap();
    entry.commitment_raw_bytes = commitment_bytes;
    let mut witness: IntakeWitnessRecord =
        serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
    witness.commitment_digest = commitment_digest;
    (entry.witness_raw_bytes, entry.time_evidence) = attest(sk, &mut witness);
    tape
}

fn discrete_forecast(atoms: &[(i128, i128, u128)]) -> DiscreteForecast {
    DiscreteForecast {
        atoms: atoms
            .iter()
            .map(|&(value, num, den)| DiscreteForecastAtom {
                value_scaled: ExactI128(value),
                weight: ExactRatio::reduced(num, den).unwrap(),
            })
            .collect(),
    }
}

fn build_signed_crps_tape(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    forecast: Value,
    baseline: Value,
    edition: &str,
) -> RawDay1Tape {
    let (mut tape, _, _) = build_signed_tape(sk, trust, 100, 200, Some(300), Some(90));
    let mut roster: OpportunityRoster = serde_json::from_slice(&tape.roster_raw_bytes).unwrap();
    roster.rows[0].scoring_baseline.scoring_rule = CRPS_DISCRETE_EXACT_RULE.into();
    roster.rows[0].scoring_baseline.description = "Frozen discrete index distribution".into();
    roster.rows[0].outcome_vintage = edition.into();
    let (roster_bytes, roster_digest) = roster.canonical_bytes_and_digest(None).unwrap();
    tape.roster_raw_bytes = roster_bytes;

    let entry = &mut tape.entries[0];
    entry.distribution_bytes = submitted_bytes(&forecast);
    entry.baseline_bytes = submitted_bytes(&baseline);
    let (mut commitment, _, _) = decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
    commitment.roster_digest = roster_digest;
    commitment.target_vintage = edition.into();
    commitment.distribution_manifest =
        ByteManifestDigest::from_bytes(StreamRole::Distribution, &entry.distribution_bytes);
    commitment.baseline_manifest =
        ByteManifestDigest::from_bytes(StreamRole::Baseline, &entry.baseline_bytes);
    let (commitment_bytes, commitment_digest) = commitment.canonical_bytes_and_digest().unwrap();
    entry.commitment_raw_bytes = commitment_bytes;
    let mut witness: IntakeWitnessRecord =
        serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
    witness.commitment_digest = commitment_digest;
    (entry.witness_raw_bytes, entry.time_evidence) = attest(sk, &mut witness);
    tape
}

fn write_bd048_tape_on_disk(
    tape_dir: &Path,
    tape: &RawDay1Tape,
    trust: &WitnessTrustConfig,
) -> Day1TapeHeader {
    let lanes_digest = canonical_forecast_lanes_digest();
    let roster_digest = digest_of(&tape.roster_raw_bytes);
    fs::create_dir_all(tape_dir.join("commitments")).unwrap();
    fs::create_dir_all(tape_dir.join("witnesses")).unwrap();
    fs::create_dir_all(tape_dir.join("dispositions")).unwrap();
    fs::write(tape_dir.join("roster.json"), &tape.roster_raw_bytes).unwrap();

    let mut idx = Vec::new();
    for entry in &tape.entries {
        let (comm, comm_jcs, comm_dig) =
            decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
        let opp_dir = tape_dir.join("commitments").join(&comm.opportunity);
        fs::create_dir_all(&opp_dir).unwrap();
        fs::write(opp_dir.join("commitment.json"), &comm_jcs).unwrap();
        fs::write(opp_dir.join("distribution.bin"), &entry.distribution_bytes).unwrap();
        fs::write(opp_dir.join("baseline.bin"), &entry.baseline_bytes).unwrap();
        fs::write(opp_dir.join("as_of_inputs.bin"), &entry.input_bytes).unwrap();
        let wit_rel = format!("witnesses/{}.json", comm.opportunity);
        fs::write(tape_dir.join(&wit_rel), &entry.witness_raw_bytes).unwrap();
        if let Some(evidence) = &entry.time_evidence {
            let evidence_rel = format!("witnesses/{}.time.json", comm.opportunity);
            fs::write(tape_dir.join(evidence_rel), evidence).unwrap();
        }
        idx.push(TapeEntryIndex {
            opportunity: comm.opportunity.clone(),
            kind: "commitment".into(),
            manifest_path: format!("commitments/{}/commitment.json", comm.opportunity),
            manifest_digest: comm_dig,
            witness_path: Some(wit_rel),
            witness_digest: Some(digest_of(&entry.witness_raw_bytes)),
            distribution_path: Some(format!("commitments/{}/distribution.bin", comm.opportunity)),
            baseline_path: Some(format!("commitments/{}/baseline.bin", comm.opportunity)),
            input_path: Some(format!("commitments/{}/as_of_inputs.bin", comm.opportunity)),
        });
    }
    for (opp, rec) in &tape.explicit_dispositions {
        let rel = format!("dispositions/{opp}.json");
        let bytes = to_jcs_bytes(rec, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
        fs::write(tape_dir.join(&rel), &bytes).unwrap();
        idx.push(TapeEntryIndex {
            opportunity: opp.clone(),
            kind: "disposition".into(),
            manifest_path: rel,
            manifest_digest: digest_of(&bytes),
            witness_path: None,
            witness_digest: None,
            distribution_path: None,
            baseline_path: None,
            input_path: None,
        });
    }
    let header = Day1TapeHeader {
        schema: FORECAST_TAPE_HEADER_SCHEMA.into(),
        codec_version: CODEC_VERSION.into(),
        digest_algorithm: DIGEST_ALGORITHM.into(),
        lanes_file_digest: lanes_digest,
        roster_digest,
        synthetic: false,
        trust_status: TapeTrustStatus::for_roster(false, Some(trust)),
        due_rows: (tape.entries.len() + tape.explicit_dispositions.len()) as u64,
        committed_rows: tape.entries.len() as u64,
        disposition_rows: tape.explicit_dispositions.len() as u64,
        open_rows: 0,
        entries: idx,
    };
    let h_bytes = to_jcs_bytes(&header, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    fs::write(tape_dir.join("tape_header.json"), h_bytes).unwrap();
    header
}

#[test]
fn commitment_jcs_recomputation_key_order_invariant_and_one_byte_sensitive() {
    let (sk, trust) = fixture_keypair();
    let (tape, _, orig_digest) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let raw = &tape.entries[0].commitment_raw_bytes;

    // Reordered-key JSON copy must yield the EXACT same 32-byte BLAKE3 commitment digest!
    let val: serde_json::Value = serde_json::from_slice(raw).unwrap();
    let mut keys: Vec<(String, serde_json::Value)> = val
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    keys.reverse();
    let mut reordered = String::from("{");
    for (idx, (k, v)) in keys.iter().enumerate() {
        if idx > 0 {
            reordered.push(',');
        }
        reordered.push_str(&format!("\"{k}\":{}", serde_json::to_string(v).unwrap()));
    }
    reordered.push('}');
    let (_, _, reordered_digest) = decode_commitment_strict(reordered.as_bytes()).unwrap();
    assert_eq!(reordered_digest, orig_digest);

    // One-byte change to a bound field (`segment`) changes commitment digest.
    let mut mutated = String::from_utf8(raw.clone()).unwrap();
    mutated = mutated.replacen("seg.2026.q4", "seg.2026.q5", 1);
    let (_, _, mutated_digest) = decode_commitment_strict(mutated.as_bytes()).unwrap();
    assert_ne!(mutated_digest, orig_digest);
}

/// Change what an entry commits to, with a genuine witness and time proof for the changed commitment.
fn recommit(
    sk: &SigningKey,
    entry: &mut RawTapeEntry,
    change: impl FnOnce(&mut ForecastCommitment),
) {
    let (mut commitment, _, _) = decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
    change(&mut commitment);
    let mut witness: IntakeWitnessRecord =
        serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
    (entry.commitment_raw_bytes, witness.commitment_digest) =
        commitment.canonical_bytes_and_digest().unwrap();
    (entry.witness_raw_bytes, entry.time_evidence) = attest(sk, &mut witness);
}

#[test]
fn a_witnessed_commitment_that_differs_from_its_frozen_row_is_refused_at_intake() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.frozen-row").unwrap();
    let cas_dir = dir.path().join("cas");
    let cas = CasStore::open(&cas_dir, StoreLimits::default()).unwrap();
    type Change = fn(&mut ForecastCommitment);
    let import = |change: Change| {
        let (mut tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
        recommit(&sk, &mut tape.entries[0], change);
        import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None)
    };
    let changes: [(&str, Change); 5] = [
        ("lane", |said| said.lane = "RL-AGG-02".into()),
        ("lead class", |said| {
            said.lead_class = LeadClass::StrictForesight
        }),
        ("unit", |said| said.unit = "index_points_x1000".into()),
        ("target vintage", |said| {
            said.target_vintage = "revised_4m_print".into()
        }),
        ("resolver", |said| {
            said.resolver = "resolver.bls.wpu1321.v2".into()
        }),
    ];
    for (what, change) in changes {
        let error = import(change).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{what}"
        );
        assert!(
            error.message().contains("diverge from frozen opportunity"),
            "{what}: {error:?}"
        );
        let stored = fs::read_dir(cas_dir.join("objects")).unwrap().count();
        assert_eq!(stored, 0, "{what}: a refused tape left bytes in the store");
    }
    // Signed again without a change, the same entry is accepted.
    assert_eq!(import(|_| ()).unwrap().registrations.len(), 1);
}

/// ADR-FCST-01 holds at import, at a later registration and for a history that was written without it.
#[test]
fn a_nowcast_never_shares_a_segment_with_a_strict_forecast() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.segments").unwrap();
    let dir = tempdir().unwrap();
    // The nowcast of December is in `seg.2026.q4`, and the strict forecast of January in the given segment.
    let with_strict_in = |segment: &str| {
        let mut tape = build_signed_two_opportunity_tape(&sk, &trust, "preliminary_first_print");
        let mut roster: OpportunityRoster = serde_json::from_slice(&tape.roster_raw_bytes).unwrap();
        roster.rows[1].lead_class = LeadClass::StrictForesight;
        let (bytes, digest) = roster.canonical_bytes_and_digest(None).unwrap();
        tape.roster_raw_bytes = bytes;
        for entry in &mut tape.entries {
            recommit(&sk, entry, |said| said.roster_digest = digest.clone());
        }
        recommit(&sk, &mut tape.entries[1], |said| {
            said.lead_class = LeadClass::StrictForesight;
            said.segment = segment.into();
        });
        tape
    };
    let (shared, apart) = (
        with_strict_in("seg.2026.q4"),
        with_strict_in("seg.2026.q4.strict"),
    );
    let import = |name: &str, tape: &RawDay1Tape| {
        ForecastTapeStore::import_or_verify(dir.path().join(name), tape, &trust, &cut, false, None)
    };
    let assert_refused = |error: ForecastRegistryError| {
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));
        assert!(
            error
                .message()
                .contains("a nowcast needs a segment of its own"),
            "{error:?}"
        );
    };

    assert_refused(import("shared", &shared).unwrap_err());
    assert!(!dir.path().join("shared").exists());
    import("apart", &apart).unwrap();

    let mut nowcast_only = shared.clone();
    nowcast_only.entries.pop();
    let mut store = import("later", &nowcast_only).unwrap();
    let head = store.head().clone();
    let refused = store.register_witnessed_entry(&shared.entries[1], &trust, false);
    assert_refused(refused.unwrap_err());
    assert_eq!(store.head(), &head);

    // Both forecasts are witnessed, stored and hashed as they should be, but they share the segment.
    for at_import in [true, false] {
        let name = format!("history-{at_import}");
        let root = dir.path().join(&name);
        let tape = if at_import { &apart } else { &nowcast_only };
        let mut store = import(&name, tape).unwrap();
        if !at_import {
            store
                .register_witnessed_entry(&apart.entries[1], &trust, false)
                .unwrap();
        }
        let mut strict = store.state().registrations["opp.bls.wpu1321.2027-01"].clone();
        let inputs = strict.inputs.clone();
        let put = |purpose: &str, raw: &[u8]| {
            let context = ExchangeExpectation::new(
                purpose,
                &inputs,
                ExpectedParent::Head(store.state().roster_cas_ref.digest().clone()),
                "bd020-importer",
                "public-monitor-lane",
                BodyEncoding::Opaque,
            )
            .unwrap();
            let manifest = context.manifest_for(raw).unwrap();
            let stored = store.cas().put_exchange(raw, &manifest, &context).unwrap();
            stored.digest().clone()
        };
        let entry = &shared.entries[1];
        let (said, _, digest) = decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
        strict.id = format!("fcst.{}", &digest.as_str()[..16]);
        strict.segment = said.segment;
        strict.commitment = digest;
        strict.cas_commitment_ref = put("forecast_commitment_raw", &entry.commitment_raw_bytes);
        strict.cas_witness_ref = put("forecast_witness_raw", &entry.witness_raw_bytes);
        strict.cas_time_evidence_ref = entry
            .time_evidence
            .as_deref()
            .map(|raw| put("forecast_time_evidence_raw", raw));
        rewrite_forecast_journal(&root, |frames| {
            let recorded = if at_import {
                &mut frames[0]["event"]["registrations"][1]
            } else {
                &mut frames[1]["event"]["registration"]
            };
            *recorded = serde_json::to_value(&strict).unwrap();
        });
        assert_refused(ForecastTapeStore::open_existing(&root).unwrap_err());
    }
}

#[test]
fn gate_fcst_01_controls_p1_n1_through_n8_and_baseline_conflict_221() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.test").unwrap();

    // P1: exact-byte CAS import + first-print resolution -> 1/1 scored from CAS & closed_ratio == 1!
    let cas_p1 = CasStore::open(dir.path().join("cas_p1"), StoreLimits::default()).unwrap();
    let (tape_p1, roster_dig, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut imported =
        import_day1_tape_into_cas(&cas_p1, &tape_p1, &trust, &cut, None, false, None).unwrap();
    let (snap_p1, art_p1) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let (receipt_p1, _) =
        resolve_against_snapshot(&cas_p1, &mut imported, &snap_p1, &art_p1, &trust, false).unwrap();
    assert!(receipt_p1.scored);
    assert_eq!(receipt_p1.closure, OpportunityDisposition::Resolved);
    assert_eq!(receipt_p1.edition, "preliminary_first_print");
    assert_eq!(receipt_p1.forecast_value_scaled, Some(31_250));
    assert_eq!(receipt_p1.baseline_value_scaled, Some(31_000));
    assert_eq!(receipt_p1.actual_value_scaled, Some(31_200));
    assert_eq!(receipt_p1.abs_error_forecast_scaled, Some(50));
    assert_eq!(receipt_p1.abs_error_baseline_scaled, Some(200));
    let cov_p1 = audit_roster_coverage(&imported, None, true).unwrap();
    assert!(cov_p1.closed_ratio_equals_one);
    assert_eq!((cov_p1.closed_dispositions, cov_p1.due_roster_rows), (1, 1));

    // --baseline conflict -> FQUARRY-REF-221 (exit 6).
    let err_221 = import_day1_tape_into_cas(
        &cas_p1,
        &tape_p1,
        &trust,
        &cut,
        Some(("opp.bls.wpu1321.2026-12", "alternate_comparator_v2")),
        false,
        None,
    )
    .unwrap_err();
    assert_eq!(
        (err_221.code(), err_221.exit_code()),
        ("FQUARRY-REF-221", 6)
    );

    // N1: late intake (witness_upper == deadline) -> FQUARRY-REF-308 (exit 8).
    let (tape_n1, _, _) = build_signed_tape(&sk, &trust, 200, 200, Some(300), Some(90));
    let err_n1 =
        import_day1_tape_into_cas(&cas_p1, &tape_n1, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!((err_n1.code(), err_n1.exit_code()), ("FQUARRY-REF-308", 8));

    // N2 (FIXED per Defect #9): update input_manifest to match swapped input_bytes so stream check
    // passes, then reuse the old witness signed for the ORIGINAL inputs -> witness check refuses 308!
    let (mut tape_n2, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let new_inputs = b"{\"as_of\":\"2026-12-99\"}".to_vec();
    let (mut comm_n2, _, _) =
        decode_commitment_strict(&tape_n2.entries[0].commitment_raw_bytes).unwrap();
    comm_n2.input_manifest = ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &new_inputs);
    let (comm_n2_bytes, _) = comm_n2.canonical_bytes_and_digest().unwrap();
    tape_n2.entries[0].input_bytes = new_inputs;
    tape_n2.entries[0].commitment_raw_bytes = comm_n2_bytes;
    let err_n2 =
        import_day1_tape_into_cas(&cas_p1, &tape_n2, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!((err_n2.code(), err_n2.exit_code()), ("FQUARRY-REF-308", 8));
    assert!(
        err_n2.message().contains("commitment_digest"),
        "N2 must fail at witness binding, got: {}",
        err_n2.message()
    );

    // N3 (FIXED per Defect #9): valid signed witness created for a DIFFERENT `opportunity` ID
    // attached to `opp.bls.wpu1321.2026-12` -> witness check refuses 308!
    let (mut tape_n3, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let (mut other_comm, _, _) =
        decode_commitment_strict(&tape_n3.entries[0].commitment_raw_bytes).unwrap();
    other_comm.opportunity = "opp.bls.wpu1321.2027-01".into();
    other_comm.roster_digest = roster_dig;
    let (_, other_comm_digest) = other_comm.canonical_bytes_and_digest().unwrap();
    let mut other_wit = IntakeWitnessRecord {
        witness_id: "wit.other.opp".into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        commitment_digest: other_comm_digest,
        purpose: COMMITMENT_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(at(100)),
        proof_digest: digest_of(b"set by attest"),
        signature: None,
    };
    let entry_n3 = &mut tape_n3.entries[0];
    (entry_n3.witness_raw_bytes, entry_n3.time_evidence) = attest(&sk, &mut other_wit);
    let err_n3 =
        import_day1_tape_into_cas(&cas_p1, &tape_n3, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!((err_n3.code(), err_n3.exit_code()), ("FQUARRY-REF-308", 8));
    assert!(err_n3.message().contains("commitment_digest"));

    // N4: pre-capture omission (due roster row omitted from entries & dispositions) -> REF-222 (exit 8).
    let (mut tape_n4, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    tape_n4.entries.clear();
    let imported_n4 =
        import_day1_tape_into_cas(&cas_p1, &tape_n4, &trust, &cut, None, false, None).unwrap();
    let err_n4 = audit_roster_coverage(&imported_n4, None, true).unwrap_err();
    assert_eq!((err_n4.code(), err_n4.exit_code()), ("FQUARRY-REF-222", 8));

    // N5: early publication (both at import and at resolution via tighter snapshot disclosure bound).
    let (tape_n5, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(95), Some(80));
    let err_n5 =
        import_day1_tape_into_cas(&cas_p1, &tape_n5, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!((err_n5.code(), err_n5.exit_code()), ("FQUARRY-REF-222", 8));

    let mut imported_n5_res =
        import_day1_tape_into_cas(&cas_p1, &tape_p1, &trust, &cut, None, false, None).unwrap();
    let (snap_n5, art_n5) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            disclosure_lo: Some(95),
            ..SnapshotSpec::bls_first_print()
        },
    );
    let err_n5_res = resolve_against_snapshot(
        &cas_p1,
        &mut imported_n5_res,
        &snap_n5,
        &art_n5,
        &trust,
        false,
    )
    .unwrap_err();
    assert_eq!(
        (err_n5_res.code(), err_n5_res.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // N6: wrong revision (4-month revised edition offered for preliminary target) -> REF-222 (exit 8).
    let mut imported_n6 =
        import_day1_tape_into_cas(&cas_p1, &tape_p1, &trust, &cut, None, false, None).unwrap();
    let (snap_n6, art_n6) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            edition: "revised_4m_print",
            ..SnapshotSpec::bls_first_print()
        },
    );
    let err_n6 =
        resolve_against_snapshot(&cas_p1, &mut imported_n6, &snap_n6, &art_n6, &trust, false)
            .unwrap_err();
    assert_eq!((err_n6.code(), err_n6.exit_code()), ("FQUARRY-REF-222", 8));

    // N7: future ancestor (known_at upper > witness upper) -> REF-222 (exit 8).
    let (tape_n7, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(150));
    let err_n7 =
        import_day1_tape_into_cas(&cas_p1, &tape_n7, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!((err_n7.code(), err_n7.exit_code()), ("FQUARRY-REF-222", 8));

    // N8 (separate control outside 7/7): archive recovery missing first print -> Unresolved, score withheld!
    let mut imported_n8 =
        import_day1_tape_into_cas(&cas_p1, &tape_p1, &trust, &cut, None, false, None).unwrap();
    let (snap_n8, art_n8) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            first_print_available: false,
            ..SnapshotSpec::bls_first_print()
        },
    );
    let (rec_n8, _) =
        resolve_against_snapshot(&cas_p1, &mut imported_n8, &snap_n8, &art_n8, &trust, false)
            .unwrap();
    assert!(!rec_n8.scored);
    assert_eq!(rec_n8.closure, OpportunityDisposition::Unresolved);
    assert!(rec_n8.abs_error_forecast_scaled.is_none());
}

/// Planted negative for Defect #1: post-outcome forecast/baseline forgery, snapshot artifact
/// mismatch, publication witness forgery / HostClock, and disclosure-bound loosening.
#[test]
fn planted_negative_defect1_no_post_outcome_forgery_and_cas_scored_only() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.def1").unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();

    // 1a. MirrorSnapshotOutcome rejects injected `forecast_value_scaled` / `baseline_value_scaled` fields.
    let (snap_ok, art_ok) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let mut raw_val = serde_json::to_value(&snap_ok).unwrap();
    raw_val
        .as_object_mut()
        .unwrap()
        .insert("forecast_value_scaled".into(), serde_json::json!(31_200));
    let injected = serde_json::to_vec(&raw_val).unwrap();
    assert!(
        from_strict_json::<MirrorSnapshotOutcome>(
            &injected,
            DecodeBudget::new(65536, 65536, 16, 1024)
        )
        .is_err(),
        "MirrorSnapshotOutcome MUST refuse caller-supplied forecast_value_scaled"
    );

    // 1b. Tampered archived artifact bytes (1-byte mismatch vs artifact_digest) -> REF-222.
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut imp = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None).unwrap();
    let mut bad_art = art_ok.clone();
    bad_art[0] ^= 0x01;
    let err_art =
        resolve_against_snapshot(&cas, &mut imp, &snap_ok, &bad_art, &trust, false).unwrap_err();
    assert_eq!(
        (err_art.code(), err_art.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // 1c. Missing publication witness or HostClock publication witness -> REF-222.
    let mut snap_no_pw = snap_ok.clone();
    snap_no_pw.publication_witness = None;
    let err_no_pw =
        resolve_against_snapshot(&cas, &mut imp, &snap_no_pw, &art_ok, &trust, false).unwrap_err();
    assert_eq!(
        (err_no_pw.code(), err_no_pw.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    let mut snap_host_pw = snap_ok.clone();
    snap_host_pw
        .publication_witness
        .as_mut()
        .unwrap()
        .time_proof_source = TimeProofSource::HostClock;
    let err_host_pw =
        resolve_against_snapshot(&cas, &mut imp, &snap_host_pw, &art_ok, &trust, false)
            .unwrap_err();
    assert_eq!(
        (err_host_pw.code(), err_host_pw.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // 1d. Snapshot actual_value_scaled disagreeing with archived artifact -> REF-222.
    let mut snap_lie_actual = snap_ok.clone();
    snap_lie_actual.actual_value_scaled = Some(31_250);
    let err_lie =
        resolve_against_snapshot(&cas, &mut imp, &snap_lie_actual, &art_ok, &trust, false)
            .unwrap_err();
    assert_eq!(
        (err_lie.code(), err_lie.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // 1e. Conservative min disclosure bound: snapshot trying to loosen a tighter roster bound fails N5.
    let (tape_tight, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(105), Some(90));
    let mut imp_tight =
        import_day1_tape_into_cas(&cas, &tape_tight, &trust, &cut, None, false, None).unwrap();
    // Mutate in-memory row to simulate a tightened bound <= witness_upper; snapshot claims 999999.
    imp_tight.roster.rows[0].earliest_disclosure_lower_bound_ns = Some(at(95));
    let (snap_loose, art_loose) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            disclosure_lo: Some(999_999),
            ..SnapshotSpec::bls_first_print()
        },
    );
    let err_loose =
        resolve_against_snapshot(&cas, &mut imp_tight, &snap_loose, &art_loose, &trust, false)
            .unwrap_err();
    assert_eq!(
        (err_loose.code(), err_loose.exit_code()),
        ("FQUARRY-REF-222", 8)
    );
}

/// A genuinely signed witness resolves only the row and cell it names, and only the witness can say
/// that the first print is missing. A refusal leaves the row open, so the real print still scores it.
#[test]
fn a_publication_witness_speaks_only_for_its_own_row_and_cell() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.subject").unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut imported =
        import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None).unwrap();
    let due = SnapshotSpec::bls_first_print().opp;

    // The same lane and edition label, witnessed for another row and carrying that row's number.
    let (mut other_row, other_art) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.wpu1322.2026-12",
            actual_scaled: 31_250,
            ..SnapshotSpec::bls_first_print()
        },
    );
    other_row.opportunity = due.into();

    let (print, art) = make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let mut other_cell = print.clone();
    other_cell.cell = "WPU1321:2026-11".into();

    // The first print exists and is witnessed, but the submitter claims it is missing.
    let mut withheld = print.clone();
    withheld.first_print_available = false;
    let mut withheld_unwitnessed = withheld.clone();
    withheld_unwitnessed.publication_witness = None;
    // Rewriting the witness to match breaks its signature.
    let mut withheld_forged = withheld.clone();
    withheld_forged
        .publication_witness
        .as_mut()
        .unwrap()
        .first_print_available = false;

    for (name, snapshot, artifact) in [
        ("another row", &other_row, &other_art),
        ("another cell", &other_cell, &art),
        ("claimed missing", &withheld, &art),
        ("claimed missing, no witness", &withheld_unwitnessed, &art),
        ("claimed missing, forged witness", &withheld_forged, &art),
    ] {
        let error =
            resolve_against_snapshot(&cas, &mut imported, snapshot, artifact, &trust, false)
                .unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{name}"
        );
        assert!(!imported.receipts.contains_key(due), "{name}");
        assert!(
            imported
                .dispositions
                .get(due)
                .is_none_or(|disposition| !disposition.is_closed_for_due_row()),
            "{name} closed the row"
        );
    }

    let (receipt, _) =
        resolve_against_snapshot(&cas, &mut imported, &print, &art, &trust, false).unwrap();
    assert!(receipt.scored);
    assert_eq!(receipt.actual_value_scaled, Some(31_200));
}

/// Planted negative for Defect #2: explicit external trust config only, never deriving
/// `allow_synthetic` from untrusted `roster.synthetic`, and rejecting empty witness/trust IDs.
#[test]
fn planted_negative_defect2_external_trust_config_and_non_empty_witness_ids() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.def2").unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();

    // 2a. Absent external trust config refuses REF-308 (never falls back to tape dir).
    let err_absent =
        load_external_witness_trust_config(None, None, false, "RL-AGG-03").unwrap_err();
    assert_eq!(
        (err_absent.code(), err_absent.exit_code()),
        ("FQUARRY-REF-308", 8)
    );

    // 2b. Untrusted synthetic roster + synthetic trust root refused when caller `allow_synthetic == false`.
    let (mut syn_tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut roster: OpportunityRoster = serde_json::from_slice(&syn_tape.roster_raw_bytes).unwrap();
    roster.synthetic = true;
    syn_tape.roster_raw_bytes =
        to_jcs_bytes(&roster, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    let syn_trust = WitnessTrustConfig {
        trust_root_id: "trust.syn".into(),
        witness_principal: "syn-wit".into(),
        verification_endpoint_or_key: "synthetic-placeholder".into(),
        synthetic_fixture_only: true,
        anchor_policy: ANCHOR_POLICY,
    };
    let err_syn = import_day1_tape_into_cas(&cas, &syn_tape, &syn_trust, &cut, None, false, None)
        .unwrap_err();
    assert_eq!(
        (err_syn.code(), err_syn.exit_code()),
        ("FQUARRY-REF-308", 8)
    );

    // 2c. Empty witness_id / trust_root_id / witness_principal refused REF-308.
    let empty_trust = WitnessTrustConfig {
        trust_root_id: "".into(),
        witness_principal: "".into(),
        verification_endpoint_or_key: trust.verification_endpoint_or_key.clone(),
        synthetic_fixture_only: false,
        anchor_policy: TEST_ANCHOR_POLICY,
    };
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let err_empty =
        import_day1_tape_into_cas(&cas, &tape, &empty_trust, &cut, None, false, None).unwrap_err();
    assert_eq!(
        (err_empty.code(), err_empty.exit_code()),
        ("FQUARRY-REF-308", 8)
    );
}

/// Planted negative for Defect #3: atomic pre-validation (zero CAS writes on failure),
/// append-only persisted hash-chained journal across reopen, tamper detection, silent rewrite
/// refusal, and closed-disposition immutability (including `Unresolved` N8).
#[test]
fn planted_negative_defect3_append_only_store_atomic_prevalidation_and_immutability() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.def3").unwrap();

    // 3a. Atomic pre-validation: if entry 1 fails, ZERO objects are written for entry 0 or roster!
    let atomic_cas_dir = dir.path().join("atomic_cas");
    let cas_atomic = CasStore::open(&atomic_cas_dir, StoreLimits::default()).unwrap();
    let (mut bad_tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let (late_tape, _, _) = build_signed_tape(&sk, &trust, 200, 200, Some(300), Some(90));
    bad_tape.entries.push(late_tape.entries[0].clone());
    assert!(
        import_day1_tape_into_cas(&cas_atomic, &bad_tape, &trust, &cut, None, false, None).is_err()
    );
    let obj_count = fs::read_dir(atomic_cas_dir.join("objects"))
        .unwrap()
        .count();
    let exc_count = fs::read_dir(atomic_cas_dir.join("exchanges"))
        .unwrap()
        .count();
    assert_eq!(
        (obj_count, exc_count),
        (0, 0),
        "failed import MUST write zero bytes to CAS"
    );

    // 3b. Persisted append-only ForecastTapeStore: import -> resolve N8 (Unresolved) -> reopen ->
    //     cannot overwrite Unresolved with Resolved!
    let store_n8_dir = dir.path().join("store_n8");
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut store_n8 =
        ForecastTapeStore::import_or_verify(&store_n8_dir, &tape, &trust, &cut, false, None)
            .unwrap();
    let (snap_n8, art_n8) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            first_print_available: false,
            ..SnapshotSpec::bls_first_print()
        },
    );
    let r_n8 = store_n8
        .resolve_against_snapshot(&snap_n8, &art_n8, &trust, false)
        .unwrap();
    assert_eq!(r_n8.closure, OpportunityDisposition::Unresolved);

    // Reopen persisted store from disk and try to overwrite `Unresolved` with `Resolved` -> REF-222!
    let mut reopened = ForecastTapeStore::open_existing(&store_n8_dir).unwrap();
    assert_eq!(
        reopened.state().dispositions.get("opp.bls.wpu1321.2026-12"),
        Some(&OpportunityDisposition::Unresolved)
    );
    let (snap_p1, art_p1) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let err_overwrite = reopened
        .resolve_against_snapshot(&snap_p1, &art_p1, &trust, false)
        .unwrap_err();
    assert_eq!(
        (err_overwrite.code(), err_overwrite.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // 3c. Silent entry deletion on disk detected on re-import -> REF-222!
    let mut deleted_tape = tape.clone();
    deleted_tape.entries.clear();
    let err_del = ForecastTapeStore::import_or_verify(
        &store_n8_dir,
        &deleted_tape,
        &trust,
        &cut,
        false,
        None,
    )
    .unwrap_err();
    assert_eq!(
        (err_del.code(), err_del.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // 3d. 1-byte tamper of journal.jsonl detected on open_existing -> REF-222!
    let jpath = store_n8_dir.join("journal.jsonl");
    let mut jbytes = fs::read(&jpath).unwrap();
    jbytes[10] ^= 0x01;
    fs::write(&jpath, jbytes).unwrap();
    let err_tamper = ForecastTapeStore::open_existing(&store_n8_dir).unwrap_err();
    assert_eq!(
        (err_tamper.code(), err_tamper.exit_code()),
        ("FQUARRY-REF-222", 8)
    );
}

#[test]
fn forecast_stale_and_concurrent_handles_preserve_both_resolutions() {
    let (sk, trust) = fixture_keypair();
    let tape = build_signed_two_opportunity_tape(&sk, &trust, "preliminary_first_print");
    let cut = EvidenceCutId::new("cut.forecast.concurrent").unwrap();
    for concurrent in [false, true] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut first =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        let mut second = ForecastTapeStore::open_existing(&root).unwrap();
        assert_eq!(first.head(), second.head());
        let (snapshot_a, artifact_a) =
            make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
        let (snapshot_b, artifact_b) = make_snapshot_and_artifact(
            &sk,
            &trust,
            SnapshotSpec {
                opp: "opp.bls.wpu1321.2027-01",
                cell: "WPU1321:2027-01",
                actual_scaled: 31_250,
                ..SnapshotSpec::bls_first_print()
            },
        );
        if concurrent {
            let barrier = Barrier::new(2);
            std::thread::scope(|scope| {
                let a = scope.spawn(|| {
                    barrier.wait();
                    first.resolve_against_snapshot(&snapshot_a, &artifact_a, &trust, false)
                });
                let b = scope.spawn(|| {
                    barrier.wait();
                    second.resolve_against_snapshot(&snapshot_b, &artifact_b, &trust, false)
                });
                a.join().unwrap().unwrap();
                b.join().unwrap().unwrap();
            });
        } else {
            first
                .resolve_against_snapshot(&snapshot_a, &artifact_a, &trust, false)
                .unwrap();
            second
                .resolve_against_snapshot(&snapshot_b, &artifact_b, &trust, false)
                .unwrap();
        }
        let reopened = ForecastTapeStore::open_existing(&root).unwrap();
        assert_eq!((reopened.head().seq, reopened.head().frame_count), (2, 3));
        assert_eq!(reopened.state().receipts.len(), 2);
        let receipt_a = &reopened.state().receipts["opp.bls.wpu1321.2026-12"];
        let receipt_b = &reopened.state().receipts["opp.bls.wpu1321.2027-01"];
        assert_eq!(
            (
                receipt_a.abs_error_forecast_scaled,
                receipt_a.abs_error_baseline_scaled
            ),
            (Some(50), Some(200))
        );
        assert_eq!(
            (
                receipt_b.abs_error_forecast_scaled,
                receipt_b.abs_error_baseline_scaled
            ),
            (Some(0), Some(250))
        );
    }
}

#[test]
fn forecast_concurrent_imports_commit_only_one_genesis() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.forecast.import-race").unwrap();
    let barrier = Barrier::new(2);
    let (first, second) = std::thread::scope(|scope| {
        let import = || {
            barrier.wait();
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap()
        };
        let a = scope.spawn(import);
        let b = scope.spawn(import);
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(first.head(), second.head());
    let reopened = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!((reopened.head().seq, reopened.head().frame_count), (0, 1));
    assert_eq!(reopened.state().registrations.len(), 1);

    // Reproduce a pre-lock-format store without discarding any fixture bytes. Opening it adds
    // only the permanent lock; committed encodings and their digest remain exactly unchanged.
    let head_before = fs::read(root.join("head.json")).unwrap();
    let journal_before = fs::read(root.join("journal.jsonl")).unwrap();
    fs::rename(root.join("LOCK"), dir.path().join("retained-fixture-lock")).unwrap();
    let legacy = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!(legacy.head(), reopened.head());
    assert_eq!(fs::read(root.join("head.json")).unwrap(), head_before);
    assert_eq!(
        fs::read(root.join("journal.jsonl")).unwrap(),
        journal_before
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let lock = root.join("LOCK");
        let writable = fs::metadata(&lock).unwrap().permissions();
        fs::set_permissions(&lock, fs::Permissions::from_mode(0o400)).unwrap();
        let read_only = ForecastTapeStore::open_existing(&root);
        fs::set_permissions(&lock, writable).unwrap();
        assert_eq!(read_only.unwrap().head(), reopened.head());
    }
}

#[test]
fn forecast_stale_duplicate_and_changed_committed_history_refuse_without_append() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.forecast.stale").unwrap();
    let mut first =
        ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
    let mut second = ForecastTapeStore::open_existing(&root).unwrap();
    let genesis_journal = fs::read(root.join("journal.jsonl")).unwrap();
    let genesis_head = fs::read(root.join("head.json")).unwrap();
    let (snapshot, artifact) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    first
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap();
    let committed = fs::read(root.join("journal.jsonl")).unwrap();
    let err = second
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-222", 8));
    assert_eq!(
        second.head(),
        first.head(),
        "refusal retains the refreshed snapshot"
    );
    assert_eq!(fs::read(root.join("journal.jsonl")).unwrap(), committed);

    // The stale handle must recheck disk integrity even for an unrelated mutation.
    let family = register_gate_fcst_03_dot_monitor(0).unwrap().claim_family;
    let mut broken = committed.clone();
    broken.extend_from_slice(b"{incomplete-tail");
    fs::write(root.join("journal.jsonl"), &broken).unwrap();
    assert!(second.register_claim_family(family.clone()).is_err());
    assert_eq!(fs::read(root.join("journal.jsonl")).unwrap(), broken);

    // A valid but rolled-back prefix also cannot replace a head this handle already observed.
    fs::write(root.join("journal.jsonl"), &genesis_journal).unwrap();
    fs::write(root.join("head.json"), &genesis_head).unwrap();
    assert!(ForecastTapeStore::open_existing(&root).is_ok());
    let err = first.register_claim_family(family).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-222", 8));
    assert_eq!(
        fs::read(root.join("journal.jsonl")).unwrap(),
        genesis_journal
    );
    assert_eq!(fs::read(root.join("head.json")).unwrap(), genesis_head);
}

#[test]
fn forecast_writer_refuses_rehashed_replacement_of_its_observed_head() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.forecast.replaced-history").unwrap();
    let mut store =
        ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
    let mut family = register_gate_fcst_03_dot_monitor(0).unwrap().claim_family;
    store.register_claim_family(family.clone()).unwrap();
    family.definition = "A different but structurally valid family definition".into();
    let (_, changed_digest) = family.to_canonical_jcs().unwrap();
    rewrite_forecast_journal(&root, |frames| {
        frames[1]["event"]["spec"] = serde_json::to_value(&family).unwrap();
        frames[1]["event"]["spec_digest"] = serde_json::to_value(changed_digest).unwrap();
    });
    assert!(ForecastTapeStore::open_existing(&root).is_ok());
    let replaced = fs::read(root.join("journal.jsonl")).unwrap();
    family.id = ClaimFamilyId::new("cf.new-after-replacement").unwrap();
    let err = store.register_claim_family(family).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-222", 8));
    assert_eq!(fs::read(root.join("journal.jsonl")).unwrap(), replaced);
}

#[test]
fn forecast_stale_handles_preserve_claim_families_and_cumulative_spending() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.forecast.shared-spend").unwrap();
    let mut first =
        ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
    let mut second = ForecastTapeStore::open_existing(&root).unwrap();
    let family_a = register_gate_fcst_03_dot_monitor(0).unwrap().claim_family;
    let mut family_b = family_a.clone();
    family_b.id = ClaimFamilyId::new("cf.independent.second").unwrap();
    first.register_claim_family(family_a.clone()).unwrap();
    second.register_claim_family(family_b.clone()).unwrap();
    let spend = |index, request: &str| {
        let index = NonZeroU64::new(index).unwrap();
        SpendEntry {
            family: family_a.id.clone(),
            index,
            request: request.into(),
            canonical_request: digest_of(request.as_bytes()),
            alpha: alpha_for_index(index).unwrap(),
            disposition: InferentialDisposition::Admitted,
        }
    };
    let first_spend = spend(1, "request-one");
    assert!(first.record_spend(first_spend.clone()).unwrap().1);
    let err = second.record_spend(spend(1, "request-two")).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-222", 8));
    assert!(second.record_spend(spend(2, "request-two")).unwrap().1);
    let before_retry = fs::read(root.join("journal.jsonl")).unwrap();
    assert_eq!(
        first.record_spend(first_spend.clone()).unwrap(),
        (first_spend, false)
    );
    let err = first.register_claim_family(family_a.clone()).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-221", 6));
    let mut conflicting = spend(1, "request-one");
    conflicting.canonical_request = digest_of(b"changed request");
    let err = second.record_spend(conflicting).unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-221", 6));
    assert_eq!(fs::read(root.join("journal.jsonl")).unwrap(), before_retry);
    let reopened = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!((reopened.head().seq, reopened.head().frame_count), (4, 5));
    assert_eq!(
        reopened.state().claim_families.family(&family_a.id),
        Some(&family_a)
    );
    assert_eq!(
        reopened.state().claim_families.family(&family_b.id),
        Some(&family_b)
    );
    assert_eq!(
        reopened
            .state()
            .claim_families
            .spends_for(&family_a.id)
            .len(),
        2
    );
    assert_eq!(first.head(), reopened.head());
    assert_eq!(second.head(), reopened.head());
}

#[test]
fn forecast_import_preserves_invalid_and_partial_initializations() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.forecast.partial").unwrap();
    let absent = dir.path().join("invalid");
    let mut invalid = tape.clone();
    invalid.entries[0].distribution_bytes = b"wrong committed bytes".to_vec();
    assert!(
        ForecastTapeStore::import_or_verify(&absent, &invalid, &trust, &cut, false, None).is_err()
    );
    assert!(
        !absent.exists(),
        "invalid first import must not create even a lock file"
    );

    for artifact in [
        "cas",
        "journal.jsonl",
        "head.json",
        ".head.tmp.abandoned",
        "LOCK",
    ] {
        let root = dir.path().join(artifact);
        fs::create_dir(&root).unwrap();
        let retained = root.join(artifact);
        if matches!(artifact, "cas" | "LOCK") {
            fs::create_dir(&retained).unwrap();
            fs::write(retained.join("original-bytes"), b"retain me").unwrap();
        } else {
            fs::write(&retained, b"retain me").unwrap();
        }
        assert!(
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).is_err()
        );
        let retained_file = if matches!(artifact, "cas" | "LOCK") {
            retained.join("original-bytes")
        } else {
            retained
        };
        assert_eq!(fs::read(retained_file).unwrap(), b"retain me");
        if artifact != "journal.jsonl" {
            assert!(!root.join("journal.jsonl").exists());
        }
        if artifact != "head.json" {
            assert!(!root.join("head.json").exists());
        }
    }
    #[cfg(unix)]
    {
        let root = dir.path().join("symlink-lock");
        fs::create_dir(&root).unwrap();
        let target = dir.path().join("retained-lock-target");
        fs::write(&target, b"retain target").unwrap();
        std::os::unix::fs::symlink(&target, root.join("LOCK")).unwrap();
        let err = ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None)
            .unwrap_err();
        assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-222", 8));
        assert_eq!(fs::read(target).unwrap(), b"retain target");
        assert!(!root.join("journal.jsonl").exists());
        assert!(!root.join("head.json").exists());
    }
}

// Mutate semantic content while retaining a valid canonical hash chain and matching head.
// These controls must fail on source binding or arithmetic, not on a stale digest.
fn rewrite_forecast_journal(root: &Path, change: impl FnOnce(&mut [Value])) {
    let budget = DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);
    let mut frames: Vec<Value> = fs::read_to_string(root.join("journal.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    change(&mut frames);
    let mut previous = forecast_tape_genesis_prev();
    let mut journal = Vec::new();
    for frame in &mut frames {
        frame["prev"] = json!(previous.as_str());
        let bytes = to_jcs_bytes(frame, budget).unwrap();
        previous = digest_of(&bytes);
        journal.extend_from_slice(&bytes);
        journal.push(b'\n');
    }
    let mut head: Value =
        serde_json::from_slice(&fs::read(root.join("head.json")).unwrap()).unwrap();
    head["head_digest"] = json!(previous.as_str());
    fs::write(root.join("journal.jsonl"), journal).unwrap();
    fs::write(root.join("head.json"), to_jcs_bytes(&head, budget).unwrap()).unwrap();
}

#[test]
fn forecast_replay_rechecks_registration_metadata_after_rehash() {
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.replay.registration").unwrap();
    for (field, forged) in [
        ("author", json!("different-author")),
        ("model", json!(digest_of(b"different-model").as_str())),
        ("unit", json!("different-unit")),
        ("witness_upper_bound_ns", json!("99")),
        ("cas_time_evidence_ref", Value::Null),
        (
            "commitment",
            json!(digest_of(b"different-commitment").as_str()),
        ),
    ] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        assert!(ForecastTapeStore::open_existing(&root).is_ok());
        rewrite_forecast_journal(&root, |frames| {
            frames[0]["event"]["registrations"][0][field] = forged;
        });
        let error = ForecastTapeStore::open_existing(&root).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{field}"
        );
    }
}

#[test]
fn forecast_replay_rejects_duplicate_and_foreign_roster_members() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.replay.membership").unwrap();
    for case in 0..4 {
        let (mut tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
        let collection = if case < 2 {
            "registrations"
        } else {
            tape.entries.clear();
            let record = RowDispositionRecord {
                opportunity: "opp.bls.wpu1321.2026-12".into(),
                kind: OpportunityDisposition::Missing,
                evidence_summary: "Recorded missing forecast in test roster".into(),
                evidence_digest: Some(digest_of(b"missing-forecast-record")),
                refusal_code: None,
            };
            tape.explicit_dispositions
                .insert(record.opportunity.clone(), record);
            "dispositions"
        };
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        assert!(ForecastTapeStore::open_existing(&root).is_ok());
        rewrite_forecast_journal(&root, |frames| {
            let entries = frames[0]["event"][collection].as_array_mut().unwrap();
            let mut extra = entries[0].clone();
            if case % 2 == 1 {
                extra["opportunity"] = json!("opp.outside.frozen.roster");
            }
            entries.push(extra);
        });
        let error = ForecastTapeStore::open_existing(&root).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "case {case}"
        );
    }
}

#[test]
fn forecast_replay_recomputes_resolution_scores_after_rehash() {
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.replay.resolution").unwrap();
    let (snapshot, artifact) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    for (field, forged) in [
        ("abs_error_forecast_scaled", json!("0")),
        ("abs_error_baseline_scaled", Value::Null),
        ("forecast_value_scaled", json!("31251")),
        ("actual_value_scaled", json!("31201")),
        ("edition", json!("revised_4m")),
        ("opportunity", json!("opp.outside.frozen.roster")),
        ("scored", json!(false)),
        ("closure", json!("pending")),
        ("closure", json!("unresolved")),
    ] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        let receipt = store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap();
        // Independent arithmetic: |31250 - 31200| = 50; |31000 - 31200| = 200.
        assert_eq!(receipt.abs_error_forecast_scaled, Some(50));
        assert_eq!(receipt.abs_error_baseline_scaled, Some(200));
        let reopened = ForecastTapeStore::open_existing(&root).unwrap();
        assert_eq!(reopened.state().receipts[&receipt.opportunity], receipt);
        rewrite_forecast_journal(&root, |frames| {
            frames[1]["event"]["receipt"][field] = forged;
        });
        let error = ForecastTapeStore::open_existing(&root).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{field}"
        );
    }
}

#[test]
fn forecast_resolution_withholds_unsupported_frozen_rule_without_append() {
    let (sk, trust) = fixture_keypair();
    let (mut tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut roster: OpportunityRoster = serde_json::from_slice(&tape.roster_raw_bytes).unwrap();
    roster.rows[0].scoring_baseline.scoring_rule = "brier".into();
    let (roster_bytes, roster_digest) = roster.canonical_bytes_and_digest(None).unwrap();
    tape.roster_raw_bytes = roster_bytes;
    let (mut commitment, _, _) =
        decode_commitment_strict(&tape.entries[0].commitment_raw_bytes).unwrap();
    commitment.roster_digest = roster_digest;
    let (commitment_bytes, commitment_digest) = commitment.canonical_bytes_and_digest().unwrap();
    tape.entries[0].commitment_raw_bytes = commitment_bytes;
    let mut witness: IntakeWitnessRecord =
        serde_json::from_slice(&tape.entries[0].witness_raw_bytes).unwrap();
    witness.commitment_digest = commitment_digest;
    let entry = &mut tape.entries[0];
    (entry.witness_raw_bytes, entry.time_evidence) = attest(&sk, &mut witness);
    let dir = tempdir().unwrap();
    let root = dir.path().join("store");
    let cut = EvidenceCutId::new("cut.replay.unsupported-rule").unwrap();
    let mut store =
        ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
    let before_head = store.head().clone();
    let before_journal = fs::read(root.join("journal.jsonl")).unwrap();
    let (snapshot, artifact) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let error = store
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-223", 4));
    assert_eq!(store.head(), &before_head);
    assert_eq!(
        fs::read(root.join("journal.jsonl")).unwrap(),
        before_journal
    );
    let reopened = ForecastTapeStore::open_existing(&root).unwrap();
    assert!(reopened.state().receipts.is_empty());
    assert_eq!(
        reopened.state().dispositions[&snapshot.opportunity],
        OpportunityDisposition::Pending
    );
}

#[test]
fn brier_exact_scores_registered_binary_events_and_preserves_vintages() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.brier.known-answers").unwrap();
    // Independent hand answers (plan §11.4, BD-050):
    // .90/.50, y=0: .81/.25 => -.56; y=1: .01/.25 => +.24.
    // .60/.80, y=1: .16/.04 => -.12. Revision is a separately frozen target.
    for (forecast, baseline, actual, edition, loss_f, loss_b, improvement) in [
        (
            (9, 10),
            (1, 2),
            0,
            "preliminary_first_print",
            (81, 100),
            (1, 4),
            (-14, 25),
        ),
        (
            (9, 10),
            (1, 2),
            1,
            "revised_print",
            (1, 100),
            (1, 4),
            (6, 25),
        ),
        (
            (3, 5),
            (4, 5),
            1,
            "preliminary_first_print",
            (4, 25),
            (1, 25),
            (-3, 25),
        ),
    ] {
        let forecast = ExactRatio::new_canonical(forecast.0, forecast.1).unwrap();
        let baseline = ExactRatio::new_canonical(baseline.0, baseline.1).unwrap();
        let tape = build_signed_brier_tape(&sk, &trust, json!(forecast), json!(baseline), edition);
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        let (snapshot, artifact) = make_snapshot_and_artifact(
            &sk,
            &trust,
            SnapshotSpec {
                edition,
                actual_scaled: actual,
                ..SnapshotSpec::bls_first_print()
            },
        );
        let receipt = store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap();
        assert!(receipt.scored);
        assert_eq!(receipt.closure, OpportunityDisposition::Resolved);
        let score = receipt.brier_score.as_ref().unwrap();
        assert_eq!(score.forecast_probability, forecast);
        assert_eq!(score.baseline_probability, baseline);
        assert_eq!(score.actual_outcome, actual == 1);
        assert_eq!(
            score.forecast_loss,
            ExactRatio::new_canonical(loss_f.0, loss_f.1).unwrap()
        );
        assert_eq!(
            score.baseline_loss,
            ExactRatio::new_canonical(loss_b.0, loss_b.1).unwrap()
        );
        assert_eq!(
            score.improvement,
            ExactRatio::new_canonical(improvement.0, improvement.1).unwrap()
        );
        assert!(receipt.forecast_value_scaled.is_none());
        assert!(receipt.baseline_value_scaled.is_none());
        assert!(receipt.actual_value_scaled.is_none());
        assert!(receipt.abs_error_forecast_scaled.is_none());
        assert!(receipt.abs_error_baseline_scaled.is_none());
        assert!(receipt.crps_score.is_none());
        assert!(
            serde_json::to_value(&receipt)
                .unwrap()
                .get("crps_score")
                .is_none()
        );
        let reopened = ForecastTapeStore::open_existing(&root).unwrap();
        assert_eq!(reopened.state().receipts[&snapshot.opportunity], receipt);
        let verified =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        assert_eq!(verified.head(), store.head());
    }
}

#[test]
fn brier_probability_import_rejects_malformed_or_out_of_range_values_without_writes() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.brier.invalid-probability").unwrap();
    for invalid in [
        json!({"num":"-1", "den":"10"}),
        json!({"num":"11", "den":"10"}),
        json!({"num":"1", "den":"0"}),
        json!({"num":"2", "den":"4"}),
        json!({"num":"0", "den":"10"}),
        json!({"num":1, "den":"2"}),
        json!(0.5),
        Value::Null,
    ] {
        for invalid_baseline in [false, true] {
            let valid = json!({"num":"1", "den":"2"});
            let (forecast, baseline) = if invalid_baseline {
                (valid, invalid.clone())
            } else {
                (invalid.clone(), valid)
            };
            let tape =
                build_signed_brier_tape(&sk, &trust, forecast, baseline, "preliminary_first_print");
            let dir = tempdir().unwrap();
            let root = dir.path().join("store");
            let error =
                ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None)
                    .unwrap_err();
            assert!(matches!(
                error.code(),
                "FQUARRY-REF-222" | "FQUARRY-REF-491"
            ));
            assert_eq!(error.exit_code(), 8);
            assert!(
                !root.exists(),
                "invalid probability must fail before creating the store"
            );
        }
    }
    for bytes in [
        br#"{"median_scaled":"1"}"#.as_slice(),
        br#"{"probability":{"num":"1","den":"2"},"threshold":"100"}"#.as_slice(),
    ] {
        assert!(
            decode_committed_probability(bytes, StreamRole::Distribution, "RL-AGG-03").is_err()
        );
    }
}

#[test]
fn brier_rejects_wrong_vintage_nonbinary_outcomes_and_overflow_before_append() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.brier.refusals").unwrap();
    let half = ExactRatio::new_canonical(1, 2).unwrap();
    let tiny = ExactRatio::new_canonical(1, 1u128 << 64).unwrap();
    for (forecast, actual, edition) in [
        (half, 1, "revised_print"),
        (half, -1, "preliminary_first_print"),
        (half, 2, "preliminary_first_print"),
        (tiny, 0, "preliminary_first_print"),
    ] {
        let tape = build_signed_brier_tape(
            &sk,
            &trust,
            json!(forecast),
            json!(half),
            "preliminary_first_print",
        );
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        let before_head = store.head().clone();
        let before_journal = fs::read(root.join("journal.jsonl")).unwrap();
        let object_count = fs::read_dir(root.join("cas/objects")).unwrap().count();
        let exchange_count = fs::read_dir(root.join("cas/exchanges")).unwrap().count();
        let (snapshot, artifact) = make_snapshot_and_artifact(
            &sk,
            &trust,
            SnapshotSpec {
                actual_scaled: actual,
                edition,
                ..SnapshotSpec::bls_first_print()
            },
        );
        let error = store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));
        assert_eq!(store.head(), &before_head);
        assert_eq!(
            fs::read(root.join("journal.jsonl")).unwrap(),
            before_journal
        );
        assert_eq!(
            fs::read_dir(root.join("cas/objects")).unwrap().count(),
            object_count
        );
        assert_eq!(
            fs::read_dir(root.join("cas/exchanges")).unwrap().count(),
            exchange_count
        );
        let reopened = ForecastTapeStore::open_existing(&root).unwrap();
        assert!(reopened.state().receipts.is_empty());
        assert_eq!(
            reopened.state().dispositions[&snapshot.opportunity],
            OpportunityDisposition::Pending
        );
    }

    let tape = build_signed_brier_tape(
        &sk,
        &trust,
        json!({"num":"3","den":"5"}),
        json!({"num":"4","den":"5"}),
        "preliminary_first_print",
    );
    let dir = tempdir().unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
    let error = import_day1_tape_into_cas(
        &cas,
        &tape,
        &trust,
        &cut,
        Some(("opp.bls.wpu1321.2026-12", "alternate_probability_30")),
        false,
        None,
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-221", 6));

    // 1/2^63 squared fits exactly; 1/2^64 squared cannot fit a u128 denominator.
    let zero = ExactRatio::new_canonical(0, 1).unwrap();
    let representable = score_brier_exact(
        ExactRatio::new_canonical(1, 1u128 << 63).unwrap(),
        zero,
        0,
        "RL-AGG-03",
    )
    .unwrap();
    assert_eq!(
        representable.forecast_loss,
        ExactRatio::new_canonical(1, 1u128 << 126).unwrap()
    );
    assert_eq!(
        representable.improvement,
        ExactRatio::new_canonical(-1, 1u128 << 126).unwrap()
    );
    // Each loss fits, but their reduced difference requires a denominator wider than u128.
    let error = score_brier_exact(
        ExactRatio::new_canonical(1, (1u128 << 63) - 1).unwrap(),
        ExactRatio::new_canonical(1, (1u128 << 63) + 1).unwrap(),
        0,
        "RL-AGG-03",
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));
}

#[test]
fn brier_replay_recomputes_probabilities_outcome_and_losses_after_rehash() {
    let (sk, trust) = fixture_keypair();
    let tape = build_signed_brier_tape(
        &sk,
        &trust,
        json!({"num":"9","den":"10"}),
        json!({"num":"1","den":"2"}),
        "preliminary_first_print",
    );
    let cut = EvidenceCutId::new("cut.brier.replay").unwrap();
    let (snapshot, artifact) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            actual_scaled: 0,
            ..SnapshotSpec::bls_first_print()
        },
    );
    for (field, forged) in [
        ("forecast_probability", json!({"num":"1","den":"2"})),
        ("baseline_probability", json!({"num":"3","den":"5"})),
        ("actual_outcome", json!(true)),
        ("forecast_loss", json!({"num":"0","den":"1"})),
        ("baseline_loss", json!({"num":"1","den":"1"})),
        ("improvement", json!({"num":"14","den":"25"})),
        ("missing_score", Value::Null),
        ("mixed_mae_score", json!("81")),
        (
            "mixed_crps_score",
            json!({
                "actual_value_scaled":"0",
                "forecast_loss_scaled":{"num":"0","den":"1"},
                "baseline_loss_scaled":{"num":"0","den":"1"},
                "improvement_scaled":{"num":"0","den":"1"}
            }),
        ),
    ] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap();
        assert!(ForecastTapeStore::open_existing(&root).is_ok());
        rewrite_forecast_journal(&root, |frames| {
            let receipt = &mut frames[1]["event"]["receipt"];
            match field {
                "missing_score" => {
                    receipt.as_object_mut().unwrap().remove("brier_score");
                }
                "mixed_mae_score" => receipt["abs_error_forecast_scaled"] = forged,
                "mixed_crps_score" => receipt["crps_score"] = forged,
                _ => receipt["brier_score"][field] = forged,
            }
        });
        let error = ForecastTapeStore::open_existing(&root).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{field}"
        );
    }
}

#[test]
fn crps_import_refuses_invalid_weights_shapes_and_support_without_writes() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.crps.invalid-distribution").unwrap();
    let valid = json!(discrete_forecast(&[(0, 1, 1)]));
    let valid_atom = valid["atoms"][0].clone();
    let mut invalid = vec![
        json!({"atoms":[]}),
        json!({"atoms":[valid_atom.clone()], "unit":"index_points"}),
        json!({"atoms":[{"value_scaled":"0","weight":{"num":"1","den":"1"},"median_scaled":"0"}]}),
        json!([[valid_atom]]),
        json!({"atoms":[["0",{"num":"1","den":"1"}]]}),
        json!({"atoms":[{"value_scaled":"0","weight":["1","1"]}]}),
    ];
    for weight in [
        json!({"num":"0","den":"1"}),
        json!({"num":"-1","den":"1"}),
        json!({"num":"2","den":"1"}),
        json!({"num":"1","den":"2"}),
        json!({"num":"1","den":"0"}),
        json!({"num":"2","den":"4"}),
        json!({"num":1,"den":"1"}),
        json!({"num":"1","den":"1","extra":true}),
        json!(0.5),
    ] {
        invalid.push(json!({"atoms":[{"value_scaled":"0","weight":weight}]}));
    }
    for value in [json!("-0"), json!("01"), json!(0), json!(0.5)] {
        invalid.push(json!({"atoms":[{"value_scaled":value,"weight":{"num":"1","den":"1"}}]}));
    }
    let over_limit = MAX_CRPS_ATOMS + 1;
    let many_atoms = vec![
        json!({"value_scaled":"0","weight":{"num":"1","den":over_limit.to_string()}});
        over_limit
    ];
    invalid.push(json!({"atoms":many_atoms}));
    for invalid_distribution in invalid {
        for invalid_baseline in [false, true] {
            let (forecast, baseline) = if invalid_baseline {
                (valid.clone(), invalid_distribution.clone())
            } else {
                (invalid_distribution.clone(), valid.clone())
            };
            let tape =
                build_signed_crps_tape(&sk, &trust, forecast, baseline, "preliminary_first_print");
            let dir = tempdir().unwrap();
            let root = dir.path().join("store");
            let error =
                ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None)
                    .unwrap_err();
            assert!(matches!(
                error.code(),
                "FQUARRY-REF-222" | "FQUARRY-REF-491"
            ));
            assert_eq!(error.exit_code(), 8);
            assert!(
                !root.exists(),
                "invalid distribution must fail before creating the store"
            );
        }
    }
    let duplicate_key =
        br#"{"atoms":[{"value_scaled":"0","value_scaled":"1","weight":{"num":"1","den":"1"}}]}"#;
    assert!(
        decode_committed_discrete_distribution(
            duplicate_key,
            StreamRole::Distribution,
            "RL-AGG-03",
        )
        .is_err()
    );
    // Public typed construction cannot bypass the same weight/count checks.
    for forecast in [
        discrete_forecast(&[]),
        discrete_forecast(&[(0, 0, 1), (1, 1, 1)]),
        discrete_forecast(&[(0, -1, 1), (1, 2, 1)]),
        discrete_forecast(&[(0, 1, 2)]),
        discrete_forecast(&vec![(0, 1, over_limit as u128); over_limit]),
    ] {
        assert!(
            score_crps_exact(&forecast, &discrete_forecast(&[(0, 1, 1)]), 0, "RL-AGG-03").is_err()
        );
    }
}

#[test]
fn crps_resolves_pinned_distributions_and_replays_each_frozen_vintage() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.crps.resolve").unwrap();
    for edition in ["preliminary_first_print", "revised_print"] {
        let tape = build_signed_crps_tape(
            &sk,
            &trust,
            json!(discrete_forecast(&[(0, 1, 2), (2, 1, 2)])),
            json!(discrete_forecast(&[(2, 1, 1)])),
            edition,
        );
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        let (snapshot, artifact) = make_snapshot_and_artifact(
            &sk,
            &trust,
            SnapshotSpec {
                actual_scaled: 1,
                edition,
                ..SnapshotSpec::bls_first_print()
            },
        );
        assert!(
            store
                .discrete_calibration(&snapshot.opportunity)
                .unwrap()
                .is_none()
        );
        let head_before_outcome = store.head().clone();
        let before_outcome = store.committed_summary(&snapshot.opportunity).unwrap();
        let committed = before_outcome.as_ref().unwrap();
        assert_eq!(
            (
                committed.forecast.lowest_scaled.0,
                committed.forecast.median_scaled.0,
                committed.forecast.highest_scaled.0,
            ),
            (0, 0, 2)
        );
        assert_eq!(committed.baseline.median_scaled.0, 2);
        assert_eq!(store.head(), &head_before_outcome);
        assert!(
            store
                .committed_summary("not.in.the.roster")
                .unwrap()
                .is_none()
        );
        let receipt = store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap();
        assert!(receipt.scored);
        assert_eq!(receipt.closure, OpportunityDisposition::Resolved);
        assert_eq!(receipt.edition, edition);
        assert_eq!(
            store.state().registrations[&snapshot.opportunity].unit,
            "index_points"
        );
        let score = receipt.crps_score.as_ref().unwrap();
        assert_eq!(score.actual_value_scaled, ExactI128(1));
        assert_eq!(
            score.forecast_loss_scaled,
            ExactRatio::new_canonical(1, 2).unwrap()
        );
        assert_eq!(
            score.baseline_loss_scaled,
            ExactRatio::new_canonical(1, 1).unwrap()
        );
        assert_eq!(
            score.improvement_scaled,
            ExactRatio::new_canonical(1, 2).unwrap()
        );
        assert!(receipt.brier_score.is_none());
        let wire = serde_json::to_value(&receipt).unwrap();
        assert!(wire.get("brier_score").is_none());
        assert_eq!(wire["crps_score"]["actual_value_scaled"], json!("1"));
        for field in [
            "forecast_value_scaled",
            "baseline_value_scaled",
            "actual_value_scaled",
            "abs_error_forecast_scaled",
            "abs_error_baseline_scaled",
        ] {
            assert_eq!(wire[field], Value::Null);
        }
        let reopened = ForecastTapeStore::open_existing(&root).unwrap();
        assert_eq!(reopened.state().receipts[&snapshot.opportunity], receipt);
        let head_before_read = reopened.head().clone();
        let calibration = reopened
            .discrete_calibration(&snapshot.opportunity)
            .unwrap()
            .unwrap();
        assert_eq!(calibration.actual_value_scaled, ExactI128(1));
        assert_eq!(
            calibration.forecast.pit_lower,
            ExactRatio::new_canonical(1, 2).unwrap()
        );
        assert_eq!(
            calibration.forecast.pit_upper,
            ExactRatio::new_canonical(1, 2).unwrap()
        );
        for (interval, baseline_score) in calibration.forecast.intervals.iter().zip([4, 10, 40]) {
            assert_eq!((interval.lower_scaled.0, interval.upper_scaled.0), (0, 2));
            assert!(interval.covered);
            assert_eq!(interval.width_scaled.0, 2);
            assert_eq!(interval.interval_score_scaled.0, 2);
            let baseline = calibration
                .baseline
                .intervals
                .iter()
                .find(|other| other.nominal_coverage == interval.nominal_coverage)
                .unwrap();
            assert!(!baseline.covered);
            assert_eq!(baseline.width_scaled.0, 0);
            assert_eq!(baseline.interval_score_scaled.0, baseline_score);
        }
        assert_eq!(reopened.head(), &head_before_read);
        assert_eq!(
            store.discrete_calibration(&snapshot.opportunity).unwrap(),
            Some(calibration)
        );
        // The commitment reads the same before and after its outcome: F(0) is 1/2 exactly, so the median is 0.
        assert_eq!(
            reopened.committed_summary(&snapshot.opportunity).unwrap(),
            before_outcome
        );
        let verified =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        assert_eq!(verified.head(), store.head());
    }
}

#[test]
fn discrete_calibration_has_exact_quantile_ties_coverage_and_pit_bounds() {
    // Equal mass at 10, 20, 30 and 40, supplied out of order with split mass at 10.
    // Q(.25)=10 and Q(.75)=30 exactly. At y=35 the 50% interval score is 20+4*5=40.
    let forecast = discrete_forecast(&[(40, 1, 4), (10, 1, 8), (30, 1, 4), (20, 1, 4), (10, 1, 8)]);
    let diagnostic = diagnose_discrete_forecast(&forecast, 35, "RL-AGG-03").unwrap();
    let expected = [
        (1, 2, 10, 30, 20, 40, false),
        (4, 5, 10, 40, 30, 30, true),
        (19, 20, 10, 40, 30, 30, true),
    ];
    for (interval, (num, den, lower, upper, width, score, covered)) in
        diagnostic.intervals.iter().zip(expected)
    {
        assert_eq!(
            interval.nominal_coverage,
            ExactRatio::new_canonical(num, den).unwrap()
        );
        assert_eq!(
            (interval.lower_scaled.0, interval.upper_scaled.0),
            (lower, upper)
        );
        assert_eq!(interval.width_scaled.0, width);
        assert_eq!(interval.interval_score_scaled.0, score);
        assert_eq!(interval.covered, covered);
    }
    assert_eq!(
        diagnostic.pit_lower,
        ExactRatio::new_canonical(3, 4).unwrap()
    );
    assert_eq!(
        diagnostic.pit_upper,
        ExactRatio::new_canonical(3, 4).unwrap()
    );

    let at_endpoint = diagnose_discrete_forecast(&forecast, 30, "RL-AGG-03").unwrap();
    assert!(at_endpoint.intervals[0].covered);
    assert_eq!(at_endpoint.intervals[0].interval_score_scaled.0, 20);
    assert_eq!(
        at_endpoint.pit_lower,
        ExactRatio::new_canonical(1, 2).unwrap()
    );
    assert_eq!(
        at_endpoint.pit_upper,
        ExactRatio::new_canonical(3, 4).unwrap()
    );
    let coalesced = discrete_forecast(&[(10, 1, 4), (20, 1, 4), (30, 1, 4), (40, 1, 4)]);
    assert_eq!(
        diagnostic,
        diagnose_discrete_forecast(&coalesced, 35, "RL-AGG-03").unwrap()
    );
}

#[test]
fn forecast_summary_takes_the_lower_value_at_an_exact_tie() {
    // Masses 1/10, 3/20, 1/4, 1/4 and 1/4 at 10, 20, 30, 40 and 50, the first of them split and out of order.
    // F = 1/10, 1/4, 1/2, 3/4, 1. So Q(.5)=30, Q(.25)=20, Q(.75)=40, Q(.1)=10, Q(.9)=50, Q(.025)=10, Q(.975)=50;
    // the first four are exact ties.
    let forecast = discrete_forecast(&[
        (50, 1, 4),
        (10, 1, 20),
        (30, 1, 4),
        (20, 3, 20),
        (10, 1, 20),
        (40, 1, 4),
    ]);
    let summary = summarize_discrete_forecast(&forecast, "RL-AGG-03").unwrap();
    assert_eq!(summary.distinct_values, 5);
    assert_eq!(
        (
            summary.lowest_scaled.0,
            summary.median_scaled.0,
            summary.highest_scaled.0
        ),
        (10, 30, 50)
    );
    for (range, (num, den, lower, upper)) in
        summary
            .central_ranges
            .iter()
            .zip([(1, 2, 20, 40), (4, 5, 10, 50), (19, 20, 10, 50)])
    {
        assert_eq!(
            range.nominal_coverage,
            ExactRatio::new_canonical(num, den).unwrap()
        );
        assert_eq!((range.lower_scaled.0, range.upper_scaled.0), (lower, upper));
    }
    assert!(summarize_discrete_forecast(&discrete_forecast(&[]), "RL-AGG-03").is_err());
}

#[test]
fn discrete_calibration_keeps_atom_pit_intervals_and_two_sided_penalties() {
    let forecast = discrete_forecast(&[(0, 1, 1)]);
    for (actual, pit_lower, pit_upper) in [(-1, 0, 0), (0, 0, 1), (1, 1, 1)] {
        let diagnostic = diagnose_discrete_forecast(&forecast, actual, "RL-AGG-03").unwrap();
        assert_eq!(
            diagnostic.pit_lower,
            ExactRatio::new_canonical(pit_lower, 1).unwrap()
        );
        assert_eq!(
            diagnostic.pit_upper,
            ExactRatio::new_canonical(pit_upper, 1).unwrap()
        );
        for (interval, multiplier) in diagnostic.intervals.iter().zip([4, 10, 40]) {
            assert_eq!((interval.lower_scaled.0, interval.upper_scaled.0), (0, 0));
            assert_eq!(interval.width_scaled.0, 0);
            assert_eq!(interval.covered, actual == 0);
            assert_eq!(
                interval.interval_score_scaled.0,
                if actual == 0 { 0 } else { multiplier }
            );
        }
    }
}

#[test]
fn discrete_calibration_quantiles_do_not_round_weights_to_floating_point() {
    // This first CDF step is strictly below .25, but f64 would round it to .25.
    let den = 1u128 << 100;
    let left = (den / 4 - 1) as i128;
    let right = (3 * den / 4 + 1) as i128;
    let forecast = discrete_forecast(&[(0, left, den), (10, right, den)]);
    let diagnostic = diagnose_discrete_forecast(&forecast, 0, "RL-AGG-03").unwrap();
    assert_eq!(diagnostic.intervals[0].lower_scaled.0, 10);
    assert_eq!(diagnostic.intervals[0].upper_scaled.0, 10);
    assert_eq!(diagnostic.intervals[0].interval_score_scaled.0, 40);
    assert!(!diagnostic.intervals[0].covered);
    assert_eq!(diagnostic.intervals[1].lower_scaled.0, 0);
    assert_eq!(diagnostic.intervals[1].upper_scaled.0, 10);
    assert_eq!(
        diagnostic.pit_upper,
        ExactRatio::reduced(left, den).unwrap()
    );
}

#[test]
fn discrete_calibration_preserves_full_i128_width_and_refuses_score_overflow() {
    let spanning = discrete_forecast(&[(i128::MIN, 1, 2), (i128::MAX, 1, 2)]);
    let diagnostic = diagnose_discrete_forecast(&spanning, 0, "RL-AGG-03").unwrap();
    for interval in diagnostic.intervals {
        assert_eq!(interval.lower_scaled.0, i128::MIN);
        assert_eq!(interval.upper_scaled.0, i128::MAX);
        assert_eq!(interval.width_scaled.0, u128::MAX);
        assert_eq!(interval.interval_score_scaled.0, u128::MAX);
        assert!(interval.covered);
    }
    let point = discrete_forecast(&[(i128::MIN, 1, 1)]);
    let err = diagnose_discrete_forecast(&point, i128::MAX, "RL-AGG-03").unwrap_err();
    assert_eq!((err.code(), err.exit_code()), ("FQUARRY-REF-222", 8));
    assert!(err.message().contains("u128 score range"));
}

#[test]
fn crps_rejects_wrong_vintage_actual_mismatch_and_overflow_before_publication() {
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.crps.atomic-refusals").unwrap();
    let half = discrete_forecast(&[(0, 1, 2), (2, 1, 2)]);
    let tiny_den = 1u128 << 64;
    for (forecast, actual, edition, declared_actual) in [
        (half.clone(), 1, "revised_print", None),
        (half.clone(), 1, "preliminary_first_print", Some(2)),
        (
            discrete_forecast(&[(i128::MIN, 1, 1)]),
            i128::MAX,
            "preliminary_first_print",
            None,
        ),
        (
            discrete_forecast(&[(0, 1, tiny_den), (1, (tiny_den - 1) as i128, tiny_den)]),
            1,
            "preliminary_first_print",
            None,
        ),
    ] {
        let tape = build_signed_crps_tape(
            &sk,
            &trust,
            json!(forecast),
            json!(discrete_forecast(&[(2, 1, 1)])),
            "preliminary_first_print",
        );
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        let before_head = store.head().clone();
        let before_journal = fs::read(root.join("journal.jsonl")).unwrap();
        let object_count = fs::read_dir(root.join("cas/objects")).unwrap().count();
        let exchange_count = fs::read_dir(root.join("cas/exchanges")).unwrap().count();
        let (mut snapshot, artifact) = make_snapshot_and_artifact(
            &sk,
            &trust,
            SnapshotSpec {
                actual_scaled: actual,
                edition,
                ..SnapshotSpec::bls_first_print()
            },
        );
        if let Some(declared) = declared_actual {
            snapshot.actual_value_scaled = Some(declared);
        }
        let error = store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));
        assert_eq!(store.head(), &before_head);
        assert_eq!(
            fs::read(root.join("journal.jsonl")).unwrap(),
            before_journal
        );
        assert_eq!(
            fs::read_dir(root.join("cas/objects")).unwrap().count(),
            object_count
        );
        assert_eq!(
            fs::read_dir(root.join("cas/exchanges")).unwrap().count(),
            exchange_count
        );
        let reopened = ForecastTapeStore::open_existing(&root).unwrap();
        assert!(reopened.state().receipts.is_empty());
        assert_eq!(
            reopened.state().dispositions[&snapshot.opportunity],
            OpportunityDisposition::Pending
        );
    }

    let tape = build_signed_crps_tape(
        &sk,
        &trust,
        json!(half),
        json!(discrete_forecast(&[(2, 1, 1)])),
        "preliminary_first_print",
    );
    let dir = tempdir().unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
    let error = import_day1_tape_into_cas(
        &cas,
        &tape,
        &trust,
        &cut,
        Some(("opp.bls.wpu1321.2026-12", "different_discrete_baseline")),
        false,
        None,
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-221", 6));
    assert_eq!(
        fs::read_dir(dir.path().join("cas/objects"))
            .unwrap()
            .count(),
        0
    );
    assert_eq!(
        fs::read_dir(dir.path().join("cas/exchanges"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn crps_replay_recomputes_losses_and_rejects_mixed_score_fields_after_rehash() {
    let (sk, trust) = fixture_keypair();
    let tape = build_signed_crps_tape(
        &sk,
        &trust,
        json!(discrete_forecast(&[(0, 1, 2), (2, 1, 2)])),
        json!(discrete_forecast(&[(2, 1, 1)])),
        "preliminary_first_print",
    );
    let cut = EvidenceCutId::new("cut.crps.replay").unwrap();
    let (snapshot, artifact) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            actual_scaled: 1,
            ..SnapshotSpec::bls_first_print()
        },
    );
    let half = ExactRatio::new_canonical(1, 2).unwrap();
    let brier = json!(score_brier_exact(half, half, 1, "RL-AGG-03").unwrap());
    for (field, forged) in [
        ("actual_value_scaled", json!("2")),
        ("forecast_loss_scaled", json!({"num":"0","den":"1"})),
        ("baseline_loss_scaled", json!({"num":"2","den":"1"})),
        ("improvement_scaled", json!({"num":"-1","den":"2"})),
        ("missing_score", Value::Null),
        (
            "positional_score",
            json!([
                "1", {"num":"1","den":"2"}, {"num":"1","den":"1"},
                {"num":"1","den":"2"}
            ]),
        ),
        ("mixed_mae_score", json!("1")),
        ("mixed_brier_score", brier),
    ] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("store");
        let mut store =
            ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None).unwrap();
        store
            .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
            .unwrap();
        assert!(ForecastTapeStore::open_existing(&root).is_ok());
        rewrite_forecast_journal(&root, |frames| {
            let receipt = &mut frames[1]["event"]["receipt"];
            match field {
                "missing_score" => {
                    receipt.as_object_mut().unwrap().remove("crps_score");
                }
                "mixed_mae_score" => receipt["actual_value_scaled"] = forged,
                "positional_score" => receipt["crps_score"] = forged,
                "mixed_brier_score" => receipt["brier_score"] = forged,
                _ => receipt["crps_score"][field] = forged,
            }
        });
        let error = ForecastTapeStore::open_existing(&root).unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code()),
            ("FQUARRY-REF-222", 8),
            "{field}"
        );
    }
}

#[test]
fn crps_known_answers_and_point_masses_keep_the_frozen_scaled_unit() {
    // Pairwise hand answers, independent of the CDF-gap implementation:
    // E|X-y| - sum_{i<j} w_i w_j |x_i-x_j|.
    for (atoms, actual, baseline, loss, improvement) in [
        (vec![(0, 1, 2), (2, 1, 2)], 1, 2, (1, 2), (1, 2)),
        (vec![(0, 1, 4), (4, 3, 4)], 1, 2, (7, 4), (-3, 4)),
        (vec![(0, 1, 3), (3, 2, 3)], 2, 1, (2, 3), (1, 3)),
        (vec![(0, 1, 2), (2, 1, 2)], 5, 5, (7, 2), (-7, 2)),
        (vec![(0, 1, 2), (2, 1, 2)], -1, -1, (3, 2), (-3, 2)),
    ] {
        let score = score_crps_exact(
            &discrete_forecast(&atoms),
            &discrete_forecast(&[(baseline, 1, 1)]),
            actual,
            "RL-AGG-03",
        )
        .unwrap();
        assert_eq!(score.actual_value_scaled, ExactI128(actual));
        assert_eq!(
            score.forecast_loss_scaled,
            ExactRatio::new_canonical(loss.0, loss.1).unwrap()
        );
        assert_eq!(
            score.baseline_loss_scaled,
            ExactRatio::new_canonical((baseline - actual).abs(), 1).unwrap()
        );
        assert_eq!(
            score.improvement_scaled,
            ExactRatio::new_canonical(improvement.0, improvement.1).unwrap()
        );
    }
    for (point, actual) in [(7, -5), (-8, 2), (0, 0), (i128::MIN + 7, i128::MIN)] {
        let score = score_crps_exact(
            &discrete_forecast(&[(point, 1, 1)]),
            &discrete_forecast(&[(actual, 1, 1)]),
            actual,
            "RL-AGG-03",
        )
        .unwrap();
        assert_eq!(
            score.forecast_loss_scaled,
            ExactRatio::new_canonical(i128::try_from(point.abs_diff(actual)).unwrap(), 1).unwrap()
        );
    }

    let raw = br#"{"atoms":[{"value_scaled":"2","weight":{"num":"1","den":"4"}},{"value_scaled":"0","weight":{"num":"1","den":"2"}},{"value_scaled":"2","weight":{"num":"1","den":"4"}}]}"#;
    let decoded =
        decode_committed_discrete_distribution(raw, StreamRole::Distribution, "RL-AGG-03").unwrap();
    assert_eq!(decoded, discrete_forecast(&[(0, 1, 2), (2, 1, 2)]));
}

#[test]
fn crps_cross_cancels_unsigned_gaps_and_enforces_exact_representation_limits() {
    let wide_den = 1u128 << 100;
    let wide_value = i128::try_from(wide_den).unwrap();
    for (forecast, actual, expected) in [
        (
            discrete_forecast(&[(0, 1, wide_den), (wide_value, wide_value - 1, wide_den)]),
            wide_value,
            ExactRatio::new_canonical(1, wide_den).unwrap(),
        ),
        (
            discrete_forecast(&[(i128::MIN, 1, 2), (0, 1, 2)]),
            0,
            ExactRatio::new_canonical(1i128 << 125, 1).unwrap(),
        ),
        (
            discrete_forecast(&[(i128::MIN, 1, 3), (i128::MAX, 2, 3)]),
            i128::MAX,
            ExactRatio::new_canonical(i128::try_from(u128::MAX / 3).unwrap(), 3).unwrap(),
        ),
    ] {
        let score = score_crps_exact(
            &forecast,
            &discrete_forecast(&[(actual, 1, 1)]),
            actual,
            "RL-AGG-03",
        )
        .unwrap();
        assert_eq!(score.forecast_loss_scaled, expected);
    }

    let tiny_den = 1u128 << 64;
    for (forecast, actual) in [
        (
            discrete_forecast(&[(i128::MIN, 1, 2), (i128::MAX, 1, 2)]),
            i128::MAX,
        ),
        (
            discrete_forecast(&[(0, 1, tiny_den), (1, (tiny_den - 1) as i128, tiny_den)]),
            1,
        ),
        (discrete_forecast(&[(i128::MIN, 1, 1)]), i128::MAX),
    ] {
        let error = score_crps_exact(
            &forecast,
            &discrete_forecast(&[(actual, 1, 1)]),
            actual,
            "RL-AGG-03",
        )
        .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));
    }
    // Both losses fit, but the exact improvement denominator does not.
    let d1 = (1u128 << 63) - 1;
    let d2 = (1u128 << 63) + 1;
    let error = score_crps_exact(
        &discrete_forecast(&[(0, 1, d1), (1, (d1 - 1) as i128, d1)]),
        &discrete_forecast(&[(0, 1, d2), (1, (d2 - 1) as i128, d2)]),
        1,
        "RL-AGG-03",
    )
    .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));

    let count = MAX_CRPS_ATOMS as i128;
    let atoms: Vec<_> = (0..count).map(|value| (value, 1, count as u128)).collect();
    let score = score_crps_exact(
        &discrete_forecast(&atoms),
        &discrete_forecast(&[(0, 1, 1)]),
        0,
        "RL-AGG-03",
    )
    .unwrap();
    // Uniform masses at 0..n-1 have E[X]=(n-1)/2 and pair penalty=(n²-1)/(6n).
    assert_eq!(
        score.forecast_loss_scaled,
        ExactRatio::reduced(2 * count * count - 3 * count + 1, (6 * count) as u128).unwrap()
    );
}

proptest! {
    #[test]
    fn discrete_calibration_matches_expanded_empirical_ranks_and_affine_units(
        points in prop::collection::vec((-100i128..=100, 1i128..=20), 1..9),
        actual in -100i128..=100,
        translation in -100i128..=100,
        scale in 1i128..=10,
    ) {
        let mass: i128 = points.iter().map(|(_, weight)| *weight).sum();
        let atoms: Vec<_> = points.iter()
            .map(|&(value, weight)| (value, weight, mass as u128)).collect();
        let diagnostic = diagnose_discrete_forecast(
            &discrete_forecast(&atoms), actual, "RL-AGG-03",
        ).unwrap();
        // Independent oracle: expand integer multiplicities into an ordinary sorted sample.
        let mut sample: Vec<_> = points.iter()
            .flat_map(|&(value, weight)| std::iter::repeat_n(value, weight as usize)).collect();
        sample.sort_unstable();
        let quantile = |num: u128| {
            let rank = (sample.len() as u128 * num).div_ceil(200);
            sample[rank as usize - 1]
        };
        for (interval, level) in diagnostic.intervals.iter().zip([50, 80, 95]) {
            prop_assert_eq!(interval.lower_scaled.0, quantile(100 - level));
            prop_assert_eq!(interval.upper_scaled.0, quantile(100 + level));
        }
        let below = sample.iter().filter(|&&value| value < actual).count() as i128;
        let at_or_below = sample.iter().filter(|&&value| value <= actual).count() as i128;
        prop_assert_eq!(diagnostic.pit_lower, ExactRatio::reduced(below, mass as u128).unwrap());
        prop_assert_eq!(diagnostic.pit_upper, ExactRatio::reduced(at_or_below, mass as u128).unwrap());

        let transformed: Vec<_> = atoms.iter()
            .map(|&(value, num, den)| (value * scale + translation, num, den)).collect();
        let affine = diagnose_discrete_forecast(
            &discrete_forecast(&transformed), actual * scale + translation, "RL-AGG-03",
        ).unwrap();
        prop_assert_eq!(affine.pit_lower, diagnostic.pit_lower);
        prop_assert_eq!(affine.pit_upper, diagnostic.pit_upper);
        for (original, changed) in diagnostic.intervals.iter().zip(&affine.intervals) {
            prop_assert_eq!(changed.lower_scaled.0, original.lower_scaled.0 * scale + translation);
            prop_assert_eq!(changed.upper_scaled.0, original.upper_scaled.0 * scale + translation);
            prop_assert_eq!(changed.covered, original.covered);
            prop_assert_eq!(changed.width_scaled.0, original.width_scaled.0 * scale as u128);
            prop_assert_eq!(changed.interval_score_scaled.0, original.interval_score_scaled.0 * scale as u128);
        }
    }

    #[test]
    fn crps_matches_independent_pairwise_mass_formula_and_unit_transformations(
        points in prop::collection::vec((-100i128..=100, 1i128..=20), 1..9),
        actual in -100i128..=100,
        baseline in -100i128..=100,
        translation in -100i128..=100,
        scale in 1i128..=10,
    ) {
        let mass: i128 = points.iter().map(|(_, weight)| *weight).sum();
        let atoms: Vec<_> = points.iter().map(|&(value, weight)| (value, weight, mass as u128)).collect();
        let forecast = discrete_forecast(&atoms);
        let base = discrete_forecast(&[(baseline, 1, 1)]);
        let score = score_crps_exact(&forecast, &base, actual, "RL-AGG-03").unwrap();
        let absolute: i128 = points.iter().map(|&(value, weight)| weight * (value - actual).abs()).sum();
        let mut pairs = 0i128;
        for (i, &(left, left_mass)) in points.iter().enumerate() {
            for &(right, right_mass) in &points[i + 1..] {
                pairs += left_mass * right_mass * (left - right).abs();
            }
        }
        let numerator = mass * absolute - pairs;
        let denominator = (mass * mass) as u128;
        let baseline_numerator = (baseline - actual).abs() * mass * mass;
        prop_assert_eq!(score.forecast_loss_scaled, ExactRatio::reduced(numerator, denominator).unwrap());
        prop_assert_eq!(score.baseline_loss_scaled, ExactRatio::reduced(baseline_numerator, denominator).unwrap());
        prop_assert_eq!(score.improvement_scaled, ExactRatio::reduced(baseline_numerator - numerator, denominator).unwrap());

        let mut reversed = forecast.clone();
        reversed.atoms.reverse();
        prop_assert_eq!(&score, &score_crps_exact(&reversed, &base, actual, "RL-AGG-03").unwrap());
        let shifted: Vec<_> = atoms.iter().map(|&(value, num, den)| (value + translation, num, den)).collect();
        let translated = score_crps_exact(
            &discrete_forecast(&shifted),
            &discrete_forecast(&[(baseline + translation, 1, 1)]),
            actual + translation,
            "RL-AGG-03",
        ).unwrap();
        prop_assert_eq!(translated.forecast_loss_scaled, score.forecast_loss_scaled);
        prop_assert_eq!(translated.baseline_loss_scaled, score.baseline_loss_scaled);
        prop_assert_eq!(translated.improvement_scaled, score.improvement_scaled);
        let scaled: Vec<_> = atoms.iter().map(|&(value, num, den)| (value * scale, num, den)).collect();
        let rescaled = score_crps_exact(
            &discrete_forecast(&scaled),
            &discrete_forecast(&[(baseline * scale, 1, 1)]),
            actual * scale,
            "RL-AGG-03",
        ).unwrap();
        prop_assert_eq!(rescaled.forecast_loss_scaled, ExactRatio::reduced(numerator * scale, denominator).unwrap());
        prop_assert_eq!(rescaled.baseline_loss_scaled, ExactRatio::reduced(baseline_numerator * scale, denominator).unwrap());
        prop_assert_eq!(rescaled.improvement_scaled, ExactRatio::reduced((baseline_numerator - numerator) * scale, denominator).unwrap());
    }
}

#[test]
fn mae_resolution_retains_legacy_canonical_receipt_bytes() {
    let (sk, trust) = fixture_keypair();
    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cut = EvidenceCutId::new("cut.mae.legacy-wire").unwrap();
    let dir = tempdir().unwrap();
    let mut store = ForecastTapeStore::import_or_verify(
        dir.path().join("store"),
        &tape,
        &trust,
        &cut,
        false,
        None,
    )
    .unwrap();
    let (snapshot, artifact) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let receipt = store
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap();
    let legacy = json!({
        "opportunity":"opp.bls.wpu1321.2026-12",
        "edition":"preliminary_first_print",
        "artifact":digest_of(&artifact),
        "cell":"WPU1321:2026-12",
        "publication":"pub.bls.2026-12.first",
        "closure":"resolved",
        "scored":true,
        "forecast_value_scaled":"31250",
        "baseline_value_scaled":"31000",
        "actual_value_scaled":"31200",
        "abs_error_forecast_scaled":"50",
        "abs_error_baseline_scaled":"200"
    });
    let budget = DecodeBudget::new(65536, 65536, 16, 1024);
    assert_eq!(
        to_jcs_bytes(&receipt, budget).unwrap(),
        to_jcs_bytes(&legacy, budget).unwrap()
    );
}

proptest! {
    #[test]
    fn brier_hundredth_probabilities_match_independent_integer_answers(
        forecast in 0i128..=100,
        baseline in 0i128..=100,
        outcome in any::<bool>(),
    ) {
        let actual = if outcome { 1 } else { 0 };
        let score = score_brier_exact(
            ExactRatio::reduced(forecast, 100).unwrap(),
            ExactRatio::reduced(baseline, 100).unwrap(),
            actual,
            "RL-AGG-03",
        )
        .unwrap();
        let forecast_error = forecast - actual * 100;
        let baseline_error = baseline - actual * 100;
        let forecast_squared = forecast_error * forecast_error;
        let baseline_squared = baseline_error * baseline_error;
        prop_assert_eq!(
            score.forecast_loss,
            ExactRatio::reduced(forecast_squared, 10_000).unwrap()
        );
        prop_assert_eq!(
            score.baseline_loss,
            ExactRatio::reduced(baseline_squared, 10_000).unwrap()
        );
        prop_assert_eq!(
            score.improvement,
            ExactRatio::reduced(baseline_squared - forecast_squared, 10_000).unwrap()
        );
    }
}

/// Planted negative for Defect #4, #5, #6, #8: bare `Resolved` disposition rejected,
/// `!is_original_capture` fails coverage, `known_at.upper_bound_ns = None` & `StrictForesight`
/// `valid_at` rejected, BD-048 on-disk layout parity & bad `lanes_file_digest` rejected, and
/// `INV-FCST-4` idempotent retry + conflicting payload rejection.
#[test]
fn planted_negative_defects_4_5_6_8_coverage_chronology_bd048_and_claim_family_spend() {
    let dir = tempdir().unwrap();
    let (sk, trust) = fixture_keypair();
    let cut = EvidenceCutId::new("cut.bd020.def4568").unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();

    // Defect #4a: bare `Resolved` in explicit_dispositions rejected REF-222!
    let (mut tape_bare_res, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    tape_bare_res.entries.clear();
    tape_bare_res.explicit_dispositions.insert(
        "opp.bls.wpu1321.2026-12".into(),
        RowDispositionRecord {
            opportunity: "opp.bls.wpu1321.2026-12".into(),
            kind: OpportunityDisposition::Resolved,
            evidence_summary: "forged bare resolved".into(),
            evidence_digest: None,
            refusal_code: None,
        },
    );
    let err_bare = import_day1_tape_into_cas(&cas, &tape_bare_res, &trust, &cut, None, false, None)
        .unwrap_err();
    assert_eq!(
        (err_bare.code(), err_bare.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // Defect #4b: `!is_original_capture` fails `audit_roster_coverage(..., true)` even when closed!
    let (mut tape_non_orig, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    tape_non_orig.is_original_capture = false;
    let mut imp_non_orig =
        import_day1_tape_into_cas(&cas, &tape_non_orig, &trust, &cut, None, false, None).unwrap();
    let (snap_p1, art_p1) =
        make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let _ = resolve_against_snapshot(&cas, &mut imp_non_orig, &snap_p1, &art_p1, &trust, false)
        .unwrap();
    let err_orig = audit_roster_coverage(&imp_non_orig, None, true).unwrap_err();
    assert_eq!(
        (err_orig.code(), err_orig.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // Defect #5a: `known_at = { lower_bound_ns: Some(500), upper_bound_ns: None }` with witness 100 -> REF-222!
    let (mut tape_none_hi, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), None);
    let (mut comm_nh, _, _) =
        decode_commitment_strict(&tape_none_hi.entries[0].commitment_raw_bytes).unwrap();
    comm_nh.known_at = ExternalAvailabilityBound {
        lower_bound_ns: Some(at(500)),
        upper_bound_ns: None,
    };
    let (c_nh_bytes, c_nh_dig) = comm_nh.canonical_bytes_and_digest().unwrap();
    let mut w_nh: IntakeWitnessRecord =
        serde_json::from_slice(&tape_none_hi.entries[0].witness_raw_bytes).unwrap();
    w_nh.commitment_digest = c_nh_dig;
    let entry_nh = &mut tape_none_hi.entries[0];
    entry_nh.commitment_raw_bytes = c_nh_bytes;
    (entry_nh.witness_raw_bytes, entry_nh.time_evidence) = attest(&sk, &mut w_nh);
    let err_nh = import_day1_tape_into_cas(&cas, &tape_none_hi, &trust, &cut, None, false, None)
        .unwrap_err();
    assert_eq!((err_nh.code(), err_nh.exit_code()), ("FQUARRY-REF-222", 8));

    // Defect #5b: `StrictForesight` with `witness_upper >= valid_at` -> REF-222!
    let (mut tape_sf, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut r_sf: OpportunityRoster = serde_json::from_slice(&tape_sf.roster_raw_bytes).unwrap();
    r_sf.rows[0].lead_class = LeadClass::StrictForesight;
    let (r_sf_bytes, r_sf_dig) = r_sf
        .canonical_bytes_and_digest(Some(&canonical_forecast_lanes_digest()))
        .unwrap();
    tape_sf.roster_raw_bytes = r_sf_bytes;
    let (mut c_sf, _, _) =
        decode_commitment_strict(&tape_sf.entries[0].commitment_raw_bytes).unwrap();
    c_sf.roster_digest = r_sf_dig;
    c_sf.lead_class = LeadClass::StrictForesight;
    c_sf.valid_at = at(100); // witness_upper == valid_at (not strictly before period start!)
    let (c_sf_bytes, c_sf_dig) = c_sf.canonical_bytes_and_digest().unwrap();
    let mut w_sf: IntakeWitnessRecord =
        serde_json::from_slice(&tape_sf.entries[0].witness_raw_bytes).unwrap();
    w_sf.commitment_digest = c_sf_dig;
    let entry_sf = &mut tape_sf.entries[0];
    entry_sf.commitment_raw_bytes = c_sf_bytes;
    (entry_sf.witness_raw_bytes, entry_sf.time_evidence) = attest(&sk, &mut w_sf);
    let err_sf =
        import_day1_tape_into_cas(&cas, &tape_sf, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!((err_sf.code(), err_sf.exit_code()), ("FQUARRY-REF-222", 8));

    // Defect #6: canonical BD-048 layout read succeeds; bogus `lanes_file_digest` fails REF-222!
    let (good_tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let bd048_dir = dir.path().join("bd048_tape");
    let _hdr = write_bd048_tape_on_disk(&bd048_dir, &good_tape, &trust);
    let read_back = read_bd048_tape_dir(&bd048_dir, &trust, false, None).unwrap();
    assert_eq!(read_back.entries.len(), 1);
    assert!(read_back.is_original_capture);

    // Bogus lanes_file_digest on roster -> REF-222!
    let mut bad_lanes_roster: OpportunityRoster =
        serde_json::from_slice(&good_tape.roster_raw_bytes).unwrap();
    bad_lanes_roster.lanes_file_digest = digest_of(b"fake-lanes");
    let err_lanes = bad_lanes_roster
        .validate(Some(&canonical_forecast_lanes_digest()))
        .unwrap_err();
    assert_eq!(
        (err_lanes.code(), err_lanes.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // Defect #8: INV-FCST-4 idempotent retry + conflicting payload rejection + persistence!
    let store_cf_dir = dir.path().join("store_cf");
    let mut store_cf =
        ForecastTapeStore::import_or_verify(&store_cf_dir, &good_tape, &trust, &cut, false, None)
            .unwrap();
    let monitor = register_gate_fcst_03_dot_monitor(0).unwrap();
    store_cf
        .register_claim_family(monitor.claim_family.clone())
        .unwrap();
    let spend1 = SpendEntry {
        family: monitor.claim_family.id.clone(),
        index: NonZeroU64::new(1).unwrap(),
        request: "req-1".into(),
        canonical_request: digest_of(b"payload-v1"),
        alpha: alpha_for_index(NonZeroU64::new(1).unwrap()).unwrap(),
        disposition: InferentialDisposition::Admitted,
    };
    let (c1, is_new1) = store_cf.record_spend(spend1.clone()).unwrap();
    assert!(is_new1);
    assert_eq!(c1.index.get(), 1);
    // Exact retry returns committed admission idempotently without consuming index 2!
    let (c1_retry, is_new_retry) = store_cf.record_spend(spend1).unwrap();
    assert!(!is_new_retry);
    assert_eq!(c1_retry.index.get(), 1);
    assert_eq!(
        store_cf
            .state()
            .claim_families
            .spends_for(&monitor.claim_family.id)
            .len(),
        1
    );
    // Reusing `request = "req-1"` with a DIFFERENT `canonical_request` conflicts (REF-221, exit 6)!
    let spend_conflict = SpendEntry {
        family: monitor.claim_family.id.clone(),
        index: NonZeroU64::new(2).unwrap(),
        request: "req-1".into(),
        canonical_request: digest_of(b"payload-tampered-v2"),
        alpha: alpha_for_index(NonZeroU64::new(2).unwrap()).unwrap(),
        disposition: InferentialDisposition::Admitted,
    };
    let err_cf = store_cf.record_spend(spend_conflict).unwrap_err();
    assert_eq!((err_cf.code(), err_cf.exit_code()), ("FQUARRY-REF-221", 6));

    // Reopen from disk and confirm committed spend persisted across restart!
    let reopened_cf = ForecastTapeStore::open_existing(&store_cf_dir).unwrap();
    assert_eq!(
        reopened_cf
            .state()
            .claim_families
            .spends_for(&monitor.claim_family.id)
            .len(),
        1
    );
}

#[test]
fn shared_types_exact_binomial_cutoffs_and_gate_fcst_03_dot_monitor() {
    let p05 = ExactRatio::reduced(5, 100).unwrap();
    let p07 = ExactRatio::reduced(7, 100).unwrap();
    let (c05_1, a1) = exact_binomial_cutoff(2_000, p05, NonZeroU64::new(1).unwrap()).unwrap();
    let (c05_2, a2) = exact_binomial_cutoff(2_000, p05, NonZeroU64::new(2).unwrap()).unwrap();
    let (c07_1, _) = exact_binomial_cutoff(2_000, p07, NonZeroU64::new(1).unwrap()).unwrap();
    let (c07_2, _) = exact_binomial_cutoff(2_000, p07, NonZeroU64::new(2).unwrap()).unwrap();
    assert_eq!((c05_1, a1.num(), a1.den()), (80, 1, 40));
    assert_eq!((c05_2, a2.num(), a2.den()), (76, 1, 120));
    assert_eq!((c07_1, c07_2), (117, 112));

    assert_eq!(dot_min_monthly_items(341.0, 24, 0.05), Some(47));
    assert!(dot_effective_observations(24, 47, 0.05) >= 341.0);
    let monitor = register_gate_fcst_03_dot_monitor(180).unwrap();
    assert_eq!(monitor.lane, "RL-AGG-04");
    assert_eq!(monitor.target_effective_items, 341);
    assert_eq!(monitor.min_monthly_items_required, 47);
    assert_eq!(monitor.first_panel_cutoff_j1, 80);
    assert_eq!(monitor.first_panel_cutoff_j2, 76);
    assert_eq!(monitor.skill_claim_status, "Pending");
    assert!(!monitor.monitor_blocks_milestone);

    let err_no_wit = monitor.evaluate_promotion_eligibility(false).unwrap_err();
    assert_eq!(
        (err_no_wit.code(), err_no_wit.exit_code()),
        ("FQUARRY-REF-308", 8)
    );
    let err_info = monitor.evaluate_promotion_eligibility(true).unwrap_err();
    assert_eq!(
        (err_info.code(), err_info.exit_code()),
        ("FQUARRY-REF-223", 4)
    );

    // Shared types canonical JCS round-trip & registry checks:
    assert_eq!(
        monitor.null_family.scope,
        NullScope::UniformOverRegisteredRegimes
    );
    for scope in [
        NullScope::AverageUnderGenerator,
        NullScope::UniformOverRegisteredRegimes,
        NullScope::UniformOverNullFamily,
    ] {
        let family = NullFamilySpec {
            scope,
            ..monitor.null_family.clone()
        };
        let (nf_bytes, _) = family.to_canonical_jcs().unwrap();
        let (nf_rt, _): (NullFamilySpec, _) =
            from_strict_json(&nf_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
        assert_eq!(nf_rt, family);
    }

    let (ae_bytes, _) = monitor.alarm_event.to_canonical_jcs().unwrap();
    let (ae_rt, _): (AlarmEventSpec, _) =
        from_strict_json(&ae_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(ae_rt, monitor.alarm_event);

    let (ep_bytes, _) = monitor.e_process.to_canonical_jcs().unwrap();
    let (ep_rt, _): (EProcessSpec, _) =
        from_strict_json(&ep_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(ep_rt, monitor.e_process);

    let (cf_bytes, _) = monitor.claim_family.to_canonical_jcs().unwrap();
    let (cf_rt, _): (ClaimFamilySpec, _) =
        from_strict_json(&cf_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(cf_rt, monitor.claim_family);

    let mut cf_reg = ClaimFamilyRegistry::default();
    let unreg_id = ClaimFamilyId::new("cf.unregistered").unwrap();
    let bad_spend = SpendEntry {
        family: unreg_id,
        index: NonZeroU64::new(1).unwrap(),
        request: "req-1".into(),
        canonical_request: digest_of(b"req-1"),
        alpha: alpha_for_index(NonZeroU64::new(1).unwrap()).unwrap(),
        disposition: InferentialDisposition::Admitted,
    };
    assert_eq!(
        cf_reg.record_spend(bad_spend).unwrap_err().code(),
        "FQUARRY-REF-222"
    );
    cf_reg
        .register_family(monitor.claim_family.clone())
        .unwrap();
    let (_, is_new) = cf_reg
        .record_spend(SpendEntry {
            family: monitor.claim_family.id.clone(),
            index: NonZeroU64::new(1).unwrap(),
            request: "req-1".into(),
            canonical_request: digest_of(b"req-1"),
            alpha: alpha_for_index(NonZeroU64::new(1).unwrap()).unwrap(),
            disposition: InferentialDisposition::Admitted,
        })
        .unwrap();
    assert!(is_new);
    assert_eq!(cf_reg.spends_for(&monitor.claim_family.id).len(), 1);

    let sup = SelectionCalibrationSupport {
        selection_rule: "top_decile_bottleneck_v1".into(),
        benefit_band: "0..500_usd_per_load".into(),
        binding_constraints: "plant_hours_and_pond_headroom".into(),
        protected_strata: "near_spec_wet_feed_bottleneck".into(),
        tail: "upper_95_cvar".into(),
        width_control: "max_halfwidth_2pct".into(),
        evaluation: "held_season_blocks_200".into(),
    };
    let (sup_bytes, _) = sup.to_canonical_jcs().unwrap();
    let (sup_rt, _): (SelectionCalibrationSupport, _) =
        from_strict_json(&sup_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(sup_rt, sup);

    let mut cal_reg = CalibrationRegistry::default();
    let rec = CalibrationRecord {
        segment: "seg.2026.q4".into(),
        score: "mae_exact_scaled".into(),
        roster: "roster.day1.fixture.v1".into(),
        results: "vec.001".into(),
        selection: "sel.support.001".into(),
        full_roster: "cov_90_of_100".into(),
        selected_cohort: "cov_9_of_10".into(),
        by_stratum: "strata.summary.001".into(),
        dependence: "block_design.monthly_icc".into(),
        eligibility: CalibrationEligibility::Pending,
    };
    assert_eq!(
        cal_reg.record_calibration(rec.clone()).unwrap_err().code(),
        "FQUARRY-REF-222"
    );
    cal_reg.register_support("sel.support.001", sup).unwrap();
    cal_reg.record_calibration(rec).unwrap();
    assert_eq!(cal_reg.records().len(), 1);

    let inv = ForecastInvestigation {
        investigation_id: "inv.001".into(),
        lane: "RL-AGG-04".into(),
        segment: "seg.2026.q4".into(),
        alarm_event_ref: "alarm.rl_agg_04.dot_monitor.v1".into(),
        opened_at_cut: EvidenceCutId::new("cut.bd020.inv").unwrap(),
        preserve_prior_alarm: true,
        fresh_prospective_segment: "seg.2027.q1".into(),
        summary: "preserve prior alarm and open fresh prospective correction segment".into(),
    };
    let inv_bytes = to_jcs_bytes(&inv, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    let (inv_rt, _): (ForecastInvestigation, _) =
        from_strict_json(&inv_bytes, DecodeBudget::new(65536, 65536, 16, 1024)).unwrap();
    assert_eq!(inv_rt, inv);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): one changed byte, wherever it is, is refused before chronology. The tape is late
    // as it stands, so an import that got as far as chronology would say so.
    #[test]
    fn prop_single_byte_tamper_always_fails_import(
        intake in 100i128..150,
        inputs in prop::collection::vec(any::<u8>(), 1..200),
        position in any::<prop::sample::Index>(),
        flip in 1u8..=255,
    ) {
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let cut = EvidenceCutId::new("cut.prop.tamper").unwrap();
        let (sk, trust) = fixture_keypair();
        let (mut late, _, _) = build_signed_tape(&sk, &trust, intake, 100, Some(300), Some(90));
        late.entries[0].input_bytes = inputs;
        let pinned =
            ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &late.entries[0].input_bytes);
        recommit(&sk, &mut late.entries[0], |said| said.input_manifest = pinned);
        let import =
            |tape: &RawDay1Tape| import_day1_tape_into_cas(&cas, tape, &trust, &cut, None, false, None);
        let untouched = import(&late).unwrap_err();
        prop_assert!(untouched.message().contains("late intake (N1)"), "{untouched:?}");
        for part in 0..7 {
            let mut tape = late.clone();
            let entry = &mut tape.entries[0];
            let bytes = match part {
                0 => &mut entry.commitment_raw_bytes,
                1 => &mut entry.distribution_bytes,
                2 => &mut entry.baseline_bytes,
                3 => &mut entry.input_bytes,
                4 => &mut entry.witness_raw_bytes,
                5 => entry.time_evidence.as_mut().unwrap(),
                _ => &mut tape.roster_raw_bytes,
            };
            let changed = position.index(bytes.len());
            bytes[changed] ^= flip;
            let error = import(&tape).unwrap_err();
            prop_assert!(!error.message().contains("(N"), "part {part}, byte {changed}: {error:?}");
        }
    }

    // Property (b): a forecast is scored iff its intake upper bound is strictly below both the deadline
    // and the earliest disclosure, whether the roster knew that date or only the release shows it.
    #[test]
    fn prop_dual_chronology_exact_strict_inequality(
        intake in 100i128..108,
        deadline in 100i128..108,
        disclosed in prop::option::of(100i128..108),
        roster_knew in any::<bool>(),
    ) {
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let cut = EvidenceCutId::new("cut.prop.chronology").unwrap();
        let (sk, trust) = fixture_keypair();
        let expected = disclosed.filter(|_| roster_knew);
        let (tape, _, _) = build_signed_tape(&sk, &trust, intake, deadline, expected, Some(90));
        let (release, artifact) = make_snapshot_and_artifact(
            &sk,
            &trust,
            SnapshotSpec {
                disclosure_lo: disclosed,
                ..SnapshotSpec::bls_first_print()
            },
        );
        let scored = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None)
            .and_then(|mut imported| {
                resolve_against_snapshot(&cas, &mut imported, &release, &artifact, &trust, false)
            })
            .is_ok_and(|(receipt, _)| receipt.scored);
        prop_assert_eq!(scored, intake < deadline && disclosed.is_some_and(|first| intake < first));
    }

    // Property (c): whatever order the editions of a cell come in, each row closes on the first release
    // of its own edition, keeps that receipt and refuses everything else.
    #[test]
    fn prop_later_revisions_never_overwrite_initial_target(
        releases in prop::collection::vec((0usize..4, 1i128..100_000), 1..10),
    ) {
        const EDITIONS: [&str; 4] =
            ["preliminary_first_print", "revised_1m", "revised_4m", "benchmark"];
        const TARGETS: [(&str, &str); 2] = [
            ("opp.bls.wpu1321.2026-12", EDITIONS[0]),
            ("opp.bls.wpu1321.2027-01", EDITIONS[2]),
        ];
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let cut = EvidenceCutId::new("cut.prop.rev").unwrap();
        let (sk, trust) = fixture_keypair();
        let tape = build_signed_two_opportunity_tape(&sk, &trust, TARGETS[1].1);
        let mut imported =
            import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None).unwrap();
        let mut kept: BTreeMap<String, _> = BTreeMap::new();
        for (edition, value) in releases {
            for (opp, target) in TARGETS {
                let (release, artifact) = make_snapshot_and_artifact(
                    &sk,
                    &trust,
                    SnapshotSpec {
                        opp,
                        edition: EDITIONS[edition],
                        actual_scaled: value,
                        ..SnapshotSpec::bls_first_print()
                    },
                );
                let answer =
                    resolve_against_snapshot(&cas, &mut imported, &release, &artifact, &trust, false);
                if EDITIONS[edition] == target && !kept.contains_key(opp) {
                    let (receipt, _) = answer.unwrap();
                    prop_assert_eq!(receipt.edition.as_str(), target);
                    prop_assert_eq!(receipt.actual_value_scaled, Some(value));
                    prop_assert_eq!(
                        receipt.abs_error_forecast_scaled,
                        Some(31_250i128.abs_diff(value))
                    );
                    kept.insert(opp.to_string(), receipt);
                } else {
                    let error = answer.unwrap_err();
                    prop_assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-222", 8));
                }
                prop_assert_eq!(&imported.receipts, &kept);
            }
        }
    }

    // INV-FCST-4: a request spends once. Its retry gets the first answer, and another payload under the
    // same name is refused without a spend.
    #[test]
    fn prop_a_claim_family_spends_each_request_once(
        requests in prop::collection::vec((0u8..6, 0u8..2), 1..24),
    ) {
        let family = register_gate_fcst_03_dot_monitor(0).unwrap().claim_family;
        let mut registry = ClaimFamilyRegistry::default();
        registry.register_family(family.clone()).unwrap();
        let mut spent: BTreeMap<u8, SpendEntry> = BTreeMap::new();
        for (name, payload) in requests {
            let canonical_request = digest_of(&[payload]);
            if let Some(first) = spent.get(&name) {
                let again = SpendEntry { canonical_request, ..first.clone() };
                let answer = registry.record_spend(again.clone());
                if again == *first {
                    prop_assert_eq!(answer.unwrap(), (again, false));
                } else {
                    let error = answer.unwrap_err();
                    prop_assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-221", 6));
                }
            } else {
                let index = NonZeroU64::new(spent.len() as u64 + 1).unwrap();
                let entry = SpendEntry {
                    family: family.id.clone(),
                    index,
                    request: format!("request-{name}"),
                    canonical_request,
                    alpha: alpha_for_index(index).unwrap(),
                    disposition: InferentialDisposition::Admitted,
                };
                prop_assert_eq!(registry.record_spend(entry.clone()).unwrap(), (entry.clone(), true));
                spent.insert(name, entry);
            }
            // The sum of 1/[20 j (j + 1)] up to n is n/[20 (n + 1)]; 8,400 is a multiple of every
            // denominator up to j = 6.
            let spends = registry.spends_for(&family.id);
            let n = spent.len() as u128;
            prop_assert_eq!(spends.len() as u128, n);
            let total: u128 = spends.iter().map(|spend| 8_400 / spend.alpha.den()).sum();
            prop_assert_eq!(total, 420 * n / (n + 1));
        }
    }

    // INV-FCST-3: eligibility is computed from the witness and the audited information. No amount of
    // information stands in for the witness, and 340 of the 341 registered items are not enough.
    #[test]
    fn prop_promotion_needs_the_witness_and_the_registered_information(
        audited in prop_oneof![0u64..341, 338u64..345, any::<u64>()],
        witnessed in any::<bool>(),
    ) {
        let monitor = register_gate_fcst_03_dot_monitor(audited).unwrap();
        prop_assert_eq!(monitor.skill_claim_status == "Pending", audited < 341);
        let answer = monitor
            .evaluate_promotion_eligibility(witnessed)
            .map_err(|error| (error.code(), error.exit_code()));
        let expected = match (witnessed, audited < 341) {
            (false, _) => Err(("FQUARRY-REF-308", 8)),
            (true, true) => Err(("FQUARRY-REF-223", 4)),
            (true, false) => Ok(()),
        };
        prop_assert_eq!(answer, expected);
    }

    // Property (d): every due row stays in the count, whether its submission was refused as late, is
    // still open or is missing from the tape, and the ratio is 1 iff every row is closed.
    #[test]
    fn prop_roster_disposition_ratio_equals_one_iff_every_due_row_closed(
        states in prop::collection::vec(0u8..4, 1..12),
    ) {
        let dir = tempdir().unwrap();
        let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
        let (_, trust) = fixture_keypair();
        let lanes_digest = canonical_forecast_lanes_digest();
        let mut rows = Vec::new();
        let mut disps = BTreeMap::new();
        for (i, &st) in states.iter().enumerate() {
            let opp = format!("opp.row.{i}");
            rows.push(OpportunityRow {
                opportunity: opp.clone(),
                lane: "RL-AGG-04".into(),
                publisher: "TxDOT".into(),
                series: format!("ITEM-{i}"),
                period: "2026-12".into(),
                support: "TX".into(),
                publisher_unit: "USD/short_ton".into(),
                outcome_vintage: "first_bid_tab".into(),
                coverage: "full".into(),
                missingness_policy: "withheld".into(),
                scoring_baseline: FrozenScoringBaseline {
                    baseline_id: "base".into(),
                    scoring_rule: "mae".into(),
                    description: "base".into(),
                },
                lead_class: LeadClass::StrictForesight,
                intake_deadline_ns: PosixNanos(200),
                earliest_disclosure_lower_bound_ns: Some(PosixNanos(300)),
                resolver: "res.dot".into(),
                due: true,
            });
            match st {
                0 => {
                    disps.insert(
                        opp.clone(),
                        RowDispositionRecord {
                            opportunity: opp,
                            kind: OpportunityDisposition::Declined,
                            evidence_summary: "evidenced out-of-scope letting decline".into(),
                            evidence_digest: Some(digest_of(b"evid")),
                            refusal_code: None,
                        },
                    );
                }
                1 => {
                    disps.insert(
                        opp.clone(),
                        RowDispositionRecord {
                            opportunity: opp,
                            kind: OpportunityDisposition::Late,
                            evidence_summary: "the submission came after the deadline".into(),
                            evidence_digest: Some(digest_of(b"late submission")),
                            refusal_code: Some("FQUARRY-REF-308".into()),
                        },
                    );
                }
                2 => {
                    disps.insert(
                        opp.clone(),
                        RowDispositionRecord {
                            opportunity: opp,
                            kind: OpportunityDisposition::Pending,
                            evidence_summary: "awaiting release".into(),
                            evidence_digest: None,
                            refusal_code: None,
                        },
                    );
                }
                _ => {} // omitted (N4)
            }
        }
        let roster = OpportunityRoster {
            schema: FORECAST_ROSTER_SCHEMA.into(),
            roster_id: "roster.prop".into(),
            roster_principal: "fixer".into(),
            lanes_file_digest: lanes_digest.clone(),
            synthetic: false,
            rows,
        };
        let (roster_raw_bytes, _) = roster
            .canonical_bytes_and_digest(Some(&lanes_digest))
            .unwrap();
        let tape = RawDay1Tape {
            roster_raw_bytes,
            entries: vec![],
            explicit_dispositions: disps,
            is_original_capture: true,
        };
        let cut = EvidenceCutId::new("cut.prop.cov").unwrap();
        let imported =
            import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None).unwrap();
        let audit = audit_roster_coverage(&imported, None, false).unwrap();
        let rows_in = |state: u8| -> Vec<String> {
            let rows = states.iter().enumerate().filter(|(_, s)| **s == state);
            rows.map(|(i, _)| format!("opp.row.{i}")).collect()
        };
        prop_assert_eq!(audit.due_roster_rows, states.len());
        prop_assert_eq!(audit.closed_dispositions, rows_in(0).len() + rows_in(1).len());
        prop_assert_eq!(&audit.open_due_opportunities, &rows_in(2));
        prop_assert_eq!(&audit.omitted_due_opportunities, &rows_in(3));
        let all_closed = states.iter().all(|&s| s < 2);
        prop_assert_eq!(audit.closed_ratio_equals_one, all_closed);
        prop_assert_eq!(audit_roster_coverage(&imported, None, true).is_ok(), all_closed);
    }

    // Property (e): exact binomial cutoff satisfies P(Bin(n, p_bad) <= a_j) <= alpha_j < P(Bin(n, p_bad) <= a_j + 1).
    #[test]
    fn prop_exact_binomial_cutoff_bracket(
        j_raw in 1u64..=50,
        n_idx in 0usize..3,
        p_pct in prop::sample::select(vec![5i128, 7i128]),
    ) {
        let n = [500u64, 1_000, 2_000][n_idx];
        let p_bad = ExactRatio::reduced(p_pct, 100).unwrap();
        let j = NonZeroU64::new(j_raw).unwrap();
        let (a_j, alpha) = exact_binomial_cutoff(n, p_bad, j).unwrap();
        let alpha_f = (alpha.num() as f64) / (alpha.den() as f64);
        let cdf_a = binomial_cdf(n, p_bad, a_j).unwrap();
        let cdf_next = binomial_cdf(n, p_bad, a_j + 1).unwrap();
        prop_assert!(cdf_a <= alpha_f + 1e-15);
        prop_assert!(cdf_next > alpha_f - 1e-15);
    }
}

#[test]
fn fresh_eyes_pass2_rejects_duplicate_tape_entry_lane_mismatch_and_overwrite_resolved() {
    let dir = tempdir().unwrap();
    let cas = CasStore::open(dir.path().join("cas"), StoreLimits::default()).unwrap();
    let (sk, trust) = fixture_keypair();
    let (mut dup_tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let cloned = dup_tape.entries[0].clone();
    dup_tape.entries.push(cloned);
    let cut = EvidenceCutId::new("cut.pass2.dup").unwrap();
    let dup_err =
        import_day1_tape_into_cas(&cas, &dup_tape, &trust, &cut, None, false, None).unwrap_err();
    assert_eq!(
        (dup_err.code(), dup_err.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    let (tape, _, _) = build_signed_tape(&sk, &trust, 100, 200, Some(300), Some(90));
    let mut imported =
        import_day1_tape_into_cas(&cas, &tape, &trust, &cut, None, false, None).unwrap();

    // Snapshot with mismatched lane refuses FQUARRY-REF-222.
    let (bad_lane, bad_art) = make_snapshot_and_artifact(
        &sk,
        &trust,
        SnapshotSpec {
            lane: "RL-AGG-01",
            ..SnapshotSpec::bls_first_print()
        },
    );
    let lane_err =
        resolve_against_snapshot(&cas, &mut imported, &bad_lane, &bad_art, &trust, false)
            .unwrap_err();
    assert_eq!(
        (lane_err.code(), lane_err.exit_code()),
        ("FQUARRY-REF-222", 8)
    );

    // First valid resolution succeeds; second attempt cannot overwrite Resolved receipt.
    let (good, good_art) = make_snapshot_and_artifact(&sk, &trust, SnapshotSpec::bls_first_print());
    let (r1, _) =
        resolve_against_snapshot(&cas, &mut imported, &good, &good_art, &trust, false).unwrap();
    assert_eq!(r1.closure, OpportunityDisposition::Resolved);
    let overwrite_err =
        resolve_against_snapshot(&cas, &mut imported, &good, &good_art, &trust, false).unwrap_err();
    assert_eq!(
        (overwrite_err.code(), overwrite_err.exit_code()),
        ("FQUARRY-REF-222", 8)
    );
}

const PRICES: &str = "bls.ppi.wpu1321";
const STONE: &str = "usgs.mis_conagg.crushed_stone.sold_or_used";
const GRAVEL: &str = "usgs.mis_conagg.sand_and_gravel.sold_or_used";
const OTHER_CLAIM: (&str, u8) = ("FQUARRY-REF-222", 8);

/// A claim as `fquarry claim show` prints it, written by hand with invented digests.
fn printed_claim(measure: &str, value: &str, place: &str, period: &str) -> Value {
    let digest = "ab".repeat(32);
    let index = measure == PRICES;
    let mut claim = json!({
        "claim": measure,
        "value": value,
        "unit": if index { "index" } else { "mt" },
        "support": [place],
        "period": period,
        "as_of": "1799000000000000000",
        "first_available": "Unknown",
        "evidence": "Derived",
        "source": {
            "source_id": "a.source",
            "publisher": "A publisher",
            "licence": {"tier": "T1PublicDomain"},
            "retrieved_url": "https://example.org/file",
            "receipt_sha256": digest,
            "content_sha256": digest,
            "terms_sha256": digest,
            "rows_sha256": digest,
            "synthetic": false,
        },
        "method": {
            "column": "VALUE",
            "printed_in": if index { "points, 1982 = 100" } else { "thousand_mt" },
            "selected": {},
            "rows_total": 37,
            "rows_used": 1,
            "rows_excluded": 36,
        },
        "findings": [{"finding": "preliminary"}, {"finding": "estimated_by_publisher"}],
    });
    if index {
        claim["parts_per_unit"] = json!(1000);
    }
    claim
}

fn frozen_day1_rows() -> Vec<OpportunityRow> {
    let roster = include_str!("../../../registries/day1_tape/roster.json");
    serde_json::from_str::<OpportunityRoster>(roster)
        .unwrap()
        .rows
}

#[test]
fn every_frozen_index_and_tons_row_takes_its_own_claim_and_no_other() {
    let rows = frozen_day1_rows();
    // The index passes as it is. Tons are read back in the thousands that the page prints.
    #[rustfmt::skip]
    let asked = [
        ("rl-agg-03.wpu1321.2026-12", PRICES, "563400", "US", "2026-12", 563_400),
        ("rl-agg-03.wpu1321.2027-01", PRICES, "564000", "US", "2027-01", 564_000),
        ("rl-agg-03.wpu1321.2027-02", PRICES, "564001", "US", "2027-02", 564_001),
        ("rl-agg-03.wpu1321.2027-03", PRICES, "1", "US", "2027-03", 1),
        ("rl-agg-02.stone.us.2026q4", STONE, "355000000", "US", "2026-Q4", 355_000),
        ("rl-agg-02.stone.tx.2026q4", STONE, "45100000", "TX", "2026-Q4", 45_100),
        ("rl-agg-02.stone.us.2027q1", STONE, "300000000", "US", "2027-Q1", 300_000),
        ("rl-agg-02.stone.tx.2027q1", STONE, "44000000", "TX", "2027-Q1", 44_000),
        ("rl-agg-02.sand-gravel.us.2026q4", GRAVEL, "215000000", "US", "2026-Q4", 215_000),
        ("rl-agg-02.sand-gravel.tx.2026q4", GRAVEL, "24000000", "TX", "2026-Q4", 24_000),
        ("rl-agg-02.sand-gravel.us.2027q1", GRAVEL, "160000000", "US", "2027-Q1", 160_000),
        ("rl-agg-02.sand-gravel.tx.2027q1", GRAVEL, "23000000", "TX", "2027-Q1", 23_000),
    ];
    let claims = asked.map(|(_, measure, value, place, period, _)| {
        serde_json::to_vec(&printed_claim(measure, value, place, period)).unwrap()
    });
    for (own, (id, measure, _, place, period, outcome)) in asked.iter().enumerate() {
        let row = rows.iter().find(|row| row.opportunity == *id).unwrap();
        let request = outcome_request(row).unwrap();
        assert_eq!(
            (
                &*request.claim,
                &*request.support,
                request.period.as_deref()
            ),
            (*measure, *place, Some(*period))
        );
        for (other, claim) in claims.iter().enumerate() {
            let read = decode_archived_outcome(claim, row, false);
            if own == other {
                assert_eq!(read.unwrap(), *outcome, "{id}");
            } else {
                let error = read.unwrap_err();
                assert_eq!((error.code(), error.exit_code()), OTHER_CLAIM, "{id}");
            }
        }
        let typed_by_hand = br#"{"actual_value_scaled":"1"}"#;
        let error = decode_archived_outcome(typed_by_hand, row, false).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), OTHER_CLAIM, "{id}");
    }

    // No claim is known yet for shipments of an issuer and for MSHA's quarterly hours.
    let others = rows
        .iter()
        .filter(|row| asked.iter().all(|(id, ..)| row.opportunity != *id));
    let mut without_claim = 0;
    for row in others {
        let read = decode_archived_outcome(br#"{"actual_value_scaled":"7"}"#, row, false);
        assert_eq!(read.unwrap(), 7);
        assert!(decode_archived_outcome(&claims[0], row, false).is_err());
        assert_eq!(outcome_request(row), None);
        without_claim += 1;
    }
    assert_eq!(without_claim, 2);
}

#[test]
fn a_claim_that_differs_from_its_row_in_one_thing_is_refused() {
    let rows = frozen_day1_rows();
    let row = rows
        .iter()
        .find(|row| row.opportunity == "rl-agg-02.stone.tx.2026q4")
        .unwrap();
    let good = printed_claim(STONE, "45100000", "TX", "2026-Q4");
    let read = |claim: &Value, synthetic_roster| {
        decode_archived_outcome(&serde_json::to_vec(claim).unwrap(), row, synthetic_roster)
    };
    assert_eq!(read(&good, false).unwrap(), 45_100);
    for (what, at, wrong) in [
        ("measure", "/claim", json!(GRAVEL)),
        ("place", "/support", json!(["OK"])),
        ("two places", "/support", json!(["OK", "TX"])),
        ("no such place", "/support", json!(["XX"])),
        ("quarter", "/period", json!("2026-Q3")),
        ("year", "/period", json!("2026")),
        ("short tons", "/unit", json!("st")),
        ("printed unit", "/method/printed_in", json!("thousand_st")),
        ("remainder", "/value", json!("45100500")),
        ("invented capture", "/source/synthetic", json!(true)),
        (
            "later quarters",
            "/findings/0/finding",
            json!("later_periods_in_file"),
        ),
        ("too early", "/findings/0/finding", json!("period_not_over")),
    ] {
        let mut claim = good.clone();
        *claim.pointer_mut(at).unwrap() = wrong;
        let error = read(&claim, false).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), OTHER_CLAIM, "{what}");
    }
    for (what, field, added) in [
        ("scale", "parts_per_unit", json!(1000)),
        ("a number too", "actual_value_scaled", json!("45100")),
        ("an unknown field", "note", json!("rounded")),
    ] {
        let mut claim = good.clone();
        claim[field] = added;
        let error = read(&claim, false).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), OTHER_CLAIM, "{what}");
    }
    // An invented roster may be resolved from an invented capture.
    let mut invented = good;
    invented["source"]["synthetic"] = json!(true);
    assert_eq!(read(&invented, true).unwrap(), 45_100);
}

/// The fixture tape with the unit and place that the frozen index rows have.
fn build_signed_index_tape(sk: &SigningKey, trust: &WitnessTrustConfig) -> RawDay1Tape {
    let (mut tape, _, _) = build_signed_tape(sk, trust, 100, 200, Some(300), Some(90));
    let mut roster: OpportunityRoster = serde_json::from_slice(&tape.roster_raw_bytes).unwrap();
    roster.rows[0].publisher_unit = "index points x 1000".into();
    roster.rows[0].support = "United States, one national index".into();
    let (roster_bytes, roster_digest) = roster.canonical_bytes_and_digest(None).unwrap();
    tape.roster_raw_bytes = roster_bytes;

    let entry = &mut tape.entries[0];
    let (mut commitment, _, _) = decode_commitment_strict(&entry.commitment_raw_bytes).unwrap();
    commitment.roster_digest = roster_digest;
    commitment.unit = "index points x 1000".into();
    let (commitment_bytes, commitment_digest) = commitment.canonical_bytes_and_digest().unwrap();
    entry.commitment_raw_bytes = commitment_bytes;
    let mut witness: IntakeWitnessRecord =
        serde_json::from_slice(&entry.witness_raw_bytes).unwrap();
    witness.commitment_digest = commitment_digest;
    (entry.witness_raw_bytes, entry.time_evidence) = attest(sk, &mut witness);
    tape
}

#[test]
fn a_typed_claim_resolves_a_row_and_replay_reads_it_again() {
    let (sk, trust) = fixture_keypair();
    let tape = build_signed_index_tape(&sk, &trust);
    let cut = EvidenceCutId::new("cut.typed.outcome").unwrap();
    let december = printed_claim(PRICES, "31200", "US", "2026-12");
    let snapshot_of = |claim: &Value, first_print_available| {
        let spec = SnapshotSpec {
            first_print_available,
            ..SnapshotSpec::bls_first_print()
        };
        make_snapshot_of(&sk, &trust, spec, serde_json::to_vec(claim).unwrap())
    };
    let dir = tempdir().unwrap();
    let import = |name: &str| {
        let root = dir.path().join(name);
        let store = ForecastTapeStore::import_or_verify(&root, &tape, &trust, &cut, false, None);
        (root, store.unwrap())
    };

    let (root, mut store) = import("resolved");
    let (snapshot, artifact) = snapshot_of(&december, true);
    let receipt = store
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap();
    // Forecast 31250 and baseline 31000 against 31200.
    assert_eq!(receipt.actual_value_scaled, Some(31_200));
    assert_eq!(receipt.abs_error_forecast_scaled, Some(50));
    assert_eq!(receipt.abs_error_baseline_scaled, Some(200));
    let reopened = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!(reopened.state().receipts[&snapshot.opportunity], receipt);

    // The claim of November says the same number. Put into the archive in place of December's, it is refused.
    let november = printed_claim(PRICES, "31200", "US", "2026-11");
    let november = serde_json::to_vec(&november).unwrap();
    let context = ExchangeExpectation::new(
        "forecast_resolution_snapshot_raw",
        &reopened.state().evidence_cut,
        ExpectedParent::Head(reopened.state().roster_cas_ref.digest().clone()),
        "bd020-resolver",
        "public-monitor-lane",
        BodyEncoding::Opaque,
    )
    .unwrap();
    let cas = CasStore::open_existing(root.join("cas"), StoreLimits::default()).unwrap();
    let manifest = context.manifest_for(&november).unwrap();
    let planted = cas.put_exchange(&november, &manifest, &context).unwrap();
    rewrite_forecast_journal(&root, |frames| {
        let event = &mut frames[1]["event"];
        event["snapshot_artifact_cas_ref"] = json!(planted.digest().as_str());
        event["receipt"]["artifact"] = json!(digest_of(&november).as_str());
    });
    let error = ForecastTapeStore::open_existing(&root).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), OTHER_CLAIM);
    assert!(error.to_string().contains("another period"), "{error}");

    // A file with later months cannot show the first print. The row then closes without a score.
    let mut later = december;
    later["findings"] = json!([{"finding": "later_periods_in_file"}]);
    let (root, mut store) = import("no-first-print");
    let (snapshot, artifact) = snapshot_of(&later, true);
    let error = store
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), OTHER_CLAIM);
    let (snapshot, artifact) = snapshot_of(&later, false);
    let receipt = store
        .resolve_against_snapshot(&snapshot, &artifact, &trust, false)
        .unwrap();
    assert_eq!(
        (receipt.closure, receipt.scored),
        (OpportunityDisposition::Unresolved, false)
    );
    let reopened = ForecastTapeStore::open_existing(&root).unwrap();
    assert_eq!(reopened.state().receipts[&snapshot.opportunity], receipt);
}
