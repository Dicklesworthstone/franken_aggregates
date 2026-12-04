//! Independently assembled protocol fixtures; no producer/ledger types or
//! encoder/checker are imported. These are synthetic local controls, not a gate.

use ed25519_dalek::{Signature, Signer, SigningKey};
use fquarry_verify::gates::bundle::{BundleSignature, PrincipalId};
use fquarry_verify::gates::trust_root::{TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey};
use fquarry_verify::journal_replay::{
    ChronologyDisposition, JournalReplayExpectation, REPLAY_BUDGET, ReplayDisposition,
    WitnessCheckpoint, decode_checkpoint, decode_expectation, verify_journal_replay,
};
use fquarry_verify::scores::DeterminismClass;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::PosixNanos;
use serde_json::{Value, json};

fn canonical(value: &impl serde::Serialize) -> Vec<u8> {
    to_jcs_bytes(value, REPLAY_BUDGET).unwrap()
}
fn digest(bytes: &[u8]) -> WireDigest {
    WireDigest::parse_hex(blake3::hash(bytes).to_hex().as_str()).unwrap()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn fingerprint(
    effect: &str,
    transition: &str,
    phase: &str,
    predecessor: Option<&str>,
    semantics: &str,
) -> WireDigest {
    let binding = canonical(
        &json!({"effect":effect,"transition":transition,"phase":phase,"predecessor":predecessor}),
    );
    let bytes = [
        b"fquarry.effect-fingerprint.v1\0".as_slice(),
        &(binding.len() as u64).to_be_bytes(),
        &binding,
        semantics.as_bytes(),
    ]
    .concat();
    digest(&bytes)
}

/// Encode FQRY v1 directly from its protocol. This helper is test-only and never
/// imports the producer codec or verifier decoder.
fn raw_frame(frame: &Value) -> Vec<u8> {
    let json = canonical(frame);
    let mut raw = [
        b"FQRY".as_slice(),
        &[0, 1],
        &(json.len() as u64).to_be_bytes(),
        &json,
    ]
    .concat();
    let mut state = 0xffff_ffff_u32;
    for byte in &raw {
        state ^= u32::from(*byte);
        for _ in 0..8 {
            state = (state >> 1) ^ (0xedb8_8320_u32.wrapping_mul(state & 1));
        }
    }
    raw.extend((state ^ 0xffff_ffff).to_be_bytes());
    raw
}

struct Fixture {
    bundle: Value,
    expectation: JournalReplayExpectation,
    checkpoint: WitnessCheckpoint,
    trust: TrustRoot,
    witness_key: SigningKey,
    frames: Vec<Value>,
    payloads: Vec<Value>,
}

impl Fixture {
    fn new() -> Self {
        let context = json!({"cell":"synthetic-company","world":{"Sim":["run:one","world:one"]},"cut":"cut:one"});
        let binding = json!({"build":"a".repeat(64),"interpretation":"b".repeat(64),
            "class":"Exact","target":"x86_64-unknown-linux-gnu","synthetic":true});
        let reserve = r#"{"dry_short_tons":"60","event":"lease:one","unit":"dry-st"}"#;
        let fulfil = r#"{"dry_short_tons":"60","event":"ticket:one","unit":"dry-st"}"#;
        // Expected roster is fixed from the four requests before constructing
        // the journal. An alias is an opportunity even though it spends no stock.
        let requests = [
            (
                "reserve:one",
                "shipment:one",
                "lease:one",
                "Reserved",
                None,
                reserve,
                "Committed",
            ),
            (
                "reserve:retry",
                "shipment:one",
                "lease:one",
                "Reserved",
                None,
                reserve,
                "Committed",
            ),
            (
                "reserve:denied",
                "shipment:two",
                "lease:two",
                "Reserved",
                None,
                reserve,
                "Refused",
            ),
            (
                "fulfil:one",
                "shipment:one",
                "ticket:one",
                "Fulfilled",
                Some("lease:one"),
                fulfil,
                "Committed",
            ),
        ];
        let roster: Vec<Value> = requests.iter().map(|(occurrence,effect,transition,phase,predecessor,semantics,_)| {
            json!({"occurrence":occurrence,"fingerprint":fingerprint(effect,transition,phase,*predecessor,semantics)})
        }).collect();
        let mut frames = Vec::new();
        let mut payloads = Vec::new();
        let mut records = Vec::new();
        let mut previous = json!({"kind":"genesis"});
        let mut terminal = Value::Null;
        let mut original = Value::Null;
        for (index, (occurrence, effect, transition, phase, predecessor, semantics, disposition)) in
            requests.iter().enumerate()
        {
            let payload = json!({"schema":"fquarry.journal-effect.v1","semantics":semantics,
                "original":if index == 1 { original.clone() } else { Value::Null }});
            let payload_bytes = canonical(&payload);
            let frame = json!({"schema":"fquarry.journal-frame.v1","cell":context["cell"],
                "world":context["world"],"cut":context["cut"],"epoch":"1","sequence":index.to_string(),
                "previous":previous,"body":digest(&payload_bytes),"body_bytes":payload_bytes.len().to_string(),
                "disposition":disposition,"identity":{"occurrence":occurrence,"effect":effect,
                "transition":transition,"phase":phase,"predecessor":predecessor}});
            let bytes = raw_frame(&frame);
            let hash = digest(&bytes);
            if index == 0 {
                original = json!({"frame":hash,"sequence":"0","disposition":"Committed"});
            }
            records.push(json!({"frame_hex":hex(&bytes),"payload_hex":hex(&payload_bytes)}));
            previous = json!({"kind":"head","digest":hash});
            terminal = json!({"head":hash,"sequence":index.to_string()});
            frames.push(frame);
            payloads.push(payload);
        }
        let bundle = json!({"schema":"fquarry.journal-replay.v1","context":context,
            "binding":binding,"terminal":terminal,"records":records});
        let expectation: JournalReplayExpectation = serde_json::from_value(json!({
            "schema":"fquarry.journal-replay-expectation.v1","producer":"synthetic-producer",
            "context":context,"binding":binding,"terminal":terminal,
            "roster":{"schema":"fquarry.journal-roster.v1","context":context,"occurrences":roster},
            "requested_class":"Exact","replay_target":"x86_64-unknown-linux-gnu",
            "chronology":{"deadline":"1000","first_disclosure_lower":"900","publication_witness":"public-release:one"}
        })).unwrap();
        let producer_key = SigningKey::from_bytes(&[1; 32]);
        let witness_key = SigningKey::from_bytes(&[2; 32]);
        let trust = TrustRoot {
            schema: TRUST_ROOT_SCHEMA_V1.into(),
            trust_root_id: "synthetic-trust".into(),
            verifier_principal: PrincipalId::new("synthetic-verifier").unwrap(),
            external_provenance: None,
            trusted_principals: vec![TrustedPrincipalKey {
                principal: PrincipalId::new("synthetic-producer").unwrap(),
                key_id: "producer-key".into(),
                algorithm: "ed25519".into(),
                public_key_hex: hex(&producer_key.verifying_key().to_bytes()),
            }],
            trusted_witness_keys: vec![TrustedPrincipalKey {
                principal: PrincipalId::new("synthetic-witness").unwrap(),
                key_id: "witness-key".into(),
                algorithm: "ed25519".into(),
                public_key_hex: hex(&witness_key.verifying_key().to_bytes()),
            }],
            stages: Vec::new(),
        };
        let checkpoint = WitnessCheckpoint {
            schema: "fquarry.witness-checkpoint.v1".into(),
            producer: expectation.producer.clone(),
            witness: PrincipalId::new("synthetic-witness").unwrap(),
            journal_digest: digest(&canonical(&bundle)),
            roster_digest: digest(&canonical(&expectation.roster)),
            terminal: expectation.terminal.clone(),
            intake_upper: Some(PosixNanos(800)),
            signature: BundleSignature {
                algorithm: "ed25519".into(),
                key_id: "witness-key".into(),
                signature_hex: "00".repeat(64),
            },
        };
        let mut fixture = Self {
            bundle,
            expectation,
            checkpoint,
            trust,
            witness_key,
            frames,
            payloads,
        };
        fixture.sign();
        fixture
    }

    fn sign(&mut self) {
        let key = self.witness_key.clone();
        self.sign_with(&key);
    }

    fn sign_with(&mut self, key: &SigningKey) {
        let checkpoint = &self.checkpoint;
        // Independently encode the documented signed payload, not the method
        // under test, so domain, key-id and time-binding mistakes are detected.
        let body = json!({"producer":checkpoint.producer,"witness":checkpoint.witness,
            "key_id":checkpoint.signature.key_id,"journal_digest":checkpoint.journal_digest,
            "roster_digest":checkpoint.roster_digest,"terminal":checkpoint.terminal,
            "intake_upper":checkpoint.intake_upper});
        let signed = canonical(
            &json!({"schema":checkpoint.schema,"purpose":"journal_terminal_witness",
            "codec":"rfc8785-jcs-v1","body":body}),
        );
        let domain = b"fquarry.ledger.witness-checkpoint.sig.v1";
        let preimage = [
            &(domain.len() as u64).to_be_bytes(),
            domain.as_slice(),
            &signed,
        ]
        .concat();
        let sig = key.sign(&preimage);
        key.verifying_key().verify_strict(&preimage, &sig).unwrap();
        self.checkpoint.signature.signature_hex = hex(&sig.to_bytes());
    }

    fn verify(
        &self,
    ) -> Result<
        fquarry_verify::journal_replay::JournalReplayReport,
        fquarry_verify::journal_replay::JournalReplayError,
    > {
        verify_journal_replay(
            &canonical(&self.bundle),
            &self.expectation,
            &self.trust,
            Some(&self.checkpoint),
        )
    }

    fn replace_last_payload(&mut self, payload: Value) {
        let index = self.frames.len() - 1;
        self.payloads[index] = payload;
        let raw_payload = canonical(&self.payloads[index]);
        self.frames[index]["body"] = json!(digest(&raw_payload));
        self.frames[index]["body_bytes"] = json!(raw_payload.len().to_string());
        let frame_bytes = raw_frame(&self.frames[index]);
        let terminal = json!({"head":digest(&frame_bytes),"sequence":index.to_string()});
        self.bundle["records"][index] =
            json!({"frame_hex":hex(&frame_bytes),"payload_hex":hex(&raw_payload)});
        self.bundle["terminal"] = terminal.clone();
        self.expectation.terminal = serde_json::from_value(terminal).unwrap();
        self.checkpoint.terminal = self.expectation.terminal.clone();
        self.checkpoint.journal_digest = digest(&canonical(&self.bundle));
        self.sign();
    }
}

#[test]
fn complete_witnessed_journal_counts_alias_and_refusal_without_duplicate_effect() {
    let fixture = Fixture::new();
    let before = canonical(&fixture.bundle);
    let report = fixture.verify().unwrap();
    assert_eq!(report.disposition(), ReplayDisposition::VerifiedWithinScope);
    assert_eq!(
        report.chronology(),
        ChronologyDisposition::WitnessedBeforeBothBounds
    );
    assert_eq!(report.original_effects(), 2);
    assert_eq!(report.aliases(), 1);
    assert_eq!(report.terminal(), fixture.expectation.terminal.as_ref());
    assert_eq!(
        serde_json::to_value(report).unwrap()["appended_frames"],
        "0"
    );
    assert_eq!(canonical(&fixture.bundle), before);
}

#[test]
fn missing_witness_retains_local_history_without_prospective_qualification() {
    let fixture = Fixture::new();
    let report = verify_journal_replay(
        &canonical(&fixture.bundle),
        &fixture.expectation,
        &fixture.trust,
        None,
    )
    .unwrap();
    assert_eq!(report.disposition(), ReplayDisposition::LocalHistorical);
    assert_eq!(report.chronology(), ChronologyDisposition::UnwitnessedTime);
    assert_eq!(report.original_effects(), 2);
}

#[test]
fn signed_valid_prefix_does_not_hide_pre_capture_omission_or_missing_alias() {
    let mut fixture = Fixture::new();
    fixture.bundle["records"].as_array_mut().unwrap().pop();
    let truncated = json!({"head":digest(&raw_frame(&fixture.frames[2])),"sequence":"2"});
    fixture.bundle["terminal"] = truncated.clone();
    fixture.checkpoint.terminal = serde_json::from_value(truncated).unwrap();
    fixture.checkpoint.journal_digest = digest(&canonical(&fixture.bundle));
    fixture.sign();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
    let mut fixture = Fixture::new();
    fixture.expectation.roster.occurrences.remove(1);
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
}

#[test]
fn authenticated_payload_change_conflicts_with_frozen_request_fingerprint() {
    let mut fixture = Fixture::new();
    let mut payload = fixture.payloads[3].clone();
    payload["semantics"] = json!(r#"{"dry_short_tons":"65","event":"ticket:one","unit":"dry-st"}"#);
    fixture.replace_last_payload(payload);
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
}

#[test]
fn frame_payload_and_signature_tampering_are_independently_rejected() {
    for field in ["frame_hex", "payload_hex"] {
        let mut fixture = Fixture::new();
        let encoded = fixture.bundle["records"][0][field].as_str().unwrap();
        let mut changed = encoded.as_bytes().to_vec();
        let middle = changed.len() / 2;
        changed[middle] = if changed[middle] == b'0' { b'1' } else { b'0' };
        fixture.bundle["records"][0][field] = json!(String::from_utf8(changed).unwrap());
        assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-232");
    }
    let mut fixture = Fixture::new();
    fixture.checkpoint.signature.signature_hex = "00".repeat(64);
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-232");
}

#[test]
fn independent_terminal_and_roster_pin_cannot_be_replaced_by_reporter() {
    let mut fixture = Fixture::new();
    fixture.expectation.terminal.as_mut().unwrap().head = digest(b"another terminal");
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
    let mut fixture = Fixture::new();
    fixture.checkpoint.roster_digest = digest(b"reporter roster");
    fixture.sign();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
}

#[test]
fn time_bound_equality_and_earlier_actual_publication_refuse() {
    for upper in [900, 1000, 1200] {
        let mut fixture = Fixture::new();
        fixture.checkpoint.intake_upper = Some(PosixNanos(upper));
        fixture.sign();
        assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-308");
    }
    let mut fixture = Fixture::new();
    fixture.expectation.chronology.as_mut().unwrap().deadline = PosixNanos(800);
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-308");
    let mut fixture = Fixture::new();
    fixture
        .expectation
        .chronology
        .as_mut()
        .unwrap()
        .first_disclosure_lower = PosixNanos(750);
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-308");
    let mut fixture = Fixture::new();
    fixture.checkpoint.intake_upper = None;
    fixture.sign();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-308");
}

#[test]
fn backdated_signed_time_and_changed_witness_identity_break_signature() {
    let mut fixture = Fixture::new();
    fixture.checkpoint.intake_upper = Some(PosixNanos(1));
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-232");
    let mut fixture = Fixture::new();
    fixture.checkpoint.witness = fixture.expectation.producer.clone();
    fixture.sign();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-232");
}

#[test]
fn world_build_cut_and_stronger_determinism_are_not_transferred() {
    for field in ["cell", "cut", "world"] {
        let mut fixture = Fixture::new();
        fixture.bundle["context"][field] = if field == "world" {
            json!({"Sim":["another-run","world:one"]})
        } else {
            json!("another-context")
        };
        assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
    }
    let mut fixture = Fixture::new();
    fixture.bundle["binding"]["build"] = json!("c".repeat(64));
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
    let mut fixture = Fixture::new();
    fixture.bundle["binding"]["class"] = json!("DeterministicPerIsa");
    fixture.expectation.binding.class = DeterminismClass::DeterministicPerIsa;
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
    fixture.expectation.requested_class = DeterminismClass::DeterministicPerIsa;
    fixture.expectation.replay_target = "aarch64-apple-darwin".into();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
}

#[test]
fn trust_root_rejects_key_alias_and_unregistered_witness() {
    let mut fixture = Fixture::new();
    fixture.trust.trusted_principals[0].public_key_hex =
        fixture.trust.trusted_witness_keys[0].public_key_hex.clone();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-232");
    let mut fixture = Fixture::new();
    fixture.trust.trusted_witness_keys.clear();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-232");
}

#[test]
fn sim_journal_cannot_shed_synthetic_provenance() {
    let mut fixture = Fixture::new();
    fixture.bundle["binding"]["synthetic"] = json!(false);
    fixture.expectation.binding.synthetic = false;
    fixture.checkpoint.journal_digest = digest(&canonical(&fixture.bundle));
    fixture.sign();
    assert_eq!(fixture.verify().unwrap_err().code(), "FQUARRY-REF-233");
}

#[test]
fn strict_wire_and_fixed_replay_budget_are_enforced() {
    let fixture = Fixture::new();
    assert_eq!(
        decode_expectation(&canonical(&fixture.expectation)).unwrap(),
        fixture.expectation
    );
    assert_eq!(
        decode_checkpoint(&canonical(&fixture.checkpoint)).unwrap(),
        fixture.checkpoint
    );
    let mut malformed = fixture.bundle.clone();
    malformed["terminal"]["sequence"] = json!(3);
    assert_eq!(
        verify_journal_replay(
            &canonical(&malformed),
            &fixture.expectation,
            &fixture.trust,
            None
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-491"
    );
    let too_large = vec![b' '; REPLAY_BUDGET.max_encoded_bytes + 1];
    assert_eq!(
        verify_journal_replay(&too_large, &fixture.expectation, &fixture.trust, None)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-236"
    );
}

#[test]
fn attacker_and_producer_signed_checkpoints_are_rejected_against_valid_trust_root() {
    let attacker_key = SigningKey::from_bytes(&[99; 32]);
    let producer_key = SigningKey::from_bytes(&[1; 32]);

    // Real Ed25519 signature from an unregistered attacker key under the trusted witness's identity.
    let mut attacker_signed = Fixture::new();
    attacker_signed.sign_with(&attacker_key);
    let sig_bytes: [u8; 64] = (0..64)
        .map(|i| {
            u8::from_str_radix(
                &attacker_signed.checkpoint.signature.signature_hex[2 * i..2 * i + 2],
                16,
            )
            .unwrap()
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    attacker_key
        .verifying_key()
        .verify_strict(
            &attacker_signed.checkpoint.signing_preimage().unwrap(),
            &Signature::from_bytes(&sig_bytes),
        )
        .unwrap();
    assert_eq!(
        attacker_signed.verify().unwrap_err().code(),
        "FQUARRY-REF-232"
    );

    // Real Ed25519 signature from the registered producer key claiming the witness identity.
    let mut producer_signed = Fixture::new();
    producer_signed.sign_with(&producer_key);
    assert_eq!(
        producer_signed.verify().unwrap_err().code(),
        "FQUARRY-REF-232"
    );

    // Real Ed25519 signature from an attacker-chosen witness principal and key_id.
    let mut unknown_witness = Fixture::new();
    unknown_witness.checkpoint.witness = PrincipalId::new("attacker-witness").unwrap();
    unknown_witness.checkpoint.signature.key_id = "attacker-key".into();
    unknown_witness.sign_with(&attacker_key);
    assert_eq!(
        unknown_witness.verify().unwrap_err().code(),
        "FQUARRY-REF-232"
    );
}

#[test]
fn unwitnessed_replay_still_validates_trust_root_and_chronology_publication_witness() {
    let mut aliased_trust = Fixture::new();
    aliased_trust.trust.trusted_principals[0].public_key_hex =
        aliased_trust.trust.trusted_witness_keys[0]
            .public_key_hex
            .clone();
    assert_eq!(
        verify_journal_replay(
            &canonical(&aliased_trust.bundle),
            &aliased_trust.expectation,
            &aliased_trust.trust,
            None,
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-232"
    );

    let mut bad_schema_trust = Fixture::new();
    bad_schema_trust.trust.schema = "fquarry.trust_root.corrupt".into();
    assert_eq!(
        verify_journal_replay(
            &canonical(&bad_schema_trust.bundle),
            &bad_schema_trust.expectation,
            &bad_schema_trust.trust,
            None,
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-232"
    );

    for bad_witness in ["", "   ", "pub\nwitness"] {
        let mut fixture = Fixture::new();
        fixture
            .expectation
            .chronology
            .as_mut()
            .unwrap()
            .publication_witness = bad_witness.into();
        assert_eq!(
            verify_journal_replay(
                &canonical(&fixture.bundle),
                &fixture.expectation,
                &fixture.trust,
                None,
            )
            .unwrap_err()
            .code(),
            "FQUARRY-REF-308"
        );
    }
}
