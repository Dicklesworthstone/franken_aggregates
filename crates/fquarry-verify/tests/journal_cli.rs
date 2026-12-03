//! Compiled-binary controls for journal mode with independently assembled
//! synthetic protocol inputs. No producer crate is linked into this test.

use std::fs;
use std::process::{Command, Output};

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::journal_replay::REPLAY_BUDGET;
use fquarry_wire::canonical::to_jcs_bytes;
use serde_json::{Value, json};
use tempfile::TempDir;

fn canonical(value: &Value) -> Vec<u8> {
    to_jcs_bytes(value, REPLAY_BUDGET).unwrap()
}

fn digest(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn frame_bytes(frame: &Value) -> Vec<u8> {
    let body = canonical(frame);
    let mut bytes = [
        b"FQRY".as_slice(),
        &[0, 1],
        &(body.len() as u64).to_be_bytes(),
        &body,
    ]
    .concat();
    let mut crc = 0xffff_ffff_u32;
    for byte in &bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ 0xedb8_8320_u32.wrapping_mul(crc & 1);
        }
    }
    bytes.extend((crc ^ 0xffff_ffff).to_be_bytes());
    bytes
}

struct Inputs {
    directory: TempDir,
    expectation_digest: String,
}

impl Inputs {
    fn new() -> Self {
        Self::with_semantics(r#"{"dry_short_tons":"60","event":"lease:cli","unit":"dry-st"}"#)
    }

    fn with_semantics(semantics: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let context = json!({"cell":"synthetic-company","world":{"Sim":["run:cli","world:cli"]},"cut":"cut:cli"});
        let binding = json!({"build":"a".repeat(64),"interpretation":"b".repeat(64),
            "class":"Exact","target":"synthetic-test-target","synthetic":true});
        let identity = json!({"effect":"shipment:cli","transition":"lease:cli",
            "phase":"Reserved","predecessor":null});
        let identity_bytes = canonical(&identity);
        let fingerprint = digest(
            &[
                b"fquarry.effect-fingerprint.v1\0".as_slice(),
                &(identity_bytes.len() as u64).to_be_bytes(),
                &identity_bytes,
                semantics.as_bytes(),
            ]
            .concat(),
        );
        // Freeze both requests before constructing records. The second request
        // aliases the first committed reservation and must still be present.
        let roster = json!({"schema":"fquarry.journal-roster.v1","context":context,
            "occurrences":[
                {"occurrence":"reserve:cli","fingerprint":fingerprint},
                {"occurrence":"reserve:retry","fingerprint":fingerprint}]});
        let mut previous = json!({"kind":"genesis"});
        let mut original = Value::Null;
        let mut terminal = Value::Null;
        let mut records = Vec::new();
        for (sequence, occurrence) in ["reserve:cli", "reserve:retry"].iter().enumerate() {
            let payload = canonical(&json!({"schema":"fquarry.journal-effect.v1",
                "semantics":semantics,"original":original}));
            let mut occurrence_identity = identity.clone();
            occurrence_identity["occurrence"] = json!(occurrence);
            let frame = frame_bytes(&json!({"schema":"fquarry.journal-frame.v1",
                "cell":context["cell"],"world":context["world"],"cut":context["cut"],
                "epoch":"1","sequence":sequence.to_string(),"previous":previous,
                "body":digest(&payload),"body_bytes":payload.len().to_string(),
                "disposition":"Committed","identity":occurrence_identity}));
            let hash = digest(&frame);
            if sequence == 0 {
                original = json!({"frame":hash,"sequence":"0","disposition":"Committed"});
            }
            records.push(json!({"frame_hex":hex(&frame),"payload_hex":hex(&payload)}));
            previous = json!({"kind":"head","digest":hash});
            terminal = json!({"head":hash,"sequence":sequence.to_string()});
        }
        let bundle = json!({"schema":"fquarry.journal-replay.v1","context":context,
            "binding":binding,"terminal":terminal,"records":records});
        let expectation = json!({"schema":"fquarry.journal-replay-expectation.v1",
            "producer":"synthetic-producer","context":context,"binding":binding,
            "terminal":terminal,"roster":roster,"requested_class":"Exact",
            "replay_target":"synthetic-test-target","chronology":{
                "deadline":"1000","first_disclosure_lower":"900","publication_witness":"synthetic-publication"}});
        let producer = SigningKey::from_bytes(&[1; 32]);
        let witness = SigningKey::from_bytes(&[2; 32]);
        let trust = json!({"schema":"fquarry.trust_root.v1",
            "trust_root_id":"synthetic-cli-trust","verifier_principal":"synthetic-verifier",
            "external_provenance":null,"trusted_principals":[{
                "principal":"synthetic-producer","key_id":"producer-key","algorithm":"ed25519",
                "public_key_hex":hex(&producer.verifying_key().to_bytes())}],
            "trusted_witness_keys":[{"principal":"synthetic-witness","key_id":"witness-key",
                "algorithm":"ed25519","public_key_hex":hex(&witness.verifying_key().to_bytes())}],
            "stages":[]});
        let signed = canonical(&json!({"schema":"fquarry.witness-checkpoint.v1",
            "purpose":"journal_terminal_witness","codec":"rfc8785-jcs-v1","body":{
                "producer":"synthetic-producer","witness":"synthetic-witness",
                "key_id":"witness-key","journal_digest":digest(&canonical(&bundle)),
                "roster_digest":digest(&canonical(&roster)),"terminal":terminal,"intake_upper":"800"}}));
        let domain = b"fquarry.ledger.witness-checkpoint.sig.v1";
        let preimage = [
            &(domain.len() as u64).to_be_bytes(),
            domain.as_slice(),
            &signed,
        ]
        .concat();
        let checkpoint = json!({"schema":"fquarry.witness-checkpoint.v1",
            "producer":"synthetic-producer","witness":"synthetic-witness",
            "journal_digest":digest(&canonical(&bundle)),"roster_digest":digest(&canonical(&roster)),
            "terminal":terminal,"intake_upper":"800","signature":{"algorithm":"ed25519",
                "key_id":"witness-key","signature_hex":hex(&witness.sign(&preimage).to_bytes())}});
        let expectation_bytes = canonical(&expectation);
        fs::write(directory.path().join("expect.json"), &expectation_bytes).unwrap();
        for (name, value) in [
            ("bundle.json", bundle),
            ("trust.json", trust),
            ("checkpoint.json", checkpoint),
        ] {
            fs::write(directory.path().join(name), canonical(&value)).unwrap();
        }
        // Trust custody is part of the input contract, independent of the
        // runner's umask. The dedicated custody test still plants an unsafe mode.
        // The loader also refuses a group-writable parent directory, and
        // `tempfile::tempdir()` takes its mode from the umask too.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700)).unwrap();
            fs::set_permissions(
                directory.path().join("trust.json"),
                fs::Permissions::from_mode(0o600),
            )
            .unwrap();
        }
        Self {
            directory,
            expectation_digest: digest(&expectation_bytes),
        }
    }

    fn path(&self, name: &str) -> String {
        self.directory
            .path()
            .join(name)
            .to_str()
            .unwrap()
            .to_owned()
    }

    fn resources(amount: &str) -> (Self, String) {
        let configuration = json!({
            "schema":"fquarry.reservation-config.v1",
            "cell":"synthetic-company", "world":{"Sim":["run:cli","world:cli"]}, "cut":"cut:cli",
            "scope":{"asset":"stockpile:cli", "support":"support:cli", "interval":{"start":"0","end":"1000"}},
            "resources":{"stock":{"id":"stock","unit":"dry-short-ton","quantum":"1","opening":"100"}},
        });
        let bytes = canonical(&configuration);
        // Pin the exact producer preimage independently of the implementation under test.
        let pin = digest(&[b"fquarry.reservation-config.v1\0".as_slice(), &bytes].concat());
        let semantics = canonical(&json!({
            "schema":"fquarry.reservation-request.v1", "configuration":pin,
            "event":"lease:cli", "at":"100", "operation":{"Reserve":{"amounts":{"stock":amount}}},
        }));
        let inputs = Self::with_semantics(std::str::from_utf8(&semantics).unwrap());
        fs::write(inputs.path("resources.json"), bytes).unwrap();
        (inputs, pin)
    }

    fn resource_args(&self, pin: &str) -> Vec<String> {
        let mut args = self.args(true);
        args.extend([
            "--resources".into(),
            self.path("resources.json"),
            "--resources-digest".into(),
            pin.into(),
        ]);
        args
    }

    fn args(&self, witnessed: bool) -> Vec<String> {
        let mut args = vec![
            "journal".into(),
            "--trust".into(),
            self.path("trust.json"),
            "--expect".into(),
            self.path("expect.json"),
            "--expect-digest".into(),
            self.expectation_digest.clone(),
            "--json".into(),
        ];
        if witnessed {
            args.extend(["--checkpoint".into(), self.path("checkpoint.json")]);
        }
        args.push(self.path("bundle.json"));
        args
    }
}

fn run(args: &[String]) -> (Output, Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_fquarry-verify"))
        .args(args)
        .output()
        .unwrap();
    let envelope = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "non-JSON output: {error}; stdout={}; stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output, envelope)
}

fn assert_refusal(args: &[String], exit: i32, code: &str) {
    let (output, envelope) = run(args);
    assert_eq!(output.status.code(), Some(exit), "{envelope}");
    assert_eq!(envelope["refusal"]["code"], code, "{envelope}");
    assert_eq!(envelope["synthetic"], true);
}

#[test]
fn journal_cli_verifies_pinned_history_with_optional_signed_chronology() {
    let inputs = Inputs::new();
    for (witnessed, disposition, chronology) in [
        (true, "VerifiedWithinScope", "WitnessedBeforeBothBounds"),
        (false, "LocalHistorical", "UnwitnessedTime"),
    ] {
        let (output, envelope) = run(&inputs.args(witnessed));
        assert_eq!(output.status.code(), Some(0), "{envelope}");
        assert_eq!(envelope["verb"], "journal replay");
        assert_eq!(envelope["synthetic"], true);
        assert_eq!(envelope["data"]["replay"]["disposition"], disposition);
        assert_eq!(envelope["data"]["replay"]["chronology"], chronology);
        assert_eq!(envelope["data"]["replay"]["occurrences"], "2");
        assert_eq!(envelope["data"]["replay"]["original_effects"], "1");
        assert_eq!(envelope["data"]["replay"]["aliases"], "1");
        assert_eq!(envelope["data"]["replay"]["appended_frames"], "0");
        assert_eq!(
            envelope["data"]["expectation_digest"],
            inputs.expectation_digest
        );
        assert_eq!(envelope["data"]["gate_status"], "Pending");
        assert_eq!(
            envelope["data"]["provisioning"],
            "CallerSuppliedExternalPinAndVerifierOwnedTrustRoot"
        );
    }
}

#[test]
fn journal_cli_rejects_replaced_expectation_and_missing_or_malformed_inputs() {
    let inputs = Inputs::new();
    let mut wrong_pin = inputs.args(true);
    wrong_pin[6] = "0".repeat(64);
    assert_refusal(&wrong_pin, 8, "FQUARRY-REF-232");

    let mut missing = inputs.args(false);
    *missing.last_mut().unwrap() = inputs.path("not-present.json");
    assert_refusal(&missing, 5, "FQUARRY-REF-235");

    fs::write(inputs.path("bundle.json"), b"{}").unwrap();
    assert_refusal(&inputs.args(false), 8, "FQUARRY-REF-491");
}

#[test]
fn journal_cli_requires_unambiguous_complete_arguments() {
    let inputs = Inputs::new();
    let base = inputs.args(false);
    for suffix in [
        vec!["--json".into()],
        vec!["--expect".into(), inputs.path("expect.json")],
        vec!["--unknown".into()],
        vec![inputs.path("another.json")],
        vec!["--checkpoint".into()],
    ] {
        let mut args = base.clone();
        args.extend(suffix);
        assert_refusal(&args, 2, "FQUARRY-REF-492");
    }
    let mut missing_pin = base.clone();
    missing_pin.drain(5..7);
    assert_refusal(&missing_pin, 2, "FQUARRY-REF-492");
    let mut malformed_pin = base;
    malformed_pin[6] = "A".repeat(64);
    assert_refusal(&malformed_pin, 2, "FQUARRY-REF-492");
}

#[test]
fn journal_cli_bounds_regular_input_bytes_before_decoding() {
    let inputs = Inputs::new();
    let bundle = fs::OpenOptions::new()
        .write(true)
        .open(inputs.path("bundle.json"))
        .unwrap();
    bundle
        .set_len(REPLAY_BUDGET.max_encoded_bytes as u64 + 1)
        .unwrap();
    assert_refusal(&inputs.args(false), 8, "FQUARRY-REF-236");
    let mut directory = inputs.args(false);
    *directory.last_mut().unwrap() = inputs.directory.path().to_str().unwrap().into();
    assert_refusal(&directory, 8, "FQUARRY-REF-236");
}

#[test]
fn journal_cli_independently_reconstructs_resources_without_reapplying_aliases() {
    let (inputs, pin) = Inputs::resources("60");
    let (output, envelope) = run(&inputs.resource_args(&pin));
    assert_eq!(output.status.code(), Some(0), "{envelope}");
    assert_eq!(envelope["data"]["replay"]["aliases"], "1");
    let report = &envelope["data"]["resources"];
    assert_eq!(report["configuration"], pin);
    assert_eq!(report["verification_scope"], "ResourceArithmeticOnly");
    assert_eq!(report["journal_kind"], "PlainReservation");
    assert_eq!(report["balances"]["stock"]["physical"], "100");
    assert_eq!(report["balances"]["stock"]["reserved"], "60");
    assert_eq!(report["balances"]["stock"]["free"], "40");
    assert_eq!(report["open_reservations"], "1");
    for claim in [
        "authority_checked",
        "holds_checked",
        "measured_opening_verified",
    ] {
        assert_eq!(report[claim], false);
    }
    assert_eq!(envelope["data"]["gate_status"], "Pending");
    // Existing history-only callers retain their original output contract.
    let (output, legacy) = run(&inputs.args(false));
    assert_eq!(output.status.code(), Some(0), "{legacy}");
    assert!(legacy["data"].get("resources").is_none());
}

#[test]
fn journal_cli_rejects_unpinned_or_reinterpreted_resource_configuration() {
    let (inputs, pin) = Inputs::resources("60");
    assert_refusal(&inputs.resource_args(&"0".repeat(64)), 8, "FQUARRY-REF-233");
    let mut changed: Value =
        serde_json::from_slice(&fs::read(inputs.path("resources.json")).unwrap()).unwrap();
    changed["resources"]["stock"]["opening"] = json!("200");
    fs::write(inputs.path("resources.json"), canonical(&changed)).unwrap();
    assert_refusal(&inputs.resource_args(&pin), 8, "FQUARRY-REF-233");
    fs::write(inputs.path("resources.json"), b"{}").unwrap();
    assert_refusal(&inputs.resource_args(&pin), 8, "FQUARRY-REF-491");

    for suffix in [
        vec!["--resources".into(), inputs.path("resources.json")],
        vec!["--resources-digest".into(), pin.clone()],
        vec![
            "--resources".into(),
            inputs.path("resources.json"),
            "--resources-digest".into(),
            "A".repeat(64),
        ],
    ] {
        let mut args = inputs.args(false);
        args.extend(suffix);
        assert_refusal(&args, 2, "FQUARRY-REF-492");
    }
    let mut duplicate = inputs.resource_args(&pin);
    duplicate.extend(["--resources".into(), inputs.path("resources.json")]);
    assert_refusal(&duplicate, 2, "FQUARRY-REF-492");
}

#[test]
fn journal_cli_resource_mode_rejects_a_validly_framed_overcommitment() {
    let (inputs, pin) = Inputs::resources("101");
    let (output, history) = run(&inputs.args(true));
    assert_eq!(output.status.code(), Some(0), "{history}");
    assert_refusal(&inputs.resource_args(&pin), 8, "FQUARRY-REF-232");
}

#[cfg(unix)]
#[test]
fn journal_cli_preserves_trust_custody_and_rejects_symlink_input() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let inputs = Inputs::new();
    let alias = inputs.path("alias.json");
    symlink(inputs.path("bundle.json"), &alias).unwrap();
    let mut args = inputs.args(false);
    *args.last_mut().unwrap() = alias;
    assert_refusal(&args, 8, "FQUARRY-REF-236");

    fs::set_permissions(inputs.path("trust.json"), fs::Permissions::from_mode(0o666)).unwrap();
    assert_refusal(&inputs.args(true), 7, "FQUARRY-REF-301");
}

fn authorized_resource_inputs(limit: &str) -> (Inputs, String) {
    let (plain, pin) = Inputs::resources("60");
    let resources = fs::read(plain.path("resources.json")).unwrap();
    let world = json!({"Sim":["run:cli","world:cli"]});
    let terms = |ceiling: &str| {
        json!({
            "permissions":["Reserve","ReadReceipt"],
            "classes":["Dispatch"],"clocks":["Event"],
            "scopes":[{"asset":"stockpile:cli","support":"support:cli"}],
            "purpose":"deliver","validity":{"start":"0","end":"1000"},
            "limits":{"stock":ceiling},
        })
    };
    let semantics = canonical(&json!({
        "schema":"fquarry.authorized-reservation.v1",
        "resource":{"schema":"fquarry.reservation-request.v1","configuration":pin,
            "event":"lease:cli","at":"100","operation":{"Reserve":{"amounts":{"stock":"60"}}}},
        "charter":{"id":"charter:cli","root_mandate":"mandate:cli",
            "accountable":"owner:cli","company":"synthetic-company","world":world,
            "epoch":"1","baseline":"baseline:cli","objective":"objective:cli",
            "escalation":"escalation:cli","terms":terms("80")},
        "path":[{"id":"mandate:cli","charter":"charter:cli","parent":null,
            "issuer":"owner:cli","holder":"operator:cli","workload":"dispatch-work",
            "world":world,"revocation_epoch":"1","terms":terms(limit)}],
        "actor":{"actor":"operator:cli","workload":"dispatch-work","purpose":"deliver",
            "class":"Dispatch","clock":"Event","basis":{"evidence_cut":"cut:cli",
                "read_versions":{"reservation-configuration":pin},"rule_epoch":"1",
                "hold_epoch":"1","plan":null,"receipt":null}},
    }));
    let inputs = Inputs::with_semantics(std::str::from_utf8(&semantics).unwrap());
    fs::write(inputs.path("resources.json"), resources).unwrap();
    (inputs, pin)
}

#[test]
fn journal_cli_reconstructs_recorded_authority_and_keeps_legacy_resource_output() {
    let (inputs, pin) = authorized_resource_inputs("80");
    let names = [
        "bundle.json",
        "expect.json",
        "trust.json",
        "checkpoint.json",
        "resources.json",
    ];
    let before: Vec<_> = names
        .iter()
        .map(|name| fs::read(inputs.path(name)).unwrap())
        .collect();
    let mut args = inputs.resource_args(&pin);
    args.push("--authority-history".into());
    let (output, envelope) = run(&args);
    assert_eq!(output.status.code(), Some(0), "{envelope}");
    assert_eq!(envelope["data"]["gate_status"], "Pending");
    assert_eq!(envelope["data"]["replay"]["aliases"], "1");
    assert_eq!(
        envelope["data"]["resources"]["balances"]["stock"]["reserved"],
        "60"
    );
    let authority = &envelope["data"]["authority"];
    assert_eq!(
        authority["verification_scope"],
        "RecordedGrantStructureAndExposure"
    );
    assert_eq!(authority["resources"], envelope["data"]["resources"]);
    assert_eq!(authority["reservations"], "1");
    let accounts = authority["accounts"].as_array().unwrap();
    assert_eq!(accounts.len(), 2);
    for account in accounts {
        assert_eq!(account["balances"]["stock"]["last_applied_ceiling"], "80");
        assert_eq!(account["balances"]["stock"]["used"], "60");
        assert_eq!(account["balances"]["stock"]["remaining"], "20");
    }
    for claim in [
        "current_authority_checked",
        "grant_authenticity_checked",
        "holds_checked",
        "source_reads_authenticated",
    ] {
        assert_eq!(authority[claim], false);
    }
    let after: Vec<_> = names
        .iter()
        .map(|name| fs::read(inputs.path(name)).unwrap())
        .collect();
    assert_eq!(before, after);
    let (output, legacy) = run(&inputs.resource_args(&pin));
    assert_eq!(output.status.code(), Some(0), "{legacy}");
    assert!(legacy["data"].get("authority").is_none());
    assert_eq!(legacy["data"]["resources"]["authority_checked"], false);
}

#[test]
fn journal_cli_authority_mode_detects_a_grant_overrun_that_physical_resources_allow() {
    let (inputs, pin) = authorized_resource_inputs("40");
    let mut args = inputs.resource_args(&pin);
    let (output, resource_only) = run(&args);
    assert_eq!(output.status.code(), Some(0), "{resource_only}");
    args.push("--authority-history".into());
    assert_refusal(&args, 8, "FQUARRY-REF-232");
}

#[test]
fn journal_cli_authority_mode_requires_resources_and_rejects_a_duplicate_switch() {
    let (inputs, pin) = authorized_resource_inputs("80");
    let mut missing = inputs.args(true);
    missing.push("--authority-history".into());
    assert_refusal(&missing, 2, "FQUARRY-REF-492");
    let mut duplicate = inputs.resource_args(&pin);
    duplicate.extend(["--authority-history".into(), "--authority-history".into()]);
    assert_refusal(&duplicate, 2, "FQUARRY-REF-492");
}
