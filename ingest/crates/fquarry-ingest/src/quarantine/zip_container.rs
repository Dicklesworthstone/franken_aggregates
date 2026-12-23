//! Bounded ZIP decoding for registered tabular dialects; never extracts to the filesystem.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};

use fquarry_wire::WireDigest;
use serde::{Deserialize, Serialize};
use zip::{CompressionMethod, ZipArchive};

use crate::{FQUARRY_REF_261, IngestError, sha256_wire_digest};

pub const MAX_ZIP_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_ZIP_MEMBER_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_ZIP_ENTRIES: usize = 1024;

/// Content identities before charset conversion. `member_name` is untrusted metadata,
/// never a filesystem destination or an authority for the registered source identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZipMemberProvenance {
    pub archive_sha256: WireDigest,
    pub member_sha256: WireDigest,
    pub member_name: String,
    pub archive_bytes: u64,
    pub member_bytes: u64,
    pub archive_entries: u64,
}

#[derive(Debug)]
pub(super) struct DecodedZipMember {
    pub bytes: Vec<u8>,
    pub provenance: ZipMemberProvenance,
}

#[derive(Clone, Copy)]
struct ZipBudget {
    archive_bytes: usize,
    member_bytes: usize,
    entries: usize,
}

const ZIP_BUDGET: ZipBudget = ZipBudget {
    archive_bytes: MAX_ZIP_ARCHIVE_BYTES,
    member_bytes: MAX_ZIP_MEMBER_BYTES,
    entries: MAX_ZIP_ENTRIES,
};

pub(super) fn looks_like_zip(raw: &[u8]) -> bool {
    (raw.starts_with(b"PK") && raw.get(2).is_some_and(u8::is_ascii_control))
        || end_record_offset(raw).is_some()
}

pub(super) fn extract_tabular_member(raw: &[u8]) -> Result<DecodedZipMember, IngestError> {
    extract_with_budget(raw, ZIP_BUDGET)
}

fn extract_with_budget(raw: &[u8], budget: ZipBudget) -> Result<DecodedZipMember, IngestError> {
    let mut archive = BoundedZipArchive::with_budget(raw, budget)?;
    let mut selected = None;
    for (name, index) in &archive.names {
        let lower = name.to_ascii_lowercase();
        if [".txt", ".csv", ".tsv"]
            .iter()
            .any(|ext| lower.ends_with(ext))
            && selected.replace(*index).is_some()
        {
            return Err(refusal(
                "ambiguous_zip_members",
                "ZIP must contain exactly one tabular member; no first-file selection is performed",
            ));
        }
    }
    let index = selected.ok_or_else(|| {
        refusal(
            "missing_zip_tabular_member",
            "ZIP contains no .txt, .csv, or .tsv file",
        )
    })?;
    archive.read_index(index, budget.member_bytes)
}

/// One preflight and metadata validation for every entry, followed by bounded reads
/// of explicitly selected members. XLSX uses this same archive boundary as tabular ZIP.
pub(super) struct BoundedZipArchive<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    names: BTreeMap<String, usize>,
    archive_sha256: WireDigest,
    archive_bytes: u64,
    entries: usize,
}

impl<'a> BoundedZipArchive<'a> {
    pub(super) fn open(raw: &'a [u8]) -> Result<Self, IngestError> {
        Self::with_budget(raw, ZIP_BUDGET)
    }

    fn with_budget(raw: &'a [u8], budget: ZipBudget) -> Result<Self, IngestError> {
        let (expected_entries, directory_start) = preflight_directory(raw, budget)?;
        let mut archive = ZipArchive::new(Cursor::new(raw))
            .map_err(|_| refusal("invalid_zip_archive", "ZIP structure could not be decoded"))?;
        if archive.offset() != 0 || archive.central_directory_start() != directory_start as u64 {
            return Err(refusal(
                "invalid_zip_archive",
                "ZIP reader and preflight directory boundaries disagree",
            ));
        }
        // zip 2.6.1 stores entries in an IndexMap and silently replaces duplicate decoded names.
        // The preflight counts the actual central-directory records before that replacement.
        if archive.len() != expected_entries {
            return Err(refusal(
                "duplicate_zip_member_name",
                "ZIP member names must be unique",
            ));
        }

        let mut names = BTreeMap::new();
        for index in 0..archive.len() {
            // Metadata inspection must not start decompression or require a password.
            let entry = archive.by_index_raw(index).map_err(|_| {
                refusal(
                    "invalid_zip_member",
                    "ZIP member header could not be decoded",
                )
            })?;
            validate_name(entry.name().as_bytes())?;
            if names.insert(entry.name().to_owned(), index).is_some() {
                return Err(refusal(
                    "duplicate_zip_member_name",
                    "ZIP member names must be unique",
                ));
            }
            if entry.is_symlink()
                || entry.unix_mode().is_some_and(|mode| {
                    let kind = mode & 0o170000;
                    if entry.is_dir() {
                        !matches!(kind, 0 | 0o040000)
                    } else {
                        !matches!(kind, 0 | 0o100000)
                    }
                })
                || (entry.is_dir() && entry.size() != 0)
            {
                return Err(refusal(
                    "unsupported_zip_member_type",
                    "ZIP symlinks and special files are not tabular inputs",
                ));
            }
            if entry.encrypted() {
                return Err(refusal(
                    "encrypted_zip_member",
                    "Encrypted ZIP members are not admitted",
                ));
            }
            if !matches!(
                entry.compression(),
                CompressionMethod::Stored | CompressionMethod::Deflated
            ) {
                return Err(refusal(
                    "unsupported_zip_compression",
                    "Only stored and deflated ZIP members are admitted",
                ));
            }
            if entry.size() > budget.member_bytes as u64 {
                return Err(refusal(
                    "zip_member_budget_exceeded",
                    "ZIP member exceeds the uncompressed byte budget",
                ));
            }
        }
        Ok(Self {
            archive,
            names,
            archive_sha256: sha256_wire_digest(raw),
            archive_bytes: raw.len() as u64,
            entries: expected_entries,
        })
    }

    pub(super) fn len(&self) -> usize {
        self.entries
    }

    pub(super) fn read_member(&mut self, name: &str, limit: usize) -> Result<Vec<u8>, IngestError> {
        let index = self.names.get(name).copied().ok_or_else(|| {
            refusal(
                "missing_zip_member",
                "An explicitly referenced ZIP member is missing",
            )
        })?;
        Ok(self.read_index(index, limit)?.bytes)
    }

    fn read_index(&mut self, index: usize, limit: usize) -> Result<DecodedZipMember, IngestError> {
        let mut entry = self.archive.by_index(index).map_err(|_| {
            refusal(
                "invalid_zip_member",
                "Selected ZIP member could not be opened",
            )
        })?;
        if entry.is_dir() || entry.size() > limit as u64 {
            return Err(refusal(
                "zip_member_budget_exceeded",
                "Selected ZIP member is not a bounded regular file",
            ));
        }
        let declared_size = entry.size();
        let member_name = entry.name().to_owned();
        let mut bytes = Vec::new();
        // The extra byte distinguishes reaching our budget from reaching the actual EOF.
        // Reading through EOF is necessary for zip's CRC32 validation, including empty files.
        entry
            .by_ref()
            .take(limit as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| {
                refusal(
                    "zip_member_integrity_failed",
                    "Selected ZIP member failed decompression or CRC32 verification",
                )
            })?;
        if bytes.len() > limit {
            return Err(refusal(
                "zip_member_budget_exceeded",
                "ZIP member exceeds the uncompressed byte budget",
            ));
        }
        if bytes.len() as u64 != declared_size {
            return Err(refusal(
                "zip_member_size_mismatch",
                "ZIP member length differs from its declared uncompressed size",
            ));
        }
        let provenance = ZipMemberProvenance {
            archive_sha256: self.archive_sha256.clone(),
            member_sha256: sha256_wire_digest(&bytes),
            member_name,
            archive_bytes: self.archive_bytes,
            member_bytes: bytes.len() as u64,
            archive_entries: self.entries as u64,
        };
        Ok(DecodedZipMember { bytes, provenance })
    }
}

/// Locate only an end record whose comment ends at EOF. Trailing payloads and prefixes
/// are refused by preflight rather than being interpreted differently by two readers.
fn end_record_offset(raw: &[u8]) -> Option<usize> {
    let last = raw.len().checked_sub(22)?;
    let first = last.saturating_sub(u16::MAX as usize);
    (first..=last).rev().find(|&at| {
        raw[at..at + 4] == *b"PK\x05\x06" && at + 22 + le16(&raw[at..], 20) as usize == raw.len()
    })
}

/// Bounded structural preflight, not a decompressor. ZIP64 is unnecessary under these
/// limits and is explicitly unsupported, as are split volumes and executable prefixes.
/// This also bounds zip's metadata allocation before constructing its archive reader.
fn preflight_directory(raw: &[u8], budget: ZipBudget) -> Result<(usize, usize), IngestError> {
    if raw.len() > budget.archive_bytes {
        return Err(refusal(
            "zip_archive_budget_exceeded",
            "ZIP archive exceeds the input byte budget",
        ));
    }
    let end = end_record_offset(raw).ok_or_else(|| {
        refusal(
            "invalid_zip_archive",
            "ZIP has no complete end-of-directory record",
        )
    })?;
    let footer = &raw[end..];
    let count = le16(footer, 10) as usize;
    let directory_size = le32(footer, 12);
    let directory_start = le32(footer, 16);
    if count == u16::MAX as usize
        || directory_size == u32::MAX
        || directory_start == u32::MAX
        || end
            .checked_sub(20)
            .is_some_and(|at| raw[at..at + 4] == *b"PK\x06\x07")
    {
        return Err(refusal(
            "unsupported_zip64_archive",
            "ZIP64 is not admitted by the bounded tabular decoder",
        ));
    }
    if le16(footer, 4) != 0 || le16(footer, 6) != 0 || le16(footer, 8) as usize != count {
        return Err(refusal(
            "unsupported_multidisk_zip",
            "Split-volume ZIP archives are not admitted",
        ));
    }
    if count == 0 {
        return Err(refusal(
            "empty_zip_archive",
            "ZIP archive contains no members",
        ));
    }
    if count > budget.entries {
        return Err(refusal(
            "zip_entry_budget_exceeded",
            "ZIP archive exceeds the member-count budget",
        ));
    }
    let start = directory_start as usize;
    if !raw.starts_with(b"PK\x03\x04") || start.checked_add(directory_size as usize) != Some(end) {
        return Err(refusal(
            "invalid_zip_archive",
            "ZIP directory must have exact in-file bounds without an executable prefix or trailing payload",
        ));
    }
    let directory = raw.get(start..end).ok_or_else(|| {
        refusal(
            "invalid_zip_archive",
            "ZIP central directory is outside the archive",
        )
    })?;
    let mut cursor = 0usize;
    let mut names = BTreeSet::new();
    for _ in 0..count {
        let header = directory
            .get(cursor..cursor + 46)
            .ok_or_else(|| refusal("invalid_zip_archive", "ZIP central directory is truncated"))?;
        if !header.starts_with(b"PK\x01\x02") {
            return Err(refusal(
                "invalid_zip_archive",
                "ZIP central directory has an invalid member header",
            ));
        }
        let flags = le16(header, 8);
        let method = le16(header, 10);
        let compressed = le32(header, 20);
        let uncompressed = le32(header, 24);
        let local_offset = le32(header, 42);
        if compressed == u32::MAX || uncompressed == u32::MAX || local_offset == u32::MAX {
            return Err(refusal(
                "unsupported_zip64_archive",
                "ZIP64 members are not admitted by the bounded tabular decoder",
            ));
        }
        if le16(header, 34) != 0 {
            return Err(refusal(
                "unsupported_multidisk_zip",
                "ZIP member belongs to another volume",
            ));
        }
        if flags & 0x0041 != 0 {
            return Err(refusal(
                "encrypted_zip_member",
                "Encrypted ZIP members are not admitted",
            ));
        }
        if !matches!(method, 0 | 8) {
            return Err(refusal(
                "unsupported_zip_compression",
                "Only stored and deflated ZIP members are admitted",
            ));
        }
        if uncompressed as u64 > budget.member_bytes as u64 {
            return Err(refusal(
                "zip_member_budget_exceeded",
                "ZIP member exceeds the uncompressed byte budget",
            ));
        }
        let name_length = le16(header, 28) as usize;
        let extra_length = le16(header, 30) as usize;
        let comment_length = le16(header, 32) as usize;
        let name_start = cursor + 46;
        let name = directory
            .get(name_start..name_start + name_length)
            .ok_or_else(|| refusal("invalid_zip_archive", "ZIP member name is truncated"))?;
        validate_name(name)?;
        if !names.insert(name) {
            return Err(refusal(
                "duplicate_zip_member_name",
                "ZIP member names must be unique",
            ));
        }
        validate_local_header(
            raw,
            start,
            local_offset as usize,
            header,
            name,
            compressed as usize,
        )?;
        cursor = name_start + name_length + extra_length + comment_length;
        if cursor > directory.len() {
            return Err(refusal(
                "invalid_zip_archive",
                "ZIP member metadata extends beyond the central directory",
            ));
        }
    }
    if cursor != directory.len() {
        return Err(refusal(
            "invalid_zip_archive",
            "ZIP central-directory length or member count is inconsistent",
        ));
    }
    Ok((count, start))
}

fn validate_local_header(
    raw: &[u8],
    directory_start: usize,
    local_offset: usize,
    central: &[u8],
    expected_name: &[u8],
    compressed_size: usize,
) -> Result<(), IngestError> {
    let local = raw
        .get(local_offset..local_offset.saturating_add(30))
        .ok_or_else(|| refusal("invalid_zip_member", "ZIP local header is truncated"))?;
    if !local.starts_with(b"PK\x03\x04")
        || le16(local, 6) != le16(central, 8)
        || le16(local, 8) != le16(central, 10)
    {
        return Err(refusal(
            "inconsistent_zip_member",
            "ZIP local and central headers disagree",
        ));
    }
    if le32(local, 18) == u32::MAX || le32(local, 22) == u32::MAX {
        return Err(refusal(
            "unsupported_zip64_archive",
            "ZIP64 local headers are not admitted by the bounded tabular decoder",
        ));
    }
    let name_start = local_offset + 30;
    let name_end = name_start + le16(local, 26) as usize;
    if raw.get(name_start..name_end) != Some(expected_name) {
        return Err(refusal(
            "inconsistent_zip_member",
            "ZIP local and central member names disagree",
        ));
    }
    let data_start = name_end + le16(local, 28) as usize;
    if data_start
        .checked_add(compressed_size)
        .is_none_or(|end| end > directory_start)
    {
        return Err(refusal(
            "invalid_zip_member",
            "ZIP member data extends into the central directory",
        ));
    }
    // With a data descriptor (bit 3), the local CRC and sizes may legitimately be zero.
    if le16(local, 6) & 8 == 0
        && (le32(local, 14) != le32(central, 16)
            || le32(local, 18) != le32(central, 20)
            || le32(local, 22) != le32(central, 24))
    {
        return Err(refusal(
            "inconsistent_zip_member",
            "ZIP local and central CRC or size declarations disagree",
        ));
    }
    Ok(())
}

fn validate_name(name: &[u8]) -> Result<(), IngestError> {
    let path = name.strip_suffix(b"/").unwrap_or(name);
    if path.is_empty()
        || path
            .iter()
            .any(|&b| b < 0x20 || b == 0x7f || b == b'\\' || b == b':')
        || path
            .split(|&b| b == b'/')
            .any(|part| part.is_empty() || part == b"." || part == b"..")
    {
        return Err(refusal(
            "unsafe_zip_member_name",
            "ZIP member names must be relative paths without traversal, drive prefixes, or control characters",
        ));
    }
    Ok(())
}

fn le16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn le32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn refusal(reason: &'static str, message: &'static str) -> IngestError {
    IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        reason,
        message,
        "fquarry data quarantine --file <verified-tabular-archive> --dialect <registered-dialect> --source <id> --emit-report",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::{ZipWriter, write::SimpleFileOptions};

    fn archive(method: CompressionMethod) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        writer
            .start_file(
                "sample.txt",
                SimpleFileOptions::default().compression_method(method),
            )
            .unwrap();
        writer.write_all(b"A|B\n1|2\n").unwrap();
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn exact_byte_budgets_succeed_and_one_byte_less_refuses() {
        let raw = archive(CompressionMethod::Stored);
        let budget = ZipBudget {
            archive_bytes: raw.len(),
            member_bytes: 8,
            entries: 1,
        };
        assert_eq!(
            extract_with_budget(&raw, budget).unwrap().bytes,
            b"A|B\n1|2\n"
        );
        assert_eq!(
            extract_with_budget(
                &raw,
                ZipBudget {
                    archive_bytes: raw.len() - 1,
                    ..budget
                }
            )
            .unwrap_err()
            .reason,
            "zip_archive_budget_exceeded"
        );
        assert_eq!(
            extract_with_budget(
                &raw,
                ZipBudget {
                    member_bytes: 7,
                    ..budget
                }
            )
            .unwrap_err()
            .reason,
            "zip_member_budget_exceeded"
        );
        assert_eq!(
            extract_with_budget(
                &raw,
                ZipBudget {
                    entries: 0,
                    ..budget
                }
            )
            .unwrap_err()
            .reason,
            "zip_entry_budget_exceeded"
        );
    }

    #[test]
    fn understated_size_cannot_bypass_the_actual_output_limit() {
        for method in [CompressionMethod::Stored, CompressionMethod::Deflated] {
            let mut raw = archive(method);
            let footer = end_record_offset(&raw).unwrap();
            let central = le32(&raw[footer..], 16) as usize;
            raw[22..26].copy_from_slice(&1_u32.to_le_bytes());
            raw[central + 24..central + 28].copy_from_slice(&1_u32.to_le_bytes());
            let budget = ZipBudget {
                archive_bytes: raw.len(),
                member_bytes: 7,
                entries: 1,
            };
            assert_eq!(
                extract_with_budget(&raw, budget).unwrap_err().reason,
                "zip_member_budget_exceeded"
            );
        }
    }
}
