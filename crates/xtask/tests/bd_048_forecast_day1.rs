//! BD-048 golden, unit and property tests for `registries/forecast_lanes.toml`
//! and the Day-1 standalone forecast manifest writer (`xtask::forecast_day1`).

mod mined_chain;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use fquarry_wire::commitment_log::{
    CommitmentKind, CommitmentManifest, TIME_EVIDENCE_SCHEMA, TimeEvidence, commitment_entry,
};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{
    ANCHOR_POLICY, AnchorPolicy, AnchorStep, TIME_ANCHOR_SCHEMA, TimeAnchorProof,
};
use mined_chain::{TEST_ANCHOR_POLICY, mine_on, sha256};
use proptest::prelude::*;
use tempfile::TempDir;
use xtask::forecast_day1::{
    AvailabilityBound, ByteManifestDigest, CLAIM_CEILING_PUBLIC_MONITOR, CODEC_VERSION,
    COMMITMENT_SIGNING_PURPOSE, ChronologyVerdict, DIGEST_ALGORITHM, Day1TapeHeader, Digest,
    DispositionKind, EXPECTED_LANE_IDS, FORBIDDEN_PREIMAGE_FIELDS, FORECAST_COMMITMENT_SCHEMA,
    FORECAST_LANES_SCHEMA, FORECAST_ROSTER_SCHEMA, FORECAST_TAPE_HEADER_SCHEMA, ForecastCommitment,
    ForecastError, FrozenScoringBaseline, IntakeWitnessRecord, LeadClass, MeasurandFamily,
    ObservationTime, OpportunityRoster, OpportunityRow, REF_COVERAGE_OR_INFO_MISSING,
    REF_EDITION_ROSTER_OR_CHRONOLOGY, REF_INTAKE_UNWITNESSED_OR_LATE,
    REF_OPPORTUNITY_OR_BASELINE_CONFLICT, REF_WIRE_VALIDATION, RowDispositionRecord, StreamRole,
    TapeTrustStatus, TimeProofSource, WitnessSignature, WitnessTrustConfig, audit_roster_coverage,
    canonicalize_strict_json_bytes, decode_commitment_strict, decode_roster_strict,
    encode_jcs_and_digest, evaluate_chronology, load_witness_trust_config,
    parse_ed25519_verification_key, parse_strict_json, run_cli, seal_day1_tape, seal_day1_tape_under,
    validate_forecast_lanes_toml, validate_safe_opportunity_id, verify_day1_tape, verify_day1_tape_under,
    witness_signing_preimage, write_commitment_artifacts,
};

/// Golden BLAKE3-256 digest and byte length of `registries/forecast_lanes.toml`
/// derived directly from plan §11.4, §11.7 and App. H.1 (never regenerated to force green).
const GOLDEN_FORECAST_LANES_BLAKE3: &str =
    "59b249eedb483ccad820b331c23adf5f39929309ab7a21a29c4edbb822651d6a";
const GOLDEN_FORECAST_LANES_BYTE_LEN: usize = 8215;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn lanes_path() -> PathBuf {
    repo_root().join("registries/forecast_lanes.toml")
}

fn lanes_digest() -> Digest {
    Digest::parse_hex(GOLDEN_FORECAST_LANES_BLAKE3).expect("valid golden digest")
}

fn sample_streams() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    (
        b"{\"quantiles\":{\"0.1\":95,\"0.5\":100,\"0.9\":106}}".to_vec(),
        b"{\"baseline\":\"seasonal_naive_v1\",\"value\":99}".to_vec(),
        b"{\"as_of\":\"2026-11-29T00:00:00Z\",\"series\":\"WPU1321\"}".to_vec(),
    )
}

fn sample_roster(synthetic: bool) -> OpportunityRoster {
    OpportunityRoster {
        schema: FORECAST_ROSTER_SCHEMA.to_string(),
        roster_id: "day1-m0-roster-001".to_string(),
        roster_principal: "independent-roster-custodian".to_string(),
        lanes_file_digest: lanes_digest(),
        synthetic,
        rows: vec![
            OpportunityRow {
                opportunity: "opp-rl03-2026m12".to_string(),
                lane: "RL-AGG-03".to_string(),
                publisher: "U.S. Bureau of Labor Statistics".to_string(),
                series: "WPU1321".to_string(),
                period: "2026-12".to_string(),
                support: "nation".to_string(),
                publisher_unit: "index_points".to_string(),
                outcome_vintage: "preliminary-2026-12".to_string(),
                coverage: "full-us-series".to_string(),
                missingness_policy: "withhold-if-unreleased".to_string(),
                scoring_baseline: FrozenScoringBaseline {
                    baseline_id: "bls-seasonal-naive-v1".to_string(),
                    scoring_rule: "crps-target-units".to_string(),
                    description: "12-month seasonal persistence on WPU1321 preliminary prints"
                        .to_string(),
                },
                lead_class: LeadClass::StrictForesight,
                intake_deadline_ns: ObservationTime(1_796_083_200_000_000_000), // 2026-12-01T00:00:00Z
                earliest_disclosure_lower_bound_ns: Some(ObservationTime(
                    1_799_971_200_000_000_000, // 2027-01-15T00:00:00Z
                )),
                resolver: "resolver.rl-agg-03.v1".to_string(),
                due: true,
            },
            OpportunityRow {
                opportunity: "opp-rl04-txdot-2026m12".to_string(),
                lane: "RL-AGG-04".to_string(),
                publisher: "TxDOT".to_string(),
                series: "item-247-grade1-type-a".to_string(),
                period: "2026-12".to_string(),
                support: "authority_letting_item".to_string(),
                publisher_unit: "USD/short_ton".to_string(),
                outcome_vintage: "first-bid-tab-2026-12".to_string(),
                coverage: "dfw-pilot-lettings".to_string(),
                missingness_policy: "withhold-cancelled-or-no-bid".to_string(),
                scoring_baseline: FrozenScoringBaseline {
                    baseline_id: "txdot-trailing-median-v1".to_string(),
                    scoring_rule: "crps-target-units".to_string(),
                    description: "Trailing 12-month median installed bid at same item grain"
                        .to_string(),
                },
                lead_class: LeadClass::StrictForesight,
                intake_deadline_ns: ObservationTime(1_796_083_200_000_000_000),
                earliest_disclosure_lower_bound_ns: Some(ObservationTime(
                    1_797_379_200_000_000_000,
                )),
                resolver: "resolver.rl-agg-04.v1".to_string(),
                due: true,
            },
        ],
    }
}

fn sample_commitment(roster_digest: Digest) -> ForecastCommitment {
    let (dist, base, inp) = sample_streams();
    ForecastCommitment {
        schema: FORECAST_COMMITMENT_SCHEMA.to_string(),
        roster_digest,
        opportunity: "opp-rl03-2026m12".to_string(),
        author: "forecaster-alpha".to_string(),
        lane: "RL-AGG-03".to_string(),
        segment: "m0-day1-prospective".to_string(),
        lead_class: LeadClass::StrictForesight,
        unit: "index_points".to_string(),
        target_vintage: "preliminary-2026-12".to_string(),
        model: Digest::of_bytes(b"model-artifact-v1"),
        distribution_manifest: ByteManifestDigest::from_bytes(StreamRole::Distribution, &dist)
            .expect("dist manifest"),
        baseline: "bls-seasonal-naive-v1".to_string(),
        baseline_manifest: ByteManifestDigest::from_bytes(StreamRole::Baseline, &base)
            .expect("base manifest"),
        input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &inp)
            .expect("input manifest"),
        valid_at: ObservationTime(1_796_083_200_000_000_000),
        known_at: AvailabilityBound {
            lower_bound_ns: Some(ObservationTime(1_795_910_400_000_000_000)),
            upper_bound_ns: Some(ObservationTime(1_795_996_800_000_000_000)),
        },
        resolver: "resolver.rl-agg-03.v1".to_string(),
    }
}

fn sample_trust_config(synthetic_fixture_only: bool) -> WitnessTrustConfig {
    WitnessTrustConfig {
        trust_root_id: "fixture-trust-root-01".to_string(),
        witness_principal: "external-timestamp-authority".to_string(),
        verification_endpoint_or_key: "ed25519:fixture-public-key-not-agent-owned".to_string(),
        synthetic_fixture_only,
    }
}

/// Synthetic fixture witness: unsigned, so it is admissible only under a
/// `synthetic_fixture_only` trust root (metadata-only checks) on a synthetic roster.
fn sample_witness(commitment_digest: Digest, upper_bound_ns: Option<i128>) -> IntakeWitnessRecord {
    IntakeWitnessRecord {
        witness_id: "wit-0001".to_string(),
        witness_principal: "external-timestamp-authority".to_string(),
        trust_root_id: "fixture-trust-root-01".to_string(),
        commitment_digest,
        purpose: COMMITMENT_SIGNING_PURPOSE.to_string(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: upper_bound_ns.map(ObservationTime),
        proof_digest: Digest::of_bytes(b"synthetic-fixture-time-proof"),
        signature: None,
    }
}

// ---------------------------------------------------------------------------
// 1. Golden test & standalone registry-check for `registries/forecast_lanes.toml`
// ---------------------------------------------------------------------------

#[test]
fn golden_forecast_lanes_toml_pins_bytes_digest_and_five_lanes() {
    let raw = fs::read(lanes_path()).expect("read registries/forecast_lanes.toml");
    assert_eq!(
        raw.len(),
        GOLDEN_FORECAST_LANES_BYTE_LEN,
        "forecast_lanes.toml byte length drifted from pinned golden"
    );

    let (registry, digest) =
        validate_forecast_lanes_toml(&raw).expect("forecast_lanes.toml must pass strict check");
    assert_eq!(
        digest.to_hex(),
        GOLDEN_FORECAST_LANES_BLAKE3,
        "forecast_lanes.toml BLAKE3-256 digest drifted from pinned golden"
    );
    assert_eq!(registry.schema_version, FORECAST_LANES_SCHEMA);
    assert!(!registry.operating_skill_claim);
    assert_eq!(registry.claim_ceiling, CLAIM_CEILING_PUBLIC_MONITOR);

    let ids: Vec<&str> = registry.lanes.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, EXPECTED_LANE_IDS.to_vec());
    assert_eq!(
        registry.lanes[0].measurand_family,
        MeasurandFamily::Contract
    );
    assert_eq!(registry.lanes[1].measurand_family, MeasurandFamily::World);
    assert_eq!(
        registry.lanes[2].measurand_family,
        MeasurandFamily::Contract
    );
    assert_eq!(
        registry.lanes[3].measurand_family,
        MeasurandFamily::Contract
    );
    assert_eq!(registry.lanes[4].measurand_family, MeasurandFamily::World);
    for lane in &registry.lanes {
        assert_eq!(lane.role, "monitor");
        assert!(!lane.target.trim().is_empty());
        assert!(!lane.unit.trim().is_empty());
        assert!(!lane.cutoff_strict_foresight.trim().is_empty());
        assert!(!lane.cutoff_registered_nowcast.trim().is_empty());
        assert!(!lane.vintage_rule.trim().is_empty());
    }
}

#[test]
fn lanes_registry_check_rejects_sixth_lane_duplicate_missing_vintage_and_skill_claim() {
    let base = fs::read_to_string(lanes_path()).expect("read forecast_lanes.toml");

    // 1. Sixth lane rejected
    let sixth = format!(
        "{base}\n[[lanes]]\nid = \"RL-AGG-06\"\nname = \"Extra\"\npublisher = \"X\"\nsource_group = \"x\"\nmeasurand_family = \"World\"\nrole = \"monitor\"\ntarget = \"t\"\nunit = \"u\"\ncutoff_strict_foresight = \"c1\"\ncutoff_registered_nowcast = \"c2\"\nvintage_rule = \"v\"\nmissingness_policy = \"m\"\nclaim_limit = \"l\"\npower_status = \"Pending\"\npower_sensitivity = \"s\"\n"
    );
    let err = validate_forecast_lanes_toml(sixth.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // 2. Duplicate lane id rejected
    let duplicate = base.replacen("id = \"RL-AGG-02\"", "id = \"RL-AGG-01\"", 1);
    let err = validate_forecast_lanes_toml(duplicate.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // 3. Lane without vintage rule (empty vintage_rule) rejected
    let empty_vintage = base.replacen(
        "vintage_rule = \"First-filed quarterly earnings release or Form 10-Q/10-K print for the named quarter; retain definition breaks, restatements and missing values as distinct later vintages without overwriting the initial target (E018, E195, E1018)\"",
        "vintage_rule = \"   \"",
        1,
    );
    let err = validate_forecast_lanes_toml(empty_vintage.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // 4. Missing vintage_rule key entirely rejected
    let dropped_vintage = base
        .lines()
        .filter(|line| !line.starts_with("vintage_rule = \"First-filed"))
        .collect::<Vec<_>>()
        .join("\n");
    let err = validate_forecast_lanes_toml(dropped_vintage.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // 5. operating_skill_claim = true rejected (ADJ-P-6)
    let skill_true = base.replacen(
        "operating_skill_claim = false",
        "operating_skill_claim = true",
        1,
    );
    let err = validate_forecast_lanes_toml(skill_true.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));

    // 6. Unknown field rejected
    let unknown_field = format!("extra_unknown = 1\n{base}");
    let err = validate_forecast_lanes_toml(unknown_field.as_bytes()).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
}

// ---------------------------------------------------------------------------
// 2. RFC 8785 JCS canonical encoding, BLAKE3-256 known-answer & strict rejects
// ---------------------------------------------------------------------------

#[test]
fn commitment_canonical_jcs_known_answer_reordered_keys_and_alternate_escapes() {
    let roster = sample_roster(true);
    let (_, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .expect("valid roster");
    let commitment = sample_commitment(roster_digest);

    let (canonical_bytes, digest) = commitment
        .canonical_bytes_and_digest()
        .expect("canonical encode");
    let canonical_str = std::str::from_utf8(&canonical_bytes).expect("utf8");

    // Verify RFC 8785 JCS key order: `author` precedes `baseline`, `schema` precedes `segment`, etc.
    let author_pos = canonical_str.find("\"author\":").expect("author key");
    let baseline_pos = canonical_str.find("\"baseline\":").expect("baseline key");
    let schema_pos = canonical_str.find("\"schema\":").expect("schema key");
    let valid_at_pos = canonical_str.find("\"valid_at\":").expect("valid_at key");
    assert!(author_pos < baseline_pos);
    assert!(baseline_pos < schema_pos);
    assert!(schema_pos < valid_at_pos);
    // Digest equals direct BLAKE3-256 of canonical JCS UTF-8 bytes.
    assert_eq!(digest, Digest::of_bytes(&canonical_bytes));

    // Reconstruct a manually reordered, pretty-printed copy with alternate JSON escapes
    // (`\u0073chema`, `\u0061uthor`, `\/`, `\u002d`) and verify identical canonical bytes & digest.
    let reordered_alt_escaped = format!(
        r#"{{
            "resolver" : "resolver.rl\u002dagg\u002d03.v1",
            "valid_at" : "1796083200000000000",
            "known_at" : {{
                "upper_bound_ns" : "1795996800000000000",
                "lower_bound_ns" : "1795910400000000000"
            }},
            "unit" : "index_points",
            "target_vintage" : "preliminary\u002d2026\u002d12",
            "segment" : "m0\u002dday1\u002dprospective",
            "\u0073chema" : "fquarry.forecast_commitment.v1",
            "roster_digest" : "{roster_digest}",
            "opportunity" : "opp\u002drl03\u002d2026m12",
            "model" : "{model}",
            "lead_class" : "StrictForesight",
            "lane" : "RL\u002dAGG\u002d03",
            "input_manifest" : {{
                "blake3" : "{inp_b3}",
                "role" : "as_of_inputs",
                "byte_len" : {inp_len}
            }},
            "distribution_manifest" : {{
                "byte_len" : {dist_len},
                "blake3" : "{dist_b3}",
                "role" : "distribution"
            }},
            "baseline_manifest" : {{
                "role" : "baseline",
                "blake3" : "{base_b3}",
                "byte_len" : {base_len}
            }},
            "baseline" : "bls\u002dseasonal\u002dnaive\u002dv1",
            "\u0061uthor" : "forecaster\u002dalpha"
        }}"#,
        roster_digest = commitment.roster_digest,
        model = commitment.model,
        inp_b3 = commitment.input_manifest.blake3,
        inp_len = commitment.input_manifest.byte_len,
        dist_b3 = commitment.distribution_manifest.blake3,
        dist_len = commitment.distribution_manifest.byte_len,
        base_b3 = commitment.baseline_manifest.blake3,
        base_len = commitment.baseline_manifest.byte_len,
    );

    let (decoded, recomputed_bytes, recomputed_digest) =
        decode_commitment_strict(reordered_alt_escaped.as_bytes())
            .expect("reordered alternate-escape copy must decode and canonicalize cleanly");
    assert_eq!(decoded, commitment);
    assert_eq!(recomputed_bytes, canonical_bytes);
    assert_eq!(recomputed_digest, digest);

    // Also verify slash escape normalization in generic JCS canonicalization:
    let (jcs_a, dig_a) = canonicalize_strict_json_bytes(br#"{"b":"x\/y","\u0061":"ok"}"#).unwrap();
    let (jcs_b, dig_b) = canonicalize_strict_json_bytes(br#"{"a":"ok","b":"x/y"}"#).unwrap();
    assert_eq!(jcs_a, br#"{"a":"ok","b":"x/y"}"#);
    assert_eq!(jcs_a, jcs_b);
    assert_eq!(dig_a, dig_b);
}

#[test]
fn strict_json_rejects_negative_zero_duplicate_keys_and_unpaired_surrogates() {
    for neg_zero in [
        br#"{"x":-0}"#.as_slice(),
        br#"{"x":-0.0}"#.as_slice(),
        br#"{"x":-0e0}"#.as_slice(),
        br#"{"nested":{"y":-0.00E+5}}"#.as_slice(),
    ] {
        let err = parse_strict_json(neg_zero).unwrap_err();
        assert_eq!(err.code.as_deref(), Some(REF_WIRE_VALIDATION));
        assert_eq!(err.exit_code, 8);
    }

    for dup_payload in [
        br#"{"a":1,"a":2}"#.as_slice(),
        br#"{"a":1,"\u0061":2}"#.as_slice(),
        br#"{"outer":{"k":1,"k":2}}"#.as_slice(),
        br#"{"outer":{"\u006b":1,"k":2}}"#.as_slice(),
    ] {
        let err = parse_strict_json(dup_payload).unwrap_err();
        assert_eq!(err.code.as_deref(), Some(REF_WIRE_VALIDATION));
        assert_eq!(err.exit_code, 8);
    }

    for bad_surrogate in [
        br#"{"s":"\uD800"}"#.as_slice(),
        br#"{"s":"\uDC00"}"#.as_slice(),
        br#"{"s":"\uD83Dabc"}"#.as_slice(),
    ] {
        let err = parse_strict_json(bad_surrogate).unwrap_err();
        assert_eq!(err.code.as_deref(), Some(REF_WIRE_VALIDATION));
        assert_eq!(err.exit_code, 8);
    }

    // Valid astral surrogate pair decodes cleanly and serializes as raw UTF-8 per RFC 8785.
    let (jcs, _) = canonicalize_strict_json_bytes(br#"{"s":"\uD83D\uDE80"}"#).unwrap();
    assert_eq!(jcs, "{\"s\":\"\u{1F680}\"}".as_bytes());
}

#[test]
fn canonical_timestamp_codec_checks_exact_decimal_string_grammar() {
    assert_eq!(ObservationTime::parse_canonical_decimal("0").unwrap().0, 0);
    assert_eq!(
        ObservationTime::parse_canonical_decimal("9007199254740993")
            .unwrap()
            .0,
        9_007_199_254_740_993
    );
    assert_eq!(
        ObservationTime::parse_canonical_decimal("-170141183460469231731687303715884105728")
            .unwrap()
            .0,
        i128::MIN
    );

    for bad in [
        "",
        "+1",
        "01",
        "-0",
        "-01",
        " 1",
        "1 ",
        "1.5",
        "1e3",
        "170141183460469231731687303715884105728", // i128::MAX + 1
    ] {
        let err = ObservationTime::parse_canonical_decimal(bad).unwrap_err();
        assert_eq!(err.code.as_deref(), Some(REF_WIRE_VALIDATION));
    }

    // Unquoted JSON number rejected for ObservationTime
    let err = serde_json::from_str::<ObservationTime>("1796083200000000000").unwrap_err();
    assert!(err.to_string().contains("string"));
}

// ---------------------------------------------------------------------------
// 3. Forbidden preimage fields & pinned byte-stream manifest checks
// ---------------------------------------------------------------------------

#[test]
fn commitment_rejects_any_id_witness_receipt_or_cut_in_preimage() {
    let roster = sample_roster(true);
    let (_, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    let commitment = sample_commitment(roster_digest);
    let (canonical, _) = commitment.canonical_bytes_and_digest().unwrap();
    let base_str = std::str::from_utf8(&canonical).unwrap();

    for forbidden in FORBIDDEN_PREIMAGE_FIELDS {
        let injected = format!(
            "{{\"{forbidden}\":\"should-not-be-here\",{}",
            &base_str[1..]
        );
        let err = decode_commitment_strict(injected.as_bytes()).unwrap_err();
        assert_eq!(
            err.code.as_deref(),
            Some(REF_EDITION_ROSTER_OR_CHRONOLOGY),
            "forbidden preimage field `{forbidden}` must fail with FQUARRY-REF-222"
        );
        assert_eq!(err.exit_code, 8);
    }
}

#[test]
fn pinned_stream_manifests_verify_length_digest_and_role() {
    let roster = sample_roster(true);
    let (_, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    let commitment = sample_commitment(roster_digest);
    let (dist, base, inp) = sample_streams();

    commitment
        .verify_pinned_streams(&dist, &base, &inp)
        .expect("exact pinned streams pass");

    // Length mismatch on distribution
    let mut dist_extra = dist.clone();
    dist_extra.push(b' ');
    let err = commitment
        .verify_pinned_streams(&dist_extra, &base, &inp)
        .unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));

    // Same-length 1-byte tamper on baseline
    let mut base_tampered = base.clone();
    base_tampered[0] ^= 0x01;
    let err = commitment
        .verify_pinned_streams(&dist, &base_tampered, &inp)
        .unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));

    // Same-length 1-byte tamper on as_of_inputs
    let mut inp_tampered = inp.clone();
    inp_tampered[0] ^= 0x01;
    let err = commitment
        .verify_pinned_streams(&dist, &base, &inp_tampered)
        .unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));

    // Role swap rejected
    let mut swapped = commitment.clone();
    swapped.distribution_manifest.role = StreamRole::Baseline;
    let err = swapped.validate_intrinsic().unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
}

// ---------------------------------------------------------------------------
// 4. Dual time inequalities, host-clock refusal, OPEN-FCST-1 & owner config
// ---------------------------------------------------------------------------

#[test]
fn dual_time_inequality_checks_strict_precedence_host_clock_and_missing_bounds() {
    let deadline = 1_000_i128;
    let disclosure = 2_000_i128;

    // Strictly less than both -> Eligible
    let ok = evaluate_chronology(
        Some(999),
        deadline,
        Some(disclosure),
        TimeProofSource::IndependentWitness,
        "author-a",
        "witness-b",
    );
    assert!(ok.is_eligible());

    // Equality with intake deadline FAILS ("strictly precede") -> Late / REF-308
    let eq_deadline = evaluate_chronology(
        Some(1_000),
        deadline,
        Some(disclosure),
        TimeProofSource::IndependentWitness,
        "author-a",
        "witness-b",
    );
    assert!(!eq_deadline.is_eligible());
    assert!(matches!(
        eq_deadline,
        ChronologyVerdict::Withheld {
            disposition: DispositionKind::Late,
            ref refusal_code,
            exit_code: 8,
            ..
        } if refusal_code == REF_INTAKE_UNWITNESSED_OR_LATE
    ));

    // Equality with disclosure lower bound FAILS ("strictly precede") -> Retrospective / REF-222
    let eq_disclosure = evaluate_chronology(
        Some(2_000),
        3_000,
        Some(2_000),
        TimeProofSource::IndependentWitness,
        "author-a",
        "witness-b",
    );
    assert!(!eq_disclosure.is_eligible());
    assert!(matches!(
        eq_disclosure,
        ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            ref refusal_code,
            exit_code: 8,
            ..
        } if refusal_code == REF_EDITION_ROSTER_OR_CHRONOLOGY
    ));

    // Host clock is NEVER a valid time proof even if strictly earlier (E136)
    let host_clock = evaluate_chronology(
        Some(1),
        deadline,
        Some(disclosure),
        TimeProofSource::HostClock,
        "author-a",
        "witness-b",
    );
    assert!(!host_clock.is_eligible());
    assert!(matches!(
        host_clock,
        ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            ref refusal_code,
            exit_code: 8,
            ..
        } if refusal_code == REF_INTAKE_UNWITNESSED_OR_LATE
    ));

    // Self-witness rejected (author == witness_principal)
    let self_wit = evaluate_chronology(
        Some(1),
        deadline,
        Some(disclosure),
        TimeProofSource::IndependentWitness,
        "same-principal",
        "same-principal",
    );
    assert!(!self_wit.is_eligible());

    // Missing witness upper bound -> OPEN-FCST-1 Retrospective default
    let missing_witness_bound = evaluate_chronology(
        None,
        deadline,
        Some(disclosure),
        TimeProofSource::IndependentWitness,
        "author-a",
        "witness-b",
    );
    assert!(matches!(
        missing_witness_bound,
        ChronologyVerdict::Withheld {
            disposition: DispositionKind::Retrospective,
            ref refusal_code,
            exit_code: 8,
            ..
        } if refusal_code == REF_INTAKE_UNWITNESSED_OR_LATE
    ));

    // Missing disclosure lower bound -> OPEN-FCST-1 Pending default
    let missing_disclosure_bound = evaluate_chronology(
        Some(500),
        deadline,
        None,
        TimeProofSource::IndependentWitness,
        "author-a",
        "witness-b",
    );
    assert!(matches!(
        missing_disclosure_bound,
        ChronologyVerdict::Withheld {
            disposition: DispositionKind::Pending,
            ref refusal_code,
            exit_code: 8,
            ..
        } if refusal_code == REF_EDITION_ROSTER_OR_CHRONOLOGY
    ));
}

#[test]
fn owner_gated_witness_config_refuses_absent_or_synthetic_in_live_mode() {
    // Absent owner config -> FQUARRY-REF-308 (exit 8)
    let err = load_witness_trust_config(None, None, false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);

    // Synthetic-only config rejected when allow_synthetic = false
    let dir = TempDir::new().unwrap();
    let cfg_path = dir.path().join("witness_cfg.json");
    let cfg = sample_trust_config(true);
    let (cfg_bytes, _) = encode_jcs_and_digest(&cfg).unwrap();
    fs::write(&cfg_path, &cfg_bytes).unwrap();

    let err = load_witness_trust_config(Some(&cfg_path), None, false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);

    // Accepted only when allow_synthetic = true (explicit fixture mode)
    let loaded = load_witness_trust_config(Some(&cfg_path), None, true).unwrap();
    assert_eq!(loaded, cfg);
}

#[test]
fn roster_conflicts_self_fixed_and_open_due_rows_are_detected() {
    let roster = sample_roster(true);
    let (_, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();

    // Alternate scoring baseline conflicts with FQUARRY-REF-221 (exit 6)
    let mut bad_baseline = sample_commitment(roster_digest);
    bad_baseline.baseline = "rogue-comparator-v9".to_string();
    let err = bad_baseline
        .validate_against_roster(&roster, roster_digest)
        .unwrap_err();
    assert_eq!(
        err.code.as_deref(),
        Some(REF_OPPORTUNITY_OR_BASELINE_CONFLICT)
    );
    assert_eq!(err.exit_code, 6);

    // Self-fixed roster (author == roster_principal) rejected with FQUARRY-REF-222 (exit 8)
    let mut self_fixed = sample_commitment(roster_digest);
    self_fixed.author = roster.roster_principal.clone();
    let err = self_fixed
        .validate_against_roster(&roster, roster_digest)
        .unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // Due row with neither commitment nor disposition is reported OPEN
    let report = audit_roster_coverage(&roster, &["opp-rl03-2026m12".to_string()], &[]).unwrap();
    assert!(!report.complete);
    assert_eq!(report.due_rows, 2);
    assert_eq!(report.committed_rows, 1);
    assert_eq!(report.disposition_rows, 0);
    assert_eq!(report.open_due_rows, vec!["opp-rl04-txdot-2026m12"]);
}

// ---------------------------------------------------------------------------
// 5. Day-1 tape header, sealing, exact-byte verify & CLI subcommand paths
// ---------------------------------------------------------------------------

#[test]
fn day1_tape_seal_verify_roundtrip_tamper_and_retrospective_only_mode() {
    let dir = TempDir::new().unwrap();
    let tape_dir = dir.path().join("synthetic_tape");
    fs::create_dir_all(&tape_dir).unwrap();

    // Freeze roster
    let roster = sample_roster(true);
    let (roster_jcs, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    fs::write(tape_dir.join("roster.json"), &roster_jcs).unwrap();
    assert_eq!(decode_roster_strict(&roster_jcs).unwrap(), roster);

    // Write commitment for row 1 + witness record (strictly outside commitment preimage)
    let commitment = sample_commitment(roster_digest);
    let (dist, base, inp) = sample_streams();
    let (_, comm_digest) =
        write_commitment_artifacts(&tape_dir, &commitment, &dist, &base, &inp).unwrap();
    let trust_cfg = sample_trust_config(true);
    let witness = sample_witness(comm_digest, Some(1_795_996_800_000_000_000));
    let (wit_jcs, _) = encode_jcs_and_digest(&witness).unwrap();
    fs::create_dir_all(tape_dir.join("witnesses")).unwrap();
    fs::write(tape_dir.join("witnesses/opp-rl03-2026m12.json"), &wit_jcs).unwrap();

    // Before recording disposition for row 2, sealing fails with FQUARRY-REF-223 (open due row)
    let err = seal_day1_tape(&lanes_path(), &tape_dir, Some(&trust_cfg), true).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_COVERAGE_OR_INFO_MISSING));
    assert_eq!(err.exit_code, 4);

    // Record evidenced disposition for row 2
    let disp = RowDispositionRecord {
        opportunity: "opp-rl04-txdot-2026m12".to_string(),
        kind: DispositionKind::Declined,
        evidence_summary: "Owner deferred RL-AGG-04 initial letting row pending grain audit"
            .to_string(),
        evidence_digest: Some(Digest::of_bytes(b"disposition-note-001")),
        refusal_code: None,
    };
    let (disp_jcs, _) = encode_jcs_and_digest(&disp).unwrap();
    fs::create_dir_all(tape_dir.join("dispositions")).unwrap();
    fs::write(
        tape_dir.join("dispositions/opp-rl04-txdot-2026m12.json"),
        &disp_jcs,
    )
    .unwrap();

    // Seal tape and verify tape header names codec version, digest algorithm, lanes & roster digests
    let (header, _, seal_digest) =
        seal_day1_tape(&lanes_path(), &tape_dir, Some(&trust_cfg), true).unwrap();
    assert_eq!(header.schema, FORECAST_TAPE_HEADER_SCHEMA);
    assert_eq!(header.codec_version, CODEC_VERSION);
    assert_eq!(header.digest_algorithm, DIGEST_ALGORITHM);
    assert_eq!(header.lanes_file_digest, lanes_digest());
    assert_eq!(header.roster_digest, roster_digest);
    assert_eq!(header.trust_status, TapeTrustStatus::SyntheticFixtureOnly);
    assert_eq!(header.due_rows, 2);
    assert_eq!(header.committed_rows, 1);
    assert_eq!(header.disposition_rows, 1);
    assert_eq!(header.open_rows, 0);

    let (verified_header, verified_digest) =
        verify_day1_tape(&lanes_path(), &tape_dir, Some(&trust_cfg), true).unwrap();
    assert_eq!(verified_header, header);
    assert_eq!(verified_digest, seal_digest);

    // Verify witness mismatch caught by verify_intake_witness
    let mut wrong_wit = witness.clone();
    wrong_wit.commitment_digest = Digest::of_bytes(b"different-commitment");
    let err = verify_intake_witness(
        &wrong_wit,
        &trust_cfg,
        &commitment,
        comm_digest,
        &roster.rows[0],
    )
    .unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));

    // Tamper 1 byte in pinned baseline stream -> verify_day1_tape fails!
    let base_file = tape_dir.join("commitments/opp-rl03-2026m12/baseline.bin");
    let mut tampered = fs::read(&base_file).unwrap();
    tampered[0] ^= 0xff;
    fs::write(&base_file, &tampered).unwrap();
    let err = verify_day1_tape(&lanes_path(), &tape_dir, Some(&trust_cfg), true).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // Real non-synthetic roster with absent owner witness: retrospective-only dispositions seal cleanly
    let live_dir = dir.path().join("retrospective_tape");
    fs::create_dir_all(live_dir.join("dispositions")).unwrap();
    let live_roster = sample_roster(false);
    let (live_jcs, _) = live_roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    fs::write(live_dir.join("roster.json"), &live_jcs).unwrap();
    for row in &live_roster.rows {
        let d = RowDispositionRecord {
            opportunity: row.opportunity.clone(),
            kind: DispositionKind::Retrospective,
            evidence_summary:
                "Owner-provisioned independent witness trust root absent (OPEN-FCST-1)".to_string(),
            evidence_digest: None,
            refusal_code: Some(REF_INTAKE_UNWITNESSED_OR_LATE.to_string()),
        };
        let (dj, _) = encode_jcs_and_digest(&d).unwrap();
        fs::write(
            live_dir.join(format!("dispositions/{}.json", row.opportunity)),
            &dj,
        )
        .unwrap();
    }
    let (retro_header, _, _) = seal_day1_tape(&lanes_path(), &live_dir, None, false).unwrap();
    assert!(!retro_header.synthetic);
    assert_eq!(
        retro_header.trust_status,
        TapeTrustStatus::RetrospectiveOnlyOwnerWitnessAbsent
    );
    assert_eq!(retro_header.committed_rows, 0);
    assert_eq!(retro_header.disposition_rows, 2);
}

#[test]
fn cli_dispatcher_exits_zero_on_valid_lanes_and_two_on_unknown_subcommand() {
    let lanes = lanes_path().display().to_string();
    let ok_code = run_cli(&[
        "check-lanes".to_string(),
        "--file".to_string(),
        lanes,
        "--expected-digest".to_string(),
        GOLDEN_FORECAST_LANES_BLAKE3.to_string(),
    ]);
    assert_eq!(ok_code, 0);

    let bad_code = run_cli(&["not-a-subcommand".to_string()]);
    assert_eq!(bad_code, 2);
}

#[test]
fn opportunity_id_and_tape_paths_reject_traversal_and_stray_files() {
    for bad in ["", ".", "..", "../escape", "a/b", "a\\b", "opp with space"] {
        let err = validate_safe_opportunity_id(bad).unwrap_err();
        assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
        assert_eq!(err.exit_code, 8);
    }

    // Stray disposition file outside frozen roster is rejected by seal_day1_tape
    let dir = TempDir::new().unwrap();
    let tape_dir = dir.path().join("stray_tape");
    fs::create_dir_all(tape_dir.join("dispositions")).unwrap();
    let roster = sample_roster(false);
    let (jcs, _) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    fs::write(tape_dir.join("roster.json"), &jcs).unwrap();
    fs::write(tape_dir.join("dispositions/stray-unlisted-opp.json"), b"{}").unwrap();
    let err = seal_day1_tape(&lanes_path(), &tape_dir, None, false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);
}

fn encode_test_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn test_live_witness_config_for_seed(seed: [u8; 32]) -> (SigningKey, WitnessTrustConfig) {
    let signing_key = SigningKey::from_bytes(&seed);
    let pk_hex = encode_test_hex(signing_key.verifying_key().as_bytes());
    let cfg = WitnessTrustConfig {
        trust_root_id: "test-owner-trust-root-01".to_string(),
        witness_principal: "external-timestamp-authority".to_string(),
        verification_endpoint_or_key: format!("ed25519:{pk_hex}"),
        synthetic_fixture_only: false,
    };
    (signing_key, cfg)
}

/// Time evidence for one commitment: a manifest signed by `signing_key`, under a chain mined here whose
/// median later block time is `upper_bound_ns`.
fn mined_time_evidence(
    signing_key: &SigningKey,
    commitment_digest: Digest,
    upper_bound_ns: i128,
) -> TimeEvidence {
    let salt = HexBytes([0x42; 32]);
    let entry = commitment_entry(
        CommitmentKind::Forecast,
        &salt,
        &HexBytes(*commitment_digest.as_bytes()),
    );
    let manifest = CommitmentManifest::after(None, vec![entry]).unwrap();
    let subject = manifest.subject().unwrap();
    let median = u32::try_from(upper_bound_ns / 1_000_000_000).unwrap();
    let signature = signing_key.sign(&manifest.signing_preimage().unwrap());
    TimeEvidence {
        schema: TIME_EVIDENCE_SCHEMA.to_string(),
        manifest,
        manifest_signature: HexBytes(signature.to_bytes()),
        salt,
        proof: TimeAnchorProof {
            schema: TIME_ANCHOR_SCHEMA.to_string(),
            subject,
            steps: vec![AnchorStep::Sha256],
            headers: mine_on(sha256(&subject.0), median),
        },
    }
}

/// [`mined_time_evidence`] from the live test witness.
fn live_time_evidence(commitment_digest: Digest, upper_bound_ns: i128) -> TimeEvidence {
    let signing_key = SigningKey::from_bytes(&LIVE_WITNESS_SEED);
    mined_time_evidence(&signing_key, commitment_digest, upper_bound_ns)
}

fn proof_digest(evidence: &TimeEvidence) -> Digest {
    Digest::parse_hex(&evidence.proof.digest().unwrap().to_string()).unwrap()
}

/// The library check with honest time evidence for the bound that the record claims, so that a refusal
/// comes from the record itself.
fn verify_intake_witness(
    witness: &IntakeWitnessRecord,
    trust_config: &WitnessTrustConfig,
    commitment: &ForecastCommitment,
    commitment_digest: Digest,
    row: &OpportunityRow,
) -> Result<ChronologyVerdict, ForecastError> {
    let bound = witness
        .upper_time_bound_ns
        .map_or(LIVE_UPPER_BOUND_NS, |t| t.0);
    let evidence = live_time_evidence(commitment_digest, bound);
    xtask::forecast_day1::verify_intake_witness(
        witness,
        Some(&evidence.to_bytes().unwrap()),
        trust_config,
        &TEST_ANCHOR_POLICY,
        commitment,
        commitment_digest,
        row,
    )
}

#[test]
fn forged_self_authored_witness_refused_in_non_synthetic_mode() {
    // SWEEP finding 1 reproduction: with synthetic_fixture_only = false, a self-authored
    // IndependentWitness record with an unverified proof_digest (and no valid Ed25519 signature
    // over witness_signing_preimage(commitment_digest)) must be refused with FQUARRY-REF-308 (exit 8)
    // and must NEVER seal as OwnerWitnessProvisioned (OPEN-FCST-1).
    let roster = sample_roster(false);
    let (roster_jcs, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    let commitment = sample_commitment(roster_digest);
    let (dist, base, inp) = sample_streams();

    let dir = TempDir::new().unwrap();
    let tape_dir = dir.path().join("forged_live_tape");
    fs::create_dir_all(tape_dir.join("witnesses")).unwrap();
    fs::create_dir_all(tape_dir.join("dispositions")).unwrap();
    fs::write(tape_dir.join("roster.json"), &roster_jcs).unwrap();
    let (_, comm_digest) =
        write_commitment_artifacts(&tape_dir, &commitment, &dist, &base, &inp).unwrap();

    // Case A: non-synthetic config with placeholder non-key endpoint + self-authored witness.
    let placeholder_live_cfg = sample_trust_config(false);
    let forged_placeholder_witness = IntakeWitnessRecord {
        witness_id: "forged-wit-0001".to_string(),
        witness_principal: placeholder_live_cfg.witness_principal.clone(),
        trust_root_id: placeholder_live_cfg.trust_root_id.clone(),
        commitment_digest: comm_digest,
        purpose: COMMITMENT_SIGNING_PURPOSE.to_string(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(ObservationTime(1_795_996_800_000_000_000)),
        proof_digest: Digest::of_bytes(b"self-authored-unverified-proof"),
        signature: None,
    };
    let err = verify_intake_witness(
        &forged_placeholder_witness,
        &placeholder_live_cfg,
        &commitment,
        comm_digest,
        &roster.rows[0],
    )
    .expect_err("forged witness against placeholder live key must fail closed");
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);

    // Case B: non-synthetic config with a real test Ed25519 verifying key, but forged unsigned witness.
    let (_sk, live_cfg) = test_live_witness_config_for_seed([0x11; 32]);
    let forged_live_witness = IntakeWitnessRecord {
        witness_id: "forged-wit-0002".to_string(),
        witness_principal: live_cfg.witness_principal.clone(),
        trust_root_id: live_cfg.trust_root_id.clone(),
        commitment_digest: comm_digest,
        purpose: COMMITMENT_SIGNING_PURPOSE.to_string(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(ObservationTime(1_795_996_800_000_000_000)),
        proof_digest: Digest::of_bytes(b"forged-without-signing-key"),
        signature: None,
    };
    let err = verify_intake_witness(
        &forged_live_witness,
        &live_cfg,
        &commitment,
        comm_digest,
        &roster.rows[0],
    )
    .expect_err("forged unsigned witness in non-synthetic mode must fail closed");
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);

    // Sealing a live tape with the forged witness must also refuse with FQUARRY-REF-308 (exit 8)
    // and never emit OwnerWitnessProvisioned.
    let (wit_jcs, _) = encode_jcs_and_digest(&forged_live_witness).unwrap();
    fs::write(tape_dir.join("witnesses/opp-rl03-2026m12.json"), &wit_jcs).unwrap();
    let disp = RowDispositionRecord {
        opportunity: "opp-rl04-txdot-2026m12".to_string(),
        kind: DispositionKind::Declined,
        evidence_summary: "declined in forged-witness repro".to_string(),
        evidence_digest: None,
        refusal_code: None,
    };
    let (disp_jcs, _) = encode_jcs_and_digest(&disp).unwrap();
    fs::write(
        tape_dir.join("dispositions/opp-rl04-txdot-2026m12.json"),
        &disp_jcs,
    )
    .unwrap();

    let err = seal_day1_tape(&lanes_path(), &tape_dir, Some(&live_cfg), false).expect_err(
        "seal_day1_tape must refuse forged witness and never seal OwnerWitnessProvisioned",
    );
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);
}

#[test]
fn hand_edited_tape_header_trust_status_refused_by_verify_day1_tape() {
    // SWEEP finding 2 reproduction: verify_day1_tape must recompute expected trust_status from
    // (roster.synthetic, witness_config) and refuse hand-edited tape_header.json claiming
    // `owner_witness_provisioned` with FQUARRY-REF-222 (exit 8).
    let dir = TempDir::new().unwrap();

    // Case A: non-synthetic retrospective-only tape (witness_config = None), hand-edited to
    // trust_status = owner_witness_provisioned.
    let live_dir = dir.path().join("retro_forged_header");
    fs::create_dir_all(live_dir.join("dispositions")).unwrap();
    let live_roster = sample_roster(false);
    let (live_jcs, _) = live_roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    fs::write(live_dir.join("roster.json"), &live_jcs).unwrap();
    for row in &live_roster.rows {
        let d = RowDispositionRecord {
            opportunity: row.opportunity.clone(),
            kind: DispositionKind::Retrospective,
            evidence_summary: "owner witness absent (OPEN-FCST-1)".to_string(),
            evidence_digest: None,
            refusal_code: Some(REF_INTAKE_UNWITNESSED_OR_LATE.to_string()),
        };
        let (dj, _) = encode_jcs_and_digest(&d).unwrap();
        fs::write(
            live_dir.join(format!("dispositions/{}.json", row.opportunity)),
            &dj,
        )
        .unwrap();
    }
    let (mut forged_header, _, _) = seal_day1_tape(&lanes_path(), &live_dir, None, false).unwrap();
    assert_eq!(
        forged_header.trust_status,
        TapeTrustStatus::RetrospectiveOnlyOwnerWitnessAbsent
    );
    forged_header.trust_status = TapeTrustStatus::OwnerWitnessProvisioned;
    let (forged_bytes, _) = encode_jcs_and_digest(&forged_header).unwrap();
    fs::write(live_dir.join("tape_header.json"), &forged_bytes).unwrap();

    let err = verify_day1_tape(&lanes_path(), &live_dir, None, false)
        .expect_err("hand-edited trust_status = owner_witness_provisioned must be refused");
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);

    // Case B: synthetic fixture tape, hand-edited to trust_status = owner_witness_provisioned.
    let synth_dir = dir.path().join("synth_forged_header");
    fs::create_dir_all(synth_dir.join("witnesses")).unwrap();
    fs::create_dir_all(synth_dir.join("dispositions")).unwrap();
    let synth_roster = sample_roster(true);
    let (synth_jcs, synth_roster_digest) = synth_roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    fs::write(synth_dir.join("roster.json"), &synth_jcs).unwrap();
    let comm = sample_commitment(synth_roster_digest);
    let (dist, base, inp) = sample_streams();
    let (_, comm_digest) =
        write_commitment_artifacts(&synth_dir, &comm, &dist, &base, &inp).unwrap();
    let synth_cfg = sample_trust_config(true);
    let synth_wit = sample_witness(comm_digest, Some(1_795_996_800_000_000_000));
    let (wit_jcs, _) = encode_jcs_and_digest(&synth_wit).unwrap();
    fs::write(synth_dir.join("witnesses/opp-rl03-2026m12.json"), &wit_jcs).unwrap();
    let disp = RowDispositionRecord {
        opportunity: "opp-rl04-txdot-2026m12".to_string(),
        kind: DispositionKind::Declined,
        evidence_summary: "declined in synthetic repro".to_string(),
        evidence_digest: None,
        refusal_code: None,
    };
    let (disp_jcs, _) = encode_jcs_and_digest(&disp).unwrap();
    fs::write(
        synth_dir.join("dispositions/opp-rl04-txdot-2026m12.json"),
        &disp_jcs,
    )
    .unwrap();

    let (mut synth_header, _, _) =
        seal_day1_tape(&lanes_path(), &synth_dir, Some(&synth_cfg), true).unwrap();
    assert_eq!(
        synth_header.trust_status,
        TapeTrustStatus::SyntheticFixtureOnly
    );
    synth_header.trust_status = TapeTrustStatus::OwnerWitnessProvisioned;
    let (forged_synth_bytes, _) = encode_jcs_and_digest(&synth_header).unwrap();
    fs::write(synth_dir.join("tape_header.json"), &forged_synth_bytes).unwrap();

    // Ensure the tampered header actually deserializes as Day1TapeHeader with forged trust_status.
    let decoded: Day1TapeHeader = serde_json::from_slice(&forged_synth_bytes).unwrap();
    assert_eq!(
        decoded.trust_status,
        TapeTrustStatus::OwnerWitnessProvisioned
    );

    let err = verify_day1_tape(&lanes_path(), &synth_dir, Some(&synth_cfg), true)
        .expect_err("synthetic tape hand-edited to owner_witness_provisioned must be refused");
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);
}

// ---------------------------------------------------------------------------
// 5b. Live witness signatures: Ed25519 verify_strict over the bound preimage
// ---------------------------------------------------------------------------

/// Fixed test-only seeds. These are never real witness keys or trust roots.
const LIVE_WITNESS_SEED: [u8; 32] = [0x5a; 32];
const OTHER_WITNESS_SEED: [u8; 32] = [0xa5; 32];
/// 2026-11-30T00:00:00Z: strictly before row 0's intake deadline (2026-12-01T00:00:00Z)
/// and its earliest disclosure lower bound (2027-01-15T00:00:00Z).
const LIVE_UPPER_BOUND_NS: i128 = 1_795_996_800_000_000_000;
/// 2026-12-02T00:00:00Z: one day after row 0's intake deadline.
const LATE_UPPER_BOUND_NS: i128 = 1_796_169_600_000_000_000;
/// Ed25519 group order L = 2^252 + 27742317777372353535851937790883648493, little-endian.
const ED25519_L_LE: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
];

/// Non-synthetic roster, its canonical bytes, the row-0 commitment and its digest.
fn live_commitment_fixture() -> (OpportunityRoster, Vec<u8>, ForecastCommitment, Digest) {
    let roster = sample_roster(false);
    let (roster_jcs, roster_digest) = roster
        .canonical_bytes_and_digest(Some(lanes_digest()))
        .unwrap();
    let commitment = sample_commitment(roster_digest);
    let (_, comm_digest) = commitment.canonical_bytes_and_digest().unwrap();
    (roster, roster_jcs, commitment, comm_digest)
}

fn unsigned_live_witness(
    cfg: &WitnessTrustConfig,
    commitment_digest: Digest,
    upper_bound_ns: i128,
) -> IntakeWitnessRecord {
    IntakeWitnessRecord {
        witness_id: "wit-live-0001".to_string(),
        witness_principal: cfg.witness_principal.clone(),
        trust_root_id: cfg.trust_root_id.clone(),
        commitment_digest,
        purpose: COMMITMENT_SIGNING_PURPOSE.to_string(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: Some(ObservationTime(upper_bound_ns)),
        proof_digest: proof_digest(&live_time_evidence(commitment_digest, upper_bound_ns)),
        signature: None,
    }
}

/// Independent known-answer construction of the §12.4 witness signing preimage:
/// `be_u64(tag.len()) || tag || JCS(SignedJsonPayload)` with keys sorted by hand.
/// Fixture strings are plain ASCII without quotes or backslashes, so no escaping applies.
fn expected_witness_preimage(w: &IntakeWitnessRecord) -> Vec<u8> {
    let upper = match w.upper_time_bound_ns {
        Some(t) => format!("\"{}\"", t.0),
        None => "null".to_string(),
    };
    let source = match w.time_proof_source {
        TimeProofSource::IndependentWitness => "independent_witness",
        TimeProofSource::HostClock => "host_clock",
    };
    let jcs = format!(
        concat!(
            "{{\"body\":{{\"commitment_digest\":\"{}\",\"proof_digest\":\"{}\",\"purpose\":\"{}\",",
            "\"time_proof_source\":\"{}\",\"trust_root_id\":\"{}\",\"upper_time_bound_ns\":{},",
            "\"witness_id\":\"{}\",\"witness_principal\":\"{}\"}},\"codec\":\"rfc8785-jcs-v1\",",
            "\"purpose\":\"forecast_intake_witness\",\"schema\":\"fquarry.forecast_intake_witness.v1\"}}"
        ),
        encode_test_hex(w.commitment_digest.as_bytes()),
        encode_test_hex(w.proof_digest.as_bytes()),
        w.purpose,
        source,
        w.trust_root_id,
        upper,
        w.witness_id,
        w.witness_principal,
    );
    let tag = b"fquarry.forecast.intake_witness.sig.v1";
    let mut out = Vec::new();
    out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(jcs.as_bytes());
    out
}

/// Sign the record's preimage as the implementation builds it. The preimage bytes are
/// pinned independently by `witness_signing_preimage_known_answer_binds_every_field_but_signature`
/// and the positive test; signing the implementation's bytes here makes each replay negative
/// fail at its own assertion when the corresponding field binding is removed.
fn raw_witness_signature(signing_key: &SigningKey, unsigned: &IntakeWitnessRecord) -> [u8; 64] {
    signing_key
        .sign(&witness_signing_preimage(unsigned).unwrap())
        .to_bytes()
}

fn with_signature(
    record: &IntakeWitnessRecord,
    algorithm: &str,
    hex: String,
) -> IntakeWitnessRecord {
    let mut out = record.clone();
    out.signature = Some(WitnessSignature {
        algorithm: algorithm.to_string(),
        signature_hex: hex,
    });
    out
}

fn sign_witness(signing_key: &SigningKey, unsigned: &IntakeWitnessRecord) -> IntakeWitnessRecord {
    let sig = raw_witness_signature(signing_key, unsigned);
    with_signature(unsigned, "ed25519", encode_test_hex(&sig))
}

fn assert_refused_308(result: Result<ChronologyVerdict, ForecastError>, what: &str) {
    let err = result.expect_err(what);
    assert_eq!(
        err.code.as_deref(),
        Some(REF_INTAKE_UNWITNESSED_OR_LATE),
        "{what}: {err}"
    );
    assert_eq!(err.exit_code, 8, "{what}");
}

/// A refusal by the signature check itself. Time evidence would also refuse these records, so the test
/// has to see which check spoke.
fn assert_signature_refused(result: Result<ChronologyVerdict, ForecastError>, what: &str) {
    if let Err(err) = &result {
        assert!(
            err.message.contains("verify_strict failed"),
            "{what}: {err}"
        );
    }
    assert_refused_308(result, what);
}

fn write_declined_disposition(tape_dir: &Path, opportunity: &str) {
    let disp = RowDispositionRecord {
        opportunity: opportunity.to_string(),
        kind: DispositionKind::Declined,
        evidence_summary: "declined in live-witness fixture".to_string(),
        evidence_digest: None,
        refusal_code: None,
    };
    let (disp_jcs, _) = encode_jcs_and_digest(&disp).unwrap();
    fs::create_dir_all(tape_dir.join("dispositions")).unwrap();
    fs::write(
        tape_dir.join(format!("dispositions/{opportunity}.json")),
        &disp_jcs,
    )
    .unwrap();
}

/// Lay out a non-synthetic tape: frozen roster, the row-0 commitment with its pinned
/// streams and `witness`, and a declined disposition for row 1.
fn write_live_tape(
    root: &Path,
    name: &str,
    roster_jcs: &[u8],
    commitment: &ForecastCommitment,
    witness: &IntakeWitnessRecord,
) -> PathBuf {
    let tape_dir = root.join(name);
    fs::create_dir_all(tape_dir.join("witnesses")).unwrap();
    fs::write(tape_dir.join("roster.json"), roster_jcs).unwrap();
    let (dist, base, inp) = sample_streams();
    write_commitment_artifacts(&tape_dir, commitment, &dist, &base, &inp).unwrap();
    let (wit_jcs, _) = encode_jcs_and_digest(witness).unwrap();
    fs::write(
        tape_dir.join(format!("witnesses/{}.json", commitment.opportunity)),
        &wit_jcs,
    )
    .unwrap();
    write_declined_disposition(&tape_dir, "opp-rl04-txdot-2026m12");
    tape_dir
}

#[test]
fn witness_signing_preimage_known_answer_binds_every_field_but_signature() {
    let (_, _, _, comm_digest) = live_commitment_fixture();
    let (_, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    let base = unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS);
    let preimage = witness_signing_preimage(&base).unwrap();
    assert_eq!(preimage, expected_witness_preimage(&base));

    let mut no_upper = base.clone();
    no_upper.upper_time_bound_ns = None;
    assert_eq!(
        witness_signing_preimage(&no_upper).unwrap(),
        expected_witness_preimage(&no_upper)
    );

    let mut mutations: Vec<(&str, IntakeWitnessRecord)> = Vec::new();
    let mut m = base.clone();
    m.witness_id = "wit-live-0002".to_string();
    mutations.push(("witness_id", m));
    let mut m = base.clone();
    m.witness_principal = "other-timestamp-authority".to_string();
    mutations.push(("witness_principal", m));
    let mut m = base.clone();
    m.trust_root_id = "test-owner-trust-root-02".to_string();
    mutations.push(("trust_root_id", m));
    let mut m = base.clone();
    m.commitment_digest = Digest::of_bytes(b"other-commitment");
    mutations.push(("commitment_digest", m));
    let mut m = base.clone();
    m.purpose = "other_purpose".to_string();
    mutations.push(("purpose", m));
    let mut m = base.clone();
    m.time_proof_source = TimeProofSource::HostClock;
    mutations.push(("time_proof_source", m));
    let mut m = base.clone();
    m.upper_time_bound_ns = Some(ObservationTime(LIVE_UPPER_BOUND_NS - 1));
    mutations.push(("upper_time_bound_ns", m));
    mutations.push(("upper_time_bound_ns=None", no_upper));
    let mut m = base.clone();
    m.proof_digest = Digest::of_bytes(b"other-time-proof");
    mutations.push(("proof_digest", m));
    for (field, mutated) in mutations {
        assert_ne!(
            witness_signing_preimage(&mutated).unwrap(),
            preimage,
            "`{field}` must be bound by the witness signing preimage"
        );
    }

    // The signature is the only field outside its own preimage.
    let signed = with_signature(&base, "ed25519", "00".repeat(64));
    assert_eq!(witness_signing_preimage(&signed).unwrap(), preimage);
}

#[test]
fn signed_live_witness_verifies_and_live_tape_seals_owner_witness_provisioned() {
    let (roster, roster_jcs, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    // An independent signer signs the hand-built known-answer preimage, not the
    // implementation's bytes.
    let unsigned = unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS);
    let independent_preimage = expected_witness_preimage(&unsigned);
    assert_eq!(
        witness_signing_preimage(&unsigned).unwrap(),
        independent_preimage
    );
    let witness = with_signature(
        &unsigned,
        "ed25519",
        encode_test_hex(&sk.sign(&independent_preimage).to_bytes()),
    );

    let verdict =
        verify_intake_witness(&witness, &cfg, &commitment, comm_digest, &roster.rows[0]).unwrap();
    assert_eq!(
        verdict,
        ChronologyVerdict::Eligible {
            witness_upper_bound_ns: ObservationTime(LIVE_UPPER_BOUND_NS),
            intake_deadline_ns: ObservationTime(1_796_083_200_000_000_000),
            earliest_disclosure_lower_bound_ns: ObservationTime(1_799_971_200_000_000_000),
        }
    );

    let dir = TempDir::new().unwrap();
    let tape_dir = write_live_tape(
        dir.path(),
        "live_signed",
        &roster_jcs,
        &commitment,
        &witness,
    );
    // Without the evidence file the tape is refused, although the signature is genuine.
    let err =
        seal_day1_tape_under(&TEST_ANCHOR_POLICY, &lanes_path(), &tape_dir, Some(&cfg), false)
            .unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert!(err.message.contains("no time evidence"), "{err}");
    fs::write(
        tape_dir.join(format!("witnesses/{}.time.json", commitment.opportunity)),
        live_time_evidence(comm_digest, LIVE_UPPER_BOUND_NS)
            .to_bytes()
            .unwrap(),
    )
    .unwrap();
    let (header, _, seal_digest) =
        seal_day1_tape_under(&TEST_ANCHOR_POLICY, &lanes_path(), &tape_dir, Some(&cfg), false)
            .unwrap();
    assert!(!header.synthetic);
    assert_eq!(
        header.trust_status,
        TapeTrustStatus::OwnerWitnessProvisioned
    );
    assert_eq!(header.due_rows, 2);
    assert_eq!(header.committed_rows, 1);
    assert_eq!(header.disposition_rows, 1);
    assert_eq!(header.open_rows, 0);

    let (verified, verified_digest) =
        verify_day1_tape_under(&TEST_ANCHOR_POLICY, &lanes_path(), &tape_dir, Some(&cfg), false)
            .unwrap();
    assert_eq!(verified, header);
    assert_eq!(verified_digest, seal_digest);

    // The live policy refuses the same tape, because its chain cost nothing. The CLI has no other
    // policy, so it refuses too; `bd_048_01_time_witness.rs` covers its acceptance of a real proof.
    for refused in [
        seal_day1_tape(&lanes_path(), &tape_dir, Some(&cfg), false).unwrap_err(),
        verify_day1_tape(&lanes_path(), &tape_dir, Some(&cfg), false).unwrap_err(),
    ] {
        assert_eq!(refused.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
        assert!(refused.message.contains("easier than the policy"), "{refused}");
    }
    let cfg_path = dir.path().join("live_witness_cfg.json");
    fs::write(&cfg_path, encode_jcs_and_digest(&cfg).unwrap().0).unwrap();
    let verify_args = [
        "verify-tape".to_string(),
        "--lanes".to_string(),
        lanes_path().display().to_string(),
        "--tape-dir".to_string(),
        tape_dir.display().to_string(),
        "--witness-config".to_string(),
        cfg_path.display().to_string(),
    ];
    assert_eq!(run_cli(&verify_args), 8);

    // Any hand edit of trust_status, including a downgrade, disagrees with the recomputed
    // status and is refused by both the library and the CLI (FQUARRY-REF-222, exit 8).
    let mut edited = header.clone();
    edited.trust_status = TapeTrustStatus::RetrospectiveOnlyOwnerWitnessAbsent;
    fs::write(
        tape_dir.join("tape_header.json"),
        encode_jcs_and_digest(&edited).unwrap().0,
    )
    .unwrap();
    let err = verify_day1_tape(&lanes_path(), &tape_dir, Some(&cfg), false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_EDITION_ROSTER_OR_CHRONOLOGY));
    assert_eq!(err.exit_code, 8);
    assert_eq!(run_cli(&verify_args), 8);
}

#[test]
fn genuine_signature_without_matching_time_evidence_refused() {
    // The key holder signs every record here, so each refusal comes from the time evidence alone.
    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    let honest = live_time_evidence(comm_digest, LIVE_UPPER_BOUND_NS);
    let record = unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS);
    let check = |record: &IntakeWitnessRecord, evidence: Option<&[u8]>, policy: &AnchorPolicy| {
        xtask::forecast_day1::verify_intake_witness(
            &sign_witness(&sk, record),
            evidence,
            &cfg,
            policy,
            &commitment,
            comm_digest,
            &roster.rows[0],
        )
    };
    let refuse = |record: &IntakeWitnessRecord, evidence: Option<&[u8]>, reason: &str| {
        let result = check(record, evidence, &TEST_ANCHOR_POLICY);
        let message = result.as_ref().map_or_else(ToString::to_string, |v| format!("{v:?}"));
        assert!(message.contains(reason), "expected `{reason}`, got `{message}`");
        assert_refused_308(result, reason);
    };
    let bytes = honest.to_bytes().unwrap();
    assert!(
        check(&record, Some(&bytes), &TEST_ANCHOR_POLICY)
            .unwrap()
            .is_eligible()
    );

    refuse(&record, None, "no time evidence");
    refuse(&record, Some(b"{}"), "time evidence refused");

    // A bound one second earlier than the proof gives, signed with the genuine key.
    let mut earlier = record.clone();
    earlier.upper_time_bound_ns = Some(ObservationTime(LIVE_UPPER_BOUND_NS - 1_000_000_000));
    refuse(&earlier, Some(&bytes), "differs from the recomputed");
    let mut unbounded = record.clone();
    unbounded.upper_time_bound_ns = None;
    refuse(&unbounded, Some(&bytes), "differs from the recomputed");

    // A manifest for another commitment, with its own valid proof.
    let other = live_time_evidence(Digest::of_bytes(b"another forecast"), LIVE_UPPER_BOUND_NS);
    let mut names_other = record.clone();
    names_other.proof_digest = proof_digest(&other);
    refuse(
        &names_other,
        Some(&other.to_bytes().unwrap()),
        "does not hold this commitment",
    );
    refuse(&record, Some(&other.to_bytes().unwrap()), "another proof");

    // The right manifest under the proof of another one.
    let mut mixed = honest.clone();
    mixed.proof = other.proof;
    refuse(
        &names_other,
        Some(&mixed.to_bytes().unwrap()),
        "not for manifest 1",
    );

    // The same manifest signed by a key that is not the trust root's.
    let stranger = mined_time_evidence(
        &SigningKey::from_bytes(&OTHER_WITNESS_SEED),
        comm_digest,
        LIVE_UPPER_BOUND_NS,
    );
    refuse(
        &record,
        Some(&stranger.to_bytes().unwrap()),
        "manifest signature",
    );

    // The live policy does not accept the test chain.
    let err = check(&record, Some(&bytes), &ANCHOR_POLICY).unwrap_err();
    assert!(err.message.contains("easier than the policy"), "{err}");
    assert_refused_308(Err(err), "cheap chain under the live policy");
}

#[test]
fn signed_witness_replayed_with_backdated_upper_bound_refused() {
    let (roster, roster_jcs, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);

    // A genuine witness attested a late upper bound: authentic, but not prospective.
    let late = sign_witness(
        &sk,
        &unsigned_live_witness(&cfg, comm_digest, LATE_UPPER_BOUND_NS),
    );
    let verdict =
        verify_intake_witness(&late, &cfg, &commitment, comm_digest, &roster.rows[0]).unwrap();
    assert!(matches!(
        verdict,
        ChronologyVerdict::Withheld {
            disposition: DispositionKind::Late,
            ..
        }
    ));

    // Backdating the bound under the same signature is refused before chronology is judged.
    let mut backdated = late.clone();
    backdated.upper_time_bound_ns = Some(ObservationTime(LIVE_UPPER_BOUND_NS));
    assert_signature_refused(
        verify_intake_witness(&backdated, &cfg, &commitment, comm_digest, &roster.rows[0]),
        "backdated upper_time_bound_ns under a replayed signature",
    );

    let dir = TempDir::new().unwrap();
    let tape_dir = write_live_tape(
        dir.path(),
        "backdated",
        &roster_jcs,
        &commitment,
        &backdated,
    );
    let err = seal_day1_tape(&lanes_path(), &tape_dir, Some(&cfg), false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);
}

#[test]
fn signed_witness_replayed_with_changed_witness_id_refused() {
    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    let signed = sign_witness(
        &sk,
        &unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS),
    );
    assert!(
        verify_intake_witness(&signed, &cfg, &commitment, comm_digest, &roster.rows[0])
            .unwrap()
            .is_eligible()
    );

    let mut renamed = signed.clone();
    renamed.witness_id = "wit-live-0002".to_string();
    assert_refused_308(
        verify_intake_witness(&renamed, &cfg, &commitment, comm_digest, &roster.rows[0]),
        "witness_id changed under a replayed signature",
    );
}

#[test]
fn signed_witness_replayed_with_upgraded_time_source_or_swapped_proof_refused() {
    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);

    // The witness signed a host-clock attestation, which is never a time proof (E136).
    let mut host_clock = unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS);
    host_clock.time_proof_source = TimeProofSource::HostClock;
    let host_clock = sign_witness(&sk, &host_clock);
    let verdict =
        verify_intake_witness(&host_clock, &cfg, &commitment, comm_digest, &roster.rows[0])
            .unwrap();
    assert!(!verdict.is_eligible());

    let mut upgraded = host_clock.clone();
    upgraded.time_proof_source = TimeProofSource::IndependentWitness;
    assert_refused_308(
        verify_intake_witness(&upgraded, &cfg, &commitment, comm_digest, &roster.rows[0]),
        "time_proof_source upgraded under a replayed signature",
    );

    let signed = sign_witness(
        &sk,
        &unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS),
    );
    let mut swapped = signed.clone();
    swapped.proof_digest = Digest::of_bytes(b"substituted-time-proof");
    assert_signature_refused(
        verify_intake_witness(&swapped, &cfg, &commitment, comm_digest, &roster.rows[0]),
        "proof_digest swapped under a replayed signature",
    );
}

#[test]
fn witness_signature_by_a_different_key_refused() {
    let (roster, roster_jcs, commitment, comm_digest) = live_commitment_fixture();
    let (_, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    let (other_sk, _) = test_live_witness_config_for_seed(OTHER_WITNESS_SEED);
    let forged = sign_witness(
        &other_sk,
        &unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS),
    );
    assert_refused_308(
        verify_intake_witness(&forged, &cfg, &commitment, comm_digest, &roster.rows[0]),
        "signature by a key other than the trust root's",
    );

    let dir = TempDir::new().unwrap();
    let tape_dir = write_live_tape(dir.path(), "other_key", &roster_jcs, &commitment, &forged);
    let err = seal_day1_tape(&lanes_path(), &tape_dir, Some(&cfg), false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);
}

#[test]
fn malformed_ed25519_verification_keys_refused() {
    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    let signed = sign_witness(
        &sk,
        &unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS),
    );
    // Control: the well-formed key admits this exact signed record.
    assert!(
        verify_intake_witness(&signed, &cfg, &commitment, comm_digest, &roster.rows[0])
            .unwrap()
            .is_eligible()
    );

    let pk_hex = encode_test_hex(sk.verifying_key().as_bytes());
    assert_ne!(
        pk_hex.to_uppercase(),
        pk_hex,
        "fixture key must contain a-f digits"
    );
    let off_curve = (2u8..=u8::MAX)
        .map(|b| {
            let mut bytes = [0u8; 32];
            bytes[0] = b;
            bytes
        })
        .find(|bytes| VerifyingKey::from_bytes(bytes).is_err())
        .expect("some small y-coordinate encodes no curve point");

    let malformed = [
        format!("ED25519:{pk_hex}"),
        pk_hex.clone(),
        format!("ed25519:{}", pk_hex.to_uppercase()),
        format!("ed25519: {pk_hex}"),
        format!(" ed25519:{pk_hex}"),
        format!("ed25519:{pk_hex}\n"),
        format!("ed25519:{pk_hex}00"),
        format!("ed25519:{}", &pk_hex[..62]),
        format!("ed25519:{}g", &pk_hex[..63]),
        "ed25519:".to_string(),
        format!("ed448:{pk_hex}"),
        "ed25519:fixture-public-key-not-agent-owned".to_string(),
        format!("ed25519:{}", encode_test_hex(&off_curve)),
    ];
    for key in malformed {
        let mut bad_cfg = cfg.clone();
        bad_cfg.verification_endpoint_or_key = key.clone();
        assert_refused_308(
            verify_intake_witness(&signed, &bad_cfg, &commitment, comm_digest, &roster.rows[0]),
            &format!("malformed key {key:?}"),
        );
        // The trust-config validator used by the loader, seal and verify refuses it too.
        let err = bad_cfg.validate(false).unwrap_err();
        assert_eq!(
            err.code.as_deref(),
            Some(REF_INTAKE_UNWITNESSED_OR_LATE),
            "validate {key:?}"
        );
        assert_eq!(err.exit_code, 8);
    }
}

#[test]
fn non_canonical_wrong_length_or_mislabelled_signatures_refused() {
    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (sk, cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    let unsigned = unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS);
    let sig = raw_witness_signature(&sk, &unsigned);
    let sig_hex = encode_test_hex(&sig);
    // Control: the canonical signature verifies.
    assert!(
        verify_intake_witness(
            &with_signature(&unsigned, "ed25519", sig_hex.clone()),
            &cfg,
            &commitment,
            comm_digest,
            &roster.rows[0]
        )
        .unwrap()
        .is_eligible()
    );

    // S' = S + L encodes the same scalar mod L: the classic malleated, non-canonical S.
    let mut malleated = sig;
    let mut carry = 0u16;
    for (i, l) in ED25519_L_LE.iter().enumerate() {
        let sum = u16::from(sig[32 + i]) + u16::from(*l) + carry;
        malleated[32 + i] = (sum & 0xff) as u8;
        carry = sum >> 8;
    }
    assert_eq!(carry, 0, "S + L must fit in 32 bytes");
    assert_ne!(malleated, sig);
    let mut flipped_r = sig;
    flipped_r[0] ^= 0x01;
    assert_ne!(
        sig_hex.to_uppercase(),
        sig_hex,
        "signature must contain a-f digits"
    );

    let bad: [(&str, IntakeWitnessRecord); 9] = [
        ("unsigned", unsigned.clone()),
        (
            "non-canonical S + L",
            with_signature(&unsigned, "ed25519", encode_test_hex(&malleated)),
        ),
        (
            "R bit flipped",
            with_signature(&unsigned, "ed25519", encode_test_hex(&flipped_r)),
        ),
        (
            "63-byte signature",
            with_signature(&unsigned, "ed25519", sig_hex[..126].to_string()),
        ),
        (
            "65-byte signature",
            with_signature(&unsigned, "ed25519", format!("{sig_hex}00")),
        ),
        (
            "uppercase hex",
            with_signature(&unsigned, "ed25519", sig_hex.to_uppercase()),
        ),
        (
            "non-hex character",
            with_signature(&unsigned, "ed25519", format!("{}z", &sig_hex[..127])),
        ),
        (
            "algorithm label case",
            with_signature(&unsigned, "Ed25519", sig_hex.clone()),
        ),
        (
            "other algorithm",
            with_signature(&unsigned, "ed448", sig_hex.clone()),
        ),
    ];
    for (what, record) in bad {
        assert_refused_308(
            verify_intake_witness(&record, &cfg, &commitment, comm_digest, &roster.rows[0]),
            what,
        );
    }
}

#[test]
fn small_order_key_universal_forgery_refused_by_verify_strict() {
    // With the identity point as key and R = identity, S = 0, the cofactorless equation
    // [S]B = R + [k]A holds for every message: non-strict verification is fooled.
    let mut identity = [0u8; 32];
    identity[0] = 0x01;
    let weak_key = VerifyingKey::from_bytes(&identity).expect("identity point decodes");
    let mut forged_sig = [0u8; 64];
    forged_sig[0] = 0x01;

    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (_, mut cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);
    cfg.verification_endpoint_or_key = format!("ed25519:{}", encode_test_hex(&identity));
    let forged = with_signature(
        &unsigned_live_witness(&cfg, comm_digest, LIVE_UPPER_BOUND_NS),
        "ed25519",
        encode_test_hex(&forged_sig),
    );
    assert!(
        weak_key
            .verify(
                &expected_witness_preimage(&forged),
                &Signature::from_bytes(&forged_sig)
            )
            .is_ok(),
        "precondition: non-strict Ed25519 verification accepts the small-order forgery"
    );
    assert_refused_308(
        verify_intake_witness(&forged, &cfg, &commitment, comm_digest, &roster.rows[0]),
        "small-order key forgery",
    );
}

#[test]
fn synthetic_witness_config_cannot_admit_commitment_on_live_roster() {
    // Metadata-only synthetic checks must not admit an unsigned witness on a roster that is
    // not itself labelled synthetic, even in explicit allow_synthetic mode.
    let (_, roster_jcs, commitment, comm_digest) = live_commitment_fixture();
    let synth_cfg = sample_trust_config(true);
    let witness = sample_witness(comm_digest, Some(LIVE_UPPER_BOUND_NS));
    let dir = TempDir::new().unwrap();
    let tape_dir = write_live_tape(
        dir.path(),
        "synthetic_cfg_live_roster",
        &roster_jcs,
        &commitment,
        &witness,
    );
    let err = seal_day1_tape(&lanes_path(), &tape_dir, Some(&synth_cfg), true).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);
}

#[test]
fn live_trust_root_with_placeholder_key_cannot_seal_owner_witness_provisioned() {
    // Even a disposition-only tape must not earn `owner_witness_provisioned` from a live
    // trust configuration whose key is a placeholder rather than `ed25519:<64 hex>`.
    let (_, roster_jcs, _, _) = live_commitment_fixture();
    let dir = TempDir::new().unwrap();
    let tape_dir = dir.path().join("placeholder_key_dispositions_only");
    fs::create_dir_all(&tape_dir).unwrap();
    fs::write(tape_dir.join("roster.json"), &roster_jcs).unwrap();
    write_declined_disposition(&tape_dir, "opp-rl03-2026m12");
    write_declined_disposition(&tape_dir, "opp-rl04-txdot-2026m12");
    let placeholder_cfg = sample_trust_config(false);
    let err = seal_day1_tape(&lanes_path(), &tape_dir, Some(&placeholder_cfg), false).unwrap_err();
    assert_eq!(err.code.as_deref(), Some(REF_INTAKE_UNWITNESSED_OR_LATE));
    assert_eq!(err.exit_code, 8);
}

#[test]
fn weak_small_order_key_refused_at_parse_validate_and_disposition_only_seal() {
    // Follow-up item 1 (#41488): small-order Ed25519 torsion points must be refused when
    // parsed or validated (`is_weak()`), so a disposition-only live tape (0 commitments,
    // never calling `verify_strict`) cannot earn `OwnerWitnessProvisioned` with a weak key.
    let mut identity = [0u8; 32];
    identity[0] = 0x01;
    let mut order_two = [0xffu8; 32];
    order_two[0] = 0xec;
    order_two[31] = 0x7f;

    let (_, roster_jcs, _, _) = live_commitment_fixture();
    let (_, base_cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);

    // Control: normal verifying key parses, is non-weak, and validates.
    let good_vk = parse_ed25519_verification_key(&base_cfg.verification_endpoint_or_key)
        .expect("normal live key parses");
    assert!(!good_vk.is_weak());
    base_cfg.validate(false).expect("normal live cfg validates");

    let dir = TempDir::new().unwrap();
    let tape_dir = dir.path().join("weak_key_dispositions_only");
    fs::create_dir_all(&tape_dir).unwrap();
    fs::write(tape_dir.join("roster.json"), &roster_jcs).unwrap();
    write_declined_disposition(&tape_dir, "opp-rl03-2026m12");
    write_declined_disposition(&tape_dir, "opp-rl04-txdot-2026m12");

    // Pre-seal a valid disposition-only tape under the normal live key so we can also confirm
    // `verify_day1_tape` refuses a weak key before accepting `OwnerWitnessProvisioned`.
    let (sealed_header, _, _) =
        seal_day1_tape(&lanes_path(), &tape_dir, Some(&base_cfg), false).unwrap();
    assert_eq!(
        sealed_header.trust_status,
        TapeTrustStatus::OwnerWitnessProvisioned
    );

    for (label, raw_point) in [("identity", identity), ("order-2", order_two)] {
        let vk = VerifyingKey::from_bytes(&raw_point).expect("small-order point decodes");
        assert!(vk.is_weak(), "precondition: {label} point must be weak");

        let key_spec = format!("ed25519:{}", encode_test_hex(&raw_point));
        let err = parse_ed25519_verification_key(&key_spec)
            .expect_err(&format!("{label} weak key must fail parse"));
        assert_eq!(
            err.code.as_deref(),
            Some(REF_INTAKE_UNWITNESSED_OR_LATE),
            "{label} parse: {err}"
        );
        assert_eq!(err.exit_code, 8, "{label} parse");

        let mut weak_cfg = base_cfg.clone();
        weak_cfg.verification_endpoint_or_key = key_spec;

        let err = weak_cfg
            .validate(false)
            .expect_err(&format!("{label} weak key must fail validate"));
        assert_eq!(
            err.code.as_deref(),
            Some(REF_INTAKE_UNWITNESSED_OR_LATE),
            "{label} validate: {err}"
        );
        assert_eq!(err.exit_code, 8, "{label} validate");

        let fresh_dir = dir.path().join(format!("weak_seal_{label}"));
        fs::create_dir_all(&fresh_dir).unwrap();
        fs::write(fresh_dir.join("roster.json"), &roster_jcs).unwrap();
        write_declined_disposition(&fresh_dir, "opp-rl03-2026m12");
        write_declined_disposition(&fresh_dir, "opp-rl04-txdot-2026m12");
        let err =
            seal_day1_tape(&lanes_path(), &fresh_dir, Some(&weak_cfg), false).expect_err(&format!(
                "{label} weak key must not seal OwnerWitnessProvisioned on disposition-only tape"
            ));
        assert_eq!(
            err.code.as_deref(),
            Some(REF_INTAKE_UNWITNESSED_OR_LATE),
            "{label} seal: {err}"
        );
        assert_eq!(err.exit_code, 8, "{label} seal");

        let err = verify_day1_tape(&lanes_path(), &tape_dir, Some(&weak_cfg), false)
            .expect_err(&format!("{label} weak key must fail verify_day1_tape"));
        assert_eq!(
            err.code.as_deref(),
            Some(REF_INTAKE_UNWITNESSED_OR_LATE),
            "{label} verify: {err}"
        );
        assert_eq!(err.exit_code, 8, "{label} verify");
    }
}

#[test]
fn verify_intake_witness_runs_trust_config_validate_refusing_empty_fields() {
    // Follow-up item 2 (#41488): direct callers of `verify_intake_witness` must run the same
    // `WitnessTrustConfig::validate` checks as the loader, sealer and tape verifier so an empty
    // or whitespace `trust_root_id` (or other empty required config field) is refused with
    // `FQUARRY-REF-308` (exit 8) even when the witness matches and carries a valid signature.
    let (roster, _, commitment, comm_digest) = live_commitment_fixture();
    let (sk, base_cfg) = test_live_witness_config_for_seed(LIVE_WITNESS_SEED);

    // Control: valid live config + signed witness -> Eligible.
    let valid_signed = sign_witness(
        &sk,
        &unsigned_live_witness(&base_cfg, comm_digest, LIVE_UPPER_BOUND_NS),
    );
    assert!(
        verify_intake_witness(
            &valid_signed,
            &base_cfg,
            &commitment,
            comm_digest,
            &roster.rows[0]
        )
        .unwrap()
        .is_eligible()
    );

    // Case A: live signed witness with empty or whitespace trust_root_id in both cfg and witness.
    for (label, bad_root_id) in [
        ("empty trust_root_id", ""),
        ("whitespace trust_root_id", "   "),
    ] {
        let mut bad_cfg = base_cfg.clone();
        bad_cfg.trust_root_id = bad_root_id.to_string();
        let bad_signed = sign_witness(
            &sk,
            &unsigned_live_witness(&bad_cfg, comm_digest, LIVE_UPPER_BOUND_NS),
        );
        assert_refused_308(
            verify_intake_witness(
                &bad_signed,
                &bad_cfg,
                &commitment,
                comm_digest,
                &roster.rows[0],
            ),
            label,
        );
    }

    // Case B: live signed witness with empty witness_principal in both cfg and witness.
    let mut empty_principal_cfg = base_cfg.clone();
    empty_principal_cfg.witness_principal = "   ".to_string();
    let empty_principal_signed = sign_witness(
        &sk,
        &unsigned_live_witness(&empty_principal_cfg, comm_digest, LIVE_UPPER_BOUND_NS),
    );
    assert_refused_308(
        verify_intake_witness(
            &empty_principal_signed,
            &empty_principal_cfg,
            &commitment,
            comm_digest,
            &roster.rows[0],
        ),
        "whitespace witness_principal in live cfg",
    );

    // Case C: synthetic fixture witness with empty trust_root_id or empty endpoint.
    let mut synth_empty_root = sample_trust_config(true);
    synth_empty_root.trust_root_id.clear();
    let mut synth_wit = sample_witness(comm_digest, Some(LIVE_UPPER_BOUND_NS));
    synth_wit.trust_root_id.clear();
    assert_refused_308(
        verify_intake_witness(
            &synth_wit,
            &synth_empty_root,
            &commitment,
            comm_digest,
            &roster.rows[0],
        ),
        "empty trust_root_id in synthetic cfg",
    );

    let mut synth_empty_endpoint = sample_trust_config(true);
    synth_empty_endpoint.verification_endpoint_or_key = "  ".to_string();
    let synth_wit_ok_root = sample_witness(comm_digest, Some(LIVE_UPPER_BOUND_NS));
    assert_refused_308(
        verify_intake_witness(
            &synth_wit_ok_root,
            &synth_empty_endpoint,
            &commitment,
            comm_digest,
            &roster.rows[0],
        ),
        "whitespace verification_endpoint_or_key in synthetic cfg",
    );
}

// ---------------------------------------------------------------------------
// 6. Property tests (BD-048 AC 7a, 7b, 7c, 7d)
// ---------------------------------------------------------------------------

fn arb_lane_id() -> impl Strategy<Value = String> {
    prop::sample::select(EXPECTED_LANE_IDS.to_vec()).prop_map(str::to_string)
}

fn arb_lead_class() -> impl Strategy<Value = LeadClass> {
    prop_oneof![
        Just(LeadClass::StrictForesight),
        Just(LeadClass::RegisteredNowcast),
    ]
}

fn arb_ident() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_-]{1,15}"
}

fn arb_commitment_with_streams()
-> impl Strategy<Value = (ForecastCommitment, Vec<u8>, Vec<u8>, Vec<u8>)> {
    let head = (
        any::<[u8; 32]>(),
        arb_ident(),
        arb_ident(),
        arb_lane_id(),
        arb_ident(),
        arb_lead_class(),
        arb_ident(),
        arb_ident(),
        any::<[u8; 32]>(),
    );
    let tail = (
        prop::collection::vec(any::<u8>(), 1..=64),
        arb_ident(),
        prop::collection::vec(any::<u8>(), 1..=64),
        prop::collection::vec(any::<u8>(), 1..=64),
        -1_000_000_000_000_i128..=9_000_000_000_000_000_000_i128,
        -1_000_000_000_000_i128..=4_000_000_000_000_000_000_i128,
        0_i128..=1_000_000_000_000_i128,
        arb_ident(),
    );
    (head, tail).prop_map(
        |(
            (
                roster_seed,
                opportunity,
                author,
                lane,
                segment,
                lead_class,
                unit,
                target_vintage,
                model_seed,
            ),
            (
                dist_bytes,
                baseline,
                base_bytes,
                inp_bytes,
                valid_at_ns,
                known_lo_ns,
                known_span_ns,
                resolver,
            ),
        )| {
            let commitment = ForecastCommitment {
                schema: FORECAST_COMMITMENT_SCHEMA.to_string(),
                roster_digest: Digest::of_bytes(&roster_seed),
                opportunity,
                author,
                lane,
                segment,
                lead_class,
                unit,
                target_vintage,
                model: Digest::of_bytes(&model_seed),
                distribution_manifest: ByteManifestDigest::from_bytes(
                    StreamRole::Distribution,
                    &dist_bytes,
                )
                .unwrap(),
                baseline,
                baseline_manifest: ByteManifestDigest::from_bytes(
                    StreamRole::Baseline,
                    &base_bytes,
                )
                .unwrap(),
                input_manifest: ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &inp_bytes)
                    .unwrap(),
                valid_at: ObservationTime(valid_at_ns),
                known_at: AvailabilityBound {
                    lower_bound_ns: Some(ObservationTime(known_lo_ns)),
                    upper_bound_ns: Some(ObservationTime(known_lo_ns + known_span_ns)),
                },
                resolver,
            };
            (commitment, dist_bytes, base_bytes, inp_bytes)
        },
    )
}

proptest! {
    /// AC 7(a): encode -> decode -> encode is byte-identical and commitment digest is stable.
    #[test]
    fn prop_commitment_roundtrip_byte_identical_and_digest_stable(
        (commitment, _, _, _) in arb_commitment_with_streams()
    ) {
        let (bytes1, dig1) = commitment.canonical_bytes_and_digest().unwrap();
        let (decoded, bytes2, dig2) = decode_commitment_strict(&bytes1).unwrap();
        let (bytes3, dig3) = decoded.canonical_bytes_and_digest().unwrap();
        prop_assert_eq!(&decoded, &commitment);
        prop_assert_eq!(&bytes1, &bytes2);
        prop_assert_eq!(&bytes2, &bytes3);
        prop_assert_eq!(dig1, dig2);
        prop_assert_eq!(dig2, dig3);
    }

    /// AC 7(b): changing any bound field or any one byte of a pinned stream changes commitment_digest.
    #[test]
    fn prop_any_bound_field_or_stream_byte_mutation_changes_digest(
        (commitment, dist, base, inp) in arb_commitment_with_streams(),
        field_choice in 0u8..=16u8,
        byte_idx in 0usize..64usize,
    ) {
        let (_, orig_digest) = commitment.canonical_bytes_and_digest().unwrap();
        let mut mutated = commitment.clone();

        match field_choice {
            0 => mutated.roster_digest = Digest::of_bytes(mutated.roster_digest.as_bytes()),
            1 => mutated.opportunity.push('x'),
            2 => mutated.author.push('x'),
            3 => {
                mutated.lane = EXPECTED_LANE_IDS
                    .iter()
                    .find(|&&l| l != mutated.lane)
                    .unwrap()
                    .to_string();
            }
            4 => mutated.segment.push('x'),
            5 => {
                mutated.lead_class = match mutated.lead_class {
                    LeadClass::StrictForesight => LeadClass::RegisteredNowcast,
                    LeadClass::RegisteredNowcast => LeadClass::StrictForesight,
                };
            }
            6 => mutated.unit.push('x'),
            7 => mutated.target_vintage.push('x'),
            8 => mutated.model = Digest::of_bytes(mutated.model.as_bytes()),
            9 => mutated.baseline.push('x'),
            10 => mutated.valid_at = ObservationTime(mutated.valid_at.0 + 1),
            11 => {
                mutated.known_at.lower_bound_ns = mutated
                    .known_at
                    .lower_bound_ns
                    .map(|t| ObservationTime(t.0 - 1));
            }
            12 => {
                mutated.known_at.upper_bound_ns = mutated
                    .known_at
                    .upper_bound_ns
                    .map(|t| ObservationTime(t.0 + 1));
            }
            13 => mutated.resolver.push('x'),
            14 => {
                let mut d = dist.clone();
                let pos = byte_idx % d.len();
                d[pos] ^= 0x01;
                mutated.distribution_manifest =
                    ByteManifestDigest::from_bytes(StreamRole::Distribution, &d).unwrap();
            }
            15 => {
                let mut b = base.clone();
                let pos = byte_idx % b.len();
                b[pos] ^= 0x01;
                mutated.baseline_manifest =
                    ByteManifestDigest::from_bytes(StreamRole::Baseline, &b).unwrap();
            }
            _ => {
                let mut i = inp.clone();
                let pos = byte_idx % i.len();
                i[pos] ^= 0x01;
                mutated.input_manifest =
                    ByteManifestDigest::from_bytes(StreamRole::AsOfInputs, &i).unwrap();
            }
        }

        let (_, new_digest) = mutated.canonical_bytes_and_digest().unwrap();
        prop_assert_ne!(orig_digest, new_digest);
    }

    /// AC 7(c): for any generated (witness_upper_bound, deadline, disclosure_lower_bound) triple,
    /// the row is eligible iff upper_bound is strictly less than both.
    #[test]
    fn prop_dual_time_inequality_iff_strictly_less_than_both(
        upper in -10_000_i128..=10_000_i128,
        deadline in -10_000_i128..=10_000_i128,
        disclosure_lb in -10_000_i128..=10_000_i128,
    ) {
        let verdict = evaluate_chronology(
            Some(upper),
            deadline,
            Some(disclosure_lb),
            TimeProofSource::IndependentWitness,
            "author-prop",
            "witness-prop",
        );
        prop_assert_eq!(verdict.is_eligible(), upper < deadline && upper < disclosure_lb);
    }

    /// AC 7(d): for any generated nonempty roster, closed dispositions plus commitments
    /// cover every due row exactly once iff `complete` is true.
    #[test]
    fn prop_roster_coverage_exact_once(
        row_states in prop::collection::vec(0u8..=3u8, 1..=24),
        add_unexpected in any::<bool>(),
    ) {
        // State per due row:
        // 0 => open (neither commitment nor disposition)
        // 1 => commitment only
        // 2 => disposition only
        // 3 => both commitment and disposition (duplicate!)
        let mut rows = Vec::with_capacity(row_states.len());
        let mut committed = Vec::new();
        let mut dispositions = Vec::new();
        let mut expected_open = BTreeSet::new();
        let mut expected_dup = BTreeSet::new();

        for (idx, &state) in row_states.iter().enumerate() {
            let opp = format!("opp-{idx:03}");
            rows.push(OpportunityRow {
                opportunity: opp.clone(),
                lane: EXPECTED_LANE_IDS[idx % EXPECTED_LANE_IDS.len()].to_string(),
                publisher: "Pub".to_string(),
                series: format!("S{idx}"),
                period: "2026-12".to_string(),
                support: "nation".to_string(),
                publisher_unit: "index_points".to_string(),
                outcome_vintage: "prelim".to_string(),
                coverage: "all".to_string(),
                missingness_policy: "withhold".to_string(),
                scoring_baseline: FrozenScoringBaseline {
                    baseline_id: "base-v1".to_string(),
                    scoring_rule: "crps".to_string(),
                    description: "naive".to_string(),
                },
                lead_class: LeadClass::StrictForesight,
                intake_deadline_ns: ObservationTime(1000),
                earliest_disclosure_lower_bound_ns: Some(ObservationTime(2000)),
                resolver: "res-v1".to_string(),
                due: true,
            });
            match state {
                0 => {
                    expected_open.insert(opp);
                }
                1 => committed.push(opp),
                2 => dispositions.push(RowDispositionRecord {
                    opportunity: opp,
                    kind: DispositionKind::Declined,
                    evidence_summary: "declined in property fixture".to_string(),
                    evidence_digest: None,
                    refusal_code: None,
                }),
                _ => {
                    committed.push(opp.clone());
                    dispositions.push(RowDispositionRecord {
                        opportunity: opp.clone(),
                        kind: DispositionKind::Missing,
                        evidence_summary: "duplicate disposition in property fixture".to_string(),
                        evidence_digest: None,
                        refusal_code: None,
                    });
                    expected_dup.insert(opp);
                }
            }
        }

        if add_unexpected {
            committed.push("opp-not-in-roster".to_string());
        }

        let roster = OpportunityRoster {
            schema: FORECAST_ROSTER_SCHEMA.to_string(),
            roster_id: "prop-roster".to_string(),
            roster_principal: "independent-principal".to_string(),
            lanes_file_digest: lanes_digest(),
            synthetic: true,
            rows,
        };

        let report = audit_roster_coverage(&roster, &committed, &dispositions).unwrap();
        let expected_complete =
            expected_open.is_empty() && expected_dup.is_empty() && !add_unexpected;
        prop_assert_eq!(report.complete, expected_complete);
        prop_assert_eq!(report.open_due_rows.len(), expected_open.len());
        prop_assert_eq!(report.duplicate_opportunities.len(), expected_dup.len());
        prop_assert_eq!(!report.unexpected_opportunities.is_empty(), add_unexpected);
        if report.complete {
            prop_assert_eq!(report.committed_rows + report.disposition_rows, report.due_rows);
        }
    }
}
