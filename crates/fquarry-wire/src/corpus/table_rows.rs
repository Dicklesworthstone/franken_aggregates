//! The accepted rows of one publisher table, stored as one content-addressed object (BD-019.07).
//!
//! `ingest` writes the object after quarantine. Main reads it to work out a claim, so a number is always
//! computed from rows whose digest was checked and is never copied from a summary.
//!
//! The first line is the header in canonical JSON. Each further line is one row, in the order of the file:
//! `[row number, 1 for a duplicate candidate or 0, cells...]`, with the cells in the order of the header's
//! columns. A cell is a number, a string, `null` for an empty cell, `{"absent":…,"printed":…}` for a value
//! the publisher withheld or did not give, or `{"int":"…"}` for an integer that JSON numbers cannot carry.
//! Every row has exactly one spelling, so equal rows give an equal digest.

use std::io::{self, Write};

use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use sha2::{Digest as _, Sha256};

use super::quarantine_worker::{
    QuarantineWorkerReply, QuarantineWorkerRequest, QuarantineWorkerResult,
    QuarantineWorkerSummary, WORKER_REPLY_BUDGET, decode_worker_reply,
};
use super::{ArtifactOriginWire, CORPUS_WIRE_BUDGET, is_zero_digest};
use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::exact::PosixNanos;
use crate::{WireDigest, WireError, WireErrorKind};

pub const ACCEPTED_ROWS_SCHEMA: &str = "fquarry.accepted-rows.v1";
pub const ADOPTION_SCHEMA: &str = "fquarry.adoption.v1";
pub const ADOPTION_BUDGET: DecodeBudget = DecodeBudget::new(128 * 1024, 256 * 1024, 14, 8192);
/// Largest row object that a reader takes.
pub const MAX_ACCEPTED_ROWS_BYTES: u64 = 512 * 1024 * 1024;
/// Integers up to this size are JSON numbers.
const MAX_JSON_INTEGER: i128 = (1 << 53) - 1;

/// One captured file that ingest took over from the mirror: which receipt vouched for it, how it was
/// parsed, and which row object holds its accepted rows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdoptionRecord {
    pub schema: String,
    pub receipt_sha256: WireDigest,
    pub retrieved_url: String,
    pub retrieved_at: PosixNanos,
    /// The receipt's outcome: `Live` or `ArchivedSubstitute`.
    pub endpoint_status: String,
    pub origin: ArtifactOriginWire,
    /// The day of the capture in UTC.
    pub vintage_tag: String,
    pub terms_sha256: WireDigest,
    pub rows_sha256: WireDigest,
    /// Source, dialect, table selection and the digest of the captured file.
    pub request: QuarantineWorkerRequest,
    pub summary: QuarantineWorkerSummary,
}

impl AdoptionRecord {
    /// Applies the checks that main makes on a worker's reply, and those on the record's own fields.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let (record, _): (Self, _) = from_strict_json(bytes, ADOPTION_BUDGET)?;
        if record.schema != ADOPTION_SCHEMA {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!("expected adoption schema `{ADOPTION_SCHEMA}`"),
            ));
        }
        if [
            &record.receipt_sha256,
            &record.terms_sha256,
            &record.rows_sha256,
        ]
        .into_iter()
        .any(is_zero_digest)
            || !matches!(
                record.endpoint_status.as_str(),
                "Live" | "ArchivedSubstitute"
            )
            || record.vintage_tag.is_empty()
        {
            return Err(invalid("the adoption record is incomplete"));
        }
        let reply = QuarantineWorkerReply {
            request: record.request.clone(),
            result: QuarantineWorkerResult::Accepted {
                summary: Box::new(record.summary.clone()),
            },
        };
        let reply = to_jcs_bytes(&reply, WORKER_REPLY_BUDGET)?;
        decode_worker_reply(&reply, &record.request, 0)?;
        Ok(record)
    }

    /// Whether a row object is the one this record describes.
    pub fn describes(&self, header: &AcceptedRowsHeader) -> bool {
        header.source_id == self.request.source_id
            && header.dialect_id == self.request.dialect_id
            && header.content_sha256 == self.request.content_sha256
            && header.report_sha256 == self.summary.report.quarantine_sha256
            && header.rows == self.summary.report.rows_accepted
    }
}

/// Explicit wrapper isolating free-text fields from trusted numeric/identifier channels (`ADR-DATA-05`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Untrusted<T>(T);

impl<T> Untrusted<T> {
    pub fn new(inner: T) -> Self {
        Self(inner)
    }

    pub fn as_untrusted(&self) -> &T {
        &self.0
    }
}

/// Typed absence classification for agency-suppressed or uncollected cells (`INV-DATA-6`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbsenceReason {
    AgencySuppressed,
    NotObservable,
    Redacted,
}

/// A column whose mark says that other columns of the same row hold no figure, though the publisher
/// prints 0 in them (`withheld_by_flag` in `FMT-DIALECT-1`). An empty flag says that the figures stand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WithheldByFlag {
    /// Header of the column with the mark, spelled as in the file.
    pub flag: String,
    /// Marks with which the agency withholds the figures.
    pub withheld: Vec<String>,
    /// Marks that the publisher prints and does not explain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unexplained: Vec<String>,
    /// Headers of the columns that the mark speaks for.
    pub columns: Vec<String>,
}

impl WithheldByFlag {
    /// Why a marked row has no figures. `None` for a mark that the registry does not name.
    pub fn reason(&self, mark: &str) -> Option<AbsenceReason> {
        if self.withheld.iter().any(|known| known == mark) {
            Some(AbsenceReason::AgencySuppressed)
        } else if self.unexplained.iter().any(|known| known == mark) {
            Some(AbsenceReason::NotObservable)
        } else {
            None
        }
    }
}

/// Typed cell value emitted by `ImportQuarantineRegion`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CellValue {
    Integer {
        value: i128,
        unit_native: String,
    },
    Text {
        value: Untrusted<String>,
    },
    Absent {
        raw_token: String,
        reason: AbsenceReason,
    },
    Empty,
}

/// One column of the table. `unit_native` is set when the column holds an integer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptedColumn {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_native: Option<String>,
}

/// What the rows are and where they came from. Nothing here depends on when or how often the file was
/// adopted, so the same file parsed the same way always gives the same object.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptedRowsHeader {
    pub schema: String,
    pub source_id: String,
    pub dialect_id: String,
    /// The captured file.
    pub content_sha256: WireDigest,
    /// `QuarantineReportWire::quarantine_sha256` of the parse that accepted these rows.
    pub report_sha256: WireDigest,
    pub columns: Vec<AcceptedColumn>,
    pub rows: u64,
}

impl AcceptedRowsHeader {
    /// Position of a column by its exact name.
    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column.name == name)
    }

    fn check(&self) -> Result<(), WireError> {
        if self.schema != ACCEPTED_ROWS_SCHEMA {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!("expected row object schema `{ACCEPTED_ROWS_SCHEMA}`"),
            ));
        }
        let mut names: Vec<&str> = self.columns.iter().map(|c| c.name.as_str()).collect();
        names.sort_unstable();
        if names.first().is_none_or(|name| name.is_empty())
            || names.windows(2).any(|pair| pair[0] == pair[1])
        {
            return Err(invalid(
                "a row object needs named columns without duplicates",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedRow {
    /// Position among the data rows of the publisher's table, from 1.
    pub row_number: u64,
    pub is_duplicate_candidate: bool,
    pub cells: Vec<CellValue>,
}

/// Writes a row object row by row. The caller hashes and stores the bytes.
pub struct AcceptedRowsWriter<W> {
    out: W,
    header: AcceptedRowsHeader,
    written: u64,
    last_row: u64,
}

impl<W: Write> AcceptedRowsWriter<W> {
    pub fn new(mut out: W, header: AcceptedRowsHeader) -> io::Result<Self> {
        header.check().map_err(io::Error::other)?;
        let bytes = to_jcs_bytes(&header, CORPUS_WIRE_BUDGET).map_err(io::Error::other)?;
        out.write_all(&bytes)?;
        out.write_all(b"\n")?;
        Ok(Self {
            out,
            header,
            written: 0,
            last_row: 0,
        })
    }

    pub fn push(&mut self, row: &AcceptedRow) -> io::Result<()> {
        check_row(&self.header, self.last_row, row).map_err(io::Error::other)?;
        write_row(&mut self.out, row)?;
        self.last_row = row.row_number;
        self.written += 1;
        Ok(())
    }

    /// Fails unless the header's number of rows was written.
    pub fn finish(mut self) -> io::Result<W> {
        if self.written != self.header.rows {
            return Err(io::Error::other(invalid(format!(
                "the header names {} rows and {} were written",
                self.header.rows, self.written
            ))));
        }
        self.out.flush()?;
        Ok(self.out)
    }
}

/// Reads a row object whose digest matches. Iterate to the end: the last step checks the row count.
pub struct AcceptedRowsReader<'a> {
    header: AcceptedRowsHeader,
    rest: &'a [u8],
    read: u64,
    last_row: u64,
    done: bool,
}

impl<'a> AcceptedRowsReader<'a> {
    pub fn open(bytes: &'a [u8], expected: &WireDigest) -> Result<Self, WireError> {
        let mut actual = String::with_capacity(64);
        for byte in Sha256::digest(bytes) {
            actual.push_str(&format!("{byte:02x}"));
        }
        if actual != expected.as_str() {
            return Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                "the row object does not have the expected SHA-256",
            ));
        }
        let (line, rest) = split_line(bytes)?;
        let (header, canonical): (AcceptedRowsHeader, _) =
            from_strict_json(line, CORPUS_WIRE_BUDGET)?;
        if canonical != line {
            return Err(invalid("the row object's header is not canonical"));
        }
        header.check()?;
        Ok(Self {
            header,
            rest,
            read: 0,
            last_row: 0,
            done: false,
        })
    }

    pub fn header(&self) -> &AcceptedRowsHeader {
        &self.header
    }

    fn read_row(&mut self) -> Result<AcceptedRow, WireError> {
        let (line, rest) = split_line(self.rest)?;
        let stored: StoredRow =
            serde_json::from_slice(line).map_err(|_| invalid("malformed line in a row object"))?;
        let row = stored.typed(&self.header)?;
        check_row(&self.header, self.last_row, &row)?;
        let mut again = Vec::with_capacity(line.len() + 1);
        write_row(&mut again, &row).map_err(|_| invalid("row encoding"))?;
        if again.strip_suffix(b"\n") != Some(line) {
            return Err(invalid("a stored row is not in its one spelling"));
        }
        self.rest = rest;
        self.last_row = row.row_number;
        self.read += 1;
        Ok(row)
    }
}

impl Iterator for AcceptedRowsReader<'_> {
    type Item = Result<AcceptedRow, WireError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        if self.rest.is_empty() {
            self.done = true;
            return (self.read != self.header.rows).then(|| {
                Err(invalid(format!(
                    "the header names {} rows and the object holds {}",
                    self.header.rows, self.read
                )))
            });
        }
        let row = self.read_row();
        self.done = row.is_err();
        Some(row)
    }
}

/// The stored spelling of a row. The unit of an integer is in the header.
#[derive(Deserialize)]
struct StoredRow(Vec<StoredCell>);

#[derive(Deserialize)]
#[serde(untagged)]
enum StoredCell {
    Empty(()),
    Integer(i64),
    Text(String),
    Large(LargeInteger),
    Absent(AbsentCell),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LargeInteger {
    int: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AbsentCell {
    absent: AbsenceReason,
    printed: String,
}

impl StoredRow {
    fn typed(self, header: &AcceptedRowsHeader) -> Result<AcceptedRow, WireError> {
        let mut stored = self.0.into_iter();
        let (Some(StoredCell::Integer(row_number)), Some(StoredCell::Integer(duplicate))) =
            (stored.next(), stored.next())
        else {
            return Err(invalid("a stored row starts with its number and its flag"));
        };
        let row_number =
            u64::try_from(row_number).map_err(|_| invalid("a row number is not negative"))?;
        if stored.len() != header.columns.len() || !(0..=1).contains(&duplicate) {
            return Err(invalid("a stored row does not have the header's columns"));
        }
        let mut cells = Vec::with_capacity(stored.len());
        for (cell, column) in stored.zip(&header.columns) {
            cells.push(match cell {
                StoredCell::Empty(()) => CellValue::Empty,
                StoredCell::Text(text) => CellValue::Text {
                    value: Untrusted::new(text),
                },
                StoredCell::Absent(AbsentCell { absent, printed }) => CellValue::Absent {
                    raw_token: printed,
                    reason: absent,
                },
                StoredCell::Integer(value) => integer(i128::from(value), column)?,
                StoredCell::Large(LargeInteger { int }) => {
                    let value = int
                        .parse()
                        .map_err(|_| invalid("a stored integer does not fit"))?;
                    integer(value, column)?
                }
            });
        }
        Ok(AcceptedRow {
            row_number,
            is_duplicate_candidate: duplicate == 1,
            cells,
        })
    }
}

fn integer(value: i128, column: &AcceptedColumn) -> Result<CellValue, WireError> {
    let unit_native = column
        .unit_native
        .clone()
        .ok_or_else(|| invalid("an integer needs its column's unit"))?;
    Ok(CellValue::Integer { value, unit_native })
}

struct CellSpelling<'a>(&'a CellValue);

impl Serialize for CellSpelling<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            CellValue::Empty => serializer.serialize_unit(),
            CellValue::Text { value } => serializer.serialize_str(value.as_untrusted()),
            CellValue::Integer { value, .. } => match i64::try_from(*value) {
                Ok(small) if value.abs() <= MAX_JSON_INTEGER => serializer.serialize_i64(small),
                _ => {
                    let mut map = serializer.serialize_map(Some(1))?;
                    map.serialize_entry("int", &value.to_string())?;
                    map.end()
                }
            },
            CellValue::Absent { raw_token, reason } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("absent", reason)?;
                map.serialize_entry("printed", raw_token)?;
                map.end()
            }
        }
    }
}

fn write_row<W: Write>(out: &mut W, row: &AcceptedRow) -> io::Result<()> {
    write!(
        out,
        "[{},{}",
        row.row_number,
        u8::from(row.is_duplicate_candidate)
    )?;
    for cell in &row.cells {
        out.write_all(b",")?;
        serde_json::to_writer(&mut *out, &CellSpelling(cell))?;
    }
    out.write_all(b"]\n")
}

/// Rows keep the order of the file, and an integer has the unit of its column.
fn check_row(
    header: &AcceptedRowsHeader,
    last_row: u64,
    row: &AcceptedRow,
) -> Result<(), WireError> {
    if row.row_number <= last_row {
        return Err(invalid("stored rows keep the order of the file"));
    }
    if row.cells.len() != header.columns.len() {
        return Err(invalid("a row does not have the header's columns"));
    }
    let foreign_unit = row.cells.iter().zip(&header.columns).any(|(cell, column)| {
        matches!(cell, CellValue::Integer { unit_native, .. }
            if Some(unit_native) != column.unit_native.as_ref())
    });
    if foreign_unit {
        return Err(invalid("an integer has another unit than its column"));
    }
    Ok(())
}

fn split_line(bytes: &[u8]) -> Result<(&[u8], &[u8]), WireError> {
    let end = bytes
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or_else(|| invalid("the row object ends inside a line"))?;
    Ok((&bytes[..end], &bytes[end + 1..]))
}

fn invalid(message: impl Into<String>) -> WireError {
    WireError::new(WireErrorKind::InvalidPayloadHeader, message)
}
