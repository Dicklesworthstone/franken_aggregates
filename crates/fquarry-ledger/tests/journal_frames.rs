use std::collections::BTreeSet;

use fquarry_core::ids::{
    DataGrantId, DomainEffectKey, EffectTransitionKey, EvidenceCutId, LedgerCutRef, OccurrenceId,
    PublicCutRef, SimRunId, SimWorldId, TenantId, WorldRef,
};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, FrameDisposition};
use fquarry_ledger::frame::{
    FRAME_HEADER_BYTES, FRAME_OVERHEAD_BYTES, JOURNAL_FRAME_SCHEMA_V1, JournalFrame, frame_digest,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::ExpectedParent;
use serde_json::Value;

const GOLDEN_PAYLOAD: &str = r#"{"body":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","body_bytes":"7","cell":"cell-1","cut":"cut-1","disposition":"Committed","epoch":"1","identity":null,"previous":{"kind":"genesis"},"schema":"fquarry.journal-frame.v1","sequence":"0","world":{"Sim":["sim-run","world-1"]}}"#;

fn digest(letter: char) -> WireDigest {
    WireDigest::parse_hex(&letter.to_string().repeat(64)).unwrap()
}

fn frame() -> JournalFrame {
    JournalFrame {
        schema: JOURNAL_FRAME_SCHEMA_V1.into(),
        cell: "cell-1".into(),
        world: WorldRef::Sim(
            SimRunId::new("sim-run").unwrap(),
            SimWorldId::new("world-1").unwrap(),
        ),
        cut: EvidenceCutId::new("cut-1").unwrap(),
        epoch: ExactU128(1),
        sequence: ExactU128(0),
        previous: ExpectedParent::Genesis,
        body: digest('a'),
        body_bytes: ExactU128(7),
        disposition: FrameDisposition::Committed,
        identity: None,
    }
}

fn golden() -> Vec<u8> {
    // Independent derivation: 295 ASCII payload bytes, 14 header bytes and 4 CRC
    // bytes. Python zlib.crc32(header + literal payload) gives 0xbf811e0c.
    let mut raw = b"FQRY\x00\x01\x00\x00\x00\x00\x00\x00\x01\x27".to_vec();
    raw.extend_from_slice(GOLDEN_PAYLOAD.as_bytes());
    raw.extend_from_slice(&[0xbf, 0x81, 0x1e, 0x0c]);
    raw
}

// Mutation fixtures need valid framing so that semantic refusals cannot be
// mistaken for checksum failures. This reference uses the forward polynomial
// and bit reversals, independently of the codec's reflected implementation.
fn reference_crc(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(byte.reverse_bits()) << 24;
        for _ in 0..8 {
            crc = if crc & 0x8000_0000 != 0 {
                (crc << 1) ^ 0x04c1_1db7
            } else {
                crc << 1
            };
        }
    }
    crc.reverse_bits() ^ u32::MAX
}

fn wrap(payload: &[u8]) -> Vec<u8> {
    let mut raw = b"FQRY\x00\x01".to_vec();
    raw.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    raw.extend_from_slice(payload);
    let crc = reference_crc(&raw);
    raw.extend_from_slice(&crc.to_be_bytes());
    raw
}

fn wire_mutation(change: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut value: Value = serde_json::from_str(GOLDEN_PAYLOAD).unwrap();
    change(&mut value);
    wrap(&serde_json::to_vec(&value).unwrap())
}

fn assert_integrity(raw: &[u8]) {
    let error = JournalFrame::decode(raw, DecodeBudget::standard()).unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-232");
    assert_eq!(error.exit_code(), 8);
}

#[test]
fn known_frame_matches_independent_header_length_and_zlib_checksum() {
    let expected = golden();
    assert_eq!(GOLDEN_PAYLOAD.len(), 295);
    assert_eq!(expected.len(), 313);
    assert_eq!(FRAME_HEADER_BYTES, 14);
    assert_eq!(FRAME_OVERHEAD_BYTES, 18);
    assert_eq!(reference_crc(b"123456789"), 0xcbf4_3926);
    assert_eq!(wrap(GOLDEN_PAYLOAD.as_bytes()), expected);
    assert_eq!(frame().encode(DecodeBudget::standard()).unwrap(), expected);
    assert_eq!(
        JournalFrame::decode(&expected, DecodeBudget::standard()).unwrap(),
        frame()
    );
}

#[test]
fn every_truncation_and_uncommitted_trailing_byte_is_rejected() {
    let raw = golden();
    for end in 0..raw.len() {
        assert_integrity(&raw[..end]);
    }
    let mut trailing = raw.clone();
    trailing.push(0);
    assert_integrity(&trailing);
    trailing.extend_from_slice(&raw);
    assert_integrity(&trailing);
}

#[test]
fn magic_version_declared_length_payload_and_checksum_are_checked() {
    let original = golden();
    // Flip one byte in each part while retaining the old checksum.
    for position in [0, 4, 5, 12, 14, 100, original.len() - 1] {
        let mut corrupt = original.clone();
        corrupt[position] ^= 1;
        assert_integrity(&corrupt);
    }
    let mut wrong_version = original;
    wrong_version[5] = 2;
    let crc_start = wrong_version.len() - 4;
    let crc = reference_crc(&wrong_version[..crc_start]);
    wrong_version[crc_start..].copy_from_slice(&crc.to_be_bytes());
    assert_integrity(&wrong_version);
}

#[test]
fn declared_length_cannot_allocate_past_the_decode_budget() {
    let mut forged = golden();
    forged[6..14].copy_from_slice(&u64::MAX.to_be_bytes());
    let error = JournalFrame::decode(&forged, DecodeBudget::standard()).unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-236");
    assert_eq!(error.exit_code(), 8);

    let raw = golden();
    let mut budget = DecodeBudget::standard();
    budget.max_encoded_bytes = raw.len() - 1;
    let error = JournalFrame::decode(&raw, budget).unwrap_err();
    assert_eq!(error.code(), "FQUARRY-REF-236");
    assert_eq!(
        frame().encode(budget).unwrap_err().code(),
        "FQUARRY-REF-236"
    );

    budget.max_encoded_bytes = FRAME_OVERHEAD_BYTES - 1;
    assert_eq!(
        frame().encode(budget).unwrap_err().code(),
        "FQUARRY-REF-236"
    );
}

#[test]
fn exact_byte_budget_includes_the_header_and_trailer() {
    let raw = golden();
    let budget = DecodeBudget::new(raw.len(), 4096, 32, 100);
    assert_eq!(frame().encode(budget).unwrap(), raw);
    assert_eq!(JournalFrame::decode(&raw, budget).unwrap(), frame());
}

#[test]
fn frame_field_strings_are_bounded_before_serialization() {
    let oversized = "x".repeat(4096);
    let budget = DecodeBudget::new(512, 512, 32, 100);
    for world in [
        WorldRef::Sim(
            SimRunId::new(&oversized).unwrap(),
            SimWorldId::new("world-1").unwrap(),
        ),
        WorldRef::Replay(LedgerCutRef::new(&oversized).unwrap()),
        WorldRef::Shadow(
            TenantId::new("tenant-1").unwrap(),
            DataGrantId::new(&oversized).unwrap(),
        ),
        WorldRef::Reality(PublicCutRef::new(&oversized).unwrap()),
    ] {
        let mut value = frame();
        value.world = world;
        assert_eq!(value.encode(budget).unwrap_err().code(), "FQUARRY-REF-236");
    }

    // No individual identifier exceeds the budget; their aggregate does.
    let mut value = frame();
    value.world = WorldRef::Sim(
        SimRunId::new(&"r".repeat(200)).unwrap(),
        SimWorldId::new(&"w".repeat(200)).unwrap(),
    );
    value.cut = EvidenceCutId::new(&"c".repeat(200)).unwrap();
    assert_eq!(value.encode(budget).unwrap_err().code(), "FQUARRY-REF-236");

    // JSON escaping can exceed the encoded budget before decoded bytes do.
    value = frame();
    value.cut = EvidenceCutId::new(&"\\".repeat(256)).unwrap();
    assert_eq!(value.encode(budget).unwrap_err().code(), "FQUARRY-REF-236");

    value = frame();
    value.identity = Some(EffectIdentity {
        occurrence: OccurrenceId::new(&oversized).unwrap(),
        effect: DomainEffectKey::new("shipment-1").unwrap(),
        transition: EffectTransitionKey::new("lease-1").unwrap(),
        phase: EffectPhase::Reserved,
        predecessor: None,
    });
    assert_eq!(value.encode(budget).unwrap_err().code(), "FQUARRY-REF-236");
}

#[test]
fn decoded_string_depth_and_key_budgets_are_enforced() {
    let raw = golden();
    for budget in [
        DecodeBudget::new(4096, 8, 32, 100),
        DecodeBudget::new(4096, 4096, 1, 100),
        DecodeBudget::new(4096, 4096, 32, 1),
    ] {
        let error = JournalFrame::decode(&raw, budget).unwrap_err();
        assert_eq!(error.code(), "FQUARRY-REF-236");
    }
}

#[test]
fn noncanonical_duplicate_unknown_missing_and_positional_fields_are_rejected() {
    assert_integrity(&wrap(format!(" {GOLDEN_PAYLOAD}").as_bytes()));
    let duplicate = GOLDEN_PAYLOAD.replace("\"epoch\":\"1\"", "\"epoch\":\"1\",\"epoch\":\"1\"");
    assert_integrity(&wrap(duplicate.as_bytes()));
    assert_integrity(&wire_mutation(|v| {
        v["unregistered"] = Value::Bool(true);
    }));
    assert_integrity(&wire_mutation(|v| {
        v.as_object_mut().unwrap().remove("cut");
    }));
    assert_integrity(&wire_mutation(|v| {
        v["previous"] = serde_json::json!({"kind": "genesis", "digest": null});
    }));
    let v: Value = serde_json::from_str(GOLDEN_PAYLOAD).unwrap();
    let positional = serde_json::json!([
        v["schema"],
        v["cell"],
        v["world"],
        v["cut"],
        v["epoch"],
        v["sequence"],
        v["previous"],
        v["body"],
        v["body_bytes"],
        v["disposition"],
        v["identity"]
    ]);
    assert_integrity(&wrap(&serde_json::to_vec(&positional).unwrap()));
}

#[test]
fn schema_cell_ids_and_canonical_exact_counters_are_validated() {
    for (field, value) in [
        ("schema", Value::String("fquarry.journal-frame.v2".into())),
        ("cell", Value::String("".into())),
        ("cell", Value::String("cell 1".into())),
        ("cell", Value::String("x".repeat(1025))),
        ("cut", Value::String("".into())),
        ("epoch", Value::String("0".into())),
        ("epoch", Value::String("01".into())),
        ("epoch", Value::String("18446744073709551616".into())),
        ("epoch", Value::from(1)),
        ("sequence", Value::String("-1".into())),
        ("sequence", Value::String("18446744073709551616".into())),
        ("sequence", Value::from(0)),
        ("body_bytes", Value::String("18446744073709551616".into())),
        ("body_bytes", Value::from(7)),
        ("body", Value::String("AA".repeat(32))),
    ] {
        assert_integrity(&wire_mutation(|v| {
            v[field] = value;
        }));
    }
}

#[test]
fn sequence_zero_is_equivalent_to_an_explicit_genesis_parent() {
    let mut value = frame();
    value.sequence = ExactU128(1);
    assert_eq!(
        value.encode(DecodeBudget::standard()).unwrap_err().code(),
        "FQUARRY-REF-232"
    );
    value.previous = ExpectedParent::Head(digest('b'));
    let encoded = value.encode(DecodeBudget::standard()).unwrap();
    assert_eq!(
        JournalFrame::decode(&encoded, DecodeBudget::standard()).unwrap(),
        value
    );
    value.sequence = ExactU128(0);
    assert_eq!(
        value.encode(DecodeBudget::standard()).unwrap_err().code(),
        "FQUARRY-REF-232"
    );

    assert_integrity(&wire_mutation(|v| {
        v["sequence"] = Value::String("1".into());
    }));
    assert_integrity(&wire_mutation(|v| {
        v["previous"] = serde_json::json!({"kind": "head", "digest": "b".repeat(64)});
    }));
}

#[test]
fn complete_frame_identity_binds_cell_world_cut_body_and_epoch() {
    let mut addresses = BTreeSet::new();
    let original = frame();
    addresses.insert(frame_digest(&original.encode(DecodeBudget::standard()).unwrap()).unwrap());
    let mut changed = original.clone();
    changed.cell = "cell-2".into();
    addresses.insert(frame_digest(&changed.encode(DecodeBudget::standard()).unwrap()).unwrap());
    changed = original.clone();
    changed.cut = EvidenceCutId::new("cut-2").unwrap();
    addresses.insert(frame_digest(&changed.encode(DecodeBudget::standard()).unwrap()).unwrap());
    changed = original.clone();
    changed.world = WorldRef::Reality(PublicCutRef::new("public-1").unwrap());
    addresses.insert(frame_digest(&changed.encode(DecodeBudget::standard()).unwrap()).unwrap());
    changed = original.clone();
    changed.body = digest('b');
    addresses.insert(frame_digest(&changed.encode(DecodeBudget::standard()).unwrap()).unwrap());
    changed = original;
    changed.epoch = ExactU128(u64::MAX as u128);
    addresses.insert(frame_digest(&changed.encode(DecodeBudget::standard()).unwrap()).unwrap());
    assert_eq!(addresses.len(), 6);
}

#[test]
fn compensation_requires_a_corrected_effect_and_predecessor() {
    let mut value = frame();
    value.disposition = FrameDisposition::Compensated;
    assert!(value.validate().is_err());
    value.identity = Some(EffectIdentity {
        occurrence: OccurrenceId::new("correction-1").unwrap(),
        effect: DomainEffectKey::new("shipment-1").unwrap(),
        transition: EffectTransitionKey::new("revision-2").unwrap(),
        phase: EffectPhase::Corrected,
        predecessor: Some(EffectTransitionKey::new("revision-1").unwrap()),
    });
    let encoded = value.encode(DecodeBudget::standard()).unwrap();
    assert_eq!(
        JournalFrame::decode(&encoded, DecodeBudget::standard()).unwrap(),
        value
    );
    value.identity.as_mut().unwrap().predecessor = None;
    assert!(value.validate().is_err());
    value.identity.as_mut().unwrap().predecessor =
        Some(EffectTransitionKey::new("revision-2").unwrap());
    assert!(value.validate().is_err());
    value.identity.as_mut().unwrap().predecessor =
        Some(EffectTransitionKey::new("revision-1").unwrap());
    value.identity.as_mut().unwrap().phase = EffectPhase::Fulfilled;
    assert!(value.validate().is_err());
    value.identity.as_mut().unwrap().phase = EffectPhase::Corrected;
    value.disposition = FrameDisposition::Committed;
    assert!(value.validate().is_err());
}

#[test]
fn a_refusal_can_record_an_attempt_with_an_invalid_effect_predecessor() {
    let mut value = frame();
    value.disposition = FrameDisposition::Refused;
    value.identity = Some(EffectIdentity {
        occurrence: OccurrenceId::new("refused-correction").unwrap(),
        effect: DomainEffectKey::new("shipment-1").unwrap(),
        transition: EffectTransitionKey::new("revision-2").unwrap(),
        phase: EffectPhase::Corrected,
        predecessor: None,
    });
    let encoded = value.encode(DecodeBudget::standard()).unwrap();
    assert_eq!(
        JournalFrame::decode(&encoded, DecodeBudget::standard()).unwrap(),
        value
    );
}
