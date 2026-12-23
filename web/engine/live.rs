//! The page's live demos: a truck against federal law, a filing against itself, a road at
//! published prices, a ledger someone edits and the forecasts the project has committed to.

use super::*;

use fquarry_core::ids::{DomainEffectKey, EffectTransitionKey, UnitId};
use fquarry_ledger::effect::{
    EffectIdentity, EffectIndex, EffectPhase, EffectPreflight, EffectRequest, FrameDisposition,
    StoredDisposition,
};
use fquarry_ledger::forecast_registry as tape;
use fquarry_ledger::frame::{JOURNAL_FRAME_SCHEMA_V1, JournalFrame, frame_digest};
use fquarry_ledger::journal::JournalContext;
use fquarry_ledger::reservation as book;
use fquarry_verify::gates::trust_root::TrustRoot;
use fquarry_verify::journal_replay as replay;
use fquarry_verify::known_answers::{blake3_wire_digest, haul};
use fquarry_verify::resource_replay as recount;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exchange::ExpectedParent;

/* ---------- Truck: what 23 CFR 658.17 lets it carry ---------- */

fn whole(q: &Value, key: &str) -> Result<Vec<u64>, Fail> {
    list(q, key)?
        .into_iter()
        .map(|(n, d)| {
            let n = u64::try_from(n).ok().filter(|_| d == 1);
            n.ok_or_else(|| bad(format!("{key} must be whole")))
        })
        .collect()
}
fn ratio(v: (i128, u128)) -> Result<haul::ExactRatio, Fail> {
    let den = i128::try_from(v.1).map_err(|_| bad("decimal out of range"))?;
    Ok(haul::ExactRatio::new(v.0, den)?)
}

/// The largest load the federal rule allows, found by asking the rule until one more pound is
/// refused; then what that load is in stone, water and trips.
pub fn truck(q: &Value) -> Out {
    let spacings = list(q, "spacings")?.into_iter().map(ratio).collect::<Result<Vec<_>, _>>()?;
    let (tare, share) = (whole(q, "tare")?, whole(q, "share")?);
    let n = tare.len();
    let total: u64 = share.iter().sum();
    let empty: u64 = tare.iter().sum();
    if n < 2 || spacings.len() + 1 != n || share.len() != n || total == 0 {
        return Err(bad("axles, spacings and shares must line up"));
    }
    let mut kinds = vec![haul::AxleKind::Fixed; n];
    kinds[0] = haul::AxleKind::Steer;
    let config = haul::TruckConfig {
        vehicle_id: "example".into(),
        body: "dump".into(),
        axle_layout_known: true,
        axle_spacings_ft: spacings.clone(),
        axle_kinds: kinds,
        gvwr_lb: haul::FEDERAL_GROSS_CAP_LB,
        gawr_lb: whole(q, "rating")?,
        tire_ratings_lb: vec![haul::FEDERAL_SINGLE_AXLE_CAP_LB; n],
        tire_widths_in: vec![haul::ExactRatio::from_int(44); n],
        tire_width_cap_lb_per_in: 650,
        tare_lb: empty,
        tare_axle_loads_lb: tare.clone(),
        volume_limit_cy: ratio(dec(q, "volume")?)?,
        access_rights: vec![],
    };
    let rule = haul::WeightRuleRevision {
        jurisdiction: "US-INTERSTATE-FEDERAL".into(),
        road_class: "Interstate".into(),
        scoped_segments: vec![],
        known: true,
        seasonal_posting: None,
        grandfather_rule: None,
        authority: "23 CFR 658.17".into(),
    };
    // Whole pounds on each axle; the last axle takes what the split leaves over.
    let loads = |payload: u64| -> Vec<u64> {
        let mut on: Vec<u64> = share.iter().map(|s| payload * s / total).collect();
        let placed: u64 = on.iter().sum();
        on[n - 1] += payload - placed;
        on.iter().zip(&tare).map(|(p, t)| p + t).collect()
    };
    let check = |payload: u64| {
        haul::evaluate_axle_and_bridge_limits(
            &config,
            &loads(payload),
            &rule,
            haul::CommodityClass::DivisibleBulkStone,
            "2026-12-22",
        )
    };
    let (mut lo, mut hi) = (0u64, haul::FEDERAL_GROSS_CAP_LB);
    if !check(lo)?.legal {
        return Err(refused(haul::FQUARRY_REF_432, haul::FQUARRY_REF_432_EXIT, "over the limit when empty"));
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if check(mid)?.legal {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let fill = haul::binding_payload(
        haul::Pounds(empty + lo),
        haul::Pounds(empty),
        config.volume_limit_cy,
        ratio(dec(q, "density")?)?,
        ratio(dec(q, "moisture")?)?,
    )?;
    let trips = haul::quantize_dry_demand_to_loads(ratio(dec(q, "need")?)?, &fill.binding_pair)?;
    // The page can also ask about a load of its own choosing.
    let carried = match q.get("payload") {
        Some(_) => u64::try_from(int(q, "payload")?).ok().filter(|p| *p <= 200_000).ok_or_else(|| bad("payload"))?,
        None => lo,
    };
    let now = check(carried)?;
    let on = loads(carried);
    let mut groups = Vec::new();
    for g in haul::enumerate_axle_groups(&spacings, &on)? {
        let mut limit = haul::bridge_table(g.axle_count, g.span_ft)?.as_u64();
        if g.axle_count == 2 && haul::is_close_single_pair(g.span_ft) {
            limit = limit.min(haul::FEDERAL_SINGLE_AXLE_CAP_LB);
        } else if g.axle_count == 2 && haul::is_tandem_spacing(g.span_ft) {
            limit = limit.min(haul::FEDERAL_TANDEM_CAP_LB);
        }
        if g.axle_count == 4 && haul::qualifies_consecutive_tandem_exception(&spacings, &on, g.first_axle)? {
            limit = limit.max(haul::TANDEM_EXCEPTION_GROSS_LB);
        }
        groups.push(json!({
            "from": g.first_axle,
            "to": g.last_axle,
            "load": g.load_lb,
            "limit": limit.min(haul::FEDERAL_GROSS_CAP_LB),
            "span": show(g.span_ft.num(), g.span_ft.den(), 1)?,
        }));
    }
    let s = |v: haul::ExactRatio| show(v.num(), v.den(), 2);
    Ok(json!({
        "gross": empty + lo,
        "payload": lo,
        "carried": carried,
        "axles": on,
        "legal": now.legal,
        "why": now.bottleneck,
        "rule": now.cited_rule,
        "next": check(hi)?.bottleneck,
        "groups": groups,
        "limited_by": fill.limiting_factor.as_str(),
        "wet": s(fill.binding_pair.wet_st)?,
        "dry": s(fill.binding_pair.dry_st)?,
        "water": s(fill.binding_pair.water_st)?,
        "loads": trips.total_loads_ceil,
    }))
}

/* ---------- Filing: can every printed figure be true at once? ---------- */

type Printed = (i128, u128);
type Band = acct::RationalInterval;

/// Everything that rounds to a printed figure.
fn rounds_to(v: Printed) -> Result<Band, Fail> {
    let half = acct::ExactRatio::new(1, v.1 * 2)?;
    let printed = acct::ExactRatio::new(v.0, v.1)?;
    Ok(acct::printed_value_interval(printed, half, v.1.ilog10(), acct::RoundingRule::HalfEven)?)
}
/// Every tonnage that would print this amount and this amount per ton.
fn implied(line: (Printed, Printed)) -> Result<Band, Fail> {
    Ok(acct::ratio_band_from_intervals(rounds_to(line.0)?, rounds_to(line.1)?)?)
}
/// Where the bands overlap, leaving one out if asked.
fn overlap(bands: &[Band], skip: Option<usize>) -> Result<Band, Fail> {
    let mut kept = bands.iter().enumerate().filter(|(i, _)| skip != Some(*i)).map(|(_, b)| *b);
    let first = kept.next().ok_or_else(|| bad("nothing to compare"))?;
    Ok(kept.fold(first, |a, b| a.intersect(b)))
}
pub fn filing(q: &Value) -> Out {
    let mut lines: Vec<(Printed, Printed)> = Vec::new();
    for l in q.get("lines").and_then(Value::as_array).ok_or_else(|| bad("missing lines"))? {
        lines.push((dec(l, "amount")?, dec(l, "rate")?));
    }
    let mut bands = vec![rounds_to(dec(q, "tons")?)?];
    for l in &lines {
        bands.push(implied(*l)?);
    }
    let all = overlap(&bands, None)?;
    let fits = !all.is_empty();
    // Which last digits each rate could have printed, with everything else as it stands.
    let mut near = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let mut row = Vec::new();
        for step in -3i128..=3 {
            let mut other = bands.clone();
            other[i + 1] = implied((line.0, (line.1.0 + step, line.1.1)))?;
            row.push(!overlap(&other, None)?.is_empty());
        }
        near.push(row);
    }
    // When nothing fits: the figures that, taken away, let the rest agree.
    let mut culprits = Vec::new();
    for i in 0..bands.len() {
        if !fits && !overlap(&bands, Some(i))?.is_empty() {
            culprits.push(i);
        }
    }
    let ends = |b: &Band| -> Out {
        Ok(json!([show(b.lower.num(), b.lower.den(), 6)?, show(b.upper.num(), b.upper.den(), 6)?]))
    };
    let (mut width, mut example) = (Value::Null, Value::Null);
    if fits {
        let w = all.upper.checked_sub(all.lower)?.checked_mul(acct::ExactRatio::from_int(1_000_000))?;
        width = json!(show(w.num(), w.den(), 0)?);
        // One tonnage inside the band, and what each line prints at that tonnage.
        let mid = all.lower.checked_add(all.upper)?.checked_div(acct::ExactRatio::from_int(2))?;
        let mut rates = Vec::new();
        for (amount, _) in &lines {
            let r = acct::ExactRatio::new(amount.0, amount.1)?.checked_div(mid)?;
            rates.push(show(r.num(), r.den(), 4)?);
        }
        example = json!({"tons": show(mid.num(), mid.den(), 4)?, "rates": rates});
    }
    Ok(json!({
        "fits": fits,
        "joint": if fits { ends(&all)? } else { Value::Null },
        "width_tons": width,
        "bands": bands.iter().map(ends).collect::<Result<Vec<_>, _>>()?,
        "near": near,
        "culprits": culprits,
        "example": example,
    }))
}

/* ---------- Road: published state prices, a road and the truck to it ---------- */

pub fn road(q: &Value) -> Out {
    let d = |v: (i128, u128)| disp::ExactRatio::new(v.0, v.1);
    let g = |k: &str| -> Result<disp::ExactRatio, Fail> { Ok(d(dec(q, k)?)?) };
    let money = |v: disp::ExactRatio, dp| show(v.num, v.den, dp);
    // 5,280 ft to a mile, 27 cubic feet to a cubic yard, 12 inches to a foot: 27 × 12 = 324.
    let area = g("miles")?.checked_mul(disp::ExactRatio::from_int(5280))?.checked_mul(g("width")?)?;
    let yards = area.checked_mul(g("inches")?)?.checked_div(disp::ExactRatio::from_int(324))?;
    let tons = yards.checked_mul(g("density")?)?;
    let (rate, load, speed, fixed) = (g("truck_rate")?, g("payload")?, g("speed")?, g("fixed_h")?);
    let trip = disp::haul_cycle_cost(g("haul")?, speed, fixed, rate, load)?;
    let parked = disp::haul_cycle_cost(disp::ExactRatio::from_int(0), speed, fixed, rate, load)?;
    // Tonnes in a short ton turn a published price per tonne into a price per short ton.
    let tonnes = TonUnit::Short
        .convert(fm::ExactRatio::from_integer(1), TonUnit::Metric)
        .map_err(|e| refused(e.code(), e.exit_code(), e.to_string()))?;
    let mut prices = Vec::new();
    for p in list(q, "per_tonne")? {
        let gate = d(p)?.checked_mul(d((tonnes.num(), tonnes.den()))?)?;
        let far = gate.checked_sub(parked.cost_per_st.amount)?.checked_div(trip.slope_per_mi)?;
        let stone = gate.checked_mul(tons)?;
        prices.push(json!({
            "gate": money(gate, 2)?,
            "stone": money(stone, 0)?,
            "delivered": money(stone.checked_add(trip.cost_per_st.amount.checked_mul(tons)?)?, 0)?,
            // Past this distance the truck costs more than what it carries.
            "reach": money(far, 1)?,
        }));
    }
    let loads = tons.checked_div(load)?;
    let part = i128::from(loads.num % loads.den as i128 != 0);
    Ok(json!({
        "tons": money(tons, 0)?,
        "loads": loads.num / loads.den as i128 + part,
        "haul": money(trip.cost_per_st.amount, 2)?,
        "mile": money(trip.slope_per_mi, 3)?,
        "states": prices,
    }))
}

/* ---------- Ledger: promise a ton once, count a ticket once, notice an edit ---------- */

const STONE: &str = "dry-stone";
const YARD: &str = "yard:example";
const BUDGET: DecodeBudget = DecodeBudget::standard();

fn text_err(e: impl std::fmt::Display) -> Fail {
    bad(e.to_string())
}
fn canonical(v: &Value) -> Result<Vec<u8>, Fail> {
    to_jcs_bytes(v, replay::REPLAY_BUDGET).map_err(|e| bad(e.message))
}
fn book_err(e: book::ReservationError) -> Fail {
    refused(e.code(), e.exit_code(), e.to_string())
}
fn effect_err(e: fquarry_ledger::effect::EffectError) -> Fail {
    refused(e.code(), e.exit_code(), e.to_string())
}
fn hex(raw: &[u8]) -> String {
    raw.iter().map(|b| format!("{b:02x}")).collect()
}

/// One line of the journal: a body, and the sealed frame that names the body's hash.
struct Record {
    frame: JournalFrame,
    body: Value,
}
impl Record {
    fn framed(&self) -> Result<Vec<u8>, Fail> {
        self.frame.encode(BUDGET).map_err(text_err)
    }
    fn seal(&mut self, previous: Option<WireDigest>) -> Result<WireDigest, Fail> {
        let body = canonical(&self.body)?;
        self.frame.body = blake3_wire_digest(&body);
        self.frame.body_bytes = ExactU128(body.len() as u128);
        self.frame.previous = previous.map_or(ExpectedParent::Genesis, ExpectedParent::Head);
        frame_digest(&self.framed()?).map_err(text_err)
    }
}
type Sent = (EffectIdentity, PosixNanos, book::ReservationOperation);

/// What one click on the page asks the ledger to do.
fn message(i: usize, e: &Value, sent: &[Sent]) -> Result<Sent, Fail> {
    let field = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("");
    let occurrence = OccurrenceId::new(&format!("click-{i}")).map_err(text_err)?;
    if field("kind") == "again" {
        // The same message twice: a fresh click that carries the first one's identity.
        let first = usize::try_from(int(e, "of")?).ok().and_then(|n| sent.get(n));
        let first = first.ok_or_else(|| bad("nothing to repeat"))?;
        return Ok((EffectIdentity { occurrence, ..first.0.clone() }, first.1, first.2.clone()));
    }
    let order = field("order");
    let key = |s: String| EffectTransitionKey::new(&s).map_err(text_err);
    let tons = u128::try_from(int(e, "tons")?).map_err(|_| bad("tons must not be negative"))?;
    let amounts = BTreeMap::from([(STONE.to_string(), ExactU128(tons))]);
    let promise = key(format!("promise-{order}"))?;
    let (transition, phase, predecessor, operation) = match field("kind") {
        "promise" => (promise, EffectPhase::Reserved, None, book::ReservationOperation::Reserve { amounts }),
        "load" => (
            key(format!("ticket-{order}-{i}"))?,
            EffectPhase::Fulfilled,
            Some(promise),
            book::ReservationOperation::Fulfil { amounts },
        ),
        other => return Err(bad(format!("unknown event {other}"))),
    };
    let effect = DomainEffectKey::new(&format!("order-{order}")).map_err(text_err)?;
    let identity = EffectIdentity { occurrence, effect, transition, phase, predecessor };
    Ok((identity, PosixNanos(i as i128 + 1), operation))
}

/// Plays the page's clicks through the ledger, then hands the bytes to the separate checker.
pub fn ledger(q: &Value) -> Out {
    let opening = u128::try_from(int(q, "opening")?).map_err(|_| bad("opening"))?;
    let context = JournalContext::new(
        YARD,
        SimRunId::new("run-1").map_err(text_err)?,
        SimWorldId::new("world-1").map_err(text_err)?,
        EvidenceCutId::new("cut-1").map_err(text_err)?,
    )
    .map_err(text_err)?;
    let scope = book::ReservationScope {
        asset: EntityId::new("quarry-1").map_err(text_err)?,
        support: SupportId::new("pile-1").map_err(text_err)?,
        interval: HalfOpenInterval::new(PosixNanos(0), PosixNanos(1_000_000)).map_err(text_err)?,
    };
    let unit = UnitId::new("dry-st").map_err(text_err)?;
    let pile = book::ResourceSpec::new(STONE, unit, "1", opening).map_err(book_err)?;
    let config = book::ReservationConfig::new(context.clone(), scope, vec![pile]).map_err(book_err)?;
    let mut state = book::ReservationState::new(&config, book::ReservationLimits::default());
    let mut index = EffectIndex::default();
    let (mut records, mut roster, mut log, mut sent) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut head: Option<WireDigest> = None;
    let events = q.get("events").and_then(Value::as_array).ok_or_else(|| bad("missing events"))?;
    for (i, e) in events.iter().enumerate() {
        let (identity, at, operation) = message(i, e, &sent)?;
        sent.push((identity.clone(), at, operation.clone()));
        let request = config.request(identity.clone(), at, operation, BUDGET).map_err(book_err)?;
        let (disposition, original, refusal) = match index.preflight(&request).map_err(effect_err)? {
            EffectPreflight::New => match state.apply_new(&request, BUDGET) {
                Ok(d) => (d, None, Value::Null),
                Err(e) if e.is_resource_unavailable() => {
                    (FrameDisposition::Refused, None, json!({"code": e.code(), "exit": e.exit_code()}))
                }
                Err(e) => return Err(book_err(e)),
            },
            EffectPreflight::ExactRetry(o) | EffectPreflight::TransitionRetry(o) => {
                (o.disposition, Some(o), Value::Null)
            }
        };
        let semantics = std::str::from_utf8(request.body()).map_err(text_err)?;
        let mut record = Record {
            frame: JournalFrame {
                schema: JOURNAL_FRAME_SCHEMA_V1.into(),
                cell: YARD.into(),
                world: context.world().clone(),
                cut: context.cut().clone(),
                epoch: ExactU128(1),
                sequence: ExactU128(i as u128),
                previous: ExpectedParent::Genesis,
                body: request.fingerprint().clone(),
                body_bytes: ExactU128(0),
                disposition,
                identity: Some(identity.clone()),
            },
            body: json!({"schema": "fquarry.journal-effect.v1", "semantics": semantics, "original": original}),
        };
        let seal = record.seal(head.take())?;
        match &original {
            Some(o) => index.record_alias(&request, o),
            None => {
                let kept = StoredDisposition { frame: seal.clone(), sequence: i as u64, disposition };
                index.record(&request, &kept)
            }
        }
        .map_err(effect_err)?;
        roster.push((identity, request.fingerprint().clone()));
        let b = state.balance(STONE).ok_or_else(|| bad("no balance"))?;
        log.push(json!({
            "outcome": match (&original, disposition) {
                (Some(_), _) => "same",
                (None, FrameDisposition::Refused) => "refused",
                _ => "booked",
            },
            "refusal": refusal,
            "seal": seal.as_str(),
            "free": b.free.to_string(),
            "reserved": b.reserved.to_string(),
            "physical": b.physical.to_string(),
        }));
        head = Some(seal);
        records.push(record);
    }
    let last = records.len().checked_sub(1).ok_or_else(|| bad("the book is empty"))?;

    // An edit by hand. Effort 1 changes one record's tons; 2 also seals that record again and
    // corrects the order list to match; 3 seals every later record again as well.
    let effort = if q.get("edit").is_some() { int(q, "effort")? } else { 0 };
    let target = if effort > 0 { usize::try_from(int(q, "edit")?).unwrap_or(0).min(last) } else { 0 };
    let mut seals: Vec<Value> = Vec::new();
    let mut bytes = Vec::new();
    let mut previous: Option<WireDigest> = None;
    for (i, r) in records.iter_mut().enumerate() {
        if effort > 0 && i == target {
            let told = r.body["semantics"].as_str().unwrap_or("{}");
            let mut told: Value = serde_json::from_str(told).map_err(text_err)?;
            let op = told["operation"].as_object_mut().and_then(|o| o.values_mut().next());
            let amounts = op.and_then(|o| o.get_mut("amounts")).ok_or_else(|| bad("no amounts"))?;
            amounts[STONE] = json!(int(q, "to")?.to_string());
            let told = String::from_utf8(canonical(&told)?).map_err(text_err)?;
            if effort > 1 {
                let forged = EffectRequest::new(roster[i].0.clone(), told.as_bytes(), BUDGET);
                roster[i].1 = forged.map_err(effect_err)?.fingerprint().clone();
            }
            r.body["semantics"] = json!(told);
        }
        let seal = if (effort > 1 && i == target) || (effort > 2 && i > target) {
            // A repeat quotes the seal of the click it repeats, so a careful forger fixes that too.
            let quoted = r.body["original"]["frame"].as_str().map(str::to_string);
            let of = log.iter().position(|l| quoted.is_some() && l["seal"].as_str() == quoted.as_deref());
            if let Some(of) = of.filter(|of| *of < i) {
                r.body["original"]["frame"] = seals[of].clone();
            }
            r.seal(previous.take())?
        } else {
            frame_digest(&r.framed()?).map_err(text_err)?
        };
        seals.push(json!(seal.as_str()));
        previous = Some(seal);
        bytes.push((r.framed()?, canonical(&r.body)?));
    }

    // The checker shares no ledger code. It gets the bytes, the order list and the last seal.
    let scope = json!({"cell": YARD, "world": {"Sim": ["run-1", "world-1"]}, "cut": "cut-1"});
    let binding = json!({
        "build": blake3_wire_digest(b"site"), "interpretation": config.digest(),
        "class": "Exact", "target": "wasm32-wasip1", "synthetic": true,
    });
    let end = |seal: &Option<WireDigest>| json!({"head": seal, "sequence": ExactU128(last as u128)});
    let bundle = json!({
        "schema": replay::REPLAY_BUNDLE_SCHEMA,
        "context": scope,
        "binding": binding,
        "terminal": end(&previous),
        "records": bytes.iter().map(|(f, b)| json!({"frame_hex": hex(f), "payload_hex": hex(b)})).collect::<Vec<_>>(),
    });
    let expected: replay::JournalReplayExpectation = serde_json::from_value(json!({
        "schema": replay::REPLAY_EXPECTATION_SCHEMA,
        "producer": "yard",
        "context": scope,
        "binding": binding,
        "terminal": end(&head),
        "roster": {
            "schema": replay::WITNESS_ROSTER_SCHEMA,
            "context": scope,
            "occurrences": roster.iter().map(|(i, f)| json!({"occurrence": i.occurrence, "fingerprint": f})).collect::<Vec<_>>(),
        },
        "requested_class": "Exact",
        "replay_target": "wasm32-wasip1",
        "chronology": null,
    }))
    .map_err(text_err)?;
    let trust: TrustRoot = serde_json::from_value(json!({
        "schema": "fquarry.trust_root.v1", "trust_root_id": "site", "verifier_principal": "checker",
        "external_provenance": null, "trusted_principals": [], "stages": [],
    }))
    .map_err(text_err)?;
    let pinned = config.configuration_bytes().map_err(book_err)?;
    let pinned = recount::decode_resource_configuration(&pinned).map_err(text_err)?;
    let raw = canonical(&bundle)?;
    let checker = match recount::verify_resource_replay(&raw, &expected, &trust, None, &pinned, config.digest()) {
        Ok(report) => {
            let b = report.balances().get(STONE).ok_or_else(|| bad("no recount"))?;
            json!({
                "ok": true,
                "free": b.free.value().to_string(),
                "reserved": b.reserved.value().to_string(),
                "physical": b.physical.value().to_string(),
            })
        }
        Err(e) => {
            let why = e.to_string();
            let why = why.split_once(": ").map_or(why.as_str(), |(_, w)| w);
            json!({"ok": false, "code": e.code(), "exit": e.exit_code(), "why": why})
        }
    };
    let size: usize = bytes.iter().map(|(f, b)| f.len() + b.len()).sum();
    Ok(json!({"log": log, "seals": seals, "checker": checker, "bytes": size}))
}

/* ---------- Forecast: sealed before the news, scored once it's out ---------- */

/// How many stones a forecast is drawn with. Each stands for the same chance.
const STONES: usize = 20;

fn tape_err(e: tape::ForecastRegistryError) -> Fail {
    refused(e.code(), e.exit_code(), e.message())
}

/// A committed forecast, held against its own seal and then scored for one outcome beside its baseline.
pub fn forecast(q: &Value) -> Out {
    let part = |key: &str| q.get(key).and_then(Value::as_str).ok_or_else(|| bad(format!("missing {key}")));
    let (given, rule) = (part("distribution")?.as_bytes(), part("baseline")?.as_bytes());
    let (sealed, _, seal) = tape::decode_commitment_strict(part("commitment")?.as_bytes()).map_err(tape_err)?;
    sealed.verify_pinned_streams(given, rule, part("inputs")?.as_bytes()).map_err(tape_err)?;
    let lane = sealed.lane.as_str();
    let read = |bytes, role| tape::decode_committed_discrete_distribution(bytes, role, lane).map_err(tape_err);
    let odds = read(given, tape::StreamRole::Distribution)?;
    let base = read(rule, tape::StreamRole::Baseline)?;
    let [point] = base.atoms.as_slice() else { return Err(bad("the baseline is not one value")) };

    // Stone k lies at the value where the chances, added up from the left, first reach (2k + 1) / 2n.
    let (mut stones, mut sum) = (Vec::with_capacity(STONES), fm::ExactRatio::from_integer(0));
    for atom in &odds.atoms {
        sum = sum.checked_add(atom.weight.into())?;
        while stones.len() < STONES
            && fm::ExactRatio::new(2 * stones.len() as i128 + 1, 2 * STONES as u128)? <= sum
        {
            stones.push(atom.value_scaled.0.to_string());
        }
    }
    let score = tape::score_crps_exact(&odds, &base, int(q, "outcome")?, lane).map_err(tape_err)?;
    let (mine, rules) = (score.forecast_loss_scaled, score.baseline_loss_scaled);
    Ok(json!({
        "seal": seal.to_string(),
        "stones": stones,
        "baseline": point.value_scaled.0.to_string(),
        "penalty": show(mine.num(), mine.den(), 0)?,
        "baseline_penalty": show(rules.num(), rules.den(), 0)?,
        "lead": score.improvement_scaled.num().signum(),
    }))
}
