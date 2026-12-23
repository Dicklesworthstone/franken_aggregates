//! Claims from stored rows (BD-019.07). Every table is invented, and every expected value was added up by
//! hand from the rows printed beside it.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use fquarry_core::contract::ClaimError;
use fquarry_core::data_contract::rights::{LicenceTierKey, UnitBasisSpec};
use fquarry_core::data_contract::sources::{SourceCatalogRow, decode_sources_registry_strict};
use fquarry_core::data_contract::table_claim::{
    CountedKind, TableClaim, TableClaimRequest, TableFinding, table_claims,
};
use fquarry_core::money::ExactRatio;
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
/// 2026-11-30T00:00:00Z.
const CAPTURED: PosixNanos = PosixNanos(1_795_996_800_000_000_000);

struct Table {
    source: SourceCatalogRow,
    record: AdoptionRecord,
    rows: Vec<u8>,
}

/// Stores rows written as `a|b|c`. Digits become integers of `unit`, `W` a withheld value and nothing an
/// empty cell. A row that starts with `*` is a duplicate candidate.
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
    let table = table(
        "msha.mines",
        MINES,
        "hours",
        &[
            "*1|Active|PA|Stone|142200",
            "*1|Active|PA|Stone|142200",
            "2|Active|VA|Stone|142200",
            "2|Active|VA|Stone|142300",
            "2|Active|VA|Stone|142900",
            "3|Active||Stone|142200",
        ],
    );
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

    let nameless = self::table("msha.mines", MINES, "hours", &["|Active|PA|Stone|142200"]);
    assert_eq!(
        refusal(nameless.one(STONE, "PA", "")),
        ("FQUARRY-REF-201", 3)
    );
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
        let written: Vec<&str> = written.iter().map(String::as_str).collect();
        let table = table("msha.mines", MINES, "hours", &written);
        let nation = table.one(STONE, "US", "").unwrap();
        let by_hand = rows.iter().filter(|(_, status, canvass)| *status < 2 && *canvass < 2);
        prop_assert_eq!(nation.value.0, by_hand.count() as i128);
        let named: Vec<_> = places
            .into_iter()
            .filter(|place| rows.iter().any(|(at, ..)| places[*at] == *place))
            .map(|place| (STONE, place, ""))
            .collect();
        let states = TableClaim::sum(&table.ask(&named).unwrap()).unwrap();
        prop_assert_eq!(states.value, nation.value);
        prop_assert_eq!(states.method, nation.method);
    }
}
