//! Synthetic cells with imported events for `tests/e2e/bd-059.01.sh` (BD-059.01, §13.7).
//!
//! `import_case decision FIXTURE DIR` builds the cells of the read controls and writes the four queries that
//! the script hands to `fquarry ledger show`. `import_case cut-off|resumed|reused|burst|long-history FIXTURE
//! DIR` imports into a cell under DIR. Each prints one JSON object: what the import brought, and how the
//! cut can be read at the first minute that the fixture asks for.
//!
//! The key of the source is made up here, so its signature proves nothing outside this fixture.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey};
use fquarry_core::ids::{EntityId, EvidenceCutId, SimRunId, SimWorldId, SupportId, WitnessRef};
use fquarry_core::time::AvailabilityBound;
use fquarry_ledger::cell::Cell;
use fquarry_ledger::import::{
    IMPORT_PART_SCHEMA, ImportPart, ImportSource, SignedPart, SourceEvent, import,
    read_imported_cut,
};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalTip};
use fquarry_ledger::read_cut::{CutSelector, FreshnessLimits, ReadCutRequest, ReadPurpose};
use fquarry_ledger::restore::DetachedSignature;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::hex::HexBytes;
use serde::Deserialize;
use serde_json::{Value, json};

type Done<T> = Result<T, Box<dyn Error>>;

const MINUTE: u32 = 60;
const SOURCE: &str = "synthetic:dispatch-export";
const SUPPORT: &str = "synthetic:dispatch";
const KEY: &str = "synthetic-collector-1";
/// Company, run, world and evidence cut of every cell here.
const CONTEXT: [&str; 4] = [
    "company:synthetic",
    "run:imports",
    "world:imports",
    "cut:imports",
];

#[derive(Deserialize)]
struct Fixture {
    decision: Decision,
    interrupted: Interrupted,
    burst: Load,
    long_history: Load,
}

#[derive(Deserialize)]
struct Decision {
    observed_minute: u32,
    available_minute: u32,
    admitted_minute: u32,
    asked_minutes: [u32; 2],
    max_age_minutes: u32,
    max_lag_minutes: u32,
}

#[derive(Deserialize)]
struct Interrupted {
    first: u32,
    through: u32,
    cut_off: Vec<u32>,
    resumed: Vec<u32>,
    reused: u32,
}

#[derive(Deserialize)]
struct Load {
    parts: u32,
    events_per_part: u32,
}

fn nanos(minutes: u32) -> u128 {
    u128::from(minutes) * u128::from(MINUTE) * 1_000_000_000
}

fn minute(at: u32) -> Done<AvailabilityBound> {
    Ok(AvailabilityBound::Witnessed {
        at: PosixNanos(i128::try_from(nanos(at))?),
        witness: WitnessRef::new("synthetic:clock")?,
    })
}

fn key() -> SigningKey {
    SigningKey::from_bytes(&[59; 32])
}

fn roster(fixture: &Fixture) -> Done<Vec<ImportSource>> {
    Ok(vec![ImportSource {
        source: EntityId::new(SOURCE)?,
        support: SupportId::new(SUPPORT)?,
        first: ExactU128(fixture.interrupted.first.into()),
        key_id: KEY.into(),
        public_key: HexBytes(key().verifying_key().to_bytes()),
    }])
}

fn open(root: &Path) -> Done<Cell> {
    let [company, run, world, cut] = CONTEXT;
    let (run, world) = (SimRunId::new(run)?, SimWorldId::new(world)?);
    let context = JournalContext::new(company, run, world, EvidenceCutId::new(cut)?)?;
    Ok(Cell::open(root, context, JournalLimits::default())?)
}

fn events(numbers: &[u32], what: &str) -> Vec<SourceEvent> {
    let event = |number: &u32| SourceEvent {
        number: ExactU128((*number).into()),
        corrects: None,
        content: json!({"ticket": number.to_string(), "event": what}),
    };
    numbers.iter().map(event).collect()
}

fn part(fixture: &Fixture, through: u32, events: Vec<SourceEvent>) -> Done<ImportPart> {
    Ok(ImportPart {
        schema: IMPORT_PART_SCHEMA.into(),
        synthetic: true,
        source: EntityId::new(SOURCE)?,
        export: EntityId::new("synthetic:export-1")?,
        support: SupportId::new(SUPPORT)?,
        through: Some(ExactU128(through.into())),
        observed_through: minute(fixture.decision.observed_minute)?,
        available_at: minute(fixture.decision.available_minute)?,
        events,
    })
}

/// What one import brought.
#[derive(Default)]
struct Brought {
    new: usize,
    repeated: usize,
    conflicts: Vec<String>,
    refusal: Option<(&'static str, u8)>,
}

fn bring(fixture: &Fixture, cell: &Cell, part: ImportPart) -> Done<Brought> {
    let signature = key().sign(&part.signing_preimage(KEY)?);
    let signature = DetachedSignature {
        algorithm: "ed25519".into(),
        key_id: KEY.into(),
        signature_hex: HexBytes(signature.to_bytes()).to_string(),
    };
    let admitted = minute(fixture.decision.admitted_minute)?;
    let signed = SignedPart { part, signature };
    let receipt = import(
        &mut cell.claim_writer()?,
        &roster(fixture)?,
        &signed,
        admitted,
    )?;
    let refusal = receipt.require_no_conflict().err();
    Ok(Brought {
        new: receipt.new,
        repeated: receipt.repeated,
        conflicts: receipt.conflicts.iter().map(u128::to_string).collect(),
        refusal: refusal.map(|error| (error.code(), error.exit_code())),
    })
}

/// The cell as it can be read for a decision at the first minute of the fixture.
fn shown(fixture: &Fixture, cell: &Cell, brought: &Brought) -> Done<Value> {
    let own = &fixture.decision;
    let support = SupportId::new(SUPPORT)?;
    let limits = FreshnessLimits {
        max_age_ns: nanos(own.max_age_minutes),
        max_processing_lag_ns: nanos(own.max_lag_minutes),
    };
    let request = ReadCutRequest {
        selector: CutSelector::Active,
        purpose: ReadPurpose::CurrentDecision,
        required: BTreeMap::from([(support.clone(), Some(limits))]),
        evaluated_at: minute(own.asked_minutes[0])?,
    };
    let (read, state) = read_imported_cut(cell, &roster(fixture)?, &request)?;
    let evidence = read.evidence();
    let seen = &evidence.supports()[&support];
    let coverage = &state.sources()[&EntityId::new(SOURCE)?];
    let range = |gap: &(u128, u128)| [gap.0.to_string(), gap.1.to_string()];
    Ok(json!({
        "schema": "fquarry.import-case.v1", "synthetic": true, "world": "Sim",
        "brought": {
            "new": brought.new.to_string(), "repeated": brought.repeated.to_string(),
            "conflicts": brought.conflicts,
        },
        "frames": read.journal().entries().len().to_string(),
        "events": coverage.events().count().to_string(),
        "missing": coverage.missing().to_string(),
        "gaps": coverage.gaps().len().to_string(),
        "first_gaps": coverage.gaps().iter().map(range).collect::<Vec<_>>(),
        "resume_at": coverage.resume_at().to_string(),
        "head": evidence.committed_head().map(JournalTip::digest),
        "freshness": format!("{:?}", evidence.freshness()),
        "degradation": evidence.degradation().map(|reason| format!("{reason:?}")),
        "age_ns": seen.age_ns.map(ExactU128),
        "processing_lag_ns": seen.processing_lag_ns.map(ExactU128),
        "refusal": brought.refusal.map(|own| own.0),
    }))
}

/// A cell with one event, and the query that asks for its head at `asked`.
fn query(fixture: &Fixture, root: &Path, asked: u32) -> Done<Value> {
    let own = &fixture.decision;
    let journal = open(root)?.read()?;
    let tip = journal.tip().ok_or("the cell has no head")?;
    let [cell, run, world, cut] = CONTEXT;
    let limit = |minutes| ExactU128(nanos(minutes));
    let limits = json!({
        "max_age_ns": limit(own.max_age_minutes), "max_processing_lag_ns": limit(own.max_lag_minutes),
    });
    Ok(json!({
        "schema": "fquarry.ledger-query.v1", "synthetic": true, "store": root,
        "cell": cell, "run": run, "world": world, "cut": cut,
        "expected_tip": {"digest": tip.digest(), "sequence": tip.sequence().to_string()},
        "imports": {
            "sources": roster(fixture)?, "evaluated_at": minute(asked)?,
            "required": BTreeMap::from([(SUPPORT, limits)]),
        },
    }))
}

fn decision(fixture: &Fixture, dir: &Path) -> Done<Value> {
    let first = fixture.interrupted.first;
    let known = part(fixture, first, events(&[first], "Synthetic"))?;
    let mut unknown = known.clone();
    unknown.observed_through = AvailabilityBound::Unknown;
    let (seen, unseen) = (dir.join("decision"), dir.join("unseen"));
    let cell = open(&seen)?;
    let brought = bring(fixture, &cell, known)?;
    bring(fixture, &open(&unseen)?, unknown)?;
    let [early, late] = fixture.decision.asked_minutes;
    for (name, root, asked) in [
        ("fresh", &seen, early),
        ("old", &seen, late),
        ("unknown", &unseen, early),
        ("history", &seen, early),
    ] {
        let text = serde_json::to_string_pretty(&query(fixture, root, asked)?)?;
        std::fs::write(dir.join(format!("{name}.json")), text)?;
    }
    shown(fixture, &cell, &brought)
}

/// `parts` parts of one export without a gap.
fn load(fixture: &Fixture, root: &Path, load: &Load) -> Done<(Value, u8)> {
    let cell = open(root)?;
    let mut total = Brought::default();
    let mut next = fixture.interrupted.first;
    for _ in 0..load.parts {
        let after = next + load.events_per_part;
        let numbers: Vec<u32> = (next..after).collect();
        let own = part(fixture, after - 1, events(&numbers, "Synthetic"))?;
        total.new += bring(fixture, &cell, own)?.new;
        next = after;
    }
    Ok((shown(fixture, &cell, &total)?, 0))
}

fn run(args: &[String]) -> Done<(Value, u8)> {
    let [case, fixture, dir] = args else {
        return Err("usage: import_case CASE FIXTURE DIR".into());
    };
    let fixture: Fixture = serde_json::from_slice(&std::fs::read(fixture)?)?;
    let dir = std::path::absolute(dir)?;
    let own = &fixture.interrupted;
    let numbered = match case.as_str() {
        "decision" => return Ok((decision(&fixture, &dir)?, 0)),
        "burst" => return load(&fixture, &dir.join("burst"), &fixture.burst),
        "long-history" => return load(&fixture, &dir.join("long-history"), &fixture.long_history),
        "cut-off" => events(&own.cut_off, "Synthetic"),
        "resumed" => events(&own.resumed, "Synthetic"),
        "reused" => events(&[own.reused], "SomethingElse"),
        _ => return Err(format!("unknown case {case}").into()),
    };
    let cell = open(&dir.join("interrupted"))?;
    let brought = bring(&fixture, &cell, part(&fixture, own.through, numbered)?)?;
    let exit = brought.refusal.map_or(0, |refusal| refusal.1);
    Ok((shown(&fixture, &cell, &brought)?, exit))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok((answer, exit)) => {
            println!("{answer}");
            ExitCode::from(exit)
        }
        Err(error) => {
            eprintln!("import_case: {error}");
            ExitCode::from(5)
        }
    }
}
