use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, OccurrenceId};
use fquarry_ledger::effect::{
    EffectIdentity, EffectIndex, EffectPhase, EffectPreflight, EffectRequest, FrameDisposition,
    StoredDisposition,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};

const BODY: &[u8] = br#"{"event":"ticket:7@1","quantity":"20","unit":"dry-short-ton"}"#;

fn request(
    occurrence: &str,
    effect: &str,
    transition: &str,
    phase: EffectPhase,
    predecessor: Option<&str>,
    body: &[u8],
) -> EffectRequest {
    EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new(occurrence).unwrap(),
            effect: DomainEffectKey::new(effect).unwrap(),
            transition: EffectTransitionKey::new(transition).unwrap(),
            phase,
            predecessor: predecessor.map(|id| EffectTransitionKey::new(id).unwrap()),
        },
        body,
        DecodeBudget::standard(),
    )
    .unwrap()
}

fn reserve(occurrence: &str) -> EffectRequest {
    request(
        occurrence,
        "shipment:7",
        "lease:7",
        EffectPhase::Reserved,
        None,
        BODY,
    )
}

fn receipt(sequence: u64, disposition: FrameDisposition) -> StoredDisposition {
    StoredDisposition {
        frame: WireDigest::parse_hex(&format!("{sequence:064x}")).unwrap(),
        sequence,
        disposition,
    }
}

#[test]
fn semantic_fingerprint_ignores_occurrence_and_json_transport_spelling() {
    let first = reserve("attempt:1");
    let reordered = request(
        "attempt:2",
        "shipment:7",
        "lease:7",
        EffectPhase::Reserved,
        None,
        br#" { "unit":"dry-short-ton", "quantity":"20", "event":"ticket:\u0037@1" } "#,
    );
    assert_ne!(first.identity().occurrence, reordered.identity().occurrence);
    assert_eq!(first.body(), BODY);
    assert_eq!(first.body(), reordered.body());
    assert_eq!(first.fingerprint(), reordered.fingerprint());
}

#[test]
fn fingerprint_protocol_matches_an_independently_spelled_preimage() {
    // The schema pins this literal binding and body, independently of the
    // candidate serializer. The eight-byte prefix is its unsigned BE length.
    let binding =
        br#"{"effect":"shipment:7","phase":"Reserved","predecessor":null,"transition":"lease:7"}"#;
    let mut preimage = b"fquarry.effect-fingerprint.v1\0".to_vec();
    preimage.extend_from_slice(&(binding.len() as u64).to_be_bytes());
    preimage.extend_from_slice(binding);
    preimage.extend_from_slice(BODY);
    let expected = blake3::hash(&preimage).to_hex().to_string();
    assert_eq!(reserve("attempt:1").fingerprint().as_str(), expected);
}

#[test]
fn every_business_binding_axis_and_unit_changes_the_fingerprint() {
    let base = reserve("attempt:1");
    let variants = [
        request(
            "attempt:1",
            "shipment:8",
            "lease:7",
            EffectPhase::Reserved,
            None,
            BODY,
        ),
        request(
            "attempt:1",
            "shipment:7",
            "lease:8",
            EffectPhase::Reserved,
            None,
            BODY,
        ),
        request(
            "attempt:1",
            "shipment:7",
            "lease:7",
            EffectPhase::Fulfilled,
            None,
            BODY,
        ),
        request(
            "attempt:1",
            "shipment:7",
            "lease:7",
            EffectPhase::Reserved,
            Some("prior:1"),
            BODY,
        ),
        request(
            "attempt:1",
            "shipment:7",
            "lease:7",
            EffectPhase::Reserved,
            None,
            br#"{"event":"ticket:7@1","quantity":"20","unit":"wet-short-ton"}"#,
        ),
        request(
            "attempt:1",
            "shipment:7",
            "lease:7",
            EffectPhase::Reserved,
            None,
            br#"{"event":"ticket:7@2","quantity":"20","unit":"dry-short-ton"}"#,
        ),
    ];
    let mut index = EffectIndex::default();
    index
        .record(&base, &receipt(0, FrameDisposition::Committed))
        .unwrap();
    for variant in variants {
        assert_ne!(base.fingerprint(), variant.fingerprint());
        let error = index.preflight(&variant).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
    }
}

#[test]
fn malformed_or_over_budget_semantic_payloads_are_refused_before_indexing() {
    for raw in [
        br#"{"x":1,"x":2}"#.as_slice(),
        br#"{"x":1,"\u0078":2}"#,
        br#"{"n":9007199254740992}"#,
        br#"{"n":-0}"#,
        br#"{"n":1.5}"#,
        br#"{"x":1} {}"#,
        br#"{"x":"\ud800"}"#,
    ] {
        let error = EffectRequest::new(
            reserve("attempt:1").identity().clone(),
            raw,
            DecodeBudget::standard(),
        )
        .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
    }
    let tiny = DecodeBudget::new(16, 16, 1, 1);
    let error =
        EffectRequest::new(reserve("attempt:1").identity().clone(), BODY, tiny).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-236", 8));
    let mut identity = reserve("attempt:1").identity().clone();
    identity.occurrence = OccurrenceId::new(&"x".repeat(128)).unwrap();
    assert!(EffectRequest::new(identity, b"{}", DecodeBudget::new(64, 64, 8, 8)).is_err());
}

#[test]
fn exact_retry_returns_original_and_duplicate_original_record_is_invalid() {
    let request = reserve("attempt:1");
    let original = receipt(4, FrameDisposition::Committed);
    let mut index = EffectIndex::default();
    assert_eq!(index.preflight(&request).unwrap(), EffectPreflight::New);
    index.record(&request, &original).unwrap();
    assert_eq!(
        index.preflight(&request).unwrap(),
        EffectPreflight::ExactRetry(original.clone())
    );
    assert_eq!(
        index.lookup(&request.identity().occurrence),
        Some(&original)
    );
    let before = index.clone();
    let error = index
        .record(&request, &receipt(5, FrameDisposition::Committed))
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-232", 8));
    assert_eq!(index, before);
}

#[test]
fn fresh_occurrence_retry_is_explicitly_aliased_and_cannot_be_repurposed() {
    let original_request = reserve("attempt:1");
    let retry = reserve("attempt:2");
    let original = receipt(0, FrameDisposition::Committed);
    let mut index = EffectIndex::default();
    index.record(&original_request, &original).unwrap();
    assert_eq!(
        index.preflight(&retry).unwrap(),
        EffectPreflight::TransitionRetry(original.clone())
    );
    assert_eq!(index.lookup(&retry.identity().occurrence), None);
    index.record_alias(&retry, &original).unwrap();
    assert_eq!(index.lookup(&retry.identity().occurrence), Some(&original));
    assert_eq!(
        index.preflight(&retry).unwrap(),
        EffectPreflight::ExactRetry(original.clone())
    );
    let changed = request(
        "attempt:2",
        "shipment:8",
        "lease:8",
        EffectPhase::Reserved,
        None,
        BODY,
    );
    let error = index.preflight(&changed).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
    assert_eq!(index.occurrence_count(), 2);
    assert_eq!(index.transition_count(), 1);

    // Additional aliases continue to refer directly to the original.
    let third = reserve("attempt:3");
    index.record_alias(&third, &original).unwrap();
    assert_eq!(index.lookup(&third.identity().occurrence), Some(&original));
    assert_eq!(index.transition_count(), 1);
}

#[test]
fn refused_occurrence_stays_refused_but_does_not_reserve_transition() {
    let refused = reserve("attempt:1");
    let retry = reserve("attempt:2");
    let refusal = receipt(0, FrameDisposition::Refused);
    let committed = receipt(1, FrameDisposition::Committed);
    let mut index = EffectIndex::default();
    index.record(&refused, &refusal).unwrap();
    assert_eq!(index.transition_count(), 0);
    assert_eq!(index.preflight(&retry).unwrap(), EffectPreflight::New);
    index.record(&retry, &committed).unwrap();
    assert_eq!(
        index.preflight(&refused).unwrap(),
        EffectPreflight::ExactRetry(refusal)
    );
    assert_eq!(
        index.preflight(&reserve("attempt:3")).unwrap(),
        EffectPreflight::TransitionRetry(committed)
    );
}

#[test]
fn refusal_can_record_a_missing_predecessor_without_admitting_it() {
    let missing = request(
        "attempt:1",
        "shipment:7",
        "ticket:7@1",
        EffectPhase::Fulfilled,
        Some("lease:missing"),
        BODY,
    );
    let mut index = EffectIndex::default();
    let before = index.clone();
    let error = index
        .record(&missing, &receipt(0, FrameDisposition::Committed))
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-231", 6));
    assert_eq!(index, before);
    let refused = receipt(0, FrameDisposition::Refused);
    index.record(&missing, &refused).unwrap();
    assert_eq!(
        index.preflight(&missing).unwrap(),
        EffectPreflight::ExactRetry(refused)
    );
    assert_eq!(index.transition_count(), 0);

    let successor = request(
        "attempt:2",
        "shipment:7",
        "settlement:7",
        EffectPhase::Settled,
        Some("ticket:7@1"),
        BODY,
    );
    let before = index.clone();
    assert!(
        index
            .record(&successor, &receipt(1, FrameDisposition::Committed))
            .is_err()
    );
    assert_eq!(index, before);
}

#[test]
fn successful_predecessors_must_exist_and_belong_to_the_same_effect() {
    let mut index = EffectIndex::default();
    index
        .record(
            &reserve("attempt:1"),
            &receipt(0, FrameDisposition::Committed),
        )
        .unwrap();
    for invalid in [
        request(
            "attempt:2",
            "shipment:8",
            "ticket:8",
            EffectPhase::Fulfilled,
            Some("lease:7"),
            BODY,
        ),
        request(
            "attempt:2",
            "shipment:7",
            "ticket:7",
            EffectPhase::Fulfilled,
            Some("missing"),
            BODY,
        ),
        request(
            "attempt:2",
            "shipment:7",
            "ticket:7",
            EffectPhase::Fulfilled,
            Some("ticket:7"),
            BODY,
        ),
    ] {
        let before = index.clone();
        let error = index
            .record(&invalid, &receipt(1, FrameDisposition::Committed))
            .unwrap_err();
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-231", 6));
        assert_eq!(index, before);
    }
    let fulfilment = request(
        "attempt:2",
        "shipment:7",
        "ticket:7",
        EffectPhase::Fulfilled,
        Some("lease:7"),
        BODY,
    );
    index
        .record(&fulfilment, &receipt(1, FrameDisposition::Committed))
        .unwrap();
    // Distinct partials may share a reservation; the adapter checks its residual.
    let partial = request(
        "attempt:3",
        "shipment:7",
        "ticket:8",
        EffectPhase::Fulfilled,
        Some("lease:7"),
        BODY,
    );
    index
        .record(&partial, &receipt(2, FrameDisposition::Committed))
        .unwrap();
    assert_eq!(index.transition_count(), 3);
}

#[test]
fn correction_requires_a_predecessor_and_compensated_disposition() {
    let mut index = EffectIndex::default();
    index
        .record(
            &reserve("attempt:1"),
            &receipt(0, FrameDisposition::Committed),
        )
        .unwrap();
    let without_parent = request(
        "attempt:2",
        "shipment:7",
        "correction:1",
        EffectPhase::Corrected,
        None,
        BODY,
    );
    let before = index.clone();
    assert!(
        index
            .record(&without_parent, &receipt(1, FrameDisposition::Compensated))
            .is_err()
    );
    assert_eq!(index, before);
    let correction = request(
        "attempt:2",
        "shipment:7",
        "correction:1",
        EffectPhase::Corrected,
        Some("lease:7"),
        BODY,
    );
    assert!(
        index
            .record(&correction, &receipt(1, FrameDisposition::Committed))
            .is_err()
    );
    assert_eq!(index, before);
    let wrong_phase = request(
        "attempt:2",
        "shipment:7",
        "correction:1",
        EffectPhase::Fulfilled,
        Some("lease:7"),
        BODY,
    );
    assert!(
        index
            .record(&wrong_phase, &receipt(1, FrameDisposition::Compensated))
            .is_err()
    );
    assert_eq!(index, before);
    let compensated = receipt(1, FrameDisposition::Compensated);
    index.record(&correction, &compensated).unwrap();
    let alias = request(
        "attempt:3",
        "shipment:7",
        "correction:1",
        EffectPhase::Corrected,
        Some("lease:7"),
        BODY,
    );
    assert_eq!(
        index.preflight(&alias).unwrap(),
        EffectPreflight::TransitionRetry(compensated.clone())
    );
    index.record_alias(&alias, &compensated).unwrap();
}

#[test]
fn invalid_aliases_never_mutate_the_index() {
    let original = receipt(0, FrameDisposition::Committed);
    let mut index = EffectIndex::default();
    let retry = reserve("attempt:2");
    let before = index.clone();
    assert!(index.record_alias(&retry, &original).is_err());
    assert_eq!(index, before);
    index.record(&reserve("attempt:1"), &original).unwrap();
    let mut wrong_sequence = original.clone();
    wrong_sequence.sequence = 1;
    let mut wrong_frame = original.clone();
    wrong_frame.frame = receipt(1, FrameDisposition::Committed).frame;
    let wrong_disposition = receipt(0, FrameDisposition::Refused);
    for wrong in [wrong_sequence, wrong_frame, wrong_disposition] {
        let before = index.clone();
        assert!(index.record_alias(&retry, &wrong).is_err());
        assert_eq!(index, before);
    }
    let before = index.clone();
    assert!(
        index
            .record(&retry, &receipt(1, FrameDisposition::Committed))
            .is_err()
    );
    assert_eq!(index, before);
    index.record_alias(&retry, &original).unwrap();
    let before = index.clone();
    assert!(index.record_alias(&retry, &original).is_err());
    assert_eq!(index, before);
}

#[test]
fn index_limits_are_atomic_and_never_evict_prior_identities() {
    let original = receipt(0, FrameDisposition::Committed);
    let mut no_transitions = EffectIndex::new(1, 0);
    let before = no_transitions.clone();
    let error = no_transitions
        .record(&reserve("attempt:1"), &original)
        .unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-236", 8));
    assert_eq!(no_transitions, before);
    no_transitions
        .record(
            &reserve("attempt:1"),
            &receipt(0, FrameDisposition::Refused),
        )
        .unwrap();
    assert_eq!(no_transitions.transition_count(), 0);

    let mut one = EffectIndex::new(1, 2);
    one.record(&reserve("attempt:1"), &original).unwrap();
    let before = one.clone();
    assert!(one.record_alias(&reserve("attempt:2"), &original).is_err());
    assert_eq!(one, before);
    let second = request(
        "attempt:2",
        "shipment:8",
        "lease:8",
        EffectPhase::Reserved,
        None,
        BODY,
    );
    assert!(
        one.record(&second, &receipt(1, FrameDisposition::Committed))
            .is_err()
    );
    assert_eq!(one, before);
    assert_eq!(
        one.preflight(&reserve("attempt:1")).unwrap(),
        EffectPreflight::ExactRetry(original)
    );
    let mut zero = EffectIndex::new(0, 0);
    assert!(
        zero.record(
            &reserve("attempt:1"),
            &receipt(0, FrameDisposition::Refused)
        )
        .is_err()
    );
    assert_eq!(zero.occurrence_count(), 0);
}

#[test]
fn replayed_originals_and_aliases_preserve_once_only_dispositions() {
    // Independent expected count: four business transitions, eight occurrences
    // each. Thirty-two journal records imply four effects, not thirty-two.
    let mut writer = EffectIndex::default();
    let mut replay = EffectIndex::default();
    let mut originals = 0;
    for attempt in 0..32 {
        let transition = attempt % 4;
        let request = request(
            &format!("attempt:{attempt}"),
            "shipment:7",
            &format!("ticket:{transition}"),
            EffectPhase::Fulfilled,
            None,
            BODY,
        );
        match writer.preflight(&request).unwrap() {
            EffectPreflight::New => {
                let stored = receipt(attempt, FrameDisposition::Committed);
                writer.record(&request, &stored).unwrap();
                replay.record(&request, &stored).unwrap();
                originals += 1;
            }
            EffectPreflight::TransitionRetry(stored) => {
                writer.record_alias(&request, &stored).unwrap();
                replay.record_alias(&request, &stored).unwrap();
            }
            EffectPreflight::ExactRetry(_) => panic!("fixture occurrences are distinct"),
        }
        // Each identical transport retry must remain a read of that disposition.
        assert!(matches!(
            replay.preflight(&request).unwrap(),
            EffectPreflight::ExactRetry(_)
        ));
    }
    assert_eq!(originals, 4);
    assert_eq!(replay.occurrence_count(), 32);
    assert_eq!(replay.transition_count(), 4);
    assert_eq!(writer, replay);
}

#[test]
fn identity_and_receipt_codecs_are_strict_and_sequences_are_exact() {
    let identity = reserve("attempt:1").identity().clone();
    let bytes = to_jcs_bytes(&identity, DecodeBudget::standard()).unwrap();
    let (decoded, canonical): (EffectIdentity, _) =
        from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
    assert_eq!(identity, decoded);
    assert_eq!(bytes, canonical);
    let stored = receipt(u64::MAX, FrameDisposition::Committed);
    let bytes = to_jcs_bytes(&stored, DecodeBudget::standard()).unwrap();
    let (decoded, canonical): (StoredDisposition, _) =
        from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
    assert_eq!(stored, decoded);
    assert_eq!(bytes, canonical);
    let json = serde_json::to_value(&stored).unwrap();
    assert_eq!(json["sequence"], "18446744073709551615");
    for invalid in [
        serde_json::json!(1),
        serde_json::json!("01"),
        serde_json::json!("-1"),
        serde_json::json!("18446744073709551616"),
    ] {
        let mut changed = json.clone();
        changed["sequence"] = invalid;
        assert!(serde_json::from_value::<StoredDisposition>(changed).is_err());
    }
    let mut changed = json;
    changed["extra"] = serde_json::json!(true);
    assert!(serde_json::from_value::<StoredDisposition>(changed).is_err());
    let mut changed = serde_json::to_value(identity).unwrap();
    changed["extra"] = serde_json::json!(true);
    assert!(serde_json::from_value::<EffectIdentity>(changed).is_err());
}

#[test]
fn every_phase_and_disposition_has_a_stable_codec() {
    for phase in [
        EffectPhase::Reserved,
        EffectPhase::Fulfilled,
        EffectPhase::Settled,
        EffectPhase::Released,
        EffectPhase::Corrected,
    ] {
        let bytes = to_jcs_bytes(&phase, DecodeBudget::standard()).unwrap();
        let (decoded, _): (EffectPhase, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!(phase, decoded);
    }
    for disposition in [
        FrameDisposition::Committed,
        FrameDisposition::Refused,
        FrameDisposition::Compensated,
    ] {
        let bytes = to_jcs_bytes(&disposition, DecodeBudget::standard()).unwrap();
        let (decoded, _): (FrameDisposition, _) =
            from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!(disposition, decoded);
        assert_eq!(
            disposition.has_effect(),
            disposition != FrameDisposition::Refused
        );
    }
    assert!(serde_json::from_str::<EffectPhase>("\"Unknown\"").is_err());
    assert!(serde_json::from_str::<FrameDisposition>("\"Unknown\"").is_err());
}

#[test]
fn a_fresh_occurrence_cannot_change_a_committed_transition_fingerprint() {
    let original = receipt(0, FrameDisposition::Committed);
    let mut index = EffectIndex::default();
    index.record(&reserve("attempt:1"), &original).unwrap();
    let changed = request(
        "attempt:2",
        "shipment:7",
        "lease:7",
        EffectPhase::Reserved,
        None,
        br#"{"event":"ticket:7@1","quantity":"21","unit":"dry-short-ton"}"#,
    );
    let before = index.clone();
    let error = index.preflight(&changed).unwrap_err();
    assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-306", 6));
    assert!(
        index
            .record(&changed, &receipt(1, FrameDisposition::Committed))
            .is_err()
    );
    assert!(index.record_alias(&changed, &original).is_err());
    assert_eq!(index, before);
}
