//! `BD-056` (WP-31) — Operator data-access package unit tests, join-key
//! resolution tests, zero-PII hygiene checks, negative controls, and
//! 0..=10,000-row quarantine conservation property tests.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use fquarry_ingest::dialect::partner::{
    PARTNER_EXPORT_SCHEMAS, PARTNER_JOIN_KEY_RULES, synthetic_partner_dialect_rows,
    verify_no_personal_data_markers, verify_partner_join_keys,
};
use fquarry_ingest::dialect::{ALLOWED_SUBTOTAL_RULES, DialectRegistryFile};
use fquarry_ingest::quarantine::{
    AbsenceReason, CellValue, QuarantineOptions, RowDisposition, quarantine_bytes,
};
use fquarry_ingest::{FQUARRY_REF_254, FQUARRY_REF_261, FQUARRY_REF_265};
use proptest::prelude::*;
use sha2::{Digest, Sha256};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("ingest")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn cell_to_plain_string(cell: &CellValue) -> String {
    match cell {
        CellValue::Integer { value, .. } => value.to_string(),
        CellValue::Text { value } => value.as_untrusted().clone(),
        CellValue::Absent { raw_token, .. } => raw_token.clone(),
        CellValue::Empty => String::new(),
    }
}

fn compute_partner_package_digest() -> String {
    let root = repo_root().join("docs/partner");
    let mut files = Vec::new();
    fn walk(base: &PathBuf, dir: &PathBuf, out: &mut Vec<(String, PathBuf)>) {
        for entry in fs::read_dir(dir).expect("read docs/partner") {
            let entry = entry.expect("dir entry");
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out);
            } else if path.is_file()
                && path.file_name().and_then(|n| n.to_str()) != Some("EVIDENCE_LEAD_REVIEW.md")
            {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, path));
            }
        }
    }
    walk(&root, &root, &mut files);
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hasher = Sha256::new();
    for (rel, path) in files {
        hasher.update(rel.as_bytes());
        hasher.update(b"\0");
        hasher.update(fs::read(&path).expect("read package file"));
        hasher.update(b"\0");
    }
    hex::encode(hasher.finalize())
}

#[test]
fn bd056_package_completeness_digest_honesty_and_zero_pii() {
    let root = repo_root().join("docs/partner");
    let required_docs = [
        "README.md",
        "data_inventory.md",
        "join_key_map.md",
        "source_quality_and_timing_checklist.md",
        "minimum_viable_export.md",
        "authorized_use_and_grant_template.md",
        "governance.md",
        "proposed_user_workflow.md",
        "first_measurable_decision.md",
        "EVIDENCE_LEAD_REVIEW.md",
    ];
    for doc in required_docs {
        let p = root.join(doc);
        assert!(
            p.is_file(),
            "missing required WP-31/§6.5 doc: {}",
            p.display()
        );
        let text = fs::read_to_string(&p).expect("read utf8 doc");
        assert!(!text.trim().is_empty(), "empty doc: {doc}");
        verify_no_personal_data_markers(doc, &text).expect("zero PII in docs/partner");
    }

    // The Evidence Lead review record cites the exact package digest. It is either honestly
    // pending or complete. By the owner's order of 2026-12-22 the reviewer may be an agent that
    // wrote no part of the package, and the record must say which kind it was (§44.1, BD-056 AC 2).
    let expected_digest = compute_partner_package_digest();
    let review = fs::read_to_string(root.join("EVIDENCE_LEAD_REVIEW.md")).unwrap();
    assert!(
        review.contains(&expected_digest),
        "EVIDENCE_LEAD_REVIEW.md must cite exact live package digest {expected_digest}"
    );
    assert!(review.contains("Evidence Lead"));
    if review.contains("Review Status:** `Pending`") {
        assert!(review.contains("[PENDING]"));
    } else {
        assert!(
            !review.contains("[PENDING]"),
            "a finished review has no blank field"
        );
        assert!(
            review.contains("Reviewer kind (person / agent): person\n")
                || review.contains("Reviewer kind (person / agent): agent\n")
        );
        assert!(review.contains("Reviewer wrote part of the package (must be no): no\n"));
    }

    // Negative control: personal email, dashed/dotted/parenthesized/piped/tel phone,
    // and SSN patterns are all caught by the zero-PII hygiene checker.
    for leaked in [
        "contact jane.doe@operator.example",
        "[mail](mailto:jane.doe@operator.example)",
        "call 555-867-5309.",
        "|555-867-5309|",
        "tel:555-867-5309",
        "1-555-867-5309",
        "+1-555-867-5309",
        "+1.555.867.5309",
        "phone=555.867.5309",
        "call (555) 867-5309 now",
        "ssn=123-45-6789",
    ] {
        let err = verify_no_personal_data_markers("bad.md", leaked).unwrap_err();
        assert_eq!(
            (err.code.as_str(), err.exit_code),
            (FQUARRY_REF_265, 7),
            "must refuse leaked PII marker `{leaked}`"
        );
    }

    // Schema self-consistency invariant: every declared join key must be a required column.
    for schema in &PARTNER_EXPORT_SCHEMAS {
        for &jk in schema.join_keys {
            assert!(
                schema.required_columns.contains(&jk),
                "schema `{}` join key `{jk}` missing from required_columns",
                schema.family
            );
        }
    }
}

#[test]
fn bd056_all_seven_synthetic_exports_quarantine_and_resolve_all_join_keys() {
    let root = repo_root();
    let rows = synthetic_partner_dialect_rows();
    assert_eq!(rows.len(), 7);

    // Check every dialect row conforms to FMT-DIALECT-1 rules and valid subtotal rules.
    for row in &rows {
        assert!(ALLOWED_SUBTOTAL_RULES.contains(&row.subtotal_rule.as_str()));
        assert_eq!(row.encoding, "utf-8");
        assert_eq!(row.delimiter, ",");
        assert!(!row.untrusted_text_columns.is_empty());
    }

    // Also verify registries/dialects.toml itself decodes cleanly.
    let dialects_toml = fs::read_to_string(root.join("registries/dialects.toml")).unwrap();
    let (_reg, _) =
        DialectRegistryFile::decode_strict(&dialects_toml).expect("dialects.toml valid");

    let mut accepted_tables: BTreeMap<String, Vec<BTreeMap<String, String>>> = BTreeMap::new();
    let mut total_suppressed = 0u64;

    for (schema, dialect) in PARTNER_EXPORT_SCHEMAS.iter().zip(rows.iter()) {
        let path = root.join(schema.example_rel_path);
        let raw = fs::read(&path).expect("read synthetic CSV");
        let text = String::from_utf8(raw.clone()).expect("utf8 CSV");
        verify_no_personal_data_markers(schema.example_rel_path, &text)
            .expect("zero PII in synthetic CSV");

        let outcome = quarantine_bytes(
            schema.source_id,
            dialect,
            &raw,
            &QuarantineOptions {
                enforce_pii_residual_scan: true,
                ..Default::default()
            },
        )
        .expect("synthetic example export must quarantine cleanly");

        assert!(outcome.report.conserves_rows());
        assert_eq!(outcome.report.rows_dropped, 0);
        assert_eq!(outcome.report.rows_quarantined, 0);
        assert_eq!(outcome.report.pii_tokens_detected, 0);
        assert!(outcome.report.rows_accepted >= 3);
        total_suppressed += outcome.suppressed_cells_count;

        // Every dropped PII column must be absent from emitted headers.
        for &dropped in schema.pii_drop_columns {
            assert!(
                !outcome
                    .headers
                    .iter()
                    .any(|h| h.eq_ignore_ascii_case(dropped)),
                "dropped column `{dropped}` survived in `{}` headers",
                schema.family
            );
        }

        // Verify structural subtotal exclusion vs `"total-yield"` acceptance on tickets.csv!
        if schema.family == "tickets" {
            assert_eq!(outcome.report.rows_in, 4);
            assert_eq!(outcome.report.rows_accepted, 3);
            assert_eq!(outcome.report.rows_excluded, 1);
            assert_eq!(outcome.report.structural_subtotals_tagged, 1);
            assert!(outcome.accepted_rows.iter().any(|r| {
                matches!(
                    r.cells.get("DISPATCH_NOTE"),
                    Some(CellValue::Text { value }) if value.as_untrusted().contains("total-yield")
                )
            }));
        }

        // Verify typed absences preserved (never coerced to 0) on lab/historian/quotes!
        if schema.family == "lab" {
            assert!(outcome.suppressed_cells_count >= 2);
            assert!(outcome.accepted_rows.iter().any(|r| {
                matches!(
                    r.cells.get("MOISTURE_WET_BP"),
                    Some(CellValue::Absent {
                        reason: AbsenceReason::AgencySuppressed,
                        ..
                    })
                )
            }));
        }

        let plain_rows: Vec<BTreeMap<String, String>> = outcome
            .accepted_rows
            .iter()
            .map(|r| {
                assert_eq!(r.disposition, RowDisposition::Accepted);
                r.cells
                    .iter()
                    .map(|(k, v)| (k.clone(), cell_to_plain_string(v)))
                    .collect()
            })
            .collect();
        accepted_tables.insert(schema.family.to_owned(), plain_rows);
    }

    assert!(
        total_suppressed >= 5,
        "examples must demonstrate typed suppressed cells"
    );

    // Every join key in `PARTNER_JOIN_KEY_RULES` resolves across all 7 exports!
    let join_report = verify_partner_join_keys(&accepted_tables).expect("all join keys resolve");
    assert_eq!(join_report.families_checked, 7);
    assert_eq!(join_report.rules_checked, PARTNER_JOIN_KEY_RULES.len());
    assert!(join_report.total_foreign_key_links_verified >= 50);

    // Negative control 1: dangling foreign key MUST fail join-key validation with FQUARRY-REF-261.
    let mut broken = accepted_tables.clone();
    broken.get_mut("ar").unwrap()[0].insert("TICKET_ID".to_owned(), "SYN-TKT-DANGLING".to_owned());
    let fk_err = verify_partner_join_keys(&broken).unwrap_err();
    assert_eq!(
        (fk_err.code.as_str(), fk_err.exit_code),
        (FQUARRY_REF_261, 8)
    );

    // Negative control 2: zero-coerced suppression -> FQUARRY-REF-254 (exit 3).
    let quotes_dialect = &rows[5];
    let bad_zero_csv = "\
ROW_KIND,SITE_ID,QUOTE_ID,CUSTOMER_ACCOUNT_ID,PRODUCT_CODE,PRICE_BASIS,SYNTHETIC_VALUE_CENTS,VALID_FROM_UTC_NS,VALID_TO_UTC_NS,STATUS_FLAG,CONTACT_REF_DROP,QUOTE_NOTE\n\
RECORD,SYN-SITE-01,SYN-QTE-99,SYN-ACCT-A,SYN-PROD-57,FOB_PLANT_WET_SYNTHETIC,0,1,2,SUPPRESSED,SYNTH-DROP-Z1,Coerced zero\n";
    let supp_err = quarantine_bytes(
        "synthetic.partner.quotes",
        quotes_dialect,
        bad_zero_csv.as_bytes(),
        &QuarantineOptions::default(),
    )
    .unwrap_err();
    assert_eq!(
        (supp_err.code.as_str(), supp_err.exit_code),
        (FQUARRY_REF_254, 3)
    );

    // Negative control 3: leaked dropped-column sentinel token in free-text note -> FQUARRY-REF-265 (exit 7).
    let tickets_dialect = &rows[0];
    let leak_csv = "\
ROW_KIND,SITE_ID,SHIFT_ID,TICKET_ID,SCALE_EVENT_ID,LOT_ID,PRODUCT_CODE,CUSTOMER_ACCOUNT_ID,QUOTE_ID,INVOICE_ID,NET_WET_ST,MOISTURE_BASIS_TAG,STATUS_FLAG,CONTACT_REF_DROP,DISPATCH_NOTE\n\
RECORD,SYN-SITE-01,SYN-SHIFT-1,SYN-TKT-9,SYN-SCL-9,SYN-LOT-1,SYN-PROD-57,SYN-ACCT-A,SYN-QTE-01,SYN-INV-1,25,as_weighed_wet,ORIGINAL,SYNTH-LEAK-TOKEN,Note leaked SYNTH-LEAK-TOKEN here\n";
    let pii_err = quarantine_bytes(
        "synthetic.partner.tickets",
        tickets_dialect,
        leak_csv.as_bytes(),
        &QuarantineOptions {
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(
        (pii_err.code.as_str(), pii_err.exit_code),
        (FQUARRY_REF_265, 7)
    );

    // Negative control 4: simulated 1-row drop -> FQUARRY-REF-261 (exit 8).
    let tickets_raw = fs::read(root.join("docs/partner/examples/tickets.csv")).unwrap();
    let drop_err = quarantine_bytes(
        "synthetic.partner.tickets",
        tickets_dialect,
        &tickets_raw,
        &QuarantineOptions {
            simulate_one_row_drop_control: true,
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(
        (drop_err.code.as_str(), drop_err.exit_code),
        (FQUARRY_REF_261, 8)
    );
}

#[test]
fn bd056_ten_thousand_row_upper_bound_conservation_and_zero_pii_leak() {
    let dialect = PARTNER_EXPORT_SCHEMAS[0].to_dialect_row();
    let mut csv = String::from(
        "ROW_KIND,SITE_ID,SHIFT_ID,TICKET_ID,SCALE_EVENT_ID,LOT_ID,PRODUCT_CODE,CUSTOMER_ACCOUNT_ID,QUOTE_ID,INVOICE_ID,NET_WET_ST,MOISTURE_BASIS_TAG,STATUS_FLAG,CONTACT_REF_DROP,DISPATCH_NOTE\n",
    );
    for i in 0..10_000u32 {
        if i % 500 == 499 {
            csv.push_str(&format!(
                "SUMMARY,SYN-SITE-01,,,,,,,,,5000,as_weighed_wet,SUMMARY,,Batch summary {i}\n"
            ));
        } else {
            let contact_id = i % 50;
            csv.push_str(&format!(
                "RECORD,SYN-SITE-01,SYN-SHIFT-1,SYN-TKT-{i},SYN-SCL-{i},SYN-LOT-1,SYN-PROD-57,SYN-ACCT-A,SYN-QTE-01,SYN-INV-1,25,as_weighed_wet,ORIGINAL,XQK{contact_id:04},Synthetic load {i}\n"
            ));
        }
    }
    let out = quarantine_bytes(
        "synthetic.partner.tickets",
        &dialect,
        csv.as_bytes(),
        &QuarantineOptions {
            enforce_pii_residual_scan: true,
            ..Default::default()
        },
    )
    .expect("10,000-row synthetic export conserves cleanly");
    assert_eq!(out.report.rows_in, 10_000);
    assert_eq!(out.report.rows_accepted, 9_980);
    assert_eq!(out.report.rows_excluded, 20);
    assert_eq!(out.report.rows_quarantined, 0);
    assert_eq!(out.report.rows_dropped, 0);
    assert!(out.report.conserves_rows());
    assert_eq!(out.report.pii_tokens_detected, 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn prop_bd056_generated_exports_conserve_rows_and_strip_contact_fields(
        normal_rows in 0usize..200usize,
        subtotal_rows in 0usize..20usize,
        duplicate_pairs in 0usize..10usize,
        malformed_rows in 0usize..10usize,
        note_tag in "[a-zA-Z0-9 _-]{1,24}",
    ) {
        let dialect = PARTNER_EXPORT_SCHEMAS[0].to_dialect_row();
        let mut csv = String::from(
            "ROW_KIND,SITE_ID,SHIFT_ID,TICKET_ID,SCALE_EVENT_ID,LOT_ID,PRODUCT_CODE,CUSTOMER_ACCOUNT_ID,QUOTE_ID,INVOICE_ID,NET_WET_ST,MOISTURE_BASIS_TAG,STATUS_FLAG,CONTACT_REF_DROP,DISPATCH_NOTE\n",
        );
        let mut expected_in = 0u64;
        for i in 0..normal_rows {
            expected_in += 1;
            csv.push_str(&format!(
                "RECORD,SYN-SITE-01,SYN-SHIFT-1,SYN-TKT-{i},SYN-SCL-{i},SYN-LOT-1,SYN-PROD-57,SYN-ACCT-A,SYN-QTE-01,SYN-INV-1,25,as_weighed_wet,ORIGINAL,ZZQDROP{i:06},Note {note_tag}\n"
            ));
        }
        for i in 0..duplicate_pairs {
            for copy in 0..2 {
                expected_in += 1;
                csv.push_str(&format!(
                    "RECORD,SYN-SITE-01,SYN-SHIFT-1,SYN-DUP-{i}-{copy},SYN-SCL-DUP-{i}-{copy},SYN-LOT-1,SYN-PROD-57,SYN-ACCT-A,SYN-QTE-01,SYN-INV-1,25,as_weighed_wet,ORIGINAL,ZZQDUP{i:04}{copy},Dup note {note_tag}\n"
                ));
            }
        }
        for i in 0..subtotal_rows {
            expected_in += 1;
            csv.push_str(&format!(
                "SUMMARY,SYN-SITE-01,,,,,,,,,100,as_weighed_wet,SUMMARY,,Summary {i}\n"
            ));
        }
        for i in 0..malformed_rows {
            expected_in += 1;
            csv.push_str(&format!("MALFORMED_ROW_{i},TOO_FEW_COLS\n"));
        }

        let outcome = quarantine_bytes(
            "synthetic.partner.tickets",
            &dialect,
            csv.as_bytes(),
            &QuarantineOptions {
                enforce_pii_residual_scan: true,
                ..Default::default()
            },
        )
        .expect("any conforming synthetic export must conserve rows and pass PII check");

        prop_assert_eq!(outcome.report.rows_in, expected_in);
        prop_assert_eq!(outcome.report.rows_dropped, 0);
        prop_assert!(outcome.report.conserves_rows());
        prop_assert_eq!(
            outcome.report.rows_accepted,
            (normal_rows + duplicate_pairs * 2) as u64
        );
        prop_assert_eq!(outcome.report.rows_excluded, subtotal_rows as u64);
        prop_assert_eq!(outcome.report.rows_quarantined, malformed_rows as u64);
        prop_assert_eq!(outcome.report.pii_tokens_detected, 0);
        prop_assert!(
            !outcome.headers.iter().any(|h| h == "CONTACT_REF_DROP"),
            "CONTACT_REF_DROP must never survive into accepted headers"
        );
    }
}
