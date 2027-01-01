//! What the stored rows of one publisher table say about one place and time (BD-019.07).
//!
//! [`MEASURES`] is the closed list of statements. Each fixes which rows count and what is counted, added
//! or read. MSHA's files give mines and hours and never tons. The tons in a state's file stay unverified
//! source tons, and those of USGS are metric tons that it estimated. A mine is not a permit, so two claims
//! meet in a sum, ratio or comparison only when they are the same measure. A cell without a number, such as
//! one that BLS withholds, refuses the claim and is never read as zero.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::collections::btree_map::{BTreeMap, Entry};

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::pdf_table::{PdfLine, PdfRounding, PdfVerdict};
use fquarry_wire::corpus::table_rows::{
    AcceptedColumn, AcceptedRow, AcceptedRowsReader, AdoptionRecord, CellValue,
};
use fquarry_wire::exact::{ExactI128, PosixNanos};
use serde::{Deserialize, Serialize};

use super::rights::{LicenceTier, UnitBasisSpec};
use super::sources::SourceCatalogRow;
use crate::contract::{ClaimError, EvidenceClass};
use crate::money::{ExactRatio, MoneyError};
use crate::time::AvailabilityBound;
use crate::units::UnitsError;

/// Support of a claim over every row of a file that names states. It includes the territories, except
/// where the claim has the finding [`TableFinding::TerritoriesNotIncluded`].
pub const EVERY_STATE: &str = "US";

/// The kind of thing a count counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CountedKind {
    MineId,
    Permit,
    /// A place of business of one employer.
    Establishment,
    /// A filled job. A person with two of them counts twice.
    Job,
}

#[derive(Debug)]
enum Quantity {
    /// Distinct identifiers in a column.
    Count(CountedKind, &'static str),
    Sum(UnitBasisSpec, &'static str),
    /// A count that the publisher prints in one row for the place and time.
    Printed(CountedKind, &'static str),
    /// An amount that the publisher estimated and prints in the place's row. Its column is named after the period,
    /// such as `QTY_2026_Q2` or `QTY_2025`.
    Amount {
        /// What the heading of the captured table has to say. The same report prints other tables in this form.
        heading: &'static str,
        column: &'static str,
        /// The unit that the page prints, which is `scale` times `unit`.
        printed_in: &'static str,
        scale: i128,
        unit: UnitBasisSpec,
    },
    /// An index number in the row of a month. The publisher prints at most three decimals, so the value counts
    /// thousandths of a point.
    Index {
        column: &'static str,
        /// The time at which the index was 100.
        base: &'static str,
        /// `P` in this column marks a number that the publisher may still revise.
        footnotes: &'static str,
        /// `true` in this column marks the last month of the file.
        newest: &'static str,
    },
}
const THOUSANDTHS: u32 = 1000;

/// The unit of a dialect whose columns each have their own.
const COLUMN_DEFINED: &str = "column_defined";
/// The unit of a dialect in which the series fixes it.
const SERIES_DEFINED: &str = "series_defined";

#[derive(Debug)]
enum Place {
    /// Postal codes in a column.
    Column(&'static str),
    /// Area codes in a column: a nation, state or county of the Census, such as `US000`, `48000` or `48497`.
    /// A claim names a county by that code.
    Area(&'static str),
    /// Names of states in a column. The total that the page prints below them speaks for the nation.
    Name(&'static str),
    /// The whole file is about one state, or about the nation.
    Is(&'static str),
}

#[derive(Debug)]
enum Period {
    /// A list as it stood when the file was captured.
    AtCapture,
    /// Calendar years in a column.
    Column(&'static str),
    /// Calendar years in one column and quarters in the next. A claim names them as `2026-Q1`.
    Quarter(&'static str, &'static str),
    /// Calendar years in one column, and in the next `M01` to `M12` for the months and `M13` for the average of the
    /// year. A claim names a month as `2026-11` and the average by its year.
    Month(&'static str, &'static str),
    /// A calendar year or a quarter, each with a column of its own.
    Heading,
    /// One year, which the publisher must name in the file's address or in the sheet's name, and no other year there.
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
    /// A count is also given for each content of this column.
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
    crushed_limestone("bls.qcew.crushed_limestone.establishments", ESTABLISHMENTS),
    crushed_limestone("bls.qcew.crushed_limestone.jobs_in_third_month", JOBS),
    sold_or_used(
        "usgs.mis_conagg.crushed_stone.sold_or_used",
        "Crushed stone sold or used by producers",
    ),
    sold_or_used(
        "usgs.mis_conagg.sand_and_gravel.sold_or_used",
        "Construction sand and gravel sold or used by producers",
    ),
    // Producer prices of construction sand, gravel and crushed stone, not seasonally adjusted.
    TableMeasure {
        id: "bls.ppi.wpu1321",
        source_id: "bls.ppi",
        quantity: Quantity::Index {
            column: "VALUE",
            base: "1982",
            footnotes: "FOOTNOTE_CODE",
            newest: "LATEST",
        },
        place: Place::Is(EVERY_STATE),
        period: Period::Month("YEAR", "PERIOD"),
        keep: &[("SERIES_ID", &["WPU1321"])],
        by: None,
    },
];
const ESTABLISHMENTS: Quantity = Quantity::Printed(CountedKind::Establishment, "qtrly_estabs");
const JOBS: Quantity = Quantity::Printed(CountedKind::Job, "month3_emplvl");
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

/// Private employers of NAICS 212312, crushed and broken limestone, for the nation, a state and a county. The
/// other kinds of stone have their own industry codes and are not in it.
const CRUSHED_LIMESTONE: &[(&str, &[&str])] = &[
    ("industry_code", &["212312"]),
    ("own_code", &["5"]),
    ("agglvl_code", &["18", "58", "78"]),
    ("size_code", &["0"]),
];

const fn crushed_limestone(id: &'static str, quantity: Quantity) -> TableMeasure {
    TableMeasure {
        id,
        source_id: "bls.qcew",
        quantity,
        place: Place::Area("area_fips"),
        period: Period::Quarter("year", "qtr"),
        keep: CRUSHED_LIMESTONE,
        by: None,
    }
}

/// Tons of one material by state, from the quarterly report of USGS. `heading` tells its tables apart.
const fn sold_or_used(id: &'static str, heading: &'static str) -> TableMeasure {
    TableMeasure {
        id,
        source_id: "usgs.mis_conagg",
        quantity: Quantity::Amount {
            heading,
            column: "QTY",
            printed_in: "thousand_mt",
            scale: 1000,
            unit: UnitBasisSpec::Mt,
        },
        place: Place::Name("STATE"),
        period: Period::Heading,
        keep: &[],
        by: None,
    }
}

pub fn table_measure(id: &str) -> Option<&'static TableMeasure> {
    MEASURES.iter().find(|measure| measure.id == id)
}

/// One claim asked of a table. `support` is a postal code, [`EVERY_STATE`] or, in a file of area codes, a
/// county's five digits. `period` is a calendar year, a quarter such as `2026-Q1` in a quarterly file or a month
/// such as `2026-11` in a monthly one, and is left out for a list as it stood at the capture.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableClaimRequest {
    pub claim: String,
    pub support: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
}

/// The captured file behind a claim.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimedTable {
    pub source_id: String,
    pub publisher: String,
    pub licence: LicenceTier,
    pub retrieved_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    pub receipt_sha256: WireDigest,
    pub content_sha256: WireDigest,
    pub terms_sha256: WireDigest,
    pub rows_sha256: WireDigest,
    /// Not a capture from the publisher.
    pub synthetic: bool,
}

/// How the value came from the rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableMethod {
    pub column: String,
    /// The unit that the publisher prints, where the value was converted from it. The conversion is exact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printed_in: Option<String>,
    pub selected: BTreeMap<String, Vec<String>>,
    pub rows_total: u64,
    /// 0 if the value is the total that the page prints below the rows.
    pub rows_used: u64,
    pub rows_excluded: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_column: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by: BTreeMap<String, ExactI128>,
}

/// What a reader of the value has to know. Nothing here was repaired or left out of the value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "finding", rename_all = "snake_case", deny_unknown_fields)]
pub enum TableFinding {
    /// Rows that the parser could not accept, so the value does not cover them.
    RowsNotAccepted { rows: u64 },
    /// Used rows that look like a second copy of another row.
    DuplicateCandidates { rows: u64 },
    /// Used rows whose identifier had been counted already.
    RepeatedIdentifiers { rows: u64 },
    /// Used rows of a file of all states that name no state.
    NoState { rows: u64 },
    /// The publisher's national figure leaves out Puerto Rico and the Virgin Islands.
    TerritoriesNotIncluded,
    /// Words by which the claim picks rows and which stand in no row of the file in this column. Either the publisher
    /// has no such entry, or it writes the word in another way and the value lacks those rows.
    WordsNotInFile { column: String, words: Vec<String> },
    /// The year or quarter was not over when the file was captured.
    PeriodNotOver,
    /// The publisher estimated the figure and rounded it like this. Without `rounding` the description of the
    /// table does not say how.
    EstimatedByPublisher {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rounding: Option<PdfRounding>,
    },
    /// The publisher marks the figure as one that it may still revise.
    Preliminary,
    /// The file has later months or quarters too, so the publisher may have revised the figure since it first
    /// printed it.
    LaterPeriodsInFile,
    /// The value is a printed total whose rows could not be added up, because one of them has no figure.
    TotalNotChecked,
    /// The publisher prints a total that its own rows do not add up to.
    PrintedTotalDiffers {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        table: Option<String>,
        header_row: u32,
        row_sum: String,
        printed: String,
        difference: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableClaim {
    pub claim: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counted: Option<CountedKind>,
    pub value: ExactI128,
    pub unit: UnitBasisSpec,
    /// The value counts this many parts of one unit: 563250 with 1000 parts is 563.250. Without it the value counts
    /// whole units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts_per_unit: Option<u32>,
    pub support: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// When the file was captured.
    pub as_of: PosixNanos,
    /// When the file first became available. An adoption record names no outside witness of a time, and the
    /// capture time comes from the mirror's own clock, so this stays unknown.
    pub first_available: AvailabilityBound,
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

/// A column in which a row needs one of `values` to count.
struct Kept {
    name: &'static str,
    at: usize,
    values: &'static [&'static str],
    /// The values that no row of the file has had so far, of whatever place and time.
    unseen: Vec<&'static str>,
}

struct Tally<'a> {
    measure: &'static TableMeasure,
    request: &'a TableClaimRequest,
    value_column: usize,
    value_name: String,
    /// The printed total that the claim reads instead of rows, and whether its rows add up to it.
    total: Option<(i128, PdfVerdict)>,
    /// Columns and the contents that a row needs to be about the place and time asked for.
    scope: Vec<(usize, String)>,
    keep: Vec<Kept>,
    state_column: Option<usize>,
    by: Option<usize>,
    /// The columns with the footnotes and the mark of the newest month, and what they say about the row used.
    marks: Option<(usize, usize)>,
    marked: Vec<TableFinding>,
    /// A printed total that differs, by the number of the first row of its table.
    differing: BTreeMap<u64, TableFinding>,
    title_column: Option<usize>,
    /// Each identifier counted, with its content of the column `by`.
    identifiers: BTreeMap<String, String>,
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
            Place::Column(name) => scope.push((column(name)?, request.support.clone())),
            Place::Area(name) => {
                let code = area_code(&request.support).ok_or(ClaimError::IncompatibleScope)?;
                scope.push((column(name)?, code));
            }
            Place::Name(_) if request.support == EVERY_STATE => {}
            Place::Name(name) => {
                let state = state_name(&request.support).ok_or(ClaimError::IncompatibleScope)?;
                scope.push((column(name)?, state.to_owned()));
            }
        }
        match (&measure.period, request.period.as_deref()) {
            (Period::AtCapture, None) => {}
            (Period::Column(name), Some(year)) if is_year(year) => {
                scope.push((column(name)?, year.to_owned()));
            }
            (Period::Quarter(years, quarters), Some(period)) => {
                let (year, quarter) = quarter_of(period).ok_or(ClaimError::IncompatibleScope)?;
                scope.push((column(years)?, year.to_owned()));
                scope.push((column(quarters)?, quarter.to_owned()));
            }
            (Period::Month(years, months), Some(period)) => {
                let (year, month) = month_of(period).ok_or(ClaimError::IncompatibleScope)?;
                scope.push((column(years)?, year.to_owned()));
                scope.push((column(months)?, format!("M{month}")));
            }
            (Period::Heading, Some(period)) if is_year(period) || quarter_of(period).is_some() => {}
            (Period::Named, Some(year))
                if is_year(year) && years_named(record) == BTreeSet::from([year]) => {}
            _ => return Err(ClaimError::IncompatibleScope),
        }
        let mut marked = Vec::new();
        let (value_column, differing, title_column) = match &measure.quantity {
            Quantity::Count(_, name) => (column(name)?, BTreeMap::new(), None),
            Quantity::Printed(_, name) => {
                let at = column(name)?;
                require_unit(&header.columns[at], &COLUMN_DEFINED.into())?;
                (at, BTreeMap::new(), None)
            }
            Quantity::Index { column: name, .. } => {
                let at = column(name)?;
                require_unit(&header.columns[at], &SERIES_DEFINED.into())?;
                (at, BTreeMap::new(), None)
            }
            Quantity::Sum(unit, name) => {
                let at = column(name)?;
                let unit = serde_json::to_value(unit)
                    .map_err(|_| ClaimError::InvalidWitness("the claim's unit has no name"))?;
                require_unit(&header.columns[at], &unit)?;
                let title = record
                    .request
                    .workbook
                    .as_ref()
                    .and_then(|selected| selected.repeated_tables.as_ref()?.title_column.as_ref())
                    .and_then(|name| header.column(name));
                (at, differing_totals(record), title)
            }
            Quantity::Amount {
                heading,
                column,
                printed_in,
                ..
            } => {
                let table = record.request.pdf_table.as_ref();
                let period = request.period.as_deref().unwrap_or_default();
                let at = table
                    .filter(|table| table.heading.contains(heading))
                    .and_then(|_| header.column(&format!("{column}_{}", period.replace('-', "_"))))
                    .ok_or(ClaimError::IncompatibleScope)?;
                require_unit(&header.columns[at], &(*printed_in).into())?;
                let ends = |named: &str| day_after(&named.replace('_', "-"));
                let later = |other: &AcceptedColumn| {
                    let named = other.name.strip_prefix(column);
                    let named = named.and_then(|rest| rest.strip_prefix('_'));
                    named.and_then(ends) > ends(period)
                };
                if header.columns.iter().any(later) {
                    marked.push(TableFinding::LaterPeriodsInFile);
                }
                (at, BTreeMap::new(), None)
            }
        };
        let value_name = header.columns[value_column].name.clone();
        let total = match measure.place {
            Place::Name(_) if request.support == EVERY_STATE => {
                let total = printed_total(record, &value_name);
                Some(total.ok_or(ClaimError::IncompatibleScope)?)
            }
            _ => None,
        };
        // A figure that the publisher prints has its own row, and the claim refuses without it. A count or a sum only
        // gets smaller.
        let silent = matches!(measure.quantity, Quantity::Count(..) | Quantity::Sum(..));
        let kept = |&(name, values): &(&'static str, &'static [&'static str])| {
            Ok::<_, ClaimError>(Kept {
                name,
                at: column(name)?,
                values,
                unseen: if silent { values.to_vec() } else { Vec::new() },
            })
        };
        Ok(Self {
            measure,
            request,
            value_column,
            value_name,
            total,
            scope,
            keep: measure
                .keep
                .iter()
                .map(kept)
                .collect::<Result<_, ClaimError>>()?,
            state_column,
            by: measure.by.map(column).transpose()?,
            marks: match measure.quantity {
                Quantity::Index {
                    footnotes, newest, ..
                } => Some((column(footnotes)?, column(newest)?)),
                _ => None,
            },
            marked,
            differing,
            title_column,
            identifiers: BTreeMap::new(),
            value: 0,
            in_scope: 0,
            used: 0,
            duplicates: 0,
            repeated: 0,
            stateless: 0,
        })
    }

    fn add(&mut self, row: &AcceptedRow) -> Result<(), ClaimError> {
        if self.total.is_some() {
            return Ok(());
        }
        if let Some(TableFinding::PrintedTotalDiffers { table, .. }) =
            self.differing.get_mut(&row.row_number)
        {
            *table = self.title_column.and_then(|at| spelled(&row.cells[at]));
        }
        for kept in &mut self.keep {
            if !kept.unseen.is_empty() {
                let content = spelled(&row.cells[kept.at]);
                kept.unseen.retain(|word| content.as_deref() != Some(*word));
            }
        }
        let holds = |at: usize, values: &[&str]| {
            spelled(&row.cells[at]).is_some_and(|content| values.contains(&content.as_str()))
        };
        if !self
            .scope
            .iter()
            .all(|(at, wanted)| holds(*at, &[wanted.as_str()]))
        {
            return Ok(());
        }
        self.in_scope += 1;
        if !self.keep.iter().all(|kept| holds(kept.at, kept.values)) {
            return Ok(());
        }
        self.used += 1;
        self.duplicates += u64::from(row.is_duplicate_candidate);
        self.stateless += u64::from(
            self.state_column
                .is_some_and(|at| spelled(&row.cells[at]).is_none()),
        );
        let amount = match (&self.measure.quantity, &row.cells[self.value_column]) {
            (Quantity::Count(..), cell) => {
                let identifier = spelled(cell).ok_or(ClaimError::NoNumericRepresentation)?;
                let part = self.by.and_then(|at| spelled(&row.cells[at]));
                let part = part.unwrap_or_default();
                match self.identifiers.entry(identifier) {
                    Entry::Vacant(new) => new.insert(part),
                    Entry::Occupied(mut known) => {
                        // Rows of one identifier can differ in this column. The order of the lines must not decide.
                        let first = known.get_mut();
                        if first.is_empty() || (!part.is_empty() && part < *first) {
                            *first = part;
                        }
                        self.repeated += 1;
                        return Ok(());
                    }
                };
                1
            }
            // One row speaks for the place and time. A second one would count its activity twice.
            (Quantity::Printed(..) | Quantity::Amount { .. } | Quantity::Index { .. }, _)
                if self.used > 1 =>
            {
                return Err(ClaimError::DuplicateActivity);
            }
            (Quantity::Index { .. }, cell) => {
                self.read_marks(row)?;
                thousandths(cell).ok_or(ClaimError::NoNumericRepresentation)?
            }
            (_, CellValue::Integer { value, .. }) => *value,
            _ => return Err(ClaimError::NoNumericRepresentation),
        };
        self.value = plus(self.value, amount)?;
        Ok(())
    }

    /// Keeps what the publisher's marks say about an index number. A footnote that this code does not know may
    /// say that the number is no such number, so it refuses.
    fn read_marks(&mut self, row: &AcceptedRow) -> Result<(), ClaimError> {
        let Some((footnotes, newest)) = self.marks else {
            return Ok(());
        };
        match spelled(&row.cells[footnotes]).as_deref() {
            None => {}
            Some("P") => self.marked.push(TableFinding::Preliminary),
            Some(_) => {
                return Err(ClaimError::InvalidWitness(
                    "the index number has a footnote that the claim cannot read",
                ));
            }
        }
        if spelled(&row.cells[newest]).is_none() {
            self.marked.push(TableFinding::LaterPeriodsInFile);
        }
        Ok(())
    }

    fn finish(
        self,
        source: &SourceCatalogRow,
        record: &AdoptionRecord,
    ) -> Result<TableClaim, ClaimError> {
        // A place or time that the file never mentions is not a zero. A printed count or index also needs its row.
        let printed = matches!(
            self.measure.quantity,
            Quantity::Printed(..) | Quantity::Index { .. }
        );
        if self.total.is_none() && (self.in_scope == 0 || (printed && self.used == 0)) {
            return Err(ClaimError::EmptyPopulation);
        }
        let mut parts = BTreeMap::new();
        if self.by.is_some() {
            for part in self.identifiers.values() {
                *parts.entry(part.clone()).or_insert(0_i128) += 1;
            }
        }
        if self
            .keep
            .iter()
            .any(|kept| kept.unseen.len() == kept.values.len())
        {
            return Err(ClaimError::InvalidWitness(
                "the file has none of the words by which the claim picks its rows",
            ));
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
        for kept in self.keep.iter().filter(|kept| !kept.unseen.is_empty()) {
            findings.push(TableFinding::WordsNotInFile {
                column: kept.name.to_owned(),
                words: kept.unseen.iter().map(|word| (*word).to_owned()).collect(),
            });
        }
        if matches!(self.measure.place, Place::Area(_) | Place::Name(_))
            && self.request.support == EVERY_STATE
        {
            findings.push(TableFinding::TerritoriesNotIncluded);
        }
        let over = self.request.period.as_deref().and_then(day_after);
        if over.is_some_and(|day| record.vintage_tag < day) {
            findings.push(TableFinding::PeriodNotOver);
        }
        findings.extend(self.differing.into_values());
        findings.extend(self.marked);
        let printed = self.total.map_or(self.value, |(total, _)| total);
        let mut parts_per_unit = None;
        let (counted, unit, printed_in, value) = match &self.measure.quantity {
            Quantity::Count(kind, _) | Quantity::Printed(kind, _) => {
                (Some(*kind), UnitBasisSpec::Count, None, printed)
            }
            Quantity::Sum(unit, _) => (None, unit.clone(), None, printed),
            Quantity::Amount {
                printed_in,
                scale,
                unit,
                ..
            } => {
                let table = record.request.pdf_table.as_ref();
                let totals = table.and_then(|table| table.totals.as_ref());
                findings.push(TableFinding::EstimatedByPublisher {
                    rounding: totals.map(|totals| totals.rounding),
                });
                let value = printed.checked_mul(*scale).ok_or(MoneyError::Overflow)?;
                (None, unit.clone(), Some((*printed_in).to_owned()), value)
            }
            Quantity::Index { base, .. } => {
                findings.push(TableFinding::EstimatedByPublisher { rounding: None });
                parts_per_unit = Some(THOUSANDTHS);
                let points = Some(format!("points, {base} = 100"));
                (None, UnitBasisSpec::Index, points, printed)
            }
        };
        if matches!(self.total, Some((_, verdict)) if verdict != PdfVerdict::Match) {
            findings.push(TableFinding::TotalNotChecked);
        }
        Ok(TableClaim {
            claim: self.measure.id.to_owned(),
            counted,
            value: ExactI128(value),
            unit,
            parts_per_unit,
            support: BTreeSet::from([self.request.support.clone()]),
            period: self.request.period.clone(),
            as_of: record.retrieved_at,
            first_available: AvailabilityBound::Unknown,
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
                column: self.value_name,
                printed_in,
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
                by: parts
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
            let mut known = total.support.iter();
            if known.any(|known| claim.support.iter().any(|more| overlap(known, more))) {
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

/// The year and the quarter of a period such as `2026-Q1`.
fn quarter_of(period: &str) -> Option<(&str, &str)> {
    period
        .split_once("-Q")
        .filter(|(year, quarter)| is_year(year) && matches!(*quarter, "1" | "2" | "3" | "4"))
}

/// The year and the number of a month such as `2026-11`. A year alone stands for its average, which BLS numbers 13.
fn month_of(period: &str) -> Option<(&str, &str)> {
    const MONTHS: [&str; 12] = [
        "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
    ];
    let named = match period.split_once('-') {
        None => (period, "13"),
        Some(month) => Some(month).filter(|(_, month)| MONTHS.contains(month))?,
    };
    Some(named).filter(|(year, _)| is_year(year))
}

/// The first day after a year, a quarter or a month, written like the day of a capture.
fn day_after(period: &str) -> Option<String> {
    let (year, part) = period.split_once('-').unwrap_or((period, "12"));
    let last_month: u32 = match part.strip_prefix('Q') {
        Some(quarter) => quarter.parse::<u32>().ok()?.checked_mul(3)?,
        None => part.parse().ok()?,
    };
    let year: u32 = year.parse().ok()?;
    Some(if last_month == 12 {
        format!("{:04}-01-01", year + 1)
    } else {
        format!("{year:04}-{:02}-01", last_month + 1)
    })
}

/// A number with at most three decimals, such as `563.250`, in thousandths. An empty or withheld cell has none.
fn thousandths(cell: &CellValue) -> Option<i128> {
    let text = spelled(cell)?;
    let (whole, decimals) = text.split_once('.').unwrap_or((&text, "0"));
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || !digits(decimals) || decimals.len() > 3 {
        return None;
    }
    format!("{whole}{decimals:0<3}").parse().ok()
}

/// A column in which no cell holds a number has no unit, and then no row can be used either.
fn require_unit(column: &AcceptedColumn, unit: &serde_json::Value) -> Result<(), ClaimError> {
    match &column.unit_native {
        Some(native) if unit != native.as_str() => Err(UnitsError::IncompatibleBasis(
            "the table's column has another unit than the claim",
        )
        .into()),
        _ => Ok(()),
    }
}

/// Postal codes, the numbers that the Census gives the same places, and their names.
const STATES: &[(&str, &str, &str)] = &[
    ("AK", "02", "Alaska"),
    ("AL", "01", "Alabama"),
    ("AR", "05", "Arkansas"),
    ("AZ", "04", "Arizona"),
    ("CA", "06", "California"),
    ("CO", "08", "Colorado"),
    ("CT", "09", "Connecticut"),
    ("DC", "11", "District of Columbia"),
    ("DE", "10", "Delaware"),
    ("FL", "12", "Florida"),
    ("GA", "13", "Georgia"),
    ("HI", "15", "Hawaii"),
    ("IA", "19", "Iowa"),
    ("ID", "16", "Idaho"),
    ("IL", "17", "Illinois"),
    ("IN", "18", "Indiana"),
    ("KS", "20", "Kansas"),
    ("KY", "21", "Kentucky"),
    ("LA", "22", "Louisiana"),
    ("MA", "25", "Massachusetts"),
    ("MD", "24", "Maryland"),
    ("ME", "23", "Maine"),
    ("MI", "26", "Michigan"),
    ("MN", "27", "Minnesota"),
    ("MO", "29", "Missouri"),
    ("MS", "28", "Mississippi"),
    ("MT", "30", "Montana"),
    ("NC", "37", "North Carolina"),
    ("ND", "38", "North Dakota"),
    ("NE", "31", "Nebraska"),
    ("NH", "33", "New Hampshire"),
    ("NJ", "34", "New Jersey"),
    ("NM", "35", "New Mexico"),
    ("NV", "32", "Nevada"),
    ("NY", "36", "New York"),
    ("OH", "39", "Ohio"),
    ("OK", "40", "Oklahoma"),
    ("OR", "41", "Oregon"),
    ("PA", "42", "Pennsylvania"),
    ("PR", "72", "Puerto Rico"),
    ("RI", "44", "Rhode Island"),
    ("SC", "45", "South Carolina"),
    ("SD", "46", "South Dakota"),
    ("TN", "47", "Tennessee"),
    ("TX", "48", "Texas"),
    ("UT", "49", "Utah"),
    ("VA", "51", "Virginia"),
    ("VI", "78", "Virgin Islands"),
    ("VT", "50", "Vermont"),
    ("WA", "53", "Washington"),
    ("WI", "55", "Wisconsin"),
    ("WV", "54", "West Virginia"),
    ("WY", "56", "Wyoming"),
];

fn state_number(postal: &str) -> Option<&'static str> {
    let found = STATES.iter().find(|(code, ..)| *code == postal);
    found.map(|(_, number, _)| *number)
}

fn state_name(postal: &str) -> Option<&'static str> {
    let found = STATES.iter().find(|(code, ..)| *code == postal);
    found.map(|(.., name)| *name)
}

/// The name of the state or nation that a claim's support stands for. A county has none here.
pub fn place_name(support: &str) -> Option<&'static str> {
    if support == EVERY_STATE {
        return Some("United States");
    }
    state_name(support)
}

/// The support of a claim about a state or nation, by its name: the reverse of [`place_name`].
pub fn place_code(name: &str) -> Option<&'static str> {
    if name == "United States" {
        return Some(EVERY_STATE);
    }
    let found = STATES.iter().find(|(.., state)| *state == name);
    found.map(|(postal, ..)| *postal)
}

/// The area code of a claim's support. A state is asked for by its postal code only, so that one place has one
/// name.
fn area_code(support: &str) -> Option<String> {
    if support == EVERY_STATE {
        return Some("US000".to_owned());
    }
    let digits = support.len() == 5 && support.bytes().all(|byte| byte.is_ascii_digit());
    if digits && !support.ends_with("000") {
        return Some(support.to_owned());
    }
    state_number(support).map(|number| format!("{number}000"))
}

/// Whether two supports share ground: the same place, the nation, or a state and a county in it.
fn overlap(a: &str, b: &str) -> bool {
    let holds = |state: &str, county: &str| {
        county.len() == 5 && state_number(state).is_some_and(|number| county.starts_with(number))
    };
    a == b || [a, b].contains(&EVERY_STATE) || holds(a, b) || holds(b, a)
}

/// The years that the file's address and the name of its sheet have as numbers of their own. With two of them nobody
/// can tell which one the rows are about.
fn years_named(record: &AdoptionRecord) -> BTreeSet<&str> {
    let texts = [Some(record.retrieved_url.as_str()), sheet(record)];
    texts
        .into_iter()
        .flatten()
        .flat_map(|text| text.split(|c: char| !c.is_ascii_digit()))
        .filter(|number| is_year(number) && matches!(&number[..2], "19" | "20"))
        .collect()
}

fn sheet(record: &AdoptionRecord) -> Option<&str> {
    let selected = record.request.workbook.as_ref()?;
    Some(&selected.sheet)
}

/// The total that a page prints below a column, and whether the column's rows add up to it.
fn printed_total(record: &AdoptionRecord, column: &str) -> Option<(i128, PdfVerdict)> {
    let lines = &record.summary.pdf_table.as_ref()?.margins.lines;
    let line = lines
        .iter()
        .find(|line| matches!(&line.line, PdfLine::Column(name) if name == column))?;
    Some((line.printed_total.as_ref()?.parse().ok()?, line.verdict))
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
