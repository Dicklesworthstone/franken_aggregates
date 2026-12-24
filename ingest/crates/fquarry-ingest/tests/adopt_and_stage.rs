//! From a mirror receipt to a stored table and a staged corpus folder (BD-019.07). Every file here is
//! invented. A mirror is built in a temporary folder with the mirror's own writer.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use fquarry_ingest::adopt::{AdoptRequest, Adopted, adopt, import_run};
use fquarry_ingest::stage::stage;
use fquarry_ingest::{IngestError, sha256_wire_digest};
use fquarry_mirror::{
    AdmittedSnapshot, Digest as MirrorDigest, ExecutionPrincipal, MirrorCas, MirrorConfig,
    MirrorFailure, MirrorOutcome, MirrorReceipt,
};
use fquarry_wire::WireDigest;
use fquarry_wire::corpus::table_rows::{
    AcceptedRow, AcceptedRowsReader, AdoptionRecord, CellValue, Untrusted,
};
use fquarry_wire::corpus::{ArtifactOriginWire, QuarantineReportWire};
use serde_json::{Value, json};
use tempfile::TempDir;

/// 2026-11-30T00:00:00Z.
const CAPTURED: i64 = 1_795_996_800;
const DAY: i64 = 86_400;
/// An address outside this computer, so that the capture counts as a public one.
const PUBLIC: &str = "https://example.org/table";
const TERMS: &[u8] = b"Invented terms.\n";

const MINES: &[u8] = b"MINE_ID|CURRENT_MINE_NAME|CURRENT_MINE_STATUS|STATE|PRIMARY_SIC_CD\r\n\
    0100003|\"Smith \"North\" Pit\"|Active|AL|142200\r\n\
    3600017|\"Gr\xfcn Quarry\"|Intermittent|PA|\r\n";
const PA: &[u8] = b"ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINERAL,PRODUCTION_TONS,HOURS\n\
    PERMIT,PA-001,Ridge Stone,Slag,425000,14200\n\
    SUBTOTAL,,SUMMARY,All,425000,14200\n";
const CARRIERS: &[u8] = b"DOT_NUMBER,LEGAL_NAME,TELEPHONE,POWER_UNITS\n\
    2000001,Ridge Haulers,555-0142,12\n";

/// The older framing of the Virginia table that the dialect still reads: magic, tag, length, rows.
fn va() -> Vec<u8> {
    let rows = b"PERMIT_NO\tCOMPANY\tCOMMODITY\tSOURCE_TONS\r\nVA-0001\tValley Stone\tCrushed Stone\t500000\r\n";
    let mut file = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    file.extend_from_slice(b"BIFF8TBL");
    file.extend_from_slice(&(rows.len() as u32).to_le_bytes());
    file.extend_from_slice(rows);
    file
}

struct Fixture {
    dir: TempDir,
    mirror: MirrorCas,
    principal: ExecutionPrincipal,
    config: MirrorConfig,
}

impl Fixture {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let user = "fquarry-mirror-test".to_owned();
        Self {
            mirror: MirrorCas::new(dir.path().join("mirror")),
            principal: ExecutionPrincipal::OsUser {
                username: user.clone(),
            },
            config: MirrorConfig {
                mirror_user: Some(user),
                sec_user_agent: None,
                bls_user_agent: None,
                loopback_test_mode: true,
                timeout_ms: Some(1_000),
            },
            dir,
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn save(&self, source: &str, url: &str, at: i64, outcome: MirrorOutcome) -> WireDigest {
        let receipt = MirrorReceipt {
            source_id: source.into(),
            requested_url: url.into(),
            attempted_utc: at,
            http_status: Some(200),
            outcome,
        };
        self.mirror
            .save_mirror_receipt(&receipt, &self.principal, &self.config)
            .unwrap();
        WireDigest::parse_hex(&receipt.receipt_digest().unwrap().to_hex()).unwrap()
    }

    /// Records a successful capture and returns the receipt's digest.
    fn capture(&self, source: &str, url: &str, at: i64, content: &[u8]) -> WireDigest {
        let put = |bytes: &[u8]| {
            self.mirror
                .put_bytes_verified(bytes, &self.principal, &self.config)
                .unwrap()
        };
        let ((content_sha256, cas_uri), (terms_sha256, _)) = (put(content), put(TERMS));
        let snapshot = AdmittedSnapshot {
            retrieved_url: url.into(),
            retrieved_utc: at,
            raw_bytes: content.len() as u64,
            content_sha256: content_sha256.0,
            terms_sha256: terms_sha256.0,
            cas_uri,
            canary_receipt: MirrorDigest::sha256(b"canary"),
            schema_receipt: MirrorDigest::sha256(b"schema"),
        };
        self.save(source, url, at, MirrorOutcome::Live(snapshot))
    }

    fn request(&self, source: &str) -> AdoptRequest {
        AdoptRequest {
            mirror_dir: self.path("mirror"),
            store: self.path("store"),
            source_id: source.into(),
            receipt: None,
            workbook: None,
            json_table: None,
            pdf_table: None,
        }
    }

    fn adopt(&self, source: &str) -> Result<Adopted, IngestError> {
        adopt(&self.request(source))
    }

    /// Where the mirror keeps the file with these bytes.
    fn blob(&self, bytes: &[u8]) -> PathBuf {
        let uri = MirrorCas::uri_for_digest(&MirrorDigest::sha256(bytes));
        self.mirror.path_for_uri(&uri).unwrap().0
    }

    /// Every file below a folder with its bytes.
    fn files(&self, name: &str) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(dir: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(dir).into_iter().flatten() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, found);
                } else {
                    found.insert(path.clone(), fs::read(&path).unwrap());
                }
            }
        }
        let mut found = BTreeMap::new();
        walk(&self.path(name), &mut found);
        found
    }
}

/// Puts other bytes at a path, also where the file is read-only.
fn replace(path: &Path, bytes: &[u8]) {
    fs::remove_file(path).unwrap();
    fs::write(path, bytes).unwrap();
}

fn text(value: &str) -> CellValue {
    CellValue::Text {
        value: Untrusted::new(value.into()),
    }
}

fn number(value: i128) -> CellValue {
    CellValue::Integer {
        value,
        // The dialect gives this unit to every number of an MSHA file, identifiers included.
        unit_native: "hours".into(),
    }
}

fn assert_store_refusal(error: &IngestError, reason: &str) {
    assert_eq!(
        (error.code.as_str(), error.exit_code, error.reason.as_str()),
        ("FQUARRY-REF-267", 8, reason)
    );
}

#[test]
fn a_captured_table_is_stored_once_and_reads_back_cell_by_cell() {
    let f = Fixture::new();
    let receipt = f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let mirror = f.files("mirror");
    let adopted = f.adopt("msha.mines").unwrap();
    let record = &adopted.record;

    assert_eq!(adopted.files_written, 4);
    assert_eq!(record.receipt_sha256, receipt);
    assert_eq!(record.retrieved_url, PUBLIC);
    assert_eq!(record.vintage_tag, "2026-11-30");
    assert_eq!(record.endpoint_status, "Live");
    assert_eq!(record.origin, ArtifactOriginWire::RealPublicCapture);
    assert_eq!(record.request.dialect_id, "msha_pipe_zip_v1");
    assert_eq!(record.request.content_sha256, sha256_wire_digest(MINES));
    assert_eq!(record.terms_sha256, sha256_wire_digest(TERMS));

    let store = f.path("store");
    let stored =
        |kind: &str, digest: &WireDigest| fs::read(store.join(kind).join(digest.as_str())).unwrap();
    assert_eq!(stored("objects", &record.request.content_sha256), MINES);
    assert_eq!(stored("terms", &record.terms_sha256), TERMS);
    let encoded = fs::read(store.join(&adopted.record_file)).unwrap();
    assert_eq!(&AdoptionRecord::decode(&encoded).unwrap(), record);

    let rows = stored("rows", &record.rows_sha256);
    let reader = AcceptedRowsReader::open(&rows, &record.rows_sha256).unwrap();
    assert!(record.describes(reader.header()));
    let names: Vec<_> = reader.header().columns.iter().map(|c| &*c.name).collect();
    assert_eq!(
        names.join("|").as_bytes(),
        MINES.split(|b| *b == b'\r').next().unwrap()
    );
    let row = |row_number, cells: [CellValue; 5]| AcceptedRow {
        row_number,
        is_duplicate_candidate: false,
        cells: cells.into(),
    };
    assert_eq!(
        reader.collect::<Result<Vec<_>, _>>().unwrap(),
        [
            row(
                1,
                [
                    number(100_003),
                    text("Smith \"North\" Pit"),
                    text("Active"),
                    text("AL"),
                    number(142_200),
                ],
            ),
            row(
                2,
                [
                    number(3_600_017),
                    text("Grün Quarry"),
                    text("Intermittent"),
                    text("PA"),
                    CellValue::Empty,
                ],
            ),
        ]
    );

    // The same receipt again: the same record, nothing written, and the mirror was only ever read.
    let before = f.files("store");
    let again = f.adopt("msha.mines").unwrap();
    assert_eq!(again.files_written, 0);
    assert_eq!(&again.record, record);
    assert_eq!(f.files("store"), before);
    assert_eq!(f.files("mirror"), mirror);
}

#[test]
fn contact_columns_never_reach_the_rows_or_the_record() {
    let f = Fixture::new();
    f.capture("fmcsa.census", PUBLIC, CAPTURED, CARRIERS);
    let record = f.adopt("fmcsa.census").unwrap().record;
    let store = f.files("store");
    let rows = &store[&f
        .path("store")
        .join("rows")
        .join(record.rows_sha256.as_str())];
    let reader = AcceptedRowsReader::open(rows, &record.rows_sha256).unwrap();
    let names: Vec<_> = reader.header().columns.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["DOT_NUMBER", "LEGAL_NAME", "POWER_UNITS"]);
    let holding: Vec<_> = store
        .iter()
        .filter(|(_, bytes)| bytes.windows(8).any(|part| part == b"555-0142"))
        .map(|(path, _)| path.clone())
        .collect();
    // Only the untouched original holds the number.
    let original = f.path("store").join("objects");
    assert_eq!(
        holding,
        [original.join(sha256_wire_digest(CARRIERS).as_str())]
    );
}

#[test]
fn a_refused_adoption_writes_nothing() {
    let mut changed = MINES.to_vec();
    changed[0] ^= 1;
    type Break = fn(&Fixture, &[u8]);
    let cases: [(&str, Break); 6] = [
        ("no_mirror_receipt", |_, _| {}),
        ("unavailable_mirror_receipt", |f, _| {
            f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
            let outcome = MirrorOutcome::Unavailable {
                reason: MirrorFailure::NotFound,
            };
            f.save("msha.mines", PUBLIC, CAPTURED + DAY, outcome);
        }),
        ("mirror_read_failed", |f, changed| {
            f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
            replace(&f.blob(MINES), changed);
        }),
        ("mirror_read_failed", |f, _| {
            f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
            fs::remove_file(f.blob(MINES)).unwrap();
        }),
        ("mirror_read_failed", |f, _| {
            f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
            replace(&f.blob(TERMS), b"Other terms.\n");
        }),
        ("mirror_read_failed", |f, _| {
            f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
            fs::remove_file(f.blob(TERMS)).unwrap();
        }),
    ];
    for (reason, damage) in cases {
        let f = Fixture::new();
        fs::create_dir_all(f.path("mirror")).unwrap();
        damage(&f, &changed);
        assert_store_refusal(&f.adopt("msha.mines").unwrap_err(), reason);
        assert!(!f.path("store").exists(), "{reason} left files behind");
    }
}

/// The roster's entry for the Texas lettings is a web page. The registry also has a dialect for the files
/// behind it, and the page must not be parsed as one of them.
#[test]
fn a_page_without_a_table_is_refused_with_its_reason() {
    let f = Fixture::new();
    f.capture(
        "txdot.bids",
        PUBLIC,
        CAPTURED,
        b"ITEM_DESC,PRICE\nBase,12\n",
    );
    let error = f.adopt("txdot.bids").unwrap_err();
    assert_eq!(
        (error.code.as_str(), error.exit_code, error.reason.as_str()),
        ("FQUARRY-REF-260", 3, "not_tabular")
    );
    assert!(error.message.contains("IndexPage"), "{}", error.message);
    assert!(!f.path("store").exists());
}

#[test]
fn a_receipt_can_be_named_and_must_belong_to_the_source() {
    let f = Fixture::new();
    let mines = f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let pa = f.capture("pa.dep_im", PUBLIC, CAPTURED, PA);
    let outcome = MirrorOutcome::Unavailable {
        reason: MirrorFailure::NotFound,
    };
    f.save("msha.mines", PUBLIC, CAPTURED + DAY, outcome);
    let with = |receipt: &WireDigest| {
        adopt(&AdoptRequest {
            receipt: Some(receipt.clone()),
            ..f.request("msha.mines")
        })
    };
    for other in [&pa, &sha256_wire_digest(b"no such receipt")] {
        assert_store_refusal(&with(other).unwrap_err(), "mirror_read_failed");
    }
    assert!(!f.path("store").exists());
    assert_eq!(with(&mines).unwrap().record.receipt_sha256, mines);
}

#[test]
fn the_store_is_never_a_folder_of_the_mirror() {
    let f = Fixture::new();
    f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let mirror = f.files("mirror");
    for store in ["mirror", "mirror/cas/new/store", "store/../mirror/store"] {
        let request = AdoptRequest {
            store: f.path(store),
            ..f.request("msha.mines")
        };
        assert_store_refusal(&adopt(&request).unwrap_err(), "store_inside_mirror");
    }
    assert_eq!(f.files("mirror"), mirror);
}

#[test]
fn every_capture_of_a_mirror_run_is_imported_and_read_back() {
    /// Text for people: `adopt` refuses it, because it holds no table.
    const NOTICE: &[u8] = b"%PDF-1.7 an invented notice\n";
    let f = Fixture::new();
    f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    f.capture("bls.ppi_notice", PUBLIC, CAPTURED + DAY, NOTICE);
    let failed = MirrorOutcome::Unavailable {
        reason: MirrorFailure::NotFound,
    };
    f.save("ky.kytc", PUBLIC, CAPTURED + DAY, failed);
    let import = |run: Option<&WireDigest>| import_run(&f.path("mirror"), &f.path("store"), run);
    assert_store_refusal(&import(None).unwrap_err(), "no_mirror_run");
    let (_, run) = f.mirror.backfill_runs(&f.principal, &f.config).unwrap();
    let run = WireDigest::parse_hex(&run.to_hex()).unwrap();
    let other = sha256_wire_digest(b"no such run");
    assert_store_refusal(&import(Some(&other)).unwrap_err(), "no_mirror_run");
    assert!(!f.path("store").exists());

    let mirror = f.files("mirror");
    let first = import(None).unwrap();
    assert_eq!(first.run_sha256, run);
    assert_eq!(first.without_file, ["ky.kytc"]);
    let found = first.imported.iter().map(|record| {
        let files = [
            ("objects", &record.content_sha256),
            ("terms", &record.terms_sha256),
        ];
        let [content, terms] = files.map(|(kind, digest)| {
            fs::read(f.path("store").join(kind).join(digest.as_str())).unwrap()
        });
        (
            record.source_id.as_str(),
            record.vintage_tag.as_str(),
            content,
            terms,
        )
    });
    let expected = [
        ("msha.mines", "2026-11-30", MINES.to_vec(), TERMS.to_vec()),
        (
            "bls.ppi_notice",
            "2026-12-01",
            NOTICE.to_vec(),
            TERMS.to_vec(),
        ),
    ];
    assert_eq!(found.collect::<Vec<_>>(), expected);

    // The same run again changes nothing, and a changed file is refused, not repaired.
    let store = f.files("store");
    assert_eq!(import(Some(&run)).unwrap(), first);
    assert_eq!(f.files("store"), store);
    let changed = f
        .path("store")
        .join("objects")
        .join(sha256_wire_digest(NOTICE).as_str());
    replace(&changed, b"another notice");
    assert_store_refusal(&import(None).unwrap_err(), "stored_file_differs");
    assert_eq!(f.files("mirror"), mirror);

    // A file that the mirror lost is found before anything is written.
    fs::remove_file(f.blob(NOTICE)).unwrap();
    let error = import_run(&f.path("mirror"), &f.path("new"), None).unwrap_err();
    assert_store_refusal(&error, "mirror_read_failed");
    assert!(!f.path("new").exists());
}

#[test]
fn an_interrupted_adoption_is_completed_and_a_changed_store_is_not_overwritten() {
    let f = Fixture::new();
    f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let first = f.adopt("msha.mines").unwrap();
    let whole = f.files("store");
    let record_file = f.path("store").join(&first.record_file);
    let rows_file = f
        .path("store")
        .join("rows")
        .join(first.record.rows_sha256.as_str());

    // Stopped after the row object: the record is missing, so nothing names the files yet.
    fs::remove_file(&record_file).unwrap();
    let error = stage(&f.path("store"), &f.path("stage")).unwrap_err();
    assert_store_refusal(&error, "nothing_adopted");
    assert_eq!(f.adopt("msha.mines").unwrap().files_written, 1);
    assert_eq!(f.files("store"), whole);

    replace(&rows_file, b"other rows");
    let changed = f.files("store");
    let error = f.adopt("msha.mines").unwrap_err();
    assert_store_refusal(&error, "stored_file_differs");
    assert_eq!(f.files("store"), changed);
}

#[test]
fn the_stage_folder_describes_every_adopted_table_of_the_corpus() {
    let f = Fixture::new();
    let mines = f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let pa = f.capture("pa.dep_im", PUBLIC, CAPTURED + DAY, PA);
    let va_receipt = f.capture("va.dmm", PUBLIC, CAPTURED, &va());
    f.capture("fmcsa.census", PUBLIC, CAPTURED, CARRIERS);
    for source in ["msha.mines", "pa.dep_im", "va.dmm", "fmcsa.census"] {
        f.adopt(source).unwrap();
    }
    let store = f.files("store");
    let staged = stage(&f.path("store"), &f.path("stage")).unwrap();
    assert_eq!(f.files("store"), store);

    let expected = [
        ("msha.mines", mines),
        ("pa.dep_im", pa),
        ("va.dmm", va_receipt),
    ];
    let expected = expected.map(|(source, receipt)| (source.to_owned(), receipt));
    assert_eq!(staged.staged, BTreeMap::from(expected));
    assert_eq!(staged.not_in_corpus, ["fmcsa.census"]);
    assert!(!staged.synthetic);
    // MVC-0 has 26 sources in `registries/sources.toml`, and three are here.
    assert_eq!(staged.missing.len(), 23);
    for source in ["ok.dom", "msha.hours", "txdot.bids"] {
        assert!(staged.missing.iter().any(|missing| missing == source));
    }

    let bytes = fs::read(&staged.corpus_inputs).unwrap();
    assert_eq!(
        staged.corpus_inputs,
        f.path("stage").join("corpus_inputs.json")
    );
    assert_eq!(staged.corpus_inputs_sha256, sha256_wire_digest(&bytes));
    let inputs: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(inputs["synthetic"], json!(false));
    assert_eq!(
        inputs["calibration_nodes"],
        json!(["va.dmm:2026-11-30:source_tons"])
    );
    assert_eq!(
        inputs["holdout_nodes"],
        json!(["pa.dep_im:2026-12-01:source_tons"])
    );
    let sources = inputs["sources"].as_array().unwrap();
    assert_eq!(sources.len(), 3);
    assert_eq!(sources[0]["source_id"], json!("msha.mines"));
    assert_eq!(
        sources[0]["origin"],
        json!(ArtifactOriginWire::RealPublicCapture)
    );
    assert_eq!(
        sources[0]["content_sha256"],
        json!(sha256_wire_digest(MINES))
    );
    // Rows read and rows accepted: PA prints one subtotal, which is set apart and not lost.
    for (source, rows) in sources.iter().zip([(2, 2), (2, 1), (1, 1)]) {
        let file = f
            .path("stage")
            .join(source["quarantine_report_file"].as_str().unwrap());
        let report: QuarantineReportWire =
            serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
        report.verify_digest().unwrap();
        assert!(report.conserves_rows());
        assert_eq!((report.rows_in, report.rows_accepted), rows);
    }
    let grants = f
        .path("stage")
        .join(inputs["grants_file"].as_str().unwrap());
    let grants: Value = serde_json::from_slice(&fs::read(grants).unwrap()).unwrap();
    assert_eq!(grants[0]["source_id"], json!("msha.mines"));
    assert_eq!(grants[0]["terms_sha256"], json!(sha256_wire_digest(TERMS)));
    // From the capture, and 90 days on: 2027-02-28T00:00:00Z.
    assert_eq!(grants[0]["valid_start_ns"], json!("1795996800000000000"));
    assert_eq!(grants[0]["valid_end_ns"], json!("1803772800000000000"));

    // Staging again changes nothing.
    let before = f.files("stage");
    assert_eq!(stage(&f.path("store"), &f.path("stage")).unwrap(), staged);
    assert_eq!(f.files("stage"), before);
}

#[test]
fn a_capture_over_loopback_stays_synthetic() {
    let f = Fixture::new();
    f.capture(
        "msha.mines",
        "http://127.0.0.1:8080/Mines.zip",
        CAPTURED,
        MINES,
    );
    let record = f.adopt("msha.mines").unwrap().record;
    assert_eq!(record.origin, ArtifactOriginWire::SyntheticFixture);
    let staged = stage(&f.path("store"), &f.path("stage")).unwrap();
    assert!(staged.synthetic);
    let inputs: Value = serde_json::from_slice(&fs::read(staged.corpus_inputs).unwrap()).unwrap();
    assert_eq!(inputs["synthetic"], json!(true));
    assert_eq!(inputs["sources"][0]["origin"], json!(record.origin));
}

#[test]
fn the_latest_capture_is_staged_whatever_was_adopted_last() {
    let f = Fixture::new();
    let early = f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let mut newer = MINES.to_vec();
    newer.extend_from_slice(b"4100001|\"Third\"|Active|TX|144200\r\n");
    let late = f.capture("msha.mines", PUBLIC, CAPTURED + DAY, &newer);
    for receipt in [&late, &early] {
        adopt(&AdoptRequest {
            receipt: Some(receipt.clone()),
            ..f.request("msha.mines")
        })
        .unwrap();
    }
    let staged = stage(&f.path("store"), &f.path("stage")).unwrap();
    assert_eq!(staged.staged["msha.mines"], late);
}

#[test]
fn a_changed_store_is_not_staged_and_the_old_stage_stays() {
    type Break = fn(&Fixture, &Adopted);
    let cases: [(&str, Break); 5] = [
        ("cas_blob_hash_mismatch", |f, adopted| {
            let rows = adopted.record.rows_sha256.as_str();
            replace(&f.path("store").join("rows").join(rows), b"other rows");
        }),
        ("missing_cas_blob", |f, adopted| {
            let terms = adopted.record.terms_sha256.as_str();
            fs::remove_file(f.path("store").join("terms").join(terms)).unwrap();
        }),
        ("corrupt_adoption_record", |f, adopted| {
            replace(&f.path("store").join(&adopted.record_file), b"{}");
        }),
        ("misplaced_adoption_record", |f, adopted| {
            let other = f.path("store").join("adoptions").join("msha.hours");
            fs::create_dir(&other).unwrap();
            let file = f.path("store").join(&adopted.record_file);
            fs::copy(&file, other.join(file.file_name().unwrap())).unwrap();
        }),
        // A record that names the rows of another file.
        ("row_object_of_another_file", |f, adopted| {
            f.capture("pa.dep_im", PUBLIC, CAPTURED, PA);
            let mut record = adopted.record.clone();
            record.rows_sha256 = f.adopt("pa.dep_im").unwrap().record.rows_sha256;
            let bytes = serde_json::to_vec(&record).unwrap();
            replace(&f.path("store").join(&adopted.record_file), &bytes);
        }),
    ];
    for (reason, damage) in cases {
        let f = Fixture::new();
        f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
        let adopted = f.adopt("msha.mines").unwrap();
        stage(&f.path("store"), &f.path("stage")).unwrap();
        let before = f.files("stage");
        damage(&f, &adopted);
        let error = stage(&f.path("store"), &f.path("stage")).unwrap_err();
        assert_store_refusal(&error, reason);
        assert_eq!(f.files("stage"), before, "{reason} changed the stage");
    }
}

#[test]
fn the_program_answers_in_json_with_the_exit_code_of_the_answer() {
    let f = Fixture::new();
    f.capture("msha.mines", PUBLIC, CAPTURED, MINES);
    let run = |args: &[&str]| -> Output {
        Command::new(env!("CARGO_BIN_EXE_fquarry-ingest"))
            .args(args)
            .output()
            .unwrap()
    };
    let answer = |output: &Output| -> Value { serde_json::from_slice(&output.stdout).unwrap() };
    let path = |name: &str| f.path(name).to_str().unwrap().to_owned();
    let (mirror, store, out) = (path("mirror"), path("store"), path("stage"));
    let adopt = [
        "adopt",
        "--mirror-dir",
        &mirror,
        "--store",
        &store,
        "--source",
    ];

    let adopted = run(&[&adopt[..], &["msha.mines"]].concat());
    assert_eq!(adopted.status.code(), Some(0));
    assert_eq!(answer(&adopted)["files_written"], json!(4));
    let staged = run(&["stage", "--store", &store, "--out", &out]);
    assert_eq!(staged.status.code(), Some(0));
    assert_eq!(answer(&staged)["synthetic"], json!(false));

    f.mirror.backfill_runs(&f.principal, &f.config).unwrap();
    let imported = run(&["import", "--mirror-dir", &mirror, "--store", &store]);
    assert_eq!(imported.status.code(), Some(0));
    let source = &answer(&imported)["imported"][0]["source_id"];
    assert_eq!(source, &json!("msha.mines"));

    let refused = run(&[&adopt[..], &["msha.hours"]].concat());
    assert_eq!(refused.status.code(), Some(8));
    assert_eq!(answer(&refused)["code"], json!("FQUARRY-REF-267"));
    for wrong in [
        &["stage", "--store", &store][..],
        &["stage", "--store", &store, "--store", &store],
        &["import", "--mirror-dir", &mirror],
        &[
            "import",
            "--mirror-dir",
            &mirror,
            "--store",
            &store,
            "--run",
            "1",
        ],
        &["adopt", "--source", "msha.mines", "--force", "yes"],
    ] {
        let output = run(wrong);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("FQUARRY-REF-492"));
    }
}
