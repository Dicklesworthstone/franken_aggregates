//! FMT-EXCHANGE-1 shape strictness (BD-008 AC10, review #34(2)): every exchange leaf value
//! has exactly one wire spelling. Alternate shapes that a derived serde decoder accepts
//! (positional arrays, `["genesis",null]`, `{"digest":null,"kind":"genesis"}`,
//! `{"opaque":null}`) would give distinct JCS bytes, and so distinct signing preimages,
//! for one manifest. Each must refuse FQUARRY-REF-491 (exit 8) through the generic strict
//! decoder that signed payloads and envelopes use, not only through
//! `decode_exchange_manifest`.

use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::exchange::geo::{CertificateState, CompiledGeoArtifact, HalfOpenIntervalWire};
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

/// FMT-GEO-1 (BD-008 AC12): one lane with a certificate in each of the five §10.4 states. The bytes are written by
/// hand from the plan's fields, with sorted keys and no spaces, so they do not come from the encoder.
#[test]
fn a_geo_artifact_with_every_certificate_state_round_trips_byte_for_byte() {
    const WINDOW: &str = r#"{"end_ns":"20","start_ns":"10"}"#;
    let certificate = |kind: &str, state: &str| {
        let direction = r#""direction_from":"yard-1","direction_to":"gate-1""#;
        let operands = r#""service_predicate":"rule-1","vehicle_class":"class8""#;
        let scope = format!(
            r#"{direction},"predicate_kind":"{kind}","product_use":"base","route_id":"l1",{operands}"#
        );
        format!(r#"{{"scope":{{{scope}}},"state":{{{state}}}}}"#)
    };
    let verified_true = format!(r#""state":"verified_true","valid":{WINDOW},"witness":"w1""#);
    let verified_false = format!(
        r#""reason":"posted","rule":"r2","state":"verified_false","valid":{WINDOW},"witness":"w2""#
    );
    let not_applicable =
        format!(r#""rule":"r3","state":"not_applicable","valid":{WINDOW},"witness":"w3""#);
    let unknown = r#""missing":["survey"],"state":"unknown_unchecked""#;
    let expired = r#""expired_at":"9","prior_witness":"w5","state":"expired""#;
    let lane = [
        format!(r#""eligible":[{}]"#, certificate("eligible", unknown)),
        r#""from":"yard-1","id":"l1""#.to_owned(),
        format!(
            r#""legal":[{},{}]"#,
            certificate("legal", &verified_false),
            certificate("legal", &not_applicable)
        ),
        r#""metrics":{"distance_m":"420","elevation_delta_mm":"-7"}"#.to_owned(),
        format!(r#""operable":[{}]"#, certificate("operable", expired)),
        format!(r#""physical":{}"#, certificate("physical", &verified_true)),
        r#""to":"gate-1""#.to_owned(),
    ]
    .join(",");
    let producer = [
        r#""acquired_at_ns":"10","producer_id":"compiler-1""#.to_owned(),
        format!(r#""raw_source_lineage":["{HEX_A}"],"region_of_applicability":"US-TX""#),
        r#""software_version":"1","synthetic":true"#.to_owned(),
        format!(r#""tool_digest":"{HEX_B}","transform_options":"none""#),
    ]
    .join(",");
    let survey = r#""footprint_id":"f1","id":"s1","volume_cubic_meters_milli":"3""#;
    let artifact = [
        r#""crs_horizontal":{"code":"EPSG:2276","datum":"NAD83"}"#.to_owned(),
        r#""crs_vertical":{"code":"NAVD88","realization":"GEOID18"}"#.to_owned(),
        r#""error_budget":{"basis":"b1","horizontal_tol_mm":"5","vertical_tol_mm":"2"}"#.to_owned(),
        format!(r#""geoid_grid":"{HEX_A}","lanes":[{{{lane}}}],"manifest":"{HEX_B}""#),
        r#""nodes":[{"id":"yard-1","label":"Yard 1","role":"Origin"}]"#.to_owned(),
        format!(r#""producer":{{{producer}}},"schema":"fquarry.geo.v1""#),
        format!(r#""support_map":"m1","surveys":[{{"acquired":{WINDOW},{survey}}}]"#),
        format!(r#""transform_digest":"{HEX_A}","valid":{WINDOW}"#),
    ]
    .join(",");
    let raw = format!("{{{artifact}}}");

    let decoded = CompiledGeoArtifact::decode_strict(raw.as_bytes(), budget()).unwrap();
    let encoded = decoded.to_canonical_jcs_bytes(budget()).unwrap();
    assert_eq!(String::from_utf8(encoded).unwrap(), raw);
    let valid = HalfOpenIntervalWire {
        start_ns: PosixNanos(10),
        end_ns: PosixNanos(20),
    };
    let lane = &decoded.lanes[0];
    let states = [
        &lane.physical,
        &lane.legal[0],
        &lane.legal[1],
        &lane.eligible[0],
        &lane.operable[0],
    ];
    let expected = [
        CertificateState::VerifiedTrue {
            witness: "w1".into(),
            valid,
        },
        CertificateState::VerifiedFalse {
            witness: "w2".into(),
            rule: "r2".into(),
            valid,
            reason: "posted".into(),
        },
        CertificateState::NotApplicable {
            witness: "w3".into(),
            rule: "r3".into(),
            valid,
        },
        CertificateState::UnknownUnchecked {
            missing: vec!["survey".into()],
        },
        CertificateState::Expired {
            expired_at: PosixNanos(9),
            prior_witness: "w5".into(),
        },
    ];
    assert_eq!(
        states.map(|certificate| certificate.state.clone()),
        expected
    );

    // A sixth state, a field of another state, and a state without its reason all refuse.
    for (good, bad) in [
        (r#""state":"expired""#, r#""state":"lapsed""#),
        (
            r#""missing":["survey"],"#,
            r#""missing":["survey"],"rule":"r4","#,
        ),
        (r#""reason":"posted","#, ""),
    ] {
        assert!(raw.contains(good));
        refuses::<CompiledGeoArtifact>(&raw.replacen(good, bad, 1));
    }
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
