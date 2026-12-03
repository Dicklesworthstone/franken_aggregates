#![forbid(unsafe_code)]
//! Dedicated OS-principal sealer for FrankenAggregates (WP-05 / BD-012, GATE-SEAL-01).
//!
//! Owns sealed seeds (`seeds`), bounded synthetic custody truth (`truth`), scoped release
//! projections, authorized auditor replay, coverage checks and the six-channel disclosure
//! harness (`open`), plus OS principal layout verification and authenticated bounded local
//! IPC (`custody`).
//!
//! No-claim boundary (§32.9): the 6 × 20 = 120 observationally equivalent pairs describe
//! deterministic regression fixture coverage, not a statistical leak-rate claim. Producer
//! runs emit `PassSelfVerified` only; stage `Pass` belongs exclusively to `fquarry-verify`.

pub mod custody;
pub mod open;
pub mod seeds;
pub mod truth;

use std::fmt;

use fquarry_core::refusal::{RefusalCode, robot_docs_next_action};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::NextAction;
use serde::{Deserialize, Serialize};

/// Canonical refusal code for ineligible artifacts (host imports or unregistered
/// interpreter/schema digests), rejected pre-execution (§32.7, exit 8).
pub const FQUARRY_REF_601: &str = "FQUARRY-REF-601";
/// Canonical refusal code for sealed truth or custody peer-authentication denial (§32.7, exit 7).
pub const FQUARRY_REF_604: &str = "FQUARRY-REF-604";
/// Canonical refusal code for missing seal, truncated external roster, or missing/invalid
/// terminal coverage witness (§32.7, exit 8).
pub const FQUARRY_REF_605: &str = "FQUARRY-REF-605";

/// Bounded decode/canonicalization budget for sealer wire objects (256 KiB).
pub const SEALER_BUDGET: DecodeBudget = DecodeBudget::new(256 * 1024, 512 * 1024, 32, 4096);

/// Explicit no-claim fixture-coverage statement required by §32.9 and BD-012 CONTRACT.md.
pub const FIXTURE_COVERAGE_NO_CLAIM: &str = "These counts describe fixture coverage: the 120 pairs are regression coverage, not a statistical leak-rate claim.";

/// Domain-separated BLAKE3-256 digest returned as a canonical `WireDigest`.
pub fn domain_digest(domain: &str, bytes: &[u8]) -> WireDigest {
    let mut hasher = blake3::Hasher::new();
    let tag_len = u64::try_from(domain.len()).unwrap_or(u64::MAX);
    hasher.update(&tag_len.to_be_bytes());
    hasher.update(domain.as_bytes());
    hasher.update(bytes);
    WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .expect("BLAKE3 always produces canonical 64-char lowercase hex")
}

/// Encode bytes as lowercase hex.
pub fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 15)] as char);
    }
    out
}

/// Decode exact fixed-length lowercase or uppercase hex bytes.
pub fn decode_fixed_hex<const N: usize>(hex_str: &str) -> Result<[u8; N], SealerError> {
    if hex_str.len() != N * 2 {
        return Err(SealerError::witness_unavailable(
            "hex digest or key material has invalid byte length",
        ));
    }
    let bytes = hex_str.as_bytes();
    let mut out = [0u8; N];
    let (pairs, _) = bytes.as_chunks::<2>();
    for (idx, chunk) in pairs.iter().enumerate() {
        let hi = hex_nibble(chunk[0]).ok_or_else(|| {
            SealerError::witness_unavailable("hex encoding contains invalid character")
        })?;
        let lo = hex_nibble(chunk[1]).ok_or_else(|| {
            SealerError::witness_unavailable("hex encoding contains invalid character")
        })?;
        out[idx] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Bounded refusal payload emitted by `fquarry-sealer`.
///
/// Never embeds raw sealed truth, seed bytes, or secret keys in `message` or `detail`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealerRefusal {
    pub code: String,
    pub exit_code: u8,
    pub reason: String,
    pub message: String,
    pub next_actions: Vec<NextAction>,
}

/// Typed error for all `fquarry-sealer` operations.
///
/// Every M0 `FQUARRY-REF-601`, `604`, and `605` error binds its M0 remedy
/// `fquarry robot-docs refusal <code>` (INV-SURF-11, §32.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealerError {
    code: &'static str,
    exit_code: u8,
    reason: &'static str,
    message: String,
}

impl SealerError {
    fn new(
        code: &'static str,
        exit_code: u8,
        reason: &'static str,
        message: impl AsRef<str>,
    ) -> Self {
        Self {
            code,
            exit_code,
            reason,
            message: message.as_ref().chars().take(512).collect(),
        }
    }

    /// Artifact requesting host imports or carrying an unregistered interpreter/schema digest.
    pub fn confirmation_ineligible(reason: &'static str, message: impl AsRef<str>) -> Self {
        Self::new(FQUARRY_REF_601, 8, reason, message)
    }

    /// Unauthorized principal, wrong UID, wrong signer, or denied sealed-truth access.
    pub fn sealed_truth_denied(reason: &'static str, message: impl AsRef<str>) -> Self {
        Self::new(FQUARRY_REF_604, 7, reason, message)
    }

    /// Missing seal, missing/invalid terminal witness, truncated roster, or custody failure.
    pub fn witness_unavailable(message: impl AsRef<str>) -> Self {
        Self::new(FQUARRY_REF_605, 8, "seal_or_witness_unavailable", message)
    }

    /// Foundation filesystem / socket I/O error outside authorization denial.
    pub fn io(message: impl AsRef<str>) -> Self {
        Self::new("FQUARRY-REF-235", 5, "foundation_io", message)
    }

    /// CLI usage error (exit 2).
    pub fn usage(message: impl AsRef<str>) -> Self {
        Self::new("FQUARRY-REF-492", 2, "cli_usage", message)
    }

    pub const fn code(&self) -> &'static str {
        self.code
    }

    pub const fn exit_code(&self) -> u8 {
        self.exit_code
    }

    pub const fn reason(&self) -> &'static str {
        self.reason
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// M0 remedy action for this refusal (`fquarry robot-docs refusal <code>`, INV-SURF-11).
    pub fn m0_next_actions(&self) -> Vec<NextAction> {
        RefusalCode::from_code_str(self.code)
            .map(|c| vec![robot_docs_next_action(c)])
            .unwrap_or_default()
    }

    /// Project to a wire-safe `SealerRefusal` with M0 `next_actions` and zero secret bytes.
    pub fn to_refusal(&self) -> SealerRefusal {
        SealerRefusal {
            code: self.code.to_owned(),
            exit_code: self.exit_code,
            reason: self.reason.to_owned(),
            message: self.message.clone(),
            next_actions: self.m0_next_actions(),
        }
    }
}

impl fmt::Display for SealerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}, {}): {}",
            self.code, self.exit_code, self.reason, self.message
        )
    }
}

impl std::error::Error for SealerError {}
