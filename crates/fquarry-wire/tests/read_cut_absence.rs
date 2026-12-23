//! BD-024.01: unavailable read metadata must survive the ordinary wire boundary.
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::EvidenceCutView;
use fquarry_wire::exact::{BoundedCounter, PosixNanos};
use serde_json::{Value, json};

#[test]
fn absent_cut_is_explicit_null_without_epoch_or_zero_lag() {
    let view = EvidenceCutView::unavailable();
    view.validate().unwrap();
    let bytes = to_jcs_bytes(&view, DecodeBudget::standard()).unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        value,
        json!({
            "cut_id": null, "committed_head": null, "valid_at": null,
            "known_at": null, "freshness_lag_ms": null, "completeness": "Unavailable"
        })
    );
    let (decoded, canonical): (EvidenceCutView, _) =
        from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
    decoded.validate().unwrap();
    assert_eq!(decoded, view);
    assert_eq!(canonical, bytes);
}

#[test]
fn legacy_concrete_cut_keeps_identical_canonical_json() {
    let bytes = br#"{"committed_head":"head-1","completeness":"complete","cut_id":"cut-1","freshness_lag_ms":0,"known_at":"2","valid_at":"1"}"#;
    let (view, canonical): (EvidenceCutView, _) =
        from_strict_json(bytes, DecodeBudget::standard()).unwrap();
    view.validate().unwrap();
    assert_eq!(view.valid_at, Some(PosixNanos(1)));
    assert_eq!(view.known_at, Some(PosixNanos(2)));
    assert_eq!(view.freshness_lag_ms, Some(BoundedCounter::new(0).unwrap()));
    assert_eq!(canonical, bytes);
    assert_eq!(
        to_jcs_bytes(&view, DecodeBudget::standard()).unwrap(),
        bytes
    );
}

#[test]
fn verified_head_does_not_invent_observation_time() {
    let view = EvidenceCutView {
        cut_id: Some("cut-1".into()),
        committed_head: Some("head-1".into()),
        valid_at: None,
        known_at: None,
        freshness_lag_ms: None,
        completeness: "Unknown".into(),
    };
    view.validate().unwrap();
    let value = serde_json::to_value(view).unwrap();
    assert!(value["known_at"].is_null());
    assert!(value["freshness_lag_ms"].is_null());
}

#[test]
fn missing_fields_and_false_attestations_are_rejected() {
    let original = serde_json::to_value(EvidenceCutView::unavailable()).unwrap();
    for key in [
        "cut_id",
        "committed_head",
        "valid_at",
        "known_at",
        "freshness_lag_ms",
    ] {
        let mut missing = original.clone();
        missing.as_object_mut().unwrap().remove(key);
        let bytes = serde_json::to_vec(&missing).unwrap();
        assert!(
            from_strict_json::<EvidenceCutView>(&bytes, DecodeBudget::standard()).is_err(),
            "missing {key} is not an explicit absence"
        );
    }
    for (key, value) in [
        ("cut_id", json!("cut-1")),
        ("committed_head", json!("head-1")),
        ("valid_at", json!("0")),
        ("known_at", json!("0")),
        ("freshness_lag_ms", json!(0)),
    ] {
        let mut altered = original.clone();
        altered[key] = value;
        let bytes = serde_json::to_vec(&altered).unwrap();
        let (view, _): (EvidenceCutView, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert!(
            view.validate().is_err(),
            "Unavailable must not attest {key}"
        );
    }
    let mut false_complete = original;
    false_complete["completeness"] = json!("complete");
    let view: EvidenceCutView = serde_json::from_value(false_complete).unwrap();
    assert!(view.validate().is_err());
}
