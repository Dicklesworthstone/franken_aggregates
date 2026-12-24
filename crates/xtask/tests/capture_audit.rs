//! `xtask::capture_audit` on made-up captures (BD-018). Each capture is built here from a list of outcomes, with
//! digests that this file works out itself, and the expected counts come from that list.

use std::collections::BTreeMap;

use fquarry_wire::WireDigest;
use proptest::prelude::*;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use xtask::capture_audit::{Capture, Coverage, Evidence, Failure, Refusal, Status};

const STARTED: i64 = 1_798_005_600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Made {
    Live,
    Archive,
    Timeout,
    SoftError,
    NotFound,
}

const EACH: [Made; 5] = [
    Made::Live,
    Made::Archive,
    Made::Timeout,
    Made::SoftError,
    Made::NotFound,
];

impl Made {
    fn admitted(self) -> bool {
        matches!(self, Self::Live | Self::Archive)
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn id(at: usize) -> String {
    format!("made.source_{at:03}")
}

/// A capture as JSON values, so that a test can change one of them before the digests are written down.
#[derive(Clone)]
struct Draft {
    roster: String,
    receipts: Vec<(String, Value)>,
    blobs: BTreeMap<String, Value>,
    terms: BTreeMap<String, Value>,
    audit: Value,
}

impl Draft {
    fn of(outcomes: &[Made]) -> Self {
        let mut roster = "schema_version = \"FMT-DATASRC-1\"\n".to_owned();
        let (mut receipts, mut blobs, mut terms) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
        for (at, made) in outcomes.iter().enumerate() {
            let source = id(at);
            let (url, page) = (
                format!("https://made.example/{at}"),
                format!("https://made.example/{at}/terms"),
            );
            let expected = if *made == Made::Archive {
                "ArchivedSubstitute"
            } else {
                "Live"
            };
            roster += &format!(
                "[[sources]]\nsource_id = \"{source}\"\ncanonical_url = \"{url}\"\nterms_url = \"{page}\"\n\
                 expected_status = \"{expected}\"\n"
            );
            let original = format!("{url}/original");
            if *made == Made::Archive {
                roster += &format!("archive_for_url = \"{original}\"\n");
            }

            let (content, words) = (format!("content {at}"), format!("terms {at}"));
            let snapshot = json!({
                "retrieved_url": url,
                "retrieved_utc": STARTED + 1,
                "raw_bytes": content.len(),
                "content_sha256": sha256(content.as_bytes()),
                "terms_sha256": sha256(words.as_bytes()),
                "cas_uri": format!("cas://sha256/{}", sha256(content.as_bytes())),
                "canary_receipt": sha256(format!("canary {at}").as_bytes()),
                "schema_receipt": sha256(format!("schema {at}").as_bytes()),
            });
            if made.admitted() {
                for text in [&content, &words] {
                    let digest = sha256(text.as_bytes());
                    let measured = json!({ "bytes": text.len(), "sha256": digest });
                    blobs.insert(digest, measured);
                }
                let receipt = json!({
                    "source_id": source,
                    "terms_url": page,
                    "captured_utc": STARTED,
                    "http_status": 200,
                    "raw_bytes": words.len(),
                    "terms_sha256": sha256(words.as_bytes()),
                    "cas_uri": format!("cas://sha256/{}", sha256(words.as_bytes())),
                });
                terms.insert(source.clone(), receipt);
            }
            let (http, outcome) = match made {
                Made::Live => (json!(200), json!({ "Live": snapshot })),
                Made::Archive => (
                    json!(200),
                    json!({ "ArchivedSubstitute": { "original_failure": "NotFound", "archive": snapshot } }),
                ),
                Made::Timeout => (
                    Value::Null,
                    json!({ "Unavailable": { "reason": "Timeout" } }),
                ),
                Made::SoftError => (
                    json!(200),
                    json!({ "Unavailable": { "reason": "SoftError" } }),
                ),
                Made::NotFound => (
                    json!(404),
                    json!({ "Unavailable": { "reason": "NotFound" } }),
                ),
            };
            let receipt = json!({
                "source_id": source,
                "requested_url": if *made == Made::Archive { original } else { url },
                "attempted_utc": STARTED + 1,
                "http_status": http,
                "outcome": outcome,
            });
            receipts.push((source, receipt));
        }

        let count = |made| outcomes.iter().filter(|each| **each == made).count();
        let usable = count(Made::Live) + count(Made::Archive);
        let held: Vec<String> = (0..outcomes.len())
            .filter(|&at| !outcomes[at].admitted())
            .map(id)
            .collect();
        let audit = json!({
            "verdict": "PassSelfVerified",
            "roster_digest_observed": sha256(roster.as_bytes()),
            "attempt_coverage_numerator": outcomes.len(),
            "attempt_coverage_denominator": outcomes.len(),
            "usable_vintage_numerator": usable,
            "usable_vintage_denominator": outcomes.len(),
            "live_count": count(Made::Live),
            "archived_substitute_count": count(Made::Archive),
            "unavailable_count": held.len(),
            "admitted_reverified_count": usable,
            "pending_targets": held,
            "findings": [],
        });
        Self {
            roster,
            receipts,
            blobs,
            terms,
            audit,
        }
    }

    /// The receipt of the source at `at`.
    fn receipt(&mut self, at: usize) -> &mut Value {
        &mut self.receipts[at].1
    }

    /// The stored documents, in which the run names every receipt as it now is.
    fn evidence(&self) -> Evidence {
        let receipts: Vec<Vec<u8>> = self
            .receipts
            .iter()
            .map(|(_, receipt)| receipt.to_string().into_bytes())
            .collect();
        let named: Vec<Value> = self
            .receipts
            .iter()
            .zip(&receipts)
            .map(|((source, _), raw)| json!({ "source_id": source, "receipt": sha256(raw) }))
            .collect();
        let run = json!({
            "schema": "fquarry.mirror_run.v1",
            "sequence": 2,
            "previous": sha256(b"the run before"),
            "span": {
                "kind": "Run",
                "roster_digest": sha256(self.roster.as_bytes()),
                "started_utc": STARTED,
                "ended_utc": STARTED + 100,
            },
            "receipts": named,
        });
        Evidence {
            roster: self.roster.clone().into_bytes(),
            run: run.to_string().into_bytes(),
            receipts,
            blobs: json!(self.blobs).to_string().into_bytes(),
            terms: json!(self.terms).to_string().into_bytes(),
            audit: self.audit.to_string().into_bytes(),
        }
    }

    fn frozen(&self) -> WireDigest {
        digest(&sha256(self.roster.as_bytes()))
    }

    fn judge(&self) -> Result<Capture, Refusal> {
        self.evidence().judge(&self.frozen())
    }

    /// What the whole check says: nothing, or the code and the broken rule.
    fn verdict(&self) -> Option<(&'static str, String)> {
        let evidence = self.evidence();
        evidence
            .judge(&self.frozen())
            .and_then(|capture| capture.pass(&evidence))
            .err()
            .map(|refusal| (refusal.code, refusal.because))
    }
}

fn digest(hex: &str) -> WireDigest {
    WireDigest::parse_hex(hex).unwrap()
}

fn refused(code: &'static str, because: &str) -> Option<(&'static str, String)> {
    Some((code, because.to_owned()))
}

#[test]
fn a_capture_is_assembled_from_its_receipts() {
    let draft = Draft::of(&EACH);
    let evidence = draft.evidence();
    let capture = draft.judge().unwrap();
    assert_eq!(draft.verdict(), None);
    assert_eq!(capture.run_digest, digest(&sha256(&evidence.run)));
    assert_eq!(capture.roster_digest, draft.frozen());
    assert_eq!((capture.sequence, capture.missing.len()), (2, 0));
    let sources: Vec<String> = capture
        .endpoints
        .iter()
        .map(|each| each.source_id.clone())
        .collect();
    assert_eq!(sources, (0..5).map(id).collect::<Vec<_>>());
}

#[test]
fn only_the_roster_that_was_frozen_is_judged() {
    let draft = Draft::of(&EACH);
    let because = "roster_is_not_the_frozen_one";
    // A roster of a later day with a run of its own is sound in itself, and it is still not the frozen one.
    let mut later = draft.clone();
    later.roster += "# one more line\n";
    let refusal = later.evidence().judge(&draft.frozen()).unwrap_err();
    assert_eq!(
        (refusal.code, refusal.because.as_str()),
        ("FQUARRY-REF-267", because)
    );
    // The frozen roster beside a run that captured another one.
    let mut mixed = later.evidence();
    mixed.roster = draft.roster.clone().into_bytes();
    assert_eq!(mixed.judge(&draft.frozen()).unwrap_err().because, because);
}

#[test]
fn attempts_and_usable_vintages_are_counted_apart() {
    let mut draft = Draft::of(&EACH);
    let coverage = |entries, attempted, usable| Coverage {
        entries,
        attempted,
        usable,
    };
    assert_eq!(draft.judge().unwrap().coverage(), coverage(5, 5, 2));
    // Without the receipt of an endpoint that gave nothing, only the attempts go down.
    draft.receipts.remove(2);
    let capture = draft.judge().unwrap();
    assert_eq!(capture.coverage(), coverage(5, 4, 2));
    assert_eq!(capture.missing, [id(2)]);
    assert_eq!(
        draft.verdict(),
        refused("FQUARRY-REF-233", "no_receipt: made.source_002")
    );
}

#[test]
fn an_audit_report_needs_both_figures_and_the_same_counts() {
    let mut merged = Draft::of(&EACH);
    let report = merged.audit.as_object_mut().unwrap();
    report.remove("usable_vintage_numerator");
    assert_eq!(
        merged.verdict(),
        refused("FQUARRY-REF-491", "not_an_audit_report")
    );
    for (field, value) in [
        ("usable_vintage_numerator", json!(3)),
        ("attempt_coverage_numerator", json!(4)),
        ("admitted_reverified_count", json!(1)),
        ("verdict", json!("Fail")),
        ("findings", json!([{}])),
        ("pending_targets", json!([])),
    ] {
        let mut other = Draft::of(&EACH);
        other.audit[field] = value;
        assert_eq!(
            other.verdict(),
            refused("FQUARRY-REF-233", "audit_counts_differently"),
            "{field}"
        );
    }
}

#[test]
fn the_status_table_has_one_row_per_endpoint() {
    let draft = Draft::of(&EACH);
    let capture = draft.judge().unwrap();
    let table: Vec<Value> = ["Live", "ArchivedSubstitute"]
        .into_iter()
        .chain(["Unavailable"; 3])
        .zip(&draft.receipts)
        .map(|(status, (source, receipt))| {
            json!([source, status, sha256(receipt.to_string().as_bytes())])
        })
        .collect();
    assert_eq!(capture.status_table(), json!(table));
    assert_eq!(capture.with_status(Status::ArchivedSubstitute), [id(1)]);
    assert_eq!(capture.unavailable_for(Failure::Timeout), [id(2)]);
    assert_eq!(capture.unavailable_for(Failure::SoftError), [id(3)]);

    // An endpoint without a file is held, and its row names no digest of one.
    let held = capture.endpoints[3].row();
    let receipt = sha256(draft.receipts[3].1.to_string().as_bytes());
    assert_eq!(
        held,
        json!({ "status": "Unavailable", "http": 200, "receipt": receipt, "reason": "SoftError", "lane": "held" })
    );
    let row = capture.endpoints[1].row();
    assert_eq!(row["content"], sha256(b"content 1"));
    assert_eq!(row["original_failure"], "NotFound");
    assert_eq!(row.get("lane"), None);
}

#[test]
fn a_receipt_for_an_endpoint_off_the_roster_is_refused() {
    let mut draft = Draft::of(&EACH);
    let mut receipt = draft.receipts[0].1.clone();
    receipt["source_id"] = json!("made.other");
    draft.receipts.push(("made.other".to_owned(), receipt));
    assert_eq!(
        draft.verdict(),
        refused("FQUARRY-REF-233", "not_on_the_roster: made.other")
    );
}

/// Each rule on a receipt, broken by itself. `at` is the source whose receipt changes.
#[test]
fn every_rule_on_a_receipt_has_its_own_refusal() {
    type Change = fn(&mut Draft);
    let rules: [(&str, &str, Change); 13] = [
        ("FQUARRY-REF-491", "not_a_receipt: made.source_001", |d| {
            let outcome = &mut d.receipt(1)["outcome"]["ArchivedSubstitute"];
            outcome.as_object_mut().unwrap().remove("original_failure");
        }),
        ("FQUARRY-REF-491", "not_a_receipt: made.source_002", |d| {
            // An unavailable endpoint that brings a file along.
            let snapshot = d.receipts[0].1["outcome"]["Live"].clone();
            d.receipt(2)["outcome"]["Unavailable"]["archive"] = snapshot;
        }),
        (
            "FQUARRY-REF-491",
            "status_contradicts_the_reason: made.source_003",
            |d| {
                d.receipt(3)["http_status"] = json!(404);
            },
        ),
        (
            "FQUARRY-REF-491",
            "outcome_does_not_fit_the_roster_entry: made.source_001",
            |d| {
                let snapshot = d.receipts[1].1["outcome"]["ArchivedSubstitute"]["archive"].clone();
                d.receipt(1)["outcome"] = json!({ "Live": snapshot });
            },
        ),
        (
            "FQUARRY-REF-491",
            "outcome_does_not_fit_the_roster_entry: made.source_001",
            |d| {
                let outcome = &mut d.receipt(1)["outcome"]["ArchivedSubstitute"];
                outcome["original_failure"] = json!("OriginalAvailable");
            },
        ),
        ("FQUARRY-REF-267", "another_address: made.source_000", |d| {
            d.receipt(0)["requested_url"] = json!("https://made.example/other");
        }),
        ("FQUARRY-REF-267", "content_differs: made.source_000", |d| {
            d.receipt(0)["outcome"]["Live"]["content_sha256"] = json!(sha256(b"other"));
        }),
        ("FQUARRY-REF-267", "content_differs: made.source_000", |d| {
            d.receipt(0)["outcome"]["Live"]["raw_bytes"] = json!(1);
        }),
        ("FQUARRY-REF-267", "terms_differ: made.source_000", |d| {
            d.receipt(0)["outcome"]["Live"]["terms_sha256"] = json!(sha256(b"other"));
        }),
        ("FQUARRY-REF-267", "terms_differ: made.source_000", |d| {
            // The terms have to be there before the file.
            d.terms.get_mut(&id(0)).unwrap()["captured_utc"] = json!(STARTED + 2);
        }),
        (
            "FQUARRY-REF-233",
            "attempt_outside_the_run: made.source_000",
            |d| {
                d.receipt(0)["attempted_utc"] = json!(STARTED - 1);
            },
        ),
        ("FQUARRY-REF-233", "second_receipt: made.source_000", |d| {
            d.receipts.push(d.receipts[0].clone());
        }),
        ("FQUARRY-REF-233", "file_without_an_admitted_receipt", |d| {
            let other = sha256(b"other");
            d.blobs
                .insert(other.clone(), json!({ "bytes": 5, "sha256": other }));
        }),
    ];
    for (code, because, change) in rules {
        let mut draft = Draft::of(&EACH);
        change(&mut draft);
        assert_eq!(draft.verdict(), refused(code, because));
    }
}

#[test]
fn a_receipt_must_be_the_one_that_the_run_names() {
    let draft = Draft::of(&EACH);
    let mut evidence = draft.evidence();
    // The same receipt with a space at its end.
    evidence.receipts[4].push(b' ');
    let refusal = evidence.judge(&draft.frozen()).unwrap_err();
    assert_eq!(
        (refusal.code, refusal.because.as_str()),
        (
            "FQUARRY-REF-267",
            "not_the_receipt_of_the_run: made.source_004"
        )
    );
}

#[test]
fn the_evidence_holds_digests_and_nothing_of_a_file() {
    let mut draft = Draft::of(&EACH);
    let blob = draft.blobs.values_mut().next().unwrap();
    blob["content"] = json!("content 0");
    assert_eq!(
        draft.verdict(),
        refused("FQUARRY-REF-491", "not_only_digests")
    );
}

#[test]
fn a_capture_that_never_saw_an_outcome_does_not_pass() {
    for (left_out, name) in [
        (Made::Live, "Live"),
        (Made::Archive, "ArchivedSubstitute"),
        (Made::Timeout, "Timeout"),
        (Made::SoftError, "SoftError"),
    ] {
        let others: Vec<Made> = EACH.into_iter().filter(|each| *each != left_out).collect();
        assert_eq!(
            Draft::of(&others).verdict(),
            refused("FQUARRY-REF-233", &format!("outcome_not_exercised: {name}"))
        );
    }
}

fn outcomes() -> impl Strategy<Value = Vec<Made>> {
    prop::collection::vec(prop::sample::select(EACH.to_vec()), 1..=200)
}

/// A capture with each outcome at least once, so that only the change under test can make it fail.
fn complete() -> impl Strategy<Value = Vec<Made>> {
    prop::collection::vec(prop::sample::select(EACH.to_vec()), 0..=195).prop_map(|mut more| {
        more.extend(EACH);
        more
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// For any roster and any subset of its receipts: attempts are receipts over entries, usable vintages are
    /// admitted files over entries, and neither figure leaves 0 to 1.
    #[test]
    fn prop_both_coverages_follow_from_the_receipts(
        (outcomes, kept) in outcomes().prop_flat_map(|made| {
            let kept = prop::collection::vec(any::<bool>(), made.len());
            (Just(made), kept)
        }),
    ) {
        let mut draft = Draft::of(&outcomes);
        let mut kept_here = kept.iter();
        draft.receipts.retain(|_| *kept_here.next().unwrap());
        let coverage = draft.judge().unwrap().coverage();
        let attempted = kept.iter().filter(|kept| **kept).count();
        let usable = outcomes.iter().zip(&kept).filter(|(made, kept)| made.admitted() && **kept).count();
        prop_assert_eq!(coverage, Coverage { entries: outcomes.len(), attempted, usable });
        prop_assert!(coverage.usable <= coverage.attempted && coverage.attempted <= coverage.entries);
    }

    /// Any complete capture passes. Without any one receipt, with one for another endpoint, or with another digest
    /// for any one admitted file, it is refused.
    #[test]
    fn prop_one_change_to_the_receipts_is_refused(
        outcomes in complete(),
        pick in any::<prop::sample::Index>(),
    ) {
        let sound = Draft::of(&outcomes);
        prop_assert_eq!(sound.verdict(), None);

        let at = pick.index(outcomes.len());
        let mut omitted = sound.clone();
        omitted.receipts.remove(at);
        prop_assert_eq!(
            omitted.verdict(),
            refused("FQUARRY-REF-233", &format!("no_receipt: {}", id(at)))
        );

        let mut added = sound.clone();
        let other = id(outcomes.len());
        let mut receipt = added.receipts[at].1.clone();
        receipt["source_id"] = json!(other);
        added.receipts.insert(at, (other.clone(), receipt));
        prop_assert_eq!(
            added.verdict(),
            refused("FQUARRY-REF-233", &format!("not_on_the_roster: {other}"))
        );

        let files: Vec<usize> = (0..outcomes.len()).filter(|&at| outcomes[at].admitted()).collect();
        let at = files[pick.index(files.len())];
        let mut changed = sound;
        let outcome = &mut changed.receipt(at)["outcome"];
        let snapshot = if outcomes[at] == Made::Live {
            &mut outcome["Live"]
        } else {
            &mut outcome["ArchivedSubstitute"]["archive"]
        };
        snapshot["content_sha256"] = json!(sha256(b"other"));
        prop_assert_eq!(
            changed.verdict(),
            refused("FQUARRY-REF-267", &format!("content_differs: {}", id(at)))
        );
    }
}
