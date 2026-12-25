//! `BD-042.01` (`WP-18`, §25.3–§25.4, §39.3 ADR-ACCT-21, §39.7 DERIVATION) —
//! Deterministic pure-Rust in-gym fold over canonical `fquarry-core::contract::EconomicEvent`.
//!
//! Doctrine invariants:
//! - **Single-owner types (§25.4):** Imports `EconomicEvent` and `EconomicEventRef`
//!   verbatim from `fquarry-core::contract::economic` without redefining them; owns
//!   `CloseCell`, `BookCoordinate`, `EffectManifestRef`, `GrossFoldRef`,
//!   `CloseDisposition`, and `SeveranceTrigger`.
//! - **`NotBookedInFA` (`ADR-ACCT-02`, `ADR-ACCT-21`, `INV-ACCT-4`):** Every monetary
//!   output carries `FoldBookStatus::NotBookedInFA`. A fold output is refused if
//!   presented as a booked ledger status (`FQUARRY-REF-507`, exit 8).
//! - **Exact arithmetic (`ADR-CORE-02`, `G-MONEY-1`):** Uses `fquarry-core::money`
//!   (`ExactMoney`, `UnitRate`, `RoundingPolicy`, `Posting`). Each leg rounds ONCE
//!   at the posting boundary (half-even default, or registered authority policy such
//!   as `RoundingPolicy::TexasHalfUp`) and reconciles its exact signed residual.
//! - **No reclassification (`ADR-ACCT-01`):** Reads pre-classified legs verbatim;
//!   keeps product, customer freight, carrier AP, fuel/detention, taxes, and internal
//!   legs separate. Balanced wrong classifications fold without error (catching
//!   classification errors belongs to `GATE-ACCT-03` / `BD-062`).
//! - **Determinism (`INV-GYM-1`, `INV-P5`):** Identical event set, policy, and build
//!   yield byte-identical `fold_digest`, independent of event batching or within-
//!   transition ordering.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_core::contract::economic::{
    AccountCode, EconomicEvent, EconomicEventError, EconomicEventRef, EconomicLegKind, PostingMode,
    PostingSide, SourceEventRef,
};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, SimWorldId,
};
use fquarry_core::money::{ExactRatio, Money, MoneyBasis, MoneyError};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactI128, ExactU128};
use fquarry_wire::noclaim::NoClaimFlags;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

pub const FQUARRY_REF_491: &str = "FQUARRY-REF-491";
pub const FQUARRY_REF_502: &str = "FQUARRY-REF-502";
pub const FQUARRY_REF_507: &str = "FQUARRY-REF-507";

const EFFECT_MANIFEST_DOMAIN_TAG: &[u8] = b"fquarry.fa-bridge.effect-manifest.v1\0";
const SOURCE_ROOT_DOMAIN_TAG: &[u8] = b"fquarry.fa-bridge.source-root.v1\0";
const GROSS_FOLD_DOMAIN_TAG: &[u8] = b"fquarry.fa-bridge.gross-fold.v1\0";
const CLOSE_CELL_DOMAIN_TAG: &[u8] = b"fquarry.fa-bridge.close-cell.v1\0";
const AUDIT_FREEZE_DOMAIN_TAG: &[u8] = b"fquarry.fa-bridge.audit-freeze.v1\0";

/// Memory guard for encoding one fold or one frozen audit sample. It holds the largest outbox
/// that `fquarry-ledger::economic_outbox` admits: 4,096 events, 32,768 legs and 16 MiB.
/// `max_keys` counts the whole document. A folded leg has 29 keys, its manifest row 6 and the
/// rest of the fold 84: 32,768 × 29 + 4,096 × 6 + 84 = 974,932 keys, below 2^20.
const ENCODING_BUDGET: DecodeBudget =
    DecodeBudget::new(32 * 1024 * 1024, 32 * 1024 * 1024, 32, 1 << 20);

/// Registered `CloseDisposition` variant roster for `BD-042.01` / `GATE-FA-01` M1 stage (§25.4).
pub const CLOSE_DISPOSITION_STAGE_ROSTER: &[&str] = &[
    "NotClosedSimFold",
    "OpenPendingReceipts",
    "BlockedIncompleteCoverage",
    "ClosedVerified",
];

/// §39.7 DERIVATION (capacity planning — assumption-based planning comparison, NOT a
/// throughput claim for the pinned FA worker; X7 §2.1, E447, ADJ-X7-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoldCapacityDerivation {
    pub worlds: u64,
    pub book_months_per_world: u64,
    pub posts_per_book_month: u64,
    pub total_posts: u64,
    pub planning_ms_per_post: u64,
    pub total_worker_seconds_millis: u64,
    pub total_worker_seconds_rounded: u64,
    pub study_budget_cpu_seconds: u64,
    pub is_pinned_worker_throughput_claim: bool,
}

/// Exact §39.7 planning derivation:
/// `4,096 × 2 × 68 = 557,056` posts; `557,056 × 0.118 s = 65,732.608 s ≈ 65,733` worker-s
/// vs `43,200` CPU-s study budget.
pub const CAPACITY_DERIVATION: FoldCapacityDerivation = FoldCapacityDerivation {
    worlds: 4_096,
    book_months_per_world: 2,
    posts_per_book_month: 68,
    total_posts: 4_096 * 2 * 68,
    planning_ms_per_post: 118,
    total_worker_seconds_millis: (4_096 * 2 * 68) * 118,
    total_worker_seconds_rounded: ((4_096 * 2 * 68) * 118 + 500) / 1_000,
    study_budget_cpu_seconds: 43_200,
    is_pinned_worker_throughput_claim: false,
};

/// Explicit book status carried on every pure-Rust fold monetary output (`ADR-ACCT-02`, `INV-ACCT-4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FoldBookStatus {
    NotBookedInFA,
}

/// Typed errors returned by the pure-Rust in-gym fold and audit-sample freeze.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoldError {
    InvalidInput(&'static str),
    ScopeMismatch(String),
    DuplicateEffectKey(String),
    DuplicateEventId(String),
    DuplicateSupersession(String),
    SupersessionTargetMissing(String),
    SupersessionCycle(String),
    UnverifiedCloseReceipt(&'static str),
    NotBookedInFA(&'static str),
    FrozenAuditSampleImmutable(&'static str),
    Event(EconomicEventError),
    Money(MoneyError),
    Wire(String),
}

impl FoldError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidInput(_)
            | Self::ScopeMismatch(_)
            | Self::SupersessionTargetMissing(_)
            | Self::SupersessionCycle(_)
            | Self::FrozenAuditSampleImmutable(_)
            | Self::Wire(_) => FQUARRY_REF_491,
            Self::DuplicateEffectKey(_)
            | Self::DuplicateEventId(_)
            | Self::DuplicateSupersession(_) => FQUARRY_REF_502,
            Self::UnverifiedCloseReceipt(_) | Self::NotBookedInFA(_) => FQUARRY_REF_507,
            Self::Event(e) => e.code(),
            Self::Money(e) => e.code(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Event(e) => e.exit_code(),
            Self::Money(e) => e.exit_code(),
            Self::DuplicateEffectKey(_)
            | Self::DuplicateEventId(_)
            | Self::DuplicateSupersession(_) => 3,
            _ => 8,
        }
    }
}

impl fmt::Display for FoldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(m)
            | Self::UnverifiedCloseReceipt(m)
            | Self::NotBookedInFA(m)
            | Self::FrozenAuditSampleImmutable(m) => {
                write!(f, "{} (exit {}): {m}", self.code(), self.exit_code())
            }
            Self::ScopeMismatch(m)
            | Self::DuplicateEffectKey(m)
            | Self::DuplicateEventId(m)
            | Self::DuplicateSupersession(m)
            | Self::SupersessionTargetMissing(m)
            | Self::SupersessionCycle(m)
            | Self::Wire(m) => write!(f, "{} (exit {}): {m}", self.code(), self.exit_code()),
            Self::Event(e) => write!(f, "{e}"),
            Self::Money(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for FoldError {}

impl From<EconomicEventError> for FoldError {
    fn from(value: EconomicEventError) -> Self {
        Self::Event(value)
    }
}

impl From<MoneyError> for FoldError {
    fn from(value: MoneyError) -> Self {
        Self::Money(value)
    }
}

/// Refuse any attempt to treat a `NotBookedInFA` fold output as a booked ledger status (`INV-ACCT-4`).
pub fn require_booked_in_fa(status: FoldBookStatus) -> Result<(), FoldError> {
    match status {
        FoldBookStatus::NotBookedInFA => Err(FoldError::NotBookedInFA(
            "pure-Rust Sim fold output carries NotBookedInFA and is never a booked FA book status (INV-ACCT-4)",
        )),
    }
}

/// Canonical production §25.4 `SeveranceTrigger` (single production owner: `BD-042.01`;
/// `fquarry-verify::known_answers::acct` holds only a verifier-local M0 mirror).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SeveranceTrigger {
    AtExtraction,
    AtTransportFromSite,
    AtSale,
    FirstOfTransportOrSale,
    FirstOfStockpileSaleRemovalOrUse,
}

/// Physical/commercial severance event stage evaluated against a `SeveranceTrigger`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SeveranceStage {
    Extraction,
    PrivateMoveToStockpile,
    TransportFromSite,
    Sale,
    UseFromStockpile,
}

impl SeveranceTrigger {
    /// Returns whether `stage` triggers severance tax imposition under this statutory trigger.
    pub const fn fires_on(self, stage: SeveranceStage) -> bool {
        matches!(
            (self, stage),
            (Self::AtExtraction, SeveranceStage::Extraction)
                | (Self::AtTransportFromSite, SeveranceStage::TransportFromSite)
                | (Self::AtSale, SeveranceStage::Sale)
                | (
                    Self::FirstOfTransportOrSale,
                    SeveranceStage::TransportFromSite | SeveranceStage::Sale,
                )
                | (
                    Self::FirstOfStockpileSaleRemovalOrUse,
                    SeveranceStage::TransportFromSite
                        | SeveranceStage::Sale
                        | SeveranceStage::UseFromStockpile,
                )
        )
    }
}

/// Book-period coordinate keyed by entity, book basis (e.g., `GAAP`, `Tax`, `Management`), and period.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookCoordinate {
    pub entity: EntityId,
    pub book_basis: String,
    pub period_id: String,
}

impl BookCoordinate {
    pub fn new(entity: EntityId, book_basis: &str, period_id: &str) -> Result<Self, FoldError> {
        if book_basis.trim().is_empty() || period_id.trim().is_empty() {
            return Err(FoldError::InvalidInput(
                "BookCoordinate book_basis and period_id must be non-empty",
            ));
        }
        Ok(Self {
            entity,
            book_basis: book_basis.to_owned(),
            period_id: period_id.to_owned(),
        })
    }

    pub fn validate(&self) -> Result<(), FoldError> {
        if self.book_basis.trim().is_empty() || self.period_id.trim().is_empty() {
            return Err(FoldError::InvalidInput(
                "BookCoordinate book_basis and period_id must be non-empty",
            ));
        }
        Ok(())
    }
}

impl fmt::Display for BookCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.entity, self.book_basis, self.period_id)
    }
}

/// Canonical digest reference to the sorted active `EffectManifest` for a `CloseCell`
/// (`BD-042.02` reads `CloseCell.expected_effects` for the KAT-AGG-19 local roster).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectManifestRef {
    pub digest: WireDigest,
    pub expected_effect_count: ExactU128,
}

/// Canonical digest reference to a `GrossFold` inside a `CloseCell`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrossFoldRef {
    pub digest: WireDigest,
    pub book_status: FoldBookStatus,
}

/// Unforgeable verified close receipt required to construct `CloseDisposition::ClosedVerified`.
/// Private fields prevent direct struct construction or unverified deserialization (§25.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VerifiedCloseReceipt {
    receipt_id: String,
    cell_digest: WireDigest,
    expected_effect_count: ExactU128,
    verified_effect_count: ExactU128,
}

impl VerifiedCloseReceipt {
    /// Construct a verified close receipt ONLY from an independently verified close pass
    /// with full effect-roster coverage (`verified_effect_count == expected_effect_count > 0`).
    pub fn from_verified_close(
        receipt_id: &str,
        cell_digest: WireDigest,
        expected_effect_count: u128,
        verified_effect_count: u128,
        independent_verifier_pass: bool,
    ) -> Result<Self, FoldError> {
        if !independent_verifier_pass {
            return Err(FoldError::UnverifiedCloseReceipt(
                "ClosedVerified requires an independent verifier Pass receipt",
            ));
        }
        if receipt_id.trim().is_empty() {
            return Err(FoldError::UnverifiedCloseReceipt(
                "verified close receipt_id must be non-empty",
            ));
        }
        if expected_effect_count == 0 || verified_effect_count != expected_effect_count {
            return Err(FoldError::UnverifiedCloseReceipt(
                "verified close receipt must cover all expected effects (verified == expected > 0)",
            ));
        }
        Ok(Self {
            receipt_id: receipt_id.to_owned(),
            cell_digest,
            expected_effect_count: ExactU128(expected_effect_count),
            verified_effect_count: ExactU128(verified_effect_count),
        })
    }

    pub fn receipt_id(&self) -> &str {
        &self.receipt_id
    }

    pub fn cell_digest(&self) -> &WireDigest {
        &self.cell_digest
    }

    pub const fn expected_effect_count(&self) -> u128 {
        self.expected_effect_count.value()
    }

    pub const fn verified_effect_count(&self) -> u128 {
        self.verified_effect_count.value()
    }
}

/// §25.4 `CloseDisposition` — closed state is constructible ONLY with a `VerifiedCloseReceipt`.
/// Unverified deserialization of `ClosedVerified` is refused fail-closed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum CloseDisposition {
    NotClosedSimFold,
    OpenPendingReceipts,
    BlockedIncompleteCoverage,
    ClosedVerified(VerifiedCloseReceipt),
}

impl CloseDisposition {
    pub const fn roster_name(&self) -> &'static str {
        match self {
            Self::NotClosedSimFold => "NotClosedSimFold",
            Self::OpenPendingReceipts => "OpenPendingReceipts",
            Self::BlockedIncompleteCoverage => "BlockedIncompleteCoverage",
            Self::ClosedVerified(_) => "ClosedVerified",
        }
    }

    pub const fn is_closed(&self) -> bool {
        matches!(self, Self::ClosedVerified(_))
    }

    pub fn closed(receipt: VerifiedCloseReceipt) -> Self {
        Self::ClosedVerified(receipt)
    }
}

impl<'de> Deserialize<'de> for CloseDisposition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(OpenDispositionVisitor)
    }
}

/// Reads the three open tags. A closed state refuses in both of its JSON shapes.
struct OpenDispositionVisitor;

impl<'de> Visitor<'de> for OpenDispositionVisitor {
    type Value = CloseDisposition;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an open CloseDisposition tag")
    }

    fn visit_str<E: serde::de::Error>(self, tag: &str) -> Result<Self::Value, E> {
        match tag {
            "NotClosedSimFold" => Ok(CloseDisposition::NotClosedSimFold),
            "OpenPendingReceipts" => Ok(CloseDisposition::OpenPendingReceipts),
            "BlockedIncompleteCoverage" => Ok(CloseDisposition::BlockedIncompleteCoverage),
            "ClosedVerified" => Err(E::custom(
                "FQUARRY-REF-507: CloseDisposition::ClosedVerified cannot be deserialized without an authenticated VerifiedCloseReceipt",
            )),
            other => Err(E::custom(format!(
                "unknown CloseDisposition variant `{other}`"
            ))),
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, _: A) -> Result<Self::Value, A::Error> {
        Err(serde::de::Error::custom(
            "FQUARRY-REF-507: CloseDisposition::ClosedVerified cannot be constructed from untrusted JSON",
        ))
    }
}

/// Verbatim §25.4 `CloseCell` owned by `BD-042.01` and consumed by `BD-042.02` & `BD-037.02`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseCell {
    pub coordinate: BookCoordinate,
    pub source_cut: EvidenceCutId,
    pub expected_effects: EffectManifestRef,
    pub fold: GrossFoldRef,
    pub disposition: CloseDisposition,
}

impl CloseCell {
    pub fn digest(&self) -> Result<WireDigest, FoldError> {
        self.coordinate.validate()?;
        jcs_blake3(CLOSE_CELL_DOMAIN_TAG, self)
    }
}

/// One active entry in the canonical effect manifest (source roster for `BD-042` parity).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EffectManifestEntry {
    pub transition_key: EffectTransitionKey,
    pub effect_key: DomainEffectKey,
    pub event_id: EconomicEventRef,
    pub source: SourceEventRef,
    pub posting_mode: PostingMode,
    pub event_digest: WireDigest,
}

/// Folded amount for one classified leg with once-only rounding and exact reconciled residual.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoldedLeg {
    pub event_id: EconomicEventRef,
    pub effect_key: DomainEffectKey,
    pub leg_id: String,
    pub kind: EconomicLegKind,
    pub side: PostingSide,
    pub account: AccountCode,
    pub posting_mode: PostingMode,
    pub money: Money,
    pub residual_major: ExactRatio,
    pub book_status: FoldBookStatus,
}

/// Per-leg-family totals keeping product, customer freight, carrier AP, fuel/detention,
/// taxes, and internal legs strictly separate (`ADR-ACCT-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegFamilySummary {
    pub kind: EconomicLegKind,
    pub leg_count: ExactU128,
    pub debit_cents: ExactI128,
    pub credit_cents: ExactI128,
    pub net_cents: ExactI128,
    pub residual_major_sum: ExactRatio,
    pub book_status: FoldBookStatus,
}

/// Complete deterministic gross fold over a book coordinate (`NotBookedInFA`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrossFold {
    pub coordinate: BookCoordinate,
    pub source_cut: EvidenceCutId,
    pub policy_digest: WireDigest,
    pub source_root: WireDigest,
    pub book_status: FoldBookStatus,
    pub no_claim_flags: NoClaimFlags,
    pub active_event_count: ExactU128,
    pub superseded_event_ids: Vec<EconomicEventRef>,
    pub effect_manifest: Vec<EffectManifestEntry>,
    pub leg_families: BTreeMap<EconomicLegKind, LegFamilySummary>,
    pub folded_legs: Vec<FoldedLeg>,
    pub gross_debits_cents: ExactI128,
    pub gross_credits_cents: ExactI128,
    pub net_cents: ExactI128,
    pub balanced: bool,
}

impl GrossFold {
    pub fn digest(&self) -> Result<WireDigest, FoldError> {
        jcs_blake3(GROSS_FOLD_DOMAIN_TAG, self)
    }

    pub fn family(&self, kind: EconomicLegKind) -> &LegFamilySummary {
        self.leg_families
            .get(&kind)
            .expect("all 6 EconomicLegKind entries are populated")
    }
}

/// Combined output of `fold_economic_events`: the `CloseCell`, `GrossFold`, and `fold_digest`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoldOutput {
    pub close_cell: CloseCell,
    pub gross_fold: GrossFold,
    pub fold_digest: WireDigest,
}

/// Gym settlement world score consumed by `BD-037.02` (`§32.5`, `NotBookedInFA`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldFoldScore {
    pub world_id: SimWorldId,
    pub cut: EvidenceCutId,
    pub policy_digest: WireDigest,
    pub source_root: WireDigest,
    pub close_cell: CloseCell,
    pub gross_fold: GrossFold,
    pub fold_digest: WireDigest,
    pub book_status: FoldBookStatus,
    pub no_claim_flags: NoClaimFlags,
}

/// One world's frozen money & coverage projection for `BD-042` held exact-cent FA parity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuditWorldProjection {
    pub world_id: SimWorldId,
    pub category: String,
    pub coordinate: BookCoordinate,
    pub source_cut: EvidenceCutId,
    pub policy_digest: WireDigest,
    pub source_root: WireDigest,
    pub expected_effects: EffectManifestRef,
    pub fold_digest: WireDigest,
    pub gross_debits_cents: ExactI128,
    pub gross_credits_cents: ExactI128,
    pub net_cents: ExactI128,
    pub leg_family_nets_cents: BTreeMap<EconomicLegKind, ExactI128>,
    pub source_roster: Vec<EffectManifestEntry>,
    pub book_status: FoldBookStatus,
}

/// Pre-parity immutable frozen audit sample (`ADR-ACCT-21`, `BD-042.01` step 5).
/// Private fields prevent post-freeze mutation; any edit attempt or candidate drift fails closed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FrozenAuditSample {
    schema: String,
    synthetic: bool,
    book_status: FoldBookStatus,
    no_claim_flags: NoClaimFlags,
    close_disposition_stage_roster: Vec<String>,
    capacity_derivation: FoldCapacityDerivation,
    projections: Vec<AuditWorldProjection>,
    freeze_digest: WireDigest,
}

#[derive(Serialize)]
struct FrozenAuditPayload<'a> {
    schema: &'a str,
    synthetic: bool,
    book_status: FoldBookStatus,
    no_claim_flags: NoClaimFlags,
    close_disposition_stage_roster: &'a [String],
    capacity_derivation: FoldCapacityDerivation,
    projections: &'a [AuditWorldProjection],
}

impl FrozenAuditSample {
    pub const SCHEMA_V1: &'static str = "fquarry.bd042_01.frozen_audit_sample.v1";

    /// Freeze a non-empty held audit sample of worlds, money projections, and source rosters
    /// BEFORE any FA parity comparison. Sorts canonically by `(world_id, coordinate)`.
    pub fn freeze(mut projections: Vec<AuditWorldProjection>) -> Result<Self, FoldError> {
        if projections.is_empty() {
            return Err(FoldError::InvalidInput(
                "frozen audit sample must contain at least one world projection",
            ));
        }
        for p in &projections {
            p.coordinate.validate()?;
            if p.category.trim().is_empty() {
                return Err(FoldError::InvalidInput(
                    "audit projection category must be non-empty",
                ));
            }
            if p.source_roster.is_empty() {
                return Err(FoldError::InvalidInput(
                    "audit projection source_roster must be non-empty",
                ));
            }
        }
        projections.sort_by(|a, b| {
            (&a.world_id, &a.coordinate, &a.category).cmp(&(
                &b.world_id,
                &b.coordinate,
                &b.category,
            ))
        });
        for pair in projections.windows(2) {
            if pair[0].world_id == pair[1].world_id && pair[0].coordinate == pair[1].coordinate {
                return Err(FoldError::InvalidInput(
                    "duplicate (world_id, coordinate) in frozen audit sample",
                ));
            }
        }
        let roster: Vec<String> = CLOSE_DISPOSITION_STAGE_ROSTER
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let payload = FrozenAuditPayload {
            schema: Self::SCHEMA_V1,
            synthetic: true,
            book_status: FoldBookStatus::NotBookedInFA,
            no_claim_flags: NoClaimFlags::FALSE,
            close_disposition_stage_roster: &roster,
            capacity_derivation: CAPACITY_DERIVATION,
            projections: &projections,
        };
        let freeze_digest = jcs_blake3(AUDIT_FREEZE_DOMAIN_TAG, &payload)?;
        Ok(Self {
            schema: Self::SCHEMA_V1.into(),
            synthetic: true,
            book_status: FoldBookStatus::NotBookedInFA,
            no_claim_flags: NoClaimFlags::FALSE,
            close_disposition_stage_roster: roster,
            capacity_derivation: CAPACITY_DERIVATION,
            projections,
            freeze_digest,
        })
    }

    pub fn schema(&self) -> &str {
        &self.schema
    }

    pub fn freeze_digest(&self) -> &WireDigest {
        &self.freeze_digest
    }

    pub fn projections(&self) -> &[AuditWorldProjection] {
        &self.projections
    }

    pub fn close_disposition_stage_roster(&self) -> &[String] {
        &self.close_disposition_stage_roster
    }

    pub const fn capacity_derivation(&self) -> FoldCapacityDerivation {
        self.capacity_derivation
    }

    pub const fn book_status(&self) -> FoldBookStatus {
        self.book_status
    }

    /// Always refuses post-freeze modification (`ADR-ACCT-21` pre-parity freeze discipline).
    pub fn attempt_edit_after_freeze(
        &self,
        _replacement: AuditWorldProjection,
    ) -> Result<(), FoldError> {
        Err(FoldError::FrozenAuditSampleImmutable(
            "frozen audit sample cannot be modified after freeze (ADR-ACCT-21)",
        ))
    }

    /// Verify that a candidate projection slice matches the frozen sample byte-for-byte
    /// across worlds, amounts, leg nets, coverage, and source rosters.
    pub fn verify_matches_frozen(
        &self,
        candidate: &[AuditWorldProjection],
    ) -> Result<(), FoldError> {
        let rebuilt = Self::freeze(candidate.to_vec())?;
        if rebuilt.freeze_digest != self.freeze_digest {
            return Err(FoldError::FrozenAuditSampleImmutable(
                "candidate audit projections or source roster differ from frozen audit sample",
            ));
        }
        Ok(())
    }
}

fn jcs_blake3<T: Serialize>(domain_tag: &[u8], value: &T) -> Result<WireDigest, FoldError> {
    let bytes = to_jcs_bytes(value, ENCODING_BUDGET).map_err(|e| FoldError::Wire(e.to_string()))?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain_tag);
    hasher.update(&bytes);
    WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
        .map_err(|e| FoldError::Wire(e.to_string()))
}

/// Deterministic pure-Rust in-gym fold over `EconomicEvent` records for one `BookCoordinate`.
///
/// Order-independent and batching-independent (`INV-GYM-1`, `INV-P5`):
/// - Refuses duplicate `DomainEffectKey` or duplicate `EconomicEventRef`.
/// - Resolves `supersedes` chains so every superseded predecessor is replaced exactly once.
/// - Rounds each leg ONCE at the posting boundary using `fquarry-core::money::ExactMoney::post()`.
/// - Requires one complete money basis; no FX, price-date or policy rebasing is inferred.
/// - Keeps all six `EconomicLegKind` families strictly separate.
/// - Labels every output `FoldBookStatus::NotBookedInFA` and `CloseDisposition::NotClosedSimFold`.
pub fn fold_economic_events(
    coordinate: &BookCoordinate,
    source_cut: &EvidenceCutId,
    policy_digest: &WireDigest,
    events: &[EconomicEvent],
) -> Result<FoldOutput, FoldError> {
    coordinate.validate()?;

    let mut by_id: BTreeMap<EconomicEventRef, &EconomicEvent> = BTreeMap::new();
    let mut seen_effects: BTreeSet<DomainEffectKey> = BTreeSet::new();

    for ev in events {
        ev.validate()?;
        if ev.entity != coordinate.entity {
            return Err(FoldError::ScopeMismatch(format!(
                "event `{}` entity `{}` != coordinate entity `{}`",
                ev.event_id, ev.entity, coordinate.entity
            )));
        }
        if &ev.recorded_cut != source_cut {
            return Err(FoldError::ScopeMismatch(format!(
                "event `{}` recorded_cut `{}` != source_cut `{}`",
                ev.event_id, ev.recorded_cut, source_cut
            )));
        }
        if !seen_effects.insert(ev.effect_key.clone()) {
            return Err(FoldError::DuplicateEffectKey(format!(
                "duplicate DomainEffectKey `{}` refused (never double-counted)",
                ev.effect_key
            )));
        }
        if by_id.insert(ev.event_id.clone(), ev).is_some() {
            return Err(FoldError::DuplicateEventId(format!(
                "duplicate EconomicEventRef `{}` refused",
                ev.event_id
            )));
        }
    }

    // Resolve supersession graph deterministically (independent of arrival order).
    let mut superseded_by: BTreeMap<EconomicEventRef, EconomicEventRef> = BTreeMap::new();
    for (id, ev) in &by_id {
        if let Some(target) = &ev.supersedes {
            if !by_id.contains_key(target) {
                return Err(FoldError::SupersessionTargetMissing(format!(
                    "event `{id}` supersedes missing predecessor `{target}`"
                )));
            }
            if superseded_by.insert(target.clone(), id.clone()).is_some() {
                return Err(FoldError::DuplicateSupersession(format!(
                    "predecessor `{target}` superseded more than once"
                )));
            }
        }
    }
    // Cycle detection across supersession pointers.
    for start in by_id.keys() {
        let mut cursor = start;
        let mut visited = BTreeSet::new();
        while let Some(next) = by_id.get(cursor).and_then(|e| e.supersedes.as_ref()) {
            if !visited.insert(cursor) {
                return Err(FoldError::SupersessionCycle(format!(
                    "supersession cycle detected involving `{start}`"
                )));
            }
            cursor = next;
        }
    }

    let superseded_event_ids: Vec<EconomicEventRef> = superseded_by.keys().cloned().collect();

    // Active (non-superseded) events sorted canonically by (transition_key, effect_key, event_id).
    let mut active_events: Vec<&EconomicEvent> = by_id
        .iter()
        .filter(|(id, _)| !superseded_by.contains_key(*id))
        .map(|(_, ev)| *ev)
        .collect();
    active_events.sort_by(|a, b| {
        (&a.transition_key, &a.effect_key, &a.event_id).cmp(&(
            &b.transition_key,
            &b.effect_key,
            &b.event_id,
        ))
    });

    // Build source root across all canonically sorted input events (predecessors + active).
    let mut all_source_rows: Vec<(EconomicEventRef, SourceEventRef, WireDigest)> =
        Vec::with_capacity(by_id.len());
    for (id, ev) in &by_id {
        all_source_rows.push((id.clone(), ev.source.clone(), ev.digest()?));
    }
    let source_root = jcs_blake3(SOURCE_ROOT_DOMAIN_TAG, &all_source_rows)?;

    // Initialize all 6 leg families explicitly so every leg family is always reported separately.
    let mut leg_families: BTreeMap<EconomicLegKind, LegFamilySummary> = BTreeMap::new();
    for kind in EconomicLegKind::ALL {
        leg_families.insert(
            kind,
            LegFamilySummary {
                kind,
                leg_count: ExactU128(0),
                debit_cents: ExactI128(0),
                credit_cents: ExactI128(0),
                net_cents: ExactI128(0),
                residual_major_sum: ExactRatio::from_integer(0),
                book_status: FoldBookStatus::NotBookedInFA,
            },
        );
    }

    let mut effect_manifest: Vec<EffectManifestEntry> = Vec::with_capacity(active_events.len());
    let mut folded_legs: Vec<FoldedLeg> = Vec::new();
    let mut gross_debits: i128 = 0;
    let mut gross_credits: i128 = 0;
    let mut fold_basis: Option<MoneyBasis> = None;

    for ev in &active_events {
        effect_manifest.push(EffectManifestEntry {
            transition_key: ev.transition_key.clone(),
            effect_key: ev.effect_key.clone(),
            event_id: ev.event_id.clone(),
            source: ev.source.clone(),
            posting_mode: ev.posting_mode,
            event_digest: ev.digest()?,
        });

        let mut sorted_legs: Vec<_> = ev.legs.iter().collect();
        sorted_legs.sort_by(|a, b| {
            (a.kind, &a.leg_id, a.side, &a.account).cmp(&(b.kind, &b.leg_id, b.side, &b.account))
        });

        for leg in sorted_legs {
            let posted = leg.amount.post()?;
            let basis = posted.money.basis();
            match &fold_basis {
                None => fold_basis = Some(basis.clone()),
                Some(expected) => {
                    if expected != basis {
                        return Err(FoldError::Money(MoneyError::IncompatibleBasis));
                    }
                }
            }
            let cents = posted.money.minor_units();
            let fam = leg_families
                .get_mut(&leg.kind)
                .expect("all 6 families initialized");
            fam.leg_count = ExactU128(
                fam.leg_count
                    .value()
                    .checked_add(1)
                    .ok_or(MoneyError::Overflow)?,
            );
            match leg.side {
                PostingSide::Debit => {
                    fam.debit_cents = ExactI128(
                        fam.debit_cents
                            .0
                            .checked_add(cents)
                            .ok_or(MoneyError::Overflow)?,
                    );
                    gross_debits = gross_debits
                        .checked_add(cents)
                        .ok_or(MoneyError::Overflow)?;
                }
                PostingSide::Credit => {
                    fam.credit_cents = ExactI128(
                        fam.credit_cents
                            .0
                            .checked_add(cents)
                            .ok_or(MoneyError::Overflow)?,
                    );
                    gross_credits = gross_credits
                        .checked_add(cents)
                        .ok_or(MoneyError::Overflow)?;
                }
            }
            fam.net_cents = ExactI128(
                fam.debit_cents
                    .0
                    .checked_sub(fam.credit_cents.0)
                    .ok_or(MoneyError::Overflow)?,
            );
            fam.residual_major_sum = fam.residual_major_sum.checked_add(posted.residual_major)?;

            folded_legs.push(FoldedLeg {
                event_id: ev.event_id.clone(),
                effect_key: ev.effect_key.clone(),
                leg_id: leg.leg_id.clone(),
                kind: leg.kind,
                side: leg.side,
                account: leg.account.clone(),
                posting_mode: ev.posting_mode,
                money: posted.money,
                residual_major: posted.residual_major,
                book_status: FoldBookStatus::NotBookedInFA,
            });
        }
    }

    let net_cents = gross_debits
        .checked_sub(gross_credits)
        .ok_or(MoneyError::Overflow)?;
    let manifest_digest = jcs_blake3(EFFECT_MANIFEST_DOMAIN_TAG, &effect_manifest)?;
    let expected_effects = EffectManifestRef {
        digest: manifest_digest,
        expected_effect_count: ExactU128(effect_manifest.len() as u128),
    };

    let gross_fold = GrossFold {
        coordinate: coordinate.clone(),
        source_cut: source_cut.clone(),
        policy_digest: policy_digest.clone(),
        source_root,
        book_status: FoldBookStatus::NotBookedInFA,
        no_claim_flags: NoClaimFlags::FALSE,
        active_event_count: ExactU128(active_events.len() as u128),
        superseded_event_ids,
        effect_manifest,
        leg_families,
        folded_legs,
        gross_debits_cents: ExactI128(gross_debits),
        gross_credits_cents: ExactI128(gross_credits),
        net_cents: ExactI128(net_cents),
        balanced: net_cents == 0,
    };
    let fold_digest = gross_fold.digest()?;

    let close_cell = CloseCell {
        coordinate: coordinate.clone(),
        source_cut: source_cut.clone(),
        expected_effects,
        fold: GrossFoldRef {
            digest: fold_digest.clone(),
            book_status: FoldBookStatus::NotBookedInFA,
        },
        disposition: CloseDisposition::NotClosedSimFold,
    };

    Ok(FoldOutput {
        close_cell,
        gross_fold,
        fold_digest,
    })
}

/// Fold events delivered across arbitrary batch boundaries; yields byte-identical `FoldOutput`
/// independent of batch partitioning or within-transition arrival order (`INV-GYM-1`, `INV-P5`).
pub fn fold_event_batches(
    coordinate: &BookCoordinate,
    source_cut: &EvidenceCutId,
    policy_digest: &WireDigest,
    batches: &[Vec<EconomicEvent>],
) -> Result<FoldOutput, FoldError> {
    let flat: Vec<EconomicEvent> = batches.iter().flat_map(|b| b.iter().cloned()).collect();
    fold_economic_events(coordinate, source_cut, policy_digest, &flat)
}

/// Score one assigned gym world for `BD-037.02` settlement, reporting cut, policy digest,
/// source root, `CloseCell`, and `NotBookedInFA` (`ADR-ACCT-02`, `ADR-ACCT-21`).
pub fn score_world_fold(
    world_id: SimWorldId,
    coordinate: &BookCoordinate,
    source_cut: &EvidenceCutId,
    policy_digest: &WireDigest,
    events: &[EconomicEvent],
) -> Result<WorldFoldScore, FoldError> {
    let out = fold_economic_events(coordinate, source_cut, policy_digest, events)?;
    Ok(WorldFoldScore {
        world_id,
        cut: source_cut.clone(),
        policy_digest: policy_digest.clone(),
        source_root: out.gross_fold.source_root.clone(),
        close_cell: out.close_cell,
        gross_fold: out.gross_fold,
        fold_digest: out.fold_digest,
        book_status: FoldBookStatus::NotBookedInFA,
        no_claim_flags: NoClaimFlags::FALSE,
    })
}

/// Build an `AuditWorldProjection` directly from a `WorldFoldScore` for pre-parity freezing.
pub fn project_world_for_audit(score: &WorldFoldScore, category: &str) -> AuditWorldProjection {
    let mut leg_family_nets_cents = BTreeMap::new();
    for (k, v) in &score.gross_fold.leg_families {
        leg_family_nets_cents.insert(*k, v.net_cents);
    }
    AuditWorldProjection {
        world_id: score.world_id.clone(),
        category: category.to_owned(),
        coordinate: score.close_cell.coordinate.clone(),
        source_cut: score.cut.clone(),
        policy_digest: score.policy_digest.clone(),
        source_root: score.source_root.clone(),
        expected_effects: score.close_cell.expected_effects.clone(),
        fold_digest: score.fold_digest.clone(),
        gross_debits_cents: score.gross_fold.gross_debits_cents,
        gross_credits_cents: score.gross_fold.gross_credits_cents,
        net_cents: score.gross_fold.net_cents,
        leg_family_nets_cents,
        source_roster: score.gross_fold.effect_manifest.clone(),
        book_status: FoldBookStatus::NotBookedInFA,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fquarry_core::contract::economic::{EconomicEventLeg, EconomicLegAmount, PolicyRef};
    use fquarry_core::ids::OccurrenceId;
    use fquarry_core::money::{
        Currency, ExactMoney, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
        PriceBasis, PricePerimeter, RebateBasis, TaxBasis,
    };
    use fquarry_wire::exact::PosixNanos;
    use serde_json::{Value, json};

    fn money_basis() -> MoneyBasis {
        MoneyBasis::new(
            FaUnitRef::new("synthetic/USD", "v1").unwrap(),
            Currency::new("USD").unwrap(),
            2,
            PosixNanos(0),
            "synthetic-period",
            PriceBasis {
                freight: FreightResponsibility::FobPlant,
                freight_adjustment: FreightAdjustment::FreightSeparated,
                perimeter: PricePerimeter::Reported,
                mix: MixConvention::Observed,
                rebates: RebateBasis::Net,
                tax: TaxBasis::Exclusive,
            },
        )
        .unwrap()
    }

    fn event(id: &str, amount: ExactRatio, basis: MoneyBasis) -> EconomicEvent {
        let leg = |side: PostingSide, account: &str| EconomicEventLeg {
            leg_id: account.to_owned(),
            kind: EconomicLegKind::Product,
            side,
            account: AccountCode::new(account).unwrap(),
            amount: EconomicLegAmount::Exact(ExactMoney::new(basis.clone(), amount)),
            freight_role: None,
            carrier: None,
            freight_leg_class: None,
            lot: None,
        };
        EconomicEvent {
            event_id: EconomicEventRef::new(id).unwrap(),
            effect_key: DomainEffectKey::new(&format!("effect-{id}")).unwrap(),
            transition_key: EffectTransitionKey::new(&format!("transition-{id}")).unwrap(),
            occurrence: OccurrenceId::new(&format!("occurrence-{id}")).unwrap(),
            entity: EntityId::new("synthetic-company").unwrap(),
            source: SourceEventRef::new(&format!("source-{id}")).unwrap(),
            custody: None,
            effective: PosixNanos(0),
            recorded_cut: EvidenceCutId::new("synthetic-cut").unwrap(),
            policy: PolicyRef::new("synthetic-policy").unwrap(),
            supersedes: None,
            posting_mode: PostingMode::Standard,
            control_transfer_point: None,
            transfer_title_cutoff: None,
            legs: vec![
                leg(PostingSide::Debit, "receivable"),
                leg(PostingSide::Credit, "revenue"),
            ],
        }
    }

    fn fold(events: &[EconomicEvent]) -> Result<FoldOutput, FoldError> {
        fold_economic_events(
            &BookCoordinate::new(
                EntityId::new("synthetic-company").unwrap(),
                "synthetic-book-basis",
                "synthetic-period",
            )
            .unwrap(),
            &EvidenceCutId::new("synthetic-cut").unwrap(),
            &WireDigest::parse_hex(&"11".repeat(32)).unwrap(),
            events,
        )
    }

    #[test]
    fn same_basis_fold_replaces_corrections_once_with_exact_residuals() {
        let first = event(
            "first",
            ExactRatio::new(25_005, 1000).unwrap(),
            money_basis(),
        );
        let partial = event("partial", ExactRatio::from_integer(10), money_basis());
        let mut corrected = event(
            "corrected",
            ExactRatio::new(24_005, 1000).unwrap(),
            money_basis(),
        );
        corrected.supersedes = Some(first.event_id.clone());
        corrected.posting_mode = PostingMode::Adjustment;
        let events = [first, partial, corrected];
        let out = fold(&events).unwrap();

        // DERIVATION: the replacement's $24.005 rounds half-even to $24.00,
        // leaving +$0.005 per leg; the other shipment contributes $10.00.
        assert_eq!(out.gross_fold.active_event_count, ExactU128(2));
        assert_eq!(out.gross_fold.gross_debits_cents, ExactI128(3400));
        assert_eq!(out.gross_fold.gross_credits_cents, ExactI128(3400));
        assert_eq!(out.gross_fold.net_cents, ExactI128(0));
        assert!(out.gross_fold.balanced);
        assert_eq!(
            out.gross_fold.superseded_event_ids,
            [events[0].event_id.clone()]
        );
        assert_eq!(out.gross_fold.effect_manifest.len(), 2);
        assert_eq!(out.gross_fold.folded_legs.len(), 4);
        assert_eq!(
            out.gross_fold
                .family(EconomicLegKind::Product)
                .residual_major_sum,
            ExactRatio::new(1, 100).unwrap(),
        );
        assert_eq!(
            out.close_cell.disposition,
            CloseDisposition::NotClosedSimFold
        );
        for leg in &out.gross_fold.folded_legs {
            assert_eq!(leg.money.basis(), &money_basis());
            assert_eq!(leg.book_status, FoldBookStatus::NotBookedInFA);
        }
        let reversed = events.iter().rev().cloned().collect::<Vec<_>>();
        assert_eq!(out, fold(&reversed).unwrap());
        let batches = vec![vec![events[2].clone()], events[..2].to_vec()];
        assert_eq!(
            out,
            fold_event_batches(
                &out.close_cell.coordinate,
                &out.close_cell.source_cut,
                &out.gross_fold.policy_digest,
                &batches,
            )
            .unwrap(),
        );
    }

    #[test]
    fn fold_refuses_each_incompatible_money_basis_axis() {
        let changes = [
            (
                vec!["unit"],
                serde_json::to_value(FaUnitRef::new("synthetic/USD", "v2").unwrap()).unwrap(),
            ),
            (vec!["currency"], json!("EUR")),
            (vec!["decimal_places"], json!(3)),
            (vec!["price_date"], json!("1")),
            (vec!["period_basis"], json!("another-period")),
            (vec!["rounding"], json!("TexasHalfUp")),
            (vec!["price", "freight"], json!("Delivered")),
            (vec!["price", "freight_adjustment"], json!("Unadjusted")),
            (vec!["price", "perimeter"], json!("Organic")),
            (vec!["price", "mix"], json!("MatchedCohort")),
            (vec!["price", "rebates"], json!("Gross")),
            (vec!["price", "tax"], json!("Inclusive")),
        ];
        for (path, changed) in changes {
            let mut encoded: Value = serde_json::to_value(money_basis()).unwrap();
            let mut axis = &mut encoded;
            for key in &path {
                axis = axis.get_mut(*key).expect("existing MoneyBasis axis");
            }
            *axis = changed;
            let other = serde_json::from_value(encoded).unwrap();
            let error = fold(&[
                event("first", ExactRatio::from_integer(1), money_basis()),
                event("second", ExactRatio::from_integer(1), other),
            ])
            .unwrap_err();
            assert!(
                matches!(error, FoldError::Money(MoneyError::IncompatibleBasis)),
                "money basis axis {} must not be erased by folding",
                path.join("."),
            );
        }
    }

    #[test]
    fn fold_refuses_aggregate_overflow_with_individually_valid_events() {
        let maximum = event(
            "maximum",
            ExactRatio::new(i128::MAX, 100).unwrap(),
            money_basis(),
        );
        let accepted = fold(std::slice::from_ref(&maximum)).unwrap();
        assert_eq!(accepted.gross_fold.gross_debits_cents, ExactI128(i128::MAX));
        assert_eq!(
            accepted.gross_fold.gross_credits_cents,
            ExactI128(i128::MAX)
        );
        assert!(accepted.gross_fold.balanced);
        let one_cent = event("one-cent", ExactRatio::new(1, 100).unwrap(), money_basis());
        let error = fold(&[maximum, one_cent]).unwrap_err();
        assert!(matches!(error, FoldError::Money(MoneyError::Overflow)));
        assert_eq!((error.code(), error.exit_code()), ("FQUARRY-REF-104", 3));
    }

    #[test]
    fn untrusted_json_yields_only_open_dispositions() {
        for open in [
            CloseDisposition::NotClosedSimFold,
            CloseDisposition::OpenPendingReceipts,
            CloseDisposition::BlockedIncompleteCoverage,
        ] {
            let text = serde_json::to_string(&open).unwrap();
            assert_eq!(
                serde_json::from_str::<CloseDisposition>(&text).unwrap(),
                open
            );
        }
        for closed in [
            r#""ClosedVerified""#,
            r#"{"ClosedVerified":{"verified_effect_count":"1"}}"#,
            "{}",
        ] {
            let error = serde_json::from_str::<CloseDisposition>(closed).unwrap_err();
            assert!(
                error.to_string().contains("FQUARRY-REF-507"),
                "{closed}: {error}"
            );
        }
        for malformed in [
            r#""Closed""#,
            "1",
            "null",
            "true",
            r#"["NotClosedSimFold"]"#,
        ] {
            assert!(
                serde_json::from_str::<CloseDisposition>(malformed).is_err(),
                "{malformed}"
            );
        }
    }
}
