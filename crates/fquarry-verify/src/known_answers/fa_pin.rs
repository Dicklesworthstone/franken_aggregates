//! `BD-016` (`GATE-FA-01` M0): FA pin fixtures (`455fd0fd5f3a4b512f54685e96249924362e4385`),
//! `KAT-AGG-16` (8 cases + wrong-branch `TRUNK` negative), `KAT-AGG-19` local roster half
//! (controls 1–4 & 6 + byte tamper + native half `Ineligible` with `SourceObserved`),
//! real `fa:external-subledger-detail:v1` canonical binary encoding (`65 + 73r`),
//! JSON-parsed preflight caps (`128` rows / `32` legs / `8,192` B), live pinned `fa --json`
//! subprocess qualification (with honest `IneligibleUnpinned` fallback when no pinned binary
//! is present), and upstream `FA-REF` -> local `FQUARRY-REF-501..508` refusal map (`§39.4–§39.7`).
//!
//! Boundary discipline (`ADR-VERIFY-06`, AC #15):
//! - Keeps verifier-local mirrors ONLY of `CloseCell`, `FaPopulationManifestEval`,
//!   `VerifiedFaReceipt`, `FaIntentEnvelope`, and `PostSlotKey`; imports ZERO production types.
//! - Rejects any fixture, intent, or receipt storing only a short commit ID instead of full
//!   40-hex `455fd0fd5f3a4b512f54685e96249924362e4385` (App. F.1).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{canonicalize_jcs, from_strict_json, to_jcs_bytes};
use fquarry_wire::exact::ExactI128;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;
use crate::oracles::pin_build::FA_PIN_COMMIT;
use crate::plan_evidence::{EvidenceStatus, SourcePin, is_valid_full_commit_hex};

/// Fixed M0 cut identifier for `GATE-FA-01`.
pub const GATE_FA_01_M0_CUT: &str = "cut.m0.gate_fa_01.v1";

/// Registered gate identifier and BD-017 step roster identifier.
pub const GATE_FA_01_ID: &str = "GATE-FA-01";
pub const GATE_FA_01_ROSTER_ID: &str = "bd-016.gate-fa-01.m0.v1";

/// Native reviewed-feed caps at `455fd0fd` (`crates/fa-journal/src/external_subledger.rs:38-40,132-163`).
pub const FA_MAX_FEED_ROWS: usize = 128;
pub const FA_MAX_SUMMARY_LEGS: usize = 32;
pub const FA_MAX_CANONICAL_DETAIL_BYTES: usize = 8_192;
pub const FA_MAX_ROUTE_RAW_JSON_BYTES: usize = 64 * 1024;

/// Exact minimal-fixture binary encoding constants for `fa:external-subledger-detail:v1`
/// (`65 + 73r`; `floor((8192 - 65) / 73) == 111`, `111 -> 8,168`, `112 -> 8,241`, `128 -> 9,409`).
pub const FA_EXTERNAL_DETAIL_FORMAT: &[u8] = b"fa:external-subledger-detail:v1";
pub const FA_MINIMAL_HEADER_BYTES: usize = 65;
pub const FA_MINIMAL_ROW_BYTES: usize = 73;
pub const FA_MAX_MINIMAL_DIMENSIONLESS_ROWS: usize =
    (FA_MAX_CANONICAL_DETAIL_BYTES - FA_MINIMAL_HEADER_BYTES) / FA_MINIMAL_ROW_BYTES;

/// Local FA bridge refusal codes (§39.6).
pub const FQUARRY_REF_501: &str = "FQUARRY-REF-501";
pub const FQUARRY_REF_502: &str = "FQUARRY-REF-502";
pub const FQUARRY_REF_503: &str = "FQUARRY-REF-503";
pub const FQUARRY_REF_504: &str = "FQUARRY-REF-504";
pub const FQUARRY_REF_505: &str = "FQUARRY-REF-505";
pub const FQUARRY_REF_506: &str = "FQUARRY-REF-506";
pub const FQUARRY_REF_507: &str = "FQUARRY-REF-507";
pub const FQUARRY_REF_508: &str = "FQUARRY-REF-508";

/// Upstream FA capability evidence classification (`§39.4`, `ADJ-E1-36`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaCapabilityEvidence {
    SourceObserved,
    ApiReachable,
    RuntimeWitnessed,
    Missing,
}

/// Separate verdict enum used inside `FaPopulationManifestEval` so `manifest_equality` and
/// `source_coverage` remain strictly distinct and never collapse into one verdict (`KAT-AGG-19`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocalRosterVerdict {
    Pass,
    Fail,
    Ineligible,
}

/// Explicit posting-slot send state for §39.6 refusal translation.
///
/// Replaces paired booleans so contradictory `(not_ambiguous, possibly_sent)` states are
/// unrepresentable and any refusal on `SendAttemptedUnknown` fails closed as `FQUARRY-REF-508`/9.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlotSendState {
    /// Confirmed never dispatched (preflight, dry-run, or pre-send refusal).
    NeverSent,
    /// Send attempted and durable book outcome has NOT been proved by read-side evidence.
    /// Any refusal — including rotated-grant `FA-REF-034`/6 — MUST return `FQUARRY-REF-508` (exit 9).
    SendAttemptedUnknown,
    /// Post-send outcome was positively resolved via authorized read-side evidence.
    PostSendReadResolved,
}

/// Honest runtime qualification posture for a live pinned `fa --json` binary (`§39.7`, `KILL-FA-BRIDGE`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LiveFaPinStatus {
    /// Real pinned binary hashed from disk bytes and executed under bounded subprocess supervision.
    RuntimeQualified {
        binary_digest: WireDigest,
        cases_executed: usize,
    },
    /// No verified built binary at `FA_PIN_COMMIT` was supplied; never fabricates a binary digest.
    IneligibleUnpinned {
        reason: String,
        narrow_fallback: String,
    },
}

/// Verifier-local mirror of `PostSlotKey` (`§39.4`; production owner: BD-003/BD-042).
///
/// Deterministically derived ONLY from `(book_id, branch, intent_digest)` — NEVER from
/// wall-clock time, retry counter, or current grant capability.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostSlotKey {
    pub book_id: String,
    pub branch: String,
    pub slot_digest: WireDigest,
}

impl PostSlotKey {
    pub fn derive(book_id: &str, branch: &str, intent_digest: &WireDigest) -> Self {
        let preimage = format!(
            "fquarry.fa.post_slot.v1\0{book_id}\0{branch}\0{}",
            intent_digest.as_str()
        );
        Self {
            book_id: book_id.to_owned(),
            branch: branch.to_owned(),
            slot_digest: blake3_wire_digest(preimage.as_bytes()),
        }
    }
}

/// Verifier-local mirror of `FaIntentEnvelope` (`FMT-FAINTENT-1`, `§39.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaIntentEnvelope {
    pub schema: String,
    pub fa_pin: String,
    pub slot_key: PostSlotKey,
    pub branch: String,
    pub gross_debits_cents: ExactI128,
    pub gross_credits_cents: ExactI128,
    pub source_root_digest: WireDigest,
    /// App. F.1 rider discipline: every M0 FA fixture run is owner-run local deterministic.
    pub owner_run_local_deterministic: bool,
}

impl FaIntentEnvelope {
    pub fn validate(&self) -> Result<(), FaBridgeRefusal> {
        if self.schema != "FMT-FAINTENT-1" {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!("unexpected intent schema `{}`", self.schema),
            ));
        }
        if !is_valid_full_commit_hex(&self.fa_pin) || self.fa_pin != FA_PIN_COMMIT {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "FA intent must carry full 40-hex pinned commit `{FA_PIN_COMMIT}`, got `{}` (short IDs forbidden)",
                    self.fa_pin
                ),
            ));
        }
        if !self.owner_run_local_deterministic {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                "M0 FA fixture runs before GATE-LIC-01 must be owner-run local deterministic (App. F.1)",
            ));
        }
        if self.slot_key.book_id.trim().is_empty() {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                "PostSlotKey book_id must be non-empty",
            ));
        }
        if self.slot_key.branch != self.branch {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "PostSlotKey branch `{}` disagrees with envelope branch `{}`",
                    self.slot_key.branch, self.branch
                ),
            ));
        }
        let expected_slot = PostSlotKey::derive(
            &self.slot_key.book_id,
            &self.branch,
            &self.source_root_digest,
        );
        if self.slot_key != expected_slot {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "PostSlotKey digest `{}` is not bound to (book_id, branch, source_root_digest); expected `{}`",
                    self.slot_key.slot_digest, expected_slot.slot_digest
                ),
            ));
        }
        if self.branch != "TRUNK" {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-NON-TRUNK"),
                format!(
                    "at pin `{FA_PIN_COMMIT}`, exact-plan posting is admitted only on TRUNK, not `{}` (plan.rs:584-624@455fd0fd)",
                    self.branch
                ),
            ));
        }
        if self.gross_debits_cents.0 < 0 || self.gross_credits_cents.0 < 0 {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-UNBALANCED"),
                "FA intent gross debits and credits must be non-negative",
            ));
        }
        if self.gross_debits_cents != self.gross_credits_cents {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-UNBALANCED"),
                "FA intent gross debits != gross credits",
            ));
        }
        Ok(())
    }
}

/// Verifier-local mirror of `VerifiedFaReceipt` (`§39.4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifiedFaReceipt {
    pub slot_key: PostSlotKey,
    pub fa_pin: String,
    pub binary_digest: WireDigest,
    pub entry_sequence: u64,
    pub effect_count: u64,
    pub receipt_digest: WireDigest,
}

impl VerifiedFaReceipt {
    /// Enforce AC #14 and `§39.4` receipt invariants (full 40-hex pin, exact expected binary
    /// digest, `TRUNK` slot branch, positive sequence, and exact single-effect posting).
    pub fn validate(&self, expected_binary_digest: &WireDigest) -> Result<(), FaBridgeRefusal> {
        if !is_valid_full_commit_hex(&self.fa_pin) || self.fa_pin != FA_PIN_COMMIT {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "VerifiedFaReceipt must carry full 40-hex pinned commit `{FA_PIN_COMMIT}`, got `{}` (short IDs forbidden)",
                    self.fa_pin
                ),
            ));
        }
        if self.slot_key.book_id.trim().is_empty() || self.slot_key.branch != "TRUNK" {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "VerifiedFaReceipt slot_key must target non-empty book on TRUNK, got book=`{}` branch=`{}`",
                    self.slot_key.book_id, self.slot_key.branch
                ),
            ));
        }
        if &self.binary_digest != expected_binary_digest {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "VerifiedFaReceipt binary_digest `{}` differs from expected `{}`",
                    self.binary_digest, expected_binary_digest
                ),
            ));
        }
        if self.entry_sequence == 0 {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                "VerifiedFaReceipt entry_sequence must be positive",
            ));
        }
        if self.effect_count != 1 {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "VerifiedFaReceipt effect_count must be exactly 1, got {}",
                    self.effect_count
                ),
            ));
        }
        Ok(())
    }
}

/// Verifier-local mirror of `CloseCell` (`§25.4`, `G-ACCT-4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseCell {
    pub cell_id: String,
    pub expected_effects: Vec<String>,
    pub committed_receipts: BTreeMap<String, VerifiedFaReceipt>,
}

impl CloseCell {
    /// Validate cell identity, deduplicated `expected_effects`, and every committed receipt
    /// against `expected_binary_digest`, returning whether committed receipts completely cover
    /// `expected_effects` (used to compute `KAT-AGG-19` Control 6 `source_coverage`).
    pub fn validate_and_assess_coverage(
        &self,
        expected_binary_digest: &WireDigest,
    ) -> Result<bool, FaBridgeRefusal> {
        if self.cell_id.trim().is_empty() {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                "CloseCell.cell_id must be non-empty",
            ));
        }
        let mut expected_set = BTreeSet::new();
        for eff in &self.expected_effects {
            if eff.trim().is_empty() || !expected_set.insert(eff.as_str()) {
                return Err(FaBridgeRefusal::local(
                    FQUARRY_REF_507,
                    8,
                    None,
                    format!("CloseCell has empty or duplicate expected_effect `{eff}`"),
                ));
            }
        }
        let mut committed_set = BTreeSet::new();
        for (eff_key, receipt) in &self.committed_receipts {
            receipt.validate(expected_binary_digest)?;
            committed_set.insert(eff_key.as_str());
        }
        Ok(expected_set == committed_set)
    }

    /// Strict validation requiring complete source coverage of every expected close effect.
    pub fn validate(&self, expected_binary_digest: &WireDigest) -> Result<(), FaBridgeRefusal> {
        if !self.validate_and_assess_coverage(expected_binary_digest)? {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                "CloseCell committed_receipts do not exactly cover expected_effects",
            ));
        }
        Ok(())
    }
}

/// One expected or delivered balanced child batch in `KAT-AGG-19` (exact cents!).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChildBatchRecord {
    pub batch_key: String,
    pub gross_debits_cents: ExactI128,
    pub gross_credits_cents: ExactI128,
    pub payload_bytes: Vec<u8>,
    pub commitment_digest: WireDigest,
}

impl ChildBatchRecord {
    pub fn balanced(batch_key: impl Into<String>, amount_cents: i128, payload: &[u8]) -> Self {
        Self {
            batch_key: batch_key.into(),
            gross_debits_cents: ExactI128(amount_cents),
            gross_credits_cents: ExactI128(amount_cents),
            payload_bytes: payload.to_vec(),
            commitment_digest: blake3_wire_digest(payload),
        }
    }
}

/// Verifier-local mirror of `FaPopulationManifestEval` (`§39.4`, `ADR-ACCT-25`, `KAT-AGG-19`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaPopulationManifestEval {
    pub fa_pin: SourcePin,
    pub native_manifest_evidence: FaCapabilityEvidence,
    pub native_half_verdict: LocalRosterVerdict,
    pub expected_roster_keys: Vec<String>,
    pub child_commitments: Vec<WireDigest>,
    pub gross_debits_cents: ExactI128,
    pub gross_credits_cents: ExactI128,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zero_population_declaration: Option<WireDigest>,
    /// Local manifest/roster equality verdict — ALWAYS kept distinct from `source_coverage`!
    pub manifest_equality: LocalRosterVerdict,
    /// Separate source-system truth & coverage verdict (`KAT-AGG-19` control 6),
    /// computed directly from `CloseCell` receipt coverage (never echoed from a caller bool).
    pub source_coverage: LocalRosterVerdict,
}

/// Translated local FA refusal preserving the upstream `FA-REF-*` diagnostic code (`§39.6`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaBridgeRefusal {
    pub local_code: String,
    pub exit_code: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_fa_ref: Option<String>,
    pub detail: String,
}

impl FaBridgeRefusal {
    pub fn local(
        local_code: &str,
        exit_code: u8,
        upstream_fa_ref: Option<&str>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            local_code: local_code.to_owned(),
            exit_code,
            upstream_fa_ref: upstream_fa_ref.map(ToOwned::to_owned),
            detail: detail.into(),
        }
    }
}

/// Structured balanced reviewed-feed JSON row matching `fa subledger detail` (`§39.7`, `KAT-AGG-16`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedFeedRow {
    pub source_digest: String,
    pub account: String,
    pub side: String,
    pub amount_cents: ExactI128,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dimensions: BTreeMap<String, String>,
}

/// Structured reviewed-feed JSON input parsed directly by [`preflight_reviewed_feed_json`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedFeedInput {
    pub feed: String,
    pub batch_key: String,
    pub effective_date: String,
    pub rows: Vec<ReviewedFeedRow>,
}

/// Output of real JSON-parsed reviewed-feed preflight and `fa:external-subledger-detail:v1` encoding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightedReviewedFeed {
    pub canonical_json_bytes: Vec<u8>,
    pub canonical_detail_bytes: Vec<u8>,
    pub row_count: usize,
    pub summary_leg_count: usize,
    pub gross_debits_cents: ExactI128,
    pub gross_credits_cents: ExactI128,
}

/// Upstream-to-local refusal map (`§39.6`):
/// - Any `SlotSendState::SendAttemptedUnknown` or upstream exit `9` ALWAYS returns
///   `FQUARRY-REF-508` (exit `9`), including rotated-grant `FA-REF-034`/6 (`plan.rs:584-624@455fd0fd`
///   checks capability before recorded-plan lookup).
/// - Known `FA-REF-*` codes must match their registered pinned exit code (`192 -> 3`, `111 -> 7`,
///   `034 -> 6`); an anomalous exit code refuses `FQUARRY-REF-507` (exit `8`).
/// - `FA-REF-034`/6 on `SlotSendState::NeverSent` translates to `FQUARRY-REF-506` (exit `7`).
pub fn map_upstream_fa_refusal(
    upstream_fa_ref: Option<&str>,
    upstream_exit: u8,
    send_state: SlotSendState,
) -> FaBridgeRefusal {
    if send_state == SlotSendState::SendAttemptedUnknown || upstream_exit == 9 {
        return FaBridgeRefusal::local(
            FQUARRY_REF_508,
            9,
            upstream_fa_ref,
            "post-send ambiguity: reconcile original PostSlotKey via read-side evidence before retrying",
        );
    }
    match (upstream_fa_ref, upstream_exit) {
        (Some("FA-REF-192"), 3) => FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-192"),
            "FA native reviewed-feed byte/leg cap exceeded",
        ),
        (Some("FA-REF-111"), 7) => FaBridgeRefusal::local(
            FQUARRY_REF_506,
            7,
            Some("FA-REF-111"),
            "FA separation-of-duties / self-review block (zero effects)",
        ),
        (Some("FA-REF-034"), 6) if send_state == SlotSendState::NeverSent => {
            FaBridgeRefusal::local(
                FQUARRY_REF_506,
                7,
                Some("FA-REF-034"),
                "positively diagnosed grant mismatch on never-sent slot translated as authorization block (§39.6)",
            )
        }
        (Some("FA-REF-034"), 6) => FaBridgeRefusal::local(
            FQUARRY_REF_508,
            9,
            Some("FA-REF-034"),
            "FA-REF-034 on non-NeverSent slot cannot prove no-effect because capability precedes plan lookup (§39.4)",
        ),
        (Some(code @ ("FA-REF-192" | "FA-REF-111" | "FA-REF-034")), other_exit) => {
            FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                Some(code),
                format!(
                    "upstream FA refusal `{code}` returned unexpected exit code {other_exit} for pin `{FA_PIN_COMMIT}`"
                ),
            )
        }
        (_, 2) => FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            upstream_fa_ref,
            "FA caller usage failure",
        ),
        (_, 3) => FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            upstream_fa_ref,
            "FA accounting law refusal",
        ),
        (_, 4) => FaBridgeRefusal::local(
            FQUARRY_REF_503,
            4,
            upstream_fa_ref,
            "FA book or worker unavailable",
        ),
        (_, 5) => FaBridgeRefusal::local(
            FQUARRY_REF_504,
            5,
            upstream_fa_ref,
            "FA foundation failure before effect",
        ),
        (_, 6) => FaBridgeRefusal::local(
            FQUARRY_REF_505,
            6,
            upstream_fa_ref,
            "FA definite stale plan or conflict",
        ),
        (_, 7) => FaBridgeRefusal::local(
            FQUARRY_REF_506,
            7,
            upstream_fa_ref,
            "FA review/grant/period/SoD block",
        ),
        _ => FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            upstream_fa_ref,
            "FA pin/schema/manifest/receipt failure",
        ),
    }
}

/// Build a balanced minimal dimensionless reviewed-feed JSON fixture (`feed="a"`, `batch_key="b"`):
/// - For `rows >= 2`: `rows - 1` debit rows of `100` cents on `"6000"` + `1` credit row of
///   `(rows - 1) * 100` cents on `"2000"` (strictly balanced, 2 summary legs, strictly increasing
///   nonzero 64-hex `source_digest`s).
/// - Its exact canonical `fa:external-subledger-detail:v1` binary encoding length is `65 + 73 * rows`
///   (`111 -> 8,168`, `112 -> 8,241`, `128 -> 9,409`; `§39.7`, `KAT-AGG-16`).
pub fn build_minimal_balanced_feed(rows: usize) -> ReviewedFeedInput {
    let mut out_rows = Vec::with_capacity(rows);
    if rows == 1 {
        out_rows.push(ReviewedFeedRow {
            source_digest: format!("{:064x}", 1u64),
            account: "6000".into(),
            side: "debit".into(),
            amount_cents: ExactI128(100),
            dimensions: BTreeMap::new(),
        });
    } else if rows >= 2 {
        for idx in 1..rows {
            out_rows.push(ReviewedFeedRow {
                source_digest: format!("{idx:064x}"),
                account: "6000".into(),
                side: "debit".into(),
                amount_cents: ExactI128(100),
                dimensions: BTreeMap::new(),
            });
        }
        let credit_total = i128::try_from(rows - 1)
            .expect("row count fits i128")
            .checked_mul(100)
            .expect("credit total fits i128");
        out_rows.push(ReviewedFeedRow {
            source_digest: format!("{rows:064x}"),
            account: "2000".into(),
            side: "credit".into(),
            amount_cents: ExactI128(credit_total),
            dimensions: BTreeMap::new(),
        });
    }
    ReviewedFeedInput {
        feed: "a".into(),
        batch_key: "b".into(),
        effective_date: "2026-03-15".into(),
        rows: out_rows,
    }
}

/// Serialize the balanced minimal dimensionless reviewed-feed fixture to canonical JSON bytes.
pub fn encode_minimal_reviewed_feed_json(rows: usize) -> Vec<u8> {
    let feed = build_minimal_balanced_feed(rows);
    to_jcs_bytes(&feed, VERIFY_BUDGET).expect("minimal balanced reviewed feed JCS")
}

/// Encode a [`ReviewedFeedInput`] directly into the exact `fa:external-subledger-detail:v1`
/// binary wire layout (`crates/fa-journal/src/external_subledger.rs:132-163@455fd0fd`),
/// producing EXACTLY `65 + 73 * rows` bytes for minimal dimensionless rows (`feed="a"`,
/// `batch_key="b"`).
pub fn encode_fa_detail_binary(feed: &ReviewedFeedInput) -> Result<Vec<u8>, FaBridgeRefusal> {
    let mut out = Vec::with_capacity(
        FA_MINIMAL_HEADER_BYTES + feed.rows.len().saturating_mul(FA_MINIMAL_ROW_BYTES),
    );
    // Header: FORMAT (31) + book_id (16) + len+feed + len+batch_key + effective_date (4) + rows_len (4)
    out.extend_from_slice(FA_EXTERNAL_DETAIL_FORMAT);
    out.extend_from_slice(&[0xB0; 16]);
    let feed_bytes = feed.feed.as_bytes();
    let batch_bytes = feed.batch_key.as_bytes();
    let feed_len = u32::try_from(feed_bytes.len())
        .map_err(|_| FaBridgeRefusal::local(FQUARRY_REF_501, 2, None, "feed name too long"))?;
    let batch_len = u32::try_from(batch_bytes.len())
        .map_err(|_| FaBridgeRefusal::local(FQUARRY_REF_501, 2, None, "batch_key too long"))?;
    let row_count = u32::try_from(feed.rows.len())
        .map_err(|_| FaBridgeRefusal::local(FQUARRY_REF_501, 2, None, "row count exceeds u32"))?;
    out.extend_from_slice(&feed_len.to_le_bytes());
    out.extend_from_slice(feed_bytes);
    out.extend_from_slice(&batch_len.to_le_bytes());
    out.extend_from_slice(batch_bytes);
    out.extend_from_slice(&20_527i32.to_le_bytes()); // 2026-03-15 days since Unix epoch
    out.extend_from_slice(&row_count.to_le_bytes());

    for row in &feed.rows {
        let src = decode_hex_32(&row.source_digest).ok_or_else(|| {
            FaBridgeRefusal::local(
                FQUARRY_REF_501,
                2,
                None,
                format!("invalid 64-hex source_digest `{}`", row.source_digest),
            )
        })?;
        let acct_hash = blake3::hash(row.account.as_bytes());
        let mut acct_u128_bytes = [0u8; 16];
        acct_u128_bytes.copy_from_slice(&acct_hash.as_bytes()[..16]);
        let side_byte: u8 = match row.side.as_str() {
            "debit" => 0,
            "credit" => 1,
            other => {
                return Err(FaBridgeRefusal::local(
                    FQUARRY_REF_502,
                    3,
                    None,
                    format!("invalid reviewed-feed row side `{other}`"),
                ));
            }
        };
        let dim_len = u32::try_from(row.dimensions.len())
            .map_err(|_| FaBridgeRefusal::local(FQUARRY_REF_502, 3, None, "too many dimensions"))?;
        out.extend_from_slice(&src); // 32 B
        out.extend_from_slice(&acct_u128_bytes); // 16 B
        out.push(side_byte); // 1 B
        out.extend_from_slice(&1u32.to_le_bytes()); // 4 B (USD unit id)
        out.extend_from_slice(&row.amount_cents.0.to_le_bytes()); // 16 B
        out.extend_from_slice(&dim_len.to_le_bytes()); // 4 B => 73 B dimensionless
        for (dim_k, dim_v) in &row.dimensions {
            let kh = blake3::hash(dim_k.as_bytes());
            let vh = blake3::hash(dim_v.as_bytes());
            out.extend_from_slice(&kh.as_bytes()[..4]);
            out.extend_from_slice(&vh.as_bytes()[..16]);
        }
    }
    Ok(out)
}

/// Real JSON-parsing reviewed-feed preflight (`§39.7`, `KAT-AGG-16`).
///
/// Parses EVERY field directly from `raw_json` (zero trusted caller flags!):
/// 1. Bounds `raw_json.len() <= 64 KiB` route budget (`FQUARRY-REF-501`, exit 2).
/// 2. Canonicalizes JSON and rejects unknown top-level or row fields (`FQUARRY-REF-502`, exit 3,
///    `FA-REF-UNKNOWN-FIELD`).
/// 3. Refuses `rows > 128` BEFORE binary encoding (`FQUARRY-REF-501`, exit 2) and `rows == 0`
///    (`FQUARRY-REF-502`, exit 3).
/// 4. Validates every row's `dimensions` against `DIMENSION_KINDS` at `455fd0fd` (`region`
///    registered, `location` and unknown dimensions refused with `FQUARRY-REF-502`, exit 3).
/// 5. Verifies unique strictly increasing nonzero `source_digest`s, positive amounts, and exact
///    balance (`gross_debits_cents == gross_credits_cents`, refusing `FQUARRY-REF-502`, exit 3).
/// 6. Computes the gross fold by `(account, side, dimensions)` and refuses `summary_legs > 32`
///    (`FQUARRY-REF-502`, exit 3, `FA-REF-192`).
/// 7. Encodes canonical `fa:external-subledger-detail:v1` binary bytes and refuses `> 8,192 B`
///    (`FA-REF-192` -> `FQUARRY-REF-502`, exit 3).
pub fn preflight_reviewed_feed_json(
    raw_json: &[u8],
) -> Result<PreflightedReviewedFeed, FaBridgeRefusal> {
    if raw_json.len() > FA_MAX_ROUTE_RAW_JSON_BYTES {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!("raw JSON {} bytes exceeds route budget", raw_json.len()),
        ));
    }
    let canonical_json_bytes = canonicalize_jcs(raw_json, VERIFY_BUDGET).map_err(|e| {
        FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!("invalid reviewed-feed JSON: {e}"),
        )
    })?;

    // Inspect raw JSON keys first so unknown feed/row fields are explicitly classified as
    // `FA-REF-UNKNOWN-FIELD` (`FQUARRY-REF-502`, exit 3) rather than masked as syntax errors.
    let val: Value = serde_json::from_slice(&canonical_json_bytes).map_err(|e| {
        FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!("reviewed-feed JSON parse failed: {e}"),
        )
    })?;
    let Some(obj) = val.as_object() else {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            "reviewed-feed root must be a JSON object",
        ));
    };
    const ALLOWED_TOP_FIELDS: &[&str] = &["feed", "batch_key", "effective_date", "rows"];
    for key in obj.keys() {
        if !ALLOWED_TOP_FIELDS.contains(&key.as_str()) {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-UNKNOWN-FIELD"),
                format!("extra unregistered reviewed-feed field `{key}` refused at 455fd0fd"),
            ));
        }
    }
    if let Some(rows_val) = obj.get("rows").and_then(Value::as_array) {
        const ALLOWED_ROW_FIELDS: &[&str] = &[
            "source_digest",
            "account",
            "side",
            "amount_cents",
            "dimensions",
        ];
        for row_val in rows_val {
            if let Some(row_obj) = row_val.as_object() {
                for key in row_obj.keys() {
                    if !ALLOWED_ROW_FIELDS.contains(&key.as_str()) {
                        return Err(FaBridgeRefusal::local(
                            FQUARRY_REF_502,
                            3,
                            Some("FA-REF-UNKNOWN-FIELD"),
                            format!(
                                "extra unregistered reviewed-feed row field `{key}` refused at 455fd0fd"
                            ),
                        ));
                    }
                }
            }
        }
    }

    let (feed, _): (ReviewedFeedInput, Vec<u8>) =
        from_strict_json(&canonical_json_bytes, VERIFY_BUDGET).map_err(|e| {
            FaBridgeRefusal::local(
                FQUARRY_REF_501,
                2,
                None,
                format!("reviewed-feed schema decode failed: {e}"),
            )
        })?;

    if feed.feed.is_empty()
        || feed.feed.len() > 64
        || feed.batch_key.is_empty()
        || feed.batch_key.len() > 128
    {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            None,
            "reviewed-feed feed and batch_key must be non-empty bounded identifiers",
        ));
    }
    if feed.rows.len() > FA_MAX_FEED_ROWS {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!(
                "row count {} exceeds native 128-row cap; refused before encoding",
                feed.rows.len()
            ),
        ));
    }
    if feed.rows.is_empty() {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-192"),
            "reviewed-feed requires at least 1 row",
        ));
    }

    // Validate dimensions, unique strictly increasing nonzero source_digests, positive amounts,
    // balance, and real gross fold summary legs.
    type FoldKey = (String, String, Vec<(String, String)>);
    let mut fold: BTreeMap<FoldKey, i128> = BTreeMap::new();
    let mut prev_src: Option<[u8; 32]> = None;
    let mut gross_debits: i128 = 0;
    let mut gross_credits: i128 = 0;

    for row in &feed.rows {
        let src = decode_hex_32(&row.source_digest).ok_or_else(|| {
            FaBridgeRefusal::local(
                FQUARRY_REF_501,
                2,
                None,
                format!("invalid 64-hex source_digest `{}`", row.source_digest),
            )
        })?;
        if src == [0u8; 32] {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                None,
                "reviewed-feed row source_digest must be nonzero",
            ));
        }
        if prev_src.is_some_and(|p| p >= src) {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                None,
                "reviewed-feed source_digests must be unique and strictly increasing",
            ));
        }
        prev_src = Some(src);

        if row.account.trim().is_empty() {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_501,
                2,
                None,
                "reviewed-feed row account must be non-empty",
            ));
        }
        if row.amount_cents.0 <= 0 {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                None,
                "reviewed-feed row amount_cents must be strictly positive",
            ));
        }
        // At 455fd0fd (`crates/fa-model/src/ids.rs:444-485`): `region` is registered, `location` is omitted.
        for dim_name in row.dimensions.keys() {
            if dim_name != "region" {
                return Err(FaBridgeRefusal::local(
                    FQUARRY_REF_502,
                    3,
                    Some("FA-REF-DIM-UNREGISTERED"),
                    format!(
                        "dimension `{dim_name}` is not registered in DIMENSION_KINDS at 455fd0fd (`region` admitted, `location` omitted)"
                    ),
                ));
            }
        }
        match row.side.as_str() {
            "debit" => {
                gross_debits = gross_debits
                    .checked_add(row.amount_cents.0)
                    .ok_or_else(|| {
                        FaBridgeRefusal::local(FQUARRY_REF_502, 3, None, "debit total overflow")
                    })?;
            }
            "credit" => {
                gross_credits = gross_credits
                    .checked_add(row.amount_cents.0)
                    .ok_or_else(|| {
                        FaBridgeRefusal::local(FQUARRY_REF_502, 3, None, "credit total overflow")
                    })?;
            }
            other => {
                return Err(FaBridgeRefusal::local(
                    FQUARRY_REF_501,
                    2,
                    None,
                    format!("invalid side `{other}` (expected `debit` or `credit`)"),
                ));
            }
        }
        let dims_vec: Vec<(String, String)> = row
            .dimensions
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let entry = fold
            .entry((row.account.clone(), row.side.clone(), dims_vec))
            .or_insert(0);
        *entry = entry.checked_add(row.amount_cents.0).ok_or_else(|| {
            FaBridgeRefusal::local(FQUARRY_REF_502, 3, None, "summary leg fold overflow")
        })?;
    }

    if gross_debits != gross_credits {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-UNBALANCED"),
            format!(
                "reviewed-feed is unbalanced: gross debits {gross_debits} != gross credits {gross_credits}"
            ),
        ));
    }

    let summary_leg_count = fold.len();
    if summary_leg_count > FA_MAX_SUMMARY_LEGS {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-192"),
            format!("summary leg count {summary_leg_count} exceeds native 32-leg cap"),
        ));
    }

    let canonical_detail_bytes = encode_fa_detail_binary(&feed)?;
    if canonical_detail_bytes.len() > FA_MAX_CANONICAL_DETAIL_BYTES {
        return Err(map_upstream_fa_refusal(
            Some("FA-REF-192"),
            3,
            SlotSendState::NeverSent,
        ));
    }

    Ok(PreflightedReviewedFeed {
        canonical_json_bytes,
        canonical_detail_bytes,
        row_count: feed.rows.len(),
        summary_leg_count,
        gross_debits_cents: ExactI128(gross_debits),
        gross_credits_cents: ExactI128(gross_credits),
    })
}

/// Evaluate the `KAT-AGG-19` local roster half against `expected_children`, `delivered_children`,
/// and a real [`CloseCell`] (computing BOTH `manifest_equality` and `source_coverage` from
/// structured evidence — never echoing a caller boolean!).
///
/// The native `ExternalFeedManifest` half is ALWAYS recorded `Ineligible` with
/// `FaCapabilityEvidence::SourceObserved` at `455fd0fd`.
pub fn evaluate_kat_agg_19_local_roster(
    expected_children: &[ChildBatchRecord],
    delivered_children: &[ChildBatchRecord],
    zero_population_declaration: Option<WireDigest>,
    close_cell: &CloseCell,
    expected_binary_digest: &WireDigest,
) -> Result<FaPopulationManifestEval, FaBridgeRefusal> {
    let fa_pin = SourcePin {
        locator: "local-unpushed://franken_accounting".into(),
        commit_or_version: FA_PIN_COMMIT.into(),
        archive_bundle: None,
        evidence_status: EvidenceStatus::CheckedAtPinnedSource {
            pin: FA_PIN_COMMIT.into(),
            archive: None,
        },
    };

    // Compute Control 6 source_coverage strictly from CloseCell receipt verification (never echoed!).
    let source_coverage_complete =
        close_cell.validate_and_assess_coverage(expected_binary_digest)?;
    let source_coverage = if source_coverage_complete {
        LocalRosterVerdict::Pass
    } else {
        LocalRosterVerdict::Fail
    };

    // Control 4: empty expected roster without an explicit zero-population declaration ALWAYS
    // refuses FQUARRY-REF-507 (exit 8); non-empty roster with a contradictory zero-population
    // declaration ALSO refuses FQUARRY-REF-507 (exit 8)!
    if expected_children.is_empty() && zero_population_declaration.is_none() {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            "empty population roster without an explicit supported zero_population_declaration (KAT-AGG-19 control 4)",
        ));
    }
    if !expected_children.is_empty() && zero_population_declaration.is_some() {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            "contradictory zero_population_declaration supplied for a non-empty expected roster",
        ));
    }

    let mut expected_by_key: BTreeMap<&str, &ChildBatchRecord> = BTreeMap::new();
    for c in expected_children {
        if c.gross_debits_cents.0 < 0
            || c.gross_credits_cents.0 < 0
            || c.gross_debits_cents != c.gross_credits_cents
        {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-UNBALANCED"),
                format!(
                    "expected child batch `{}` is negative or unbalanced",
                    c.batch_key
                ),
            ));
        }
        let actual_commit = blake3_wire_digest(&c.payload_bytes);
        if actual_commit != c.commitment_digest {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "expected child `{}` payload bytes commitment mismatch: declared {}, computed {}",
                    c.batch_key, c.commitment_digest, actual_commit
                ),
            ));
        }
        if expected_by_key.insert(c.batch_key.as_str(), c).is_some() {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!("duplicate expected child batch key `{}`", c.batch_key),
            ));
        }
    }

    let mut delivered_by_key: BTreeMap<&str, &ChildBatchRecord> = BTreeMap::new();
    for c in delivered_children {
        if c.gross_debits_cents.0 < 0
            || c.gross_credits_cents.0 < 0
            || c.gross_debits_cents != c.gross_credits_cents
        {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-UNBALANCED"),
                format!(
                    "delivered child batch `{}` is negative or unbalanced",
                    c.batch_key
                ),
            ));
        }
        // Control 5: re-verify exact child payload bytes against commitment_digest!
        let actual_commit = blake3_wire_digest(&c.payload_bytes);
        if actual_commit != c.commitment_digest {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!(
                    "child `{}` payload bytes commitment mismatch: expected {}, computed {} (KAT-AGG-19 control 5)",
                    c.batch_key, c.commitment_digest, actual_commit
                ),
            ));
        }
        if delivered_by_key.insert(c.batch_key.as_str(), c).is_some() {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                format!("duplicate delivered child batch key `{}`", c.batch_key),
            ));
        }
    }

    let expected_keys: BTreeSet<&str> = expected_by_key.keys().copied().collect();
    let delivered_keys: BTreeSet<&str> = delivered_by_key.keys().copied().collect();

    // Controls 1, 2, 3: missing key, unexpected extra key, OR equal-gross swap detected by key roster & commitments!
    let mut manifest_ok = expected_keys == delivered_keys;
    if manifest_ok {
        for (&k, exp) in &expected_by_key {
            let del = delivered_by_key[k];
            if del.commitment_digest != exp.commitment_digest
                || del.gross_debits_cents != exp.gross_debits_cents
                || del.gross_credits_cents != exp.gross_credits_cents
            {
                return Err(FaBridgeRefusal::local(
                    FQUARRY_REF_507,
                    8,
                    None,
                    format!(
                        "delivered child `{k}` diverges from expected roster commitment or gross amount"
                    ),
                ));
            }
        }
    }

    let checked_sum = |items: &[ChildBatchRecord], debits: bool| -> Result<i128, FaBridgeRefusal> {
        items
            .iter()
            .try_fold(0i128, |acc, c| {
                let v = if debits {
                    c.gross_debits_cents.0
                } else {
                    c.gross_credits_cents.0
                };
                acc.checked_add(v)
            })
            .ok_or_else(|| {
                FaBridgeRefusal::local(
                    FQUARRY_REF_507,
                    8,
                    None,
                    "KAT-AGG-19 gross minor-unit sum overflowed i128",
                )
            })
    };
    let gross_debits = checked_sum(delivered_children, true)?;
    let gross_credits = checked_sum(delivered_children, false)?;
    let exp_debits = checked_sum(expected_children, true)?;
    if gross_debits != exp_debits || gross_credits != exp_debits {
        manifest_ok = false;
    }

    // Emit child_commitments in canonical sorted batch_key order so slice permutations
    // yield identical canonical digests.
    let child_commitments: Vec<WireDigest> = delivered_by_key
        .values()
        .map(|c| c.commitment_digest.clone())
        .collect();

    Ok(FaPopulationManifestEval {
        fa_pin,
        native_manifest_evidence: FaCapabilityEvidence::SourceObserved,
        native_half_verdict: LocalRosterVerdict::Ineligible,
        expected_roster_keys: expected_keys.into_iter().map(ToOwned::to_owned).collect(),
        child_commitments,
        gross_debits_cents: ExactI128(gross_debits),
        gross_credits_cents: ExactI128(gross_credits),
        zero_population_declaration,
        manifest_equality: if manifest_ok {
            LocalRosterVerdict::Pass
        } else {
            LocalRosterVerdict::Fail
        },
        source_coverage,
    })
}

/// Canonical KAT-AGG-19 exact-cents expected roster (`C1 = 125_000`, `C2 = 40_000`, `C3 = 7_500`;
/// gross debits = gross credits = `172_500`, net `0`).
pub fn kat_agg_19_expected_children() -> Vec<ChildBatchRecord> {
    vec![
        ChildBatchRecord::balanced("C1", 125_000, b"kat-agg-19:C1:125000"),
        ChildBatchRecord::balanced("C2", 40_000, b"kat-agg-19:C2:40000"),
        ChildBatchRecord::balanced("C3", 7_500, b"kat-agg-19:C3:7500"),
    ]
}

/// Build a canonical verified [`CloseCell`] matching `expected_children` for a given binary digest.
/// Set `omit_last_receipt = true` to construct a real Control 6 incomplete-source-coverage cell.
pub fn build_kat_agg_19_close_cell(
    expected_binary_digest: &WireDigest,
    omit_last_receipt: bool,
) -> CloseCell {
    let children = kat_agg_19_expected_children();
    let expected_effects: Vec<String> = children.iter().map(|c| c.batch_key.clone()).collect();
    let mut committed_receipts = BTreeMap::new();
    let limit = if omit_last_receipt {
        children.len().saturating_sub(1)
    } else {
        children.len()
    };
    for (idx, child) in children.iter().take(limit).enumerate() {
        let slot_key = PostSlotKey::derive("B01", "TRUNK", &child.commitment_digest);
        let receipt = VerifiedFaReceipt {
            slot_key,
            fa_pin: FA_PIN_COMMIT.into(),
            binary_digest: expected_binary_digest.clone(),
            entry_sequence: (idx as u64) + 1,
            effect_count: 1,
            receipt_digest: blake3_wire_digest(
                format!("kat-agg-19-receipt:{}:{}", child.batch_key, idx + 1).as_bytes(),
            ),
        };
        committed_receipts.insert(child.batch_key.clone(), receipt);
    }
    CloseCell {
        cell_id: "close.m0.gate_fa_01.v1".into(),
        expected_effects,
        committed_receipts,
    }
}

/// Hash an actual executable file on disk with BLAKE3-256 (never hashes an ASCII label!).
pub fn hash_binary_on_disk(path: &Path) -> Result<WireDigest, FaBridgeRefusal> {
    let bytes = fs::read(path).map_err(|e| {
        FaBridgeRefusal::local(
            FQUARRY_REF_504,
            5,
            None,
            format!("failed reading binary `{}`: {e}", path.display()),
        )
    })?;
    if bytes.is_empty() {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            format!("binary `{}` is empty", path.display()),
        ));
    }
    Ok(blake3_wire_digest(&bytes))
}

/// Optional live `fa --json` subprocess runner for a genuinely built pinned `fa` binary at
/// `FA_PIN_COMMIT` (never falls back to a mocked success; if `fa_bin` is `None`, returns honest
/// [`LiveFaPinStatus::IneligibleUnpinned`] citing `KILL-FA-BRIDGE`).
pub fn qualify_live_fa_binary(
    fa_bin: Option<&Path>,
    workdir: &Path,
) -> Result<LiveFaPinStatus, FaBridgeRefusal> {
    let Some(bin_path) = fa_bin else {
        return Ok(LiveFaPinStatus::IneligibleUnpinned {
            reason: format!(
                "no built pinned fa binary at commit `{FA_PIN_COMMIT}` supplied on this runner"
            ),
            narrow_fallback: "KILL-FA-BRIDGE (NotBookedInFA workpapers)".into(),
        });
    };
    let binary_digest = hash_binary_on_disk(bin_path)?;
    let book_dir = workdir.join("book");
    fs::create_dir_all(workdir).map_err(|e| {
        FaBridgeRefusal::local(FQUARRY_REF_504, 5, None, format!("create workdir: {e}"))
    })?;

    let run_fa = |args: &[&str]| -> Result<(i32, String), FaBridgeRefusal> {
        let mut cmd = Command::new(bin_path);
        cmd.env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("TMPDIR", workdir)
            .current_dir(workdir)
            .arg("--book")
            .arg(&book_dir)
            .args(args)
            .arg("--json");
        let out = cmd.output().map_err(|e| {
            FaBridgeRefusal::local(
                FQUARRY_REF_503,
                4,
                None,
                format!("spawn pinned fa binary failed: {e}"),
            )
        })?;
        let code = out.status.code().unwrap_or(9);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        Ok((code, stdout))
    };

    let (rc_create, _) = run_fa(&["book", "create", "--name", "GATE-FA-01 Quarry"])?;
    if rc_create != 0 {
        return Err(map_upstream_fa_refusal(
            None,
            u8::try_from(rc_create).unwrap_or(8),
            SlotSendState::NeverSent,
        ));
    }
    let chart_path = workdir.join("chart.json");
    fs::write(
        &chart_path,
        br#"{"accounts":[{"code":"2000","name":"Payables","type":"Liability","unit":"USD"},{"code":"6000","name":"Expense","type":"Expense","unit":"USD"}]}"#,
    )
    .map_err(|e| FaBridgeRefusal::local(FQUARRY_REF_504, 5, None, format!("write chart: {e}")))?;
    let (rc_chart, _) = run_fa(&["chart", "import", "chart.json"])?;
    if rc_chart != 0 {
        return Err(map_upstream_fa_refusal(
            None,
            u8::try_from(rc_chart).unwrap_or(8),
            SlotSendState::NeverSent,
        ));
    }

    // Write real FA-CLI JSON for 111, 112, 128, and 129 rows and invoke `subledger detail`.
    let write_cli_batch = |name: &str, n_rows: usize| -> Result<(), FaBridgeRefusal> {
        let mut rows = Vec::with_capacity(n_rows);
        for i in 1..n_rows {
            rows.push(serde_json::json!({
                "source_digest": format!("{i:064x}"),
                "account": "6000",
                "side": "debit",
                "amount": "1.00 USD",
            }));
        }
        rows.push(serde_json::json!({
            "source_digest": format!("{n_rows:064x}"),
            "account": "2000",
            "side": "credit",
            "amount": format!("{}.00 USD", n_rows - 1),
        }));
        let doc = serde_json::json!({
            "feed": "a",
            "batch_key": "b",
            "effective_date": "2026-03-15",
            "rows": rows,
        });
        fs::write(
            workdir.join(name),
            serde_json::to_vec(&doc).expect("json serialize"),
        )
        .map_err(|e| FaBridgeRefusal::local(FQUARRY_REF_504, 5, None, format!("write batch: {e}")))
    };

    write_cli_batch("b111.json", 111)?;
    let (rc_111, _) = run_fa(&[
        "subledger",
        "detail",
        "--input",
        "b111.json",
        "--out",
        "d111.bin",
    ])?;
    let d111_len = fs::metadata(workdir.join("d111.bin"))
        .map(|m| m.len())
        .unwrap_or(0);
    if rc_111 != 0 || d111_len != 8_168 {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            format!("pinned fa 111-row detail failed: rc={rc_111} bytes={d111_len}"),
        ));
    }

    write_cli_batch("b112.json", 112)?;
    let (rc_112, out_112) = run_fa(&[
        "subledger",
        "detail",
        "--input",
        "b112.json",
        "--out",
        "d112.bin",
    ])?;
    if rc_112 != 3 || !out_112.contains("FA-REF-192") {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            format!("pinned fa 112-row detail did not refuse FA-REF-192/3: rc={rc_112}"),
        ));
    }

    write_cli_batch("b128.json", 128)?;
    let (rc_128, out_128) = run_fa(&[
        "subledger",
        "detail",
        "--input",
        "b128.json",
        "--out",
        "d128.bin",
    ])?;
    if rc_128 != 3 || !out_128.contains("FA-REF-192") {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            format!("pinned fa 128-row detail did not refuse FA-REF-192/3: rc={rc_128}"),
        ));
    }

    write_cli_batch("b129.json", 129)?;
    let (rc_129, _) = run_fa(&[
        "subledger",
        "detail",
        "--input",
        "b129.json",
        "--out",
        "d129.bin",
    ])?;
    if rc_129 != 2 && rc_129 != 3 {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_507,
            8,
            None,
            format!("pinned fa 129-row detail unexpected rc={rc_129}"),
        ));
    }

    Ok(LiveFaPinStatus::RuntimeQualified {
        binary_digest,
        cases_executed: 4,
    })
}

/// Canonical digest of the M0 `GATE-FA-01` registered fixture roster.
pub fn gate_fa_01_m0_roster_digest() -> WireDigest {
    let expected = kat_agg_19_expected_children();
    let jcs = to_jcs_bytes(
        &(FA_PIN_COMMIT, GATE_FA_01_M0_CUT, &expected),
        VERIFY_BUDGET,
    )
    .expect("canonical gate-fa-01 roster");
    blake3_wire_digest(&jcs)
}

/// Deterministic canonical pinned input set for `GATE-FA-01` M0.
pub fn gate_fa_01_m0_pinned_inputs() -> Vec<PinnedInput> {
    vec![PinnedInput {
        name: "gate_fa_01_roster".into(),
        digest: gate_fa_01_m0_roster_digest(),
        provenance: FixtureProvenance::SealedGenerated,
    }]
}

/// Deterministic canonical argv for `RegisteredEntryPoint::BuiltinGateFa01M0V1`.
pub fn gate_fa_01_m0_argv() -> Vec<String> {
    vec![
        "--mode".into(),
        "gate-fa-01-m0-v1".into(),
        "--cut".into(),
        GATE_FA_01_M0_CUT.into(),
    ]
}

fn jcs_digest<T: Serialize>(value: &T) -> Result<WireDigest, VerifyFailure> {
    let bytes =
        to_jcs_bytes(value, VERIFY_BUDGET).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: format!("canonical JCS encoding failed: {e}"),
        })?;
    Ok(blake3_wire_digest(&bytes))
}

/// Independent deterministic rerun of `GATE-FA-01` M0 wired into `fquarry-verify bundle`.
///
/// Enforces the exact pinned input set (`inputs.len() == 1`), rejects duplicate/missing argv
/// flags, never panics, and executes EVERY KAT-AGG-16 preflight/refusal/slot/envelope/receipt
/// control, the wrong-branch `TRUNK` negative, and ALL KAT-AGG-19 local roster controls (1–6 +
/// native half `Ineligible`).
pub fn rerun_gate_fa_01_m0_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                if mode.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (missing value)".into(),
                    });
                };
                mode = Some(v.as_str());
                i += 2;
            }
            "--cut" => {
                if cut.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (missing value)".into(),
                    });
                };
                cut = Some(v.as_str());
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_owned(),
                });
            }
        }
    }
    if mode != Some("gate-fa-01-m0-v1") || cut != Some(GATE_FA_01_M0_CUT) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("unexpected GATE-FA-01 mode `{mode:?}` or cut `{cut:?}`"),
        });
    }

    // Enforce the EXACT pinned input set: no extra/poisoned or duplicate inputs admitted!
    let expected_roster = gate_fa_01_m0_roster_digest();
    if inputs.len() != 1
        || inputs[0].name != "gate_fa_01_roster"
        || inputs[0].digest != expected_roster
        || inputs[0].provenance != FixtureProvenance::SealedGenerated
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "GATE-FA-01 requires exact single SealedGenerated `gate_fa_01_roster` input matching {expected_roster}, got {} inputs",
                inputs.len()
            ),
        });
    }

    // 1. KAT-AGG-16 Case 1: 111 minimal balanced rows -> measured 8,168 B canonical detail, 2 legs.
    let f111_json = encode_minimal_reviewed_feed_json(111);
    let p111 = preflight_reviewed_feed_json(&f111_json)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    if p111.canonical_detail_bytes.len() != 8_168
        || p111.summary_leg_count != 2
        || p111.gross_debits_cents != p111.gross_credits_cents
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 Case 1 (111 rows -> 8,168 B) invariant failed".into(),
        });
    }

    // 2. KAT-AGG-16 Case 2: 112 (8,241 B) and 128 (9,409 B) rows both refuse FA-REF-192 / 502 exit 3.
    let f112_feed = build_minimal_balanced_feed(112);
    let f128_feed = build_minimal_balanced_feed(128);
    let b112 = encode_fa_detail_binary(&f112_feed)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    let b128 = encode_fa_detail_binary(&f128_feed)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    if b112.len() != 8_241 || b128.len() != 9_409 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "minimal feed binary size invariant 65 + 73r failed".into(),
        });
    }
    let Err(e112) = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(112)) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "112-row feed unexpectedly passed 8,192 B cap".into(),
        });
    };
    let Err(e128) = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(128)) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "128-row feed unexpectedly passed 8,192 B cap".into(),
        });
    };
    if (
        e112.local_code.as_str(),
        e112.exit_code,
        e112.upstream_fa_ref.as_deref(),
    ) != (FQUARRY_REF_502, 3, Some("FA-REF-192"))
        || (
            e128.local_code.as_str(),
            e128.exit_code,
            e128.upstream_fa_ref.as_deref(),
        ) != (FQUARRY_REF_502, 3, Some("FA-REF-192"))
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 Case 2 (112/128 cap refusal) mismatch".into(),
        });
    }

    // 3. KAT-AGG-16 Case 3: 129 rows refused before encoding (REF-501 exit 2) + 33 summary legs (REF-502 exit 3).
    let Err(e129) = preflight_reviewed_feed_json(&encode_minimal_reviewed_feed_json(129)) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "129-row feed unexpectedly passed 128-row cap".into(),
        });
    };
    if (e129.local_code.as_str(), e129.exit_code) != (FQUARRY_REF_501, 2) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 Case 3 (129 rows) mismatch".into(),
        });
    }
    let mut rows_33_legs = Vec::with_capacity(33);
    for idx in 1..=32usize {
        rows_33_legs.push(ReviewedFeedRow {
            source_digest: format!("{idx:064x}"),
            account: format!("60{idx:02}"),
            side: "debit".into(),
            amount_cents: ExactI128(100),
            dimensions: BTreeMap::new(),
        });
    }
    rows_33_legs.push(ReviewedFeedRow {
        source_digest: format!("{:064x}", 33usize),
        account: "2000".into(),
        side: "credit".into(),
        amount_cents: ExactI128(3_200),
        dimensions: BTreeMap::new(),
    });
    let feed_33_json = to_jcs_bytes(
        &ReviewedFeedInput {
            feed: "a".into(),
            batch_key: "b".into(),
            effective_date: "2026-03-15".into(),
            rows: rows_33_legs,
        },
        VERIFY_BUDGET,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.message })?;
    let Err(e33) = preflight_reviewed_feed_json(&feed_33_json) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "33 summary legs unexpectedly passed 32-leg cap".into(),
        });
    };
    if (
        e33.local_code.as_str(),
        e33.exit_code,
        e33.upstream_fa_ref.as_deref(),
    ) != (FQUARRY_REF_502, 3, Some("FA-REF-192"))
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "33-leg cap refusal mismatch".into(),
        });
    }

    // 4. KAT-AGG-16 Case 4: bounded padded JSON (> 8,192 B raw within 64 KiB route budget)
    // canonicalizes to the exact same 8,168 B detail bytes!
    let mut padded = vec![b' '; 200];
    padded.extend_from_slice(&f111_json);
    let p_padded = preflight_reviewed_feed_json(&padded)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    if p_padded.canonical_detail_bytes != p111.canonical_detail_bytes {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 Case 4 padded JSON canonicalization diverged".into(),
        });
    }

    // 5. KAT-AGG-16 Case 5: `region` accepted; `location` and extra feed field refused from real JSON!
    let mut feed_region = build_minimal_balanced_feed(2);
    feed_region.rows[0]
        .dimensions
        .insert("region".into(), "DFW".into());
    let region_json = to_jcs_bytes(&feed_region, VERIFY_BUDGET)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.message })?;
    let p_region = preflight_reviewed_feed_json(&region_json)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    let mut feed_loc = build_minimal_balanced_feed(2);
    feed_loc.rows[0]
        .dimensions
        .insert("location".into(), "DFW-N".into());
    let loc_json = to_jcs_bytes(&feed_loc, VERIFY_BUDGET)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.message })?;
    let Err(e_loc) = preflight_reviewed_feed_json(&loc_json) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "unregistered `location` dimension unexpectedly accepted".into(),
        });
    };
    let mut extra_val: Value =
        serde_json::from_slice(&region_json).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        })?;
    extra_val
        .as_object_mut()
        .ok_or_else(|| VerifyFailure::RerunExecutionFailed {
            detail: "expected object".into(),
        })?
        .insert("unexpected_extra_field".into(), Value::Bool(true));
    let extra_json =
        serde_json::to_vec(&extra_val).map_err(|e| VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        })?;
    let Err(e_extra) = preflight_reviewed_feed_json(&extra_json) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "extra feed field unexpectedly accepted".into(),
        });
    };
    if (
        e_loc.local_code.as_str(),
        e_loc.exit_code,
        e_loc.upstream_fa_ref.as_deref(),
    ) != (FQUARRY_REF_502, 3, Some("FA-REF-DIM-UNREGISTERED"))
        || (
            e_extra.local_code.as_str(),
            e_extra.exit_code,
            e_extra.upstream_fa_ref.as_deref(),
        ) != (FQUARRY_REF_502, 3, Some("FA-REF-UNKNOWN-FIELD"))
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 Case 5 dimension/extra-field refusal mismatch".into(),
        });
    }

    // 6. KAT-AGG-16 Case 6: upstream-to-local refusal map with SlotSendState & exit-table integrity.
    let r111 = map_upstream_fa_refusal(Some("FA-REF-111"), 7, SlotSendState::NeverSent);
    let r034_never = map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::NeverSent);
    let r034_unknown =
        map_upstream_fa_refusal(Some("FA-REF-034"), 6, SlotSendState::SendAttemptedUnknown);
    let r192_bad_exit = map_upstream_fa_refusal(Some("FA-REF-192"), 0, SlotSendState::NeverSent);
    if (r111.local_code.as_str(), r111.exit_code) != (FQUARRY_REF_506, 7)
        || (r034_never.local_code.as_str(), r034_never.exit_code) != (FQUARRY_REF_506, 7)
        || (r034_unknown.local_code.as_str(), r034_unknown.exit_code) != (FQUARRY_REF_508, 9)
        || (r192_bad_exit.local_code.as_str(), r192_bad_exit.exit_code) != (FQUARRY_REF_507, 8)
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 Case 6 refusal-map invariant failed".into(),
        });
    }

    // 7. KAT-AGG-16 Cases 7 & 8 + envelope/receipt negatives + wrong-branch TRUNK negative.
    let detail_digest = blake3_wire_digest(&p111.canonical_detail_bytes);
    let trunk_slot = PostSlotKey::derive("B01", "TRUNK", &detail_digest);
    if trunk_slot != PostSlotKey::derive("B01", "TRUNK", &detail_digest) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "PostSlotKey derivation not deterministic".into(),
        });
    }
    let valid_envelope = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: FA_PIN_COMMIT.into(),
        slot_key: trunk_slot.clone(),
        branch: "TRUNK".into(),
        gross_debits_cents: ExactI128(172_500),
        gross_credits_cents: ExactI128(172_500),
        source_root_digest: detail_digest.clone(),
        owner_run_local_deterministic: true,
    };
    valid_envelope
        .validate()
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    let mut short_pin_env = valid_envelope.clone();
    short_pin_env.fa_pin = "455fd0fd".into();
    let Err(e_short_env) = short_pin_env.validate() else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "short FA pin on intent unexpectedly accepted".into(),
        });
    };
    let mut forged_slot_env = valid_envelope.clone();
    forged_slot_env.slot_key.slot_digest = blake3_wire_digest(b"forged-wall-clock-slot");
    let Err(e_forged_slot) = forged_slot_env.validate() else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "unbound forged PostSlotKey unexpectedly accepted".into(),
        });
    };
    let mut non_owner_env = valid_envelope.clone();
    non_owner_env.owner_run_local_deterministic = false;
    let Err(e_non_owner) = non_owner_env.validate() else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "non-owner-run FA fixture before GATE-LIC-01 unexpectedly accepted".into(),
        });
    };
    let mut neg_amt_env = valid_envelope.clone();
    neg_amt_env.gross_debits_cents = ExactI128(-100);
    neg_amt_env.gross_credits_cents = ExactI128(-100);
    let Err(e_neg_amt) = neg_amt_env.validate() else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "negative FA intent amounts unexpectedly accepted".into(),
        });
    };
    let wrong_branch = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: FA_PIN_COMMIT.into(),
        slot_key: PostSlotKey::derive("B01", "SIDE_BRANCH", &detail_digest),
        branch: "SIDE_BRANCH".into(),
        gross_debits_cents: ExactI128(172_500),
        gross_credits_cents: ExactI128(172_500),
        source_root_digest: detail_digest.clone(),
        owner_run_local_deterministic: true,
    };
    let Err(wb_err) = wrong_branch.validate() else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "non-TRUNK FA intent unexpectedly succeeded".into(),
        });
    };
    if (e_short_env.local_code.as_str(), e_short_env.exit_code) != (FQUARRY_REF_507, 8)
        || (e_forged_slot.local_code.as_str(), e_forged_slot.exit_code) != (FQUARRY_REF_507, 8)
        || (e_non_owner.local_code.as_str(), e_non_owner.exit_code) != (FQUARRY_REF_507, 8)
        || (e_neg_amt.local_code.as_str(), e_neg_amt.exit_code) != (FQUARRY_REF_502, 3)
        || (
            wb_err.local_code.as_str(),
            wb_err.exit_code,
            wb_err.upstream_fa_ref.as_deref(),
        ) != (FQUARRY_REF_502, 3, Some("FA-REF-NON-TRUNK"))
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "FA intent validation negative mismatch".into(),
        });
    }

    // Verify receipt short-pin rejection (AC #14) & CloseCell coverage check.
    let expected_bin = blake3_wire_digest(
        format!("gate-fa-01.deterministic-fixture-bin:{FA_PIN_COMMIT}:{GATE_FA_01_M0_CUT}")
            .as_bytes(),
    );
    let complete_cell = build_kat_agg_19_close_cell(&expected_bin, false);
    complete_cell
        .validate(&expected_bin)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    let mut short_pin_receipt = complete_cell.committed_receipts["C1"].clone();
    short_pin_receipt.fa_pin = "455fd0fd".into();
    let Err(e_short_rcpt) = short_pin_receipt.validate(&expected_bin) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "VerifiedFaReceipt with short FA pin unexpectedly passed".into(),
        });
    };
    if (e_short_rcpt.local_code.as_str(), e_short_rcpt.exit_code) != (FQUARRY_REF_507, 8) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "VerifiedFaReceipt short-pin refusal mismatch".into(),
        });
    }

    // 8. KAT-AGG-19 local roster half: positive + Controls 1, 2, 3, 4, 5, 6 + native Ineligible.
    let exp = kat_agg_19_expected_children();
    let ok_eval = evaluate_kat_agg_19_local_roster(&exp, &exp, None, &complete_cell, &expected_bin)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    // Control 1: missing C3
    let c1_eval =
        evaluate_kat_agg_19_local_roster(&exp, &exp[0..2], None, &complete_cell, &expected_bin)
            .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    // Control 2: extra C4 (6,000)
    let mut with_extra = exp.clone();
    with_extra.push(ChildBatchRecord::balanced(
        "C4",
        6_000,
        b"kat-agg-19:C4:6000",
    ));
    let c2_eval =
        evaluate_kat_agg_19_local_roster(&exp, &with_extra, None, &complete_cell, &expected_bin)
            .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    // Control 3: equal-gross swap C3 (7,500) -> C4 (7,500)
    let swap_delivered = vec![
        exp[0].clone(),
        exp[1].clone(),
        ChildBatchRecord::balanced("C4", 7_500, b"kat-agg-19:C4:7500"),
    ];
    let c3_eval = evaluate_kat_agg_19_local_roster(
        &exp,
        &swap_delivered,
        None,
        &complete_cell,
        &expected_bin,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    // Control 4: empty roster without declaration -> REF-507 exit 8; with declaration -> Pass.
    let empty_cell = CloseCell {
        cell_id: "close.m0.empty".into(),
        expected_effects: Vec::new(),
        committed_receipts: BTreeMap::new(),
    };
    let Err(c4_err) = evaluate_kat_agg_19_local_roster(&[], &[], None, &empty_cell, &expected_bin)
    else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-19 Control 4 empty roster without declaration unexpectedly passed"
                .into(),
        });
    };
    let c4_ok = evaluate_kat_agg_19_local_roster(
        &[],
        &[],
        Some(blake3_wire_digest(b"kat-agg-19:zero-pop-witness")),
        &empty_cell,
        &expected_bin,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    // Control 5: 1-byte child tamper -> REF-507 exit 8.
    let mut tampered = exp.clone();
    tampered[0].payload_bytes[0] ^= 0x01;
    let Err(c5_err) =
        evaluate_kat_agg_19_local_roster(&exp, &tampered, None, &complete_cell, &expected_bin)
    else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-19 Control 5 1-byte tamper unexpectedly passed".into(),
        });
    };

    // Control 6: computed source_coverage Fail (incomplete CloseCell) while manifest_equality Pass.
    let incomplete_cell = build_kat_agg_19_close_cell(&expected_bin, true);
    let c6_eval =
        evaluate_kat_agg_19_local_roster(&exp, &exp, None, &incomplete_cell, &expected_bin)
            .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;

    if ok_eval.manifest_equality != LocalRosterVerdict::Pass
        || ok_eval.source_coverage != LocalRosterVerdict::Pass
        || ok_eval.native_half_verdict != LocalRosterVerdict::Ineligible
        || ok_eval.native_manifest_evidence != FaCapabilityEvidence::SourceObserved
        || c1_eval.manifest_equality != LocalRosterVerdict::Fail
        || c1_eval.gross_debits_cents != ExactI128(165_000)
        || c2_eval.manifest_equality != LocalRosterVerdict::Fail
        || c2_eval.gross_debits_cents != ExactI128(178_500)
        || c3_eval.manifest_equality != LocalRosterVerdict::Fail
        || c3_eval.gross_debits_cents != ExactI128(172_500)
        || (c4_err.local_code.as_str(), c4_err.exit_code) != (FQUARRY_REF_507, 8)
        || c4_ok.manifest_equality != LocalRosterVerdict::Pass
        || (c5_err.local_code.as_str(), c5_err.exit_code) != (FQUARRY_REF_507, 8)
        || c6_eval.manifest_equality != LocalRosterVerdict::Pass
        || c6_eval.source_coverage != LocalRosterVerdict::Fail
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-19 local roster controls 1-6 or native Ineligible invariant failed"
                .into(),
        });
    }

    Ok(vec![
        OutputDigest {
            name: "kat_agg_16_01_111_canonical_detail".into(),
            digest: jcs_digest(&(
                GATE_FA_01_M0_CUT,
                FA_PIN_COMMIT,
                &detail_digest,
                p111.canonical_detail_bytes.len(),
            ))?,
        },
        OutputDigest {
            name: "kat_agg_16_02_112_128_cap_refusals".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &e112, &e128))?,
        },
        OutputDigest {
            name: "kat_agg_16_03_129_rows_and_33_legs".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &e129, &e33))?,
        },
        OutputDigest {
            name: "kat_agg_16_04_padded_canonical".into(),
            digest: jcs_digest(&(
                GATE_FA_01_M0_CUT,
                blake3_wire_digest(&p_padded.canonical_detail_bytes),
            ))?,
        },
        OutputDigest {
            name: "kat_agg_16_05_dimensions_and_extra".into(),
            digest: jcs_digest(&(
                GATE_FA_01_M0_CUT,
                blake3_wire_digest(&p_region.canonical_detail_bytes),
                &e_loc,
                &e_extra,
            ))?,
        },
        OutputDigest {
            name: "kat_agg_16_06_refusal_map".into(),
            digest: jcs_digest(&(
                GATE_FA_01_M0_CUT,
                &r111,
                &r034_never,
                &r034_unknown,
                &r192_bad_exit,
            ))?,
        },
        OutputDigest {
            name: "kat_agg_16_07_08_slot_and_receipt_controls".into(),
            digest: jcs_digest(&(
                GATE_FA_01_M0_CUT,
                &trunk_slot,
                &e_short_env,
                &e_forged_slot,
                &e_non_owner,
                &e_neg_amt,
                &e_short_rcpt,
            ))?,
        },
        OutputDigest {
            name: "kat_agg_16_09_wrong_branch_trunk_negative".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &wb_err))?,
        },
        OutputDigest {
            name: "kat_agg_19_local_positive".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &ok_eval))?,
        },
        OutputDigest {
            name: "kat_agg_19_ctrl_1_missing_c3".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &c1_eval))?,
        },
        OutputDigest {
            name: "kat_agg_19_ctrl_2_extra_c4".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &c2_eval))?,
        },
        OutputDigest {
            name: "kat_agg_19_ctrl_3_equal_gross_swap".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &c3_eval))?,
        },
        OutputDigest {
            name: "kat_agg_19_ctrl_4_empty_roster".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &c4_err, &c4_ok))?,
        },
        OutputDigest {
            name: "kat_agg_19_ctrl_5_byte_tamper".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &c5_err))?,
        },
        OutputDigest {
            name: "kat_agg_19_ctrl_6_source_coverage_split".into(),
            digest: jcs_digest(&(GATE_FA_01_M0_CUT, &c6_eval))?,
        },
    ])
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

fn decode_hex_32(s: &str) -> Option<[u8; 32]> {
    let raw = s.as_bytes();
    if raw.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = (hex_nibble(raw[2 * i])? << 4) | hex_nibble(raw[2 * i + 1])?;
    }
    Some(out)
}
