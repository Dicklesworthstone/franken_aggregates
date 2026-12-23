//! What a bridge to `fa` at its pin has to get right (BD-016, GATE-FA-01, §39.4–39.7): the bytes and limits of a reviewed
//! detail, the local refusal for each answer, the posting slot across a restart, the receipt read back from the book, and
//! the roster half of KAT-AGG-19.
//!
//! `crates/xtask/examples/fa_pin_case.rs` runs the pinned `fa` and judges its answers with this module. The types that
//! carry a plan name are this crate's own mirrors: nothing here comes from `fquarry-wire::fa_intent` or from the bridge
//! in `fquarry-runtime`, so an error there cannot hide itself here.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::{ExactI128, ExactU128};
use fquarry_wire::hex::encode_hex;
use fquarry_wire::{WireDigest, WorldRef};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::gates::bundle::VERIFY_BUDGET;
use crate::gates::verdict::{GateVerdict, VerifyFailure};
use crate::known_answers::blake3_wire_digest;
use crate::plan_evidence::{SourcePin, is_valid_full_commit_hex};

/// `fa`'s limits for one reviewed detail (`crates/fa-journal/src/external_subledger.rs:38–40@455fd0fd`).
pub const MAX_ROWS: usize = 128;
pub const MAX_LEGS: usize = 32;
pub const MAX_DETAIL_BYTES: usize = 8_192;

const DETAIL_FORMAT: &[u8] = b"fa:external-subledger-detail:v1";
/// `fa`'s document kind for such a detail.
const DETAIL_KIND: u8 = 21;
/// A row without dimensions: source digest 32, account 16, side 1, unit 4, amount 16, dimension count 4.
const ROW_BYTES: usize = 73;

/// The bridge's own refusals (§39.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Local {
    CallerInput,
    LawOrCap,
    Unavailable,
    Foundation,
    Conflict,
    Blocked,
    CheckFailed,
    OutcomeUnknown,
}

impl Local {
    pub const fn code(self) -> &'static str {
        match self {
            Self::CallerInput => "FQUARRY-REF-501",
            Self::LawOrCap => "FQUARRY-REF-502",
            Self::Unavailable => "FQUARRY-REF-503",
            Self::Foundation => "FQUARRY-REF-504",
            Self::Conflict => "FQUARRY-REF-505",
            Self::Blocked => "FQUARRY-REF-506",
            Self::CheckFailed => "FQUARRY-REF-507",
            Self::OutcomeUnknown => "FQUARRY-REF-508",
        }
    }

    pub const fn exit(self) -> u8 {
        match self {
            Self::CallerInput => 2,
            Self::LawOrCap => 3,
            Self::Unavailable => 4,
            Self::Foundation => 5,
            Self::Conflict => 6,
            Self::Blocked => 7,
            Self::CheckFailed => 8,
            Self::OutcomeUnknown => 9,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub local: Local,
    pub why: String,
}

impl Refusal {
    fn new(local: Local, why: impl Into<String>) -> Self {
        Self {
            local,
            why: why.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Debit,
    Credit,
}

/// Both gross columns in US cents. They stay apart: a net hides an equal error on both sides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gross {
    pub debits: ExactI128,
    pub credits: ExactI128,
}

/// One row of a reviewed detail, in whole US cents and without dimensions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailRow {
    pub source_digest: [u8; 32],
    pub account: String,
    pub side: Side,
    pub cents: i128,
}

/// A reviewed detail: the complete rows of one source batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    pub feed: String,
    pub batch_key: String,
    /// Days since 1970-01-01.
    pub effective_day: i32,
    pub rows: Vec<DetailRow>,
}

impl Detail {
    pub fn encoded_len(&self) -> usize {
        let text = |text: &str| 4 + text.len();
        DETAIL_FORMAT.len()
            + 16
            + text(&self.feed)
            + text(&self.batch_key)
            + 4
            + 4
            + ROW_BYTES * self.rows.len()
    }

    /// The canonical bytes that `fa` stores and reviews. `book` is the book id.
    pub fn encode(&self, book: &[u8; 16]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.encoded_len());
        out.extend(DETAIL_FORMAT);
        out.extend(book);
        out.extend(length_prefixed(self.feed.as_bytes()));
        out.extend(length_prefixed(self.batch_key.as_bytes()));
        out.extend(self.effective_day.to_le_bytes());
        out.extend(length(self.rows.len()));
        for row in &self.rows {
            out.extend(row.source_digest);
            out.extend(account_id(book, &row.account));
            out.push(match row.side {
                Side::Debit => 0,
                Side::Credit => 1,
            });
            out.extend(0_u32.to_le_bytes()); // USD
            out.extend(row.cents.to_le_bytes());
            out.extend(0_u32.to_le_bytes()); // no dimensions
        }
        out
    }

    /// The gross columns, or none if a sum leaves the exact range.
    pub fn gross(&self) -> Option<Gross> {
        let sum = |side: Side| {
            self.rows
                .iter()
                .filter(|row| row.side == side)
                .try_fold(0_i128, |sum, row| sum.checked_add(row.cents))
                .map(ExactI128)
        };
        Some(Gross {
            debits: sum(Side::Debit)?,
            credits: sum(Side::Credit)?,
        })
    }

    /// Check a detail before any call of `fa` (§39.7) and return its size.
    pub fn preflight(&self) -> Result<usize, Refusal> {
        let rows = self.rows.len();
        if !(1..=MAX_ROWS).contains(&rows) {
            let why = format!("{rows} rows; a detail has 1 to {MAX_ROWS}");
            return Err(Refusal::new(Local::CallerInput, why));
        }
        let ordered = self
            .rows
            .windows(2)
            .all(|pair| pair[0].source_digest < pair[1].source_digest);
        let law = |why: String| Err(Refusal::new(Local::LawOrCap, why));
        if !ordered
            || self
                .rows
                .iter()
                .any(|row| row.cents <= 0 || row.source_digest == [0; 32])
        {
            return law(
                "each row needs a positive amount and a source digest above the last one".into(),
            );
        }
        match self.gross() {
            Some(gross) if gross.debits == gross.credits => {}
            gross => return law(format!("the rows do not balance: {gross:?}")),
        }
        let legs: BTreeSet<_> = self
            .rows
            .iter()
            .map(|row| (&row.account, row.side))
            .collect();
        if legs.len() > MAX_LEGS {
            return law(format!(
                "{} summary legs; the limit is {MAX_LEGS}",
                legs.len()
            ));
        }
        let bytes = self.encoded_len();
        if bytes > MAX_DETAIL_BYTES {
            return law(format!(
                "{bytes} canonical bytes; the limit is {MAX_DETAIL_BYTES}"
            ));
        }
        Ok(bytes)
    }

    /// The JSON that `fa subledger detail --input` reads. `effective_date` is `effective_day` as a date.
    pub fn to_json(&self, effective_date: &str) -> Value {
        let rows: Vec<Value> = self
            .rows
            .iter()
            .map(|row| {
                json!({
                    "source_digest": encode_hex(&row.source_digest),
                    "account": row.account,
                    "side": match row.side { Side::Debit => "debit", Side::Credit => "credit" },
                    "amount": format!("{}.{:02} USD", row.cents / 100, row.cents % 100),
                })
            })
            .collect();
        json!({
            "feed": self.feed,
            "batch_key": self.batch_key,
            "effective_date": effective_date,
            "rows": rows,
        })
    }

    /// The object id under which `fa` stores this detail. It covers the book and every byte of the detail.
    pub fn document(&self, book: &[u8; 16]) -> WireDigest {
        document_id(book, &commitment(DETAIL_KIND, &self.encode(book)))
    }
}

fn length(len: usize) -> [u8; 4] {
    u32::try_from(len).expect("under 4 GiB").to_le_bytes()
}

fn length_prefixed(bytes: &[u8]) -> Vec<u8> {
    [&length(bytes.len())[..], bytes].concat()
}

fn blake3_of(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}

/// `fa`'s id of an account of `book`.
fn account_id(book: &[u8; 16], code: &str) -> [u8; 16] {
    let digest = blake3_of(&[
        b"fa:vid:account:v1",
        &length_prefixed(book),
        &length_prefixed(code.as_bytes()),
    ]);
    let mut id = [0; 16];
    id.copy_from_slice(&digest[..16]);
    id
}

/// `fa`'s commitment to a nonempty document: a tree over blocks of 4,096 bytes whose last odd node moves up unchanged.
fn commitment(kind: u8, bytes: &[u8]) -> [u8; 32] {
    let size = (bytes.len() as u64).to_le_bytes();
    let mut level: Vec<[u8; 32]> = bytes
        .chunks(4_096)
        .zip(0_u64..)
        .map(|(block, index)| {
            let len = (block.len() as u64).to_le_bytes();
            blake3_of(&[b"fa:doc:leaf:v1", &index.to_le_bytes(), &len, block])
        })
        .collect();
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| match pair {
                [left, right] => blake3_of(&[b"fa:doc:node:v1", left, right]),
                rest => rest[0],
            })
            .collect();
    }
    blake3_of(&[b"fa:doc:v1", &[kind], &size, &level[0]])
}

/// `fa`'s object id of a document of `book`.
fn document_id(book: &[u8; 16], commitment: &[u8; 32]) -> WireDigest {
    let id = blake3_of(&[
        b"fa:oid:document:v1",
        &length_prefixed(book),
        &length_prefixed(commitment),
    ]);
    WireDigest::parse_hex(&encode_hex(&id)).expect("32 bytes")
}

/// What one call of `fa --json` answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub exit: i32,
    pub event: Value,
}

impl Answer {
    pub fn fa_ref(&self) -> Option<&str> {
        self.event["data"]["refusal_id"].as_str()
    }

    /// `fa` compared the plan with a fresh one, and only the capability differs.
    pub fn grant_mismatch(&self) -> bool {
        self.event["data"]["detail"]["changed"] == json!(["capability"])
    }

    /// The local refusal (§39.6), or none for exit 0. After a possible send every refusal leaves the outcome unknown.
    /// Each code of `fa` counts only with its own exit, and only those that the battery registers are known.
    pub fn refusal(&self, possibly_sent: bool) -> Option<Refusal> {
        if self.exit == 0 {
            return None;
        }
        let local = match (self.exit, self.fa_ref()) {
            _ if possibly_sent => Local::OutcomeUnknown,
            (2, None) => Local::CallerInput,
            (3, Some("FA-REF-192")) => Local::LawOrCap,
            (4, _) => Local::Unavailable,
            (5, _) => Local::Foundation,
            (6, Some("FA-REF-034")) if self.grant_mismatch() => Local::Blocked,
            (6, Some("FA-REF-034")) => Local::Conflict,
            (7, Some("FA-REF-111")) => Local::Blocked,
            (9, _) => Local::OutcomeUnknown,
            _ => Local::CheckFailed,
        };
        let why = format!(
            "fa exit {} {}: {}",
            self.exit,
            self.fa_ref().unwrap_or("without a code"),
            self.event["data"]["message"].as_str().unwrap_or("")
        );
        Some(Refusal::new(local, why))
    }
}

/// Mirror of the plan's `PostSlotKey` (§39.4). A key names a place in the books and nothing about an attempt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostSlotKey {
    pub book: String,
    pub branch: String,
    pub owner: String,
    pub site: String,
    pub family: String,
    pub period: String,
    pub generation: ExactU128,
    pub part: String,
}

/// Mirror of the plan's `FaIntentEnvelope` (§39.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaIntentEnvelope {
    pub schema: String,
    pub key: PostSlotKey,
    pub world: WorldRef,
    pub cutoff: String,
    pub policy: WireDigest,
    pub source_root: WireDigest,
    pub effects: String,
    pub gross_fold: WireDigest,
    pub intent_body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotState {
    Planned,
    /// Written before the plan goes to `fa`. From here on, only a receipt settles the outcome.
    Sent,
    Committed(Box<VerifiedFaReceipt>),
}

/// A posting slot with the exact plan and grants of its send.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostSlot {
    pub intent: FaIntentEnvelope,
    pub plan: WireDigest,
    pub grants: Vec<String>,
    pub state: SlotState,
}

/// The posting slots that a process leaves for its successor.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Outbox(Vec<PostSlot>);

impl Outbox {
    /// Reserve the slot of `intent`, or return the one that is there already with its state. Another intent, plan or
    /// grant under the same key is refused, and an earlier send of that key keeps its unknown outcome.
    pub fn open(
        &mut self,
        intent: FaIntentEnvelope,
        plan: WireDigest,
        grants: &[&str],
    ) -> Result<&mut PostSlot, Refusal> {
        let found = self.0.iter().position(|slot| slot.intent.key == intent.key);
        let Some(index) = found else {
            self.0.push(PostSlot {
                intent,
                plan,
                grants: grants.iter().map(|&grant| grant.to_owned()).collect(),
                state: SlotState::Planned,
            });
            return Ok(self.0.last_mut().expect("just added"));
        };
        let slot = &mut self.0[index];
        if slot.intent == intent && slot.plan == plan && slot.grants == grants {
            return Ok(slot);
        }
        let local = if slot.state == SlotState::Sent {
            Local::OutcomeUnknown
        } else {
            Local::Conflict
        };
        let why = "the slot of this key holds another intent, plan or grant";
        Err(Refusal::new(local, why))
    }
}

/// Mirror of the plan's `VerifiedFaReceipt` (§39.4): one effect, read back from the book.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifiedFaReceipt {
    pub fa_commit: String,
    /// SHA-256 of the program.
    pub binary: WireDigest,
    pub envelope_version: ExactU128,
    pub book: String,
    pub branch: String,
    pub entry: String,
    pub entry_digest: WireDigest,
    pub sequence: ExactU128,
    /// The last sequence that the read covered.
    pub known_at: ExactU128,
    pub review: String,
    pub batch_key: String,
    pub document: WireDigest,
}

fn check_failed(why: impl Into<String>) -> Refusal {
    Refusal::new(Local::CheckFailed, why)
}

fn list<'a>(data: &'a Value, name: &str) -> Result<&'a Vec<Value>, Refusal> {
    data[name]
        .as_array()
        .ok_or_else(|| check_failed(format!("the feed register has no `{name}`")))
}

/// How many postings a `reconcile-feed` answer shows on the control account, whoever made them.
pub fn effect_count(register: &Value) -> Result<usize, Refusal> {
    let data = &register["data"];
    Ok(list(data, "contributions")?.len() + list(data, "unattributed")?.len())
}

impl VerifiedFaReceipt {
    /// The receipt for the batch `batch_key` with `document` in a `reconcile-feed` answer of the program `binary` built
    /// from `fa_commit`. `None` means that this cut does not show the batch, which proves nothing about later ones.
    pub fn read(
        register: &Value,
        fa_commit: &str,
        binary: &WireDigest,
        batch_key: &str,
        document: &WireDigest,
    ) -> Result<Option<Self>, Refusal> {
        if !is_valid_full_commit_hex(fa_commit) {
            return Err(check_failed(format!("`{fa_commit}` is no full commit id")));
        }
        let data = &register["data"];
        let batches: Vec<&Value> = list(data, "batches")?
            .iter()
            .filter(|batch| batch["batch_key"] == batch_key)
            .collect();
        let batch = match batches.as_slice() {
            [] => return Ok(None),
            [batch] => batch,
            more => return Err(check_failed(format!("{} batches {batch_key}", more.len()))),
        };
        if batch["document_oid"] != document.as_str() {
            return Err(check_failed(format!(
                "batch {batch_key} is another document"
            )));
        }
        let posted = list(data, "contributions")?
            .iter()
            .filter(|posting| {
                posting["entry"] == batch["entry"]
                    && posting["entry_digest"] == batch["entry_digest"]
                    && posting["recorded_at"] == batch["recorded_at"]
                    && posting["reversed"] == false
            })
            .count();
        if posted != 1 {
            return Err(check_failed(format!(
                "batch {batch_key} has {posted} postings, not 1"
            )));
        }
        let text = |value: &Value| value.as_str().map(str::to_owned);
        let number = |value: &Value| value.as_u64().map(|number| ExactU128(number.into()));
        let receipt = || {
            Some(Self {
                fa_commit: fa_commit.to_owned(),
                binary: binary.clone(),
                envelope_version: number(&register["v"])?,
                book: text(&register["book"])?,
                branch: text(&register["coordinate"]["branch"])?,
                entry: text(&batch["entry"])?,
                entry_digest: WireDigest::parse_hex(batch["entry_digest"].as_str()?).ok()?,
                sequence: number(&batch["recorded_at"])?,
                known_at: number(&data["known_at"])?,
                review: text(&batch["review"])?,
                batch_key: batch_key.to_owned(),
                document: document.clone(),
            })
        };
        receipt()
            .map(Some)
            .ok_or_else(|| check_failed("the feed register lacks a field of the receipt"))
    }
}

/// The plan's evidence classes for a capability of `fa` (ADJ-E1-36).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaCapabilityEvidence {
    SourceObserved,
    ApiReachable,
    RuntimeWitnessed,
    Missing,
}

/// The states of an open close. This battery never closes a period, so the mirror has no closed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CloseDisposition {
    NotClosedSimFold,
    OpenPendingReceipts,
    BlockedIncompleteCoverage,
}

/// Mirror of the plan's `CloseCell` (§25.4): what the source side expects in the book.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseCell {
    pub coordinate: String,
    pub source_cut: String,
    /// Each batch key with the object id of its document.
    pub expected_effects: BTreeMap<String, WireDigest>,
    pub fold: Gross,
    pub disposition: CloseDisposition,
}

/// What the book holds: the same columns, read from `fa`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delivered {
    pub children: BTreeMap<String, WireDigest>,
    pub gross: Gross,
}

/// US cents of an amount as `fa` prints it, such as `1650.00 USD`.
pub fn cents(amount: &str) -> Option<ExactI128> {
    let (whole, part) = amount.strip_suffix(" USD")?.split_once('.')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(part) || part.len() != 2 {
        return None;
    }
    format!("{whole}{part}").parse().ok().map(ExactI128)
}

impl Delivered {
    /// From the `reconcile-feed` and `tb` answers at one cut.
    pub fn read(register: &Value, trial_balance: &Value) -> Result<Self, Refusal> {
        let (feed, balance) = (&register["data"], &trial_balance["data"]);
        if feed["known_at"].as_u64().is_none() || feed["known_at"] != balance["known_at"] {
            return Err(check_failed(
                "the register and the trial balance have different cuts",
            ));
        }
        let mut children = BTreeMap::new();
        for batch in list(feed, "batches")? {
            let child = batch["batch_key"].as_str().zip(
                batch["document_oid"]
                    .as_str()
                    .and_then(|id| WireDigest::parse_hex(id).ok()),
            );
            let Some((key, document)) = child else {
                return Err(check_failed("a batch without key or document"));
            };
            if children.insert(key.to_owned(), document).is_some() {
                return Err(check_failed(format!("two batches {key}")));
            }
        }
        let column = |name: &str| cents(balance["unit_totals"][0][name].as_str()?);
        let gross = match balance["unit_totals"].as_array().map(Vec::as_slice) {
            Some([]) => Some(Gross::default()),
            Some([_]) => column("debits")
                .zip(column("credits"))
                .map(|(debits, credits)| Gross { debits, credits }),
            _ => None,
        };
        let gross =
            gross.ok_or_else(|| check_failed("the trial balance has no single USD total"))?;
        Ok(Self { children, gross })
    }
}

/// Mirror of the plan's `FaPopulationManifestEval` (§39.4). The two verdicts answer different questions and stay apart.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FaPopulationManifestEval {
    pub fa_pin: SourcePin,
    pub native_manifest_evidence: FaCapabilityEvidence,
    /// BLAKE3 of the JCS bytes of the expected effects.
    pub expected_roster: WireDigest,
    pub child_commitments: Vec<WireDigest>,
    pub gross_debits: ExactI128,
    pub gross_credits: ExactI128,
    pub zero_population_declaration: Option<String>,
    /// The book holds exactly the expected batches, each with its own bytes, and both gross columns agree.
    pub manifest_equality: GateVerdict,
    /// The close expects every batch that the source system has.
    pub source_coverage: GateVerdict,
}

/// An evaluation with the keys that make it fail.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Population {
    pub eval: FaPopulationManifestEval,
    pub missing: Vec<String>,
    pub unexpected: Vec<String>,
    pub changed: Vec<String>,
    pub uncovered: Vec<String>,
}

impl Population {
    /// A roster that differs is a failed check of the bridge, whatever the coverage says.
    pub fn refusal(&self) -> Option<Refusal> {
        match &self.eval.manifest_equality {
            GateVerdict::Fail {
                reason: VerifyFailure::RerunOutputMismatch { detail, .. },
                ..
            } => Some(check_failed(detail.clone())),
            _ => None,
        }
    }
}

fn jcs_digest<T: Serialize>(value: &T) -> Result<WireDigest, Refusal> {
    to_jcs_bytes(value, VERIFY_BUDGET)
        .map(|bytes| blake3_wire_digest(&bytes))
        .map_err(|e| check_failed(e.message))
}

/// The local roster half of KAT-AGG-19: compare what the book holds with what the close expects, by key and document and
/// not only by total, and the close with the batches of the source system.
pub fn evaluate_population(
    fa_pin: SourcePin,
    close: &CloseCell,
    delivered: &Delivered,
    source: &BTreeSet<String>,
    zero_population: Option<&str>,
) -> Result<Population, Refusal> {
    let expected = &close.expected_effects;
    if expected.is_empty() && zero_population.is_none() {
        return Err(check_failed(
            "an empty roster without a zero-population declaration",
        ));
    }
    if !is_valid_full_commit_hex(&fa_pin.commit_or_version) {
        let why = format!("`{}` is no full commit id", fa_pin.commit_or_version);
        return Err(check_failed(why));
    }
    let children = &delivered.children;
    let missing: Vec<String> = expected
        .keys()
        .filter(|key| !children.contains_key(*key))
        .cloned()
        .collect();
    let unexpected: Vec<String> = children
        .keys()
        .filter(|key| !expected.contains_key(*key))
        .cloned()
        .collect();
    let changed: Vec<String> = expected
        .iter()
        .filter(|(key, document)| children.get(*key).is_some_and(|found| found != *document))
        .map(|(key, _)| key.clone())
        .collect();
    let uncovered: Vec<String> = source
        .iter()
        .filter(|key| !expected.contains_key(*key))
        .cloned()
        .collect();

    let expected_roster = jcs_digest(expected)?;
    let verdict = |name: &str, holds: bool, evidence: WireDigest, detail: String| {
        if holds {
            GateVerdict::PassSelfVerified { evidence }
        } else {
            GateVerdict::Fail {
                first_failure: name.to_owned(),
                reason: VerifyFailure::RerunOutputMismatch {
                    output_name: name.to_owned(),
                    detail,
                },
            }
        }
    };
    let manifest_equality = verdict(
        "manifest_equality",
        missing.is_empty()
            && unexpected.is_empty()
            && changed.is_empty()
            && delivered.gross == close.fold,
        jcs_digest(&(expected, children))?,
        format!(
            "missing {missing:?}, unexpected {unexpected:?}, changed {changed:?}, gross {:?} for {:?}",
            delivered.gross, close.fold
        ),
    );
    let source_coverage = verdict(
        "source_coverage",
        uncovered.is_empty(),
        jcs_digest(source)?,
        format!("the close does not expect {uncovered:?}"),
    );
    Ok(Population {
        eval: FaPopulationManifestEval {
            fa_pin,
            native_manifest_evidence: FaCapabilityEvidence::SourceObserved,
            expected_roster,
            child_commitments: children.values().cloned().collect(),
            gross_debits: delivered.gross.debits,
            gross_credits: delivered.gross.credits,
            zero_population_declaration: zero_population.map(str::to_owned),
            manifest_equality,
            source_coverage,
        },
        missing,
        unexpected,
        changed,
        uncovered,
    })
}
