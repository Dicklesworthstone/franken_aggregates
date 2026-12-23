#![forbid(unsafe_code)]
//! INT-SLICE-001 to 005 at M0 (BD-054), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `xtask::external_case` describes the options, and `--cut` says which slice it is. INT-SLICE-001 also needs
//! `--archives`, the folder that `tests/e2e/bd-054.sh` makes of one captured file: `store/`, which `fquarry-ingest
//! adopt` wrote, and `inputs.json` with the digest of its adoption record. The other slices run on worlds built into
//! `xtask::slices`. Each case reports one value of its slice. What it has to be is in the slice's `stage.json`, which
//! `derive_stages.py` derives from `cases.toml`; this program does not read either.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_core::data_contract::table_claim::TableFinding;
use fquarry_wire::WireDigest;
use fquarry_wire::corpus::sha256_wire_digest;
use fquarry_wire::fa_intent::FaIntentEnvelope;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use xtask::external_case::{self, Cases, Finding, Options};
use xtask::slices::{
    CapturedRecord, M0_SLICE_NEGATIVE_CONTROLS, SliceError, compute_real_build_digest,
    m0_slice_roster, run_int_slice_001, run_int_slice_002, run_int_slice_003, run_int_slice_004,
    run_int_slice_005, run_slice_negative_control, validate_slice_link_order,
};

const NANOS_PER_DAY: i128 = 86_400_000_000_000;
const MODES: [&str; 5] = [
    "int-slice-001-m0-v1",
    "int-slice-002-m0-v1",
    "int-slice-003-m0-v1",
    "int-slice-004-m0-v1",
    "int-slice-005-m0-v1",
];
/// The cases of each slice in the order of its links, then what it has to refuse.
const CASES: [&[&str]; 5] = [
    &[
        "captured-file",
        "claim",
        "changed-byte",
        "missing-file",
        "invented-record",
        "t2-no-notice",
        "t4-banned",
    ],
    &["mass", "ticket", "invoice", "outbox", "dry-on-wet"],
    &[
        "custody",
        "tickets",
        "open-alias",
        "adjustment",
        "outbox",
        "double-count",
        "partial-cycle",
    ],
    &[
        "regret",
        "counterexample",
        "evidence-request",
        "authority",
        "missing-witness",
        "missing-cost",
        "forged-residual",
    ],
    &[
        "fifo",
        "ready-first",
        "pair",
        "release",
        "dropped-arm",
        "swapped-cut",
        "wrong-key",
    ],
];

/// What one case read off its slice.
struct Reading {
    /// The link that the value comes from.
    link: &'static str,
    found: String,
    holds: bool,
    exit_code: i32,
    /// The slice's whole result, for people.
    result: Value,
}

impl Reading {
    /// `holds` is what else has to be true. Whether the slice ran all its links in order is added here.
    fn new<const N: usize>(
        link: &'static str,
        found: String,
        holds: bool,
        (result, links): &(impl Serialize, Vec<String>),
    ) -> Self {
        let in_order = m0_slice_roster(&slice_id::<N>())
            .is_some_and(|roster| validate_slice_link_order(&roster, links).is_ok());
        Self {
            link,
            found,
            holds: holds && in_order,
            exit_code: 0,
            result: json!({ "links": links, "slice": result }),
        }
    }
}

fn slice_id<const N: usize>() -> String {
    format!("INT-SLICE-00{N}")
}

/// `inputs.json`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inputs {
    source_id: String,
    receipt_sha256: WireDigest,
    adoption_sha256: WireDigest,
}

struct Slice<const N: usize> {
    build_digest: String,
    /// Only the first slice has one.
    archives: Option<PathBuf>,
}

impl<const N: usize> Cases for Slice<N> {
    const MODE: &'static str = MODES[N - 1];

    fn names(&self) -> Vec<String> {
        CASES[N - 1].iter().map(|&name| name.to_owned()).collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        if !CASES[N - 1].contains(&case) {
            return Err(format!("{} has no case `{case}`", slice_id::<N>()));
        }
        let control = format!("slice00{N}-{case}");
        let outcome = if M0_SLICE_NEGATIVE_CONTROLS.contains(&control.as_str()) {
            run_slice_negative_control(&control).map(|()| Reading {
                link: "none",
                found: "accepted".to_owned(),
                holds: false,
                exit_code: 0,
                result: Value::Null,
            })
        } else {
            match N {
                1 => self.public_claim(case)?,
                2 => parcel(case),
                3 => corrected_ticket(case),
                4 => decision_card(case),
                _ => paired_trial(case),
            }
        };
        Ok(self.finding(outcome))
    }
}

impl<const N: usize> Slice<N> {
    fn finding(&self, outcome: Result<Reading, SliceError>) -> Finding {
        let report = |link: &str, disposition: &str, result: Value| {
            json!({
                "slice_id": slice_id::<N>(),
                "build_digest": self.build_digest,
                "link": link,
                "disposition": disposition,
                "result": result,
            })
        };
        match outcome {
            Ok(reading) => Finding {
                exit_code: reading.exit_code,
                refusal_code: None,
                found: reading.found,
                holds: reading.holds,
                report: report(
                    reading.link,
                    if reading.holds {
                        "PassSelfVerified"
                    } else {
                        "Fail"
                    },
                    reading.result,
                ),
            },
            Err(refusal) => Finding {
                exit_code: refusal.exit_code.into(),
                refusal_code: Some(refusal.refusal_code.clone()),
                found: format!("refused at {}", refusal.failing_link),
                holds: true,
                report: report(&refusal.failing_link, "Refused", json!(refusal)),
            },
        }
    }

    /// The two controls work on a copy of the captured store: one byte of the file changed, or the file gone.
    fn public_claim(&self, case: &str) -> Result<Result<Reading, SliceError>, String> {
        let archives = self.archives.as_ref().ok_or("no archives")?;
        let inputs: Inputs = serde_json::from_slice(&read(&archives.join("inputs.json"))?)
            .map_err(|e| format!("inputs.json: {e}"))?;
        let adoption = Path::new("adoptions")
            .join(&inputs.source_id)
            .join(format!("{}.json", inputs.receipt_sha256.as_str()));
        let store = archives.join("store");
        let adopted = read(&store.join(&adoption))?;
        if sha256_wire_digest(&adopted) != inputs.adoption_sha256 {
            return Err("the adoption record is not the one that inputs.json names".to_owned());
        }
        let mut captured = CapturedRecord {
            store,
            receipt: inputs.receipt_sha256,
        };
        let ran = match run_int_slice_001(Some(&captured)) {
            Ok(ran) => ran,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let claim = &ran.0.claim;
        let source = &claim.source;
        Ok(Ok(match case {
            "captured-file" => Reading::new::<N>(
                "mirror-cas-store",
                format!(
                    "receipt {}, file {}, terms {}, {}",
                    source.receipt_sha256.as_str(),
                    source.content_sha256.as_str(),
                    source.terms_sha256.as_str(),
                    word(&json!(source.licence)["tier"]),
                ),
                !source.synthetic,
                &ran,
            ),
            "claim" => {
                let estimate = claim
                    .findings
                    .iter()
                    .any(|finding| matches!(finding, TableFinding::EstimatedByPublisher { .. }));
                let support: Vec<_> = claim.support.iter().map(String::as_str).collect();
                Reading::new::<N>(
                    "typed-claim",
                    format!(
                        "{} {} from {}, {} {}, {}{}, day {}, first available {}",
                        claim.value.value(),
                        word(&json!(claim.unit)),
                        claim
                            .method
                            .printed_in
                            .as_deref()
                            .unwrap_or("no other unit"),
                        support.join(" "),
                        claim.period.as_deref().unwrap_or("no period"),
                        word(&json!(claim.evidence)),
                        if estimate { " estimate" } else { "" },
                        claim.as_of.as_nanos().div_euclid(NANOS_PER_DAY),
                        word(&json!(claim.first_available)),
                    ),
                    claim.method.rows_used == 1,
                    &ran,
                )
            }
            control => {
                let copy = tempfile::tempdir().map_err(|e| format!("no temporary folder: {e}"))?;
                let file = Path::new("objects").join(source.content_sha256.as_str());
                let mut bytes = read(&captured.store.join(&file))?;
                write(&copy.path().join(&adoption), &adopted)?;
                for (folder, digest) in [
                    ("terms", &source.terms_sha256),
                    ("rows", &source.rows_sha256),
                ] {
                    let part = Path::new(folder).join(digest.as_str());
                    write(
                        &copy.path().join(&part),
                        &read(&captured.store.join(&part))?,
                    )?;
                }
                if control == "changed-byte" {
                    let middle = bytes.len() / 2;
                    bytes[middle] ^= 1;
                    write(&copy.path().join(&file), &bytes)?;
                }
                captured.store = copy.path().to_owned();
                return Ok(run_int_slice_001(Some(&captured))
                    .map(|ran| Reading::new::<N>("none", "accepted".to_owned(), false, &ran)));
            }
        }))
    }
}

fn parcel(case: &str) -> Result<Reading, SliceError> {
    let ran = run_int_slice_002()?;
    let slice = &ran.0;
    let read = |link, found, holds| Reading::new::<2>(link, found, holds, &ran);
    Ok(match case {
        "mass" => read(
            "fixture-slate-mass",
            format!(
                "{} wet, {} dry, {} water",
                slice.wet_st, slice.dry_st, slice.water_st
            ),
            slice.mass_conserved_exact,
        ),
        "ticket" => read(
            "reservation-and-ticket",
            format!("{} left in the lot", slice.remaining_physical_centi_st),
            !slice.retry_added_second_effect && slice.conflict_refused,
        ),
        "invoice" => read(
            "invoice-event",
            format!("{} cents", slice.invoice_minor_units.value()),
            true,
        ),
        _ => {
            let (found, effect) = outbox(&slice.fa_outbox_intent);
            read(
                "fa-outbox-intent",
                found,
                effect["effect_key"] == slice.reservation_effect_key.as_str()
                    && slice.fa_outbox_intent.effects == slice.reservation_effect_key
                    && slice.fa_outbox_intent.source_root == slice.journal_tip_digest,
            )
        }
    })
}

fn corrected_ticket(case: &str) -> Result<Reading, SliceError> {
    let ran = run_int_slice_003()?;
    let slice = &ran.0;
    let read = |link, found, holds| Reading::new::<3>(link, found, holds, &ran);
    Ok(match case {
        "custody" => read(
            "ticket-correction-cell",
            format!(
                "{} in the lot, {} reserved",
                slice.custody_physical_after_correction_centi_st,
                slice.custody_reserved_after_correction_centi_st
            ),
            slice.original_kept_in_journal,
        ),
        "tickets" => read(
            "population-reconciliation",
            format!(
                "{}, then {}",
                slice.initial_population_centi_st, slice.reconciled_population_centi_st
            ),
            true,
        ),
        "open-alias" => {
            let bounded = &slice.aliased_tickets;
            Reading {
                exit_code: bounded.exit_code.into(),
                ..read(
                    "population-reconciliation",
                    format!("{} to {}", bounded.lower_centi_st, bounded.upper_centi_st),
                    bounded.reasons.len() == 1,
                )
            }
        }
        "adjustment" => read(
            "invoice-adjustment",
            format!(
                "{} and {} are {} cents",
                slice.initial_cash_minor_units.value(),
                slice.adjustment_minor_units.value(),
                slice.net_cash_minor_units.value()
            ),
            true,
        ),
        _ => {
            let intent = &slice.adjustment_fa_intent;
            let (found, effect) = outbox(intent);
            read(
                "net-cash-outbox",
                found,
                // The correction is an occurrence of its own, and it names the ticket that it corrects.
                effect["occurrence"] == "occ:s3:tkt-2-rev2"
                    && effect["supersedes_transition"] == "tr:tkt-2"
                    && intent.source_root == slice.custody_journal_tip_digest,
            )
        }
    })
}

/// The amount and the book status of an intent, and its whole body.
fn outbox(intent: &FaIntentEnvelope) -> (String, Value) {
    let body: Value = serde_json::from_str(&intent.intent_body).unwrap_or_default();
    let amount = if body["amount_minor_units"].is_null() {
        &body["adjustment_minor_units"]
    } else {
        &body["amount_minor_units"]
    };
    let found = format!(
        "{} {} cents, {}",
        word(amount),
        word(&body["currency"]),
        word(&body["book_status"])
    );
    (found, body)
}

fn decision_card(case: &str) -> Result<Reading, SliceError> {
    let ran = run_int_slice_004()?;
    let card = &ran.0.card;
    let read = |link, found, holds| Reading::new::<4>(link, found, holds, &ran);
    let evidence = &card.evidence_cost;
    Ok(match case {
        "regret" => read(
            "ka-agg-26-regret",
            format!(
                "{} cents without the test, {} with it, {} less",
                card.evaluation.no_test_worst_state_regret.minor_units(),
                card.evaluation
                    .test_then_act_worst_state_expected_regret
                    .minor_units(),
                evidence.value_of_evidence.minor_units()
            ),
            evidence.prior_interval.is_none(),
        ),
        "counterexample" => {
            let worlds: Vec<_> = card
                .evidence
                .compatible_witnesses
                .iter()
                .filter(|witness| witness.compatible_with_observations)
                .map(|witness| {
                    format!(
                        "{} {} cents",
                        witness.world_state_id,
                        witness.loss_or_payoff.minor_units()
                    )
                })
                .collect();
            read("decision-card-validate", worlds.join(", "), true)
        }
        "evidence-request" => read(
            "decision-card-validate",
            format!(
                "{} cents, right {} of the time",
                evidence
                    .cost
                    .as_ref()
                    .map_or("no price".to_owned(), |cost| cost.minor_units().to_string()),
                evidence.accuracy
            ),
            true,
        ),
        _ => read(
            "decision-card-validate",
            if card.authority.confers_side_effect_authority {
                "authority"
            } else {
                "none"
            }
            .to_owned(),
            json!(card.authority.no_claim_flags)
                .as_object()
                .is_some_and(|flags| !flags.is_empty() && flags.values().all(|flag| flag == false)),
        ),
    })
}

fn paired_trial(case: &str) -> Result<Reading, SliceError> {
    let ran = run_int_slice_005()?;
    let slice = &ran.0;
    let read = |link, found, holds| Reading::new::<5>(link, found, holds, &ran);
    let minutes = |minutes: i64| format!("{minutes} truck-minutes");
    let of_the_pair = |cut: &str| cut == slice.paired_cut_id;
    let (fifo, ready_first) = (&slice.fifo_arm, &slice.ready_first_arm);
    Ok(match case {
        "fifo" => read(
            "paired-arms-execute",
            minutes(fifo.total_waiting_truck_minutes),
            of_the_pair(&fifo.paired_cut_id),
        ),
        "ready-first" => read(
            "paired-arms-execute",
            minutes(ready_first.total_waiting_truck_minutes),
            of_the_pair(&ready_first.paired_cut_id),
        ),
        "pair" => read(
            "paired-receipt-verify",
            minutes(slice.paired_delta_truck_minutes),
            slice.attested_score_delta_units > 0 && slice.auditor_replay_matched,
        ),
        _ => {
            let public = json!(slice).to_string();
            let sealed = ["load_a_ready", "load_b_ready", "READINESS_MARKER"]
                .iter()
                .filter(|word| public.contains(**word))
                .count();
            read(
                "paired-receipt-verify",
                format!("{sealed} sealed words in the public result"),
                slice.sealed_secrets_absent_from_release,
            )
        }
    })
}

/// A JSON text without its quotes, and any other JSON value as it is.
fn word(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("cannot read `{}`: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let folder = path.parent().ok_or("a path without a folder")?;
    fs::create_dir_all(folder)
        .and_then(|()| fs::write(path, bytes))
        .map_err(|e| format!("cannot write `{}`: {e}", path.display()))
}

fn slice<const N: usize>() -> ExitCode {
    let own: &[&str] = if N == 1 { &["--archives"] } else { &[] };
    let build = |options: &Options| compute_real_build_digest(&options.tree);
    external_case::run(own, |options| Slice::<N> {
        // Without the exported commit the report names no build. No answer depends on it.
        build_digest: build(&options).map_or_else(|e| e, |digest| digest.to_hex()),
        archives: options.own.first().map(PathBuf::from),
    })
}

fn main() -> ExitCode {
    let cut = std::env::args().skip_while(|word| word != "--cut").nth(1);
    match cut.as_deref() {
        Some("cut.m0.int_slice_001.v1") => slice::<1>(),
        Some("cut.m0.int_slice_002.v1") => slice::<2>(),
        Some("cut.m0.int_slice_003.v1") => slice::<3>(),
        Some("cut.m0.int_slice_004.v1") => slice::<4>(),
        Some("cut.m0.int_slice_005.v1") => slice::<5>(),
        _ => {
            eprintln!("`--cut` names none of cut.m0.int_slice_001.v1 to cut.m0.int_slice_005.v1");
            ExitCode::from(2)
        }
    }
}
