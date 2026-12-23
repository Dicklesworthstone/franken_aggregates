//! `fquarry claim show` over stored tables (BD-019.07). The stores are invented and written with the wire
//! crate's own codecs. The expected values were counted by hand from the rows beside them.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use fquarry_cli::envelope::decode_rendered_line;
use fquarry_wire::WireDigest;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::quarantine_worker::{
    QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRequest, QuarantineWorkerSummary,
};
use fquarry_wire::corpus::table_rows::{
    ACCEPTED_ROWS_SCHEMA, ADOPTION_BUDGET, ADOPTION_SCHEMA, AcceptedColumn, AcceptedRow,
    AcceptedRowsHeader, AcceptedRowsWriter, AdoptionRecord, CellValue, Untrusted,
};
use fquarry_wire::corpus::{ArtifactOriginWire, QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::envelope::Envelope;
use fquarry_wire::exact::PosixNanos;
use serde_json::{Value, json};
use tempfile::TempDir;

const STONE: &str = "msha.mines.stone_sand_gravel";
const PERMITS: &str = "pa.dep_im.permits";
const TONS: &str = "pa.dep_im.production";

struct Store {
    dir: TempDir,
}

impl Store {
    /// One invented file of each kind, and the receipts they were adopted under.
    fn new(origin: ArtifactOriginWire) -> (Self, WireDigest, WireDigest) {
        let store = Self {
            dir: TempDir::new().unwrap(),
        };
        for folder in ["rows", "adoptions/msha.mines", "adoptions/pa.dep_im"] {
            fs::create_dir_all(store.dir.path().join(folder)).unwrap();
        }
        let mines = store.put(
            ("msha.mines", "msha_pipe_zip_v1", "hours"),
            origin,
            "MINE_ID|CURRENT_MINE_STATUS|STATE|PRIMARY_CANVASS|PRIMARY_SIC_CD",
            &[
                "100001|Active|PA|Stone|142200",
                "100002|Intermittent|PA|SandAndGravel|144200",
                "100003|Active|VA|Stone|142200",
                "100004|Abandoned|VA|Stone|142200",
            ],
        );
        let permits = store.put(
            ("pa.dep_im", "pa_dep_im_xlsx_v1", "source_ton_unverified"),
            origin,
            "PERMIT_ID|PRODUCTION_TONS",
            &["P1|100", "P2|250"],
        );
        (store, mines, permits)
    }

    fn put(
        &self,
        (source_id, dialect_id, unit): (&str, &str, &str),
        origin: ArtifactOriginWire,
        columns: &str,
        rows: &[&str],
    ) -> WireDigest {
        let cell = |text: &str| match text.parse() {
            Ok(value) => CellValue::Integer {
                value,
                unit_native: unit.into(),
            },
            Err(_) => CellValue::Text {
                value: Untrusted::new(text.into()),
            },
        };
        let count = rows.len() as u64;
        let mut report = QuarantineReportWire {
            source_id: source_id.into(),
            dialect_id: dialect_id.into(),
            rows_in: count,
            rows_accepted: count,
            rows_quarantined: 0,
            rows_excluded: 0,
            rows_dropped: 0,
            structural_subtotals_tagged: 0,
            duplicate_candidates_flagged: 0,
            pii_tokens_detected: 0,
            quarantine_sha256: sha256_wire_digest(b"set below"),
        };
        report.quarantine_sha256 = report.compute_report_sha256().unwrap();
        let content_sha256 = sha256_wire_digest(source_id.as_bytes());
        let header = AcceptedRowsHeader {
            schema: ACCEPTED_ROWS_SCHEMA.into(),
            source_id: source_id.into(),
            dialect_id: dialect_id.into(),
            content_sha256: content_sha256.clone(),
            report_sha256: report.quarantine_sha256.clone(),
            columns: columns
                .split('|')
                .zip(rows[0].split('|'))
                .map(|(name, first)| AcceptedColumn {
                    name: name.into(),
                    unit_native: first.parse::<u64>().is_ok().then(|| unit.into()),
                })
                .collect(),
            rows: count,
        };
        let mut writer = AcceptedRowsWriter::new(Vec::new(), header).unwrap();
        for (row_number, row) in (1..).zip(rows) {
            let cells = row.split('|').map(cell).collect();
            writer
                .push(&AcceptedRow {
                    row_number,
                    is_duplicate_candidate: false,
                    cells,
                })
                .unwrap();
        }
        let rows = writer.finish().unwrap();
        let receipt = sha256_wire_digest(format!("receipt of {source_id}").as_bytes());
        let record = AdoptionRecord {
            schema: ADOPTION_SCHEMA.into(),
            receipt_sha256: receipt.clone(),
            retrieved_url: "https://example.org/2025/table".into(),
            retrieved_at: PosixNanos(1_795_996_800_000_000_000),
            endpoint_status: "Live".into(),
            origin,
            vintage_tag: "2026-11-30".into(),
            terms_sha256: sha256_wire_digest(b"invented terms"),
            rows_sha256: sha256_wire_digest(&rows),
            request: QuarantineWorkerRequest {
                schema: QUARANTINE_WORKER_SCHEMA.into(),
                source_id: source_id.into(),
                dialect_id: dialect_id.into(),
                content_sha256,
                dialect_registry_sha256: sha256_wire_digest(b"invented registry"),
                check_pii: true,
                workbook: None,
                json_table: None,
                pdf_table: None,
            },
            summary: QuarantineWorkerSummary {
                report,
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
        fs::write(self.rows(&record.rows_sha256), rows).unwrap();
        let record = to_jcs_bytes(&record, ADOPTION_BUDGET).unwrap();
        fs::write(self.record(source_id, &receipt), record).unwrap();
        receipt
    }

    fn rows(&self, digest: &WireDigest) -> PathBuf {
        self.dir.path().join("rows").join(digest.as_str())
    }

    fn record(&self, source_id: &str, receipt: &WireDigest) -> PathBuf {
        let folder = self.dir.path().join("adoptions").join(source_id);
        folder.join(format!("{}.json", receipt.as_str()))
    }

    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        ["rows", "adoptions/msha.mines", "adoptions/pa.dep_im"]
            .into_iter()
            .flat_map(|folder| fs::read_dir(self.dir.path().join(folder)).unwrap())
            .map(|entry| entry.unwrap().path())
            .map(|path| (path.clone(), fs::read(path).unwrap()))
            .collect()
    }

    fn query(&self, claims: &[Value], operation: Option<&str>) -> Value {
        json!({
            "schema": "fquarry.table-claim-query.v1", "store": self.dir.path(),
            "claims": claims, "operation": operation,
        })
    }

    /// Asks the program, whose exit code must be the one in its answer.
    fn ask(&self, route: &str, query: &Value) -> Envelope<Value> {
        let input = self.dir.path().join("query.json");
        fs::write(&input, query.to_string()).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_fquarry"))
            .args(["claim", route, "--input"])
            .arg(&input)
            .arg("--json")
            .output()
            .unwrap();
        assert!(output.stderr.is_empty());
        let (answer, _) = decode_rendered_line(&output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(i32::from(answer.exit.as_u8())));
        answer
    }

    fn refusal(&self, route: &str, query: &Value) -> (String, u8) {
        let answer = self.ask(route, query);
        assert!(answer.data.is_none());
        (answer.refusal.unwrap().code, answer.exit.as_u8())
    }
}

fn claim(id: &str, receipt: &WireDigest, support: &str, period: Option<&str>) -> Value {
    json!({"claim": id, "receipt_sha256": receipt, "support": support, "period": period})
}

fn refused(code: &str, exit: u8) -> (String, u8) {
    (format!("FQUARRY-REF-{code}"), exit)
}

#[test]
fn stored_tables_answer_with_value_unit_support_time_licence_and_digests() {
    let (store, mines, permits) = Store::new(ArtifactOriginWire::RealPublicCapture);
    let before = store.files();
    let asked = [
        claim(STONE, &mines, "US", None),
        claim(TONS, &permits, "PA", Some("2025")),
        claim(STONE, &mines, "VA", None),
        claim(PERMITS, &permits, "PA", Some("2025")),
    ];
    let answer = store.ask("show", &store.query(&asked, None));
    assert_eq!((answer.world, answer.synthetic), (WorldRef::Reality, false));
    let data = answer.data.unwrap();
    assert!(data.get("result").is_none());
    let claims = data["claims"].as_array().unwrap();
    // The answers keep the order of the questions, whatever files they rest on.
    let values: Vec<_> = claims.iter().map(|claim| &claim["value"]).collect();
    assert_eq!(values, ["3", "350", "1", "2"]);

    let nation = &claims[0];
    assert_eq!(nation["counted"], "mine_id");
    assert_eq!(nation["unit"], "count");
    assert_eq!(nation["support"], json!(["US"]));
    assert_eq!(nation["as_of"], "1795996800000000000");
    assert_eq!(nation["first_available"], "Unknown");
    assert_eq!(nation["source"]["licence"]["tier"], "T1PublicDomain");
    assert_eq!(nation["source"]["receipt_sha256"], json!(mines));
    assert_eq!(
        nation["source"]["content_sha256"],
        json!(sha256_wire_digest(b"msha.mines"))
    );
    assert_eq!(nation["method"]["rows_total"], 4);
    assert_eq!(nation["method"]["rows_excluded"], 1);
    assert_eq!(
        nation["method"]["by"],
        json!({"142200": "2", "144200": "1"})
    );
    assert_eq!(claims[1]["unit"], "source_ton_unverified");
    assert_eq!(claims[1]["period"], "2025");
    assert_eq!(
        claims[1]["source"]["licence"]["tier"],
        "T3IsolatedOrFactsOnly"
    );
    assert_eq!(claims[3]["counted"], "permit");
    assert_eq!(store.files(), before);
}

#[test]
fn claims_of_one_kind_combine_and_mines_never_meet_permits() {
    let (store, mines, permits) = Store::new(ArtifactOriginWire::RealPublicCapture);
    let [pa, va] = ["PA", "VA"].map(|place| claim(STONE, &mines, place, None));
    let permit = claim(PERMITS, &permits, "PA", Some("2025"));
    let both = [pa.clone(), va];
    let combined = |operation| {
        let data = store.ask("show", &store.query(&both, Some(operation))).data;
        let data = data.unwrap();
        assert_eq!(data["operation"], operation);
        data["result"].clone()
    };
    assert_eq!(combined("sum")["value"], "3");
    assert_eq!(combined("sum")["support"], json!(["PA", "VA"]));
    assert_eq!(combined("ratio"), json!({"num": "2", "den": "1"}));
    assert_eq!(combined("compare"), "greater");

    // Two mines and two permits in Pennsylvania are not the same two things.
    for operation in ["sum", "ratio", "compare"] {
        let query = store.query(&[pa.clone(), permit.clone()], Some(operation));
        assert_eq!(store.refusal("show", &query), refused("101", 3));
    }
}

#[test]
fn an_invented_file_stays_synthetic() {
    let (store, mines, _) = Store::new(ArtifactOriginWire::SyntheticFixture);
    let query = store.query(&[claim(STONE, &mines, "PA", None)], None);
    let answer = store.ask("show", &query);
    assert_eq!((answer.world, answer.synthetic), (WorldRef::Sim, true));
    let data = answer.data.unwrap();
    assert_eq!(data["claims"][0]["source"]["synthetic"], true);
}

#[test]
fn questions_the_store_cannot_answer_are_refused() {
    let (store, mines, permits) = Store::new(ArtifactOriginWire::RealPublicCapture);
    let pa = claim(STONE, &mines, "PA", None);
    let ask = |claims: &[Value], operation| store.refusal("show", &store.query(claims, operation));
    assert_eq!(ask(&[], None), refused("236", 8));
    let tons = claim("msha.mines.tons", &mines, "PA", None);
    assert_eq!(ask(&[tons], None), refused("492", 2));
    let one = std::slice::from_ref(&pa);
    assert_eq!(ask(one, Some("ratio")), refused("492", 2));
    assert_eq!(ask(one, Some("average")), refused("491", 8));
    // The receipt of another source, and a year that the file does not name.
    let other = claim(STONE, &permits, "PA", None);
    assert_eq!(ask(&[other], None), refused("267", 8));
    let year = claim(PERMITS, &permits, "PA", Some("2024"));
    assert_eq!(ask(&[year], None), refused("101", 3));
    let query = store.query(&[pa], None);
    for route in ["explain", "trace", "absence"] {
        assert_eq!(store.refusal(route, &query), refused("492", 2));
    }
}

#[test]
fn a_damaged_store_is_never_read_as_an_answer() {
    type Damage = fn(&Store, &WireDigest, &WireDigest);
    let damages: [Damage; 5] = [
        |store, mines, _| fs::remove_file(store.record("msha.mines", mines)).unwrap(),
        |store, mines, _| fs::write(store.record("msha.mines", mines), b"{}").unwrap(),
        // The record of another file under this receipt's name.
        |store, mines, permits| {
            let foreign = fs::read(store.record("pa.dep_im", permits)).unwrap();
            fs::write(store.record("msha.mines", mines), foreign).unwrap();
        },
        |store, _, _| {
            for path in store.files().into_keys() {
                if path.parent().unwrap().ends_with("rows") {
                    fs::remove_file(path).unwrap();
                }
            }
        },
        // One mine moves from Virginia to Pennsylvania.
        |store, _, _| {
            for (path, bytes) in store.files() {
                if path.parent().unwrap().ends_with("rows") {
                    let text = String::from_utf8(bytes).unwrap();
                    fs::write(path, text.replacen("\"VA\"", "\"PA\"", 1)).unwrap();
                }
            }
        },
    ];
    for damage in damages {
        let (store, mines, permits) = Store::new(ArtifactOriginWire::RealPublicCapture);
        let query = store.query(&[claim(STONE, &mines, "PA", None)], None);
        assert!(store.ask("show", &query).refusal.is_none());
        damage(&store, &mines, &permits);
        assert_eq!(store.refusal("show", &query), refused("267", 8));
    }
}
