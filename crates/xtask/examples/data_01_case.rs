#![forbid(unsafe_code)]
//! GATE-DATA-01 M0, licences and confidentiality (BD-019.02) for `tests/e2e/lib/battery.sh` and for the verifier's
//! rerun. `xtask::external_case` describes the options, and the inputs are in `gate-data-01/cases.toml`.
//!
//! A case is a request to export something, and the two guards `G-DATA-LIC` and `G-DATA-CONF` clear or refuse it. The
//! sources and their licences come from `registries/sources.toml`. A withheld number of the fixture enters a request
//! only as part of a printed total, and no refusal may contain it.
//!
//! `data_01_case documents TREE FOLDER` writes the request of every case that has one to `<case>.json`, for
//! `fquarry data license-check --export-path`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Barrier;
use std::thread;

use fquarry_core::data_contract::guards::{
    CleanRoomAdmission, ConfCheckRequest, ExportMode, LicenceCheckRequest, OperationAggregateCell,
    PrintedSum, ProvenanceTag, PublishedTable, ReleasePurpose, ToarcMunicipalCell,
    evaluate_g_data_conf, evaluate_g_data_lic,
};
use fquarry_core::data_contract::rights::{
    ConfidentialityPredicate, ConfidentialityPredicateSet, DataContractError, LicenceSet,
    LicenceTierKey, NoticeBundle, NoticeEntry, SourceGrantRef,
};
use fquarry_core::data_contract::sources::{SourceCatalogRow, decode_sources_registry_strict};
use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId, TenantId};
use fquarry_ledger::cell::Cell;
use fquarry_ledger::disclosure::{DisclosureError, admit, history};
use fquarry_ledger::journal::{JournalContext, JournalLimits};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::PosixNanos;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tempfile::TempDir;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-data-01/cases.toml";
const SOURCES: &str = "registries/sources.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    accessed: PosixNanos,
    races: usize,
    document: toml::Table,
    grant: toml::Table,
    record_notices: Vec<NoticeEntry>,
    operations: BTreeMap<String, i64>,
    predicates: BTreeMap<String, ConfidentialityPredicate>,
    tables: BTreeMap<String, Table>,
    cases: Vec<Case>,
}

/// The fixture says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    #[serde(default)]
    document: toml::Table,
    #[serde(default)]
    notice: Notice,
    granted: Option<Vec<String>>,
    #[serde(default)]
    grant: toml::Table,
    #[serde(default)]
    predicates: Vec<String>,
    #[serde(default)]
    earlier_totals: Vec<Vec<String>>,
    #[serde(default)]
    totals: Vec<Vec<String>>,
    #[serde(default)]
    known: Vec<String>,
    #[serde(default)]
    earlier_tables: Vec<String>,
    #[serde(default)]
    tables: Vec<String>,
    race: Option<Vec<Vec<String>>>,
    join: Option<[Vec<String>; 2]>,
    narrow: Option<Narrow>,
    row: Option<Row>,
    /// What the case has to come to. The stage holds it, and the program only prints what it found.
    #[serde(default, rename = "refused")]
    _refused: IgnoredAny,
}

/// What is wrong with the notice bundle. A request that needs one has it unless `bundle` is false.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Notice {
    bundle: Option<bool>,
    without: Option<String>,
    recipient: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Narrow {
    from: Vec<String>,
    to: Vec<String>,
    revision: Option<WireDigest>,
}

/// A line that somebody adds to a row of the source registry.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    source_id: String,
    says: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    table_id: String,
    values: Vec<Vec<u64>>,
    withheld: Withheld,
    line_totals: Option<bool>,
    #[serde(default)]
    sums: Vec<Vec<(u32, u32)>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Withheld {
    Cells(BTreeSet<(usize, usize)>),
    All(String),
}

impl Table {
    fn withholds(&self, row: usize, column: usize) -> bool {
        match &self.withheld {
            Withheld::Cells(cells) => cells.contains(&(row, column)),
            Withheld::All(all) => all == "all",
        }
    }

    fn hidden(&self) -> impl Iterator<Item = u64> + '_ {
        let cells = self.values.iter().enumerate().flat_map(|(row, line)| {
            let line = line.iter().enumerate();
            line.map(move |(column, value)| (row, column, *value))
        });
        cells
            .filter(move |&(row, column, _)| self.withholds(row, column))
            .map(|(_, _, value)| value)
    }

    /// The table as its readers see it.
    fn published(&self) -> PublishedTable {
        let printed = |total: u64| self.line_totals.unwrap_or(true).then_some(total);
        let columns = self.values.first().map_or(0, Vec::len);
        PublishedTable {
            table_id: self.table_id.clone(),
            cells: (0..)
                .zip(&self.values)
                .map(|(row, line)| {
                    let line = (0..).zip(line);
                    line.map(|(column, value)| (!self.withholds(row, column)).then_some(*value))
                        .collect()
                })
                .collect(),
            row_totals: self
                .values
                .iter()
                .map(|line| printed(line.iter().sum()))
                .collect(),
            col_totals: (0..columns)
                .map(|column| printed(self.values.iter().map(|line| line[column]).sum()))
                .collect(),
            sums: self
                .sums
                .iter()
                .map(|cells| PrintedSum {
                    cells: cells.clone(),
                    total: cells
                        .iter()
                        .map(|&(row, column)| self.values[row as usize][column as usize])
                        .sum(),
                })
                .collect(),
        }
    }
}

/// What a request says for itself.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Asks {
    schema: String,
    corpus_id: String,
    source_ids: Vec<String>,
    synthetic: bool,
    export_mode: ExportMode,
    artifact_class: String,
    purpose: String,
    release_purpose: ReleasePurpose,
    recipient: String,
    recipient_tenant: Option<TenantId>,
    recipient_compartment: Option<String>,
    #[serde(default)]
    verbatim_bytes: usize,
    #[serde(default)]
    required_record_licences: Vec<(String, String)>,
    #[serde(default)]
    pii_stripped_clean: bool,
    #[serde(default)]
    toarc_cells: Vec<ToarcMunicipalCell>,
    #[serde(default)]
    provenance_tags: Vec<ProvenanceTag>,
    clean_room_admission: Option<CleanRoomAdmission>,
}

/// A whole request, as `fquarry data license-check --export-path` reads it.
#[derive(Serialize)]
struct Request {
    #[serde(flatten)]
    asks: Asks,
    grants: Vec<SourceGrantRef>,
    notice_bundle: Option<NoticeBundle>,
    extra_predicates: BTreeSet<ConfidentialityPredicate>,
    prior_released_cells: Vec<OperationAggregateCell>,
    candidate_cells: Vec<OperationAggregateCell>,
    known_single_operations: BTreeMap<String, i128>,
    prior_released_tables: Vec<PublishedTable>,
    candidate_tables: Vec<PublishedTable>,
}

impl Request {
    fn confidentiality<'a>(
        &'a self,
        predicates: &'a ConfidentialityPredicateSet,
    ) -> ConfCheckRequest<'a> {
        ConfCheckRequest {
            corpus_id: &self.asks.corpus_id,
            predicates,
            provenance_tags: &self.asks.provenance_tags,
            purpose: self.asks.release_purpose,
            recipient_principal: &self.asks.recipient,
            recipient_tenant: self.asks.recipient_tenant.as_ref(),
            recipient_compartment: self.asks.recipient_compartment.as_deref(),
            pii_stripped_clean: self.asks.pii_stripped_clean,
            prior_released_cells: &self.prior_released_cells,
            candidate_cells: &self.candidate_cells,
            known_single_operations: &self.known_single_operations,
            prior_released_tables: &self.prior_released_tables,
            candidate_tables: &self.candidate_tables,
            toarc_cells: &self.asks.toarc_cells,
            clean_room_admission: self.asks.clean_room_admission.as_ref(),
        }
    }
}

fn text(error: impl Display) -> String {
    error.to_string()
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub struct Data {
    given: Given,
    /// The bytes of the source registry and its rows.
    registry: String,
    rows: BTreeMap<String, SourceCatalogRow>,
}

impl Data {
    pub fn open(tree: &Path) -> Result<Self, String> {
        let registry = read(&tree.join(SOURCES))?;
        let (decoded, _) = decode_sources_registry_strict(&registry).map_err(text)?;
        let rows = decoded.sources.into_iter();
        Ok(Self {
            given: toml::from_str(&read(&tree.join(GIVEN))?).map_err(text)?,
            rows: rows.map(|row| (row.source_id.clone(), row)).collect(),
            registry,
        })
    }

    fn predicates(&self, names: &[String]) -> Result<ConfidentialityPredicateSet, String> {
        let mut set = ConfidentialityPredicateSet::empty();
        for name in names {
            let predicate = self.given.predicates.get(name);
            let predicate = predicate.ok_or_else(|| format!("no predicate `{name}`"))?;
            set = set.with_artifact_predicate(predicate.clone());
        }
        Ok(set)
    }

    /// The totals over the pits of each list, as cells of one county.
    fn totals(&self, prefix: &str, lists: &[Vec<String>]) -> Vec<OperationAggregateCell> {
        let tons = |pit: &String| i128::from(self.given.operations[pit]);
        let cell = |(number, pits): (usize, &Vec<String>)| OperationAggregateCell {
            cell_id: format!("{prefix}-{number}"),
            scope_key: "one-county".into(),
            operation_ids: pits.iter().cloned().collect(),
            total_value: pits.iter().map(tons).sum(),
        };
        lists.iter().enumerate().map(cell).collect()
    }

    fn tables(&self, names: &[String]) -> Vec<PublishedTable> {
        let table = |name: &String| self.given.tables[name].published();
        names.iter().map(table).collect()
    }

    /// The licences of the sources and the notices that their records need. A banned source refuses here.
    fn licences(
        &self,
        sources: &[String],
        grants: &[SourceGrantRef],
    ) -> Result<LicenceSet, DataContractError> {
        let mut all = LicenceSet::empty();
        for source in sources {
            let row = &self.rows[source];
            let own = grants.iter().filter(|grant| grant.source_id == *source);
            let mut set = LicenceSet::try_from_source(
                source,
                &row.licence,
                &row.terms_url,
                own.cloned().collect(),
                row.clean_alternative.clone(),
            )?;
            let records = self.given.record_notices.iter();
            set.notices
                .extend(records.filter(|entry| entry.source_id == *source).cloned());
            all = all.join(&set);
        }
        Ok(all)
    }

    fn request(&self, case: &Case) -> Result<Request, String> {
        let mut document = self.given.document.clone();
        document.extend(case.document.clone());
        let asks: Asks = document.try_into().map_err(text)?;
        if let Some(unknown) = asks
            .source_ids
            .iter()
            .find(|id| !self.rows.contains_key(*id))
        {
            return Err(format!("{}: no source `{unknown}`", case.name));
        }

        let mut grants = Vec::new();
        for source in case.granted.as_ref().unwrap_or(&asks.source_ids) {
            let mut grant = self.given.grant.clone();
            grant.extend(case.grant.clone());
            for (key, value) in [
                ("grant_id", &format!("grant.{source}")),
                ("source_id", source),
                ("artifact_class", &asks.artifact_class),
                ("purpose", &asks.purpose),
                ("recipient", &asks.recipient),
            ] {
                grant.insert(key.into(), value.as_str().into());
            }
            grants.push(grant.try_into().map_err(text)?);
        }

        // A banned source has no licence set, so it needs no notice either.
        let notice = match self.licences(&asks.source_ids, &[]) {
            Ok(mut set)
                if set.tiers.contains(&LicenceTierKey::T2) && case.notice.bundle != Some(false) =>
            {
                set.notices
                    .retain(|entry| Some(&entry.record_licence_id) != case.notice.without.as_ref());
                let recipient = case.notice.recipient.as_ref().unwrap_or(&asks.recipient);
                Some(NoticeBundle::build(&asks.corpus_id, recipient, &set).map_err(text)?)
            }
            _ => None,
        };
        let known = case.known.iter();
        Ok(Request {
            grants,
            notice_bundle: notice,
            extra_predicates: self.predicates(&case.predicates)?.artifact_summary,
            prior_released_cells: self.totals("earlier", &case.earlier_totals),
            candidate_cells: self.totals("total", &case.totals),
            known_single_operations: known
                .map(|pit| (pit.clone(), self.given.operations[pit].into()))
                .collect(),
            prior_released_tables: self.tables(&case.earlier_tables),
            candidate_tables: self.tables(&case.tables),
            asks,
        })
    }

    /// Both guards, in the order of the export route. A cleared request gives the digest of its predicates.
    fn clear(&self, request: &Request) -> Result<WireDigest, DataContractError> {
        let asks = &request.asks;
        let licences = self.licences(&asks.source_ids, &request.grants)?;
        evaluate_g_data_lic(&LicenceCheckRequest {
            corpus_id: &asks.corpus_id,
            source_ids: &asks.source_ids,
            licence_set: &licences,
            export_mode: asks.export_mode,
            artifact_class: &asks.artifact_class,
            purpose: &asks.purpose,
            recipient: &asks.recipient,
            access_time: self.given.accessed,
            notice_bundle: request.notice_bundle.as_ref(),
            verbatim_bytes: asks.verbatim_bytes,
            max_t3_verbatim_bytes: usize::MAX,
            required_record_licences: &asks.required_record_licences,
        })?;
        let predicates = set(&request.extra_predicates);
        evaluate_g_data_conf(&request.confidentiality(&predicates))?;
        predicates.canonical_digest()
    }

    /// The numbers that a case withholds from its readers.
    fn hidden(&self, case: &Case) -> BTreeSet<String> {
        let race = case.race.iter().flatten();
        let lists = case.earlier_totals.iter().chain(&case.totals).chain(race);
        let pits = lists
            .flatten()
            .map(|pit| self.given.operations[pit].to_string());
        let tables = case.earlier_tables.iter().chain(&case.tables);
        let cells = tables.flat_map(|name| self.given.tables[name].hidden());
        pits.chain(cells.map(|value| value.to_string())).collect()
    }

    /// What a case came to. The report is for the log, and names both digests also where the request is refused.
    fn finding(
        &self,
        case: &Case,
        done: Result<String, DataContractError>,
        notice: Option<&WireDigest>,
    ) -> Result<Finding, String> {
        let predicates = self.predicates(&case.predicates)?;
        let report = |guard: &str, told: Option<&str>| -> Result<Value, String> {
            Ok(json!({
                "guard": guard,
                "predicate_set_digest": predicates.canonical_digest().map_err(text)?,
                "notice_digest": notice,
                "told": told,
            }))
        };
        Ok(match done {
            Ok(found) => Finding {
                exit_code: 0,
                refusal_code: None,
                found,
                holds: true,
                report: report("G-DATA-LIC, G-DATA-CONF", None)?,
            },
            Err(error) => {
                let hidden = self.hidden(case);
                let told = error.to_string();
                let mut numbers = told.split(|c: char| !c.is_ascii_digit());
                Finding {
                    exit_code: error.exit_code.into(),
                    found: words(&error),
                    holds: !numbers.any(|number| hidden.contains(number)),
                    report: report(&error.guard, Some(&told))?,
                    refusal_code: Some(error.code),
                }
            }
        })
    }

    fn joined(&self, sides: &[Vec<String>; 2]) -> Result<String, String> {
        let [left, right] = sides.each_ref().map(|names| self.predicates(names));
        let (left, right) = (left?, right?);
        let digests = [left.join(&right), right.join(&left)].map(|set| set.canonical_digest());
        let [one, other] = digests.map(|digest| digest.map_err(text));
        let (one, other) = (one?, other?);
        Ok(if one == other {
            format!("predicates {one} in either order")
        } else {
            format!("predicates {one} in one order and {other} in the other")
        })
    }

    fn narrowed(&self, narrow: &Narrow) -> Result<Result<String, DataContractError>, String> {
        let (from, to) = (self.predicates(&narrow.from)?, self.predicates(&narrow.to)?);
        let narrowed = from
            .narrow(&to, narrow.revision.clone())
            .and_then(|set| set.canonical_digest());
        Ok(narrowed.map(|digest| format!("cleared, predicates {digest}")))
    }

    /// The registry with one more line in the row of a source.
    fn rewritten(&self, row: &Row) -> Result<Result<String, DataContractError>, String> {
        let names = format!("source_id = \"{}\"", row.source_id);
        let [before, after] = self.registry.split(&names).collect::<Vec<_>>()[..] else {
            return Err(format!("not one row of `{}`", row.source_id));
        };
        let registry = format!("{before}{names}\n{}{after}", row.says);
        Ok(decode_sources_registry_strict(&registry).map(|_| "the row was accepted".into()))
    }

    /// Two releases that are harmless alone and not together, submitted at the same moment to one history, again and
    /// again.
    fn raced(&self, case: &Case, drafts: &[Vec<String>]) -> Result<String, String> {
        let predicates = self.predicates(&case.predicates)?;
        let mut requests = Vec::new();
        for (number, draft) in drafts.iter().enumerate() {
            let mut request = self.request(case)?;
            request.candidate_cells =
                self.totals(&format!("release-{number}"), std::slice::from_ref(draft));
            self.clear(&request).map_err(text)?;
            requests.push(request);
        }

        let mut ends = BTreeSet::new();
        for _ in 0..self.given.races {
            let folder = TempDir::new().map_err(text)?;
            let cell = empty_history(folder.path())?;
            let start = Barrier::new(requests.len());
            let done: Vec<_> = thread::scope(|scope| {
                let runs: Vec<_> = requests
                    .iter()
                    .map(|request| {
                        let (cell, start, predicates) = (cell.clone(), &start, &predicates);
                        scope.spawn(move || {
                            let id = &request.candidate_cells[0].cell_id;
                            start.wait();
                            admit(&cell, id, &request.confidentiality(predicates)).map(drop)
                        })
                    })
                    .collect();
                runs.into_iter().map(|run| run.join()).collect()
            });
            let (mut admitted, mut refused) = (0, Vec::new());
            for outcome in done {
                match outcome.map_err(|_| "a release panicked")? {
                    Ok(()) => admitted += 1,
                    Err(DisclosureError::Refused(error)) => refused.push(words(&error)),
                    Err(DisclosureError::Ledger(error)) => return Err(text(error)),
                }
            }
            let journal = cell.read().map_err(text)?;
            let recorded = history(&journal).map_err(text)?.cells.len();
            ends.insert(match (admitted, recorded, &refused[..]) {
                (1, 1, [refused]) => format!("one release admitted, and one refused by {refused}"),
                _ => format!("{admitted} admitted, {recorded} recorded, refused: {refused:?}"),
            });
        }
        let ends: Vec<_> = ends.into_iter().collect();
        Ok(format!(
            "{} races: {}",
            self.given.races,
            ends.join("; or ")
        ))
    }

    fn cleared(&self, case: &Case) -> Result<Finding, String> {
        let request = self.request(case)?;
        let notice = request.notice_bundle.as_ref();
        let notice = notice.map(|bundle| &bundle.bundle_digest);
        let found = self.clear(&request).map(|predicates| {
            let notice = notice.map_or_else(String::new, |digest| format!(", notice {digest}"));
            format!("cleared, predicates {predicates}{notice}")
        });
        self.finding(case, found, notice)
    }

    /// Write the request of every case that is a single one.
    fn write_documents(&self, folder: &Path) -> Result<(), String> {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for case in &self.given.cases {
            if case.race.is_some()
                || case.join.is_some()
                || case.narrow.is_some()
                || case.row.is_some()
            {
                continue;
            }
            let path = folder.join(format!("{}.json", case.name));
            let request = serde_json::to_vec(&self.request(case)?).map_err(text)?;
            fs::write(&path, request).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(())
    }
}

fn set(predicates: &BTreeSet<ConfidentialityPredicate>) -> ConfidentialityPredicateSet {
    ConfidentialityPredicateSet {
        artifact_summary: predicates.clone(),
        ..ConfidentialityPredicateSet::empty()
    }
}

fn empty_history(folder: &Path) -> Result<Cell, String> {
    let context = JournalContext::new(
        "gate-data-01",
        SimRunId::new("run-gate-data-01").map_err(text)?,
        SimWorldId::new("world-gate-data-01").map_err(text)?,
        EvidenceCutId::new("cut.m0.gate_data_01").map_err(text)?,
    );
    let context = context.map_err(text)?;
    Cell::open(folder, context, JournalLimits::default()).map_err(text)
}

/// A refusal in the words of `stage.json`: the guard, the reason and what the refusal has to name.
fn words(error: &DataContractError) -> String {
    let reason: &str = &error.reason;
    let names = if reason.starts_with("t4_banned_") {
        let alternative = error.clean_alternative.as_deref();
        alternative.map(|sources| format!("use {sources}"))
    } else if reason.ends_with("differencing_recovery") {
        error.message.rsplit('`').nth(1).map(str::to_owned)
    } else if reason == "withheld_cell_exposed" {
        let place = error.message.split_once("the withheld cell in ");
        place.map(|(_, place)| place.trim_end_matches(", counted from 0").to_owned())
    } else {
        None
    };
    let names = names.map_or_else(String::new, |names| format!(", {names}"));
    format!("{}: {reason}{names}", error.guard)
}

impl Cases for Data {
    const MODE: &'static str = "gate-data-01-m0-v1";

    fn names(&self) -> Vec<String> {
        let names = self.given.cases.iter().map(|case| case.name.clone());
        names.collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let known = self.given.cases.iter().find(|each| each.name == case);
        let case = known.ok_or_else(|| format!("no case `{case}`"))?;
        let done = if let Some(sides) = &case.join {
            Ok(self.joined(sides)?)
        } else if let Some(narrow) = &case.narrow {
            self.narrowed(narrow)?
        } else if let Some(row) = &case.row {
            self.rewritten(row)?
        } else if let Some(drafts) = &case.race {
            Ok(self.raced(case, drafts)?)
        } else {
            return self.cleared(case);
        };
        self.finding(case, done, None)
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [verb, tree, folder] = &args[..]
        && verb == "documents"
    {
        let written =
            Data::open(Path::new(tree)).and_then(|data| data.write_documents(Path::new(folder)));
        return match written {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                ExitCode::from(5)
            }
        };
    }
    external_case::run(&[], |options: Options| {
        Data::open(&options.tree).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
