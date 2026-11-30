//! BD-048 golden, unit and property tests for `registries/forecast_lanes.toml`
//! and the Day-1 standalone forecast manifest writer (`xtask::forecast_day1`).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use proptest::prelude::*;
use tempfile::TempDir;
use xtask::forecast_day1::{
    AvailabilityBound, ByteManifestDigest, CLAIM_CEILING_PUBLIC_MONITOR, CODEC_VERSION,
    COMMITMENT_SIGNING_PURPOSE, ChronologyVerdict, DIGEST_ALGORITHM, Digest, DispositionKind,
    EXPECTED_LANE_IDS, FORBIDDEN_PREIMAGE_FIELDS, FORECAST_COMMITMENT_SCHEMA,
    FORECAST_LANES_SCHEMA, FORECAST_ROSTER_SCHEMA, FORECAST_TAPE_HEADER_SCHEMA, ForecastCommitment,
    FrozenScoringBaseline, IntakeWitnessRecord, LeadClass, MeasurandFamily, ObservationTime,
    OpportunityRoster, OpportunityRow, REF_COVERAGE_OR_INFO_MISSING,
    REF_EDITION_ROSTER_OR_CHRONOLOGY, REF_INTAKE_UNWITNESSED_OR_LATE,
    REF_OPPORTUNITY_OR_BASELINE_CONFLICT, REF_WIRE_VALIDATION, RowDispositionRecord, StreamRole,
    TapeTrustStatus, TimeProofSource, WitnessTrustConfig, audit_roster_coverage,
    canonicalize_strict_json_bytes, decode_commitment_strict, decode_roster_strict,
    encode_jcs_and_digest, evaluate_chronology, load_witness_trust_config, parse_strict_json,
    run_cli, seal_day1_tape, validate_forecast_lanes_toml, validate_safe_opportunity_id,
    verify_day1_tape, verify_intake_witness, witness_signing_preimage, write_commitment_artifacts,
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

fn sample_witness(commitment_digest: Digest, upper_bound_ns: Option<i128>) -> IntakeWitnessRecord {
    let preimage = witness_signing_preimage(commitment_digest);
    IntakeWitnessRecord {
        witness_id: "wit-0001".to_string(),
        witness_principal: "external-timestamp-authority".to_string(),
        trust_root_id: "fixture-trust-root-01".to_string(),
        commitment_digest,
        purpose: COMMITMENT_SIGNING_PURPOSE.to_string(),
        time_proof_source: TimeProofSource::IndependentWitness,
        upper_time_bound_ns: upper_bound_ns.map(ObservationTime),
        proof_digest: Digest::of_bytes(&preimage),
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
