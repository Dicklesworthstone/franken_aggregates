#![forbid(unsafe_code)]
//! `gate_surf_02_case`: pre-built case runner for the BD-024 e2e scripts
//! (`tests/e2e/bd-024.01.sh`, `bd-024.02.sh` and `bd-024.03.sh`).
//!
//! Each subcommand runs ONE named case through the same library code that
//! `crates/fquarry-cli/tests/{gate_surf_02,domain_routes_bd024_02,gate_surf_01}.rs`
//! use (`fquarry_cli::{envelope, remedy, registry, catalog}`, `fquarry_wire`,
//! `fquarry_ledger`) and prints one JSON object on stdout. It never runs the
//! `fquarry` binary: the scripts run the shipped binary themselves and pass its
//! captured stdout, stderr and exit code to `check-envelope`.
//!
//! Exit codes:
//! - verdict cases (`prepare`, `roster-coverage`, `parity-rust`, `parity-verifier`,
//!   `read-cut-parity`, `check-envelope`): 0 only if the case holds, 8 otherwise;
//! - decision cases (`roster-member`, `decode-envelope`, `exact-decode`,
//!   `validate-next-action`, `remedy-parse`, `remedy-join`, `ref492-parity`,
//!   `registry-load`): 0 when the library accepts, 8 when it refuses, so the
//!   calling script's expected exit says which outcome is the passing one;
//! - 2 on a usage error and 5 on an I/O error.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_cli::catalog;
use fquarry_cli::envelope::{
    ENVELOPE_OUTPUT_BUDGET, PARITY_BODY_SCHEMA_V1, PARITY_SIGN_PURPOSE, ParityValuesBody,
    decode_rendered_line,
};
use fquarry_cli::registry::Registry;
use fquarry_cli::remedy::{
    Exit9RecoveryPin, RemedyScopeContext, active_completion_entries, check_m0_refusal_remedy_join,
    check_ref492_parity, filter_next_actions, validate_next_action,
};
use fquarry_core::contract::{
    ClaimScope, CountedActivityId, CountedMember, EvidenceClass, MeasurandFamily, MeasurandId,
    ObservationOperatorId, PopulationGrain, PopulationManifest, RestrictionId, SourceEvidence,
    SourceRecordId, ValueState,
};
use fquarry_core::ids::{
    CountedFlowId, DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, MethodEditionId,
    OccurrenceId, RevisionId, SimRunId, SimWorldId, SiteCalendarId, SupportId, UnitId, WitnessRef,
    WorldRef as CoreWorldRef,
};
use fquarry_core::money::ExactRatio as CoreRatio;
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
    JournalPosition, TemporalStamp,
};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalTip};
use fquarry_ledger::read_cut::{CutSelector, ObservationFreshness, ReadCutRequest, ReadPurpose};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::admit_reservation;
use fquarry_wire::canonical::{
    DEFAULT_PROTOCOL_DOMAIN_TAG, DecodeBudget, SignedJsonPayload, from_strict_json, to_jcs_bytes,
};
use fquarry_wire::envelope::{NextAction, decode_envelope_strict};
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WireError, WorldRef};
use serde::Deserialize;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const OK: u8 = 0;
const USAGE: u8 = 2;
const IO: u8 = 5;
const REFUSED: u8 = 8;

const USAGE_TEXT: &str = "usage: gate_surf_02_case <case> [args]; cases: prepare, roster-member, \
roster-coverage, check-envelope, decode-envelope, flag-names, exact-decode, parity-rust, \
parity-verifier, validate-next-action, filter-next-actions, remedy-parse, remedy-join, \
ref492-parity, registry-load, completion-entries, read-cut-parity";

struct Fail(u8, String);
type Out = Result<(u8, Value), Fail>;

fn io_fail(ctx: &str, e: impl Display) -> Fail {
    Fail(IO, format!("{ctx}: {e}"))
}

fn refuse(ctx: &str, e: impl Display) -> Fail {
    Fail(REFUSED, format!("{ctx}: {e}"))
}

fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn req<'a>(args: &'a [String], name: &str) -> Result<&'a str, Fail> {
    opt(args, name).ok_or_else(|| Fail(USAGE, format!("missing required `{name} <value>`")))
}

fn all<'a>(args: &'a [String], name: &str) -> Vec<&'a str> {
    args.iter()
        .enumerate()
        .filter(|(_, a)| *a == name)
        .filter_map(|(i, _)| args.get(i + 1).map(String::as_str))
        .collect()
}

fn has(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn read(path: &str) -> Result<Vec<u8>, Fail> {
    fs::read(path).map_err(|e| io_fail(&format!("read `{path}`"), e))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), Fail> {
    fs::write(path, bytes).map_err(|e| io_fail(&format!("write `{}`", path.display()), e))
}

fn write_json(
    dir: &Path,
    name: &str,
    v: &Value,
    files: &mut BTreeMap<String, String>,
) -> Result<(), Fail> {
    let path = dir.join(name);
    write(&path, &serde_json::to_vec(v).map_err(|e| io_fail(name, e))?)?;
    files.insert(name.to_owned(), path.display().to_string());
    Ok(())
}

fn verdict(checks: Vec<(String, bool)>, mut report: Value) -> (u8, Value) {
    let failed: Vec<&String> = checks
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(n, _)| n)
        .collect();
    let holds = failed.is_empty();
    report["holds"] = json!(holds);
    report["failed"] = json!(failed);
    report["checks"] = json!(
        checks
            .iter()
            .map(|(n, ok)| json!({"check": n, "ok": ok}))
            .collect::<Vec<_>>()
    );
    (if holds { OK } else { REFUSED }, report)
}

fn wire_refusal(e: &WireError) -> (u8, Value) {
    // A refusal never reports success: exit 0 or 1 from a decoder error maps to 8.
    let exit = if e.exit_code <= 1 {
        REFUSED
    } else {
        e.exit_code
    };
    (
        exit,
        json!({"accepted": false, "code": e.code, "exit": e.exit_code, "message": e.message}),
    )
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hex_decode(s: &str) -> Result<Vec<u8>, Fail> {
    if !s.len().is_multiple_of(2) {
        return Err(refuse("hex", "odd length"));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| refuse("hex", e)))
        .collect()
}

fn world_arg(args: &[String]) -> Result<WorldRef, Fail> {
    WorldRef::parse_tag(req(args, "--world")?).map_err(|e| Fail(USAGE, e.message))
}

fn rejection_kind(debug: &str) -> String {
    debug
        .split([' ', '(', '{'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

// ---------------------------------------------------------------------------
// Fixture builders (same values as the Rust tests that own them)
// ---------------------------------------------------------------------------

/// `gate_surf_02.rs::incomplete_time_cut_input` and the inline `time cut` input of
/// `domain_routes_bd024_02.rs`, which differ only in identifiers and digests.
fn time_cut_input(ids: (&str, &str, &str, &str, &str), head_ch: char, source_ch: char) -> Value {
    let (run, world, known_witness, calendar, avail_witness) = ids;
    let head = WireDigest::parse_hex(&head_ch.to_string().repeat(64)).unwrap();
    let pos = JournalPosition {
        sequence: ExactU128(0),
        frame: head.clone(),
    };
    serde_json::to_value(fquarry_cli::basis::TimeInput {
        schema: "fquarry.time-query.v1".into(),
        synthetic: true,
        cut: EvidenceCutFields {
            world: CoreWorldRef::Sim(SimRunId::new(run).unwrap(), SimWorldId::new(world).unwrap()),
            valid_at: PosixNanos(15),
            known_at: AvailabilityBound::Witnessed {
                at: PosixNanos(16),
                witness: WitnessRef::new(known_witness).unwrap(),
            },
            recorded_head: head,
            calendar: SiteCalendarId::new(calendar).unwrap(),
            source_cut: WireDigest::parse_hex(&source_ch.to_string().repeat(64)).unwrap(),
            completeness: CutCompleteness::Unknown,
        },
        stamp: Some(TemporalStamp {
            valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).unwrap(),
            observed_at: PosixNanos(11),
            first_available: AvailabilityBound::Witnessed {
                at: PosixNanos(12),
                witness: WitnessRef::new(avail_witness).unwrap(),
            },
            recorded_at: pos.clone(),
        }),
        membership: vec![pos],
    })
    .unwrap()
}

/// `domain_routes_bd024_02.rs::make_claim_payload`.
fn make_claim_payload(amount: i128, restricted: bool) -> Value {
    let world = CoreWorldRef::Sim(
        SimRunId::new("bd024-02-run").unwrap(),
        SimWorldId::new("bd024-02-world").unwrap(),
    );
    let cut = EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(15),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(40),
            witness: WitnessRef::new("synthetic-time-witness").unwrap(),
        },
        recorded_head: WireDigest::parse_hex(&"a".repeat(64)).unwrap(),
        calendar: SiteCalendarId::new("synthetic-calendar").unwrap(),
        source_cut: WireDigest::parse_hex(&"b".repeat(64)).unwrap(),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("synthetic-coverage").unwrap(),
        },
    })
    .unwrap();
    let scope = ClaimScope {
        world,
        cut: cut.id().clone(),
        measurand: MeasurandId::new("custody-mass").unwrap(),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("synthetic-scale").unwrap(),
        },
        method_edition: MethodEditionId::new("synthetic-method").unwrap(),
        support: SupportId::new("synthetic-shift").unwrap(),
        counted_flow: CountedFlowId::new("external-shipped").unwrap(),
        basis: QtyBasis {
            unit: TonUnit::Short,
            state: MassState::OvenDry,
            denominator: TonDenominator::ShippedExternal,
        },
    };
    let population = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::CustodyEvent,
        members: vec![CountedMember {
            activity: CountedActivityId::new("ticket-1").unwrap(),
            revision: RevisionId::new("ticket-1-v1").unwrap(),
            supersedes: None,
        }],
    };
    let mut restrictions = BTreeSet::new();
    if restricted {
        restrictions.insert(RestrictionId::new("tenant-private-scope").unwrap());
    }
    let evidence = SourceEvidence {
        record: SourceRecordId::new("synthetic-ticket-source").unwrap(),
        class: EvidenceClass::Measured,
        restrictions,
    };
    json!({
        "schema": "fquarry.claim-query.v1",
        "synthetic": true,
        "cut": cut,
        "claims": [{
            "scope": scope,
            "evidence": evidence,
            "value": {
                "kind": "Numeric",
                "quantity": Qty::with_basis(CoreRatio::from_integer(amount), scope.basis),
                "expected_population": population.digest().unwrap(),
                "population": population,
                "state": ValueState::Known,
            }
        }],
        "recipe": null,
    })
}

/// One committed reservation frame (`domain_routes_bd024_02.rs::make_populated_cell`
/// with `prefix = "bd024-02"`, `occurrence = "reserve-1"`, `amount = 40`;
/// `gate_surf_02.rs::build_tampered_ledger_input` with `"synthetic"`, `"tamper-occ"`, `25`).
fn populated_cell(
    store: &Path,
    prefix: &str,
    occurrence: &str,
    amount: u128,
) -> (ReservationConfig, JournalTip) {
    let context = JournalContext::new(
        "synthetic-company",
        SimRunId::new(&format!("{prefix}-run")).unwrap(),
        SimWorldId::new(&format!("{prefix}-world")).unwrap(),
        EvidenceCutId::new(&format!("{prefix}-cut")).unwrap(),
    )
    .unwrap();
    let config = ReservationConfig::new(
        context.clone(),
        ReservationScope {
            asset: EntityId::new("synthetic-site").unwrap(),
            support: SupportId::new("synthetic-shift").unwrap(),
            interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1000)).unwrap(),
        },
        vec![
            ResourceSpec::new(
                "stock",
                UnitId::new("dry-short-ton").unwrap(),
                "one-dry-short-ton",
                100,
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let cell = Cell::open(store, context, JournalLimits::default()).unwrap();
    let request = config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new(occurrence).unwrap(),
                effect: DomainEffectKey::new("shipment").unwrap(),
                transition: EffectTransitionKey::new("reserve").unwrap(),
                phase: EffectPhase::Reserved,
                predecessor: None,
            },
            PosixNanos(100),
            ReservationOperation::Reserve {
                amounts: BTreeMap::from([("stock".to_owned(), ExactU128(amount))]),
            },
            DecodeBudget::standard(),
        )
        .unwrap();
    let committed = cell
        .claim_writer()
        .unwrap()
        .commit(None, &request, |history, req| {
            admit_reservation(
                &config,
                history,
                req,
                ReservationLimits::default(),
                DecodeBudget::standard(),
            )
        })
        .unwrap();
    (config, committed.tip)
}

/// `domain_routes_bd024_02.rs::ledger_query_json`.
fn ledger_query_json(store: &Path, config: &ReservationConfig, tip: &JournalTip) -> Value {
    json!({
        "schema": "fquarry.ledger-query.v1",
        "synthetic": true,
        "store": store,
        "cell": "synthetic-company",
        "run": "bd024-02-run",
        "world": "bd024-02-world",
        "cut": "bd024-02-cut",
        "expected_tip": {
            "digest": tip.digest(),
            "sequence": ExactU128(u128::from(tip.sequence())),
        },
        "reservation": {
            "scope": config.scope(),
            "expected_configuration": config.digest(),
            "authorized": false,
            "resources": [{
                "id": "stock",
                "unit": "dry-short-ton",
                "quantum": "one-dry-short-ton",
                "opening": "100",
            }],
        },
    })
}

fn case_prepare(args: &[String]) -> Out {
    let out = PathBuf::from(req(args, "--out-dir")?);
    fs::create_dir_all(&out).map_err(|e| io_fail("create --out-dir", e))?;
    let mut files = BTreeMap::new();

    let unit = catalog::unit_example();
    let mut wrong_support = unit.clone();
    wrong_support["moisture"]["bridge"]["card"]["support"] = json!("wrong-support-scale");
    let mut reality = unit.clone();
    reality["world"] = json!({"Reality": "public-cut"});
    reality["synthetic"] = json!(false);
    write_json(&out, "unit_example.json", &unit, &mut files)?;
    write_json(&out, "unit_wrong_support.json", &wrong_support, &mut files)?;
    write_json(&out, "unit_non_sim_world.json", &reality, &mut files)?;
    let surf02_ids = (
        "surf02-run",
        "surf02-world",
        "synthetic-time",
        "surf02-cal",
        "synthetic-avail",
    );
    write_json(
        &out,
        "time_cut_incomplete_surf02.json",
        &time_cut_input(surf02_ids, '1', '2'),
        &mut files,
    )?;
    let bd02_ids = ("t-run", "t-world", "synthetic-w", "t-cal", "synthetic-a");
    write_json(
        &out,
        "time_cut_incomplete_bd024_02.json",
        &time_cut_input(bd02_ids, '3', '4'),
        &mut files,
    )?;
    write_json(
        &out,
        "claim_admitted.json",
        &make_claim_payload(75, false),
        &mut files,
    )?;
    write_json(
        &out,
        "claim_restricted.json",
        &make_claim_payload(999, true),
        &mut files,
    )?;

    // GATE-SURF-02 exit-8 class: tampered stored journal object (`build_tampered_ledger_input`).
    let tampered_dir = out.join("tampered");
    fs::create_dir_all(&tampered_dir).map_err(|e| io_fail("create tampered dir", e))?;
    let tampered_store = tampered_dir.join("tampered-cell");
    let (_, tampered_tip) = populated_cell(&tampered_store, "synthetic", "tamper-occ", 25);
    let tampered_object = tampered_store
        .join("objects")
        .join(tampered_tip.digest().as_str());
    write(&tampered_object, b"corrupt")?;
    let tampered_query = json!({
        "schema": "fquarry.ledger-query.v1",
        "synthetic": true,
        "store": tampered_store,
        "cell": "synthetic-company",
        "run": "synthetic-run",
        "world": "synthetic-world",
        "cut": "synthetic-cut",
        "expected_tip": {
            "digest": tampered_tip.digest(),
            "sequence": ExactU128(u128::from(tampered_tip.sequence())),
        },
        "reservation": null,
    });
    write_json(
        &out,
        "ledger_tampered_query.json",
        &tampered_query,
        &mut files,
    )?;

    // BD-024.02 ledger cells: one for show/trace/verify/replay and the stale-head control,
    // one that the script corrupts for the REF-232 control.
    let mut cells = serde_json::Map::new();
    for name in ["ledger_ok", "ledger_corrupt"] {
        let dir = out.join(name);
        fs::create_dir_all(&dir).map_err(|e| io_fail("create ledger dir", e))?;
        let store = dir.join("cell");
        let (config, tip) = populated_cell(&store, "bd024-02", "reserve-1", 40);
        write_json(
            &out,
            &format!("{name}_query.json"),
            &ledger_query_json(&store, &config, &tip),
            &mut files,
        )?;
        cells.insert(
            name.to_owned(),
            json!({"store": store, "tip": tip.digest().as_str(), "sequence": tip.sequence()}),
        );
    }

    Ok((
        OK,
        json!({
            "files": files,
            "cells": cells,
            "tampered": {"store": tampered_store, "tip": tampered_tip.digest().as_str(),
                         "object": tampered_object},
        }),
    ))
}

// ---------------------------------------------------------------------------
// GATE-SURF-02 frozen exit-class roster (`gate_surf_02.rs::load_frozen_roster`)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExitClassRoster {
    schema: String,
    milestone: String,
    gate: String,
    classes: Vec<ExitClassEntry>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ExitClassEntry {
    exit: u8,
    route: String,
    fixture_id: String,
    expected_code: Option<String>,
    description: String,
}

fn load_class_roster(path: &str) -> Result<ExitClassRoster, Fail> {
    let roster: ExitClassRoster =
        serde_json::from_slice(&read(path)?).map_err(|e| refuse("parse exit-class roster", e))?;
    if roster.schema != "fquarry.gate-surf-02.roster.v1"
        || roster.milestone != "M0"
        || roster.gate != "GATE-SURF-02"
        || roster.classes.len() != 9
    {
        return Err(refuse(
            "exit-class roster",
            "schema/milestone/gate/9-class header mismatch",
        ));
    }
    Ok(roster)
}

fn case_roster_member(args: &[String]) -> Out {
    let roster = load_class_roster(req(args, "--roster")?)?;
    let exit: u8 = req(args, "--exit")?
        .parse()
        .map_err(|e| Fail(USAGE, format!("--exit: {e}")))?;
    let route = req(args, "--route")?;
    let fixture_id = req(args, "--fixture-id")?;
    match roster
        .classes
        .iter()
        .find(|c| c.exit == exit && c.route == route && c.fixture_id == fixture_id)
    {
        Some(entry) => Ok((OK, json!({"member": true, "entry": entry}))),
        None => Ok((
            REFUSED,
            json!({"member": false, "reason": format!(
                "out-of-roster example rejected: exit={exit}, route=`{route}`, fixture_id=`{fixture_id}`")}),
        )),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservedClass {
    fixture_id: String,
    route: String,
    observed_exit: u8,
    /// The envelope's `refusal.code`.
    refusal_code: Option<String>,
    /// `refusal.code`, else the first degrade code (the test's observed code).
    observed_code: Option<String>,
}

fn case_roster_coverage(args: &[String]) -> Out {
    let roster = load_class_roster(req(args, "--roster")?)?;
    let observed: Vec<ObservedClass> = serde_json::from_slice(&read(req(args, "--observed")?)?)
        .map_err(|e| refuse("parse --observed", e))?;
    let refusals = catalog::refusals().map_err(|e| refuse("App. I.3 refusal table", e))?;
    let mut checks = Vec::new();
    for entry in &roster.classes {
        let hits: Vec<&ObservedClass> = observed
            .iter()
            .filter(|o| o.fixture_id == entry.fixture_id && o.route == entry.route)
            .collect();
        let id = &entry.fixture_id;
        checks.push((format!("{id}: observed exactly once"), hits.len() == 1));
        let Some(hit) = hits.first() else { continue };
        checks.push((
            format!("{id}: exit {}", entry.exit),
            hit.observed_exit == entry.exit,
        ));
        // `gate_surf_02.rs`: no refusal for the exit-0 class; otherwise the refusal or
        // first degrade code equals the roster's expected code.
        let code_holds = match &entry.expected_code {
            None => hit.refusal_code.is_none(),
            Some(_) => hit.observed_code == entry.expected_code,
        };
        checks.push((format!("{id}: code"), code_holds));
        if let Some(code) = &entry.expected_code {
            let registered = refusals.get(code).map(|row| row.exit);
            checks.push((
                format!("{id}: App. I.3 exit of {code} equals class"),
                registered == Some(entry.exit),
            ));
        }
    }
    let exits: BTreeSet<u8> = observed.iter().map(|o| o.observed_exit).collect();
    checks.push((
        "observed exits are exactly {0, 2..=9}".to_owned(),
        exits == BTreeSet::from([0, 2, 3, 4, 5, 6, 7, 8, 9]),
    ));
    checks.push((
        "no observation outside the roster".to_owned(),
        observed.len() == roster.classes.len(),
    ));
    Ok(verdict(
        checks,
        json!({"classes": roster.classes.len(), "exits": exits}),
    ))
}

// ---------------------------------------------------------------------------
// Reference decoding of shipped-CLI output and envelope mutations
// ---------------------------------------------------------------------------

fn case_check_envelope(args: &[String]) -> Out {
    let stdout = read(req(args, "--stdout")?)?;
    let stderr = read(req(args, "--stderr")?)?;
    let rc: i32 = req(args, "--rc")?
        .parse()
        .map_err(|e| Fail(USAGE, format!("--rc: {e}")))?;
    let expect_code = opt(args, "--expect-code").unwrap_or("any");
    let mut checks = vec![
        ("stderr is empty".to_owned(), stderr.is_empty()),
        ("exit 1 is never produced".to_owned(), rc != 1),
    ];
    let (env, canonical) = match decode_rendered_line(&stdout) {
        Ok(v) => v,
        Err(e) => {
            checks.push((
                format!("strict FMT-ENV-1 decode ({}: {})", e.code, e.message),
                false,
            ));
            return Ok(verdict(checks, json!({"decoded": false})));
        }
    };
    let observed_code = env
        .refusal
        .as_ref()
        .map(|r| r.code.clone())
        .or_else(|| env.warnings.first().map(|w| w.code.clone()));
    checks.push((
        "process exit equals envelope exit".to_owned(),
        rc == i32::from(env.exit.as_u8()),
    ));
    checks.push((
        "no-claim flags are all false".to_owned(),
        env.flags == NoClaimFlags::FALSE,
    ));
    match expect_code {
        "any" => {}
        "none" => checks.push(("no refusal".to_owned(), env.refusal.is_none())),
        code => checks.push((
            format!("refusal or first degrade code is {code}"),
            observed_code.as_deref() == Some(code),
        )),
    }
    if has(args, "--registry-exit") {
        let refusals = catalog::refusals().map_err(|e| refuse("App. I.3 refusal table", e))?;
        if let Some(code) = &observed_code {
            checks.push((
                format!("App. I.3 exit of {code} equals envelope exit"),
                refusals.get(code).map(|r| r.exit) == Some(env.exit.as_u8()),
            ));
        }
    }
    if let Some(path) = opt(args, "--canonical-out") {
        write(Path::new(path), &canonical)?;
    }
    let report = json!({
        "decoded": true,
        "exit": env.exit.as_u8(),
        "status": env.status,
        "verb": env.verb,
        "world": env.world,
        "refusal_code": env.refusal.as_ref().map(|r| r.code.clone()),
        "observed_code": observed_code,
        "warning_codes": env.warnings.iter().map(|w| w.code.clone()).collect::<Vec<_>>(),
        "next_actions": env.next_actions,
        "mandate": env.mandate,
        "committed_head": env.as_of.committed_head,
        "completeness": env.as_of.completeness,
        "freshness_lag_ms": env.as_of.freshness_lag_ms,
        "canonical_blake3": blake3::hash(&canonical).to_hex().to_string(),
    });
    Ok(verdict(checks, report))
}

fn case_decode_envelope(args: &[String]) -> Out {
    let bytes = read(req(args, "--file")?)?;
    Ok(
        match decode_envelope_strict::<Value>(&bytes, ENVELOPE_OUTPUT_BUDGET) {
            Ok(_) => (OK, json!({"accepted": true})),
            Err(e) => wire_refusal(&e),
        },
    )
}

fn roundtrip<T: DeserializeOwned + Serialize>(raw: &[u8]) -> Result<String, WireError> {
    let (value, _): (T, _) = from_strict_json(raw, DecodeBudget::standard())?;
    let jcs = to_jcs_bytes(&value, DecodeBudget::standard())?;
    Ok(String::from_utf8_lossy(&jcs).into_owned())
}

fn case_exact_decode(args: &[String]) -> Out {
    let kind = req(args, "--kind")?;
    let raw = req(args, "--raw")?.as_bytes();
    let result = match kind {
        "i128" => roundtrip::<ExactI128>(raw),
        "u128" => roundtrip::<ExactU128>(raw),
        "ratio" => roundtrip::<ExactRatio>(raw),
        "posix-nanos" => roundtrip::<PosixNanos>(raw),
        other => return Err(Fail(USAGE, format!("unknown --kind `{other}`"))),
    };
    Ok(match result {
        Ok(jcs) => (OK, json!({"accepted": true, "kind": kind, "jcs": jcs})),
        Err(e) => wire_refusal(&e),
    })
}

// ---------------------------------------------------------------------------
// Signed-byte parity (`gate_surf_02.rs::gate_surf_02_signed_byte_parity_across_rust_js_and_verifier`)
// ---------------------------------------------------------------------------

fn reordered_transport() -> String {
    format!(
        r#"{{
          "purpose": "{PARITY_SIGN_PURPOSE}",
          "body": {{
            "unicode_nfd": "café",
            "unicode_nfc": "café",
            "unit_ratio_u128_max": {{ "num": "1", "den": "340282366920938463463374607431768211455" }},
            "synthetic_timestamp_ns": "9007199254740993",
            "u128_max": "340282366920938463463374607431768211455",
            "i128_max": "170141183460469231731687303715884105727",
            "i128_min": "-170141183460469231731687303715884105728",
            "unsafe_js_int": "9007199254740993",
            "max_safe_int": "9007199254740991",
            "schema": "{PARITY_BODY_SCHEMA_V1}"
          }},
          "schema": "{PARITY_BODY_SCHEMA_V1}",
          "codec": "rfc8785-jcs-v1"
        }}"#
    )
}

fn case_parity_rust(args: &[String]) -> Out {
    let out = PathBuf::from(req(args, "--out-dir")?);
    fs::create_dir_all(&out).map_err(|e| io_fail("create --out-dir", e))?;
    let body = ParityValuesBody::canonical_m0();
    let (jcs, preimage, digest) = body
        .canonical_preimage()
        .map_err(|e| refuse("canonical preimage", e))?;
    // Deterministic synthetic signing key for the parity fixture (never production custody).
    let signing_key = SigningKey::from_bytes(&[0x42u8; 32]);
    let verifying_key = signing_key.verifying_key();
    let sig: Signature = signing_key.sign(&preimage);
    let transport = reordered_transport();
    let mut checks = vec![(
        "Rust strict Ed25519 verification".to_owned(),
        verifying_key.verify_strict(&preimage, &sig).is_ok(),
    )];
    match ParityValuesBody::decode_signed_strict(transport.as_bytes()) {
        Ok((redecoded, re_jcs)) => {
            checks.push((
                "permitted key reordering and escaping yield identical JCS".to_owned(),
                re_jcs == jcs,
            ));
            checks.push((
                "distinct Unicode scalar sequences stay distinct".to_owned(),
                redecoded.body.unicode_nfc != redecoded.body.unicode_nfd,
            ));
        }
        Err(e) => checks.push((format!("reordered transport decodes ({})", e.code), false)),
    }
    write(&out.join("jcs.bin"), &jcs)?;
    write(&out.join("preimage.bin"), &preimage)?;
    let fixture = json!({
        "domain_tag": DEFAULT_PROTOCOL_DOMAIN_TAG,
        "transport_json": transport,
        "expected_jcs_hex": hex_encode(&jcs),
        "expected_preimage_hex": hex_encode(&preimage),
        "public_key_hex": hex_encode(&verifying_key.to_bytes()),
        "signature_hex": hex_encode(&sig.to_bytes()),
    });
    let fixture_path = out.join("parity_fixture.json");
    write(
        &fixture_path,
        &serde_json::to_vec(&fixture).map_err(|e| io_fail("fixture", e))?,
    )?;
    Ok(verdict(
        checks,
        json!({
            "fixture": fixture_path,
            "jcs": out.join("jcs.bin"),
            "preimage": out.join("preimage.bin"),
            "preimage_blake3": digest.as_str(),
            "public_key_hex": hex_encode(&verifying_key.to_bytes()),
        }),
    ))
}

fn case_parity_verifier(args: &[String]) -> Out {
    let fixture: Value = serde_json::from_slice(&read(req(args, "--fixture")?)?)
        .map_err(|e| refuse("parse --fixture", e))?;
    let field = |name: &str| -> Result<String, Fail> {
        fixture[name]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| refuse("fixture", format!("missing string `{name}`")))
    };
    let transport = field("transport_json")?;
    let vk_bytes: [u8; 32] = hex_decode(&field("public_key_hex")?)?
        .try_into()
        .map_err(|_| refuse("public_key_hex", "expected 32 bytes"))?;
    let sig_bytes: [u8; 64] = hex_decode(&field("signature_hex")?)?
        .try_into()
        .map_err(|_| refuse("signature_hex", "expected 64 bytes"))?;
    let vk = VerifyingKey::from_bytes(&vk_bytes).map_err(|e| refuse("public key", e))?;
    let sig = Signature::from_bytes(&sig_bytes);

    let (redecoded, re_jcs) = ParityValuesBody::decode_signed_strict(transport.as_bytes())
        .map_err(|e| refuse("strict decode of transport", e))?;
    let preimage = redecoded
        .signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET)
        .map_err(|e| refuse("signing preimage", e))?;
    if let Some(path) = opt(args, "--jcs-out") {
        write(Path::new(path), &re_jcs)?;
    }
    let body = redecoded.body.clone();
    let mut altered_body = body.clone();
    altered_body.unsafe_js_int = ExactU128(9_007_199_254_740_992);
    let (_, altered_body_preimage, _) = altered_body
        .canonical_preimage()
        .map_err(|e| refuse("altered body preimage", e))?;
    let altered_schema = SignedJsonPayload::new(
        "fquarry.surf02.altered.v1",
        PARITY_SIGN_PURPOSE,
        body.clone(),
    )
    .and_then(|p| p.signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET))
    .map_err(|e| refuse("altered schema preimage", e))?;
    let altered_purpose =
        SignedJsonPayload::new(PARITY_BODY_SCHEMA_V1, "different-purpose", body.clone())
            .and_then(|p| p.signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET))
            .map_err(|e| refuse("altered purpose preimage", e))?;

    let checks = vec![
        (
            "fixture domain tag is the pinned protocol tag".to_owned(),
            field("domain_tag")? == DEFAULT_PROTOCOL_DOMAIN_TAG,
        ),
        (
            "recomputed JCS equals Rust JCS".to_owned(),
            hex_encode(&re_jcs) == field("expected_jcs_hex")?,
        ),
        (
            "recomputed preimage equals Rust preimage".to_owned(),
            hex_encode(&preimage) == field("expected_preimage_hex")?,
        ),
        (
            "distinct Unicode scalar sequences stay distinct".to_owned(),
            body.unicode_nfc != body.unicode_nfd,
        ),
        (
            "strict Ed25519 signature verifies".to_owned(),
            vk.verify_strict(&preimage, &sig).is_ok(),
        ),
        (
            "altered signed body rejected".to_owned(),
            vk.verify_strict(&altered_body_preimage, &sig).is_err(),
        ),
        (
            "altered schema rejected".to_owned(),
            vk.verify_strict(&altered_schema, &sig).is_err(),
        ),
        (
            "altered purpose rejected".to_owned(),
            vk.verify_strict(&altered_purpose, &sig).is_err(),
        ),
    ];
    Ok(verdict(
        checks,
        json!({"preimage_blake3": blake3::hash(&preimage).to_hex().to_string()}),
    ))
}

// ---------------------------------------------------------------------------
// G-NEXT-1, registry join, 492 parity, completion (`gate_surf_01.rs`)
// ---------------------------------------------------------------------------

fn scope_context(args: &[String]) -> Result<RemedyScopeContext, Fail> {
    let world = world_arg(args)?;
    let mut ctx = if has(args, "--public-read-only") {
        RemedyScopeContext::public_read_only(world)
    } else {
        RemedyScopeContext::for_world(world)
    };
    for r in all(args, "--hide-ref") {
        ctx.hidden_refs.insert(r.to_owned());
    }
    for r in all(args, "--disable-route") {
        ctx.disabled_routes.insert(r.to_owned());
    }
    if let Some(occ) = opt(args, "--pin-occurrence") {
        ctx.exit9_pin = Some(Exit9RecoveryPin::sim_m0(
            occ,
            opt(args, "--pin-cell").map(str::to_owned),
        ));
    }
    Ok(ctx)
}

fn embedded_registry() -> Result<Registry, Fail> {
    Registry::embedded().map_err(|e| refuse("embedded registry", e))
}

fn case_validate_next_action(args: &[String]) -> Out {
    let action: NextAction = serde_json::from_slice(&read(req(args, "--action")?)?)
        .map_err(|e| Fail(USAGE, format!("--action is not a NextAction: {e}")))?;
    let ctx = scope_context(args)?;
    let registry = embedded_registry()?;
    Ok(match validate_next_action(&registry, &action, &ctx) {
        Ok(accepted) => (OK, json!({"accepted": true, "argv": accepted.argv})),
        Err(rejection) => {
            let debug = format!("{rejection:?}");
            (
                REFUSED,
                json!({"accepted": false, "rejection_kind": rejection_kind(&debug),
                       "rejection": debug, "message": rejection.to_string()}),
            )
        }
    })
}

fn case_filter_next_actions(args: &[String]) -> Out {
    let actions: Vec<NextAction> = serde_json::from_slice(&read(req(args, "--actions")?)?)
        .map_err(|e| Fail(USAGE, format!("--actions is not a NextAction list: {e}")))?;
    let ctx = scope_context(args)?;
    let candidates = actions.len();
    let permitted = filter_next_actions(&embedded_registry()?, actions, &ctx);
    Ok((
        OK,
        json!({"candidates": candidates,
               "permitted": permitted.iter().map(|a| a.argv.clone()).collect::<Vec<_>>()}),
    ))
}

fn case_remedy_parse(args: &[String]) -> Out {
    let split = args
        .iter()
        .position(|a| a == "--")
        .ok_or_else(|| Fail(USAGE, "remedy-parse needs `-- ARGV...`".into()))?;
    let argv: Vec<String> = args[split + 1..].to_vec();
    let parse_only = has(&args[..split], "--parse-only");
    let registry = embedded_registry()?;
    Ok(match registry.parse(&argv) {
        Ok(parsed) => {
            let reachable = registry
                .find(&parsed.id)
                .is_some_and(|verb| verb.handler_available);
            let code = if parse_only || reachable { OK } else { REFUSED };
            (
                code,
                json!({"parsed": true, "id": parsed.id, "handler_available": reachable}),
            )
        }
        Err(e) => (REFUSED, json!({"parsed": false, "error": e})),
    })
}

fn case_remedy_join(args: &[String]) -> Out {
    let registry = embedded_registry()?;
    let mut refusals = catalog::refusals().map_err(|e| refuse("refusal table", e))?;
    if let Some(code) = opt(args, "--plant-code") {
        let remedy = req(args, "--plant-remedy")?;
        refusals
            .get_mut(code)
            .ok_or_else(|| Fail(USAGE, format!("--plant-code `{code}` is not registered")))?
            .remedy = remedy.to_owned();
    }
    Ok(match check_m0_refusal_remedy_join(&registry, &refusals) {
        Ok(report) => (
            OK,
            json!({"joined": true, "total_refusals": report.total_refusals,
                   "m0_remedies_checked": report.m0_remedies_checked,
                   "contextual_cell_remedies": report.contextual_cell_remedies,
                   "checked_codes": report.checked_codes}),
        ),
        Err(failures) => (
            REFUSED,
            json!({"joined": false, "failures": failures.iter().map(|f| json!({
                "code": f.code, "remedy": f.remedy, "detail": f.detail})).collect::<Vec<_>>()}),
        ),
    })
}

fn case_ref492_parity(args: &[String]) -> Out {
    let mut refusals = catalog::refusals().map_err(|e| refuse("refusal table", e))?;
    if let Some(exit) = opt(args, "--plant-exit") {
        refusals
            .get_mut("FQUARRY-REF-492")
            .ok_or_else(|| refuse("refusal table", "FQUARRY-REF-492 absent"))?
            .exit = exit
            .parse()
            .map_err(|e| Fail(USAGE, format!("--plant-exit: {e}")))?;
    }
    Ok(match check_ref492_parity(&refusals) {
        Ok(()) => (OK, json!({"parity": true})),
        Err(reason) => (REFUSED, json!({"parity": false, "reason": reason})),
    })
}

fn case_registry_load(args: &[String]) -> Out {
    let mut verbs = include_str!("../../../registries/verbs.toml").to_owned();
    let scope = include_str!("../../../registries/scope.toml");
    if let Some(alias) = opt(args, "--extra-alias") {
        let target = req(args, "--alias-target")?;
        let safe = |s: &str| {
            s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '_' | '-'))
        };
        if !safe(alias) || !safe(target) {
            return Err(Fail(
                USAGE,
                "alias and target allow [A-Za-z0-9 ._-] only".into(),
            ));
        }
        verbs.push_str(&format!(
            "\n[[aliases]]\nalias = \"{alias}\"\ntarget_verb = \"{target}\"\nactive = true\n"
        ));
    }
    Ok(match Registry::from_toml(&verbs, scope) {
        Ok(registry) => (
            OK,
            json!({"loaded": true, "active_verbs": registry.verbs().len()}),
        ),
        Err(e) => (REFUSED, json!({"loaded": false, "error": e})),
    })
}

fn case_completion_entries() -> Out {
    Ok((OK, json!(active_completion_entries(&embedded_registry()?))))
}

// ---------------------------------------------------------------------------
// BD-009 ReadCutEvidence parity (`domain_routes_bd024_02.rs::check_read_cut_evidence_parity`)
// ---------------------------------------------------------------------------

fn check_read_cut_evidence_parity(
    route_data: &Value,
    expected_freshness: ObservationFreshness,
    expected_head_digest: &str,
) -> Result<(), String> {
    let ev = &route_data["read_evidence"];
    let observed_freshness = ev["freshness"]
        .as_str()
        .ok_or("missing read_evidence.freshness")?;
    let expected_str = format!("{expected_freshness:?}");
    if observed_freshness != expected_str {
        return Err(format!(
            "ReadCutEvidence freshness mismatch: expected `{expected_str}`, observed `{observed_freshness}`"
        ));
    }
    let observed_head = ev["committed_head"]["digest"]
        .as_str()
        .ok_or("missing read_evidence.committed_head.digest")?;
    if observed_head != expected_head_digest {
        return Err(format!(
            "ReadCutEvidence committed_head mismatch: expected `{expected_head_digest}`, observed `{observed_head}`"
        ));
    }
    if !ev["objective"].is_null() {
        return Err("ReadCutEvidence.objective must stay null at M0".into());
    }
    Ok(())
}

fn case_read_cut_parity(args: &[String]) -> Out {
    let store = PathBuf::from(req(args, "--store")?);
    let tip = req(args, "--tip")?;
    let ctx = JournalContext::new(
        "synthetic-company",
        SimRunId::new("bd024-02-run").unwrap(),
        SimWorldId::new("bd024-02-world").unwrap(),
        EvidenceCutId::new("bd024-02-cut").unwrap(),
    )
    .map_err(|e| refuse("journal context", format!("{e:?}")))?;
    let cell = Cell::open_existing(&store, ctx, JournalLimits::default())
        .map_err(|e| refuse("open existing cell", format!("{e:?}")))?;
    let lib_snap = cell
        .read_cut(
            &ReadCutRequest {
                selector: CutSelector::Active,
                purpose: ReadPurpose::CurrentDecision,
                required: BTreeMap::new(),
                evaluated_at: AvailabilityBound::Unknown,
            },
            None,
        )
        .map_err(|e| refuse("BD-009 read_cut", format!("{e:?}")))?;
    let lib_freshness = lib_snap.evidence().freshness();
    let (env, _) = decode_rendered_line(&read(req(args, "--route-out")?)?)
        .map_err(|e| refuse("strict decode of route output", e))?;
    let mut data = env.data.clone().unwrap_or(Value::Null);
    if let Some(forged) = opt(args, "--forge-freshness") {
        data["read_evidence"]["freshness"] = json!(forged);
    }
    let parity = check_read_cut_evidence_parity(&data, lib_freshness, tip);
    let checks = vec![
        (
            "envelope as_of.committed_head equals the committed tip".to_owned(),
            env.as_of.committed_head.as_deref() == Some(tip),
        ),
        (
            format!(
                "field-by-field BD-009 ReadCutEvidence parity{}",
                parity
                    .as_ref()
                    .err()
                    .map(|e| format!(": {e}"))
                    .unwrap_or_default()
            ),
            parity.is_ok(),
        ),
    ];
    Ok(verdict(
        checks,
        json!({"library_freshness": format!("{lib_freshness:?}"),
               "route_freshness": data["read_evidence"]["freshness"],
               "forged": opt(args, "--forge-freshness")}),
    ))
}

fn run(args: &[String]) -> Out {
    let Some(case) = args.first() else {
        return Err(Fail(USAGE, USAGE_TEXT.into()));
    };
    let rest = &args[1..];
    match case.as_str() {
        "prepare" => case_prepare(rest),
        "roster-member" => case_roster_member(rest),
        "roster-coverage" => case_roster_coverage(rest),
        "check-envelope" => case_check_envelope(rest),
        "decode-envelope" => case_decode_envelope(rest),
        "flag-names" => Ok((OK, json!(NoClaimFlags::flag_names()))),
        "exact-decode" => case_exact_decode(rest),
        "parity-rust" => case_parity_rust(rest),
        "parity-verifier" => case_parity_verifier(rest),
        "validate-next-action" => case_validate_next_action(rest),
        "filter-next-actions" => case_filter_next_actions(rest),
        "remedy-parse" => case_remedy_parse(rest),
        "remedy-join" => case_remedy_join(rest),
        "ref492-parity" => case_ref492_parity(rest),
        "registry-load" => case_registry_load(rest),
        "completion-entries" => case_completion_entries(),
        "read-cut-parity" => case_read_cut_parity(rest),
        other => Err(Fail(USAGE, format!("unknown case `{other}`; {USAGE_TEXT}"))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (code, report) = match run(&args) {
        Ok(v) => v,
        Err(Fail(code, msg)) => (code, json!({"error": msg})),
    };
    println!("{report}");
    ExitCode::from(code)
}
