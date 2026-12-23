//! Explicit, bounded BIFF8 worksheet tables from a real CFB Workbook stream.
//! This is an integer-table reader, not an Excel evaluator or display renderer.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::corpus::quarantine_worker::{Biff8WorkbookProvenance, WorkbookSelection};

use crate::dialect::DialectRow;
use crate::{FQUARRY_REF_261, FQUARRY_REF_265, IngestError, sha256_wire_digest};

use super::ole2::{dword, word, workbook_stream};

const MAX_RECORDS: u64 = 1_000_000;
const MAX_RECORD_BYTES: usize = 8224;
const MAX_STRINGS: usize = 250_000;
const MAX_STRING_BYTES: usize = 32 * 1024 * 1024;
const MAX_TABLE_BYTES: usize = 128 * 1024 * 1024;
/// Built-in number formats 0 to 4 show a number as itself: General, 0, 0.00, #,##0 and #,##0.00.
const LAST_PLAIN_FORMAT: u16 = 4;

pub(super) struct DecodedTable {
    pub text: String,
    pub provenance: Biff8WorkbookProvenance,
}

pub(super) fn decode_table(
    raw: &[u8],
    selection: &WorkbookSelection,
    dialect: &DialectRow,
) -> Result<DecodedTable, IngestError> {
    selection
        .validate()
        .map_err(|_| refusal("invalid_workbook_table_selection"))?;
    if selection.repeated_tables.is_some() {
        return Err(refusal("repeated_tables_require_xlsx"));
    }
    if selection.last_data_row > 65_536
        || selection
            .columns
            .iter()
            .any(|column| column.column_index().is_none_or(|index| index > 256))
    {
        return Err(refusal("biff8_table_coordinate_out_of_range"));
    }
    if dialect.delimiter != "\t" {
        return Err(refusal("unsupported_biff8_table_delimiter"));
    }
    let pii: BTreeSet<String> = dialect
        .pii_drop_columns
        .iter()
        .map(|name| name.to_ascii_uppercase())
        .collect();
    if selection.columns.iter().any(|column| {
        pii.contains(&column.expected_header.trim().to_ascii_uppercase())
            && !pii.contains(&column.output_header.to_ascii_uppercase())
    }) {
        return Err(IngestError::new(
            FQUARRY_REF_265,
            7,
            "G-DATA-CONF",
            "biff8_pii_column_mapping_refused",
            "A native personal-contact column cannot become a retained output column",
            "fquarry data dialect list",
        ));
    }
    let stream = workbook_stream(raw)?;
    let mut records_scanned = 0;
    let globals = Globals::read(&stream.bytes, &mut records_scanned)?;
    let selected = globals
        .sheets
        .iter()
        .find(|sheet| sheet.name == selection.sheet)
        .filter(|sheet| sheet.kind == 0)
        .ok_or_else(|| refusal("biff8_selected_worksheet_missing"))?;
    for sheet in &globals.sheets {
        if sheet.offset < globals.end || sheet.offset >= stream.bytes.len() {
            return Err(refusal("invalid_biff8_sheet_offset"));
        }
    }
    let end = globals
        .sheets
        .iter()
        .filter(|sheet| sheet.offset > selected.offset)
        .map(|sheet| sheet.offset)
        .min()
        .unwrap_or(stream.bytes.len());
    let (text, consumed_end) = selected_table(
        &stream.bytes,
        selected.offset,
        end,
        selection,
        &globals,
        &mut records_scanned,
    )?;
    Ok(DecodedTable {
        text,
        provenance: Biff8WorkbookProvenance {
            container_sha256: sha256_wire_digest(raw),
            workbook_stream_sha256: sha256_wire_digest(&stream.bytes),
            worksheet_sha256: sha256_wire_digest(&stream.bytes[selected.offset..consumed_end]),
            workbook_stream_bytes: stream.bytes.len() as u64,
            container_sectors: stream.container_sectors,
            records_scanned,
        },
    })
}

struct Record<'a> {
    kind: u16,
    data: &'a [u8],
    end: usize,
}

struct Records<'a, 'b> {
    bytes: &'a [u8],
    offset: usize,
    end: usize,
    count: &'b mut u64,
}

impl<'a> Records<'a, '_> {
    fn peek(&self) -> Result<Record<'a>, IngestError> {
        let header = self
            .bytes
            .get(self.offset..self.offset.saturating_add(4))
            .filter(|_| self.offset + 4 <= self.end)
            .ok_or_else(|| refusal("truncated_biff8_record"))?;
        let length = word(header, 2)? as usize;
        let end = self.offset + 4 + length;
        if length > MAX_RECORD_BYTES || end > self.end {
            return Err(refusal("invalid_biff8_record_length"));
        }
        Ok(Record {
            kind: word(header, 0)?,
            data: &self.bytes[self.offset + 4..end],
            end,
        })
    }

    fn next(&mut self) -> Result<Record<'a>, IngestError> {
        if *self.count >= MAX_RECORDS {
            return Err(refusal("biff8_record_budget_exceeded"));
        }
        let record = self.peek()?;
        self.offset = record.end;
        *self.count += 1;
        Ok(record)
    }
}

fn require_bof(record: &Record<'_>, kind: u16) -> Result<(), IngestError> {
    if record.kind != 0x0809
        || record.data.len() != 16
        || word(record.data, 0)? != 0x0600
        || word(record.data, 2)? != kind
    {
        return Err(refusal("unsupported_biff8_substream"));
    }
    Ok(())
}

struct Sheet {
    name: String,
    offset: usize,
    kind: u8,
}

struct CellFormat {
    number: u16,
    parent: Option<usize>,
}

struct Globals {
    sheets: Vec<Sheet>,
    strings: Vec<String>,
    formats: Vec<CellFormat>,
    end: usize,
}

impl Globals {
    fn read(bytes: &[u8], count: &mut u64) -> Result<Self, IngestError> {
        let mut records = Records {
            bytes,
            offset: 0,
            end: bytes.len(),
            count,
        };
        require_bof(&records.next()?, 0x0005)?;
        let mut result = Self {
            sheets: Vec::new(),
            strings: Vec::new(),
            formats: Vec::new(),
            end: 0,
        };
        let mut names = BTreeSet::new();
        let mut offsets = BTreeSet::new();
        let mut saw_sst = false;
        loop {
            let record = records.next()?;
            match record.kind {
                0x000A if record.data.is_empty() => {
                    result.end = record.end;
                    return Ok(result);
                }
                0x000A | 0x0809 => return Err(refusal("invalid_biff8_global_substream")),
                0x002F => return Err(refusal("encrypted_biff8_workbook")),
                0x0085 => {
                    let data = record.data;
                    if data.len() < 8
                        || data[4] > 2
                        || !matches!(data[5], 0 | 1 | 2 | 6)
                        || data[6] == 0
                        || data[6] > 31
                        || data[7] > 1
                    {
                        return Err(refusal("invalid_biff8_sheet_declaration"));
                    }
                    let name = unicode(&data[8..], data[6] as usize, data[7] == 1)?;
                    let offset = dword(data, 0)? as usize;
                    if !names.insert(name.to_ascii_lowercase())
                        || !offsets.insert(offset)
                        || result.sheets.len() >= 1024
                    {
                        return Err(refusal("duplicate_or_over_budget_biff8_sheet"));
                    }
                    result.sheets.push(Sheet {
                        name,
                        offset,
                        kind: data[5],
                    });
                }
                0x00FC => {
                    if saw_sst {
                        return Err(refusal("duplicate_biff8_shared_strings"));
                    }
                    saw_sst = true;
                    let mut segments = vec![record.data];
                    while records.offset < records.end && records.peek()?.kind == 0x003C {
                        segments.push(records.next()?.data);
                    }
                    result.strings = shared_strings(&segments)?;
                }
                0x00E0 => {
                    if record.data.len() != 20 || result.formats.len() >= 4096 {
                        return Err(refusal("invalid_or_over_budget_biff8_cell_format"));
                    }
                    let flags = word(record.data, 4)?;
                    let parent = (flags >> 4) as usize;
                    let parent = if flags & 4 != 0 && parent == 0x0FFF {
                        None
                    } else {
                        Some(parent)
                    };
                    result.formats.push(CellFormat {
                        number: word(record.data, 2)?,
                        parent,
                    });
                }
                // Excel stores its own currency and accounting formats (5 to 8, 41 to 44) in every
                // workbook. A selected cell that uses one refuses below. Only a new meaning for a
                // format that is accepted as plain could change a value unseen.
                0x041E if word(record.data, 0)? <= LAST_PLAIN_FORMAT => {
                    return Err(refusal("redefined_biff8_builtin_format"));
                }
                _ => {}
            }
        }
    }

    fn require_plain_format(&self, index: u16) -> Result<(), IngestError> {
        let mut current = Some(index as usize);
        let mut seen = BTreeSet::new();
        while let Some(index) = current {
            if !seen.insert(index) || seen.len() > 32 {
                return Err(refusal("invalid_biff8_format_inheritance"));
            }
            let format = self
                .formats
                .get(index)
                .ok_or_else(|| refusal("invalid_biff8_cell_format_index"))?;
            if format.number > LAST_PLAIN_FORMAT {
                return Err(refusal("unsupported_biff8_numeric_style"));
            }
            current = format.parent;
        }
        Ok(())
    }
}

fn unicode(bytes: &[u8], count: usize, wide: bool) -> Result<String, IngestError> {
    if bytes.len() != count * if wide { 2 } else { 1 } {
        return Err(refusal("invalid_biff8_unicode_length"));
    }
    let units: Vec<u16> = if wide {
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect()
    } else {
        bytes.iter().map(|byte| u16::from(*byte)).collect()
    };
    if units.contains(&0) {
        return Err(refusal("biff8_nul_text_forbidden"));
    }
    String::from_utf16(&units).map_err(|_| refusal("invalid_biff8_unicode"))
}

/// CONTINUE changes the character-width flag only when it interrupts character
/// data, never while moving between strings or over formatting/phonetic bytes.
struct StringSegments<'a> {
    parts: &'a [&'a [u8]],
    part: usize,
    offset: usize,
}

impl StringSegments<'_> {
    fn advance(&mut self) -> Result<(), IngestError> {
        while self.part < self.parts.len() && self.offset == self.parts[self.part].len() {
            self.part += 1;
            self.offset = 0;
        }
        if self.part >= self.parts.len() {
            return Err(refusal("truncated_biff8_shared_string"));
        }
        Ok(())
    }

    fn take(&mut self, count: usize) -> Result<&[u8], IngestError> {
        self.advance()?;
        let end = self
            .offset
            .checked_add(count)
            .ok_or_else(|| refusal("invalid_biff8_shared_string_length"))?;
        let value = self.parts[self.part]
            .get(self.offset..end)
            .ok_or_else(|| refusal("split_biff8_string_metadata"))?;
        self.offset = end;
        Ok(value)
    }

    fn skip(&mut self, mut count: usize) -> Result<(), IngestError> {
        while count > 0 {
            self.advance()?;
            let step = count.min(self.parts[self.part].len() - self.offset);
            self.offset += step;
            count -= step;
        }
        Ok(())
    }

    fn text(&mut self) -> Result<String, IngestError> {
        let header = self.take(3)?;
        let count = word(header, 0)? as usize;
        let flags = header[2];
        if count > 32767 || flags & !0x0D != 0 {
            return Err(refusal("unsupported_biff8_shared_string"));
        }
        let metadata_bytes =
            if flags & 8 != 0 { 2 } else { 0 } + if flags & 4 != 0 { 4 } else { 0 };
        if self.parts[self.part].len() - self.offset < metadata_bytes {
            return Err(refusal("split_biff8_string_metadata"));
        }
        let runs = if flags & 8 != 0 {
            word(self.take(2)?, 0)? as usize
        } else {
            0
        };
        let extended = if flags & 4 != 0 {
            dword(self.take(4)?, 0)? as usize
        } else {
            0
        };
        let mut wide = flags & 1 != 0;
        let mut units = Vec::with_capacity(count);
        while units.len() < count {
            if self.offset == self.parts[self.part].len() {
                self.advance()?;
                let flag = self.take(1)?[0];
                if flag > 1 {
                    return Err(refusal("invalid_biff8_continue_encoding"));
                }
                wide = flag == 1;
            }
            let bytes = self.take(if wide { 2 } else { 1 })?;
            units.push(if wide {
                u16::from_le_bytes([bytes[0], bytes[1]])
            } else {
                u16::from(bytes[0])
            });
        }
        for _ in 0..runs {
            // A complete FormatRun stays together even when the run array
            // continues in the next record. No character-width byte occurs here.
            self.take(4)?;
        }
        self.skip(extended)?;
        if units.contains(&0) {
            return Err(refusal("biff8_nul_text_forbidden"));
        }
        String::from_utf16(&units).map_err(|_| refusal("invalid_biff8_unicode"))
    }

    fn finished(&self) -> bool {
        self.parts
            .iter()
            .enumerate()
            .skip(self.part)
            .all(|(index, part)| part.len() == if index == self.part { self.offset } else { 0 })
    }
}

fn shared_strings(parts: &[&[u8]]) -> Result<Vec<String>, IngestError> {
    let mut cursor = StringSegments {
        parts,
        part: 0,
        offset: 0,
    };
    let header = cursor.take(8)?;
    let count = dword(header, 4)? as usize;
    if count > MAX_STRINGS || dword(header, 0)? < count as u32 {
        return Err(refusal("biff8_shared_string_budget_exceeded"));
    }
    let mut strings = Vec::new();
    let mut bytes = 0usize;
    for _ in 0..count {
        let value = cursor.text()?;
        bytes = bytes
            .checked_add(value.len())
            .filter(|bytes| *bytes <= MAX_STRING_BYTES)
            .ok_or_else(|| refusal("biff8_shared_string_budget_exceeded"))?;
        strings.push(value);
    }
    if !cursor.finished() {
        return Err(refusal("trailing_biff8_shared_string_bytes"));
    }
    Ok(strings)
}

struct SelectedCells<'a> {
    selection: &'a WorkbookSelection,
    columns: BTreeMap<u32, usize>,
    seen: BTreeSet<(u32, u32)>,
    values: BTreeMap<(u32, u32), String>,
    bytes: usize,
}

impl SelectedCells<'_> {
    fn selected_row(&self, row: u32) -> bool {
        row == self.selection.header_row
            || (self.selection.first_data_row..=self.selection.last_data_row).contains(&row)
    }

    fn insert(&mut self, row: u32, column: u32, value: &str) -> Result<(), IngestError> {
        if column > 256 {
            return Err(refusal("biff8_table_coordinate_out_of_range"));
        }
        if !self.selected_row(row) {
            return Ok(());
        }
        if !self.seen.insert((row, column)) || self.seen.len() > 2_000_000 {
            return Err(refusal("duplicate_or_over_budget_biff8_cell"));
        }
        if !self.columns.contains_key(&column) {
            if !value.is_empty() {
                return Err(refusal("unmapped_populated_biff8_column"));
            }
            return Ok(());
        }
        let cost = value
            .len()
            .checked_mul(2)
            .and_then(|size| size.checked_add(3))
            .ok_or_else(|| refusal("biff8_table_byte_budget_exceeded"))?;
        self.bytes = self
            .bytes
            .checked_add(cost)
            .filter(|size| *size <= MAX_TABLE_BYTES)
            .ok_or_else(|| refusal("biff8_table_byte_budget_exceeded"))?;
        self.values.insert((row, column), value.to_owned());
        Ok(())
    }

    fn intersects(&self, first_row: u32, last_row: u32, first_col: u32, last_col: u32) -> bool {
        let rows = (first_row..=last_row).contains(&self.selection.header_row)
            || (first_row <= self.selection.last_data_row
                && last_row >= self.selection.first_data_row);
        rows && self.columns.range(first_col..=last_col).next().is_some()
    }
}

fn selected_table(
    bytes: &[u8],
    offset: usize,
    end: usize,
    selection: &WorkbookSelection,
    globals: &Globals,
    count: &mut u64,
) -> Result<(String, usize), IngestError> {
    let mut records = Records {
        bytes,
        offset,
        end,
        count,
    };
    require_bof(&records.next()?, 0x0010)?;
    let columns = selection
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| (column.column_index().expect("validated column"), index))
        .collect();
    let mut cells = SelectedCells {
        selection,
        columns,
        seen: BTreeSet::new(),
        values: BTreeMap::new(),
        bytes: 0,
    };
    let consumed_end = loop {
        let record = records.next()?;
        let data = record.data;
        match record.kind {
            0x000A if data.is_empty() => break record.end,
            0x000A | 0x0809 => return Err(refusal("unsupported_nested_biff8_substream")),
            0x002F => return Err(refusal("encrypted_biff8_workbook")),
            // Value-bearing records from earlier BIFF versions cannot silently
            // become empty cells under a claimed BIFF8 BOF.
            0x0001..=0x0005 | 0x0007 | 0x0202 | 0x0206 | 0x0406 => {
                return Err(refusal("unsupported_legacy_biff_cell_record"));
            }
            0x0200 => {
                if data.len() != 14
                    || dword(data, 0)? > dword(data, 4)?
                    || dword(data, 4)? > 65_536
                    || word(data, 8)? > word(data, 10)?
                    || word(data, 10)? > 256
                {
                    return Err(refusal("invalid_biff8_dimensions"));
                }
            }
            0x0203 | 0x027E | 0x00FD | 0x0204 | 0x0201 | 0x0006 | 0x0205 | 0x00D6 => {
                let row = u32::from(word(data, 0)?) + 1;
                let column = u32::from(word(data, 2)?) + 1;
                let format = word(data, 4)?;
                if column > 256 {
                    return Err(refusal("biff8_table_coordinate_out_of_range"));
                }
                if !cells.selected_row(row) {
                    continue;
                }
                match record.kind {
                    0x0203 if data.len() == 14 => {
                        globals.require_plain_format(format)?;
                        let bits = u64::from_le_bytes(data[6..14].try_into().expect("eight bytes"));
                        cells.insert(row, column, &exact_number(bits, false)?.to_string())?;
                    }
                    0x027E if data.len() == 10 => {
                        globals.require_plain_format(format)?;
                        cells.insert(row, column, &exact_rk(dword(data, 6)?)?.to_string())?;
                    }
                    0x00FD if data.len() == 10 => {
                        let value = globals
                            .strings
                            .get(dword(data, 6)? as usize)
                            .ok_or_else(|| refusal("invalid_biff8_shared_string_index"))?;
                        cells.insert(row, column, value)?;
                    }
                    0x0204 if data.len() >= 9 && data[8] <= 1 => {
                        let value = unicode(&data[9..], word(data, 6)? as usize, data[8] == 1)?;
                        cells.insert(row, column, &value)?;
                    }
                    0x0201 if data.len() == 6 => cells.insert(row, column, "")?,
                    0x0006 => return Err(refusal("biff8_formula_cell")),
                    0x0205 | 0x00D6 => return Err(refusal("unsupported_biff8_cell_type")),
                    _ => return Err(refusal("invalid_biff8_cell_record")),
                }
            }
            0x00BD | 0x00BE => {
                let row = u32::from(word(data, 0)?) + 1;
                let first = word(data, 2)?;
                let last = word(data, data.len().saturating_sub(2))?;
                let stride = if record.kind == 0x00BD { 6 } else { 2 };
                if first > last
                    || last > 255
                    || data.len() != 6 + (usize::from(last - first) + 1) * stride
                {
                    return Err(refusal("invalid_biff8_multiple_cell_record"));
                }
                if cells.selected_row(row) {
                    for (index, entry) in data[4..data.len() - 2].chunks_exact(stride).enumerate() {
                        let column = u32::from(first) + index as u32 + 1;
                        if record.kind == 0x00BD {
                            globals.require_plain_format(word(entry, 0)?)?;
                            cells.insert(row, column, &exact_rk(dword(entry, 2)?)?.to_string())?;
                        } else {
                            cells.insert(row, column, "")?;
                        }
                    }
                }
            }
            0x00E5 => {
                let count = word(data, 0)? as usize;
                if data.len() != 2 + count * 8 {
                    return Err(refusal("invalid_biff8_merged_cells"));
                }
                for range in data[2..].as_chunks::<8>().0 {
                    let (first_row, last_row) = (
                        u32::from(word(range, 0)?) + 1,
                        u32::from(word(range, 2)?) + 1,
                    );
                    let (first_col, last_col) = (
                        u32::from(word(range, 4)?) + 1,
                        u32::from(word(range, 6)?) + 1,
                    );
                    if first_row > last_row || first_col > last_col || last_col > 256 {
                        return Err(refusal("invalid_biff8_merged_cells"));
                    }
                    if cells.intersects(first_row, last_row, first_col, last_col) {
                        return Err(refusal("biff8_selected_cells_merged"));
                    }
                }
            }
            0x01B0 | 0x01B1 | 0x0879 | 0x087A | 0x087B => {
                return Err(refusal("unsupported_biff8_conditional_format"));
            }
            0x0221 | 0x04BC | 0x0236 => {
                // Array/shared/table formulas describe six-byte Ref/RefU ranges.
                if data.len() < 6 {
                    return Err(refusal("invalid_biff8_formula_range"));
                }
                let (first, last) = (u32::from(word(data, 0)?) + 1, u32::from(word(data, 2)?) + 1);
                let (left, right) = (u32::from(data[4]) + 1, u32::from(data[5]) + 1);
                if first > last || left > right {
                    return Err(refusal("invalid_biff8_formula_range"));
                }
                if cells.intersects(first, last, left, right) {
                    return Err(refusal("biff8_formula_cell"));
                }
            }
            // Cached formula strings never supply an independent cell value:
            // every selected Formula record has already refused above.
            0x0207 => {}
            _ => {}
        }
    };
    for column in &selection.columns {
        let index = column.column_index().expect("validated column");
        if cells.values.get(&(selection.header_row, index)) != Some(&column.expected_header) {
            return Err(refusal("biff8_header_identity_mismatch"));
        }
    }
    let mut text = String::new();
    append_row(
        &mut text,
        selection
            .columns
            .iter()
            .map(|column| column.output_header.as_str()),
    )?;
    for row in selection.first_data_row..=selection.last_data_row {
        append_row(
            &mut text,
            selection.columns.iter().map(|column| {
                cells
                    .values
                    .get(&(row, column.column_index().expect("validated column")))
                    .map(String::as_str)
                    .unwrap_or("")
            }),
        )?;
    }
    Ok((text, consumed_end))
}

/// Decode the stored IEEE value exactly. No float arithmetic, rounding, or
/// string-to-float conversion can turn fractional production into integer tons.
fn exact_number(bits: u64, divide_by_100: bool) -> Result<i128, IngestError> {
    let exponent = ((bits >> 52) & 0x07FF) as i32;
    let fraction = bits & ((1u64 << 52) - 1);
    if exponent == 0x07FF {
        return Err(refusal("non_finite_biff8_number"));
    }
    let mut mantissa = u128::from(fraction | if exponent == 0 { 0 } else { 1u64 << 52 });
    if mantissa == 0 {
        return Ok(0);
    }
    let mut shift = if exponent == 0 {
        -1074
    } else {
        exponent - 1023 - 52
    };
    if divide_by_100 {
        // Cancel 100 = 25 * 2^2 before shifting, so a representable scaled
        // integer does not overflow an intermediate unscaled magnitude.
        if mantissa % 25 != 0 {
            return Err(refusal("non_integral_biff8_number"));
        }
        mantissa /= 25;
        shift -= 2;
    }
    let magnitude = if shift < 0 {
        let shift = shift.unsigned_abs();
        if shift >= 128 || mantissa & ((1u128 << shift) - 1) != 0 {
            return Err(refusal("non_integral_biff8_number"));
        }
        mantissa >> shift
    } else {
        let shift = shift as u32;
        if shift >= 128 || mantissa > (u128::MAX >> shift) {
            return Err(refusal("biff8_integer_out_of_range"));
        }
        mantissa << shift
    };
    let negative = bits >> 63 != 0;
    if negative && magnitude == 1u128 << 127 {
        return Ok(i128::MIN);
    }
    let value = i128::try_from(magnitude).map_err(|_| refusal("biff8_integer_out_of_range"))?;
    Ok(if negative { -value } else { value })
}

fn exact_rk(value: u32) -> Result<i128, IngestError> {
    if value & 2 != 0 {
        let integer = i128::from((value as i32) >> 2);
        if value & 1 == 0 {
            Ok(integer)
        } else if integer % 100 == 0 {
            Ok(integer / 100)
        } else {
            Err(refusal("non_integral_biff8_number"))
        }
    } else {
        exact_number(u64::from(value & !3) << 32, value & 1 != 0)
    }
}

fn append_row<'a>(
    output: &mut String,
    values: impl Iterator<Item = &'a str>,
) -> Result<(), IngestError> {
    for (index, value) in values.enumerate() {
        let cost = value
            .len()
            .checked_mul(2)
            .and_then(|size| size.checked_add(3))
            .ok_or_else(|| refusal("biff8_table_byte_budget_exceeded"))?;
        if output
            .len()
            .checked_add(cost)
            .is_none_or(|size| size > MAX_TABLE_BYTES)
        {
            return Err(refusal("biff8_table_byte_budget_exceeded"));
        }
        if index > 0 {
            output.push('\t');
        }
        output.push('"');
        for character in value.chars() {
            output.push(character);
            if character == '"' {
                output.push('"');
            }
        }
        output.push('"');
    }
    output.push('\n');
    Ok(())
}

pub(super) fn refusal(reason: &'static str) -> IngestError {
    IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        reason,
        "BIFF8 input does not satisfy the explicitly selected, bounded integer-table contract",
        "fquarry data dialect list",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_numbers_are_exact_including_large_integers_and_signed_boundary() {
        for (bits, expected) in [
            (0, 0),
            (0x8000_0000_0000_0000, 0),
            (0x4039_0000_0000_0000, 25),
            (0x4340_0000_0000_0001, 9_007_199_254_740_994),
            (0xC340_0000_0000_0001, -9_007_199_254_740_994),
            (0xC7E0_0000_0000_0000, i128::MIN),
            (0x47DF_FFFF_FFFF_FFFF, i128::MAX - ((1i128 << 74) - 1)),
        ] {
            assert_eq!(exact_number(bits, false).unwrap(), expected);
        }
        for bits in [0x3FE0_0000_0000_0000, 1] {
            assert_eq!(
                exact_number(bits, false).unwrap_err().reason,
                "non_integral_biff8_number"
            );
        }
        for bits in [0x47E0_0000_0000_0000, 0x47F0_0000_0000_0000] {
            assert_eq!(
                exact_number(bits, false).unwrap_err().reason,
                "biff8_integer_out_of_range"
            );
        }
        for bits in [0x7FF0_0000_0000_0000, 0x7FF8_0000_0000_0000] {
            assert_eq!(
                exact_number(bits, false).unwrap_err().reason,
                "non_finite_biff8_number"
            );
        }
    }

    #[test]
    fn rk_integer_float_and_decimal_scaling_never_round() {
        for (value, expected) in [
            ((25u32 << 2) | 2, 25),
            (((-25i32 as u32) << 2) | 2, -25),
            ((2500u32 << 2) | 3, 25),
            (((-2500i32 as u32) << 2) | 3, -25),
            (0x4039_0000, 25),
            (0x40A3_8801, 25),
        ] {
            assert_eq!(exact_rk(value).unwrap(), expected);
        }
        assert_eq!(
            exact_rk((25 << 2) | 3).unwrap_err().reason,
            "non_integral_biff8_number"
        );
    }

    #[test]
    fn continued_sst_switches_character_width_and_keeps_rich_run_boundaries() {
        let mut first = [3u32.to_le_bytes(), 3u32.to_le_bytes()].concat();
        first.extend_from_slice(&[6, 0, 0, b'N', b'o', b'r']);
        let second = [
            1, b't', 0, b'h', 0, 0xE9, 0, 2, 0, 1, 0x3D, 0xD8, 0xA7, 0xDE, 2, 0, 9, 2, 0, b'X', 0,
            b'Y', 0, 0, 0, 0, 0,
        ];
        let third = [1, 0, 0, 0];
        assert_eq!(
            shared_strings(&[&first, &second, &third]).unwrap(),
            ["Northé", "🚧", "XY"]
        );
        let partial_run = &second[..second.len() - 2];
        assert_eq!(
            shared_strings(&[&first, partial_run, &[0, 0, 1, 0, 0, 0]])
                .unwrap_err()
                .reason,
            "split_biff8_string_metadata"
        );
    }

    #[test]
    fn string_counts_and_record_counts_cannot_drive_unbounded_allocations() {
        let header = [u32::MAX.to_le_bytes(), u32::MAX.to_le_bytes()].concat();
        assert_eq!(
            shared_strings(&[&header]).unwrap_err().reason,
            "biff8_shared_string_budget_exceeded"
        );
        let mut count = MAX_RECORDS;
        let mut records = Records {
            bytes: &[0x0A, 0, 0, 0],
            offset: 0,
            end: 4,
            count: &mut count,
        };
        assert_eq!(
            records.next().err().unwrap().reason,
            "biff8_record_budget_exceeded"
        );
        let split_character: &[u8] = &[1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 1, b'A'];
        assert_eq!(
            shared_strings(&[split_character, &[1, 0]])
                .unwrap_err()
                .reason,
            "split_biff8_string_metadata"
        );
        let split_metadata: &[u8] = &[1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 8];
        assert_eq!(
            shared_strings(&[split_metadata, &[1, 0, b'A', 0, 0, 0, 0]])
                .unwrap_err()
                .reason,
            "split_biff8_string_metadata"
        );
    }
}
