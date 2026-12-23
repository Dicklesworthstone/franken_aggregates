//! Finite read-only CFB v3 stream extraction. No directory names become paths;
//! every allocation and chain traversal is bounded by the physical container.

use std::collections::BTreeSet;

use crate::IngestError;

use super::OLE2_BIFF8_MAGIC;
use super::biff8::refusal;

const SECTOR_BYTES: usize = 512;
const MINI_BYTES: usize = 64;
const FREE: u32 = 0xFFFF_FFFF;
const END: u32 = 0xFFFF_FFFE;
const FAT: u32 = 0xFFFF_FFFD;
const DIFAT: u32 = 0xFFFF_FFFC;
const MAX_CONTAINER_BYTES: usize = 64 * 1024 * 1024;
pub(super) const MAX_STREAM_BYTES: usize = 32 * 1024 * 1024;
const MAX_DIRECTORY_BYTES: usize = 4096 * 128;

pub(super) struct WorkbookStream {
    pub bytes: Vec<u8>,
    pub container_sectors: u64,
}

pub(super) fn workbook_stream(raw: &[u8]) -> Result<WorkbookStream, IngestError> {
    if raw.len() < 3 * SECTOR_BYTES
        || raw.len() > MAX_CONTAINER_BYTES
        || !raw.len().is_multiple_of(SECTOR_BYTES)
        || !raw.starts_with(&OLE2_BIFF8_MAGIC)
    {
        return Err(refusal("invalid_or_over_budget_ole2_container"));
    }
    // This reader deliberately supports the original 512-byte-sector CFB v3
    // format used by BIFF8. Other CFB revisions require a separate contract.
    if word(raw, 26)? != 3
        || word(raw, 28)? != 0xFFFE
        || word(raw, 30)? != 9
        || word(raw, 32)? != 6
        || raw[34..40].iter().any(|byte| *byte != 0)
        || dword(raw, 40)? != 0
        || dword(raw, 56)? != 4096
    {
        return Err(refusal("unsupported_ole2_header"));
    }
    let sectors = raw.len() / SECTOR_BYTES - 1;
    let fat_count = dword(raw, 44)? as usize;
    let difat_count = dword(raw, 72)? as usize;
    let mini_fat_count = dword(raw, 64)? as usize;
    if fat_count < sectors.div_ceil(128)
        || fat_count > sectors
        || difat_count > sectors
        || mini_fat_count > sectors
        || mini_fat_count > MAX_STREAM_BYTES / MINI_BYTES / 128
    {
        return Err(refusal("ole2_allocation_table_budget_exceeded"));
    }
    let mut fat_sectors = Vec::new();
    let mut claimed = vec![false; sectors];
    let mut add_fat = |id: u32| -> Result<(), IngestError> {
        if id != FREE {
            if id as usize >= sectors || fat_sectors.len() >= fat_count {
                return Err(refusal("invalid_ole2_fat_sector"));
            }
            fat_sectors.push(id);
        }
        Ok(())
    };
    for offset in (76..512).step_by(4) {
        add_fat(dword(raw, offset)?)?;
    }
    let mut next_difat = dword(raw, 68)?;
    let mut difat_sectors = Vec::new();
    for _ in 0..difat_count {
        claim(&mut claimed, next_difat)?;
        difat_sectors.push(next_difat);
        let sector = sector(raw, next_difat)?;
        for offset in (0..508).step_by(4) {
            add_fat(dword(sector, offset)?)?;
        }
        next_difat = dword(sector, 508)?;
    }
    if next_difat != END || fat_sectors.len() != fat_count {
        return Err(refusal("invalid_ole2_difat_chain"));
    }
    // Overallocated FATs are valid. Keep only entries that describe physical
    // sectors; every excess entry must be FREE and cannot allocate a buffer.
    let mut fat = Vec::with_capacity(sectors);
    for &id in &fat_sectors {
        claim(&mut claimed, id)?;
        for bytes in sector(raw, id)?.as_chunks::<4>().0 {
            let value = u32::from_le_bytes(*bytes);
            if fat.len() < sectors {
                fat.push(value);
            } else if value != FREE {
                return Err(refusal("invalid_ole2_fat_tail"));
            }
        }
    }
    for &id in &fat_sectors {
        if fat[id as usize] != FAT {
            return Err(refusal("invalid_ole2_fat_marker"));
        }
    }
    for &id in &difat_sectors {
        if fat[id as usize] != DIFAT {
            return Err(refusal("invalid_ole2_difat_marker"));
        }
    }
    let mut reader = ChainReader { raw, fat, claimed };
    let directory = reader.read(dword(raw, 48)?, None, MAX_DIRECTORY_BYTES)?;
    let entries = directory
        .as_chunks::<128>()
        .0
        .iter()
        .map(|entry| Entry::decode(entry))
        .collect::<Result<Vec<_>, _>>()?;
    let root = entries
        .first()
        .filter(|entry| entry.kind == 5)
        .ok_or_else(|| refusal("missing_ole2_root_directory"))?;
    if root.left != FREE || root.right != FREE {
        return Err(refusal("invalid_ole2_root_directory"));
    }
    let mut pending = vec![(root.child, 0usize)];
    let mut visited = BTreeSet::new();
    let mut selected = None;
    while let Some((id, depth)) = pending.pop() {
        if id == FREE {
            continue;
        }
        if id == 0 || depth > 32 || !visited.insert(id) {
            return Err(refusal("invalid_ole2_directory_tree"));
        }
        let entry = entries
            .get(id as usize)
            .filter(|entry| matches!(entry.kind, 1 | 2))
            .ok_or_else(|| refusal("invalid_ole2_directory_tree"))?;
        pending.push((entry.left, depth));
        pending.push((entry.right, depth));
        if entry.kind == 1 {
            pending.push((entry.child, depth + 1));
        } else if entry.child != FREE {
            return Err(refusal("invalid_ole2_stream_directory"));
        }
        if depth == 0
            && entry.kind == 2
            && (entry.name.eq_ignore_ascii_case("Workbook")
                || entry.name.eq_ignore_ascii_case("Book"))
            && selected.replace(entry).is_some()
        {
            return Err(refusal("ambiguous_ole2_workbook_stream"));
        }
    }
    let workbook = selected.ok_or_else(|| refusal("missing_ole2_workbook_stream"))?;
    let size = bounded_size(workbook.size)?;
    if size == 0 {
        return Err(refusal("empty_biff8_stream"));
    }
    let bytes = if size >= 4096 {
        reader.read(workbook.start, Some(size), MAX_STREAM_BYTES)?
    } else {
        let root_size = bounded_size(root.size)?;
        if root_size == 0 || root_size % MINI_BYTES != 0 || mini_fat_count == 0 {
            return Err(refusal("invalid_ole2_mini_stream"));
        }
        let mini_fat_bytes = reader.read(
            dword(raw, 60)?,
            Some(mini_fat_count * SECTOR_BYTES),
            MAX_STREAM_BYTES / 16,
        )?;
        let mini_stream = reader.read(root.start, Some(root_size), MAX_STREAM_BYTES)?;
        let mut mini_claimed = vec![false; root_size / MINI_BYTES];
        let mut next = workbook.start;
        let mut bytes = Vec::with_capacity(size);
        for _ in 0..size.div_ceil(MINI_BYTES) {
            claim(&mut mini_claimed, next)?;
            let offset = next as usize * MINI_BYTES;
            let available = (size - bytes.len()).min(MINI_BYTES);
            bytes.extend_from_slice(&mini_stream[offset..offset + available]);
            next = dword(&mini_fat_bytes, next as usize * 4)?;
        }
        if next != END {
            return Err(refusal("invalid_ole2_mini_chain_length"));
        }
        bytes
    };
    Ok(WorkbookStream {
        bytes,
        container_sectors: sectors as u64,
    })
}

fn bounded_size(size: u64) -> Result<usize, IngestError> {
    usize::try_from(size)
        .ok()
        .filter(|size| *size <= MAX_STREAM_BYTES)
        .ok_or_else(|| refusal("ole2_stream_byte_budget_exceeded"))
}

fn sector(raw: &[u8], id: u32) -> Result<&[u8], IngestError> {
    let start = (id as usize)
        .checked_add(1)
        .and_then(|value| value.checked_mul(SECTOR_BYTES))
        .ok_or_else(|| refusal("invalid_ole2_sector_index"))?;
    let end = start
        .checked_add(SECTOR_BYTES)
        .ok_or_else(|| refusal("invalid_ole2_sector_index"))?;
    raw.get(start..end)
        .ok_or_else(|| refusal("invalid_ole2_sector_index"))
}

fn claim(claimed: &mut [bool], id: u32) -> Result<(), IngestError> {
    let value = claimed
        .get_mut(id as usize)
        .ok_or_else(|| refusal("invalid_ole2_sector_index"))?;
    if std::mem::replace(value, true) {
        return Err(refusal("ole2_sector_chain_cycle_or_overlap"));
    }
    Ok(())
}

struct ChainReader<'a> {
    raw: &'a [u8],
    fat: Vec<u32>,
    claimed: Vec<bool>,
}

impl ChainReader<'_> {
    fn read(
        &mut self,
        mut id: u32,
        size: Option<usize>,
        limit: usize,
    ) -> Result<Vec<u8>, IngestError> {
        if size.is_some_and(|size| size > limit) {
            return Err(refusal("ole2_stream_byte_budget_exceeded"));
        }
        let sector_limit = size.unwrap_or(limit).div_ceil(SECTOR_BYTES);
        let mut bytes = Vec::new();
        let mut count = 0usize;
        while id != END {
            if count >= sector_limit {
                return Err(refusal("ole2_stream_chain_budget_exceeded"));
            }
            claim(&mut self.claimed, id)?;
            bytes.extend_from_slice(sector(self.raw, id)?);
            id = *self
                .fat
                .get(id as usize)
                .ok_or_else(|| refusal("invalid_ole2_sector_index"))?;
            count += 1;
        }
        if let Some(size) = size {
            if count != size.div_ceil(SECTOR_BYTES) {
                return Err(refusal("invalid_ole2_stream_chain_length"));
            }
            bytes.truncate(size);
        }
        Ok(bytes)
    }
}

struct Entry {
    name: String,
    kind: u8,
    left: u32,
    right: u32,
    child: u32,
    start: u32,
    size: u64,
}

impl Entry {
    fn decode(bytes: &[u8]) -> Result<Self, IngestError> {
        let kind = bytes[66];
        let name = if kind == 0 {
            String::new()
        } else {
            let len = word(bytes, 64)? as usize;
            if !matches!(kind, 1 | 2 | 5)
                || !(2..=64).contains(&len)
                || !len.is_multiple_of(2)
                || word(bytes, len - 2)? != 0
            {
                return Err(refusal("invalid_ole2_directory_entry"));
            }
            let units: Vec<u16> = bytes[..len - 2]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            if units.contains(&0) {
                return Err(refusal("invalid_ole2_directory_name"));
            }
            String::from_utf16(&units).map_err(|_| refusal("invalid_ole2_directory_name"))?
        };
        Ok(Self {
            name,
            kind,
            left: dword(bytes, 68)?,
            right: dword(bytes, 72)?,
            child: dword(bytes, 76)?,
            start: dword(bytes, 116)?,
            size: u64::from(dword(bytes, 120)?) | (u64::from(dword(bytes, 124)?) << 32),
        })
    }
}

pub(super) fn word(bytes: &[u8], offset: usize) -> Result<u16, IngestError> {
    let value = bytes
        .get(offset..offset.saturating_add(2))
        .ok_or_else(|| refusal("truncated_biff8_structure"))?;
    Ok(u16::from_le_bytes(
        value
            .try_into()
            .map_err(|_| refusal("truncated_biff8_structure"))?,
    ))
}

pub(super) fn dword(bytes: &[u8], offset: usize) -> Result<u32, IngestError> {
    let value = bytes
        .get(offset..offset.saturating_add(4))
        .ok_or_else(|| refusal("truncated_biff8_structure"))?;
    Ok(u32::from_le_bytes(
        value
            .try_into()
            .map_err(|_| refusal("truncated_biff8_structure"))?,
    ))
}
