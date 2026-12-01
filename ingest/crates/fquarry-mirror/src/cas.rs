//! Content-addressed raw mirror store (`mirror/`), write-then-verify atomic writes,
//! and strict SHA-256 readback verification (`INV-DATA-3`, `FQUARRY-REF-267`).

use crate::custody::{ExecutionPrincipal, MirrorConfig, enforce_mirror_custody};
use crate::types::{
    Digest, LaneSnapshotRecord, MirrorError, MirrorReceipt, RefusalCode, SnapshotLane, TermsReceipt,
};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_tmp_suffix() -> String {
    let seq = NEXT_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    format!(
        "{}-{}-{}",
        std::process::id(),
        crate::types::now_utc_millis(),
        seq
    )
}

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Content-addressed raw mirror store rooted at `<mirror_dir>`.
#[derive(Clone, Debug)]
pub struct MirrorCas {
    root: PathBuf,
}

impl MirrorCas {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn blobs_dir(&self) -> PathBuf {
        self.root.join("cas").join("sha256")
    }

    fn terms_dir(&self) -> PathBuf {
        self.root.join("terms")
    }

    fn receipts_dir(&self) -> PathBuf {
        self.root.join("receipts")
    }

    fn lanes_dir(&self) -> PathBuf {
        self.root.join("lanes")
    }

    /// Directory for durable shared state (e.g. SEC token bucket lock + state).
    pub fn state_dir(&self) -> PathBuf {
        self.root.join("state")
    }

    /// Canonical CAS URI for a SHA-256 digest (`cas://sha256/<hex>`).
    pub fn uri_for_digest(digest: &Digest) -> String {
        format!("cas://sha256/{}", digest.to_hex())
    }

    /// Resolve a `cas://sha256/<64-hex>` URI into its on-disk path under `<root>/cas/sha256/<aa>/<hex>`.
    pub fn path_for_uri(&self, cas_uri: &str) -> Result<(PathBuf, Digest), MirrorError> {
        let hex_part = cas_uri.strip_prefix("cas://sha256/").ok_or_else(|| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("malformed cas_uri '{cas_uri}'; expected 'cas://sha256/<64-hex>'"),
            )
        })?;
        let digest = Digest::from_hex(hex_part)?;
        let hex = digest.to_hex();
        let shard = &hex[..2];
        Ok((self.blobs_dir().join(shard).join(&hex), digest))
    }

    /// Ensure directory hierarchy exists with restricted mirror permissions (`0o750` on Unix).
    fn ensure_dirs(
        &self,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(), MirrorError> {
        enforce_mirror_custody(principal, config, None)?;
        for dir in [
            self.root.clone(),
            self.blobs_dir(),
            self.terms_dir(),
            self.receipts_dir(),
            self.lanes_dir(),
            self.state_dir(),
        ] {
            fs::create_dir_all(&dir).map_err(|e| {
                MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!("failed to create mirror directory '{}': {e}", dir.display()),
                )
            })?;
            set_dir_mode_restricted(&dir);
        }
        Ok(())
    }

    /// Write raw bytes atomically into CAS (`write temp -> fsync -> rename -> chmod 0440`)
    /// and immediately read back & re-hash to prove on-disk integrity (write-then-verify).
    pub fn put_bytes_verified(
        &self,
        bytes: &[u8],
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(Digest, String), MirrorError> {
        self.ensure_dirs(principal, config)?;

        let expected = Digest::sha256(bytes);
        let hex = expected.to_hex();
        let shard_dir = self.blobs_dir().join(&hex[..2]);
        fs::create_dir_all(&shard_dir).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "failed to create CAS shard dir '{}': {e}",
                    shard_dir.display()
                ),
            )
        })?;
        set_dir_mode_restricted(&shard_dir);

        let final_path = shard_dir.join(&hex);
        let cas_uri = Self::uri_for_digest(&expected);

        if !final_path.exists() {
            let tmp_name = format!(".tmp-{}-{}", hex, next_tmp_suffix());
            let tmp_path = shard_dir.join(tmp_name);
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp_path)
                .map_err(|e| {
                    MirrorError::new(
                        RefusalCode::EndpointOrCanaryUnavailable,
                        format!(
                            "failed to create CAS temp blob '{}': {e}",
                            tmp_path.display()
                        ),
                    )
                })?;
            f.write_all(bytes).map_err(|e| {
                MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!("failed to write CAS temp blob: {e}"),
                )
            })?;
            f.sync_all().map_err(|e| {
                MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!("failed to fsync CAS temp blob: {e}"),
                )
            })?;
            drop(f);
            set_blob_mode_readonly(&tmp_path);

            // Rename into place; if another mirror worker concurrently committed the exact same
            // content-addressed blob, the verify step below confirms byte equality.
            if let Err(rename_err) = fs::rename(&tmp_path, &final_path) {
                let _ = fs::remove_file(&tmp_path);
                if !final_path.exists() {
                    return Err(MirrorError::new(
                        RefusalCode::EndpointOrCanaryUnavailable,
                        format!(
                            "failed to commit CAS blob '{}': {rename_err}",
                            final_path.display()
                        ),
                    ));
                }
            }
        }

        // Write-then-verify: read back from disk and assert exact digest match.
        let _verified_bytes = self.read_verified(&cas_uri, &expected)?;
        Ok((expected, cas_uri))
    }

    /// Read a CAS blob and verify its SHA-256 digest matches both the URI and `expected`.
    /// Missing file or any 1-byte mutation refuses with `FQUARRY-REF-267` (exit 8).
    pub fn read_verified(&self, cas_uri: &str, expected: &Digest) -> Result<Vec<u8>, MirrorError> {
        let (path, uri_digest) = self.path_for_uri(cas_uri)?;
        if uri_digest != *expected {
            return Err(MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!(
                    "CAS URI digest ({}) does not match expected digest ({})",
                    uri_digest.to_hex(),
                    expected.to_hex()
                ),
            ));
        }
        let bytes = fs::read(&path).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!(
                    "missing or unreadable CAS blob '{}' for {}: {e}",
                    path.display(),
                    cas_uri
                ),
            )
        })?;
        let actual = Digest::sha256(&bytes);
        if actual != *expected {
            return Err(MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!(
                    "CAS blob tamper detected for {}: expected sha256 {}, observed {}",
                    cas_uri,
                    expected.to_hex(),
                    actual.to_hex()
                ),
            ));
        }
        Ok(bytes)
    }

    /// Persist a `TermsReceipt` atomically under `<root>/terms/<sanitized_source_id>.json`.
    pub fn save_terms_receipt(
        &self,
        receipt: &TermsReceipt,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<PathBuf, MirrorError> {
        self.ensure_dirs(principal, config)?;
        let path = self.terms_receipt_path(&receipt.source_id);
        let bytes = serde_json::to_vec_pretty(receipt).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("failed to serialize TermsReceipt: {e}"),
            )
        })?;
        atomic_write_json(&path, &bytes)?;
        Ok(path)
    }

    /// Load a previously captured `TermsReceipt` for `source_id`, verifying its CAS blob still exists
    /// and matches `terms_sha256` (`FQUARRY-REF-267` if tampered or missing).
    pub fn load_verified_terms_receipt(
        &self,
        source_id: &str,
    ) -> Result<Option<TermsReceipt>, MirrorError> {
        let path = self.terms_receipt_path(source_id);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read(&path).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("failed to read terms receipt '{}': {e}", path.display()),
            )
        })?;
        let receipt: TermsReceipt = serde_json::from_slice(&raw).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("corrupt terms receipt '{}': {e}", path.display()),
            )
        })?;
        if receipt.source_id != source_id || receipt.http_status != 200 || receipt.raw_bytes == 0 {
            return Err(MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("terms receipt for '{source_id}' has inconsistent source, status or size"),
            ));
        }
        let bytes = self.read_verified(&receipt.cas_uri, &Digest(receipt.terms_sha256))?;
        if bytes.len() as u64 != receipt.raw_bytes {
            return Err(MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("terms byte length differs from the receipt for '{source_id}'"),
            ));
        }
        Ok(Some(receipt))
    }

    /// Persist a `MirrorReceipt` atomically under `<root>/receipts/<sanitized_source_id>.json`.
    pub fn save_mirror_receipt(
        &self,
        receipt: &MirrorReceipt,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<PathBuf, MirrorError> {
        self.ensure_dirs(principal, config)?;
        let path = self.mirror_receipt_path(&receipt.source_id);
        let bytes = serde_json::to_vec_pretty(receipt).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("failed to serialize MirrorReceipt: {e}"),
            )
        })?;
        atomic_write_json(&path, &bytes)?;
        Ok(path)
    }

    /// Load a persisted `MirrorReceipt` for `source_id`.
    pub fn load_mirror_receipt(
        &self,
        source_id: &str,
    ) -> Result<Option<MirrorReceipt>, MirrorError> {
        let path = self.mirror_receipt_path(source_id);
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read(&path).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("failed to read mirror receipt '{}': {e}", path.display()),
            )
        })?;
        let receipt: MirrorReceipt = serde_json::from_slice(&raw).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("corrupt mirror receipt '{}': {e}", path.display()),
            )
        })?;
        if receipt.source_id != source_id {
            return Err(MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("mirror receipt source does not match '{source_id}'"),
            ));
        }
        Ok(Some(receipt))
    }

    /// Append a non-overwriting bitemporal snapshot-lane record (`ADR-DATA-07`).
    /// Never overwrites earlier vintages: allocates the next monotonic `revision_seq` under
    /// `<root>/lanes/<RL>/<sanitized_source_id>_rev<NNNN>.json`.
    pub fn append_lane_snapshot(
        &self,
        mut record: LaneSnapshotRecord,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(LaneSnapshotRecord, PathBuf), MirrorError> {
        self.ensure_dirs(principal, config)?;
        let lane_dir = self.lanes_dir().join(record.lane.as_str());
        fs::create_dir_all(&lane_dir).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to create lane dir '{}': {e}", lane_dir.display()),
            )
        })?;
        set_dir_mode_restricted(&lane_dir);

        let safe_id = sanitize_source_id(&record.source_id);
        let mut next_seq: u64 = 1;
        loop {
            let candidate = lane_dir.join(format!("{safe_id}_rev{next_seq:04}.json"));
            if !candidate.exists() {
                record.revision_seq = next_seq;
                let bytes = serde_json::to_vec_pretty(&record).map_err(|e| {
                    MirrorError::new(
                        RefusalCode::CasIntegrityFailed,
                        format!("failed to serialize LaneSnapshotRecord: {e}"),
                    )
                })?;
                // Use create_new so an existing vintage can never be clobbered.
                let mut f = OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&candidate)
                    .map_err(|e| {
                        MirrorError::new(
                            RefusalCode::EndpointOrCanaryUnavailable,
                            format!(
                                "failed to create lane snapshot '{}': {e}",
                                candidate.display()
                            ),
                        )
                    })?;
                f.write_all(&bytes).map_err(|e| {
                    MirrorError::new(
                        RefusalCode::EndpointOrCanaryUnavailable,
                        format!("failed to write lane snapshot: {e}"),
                    )
                })?;
                f.sync_all().map_err(|e| {
                    MirrorError::new(
                        RefusalCode::EndpointOrCanaryUnavailable,
                        format!("failed to fsync lane snapshot: {e}"),
                    )
                })?;
                return Ok((record, candidate));
            }
            next_seq = next_seq.saturating_add(1);
        }
    }

    /// List all archived revisions for `(lane, source_id)` in revision order.
    pub fn list_lane_snapshots(
        &self,
        lane: SnapshotLane,
        source_id: &str,
    ) -> Result<Vec<LaneSnapshotRecord>, MirrorError> {
        let lane_dir = self.lanes_dir().join(lane.as_str());
        if !lane_dir.exists() {
            return Ok(Vec::new());
        }
        let prefix = format!("{}_rev", sanitize_source_id(source_id));
        let mut entries = Vec::new();
        for dir_entry in fs::read_dir(&lane_dir).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("failed to scan lane dir '{}': {e}", lane_dir.display()),
            )
        })? {
            let dir_entry = dir_entry.map_err(|e| {
                MirrorError::new(
                    RefusalCode::CasIntegrityFailed,
                    format!("failed to read lane entry: {e}"),
                )
            })?;
            let fname = dir_entry.file_name().to_string_lossy().to_string();
            if fname.starts_with(&prefix) && fname.ends_with(".json") {
                let raw = fs::read(dir_entry.path()).map_err(|e| {
                    MirrorError::new(
                        RefusalCode::CasIntegrityFailed,
                        format!("failed to read lane snapshot '{}': {e}", fname),
                    )
                })?;
                let rec: LaneSnapshotRecord = serde_json::from_slice(&raw).map_err(|e| {
                    MirrorError::new(
                        RefusalCode::CasIntegrityFailed,
                        format!("corrupt lane snapshot '{}': {e}", fname),
                    )
                })?;
                entries.push(rec);
            }
        }
        entries.sort_by_key(|r| r.revision_seq);
        Ok(entries)
    }

    pub fn terms_receipt_path(&self, source_id: &str) -> PathBuf {
        self.terms_dir()
            .join(format!("{}.json", sanitize_source_id(source_id)))
    }

    pub fn mirror_receipt_path(&self, source_id: &str) -> PathBuf {
        self.receipts_dir()
            .join(format!("{}.json", sanitize_source_id(source_id)))
    }
}

fn sanitize_source_id(source_id: &str) -> String {
    source_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn atomic_write_json(path: &Path, bytes: &[u8]) -> Result<(), MirrorError> {
    let parent = path.parent().ok_or_else(|| {
        MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!("target path '{}' has no parent directory", path.display()),
        )
    })?;
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("receipt.json");
    let tmp = parent.join(format!(".{fname}.tmp-{}", next_tmp_suffix()));
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to open temp file '{}': {e}", tmp.display()),
            )
        })?;
    f.write_all(bytes).map_err(|e| {
        MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!("failed to write temp file '{}': {e}", tmp.display()),
        )
    })?;
    f.sync_all().map_err(|e| {
        MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!("failed to fsync temp file '{}': {e}", tmp.display()),
        )
    })?;
    drop(f);
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!("failed to commit '{}': {e}", path.display()),
        )
    })?;
    Ok(())
}

#[cfg(unix)]
fn set_dir_mode_restricted(path: &Path) {
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o750));
}

#[cfg(not(unix))]
fn set_dir_mode_restricted(_path: &Path) {}

#[cfg(unix)]
fn set_blob_mode_readonly(path: &Path) {
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o440));
}

#[cfg(not(unix))]
fn set_blob_mode_readonly(_path: &Path) {}
