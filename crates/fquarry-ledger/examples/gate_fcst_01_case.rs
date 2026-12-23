#![forbid(unsafe_code)]
//! Prebuilt deterministic GATE-FCST-01 / GATE-FCST-03 case runner, BD-048 E2E fixture
//! generator, and signed `VerifyBundle` emitter (`BD-020` / `fq-fys`).
//!
//! Supports four modes:
//! 1. `--mode gate-fcst-01-m0-v1 --cut <CUT>` — read-only deterministic `ExternalBinary`
//!    entrypoint invoked directly by `fquarry-verify bundle --trust` in a scrubbed `env -i`
//!    subprocess. Executes real `forecast_registry` positive + P1 + N1..N8 + planted-negative
//!    controls for Defects #1..#8 + GATE-FCST-03 DOT monitor and prints canonical JCS
//!    `Vec<OutputDigest>` JSON to stdout.
//! 2. `prepare-e2e --out-dir <DIR>` — writes canonical BD-048 Day-1 tapes, external Ed25519
//!    trust root (strictly outside tape dirs), signed snapshots + archived artifacts, and
//!    negative-control tapes for live `tests/e2e/bd-020.sh` execution through the real `fquarry`
//!    CLI binary.
//! 3. `emit-bundles --out-dir <DIR> --trust-out <FILE> --host <HOST> --case-bin <BIN>
//!    --verify-bin <BIN> [--two-user]` — hashes real disk binaries, computes canonical expected
//!    outputs, and emits real Ed25519-signed positive + 5 mutated `VerifyBundle` files and
//!    `TrustRoot` JSON for live `fquarry-verify bundle --trust`.
//! 4. `stamped-manifest --out <FILE>` — writes the manifest that `gate_fcst_01_time_proof.json`
//!    proves; needed only to stamp it again.

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::cas::{CasStore, StoreLimits};
use fquarry_ledger::forecast_registry::{
    ByteManifestDigest, CODEC_VERSION, COMMITMENT_SIGNING_PURPOSE, DIGEST_ALGORITHM,
    Day1TapeHeader, ExternalAvailabilityBound, FORECAST_COMMITMENT_SCHEMA, FORECAST_ROSTER_SCHEMA,
    FORECAST_TAPE_HEADER_SCHEMA, ForecastCommitment, ForecastTapeStore, FrozenScoringBaseline,
    InferentialDisposition, IntakeWitnessRecord, LeadClass, MirrorSnapshotOutcome,
    OpportunityRoster, OpportunityRow, PUBLICATION_SIGNING_PURPOSE, PublicationWitnessRecord,
    RawDay1Tape, RawTapeEntry, SpendEntry, StreamRole, TapeEntryIndex, TapeTrustStatus,
    TimeProofSource, WITNESS_KEY_PREFIX_ED25519, WITNESS_SIGNATURE_ALGORITHM_ED25519,
    WitnessSignature, WitnessTrustConfig, alpha_for_index, audit_roster_coverage,
    canonical_forecast_lanes_digest, decode_commitment_strict, import_day1_tape_into_cas,
    load_external_witness_trust_config, read_bd048_tape_dir, register_gate_fcst_03_dot_monitor,
    resolve_against_snapshot,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::commitment_log::{
    CommitmentKind, CommitmentManifest, TIME_EVIDENCE_SCHEMA, TimeEvidence, commitment_entry,
};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{ANCHOR_POLICY, TimeAnchorProof};
use serde::Serialize;
use serde_json::{Value, json};
use tempfile::tempdir;

const GATE_FCST_01_ID: &str = "GATE-FCST-01";
const GATE_FCST_01_M0_CUT: &str = "cut.bd020.gate-fcst-01.m0";
const GATE_FCST_01_ROSTER_ID: &str = "bd-020.e2e.v1";
const BUDGET: DecodeBudget = DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);

/// The Bitcoin proof of [`stamped_manifest`]. The program admits no other kind, so the fixtures carry
/// a real one. A change to any commitment below, or to `registries/forecast_lanes.toml`, needs a new
/// stamp: `stamped-manifest --out FILE` writes the bytes whose SHA-256 has to be stamped.
const TIME_PROOF: &[u8] = include_bytes!("gate_fcst_01_time_proof.json");

/// The dates frozen in one variant of the Day-1 tape, in seconds UTC. The proof bounds every
/// commitment by a block time after [`BEFORE_PROOF`] and before [`AFTER_PROOF`].
#[derive(Clone, Copy)]
struct TapeDates {
    deadline: i128,
    disclosure_lo: i128,
    known_hi: i128,
}

const KNOWN_LO: i128 = 1_796_083_200; // 2026-12-01T00:00Z
const BEFORE_PROOF: i128 = 1_797_897_600; // 2026-12-22T00:00Z
const AFTER_PROOF: i128 = 1_798_588_800; // 2026-12-30T00:00Z
const VALID_AT: i128 = 1_798_761_600; // 2027-01-01T00:00Z
const MAIN: TapeDates = TapeDates {
    deadline: 1_798_675_200,      // 2026-12-31T00:00Z
    disclosure_lo: 1_799_933_400, // 2027-01-14T13:30Z
    known_hi: 1_797_811_200,      // 2026-12-21T00:00Z
};
const N1_LATE: TapeDates = TapeDates {
    deadline: BEFORE_PROOF,
    ..MAIN
};
const N5_DISCLOSED: TapeDates = TapeDates {
    disclosure_lo: BEFORE_PROOF,
    ..MAIN
};
const N7_LATER_INPUT: TapeDates = TapeDates {
    known_hi: AFTER_PROOF,
    ..MAIN
};

fn at(seconds: i128) -> PosixNanos {
    PosixNanos(seconds * 1_000_000_000)
}

const DOMAIN_STEPS: [(&str, &str); 7] = [
    ("import-tape", "Reality"),
    ("recompute-commitments", "Replay"),
    ("verify-witnesses", "Replay"),
    ("roster-coverage", "Reality"),
    ("controls-p1-n1-n8", "Replay"),
    ("refusal-remedies", "Reality"),
    ("dot-monitor", "Reality"),
];

#[derive(Clone, Debug, Serialize)]
struct OutputDigestDto {
    name: String,
    digest: String,
}

fn digest_bytes(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).expect("canonical blake3")
}

fn jcs_digest<T: Serialize>(v: &T) -> String {
    let bytes = to_jcs_bytes(v, BUDGET).expect("jcs");
    blake3::hash(&bytes).to_hex().to_string()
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

fn hash_file_on_disk(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("unable to read `{}`: {e}", path.display()))?;
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

fn keypair_and_trust(seed_byte: u8) -> (SigningKey, WitnessTrustConfig) {
    let sk = SigningKey::from_bytes(&[seed_byte; 32]);
    let vk = sk.verifying_key();
    let trust = WitnessTrustConfig {
        trust_root_id: "trust.bd020.independent.v1".into(),
        witness_principal: "bd020-independent-witness".into(),
        verification_endpoint_or_key: format!(
            "{WITNESS_KEY_PREFIX_ED25519}{}",
            hex_encode(vk.as_bytes())
        ),
        synthetic_fixture_only: false,
        anchor_policy: ANCHOR_POLICY,
    };
    (sk, trust)
}

/// One manifest with the commitments of all four tapes. Nothing in a fixture is secret, so each
/// commitment is its own salt.
fn stamped_manifest() -> Result<CommitmentManifest, String> {
    let mut entries = Vec::new();
    for dates in [MAIN, N1_LATE, N5_DISCLOSED, N7_LATER_INPUT] {
        for forecast in committed_forecasts(dates).1 {
            let commitment = hex_commitment(&forecast.digest)?;
            entries.push(commitment_entry(CommitmentKind::Forecast, &commitment, &commitment));
        }
    }
    CommitmentManifest::after(None, entries).map_err(|e| e.message)
}

fn hex_commitment(digest: &WireDigest) -> Result<HexBytes<32>, String> {
    HexBytes::parse(digest.as_str()).map_err(|e| e.message)
}

/// The fixture witness: a test key and a real time proof.
fn sign_intake_witness(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    witness_id: &str,
    commitment_digest: &WireDigest,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let commitment = hex_commitment(commitment_digest)?;
    let manifest = stamped_manifest()?;
    let preimage = manifest.signing_preimage().map_err(|e| e.message)?;
    let evidence = TimeEvidence {
        schema: TIME_EVIDENCE_SCHEMA.into(),
        manifest_signature: HexBytes(sk.sign(&preimage).to_bytes()),
        manifest,
        salt: commitment,
        proof: TimeAnchorProof::decode(TIME_PROOF).map_err(|e| e.message)?,
    };
    let proven = evidence
        .verify(CommitmentKind::Forecast, &commitment, &ANCHOR_POLICY)
        .map_err(|e| format!("gate_fcst_01_time_proof.json does not fit: {}", e.message))?;
    let proof_digest = evidence.proof.digest().map_err(|e| e.message)?;
    let mut wit = IntakeWitnessRecord {
        witness_id: witness_id.into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        commitment_digest: commitment_digest.clone(),
        purpose: COMMITMENT_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(proven.upper_time_bound),
        proof_digest: WireDigest::parse_hex(&proof_digest.to_string()).map_err(|e| e.message)?,
        signature: None,
    };
    let record = sign_record(sk, &mut wit)?;
    Ok((record, evidence.to_bytes().map_err(|e| e.message)?))
}

fn sign_record(sk: &SigningKey, wit: &mut IntakeWitnessRecord) -> Result<Vec<u8>, String> {
    let sig = sk.sign(&wit.signing_preimage().map_err(|e| e.to_string())?);
    wit.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&sig.to_bytes()),
    });
    to_jcs_bytes(wit, BUDGET).map_err(|e| e.message)
}

fn sign_pub_witness(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    witness_id: &str,
    artifact_digest: &WireDigest,
    edition: &str,
    disclosure_lo: Option<PosixNanos>,
) -> PublicationWitnessRecord {
    let mut pw = PublicationWitnessRecord {
        witness_id: witness_id.into(),
        witness_principal: trust.witness_principal.clone(),
        trust_root_id: trust.trust_root_id.clone(),
        artifact_digest: artifact_digest.clone(),
        edition: edition.into(),
        purpose: PUBLICATION_SIGNING_PURPOSE.into(),
        time_proof_source: TimeProofSource::IndependentWitness,
        earliest_disclosure_lower_bound_ns: disclosure_lo,
        proof_digest: digest_bytes(format!("pub-proof:{witness_id}").as_bytes()),
        signature: None,
    };
    let sig = sk.sign(&pw.signing_preimage().expect("pw preimage"));
    pw.signature = Some(WitnessSignature {
        algorithm: WITNESS_SIGNATURE_ALGORITHM_ED25519.into(),
        signature_hex: hex_encode(&sig.to_bytes()),
    });
    pw
}

struct SnapshotSpec<'a> {
    opp: &'a str,
    lane: &'a str,
    edition: &'a str,
    disclosure_lo: Option<i128>,
    first_print_available: bool,
    actual: i128,
    anc_upper: Option<i128>,
}

fn build_snapshot(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    spec: SnapshotSpec<'_>,
) -> (MirrorSnapshotOutcome, Vec<u8>) {
    let art = format!("{{\"actual_value_scaled\":\"{}\"}}", spec.actual).into_bytes();
    let art_dig = digest_bytes(&art);
    let disc = spec.disclosure_lo.map(at);
    let wit_id = format!("pub.{}.{}", spec.opp, spec.edition);
    let pw = sign_pub_witness(sk, trust, &wit_id, &art_dig, spec.edition, disc);
    let snap = MirrorSnapshotOutcome {
        opportunity: spec.opp.into(),
        lane: spec.lane.into(),
        edition: spec.edition.into(),
        artifact_digest: art_dig,
        cell: format!("{}:2026-12", spec.opp),
        publication_witness_id: wit_id,
        publication_witness: Some(pw),
        earliest_disclosure_lower_bound_ns: disc,
        first_print_available: spec.first_print_available,
        actual_value_scaled: Some(spec.actual),
        input_ancestor_upper_bound_ns: spec.anc_upper.map(at),
    };
    (snap, art)
}

/// One forecast before anybody has witnessed it.
struct CommittedForecast {
    opportunity: &'static str,
    digest: WireDigest,
    commitment: Vec<u8>,
    distribution: Vec<u8>,
    baseline: Vec<u8>,
    inputs: Vec<u8>,
}

/// The roster bytes and the three forecasts that a tape with these dates commits to.
fn committed_forecasts(dates: TapeDates) -> (Vec<u8>, Vec<CommittedForecast>) {
    let lanes_digest = canonical_forecast_lanes_digest();
    let rows = vec![
        OpportunityRow {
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
            intake_deadline_ns: at(dates.deadline),
            earliest_disclosure_lower_bound_ns: Some(at(dates.disclosure_lo)),
            resolver: "resolver.bls.wpu1321.v1".into(),
            due: true,
        },
        OpportunityRow {
            opportunity: "opp.dot.tx.item247.2026-12".into(),
            lane: "RL-AGG-04".into(),
            publisher: "TxDOT".into(),
            series: "ITEM-247".into(),
            period: "2026-12".into(),
            support: "TX".into(),
            publisher_unit: "USD/short_ton".into(),
            outcome_vintage: "first_bid_tab".into(),
            coverage: "full".into(),
            missingness_policy: "withheld_never_imputed".into(),
            scoring_baseline: FrozenScoringBaseline {
                baseline_id: "dot_seasonal_baseline_v1".into(),
                scoring_rule: "mae_exact_scaled".into(),
                description: "DOT seasonal persistence".into(),
            },
            lead_class: LeadClass::StrictForesight,
            intake_deadline_ns: at(dates.deadline),
            earliest_disclosure_lower_bound_ns: Some(at(dates.disclosure_lo)),
            resolver: "resolver.dot.v1".into(),
            due: true,
        },
        OpportunityRow {
            opportunity: "opp.bls.n8.archive.2026-12".into(),
            lane: "RL-AGG-03".into(),
            publisher: "BLS".into(),
            series: "WPU1321-N8".into(),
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
            intake_deadline_ns: at(dates.deadline),
            earliest_disclosure_lower_bound_ns: Some(at(dates.disclosure_lo)),
            resolver: "resolver.bls.wpu1321.v1".into(),
            due: true,
        },
    ];
    let roster = OpportunityRoster {
        schema: FORECAST_ROSTER_SCHEMA.into(),
        roster_id: "roster.bd020.day1.v1".into(),
        roster_principal: "independent-roster-fixer".into(),
        lanes_file_digest: lanes_digest.clone(),
        synthetic: false,
        rows,
    };
    let (roster_raw_bytes, roster_digest) = roster
        .canonical_bytes_and_digest(Some(&lanes_digest))
        .expect("roster jcs");

    let mut forecasts = Vec::new();
    for (opp, lane, unit, vintage, base_id, lead, dist_val, base_val, resolver) in [
        (
            "opp.bls.wpu1321.2026-12",
            "RL-AGG-03",
            "index_points",
            "preliminary_first_print",
            "seasonal_persistence_v1",
            LeadClass::RegisteredNowcast,
            "31250",
            "31000",
            "resolver.bls.wpu1321.v1",
        ),
        (
            "opp.dot.tx.item247.2026-12",
            "RL-AGG-04",
            "USD/short_ton",
            "first_bid_tab",
            "dot_seasonal_baseline_v1",
            LeadClass::StrictForesight,
            "2450",
            "2600",
            "resolver.dot.v1",
        ),
        (
            "opp.bls.n8.archive.2026-12",
            "RL-AGG-03",
            "index_points",
            "preliminary_first_print",
            "seasonal_persistence_v1",
            LeadClass::RegisteredNowcast,
            "31250",
            "31000",
            "resolver.bls.wpu1321.v1",
        ),
    ] {
        let dist_bytes = format!("{{\"median_scaled\":\"{dist_val}\"}}").into_bytes();
        let base_bytes = format!("{{\"median_scaled\":\"{base_val}\"}}").into_bytes();
        let input_bytes = b"{\"as_of\":\"2026-11-30\"}".to_vec();
        let comm = ForecastCommitment {
            schema: FORECAST_COMMITMENT_SCHEMA.into(),
            roster_digest: roster_digest.clone(),
            opportunity: opp.into(),
            author: "bd020-forecaster".into(),
            lane: lane.into(),
            segment: "seg.bd020.q4".into(),
            lead_class: lead,
            unit: unit.into(),
            target_vintage: vintage.into(),
            model: digest_bytes(b"model-bd020-v1"),
            distribution_manifest: ByteManifestDigest::from_bytes(
                StreamRole::Distribution,
                &dist_bytes,
            ),
            baseline: base_id.into(),
            baseline_manifest: ByteManifestDigest::from_bytes(StreamRole::Baseline, &base_bytes),
            input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &input_bytes),
            valid_at: at(VALID_AT),
            known_at: ExternalAvailabilityBound {
                lower_bound_ns: Some(at(KNOWN_LO)),
                upper_bound_ns: Some(at(dates.known_hi)),
            },
            resolver: resolver.into(),
        };
        let (commitment, digest) = comm.canonical_bytes_and_digest().expect("comm jcs");
        forecasts.push(CommittedForecast {
            opportunity: opp,
            digest,
            commitment,
            distribution: dist_bytes,
            baseline: base_bytes,
            inputs: input_bytes,
        });
    }
    (roster_raw_bytes, forecasts)
}

/// A witnessed tape, its roster digest and the digest of its first commitment.
fn build_canonical_tape(
    sk: &SigningKey,
    trust: &WitnessTrustConfig,
    dates: TapeDates,
) -> Result<(RawDay1Tape, WireDigest, WireDigest), String> {
    let (roster_raw_bytes, forecasts) = committed_forecasts(dates);
    let roster_digest = digest_bytes(&roster_raw_bytes);
    let primary_comm_digest = forecasts[0].digest.clone();
    let mut entries = Vec::new();
    for forecast in forecasts {
        let witness_id = format!("wit.{}", forecast.opportunity);
        let (record, evidence) = sign_intake_witness(sk, trust, &witness_id, &forecast.digest)?;
        entries.push(RawTapeEntry {
            commitment_raw_bytes: forecast.commitment,
            distribution_bytes: forecast.distribution,
            baseline_bytes: forecast.baseline,
            input_bytes: forecast.inputs,
            witness_raw_bytes: record,
            time_evidence: Some(evidence),
        });
    }

    let tape = RawDay1Tape {
        roster_raw_bytes,
        entries,
        explicit_dispositions: BTreeMap::new(),
        is_original_capture: true,
    };
    Ok((tape, roster_digest, primary_comm_digest))
}

fn write_bd048_dir(
    dir: &Path,
    tape: &RawDay1Tape,
    trust: &WitnessTrustConfig,
) -> Result<(), String> {
    let lanes_digest = canonical_forecast_lanes_digest();
    let roster_digest = digest_bytes(&tape.roster_raw_bytes);
    fs::create_dir_all(dir.join("commitments")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("witnesses")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("dispositions")).map_err(|e| e.to_string())?;
    fs::write(dir.join("roster.json"), &tape.roster_raw_bytes).map_err(|e| e.to_string())?;

    let mut header_entries = Vec::new();
    for entry in &tape.entries {
        let (comm, comm_jcs, comm_dig) =
            decode_commitment_strict(&entry.commitment_raw_bytes).map_err(|e| e.to_string())?;
        let opp_dir = dir.join("commitments").join(&comm.opportunity);
        fs::create_dir_all(&opp_dir).map_err(|e| e.to_string())?;
        fs::write(opp_dir.join("commitment.json"), &comm_jcs).map_err(|e| e.to_string())?;
        fs::write(opp_dir.join("distribution.bin"), &entry.distribution_bytes)
            .map_err(|e| e.to_string())?;
        fs::write(opp_dir.join("baseline.bin"), &entry.baseline_bytes)
            .map_err(|e| e.to_string())?;
        fs::write(opp_dir.join("as_of_inputs.bin"), &entry.input_bytes)
            .map_err(|e| e.to_string())?;
        let wit_rel = format!("witnesses/{}.json", comm.opportunity);
        fs::write(dir.join(&wit_rel), &entry.witness_raw_bytes).map_err(|e| e.to_string())?;
        if let Some(evidence) = &entry.time_evidence {
            let evidence_rel = format!("witnesses/{}.time.json", comm.opportunity);
            fs::write(dir.join(evidence_rel), evidence).map_err(|e| e.to_string())?;
        }
        header_entries.push(TapeEntryIndex {
            opportunity: comm.opportunity.clone(),
            kind: "commitment".into(),
            manifest_path: format!("commitments/{}/commitment.json", comm.opportunity),
            manifest_digest: comm_dig,
            witness_path: Some(wit_rel),
            witness_digest: Some(digest_bytes(&entry.witness_raw_bytes)),
            distribution_path: Some(format!("commitments/{}/distribution.bin", comm.opportunity)),
            baseline_path: Some(format!("commitments/{}/baseline.bin", comm.opportunity)),
            input_path: Some(format!("commitments/{}/as_of_inputs.bin", comm.opportunity)),
        });
    }
    for (opp, rec) in &tape.explicit_dispositions {
        let rel = format!("dispositions/{opp}.json");
        let bytes = to_jcs_bytes(rec, BUDGET).map_err(|e| e.message)?;
        fs::write(dir.join(&rel), &bytes).map_err(|e| e.to_string())?;
        header_entries.push(TapeEntryIndex {
            opportunity: opp.clone(),
            kind: "disposition".into(),
            manifest_path: rel,
            manifest_digest: digest_bytes(&bytes),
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
        entries: header_entries,
    };
    let h_bytes = to_jcs_bytes(&header, BUDGET).map_err(|e| e.message)?;
    fs::write(dir.join("tape_header.json"), h_bytes).map_err(|e| e.to_string())?;
    Ok(())
}

/// Deterministic `ExternalBinary` rerunner executing every GATE-FCST-01 / GATE-FCST-03 control.
fn compute_gate_outputs(cut: &str) -> Result<Vec<OutputDigestDto>, String> {
    if cut != GATE_FCST_01_M0_CUT {
        return Err(format!(
            "unexpected cut `{cut}`, expected `{GATE_FCST_01_M0_CUT}`"
        ));
    }
    let tmp = tempdir().map_err(|e| e.to_string())?;
    let (sk, trust) = keypair_and_trust(0x21);
    let ev_cut = EvidenceCutId::new(cut).map_err(|e| e.to_string())?;
    let (tape, roster_dig, primary_comm_dig) =
        build_canonical_tape(&sk, &trust, MAIN)?;

    // 1. Canonical BD-048 on-disk write + read-back + persisted append-only store import.
    let tape_dir = tmp.path().join("bd048_tape");
    write_bd048_dir(&tape_dir, &tape, &trust)?;
    let read_back =
        read_bd048_tape_dir(&tape_dir, &trust, false, None).map_err(|e| e.to_string())?;
    let store_dir = tmp.path().join("store");
    let mut store =
        ForecastTapeStore::import_or_verify(&store_dir, &read_back, &trust, &ev_cut, false, None)
            .map_err(|e| e.to_string())?;

    // 2. P1 resolution (scored strictly from committed CAS streams) + N8 Unresolved + immutability.
    let (snap_p1, art_p1) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.wpu1321.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let rcpt_p1 = store
        .resolve_against_snapshot(&snap_p1, &art_p1, &trust, false)
        .map_err(|e| e.to_string())?;
    let (snap_dot, art_dot) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.dot.tx.item247.2026-12",
            lane: "RL-AGG-04",
            edition: "first_bid_tab",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 2_400,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let rcpt_dot = store
        .resolve_against_snapshot(&snap_dot, &art_dot, &trust, false)
        .map_err(|e| e.to_string())?;
    let (snap_n8, art_n8) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.n8.archive.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: false,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let rcpt_n8 = store
        .resolve_against_snapshot(&snap_n8, &art_n8, &trust, false)
        .map_err(|e| e.to_string())?;

    // Reopen persisted store & confirm immutability (cannot overwrite Resolved OR Unresolved).
    let mut reopened = ForecastTapeStore::open_existing(&store_dir).map_err(|e| e.to_string())?;
    let err_dup_p1 = reopened
        .resolve_against_snapshot(&snap_p1, &art_p1, &trust, false)
        .unwrap_err();
    let (snap_n8_over, art_n8_over) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.n8.archive.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let err_dup_n8 = reopened
        .resolve_against_snapshot(&snap_n8_over, &art_n8_over, &trust, false)
        .unwrap_err();
    let cov = audit_roster_coverage(reopened.state(), None, true).map_err(|e| e.to_string())?;

    // 3. Controls N1..N7 + external trust refusal + baseline conflict + INV-FCST-4 + DOT monitor.
    let cas_neg = CasStore::open(tmp.path().join("cas_neg"), StoreLimits::default())
        .map_err(|e| e.to_string())?;
    let (tape_n1, _, _) = build_canonical_tape(&sk, &trust, N1_LATE)?;
    let e_n1 = import_day1_tape_into_cas(&cas_neg, &tape_n1, &trust, &ev_cut, None, false, None)
        .unwrap_err();
    let (mut tape_n2, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    let swapped = b"{\"as_of\":\"2026-12-99\"}".to_vec();
    let (mut c_n2, _, _) =
        decode_commitment_strict(&tape_n2.entries[0].commitment_raw_bytes).unwrap();
    c_n2.input_manifest = ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &swapped);
    tape_n2.entries[0].commitment_raw_bytes = c_n2.canonical_bytes_and_digest().unwrap().0;
    tape_n2.entries[0].input_bytes = swapped;
    let e_n2 = import_day1_tape_into_cas(&cas_neg, &tape_n2, &trust, &ev_cut, None, false, None)
        .unwrap_err();
    let (mut tape_n3, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    tape_n3.entries[0].witness_raw_bytes = tape_n3.entries[1].witness_raw_bytes.clone();
    tape_n3.entries[0].time_evidence = tape_n3.entries[1].time_evidence.clone();
    let e_n3 = import_day1_tape_into_cas(&cas_neg, &tape_n3, &trust, &ev_cut, None, false, None)
        .unwrap_err();
    let (mut tape_n4, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    tape_n4.entries.pop();
    let imp_n4 = import_day1_tape_into_cas(&cas_neg, &tape_n4, &trust, &ev_cut, None, false, None)
        .map_err(|e| e.to_string())?;
    let e_n4 = audit_roster_coverage(&imp_n4, None, true).unwrap_err();
    let (tape_n5, _, _) = build_canonical_tape(&sk, &trust, N5_DISCLOSED)?;
    let e_n5 = import_day1_tape_into_cas(&cas_neg, &tape_n5, &trust, &ev_cut, None, false, None)
        .unwrap_err();
    let mut imp_n6 = import_day1_tape_into_cas(&cas_neg, &tape, &trust, &ev_cut, None, false, None)
        .map_err(|e| e.to_string())?;
    let (snap_n6, art_n6) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.wpu1321.2026-12",
            lane: "RL-AGG-03",
            edition: "revised_4m",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let e_n6 = resolve_against_snapshot(&cas_neg, &mut imp_n6, &snap_n6, &art_n6, &trust, false)
        .unwrap_err();
    let (tape_n7, _, _) = build_canonical_tape(&sk, &trust, N7_LATER_INPUT)?;
    let e_n7 = import_day1_tape_into_cas(&cas_neg, &tape_n7, &trust, &ev_cut, None, false, None)
        .unwrap_err();
    let e_no_trust =
        load_external_witness_trust_config(None, None, false, "RL-AGG-03").unwrap_err();

    let dot = register_gate_fcst_03_dot_monitor(1).map_err(|e| e.to_string())?;
    let e_223 = dot.evaluate_promotion_eligibility(true).unwrap_err();
    reopened
        .register_claim_family(dot.claim_family.clone())
        .map_err(|e| e.to_string())?;
    let sp1 = SpendEntry {
        family: dot.claim_family.id.clone(),
        index: NonZeroU64::new(1).unwrap(),
        request: "req-fcst-1".into(),
        canonical_request: digest_bytes(b"req-fcst-1"),
        alpha: alpha_for_index(NonZeroU64::new(1).unwrap()).unwrap(),
        disposition: InferentialDisposition::Admitted,
    };
    let (_, new1) = reopened
        .record_spend(sp1.clone())
        .map_err(|e| e.to_string())?;
    let (_, retry1) = reopened.record_spend(sp1).map_err(|e| e.to_string())?;
    let e_cf_conflict = reopened
        .record_spend(SpendEntry {
            family: dot.claim_family.id.clone(),
            index: NonZeroU64::new(2).unwrap(),
            request: "req-fcst-1".into(),
            canonical_request: digest_bytes(b"req-fcst-1-mutated"),
            alpha: alpha_for_index(NonZeroU64::new(2).unwrap()).unwrap(),
            disposition: InferentialDisposition::Admitted,
        })
        .unwrap_err();

    Ok(vec![
        OutputDigestDto {
            name: "bd048_import_and_roster".into(),
            digest: jcs_digest(&(cut, roster_dig.as_str(), primary_comm_dig.as_str(), cov)),
        },
        OutputDigestDto {
            name: "p1_and_n8_cas_scored_resolutions".into(),
            digest: jcs_digest(&(
                cut,
                &rcpt_p1,
                &rcpt_dot,
                &rcpt_n8,
                err_dup_p1.code(),
                err_dup_n8.code(),
            )),
        },
        OutputDigestDto {
            name: "controls_n1_through_n7_and_trust".into(),
            digest: jcs_digest(&(
                cut,
                (e_n1.code(), e_n1.exit_code()),
                (e_n2.code(), e_n2.exit_code()),
                (e_n3.code(), e_n3.exit_code()),
                (e_n4.code(), e_n4.exit_code()),
                (e_n5.code(), e_n5.exit_code()),
                (e_n6.code(), e_n6.exit_code()),
                (e_n7.code(), e_n7.exit_code()),
                (e_no_trust.code(), e_no_trust.exit_code()),
            )),
        },
        OutputDigestDto {
            name: "gate_fcst_03_dot_and_inv_fcst_4".into(),
            digest: jcs_digest(&(
                cut,
                &dot,
                (e_223.code(), e_223.exit_code()),
                new1,
                retry1,
                (e_cf_conflict.code(), e_cf_conflict.exit_code()),
            )),
        },
    ])
}

fn prepare_e2e_fixtures(out_dir: &Path) -> Result<Value, String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let (sk, trust) = keypair_and_trust(0x21);
    let trust_path = out_dir.join("external_trust_root.json");
    fs::write(
        &trust_path,
        to_jcs_bytes(&trust, BUDGET).map_err(|e| e.message)?,
    )
    .map_err(|e| e.to_string())?;

    // Main positive BD-048 Day-1 tape (3 due opportunities: RL-AGG-03 P1, RL-AGG-04 DOT, RL-AGG-03 N8).
    let (tape, roster_dig, primary_comm_dig) =
        build_canonical_tape(&sk, &trust, MAIN)?;
    let main_tape_dir = out_dir.join("main_tape");
    write_bd048_dir(&main_tape_dir, &tape, &trust)?;
    // Also plant an attacker's `trust_root.json` INSIDE `main_tape` to prove CLI ignores it!
    fs::write(
        main_tape_dir.join("trust_root.json"),
        to_jcs_bytes(&trust, BUDGET).map_err(|e| e.message)?,
    )
    .map_err(|e| e.to_string())?;

    // Negative BD-048 tapes: N1 late, N2 swapped inputs, N3 wrong opportunity, N4 omitted due row, N7 future ancestor.
    let (tape_n1, _, _) = build_canonical_tape(&sk, &trust, N1_LATE)?;
    write_bd048_dir(&out_dir.join("tape_n1_late"), &tape_n1, &trust)?;

    let (mut tape_n2, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    let swapped = b"{\"as_of\":\"2026-12-99\"}".to_vec();
    let (mut c_n2, _, _) =
        decode_commitment_strict(&tape_n2.entries[0].commitment_raw_bytes).unwrap();
    c_n2.input_manifest = ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &swapped);
    tape_n2.entries[0].commitment_raw_bytes = c_n2.canonical_bytes_and_digest().unwrap().0;
    tape_n2.entries[0].input_bytes = swapped;
    write_bd048_dir(&out_dir.join("tape_n2_inputs"), &tape_n2, &trust)?;

    let (mut tape_n3, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    tape_n3.entries[0].witness_raw_bytes = tape_n3.entries[1].witness_raw_bytes.clone();
    tape_n3.entries[0].time_evidence = tape_n3.entries[1].time_evidence.clone();
    write_bd048_dir(&out_dir.join("tape_n3_opp"), &tape_n3, &trust)?;

    // A signed record without its time proof, and one that states a second less than the proof shows.
    let (mut tape_unproven, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    tape_unproven.entries[0].time_evidence = None;
    write_bd048_dir(&out_dir.join("tape_time_absent"), &tape_unproven, &trust)?;
    let (mut tape_early, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    let mut early: IntakeWitnessRecord =
        serde_json::from_slice(&tape_early.entries[0].witness_raw_bytes)
            .map_err(|e| e.to_string())?;
    early.upper_time_bound_ns = early
        .upper_time_bound_ns
        .map(|proven| PosixNanos(proven.as_nanos() - 1_000_000_000));
    tape_early.entries[0].witness_raw_bytes = sign_record(&sk, &mut early)?;
    write_bd048_dir(&out_dir.join("tape_time_early"), &tape_early, &trust)?;

    let (mut tape_n4, _, _) = build_canonical_tape(&sk, &trust, MAIN)?;
    tape_n4.entries.pop();
    write_bd048_dir(&out_dir.join("tape_n4_omitted"), &tape_n4, &trust)?;

    let (tape_n7, _, _) = build_canonical_tape(&sk, &trust, N7_LATER_INPUT)?;
    write_bd048_dir(&out_dir.join("tape_n7_ancestor"), &tape_n7, &trust)?;

    // Signed snapshots + archived artifact files.
    let snaps_dir = out_dir.join("snapshots");
    fs::create_dir_all(&snaps_dir).map_err(|e| e.to_string())?;
    let write_snap =
        |fname: &str, snap: &MirrorSnapshotOutcome, art: &[u8]| -> Result<String, String> {
            fs::write(
                snaps_dir.join(format!("{}.json", snap.artifact_digest.as_str())),
                art,
            )
            .map_err(|e| e.to_string())?;
            fs::write(
                snaps_dir.join(fname),
                to_jcs_bytes(snap, BUDGET).map_err(|e| e.message)?,
            )
            .map_err(|e| e.to_string())?;
            Ok(snap.artifact_digest.as_str().to_owned())
        };
    let (s_p1, a_p1) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.wpu1321.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let p1_art_dig = write_snap("snap_p1.json", &s_p1, &a_p1)?;
    let (s_dot, a_dot) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.dot.tx.item247.2026-12",
            lane: "RL-AGG-04",
            edition: "first_bid_tab",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 2_400,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let dot_art_dig = write_snap("snap_dot.json", &s_dot, &a_dot)?;
    let (s_n5, a_n5) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.n8.archive.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(BEFORE_PROOF),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let _ = write_snap("snap_n5_early.json", &s_n5, &a_n5)?;
    let (s_n6, a_n6) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.wpu1321.2026-12",
            lane: "RL-AGG-03",
            edition: "revised_4m",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let _ = write_snap("snap_n6_rev.json", &s_n6, &a_n6)?;
    let (s_n8, a_n8) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.n8.archive.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: false,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let _ = write_snap("snap_n8_missing.json", &s_n8, &a_n8)?;
    let (s_n8_over, a_n8_over) = build_snapshot(
        &sk,
        &trust,
        SnapshotSpec {
            opp: "opp.bls.n8.archive.2026-12",
            lane: "RL-AGG-03",
            edition: "preliminary_first_print",
            disclosure_lo: Some(MAIN.disclosure_lo),
            first_print_available: true,
            actual: 31_200,
            anc_upper: Some(MAIN.known_hi),
        },
    );
    let _ = write_snap("snap_n8_overwrite.json", &s_n8_over, &a_n8_over)?;

    Ok(json!({
        "roster_digest": roster_dig.as_str(),
        "primary_commitment_digest": primary_comm_dig.as_str(),
        "p1_artifact_digest": p1_art_dig,
        "dot_artifact_digest": dot_art_dig,
        "trust_root_path": trust_path.to_string_lossy(),
        "main_tape_dir": main_tape_dir.to_string_lossy(),
    }))
}

fn signed_json_preimage(
    domain_tag: &[u8],
    schema: &str,
    purpose: &str,
    body: &Value,
) -> Result<Vec<u8>, String> {
    let payload = json!({
        "codec": CODEC_VERSION,
        "schema": schema,
        "purpose": purpose,
        "body": body,
    });
    let jcs = to_jcs_bytes(&payload, BUDGET).map_err(|e| e.message)?;
    let mut out = Vec::with_capacity(8 + domain_tag.len() + jcs.len());
    out.extend_from_slice(&(domain_tag.len() as u64).to_be_bytes());
    out.extend_from_slice(domain_tag);
    out.extend_from_slice(&jcs);
    Ok(out)
}

fn emit_signed_bundles(
    out_dir: &Path,
    trust_out: &Path,
    actual_host: &str,
    case_bin: &Path,
    verify_bin: &Path,
    two_user: bool,
) -> Result<Value, String> {
    let prod_sk = SigningKey::from_bytes(&[0x71u8; 32]);
    let wit_sk = SigningKey::from_bytes(&[0x82u8; 32]);
    let prod_pk_hex = hex_encode(prod_sk.verifying_key().as_bytes());
    let wit_pk_hex = hex_encode(wit_sk.verifying_key().as_bytes());

    let case_bin_canon = fs::canonicalize(case_bin)
        .map_err(|e| format!("canonicalize case_bin `{}`: {e}", case_bin.display()))?;
    let case_bin_digest = hash_file_on_disk(&case_bin_canon)?;
    let verify_bin_digest = hash_file_on_disk(verify_bin)?;
    let expected_outputs = compute_gate_outputs(GATE_FCST_01_M0_CUT)?;
    let expected_outputs_val =
        serde_json::to_value(&expected_outputs).map_err(|e| e.to_string())?;

    let bundle_roster = json!({
        "schema": "fquarry.step_roster.v1",
        "roster_id": GATE_FCST_01_ROSTER_ID,
        "steps": DOMAIN_STEPS.iter().map(|(s, _)| json!({
            "step": s,
            "world": "Replay",
            "required_detail_fields": ["cut"],
        })).collect::<Vec<_>>(),
    });
    let roster_digest = jcs_digest(&bundle_roster);
    let expected_steps: Vec<Value> = DOMAIN_STEPS
        .iter()
        .map(|(s, _)| {
            json!({
                "step": s,
                "expected_cut": GATE_FCST_01_M0_CUT,
                "expected_world": "Replay",
                "expected_exit_code": 0,
            })
        })
        .collect();

    let toolchain = json!({
        "channel": "stable",
        "digest": blake3::hash(b"rust-toolchain:stable:m0").to_hex().to_string(),
    });
    let manifest = json!({
        "source_tree": blake3::hash(b"bd020-e2e-clean-tree").to_hex().to_string(),
        "generated_sources": [],
        "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
        "build_scripts_and_proc_macros": [],
        "toolchain": toolchain,
        "lock_checksums": blake3::hash(b"Cargo.lock:m0").to_hex().to_string(),
        "feature_union": blake3::hash(b"features:default").to_hex().to_string(),
        "runner": {
            "kind": "RchWorker",
            "host": actual_host,
            "toolchain": toolchain,
            "clean_input_manifest": null,
        }
    });
    let manifest_digest = jcs_digest(&manifest);
    let runner_receipt = json!({
        "kind": "RchWorker",
        "host": actual_host,
        "toolchain": toolchain,
        "clean_input_manifest": manifest_digest,
    });
    let runner_id_digest = jcs_digest(&json!({
        "host": actual_host,
        "kind": "RchWorker",
        "toolchain": toolchain,
    }));

    let entrypoint = json!({
        "kind": "external_binary",
        "executable_path": case_bin_canon.to_string_lossy(),
        "binary_digest": case_bin_digest,
    });
    let stage_body = json!({
        "allowed_args": [
            {"flag": "--mode", "allowed_values": ["gate-fcst-01-m0-v1"]},
            {"flag": "--cut", "allowed_values": [GATE_FCST_01_M0_CUT]},
        ],
        "allowed_observations": [],
        "allowed_oracles": ["gate-fcst-01-bd048-v1"],
        "allowed_runner_hosts": [actual_host],
        "allowed_runner_kinds": ["RchWorker"],
        "comparison_rule": {"kind": "exact_digest"},
        "determinism_class": "BitwisePortable",
        "expected_outputs": expected_outputs_val,
        "expected_roster": bundle_roster,
        "expected_steps": expected_steps,
        "gate": GATE_FCST_01_ID,
        "max_support_level": "external_deterministic_control",
        "operating_characteristic": {
            "Deterministic": {
                "expected_roster": roster_digest,
                "mutated_controls": blake3::hash(b"gate-fcst-01-mutated-controls-v1").to_hex().to_string(),
            }
        },
        "registered_entrypoint": entrypoint,
        "require_custody": true,
        "require_empirical_measurement": false,
        "require_implementation": true,
        "require_recomputation": true,
        "runner_digest": runner_id_digest,
        "scope": "bd-020-gate-fcst-01-m0",
        "terminal_position": DOMAIN_STEPS.len().to_string(),
    });
    let stage_digest = jcs_digest(&stage_body);
    let mut stage = stage_body;
    stage.as_object_mut().unwrap().insert(
        "registered_stage".into(),
        Value::String(stage_digest.clone()),
    );

    let trust_root = json!({
        "schema": "fquarry.trust_root.v1",
        "trust_root_id": "bd-020-e2e-trust-root",
        "verifier_principal": "fquarry-verifier-fcst-e2e",
        "external_provenance": null,
        "trusted_principals": [{
            "principal": "fquarry-producer-fcst-e2e",
            "key_id": "prod-fcst-e2e-1",
            "algorithm": "ed25519",
            "public_key_hex": prod_pk_hex,
        }],
        "trusted_witness_keys": [{
            "principal": "fquarry-witness-fcst-e2e",
            "key_id": "wit-fcst-e2e-1",
            "algorithm": "ed25519",
            "public_key_hex": wit_pk_hex,
        }],
        "stages": [stage],
    });
    fs::write(
        trust_out,
        to_jcs_bytes(&trust_root, BUDGET).map_err(|e| e.message)?,
    )
    .map_err(|e| e.to_string())?;

    let base_inputs = vec![json!({
        "name": "forecast_lanes_toml",
        "digest": canonical_forecast_lanes_digest().as_str(),
        "provenance": "sealed_generated",
    })];
    let base_argv = vec![
        "--mode".to_string(),
        "gate-fcst-01-m0-v1".to_string(),
        "--cut".to_string(),
        GATE_FCST_01_M0_CUT.to_string(),
    ];

    let build_one = |step_names: &[&str],
                     custom_inputs: Option<Vec<Value>>,
                     custom_outputs: Option<Value>|
     -> Result<Value, String> {
        let inps = custom_inputs.unwrap_or_else(|| base_inputs.clone());
        let outs = custom_outputs.unwrap_or_else(|| expected_outputs_val.clone());
        let run_id = "bd-020-e2e-verify-run";
        let mut prev = jcs_digest(&json!({
            "roster_digest": roster_digest,
            "run_id": run_id,
            "schema": "fquarry.steplog.genesis.v1",
        }));
        let mut steps = Vec::with_capacity(step_names.len());
        for (seq, name) in step_names.iter().enumerate() {
            let rec = json!({
                "run_id": run_id,
                "step": name,
                "world": "Replay",
                "command": format!("fquarry forecast {name}"),
                "argv_digest": blake3::hash(name.as_bytes()).to_hex().to_string(),
                "exit_code": 0,
                "refusal_code": null,
                "duration_ms": "1",
                "output_digests": {},
                "detail": {"cut": GATE_FCST_01_M0_CUT},
                "seq": seq.to_string(),
                "prev": prev,
            });
            prev = jcs_digest(&rec);
            steps.push(rec);
        }
        let step_log_head = prev;
        let inps_d = jcs_digest(&inps);
        let mut wit_body = json!({
            "schema": "fquarry.coverage_witness.v2",
            "expected_roster_digest": roster_digest,
            "window_start": "1700000000000000000",
            "window_end": "1700000060000000000",
            "observed_at": "1700000030000000000",
            "terminal_position": DOMAIN_STEPS.len().to_string(),
            "information_target": DOMAIN_STEPS.len().to_string(),
            "information_observed": DOMAIN_STEPS.len().to_string(),
            "witness_principal": "fquarry-witness-fcst-e2e",
            "pending_needs": [],
            "run_id": run_id,
            "step_log_head": step_log_head,
        });

        let declared_support = if two_user {
            "external_deterministic_control"
        } else {
            "local_deterministic_control"
        };
        let pins = json!({
            "toolchain": toolchain,
            "components": [
                {
                    "name": "fquarry-verify",
                    "commit": "72c6c58000000000000000000000000000000000",
                    "binary_digest": verify_bin_digest,
                },
                {
                    "name": "gate_fcst_01_case",
                    "commit": "72c6c58000000000000000000000000000000000",
                    "binary_digest": case_bin_digest,
                }
            ],
            "unpinned": false,
        });
        let independence = json!([
            {"Custody": {"principal": "fquarry-producer-fcst-e2e", "storage": "file:///spool/bd-020.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "gate-fcst-01-bd048-v1", "derivation": blake3::hash(b"gate-fcst-01-derivation").to_hex().to_string()}},
        ]);
        let content_obj = json!({
            "content_schema": "fquarry.verify_bundle.content.v1",
            "schema": "fquarry.verify_bundle.v1",
            "gate": GATE_FCST_01_ID,
            "registered_stage": stage_digest,
            "pins": pins,
            "inputs": inps,
            "steps": steps,
            "outputs": outs,
            "producer": "fquarry-producer-fcst-e2e",
            "independence": independence,
            "runner": runner_receipt,
            "clean_build_manifest": manifest,
            "declared_support": declared_support,
            "argv": base_argv,
        });
        let content_digest = jcs_digest(&content_obj);
        wit_body.as_object_mut().unwrap().insert(
            "bundle_content_digest".into(),
            Value::String(content_digest),
        );
        let wit_pre = signed_json_preimage(
            b"fquarry.verify.coverage_witness.sig.v1",
            "fquarry.coverage_witness.v2",
            "coverage_witness_attestation_v1",
            &wit_body,
        )?;
        let wit_sig_hex = hex_encode(&wit_sk.sign(&wit_pre).to_bytes());
        let mut witness = wit_body;
        witness.as_object_mut().unwrap().insert(
            "signature".into(),
            json!({"algorithm": "ed25519", "key_id": "wit-fcst-e2e-1", "signature_hex": wit_sig_hex}),
        );
        let cov_wit_digest = jcs_digest(&witness);

        let bundle_no_id_sig = json!({
            "schema": "fquarry.verify_bundle.v1",
            "gate": GATE_FCST_01_ID,
            "registered_stage": stage_digest,
            "coverage_witness": cov_wit_digest,
            "witness_payload": witness,
            "pins": pins,
            "inputs": inps,
            "steps": steps,
            "outputs": outs,
            "producer": "fquarry-producer-fcst-e2e",
            "independence": independence,
            "runner": runner_receipt,
            "clean_build_manifest": manifest,
            "declared_support": declared_support,
            "argv": base_argv,
        });
        let bundle_id = jcs_digest(&bundle_no_id_sig);
        let b_pre = signed_json_preimage(
            b"fquarry.verify.bundle.sig.v1",
            "fquarry.verify_bundle.v1",
            "verify_bundle_producer_attestation_v1",
            &json!({
                "bundle_id": bundle_id,
                "gate": GATE_FCST_01_ID,
                "producer": "fquarry-producer-fcst-e2e",
                "registered_stage": stage_digest,
            }),
        )?;
        let b_sig_hex = hex_encode(&prod_sk.sign(&b_pre).to_bytes());
        let mut bundle = bundle_no_id_sig;
        let obj = bundle.as_object_mut().unwrap();
        obj.insert("bundle_id".into(), Value::String(bundle_id));
        obj.insert(
            "signature".into(),
            json!({"algorithm": "ed25519", "key_id": "prod-fcst-e2e-1", "signature_hex": b_sig_hex}),
        );
        Ok(bundle)
    };

    let all_names: Vec<&str> = DOMAIN_STEPS.iter().map(|(s, _)| *s).collect();
    let omit_names = &all_names[..all_names.len() - 1];
    let mut reorder_names = all_names.clone();
    reorder_names.swap(1, 2);
    let mut dup_names = all_names.clone();
    dup_names.push(*all_names.last().unwrap());

    let mut bad_outs = expected_outputs;
    bad_outs[0].digest = blake3::hash(b"tampered-fcst-expected").to_hex().to_string();
    let bad_outs_val = serde_json::to_value(&bad_outs).map_err(|e| e.to_string())?;

    let mut poisoned_inps = base_inputs.clone();
    poisoned_inps.push(json!({
        "name": "standin_poisoned_tape",
        "digest": blake3::hash(b"poison").to_hex().to_string(),
        "provenance": "stand_in",
    }));

    let pos = build_one(&all_names, None, None)?;
    let omitted = build_one(omit_names, None, None)?;
    let reordered = build_one(&reorder_names, None, None)?;
    let duplicated = build_one(&dup_names, None, None)?;
    let altered = build_one(&all_names, None, Some(bad_outs_val))?;
    let poisoned = build_one(&all_names, Some(poisoned_inps), None)?;

    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    for (fname, b) in [
        ("positive.json", &pos),
        ("mutated_omit.json", &omitted),
        ("mutated_reorder.json", &reordered),
        ("mutated_duplicate.json", &duplicated),
        ("mutated_altered_expected.json", &altered),
        ("mutated_poisoned_input.json", &poisoned),
    ] {
        let jcs = to_jcs_bytes(b, BUDGET).map_err(|e| e.message)?;
        fs::write(out_dir.join(fname), jcs).map_err(|e| e.to_string())?;
    }

    Ok(json!({
        "stage_digest": stage_digest,
        "case_bin_digest": case_bin_digest,
        "verify_bin_digest": verify_bin_digest,
        "positive_bundle_id": pos["bundle_id"],
        "mutated_omit_id": omitted["bundle_id"],
        "mutated_altered_id": altered["bundle_id"],
        "mutated_poisoned_id": poisoned["bundle_id"],
    }))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 4
        && args[0] == "--mode"
        && args[1] == "gate-fcst-01-m0-v1"
        && args[2] == "--cut"
    {
        match compute_gate_outputs(&args[3]) {
            Ok(outputs) => {
                let jcs = to_jcs_bytes(&outputs, BUDGET).expect("outputs jcs");
                println!("{}", String::from_utf8(jcs).expect("utf8"));
                return ExitCode::SUCCESS;
            }
            Err(msg) => {
                eprintln!("{msg}");
                return ExitCode::from(8);
            }
        }
    }

    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!(
            "usage: gate_fcst_01_case <--mode gate-fcst-01-m0-v1 --cut CUT | prepare-e2e --out-dir DIR | emit-bundles ... | stamped-manifest --out FILE>"
        );
        return ExitCode::from(2);
    };
    match cmd {
        "stamped-manifest" => {
            if args.len() != 3 || args[1] != "--out" {
                eprintln!("usage: gate_fcst_01_case stamped-manifest --out <FILE>");
                return ExitCode::from(2);
            }
            let written = stamped_manifest()
                .and_then(|manifest| manifest.to_bytes().map_err(|e| e.message))
                .and_then(|bytes| fs::write(&args[2], bytes).map_err(|e| e.to_string()));
            match written {
                Ok(()) => ExitCode::SUCCESS,
                Err(msg) => {
                    eprintln!("{msg}");
                    ExitCode::from(5)
                }
            }
        }
        "prepare-e2e" => {
            if args.len() != 3 || args[1] != "--out-dir" {
                eprintln!("usage: gate_fcst_01_case prepare-e2e --out-dir <DIR>");
                return ExitCode::from(2);
            }
            match prepare_e2e_fixtures(Path::new(&args[2])) {
                Ok(val) => {
                    println!("{val}");
                    ExitCode::SUCCESS
                }
                Err(msg) => {
                    eprintln!("{msg}");
                    ExitCode::from(8)
                }
            }
        }
        "emit-bundles" => {
            let mut out_dir: Option<PathBuf> = None;
            let mut trust_out: Option<PathBuf> = None;
            let mut host: Option<String> = None;
            let mut case_bin: Option<PathBuf> = None;
            let mut verify_bin: Option<PathBuf> = None;
            let mut two_user = false;
            let mut i = 1usize;
            while i < args.len() {
                match args[i].as_str() {
                    "--out-dir" => {
                        out_dir = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--trust-out" => {
                        trust_out = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--host" => {
                        host = args.get(i + 1).cloned();
                        i += 2;
                    }
                    "--case-bin" => {
                        case_bin = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--verify-bin" => {
                        verify_bin = args.get(i + 1).map(PathBuf::from);
                        i += 2;
                    }
                    "--two-user" => {
                        two_user = true;
                        i += 1;
                    }
                    other => {
                        eprintln!("unknown flag `{other}`");
                        return ExitCode::from(2);
                    }
                }
            }
            let (Some(out_dir), Some(trust_out), Some(host), Some(case_bin), Some(verify_bin)) =
                (out_dir, trust_out, host, case_bin, verify_bin)
            else {
                eprintln!(
                    "emit-bundles requires --out-dir --trust-out --host --case-bin --verify-bin"
                );
                return ExitCode::from(2);
            };
            match emit_signed_bundles(
                &out_dir,
                &trust_out,
                &host,
                &case_bin,
                &verify_bin,
                two_user,
            ) {
                Ok(val) => {
                    println!("{val}");
                    ExitCode::SUCCESS
                }
                Err(msg) => {
                    eprintln!("{msg}");
                    ExitCode::from(8)
                }
            }
        }
        other => {
            eprintln!("unknown subcommand `{other}`");
            ExitCode::from(2)
        }
    }
}
