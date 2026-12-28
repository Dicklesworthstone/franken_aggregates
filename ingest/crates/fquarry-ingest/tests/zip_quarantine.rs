//! Synthetic ZIP containers exercise real decompression and integrity checks. These
//! fixtures are not mirrored MSHA data and cannot satisfy real-corpus admission gates.

use std::io::{Cursor, Write};

use fquarry_ingest::dialect::DialectRegistryFile;
use fquarry_ingest::quarantine::{
    MAX_ZIP_ENTRIES, MAX_ZIP_MEMBER_BYTES, QuarantineOptions, quarantine_bytes,
};
use fquarry_ingest::{IngestError, sha256_wire_digest};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const DIALECTS: &str = include_str!("../../../../registries/dialects.toml");
const ROWS: &[u8] =
    b"MINE_ID|CURRENT_MINE_NAME|HOURS\r\n4100001|\"San Jos\xe9 \"Quarry\"\"|12500\r\n";

fn archive(entries: &[(&str, &[u8])], method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(method);
    for (name, bytes) in entries {
        if name.ends_with('/') {
            writer.add_directory(*name, options).unwrap();
        } else {
            writer.start_file(*name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
    }
    writer.finish().unwrap().into_inner()
}

fn quarantine(raw: &[u8]) -> Result<fquarry_ingest::quarantine::QuarantineOutcome, IngestError> {
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS).unwrap();
    let dialect = registry
        .require_dialect("msha_pipe_zip_v1", "msha.mines")
        .unwrap();
    quarantine_bytes("msha.mines", dialect, raw, &QuarantineOptions::default())
}

fn assert_refuses(raw: &[u8], reason: &str) {
    let error = quarantine(raw).unwrap_err();
    assert_eq!(error.code, "FQUARRY-REF-261");
    assert_eq!(error.exit_code, 8);
    assert_eq!(error.reason, reason);
}

fn central_offsets(raw: &[u8]) -> Vec<usize> {
    let end = raw.len() - 22;
    assert_eq!(&raw[end..end + 4], b"PK\x05\x06");
    let mut at = u32::from_le_bytes(raw[end + 16..end + 20].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(raw[end + 10..end + 12].try_into().unwrap());
    let mut offsets = Vec::new();
    for _ in 0..count {
        offsets.push(at);
        let field = |offset: usize| {
            u16::from_le_bytes(raw[at + offset..at + offset + 2].try_into().unwrap()) as usize
        };
        at += 46 + field(28) + field(30) + field(32);
    }
    offsets
}

fn local_offset(raw: &[u8], central: usize) -> usize {
    u32::from_le_bytes(raw[central + 42..central + 46].try_into().unwrap()) as usize
}

#[test]
fn stored_and_deflated_archives_preserve_plain_text_rows_and_original_digests() {
    let plain = quarantine(ROWS).unwrap();
    assert!(plain.zip_member.is_none());
    assert_eq!(plain.report.rows_in, 1);
    for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
        let raw = archive(
            &[
                ("data/", b""),
                ("README.md", b"Synthetic fixture"),
                ("data/Mines.TXT", ROWS),
            ],
            method,
        );
        let out = quarantine(&raw).unwrap();
        let provenance = out.zip_member.as_ref().unwrap();
        assert_eq!(out.report, plain.report);
        assert_eq!(out.headers, plain.headers);
        assert_eq!(out.accepted_rows, plain.accepted_rows);
        assert_eq!(out.quarantined_rows, plain.quarantined_rows);
        assert_eq!(out.excluded_rows, plain.excluded_rows);
        assert_eq!(out.duplicate_groups, plain.duplicate_groups);
        assert_eq!(provenance.archive_sha256, sha256_wire_digest(&raw));
        assert_eq!(provenance.member_sha256, sha256_wire_digest(ROWS));
        assert_ne!(provenance.archive_sha256, provenance.member_sha256);
        assert_eq!(provenance.member_name, "data/Mines.TXT");
        assert_eq!(provenance.archive_bytes, raw.len() as u64);
        assert_eq!(provenance.member_bytes, ROWS.len() as u64);
        assert_eq!(provenance.archive_entries, 3);
        assert!(!out.parsed_ole2_biff8);
    }
}

#[test]
fn every_registered_msha_source_can_decode_a_single_tabular_zip() {
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS).unwrap();
    let raw = archive(&[("snapshot.tsv", ROWS)], CompressionMethod::Deflated);
    for source in [
        "msha.mines",
        "msha.ctrl_hist",
        "msha.hours",
        "msha.prod_quarterly",
    ] {
        let dialect = registry
            .require_dialect("msha_pipe_zip_v1", source)
            .unwrap();
        let out = quarantine_bytes(source, dialect, &raw, &QuarantineOptions::default()).unwrap();
        assert_eq!(out.report.source_id, source);
        assert_eq!(out.report.rows_accepted, 1);
        assert!(out.report.conserves_rows());
    }
}

#[test]
fn data_descriptors_and_archive_comments_are_supported() {
    let mut raw = archive(&[("Mines.txt", ROWS)], CompressionMethod::Deflated);
    let central = central_offsets(&raw)[0];
    let mut descriptor = b"PK\x07\x08".to_vec();
    descriptor.extend_from_slice(&raw[central + 16..central + 28]);
    raw.splice(central..central, descriptor);
    let central = central + 16;
    raw[6] |= 8;
    raw[central + 8] |= 8;
    raw[14..26].fill(0);
    let end = raw.len() - 22;
    raw[end + 16..end + 20].copy_from_slice(&(central as u32).to_le_bytes());
    let comment = b"Synthetic fixture with a data descriptor";
    raw[end + 20..end + 22].copy_from_slice(&(comment.len() as u16).to_le_bytes());
    raw.extend_from_slice(comment);
    let out = quarantine(&raw).unwrap();
    assert_eq!(out.report, quarantine(ROWS).unwrap().report);
    assert_eq!(
        out.zip_member.unwrap().archive_sha256,
        sha256_wire_digest(&raw)
    );
}

#[test]
fn empty_tabular_member_is_integrity_checked_and_is_no_table() {
    let raw = archive(&[("empty.csv", b"")], CompressionMethod::Stored);
    assert_refuses(&raw, "missing_delimited_header");
    // A table that has only its header holds zero rows, and that is a fact about its source.
    let header: &[u8] = b"MINE_ID|CURRENT_MINE_NAME|HOURS\r\n";
    let raw_header = archive(&[("header.csv", header)], CompressionMethod::Stored);
    let out = quarantine(&raw_header).unwrap();
    assert_eq!(out.report.rows_in, 0);
    assert!(out.report.conserves_rows());
    assert_eq!(
        out.zip_member.unwrap().member_sha256,
        sha256_wire_digest(header)
    );
    let mut bad_crc = raw;
    let central = central_offsets(&bad_crc)[0];
    bad_crc[14..18].copy_from_slice(&1_u32.to_le_bytes());
    bad_crc[central + 16..central + 20].copy_from_slice(&1_u32.to_le_bytes());
    assert_refuses(&bad_crc, "zip_member_integrity_failed");
}

#[test]
fn archives_with_no_unique_tabular_member_refuse_without_guessing() {
    assert_refuses(
        &archive(&[], CompressionMethod::Stored),
        "empty_zip_archive",
    );
    assert_refuses(
        &archive(
            &[("data/", b""), ("README.md", ROWS)],
            CompressionMethod::Stored,
        ),
        "missing_zip_tabular_member",
    );
    assert_refuses(
        &archive(
            &[("Mines.txt", ROWS), ("Definition.txt", b"not mine data")],
            CompressionMethod::Stored,
        ),
        "ambiguous_zip_members",
    );
}

#[test]
fn duplicate_central_directory_names_cannot_be_hidden_by_zip_indexing() {
    let mut raw = archive(
        &[("first.txt", ROWS), ("other.txt", ROWS)],
        CompressionMethod::Stored,
    );
    let central = central_offsets(&raw)[1];
    let local = local_offset(&raw, central);
    raw[local + 30..local + 39].copy_from_slice(b"first.txt");
    raw[central + 46..central + 55].copy_from_slice(b"first.txt");
    assert_refuses(&raw, "duplicate_zip_member_name");
}

#[test]
fn traversal_absolute_drive_and_control_names_are_refused() {
    for name in [
        "../Mines.txt",
        "/Mines.txt",
        "dir/../Mines.txt",
        "dir//Mines.txt",
        "./Mines.txt",
        "C:/Mines.txt",
        "dir\\Mines.txt",
        "bad\nMines.txt",
    ] {
        assert_refuses(
            &archive(&[(name, ROWS)], CompressionMethod::Stored),
            "unsafe_zip_member_name",
        );
    }
    // Every member is checked, including non-tabular files that would otherwise be ignored.
    assert_refuses(
        &archive(
            &[("Mines.txt", ROWS), ("../README.md", b"ignored")],
            CompressionMethod::Stored,
        ),
        "unsafe_zip_member_name",
    );
}

#[test]
fn symlinks_encryption_and_unadmitted_compression_are_refused() {
    let base = archive(&[("Mines.txt", ROWS)], CompressionMethod::Stored);
    let central = central_offsets(&base)[0];
    for mode in [0o120777_u32, 0o010600, 0o040755] {
        let mut special = base.clone();
        special[central + 5] = 3; // Unix creator; high external-attribute bits are st_mode.
        special[central + 38..central + 42].copy_from_slice(&(mode << 16).to_le_bytes());
        assert_refuses(&special, "unsupported_zip_member_type");
    }

    let mut encrypted = base.clone();
    encrypted[6] |= 1;
    encrypted[central + 8] |= 1;
    assert_refuses(&encrypted, "encrypted_zip_member");

    let mut unsupported = base;
    unsupported[8..10].copy_from_slice(&12_u16.to_le_bytes()); // bzip2 is not enabled.
    unsupported[central + 10..central + 12].copy_from_slice(&12_u16.to_le_bytes());
    assert_refuses(&unsupported, "unsupported_zip_compression");
}

#[test]
fn corrupted_payload_and_false_size_never_produce_a_success_report() {
    let base = archive(&[("Mines.txt", ROWS)], CompressionMethod::Stored);
    let central = central_offsets(&base)[0];
    let mut corrupted = base.clone();
    let name_len = u16::from_le_bytes(corrupted[26..28].try_into().unwrap()) as usize;
    let extra_len = u16::from_le_bytes(corrupted[28..30].try_into().unwrap()) as usize;
    corrupted[30 + name_len + extra_len] ^= 1;
    assert_refuses(&corrupted, "zip_member_integrity_failed");

    let mut false_size = base;
    let declared_size = (ROWS.len() + 1) as u32;
    false_size[22..26].copy_from_slice(&declared_size.to_le_bytes());
    false_size[central + 24..central + 28].copy_from_slice(&declared_size.to_le_bytes());
    assert_refuses(&false_size, "zip_member_size_mismatch");
}

#[test]
fn oversized_declarations_refuse_before_decompression() {
    let mut member = archive(&[("Mines.txt", ROWS)], CompressionMethod::Stored);
    let central = central_offsets(&member)[0];
    let too_large = (MAX_ZIP_MEMBER_BYTES + 1) as u32;
    member[22..26].copy_from_slice(&too_large.to_le_bytes());
    member[central + 24..central + 28].copy_from_slice(&too_large.to_le_bytes());
    assert_refuses(&member, "zip_member_budget_exceeded");

    let mut count = archive(&[("Mines.txt", ROWS)], CompressionMethod::Stored);
    let end = count.len() - 22;
    let too_many = (MAX_ZIP_ENTRIES + 1) as u16;
    count[end + 8..end + 10].copy_from_slice(&too_many.to_le_bytes());
    count[end + 10..end + 12].copy_from_slice(&too_many.to_le_bytes());
    assert_refuses(&count, "zip_entry_budget_exceeded");
}

#[test]
fn truncated_multidisk_zip64_and_disagreeing_headers_refuse() {
    let base = archive(&[("Mines.txt", ROWS)], CompressionMethod::Stored);
    assert_refuses(&base[..base.len() - 1], "invalid_zip_archive");

    let mut multidisk = base.clone();
    let end = multidisk.len() - 22;
    multidisk[end + 4..end + 6].copy_from_slice(&1_u16.to_le_bytes());
    assert_refuses(&multidisk, "unsupported_multidisk_zip");

    let mut zip64 = base.clone();
    zip64[end + 10..end + 12].copy_from_slice(&u16::MAX.to_le_bytes());
    assert_refuses(&zip64, "unsupported_zip64_archive");

    let mut mismatch = base;
    mismatch[30] ^= 1;
    assert_refuses(&mismatch, "inconsistent_zip_member");
}

#[test]
fn executable_prefixes_and_unaccounted_trailing_bytes_refuse() {
    let base = archive(&[("Mines.txt", ROWS)], CompressionMethod::Stored);
    let mut prefixed = b"MZ".to_vec();
    prefixed.extend_from_slice(&base);
    assert_refuses(&prefixed, "invalid_zip_archive");
    let mut trailing = base;
    trailing.extend_from_slice(b"unaccounted payload");
    assert_refuses(&trailing, "invalid_zip_archive");
}

#[test]
fn xlsx_is_not_misreported_as_a_single_delimited_header() {
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS).unwrap();
    let dialect = registry
        .require_dialect("pa_dep_im_xlsx_v1", "pa.dep_im")
        .unwrap();
    let raw = archive(
        &[("xl/worksheets/sheet1.xml", b"<worksheet/>")],
        CompressionMethod::Deflated,
    );
    let error =
        quarantine_bytes("pa.dep_im", dialect, &raw, &QuarantineOptions::default()).unwrap_err();
    assert_eq!(error.reason, "missing_workbook_table_selection");
}

#[test]
fn numeric_scalar_copies_of_removed_personal_tokens_are_refused() {
    let (registry, _) = DialectRegistryFile::decode_strict(DIALECTS).unwrap();
    let dialect = registry
        .require_dialect("fmcsa_census_csv_v1", "fmcsa.census")
        .unwrap();
    for phone in ["2025550101", "02025550101"] {
        let raw =
            format!("USDOT_NUMBER,LEGAL_NAME,TELEPHONE,TONS\n1,Safe Carrier,{phone},{phone}\n");
        let error = quarantine_bytes(
            "fmcsa.census",
            dialect,
            raw.as_bytes(),
            &QuarantineOptions::default(),
        )
        .unwrap_err();
        assert_eq!(error.code, "FQUARRY-REF-265");
        assert_eq!(error.exit_code, 7);
        assert_eq!(error.reason, "pii_residual_token_survived_quarantine");
        assert!(!error.to_string().contains(phone));
    }
}
