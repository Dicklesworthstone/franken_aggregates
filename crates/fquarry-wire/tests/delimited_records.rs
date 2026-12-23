//! Logical-record known answers and independent CSV-encoding properties.

use fquarry_wire::corpus::delimited::{DelimitedBudget, DelimitedErrorKind, DelimitedRecords};
use proptest::prelude::*;

#[test]
fn quoted_crlf_bom_empty_fields_and_source_positions_are_preserved() {
    let text = "\u{feff}a,b,c\r\n1,\"two,\r\n\"\"lines\"\"\",\n\r\n3,last,";
    let records = DelimitedRecords::new(text, ",", DelimitedBudget::default())
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(records.len(), 4);
    assert_eq!(records[0].fields, vec!["a", "b", "c"]);
    assert_eq!(records[0].byte_start, 3);
    assert_eq!(records[1].fields, vec!["1", "two,\r\n\"lines\"", ""]);
    assert_eq!(records[1].raw, "1,\"two,\r\n\"\"lines\"\"\",");
    assert_eq!(records[2].fields, vec![""]);
    assert_eq!(records[2].raw, "");
    assert_eq!(records[3].fields, vec!["3", "last", ""]);
    assert_eq!(
        records.iter().map(|r| r.start_line).collect::<Vec<_>>(),
        vec![1, 2, 4, 5],
    );
    for (index, record) in records.iter().enumerate() {
        assert_eq!(record.record_number, index as u64 + 1);
        assert_eq!(&text[record.byte_start..record.byte_end], record.raw);
    }
}

#[test]
fn empty_input_final_terminators_and_blank_records_have_distinct_cardinality() {
    for (text, expected) in [
        ("", 0),
        ("\u{feff}", 0),
        ("\n", 1),
        ("a\n", 1),
        ("a\n\n", 2),
    ] {
        let records = DelimitedRecords::new(text, ",", DelimitedBudget::default())
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(records.len(), expected, "input {text:?}");
    }
}

#[test]
fn malformed_quoting_is_terminal_and_errors_never_include_field_contents() {
    for (data, kind) in [
        ("1,private\"token", DelimitedErrorKind::QuoteInUnquotedField),
        (
            "1,\"private\"token",
            DelimitedErrorKind::CharactersAfterClosingQuote,
        ),
        (
            "1,\"private\nsecret",
            DelimitedErrorKind::UnterminatedQuotedField,
        ),
    ] {
        let text = format!("ID,NOTES\r\n{data}");
        let mut records = DelimitedRecords::new(&text, ",", DelimitedBudget::default()).unwrap();
        assert!(records.next().unwrap().is_ok());
        let error = records.next().unwrap().unwrap_err();
        assert_eq!(error.kind, kind);
        assert_eq!(error.record_number, 2);
        assert_eq!(error.start_line, 2);
        assert_eq!(error.line, if data.contains('\n') { 3 } else { 2 });
        assert!(!error.to_string().contains("private"));
        assert!(!error.to_string().contains("secret"));
        assert!(records.next().is_none());
        assert!(records.next().is_none());
    }
}

#[test]
fn syntax_budgets_refuse_before_exceeding_their_declared_boundaries() {
    for delimiter in ["", "||", "\"", "\r", "\n", "\0"] {
        let error = DelimitedRecords::new("a", delimiter, DelimitedBudget::default())
            .err()
            .unwrap();
        assert_eq!(error.kind, DelimitedErrorKind::InvalidDelimiter);
    }
    let input_budget = DelimitedBudget {
        max_input_bytes: 3,
        ..DelimitedBudget::default()
    };
    assert!(DelimitedRecords::new("abc", ",", input_budget).is_ok());
    assert_eq!(
        DelimitedRecords::new("abcd", ",", input_budget)
            .err()
            .unwrap()
            .kind,
        DelimitedErrorKind::InputBudgetExceeded,
    );
    let record_budget = DelimitedBudget {
        max_record_bytes: 3,
        ..DelimitedBudget::default()
    };
    assert!(
        DelimitedRecords::new("abc\r\n", ",", record_budget)
            .unwrap()
            .next()
            .unwrap()
            .is_ok()
    );
    assert_eq!(
        DelimitedRecords::new("abcd", ",", record_budget)
            .unwrap()
            .next()
            .unwrap()
            .unwrap_err()
            .kind,
        DelimitedErrorKind::RecordBudgetExceeded,
    );
    let field_budget = DelimitedBudget {
        max_fields: 2,
        ..DelimitedBudget::default()
    };
    assert!(
        DelimitedRecords::new("a,", ",", field_budget)
            .unwrap()
            .next()
            .unwrap()
            .is_ok()
    );
    assert_eq!(
        DelimitedRecords::new("a,b,", ",", field_budget)
            .unwrap()
            .next()
            .unwrap()
            .unwrap_err()
            .kind,
        DelimitedErrorKind::FieldBudgetExceeded,
    );
    let record_count_budget = DelimitedBudget {
        max_records: 1,
        ..DelimitedBudget::default()
    };
    let mut records = DelimitedRecords::new("a\nb\n", ",", record_count_budget).unwrap();
    assert!(records.next().unwrap().is_ok());
    let error = records.next().unwrap().unwrap_err();
    assert_eq!(error.kind, DelimitedErrorKind::RecordCountBudgetExceeded);
    assert_eq!((error.record_number, error.start_line), (2, 2));
    assert!(records.next().is_none());
}

proptest! {
    #[test]
    fn independently_quoted_fields_round_trip_without_record_or_cell_loss(
        rows in prop::collection::vec(
            prop::collection::vec(
                prop::collection::vec(
                    prop::sample::select(vec![
                        'a', 'Z', ' ', '0', 'é', '石', '"', ',', '|', '\t', '\r', '\n',
                    ]),
                    0..32,
                ).prop_map(|chars| chars.into_iter().collect::<String>()),
                1..8,
            ),
            0..12,
        ),
        delimiter in prop::sample::select(vec![",", "|", "\t"]),
        newline in prop::sample::select(vec!["\n", "\r\n", "\r"]),
        bom in any::<bool>(),
        final_newline in any::<bool>(),
    ) {
        let mut encoded = if bom { "\u{feff}".to_owned() } else { String::new() };
        for (index, row) in rows.iter().enumerate() {
            let quoted: Vec<_> = row.iter()
                .map(|field| format!("\"{}\"", field.replace('"', "\"\"")))
                .collect();
            encoded.push_str(&quoted.join(delimiter));
            if index + 1 < rows.len() || final_newline {
                encoded.push_str(newline);
            }
        }
        let parsed = DelimitedRecords::new(&encoded, delimiter, DelimitedBudget::default())
            .unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        prop_assert_eq!(
            parsed.into_iter().map(|record| record.fields).collect::<Vec<_>>(),
            rows,
        );
    }
}
