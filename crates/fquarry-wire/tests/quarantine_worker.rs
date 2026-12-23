#![forbid(unsafe_code)]
//! Synthetic protocol adversaries; these summaries are not source admission evidence.

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::quarantine_worker::{
    Biff8WorkbookProvenance, JsonTableColumn, JsonTableProvenance, JsonTableSelection,
    JsonTableShape, MAX_JSON_TABLE_SELECTION_BYTES, MAX_REPEATED_TABLES, MAX_WORKER_REPLY_BYTES,
    PrintedSubtotal, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRefusal, QuarantineWorkerReply,
    QuarantineWorkerRequest, QuarantineWorkerResult, QuarantineWorkerSummary, QuarantineZipWitness,
    RepeatedTables, RepeatedTablesReport, TableSubtotal, UnescapedQuotingWitness,
    WORKER_REPLY_BUDGET, WorkbookColumn, WorkbookProvenance, WorkbookSelection,
    decode_json_table_selection, decode_workbook_selection, decode_worker_reply,
};
use fquarry_wire::corpus::{QuarantineReportWire, sha256_wire_digest};

fn example() -> QuarantineWorkerReply {
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "msha.mines".into(),
        dialect_id: "msha_pipe_zip_v1".into(),
        content_sha256: sha256_wire_digest(b"synthetic archive"),
        dialect_registry_sha256: sha256_wire_digest(b"synthetic registry"),
        check_pii: true,
        workbook: None,
        json_table: None,
        pdf_table: None,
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
        json_table: None,
        pdf_table: None,
        unescaped_quoting: None,
    };
    QuarantineWorkerReply {
        request,
        result: QuarantineWorkerResult::Accepted {
            summary: Box::new(summary),
        },
    }
}

fn summary(reply: &mut QuarantineWorkerReply) -> &mut QuarantineWorkerSummary {
    match &mut reply.result {
        QuarantineWorkerResult::Accepted { summary } => summary,
        _ => unreachable!(),
    }
}

#[test]
fn rejoined_cells_must_match_the_member_or_the_plain_file() {
    let decodes = |reply: &QuarantineWorkerReply| {
        let bytes = serde_json::to_vec(reply).unwrap();
        decode_worker_reply(&bytes, &reply.request, 0).is_ok()
    };
    let witness = |of: &[u8]| {
        Some(UnescapedQuotingWitness {
            cells_with_inner_quotes: 3,
            rejoined_sha256: sha256_wire_digest(of),
        })
    };
    let mut zipped = example();
    summary(&mut zipped).unescaped_quoting = witness(b"synthetic member");
    assert!(decodes(&zipped));
    summary(&mut zipped).unescaped_quoting = witness(b"synthetic archive");
    assert!(!decodes(&zipped));

    let mut plain = example();
    summary(&mut plain).zip_member = None;
    summary(&mut plain).unescaped_quoting = witness(b"synthetic archive");
    assert!(decodes(&plain));
    summary(&mut plain).unescaped_quoting = witness(b"synthetic member");
    assert!(!decodes(&plain));
}

#[test]
fn verified_summary_requires_exact_dispatch_and_observed_exit() {
    let reply = example();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(
        decode_worker_reply(&bytes, &reply.request, 0).unwrap(),
        reply
    );
    for changed in ["source", "dialect", "content", "registry", "pii"] {
        let mut expected = reply.request.clone();
        match changed {
            "source" => expected.source_id = "msha.hours".into(),
            "dialect" => expected.dialect_id = "another_dialect".into(),
            "content" => expected.content_sha256 = sha256_wire_digest(b"changed input"),
            "registry" => {
                expected.dialect_registry_sha256 = sha256_wire_digest(b"changed registry")
            }
            _ => expected.check_pii = false,
        }
        assert!(
            decode_worker_reply(&bytes, &expected, 0).is_err(),
            "{changed}"
        );
    }
    assert!(decode_worker_reply(&bytes, &reply.request, 8).is_err());
}

#[test]
fn forged_reports_fail_even_if_the_report_digest_is_recomputed() {
    for mutation in [
        "count", "drop", "pii", "scope", "digest", "total", "archive", "bound",
    ] {
        let mut reply = example();
        let candidate = summary(&mut reply);
        match mutation {
            "count" => candidate.report.rows_quarantined = 1,
            "drop" => candidate.report.rows_dropped = 1,
            "pii" => candidate.report.pii_tokens_detected = 1,
            "scope" => candidate.report.source_id = "msha.hours".into(),
            "total" => candidate.accepted_tons_sum = "+25".into(),
            "archive" => {
                candidate.zip_member.as_mut().unwrap().archive_sha256 =
                    sha256_wire_digest(b"swapped")
            }
            "bound" => candidate.zip_member.as_mut().unwrap().archive_entries = 1025,
            _ => candidate.report.quarantine_sha256 = sha256_wire_digest(b"forged report"),
        }
        if mutation != "digest" {
            candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
        }
        let bytes = serde_json::to_vec(&reply).unwrap();
        assert!(
            decode_worker_reply(&bytes, &reply.request, 0).is_err(),
            "{mutation}"
        );
    }
}

#[test]
fn refusal_is_bound_to_its_nonzero_exit_without_source_messages() {
    let mut reply = example();
    reply.result = QuarantineWorkerResult::Refused {
        refusal: QuarantineWorkerRefusal {
            code: "FQUARRY-REF-265".into(),
            exit_code: 7,
            guard: "G-DATA-CONF".into(),
            reason: "pii_residual_token_survived_quarantine".into(),
            margins: None,
        },
    };
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(
        decode_worker_reply(&bytes, &reply.request, 7).unwrap(),
        reply
    );
    assert!(decode_worker_reply(&bytes, &reply.request, 0).is_err());
    let mut value = serde_json::to_value(&reply).unwrap();
    value["result"]["refusal"]["message"] = "private source text".into();
    assert!(decode_worker_reply(&serde_json::to_vec(&value).unwrap(), &reply.request, 7).is_err());
    value["result"]["refusal"]
        .as_object_mut()
        .unwrap()
        .remove("message");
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
        sheet: "2025".into(),
        header_row: 4,
        first_data_row: 5,
        last_data_row: 5,
        columns: vec![
            WorkbookColumn {
                column: "A".into(),
                expected_header: "Permit".into(),
                output_header: "PERMIT".into(),
            },
            WorkbookColumn {
                column: "B".into(),
                expected_header: "Total Tons Production".into(),
                output_header: "PRODUCTION_TONS".into(),
            },
        ],
        repeated_tables: None,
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
        repeated_tables: None,
    });
    reply
}

/// Rows 3 to 10: title, header, two data rows, subtotal, header, one data row, subtotal. The first
/// subtotal prints 100 for rows of 100 and 200.
fn repeated_tables_reply() -> QuarantineWorkerReply {
    let mut reply = workbook_reply();
    let selection = reply.request.workbook.as_mut().unwrap();
    selection.last_data_row = 10;
    selection.repeated_tables = Some(RepeatedTables {
        first_row: 3,
        key_column: "PERMIT".into(),
        total_column: "PRODUCTION_TONS".into(),
        continued_columns: Vec::new(),
        title_column: Some("COUNTY".into()),
        subtotal_required: true,
        grand_total_row: Some(12),
    });
    let table = |header_row, data_rows, sum: &str, printed: &str, difference: &str, row| {
        let subtotal = PrintedSubtotal {
            row,
            printed: printed.into(),
            difference: difference.into(),
            formula_rows: Some((header_row + 1, row - 1)),
        };
        TableSubtotal {
            header_row,
            data_rows,
            row_sum: sum.into(),
            subtotal: Some(subtotal),
        }
    };
    let candidate = summary(&mut reply);
    candidate.accepted_tons_sum = "700".into();
    candidate.report.rows_in = 3;
    candidate.report.rows_accepted = 3;
    candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
    candidate.workbook.as_mut().unwrap().repeated_tables = Some(RepeatedTablesReport {
        tables: vec![
            table(4, 2, "300", "100", "200", 7),
            table(8, 1, "400", "400", "0", 10),
        ],
        title_rows: 1,
        continued_rows: 0,
        blank_rows: 0,
        printed_grand_total: Some("500".into()),
    });
    reply
}

#[test]
fn repeated_table_selections_name_their_columns_and_rows() {
    let valid = repeated_tables_reply().request.workbook.unwrap();
    assert!(valid.validate().is_ok());
    let refused = |change: fn(&mut WorkbookSelection, &mut RepeatedTables)| {
        let mut selection = valid.clone();
        let mut repeated = selection.repeated_tables.take().unwrap();
        change(&mut selection, &mut repeated);
        selection.repeated_tables = Some(repeated);
        selection.validate().is_err()
    };
    assert!(refused(|_, r| r.first_row = 0));
    assert!(refused(|_, r| r.first_row = 5));
    assert!(refused(|s, _| s.first_data_row = 6));
    assert!(refused(|_, r| r.key_column = "Permit".into()));
    assert!(refused(|_, r| r.total_column = r.key_column.clone()));
    assert!(refused(|_, r| r.continued_columns = vec!["PERMIT".into()]));
    assert!(refused(|_, r| r.continued_columns = vec!["MINERAL".into()]));
    assert!(refused(|_, r| r.title_column = Some("permit".into())));
    assert!(refused(|_, r| r.title_column = Some(String::new())));
    assert!(refused(|_, r| r.grand_total_row = Some(10)));
    assert!(refused(|_, r| r.grand_total_row = Some(1_048_577)));
}

#[test]
fn repeated_table_reports_must_agree_with_themselves_and_their_selection() {
    let decodes = |reply: &QuarantineWorkerReply| {
        let bytes = serde_json::to_vec(reply).unwrap();
        decode_worker_reply(&bytes, &reply.request, 0).is_ok()
    };
    assert!(decodes(&repeated_tables_reply()));
    let refused = |change: fn(&mut RepeatedTablesReport)| {
        let mut reply = repeated_tables_reply();
        let workbook = summary(&mut reply).workbook.as_mut().unwrap();
        change(workbook.repeated_tables.as_mut().unwrap());
        !decodes(&reply)
    };
    // A difference that was hidden, and one that was made up.
    assert!(refused(|r| r.tables[0]
        .subtotal
        .as_mut()
        .unwrap()
        .difference = "0".into()));
    assert!(refused(|r| r.tables[1]
        .subtotal
        .as_mut()
        .unwrap()
        .printed = "399".into()));
    // Rows lost, counted twice or out of place.
    assert!(refused(|r| r.title_rows = 0));
    assert!(refused(|r| r.blank_rows = u64::MAX));
    assert!(refused(|r| r.tables[0].data_rows = 1));
    assert!(refused(|r| r.tables[1].header_row = 6));
    assert!(refused(|r| r.tables[0].header_row = 3));
    assert!(refused(|r| r.tables[1].subtotal.as_mut().unwrap().row = 11));
    assert!(refused(|r| {
        r.tables.pop();
    }));
    // Something the selection asked for is missing.
    assert!(refused(|r| r.tables[1].subtotal = None));
    assert!(refused(|r| r.printed_grand_total = None));
    assert!(refused(|r| r.printed_grand_total = Some("0500".into())));

    let mut ignored = repeated_tables_reply();
    let workbook = summary(&mut ignored).workbook.as_mut().unwrap();
    workbook.repeated_tables = None;
    assert!(!decodes(&ignored));
    let mut unasked = repeated_tables_reply();
    let selection = unasked.request.workbook.as_mut().unwrap();
    selection.repeated_tables = None;
    assert!(!decodes(&unasked));
}

#[test]
fn the_largest_repeated_table_report_fits_the_reply_budget() {
    let mut reply = repeated_tables_reply();
    let tables = MAX_REPEATED_TABLES as u32;
    let selection = reply.request.workbook.as_mut().unwrap();
    selection.last_data_row = 3 + 3 * tables;
    let repeated = selection.repeated_tables.as_mut().unwrap();
    repeated.grand_total_row = Some(4 + 3 * tables);
    let candidate = summary(&mut reply);
    candidate.report.rows_in = u64::from(tables);
    candidate.report.rows_accepted = u64::from(tables);
    candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
    let workbook = candidate.workbook.as_mut().unwrap();
    let found = workbook.repeated_tables.as_mut().unwrap();
    let mut table = found.tables[0].clone();
    table.data_rows = 1;
    table.row_sum = "123456789012".into();
    found.tables = (0..tables)
        .map(|index| {
            let mut table = table.clone();
            table.header_row = 4 + 3 * index;
            let subtotal = table.subtotal.as_mut().unwrap();
            subtotal.row = 6 + 3 * index;
            subtotal.printed = "0".into();
            subtotal.difference = "123456789012".into();
            subtotal.formula_rows = Some((5 + 3 * index, 5 + 3 * index));
            table
        })
        .collect();
    let bytes = fquarry_wire::canonical::to_jcs_bytes(&reply, WORKER_REPLY_BUDGET).unwrap();
    assert!(decode_worker_reply(&bytes, &reply.request, 0).is_ok());
}

#[test]
fn workbook_table_coordinates_are_explicit_ordered_and_bounded() {
    let selection = workbook_selection();
    assert_eq!(
        decode_workbook_selection(&serde_json::to_vec(&selection).unwrap()).unwrap(),
        selection
    );
    for coordinate in ["", "a", "A1", "$A", "AAAA", "XFE", "ZZZ"] {
        let mut invalid = selection.clone();
        invalid.columns[0].column = coordinate.into();
        assert!(invalid.validate().is_err(), "{coordinate}");
    }
    let mut last_column = selection.clone();
    last_column.columns[1].column = "XFD".into();
    assert_eq!(last_column.columns[1].column_index(), Some(16384));
    assert!(last_column.validate().is_ok());
    for mutation in [
        "reverse",
        "duplicate",
        "field",
        "empty",
        "header",
        "range",
        "past_sheet",
        "rows",
        "cells",
        "name",
        "encoding",
    ] {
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
                invalid.columns = ('A'..='I')
                    .map(|column| WorkbookColumn {
                        column: column.to_string(),
                        expected_header: column.to_string(),
                        output_header: column.to_string(),
                    })
                    .collect();
            }
            "name" => invalid.sheet = "year/2025".into(),
            _ => {
                invalid.columns = ('A'..='T')
                    .map(|column| WorkbookColumn {
                        column: column.to_string(),
                        expected_header: "x".repeat(512),
                        output_header: column.to_string(),
                    })
                    .collect();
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
    assert_eq!(
        decode_worker_reply(&bytes, &reply.request, 0).unwrap(),
        reply
    );
    for change in ["sheet", "range", "header", "mapping"] {
        let mut expected = reply.request.clone();
        let selection = expected.workbook.as_mut().unwrap();
        match change {
            "sheet" => selection.sheet = "2024".into(),
            "range" => selection.last_data_row += 1,
            "header" => selection.header_row -= 1,
            _ => selection.columns[1].output_header = "HOURS".into(),
        }
        assert!(
            decode_worker_reply(&bytes, &expected, 0).is_err(),
            "{change}"
        );
    }
    for change in [
        "missing",
        "archive",
        "worksheet",
        "strings",
        "bytes",
        "entries",
        "ole2",
        "rows",
    ] {
        let mut invalid = reply.clone();
        let candidate = summary(&mut invalid);
        match change {
            "missing" => candidate.workbook = None,
            "archive" => {
                candidate.workbook.as_mut().unwrap().archive_sha256 =
                    sha256_wire_digest(b"other archive")
            }
            "worksheet" => {
                candidate.workbook.as_mut().unwrap().worksheet_sha256 =
                    WireDigest::parse_hex(&"0".repeat(64)).unwrap()
            }
            "strings" => {
                candidate.workbook.as_mut().unwrap().shared_strings_sha256 =
                    Some(WireDigest::parse_hex(&"0".repeat(64)).unwrap())
            }
            "bytes" => {
                candidate.workbook.as_mut().unwrap().expanded_xml_bytes = 128 * 1024 * 1024 + 1
            }
            "entries" => candidate.workbook.as_mut().unwrap().archive_entries = 1025,
            "ole2" => candidate.parsed_ole2_biff8 = true,
            _ => {
                candidate.report.rows_in = 2;
                candidate.report.rows_accepted = 2;
                candidate.report.quarantine_sha256 =
                    candidate.report.compute_report_sha256().unwrap();
            }
        }
        assert!(
            decode_worker_reply(&serde_json::to_vec(&invalid).unwrap(), &reply.request, 0).is_err(),
            "{change}"
        );
    }
    let mut unexpected = reply.clone();
    unexpected.request.workbook = None;
    assert!(
        decode_worker_reply(
            &serde_json::to_vec(&unexpected).unwrap(),
            &unexpected.request,
            0
        )
        .is_err()
    );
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
    assert_eq!(
        decode_worker_reply(&bytes, &reply.request, 0).unwrap(),
        reply
    );
    for change in [
        "missing",
        "container",
        "stream",
        "worksheet",
        "empty_stream",
        "large_stream",
        "physical_size",
        "no_sectors",
        "sectors",
        "no_records",
        "records",
        "impossible_records",
        "flag",
        "xlsx",
        "zip",
        "rows",
    ] {
        let mut invalid = reply.clone();
        let candidate = summary(&mut invalid);
        let native = candidate.biff8_workbook.as_mut().unwrap();
        match change {
            "missing" => candidate.biff8_workbook = None,
            "container" => native.container_sha256 = sha256_wire_digest(b"swapped container"),
            "stream" => {
                native.workbook_stream_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap()
            }
            "worksheet" => {
                native.worksheet_sha256 = WireDigest::parse_hex(&"0".repeat(64)).unwrap()
            }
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
                candidate.report.quarantine_sha256 =
                    candidate.report.compute_report_sha256().unwrap();
            }
        }
        assert!(
            decode_worker_reply(&serde_json::to_vec(&invalid).unwrap(), &reply.request, 0).is_err(),
            "{change}"
        );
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
        assert!(
            decode_worker_reply(&serde_json::to_vec(&reply).unwrap(), &reply.request, 0).is_err(),
            "{change}"
        );
    }
    let mut fixture = example();
    summary(&mut fixture).zip_member = None;
    let bytes = serde_json::to_vec(&fixture).unwrap();
    assert!(decode_worker_reply(&bytes, &fixture.request, 0).is_ok());
    summary(&mut fixture).parsed_ole2_biff8 = true;
    assert!(
        decode_worker_reply(&serde_json::to_vec(&fixture).unwrap(), &fixture.request, 0).is_err()
    );
}

fn json_selection() -> JsonTableSelection {
    JsonTableSelection {
        pointer: "/records".into(),
        shape: JsonTableShape::RecordArray,
        columns: vec![
            JsonTableColumn {
                field: "id".into(),
                output_header: "ID".into(),
            },
            JsonTableColumn {
                field: "quantity".into(),
                output_header: "TONS".into(),
            },
        ],
    }
}

fn json_reply() -> QuarantineWorkerReply {
    let mut reply = example();
    reply.request.source_id = "tceq.apo".into();
    reply.request.dialect_id = "tceq_nc_permit_json_v1".into();
    reply.request.json_table = Some(json_selection());
    let document_sha256 = reply.request.content_sha256.clone();
    let source_id = reply.request.source_id.clone();
    let dialect_id = reply.request.dialect_id.clone();
    let candidate = summary(&mut reply);
    candidate.report.source_id = source_id;
    candidate.report.dialect_id = dialect_id;
    candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
    candidate.zip_member = None;
    candidate.json_table = Some(JsonTableProvenance {
        document_sha256,
        selected_rows: 1,
        selected_columns: 2,
        null_cells: 0,
    });
    reply
}

#[test]
fn json_selection_accepts_explicit_rfc6901_scope_and_every_shape() {
    for pointer in ["", "/", "/records", "/a~1b/~0/0", "/tilde~01"] {
        for shape in [
            JsonTableShape::RecordArray,
            JsonTableShape::ArcgisFeatureSet,
            JsonTableShape::BlsSeries,
        ] {
            let mut selection = json_selection();
            selection.pointer = pointer.into();
            selection.shape = shape;
            let bytes = serde_json::to_vec(&selection).unwrap();
            assert_eq!(decode_json_table_selection(&bytes).unwrap(), selection);
        }
    }
    let mut selection = json_selection();
    selection.columns[1].field = "ID".into();
    // Native JSON keys are case-sensitive; output headers follow quarantine identity rules.
    assert!(selection.validate().is_ok());
}

#[test]
fn json_selection_rejects_ambiguous_identity_and_encoding_budgets() {
    for pointer in [
        "records",
        "#/records",
        "/bad~",
        "/bad~2",
        "/bad~~0",
        "/bad\nkey",
    ] {
        let mut selection = json_selection();
        selection.pointer = pointer.into();
        assert!(selection.validate().is_err(), "{pointer:?}");
    }
    for change in [
        "pointer_bytes",
        "pointer_depth",
        "empty",
        "columns",
        "field_duplicate",
        "field_empty",
        "field_space",
        "field_control",
        "field_length",
        "output_duplicate",
        "output_empty",
        "output_space",
        "output_control",
        "output_length",
        "encoding",
    ] {
        let mut selection = json_selection();
        match change {
            "pointer_bytes" => selection.pointer = format!("/{}", "x".repeat(1024)),
            "pointer_depth" => selection.pointer = "/a".repeat(65),
            "empty" => selection.columns.clear(),
            "columns" => {
                selection.columns = (0..257)
                    .map(|index| JsonTableColumn {
                        field: format!("f{index}"),
                        output_header: format!("F{index}"),
                    })
                    .collect()
            }
            "field_duplicate" => selection.columns[1].field = "id".into(),
            "field_empty" => selection.columns[0].field.clear(),
            "field_space" => selection.columns[0].field = " id".into(),
            "field_control" => selection.columns[0].field = "id\0".into(),
            "field_length" => selection.columns[0].field = "x".repeat(513),
            "output_duplicate" => selection.columns[1].output_header = "id".into(),
            "output_empty" => selection.columns[0].output_header.clear(),
            "output_space" => selection.columns[0].output_header = "ID ".into(),
            "output_control" => selection.columns[0].output_header = "ID\n".into(),
            "output_length" => selection.columns[0].output_header = "X".repeat(129),
            _ => {
                selection.columns = (0..20)
                    .map(|index| JsonTableColumn {
                        field: format!("{index:02}{}", "x".repeat(510)),
                        output_header: format!("F{index}"),
                    })
                    .collect()
            }
        }
        assert!(selection.validate().is_err(), "{change}");
    }
    assert!(decode_json_table_selection(&vec![b' '; MAX_JSON_TABLE_SELECTION_BYTES + 1]).is_err());
}

#[test]
fn json_selection_rejects_duplicate_unknown_and_conflicting_fields() {
    let selection = json_selection();
    let text = serde_json::to_string(&selection).unwrap();
    let duplicate = text.replacen("\"pointer\":", "\"pointer\":\"\",\"pointer\":", 1);
    assert!(decode_json_table_selection(duplicate.as_bytes()).is_err());
    for change in ["root_unknown", "column_unknown", "shape"] {
        let mut value = serde_json::to_value(&selection).unwrap();
        match change {
            "root_unknown" => value["guess_headers"] = true.into(),
            "column_unknown" => value["columns"][0]["guess_type"] = true.into(),
            _ => value["shape"] = "automatic".into(),
        }
        assert!(
            decode_json_table_selection(&serde_json::to_vec(&value).unwrap()).is_err(),
            "{change}"
        );
    }
    let mut request = json_reply().request;
    request.workbook = Some(workbook_selection());
    assert!(request.validate().is_err());
}

#[test]
fn json_reply_binds_the_complete_selection_and_document_counts() {
    let reply = json_reply();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert_eq!(
        decode_worker_reply(&bytes, &reply.request, 0).unwrap(),
        reply
    );
    for change in ["pointer", "shape", "field", "output", "order", "selection"] {
        let mut expected = reply.request.clone();
        let selection = expected.json_table.as_mut().unwrap();
        match change {
            "pointer" => selection.pointer = "/other_records".into(),
            "shape" => selection.shape = JsonTableShape::ArcgisFeatureSet,
            "field" => selection.columns[0].field = "permit_id".into(),
            "output" => selection.columns[1].output_header = "HOURS".into(),
            "order" => selection.columns.reverse(),
            _ => expected.json_table = None,
        }
        assert!(
            decode_worker_reply(&bytes, &expected, 0).is_err(),
            "{change}"
        );
    }
    for change in [
        "missing",
        "digest",
        "rows",
        "columns",
        "nulls",
        "large_rows",
        "overflow",
        "zip",
        "xlsx",
        "biff8",
        "flag",
    ] {
        let mut invalid = reply.clone();
        let candidate = summary(&mut invalid);
        let table = candidate.json_table.as_mut().unwrap();
        match change {
            "missing" => candidate.json_table = None,
            "digest" => table.document_sha256 = sha256_wire_digest(b"different document"),
            "rows" => table.selected_rows += 1,
            "columns" => table.selected_columns += 1,
            "nulls" => table.null_cells = 3,
            "large_rows" => {
                table.selected_rows = 250_001;
                candidate.report.rows_in = 250_001;
                candidate.report.rows_accepted = 250_001;
            }
            "overflow" => {
                table.selected_rows = u64::MAX;
                table.selected_columns = u64::MAX;
            }
            "zip" => candidate.zip_member = summary(&mut example()).zip_member.clone(),
            "xlsx" => candidate.workbook = summary(&mut workbook_reply()).workbook.clone(),
            "biff8" => {
                candidate.biff8_workbook = summary(&mut biff8_reply()).biff8_workbook.clone();
                candidate.parsed_ole2_biff8 = true;
            }
            _ => candidate.parsed_ole2_biff8 = true,
        }
        candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
        assert!(
            decode_worker_reply(&serde_json::to_vec(&invalid).unwrap(), &reply.request, 0).is_err(),
            "{change}"
        );
    }
    let mut unexpected = reply;
    unexpected.request.json_table = None;
    assert!(
        decode_worker_reply(
            &serde_json::to_vec(&unexpected).unwrap(),
            &unexpected.request,
            0
        )
        .is_err()
    );
}

#[test]
fn json_reply_accepts_empty_tables_and_enforces_selected_cell_budget() {
    let mut empty = json_reply();
    let candidate = summary(&mut empty);
    candidate.report.rows_in = 0;
    candidate.report.rows_accepted = 0;
    candidate.accepted_tons_sum = "0".into();
    candidate.json_table.as_mut().unwrap().selected_rows = 0;
    candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
    assert!(decode_worker_reply(&serde_json::to_vec(&empty).unwrap(), &empty.request, 0).is_ok());
    summary(&mut empty).json_table.as_mut().unwrap().null_cells = 1;
    assert!(decode_worker_reply(&serde_json::to_vec(&empty).unwrap(), &empty.request, 0).is_err());

    for columns in [8, 9] {
        let mut reply = json_reply();
        reply.request.json_table.as_mut().unwrap().columns = (0..columns)
            .map(|index| JsonTableColumn {
                field: format!("f{index}"),
                output_header: format!("F{index}"),
            })
            .collect();
        let candidate = summary(&mut reply);
        candidate.report.rows_in = 250_000;
        candidate.report.rows_accepted = 250_000;
        candidate.report.quarantine_sha256 = candidate.report.compute_report_sha256().unwrap();
        let table = candidate.json_table.as_mut().unwrap();
        table.selected_rows = 250_000;
        table.selected_columns = columns;
        // DERIVATION: 250,000 * 8 = 2,000,000 permitted cells; 9 columns exceeds it.
        assert_eq!(
            decode_worker_reply(&serde_json::to_vec(&reply).unwrap(), &reply.request, 0).is_ok(),
            columns == 8
        );
    }
}

#[test]
fn old_worker_replies_omit_optional_json_fields_and_still_decode() {
    let reply = example();
    let bytes = serde_json::to_vec(&reply).unwrap();
    assert!(
        !String::from_utf8(bytes.clone())
            .unwrap()
            .contains("json_table")
    );
    assert_eq!(
        decode_worker_reply(&bytes, &reply.request, 0).unwrap(),
        reply
    );
}
