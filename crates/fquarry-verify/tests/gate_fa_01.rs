#![forbid(unsafe_code)]
//! BD-016 (GATE-FA-01, §39.4–39.7) without `fa`: the detail's bytes and limits, the refusal map, the posting slot across
//! a restart, the receipt and the roster half of KAT-AGG-19. `tests/e2e/bd-016.sh` runs the pinned program itself.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::gates::verdict::GateVerdict;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::fa_pin::{
    Answer, CloseCell, CloseDisposition, Delivered, Detail, DetailRow, FaCapabilityEvidence,
    FaIntentEnvelope, Gross, Local, MAX_DETAIL_BYTES, MAX_LEGS, MAX_ROWS, Outbox, Population,
    PostSlotKey, Refusal, Side, SlotState, VerifiedFaReceipt, cents, effect_count,
    evaluate_population,
};
use fquarry_verify::plan_evidence::{EvidenceStatus, SourcePin};
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::{ExactI128, ExactU128};
use fquarry_wire::hex::encode_hex;
use fquarry_wire::{WireDigest, WorldRef};
use proptest::prelude::*;
use serde_json::{Value, json};

const FA_COMMIT: &str = "455fd0fd5f3a4b512f54685e96249924362e4385";
const BOOK: [u8; 16] = [0x11; 16];
/// 2026-03-15.
const DAY: i32 = 20_527;

fn digest(hex: &str) -> WireDigest {
    WireDigest::parse_hex(hex).expect("a digest")
}

fn row(number: u16, account: &str, side: Side, cents: i128) -> DetailRow {
    let mut source_digest = [0; 32];
    source_digest[30..].copy_from_slice(&number.to_be_bytes());
    DetailRow {
        source_digest,
        account: account.into(),
        side,
        cents,
    }
}

/// `rows` rows: debits of 1.00 USD and one credit for their sum.
fn feed(rows: u16) -> Detail {
    let debits = rows.saturating_sub(1);
    let credit = (rows > 0).then(|| row(rows, "2000", Side::Credit, i128::from(debits) * 100));
    Detail {
        feed: "a".into(),
        batch_key: "b".into(),
        effective_day: DAY,
        rows: (1..=debits)
            .map(|number| row(number, "6000", Side::Debit, 100))
            .chain(credit)
            .collect(),
    }
}

fn child(key: &str, cents: i128) -> Detail {
    Detail {
        feed: "q".into(),
        batch_key: key.into(),
        effective_day: DAY,
        rows: vec![
            row(1, "6000", Side::Debit, cents),
            row(2, "2000", Side::Credit, cents),
        ],
    }
}

fn local<T: std::fmt::Debug>(result: Result<T, Refusal>) -> Local {
    result.expect_err("a refusal").local
}

/// The expected bytes and ids come from a second encoder in Python, whose documents `fa` accepted under the same ids.
#[test]
fn a_detail_has_the_bytes_and_the_object_id_of_fa() {
    let small = child("C1", 125_000);
    let expected = [
        "66613a65787465726e616c2d7375626c65646765722d64657461696c3a7631", // the format's name
        "11111111111111111111111111111111",                               // the book
        "0100000071",                                                     // the feed "q"
        "020000004331",                                                   // the batch key "C1"
        "2f500000",                                                       // the effective day
        "02000000",                                                       // two rows
        "0000000000000000000000000000000000000000000000000000000000000001",
        "0d4b11d46328e3dc359251e7cb5908d9", // account 6000
        "0000000000",                       // debit, unit 0
        "48e80100000000000000000000000000", // 125,000 cents
        "00000000",                         // no dimension
        "0000000000000000000000000000000000000000000000000000000000000002",
        "c9a834acb691a32bdeb7d8bc32db6f68", // account 2000
        "0100000000",                       // credit, unit 0
        "48e80100000000000000000000000000",
        "00000000",
    ];
    assert_eq!(small.encoded_len(), 212);
    assert_eq!(encode_hex(&small.encode(&BOOK)), expected.concat());
    assert_eq!(
        small.document(&BOOK),
        digest("96d4d6a2cf2fbe3e8fbb2c4a50669e8beae9b06d74a9f83aeea65aabba3b54d0")
    );
    // Two blocks of the commitment's tree.
    assert_eq!(
        feed(111).document(&BOOK),
        digest("8148a40441e0c8ba6a86a3bec448480b54ac690d99201542aca55272d151a64b")
    );
    assert_ne!(small.document(&BOOK), small.document(&[0x12; 16]));
}

#[test]
fn a_minimal_detail_has_65_and_73_bytes_a_row_so_111_rows_fit() {
    for (rows, bytes) in [(111, 8_168), (112, 8_241), (128, 9_409)] {
        assert_eq!(feed(rows).encoded_len(), bytes);
    }
    assert_eq!((MAX_DETAIL_BYTES - 65) / 73, 111);
    assert_eq!(feed(111).preflight(), Ok(8_168));
    assert_eq!(
        feed(111).gross(),
        Some(Gross {
            debits: ExactI128(11_000),
            credits: ExactI128(11_000)
        })
    );
}

#[test]
fn the_preflight_refuses_each_limit_and_law_before_any_call() {
    assert_eq!(local(feed(112).preflight()), Local::LawOrCap);
    assert_eq!(local(feed(128).preflight()), Local::LawOrCap);
    assert_eq!(local(feed(129).preflight()), Local::CallerInput);
    assert_eq!(local(feed(0).preflight()), Local::CallerInput);

    // One credit against debits on `accounts` accounts.
    let legs = |accounts: u16| Detail {
        rows: (1..=accounts)
            .map(|number| row(number, &format!("6{number:03}"), Side::Debit, 100))
            .chain([row(
                accounts + 1,
                "2000",
                Side::Credit,
                i128::from(accounts) * 100,
            )])
            .collect(),
        ..feed(1)
    };
    assert!(legs(31).preflight().is_ok());
    let refused = legs(32).preflight().expect_err("33 legs");
    assert_eq!(refused.local, Local::LawOrCap);
    assert!(refused.why.contains("33 summary legs"), "{}", refused.why);
    assert_eq!((MAX_ROWS, MAX_LEGS), (128, 32));

    let changed = |change: fn(&mut Vec<DetailRow>)| {
        let mut detail = feed(3);
        change(&mut detail.rows);
        local(detail.preflight())
    };
    assert_eq!(changed(|rows| rows[0].cents = 99), Local::LawOrCap);
    assert_eq!(changed(|rows| rows[0].cents = 0), Local::LawOrCap);
    assert_eq!(changed(|rows| rows.swap(0, 1)), Local::LawOrCap);
    assert_eq!(
        changed(|rows| rows[0].source_digest = [0; 32]),
        Local::LawOrCap
    );
    assert_eq!(
        changed(|rows| {
            rows[0].cents = i128::MAX;
            rows[1].cents = i128::MAX;
        }),
        Local::LawOrCap
    );
}

#[test]
fn the_json_of_a_detail_has_only_the_fields_that_fa_reads() {
    assert_eq!(
        child("C3", 7_505).to_json("2026-03-15"),
        json!({
            "feed": "q",
            "batch_key": "C3",
            "effective_date": "2026-03-15",
            "rows": [
                {"source_digest": format!("{:064x}", 1), "account": "6000", "side": "debit", "amount": "75.05 USD"},
                {"source_digest": format!("{:064x}", 2), "account": "2000", "side": "credit", "amount": "75.05 USD"},
            ],
        })
    );
}

fn answer(exit: i32, code: Option<&str>, changed: Value) -> Answer {
    Answer {
        exit,
        event: json!({"event": "error", "data": {"refusal_id": code, "detail": {"changed": changed}}}),
    }
}

/// §39.6: each upstream answer before and after a possible send.
#[test]
fn each_upstream_answer_has_its_local_refusal_and_a_possible_send_leaves_it_unknown() {
    let grant = json!(["capability"]);
    let cases = [
        (2, None, Value::Null, Local::CallerInput, "501", 2),
        (
            3,
            Some("FA-REF-192"),
            Value::Null,
            Local::LawOrCap,
            "502",
            3,
        ),
        (4, None, Value::Null, Local::Unavailable, "503", 4),
        (5, None, Value::Null, Local::Foundation, "504", 5),
        (
            6,
            Some("FA-REF-034"),
            Value::Null,
            Local::Conflict,
            "505",
            6,
        ),
        (
            6,
            Some("FA-REF-034"),
            grant.clone(),
            Local::Blocked,
            "506",
            7,
        ),
        (7, Some("FA-REF-111"), Value::Null, Local::Blocked, "506", 7),
        (8, None, Value::Null, Local::CheckFailed, "507", 8),
        (9, None, Value::Null, Local::OutcomeUnknown, "508", 9),
    ];
    for (exit, code, changed, expected, number, local_exit) in cases {
        let answer = answer(exit, code, changed);
        let refusal = answer.refusal(false).expect("a refusal");
        assert_eq!(refusal.local, expected, "{answer:?}");
        assert_eq!(expected.code(), format!("FQUARRY-REF-{number}"));
        assert_eq!(expected.exit(), local_exit);
        // The upstream code stays in the text next to the local one.
        assert!(refusal.why.contains(code.unwrap_or("without a code")));
        let after = answer.refusal(true).expect("a refusal");
        assert_eq!(after.local, Local::OutcomeUnknown);
    }
    let done = answer(0, None, Value::Null);
    assert_eq!((done.refusal(false), done.refusal(true)), (None, None));
}

#[test]
fn an_unexpected_exit_and_code_pair_fails_the_check() {
    let capability_and_more = json!(["capability", "period"]);
    for (exit, code) in [
        (1, None),
        (2, Some("FA-REF-192")),
        (3, None),
        (3, Some("FA-REF-034")),
        (3, Some("FA-REF-193")),
        (6, None),
        (6, Some("FA-REF-111")),
        (7, None),
        (7, Some("FA-REF-034")),
        (101, None),
    ] {
        let refusal = answer(exit, code, Value::Null).refusal(false);
        let found = refusal.expect("a refusal").local;
        assert_eq!(found, Local::CheckFailed, "{exit} {code:?}");
    }
    let more = answer(6, Some("FA-REF-034"), capability_and_more);
    assert_eq!(
        more.refusal(false).expect("a refusal").local,
        Local::Conflict
    );
}

fn intent() -> FaIntentEnvelope {
    let zeros = digest(&"0".repeat(64));
    FaIntentEnvelope {
        schema: "fquarry.fa_intent.v1".into(),
        key: PostSlotKey {
            book: "11".repeat(16),
            branch: "trunk".into(),
            owner: "synthetic-operator".into(),
            site: "synthetic-quarry".into(),
            family: "reviewed-feed".into(),
            period: "FY2026-P03".into(),
            generation: ExactU128(1),
            part: "b".into(),
        },
        world: WorldRef::Sim,
        cutoff: "2026-03-31".into(),
        policy: zeros.clone(),
        source_root: zeros.clone(),
        effects: "D:1".into(),
        gross_fold: zeros,
        intent_body: "D:1".into(),
    }
}

/// The mirror's bytes are the plan's fields and nothing else: a key has no time, retry count or grant to change.
#[test]
fn the_intent_mirror_has_exactly_the_plan_s_fields() {
    let zeros = "0".repeat(64);
    let expected = format!(
        "{{\"cutoff\":\"2026-03-31\",\"effects\":\"D:1\",\"gross_fold\":\"{zeros}\",\"intent_body\":\"D:1\",\
         \"key\":{{\"book\":\"11111111111111111111111111111111\",\"branch\":\"trunk\",\"family\":\"reviewed-feed\",\
         \"generation\":\"1\",\"owner\":\"synthetic-operator\",\"part\":\"b\",\"period\":\"FY2026-P03\",\
         \"site\":\"synthetic-quarry\"}},\"policy\":\"{zeros}\",\"schema\":\"fquarry.fa_intent.v1\",\
         \"source_root\":\"{zeros}\",\"world\":\"Sim\"}}"
    );
    let bytes = to_jcs_bytes(&intent(), VERIFY_BUDGET).expect("JCS");
    assert_eq!(String::from_utf8(bytes).expect("UTF-8"), expected);

    let mut with_attempt = json!(intent());
    with_attempt["key"]["attempt"] = json!("2");
    assert!(serde_json::from_value::<FaIntentEnvelope>(with_attempt).is_err());
}

#[test]
fn a_restart_reads_the_slot_that_was_sent_and_refuses_another_plan_or_grant() {
    let plan = blake3_wire_digest(b"plan");
    let grants = ["read", "post"];
    let mut outbox = Outbox::default();
    let slot = outbox.open(intent(), plan.clone(), &grants).expect("open");
    assert_eq!(slot.state, SlotState::Planned);
    slot.state = SlotState::Sent;

    let stored = serde_json::to_string(&outbox).expect("JSON");
    let mut later: Outbox = serde_json::from_str(&stored).expect("the same outbox");
    let slot = later.open(intent(), plan.clone(), &grants).expect("again");
    assert_eq!((&slot.state, &slot.plan), (&SlotState::Sent, &plan));
    assert_eq!(slot.grants, grants);

    let other_plan = blake3_wire_digest(b"another plan");
    let rotated = ["read", "post", "produce"];
    let mut other_intent = intent();
    other_intent.cutoff = "2026-04-30".into();
    let refused = |later: &mut Outbox| {
        [
            local(later.open(intent(), other_plan.clone(), &grants)),
            local(later.open(intent(), plan.clone(), &rotated)),
            local(later.open(other_intent.clone(), plan.clone(), &grants)),
        ]
    };
    assert_eq!(refused(&mut later), [Local::OutcomeUnknown; 3]);
    assert_eq!(later, outbox, "a refusal changes no slot");

    let receipt = receipt(&register()).expect("a read").expect("a receipt");
    later
        .open(intent(), plan.clone(), &grants)
        .expect("again")
        .state = SlotState::Committed(receipt.into());
    assert_eq!(refused(&mut later), [Local::Conflict; 3]);

    // Another part of the same close is another slot.
    let mut next = intent();
    next.key.part = "c".into();
    let slot = later.open(next, plan.clone(), &grants).expect("a new slot");
    assert_eq!(slot.state, SlotState::Planned);
}

/// A `reconcile-feed` answer with one posted batch.
fn register() -> Value {
    let (entry, digest) = ("ab".repeat(16), "cd".repeat(32));
    json!({
        "v": 1,
        "book": "11".repeat(16),
        "coordinate": {"branch": "trunk"},
        "event": "external_feed_reconciled",
        "data": {
            "known_at": 9,
            "batches": [{
                "batch_key": "b", "document_oid": "ef".repeat(32), "entry": entry, "entry_digest": digest,
                "recorded_at": 8, "review": "R:1",
            }],
            "contributions": [{
                "entry": entry, "entry_digest": digest, "recorded_at": 8, "reversed": false,
            }],
            "unattributed": [],
        },
    })
}

fn receipt(register: &Value) -> Result<Option<VerifiedFaReceipt>, Refusal> {
    let binary = blake3_wire_digest(b"fa");
    let document = digest(&"ef".repeat(32));
    VerifiedFaReceipt::read(register, FA_COMMIT, &binary, "b", &document)
}

#[test]
fn a_receipt_needs_one_batch_with_one_unreversed_posting() {
    let found = receipt(&register()).expect("a read").expect("a receipt");
    assert_eq!(found.fa_commit, FA_COMMIT);
    assert_eq!(
        (found.sequence, found.known_at),
        (ExactU128(8), ExactU128(9))
    );
    assert_eq!(
        (found.branch.as_str(), found.review.as_str()),
        ("trunk", "R:1")
    );
    assert_eq!(effect_count(&register()), Ok(1));

    // A cut that does not show the batch is no receipt and no refusal.
    let mut early = register();
    early["data"]["batches"] = json!([]);
    early["data"]["contributions"] = json!([]);
    assert_eq!(receipt(&early), Ok(None));
    assert_eq!(effect_count(&early), Ok(0));

    let changes: [fn(&mut Value); 7] = [
        |data| data["batches"][0]["document_oid"] = json!("00".repeat(32)),
        |data| data["contributions"][0]["reversed"] = json!(true),
        |data| data["contributions"][0]["entry_digest"] = json!("00".repeat(32)),
        |data| data["contributions"][0]["recorded_at"] = json!(7),
        |data| data["contributions"] = json!([]),
        |data| data["batches"] = json!([data["batches"][0], data["batches"][0]]),
        |data| data["batches"][0]["review"] = Value::Null,
    ];
    for change in changes {
        let mut register = register();
        change(&mut register["data"]);
        assert_eq!(local(receipt(&register)), Local::CheckFailed, "{register}");
    }
    let short = VerifiedFaReceipt::read(
        &register(),
        &FA_COMMIT[..8],
        &blake3_wire_digest(b"fa"),
        "b",
        &digest(&"ef".repeat(32)),
    );
    assert_eq!(local(short), Local::CheckFailed);
}

#[test]
fn an_amount_is_whole_cents_of_a_dollar() {
    assert_eq!(cents("1650.00 USD"), Some(ExactI128(165_000)));
    assert_eq!(cents("0.05 USD"), Some(ExactI128(5)));
    for bad in [
        "1650.00",
        "1650 USD",
        "1.5 USD",
        "1.500 USD",
        "-1.00 USD",
        "1,650.00 USD",
        ".50 USD",
        "1.00 EUR",
        "+1.00 USD",
    ] {
        assert_eq!(cents(bad), None, "{bad}");
    }
}

#[test]
fn what_the_book_holds_needs_two_reads_at_one_cut() {
    let balance = json!({"data": {
        "known_at": 9,
        "unit_totals": [{"debits": "110.00 USD", "credits": "110.00 USD", "unit": "USD"}],
    }});
    let delivered = Delivered::read(&register(), &balance).expect("a read");
    assert_eq!(
        delivered.children,
        [("b".to_owned(), digest(&"ef".repeat(32)))].into()
    );
    assert_eq!(delivered.gross.debits, ExactI128(11_000));

    let changes: [fn(&mut Value, &mut Value); 5] = [
        |_, balance| balance["data"]["known_at"] = json!(8),
        |register, balance| {
            register["data"]["known_at"] = Value::Null;
            balance["data"]["known_at"] = Value::Null;
        },
        |register, _| {
            let batch = register["data"]["batches"][0].clone();
            register["data"]["batches"] = json!([batch, batch]);
        },
        |_, balance| {
            let total = balance["data"]["unit_totals"][0].clone();
            balance["data"]["unit_totals"] = json!([total, total]);
        },
        |_, balance| balance["data"]["unit_totals"][0]["debits"] = json!("110 USD"),
    ];
    for change in changes {
        let (mut register, mut balance) = (register(), balance.clone());
        change(&mut register, &mut balance);
        assert_eq!(
            local(Delivered::read(&register, &balance)),
            Local::CheckFailed
        );
    }
}

fn pin(commit: &str) -> SourcePin {
    SourcePin {
        locator: "https://github.com/Dicklesworthstone/franken_accounting".into(),
        commit_or_version: commit.into(),
        archive_bundle: None,
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: commit.into(),
            archive: None,
        },
    }
}

type Children = BTreeMap<String, i64>;

fn children(list: &[(&str, i64)]) -> Children {
    list.iter()
        .map(|&(key, cents)| (key.to_owned(), cents))
        .collect()
}

fn documents(children: &Children) -> BTreeMap<String, WireDigest> {
    children
        .iter()
        .map(|(key, &cents)| (key.clone(), child(key, cents.into()).document(&BOOK)))
        .collect()
}

fn gross(children: &Children) -> Gross {
    let total = ExactI128(children.values().map(|&cents| i128::from(cents)).sum());
    Gross {
        debits: total,
        credits: total,
    }
}

fn close(expected: &Children) -> CloseCell {
    CloseCell {
        coordinate: "trunk/FY2026-P03".into(),
        source_cut: "2026-03-31".into(),
        expected_effects: documents(expected),
        fold: gross(expected),
        disposition: CloseDisposition::OpenPendingReceipts,
    }
}

/// The book holds `held`, the close expects `expected`, and the source system has the batches `source`.
fn judge(expected: &Children, held: &Children, source: &[&str]) -> Population {
    let delivered = Delivered {
        children: documents(held),
        gross: gross(held),
    };
    let source = source.iter().map(|&key| key.to_owned()).collect();
    evaluate_population(pin(FA_COMMIT), &close(expected), &delivered, &source, None)
        .expect("an evaluation")
}

const C1: (&str, i64) = ("C1", 125_000);
const C2: (&str, i64) = ("C2", 40_000);
const C3: (&str, i64) = ("C3", 7_500);
const KEYS: [&str; 3] = ["C1", "C2", "C3"];

fn passes(verdict: &GateVerdict) -> bool {
    matches!(verdict, GateVerdict::PassSelfVerified { .. })
}

/// KAT-AGG-19, controls 1 to 3: the keys that differ are named, also where both totals agree.
#[test]
fn kat_agg_19_compares_keys_and_documents_and_not_only_totals() {
    let expected = children(&[C1, C2, C3]);
    let same = judge(&expected, &expected, &KEYS);
    assert!(passes(&same.eval.manifest_equality) && same.refusal().is_none());
    assert_eq!(same.eval.gross_debits, ExactI128(172_500));
    assert_eq!(same.eval.gross_credits, ExactI128(172_500));

    let none: [&str; 0] = [];
    for (held, total, missing, unexpected) in [
        (vec![C1, C2], 165_000, vec!["C3"], none.to_vec()),
        (vec![C1, C2, C3, ("C4", 6_000)], 178_500, vec![], vec!["C4"]),
        (vec![C1, C2, ("C4", 7_500)], 172_500, vec!["C3"], vec!["C4"]),
    ] {
        let found = judge(&expected, &children(&held), &KEYS);
        assert_eq!(
            found.refusal().expect("a refusal").local,
            Local::CheckFailed
        );
        assert_eq!(found.eval.gross_debits, ExactI128(total));
        assert_eq!(found.eval.gross_credits, ExactI128(total));
        assert_eq!(
            (found.missing, found.unexpected),
            (
                missing.iter().map(|&key| key.to_owned()).collect(),
                unexpected.iter().map(|&key| key.to_owned()).collect(),
            )
        );
        assert!(passes(&found.eval.source_coverage), "a verdict of its own");
        // FA's native manifest is never credited at this pin.
        assert_eq!(
            found.eval.native_manifest_evidence,
            FaCapabilityEvidence::SourceObserved
        );
    }
}

/// Control 4, and that a declaration does not hide a batch.
#[test]
fn an_empty_roster_needs_a_zero_population_declaration() {
    let nothing = close(&Children::new());
    let source = BTreeSet::new();
    let judge = |held: &Delivered, declaration| {
        evaluate_population(pin(FA_COMMIT), &nothing, held, &source, declaration)
    };
    let empty = Delivered::default();
    assert_eq!(local(judge(&empty, None)), Local::CheckFailed);
    let declared = judge(&empty, Some("no shipments")).expect("an evaluation");
    assert!(declared.refusal().is_none());
    assert_eq!(
        declared.eval.zero_population_declaration.as_deref(),
        Some("no shipments")
    );
    let held = children(&[C1]);
    let held = Delivered {
        children: documents(&held),
        gross: gross(&held),
    };
    let found = judge(&held, Some("no shipments")).expect("an evaluation");
    assert_eq!(found.unexpected, ["C1"]);
    assert!(found.refusal().is_some());
}

/// The same documents with one gross column off: a net would hide it.
#[test]
fn both_gross_columns_have_to_agree() {
    let expected = children(&[C1, C2, C3]);
    for (debits, credits) in [(172_501, 172_501), (172_500, 172_499)] {
        let delivered = Delivered {
            children: documents(&expected),
            gross: Gross {
                debits: ExactI128(debits),
                credits: ExactI128(credits),
            },
        };
        let source = BTreeSet::new();
        let found =
            evaluate_population(pin(FA_COMMIT), &close(&expected), &delivered, &source, None);
        assert!(found.expect("an evaluation").refusal().is_some());
    }
}

#[test]
fn a_short_or_symbolic_commit_is_refused() {
    let expected = children(&[C1]);
    let delivered = Delivered {
        children: documents(&expected),
        gross: gross(&expected),
    };
    for commit in ["455fd0fd", "HEAD", ""] {
        let source = BTreeSet::new();
        let found = evaluate_population(pin(commit), &close(&expected), &delivered, &source, None);
        assert_eq!(local(found), Local::CheckFailed, "{commit}");
    }
}

/// The battery judges the bridge, so it takes no type from it.
#[test]
fn the_module_uses_none_of_the_production_types() {
    let module = include_str!("../src/known_answers/fa_pin.rs");
    let manifest = include_str!("../Cargo.toml");
    for line in module.lines().filter(|line| line.starts_with("use ")) {
        assert!(!line.contains("fa_intent"), "{line}");
    }
    let dependencies: Vec<&str> = manifest
        .lines()
        .skip_while(|line| *line != "[dependencies]")
        .filter(|line| line.starts_with("fquarry"))
        .collect();
    assert_eq!(
        dependencies,
        ["fquarry-wire = { path = \"../fquarry-wire\" }"]
    );
}

fn some_children() -> impl Strategy<Value = Children> {
    proptest::collection::btree_map("C[1-9]", 1_i64..1_000_000, 1..7)
}

proptest! {
    /// (a) The size is linear in the rows, and the byte limit decides from 112 rows on.
    #[test]
    fn a_feed_fits_iff_it_has_at_most_111_rows(rows in 0_u16..=200) {
        let detail = feed(rows);
        prop_assert_eq!(detail.encoded_len(), 65 + 73 * usize::from(rows));
        prop_assert_eq!(detail.encode(&BOOK).len(), detail.encoded_len());
        // No row has no gross, and one row cannot balance.
        prop_assert_eq!(detail.preflight().is_ok(), (2..=111).contains(&rows));
    }

    /// (b) A missing, an extra or a swapped key fails, also with equal totals.
    #[test]
    fn a_differing_key_fails_with_equal_totals_too(
        expected in some_children(),
        at in any::<prop::sample::Index>(),
        change in 0..3,
    ) {
        let mut held = expected.clone();
        let key = at.get(&expected.keys().collect::<Vec<_>>()).to_string();
        let cents = expected[&key];
        if change != 1 {
            held.remove(&key);
        }
        if change != 0 {
            held.insert("D1".into(), cents);
        }
        let found = judge(&expected, &held, &[]);
        prop_assert_eq!(found.refusal().map(|refusal| refusal.local), Some(Local::CheckFailed));
        prop_assert_eq!(found.missing.contains(&key), change != 1);
        prop_assert_eq!(found.unexpected == ["D1"], change != 0);
        if change == 2 {
            prop_assert_eq!(gross(&held), gross(&expected));
        }
    }

    /// (c) One changed byte of a delivered document is another document.
    #[test]
    fn one_changed_byte_of_a_child_fails(
        expected in some_children(),
        at in any::<prop::sample::Index>(),
        row in 0..2_usize,
        byte in 0..32_usize,
        flip in 1_u8..,
    ) {
        let mut children = documents(&expected);
        let key = at.get(&expected.keys().collect::<Vec<_>>()).to_string();
        let mut altered = child(&key, expected[&key].into());
        altered.rows[row].source_digest[byte] ^= flip;
        let (before, after) = (child(&key, expected[&key].into()).encode(&BOOK), altered.encode(&BOOK));
        prop_assert_eq!(before.iter().zip(&after).filter(|(a, b)| a != b).count(), 1);
        children.insert(key.clone(), altered.document(&BOOK));
        let delivered = Delivered { children, gross: gross(&expected) };
        let found = evaluate_population(pin(FA_COMMIT), &close(&expected), &delivered, &BTreeSet::new(), None)
            .expect("an evaluation");
        prop_assert_eq!(found.refusal().map(|refusal| refusal.local), Some(Local::CheckFailed));
        prop_assert_eq!(found.changed, [key]);
    }

    /// (d) Each verdict depends on its own question only.
    #[test]
    fn equality_and_coverage_are_two_verdicts(
        expected in some_children(),
        all_held in any::<bool>(),
        all_covered in any::<bool>(),
    ) {
        let mut held = expected.clone();
        if !all_held {
            held.pop_last();
        }
        let mut source: Vec<&str> = expected.keys().map(String::as_str).collect();
        if !all_covered {
            source.push("D1");
        }
        let found = judge(&expected, &held, &source);
        prop_assert_eq!(passes(&found.eval.manifest_equality), all_held);
        prop_assert_eq!(passes(&found.eval.source_coverage), all_covered);
        prop_assert_eq!(found.refusal().is_none(), all_held);
        prop_assert_eq!(found.uncovered.is_empty(), all_covered);
    }
}
