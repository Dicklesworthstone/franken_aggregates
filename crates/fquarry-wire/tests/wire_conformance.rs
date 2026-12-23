//! BD-003 conformance, unit, known-answer, strict-JSON, `fa_intent`, dependency-boundary,
//! and Lesson L14 lint tests for `fquarry-wire` (plan §12.4–§12.6, §39.4).
//!
//! Note (L14): None of the six no-claim flag names appear as string literals in this
//! file; every flag mutation or negative control reads from `NoClaimFlags::flag_names()`.

use std::collections::BTreeMap;
use std::fs;
use std::mem::size_of;
use std::path::{Path, PathBuf};

use fquarry_wire::canonical::{
    CANONICAL_JSON_V1, DEFAULT_PROTOCOL_DOMAIN_TAG, DecodeBudget, OpaqueSignatureMetadata,
    SignedArtifactCarrier, SignedJsonPayload, StrictJsonValue, canonicalize_jcs,
    decode_signed_payload_strict, from_strict_json, parse_strict_json, to_jcs_bytes,
};
use fquarry_wire::envelope::{
    ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire, NextAction,
    RefusalKind, RefusalView, RetryClass, ScopeKind, Status, decode_envelope_strict,
};
use fquarry_wire::exact::{BoundedCounter, ExactI128, ExactRatio, ExactU128, PosixNanos, gcd_u128};
use fquarry_wire::fa_intent::{
    FA_INTENT_SCHEMA_V1, FA_INTENT_SIGN_PURPOSE, FaIntentEnvelope, PostSlotKey,
    decode_fa_intent_strict,
};
use fquarry_wire::noclaim::{NoClaimFlags, check_l14_flag_literals};
use fquarry_wire::{FQUARRY_REF_491, FQUARRY_REF_491_EXIT, WireErrorKind, WorldRef};
use serde_json::Value;

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_root() -> PathBuf {
    crate_root()
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn load_fixture_root() -> Value {
    let path = crate_root().join("tests/fixtures/bd003_fixtures.json");
    let raw = fs::read_to_string(&path).expect("read bd003_fixtures.json");
    serde_json::from_str(&raw).expect("parse bd003_fixtures.json")
}

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

/// App. I.3 registered exit code lookup for the refusal codes exercised by BD-003 fixtures.
fn registered_app_i3_exit(code: &str) -> Option<u8> {
    match code {
        "FQUARRY-REF-492" => Some(2),
        "FQUARRY-REF-102" => Some(3),
        "FQUARRY-REF-223" => Some(4),
        "FQUARRY-REF-235" => Some(5),
        "FQUARRY-REF-203" => Some(6),
        "FQUARRY-REF-301" => Some(7),
        "FQUARRY-REF-491" => Some(8),
        "FQUARRY-REF-310" => Some(9),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 1. `NoClaimFlags` ZST, false-only serialization, and strict refusal codec
// ---------------------------------------------------------------------------

#[test]
fn no_claim_flags_is_zero_sized_and_serializes_all_six_false_fields() {
    assert_eq!(size_of::<NoClaimFlags>(), 0);
    let flags = NoClaimFlags::new();
    assert_eq!(flags, NoClaimFlags::FALSE);
    assert_eq!(flags, NoClaimFlags::default());

    let jcs = to_jcs_bytes(&flags, budget()).expect("serialize NoClaimFlags");
    let parsed: Value = serde_json::from_slice(&jcs).expect("parse serialized flags");
    let obj = parsed.as_object().expect("flags JSON object");
    assert_eq!(obj.len(), 6);
    for &name in NoClaimFlags::flag_names() {
        assert_eq!(obj.get(name), Some(&Value::Bool(false)));
    }
    assert_eq!(NoClaimFlags::permanent_flag_names().len(), 5);
    assert!(NoClaimFlags::flag_names().contains(&NoClaimFlags::provisional_flag_name()));

    let (roundtrip, _): (NoClaimFlags, Vec<u8>) =
        from_strict_json(&jcs, budget()).expect("valid false-only flags decode");
    assert_eq!(roundtrip, NoClaimFlags::FALSE);
}

#[test]
fn no_claim_flags_refuses_each_true_mutation_missing_duplicate_and_non_bool() {
    let base_jcs = to_jcs_bytes(&NoClaimFlags::FALSE, budget()).unwrap();
    let base_str = std::str::from_utf8(&base_jcs).unwrap();

    // 6/6 true mutations rejected with FQUARRY-REF-491 (exit 8)
    for &flag_name in NoClaimFlags::flag_names() {
        let needle = format!("\"{flag_name}\":false");
        let replacement = format!("\"{flag_name}\":true");
        let mutated = base_str.replacen(&needle, &replacement, 1);
        assert_ne!(mutated, base_str);
        let err = from_strict_json::<NoClaimFlags>(mutated.as_bytes(), budget()).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.exit_code, FQUARRY_REF_491_EXIT);
        assert_eq!(err.kind, WireErrorKind::InvalidNoClaimFlags);
    }

    // Missing any required flag rejected
    for &flag_name in NoClaimFlags::flag_names() {
        let mut map: serde_json::Map<String, Value> =
            serde_json::from_str(base_str).expect("flags map");
        map.remove(flag_name);
        let missing_json = serde_json::to_vec(&Value::Object(map)).unwrap();
        let err = from_strict_json::<NoClaimFlags>(&missing_json, budget()).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.exit_code, 8);
        assert_eq!(err.kind, WireErrorKind::InvalidNoClaimFlags);
    }

    // Duplicate flag rejected both via strict canonical decoder AND direct serde_json
    let first = NoClaimFlags::flag_names()[0];
    let dup_json = format!("{{\"{first}\":false,{}", &base_str[1..]);
    let err_strict = from_strict_json::<NoClaimFlags>(dup_json.as_bytes(), budget()).unwrap_err();
    assert_eq!(err_strict.code, FQUARRY_REF_491);
    assert_eq!(err_strict.exit_code, 8);
    assert!(serde_json::from_str::<NoClaimFlags>(&dup_json).is_err());

    // Non-boolean / ambiguous values rejected
    for bad_val in ["0", "\"false\"", "null", "[]", "{}"] {
        let needle = format!("\"{first}\":false");
        let mutated = base_str.replacen(&needle, &format!("\"{first}\":{bad_val}"), 1);
        let err = from_strict_json::<NoClaimFlags>(mutated.as_bytes(), budget()).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.exit_code, 8);
        assert_eq!(err.kind, WireErrorKind::InvalidNoClaimFlags);
    }

    // Extra unknown flag rejected
    let extra = format!("{{\"extra_flag\":false,{}", &base_str[1..]);
    let err = from_strict_json::<NoClaimFlags>(extra.as_bytes(), budget()).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.exit_code, 8);
    assert_eq!(err.kind, WireErrorKind::InvalidNoClaimFlags);
}

// ---------------------------------------------------------------------------
// 2. Exit codes, G-ENV-1 status/exit agreement, RefusalView, NextAction
// ---------------------------------------------------------------------------

#[test]
fn exit_code_cannot_represent_one_and_covers_all_nine_classes() {
    assert_eq!(ExitCode::ALL.len(), 9);
    for code in ExitCode::ALL {
        assert_ne!(code.as_u8(), 1);
        assert_eq!(ExitCode::from_u8(code.as_u8()).unwrap(), code);
        let encoded = to_jcs_bytes(&code, budget()).unwrap();
        let (decoded, _): (ExitCode, _) = from_strict_json(&encoded, budget()).unwrap();
        assert_eq!(decoded, code);
    }

    let err_one = ExitCode::from_u8(1).unwrap_err();
    assert_eq!(err_one.code, FQUARRY_REF_491);
    assert_eq!(err_one.exit_code, 8);
    assert_eq!(err_one.kind, WireErrorKind::InvalidExitCode);

    let err_json_one = from_strict_json::<ExitCode>(b"1", budget()).unwrap_err();
    assert_eq!(err_json_one.code, FQUARRY_REF_491);
    assert_eq!(err_json_one.exit_code, 8);

    let err_ten = ExitCode::from_u8(10).unwrap_err();
    assert_eq!(err_ten.code, FQUARRY_REF_491);
}

#[test]
fn refusal_view_and_next_action_roundtrip_and_validate() {
    let refusal = RefusalView {
        code: FQUARRY_REF_491.to_string(),
        kind: RefusalKind::WireValidation,
        why: "Duplicate key detected in wire payload".to_string(),
        evidence: vec!["payload-01".to_string()],
        scope: "public".to_string(),
        reason: "duplicate_key".to_string(),
        retry: RetryClass::FixInputAndRetry,
        hint: Some("Deduplicate object keys before submission".to_string()),
        docs: "fquarry robot-docs refusal FQUARRY-REF-491".to_string(),
    };
    refusal.validate().expect("valid RefusalView");
    let jcs = to_jcs_bytes(&refusal, budget()).unwrap();
    let (rt, _): (RefusalView, _) = from_strict_json(&jcs, budget()).unwrap();
    assert_eq!(rt, refusal);

    let mut bad_refusal = refusal.clone();
    bad_refusal.code = "NOT-A-CODE".to_string();
    assert_eq!(bad_refusal.validate().unwrap_err().code, FQUARRY_REF_491);

    let action = NextAction {
        argv: vec![
            "fquarry".to_string(),
            "robot-docs".to_string(),
            "tour".to_string(),
        ],
        requires: ScopeKind::PublicRead,
    };
    action.validate().expect("valid NextAction");
    let a_jcs = to_jcs_bytes(&action, budget()).unwrap();
    let (a_rt, _): (NextAction, _) = from_strict_json(&a_jcs, budget()).unwrap();
    assert_eq!(a_rt, action);

    let bad_action = NextAction {
        argv: vec![],
        requires: ScopeKind::PublicRead,
    };
    assert_eq!(bad_action.validate().unwrap_err().code, FQUARRY_REF_491);
}

#[test]
fn known_answer_nine_exit_class_envelopes_and_g_env_1_checks() {
    let root = load_fixture_root();
    let envs = root["exit_class_envelopes"]
        .as_array()
        .expect("exit_class_envelopes array");
    assert_eq!(envs.len(), 9);

    let mut observed_exits = Vec::new();
    for env_val in envs {
        let raw = serde_json::to_vec(env_val).unwrap();
        let (env, jcs): (Envelope<Value>, Vec<u8>) =
            decode_envelope_strict(&raw, budget()).expect("valid exit-class envelope");
        assert_eq!(env.schema, ENVELOPE_SCHEMA_V1);
        assert_eq!(env.flags, NoClaimFlags::FALSE);
        assert_eq!(env.licence_ceiling, LicenceTierWire::T1PublicDomain);

        // Verify re-encoding produces byte-identical canonical JCS
        let reencoded = env.to_canonical_jcs_bytes(budget()).unwrap();
        assert_eq!(reencoded, jcs);

        observed_exits.push(env.exit.as_u8());

        if env.exit == ExitCode::Usage {
            let r = env.refusal.as_ref().expect("exit 2 carries refusal");
            assert_eq!(r.code, "FQUARRY-REF-492");
            assert_eq!(env.next_actions[0].argv, ["fquarry", "robot-docs", "tour"]);
        }
        if let Some(ref r) = env.refusal {
            assert_eq!(
                registered_app_i3_exit(&r.code),
                Some(env.exit.as_u8()),
                "refusal code {} exit must match envelope exit {}",
                r.code,
                env.exit
            );
        }
    }
    assert_eq!(observed_exits, [0, 2, 3, 4, 5, 6, 7, 8, 9]);

    // Indeterminate allowed on 0 and 4; CommittedSim allowed only in Sim on exit 0.
    let mut base_ok: Envelope<Value> =
        decode_envelope_strict(&serde_json::to_vec(&envs[0]).unwrap(), budget())
            .unwrap()
            .0;
    base_ok.status = Status::Indeterminate;
    base_ok.validate().expect("Indeterminate valid on exit 0");

    base_ok.status = Status::Prepared;
    base_ok.validate().expect("Prepared valid on exit 0");

    base_ok.status = Status::CommittedSim;
    base_ok.world = WorldRef::Reality;
    assert_eq!(
        base_ok.validate().unwrap_err().kind,
        WireErrorKind::EnvelopeContractViolation
    );
    base_ok.world = WorldRef::Sim;
    base_ok.validate().expect("CommittedSim valid in Sim world");
}

#[test]
fn known_answer_flag_mutations_6_of_6_and_malformed_envelopes_3_of_3_rejected() {
    let root = load_fixture_root();
    let ok_env_bytes = serde_json::to_vec(&root["exit_class_envelopes"][0]).unwrap();
    let ok_jcs = canonicalize_jcs(&ok_env_bytes, budget()).unwrap();
    let ok_str = std::str::from_utf8(&ok_jcs).unwrap();

    // 6/6 flag mutations on full envelope rejected with FQUARRY-REF-491 (exit 8)
    for &flag_name in NoClaimFlags::flag_names() {
        let mutated = ok_str.replacen(
            &format!("\"{flag_name}\":false"),
            &format!("\"{flag_name}\":true"),
            1,
        );
        assert_ne!(mutated, ok_str);
        let err = decode_envelope_strict::<Value>(mutated.as_bytes(), budget()).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.exit_code, 8);
    }

    // Malformed 1/3: exit = 1 rejected
    let exit_one = ok_str.replacen("\"exit\":0", "\"exit\":1", 1);
    let err1 = decode_envelope_strict::<Value>(exit_one.as_bytes(), budget()).unwrap_err();
    assert_eq!(err1.code, FQUARRY_REF_491);
    assert_eq!(err1.exit_code, 8);
    assert_eq!(err1.kind, WireErrorKind::InvalidExitCode);

    // Malformed 2/3: duplicate flag inside envelope flags object rejected
    let first_flag = NoClaimFlags::flag_names()[0];
    let dup_flags = ok_str.replacen(
        &format!("\"flags\":{{\"{first_flag}\":false"),
        &format!("\"flags\":{{\"{first_flag}\":false,\"{first_flag}\":false"),
        1,
    );
    let err2 = decode_envelope_strict::<Value>(dup_flags.as_bytes(), budget()).unwrap_err();
    assert_eq!(err2.code, FQUARRY_REF_491);
    assert_eq!(err2.exit_code, 8);
    assert_eq!(err2.kind, WireErrorKind::DuplicateKey);

    // Malformed 3/3: status/exit mismatch (Status::Ok with exit 8) rejected
    let mismatch = ok_str.replacen("\"exit\":0", "\"exit\":8", 1);
    let err3 = decode_envelope_strict::<Value>(mismatch.as_bytes(), budget()).unwrap_err();
    assert_eq!(err3.code, FQUARRY_REF_491);
    assert_eq!(err3.exit_code, 8);
    assert_eq!(err3.kind, WireErrorKind::StatusExitMismatch);
}

// ---------------------------------------------------------------------------
// 3. Exact round-trips 3/3 & decoder rejections 14/14 (§12.6)
// ---------------------------------------------------------------------------

#[test]
fn known_answer_exact_round_trips_3_of_3_and_decoder_negatives_14_of_14() {
    let root = load_fixture_root();
    let rt = &root["exact_round_trips"];

    // 1/3: 2^53 + 1
    let v1_raw = serde_json::to_vec(&rt["two_pow_53_plus_1"]).unwrap();
    let (v1, v1_jcs): (ExactI128, _) = from_strict_json(&v1_raw, budget()).unwrap();
    assert_eq!(v1.0, (1i128 << 53) + 1);
    assert_eq!(v1_jcs, br#""9007199254740993""#);
    assert_eq!(to_jcs_bytes(&v1, budget()).unwrap(), v1_jcs);

    // 2/3: i128::MIN
    let v2_raw = serde_json::to_vec(&rt["i128_min"]).unwrap();
    let (v2, v2_jcs): (ExactI128, _) = from_strict_json(&v2_raw, budget()).unwrap();
    assert_eq!(v2.0, i128::MIN);
    assert_eq!(v2_jcs, br#""-170141183460469231731687303715884105728""#);
    assert_eq!(to_jcs_bytes(&v2, budget()).unwrap(), v2_jcs);

    // 3/3: 1 / u128::MAX
    let v3_raw = serde_json::to_vec(&rt["one_over_u128_max"]).unwrap();
    let (v3, _): (ExactRatio, _) = from_strict_json(&v3_raw, budget()).unwrap();
    assert_eq!(v3.num(), 1);
    assert_eq!(v3.den(), u128::MAX);
    assert_eq!(
        serde_json::to_string(&v3).unwrap(),
        r#"{"num":"1","den":"340282366920938463463374607431768211455"}"#
    );
    assert_eq!(
        to_jcs_bytes(&v3, budget()).unwrap(),
        br#"{"den":"340282366920938463463374607431768211455","num":"1"}"#
    );
    assert_eq!(gcd_u128(1, u128::MAX), 1);

    // 14/14 FQUARRY-REF-491 (exit 8) decoder rejections
    let negatives = root["decoder_negatives_14"]
        .as_array()
        .expect("decoder_negatives_14 array");
    assert_eq!(negatives.len(), 14);
    for case in negatives {
        let id = case["id"].as_str().unwrap();
        let target = case["target"].as_str().unwrap();
        let raw = case["raw_json"].as_str().unwrap().as_bytes();
        let err = match target {
            "exact_i128" => from_strict_json::<ExactI128>(raw, budget()).unwrap_err(),
            "exact_u128" => from_strict_json::<ExactU128>(raw, budget()).unwrap_err(),
            "exact_ratio" => from_strict_json::<ExactRatio>(raw, budget()).unwrap_err(),
            other => panic!("unexpected target {other}"),
        };
        assert_eq!(err.code, FQUARRY_REF_491, "case {id} must emit 491");
        assert_eq!(err.exit_code, 8, "case {id} must emit exit 8");
    }
}

// ---------------------------------------------------------------------------
// 4. Strict JSON negative controls, JCS invariance, Unicode & DecodeBudget
// ---------------------------------------------------------------------------

#[test]
fn strict_json_negatives_key_reordering_unicode_preservation_and_decode_budgets() {
    // Escaped duplicate key
    let err = parse_strict_json(br#"{"a":1,"\u0061":2}"#, budget()).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::DuplicateKey);

    // Nested duplicate key
    let err = parse_strict_json(br#"{"outer":{"k":1,"\u006b":2}}"#, budget()).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::DuplicateKey);

    // Unpaired UTF-16 surrogates
    for bad in [
        br#"{"s":"\uD800"}"#.as_slice(),
        br#"{"s":"\uDC00"}"#.as_slice(),
        br#"{"s":"\uD83Dxyz"}"#.as_slice(),
    ] {
        let err = parse_strict_json(bad, budget()).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.kind, WireErrorKind::InvalidUnicode);
    }

    // Numeric negative zero
    for nz in [
        br#"{"x":-0}"#.as_slice(),
        br#"{"x":-0.0}"#.as_slice(),
        br#"{"x":-0e0}"#.as_slice(),
        br#"{"x":-0.00E+2}"#.as_slice(),
    ] {
        let err = parse_strict_json(nz, budget()).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_491);
        assert_eq!(err.kind, WireErrorKind::NegativeZero);
    }

    // Unknown field on Envelope
    let root = load_fixture_root();
    let ok_env_bytes = serde_json::to_vec(&root["exit_class_envelopes"][0]).unwrap();
    let ok_jcs = canonicalize_jcs(&ok_env_bytes, budget()).unwrap();
    let ok_str = std::str::from_utf8(&ok_jcs).unwrap();
    let with_unknown = format!("{{\"bogus_field\":1,{}", &ok_str[1..]);
    let err = decode_envelope_strict::<Value>(with_unknown.as_bytes(), budget()).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::UnknownField);

    // Unknown envelope schema version
    let bad_ver = ok_str.replacen("fquarry.envelope.v1", "fquarry.envelope.v99", 1);
    let err = decode_envelope_strict::<Value>(bad_ver.as_bytes(), budget()).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::UnsupportedSchemaVersion);

    // Timestamp sent as numeric token rejected (even within safe int range)
    let err = from_strict_json::<PosixNanos>(b"1700000000", budget()).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.exit_code, 8);

    // Key reordering and alternate escapes produce identical canonical JCS bytes
    let a = canonicalize_jcs(
        br#"{ "z" : "hello\/world" , "\u0061" : [ 1 , "x\u002dy" ] }"#,
        budget(),
    )
    .unwrap();
    let b = canonicalize_jcs(br#"{"a":[1,"x-y"],"z":"hello/world"}"#, budget()).unwrap();
    assert_eq!(a, b);
    assert_eq!(a, br#"{"a":[1,"x-y"],"z":"hello/world"}"#);

    // Distinct Unicode scalar sequences (NFC U+00E9 vs NFD e + U+0301) stay strictly distinct
    let nfc = canonicalize_jcs("{\"k\":\"\u{00E9}\"}".as_bytes(), budget()).unwrap();
    let nfd = canonicalize_jcs("{\"k\":\"e\u{0301}\"}".as_bytes(), budget()).unwrap();
    assert_ne!(nfc, nfd);

    // RFC 8785 §3.2.3 UTF-16 code-unit sort: U+1F600 (0xD83D 0xDE00) precedes U+E000 (0xE000)
    let utf16_sorted =
        canonicalize_jcs("{\"\u{E000}\":1,\"\u{1F600}\":2}".as_bytes(), budget()).unwrap();
    assert_eq!(utf16_sorted, "{\"\u{1F600}\":2,\"\u{E000}\":1}".as_bytes());

    // Caller-supplied byte, decoded-byte, nesting, and key budgets enforced BEFORE map build
    let tiny_byte_budget = DecodeBudget::new(8, 1024, 8, 64);
    let err = parse_strict_json(br#"{"key":"value"}"#, tiny_byte_budget).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::DecodeBudgetExceeded);

    let tiny_depth_budget = DecodeBudget::new(1024, 1024, 2, 64);
    let err = parse_strict_json(br#"{"a":{"b":{"c":1}}}"#, tiny_depth_budget).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::DecodeBudgetExceeded);

    let tiny_key_budget = DecodeBudget::new(1024, 1024, 8, 2);
    let err = parse_strict_json(br#"{"a":1,"b":2,"c":3}"#, tiny_key_budget).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.kind, WireErrorKind::DecodeBudgetExceeded);

    // Also test BoundedCounter directly
    assert_eq!(BoundedCounter::new(0).unwrap().value(), 0);
    assert!(BoundedCounter::new((1i64 << 53) - 1).is_ok());
    assert!(BoundedCounter::new(1i64 << 53).is_err());
    assert_eq!(StrictJsonValue::Null.to_jcs_bytes(), b"null");
}

// ---------------------------------------------------------------------------
// 5. `SignedJsonPayload<T>` preimage format, tamper checks, and 6 parity digests
// ---------------------------------------------------------------------------

#[test]
fn signed_json_payload_preimage_format_tamper_checks_and_six_parity_values() {
    #[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ParityBody {
        two_pow_53_minus_1: ExactI128,
        two_pow_53_plus_1: ExactI128,
        i128_min: ExactI128,
        i128_max: ExactI128,
        u128_max: ExactU128,
        synthetic_posix_ns: PosixNanos,
    }

    let body = ParityBody {
        two_pow_53_minus_1: ExactI128((1i128 << 53) - 1),
        two_pow_53_plus_1: ExactI128((1i128 << 53) + 1),
        i128_min: ExactI128(i128::MIN),
        i128_max: ExactI128(i128::MAX),
        u128_max: ExactU128(u128::MAX),
        synthetic_posix_ns: PosixNanos(9_007_199_254_740_993),
    };

    let payload = SignedJsonPayload::new("fquarry.parity.v1", "gate_surf_02_parity", body.clone())
        .expect("valid signed payload");
    assert_eq!(payload.codec, CANONICAL_JSON_V1);

    let jcs = payload.canonical_jcs_bytes(budget()).unwrap();
    let preimage = payload
        .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
        .unwrap();

    // Exact prefix check: be_u64(tag.len()) || tag || jcs_bytes
    let tag_bytes = DEFAULT_PROTOCOL_DOMAIN_TAG.as_bytes();
    let mut expected_preimage = Vec::new();
    expected_preimage.extend_from_slice(&(tag_bytes.len() as u64).to_be_bytes());
    expected_preimage.extend_from_slice(tag_bytes);
    expected_preimage.extend_from_slice(&jcs);
    assert_eq!(preimage, expected_preimage);

    // Check preimage passes cleanly on unmodified payload
    payload
        .check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "gate_surf_02_parity",
            &preimage,
            budget(),
        )
        .expect("unmodified preimage matches");

    // Altering body fails check_preimage_bytes with FQUARRY-REF-491
    let mut altered_body = payload.clone();
    altered_body.body.two_pow_53_plus_1 = ExactI128((1i128 << 53) + 2);
    let err_body = altered_body
        .check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "gate_surf_02_parity",
            &preimage,
            budget(),
        )
        .unwrap_err();
    assert_eq!(err_body.code, FQUARRY_REF_491);
    assert_eq!(err_body.kind, WireErrorKind::PreimageMismatch);

    // Altering schema fails header validation with FQUARRY-REF-491
    let mut altered_schema = payload.clone();
    altered_schema.schema = "fquarry.parity.v2".to_string();
    let err_schema = altered_schema
        .check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "gate_surf_02_parity",
            &preimage,
            budget(),
        )
        .unwrap_err();
    assert_eq!(err_schema.code, FQUARRY_REF_491);
    assert_eq!(err_schema.kind, WireErrorKind::UnsupportedSchemaVersion);

    // Altering purpose fails header validation with FQUARRY-REF-491
    let mut altered_purpose = payload.clone();
    altered_purpose.purpose = "other_purpose".to_string();
    let err_purpose = altered_purpose
        .check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "gate_surf_02_parity",
            &preimage,
            budget(),
        )
        .unwrap_err();
    assert_eq!(err_purpose.code, FQUARRY_REF_491);
    assert_eq!(err_purpose.kind, WireErrorKind::InvalidPayloadHeader);

    // Strict decode roundtrip
    let (decoded, decoded_jcs): (SignedJsonPayload<ParityBody>, _) =
        decode_signed_payload_strict(&jcs, "fquarry.parity.v1", "gate_surf_02_parity", budget())
            .unwrap();
    assert_eq!(decoded, payload);
    assert_eq!(decoded_jcs, jcs);

    // Separate opaque signature metadata stays strictly outside the payload preimage
    let carrier = SignedArtifactCarrier {
        payload: payload.clone(),
        signature: Some(OpaqueSignatureMetadata {
            algorithm: "ed25519".to_string(),
            key_id: "external-verifier-key-1".to_string(),
            signature_opaque: "opaque-signature-metadata-not-verified-by-wire".to_string(),
        }),
    };
    assert_eq!(
        carrier
            .payload
            .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
            .unwrap(),
        preimage
    );

    // The candidate's JCS bytes and preimage must equal values derived OUTSIDE fquarry-wire
    // (Python compact sorted-key JSON + external `b3sum`; derivation in tests/fixtures/README.md,
    // ADR-VERIFY-04). Building the expectation from the candidate's own output proves nothing.
    let root = load_fixture_root();
    let pinned = &root["signed_parity_payload"];
    assert_eq!(pinned["schema"].as_str().unwrap(), payload.schema);
    assert_eq!(pinned["purpose"].as_str().unwrap(), payload.purpose);
    assert_eq!(
        String::from_utf8(jcs.clone()).unwrap(),
        pinned["expected_jcs"].as_str().unwrap()
    );
    assert_eq!(
        blake3::hash(&jcs).to_hex().to_string(),
        pinned["expected_jcs_blake3"].as_str().unwrap()
    );
    assert_eq!(
        preimage.len() as u64,
        pinned["expected_preimage_len"].as_u64().unwrap()
    );
    assert_eq!(
        blake3::hash(&preimage).to_hex().to_string(),
        pinned["expected_preimage_blake3"].as_str().unwrap()
    );

    // Each of the 6 parity values: JCS bytes, their BLAKE3-256, and the BLAKE3-256 of the
    // per-value signing preimage (schema `fquarry.parity.v1`, purpose = value name), all pinned.
    let parity = root["signed_parity_values_6"].as_array().unwrap();
    assert_eq!(parity.len(), 6);
    for item in parity {
        let name = item["name"].as_str().unwrap();
        let kind = item["kind"].as_str().unwrap();
        let val_raw = serde_json::to_vec(&item["value"]).unwrap();
        let (jcs_bytes, item_preimage) = match kind {
            "exact_i128" => {
                let (v, b): (ExactI128, _) = from_strict_json(&val_raw, budget()).unwrap();
                assert_eq!(to_jcs_bytes(&v, budget()).unwrap(), b);
                let p = SignedJsonPayload::new("fquarry.parity.v1", name, v).unwrap();
                (
                    b,
                    p.signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
                        .unwrap(),
                )
            }
            "exact_u128" => {
                let (v, b): (ExactU128, _) = from_strict_json(&val_raw, budget()).unwrap();
                assert_eq!(to_jcs_bytes(&v, budget()).unwrap(), b);
                let p = SignedJsonPayload::new("fquarry.parity.v1", name, v).unwrap();
                (
                    b,
                    p.signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
                        .unwrap(),
                )
            }
            "posix_nanos" => {
                let (v, b): (PosixNanos, _) = from_strict_json(&val_raw, budget()).unwrap();
                assert_eq!(to_jcs_bytes(&v, budget()).unwrap(), b);
                let p = SignedJsonPayload::new("fquarry.parity.v1", name, v).unwrap();
                (
                    b,
                    p.signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
                        .unwrap(),
                )
            }
            other => panic!("unexpected parity kind {other}"),
        };
        assert_eq!(
            String::from_utf8(jcs_bytes.clone()).unwrap(),
            item["expected_jcs"].as_str().unwrap(),
            "{name}: JCS bytes"
        );
        assert_eq!(
            blake3::hash(&jcs_bytes).to_hex().to_string(),
            item["expected_jcs_blake3"].as_str().unwrap(),
            "{name}: JCS BLAKE3-256"
        );
        assert_eq!(
            blake3::hash(&item_preimage).to_hex().to_string(),
            item["expected_preimage_blake3"].as_str().unwrap(),
            "{name}: preimage BLAKE3-256"
        );
    }

    // Planted negative: a one-unit change to a parity value must change its pinned digest.
    let bumped = ExactI128(((1i128 << 53) - 1) + 1);
    let bumped_jcs = to_jcs_bytes(&bumped, budget()).unwrap();
    assert_ne!(
        blake3::hash(&bumped_jcs).to_hex().to_string(),
        parity[0]["expected_jcs_blake3"].as_str().unwrap()
    );
}

// ---------------------------------------------------------------------------
// 6. `fa_intent` v1 (§39.4) & dependency boundary check (no core/runtime edge)
// ---------------------------------------------------------------------------

#[test]
fn fa_intent_v1_roundtrip_unknown_field_numeric_generation_and_dependency_boundary() {
    let root = load_fixture_root();
    let sample_raw = serde_json::to_vec(&root["sample_fa_intent"]).unwrap();

    let (intent, jcs) = decode_fa_intent_strict(&sample_raw, budget()).expect("valid fa_intent v1");
    assert_eq!(intent.schema, FA_INTENT_SCHEMA_V1);
    assert_eq!(intent.world, WorldRef::Sim);
    assert_eq!(intent.key.site, "site-analog-limestone-01");
    assert_eq!(intent.key.generation, ExactU128(1));
    assert_eq!(intent.to_canonical_jcs_bytes(budget()).unwrap(), jcs);

    let signed = intent.clone().into_signed_payload().unwrap();
    assert_eq!(signed.purpose, FA_INTENT_SIGN_PURPOSE);
    let preimage = signed
        .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
        .unwrap();
    assert!(preimage.ends_with(&signed.canonical_jcs_bytes(budget()).unwrap()));

    // Unknown field rejected with FQUARRY-REF-491
    let jcs_str = std::str::from_utf8(&jcs).unwrap();
    let unknown_field = format!("{{\"unexpected\":true,{}", &jcs_str[1..]);
    let err_unk = decode_fa_intent_strict(unknown_field.as_bytes(), budget()).unwrap_err();
    assert_eq!(err_unk.code, FQUARRY_REF_491);
    assert_eq!(err_unk.kind, WireErrorKind::UnknownField);

    // Exact counter `generation` sent as JSON number token rejected with FQUARRY-REF-491
    let numeric_gen = jcs_str.replacen("\"generation\":\"1\"", "\"generation\":1", 1);
    assert_ne!(numeric_gen, jcs_str);
    let err_gen = decode_fa_intent_strict(numeric_gen.as_bytes(), budget()).unwrap_err();
    assert_eq!(err_gen.code, FQUARRY_REF_491);
    assert_eq!(err_gen.exit_code, 8);

    // Direct PostSlotKey validation rejects empty identifiers
    let mut bad_key = PostSlotKey {
        book: "b".to_string(),
        branch: "TRUNK".to_string(),
        owner: "o".to_string(),
        site: "".to_string(),
        family: "f".to_string(),
        period: "2026-Q4".to_string(),
        generation: ExactU128(1),
        part: "p1".to_string(),
    };
    assert_eq!(bad_key.validate().unwrap_err().code, FQUARRY_REF_491);
    bad_key.site = "s1".to_string();
    assert!(bad_key.validate().is_ok());

    // Dependency boundary check: production `[dependencies]` of crates/fquarry-wire/Cargo.toml
    // contains ONLY the serde family plus two audited hashes: `blake3` (added by BD-017 for `steplog`,
    // §12.4 DESIGN) and `sha2` (added by BD-048.01, because Bitcoin headers are linked by SHA-256);
    // zero fquarry-core, zero fquarry-runtime, zero signing/verification cryptography.
    let manifest_text = fs::read_to_string(crate_root().join("Cargo.toml")).unwrap();
    check_wire_prod_dependencies(&manifest_text)
        .expect("fquarry-wire prod deps must be std + serde family + blake3 + sha2 only");

    // Negative control: a planted fquarry-core or fquarry-runtime edge fails the dependency check.
    let planted_core =
        format!("{manifest_text}\nfquarry-core = {{ path = \"../fquarry-core\" }}\n");
    assert!(check_wire_prod_dependencies(&planted_core).is_err());

    let planted_rt = manifest_text.replacen(
        "[dependencies]",
        "[dependencies]\nfquarry-runtime = { path = \"../fquarry-runtime\" }",
        1,
    );
    assert!(check_wire_prod_dependencies(&planted_rt).is_err());

    // Negative controls in the other TOML spellings of a production dependency.
    let planted_dotted =
        manifest_text.replacen("[dependencies]", "[dependencies]\nring.workspace = true", 1);
    assert!(check_wire_prod_dependencies(&planted_dotted).is_err());
    let planted_table = format!("{manifest_text}\n[dependencies.ed25519-dalek]\nversion = \"2\"\n");
    assert!(check_wire_prod_dependencies(&planted_table).is_err());
    let planted_target =
        format!("{manifest_text}\n[target.'cfg(unix)'.dependencies]\nring = \"0.17\"\n");
    assert!(check_wire_prod_dependencies(&planted_target).is_err());
    // Dev-dependencies stay outside the production boundary.
    let dev_only = format!("{manifest_text}\n[dev-dependencies.extra-dev]\nversion = \"1\"\n");
    assert!(check_wire_prod_dependencies(&dev_only).is_ok());
}

fn check_wire_prod_dependencies(cargo_toml: &str) -> Result<(), String> {
    let mut in_prod_deps = false;
    let mut deps = BTreeMap::new();
    for raw_line in cargo_toml.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let header = line.trim_matches(|c| c == '[' || c == ']').trim();
            // Production dependency tables: `[dependencies]`, `[target.'cfg(..)'.dependencies]`,
            // and the per-dependency forms `[dependencies.NAME]` / `[target.X.dependencies.NAME]`.
            let prod_table = header == "dependencies"
                || (header.starts_with("target.") && header.ends_with(".dependencies"));
            let prod_named = header
                .strip_prefix("dependencies.")
                .or_else(|| header.split_once(".dependencies.").map(|(_, n)| n))
                .filter(|_| header.starts_with("dependencies.") || header.starts_with("target."));
            in_prod_deps = prod_table;
            if let Some(name) = prod_named {
                deps.insert(name.trim().trim_matches('"').to_string(), String::new());
            }
            continue;
        }
        if !in_prod_deps {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            // A dotted key such as `serde.workspace = true` names the dependency `serde`.
            let name = k.split('.').next().unwrap_or("").trim().trim_matches('"');
            deps.insert(name.to_string(), v.trim().to_string());
        }
    }
    for name in deps.keys() {
        if !matches!(name.as_str(), "serde" | "serde_json" | "blake3" | "sha2") {
            return Err(format!(
                "forbidden production dependency `{name}` in fquarry-wire (admitted: serde, serde_json, blake3, sha2)"
            ));
        }
    }
    // Also reject any `fquarry-core` or `fquarry-runtime` mention in any section.
    for forbidden in [
        "fquarry-core",
        "fquarry-runtime",
        "franken_accounting",
        "frankensim",
    ] {
        if cargo_toml
            .lines()
            .filter_map(|l| l.split('#').next())
            .any(|l| l.contains(forbidden))
        {
            return Err(format!(
                "forbidden crate edge `{forbidden}` detected in fquarry-wire Cargo.toml"
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 7. Lesson L14 lint: zero flag-name literals outside `src/noclaim.rs` + negative control
// ---------------------------------------------------------------------------

#[test]
fn l14_lint_passes_on_every_crate_and_catches_every_planted_flag_literal() {
    // Live check on every crate of the three closures; only the generated module may name a flag.
    let repo = repo_root();
    for (crates, allowed) in [
        ("crates", &["fquarry-wire/src/noclaim.rs"][..]),
        ("ingest/crates", &[]),
        ("oracle/crates", &[]),
    ] {
        let root = repo.join(crates);
        assert!(root.is_dir(), "{crates} is missing, so nothing was checked");
        check_l14_flag_literals(&root, allowed)
            .expect("no no-claim flag string literals may appear outside noclaim.rs (L14)");
    }

    // Negative control: plant each of the six flag names inside a tempdir outside repo_root()
    let target_tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let temp_base = if target_tmp.starts_with(&repo) {
        std::env::temp_dir()
    } else {
        fs::create_dir_all(target_tmp).expect("create CARGO_TARGET_TMPDIR");
        target_tmp.to_path_buf()
    };
    let dir = tempfile::tempdir_in(&temp_base).expect("tempdir outside repo_root()");
    assert!(
        !dir.path().starts_with(&repo),
        "tempdir must stay outside repo_root()"
    );

    for (idx, &flag_name) in NoClaimFlags::flag_names().iter().enumerate() {
        let case_dir = dir.path().join(format!("case_{idx}"));
        fs::create_dir_all(&case_dir).unwrap();
        let planted_file = case_dir.join("offending.rs");
        fs::write(
            &planted_file,
            format!("pub const BAD: &str = \"{flag_name}\";\n"),
        )
        .unwrap();

        let violations = check_l14_flag_literals(&case_dir, &["src/noclaim.rs"])
            .expect_err("L14 lint must catch planted flag literal");
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].flag_name, flag_name);
        assert_eq!(violations[0].line, 1);
    }

    // Comments mentioning flag names are ignored while raw strings r#"..."# are caught.
    let raw_case = dir.path().join("raw_str_case");
    fs::create_dir_all(&raw_case).unwrap();
    let flag0 = NoClaimFlags::flag_names()[0];
    fs::write(
        raw_case.join("raw_offender.rs"),
        format!("// comment mentioning {flag0} is allowed\npub const Q: char = '\"';\npub const R: &str = r#\"{flag0}\"#;\n"),
    )
    .unwrap();
    let violations = check_l14_flag_literals(&raw_case, &["src/noclaim.rs"])
        .expect_err("L14 lint must catch raw string literal");
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].line, 3);
    assert_eq!(violations[0].flag_name, flag0);

    // Quick sanity check on EvidenceCutView validation
    let bad_cut = EvidenceCutView {
        cut_id: Some("".to_string()),
        committed_head: Some("h1".to_string()),
        valid_at: Some(PosixNanos(0)),
        known_at: Some(PosixNanos(0)),
        freshness_lag_ms: Some(BoundedCounter::new(0).unwrap()),
        completeness: "complete".to_string(),
    };
    assert_eq!(bad_cut.validate().unwrap_err().code, FQUARRY_REF_491);
    // Verify FaIntentEnvelope::validate rejects unsupported schema
    let mut bad_intent: FaIntentEnvelope = decode_fa_intent_strict(
        &serde_json::to_vec(&load_fixture_root()["sample_fa_intent"]).unwrap(),
        budget(),
    )
    .unwrap()
    .0;
    bad_intent.schema = "fquarry.fa_intent.v9".to_string();
    assert_eq!(
        bad_intent.validate().unwrap_err().kind,
        WireErrorKind::UnsupportedSchemaVersion
    );
}
