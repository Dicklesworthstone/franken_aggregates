//! The website's in-browser engine: one JSON request on stdin, one JSON reply on stdout.
//!
//! Every number a figure shows is computed here by the repository's own code: `fquarry-core`,
//! `fquarry-ledger` and the reference calculators in `fquarry-verify`. This file and `live.rs`
//! only parse decimals, call those functions and format what they return. They are not a crate:
//! `build.ts` compiles them against the workspace's locked libraries, so they add nothing to the
//! product closures.
//!
//! Inputs are synthetic except in `filing` and `road`, which take published figures the page
//! cites, and in `forecast`, which takes the project's own committed forecasts. A reply is an
//! illustration, never a claim about a real site.

mod live;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use fquarry_core::contract::CountedActivityId;
use fquarry_core::contract::EvidenceValueCriterion;
use fquarry_core::contract::authority as auth;
use fquarry_core::contract::evidence_value as ev;
use fquarry_core::contract::uncertainty::JointWorldId;
use fquarry_core::ids::{
    EntityId, EvidenceCutId, OccurrenceId, SalesStratumId, SimRunId, SimWorldId, SupportId,
    WorldRef,
};
use fquarry_core::money as fm;
use fquarry_core::time::{AggClock, HalfOpenInterval};
use fquarry_core::units::sales::{SaleLine, SalesCohort, SalesTotals};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_verify::exploits::probes::{evaluate_probe, frozen_m0_px_roster};
use fquarry_verify::known_answers::{
    acct, blast, dep, disp, haul, int_num, mkt, plant, qual, tally, twin,
};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde_json::{Value, json};

/// A refusal keeps its registered code; anything else is a bad request from the page.
enum Fail {
    Refused { code: String, exit: u8, why: String },
    Bad(String),
}
type Out = Result<Value, Fail>;

fn bad(why: impl Into<String>) -> Fail {
    Fail::Bad(why.into())
}
fn refused(code: impl Into<String>, exit: u8, why: impl Into<String>) -> Fail {
    Fail::Refused { code: code.into(), exit, why: why.into() }
}
macro_rules! refusals {
    ($($t:ty),+ $(,)?) => {$(
        impl From<$t> for Fail {
            fn from(e: $t) -> Self {
                refused(e.code.clone(), e.exit_code, e.detail.clone())
            }
        }
    )+};
}
refusals!(
    acct::AcctRefusal,
    blast::BlastRefusal,
    dep::DepRefusal,
    disp::DispRefusal,
    haul::HaulRefusal,
    int_num::IntNumRefusal,
    mkt::MktRefusal,
    plant::PlantRefusal,
    qual::QualRefusal,
    tally::TallyRefusal,
    twin::TwinRefusal,
);
impl From<fm::MoneyError> for Fail {
    fn from(e: fm::MoneyError) -> Self {
        refused(e.code(), e.exit_code(), e.to_string())
    }
}
impl From<ev::EvidenceValueError> for Fail {
    fn from(e: ev::EvidenceValueError) -> Self {
        refused(e.code(), e.exit_code(), e.to_string())
    }
}

/* ---------- Reading the request ---------- */

/// A plain decimal such as "-12.50" as an exact fraction.
fn decimal(s: &str) -> Result<(i128, u128), Fail> {
    let (neg, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    let (int, frac) = body.split_once('.').unwrap_or((body, ""));
    let digits = [int, frac].concat();
    if digits.is_empty() || digits.len() > 24 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad(format!("not a decimal: {s}")));
    }
    let num: i128 = digits.parse().map_err(|_| bad("decimal out of range"))?;
    Ok((if neg { -num } else { num }, 10u128.pow(frac.len() as u32)))
}
fn text(v: &Value) -> Result<String, Fail> {
    match v {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        _ => Err(bad("expected a decimal")),
    }
}
fn dec(q: &Value, key: &str) -> Result<(i128, u128), Fail> {
    decimal(&text(q.get(key).ok_or_else(|| bad(format!("missing {key}")))?)?)
}
fn int(q: &Value, key: &str) -> Result<i128, Fail> {
    match dec(q, key)? {
        (n, d) if n % (d as i128) == 0 => Ok(n / d as i128),
        _ => Err(bad(format!("{key} must be whole"))),
    }
}
fn list(q: &Value, key: &str) -> Result<Vec<(i128, u128)>, Fail> {
    q.get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| bad(format!("missing list {key}")))?
        .iter()
        .map(|v| decimal(&text(v)?))
        .collect()
}
fn flag(q: &Value, key: &str) -> bool {
    q.get(key).and_then(Value::as_bool).unwrap_or(false)
}

/// Rounds an exact fraction half to even at `dp` places, as text.
fn show(num: i128, den: u128, dp: u32) -> Result<String, Fail> {
    Ok(plant::BigRat::from_frac(num, den)?.format_fixed_half_even(dp)?)
}

/* ---------- Plant: the campaign LP ---------- */

fn plant_big(v: (i128, u128)) -> Result<plant::BigRat, Fail> {
    Ok(plant::BigRat::from_frac(v.0, v.1)?)
}
fn four(v: [(i128, u128); 4]) -> Result<[plant::BigRat; 4], Fail> {
    let [a, b, c, d] = v;
    Ok([plant_big(a)?, plant_big(b)?, plant_big(c)?, plant_big(d)?])
}

/// The two crusher settings and four products of the repository's plant fixture.
fn campaign(q: &Value) -> Result<plant::CampaignLpProblem, Fail> {
    let caps: [(i128, u128); 4] =
        list(q, "caps")?.try_into().map_err(|_| bad("caps needs four values"))?;
    Ok(plant::CampaignLpProblem {
        hours_limit: plant_big(dec(q, "hours")?)?,
        feed_cost_usd_per_st: plant::BigRat::from_int(3),
        s1_feed_tph: plant::BigRat::from_int(500),
        s2_feed_tph: plant::BigRat::from_int(420),
        s1_product_tph: four([(200, 1), (100, 1), (75, 1), (100, 1)])?,
        s2_product_tph: four([(1176, 10), (924, 10), (126, 1), (63, 1)])?,
        contributions_usd_per_st: four([(12, 1), (8, 1), (10, 1), (4, 1)])?,
        overflow_costs_usd_per_st: four([(1, 2), (1, 2), (2, 1), (1, 1)])?,
        caps_dry_st: four(caps)?,
        balance_injections_dry_st: four([(0, 1); 4])?,
    })
}
fn slate(q: &Value) -> Out {
    let prob = campaign(q)?;
    let cert = plant::certify_campaign_lp_sensitivities(
        &prob,
        &plant::BigRat::one(),
        plant::SensitivityObjectiveSource::UnroundedExactWitness,
    )?;
    let f = |v: &plant::BigRat, dp: u32| v.format_fixed_half_even(dp).map_err(Fail::from);
    let all = |v: &[plant::BigRat; 4], dp| v.iter().map(|x| f(x, dp)).collect::<Result<Vec<_>, _>>();
    let b = &cert.base;
    Ok(json!({
        "profit": f(&b.witness.objective_usd, 0)?,
        "hours": [f(&b.t1, 3)?, f(&b.t2, 3)?, f(&b.idle, 3)?],
        "produced": all(&b.produced, 0)?,
        "sold": all(&b.sold, 0)?,
        "overflow": all(&b.overflow, 0)?,
        // What one more of each is worth, up and down.
        "hour": [f(&cert.pi_h.plus_usd_per_unit, 2)?, f(&cert.pi_h.minus_usd_per_unit, 2)?],
        "ton": cert.mus.iter().map(|d| f(&d.plus_usd_per_unit, 2)).collect::<Result<Vec<_>, _>>()?,
        "demand": cert.kappas.iter().map(|d| f(&d.plus_usd_per_unit, 2)).collect::<Result<Vec<_>, _>>()?,
        "gap": f(&b.complementarity_gap, 0)?,
    }))
}

/// What a chosen plan earns. The tons it makes enter the same solver as stock with no hours left
/// to run, so sales, caps and overflow follow the project's rules; the feed is then paid for.
fn plan(q: &Value) -> Out {
    let mut prob = campaign(q)?;
    let (t1, t2) = (plant_big(dec(q, "t1")?)?, plant_big(dec(q, "t2")?)?);
    if t1.is_negative() || t2.is_negative() || t1.add(&t2)? > prob.hours_limit {
        return Err(bad("the plan needs more hours than the season has"));
    }
    let feed = prob.s1_feed_tph.mul(&t1)?.add(&prob.s2_feed_tph.mul(&t2)?)?;
    for j in 0..4 {
        prob.balance_injections_dry_st[j] =
            prob.s1_product_tph[j].mul(&t1)?.add(&prob.s2_product_tph[j].mul(&t2)?)?;
    }
    prob.hours_limit = plant::BigRat::zero();
    let r = plant::solve_campaign_lp(&prob)?;
    let profit = r.witness.objective_usd.sub(&prob.feed_cost_usd_per_st.mul(&feed)?)?;
    let all = |v: &[plant::BigRat; 4]| {
        v.iter().map(|x| x.format_fixed_half_even(0)).collect::<Result<Vec<_>, _>>()
    };
    Ok(json!({
        "profit": profit.format_fixed_half_even(0)?,
        "produced": all(&prob.balance_injections_dry_st)?,
        "overflow": all(&r.overflow)?,
    }))
}

fn bottleneck(q: &Value) -> Out {
    let g = |k: &str| plant_big(dec(q, k)?);
    let r = plant::evaluate_ka_agg_05(&g("old")?, &g("new")?, &g("screen")?, &g("line")?, &g("hours")?)?;
    Ok(json!({
        "gain_tph": r.effective_gain_tph.format_fixed_half_even(0)?,
        "gain": r.annual_gain_dry_st.format_fixed_half_even(0)?,
        "naive": r.naive_crusher_gain_dry_st.format_fixed_half_even(0)?,
    }))
}

/* ---------- Blast: charge inside a rolling 8 ms window ---------- */

fn shot(q: &Value) -> Out {
    let r = |v: (i128, u128)| blast::BlastRatio::new(v.0, v.1);
    let distance =
        blast::DistanceQty { amount: r(dec(q, "distance")?)?, unit: blast::DistanceUnit::Foot };
    let limit = blast::max_charge_per_delay_lb(distance)?;
    let half = r(dec(q, "scatter")?)?;
    let lb = r(dec(q, "charge")?)?;
    let times = list(q, "times")?;
    let mut intervals = Vec::new();
    let mut charges = Vec::new();
    for (i, t) in times.iter().enumerate() {
        let at = r(*t)?;
        intervals.push((at.checked_sub(half)?, at.checked_add(half)?, lb));
        charges.push(blast::TimedCharge {
            hole_id: format!("hole-{}", i + 1),
            nominal_time_ms: at,
            charge: blast::ChargeMassQty::pounds(lb),
        });
    }
    let window = blast::BlastRatio::from_int(8);
    let (worst, at) = blast::compute_upper_window_max(&intervals, window)?;
    let verdict = blast::evaluate_rolling_charge_window(
        Some(&charges),
        Some(&blast::TimingUncertaintySpec { half_width_ms: half }),
        window,
        blast::ChargeMassQty::pounds(limit),
    );
    let refusal = match verdict {
        Ok(_) => Value::Null,
        Err(e) => json!({"code": e.code, "exit": e.exit_code}),
    };
    let s = |v: blast::BlastRatio, dp| show(v.num(), v.den(), dp);
    Ok(json!({
        "limit": s(limit, 1)?,
        "worst": s(worst, 1)?,
        "share": s(worst.checked_div(limit)?, 4)?,
        "window": [s(at.start_ms, 2)?, s(at.end_ms, 2)?],
        "refusal": refusal,
    }))
}

/* ---------- Yard: does the pile agree with the tickets? ---------- */

fn pile(q: &Value) -> Out {
    let big = |v: (i128, u128)| tally::BigRat::new(v.0, v.1).map_err(Fail::from);
    let g = |k: &str| big(dec(q, k)?);
    let sq = |v: &tally::BigRat| v.square();
    let wet = g("ticket_wet")?;
    let moisture = g("moisture")?;
    let dry = wet.mul(&tally::BigRat::one().sub(&moisture));
    let ship = tally::propagate_wet_to_dry_variance(&wet, &dry, &g("scale_rel")?, &g("moisture_sd")?)?;
    // Production, dry shipments and pile change, with a pile change that leaves the chosen gap.
    let made = g("made")?;
    let gap = g("gap")?;
    let change = made.sub(&dry).sub(&gap);
    let one = tally::BigRat::one();
    let fit = tally::solve_single_constraint_wls(
        &[made, dry.clone(), change.clone()],
        &[sq(&g("made_sd")?), ship.total_var_s_dry.clone(), sq(&g("pile_sd")?)],
        &[one.clone(), one.neg(), one.neg()],
        &tally::BigRat::zero(),
        &big((1, 100))?,
    )?;
    let power = tally::evaluate_normal_power(&fit.total_variance, &big((1, 100))?, &big((8, 10))?, &gap)?;
    Ok(json!({
        "dry": dry.round_half_even_decimal(0),
        "ship_sd": ship.sd_s_dry.format_decimal(1),
        "change": change.round_half_even_decimal(0),
        "sd": power.closure_sd.format_decimal(1),
        "p": fit.p_value.format_decimal(6),
        "agrees": fit.passes_at_alpha,
        "power": power.power_at_probe.format_decimal(4),
        "detectable": power.mdb.format_decimal(0),
    }))
}

/// Two lots blended: the fines average by weight, a sand-equivalent result does not average at all.
fn blend(q: &Value) -> Out {
    let r = |v: (i128, u128)| dep::DepRatio::new(v.0, v.1);
    let lot = |id: &str, tons: &str, fines: &str| -> Result<dep::BlendSource, Fail> {
        Ok(dep::BlendSource {
            source_id: id.into(),
            dry_st: r(dec(q, tons)?)?,
            c117_fines: r(dec(q, fines)?)?,
            basis: dep::ReserveMassBasis::SaleableDry,
        })
    };
    let lots = [lot("lot-a", "tons_a", "fines_a")?, lot("lot-b", "tons_b", "fines_b")?];
    let out = dep::evaluate_blend_complement(&lots, r(dec(q, "low")?)?, r(dec(q, "high")?)?)?;
    let se = |id: &str, tons: &str, v: i128| -> Result<qual::NonAdditiveComponentInput, Fail> {
        let (n, d) = dec(q, tons)?;
        Ok(qual::NonAdditiveComponentInput {
            lot_id: id.into(),
            dry_mass_st: qual::QualRatio::new(n, d)?,
            observed_value: qual::QualRatio::new(v, 1)?,
        })
    };
    let average = match (dec(q, "tons_a")?.0, dec(q, "tons_b")?.0) {
        (0, _) | (_, 0) => Value::Null,
        _ => match qual::evaluate_non_additive_blend(
            qual::NonAdditivePropertyKind::SandEquivalent,
            None,
            &[se("lot-a", "tons_a", 60)?, se("lot-b", "tons_b", 30)?],
        ) {
            Ok(_) => Value::Null,
            Err(e) => json!({"code": e.code, "exit": e.exit_code, "why": e.detail}),
        },
    };
    Ok(json!({
        "fines": show(out.blended_c117.num(), out.blended_c117.den(), 5)?,
        "qualifies": out.qualifies,
        "sellable": show(out.qualified_yield_dry_st.num(), out.qualified_yield_dry_st.den(), 0)?,
        "average": average,
    }))
}

/* ---------- Haul: who can reach the job ---------- */

/// Delivered cents per ton at each distance, given in thousandths of a mile.
fn reach(q: &Value) -> Out {
    let m = |v: (i128, u128)| mkt::MktRatio::new(v.0, v.1);
    let h = |v: (i128, u128)| disp::ExactRatio::new(v.0, v.1);
    let (speed, fixed) = (h(dec(q, "speed")?)?, h(dec(q, "fixed_h")?)?);
    let (rate, load) = (dec(q, "truck_rate")?, dec(q, "payload")?);
    let payload = mkt::Quantity::new(m(load)?, mkt::MassUnitBasis::PayableShortTon);
    let mut out = Vec::new();
    for s in q.get("sources").and_then(Value::as_array).ok_or_else(|| bad("missing sources"))? {
        let gate = mkt::UnitRate::new(
            m(dec(s, "gate")?)?,
            mkt::PriceBasisKind::FobGate,
            mkt::MassUnitBasis::PayableShortTon,
            "USD".to_string(),
        )?;
        let mut cents = Vec::new();
        let mut cycle = Vec::new();
        for d in s.get("miles").and_then(Value::as_array).ok_or_else(|| bad("missing miles"))? {
            let miles = d.as_i64().ok_or_else(|| bad("miles must be thousandths"))?;
            let trip =
                disp::haul_cycle_cost(h((miles as i128, 1000))?, speed, fixed, h(rate)?, h(load)?)?;
            let hours = (trip.cycle_hours.num, trip.cycle_hours.den);
            let landed = mkt::delivered(&gate, m(rate)?, m(hours)?, &payload)?;
            cents.push(landed.delivered_money.cents as i64);
            cycle.push(hours);
        }
        let last = cycle.last().copied().unwrap_or((0, 1));
        out.push(json!({"cents": cents, "cycle_h": show(last.0, last.1, 3)?}));
    }
    Ok(json!({ "sources": out }))
}

/* ---------- Price: a sales mix, line by line ---------- */

fn money_basis(period: &str) -> Result<fm::MoneyBasis, Fail> {
    Ok(fm::MoneyBasis::new(
        fm::FaUnitRef::new("USD.cent", "synthetic-v1")?,
        fm::Currency::new("USD")?,
        2,
        PosixNanos(0),
        period,
        fm::PriceBasis {
            freight: fm::FreightResponsibility::FobPlant,
            freight_adjustment: fm::FreightAdjustment::Unadjusted,
            perimeter: fm::PricePerimeter::Reported,
            mix: fm::MixConvention::Observed,
            rebates: fm::RebateBasis::Net,
            tax: fm::TaxBasis::Exclusive,
        },
    )?)
}
fn mix(q: &Value) -> Out {
    let basis = QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    };
    let money = money_basis("synthetic-common-price-period")?;
    let id = basis.id().map_err(|e| bad(e.to_string()))?;
    let cohort = |key: &str| -> Result<SalesCohort, Fail> {
        let rows = q.get(key).and_then(Value::as_array).ok_or_else(|| bad("missing cohort"))?;
        let mut lines = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let r = |k: &str| -> Result<fm::ExactRatio, Fail> {
                let (n, d) = dec(row, k)?;
                Ok(fm::ExactRatio::new(n, d)?)
            };
            lines.push(SaleLine {
                activity: CountedActivityId::new(&format!("ticket-{i}"))
                    .map_err(|e| bad(e.to_string()))?,
                comparable_stratum: Some(
                    SalesStratumId::new(&format!("product-{i}")).map_err(|e| bad(e.to_string()))?,
                ),
                quantity: Qty::with_basis(r("tons")?, basis),
                price: fm::UnitRate::new(r("price")?, money.clone(), id.clone()),
                variable_cost: fm::UnitRate::new(r("cost")?, money.clone(), id.clone()),
            });
        }
        SalesCohort::from_lines(&lines).map_err(|e| refused(e.code(), e.exit_code(), e.to_string()))
    };
    let cmp = cohort("before")?
        .compare(&cohort("after")?)
        .map_err(|e| refused(e.code(), e.exit_code(), e.to_string()))?;
    let side = |t: &SalesTotals| -> Out {
        let s = |v: fm::ExactRatio, dp| show(v.num(), v.den(), dp);
        Ok(json!({
            "asp": s(t.asp.amount(), 2)?,
            "revenue": s(t.revenue.amount(), 0)?,
            "contribution": s(t.contribution.amount(), 0)?,
        }))
    };
    let like = match &cmp.matched_price_change {
        Some(rate) => json!(show(rate.amount().num(), rate.amount().den(), 2)?),
        None => Value::Null,
    };
    let change = cmp.contribution_change.amount();
    Ok(json!({
        "before": side(&cmp.original)?,
        "after": side(&cmp.current)?,
        "change": show(change.num(), change.den(), 0)?,
        "like_for_like": like,
    }))
}

/* ---------- Decide: is the test worth buying? ---------- */

struct Test {
    gain: i128,
    loss: i128,
    accuracy: (i128, u128),
    cost: i128,
    late: bool,
    permit: bool,
}
fn study(t: &Test) -> Result<ev::FiniteEvidenceEvaluation, Fail> {
    let basis = money_basis("synthetic-common-horizon")?;
    let usd = |v: i128| fm::ExactMoney::new(basis.clone(), fm::ExactRatio::from_integer(v));
    let world = |id: &str| JointWorldId::new(id).map_err(|e| bad(e.to_string()));
    let both = || BTreeSet::from(["act".to_string(), "wait".to_string()]);
    let (n, d) = t.accuracy;
    let hit = fm::ExactRatio::new(n, d)?;
    let miss = fm::ExactRatio::new(d as i128 - n, d)?;
    let state = |id: &str, act: i128, lawful: bool| -> Result<ev::EvidenceState, Fail> {
        Ok(ev::EvidenceState {
            world: world(id)?,
            payoffs: BTreeMap::from([("act".into(), usd(act)), ("wait".into(), usd(0))]),
            lawful_actions: if lawful { both() } else { BTreeSet::from(["wait".to_string()]) },
        })
    };
    let result = |id: &str, good, poor| -> Result<ev::EvidenceOutcome, Fail> {
        Ok(ev::EvidenceOutcome {
            id: id.into(),
            available_at: PosixNanos(if t.late { 101 } else { 20 }),
            likelihoods: BTreeMap::from([(world("good")?, good), (world("poor")?, poor)]),
            available_actions: both(),
        })
    };
    Ok(ev::evaluate_finite_evidence(&ev::FiniteEvidenceStudy {
        schema: ev::FINITE_EVIDENCE_SCHEMA.into(),
        criterion: EvidenceValueCriterion::MinimaxExpectedRegret,
        policy_class: ev::EvidencePolicyClass::DeterministicObservable,
        decision_at: PosixNanos(10),
        exercise_deadline: PosixNanos(100),
        actions: vec!["act".into(), "wait".into()],
        fallback_action: "wait".into(),
        no_study_actions: both(),
        states: vec![state("good", t.gain, true)?, state("poor", -t.loss, t.permit)?],
        outcomes: vec![result("pass", hit, miss)?, result("fail", miss, hit)?],
        cost: usd(t.cost),
        max_policies: ev::MAX_EVIDENCE_POLICIES,
    })?)
}
fn evidence(q: &Value) -> Out {
    let test = |accuracy, cost| -> Result<Test, Fail> {
        Ok(Test {
            gain: int(q, "gain")?,
            loss: int(q, "loss")?,
            accuracy,
            cost,
            late: flag(q, "late"),
            permit: !flag(q, "no_permit"),
        })
    };
    let r = study(&test(dec(q, "accuracy")?, int(q, "cost")?)?)?;
    let s = |m: &fm::ExactMoney| show(m.amount().num(), m.amount().den(), 0);
    // The most the test can cost and still help: the same study, free of charge.
    let free = study(&test(dec(q, "accuracy")?, 0)?)?;
    let mut edge = Vec::new();
    for a in q.get("curve").and_then(Value::as_array).into_iter().flatten() {
        let at = study(&test(decimal(&text(a)?)?, 0)?)?;
        edge.push(s(&at.net_regret_reduction)?);
    }
    Ok(json!({
        "buy": r.selected == ev::EvidenceSelection::Study,
        "without": {"action": r.no_study.action, "regret": s(&r.no_study.worst_regret)?},
        "with": {
            "pass": r.with_study.outcome_actions.get("pass"),
            "fail": r.with_study.outcome_actions.get("fail"),
            "regret": s(&r.with_study.worst_regret_after_cost)?,
        },
        "value": s(&r.net_regret_reduction)?,
        "ceiling": s(&free.net_regret_reduction)?,
        "policies": r.evaluated_policies,
        "authority": r.confers_side_effect_authority,
        "curve": edge,
    }))
}

/* ---------- Gym: planted exploits, and what clean runs prove ---------- */

fn exploits(q: &Value) -> Out {
    let off = flag(q, "detectors_off");
    let probes: Vec<Value> = frozen_m0_px_roster()
        .probes
        .iter()
        .map(|entry| {
            let r = evaluate_probe(entry, off);
            json!({
                "id": r.id,
                "class": entry.detector,
                "cheat": entry.adverse_summary,
                "response": entry.expected_response,
                "disabled": entry.applicability != fquarry_verify::exploits::M0Applicability::Exercised,
                "escaped": r.escaped,
                "honest": r.reference_score_cents.map(|m| m.cents().to_string()),
                "scored": r.adverse_score_cents.map(|m| m.cents().to_string()),
                "refusal": r.refusal.map(|f| json!({"code": f.code, "why": f.message})),
            })
        })
        .collect();
    Ok(json!({ "probes": probes }))
}
fn clean(q: &Value) -> Out {
    let runs = u32::try_from(int(q, "runs")?).map_err(|_| bad("runs"))?;
    let alpha = int_num::ExactRat::new(5, 100)?;
    let b = int_num::zero_failure_upper_bound_bracket(runs, &alpha)?;
    let bound = b.rounds_uniquely_to(6).ok_or_else(|| bad("bound did not round uniquely"))?;
    Ok(json!({ "bound": bound }))
}

/* ---------- Agents: a request against a mandate ---------- */

fn auth_err(e: auth::AuthorityError) -> Fail {
    let why = e.to_string();
    let why = why.split_once(": ").map_or(why.clone(), |(_, w)| w.to_string());
    refused(e.code(), e.exit_code(), why)
}
fn desk(q: &Value) -> Out {
    let id = |e: &dyn std::fmt::Display| bad(e.to_string());
    let hash = |c: char| WireDigest::parse_hex(&c.to_string().repeat(64)).map_err(|e| bad(format!("{e:?}")));
    let span = |a, b| HalfOpenInterval::new(PosixNanos(a), PosixNanos(b)).map_err(|e| id(&e));
    let scope = || -> Result<auth::AuthorityScope, Fail> {
        auth::AuthorityScope::new(
            EntityId::new("quarry-1").map_err(|e| id(&e))?,
            SupportId::new("gate-hour-1").map_err(|e| id(&e))?,
        )
        .map_err(auth_err)
    };
    let tons = |v: i128| -> Result<auth::LimitAmounts, Fail> {
        let v = u128::try_from(v).map_err(|_| bad("tons must not be negative"))?;
        Ok([(auth::LimitId::new("dry-st").map_err(auth_err)?, ExactU128(v))].into())
    };
    let terms = |limit: i128| -> Result<auth::GrantTerms, Fail> {
        auth::GrantTerms::new(auth::GrantTermsFields {
            permissions: [auth::Permission::Reserve].into(),
            classes: [auth::ActionClass::Dispatch].into(),
            clocks: vec![AggClock::Event],
            scopes: [scope()?].into(),
            purpose: auth::PurposeId::new("aggregate-operations").map_err(auth_err)?,
            validity: span(0, 100)?,
            limits: tons(limit)?,
        })
        .map_err(auth_err)
    };
    let sim = WorldRef::Sim(
        SimRunId::new("run-1").map_err(|e| id(&e))?,
        SimWorldId::new("world-1").map_err(|e| id(&e))?,
    );
    let company = EntityId::new("company-1").map_err(|e| id(&e))?;
    let who = |s: &str| auth::PrincipalId::new(s).map_err(auth_err);
    let work = |s: &str| auth::WorkloadId::new(s).map_err(auth_err);
    let note = |s: &str| auth::AuthorityRef::new(s).map_err(auth_err);
    let grant = |s: &str| auth::MandateId::new(s).map_err(auth_err);
    let name = q.get("desk").and_then(Value::as_str).unwrap_or("dispatch");
    let charter = auth::Charter::new(auth::CharterFields {
        id: auth::CharterId::new("charter-1").map_err(auth_err)?,
        root_mandate: grant("yard")?,
        accountable: who("owner")?,
        company: company.clone(),
        world: sim.clone(),
        epoch: ExactU128(1),
        baseline: note("baseline-1")?,
        objective: note("objective-1")?,
        escalation: note("owner-1")?,
        terms: terms(int(q, "ceiling")?)?,
    })
    .map_err(auth_err)?;
    let mandate = |m: &str, parent: Option<&str>, issuer: &str, limit: i128| -> Result<auth::Mandate, Fail> {
        auth::Mandate::new(auth::MandateFields {
            id: grant(m)?,
            charter: charter.fields().id.clone(),
            parent: parent.map(grant).transpose()?,
            issuer: who(issuer)?,
            holder: who(m)?,
            workload: work(m)?,
            world: sim.clone(),
            revocation_epoch: ExactU128(1),
            terms: terms(limit)?,
        })
        .map_err(auth_err)
    };
    let path = vec![
        mandate("yard", None, "owner", int(q, "ceiling")?)?,
        mandate(name, Some("yard"), "yard", int(q, "mandate")?)?,
    ];
    let basis = |read: char| -> Result<auth::BasisRef, Fail> {
        Ok(auth::BasisRef {
            evidence_cut: EvidenceCutId::new("cut-1").map_err(|e| id(&e))?,
            read_versions: [(auth::ReadSetKey::new("stock:quarry-1").map_err(auth_err)?, hash(read)?)].into(),
            rule_epoch: ExactU128(1),
            hold_epoch: ExactU128(1),
            plan: None,
            receipt: None,
        })
    };
    let twist = q.get("twist").and_then(Value::as_str).unwrap_or("");
    // A Reality request names a world the charter does not cover.
    let world = if twist == "reality" {
        serde_json::from_value::<WorldRef>(json!({"Reality": "reality-1"})).unwrap_or(WorldRef::Sim(
            SimRunId::new("run-2").map_err(|e| id(&e))?,
            SimWorldId::new("elsewhere").map_err(|e| id(&e))?,
        ))
    } else {
        sim.clone()
    };
    let intent = auth::ActionIntent::new(auth::ActionIntentFields {
        occurrence: OccurrenceId::new("occurrence-1").map_err(|e| id(&e))?,
        actor: who(name)?,
        workload: work(name)?,
        mandate: grant(name)?,
        company: company.clone(),
        world,
        scope: scope()?,
        purpose: auth::PurposeId::new("aggregate-operations").map_err(auth_err)?,
        class: auth::ActionClass::Dispatch,
        permission: auth::Permission::Reserve,
        clock: AggClock::Event,
        at: PosixNanos(15),
        basis: basis(if twist == "stale" { '2' } else { '1' })?,
        payload: hash('3')?,
        debits: tons(int(q, "tons")?)?,
    })
    .map_err(auth_err)?;
    let current = auth::CurrentAuthority {
        authenticated_actor: who(name)?,
        authenticated_workload: work(name)?,
        at: PosixNanos(15),
        company,
        world: sim.clone(),
        scope: scope()?,
        charter_epoch: ExactU128(1),
        charter_revoked: false,
        mandates: path
            .iter()
            .map(|m| {
                let revoked = twist == "revoked" && m.fields().parent.is_some();
                (m.fields().id.clone(), auth::MandateStatus { epoch: ExactU128(1), revoked })
            })
            .collect(),
        basis: basis('1')?,
        hold: if twist == "hold" { auth::HoldState::Held } else { auth::HoldState::Clear },
        reserved_approval: None,
    };
    let usage: auth::AuthorityUsage = [
        (auth::UsageAccount::Charter(charter.fields().id.clone()), tons(int(q, "used_yard")?)?),
        (auth::UsageAccount::Mandate(grant("yard")?), tons(int(q, "used_yard")?)?),
        (auth::UsageAccount::Mandate(grant(name)?), tons(int(q, "used_desk")?)?),
    ]
    .into();
    let ok = auth::authorize(&charter, &path, &intent, &current, &usage).map_err(auth_err)?;
    Ok(json!({ "admitted": true, "binding": ok.binding().to_string() }))
}

/* ---------- Public: what outside data can decide ---------- */

fn rail(q: &Value) -> Out {
    let big = |v: (i128, u128)| twin::BigRat::from_frac(v.0, v.1);
    let (save, cost) = (big(dec(q, "saving")?)?, big(dec(q, "cost")?)?);
    let mut out = Vec::new();
    for a in list(q, "outputs")? {
        let v = twin::evaluate_rail_option_value(
            a.0 / a.1 as i128,
            0,
            int(q, "order")?,
            int(q, "yard")?,
            &save,
            &cost,
        )?;
        out.push(v.round_half_even_scaled(0)?.to_string());
    }
    Ok(json!({ "values": out }))
}

/// 25 tons over the scale, as dry stone and water: the README's first example.
fn ticket(q: &Value) -> Out {
    let (w, m) = (dec(q, "wet")?, dec(q, "moisture")?);
    let wet = fm::ExactRatio::new(w.0, w.1)?;
    let water = wet.checked_mul(fm::ExactRatio::new(m.0, m.1)?)?;
    let dry = wet.checked_sub(water)?;
    let tonnes = TonUnit::Short
        .convert(dry, TonUnit::Metric)
        .map_err(|e| refused(e.code(), e.exit_code(), e.to_string()))?;
    Ok(json!({
        "dry": show(dry.num(), dry.den(), 3)?,
        "water": show(water.num(), water.den(), 3)?,
        "dry_tonnes": show(tonnes.num(), tonnes.den(), 8)?,
    }))
}

fn answer(q: &Value) -> Out {
    match q.get("op").and_then(Value::as_str).unwrap_or("") {
        "slate" => slate(q),
        "plan" => plan(q),
        "bottleneck" => bottleneck(q),
        "shot" => shot(q),
        "pile" => pile(q),
        "blend" => blend(q),
        "reach" => reach(q),
        "mix" => mix(q),
        "evidence" => evidence(q),
        "exploits" => exploits(q),
        "clean" => clean(q),
        "desk" => desk(q),
        "rail" => rail(q),
        "ticket" => ticket(q),
        "truck" => live::truck(q),
        "filing" => live::filing(q),
        "road" => live::road(q),
        "ledger" => live::ledger(q),
        "forecast" => live::forecast(q),
        other => Err(bad(format!("unknown op {other}"))),
    }
}

fn main() {
    let mut raw = String::new();
    let mut synthetic = true;
    let reply = match std::io::stdin().read_to_string(&mut raw) {
        Ok(_) => match serde_json::from_str::<Value>(&raw) {
            Ok(q) => {
                synthetic = !matches!(q.get("op").and_then(Value::as_str), Some("filing" | "road" | "forecast"));
                answer(&q)
            }
            Err(e) => Err(bad(e.to_string())),
        },
        Err(e) => Err(bad(e.to_string())),
    };
    println!(
        "{}",
        match reply {
            Ok(data) => json!({"ok": true, "synthetic": synthetic, "data": data}),
            Err(Fail::Refused { code, exit, why }) =>
                json!({"ok": false, "refusal": {"code": code, "exit": exit, "why": why}}),
            Err(Fail::Bad(why)) => json!({"ok": false, "error": why}),
        }
    );
}
