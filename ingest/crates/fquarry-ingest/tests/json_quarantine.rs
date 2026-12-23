//! Synthetic native JSON controls: exact parsing and selected-response policy,
//! without claims about live source authentication or complete service coverage.

use fquarry_ingest::dialect::{DialectRegistryFile, DialectRow};
use fquarry_ingest::quarantine::{
    AbsenceReason, CellValue, QuarantineOptions, QuarantineOutcome, quarantine_bytes,
};
use fquarry_ingest::{IngestError, sha256_wire_digest};
use fquarry_wire::corpus::quarantine_worker::{
    JsonTableColumn, JsonTableSelection, JsonTableShape,
};
use proptest::prelude::*;

const DIALECTS: &str = include_str!("../../../../registries/dialects.toml");

fn dialect(id: &str, source: &str) -> DialectRow {
    DialectRegistryFile::decode_strict(DIALECTS)
        .unwrap()
        .0
        .require_dialect(id, source)
        .unwrap()
        .clone()
}

fn selection(pointer: &str, shape: JsonTableShape, columns: &[(&str, &str)]) -> JsonTableSelection {
    JsonTableSelection {
        pointer: pointer.into(),
        shape,
        columns: columns
            .iter()
            .map(|(field, output_header)| JsonTableColumn {
                field: (*field).into(),
                output_header: (*output_header).into(),
            })
            .collect(),
    }
}

fn records(raw: &str, selected: JsonTableSelection) -> Result<QuarantineOutcome, IngestError> {
    quarantine_bytes(
        "bls.qcew",
        &dialect("bls_qcew_csv_v1", "bls.qcew"),
        raw.as_bytes(),
        &QuarantineOptions {
            json_table: Some(selected),
            ..Default::default()
        },
    )
}

fn one_column() -> JsonTableSelection {
    selection("", JsonTableShape::RecordArray, &[("value", "VALUE")])
}

fn integer(value: i128) -> CellValue {
    CellValue::Integer {
        value,
        unit_native: "column_defined".into(),
    }
}

#[test]
fn nested_pointer_preserves_every_row_exact_numbers_nulls_and_text() {
    let raw = r#"{"pages":[{"a/b~c":[
        {"id":"A","value":9007199254740993,"maybe":null,"label":" North, \"Quarry\"\nLine ","supp":"W","fraction":1.2500e-2,"active":true},
        {"id":"B","value":2.5e1,"maybe":"","label":"Total Recycling Corp","supp":"","fraction":-0.125,"active":false},
        {"id":"C","value":0,"maybe":"null","label":"","supp":"D","fraction":0.0000e4,"active":false}
    ]}]}"#;
    let parsed = records(
        raw,
        selection(
            "/pages/0/a~1b~0c",
            JsonTableShape::RecordArray,
            &[
                ("id", "ID"),
                ("value", "VALUE"),
                ("maybe", "MAYBE"),
                ("label", "LABEL"),
                ("supp", "SUPP"),
                ("fraction", "FRACTION"),
                ("active", "ACTIVE"),
            ],
        ),
    )
    .unwrap();
    assert_eq!(parsed.report.rows_in, 3);
    assert_eq!(parsed.report.rows_accepted, 3);
    assert_eq!(parsed.report.rows_dropped, 0);
    assert!(parsed.report.conserves_rows());
    assert_eq!(parsed.suppressed_cells_count, 2);
    assert_eq!(
        parsed.accepted_rows[0].cells["VALUE"],
        integer(9_007_199_254_740_993)
    );
    assert_eq!(parsed.accepted_rows[1].cells["VALUE"], integer(25));
    assert_eq!(
        parsed.accepted_rows[0].cells["MAYBE"],
        CellValue::Absent {
            raw_token: "null".into(),
            reason: AbsenceReason::NotObservable,
        }
    );
    assert_eq!(parsed.accepted_rows[1].cells["MAYBE"], CellValue::Empty);
    assert!(
        matches!(&parsed.accepted_rows[2].cells["MAYBE"], CellValue::Text { value } if value.as_untrusted() == "null")
    );
    assert!(
        matches!(&parsed.accepted_rows[0].cells["LABEL"], CellValue::Text { value } if value.as_untrusted() == " North, \"Quarry\"\nLine ")
    );
    assert!(
        matches!(&parsed.accepted_rows[0].cells["FRACTION"], CellValue::Text { value } if value.as_untrusted() == "1.2500e-2")
    );
    assert!(
        matches!(&parsed.accepted_rows[0].cells["ACTIVE"], CellValue::Text { value } if value.as_untrusted() == "true")
    );
    assert_eq!(parsed.accepted_rows[2].cells["FRACTION"], integer(0));
    let proof = parsed.json_table.unwrap();
    assert_eq!(proof.document_sha256, sha256_wire_digest(raw.as_bytes()));
    assert_eq!(
        (
            proof.selected_rows,
            proof.selected_columns,
            proof.null_cells
        ),
        (3, 7, 1)
    );
}

#[test]
fn i128_boundaries_and_decimal_exponents_never_round_through_float() {
    let raw = format!(
        r#"[{{"value":{}}},{{"value":{}}},{{"value":1.2300e2}},{{"value":-0.00}},{{"value":1e-10000}}]"#,
        i128::MIN,
        i128::MAX
    );
    let parsed = records(&raw, one_column()).unwrap();
    for (row, value) in [i128::MIN, i128::MAX, 123, 0].into_iter().enumerate() {
        assert_eq!(parsed.accepted_rows[row].cells["VALUE"], integer(value));
    }
    assert!(
        matches!(&parsed.accepted_rows[4].cells["VALUE"], CellValue::Text { value } if value.as_untrusted() == "1e-10000")
    );
    for value in [
        "170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105729",
        "1e10000",
        "1e10001",
    ] {
        let err = records(&format!(r#"[{{"value":{value}}}]"#), one_column()).unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), ("FQUARRY-REF-261", 8));
    }
}

#[test]
fn duplicate_decoded_keys_even_outside_selected_table_and_bad_shapes_refuse() {
    for raw in [
        r#"{"rows":[{"value":1}],"unused":{"name":0,"\u006eame":1}}"#,
        r#"{"rows":[{"value":1,"\u0076alue":2}]}"#,
        r#"{"rows":[{"value":1,"other":2}]}"#,
        r#"{"rows":[{}]}"#,
        r#"{"rows":[null]}"#,
        r#"{"rows":[{"value":{"a":1}}]}"#,
        r#"{"rows":[{"value":[1]}]}"#,
        r#"{"rows":[{"value":1}]} trailing"#,
        r#"{"rows":[{"value":NaN}]}"#,
    ] {
        let err = records(
            raw,
            selection("/rows", JsonTableShape::RecordArray, &[("value", "VALUE")]),
        )
        .unwrap_err();
        assert_eq!(
            (err.code.as_str(), err.exit_code),
            ("FQUARRY-REF-261", 8),
            "{raw}"
        );
        assert!(!err.to_string().contains("unused"));
    }
    let raw = r#"{"rows":[[{"value":7}]]}"#;
    assert!(
        records(
            raw,
            selection(
                "/rows/0",
                JsonTableShape::RecordArray,
                &[("value", "VALUE")]
            )
        )
        .is_ok()
    );
    for path in ["/Rows/0", "/rows/00", "/rows/-", "/rows/1"] {
        assert_eq!(
            records(
                raw,
                selection(path, JsonTableShape::RecordArray, &[("value", "VALUE")])
            )
            .unwrap_err()
            .code,
            "FQUARRY-REF-261"
        );
    }
}

#[test]
fn arcgis_attributes_are_scoped_to_response_and_truncation_errors_refuse() {
    let policy = dialect("ntad_arcgis_json_v1", "dot.ntad");
    let selected = selection(
        "/result",
        JsonTableShape::ArcgisFeatureSet,
        &[("OBJECTID", "ID"), ("STATEAB", "STATEAB")],
    );
    for suffix in ["", ",\"exceededTransferLimit\":false"] {
        let raw = format!(
            r#"{{"result":{{"features":[{{"attributes":{{"OBJECTID":9007199254740993,"STATEAB":"TX"}},"geometry":{{"x":1.25,"y":2.5}}}},{{"attributes":{{"OBJECTID":2,"STATEAB":null}}}}]{suffix}}}}}"#
        );
        let out = quarantine_bytes(
            "dot.ntad",
            &policy,
            raw.as_bytes(),
            &QuarantineOptions {
                json_table: Some(selected.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!((out.report.rows_in, out.report.rows_accepted), (2, 2));
        assert_eq!(
            out.accepted_rows[0].cells["ID"],
            CellValue::Integer {
                value: 9_007_199_254_740_993,
                unit_native: "count".into()
            }
        );
        assert!(!out.headers.iter().any(|name| name == "geometry"));
    }
    for extra in [
        r#", "exceededTransferLimit":true"#,
        r#", "exceededTransferLimit":"false"#,
        r#", "exceededTransferLimit":null"#,
        r#", "error":{"code":500}"#,
    ] {
        let raw = format!(r#"{{"result":{{"features":[]{extra}}}}}"#);
        let err = quarantine_bytes(
            "dot.ntad",
            &policy,
            raw.as_bytes(),
            &QuarantineOptions {
                json_table: Some(selected.clone()),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!((err.code.as_str(), err.exit_code), ("FQUARRY-REF-261", 8));
    }
    for raw in [
        r#"{"error":{"code":500},"result":{"features":[]}}"#,
        r#"{"exceededTransferLimit":true,"result":{"features":[]}}"#,
    ] {
        assert_eq!(
            quarantine_bytes(
                "dot.ntad",
                &policy,
                raw.as_bytes(),
                &QuarantineOptions {
                    json_table: Some(selected.clone()),
                    ..Default::default()
                }
            )
            .unwrap_err()
            .code,
            "FQUARRY-REF-261"
        );
    }
    let err = quarantine_bytes(
        "dot.ntad",
        &policy,
        b"[]",
        &QuarantineOptions {
            json_table: Some(one_column()),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert_eq!(err.reason, "arcgis_json_requires_feature_set_selection");
}

#[test]
fn numeric_privacy_tokens_survive_normalization_and_later_rows() {
    let policy = dialect("tceq_nc_permit_json_v1", "tceq.apo");
    let selected = selection(
        "",
        JsonTableShape::RecordArray,
        &[("CONTACT_PHONE", "CONTACT_PHONE"), ("value", "VALUE")],
    );
    for raw in [
        r#"[{"CONTACT_PHONE":"2025550101","value":2.025550101e9}]"#,
        r#"[{"CONTACT_PHONE":"","value":2025550101},{"CONTACT_PHONE":2.025550101e9,"value":1}]"#,
        r#"[{"CONTACT_PHONE":2025550101,"value":"2025550101"}]"#,
    ] {
        let error = quarantine_bytes(
            "tceq.apo",
            &policy,
            raw.as_bytes(),
            &QuarantineOptions {
                json_table: Some(selected.clone()),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert_eq!(
            (error.code.as_str(), error.exit_code),
            ("FQUARRY-REF-265", 7)
        );
        assert!(!error.to_string().contains("2025550101"));
    }
    let raw = br#"[{"CONTACT_PHONE":"2025550101","value":8}]"#;
    let safe = quarantine_bytes(
        "tceq.apo",
        &policy,
        raw,
        &QuarantineOptions {
            json_table: Some(selected),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(safe.headers, ["VALUE"]);
    assert!(!serde_json::to_string(&safe).unwrap().contains("2025550101"));
    let aliased = selection(
        "",
        JsonTableShape::RecordArray,
        &[("CONTACT_PHONE", "VALUE"), ("value", "OTHER")],
    );
    assert_eq!(
        quarantine_bytes(
            "tceq.apo",
            &policy,
            raw,
            &QuarantineOptions {
                json_table: Some(aliased),
                ..Default::default()
            }
        )
        .unwrap_err()
        .reason,
        "json_pii_column_mapping_refused"
    );
}

#[test]
fn missing_selection_plain_text_under_json_and_incompatible_dialects_refuse() {
    let json_policy = dialect("tceq_nc_permit_json_v1", "tceq.apo");
    for raw in [b"[{\"value\":1}]".as_slice(), b"value\n1\n", b""] {
        assert_eq!(
            quarantine_bytes("tceq.apo", &json_policy, raw, &QuarantineOptions::default())
                .unwrap_err()
                .reason,
            "missing_json_table_selection"
        );
    }
    assert_eq!(
        quarantine_bytes(
            "bls.qcew",
            &dialect("bls_qcew_csv_v1", "bls.qcew"),
            b"[]",
            &QuarantineOptions::default()
        )
        .unwrap_err()
        .code,
        "FQUARRY-REF-261"
    );
    assert_eq!(
        quarantine_bytes(
            "fmcsa.census",
            &dialect("fmcsa_census_csv_v1", "fmcsa.census"),
            b"[]",
            &QuarantineOptions {
                json_table: Some(one_column()),
                ..Default::default()
            }
        )
        .unwrap_err()
        .reason,
        "json_table_requires_registered_json_dialect"
    );
    let empty = records("[]", one_column()).unwrap();
    assert_eq!(
        (
            empty.report.rows_in,
            empty.report.rows_dropped,
            empty.headers.len()
        ),
        (0, 0, 1)
    );
    let mut deep = "0".to_string();
    for _ in 0..66 {
        deep = format!("[{deep}]");
    }
    assert_eq!(
        records(&deep, one_column()).unwrap_err().code,
        "FQUARRY-REF-261"
    );
}

#[test]
fn null_does_not_increment_suppression_or_become_numeric_zero() {
    let raw = r#"[{"DISCLOSURE_CODE":"W","VALUE":null},{"DISCLOSURE_CODE":"","VALUE":0},{"DISCLOSURE_CODE":"","VALUE":""}]"#;
    let selected = selection(
        "",
        JsonTableShape::RecordArray,
        &[("DISCLOSURE_CODE", "DISCLOSURE_CODE"), ("VALUE", "VALUE")],
    );
    let parsed = records(raw, selected.clone()).unwrap();
    assert_eq!(parsed.suppressed_cells_count, 1);
    assert_eq!(parsed.json_table.unwrap().null_cells, 1);
    assert_eq!(parsed.accepted_rows[1].cells["VALUE"], integer(0));
    assert_eq!(parsed.accepted_rows[2].cells["VALUE"], CellValue::Empty);
    let coerced = r#"[{"DISCLOSURE_CODE":"W","VALUE":0e10}]"#;
    assert_eq!(
        records(coerced, selected).unwrap_err().code,
        "FQUARRY-REF-254"
    );
}

#[test]
fn padded_suppression_markers_keep_semantics_without_trimming_free_text() {
    let selected = selection(
        "",
        JsonTableShape::RecordArray,
        &[("DISCLOSURE_CODE", "DISCLOSURE_CODE"), ("VALUE", "VALUE")],
    );
    for value in ["0", "0e10", "\" 0.00 \""] {
        let raw = format!(r#"[{{"DISCLOSURE_CODE":" W ","VALUE":{value}}}]"#);
        assert_eq!(
            records(&raw, selected.clone()).unwrap_err().code,
            "FQUARRY-REF-254"
        );
    }
    let raw = r#"[{"DISCLOSURE_CODE":" W ","VALUE":null},{"DISCLOSURE_CODE":" D ","VALUE":""},{"DISCLOSURE_CODE":"","VALUE":" W "}]"#;
    let parsed = records(raw, selected).unwrap();
    assert_eq!(parsed.suppressed_cells_count, 3);
    assert_eq!(
        parsed.accepted_rows[0].cells["VALUE"],
        CellValue::Absent {
            raw_token: "null".into(),
            reason: AbsenceReason::NotObservable,
        }
    );
    assert_eq!(parsed.accepted_rows[1].cells["VALUE"], CellValue::Empty);
    assert_eq!(
        parsed.accepted_rows[2].cells["VALUE"],
        CellValue::Absent {
            raw_token: " W ".into(),
            reason: AbsenceReason::AgencySuppressed,
        }
    );
}

proptest! {
    #[test]
    fn exact_integer_arrays_conserve_rows_and_order(values in proptest::collection::vec(any::<i64>(), 0..128)) {
        let raw = format!("[{}]", values.iter().map(|value| format!(r#"{{"value":{value}}}"#)).collect::<Vec<_>>().join(","));
        let parsed = records(&raw, one_column()).unwrap();
        prop_assert_eq!(parsed.report.rows_in, values.len() as u64);
        prop_assert_eq!(parsed.report.rows_accepted, values.len() as u64);
        prop_assert_eq!(parsed.report.rows_dropped, 0);
        for (row, expected) in parsed.accepted_rows.iter().zip(values) {
            prop_assert_eq!(&row.cells["VALUE"], &integer(i128::from(expected)));
        }
    }
}
