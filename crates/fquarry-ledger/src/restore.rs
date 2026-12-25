//! Authenticated committed-tail backup and clean-host restore against an independently
//! witnessed head (BD-058, Controls R1–R2, plan §13.4 & §13.7).
//!
//! Owns the canonical §13.4 `BackupManifest` type. `checkpoint` is the digest of the cell's
//! current `LedgerCheckpoint` (BD-059), or `"genesis"` or empty for a cell without one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::FQUARRY_REF_235;
use crate::cell::{Cell, CellError};
use crate::journal::{JournalContext, JournalLimits};

pub const BACKUP_MANIFEST_SCHEMA: &str = "fquarry.backup_manifest.v1";
pub const BACKUP_SIGNING_DOMAIN: &str = "fquarry.ledger.backup_manifest.sig.v1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetachedSignature {
    pub algorithm: String,
    pub key_id: String,
    pub signature_hex: String,
}

/// Verbatim §13.4 `BackupManifest` (single workspace owner; reused by BD-059 at M1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackupManifest {
    pub checkpoint: String,
    pub witnessed_head: WireDigest,
    pub committed_tail: String,
    pub raw_bytes: String,
    pub readers: Vec<String>,
    pub signature: DetachedSignature,
}

impl BackupManifest {
    pub fn signing_preimage(&self) -> Result<Vec<u8>, RestoreError> {
        #[derive(Serialize)]
        struct Body<'a> {
            schema: &'static str,
            checkpoint: &'a str,
            witnessed_head: &'a WireDigest,
            committed_tail: &'a str,
            raw_bytes: &'a str,
            readers: &'a [String],
            key_id: &'a str,
        }
        let jcs = to_jcs_bytes(
            &Body {
                schema: BACKUP_MANIFEST_SCHEMA,
                checkpoint: &self.checkpoint,
                witnessed_head: &self.witnessed_head,
                committed_tail: &self.committed_tail,
                raw_bytes: &self.raw_bytes,
                readers: &self.readers,
                key_id: &self.signature.key_id,
            },
            DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096),
        )
        .map_err(|e| RestoreError::integrity(e.message))?;
        let tag = BACKUP_SIGNING_DOMAIN.as_bytes();
        let mut out = Vec::with_capacity(8 + tag.len() + jcs.len());
        out.extend_from_slice(&(tag.len() as u64).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(&jcs);
        Ok(out)
    }

    pub fn canonical_jcs_bytes(&self) -> Result<Vec<u8>, RestoreError> {
        to_jcs_bytes(self, DecodeBudget::new(256 * 1024, 256 * 1024, 16, 4096))
            .map_err(|e| RestoreError::integrity(e.message))
    }
}

/// Complete portable backup bundle of a BD-008 cell's committed tail and reachable files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthenticatedBackup {
    pub manifest: BackupManifest,
    /// Relative path -> lowercase hex raw bytes for every committed file in the cell.
    pub files_hex: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreError {
    pub code: &'static str,
    pub exit_code: u8,
    pub message: String,
}

impl RestoreError {
    pub fn integrity(msg: impl Into<String>) -> Self {
        Self {
            code: crate::FQUARRY_REF_232,
            exit_code: 8,
            message: msg.into(),
        }
    }

    pub fn witness_or_reader(msg: impl Into<String>) -> Self {
        Self {
            code: crate::FQUARRY_REF_233,
            exit_code: 8,
            message: msg.into(),
        }
    }

    fn storage(path: &Path, error: io::Error) -> Self {
        Self {
            code: FQUARRY_REF_235,
            exit_code: 5,
            message: format!("{}: {error}", path.display()),
        }
    }
}

impl From<CellError> for RestoreError {
    fn from(error: CellError) -> Self {
        Self {
            code: error.code(),
            exit_code: error.exit_code(),
            message: error.to_string(),
        }
    }
}

impl fmt::Display for RestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.message
        )
    }
}

impl std::error::Error for RestoreError {}

/// Create an Ed25519-signed backup of the whole cell. `checkpoint` names the cell's current checkpoint, or
/// `"genesis"` if it has none. The journal is complete either way.
pub fn create_authenticated_backup(
    cell_dir: &Path,
    context: &JournalContext,
    signing_key: &SigningKey,
    key_id: impl Into<String>,
    readers: Vec<String>,
) -> Result<AuthenticatedBackup, RestoreError> {
    let cell = Cell::open_existing(cell_dir, context.clone(), JournalLimits::default())?;
    // The head, its checkpoint and the copied files belong to one moment.
    let _guard = cell.lock(false).map_err(CellError::from)?;
    let (_, _, journal) = cell.active_locked()?;
    let roots = cell.audit_locked(&journal)?;
    let tip = journal.tip().ok_or_else(|| {
        RestoreError::witness_or_reader("cannot back up an empty cell with no committed head")
    })?;
    let witnessed_head = tip.digest().clone();
    let frame_count = journal.entries().len();

    // Collect every committed file (control files + immutable objects/exchanges, skipping locks/temp).
    let mut files_hex = BTreeMap::new();
    collect_dir_files(cell_dir, cell_dir, &mut files_hex)?;

    let files_jcs = to_jcs_bytes(
        &files_hex,
        DecodeBudget::new(8 * 1024 * 1024, 16 * 1024 * 1024, 16, 65_536),
    )
    .map_err(|e| RestoreError::integrity(e.message))?;
    let raw_bytes_digest = blake3::hash(&files_jcs).to_hex().to_string();

    let mut manifest = BackupManifest {
        checkpoint: roots
            .checkpoint
            .map_or("genesis".into(), |own| own.as_str().into()),
        witnessed_head,
        committed_tail: format!("0..{frame_count}"),
        raw_bytes: raw_bytes_digest,
        readers,
        signature: DetachedSignature {
            algorithm: "ed25519".into(),
            key_id: key_id.into(),
            signature_hex: String::new(),
        },
    };
    let preimage = manifest.signing_preimage()?;
    let sig = signing_key.sign(&preimage);
    manifest.signature.signature_hex = hex_encode(&sig.to_bytes());

    Ok(AuthenticatedBackup {
        manifest,
        files_hex,
    })
}

/// Authenticate a backup against `verifying_key`, an authorized reader version, and an
/// independently witnessed expected head, then restore it into a clean host directory (`R1`–`R2`).
///
/// Refuses write resumption on:
/// - invalid signature, malformed/mismatched `checkpoint`/`committed_tail`, or tampered payload
///   (`FQUARRY-REF-232`, exit 8),
/// - unauthorized reader build version (`FQUARRY-REF-233`, exit 8),
/// - gap between backup head and independently witnessed expected head (`FQUARRY-REF-233`, exit 8).
///
/// A storage failure is `FQUARRY-REF-235` (exit 5). The files are written and replayed under
/// `<clean_dir>.restoring`, and `clean_dir` exists only once the replay has given the witnessed head.
pub fn restore_clean_host(
    backup: &AuthenticatedBackup,
    clean_dir: &Path,
    context: &JournalContext,
    verifying_key: &VerifyingKey,
    active_reader_version: &str,
    expected_witnessed_head: &WireDigest,
) -> Result<Cell, RestoreError> {
    if backup.manifest.signature.algorithm != "ed25519" {
        return Err(RestoreError::integrity(
            "unsupported backup signature algorithm",
        ));
    }
    let sig_bytes = decode_hex_64(&backup.manifest.signature.signature_hex)
        .ok_or_else(|| RestoreError::integrity("malformed backup signature hex"))?;
    let sig = Signature::from_bytes(&sig_bytes);
    let preimage = backup.manifest.signing_preimage()?;
    verifying_key
        .verify_strict(&preimage, &sig)
        .map_err(|_| RestoreError::integrity("backup manifest signature verification failed"))?;

    // Without a checkpoint the manifest says `"genesis"` or nothing (§13.4).
    let declared_checkpoint = match backup.manifest.checkpoint.as_str() {
        "genesis" | "" => None,
        named => Some(WireDigest::parse_hex(named).map_err(|_| {
            RestoreError::integrity(format!(
                "malformed backup checkpoint `{named}` (expected a digest, `genesis` or empty)"
            ))
        })?),
    };
    let declared_tail_len = parse_committed_tail_len(&backup.manifest.committed_tail)?;

    // Verify reader build authentication.
    if active_reader_version.is_empty()
        || !backup
            .manifest
            .readers
            .iter()
            .any(|r| r == active_reader_version)
    {
        return Err(RestoreError::witness_or_reader(format!(
            "active reader build `{active_reader_version}` is not authorized by backup manifest"
        )));
    }

    // Verify retained raw-bytes digest before writing anything to the clean host.
    let files_jcs = to_jcs_bytes(
        &backup.files_hex,
        DecodeBudget::new(8 * 1024 * 1024, 16 * 1024 * 1024, 16, 65_536),
    )
    .map_err(|e| RestoreError::integrity(e.message))?;
    let actual_raw_digest = blake3::hash(&files_jcs).to_hex().to_string();
    if actual_raw_digest != backup.manifest.raw_bytes {
        return Err(RestoreError::integrity(
            "backup raw_bytes digest does not match retained files",
        ));
    }

    // Verify zero gap to the independently witnessed expected head BEFORE permitting write resumption!
    if &backup.manifest.witnessed_head != expected_witnessed_head {
        return Err(RestoreError::witness_or_reader(format!(
            "restore gap to independently witnessed head: backup has {}, expected {}; write resumption blocked",
            backup.manifest.witnessed_head, expected_witnessed_head
        )));
    }

    let staging = {
        let mut name = clean_dir.as_os_str().to_owned();
        name.push(".restoring");
        PathBuf::from(name)
    };
    for dir in [clean_dir, &staging] {
        if dir.exists() {
            return Err(RestoreError::integrity(format!(
                "{} must not exist before a clean-host restore",
                dir.display()
            )));
        }
    }
    let mut dirs_to_sync: BTreeSet<PathBuf> = BTreeSet::new();
    dirs_to_sync.insert(staging.clone());
    for name in ["objects", "exchanges"] {
        let dir = staging.join(name);
        fs::create_dir_all(&dir).map_err(|e| RestoreError::storage(&dir, e))?;
        dirs_to_sync.insert(dir);
    }

    // Install the clean host's permanent LOCK inode BEFORE placing restored control files.
    write_file_synced(&staging.join("LOCK"), &[])?;

    for (rel, hex_val) in &backup.files_hex {
        if rel.is_empty()
            || rel.contains('\\')
            || rel.contains('\0')
            || rel == "LOCK"
            || rel == "RECOVERY"
        {
            return Err(RestoreError::integrity(
                "forbidden or malformed relative path in backup",
            ));
        }
        let rel_path = Path::new(rel);
        let mut normal_count = 0usize;
        for comp in rel_path.components() {
            match comp {
                std::path::Component::Normal(seg)
                    if seg != "LOCK" && seg != "RECOVERY" && !seg.is_empty() =>
                {
                    normal_count += 1;
                }
                _ => {
                    return Err(RestoreError::integrity("invalid path component in backup"));
                }
            }
        }
        if normal_count == 0 {
            return Err(RestoreError::integrity("empty relative path in backup"));
        }
        let target = staging.join(rel_path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| RestoreError::storage(parent, e))?;
            dirs_to_sync.insert(parent.to_path_buf());
        }
        let raw = decode_hex_vec(hex_val)
            .ok_or_else(|| RestoreError::integrity("invalid hex payload in backup"))?;
        write_file_synced(&target, &raw)?;
    }

    // Fsync every restored directory, children before parent.
    let mut ordered_dirs: Vec<PathBuf> = dirs_to_sync.into_iter().collect();
    ordered_dirs.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for dir in &ordered_dirs {
        sync_directory(dir)?;
    }

    // Re-verify full journal replay from genesis on the restored clean host and confirm head,
    // committed_tail count, and genesis continuity match the authenticated manifest!
    let cell = Cell::open_existing(&staging, context.clone(), JournalLimits::default())?;
    let journal = cell.read()?;
    let tip = journal.tip().ok_or_else(|| {
        RestoreError::integrity("restored cell has no committed journal head after replay")
    })?;
    if tip.digest() != expected_witnessed_head {
        return Err(RestoreError::witness_or_reader(
            "restored journal head does not match independently witnessed head",
        ));
    }
    let replayed_len = journal.entries().len();
    if replayed_len != declared_tail_len {
        return Err(RestoreError::integrity(format!(
            "backup manifest committed_tail `{}` does not match replayed journal length `0..{replayed_len}`",
            backup.manifest.committed_tail
        )));
    }
    if tip.sequence().checked_add(1) != Some(replayed_len as u64) {
        return Err(RestoreError::integrity(
            "restored journal tip sequence does not match contiguous genesis committed_tail",
        ));
    }
    if cell.audit_checkpoints()?.checkpoint != declared_checkpoint {
        return Err(RestoreError::integrity(
            "restored cell has another checkpoint than its backup manifest names",
        ));
    }

    // Nobody can have opened the cell under its final name before this.
    fs::rename(&staging, clean_dir).map_err(|e| RestoreError::storage(clean_dir, e))?;
    match clean_dir.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => sync_directory(parent)?,
        _ => sync_directory(Path::new("."))?,
    }
    let cell = Cell::open_existing(clean_dir, context.clone(), JournalLimits::default())?;
    Ok(cell)
}

fn parse_committed_tail_len(committed_tail: &str) -> Result<usize, RestoreError> {
    let rest = committed_tail.strip_prefix("0..").ok_or_else(|| {
        RestoreError::integrity(format!(
            "malformed M0 committed_tail `{committed_tail}` (expected `0..<N>` from genesis)"
        ))
    })?;
    let count: usize = rest.parse().map_err(|_| {
        RestoreError::integrity(format!(
            "malformed M0 committed_tail count in `{committed_tail}`"
        ))
    })?;
    if count == 0 || format!("0..{count}") != committed_tail {
        return Err(RestoreError::integrity(format!(
            "non-canonical or empty M0 committed_tail `{committed_tail}`"
        )));
    }
    Ok(count)
}

fn write_file_synced(path: &Path, bytes: &[u8]) -> Result<(), RestoreError> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o600);
    opts.open(path)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .map_err(|e| RestoreError::storage(path, e))
}

fn sync_directory(dir: &Path) -> Result<(), RestoreError> {
    File::open(dir)
        .and_then(|file| file.sync_all())
        .map_err(|e| RestoreError::storage(dir, e))
}

fn collect_dir_files(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, String>,
) -> Result<(), RestoreError> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .and_then(Iterator::collect::<io::Result<_>>)
        .map_err(|e| RestoreError::storage(dir, e))?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str == "LOCK" || name_str.ends_with(".part") || name_str.ends_with(".tmp") {
            continue;
        }
        if path.is_dir() {
            collect_dir_files(root, &path, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| RestoreError::integrity(e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&path).map_err(|e| RestoreError::storage(&path, e))?;
            out.insert(rel, hex_encode(&bytes));
        }
    }
    Ok(())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn decode_hex_64(s: &str) -> Option<[u8; 64]> {
    let raw = s.as_bytes();
    if raw.len() != 128 {
        return None;
    }
    let mut out = [0u8; 64];
    for i in 0..64 {
        out[i] = (hex_nibble(raw[2 * i])? << 4) | hex_nibble(raw[2 * i + 1])?;
    }
    Some(out)
}

fn decode_hex_vec(s: &str) -> Option<Vec<u8>> {
    let raw = s.as_bytes();
    if !raw.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(raw.len() / 2);
    for i in 0..(raw.len() / 2) {
        out.push((hex_nibble(raw[2 * i])? << 4) | hex_nibble(raw[2 * i + 1])?);
    }
    Some(out)
}
