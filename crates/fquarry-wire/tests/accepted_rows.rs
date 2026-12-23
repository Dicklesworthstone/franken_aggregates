//! The stored row object (BD-019.07): one spelling per row, nothing lost, nothing changed unnoticed.

use fquarry_wire::corpus::sha256_wire_digest;
use fquarry_wire::corpus::table_rows::{
    ACCEPTED_ROWS_SCHEMA, AbsenceReason, AcceptedColumn, AcceptedRow, AcceptedRowsHeader,
    AcceptedRowsReader, AcceptedRowsWriter, CellValue, Untrusted,
};
use fquarry_wire::{WireDigest, WireError};
use proptest::prelude::*;

fn header(columns: &[(&str, Option<&str>)], rows: u64) -> AcceptedRowsHeader {
    AcceptedRowsHeader {
        schema: ACCEPTED_ROWS_SCHEMA.into(),
        source_id: "msha.mines".into(),
        dialect_id: "msha_pipe_zip_v1".into(),
        content_sha256: sha256_wire_digest(b"invented file"),
        report_sha256: sha256_wire_digest(b"invented report"),
        columns: columns
            .iter()
            .map(|(name, unit)| AcceptedColumn {
                name: (*name).into(),
                unit_native: unit.map(Into::into),
            })
            .collect(),
        rows,
    }
}

fn text(value: &str) -> CellValue {
    CellValue::Text {
        value: Untrusted::new(value.into()),
    }
}

fn tons(value: i128) -> CellValue {
    CellValue::Integer {
        value,
        unit_native: "source_ton_unverified".into(),
    }
}

fn withheld(printed: &str, reason: AbsenceReason) -> CellValue {
    CellValue::Absent {
        raw_token: printed.into(),
        reason,
    }
}

fn encode(header: &AcceptedRowsHeader, rows: &[AcceptedRow]) -> std::io::Result<Vec<u8>> {
    let mut writer = AcceptedRowsWriter::new(Vec::new(), header.clone())?;
    for row in rows {
        writer.push(row)?;
    }
    writer.finish()
}

fn decode(bytes: &[u8]) -> Result<Vec<AcceptedRow>, String> {
    AcceptedRowsReader::open(bytes, &sha256_wire_digest(bytes))
        .map_err(|e| e.message)?
        .collect::<Result<Vec<_>, WireError>>()
        .map_err(|e| e.message)
}

/// One row with every kind of cell, among them the integers around the limit of JSON numbers.
fn every_kind() -> (AcceptedRowsHeader, AcceptedRow) {
    let limit = (1_i128 << 53) - 1;
    let unit = Some("source_ton_unverified");
    let columns = [
        ("ID", None),
        ("NAME", None),
        ("EMPTY", None),
        ("SUPPRESSED", None),
        ("NOT_GIVEN", None),
        ("A", unit),
        ("B", unit),
        ("C", unit),
        ("D", unit),
        ("E", unit),
        ("F", unit),
    ];
    let cells = vec![
        text("0100003"),
        text("O\"Brien \\ Söhne\n\u{1}"),
        CellValue::Empty,
        withheld("W", AbsenceReason::AgencySuppressed),
        withheld("–", AbsenceReason::NotObservable),
        tons(0),
        tons(-limit),
        tons(limit),
        tons(limit + 1),
        tons(i128::MAX),
        tons(i128::MIN),
    ];
    let row = AcceptedRow {
        row_number: 7,
        is_duplicate_candidate: true,
        cells,
    };
    (header(&columns, 1), row)
}

#[test]
fn every_kind_of_cell_has_one_written_form() {
    let (header, row) = every_kind();
    let bytes = encode(&header, std::slice::from_ref(&row)).unwrap();
    let line = std::str::from_utf8(&bytes).unwrap().lines().nth(1).unwrap();
    assert_eq!(
        line,
        concat!(
            r#"[7,1,"0100003","O\"Brien \\ Söhne\n\u0001",null,"#,
            r#"{"absent":"agency_suppressed","printed":"W"},"#,
            r#"{"absent":"not_observable","printed":"–"},"#,
            r#"0,-9007199254740991,9007199254740991,{"int":"9007199254740992"},"#,
            r#"{"int":"170141183460469231731687303715884105727"},"#,
            r#"{"int":"-170141183460469231731687303715884105728"}]"#
        )
    );
    assert_eq!(decode(&bytes).unwrap(), vec![row]);
}

#[test]
fn a_table_without_rows_is_a_table() {
    let header = header(&[("ID", None)], 0);
    let bytes = encode(&header, &[]).unwrap();
    assert_eq!(decode(&bytes).unwrap(), Vec::new());
    let reader = AcceptedRowsReader::open(&bytes, &sha256_wire_digest(&bytes)).unwrap();
    assert_eq!(reader.header(), &header);
    assert_eq!(reader.header().column("ID"), Some(0));
    assert_eq!(reader.header().column("id"), None);
}

#[test]
fn the_writer_refuses_what_the_header_does_not_describe() {
    let row = |row_number, cells| AcceptedRow {
        row_number,
        is_duplicate_candidate: false,
        cells,
    };
    let one = header(&[("ID", None), ("TONS", Some("source_ton_unverified"))], 1);
    let good = row(1, vec![text("a"), tons(1)]);
    assert!(encode(&one, std::slice::from_ref(&good)).is_ok());

    // A missing or an extra row, a missing cell, and an integer in another unit or without one.
    assert!(encode(&one, &[]).is_err());
    let next = row(2, good.cells.clone());
    assert!(encode(&one, &[good.clone(), next]).is_err());
    assert!(encode(&one, &[row(1, vec![text("a")])]).is_err());
    let hours = CellValue::Integer {
        value: 1,
        unit_native: "hours".into(),
    };
    assert!(encode(&one, &[row(1, vec![text("a"), hours])]).is_err());
    assert!(encode(&one, &[row(1, vec![tons(1), tons(1)])]).is_err());

    // Row numbers rise, and the first is 1 or more.
    let two = AcceptedRowsHeader {
        rows: 2,
        ..one.clone()
    };
    assert!(encode(&two, &[good.clone(), good.clone()]).is_err());
    assert!(encode(&one, &[row(0, good.cells.clone())]).is_err());

    // Columns have names, and different ones.
    assert!(encode(&header(&[], 0), &[]).is_err());
    assert!(encode(&header(&[("", None)], 0), &[]).is_err());
    assert!(encode(&header(&[("ID", None), ("ID", None)], 0), &[]).is_err());
}

#[test]
fn the_reader_refuses_changed_bytes_and_second_spellings() {
    let columns = [("ID", None), ("TONS", Some("source_ton_unverified"))];
    let row = |row_number| AcceptedRow {
        row_number,
        is_duplicate_candidate: false,
        cells: vec![text("a"), tons(12)],
    };
    let bytes = encode(&header(&columns, 2), &[row(1), row(4)]).unwrap();
    assert_eq!(decode(&bytes).unwrap(), vec![row(1), row(4)]);

    // Any changed byte misses the digest.
    let digest: WireDigest = sha256_wire_digest(&bytes);
    let mut changed = bytes.clone();
    *changed.last_mut().unwrap() = b' ';
    assert!(AcceptedRowsReader::open(&changed, &digest).is_err());

    // Each of these reads like the same table and is refused although its digest is right.
    let written = String::from_utf8(bytes).unwrap();
    assert_eq!(written.matches(r#"[1,0,"a",12]"#).count(), 1);
    for other in [
        r#"[1, 0,"a",12]"#,
        r#"[1,0,"\u0061",12]"#,
        r#"[1,0,"a",{"int":"12"}]"#,
        r#"[1,0,"a",12.0]"#,
        r#"[1,2,"a",12]"#,
        r#"[1,0,"a",12,null]"#,
        r#"[1,0,"a"]"#,
        r#"[4,0,"a",12]"#,
        r#"[1,0,12,12]"#,
        r#"[1,0,"a",{"absent":"lost","printed":"W"}]"#,
        r#"[1,0,"a",{"int":"9007199254740992","note":"x"}]"#,
    ] {
        let other = written.replace(r#"[1,0,"a",12]"#, other);
        assert!(decode(other.as_bytes()).is_err(), "accepted: {other}");
    }

    // A row too few, a cut line, and a header that is not canonical.
    let shorter = written.replace("[1,0,\"a\",12]\n", "");
    assert!(decode(shorter.as_bytes()).is_err());
    assert!(decode(written.trim_end().as_bytes()).is_err());
    assert!(decode(written.replacen('{', "{ ", 1).as_bytes()).is_err());
    assert!(decode(b"").is_err());
}

fn arbitrary_cell() -> impl Strategy<Value = (u8, i128, String)> {
    (
        0_u8..6,
        prop_oneof![any::<i64>().prop_map(i128::from), any::<i128>()],
        ".{0,6}",
    )
}

/// The first column holds text, withheld and empty cells; the second integers as well.
fn cell((kind, value, printed): (u8, i128, String), with_integers: bool) -> CellValue {
    match kind {
        0 => CellValue::Empty,
        1 => withheld(&printed, AbsenceReason::AgencySuppressed),
        2 => withheld(&printed, AbsenceReason::NotObservable),
        3 | 4 if with_integers => tons(value),
        _ => text(&printed),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    /// Decoding gives back every generated table of 0 to 10,000 rows, in its order.
    #[test]
    fn decoding_gives_back_every_table(
        size in prop_oneof![Just(0_usize), 1_usize..40, 9_000_usize..=10_000],
        pattern in proptest::collection::vec(
            (arbitrary_cell(), arbitrary_cell(), any::<bool>(), 1_u64..4),
            1..60,
        ),
    ) {
        let mut row_number = 0;
        let rows: Vec<AcceptedRow> = (0..size)
            .map(|index| {
                let (first, second, flagged, step) = pattern[index % pattern.len()].clone();
                row_number += step;
                AcceptedRow {
                    row_number,
                    is_duplicate_candidate: flagged,
                    cells: vec![cell(first, false), cell(second, true)],
                }
            })
            .collect();
        let columns = [("NAME", None), ("TONS", Some("source_ton_unverified"))];
        let header = header(&columns, size as u64);
        let bytes = encode(&header, &rows).unwrap();
        prop_assert_eq!(&bytes, &encode(&header, &rows).unwrap());
        prop_assert_eq!(decode(&bytes).unwrap(), rows);
    }
}
