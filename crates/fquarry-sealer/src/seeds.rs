//! Sealer-owned secret seed vault and private CAS persistence (`INV-P1`, `INV-SEAL-1`).
//!
//! Secret seed material never leaves the sealer's `0700` private directory and never
//! appears in `Debug` output, logs, diagnostics, or public release projections. Public
//! surfaces receive only opaque handles derived through domain-separated keyed BLAKE3.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

use fquarry_core::ids::{EvidenceCutId, SimRunId, SimWorldId};
use fquarry_ledger::{CasStore, ExchangeExpectation, ExchangeRef, StoreLimits};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use serde::{Deserialize, Serialize};

use crate::{SEALER_BUDGET, SealerError, domain_digest, encode_hex};

/// Domain tag for deriving per-world child seeds from a root custody seed.
pub const WORLD_SEED_DERIVE_DOMAIN: &str = "fquarry.sealer.world-seed.v1";
/// Domain tag for deriving opaque public handles that disclose zero seed/truth bytes.
pub const OPAQUE_HANDLE_DOMAIN: &str = "fquarry.sealer.opaque-handle.v1";
/// CAS purpose string for sealed custody objects stored inside the sealer's private CAS.
pub const SEALED_CAS_PURPOSE: &str = "sealer.private.custody.v1";
/// Access marker recorded in sealer-private CAS manifests (never agent-readable).
pub const SEALED_CAS_ACCESS: &str = "sealer-principal-only-0700";

/// Opaque public handle referencing sealed material (`INV-SEAL-1`).
///
/// Carries no raw seed bytes, no plaintext truth bytes, and no internal CAS path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpaqueHandle {
    pub handle_id: String,
    pub handle_digest: WireDigest,
}

impl OpaqueHandle {
    /// Derive a deterministic opaque handle keyed by sealer-private salt so enumerable
    /// worlds never expose an unsalted content digest (`INV-SEAL-1`).
    pub fn derive(
        sealer_salt: &[u8; 32],
        run_id: &SimRunId,
        world_id: &SimWorldId,
        slot_label: &str,
    ) -> Result<Self, SealerError> {
        if slot_label.is_empty()
            || slot_label.len() > 128
            || slot_label
                .chars()
                .any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(SealerError::witness_unavailable(
                "invalid opaque handle slot label",
            ));
        }
        let mut hasher = blake3::Hasher::new_keyed(sealer_salt);
        hasher.update(OPAQUE_HANDLE_DOMAIN.as_bytes());
        hasher.update(&[0]);
        hasher.update(run_id.as_str().as_bytes());
        hasher.update(&[0]);
        hasher.update(world_id.as_str().as_bytes());
        hasher.update(&[0]);
        hasher.update(slot_label.as_bytes());
        let hex = hasher.finalize().to_hex().to_string();
        let digest = WireDigest::parse_hex(&hex).map_err(|_| {
            SealerError::witness_unavailable("failed to format opaque handle digest")
        })?;
        let handle_id = format!("opaque:{}:{}", slot_label, &hex[..16]);
        Ok(Self {
            handle_id,
            handle_digest: digest,
        })
    }
}

/// Sealer-private 32-byte secret seed material.
///
/// `Debug` is explicitly redacted so panic/diagnostic formatting can never leak seed bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct SeedMaterial([u8; 32]);

impl SeedMaterial {
    /// Construct seed material from 32 secret bytes (caller is inside sealer custody).
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Deterministically derive a child seed for a specific `(run, world, stream_label)`
    /// inside sealer custody without exposing the root seed.
    pub fn derive_world_seed(
        &self,
        run_id: &SimRunId,
        world_id: &SimWorldId,
        stream_label: &str,
    ) -> Self {
        let mut hasher = blake3::Hasher::new_keyed(&self.0);
        hasher.update(WORLD_SEED_DERIVE_DOMAIN.as_bytes());
        hasher.update(&[0]);
        hasher.update(run_id.as_str().as_bytes());
        hasher.update(&[0]);
        hasher.update(world_id.as_str().as_bytes());
        hasher.update(&[0]);
        hasher.update(stream_label.as_bytes());
        let out = hasher.finalize();
        Self(*out.as_bytes())
    }

    /// Borrow raw bytes strictly inside sealer custody.
    pub(crate) fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Lowercase hex representation used only when scanning for accidental leakage
    /// in negative controls and security scans.
    pub fn secret_hex_for_leak_scan(&self) -> String {
        encode_hex(&self.0)
    }
}

impl fmt::Debug for SeedMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeedMaterial([REDACTED])")
    }
}

/// Persisted private seed record stored only inside the sealer's `0700` CAS directory.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SealedSeedPayload {
    schema: String,
    run_id: SimRunId,
    world_id: SimWorldId,
    opaque_handle: OpaqueHandle,
    seed_hex: String,
}

impl fmt::Debug for SealedSeedPayload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SealedSeedPayload")
            .field("schema", &self.schema)
            .field("run_id", &self.run_id)
            .field("world_id", &self.world_id)
            .field("opaque_handle", &self.opaque_handle)
            .field("seed_hex", &"[REDACTED]")
            .finish()
    }
}

/// Sealer-private storage directory enforcing `0700` directory mode and `0600` file modes
/// on Unix, backed by BD-008's `CasStore` for immutable content-addressed sealed blobs.
#[derive(Clone, Debug)]
pub struct SealedVault {
    sealed_root: PathBuf,
    cas_root: PathBuf,
    cas: CasStore,
}

impl SealedVault {
    /// Initialize or open the sealer's private vault strictly inside `sealed_root`.
    ///
    /// Creates `sealed_root` (if absent) and verifies strict `0700` permissions on Unix
    /// before opening the private `cas/` subdirectory. Refuses group/world-accessible
    /// directories fail-closed with `FQUARRY-REF-605` (exit 8).
    pub fn open(sealed_root: impl AsRef<Path>) -> Result<Self, SealerError> {
        let root = sealed_root.as_ref().to_path_buf();
        ensure_private_dir(&root)?;
        let cas_root = root.join("cas");
        ensure_private_dir(&cas_root)?;
        let cas = CasStore::open(&cas_root, StoreLimits::default())
            .map_err(|e| SealerError::io(format!("failed to open sealer private CAS: {e}")))?;
        harden_tree_modes(&cas_root)?;
        Ok(Self {
            sealed_root: root,
            cas_root,
            cas,
        })
    }

    /// Open an already initialized sealer vault without creating directories.
    pub fn open_existing(sealed_root: impl AsRef<Path>) -> Result<Self, SealerError> {
        let root = sealed_root.as_ref().to_path_buf();
        verify_private_dir_mode(&root)?;
        let cas_root = root.join("cas");
        verify_private_dir_mode(&cas_root)?;
        let cas = CasStore::open_existing(&cas_root, StoreLimits::default()).map_err(|e| {
            SealerError::witness_unavailable(format!("sealer private CAS unavailable: {e}"))
        })?;
        Ok(Self {
            sealed_root: root,
            cas_root,
            cas,
        })
    }

    pub fn sealed_root(&self) -> &Path {
        &self.sealed_root
    }

    pub fn cas_root(&self) -> &Path {
        &self.cas_root
    }

    /// Persist a secret world seed inside the sealer-private CAS and return its
    /// `(ExchangeRef, OpaqueHandle)`. Enforces `0600` file mode on every written object.
    pub fn store_world_seed(
        &self,
        cut: &EvidenceCutId,
        run_id: &SimRunId,
        world_id: &SimWorldId,
        seed: &SeedMaterial,
        handle_salt: &[u8; 32],
    ) -> Result<(ExchangeRef, OpaqueHandle), SealerError> {
        verify_private_dir_mode(&self.sealed_root)?;
        let opaque_handle = OpaqueHandle::derive(handle_salt, run_id, world_id, "world_seed")?;
        let payload = SealedSeedPayload {
            schema: "fquarry.sealer.seed.v1".to_owned(),
            run_id: run_id.clone(),
            world_id: world_id.clone(),
            opaque_handle: opaque_handle.clone(),
            seed_hex: encode_hex(seed.as_bytes()),
        };
        let bytes = to_jcs_bytes(&payload, SEALER_BUDGET).map_err(|e| {
            SealerError::witness_unavailable(format!("seed canonicalization failed: {e}"))
        })?;
        let expectation = ExchangeExpectation::new(
            SEALED_CAS_PURPOSE,
            cut,
            ExpectedParent::Genesis,
            "fquarry-sealer",
            SEALED_CAS_ACCESS,
            BodyEncoding::CanonicalJson,
        )
        .map_err(|e| SealerError::witness_unavailable(format!("CAS expectation invalid: {e}")))?;
        let manifest = expectation
            .manifest_for(&bytes)
            .map_err(|e| SealerError::witness_unavailable(format!("CAS manifest failed: {e}")))?;
        let exchange_ref = self
            .cas
            .put_exchange(&bytes, &manifest, &expectation)
            .map_err(|e| SealerError::io(format!("failed to persist sealed seed in CAS: {e}")))?;
        harden_tree_modes(&self.cas_root)?;
        Ok((exchange_ref, opaque_handle))
    }

    /// Load a secret world seed from the sealer-private CAS after re-verifying directory
    /// permissions, manifest context, and content digest.
    pub fn load_world_seed(
        &self,
        cut: &EvidenceCutId,
        exchange_ref: &ExchangeRef,
    ) -> Result<(SeedMaterial, OpaqueHandle), SealerError> {
        verify_private_dir_mode(&self.sealed_root)?;
        let expectation = ExchangeExpectation::new(
            SEALED_CAS_PURPOSE,
            cut,
            ExpectedParent::Genesis,
            "fquarry-sealer",
            SEALED_CAS_ACCESS,
            BodyEncoding::CanonicalJson,
        )
        .map_err(|e| SealerError::witness_unavailable(format!("CAS expectation invalid: {e}")))?;
        let loaded = self
            .cas
            .get_exchange(exchange_ref, &expectation)
            .map_err(|e| {
                SealerError::witness_unavailable(format!("sealed seed CAS read failed: {e}"))
            })?;
        let (payload, _): (SealedSeedPayload, _) = from_strict_json(&loaded.body, SEALER_BUDGET)
            .map_err(|_| SealerError::witness_unavailable("corrupt sealed seed record"))?;
        let raw = crate::decode_fixed_hex::<32>(&payload.seed_hex)?;
        Ok((SeedMaterial::from_bytes(raw), payload.opaque_handle))
    }

    /// Persist arbitrary sealer-private canonical JSON inside the sealed CAS.
    pub fn store_sealed_json(
        &self,
        cut: &EvidenceCutId,
        purpose: &str,
        body_jcs: &[u8],
    ) -> Result<ExchangeRef, SealerError> {
        verify_private_dir_mode(&self.sealed_root)?;
        let expectation = ExchangeExpectation::new(
            purpose,
            cut,
            ExpectedParent::Genesis,
            "fquarry-sealer",
            SEALED_CAS_ACCESS,
            BodyEncoding::CanonicalJson,
        )
        .map_err(|e| SealerError::witness_unavailable(format!("CAS expectation invalid: {e}")))?;
        let manifest = expectation
            .manifest_for(body_jcs)
            .map_err(|e| SealerError::witness_unavailable(format!("CAS manifest failed: {e}")))?;
        let reference = self
            .cas
            .put_exchange(body_jcs, &manifest, &expectation)
            .map_err(|e| SealerError::io(format!("failed to persist sealed object in CAS: {e}")))?;
        harden_tree_modes(&self.cas_root)?;
        Ok(reference)
    }

    /// Read a sealer-private canonical JSON blob back from CAS with full context re-verification.
    pub fn load_sealed_json(
        &self,
        cut: &EvidenceCutId,
        purpose: &str,
        reference: &ExchangeRef,
    ) -> Result<Vec<u8>, SealerError> {
        verify_private_dir_mode(&self.sealed_root)?;
        let expectation = ExchangeExpectation::new(
            purpose,
            cut,
            ExpectedParent::Genesis,
            "fquarry-sealer",
            SEALED_CAS_ACCESS,
            BodyEncoding::CanonicalJson,
        )
        .map_err(|e| SealerError::witness_unavailable(format!("CAS expectation invalid: {e}")))?;
        let loaded = self
            .cas
            .get_exchange(reference, &expectation)
            .map_err(|e| {
                SealerError::witness_unavailable(format!("sealed object read failed: {e}"))
            })?;
        Ok(loaded.body)
    }

    /// Write a private file strictly inside `sealed_root` with `0600` mode on Unix,
    /// rejecting any path escape (`..` or symlink traversal outside `sealed_root`).
    pub fn write_private_file(&self, rel_name: &str, bytes: &[u8]) -> Result<PathBuf, SealerError> {
        if rel_name.is_empty()
            || rel_name.contains('/')
            || rel_name.contains('\\')
            || rel_name == "."
            || rel_name == ".."
        {
            return Err(SealerError::sealed_truth_denied(
                "invalid_sealed_path",
                "sealed object filename must be a flat leaf name inside the sealed directory",
            ));
        }
        verify_private_dir_mode(&self.sealed_root)?;
        let target = self.sealed_root.join(rel_name);
        if target.exists()
            && fs::symlink_metadata(&target)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
        {
            return Err(SealerError::sealed_truth_denied(
                "symlink_refused",
                "sealed object target must not be a symlink",
            ));
        }
        let mut opts = OpenOptions::new();
        opts.create(true).write(true).truncate(true);
        #[cfg(unix)]
        opts.mode(0o600);
        let mut file = opts
            .open(&target)
            .map_err(|e| SealerError::io(format!("failed to create sealed file: {e}")))?;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| SealerError::io(format!("failed to write/sync sealed file: {e}")))?;
        #[cfg(unix)]
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600))
            .map_err(|e| SealerError::io(format!("failed to set 0600 mode on sealed file: {e}")))?;
        Ok(target)
    }
}

/// Derive a deterministic per-vault handle salt from the sealer root seed so handles
/// never leak raw world seeds or unsalted content hashes.
pub fn derive_handle_salt(root_seed: &SeedMaterial) -> [u8; 32] {
    let digest = domain_digest("fquarry.sealer.handle-salt.v1", root_seed.as_bytes());
    crate::decode_fixed_hex::<32>(digest.as_str()).expect("WireDigest is always 64 hex chars")
}

/// Ensure directory exists with strict `0700` permissions on Unix.
pub fn ensure_private_dir(path: &Path) -> Result<(), SealerError> {
    if !path.exists() {
        fs::create_dir_all(path)
            .map_err(|e| SealerError::io(format!("failed to create sealed directory: {e}")))?;
        #[cfg(unix)]
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
            .map_err(|e| SealerError::io(format!("failed to set 0700 on sealed directory: {e}")))?;
    }
    verify_private_dir_mode(path)
}

/// Verify directory exists, is not a symlink, and has zero group/world permission bits (`0700`).
pub fn verify_private_dir_mode(path: &Path) -> Result<(), SealerError> {
    let meta = fs::symlink_metadata(path).map_err(|_| {
        SealerError::witness_unavailable("sealed directory does not exist or cannot be inspected")
    })?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(SealerError::witness_unavailable(
            "sealed directory path must be a real directory, never a symlink",
        ));
    }
    #[cfg(unix)]
    {
        let mode = meta.permissions().mode() & 0o7777;
        if mode != 0o700 {
            return Err(SealerError::witness_unavailable(format!(
                "sealed directory mode must be exactly 0700, observed {mode:#05o}"
            )));
        }
    }
    Ok(())
}

/// Harden all subdirectories (`0700`) and files (`0600`) inside a sealer-private tree on Unix.
pub fn harden_tree_modes(root: &Path) -> Result<(), SealerError> {
    #[cfg(unix)]
    {
        let meta = fs::symlink_metadata(root)
            .map_err(|e| SealerError::io(format!("cannot inspect sealed tree node: {e}")))?;
        if meta.file_type().is_symlink() {
            return Err(SealerError::witness_unavailable(
                "symlink detected inside sealed custody tree",
            ));
        }
        if meta.is_dir() {
            fs::set_permissions(root, fs::Permissions::from_mode(0o700))
                .map_err(|e| SealerError::io(format!("failed to chmod sealed dir 0700: {e}")))?;
            for entry in fs::read_dir(root)
                .map_err(|e| SealerError::io(format!("failed to walk sealed dir: {e}")))?
            {
                let entry = entry.map_err(|e| {
                    SealerError::io(format!("failed reading sealed dir entry: {e}"))
                })?;
                harden_tree_modes(&entry.path())?;
            }
        } else if meta.is_file() {
            fs::set_permissions(root, fs::Permissions::from_mode(0o600))
                .map_err(|e| SealerError::io(format!("failed to chmod sealed file 0600: {e}")))?;
        }
    }
    #[cfg(not(unix))]
    let _ = root;
    Ok(())
}
