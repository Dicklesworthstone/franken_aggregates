#![forbid(unsafe_code)]
//! GATE-FA-01 on the pinned `fa` (BD-016), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `--pins` is the folder that `tests/e2e/lib/build_pin.sh` filled, and `xtask::external_case` describes the other
//! options. Each run starts that program on synthetic books in a folder of its own, after it checked that the program is
//! the registered build of the pin. The inputs are in `gate-fa-01/cases.toml`, and
//! `fquarry_verify::known_answers::fa_pin` judges the answers. The cases:
//! - `kat16-…`: the plan's KAT-AGG-16 table (§39.7);
//! - `neg-off-trunk`: a posting plan for another branch than the trunk;
//! - `kat19-…`: the local roster half of KAT-AGG-19, and that this pin has no command for its native half.

mod pins;

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use fquarry_runtime::intake::ExecutionControl;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::fa_pin::{
    Answer, CloseCell, CloseDisposition, Delivered, Detail, DetailRow, FaIntentEnvelope, Gross,
    Local, MAX_DETAIL_BYTES, Outbox, Population, PostSlot, PostSlotKey, Refusal, Side, SlotState,
    VerifiedFaReceipt, effect_count, evaluate_population,
};
use fquarry_verify::oracles::pin_build::{ConformanceEligibility, require_fa_event};
use fquarry_wire::exact::{ExactI128, ExactU128};
use fquarry_wire::hex::{decode_hex, encode_hex};
use fquarry_wire::{WireDigest, WorldRef};
use pins::{Pins, ended, once, read};
use serde::Deserialize;
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-fa-01/cases.toml";
/// The bridge's own bound on the raw JSON of one detail (§39.7).
const ROUTE_JSON_BYTES: usize = 64 * 1024;
const GRANTS: [&str; 2] = ["read", "post"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    fa_commit: String,
    effective_date: String,
    effective_day: i32,
    fiscal_year: String,
    period: String,
    as_of: String,
    debit_account: String,
    credit_account: String,
    feed: Feed,
    region: Region,
    close: Close,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Feed {
    name: String,
    batch_key: String,
    debit_cents: i64,
    accepted_rows: usize,
    over_bytes: Vec<usize>,
    over_rows: usize,
    padding: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Region {
    value: String,
    cents: i64,
    unregistered: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Close {
    feed: String,
    source_only: String,
    expected: Vec<Child>,
    extra: Child,
    swap: Child,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Child {
    key: String,
    cents: i64,
}

impl Given {
    fn row(&self, number: u64, side: Side, cents: i128) -> DetailRow {
        let mut source_digest = [0; 32];
        source_digest[24..].copy_from_slice(&number.to_be_bytes());
        let account = match side {
            Side::Debit => &self.debit_account,
            Side::Credit => &self.credit_account,
        };
        DetailRow {
            source_digest,
            account: account.clone(),
            side,
            cents,
        }
    }

    /// The feed of KAT-AGG-16: equal debits, and one credit for their sum.
    fn batch(&self, rows: usize) -> Detail {
        let debits = rows as u64 - 1;
        let cents = i128::from(self.feed.debit_cents);
        Detail {
            feed: self.feed.name.clone(),
            batch_key: self.feed.batch_key.clone(),
            effective_day: self.effective_day,
            rows: (1..=debits)
                .map(|number| self.row(number, Side::Debit, cents))
                .chain([self.row(debits + 1, Side::Credit, cents * i128::from(debits))])
                .collect(),
        }
    }

    fn child(&self, child: &Child) -> Detail {
        let cents = child.cents.into();
        Detail {
            feed: self.close.feed.clone(),
            batch_key: child.key.clone(),
            effective_day: self.effective_day,
            rows: vec![
                self.row(1, Side::Debit, cents),
                self.row(2, Side::Credit, cents),
            ],
        }
    }
}

/// The posting of the 111 rows, with each refusal around it.
struct Posted {
    self_review: Answer,
    without_grants: Answer,
    off_trunk: Answer,
    /// The register after those three.
    untouched: Value,
    /// The slot as a restarted process finds it. The answer to its send is lost.
    slot: PostSlot,
    receipt: VerifiedFaReceipt,
    replay: Answer,
    rotated: Answer,
    off_trunk_again: Answer,
    /// The register at the last cut before the send.
    earlier: Value,
    /// The register and the trial balance after all of it.
    register: Value,
    balance: Value,
}

/// What a case adds to its report. `tests/e2e/bd-016.sh` copies these fields into the step log.
#[derive(Default)]
struct Seen {
    bytes: Option<usize>,
    fa_ref: Option<String>,
    effects: Option<usize>,
    receipt: Option<VerifiedFaReceipt>,
    note: Value,
}

struct FaPin {
    pins: Pins,
    given: OnceCell<Given>,
    folder: OnceCell<TempDir>,
    calls: RefCell<Vec<Value>>,
    book: OnceCell<[u8; 16]>,
    posted: OnceCell<Posted>,
    /// The sequence of each batch in the book `close`.
    sequences: OnceCell<BTreeMap<String, u64>>,
}

fn effects(count: usize) -> String {
    format!("{count} effect{}", if count == 1 { "" } else { "s" })
}

fn names(keys: &[String]) -> String {
    if keys.is_empty() {
        "none".into()
    } else {
        keys.join(" ")
    }
}

fn why(refusal: Refusal) -> String {
    refusal.why
}

fn copy_folder(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

impl FaPin {
    fn given(&self) -> Result<&Given, String> {
        once(&self.given, || {
            let text = String::from_utf8(read(&self.pins.tree.join(GIVEN))?)
                .map_err(|e| format!("{GIVEN}: {e}"))?;
            toml::from_str(&text).map_err(|e| format!("{GIVEN}: {e}"))
        })
    }

    fn folder(&self) -> Result<&Path, String> {
        once(&self.folder, || {
            tempfile::tempdir().map_err(|e| e.to_string())
        })
        .map(TempDir::path)
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let path = self.folder()?.join(name);
        std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn copy(&self, from: &str, to: &str) -> Result<(), String> {
        let folder = self.folder()?;
        copy_folder(&folder.join(from), &folder.join(to)).map_err(|e| format!("copy {from}: {e}"))
    }

    /// `fa --book <book> <args> --json`.
    fn fa(&self, book: &str, args: &[&str]) -> Result<Answer, String> {
        let argv: Vec<&str> = ["--book", book]
            .iter()
            .chain(args)
            .chain(&["--json"])
            .copied()
            .collect();
        let failed = |what: String| format!("fa {}: {what}", argv.join(" "));
        let control = ExecutionControl::new(Duration::from_secs(10));
        let (exit, stdout) = self
            .pins
            .start("fa", &argv, self.folder()?, &control)
            .map_err(|error| error.to_string())
            .and_then(ended)
            .map_err(failed)?;
        let last = stdout.trim_ascii_end().rsplit(|&byte| byte == b'\n').next();
        let event = require_fa_event(last.unwrap_or_default()).map_err(|e| failed(e.message))?;
        self.calls.borrow_mut().push(json!({
            "argv": argv,
            "exit": exit,
            "event": event["event"],
            "body_bytes": stdout.len(),
            "body_blake3": blake3_wire_digest(&stdout),
        }));
        Ok(Answer { exit, event })
    }

    /// The same for a call that prepares or reads something and has to succeed.
    fn done(&self, book: &str, args: &[&str]) -> Result<Value, String> {
        let answer = self.fa(book, args)?;
        if answer.exit != 0 {
            let message = &answer.event["data"]["message"];
            return Err(format!("fa {}: {message}", args.join(" ")));
        }
        Ok(answer.event)
    }

    /// The id of `base`, a book with two accounts, one open period and a region. Its copies keep that id.
    fn book(&self) -> Result<&[u8; 16], String> {
        once(&self.book, || {
            let given = self.given()?;
            let record = self.pins.record("fa")?;
            let program = self.pins.program("fa")?;
            let build = self.pins.eligibility("fa", &record, program)?;
            if !matches!(build, ConformanceEligibility::Eligible { .. })
                || record.commit != given.fa_commit
            {
                return Err(format!("fa is not the registered build: {build:?}"));
            }
            let made = self.done("base", &["book", "create", "--name", "Quarry"])?;
            let account = |code: &str, name: &str| json!({"code": code, "name": name, "type": name, "unit": "USD"});
            let chart = json!({"accounts": [
                account(&given.credit_account, "Liability"),
                account(&given.debit_account, "Expense"),
            ]});
            self.write("chart.json", chart.to_string().as_bytes())?;
            let region = &given.region.value;
            for args in [
                &["chart", "import", "chart.json"][..],
                &["period", "create", "--fiscal-year", &given.fiscal_year],
                &["period", "open", &given.period],
                &["dimension", "add", "region", region, "--name", region],
            ] {
                self.done("base", args)?;
            }
            decode_hex(made["data"]["book_id"].as_str().unwrap_or_default())
                .ok()
                .and_then(|id| id.try_into().ok())
                .ok_or_else(|| "fa gave no book id".into())
        })
    }

    /// Store the bytes that this battery's own encoder gives for `detail`. `fa` has to find the same object id.
    fn store(&self, book: &str, detail: &Detail) -> Result<WireDigest, String> {
        let id = self.book()?;
        self.write("detail.bin", &detail.encode(id))?;
        let added = self.done(
            book,
            &[
                "document",
                "add",
                "detail.bin",
                "--kind",
                "Workpaper",
                "--grade",
                "HumanUpload",
            ],
        )?;
        let document = detail.document(id);
        if added["data"]["oid"] != document.as_str() {
            return Err(format!(
                "fa stored {}, not {document}",
                added["data"]["oid"]
            ));
        }
        Ok(document)
    }

    /// The batches of `feed` and every posting on its control account, now or at an earlier cut.
    fn register(&self, book: &str, feed: &str, at: Option<u64>) -> Result<Value, String> {
        let given = self.given()?;
        let cut = at.map(|sequence| sequence.to_string());
        let mut args = vec!["subledger", "reconcile-feed", feed];
        args.extend(["--control", &given.credit_account, "--as-of", &given.as_of]);
        args.extend(cut.iter().flat_map(|cut| ["--as-known-at", cut.as_str()]));
        self.done(book, &args)
    }

    fn balance(&self, book: &str, at: Option<u64>) -> Result<Value, String> {
        let cut = at.map(|sequence| sequence.to_string());
        let mut args = vec!["tb", "--period", &self.given()?.period];
        args.extend(cut.iter().flat_map(|cut| ["--as-known-at", cut.as_str()]));
        self.done(book, &args)
    }

    fn commit(&self, plan: &str, grants: &[&str]) -> Result<Answer, String> {
        let mut args = vec!["commit", "--plan", plan];
        args.extend(grants.iter().flat_map(|grant| ["--grant", grant]));
        self.fa("post", &args)
    }

    fn receipt(
        &self,
        register: &Value,
        document: &WireDigest,
    ) -> Result<Option<VerifiedFaReceipt>, String> {
        let given = self.given()?;
        VerifiedFaReceipt::read(
            register,
            &given.fa_commit,
            &self.pins.program("fa")?.sha256,
            &given.feed.batch_key,
            document,
        )
        .map_err(why)
    }

    fn posted(&self) -> Result<&Posted, String> {
        once(&self.posted, || {
            let given = self.given()?;
            let id = self.book()?;
            let detail = given.batch(given.feed.accepted_rows);
            detail.preflight().map_err(why)?;
            self.copy("base", "post")?;
            let document = self.store("post", &detail)?;
            let self_review = self.fa("post", &["attest", "review", document.as_str()])?;
            let reviewed = ["attest", "review", document.as_str(), "--as", "reviewer"];
            self.done("post", &reviewed)?;
            let source = format!("D:{document}");
            let mut dry_run = vec!["subledger", "feed", "--document", &source, "--key", "k-1"];
            dry_run.extend(["--date", &given.effective_date]);
            dry_run.extend(["--dry-run", "--plan-out", "feed.plan"]);
            self.done("post", &dry_run)?;
            let plan = read(&self.folder()?.join("feed.plan"))?;
            let other = off_trunk(&plan, id, [7; 16])
                .ok_or("the posting plan does not have the pinned layout")?;
            self.write("off-trunk.plan", &other)?;

            let without_grants = self.commit("feed.plan", &[])?;
            let off_trunk = self.commit("off-trunk.plan", &GRANTS)?;
            let untouched = self.register("post", &given.feed.name, None)?;

            let gross = detail.gross().ok_or("the amounts overflow")?;
            let digest = |value: Value| blake3_wire_digest(value.to_string().as_bytes());
            let intent = FaIntentEnvelope {
                schema: "fquarry.fa_intent.v1".into(),
                key: PostSlotKey {
                    book: encode_hex(id),
                    branch: "trunk".into(),
                    owner: "synthetic-operator".into(),
                    site: "synthetic-quarry".into(),
                    family: "reviewed-feed".into(),
                    period: given.period.clone(),
                    generation: ExactU128(1),
                    part: given.feed.batch_key.clone(),
                },
                world: WorldRef::Sim,
                cutoff: given.as_of.clone(),
                policy: digest(json!("one entry for one reviewed batch")),
                source_root: digest(detail.to_json(&given.effective_date)),
                effects: source.clone(),
                gross_fold: digest(json!(gross)),
                intent_body: source.clone(),
            };
            let plan_digest = blake3_wire_digest(&plan);
            let mut outbox = Outbox::default();
            outbox
                .open(intent.clone(), plan_digest.clone(), &GRANTS)
                .map_err(why)?
                .state = SlotState::Sent;
            self.write("outbox.json", json!(outbox).to_string().as_bytes())?;
            // This answer is lost: nothing below reads it.
            self.commit("feed.plan", &GRANTS)?;

            let left = read(&self.folder()?.join("outbox.json"))?;
            let mut outbox: Outbox = serde_json::from_slice(&left).map_err(|e| e.to_string())?;
            let slot = outbox
                .open(intent, plan_digest, &GRANTS)
                .map_err(why)?
                .clone();
            let register = self.register("post", &given.feed.name, None)?;
            let receipt = self
                .receipt(&register, &document)?
                .ok_or("the book does not have the batch")?;
            let grants: Vec<&str> = slot.grants.iter().map(String::as_str).collect();
            let replay = self.commit("feed.plan", &grants)?;
            let rotated = self.commit("feed.plan", &["read", "post", "produce"])?;
            let off_trunk_again = self.commit("off-trunk.plan", &GRANTS)?;
            let before = u64::try_from(receipt.sequence.value()).map_err(|e| e.to_string())? - 1;
            Ok(Posted {
                self_review,
                without_grants,
                off_trunk,
                untouched,
                slot,
                receipt,
                replay,
                rotated,
                off_trunk_again,
                earlier: self.register("post", &given.feed.name, Some(before))?,
                register: self.register("post", &given.feed.name, None)?,
                balance: self.balance("post", None)?,
            })
        })
    }

    /// Post `child` to `book`, reviewed by another principal.
    fn deliver(&self, book: &str, child: &Child) -> Result<(), String> {
        let given = self.given()?;
        let document = self.store(book, &given.child(child))?;
        let review = ["attest", "review", document.as_str(), "--as", "reviewer"];
        self.done(book, &review)?;
        let (source, key) = (format!("D:{document}"), format!("k-{}", child.key));
        let mut feed = vec!["subledger", "feed", "--document", &source, "--key", &key];
        feed.extend(["--date", &given.effective_date]);
        self.done(book, &feed)?;
        Ok(())
    }

    /// Fill `close` with the expected children and then the extra one, and `swap` with the extra one instead of the last
    /// expected one. Returns the sequence of each child in `close`, so that each case reads its own cut.
    fn sequences(&self) -> Result<&BTreeMap<String, u64>, String> {
        once(&self.sequences, || {
            let close = &self.given()?.close;
            self.book()?;
            self.copy("base", "close")?;
            let (last, first) = close.expected.split_last().ok_or("no expected child")?;
            for child in first {
                self.deliver("close", child)?;
            }
            self.copy("close", "swap")?;
            self.deliver("close", last)?;
            self.deliver("close", &close.extra)?;
            self.deliver("swap", &close.swap)?;
            let register = self.register("close", &close.feed, None)?;
            register["data"]["batches"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|batch| {
                    batch["batch_key"]
                        .as_str()
                        .map(str::to_owned)
                        .zip(batch["recorded_at"].as_u64())
                        .ok_or_else(|| format!("a batch without key or sequence: {batch}"))
                })
                .collect()
        })
    }

    fn sequence(&self, child: Option<&Child>) -> Result<u64, String> {
        let sequences = self.sequences()?;
        child
            .and_then(|child| sequences.get(&child.key).copied())
            .ok_or_else(|| "a child is not in the book".into())
    }

    /// Compare `book` at the cut `at` with a close that expects `expected`, while the source system has `source`.
    fn population(
        &self,
        book: &str,
        at: Option<u64>,
        expected: &[Child],
        source: &[&str],
        zero_population: Option<&str>,
    ) -> Result<(Result<Population, Refusal>, Delivered), String> {
        let given = self.given()?;
        let id = self.book()?;
        let register = self.register(book, &given.close.feed, at)?;
        let delivered = Delivered::read(&register, &self.balance(book, at)?).map_err(why)?;
        let total = ExactI128(expected.iter().map(|child| i128::from(child.cents)).sum());
        let close = CloseCell {
            coordinate: format!("{}/trunk/{}", encode_hex(id), given.period),
            source_cut: given.as_of.clone(),
            expected_effects: expected
                .iter()
                .map(|child| (child.key.clone(), given.child(child).document(id)))
                .collect(),
            fold: Gross {
                debits: total,
                credits: total,
            },
            disposition: CloseDisposition::OpenPendingReceipts,
        };
        let source: BTreeSet<String> = source.iter().map(|&key| key.to_owned()).collect();
        let pin = self.pins.record("fa")?.source_pin();
        let population = evaluate_population(pin, &close, &delivered, &source, zero_population);
        Ok((population, delivered))
    }

    fn finding(
        &self,
        refusal: Option<&Refusal>,
        found: String,
        holds: bool,
        seen: Seen,
    ) -> Result<Finding, String> {
        Ok(Finding {
            exit_code: refusal.map_or(0, |refusal| refusal.local.exit().into()),
            refusal_code: refusal.map(|refusal| refusal.local.code().to_owned()),
            found,
            holds,
            report: json!({
                "fa_commit": self.given()?.fa_commit,
                "fa_sha256": self.pins.program("fa")?.sha256,
                "bytes": seen.bytes,
                "fa_ref": seen.fa_ref,
                "effects": seen.effects,
                "receipt": seen.receipt,
                "why": refusal.map(|refusal| &refusal.why),
                "note": seen.note,
                "calls": *self.calls.borrow(),
            }),
        })
    }

    /// `fa` refuses this answer, and `register` shows what the book holds afterwards.
    fn blocked(&self, answer: &Answer, register: &Value, holds: bool) -> Result<Finding, String> {
        let count = effect_count(register).map_err(why)?;
        let fa_ref = answer.fa_ref().unwrap_or("no code").to_owned();
        self.finding(
            answer.refusal(false).as_ref(),
            format!("{fa_ref}, {}", effects(count)),
            holds,
            Seen {
                fa_ref: Some(fa_ref),
                effects: Some(count),
                note: answer.event["data"]["message"].clone(),
                ..Seen::default()
            },
        )
    }

    /// `fa subledger detail` on `input`, and the file that it wrote, if any.
    fn detail(&self, name: &str, input: &str) -> Result<(Answer, Option<Vec<u8>>), String> {
        self.book()?;
        let (json, bin) = (format!("{name}.json"), format!("{name}.bin"));
        self.write(&json, input.as_bytes())?;
        let args = ["subledger", "detail", "--input", &json, "--out", &bin];
        let answer = self.fa("base", &args)?;
        let written = std::fs::read(self.folder()?.join(bin)).ok();
        Ok((answer, written))
    }

    /// The 111 rows: `fa` encodes them as this battery does, and the book has them once with both gross columns.
    fn accepted_rows(&self) -> Result<Finding, String> {
        let given = self.given()?;
        let id = self.book()?;
        let batch = given.batch(given.feed.accepted_rows);
        let input = batch.to_json(&given.effective_date).to_string();
        let (answer, written) = self.detail("accepted", &input)?;
        let posted = self.posted()?;
        let delivered = Delivered::read(&posted.register, &posted.balance).map_err(why)?;
        let gross = delivered.gross;
        let count = effect_count(&posted.register).map_err(why)?;
        self.finding(
            None,
            format!(
                "{} bytes, {} cents each side, {}",
                batch.encoded_len(),
                gross.debits.value(),
                effects(count)
            ),
            answer.exit == 0
                && written == Some(batch.encode(id))
                && batch.preflight() == Ok(batch.encoded_len())
                && batch.gross() == Some(gross)
                && gross.debits == gross.credits
                && delivered.children
                    == BTreeMap::from([(batch.batch_key.clone(), batch.document(id))]),
            Seen {
                bytes: Some(batch.encoded_len()),
                effects: Some(count),
                receipt: Some(posted.receipt.clone()),
                ..Seen::default()
            },
        )
    }

    /// Too many bytes or too many rows: the preflight says what `fa` says, and `fa` writes no file.
    fn refused_rows(&self, rows: usize) -> Result<Finding, String> {
        let given = self.given()?;
        let batch = given.batch(rows);
        let input = batch.to_json(&given.effective_date).to_string();
        let (answer, written) = self.detail(&format!("rows-{rows}"), &input)?;
        let refusal = answer.refusal(false);
        let preflight = batch.preflight().err();
        let found = match answer.fa_ref() {
            Some(fa_ref) => format!("{} bytes, {fa_ref}", batch.encoded_len()),
            None => format!("{rows} rows, no FA-REF"),
        };
        self.finding(
            refusal.as_ref(),
            found,
            written.is_none()
                && preflight.as_ref().map(|local| local.local)
                    == refusal.as_ref().map(|upstream| upstream.local),
            Seen {
                bytes: Some(batch.encoded_len()),
                fa_ref: answer.fa_ref().map(str::to_owned),
                note: json!(preflight.map(|local| local.why)),
                ..Seen::default()
            },
        )
    }

    /// More raw JSON than the limit on canonical bytes, within the bridge's own bound, gives the same detail.
    fn padded(&self) -> Result<Finding, String> {
        let given = self.given()?;
        let batch = given.batch(given.feed.accepted_rows);
        let mut input = batch.to_json(&given.effective_date).to_string();
        input.pop();
        input.push_str(&" ".repeat(given.feed.padding));
        input.push('}');
        let (answer, written) = self.detail("padded", &input)?;
        let same = written.as_ref() == Some(&batch.encode(self.book()?));
        self.finding(
            answer.refusal(false).as_ref(),
            format!(
                "{} bytes, {} detail",
                written.as_ref().map_or(0, Vec::len),
                if same { "same" } else { "another" }
            ),
            (MAX_DETAIL_BYTES + 1..=ROUTE_JSON_BYTES).contains(&input.len()),
            Seen {
                bytes: written.map(|bytes| bytes.len()),
                note: json!({ "raw_json_bytes": input.len() }),
                ..Seen::default()
            },
        )
    }

    /// A field that the pinned format does not have, beside the rows and in a row.
    fn extra_field(&self) -> Result<Finding, String> {
        let given = self.given()?;
        let plain = given
            .batch(given.feed.accepted_rows)
            .to_json(&given.effective_date);
        let (mut beside, mut inside) = (plain.clone(), plain);
        beside["haul_zone"] = json!("north");
        inside["rows"][0]["haul_zone"] = json!("north");
        let (first, no_file) = self.detail("beside", &beside.to_string())?;
        let (second, none_either) = self.detail("inside", &inside.to_string())?;
        let refusal = first.refusal(false);
        self.usage(
            &first,
            no_file.is_none()
                && none_either.is_none()
                && second.fa_ref().is_none()
                && second.refusal(false).map(|other| other.local)
                    == refusal.map(|refusal| refusal.local),
        )
    }

    /// `fa` calls the input wrong before it looks at any book.
    fn usage(&self, answer: &Answer, holds: bool) -> Result<Finding, String> {
        self.finding(
            answer.refusal(false).as_ref(),
            answer.fa_ref().unwrap_or("no FA-REF").to_owned(),
            holds,
            Seen {
                fa_ref: answer.fa_ref().map(str::to_owned),
                note: answer.event["data"]["message"].clone(),
                ..Seen::default()
            },
        )
    }

    /// An ordinary posting with a region, read back by that region.
    fn region(&self) -> Result<Finding, String> {
        let given = self.given()?;
        let (region, cents) = (&given.region.value, given.region.cents);
        self.book()?;
        self.copy("base", "ordinary")?;
        self.write("evidence.txt", b"synthetic evidence\n")?;
        let mut add = vec!["document", "add", "evidence.txt", "--kind", "Workpaper"];
        add.extend(["--grade", "HumanUpload"]);
        let evidence = self.done("ordinary", &add)?;
        let amount = format!("{}.{:02} USD", cents / 100, cents % 100);
        let intent = json!({
            "effective_date": given.effective_date,
            "idempotency_key": "k-region",
            "legs": [
                {"side": "debit", "account": given.debit_account, "amount": amount, "dimensions": {"region": region}},
                {"side": "credit", "account": given.credit_account, "amount": amount},
            ],
        });
        self.write("region.json", intent.to_string().as_bytes())?;
        let oid = evidence["data"]["oid"].as_str().unwrap_or_default();
        self.done(
            "ordinary",
            &["post", "--intent", "region.json", "--evidence", oid],
        )?;
        let by_region = format!("region={region}");
        let balance = self.done(
            "ordinary",
            &["tb", "--period", &given.period, "--dimension", &by_region],
        )?;
        let gross = Delivered::read(
            &json!({"data": {"known_at": balance["data"]["known_at"], "batches": []}}),
            &balance,
        )
        .map_err(why)?
        .gross;
        let rows = balance["data"]["rows"].as_array().map_or(0, Vec::len);
        self.finding(
            None,
            format!(
                "{} {} cents",
                balance["data"]["dimension"]["value"]
                    .as_str()
                    .unwrap_or("no region"),
                gross.debits.value()
            ),
            rows == 1
                && gross.credits.value() == 0
                && balance["data"]["rows"][0]["code"] == given.debit_account.as_str(),
            Seen::default(),
        )
    }

    /// The exact plan under its own grants returns the entry that the lost answer named.
    fn replay(&self) -> Result<Finding, String> {
        let posted = self.posted()?;
        let count = effect_count(&posted.register).map_err(why)?;
        let data = &posted.replay.event["data"];
        let sequence = data["recorded_at"].as_u64().map(|at| ExactU128(at.into()));
        let same = data["already_recorded"] == true
            && data["vid"] == posted.receipt.entry.as_str()
            && data["entry_digest"] == posted.receipt.entry_digest.as_str()
            && sequence == Some(posted.receipt.sequence);
        self.finding(
            posted.replay.refusal(true).as_ref(),
            format!(
                "{} entry and sequence, {}",
                if same { "same" } else { "another" },
                effects(count)
            ),
            posted.slot.state == SlotState::Sent,
            Seen {
                effects: Some(count),
                receipt: Some(posted.receipt.clone()),
                ..Seen::default()
            },
        )
    }

    /// Other grants cannot replay the plan. Their refusal settles nothing, and the book itself then shows the effect.
    fn rotated(&self) -> Result<Finding, String> {
        let posted = self.posted()?;
        let count = effect_count(&posted.register).map_err(why)?;
        let fa_ref = posted.rotated.fa_ref().unwrap_or("no code").to_owned();
        let receipt = self.receipt(&posted.register, &posted.receipt.document)?;
        let unsettled = posted
            .rotated
            .refusal(posted.slot.state == SlotState::Sent)
            .map(|refusal| refusal.local);
        let same = receipt
            .as_ref()
            .is_some_and(|found| found.entry == posted.receipt.entry);
        self.finding(
            None,
            format!("{fa_ref}, receipt for {}", effects(count)),
            same && unsettled == Some(Local::OutcomeUnknown),
            Seen {
                fa_ref: Some(fa_ref),
                effects: Some(count),
                receipt,
                ..Seen::default()
            },
        )
    }

    /// A read at a cut before the send misses the batch, which leaves the slot unknown.
    fn stale_cut(&self) -> Result<Finding, String> {
        let posted = self.posted()?;
        let receipt = self.receipt(&posted.earlier, &posted.receipt.document)?;
        let unknown = Refusal {
            local: Local::OutcomeUnknown,
            why: "no receipt at this cut, and the slot was sent".into(),
        };
        let missed = receipt.is_none();
        self.finding(
            (missed && posted.slot.state == SlotState::Sent).then_some(&unknown),
            if missed { "no receipt" } else { "a receipt" }.into(),
            effect_count(&posted.earlier) == Ok(0),
            Seen {
                effects: Some(effect_count(&posted.earlier).map_err(why)?),
                receipt,
                ..Seen::default()
            },
        )
    }

    /// A plan for another branch: refused before the send with nothing in the book, and refused after it, which says
    /// nothing about the send.
    fn off_trunk(&self) -> Result<Finding, String> {
        let posted = self.posted()?;
        let trunk = |answer: &Answer| {
            !answer.grant_mismatch()
                && answer.event["data"]["message"]
                    .as_str()
                    .is_some_and(|message| message.contains("trunk"))
        };
        let holds = trunk(&posted.off_trunk)
            && trunk(&posted.off_trunk_again)
            && posted.off_trunk_again.refusal(true).map(|r| r.local) == Some(Local::OutcomeUnknown)
            && effect_count(&posted.register) == Ok(1);
        self.blocked(&posted.off_trunk, &posted.untouched, holds)
    }

    /// A control of KAT-AGG-19 whose close expects the registered children.
    fn roster(&self, book: &str, at: Option<u64>) -> Result<Finding, String> {
        let expected = &self.given()?.close.expected;
        let source: Vec<&str> = expected.iter().map(|child| child.key.as_str()).collect();
        let (population, delivered) = self.population(book, at, expected, &source, None)?;
        let population = population.map_err(why)?;
        let gross = delivered.gross;
        self.finding(
            population.refusal().as_ref(),
            format!(
                "{} debits, {} credits, missing {}, unexpected {}",
                gross.debits.value(),
                gross.credits.value(),
                names(&population.missing),
                names(&population.unexpected)
            ),
            population.changed.is_empty() && population.uncovered.is_empty(),
            Seen {
                effects: Some(delivered.children.len()),
                note: json!(population),
                ..Seen::default()
            },
        )
    }

    /// An empty close needs a declaration that nothing happened. With one, the same empty book is equal to it.
    fn empty_roster(&self) -> Result<Finding, String> {
        let before = Some(self.sequence(self.given()?.close.expected.first())? - 1);
        let (refused, delivered) = self.population("close", before, &[], &[], None)?;
        let (declared, _) = self.population("close", before, &[], &[], Some("no shipments"))?;
        self.finding(
            refused.as_ref().err(),
            if refused.is_err() {
                "no declaration"
            } else {
                "accepted"
            }
            .into(),
            delivered.children.is_empty() && declared.is_ok_and(|empty| empty.refusal().is_none()),
            Seen {
                effects: Some(delivered.children.len()),
                ..Seen::default()
            },
        )
    }

    /// The book equals the close, and the close misses a batch of the source system: two verdicts.
    fn source_truth(&self) -> Result<Finding, String> {
        let close = &self.given()?.close;
        let at = Some(self.sequence(close.expected.last())?);
        let mut source: Vec<&str> = close
            .expected
            .iter()
            .map(|child| child.key.as_str())
            .collect();
        source.push(&close.source_only);
        let (population, delivered) =
            self.population("close", at, &close.expected, &source, None)?;
        let population = population.map_err(why)?;
        let refusal = population.refusal();
        self.finding(
            refusal.as_ref(),
            format!(
                "manifest {}, uncovered {}",
                if refusal.is_none() {
                    "equal"
                } else {
                    "differs"
                },
                names(&population.uncovered)
            ),
            true,
            Seen {
                effects: Some(delivered.children.len()),
                note: json!(population),
                ..Seen::default()
            },
        )
    }

    /// The pinned program has no command that verifies FA's own population manifest, so that half has no evidence but
    /// the source of a later commit.
    fn native_half(&self) -> Result<Finding, String> {
        self.book()?;
        let none = "0".repeat(64);
        let answer = self.fa("base", &["subledger", "verify-manifest", &none])?;
        let message = answer.event["data"]["message"].as_str().unwrap_or("");
        let absent = answer.exit == 2
            && answer.fa_ref().is_none()
            && (message.contains("no subcommand")
                || message.contains("unknown external-feed operation"));
        let finding = self.finding(
            None,
            if absent {
                "Ineligible, SourceObserved"
            } else {
                "ApiReachable"
            }
            .into(),
            absent,
            Seen {
                note: json!(message),
                ..Seen::default()
            },
        )?;
        Ok(Finding {
            exit_code: 8,
            ..finding
        })
    }
}

/// The next part of `fa`'s formats: a length of four bytes and that many bytes.
fn part<'a>(data: &'a [u8], at: &mut usize) -> Option<&'a [u8]> {
    let length = data.get(*at..*at + 4)?.try_into().ok()?;
    let start = *at + 4;
    *at = start + usize::try_from(u32::from_le_bytes(length)).ok()?;
    data.get(start..*at)
}

fn framed(bytes: &[u8]) -> Vec<u8> {
    let length = u32::try_from(bytes.len()).expect("a small plan");
    [&length.to_le_bytes()[..], bytes].concat()
}

fn digest_of(domain: &str, parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain.as_bytes());
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

/// `fa`'s entry for `branch` instead of the trunk, and its proposal digest. Layout: version 4, book 16, branch 16, the
/// rest of the body, an empty envelope of 5, proposal digest 32, entry digest 32.
fn entry_on(entry: &[u8], book: &[u8; 16], branch: [u8; 16]) -> Option<(Vec<u8>, [u8; 32])> {
    let (rest, digests) = entry.split_at_checked(entry.len().checked_sub(64)?)?;
    let (body, envelope) = rest.split_at_checked(rest.len().checked_sub(5)?)?;
    let proposal = digest_of("fa:entry-proposal:v1", &[body]);
    let known = body.get(4..20)? == book
        && body.get(20..36)? == [0; 16]
        && envelope == [0; 5]
        && digests[..32] == proposal
        && digests[32..] == digest_of("fa:entry:v1", &[&proposal, envelope]);
    if !known {
        return None;
    }
    let mut body = body.to_vec();
    body[20..36].copy_from_slice(&branch);
    let proposal = digest_of("fa:entry-proposal:v1", &[&body]);
    let digest = digest_of("fa:entry:v1", &[&proposal, envelope]);
    Some(([&body[..], envelope, &proposal, &digest].concat(), proposal))
}

/// The same posting plan for another branch than the trunk, with every digest of the format recomputed. Only the pinned
/// layout is accepted, so that `fa` cannot refuse the result for a broken format. Layout: a header of 17, then the
/// intent, the prepared entry and the certificate, each with its length. The intent is 15 bytes and an entry. The
/// certificate has the book at 17, the branch at 33, the intent digest at 97 and the proposal digest at 129.
fn off_trunk(plan: &[u8], book: &[u8; 16], branch: [u8; 16]) -> Option<Vec<u8>> {
    let mut at = 17;
    let intent = part(plan, &mut at)?;
    let prepared = part(plan, &mut at)?;
    let certificate = part(plan, &mut at)?;
    let mut inner = 15;
    let request = part(intent, &mut inner)?;
    let intent_digest = |intent: &[u8]| digest_of("fa:intent:post-entry:v1", &[&framed(intent)]);
    let known = at == plan.len()
        && inner == intent.len()
        && certificate.get(17..33)? == book
        && certificate.get(33..49)? == [0; 16]
        && certificate.get(97..129)? == intent_digest(intent)
        && certificate.get(129..161)?
            == prepared.get(prepared.len().checked_sub(64)?..)?.get(..32)?;
    if !known {
        return None;
    }
    let (request, _) = entry_on(request, book, branch)?;
    let intent = [&intent[..15], &framed(&request)].concat();
    let (prepared, proposal) = entry_on(prepared, book, branch)?;
    let mut certificate = certificate.to_vec();
    certificate[33..49].copy_from_slice(&branch);
    certificate[97..129].copy_from_slice(&intent_digest(&intent));
    certificate[129..161].copy_from_slice(&proposal);
    Some(
        [
            &plan[..17],
            &framed(&intent),
            &framed(&prepared),
            &framed(&certificate),
        ]
        .concat(),
    )
}

impl Cases for FaPin {
    const MODE: &'static str = "gate-fa-01-m0-v1";

    fn names(&self) -> Vec<String> {
        [
            "kat16-rows-111",
            "kat16-rows-112",
            "kat16-rows-128",
            "kat16-rows-129",
            "kat16-padded-json",
            "kat16-region",
            "kat16-location",
            "kat16-extra-field",
            "kat16-self-review",
            "kat16-missing-grant",
            "kat16-lost-ack-replay",
            "kat16-lost-ack-rotated",
            "kat16-stale-cut",
            "neg-off-trunk",
            "kat19-delivered",
            "kat19-missing-child",
            "kat19-extra-child",
            "kat19-equal-gross-swap",
            "kat19-empty-roster",
            "kat19-source-truth",
            "kat19-native-half",
        ]
        .map(String::from)
        .to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let given = self.given()?;
        match case {
            "kat16-rows-111" => self.accepted_rows(),
            "kat16-rows-112" => self.refused_rows(given.feed.over_bytes[0]),
            "kat16-rows-128" => self.refused_rows(given.feed.over_bytes[1]),
            "kat16-rows-129" => self.refused_rows(given.feed.over_rows),
            "kat16-padded-json" => self.padded(),
            "kat16-region" => self.region(),
            "kat16-location" => {
                self.book()?;
                let kind = given.region.unregistered.as_str();
                let answer = self.fa("base", &["dimension", "add", kind, "Q1", "--name", "Q1"])?;
                self.usage(&answer, true)
            }
            "kat16-extra-field" => self.extra_field(),
            "kat16-self-review" => {
                let posted = self.posted()?;
                self.blocked(&posted.self_review, &posted.untouched, true)
            }
            "kat16-missing-grant" => {
                let posted = self.posted()?;
                let holds = posted.without_grants.grant_mismatch();
                self.blocked(&posted.without_grants, &posted.untouched, holds)
            }
            "kat16-lost-ack-replay" => self.replay(),
            "kat16-lost-ack-rotated" => self.rotated(),
            "kat16-stale-cut" => self.stale_cut(),
            "neg-off-trunk" => self.off_trunk(),
            "kat19-delivered" => {
                self.roster("close", Some(self.sequence(given.close.expected.last())?))
            }
            "kat19-missing-child" => {
                let before_last = given.close.expected.iter().rev().nth(1);
                self.roster("close", Some(self.sequence(before_last)?))
            }
            "kat19-extra-child" => {
                self.roster("close", Some(self.sequence(Some(&given.close.extra))?))
            }
            "kat19-equal-gross-swap" => {
                self.sequences()?;
                self.roster("swap", None)
            }
            "kat19-empty-roster" => self.empty_roster(),
            "kat19-source-truth" => self.source_truth(),
            "kat19-native-half" => self.native_half(),
            other => Err(format!("unknown case `{other}`")),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |mut options: Options| FaPin {
        pins: Pins::new(options.tree, options.own.remove(0).into()),
        given: OnceCell::new(),
        folder: OnceCell::new(),
        calls: RefCell::default(),
        book: OnceCell::new(),
        posted: OnceCell::new(),
        sequences: OnceCell::new(),
    })
}
