//! Local immutable-file mechanics. No mutable head, authority fence or effect index.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};

use fquarry_wire::WireDigest;

use crate::CasError;
use crate::fault::{BoundaryFaultHook, InstallBoundaries};

static STAGE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Take the exclusive lock on a store's permanent lock file and check that it excludes anyone.
///
/// Some mounts grant the same exclusive lock twice; NFS on macOS does (seen 2026-12-22). Two
/// writers would then replace each other's head, so a store on such a mount takes no writer.
pub(crate) fn lock_exclusive(file: &File, path: &Path) -> io::Result<()> {
    file.lock()?;
    require_exclusion(File::open(path)?.try_lock_shared())
}

fn require_exclusion(second_lock: Result<(), TryLockError>) -> io::Result<()> {
    match second_lock {
        Err(TryLockError::WouldBlock) => Ok(()),
        Err(TryLockError::Error(error)) => Err(error),
        Ok(()) => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "this file system grants an exclusive lock twice; move the store to a local disk",
        )),
    }
}

/// What the object folder holds, by name (BD-059).
#[derive(Debug, Default)]
pub(crate) struct Listing {
    pub(crate) objects: BTreeMap<WireDigest, u64>,
    /// What interrupted puts have left behind.
    pub(crate) staged: Vec<PathBuf>,
    /// How many names this store never writes. They are left alone.
    pub(crate) foreign: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct LocalFs {
    root: PathBuf,
}

impl LocalFs {
    /// Inspect an existing store without creating or syncing any namespace.
    pub(crate) fn open_existing(root: &Path) -> Result<Self, CasError> {
        check_directory(root)?;
        let root =
            fs::canonicalize(root).map_err(|e| CasError::io("resolve store directory", e))?;
        for name in ["objects", "exchanges"] {
            check_directory(&root.join(name))?;
        }
        Ok(Self { root })
    }

    pub(crate) fn open(root: &Path) -> Result<Self, CasError> {
        make_directory(root)?;
        let root =
            fs::canonicalize(root).map_err(|e| CasError::io("resolve store directory", e))?;
        for name in ["objects", "exchanges"] {
            let path = root.join(name);
            make_directory(&path)?;
            sync_directory(&path)?;
        }
        sync_directory(&root)?;
        if let Some(parent) = root.parent() {
            sync_directory(parent)?;
        }
        Ok(Self { root })
    }

    pub(crate) fn has_manifest(&self, digest: &WireDigest) -> Result<bool, CasError> {
        let path = self.namespace("exchanges")?.join(digest.as_str());
        match fs::symlink_metadata(path) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(CasError::io("inspect exchange manifest", error)),
        }
    }

    pub(crate) fn has_body(&self, digest: &WireDigest) -> Result<bool, CasError> {
        let path = self.namespace("objects")?.join(digest.as_str());
        match fs::symlink_metadata(path) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(CasError::io("inspect journal object", error)),
        }
    }

    pub(crate) fn read_body(&self, digest: &WireDigest, limit: usize) -> Result<Vec<u8>, CasError> {
        self.read("objects", digest, limit)
    }

    pub(crate) fn read_manifest(
        &self,
        digest: &WireDigest,
        limit: usize,
    ) -> Result<Vec<u8>, CasError> {
        self.read("exchanges", digest, limit)
    }

    pub(crate) fn publish_body(
        &self,
        digest: &WireDigest,
        bytes: &[u8],
        limit: usize,
    ) -> Result<(), CasError> {
        self.publish("objects", digest, bytes, limit, None, None)
    }

    pub(crate) fn publish_body_with_fault(
        &self,
        digest: &WireDigest,
        bytes: &[u8],
        limit: usize,
        boundaries: InstallBoundaries,
        fault: Option<&BoundaryFaultHook>,
    ) -> Result<(), CasError> {
        self.publish("objects", digest, bytes, limit, Some(boundaries), fault)
    }

    pub(crate) fn publish_manifest(
        &self,
        digest: &WireDigest,
        bytes: &[u8],
        limit: usize,
    ) -> Result<(), CasError> {
        self.publish("exchanges", digest, bytes, limit, None, None)
    }

    pub(crate) fn holds_manifests(&self) -> Result<bool, CasError> {
        let mut entries = fs::read_dir(self.namespace("exchanges")?)
            .map_err(|e| CasError::io("list exchange manifests", e))?;
        Ok(entries.next().is_some())
    }

    pub(crate) fn list_bodies(&self) -> Result<Listing, CasError> {
        let entries = fs::read_dir(self.namespace("objects")?)
            .map_err(|e| CasError::io("list stored objects", e))?;
        let mut found = Listing::default();
        for entry in entries {
            let entry = entry.map_err(|e| CasError::io("list stored objects", e))?;
            let name = entry.file_name();
            let name = name.to_str().unwrap_or_default();
            let object = WireDigest::parse_hex(name).ok();
            if object.is_none() && !(name.starts_with('.') && name.ends_with(".part")) {
                found.foreign += 1;
                continue;
            }
            // This is the metadata of the name itself: a link is not followed.
            let metadata = entry
                .metadata()
                .map_err(|e| CasError::io("inspect stored object", e))?;
            if !metadata.is_file() {
                return Err(CasError::Integrity("storage entry is not a regular file"));
            }
            match object {
                Some(digest) => {
                    found.objects.insert(digest, metadata.len());
                }
                None => found.staged.push(entry.path()),
            }
        }
        Ok(found)
    }

    /// Remove listed names and make that durable. Nothing may refer to them, and the caller must keep
    /// every writer of this store out from before the listing until this returns.
    pub(crate) fn remove_bodies(&self, listed: &Listing) -> Result<(), CasError> {
        let directory = self.namespace("objects")?;
        let objects = listed
            .objects
            .keys()
            .map(|own| directory.join(own.as_str()));
        for path in objects.chain(listed.staged.iter().cloned()) {
            fs::remove_file(path).map_err(|e| CasError::io("remove stored object", e))?;
        }
        sync_directory(&directory)
    }

    fn namespace(&self, name: &str) -> Result<PathBuf, CasError> {
        check_directory(&self.root)?;
        let path = self.root.join(name);
        check_directory(&path)?;
        Ok(path)
    }

    fn read(
        &self,
        namespace: &str,
        digest: &WireDigest,
        limit: usize,
    ) -> Result<Vec<u8>, CasError> {
        let path = self.namespace(namespace)?.join(digest.as_str());
        Ok(read_bounded(&path, limit)?.1)
    }

    fn publish(
        &self,
        namespace: &str,
        digest: &WireDigest,
        bytes: &[u8],
        limit: usize,
        boundaries: Option<InstallBoundaries>,
        fault: Option<&BoundaryFaultHook>,
    ) -> Result<(), CasError> {
        if bytes.len() > limit {
            return Err(CasError::BudgetExceeded("object exceeds its byte budget"));
        }
        let directory = self.namespace(namespace)?;
        let destination = directory.join(digest.as_str());
        match fs::symlink_metadata(&destination) {
            Ok(_) => {
                verify_and_sync(&destination, bytes, limit)?;
                return sync_namespace(&directory, boundaries, fault);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(CasError::io("inspect immutable destination", error)),
        }

        let (mut stage, mut file) = create_stage(&directory, digest)?;
        if let (Some(hook), Some([write_boundary, ..])) = (fault, boundaries) {
            if let Err(err) =
                hook.write_staged_bytes(write_boundary, &mut file, bytes, "write staged artifact")
            {
                if hook.simulates_process_crash() {
                    stage.keep_on_drop = true;
                }
                return Err(err);
            }
        } else {
            file.write_all(bytes)
                .map_err(|e| CasError::io("write staged artifact", e))?;
        }
        if let (Some(hook), Some([_, sync_boundary, ..])) = (fault, boundaries)
            && let Some(err) = hook.inject_error(sync_boundary, "sync staged artifact")
        {
            if hook.simulates_process_crash() {
                stage.keep_on_drop = true;
            }
            return Err(err);
        }
        file.sync_all()
            .map_err(|e| CasError::io("sync staged artifact", e))?;
        drop(file);

        if let (Some(hook), Some([_, _, install, _])) = (fault, boundaries)
            && let Some(err) = hook.inject_error(install, "promote immutable artifact")
        {
            if hook.simulates_process_crash() {
                stage.keep_on_drop = true;
            }
            return Err(err);
        }
        // A hard link atomically installs the final name without replacing any
        // existing object. Both names are in one directory on the same filesystem.
        match fs::hard_link(&stage.path, &destination) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(CasError::io("promote immutable artifact", error)),
        }
        // The competing writer's object, or a prior interrupted put, must contain
        // the exact expected bytes. Never overwrite or repair a corrupt object.
        verify_and_sync(&destination, bytes, limit)?;
        drop(stage);
        sync_namespace(&directory, boundaries, fault)
    }
}

/// Make an installed name durable: the last boundary of a publication.
fn sync_namespace(
    directory: &Path,
    boundaries: Option<InstallBoundaries>,
    fault: Option<&BoundaryFaultHook>,
) -> Result<(), CasError> {
    if let (Some(hook), Some([_, _, _, dir_sync])) = (fault, boundaries)
        && let Some(err) = hook.inject_error(dir_sync, "sync storage namespace")
    {
        return Err(err);
    }
    sync_directory(directory)
}

/// Only an owned staging filename is cleaned up; final names are never removed.
struct StagedFile {
    path: PathBuf,
    keep_on_drop: bool,
}

impl Drop for StagedFile {
    fn drop(&mut self) {
        if self.keep_on_drop {
            return;
        }
        // Cleanup is best effort. A crash or cleanup failure may leave a staging
        // name, which readers ignore; it is never treated as a published artifact.
        let _ = fs::remove_file(&self.path);
    }
}

fn create_stage(directory: &Path, digest: &WireDigest) -> Result<(StagedFile, File), CasError> {
    for _ in 0..128 {
        let sequence = STAGE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(
            ".{}.{}.{}.part",
            digest.as_str(),
            std::process::id(),
            sequence
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        match options.open(&path) {
            Ok(file) => {
                return Ok((
                    StagedFile {
                        path,
                        keep_on_drop: false,
                    },
                    file,
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(CasError::io("create staged artifact", error)),
        }
    }
    Err(CasError::InvalidConfiguration(
        "staging filename attempts exhausted",
    ))
}

fn verify_and_sync(path: &Path, expected: &[u8], limit: usize) -> Result<(), CasError> {
    let (file, actual) = read_bounded(path, limit)?;
    if actual != expected {
        return Err(CasError::Integrity(
            "existing immutable artifact differs from expected bytes",
        ));
    }
    file.sync_all()
        .map_err(|e| CasError::io("sync immutable artifact", e))
}

fn read_bounded(path: &Path, limit: usize) -> Result<(File, Vec<u8>), CasError> {
    let metadata = fs::symlink_metadata(path).map_err(read_error)?;
    if !metadata.file_type().is_file() {
        return Err(CasError::Integrity("storage entry is not a regular file"));
    }
    let mut file = File::open(path).map_err(read_error)?;
    let metadata = file
        .metadata()
        .map_err(|e| CasError::io("inspect open artifact", e))?;
    if !metadata.is_file() {
        return Err(CasError::Integrity(
            "open storage entry is not a regular file",
        ));
    }
    let limit_u64 = u64::try_from(limit)
        .ok()
        .and_then(|value| value.checked_add(1))
        .ok_or(CasError::InvalidConfiguration(
            "read budget cannot be represented",
        ))?;
    if metadata.len() >= limit_u64 {
        return Err(CasError::BudgetExceeded(
            "stored artifact exceeds its byte budget",
        ));
    }
    // The size check precedes allocation. take also bounds a file that grows after
    // metadata was read; a hostile writer still lies outside the custody profile.
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    Read::by_ref(&mut file)
        .take(limit_u64)
        .read_to_end(&mut bytes)
        .map_err(|e| CasError::io("read immutable artifact", e))?;
    if bytes.len() > limit {
        return Err(CasError::BudgetExceeded(
            "stored artifact grew beyond its byte budget",
        ));
    }
    Ok((file, bytes))
}

fn read_error(error: io::Error) -> CasError {
    if error.kind() == io::ErrorKind::NotFound {
        CasError::Integrity("referenced immutable artifact is missing")
    } else {
        CasError::io("read immutable artifact", error)
    }
}

fn make_directory(path: &Path) -> Result<(), CasError> {
    match fs::symlink_metadata(path) {
        Ok(_) => return check_directory(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(CasError::io("inspect storage directory", error)),
    }
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    match builder.create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => check_directory(path),
        Err(error) => Err(CasError::io("create storage directory", error)),
    }
}

fn check_directory(path: &Path) -> Result<(), CasError> {
    let metadata =
        fs::symlink_metadata(path).map_err(|e| CasError::io("inspect storage directory", e))?;
    if !metadata.file_type().is_dir() {
        return Err(CasError::Integrity("storage namespace is not a directory"));
    }
    Ok(())
}

fn sync_directory(path: &Path) -> Result<(), CasError> {
    check_directory(path)?;
    File::open(path)
        .and_then(|file| file.sync_all())
        .map_err(|e| CasError::io("sync storage namespace", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lock_that_two_holders_can_take_is_refused() {
        let err = require_exclusion(Ok(())).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::Unsupported);
        let err = require_exclusion(Err(TryLockError::Error(io::ErrorKind::Other.into())));
        assert_eq!(err.unwrap_err().kind(), io::ErrorKind::Other);
        require_exclusion(Err(TryLockError::WouldBlock)).unwrap();
    }

    #[test]
    fn a_local_disk_gives_a_real_exclusive_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("LOCK");
        let holder = File::create(&path).unwrap();
        lock_exclusive(&holder, &path).unwrap();
        let second = File::open(&path).unwrap();
        assert!(matches!(
            second.try_lock_shared(),
            Err(TryLockError::WouldBlock)
        ));
        drop(holder);
        second.try_lock_shared().unwrap();
    }
}
