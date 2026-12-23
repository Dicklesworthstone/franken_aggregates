//! BD-003 fixture runner example invoked by `tests/e2e/bd-003.sh`.
//!
//! Uses only `fquarry_wire` + dev-dependency `blake3` (never adds `blake3` to
//! `fquarry-wire`'s production `[dependencies]`). Reads `tests/fixtures/bd003_fixtures.json`
//! and executes steps 2–9 of the BD-003 standalone smoke log.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_wire::FQUARRY_REF_491;
use fquarry_wire::canonical::{
    DEFAULT_PROTOCOL_DOMAIN_TAG, DecodeBudget, SignedJsonPayload, canonicalize_jcs,
    from_strict_json, parse_strict_json, to_jcs_bytes,
};
use fquarry_wire::envelope::{Envelope, decode_envelope_strict};
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use serde_json::{Value, json};

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!(
            "usage: bd003_fixture_cli <fixture_json_path> <exit-classes|decode|flag-mutations|malformed|round-trips|decoder-negatives|strict-json|signed-bytes> [out_path]"
        );
        return ExitCode::from(2);
    }
    let fixture_path = PathBuf::from(&args[0]);
    let step = args[1].as_str();
    let out_path = args.get(2).map(PathBuf::from);

    let raw = match fs::read_to_string(&fixture_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("failed to read {}: {e}", fixture_path.display());
            return ExitCode::from(5);
        }
    };
    let root: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("failed to parse fixture json: {e}");
            return ExitCode::from(8);
        }
    };

    let result = match step {
        "exit-classes" => run_exit_classes(&root, out_path.as_deref()),
        "decode" => run_decode(&root),
        "flag-mutations" => run_flag_mutations(&root),
        "malformed" => run_malformed(&root),
        "round-trips" => run_round_trips(&root),
        "decoder-negatives" => run_decoder_negatives(&root),
        "strict-json" => run_strict_json(&root),
        "signed-bytes" => run_signed_bytes(&root),
        other => {
            eprintln!("unknown step `{other}`");
            return ExitCode::from(2);
        }
    };

    match result {
        Ok(val) => match serde_json::to_string(&val) {
            Ok(line) => {
                println!("{line}");
                ExitCode::from(0)
            }
            Err(e) => {
                eprintln!("failed to serialize step output: {e}");
                ExitCode::from(8)
            }
        },
        Err((code, msg)) => {
            eprintln!("{msg}");
            ExitCode::from(code)
        }
    }
}

fn run_exit_classes(
    root: &Value,
    out_path: Option<&std::path::Path>,
) -> Result<Value, (u8, String)> {
    let envs = root["exit_class_envelopes"]
        .as_array()
        .ok_or((8, "missing exit_class_envelopes".to_string()))?;
    let mut emitted = Vec::new();
    let mut exits = Vec::new();
    for env_val in envs {
        let raw = serde_json::to_vec(env_val).map_err(|e| (8, e.to_string()))?;
        let (env, jcs): (Envelope<Value>, Vec<u8>) =
            decode_envelope_strict(&raw, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
        exits.push(env.exit.as_u8());
        emitted.push(String::from_utf8(jcs).map_err(|e| (8, e.to_string()))?);
    }
    if let Some(p) = out_path {
        fs::write(p, emitted.join("\n") + "\n").map_err(|e| (5, e.to_string()))?;
    }
    Ok(json!({
        "step": "exit-classes",
        "emitted_count": emitted.len(),
        "exit_classes": exits,
        "emitted_jcs_lines": emitted
    }))
}

fn run_decode(root: &Value) -> Result<Value, (u8, String)> {
    let envs = root["exit_class_envelopes"]
        .as_array()
        .ok_or((8, "missing exit_class_envelopes".to_string()))?;
    let mut decoded_exits = Vec::new();
    for env_val in envs {
        let raw = serde_json::to_vec(env_val).map_err(|e| (8, e.to_string()))?;
        let (env, _): (Envelope<Value>, _) =
            decode_envelope_strict(&raw, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
        decoded_exits.push(env.exit.as_u8());
    }
    if decoded_exits != [0, 2, 3, 4, 5, 6, 7, 8, 9] {
        return Err((8, format!("unexpected exit classes: {decoded_exits:?}")));
    }
    Ok(json!({
        "step": "decode",
        "decoded_count": decoded_exits.len(),
        "exit_classes": decoded_exits
    }))
}

fn run_flag_mutations(root: &Value) -> Result<Value, (u8, String)> {
    let ok_bytes =
        serde_json::to_vec(&root["exit_class_envelopes"][0]).map_err(|e| (8, e.to_string()))?;
    let ok_jcs = canonicalize_jcs(&ok_bytes, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let ok_str = std::str::from_utf8(&ok_jcs).map_err(|e| (8, e.to_string()))?;

    let mut refusals = Vec::new();
    for &flag in NoClaimFlags::flag_names() {
        let mutated = ok_str.replacen(&format!("\"{flag}\":false"), &format!("\"{flag}\":true"), 1);
        match decode_envelope_strict::<Value>(mutated.as_bytes(), budget()) {
            Err(err) if err.code == FQUARRY_REF_491 && err.exit_code == 8 => {
                refusals.push(err.code)
            }
            other => {
                return Err((
                    8,
                    format!("flag mutation `{flag}` was not rejected with 491: {other:?}"),
                ));
            }
        }
    }
    Ok(json!({
        "step": "flag-mutations",
        "rejected": refusals.len(),
        "total": NoClaimFlags::flag_names().len(),
        "refusal_codes": BTreeSet::from_iter(refusals)
    }))
}

fn run_malformed(root: &Value) -> Result<Value, (u8, String)> {
    let ok_bytes =
        serde_json::to_vec(&root["exit_class_envelopes"][0]).map_err(|e| (8, e.to_string()))?;
    let ok_jcs = canonicalize_jcs(&ok_bytes, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let ok_str = std::str::from_utf8(&ok_jcs).map_err(|e| (8, e.to_string()))?;
    let flag0 = NoClaimFlags::flag_names()[0];

    let cases = [
        ("exit_1", ok_str.replacen("\"exit\":0", "\"exit\":1", 1)),
        (
            "duplicate_flags",
            ok_str.replacen(
                &format!("\"flags\":{{\"{flag0}\":false"),
                &format!("\"flags\":{{\"{flag0}\":false,\"{flag0}\":false"),
                1,
            ),
        ),
        (
            "status_exit_mismatch",
            ok_str.replacen("\"exit\":0", "\"exit\":8", 1),
        ),
    ];

    let mut refusals = Vec::new();
    for (name, payload) in cases {
        match decode_envelope_strict::<Value>(payload.as_bytes(), budget()) {
            Err(err) if err.code == FQUARRY_REF_491 && err.exit_code == 8 => {
                refusals.push(err.code)
            }
            other => {
                return Err((
                    8,
                    format!("malformed case `{name}` not rejected with 491: {other:?}"),
                ));
            }
        }
    }
    Ok(json!({
        "step": "malformed",
        "rejected": refusals.len(),
        "total": 3,
        "refusal_codes": BTreeSet::from_iter(refusals)
    }))
}

fn run_round_trips(root: &Value) -> Result<Value, (u8, String)> {
    let rt = &root["exact_round_trips"];
    let r1 = serde_json::to_vec(&rt["two_pow_53_plus_1"]).map_err(|e| (8, e.to_string()))?;
    let r2 = serde_json::to_vec(&rt["i128_min"]).map_err(|e| (8, e.to_string()))?;
    let r3 = serde_json::to_vec(&rt["one_over_u128_max"]).map_err(|e| (8, e.to_string()))?;

    let (v1, b1): (ExactI128, _) =
        from_strict_json(&r1, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let (v2, b2): (ExactI128, _) =
        from_strict_json(&r2, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let (v3, b3): (ExactRatio, _) =
        from_strict_json(&r3, budget()).map_err(|e| (e.exit_code, e.to_string()))?;

    let e1 = to_jcs_bytes(&v1, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let e2 = to_jcs_bytes(&v2, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let e3 = to_jcs_bytes(&v3, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    if e1 != b1 || e2 != b2 || e3 != b3 {
        return Err((8, "exact round-trip JCS mismatch".to_string()));
    }
    Ok(json!({
        "step": "round-trips",
        "passed": 3,
        "total": 3
    }))
}

fn run_decoder_negatives(root: &Value) -> Result<Value, (u8, String)> {
    let negatives = root["decoder_negatives_14"]
        .as_array()
        .ok_or((8, "missing decoder_negatives_14".to_string()))?;
    let mut refusals = Vec::new();
    for case in negatives {
        let id = case["id"].as_str().unwrap_or("unknown");
        let target = case["target"].as_str().unwrap_or("");
        let raw = case["raw_json"].as_str().unwrap_or("").as_bytes();
        let err = match target {
            "exact_i128" => from_strict_json::<ExactI128>(raw, budget()).err(),
            "exact_u128" => from_strict_json::<ExactU128>(raw, budget()).err(),
            "exact_ratio" => from_strict_json::<ExactRatio>(raw, budget()).err(),
            _ => None,
        };
        match err {
            Some(e) if e.code == FQUARRY_REF_491 && e.exit_code == 8 => refusals.push(e.code),
            other => return Err((8, format!("negative {id} not rejected with 491: {other:?}"))),
        }
    }
    Ok(json!({
        "step": "decoder-negatives",
        "rejected": refusals.len(),
        "total": negatives.len(),
        "refusal_codes": BTreeSet::from_iter(refusals)
    }))
}

fn run_strict_json(root: &Value) -> Result<Value, (u8, String)> {
    let ok_bytes =
        serde_json::to_vec(&root["exit_class_envelopes"][0]).map_err(|e| (8, e.to_string()))?;
    let ok_jcs = canonicalize_jcs(&ok_bytes, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
    let ok_str = std::str::from_utf8(&ok_jcs).map_err(|e| (8, e.to_string()))?;

    let mut refusals = Vec::new();
    let mut expect_491 =
        |label: &str, res: Result<(), fquarry_wire::WireError>| -> Result<(), (u8, String)> {
            match res {
                Err(e) if e.code == FQUARRY_REF_491 && e.exit_code == 8 => {
                    refusals.push(e.code);
                    Ok(())
                }
                other => Err((
                    8,
                    format!("strict-json case `{label}` not rejected with 491: {other:?}"),
                )),
            }
        };

    for (label, raw) in [
        ("escaped_duplicate", br#"{"a":1,"\u0061":2}"#.as_slice()),
        (
            "nested_duplicate",
            br#"{"o":{"k":1,"\u006b":2}}"#.as_slice(),
        ),
        ("unpaired_surrogate", br#"{"s":"\uD800"}"#.as_slice()),
        ("negative_zero", br#"{"x":-0}"#.as_slice()),
    ] {
        expect_491(label, parse_strict_json(raw, budget()).map(|_| ()))?;
    }

    // Numeric timestamp (both safe-range and >2^53)
    expect_491(
        "numeric_timestamp_safe",
        from_strict_json::<PosixNanos>(b"1700000000", budget()).map(|_| ()),
    )?;
    expect_491(
        "numeric_timestamp_large",
        from_strict_json::<PosixNanos>(b"9007199254740993", budget()).map(|_| ()),
    )?;

    // Unknown field & unknown envelope schema version
    let unk = format!("{{\"bogus\":1,{}", &ok_str[1..]);
    expect_491(
        "unknown_field",
        decode_envelope_strict::<Value>(unk.as_bytes(), budget()).map(|_| ()),
    )?;

    let bad_ver = ok_str.replacen("fquarry.envelope.v1", "fquarry.envelope.v9", 1);
    expect_491(
        "unknown_version",
        decode_envelope_strict::<Value>(bad_ver.as_bytes(), budget()).map(|_| ()),
    )?;

    // Caller byte-bound and nesting-bound rejections
    let tight_bytes = DecodeBudget::new(8, 64, 8, 16);
    expect_491(
        "byte_budget",
        parse_strict_json(br#"{"long_key":"long_value"}"#, tight_bytes).map(|_| ()),
    )?;

    let tight_depth = DecodeBudget::new(1024, 1024, 2, 16);
    expect_491(
        "nesting_budget",
        parse_strict_json(br#"{"a":{"b":{"c":1}}}"#, tight_depth).map(|_| ()),
    )?;

    // Altered signed body, schema, and purpose refused with FQUARRY-REF-491
    let signed = SignedJsonPayload::new("fquarry.parity.v1", "bd003_strict_check", ExactI128(42))
        .map_err(|e| (e.exit_code, e.to_string()))?;
    let preimage = signed
        .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
        .map_err(|e| (e.exit_code, e.to_string()))?;

    let mut alt_body = signed.clone();
    alt_body.body = ExactI128(43);
    expect_491(
        "altered_signed_body",
        alt_body.check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "bd003_strict_check",
            &preimage,
            budget(),
        ),
    )?;

    let mut alt_schema = signed.clone();
    alt_schema.schema = "fquarry.parity.v2".to_string();
    expect_491(
        "altered_signed_schema",
        alt_schema.check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "bd003_strict_check",
            &preimage,
            budget(),
        ),
    )?;

    let mut alt_purpose = signed;
    alt_purpose.purpose = "other_purpose".to_string();
    expect_491(
        "altered_signed_purpose",
        alt_purpose.check_preimage_bytes(
            DEFAULT_PROTOCOL_DOMAIN_TAG,
            "fquarry.parity.v1",
            "bd003_strict_check",
            &preimage,
            budget(),
        ),
    )?;

    // Key reordering & escape invariance + Unicode scalar distinctness (NFC vs NFD)
    let jcs_a = canonicalize_jcs(br#"{ "z" : "hello\/world" , "\u0061" : 1 }"#, budget())
        .map_err(|e| (e.exit_code, e.to_string()))?;
    let jcs_b = canonicalize_jcs(br#"{"a":1,"z":"hello/world"}"#, budget())
        .map_err(|e| (e.exit_code, e.to_string()))?;
    if jcs_a != jcs_b {
        return Err((8, "JCS key-order/escape invariance failed".to_string()));
    }
    let nfc = canonicalize_jcs("{\"k\":\"\u{00E9}\"}".as_bytes(), budget())
        .map_err(|e| (e.exit_code, e.to_string()))?;
    let nfd = canonicalize_jcs("{\"k\":\"e\u{0301}\"}".as_bytes(), budget())
        .map_err(|e| (e.exit_code, e.to_string()))?;
    if nfc == nfd {
        return Err((
            8,
            "NFC and NFD Unicode scalar sequences collapsed".to_string(),
        ));
    }

    Ok(json!({
        "step": "strict-json",
        "rejected": refusals.len(),
        "total": 13,
        "jcs_invariance_ok": true,
        "unicode_distinct_ok": true,
        "refusal_codes": BTreeSet::from_iter(refusals)
    }))
}

fn run_signed_bytes(root: &Value) -> Result<Value, (u8, String)> {
    let parity = root["signed_parity_values_6"]
        .as_array()
        .ok_or((8, "missing signed_parity_values_6".to_string()))?;
    let mut jcs_digests = serde_json::Map::new();
    let mut preimage_digests = serde_json::Map::new();
    for item in parity {
        let name = item["name"]
            .as_str()
            .ok_or((8, "missing parity name".to_string()))?;
        let kind = item["kind"]
            .as_str()
            .ok_or((8, "missing parity kind".to_string()))?;
        let raw = serde_json::to_vec(&item["value"]).map_err(|e| (8, e.to_string()))?;
        let (jcs_bytes, preimage) = match kind {
            "exact_i128" => {
                let (v, b): (ExactI128, _) =
                    from_strict_json(&raw, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
                let p = SignedJsonPayload::new("fquarry.parity.v1", name, v)
                    .map_err(|e| (e.exit_code, e.to_string()))?;
                let pre = p
                    .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
                    .map_err(|e| (e.exit_code, e.to_string()))?;
                (b, pre)
            }
            "exact_u128" => {
                let (v, b): (ExactU128, _) =
                    from_strict_json(&raw, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
                let p = SignedJsonPayload::new("fquarry.parity.v1", name, v)
                    .map_err(|e| (e.exit_code, e.to_string()))?;
                let pre = p
                    .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
                    .map_err(|e| (e.exit_code, e.to_string()))?;
                (b, pre)
            }
            "posix_nanos" => {
                let (v, b): (PosixNanos, _) =
                    from_strict_json(&raw, budget()).map_err(|e| (e.exit_code, e.to_string()))?;
                let p = SignedJsonPayload::new("fquarry.parity.v1", name, v)
                    .map_err(|e| (e.exit_code, e.to_string()))?;
                let pre = p
                    .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, budget())
                    .map_err(|e| (e.exit_code, e.to_string()))?;
                (b, pre)
            }
            other => return Err((8, format!("unknown parity kind {other}"))),
        };
        let jcs_hex = blake3::hash(&jcs_bytes).to_hex().to_string();
        let preimage_hex = blake3::hash(&preimage).to_hex().to_string();
        // Fail closed against the digests pinned in the fixture, which were derived outside
        // fquarry-wire with external `b3sum` (tests/fixtures/README.md, ADR-VERIFY-04).
        for (field, observed) in [
            ("expected_jcs_blake3", &jcs_hex),
            ("expected_preimage_blake3", &preimage_hex),
        ] {
            let pinned = item[field]
                .as_str()
                .ok_or((8, format!("{name}: fixture has no pinned `{field}`")))?;
            if pinned != observed {
                return Err((
                    8,
                    format!(
                        "{FQUARRY_REF_491}: {name}: {field} mismatch: candidate {observed}, pinned {pinned}"
                    ),
                ));
            }
        }
        jcs_digests.insert(name.to_string(), Value::String(jcs_hex));
        preimage_digests.insert(name.to_string(), Value::String(preimage_hex));
    }
    Ok(json!({
        "step": "signed-bytes",
        "parity_count": jcs_digests.len(),
        "pinned_matches": jcs_digests.len() + preimage_digests.len(),
        "jcs_blake3_digests": Value::Object(jcs_digests),
        "preimage_blake3_digests": Value::Object(preimage_digests)
    }))
}
