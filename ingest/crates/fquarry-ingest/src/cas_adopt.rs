//! CAS adoption of verified `fquarry-mirror` payloads and zero-stand-in readback verification
//! (`BD-019.03`, `ADR-DATA-05`, `INV-DATA-3`, `G-DATA-MIRROR`).
//!
//! Every adopted blob is keyed by `content_sha256` alongside its pinned `terms_sha256`.
//! Every read re-verifies BOTH `content_sha256` AND `terms_sha256` on disk; any missing file
//! or 1-byte tamper refuses `FQUARRY-REF-267` (exit 8) with zero fallback to stand-ins.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fquarry_mirror::{Digest as MirrorDigest, EndpointStatus, MirrorCas, MirrorReceipt};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::corpus::CORPUS_WIRE_BUDGET;
use serde::{Deserialize, Serialize};

use crate::{FQUARRY_REF_267, IngestError, sha256_wire_digest};

/// Metadata record persisted for each adopted payload inside the ingest CAS store.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdoptedBlobRecord {
    pub source_id: String,
    pub vintage_tag: String,
    pub content_sha256: WireDigest,
    pub terms_sha256: WireDigest,
    pub bytes_len: u64,
    pub status: String,
}

/// Perturbation check result (`fquarry data verify --corpus <id> --perturb-check`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerturbCheckResult {
    pub one_byte_tamper_refusal: String,
    pub one_byte_tamper_exit: u8,
    pub missing_blob_refusal: String,
    pub missing_blob_exit: u8,
}

/// Content-addressed storage store for verified adopted payloads (`INV-DATA-3`).
#[derive(Clone, Debug)]
pub struct AdoptedCasStore {
    root: PathBuf,
}

impl AdoptedCasStore {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, IngestError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join("objects")).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "cas_init_failed",
                format!("cannot initialize CAS objects directory: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        fs::create_dir_all(root.join("terms")).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "cas_init_failed",
                format!("cannot initialize CAS terms directory: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        fs::create_dir_all(root.join("records")).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "cas_init_failed",
                format!("cannot initialize CAS records directory: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn object_path(&self, content_sha256: &WireDigest) -> PathBuf {
        self.root.join("objects").join(content_sha256.as_str())
    }

    pub fn terms_path(&self, terms_sha256: &WireDigest) -> PathBuf {
        self.root.join("terms").join(terms_sha256.as_str())
    }

    /// Adopt a verified `fquarry-mirror` receipt + raw payload + terms bytes from `MirrorCas`.
    /// Only `Live` or `ArchivedSubstitute` receipts may be adopted (`Unavailable` refuses 267).
    pub fn adopt_from_mirror(
        &self,
        mirror_cas: &MirrorCas,
        receipt: &MirrorReceipt,
        vintage_tag: &str,
    ) -> Result<AdoptedBlobRecord, IngestError> {
        let ep_status = receipt.endpoint_status();
        if !matches!(
            ep_status,
            EndpointStatus::Live | EndpointStatus::ArchivedSubstitute
        ) {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "unavailable_mirror_receipt",
                format!(
                    "mirror receipt for `{}` has status {:?}; only Live or checked ArchivedSubstitute may be adopted",
                    receipt.source_id, ep_status
                ),
                format!("fquarry data verify --corpus {}", receipt.source_id),
            ));
        }

        let Some(snap) = receipt.admitted_snapshot() else {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "missing_admitted_snapshot",
                format!(
                    "mirror receipt for `{}` lacks admitted snapshot",
                    receipt.source_id
                ),
                format!("fquarry data verify --corpus {}", receipt.source_id),
            ));
        };

        let content_dig = MirrorDigest(snap.content_sha256);
        let terms_dig = MirrorDigest(snap.terms_sha256);
        let payload_bytes = mirror_cas
            .read_verified(&snap.cas_uri, &content_dig)
            .map_err(|e| {
                IngestError::new(
                    FQUARRY_REF_267,
                    8,
                    "G-DATA-MIRROR",
                    "mirror_payload_read_failed",
                    format!(
                        "mirror CAS readback failed for `{}`: {e}",
                        receipt.source_id
                    ),
                    format!("fquarry data verify --corpus {}", receipt.source_id),
                )
            })?;
        let terms_uri = MirrorCas::uri_for_digest(&terms_dig);
        let terms_bytes = mirror_cas
            .read_verified(&terms_uri, &terms_dig)
            .map_err(|e| {
                IngestError::new(
                    FQUARRY_REF_267,
                    8,
                    "G-DATA-MIRROR",
                    "mirror_terms_read_failed",
                    format!(
                        "mirror terms CAS readback failed for `{}`: {e}",
                        receipt.source_id
                    ),
                    format!("fquarry data verify --corpus {}", receipt.source_id),
                )
            })?;

        self.adopt_verified_bytes(
            &receipt.source_id,
            vintage_tag,
            ep_status.as_str(),
            &payload_bytes,
            &content_dig.to_hex(),
            &terms_bytes,
            &terms_dig.to_hex(),
        )
    }

    /// Adopt verified payload + terms bytes directly after checking both expected SHA-256 hashes.
    #[allow(clippy::too_many_arguments)]
    pub fn adopt_verified_bytes(
        &self,
        source_id: &str,
        vintage_tag: &str,
        status: &str,
        payload_bytes: &[u8],
        expected_content_sha256: &str,
        terms_bytes: &[u8],
        expected_terms_sha256: &str,
    ) -> Result<AdoptedBlobRecord, IngestError> {
        validate_safe_source_id(source_id)?;
        let actual_content = sha256_wire_digest(payload_bytes);
        let expected_content = WireDigest::parse_hex(expected_content_sha256).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "invalid_content_sha256",
                format!("invalid expected content_sha256 for `{source_id}`: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        if actual_content != expected_content {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "content_sha256_mismatch",
                format!(
                    "adopted payload SHA-256 mismatch for `{source_id}`: expected {}, got {}",
                    expected_content.as_str(),
                    actual_content.as_str()
                ),
                "fquarry data verify --corpus mvc-0",
            ));
        }

        let actual_terms = sha256_wire_digest(terms_bytes);
        let expected_terms = WireDigest::parse_hex(expected_terms_sha256).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "invalid_terms_sha256",
                format!("invalid expected terms_sha256 for `{source_id}`: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        if actual_terms != expected_terms {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "terms_sha256_mismatch",
                format!(
                    "adopted terms SHA-256 mismatch for `{source_id}`: expected {}, got {}",
                    expected_terms.as_str(),
                    actual_terms.as_str()
                ),
                "fquarry data verify --corpus mvc-0",
            ));
        }

        publish(&self.object_path(&actual_content), payload_bytes)?;
        publish(&self.terms_path(&actual_terms), terms_bytes)?;

        let record = AdoptedBlobRecord {
            source_id: source_id.to_owned(),
            vintage_tag: vintage_tag.to_owned(),
            content_sha256: actual_content,
            terms_sha256: actual_terms,
            bytes_len: payload_bytes.len() as u64,
            status: status.to_owned(),
        };
        let rec_bytes = to_jcs_bytes(&record, CORPUS_WIRE_BUDGET).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "record_encode_failed",
                format!("cannot serialize adopted blob record: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        let record_path = self.root.join("records").join(format!("{source_id}.json"));
        if fs::read(&record_path).ok().as_deref() != Some(rec_bytes.as_slice()) {
            write_whole(&record_path, &rec_bytes)?;
        }
        Ok(record)
    }

    /// Read back an adopted payload, re-verifying BOTH `content_sha256` and `terms_sha256`
    /// on disk (`INV-DATA-3`). Refuses `FQUARRY-REF-267` (exit 8) on any missing or tampered byte.
    pub fn read_verified(
        &self,
        source_id: &str,
        expected_content: &WireDigest,
        expected_terms: &WireDigest,
    ) -> Result<Vec<u8>, IngestError> {
        let obj_path = self.object_path(expected_content);
        let payload = fs::read(&obj_path).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "missing_cas_blob",
                format!(
                    "adopted CAS blob missing for `{source_id}` at {} ({e}); zero silent stand-ins allowed",
                    obj_path.display()
                ),
                format!("fquarry data verify --corpus {source_id}"),
            )
        })?;
        let actual_content = sha256_wire_digest(&payload);
        if &actual_content != expected_content {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "cas_blob_hash_mismatch",
                format!(
                    "adopted CAS blob hash mismatch for `{source_id}`: expected {}, computed {}",
                    expected_content.as_str(),
                    actual_content.as_str()
                ),
                format!("fquarry data verify --corpus {source_id}"),
            ));
        }

        let terms_path = self.terms_path(expected_terms);
        let terms = fs::read(&terms_path).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "missing_cas_terms_blob",
                format!(
                    "adopted terms CAS blob missing for `{source_id}` at {} ({e})",
                    terms_path.display()
                ),
                format!("fquarry data verify --corpus {source_id}"),
            )
        })?;
        let actual_terms = sha256_wire_digest(&terms);
        if &actual_terms != expected_terms {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "cas_terms_hash_mismatch",
                format!(
                    "adopted terms hash mismatch for `{source_id}`: expected {}, computed {}",
                    expected_terms.as_str(),
                    actual_terms.as_str()
                ),
                format!("fquarry data verify --corpus {source_id}"),
            ));
        }

        Ok(payload)
    }

    /// Read back an adopted record by `source_id`.
    pub fn load_record(&self, source_id: &str) -> Result<AdoptedBlobRecord, IngestError> {
        validate_safe_source_id(source_id)?;
        let p = self.root.join("records").join(format!("{source_id}.json"));
        let bytes = fs::read(&p).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "missing_adopted_record",
                format!("no adopted record for `{source_id}`: {e}"),
                format!("fquarry data verify --corpus {source_id}"),
            )
        })?;
        let (rec, _): (AdoptedBlobRecord, _) = from_strict_json(&bytes, CORPUS_WIRE_BUDGET)
            .map_err(|e| {
                IngestError::new(
                    FQUARRY_REF_267,
                    8,
                    "G-DATA-MIRROR",
                    "corrupt_adopted_record",
                    format!("corrupt adopted record for `{source_id}`: {e}"),
                    format!("fquarry data verify --corpus {source_id}"),
                )
            })?;
        Ok(rec)
    }

    /// Run a non-destructive perturbation self-check in an isolated temp copy proving that
    /// (a) a 1-byte tamper and (b) a missing blob both refuse `FQUARRY-REF-267` (exit 8).
    pub fn run_perturb_check(
        &self,
        scratch_dir: &Path,
        record: &AdoptedBlobRecord,
    ) -> Result<PerturbCheckResult, IngestError> {
        let payload = self.read_verified(
            &record.source_id,
            &record.content_sha256,
            &record.terms_sha256,
        )?;
        let terms = fs::read(self.terms_path(&record.terms_sha256)).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "perturb_terms_read_failed",
                format!("cannot read terms for perturb check: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;

        let temp_cas = Self::open(scratch_dir)?;
        temp_cas.adopt_verified_bytes(
            &record.source_id,
            &record.vintage_tag,
            &record.status,
            &payload,
            record.content_sha256.as_str(),
            &terms,
            record.terms_sha256.as_str(),
        )?;

        // (a) 1-byte tamper on the scratch copy.
        let mut mutated = payload.clone();
        if let Some(first) = mutated.first_mut() {
            *first ^= 0x01;
        } else {
            mutated.push(0x01);
        }
        let scratch_obj = temp_cas.object_path(&record.content_sha256);
        fs::write(&scratch_obj, &mutated).map_err(|e| {
            IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "perturb_write_failed",
                format!("cannot write 1-byte tamper fixture: {e}"),
                "fquarry data verify --corpus mvc-0",
            )
        })?;
        let tamper_err = match temp_cas.read_verified(
            &record.source_id,
            &record.content_sha256,
            &record.terms_sha256,
        ) {
            Ok(_) => {
                return Err(IngestError::new(
                    FQUARRY_REF_267,
                    8,
                    "G-DATA-MIRROR",
                    "perturb_tamper_not_detected",
                    "1-byte tamper self-check unexpectedly succeeded instead of refusing FQUARRY-REF-267",
                    "fquarry data verify --corpus mvc-0",
                ));
            }
            Err(err) => err,
        };

        // (b) Missing blob check using a distinct nonexistent digest (never deleting any file).
        let missing_digest =
            WireDigest::parse_hex(&"f".repeat(64)).expect("valid nonexistent digest");
        let missing_err = match temp_cas.read_verified(
            &record.source_id,
            &missing_digest,
            &record.terms_sha256,
        ) {
            Ok(_) => {
                return Err(IngestError::new(
                    FQUARRY_REF_267,
                    8,
                    "G-DATA-MIRROR",
                    "perturb_missing_not_detected",
                    "missing CAS blob self-check unexpectedly succeeded instead of refusing FQUARRY-REF-267",
                    "fquarry data verify --corpus mvc-0",
                ));
            }
            Err(err) => err,
        };

        Ok(PerturbCheckResult {
            one_byte_tamper_refusal: tamper_err.code,
            one_byte_tamper_exit: tamper_err.exit_code,
            missing_blob_refusal: missing_err.code,
            missing_blob_exit: missing_err.exit_code,
        })
    }
}

/// Stores `bytes` at `path` and says whether it had to write. The same bytes stay as they are, and other
/// bytes at the path refuse: a stored file never changes.
pub(crate) fn publish(path: &Path, bytes: &[u8]) -> Result<bool, IngestError> {
    match fs::read(path) {
        Ok(stored) if stored == bytes => Ok(false),
        Ok(_) => Err(store_refusal(
            "stored_file_differs",
            format!("{} already holds other bytes", path.display()),
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            write_whole(path, bytes).map(|()| true)
        }
        Err(e) => Err(store_refusal(
            "stored_file_unreadable",
            format!("cannot read {}: {e}", path.display()),
        )),
    }
}

/// Writes a file under a temporary name and moves it into place, so that a stop in between leaves either
/// no file at `path` or the complete one.
pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), IngestError> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let (Some(dir), Some(name)) = (path.parent(), path.file_name()) else {
        return Err(store_refusal(
            "stored_file_path",
            "a stored file needs a name",
        ));
    };
    let temporary = dir.join(format!(
        ".{}.{}-{}.tmp",
        name.to_string_lossy(),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        let mut file = fs::File::create_new(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)?;
        fs::File::open(dir)?.sync_all()
    };
    write().map_err(|e| {
        let _ = fs::remove_file(&temporary);
        store_refusal(
            "stored_file_write_failed",
            format!("cannot write {}: {e}", path.display()),
        )
    })
}

pub(crate) fn store_refusal(reason: &str, message: impl Into<String>) -> IngestError {
    IngestError::new(
        FQUARRY_REF_267,
        8,
        "G-DATA-MIRROR",
        reason,
        message,
        "fquarry data verify --corpus mvc-0",
    )
}

pub(crate) fn validate_safe_source_id(source_id: &str) -> Result<(), IngestError> {
    if source_id.is_empty()
        || source_id.len() > 128
        || source_id == "."
        || source_id == ".."
        || source_id.contains("..")
        || source_id.contains('/')
        || source_id.contains('\\')
        || source_id.contains('\0')
        || source_id
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(IngestError::new(
            FQUARRY_REF_267,
            8,
            "G-DATA-MIRROR",
            "invalid_source_id_path",
            format!("invalid source_id `{source_id}`: must be a safe non-empty leaf identifier"),
            "fquarry data catalog --show-status",
        ));
    }
    Ok(())
}
