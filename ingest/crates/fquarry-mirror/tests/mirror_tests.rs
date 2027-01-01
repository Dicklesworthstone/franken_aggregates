//! Unit and property tests for `fquarry-mirror` (BD-018.01).
//!
//! All network tests talk exclusively to a local loopback `127.0.0.1` HTTP/1.1 test server
//! (`LOOPBACK_FIXTURE_TEST_ONLY`). They prove retry, timeout, canary, custody, CAS, rate-limit,
//! and receipt logic — never live external capture (AGENTS.md "Mirror custody", ORDERS.md).

#![forbid(unsafe_code)]

use fquarry_mirror::canary::run_dialect_schema_check;
use fquarry_mirror::{
    AdmittedSnapshot, ArtifactOriginKind, AvailabilityBound, BanReason, Digest, EndpointStatus,
    ExecutionPrincipal, FMT_DATASRC_1, FetchOptions, HalfOpenInterval, IsolationBoundary,
    LaneSnapshotRecord, LicenceTier, MirrorCas, MirrorConfig, MirrorError, MirrorFailure,
    MirrorOutcome, MirrorReceipt, MirrorRoster, MirrorRunManifest, MirrorRunSpan,
    NON_WEEK1_MVC0_EXCLUDED_IDS, ProducerAuditVerdict, RefusalCode, ResolutionMode, RosterEntry,
    RunReceipt, SharedSecRateLimiter, SnapshotLane, TermsReceipt, capture_terms,
    detect_os_username, enforce_mirror_custody, enforce_no_silent_stand_in,
    evaluate_canary_and_schema, expand_abbreviated_url, fetch_source, is_loopback_url,
    is_sec_edgar_source, max_requests_in_any_window, order_sec_sources_bulk_first,
    run_canary_predicate, run_producer_audit,
};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tempfile::TempDir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

/// Pinned SHA-256 golden digest of the frozen `registries/m0_week1_mirror.toml` fixture
/// shared with BD-019.02's strict FMT-DATASRC-1 decoder.
const FROZEN_WEEK1_ROSTER_GOLDEN_SHA256: &str =
    "5bbc1a498f00faaa9fbe1955a0c1d85821a27614baaf83844ed01f5faacf2cc4";

fn repo_root() -> PathBuf {
    // ingest/crates/fquarry-mirror -> repo root is 3 levels up
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .expect("repo root")
        .to_path_buf()
}

fn mirror_principal() -> (ExecutionPrincipal, MirrorConfig) {
    let principal = ExecutionPrincipal::OsUser {
        username: "fquarry_mirror_svc".to_string(),
    };
    let config = MirrorConfig {
        mirror_user: Some("fquarry_mirror_svc".to_string()),
        sec_user_agent: None,
        bls_user_agent: None,
        loopback_test_mode: true,
        timeout_ms: Some(5_000),
    };
    (principal, config)
}

fn base_entry(source_id: &str, url: &str, terms_url: &str) -> RosterEntry {
    RosterEntry {
        source_id: source_id.to_string(),
        priority_group: "test.group".to_string(),
        canonical_url: url.to_string(),
        archive_for_url: None,
        resolution_mode: ResolutionMode::DirectAppE,
        resolution_index_url: None,
        resolution_receipt_id: None,
        publisher: "Test Publisher".to_string(),
        terms_url: terms_url.to_string(),
        dialect_id: "test_text_v1".to_string(),
        cadence: "Daily".to_string(),
        licence: LicenceTier::T1PublicDomain,
        expected_status: EndpointStatus::Live,
        coverage_annotation: None,
        health_body_canary: "text_nonempty".to_string(),
        guard_rule: "Test guard rule".to_string(),
        snapshot_lane: None,
        sec_bulk_first: None,
        confidentiality_predicates: Vec::new(),
        mor_case_refs: Vec::new(),
    }
}

#[derive(Clone)]
enum MockRoute {
    Ok {
        content_type: &'static str,
        body: Vec<u8>,
    },
    Status(u16, Vec<u8>),
    /// Respond with an HTTP 3xx redirect pointing to `location`.
    Redirect(u16, String),
    /// Accept TCP connection and never send any HTTP response bytes until the client
    /// disconnects or the test server shuts down (eliminates timeout timing races).
    NeverRespond,
    /// Immediately drop TCP connection without sending any HTTP response.
    Reset,
    /// Answer the first request for this path in one way and every later one in another.
    FirstThen(Box<MockRoute>, Box<MockRoute>),
}

type RecordedRequest = (String, Option<String>);
type RequestLog = Arc<Mutex<Vec<RecordedRequest>>>;

struct LoopbackServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    requested_paths: RequestLog,
    handle: Option<thread::JoinHandle<()>>,
}

impl LoopbackServer {
    fn start(routes: BTreeMap<String, MockRoute>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local_addr");

        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let requested_paths = Arc::new(Mutex::new(Vec::new()));
        let req_log = Arc::clone(&requested_paths);
        let routes = Arc::new(routes);

        let handle = thread::spawn(move || {
            for incoming in listener.incoming() {
                if stop_flag.load(Ordering::SeqCst) {
                    break;
                }
                match incoming {
                    Ok(stream) => {
                        let routes_c = Arc::clone(&routes);
                        let log_c = Arc::clone(&req_log);
                        let stop_c = Arc::clone(&stop_flag);
                        thread::spawn(move || handle_conn(stream, &routes_c, &log_c, &stop_c));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            addr,
            stop,
            requested_paths,
            handle: Some(handle),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    fn recorded_requests(&self) -> Vec<RecordedRequest> {
        self.requested_paths.lock().expect("lock requests").clone()
    }
}

impl Drop for LoopbackServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(self.addr);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn handle_conn(
    mut stream: TcpStream,
    routes: &BTreeMap<String, MockRoute>,
    log: &RequestLog,
    stop: &AtomicBool,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req_str = String::from_utf8_lossy(&buf[..n]);
    let path = req_str
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/")
        .to_string();
    let user_agent = req_str.lines().find_map(|line| {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("user-agent:") {
            Some(line[11..].trim().to_string())
        } else {
            None
        }
    });

    let first_for_path = {
        let mut log = log.lock().expect("lock log");
        let first = log.iter().all(|(earlier, _)| *earlier != path);
        log.push((path.clone(), user_agent));
        first
    };

    let route = match routes.get(&path).cloned() {
        Some(MockRoute::FirstThen(first, _)) if first_for_path => *first,
        Some(MockRoute::FirstThen(_, then)) => *then,
        Some(route) => route,
        None => MockRoute::Status(404, b"not found".to_vec()),
    };

    match route {
        MockRoute::Ok { content_type, body } => {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
        MockRoute::Status(code, body) => {
            let reason = match code {
                403 => "Forbidden",
                404 => "Not Found",
                503 => "Service Unavailable",
                _ => "Error",
            };
            let header = format!(
                "HTTP/1.1 {code} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
        MockRoute::Redirect(code, location) => {
            let header = format!(
                "HTTP/1.1 {code} Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.flush();
        }
        MockRoute::NeverRespond => {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(25)));
            let mut discard = [0u8; 64];
            while !stop.load(Ordering::SeqCst) {
                match stream.read(&mut discard) {
                    Ok(0) => break,
                    Ok(_) => {}
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                        ) => {}
                    Err(_) => break,
                }
            }
        }
        MockRoute::Reset => {
            // Drop socket immediately without sending bytes.
        }
        MockRoute::FirstThen(..) => unreachable!("one of its two routes was chosen above"),
    }
}

/// Build a valid ZIP archive containing `(filename, bytes)` entries for tests.
fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default();
        for &(name, data) in entries {
            writer.start_file(name, opts).expect("start zip file");
            writer.write_all(data).expect("write zip data");
        }
        writer.finish().expect("finish zip");
    }
    cursor.into_inner()
}

/// Build a minimal standards-compliant OLE2 Compound File + BIFF8 Workbook `.xls` binary
/// for testing `va_biff8_ole2` without committing external binary spreadsheets.
fn make_minimal_biff8_xls(biff_version: u16, include_eof: bool) -> Vec<u8> {
    const SECTOR_SIZE: usize = 512;
    const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
    const FATSECT: u32 = 0xFFFF_FFFD;
    const FREESECT: u32 = 0xFFFF_FFFF;

    // Layout (512-byte sectors):
    // Header (bytes 0..512)
    // Sector 0: FAT sector
    // Sector 1: Directory sector (Root Entry + Workbook)
    // Sector 2..=9: Workbook stream (8 sectors = 4096 bytes >= mini_stream_cutoff so normal FAT)
    let wb_sectors: u32 = 8;
    let total_sectors = 2 + wb_sectors as usize;
    let mut file = vec![0u8; (1 + total_sectors) * SECTOR_SIZE];

    // Header
    file[0..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    file[24..26].copy_from_slice(&0x003Eu16.to_le_bytes()); // minor version
    file[26..28].copy_from_slice(&0x0003u16.to_le_bytes()); // major version 3
    file[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes()); // little-endian
    file[30..32].copy_from_slice(&9u16.to_le_bytes()); // 512-byte sectors
    file[32..34].copy_from_slice(&6u16.to_le_bytes()); // 64-byte mini sectors
    file[44..48].copy_from_slice(&1u32.to_le_bytes()); // 1 FAT sector
    file[48..52].copy_from_slice(&1u32.to_le_bytes()); // first directory sector = 1
    file[56..60].copy_from_slice(&4096u32.to_le_bytes()); // mini stream cutoff
    file[60..64].copy_from_slice(&ENDOFCHAIN.to_le_bytes()); // no mini FAT
    file[68..72].copy_from_slice(&ENDOFCHAIN.to_le_bytes()); // no extra DIFAT
    // DIFAT array in header: slot 0 = sector 0, remaining 108 slots = FREESECT
    file[76..80].copy_from_slice(&0u32.to_le_bytes());
    for slot in 1..109 {
        let off = 76 + slot * 4;
        file[off..off + 4].copy_from_slice(&FREESECT.to_le_bytes());
    }

    // Sector 0: FAT
    let fat_off = SECTOR_SIZE;
    let mut fat_entries = [FREESECT; 128];
    fat_entries[0] = FATSECT;
    fat_entries[1] = ENDOFCHAIN; // directory sector
    for s in 0..wb_sectors {
        let sec_idx = (2 + s) as usize;
        fat_entries[sec_idx] = if s + 1 < wb_sectors {
            2 + s + 1
        } else {
            ENDOFCHAIN
        };
    }
    for (idx, val) in fat_entries.iter().enumerate() {
        let o = fat_off + idx * 4;
        file[o..o + 4].copy_from_slice(&val.to_le_bytes());
    }

    // Sector 1: Directory entries
    let dir_off = 2 * SECTOR_SIZE;
    // Entry 0: Root Entry
    write_ole2_dir_entry(
        &mut file[dir_off..dir_off + 128],
        "Root Entry",
        5,
        ENDOFCHAIN,
        0,
    );
    // Entry 1: Workbook (size 4096 bytes -> starts at sector 2)
    let wb_len = wb_sectors * (SECTOR_SIZE as u32);
    write_ole2_dir_entry(
        &mut file[dir_off + 128..dir_off + 256],
        "Workbook",
        2,
        2,
        wb_len,
    );

    // Sector 2..: BIFF8 Workbook stream records
    let wb_off = 3 * SECTOR_SIZE;
    let mut wb = Vec::new();
    // BOF record: opcode 0x0809, len 16, version biff_version (0x0600 for BIFF8), type 0x0005 (globals)
    wb.extend_from_slice(&0x0809u16.to_le_bytes());
    wb.extend_from_slice(&16u16.to_le_bytes());
    wb.extend_from_slice(&biff_version.to_le_bytes());
    wb.extend_from_slice(&0x0005u16.to_le_bytes());
    wb.extend_from_slice(&[0u8; 12]);
    // CODEPAGE record: opcode 0x0042, len 2, UTF-16 (1200)
    wb.extend_from_slice(&0x0042u16.to_le_bytes());
    wb.extend_from_slice(&2u16.to_le_bytes());
    wb.extend_from_slice(&1200u16.to_le_bytes());
    // EOF record: opcode 0x000A, len 0
    if include_eof {
        wb.extend_from_slice(&0x000Au16.to_le_bytes());
        wb.extend_from_slice(&0u16.to_le_bytes());
    }
    file[wb_off..wb_off + wb.len()].copy_from_slice(&wb);
    file
}

fn write_ole2_dir_entry(slot: &mut [u8], name: &str, obj_type: u8, start_sec: u32, size: u32) {
    let mut utf16: Vec<u16> = name.encode_utf16().collect();
    utf16.push(0);
    for (i, u) in utf16.iter().enumerate() {
        let o = i * 2;
        slot[o..o + 2].copy_from_slice(&u.to_le_bytes());
    }
    let name_bytes = (utf16.len() * 2) as u16;
    slot[64..66].copy_from_slice(&name_bytes.to_le_bytes());
    slot[66] = obj_type;
    slot[67] = 1; // black node
    slot[68..72].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // left sibling
    slot[72..76].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // right sibling
    slot[76..80].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // child
    slot[116..120].copy_from_slice(&start_sec.to_le_bytes());
    slot[120..124].copy_from_slice(&size.to_le_bytes());
}

// =============================================================================
// Unit tests
// =============================================================================

#[test]
fn test_mirror_receipt_outcome_snapshot_failure_roundtrip() {
    let snap = AdmittedSnapshot {
        retrieved_url: "https://example.gov/data.zip".to_string(),
        retrieved_utc: 1_764_374_400,
        raw_bytes: 1234,
        content_sha256: *Digest::sha256(b"payload").as_bytes(),
        terms_sha256: *Digest::sha256(b"terms").as_bytes(),
        cas_uri: format!("cas://sha256/{}", Digest::sha256(b"payload").to_hex()),
        canary_receipt: Digest::sha256(b"canary"),
        schema_receipt: Digest::sha256(b"schema"),
    };

    let receipts = [
        MirrorReceipt {
            source_id: "msha.mines".to_string(),
            requested_url: "https://example.gov/mines.zip".to_string(),
            attempted_utc: 1_764_374_400,
            http_status: Some(200),
            outcome: MirrorOutcome::Live(snap.clone()),
        },
        MirrorReceipt {
            source_id: "epa.ejscreen_pedp".to_string(),
            requested_url: "https://www.epa.gov/ejscreen".to_string(),
            attempted_utc: 1_764_374_401,
            http_status: Some(200),
            outcome: MirrorOutcome::ArchivedSubstitute {
                original_failure: MirrorFailure::NotFound,
                archive: snap,
            },
        },
        MirrorReceipt {
            source_id: "fhwa.producers_soft_error".to_string(),
            requested_url: "https://www.fhwa.dot.gov/pavement/aggregates/producers.cfm".to_string(),
            attempted_utc: 1_764_374_402,
            http_status: Some(200),
            outcome: MirrorOutcome::Unavailable {
                reason: MirrorFailure::SoftError,
            },
        },
    ];

    for receipt in &receipts {
        let json = serde_json::to_string(receipt).expect("serialize MirrorReceipt");
        let decoded: MirrorReceipt =
            serde_json::from_str(&json).expect("deserialize MirrorReceipt");
        assert_eq!(&decoded, receipt);
    }

    // All 7 §38.4 MirrorFailure variants round-trip cleanly.
    let all_failures = [
        MirrorFailure::NotFound,
        MirrorFailure::Blocked,
        MirrorFailure::TooLarge,
        MirrorFailure::SoftError,
        MirrorFailure::Timeout,
        MirrorFailure::OtherStatus(503),
        MirrorFailure::TermsUnverified,
    ];
    for failure in all_failures {
        let s = serde_json::to_string(&failure).expect("serialize failure");
        let back: MirrorFailure = serde_json::from_str(&s).expect("deserialize failure");
        assert_eq!(back, failure);
    }

    assert_eq!(
        MirrorFailure::from_http_status(404),
        MirrorFailure::NotFound
    );
    assert_eq!(MirrorFailure::from_http_status(403), MirrorFailure::Blocked);
    assert_eq!(
        MirrorFailure::from_http_status(503),
        MirrorFailure::OtherStatus(503)
    );
}

#[test]
fn test_frozen_week1_roster_golden_digest_and_exclusions() {
    let roster_path = repo_root().join("registries/m0_week1_mirror.toml");
    let frozen = MirrorRoster::load_file(&roster_path).expect("load frozen Week-1 roster");

    assert_eq!(frozen.roster.schema_version, FMT_DATASRC_1);
    assert_eq!(
        frozen.raw_digest.to_hex(),
        FROZEN_WEEK1_ROSTER_GOLDEN_SHA256,
        "frozen registries/m0_week1_mirror.toml digest must match shared golden fixture digest"
    );

    // MVC-0 non-Week-1 sources must be absent (§38.8).
    for excluded in NON_WEEK1_MVC0_EXCLUDED_IDS {
        assert!(
            frozen.roster.get(excluded).is_none(),
            "MVC-0 non-Week-1 source '{excluded}' must not be present in Week-1 roster"
        );
    }

    // Verify key §38.8 priority endpoints, App. E.1 expansions, freeze-time index resolutions,
    // App. E.5 404/soft-error routes, discontinued BLS PPIs, and ArchivedSubstitute.
    let expected_ids = [
        "msha.index",
        "msha.mines",
        "msha.ctrl_hist",
        "msha.hours",
        "msha.hours_def",
        "msha.prod_quarterly",
        "usgs.mis_conagg",
        "usgs.mis_conagg_xlsx",
        "usgs.agg_ts",
        "usgs.mcs_stone",
        "usgs.mcs_sg",
        "pa.dep_im",
        "pa.dep_im.2012",
        "pa.dep_im.2024",
        "va.dmm",
        "ok.dom",
        "ok.dom.2024_operator",
        "ok.dom.2021_revised",
        "txdot.crsqc",
        "txdot.brsqc",
        "txdot.brsqc_legacy_404",
        "wa.wsdot",
        "or.odot_dogami",
        "txdot.bids",
        "txdot.bids_dashboard",
        "bls.ppi",
        "bls.ppi_discontinued_21231",
        "bls.ppi_discontinued_212313",
        "bls.ppi_discontinued_212319",
        "bls.qcew",
        "bls.oews",
        "eia.diesel",
        "eia.power",
        "sec.edgar",
        "sec.edgar.companyfacts",
        "sec.edgar.submissions",
        "doj_ftc.cases",
        "doj_ftc.doc_nj_asphalt",
        "doj_ftc.ftc_c4131",
        "doj_ftc.ftc_c4014",
        "doj_ftc.ftc_c4519",
        "doj_ftc.ftc_d9402",
        "dot.ntad",
        "dot.ntad.staa_roads",
        "usace.water",
        "dot.faf5_6",
        "tceq.apo",
        "nc.deq_dot",
        "epa.ejscreen_pedp",
        "epa.ejscreen_retired_404",
        "hifld.geoplatform_404",
        "wa.dnr_active_permits_404",
        "mn.dot_aggregate_404",
        "ny.dot_approved_404",
        "fhwa.producers_soft_error",
    ];
    for id in expected_ids {
        assert!(
            frozen.roster.get(id).is_some(),
            "missing required Week-1 endpoint '{id}'"
        );
    }

    // Verify all 5 Day-1 monitor lanes RL-AGG-01..05 are covered.
    let lanes: std::collections::BTreeSet<SnapshotLane> = frozen
        .roster
        .sources
        .iter()
        .filter_map(|e| e.snapshot_lane)
        .collect();
    assert_eq!(lanes.len(), 5, "all five RL-AGG-01..05 lanes must be bound");

    // Verify NJ AG complaint is T3 (not T1) and SEC filings are T3 (not T1).
    let nj = frozen.roster.get("doj_ftc.doc_nj_asphalt").expect("nj");
    assert!(matches!(
        nj.licence,
        LicenceTier::T3IsolatedOrFactsOnly { .. }
    ));
    let sec = frozen.roster.get("sec.edgar").expect("sec");
    assert!(matches!(
        sec.licence,
        LicenceTier::T3IsolatedOrFactsOnly { .. }
    ));
}

#[test]
fn test_roster_loader_rejects_missing_fields_unknown_fields_and_sec_t1() {
    let valid_toml = r#"
schema_version = "FMT-DATASRC-1"
roster_id = "test-roster"
milestone = "M0"
frozen_at_utc = "2026-11-29T00:00:00Z"
catalog_verified_date = "2026-11-28"

[[sources]]
source_id = "test.one"
priority_group = "msha.core"
canonical_url = "https://example.gov/data.txt"
resolution_mode = "DirectAppE"
publisher = "USDOL MSHA"
terms_url = "https://example.gov/terms"
dialect_id = "test_dialect_v1"
cadence = "Weekly"
licence = { tier = "T1PublicDomain" }
expected_status = "Live"
health_body_canary = "text_nonempty"
guard_rule = "test rule"
"#;
    assert!(MirrorRoster::from_toml_bytes(valid_toml.as_bytes()).is_ok());

    // Reject missing publisher, terms_url, dialect_id (parser), cadence, tier (licence), or canary.
    for (needle, replacement) in [
        ("publisher = \"USDOL MSHA\"", "publisher = \"\""),
        (
            "terms_url = \"https://example.gov/terms\"",
            "terms_url = \"\"",
        ),
        ("dialect_id = \"test_dialect_v1\"", "dialect_id = \"\""),
        ("cadence = \"Weekly\"", "cadence = \"\""),
        (
            "health_body_canary = \"text_nonempty\"",
            "health_body_canary = \"\"",
        ),
        ("licence = { tier = \"T1PublicDomain\" }", ""),
    ] {
        let bad = valid_toml.replace(needle, replacement);
        assert!(
            MirrorRoster::from_toml_bytes(bad.as_bytes()).is_err(),
            "expected roster loader to reject mutation removing/emptying '{needle}'"
        );
    }

    // Reject unknown field (e.g. custom confidentiality count floor or differencing switch).
    let with_custom_floor = format!("{valid_toml}min_operations = 2\n");
    assert!(MirrorRoster::from_toml_bytes(with_custom_floor.as_bytes()).is_err());

    // Reject T1PublicDomain inferred on private SEC filer endpoint.
    let sec_t1 = valid_toml
        .replace("source_id = \"test.one\"", "source_id = \"sec.edgar\"")
        .replace(
            "canonical_url = \"https://example.gov/data.txt\"",
            "canonical_url = \"https://www.sec.gov/search-filings/edgar-application-programming-interfaces\"",
        );
    assert!(MirrorRoster::from_toml_bytes(sec_t1.as_bytes()).is_err());

    // Reject duplicate source_id.
    let dup = format!(
        "{valid_toml}\n[[sources]]\nsource_id = \"test.one\"\npriority_group = \"msha.core\"\ncanonical_url = \"https://example.gov/b.txt\"\nresolution_mode = \"DirectAppE\"\npublisher = \"USDOL MSHA\"\nterms_url = \"https://example.gov/terms\"\ndialect_id = \"test_dialect_v1\"\ncadence = \"Weekly\"\nlicence = {{ tier = \"T1PublicDomain\" }}\nexpected_status = \"Live\"\nhealth_body_canary = \"text_nonempty\"\nguard_rule = \"rule\"\n"
    );
    assert!(MirrorRoster::from_toml_bytes(dup.as_bytes()).is_err());
}

#[test]
fn test_roster_loader_rejects_pattern_built_url_without_freeze_receipt() {
    // Pattern-built PA 2024 URL guessed from 2025 filename without a freeze-time receipt -> REJECTED.
    let pattern_built_pa = r#"
schema_version = "FMT-DATASRC-1"
roster_id = "test-pa"
milestone = "M0"
frozen_at_utc = "2026-11-29T00:00:00Z"
catalog_verified_date = "2026-11-28"

[[sources]]
source_id = "pa.dep_im.2024"
priority_group = "pa.dep_im"
canonical_url = "https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2024/2024IndustrialMineralsMines_ListedbyCounty.xlsx"
resolution_mode = "NoIndexPage"
publisher = "PA DEP"
terms_url = "https://files.dep.state.pa.us/terms"
dialect_id = "pa_dep_im_xlsx_v1"
cadence = "Annual (2024)"
licence = { tier = "T3IsolatedOrFactsOnly", boundary = "FactsOnlyNoRawExport", max_verbatim_bytes = 256 }
expected_status = "Live"
health_body_canary = "xlsx_nonempty"
guard_rule = "test"
"#;
    assert!(
        MirrorRoster::from_toml_bytes(pattern_built_pa.as_bytes()).is_err(),
        "pattern-built PA 2024 URL without freeze-time receipt must be rejected"
    );

    // Same for IndexResolveAtFreeze with a URL but no resolution_receipt_id -> REJECTED.
    let unreceipted_index = r#"
schema_version = "FMT-DATASRC-1"
roster_id = "test-idx"
milestone = "M0"
frozen_at_utc = "2026-11-29T00:00:00Z"
catalog_verified_date = "2026-11-28"

[[sources]]
source_id = "msha.prod_quarterly"
priority_group = "msha.core"
canonical_url = "https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdQuarterly.zip"
resolution_mode = "IndexResolveAtFreeze"
resolution_index_url = "https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp"
publisher = "USDOL MSHA"
terms_url = "https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp"
dialect_id = "msha_pipe_zip_v1"
cadence = "Quarterly"
licence = { tier = "T1PublicDomain" }
expected_status = "Live"
health_body_canary = "msha_mine_id_latin1_pipe"
guard_rule = "test"
"#;
    assert!(
        MirrorRoster::from_toml_bytes(unreceipted_index.as_bytes()).is_err(),
        "IndexResolveAtFreeze URL without freeze-time receipt must be rejected"
    );

    // With an explicit freeze-time resolution_receipt_id, it is accepted.
    let with_receipt =
        format!("{unreceipted_index}resolution_receipt_id = \"rcpt-msha-index-001\"\n");
    assert!(MirrorRoster::from_toml_bytes(with_receipt.as_bytes()).is_ok());
}

#[test]
fn test_abbreviated_url_expansion_app_e1_rule() {
    let txdot = expand_abbreviated_url(
        "https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-items-and-index.html",
        ".../bid-tabulations-dashboard.html",
    )
    .expect("expand txdot.bids");
    assert_eq!(
        txdot,
        "https://www.txdot.gov/business/road-bridge-maintenance/contract-letting/bid-tabulations-dashboard.html"
    );

    let msha = expand_abbreviated_url(
        "https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdYearly.zip",
        ".../MineSProdYearly_Definition_File.txt",
    )
    .expect("expand msha.hours");
    assert_eq!(
        msha,
        "https://arlweb.msha.gov/OpenGovernmentData/DataSets/MineSProdYearly_Definition_File.txt"
    );

    let mo = expand_abbreviated_url(
        "https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Sites/FeatureServer/0",
        ".../MO_LRIS_Effective_Mine_Boundaries/FeatureServer/0",
    )
    .expect("expand multi-segment");
    assert_eq!(
        mo,
        "https://services2.arcgis.com/kNS2ppBA4rwAQQZy/arcgis/rest/services/MO_LRIS_Effective_Mine_Boundaries/FeatureServer/0"
    );
}

#[test]
fn test_canary_msha_mine_id_latin1_pipe() {
    // Raw ISO-8859-1 (latin-1) bytes with high-bit characters (0xE9 = é, 0xF1 = ñ — non-UTF-8!)
    let mut raw_latin1 = b"MINE_ID|CURRENT_MINE_NAME|STATE\n".to_vec();
    raw_latin1.extend_from_slice(b"0100001|Ca\xf1on Crushed Stone \xe9|TX\n");
    assert!(
        std::str::from_utf8(&raw_latin1).is_err(),
        "fixture must be non-UTF-8 latin-1"
    );

    assert!(run_canary_predicate("msha.mines", "msha_mine_id_latin1_pipe", &raw_latin1, 0).is_ok());

    // Inside a ZIP archive
    let zipped = make_zip(&[("Mines.txt", &raw_latin1)]);
    assert!(run_canary_predicate("msha.mines", "msha_mine_id_latin1_pipe", &zipped, 0).is_ok());

    // Missing MINE_ID column rejected
    let no_mine_id = b"OTHER_COL|NAME\n1|Quarry\n";
    let err = run_canary_predicate("msha.mines", "msha_mine_id_latin1_pipe", no_mine_id, 0)
        .expect_err("missing MINE_ID must fail");
    assert_eq!(err.code(), "FQUARRY-REF-255");
    assert_eq!(err.exit_code, 5);

    // Comma-delimited instead of pipe rejected
    let comma_csv = b"MINE_ID,NAME\n1,Quarry\n";
    assert!(run_canary_predicate("msha.mines", "msha_mine_id_latin1_pipe", comma_csv, 0).is_err());
}

/// The dialect alone decides which container a body must have. Each row: a dialect of the roster, a body that
/// belongs to it, and a body that is well formed but belongs to another format.
#[test]
fn a_body_must_have_the_container_of_its_dialect() {
    let xls = make_minimal_biff8_xls(0x0600, true);
    let xlsx = make_zip(&[
        ("xl/workbook.xml", b"<workbook/>"),
        ("xl/worksheets/sheet1.xml", b"<worksheet/>"),
    ]);
    let zip = make_zip(&[("CIK0000000001.json", b"{}")]);
    let pipe = b"MINE_ID|STATE\n0100001|TX\n".as_slice();
    let pdf = b"%PDF-1.7\n%%EOF\n".as_slice();
    let json = br#"{"status":"REQUEST_SUCCEEDED"}"#.as_slice();
    let page = b"<html><body>Area, employment</body></html>".as_slice();
    let error_page = b"<html><h1>SERVER ERROR</h1></html>".as_slice();
    let rows: [(&str, &[u8], &[u8]); 9] = [
        ("va_dmm_xls_biff8_v1", &xls, &xlsx),
        ("pa_dep_im_xlsx_v1", &xlsx, &zip),
        ("usgs_mis_xlsx_v1", &xlsx, &xls),
        ("adot_cleared_pdf_v1", pdf, &zip),
        ("sec_edgar_bulk_zip_v1", &zip, pipe),
        ("msha_pipe_zip_v1", pipe, pdf),
        ("bls_api_json_v1", json, br#"{"status":404}"#),
        ("bls_qcew_csv_v1", b"area_fips,own_code\n48000,5\n", page),
        ("eia_diesel_html_v1", page, error_page),
    ];
    for (dialect, own, other) in rows {
        run_dialect_schema_check("test.source", dialect, own)
            .unwrap_or_else(|e| panic!("{dialect} refused its own format: {}", e.message));
        let err = run_dialect_schema_check("test.source", dialect, other)
            .expect_err("another format must be refused");
        assert_eq!(
            (err.code(), err.exit_code),
            ("FQUARRY-REF-255", 5),
            "{dialect}"
        );
        assert!(
            run_dialect_schema_check("test.source", dialect, b"").is_err(),
            "{dialect}: empty"
        );
    }
}

#[test]
fn a_blank_sec_contact_counts_as_none_and_a_timeout_has_a_floor() {
    let mut config = MirrorConfig::default();
    for blank in [None, Some(""), Some(" \t ")] {
        config.sec_user_agent = blank.map(str::to_string);
        let err = config
            .require_sec_user_agent()
            .expect_err("no contact string");
        assert_eq!((err.code(), err.exit_code), ("FQUARRY-REF-255", 5));
    }
    config.sec_user_agent = Some("  loopback-test/0.1 ".to_string());
    assert_eq!(
        config.require_sec_user_agent().expect("contact"),
        "loopback-test/0.1"
    );

    // 15 s without a setting. A setting below 50 ms would fail every request, so 50 ms is the least.
    for (set, expected) in [
        (None, 15_000),
        (Some(0), 50),
        (Some(49), 50),
        (Some(51), 51),
    ] {
        config.timeout_ms = set;
        assert_eq!(config.effective_timeout_ms(), expected, "{set:?}");
    }
}

/// The counts and the four names were read off the roster files with `grep`, not with the loader.
#[test]
fn both_rosters_have_the_counted_statuses_and_the_four_sec_sources() {
    for (file, entries, live, archived, unavailable) in [
        ("m0_week1_mirror.toml", 104, 67, 1, 36),
        ("m0_week1_mirror_r2.toml", 111, 75, 1, 35),
        ("m0_week1_mirror_r3.toml", 111, 75, 1, 35),
        ("m0_week1_mirror_r4.toml", 114, 81, 1, 32),
    ] {
        let path = repo_root().join("registries").join(file);
        let frozen = MirrorRoster::load_file(&path).expect("load roster");
        let bytes = fs::read(&path).expect("read roster");
        let summary = frozen
            .roster
            .freeze_summary(frozen.raw_digest, frozen.raw_bytes_len);
        assert_eq!(
            (
                summary.entry_count,
                summary.live_expected_count,
                summary.archived_substitute_expected_count,
                summary.unavailable_expected_count,
            ),
            (entries, live, archived, unavailable),
            "{file}"
        );
        assert_eq!(summary.raw_bytes_len, bytes.len() as u64, "{file}");
        assert_eq!(summary.roster_digest, frozen.raw_digest, "{file}");

        // `sec.edgar.rule_1304` is in the SEC group too, but eCFR publishes it: it takes none of the SEC budget.
        let mut sec: Vec<&str> = frozen
            .roster
            .sources
            .iter()
            .filter(|entry| is_sec_edgar_source(entry))
            .map(|entry| entry.source_id.as_str())
            .collect();
        sec.sort_unstable();
        let expected = [
            "sec.edgar",
            "sec.edgar.companyfacts",
            "sec.edgar.efts",
            "sec.edgar.submissions",
        ];
        assert_eq!(sec, expected, "{file}");
    }
}

#[test]
fn a_digest_is_64_hex_characters() {
    let good = "0123456789abcdef".repeat(4);
    assert_eq!(Digest::from_hex(&good).expect("digest").to_string(), good);
    for bad in [
        &good[1..],
        &format!("{good}0"),
        "",
        &format!("{}g", &good[1..]),
    ] {
        let err = Digest::from_hex(bad).expect_err("not a digest");
        assert_eq!(
            (err.code(), err.exit_code),
            ("FQUARRY-REF-267", 8),
            "{bad:?}"
        );
    }
}

#[test]
fn test_canary_usgs_t2_43_numeric_states() {
    let states = [
        "Alabama",
        "Alaska",
        "Arizona",
        "Arkansas",
        "California",
        "Colorado",
        "Connecticut",
        "Delaware",
        "Florida",
        "Georgia",
        "Hawaii",
        "Idaho",
        "Illinois",
        "Indiana",
        "Iowa",
        "Kansas",
        "Kentucky",
        "Louisiana",
        "Maine",
        "Maryland",
        "Massachusetts",
        "Michigan",
        "Minnesota",
        "Mississippi",
        "Missouri",
        "Montana",
        "Nebraska",
        "Nevada",
        "New Hampshire",
        "New Jersey",
        "New Mexico",
        "New York",
        "North Carolina",
        "North Dakota",
        "Ohio",
        "Oklahoma",
        "Oregon",
        "Pennsylvania",
        "Rhode Island",
        "South Carolina",
        "South Dakota",
        "Tennessee",
        "Texas",
        "Utah",
        "Vermont",
        "Virginia",
        "Washington",
    ];
    let mut csv_43 = String::from("State,Q2_2026_kt\n");
    for (i, st) in states.iter().take(43).enumerate() {
        csv_43.push_str(&format!("{st},{}\n", 1000 + i * 50));
    }
    assert!(
        run_canary_predicate(
            "usgs.mis_conagg_xlsx",
            "usgs_t2_43_numeric_states",
            csv_43.as_bytes(),
            0
        )
        .is_ok()
    );

    // Valid OOXML XLSX containing 43 numeric states in sharedStrings + sheet1.xml
    let mut ss_xml = String::from(r#"<?xml version="1.0"?><sst>"#);
    let mut sheet_xml = String::from(r#"<?xml version="1.0"?><worksheet><sheetData>"#);
    for (i, st) in states.iter().take(43).enumerate() {
        ss_xml.push_str(&format!("<si><t>{st}</t></si>"));
        sheet_xml.push_str(&format!(
            r#"<row r="{}"><c r="A{}" t="s"><v>{}</v></c><c r="B{}"><v>{}</v></c></row>"#,
            i + 1,
            i + 1,
            i,
            i + 1,
            2500 + i * 10
        ));
    }
    ss_xml.push_str("</sst>");
    sheet_xml.push_str("</sheetData></worksheet>");
    let xlsx = make_zip(&[
        ("xl/workbook.xml", b"<workbook/>"),
        ("xl/sharedStrings.xml", ss_xml.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet_xml.as_bytes()),
    ]);
    assert!(
        run_canary_predicate(
            "usgs.mis_conagg_xlsx",
            "usgs_t2_43_numeric_states",
            &xlsx,
            0
        )
        .is_ok()
    );

    // 42 numeric states + 3 suppressed ("W") rows MUST fail (< 43 numeric states).
    let mut csv_42 = String::from("State,Q2_2026_kt\n");
    for (i, st) in states.iter().take(42).enumerate() {
        csv_42.push_str(&format!("{st},{}\n", 1000 + i * 50));
    }
    csv_42.push_str("Texas,W\nUtah,W\nVermont,--\n");
    let err = run_canary_predicate(
        "usgs.mis_conagg_xlsx",
        "usgs_t2_43_numeric_states",
        csv_42.as_bytes(),
        0,
    )
    .expect_err("42 numeric states must fail canary");
    assert_eq!(err.code(), "FQUARRY-REF-255");
    assert_eq!(err.exit_code, 5);
}

#[test]
fn test_canary_va_biff8_ole2_parse() {
    let valid_xls = make_minimal_biff8_xls(0x0600, true);
    assert!(run_canary_predicate("va.dmm", "va_biff8_ole2", &valid_xls, 0).is_ok());

    // Non-BIFF8 version (0x0500 = BIFF5) rejected
    let biff5 = make_minimal_biff8_xls(0x0500, true);
    assert!(run_canary_predicate("va.dmm", "va_biff8_ole2", &biff5, 0).is_err());

    // Missing EOF record rejected
    let no_eof = make_minimal_biff8_xls(0x0600, false);
    assert!(run_canary_predicate("va.dmm", "va_biff8_ole2", &no_eof, 0).is_err());

    // HTML soft error disguised as .xls rejected
    let html_err = b"<html><body>SERVER ERROR</body></html>";
    let err = run_canary_predicate("va.dmm", "va_biff8_ole2", html_err, 0)
        .expect_err("HTML must fail OLE2 canary");
    assert_eq!(err.code(), "FQUARRY-REF-255");
    assert_eq!(err.exit_code, 5);
}

#[test]
fn test_canary_eia_diesel_fresh_14d() {
    // Reference UTC: 2026-11-29 00:00:00Z = day ordinal 20786 => 20786 * 86400 = 1_795_910_400
    let ref_utc: i64 = 1_795_910_400; // 2026-11-29

    // 6 days old (2026-11-23) -> fresh (< 14 d)
    let fresh = b"EIA Weekly Retail Diesel Prices - Release Date: 2026-11-23 - $5.695/gal";
    assert!(run_canary_predicate("eia.diesel", "eia_diesel_fresh_14d", fresh, ref_utc).is_ok());

    // 13 days old (2026-11-16) -> still strictly < 14 d
    let edge_fresh = b"Release Date: Nov 16, 2026 - $5.650/gal";
    assert!(
        run_canary_predicate("eia.diesel", "eia_diesel_fresh_14d", edge_fresh, ref_utc).is_ok()
    );

    // Exactly 14 days old (2026-11-15) -> REJECTED (must be strictly < 14 d)
    let stale_14 = b"Release Date: 2026-11-15 - $5.600/gal";
    let err = run_canary_predicate("eia.diesel", "eia_diesel_fresh_14d", stale_14, ref_utc)
        .expect_err("14-day-old diesel must fail < 14 d freshness canary");
    assert_eq!(err.code(), "FQUARRY-REF-255");
    assert_eq!(err.exit_code, 5);

    // No parseable date -> REJECTED
    let no_date = b"EIA diesel page without release date";
    assert!(run_canary_predicate("eia.diesel", "eia_diesel_fresh_14d", no_date, ref_utc).is_err());
}

/// The labels and dates as the page printed them on 2026-12-15 (content `3beff2d78252…`). Until 2027 the latest date
/// anywhere counted, which is that of the next release. So the page was refused from Wednesday to Sunday.
#[test]
fn the_diesel_page_is_as_old_as_its_diesel_release() {
    let line = |label: &str, date: &str| {
        format!(
            r#"<span class="label">{label} Release Date:</span>
               <span class="date">{date}</span>"#
        )
    };
    let page = |gasoline: &str, diesel: &str| {
        let next = line("Next", "December 15, 2026");
        let (gasoline, diesel) = (line("Gasoline", gasoline), line("Diesel Fuel", diesel));
        format!("{gasoline}{next}{diesel}{next}<p>Electricity report, Dec 14, 2026</p>")
    };
    // 2026-12-08 is day 20,795 since 1970-01-01.
    let said = |page: &str, days_later: i64| {
        let now = (20_795 + days_later) * 86_400;
        run_canary_predicate("eia.diesel", "eia_diesel_fresh_14d", page.as_bytes(), now)
            .map_err(|error| error.message)
    };
    let both = page("December 8, 2026", "December 8, 2026");
    for days in 0..14 {
        let age = format!("eia_diesel_fresh:age_days={days}");
        assert_eq!(said(&both, days), Ok(age));
    }
    let stale = said(&both, 14).expect_err("two weeks without a release");
    assert!(stale.contains("age_days=14"), "{stale}");

    // New gasoline prices do not make old diesel prices fresh.
    let old = said(&page("December 8, 2026", "November 24, 2026"), 0).expect_err("old diesel");
    assert!(old.contains("age_days=14"), "{old}");
    for no_day in [
        line("Next", "December 15, 2026"),
        "<p>Diesel prices, December 8, 2026</p>".to_owned(),
    ] {
        let error = said(&no_day, 0).expect_err("no day of release");
        assert!(error.contains("no parseable release date"), "{error}");
    }
}

#[test]
fn test_canary_bls_ppi_discontinued_rejected() {
    let answer = |series: &str| {
        format!(
            r#"{{"status":"REQUEST_SUCCEEDED","Results":{{"series":[{{"seriesID":"{series}","data":[{{"year":"2026"}}]}}]}}}}"#
        )
    };
    for active in ["WPU1321", "PCU212312212312", "PCU212321212321"] {
        let payload = answer(active);
        let res = run_canary_predicate("bls.ppi", "bls_ppi_active_series", payload.as_bytes(), 0);
        assert!(res.is_ok(), "active PPI '{active}' must be accepted");
    }

    for bad_series in [
        "PCU21231-21231",
        "PCU212311212311",
        "PCU212313212313",
        "PCU212319212319",
        "WPU132101213",
    ] {
        let payload = answer(bad_series);
        let res = run_canary_predicate("bls.ppi", "bls_ppi_active_series", payload.as_bytes(), 0);
        assert!(
            res.is_err(),
            "discontinued PPI '{bad_series}' must be rejected"
        );
        let err = res.unwrap_err();
        assert_eq!(err.code(), "FQUARRY-REF-255");
        assert_eq!(err.exit_code, 5);
    }
}

/// Every canary the frozen roster names has a test: these here, or the one listed in `OWN_TEST`.
#[test]
fn every_canary_of_the_roster_accepts_a_good_body_and_refuses_broken_ones() {
    const OWN_TEST: [&str; 5] = [
        "msha_mine_id_latin1_pipe",
        "usgs_t2_43_numeric_states",
        "va_biff8_ole2",
        "eia_diesel_fresh_14d",
        "arcgis_json_no_status_404",
    ];
    let bls = |status: &str, series: &str| {
        format!(r#"{{"status":"{status}","Results":{{"series":[{series}]}}}}"#).into_bytes()
    };
    let wage = r#"{"seriesID":"OEUN000000021230053303204","data":[{"year":"2025","value":"1"}]}"#;
    let bls_good = vec![bls("REQUEST_SUCCEEDED", wage)];
    let bls_bad = vec![
        bls("REQUEST_NOT_PROCESSED", wage),
        bls("REQUEST_SUCCEEDED", ""),
        bls("REQUEST_SUCCEEDED", r#"{"seriesID":"X1","data":[]}"#),
        bls("REQUEST_SUCCEEDED", r#"{"seriesID":"X1"}"#),
        bls("REQUEST_SUCCEEDED", r#"{"data":[{"year":"2025"}]}"#),
        br#"{"Results":{"series":[]}}"#.to_vec(),
        b"<html>Access denied</html>".to_vec(),
    ];
    let book: (&str, &[u8]) = ("xl/workbook.xml", b"<workbook/>");
    let sheet: (&str, &[u8]) = ("xl/worksheets/sheet1.xml", b"<worksheet/>");
    let bodies = |texts: &[&str]| -> Vec<Vec<u8>> {
        texts.iter().map(|text| text.as_bytes().to_vec()).collect()
    };
    let error_pages = [
        "<title>404</title>",
        "<h1>Page Not Found</h1>",
        "<h2>SERVER ERROR</h2>",
        " \r\n\t",
    ];
    let cases = [
        (
            "html_nonempty_no_soft_error",
            bodies(&["<!doctype html><title>Production</title><p>1</p>"]),
            bodies(&error_pages),
        ),
        (
            "fhwa_html_no_server_error",
            bodies(&["<p>Producers</p>"]),
            bodies(&error_pages),
        ),
        (
            "text_nonempty",
            bodies(&["TABLE_NAME|COLUMN\n"]),
            bodies(&error_pages),
        ),
        (
            "csv_nonempty",
            bodies(&["a,b\n1,2\n"]),
            bodies(&["\n\n", "<html><body>Sign in</body></html>", "Server Error"]),
        ),
        (
            "json_nonempty_no_soft_error",
            bodies(&[r#"{"rows":[1]}"#, "[1]", r#"{"status":"ok","error":null}"#]),
            bodies(&[
                "",
                "<html>Sign in</html>",
                r#"{"rows":["#,
                r#"{"status":404}"#,
                r#"{"status":"404"}"#,
                r#"{"error":{"code":500}}"#,
            ]),
        ),
        (
            "pdf_magic_nonempty",
            bodies(&["%PDF-1.7\n1 0 obj"]),
            bodies(&["", "%PDF-1", " %PDF-1.7\n1 0 obj", "<html>%PDF-1.7</html>"]),
        ),
        (
            "xlsx_nonempty",
            vec![make_zip(&[book, sheet])],
            vec![
                make_zip(&[book]),
                make_zip(&[sheet]),
                b"PK\x03\x04 cut off".to_vec(),
                make_minimal_biff8_xls(0x0600, true),
            ],
        ),
        (
            "sec_edgar_valid",
            vec![
                br#"{"cik":"1"}"#.to_vec(),
                b"<html>Item 1304</html>".to_vec(),
                make_zip(&[("CIK1.json", b"{}")]),
            ],
            bodies(&[
                "<html>Your Request Originates from an Undeclared Automated Tool</html>",
                "<html>Request Rate Threshold Exceeded</html>",
                r#"{"error":"keywords must be submitted"}"#,
                r#"{"status":404}"#,
            ]),
        ),
        ("bls_series_with_data", bls_good.clone(), bls_bad.clone()),
        ("bls_ppi_active_series", bls_good, bls_bad),
    ];
    for (canary, good, bad) in &cases {
        for body in good {
            run_canary_predicate("fixture", canary, body, 0)
                .unwrap_or_else(|error| panic!("{canary} refused a good body: {error}"));
        }
        for body in bad {
            let Err(error) = run_canary_predicate("fixture", canary, body, 0) else {
                panic!("{canary} accepted {}", String::from_utf8_lossy(body));
            };
            assert_eq!((error.code(), error.exit_code), ("FQUARRY-REF-255", 5));
        }
    }

    let roster = repo_root().join("registries/m0_week1_mirror.toml");
    for entry in MirrorRoster::load_file(&roster).unwrap().roster.sources {
        let canary = entry.health_body_canary.as_str();
        assert!(
            OWN_TEST.contains(&canary) || cases.iter().any(|(name, ..)| *name == canary),
            "'{canary}' of source '{}' has no test",
            entry.source_id
        );
    }
}

#[test]
fn test_canary_fhwa_html_server_error_and_hifld_json_404_rejected() {
    let fhwa_soft = b"<!doctype html><html><head><title>FHWA</title></head><body><h2>SERVER ERROR</h2></body></html>";
    let err1 = run_canary_predicate(
        "fhwa.producers_soft_error",
        "fhwa_html_no_server_error",
        fhwa_soft,
        0,
    )
    .expect_err("FHWA SERVER ERROR HTML must be rejected");
    assert_eq!(err1.code(), "FQUARRY-REF-255");
    assert_eq!(err1.exit_code, 5);

    let hifld_soft = br#"{"status": 404, "message": "Dataset not found"}"#;
    let err2 = run_canary_predicate(
        "hifld.geoplatform_404",
        "arcgis_json_no_status_404",
        hifld_soft,
        0,
    )
    .expect_err("HIFLD JSON status:404 must be rejected");
    assert_eq!(err2.code(), "FQUARRY-REF-255");
    assert_eq!(err2.exit_code, 5);

    let arcgis_err = br#"{"error": {"code": 404, "message": "Service not found"}}"#;
    assert!(run_canary_predicate("dot.ntad", "arcgis_json_no_status_404", arcgis_err, 0).is_err());

    let valid_arcgis = br#"{"features": [{"attributes": {"OBJECTID": 1}}]}"#;
    assert!(run_canary_predicate("dot.ntad", "arcgis_json_no_status_404", valid_arcgis, 0).is_ok());
}

#[test]
fn an_answer_without_all_its_rows_is_not_captured() {
    let whole = br#"{"exceededTransferLimit": false, "features": [{"attributes": {"FID": 1}}]}"#;
    let cut = br#"{"exceededTransferLimit": true, "features": [{"attributes": {"FID": 1}}]}"#;
    let odd = br#"{"exceededTransferLimit": "true", "features": [{"attributes": {"FID": 1}}]}"#;
    let empty = br#"{"features": []}"#;
    let list = br#"[{"registration": "AP0000001"}]"#;
    for predicate in ["arcgis_json_no_status_404", "json_nonempty_no_soft_error"] {
        let ask = |answer: &[u8]| run_canary_predicate("nc.deq_dot", predicate, answer, 0);
        assert!(ask(whole).is_ok() && ask(list).is_ok());
        for (answer, why) in [
            (&cut[..], "exceededTransferLimit"),
            (odd, "exceededTransferLimit"),
            (empty, "no rows"),
            (b"[]", "no rows"),
        ] {
            let error = ask(answer).expect_err(why);
            assert_eq!((error.code(), error.exit_code), ("FQUARRY-REF-255", 5));
            assert!(error.message.contains(why), "{error}");
        }
    }

    // A portal cuts at `$limit` without a word.
    let two = br#"[{"registration": "AP0000001"}, {"registration": "AP0000002"}]"#;
    let ask = |query: &str, answer: &[u8]| {
        let url = format!("https://data.example.gov/resource/9ixa-7k3m.json{query}");
        let mut entry = base_entry("tceq.apo", &url, "https://data.example.gov/terms");
        entry.dialect_id = "tceq_apo_json_v1".into();
        entry.health_body_canary = "json_nonempty_no_soft_error".into();
        evaluate_canary_and_schema(&entry, answer, 0)
    };
    assert!(ask("?$select=registration&$limit=3", two).is_ok());
    assert!(ask("", two).is_ok(), "no limit was asked for");
    for (query, answer) in [
        ("?$select=registration&$limit=2", &two[..]),
        ("?$limit=1&$select=registration", two),
        ("?$select=registration&$limit=many", two),
        ("?$select=registration&$limit=3", br#"{"rows": 2}"#),
    ] {
        let error = ask(query, answer).expect_err(query);
        assert_eq!((error.code(), error.exit_code), ("FQUARRY-REF-255", 5));
        assert!(error.message.contains("$limit"), "{error}");
    }
}

#[test]
fn test_terms_captured_strictly_before_payload_loopback() {
    let mut routes = BTreeMap::new();
    routes.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Public domain 17 U.S.C. 105 terms snapshot".to_vec(),
        },
    );
    routes.insert(
        "/data".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"MINE_ID|NAME\n0100001|Limestone Pit\n".to_vec(),
        },
    );
    let server = LoopbackServer::start(routes);
    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (principal, config) = mirror_principal();

    let mut entry = base_entry("msha.mines", &server.url("/data"), &server.url("/terms"));
    entry.health_body_canary = "msha_mine_id_latin1_pipe".to_string();
    entry.dialect_id = "msha_pipe_zip_v1".to_string();

    // 1. With require_preexisting_terms=true and no terms yet, payload is NOT fetched -> TermsUnverified.
    let opts_strict = FetchOptions {
        require_preexisting_terms: true,
        ..FetchOptions::default()
    };
    let res_unverified = fetch_source(&entry, &cas, &principal, &config, &opts_strict)
        .expect("fetch_source returns receipt on TermsUnverified");
    assert!(matches!(
        res_unverified.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::TermsUnverified
        }
    ));
    assert!(
        server.recorded_requests().is_empty(),
        "payload URL must not be requested before terms"
    );

    // 2. With automatic terms-before-payload ordering, /terms is requested strictly before /data.
    let res_ok = fetch_source(&entry, &cas, &principal, &config, &FetchOptions::default())
        .expect("fetch_source succeeds after terms");
    assert!(res_ok.refusal.is_none());
    let snap = res_ok.receipt.admitted_snapshot().expect("Live snapshot");
    assert_eq!(
        snap.terms_sha256,
        *Digest::sha256(b"Public domain 17 U.S.C. 105 terms snapshot").as_bytes()
    );
    let reqs = server.recorded_requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].0, "/terms");
    assert_eq!(reqs[1].0, "/data");
}

#[test]
fn terms_follow_the_frozen_source_and_url_across_captures() {
    let ok = |bytes: &[u8]| MockRoute::Ok {
        content_type: "text/plain",
        body: bytes.to_vec(),
    };
    let server = LoopbackServer::start(BTreeMap::from([
        ("/old-terms".into(), ok(b"edition 1")),
        ("/new-terms".into(), ok(b"edition 2")),
        ("/data".into(), ok(b"aggregate readings")),
    ]));
    let tmp = TempDir::new().unwrap();
    let cas = MirrorCas::new(tmp.path());
    let (principal, config) = mirror_principal();
    let mut entry = base_entry("source", &server.url("/data"), &server.url("/old-terms"));
    let fetch = |e: &RosterEntry, strict| {
        fetch_source(
            e,
            &cas,
            &principal,
            &config,
            &FetchOptions {
                require_preexisting_terms: strict,
                ..FetchOptions::default()
            },
        )
    };
    let first = fetch(&entry, false).unwrap();
    let old_digest = first.receipt.admitted_snapshot().unwrap().terms_sha256;
    entry.terms_url = server.url("/new-terms");
    let roster = MirrorRoster {
        schema_version: FMT_DATASRC_1.into(),
        roster_id: "terms-test".into(),
        milestone: "M0".into(),
        frozen_at_utc: "2026-11-29T00:00:00Z".into(),
        catalog_verified_date: "2026-11-28".into(),
        revision: None,
        sources: vec![entry.clone()],
    };
    let frozen =
        MirrorRoster::from_toml_bytes(roster.to_toml_string().unwrap().as_bytes()).unwrap();
    let audit = || run_producer_audit(&frozen, &cas, frozen.raw_digest);
    assert_eq!(audit().usable_vintage_numerator, 0);
    assert_eq!(audit().verdict, ProducerAuditVerdict::Fail);

    let refused = fetch(&entry, true).unwrap();
    assert!(matches!(
        refused.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::TermsUnverified
        }
    ));
    assert_eq!(server.recorded_requests().len(), 2);
    let mut fresh = fetch(&entry, false).unwrap().receipt;
    assert_eq!(
        fresh.admitted_snapshot().unwrap().terms_sha256,
        Digest::sha256(b"edition 2").0
    );
    let paths: Vec<_> = server
        .recorded_requests()
        .into_iter()
        .map(|r| r.0)
        .collect();
    assert_eq!(paths, ["/old-terms", "/data", "/new-terms", "/data"]);
    assert_eq!(audit().verdict, ProducerAuditVerdict::PassSelfVerified);

    // Both editions still have valid CAS payloads. Only the newly bound digest is admissible.
    let MirrorOutcome::Live(snap) = &mut fresh.outcome else {
        panic!("expected live source")
    };
    snap.terms_sha256 = old_digest;
    cas.save_mirror_receipt(&fresh, &principal, &config)
        .unwrap();
    assert_eq!(audit().verdict, ProducerAuditVerdict::Fail);
    let mut wrong = cas.load_verified_terms_receipt("source").unwrap().unwrap();
    wrong.source_id = "unrelated".into();
    fs::write(
        cas.terms_receipt_path("source"),
        serde_json::to_vec(&wrong).unwrap(),
    )
    .unwrap();
    assert_eq!(
        fetch(&entry, false).unwrap_err().kind,
        Some(RefusalCode::CasIntegrityFailed)
    );
    assert_eq!(server.recorded_requests().len(), 4);
}

/// The list page of USGS got no answer, or a 504 of its gateway, in 5 of the 9 full runs of December 2026.
#[test]
fn an_unanswered_request_is_sent_once_more_and_no_other_is() {
    use MirrorFailure::{Blocked, NotFound, OtherStatus, Timeout};
    let status = |code| MockRoute::Status(code, b"no".to_vec());
    let then_ok = |first| {
        let then = MockRoute::Ok {
            content_type: "text/plain",
            body: b"fixture".to_vec(),
        };
        MockRoute::FirstThen(Box::new(first), Box::new(then))
    };
    // Path, route, the failure that the receipt names, and the number of requests.
    let cases = [
        ("/silent", then_ok(MockRoute::NeverRespond), None, 2),
        ("/dropped", then_ok(MockRoute::Reset), None, 2),
        ("/502", then_ok(status(502)), None, 2),
        ("/504", then_ok(status(504)), None, 2),
        ("/still-504", status(504), Some(OtherStatus(504)), 2),
        ("/still-dropped", MockRoute::Reset, Some(Timeout), 2),
        ("/403", then_ok(status(403)), Some(Blocked), 1),
        ("/404", then_ok(status(404)), Some(NotFound), 1),
        ("/429", then_ok(status(429)), Some(OtherStatus(429)), 1),
        ("/503", then_ok(status(503)), Some(OtherStatus(503)), 1),
        // A permit of the SEC budget covers one request.
        ("/sec-504", then_ok(status(504)), Some(OtherStatus(504)), 1),
    ];
    let mut routes = BTreeMap::from([("/terms".to_owned(), then_ok(status(504)))]);
    routes.extend(
        cases
            .iter()
            .map(|(path, route, ..)| ((*path).to_owned(), route.clone())),
    );
    let server = LoopbackServer::start(routes);
    let requests = |wanted: &str| {
        let sent = server.recorded_requests();
        sent.iter().filter(|(path, _)| path == wanted).count()
    };
    let tmp = TempDir::new().unwrap();
    let cas = MirrorCas::new(tmp.path());
    let (principal, mut config) = mirror_principal();
    config.sec_user_agent = Some("loopback fixture".into());
    config.timeout_ms = Some(2_000);
    for (path, _, failure, sent) in &cases {
        let mut entry = base_entry(&path[1..], &server.url(path), &server.url("/terms"));
        if path.starts_with("/sec") {
            entry.priority_group = "sec.edgar_agg".into();
        }
        let options = FetchOptions::default();
        let fetched = fetch_source(&entry, &cas, &principal, &config, &options).unwrap();
        let outcome = fetched.receipt.outcome;
        match failure {
            None => assert!(
                matches!(outcome, MirrorOutcome::Live(_)),
                "{path}: {outcome:?}"
            ),
            Some(reason) => {
                let reason = *reason;
                assert_eq!(outcome, MirrorOutcome::Unavailable { reason }, "{path}");
            }
        }
        assert_eq!(requests(path), *sent, "{path}");
    }
    // The terms of the first source needed a second request as well.
    assert_eq!(requests("/terms"), cases.len() + 1);
}

#[test]
fn archive_substitution_needs_a_failed_original_and_exact_capture_routes() {
    let ok = |bytes: &[u8]| MockRoute::Ok {
        content_type: "text/plain",
        body: bytes.to_vec(),
    };
    let server = LoopbackServer::start(BTreeMap::from([
        ("/terms".into(), ok(b"fixture terms")),
        ("/original".into(), ok(b"restored original")),
        ("/archive".into(), ok(b"frozen archived version")),
        ("/gone".into(), MockRoute::Status(404, vec![])),
    ]));
    let tmp = TempDir::new().unwrap();
    let cas = MirrorCas::new(tmp.path());
    let (principal, mut config) = mirror_principal();
    config.sec_user_agent = Some("loopback fixture".into());
    let mut entry = base_entry("archive", &server.url("/archive"), &server.url("/terms"));
    entry.expected_status = EndpointStatus::ArchivedSubstitute;
    entry.priority_group = "sec.edgar_agg".into();
    entry.archive_for_url = Some(server.url("/original"));
    entry.snapshot_lane = Some(SnapshotLane::RlAgg01);
    let fetch =
        |e: &RosterEntry| fetch_source(e, &cas, &principal, &config, &FetchOptions::default());
    let recovered = fetch(&entry).unwrap();
    assert!(matches!(
        recovered.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::OriginalAvailable
        }
    ));
    assert_eq!(recovered.receipt.http_status, Some(200));
    assert_eq!(recovered.receipt.requested_url, server.url("/original"));
    assert!(recovered.lane_snapshot.is_none());
    let paths: Vec<_> = server
        .recorded_requests()
        .into_iter()
        .map(|r| r.0)
        .collect();
    assert_eq!(paths, ["/terms", "/original"]);
    let limiter = SharedSecRateLimiter::new(cas.state_dir()).unwrap();
    assert_eq!(limiter.inspect_state().unwrap().total_grants, 2);
    let addresses = [
        (MirrorFailure::OriginalAvailable, "/original"),
        (MirrorFailure::NotFound, "/archive"),
        (MirrorFailure::TermsUnverified, "/archive"),
    ];
    for (reason, path) in addresses {
        assert_eq!(entry.address_of_failed_attempt(reason), server.url(path));
    }

    entry.archive_for_url = Some(server.url("/gone"));
    let admitted = fetch(&entry).unwrap().receipt;
    assert!(matches!(
        admitted.outcome,
        MirrorOutcome::ArchivedSubstitute {
            original_failure: MirrorFailure::NotFound,
            ..
        }
    ));
    assert_eq!(limiter.inspect_state().unwrap().total_grants, 4);
    let roster = MirrorRoster {
        schema_version: FMT_DATASRC_1.into(),
        roster_id: "archive-fixture".into(),
        milestone: "M0".into(),
        frozen_at_utc: "2026-11-29T00:00:00Z".into(),
        catalog_verified_date: "2026-11-28".into(),
        revision: None,
        sources: vec![entry],
    };
    let frozen =
        MirrorRoster::from_toml_bytes(roster.to_toml_string().unwrap().as_bytes()).unwrap();
    let audit = || run_producer_audit(&frozen, &cas, frozen.raw_digest);
    assert_eq!(audit().verdict, ProducerAuditVerdict::PassSelfVerified);
    let mut wrong_original = admitted.clone();
    wrong_original.requested_url = server.url("/elsewhere");
    let mut wrong_archive = admitted.clone();
    if let MirrorOutcome::ArchivedSubstitute { archive, .. } = &mut wrong_archive.outcome {
        archive.retrieved_url = server.url("/elsewhere");
    }
    let mut legacy = admitted;
    if let MirrorOutcome::ArchivedSubstitute {
        original_failure, ..
    } = &mut legacy.outcome
    {
        *original_failure = MirrorFailure::OtherStatus(200);
    }
    for receipt in [wrong_original, wrong_archive, legacy] {
        cas.save_mirror_receipt(&receipt, &principal, &config)
            .unwrap();
        let report = audit();
        assert_eq!(report.verdict, ProducerAuditVerdict::Fail);
        assert_eq!(report.usable_vintage_numerator, 0);
    }
}

#[test]
fn test_four_gate_data_02_outcomes_loopback() {
    let mut routes = BTreeMap::new();
    routes.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Terms OK".to_vec(),
        },
    );
    routes.insert(
        "/live".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"MINE_ID|NAME\n100|Quarry A\n".to_vec(),
        },
    );
    routes.insert(
        "/orig-404".to_string(),
        MockRoute::Status(404, b"Gone".to_vec()),
    );
    routes.insert(
        "/archive-ok".to_string(),
        MockRoute::Ok {
            content_type: "text/html",
            body: b"<html><body>PEDP 2024 Archived EJScreen Mirror</body></html>".to_vec(),
        },
    );
    routes.insert("/timeout".to_string(), MockRoute::NeverRespond);
    routes.insert(
        "/fhwa-soft-200".to_string(),
        MockRoute::Ok {
            content_type: "text/html",
            body: b"<html><body>SERVER ERROR</body></html>".to_vec(),
        },
    );
    routes.insert(
        "/hifld-soft-200".to_string(),
        MockRoute::Ok {
            content_type: "application/json",
            body: br#"{"status": 404, "error": "missing"}"#.to_vec(),
        },
    );
    routes.insert(
        "/blocked-403".to_string(),
        MockRoute::Status(403, b"Denied".to_vec()),
    );
    routes.insert(
        "/too-large".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: vec![b'A'; 4096],
        },
    );

    let server = LoopbackServer::start(routes);
    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (principal, config) = mirror_principal();
    let mut config_timeout = config.clone();
    config_timeout.timeout_ms = Some(100);

    // 1. Live feed
    let mut e_live = base_entry("msha.live", &server.url("/live"), &server.url("/terms"));
    e_live.health_body_canary = "msha_mine_id_latin1_pipe".to_string();
    let r_live =
        fetch_source(&e_live, &cas, &principal, &config, &FetchOptions::default()).unwrap();
    assert!(r_live.refusal.is_none());
    assert!(matches!(r_live.receipt.outcome, MirrorOutcome::Live(_)));

    // 2. Checked archive substitute
    let mut e_arch = base_entry(
        "epa.ejscreen_pedp",
        &server.url("/archive-ok"),
        &server.url("/terms"),
    );
    e_arch.expected_status = EndpointStatus::ArchivedSubstitute;
    e_arch.archive_for_url = Some(server.url("/orig-404"));
    e_arch.health_body_canary = "html_nonempty_no_soft_error".to_string();
    let r_arch =
        fetch_source(&e_arch, &cas, &principal, &config, &FetchOptions::default()).unwrap();
    assert!(r_arch.refusal.is_none());
    assert!(matches!(
        r_arch.receipt.outcome,
        MirrorOutcome::ArchivedSubstitute {
            original_failure: MirrorFailure::NotFound,
            ..
        }
    ));

    // 3. No-response timeout -> Unavailable(Timeout), FQUARRY-REF-255 exit 5
    let e_timeout = base_entry(
        "slow.timeout",
        &server.url("/timeout"),
        &server.url("/terms"),
    );
    let _ = capture_terms(&e_timeout, &cas, &principal, &config, 1_000, None).unwrap();
    let r_to = fetch_source(
        &e_timeout,
        &cas,
        &principal,
        &config_timeout,
        &FetchOptions::default(),
    )
    .unwrap();
    assert!(matches!(
        r_to.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::Timeout
        }
    ));
    assert!(r_to.receipt.admitted_snapshot().is_none());
    assert_eq!(r_to.refusal.as_ref().unwrap().code(), "FQUARRY-REF-255");
    assert_eq!(r_to.refusal.as_ref().unwrap().exit_code, 5);

    // 4a. HTTP 200 soft failure: FHWA SERVER ERROR HTML
    let mut e_fhwa = base_entry(
        "fhwa.soft",
        &server.url("/fhwa-soft-200"),
        &server.url("/terms"),
    );
    e_fhwa.health_body_canary = "fhwa_html_no_server_error".to_string();
    let r_fhwa =
        fetch_source(&e_fhwa, &cas, &principal, &config, &FetchOptions::default()).unwrap();
    assert!(matches!(
        r_fhwa.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::SoftError
        }
    ));
    assert_eq!(r_fhwa.refusal.as_ref().unwrap().code(), "FQUARRY-REF-255");

    // 4b. HTTP 200 soft failure: HIFLD JSON "status":404
    let mut e_hifld = base_entry(
        "hifld.soft",
        &server.url("/hifld-soft-200"),
        &server.url("/terms"),
    );
    e_hifld.health_body_canary = "arcgis_json_no_status_404".to_string();
    let r_hifld = fetch_source(
        &e_hifld,
        &cas,
        &principal,
        &config,
        &FetchOptions::default(),
    )
    .unwrap();
    assert!(matches!(
        r_hifld.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::SoftError
        }
    ));
    assert_eq!(r_hifld.refusal.as_ref().unwrap().code(), "FQUARRY-REF-255");

    // 5. 403 Blocked and TooLarge
    let e_403 = base_entry(
        "blocked.403",
        &server.url("/blocked-403"),
        &server.url("/terms"),
    );
    let r_403 = fetch_source(&e_403, &cas, &principal, &config, &FetchOptions::default()).unwrap();
    assert!(matches!(
        r_403.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::Blocked
        }
    ));

    let e_big = base_entry("big.file", &server.url("/too-large"), &server.url("/terms"));
    let opts_small_cap = FetchOptions {
        max_fetch_bytes: 1024,
        ..FetchOptions::default()
    };
    let r_big = fetch_source(&e_big, &cas, &principal, &config, &opts_small_cap).unwrap();
    assert!(matches!(
        r_big.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::TooLarge
        }
    ));
}

#[test]
fn test_custody_agent_principal_refused_and_cas_write_verify_tamper() {
    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (mirror_user, config) = mirror_principal();

    // Agent principal denied writing to mirror/ -> FQUARRY-REF-301 (exit 7)
    let agent = ExecutionPrincipal::Agent {
        reason: "FQUARRY_PRINCIPAL=agent".to_string(),
    };
    let err_agent = cas
        .put_bytes_verified(b"hello", &agent, &config)
        .expect_err("agent write to mirror/ must fail");
    assert_eq!(err_agent.code(), "FQUARRY-REF-301");
    assert_eq!(err_agent.exit_code, 7);

    // Mismatched OS user denied -> FQUARRY-REF-301 (exit 7)
    let wrong_user = ExecutionPrincipal::OsUser {
        username: "developer_user".to_string(),
    };
    let err_wrong = enforce_mirror_custody(&wrong_user, &config, None)
        .expect_err("non-mirror OS user must fail");
    assert_eq!(err_wrong.code(), "FQUARRY-REF-301");
    assert_eq!(err_wrong.exit_code, 7);

    // Missing owner mirror_user config fails closed -> FQUARRY-REF-301 (exit 7)
    let empty_cfg = MirrorConfig::default();
    let err_empty = enforce_mirror_custody(&mirror_user, &empty_cfg, None)
        .expect_err("unconfigured mirror_user must fail closed");
    assert_eq!(err_empty.code(), "FQUARRY-REF-301");
    assert_eq!(err_empty.exit_code, 7);

    // Loopback test mode refuses non-loopback URLs -> FQUARRY-REF-301 (exit 7)
    let err_ext = enforce_mirror_custody(&mirror_user, &config, Some("https://www.sec.gov/"))
        .expect_err("loopback_test_mode must block external URLs");
    assert_eq!(err_ext.code(), "FQUARRY-REF-301");
    assert_eq!(err_ext.exit_code, 7);

    // Authorized mirror user writes & verifies CAS blob
    let (digest, cas_uri) = cas
        .put_bytes_verified(b"verified raw bytes", &mirror_user, &config)
        .expect("authorized mirror CAS write");
    assert_eq!(
        cas.read_verified(&cas_uri, &digest)
            .expect("read back clean"),
        b"verified raw bytes"
    );

    // Missing CAS blob refuses FQUARRY-REF-267 (exit 8)
    let missing_digest = Digest::sha256(b"never stored");
    let missing_uri = MirrorCas::uri_for_digest(&missing_digest);
    let err_missing = cas
        .read_verified(&missing_uri, &missing_digest)
        .expect_err("missing CAS blob must fail");
    assert_eq!(err_missing.code(), "FQUARRY-REF-267");
    assert_eq!(err_missing.exit_code, 8);

    // 1-byte tamper refuses FQUARRY-REF-267 (exit 8)
    let (blob_path, _) = cas.path_for_uri(&cas_uri).expect("path");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&blob_path, fs::Permissions::from_mode(0o640)).expect("chmod");
    }
    let mut tampered = fs::read(&blob_path).expect("read blob");
    tampered[0] ^= 0xFF;
    fs::write(&blob_path, &tampered).expect("write tampered");

    let err_tamper = cas
        .read_verified(&cas_uri, &digest)
        .expect_err("1-byte tampered blob must fail");
    assert_eq!(err_tamper.code(), "FQUARRY-REF-267");
    assert_eq!(err_tamper.exit_code, 8);
}

#[test]
fn test_is_loopback_url_rejects_authority_spoofing_and_https() {
    // Planted negatives required to close loopback_test_mode custody holes (ADR-DATA-02).
    for rejected in [
        "http://127.0.0.1:1@evil.example/",
        "http://127.0.0.1:80@evil.example/x",
        "http://127.0.0.1.evil.example/",
        "http://[::1]@evil.example",
        "https://127.0.0.1/",
        "https://127.0.0.1:8080/path",
        "http://127.0.0.1\\evil.example/",
        "http://127.0.0.1:/path",
        "http://127.0.0.1:99999/path",
        "http://[::1]:bad/path",
        "http://localhost:8080/path",
        " http://127.0.0.1:8080/path",
    ] {
        assert!(
            !is_loopback_url(rejected),
            "is_loopback_url must reject spoofed/non-loopback URL '{rejected}'"
        );
    }

    for accepted in [
        "http://127.0.0.1/",
        "http://127.0.0.1",
        "http://127.0.0.1:8080/terms",
        "http://127.0.0.1:12345/data?k=v",
        "http://[::1]/",
        "http://[::1]:8080/terms",
    ] {
        assert!(
            is_loopback_url(accepted),
            "is_loopback_url should accept strict loopback URL '{accepted}'"
        );
    }

    // Confirm enforce_mirror_custody rejects userinfo-spoofed URL under loopback_test_mode.
    let (principal, config) = mirror_principal();
    let err = enforce_mirror_custody(
        &principal,
        &config,
        Some("http://127.0.0.1:1@evil.example/"),
    )
    .expect_err("enforce_mirror_custody must refuse userinfo-spoofed external host");
    assert_eq!(err.code(), "FQUARRY-REF-301");
    assert_eq!(err.exit_code, 7);
}

#[test]
fn test_fetch_refuses_302_redirect_without_second_request() {
    let mut routes = BTreeMap::new();
    routes.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Terms".to_vec(),
        },
    );
    routes.insert(
        "/redirect-external".to_string(),
        MockRoute::Redirect(302, "https://evil.example/exfiltrate".to_string()),
    );
    routes.insert(
        "/never-hit".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"MUST NOT BE FETCHED".to_vec(),
        },
    );

    let server = LoopbackServer::start(routes);
    // Also spin a second loopback server redirecting to the first server's `/never-hit`
    // so we prove zero second HTTP request is issued even on a reachable target.
    let mut routes2 = BTreeMap::new();
    routes2.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Terms".to_vec(),
        },
    );
    routes2.insert(
        "/redirect-to-other".to_string(),
        MockRoute::Redirect(302, server.url("/never-hit")),
    );
    let server2 = LoopbackServer::start(routes2);

    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (principal, config) = mirror_principal();

    // Case 1: 302 redirecting to external host https://evil.example/exfiltrate.
    let entry_ext = base_entry(
        "redir.ext",
        &server.url("/redirect-external"),
        &server.url("/terms"),
    );
    let res_ext = fetch_source(
        &entry_ext,
        &cas,
        &principal,
        &config,
        &FetchOptions::default(),
    )
    .expect("302 must return typed Unavailable receipt");
    assert_eq!(
        res_ext.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::OtherStatus(302)
        }
    );
    assert_eq!(res_ext.receipt.http_status, Some(302));
    assert_eq!(res_ext.refusal.as_ref().unwrap().code(), "FQUARRY-REF-255");
    assert_eq!(res_ext.refusal.as_ref().unwrap().exit_code, 5);

    // Case 2: 302 redirecting to a live loopback target `/never-hit` on `server` — must NOT follow.
    let entry_hop = base_entry(
        "redir.hop",
        &server2.url("/redirect-to-other"),
        &server2.url("/terms"),
    );
    let res_hop = fetch_source(
        &entry_hop,
        &cas,
        &principal,
        &config,
        &FetchOptions::default(),
    )
    .expect("302 hop must return typed Unavailable receipt");
    assert_eq!(
        res_hop.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::OtherStatus(302)
        }
    );
    assert!(
        !server
            .recorded_requests()
            .iter()
            .any(|(p, _)| p == "/never-hit"),
        "302 redirect must NEVER issue a second HTTP request"
    );
    assert_eq!(
        server2.recorded_requests().len(),
        2,
        "only /terms and /redirect-to-other may be requested"
    );
}

#[test]
fn test_no_silent_standin_refuses_ref_259() {
    assert!(
        enforce_no_silent_stand_in("msha.mines", ArtifactOriginKind::RealPublic, false).is_ok()
    );

    for (origin, synthetic) in [
        (ArtifactOriginKind::Synthetic, true),
        (ArtifactOriginKind::Synthetic, false),
        (ArtifactOriginKind::RealEntityAnalog, false),
        (ArtifactOriginKind::OracleTransferred, false),
        (ArtifactOriginKind::RealPublic, true),
    ] {
        let err = enforce_no_silent_stand_in("msha.mines", origin, synthetic)
            .expect_err("non-real stand-in must be refused");
        assert_eq!(err.code(), "FQUARRY-REF-259");
        assert_eq!(err.exit_code, 8);
    }
}

#[test]
fn test_sec_rate_limiter_four_workers_restart_and_missing_user_agent() {
    let mut routes = BTreeMap::new();
    routes.insert(
        "/sec-terms".to_string(),
        MockRoute::Ok {
            content_type: "text/html",
            body: b"<html>SEC EDGAR API Terms</html>".to_vec(),
        },
    );
    routes.insert(
        "/sec-data".to_string(),
        MockRoute::Ok {
            content_type: "application/json",
            body: br#"{"facts": {"ok": true}}"#.to_vec(),
        },
    );
    let server = LoopbackServer::start(routes);
    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (principal, config_no_ua) = mirror_principal();

    // Missing SEC User-Agent sends ZERO SEC requests and refuses FQUARRY-REF-255 (exit 5).
    let mut sec_entry = base_entry(
        "sec.edgar",
        &server.url("/sec-data"),
        &server.url("/sec-terms"),
    );
    sec_entry.priority_group = "sec.edgar_agg".to_string();
    sec_entry.licence = LicenceTier::T3IsolatedOrFactsOnly {
        boundary: IsolationBoundary::FactsOnlyNoRawExport,
        max_verbatim_bytes: 256,
    };
    sec_entry.health_body_canary = "sec_edgar_valid".to_string();

    let err_no_ua = fetch_source(
        &sec_entry,
        &cas,
        &principal,
        &config_no_ua,
        &FetchOptions::default(),
    )
    .expect_err("missing SEC User-Agent must refuse");
    assert_eq!(err_no_ua.code(), "FQUARRY-REF-255");
    assert_eq!(err_no_ua.exit_code, 5);
    assert!(
        server.recorded_requests().is_empty(),
        "missing SEC User-Agent must send ZERO network requests"
    );

    // With configured placeholder client name (no personal name/email), request sends exact header.
    let mut config_with_ua = config_no_ua.clone();
    config_with_ua.sec_user_agent = Some("fquarry-loopback-fixture-client/0.1".to_string());
    let ok_res = fetch_source(
        &sec_entry,
        &cas,
        &principal,
        &config_with_ua,
        &FetchOptions::default(),
    )
    .expect("SEC fetch with configured UA");
    assert!(ok_res.refusal.is_none());
    let reqs = server.recorded_requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(
        reqs[1].1.as_deref(),
        Some("fquarry-loopback-fixture-client/0.1")
    );

    // Four concurrent workers + simulated process restart sharing one durable token bucket.
    let state_dir = tmp.path().join("sec_shared_state");
    // Phase 1: 4 concurrent workers issue 3 requests each = 12 requests (forces window rollover).
    let mut phase1_ts = Vec::new();
    let mut handles = Vec::new();
    for _ in 0..4 {
        let dir = state_dir.clone();
        handles.push(thread::spawn(move || {
            let limiter = SharedSecRateLimiter::with_params(&dir, 10, 200).expect("limiter");
            let mut local = Vec::new();
            for _ in 0..3 {
                let p = limiter.acquire_blocking(5_000).expect("acquire phase 1");
                local.push(p.granted_at_ms);
            }
            local
        }));
    }
    for h in handles {
        phase1_ts.extend(h.join().expect("join phase 1"));
    }

    // Phase 2: simulate process restart (brand-new SharedSecRateLimiter instances reading durable disk state).
    let mut phase2_ts = Vec::new();
    let mut handles2 = Vec::new();
    for _ in 0..4 {
        let dir = state_dir.clone();
        handles2.push(thread::spawn(move || {
            let limiter =
                SharedSecRateLimiter::with_params(&dir, 10, 200).expect("restarted limiter");
            let mut local = Vec::new();
            for _ in 0..2 {
                let p = limiter.acquire_blocking(5_000).expect("acquire phase 2");
                local.push(p.granted_at_ms);
            }
            local
        }));
    }
    for h in handles2 {
        phase2_ts.extend(h.join().expect("join phase 2"));
    }

    let mut all_ts = phase1_ts;
    all_ts.extend(phase2_ts);
    assert_eq!(all_ts.len(), 20);
    let peak = max_requests_in_any_window(&all_ts, 200);
    assert!(
        peak <= 10,
        "shared SEC bucket exceeded 10 requests in window across 4 workers + restart: peak={peak}"
    );

    // Verify bulk-first ordering places companyfacts/submissions ahead of targeted EFTS pulls.
    let frozen = MirrorRoster::load_file(&repo_root().join("registries/m0_week1_mirror.toml"))
        .expect("load frozen roster");
    let ordered = order_sec_sources_bulk_first(&frozen.roster.sources);
    let ids: Vec<&str> = ordered.iter().map(|e| e.source_id.as_str()).collect();
    let cf_pos = ids
        .iter()
        .position(|&id| id == "sec.edgar.companyfacts")
        .unwrap();
    let sub_pos = ids
        .iter()
        .position(|&id| id == "sec.edgar.submissions")
        .unwrap();
    let efts_pos = ids.iter().position(|&id| id == "sec.edgar.efts").unwrap();
    assert!(
        cf_pos < efts_pos && sub_pos < efts_pos,
        "bulk SEC archives must precede targeted pulls"
    );
}

#[test]
fn test_snapshot_lanes_rl_agg_01_to_05_and_no_host_clock_bound() {
    let mut routes = BTreeMap::new();
    routes.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Terms".to_vec(),
        },
    );
    routes.insert(
        "/terms-v2".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Revised terms".to_vec(),
        },
    );
    routes.insert(
        "/lane-v1".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Vintage 1 release data".to_vec(),
        },
    );
    routes.insert(
        "/lane-v2".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Vintage 2 revised release data".to_vec(),
        },
    );
    let server = LoopbackServer::start(routes);
    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (principal, config) = mirror_principal();

    let all_lanes = [
        SnapshotLane::RlAgg01,
        SnapshotLane::RlAgg02,
        SnapshotLane::RlAgg03,
        SnapshotLane::RlAgg04,
        SnapshotLane::RlAgg05,
    ];

    let mut initial_capture = None;
    for lane in all_lanes {
        let src_id = format!("lane.test.{}", lane.as_str());
        let entry = base_entry(&src_id, &server.url("/lane-v1"), &server.url("/terms"));
        let opts = FetchOptions {
            snapshot_lane: Some(lane),
            validity: Some(HalfOpenInterval::new(1_760_000_000, 1_767_000_000).unwrap()),
            // Default AvailabilityBound MUST remain UnknownRetrospectiveOnly (never host clock).
            availability_bound: AvailabilityBound::UnknownRetrospectiveOnly,
            vintage_tag: Some("2026Q2-initial".to_string()),
            ..FetchOptions::default()
        };
        let res = fetch_source(&entry, &cas, &principal, &config, &opts).unwrap();
        let snap = res.lane_snapshot.expect("lane snapshot recorded");
        assert_eq!(snap.lane, lane);
        assert_eq!(snap.revision_seq, 1);
        assert_eq!(
            snap.first_available,
            AvailabilityBound::UnknownRetrospectiveOnly
        );
        if lane == SnapshotLane::RlAgg02 {
            initial_capture = Some((snap, res.lane_snapshot_digest.unwrap()));
        }
    }

    // Second revision on RL-AGG-02 with explicit independent witness appends rev 2 without overwriting rev 1.
    let entry_v2 = base_entry(
        "lane.test.RL-AGG-02",
        &server.url("/lane-v2"),
        &server.url("/terms-v2"),
    );
    let opts_v2 = FetchOptions {
        snapshot_lane: Some(SnapshotLane::RlAgg02),
        validity: Some(HalfOpenInterval::new(1_760_000_000, 1_767_000_000).unwrap()),
        availability_bound: AvailabilityBound::witnessed(
            1_767_100_000,
            1_767_100_300,
            "witness-ext-01",
        )
        .unwrap(),
        vintage_tag: Some("2026Q2-rev1".to_string()),
        ..FetchOptions::default()
    };
    let res2 = fetch_source(&entry_v2, &cas, &principal, &config, &opts_v2).unwrap();
    let snap2 = res2.lane_snapshot.expect("rev 2 recorded");
    assert_eq!(snap2.revision_seq, 2);

    let history = cas
        .list_lane_snapshots(SnapshotLane::RlAgg02, "lane.test.RL-AGG-02")
        .unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].vintage_tag, "2026Q2-initial");
    assert_eq!(history[1].vintage_tag, "2026Q2-rev1");

    // A different endpoint and new terms cannot erase the first print's receipt.
    let (first, digest) = initial_capture.unwrap();
    assert_ne!(first.snapshot.terms_sha256, snap2.snapshot.terms_sha256);
    assert_eq!(
        cas.read_lane_snapshot(
            SnapshotLane::RlAgg02,
            &first.source_id,
            "2026Q2-initial",
            1,
            &digest
        )
        .unwrap(),
        first
    );
    let original_receipt = cas
        .load_mirror_receipt_by_digest(&first.source_id, &first.receipt_digest)
        .unwrap();
    assert_eq!(original_receipt.admitted_snapshot(), Some(&first.snapshot));
    assert_ne!(
        cas.load_mirror_receipt(&first.source_id).unwrap().unwrap(),
        original_receipt
    );
    assert_eq!(
        cas.read_lane_snapshot(
            SnapshotLane::RlAgg02,
            &first.source_id,
            "2026Q2-rev1",
            1,
            &digest
        )
        .unwrap_err()
        .code(),
        "FQUARRY-REF-267"
    );
}

struct ArchiveFixture {
    _temp: TempDir,
    cas: MirrorCas,
    source: RosterEntry,
    terms: TermsReceipt,
    record: LaneSnapshotRecord,
    digest: Digest,
    principal: ExecutionPrincipal,
    config: MirrorConfig,
}

fn archive_fixture() -> ArchiveFixture {
    let temp = TempDir::new().unwrap();
    let cas = MirrorCas::new(temp.path().join("mirror"));
    let (principal, config) = mirror_principal();
    let mut source = base_entry(
        "archive.source",
        "http://127.0.0.1/data",
        "http://127.0.0.1/terms",
    );
    source.snapshot_lane = Some(SnapshotLane::RlAgg03);
    let payload = b"First publication: 98";
    let (content, cas_uri) = cas
        .put_bytes_verified(payload, &principal, &config)
        .unwrap();
    let (terms_digest, terms_uri) = cas
        .put_bytes_verified(b"Terms", &principal, &config)
        .unwrap();
    let terms = TermsReceipt {
        source_id: source.source_id.clone(),
        terms_url: source.terms_url.clone(),
        captured_utc: 90,
        http_status: 200,
        raw_bytes: 5,
        terms_sha256: terms_digest.0,
        cas_uri: terms_uri,
    };
    cas.save_terms_receipt(&terms, &principal, &config).unwrap();
    let eval = evaluate_canary_and_schema(&source, payload, 100).unwrap();
    let snapshot = AdmittedSnapshot {
        retrieved_url: source.canonical_url.clone(),
        retrieved_utc: 100,
        raw_bytes: payload.len() as u64,
        content_sha256: content.0,
        terms_sha256: terms_digest.0,
        cas_uri,
        canary_receipt: eval.canary_receipt,
        schema_receipt: eval.schema_receipt,
    };
    let receipt = MirrorReceipt {
        source_id: source.source_id.clone(),
        requested_url: source.canonical_url.clone(),
        attempted_utc: 100,
        http_status: Some(200),
        outcome: MirrorOutcome::Live(snapshot.clone()),
    };
    cas.save_mirror_receipt(&receipt, &principal, &config)
        .unwrap();
    let record = LaneSnapshotRecord {
        lane: SnapshotLane::RlAgg03,
        source_id: source.source_id.clone(),
        vintage_tag: "initial".into(),
        validity: HalfOpenInterval::new(0, 90).unwrap(),
        first_available: AvailabilityBound::UnknownRetrospectiveOnly,
        recorded_utc: 100,
        revision_seq: 0,
        snapshot,
        receipt_digest: receipt.receipt_digest().unwrap(),
    };
    let (record, digest) = cas
        .append_lane_snapshot(record, &source, &terms, &principal, &config)
        .unwrap();
    ArchiveFixture {
        _temp: temp,
        cas,
        source,
        terms,
        record,
        digest,
        principal,
        config,
    }
}

#[test]
fn archived_snapshots_reject_tampered_metadata_receipts_payloads_and_terms() {
    for part in ["metadata", "receipt", "payload", "terms"] {
        let fixture = archive_fixture();
        let target = match part {
            "metadata" => fixture.digest,
            "receipt" => fixture.record.receipt_digest,
            "payload" => Digest(fixture.record.snapshot.content_sha256),
            "terms" => Digest(fixture.record.snapshot.terms_sha256),
            _ => unreachable!(),
        };
        let (path, _) = fixture
            .cas
            .path_for_uri(&MirrorCas::uri_for_digest(&target))
            .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        }
        let mut bytes = fs::read(&path).unwrap();
        bytes[0] ^= 1;
        fs::write(&path, bytes).unwrap();
        let error = fixture
            .cas
            .read_lane_snapshot(
                fixture.record.lane,
                &fixture.record.source_id,
                "initial",
                1,
                &fixture.digest,
            )
            .unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code),
            ("FQUARRY-REF-267", 8),
            "{part}"
        );
        assert!(
            fixture
                .cas
                .list_lane_snapshots(fixture.record.lane, &fixture.record.source_id)
                .is_err()
        );
    }
}

#[test]
fn archived_snapshots_bind_identity_vintage_source_and_time_semantics() {
    let fixture = archive_fixture();
    for mutation in [
        "source",
        "lane",
        "validity",
        "bounds",
        "receipt",
        "capture_time",
        "source_url",
        "terms_url",
    ] {
        let mut record = fixture.record.clone();
        let mut source = fixture.source.clone();
        match mutation {
            "source" => record.source_id = "other.source".into(),
            "lane" => record.lane = SnapshotLane::RlAgg02,
            "validity" => record.validity.end_utc = record.validity.start_utc,
            "bounds" => {
                record.first_available = AvailabilityBound::Witnessed {
                    earliest_utc: 101,
                    latest_utc: 99,
                    witness_id: "fixture-witness".into(),
                }
            }
            "receipt" => record.receipt_digest = Digest::sha256(b"unavailable receipt"),
            "capture_time" => record.recorded_utc = 101,
            "source_url" => source.canonical_url = "http://127.0.0.1/other".into(),
            "terms_url" => source.terms_url = "http://127.0.0.1/other-terms".into(),
            _ => unreachable!(),
        }
        let error = fixture
            .cas
            .append_lane_snapshot(
                record,
                &source,
                &fixture.terms,
                &fixture.principal,
                &fixture.config,
            )
            .unwrap_err();
        assert_eq!(
            (error.code(), error.exit_code),
            ("FQUARRY-REF-267", 8),
            "{mutation}"
        );
    }
    assert_eq!(
        fixture
            .cas
            .list_lane_snapshots(fixture.record.lane, &fixture.record.source_id)
            .unwrap(),
        vec![fixture.record.clone()]
    );
    assert!(
        fixture
            .cas
            .read_lane_snapshot(
                SnapshotLane::RlAgg01,
                &fixture.record.source_id,
                "initial",
                1,
                &fixture.digest,
            )
            .is_err()
    );
    assert!(
        fixture
            .cas
            .read_lane_snapshot(
                fixture.record.lane,
                "other.source",
                "initial",
                1,
                &fixture.digest,
            )
            .is_err()
    );
    assert!(
        fixture
            .cas
            .read_lane_snapshot(
                fixture.record.lane,
                &fixture.record.source_id,
                "revision",
                1,
                &fixture.digest,
            )
            .is_err()
    );
    assert!(
        fixture
            .cas
            .read_lane_snapshot(
                fixture.record.lane,
                &fixture.record.source_id,
                "initial",
                2,
                &fixture.digest,
            )
            .is_err()
    );

    // A concurrent refresh may replace the latest terms while a prior fetch is
    // still in flight. Its original terms remain the archive's inputs.
    let (new_terms_digest, new_terms_uri) = fixture
        .cas
        .put_bytes_verified(b"Changed terms", &fixture.principal, &fixture.config)
        .unwrap();
    let refreshed_terms = TermsReceipt {
        terms_url: "http://127.0.0.1/terms-new".into(),
        raw_bytes: 13,
        terms_sha256: new_terms_digest.0,
        cas_uri: new_terms_uri,
        ..fixture.terms.clone()
    };
    fixture
        .cas
        .save_terms_receipt(&refreshed_terms, &fixture.principal, &fixture.config)
        .unwrap();
    let (delayed, digest) = fixture
        .cas
        .append_lane_snapshot(
            fixture.record.clone(),
            &fixture.source,
            &fixture.terms,
            &fixture.principal,
            &fixture.config,
        )
        .unwrap();
    assert_eq!(delayed.revision_seq, 2);
    assert_eq!(
        fixture
            .cas
            .read_lane_snapshot(delayed.lane, &delayed.source_id, "initial", 2, &digest,)
            .unwrap(),
        delayed
    );
}

#[test]
fn lane_revision_allocation_isolated_from_source_ids_containing_rev() {
    let server = LoopbackServer::start(BTreeMap::from([
        (
            "/terms".into(),
            MockRoute::Ok {
                content_type: "text/plain",
                body: b"Fixture terms".to_vec(),
            },
        ),
        (
            "/payload".into(),
            MockRoute::Ok {
                content_type: "text/plain",
                body: b"Fixture publication".to_vec(),
            },
        ),
    ]));
    let temp = TempDir::new().unwrap();
    let cas = MirrorCas::new(temp.path().join("mirror"));
    let (principal, config) = mirror_principal();
    let lane = SnapshotLane::RlAgg03;
    let options = FetchOptions {
        snapshot_lane: Some(lane),
        vintage_tag: Some("initial".into()),
        reference_utc_override: Some(100),
        ..FetchOptions::default()
    };
    for (source_id, expected_revision) in [
        ("prefix_rev10", 1),
        ("prefix", 1),
        ("prefix_rev10", 2),
        ("prefix", 2),
    ] {
        let source = base_entry(source_id, &server.url("/payload"), &server.url("/terms"));
        let result = fetch_source(&source, &cas, &principal, &config, &options).unwrap();
        let record = result.lane_snapshot.unwrap();
        let digest = result.lane_snapshot_digest.unwrap();
        assert_eq!(record.revision_seq, expected_revision, "{source_id}");
        assert_eq!(
            cas.read_lane_snapshot(lane, source_id, "initial", expected_revision, &digest)
                .unwrap(),
            record,
        );
    }
    for source_id in ["prefix", "prefix_rev10"] {
        let records = cas.list_lane_snapshots(lane, source_id).unwrap();
        assert_eq!(
            records
                .iter()
                .map(|record| record.revision_seq)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert!(records.iter().all(|record| record.source_id == source_id));
    }
}

#[test]
fn concurrent_snapshot_appends_preserve_every_complete_revision() {
    let fixture = archive_fixture();
    let barrier = Arc::new(std::sync::Barrier::new(8));
    thread::scope(|scope| {
        for _ in 0..8 {
            let fixture = &fixture;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                fixture
                    .cas
                    .append_lane_snapshot(
                        fixture.record.clone(),
                        &fixture.source,
                        &fixture.terms,
                        &fixture.principal,
                        &fixture.config,
                    )
                    .unwrap();
            });
        }
    });
    let records = fixture
        .cas
        .list_lane_snapshots(fixture.record.lane, &fixture.record.source_id)
        .unwrap();
    assert_eq!(records.len(), 9);
    assert_eq!(
        records
            .iter()
            .map(|record| record.revision_seq)
            .collect::<Vec<_>>(),
        (1..=9).collect::<Vec<_>>()
    );
}

#[test]
fn legacy_lane_records_are_preserved_without_silent_verification() {
    let fixture = archive_fixture();
    let mut legacy = fixture.record.clone();
    legacy.revision_seq = 2;
    let path = fixture
        .cas
        .root()
        .join("lanes/RL-AGG-03/archive.source_rev0002.json");
    let original_bytes = serde_json::to_vec(&legacy).unwrap();
    fs::write(&path, &original_bytes).unwrap();
    assert_eq!(
        fixture
            .cas
            .list_lane_snapshots(fixture.record.lane, &fixture.record.source_id)
            .unwrap_err()
            .code(),
        "FQUARRY-REF-267"
    );
    let (new, _) = fixture
        .cas
        .append_lane_snapshot(
            fixture.record.clone(),
            &fixture.source,
            &fixture.terms,
            &fixture.principal,
            &fixture.config,
        )
        .unwrap();
    assert_eq!(new.revision_seq, 3);
    assert_eq!(fs::read(path).unwrap(), original_bytes);
    assert_eq!(
        fixture
            .cas
            .read_lane_snapshot(
                fixture.record.lane,
                &fixture.record.source_id,
                "initial",
                1,
                &fixture.digest,
            )
            .unwrap(),
        fixture.record
    );
}

#[test]
fn refreshing_legacy_latest_receipt_preserves_its_exact_digest() {
    let fixture = archive_fixture();
    let mut old = fixture
        .cas
        .load_mirror_receipt("archive.source")
        .unwrap()
        .unwrap();
    old.source_id = "legacy.source".into();
    let old_digest = old.receipt_digest().unwrap();
    fs::write(
        fixture.cas.mirror_receipt_path(&old.source_id),
        serde_json::to_vec_pretty(&old).unwrap(),
    )
    .unwrap();
    assert!(
        fixture
            .cas
            .load_mirror_receipt_by_digest(&old.source_id, &old_digest)
            .is_err()
    );
    let newer = MirrorReceipt {
        source_id: old.source_id.clone(),
        requested_url: old.requested_url.clone(),
        attempted_utc: 200,
        http_status: Some(404),
        outcome: MirrorOutcome::Unavailable {
            reason: MirrorFailure::NotFound,
        },
    };
    fixture
        .cas
        .save_mirror_receipt(&newer, &fixture.principal, &fixture.config)
        .unwrap();
    assert_eq!(
        fixture
            .cas
            .load_mirror_receipt_by_digest(&old.source_id, &old_digest)
            .unwrap(),
        old
    );
    assert_eq!(
        fixture
            .cas
            .load_mirror_receipt(&old.source_id)
            .unwrap()
            .unwrap(),
        newer
    );
}

#[test]
fn test_week2_producer_audit_coverage_reverification_and_tamper_detection() {
    let mut routes = BTreeMap::new();
    routes.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Audit Terms".to_vec(),
        },
    );
    routes.insert(
        "/live".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Live data payload".to_vec(),
        },
    );
    routes.insert(
        "/orig-404".to_string(),
        MockRoute::Status(404, b"404".to_vec()),
    );
    routes.insert(
        "/archive".to_string(),
        MockRoute::Ok {
            content_type: "text/html",
            body: b"<html>Archive payload</html>".to_vec(),
        },
    );
    routes.insert("/dead".to_string(), MockRoute::Status(404, b"404".to_vec()));

    let server = LoopbackServer::start(routes);
    let tmp = TempDir::new().expect("tmp");
    let cas = MirrorCas::new(tmp.path().join("mirror"));
    let (principal, config) = mirror_principal();

    let e1 = base_entry("src.live", &server.url("/live"), &server.url("/terms"));
    let mut e2 = base_entry("src.arch", &server.url("/archive"), &server.url("/terms"));
    e2.expected_status = EndpointStatus::ArchivedSubstitute;
    e2.archive_for_url = Some(server.url("/orig-404"));
    let mut e3 = base_entry("src.unavail", &server.url("/dead"), &server.url("/terms"));
    e3.expected_status = EndpointStatus::Unavailable;

    let roster = MirrorRoster {
        schema_version: FMT_DATASRC_1.to_string(),
        roster_id: "audit-test-roster".to_string(),
        milestone: "M0".to_string(),
        frozen_at_utc: "2026-11-29T00:00:00Z".to_string(),
        catalog_verified_date: "2026-11-28".to_string(),
        revision: None,
        sources: vec![e1.clone(), e2.clone(), e3.clone()],
    };
    let toml_bytes = roster.to_toml_string().unwrap().into_bytes();
    let frozen = MirrorRoster::from_toml_bytes(&toml_bytes).unwrap();

    // Capture all three
    let _ = fetch_source(&e1, &cas, &principal, &config, &FetchOptions::default()).unwrap();
    let _ = fetch_source(&e2, &cas, &principal, &config, &FetchOptions::default()).unwrap();
    let _ = fetch_source(&e3, &cas, &principal, &config, &FetchOptions::default()).unwrap();

    // Audit passes with PassSelfVerified and separates attempt (3/3) vs usable-vintage (2/3) coverage.
    let report = run_producer_audit(&frozen, &cas, frozen.raw_digest);
    assert_eq!(report.verdict, ProducerAuditVerdict::PassSelfVerified);
    assert_eq!(report.attempt_coverage_numerator, 3);
    assert_eq!(report.attempt_coverage_denominator, 3);
    assert_eq!(report.usable_vintage_numerator, 2);
    assert_eq!(report.usable_vintage_denominator, 3);
    assert_eq!(report.live_count, 1);
    assert_eq!(report.archived_substitute_count, 1);
    assert_eq!(report.unavailable_count, 1);
    assert_eq!(report.pending_targets, vec!["src.unavail".to_string()]);

    // A failed attempt counts for its entry only if it was made on the address of that entry.
    let honest = cas.load_mirror_receipt("src.unavail").unwrap().unwrap();
    assert_eq!(honest.requested_url, e3.canonical_url);
    let mut elsewhere = honest.clone();
    elsewhere.requested_url = server.url("/orig-404");
    cas.save_mirror_receipt(&elsewhere, &principal, &config)
        .unwrap();
    let report = run_producer_audit(&frozen, &cas, frozen.raw_digest);
    assert_eq!(report.verdict, ProducerAuditVerdict::Fail);
    let [finding] = &report.findings[..] else {
        panic!("{:?}", report.findings)
    };
    assert_eq!(finding.source_id, "src.unavail");
    assert_eq!(finding.refusal_code, "FQUARRY-REF-267");
    cas.save_mirror_receipt(&honest, &principal, &config)
        .unwrap();

    // Tampering 1 byte of the live CAS blob causes audit to Fail with FQUARRY-REF-267.
    let live_rcpt = cas.load_mirror_receipt("src.live").unwrap().unwrap();
    let live_uri = &live_rcpt.admitted_snapshot().unwrap().cas_uri;
    let (blob_path, _) = cas.path_for_uri(live_uri).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&blob_path, fs::Permissions::from_mode(0o640)).unwrap();
    }
    let mut b = fs::read(&blob_path).unwrap();
    b[0] ^= 0x01;
    fs::write(&blob_path, &b).unwrap();

    let tampered_report = run_producer_audit(&frozen, &cas, frozen.raw_digest);
    assert_eq!(tampered_report.verdict, ProducerAuditVerdict::Fail);
    assert!(
        tampered_report
            .findings
            .iter()
            .any(|f| f.refusal_code == "FQUARRY-REF-267")
    );

    // Verify `capture_terms` + `evaluate_canary_and_schema` determinism directly too.
    let tr = capture_terms(&e1, &cas, &principal, &config, 1_000, Some(1_764_374_400)).unwrap();
    assert_eq!(tr.terms_sha256, *Digest::sha256(b"Audit Terms").as_bytes());
    let ev1 = evaluate_canary_and_schema(&e1, b"Live data payload", 100).unwrap();
    let ev2 = evaluate_canary_and_schema(&e1, b"Live data payload", 100).unwrap();
    assert_eq!(ev1, ev2);

    // Confirm T4Banned rejects fetch cleanly.
    let mut banned = e1;
    banned.licence = LicenceTier::T4Banned {
        reason: BanReason::ShareAlikeDatabaseTaint,
    };
    let err_t4 = fetch_source(&banned, &cas, &principal, &config, &FetchOptions::default())
        .expect_err("T4Banned must never be fetched");
    assert_eq!(
        err_t4.code(),
        RefusalCode::CustodyPrincipalDenied.code_str()
    );
}

#[test]
fn fetch_roster_checks_freeze_and_captures_past_an_unavailable_member() {
    let ok = MockRoute::Ok {
        content_type: "text/plain",
        body: b"fixture".to_vec(),
    };
    let server = LoopbackServer::start(BTreeMap::from([
        ("/terms".to_string(), ok.clone()),
        ("/bulk".to_string(), ok.clone()),
        ("/filing".to_string(), ok),
        ("/missing".to_string(), MockRoute::Status(404, vec![])),
    ]));
    let entry = |id, path| base_entry(id, &server.url(path), &server.url("/terms"));
    let mut filing = entry("sec.filing", "/filing");
    filing.priority_group = "sec.edgar_agg".into();
    let mut bulk = entry("sec.companyfacts", "/bulk");
    bulk.priority_group = "sec.edgar_agg".into();
    let roster = MirrorRoster {
        schema_version: FMT_DATASRC_1.into(),
        roster_id: "loopback-capture".into(),
        milestone: "M0".into(),
        frozen_at_utc: "2026-11-29T00:00:00Z".into(),
        catalog_verified_date: "2026-11-28".into(),
        revision: None,
        sources: vec![filing, entry("other.missing", "/missing"), bulk],
    };
    let tmp = TempDir::new().unwrap();
    let manifest = tmp.path().join("roster.toml");
    let config = tmp.path().join("config.toml");
    let mirror = tmp.path().join("mirror");
    let raw = roster.to_toml_string().unwrap();
    fs::write(&manifest, &raw).unwrap();
    let owner_config = MirrorConfig {
        mirror_user: Some(detect_os_username().unwrap()),
        sec_user_agent: Some("fixture local".into()),
        bls_user_agent: None,
        loopback_test_mode: true,
        timeout_ms: Some(5000),
    };
    fs::write(&config, toml::to_string(&owner_config).unwrap()).unwrap();
    let run = |digest: Digest| {
        Command::new(env!("CARGO_BIN_EXE_fquarry-mirror"))
            .env_remove("FQUARRY_PRINCIPAL")
            .args(["fetch-roster", "--manifest"])
            .arg(&manifest)
            .arg("--mirror-dir")
            .arg(&mirror)
            .arg("--config")
            .arg(&config)
            .arg("--frozen-digest")
            .arg(digest.to_hex())
            .output()
            .unwrap()
    };
    assert_eq!(run(Digest::sha256(b"changed")).status.code(), Some(8));
    assert!(server.recorded_requests().is_empty());
    assert!(!mirror.exists());

    let output = run(Digest::sha256(raw.as_bytes()));
    assert_eq!(output.status.code(), Some(5));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["attempted"], 3);
    assert_eq!(report["admitted"], 2);
    assert_eq!(report["unavailable"], 1);
    // Fetched with SEC sources last, listed in roster order.
    let cas = MirrorCas::new(&mirror);
    let runs = cas.verify_runs().unwrap().manifests;
    let [(run_digest, manifest)] = runs.as_slice() else {
        panic!("one run, one manifest: {runs:?}");
    };
    assert_eq!(report["run"]["digest"], run_digest.to_hex());
    assert_eq!(report["run"]["span"]["kind"], "Run");
    let ids: Vec<&str> = manifest
        .receipts
        .iter()
        .map(|row| row.source_id.as_str())
        .collect();
    assert_eq!(ids, ["sec.filing", "other.missing", "sec.companyfacts"]);
    let verify = || {
        Command::new(env!("CARGO_BIN_EXE_fquarry-mirror"))
            .args(["verify-runs", "--mirror-dir"])
            .arg(&mirror)
            .output()
            .unwrap()
    };
    let output = verify();
    assert_eq!(output.status.code(), Some(0));
    let checked: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        (&checked["manifests"], &checked["receipts"]),
        (&1.into(), &3.into())
    );
    assert_eq!(checked["runs"][0], report["run"]);
    for (row, id) in report["attempts"].as_array().unwrap().iter().zip([
        "other.missing",
        "sec.companyfacts",
        "sec.filing",
    ]) {
        let receipt = cas.load_mirror_receipt(id).unwrap().unwrap();
        assert_eq!(row["source_id"], id);
        assert_eq!(
            row["receipt_id"],
            receipt.receipt_digest().unwrap().to_hex()
        );
    }
    let paths: Vec<_> = server
        .recorded_requests()
        .into_iter()
        .map(|r| r.0)
        .collect();
    assert_eq!(
        paths,
        ["/terms", "/missing", "/terms", "/bulk", "/terms", "/filing"]
    );
    fs::write(mirror.join("runs/000003_x.json"), "").unwrap();
    assert_eq!(verify().status.code(), Some(8));
}

/// A mirror store that writes complete runs over a small roster without a network.
struct RunStore {
    cas: MirrorCas,
    principal: ExecutionPrincipal,
    config: MirrorConfig,
    roster: Vec<u8>,
    ids: Vec<String>,
    _tmp: TempDir,
}

impl RunStore {
    fn new(entries: usize) -> Self {
        let tmp = TempDir::new().unwrap();
        let (principal, config) = mirror_principal();
        let ids: Vec<String> = (0..entries).map(|i| format!("run.source.{i}")).collect();
        let roster = MirrorRoster {
            schema_version: FMT_DATASRC_1.into(),
            roster_id: "run-chain".into(),
            milestone: "M0".into(),
            frozen_at_utc: "2026-11-29T00:00:00Z".into(),
            catalog_verified_date: "2026-11-28".into(),
            revision: None,
            sources: ids
                .iter()
                .map(|id| base_entry(id, "https://example.gov/d", "https://example.gov/t"))
                .collect(),
        };
        Self {
            cas: MirrorCas::new(tmp.path().join("mirror")),
            principal,
            config,
            roster: roster.to_toml_string().unwrap().into_bytes(),
            ids,
            _tmp: tmp,
        }
    }

    fn put(&self, bytes: &[u8]) -> (Digest, String) {
        self.cas
            .put_bytes_verified(bytes, &self.principal, &self.config)
            .unwrap()
    }

    /// Store one receipt per source, the first with captured bytes. They come back last source first,
    /// so that a manifest in roster order is not an accident of the fetch order.
    fn store_receipts(&self, attempted_utc: i64) -> Vec<RunReceipt> {
        let (content, cas_uri) = self.put(format!("body {attempted_utc}").as_bytes());
        let (terms, _) = self.put(b"terms");
        let mut rows = Vec::new();
        for (i, source_id) in self.ids.iter().enumerate().rev() {
            let outcome = if i == 0 {
                MirrorOutcome::Live(AdmittedSnapshot {
                    retrieved_url: "https://example.gov/d".into(),
                    retrieved_utc: attempted_utc,
                    raw_bytes: 1,
                    content_sha256: content.0,
                    terms_sha256: terms.0,
                    cas_uri: cas_uri.clone(),
                    canary_receipt: Digest::sha256(b"canary"),
                    schema_receipt: Digest::sha256(b"schema"),
                })
            } else {
                MirrorOutcome::Unavailable {
                    reason: MirrorFailure::NotFound,
                }
            };
            let receipt = MirrorReceipt {
                source_id: source_id.clone(),
                requested_url: "https://example.gov/d".into(),
                attempted_utc,
                http_status: Some(if i == 0 { 200 } else { 404 }),
                outcome,
            };
            self.cas
                .save_mirror_receipt(&receipt, &self.principal, &self.config)
                .unwrap();
            rows.push(RunReceipt {
                source_id: source_id.clone(),
                receipt: receipt.receipt_digest().unwrap(),
            });
        }
        rows
    }

    fn append(
        &self,
        at: i64,
        rows: Vec<RunReceipt>,
    ) -> Result<(MirrorRunManifest, Digest), MirrorError> {
        self.cas.append_run(
            &self.roster,
            at,
            at + 9,
            rows,
            &self.principal,
            &self.config,
        )
    }

    fn run(&self, at: i64) -> (MirrorRunManifest, Digest) {
        self.append(at, self.store_receipts(at)).unwrap()
    }

    fn run_files(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = fs::read_dir(self.cas.runs_dir())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        files
    }

    fn blob(&self, digest: &Digest) -> PathBuf {
        let uri = MirrorCas::uri_for_digest(digest);
        self.cas.path_for_uri(&uri).unwrap().0
    }

    /// The message of the integrity refusal that the chain must give now.
    fn refusal(&self) -> String {
        let err = self.cas.verify_runs().unwrap_err();
        assert_eq!((err.code(), err.exit_code), ("FQUARRY-REF-267", 8));
        err.message
    }
}

/// Overwrite a read-only store file, as someone with write access to the folder could.
fn overwrite(path: &PathBuf, bytes: &[u8]) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o640)).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

#[test]
fn run_manifests_list_the_roster_in_order_and_name_the_run_before() {
    let store = RunStore::new(3);
    assert_eq!(store.cas.verify_runs().unwrap().manifests, []);
    let (first, first_digest) = store.run(100);
    let (second, second_digest) = store.run(200);

    for (manifest, sequence, previous, started_utc) in [
        (&first, 1, None, 100),
        (&second, 2, Some(first_digest), 200),
    ] {
        assert_eq!(manifest.sequence, sequence);
        assert_eq!(manifest.previous, previous);
        assert_eq!(
            manifest.span,
            MirrorRunSpan::Run {
                roster_digest: Digest::sha256(&store.roster),
                started_utc,
                ended_utc: started_utc + 9,
            }
        );
        let ids: Vec<&String> = manifest.receipts.iter().map(|row| &row.source_id).collect();
        assert_eq!(ids, store.ids.iter().collect::<Vec<_>>());
    }
    let report = store.cas.verify_runs().unwrap();
    assert_eq!(
        report.manifests,
        [(first_digest, first), (second_digest, second)]
    );
    // Six receipts; two bodies and the terms they share.
    assert_eq!((report.receipts, report.blobs), (6, 3));
}

#[test]
fn a_run_needs_exactly_one_receipt_per_roster_entry() {
    let store = RunStore::new(3);
    let rows = store.store_receipts(100);
    let missing = rows[1..].to_vec();
    let mut twice = rows.clone();
    twice.push(rows[0].clone());
    let mut foreign = rows.clone();
    foreign[0].source_id = "run.source.other".into();
    for bad in [missing, twice, foreign] {
        assert_eq!(
            store.append(100, bad).unwrap_err().code(),
            "FQUARRY-REF-267"
        );
    }
    assert_eq!(store.cas.verify_runs().unwrap().manifests, []);
    store.append(100, rows).unwrap();
}

#[test]
fn run_manifests_have_one_spelling() {
    let store = RunStore::new(2);
    store.run(100);
    let (manifest, digest) = store.run(200);
    let bytes = manifest.to_bytes().unwrap();
    assert_eq!(Digest::sha256(&bytes), digest);
    assert_eq!(MirrorRunManifest::decode(&bytes).unwrap(), manifest);

    let text = String::from_utf8(bytes).unwrap();
    let previous = format!("\"{}\"", manifest.previous.unwrap());
    let span = serde_json::to_string(&manifest.span).unwrap();
    for (from, to, reason) in [
        ("mirror_run.v1", "mirror_run.v2", "unknown schema"),
        ("\"sequence\":2", "\"sequence\":0", "no predecessor"),
        ("\"sequence\":2", "\"sequence\":1", "no predecessor"),
        (&previous, "null", "no predecessor"),
        (&span, r#"{"kind":"Backfill"}"#, "can be a backfill"),
        ("{\"schema\"", "{\"extra\":1,\"schema\"", "unknown field"),
        ("\"sequence\":2", "\"sequence\": 2", "canonical spelling"),
    ] {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        let err = MirrorRunManifest::decode(text.replace(from, to).as_bytes()).unwrap_err();
        assert_eq!(err.code(), "FQUARRY-REF-267");
        assert!(err.message.contains(reason), "{from}: {}", err.message);
    }

    // Serde ignores extra keys beside a tag without fields; the spelling check does not.
    let backfill = MirrorRunManifest {
        sequence: 1,
        previous: None,
        span: MirrorRunSpan::Backfill,
        ..manifest
    };
    let text = String::from_utf8(backfill.to_bytes().unwrap()).unwrap();
    assert_eq!(
        MirrorRunManifest::decode(text.as_bytes()).unwrap(),
        backfill
    );
    let dated = text.replace(
        r#"{"kind":"Backfill"}"#,
        r#"{"kind":"Backfill","started_utc":100}"#,
    );
    assert_ne!(dated, text);
    assert!(MirrorRunManifest::decode(dated.as_bytes()).is_err());
}

#[test]
fn a_run_that_stops_after_its_receipts_leaves_no_manifest() {
    let store = RunStore::new(3);
    let (_, first) = store.run(100);
    let before = store.run_files();
    // The process dies between the last receipt and the manifest.
    store.store_receipts(200);
    assert_eq!(store.run_files(), before);
    assert_eq!(store.cas.verify_runs().unwrap().manifests.len(), 1);

    let (next, _) = store.run(300);
    assert_eq!((next.sequence, next.previous), (2, Some(first)));
    assert_eq!(store.cas.verify_runs().unwrap().manifests.len(), 2);
}

#[test]
fn a_changed_run_chain_is_refused() {
    let runs = |count: i64| {
        let store = RunStore::new(2);
        for i in 1..=count {
            store.run(i * 100);
        }
        let files = store.run_files();
        (store, files)
    };

    let (store, files) = runs(3);
    fs::remove_file(&files[1]).unwrap();
    assert!(store.refusal().contains("run manifest 2 is missing"));
    // The gap also stops the next run, so it cannot be papered over.
    let rows = store.store_receipts(400);
    assert_eq!(
        store.append(400, rows).unwrap_err().code(),
        "FQUARRY-REF-267"
    );

    let (store, files) = runs(3);
    let digest_part = |path: &PathBuf| {
        let name = path.file_name().unwrap().to_str().unwrap();
        name.split_once('_').unwrap().1.to_owned()
    };
    let (second, third) = (digest_part(&files[1]), digest_part(&files[2]));
    let runs_dir = store.cas.runs_dir();
    let parked = store.cas.root().join("parked");
    fs::rename(&files[1], &parked).unwrap();
    fs::rename(&files[2], runs_dir.join(format!("000002_{third}"))).unwrap();
    fs::rename(&parked, runs_dir.join(format!("000003_{second}"))).unwrap();
    assert!(
        store
            .refusal()
            .contains("run manifest 2 holds something else")
    );

    let (store, _) = runs(2);
    let manifests = store.cas.verify_runs().unwrap().manifests;
    let receipt = store.blob(&manifests[0].1.receipts[1].receipt);
    let text = fs::read_to_string(&receipt).unwrap();
    overwrite(&receipt, text.replace("404", "403").as_bytes());
    assert!(store.refusal().contains("tamper"));

    let (store, files) = runs(2);
    let (_, mut second) = store.cas.verify_runs().unwrap().manifests.remove(1);
    second.previous = Some(Digest::sha256(b"another manifest"));
    let (digest, _) = store.put(&second.to_bytes().unwrap());
    fs::remove_file(&files[1]).unwrap();
    let forged = store.cas.runs_dir().join(format!("000002_{digest}.json"));
    fs::hard_link(store.blob(&digest), forged).unwrap();
    assert!(store.refusal().contains("names another predecessor"));

    let (store, _) = runs(1);
    fs::write(store.cas.runs_dir().join("notes.txt"), "x").unwrap();
    assert!(store.refusal().contains("not a run manifest"));
}

#[test]
fn earlier_receipts_are_backfilled_once_and_marked() {
    let store = RunStore::new(2);
    let backfill = || store.cas.backfill_runs(&store.principal, &store.config);
    assert_eq!(backfill().unwrap_err().exit_code, 2);
    let mut rows = store.store_receipts(100);
    rows.extend(store.store_receipts(200));

    let (manifest, digest) = backfill().unwrap();
    assert_eq!((manifest.sequence, manifest.previous), (1, None));
    assert_eq!(manifest.span, MirrorRunSpan::Backfill);
    let text = String::from_utf8(manifest.to_bytes().unwrap()).unwrap();
    assert!(text.contains(r#""span":{"kind":"Backfill"}"#));
    // By attempt time, then source.
    rows.swap(0, 1);
    rows.swap(2, 3);
    assert_eq!(manifest.receipts, rows);

    let (next, _) = store.run(300);
    assert_eq!((next.sequence, next.previous), (2, Some(digest)));
    assert_eq!(store.cas.verify_runs().unwrap().receipts, 6);
    assert_eq!(backfill().unwrap_err().exit_code, 2);
}

#[test]
fn test_cli_subcommands_and_e2e_flag_contracts() {
    let bin = env!("CARGO_BIN_EXE_fquarry-mirror");
    let mut routes = BTreeMap::new();
    routes.insert(
        "/terms".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"CLI Loopback Terms Snapshot".to_vec(),
        },
    );
    routes.insert(
        "/live".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Live CLI payload".to_vec(),
        },
    );
    routes.insert(
        "/lane".to_string(),
        MockRoute::Ok {
            content_type: "text/plain",
            body: b"Lane RL-AGG-05 CLI payload".to_vec(),
        },
    );
    routes.insert(
        "/soft_error".to_string(),
        MockRoute::Ok {
            content_type: "text/html",
            body: b"<html><body><h1>SERVER ERROR</h1></body></html>".to_vec(),
        },
    );
    routes.insert(
        "/sec_probe".to_string(),
        MockRoute::Ok {
            content_type: "application/json",
            body: br#"{"sec_loopback_probe":true}"#.to_vec(),
        },
    );
    let srv = LoopbackServer::start(routes);

    let tmp = TempDir::new().expect("tempdir");
    let mirror_dir = tmp.path().join("mirror");
    let sec_mirror_dir = tmp.path().join("sec_mirror");
    let tamper_dir = tmp.path().join("tamper_mirror");
    let current_user = detect_os_username().expect("detect current OS username");

    let cfg_ok_path = tmp.path().join("cfg_ok.toml");
    fs::write(
        &cfg_ok_path,
        format!(
            "mirror_user = \"{current_user}\"\n\
             sec_user_agent = \"fquarry-loopback-cli-test/0.1\"\n\
             loopback_test_mode = true\n\
             timeout_ms = 5000\n"
        ),
    )
    .expect("write cfg_ok");

    let cfg_no_ua_path = tmp.path().join("cfg_no_ua.toml");
    fs::write(
        &cfg_no_ua_path,
        format!(
            "mirror_user = \"{current_user}\"\n\
             loopback_test_mode = true\n\
             timeout_ms = 5000\n"
        ),
    )
    .expect("write cfg_no_ua");

    let e_live = base_entry("cli.live", &srv.url("/live"), &srv.url("/terms"));
    let mut e_lane = base_entry("cli.lane", &srv.url("/lane"), &srv.url("/terms"));
    e_lane.snapshot_lane = Some(SnapshotLane::RlAgg05);
    let mut e_soft = base_entry("cli.soft_err", &srv.url("/soft_error"), &srv.url("/terms"));
    e_soft.expected_status = EndpointStatus::Unavailable;
    e_soft.health_body_canary = "fhwa_html_no_server_error".to_string();

    let roster = MirrorRoster {
        schema_version: FMT_DATASRC_1.to_string(),
        roster_id: "cli-contract-roster".to_string(),
        milestone: "M0".to_string(),
        frozen_at_utc: "2026-11-29T00:00:00Z".to_string(),
        catalog_verified_date: "2026-11-28".to_string(),
        revision: None,
        sources: vec![e_live, e_lane, e_soft],
    };
    let roster_toml = roster.to_toml_string().expect("serialize roster");
    let roster_path = tmp.path().join("roster.toml");
    fs::write(&roster_path, &roster_toml).expect("write roster");
    let frozen_digest = Digest::sha256(roster_toml.as_bytes()).to_hex();

    let run_cli = |args: &[&str], agent_env: bool| -> (i32, serde_json::Value) {
        let mut cmd = Command::new(bin);
        cmd.args(args);
        if agent_env {
            cmd.env("FQUARRY_PRINCIPAL", "agent");
        } else {
            cmd.env_remove("FQUARRY_PRINCIPAL");
        }
        let out = cmd.output().expect("spawn fquarry-mirror");
        let code = out.status.code().unwrap_or(-1);
        let parsed: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
            panic!(
                "expected JSON stdout for args {args:?} (exit={code}): {e}\nstdout={}\nstderr={}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            )
        });
        (code, parsed)
    };

    let roster_s = roster_path.to_str().expect("utf8 roster path");
    let mirror_s = mirror_dir.to_str().expect("utf8 mirror path");
    let sec_mirror_s = sec_mirror_dir.to_str().expect("utf8 sec mirror path");
    let cfg_ok_s = cfg_ok_path.to_str().expect("utf8 cfg_ok path");
    let cfg_no_ua_s = cfg_no_ua_path.to_str().expect("utf8 cfg_no_ua path");
    let freeze_out = tmp.path().join("freeze.json");
    let freeze_out_s = freeze_out.to_str().expect("utf8 freeze path");

    // 1. roster-freeze
    let (code, val) = run_cli(
        &[
            "roster-freeze",
            "--manifest",
            roster_s,
            "--out",
            freeze_out_s,
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(val["entry_count"], 3);
    assert_eq!(val["roster_digest"], frozen_digest);
    assert!(freeze_out.exists());

    // 2. fetch --terms-only + fetch --require-preexisting-terms WITHOUT --snapshot-lane
    let (code, val) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.live",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--terms-only",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(val["source_id"], "cli.live");

    let (code, live_val) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.live",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--require-preexisting-terms",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(live_val["endpoint_status"], "Live");
    assert!(live_val.get("lane_snapshot").is_none());
    let live_cas_uri = live_val["receipt"]["outcome"]["Live"]["cas_uri"]
        .as_str()
        .expect("live cas_uri")
        .to_string();
    let live_sha = live_val["receipt"]["outcome"]["Live"]["content_sha256"]
        .as_str()
        .expect("live content_sha256")
        .to_string();

    // 3. Regression test (#40038): passing EndpointStatus "Live" as --snapshot-lane must refuse
    //    with exit 2 and FQUARRY-REF-492 (only RL-AGG-01..RL-AGG-05 are valid snapshot lanes).
    let (code, bad_lane_val) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.live",
            "--snapshot-lane",
            "Live",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--require-preexisting-terms",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 2);
    assert_eq!(bad_lane_val["refusal_code"], "FQUARRY-REF-492");

    // 4. fetch with valid --snapshot-lane RL-AGG-05
    let (code, _) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.lane",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--terms-only",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 0);

    let (code, lane_val) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.lane",
            "--snapshot-lane",
            "RL-AGG-05",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--require-preexisting-terms",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(lane_val["endpoint_status"], "Live");
    assert_eq!(lane_val["lane_snapshot"]["lane"], "RL-AGG-05");

    let snapshot_digest = lane_val["lane_snapshot_digest"].as_str().unwrap();
    let vintage = lane_val["lane_snapshot"]["vintage_tag"].as_str().unwrap();
    let (code, replay) = run_cli(
        &[
            "snapshot-read",
            "--mirror-dir",
            mirror_s,
            "--lane",
            "RL-AGG-05",
            "--source",
            "cli.lane",
            "--vintage-tag",
            vintage,
            "--revision",
            "1",
            "--snapshot-digest",
            snapshot_digest,
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(replay["snapshot"], lane_val["lane_snapshot"]);
    let (code, wrong_vintage) = run_cli(
        &[
            "snapshot-read",
            "--mirror-dir",
            mirror_s,
            "--lane",
            "RL-AGG-05",
            "--source",
            "cli.lane",
            "--vintage-tag",
            "different-print",
            "--revision",
            "1",
            "--snapshot-digest",
            snapshot_digest,
        ],
        false,
    );
    assert_eq!(code, 8);
    assert_eq!(wrong_vintage["refusal_code"], "FQUARRY-REF-267");

    // 5. fetch soft-200 error -> exit 5, FQUARRY-REF-255, Unavailable receipt persisted
    let (code, _) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.soft_err",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--terms-only",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 0);

    let (code, soft_val) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.soft_err",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--require-preexisting-terms",
            "--reference-utc",
            "1795910400",
        ],
        false,
    );
    assert_eq!(code, 5);
    assert_eq!(soft_val["endpoint_status"], "Unavailable");
    assert_eq!(soft_val["refusal_code"], "FQUARRY-REF-255");

    // 6. verify-cas clean (exit 0) and 1-byte tampered copy (exit 8, FQUARRY-REF-267)
    let (code, cas_ok_val) = run_cli(
        &[
            "verify-cas",
            "--mirror-dir",
            mirror_s,
            "--cas-uri",
            &live_cas_uri,
            "--expected-sha256",
            &live_sha,
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(cas_ok_val["ok"], true);

    let tamper_cas = MirrorCas::new(&tamper_dir);
    let (tamper_blob, _) = tamper_cas
        .path_for_uri(&live_cas_uri)
        .expect("tamper blob path");
    fs::create_dir_all(tamper_blob.parent().expect("blob parent")).expect("mkdir tamper");
    fs::write(&tamper_blob, b"CORRUPTED BYTES").expect("write corrupted blob");
    let tamper_s = tamper_dir.to_str().expect("utf8 tamper path");
    let (code, cas_bad_val) = run_cli(
        &[
            "verify-cas",
            "--mirror-dir",
            tamper_s,
            "--cas-uri",
            &live_cas_uri,
            "--expected-sha256",
            &live_sha,
        ],
        false,
    );
    assert_eq!(code, 8);
    assert_eq!(cas_bad_val["refusal_code"], "FQUARRY-REF-267");

    // 7. check-standin (synthetic -> exit 8 / FQUARRY-REF-259; real -> exit 0)
    let (code, synth_val) = run_cli(
        &[
            "check-standin",
            "--source",
            "cli.live",
            "--kind",
            "synthetic",
            "--synthetic",
            "true",
        ],
        false,
    );
    assert_eq!(code, 8);
    assert_eq!(synth_val["refusal_code"], "FQUARRY-REF-259");

    let (code, real_val) = run_cli(
        &[
            "check-standin",
            "--source",
            "cli.live",
            "--kind",
            "real",
            "--synthetic",
            "false",
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(real_val["ok"], true);

    // 8. agent custody denial via FQUARRY_PRINCIPAL=agent -> exit 7 / FQUARRY-REF-301
    let (code, agent_val) = run_cli(
        &[
            "fetch",
            "--manifest",
            roster_s,
            "--source",
            "cli.live",
            "--mirror-dir",
            mirror_s,
            "--config",
            cfg_ok_s,
            "--reference-utc",
            "1795910400",
        ],
        true,
    );
    assert_eq!(code, 7);
    assert_eq!(agent_val["refusal_code"], "FQUARRY-REF-301");

    // 9. sec-budget-probe: missing UA -> exit 5 / FQUARRY-REF-255; configured UA -> exit 0
    let sec_url = srv.url("/sec_probe");
    let (code, no_ua_val) = run_cli(
        &[
            "sec-budget-probe",
            "--mirror-dir",
            sec_mirror_s,
            "--config",
            cfg_no_ua_s,
            "--url",
            &sec_url,
            "--workers",
            "2",
            "--requests-per-worker",
            "1",
        ],
        false,
    );
    assert_eq!(code, 5);
    assert_eq!(no_ua_val["refusal_code"], "FQUARRY-REF-255");

    let (code, sec_ok_val) = run_cli(
        &[
            "sec-budget-probe",
            "--mirror-dir",
            sec_mirror_s,
            "--config",
            cfg_ok_s,
            "--url",
            &sec_url,
            "--workers",
            "2",
            "--requests-per-worker",
            "2",
            "--window-ms",
            "150",
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(sec_ok_val["ok"], true);
    assert_eq!(sec_ok_val["requests_completed"], 4);

    // 10. audit over clean mirror_dir -> exit 0, PassSelfVerified
    let audit_out = tmp.path().join("audit.json");
    let audit_out_s = audit_out.to_str().expect("utf8 audit path");
    let (code, audit_val) = run_cli(
        &[
            "audit",
            "--manifest",
            roster_s,
            "--mirror-dir",
            mirror_s,
            "--frozen-digest",
            &frozen_digest,
            "--out",
            audit_out_s,
        ],
        false,
    );
    assert_eq!(code, 0);
    assert_eq!(audit_val["verdict"], "PassSelfVerified");
    assert_eq!(audit_val["attempt_coverage_numerator"], 3);
    assert_eq!(audit_val["usable_vintage_numerator"], 2);
    assert!(audit_out.exists());
}

// =============================================================================
// Property tests (a), (b), (c), (d) from BD-018.01 Acceptance Criteria
// =============================================================================

#[derive(Clone, Copy, Debug)]
enum ServerBehavior {
    OkValid,
    OkSoftError,
    Status404,
    Status403,
    Timeout,
    ConnReset,
}

fn arb_behavior() -> impl Strategy<Value = ServerBehavior> {
    prop_oneof![
        Just(ServerBehavior::OkValid),
        Just(ServerBehavior::OkSoftError),
        Just(ServerBehavior::Status404),
        Just(ServerBehavior::Status403),
        Just(ServerBehavior::Timeout),
        Just(ServerBehavior::ConnReset),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    /// Property (a): for any generated roster of 1..=200 entries and any assignment of
    /// loopback-server behaviours (200 valid, 200 soft-error, 404, 403, timeout, reset),
    /// there is exactly one receipt per entry and an outcome is `Live` iff the bytes pass
    /// canary, schema, and CAS hash checks.
    #[test]
    fn prop_a_roster_1_to_200_loopback_outcomes(
        behaviors in prop::collection::vec(arb_behavior(), 1..=200)
    ) {
        let mut routes = BTreeMap::new();
        routes.insert("/terms".to_string(), MockRoute::Ok { content_type: "text/plain", body: b"T".to_vec() });
        routes.insert("/ok".to_string(), MockRoute::Ok { content_type: "text/plain", body: b"VALID_BODY".to_vec() });
        routes.insert("/soft".to_string(), MockRoute::Ok { content_type: "text/html", body: b"<html>SERVER ERROR</html>".to_vec() });
        routes.insert("/404".to_string(), MockRoute::Status(404, b"404".to_vec()));
        routes.insert("/403".to_string(), MockRoute::Status(403, b"403".to_vec()));
        routes.insert("/timeout".to_string(), MockRoute::NeverRespond);
        routes.insert("/reset".to_string(), MockRoute::Reset);

        let server = LoopbackServer::start(routes);
        let tmp = TempDir::new().unwrap();
        let cas = MirrorCas::new(tmp.path().join("mirror"));
        let (principal, config_normal) = mirror_principal();
        let mut config_timeout = config_normal.clone();
        config_timeout.timeout_ms = Some(80);

        let mut receipt_count = 0usize;
        for (i, beh) in behaviors.iter().enumerate() {
            let path = match *beh {
                ServerBehavior::OkValid => "/ok",
                ServerBehavior::OkSoftError => "/soft",
                ServerBehavior::Status404 => "/404",
                ServerBehavior::Status403 => "/403",
                ServerBehavior::Timeout => "/timeout",
                ServerBehavior::ConnReset => "/reset",
            };
            let sid = format!("prop.src.{i:03}");
            let mut entry = base_entry(&sid, &server.url(path), &server.url("/terms"));
            entry.health_body_canary = "fhwa_html_no_server_error".to_string();
            let active_cfg = if matches!(*beh, ServerBehavior::Timeout) {
                // Capture terms under the generous non-timeout budget so worker scheduling jitter
                // on `/terms` can never mask the endpoint `/timeout` classification.
                let _ = capture_terms(&entry, &cas, &principal, &config_normal, 1_000, None).unwrap();
                &config_timeout
            } else {
                &config_normal
            };
            let res = fetch_source(&entry, &cas, &principal, active_cfg, &FetchOptions::default()).unwrap();
            let stored = cas.load_mirror_receipt(&sid).unwrap();
            prop_assert!(stored.is_some());
            receipt_count += 1;

            match *beh {
                ServerBehavior::OkValid => {
                    prop_assert!(matches!(res.receipt.outcome, MirrorOutcome::Live(_)));
                    let snap = res.receipt.admitted_snapshot().unwrap();
                    let bytes = cas.read_verified(&snap.cas_uri, &Digest(snap.content_sha256)).unwrap();
                    prop_assert_eq!(bytes, b"VALID_BODY");
                }
                ServerBehavior::OkSoftError => {
                    prop_assert_eq!(
                        res.receipt.outcome,
                        MirrorOutcome::Unavailable {
                            reason: MirrorFailure::SoftError
                        }
                    );
                }
                ServerBehavior::Status404 => {
                    prop_assert_eq!(
                        res.receipt.outcome,
                        MirrorOutcome::Unavailable {
                            reason: MirrorFailure::NotFound
                        }
                    );
                }
                ServerBehavior::Status403 => {
                    prop_assert_eq!(
                        res.receipt.outcome,
                        MirrorOutcome::Unavailable {
                            reason: MirrorFailure::Blocked
                        }
                    );
                }
                ServerBehavior::Timeout | ServerBehavior::ConnReset => {
                    prop_assert_eq!(
                        res.receipt.outcome,
                        MirrorOutcome::Unavailable {
                            reason: MirrorFailure::Timeout
                        }
                    );
                }
            }
        }
        prop_assert_eq!(receipt_count, behaviors.len());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// Property (b): for 1..=16 workers and any request schedule, including restarts,
    /// no 1-second window holds more than 10 SEC requests.
    #[test]
    fn prop_b_sec_rate_limiter_1_to_16_workers_restarts(
        workers in 1usize..=16,
        schedule_deltas in prop::collection::vec((0usize..16, 0u64..150, any::<bool>()), 12..=60),
    ) {
        let tmp = TempDir::new().unwrap();
        let state_dir = tmp.path().join("sec_state");
        let mut limiters: Vec<SharedSecRateLimiter> = (0..workers)
            .map(|_| SharedSecRateLimiter::new(&state_dir).unwrap())
            .collect();

        let mut clock_ms: u64 = 1_764_374_400_000;
        let mut granted_ts = Vec::new();
        for (worker_idx, delta_ms, restart_before) in schedule_deltas {
            let w = worker_idx % workers;
            clock_ms = clock_ms.saturating_add(delta_ms);
            if restart_before {
                // Simulate a worker process restart: fresh struct reading durable disk state.
                limiters[w] = SharedSecRateLimiter::new(&state_dir).unwrap();
            }
            if let Ok(permit) = limiters[w].try_acquire_at_ms(clock_ms).unwrap() {
                granted_ts.push(permit.granted_at_ms);
            }
        }
        let max_in_sec = max_requests_in_any_window(&granted_ts, 1_000);
        prop_assert!(
            max_in_sec <= 10,
            "1-second sliding window exceeded 10 SEC requests: observed {max_in_sec}"
        );
    }

    /// Property (c): any single-byte mutation of any admitted CAS blob is detected with
    /// FQUARRY-REF-267 (exit 8).
    #[test]
    fn prop_c_cas_single_byte_mutation_detected(
        blob in prop::collection::vec(any::<u8>(), 1..=2048),
        raw_idx in any::<usize>(),
        xor_mask in 1u8..=255u8,
    ) {
        let tmp = TempDir::new().unwrap();
        let cas = MirrorCas::new(tmp.path().join("mirror"));
        let (principal, config) = mirror_principal();

        let (digest, cas_uri) = cas.put_bytes_verified(&blob, &principal, &config).unwrap();
        let (path, _) = cas.path_for_uri(&cas_uri).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        }

        let idx = raw_idx % blob.len();
        let mut mutated = blob;
        mutated[idx] ^= xor_mask;
        fs::write(&path, &mutated).unwrap();

        let err = cas.read_verified(&cas_uri, &digest).unwrap_err();
        prop_assert_eq!(err.code(), "FQUARRY-REF-267");
        prop_assert_eq!(err.exit_code, 8);
    }

    /// BD-018.03: after 1 to 30 runs, one changed byte in any stored receipt or manifest is found.
    #[test]
    fn a_changed_byte_in_a_run_chain_is_found(
        count in 1i64..=30,
        pick in any::<prop::sample::Index>(),
        at in any::<prop::sample::Index>(),
        xor_mask in 1u8..=255,
    ) {
        let store = RunStore::new(2);
        let mut stored = Vec::new();
        for i in 1..=count {
            let (manifest, digest) = store.run(i * 100);
            stored.push(digest);
            stored.extend(manifest.receipts.iter().map(|row| row.receipt));
        }
        let manifests = store.cas.verify_runs().unwrap().manifests;
        prop_assert_eq!(manifests.len() as i64, count);

        let path = store.blob(pick.get(&stored));
        let mut bytes = fs::read(&path).unwrap();
        let i = at.index(bytes.len());
        bytes[i] ^= xor_mask;
        overwrite(&path, &bytes);
        let err = store.cas.verify_runs().unwrap_err();
        prop_assert_eq!((err.code(), err.exit_code), ("FQUARRY-REF-267", 8));
    }

    /// Property (d): adding, removing, or editing any roster entry after freeze changes the
    /// roster digest and is reported by the producer audit.
    #[test]
    fn prop_d_roster_post_freeze_mutation_changes_digest_and_detected_by_audit(
        count in 2usize..=12,
        op_choice in 0u8..3,
        target_idx in any::<usize>(),
    ) {
        let mut sources = Vec::with_capacity(count);
        for i in 0..count {
            sources.push(base_entry(
                &format!("prop.entry.{i:02}"),
                &format!("https://example.gov/e/{i}"),
                "https://example.gov/terms",
            ));
        }
        let roster = MirrorRoster {
            schema_version: FMT_DATASRC_1.to_string(),
            roster_id: "prop-freeze-roster".to_string(),
            milestone: "M0".to_string(),
            frozen_at_utc: "2026-11-29T00:00:00Z".to_string(),
            catalog_verified_date: "2026-11-28".to_string(),
            revision: None,
            sources,
        };
        let orig_bytes = roster.to_toml_string().unwrap().into_bytes();
        let frozen_orig = MirrorRoster::from_toml_bytes(&orig_bytes).unwrap();

        let mut mutated = roster.clone();
        let idx = target_idx % count;
        match op_choice {
            0 => {
                // Add an entry
                mutated.sources.push(base_entry(
                    "prop.entry.added",
                    "https://example.gov/e/added",
                    "https://example.gov/terms",
                ));
            }
            1 => {
                // Remove an entry
                mutated.sources.remove(idx);
            }
            _ => {
                // Edit an entry
                mutated.sources[idx].cadence = "Mutated-Post-Freeze".to_string();
            }
        }
        let mutated_bytes = mutated.to_toml_string().unwrap().into_bytes();
        let frozen_mutated = MirrorRoster::from_toml_bytes(&mutated_bytes).unwrap();

        prop_assert_ne!(frozen_mutated.raw_digest, frozen_orig.raw_digest);

        let tmp = TempDir::new().unwrap();
        let cas = MirrorCas::new(tmp.path().join("mirror"));
        let report = run_producer_audit(&frozen_mutated, &cas, frozen_orig.raw_digest);
        prop_assert!(!report.roster_digest_matches);
        prop_assert_eq!(report.verdict, ProducerAuditVerdict::Fail);
    }
}
