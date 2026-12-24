#![forbid(unsafe_code)]
//! GATE-LEDGER-01 M0 (BD-008) for `tests/e2e/lib/battery.sh` and for the verifier's rerun. `xtask::external_case`
//! describes the options, and the inputs are in `gate-ledger-01/cases.toml`.
//!
//! Each case opens a ledger cell of its own and sends it the requests of the fixture, with the reservation rules that
//! production uses. Then it reads the journal back and says which answer each request got, what is left of the stock,
//! and which frame is the head. An interrupted request is recovered from the disk and sent again. The case ends with
//! the exit code of the last refusal on the way.

use std::cell::Cell as Counter;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EvidenceCutId, OccurrenceId, SimRunId, SimWorldId, UnitId,
};
use fquarry_ledger::cas::{CasStore, ExchangeExpectation, StoreLimits};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, StoredDisposition};
use fquarry_ledger::fault::{BoundaryFaultHook, PublicationBoundary, StorageFailure};
use fquarry_ledger::journal::{JournalContext, JournalLimits, JournalTip, VerifiedJournal};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceSpec,
};
use fquarry_ledger::reservation_cell::{admit_reservation, replay_reservations};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use serde::Deserialize;
use serde_json::{Value, json};
use xtask::canonical::to_canonical_json_string;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-ledger-01/cases.toml";
const BUDGET: DecodeBudget = DecodeBudget::standard();

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    scope: Scope,
    resource: ReservationScope,
    stock: Stock,
    exchange: Exchange,
    requests: BTreeMap<String, Request>,
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    cell: String,
    run: SimRunId,
    world: SimWorldId,
    cut: EvidenceCutId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stock {
    id: String,
    unit: UnitId,
    quantum: String,
    opening: ExactU128,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Exchange {
    purpose: String,
    producer: String,
    source_access: String,
    body: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    occurrence: OccurrenceId,
    effect: DomainEffectKey,
    transition: EffectTransitionKey,
    phase: EffectPhase,
    predecessor: Option<EffectTransitionKey>,
    at: PosixNanos,
    tons: ExactU128,
}

/// The fixture says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    sends: Vec<String>,
    stop: Option<PublicationBoundary>,
    #[serde(default)]
    exchange: bool,
    #[serde(default)]
    reopen: bool,
}

fn text(error: impl Display) -> String {
    error.to_string()
}

fn refusal(exit: u8, code: &str) -> String {
    format!("{exit} {code}")
}

/// What a reader says of a stored file with one changed bit. Afterwards the file is as it was.
fn with_a_changed_bit(path: &Path, read: impl Fn() -> Option<String>) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut changed = bytes.clone();
    changed[bytes.len() / 2] ^= 1;
    fs::write(path, changed).map_err(text)?;
    let said = read();
    fs::write(path, bytes).map_err(text)?;
    Ok(said.unwrap_or_else(|| "accepted".into()))
}

/// The ledger cell of one case, as its only client sees it.
struct Client<'a> {
    given: &'a Given,
    rules: ReservationConfig,
    cell: Cell,
    /// The last head that the client was told.
    tip: Option<JournalTip>,
    /// How often a request got as far as the reservation rules.
    admissions: Counter<u32>,
    /// The first receipt for each transition.
    first: BTreeMap<&'a EffectTransitionKey, StoredDisposition>,
    /// What came back, one line per request or recovery.
    answers: Vec<String>,
    refused: Option<(u8, &'static str)>,
    holds: bool,
}

impl<'a> Client<'a> {
    fn open(given: &'a Given, dir: &Path) -> Result<Self, String> {
        let stock = &given.stock;
        let opening = stock.opening.value();
        let spec = ResourceSpec::new(&stock.id, stock.unit.clone(), &stock.quantum, opening);
        let resources = vec![spec.map_err(text)?];
        let context = given.context()?;
        let rules = ReservationConfig::new(context.clone(), given.resource.clone(), resources);
        Ok(Self {
            given,
            rules: rules.map_err(text)?,
            cell: Cell::open(dir, context, JournalLimits::default()).map_err(text)?,
            tip: None,
            admissions: Counter::new(0),
            first: BTreeMap::new(),
            answers: Vec::new(),
            refused: None,
            holds: true,
        })
    }

    fn request(&self, given: &Request) -> Result<EffectRequest, String> {
        let amounts = BTreeMap::from([(self.given.stock.id.clone(), given.tons)]);
        let operation = match given.phase {
            EffectPhase::Reserved => ReservationOperation::Reserve { amounts },
            EffectPhase::Fulfilled => ReservationOperation::Fulfil { amounts },
            other => return Err(format!("the fixture has no {other:?} request")),
        };
        let identity = EffectIdentity {
            occurrence: given.occurrence.clone(),
            effect: given.effect.clone(),
            transition: given.transition.clone(),
            phase: given.phase,
            predecessor: given.predecessor.clone(),
        };
        let request = self.rules.request(identity, given.at, operation, BUDGET);
        request.map_err(text)
    }

    /// Send a request through a writer of its own, which `stop` interrupts, and write down the answer.
    fn send(&mut self, name: &str, stop: Option<&BoundaryFaultHook>) -> Result<(), String> {
        let given = self.given.requests.get(name);
        let given = given.ok_or_else(|| format!("no request `{name}`"))?;
        let request = self.request(given)?;
        let mut writer = self.cell.claim_writer().map_err(text)?;
        let admit = |journal: &VerifiedJournal, request: &EffectRequest| {
            self.admissions.set(self.admissions.get() + 1);
            let limits = ReservationLimits::default();
            admit_reservation(&self.rules, journal, request, limits, BUDGET)
        };
        let answer = match stop {
            Some(stop) => writer.commit_with_fault_hook(self.tip.as_ref(), &request, admit, stop),
            None => writer.commit(self.tip.as_ref(), &request, admit),
        };
        let said = match answer {
            Ok(committed) => {
                let receipt = committed.result;
                let said = format!("{:?} {:?}", committed.kind, receipt.disposition);
                // A repeated effect gets the very receipt of the first time.
                let first = self.first.entry(&given.transition);
                self.holds &= *first.or_insert_with(|| receipt.clone()) == receipt;
                self.tip = Some(committed.tip);
                said
            }
            Err(error) => {
                self.refused = Some((error.exit_code(), error.code()));
                self.holds &= writer.is_suspended() == stop.is_some();
                refusal(error.exit_code(), error.code())
            }
        };
        self.answers.push(format!("{name}: {said}"));
        Ok(())
    }

    /// Interrupt a request at `boundary`, recover the cell from the disk, and send the request again.
    fn interrupted(
        &mut self,
        name: &str,
        boundary: PublicationBoundary,
        dir: &Path,
    ) -> Result<(), String> {
        let hook = BoundaryFaultHook::new(boundary, StorageFailure::ProcessCrash);
        self.send(name, Some(&hook))?;
        // Until somebody recovers the cell, it answers nobody.
        let closed = self.cell.read().err().map(|error| error.exit_code());
        self.holds &= hook.fired_at(boundary) && closed == Some(9);

        let given = &self.given.requests[name];
        let context = self.given.context()?;
        let recovered = Cell::open_for_recovery(dir, context, JournalLimits::default())
            .and_then(|cell| cell.recover_occurrence_guarded(&given.occurrence, |_| Ok(())))
            .map_err(text)?;
        // If the journal has the effect already, then the request has to get this receipt when it comes again.
        let stored = match recovered.result {
            Some(receipt) => {
                let stored = format!("{:?}", receipt.disposition);
                self.first.insert(&given.transition, receipt);
                stored
            }
            None => "nothing stored".into(),
        };
        let selection = recovered.selection;
        self.answers
            .push(format!("recovered: {selection:?}, {stored}"));

        // The client still has the head from before, as after any lost answer.
        self.send(name, None)
    }

    /// The stock and the journal, as the cell has them now.
    fn state(&self, before: Option<&JournalTip>) -> Result<Value, String> {
        let journal = self.cell.read().map_err(text)?;
        let limits = ReservationLimits::default();
        let state = replay_reservations(&self.rules, &journal, limits, BUDGET).map_err(text)?;
        let stock = state.balance(&self.given.stock.id).ok_or("no stock")?;
        let entries = journal.entries().iter();
        Ok(json!({
            "opening": self.given.stock.opening,
            "physical": ExactU128(stock.physical),
            "reserved": ExactU128(stock.reserved),
            "free": ExactU128(stock.free),
            "tickets": state.ticket_count(),
            "frames": journal.entries().len(),
            "effects": entries.filter(|entry| entry.applies_effect()).count(),
            "head": journal.tip().map(|tip| tip.digest().as_str()),
            "head_moved": journal.tip() != before,
        }))
    }
}

impl Given {
    fn open(tree: &Path) -> Result<Self, String> {
        let path = tree.join(GIVEN);
        let given = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        toml::from_str(&given).map_err(|e| format!("{}: {e}", path.display()))
    }

    fn context(&self) -> Result<JournalContext, String> {
        let Scope {
            cell,
            run,
            world,
            cut,
        } = &self.scope;
        JournalContext::new(cell, run.clone(), world.clone(), cut.clone()).map_err(text)
    }

    /// Put the exchange into a new store, and read it back through a second handle.
    fn exchange(&self, dir: &Path) -> Result<(Value, bool), String> {
        let given = &self.exchange;
        let body = given.body.as_bytes();
        let expected = ExchangeExpectation::new(
            &given.purpose,
            &self.scope.cut,
            ExpectedParent::Genesis,
            &given.producer,
            &given.source_access,
            BodyEncoding::CanonicalJson,
        )
        .map_err(text)?;
        let manifest = expected.manifest_for(body).map_err(text)?;
        let store = CasStore::open(dir, StoreLimits::default()).map_err(text)?;
        let reference = store.put_exchange(body, &manifest, &expected);
        let reference = reference.map_err(text)?;

        let store = CasStore::open_existing(dir, StoreLimits::default()).map_err(text)?;
        let loaded = store.get_exchange(&reference, &expected).map_err(text)?;
        let object = dir.join("objects").join(manifest.body.as_str());
        let altered = with_a_changed_bit(&object, || {
            let error = store.get_exchange(&reference, &expected).err()?;
            Some(refusal(error.exit_code(), error.code()))
        })?;
        let said = json!({
            "manifest": reference.digest(),
            "body": manifest.body,
            "bytes": manifest.bytes,
            "altered": altered,
        });
        Ok((said, loaded.body == body && loaded.manifest == manifest))
    }

    fn check(&self, case: &Case) -> Result<Finding, String> {
        let folder = tempfile::tempdir().map_err(text)?;
        let dir = folder.path().join("cell");
        let mut client = Client::open(self, &dir)?;
        let mut before = None;
        for (place, name) in case.sends.iter().enumerate() {
            before.clone_from(&client.tip);
            match case.stop {
                Some(stop) if place + 1 == case.sends.len() => {
                    client.interrupted(name, stop, &dir)?;
                }
                _ => client.send(name, None)?,
            }
        }

        let mut found = json!({});
        if case.exchange {
            let (said, kept) = self.exchange(&folder.path().join("store"))?;
            found["exchange"] = said;
            client.holds &= kept;
        }
        if case.reopen {
            let context = self.context()?;
            client.cell =
                Cell::open_existing(&dir, context, JournalLimits::default()).map_err(text)?;
            before.clone_from(&client.tip);
            let head = client.tip.as_ref().ok_or("nothing to read again")?;
            let frame = dir.join("objects").join(head.digest().as_str());
            found["altered"] = json!(with_a_changed_bit(&frame, || {
                let error = client.cell.read().err()?;
                Some(refusal(error.exit_code(), error.code()))
            })?);
        }
        found["answers"] = json!(client.answers);
        found["admissions"] = json!(client.admissions.get());
        found["cell"] = client.state(before.as_ref())?;
        Ok(Finding {
            exit_code: client.refused.map_or(0, |(exit, _)| exit.into()),
            refusal_code: client.refused.map(|(_, code)| code.into()),
            found: to_canonical_json_string(&found)?,
            holds: client.holds,
            report: found,
        })
    }
}

impl Cases for Given {
    const MODE: &'static str = "gate-ledger-01-m0-v1";

    fn names(&self) -> Vec<String> {
        self.cases.iter().map(|case| case.name.clone()).collect()
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        let case = self.cases.iter().find(|case| case.name == name);
        self.check(case.ok_or_else(|| format!("no case `{name}`"))?)
    }
}

fn main() -> ExitCode {
    external_case::run(&[], |options: Options| {
        Given::open(&options.tree).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
