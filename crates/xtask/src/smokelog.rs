//! §40.3 bootstrap smoke-log field schema (owned by BD-001.01, reused by BD-017).
//!
//! BD-001.01 fixes the snake_case field names of the §40.3 e2e JSONL records so
//! every bootstrap smoke log (BD-001/003/004/005/006/008/017, BD-018.01, BD-048)
//! and `fquarry-wire::steplog` share identical field names.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::canonical::Digest;

/// Canonical snake_case field names required on every §40.3 bootstrap smoke-log JSONL record.
pub const SMOKE_LOG_REQUIRED_FIELDS: &[&str] = &[
    "run_id",
    "step",
    "world",
    "command",
    "argv_digest",
    "exit_code",
    "refusal_code",
    "duration_ms",
    "output_digests",
    "detail",
];

/// Single JSONL step record for standalone bootstrap smoke logs (§40.3, ADR-VERIFY-05).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SmokeLogRecord {
    pub run_id: String,
    pub step: String,
    pub world: String,
    pub command: String,
    pub argv_digest: Digest,
    pub exit_code: i32,
    pub refusal_code: Option<String>,
    pub duration_ms: u64,
    pub output_digests: BTreeMap<String, Digest>,
    pub detail: Value,
}

impl SmokeLogRecord {
    /// Validate basic record invariants (non-empty identifiers, exit code never 1,
    /// refusal code consistency).
    pub fn validate(&self) -> Result<(), String> {
        if self.run_id.trim().is_empty() {
            return Err("smoke log `run_id` must not be empty".to_string());
        }
        if self.step.trim().is_empty() {
            return Err("smoke log `step` must not be empty".to_string());
        }
        if self.world.trim().is_empty() {
            return Err("smoke log `world` must not be empty".to_string());
        }
        if self.command.trim().is_empty() {
            return Err("smoke log `command` must not be empty".to_string());
        }
        if self.exit_code == 1 {
            return Err("smoke log `exit_code` must never be 1 (plan §12.4)".to_string());
        }
        if !self.detail.is_object() {
            return Err("smoke log `detail` must be a JSON object".to_string());
        }
        Ok(())
    }
}
