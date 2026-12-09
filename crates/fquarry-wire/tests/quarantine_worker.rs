#![forbid(unsafe_code)]
//! Synthetic protocol adversaries; these summaries are not source admission evidence.

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::{QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::corpus::quarantine_worker::{
    MAX_WORKER_REPLY_BYTES, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRefusal,
    QuarantineWorkerReply, QuarantineWorkerRequest, QuarantineWorkerResult,
    QuarantineWorkerSummary, QuarantineZipWitness, decode_worker_reply,
    Biff8WorkbookProvenance, WorkbookColumn, WorkbookProvenance, WorkbookSelection,
    decode_workbook_selection,
};

fn example() -> QuarantineWorkerReply {
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "msha.mines".into(),
        dialect_id: "msha_pipe_zip_v1".into(),
        content_sha256: sha256_wire_digest(b"synthetic archive"),
        dialect_registry_sha256: sha256_wire_digest(b"synthetic registry"),
        check_pii: true,
        workbook: None,
    };
    let mut report = QuarantineReportWire {
        source_id: request.source_id.clone(),
        dialect_id: request.dialect_id.clone(),
        rows_in: 1,
        rows_accepted: 1,
        rows_quarantined: 0,
        rows_excluded: 0,
        rows_dropped: 0,
        structural_subtotals_tagged: 0,
        duplicate_candidates_flagged: 0,
        pii_tokens_detected: 0,
        quarantine_sha256: WireDigest::parse_hex(&"0".repeat(64)).unwrap(),
    };
    report.quarantine_sha256 = report.compute_report_sha256().unwrap();
    let summary = QuarantineWorkerSummary {
        report,
        suppressed_cells_count: 0,
        accepted_tons_sum: "25".into(),
        parsed_ole2_biff8: false,
        zip_member: Some(QuarantineZipWitness {
            archive_sha256: request.content_sha256.clone(),
            member_sha256: sha256_wire_digest(b"synthetic member"),
            archive_bytes: 140,
            member_bytes: 20,
            archive_entries: 1,
        }),
        workbook: None,
        biff8_workbook: None,
    };
    QuarantineWorkerReply { request, result: QuarantineWorkerResult::Accepted { summary } }
}

fn summary(reply: &mut QuarantineWorkerReply) -> &mut QuarantineWorkerSummary {
    match &mut reply.result {
        QuarantineWorkerResult::Accepted { summary } => summary,
        _ => unreachable!(),
    }
}

#[test]
fn verified_summary_requires_exact_dispatch_and_observed_exit() {
    let reply = example();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(decode_worker_reply(&bytes, &reply.request, 0).unwrap(), reply);
    for changed in ["source", "dialect", "content", "registry", "pii"] {
        let mut expected = reply.request.clone();
        match changed {
            "source" => expected.source_id = "msha.hours".into(),
            "dialect" => expected.dialect_id = "another_dialect".into(),
            "content" => expected.content_sha256 = sha256_wire_digest(b"changed input"),
            "registry" => expected.dialect_registry_sha256 = sha256_wire_digest(b"changed registry"),
            _ => expected.check_pii = false,
        }
        assert!(decode_worker_reply(&bytes, &expected, 0).is_err(), "{changed}");
    }
    assert!(decode_worker_reply(&bytes, &reply.request, 8).is_err());
}

#[test]
fn forged_reports_fail_even_if_the_report_digest_is_recomputed() {
    for mutation in ["count", "drop", "pii", "scope", "digest", "total", "archive", "bound"] {
        let mut reply = example();
        let candidate = summary(&mut reply);
        match mutation {
            "count" => candidate.report.rows_quarantined = 1,
            "drop" => candidate.report.rows_dropped = 1,
            "pii" => candidate.report.pii_tokens_detected = 1,
            "scope" => candidate.report.source_id = "msha.hours".into(),
            "total" => candidate.accepted_tons_sum = "+25".into(),
            "archive" => candidate.zip_member.as_mut().unwrap().archive_sha256 = sha256_wire_digest(b"swapped"),
            "bound" => candidate.zip_member.as_mut().unwrap().archive_entries = 1025,
            _ => candidate.report.quarantine_sha256 = sha256_wire_digest(b"forged report"),
        }
        if mutation != "digest" {
            candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
        }
        let bytes = serde_json::to_vec(&reply).unwrap();
        assert!(decode_worker_reply(&bytes, &reply.request, 0).is_err(), "{mutation}");
    }
}

#[test]
fn refusal_is_bound_to_its_nonzero_exit_without_source_messages() {
    let mut reply = example();
    reply.result = QuarantineWorkerResult::Refused { refusal: QuarantineWorkerRefusal {
        code: "FQUARRY-REF-265".into(),
        exit_code: 7,
        guard: "G-DATA-CONF".into(),
        reason: "pii_residual_token_survived_quarantine".into(),
    }};
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(decode_worker_reply(&bytes, &reply.request, 7).unwrap(), reply);
    assert!(decode_worker_reply(&bytes, &reply.request, 0).is_err());
    let mut value = serde_json::to_value(&reply).unwrap();
    value["result"]["refusal"]["message"] = "private source text".into();
    assert!(decode_worker_reply(&serde_json::to_vec(&value).unwrap(), &reply.request, 7).is_err());
    value["result"]["refusal"].as_object_mut().unwrap().remove("message");
    value["result"]["refusal"]["reason"] = "private source text".into();
    assert!(decode_worker_reply(&serde_json::to_vec(&value).unwrap(), &reply.request, 7).is_err());
}

#[test]
fn duplicate_unknown_truncated_and_oversized_replies_refuse() {
    let reply = example();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert!(decode_worker_reply(&bytes[..bytes.len() - 1], &reply.request, 0).is_err());
    let text = String::from_utf8(bytes).unwrap();
    let duplicate = text.replacen("\"request\":", "\"request\":null,\"request\":", 1);
    assert!(decode_worker_reply(duplicate.as_bytes(), &reply.request, 0).is_err());
    let mut value = serde_json::to_value(&reply).unwrap();
    value["unexpected_rows"] = serde_json::json!(["raw source content"]);
    assert!(decode_worker_reply(&serde_json::to_vec(&value).unwrap(), &reply.request, 0).is_err());
    let oversized = vec![b' '; MAX_WORKER_REPLY_BYTES + 1];
    assert!(decode_worker_reply(&oversized, &reply.request, 0).is_err());
}

fn workbook_selection() -> WorkbookSelection {
    WorkbookSelection {
        sheet: "2025".into(), header_row: 4, first_data_row: 5, last_data_row: 5,
        columns: vec![
            WorkbookColumn { column: "A".into(), expected_header: "Permit".into(), output_header: "PERMIT".into() },
            WorkbookColumn { column: "B".into(), expected_header: "Total Tons Production".into(), output_header: "PRODUCTION_TONS".into() },
        ],
    }
}

fn workbook_reply() -> QuarantineWorkerReply {
    let mut reply = example();
    reply.request.workbook = Some(workbook_selection());
    let archive_sha256 = reply.request.content_sha256.clone();
    let candidate = summary(&mut reply);
    candidate.zip_member = None;
    candidate.workbook = Some(WorkbookProvenance {
        archive_sha256,
        worksheet_sha256: sha256_wire_digest(b"worksheet XML"),
        shared_strings_sha256: Some(sha256_wire_digest(b"shared strings XML")),
        expanded_xml_bytes: 2000,
        archive_entries: 6,
    });
    reply
}

#[test]
fn workbook_table_coordinates_are_explicit_ordered_and_bounded() {
    let selection = workbook_selection();
    assert_eq!(decode_workbook_selection(&serde_json::to_vec(&selection).unwrap()).unwrap(), selection);
    for coordinate in ["", "a", "A1", "$A", "AAAA", "XFE", "ZZZ"] {
        let mut invalid = selection.clone();
        invalid.columns[0].column = coordinate.into();
        assert!(invalid.validate().is_err(), "{coordinate}");
    }
    let mut last_column = selection.clone();
    last_column.columns[1].column = "XFD".into();
    assert_eq!(last_column.columns[1].column_index(), Some(16384));
    assert!(last_column.validate().is_ok());
    for mutation in ["reverse", "duplicate", "field", "empty", "header", "range", "past_sheet", "rows", "cells", "name", "encoding"] {
        let mut invalid = selection.clone();
        match mutation {
            "reverse" => invalid.columns.reverse(),
            "duplicate" => invalid.columns[1].column = "A".into(),
            "field" => invalid.columns[1].output_header = "permit".into(),
            "empty" => invalid.columns.clear(),
            "header" => invalid.header_row = invalid.first_data_row,
            "range" => invalid.first_data_row += 1,
            "past_sheet" => invalid.last_data_row = 1_048_577,
            "rows" => invalid.last_data_row = invalid.first_data_row + 250_000,
            "cells" => {
                invalid.last_data_row = invalid.first_data_row + 249_999;
                invalid.columns = ('A'..='I').map(|column| WorkbookColumn {
                    column: column.to_string(), expected_header: column.to_string(), output_header: column.to_string(),
                }).collect();
            }
            "name" => invalid.sheet = "year/2025".into(),
            _ => {
                invalid.columns = ('A'..='T').map(|column| WorkbookColumn {
                    column: column.to_string(), expected_header: "x".repeat(512), output_header: column.to_string(),
                }).collect();
            }
        }
        assert!(invalid.validate().is_err(), "{mutation}");
    }
}

#[test]
fn workbook_selection_json_rejects_unknown_and_duplicate_keys() {
    let bytes = serde_json::to_vec(&workbook_selection()).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let duplicate = text.replacen("\"sheet\":", "\"sheet\":\"2024\",\"sheet\":", 1);
    assert!(decode_workbook_selection(duplicate.as_bytes()).is_err());
    let mut value = serde_json::to_value(workbook_selection()).unwrap();
    value["guess_headers"] = true.into();
    assert!(decode_workbook_selection(&serde_json::to_vec(&value).unwrap()).is_err());
}

#[test]
fn workbook_reply_binds_the_sheet_range_mapping_and_extraction() {
    let reply = workbook_reply();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(decode_worker_reply(&bytes, &reply.request, 0).unwrap(), reply);
    for change in ["sheet", "range", "header", "mapping"] {
        let mut expected = reply.request.clone();
        let selection = expected.workbook.as_mut().unwrap();
        match change {
            "sheet" => selection.sheet = "2024".into(),
            "range" => selection.last_data_row += 1,
            "header" => selection.header_row -= 1,
            _ => selection.columns[1].output_header = "HOURS".into(),
        }
        assert!(decode_worker_reply(&bytes, &expected, 0).is_err(), "{change}");
    }
    for change in ["missing", "archive", "worksheet", "strings", "bytes", "entries", "ole2", "rows"] {
        let mut invalid = reply.clone();
        let candidate = summary(&mut invalid);
        match change {
            "missing" => candidate.workbook = None,
            "archive" => candidate.workbook.as_mut().unwrap().archive_sha256 = sha256_wire_digest(b"other archive"),
            "worksheet" => candidate.workbook.as_mut().unwrap().worksheet_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap(),
            "strings" => candidate.workbook.as_mut().unwrap().shared_strings_sha256 = Some(WireDigest::parse_hex(&"0".repeat(64)).unwrap()),
            "bytes" => candidate.workbook.as_mut().unwrap().expanded_xml_bytes = 128 * 1024 * 1024 + 1,
            "entries" => candidate.workbook.as_mut().unwrap().archive_entries = 1025,
            "ole2" => candidate.parsed_ole2_biff8 = true,
            _ => {
                candidate.report.rows_in = 2;
                candidate.report.rows_accepted = 2;
                candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
            }
        }
        assert!(decode_worker_reply(&serde_json::to_vec(&invalid).unwrap(), &reply.request, 0).is_err(), "{change}");
    }
    let mut unexpected = reply.clone();
    unexpected.request.workbook = None;
    assert!(decode_worker_reply(&serde_json::to_vec(&unexpected).unwrap(), &unexpected.request, 0).is_err());
}

fn biff8_reply() -> QuarantineWorkerReply {
    let mut reply = example();
    reply.request.workbook = Some(workbook_selection());
    let container_sha256 = reply.request.content_sha256.clone();
    let candidate = summary(&mut reply);
    candidate.zip_member = None;
    candidate.parsed_ole2_biff8 = true;
    candidate.biff8_workbook = Some(Biff8WorkbookProvenance {
        container_sha256,
        workbook_stream_sha256: sha256_wire_digest(b"native Workbook stream"),
        worksheet_sha256: sha256_wire_digest(b"selected BIFF8 worksheet"),
        workbook_stream_bytes: 4096,
        container_sectors: 12,
        records_scanned: 8,
    });
    reply
}

#[test]
fn native_biff8_reply_requires_exclusive_bound_stream_evidence() {
    let reply = biff8_reply();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(decode_worker_reply(&bytes, &reply.request, 0).unwrap(), reply);
    for change in ["missing", "container", "stream", "worksheet", "empty_stream", "large_stream", "physical_size", "no_sectors", "sectors", "no_records", "records", "impossible_records", "flag", "xlsx", "zip", "rows"] {
        let mut invalid = reply.clone();
        let candidate = summary(&mut invalid);
        let native = candidate.biff8_workbook.as_mut().unwrap();
        match change {
            "missing" => candidate.biff8_workbook = None,
            "container" => native.container_sha256 = sha256_wire_digest(b"swapped container"),
            "stream" => native.workbook_stream_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap(),
            "worksheet" => native.worksheet_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap(),
            "empty_stream" => native.workbook_stream_bytes = 0,
            "large_stream" => native.workbook_stream_bytes = 32 * 1024 * 1024 + 1,
            "physical_size" => native.container_sectors = 1,
            "no_sectors" => native.container_sectors = 0,
            "sectors" => native.container_sectors = 64 * 1024 * 1024 / 512,
            "no_records" => native.records_scanned = 0,
            "records" => native.records_scanned = 1_000_001,
            "impossible_records" => native.records_scanned = 1025,
            "flag" => candidate.parsed_ole2_biff8 = false,
            "xlsx" => candidate.workbook = summary(&mut workbook_reply()).workbook.clone(),
            "zip" => candidate.zip_member = summary(&mut example()).zip_member.clone(),
            _ => {
                candidate.report.rows_in = 2;
                candidate.report.rows_accepted = 2;
                candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
            }
        }
        assert!(decode_worker_reply(&serde_json::to_vec(&invalid).unwrap(), &reply.request, 0).is_err(), "{change}");
    }
}

#[test]
fn biff8_selection_cannot_exceed_native_coordinates_or_omit_scope() {
    for change in ["row", "column", "selection"] {
        let mut reply = biff8_reply();
        match change {
            "row" => {
                let selection = reply.request.workbook.as_mut().unwrap();
                selection.header_row = 65_536;
                selection.first_data_row = 65_537;
                selection.last_data_row = 65_537;
            }
            "column" => reply.request.workbook.as_mut().unwrap().columns[1].column = "IW".into(),
            _ => reply.request.workbook = None,
        }
        assert!(decode_worker_reply(&serde_json::to_vec(&reply).unwrap(), &reply.request, 0).is_err(), "{change}");
    }
    let mut fixture = example();
    summary(&mut fixture).zip_member = None;
    let bytes = serde_json::to_vec(&fixture).unwrap();
    assert!(decode_worker_reply(&bytes, &fixture.request, 0).is_ok());
    summary(&mut fixture).parsed_ole2_biff8 = true;
    assert!(decode_worker_reply(&serde_json::to_vec(&fixture).unwrap(), &fixture.request, 0).is_err());
}
