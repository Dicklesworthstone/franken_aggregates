#![forbid(unsafe_code)]
//! Synthetic protocol adversaries; these summaries are not source admission evidence.

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::{QuarantineReportWire, sha256_wire_digest};
use fquarry_wire::corpus::quarantine_worker::{
    MAX_WORKER_REPLY_BYTES, QUARANTINE_WORKER_SCHEMA, QuarantineWorkerRefusal,
    QuarantineWorkerReply, QuarantineWorkerRequest, QuarantineWorkerResult,
    QuarantineWorkerSummary, QuarantineZipWitness, decode_worker_reply,
};

fn example() -> QuarantineWorkerReply {
    let request = QuarantineWorkerRequest {
        schema: QUARANTINE_WORKER_SCHEMA.into(),
        source_id: "msha.mines".into(),
        dialect_id: "msha_pipe_zip_v1".into(),
        content_sha256: sha256_wire_digest(b"synthetic archive"),
        dialect_registry_sha256: sha256_wire_digest(b"synthetic registry"),
        check_pii: true,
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
