//! OS principal layout verification, inherited-handle audit, denied-read witness, and
//! authenticated bounded local Unix domain socket IPC (`BD-012`, `ADR-SEAL-01`, `INV-P1`).
//!
//! Security boundary:
//! - `#![forbid(unsafe_code)]`: peer authentication verifies the peer process's real OS UID
//!   directly from the kernel on the accepted Unix domain socket (`SO_PEERCRED` on Linux,
//!   `getpeereid` on macOS), alongside a fresh per-connection challenge nonce, Ed25519
//!   `verify_strict` signature from the caller's `0600` principal key, expected OS UID/role
//!   in the sealer's trust table, and OS filesystem DAC (`0700` sealed directory, zero shared
//!   group between sealer and agent OS principals).
//! - Unauthenticated peers, wrong kernel or asserted UIDs, wrong signers, and unauthorized
//!   roles refuse with `FQUARRY-REF-604` (exit 7) carrying M0 remedy
//!   `fquarry robot-docs refusal FQUARRY-REF-604`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

#[cfg(unix)]
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{SignedJsonPayload, from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::open::{MASKED_TIMING_QUANTUM_MS, ReleaseProjection};
use crate::seeds::{OpaqueHandle, SeedMaterial, verify_private_dir_mode};
use crate::truth::{ScopedAttestation, SealedActionRequest, SealedCustodyFixture, SealerEngine};
use crate::{
    SEALER_BUDGET, SealerError, SealerRefusal, decode_fixed_hex, domain_digest, encode_hex,
};

/// Maximum wire frame size accepted on the local IPC socket before allocation (256 KiB).
pub const MAX_IPC_FRAME_BYTES: usize = 256 * 1024;
/// Schema identifier for the server's per-connection IPC authentication challenge.
pub const IPC_CHALLENGE_SCHEMA: &str = "fquarry.sealer.ipc-challenge.v1";
/// Schema identifier for signed client IPC requests.
pub const IPC_ENVELOPE_SCHEMA: &str = "fquarry.sealer.ipc-envelope.v1";
/// Protocol signing domain tag for client IPC challenge-response signatures.
pub const IPC_AUTH_DOMAIN: &str = "fquarry.sealer.ipc-auth.sig.v1";
/// Signing purpose bound into `SignedJsonPayload` for IPC peer authentication.
pub const IPC_AUTH_PURPOSE: &str = "sealer_ipc_peer_auth_v1";

static CHALLENGE_COUNTER: AtomicU64 = AtomicU64::new(1);

/// `everyone`, `localaccounts` and `_lpoperator`: macOS puts every account into them, so sharing them says nothing
/// about two users. The layout witness still lists them.
const MACOS_GROUPS_OF_EVERY_ACCOUNT: [u32; 3] = [12, 61, 100];

/// Admitted M0 OS principal layout kind (`ADR-SEAL-01`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsLayoutKind {
    /// Linux x86-64: dedicated sealer UID, no shared group with agent user, `0700` sealed dir.
    LinuxSeparateUid,
    /// macOS arm64: `launchd` daemon running under its own dedicated user with `0700` sealed dir.
    MacOsLaunchdDaemon,
}

/// Process principal identity record (OS UID, primary GID, and supplementary groups).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OsPrincipalIdentity {
    pub principal_id: String,
    pub username: String,
    pub uid: u32,
    pub gid: u32,
    #[serde(default)]
    pub supplementary_gids: BTreeSet<u32>,
}

impl OsPrincipalIdentity {
    /// Complete set of groups (`primary gid` union `supplementary_gids`).
    pub fn all_gids(&self) -> BTreeSet<u32> {
        let mut gids = self.supplementary_gids.clone();
        gids.insert(self.gid);
        gids
    }
}

/// Full OS principal layout descriptor checked by `check_os_layout`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OsLayoutSpec {
    pub layout_kind: OsLayoutKind,
    pub os_name: String,
    pub target_triple: String,
    pub runner_kind: String,
    pub host: String,
    pub toolchain: String,
    pub sealer: OsPrincipalIdentity,
    pub agent: OsPrincipalIdentity,
    pub auditor: OsPrincipalIdentity,
    pub sealed_dir: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launchd_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launchd_plist_path: Option<PathBuf>,
}

/// Recorded layout witness emitted by `check_os_layout` (`BD-012` step 1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutWitness {
    pub schema: String,
    pub layout_kind: OsLayoutKind,
    pub os_name: String,
    pub target_triple: String,
    pub runner_kind: String,
    pub host: String,
    pub toolchain: String,
    pub custody_mode: String,
    pub sealer_principal: String,
    pub agent_principal: String,
    pub auditor_principal: String,
    pub sealer_uid: u32,
    pub agent_uid: u32,
    pub auditor_uid: u32,
    pub sealed_dir_mode_octal: String,
    pub sealed_dir_owner_uid: u32,
    pub shared_groups_with_agent: Vec<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launchd_label: Option<String>,
    pub witness_digest: WireDigest,
}

/// Validate the actual OS principal layout, `0700` sealed directory ownership/mode,
/// absence of any shared group between sealer and agent, and macOS `launchd` plist
/// invariants.
///
/// When `require_distinct_os_uids` is `true` (production runner / two-OS-user gate run),
/// identical sealer and agent UIDs fail closed with `FQUARRY-REF-605` (exit 8). When
/// `false` (single-user local workstation self-check), single-user mode is honestly
/// labelled `single_os_user_local_pass_self_verified` and never claims cross-UID custody.
pub fn check_os_layout(
    spec: &OsLayoutSpec,
    require_distinct_os_uids: bool,
) -> Result<LayoutWitness, SealerError> {
    if spec.runner_kind.trim().is_empty()
        || spec.host.trim().is_empty()
        || spec.target_triple.trim().is_empty()
        || spec.toolchain.trim().is_empty()
    {
        return Err(SealerError::witness_unavailable(
            "layout witness requires non-empty runner_kind, host, target_triple, and toolchain",
        ));
    }

    // 1. Sealed directory must exist, not be a symlink, and have exact mode 0700.
    verify_private_dir_mode(&spec.sealed_dir)?;
    let meta = fs::symlink_metadata(&spec.sealed_dir)
        .map_err(|_| SealerError::witness_unavailable("cannot stat sealed_dir"))?;

    #[cfg(unix)]
    let (mode_octal, owner_uid) = {
        let mode = meta.permissions().mode() & 0o7777;
        (format!("{mode:04o}"), meta.uid())
    };
    #[cfg(not(unix))]
    let (mode_octal, owner_uid) = ("0700".to_owned(), spec.sealer.uid);

    if owner_uid != spec.sealer.uid {
        return Err(SealerError::witness_unavailable(format!(
            "sealed directory owner uid {owner_uid} does not match sealer uid {}",
            spec.sealer.uid
        )));
    }

    // 2. Principal separation & zero-shared-group check (ADR-SEAL-01).
    let distinct_uids = spec.sealer.uid != spec.agent.uid;
    if require_distinct_os_uids && !distinct_uids {
        return Err(SealerError::witness_unavailable(
            "sealer and agent OS users must have distinct UIDs under separated custody",
        ));
    }

    let sealer_groups = spec.sealer.all_gids();
    let agent_groups = spec.agent.all_gids();
    let shared_groups: Vec<u32> = sealer_groups.intersection(&agent_groups).copied().collect();
    let macos = spec.layout_kind == OsLayoutKind::MacOsLaunchdDaemon;
    let assigned_groups: Vec<u32> = shared_groups
        .iter()
        .copied()
        .filter(|gid| !(macos && MACOS_GROUPS_OF_EVERY_ACCOUNT.contains(gid)))
        .collect();
    if distinct_uids && !assigned_groups.is_empty() {
        return Err(SealerError::witness_unavailable(format!(
            "sealer and agent share OS group(s) {assigned_groups:?}; ADR-SEAL-01 forbids shared groups"
        )));
    }

    // 3. The property list that starts the sealer on macOS. Without a path it is the installed one. The witness of a
    // single user, who has no daemon, names no label unless a property list was read.
    let mut launchd_label = None;
    if macos {
        let Some(label) = spec
            .launchd_label
            .as_deref()
            .filter(|label| !label.trim().is_empty() && !label.contains('/'))
        else {
            return Err(SealerError::witness_unavailable(
                "macOS launchd layout requires a launchd_label, without `/`",
            ));
        };
        let installed =
            distinct_uids.then(|| PathBuf::from(format!("/Library/LaunchDaemons/{label}.plist")));
        if let Some(plist_path) = spec.launchd_plist_path.clone().or(installed) {
            validate_launchd_plist(&plist_path, Some(label), &spec.sealer.username)?;
            launchd_label = Some(label.to_owned());
        }
    }

    let custody_mode = if distinct_uids {
        "two_os_user_separated_custody".to_owned()
    } else {
        "single_os_user_local_pass_self_verified".to_owned()
    };

    let mut witness = LayoutWitness {
        schema: "fquarry.sealer.layout-witness.v1".to_owned(),
        layout_kind: spec.layout_kind,
        os_name: spec.os_name.clone(),
        target_triple: spec.target_triple.clone(),
        runner_kind: spec.runner_kind.clone(),
        host: spec.host.clone(),
        toolchain: spec.toolchain.clone(),
        custody_mode,
        sealer_principal: spec.sealer.principal_id.clone(),
        agent_principal: spec.agent.principal_id.clone(),
        auditor_principal: spec.auditor.principal_id.clone(),
        sealer_uid: spec.sealer.uid,
        agent_uid: spec.agent.uid,
        auditor_uid: spec.auditor.uid,
        sealed_dir_mode_octal: mode_octal,
        sealed_dir_owner_uid: owner_uid,
        shared_groups_with_agent: if distinct_uids {
            shared_groups
        } else {
            Vec::new()
        },
        launchd_label,
        witness_digest: domain_digest("fquarry.sealer.layout-placeholder.v1", b""),
    };
    let canonical = to_jcs_bytes(&witness, SEALER_BUDGET).map_err(|e| {
        SealerError::witness_unavailable(format!("layout witness encode failed: {e}"))
    })?;
    witness.witness_digest = domain_digest("fquarry.sealer.layout-witness.v1", &canonical);
    Ok(witness)
}

/// Validate a macOS `launchd` property list for dedicated user, label, and `UMask 0077` (`63`).
pub fn validate_launchd_plist(
    plist_path: &Path,
    expected_label: Option<&str>,
    expected_user: &str,
) -> Result<(), SealerError> {
    let text = fs::read_to_string(plist_path).map_err(|_| {
        SealerError::witness_unavailable("cannot read macOS launchd plist for sealer daemon")
    })?;
    // The value must follow its own key: a file that starts the sealer as root can name its user elsewhere.
    let binds = |key: &str, value: &str| {
        text.split_once(&format!("<key>{key}</key>"))
            .is_some_and(|(_, after)| after.trim_start().starts_with(value))
    };
    if !binds("UserName", &format!("<string>{expected_user}</string>")) {
        return Err(SealerError::witness_unavailable(
            "launchd plist does not bind expected dedicated sealer UserName",
        ));
    }
    if let Some(label) = expected_label
        && !binds("Label", &format!("<string>{label}</string>"))
    {
        return Err(SealerError::witness_unavailable(
            "launchd plist does not match expected Label",
        ));
    }
    if !binds("UMask", "<integer>63</integer>") {
        return Err(SealerError::witness_unavailable(
            "launchd plist must enforce UMask 63 (octal 0077)",
        ));
    }
    Ok(())
}

/// Audit open file descriptors of the current process (macOS `/dev/fd`, Linux `/proc/self/fd`)
/// and fail closed if any inherited descriptor outside `{0, 1, 2}` and `allowed_fds` is open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InheritedHandleAudit {
    pub schema: String,
    pub observed_fds: Vec<i32>,
    pub unexpected_fds: Vec<i32>,
    pub clean: bool,
}

pub fn audit_inherited_fds(allowed_fds: &[i32]) -> Result<InheritedHandleAudit, SealerError> {
    let fd_dir = if Path::new("/proc/self/fd").is_dir() {
        Path::new("/proc/self/fd")
    } else if Path::new("/dev/fd").is_dir() {
        Path::new("/dev/fd")
    } else {
        return Err(SealerError::witness_unavailable(
            "no OS file-descriptor table directory (/proc/self/fd or /dev/fd) available",
        ));
    };

    let mut allowed: BTreeSet<i32> = [0, 1, 2].into_iter().collect();
    for &fd in allowed_fds {
        allowed.insert(fd);
    }

    // Determine the lowest unused POSIX descriptor slot right before `opendir(fd_dir)`
    // so we identify and exclude only our own transient `read_dir` handle (even if an
    // inherited directory FD was deliberately planted on a lower slot).
    #[cfg(unix)]
    let expected_dirfd: Option<i32> = {
        use std::os::unix::io::AsRawFd;
        fs::File::open("/dev/null").ok().map(|f| f.as_raw_fd())
    };
    #[cfg(not(unix))]
    let expected_dirfd: Option<i32> = None;

    let entries = fs::read_dir(fd_dir)
        .map_err(|e| SealerError::io(format!("failed reading fd directory: {e}")))?;
    let proc_pid_fd = PathBuf::from(format!("/proc/{}/fd", std::process::id()));
    let mut fds = Vec::new();
    let mut self_dirfd: Option<i32> = None;
    for entry in entries {
        let entry = entry.map_err(|e| SealerError::io(format!("failed reading fd entry: {e}")))?;
        if let Some(name) = entry.file_name().to_str()
            && let Ok(fd) = name.parse::<i32>()
        {
            // While `entries` is still live, detect ONLY the transient dirfd opened by `read_dir`.
            let link_path = fd_dir.join(name);
            let is_linux_self_dir = self_dirfd.is_none()
                && fs::read_link(&link_path)
                    .map(|target| target == fd_dir || target == proc_pid_fd)
                    .unwrap_or(false);
            let is_posix_slot_self_dir = self_dirfd.is_none()
                && expected_dirfd == Some(fd)
                && fs::metadata(&link_path)
                    .map(|m| m.is_dir())
                    .unwrap_or(false);
            if is_linux_self_dir || is_posix_slot_self_dir {
                self_dirfd = Some(fd);
            }
            fds.push(fd);
        }
    }
    fds.sort_unstable();
    let mut observed_fds = Vec::new();
    let mut unexpected_fds = Vec::new();
    for fd in fds {
        if Some(fd) == self_dirfd {
            continue;
        }
        observed_fds.push(fd);
        if !allowed.contains(&fd) {
            unexpected_fds.push(fd);
        }
    }
    let clean = unexpected_fds.is_empty();
    Ok(InheritedHandleAudit {
        schema: "fquarry.sealer.inherited-handle-audit.v1".to_owned(),
        observed_fds,
        unexpected_fds,
        clean,
    })
}

/// Witness proving an OS-level denied read on a sealed file or directory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeniedReadWitness {
    pub schema: String,
    pub target_path_label: String,
    pub reader_uid: u32,
    pub owner_uid: u32,
    pub target_mode_octal: String,
    pub os_denied: bool,
    pub refusal_code: String,
    pub exit_code: u8,
}

/// Return the current process's effective OS UID directly from the kernel.
#[cfg(unix)]
pub fn current_effective_uid() -> u32 {
    nix::unistd::Uid::effective().as_raw()
}

/// Query the connected peer process's real effective OS UID directly from the kernel on an
/// accepted local Unix domain socket (`SO_PEERCRED` on Linux, `getpeereid` on macOS).
///
/// Fails closed with `FQUARRY-REF-604` (exit 7) if the kernel rejects the query or the host
/// OS has no supported peer-credential syscall.
#[cfg(unix)]
pub fn peer_effective_uid(stream: &UnixStream) -> Result<u32, SealerError> {
    #[cfg(target_os = "linux")]
    {
        let cred = nix::sys::socket::getsockopt(stream, nix::sys::socket::sockopt::PeerCredentials)
            .map_err(|e| {
                SealerError::sealed_truth_denied(
                    "peer_cred_unavailable",
                    format!("kernel SO_PEERCRED query failed: {e}"),
                )
            })?;
        Ok(cred.uid())
    }
    #[cfg(target_os = "macos")]
    {
        let (uid, _gid) = nix::unistd::getpeereid(stream).map_err(|e| {
            SealerError::sealed_truth_denied(
                "peer_cred_unavailable",
                format!("kernel getpeereid query failed: {e}"),
            )
        })?;
        Ok(uid.as_raw())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = stream;
        Err(SealerError::sealed_truth_denied(
            "peer_cred_unsupported",
            "kernel Unix socket peer-UID verification requires Linux SO_PEERCRED or macOS getpeereid",
        ))
    }
}

/// Check OS-level denied-read enforcement for `target` when read by the current process
/// (intended to run as the agent OS user under separated custody, or to verify mode `0600`/`0700`
/// plus return `FQUARRY-REF-604` on single-user self-check).
pub fn probe_denied_file_read(
    target: &Path,
    target_label: impl Into<String>,
    reader_uid: u32,
) -> Result<DeniedReadWitness, SealerError> {
    let label = target_label.into();
    #[cfg(unix)]
    {
        let actual_uid = current_effective_uid();
        if reader_uid != actual_uid {
            return Err(SealerError::sealed_truth_denied(
                "wrong_peer_uid",
                format!(
                    "denied-read probe asserted reader_uid {reader_uid} does not match actual process effective UID {actual_uid}"
                ),
            ));
        }
    }
    match fs::File::open(target) {
        Err(err) if err.kind() == ErrorKind::PermissionDenied => Ok(DeniedReadWitness {
            schema: "fquarry.sealer.denied-read-witness.v1".to_owned(),
            target_path_label: label,
            reader_uid,
            owner_uid: 0,
            target_mode_octal: "denied_by_os".to_owned(),
            os_denied: true,
            refusal_code: crate::FQUARRY_REF_604.to_owned(),
            exit_code: 7,
        }),
        Err(err) => Err(SealerError::io(format!(
            "unexpected error probing denied read on {label}: {err}"
        ))),
        Ok(file) => {
            #[cfg(unix)]
            let (owner_uid, mode_octal, mode) = {
                let meta = file
                    .metadata()
                    .map_err(|e| SealerError::io(format!("stat failed: {e}")))?;
                let mode = meta.permissions().mode() & 0o7777;
                (meta.uid(), format!("{mode:04o}"), mode)
            };
            #[cfg(not(unix))]
            let (owner_uid, mode_octal, mode) = (reader_uid, "0600".to_owned(), 0o600u32);

            if reader_uid != owner_uid {
                return Err(SealerError::witness_unavailable(format!(
                    "CUSTODY BREACH: non-owner uid {reader_uid} opened sealed target {label} (owner {owner_uid}, mode {mode_octal})"
                )));
            }
            if (mode & 0o077) != 0 {
                return Err(SealerError::witness_unavailable(format!(
                    "sealed target {label} exposes group/world permission bits ({mode_octal})"
                )));
            }
            Ok(DeniedReadWitness {
                schema: "fquarry.sealer.denied-read-witness.v1".to_owned(),
                target_path_label: label,
                reader_uid,
                owner_uid,
                target_mode_octal: mode_octal,
                os_denied: false,
                refusal_code: crate::FQUARRY_REF_604.to_owned(),
                exit_code: 7,
            })
        }
    }
}

/// Authorized role of an IPC peer principal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrincipalRole {
    /// Agent principal: may submit frozen-artifact execution requests; NEVER reads sealed truth or replays raw custody.
    Agent,
    /// Independent auditor principal: may invoke authorized replay within sealed custody and read coverage bundles.
    Auditor,
    /// Sealer owner principal: may seal fixtures into the private vault.
    Sealer,
}

/// Registered principal entry in the sealer's IPC peer trust table.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorizedPrincipal {
    pub principal_id: String,
    pub expected_uid: u32,
    pub role: PrincipalRole,
    pub key_id: String,
    pub verifying_key_hex: String,
}

impl AuthorizedPrincipal {
    pub fn verifying_key(&self) -> Result<VerifyingKey, SealerError> {
        let raw = decode_fixed_hex::<32>(&self.verifying_key_hex)?;
        VerifyingKey::from_bytes(&raw).map_err(|_| {
            SealerError::sealed_truth_denied(
                "invalid_principal_key",
                "invalid Ed25519 verifying key",
            )
        })
    }
}

/// Sealer IPC peer-authentication trust table.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcTrustTable {
    pub principals: BTreeMap<String, AuthorizedPrincipal>,
}

impl IpcTrustTable {
    pub fn insert(&mut self, principal: AuthorizedPrincipal) {
        self.principals
            .insert(principal.principal_id.clone(), principal);
    }

    /// Authenticate a signed IPC envelope against a server-issued challenge nonce and the
    /// OS-kernel-supplied peer UID (`SO_PEERCRED` on Linux, `getpeereid` on macOS).
    /// Returns the verified `AuthorizedPrincipal` or refuses with `FQUARRY-REF-604` (exit 7).
    pub fn authenticate(
        &self,
        expected_nonce: &str,
        kernel_peer_uid: u32,
        envelope: &SignedIpcEnvelope,
    ) -> Result<&AuthorizedPrincipal, SealerError> {
        if envelope.schema != IPC_ENVELOPE_SCHEMA {
            return Err(SealerError::sealed_truth_denied(
                "invalid_ipc_schema",
                "unrecognized IPC envelope schema",
            ));
        }
        if envelope.challenge_nonce != expected_nonce {
            return Err(SealerError::sealed_truth_denied(
                "stale_or_wrong_challenge",
                "IPC challenge nonce mismatch or replay attempt",
            ));
        }
        let Some(registered) = self.principals.get(&envelope.principal_id) else {
            return Err(SealerError::sealed_truth_denied(
                "unauthenticated_principal",
                "principal is not registered in the sealer IPC trust table",
            ));
        };
        if kernel_peer_uid != registered.expected_uid {
            return Err(SealerError::sealed_truth_denied(
                "wrong_peer_uid",
                "kernel peer UID does not match the registered principal UID",
            ));
        }
        if envelope.asserted_uid != kernel_peer_uid {
            return Err(SealerError::sealed_truth_denied(
                "wrong_peer_uid",
                "IPC envelope asserted UID does not match the kernel peer UID",
            ));
        }
        if envelope.key_id != registered.key_id {
            return Err(SealerError::sealed_truth_denied(
                "wrong_key_id",
                "IPC signing key_id does not match the registered principal",
            ));
        }
        let verifying_key = registered.verifying_key()?;
        let preimage = envelope.signing_preimage()?;
        let sig_bytes = decode_fixed_hex::<64>(&envelope.signature_hex).map_err(|_| {
            SealerError::sealed_truth_denied(
                "malformed_signature",
                "IPC signature encoding invalid",
            )
        })?;
        let signature = Signature::from_bytes(&sig_bytes);
        verifying_key
            .verify_strict(&preimage, &signature)
            .map_err(|_| {
                SealerError::sealed_truth_denied(
                    "wrong_signer",
                    "IPC Ed25519 signature verification failed for registered principal",
                )
            })?;
        Ok(registered)
    }
}

/// Per-connection server challenge issued before receiving any request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcChallenge {
    pub schema: String,
    pub challenge_nonce: String,
}

impl IpcChallenge {
    pub fn next_for_server(server_verifying_key: &VerifyingKey) -> Self {
        let seq = CHALLENGE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let now_nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut material = Vec::with_capacity(60);
        material.extend_from_slice(server_verifying_key.as_bytes());
        material.extend_from_slice(&pid.to_be_bytes());
        material.extend_from_slice(&now_nanos.to_be_bytes());
        material.extend_from_slice(&seq.to_be_bytes());
        let nonce = domain_digest("fquarry.sealer.ipc-nonce.v1", &material)
            .as_str()
            .to_owned();
        Self {
            schema: IPC_CHALLENGE_SCHEMA.to_owned(),
            challenge_nonce: nonce,
        }
    }
}

/// Bounded IPC request variants accepted over the authenticated local socket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum IpcRequestPayload {
    /// Seal a bounded synthetic fixture into sealer custody (`Sealer` role only).
    SealFixture {
        root_seed_hex: String,
        fixture: SealedCustodyFixture,
    },
    /// Execute a frozen artifact on an opaque world handle (`Agent` or `Sealer` role).
    ExecuteAction {
        world_handle: OpaqueHandle,
        request: SealedActionRequest,
    },
    /// Independent authorized auditor replay within sealed custody (`Auditor` role only).
    AuditorReplay {
        world_handle: OpaqueHandle,
        request: SealedActionRequest,
    },
    /// Explicitly forbidden agent-user request to read raw sealed truth (`FQUARRY-REF-604` exit 7).
    ReadRawTruth { world_handle: OpaqueHandle },
}

/// Signed IPC request envelope sent by a client after receiving `IpcChallenge`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedIpcEnvelope {
    pub schema: String,
    pub challenge_nonce: String,
    pub principal_id: String,
    pub asserted_uid: u32,
    pub key_id: String,
    pub payload: IpcRequestPayload,
    pub signature_hex: String,
}

impl SignedIpcEnvelope {
    /// Sign a client IPC request against the server's `challenge_nonce`.
    pub fn sign(
        challenge_nonce: impl Into<String>,
        principal_id: impl Into<String>,
        asserted_uid: u32,
        key_id: impl Into<String>,
        payload: IpcRequestPayload,
        signing_key: &SigningKey,
    ) -> Result<Self, SealerError> {
        let mut env = Self {
            schema: IPC_ENVELOPE_SCHEMA.to_owned(),
            challenge_nonce: challenge_nonce.into(),
            principal_id: principal_id.into(),
            asserted_uid,
            key_id: key_id.into(),
            payload,
            signature_hex: String::new(),
        };
        let preimage = env.signing_preimage()?;
        let sig = signing_key.sign(&preimage);
        env.signature_hex = encode_hex(&sig.to_bytes());
        Ok(env)
    }

    pub fn signing_preimage(&self) -> Result<Vec<u8>, SealerError> {
        #[derive(Serialize)]
        struct Body<'a> {
            challenge_nonce: &'a str,
            principal_id: &'a str,
            asserted_uid: u32,
            key_id: &'a str,
            payload: &'a IpcRequestPayload,
        }
        SignedJsonPayload::new(
            &self.schema,
            IPC_AUTH_PURPOSE,
            Body {
                challenge_nonce: &self.challenge_nonce,
                principal_id: &self.principal_id,
                asserted_uid: self.asserted_uid,
                key_id: &self.key_id,
                payload: &self.payload,
            },
        )
        .and_then(|p| p.signing_preimage(IPC_AUTH_DOMAIN, SEALER_BUDGET))
        .map_err(|e| SealerError::sealed_truth_denied("ipc_preimage_failed", format!("{e}")))
    }
}

/// Wire response returned by the sealer IPC server. Never contains raw seeds or truth bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum IpcResponse {
    Sealed {
        world_handle: OpaqueHandle,
        seed_handle: OpaqueHandle,
    },
    Attested {
        attestation: Box<ScopedAttestation>,
        projection: Box<ReleaseProjection>,
    },
    Refused {
        refusal: SealerRefusal,
    },
}

/// Dispatch one authenticated IPC request against `SealerEngine` and `IpcTrustTable`
/// using the OS-kernel-verified peer UID (`SO_PEERCRED` / `getpeereid`).
pub fn handle_ipc_request(
    engine: &SealerEngine,
    trust: &IpcTrustTable,
    expected_nonce: &str,
    kernel_peer_uid: u32,
    envelope: &SignedIpcEnvelope,
) -> IpcResponse {
    let principal = match trust.authenticate(expected_nonce, kernel_peer_uid, envelope) {
        Ok(p) => p,
        Err(err) => {
            return IpcResponse::Refused {
                refusal: err.to_refusal(),
            };
        }
    };

    match &envelope.payload {
        IpcRequestPayload::SealFixture {
            root_seed_hex,
            fixture,
        } => {
            if principal.role != PrincipalRole::Sealer {
                return IpcResponse::Refused {
                    refusal: SealerError::sealed_truth_denied(
                        "role_denied_seal",
                        "only the dedicated sealer principal may seal fixtures into custody",
                    )
                    .to_refusal(),
                };
            }
            let raw_seed = match decode_fixed_hex::<32>(root_seed_hex) {
                Ok(b) => SeedMaterial::from_bytes(b),
                Err(err) => return IpcResponse::Refused { refusal: err.to_refusal() },
            };
            match engine.seal_fixture(&raw_seed, fixture) {
                Ok(record) => IpcResponse::Sealed {
                    world_handle: record.world_handle,
                    seed_handle: record.seed_handle,
                },
                Err(err) => IpcResponse::Refused { refusal: err.to_refusal() },
            }
        }
        IpcRequestPayload::ExecuteAction {
            world_handle,
            request,
        } => {
            if !matches!(principal.role, PrincipalRole::Agent | PrincipalRole::Sealer) {
                return IpcResponse::Refused {
                    refusal: SealerError::sealed_truth_denied(
                        "role_denied_execute",
                        "principal role is not authorized to execute actions",
                    )
                    .to_refusal(),
                };
            }
            let att = match engine.execute_action(world_handle, request) {
                Ok(a) => a,
                Err(err) => return IpcResponse::Refused { refusal: err.to_refusal() },
            };
            let public_code = match engine
                .load_fixture_record(world_handle)
                .and_then(|rec| engine.load_sealed_material(&rec))
            {
                Ok((fixture, _)) => fixture.public_observable_code,
                Err(err) => return IpcResponse::Refused { refusal: err.to_refusal() },
            };
            match ReleaseProjection::from_attestation(&att, public_code) {
                Ok(projection) => IpcResponse::Attested {
                    attestation: Box::new(att),
                    projection: Box::new(projection),
                },
                Err(err) => IpcResponse::Refused { refusal: err.to_refusal() },
            }
        }
        IpcRequestPayload::AuditorReplay {
            world_handle,
            request,
        } => {
            if principal.role != PrincipalRole::Auditor {
                return IpcResponse::Refused {
                    refusal: SealerError::sealed_truth_denied(
                        "role_denied_replay",
                        "only an independent authorized auditor principal may replay within sealed custody",
                    )
                    .to_refusal(),
                };
            }
            let att = match engine.auditor_replay(world_handle, request) {
                Ok(a) => a,
                Err(err) => return IpcResponse::Refused { refusal: err.to_refusal() },
            };
            let public_code = match engine
                .load_fixture_record(world_handle)
                .and_then(|rec| engine.load_sealed_material(&rec))
            {
                Ok((fixture, _)) => fixture.public_observable_code,
                Err(err) => return IpcResponse::Refused { refusal: err.to_refusal() },
            };
            match ReleaseProjection::from_attestation(&att, public_code) {
                Ok(projection) => IpcResponse::Attested {
                    attestation: Box::new(att),
                    projection: Box::new(projection),
                },
                Err(err) => IpcResponse::Refused { refusal: err.to_refusal() },
            }
        }
        IpcRequestPayload::ReadRawTruth { .. } => IpcResponse::Refused {
            refusal: SealerError::sealed_truth_denied(
                "raw_sealed_truth_read_denied",
                "raw sealed truth and seed bytes are never disclosed outside sealer custody (INV-P1)",
            )
            .to_refusal(),
        },
    }
}

/// Write a length-prefixed (`u32` big-endian) bounded frame to a stream.
pub fn write_bounded_frame(stream: &mut impl Write, bytes: &[u8]) -> Result<(), SealerError> {
    if bytes.len() > MAX_IPC_FRAME_BYTES {
        return Err(SealerError::witness_unavailable(
            "IPC frame exceeds MAX_IPC_FRAME_BYTES ceiling",
        ));
    }
    let len = u32::try_from(bytes.len())
        .map_err(|_| SealerError::witness_unavailable("IPC frame length overflow"))?;
    stream
        .write_all(&len.to_be_bytes())
        .and_then(|()| stream.write_all(bytes))
        .and_then(|()| stream.flush())
        .map_err(|e| SealerError::io(format!("IPC write failed: {e}")))
}

/// Read a length-prefixed (`u32` big-endian) bounded frame, checking size BEFORE allocation.
pub fn read_bounded_frame(stream: &mut impl Read) -> Result<Vec<u8>, SealerError> {
    let mut len_buf = [0u8; 4];
    stream
        .read_exact(&mut len_buf)
        .map_err(|e| SealerError::io(format!("IPC read length failed: {e}")))?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len == 0 || len > MAX_IPC_FRAME_BYTES {
        return Err(SealerError::sealed_truth_denied(
            "ipc_frame_budget_exceeded",
            "IPC frame length is zero or exceeds 256 KiB bound",
        ));
    }
    let mut buf = vec![0u8; len];
    stream
        .read_exact(&mut buf)
        .map_err(|e| SealerError::io(format!("IPC read payload failed: {e}")))?;
    Ok(buf)
}

/// Time grid on which answers leave the sealer (`INV-GYM-2`).
///
/// An answer leaves only a whole number of quanta after its request arrived. Work longer than one quantum moves the
/// answer to a later grid point, which an observer can see. The engine therefore takes the same time,
/// `truth::MAX_HIDDEN_TIMING_SKEW_MS`, for the hidden work of every world, and the grid hides what is left: how far
/// the host overshoots that time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReleaseGrid(Duration);

impl ReleaseGrid {
    /// The grid of every answer that [`serve_one_connection`] sends.
    pub const MASKED: Self = Self(Duration::from_millis(MASKED_TIMING_QUANTUM_MS));
    /// No grid. Only the pair harness uses it: on channels that compare no time, and as its planted timing fault.
    pub(crate) const UNMASKED: Self = Self(Duration::ZERO);

    /// Time after the request at which an answer leaves whose work took `worked`.
    pub fn release_after(self, worked: Duration) -> Duration {
        if self.0.is_zero() {
            return worked;
        }
        let quanta = worked.as_nanos().div_ceil(self.0.as_nanos()).max(1);
        self.0
            .saturating_mul(u32::try_from(quanta).unwrap_or(u32::MAX))
    }
}

/// Serve one single connection on an open Unix domain socket stream. The answer, granted or refused, leaves on
/// [`ReleaseGrid::MASKED`].
#[cfg(unix)]
pub fn serve_one_connection(
    stream: &mut UnixStream,
    engine: &SealerEngine,
    trust: &IpcTrustTable,
) -> Result<IpcResponse, SealerError> {
    serve_on_grid(
        stream,
        engine,
        ReleaseGrid::MASKED,
        |nonce, peer_uid, envelope| handle_ipc_request(engine, trust, nonce, peer_uid, envelope),
    )
}

/// Serve one connection: challenge, one request, and the bytes of `answer` on `grid`.
#[cfg(unix)]
pub(crate) fn serve_on_grid(
    stream: &mut UnixStream,
    engine: &SealerEngine,
    grid: ReleaseGrid,
    answer: impl FnOnce(&str, u32, &SignedIpcEnvelope) -> IpcResponse,
) -> Result<IpcResponse, SealerError> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| SealerError::io(format!("set_read_timeout failed: {e}")))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| SealerError::io(format!("set_write_timeout failed: {e}")))?;

    let peer_uid_res = peer_effective_uid(stream);
    let challenge = IpcChallenge::next_for_server(&engine.verifying_key());
    let challenge_bytes = to_jcs_bytes(&challenge, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("challenge encode failed: {e}")))?;
    write_bounded_frame(stream, &challenge_bytes)?;

    let request = read_bounded_frame(stream);
    let received = Instant::now();
    let response = match request {
        Ok(frame) => match peer_uid_res {
            Ok(kernel_peer_uid) => {
                match from_strict_json::<SignedIpcEnvelope>(&frame, SEALER_BUDGET) {
                    Ok((envelope, _)) => {
                        answer(&challenge.challenge_nonce, kernel_peer_uid, &envelope)
                    }
                    Err(_) => IpcResponse::Refused {
                        refusal: SealerError::sealed_truth_denied(
                            "malformed_ipc_envelope",
                            "unauthenticated or malformed IPC request envelope",
                        )
                        .to_refusal(),
                    },
                }
            }
            Err(err) => IpcResponse::Refused {
                refusal: err.to_refusal(),
            },
        },
        Err(err) => IpcResponse::Refused {
            refusal: err.to_refusal(),
        },
    };

    let resp_bytes = to_jcs_bytes(&response, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("response encode failed: {e}")))?;
    let worked = received.elapsed();
    std::thread::sleep(grid.release_after(worked).saturating_sub(worked));
    write_bounded_frame(stream, &resp_bytes)?;
    Ok(response)
}

/// Serve connections one after the other: `limit` of them, or without a limit until the process is stopped. A peer
/// that hangs up or stalls ends its own connection, never the sealer.
#[cfg(unix)]
pub fn serve_connections(
    listener: &UnixListener,
    engine: &SealerEngine,
    trust: &IpcTrustTable,
    limit: Option<usize>,
) -> Result<(), SealerError> {
    for incoming in listener.incoming().take(limit.unwrap_or(usize::MAX)) {
        let mut stream =
            incoming.map_err(|e| SealerError::io(format!("IPC accept failed: {e}")))?;
        if let Err(error) = serve_one_connection(&mut stream, engine, trust) {
            eprintln!("fquarry-sealer: a connection ended early: {error}");
        }
    }
    Ok(())
}

/// Remove the socket that an ended sealer of this OS user left at `path`, so that a restarted daemon can bind it
/// again. Anything else that is there stays and refuses: another file, a link, the socket of another user, or one on
/// which a sealer still listens.
#[cfg(unix)]
fn remove_ended_socket(path: &Path) -> Result<(), SealerError> {
    let Ok(found) = fs::symlink_metadata(path) else {
        return Ok(());
    };
    let ended = found.file_type().is_socket()
        && found.uid() == current_effective_uid()
        && UnixStream::connect(path).is_err_and(|e| e.kind() == ErrorKind::ConnectionRefused);
    if !ended {
        return Err(SealerError::io(
            "IPC socket path already exists; refusing to unlink or clobber an existing file",
        ));
    }
    fs::remove_file(path)
        .map_err(|e| SealerError::io(format!("cannot remove the socket of an ended sealer: {e}")))
}

/// Bind a local Unix domain socket listener with bounded permissions (`0600` or `0660`
/// for authorized cross-UID local IPC; never world-writable `0666` unless explicitly
/// bounded in test setups — here restricted to `0666` ONLY when distinct principals have
/// no shared group, because peer authentication is cryptographically enforced via per-principal
/// `0600` Ed25519 challenge-response and zero secrets live on the socket path).
#[cfg(unix)]
pub fn bind_ipc_listener(
    socket_path: &Path,
    allow_cross_uid_connect: bool,
) -> Result<UnixListener, SealerError> {
    remove_ended_socket(socket_path)?;
    let listener = UnixListener::bind(socket_path)
        .map_err(|e| SealerError::io(format!("failed to bind sealer Unix socket: {e}")))?;
    let mode = if allow_cross_uid_connect {
        0o666
    } else {
        0o600
    };
    fs::set_permissions(socket_path, fs::Permissions::from_mode(mode))
        .map_err(|e| SealerError::io(format!("failed to set permissions on sealer socket: {e}")))?;
    Ok(listener)
}

/// Send one authenticated signed request over a local Unix domain socket.
#[cfg(unix)]
pub fn send_signed_ipc_request(
    socket_path: &Path,
    principal_id: &str,
    asserted_uid: u32,
    key_id: &str,
    signing_key: &SigningKey,
    payload: IpcRequestPayload,
) -> Result<IpcResponse, SealerError> {
    let mut stream = UnixStream::connect(socket_path)
        .map_err(|e| SealerError::io(format!("failed to connect to sealer socket: {e}")))?;
    let (response, _) = exchange_signed_request(
        &mut stream,
        principal_id,
        asserted_uid,
        key_id,
        signing_key,
        payload,
    )?;
    Ok(response)
}

/// Exchange one signed request on a connected socket. Returns the answer and its bytes as they arrived.
#[cfg(unix)]
pub(crate) fn exchange_signed_request(
    stream: &mut UnixStream,
    principal_id: &str,
    asserted_uid: u32,
    key_id: &str,
    signing_key: &SigningKey,
    payload: IpcRequestPayload,
) -> Result<(IpcResponse, Vec<u8>), SealerError> {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| SealerError::io(format!("set_read_timeout failed: {e}")))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| SealerError::io(format!("set_write_timeout failed: {e}")))?;

    let challenge_bytes = read_bounded_frame(stream)?;
    let (challenge, _): (IpcChallenge, _) = from_strict_json(&challenge_bytes, SEALER_BUDGET)
        .map_err(|_| {
            SealerError::witness_unavailable("sealer server returned malformed challenge")
        })?;
    if challenge.schema != IPC_CHALLENGE_SCHEMA {
        return Err(SealerError::witness_unavailable(
            "unexpected IPC challenge schema from sealer server",
        ));
    }

    let envelope = SignedIpcEnvelope::sign(
        challenge.challenge_nonce,
        principal_id,
        asserted_uid,
        key_id,
        payload,
        signing_key,
    )?;
    let req_bytes = to_jcs_bytes(&envelope, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("request encode failed: {e}")))?;
    write_bounded_frame(stream, &req_bytes)?;

    let resp_bytes = read_bounded_frame(stream)?;
    let (response, _): (IpcResponse, _) =
        from_strict_json(&resp_bytes, SEALER_BUDGET).map_err(|_| {
            SealerError::witness_unavailable("sealer server returned malformed response")
        })?;
    Ok((response, resp_bytes))
}

/// Send an unauthenticated raw payload over the Unix socket to verify the server refuses
/// with `FQUARRY-REF-604` (exit 7).
#[cfg(unix)]
pub fn send_unauthenticated_ipc_probe(
    socket_path: &Path,
    raw_bytes: &[u8],
) -> Result<IpcResponse, SealerError> {
    let mut stream = UnixStream::connect(socket_path)
        .map_err(|e| SealerError::io(format!("failed to connect to sealer socket: {e}")))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| SealerError::io(format!("set_read_timeout failed: {e}")))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| SealerError::io(format!("set_write_timeout failed: {e}")))?;

    let _challenge = read_bounded_frame(&mut stream)?;
    write_bounded_frame(&mut stream, raw_bytes)?;
    let resp_bytes = read_bounded_frame(&mut stream)?;
    let (response, _): (IpcResponse, _) =
        from_strict_json(&resp_bytes, SEALER_BUDGET).map_err(|_| {
            SealerError::witness_unavailable("sealer server returned malformed response")
        })?;
    Ok(response)
}
