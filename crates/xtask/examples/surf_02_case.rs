#![forbid(unsafe_code)]
//! GATE-SURF-02 M0 (BD-024.01) on the shipped `fquarry`, for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `--pins` is a folder with that program and its `fquarry.build.json`, which `tests/e2e/bd-024.01.sh` makes, and
//! `xtask::external_case` describes the other options. The commands and their inputs are in `gate-surf-02/cases.toml`.

#[allow(
    dead_code,
    reason = "this gate starts no pinned program of another repository"
)]
mod pins;
mod shipped;

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_wire::canonical::{
    DecodeBudget, SignedJsonPayload, decode_signed_payload_strict, from_strict_json,
};
use fquarry_wire::envelope::decode_envelope_strict;
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{FQUARRY_REF_491, FQUARRY_REF_491_EXIT, WireError};
use pins::{read, sha256};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use shipped::{Shipped, code, replace, suggested};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-surf-02/cases.toml";
const PAYLOAD_SCHEMA: &str = "fquarry.surf02.parity-body.v1";
const PAYLOAD_PURPOSE: &str = "gate-surf-02-signed-byte-parity";
const BUDGET: DecodeBudget = DecodeBudget::standard();

/// `cases.toml` says what each of these is. A field with an underscore is for `derive_stages.py` alone: this program
/// must not know the answers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    inputs: BTreeMap<String, String>,
    before: BTreeMap<String, Command>,
    classes: Vec<Class>,
    intake: Vec<Class>,
    envelopes: Envelopes,
    numbers: Numbers,
    json: Defects,
    recovery: Recovery,
    parity: Parity,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Command {
    route: String,
    #[serde(default)]
    options: Vec<String>,
    input: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Class {
    /// Which class this is an example of. The case reports the exit code of the process.
    exit: i32,
    #[serde(default)]
    after: Vec<String>,
    run: Command,
    change: Option<Change>,
    #[serde(default)]
    damaged: bool,
    #[serde(rename = "says")]
    _says: IgnoredAny,
    next: Option<Vec<String>>,
}

/// An input with one text replaced.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    from: String,
    to: String,
    /// What the refusal has to say.
    #[serde(default)]
    because: String,
    /// Where the answer shows the changed value.
    #[serde(default)]
    at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelopes {
    #[serde(rename = "flags")]
    _flags: IgnoredAny,
    malformed: Vec<Change>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Numbers {
    exact: Vec<Change>,
    refused: Vec<Change>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Defects {
    refused: Vec<Change>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recovery {
    #[serde(rename = "settled")]
    _settled: IgnoredAny,
    wrong_route: Vec<String>,
    substituted_identity: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parity {
    transport: String,
    domain: String,
    public_key: String,
    signature: String,
    altered: Vec<Change>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ParityBody {
    schema: String,
    max_safe_int: ExactU128,
    unsafe_js_int: ExactU128,
    i128_min: ExactI128,
    i128_max: ExactI128,
    u128_max: ExactU128,
    synthetic_timestamp_ns: PosixNanos,
    unit_ratio_u128_max: ExactRatio,
    unicode_nfc: String,
    unicode_nfd: String,
}

impl Change {
    fn apply(&self, text: &str) -> Result<String, String> {
        replace(text, &self.from, &self.to)
    }
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn finding(found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found,
        holds,
        report: json!({ "canonical_bytes_digest": null, "detail": report }),
    }
}

/// A control: how many of its changed inputs were refused as malformed, and for the right reason.
fn refusals(refused: &[bool], report: Value) -> Finding {
    let count = refused.iter().filter(|&&refused| refused).count();
    let all = count == refused.len();
    Finding {
        exit_code: if all {
            i32::from(FQUARRY_REF_491_EXIT)
        } else {
            0
        },
        refusal_code: all.then(|| FQUARRY_REF_491.to_owned()),
        ..finding(format!("{count} of {} refused", refused.len()), all, report)
    }
}

/// The code of the refusal or of the first warning, and the effect where the answer has neither.
fn says(answer: &Value) -> &str {
    code(answer)
        .or_else(|| answer["effect"]["disposition"].as_str())
        .unwrap_or("nothing")
}

struct Surf {
    shipped: Shipped,
    given: Given,
}

impl Surf {
    fn open(mut options: Options) -> Result<Self, String> {
        let dir = PathBuf::from(options.own.remove(0));
        let given = String::from_utf8(read(&options.tree.join(GIVEN))?).map_err(text)?;
        let given = toml::from_str(&given).map_err(|e| format!("{GIVEN}: {e}"))?;
        Ok(Self {
            shipped: Shipped::open(options.tree, dir, &["fquarry"])?,
            given,
        })
    }

    fn run(
        &self,
        command: &Command,
        change: Option<&Change>,
        folder: &Path,
    ) -> Result<Value, String> {
        let mut input = tempfile::Builder::new()
            .suffix(".json")
            .tempfile_in(folder)
            .map_err(text)?;
        if let Some(name) = &command.input {
            let given = self
                .given
                .inputs
                .get(name)
                .ok_or_else(|| format!("no input `{name}`"))?;
            let given = change.map_or(Ok(given.clone()), |change| change.apply(given))?;
            input.write_all(given.as_bytes()).map_err(text)?;
        }
        let mut words: Vec<String> = command.route.split(' ').map(str::to_owned).collect();
        words.extend(fill(&command.options, folder, input.path()));
        words.push("--json".to_owned());
        self.shipped.answer(folder, &words)
    }

    /// `unit explain` on `plain`.
    fn explain(&self, change: Option<&Change>, folder: &Path) -> Result<Value, String> {
        let command = Command {
            route: "unit explain".to_owned(),
            options: vec!["--input".to_owned(), "@".to_owned()],
            input: Some("plain".to_owned()),
        };
        self.run(&command, change, folder)
    }

    fn example(&self, class: &Class, folder: &Path) -> Result<Value, String> {
        for step in &class.after {
            let command = self
                .given
                .before
                .get(step)
                .ok_or_else(|| format!("no step `{step}`"))?;
            let answer = self.run(command, None, folder)?;
            if answer["exit"] != 0 {
                return Err(format!("`{step}` came to {}", says(&answer)));
            }
        }
        if class.damaged {
            self.shipped.damage(folder, &folder.join("cell"))?;
        }
        self.run(&class.run, class.change.as_ref(), folder)
    }

    /// The exit code and the words of each example, which have different exit codes.
    fn examples(&self, classes: &[Class]) -> Result<Finding, String> {
        let root = TempDir::new().map_err(text)?;
        let (mut found, mut holds, mut report) = (Vec::new(), true, Vec::new());
        for class in classes {
            let folder = root.path().join(class.exit.to_string());
            fs::create_dir(&folder).map_err(text)?;
            let answer = self.example(class, &folder)?;
            let next = suggested(&answer);
            if let Some(expected) = &class.next {
                holds &= next == fill(expected, &folder, Path::new(""));
            }
            found.push(format!("{} {}", answer["exit"], says(&answer)));
            report.push(
                json!({ "route": class.run.route, "exit": answer["exit"], "says": says(&answer),
                                "next": next.first() }),
            );
        }
        Ok(finding(found.join(", "), holds, json!(report)))
    }

    /// Changes of the envelope that `plain` gets, each with a part of the reason why no reader may take it.
    fn envelopes(&self, changes: &[Change]) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(text)?;
        let answer = self.explain(None, folder.path())?;
        let answer = serde_json::to_string(&answer).map_err(text)?;
        let (mut refused, mut report) = (Vec::new(), Vec::new());
        for change in changes {
            let read = decode_envelope_strict::<Value>(change.apply(&answer)?.as_bytes(), BUDGET);
            let why = read.err().map(|e: WireError| (e.code, e.message));
            refused.push(why.as_ref().is_some_and(|(code, message)| {
                code == FQUARRY_REF_491 && message.contains(&change.because)
            }));
            report.push(json!({ "to": change.to, "why": why }));
        }
        Ok(refusals(&refused, json!(report)))
    }

    fn flags(&self) -> Result<Finding, String> {
        let changes: Vec<Change> = NoClaimFlags::flag_names()
            .iter()
            .map(|flag| Change {
                from: format!("\"{flag}\":false"),
                to: format!("\"{flag}\":true"),
                because: String::new(),
                at: String::new(),
            })
            .collect();
        self.envelopes(&changes)
    }

    /// Changes of `plain` that the program must refuse, after it took `plain` itself.
    fn requests(&self, changes: &[Change]) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(text)?;
        let sound = self.explain(None, folder.path())?;
        if sound["exit"] != 0 {
            return Err(format!(
                "the unchanged request came to {}",
                sound["refusal"]
            ));
        }
        let (mut refused, mut report) = (Vec::new(), Vec::new());
        for change in changes {
            let answer = self.explain(Some(change), folder.path())?;
            let refusal = &answer["refusal"];
            refused.push(
                answer["exit"] == FQUARRY_REF_491_EXIT
                    && refusal["code"] == FQUARRY_REF_491
                    && refusal["why"]
                        .as_str()
                        .is_some_and(|why| why.contains(&change.because)),
            );
            report.push(json!({ "to": change.to, "exit": answer["exit"], "why": refusal["why"] }));
        }
        Ok(refusals(&refused, json!(report)))
    }

    fn round_trips(&self) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(text)?;
        let mut found = Vec::new();
        for change in &self.given.numbers.exact {
            let answer = self.explain(Some(change), folder.path())?;
            let number = answer["data"].pointer(&change.at).unwrap_or(&Value::Null);
            found.push(match (number, &number["num"], &number["den"]) {
                (Value::String(number), ..) => number.clone(),
                (_, Value::String(num), Value::String(den)) => format!("{num}/{den}"),
                _ => format!("{} {}", answer["exit"], says(&answer)),
            });
        }
        Ok(finding(found.join(", "), true, json!(found)))
    }

    fn parity(&self) -> Result<Finding, String> {
        let given = &self.given.parity;
        let read = |transport: &str| {
            decode_signed_payload_strict::<ParityBody>(
                transport.as_bytes(),
                PAYLOAD_SCHEMA,
                PAYLOAD_PURPOSE,
                BUDGET,
            )
        };
        let key = HexBytes::<32>::parse(&given.public_key).map_err(|e| e.message)?;
        let key = VerifyingKey::from_bytes(&key.0).map_err(text)?;
        let signature = HexBytes::<64>::parse(&given.signature).map_err(|e| e.message)?;
        let signature = Signature::from_bytes(&signature.0);
        let signed = |payload: &SignedJsonPayload<ParityBody>| {
            let bytes = payload
                .signing_preimage(&given.domain, BUDGET)
                .map_err(|e| e.message)?;
            let valid = key.verify_strict(&bytes, &signature).is_ok();
            Ok::<_, String>((bytes, valid))
        };

        let (payload, transport_bytes) = read(&given.transport).map_err(|e| e.message)?;
        // From the decoded numbers and texts, so that a value which the codec changed gives other bytes.
        let canonical = payload.canonical_jcs_bytes(BUDGET).map_err(|e| e.message)?;
        let (signed_bytes, valid) = signed(&payload)?;
        let mut holds = valid
            && transport_bytes == canonical
            && payload.body.unicode_nfc != payload.body.unicode_nfd;
        let mut report = Vec::new();
        for change in &given.altered {
            let altered = change.apply(&given.transport)?;
            let (payload, _) =
                from_strict_json::<SignedJsonPayload<ParityBody>>(altered.as_bytes(), BUDGET)
                    .map_err(|e| e.message)?;
            let (_, valid) = signed(&payload)?;
            let same_header = (payload.schema.as_str(), payload.purpose.as_str())
                == (PAYLOAD_SCHEMA, PAYLOAD_PURPOSE);
            let taken = read(&altered).is_ok();
            holds &= !valid && taken == same_header;
            report.push(json!({ "to": change.to, "signature": valid, "header": taken }));
        }
        let canonical = sha256(&canonical)?;
        let found = format!(
            "canonical bytes {canonical}, signed bytes {}",
            sha256(&signed_bytes)?
        );
        Ok(Finding {
            report: json!({ "canonical_bytes_digest": canonical.as_str(), "detail": report }),
            ..finding(found, holds, Value::Null)
        })
    }

    /// Lose the acknowledgement of a reservation, then ask what became of it: with the command that the answer
    /// suggests, or with `other`. Only the owning route's word on the original occurrence settles it.
    fn recover(&self, other: Option<&[String]>) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(text)?;
        let lost = self
            .given
            .classes
            .iter()
            .find(|class| class.exit == 9)
            .ok_or("no class for a lost acknowledgement")?;
        let request = lost
            .run
            .input
            .as_ref()
            .and_then(|name| self.given.inputs.get(name))
            .ok_or("the lost request has no input")?;
        let request: Value = serde_json::from_str(request).map_err(text)?;
        let original = &request["identity"]["occurrence"];
        let answer = self.example(lost, folder.path())?;
        let words = other.map_or_else(
            || suggested(&answer),
            |words| fill(words, folder.path(), Path::new("")),
        );
        let told = self.shipped.answer(folder.path(), &words)?;
        let settles = told["exit"] == 0
            && told["verb"] == "action status"
            && told["data"]["identity"]["occurrence"] == *original;
        let original = original.as_str().unwrap_or_default();
        let found = match told["data"]["status"].as_str() {
            Some(status) if settles => format!("{original} is {status}"),
            _ => format!("{original} is not settled"),
        };
        let report = json!({ "asked": words.first(), "verb": told["verb"], "status": told["data"]["status"],
                             "identity": told["data"]["identity"] });
        Ok(finding(found, answer["exit"] == lost.exit, report))
    }
}

/// Words of `cases.toml`, with the paths of this run.
fn fill(words: &[String], folder: &Path, input: &Path) -> Vec<String> {
    let words = words.iter().map(String::as_str);
    shipped::fill(words, &folder.join("cell"), input)
}

struct Gate(Result<Surf, String>);

impl Cases for Gate {
    const MODE: &'static str = "gate-surf-02-m0-v1";

    fn names(&self) -> Vec<String> {
        [
            "exit-classes",
            "intake-exits",
            "flag-mutations",
            "malformed",
            "round-trips",
            "decoder-negatives",
            "strict-json",
            "parity-rust",
            "exit9-recovery",
            "wrong-route",
            "substituted-identity",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let surf = self.0.as_ref().map_err(String::clone)?;
        let given = &surf.given;
        match case {
            "exit-classes" => surf.examples(&given.classes),
            "intake-exits" => surf.examples(&given.intake),
            "flag-mutations" => surf.flags(),
            "malformed" => surf.envelopes(&given.envelopes.malformed),
            "round-trips" => surf.round_trips(),
            "decoder-negatives" => surf.requests(&given.numbers.refused),
            "strict-json" => surf.requests(&given.json.refused),
            "parity-rust" => surf.parity(),
            "exit9-recovery" => surf.recover(None),
            "wrong-route" => surf.recover(Some(&given.recovery.wrong_route)),
            "substituted-identity" => surf.recover(Some(&given.recovery.substituted_identity)),
            other => Err(format!("unknown case `{other}`")),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |options| Gate(Surf::open(options)))
}
