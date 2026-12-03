//! `BD-016` (`GATE-FA-01` M0): FA pin fixtures (`455fd0fd5f3a4b512f54685e96249924362e4385`),
//! `KAT-AGG-16` (8 cases + wrong-branch `TRUNK` negative), `KAT-AGG-19` local roster half
//! (controls 1–4 & 6 + byte tamper + native half `Ineligible` with `SourceObserved`),
//! minimal feed encoding (`65 + 73r`), preflight caps (`128` rows / `32` legs / `8,192` B),
//! and upstream `FA-REF` -> local `FQUARRY-REF-501..508` refusal map (`§39.4–§39.7`).
//!
//! Boundary discipline (`ADR-VERIFY-06`, AC #15):
//! - Keeps verifier-local mirrors ONLY of `CloseCell`, `FaPopulationManifestEval`,
//!   `VerifiedFaReceipt`, `FaIntentEnvelope`, and `PostSlotKey`; imports ZERO production types.
//! - Rejects any fixture or receipt storing only a short commit ID instead of full 40-hex
//!   `455fd0fd5f3a4b512f54685e96249924362e4385` (App. F.1).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{canonicalize_jcs, to_jcs_bytes};
use fquarry_wire::exact::ExactI128;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;
use crate::oracles::pin_build::{FA_PIN_COMMIT, m0_gate_verify_03_fixtures};
use crate::plan_evidence::{SourcePin, is_valid_full_commit_hex};

/// Fixed M0 cut identifier for `GATE-FA-01`.
pub const GATE_FA_01_M0_CUT: &str = "cut.m0.gate_fa_01.v1";

/// Native reviewed-feed caps at `455fd0fd` (`crates/fa-journal/src/external_subledger.rs:38-40,132-163`).
pub const FA_MAX_FEED_ROWS: usize = 128;
pub const FA_MAX_SUMMARY_LEGS: usize = 32;
pub const FA_MAX_CANONICAL_DETAIL_BYTES: usize = 8_192;
pub const FA_MAX_ROUTE_RAW_JSON_BYTES: usize = 64 * 1024;
/// Exact minimal-fixture encoding constants (`65 + 73r`; `floor((8192 - 65) / 73) == 111`).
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

/// Verifier-local mirror of `PostSlotKey` (`§39.4`; production owner: BD-003/BD-042).
///
/// Deterministically derived ONLY from `(book_id, branch, intent_digest)` — NEVER from
/// wall-clock time, retry counter, or current grant capability!
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostSlotKey {
    pub book_id: String,
    pub branch: String,
    pub slot_digest: WireDigest,
}

impl PostSlotKey {
    pub fn derive(book_id: &str, branch: &str, intent_digest: &WireDigest) -> Self {
        let preimage = format!("fquarry.fa.post_slot.v1\0{book_id}\0{branch}\0{}", intent_digest.as_str());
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

/// Verifier-local mirror of `CloseCell` (`§25.4`, `G-ACCT-4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseCell {
    pub cell_id: String,
    pub expected_effects: Vec<String>,
    pub committed_receipts: BTreeMap<String, VerifiedFaReceipt>,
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
    /// Separate source-system truth & coverage verdict (`KAT-AGG-19` control 6).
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

/// Upstream-to-local refusal map (`§39.6`):
/// - Any post-send ambiguity takes strict precedence -> `FQUARRY-REF-508` (exit 9)!
/// - `FA-REF-192` (exit 3) -> `FQUARRY-REF-502` (exit 3, feed cap / accounting law).
/// - `FA-REF-111` (exit 7, self-review SoD block) -> `FQUARRY-REF-506` (exit 7).
/// - `FA-REF-034` (exit 6, grant mismatch on a **never-sent** slot) -> `FQUARRY-REF-506` (exit 7, §39.6!).
/// - Usage failure (exit 2) -> `FQUARRY-REF-501` (exit 2).
/// - Book/worker unavailable before effect (exit 4) -> `FQUARRY-REF-503` (exit 4).
/// - Foundation failure before possible effect (exit 5) -> `FQUARRY-REF-504` (exit 5).
/// - Definite stale plan / conflict (exit 6, other than never-sent grant mismatch) -> `FQUARRY-REF-505` (exit 6).
/// - Pin/schema/manifest/receipt check failure (exit 8) -> `FQUARRY-REF-507` (exit 8).
pub fn map_upstream_fa_refusal(
    upstream_fa_ref: Option<&str>,
    upstream_exit: u8,
    post_send_ambiguous: bool,
    slot_never_sent: bool,
) -> FaBridgeRefusal {
    if post_send_ambiguous || upstream_exit == 9 {
        return FaBridgeRefusal::local(
            FQUARRY_REF_508,
            9,
            upstream_fa_ref,
            "post-send ambiguity: reconcile original PostSlotKey via read-side evidence before retrying",
        );
    }
    match (upstream_fa_ref, upstream_exit) {
        (Some("FA-REF-192"), _) => FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-192"),
            "FA native reviewed-feed byte/leg cap exceeded",
        ),
        (Some("FA-REF-111"), _) => FaBridgeRefusal::local(
            FQUARRY_REF_506,
            7,
            Some("FA-REF-111"),
            "FA separation-of-duties / self-review block (zero effects)",
        ),
        (Some("FA-REF-034"), _) if slot_never_sent => FaBridgeRefusal::local(
            FQUARRY_REF_506,
            7,
            Some("FA-REF-034"),
            "positively diagnosed grant mismatch on never-sent slot translated as authorization block (§39.6)",
        ),
        (_, 2) => FaBridgeRefusal::local(FQUARRY_REF_501, 2, upstream_fa_ref, "FA caller usage failure"),
        (_, 3) => FaBridgeRefusal::local(FQUARRY_REF_502, 3, upstream_fa_ref, "FA accounting law refusal"),
        (_, 4) => FaBridgeRefusal::local(FQUARRY_REF_503, 4, upstream_fa_ref, "FA book or worker unavailable"),
        (_, 5) => FaBridgeRefusal::local(FQUARRY_REF_504, 5, upstream_fa_ref, "FA foundation failure before effect"),
        (_, 6) => FaBridgeRefusal::local(FQUARRY_REF_505, 6, upstream_fa_ref, "FA definite stale plan or conflict"),
        (_, 7) => FaBridgeRefusal::local(FQUARRY_REF_506, 7, upstream_fa_ref, "FA review/grant/period/SoD block"),
        _ => FaBridgeRefusal::local(FQUARRY_REF_507, 8, upstream_fa_ref, "FA pin/schema/manifest/receipt failure"),
    }
}

/// Generate the minimal dimensionless reviewed-feed fixture JSON of EXACT length `65 + 73 * rows`
/// bytes (`111 -> 8,168`, `112 -> 8,241`, `128 -> 9,409`; `§39.7`, `KAT-AGG-16`).
pub fn encode_minimal_reviewed_feed(rows: usize) -> Vec<u8> {
    // Base without closing brace: 64 bytes; closing `}` = 1 byte => 65 bytes at rows == 0!
    const PREFIX: &str = r#"{"book":"B01","branch":"TRUNK","schema":"fa.feed.v1","hdr":"000""#;
    debug_assert_eq!(PREFIX.len() + 1, FA_MINIMAL_HEADER_BYTES);
    let mut out = String::with_capacity(FA_MINIMAL_HEADER_BYTES + rows * FA_MINIMAL_ROW_BYTES);
    out.push_str(PREFIX);
    for idx in 1..=rows {
        // Exactly 73 bytes per row (`idx` formatted as 4 digits for 1..=9999):
        // ,"r0001":{"acct":"1010","amt":"000100","side":"D","u":"USD","x":"000000"}
        let row = format!(
            r#","r{idx:04}":{{"acct":"1010","amt":"000100","side":"D","u":"USD","x":"000000"}}"#
        );
        debug_assert_eq!(row.len(), FA_MINIMAL_ROW_BYTES);
        out.push_str(&row);
    }
    out.push('}');
    out.into_bytes()
}

/// Preflight reviewed-feed input BEFORE calling `fa --json` (`§39.7`, `KAT-AGG-16`):
/// - `rows > 128` -> refused before encoding with usage `FQUARRY-REF-501` (exit 2);
/// - `summary_legs > 32` -> refused `FQUARRY-REF-502` (exit 3);
/// - `raw_json.len() > FA_MAX_ROUTE_RAW_JSON_BYTES` -> refused `FQUARRY-REF-501` (exit 2);
/// - Canonicalizes raw JSON (stripping whitespace padding!) and checks `canonical_bytes <= 8,192`;
///   if `> 8,192`, refuses `FA-REF-192` -> `FQUARRY-REF-502` (exit 3)!
pub fn preflight_reviewed_feed(
    rows: usize,
    summary_legs: usize,
    raw_json: &[u8],
    dimensions: &[&str],
    has_extra_feed_field: bool,
) -> Result<Vec<u8>, FaBridgeRefusal> {
    if rows > FA_MAX_FEED_ROWS {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!("row count {rows} exceeds native 128-row cap; refused before encoding"),
        ));
    }
    if summary_legs > FA_MAX_SUMMARY_LEGS {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-192"),
            format!("summary leg count {summary_legs} exceeds native 32-leg cap"),
        ));
    }
    if raw_json.len() > FA_MAX_ROUTE_RAW_JSON_BYTES {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!("raw JSON {} bytes exceeds route budget", raw_json.len()),
        ));
    }
    if has_extra_feed_field {
        return Err(FaBridgeRefusal::local(
            FQUARRY_REF_502,
            3,
            Some("FA-REF-UNKNOWN-FIELD"),
            "extra unregistered reviewed-feed field refused at 455fd0fd",
        ));
    }
    // At 455fd0fd (`crates/fa-model/src/ids.rs:444-485`): `region` is registered, `location` is omitted!
    for &dim in dimensions {
        if dim != "region" {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                Some("FA-REF-DIM-UNREGISTERED"),
                format!("dimension `{dim}` is not registered in DIMENSION_KINDS at 455fd0fd (`region` admitted, `location` omitted)"),
            ));
        }
    }
    let canonical = canonicalize_jcs(raw_json, VERIFY_BUDGET).map_err(|e| {
        FaBridgeRefusal::local(
            FQUARRY_REF_501,
            2,
            None,
            format!("invalid reviewed-feed JSON: {e}"),
        )
    })?;
    if canonical.len() > FA_MAX_CANONICAL_DETAIL_BYTES {
        return Err(map_upstream_fa_refusal(Some("FA-REF-192"), 3, false, true));
    }
    Ok(canonical)
}

/// Evaluate the `KAT-AGG-19` local roster half against `expected_children` and `delivered_children`
/// by **key roster and child byte commitments** (never by totals alone!), keeping
/// `manifest_equality` and `source_coverage` strictly separate (`§39.7`, `ADR-ACCT-25`).
///
/// The native `ExternalFeedManifest` half is ALWAYS recorded `Ineligible` with
/// `FaCapabilityEvidence::SourceObserved` at `455fd0fd`.
pub fn evaluate_kat_agg_19_local_roster(
    expected_children: &[ChildBatchRecord],
    delivered_children: &[ChildBatchRecord],
    zero_population_declaration: Option<WireDigest>,
    source_system_coverage_complete: bool,
) -> Result<FaPopulationManifestEval, FaBridgeRefusal> {
    let fa_pin = m0_gate_verify_03_fixtures().fa_pinned.pin;

    // Control 4: empty roster without supported zero-population declaration refuses FQUARRY-REF-507 (exit 8)!
    if expected_children.is_empty() && delivered_children.is_empty() {
        if zero_population_declaration.is_none() {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_507,
                8,
                None,
                "empty population roster without an explicit supported zero_population_declaration (KAT-AGG-19 control 4)",
            ));
        }
        return Ok(FaPopulationManifestEval {
            fa_pin,
            native_manifest_evidence: FaCapabilityEvidence::SourceObserved,
            native_half_verdict: LocalRosterVerdict::Ineligible,
            expected_roster_keys: Vec::new(),
            child_commitments: Vec::new(),
            gross_debits_cents: ExactI128(0),
            gross_credits_cents: ExactI128(0),
            zero_population_declaration,
            manifest_equality: LocalRosterVerdict::Pass,
            source_coverage: if source_system_coverage_complete {
                LocalRosterVerdict::Pass
            } else {
                LocalRosterVerdict::Fail
            },
        });
    }

    let mut expected_by_key: BTreeMap<&str, &ChildBatchRecord> = BTreeMap::new();
    for c in expected_children {
        if c.gross_debits_cents != c.gross_credits_cents {
            return Err(FaBridgeRefusal::local(
                FQUARRY_REF_502,
                3,
                None,
                format!("expected child batch `{}` is unbalanced", c.batch_key),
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

    let gross_debits: i128 = delivered_children.iter().map(|c| c.gross_debits_cents.0).sum();
    let gross_credits: i128 = delivered_children.iter().map(|c| c.gross_credits_cents.0).sum();
    let exp_debits: i128 = expected_children.iter().map(|c| c.gross_debits_cents.0).sum();
    if gross_debits != exp_debits || gross_credits != exp_debits {
        manifest_ok = false;
    }

    Ok(FaPopulationManifestEval {
        fa_pin,
        native_manifest_evidence: FaCapabilityEvidence::SourceObserved,
        native_half_verdict: LocalRosterVerdict::Ineligible,
        expected_roster_keys: expected_keys.into_iter().map(ToOwned::to_owned).collect(),
        child_commitments: delivered_children
            .iter()
            .map(|c| c.commitment_digest.clone())
            .collect(),
        gross_debits_cents: ExactI128(gross_debits),
        gross_credits_cents: ExactI128(gross_credits),
        zero_population_declaration,
        manifest_equality: if manifest_ok {
            LocalRosterVerdict::Pass
        } else {
            LocalRosterVerdict::Fail
        },
        // Control 6: source_coverage is strictly independent of manifest_equality!
        source_coverage: if source_system_coverage_complete {
            LocalRosterVerdict::Pass
        } else {
            LocalRosterVerdict::Fail
        },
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

/// Canonical digest of the M0 `GATE-FA-01` registered fixture roster.
pub fn gate_fa_01_m0_roster_digest() -> WireDigest {
    let expected = kat_agg_19_expected_children();
    let jcs = to_jcs_bytes(&(FA_PIN_COMMIT, GATE_FA_01_M0_CUT, &expected), VERIFY_BUDGET)
        .expect("canonical gate-fa-01 roster");
    blake3_wire_digest(&jcs)
}

/// Independent deterministic rerun of `GATE-FA-01` M0 wired into `fquarry-verify bundle`.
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
                mode = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            "--cut" => {
                cut = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            other => {
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: format!("unrecognized GATE-FA-01 arg `{other}`"),
                });
            }
        }
    }
    if mode != Some("gate-fa-01-m0-v1") || cut != Some(GATE_FA_01_M0_CUT) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("unexpected GATE-FA-01 mode `{mode:?}` or cut `{cut:?}`"),
        });
    }
    let expected_roster = gate_fa_01_m0_roster_digest();
    if !inputs
        .iter()
        .any(|inp| inp.name == "gate_fa_01_roster" && inp.digest == expected_roster)
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "missing or mismatched `gate_fa_01_roster` pinned input".into(),
        });
    }

    // Exercise KAT-AGG-16 preflight & encoding checks:
    let f111 = encode_minimal_reviewed_feed(111);
    let f112 = encode_minimal_reviewed_feed(112);
    let f128 = encode_minimal_reviewed_feed(128);
    if f111.len() != 8_168 || f112.len() != 8_241 || f128.len() != 9_409 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "minimal feed byte size invariant 65 + 73r failed".into(),
        });
    }
    let c111 = preflight_reviewed_feed(111, 2, &f111, &["region"], false)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    let e112 = preflight_reviewed_feed(112, 2, &f112, &["region"], false)
        .expect_err("112 rows must fail byte cap");
    let e129 = preflight_reviewed_feed(129, 2, b"{}", &["region"], false)
        .expect_err("129 rows must fail usage");
    if e112.local_code != FQUARRY_REF_502 || e129.local_code != FQUARRY_REF_501 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-16 cap refusal mismatch".into(),
        });
    }

    // Wrong-branch TRUNK negative:
    let slot = PostSlotKey::derive("B01", "SIDE_BRANCH", &blake3_wire_digest(&c111));
    let wrong_branch = FaIntentEnvelope {
        schema: "FMT-FAINTENT-1".into(),
        fa_pin: FA_PIN_COMMIT.into(),
        slot_key: slot,
        branch: "SIDE_BRANCH".into(),
        gross_debits_cents: ExactI128(172_500),
        gross_credits_cents: ExactI128(172_500),
        source_root_digest: blake3_wire_digest(&c111),
        owner_run_local_deterministic: true,
    };
    let wb_err = wrong_branch.validate().expect_err("non-TRUNK must refuse");

    // KAT-AGG-19 local roster half + equal-gross swap control 3 + native Ineligible:
    let exp = kat_agg_19_expected_children();
    let ok_eval = evaluate_kat_agg_19_local_roster(&exp, &exp, None, true)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    let swap_delivered = vec![
        exp[0].clone(),
        exp[1].clone(),
        ChildBatchRecord::balanced("C4", 7_500, b"kat-agg-19:C4:7500"),
    ];
    let swap_eval = evaluate_kat_agg_19_local_roster(&exp, &swap_delivered, None, true)
        .map_err(|e| VerifyFailure::RerunExecutionFailed { detail: e.detail })?;
    if ok_eval.manifest_equality != LocalRosterVerdict::Pass
        || swap_eval.manifest_equality != LocalRosterVerdict::Fail
        || ok_eval.native_half_verdict != LocalRosterVerdict::Ineligible
        || ok_eval.native_manifest_evidence != FaCapabilityEvidence::SourceObserved
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "KAT-AGG-19 local roster or native Ineligible check failed".into(),
        });
    }

    Ok(vec![
        OutputDigest {
            name: "kat_agg_16_111_canonical".into(),
            digest: blake3_wire_digest(&c111),
        },
        OutputDigest {
            name: "wrong_branch_trunk_negative".into(),
            digest: blake3_wire_digest(&to_jcs_bytes(&wb_err, VERIFY_BUDGET).expect("jcs")),
        },
        OutputDigest {
            name: "kat_agg_19_local_positive".into(),
            digest: blake3_wire_digest(&to_jcs_bytes(&ok_eval, VERIFY_BUDGET).expect("jcs")),
        },
        OutputDigest {
            name: "kat_agg_19_swap_control_3".into(),
            digest: blake3_wire_digest(&to_jcs_bytes(&swap_eval, VERIFY_BUDGET).expect("jcs")),
        },
    ])
}
