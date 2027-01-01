//! Content-addressed raw mirror store (`mirror/`), write-then-verify atomic writes,
//! and strict SHA-256 readback verification (`INV-DATA-3`, `FQUARRY-REF-267`).

use crate::canary::evaluate_canary_and_schema;
use crate::custody::{ExecutionPrincipal, MirrorConfig, enforce_mirror_custody};
use crate::roster::{MirrorRoster, RosterEntry};
use crate::types::{
    AvailabilityBound, Digest, EndpointStatus, LaneSnapshotRecord, MIRROR_RUN_SCHEMA, MirrorError,
    MirrorFailure, MirrorOutcome, MirrorReceipt, MirrorRunManifest, MirrorRunSpan, RefusalCode,
    RunReceipt, SnapshotLane, TermsReceipt,
};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

const LANE_ARCHIVE_SCHEMA: &str = "fquarry.mirror_lane_archive.v1";
/// A receipt is a few hundred bytes. Larger blobs are payloads or terms and are not parsed.
const MAX_RECEIPT_BYTES: u64 = 1 << 16;

/// What [`MirrorCas::verify_runs`] checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunChainReport {
    /// Digest and content of every manifest, oldest first.
    pub manifests: Vec<(Digest, MirrorRunManifest)>,
    /// Receipts read back, over all manifests.
    pub receipts: usize,
    /// Distinct payload and terms blobs read back.
    pub blobs: usize,
}

/// Bind the source contract and terms that held at capture, even after either changes.
/// The archive digest also covers the lane, vintage and all supplied time bounds.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LaneArchive {
    schema: String,
    record: LaneSnapshotRecord,
    source: RosterEntry,
    terms: TermsReceipt,
}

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

    /// Published run manifests, `<sequence>_<digest>.json`, each a link to its blob.
    pub fn runs_dir(&self) -> PathBuf {
        self.root.join("runs")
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
            self.runs_dir(),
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
            // Both names have to survive a power cut: the blob's, and the one of its folder, which may be new.
            sync_folder(&shard_dir)?;
            sync_folder(&self.blobs_dir())?;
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

    /// Archive each receipt under its digest before replacing the latest-source view.
    /// An existing legacy latest receipt is retained too; preserving its canonical
    /// encoding does not prove chronology or reconstruct missing capture history.
    pub fn save_mirror_receipt(
        &self,
        receipt: &MirrorReceipt,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<PathBuf, MirrorError> {
        self.ensure_dirs(principal, config)?;
        if let Some(previous) = self.load_mirror_receipt(&receipt.source_id)? {
            self.archive_mirror_receipt(&previous, principal, config)?;
        }
        self.archive_mirror_receipt(receipt, principal, config)?;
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

    fn archive_mirror_receipt(
        &self,
        receipt: &MirrorReceipt,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(), MirrorError> {
        let bytes =
            serde_json::to_vec(receipt).map_err(|e| integrity(format!("receipt encoding: {e}")))?;
        self.put_bytes_verified(&bytes, principal, config)?;
        Ok(())
    }

    /// Read the exact capture receipt. Never substitute the current source receipt.
    pub fn load_mirror_receipt_by_digest(
        &self,
        source_id: &str,
        digest: &Digest,
    ) -> Result<MirrorReceipt, MirrorError> {
        let bytes = self.read_verified(&Self::uri_for_digest(digest), digest)?;
        let receipt: MirrorReceipt = serde_json::from_slice(&bytes)
            .map_err(|e| integrity(format!("archived receipt encoding: {e}")))?;
        if receipt.source_id != source_id || receipt.receipt_digest()? != *digest {
            return Err(integrity(
                "archived receipt source or canonical digest mismatch",
            ));
        }
        Ok(receipt)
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

    /// Publish the manifest of one complete run. `receipts` may come in fetch order; the manifest
    /// lists exactly one per roster entry, in roster order.
    ///
    /// Call this after the last receipt is stored: a run that stops earlier leaves its receipts in the
    /// store and no manifest.
    pub fn append_run(
        &self,
        roster_raw: &[u8],
        started_utc: i64,
        ended_utc: i64,
        receipts: Vec<RunReceipt>,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(MirrorRunManifest, Digest), MirrorError> {
        let frozen = MirrorRoster::from_toml_bytes(roster_raw)?;
        let sources = &frozen.roster.sources;
        let given = receipts.len();
        let mut by_source: BTreeMap<String, Digest> = receipts
            .into_iter()
            .map(|row| (row.source_id, row.receipt))
            .collect();
        let ordered: Vec<RunReceipt> = sources
            .iter()
            .filter_map(|entry| by_source.remove_entry(&entry.source_id))
            .map(|(source_id, receipt)| RunReceipt { source_id, receipt })
            .collect();
        if given != sources.len() || ordered.len() != sources.len() {
            return Err(integrity(format!(
                "a run needs one receipt for each of {} roster entries; {given} came, {} match",
                sources.len(),
                ordered.len()
            )));
        }
        // The roster is stored too, so the order can still be checked when the roster file is gone.
        self.put_bytes_verified(roster_raw, principal, config)?;
        let span = MirrorRunSpan::Run {
            roster_digest: frozen.raw_digest,
            started_utc,
            ended_utc,
        };
        self.publish_run(span, ordered, principal, config)
    }

    /// Publish every receipt that earlier runs stored as manifest 1, marked `Backfill`.
    pub fn backfill_runs(
        &self,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(MirrorRunManifest, Digest), MirrorError> {
        self.ensure_dirs(principal, config)?;
        let mut found = Vec::new();
        for shard in read_dir_sorted(&self.blobs_dir())? {
            for path in read_dir_sorted(&shard)? {
                let name = path.file_name().and_then(|name| name.to_str());
                let Some(digest) = name.and_then(|name| Digest::from_hex(name).ok()) else {
                    continue;
                };
                let size = fs::metadata(&path)
                    .map_err(|e| integrity(format!("inspect '{}': {e}", path.display())))?
                    .len();
                if size > MAX_RECEIPT_BYTES {
                    continue;
                }
                let bytes = self.read_verified(&Self::uri_for_digest(&digest), &digest)?;
                if let Ok(receipt) = serde_json::from_slice::<MirrorReceipt>(&bytes)
                    && receipt.receipt_digest()? == digest
                {
                    found.push((receipt.attempted_utc, receipt.source_id, digest));
                }
            }
        }
        if found.is_empty() {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "the store holds no receipts to backfill",
            ));
        }
        found.sort();
        let receipts = found
            .into_iter()
            .map(|(_, source_id, receipt)| RunReceipt { source_id, receipt })
            .collect();
        self.publish_run(MirrorRunSpan::Backfill, receipts, principal, config)
    }

    fn publish_run(
        &self,
        span: MirrorRunSpan,
        receipts: Vec<RunReceipt>,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(MirrorRunManifest, Digest), MirrorError> {
        self.ensure_dirs(principal, config)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.state_dir().join("runs.lock"))
            .map_err(|e| integrity(format!("open the run lock: {e}")))?;
        lock.lock_exclusive()
            .map_err(|e| integrity(format!("take the run lock: {e}")))?;
        let published = self.list_runs()?;
        if span == MirrorRunSpan::Backfill && !published.is_empty() {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "a backfill can only be the first run manifest",
            ));
        }
        if let Some((sequence, digest, path)) = published.last() {
            self.read_run(*sequence, digest, path)?;
        }
        let manifest = MirrorRunManifest {
            schema: MIRROR_RUN_SCHEMA.to_string(),
            sequence: published.len() as u64 + 1,
            previous: published.last().map(|(_, digest, _)| *digest),
            span,
            receipts,
        };
        let (digest, uri) = self.put_bytes_verified(&manifest.to_bytes()?, principal, config)?;
        let (blob, _) = self.path_for_uri(&uri)?;
        let name = format!("{:06}_{digest}.json", manifest.sequence);
        fs::hard_link(blob, self.runs_dir().join(name))
            .map_err(|e| integrity(format!("publish run manifest: {e}")))?;
        sync_folder(&self.runs_dir())?;
        Ok((manifest, digest))
    }

    /// The published manifests by number. A gap, a repeat or a foreign file refuses.
    fn list_runs(&self) -> Result<Vec<(u64, Digest, PathBuf)>, MirrorError> {
        if !self.runs_dir().exists() {
            return Ok(Vec::new());
        }
        let mut runs = Vec::new();
        for path in read_dir_sorted(&self.runs_dir())? {
            let name = path.file_name().and_then(|name| name.to_str());
            let (sequence, digest) = name
                .and_then(|name| name.strip_suffix(".json")?.split_once('_'))
                .and_then(|(number, hex)| {
                    Some((number.parse::<u64>().ok()?, Digest::from_hex(hex).ok()?))
                })
                .ok_or_else(|| integrity(format!("not a run manifest: '{}'", path.display())))?;
            let expected = runs.len() as u64 + 1;
            if sequence != expected {
                return Err(integrity(format!(
                    "run manifest {expected} is missing or repeated; found {sequence}"
                )));
            }
            runs.push((sequence, digest, path));
        }
        Ok(runs)
    }

    fn read_run(
        &self,
        sequence: u64,
        digest: &Digest,
        path: &Path,
    ) -> Result<MirrorRunManifest, MirrorError> {
        let bytes = self.read_verified(&Self::uri_for_digest(digest), digest)?;
        let published = fs::read(path)
            .map_err(|e| integrity(format!("read run manifest '{}': {e}", path.display())))?;
        let manifest = MirrorRunManifest::decode(&bytes)?;
        if published != bytes || manifest.sequence != sequence {
            return Err(integrity(format!(
                "the file of run manifest {sequence} holds something else"
            )));
        }
        Ok(manifest)
    }

    /// The rosters of the published runs, each once, the one used last first.
    pub fn run_rosters(&self) -> Result<Vec<Digest>, MirrorError> {
        let mut rosters = Vec::new();
        for (sequence, digest, path) in self.list_runs()?.into_iter().rev() {
            let run = self.read_run(sequence, &digest, &path)?;
            if let MirrorRunSpan::Run { roster_digest, .. } = run.span
                && !rosters.contains(&roster_digest)
            {
                rosters.push(roster_digest);
            }
        }
        Ok(rosters)
    }

    /// Check the whole chain: every manifest, its link, the roster order, each receipt, and the bytes
    /// each receipt admitted. Missing or changed bytes anywhere refuse with `FQUARRY-REF-267`.
    pub fn verify_runs(&self) -> Result<RunChainReport, MirrorError> {
        let mut manifests: Vec<(Digest, MirrorRunManifest)> = Vec::new();
        let mut receipts = 0;
        let mut blobs = BTreeSet::new();
        for (sequence, digest, path) in self.list_runs()? {
            let manifest = self.read_run(sequence, &digest, &path)?;
            if manifest.previous != manifests.last().map(|(digest, _)| *digest) {
                return Err(integrity(format!(
                    "run manifest {sequence} names another predecessor"
                )));
            }
            if let MirrorRunSpan::Run { roster_digest, .. } = &manifest.span {
                let raw =
                    self.read_verified(&Self::uri_for_digest(roster_digest), roster_digest)?;
                let roster = MirrorRoster::from_toml_bytes(&raw)?.roster;
                let expected = roster.sources.iter().map(|entry| &entry.source_id);
                if !expected.eq(manifest.receipts.iter().map(|row| &row.source_id)) {
                    return Err(integrity(format!(
                        "run manifest {sequence} does not follow its roster"
                    )));
                }
            }
            for row in &manifest.receipts {
                let receipt = self.load_mirror_receipt_by_digest(&row.source_id, &row.receipt)?;
                receipts += 1;
                let Some(snapshot) = receipt.admitted_snapshot() else {
                    continue;
                };
                for content in [snapshot.content_sha256, snapshot.terms_sha256].map(Digest) {
                    if blobs.insert(content) {
                        self.read_verified(&Self::uri_for_digest(&content), &content)?;
                    }
                }
            }
            manifests.push((digest, manifest));
        }
        Ok(RunChainReport {
            manifests,
            receipts,
            blobs: blobs.len(),
        })
    }

    /// Append an immutable capture with the source and terms used by that fetch.
    /// The source lock serializes revision allocation. Linking a complete CAS object
    /// publishes no partial JSON; mutable latest-source views are never read here.
    pub fn append_lane_snapshot(
        &self,
        mut record: LaneSnapshotRecord,
        source: &RosterEntry,
        terms: &TermsReceipt,
        principal: &ExecutionPrincipal,
        config: &MirrorConfig,
    ) -> Result<(LaneSnapshotRecord, Digest), MirrorError> {
        self.ensure_dirs(principal, config)?;
        validate_source_key(&record.source_id)?;
        let lane_dir = self.lanes_dir().join(record.lane.as_str());
        fs::create_dir_all(&lane_dir).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to create lane dir '{}': {e}", lane_dir.display()),
            )
        })?;
        set_dir_mode_restricted(&lane_dir);
        let lock_path = self.state_dir().join(format!(
            "{}-{}.lock",
            record.lane.as_str(),
            record.source_id
        ));
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)
            .map_err(|e| integrity(format!("open lane lock: {e}")))?;
        lock.lock_exclusive()
            .map_err(|e| integrity(format!("lock lane: {e}")))?;
        let mut last_seq = 0;
        for entry in fs::read_dir(&lane_dir).map_err(|e| integrity(format!("scan lane: {e}")))? {
            let entry = entry.map_err(|e| integrity(format!("read lane entry: {e}")))?;
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or_else(|| integrity("invalid lane filename"))?;
            if let Some(suffix) = lane_revision_suffix(name, &record.source_id) {
                // Legacy records keep their occupied revision. Reading them never
                // manufactures the missing frozen source/time commitment.
                let revision = suffix
                    .split('_')
                    .next()
                    .unwrap_or("")
                    .parse::<u64>()
                    .map_err(|_| integrity("invalid lane revision filename"))?;
                last_seq = last_seq.max(revision);
            }
        }
        record.revision_seq = last_seq
            .checked_add(1)
            .ok_or_else(|| integrity("lane revision exhausted"))?;
        let archive = LaneArchive {
            schema: LANE_ARCHIVE_SCHEMA.to_string(),
            record,
            source: source.clone(),
            terms: terms.clone(),
        };
        self.verify_lane_archive(&archive)?;
        let bytes =
            serde_json::to_vec(&archive).map_err(|e| integrity(format!("lane encoding: {e}")))?;
        let (digest, uri) = self.put_bytes_verified(&bytes, principal, config)?;
        let (blob_path, _) = self.path_for_uri(&uri)?;
        let candidate = lane_dir.join(format!(
            "{}_rev{:04}_{}.json",
            archive.record.source_id, archive.record.revision_seq, digest
        ));
        fs::hard_link(blob_path, &candidate)
            .map_err(|e| integrity(format!("publish lane: {e}")))?;
        sync_folder(&lane_dir)?;
        Ok((archive.record, digest))
    }

    /// Verify every archived revision in order. Missing, duplicate and legacy
    /// unbound revisions make the history incomplete; no later capture replaces one.
    pub fn list_lane_snapshots(
        &self,
        lane: SnapshotLane,
        source_id: &str,
    ) -> Result<Vec<LaneSnapshotRecord>, MirrorError> {
        validate_source_key(source_id)?;
        let lane_dir = self.lanes_dir().join(lane.as_str());
        if !lane_dir.exists() {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for dir_entry in fs::read_dir(&lane_dir)
            .map_err(|e| integrity(format!("scan lane '{}': {e}", lane_dir.display())))?
        {
            let dir_entry = dir_entry.map_err(|e| integrity(format!("read lane entry: {e}")))?;
            let fname = dir_entry.file_name().to_string_lossy().to_string();
            if let Some(suffix) = lane_revision_suffix(&fname, source_id) {
                let (revision, hex) = suffix
                    .split_once('_')
                    .ok_or_else(|| integrity("legacy lane record has no frozen archive digest"))?;
                let revision = revision
                    .parse::<u64>()
                    .map_err(|_| integrity("invalid lane revision"))?;
                let digest = Digest::from_hex(hex)?;
                entries.push(self.read_lane_archive(lane, source_id, revision, &digest)?);
            }
        }
        entries.sort_by_key(|r| r.revision_seq);
        for (index, record) in entries.iter().enumerate() {
            if record.revision_seq != index as u64 + 1 {
                return Err(integrity(
                    "missing or duplicate lane revision; history is incomplete",
                ));
            }
        }
        Ok(entries)
    }

    /// Read a named vintage and capture, pinned by the digest returned at capture.
    /// Integrity verification does not authenticate a publication witness or award
    /// prospective eligibility. Unknown availability remains retrospective only.
    pub fn read_lane_snapshot(
        &self,
        lane: SnapshotLane,
        source_id: &str,
        vintage_tag: &str,
        revision: u64,
        digest: &Digest,
    ) -> Result<LaneSnapshotRecord, MirrorError> {
        let record = self.read_lane_archive(lane, source_id, revision, digest)?;
        if record.vintage_tag != vintage_tag {
            return Err(integrity(
                "archive does not match the requested outcome vintage",
            ));
        }
        Ok(record)
    }

    fn read_lane_archive(
        &self,
        lane: SnapshotLane,
        source_id: &str,
        revision: u64,
        digest: &Digest,
    ) -> Result<LaneSnapshotRecord, MirrorError> {
        validate_source_key(source_id)?;
        let path = self
            .lanes_dir()
            .join(lane.as_str())
            .join(format!("{source_id}_rev{revision:04}_{digest}.json"));
        let raw =
            fs::read(&path).map_err(|e| integrity(format!("read pinned lane archive: {e}")))?;
        if Digest::sha256(&raw) != *digest {
            return Err(integrity("lane archive digest mismatch"));
        }
        self.read_verified(&Self::uri_for_digest(digest), digest)?;
        let archive: LaneArchive = serde_json::from_slice(&raw)
            .map_err(|e| integrity(format!("invalid lane archive: {e}")))?;
        if archive.record.source_id != source_id
            || archive.record.lane != lane
            || archive.record.revision_seq != revision
        {
            return Err(integrity("lane archive source, lane or revision mismatch"));
        }
        self.verify_lane_archive(&archive)?;
        Ok(archive.record)
    }

    fn verify_lane_archive(&self, archive: &LaneArchive) -> Result<(), MirrorError> {
        let record = &archive.record;
        let source = &archive.source;
        let snapshot = &record.snapshot;
        let terms = &archive.terms;
        if archive.schema != LANE_ARCHIVE_SCHEMA
            || record.revision_seq == 0
            || record.source_id != source.source_id
            || record.vintage_tag.trim().is_empty()
            || record.validity.start_utc >= record.validity.end_utc
            || source.snapshot_lane.is_some_and(|lane| lane != record.lane)
        {
            return Err(integrity(
                "invalid frozen lane identity, vintage or validity interval",
            ));
        }
        if let AvailabilityBound::Witnessed {
            earliest_utc,
            latest_utc,
            witness_id,
        } = &record.first_available
            && (earliest_utc > latest_utc || witness_id.trim().is_empty())
        {
            return Err(integrity("invalid frozen publication witness bounds"));
        }
        let receipt =
            self.load_mirror_receipt_by_digest(&record.source_id, &record.receipt_digest)?;
        let route_matches = match &receipt.outcome {
            MirrorOutcome::Live(_) => {
                source.expected_status != EndpointStatus::ArchivedSubstitute
                    && receipt.requested_url == source.canonical_url
            }
            MirrorOutcome::ArchivedSubstitute {
                original_failure, ..
            } => {
                source.expected_status == EndpointStatus::ArchivedSubstitute
                    && source.archive_for_url.as_deref() == Some(receipt.requested_url.as_str())
                    && !matches!(
                        original_failure,
                        MirrorFailure::OtherStatus(200)
                            | MirrorFailure::OriginalAvailable
                            | MirrorFailure::TermsUnverified
                    )
            }
            MirrorOutcome::Unavailable { .. } => false,
        };
        if !route_matches
            || receipt.http_status != Some(200)
            || receipt.admitted_snapshot() != Some(snapshot)
            || snapshot.retrieved_url != source.canonical_url
            || record.recorded_utc != receipt.attempted_utc
            || snapshot.retrieved_utc != receipt.attempted_utc
        {
            return Err(integrity(
                "lane snapshot differs from its exact capture receipt and source",
            ));
        }
        if terms.source_id != record.source_id
            || terms.terms_url != source.terms_url
            || terms.http_status != 200
            || terms.raw_bytes == 0
            || terms.terms_sha256 != snapshot.terms_sha256
        {
            return Err(integrity(
                "lane terms differ from the frozen source and capture",
            ));
        }
        let payload = self.read_verified(&snapshot.cas_uri, &Digest(snapshot.content_sha256))?;
        let terms_bytes = self.read_verified(&terms.cas_uri, &Digest(terms.terms_sha256))?;
        if payload.len() as u64 != snapshot.raw_bytes || terms_bytes.len() as u64 != terms.raw_bytes
        {
            return Err(integrity("archived payload or terms byte length mismatch"));
        }
        let evaluation = evaluate_canary_and_schema(
            &source.source_id,
            &source.health_body_canary,
            &source.dialect_id,
            &payload,
            snapshot.retrieved_utc,
        )
        .map_err(|e| integrity(format!("archived canary/schema failed: {}", e.message)))?;
        if evaluation.canary_receipt != snapshot.canary_receipt
            || evaluation.schema_receipt != snapshot.schema_receipt
        {
            return Err(integrity("archived canary/schema receipt mismatch"));
        }
        Ok(())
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

fn integrity(message: impl Into<String>) -> MirrorError {
    MirrorError::new(RefusalCode::CasIntegrityFailed, message)
}

/// Source IDs can contain `_rev`; only the final separator starts the revision.
/// Match the entire source ID so `source_rev10` never occupies `source`'s history.
fn lane_revision_suffix<'a>(filename: &'a str, source_id: &str) -> Option<&'a str> {
    let (file_source, revision) = filename.strip_suffix(".json")?.rsplit_once("_rev")?;
    (file_source == source_id).then_some(revision)
}

fn validate_source_key(source_id: &str) -> Result<(), MirrorError> {
    if source_id.is_empty() || source_id != sanitize_source_id(source_id) {
        return Err(integrity(
            "source id cannot be represented without a filename collision",
        ));
    }
    Ok(())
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

fn read_dir_sorted(dir: &Path) -> Result<Vec<PathBuf>, MirrorError> {
    let failed = |e| integrity(format!("scan '{}': {e}", dir.display()));
    let mut paths = fs::read_dir(dir)
        .map_err(failed)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(failed)?;
    paths.sort();
    Ok(paths)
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
    sync_folder(parent)
}

/// A synced file can still lose its name in a power cut until its folder is synced too.
fn sync_folder(folder: &Path) -> Result<(), MirrorError> {
    fs::File::open(folder)
        .and_then(|folder| folder.sync_all())
        .map_err(|e| integrity(format!("sync the folder '{}': {e}", folder.display())))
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
