//! GATE-CORE-01 case runner for `tests/e2e/bd-004.sh` (BD-004).
//!
//! `gate_core_01_case <fixture.json> <step>` runs one GATE-CORE-01 case through the production
//! `fquarry-core` units, sales and time code, prints one JSON line with the observed values next
//! to the hand-written expectations from the fixture, and exits:
//! - positive cases: 0 when every observed value equals the fixture, 8 otherwise;
//! - missing-basis controls: the production refusal's own exit code (3 for FQUARRY-REF-102),
//!   or 8 when the control is accepted;
//! - 2 for usage errors, 5 when the fixture cannot be read.
//!
//! Cut steps also print the `EvidenceCutId`s the implementation selected, so the script can
//! compare them across replays. Producer self-check only (`PassSelfVerified`).

use std::process::ExitCode;

use fquarry_core::contract::CountedActivityId;
use fquarry_core::ids::{
    CardId, ClaimId, CountedFlowId, EvidenceCutId, MethodEditionId, PublicCutRef, SalesStratumId,
    SiteCalendarId, SupportId, WitnessRef, WorldRef,
};
use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis, UnitRate,
};
use fquarry_core::time::{
    AvailabilityBound, CalendarFields, CutCompleteness, DstFold, EvidenceCut, EvidenceCutFields,
    HalfOpenInterval, JournalPosition, OffsetPeriod, RecordedMembership, SiteCalendar,
    TemporalStamp,
};
use fquarry_core::units::sales::{SaleLine, SalesCohort};
use fquarry_core::units::{
    ConversionCard, MassBasisPair, MassState, MoistureBasisBridge, MoistureFraction,
    MoistureFractionBasis, Qty, QtyBasis, QuantityRecord, TonDenominator, TonUnit,
};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde_json::{Value, json};

type Outcome = Result<(Value, bool), String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!(
            "usage: gate_core_01_case <fixture.json> <meta|moisture|metric|asp|moisture-missing-basis|asp-missing-basis|cut-dst-first|cut-dst-second|cut-late-recovery|cut-superseded-approval>"
        );
        return ExitCode::from(2);
    }
    let raw = match std::fs::read(&args[0]) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!("cannot read fixture {}: {e}", args[0]);
            return ExitCode::from(5);
        }
    };
    let fixture: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("fixture {} is not JSON: {e}", args[0]);
            return ExitCode::from(5);
        }
    };
    let step = args[1].as_str();
    let outcome = match step {
        "meta" => Ok((
            json!({
                "fixture_digest": blake3::hash(&raw).to_hex().to_string(),
                "schema": fixture["schema"],
            }),
            true,
        )),
        "moisture" => moisture(&fixture["moisture"]),
        "metric" => metric(&fixture["metric"]),
        "asp" => asp(&fixture["asp"]),
        "moisture-missing-basis" => {
            return control(
                step,
                &fixture["missing_basis"]["moisture"],
                MoistureFraction::new(ratio(1, 25), None)
                    .map(|_| ())
                    .map_err(|e| (e.code().to_string(), e.exit_code(), e.to_string())),
            );
        }
        "asp-missing-basis" => {
            return control(
                step,
                &fixture["missing_basis"]["asp"],
                Qty::new(
                    ratio(80_000, 1),
                    Some(TonUnit::Short),
                    Some(MassState::OvenDry),
                    None,
                )
                .map(|_| ())
                .map_err(|e| (e.code().to_string(), e.exit_code(), e.to_string())),
            );
        }
        "cut-dst-first" => dst_cut(&fixture["time_cuts"], DstFold::First),
        "cut-dst-second" => dst_cut(&fixture["time_cuts"], DstFold::Second),
        "cut-late-recovery" => late_recovery(&fixture["time_cuts"]["late_recovery"]),
        "cut-superseded-approval" => superseded(&fixture["time_cuts"]["superseded_approval"]),
        other => {
            eprintln!("unknown step `{other}`");
            return ExitCode::from(2);
        }
    };
    match outcome {
        Ok((mut out, matches)) => {
            out["step"] = json!(step);
            out["matches_fixture"] = json!(matches);
            println!("{out}");
            ExitCode::from(if matches { 0 } else { 8 })
        }
        Err(e) => {
            println!(
                "{}",
                json!({"step": step, "error": e, "matches_fixture": false})
            );
            ExitCode::from(8)
        }
    }
}

/// A missing-basis control: print the observed refusal and exit with its own exit code.
fn control(step: &str, expected: &Value, result: Result<(), (String, u8, String)>) -> ExitCode {
    match result {
        Ok(()) => {
            println!(
                "{}",
                json!({"step": step, "refusal": null, "exit": 0, "expected": expected,
                       "error": "control was accepted; a missing basis must refuse"})
            );
            ExitCode::from(8)
        }
        Err((code, exit, message)) => {
            println!(
                "{}",
                json!({"step": step, "refusal": code, "exit": exit, "message": message,
                       "expected": expected})
            );
            ExitCode::from(exit)
        }
    }
}

fn ratio(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).expect("valid fixture ratio")
}

fn val(r: ExactRatio) -> Value {
    serde_json::to_value(r).expect("ExactRatio serializes")
}

/// Compare observed named values with the fixture section; return (report, all equal).
fn compare(section: &Value, observed: &[(&str, Value)]) -> (Value, bool) {
    let mut all = true;
    let mut obs = serde_json::Map::new();
    let mut mismatches = Vec::new();
    for (key, value) in observed {
        if &section[*key] != value {
            all = false;
            mismatches.push(json!({"field": key, "observed": value, "expected": section[*key]}));
        }
        obs.insert((*key).to_string(), value.clone());
    }
    (json!({"observed": obs, "mismatches": mismatches}), all)
}

// ---- moisture and metric (the plan's 25 st load) -------------------------------------------

fn record(amount: ExactRatio, state: MassState) -> Result<QuantityRecord, String> {
    Ok(QuantityRecord {
        quantity: Qty::with_basis(
            amount,
            QtyBasis {
                unit: TonUnit::Short,
                state,
                denominator: TonDenominator::ShippedExternal,
            },
        ),
        support: SupportId::new("gate-core-01-lot-1").map_err(|e| e.to_string())?,
        cut: EvidenceCutId::new("gate-core-01-cut-1").map_err(|e| e.to_string())?,
        counted_flow: CountedFlowId::new("gate-core-01-ticket-1").map_err(|e| e.to_string())?,
    })
}

fn pair(fraction: ExactRatio, basis: MoistureFractionBasis) -> Result<MassBasisPair, String> {
    let scope = record(ratio(25, 1), MassState::AsWeighedWet)?;
    let card = ConversionCard {
        id: CardId::new("gate-core-01-moisture-card").map_err(|e| e.to_string())?,
        moisture_claim: ClaimId::new("gate-core-01-moisture-claim").map_err(|e| e.to_string())?,
        method: MethodEditionId::new("gate-core-01-method-edition").map_err(|e| e.to_string())?,
        valid: HalfOpenInterval::new(PosixNanos(10), PosixNanos(20)).map_err(|e| e.to_string())?,
        support: scope.support.clone(),
        cut: scope.cut.clone(),
        counted_flow: scope.counted_flow.clone(),
        fraction: MoistureFraction::new(fraction, Some(basis)).map_err(|e| e.to_string())?,
    };
    let method = card.method.clone();
    MoistureBasisBridge::new(MassState::AsWeighedWet, MassState::OvenDry, card)
        .map_err(|e| e.to_string())?
        .mass_pair(&scope, &method, PosixNanos(10))
        .map_err(|e| e.to_string())
}

fn moisture(section: &Value) -> Outcome {
    let wet_basis = pair(ratio(1, 25), MoistureFractionBasis::WetBasis)?;
    let dry_basis = pair(ratio(1, 24), MoistureFractionBasis::DryBasis)?;
    let converted = MoistureFraction::new(ratio(1, 25), Some(MoistureFractionBasis::WetBasis))
        .and_then(|f| f.to_basis(MoistureFractionBasis::DryBasis))
        .map_err(|e| e.to_string())?;
    let (mut out, all) = compare(
        section,
        &[
            ("wet_st", val(wet_basis.wet().quantity.amount())),
            ("dry_st", val(wet_basis.dry().quantity.amount())),
            ("water_st", val(wet_basis.water_amount())),
            ("wet_basis_fraction", val(ratio(1, 25))),
            ("dry_basis_fraction", val(converted.amount())),
        ],
    );
    let same_pair = wet_basis == dry_basis;
    out["dry_basis_pair_equals_wet_basis_pair"] = json!(same_pair);
    Ok((out, all && same_pair))
}

fn metric(section: &Value) -> Outcome {
    let short = pair(ratio(1, 25), MoistureFractionBasis::WetBasis)?;
    let metric = short
        .convert_unit(TonUnit::Metric)
        .map_err(|e| e.to_string())?;
    let back = metric
        .convert_unit(TonUnit::Short)
        .map_err(|e| e.to_string())?;
    let (mut out, all) = compare(
        section,
        &[
            ("dry_t", val(metric.dry().quantity.amount())),
            ("water_t", val(metric.water_amount())),
            ("wet_t", val(metric.wet().quantity.amount())),
        ],
    );
    let round_trip = back == short;
    out["short_round_trip_exact"] = json!(round_trip);
    Ok((out, all && round_trip))
}

// ---- C111 ASP cohort ---------------------------------------------------------------------

fn asp(section: &Value) -> Outcome {
    let price_basis = PriceBasis {
        freight: FreightResponsibility::FobPlant,
        freight_adjustment: FreightAdjustment::Unadjusted,
        perimeter: PricePerimeter::Reported,
        mix: MixConvention::Observed,
        rebates: RebateBasis::Net,
        tax: TaxBasis::Exclusive,
    };
    let money_basis = MoneyBasis::new(
        FaUnitRef::new("USD.cent", "synthetic-v1").map_err(|e| e.to_string())?,
        Currency::new("USD").map_err(|e| e.to_string())?,
        2,
        PosixNanos(0),
        "C111-synthetic-common-price-period",
        price_basis,
    )
    .map_err(|e| e.to_string())?;
    let qty_basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    };
    let basis_id = qty_basis.id().map_err(|e| e.to_string())?;
    let cohort = |key: &str| -> Result<SalesCohort, String> {
        let rows = section[key]
            .as_array()
            .ok_or_else(|| format!("fixture asp.{key} missing"))?;
        let mut lines = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let stratum = row[0].as_str().ok_or("stratum")?;
            let tons = row[1].as_i64().ok_or("tons")?;
            let price = row[2].as_i64().ok_or("price")?;
            let cost = row[3].as_i64().ok_or("variable cost")?;
            lines.push(SaleLine {
                activity: CountedActivityId::new(&format!("{key}-{i}"))
                    .map_err(|e| e.to_string())?,
                comparable_stratum: Some(SalesStratumId::new(stratum).map_err(|e| e.to_string())?),
                quantity: Qty::with_basis(ratio(tons.into(), 1), qty_basis),
                price: UnitRate::new(
                    ratio(price.into(), 1),
                    money_basis.clone(),
                    basis_id.clone(),
                ),
                variable_cost: UnitRate::new(
                    ratio(cost.into(), 1),
                    money_basis.clone(),
                    basis_id.clone(),
                ),
            });
        }
        SalesCohort::from_lines(&lines).map_err(|e| e.to_string())
    };
    let comparison = cohort("original_lines")?
        .compare(&cohort("current_lines")?)
        .map_err(|e| e.to_string())?;
    let matched = comparison
        .matched_price_change
        .as_ref()
        .ok_or("no matched-price change for a fully matched cohort")?;
    let (mut out, all) = compare(
        section,
        &[
            ("original_asp", val(comparison.original.asp.amount())),
            ("current_asp", val(comparison.current.asp.amount())),
            ("quantity_st", val(comparison.original.quantity.amount())),
            (
                "original_revenue",
                val(comparison.original.revenue.amount()),
            ),
            ("current_revenue", val(comparison.current.revenue.amount())),
            ("matched_price_change", val(matched.amount())),
            (
                "original_contribution",
                val(comparison.original.contribution.amount()),
            ),
            (
                "current_contribution",
                val(comparison.current.contribution.amount()),
            ),
            (
                "contribution_change",
                val(comparison.contribution_change.amount()),
            ),
        ],
    );
    // Each figure stays on its own basis: the matched change is a MatchedCohort rate.
    let matched_basis = matched.money_basis().price_basis().mix == MixConvention::MatchedCohort;
    let same_quantity = comparison.current.quantity == comparison.original.quantity;
    out["matched_change_basis_is_matched_cohort"] = json!(matched_basis);
    out["current_quantity_equals_original"] = json!(same_quantity);
    Ok((out, all && matched_basis && same_quantity))
}

// ---- time cuts ---------------------------------------------------------------------------

fn digest(c: char) -> Result<WireDigest, String> {
    WireDigest::parse_hex(&c.to_string().repeat(64)).map_err(|e| e.to_string())
}

fn interval(start: i128, end: i128) -> Result<HalfOpenInterval, String> {
    HalfOpenInterval::new(PosixNanos(start), PosixNanos(end)).map_err(|e| e.to_string())
}

fn witnessed(at: i128) -> Result<AvailabilityBound, String> {
    Ok(AvailabilityBound::Witnessed {
        at: PosixNanos(at),
        witness: WitnessRef::new("gate-core-01-time-witness").map_err(|e| e.to_string())?,
    })
}

fn position(sequence: u128, frame: char) -> Result<JournalPosition, String> {
    Ok(JournalPosition {
        sequence: ExactU128(sequence),
        frame: digest(frame)?,
    })
}

fn membership() -> Result<RecordedMembership, String> {
    RecordedMembership::new(digest('b')?, [position(1, 'a')?, position(2, 'b')?])
        .map_err(|e| e.to_string())
}

fn cut_fields() -> Result<EvidenceCutFields, String> {
    Ok(EvidenceCutFields {
        world: WorldRef::Reality(
            PublicCutRef::new("gate-core-01-public-cut").map_err(|e| e.to_string())?,
        ),
        valid_at: PosixNanos(50),
        known_at: witnessed(10)?,
        recorded_head: digest('b')?,
        calendar: SiteCalendarId::new("gate-core-01-calendar-v1").map_err(|e| e.to_string())?,
        source_cut: digest('c')?,
        completeness: CutCompleteness::Verified {
            witness: WitnessRef::new("gate-core-01-roster-witness").map_err(|e| e.to_string())?,
        },
    })
}

fn stamp() -> Result<TemporalStamp, String> {
    Ok(TemporalStamp {
        valid: interval(0, 100)?,
        observed_at: PosixNanos(5),
        first_available: witnessed(10)?,
        recorded_at: position(1, 'a')?,
    })
}

fn cut(fields: EvidenceCutFields) -> Result<EvidenceCut, String> {
    EvidenceCut::new(fields).map_err(|e| e.to_string())
}

fn eligibility(
    cut: &EvidenceCut,
    stamp: &TemporalStamp,
    members: &RecordedMembership,
) -> Result<String, String> {
    cut.eligibility(stamp, members)
        .map(|e| format!("{e:?}"))
        .map_err(|e| e.to_string())
}

fn ns(section: &Value, key: &str) -> Result<i128, String> {
    section[key]
        .as_str()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("fixture time_cuts.{key} missing"))
}

fn dst_cut(section: &Value, fold: DstFold) -> Outcome {
    let (calendar_lo, calendar_mid, calendar_hi) = (
        1_793_404_800_000_000_000_i128,
        1_793_512_800_000_000_000_i128,
        1_793_577_600_000_000_000_i128,
    );
    let calendar = SiteCalendar::new(CalendarFields {
        id: SiteCalendarId::new("gate-core-01-fall-back-2026").map_err(|e| e.to_string())?,
        zone: "America/New_York".into(),
        tz_revision: "gate-core-01-fixture-v1".into(),
        witness: Some(WitnessRef::new("gate-core-01-calendar-witness").map_err(|e| e.to_string())?),
        offsets: vec![
            OffsetPeriod {
                utc: interval(calendar_lo, calendar_mid)?,
                offset_seconds: -14_400,
            },
            OffsetPeriod {
                utc: interval(calendar_mid, calendar_hi)?,
                offset_seconds: -18_000,
            },
        ],
        shifts: vec![],
        holidays: vec![],
    })
    .map_err(|e| e.to_string())?;
    let local = PosixNanos(ns(section, "dst_local_ns")?);
    let unfolded = calendar
        .map_local(local, None)
        .err()
        .map(|e| e.code().to_string());
    let mapped = calendar
        .map_local(local, Some(fold))
        .map_err(|e| e.to_string())?;
    let (key, expected_utc) = match fold {
        DstFold::First => ("dst_first_utc_ns", ns(section, "dst_first_utc_ns")?),
        DstFold::Second => ("dst_second_utc_ns", ns(section, "dst_second_utc_ns")?),
    };
    let mut fields = cut_fields()?;
    fields.valid_at = mapped.utc;
    fields.calendar = mapped.calendar.clone();
    let selected = cut(fields)?;
    let mut observation = stamp()?;
    observation.valid = interval(mapped.utc.0, mapped.utc.0 + 1)?;
    let included = eligibility(&selected, &observation, &membership()?)?;
    let ok = mapped.utc.0 == expected_utc
        && mapped.fold == Some(fold)
        && unfolded.as_deref() == section["dst_unfolded_refusal"].as_str()
        && included == "Included";
    let mut observed = serde_json::Map::new();
    observed.insert(key.to_string(), json!(mapped.utc.0.to_string()));
    observed.insert("fold".to_string(), json!(format!("{fold:?}")));
    observed.insert("unfolded_refusal".to_string(), json!(unfolded));
    observed.insert("eligibility".to_string(), json!(included));
    let mut expected = serde_json::Map::new();
    expected.insert(key.to_string(), section[key].clone());
    expected.insert(
        "unfolded_refusal".to_string(),
        section["dst_unfolded_refusal"].clone(),
    );
    Ok((
        json!({
            "observed": observed,
            "expected": expected,
            "selected_cut_ids": [selected.id().as_str()],
        }),
        ok,
    ))
}

fn late_recovery(section: &Value) -> Outcome {
    let mut recovered = stamp()?;
    recovered.first_available = witnessed(20)?;
    recovered.recorded_at = position(2, 'b')?;
    let prospective = cut(cut_fields()?)?;
    let mut retro_fields = cut_fields()?;
    retro_fields.known_at = witnessed(20)?;
    let retrospective = cut(retro_fields)?;
    let mut old_fields = cut_fields()?;
    old_fields.known_at = witnessed(20)?;
    old_fields.recorded_head = digest('a')?;
    let old_head = cut(old_fields)?;
    let old_members =
        RecordedMembership::new(digest('a')?, [position(1, 'a')?]).map_err(|e| e.to_string())?;
    let (mut out, all) = compare(
        section,
        &[
            (
                "prospective",
                json!(eligibility(&prospective, &recovered, &membership()?)?),
            ),
            (
                "retrospective",
                json!(eligibility(&retrospective, &recovered, &membership()?)?),
            ),
            (
                "retrospective_old_head",
                json!(eligibility(&old_head, &recovered, &old_members)?),
            ),
        ],
    );
    out["selected_cut_ids"] = json!([
        prospective.id().as_str(),
        retrospective.id().as_str(),
        old_head.id().as_str()
    ]);
    Ok((out, all))
}

fn superseded(section: &Value) -> Outcome {
    let mut predecessor = stamp()?;
    predecessor.valid = interval(0, 50)?;
    let mut successor = stamp()?;
    successor.valid = interval(50, 100)?;
    successor.recorded_at = position(2, 'b')?;
    let at_50 = cut(cut_fields()?)?;
    let mut fields_49 = cut_fields()?;
    fields_49.valid_at = PosixNanos(49);
    let at_49 = cut(fields_49)?;
    let members = membership()?;
    let (mut out, all) = compare(
        section,
        &[
            (
                "at_50_predecessor",
                json!(eligibility(&at_50, &predecessor, &members)?),
            ),
            (
                "at_50_successor",
                json!(eligibility(&at_50, &successor, &members)?),
            ),
            (
                "at_49_predecessor",
                json!(eligibility(&at_49, &predecessor, &members)?),
            ),
            (
                "at_49_successor",
                json!(eligibility(&at_49, &successor, &members)?),
            ),
        ],
    );
    out["selected_cut_ids"] = json!([at_50.id().as_str(), at_49.id().as_str()]);
    Ok((out, all))
}
