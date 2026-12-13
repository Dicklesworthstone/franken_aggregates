//! FMT-EXCHANGE-1 shape strictness (BD-008 AC10, review #34(2)): every exchange leaf value
//! has exactly one wire spelling. Alternate shapes that a derived serde decoder accepts
//! (positional arrays, `["genesis",null]`, `{"digest":null,"kind":"genesis"}`,
//! `{"opaque":null}`) would give distinct JCS bytes, and so distinct signing preimages,
//! for one manifest. Each must refuse FQUARRY-REF-491 (exit 8) through the generic strict
//! decoder that signed payloads and envelopes use, not only through
//! `decode_exchange_manifest`.

use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::{
    BodyEncoding, EXCHANGE_SCHEMA_V1, ExchangeManifest, ExpectedParent, decode_exchange_manifest,
};
use fquarry_wire::{FQUARRY_REF_491, FQUARRY_REF_491_EXIT, WireDigest};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HEX_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn digest(hex: &str) -> WireDigest {
    WireDigest::parse_hex(hex).unwrap()
}

fn manifest(parent: ExpectedParent, body_encoding: BodyEncoding) -> ExchangeManifest {
    ExchangeManifest {
        schema: EXCHANGE_SCHEMA_V1.to_string(),
        bytes: ExactU128(3),
        body: digest(HEX_A),
        purpose: "shape-test".to_string(),
        cut: "cut-1".to_string(),
        parent,
        producer: "producer-1".to_string(),
        source_access: "synthetic".to_string(),
        body_encoding,
    }
}

fn refuses<T: DeserializeOwned + std::fmt::Debug>(raw: &str) {
    let err = from_strict_json::<T>(raw.as_bytes(), budget())
        .map(|(value, _)| value)
        .expect_err(&format!("alternate shape must refuse: {raw}"));
    assert_eq!(err.code, FQUARRY_REF_491, "{raw}: {err:?}");
    assert_eq!(err.exit_code, FQUARRY_REF_491_EXIT, "{raw}: {err:?}");
}

fn accepts<T: DeserializeOwned + PartialEq + std::fmt::Debug>(raw: &str, expected: &T) {
    let (value, _) = from_strict_json::<T>(raw.as_bytes(), budget())
        .unwrap_or_else(|e| panic!("canonical shape must decode: {raw}: {e:?}"));
    assert_eq!(&value, expected, "{raw}");
}

#[test]
fn canonical_spellings_round_trip_and_are_the_only_accepted_forms() {
    // Written by hand from the Serialize contract (sorted keys, snake_case tags).
    accepts(r#"{"kind":"genesis"}"#, &ExpectedParent::Genesis);
    accepts(
        &format!(r#"{{"digest":"{HEX_B}","kind":"head"}}"#),
        &ExpectedParent::Head(digest(HEX_B)),
    );
    accepts(r#""opaque""#, &BodyEncoding::Opaque);
    accepts(r#""canonical_json""#, &BodyEncoding::CanonicalJson);
    for parent in [ExpectedParent::Genesis, ExpectedParent::Head(digest(HEX_B))] {
        for encoding in [BodyEncoding::Opaque, BodyEncoding::CanonicalJson] {
            let m = manifest(parent.clone(), encoding);
            let jcs = m.to_canonical_jcs_bytes(budget()).unwrap();
            assert_eq!(decode_exchange_manifest(&jcs, budget()).unwrap(), m);
            let (generic, _) = from_strict_json::<ExchangeManifest>(&jcs, budget()).unwrap();
            assert_eq!(generic, m);
        }
    }
    let genesis_jcs = manifest(ExpectedParent::Genesis, BodyEncoding::Opaque)
        .to_canonical_jcs_bytes(budget())
        .unwrap();
    assert!(
        String::from_utf8(genesis_jcs)
            .unwrap()
            .contains(r#""parent":{"kind":"genesis"}"#)
    );
}

#[test]
fn expected_parent_alternate_shapes_refuse_491() {
    refuses::<ExpectedParent>(r#"["genesis",null]"#);
    refuses::<ExpectedParent>(&format!(r#"["head","{HEX_B}"]"#));
    refuses::<ExpectedParent>(r#"{"digest":null,"kind":"genesis"}"#);
    refuses::<ExpectedParent>(&format!(r#"{{"digest":"{HEX_B}","kind":"genesis"}}"#));
    refuses::<ExpectedParent>(r#"{"kind":"head"}"#);
    refuses::<ExpectedParent>(r#"{"digest":null,"kind":"head"}"#);
    refuses::<ExpectedParent>(r#"{"kind":"genesis","note":"x"}"#);
    refuses::<ExpectedParent>(r#"{"kind":"root"}"#);
    refuses::<ExpectedParent>(r#"{}"#);
    refuses::<ExpectedParent>(r#""genesis""#);
    refuses::<ExpectedParent>(r#"{"genesis":null}"#);
}

#[test]
fn body_encoding_alternate_shapes_refuse_491() {
    refuses::<BodyEncoding>(r#"{"opaque":null}"#);
    refuses::<BodyEncoding>(r#"["opaque"]"#);
    refuses::<BodyEncoding>(r#""Opaque""#);
    refuses::<BodyEncoding>(r#""canonicalJson""#);
    refuses::<BodyEncoding>(r#"0"#);
}

#[test]
fn manifest_alternate_shapes_refuse_491_through_the_generic_strict_decoder() {
    let m = manifest(ExpectedParent::Head(digest(HEX_B)), BodyEncoding::Opaque);
    let canonical: Value =
        serde_json::from_slice(&m.to_canonical_jcs_bytes(budget()).unwrap()).unwrap();
    // Positional manifest, fields in declaration order.
    let positional = json!([
        EXCHANGE_SCHEMA_V1,
        "3",
        HEX_A,
        "shape-test",
        "cut-1",
        {"digest": HEX_B, "kind": "head"},
        "producer-1",
        "synthetic",
        "opaque"
    ]);
    refuses::<ExchangeManifest>(&positional.to_string());
    let with = |key: &str, value: Value| {
        let mut v = canonical.clone();
        v[key] = value;
        v.to_string()
    };
    refuses::<ExchangeManifest>(&with("parent", json!(["head", HEX_B])));
    refuses::<ExchangeManifest>(&with("parent", json!({"digest": null, "kind": "genesis"})));
    refuses::<ExchangeManifest>(&with("body_encoding", json!({"opaque": null})));
    refuses::<ExchangeManifest>(&with("extra", json!("x")));
    let mut missing = canonical.clone();
    missing.as_object_mut().unwrap().remove("producer");
    refuses::<ExchangeManifest>(&missing.to_string());
    // Control: the canonical value itself still decodes to the same manifest.
    accepts(&canonical.to_string(), &m);
}

#[test]
fn positional_manifest_within_budget_is_a_shape_refusal_not_a_budget_refusal() {
    // Review #34(1): a positional manifest that fits the budget used to decode, then fail
    // re-encoding to its larger object form with DecodeBudgetExceeded (mapped to 236 in
    // the ledger). It is malformed, so the refusal must be a shape error.
    let m = manifest(ExpectedParent::Head(digest(HEX_B)), BodyEncoding::Opaque);
    let object = m.to_canonical_jcs_bytes(budget()).unwrap();
    let positional = serde_json::to_vec(&json!([
        EXCHANGE_SCHEMA_V1,
        "3",
        HEX_A,
        "shape-test",
        "cut-1",
        {"digest": HEX_B, "kind": "head"},
        "producer-1",
        "synthetic",
        "opaque"
    ]))
    .unwrap();
    assert!(object.len() > positional.len());
    let tight = DecodeBudget::new(positional.len(), positional.len(), 4, 16);
    let err = decode_exchange_manifest(&positional, tight).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_491, "{err:?}");
    assert_ne!(
        err.kind,
        fquarry_wire::WireErrorKind::DecodeBudgetExceeded,
        "{err:?}"
    );
    // Control: the canonical object form under a budget that fits it still decodes.
    let fits = DecodeBudget::new(object.len(), object.len(), 4, 16);
    assert_eq!(decode_exchange_manifest(&object, fits).unwrap(), m);
}
