//! Tests for roster revisions and the configured contact string (BD-018.04).
//!
//! Network tests talk to a server on 127.0.0.1 only. They prove the order and the refusals, not a live capture.

#![forbid(unsafe_code)]

use fquarry_mirror::follow::{CaptureList, REPORT, REPORT_LIST};
use fquarry_mirror::types::now_utc_secs;
use fquarry_mirror::{
    AdmittedSnapshot, Digest, EndpointStatus, ExecutionPrincipal, FMT_DATASRC_1, FetchOptions,
    FetchResult, FrozenRoster, IsolationBoundary, LicenceTier, MirrorCas, MirrorConfig,
    MirrorFailure, MirrorOutcome, MirrorReceipt, MirrorRoster, MirrorRunSpan, NewUrl, RefusalCode,
    ResolutionMode, RosterEntry, RosterRevision, RunReceipt, SnapshotLane, detect_os_username,
    fetch_source, run_canary_predicate,
};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::{fs, thread};
use tempfile::TempDir;

const CONTACT: &str = "fquarry-mirror/0.1 (+https://franken-aggregates.com)";
const GENERIC: &str = "fquarry-mirror/0.1";

fn entry(source_id: &str) -> RosterEntry {
    RosterEntry {
        source_id: source_id.into(),
        priority_group: "test.group".into(),
        canonical_url: format!("https://data.example.org/{source_id}/"),
        archive_for_url: None,
        resolution_mode: ResolutionMode::DirectAppE,
        resolution_index_url: None,
        resolution_receipt_id: None,
        publisher: "Test Publisher".into(),
        terms_url: "https://data.example.org/notice".into(),
        dialect_id: "test_text_v1".into(),
        cadence: "Daily".into(),
        licence: LicenceTier::T1PublicDomain,
        expected_status: EndpointStatus::Live,
        coverage_annotation: None,
        health_body_canary: "text_nonempty".into(),
        guard_rule: "Test guard rule".into(),
        snapshot_lane: None,
        sec_bulk_first: None,
        confidentiality_predicates: Vec::new(),
        mor_case_refs: Vec::new(),
    }
}

fn roster(sources: Vec<RosterEntry>) -> MirrorRoster {
    MirrorRoster {
        schema_version: FMT_DATASRC_1.into(),
        roster_id: "test-roster".into(),
        milestone: "M0".into(),
        frozen_at_utc: "2026-11-29T00:00:00Z".into(),
        catalog_verified_date: "2026-11-28".into(),
        revision: None,
        sources,
    }
}

fn freeze(roster: &MirrorRoster) -> FrozenRoster {
    MirrorRoster::from_toml_bytes(roster.to_toml_string().expect("encode").as_bytes())
        .expect("decode")
}

/// A page that announces something, a source and a discontinued series. The source has the notice for its terms page.
fn first() -> MirrorRoster {
    let mut notice = entry("notice");
    notice.canonical_url = "https://data.example.org/notice".into();
    notice.dialect_id = "test_notice_html_v1".into();
    let mut lane = entry("series");
    lane.snapshot_lane = Some(SnapshotLane::RlAgg03);
    lane.dialect_id = "bls_api_json_v1".into();
    let mut gone = entry("gone");
    gone.canonical_url = String::new();
    gone.resolution_mode = ResolutionMode::DiscontinuedSeries;
    gone.expected_status = EndpointStatus::Unavailable;
    roster(vec![notice, lane, gone])
}

/// The same roster with the real terms page, read from the notice, and the address of one series.
fn second(before: &FrozenRoster) -> MirrorRoster {
    let mut after = before.roster.clone();
    after.frozen_at_utc = "2026-12-23T00:00:00Z".into();
    after.revision = Some(RosterRevision {
        predecessor_sha256: before.raw_digest,
        reason: "The terms page was a notice.".into(),
        plan_urls: Vec::new(),
        new_urls: vec![NewUrl {
            url: "https://data.example.org/terms".into(),
            index_url: "https://data.example.org/notice".into(),
            index_receipt: Digest::sha256(b"receipt of the notice"),
        }],
    });
    for source in &mut after.sources[..2] {
        source.terms_url = "https://data.example.org/terms".into();
    }
    after.sources[1].canonical_url.push_str("WPU1321");
    after
}

#[test]
fn a_revision_names_its_predecessor_and_reports_what_changed() {
    let before = freeze(&first());
    let after = freeze(&second(&before));
    assert_ne!(after.raw_digest, before.raw_digest);
    let changes = after.check_revises(&before).expect("a valid revision");
    assert_eq!(changes.changed, ["notice", "series"]);
    assert!(changes.added.is_empty());
    assert_eq!(changes.unchanged, 1);

    let mut more = second(&before);
    more.sources.push(entry("later"));
    more.sources[3].terms_url = "https://data.example.org/terms".into();
    let error = freeze(&more)
        .check_revises(&before)
        .expect_err("no source for the new address");
    assert!(
        error.message.contains("https://data.example.org/later/"),
        "{error}"
    );
    let mut from_plan = more.clone();
    let revision = from_plan.revision.as_mut().expect("revision");
    revision.plan_urls = vec!["https://data.example.org/later/".into()];
    let changes = freeze(&from_plan)
        .check_revises(&before)
        .expect("an address of the plan");
    assert_eq!(changes.added, ["later"]);
    let revision = more.revision.as_mut().expect("revision");
    let mut listed = revision.new_urls[0].clone();
    listed.url = "https://data.example.org/later/".into();
    revision.new_urls.push(listed);
    let changes = freeze(&more)
        .check_revises(&before)
        .expect("a listed address");
    assert_eq!(changes.added, ["later"]);

    // A second series of the same BLS address needs no page.
    let mut two = second(&before);
    let mut series = two.sources[1].clone();
    series.source_id = "series.two".into();
    series.canonical_url = "https://data.example.org/series/PCU212312212312".into();
    two.sources.push(series);
    let changes = freeze(&two)
        .check_revises(&before)
        .expect("a second series");
    assert_eq!(changes.added, ["series.two"]);
}

#[test]
fn the_revision_of_the_week1_roster_touches_only_the_sources_it_names() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let load = |name: &str| {
        MirrorRoster::load_file(&repository.join("registries").join(name)).expect(name)
    };
    let before = load("m0_week1_mirror.toml");
    let after = load("m0_week1_mirror_r2.toml");
    assert_eq!(
        after.raw_digest.to_hex(),
        "ba0230d540905d9ac8242e06ea9a80a4a106c68f5620af34dddf370c25a4371a"
    );
    let changes = after.check_revises(&before).expect("a valid revision");
    assert_eq!(
        changes.changed,
        [
            "msha.prod_quarterly",
            "usgs.mis_conagg",
            "bls.ppi",
            "bls.ppi_notice",
            "bls.qcew",
            "bls.oews"
        ]
    );
    assert_eq!(
        changes.added,
        [
            "bls.developers",
            "bls.ppi_212312",
            "bls.ppi_212321",
            "bls.oews_wage",
            "wa.wsdot.standard_specifications",
            "west.az_nv_ut.az_cleared_ms",
            "ky.kytc"
        ]
    );
    assert_eq!(changes.unchanged, 98);

    // App. E of the plan has every address that the revision says it has.
    let plan = repository.join("COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md");
    let plan = fs::read_to_string(plan).expect("the plan");
    let mut parts = plan.split("\n## ");
    let catalog = parts
        .find(|part| part.starts_with("Appendix E"))
        .expect("App. E");
    let revision = after.roster.revision.expect("a revision");
    assert_eq!(revision.plan_urls.len(), 3);
    for url in &revision.plan_urls {
        assert!(catalog.contains(&format!("`{url}`")), "{url}");
    }
}

#[test]
fn the_third_list_asks_for_the_rows_of_four_registers() {
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../registries");
    let load = |name: &str| MirrorRoster::load_file(&registries.join(name)).expect(name);
    let before = load("m0_week1_mirror_r2.toml");
    let after = load("m0_week1_mirror_r3.toml");
    assert_eq!(
        after.raw_digest.to_hex(),
        "cbc9211dc7b47772fc1e63e99b8b3ecd9e4f187c6306dd5c2e9e9b1fb8ded6ae"
    );
    let changes = after.check_revises(&before).expect("a valid revision");
    let registers = ["usace.water", "tceq.apo", "nc.deq_dot", "ca.dmr_mines"];
    assert_eq!(changes.changed, registers);
    assert_eq!((changes.added.len(), changes.unchanged), (0, 107));

    // None of them asks for a column that names a person or says where somebody gets his post.
    let personal = [
        "contact",
        "phone",
        "inspected",
        "permittee",
        "customer_name",
        "owner",
        "operator",
        "organization",
        "address",
        "street",
        "city",
        "zip",
    ];
    for id in registers {
        let address = &after.roster.get(id).expect(id).canonical_url;
        let asked = address.to_ascii_lowercase();
        for name in personal {
            assert!(!asked.contains(name), "{id} asks for {name}");
        }
    }
}

#[test]
fn the_fourth_list_has_the_addresses_that_two_captured_pages_link_to() {
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../registries");
    let load = |name: &str| MirrorRoster::load_file(&registries.join(name)).expect(name);
    let before = load("m0_week1_mirror_r3.toml");
    let after = load("m0_week1_mirror_r4.toml");
    assert_eq!(
        after.raw_digest.to_hex(),
        "704d5f96479e77cff2a1c41391a7778188b1721c1046bcbdcd347276332fc89b"
    );
    let changes = after.check_revises(&before).expect("a valid revision");
    let resolved = [
        "usgs.mis_conagg_xlsx",
        "ok.dom.2024_operator",
        "ok.dom.2021_revised",
    ];
    let added = [
        "ok.dom.2025_operator",
        "ok.dom.2023_company",
        "ok.dom.2022_company",
    ];
    assert_eq!(changes.changed, resolved);
    assert_eq!(changes.added, added);
    assert_eq!(changes.unchanged, 108);

    // Every file is another one, and each entry names the page and the receipt that the revision names for it.
    let revision = after.roster.revision.as_ref().expect("a revision");
    assert!(revision.plan_urls.is_empty());
    assert_eq!(revision.new_urls.len(), resolved.len() + added.len());
    for id in resolved.into_iter().chain(added) {
        let source = after.roster.get(id).expect(id);
        let mut named = revision
            .new_urls
            .iter()
            .filter(|new| new.url == source.canonical_url);
        let new = named.next().expect(id);
        assert!(named.next().is_none(), "{id}");
        assert_eq!(
            source.resolution_index_url.as_deref(),
            Some(new.index_url.as_str()),
            "{id}"
        );
        assert_eq!(
            source.resolution_receipt_id,
            Some(new.index_receipt.to_hex()),
            "{id}"
        );
    }
}

#[test]
fn a_later_list_may_ask_for_the_rows_of_what_a_source_described() {
    const LAYER: &str = "https://maps.example.org/rest/services/Pits/FeatureServer/0";
    const SET: &str = "https://data.example.org/api/views/ab12-cd34.json";
    let mut before = first();
    for (id, address) in [("layer", LAYER), ("set", SET)] {
        let mut source = entry(id);
        source.canonical_url = address.into();
        source.terms_url = address.into();
        before.sources.push(source);
    }
    let before = freeze(&before);
    let (series, layer, set) = (1, 3, 4);
    let ask = |place: usize, address: &str| {
        let mut after = second(&before);
        after.sources[place].canonical_url = address.into();
        freeze(&after).check_revises(&before)
    };

    let rows = format!("{LAYER}/query?where=1%3D1&outFields=FID,STATUS&f=json");
    let records = "https://data.example.org/resource/ab12-cd34.json?$select=id,county&$limit=50000";
    let more = "&returnGeometry=false&orderByFields=FID&resultType=standard";
    for (place, address, name) in [
        (layer, &rows, "layer"),
        (layer, &format!("{rows}{more}"), "layer"),
        (set, &records.to_owned(), "set"),
        (set, &format!("{records}&$order=id"), "set"),
    ] {
        let changes = ask(place, address).expect(name);
        assert_eq!(changes.changed, ["notice", "series", name]);
    }

    // Each of these differs from an allowed address in one thing.
    let in_rows = |old: &str, new: &str| {
        assert_eq!(rows.matches(old).count(), 1, "{old}");
        (layer, rows.replace(old, new))
    };
    let in_records = |old: &str, new: &str| {
        assert_eq!(records.matches(old).count(), 1, "{old}");
        (set, records.replace(old, new))
    };
    let and = |place: usize, more: &str| {
        let address = if place == set { records } else { &rows };
        (place, format!("{address}&{more}"))
    };
    for (place, address) in [
        // Every column, no column, a column without a name, or two answers to the question which ones.
        in_rows("FID,STATUS", "*"),
        in_rows("FID,STATUS", "FID,*"),
        in_rows("FID,STATUS", "%2A"),
        in_rows("FID,STATUS", "FID,"),
        in_rows("&outFields=FID,STATUS", ""),
        and(layer, "outFields=*"),
        and(layer, "outfields=*"),
        in_records("id,county", "*"),
        in_records("id,county", ":*,id"),
        in_records("$select=id,county&", ""),
        // A web page for people, and a portal that stops at 1,000 rows.
        in_rows("f=json", "f=html"),
        in_rows("&f=json", ""),
        in_records("&$limit=50000", ""),
        in_records("50000", "all"),
        // A part of the rows.
        in_rows("1%3D1", "STATUS%3D%27Active%27"),
        in_rows("where=1%3D1&", ""),
        and(layer, "resultOffset=100"),
        and(layer, "resultRecordCount=100"),
        and(layer, "geometry=0,0,1,1"),
        and(set, "$where=id%3E5"),
        and(set, "$q=sand"),
        and(set, "$group=county"),
        and(set, "$offset=1000"),
        and(set, "county=Travis"),
        and(set, "$limit=10"),
        and(set, "county"),
        // Another layer, another question, another server, another data set.
        in_rows("/0/query", "/1/query"),
        in_rows("/query", "/queryRelatedRecords"),
        in_rows("maps.example.org", "other.example.org"),
        in_records("ab12", "ef56"),
        // The rows of a layer that another source described.
        (series, rows.clone()),
        (set, rows.clone()),
    ] {
        let error = ask(place, &address).expect_err(&address);
        assert!(error.message.contains(&address), "{error}");
    }

    // A new source gets its address from a page or from the plan, as before.
    let mut after = second(&before);
    let mut more = after.sources[layer].clone();
    more.source_id = "layer.rows".into();
    more.canonical_url = rows.clone();
    after.sources.push(more);
    let error = freeze(&after)
        .check_revises(&before)
        .expect_err("a new source");
    assert!(error.message.contains("'layer.rows'"), "{error}");
}

#[test]
fn a_revision_that_edits_history_is_refused() {
    type Edit = fn(&mut MirrorRoster);
    let edits: [(&str, Edit); 15] = [
        ("predecessor", |r| {
            r.revision.as_mut().unwrap().predecessor_sha256 = Digest::sha256(b"another");
        }),
        ("names no predecessor", |r| r.revision = None),
        ("later", |r| r.frozen_at_utc = "2026-11-29T00:00:00Z".into()),
        ("roster_id", |r| r.roster_id = "another".into()),
        ("'gone'", |r| {
            r.sources.pop();
        }),
        ("'notice'", |r| r.sources.swap(0, 1)),
        ("publisher", |r| r.sources[1].publisher = "Another".into()),
        ("licence", |r| {
            r.sources[1].licence = LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 0,
            };
        }),
        ("snapshot_lane", |r| r.sources[1].snapshot_lane = None),
        ("dialect_id", |r| {
            r.sources[1].dialect_id = "test_text_v2".into()
        }),
        ("discontinued", |r| {
            r.sources[2] = RosterEntry {
                source_id: "gone".into(),
                terms_url: "https://data.example.org/terms".into(),
                ..r.sources[1].clone()
            };
            r.sources[2].snapshot_lane = None;
        }),
        ("https://data.example.org/guess", |r| {
            r.sources[1].canonical_url = "https://data.example.org/guess".into();
        }),
        // The plan gives addresses to new sources. An earlier one changes its address only by a page it was read from.
        ("https://data.example.org/planned", |r| {
            r.sources[1].canonical_url = "https://data.example.org/planned".into();
            r.revision.as_mut().unwrap().plan_urls =
                vec!["https://data.example.org/planned".into()];
        }),
        ("https://data.example.org/series/WPU1321?a=b", |r| {
            r.sources[1].canonical_url.push_str("?a=b");
        }),
        // Only the BLS API takes a series id at the end of its address.
        ("https://data.example.org/series/WPU1321", |r| {
            let mut other = r.sources[1].clone();
            other.source_id = "other".into();
            other.dialect_id = "test_text_v1".into();
            r.sources.push(other);
        }),
    ];
    let before = freeze(&first());
    for (expected, edit) in edits {
        let mut after = second(&before);
        edit(&mut after);
        let error = freeze(&after).check_revises(&before).expect_err(expected);
        assert!(error.message.contains(expected), "{expected}: {error}");
    }
}

#[test]
fn a_notice_is_not_a_terms_page() {
    // The frozen roster has that mistake and must decode as it is.
    let before = freeze(&first());
    let mut after = second(&before);
    after.sources[1].terms_url = "https://data.example.org/notice".into();
    let error = after.validate().expect_err("a notice has no terms");
    assert!(
        error.message.contains("'series'") && error.message.contains("notice"),
        "{error}"
    );
    // A series that is never fetched keeps its old address.
    assert_eq!(second(&before).sources[2], before.roster.sources[2]);
}

#[test]
fn the_contact_string_names_a_site_and_no_person() {
    let dir = TempDir::new().expect("temp dir");
    let load = |text: &str| {
        let path = dir.path().join("config.toml");
        fs::write(&path, text).expect("write config");
        MirrorConfig::load_file(&path)
    };
    // Today's file has no such key. It loads as before, and every host gets the generic name.
    let today = load("mirror_user = \"m\"\nsec_user_agent = \"s\"\n").expect("today's file");
    assert_eq!(today.bls_user_agent, None);
    let with_key = load(&format!(
        "mirror_user = \"m\"\nbls_user_agent = \"{CONTACT}\"\n"
    ));
    assert_eq!(
        with_key.expect("a site").bls_user_agent.as_deref(),
        Some(CONTACT)
    );
    for refused in [
        "",
        "fquarry-mirror/0.1",
        "fquarry-mirror/0.1 (someone@example.org)",
        "fquarry-mirror/0.1 (+https://example.org; someone@example.org)",
        "fquarry-mirror/0.1 (+https://example.org)\\nX-Other: 1",
    ] {
        let error = load(&format!("bls_user_agent = \"{refused}\"\n")).expect_err(refused);
        assert_eq!(error.kind, Some(RefusalCode::UsageError), "{refused}");
    }
    assert!(
        load("bls_contact = \"x\"\n").is_err(),
        "an unknown key is still refused"
    );
    // A missing quotation mark is a common slip. The message names the line and does not repeat what stands there.
    for slip in [
        "someone@example.org",
        "someone at example.org\"",
        "\"someone@example.org",
    ] {
        let error = load(&format!("mirror_user = \"m\"\nsec_user_agent = {slip}\n"));
        let error = error.expect_err(slip).to_string();
        assert!(error.contains("line 2: "), "{error}");
        assert!(!error.contains("someone"), "{error}");
    }
}

/// Path and client name of every request.
type Requests = Arc<Mutex<Vec<(String, String)>>>;

/// Status and body by path. A test may change them between two requests.
type Pages = Arc<Mutex<BTreeMap<String, (u16, String)>>>;

fn serve(routes: &[(&str, u16, &str)]) -> (String, Requests) {
    let page = |&(path, status, body): &(&str, u16, &str)| (path.into(), (status, body.into()));
    serve_pages(Arc::new(Mutex::new(routes.iter().map(page).collect())))
}

/// Answers each path once per request with its status and body, and records the request.
fn serve_pages(pages: Pages) -> (String, Requests) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.expect("connection");
            let mut lines = BufReader::new(stream.try_clone().expect("clone")).lines();
            let request = lines.next().expect("request line").expect("read");
            let path = request.split(' ').nth(1).expect("path").to_owned();
            let mut name = String::new();
            for line in lines
                .map_while(Result::ok)
                .take_while(|line| !line.is_empty())
            {
                if let Some((key, value)) = line.split_once(": ")
                    && key.eq_ignore_ascii_case("user-agent")
                {
                    name = value.to_owned();
                }
            }
            log.lock().expect("log").push((path.clone(), name));
            let page = pages.lock().expect("pages").get(&path).cloned();
            let (status, body) = page.unwrap_or((404, String::new()));
            write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .expect("answer");
        }
    });
    (base, seen)
}

fn fetch_into(cas: &MirrorCas, source: &RosterEntry) -> FetchResult {
    let principal = ExecutionPrincipal::OsUser {
        username: "m".into(),
    };
    let config = MirrorConfig {
        mirror_user: Some("m".into()),
        bls_user_agent: Some(CONTACT.into()),
        loopback_test_mode: true,
        timeout_ms: Some(5_000),
        ..MirrorConfig::default()
    };
    fetch_source(source, cas, &principal, &config, &FetchOptions::default()).expect("a receipt")
}

#[test]
fn a_new_address_must_be_a_link_in_the_captured_page() {
    let (base, _) = serve(&[
        (
            "/news/notice",
            200,
            r#"<a href="/terms">Terms</a> <a href='https://other.example.org/'>Other</a>
               <a href="sets/hours.zip">Hours</a> /plain"#,
        ),
        ("/rules", 200, "rules"),
    ]);
    let dir = TempDir::new().expect("temp dir");
    let cas = MirrorCas::new(dir.path().join("mirror"));
    let mut notice = entry("notice");
    notice.canonical_url = format!("{base}/news/notice");
    notice.dialect_id = "test_notice_html_v1".into();
    notice.terms_url = format!("{base}/rules");
    let captured = fetch_into(&cas, &notice)
        .receipt
        .receipt_digest()
        .expect("digest");
    let before = freeze(&roster(vec![notice.clone()]));
    let check = |url: &str, index_receipt: Digest| {
        let mut after = before.roster.clone();
        after.frozen_at_utc = "2026-12-23T00:00:00Z".into();
        after.revision = Some(RosterRevision {
            predecessor_sha256: before.raw_digest,
            reason: "A terms page.".into(),
            plan_urls: Vec::new(),
            new_urls: vec![NewUrl {
                url: url.into(),
                index_url: notice.canonical_url.clone(),
                index_receipt,
            }],
        });
        after.sources[0].terms_url = url.into();
        let after = freeze(&after);
        after.check_revises(&before).expect("a valid revision");
        after.check_new_urls(&cas)
    };
    check(&format!("{base}/terms"), captured).expect("linked from the root of its host");
    check("https://other.example.org/", captured).expect("linked in full");
    check(&format!("{base}/news/sets/hours.zip"), captured).expect("linked from its own folder");
    for url in [
        format!("{base}/plain"),
        format!("{base}/news/plain"),
        format!("{base}/sets/hours.zip"),
        format!("{base}/news/"),
        format!("{base}/term"),
        "https://other.example.org/terms".into(),
    ] {
        let error = check(&url, captured).expect_err(&url);
        assert!(error.message.contains("no link"), "{error}");
        assert_eq!(error.exit_code, 8);
    }
    // A receipt that is not in the store, and one that admitted no copy of the page.
    assert!(check(&format!("{base}/terms"), Digest::sha256(b"none")).is_err());
    let mut blocked = notice.clone();
    blocked.terms_url = format!("{base}/absent");
    let held = fetch_into(&cas, &blocked).receipt;
    assert!(held.admitted_snapshot().is_none());
    let error = check(
        &format!("{base}/terms"),
        held.receipt_digest().expect("digest"),
    );
    assert!(
        error
            .expect_err("no copy")
            .message
            .contains("admitted no copy")
    );
}

#[test]
fn a_page_read_from_a_captured_page_may_lead_to_the_next_address() {
    let (base, _) = serve(&[
        ("/notice", 200, r#"<a href="/guide">Guide</a>"#),
        ("/guide", 200, r#"<a href="/terms">Terms</a>"#),
        ("/rules", 200, "rules"),
    ]);
    let dir = TempDir::new().expect("temp dir");
    let cas = MirrorCas::new(dir.path().join("mirror"));
    let capture = |id: &str| {
        let mut page = entry(id);
        page.canonical_url = format!("{base}/{id}");
        page.terms_url = format!("{base}/rules");
        let receipt = fetch_into(&cas, &page).receipt;
        (page, receipt.receipt_digest().expect("digest"))
    };
    let (notice, notice_receipt) = capture("notice");
    let (guide, guide_receipt) = capture("guide");
    let before = freeze(&roster(vec![notice.clone()]));
    let mut corrected = notice.clone();
    corrected.terms_url = format!("{base}/terms");
    let read = |path: &str, page: &RosterEntry, index_receipt: Digest| NewUrl {
        url: format!("{base}{path}"),
        index_url: page.canonical_url.clone(),
        index_receipt,
    };
    let revise = |new_urls: [&NewUrl; 2], sources: [&RosterEntry; 2]| {
        let mut after = before.roster.clone();
        after.frozen_at_utc = "2026-12-23T00:00:00Z".into();
        after.revision = Some(RosterRevision {
            predecessor_sha256: before.raw_digest,
            reason: "The terms page is two links away.".into(),
            plan_urls: Vec::new(),
            new_urls: new_urls.map(Clone::clone).into(),
        });
        after.sources = sources.map(Clone::clone).into();
        freeze(&after)
    };
    let first = read("/guide", &notice, notice_receipt);
    let second = read("/terms", &guide, guide_receipt);

    let after = revise([&first, &second], [&corrected, &guide]);
    let changes = after.check_revises(&before).expect("two steps");
    assert_eq!(
        (changes.changed, changes.added),
        (vec!["notice".to_owned()], vec!["guide".to_owned()])
    );
    after.check_new_urls(&cas).expect("both links stand there");

    // The guide listed too late, and the guide known by address only.
    let mut other = guide.clone();
    other.canonical_url = notice.canonical_url.clone();
    for refused in [
        revise([&second, &first], [&corrected, &guide]),
        revise([&first, &second], [&corrected, &other]),
    ] {
        let error = refused.check_revises(&before).expect_err("no such page");
        assert!(
            error.message.contains("no page listed before it"),
            "{error}"
        );
    }
    // The notice itself has no link to the terms.
    let claimed = read("/terms", &notice, notice_receipt);
    let after = revise([&first, &claimed], [&corrected, &guide]);
    after.check_revises(&before).expect("every page is known");
    let error = after.check_new_urls(&cas).expect_err("no such link");
    assert!(error.message.contains("no link"), "{error}");
}

/// One run of `fetch-roster`, seen from its manifest and from the server.
struct Run {
    code: Option<i32>,
    /// The roster in the store that the manifest names.
    used: FrozenRoster,
    /// The address that the run asked for the report, without the host.
    report: String,
    not_followed: Option<String>,
    /// Every request but the ones for the terms.
    asked: Vec<String>,
}

#[test]
fn a_run_follows_the_list_of_reports_to_the_next_one() {
    let pages = Pages::default();
    let (base, seen) = serve_pages(Arc::clone(&pages));
    let put = |path: &str, body: &str| {
        let page = (200, body.to_owned());
        pages.lock().expect("pages").insert(path.to_owned(), page);
    };
    let file = |name: &str| format!("/media/mis-{name}.pdf");
    // The page then links to these reports, and each of them can be fetched.
    let publish = |names: &[&str]| {
        let link = |name: &&str| format!(r#"<a href="{base}{}">Report</a>"#, file(name));
        put("/list", &names.iter().map(link).collect::<String>());
        names.iter().for_each(|name| put(&file(name), name));
    };
    put("/terms", "terms");
    put("/other", "other");
    let source = |id: &str, path: &str| {
        let mut source = entry(id);
        source.canonical_url = format!("{base}{path}");
        source.terms_url = format!("{base}/terms");
        source
    };
    let first = roster(vec![
        source(REPORT, &file("2026q3-conag")),
        source(REPORT_LIST, "/list"),
        source("other", "/other"),
    ]);

    let dir = TempDir::new().expect("temp dir");
    let (store, config) = (dir.path().join("mirror"), dir.path().join("config.toml"));
    let owner = MirrorConfig {
        mirror_user: Some(detect_os_username().expect("user")),
        loopback_test_mode: true,
        timeout_ms: Some(5_000),
        ..MirrorConfig::default()
    };
    fs::write(&config, toml::to_string(&owner).expect("encode")).expect("write");
    let cas = MirrorCas::new(&store);
    let start = |roster: &MirrorRoster, flags: &[&str]| {
        let raw = roster.to_toml_string().expect("encode");
        let digest = Digest::sha256(raw.as_bytes()).to_hex();
        let manifest = dir.path().join(format!("{digest}.toml"));
        fs::write(&manifest, raw).expect("write");
        seen.lock().expect("log").clear();
        Command::new(env!("CARGO_BIN_EXE_fquarry-mirror"))
            .env_remove("FQUARRY_PRINCIPAL")
            .args(["fetch-roster", "--frozen-digest", &digest, "--manifest"])
            .arg(&manifest)
            .arg("--mirror-dir")
            .arg(&store)
            .arg("--config")
            .arg(&config)
            .args(flags)
            .output()
            .expect("start")
    };
    let asked = || -> Vec<String> {
        let seen = seen.lock().expect("log");
        let paths = seen.iter().map(|request| request.0.clone());
        paths.filter(|path| path != "/terms").collect()
    };
    let run = |roster: &MirrorRoster, flags: &[&str]| {
        let output = start(roster, flags);
        let said: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
        let runs = cas.verify_runs().expect("a whole chain").manifests;
        let (_, run) = runs.last().expect("a run");
        let MirrorRunSpan::Run { roster_digest, .. } = &run.span else {
            panic!("no backfill here");
        };
        let list = cas.read_verified(&MirrorCas::uri_for_digest(roster_digest), roster_digest);
        let used = MirrorRoster::from_toml_bytes(&list.expect("stored")).expect("a roster");
        assert_eq!(said["roster_digest"], roster_digest.to_hex());
        let row = run.receipts.iter().find(|row| row.source_id == REPORT);
        let receipt = cas.load_mirror_receipt_by_digest(REPORT, &row.expect("a row").receipt);
        let address = receipt.expect("a receipt").requested_url;
        assert_eq!(
            used.roster.get(REPORT).expect("a source").canonical_url,
            address
        );
        if flags.is_empty() {
            assert!(said.get("report").is_none());
        } else {
            assert_eq!(said["report"]["address"], address);
        }
        Run {
            code: output.status.code(),
            used,
            report: address.strip_prefix(&base).expect("this server").to_owned(),
            not_followed: said["report"]["not_followed"].as_str().map(str::to_owned),
            asked: asked(),
        }
    };
    let follow = |roster: &MirrorRoster| run(roster, &["--follow-reports"]);
    let whole = |run: &Run| (run.code, run.not_followed.is_none()) == (Some(0), true);
    let predecessor = |run: &Run| {
        let revision = run.used.roster.revision.as_ref();
        revision.expect("a revision").predecessor_sha256
    };
    // A revision needs a later second than the list it revises.
    let next_second = || {
        let now = now_utc_secs();
        while now_utc_secs() == now {
            thread::sleep(Duration::from_millis(20));
        }
    };

    // Nothing new: the run uses the list as it was frozen.
    publish(&["2026q2-conagg", "2026q3-conag"]);
    let quiet = follow(&first);
    assert!(whole(&quiet));
    assert_eq!(quiet.used, freeze(&first));
    assert_eq!(quiet.report, file("2026q3-conag"));

    // The next report is captured in the run that first sees the link, and the page is asked only once.
    publish(&["2026q2-conagg", "2026q3-conag", "2026q4-conagg"]);
    let winter = follow(&first);
    assert!(whole(&winter));
    assert_eq!(winter.report, file("2026q4-conagg"));
    assert_eq!(winter.asked, ["/list", &file("2026q4-conagg"), "/other"]);
    let changes = winter.used.check_revises(&quiet.used).expect("a revision");
    assert_eq!(
        (changes.changed, changes.added),
        (vec![REPORT.to_owned()], vec![])
    );
    assert_eq!(changes.unchanged, 2);
    winter
        .used
        .check_new_urls(&cas)
        .expect("the page links to it");

    // From then on every run uses that list, also when the page does not answer, and the frozen digest stays.
    let same = follow(&first);
    assert!(whole(&same));
    assert_eq!(same.used, winter.used);
    pages.lock().expect("pages").remove("/list");
    let blind = follow(&first);
    assert_eq!((blind.code, &blind.used), (Some(5), &winter.used));
    assert!(
        blind
            .not_followed
            .expect("a reason")
            .contains("did not get the page")
    );

    // Without the flag the run keeps to the frozen list. That does not take the later runs back.
    let plain = run(&first, &[]);
    assert_eq!((plain.code, &plain.used), (Some(5), &quiet.used));

    // Two addresses for one report, and a name without one: every source is captured, but the run is not complete.
    for (names, why) in [
        (["2027q1-conag", "2027q1-conagg"], "two addresses"),
        (["2026q4-conagg", "2027q1-revised"], "without a link"),
    ] {
        publish(&names);
        let unclear = follow(&first);
        assert_eq!((unclear.code, &unclear.used), (Some(5), &winter.used));
        assert!(unclear.not_followed.expect("a reason").contains(why));
        assert_eq!(unclear.asked.len(), 3);
    }
    next_second();
    publish(&["2026q4-conagg", "2027q1-conag"]);
    let spring = follow(&first);
    assert!(whole(&spring));
    assert_eq!(spring.report, file("2027q1-conag"));
    assert_eq!(predecessor(&spring), winter.used.raw_digest);

    // A revision by hand that changes another source is another list. It starts from its own address, and its runs do
    // not count for the first list.
    let mut by_hand = first.clone();
    by_hand.frozen_at_utc = "2026-12-23T00:00:00Z".into();
    by_hand.revision = Some(RosterRevision {
        predecessor_sha256: freeze(&first).raw_digest,
        reason: "Other terms.".into(),
        plan_urls: Vec::new(),
        new_urls: Vec::new(),
    });
    by_hand.sources[2].terms_url = format!("{base}/list");
    freeze(&by_hand)
        .check_revises(&freeze(&first))
        .expect("a revision by hand");
    publish(&["2026q4-conagg", "2027q1-conag"]);
    let other = follow(&by_hand);
    assert!(whole(&other));
    assert_eq!(
        other.report,
        file("2026q4-conagg"),
        "one report after the other"
    );
    assert_eq!(predecessor(&other), freeze(&by_hand).raw_digest);
    assert_eq!(follow(&first).used, spring.used);

    // If the newest list cannot be read, the run starts again from the frozen one and says so. It loses an address that
    // the page still gives, and no source.
    let uri = MirrorCas::uri_for_digest(&spring.used.raw_digest);
    let (stored, _) = cas.path_for_uri(&uri).expect("a path");
    let aside = dir.path().join("aside");
    fs::rename(&stored, &aside).expect("aside");
    next_second();
    let output = start(&first, &["--follow-reports"]);
    fs::rename(&aside, &stored).expect("back");
    let said: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(output.status.code(), Some(5));
    assert!(said["report"]["not_followed"].is_string());
    assert_eq!(said["unavailable"], 0);
    let address = format!("{base}{}", file("2026q4-conagg"));
    assert_eq!(said["report"]["address"], address);
    next_second();
    let caught_up = follow(&first);
    assert!(whole(&caught_up));
    assert_eq!(caught_up.report, spring.report);

    // A list without the page is a mistake in the command, found before any request.
    let mut without = first.clone();
    without.sources.remove(1);
    assert_eq!(
        start(&without, &["--follow-reports"]).status.code(),
        Some(2)
    );
    assert!(asked().is_empty());
}

/// The daily unit starts with this list, which is a revision itself. The page is invented, its links look like the real
/// ones.
#[test]
fn the_daily_list_takes_the_next_report() {
    const AT: i64 = 1_806_000_000;
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../registries");
    let raw = fs::read(registries.join("m0_week1_mirror_r3.toml")).expect("the daily list");
    let daily = CaptureList::read(raw).expect("a list");
    let address = |list: &CaptureList, id: &str| {
        let source = list.frozen.roster.get(id).expect("a source");
        source.canonical_url.clone()
    };
    let now = address(&daily, REPORT);
    let next = now.replace("2026q3-conag", "2026q4-conagg");
    assert_ne!(now, next);
    let page = format!(r#"<a href="{now}">PDF</a> <a href="{next}">PDF</a>"#);

    let dir = TempDir::new().expect("temp dir");
    let cas = MirrorCas::new(dir.path().join("mirror"));
    let principal = ExecutionPrincipal::OsUser {
        username: "m".into(),
    };
    let config = MirrorConfig {
        mirror_user: Some("m".into()),
        ..MirrorConfig::default()
    };
    let stored = cas.put_bytes_verified(page.as_bytes(), &principal, &config);
    let (content, cas_uri) = stored.expect("stored");
    let unread = Digest::sha256(b"nobody reads this one");
    let receipt = MirrorReceipt {
        source_id: REPORT_LIST.into(),
        requested_url: address(&daily, REPORT_LIST),
        attempted_utc: AT,
        http_status: Some(200),
        outcome: MirrorOutcome::Live(AdmittedSnapshot {
            retrieved_url: address(&daily, REPORT_LIST),
            retrieved_utc: AT,
            raw_bytes: page.len() as u64,
            content_sha256: content.0,
            terms_sha256: unread.0,
            cas_uri,
            canary_receipt: unread,
            schema_receipt: unread,
        }),
    };
    cas.save_mirror_receipt(&receipt, &principal, &config)
        .expect("a receipt");
    let found = daily.with_next_report(&receipt, &cas, AT);
    let list = found.expect("a valid revision").expect("a newer report");
    assert_eq!(address(&list, REPORT), next);

    // The next run starts with the daily list again and finds the one that this run has used.
    let receipts = list.frozen.roster.sources.iter().map(|source| RunReceipt {
        source_id: source.source_id.clone(),
        receipt: unread,
    });
    cas.append_run(&list.raw, AT, AT, receipts.collect(), &principal, &config)
        .expect("a run");
    assert_eq!(daily.newest_used(&cas).expect("readable"), Some(list));
}

#[test]
fn no_payload_is_requested_before_its_terms_are_stored() {
    let (base, seen) = serve(&[
        ("/terms", 200, "terms"),
        ("/blocked", 403, "no"),
        ("/payload", 200, "payload"),
    ]);
    let dir = TempDir::new().expect("temp dir");
    let cas = MirrorCas::new(dir.path().join("mirror"));
    let fetch = |id: &str, terms: &str| {
        let mut source = entry(id);
        source.canonical_url = format!("{base}/payload");
        source.terms_url = format!("{base}{terms}");
        fetch_into(&cas, &source)
    };

    let held = fetch("held", "/blocked");
    let refusal = held.refusal.expect("held");
    assert_eq!(
        (refusal.refusal_code.as_str(), refusal.exit_code),
        ("FQUARRY-REF-255", 5)
    );
    assert!(matches!(
        held.receipt.outcome,
        MirrorOutcome::Unavailable {
            reason: MirrorFailure::TermsUnverified
        }
    ));
    let paths = |seen: &Mutex<Vec<(String, String)>>| -> Vec<String> {
        seen.lock()
            .expect("log")
            .iter()
            .map(|request| request.0.clone())
            .collect()
    };
    assert_eq!(paths(&seen), ["/blocked"], "the payload was not requested");

    let live = fetch("live", "/terms");
    assert!(live.refusal.is_none() && live.receipt.admitted_snapshot().is_some());
    assert_eq!(paths(&seen), ["/blocked", "/terms", "/payload"]);
    // This server is not a BLS host, so the configured contact string never reaches it.
    assert!(
        seen.lock()
            .expect("log")
            .iter()
            .all(|request| request.1 == GENERIC)
    );
}

#[test]
fn a_bls_answer_needs_a_series_with_data() {
    let answer = |series: &str| {
        format!(
            r#"{{"status":"REQUEST_SUCCEEDED","message":[],"Results":{{"series":[{series}]}}}}"#
        )
    };
    let check =
        |canary: &str, body: &str| run_canary_predicate("bls.ppi", canary, body.as_bytes(), 0);
    let data = r#""data":[{"year":"2026","period":"M11","value":"1"}]"#;
    for id in ["WPU1321", "PCU212312212312", "PCU212321212321"] {
        let body = answer(&format!(r#"{{"seriesID":"{id}",{data}}}"#));
        assert!(check("bls_ppi_active_series", &body).is_ok(), "{id}");
        assert!(check("bls_series_with_data", &body).is_ok(), "{id}");
    }
    let hollow = [
        answer(""),
        answer(r#"{"seriesID":"WPU1321"}"#),
        // What the service sends for a series it does not know.
        answer(r#"{"seriesID":"WPU1321","data":[]}"#),
        answer(&format!("{{{data}}}")),
        r#"{"status":"REQUEST_SUCCEEDED","Results":{}}"#.into(),
        r#"{"status":"REQUEST_NOT_PROCESSED","message":["daily threshold"],"Results":{}}"#.into(),
        "[]".into(),
    ];
    for body in &hollow {
        for canary in ["bls_ppi_active_series", "bls_series_with_data"] {
            assert!(check(canary, body).is_err(), "{canary}: {body}");
        }
    }
    for id in ["21231", "212311", "212313", "212319", "132101213"] {
        let body = answer(&format!(r#"{{"seriesID":"PCU{id}",{data}}}"#));
        let error = check("bls_ppi_active_series", &body).expect_err(id);
        assert_eq!(
            (error.refusal_code.as_str(), error.exit_code),
            ("FQUARRY-REF-255", 5)
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Whatever a revision changes, it reports exactly that, the other entries keep their bytes and the digest moves.
    #[test]
    fn unchanged_entries_keep_their_bytes(edits in prop::collection::vec(0u8..4, 1..40)) {
        prop_assume!(edits.iter().any(|edit| *edit > 0));
        let mut sources: Vec<_> = (0..edits.len()).map(|n| entry(&format!("source.{n:02}"))).collect();
        for source in &mut sources {
            source.dialect_id = "bls_api_json_v1".into();
        }
        let before = freeze(&roster(sources));
        let mut after = before.roster.clone();
        after.frozen_at_utc = "2026-12-23T00:00:00Z".into();
        after.revision = Some(RosterRevision {
            predecessor_sha256: before.raw_digest,
            reason: "Generated.".into(),
            plan_urls: Vec::new(),
            new_urls: Vec::new(),
        });
        for (source, edit) in after.sources.iter_mut().zip(&edits) {
            match edit {
                1 => source.guard_rule.push('.'),
                2 => source.expected_status = EndpointStatus::Unavailable,
                3 => source.canonical_url.push_str("SERIES01"),
                _ => {}
            }
        }
        let after = freeze(&after);
        prop_assert_ne!(after.raw_digest, before.raw_digest);
        let changes = after.check_revises(&before).expect("a valid revision");
        let bytes = |source: &RosterEntry| toml::to_string(source).expect("encode");
        for ((old, new), edit) in before.roster.sources.iter().zip(&after.roster.sources).zip(&edits) {
            prop_assert_eq!(bytes(old) == bytes(new), *edit == 0);
            prop_assert_eq!(changes.changed.contains(&new.source_id), *edit > 0);
        }
        prop_assert_eq!(changes.unchanged, edits.iter().filter(|edit| **edit == 0).count());
    }
}
