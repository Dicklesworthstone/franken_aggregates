//! `fquarry-ingest` — Dialect-governed quarantine, CAS adoption, typed measurement lineage
//! (`KA-AGG-33`), synthetic partition, and `FMT-CORPUS-1` MVC-0 compilation in the isolated
//! `ingest/` Cargo closure (`BD-019.03`, `ADR-DATA-04..06`, `INV-DATA-3..6`).
//!
//! Boundary: depends only on `fquarry-mirror` (same closure) and `fquarry-wire` (leaf wire
//! interchange). Never links `fquarry-core`, `fquarry-ledger`, `fquarry-runtime`, or `asupersync`.

#![forbid(unsafe_code)]

pub mod adopt;
pub mod cas_adopt;
pub mod corpus;
pub mod dialect;
pub mod lineage;
pub mod margins;
pub mod quarantine;
pub mod stage;
pub mod worker;

use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::pdf_table::PdfMarginReport;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// Canonical refusal codes owned or enforced by `fquarry-ingest` (§38.6).
pub const FQUARRY_REF_251: &str = "FQUARRY-REF-251";
pub const FQUARRY_REF_252: &str = "FQUARRY-REF-252";
pub const FQUARRY_REF_254: &str = "FQUARRY-REF-254";
pub const FQUARRY_REF_259: &str = "FQUARRY-REF-259";
pub const FQUARRY_REF_260: &str = "FQUARRY-REF-260";
pub const FQUARRY_REF_261: &str = "FQUARRY-REF-261";
pub const FQUARRY_REF_265: &str = "FQUARRY-REF-265";
pub const FQUARRY_REF_267: &str = "FQUARRY-REF-267";
pub const FQUARRY_REF_270: &str = "FQUARRY-REF-270";

/// Typed refusal emitted by `fquarry-ingest` guards (`G-DATA-QUAR`, `G-DATA-MIRROR`,
/// `G-DATA-CIRC`, `G-DATA-SYNTH`, `G-DATA-CONF`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IngestError {
    pub code: String,
    pub exit_code: u8,
    pub guard: Box<str>,
    pub reason: String,
    pub message: Box<str>,
    pub fix_cmd: Box<str>,
    /// Which printed totals a refused PDF table contradicts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margins: Option<Box<PdfMarginReport>>,
}

impl IngestError {
    pub fn new(
        code: &'static str,
        exit_code: u8,
        guard: &'static str,
        reason: impl Into<String>,
        message: impl Into<String>,
        fix_cmd: impl Into<String>,
    ) -> Self {
        Self {
            code: code.to_owned(),
            exit_code,
            guard: guard.into(),
            reason: reason.into(),
            message: message.into().into_boxed_str(),
            fix_cmd: fix_cmd.into().into_boxed_str(),
            margins: None,
        }
    }
}

impl fmt::Display for IngestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}, {}, {}): {}",
            self.code, self.exit_code, self.guard, self.reason, self.message
        )
    }
}

impl std::error::Error for IngestError {}

/// Compute canonical lowercase 64-hex SHA-256 `WireDigest`.
pub fn sha256_wire_digest(bytes: &[u8]) -> WireDigest {
    let mut h = Sha256::new();
    h.update(bytes);
    let hex_str = hex::encode(h.finalize());
    WireDigest::parse_hex(&hex_str).expect("SHA-256 produces 64 lowercase hex chars")
}
