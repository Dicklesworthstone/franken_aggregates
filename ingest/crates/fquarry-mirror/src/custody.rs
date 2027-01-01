//! Non-agent mirror OS custody enforcement (`INV-DATA-3`, `ADR-DATA-02`) and no-stand-in
//! guard (`G-DATA-SYNTH`, `FQUARRY-REF-259`).
//!
//! Owner-gated provisions (`mirror_user`, `sec_user_agent`) are read strictly from owner
//! configuration files or explicit environment paths, NEVER defaulted or invented by an agent.

use crate::types::{ArtifactOriginKind, MirrorError, RefusalCode};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Environment variables marking an AI coding agent sandbox that must NEVER perform
/// live external fetches or write to the real `mirror/` store (`INV-DATA-3`).
const AGENT_ENV_MARKERS: [&str; 4] = [
    "ANTIGRAVITY_AGENT",
    "CLAUDECODE",
    "CODEX_CLI",
    "FQUARRY_AGENT_SANDBOX",
];

/// Owner-supplied mirror configuration (never defaulted with synthetic identities or emails).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorConfig {
    /// Owner-provisioned non-agent OS username authorized to run `fquarry-mirror` and write `mirror/`.
    #[serde(default)]
    pub mirror_user: Option<String>,
    /// Owner-configured SEC EDGAR `User-Agent` contact string (no default; never agent-invented).
    #[serde(default)]
    pub sec_user_agent: Option<String>,
    /// Contact string the owner approved for the BLS hosts, and for no other. BLS refuses a client that gives no way to
    /// reach its owner. It names the project's site, never a person or an email address. Without it, BLS gets the
    /// generic name.
    #[serde(default)]
    pub bls_user_agent: Option<String>,
    /// Explicit loopback-only test flag: permits loopback `http://127.0.0.1` / `http://[::1]`
    /// harness runs while still forbidding any external URL or agent-principal custody bypass.
    #[serde(default)]
    pub loopback_test_mode: bool,
    /// Per-request HTTP connect+read timeout in milliseconds (default 15_000 ms).
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

impl MirrorConfig {
    /// Load owner mirror configuration strictly from a TOML file.
    pub fn load_file(path: &Path) -> Result<Self, MirrorError> {
        let content = fs::read_to_string(path).map_err(|e| {
            MirrorError::new(
                RefusalCode::CustodyPrincipalDenied,
                format!(
                    "failed to read owner mirror config '{}': {e}",
                    path.display()
                ),
            )
        })?;
        let config: Self = toml::from_str(&content).map_err(|e| {
            // The error's own text repeats the whole line, and that may hold the owner's contact string.
            let before = e.span().map_or(0, |span| span.start);
            let breaks = content.bytes().take(before).filter(|b| *b == b'\n');
            MirrorError::new(
                RefusalCode::UsageError,
                format!(
                    "invalid mirror config TOML '{}', line {}: {}",
                    path.display(),
                    breaks.count() + 1,
                    e.message()
                ),
            )
        })?;
        if config.bls_user_agent.as_deref().is_some_and(|name| {
            !name.contains("(+https://")
                || name.contains('@')
                || !name.bytes().all(|b| b == b' ' || b.is_ascii_graphic())
        }) {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "bls_user_agent must name a site as '(+https://…)' and must not hold an email address",
            ));
        }
        Ok(config)
    }

    /// Return the owner-configured SEC `User-Agent` or refuse with `FQUARRY-REF-255` (exit 5).
    /// There is intentionally NO default value (ADR-DATA-02, AGENTS.md).
    pub fn require_sec_user_agent(&self) -> Result<&str, MirrorError> {
        match self.sec_user_agent.as_deref().map(str::trim) {
            Some(ua) if !ua.is_empty() => Ok(ua),
            _ => Err(MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                "SEC EDGAR request refused: owner-configured sec_user_agent is absent; no default or agent-invented User-Agent is permitted (ADR-DATA-02)",
            )),
        }
    }

    /// Effective timeout in milliseconds.
    pub fn effective_timeout_ms(&self) -> u64 {
        self.timeout_ms.unwrap_or(15_000).max(50)
    }
}

/// Authenticated execution principal for custody checks (`INV-DATA-3`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPrincipal {
    /// Process running under an AI agent account or explicit `FQUARRY_PRINCIPAL=agent`.
    Agent { reason: String },
    /// Process running under an OS user identified by `id -un` (non-spoofable by `$USER`).
    OsUser { username: String },
}

/// Query the real OS username using `id -un` (pure safe Rust; immune to `$USER` env spoofing).
pub fn detect_os_username() -> Result<String, MirrorError> {
    let output = Command::new("id").arg("-un").output().map_err(|e| {
        MirrorError::new(
            RefusalCode::CustodyPrincipalDenied,
            format!("failed to determine current OS principal via `id -un`: {e}"),
        )
    })?;
    if !output.status.success() {
        return Err(MirrorError::new(
            RefusalCode::CustodyPrincipalDenied,
            format!("`id -un` exited with status {}", output.status),
        ));
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if name.is_empty() {
        return Err(MirrorError::new(
            RefusalCode::CustodyPrincipalDenied,
            "`id -un` returned empty username",
        ));
    }
    Ok(name)
}

/// Detect the current process principal from OS identity and explicit environment markers.
pub fn detect_current_principal(
    allow_loopback_env: bool,
) -> Result<ExecutionPrincipal, MirrorError> {
    if let Ok(role) = std::env::var("FQUARRY_PRINCIPAL")
        && role.eq_ignore_ascii_case("agent")
    {
        return Ok(ExecutionPrincipal::Agent {
            reason: "FQUARRY_PRINCIPAL=agent".to_string(),
        });
    }
    if !allow_loopback_env {
        for var in AGENT_ENV_MARKERS {
            if std::env::var_os(var).is_some() {
                return Ok(ExecutionPrincipal::Agent {
                    reason: format!("agent environment marker {var} is set"),
                });
            }
        }
    }
    let username = detect_os_username()?;
    Ok(ExecutionPrincipal::OsUser { username })
}

/// Returns true iff `url` targets strictly a local loopback address (`http://127.0.0.1[:port]`
/// or `http://[::1][:port]`) with zero userinfo (`@`), no `https://`, and no host spoofing.
pub fn is_loopback_url(url: &str) -> bool {
    if url.is_empty()
        || url
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return false;
    }

    // Require exact ASCII case-insensitive `http://` scheme (reject `https://` and others).
    if url.len() < 7 || !url[..7].eq_ignore_ascii_case("http://") {
        return false;
    }
    let after_scheme = &url[7..];

    // Extract authority component up to the first path/query/fragment delimiter.
    let authority_end = after_scheme
        .find(['/', '?', '#'])
        .unwrap_or(after_scheme.len());
    let authority = &after_scheme[..authority_end];

    // Reject empty authority, userinfo (`@`), or backslash authority tricks.
    if authority.is_empty() || authority.contains('@') || authority.contains('\\') {
        return false;
    }

    let valid_port = |p: &str| -> bool {
        !p.is_empty()
            && p.bytes().all(|b| b.is_ascii_digit())
            && p.parse::<u16>().map(|n| n > 0).unwrap_or(false)
    };

    if let Some(rest_v6) = authority.strip_prefix("[::1]") {
        if rest_v6.is_empty() {
            return true;
        }
        return match rest_v6.strip_prefix(':') {
            Some(port) => valid_port(port),
            None => false,
        };
    }

    if let Some((host, port)) = authority.split_once(':') {
        host == "127.0.0.1" && valid_port(port)
    } else {
        authority == "127.0.0.1"
    }
}

/// Enforce `INV-DATA-3` mirror write & fetch custody.
///
/// - Any `ExecutionPrincipal::Agent` is unconditionally refused with `FQUARRY-REF-301` (exit 7).
/// - A configured `mirror_user` must be present and must match the actual OS user.
/// - For any non-loopback target URL, `loopback_test_mode` MUST be false; an agent-sandbox
///   process can NEVER reach external URLs.
pub fn enforce_mirror_custody(
    principal: &ExecutionPrincipal,
    config: &MirrorConfig,
    target_url: Option<&str>,
) -> Result<(), MirrorError> {
    let actual_user = match principal {
        ExecutionPrincipal::Agent { reason } => {
            return Err(MirrorError::new(
                RefusalCode::CustodyPrincipalDenied,
                format!(
                    "agent principal denied access to mirror/ or fquarry-mirror fetch ({reason}; INV-DATA-3)"
                ),
            ));
        }
        ExecutionPrincipal::OsUser { username } => username.as_str(),
    };

    let configured_user = config
        .mirror_user
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            MirrorError::new(
                RefusalCode::CustodyPrincipalDenied,
                "owner-provisioned non-agent mirror_user is not configured; refusing mirror write/fetch (ADR-DATA-02, INV-DATA-3)",
            )
        })?;

    if actual_user != configured_user {
        return Err(MirrorError::new(
            RefusalCode::CustodyPrincipalDenied,
            format!(
                "OS user '{}' is not the configured non-agent mirror principal '{}' (INV-DATA-3)",
                actual_user, configured_user
            ),
        ));
    }

    if let Some(url) = target_url {
        let loopback = is_loopback_url(url);
        if config.loopback_test_mode && !loopback {
            return Err(MirrorError::new(
                RefusalCode::CustodyPrincipalDenied,
                format!(
                    "loopback_test_mode refuses non-loopback URL '{url}'; live capture requires owner-provisioned non-agent mirror mode (ADR-DATA-02)"
                ),
            ));
        }
    }

    Ok(())
}

/// Enforce `G-DATA-SYNTH`: synthetic, `RealEntityAnalog`, or oracle `Transferred` substitutes
/// offered in place of a missing/unavailable real source refuse with `FQUARRY-REF-259` (exit 8).
pub fn enforce_no_silent_stand_in(
    source_id: &str,
    origin: ArtifactOriginKind,
    synthetic_flag: bool,
) -> Result<(), MirrorError> {
    if synthetic_flag || origin != ArtifactOriginKind::RealPublic {
        return Err(MirrorError::new(
            RefusalCode::SyntheticStandInRefused,
            format!(
                "refused non-real stand-in (origin={origin:?}, synthetic={synthetic_flag}) for real source '{source_id}' (G-DATA-SYNTH, ANTI-4)"
            ),
        ));
    }
    Ok(())
}
