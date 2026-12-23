//! What the stored rows of one publisher table say about one place and time (BD-019.07).
//!
//! [`MEASURES`] is the closed list of statements. Each fixes which rows count and what is counted or
//! added. MSHA's files give mines and hours and never tons. The tons in a state's file stay unverified
//! source tons. A mine is not a permit, so two claims meet in a sum, ratio or comparison only when they
//! are the same measure. A cell without a number refuses the claim and is never read as zero.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::table_rows::{
    AcceptedRow, AcceptedRowsReader, AdoptionRecord, CellValue,
};
use fquarry_wire::exact::{ExactI128, PosixNanos};
use serde::{Deserialize, Serialize};

use super::rights::{LicenceTier, UnitBasisSpec};
use super::sources::SourceCatalogRow;
use crate::contract::{ClaimError, EvidenceClass};
use crate::money::{ExactRatio, MoneyError};
use crate::units::UnitsError;

/// Support of a claim over every row of a file that names states. It includes the territories.
pub const EVERY_STATE: &str = "US";

/// The kind of thing a count counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CountedKind {
    MineId,
    Permit,
}

#[derive(Debug)]
enum Quantity {
    /// Distinct identifiers in a column.
    Count(CountedKind, &'static str),
    Sum(UnitBasisSpec, &'static str),
}

#[derive(Debug)]
enum Place {
    /// Postal codes in a column.
    Column(&'static str),
    /// The whole file is about one state.
    Is(&'static str),
}

#[derive(Debug)]
enum Period {
    /// A list as it stood when the file was captured.
    AtCapture,
    /// Calendar years in a column.
    Column(&'static str),
    /// One year, which the publisher must name in the file's address or in the sheet's name.
    Named,
}

#[derive(Debug)]
pub struct TableMeasure {
    pub id: &'static str,
    pub source_id: &'static str,
    quantity: Quantity,
    place: Place,
    period: Period,
    /// A row counts if each of these columns holds one of the values beside it.
    keep: &'static [(&'static str, &'static [&'static str])],
    /// The value is also given for each content of this column.
    by: Option<&'static str>,
}

pub const MEASURES: &[TableMeasure] = &[
    // The canvass of stone includes dimension stone, cement and lime. The industry codes show how many.
    TableMeasure {
        id: "msha.mines.stone_sand_gravel",
        source_id: "msha.mines",
        quantity: Quantity::Count(CountedKind::MineId, "MINE_ID"),
        place: Place::Column("STATE"),
        period: Period::AtCapture,
        keep: &[
            ("CURRENT_MINE_STATUS", &["Active", "Intermittent"]),
            ("PRIMARY_CANVASS", &["Stone", "SandAndGravel"]),
        ],
        by: Some("PRIMARY_SIC_CD"),
    },
    TableMeasure {
        id: "msha.hours.metal_nonmetal",
        source_id: "msha.hours",
        quantity: Quantity::Sum(UnitBasisSpec::Hours, "ANNUAL_HRS"),
        place: Place::Column("STATE_ABBR"),
        period: Period::Column("CALENDAR_YR"),
        keep: &[("C_M_IND", &["M"])],
        by: None,
    },
    state_file("pa.dep_im.permits", "pa.dep_im", "PA", PERMITS_PA),
    state_file("pa.dep_im.production", "pa.dep_im", "PA", TONS_PA),
    state_file("va.dmm.permits", "va.dmm", "VA", PERMITS_VA),
    state_file("va.dmm.production", "va.dmm", "VA", TONS_VA),
];
const PERMITS_PA: Quantity = Quantity::Count(CountedKind::Permit, "PERMIT_ID");
const PERMITS_VA: Quantity = Quantity::Count(CountedKind::Permit, "PERMIT_NO");
const TONS_PA: Quantity = Quantity::Sum(UnitBasisSpec::SourceTonUnverified, "PRODUCTION_TONS");
const TONS_VA: Quantity = Quantity::Sum(UnitBasisSpec::SourceTonUnverified, "SOURCE_TONS");

const fn state_file(
    id: &'static str,
    source_id: &'static str,
    state: &'static str,
    quantity: Quantity,
) -> TableMeasure {
    TableMeasure {
        id,
        source_id,
        quantity,
        place: Place::Is(state),
        period: Period::Named,
        keep: &[],
        by: None,
    }
}

pub fn table_measure(id: &str) -> Option<&'static TableMeasure> {
    MEASURES.iter().find(|measure| measure.id == id)
}

/// One claim asked of a table. `support` is a postal code or [`EVERY_STATE`]. `period` is a calendar
/// year and is left out for a list as it stood at the capture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableClaimRequest {
    pub claim: String,
    pub support: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
}

/// The captured file behind a claim.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClaimedTable {
    pub source_id: String,
    pub publisher: String,
    pub licence: LicenceTier,
    pub retrieved_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    pub receipt_sha256: WireDigest,
    pub content_sha256: WireDigest,
    pub terms_sha256: WireDigest,
    pub rows_sha256: WireDigest,
    /// Not a capture from the publisher.
    pub synthetic: bool,
}

/// How the value came from the rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TableMethod {
    pub column: String,
    pub selected: BTreeMap<String, Vec<String>>,
    pub rows_total: u64,
    pub rows_used: u64,
    pub rows_excluded: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_column: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub by: BTreeMap<String, ExactI128>,
}

/// What a reader of the value has to know. Nothing here was repaired or left out of the value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "finding", rename_all = "snake_case")]
pub enum TableFinding {
    /// Rows that the parser could not accept, so the value does not cover them.
    RowsNotAccepted { rows: u64 },
    /// Used rows that look like a second copy of another row.
    DuplicateCandidates { rows: u64 },
    /// Used rows whose identifier had been counted already.
    RepeatedIdentifiers { rows: u64 },
    /// Used rows of a file of all states that name no state.
    NoState { rows: u64 },
    /// The year was not over when the file was captured.
    PeriodNotOver,
    /// The publisher prints a total that its own rows do not add up to.
    PrintedTotalDiffers {
        #[serde(skip_serializing_if = "Option::is_none")]
        table: Option<String>,
        header_row: u32,
        row_sum: String,
        printed: String,
        difference: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TableClaim {
    pub claim: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counted: Option<CountedKind>,
    pub value: ExactI128,
    pub unit: UnitBasisSpec,
    pub support: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// When the file was captured.
    pub as_of: PosixNanos,
    pub evidence: EvidenceClass,
    pub source: ClaimedTable,
    pub method: TableMethod,
    pub findings: Vec<TableFinding>,
}

/// Works out several claims in one pass over the rows of one file.
pub fn table_claims(
    source: &SourceCatalogRow,
    record: &AdoptionRecord,
    rows: AcceptedRowsReader<'_>,
    requests: &[TableClaimRequest],
) -> Result<Vec<TableClaim>, ClaimError> {
    if !record.describes(rows.header()) || source.source_id != record.request.source_id {
        return Err(ClaimError::InvalidWitness(
            "the rows, their adoption record and the source are not of one file",
        ));
    }
    let mut tallies = requests
        .iter()
        .map(|request| Tally::new(request, record, &rows))
        .collect::<Result<Vec<_>, _>>()?;
    for row in rows {
        let row = row.map_err(|_| ClaimError::InvalidWitness("the stored rows do not decode"))?;
        for tally in &mut tallies {
            tally.add(&row)?;
        }
    }
    tallies
        .into_iter()
        .map(|tally| tally.finish(source, record))
        .collect()
}

struct Tally<'a> {
    measure: &'static TableMeasure,
    request: &'a TableClaimRequest,
    value_column: usize,
    /// Columns and the contents that a row needs to be about the place and time asked for.
    scope: Vec<(usize, &'a str)>,
    keep: Vec<(usize, &'static [&'static str])>,
    state_column: Option<usize>,
    by: Option<usize>,
    /// A printed total that differs, by the number of the first row of its table.
    differing: BTreeMap<u64, TableFinding>,
    title_column: Option<usize>,
    identifiers: BTreeSet<String>,
    parts: BTreeMap<String, i128>,
    value: i128,
    in_scope: u64,
    used: u64,
    duplicates: u64,
    repeated: u64,
    stateless: u64,
}

impl<'a> Tally<'a> {
    fn new(
        request: &'a TableClaimRequest,
        record: &AdoptionRecord,
        rows: &AcceptedRowsReader<'_>,
    ) -> Result<Self, ClaimError> {
        let header = rows.header();
        let measure = table_measure(&request.claim)
            .filter(|measure| measure.source_id == header.source_id)
            .ok_or(ClaimError::IncompatibleScope)?;
        let column = |name: &str| {
            header.column(name).ok_or(ClaimError::InvalidWitness(
                "the stored table lacks a column that the claim reads",
            ))
        };
        let mut scope = Vec::new();
        let mut state_column = None;
        match measure.place {
            Place::Is(state) if state == request.support => {}
            Place::Is(_) => return Err(ClaimError::IncompatibleScope),
            Place::Column(name) if request.support == EVERY_STATE => {
                state_column = Some(column(name)?);
            }
            Place::Column(name) => scope.push((column(name)?, request.support.as_str())),
        }
        match (&measure.period, request.period.as_deref()) {
            (Period::AtCapture, None) => {}
            (Period::Column(name), Some(year)) if is_year(year) => {
                scope.push((column(name)?, year));
            }
            (Period::Named, Some(year))
                if is_year(year)
                    && (names_year(&record.retrieved_url, year)
                        || sheet(record).is_some_and(|name| names_year(name, year))) => {}
            _ => return Err(ClaimError::IncompatibleScope),
        }
        let (value_column, differing, title_column) = match &measure.quantity {
            Quantity::Count(_, name) => (column(name)?, BTreeMap::new(), None),
            Quantity::Sum(unit, name) => {
                let at = column(name)?;
                // A column in which no cell holds a number has no unit, and then no row can be added.
                if let Some(native) = &header.columns[at].unit_native
                    && serde_json::to_value(unit).ok() != Some(native.as_str().into())
                {
                    return Err(UnitsError::IncompatibleBasis(
                        "the table's column has another unit than the claim",
                    )
                    .into());
                }
                let title = record
                    .request
                    .workbook
                    .as_ref()
                    .and_then(|selected| selected.repeated_tables.as_ref()?.title_column.as_ref())
                    .and_then(|name| header.column(name));
                (at, differing_totals(record), title)
            }
        };
        Ok(Self {
            measure,
            request,
            value_column,
            scope,
            keep: measure
                .keep
                .iter()
                .map(|(name, values)| Ok((column(name)?, *values)))
                .collect::<Result<_, ClaimError>>()?,
            state_column,
            by: measure.by.map(column).transpose()?,
            differing,
            title_column,
            identifiers: BTreeSet::new(),
            parts: BTreeMap::new(),
            value: 0,
            in_scope: 0,
            used: 0,
            duplicates: 0,
            repeated: 0,
            stateless: 0,
        })
    }

    fn add(&mut self, row: &AcceptedRow) -> Result<(), ClaimError> {
        if let Some(TableFinding::PrintedTotalDiffers { table, .. }) =
            self.differing.get_mut(&row.row_number)
        {
            *table = self.title_column.and_then(|at| spelled(&row.cells[at]));
        }
        let holds = |at: usize, values: &[&str]| {
            spelled(&row.cells[at]).is_some_and(|content| values.contains(&content.as_str()))
        };
        if !self.scope.iter().all(|(at, wanted)| holds(*at, &[*wanted])) {
            return Ok(());
        }
        self.in_scope += 1;
        if !self.keep.iter().all(|(at, values)| holds(*at, values)) {
            return Ok(());
        }
        self.used += 1;
        self.duplicates += u64::from(row.is_duplicate_candidate);
        self.stateless += u64::from(
            self.state_column
                .is_some_and(|at| spelled(&row.cells[at]).is_none()),
        );
        let amount = match (&self.measure.quantity, &row.cells[self.value_column]) {
            (Quantity::Sum(..), CellValue::Integer { value, .. }) => *value,
            (Quantity::Count(..), cell) => {
                let identifier = spelled(cell).ok_or(ClaimError::NoNumericRepresentation)?;
                if !self.identifiers.insert(identifier) {
                    self.repeated += 1;
                    return Ok(());
                }
                1
            }
            (Quantity::Sum(..), _) => return Err(ClaimError::NoNumericRepresentation),
        };
        self.value = plus(self.value, amount)?;
        if let Some(at) = self.by {
            let part = self
                .parts
                .entry(spelled(&row.cells[at]).unwrap_or_default())
                .or_default();
            *part = plus(*part, amount)?;
        }
        Ok(())
    }

    fn finish(
        self,
        source: &SourceCatalogRow,
        record: &AdoptionRecord,
    ) -> Result<TableClaim, ClaimError> {
        // A place or year that the file never mentions is not a zero.
        if self.in_scope == 0 {
            return Err(ClaimError::EmptyPopulation);
        }
        let report = &record.summary.report;
        let mut findings: Vec<_> = [
            (
                report.rows_quarantined,
                TableFinding::RowsNotAccepted {
                    rows: report.rows_quarantined,
                },
            ),
            (
                self.duplicates,
                TableFinding::DuplicateCandidates {
                    rows: self.duplicates,
                },
            ),
            (
                self.repeated,
                TableFinding::RepeatedIdentifiers {
                    rows: self.repeated,
                },
            ),
            (
                self.stateless,
                TableFinding::NoState {
                    rows: self.stateless,
                },
            ),
        ]
        .into_iter()
        .filter_map(|(rows, finding)| (rows > 0).then_some(finding))
        .collect();
        let captured_in = record.vintage_tag.get(..4);
        if self.request.period.is_some() && captured_in <= self.request.period.as_deref() {
            findings.push(TableFinding::PeriodNotOver);
        }
        findings.extend(self.differing.into_values());
        let (counted, unit, column) = match &self.measure.quantity {
            Quantity::Count(kind, column) => (Some(*kind), UnitBasisSpec::Count, *column),
            Quantity::Sum(unit, column) => (None, unit.clone(), *column),
        };
        Ok(TableClaim {
            claim: self.measure.id.to_owned(),
            counted,
            value: ExactI128(self.value),
            unit,
            support: BTreeSet::from([self.request.support.clone()]),
            period: self.request.period.clone(),
            as_of: record.retrieved_at,
            evidence: EvidenceClass::Derived,
            source: ClaimedTable {
                source_id: source.source_id.clone(),
                publisher: source.publisher.clone(),
                licence: source.licence.clone(),
                retrieved_url: record.retrieved_url.clone(),
                sheet: sheet(record).map(str::to_owned),
                receipt_sha256: record.receipt_sha256.clone(),
                content_sha256: record.request.content_sha256.clone(),
                terms_sha256: record.terms_sha256.clone(),
                rows_sha256: record.rows_sha256.clone(),
                synthetic: record.origin.is_non_real_substitute(),
            },
            method: TableMethod {
                column: column.to_owned(),
                selected: self
                    .measure
                    .keep
                    .iter()
                    .map(|(name, values)| {
                        let values = values.iter().map(|value| (*value).to_owned()).collect();
                        ((*name).to_owned(), values)
                    })
                    .collect(),
                rows_total: report.rows_accepted,
                rows_used: self.used,
                rows_excluded: report.rows_accepted - self.used,
                by_column: self.measure.by.map(str::to_owned),
                by: self
                    .parts
                    .into_iter()
                    .map(|(name, value)| (name, ExactI128(value)))
                    .collect(),
            },
            findings,
        })
    }
}

impl TableClaim {
    /// Two claims meet only as the same measure. That fixes the counted kind, the unit, the publisher
    /// and the rows that count. Invented and captured files never meet.
    fn require_same_measure(&self, other: &Self) -> Result<(), ClaimError> {
        if self.claim != other.claim || self.source.synthetic != other.source.synthetic {
            return Err(ClaimError::IncompatibleScope);
        }
        Ok(())
    }

    /// Adds claims about different places from one file and one period. An identifier that stands under
    /// two states is counted in both. The claim over [`EVERY_STATE`] counts it once and reports it.
    pub fn sum(claims: &[Self]) -> Result<Self, ClaimError> {
        let (first, others) = claims.split_first().ok_or(ClaimError::EmptyPopulation)?;
        let mut total = first.clone();
        for claim in others {
            total.require_same_measure(claim)?;
            if total.source != claim.source || total.period != claim.period {
                return Err(ClaimError::IncompatibleScope);
            }
            let overlaps = total.support.contains(EVERY_STATE)
                || claim.support.contains(EVERY_STATE)
                || !total.support.is_disjoint(&claim.support);
            if overlaps {
                return Err(ClaimError::DuplicateActivity);
            }
            total.support.extend(claim.support.iter().cloned());
            total.value = ExactI128(plus(total.value.0, claim.value.0)?);
            total.method.rows_used += claim.method.rows_used;
            for (name, value) in &claim.method.by {
                let part = total.method.by.entry(name.clone()).or_insert(ExactI128(0));
                *part = ExactI128(plus(part.0, value.0)?);
            }
            for finding in &claim.findings {
                total.join(finding);
            }
        }
        total.method.rows_excluded = total.method.rows_total - total.method.rows_used;
        Ok(total)
    }

    /// Adds rows of a place to those of the others. What is said about the whole file is said once.
    fn join(&mut self, finding: &TableFinding) {
        use TableFinding::{DuplicateCandidates, RepeatedIdentifiers};
        for known in &mut self.findings {
            match (known, finding) {
                (DuplicateCandidates { rows }, DuplicateCandidates { rows: more })
                | (RepeatedIdentifiers { rows }, RepeatedIdentifiers { rows: more }) => {
                    *rows += more;
                    return;
                }
                (known, finding) if *known == *finding => return,
                _ => {}
            }
        }
        self.findings.push(finding.clone());
    }

    /// This claim's value divided by the other's.
    pub fn ratio(&self, other: &Self) -> Result<ExactRatio, ClaimError> {
        self.require_same_measure(other)?;
        let denominator = u128::try_from(other.value.0)
            .map_err(|_| ClaimError::InvalidWitness("a denominator is not negative"))?;
        Ok(ExactRatio::new(self.value.0, denominator)?)
    }

    pub fn compare(&self, other: &Self) -> Result<Ordering, ClaimError> {
        self.require_same_measure(other)?;
        Ok(self.value.cmp(&other.value))
    }
}

fn plus(a: i128, b: i128) -> Result<i128, ClaimError> {
    Ok(a.checked_add(b).ok_or(MoneyError::Overflow)?)
}

/// The content of a cell, or nothing for an empty or withheld one.
fn spelled(cell: &CellValue) -> Option<String> {
    match cell {
        CellValue::Integer { value, .. } => Some(value.to_string()),
        CellValue::Text { value } => Some(value.as_untrusted().clone()),
        CellValue::Absent { .. } | CellValue::Empty => None,
    }
}

fn is_year(text: &str) -> bool {
    text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether the year stands in the text as a number of its own.
fn names_year(text: &str, year: &str) -> bool {
    text.split(|c: char| !c.is_ascii_digit())
        .any(|number| number == year)
}

fn sheet(record: &AdoptionRecord) -> Option<&str> {
    let selected = record.request.workbook.as_ref()?;
    Some(&selected.sheet)
}

/// The printed totals that differ from their rows. The rows of a file's tables are numbered through, so
/// a table starts after the rows of those above it.
fn differing_totals(record: &AdoptionRecord) -> BTreeMap<u64, TableFinding> {
    let mut first = 1;
    let mut found = BTreeMap::new();
    let report = record.summary.workbook.as_ref();
    for table in report
        .and_then(|workbook| workbook.repeated_tables.as_ref())
        .map_or(&[][..], |report| report.tables.as_slice())
    {
        if let Some(total) = table
            .subtotal
            .as_ref()
            .filter(|total| total.difference != "0")
        {
            found.insert(
                first,
                TableFinding::PrintedTotalDiffers {
                    table: None,
                    header_row: table.header_row,
                    row_sum: table.row_sum.clone(),
                    printed: total.printed.clone(),
                    difference: total.difference.clone(),
                },
            );
        }
        first += table.data_rows;
    }
    found
}
