//! Logical-record known answers and independent CSV-encoding properties.

use fquarry_wire::corpus::delimited::{
    DelimitedBudget, DelimitedError, DelimitedErrorKind, DelimitedRecord, DelimitedRecords,
    QuoteRule,
};
use proptest::prelude::*;

/// Pipe-delimited CRLF text of a publisher that does not escape quotes.
fn unescaped(text: &str) -> Result<Vec<DelimitedRecord<'_>>, DelimitedError> {
    let budget = DelimitedBudget::default();
    DelimitedRecords::with_rule(text, "|", QuoteRule::PublisherUnescaped, "crlf", budget)?.collect()
}

#[test]
fn unescaped_inner_quotes_are_kept_byte_for_byte() {
    for (cell, kept) in [
        (r#""I-59 "Exit"""#, r#"I-59 "Exit""#),
        (r#""a""b""#, r#"a""b"#),
        (r#""""#, ""),
        (r#""O'Neal""#, "O'Neal"),
        (r#"""""#, r#"""#),
        ("", ""),
        ("12.5", "12.5"),
    ] {
        let text = format!("ID|NOTE|N\r\n\"7\"|{cell}|\r\n");
        let records = unescaped(&text).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[1].fields, ["7", kept, ""], "cell {cell}");
        assert_eq!(records[1].rejoined('|'), records[1].raw);
        assert_eq!((records[1].record_number, records[1].start_line), (2, 2));
        assert_eq!(
            &text[records[1].byte_start..records[1].byte_end],
            records[1].raw
        );
    }
}

#[test]
fn records_with_more_than_one_reading_refuse_under_the_unescaped_rule() {
    use DelimitedErrorKind::*;
    // A header and two good rows, then the third row, on line 4.
    let good = "ID|NOTE\r\n\"1\"|\"a \"b\" c\"\r\n2|\r\n";
    for (row, kind) in [
        ("\"3\"|\"a|b\"\r\n", UnexpectedDelimiterCount),
        ("\"3\"\r\n", UnexpectedDelimiterCount),
        ("\r\n", UnexpectedDelimiterCount),
        ("3|\"open\r\n", UnterminatedQuotedField),
        ("3|\"\r\n", UnterminatedQuotedField),
        ("3|a\"b\r\n", QuoteInUnquotedField),
        ("3|shut\"\r\n", QuoteInUnquotedField),
        ("3|x\n", UnexpectedLineEnding),
        ("3|\"x\ny\"\r\n", UnexpectedLineEnding),
        ("3|x\ry\r\n", UnexpectedLineEnding),
        ("3|x\r", UnexpectedLineEnding),
    ] {
        let error = unescaped(&format!("{good}{row}")).unwrap_err();
        assert_eq!(error.kind, kind, "row {row:?}");
        assert_eq!((error.record_number, error.start_line), (4, 4));
        assert!(error.byte_offset >= good.len());
    }
    // The last record may end with the file.
    assert_eq!(unescaped(&format!("{good}3|x")).unwrap().len(), 4);

    let budget = DelimitedBudget::default();
    let rule = QuoteRule::PublisherUnescaped;
    let error = DelimitedRecords::with_rule("a|b", "|", rule, "cr", budget);
    assert_eq!(error.err().unwrap().kind, InvalidLineEnding);
    // The default rule reads the good rows as malformed, as it always has.
    let default: Result<Vec<_>, _> = DelimitedRecords::new(good, "|", budget).unwrap().collect();
    assert_eq!(default.unwrap_err().kind, CharactersAfterClosingQuote);
}

#[test]
fn rejoining_shows_a_changed_cell_and_an_escaped_quote() {
    let text = "ID|NOTE\r\n7|\"a \"b\" c\"\r\n";
    let mut record = unescaped(text).unwrap().remove(1);
    record.fields[1].pop();
    assert_ne!(record.rejoined('|'), record.raw);
    let escaped = DelimitedRecords::new("7|\"a\"\"b\"", "|", DelimitedBudget::default());
    let record = escaped.unwrap().next().unwrap().unwrap();
    assert_eq!(record.fields[1], "a\"b");
    assert_ne!(record.rejoined('|'), record.raw);
}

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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    /// Tables of 1 to 60 columns and 0 to 5,000 rows. The cells come from a pool, in an order drawn
    /// from `seed`, and hold any Latin-1 character except the separator, CR and LF.
    #[test]
    fn unescaped_tables_read_back_and_one_separator_more_or_less_refuses(
        width in 1usize..=60,
        rows in prop_oneof![3 => 0usize..=12, 1 => 0usize..=5_000],
        pool in prop::collection::vec(
            prop::collection::vec(
                prop_oneof![1 => Just('"'), 4 => (0u8..=255).prop_map(char::from)]
                    .prop_filter("cell text", |c| !matches!(*c, '|' | '\r' | '\n')),
                0..10,
            ).prop_map(String::from_iter),
            1..40,
        ),
        seed in any::<u64>(),
        at in any::<prop::sample::Index>(),
    ) {
        let mut state = seed;
        let mut cell = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            pool[(state >> 33) as usize % pool.len()].clone()
        };
        let header: Vec<String> = (0..width).map(|column| format!("C{column}")).collect();
        let mut table = vec![header];
        table.extend((0..rows).map(|_| (0..width).map(|_| cell()).collect()));
        let mut text = String::new();
        for row in &table {
            let quoted: Vec<_> = row.iter().map(|cell| format!("\"{cell}\"")).collect();
            text.push_str(&quoted.join("|"));
            text.push_str("\r\n");
        }

        let records = unescaped(&text).unwrap();
        prop_assert!(records.iter().all(|record| record.rejoined('|') == record.raw));
        let fields: Vec<_> = records.into_iter().map(|record| record.fields).collect();
        prop_assert_eq!(&fields, &table);

        // One line alone cannot show that its own width is wrong.
        if rows > 0 {
            // Anywhere inside the table. After the last line ending it would start a new record.
            let mut more = text.clone();
            let place = at.index(text.len());
            more.insert((0..=place).rev().find(|&i| text.is_char_boundary(i)).unwrap(), '|');
            prop_assert!(unescaped(&more).is_err());
            if width > 1 {
                let separators: Vec<_> = text.match_indices('|').map(|(i, _)| i).collect();
                let mut less = text.clone();
                less.remove(separators[at.index(separators.len())]);
                prop_assert!(unescaped(&less).is_err());
            }
        }
    }
}
