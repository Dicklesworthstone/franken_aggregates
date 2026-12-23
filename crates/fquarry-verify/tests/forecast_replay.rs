//! A witnessed forecast panel and every way in which it fails (BD-009, GATE-AUTH-04, §33.5).
//!
//! The journals are put together here from the protocol, without the producer's types. The scores of `print:one` are the
//! worked example of §11: a forecast of .90 against a comparator of .50 loses .56 points when the first print is 98, and
//! the revision to 102 would have won it .24.

use std::collections::BTreeMap;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_verify::forecast_replay::{
    ForecastReplayError, ForecastReplayReport, decode_forecast_input, verify_forecast_replay,
};
use fquarry_verify::gates::bundle::PrincipalId;
use fquarry_verify::gates::trust_root::{TRUST_ROOT_SCHEMA_V1, TrustRoot, TrustedPrincipalKey};
use fquarry_verify::journal_replay::{REPLAY_BUDGET, decode_checkpoint, decode_expectation};
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::ExactRatio;
use proptest::prelude::*;
use serde_json::{Value, json};

const WITNESS: [u8; 32] = [2; 32];

fn canonical(value: &Value) -> Vec<u8> {
    to_jcs_bytes(value, REPLAY_BUDGET).unwrap()
}

fn digest(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn ratio(num: i128, den: u128) -> Value {
    json!(ExactRatio::reduced(num, den).unwrap())
}

fn context() -> Value {
    json!({"cell": "synthetic-tape", "world": {"Sim": ["run:tape", "world:tape"]}, "cut": "cut:tape"})
}

fn binding() -> Value {
    json!({"build": "a".repeat(64), "interpretation": "b".repeat(64), "class": "Exact",
        "target": "synthetic-target", "synthetic": true})
}

/// What an author sends in, and what the journal does with it.
#[derive(Clone)]
struct Entry {
    name: String,
    author: String,
    opportunity: String,
    percent: i128,
    claimed_at: i128,
    refused: bool,
}

fn entry(name: &str, author: &str, opportunity: &str, percent: i128) -> Entry {
    Entry {
        name: name.into(),
        author: author.into(),
        opportunity: opportunity.into(),
        percent,
        claimed_at: 50,
        refused: false,
    }
}

/// Two authors and two prints. One forecast arrives twice under different names, and one is refused.
fn entries() -> Vec<Entry> {
    let mut entries = vec![
        entry("entry:one", "author:a", "print:one", 90),
        entry("entry:one-again", "author:a", "print:one", 90),
        entry("entry:two", "author:b", "print:one", 20),
        entry("entry:three", "author:a", "print:two", 75),
        entry("entry:four", "author:b", "print:two", 60),
    ];
    entries[4].refused = true;
    entries
}

/// The journal of these entries as the reporter exports it, and what the witness lists for them.
fn journal(entries: &[Entry]) -> (Value, Vec<Value>) {
    let mut previous = json!({"kind": "genesis"});
    let mut terminal = Value::Null;
    let mut originals = BTreeMap::new();
    let (mut records, mut occurrences) = (Vec::new(), Vec::new());
    for (sequence, entry) in entries.iter().enumerate() {
        let semantics = canonical(&json!({
            "schema": "fquarry.forecast-record.v1",
            "author": entry.author,
            "opportunity": entry.opportunity,
            "probability": ratio(entry.percent, 100),
            "claimed_at": entry.claimed_at.to_string(),
        }));
        let effect = format!("{}/{}", entry.author, entry.opportunity);
        let mut identity = json!({"effect": effect, "transition": format!("{effect}/{}", entry.percent),
            "phase": "Reserved", "predecessor": null});
        let bound = canonical(&identity);
        let length = (bound.len() as u64).to_be_bytes();
        let domain = b"fquarry.effect-fingerprint.v1\0".as_slice();
        let fingerprint = digest(&[domain, &length, &bound, &semantics].concat());
        occurrences.push(json!({"occurrence": entry.name, "fingerprint": fingerprint}));

        let disposition = if entry.refused {
            "Refused"
        } else {
            "Committed"
        };
        let transition = identity["transition"].to_string();
        let payload = canonical(&json!({
            "schema": "fquarry.journal-effect.v1",
            "semantics": String::from_utf8(semantics).unwrap(),
            "original": originals.get(&transition),
        }));
        identity["occurrence"] = json!(entry.name);
        let frame = framed(&json!({
            "schema": "fquarry.journal-frame.v1",
            "cell": context()["cell"], "world": context()["world"], "cut": context()["cut"],
            "epoch": "1", "sequence": sequence.to_string(), "previous": previous,
            "body": digest(&payload), "body_bytes": payload.len().to_string(),
            "disposition": disposition, "identity": identity,
        }));
        let head = digest(&frame);
        if !entry.refused {
            originals.entry(transition).or_insert_with(
                || json!({"frame": head, "sequence": sequence.to_string(), "disposition": disposition}),
            );
        }
        records.push(json!({"frame_hex": hex(&frame), "payload_hex": hex(&payload)}));
        terminal = json!({"head": head, "sequence": sequence.to_string()});
        previous = json!({"kind": "head", "digest": head});
    }
    let bundle = json!({"schema": "fquarry.journal-replay.v1", "context": context(), "binding": binding(),
        "terminal": terminal, "records": records});
    (bundle, occurrences)
}

/// `FQRY`, version 1, the length, the canonical body and its CRC-32.
fn framed(body: &Value) -> Vec<u8> {
    let body = canonical(body);
    let mut bytes = b"FQRY\x00\x01".to_vec();
    bytes.extend((body.len() as u64).to_be_bytes());
    bytes.extend(body);
    let mut crc = !0_u32;
    for byte in &bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 * (crc & 1));
        }
    }
    bytes.extend((!crc).to_be_bytes());
    bytes
}

/// Everything the verifier gets. Each part can be replaced before the check.
struct Case {
    /// The journal that the reporter hands in.
    bundle: Value,
    /// The journal whose end the witness signed, and the entries that it lists.
    witnessed: Value,
    roster: Vec<Value>,
    intake: Option<i128>,
    signer: Option<[u8; 32]>,
    panel: Value,
    archive: Value,
    scorecard: Value,
}

fn opportunity(id: &str, authors: &[&str], baseline: i128) -> Value {
    json!({"id": id, "authors": authors, "unit": "index", "threshold": ratio(100, 1),
        "baseline": ratio(baseline, 100), "deadline": "100"})
}

fn release(opportunity: &str, vintage: u128, value: i128, known_from: i128) -> Value {
    json!({"opportunity": opportunity, "vintage": vintage.to_string(), "unit": "index",
        "value": ratio(value, 1), "known_from": known_from.to_string(), "source": "synthetic-print-log"})
}

fn claim(who: [&str; 2], vintage: u128, value: i128, brier: Value, gain: Value) -> Value {
    json!({"author": who[0], "opportunity": who[1], "vintage": vintage.to_string(), "unit": "index",
        "value": ratio(value, 1), "brier": brier, "gain": gain})
}

impl Case {
    fn of(entries: &[Entry]) -> Self {
        let (bundle, roster) = journal(entries);
        Self {
            witnessed: bundle.clone(),
            bundle,
            roster,
            intake: Some(99),
            signer: Some(WITNESS),
            panel: json!({"schema": "fquarry.forecast-panel.v1", "context": context(), "opportunities": [
                opportunity("print:one", &["author:a", "author:b"], 50),
                opportunity("print:two", &["author:a", "author:b"], 50),
            ]}),
            archive: json!({"schema": "fquarry.release-archive.v1", "releases": [
                release("print:one", 1, 98, 101),
                release("print:one", 2, 102, 400),
                release("print:two", 1, 104, 105),
            ]}),
            scorecard: json!({"schema": "fquarry.forecast-scorecard.v1", "scores": [
                // Nothing above 100: .90² = .81 and .50² - .81 = -.56; .20² = .04 and .25 - .04 = .21.
                claim(["author:a", "print:one"], 1, 98, ratio(81, 100), ratio(-56, 100)),
                claim(["author:b", "print:one"], 1, 98, ratio(4, 100), ratio(21, 100)),
                // 104 is above 100: .25² = .0625 and .25 - .0625 = .1875.
                claim(["author:a", "print:two"], 1, 104, ratio(625, 10_000), ratio(1875, 10_000)),
            ]}),
        }
    }

    fn verify(&self) -> Result<ForecastReplayReport, ForecastReplayError> {
        let roster = json!({"schema": "fquarry.journal-roster.v1", "context": context(), "occurrences": self.roster});
        let expectation = json!({
            "schema": "fquarry.journal-replay-expectation.v1", "producer": "synthetic-producer",
            "context": context(), "binding": binding(), "terminal": self.witnessed["terminal"], "roster": roster,
            "requested_class": "Exact", "replay_target": "synthetic-target", "chronology": null,
        });
        let checkpoint = self.signer.map(|key| {
            let mut body = json!({
                "producer": "synthetic-producer", "witness": "synthetic-witness", "key_id": "witness-key",
                "journal_digest": digest(&canonical(&self.witnessed)), "roster_digest": digest(&canonical(&roster)),
                "terminal": self.witnessed["terminal"], "intake_upper": self.intake.map(|at| at.to_string()),
            });
            let signed = canonical(&json!({"schema": "fquarry.witness-checkpoint.v1",
                "purpose": "journal_terminal_witness", "codec": "rfc8785-jcs-v1", "body": body}));
            let domain = b"fquarry.ledger.witness-checkpoint.sig.v1".as_slice();
            let preimage = [&(domain.len() as u64).to_be_bytes(), domain, &signed].concat();
            let signature = SigningKey::from_bytes(&key).sign(&preimage).to_bytes();
            let whole = body.as_object_mut().unwrap();
            let key_id = whole.remove("key_id");
            whole.insert("schema".into(), json!("fquarry.witness-checkpoint.v1"));
            whole.insert(
                "signature".into(),
                json!({"algorithm": "ed25519", "key_id": key_id, "signature_hex": hex(&signature)}),
            );
            decode_checkpoint(&canonical(&body)).unwrap()
        });
        verify_forecast_replay(
            &canonical(&self.bundle),
            &decode_expectation(&canonical(&expectation)).unwrap(),
            &trust(),
            checkpoint.as_ref(),
            &decode_forecast_input(&canonical(&self.panel)).unwrap(),
            &decode_forecast_input(&canonical(&self.archive)).unwrap(),
            &decode_forecast_input(&canonical(&self.scorecard)).unwrap(),
        )
    }
}

fn trust() -> TrustRoot {
    let key = |principal: &str, key_id: &str, seed: [u8; 32]| TrustedPrincipalKey {
        principal: PrincipalId::new(principal).unwrap(),
        key_id: key_id.into(),
        algorithm: "ed25519".into(),
        public_key_hex: hex(&SigningKey::from_bytes(&seed).verifying_key().to_bytes()),
    };
    TrustRoot {
        schema: TRUST_ROOT_SCHEMA_V1.into(),
        trust_root_id: "synthetic-trust".into(),
        verifier_principal: PrincipalId::new("synthetic-verifier").unwrap(),
        external_provenance: None,
        trusted_principals: vec![key("synthetic-producer", "producer-key", [1; 32])],
        trusted_witness_keys: vec![key("synthetic-witness", "witness-key", WITNESS)],
        stages: Vec::new(),
    }
}

#[test]
fn a_complete_panel_reproduces_the_worked_example() {
    let report = Case::of(&entries()).verify().unwrap();
    let scores: Vec<_> = report
        .scores()
        .iter()
        .map(|s| {
            let who = (s.author.as_str(), s.opportunity.as_str());
            (who, s.occurred, json!(s.brier), json!(s.gain))
        })
        .collect();
    let expected = [
        (
            ("author:a", "print:one"),
            false,
            ratio(81, 100),
            ratio(-14, 25),
        ),
        (
            ("author:b", "print:one"),
            false,
            ratio(1, 25),
            ratio(21, 100),
        ),
        (("author:a", "print:two"), true, ratio(1, 16), ratio(3, 16)),
    ];
    assert_eq!(scores, expected);
    assert_eq!(report.refused(), 1);
    // The repeated forecast is a record of its own and no second forecast.
    assert_eq!(
        (
            report.journal().original_effects(),
            report.journal().aliases()
        ),
        (3, 1)
    );
    let shown = serde_json::to_value(&report).unwrap();
    assert_eq!(shown["outcome"], "VerifiedWithinScope");
    assert_eq!(shown["intake_upper"], "99");
    assert_eq!(shown["scores"][0]["source"], "synthetic-print-log");
}

#[test]
fn an_author_clock_neither_helps_nor_harms() {
    let mut entries = entries();
    for entry in &mut entries {
        entry.claimed_at = 1_000_000;
    }
    assert!(Case::of(&entries).verify().is_ok());
    for entry in &mut entries {
        entry.claimed_at = 1;
    }
    let mut backdated = Case::of(&entries);
    backdated.intake = Some(101);
    assert_eq!(
        backdated.verify().unwrap_err().outcome(),
        Some("UnwitnessedTime")
    );
}

#[test]
fn every_failure_has_its_own_outcome() {
    type Change = fn(&mut Case);
    let terminal: (&str, &str, u8) = ("MissingTrustedTerminal", "FQUARRY-REF-233", 8);
    let time = ("UnwitnessedTime", "FQUARRY-REF-308", 8);
    let source = ("SourceUnavailable", "FQUARRY-REF-309", 4);
    let lineage = ("LineageMismatch", "FQUARRY-REF-232", 8);
    let scope = ("UnverifiableScope", "FQUARRY-REF-233", 8);
    let vintage = ("VintageDiscrepancy", "FQUARRY-REF-222", 8);
    let basis = ("BasisDiscrepancy", "FQUARRY-REF-222", 8);
    let score = ("ScoreDiscrepancy", "FQUARRY-REF-233", 8);
    let cases: [(&str, Change, (&str, &str, u8)); 29] = [
        ("no checkpoint", |case| case.signer = None, terminal),
        (
            "a checkpoint by a stranger",
            |case| case.signer = Some([9; 32]),
            terminal,
        ),
        (
            "a checkpoint by the producer",
            |case| case.signer = Some([1; 32]),
            terminal,
        ),
        (
            "an earlier end is signed",
            |case| case.witnessed = journal(&entries()[..4]).0,
            terminal,
        ),
        (
            "the last record is cut off",
            |case| case.bundle = journal(&entries()[..4]).0,
            scope,
        ),
        (
            "the journal is empty",
            |case| case.bundle = journal(&[]).0,
            scope,
        ),
        (
            "another history of the same length",
            |case| {
                let mut other = entries();
                other[3].percent = 95;
                case.bundle = journal(&other).0;
            },
            lineage,
        ),
        (
            "other bytes under a signed frame",
            |case| {
                let mut other = entries();
                other[0].percent = 10;
                case.bundle["records"][0]["payload_hex"] =
                    journal(&other).0["records"][0]["payload_hex"].clone();
            },
            lineage,
        ),
        (
            "a listed entry that was never journaled",
            |case| {
                let mut kept = entries();
                kept.remove(3);
                case.bundle = journal(&kept).0;
                case.witnessed = case.bundle.clone();
            },
            scope,
        ),
        (
            "an entry that never reached the witness",
            |case| {
                let mut kept = entries();
                kept.remove(3);
                (case.bundle, case.roster) = journal(&kept);
                case.witnessed = case.bundle.clone();
            },
            scope,
        ),
        (
            "an author who owes nothing",
            |case| {
                let mut other = entries();
                other[3].author = "author:c".into();
                (case.bundle, case.roster) = journal(&other);
                case.witnessed = case.bundle.clone();
            },
            lineage,
        ),
        (
            "a second forecast of the same print",
            |case| {
                let mut other = entries();
                other[1].percent = 10;
                (case.bundle, case.roster) = journal(&other);
                case.witnessed = case.bundle.clone();
            },
            lineage,
        ),
        (
            "a print outside the panel",
            |case| {
                let mut other = entries();
                other[3].opportunity = "print:three".into();
                (case.bundle, case.roster) = journal(&other);
                case.witnessed = case.bundle.clone();
            },
            scope,
        ),
        (
            "a panel of another cut",
            |case| case.panel["context"]["cut"] = json!("cut:other"),
            scope,
        ),
        ("no signed time", |case| case.intake = None, time),
        ("at the deadline", |case| case.intake = Some(100), time),
        ("after the deadline", |case| case.intake = Some(101), time),
        (
            "published early",
            |case| case.archive["releases"][0]["known_from"] = json!("98"),
            time,
        ),
        (
            "published at the intake",
            |case| case.archive["releases"][0]["known_from"] = json!("99"),
            time,
        ),
        (
            "only the revision is archived",
            |case| {
                case.archive["releases"].as_array_mut().unwrap().remove(0);
            },
            source,
        ),
        (
            // The revision is above 100, so the author's forecast would win .24 points.
            "scored with the revision",
            |case| {
                case.scorecard["scores"][0] = claim(
                    ["author:a", "print:one"],
                    2,
                    102,
                    ratio(1, 100),
                    ratio(24, 100),
                );
            },
            vintage,
        ),
        (
            "the revision's value as the first",
            |case| case.scorecard["scores"][0]["value"] = ratio(102, 1),
            basis,
        ),
        (
            "a score in another unit",
            |case| case.scorecard["scores"][0]["unit"] = json!("ton"),
            basis,
        ),
        (
            "a release in another unit",
            |case| case.archive["releases"][0]["unit"] = json!("ton"),
            basis,
        ),
        (
            "another score",
            |case| case.scorecard["scores"][0]["brier"] = ratio(80, 100),
            score,
        ),
        (
            "a loss shown as a gain",
            |case| case.scorecard["scores"][0]["gain"] = ratio(56, 100),
            score,
        ),
        (
            "a score for the refused forecast",
            |case| {
                let extra = claim(
                    ["author:b", "print:two"],
                    1,
                    104,
                    ratio(16, 100),
                    ratio(9, 100),
                );
                case.scorecard["scores"].as_array_mut().unwrap().push(extra);
            },
            score,
        ),
        (
            "a score that nobody owes",
            |case| {
                let extra = claim(["author:c", "print:two"], 1, 104, ratio(0, 1), ratio(1, 4));
                case.scorecard["scores"].as_array_mut().unwrap().push(extra);
            },
            score,
        ),
        (
            "a forecast without a score",
            |case| {
                case.scorecard["scores"].as_array_mut().unwrap().remove(0);
            },
            scope,
        ),
    ];
    for (name, change, (outcome, code, exit)) in cases {
        let mut case = Case::of(&entries());
        change(&mut case);
        let error = case.verify().expect_err(name);
        assert_eq!(
            (error.outcome(), error.code(), error.exit_code()),
            (Some(outcome), code, exit),
            "{name}: {error}"
        );
        assert!(
            error
                .to_string()
                .starts_with(&format!("{code}: {outcome}: ")),
            "{error}"
        );
    }
}

#[test]
fn malformed_inputs_are_no_outcome() {
    type Change = fn(&mut Case);
    let cases: [(&str, Change); 6] = [
        ("a chance above 1", |case| {
            case.panel["opportunities"][0]["baseline"] = ratio(3, 2)
        }),
        ("a print twice in the panel", |case| {
            case.panel["opportunities"][1]["id"] = json!("print:one");
        }),
        ("an author twice", |case| {
            case.panel["opportunities"][0]["authors"][1] = json!("author:a");
        }),
        ("an edition 0", |case| {
            case.archive["releases"][1]["vintage"] = json!("0")
        }),
        ("two first releases", |case| {
            case.archive["releases"][1]["vintage"] = json!("1")
        }),
        ("a score twice", |case| {
            let again = case.scorecard["scores"][0].clone();
            case.scorecard["scores"].as_array_mut().unwrap().push(again);
        }),
    ];
    for (name, change) in cases {
        let mut case = Case::of(&entries());
        change(&mut case);
        let error = case.verify().expect_err(name);
        assert_eq!(
            (error.outcome(), error.code()),
            (None, "FQUARRY-REF-491"),
            "{name}"
        );
    }
    // A ratio near the limit of 128 bits is refused, never rounded.
    let mut vast = Case::of(&entries());
    vast.archive["releases"][0]["value"] = ratio(1, u128::MAX);
    vast.scorecard["scores"][0]["value"] = ratio(1, u128::MAX);
    assert_eq!(vast.verify().unwrap_err().code(), "FQUARRY-REF-236");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Criterion (a) and (b) of the bead: 1 to 64 frames, each from an author of its own.
    #[test]
    fn no_record_can_go_missing_or_move(
        forecasts in prop::collection::vec((0..=100i128, any::<bool>()), 1..=64),
        baseline in 0..=100i128,
        above in any::<bool>(),
        at in any::<prop::sample::Index>(),
        with in any::<prop::sample::Index>(),
    ) {
        let entries: Vec<Entry> = forecasts
            .iter()
            .enumerate()
            .map(|(number, (percent, refused))| Entry {
                refused: *refused,
                ..entry(&format!("entry:{number}"), &format!("author:{number}"), "print", *percent)
            })
            .collect();
        let honest = || {
            let mut case = Case::of(&entries);
            let authors: Vec<&str> = entries.iter().map(|entry| entry.author.as_str()).collect();
            case.panel["opportunities"] = json!([opportunity("print", &authors, baseline)]);
            let value = if above { 101 } else { 100 };
            case.archive["releases"] = json!([release("print", 1, value, 101)]);
            // In hundredths, a miss is an integer and its square counts ten-thousandths.
            let miss = |percent: i128| (percent - if above { 100 } else { 0 }).pow(2);
            let scored = entries.iter().filter(|entry| !entry.refused);
            case.scorecard["scores"] = scored
                .map(|entry| {
                    let own = miss(entry.percent);
                    let gain = miss(baseline) - own;
                    let who = [entry.author.as_str(), "print"];
                    claim(who, 1, value, ratio(own, 10_000), ratio(gain, 10_000))
                })
                .collect();
            case
        };
        let report = honest().verify().unwrap();
        prop_assert_eq!(report.scores().len() as u128 + report.refused(), entries.len() as u128);

        let outcome = |case: &Case| case.verify().unwrap_err().outcome();
        let (at, with) = (at.index(entries.len()), with.index(entries.len()));

        // The reporter leaves one record out and links the rest again.
        let mut shorter = entries.clone();
        shorter.remove(at);
        let mut case = honest();
        case.bundle = journal(&shorter).0;
        prop_assert_eq!(outcome(&case), Some("UnverifiableScope"));

        // The same with a witness who signs that end and still lists the entry.
        case.witnessed = case.bundle.clone();
        prop_assert_eq!(outcome(&case), Some("UnverifiableScope"));

        // Nobody but the panel knows of the entry.
        (case.bundle, case.roster) = journal(&shorter);
        prop_assert_eq!(outcome(&case), Some("UnverifiableScope"));

        // The end is cut off.
        let mut case = honest();
        case.bundle = journal(&entries[..at]).0;
        prop_assert_eq!(outcome(&case), Some("UnverifiableScope"));

        // The record is gone and the signed end stays.
        let mut case = honest();
        case.bundle["records"].as_array_mut().unwrap().remove(at);
        prop_assert_eq!(outcome(&case), Some("UnverifiableScope"));

        // Another end of the same length.
        let mut case = honest();
        case.bundle["terminal"]["head"] = json!(digest(b"another end"));
        prop_assert_eq!(outcome(&case), Some("LineageMismatch"));

        // Two records change places.
        if at != with {
            let mut moved = entries.clone();
            moved.swap(at, with);
            let mut case = honest();
            case.bundle = journal(&moved).0;
            prop_assert_eq!(outcome(&case), Some("LineageMismatch"));
        }
    }
}
