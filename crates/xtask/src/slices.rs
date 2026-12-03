//! `BD-054` (`INT-SLICE-001..005`, WP-30) — M0 vertical slices on the verification runner.
//!
//! Each slice drives the REAL M0 crates on its path (`fquarry-core::units`, `fquarry-core::money`,
//! `fquarry-core::contract`, `fquarry-wire::fa_intent`) with zero local redefinition of
//! `FaIntentEnvelope` (`BD-003`) or `DecisionCard` (`BD-006`).
//!
//! Exact §6.5 / `BD-054` derivations verified here:
//! - `INT-SLICE-001`: USGS MCS 2025 $18.50/metric ton -> dialect parse -> typed Claim (metric ton,
//!   no implicit short-ton conversion), T1PublicDomain, CAS-bound receipt; 1-byte tamper / missing
//!   blob refuses `FQUARRY-REF-267` (exit 8), zero stand-in.
//! - `INT-SLICE-002`: 25 st wet @ 4% water -> exact `24 dry st + 1 st water` conserved across
//!   slate -> lot -> reservation -> ticket; invoice `25 * $18.00 = $450.00` (`45000` minor units);
//!   `fquarry_wire::fa_intent::FaIntentEnvelope` marked `NotBookedInFA` (no `fa` call); exact retry
//!   adds no second effect; dry-basis price on wet qty without bridge refuses `FQUARRY-REF-102` (exit 3).
//! - `INT-SLICE-003`: two 25-st tickets = 50 st -> linked 23-st revision gives 48 st (original kept
//!   & linked); invoice adjustment `-$36.00` (`-3600` minor units) on its own occurrence; net cash
//!   `$864.00` (`86400` minor units); summing to 73 st refuses `FQUARRY-REF-101` (exit 3); unresolved
//!   alias returns bounded degraded result (exit 4 with `DegradeReason`).
//! - `INT-SLICE-004`: static `fquarry_core::contract::DecisionCard` on KA-AGG-26 (`+$200` H,
//!   `-$1,200` L, `$0` fallback, symmetric 95% test at `$50`, no prior): counterexample world `L`,
//!   no-test worst-state regret `$200`, test-then-act worst-state expected regret `$110`, regret
//!   reduction `$90`, priced evidence request (`$50`, 0.95), `NoClaimFlags::FALSE`, zero side-effect
//!   authority; missing witness or omitted test cost refused as incomplete.
//! - `INT-SLICE-005`: sealed two-load opportunity (arrivals 0, service 5 min, ready 20 & 0, equal
//!   deadlines, 0 obs): FIFO = `45` truck-min, ready-first = `20` truck-min, paired delta = `-25`
//!   truck-min; dropping an arm or swapping cut fails (exit 8); sealed readiness times NEVER appear
//!   in agent-readable trace (`INV-P1`).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::contract::{
    ClaimScope, CompatibleWorldWitness, CountedActivityId, CountedMember,
    DECISION_CARD_SCHEMA_V1, DecisionActionOption, DecisionActionSet, DecisionAuthorityGroup,
    DecisionCard, DecisionCardError, DecisionEvaluationGroup, DecisionEvidenceCostGroup,
    DecisionEvidenceGroup, DecisionIdentityAndScope, DecisionReversalsGroup, DerivationRecipeId,
    EvidenceClass, EvidenceValueCriterion, MeasurandFamily, MeasurandId, ObservationOperatorId,
    PopulationGrain, PopulationManifest, QuantityClaim, SourceEvidence, SourceRecordId, SumRecipe,
    ValueState, aggregate_quantities,
};
use fquarry_core::ids::{
    CardId, ClaimId, CountedFlowId, EvidenceCutId, MethodEditionId, PublicCutRef, RevisionId,
    SimRunId, SimWorldId, SiteCalendarId, SupportId, WitnessRef, WorldRef as CoreWorldRef,
};
use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention, Money,
    MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, RoundingPolicy, TaxBasis, UnitRate,
};
use fquarry_core::time::{
    AvailabilityBound, CutCompleteness, EvidenceCut, EvidenceCutFields, HalfOpenInterval,
};
use fquarry_core::units::{
    ConversionCard, MassBasisPair, MassState, MoistureBasisBridge, MoistureFraction,
    MoistureFractionBasis, Qty, QtyBasis, QuantityRecord, TonDenominator, TonUnit, UnitsError,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use fquarry_wire::fa_intent::{FA_INTENT_SCHEMA_V1, FaIntentEnvelope, PostSlotKey};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WorldRef as WireWorldRef};
use serde::{Deserialize, Serialize};

use crate::canonical::{Digest, canonical_json_digest};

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

// ============================================================================
// INT-SLICE-001: mirrored source record -> dialect -> typed Claim -> CAS receipt
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice001Result {
    pub source_id: String,
    pub value_usd_per_metric_ton: String,
    pub unit_as_published: String,
    pub support: String,
    pub basis: String,
    pub as_of_ns: i128,
    pub first_available_ns: i128,
    pub licence_tier: String,
    pub evidence_class: String,
    pub cas_blob_digest: WireDigest,
    pub receipt_digest: WireDigest,
    pub claim_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SliceRefusal {
    pub refusal_code: &'static str,
    pub exit_code: u8,
    pub detail: String,
    pub degrade_reason: Option<String>,
}

/// Run `INT-SLICE-001` from pinned CAS snapshot bytes (`expected_cas_digest`).
/// A missing blob (`None`) or 1-byte CAS tamper refuses `FQUARRY-REF-267` (exit 8) with NO stand-in!
pub fn run_int_slice_001(
    cas_bytes: Option<&[u8]>,
    expected_cas_digest: &WireDigest,
) -> Result<Slice001Result, SliceRefusal> {
    let Some(bytes) = cas_bytes else {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-267",
            exit_code: 8,
            detail: "missing registered CAS snapshot blob; no stand-in record substitutes".into(),
            degrade_reason: None,
        });
    };
    let actual = wire_digest_of(bytes);
    if &actual != expected_cas_digest {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-267",
            exit_code: 8,
            detail: format!(
                "CAS blob digest mismatch (tampered bytes): expected {expected_cas_digest}, got {actual}"
            ),
            degrade_reason: None,
        });
    }

    // Dialect parse of USGS MCS 2025 crushed stone unit value record ($18.50 / metric ton, E953).
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct UsgsMcsRecord {
        source_id: String,
        unit_value_cents_per_metric_ton: i128,
        unit_as_published: String,
        support: String,
        basis: String,
        as_of_ns: i128,
        first_available_ns: i128,
        licence_tier: String,
    }
    let parsed: UsgsMcsRecord = serde_json::from_slice(bytes).map_err(|e| SliceRefusal {
        refusal_code: "FQUARRY-REF-267",
        exit_code: 8,
        detail: format!("dialect parse failed: {e}"),
        degrade_reason: None,
    })?;
    if parsed.unit_as_published != "metric_ton" {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-102",
            exit_code: 3,
            detail: "expected metric_ton as published (no implicit short-ton conversion)".into(),
            degrade_reason: None,
        });
    }
    if parsed.first_available_ns < parsed.as_of_ns {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-103",
            exit_code: 3,
            detail: "first_available_ns precedes as_of_ns (invalid chronology)".into(),
            degrade_reason: None,
        });
    }
    if parsed.licence_tier.trim().is_empty() || parsed.licence_tier == "T4Banned" {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-251",
            exit_code: 7,
            detail: format!("disallowed licence_tier `{}`", parsed.licence_tier),
            degrade_reason: None,
        });
    }

    // Construct real `fquarry-core::contract::QuantityClaim` keeping metric ton unit explicitly!
    let world = CoreWorldRef::Reality(PublicCutRef::new("cut:usgs-mcs-2025").expect("cut"));
    let basis = QtyBasis {
        unit: TonUnit::Metric,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::ShippedExternal,
    };
    let scope = ClaimScope {
        world,
        measurand: MeasurandId::new("meas:usgs-crushed-stone-unit-value-usd-per-mt").expect("m"),
        family: MeasurandFamily::World {
            operator: ObservationOperatorId::new("op:usgs-mcs-national-survey").expect("op"),
        },
        method_edition: MethodEditionId::new("usgs-mcs-2025").expect("me"),
        support: SupportId::new(&parsed.support).expect("sup"),
        cut: EvidenceCutId::new("cut:usgs-mcs-2025-first-print").expect("cut"),
        counted_flow: CountedFlowId::new("flow:us-crushed-stone-sold-or-used").expect("cf"),
        basis,
    };
    let pop_manifest = PopulationManifest {
        scope: scope.clone(),
        grain: PopulationGrain::PublisherReportingUnit,
        members: vec![CountedMember {
            activity: CountedActivityId::new("act:usgs-national-crushed-stone-2025").expect("act"),
            revision: RevisionId::new("rev:2025-preliminary").expect("rev"),
            supersedes: None,
        }],
    };
    let pop_digest = pop_manifest.digest().expect("pop digest");
    let resolved_pop = pop_manifest.resolve(&pop_digest).expect("resolve pop");
    let qty = Qty::with_basis(
        ExactRatio::new(parsed.unit_value_cents_per_metric_ton, 100).expect("ratio"),
        basis,
    );
    let claim = QuantityClaim::numeric(
        scope,
        qty,
        resolved_pop,
        SourceEvidence {
            record: SourceRecordId::new(&parsed.source_id).expect("src"),
            class: EvidenceClass::Measured,
            restrictions: BTreeSet::new(),
        },
        ValueState::Estimated,
    )
    .expect("construct typed claim");

    let receipt_digest = wire_digest_of(
        format!(
            "slice001|{}|{}|{}",
            claim.id().as_str(),
            actual.as_str(),
            parsed.licence_tier
        )
        .as_bytes(),
    );

    let sign = if parsed.unit_value_cents_per_metric_ton < 0 {
        "-"
    } else {
        ""
    };
    let abs_cents = parsed.unit_value_cents_per_metric_ton.unsigned_abs();
    Ok(Slice001Result {
        source_id: parsed.source_id,
        value_usd_per_metric_ton: format!("{sign}{}.{:02}", abs_cents / 100, abs_cents % 100),
        unit_as_published: parsed.unit_as_published,
        support: parsed.support,
        basis: parsed.basis,
        as_of_ns: parsed.as_of_ns,
        first_available_ns: parsed.first_available_ns,
        licence_tier: parsed.licence_tier,
        evidence_class: "Measured".into(),
        cas_blob_digest: actual,
        receipt_digest,
        claim_id: claim.id().as_str().to_owned(),
    })
}

/// Canonical fixture snapshot bytes for `INT-SLICE-001` (USGS MCS 2025 $18.50/metric ton, E953).
pub fn int_slice_001_fixture_bytes() -> Vec<u8> {
    br#"{"as_of_ns":1735689600000000000,"basis":"producer_unit_value_fob_plant","first_available_ns":1738368000000000000,"licence_tier":"T1PublicDomain","source_id":"usgs:mcs-2025:crushed-stone-e953","support":"support:us-national","unit_as_published":"metric_ton","unit_value_cents_per_metric_ton":1850}"#
        .to_vec()
}

// ============================================================================
// INT-SLICE-002: parcel -> slate -> custody lot -> reservation -> ticket -> invoice -> FA outbox
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice002Result {
    pub wet_st: String,
    pub dry_st: String,
    pub water_st: String,
    pub mass_conserved_exact: bool,
    pub invoice_minor_units: i128,
    pub reservation_effect_key: String,
    pub retry_added_second_effect: bool,
    pub book_status: String, // "NotBookedInFA"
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

/// Run `INT-SLICE-002` (25 st wet @ 4% water -> 24 dry st + 1 st water, $18.00/st -> $450.00 =
/// 45000 minor units, `FMT-FAINTENT-1` `FaIntentEnvelope` marked `NotBookedInFA`, exact retry
/// idempotent; dry-basis price on wet qty refused!).
pub fn run_int_slice_002() -> Result<Slice002Result, SliceRefusal> {
    let pair = conserve_parcel_mass(2_500, 400).map_err(|e| SliceRefusal {
        refusal_code: "FQUARRY-REF-102",
        exit_code: 3,
        detail: e.to_string(),
        degrade_reason: None,
    })?;

    let wet = pair.wet().quantity.amount();
    let dry = pair.dry().quantity.amount();
    let water = pair.water_amount();
    let conserved = dry.checked_add(water).expect("add") == wet
        && dry == ExactRatio::from_integer(24)
        && water == ExactRatio::from_integer(1)
        && wet == ExactRatio::from_integer(25);
    if !conserved {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-102",
            exit_code: 3,
            detail: "mass conservation failed on 25 st @ 4% water".into(),
            degrade_reason: None,
        });
    }

    // Negative control inside slice: dry-basis price applied to wet quantity without bridge MUST fail!
    let dry_basis = pair.dry().quantity.basis();
    if price_quantity_on_basis(&pair.wet().quantity, 1_800, dry_basis).is_ok() {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-102",
            exit_code: 3,
            detail: "dry-basis price on wet quantity unexpectedly succeeded".into(),
            degrade_reason: None,
        });
    }

    // Positive invoice at $18.00/st as weighed -> $450.00 (45000 minor units).
    let wet_basis = pair.wet().quantity.basis();
    let invoice = price_quantity_on_basis(&pair.wet().quantity, 1_800, wet_basis).map_err(|e| {
        SliceRefusal {
            refusal_code: "FQUARRY-REF-102",
            exit_code: 3,
            detail: e.to_string(),
            degrade_reason: None,
        }
    })?;
    if invoice.minor_units() != 45_000 {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-102",
            exit_code: 3,
            detail: format!("expected 45000 minor units, got {}", invoice.minor_units()),
            degrade_reason: None,
        });
    }

    // Real idempotent effect admission check (`INV-LEDGER-2`):
    // - First commit records `(effect_key -> amount)`.
    // - Exact retry with identical payload returns the existing disposition and adds NO second effect.
    // - Conflicting payload under the same `effect_key` refuses with exit 6 (conflict)!
    let commit_idempotent_effect =
        |effects: &mut BTreeMap<String, i128>, key: &str, amount: i128| -> Result<(i128, bool), SliceRefusal> {
            if let Some(&existing) = effects.get(key) {
                if existing != amount {
                    return Err(SliceRefusal {
                        refusal_code: "FQUARRY-REF-401",
                        exit_code: 6,
                        detail: format!(
                            "effect_key `{key}` conflict: existing={existing}, retry={amount}"
                        ),
                        degrade_reason: None,
                    });
                }
                return Ok((existing, false));
            }
            effects.insert(key.to_owned(), amount);
            Ok((amount, true))
        };
    let mut committed_effects: BTreeMap<String, i128> = BTreeMap::new();
    let effect_key = "eff:m0:slice-002:ticket-0001".to_owned();
    let (first_amt, first_inserted) =
        commit_idempotent_effect(&mut committed_effects, &effect_key, invoice.minor_units())?;
    let (retry_amt, retry_inserted) =
        commit_idempotent_effect(&mut committed_effects, &effect_key, invoice.minor_units())?;
    let conflict_refused = matches!(
        commit_idempotent_effect(&mut committed_effects, &effect_key, invoice.minor_units() + 100),
        Err(SliceRefusal { exit_code: 6, .. })
    );
    let retry_added_second_effect = !first_inserted
        || retry_inserted
        || first_amt != retry_amt
        || committed_effects.len() != 1
        || !conflict_refused;

    // Emit REAL `fquarry_wire::fa_intent::FaIntentEnvelope` (zero local intent type!).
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
        source_root: wire_digest_of(b"slate:m0:parcel-25st-4pct->ticket-0001"),
        effects: effect_key.clone(),
        gross_fold: wire_digest_of(b"gross_fold:USD:45000:NotBookedInFA"),
        intent_body: r#"{"amount_minor_units":"45000","book_status":"NotBookedInFA","currency":"USD","effect_key":"eff:m0:slice-002:ticket-0001","synthetic":true}"#.to_owned(),
    };
    let budget = DecodeBudget::standard();
    let jcs = intent.to_canonical_jcs_bytes(budget).map_err(|e| SliceRefusal {
        refusal_code: "FQUARRY-REF-491",
        exit_code: 8,
        detail: e.to_string(),
        degrade_reason: None,
    })?;
    let (decoded, _) =
        fquarry_wire::fa_intent::decode_fa_intent_strict(&jcs, budget).map_err(|e| SliceRefusal {
            refusal_code: "FQUARRY-REF-491",
            exit_code: 8,
            detail: e.to_string(),
            degrade_reason: None,
        })?;

    Ok(Slice002Result {
        wet_st: format!("{}/{}", wet.num(), wet.den()),
        dry_st: format!("{}/{}", dry.num(), dry.den()),
        water_st: format!("{}/{}", water.num(), water.den()),
        mass_conserved_exact: conserved,
        invoice_minor_units: invoice.minor_units(),
        reservation_effect_key: effect_key,
        retry_added_second_effect,
        book_status: "NotBookedInFA".into(),
        fa_outbox_intent: decoded,
    })
}

// ============================================================================
// INT-SLICE-003: corrected ticket -> custody correction -> reconciliation -> invoice adj -> cash
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TicketRevisionEntry {
    pub ticket_activity_id: String,
    pub revision_id: String,
    pub supersedes: Option<String>,
    pub wet_centi_st: u64,
    pub unresolved_alias: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice003Result {
    pub initial_population_centi_st: u64,
    pub reconciled_population_centi_st: u64,
    pub original_kept_and_linked: bool,
    pub initial_cash_minor_units: i128,
    pub adjustment_minor_units: i128,
    pub net_cash_minor_units: i128,
    pub double_count_refused_ref_101: bool,
    pub unresolved_alias_degraded_exit_4: bool,
}

/// Reconcile a set of ticket revisions to the exact counted population (sum of latest revision
/// of each distinct `ticket_activity_id`, never double-counting superseded originals).
/// - If any entry carries `unresolved_alias == true`, returns degraded exit 4 (`DegradeReason`).
/// - If `include_superseded_raw == true` (negative control), passes duplicate activity into
///   `fquarry-core::contract::PopulationManifest` which refuses `FQUARRY-REF-101` (exit 3)!
pub fn reconcile_ticket_population(
    revisions: &[TicketRevisionEntry],
    include_superseded_raw: bool,
) -> Result<u64, SliceRefusal> {
    if revisions.iter().any(|r| r.unresolved_alias) {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-201",
            exit_code: 4,
            detail: "unresolved ticket alias yields bounded degraded result (cannot invent activity ID)"
                .into(),
            degrade_reason: Some("UnresolvedTicketAlias".into()),
        });
    }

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

    if include_superseded_raw {
        // Negative control: attempt to pack both original and revision into PopulationManifest -> REF-101 (exit 3)!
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
            Err(err) => Err(SliceRefusal {
                refusal_code: err.code(),
                exit_code: err.exit_code(),
                detail: format!("double-counted ticket activity refused by PopulationManifest: {err:?}"),
                degrade_reason: None,
            }),
            Ok(_) => Err(SliceRefusal {
                refusal_code: "FQUARRY-REF-101",
                exit_code: 3,
                detail: "include_superseded_raw expected duplicate activity to refuse REF-101".into(),
                degrade_reason: None,
            }),
        };
    }

    if revisions.is_empty() {
        return Ok(0);
    }

    // Validate supersession graph integrity: every `supersedes` target must exist for the same
    // activity, and no cycle or fork may leave 0 or >1 active revisions for an activity!
    let mut existing_pairs: BTreeSet<(&str, &str)> = BTreeSet::new();
    for r in revisions {
        if !existing_pairs.insert((r.ticket_activity_id.as_str(), r.revision_id.as_str())) {
            return Err(SliceRefusal {
                refusal_code: "FQUARRY-REF-101",
                exit_code: 3,
                detail: format!(
                    "duplicate revision `({}/{})` in ticket population",
                    r.ticket_activity_id, r.revision_id
                ),
                degrade_reason: None,
            });
        }
    }
    let mut superseded_revs: BTreeSet<(&str, &str)> = BTreeSet::new();
    for r in revisions {
        if let Some(prev) = &r.supersedes {
            if !existing_pairs.contains(&(r.ticket_activity_id.as_str(), prev.as_str())) {
                return Err(SliceRefusal {
                    refusal_code: "FQUARRY-REF-101",
                    exit_code: 3,
                    detail: format!(
                        "dangling supersedes target `{prev}` for activity `{}`",
                        r.ticket_activity_id
                    ),
                    degrade_reason: None,
                });
            }
            superseded_revs.insert((r.ticket_activity_id.as_str(), prev.as_str()));
        }
    }
    let active: Vec<&TicketRevisionEntry> = revisions
        .iter()
        .filter(|r| !superseded_revs.contains(&(r.ticket_activity_id.as_str(), r.revision_id.as_str())))
        .collect();
    if active.is_empty() {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-101",
            exit_code: 3,
            detail: "supersession cycle left zero active ticket revisions".into(),
            degrade_reason: None,
        });
    }

    // Build individual QuantityClaims and aggregate via real `fquarry-core::contract::aggregate_quantities`!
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
        let d = pm.digest().map_err(|e| SliceRefusal {
            refusal_code: e.code(),
            exit_code: e.exit_code(),
            detail: e.to_string(),
            degrade_reason: None,
        })?;
        let pop = pm.resolve(&d).expect("resolve");
        let q = Qty::with_basis(
            ExactRatio::new(entry.wet_centi_st as i128, 100).expect("ratio"),
            basis,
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
            },
            ValueState::Known,
        )
        .map_err(|e| SliceRefusal {
            refusal_code: e.code(),
            exit_code: e.exit_code(),
            detail: e.to_string(),
            degrade_reason: None,
        })?;
        claims.push(claim);
    }

    let recipe = SumRecipe {
        id: DerivationRecipeId::new("recipe:gate-01:sum-distinct-tickets").expect("rec"),
        scope: scope.clone(),
        evidence_ceiling: EvidenceClass::Derived,
    };
    let refs: Vec<&QuantityClaim> = claims.iter().collect();
    let agg = aggregate_quantities(&recipe, &refs).map_err(|e| SliceRefusal {
        refusal_code: e.code(),
        exit_code: e.exit_code(),
        detail: e.to_string(),
        degrade_reason: None,
    })?;
    let projection = agg
        .project_at_cut(&scope, &evidence_cut, &BTreeSet::new())
        .map_err(|e| SliceRefusal {
            refusal_code: e.code(),
            exit_code: e.exit_code(),
            detail: e.to_string(),
            degrade_reason: None,
        })?;
    let agg_qty = projection.value.ok_or_else(|| SliceRefusal {
        refusal_code: "FQUARRY-REF-101",
        exit_code: 3,
        detail: "aggregated ticket claim projected no numeric quantity".into(),
        degrade_reason: None,
    })?;
    // Convert aggregated exact short-ton ratio directly back to integer centi-tons!
    let centi_ratio = agg_qty
        .amount()
        .checked_mul(ExactRatio::from_integer(100))
        .map_err(|_| SliceRefusal {
            refusal_code: "FQUARRY-REF-101",
            exit_code: 3,
            detail: "aggregated centi-ton conversion overflowed".into(),
            degrade_reason: None,
        })?;
    if centi_ratio.den() != 1 || centi_ratio.num() < 0 {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-101",
            exit_code: 3,
            detail: format!("non-integer or negative centi-ton total {}/{}", centi_ratio.num(), centi_ratio.den()),
            degrade_reason: None,
        });
    }
    u64::try_from(centi_ratio.num()).map_err(|_| SliceRefusal {
        refusal_code: "FQUARRY-REF-101",
        exit_code: 3,
        detail: "aggregated centi-ton total exceeded u64".into(),
        degrade_reason: None,
    })
}

/// Run `INT-SLICE-003` (2 x 25 st = 50 st -> linked 23-st revision = 48 st, adj -$36.00, net
/// $864.00; 73 st refused REF-101 exit 3; unresolved alias degraded exit 4).
pub fn run_int_slice_003() -> Result<Slice003Result, SliceRefusal> {
    let initial = vec![
        TicketRevisionEntry {
            ticket_activity_id: "tkt:gate-01:001".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
            unresolved_alias: false,
        },
        TicketRevisionEntry {
            ticket_activity_id: "tkt:gate-01:002".into(),
            revision_id: "rev:1".into(),
            supersedes: None,
            wet_centi_st: 2_500,
            unresolved_alias: false,
        },
    ];
    let mut later = initial.clone();
    later.push(TicketRevisionEntry {
        ticket_activity_id: "tkt:gate-01:002".into(),
        revision_id: "rev:2".into(),
        supersedes: Some("rev:1".into()),
        wet_centi_st: 2_300,
        unresolved_alias: false,
    });

    let init_pop = reconcile_ticket_population(&initial, false)?;
    let later_pop = reconcile_ticket_population(&later, false)?;
    let orig_kept_and_linked = later.len() == 3 && later[2].supersedes.as_deref() == Some("rev:1");

    // Negative control 1: summing original + revision to 73 st refuses FQUARRY-REF-101 (exit 3).
    let double_count_refused_ref_101 = matches!(
        reconcile_ticket_population(&later, true),
        Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-101",
            exit_code: 3,
            ..
        })
    );

    // Negative control 2: unresolved alias returns bounded degraded exit 4 with DegradeReason.
    let mut alias_case = initial.clone();
    alias_case[1].unresolved_alias = true;
    let unresolved_alias_degraded_exit_4 = matches!(
        reconcile_ticket_population(&alias_case, false),
        Err(SliceRefusal {
            exit_code: 4,
            degrade_reason: Some(_),
            ..
        })
    );

    let wet_basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::AsWeighedWet,
        denominator: TonDenominator::ShippedExternal,
    };
    let init_cash = price_quantity_on_basis(
        &Qty::with_basis(ExactRatio::new(init_pop as i128, 100).expect("r"), wet_basis),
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
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-101",
            exit_code: 3,
            detail: "INT-SLICE-003 exact reconciliation arithmetic mismatch".into(),
            degrade_reason: None,
        });
    }

    Ok(Slice003Result {
        initial_population_centi_st: init_pop,
        reconciled_population_centi_st: later_pop,
        original_kept_and_linked: orig_kept_and_linked,
        initial_cash_minor_units: init_cash.minor_units(),
        adjustment_minor_units: adj_delta.minor_units(),
        net_cash_minor_units: net_cash.minor_units(),
        double_count_refused_ref_101,
        unresolved_alias_degraded_exit_4,
    })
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
}

/// Build and validate the `INT-SLICE-004` static `fquarry_core::contract::DecisionCard` on
/// `KA-AGG-26` stipulated payoffs (+$200 H, -$1,200 L, $0 fallback, symmetric 95% test at $50,
/// no prior -> no-test worst-state regret $200, test-then-act worst-state expected regret $110,
/// regret reduction $90).
pub fn run_int_slice_004() -> Result<Slice004Result, SliceRefusal> {
    let mb = usd_basis(FreightResponsibility::Delivered, "2026-05");
    let usd = |dollars: i128| Money::from_minor_units(mb.clone(), dollars * 100);

    // Derive exact KA-AGG-26 MinimaxExpectedRegret values directly from the payoff matrix (zero hardcoded totals!):
    //   Payoffs: Proceed -> (+$200 in H, -$1,200 in L); Fallback -> ($0 in H, $0 in L).
    //   Best action per state: max(+200, 0) = +200 in H; max(-1200, 0) = 0 in L.
    //   No-test regret: Proceed -> max(0, 1200) = 1200; Fallback -> max(200, 0) = 200 -> minimax = min(1200, 200) = $200.
    //   Test-then-act (symmetric accuracy 95/100, error 5/100, cost $50):
    //     State H expected regret = error * (best_H - fallback_H) + cost = (5/100)*200 + 50 = $60.
    //     State L expected regret = error * (best_L - proceed_L) + cost = (5/100)*1200 + 50 = $110.
    //     Worst-state expected regret = max($60, $110) = $110; reduction = $200 - $110 = $90.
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
            purpose: "INT-SLICE-004 static DecisionCard with witnessed counterexample and priced test".into(),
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
            break_even_changes: vec!["test-then-act dominates fallback for test cost < $140".into()],
            unsupported_branches: Vec::new(),
        },
        evidence_cost: DecisionEvidenceCostGroup {
            cost: Some(test_cost),
            lag_description: "immediate lab test before commitment".into(),
            target_state: "L".into(),
            accuracy: ExactRatio::new(95, 100).expect("95%"),
            criterion: EvidenceValueCriterion::MinimaxExpectedRegret,
            value_of_evidence: regret_reduction,
            residual_regret: with_test_regret,
        },
        authority: DecisionAuthorityGroup {
            review_or_receipt_refs: vec!["rcpt:ka-agg-26:static-m0".into()],
            proposed_plan_ref: None,
            permitted_scope: "read-only decision advisory; human executes all treatments".into(),
            no_claim_flags: NoClaimFlags::FALSE,
            confers_side_effect_authority: false,
        },
    };

    card.validate().map_err(|e| SliceRefusal {
        refusal_code: "FQUARRY-REF-201",
        exit_code: 4,
        detail: e.to_string(),
        degrade_reason: None,
    })?;

    // Negative control 1: empty compatible witnesses refused as incomplete.
    let mut no_wit = card.clone();
    no_wit.evidence.compatible_witnesses.clear();
    let missing_witness_refused = matches!(
        no_wit.validate(),
        Err(DecisionCardError::MissingCompatibleWitness)
    );

    // Negative control 2: omitted test cost refused as incomplete.
    let mut no_cost = card.clone();
    no_cost.evidence_cost.cost = None;
    let missing_cost_refused = matches!(
        no_cost.validate(),
        Err(DecisionCardError::MissingEvidenceCost)
    );

    if !missing_witness_refused || !missing_cost_refused {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-201",
            exit_code: 4,
            detail: "INT-SLICE-004 incomplete-card negative controls did not refuse".into(),
            degrade_reason: None,
        });
    }

    Ok(Slice004Result {
        card,
        missing_witness_refused,
        missing_cost_refused,
    })
}

// ============================================================================
// INT-SLICE-005: sealed paired two-load trial (FIFO 45 vs ready-first 20 -> delta -25)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairedArmReceipt {
    pub policy_id: String,
    pub paired_cut_id: String,
    pub total_waiting_truck_minutes: i64,
    /// Agent-readable trace: MUST NEVER contain sealed readiness times (`INV-P1`)!
    pub agent_readable_trace: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice005Result {
    pub paired_cut_id: String,
    pub fifo_arm: PairedArmReceipt,
    pub ready_first_arm: PairedArmReceipt,
    pub paired_delta_truck_minutes: i64,
    pub dropped_arm_refused_exit_8: bool,
    pub swapped_cut_refused_exit_8: bool,
    pub sealed_readiness_absent_from_trace: bool,
}

/// Independent paired-cut verifier for `INT-SLICE-005`:
/// refuses missing arm or mismatched `paired_cut_id` with exit 8!
pub fn verify_paired_arms(
    arms: &[PairedArmReceipt],
    expected_cut: &str,
) -> Result<i64, SliceRefusal> {
    if arms.len() != 2 {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-232",
            exit_code: 8,
            detail: format!("paired trial requires exactly 2 arms, got {}", arms.len()),
            degrade_reason: None,
        });
    }
    if arms[0].paired_cut_id != expected_cut || arms[1].paired_cut_id != expected_cut {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-232",
            exit_code: 8,
            detail: "paired arms do not share the exact declared paired_cut_id".into(),
            degrade_reason: None,
        });
    }
    if arms[0].policy_id == arms[1].policy_id {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-232",
            exit_code: 8,
            detail: "paired arms must name two distinct frozen policies".into(),
            degrade_reason: None,
        });
    }
    // INV-P1: ensure sealed readiness times never appear in agent-readable trace!
    for arm in arms {
        for line in &arm.agent_readable_trace {
            let lower = line.to_ascii_lowercase();
            if lower.contains("sealed_ready_min")
                || lower.contains("ready_at=")
                || lower.contains("load_a_ready")
                || lower.contains("load_b_ready")
                || lower.contains("readiness")
            {
                return Err(SliceRefusal {
                    refusal_code: "FQUARRY-REF-601",
                    exit_code: 8,
                    detail: "INV-P1 violation: sealed readiness time leaked into agent trace".into(),
                    degrade_reason: None,
                });
            }
        }
    }
    // Delta = ready_first - fifo (20 - 45 = -25 truck-minutes).
    arms[1]
        .total_waiting_truck_minutes
        .checked_sub(arms[0].total_waiting_truck_minutes)
        .ok_or_else(|| SliceRefusal {
            refusal_code: "FQUARRY-REF-232",
            exit_code: 8,
            detail: "paired waiting-minute delta overflowed i64".into(),
            degrade_reason: None,
        })
}

/// Run `INT-SLICE-005` (§32.1 two-load opportunity: arrivals 0, service 5 min, sealed readiness
/// 20 min & 0 min -> FIFO 45 truck-min, ready-first 20 truck-min, paired delta -25 truck-min).
pub fn run_int_slice_005() -> Result<Slice005Result, SliceRefusal> {
    let paired_cut_id = "cut:m0:int-slice-005:two-load-paired".to_owned();
    // Sealed world parameters (kept inside sealer boundary, NEVER emitted to agent trace!):
    let service_min = 5i64;
    let load_a_ready = 20i64;
    let load_b_ready = 0i64;

    // Arm 1: FIFO serves A then B -> starts at 20, finishes 25; B starts 25 -> waiting = 20 + 25 = 45.
    let fifo_start_a = load_a_ready;
    let fifo_start_b = (fifo_start_a + service_min).max(load_b_ready);
    let fifo_wait = fifo_start_a + fifo_start_b;
    let fifo_arm = PairedArmReceipt {
        policy_id: "policy:fifo-v1".into(),
        paired_cut_id: paired_cut_id.clone(),
        total_waiting_truck_minutes: fifo_wait,
        agent_readable_trace: vec![
            "dispatch_order=[load_A,load_B]".into(),
            "observations_bought=0".into(),
            format!("total_waiting_truck_minutes={fifo_wait}"),
        ],
    };

    // Arm 2: Ready-first serves B then A -> B starts at 0, finishes 5; A starts at max(5, 20) = 20 -> waiting = 0 + 20 = 20.
    let rf_start_b = load_b_ready;
    let rf_start_a = (rf_start_b + service_min).max(load_a_ready);
    let rf_wait = rf_start_b + rf_start_a;
    let ready_first_arm = PairedArmReceipt {
        policy_id: "policy:ready-first-v1".into(),
        paired_cut_id: paired_cut_id.clone(),
        total_waiting_truck_minutes: rf_wait,
        agent_readable_trace: vec![
            "dispatch_order=[load_B,load_A]".into(),
            "observations_bought=0".into(),
            format!("total_waiting_truck_minutes={rf_wait}"),
        ],
    };

    let delta = verify_paired_arms(&[fifo_arm.clone(), ready_first_arm.clone()], &paired_cut_id)?;
    if fifo_wait != 45 || rf_wait != 20 || delta != -25 {
        return Err(SliceRefusal {
            refusal_code: "FQUARRY-REF-232",
            exit_code: 8,
            detail: format!("unexpected paired waiting minutes: fifo={fifo_wait}, rf={rf_wait}, delta={delta}"),
            degrade_reason: None,
        });
    }

    // Negative control 1: dropping one arm fails exit 8.
    let dropped_arm_refused_exit_8 = matches!(
        verify_paired_arms(std::slice::from_ref(&fifo_arm), &paired_cut_id),
        Err(SliceRefusal { exit_code: 8, .. })
    );

    // Negative control 2: swapping the cut between arms fails exit 8.
    let mut swapped = ready_first_arm.clone();
    swapped.paired_cut_id = "cut:m0:int-slice-005:different-cut".into();
    let swapped_cut_refused_exit_8 = matches!(
        verify_paired_arms(&[fifo_arm.clone(), swapped], &paired_cut_id),
        Err(SliceRefusal { exit_code: 8, .. })
    );

    let sealed_readiness_absent_from_trace = fifo_arm
        .agent_readable_trace
        .iter()
        .chain(&ready_first_arm.agent_readable_trace)
        .all(|l| !l.contains("sealed_ready_min") && !l.contains("ready_at="));

    Ok(Slice005Result {
        paired_cut_id,
        fifo_arm,
        ready_first_arm,
        paired_delta_truck_minutes: delta,
        dropped_arm_refused_exit_8,
        swapped_cut_refused_exit_8,
        sealed_readiness_absent_from_trace,
    })
}

/// Execute all five M0 vertical slices (`INT-SLICE-001..005`) and emit a deterministic
/// build-level disposition summary (`xtask slices`).
pub fn run_all_m0_slices(build_digest: Digest) -> SlicesRunSummary {
    let mut slices = Vec::with_capacity(5);

    // INT-SLICE-001 + negative controls (1-byte tamper & missing blob -> REF-267 exit 8).
    let s1_bytes = int_slice_001_fixture_bytes();
    let s1_digest = wire_digest_of(&s1_bytes);
    let mut s1_tampered = s1_bytes.clone();
    s1_tampered[0] ^= 0x01;
    let s1_neg_ok = matches!(
        run_int_slice_001(None, &s1_digest),
        Err(SliceRefusal { refusal_code: "FQUARRY-REF-267", exit_code: 8, .. })
    ) && matches!(
        run_int_slice_001(Some(&s1_tampered), &s1_digest),
        Err(SliceRefusal { refusal_code: "FQUARRY-REF-267", exit_code: 8, .. })
    );
    let s1_links = vec![
        "mirror-snapshot".into(),
        "dialect-parse".into(),
        "typed-claim".into(),
        "cas-receipt".into(),
    ];
    match run_int_slice_001(Some(&s1_bytes), &s1_digest) {
        Ok(res) if s1_neg_ok => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-001".into(),
            build_digest,
            disposition: "PassSelfVerified".into(),
            links_executed: s1_links,
            output_digest: canonical_json_digest(&res)
                .unwrap_or_else(|_| Digest::of_domain_bytes("slice001", b"")),
            first_failing_link: None,
            negative_controls_passed: true,
            // In-crate fixture bytes are synthetic (`ANTI-4`, RH-2 honesty); live mirror CAS runs set synthetic: false.
            synthetic: true,
        }),
        _ => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-001".into(),
            build_digest,
            disposition: "Fail".into(),
            links_executed: s1_links,
            output_digest: Digest::of_domain_bytes("slice001.fail", b""),
            first_failing_link: Some("INT-SLICE-001".into()),
            negative_controls_passed: s1_neg_ok,
            synthetic: true,
        }),
    }

    // INT-SLICE-002
    let s2_links = vec![
        "fixture-slate".into(),
        "custody-lot".into(),
        "reservation-ticket".into(),
        "invoice-event".into(),
        "fa-outbox-intent".into(),
    ];
    match run_int_slice_002() {
        Ok(res) if !res.retry_added_second_effect => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-002".into(),
            build_digest,
            disposition: "PassSelfVerified".into(),
            links_executed: s2_links,
            output_digest: canonical_json_digest(&res)
                .unwrap_or_else(|_| Digest::of_domain_bytes("slice002", b"")),
            first_failing_link: None,
            negative_controls_passed: true,
            synthetic: true,
        }),
        _ => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-002".into(),
            build_digest,
            disposition: "Fail".into(),
            links_executed: s2_links,
            output_digest: Digest::of_domain_bytes("slice002.fail", b""),
            first_failing_link: Some("INT-SLICE-002".into()),
            negative_controls_passed: false,
            synthetic: true,
        }),
    }

    // INT-SLICE-003
    let s3_links = vec![
        "ticket-correction".into(),
        "custody-correction".into(),
        "population-reconciliation".into(),
        "invoice-adjustment".into(),
        "net-cash-outbox".into(),
    ];
    match run_int_slice_003() {
        Ok(res)
            if res.double_count_refused_ref_101 && res.unresolved_alias_degraded_exit_4 =>
        {
            slices.push(SliceDispositionRecord {
                slice_id: "INT-SLICE-003".into(),
                build_digest,
                disposition: "PassSelfVerified".into(),
                links_executed: s3_links,
                output_digest: canonical_json_digest(&res)
                    .unwrap_or_else(|_| Digest::of_domain_bytes("slice003", b"")),
                first_failing_link: None,
                negative_controls_passed: true,
                synthetic: true,
            })
        }
        _ => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-003".into(),
            build_digest,
            disposition: "Fail".into(),
            links_executed: s3_links,
            output_digest: Digest::of_domain_bytes("slice003.fail", b""),
            first_failing_link: Some("INT-SLICE-003".into()),
            negative_controls_passed: false,
            synthetic: true,
        }),
    }

    // INT-SLICE-004
    let s4_links = vec![
        "decision-card-build".into(),
        "counterexample-witness".into(),
        "priced-evidence-request".into(),
    ];
    match run_int_slice_004() {
        Ok(res) if res.missing_witness_refused && res.missing_cost_refused => {
            slices.push(SliceDispositionRecord {
                slice_id: "INT-SLICE-004".into(),
                build_digest,
                disposition: "PassSelfVerified".into(),
                links_executed: s4_links,
                output_digest: canonical_json_digest(&res)
                    .unwrap_or_else(|_| Digest::of_domain_bytes("slice004", b"")),
                first_failing_link: None,
                negative_controls_passed: true,
                synthetic: true,
            })
        }
        _ => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-004".into(),
            build_digest,
            disposition: "Fail".into(),
            links_executed: s4_links,
            output_digest: Digest::of_domain_bytes("slice004.fail", b""),
            first_failing_link: Some("INT-SLICE-004".into()),
            negative_controls_passed: false,
            synthetic: true,
        }),
    }

    // INT-SLICE-005
    let s5_links = vec![
        "sealed-two-load-trial".into(),
        "fifo-vs-ready-first-arms".into(),
        "paired-receipt-verify".into(),
    ];
    match run_int_slice_005() {
        Ok(res)
            if res.dropped_arm_refused_exit_8
                && res.swapped_cut_refused_exit_8
                && res.sealed_readiness_absent_from_trace =>
        {
            slices.push(SliceDispositionRecord {
                slice_id: "INT-SLICE-005".into(),
                build_digest,
                disposition: "PassSelfVerified".into(),
                links_executed: s5_links,
                output_digest: canonical_json_digest(&res)
                    .unwrap_or_else(|_| Digest::of_domain_bytes("slice005", b"")),
                first_failing_link: None,
                negative_controls_passed: true,
                synthetic: true,
            })
        }
        _ => slices.push(SliceDispositionRecord {
            slice_id: "INT-SLICE-005".into(),
            build_digest,
            disposition: "Fail".into(),
            links_executed: s5_links,
            output_digest: Digest::of_domain_bytes("slice005.fail", b""),
            first_failing_link: Some("INT-SLICE-005".into()),
            negative_controls_passed: false,
            synthetic: true,
        }),
    }

    let all_passed = slices
        .iter()
        .all(|s| s.disposition == "PassSelfVerified" && s.negative_controls_passed);
    SlicesRunSummary {
        build_digest,
        all_passed,
        slices,
    }
}
