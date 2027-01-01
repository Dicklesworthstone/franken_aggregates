//! Claims from stored rows (BD-019.07). Every table is invented, and every expected value was added up by
//! hand from the rows printed beside it.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use fquarry_core::contract::ClaimError;
use fquarry_core::data_contract::rights::{LicenceTierKey, UnitBasisSpec};
use fquarry_core::data_contract::sources::{SourceCatalogRow, decode_sources_registry_strict};
use fquarry_core::data_contract::table_claim::{
    CountedKind, TableClaim, TableClaimRequest, TableFinding, place_code, place_name, table_claims,
};
use fquarry_core::money::ExactRatio;
use fquarry_wire::corpus::pdf_table::{
    PdfExtractorIdentity, PdfLine, PdfLineReport, PdfMarginEvidence, PdfMarginReport, PdfRounding,
    PdfTableProvenance, PdfVerdict,
};
use fquarry_wire::corpus::quarantine_worker::{
    PrintedSubtotal, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerSummary,
    RepeatedTables, RepeatedTablesReport, TableSubtotal, WorkbookProvenance, WorkbookSelection,
};
use fquarry_wire::corpus::table_rows::{
    ACCEPTED_ROWS_SCHEMA, ADOPTION_SCHEMA, AbsenceReason, AcceptedColumn, AcceptedRow,
    AcceptedRowsHeader, AcceptedRowsReader, AcceptedRowsWriter, AdoptionRecord, CellValue,
    Untrusted,
};
use fquarry_wire::corpus::{ArtifactOriginWire, QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

const MINES: &str = "MINE_ID|CURRENT_MINE_STATUS|STATE|PRIMARY_CANVASS|PRIMARY_SIC_CD";
const HOURS: &str = "MINE_ID|STATE_ABBR|CALENDAR_YR|ANNUAL_HRS|C_M_IND";
const PERMITS: &str = "OPERATOR_NAME|PERMIT_ID|PRODUCTION_TONS|COUNTY";
const QCEW: &str =
    "area_fips|agglvl_code|own_code|industry_code|size_code|year|qtr|qtrly_estabs|month3_emplvl";
/// 2026-11-30T00:00:00Z.
const CAPTURED: PosixNanos = PosixNanos(1_795_996_800_000_000_000);

struct Table {
    source: SourceCatalogRow,
    record: AdoptionRecord,
    rows: Vec<u8>,
}

/// Stores rows written as `a|b|c`. Digits become integers of `unit`, but a code such as `01000` stays text.
/// `W` is a withheld value and nothing an empty cell. A row that starts with `*` is a duplicate candidate.
fn table(source_id: &str, columns: &str, unit: &str, rows: &[&str]) -> Table {
    let registry = include_str!("../../../registries/sources.toml");
    let source = decode_sources_registry_strict(registry)
        .unwrap()
        .0
        .sources
        .into_iter()
        .find(|source| source.source_id == source_id)
        .unwrap();
    let rows: Vec<_> = (1..)
        .zip(rows)
        .map(|(row_number, row)| AcceptedRow {
            row_number,
            is_duplicate_candidate: row.starts_with('*'),
            cells: row
                .trim_start_matches('*')
                .split('|')
                .map(|text| match text {
                    "" => CellValue::Empty,
                    "W" => CellValue::Absent {
                        raw_token: "W".into(),
                        reason: AbsenceReason::AgencySuppressed,
                    },
                    text if text.len() > 1 && text.starts_with('0') => CellValue::Text {
                        value: Untrusted::new(text.into()),
                    },
                    text => text.parse().map_or_else(
                        |_| CellValue::Text {
                            value: Untrusted::new(text.into()),
                        },
                        |value| CellValue::Integer {
                            value,
                            unit_native: unit.into(),
                        },
                    ),
                })
                .collect(),
        })
        .collect();
    let columns = (0..).zip(columns.split('|')).map(|(at, name)| {
        let number = |row: &AcceptedRow| matches!(row.cells[at], CellValue::Integer { .. });
        AcceptedColumn {
            name: name.into(),
            unit_native: rows.iter().any(number).then(|| unit.into()),
        }
    });
    let count = rows.len() as u64;
    let header = AcceptedRowsHeader {
        schema: ACCEPTED_ROWS_SCHEMA.into(),
        source_id: source_id.into(),
        dialect_id: source.dialect_id.clone(),
        content_sha256: sha256_wire_digest(b"invented file"),
        report_sha256: sha256_wire_digest(b"invented report"),
        columns: columns.collect(),
        rows: count,
    };
    let record = AdoptionRecord {
        schema: ADOPTION_SCHEMA.into(),
        receipt_sha256: sha256_wire_digest(b"invented receipt"),
        retrieved_url: "https://example.org/table".into(),
        retrieved_at: CAPTURED,
        endpoint_status: "Live".into(),
        origin: ArtifactOriginWire::RealPublicCapture,
        vintage_tag: "2026-11-30".into(),
        terms_sha256: sha256_wire_digest(b"invented terms"),
        rows_sha256: sha256_wire_digest(b"set below"),
        request: QuarantineWorkerRequest {
            schema: QUARANTINE_WORKER_SCHEMA.into(),
            source_id: source_id.into(),
            dialect_id: source.dialect_id.clone(),
            content_sha256: header.content_sha256.clone(),
            dialect_registry_sha256: sha256_wire_digest(b"invented registry"),
            check_pii: true,
            workbook: None,
            json_table: None,
            pdf_table: None,
        },
        summary: QuarantineWorkerSummary {
            report: QuarantineReportWire {
                source_id: source_id.into(),
                dialect_id: source.dialect_id.clone(),
                rows_in: count,
                rows_accepted: count,
                rows_quarantined: 0,
                rows_excluded: 0,
                rows_dropped: 0,
                structural_subtotals_tagged: 0,
                duplicate_candidates_flagged: 0,
                pii_tokens_detected: 0,
                quarantine_sha256: header.report_sha256.clone(),
            },
            suppressed_cells_count: 0,
            accepted_tons_sum: "0".into(),
            parsed_ole2_biff8: false,
            zip_member: None,
            workbook: None,
            biff8_workbook: None,
            json_table: None,
            pdf_table: None,
            unescaped_quoting: None,
        },
    };
    let mut writer = AcceptedRowsWriter::new(Vec::new(), header).unwrap();
    for row in &rows {
        writer.push(row).unwrap();
    }
    let rows = writer.finish().unwrap();
    let rows_sha256 = sha256_wire_digest(&rows);
    Table {
        source,
        record: AdoptionRecord {
            rows_sha256,
            ..record
        },
        rows,
    }
}

impl Table {
    /// Asks for `(claim, support, year or nothing)`.
    fn ask(&self, asked: &[(&str, &str, &str)]) -> Result<Vec<TableClaim>, ClaimError> {
        let requests: Vec<_> = asked
            .iter()
            .map(|(claim, support, period)| TableClaimRequest {
                claim: (*claim).into(),
                support: (*support).into(),
                period: (!period.is_empty()).then(|| (*period).into()),
            })
            .collect();
        let rows = AcceptedRowsReader::open(&self.rows, &self.record.rows_sha256).unwrap();
        table_claims(&self.source, &self.record, rows, &requests)
    }

    fn one(&self, claim: &str, support: &str, period: &str) -> Result<TableClaim, ClaimError> {
        Ok(self.ask(&[(claim, support, period)])?.remove(0))
    }
}

fn refusal<T: std::fmt::Debug>(result: Result<T, ClaimError>) -> (&'static str, u8) {
    let error = result.unwrap_err();
    (error.code(), error.exit_code())
}

const STONE: &str = "msha.mines.stone_sand_gravel";
const WORKED: &str = "msha.hours.metal_nonmetal";
const TONS: &str = "pa.dep_im.production";
const PERMIT_COUNT: &str = "pa.dep_im.permits";
const REFUSED: (&str, u8) = ("FQUARRY-REF-101", 3);

fn mines() -> Table {
    table(
        "msha.mines",
        MINES,
        "hours",
        &[
            "100001|Active|PA|Stone|142200",
            "100002|Intermittent|PA|SandAndGravel|144200",
            "100003|Abandoned|PA|Stone|142200",
            "100004|Active|PA|Bituminous|122200",
            "100005|Active|VA|Stone|324100",
            "100006|Temporarily Idled|TX|Stone|142200",
        ],
    )
}

fn permits(rows: &[&str]) -> Table {
    let mut table = table("pa.dep_im", PERMITS, "source_ton_unverified", rows);
    table.record.retrieved_url = "https://example.org/reports/2025/2025Mines.xlsx".into();
    table
}

#[test]
fn mines_are_counted_by_state_and_the_states_add_up_to_the_nation() {
    let table = mines();
    let asked = ["US", "PA", "VA", "TX"].map(|support| (STONE, support, ""));
    let claims = table.ask(&asked).unwrap();
    let values: Vec<_> = claims.iter().map(|claim| claim.value.0).collect();
    assert_eq!(values, [3, 2, 1, 0]);

    let nation = &claims[0];
    assert_eq!(nation.counted, Some(CountedKind::MineId));
    assert_eq!(nation.unit, UnitBasisSpec::Count);
    assert_eq!(nation.as_of, CAPTURED);
    let method = &nation.method;
    assert_eq!(
        (method.rows_total, method.rows_used, method.rows_excluded),
        (6, 3, 3)
    );
    assert_eq!(
        method.selected,
        BTreeMap::from([
            (
                "CURRENT_MINE_STATUS".into(),
                vec!["Active".into(), "Intermittent".into()]
            ),
            (
                "PRIMARY_CANVASS".into(),
                vec!["Stone".into(), "SandAndGravel".into()]
            ),
        ])
    );
    // One quarry, one gravel pit and one cement plant, which MSHA also lists under stone.
    let by: Vec<_> = method.by.iter().map(|(code, n)| (&**code, n.0)).collect();
    assert_eq!(by, [("142200", 1), ("144200", 1), ("324100", 1)]);
    assert!(nation.findings.is_empty());

    let source = &nation.source;
    assert_eq!(source.publisher, "USDOL MSHA");
    assert_eq!(source.licence.key(), LicenceTierKey::T1);
    assert_eq!(source.content_sha256, sha256_wire_digest(b"invented file"));
    assert_eq!(source.rows_sha256, sha256_wire_digest(&table.rows));
    let shown = serde_json::to_value(nation).unwrap();
    assert_eq!(shown["value"], "3");
    assert_eq!(shown["counted"], "mine_id");
    assert_eq!(shown["unit"], "count");
    // The mirror's own clock does not prove when the file first appeared.
    assert_eq!(shown["first_available"], "Unknown");

    let states = TableClaim::sum(&claims[1..]).unwrap();
    assert_eq!(states.value, nation.value);
    assert_eq!(states.method, nation.method);
    assert!(states.support.iter().eq(["PA", "TX", "VA"]));
}

#[test]
fn a_place_or_time_that_the_file_does_not_cover_is_refused() {
    let table = mines();
    for (support, period) in [("ZZ", ""), ("", ""), ("PA", "2026")] {
        assert_eq!(refusal(table.one(STONE, support, period)), REFUSED);
    }
    // A measure of another file, and one that does not exist.
    for claim in [WORKED, "msha.mines.tons"] {
        assert_eq!(refusal(table.one(claim, "PA", "")), REFUSED);
    }

    let permits = permits(&["Invented Pit|P1|100|Invented County"]);
    assert_eq!(permits.one(TONS, "PA", "2025").unwrap().value.0, 100);
    for (support, period) in [("PA", "2024"), ("PA", ""), ("US", "2025"), ("VA", "2025")] {
        assert_eq!(refusal(permits.one(TONS, support, period)), REFUSED);
    }
    // A longer number is not a year.
    let mut unnamed = permits;
    unnamed.record.retrieved_url = "https://example.org/20251/12025.xlsx".into();
    assert_eq!(refusal(unnamed.one(TONS, "PA", "2025")), REFUSED);
}

#[test]
fn mines_and_permits_are_never_added_divided_or_compared() {
    let mines = mines();
    let permits = permits(&["Invented Pit|P1|100|A", "Invented Bank|P2|5|A"]);
    let mine = mines.one(STONE, "PA", "").unwrap();
    let permit = permits.one(PERMIT_COUNT, "PA", "2025").unwrap();
    let tons = permits.one(TONS, "PA", "2025").unwrap();
    // The two numbers are equal, and still not of one kind.
    assert_eq!(mine.value, permit.value);
    assert_eq!(permit.counted, Some(CountedKind::Permit));
    for (a, b) in [(&mine, &permit), (&permit, &mine), (&permit, &tons)] {
        assert_eq!(refusal(TableClaim::sum(&[a.clone(), b.clone()])), REFUSED);
        assert_eq!(refusal(a.ratio(b)), REFUSED);
        assert_eq!(refusal(a.compare(b)), REFUSED);
    }

    let nation = mines.one(STONE, "US", "").unwrap();
    assert_eq!(mine.ratio(&nation).unwrap(), ExactRatio::new(2, 3).unwrap());
    assert_eq!(mine.compare(&nation).unwrap(), Ordering::Less);
    // Pennsylvania is already in the nation, and in itself.
    for other in [&nation, &mine] {
        let both = [other.clone(), mine.clone()];
        assert_eq!(refusal(TableClaim::sum(&both)), REFUSED);
    }
    assert_eq!(refusal(TableClaim::sum(&[])), REFUSED);
    let none = mines.one(STONE, "TX", "").unwrap();
    assert_eq!(refusal(mine.ratio(&none)), ("FQUARRY-REF-104", 3));

    let mut invented = mines;
    invented.record.origin = ArtifactOriginWire::SyntheticFixture;
    let invented = invented.one(STONE, "VA", "").unwrap();
    assert!(invented.source.synthetic && !mine.source.synthetic);
    assert_eq!(refusal(mine.compare(&invented)), REFUSED);
}

#[test]
fn an_identifier_counts_once_and_its_other_rows_are_reported() {
    // The last two rows do not count. They hold the other words that the claim looks for.
    let mut rows = [
        "*1|Active|PA|Stone|142200",
        "*1|Active|PA|Stone|142200",
        "2|Active|VA|Stone|",
        "2|Active|VA|Stone|142300",
        "2|Active|VA|Stone|142900",
        "3|Active||Stone|142200",
        "4|Intermittent|TX|Coal|122200",
        "5|Abandoned|TX|SandAndGravel|144200",
    ];
    let table = self::table("msha.mines", MINES, "hours", &rows);
    let [pa, va, us] = ["PA", "VA", "US"].map(|place| table.one(STONE, place, "").unwrap());
    assert_eq!((pa.value.0, va.value.0, us.value.0), (1, 1, 3));
    let repeated = |rows| TableFinding::RepeatedIdentifiers { rows };
    let copies = TableFinding::DuplicateCandidates { rows: 2 };
    assert_eq!(pa.findings, [copies.clone(), repeated(1)]);
    assert_eq!(va.findings, [repeated(2)]);
    let stateless = TableFinding::NoState { rows: 1 };
    assert_eq!(us.findings, [copies.clone(), repeated(3), stateless]);
    let sum = TableClaim::sum(&[pa, va]).unwrap();
    assert_eq!(sum.value.0, 2);
    assert_eq!(sum.findings, [copies, repeated(3)]);

    // The rows of mine 2 have no code and two others. It stands under the first code, whatever the order of the lines.
    rows.reverse();
    let turned = self::table("msha.mines", MINES, "hours", &rows);
    let turned = turned.one(STONE, "US", "").unwrap();
    for claim in [&us, &turned] {
        let by: Vec<_> = claim.method.by.iter().map(|(at, n)| (&**at, n.0)).collect();
        assert_eq!(by, [("142200", 2), ("142300", 1)]);
    }

    let nameless = self::table("msha.mines", MINES, "hours", &["|Active|PA|Stone|142200"]);
    assert_eq!(
        refusal(nameless.one(STONE, "PA", "")),
        ("FQUARRY-REF-201", 3)
    );
}

/// A publisher can rename a status or a canvass. Then fewer rows count, and the value alone does not show it.
#[test]
fn a_word_that_the_file_does_not_have_is_named_or_refuses() {
    let lacking = |column: &str, words: &[&str]| TableFinding::WordsNotInFile {
        column: column.into(),
        words: words.iter().map(|word| (*word).into()).collect(),
    };

    // No status of the file is one that the claim looks for: that is no state without mines.
    let status = |word| {
        let row = format!("1|{word}|PA|Stone|142200");
        let rows = [&row, "2|Abandoned|PA|SandAndGravel|144200"];
        table("msha.mines", MINES, "hours", &rows).one(STONE, "PA", "")
    };
    assert_eq!(status("Active").unwrap().value.0, 1);
    assert_eq!(refusal(status("Producing")), ("FQUARRY-REF-234", 8));
    assert_eq!(refusal(status("")), ("FQUARRY-REF-234", 8));

    // One canvass has another name, so its two mines are missing in the count.
    let canvass = |gravel| {
        let gravel = ["2", "3"].map(|number| format!("{number}|Active|PA|{gravel}|144200"));
        let rows = [
            "1|Active|PA|Stone|142200",
            &gravel[0],
            &gravel[1],
            "4|Intermittent|VA|Stone|142300",
        ];
        table("msha.mines", MINES, "hours", &rows).one(STONE, "PA", "")
    };
    let known = canvass("SandAndGravel").unwrap();
    assert_eq!(known.value.0, 3);
    assert!(known.findings.is_empty());
    let renamed = canvass("Sand & Gravel").unwrap();
    assert_eq!(renamed.value.0, 1);
    let gravel = lacking("PRIMARY_CANVASS", &["SandAndGravel"]);
    assert_eq!(renamed.findings, [gravel]);

    // A word that stands only in another state's rows is known, so Texas has a true zero. The sum of two states names
    // the missing ones once.
    assert!(mines().one(STONE, "TX", "").unwrap().findings.is_empty());
    let rows = ["1|Active|PA|Stone|142200", "2|Active|VA|Stone|142200"];
    let two = table("msha.mines", MINES, "hours", &rows);
    let claims = two.ask(&[(STONE, "PA", ""), (STONE, "VA", "")]).unwrap();
    let both = TableClaim::sum(&claims).unwrap();
    let status = lacking("CURRENT_MINE_STATUS", &["Intermittent"]);
    let canvass = lacking("PRIMARY_CANVASS", &["SandAndGravel"]);
    assert_eq!((both.value.0, both.findings), (2, vec![status, canvass]));

    // A printed figure has its own row. That the file has no county says nothing about the nation.
    let nation = ["US000|18|5|212312|0|2026|1|9|100"];
    let nation = table("bls.qcew", QCEW, "column_defined", &nation);
    let nation = nation.one(QUARRIES, "US", SPRING).unwrap();
    assert_eq!(nation.findings, [TableFinding::TerritoriesNotIncluded]);
}

#[test]
fn a_file_whose_address_or_sheet_names_another_year_too_has_no_year() {
    let mut permits = permits(&["Invented Pit|P1|100|A"]);
    let mut named = |address: &str, sheet: Option<&str>| {
        permits.record.retrieved_url = format!("https://example.org/{address}.xlsx");
        permits.record.request.workbook = sheet.map(|sheet| WorkbookSelection {
            sheet: sheet.into(),
            header_row: 1,
            first_data_row: 2,
            last_data_row: 2,
            columns: Vec::new(),
            repeated_tables: None,
        });
        ["2024", "2025", "2026"].map(|year| permits.one(TONS, "PA", year).is_ok())
    };
    let (only_2025, none) = ([false, true, false], [false; 3]);
    assert_eq!(named("2025/2025Mines", None), only_2025);
    assert_eq!(named("2025/Mines", Some("2025 Mines")), only_2025);
    assert_eq!(named("Mines", Some("2025")), only_2025);
    // The number of a form is no year.
    assert_eq!(named("form-5600/2025Mines", None), only_2025);
    assert_eq!(named("2026/2025Mines", None), none);
    assert_eq!(named("2025/Mines", Some("2024 Mines")), none);
    assert_eq!(named("Mines", Some("2024-2025")), none);
    assert_eq!(named("Mines", Some("Mines")), none);
}

#[test]
fn hours_are_added_for_one_year_and_a_missing_one_refuses() {
    let rows = [
        "100001|PA|2025|1000|M",
        "100001|PA|2025|250|M",
        "100002|VA|2025|40|M",
        "100003|PA|2025|9999|C",
        "100001|PA|2024|7|M",
        "100001|PA|2026|5|M",
    ];
    let table = table("msha.hours", HOURS, "hours", &rows);
    let ask = |place, year| table.one(WORKED, place, year);
    let [pa, va, us] = ["PA", "VA", "US"].map(|place| ask(place, "2025").unwrap());
    assert_eq!((pa.value.0, va.value.0, us.value.0), (1250, 40, 1290));
    assert_eq!((pa.counted, &pa.unit), (None, &UnitBasisSpec::Hours));
    assert_eq!(
        TableClaim::sum(&[pa.clone(), va.clone()]).unwrap().value,
        us.value
    );
    assert!(pa.findings.is_empty());

    let earlier = ask("PA", "2024").unwrap();
    assert_eq!(earlier.value.0, 7);
    assert_eq!(pa.compare(&earlier).unwrap(), Ordering::Greater);
    assert_eq!(refusal(TableClaim::sum(&[va, earlier])), REFUSED);
    // The file was captured in November 2026.
    assert_eq!(
        ask("PA", "2026").unwrap().findings,
        [TableFinding::PeriodNotOver]
    );
    for year in ["2023", "25", "", "MMXX"] {
        assert_eq!(refusal(ask("PA", year)), REFUSED);
    }

    for missing in [
        "100009|PA|2025||M",
        "100009|PA|2025|W|M",
        "100009|PA|2025|n/a|M",
    ] {
        let mut rows = rows.to_vec();
        rows.push(missing);
        let table = self::table("msha.hours", HOURS, "hours", &rows);
        assert_eq!(
            refusal(table.one(WORKED, "PA", "2025")),
            ("FQUARRY-REF-201", 3)
        );
        // It says nothing about another state.
        assert_eq!(table.one(WORKED, "VA", "2025").unwrap().value.0, 40);
    }
    let tons = self::table("msha.hours", HOURS, "source_ton_unverified", &rows);
    assert_eq!(
        refusal(tons.one(WORKED, "PA", "2025")),
        ("FQUARRY-REF-102", 3)
    );
}

/// Invented quarries by nation, state and county. Two rows are of another owner and another industry.
fn quarries() -> Table {
    table(
        "bls.qcew",
        QCEW,
        "column_defined",
        &[
            "US000|18|5|212312|0|2026|1|9|100",
            "01000|58|5|212312|0|2026|1|2|0",
            "48000|58|5|212312|0|2026|1|4|60",
            "48000|58|3|212312|0|2026|1|7|70",
            "48000|58|5|212321|0|2026|1|8|80",
            "48000|58|5|212312|0|2026|4|5|61",
            "48091|78|5|212312|0|2026|1|3|60",
            "48497|78|5|212312|0|2026|1|1|W",
            "42000|58|5|212312|0|2026|1|3|W",
            "72000|58|5|212312|0|2026|1|1|5",
        ],
    )
}
const QUARRIES: &str = "bls.qcew.crushed_limestone.establishments";
const JOBS: &str = "bls.qcew.crushed_limestone.jobs_in_third_month";
const SPRING: &str = "2026-Q1";

#[test]
fn a_printed_count_is_read_for_a_nation_state_or_county_and_quarter() {
    let table = quarries();
    let places = ["US", "TX", "AL", "PA", "48091", "48497"];
    let asked = places.map(|place| (QUARRIES, place, SPRING));
    let claims = table.ask(&asked).unwrap();
    let values: Vec<_> = claims.iter().map(|claim| claim.value.0).collect();
    assert_eq!(values, [9, 4, 2, 3, 3, 1]);
    let jobs = |place| table.one(JOBS, place, SPRING);
    // A printed 0 is a number. A withheld figure is not, and refuses.
    assert_eq!(jobs("AL").unwrap().value.0, 0);
    assert_eq!(jobs("48091").unwrap().value.0, 60);
    for withheld in ["PA", "48497"] {
        assert_eq!(refusal(jobs(withheld)), ("FQUARRY-REF-201", 3));
    }

    let texas = &claims[1];
    assert_eq!(texas.counted, Some(CountedKind::Establishment));
    assert_eq!(jobs("TX").unwrap().counted, Some(CountedKind::Job));
    assert_eq!(texas.unit, UnitBasisSpec::Count);
    assert_eq!(texas.period.as_deref(), Some(SPRING));
    assert_eq!(texas.method.column, "qtrly_estabs");
    assert_eq!((texas.method.rows_total, texas.method.rows_used), (10, 1));
    assert_eq!(texas.method.selected["industry_code"], ["212312"]);
    assert_eq!(texas.method.selected["own_code"], ["5"]);
    assert!(texas.findings.is_empty());
    assert_eq!(claims[0].findings, [TableFinding::TerritoriesNotIncluded]);
    // The file was captured in November 2026, before the fourth quarter was over.
    let winter = table.one(QUARRIES, "TX", "2026-Q4").unwrap();
    assert_eq!(winter.value.0, 5);
    assert_eq!(winter.findings, [TableFinding::PeriodNotOver]);

    for (place, period) in [
        ("48000", SPRING),
        ("US000", SPRING),
        ("48", SPRING),
        ("ZZ", SPRING),
        ("48001", SPRING),
        ("VA", SPRING),
        ("TX", "2026-Q2"),
        ("TX", "2025-Q1"),
        ("TX", "2026-Q5"),
        ("TX", "2026-Q01"),
        ("TX", "2026"),
        ("TX", ""),
    ] {
        assert_eq!(refusal(table.one(QUARRIES, place, period)), REFUSED);
    }
}

#[test]
fn printed_counts_add_up_only_over_places_that_share_no_ground() {
    let table = quarries();
    let one = |place: &str| table.one(QUARRIES, place, SPRING).unwrap();
    let total = |places: &[&str]| {
        let claims: Vec<_> = places.iter().map(|place| one(place)).collect();
        TableClaim::sum(&claims)
    };
    assert_eq!(total(&["TX", "AL", "PA"]).unwrap().value.0, 9);
    assert_eq!(total(&["48091", "48497", "AL"]).unwrap().value.0, 6);
    for places in [
        ["TX", "48091"],
        ["48091", "TX"],
        ["US", "PR"],
        ["48091", "US"],
        ["TX", "TX"],
    ] {
        assert_eq!(refusal(total(&places)), REFUSED);
    }
    // Establishments and jobs are two kinds of thing.
    let jobs = table.one(JOBS, "TX", SPRING).unwrap();
    assert_eq!(refusal(one("TX").compare(&jobs)), REFUSED);

    // Two rows for one place and time are not one printed count.
    let row = "48000|58|5|212312|0|2026|1|4|60";
    let twice = self::table("bls.qcew", QCEW, "column_defined", &[row, row]);
    assert_eq!(refusal(twice.one(QUARRIES, "TX", SPRING)), REFUSED);
    let hours = self::table("bls.qcew", QCEW, "hours", &[row]);
    let wrong_unit = refusal(hours.one(QUARRIES, "TX", SPRING));
    assert_eq!(wrong_unit, ("FQUARRY-REF-102", 3));
}

/// The numbers in the order of the Census, which is the order of the states' names.
#[test]
fn every_state_is_found_by_its_postal_code() {
    let places = "01AL 02AK 04AZ 05AR 06CA 08CO 09CT 10DE 11DC 12FL 13GA 15HI 16ID 17IL 18IN 19IA 20KS 21KY 22LA \
        23ME 24MD 25MA 26MI 27MN 28MS 29MO 30MT 31NE 32NV 33NH 34NJ 35NM 36NY 37NC 38ND 39OH 40OK 41OR 42PA 44RI \
        45SC 46SD 47TN 48TX 49UT 50VT 51VA 53WA 54WV 55WI 56WY 72PR 78VI";
    let places: Vec<_> = places
        .split_whitespace()
        .map(|place| place.split_at(2))
        .collect();
    assert_eq!(places.len(), 53);
    // Each state's count is its own number.
    let rows: Vec<_> = places
        .iter()
        .map(|(number, _)| {
            let count: u32 = number.parse().unwrap();
            format!("{number}000|58|5|212312|0|2026|1|{count}|0")
        })
        .collect();
    let rows: Vec<_> = rows.iter().map(String::as_str).collect();
    let table = table("bls.qcew", QCEW, "column_defined", &rows);
    for (number, postal) in places {
        let claim = table.one(QUARRIES, postal, SPRING).unwrap();
        assert_eq!(claim.value.0, number.parse::<i128>().unwrap(), "{postal}");
    }
}

const SOLD: &str = "usgs.mis_conagg.crushed_stone.sold_or_used";
const GRAVEL_SOLD: &str = "usgs.mis_conagg.sand_and_gravel.sold_or_used";
const SUMMER: &str = "2026-Q2";

/// Invented thousands of metric tons under the headings of the captured report. Its own description gives the
/// title of the table and the rounding. The page prints a total below each column.
fn stone_sold(rows: &[&str], verdict: PdfVerdict) -> Table {
    let columns = "STATE|QTY_2025_Q2|QTY_2025|QTY_2026_Q2";
    let mut table = table("usgs.mis_conagg", columns, "thousand_mt", rows);
    let description = include_str!(
        "../../../ingest/crates/fquarry-ingest/tests/fixtures/usgs_mis_2026q2_table_2.json"
    );
    table.record.request.pdf_table = Some(serde_json::from_str(description).unwrap());
    let line = |column: &str, total: &str| PdfLineReport {
        line: PdfLine::Column(column.into()),
        verdict,
        printed_total: Some(total.into()),
        difference: None,
        allowance: None,
    };
    let invented = sha256_wire_digest(b"invented");
    table.record.summary.pdf_table = Some(PdfTableProvenance {
        document_sha256: invented.clone(),
        extractor: PdfExtractorIdentity {
            version: "invented".into(),
            program_sha256: invented.clone(),
            library_sha256: invented.clone(),
        },
        text_sha256: invented,
        rows_per_page: vec![rows.len() as u64 + 1],
        words_not_extracted: 0,
        columns: Vec::new(),
        margins: PdfMarginReport {
            evidence: PdfMarginEvidence::NoMarginEvidence,
            lines: vec![
                line("QTY_2025_Q2", "70"),
                line("QTY_2025", "260"),
                line("QTY_2026_Q2", "75"),
            ],
            suspect: None,
        },
    });
    table
}

#[test]
fn tons_are_read_by_the_name_of_the_state_and_the_nation_from_the_printed_total() {
    let table = stone_sold(
        &[
            "Alaska||5|",
            "Delaware|W|W|W",
            "New Hampshire|2|9|3",
            "Ohio|20|75|21",
            "Texas|40|160|44",
        ],
        PdfVerdict::SuppressedInMargin,
    );
    let one = |place, period| table.one(SOLD, place, period);
    let asked = [
        ("TX", SUMMER, 44_000),
        ("NH", SUMMER, 3_000),
        ("TX", "2025-Q2", 40_000),
        ("TX", "2025", 160_000),
        ("AK", "2025", 5_000),
        ("US", SUMMER, 75_000),
        ("US", "2025", 260_000),
    ];
    for (place, period, tons) in asked {
        assert_eq!(one(place, period).unwrap().value.0, tons, "{place}");
    }
    let (texas, nation) = (one("TX", SUMMER).unwrap(), one("US", SUMMER).unwrap());
    let estimated = TableFinding::EstimatedByPublisher {
        rounding: Some(PdfRounding::SignificantDigits(3)),
    };
    assert_eq!((texas.counted, &texas.unit), (None, &UnitBasisSpec::Mt));
    assert_eq!(texas.method.column, "QTY_2026_Q2");
    assert_eq!(texas.method.printed_in.as_deref(), Some("thousand_mt"));
    assert_eq!((texas.method.rows_total, texas.method.rows_used), (5, 1));
    assert_eq!(texas.findings, std::slice::from_ref(&estimated));
    // The report also prints the second quarter of 2026, so older figures may differ from their first print.
    let later = TableFinding::LaterPeriodsInFile;
    for period in ["2025-Q2", "2025"] {
        let texas = one("TX", period).unwrap();
        assert_eq!(texas.findings, [later.clone(), estimated.clone()]);
    }
    assert!(one("US", "2025").unwrap().findings.contains(&later));
    // The rows leave out two states that the total includes. No row was read for it.
    assert_eq!(nation.method.rows_used, 0);
    assert_eq!(
        nation.findings,
        [
            TableFinding::TerritoriesNotIncluded,
            estimated,
            TableFinding::TotalNotChecked
        ]
    );

    for (place, period) in [("DE", SUMMER), ("DE", "2025"), ("AK", SUMMER)] {
        assert_eq!(refusal(one(place, period)), ("FQUARRY-REF-201", 3));
    }
    for (place, period) in [
        ("PA", SUMMER),
        ("Texas", SUMMER),
        ("48091", SUMMER),
        ("TX", "2026-Q3"),
        ("TX", "2026"),
        ("TX", "2026_Q2"),
        ("US", "2026-Q3"),
        ("US", ""),
        ("TX", ""),
    ] {
        assert_eq!(refusal(one(place, period)), REFUSED, "{place} {period}");
    }
    let two = [texas.clone(), one("NH", SUMMER).unwrap()];
    assert_eq!(TableClaim::sum(&two).unwrap().value.0, 47_000);
    assert_eq!(refusal(TableClaim::sum(&[texas, nation])), REFUSED);
}

/// Delaware's figure is withheld, and the nation's 15,331 less the two others gives it away. No claim says it and no
/// refusal does.
#[test]
fn a_withheld_figure_is_in_no_claim_and_no_refusal() {
    let everything = |delaware: &str, verdict| {
        let rows = [delaware, "Ohio|4091|4091|4091", "Texas|6133|6133|6133"];
        let mut table = stone_sold(&rows, verdict);
        let read = table.record.summary.pdf_table.as_mut().unwrap();
        for line in &mut read.margins.lines {
            line.printed_total = Some("15331".into());
        }
        let mut found = String::new();
        for place in ["US", "DE", "OH", "TX"] {
            for period in [SUMMER, "2025-Q2", "2025"] {
                found += &match table.one(SOLD, place, period) {
                    Ok(claim) => format!("{claim:?}{}", serde_json::to_string(&claim).unwrap()),
                    Err(error) => format!("{error:?}{error}"),
                };
            }
        }
        found
    };
    let withheld = everything("Delaware|W|W|W", PdfVerdict::SuppressedInMargin);
    assert!(withheld.contains("15331000") && withheld.contains("6133000"));
    assert!(!withheld.contains("5107"));
    // The control: where the page prints the figure, the same search finds it.
    let printed = everything("Delaware|5107|5107|5107", PdfVerdict::Match);
    assert!(printed.contains("5107000"));
}

#[test]
fn tons_come_from_a_table_with_the_right_title_unit_and_total() {
    let rows = ["Ohio|20|75|21", "Texas|50|185|54"];
    let table = || stone_sold(&rows, PdfVerdict::Match);
    let nation = table().one(SOLD, "US", SUMMER).unwrap();
    assert!(!nation.findings.contains(&TableFinding::TotalNotChecked));

    // The same report prints sand and gravel under the same column headings. Each claim reads its own table only.
    let mut gravel = table();
    let described = include_str!(
        "../../../ingest/crates/fquarry-ingest/tests/fixtures/usgs_mis_2026q2_table_4.json"
    );
    gravel.record.request.pdf_table = Some(serde_json::from_str(described).unwrap());
    let mut plain = table();
    plain.record.request.pdf_table = None;
    for (table, place) in [(&gravel, "TX"), (&gravel, "US"), (&plain, "TX")] {
        assert_eq!(refusal(table.one(SOLD, place, SUMMER)), REFUSED);
    }
    for place in ["TX", "US"] {
        assert_eq!(refusal(table().one(GRAVEL_SOLD, place, SUMMER)), REFUSED);
    }
    let texas = gravel.one(GRAVEL_SOLD, "TX", SUMMER).unwrap();
    assert_eq!((texas.value.0, &texas.unit), (54_000, &UnitBasisSpec::Mt));
    let both = [texas, table().one(SOLD, "OH", SUMMER).unwrap()];
    assert_eq!(refusal(TableClaim::sum(&both)), REFUSED);
    // A year ends with its fourth quarter, so neither is later than the other.
    let columns = "STATE|QTY_2025_Q3|QTY_2025_Q4|QTY_2025";
    let mut winter = self::table("usgs.mis_conagg", columns, "thousand_mt", &["Texas|3|4|12"]);
    winter.record.request.pdf_table = table().record.request.pdf_table;
    for (period, later) in [("2025-Q3", true), ("2025-Q4", false), ("2025", false)] {
        let texas = winter.one(SOLD, "TX", period).unwrap();
        let found = texas.findings.contains(&TableFinding::LaterPeriodsInFile);
        assert_eq!(found, later, "{period}");
    }

    let mut no_total = table();
    let report = no_total.record.summary.pdf_table.as_mut().unwrap();
    report.margins.lines.clear();
    assert_eq!(refusal(no_total.one(SOLD, "US", SUMMER)), REFUSED);
    assert_eq!(no_total.one(SOLD, "TX", SUMMER).unwrap().value.0, 54_000);

    // Short tons are not metric tons.
    let columns = "STATE|QTY_2026_Q2";
    let mut short = self::table("usgs.mis_conagg", columns, "thousand_st", &["Texas|54"]);
    short.record.request.pdf_table = table().record.request.pdf_table;
    let wrong_unit = refusal(short.one(SOLD, "TX", SUMMER));
    assert_eq!(wrong_unit, ("FQUARRY-REF-102", 3));
}

const PRICES: &str = "bls.ppi.wpu1321";
const PPI: &str = "SERIES_ID|YEAR|PERIOD|LATEST|VALUE|FOOTNOTE_CODE";

fn prices() -> Table {
    table(
        "bls.ppi",
        PPI,
        "series_defined",
        &[
            "WPU1321|2026|M11|true|563.250|P",
            "SYN1|2026|M11|true|9.5|",
            "SYN1|2026|M04|true|9.5|",
            "WPU1321|2026|M10||563.1|P",
            "WPU1321|2026|M09||562|",
            "WPU1321|2026|M08||W|",
            "WPU1321|2026|M07||561.9995|",
            "WPU1321|2026|M06||560.2|X",
            "WPU1321|2025|M13||526.841|",
        ],
    )
}

#[test]
fn an_index_number_is_read_exactly_and_keeps_the_marks_of_its_publisher() {
    let table = prices();
    let one = |period| table.one(PRICES, "US", period);
    let estimated = TableFinding::EstimatedByPublisher { rounding: None };
    let (preliminary, later) = (TableFinding::Preliminary, TableFinding::LaterPeriodsInFile);
    // The table was captured on the last day of November.
    let early = TableFinding::PeriodNotOver;
    for (period, thousandths, findings) in [
        ("2026-11", 563_250, vec![&early, &preliminary, &estimated]),
        ("2026-10", 563_100, vec![&preliminary, &later, &estimated]),
        ("2026-09", 562_000, vec![&later, &estimated]),
        ("2025", 526_841, vec![&later, &estimated]),
    ] {
        let claim = one(period).unwrap();
        assert_eq!(claim.value.0, thousandths, "{period}");
        assert_eq!(claim.parts_per_unit, Some(1000));
        assert_eq!(claim.unit, UnitBasisSpec::Index);
        assert_eq!(
            claim.method.printed_in.as_deref(),
            Some("points, 1982 = 100")
        );
        assert_eq!(claim.findings.iter().collect::<Vec<_>>(), findings);
    }
    // Prices rose by 563.250 / 526.841 over the average of the year before.
    let rise = one("2026-11").unwrap().ratio(&one("2025").unwrap());
    assert_eq!(rise.unwrap(), ExactRatio::new(563_250, 526_841).unwrap());

    // Withheld, more decimals than the publisher prints, and a footnote that nobody has read.
    assert_eq!(refusal(one("2026-08")), ("FQUARRY-REF-201", 3));
    assert_eq!(refusal(one("2026-07")), ("FQUARRY-REF-201", 3));
    assert_eq!(refusal(one("2026-06")), ("FQUARRY-REF-234", 8));
    // The file has another series for April, but not this one.
    for period in [
        "2026-04", "2026-12", "2026-13", "2026-1", "2026-Q3", "2026-M11", "2026", "",
    ] {
        assert_eq!(refusal(one(period)), REFUSED, "{period}");
    }
    assert_eq!(refusal(table.one(PRICES, "TX", "2026-11")), REFUSED);
}

#[test]
fn an_index_number_has_one_row_and_the_unit_of_its_series() {
    let row = "WPU1321|2026|M10||563|P";
    let claim =
        |unit, rows: &[&str]| self::table("bls.ppi", PPI, unit, rows).one(PRICES, "US", "2026-10");
    assert_eq!(claim("series_defined", &[row]).unwrap().value.0, 563_000);
    assert_eq!(refusal(claim("series_defined", &[row, row])), REFUSED);
    let wrong_unit = refusal(claim("hours", &[row]));
    assert_eq!(wrong_unit, ("FQUARRY-REF-102", 3));
    for unreadable in ["-563", "563.", ".5", "5.6e2", "5 63", "563.1.2"] {
        let row = format!("WPU1321|2026|M10||{unreadable}|");
        let refused = refusal(claim("series_defined", &[row.as_str()]));
        assert_eq!(refused, ("FQUARRY-REF-201", 3), "{unreadable}");
    }
}

/// The names in the order of the captured report.
#[test]
fn every_state_is_found_by_its_name() {
    let states = "AL Alabama|AK Alaska|AZ Arizona|AR Arkansas|CA California|CO Colorado|CT Connecticut|\
        DE Delaware|FL Florida|GA Georgia|HI Hawaii|ID Idaho|IL Illinois|IN Indiana|IA Iowa|KS Kansas|\
        KY Kentucky|LA Louisiana|ME Maine|MD Maryland|MA Massachusetts|MI Michigan|MN Minnesota|\
        MS Mississippi|MO Missouri|MT Montana|NE Nebraska|NV Nevada|NH New Hampshire|NJ New Jersey|\
        NM New Mexico|NY New York|NC North Carolina|ND North Dakota|OH Ohio|OK Oklahoma|OR Oregon|\
        PA Pennsylvania|RI Rhode Island|SC South Carolina|SD South Dakota|TN Tennessee|TX Texas|UT Utah|\
        VT Vermont|VA Virginia|WA Washington|WV West Virginia|WI Wisconsin|WY Wyoming";
    let states: Vec<_> = states.split('|').map(|state| state.split_at(2)).collect();
    assert_eq!(states.len(), 50);
    let rows: Vec<_> = (1..)
        .zip(&states)
        .map(|(tons, (_, name))| format!("{}|0|0|{tons}", name.trim_start()))
        .collect();
    let rows: Vec<_> = rows.iter().map(String::as_str).collect();
    let table = stone_sold(&rows, PdfVerdict::Match);
    for (tons, (postal, name)) in (1..).zip(states) {
        let claim = table.one(SOLD, postal, SUMMER).unwrap();
        assert_eq!(claim.value.0, tons * 1000, "{postal}");
        assert_eq!(place_name(postal), Some(name.trim_start()));
        assert_eq!(place_code(name.trim_start()), Some(postal));
    }
    assert_eq!(place_name("US"), Some("United States"));
    assert_eq!(place_code("United States"), Some("US"));
    for unknown in ["XX", "tx", "48091", ""] {
        assert_eq!(place_name(unknown), None);
        assert_eq!(place_code(unknown), None);
    }
}

/// A forecast takes its outcome from a stored claim, so nothing of one may be lost or slip in.
#[test]
fn a_claim_reads_back_as_it_was_written_and_takes_no_other_field() {
    let stone = stone_sold(&["Ohio|20|80|21", "Texas|40|160|44"], PdfVerdict::Match);
    let claims = [
        prices().one(PRICES, "US", "2026-10").unwrap(),
        stone.one(SOLD, "US", "2025").unwrap(),
        mines().one(STONE, "US", "").unwrap(),
    ];
    for claim in claims {
        let written = serde_json::to_value(&claim).unwrap();
        let read: TableClaim = serde_json::from_value(written.clone()).unwrap();
        assert_eq!(read, claim);
        for at in ["", "/source", "/method"] {
            let mut more = written.clone();
            more.pointer_mut(at).unwrap()["note"] = "read from another page".into();
            let read = serde_json::from_value::<TableClaim>(more);
            assert!(read.is_err(), "{at} of {}", claim.claim);
        }
    }
}

#[test]
fn a_printed_total_that_differs_goes_with_the_tons() {
    let subtotal = |header_row, data_rows, row_sum: i128, printed: i128| TableSubtotal {
        header_row,
        data_rows,
        row_sum: row_sum.to_string(),
        subtotal: Some(PrintedSubtotal {
            row: header_row + 3,
            printed: printed.to_string(),
            difference: (row_sum - printed).to_string(),
            formula_rows: None,
        }),
    };
    let differs = |county: &str, header_row, sum: &str, printed: &str, difference: &str| {
        TableFinding::PrintedTotalDiffers {
            table: Some(county.into()),
            header_row,
            row_sum: sum.into(),
            printed: printed.into(),
            difference: difference.into(),
        }
    };
    let cases = [
        (300, 400, vec![]),
        (100, 400, vec![differs("One", 2, "300", "100", "200")]),
        (300, 401, vec![differs("Two", 8, "400", "401", "-1")]),
    ];
    for (first, second, findings) in cases {
        let mut table = permits(&[
            "Invented Pit|P1|100|One",
            "Invented Quarry|P2|200|One",
            "Invented Bank|P3|400|Two",
        ]);
        // The year stands only in the sheet's name.
        table.record.retrieved_url = "https://example.org/mines.xlsx".into();
        table.record.request.workbook = Some(WorkbookSelection {
            sheet: "2025 Mines".into(),
            header_row: 2,
            first_data_row: 3,
            last_data_row: 10,
            columns: Vec::new(),
            repeated_tables: Some(RepeatedTables {
                first_row: 1,
                key_column: "PERMIT_ID".into(),
                total_column: "PRODUCTION_TONS".into(),
                continued_columns: Vec::new(),
                title_column: Some("COUNTY".into()),
                subtotal_required: true,
                grand_total_row: None,
            }),
        });
        table.record.summary.workbook = Some(WorkbookProvenance {
            archive_sha256: sha256_wire_digest(b"invented file"),
            worksheet_sha256: sha256_wire_digest(b"invented sheet"),
            shared_strings_sha256: None,
            expanded_xml_bytes: 1,
            archive_entries: 1,
            repeated_tables: Some(RepeatedTablesReport {
                tables: vec![subtotal(2, 2, 300, first), subtotal(8, 1, 400, second)],
                title_rows: 2,
                continued_rows: 0,
                blank_rows: 1,
                printed_grand_total: None,
            }),
        });
        let claims = table
            .ask(&[(TONS, "PA", "2025"), (PERMIT_COUNT, "PA", "2025")])
            .unwrap();
        // The rows are what counts. The printed total changes nothing.
        assert_eq!((claims[0].value.0, claims[1].value.0), (700, 3));
        assert_eq!(claims[0].unit, UnitBasisSpec::SourceTonUnverified);
        assert_eq!(claims[0].source.licence.key(), LicenceTierKey::T3);
        assert_eq!(claims[0].source.sheet.as_deref(), Some("2025 Mines"));
        assert_eq!(claims[0].findings, findings);
        assert!(claims[1].findings.is_empty());
    }
}

#[test]
fn rows_of_another_file_and_a_table_without_the_column_are_refused() {
    let table = mines();
    let mut other = mines();
    other.record.request.content_sha256 = sha256_wire_digest(b"another file");
    assert_eq!(refusal(other.one(STONE, "PA", "")), ("FQUARRY-REF-234", 8));
    let mut foreign = mines();
    foreign.source = permits(&["Invented Pit|P1|100|A"]).source;
    assert_eq!(
        refusal(foreign.one(STONE, "PA", "")),
        ("FQUARRY-REF-234", 8)
    );
    let narrow = self::table("msha.mines", "MINE_ID|STATE", "hours", &["100001|PA"]);
    assert_eq!(refusal(narrow.one(STONE, "PA", "")), ("FQUARRY-REF-234", 8));

    let mut partial = table;
    partial.record.summary.report.rows_quarantined = 4;
    let claim = partial.one(STONE, "PA", "").unwrap();
    assert_eq!(claim.findings, [TableFinding::RowsNotAccepted { rows: 4 }]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Counting by hand and adding the states both give the national count.
    #[test]
    fn states_add_up_to_the_nation(
        rows in proptest::collection::vec((0usize..4, 0usize..3, 0usize..3), 1..60),
    ) {
        let places = ["PA", "TX", "VA", "WI"];
        let written: Vec<String> = (1..)
            .zip(&rows)
            .map(|(id, (place, status, canvass))| {
                let status = ["Active", "Intermittent", "Abandoned"][*status];
                let canvass = ["Stone", "SandAndGravel", "Metal"][*canvass];
                format!("{id}|{status}|{}|{canvass}|142200", places[*place])
            })
            .collect();
        // Without a word that the claim looks for it would refuse. These rows have all four, and none of them counts.
        let words = [
            "901|Active|PA|Metal|142200",
            "902|Intermittent|PA|Metal|142200",
            "903|Abandoned|PA|Stone|142200",
            "904|Abandoned|PA|SandAndGravel|142200",
        ];
        let written: Vec<&str> = written.iter().map(String::as_str).chain(words).collect();
        let table = table("msha.mines", MINES, "hours", &written);
        let nation = table.one(STONE, "US", "").unwrap();
        let by_hand = rows.iter().filter(|(_, status, canvass)| *status < 2 && *canvass < 2);
        prop_assert_eq!(nation.value.0, by_hand.count() as i128);
        let named: Vec<_> = places
            .into_iter()
            .filter(|place| *place == "PA" || rows.iter().any(|(at, ..)| places[*at] == *place))
            .map(|place| (STONE, place, ""))
            .collect();
        let states = TableClaim::sum(&table.ask(&named).unwrap()).unwrap();
        prop_assert_eq!(states.value, nation.value);
        prop_assert_eq!(states.method, nation.method);
    }
}
