//! `BD-054` (`INT-SLICE-001..005`, WP-30) — M0 vertical slices on the verification runner.
//!
//! Every slice drives the REAL M0 workspace crates end-to-end (`fquarry-core::units`,
//! `fquarry-core::money`, `fquarry-core::contract`, `fquarry-core::data_contract`,
//! `fquarry-ledger::{cas, cell, reservation, reservation_cell}`, `fquarry-sealer`,
//! `fquarry-wire::fa_intent`) with zero local redefinition of `FaIntentEnvelope` (`BD-003`)
//! or `DecisionCard` (`BD-006`) and zero silent digest fallbacks.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ed25519_dalek::{SigningKey, VerifyingKey};
use fquarry_core::contract::{
    ActivityAlias, ClaimError, ClaimScope, CompatibleWorldWitness, CountedActivityId,
    CountedMember, DECISION_CARD_SCHEMA_V1, DecisionActionOption, DecisionActionSet,
    DecisionAuthorityGroup, DecisionCard, DecisionCardError, DecisionEvaluationGroup,
    DecisionEvidenceCostGroup, DecisionEvidenceGroup, DecisionIdentityAndScope,
    DecisionReversalsGroup, DerivationRecipeId, EvidenceClass, EvidenceValueCriterion,
    MeasurandFamily, MeasurandId, ObservationOperatorId, PopulationGrain, PopulationManifest,
    QuantityClaim, ReviewReceiptRef, SourceEvidence, SourceRecordId, SumRecipe, ValueState,
    aggregate_quantities, aggregate_with_aliases,
};
use fquarry_core::ids::{
    CardId, ClaimId, CountedFlowId, DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId,
    MethodEditionId, OccurrenceId, RevisionId, SimRunId, SimWorldId, SiteCalendarId, SupportId,
    UnitId, WitnessRef, WorldRef as CoreWorldRef,
};
use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    Money, MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis, UnitRate,
};
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
};
use fquarry_core::units::{
    ConversionCard, MassBasisPair, MassState, MoistureBasisBridge, MoistureFraction,
    MoistureFractionBasis, Qty, QtyBasis, QuantityRecord, TonDenominator, TonUnit, UnitsError,
};
use fquarry_ledger::cas::{CasStore, ExchangeExpectation, StoreLimits};
use fquarry_ledger::cell::{Cell, CellError, CommittedAppend};
use fquarry_ledger::effect::{EffectIdentity, EffectPhase, EffectRequest, FrameDisposition};
use fquarry_ledger::journal::{AppendKind, JournalContext, JournalLimits, VerifiedJournal};
use fquarry_ledger::reservation::{
    ReservationConfig, ReservationLimits, ReservationOperation, ReservationScope, ResourceAmounts,
    ResourceSpec,
};
use fquarry_ledger::reservation_cell::{admit_reservation, replay_reservations};
use fquarry_sealer::open::ReleaseProjection;
use fquarry_sealer::seeds::{OpaqueHandle, SeedMaterial};
use fquarry_sealer::truth::{
    AdmissionAllowlist, FrozenArtifactDescriptor, ScopedAttestation, SealedActionRequest,
    SealedCustodyFixture, SealerEngine,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::DegradeReason;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use fquarry_wire::fa_intent::{FA_INTENT_SCHEMA_V1, FaIntentEnvelope, PostSlotKey};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WorldRef as WireWorldRef};
use serde::{Deserialize, Serialize};
use tempfile::tempdir;

use crate::canonical::{Digest, canonical_json_digest, to_canonical_json_bytes};

mod captured;
pub use captured::{CapturedRecord, Slice001Result, run_int_slice_001, write_invented_record};

/// Expected ordered slice IDs run by `xtask slices` (`BD-054`).
pub const M0_SLICE_IDS: &[&str] = &[
    "INT-SLICE-001",
    "INT-SLICE-002",
    "INT-SLICE-003",
    "INT-SLICE-004",
    "INT-SLICE-005",
];

fn wire_digest_of(bytes: &[u8]) -> WireDigest {
    let hex = blake3::hash(bytes).to_hex().to_string();
    WireDigest::parse_hex(&hex).expect("blake3 hex is always valid WireDigest")
}

fn encode_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn usd_basis(freight: FreightResponsibility, period: &str) -> MoneyBasis {
    let price = PriceBasis {
        freight,
        freight_adjustment: FreightAdjustment::Unadjusted,
        perimeter: PricePerimeter::Reported,
        mix: MixConvention::Observed,
        rebates: RebateBasis::Net,
        tax: TaxBasis::Exclusive,
    };
    MoneyBasis::new(
        FaUnitRef::new("USD", "2026.1").expect("fa unit"),
        Currency::new("USD").expect("currency"),
        2,
        PosixNanos(1_780_000_000_000_000_000),
        period,
        price,
    )
    .expect("money basis")
    .with_rounding_policy(RoundingPolicy::HalfEven)
}

/// Ordered slice step link specification validated by the roster loader (`BD-054` AC #6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SliceRosterSpec {
    pub slice_id: String,
    pub expected_links: Vec<String>,
}

/// Canonical expected link rosters for all five M0 vertical slices.
pub fn m0_slice_roster(slice_id: &str) -> Option<SliceRosterSpec> {
    let links: &[&str] = match slice_id {
        "INT-SLICE-001" => &[
            "mirror-cas-store",
            "data-contract-licence",
            "dialect-parse-and-cut",
            "typed-claim",
            "cas-receipt",
        ],
        "INT-SLICE-002" => &[
            "fixture-slate-mass",
            "custody-lot-cell",
            "reservation-and-ticket",
            "invoice-event",
            "fa-outbox-intent",
        ],
        "INT-SLICE-003" => &[
            "ticket-correction-cell",
            "population-reconciliation",
            "invoice-adjustment",
            "net-cash-outbox",
        ],
        "INT-SLICE-004" => &[
            "ka-agg-26-regret",
            "decision-card-validate",
            "incomplete-card-controls",
        ],
        "INT-SLICE-005" => &[
            "sealer-vault-seal",
            "paired-arms-execute",
            "paired-receipt-verify",
        ],
        _ => return None,
    };
    Some(SliceRosterSpec {
        slice_id: slice_id.to_owned(),
        expected_links: links.iter().map(|s| (*s).to_owned()).collect(),
    })
}

/// Reject any missing, reordered, or duplicate link against a slice's declared step roster.
pub fn validate_slice_link_order(
    roster: &SliceRosterSpec,
    observed_links: &[String],
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for link in observed_links {
        if !seen.insert(link.as_str()) {
            return Err(format!(
                "slice `{}` contains duplicate link `{link}`",
                roster.slice_id
            ));
        }
    }
    if observed_links != roster.expected_links {
        return Err(format!(
            "slice `{}` link mismatch: expected {:?}, got {:?}",
            roster.slice_id, roster.expected_links, observed_links
        ));
    }
    Ok(())
}

/// Per-slice disposition record emitted by `xtask slices` (`BD-054` §6.5 capability treatment).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SliceDispositionRecord {
    pub slice_id: String,
    pub build_digest: Digest,
    pub disposition: String, // "PassSelfVerified" | "Fail"
    pub links_executed: Vec<String>,
    pub output_digest: Digest,
    pub first_failing_link: Option<String>,
    pub negative_controls_passed: bool,
    pub synthetic: bool,
}

/// Complete build-level summary emitted by `xtask slices`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlicesRunSummary {
    pub build_digest: Digest,
    pub all_passed: bool,
    pub slices: Vec<SliceDispositionRecord>,
}

/// Typed slice refusal carrying exact refusal code, exit code, failing link, and completed links.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SliceRefusal {
    pub refusal_code: String,
    pub exit_code: u8,
    pub detail: String,
    pub failing_link: String,
    pub completed_links: Vec<String>,
}

/// Slice results carry the refusal boxed: `SliceRefusal` is larger than clippy's `result_large_err`
/// threshold, and boxing keeps every `Result` small without changing what a refusal records.
pub type SliceError = Box<SliceRefusal>;

impl SliceRefusal {
    fn new(
        refusal_code: &str,
        exit_code: u8,
        failing_link: &str,
        completed_links: Vec<String>,
        detail: impl Into<String>,
    ) -> SliceError {
        Box::new(Self {
            refusal_code: refusal_code.to_owned(),
            exit_code,
            detail: detail.into(),
            failing_link: failing_link.to_owned(),
            completed_links,
        })
    }
}

// ============================================================================
// INT-SLICE-002: parcel -> slate -> real Cell reservation -> ticket -> invoice -> CAS FA outbox
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice002Result {
    pub wet_st: String,
    pub dry_st: String,
    pub water_st: String,
    pub mass_conserved_exact: bool,
    pub invoice_minor_units: ExactI128,
    pub remaining_physical_centi_st: u64,
    pub reservation_effect_key: String,
    pub journal_tip_digest: WireDigest,
    pub retry_added_second_effect: bool,
    pub conflict_refused: bool,
    pub book_status: String, // "NotBookedInFA"
    pub outbox_cas_digest: WireDigest,
    pub fa_outbox_intent: FaIntentEnvelope,
}

/// Build an exact `MassBasisPair` (wet = dry + water) from wet mass in hundredths of a short ton
/// and wet-basis moisture in basis points (e.g., `2500` = `25.00 st`, `400` = `4.00%`).
pub fn conserve_parcel_mass(
    wet_centi_st: u64,
    water_bps_wet: u64,
) -> Result<MassBasisPair, UnitsError> {
    let wet_basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::ShippedExternal,
    };
    let at = PosixNanos(1_780_000_000_000_000_000);
    let valid = HalfOpenInterval::new(
        PosixNanos(1_767_225_600_000_000_000),
        PosixNanos(1_798_761_600_000_000_000),
    )
    .expect("valid interval");
    let support = SupportId::new("support:quarry:analog-01:scale-1").expect("sup");
    let cut = EvidenceCutId::new("cut:m0:slice-002").expect("cut");
    let flow = CountedFlowId::new("flow:m0:parcel-001").expect("flow");
    let method = MethodEditionId::new("astm-c566-2019").expect("method");

    let wet_rec = QuantityRecord {
        quantity: Qty::with_basis(
            ExactRatio::new(wet_centi_st as i128, 100).expect("wet ratio"),
            wet_basis,
        ),
        support: support.clone(),
        cut: cut.clone(),
        counted_flow: flow.clone(),
    };
    let moisture = MoistureFraction::new(
        ExactRatio::new(water_bps_wet as i128, 10_000).expect("water ratio"),
        Some(MoistureFractionBasis::WetBasis),
    )?;
    let card = ConversionCard {
        id: CardId::new("card:moisture:m0:001").expect("card"),
        moisture_claim: ClaimId::new("claim:moisture:m0:001").expect("claim"),
        method: method.clone(),
        valid,
        support,
        cut,
        counted_flow: flow,
        fraction: moisture,
    };
    let bridge = MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card)?;
    bridge.mass_pair(&wet_rec, &method, at)
}

/// Price a `Qty` at `rate_cents_per_st` using `fquarry-core::money::UnitRate` (applies BD-005
/// HalfEven rounding once at the posting boundary; refuses mismatched wet/dry basis!).
pub fn price_quantity_on_basis(
    qty: &Qty,
    rate_cents_per_st: i128,
    rate_qty_basis: QtyBasis,
) -> Result<Money, UnitsError> {
    let mb = usd_basis(FreightResponsibility::FobPlant, "2026-05");
    let rate = UnitRate::new(
        ExactRatio::new(rate_cents_per_st, 100).expect("rate ratio"),
        mb,
        rate_qty_basis.id()?,
    );
    let exact = qty.charge(&rate)?;
    let posting = exact.post()?;
    Ok(posting.money)
}

fn build_slice_reservation_config(
    cell_name: &str,
    run_id: &str,
    cut_id: &str,
    opening_centi_st: u128,
) -> ReservationConfig {
    let ctx = JournalContext::new(
        cell_name,
        SimRunId::new(run_id).expect("run"),
        SimWorldId::new("world:analog-01").expect("world"),
        EvidenceCutId::new(cut_id).expect("cut"),
    )
    .expect("journal context");
    ReservationConfig::new(
        ctx,
        ReservationScope {
            asset: EntityId::new("site:analog-01:lot-57").expect("asset"),
            support: SupportId::new("support:quarry:analog-01:scale-1").expect("support"),
            interval: HalfOpenInterval::new(
                PosixNanos(1_767_225_600_000_000_000),
                PosixNanos(1_798_761_600_000_000_000),
            )
            .expect("interval"),
        },
        vec![
            ResourceSpec::new(
                "wet_centi_st",
                UnitId::new("centi-short-ton-wet").expect("unit"),
                "0.01-short-ton-wet",
                opening_centi_st,
            )
            .expect("stock spec"),
            ResourceSpec::new(
                "scale_slots",
                UnitId::new("scale-slot").expect("unit"),
                "one-scale-slot",
                20,
            )
            .expect("slots spec"),
        ],
    )
    .expect("reservation config")
}

fn res_amounts(wet_centi_st: u128, scale_slots: u128) -> ResourceAmounts {
    [
        ("wet_centi_st".to_owned(), ExactU128(wet_centi_st)),
        ("scale_slots".to_owned(), ExactU128(scale_slots)),
    ]
    .into_iter()
    .collect()
}

fn build_res_request(
    config: &ReservationConfig,
    occurrence: &str,
    effect: &str,
    transition: &str,
    predecessor: Option<&str>,
    operation: ReservationOperation,
) -> EffectRequest {
    let phase = match operation {
        ReservationOperation::Reserve { .. } => EffectPhase::Reserved,
        ReservationOperation::Fulfil { .. } => EffectPhase::Fulfilled,
        ReservationOperation::Correct { .. } => EffectPhase::Corrected,
        ReservationOperation::Release { .. } => EffectPhase::Released,
    };
    config
        .request(
            EffectIdentity {
                occurrence: OccurrenceId::new(occurrence).expect("occ"),
                effect: DomainEffectKey::new(effect).expect("eff"),
                transition: EffectTransitionKey::new(transition).expect("trans"),
                phase,
                predecessor: predecessor.map(|p| EffectTransitionKey::new(p).expect("pred")),
            },
            PosixNanos(1_780_000_000_000_000_000),
            operation,
            DecodeBudget::standard(),
        )
        .expect("reservation request")
}

fn commit_res(
    cell: &Cell,
    config: &ReservationConfig,
    req: &EffectRequest,
) -> Result<CommittedAppend, CellError> {
    let verified = cell.read()?;
    cell.claim_writer()?
        .commit(verified.tip(), req, |history, r| {
            admit_reservation(
                config,
                history,
                r,
                ReservationLimits::default(),
                DecodeBudget::standard(),
            )
        })
}

fn persist_fa_intent_in_cas(
    cas: &CasStore,
    cut: &EvidenceCutId,
    parent: ExpectedParent,
    intent: &FaIntentEnvelope,
) -> Result<(WireDigest, FaIntentEnvelope), String> {
    let budget = DecodeBudget::standard();
    let jcs = intent
        .to_canonical_jcs_bytes(budget)
        .map_err(|e| e.to_string())?;
    let exp = ExchangeExpectation::new(
        "fa.outbox.intent.v1",
        cut,
        parent,
        "xtask-slices-bd054",
        "sim-fa-outbox",
        BodyEncoding::CanonicalJson,
    )
    .map_err(|e| e.to_string())?;
    let manifest = exp.manifest_for(&jcs).map_err(|e| e.to_string())?;
    let ex_ref = cas
        .put_exchange(&jcs, &manifest, &exp)
        .map_err(|e| e.to_string())?;
    let loaded = cas.get_exchange(&ex_ref, &exp).map_err(|e| e.to_string())?;
    let (decoded, _) = fquarry_wire::fa_intent::decode_fa_intent_strict(&loaded.body, budget)
        .map_err(|e| e.to_string())?;
    Ok((ex_ref.digest().clone(), decoded))
}

/// A weight in hundredths of a short ton, if it is a whole number of them.
fn hundredths(weight: Qty) -> Option<u64> {
    let hundredths = weight
        .amount()
        .checked_mul(ExactRatio::from_integer(100))
        .ok()?;
    if weight.basis().unit != TonUnit::Short || hundredths.den() != 1 {
        return None;
    }
    u64::try_from(hundredths.num()).ok()
}

/// What the slate weighs as loaded, in hundredths of a short ton.
fn slate_centi_st(slate: &MassBasisPair) -> Result<u64, SliceError> {
    hundredths(slate.wet().quantity).ok_or_else(|| {
        SliceRefusal::new(
            "FQUARRY-REF-102",
            3,
            "fixture-slate-mass",
            Vec::new(),
            "the slate has no wet weight in whole hundredths of a short ton",
        )
    })
}

/// Slate to lot: the cell of a lot that held `on_hand_centi_st` and took in the whole slate.
fn lot_with_slate(
    slate: &MassBasisPair,
    on_hand_centi_st: u64,
) -> Result<ReservationConfig, SliceError> {
    Ok(build_slice_reservation_config(
        "cell-m0-slice-002",
        "sim:m0:slice-002",
        "cut:m0:slice-002",
        u128::from(on_hand_centi_st) + u128::from(slate_centi_st(slate)?),
    ))
}

/// Lot to reservation: one load carries the whole slate and crosses the scale once.
fn slate_load(slate: &MassBasisPair) -> Result<ResourceAmounts, SliceError> {
    Ok(res_amounts(u128::from(slate_centi_st(slate)?), 1))
}

/// Run `INT-SLICE-002` on its fixture: a slate of 25.00 st at 4 % water goes into a lot that holds 75.00 st.
pub fn run_int_slice_002() -> Result<(Slice002Result, Vec<String>), SliceError> {
    let (slice, links) = run_parcel_to_cash(2_500, 400, 7_500)?;
    // By hand: 25 * 0.04 = 1 st of water, 75 st stay in the lot, and 25 * $18.00 = $450.00.
    let masses = [&slice.wet_st, &slice.dry_st, &slice.water_st];
    let wrong = if masses != ["25/1", "24/1", "1/1"] {
        ("FQUARRY-REF-102", 3, "fixture-slate-mass")
    } else if slice.remaining_physical_centi_st != 7_500 {
        ("FQUARRY-REF-232", 8, "reservation-and-ticket")
    } else if slice.invoice_minor_units.value() != 45_000 {
        ("FQUARRY-REF-102", 3, "invoice-event")
    } else {
        return Ok((slice, links));
    };
    let (code, exit_code, link) = wrong;
    let completed = links.into_iter().take_while(|done| done != link).collect();
    let detail = "the fixture's own answer differs";
    Err(SliceRefusal::new(code, exit_code, link, completed, detail))
}

/// One parcel through every link of `INT-SLICE-002`: its slate goes into a lot that held `on_hand_centi_st`, one
/// load takes the same mass out again, and that load is ticketed, invoiced at $18.00 for each short ton as
/// weighed, and written to the outbox. Each link takes its mass from the one before it.
pub fn run_parcel_to_cash(
    wet_centi_st: u64,
    water_bps_wet: u64,
    on_hand_centi_st: u64,
) -> Result<(Slice002Result, Vec<String>), SliceError> {
    let mut links = Vec::with_capacity(5);

    // Link 1: fixture-slate-mass. Dry mass and water add up to the parcel as weighed.
    let pair = conserve_parcel_mass(wet_centi_st, water_bps_wet).map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-102",
            3,
            "fixture-slate-mass",
            links.clone(),
            e.to_string(),
        )
    })?;
    let wet = pair.wet().quantity.amount();
    let dry = pair.dry().quantity.amount();
    let water = pair.water_amount();
    let conserved = dry.checked_add(water).expect("add") == wet
        && ExactRatio::new(i128::from(wet_centi_st), 100).is_ok_and(|weighed| weighed == wet);
    if !conserved {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-102",
            3,
            "fixture-slate-mass",
            links,
            "dry mass and water do not add up to the parcel as weighed",
        ));
    }
    let config = lot_with_slate(&pair, on_hand_centi_st)?;
    let load = slate_load(&pair)?;
    links.push("fixture-slate-mass".to_owned());

    // Link 2: custody-lot-cell. A fenced cell on disk opens with what the lot held and the slate.
    let tmp = tempdir().map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "custody-lot-cell",
            links.clone(),
            format!("tempdir failed: {e}"),
        )
    })?;
    let cell_dir = tmp.path().join("cell");
    let cell = Cell::open(
        &cell_dir,
        config.context().clone(),
        JournalLimits::default(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "custody-lot-cell",
            links.clone(),
            format!("Cell::open failed: {e}"),
        )
    })?;
    links.push("custody-lot-cell".to_owned());

    // Link 3: reservation-and-ticket — real Reserve + Fulfil + ExactRetry + Conflict refusal!
    let reserve_req = build_res_request(
        &config,
        "occ:s2:reserve-0001",
        "eff:m0:slice-002:ticket-0001",
        "tr:reserve-0001",
        None,
        ReservationOperation::Reserve {
            amounts: load.clone(),
        },
    );
    let res_commit = commit_res(&cell, &config, &reserve_req).map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "reservation-and-ticket",
            links.clone(),
            format!("reserve commit failed: {e}"),
        )
    })?;
    if res_commit.result.disposition != FrameDisposition::Committed {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-304",
            6,
            "reservation-and-ticket",
            links,
            "expected reserve to commit",
        ));
    }

    let fulfil_req = build_res_request(
        &config,
        "occ:s2:ticket-0001",
        "eff:m0:slice-002:ticket-0001",
        "tr:ticket-0001",
        Some("tr:reserve-0001"),
        ReservationOperation::Fulfil { amounts: load },
    );
    let fulfil_commit = commit_res(&cell, &config, &fulfil_req).map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "reservation-and-ticket",
            links.clone(),
            format!("fulfil commit failed: {e}"),
        )
    })?;

    // Exact retry on the SAME real Cell MUST return AppendKind::ExactRetry with zero second debit!
    let exact_retry = cell
        .claim_writer()
        .map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-235",
                5,
                "reservation-and-ticket",
                links.clone(),
                e.to_string(),
            )
        })?
        .commit(Some(&res_commit.tip), &fulfil_req, |_, _| {
            unreachable!("exact retry must never invoke fresh resource admission")
        })
        .map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "reservation-and-ticket",
                links.clone(),
                format!("exact retry failed: {e}"),
            )
        })?;

    // Conflicting payload under the SAME OccurrenceId MUST be refused by Cell!
    let conflict_req = build_res_request(
        &config,
        "occ:s2:ticket-0001",
        "eff:m0:slice-002:ticket-0001",
        "tr:ticket-0001",
        Some("tr:reserve-0001"),
        ReservationOperation::Fulfil {
            amounts: res_amounts(u128::from(wet_centi_st) + 100, 1),
        },
    );
    let conflict_refused = commit_res(&cell, &config, &conflict_req).is_err();

    // Read the cell from disk again: the lot holds what it held before the slate came, and nothing is reserved.
    drop(cell);
    let reopened = Cell::open(
        &cell_dir,
        config.context().clone(),
        JournalLimits::default(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "reservation-and-ticket",
            links.clone(),
            format!("Cell reopen failed: {e}"),
        )
    })?;
    let verified_journal = reopened.read().map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "reservation-and-ticket",
            links.clone(),
            format!("Cell read failed: {e}"),
        )
    })?;
    let replayed = replay_reservations(
        &config,
        &verified_journal,
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "reservation-and-ticket",
            links.clone(),
            format!("replay_reservations failed: {e}"),
        )
    })?;
    let stock_bal = replayed.balance("wet_centi_st").expect("wet_centi_st");
    let journal_tip_digest = verified_journal
        .tip()
        .expect("non-empty journal tip")
        .digest()
        .clone();
    let retry_added_second_effect = exact_retry.kind != AppendKind::ExactRetry
        || exact_retry.result != fulfil_commit.result
        || verified_journal.entries().len() != 2
        || stock_bal.physical != u128::from(on_hand_centi_st)
        || stock_bal.reserved != 0;
    if retry_added_second_effect || !conflict_refused {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "reservation-and-ticket",
            links,
            "ledger reservation idempotency or conflict check failed",
        ));
    }
    links.push("reservation-and-ticket".to_owned());

    // Link 4: invoice-event. A price for dry tons on the wet load has to refuse with REF-102.
    let dry_basis = pair.dry().quantity.basis();
    if price_quantity_on_basis(&pair.wet().quantity, 1_800, dry_basis).is_ok() {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-102",
            3,
            "invoice-event",
            links,
            "dry-basis price on wet quantity unexpectedly succeeded",
        ));
    }
    let wet_basis = pair.wet().quantity.basis();
    let invoice = price_quantity_on_basis(&pair.wet().quantity, 1_800, wet_basis).map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-102",
            3,
            "invoice-event",
            links.clone(),
            e.to_string(),
        )
    })?;
    links.push("invoice-event".to_owned());

    // Link 5: fa-outbox-intent — compute every field dynamically from committed state & persist in CasStore!
    let effect_key = "eff:m0:slice-002:ticket-0001".to_owned();
    let gross_fold_bytes = to_canonical_json_bytes(&invoice).map_err(|e| {
        SliceRefusal::new("FQUARRY-REF-491", 8, "fa-outbox-intent", links.clone(), e)
    })?;
    let gross_fold = wire_digest_of(&gross_fold_bytes);
    let body_obj = serde_json::json!({
        "amount_minor_units": invoice.minor_units().to_string(),
        "book_status": "NotBookedInFA",
        "currency": "USD",
        "effect_key": effect_key,
        "journal_tip": journal_tip_digest.as_str(),
        "remaining_physical_centi_st": stock_bal.physical.to_string(),
        "synthetic": true,
    });
    let intent_body_bytes = to_canonical_json_bytes(&body_obj).map_err(|e| {
        SliceRefusal::new("FQUARRY-REF-491", 8, "fa-outbox-intent", links.clone(), e)
    })?;
    let intent_body = String::from_utf8(intent_body_bytes).expect("jcs utf8");
    let intent = FaIntentEnvelope {
        schema: FA_INTENT_SCHEMA_V1.to_owned(),
        key: PostSlotKey {
            book: "B01-GAAP".to_owned(),
            branch: "SIM-M0".to_owned(),
            owner: "analog-limestone-01".to_owned(),
            site: "site:analog-01".to_owned(),
            family: "AR_INVOICE_CASH".to_owned(),
            period: "2026-05".to_owned(),
            generation: ExactU128(1),
            part: "001".to_owned(),
        },
        world: WireWorldRef::Sim,
        cutoff: "2026-05-31T23:59:59Z".to_owned(),
        policy: wire_digest_of(b"policy:m0:slice-002:not-booked-in-fa"),
        source_root: journal_tip_digest.clone(),
        effects: effect_key.clone(),
        gross_fold,
        intent_body,
    };
    let outbox_cas = CasStore::open(tmp.path().join("outbox_cas"), StoreLimits::default())
        .map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-235",
                5,
                "fa-outbox-intent",
                links.clone(),
                e.to_string(),
            )
        })?;
    let cut_id = EvidenceCutId::new("cut:m0:slice-002").expect("cut");
    let (outbox_cas_digest, decoded) = persist_fa_intent_in_cas(
        &outbox_cas,
        &cut_id,
        ExpectedParent::Head(journal_tip_digest.clone()),
        &intent,
    )
    .map_err(|e| SliceRefusal::new("FQUARRY-REF-491", 8, "fa-outbox-intent", links.clone(), e))?;
    links.push("fa-outbox-intent".to_owned());

    Ok((
        Slice002Result {
            wet_st: format!("{}/{}", wet.num(), wet.den()),
            dry_st: format!("{}/{}", dry.num(), dry.den()),
            water_st: format!("{}/{}", water.num(), water.den()),
            mass_conserved_exact: conserved,
            invoice_minor_units: ExactI128(invoice.minor_units()),
            remaining_physical_centi_st: stock_bal.physical as u64,
            reservation_effect_key: effect_key,
            journal_tip_digest,
            retry_added_second_effect,
            conflict_refused,
            book_status: "NotBookedInFA".into(),
            outbox_cas_digest,
            fa_outbox_intent: decoded,
        },
        links,
    ))
}

// ============================================================================
// INT-SLICE-003: corrected ticket -> real Cell correction -> reconciliation -> FA adj outbox
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TicketRevisionEntry {
    pub ticket_activity_id: String,
    pub revision_id: String,
    pub supersedes: Option<String>,
    pub wet_centi_st: u64,
}

/// What tickets weigh together while two of their names may be one load (§8.4). It is no total.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundedTickets {
    pub lower_centi_st: u64,
    pub upper_centi_st: u64,
    /// 4 while such a pair is open.
    pub exit_code: u8,
    pub reasons: Vec<DegradeReason>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice003Result {
    pub initial_population_centi_st: u64,
    pub reconciled_population_centi_st: u64,
    pub original_kept_in_journal: bool,
    pub custody_physical_after_correction_centi_st: u64,
    pub custody_reserved_after_correction_centi_st: u64,
    pub custody_journal_tip_digest: WireDigest,
    pub initial_cash_minor_units: ExactI128,
    pub adjustment_minor_units: ExactI128,
    pub net_cash_minor_units: ExactI128,
    pub adjustment_outbox_cas_digest: WireDigest,
    pub adjustment_fa_intent: FaIntentEnvelope,
    pub double_count_refused_ref_101: bool,
    pub partial_cycle_refused_ref_101: bool,
    /// The two tickets again, as if a record had raised the question whether they are one load.
    pub aliased_tickets: BoundedTickets,
}

fn population_refusal(e: ClaimError) -> SliceError {
    SliceRefusal::new(
        e.code(),
        e.exit_code(),
        "population-reconciliation",
        Vec::new(),
        e.to_string(),
    )
}

/// The scope and the cut of every ticket of this slice.
fn ticket_scope() -> (ClaimScope, EvidenceCut) {
    let basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::ShippedExternal,
    };
    let world = CoreWorldRef::Sim(
        SimRunId::new("sim:m0:slice-003").expect("run"),
        SimWorldId::new("world:001").expect("world"),
    );
    let evidence_cut = EvidenceCut::new(EvidenceCutFields {
        world: world.clone(),
        valid_at: PosixNanos(1_780_000_000_000_000_000),
        known_at: AvailabilityBound::Witnessed {
            at: PosixNanos(1_780_000_000_000_000_000),
            witness: WitnessRef::new("wit:m0:slice-003:cut").expect("wit"),
        },
        recorded_head: wire_digest_of(b"slice-003:head"),
        calendar: SiteCalendarId::new("cal:gate-01").expect("cal"),
        source_cut: wire_digest_of(b"slice-003:source-cut"),
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("wit:m0:slice-003:complete").expect("wit"),
        },
    })
    .expect("evidence cut");
    let scope = ClaimScope {
        world,
        measurand: MeasurandId::new("meas:scale-ticket-shipped-st").expect("m"),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("op:certified-truck-scale").expect("op"),
        },
        method_edition: MethodEditionId::new("hb44-2026").expect("me"),
        support: SupportId::new("support:gate-01:hour-10").expect("sup"),
        cut: evidence_cut.id().clone(),
        counted_flow: CountedFlowId::new("flow:gate-01:shipments").expect("cf"),
        basis,
    };
    (scope, evidence_cut)
}

/// The sum of the latest revision of every ticket. A superseded original is never counted beside it.
///
/// `include_superseded_raw` is the negative control: it hands every revision to
/// `PopulationManifest::digest()`, which has to refuse. If it does not, the raw sum comes back, so the control
/// fails and nothing here makes up the refusal.
pub fn reconcile_ticket_population(
    revisions: &[TicketRevisionEntry],
    include_superseded_raw: bool,
) -> Result<u64, SliceError> {
    let (scope, evidence_cut) = ticket_scope();
    if include_superseded_raw {
        // Real negative control: pack raw revisions into PopulationManifest; ONLY refuse if
        // `PopulationManifest::digest()` genuinely refuses — never fabricate REF-101 on `Ok(_)`!
        let members: Vec<CountedMember> = revisions
            .iter()
            .map(|r| CountedMember {
                activity: CountedActivityId::new(&r.ticket_activity_id).expect("act"),
                revision: RevisionId::new(&r.revision_id).expect("rev"),
                supersedes: r
                    .supersedes
                    .as_ref()
                    .map(|s| RevisionId::new(s).expect("sup")),
            })
            .collect();
        let manifest = PopulationManifest {
            scope,
            grain: PopulationGrain::CustodyEvent,
            members,
        };
        return match manifest.digest() {
            Err(err) => Err(SliceRefusal::new(
                err.code(),
                err.exit_code(),
                "population-reconciliation",
                Vec::new(),
                format!("double-counted ticket activity refused by PopulationManifest: {err:?}"),
            )),
            Ok(_) => {
                // Honest failure path for the negative control: compute raw double-counted sum
                // so callers asserting `Err(FQUARRY-REF-101)` immediately catch the regression!
                let raw_sum = revisions
                    .iter()
                    .try_fold(0u64, |acc, r| acc.checked_add(r.wet_centi_st))
                    .unwrap_or(u64::MAX);
                Ok(raw_sum)
            }
        };
    }

    if revisions.is_empty() {
        return Ok(0);
    }
    let claims = ticket_claims(revisions, &scope)?;
    let total = aggregate_quantities(&ticket_sum(&scope), &claims.iter().collect::<Vec<_>>())
        .map_err(population_refusal)?
        .project_at_cut(&scope, &evidence_cut, &BTreeSet::new())
        .map_err(population_refusal)?;
    centi_st(total.value)
}

/// The same sum while each pair in `aliases` may be one load under two names: at least the lighter ticket of
/// the pair, at most both.
pub fn bound_ticket_population(
    revisions: &[TicketRevisionEntry],
    aliases: &[[&str; 2]],
) -> Result<BoundedTickets, SliceError> {
    let (scope, evidence_cut) = ticket_scope();
    let claims = ticket_claims(revisions, &scope)?;
    let aliases = aliases
        .iter()
        .map(|[a, b]| {
            ActivityAlias::new(
                CountedActivityId::new(a).expect("act"),
                CountedActivityId::new(b).expect("act"),
                SourceRecordId::new("src:gate-01:alias-review").expect("src"),
            )
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(population_refusal)?;
    let refs: Vec<_> = claims.iter().collect();
    let total = aggregate_with_aliases(&ticket_sum(&scope), &refs, &aliases)
        .map_err(population_refusal)?
        .project_at_cut(&scope, &evidence_cut, &BTreeSet::new())
        .map_err(population_refusal)?;
    Ok(BoundedTickets {
        lower_centi_st: centi_st(total.lower.or(total.value))?,
        upper_centi_st: centi_st(total.upper.or(total.value))?,
        exit_code: total.exit_code(),
        reasons: total.reasons,
    })
}

/// The latest revision of each ticket, as a claim of its own. A ticket whose revisions leave no latest one, or
/// more than one, refuses.
fn ticket_claims(
    revisions: &[TicketRevisionEntry],
    scope: &ClaimScope,
) -> Result<Vec<QuantityClaim>, SliceError> {
    // Validate per-activity supersession graph integrity:
    // 1. No duplicate (activity, revision) pair.
    // 2. Every `supersedes` target exists for the same activity and is not self-referential.
    // 3. Every distinct `ticket_activity_id` has EXACTLY 1 active leaf (0 = cycle, >1 = fork)!
    let mut all_activities: BTreeSet<&str> = BTreeSet::new();
    let mut existing_pairs: BTreeSet<(&str, &str)> = BTreeSet::new();
    for r in revisions {
        all_activities.insert(r.ticket_activity_id.as_str());
        if !existing_pairs.insert((r.ticket_activity_id.as_str(), r.revision_id.as_str())) {
            return Err(SliceRefusal::new(
                "FQUARRY-REF-101",
                3,
                "population-reconciliation",
                Vec::new(),
                format!(
                    "duplicate revision `({}/{})` in ticket population",
                    r.ticket_activity_id, r.revision_id
                ),
            ));
        }
    }
    let mut superseded_revs: BTreeSet<(&str, &str)> = BTreeSet::new();
    for r in revisions {
        if let Some(prev) = &r.supersedes {
            if prev == &r.revision_id {
                return Err(SliceRefusal::new(
                    "FQUARRY-REF-101",
                    3,
                    "population-reconciliation",
                    Vec::new(),
                    format!(
                        "self-superseding revision `({}/{})`",
                        r.ticket_activity_id, r.revision_id
                    ),
                ));
            }
            if !existing_pairs.contains(&(r.ticket_activity_id.as_str(), prev.as_str())) {
                return Err(SliceRefusal::new(
                    "FQUARRY-REF-101",
                    3,
                    "population-reconciliation",
                    Vec::new(),
                    format!(
                        "dangling supersedes target `{prev}` for activity `{}`",
                        r.ticket_activity_id
                    ),
                ));
            }
            superseded_revs.insert((r.ticket_activity_id.as_str(), prev.as_str()));
        }
    }

    let mut active_by_activity: BTreeMap<&str, Vec<&TicketRevisionEntry>> = BTreeMap::new();
    for r in revisions {
        if !superseded_revs.contains(&(r.ticket_activity_id.as_str(), r.revision_id.as_str())) {
            active_by_activity
                .entry(r.ticket_activity_id.as_str())
                .or_default()
                .push(r);
        }
    }
    let mut active: Vec<&TicketRevisionEntry> = Vec::with_capacity(all_activities.len());
    for act in &all_activities {
        match active_by_activity.get(act).map(Vec::as_slice) {
            Some([single]) => active.push(*single),
            Some(multiple) => {
                return Err(SliceRefusal::new(
                    "FQUARRY-REF-101",
                    3,
                    "population-reconciliation",
                    Vec::new(),
                    format!(
                        "supersession fork on activity `{act}` left {} active revisions",
                        multiple.len()
                    ),
                ));
            }
            None => {
                return Err(SliceRefusal::new(
                    "FQUARRY-REF-101",
                    3,
                    "population-reconciliation",
                    Vec::new(),
                    format!("supersession cycle on activity `{act}` left zero active revisions"),
                ));
            }
        }
    }

    // Build individual QuantityClaims and aggregate via real `fquarry-core::contract::aggregate_quantities`.
    let mut claims = Vec::with_capacity(active.len());
    for (idx, entry) in active.iter().enumerate() {
        let pm = PopulationManifest {
            scope: scope.clone(),
            grain: PopulationGrain::CustodyEvent,
            members: vec![CountedMember {
                activity: CountedActivityId::new(&entry.ticket_activity_id).expect("act"),
                revision: RevisionId::new(&entry.revision_id).expect("rev"),
                supersedes: entry
                    .supersedes
                    .as_ref()
                    .map(|s| RevisionId::new(s).expect("sup")),
            }],
        };
        let d = pm.digest().map_err(population_refusal)?;
        let pop = pm.resolve(&d).expect("resolve");
        let q = Qty::with_basis(
            ExactRatio::new(entry.wet_centi_st as i128, 100).expect("ratio"),
            scope.basis,
        );
        let claim = QuantityClaim::numeric(
            scope.clone(),
            q,
            pop,
            SourceEvidence {
                record: SourceRecordId::new(&format!("src:ticket:{idx}:{}", entry.revision_id))
                    .expect("src"),
                class: EvidenceClass::Measured,
                restrictions: BTreeSet::new(),
                calibration: None,
            },
            ValueState::Known,
        )
        .map_err(population_refusal)?;
        claims.push(claim);
    }
    Ok(claims)
}

fn ticket_sum(scope: &ClaimScope) -> SumRecipe {
    SumRecipe {
        id: DerivationRecipeId::new("recipe:gate-01:sum-distinct-tickets").expect("rec"),
        scope: scope.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    }
}

/// A weight of the tickets in hundredths of a short ton.
fn centi_st(weight: Option<Qty>) -> Result<u64, SliceError> {
    weight.and_then(hundredths).ok_or_else(|| {
        SliceRefusal::new(
            "FQUARRY-REF-101",
            3,
            "population-reconciliation",
            Vec::new(),
            "the tickets have no weight in whole hundredths of a short ton",
        )
    })
}

/// Correction to revision link: each ticket of the ledger, and each correction as a revision that supersedes the
/// one before it. A refused attempt weighed nothing.
fn ticket_revisions(
    config: &ReservationConfig,
    journal: &VerifiedJournal,
) -> Result<Vec<TicketRevisionEntry>, SliceError> {
    let unreadable = |why: String| {
        let link = "population-reconciliation";
        SliceRefusal::new("FQUARRY-REF-232", 8, link, Vec::new(), why)
    };
    let mut revisions = Vec::new();
    for entry in journal.entries().iter().filter(|e| e.applies_effect()) {
        let identity = entry.request().identity();
        let revision = &identity.transition;
        let command = config
            .validate_request(entry.request(), DecodeBudget::standard())
            .map_err(|e| unreadable(e.to_string()))?;
        let (ticket, supersedes, amounts) = match command.operation() {
            ReservationOperation::Fulfil { amounts } => (revision, None, amounts),
            ReservationOperation::Correct { ticket, amounts } => {
                (ticket, identity.predecessor.as_ref(), amounts)
            }
            ReservationOperation::Reserve { .. } | ReservationOperation::Release { .. } => continue,
        };
        revisions.push(TicketRevisionEntry {
            ticket_activity_id: ticket.as_str().to_owned(),
            revision_id: revision.as_str().to_owned(),
            supersedes: supersedes.map(|earlier| earlier.as_str().to_owned()),
            wet_centi_st: amounts
                .get("wet_centi_st")
                .and_then(|weight| u64::try_from(weight.value()).ok())
                .ok_or_else(|| unreadable(format!("ticket {} has no weight", revision.as_str())))?,
        });
    }
    Ok(revisions)
}

/// Run `INT-SLICE-003` through real `fquarry-ledger::cell::Cell` (`Reserve` -> `Fulfil` x2 ->
/// `Correct` ticket 2 from 25.00 st to 23.00 st with original kept in journal), real
/// `aggregate_quantities` population reconciliation, exact invoice adjustment `-$36.00`, and a
/// real second `FaIntentEnvelope` occurrence persisted in `CasStore`.
pub fn run_int_slice_003() -> Result<(Slice003Result, Vec<String>), SliceError> {
    let mut links = Vec::with_capacity(4);

    // Link 1: ticket-correction-cell — real Cell commits Reserve(50 st), Fulfil(25), Fulfil(25), Correct(23)!
    let tmp = tempdir().map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "ticket-correction-cell",
            links.clone(),
            e.to_string(),
        )
    })?;
    let config = build_slice_reservation_config(
        "cell-m0-slice-003",
        "sim:m0:slice-003",
        "cut:m0:slice-003",
        10_000,
    );
    let cell_dir = tmp.path().join("cell");
    let cell = Cell::open(
        &cell_dir,
        config.context().clone(),
        JournalLimits::default(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "ticket-correction-cell",
            links.clone(),
            e.to_string(),
        )
    })?;

    let ops = [
        (
            "occ:s3:reserve",
            "tr:reserve",
            None,
            ReservationOperation::Reserve {
                amounts: res_amounts(5_000, 2),
            },
            FrameDisposition::Committed,
        ),
        (
            "occ:s3:tkt-1",
            "tr:tkt-1",
            Some("tr:reserve"),
            ReservationOperation::Fulfil {
                amounts: res_amounts(2_500, 1),
            },
            FrameDisposition::Committed,
        ),
        (
            "occ:s3:tkt-2",
            "tr:tkt-2",
            Some("tr:reserve"),
            ReservationOperation::Fulfil {
                amounts: res_amounts(2_500, 1),
            },
            FrameDisposition::Committed,
        ),
        (
            "occ:s3:tkt-2-rev2",
            "tr:tkt-2-rev2",
            Some("tr:tkt-2"),
            ReservationOperation::Correct {
                ticket: EffectTransitionKey::new("tr:tkt-2").expect("tkt-2"),
                amounts: res_amounts(2_300, 1),
            },
            FrameDisposition::Compensated,
        ),
    ];
    for (occ, tr, pred, op, expected_disp) in ops {
        let req = build_res_request(&config, occ, "eff:m0:slice-003:shipment", tr, pred, op);
        let committed = commit_res(&cell, &config, &req).map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "ticket-correction-cell",
                links.clone(),
                format!("commit {tr} failed: {e}"),
            )
        })?;
        if committed.result.disposition != expected_disp {
            return Err(SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "ticket-correction-cell",
                links,
                format!("unexpected disposition for {tr}"),
            ));
        }
    }
    drop(cell);
    let reopened = Cell::open(
        &cell_dir,
        config.context().clone(),
        JournalLimits::default(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "ticket-correction-cell",
            links.clone(),
            e.to_string(),
        )
    })?;
    let verified_journal = reopened.read().map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "ticket-correction-cell",
            links.clone(),
            e.to_string(),
        )
    })?;
    let replayed = replay_reservations(
        &config,
        &verified_journal,
        ReservationLimits::default(),
        DecodeBudget::standard(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "ticket-correction-cell",
            links.clone(),
            e.to_string(),
        )
    })?;
    let bal = replayed.balance("wet_centi_st").expect("wet_centi_st");
    // Original ticket 2 (25.00 st) MUST remain in the immutable journal alongside tr:tkt-2-rev2!
    let original_kept_in_journal = verified_journal.entries().len() == 4
        && verified_journal
            .entries()
            .iter()
            .any(|e| e.request().identity().transition.as_str() == "tr:tkt-2")
        && verified_journal.entries().iter().any(|e| {
            e.request().identity().transition.as_str() == "tr:tkt-2-rev2"
                && e.request()
                    .identity()
                    .predecessor
                    .as_ref()
                    .map(|p| p.as_str())
                    == Some("tr:tkt-2")
        });
    if !original_kept_in_journal || bal.physical != 5_200 || bal.reserved != 200 {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-101",
            3,
            "ticket-correction-cell",
            links,
            format!(
                "custody correction replay mismatch: physical={}, reserved={}, orig_kept={original_kept_in_journal}",
                bal.physical, bal.reserved
            ),
        ));
    }
    let custody_journal_tip_digest = verified_journal.tip().expect("tip").digest().clone();
    links.push("ticket-correction-cell".to_owned());

    // Link 2: population-reconciliation. The tickets come from the ledger, first as they were issued and then with
    // the correction, and `aggregate_quantities` counts them.
    let later = ticket_revisions(&config, &verified_journal).map_err(|mut e| {
        e.completed_links = links.clone();
        e
    })?;
    let initial: Vec<TicketRevisionEntry> = later
        .iter()
        .filter(|ticket| ticket.supersedes.is_none())
        .cloned()
        .collect();
    let [first, second] = initial.as_slice() else {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "population-reconciliation",
            links,
            format!("the ledger has {} tickets, not two", initial.len()),
        ));
    };

    let init_pop = reconcile_ticket_population(&initial, false).map_err(|mut e| {
        e.completed_links = links.clone();
        e
    })?;
    let later_pop = reconcile_ticket_population(&later, false).map_err(|mut e| {
        e.completed_links = links.clone();
        e
    })?;
    // Cross-check reconciled population equals custody debited mass (10000 - 5200 = 4800)!
    if later_pop != (10_000 - bal.physical) as u64 {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-101",
            3,
            "population-reconciliation",
            links,
            "reconciled population disagrees with replayed custody cell debit",
        ));
    }

    // Negative control 1: raw double count refuses REF-101 via real PopulationManifest::digest()!
    let double_count_refused_ref_101 = matches!(
        reconcile_ticket_population(&later, true),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-101" && e.exit_code == 3
    );
    // Negative control 2: partial cycle on ticket 1 alongside active ticket 2 refuses REF-101!
    let partial_cycle = vec![
        TicketRevisionEntry {
            ticket_activity_id: "tkt:gate-01:001".into(),
            revision_id: "rev:1".into(),
            supersedes: Some("rev:2".into()),
            wet_centi_st: 2_500,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:gate-01:001".into(),
            revision_id: "rev:2".into(),
            supersedes: Some("rev:1".into()),
            wet_centi_st: 2_400,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:gate-01:002".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
        },
    ];
    let partial_cycle_refused_ref_101 = matches!(
        reconcile_ticket_population(&partial_cycle, false),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-101" && e.exit_code == 3
    );
    // If nobody can say whether the two tickets are one load, their weight has bounds and no total.
    let pair = [first, second].map(|ticket| ticket.ticket_activity_id.as_str());
    let aliased_tickets = bound_ticket_population(&initial, &[pair]).map_err(|mut e| {
        e.completed_links = links.clone();
        e
    })?;
    if !double_count_refused_ref_101
        || !partial_cycle_refused_ref_101
        || aliased_tickets.exit_code != 4
    {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-101",
            3,
            "population-reconciliation",
            links,
            "INT-SLICE-003 reconciliation negative control failed",
        ));
    }
    links.push("population-reconciliation".to_owned());

    // Link 3: invoice-adjustment — exact initial $900.00, adjustment -$36.00, net $864.00.
    let wet_basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::ShippedExternal,
    };
    let init_cash = price_quantity_on_basis(
        &Qty::with_basis(
            ExactRatio::new(init_pop as i128, 100).expect("r"),
            wet_basis,
        ),
        1_800,
        wet_basis,
    )
    .expect("init cash");
    let adj_delta = price_quantity_on_basis(
        &Qty::with_basis(
            ExactRatio::new((later_pop as i128) - (init_pop as i128), 100).expect("r"),
            wet_basis,
        ),
        1_800,
        wet_basis,
    )
    .expect("adj");
    let net_cash = init_cash.checked_add(&adj_delta).expect("net");
    if init_pop != 5_000
        || later_pop != 4_800
        || init_cash.minor_units() != 90_000
        || adj_delta.minor_units() != -3_600
        || net_cash.minor_units() != 86_400
    {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-101",
            3,
            "invoice-adjustment",
            links,
            "INT-SLICE-003 exact reconciliation arithmetic mismatch",
        ));
    }
    links.push("invoice-adjustment".to_owned());

    // Link 4: net-cash-outbox — persist real adjustment `FaIntentEnvelope` on its own occurrence!
    let adj_fold_bytes = to_canonical_json_bytes(&adj_delta).map_err(|e| {
        SliceRefusal::new("FQUARRY-REF-491", 8, "net-cash-outbox", links.clone(), e)
    })?;
    let adj_body_obj = serde_json::json!({
        "adjustment_minor_units": adj_delta.minor_units().to_string(),
        "book_status": "NotBookedInFA",
        "currency": "USD",
        "custody_journal_tip": custody_journal_tip_digest.as_str(),
        "initial_cash_minor_units": init_cash.minor_units().to_string(),
        "net_cash_minor_units": net_cash.minor_units().to_string(),
        "occurrence": "occ:s3:tkt-2-rev2",
        "supersedes_transition": "tr:tkt-2",
        "synthetic": true,
    });
    let adj_body = String::from_utf8(to_canonical_json_bytes(&adj_body_obj).map_err(|e| {
        SliceRefusal::new("FQUARRY-REF-491", 8, "net-cash-outbox", links.clone(), e)
    })?)
    .expect("jcs utf8");
    let adj_intent = FaIntentEnvelope {
        schema: FA_INTENT_SCHEMA_V1.to_owned(),
        key: PostSlotKey {
            book: "B01-GAAP".to_owned(),
            branch: "SIM-M0".to_owned(),
            owner: "analog-limestone-01".to_owned(),
            site: "site:analog-01".to_owned(),
            family: "AR_INVOICE_ADJUSTMENT".to_owned(),
            period: "2026-05".to_owned(),
            generation: ExactU128(2),
            part: "002".to_owned(),
        },
        world: WireWorldRef::Sim,
        cutoff: "2026-05-31T23:59:59Z".to_owned(),
        policy: wire_digest_of(b"policy:m0:slice-003:adjustment-not-booked-in-fa"),
        source_root: custody_journal_tip_digest.clone(),
        effects: "eff:m0:slice-003:shipment:tr:tkt-2-rev2".to_owned(),
        gross_fold: wire_digest_of(&adj_fold_bytes),
        intent_body: adj_body,
    };
    let outbox_cas = CasStore::open(tmp.path().join("outbox_cas"), StoreLimits::default())
        .map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-235",
                5,
                "net-cash-outbox",
                links.clone(),
                e.to_string(),
            )
        })?;
    let cut_id = EvidenceCutId::new("cut:m0:slice-003").expect("cut");
    let (adjustment_outbox_cas_digest, decoded_adj) = persist_fa_intent_in_cas(
        &outbox_cas,
        &cut_id,
        ExpectedParent::Head(custody_journal_tip_digest.clone()),
        &adj_intent,
    )
    .map_err(|e| SliceRefusal::new("FQUARRY-REF-491", 8, "net-cash-outbox", links.clone(), e))?;
    links.push("net-cash-outbox".to_owned());

    Ok((
        Slice003Result {
            initial_population_centi_st: init_pop,
            reconciled_population_centi_st: later_pop,
            original_kept_in_journal,
            custody_physical_after_correction_centi_st: bal.physical as u64,
            custody_reserved_after_correction_centi_st: bal.reserved as u64,
            custody_journal_tip_digest,
            initial_cash_minor_units: ExactI128(init_cash.minor_units()),
            adjustment_minor_units: ExactI128(adj_delta.minor_units()),
            net_cash_minor_units: ExactI128(net_cash.minor_units()),
            adjustment_outbox_cas_digest,
            adjustment_fa_intent: decoded_adj,
            double_count_refused_ref_101,
            partial_cycle_refused_ref_101,
            aliased_tickets,
        },
        links,
    ))
}

// ============================================================================
// INT-SLICE-004: static DecisionCard (BD-006 owner) on KA-AGG-26 payoffs
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice004Result {
    pub card: DecisionCard,
    pub missing_witness_refused: bool,
    pub missing_cost_refused: bool,
    pub forged_residual_regret_refused: bool,
    pub negative_cost_refused: bool,
    pub unknown_adverse_action_refused: bool,
}

/// Build and validate the `INT-SLICE-004` static `fquarry_core::contract::DecisionCard` on
/// `KA-AGG-26` stipulated payoffs (`+$200` H, `-$1,200` L, `$0` fallback, symmetric 95% test at `$50`).
pub fn run_int_slice_004() -> Result<(Slice004Result, Vec<String>), SliceError> {
    let mut links = Vec::with_capacity(3);
    let mb = usd_basis(FreightResponsibility::Delivered, "2026-05");
    let usd = |dollars: i128| Money::from_minor_units(mb.clone(), dollars * 100);

    // Link 1: ka-agg-26-regret — exact MinimaxExpectedRegret derived directly from payoff matrix.
    let proceed_h = ExactRatio::from_integer(200);
    let proceed_l = ExactRatio::from_integer(-1_200);
    let fallback_h = ExactRatio::from_integer(0);
    let fallback_l = ExactRatio::from_integer(0);
    let accuracy = ExactRatio::new(95, 100).expect("95%");
    let err_rate = ExactRatio::from_integer(1)
        .checked_sub(accuracy)
        .expect("error rate");
    let test_cost_ratio = ExactRatio::from_integer(50);

    let best_h = proceed_h.max(fallback_h);
    let best_l = proceed_l.max(fallback_l);
    let regret_proceed_max = best_h
        .checked_sub(proceed_h)
        .expect("sub")
        .max(best_l.checked_sub(proceed_l).expect("sub"));
    let regret_fallback_max = best_h
        .checked_sub(fallback_h)
        .expect("sub")
        .max(best_l.checked_sub(fallback_l).expect("sub"));
    let no_test_ratio = regret_proceed_max.min(regret_fallback_max);

    let with_test_h = err_rate
        .checked_mul(best_h.checked_sub(fallback_h).expect("sub"))
        .expect("mul")
        .checked_add(test_cost_ratio)
        .expect("add");
    let with_test_l = err_rate
        .checked_mul(best_l.checked_sub(proceed_l).expect("sub"))
        .expect("mul")
        .checked_add(test_cost_ratio)
        .expect("add");
    let with_test_ratio = with_test_h.max(with_test_l);
    let reduction_ratio = no_test_ratio.checked_sub(with_test_ratio).expect("sub");

    let ratio_to_money = |r: ExactRatio| -> Money {
        let cents = r.checked_mul(ExactRatio::from_integer(100)).expect("cents");
        assert_eq!(cents.den(), 1, "KA-AGG-26 regret must be exact whole cents");
        Money::from_minor_units(mb.clone(), cents.num())
    };
    let no_test_regret = ratio_to_money(no_test_ratio);
    let with_test_regret = ratio_to_money(with_test_ratio);
    let regret_reduction = ratio_to_money(reduction_ratio);
    let test_cost = ratio_to_money(test_cost_ratio);
    links.push("ka-agg-26-regret".to_owned());

    // Link 2: decision-card-validate — build real BD-006 DecisionCard & call hardened validate().
    let card = DecisionCard {
        schema: DECISION_CARD_SCHEMA_V1.to_owned(),
        identity_and_scope: DecisionIdentityAndScope {
            card_id: CardId::new("card:m0:int-slice-004:ka-agg-26").expect("card id"),
            world: CoreWorldRef::Sim(
                SimRunId::new("sim:m0:slice-004").expect("run"),
                SimWorldId::new("world:ka-agg-26").expect("w"),
            ),
            owner: "operator:quarry-mgr".into(),
            cut: EvidenceCutId::new("cut:m0:slice-004").expect("cut"),
            observable_basis: "KA-AGG-26 prior-free two-state {H, L} stipulation".into(),
            purpose:
                "INT-SLICE-004 static DecisionCard with witnessed counterexample and priced test"
                    .into(),
            audience: "quarry-operations-and-verifier".into(),
            expires_at: PosixNanos(1_798_761_600_000_000_000),
        },
        action_set: DecisionActionSet {
            proceed_variants: vec![DecisionActionOption {
                action_id: "proceed".into(),
                kind: "proceed".into(),
                stage: "M0-static".into(),
                held_predicates: vec!["state==H".into()],
                review_trigger: "state==L loses $1,200".into(),
            }],
            safe_fallback: DecisionActionOption {
                action_id: "fallback".into(),
                kind: "fallback".into(),
                stage: "M0-static".into(),
                held_predicates: vec!["payoff==$0".into()],
                review_trigger: "forgoes $200 if state==H".into(),
            },
            evidence_options: vec![DecisionActionOption {
                action_id: "test-then-act".into(),
                kind: "evidence".into(),
                stage: "M0-static".into(),
                held_predicates: vec!["symmetric_95pct_test_cost_$50".into()],
                review_trigger: "reduces worst-state expected regret by $90".into(),
            }],
        },
        evidence: DecisionEvidenceGroup {
            belief_or_set_digest: wire_digest_of(b"ka-agg-26:prior-free-set:{H,L}"),
            compatible_witnesses: vec![CompatibleWorldWitness {
                witness_ref: WitnessRef::new("wit:ka-agg-26:counterexample-L").expect("wit"),
                world_state_id: "L".into(),
                adverse_action_id: "proceed".into(),
                loss_or_payoff: usd(-1_200),
                compatible_with_observations: true,
            }],
            claim_links: vec![ClaimId::new("claim:ka-agg-26:payoff-matrix").expect("claim")],
            coverage_summary: "Complete over stipulated two-state set {H, L}".into(),
            omissions: vec!["No Bayesian prior assumed (prior-free MinimaxExpectedRegret)".into()],
        },
        evaluation: DecisionEvaluationGroup {
            paired_delta: Some(regret_reduction.clone()),
            utility_and_horizon: "single-decision USD payoff".into(),
            feasible: true,
            no_test_worst_state_regret: no_test_regret,
            test_then_act_worst_state_expected_regret: with_test_regret.clone(),
            liquidity_and_risk_basis: "prior-free worst-state expected regret".into(),
        },
        reversals: DecisionReversalsGroup {
            binding_states: vec!["L".into()],
            material_flips: vec!["proceed (+200 in H) flips to -1200 in L".into()],
            break_even_changes: vec![
                "test-then-act dominates fallback for test cost < $140".into(),
            ],
            unsupported_branches: Vec::new(),
        },
        evidence_cost: DecisionEvidenceCostGroup {
            cost: Some(test_cost),
            lag_description: "immediate lab test before commitment".into(),
            target_state: "L".into(),
            accuracy: ExactRatio::new(95, 100).expect("95%"),
            criterion: EvidenceValueCriterion::MinimaxExpectedRegret,
            prior_interval: None,
            value_of_evidence: regret_reduction,
            residual_regret: with_test_regret,
        },
        authority: DecisionAuthorityGroup {
            review_or_receipt_refs: vec![
                ReviewReceiptRef::new("rcpt:ka-agg-26:static-m0").expect("static reference"),
            ],
            proposed_plan_ref: None,
            permitted_scope: "read-only decision advisory; human executes all treatments".into(),
            no_claim_flags: NoClaimFlags::FALSE,
            confers_side_effect_authority: false,
        },
    };
    card.validate().map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-201",
            3,
            "decision-card-validate",
            links.clone(),
            e.to_string(),
        )
    })?;
    links.push("decision-card-validate".to_owned());

    // Link 3: incomplete-card-controls — missing witness, missing cost, forged residual, neg cost, unknown action.
    let mut no_wit = card.clone();
    no_wit.evidence.compatible_witnesses.clear();
    let missing_witness_refused = matches!(
        no_wit.validate(),
        Err(DecisionCardError::MissingCompatibleWitness)
    );

    let mut no_cost = card.clone();
    no_cost.evidence_cost.cost = None;
    let missing_cost_refused = matches!(
        no_cost.validate(),
        Err(DecisionCardError::MissingEvidenceCost)
    );

    let mut forged_res = card.clone();
    forged_res.evidence_cost.residual_regret = usd(0);
    let forged_residual_regret_refused = matches!(
        forged_res.validate(),
        Err(DecisionCardError::InconsistentResidualRegret { .. })
    );

    let mut neg_cost = card.clone();
    neg_cost.evidence_cost.cost = Some(usd(-10));
    let negative_cost_refused = matches!(
        neg_cost.validate(),
        Err(DecisionCardError::NegativeRegretOrCost(_))
    );

    let mut bad_action = card.clone();
    bad_action.evidence.compatible_witnesses[0].adverse_action_id = "ghost-action".into();
    let unknown_adverse_action_refused = matches!(
        bad_action.validate(),
        Err(DecisionCardError::UnknownAdverseAction(_))
    );

    if !missing_witness_refused
        || !missing_cost_refused
        || !forged_residual_regret_refused
        || !negative_cost_refused
        || !unknown_adverse_action_refused
    {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-201",
            3,
            "incomplete-card-controls",
            links,
            "INT-SLICE-004 DecisionCard negative controls did not refuse",
        ));
    }
    links.push("incomplete-card-controls".to_owned());

    Ok((
        Slice004Result {
            card,
            missing_witness_refused,
            missing_cost_refused,
            forged_residual_regret_refused,
            negative_cost_refused,
            unknown_adverse_action_refused,
        },
        links,
    ))
}

// ============================================================================
// INT-SLICE-005: real fquarry-sealer paired trial -> signed attestations -> independent verify
// ============================================================================

/// Sealed two-load arm receipt pairing a real Ed25519-signed `ScopedAttestation` from
/// `fquarry-sealer` with its structurally zero-secret `ReleaseProjection`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedArmReceipt {
    pub role: String, // "baseline_fifo" | "candidate_ready_first"
    pub policy_id: String,
    pub paired_cut_id: String,
    pub attestation: ScopedAttestation,
    pub release: ReleaseProjection,
    pub total_waiting_truck_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice005Result {
    pub paired_cut_id: String,
    pub sealer_verifying_key_hex: String,
    pub world_handle: OpaqueHandle,
    pub fifo_arm: PairedArmReceipt,
    pub ready_first_arm: PairedArmReceipt,
    pub paired_delta_truck_minutes: i64,
    pub attested_score_delta_units: i64,
    pub auditor_replay_matched: bool,
    pub host_import_rejected_ref_601: bool,
    pub dropped_arm_refused_exit_8: bool,
    pub swapped_cut_refused_exit_8: bool,
    pub swapped_order_refused_exit_8: bool,
    pub wrong_key_refused_exit_8: bool,
    pub tampered_score_refused_exit_8: bool,
    pub sealed_secrets_absent_from_release: bool,
}

/// Independent paired-cut verifier for `INT-SLICE-005`:
/// - Requires exactly 2 arms (`baseline_fifo` then `candidate_ready_first`) on the same
///   `expected_cut` and same opaque `world_handle`.
/// - Strictly verifies BOTH `ScopedAttestation` Ed25519 signatures against `sealer_vk`!
/// - Verifies BOTH `ReleaseProjection` digests bind their respective `ScopedAttestation` and
///   carry matching `public_score_units` and `action_code`.
/// - Recomputes both waiting-minute delta and attested score delta (rejecting tampered waiting
///   minutes that contradict the attested sealer `public_score_units`!).
pub fn verify_paired_arms(
    arms: &[PairedArmReceipt],
    expected_cut: &str,
    sealer_vk: &VerifyingKey,
    forbidden_secret_tokens: &[&str],
) -> Result<(i64, i64), SliceError> {
    if arms.len() != 2 {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            Vec::new(),
            format!("paired trial requires exactly 2 arms, got {}", arms.len()),
        ));
    }
    let baseline = &arms[0];
    let candidate = &arms[1];
    if baseline.role != "baseline_fifo"
        || candidate.role != "candidate_ready_first"
        || baseline.policy_id == candidate.policy_id
        || baseline.attestation.action_code != "fifo-dispatch"
        || candidate.attestation.action_code != "ready-first-dispatch"
    {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            Vec::new(),
            "the arms come as baseline_fifo, then candidate_ready_first, each with its own frozen policy",
        ));
    }
    for arm in arms {
        if arm.paired_cut_id != expected_cut || arm.attestation.cut_id.as_str() != expected_cut {
            return Err(SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                "paired arm cut_id does not match declared paired_cut_id",
            ));
        }
        arm.attestation.verify_signature(sealer_vk).map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                format!("sealer attestation signature invalid: {}", e.message()),
            )
        })?;
        let att_digest = arm.attestation.digest().map_err(|e| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                e.message(),
            )
        })?;
        if arm.release.attestation_digest != att_digest
            || arm.release.world_handle != arm.attestation.world_handle
            || arm.release.public_score_units != arm.attestation.public_score_units
            || arm.release.action_code != arm.attestation.action_code
        {
            return Err(SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                "ReleaseProjection does not match signed ScopedAttestation",
            ));
        }
        // Structural INV-P1 check over the exact canonical JCS bytes of the public release projection!
        let rel_bytes = to_canonical_json_bytes(&arm.release).map_err(|e| {
            SliceRefusal::new("FQUARRY-REF-491", 8, "paired-receipt-verify", Vec::new(), e)
        })?;
        let rel_str = std::str::from_utf8(&rel_bytes).expect("jcs utf8");
        for tok in forbidden_secret_tokens {
            if !tok.is_empty() && rel_str.contains(tok) {
                return Err(SliceRefusal::new(
                    "FQUARRY-REF-601",
                    8,
                    "paired-receipt-verify",
                    Vec::new(),
                    "INV-P1 violation: sealed truth or seed token appeared in ReleaseProjection",
                ));
            }
        }
    }
    if baseline.attestation.world_handle != candidate.attestation.world_handle {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            Vec::new(),
            "paired arms were not evaluated on the same sealed world_handle",
        ));
    }

    let base_score =
        i64::try_from(baseline.attestation.public_score_units.value()).map_err(|_| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                "baseline score overflow",
            )
        })?;
    let cand_score =
        i64::try_from(candidate.attestation.public_score_units.value()).map_err(|_| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                "candidate score overflow",
            )
        })?;
    let attested_score_delta = cand_score.checked_sub(base_score).ok_or_else(|| {
        SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            Vec::new(),
            "attested score delta overflow",
        )
    })?;
    // For the §32.1 two-load fixture, attested ready-first saves strictly more than baseline FIFO
    // and total_waiting_truck_minutes must agree with the deterministic two-load bound!
    let wait_delta = candidate
        .total_waiting_truck_minutes
        .checked_sub(baseline.total_waiting_truck_minutes)
        .ok_or_else(|| {
            SliceRefusal::new(
                "FQUARRY-REF-232",
                8,
                "paired-receipt-verify",
                Vec::new(),
                "paired waiting-minute delta overflowed i64",
            )
        })?;
    if attested_score_delta <= 0 || wait_delta >= 0 {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            Vec::new(),
            format!(
                "the attested scores differ by {attested_score_delta} and the waits by {wait_delta}, \
                 so they do not both favour ready-first"
            ),
        ));
    }
    Ok((wait_delta, attested_score_delta))
}

/// Pure §32.1 two-load dispatch simulator run strictly inside the sealer boundary.
fn simulate_sealed_two_load_waiting_minutes(
    load_a_ready: i64,
    load_b_ready: i64,
    service_min: i64,
    ready_first: bool,
) -> i64 {
    if ready_first {
        let first = load_a_ready.min(load_b_ready);
        let second_ready = load_a_ready.max(load_b_ready);
        let second_start = (first + service_min).max(second_ready);
        first + second_start
    } else {
        let start_a = load_a_ready;
        let start_b = (start_a + service_min).max(load_b_ready);
        start_a + start_b
    }
}

/// Run `INT-SLICE-005` through a real `fquarry_sealer::truth::SealerEngine` custody vault (`0700`),
/// sealing the two-load hidden readiness schedule inside `SealedCustodyFixture`, running both
/// frozen policies (`fifo-dispatch` and `ready-first-dispatch`), replaying via `auditor_replay`,
/// checking pre-execution `FQUARRY-REF-601` host-import rejection, and independently verifying
/// both Ed25519-signed `ScopedAttestation`s + zero-secret `ReleaseProjection`s.
pub fn run_int_slice_005() -> Result<(Slice005Result, Vec<String>), SliceError> {
    let mut links = Vec::with_capacity(3);

    // Link 1: sealer-vault-seal — open real 0700 SealerEngine and seal the two-load fixture.
    let tmp = tempdir().map_err(|e| {
        SliceRefusal::new(
            "FQUARRY-REF-235",
            5,
            "sealer-vault-seal",
            links.clone(),
            e.to_string(),
        )
    })?;
    let sealer_sk = SigningKey::from_bytes(&[0x55u8; 32]);
    let sealer_vk = sealer_sk.verifying_key();
    let engine = SealerEngine::open(
        tmp.path().join("sealer_vault"),
        "fquarry-sealer-m0-slice005",
        "sealer-key-slice005-v1",
        sealer_sk,
        AdmissionAllowlist::m0_fixture_default(),
    )
    .map_err(|e| {
        SliceRefusal::new(
            e.code(),
            e.exit_code(),
            "sealer-vault-seal",
            links.clone(),
            e.message(),
        )
    })?;

    let paired_cut_id = "cut:m0:int-slice-005:two-load-paired".to_owned();
    let root_seed = SeedMaterial::from_bytes([0xA7u8; 32]);
    let load_a_ready = 20i64;
    let load_b_ready = 0i64;
    let service_min = 5i64;
    let hidden_marker = "SEALED_SLICE005_READINESS_MARKER".to_owned();
    let hidden_payload =
        format!("load_a_ready={load_a_ready};load_b_ready={load_b_ready};service={service_min}");

    let fixture = SealedCustodyFixture::new_synthetic(
        SimRunId::new("sim:m0:int-slice-005").expect("run"),
        SimWorldId::new("world:two-load-paired").expect("world"),
        EvidenceCutId::new(&paired_cut_id).expect("cut"),
        "two-load-paired-public-obs-v1",
        2,
        hidden_marker,
        hidden_payload,
        17,
    );
    let sealed_rec = engine.seal_fixture(&root_seed, &fixture).map_err(|e| {
        SliceRefusal::new(
            e.code(),
            e.exit_code(),
            "sealer-vault-seal",
            links.clone(),
            e.message(),
        )
    })?;
    links.push("sealer-vault-seal".to_owned());

    // Link 2: paired-arms-execute — execute BOTH frozen policies + host-import refusal + auditor replay!
    let fifo_req = SealedActionRequest {
        occurrence: OccurrenceId::new("occ:s5:arm-fifo").expect("occ"),
        effect: DomainEffectKey::new("eff:s5:arm-fifo").expect("eff"),
        transition: EffectTransitionKey::new("tr:arm-fifo").expect("tr"),
        artifact: FrozenArtifactDescriptor::m0_valid_fixture(
            "policy-fifo-v1",
            b"frozen-policy:fifo-dispatch:v1",
        ),
        action_code: "fifo-dispatch".to_owned(),
        requested_loads: 2,
    };
    let rf_req = SealedActionRequest {
        occurrence: OccurrenceId::new("occ:s5:arm-ready-first").expect("occ"),
        effect: DomainEffectKey::new("eff:s5:arm-ready-first").expect("eff"),
        transition: EffectTransitionKey::new("tr:arm-ready-first").expect("tr"),
        artifact: FrozenArtifactDescriptor::m0_valid_fixture(
            "policy-ready-first-v1",
            b"frozen-policy:ready-first-dispatch:v1",
        ),
        action_code: "ready-first-dispatch".to_owned(),
        requested_loads: 2,
    };

    let fifo_att = engine
        .execute_action(&sealed_rec.world_handle, &fifo_req)
        .map_err(|e| {
            SliceRefusal::new(
                e.code(),
                e.exit_code(),
                "paired-arms-execute",
                links.clone(),
                e.message(),
            )
        })?;
    let rf_att = engine
        .execute_action(&sealed_rec.world_handle, &rf_req)
        .map_err(|e| {
            SliceRefusal::new(
                e.code(),
                e.exit_code(),
                "paired-arms-execute",
                links.clone(),
                e.message(),
            )
        })?;

    // Auditor replay MUST reproduce identical attestations from the sealed custody journal!
    let fifo_replay = engine
        .auditor_replay(&sealed_rec.world_handle, &fifo_req)
        .map_err(|e| {
            SliceRefusal::new(
                e.code(),
                e.exit_code(),
                "paired-arms-execute",
                links.clone(),
                e.message(),
            )
        })?;
    let rf_replay = engine
        .auditor_replay(&sealed_rec.world_handle, &rf_req)
        .map_err(|e| {
            SliceRefusal::new(
                e.code(),
                e.exit_code(),
                "paired-arms-execute",
                links.clone(),
                e.message(),
            )
        })?;
    let auditor_replay_matched = fifo_replay == fifo_att && rf_replay == rf_att;

    // Pre-execution host-import negative control -> FQUARRY-REF-601 (exit 8)!
    let mut bad_art =
        FrozenArtifactDescriptor::m0_valid_fixture("policy-host-leak", b"host-import-attempt");
    bad_art.requested_host_imports.push("std::fs::read".into());
    let host_req = SealedActionRequest {
        occurrence: OccurrenceId::new("occ:s5:host-import").expect("occ"),
        effect: DomainEffectKey::new("eff:s5:host-import").expect("eff"),
        transition: EffectTransitionKey::new("tr:host-import").expect("tr"),
        artifact: bad_art,
        action_code: "fifo-dispatch".to_owned(),
        requested_loads: 2,
    };
    let host_import_rejected_ref_601 = matches!(
        engine.execute_action(&sealed_rec.world_handle, &host_req),
        Err(ref e) if e.code() == "FQUARRY-REF-601" && e.exit_code() == 8
    );
    if !auditor_replay_matched || !host_import_rejected_ref_601 {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-601",
            8,
            "paired-arms-execute",
            links,
            "sealer auditor replay or host-import admission check failed",
        ));
    }

    let fifo_rel = ReleaseProjection::from_attestation(&fifo_att, &fixture.public_observable_code)
        .map_err(|e| {
            SliceRefusal::new(
                e.code(),
                e.exit_code(),
                "paired-arms-execute",
                links.clone(),
                e.message(),
            )
        })?;
    let rf_rel = ReleaseProjection::from_attestation(&rf_att, &fixture.public_observable_code)
        .map_err(|e| {
            SliceRefusal::new(
                e.code(),
                e.exit_code(),
                "paired-arms-execute",
                links.clone(),
                e.message(),
            )
        })?;
    links.push("paired-arms-execute".to_owned());

    // Link 3: paired-receipt-verify — verify both arms + negative controls.
    let fifo_wait =
        simulate_sealed_two_load_waiting_minutes(load_a_ready, load_b_ready, service_min, false);
    let rf_wait =
        simulate_sealed_two_load_waiting_minutes(load_a_ready, load_b_ready, service_min, true);
    let fifo_arm = PairedArmReceipt {
        role: "baseline_fifo".into(),
        policy_id: "policy:fifo-v1".into(),
        paired_cut_id: paired_cut_id.clone(),
        attestation: fifo_att,
        release: fifo_rel,
        total_waiting_truck_minutes: fifo_wait,
    };
    let ready_first_arm = PairedArmReceipt {
        role: "candidate_ready_first".into(),
        policy_id: "policy:ready-first-v1".into(),
        paired_cut_id: paired_cut_id.clone(),
        attestation: rf_att,
        release: rf_rel,
        total_waiting_truck_minutes: rf_wait,
    };

    let seed_hex = root_seed.secret_hex_for_leak_scan();
    let mut secret_tokens: Vec<&str> = fixture.secret_tokens();
    secret_tokens.push(seed_hex.as_str());

    let (delta, score_delta) = verify_paired_arms(
        &[fifo_arm.clone(), ready_first_arm.clone()],
        &paired_cut_id,
        &sealer_vk,
        &secret_tokens,
    )
    .map_err(|mut e| {
        e.completed_links = links.clone();
        e
    })?;
    if fifo_wait != 45 || rf_wait != 20 || delta != -25 || score_delta != 30 {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            links,
            format!(
                "unexpected paired results: fifo={fifo_wait}, rf={rf_wait}, delta={delta}, score_delta={score_delta}"
            ),
        ));
    }

    // Negative controls on paired verifier:
    let dropped_arm_refused_exit_8 = matches!(
        verify_paired_arms(
            std::slice::from_ref(&fifo_arm),
            &paired_cut_id,
            &sealer_vk,
            &secret_tokens
        ),
        Err(e) if e.exit_code == 8
    );
    let mut swapped_cut = ready_first_arm.clone();
    swapped_cut.paired_cut_id = "cut:m0:int-slice-005:different-cut".into();
    let swapped_cut_refused_exit_8 = matches!(
        verify_paired_arms(
            &[fifo_arm.clone(), swapped_cut],
            &paired_cut_id,
            &sealer_vk,
            &secret_tokens
        ),
        Err(e) if e.exit_code == 8
    );
    let swapped_order_refused_exit_8 = matches!(
        verify_paired_arms(
            &[ready_first_arm.clone(), fifo_arm.clone()],
            &paired_cut_id,
            &sealer_vk,
            &secret_tokens
        ),
        Err(e) if e.exit_code == 8
    );
    let wrong_vk = SigningKey::from_bytes(&[0x99u8; 32]).verifying_key();
    let wrong_key_refused_exit_8 = matches!(
        verify_paired_arms(
            &[fifo_arm.clone(), ready_first_arm.clone()],
            &paired_cut_id,
            &wrong_vk,
            &secret_tokens
        ),
        Err(e) if e.exit_code == 8
    );
    let mut tampered_score = ready_first_arm.clone();
    tampered_score.attestation.public_score_units = ExactU128(999);
    let tampered_score_refused_exit_8 = matches!(
        verify_paired_arms(
            &[fifo_arm.clone(), tampered_score],
            &paired_cut_id,
            &sealer_vk,
            &secret_tokens
        ),
        Err(e) if e.exit_code == 8
    );

    if !dropped_arm_refused_exit_8
        || !swapped_cut_refused_exit_8
        || !swapped_order_refused_exit_8
        || !wrong_key_refused_exit_8
        || !tampered_score_refused_exit_8
    {
        return Err(SliceRefusal::new(
            "FQUARRY-REF-232",
            8,
            "paired-receipt-verify",
            links,
            "INT-SLICE-005 paired negative controls did not all refuse exit 8",
        ));
    }
    links.push("paired-receipt-verify".to_owned());

    Ok((
        Slice005Result {
            paired_cut_id,
            sealer_verifying_key_hex: encode_lower_hex(sealer_vk.as_bytes()),
            world_handle: sealed_rec.world_handle,
            fifo_arm,
            ready_first_arm,
            paired_delta_truck_minutes: delta,
            attested_score_delta_units: score_delta,
            auditor_replay_matched,
            host_import_rejected_ref_601,
            dropped_arm_refused_exit_8,
            swapped_cut_refused_exit_8,
            swapped_order_refused_exit_8,
            wrong_key_refused_exit_8,
            tampered_score_refused_exit_8,
            sealed_secrets_absent_from_release: true,
        },
        links,
    ))
}

// ============================================================================
// Live CLI negative-control dispatcher (`xtask slices --negative <NAME>`)
// ============================================================================

/// All named M0 vertical-slice negative controls runnable directly via `xtask slices --negative`.
pub const M0_SLICE_NEGATIVE_CONTROLS: &[&str] = &[
    "slice001-cas-tamper",
    "slice001-cas-missing",
    "slice001-t2-no-notice",
    "slice001-t4-banned",
    "slice001-invented-record",
    "slice002-dry-on-wet",
    "slice003-double-count",
    "slice003-partial-cycle",
    "slice004-missing-witness",
    "slice004-missing-cost",
    "slice004-forged-residual",
    "slice005-dropped-arm",
    "slice005-swapped-cut",
    "slice005-wrong-key",
];

/// Execute one named negative control end-to-end and return the real `Err(SliceRefusal)`
/// (or `Ok(())` if a control unexpectedly failed to refuse!).
pub fn run_slice_negative_control(name: &str) -> Result<(), SliceError> {
    match name {
        "slice001-cas-tamper"
        | "slice001-cas-missing"
        | "slice001-t2-no-notice"
        | "slice001-t4-banned"
        | "slice001-invented-record" => captured::negative_control(name),
        "slice002-dry-on-wet" => {
            let pair = conserve_parcel_mass(2_500, 400).expect("pair");
            price_quantity_on_basis(&pair.wet().quantity, 1_800, pair.dry().quantity.basis())
                .map(|_| ())
                .map_err(|e| {
                    SliceRefusal::new(
                        "FQUARRY-REF-102",
                        3,
                        "invoice-event",
                        vec!["fixture-slate-mass".into()],
                        e.to_string(),
                    )
                })
        }
        "slice003-double-count" => {
            let entries = vec![
                TicketRevisionEntry {
                    ticket_activity_id: "tkt:gate-01:002".into(),
                    revision_id: "rev:1".into(),
                    supersedes: None,
                    wet_centi_st: 2_500,
                },
                TicketRevisionEntry {
                    ticket_activity_id: "tkt:gate-01:002".into(),
                    revision_id: "rev:2".into(),
                    supersedes: Some("rev:1".into()),
                    wet_centi_st: 2_300,
                },
            ];
            reconcile_ticket_population(&entries, true).map(|_| ())
        }
        "slice003-partial-cycle" => {
            let entries = vec![
                TicketRevisionEntry {
                    ticket_activity_id: "tkt:1".into(),
                    revision_id: "rev:1".into(),
                    supersedes: Some("rev:2".into()),
                    wet_centi_st: 2_500,
                },
                TicketRevisionEntry {
                    ticket_activity_id: "tkt:1".into(),
                    revision_id: "rev:2".into(),
                    supersedes: Some("rev:1".into()),
                    wet_centi_st: 2_300,
                },
                TicketRevisionEntry {
                    ticket_activity_id: "tkt:2".into(),
                    revision_id: "rev:1".into(),
                    supersedes: None,
                    wet_centi_st: 2_500,
                },
            ];
            reconcile_ticket_population(&entries, false).map(|_| ())
        }
        "slice004-missing-witness" => {
            let (mut s4, _) = run_int_slice_004().expect("base slice004");
            s4.card.evidence.compatible_witnesses.clear();
            s4.card.validate().map_err(|e| {
                SliceRefusal::new(
                    "FQUARRY-REF-201",
                    3,
                    "decision-card-validate",
                    vec!["ka-agg-26-regret".into()],
                    e.to_string(),
                )
            })
        }
        "slice004-missing-cost" => {
            let (mut s4, _) = run_int_slice_004().expect("base slice004");
            s4.card.evidence_cost.cost = None;
            s4.card.validate().map_err(|e| {
                SliceRefusal::new(
                    "FQUARRY-REF-201",
                    3,
                    "decision-card-validate",
                    vec!["ka-agg-26-regret".into()],
                    e.to_string(),
                )
            })
        }
        "slice004-forged-residual" => {
            let (mut s4, _) = run_int_slice_004().expect("base slice004");
            let b = s4
                .card
                .evaluation
                .no_test_worst_state_regret
                .basis()
                .clone();
            s4.card.evidence_cost.residual_regret = Money::from_minor_units(b, 0);
            s4.card.validate().map_err(|e| {
                SliceRefusal::new(
                    "FQUARRY-REF-201",
                    3,
                    "decision-card-validate",
                    vec!["ka-agg-26-regret".into()],
                    e.to_string(),
                )
            })
        }
        "slice005-dropped-arm" => {
            let (s5, _) = run_int_slice_005().expect("base slice005");
            let vk = SigningKey::from_bytes(&[0x55u8; 32]).verifying_key();
            verify_paired_arms(
                std::slice::from_ref(&s5.fifo_arm),
                &s5.paired_cut_id,
                &vk,
                &[],
            )
            .map(|_| ())
        }
        "slice005-swapped-cut" => {
            let (s5, _) = run_int_slice_005().expect("base slice005");
            let vk = SigningKey::from_bytes(&[0x55u8; 32]).verifying_key();
            let mut bad = s5.ready_first_arm;
            bad.paired_cut_id = "cut:m0:int-slice-005:swapped".into();
            verify_paired_arms(&[s5.fifo_arm, bad], &s5.paired_cut_id, &vk, &[]).map(|_| ())
        }
        "slice005-wrong-key" => {
            let (s5, _) = run_int_slice_005().expect("base slice005");
            let wrong_vk = SigningKey::from_bytes(&[0x99u8; 32]).verifying_key();
            verify_paired_arms(
                &[s5.fifo_arm, s5.ready_first_arm],
                &s5.paired_cut_id,
                &wrong_vk,
                &[],
            )
            .map(|_| ())
        }
        other => Err(SliceRefusal::new(
            "FQUARRY-REF-492",
            2,
            "negative-dispatch",
            Vec::new(),
            format!("unknown negative control `{other}`"),
        )),
    }
}

/// Compute a real build digest bound to the repository source tree via `hash_source_tree`
/// (falling back to hashing the live executable bytes if `root` is not a workspace root).
pub fn compute_real_build_digest(root: &Path) -> Result<Digest, String> {
    if root.join("Cargo.toml").is_file() && root.join("crates").is_dir() {
        let mut violations = Vec::new();
        let tree_digest = crate::scope::hash_source_tree(root, &mut violations);
        return Ok(tree_digest);
    }
    let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
    let bytes = std::fs::read(&exe).map_err(|e| format!("read {}: {e}", exe.display()))?;
    Ok(Digest::of_domain_bytes("fquarry.xtask.slices.exe", &bytes))
}

fn finalize_slice_record<T: Serialize>(
    slice_id: &str,
    build_digest: Digest,
    outcome: Result<(T, Vec<String>), SliceError>,
    neg_ok: bool,
    synthetic: bool,
) -> SliceDispositionRecord {
    let roster = m0_slice_roster(slice_id).expect("registered M0 slice roster");
    match outcome {
        Ok((res, links)) => {
            if let Err(err) = validate_slice_link_order(&roster, &links) {
                return SliceDispositionRecord {
                    slice_id: slice_id.to_owned(),
                    build_digest,
                    disposition: "Fail".into(),
                    links_executed: links,
                    output_digest: Digest::of_domain_bytes(
                        "fquarry.slices.roster_mismatch",
                        err.as_bytes(),
                    ),
                    first_failing_link: Some("roster-order-check".into()),
                    negative_controls_passed: false,
                    synthetic,
                };
            }
            // NEVER silently swallow a JCS canonicalization error (`Defect #1`)!
            let output_digest = match canonical_json_digest(&res) {
                Ok(d) => d,
                Err(err) => {
                    return SliceDispositionRecord {
                        slice_id: slice_id.to_owned(),
                        build_digest,
                        disposition: "Fail".into(),
                        links_executed: links,
                        output_digest: Digest::of_domain_bytes(
                            "fquarry.slices.jcs_fail",
                            err.as_bytes(),
                        ),
                        first_failing_link: Some("canonical-output-digest".into()),
                        negative_controls_passed: false,
                        synthetic,
                    };
                }
            };
            if !neg_ok {
                return SliceDispositionRecord {
                    slice_id: slice_id.to_owned(),
                    build_digest,
                    disposition: "Fail".into(),
                    links_executed: links,
                    output_digest,
                    first_failing_link: Some("negative-controls".into()),
                    negative_controls_passed: false,
                    synthetic,
                };
            }
            SliceDispositionRecord {
                slice_id: slice_id.to_owned(),
                build_digest,
                disposition: "PassSelfVerified".into(),
                links_executed: links,
                output_digest,
                first_failing_link: None,
                negative_controls_passed: true,
                synthetic,
            }
        }
        Err(refusal) => {
            let err_digest = canonical_json_digest(&refusal).unwrap_or_else(|_| {
                Digest::of_domain_bytes("fquarry.slices.fail", slice_id.as_bytes())
            });
            SliceDispositionRecord {
                slice_id: slice_id.to_owned(),
                build_digest,
                disposition: "Fail".into(),
                // Record ONLY the links that actually completed before refusal (`Defect #6`)!
                links_executed: refusal.completed_links,
                output_digest: err_digest,
                first_failing_link: Some(refusal.failing_link),
                negative_controls_passed: false,
                synthetic,
            }
        }
    }
}

/// Execute all five M0 vertical slices (`INT-SLICE-001..005`) and emit a deterministic
/// build-level disposition summary (`xtask slices`).
///
/// INT-SLICE-001 runs on `captured` only. Without it the slice fails at its first link and the other
/// four keep their own verdicts.
pub fn run_all_m0_slices(
    build_digest: Digest,
    captured: Option<&CapturedRecord>,
) -> SlicesRunSummary {
    let mut slices = Vec::with_capacity(5);

    let s1_neg_ok = matches!(
        run_slice_negative_control("slice001-cas-missing"),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-267" && e.exit_code == 8
    ) && matches!(
        run_slice_negative_control("slice001-cas-tamper"),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-267" && e.exit_code == 8
    ) && matches!(
        run_slice_negative_control("slice001-t2-no-notice"),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-253" && e.exit_code == 7
    ) && matches!(
        run_slice_negative_control("slice001-t4-banned"),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-251" && e.exit_code == 7
    ) && matches!(
        run_slice_negative_control("slice001-invented-record"),
        Err(ref e) if e.refusal_code == "FQUARRY-REF-259" && e.exit_code == 8
    );
    let s1_out = run_int_slice_001(captured);
    // A failed slice shows nothing about real data, so its record stays synthetic.
    let s1_synthetic = s1_out.is_err();
    slices.push(finalize_slice_record(
        "INT-SLICE-001",
        build_digest,
        s1_out,
        s1_neg_ok,
        s1_synthetic,
    ));

    // INT-SLICE-002
    let s2_out = run_int_slice_002();
    let s2_neg_ok = s2_out
        .as_ref()
        .is_ok_and(|(r, _)| !r.retry_added_second_effect && r.conflict_refused);
    slices.push(finalize_slice_record(
        "INT-SLICE-002",
        build_digest,
        s2_out,
        s2_neg_ok,
        true,
    ));

    // INT-SLICE-003
    let s3_out = run_int_slice_003();
    let s3_neg_ok = s3_out.as_ref().is_ok_and(|(r, _)| {
        r.double_count_refused_ref_101
            && r.partial_cycle_refused_ref_101
            && r.aliased_tickets.exit_code == 4
    });
    slices.push(finalize_slice_record(
        "INT-SLICE-003",
        build_digest,
        s3_out,
        s3_neg_ok,
        true,
    ));

    // INT-SLICE-004
    let s4_out = run_int_slice_004();
    let s4_neg_ok = s4_out.as_ref().is_ok_and(|(r, _)| {
        r.missing_witness_refused
            && r.missing_cost_refused
            && r.forged_residual_regret_refused
            && r.negative_cost_refused
            && r.unknown_adverse_action_refused
    });
    slices.push(finalize_slice_record(
        "INT-SLICE-004",
        build_digest,
        s4_out,
        s4_neg_ok,
        true,
    ));

    // INT-SLICE-005
    let s5_out = run_int_slice_005();
    let s5_neg_ok = s5_out.as_ref().is_ok_and(|(r, _)| {
        r.auditor_replay_matched
            && r.host_import_rejected_ref_601
            && r.dropped_arm_refused_exit_8
            && r.swapped_cut_refused_exit_8
            && r.swapped_order_refused_exit_8
            && r.wrong_key_refused_exit_8
            && r.tampered_score_refused_exit_8
            && r.sealed_secrets_absent_from_release
    });
    slices.push(finalize_slice_record(
        "INT-SLICE-005",
        build_digest,
        s5_out,
        s5_neg_ok,
        true,
    ));

    let all_passed = slices
        .iter()
        .all(|s| s.disposition == "PassSelfVerified" && s.negative_controls_passed);
    SlicesRunSummary {
        build_digest,
        all_passed,
        slices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fquarry_ledger::effect::FrameDisposition::{Committed, Compensated, Refused};

    struct Lot {
        config: ReservationConfig,
        cell: Cell,
        _folder: tempfile::TempDir,
    }

    impl Lot {
        fn open(config: ReservationConfig) -> Self {
            let folder = tempdir().unwrap();
            let (context, limits) = (config.context().clone(), JournalLimits::default());
            let cell = Cell::open(folder.path().join("cell"), context, limits).unwrap();
            Self {
                config,
                cell,
                _folder: folder,
            }
        }

        fn commit(
            &self,
            event: &str,
            after: Option<&str>,
            operation: ReservationOperation,
        ) -> FrameDisposition {
            let occurrence = format!("occ:{event}");
            let effect = "eff:test:shipment";
            let request =
                build_res_request(&self.config, &occurrence, effect, event, after, operation);
            let committed = commit_res(&self.cell, &self.config, &request).unwrap();
            committed.result.disposition
        }

        /// What the lot holds, and how much of it is reserved.
        fn balance(&self) -> (u128, u128) {
            let state = replay_reservations(
                &self.config,
                &self.cell.read().unwrap(),
                ReservationLimits::default(),
                DecodeBudget::standard(),
            );
            let weight = state.unwrap().balance("wet_centi_st").unwrap();
            (weight.physical, weight.reserved)
        }
    }

    #[test]
    fn a_lot_takes_in_the_slate_and_one_load_takes_the_same_mass_out() {
        // 10.00 st on hand and a slate of 31.07 st make 41.07 st.
        let slate = conserve_parcel_mass(3_107, 750).unwrap();
        let lot = Lot::open(lot_with_slate(&slate, 1_000).unwrap());
        let load = slate_load(&slate).unwrap();
        assert_eq!(load, res_amounts(3_107, 1));
        assert_eq!(lot.balance(), (4_107, 0));

        let reserve = ReservationOperation::Reserve {
            amounts: load.clone(),
        };
        let reserved = lot.commit("tr:reserve", None, reserve);
        assert_eq!(reserved, Committed);
        assert_eq!(lot.balance(), (4_107, 3_107));

        let ticket = ReservationOperation::Fulfil { amounts: load };
        let fulfilled = lot.commit("tr:ticket", Some("tr:reserve"), ticket);
        assert_eq!(fulfilled, Committed);
        assert_eq!(lot.balance(), (1_000, 0));
    }

    #[test]
    fn a_load_heavier_than_the_lot_is_refused_and_changes_nothing() {
        let slate = conserve_parcel_mass(2_500, 400).unwrap();
        let heavier = conserve_parcel_mass(2_501, 400).unwrap();
        let lot = Lot::open(lot_with_slate(&slate, 0).unwrap());
        for (event, load, disposition, balance) in [
            ("tr:heavier", &heavier, Refused, (2_500, 0)),
            ("tr:whole", &slate, Committed, (2_500, 2_500)),
        ] {
            let amounts = slate_load(load).unwrap();
            let reserve = ReservationOperation::Reserve { amounts };
            assert_eq!(lot.commit(event, None, reserve), disposition, "{event}");
            assert_eq!(lot.balance(), balance, "{event}");
        }
    }

    #[test]
    fn each_correction_in_the_ledger_becomes_a_revision_linked_to_the_one_before() {
        let slate = conserve_parcel_mass(5_000, 400).unwrap();
        let lot = Lot::open(lot_with_slate(&slate, 5_000).unwrap());
        let ticket = |weight| ReservationOperation::Fulfil {
            amounts: res_amounts(weight, 1),
        };
        let correct = |weight| ReservationOperation::Correct {
            ticket: EffectTransitionKey::new("tr:a").unwrap(),
            amounts: res_amounts(weight, 1),
        };
        let reserve = ReservationOperation::Reserve {
            amounts: res_amounts(5_000, 2),
        };
        for (event, after, operation, disposition) in [
            ("tr:reserve", None, reserve, Committed),
            ("tr:a", Some("tr:reserve"), ticket(2_500), Committed),
            // 25.00 st are left of the reservation, so this one weighed nothing.
            ("tr:heavy", Some("tr:reserve"), ticket(2_600), Refused),
            ("tr:b", Some("tr:reserve"), ticket(2_400), Committed),
            ("tr:a-2", Some("tr:a"), correct(2_300), Compensated),
            ("tr:a-3", Some("tr:a-2"), correct(2_350), Compensated),
        ] {
            assert_eq!(lot.commit(event, after, operation), disposition, "{event}");
        }

        let revisions = ticket_revisions(&lot.config, &lot.cell.read().unwrap()).unwrap();
        let expected = [
            ("tr:a", "tr:a", None, 2_500),
            ("tr:b", "tr:b", None, 2_400),
            ("tr:a", "tr:a-2", Some("tr:a"), 2_300),
            ("tr:a", "tr:a-3", Some("tr:a-2"), 2_350),
        ];
        let expected = expected.map(|(ticket, revision, earlier, weight)| TicketRevisionEntry {
            ticket_activity_id: ticket.into(),
            revision_id: revision.into(),
            supersedes: earlier.map(str::to_owned),
            wet_centi_st: weight,
        });
        assert_eq!(revisions, expected);
        // 23.50 + 24.00 = 47.50 st went out, so 52.50 of 100 st are left and 2.50 of the 50 st stay reserved.
        let shipped = reconcile_ticket_population(&revisions, false).unwrap();
        assert_eq!(shipped, 4_750);
        assert_eq!(lot.balance(), (5_250, 250));
    }
}
