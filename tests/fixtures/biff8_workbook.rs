//! Deterministic synthetic CFB/BIFF8 bytes. No publisher data, parser dependency,
//! floating-point writer, or source-qualification evidence is used here.
#![allow(dead_code)]

pub struct SyntheticWorkbook {
    pub container: Vec<u8>,
    pub workbook_stream: Vec<u8>,
    pub worksheet: Vec<u8>,
}

pub fn selected_workbook() -> SyntheticWorkbook {
    workbook_with_worksheet(selected_worksheet())
}

pub fn workbook_with_worksheet(worksheet: Vec<u8>) -> SyntheticWorkbook {
    workbook_with_parts(worksheet, Vec::new(), shared_strings())
}

pub fn workbook_with_parts(
    worksheet: Vec<u8>,
    extra_globals: Vec<u8>,
    strings: Vec<u8>,
) -> SyntheticWorkbook {
    let mut stream = bof(0x0005);
    let mut style = vec![0u8; 20];
    put16(&mut style, 4, 0xFFF5);
    stream.extend(record(0x00E0, &style));
    let cell = vec![0u8; 20];
    stream.extend(record(0x00E0, &cell));
    stream.extend(strings);
    stream.extend(extra_globals);
    let older_offset = stream.len() + 4;
    stream.extend(bound_sheet("2024", 0));
    let selected_offset = stream.len() + 4;
    stream.extend(bound_sheet("2025", 0));
    stream.extend(record(0x000A, &[]));
    let older_start = stream.len() as u32;
    put32(&mut stream, older_offset, older_start);
    stream.extend(bof(0x0010));
    stream.extend(label(2, 0, "WRONG_YEAR_HEADER"));
    stream.extend(number(3, 1, 0x408F_3800_0000_0000)); // exactly 999
    stream.extend(record(0x000A, &[]));
    let selected_start = stream.len() as u32;
    put32(&mut stream, selected_offset, selected_start);
    stream.extend_from_slice(&worksheet);
    // Normal FAT stream: CFB's mini-stream cutoff is 4096 bytes. Padding is
    // outside every BIFF substream and is included in the stream digest.
    stream.resize(stream.len().max(4096), 0);
    SyntheticWorkbook {
        container: compound_file(&stream),
        workbook_stream: stream,
        worksheet,
    }
}

pub fn selected_worksheet() -> Vec<u8> {
    let mut sheet = bof(0x0010);
    let mut dimensions = vec![0u8; 14];
    put32(&mut dimensions, 0, 2);
    put32(&mut dimensions, 4, 8);
    put16(&mut dimensions, 10, 5);
    sheet.extend(record(0x0200, &dimensions));
    for column in 0..5 {
        sheet.extend(label_sst(2, column, column as u32));
    }
    let mut hidden = vec![0u8; 16];
    put16(&mut hidden, 0, 3);
    put16(&mut hidden, 4, 5);
    put16(&mut hidden, 6, 255);
    hidden[12] = 0x20;
    sheet.extend(record(0x0208, &hidden));
    sheet.extend(label_sst(3, 0, 5));
    sheet.extend(number(3, 1, 0x4039_0000_0000_0000)); // 25
    sheet.extend(label_sst(3, 2, 8));
    sheet.extend(rk(3, 4, encoded_rk(7)));
    sheet.extend(label_sst(4, 0, 6));
    sheet.extend(rk(4, 1, encoded_rk(125)));
    sheet.extend(label_sst(4, 2, 9));
    sheet.extend(number(4, 4, 0x4024_0000_0000_0000)); // 10
    // Row 6 is intentionally absent: it must remain an empty selected row.
    sheet.extend(label_sst(6, 0, 7));
    sheet.extend(label_sst(6, 1, 10));
    sheet.extend(label_sst(6, 2, 9));
    sheet.extend(number(7, 1, 0x4062_C000_0000_0000)); // 150
    sheet.extend(label_sst(7, 3, 11));
    sheet.extend(rk(7, 4, encoded_rk(17)));
    sheet.extend(record(0x000A, &[]));
    sheet
}

pub fn shared_strings() -> Vec<u8> {
    let values = [
        "Permit",
        "Native Tons",
        "Company",
        "Kind",
        "Hours",
        "P1",
        "P2",
        "P3",
        "Total Recycling Corp",
        "North & \"Synthetic\"\nQuarry",
        "W",
        "SUBTOTAL",
    ];
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&13u32.to_le_bytes());
    bytes.extend_from_slice(&(values.len() as u32).to_le_bytes());
    for value in values {
        let units: Vec<u16> = value.encode_utf16().collect();
        bytes.extend_from_slice(&(units.len() as u16).to_le_bytes());
        bytes.push(1);
        for unit in units {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    }
    record(0x00FC, &bytes)
}

pub fn bof(kind: u16) -> Vec<u8> {
    let mut payload = vec![0u8; 16];
    put16(&mut payload, 0, 0x0600);
    put16(&mut payload, 2, kind);
    put16(&mut payload, 4, 0x0DBB);
    put16(&mut payload, 6, 0x07CC);
    put32(&mut payload, 8, 0x0000_0041);
    put32(&mut payload, 12, 0x0000_0006);
    record(0x0809, &payload)
}

fn bound_sheet(name: &str, offset: u32) -> Vec<u8> {
    let mut payload = offset.to_le_bytes().to_vec();
    payload.extend_from_slice(&[0, 0, name.len() as u8, 0]);
    payload.extend_from_slice(name.as_bytes());
    record(0x0085, &payload)
}

pub fn record(kind: u16, payload: &[u8]) -> Vec<u8> {
    assert!(payload.len() <= 8224);
    let mut bytes = kind.to_le_bytes().to_vec();
    bytes.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

pub fn cell(row: u16, column: u16) -> Vec<u8> {
    [row.to_le_bytes(), column.to_le_bytes(), 1u16.to_le_bytes()].concat()
}

pub fn label(row: u16, column: u16, text: &str) -> Vec<u8> {
    let mut payload = cell(row, column);
    let units: Vec<u16> = text.encode_utf16().collect();
    payload.extend_from_slice(&(units.len() as u16).to_le_bytes());
    payload.push(1);
    for unit in units {
        payload.extend_from_slice(&unit.to_le_bytes());
    }
    record(0x0204, &payload)
}

pub fn label_sst(row: u16, column: u16, index: u32) -> Vec<u8> {
    let mut payload = cell(row, column);
    payload.extend_from_slice(&index.to_le_bytes());
    record(0x00FD, &payload)
}

pub fn number(row: u16, column: u16, bits: u64) -> Vec<u8> {
    let mut payload = cell(row, column);
    payload.extend_from_slice(&bits.to_le_bytes());
    record(0x0203, &payload)
}

pub fn encoded_rk(value: i32) -> u32 {
    ((value as u32) << 2) | 2
}

pub fn rk(row: u16, column: u16, value: u32) -> Vec<u8> {
    let mut payload = cell(row, column);
    payload.extend_from_slice(&value.to_le_bytes());
    record(0x027E, &payload)
}

/// Small real CFB v3 container with one Workbook stream. Both mini-stream and
/// normal FAT layouts are independently written from their on-disk constants.
pub fn compound_file(stream: &[u8]) -> Vec<u8> {
    const END: u32 = 0xFFFF_FFFE;
    const FREE: u32 = 0xFFFF_FFFF;
    let mini = stream.len() < 4096;
    let data_start = if mini { 3usize } else { 2 };
    let logical_size = if mini {
        stream.len().div_ceil(64) * 64
    } else {
        stream.len()
    };
    let data_sectors = logical_size.div_ceil(512);
    let sectors = data_start + data_sectors;
    assert!(sectors <= 128 && !stream.is_empty());
    let mut raw = vec![0u8; (sectors + 1) * 512];
    raw[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    put16(&mut raw, 24, 0x003E);
    put16(&mut raw, 26, 3);
    put16(&mut raw, 28, 0xFFFE);
    put16(&mut raw, 30, 9);
    put16(&mut raw, 32, 6);
    put32(&mut raw, 44, 1);
    put32(&mut raw, 48, 1);
    put32(&mut raw, 56, 4096);
    put32(&mut raw, 60, if mini { 2 } else { END });
    put32(&mut raw, 64, if mini { 1 } else { 0 });
    put32(&mut raw, 68, END);
    raw[76..512].fill(0xFF);
    put32(&mut raw, 76, 0);
    raw[512..1024].fill(0xFF);
    put32(&mut raw, 512, 0xFFFF_FFFD);
    put32(&mut raw, 516, END);
    if mini {
        put32(&mut raw, 520, END);
    }
    for index in data_start..sectors {
        put32(
            &mut raw,
            512 + index * 4,
            if index + 1 == sectors {
                END
            } else {
                (index + 1) as u32
            },
        );
    }
    let root = directory_entry(
        "Root Entry",
        5,
        1,
        if mini { data_start as u32 } else { END },
        if mini { logical_size as u64 } else { 0 },
    );
    let book = directory_entry(
        "Workbook",
        2,
        FREE,
        if mini { 0 } else { data_start as u32 },
        stream.len() as u64,
    );
    raw[1024..1152].copy_from_slice(&root);
    raw[1152..1280].copy_from_slice(&book);
    if mini {
        raw[1536..2048].fill(0xFF);
        let mini_count = stream.len().div_ceil(64);
        for index in 0..mini_count {
            put32(
                &mut raw,
                1536 + index * 4,
                if index + 1 == mini_count {
                    END
                } else {
                    (index + 1) as u32
                },
            );
        }
    }
    let start = (data_start + 1) * 512;
    raw[start..start + stream.len()].copy_from_slice(stream);
    raw
}

fn directory_entry(name: &str, kind: u8, child: u32, start: u32, size: u64) -> [u8; 128] {
    let mut entry = [0u8; 128];
    for (index, unit) in name.encode_utf16().enumerate() {
        put16(&mut entry, index * 2, unit);
    }
    put16(
        &mut entry,
        64,
        ((name.encode_utf16().count() + 1) * 2) as u16,
    );
    entry[66] = kind;
    entry[67] = 1;
    put32(&mut entry, 68, 0xFFFF_FFFF);
    put32(&mut entry, 72, 0xFFFF_FFFF);
    put32(&mut entry, 76, child);
    put32(&mut entry, 116, start);
    entry[120..128].copy_from_slice(&size.to_le_bytes());
    entry
}

pub fn put16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

pub fn put32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}
