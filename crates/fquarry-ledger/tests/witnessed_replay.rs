//! Read-only byte export from a real persisted synthetic journal (BD-009).

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId,
};
use fquarry_core::kernelctl::DeterminismClass;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalStore};
use fquarry_ledger::witness::{
    CHECKPOINT_SCHEMA, CheckpointSignature, JournalReplayBundle, JournalTerminal, ReplayBinding,
    WitnessCheckpoint,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};

fn hash(input: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(input).to_hex().as_str()).unwrap()
}
fn context() -> JournalContext {
    JournalContext::new(
        "company:synthetic",
        SimRunId::new("run:one").unwrap(),
        SimWorldId::new("world:one").unwrap(),
        EvidenceCutId::new("cut:one").unwrap(),
    )
    .unwrap()
}
fn binding() -> ReplayBinding {
    ReplayBinding {
        build: hash(b"build"),
        interpretation: hash(b"interpretation"),
        class: DeterminismClass::Exact,
        target: "x86_64-unknown-linux-gnu".into(),
        synthetic: true,
    }
}
fn request(occurrence: &str) -> EffectRequest {
    EffectRequest::new(
        EffectIdentity {
            occurrence: OccurrenceId::new(occurrence).unwrap(),
            effect: DomainEffectKey::new("shipment:one").unwrap(),
            transition: EffectTransitionKey::new("lease:one").unwrap(),
            phase: EffectPhase::Reserved,
            predecessor: None,
        },
        br#"{"dry_short_tons":"60","unit":"dry-st"}"#,
        DecodeBudget::standard(),
    )
    .unwrap()
}
fn unhex(encoded: &str) -> Vec<u8> {
    (0..encoded.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&encoded[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn exports_original_bytes_and_alias_without_appending_a_second_effect() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().join("journal");
    let store = JournalStore::open(&root, JournalLimits::default()).unwrap();
    let first = store
        .prepare(
            &context(),
            None,
            1,
            &request("reserve:one"),
            FrameDisposition::Committed,
        )
        .unwrap();
    let alias = store
        .prepare(
            &context(),
            Some(&first.tip),
            1,
            &request("reserve:alias"),
            FrameDisposition::Committed,
        )
        .unwrap();
    let journal = store.verify(&context(), Some(&alias.tip)).unwrap();
    let bundle = JournalReplayBundle::from_verified(&journal, binding()).unwrap();
    assert_eq!(bundle.records.len(), 2);
    assert_eq!(bundle.terminal.as_ref().unwrap().sequence, ExactU128(1));
    assert_eq!(&bundle.terminal.as_ref().unwrap().head, alias.tip.digest());
    let expected_payload = br#"{"original":null,"schema":"fquarry.journal-effect.v1","semantics":"{\"dry_short_tons\":\"60\",\"unit\":\"dry-st\"}"}"#;
    assert_eq!(unhex(&bundle.records[0].payload_hex), expected_payload);
    assert_eq!(
        hash(&unhex(&bundle.records[1].frame_hex)),
        *alias.tip.digest()
    );
    let original: serde_json::Value =
        serde_json::from_slice(&unhex(&bundle.records[1].payload_hex)).unwrap();
    assert_eq!(original["original"]["frame"], first.tip.digest().as_str());
    let reopened = JournalStore::open_existing(&root, JournalLimits::default())
        .unwrap()
        .verify(&context(), Some(&alias.tip))
        .unwrap();
    assert_eq!(reopened.entries().len(), 2);
    assert_eq!(
        reopened
            .entries()
            .iter()
            .filter(|entry| entry.applies_effect())
            .count(),
        1
    );
    assert_eq!(reopened.effect_index().occurrence_count(), 2);
    assert_eq!(
        JournalReplayBundle::from_verified(&reopened, binding())
            .unwrap()
            .digest()
            .unwrap(),
        bundle.digest().unwrap()
    );
}

#[test]
fn genesis_export_remains_an_explicit_empty_selected_prefix() {
    let temporary = tempfile::tempdir().unwrap();
    let store =
        JournalStore::open(temporary.path().join("journal"), JournalLimits::default()).unwrap();
    let journal = store.verify(&context(), None).unwrap();
    let bundle = JournalReplayBundle::from_verified(&journal, binding()).unwrap();
    assert_eq!(bundle.terminal, None);
    assert!(bundle.records.is_empty());
    let decoded: JournalReplayBundle =
        serde_json::from_slice(&bundle.to_canonical_bytes().unwrap()).unwrap();
    assert_eq!(decoded, bundle);
    let mut bad = binding();
    bad.target = " ".into();
    assert!(JournalReplayBundle::from_verified(&journal, bad).is_err());
    let mut nonsynthetic = binding();
    nonsynthetic.synthetic = false;
    assert!(JournalReplayBundle::from_verified(&journal, nonsynthetic).is_err());
}

#[test]
fn witness_preimage_binds_every_context_field_but_excludes_signature_bytes() {
    let checkpoint = WitnessCheckpoint {
        schema: CHECKPOINT_SCHEMA.into(),
        producer: "producer".into(),
        witness: "witness".into(),
        journal_digest: hash(b"journal"),
        roster_digest: hash(b"roster"),
        terminal: Some(JournalTerminal {
            head: hash(b"head"),
            sequence: ExactU128(3),
        }),
        intake_upper: Some(PosixNanos(800)),
        signature: CheckpointSignature {
            algorithm: "ed25519".into(),
            key_id: "key:one".into(),
            signature_hex: "00".repeat(64),
        },
    };
    let original = checkpoint.signing_preimage().unwrap();
    let domain = b"fquarry.ledger.witness-checkpoint.sig.v1";
    assert_eq!(&original[..8], &(domain.len() as u64).to_be_bytes());
    assert_eq!(&original[8..8 + domain.len()], domain);
    let mut changed = checkpoint.clone();
    changed.signature.signature_hex = "11".repeat(64);
    assert_eq!(changed.signing_preimage().unwrap(), original);
    changed.signature.key_id = "key:two".into();
    assert_ne!(changed.signing_preimage().unwrap(), original);
    let mut changed = checkpoint.clone();
    changed.intake_upper = Some(PosixNanos(1));
    assert_ne!(changed.signing_preimage().unwrap(), original);
    let mut changed = checkpoint;
    changed.terminal.as_mut().unwrap().sequence = ExactU128(2);
    assert_ne!(changed.signing_preimage().unwrap(), original);
}
