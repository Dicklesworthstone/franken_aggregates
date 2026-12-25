//! BD-042.01: the pure-Rust fold of classified economic events, against the frozen KAT-AGG
//! answers of BD-021.01, by property, and by refusal.
//!
//! The answers are read from `fquarry-verify/fixtures/known_answers/gate-acct-01`; their
//! derivations use no code of this workspace. Two cases stay out. KAT-AGG-14 intersects
//! printed issuer figures and posts nothing. Of KAT-AGG-08 only the straight-line charge is
//! folded: its exact present value 5,000,000 × 50^20 / 53^20 has a numerator above `i128`.
//!
//! The fold reads classified legs. Which account, tax base or tonnage a case uses is input
//! here, never something this crate decided.

use std::path::Path;

use fquarry_core::contract::economic::{
    AccountCode, EconomicEvent, EconomicEventLeg, EconomicEventRef, EconomicLegAmount,
    EconomicLegKind, PolicyRef, PostingMode, PostingSide, SourceEventRef,
};
use fquarry_core::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, OccurrenceId, SimWorldId,
};
use fquarry_core::money::{
    AllocationLine, Currency, ExactMoney, ExactRatio, FaUnitRef, FreightAdjustment,
    FreightResponsibility, MixConvention, MoneyBasis, PriceBasis, PricePerimeter, QtyBasisId,
    RebateBasis, RoundingPolicy, TaxBasis, UnitRate, allocate_posting,
};
use fquarry_runtime::fa_bridge::fold::{
    AuditWorldProjection, BookCoordinate, CAPACITY_DERIVATION, CloseDisposition, FoldBookStatus,
    FoldError, FoldOutput, FrozenAuditSample, SeveranceStage as Stage, SeveranceTrigger,
    VerifiedCloseReceipt, fold_economic_events, fold_event_batches, project_world_for_audit,
    require_booked_in_fa, score_world_fold,
};
use fquarry_wire::WireDigest;
use fquarry_wire::exact::{ExactI128, ExactU128, PosixNanos};
use proptest::prelude::*;

use EconomicLegKind::{CarrierAp, CustomerFreight, Internal, Product, Taxes};
use PostingSide::{Credit, Debit};

/// One frozen KAT-AGG case. `int("inputs.slate.0.qty_st")` walks tables and arrays.
struct Case(toml::Value);

impl Case {
    fn load(number: u8) -> Self {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../fquarry-verify/fixtures/known_answers/gate-acct-01")
            .join(format!("kat-agg-{number:02}.toml"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        Self(toml::from_str(&text).unwrap())
    }

    fn at(&self, path: &str) -> &toml::Value {
        path.split('.').fold(&self.0, |value, key| {
            let index = key.parse::<usize>();
            index.map_or_else(|_| &value[key], |index| &value[index])
        })
    }

    fn int(&self, path: &str) -> i128 {
        self.at(path).as_str().expect(path).parse().expect(path)
    }

    /// A cents field as exact dollars.
    fn usd(&self, path: &str) -> ExactRatio {
        cents(self.int(path))
    }

    fn whole(&self, path: &str) -> ExactRatio {
        ExactRatio::from_integer(self.int(path))
    }

    fn ratio(&self, path: &str) -> ExactRatio {
        let part = |key: &str| self.at(path)[key].as_str().expect(path);
        ExactRatio::new(part("num").parse().unwrap(), part("den").parse().unwrap()).unwrap()
    }

    /// Each row: account, the sign of its normal side (+1 debit), and the fixture's answer.
    fn check(&self, out: &FoldOutput, rows: &[(&str, i128, &str)]) {
        for (account, sign, answer) in rows {
            assert_eq!(sign * balance(out, account), self.int(answer), "{answer}");
        }
    }
}

fn cents(value: i128) -> ExactRatio {
    ExactRatio::new(value, 100).unwrap()
}

fn add(left: ExactRatio, right: ExactRatio) -> ExactRatio {
    left.checked_add(right).unwrap()
}

fn sub(left: ExactRatio, right: ExactRatio) -> ExactRatio {
    left.checked_sub(right).unwrap()
}

fn mul(left: ExactRatio, right: ExactRatio) -> ExactRatio {
    left.checked_mul(right).unwrap()
}

fn div(left: ExactRatio, right: ExactRatio) -> ExactRatio {
    left.checked_div(right).unwrap()
}

fn basis(rounding: RoundingPolicy) -> MoneyBasis {
    let price = PriceBasis {
        freight: FreightResponsibility::Delivered,
        freight_adjustment: FreightAdjustment::FreightSeparated,
        perimeter: PricePerimeter::Reported,
        mix: MixConvention::Observed,
        rebates: RebateBasis::Net,
        tax: TaxBasis::Exclusive,
    };
    let unit = FaUnitRef::new("synthetic/USD", "v1").unwrap();
    let usd = Currency::new("USD").unwrap();
    MoneyBasis::new(unit, usd, 2, PosixNanos(0), "synthetic-period", price)
        .unwrap()
        .with_rounding_policy(rounding)
}

fn exact(usd: ExactRatio) -> EconomicLegAmount {
    EconomicLegAmount::Exact(ExactMoney::new(basis(RoundingPolicy::HalfEven), usd))
}

fn charge(
    rounding: RoundingPolicy,
    rate: ExactRatio,
    quantity: ExactRatio,
    unit: &str,
) -> EconomicLegAmount {
    let unit = QtyBasisId::new(unit).unwrap();
    EconomicLegAmount::UnitCharged {
        rate: UnitRate::new(rate, basis(rounding), unit.clone()),
        quantity,
        quantity_basis: unit,
    }
}

/// Dollars per short ton times short tons, rounded once by the fold.
fn per_st(rate: ExactRatio, quantity: ExactRatio) -> EconomicLegAmount {
    charge(RoundingPolicy::HalfEven, rate, quantity, "short-ton")
}

/// Dollars per dollar of a stated base, for tax and other shares.
fn share_of(rate: ExactRatio, base: ExactRatio) -> EconomicLegAmount {
    charge(RoundingPolicy::HalfEven, rate, base, "base-USD")
}

fn leg(
    side: PostingSide,
    kind: EconomicLegKind,
    account: &str,
    amount: &EconomicLegAmount,
) -> EconomicEventLeg {
    EconomicEventLeg {
        leg_id: format!("{account}/{kind:?}/{side:?}"),
        kind,
        side,
        account: AccountCode::new(account).unwrap(),
        amount: amount.clone(),
        freight_role: None,
        carrier: None,
        freight_leg_class: None,
        lot: None,
    }
}

fn event(id: &str, legs: Vec<EconomicEventLeg>) -> EconomicEvent {
    EconomicEvent {
        event_id: EconomicEventRef::new(id).unwrap(),
        effect_key: DomainEffectKey::new(&format!("effect-{id}")).unwrap(),
        transition_key: EffectTransitionKey::new(&format!("transition-{id}")).unwrap(),
        occurrence: OccurrenceId::new(&format!("occurrence-{id}")).unwrap(),
        entity: EntityId::new("synthetic-company").unwrap(),
        source: SourceEventRef::new(&format!("source-{id}")).unwrap(),
        custody: None,
        effective: PosixNanos(0),
        recorded_cut: cut(),
        policy: PolicyRef::new("synthetic-policy").unwrap(),
        supersedes: None,
        posting_mode: PostingMode::Standard,
        control_transfer_point: None,
        transfer_title_cutoff: None,
        legs,
    }
}

/// One event that debits and credits the same exact amount, named after the debit account.
fn book(
    kind: EconomicLegKind,
    debit: &str,
    credit: &str,
    amount: &EconomicLegAmount,
) -> EconomicEvent {
    event(
        &format!("{debit}-from-{credit}"),
        pair(kind, debit, credit, amount),
    )
}

fn pair(
    kind: EconomicLegKind,
    debit: &str,
    credit: &str,
    amount: &EconomicLegAmount,
) -> Vec<EconomicEventLeg> {
    vec![
        leg(Debit, kind, debit, amount),
        leg(Credit, kind, credit, amount),
    ]
}

fn cut() -> EvidenceCutId {
    EvidenceCutId::new("synthetic-cut").unwrap()
}

fn coordinate() -> BookCoordinate {
    let entity = EntityId::new("synthetic-company").unwrap();
    BookCoordinate::new(entity, "Management", "synthetic-period").unwrap()
}

fn policy_digest() -> WireDigest {
    WireDigest::parse_hex(&"11".repeat(32)).unwrap()
}

fn try_fold(events: &[EconomicEvent]) -> Result<FoldOutput, FoldError> {
    fold_economic_events(&coordinate(), &cut(), &policy_digest(), events)
}

/// Folds events whose debits equal their credits to the cent.
fn fold(events: &[EconomicEvent]) -> FoldOutput {
    let out = try_fold(events).unwrap();
    assert!(out.gross_fold.balanced, "{:?}", out.gross_fold.net_cents);
    assert_eq!(out.gross_fold.net_cents, ExactI128(0));
    out
}

/// Debits less credits posted to one account, in cents.
fn balance(out: &FoldOutput, account: &str) -> i128 {
    let legs = out.gross_fold.folded_legs.iter();
    legs.filter(|leg| leg.account.as_str() == account)
        .map(|leg| match leg.side {
            Debit => leg.money.minor_units(),
            Credit => -leg.money.minor_units(),
        })
        .sum()
}

fn refusal(result: Result<impl std::fmt::Debug, FoldError>) -> (&'static str, u8) {
    let error = result.unwrap_err();
    (error.code(), error.exit_code())
}

/// KAT-AGG-01's principal sale: product and delivery billed to the customer, haul bought in.
fn principal_sale(id: &str, case: &Case) -> EconomicEvent {
    let amount = |rate: &str| per_st(case.usd(rate), case.whole("inputs.qty_st"));
    let product = amount("inputs.fob_price_cents_per_st");
    let delivery = amount("inputs.billed_delivery_cents_per_st");
    let haul = amount("inputs.carrier_cost_cents_per_st");
    let mut legs = pair(Product, "1100", "4010", &product);
    legs.extend(pair(CustomerFreight, "1100", "4020", &delivery));
    legs.extend(pair(CarrierAp, "5020", "2020", &haul));
    event(id, legs)
}

#[test]
fn kat_agg_01_keeps_product_freight_and_carrier_apart() {
    let case = Case::load(1);
    let principal = fold(&[principal_sale("sale", &case)]);
    case.check(
        &principal,
        &[
            ("1100", 1, "expected.principal_revenue_cents"),
            ("4010", -1, "expected.principal_product_rev_4010_cents"),
            ("4020", -1, "expected.principal_freight_rev_4020_cents"),
            ("5020", 1, "expected.principal_carrier_cost_5020_cents"),
        ],
    );
    // Each family stands alone: the haul bought in never nets against the delivery billed.
    for kind in EconomicLegKind::ALL {
        let amount = match kind {
            Product => case.int("expected.principal_product_rev_4010_cents"),
            CustomerFreight => case.int("expected.principal_freight_rev_4020_cents"),
            CarrierAp => case.int("expected.principal_carrier_cost_5020_cents"),
            _ => 0,
        };
        let family = principal.gross_fold.family(kind);
        assert_eq!(family.debit_cents, ExactI128(amount), "{kind:?}");
        assert_eq!(family.credit_cents, ExactI128(amount), "{kind:?}");
        assert_eq!(family.book_status, FoldBookStatus::NotBookedInFA);
    }

    // The agent presentation of the same sale books only the spread on the haul.
    let qty = case.whole("inputs.qty_st");
    let price = case.usd("inputs.fob_price_cents_per_st");
    let billed = case.usd("inputs.billed_delivery_cents_per_st");
    let haul = case.usd("inputs.carrier_cost_cents_per_st");
    let spread = per_st(sub(billed, haul), qty);
    let mut legs = pair(Product, "1100", "4010", &per_st(price, qty));
    legs.push(leg(Debit, CustomerFreight, "1100", &per_st(billed, qty)));
    legs.push(leg(Credit, CustomerFreight, "4025", &spread));
    legs.push(leg(Credit, CarrierAp, "2020", &per_st(haul, qty)));
    let agent = fold(&[event("sale", legs)]);
    case.check(
        &agent,
        &[("4025", -1, "expected.agent_freight_spread_4025_cents")],
    );
    let earned = |out: &FoldOutput, accounts: &[&str]| -> i128 {
        -accounts
            .iter()
            .map(|account| balance(out, account))
            .sum::<i128>()
    };
    let net = earned(&agent, &["4010", "4025"]);
    assert_eq!(net, case.int("expected.agent_net_revenue_cents"));
    let contribution = earned(&principal, &["4010", "4020", "5020"]);
    assert_eq!(
        contribution,
        case.int("expected.contribution_after_freight_cents")
    );

    for (rate, base, tax) in [
        (
            "inputs.tx_rate",
            "expected.tx_base_cents",
            "expected.tx_tax_cents",
        ),
        (
            "inputs.ca_rate",
            "expected.ca_base_cents",
            "expected.ca_tax_cents",
        ),
        (
            "inputs.ca_rate",
            "expected.ca_floor_base_cents",
            "expected.ca_floor_tax_cents",
        ),
    ] {
        let due = share_of(case.ratio(rate), case.usd(base));
        case.check(
            &fold(&[book(Taxes, "1100", "2200", &due)]),
            &[("2200", -1, tax)],
        );
    }
}

/// The tie of KAT-AGG-01: exactly $20.625 posts one cent apart under the two registered
/// policies, and cents plus residual give the exact amount back under each.
#[test]
fn kat_agg_01_tie_rounds_by_the_registered_policy() {
    let case = Case::load(1);
    let tie = case.ratio("inputs.tx_tie_exact_usd");
    for (policy, answer) in [
        (RoundingPolicy::TexasHalfUp, "expected.tx_tie_cents"),
        (
            RoundingPolicy::HalfEven,
            "negative_controls.1.mutated_cents",
        ),
    ] {
        let amount = EconomicLegAmount::Exact(ExactMoney::new(basis(policy), tie));
        let out = fold(&[book(Taxes, "1100", "2200", &amount)]);
        case.check(&out, &[("1100", 1, answer), ("2200", -1, answer)]);
        for leg in &out.gross_fold.folded_legs {
            assert_eq!(leg.money.basis().rounding_policy(), policy);
            assert_eq!(add(case.usd(answer), leg.residual_major), tie, "{policy:?}");
        }
    }
}

/// The slate of KAT-AGG-02 in fixture order, each with its inventory account.
const LOTS: [&str; 5] = [
    "1360-57",
    "1360-8",
    "1360-base",
    "1360-screenings",
    "1360-waste",
];

/// Relieves the joint pool into lots in proportion to `weights`, to whole cents by largest
/// remainder, with further `legs` for costs assigned before the split.
fn joint_cost(
    pool: ExactRatio,
    split: ExactRatio,
    weights: &[ExactRatio],
    mut legs: Vec<EconomicEventLeg>,
) -> EconomicEvent {
    let zero = ExactRatio::from_integer(0);
    let total = weights.iter().fold(zero, |sum, weight| add(sum, *weight));
    let lines: Vec<AllocationLine> = LOTS
        .iter()
        .zip(weights)
        .map(|(lot, weight)| AllocationLine {
            key: (*lot).to_owned(),
            amount: ExactMoney::new(
                basis(RoundingPolicy::HalfEven),
                div(mul(split, *weight), total),
            ),
        })
        .collect();
    for entry in allocate_posting(&lines).unwrap().entries {
        let share = exact(cents(entry.posting.money.minor_units()));
        legs.push(leg(Debit, Internal, &entry.key, &share));
    }
    legs.push(leg(Credit, Internal, "1350", &exact(pool)));
    event("joint-cost", legs)
}

#[test]
fn kat_agg_02_joint_cost_reaches_every_lot_to_the_cent() {
    let case = Case::load(2);
    let pool = case.usd("inputs.joint_pool_cents");
    let slate = |lot: usize, field: &str| format!("inputs.slate.{lot}.{field}");
    let tons = |lot: usize| case.whole(&slate(lot, "qty_st"));
    let price = |lot: usize| case.usd(&slate(lot, "price_cents_per_st"));
    let sales: Vec<ExactRatio> = (0..5).map(|lot| mul(tons(lot), price(lot))).collect();
    let mut salable: Vec<ExactRatio> = (0..4).map(tons).collect();
    assert_eq!(case.at(&slate(4, "is_waste")).as_bool(), Some(true));
    salable.push(ExactRatio::from_integer(0));
    let lots = |out: &FoldOutput, count: usize, answers: &str| {
        for (index, lot) in LOTS.iter().take(count).enumerate() {
            case.check(out, &[(*lot, 1, &format!("expected.{answers}.{index}"))]);
        }
    };

    lots(
        &fold(&[joint_cost(pool, pool, &sales, vec![])]),
        5,
        "rsv_cents",
    );

    // The physical method overstates screenings, so a second event writes them down to NRV.
    let by_mass = joint_cost(pool, pool, &salable, vec![]);
    let first = fold(std::slice::from_ref(&by_mass));
    lots(&first, 5, "physical_cents");
    let loadout = case.usd("inputs.screenings_loadout_cents_per_st");
    let nrv = mul(tons(3), sub(price(3), loadout));
    let loss = exact(sub(cents(balance(&first, LOTS[3])), nrv));
    case.check(
        &fold(&[by_mass, book(Internal, "5060", LOTS[3], &loss)]),
        &[
            ("5060", 1, "expected.physical_screenings_writedown_cents"),
            (LOTS[3], 1, "expected.screenings_nrv_cents"),
        ],
    );

    // By-product method: screenings take their NRV first, the main products share the rest.
    let screenings = vec![leg(Debit, Internal, LOTS[3], &exact(nrv))];
    let by_product = fold(&[joint_cost(pool, sub(pool, nrv), &sales[..3], screenings)]);
    lots(&by_product, 3, "byproduct_main_cents");
    case.check(
        &by_product,
        &[(LOTS[3], 1, "expected.byproduct_screenings_nrv_cents")],
    );
}

/// Rounding each lot of KAT-AGG-02 on its own loses a cent of the pool. The fold reports the
/// gap and its exact residual; it never plugs it.
#[test]
fn a_rounding_gap_stays_visible_instead_of_being_plugged() {
    let case = Case::load(2);
    let rate = case.ratio("expected.physical_unit_cost");
    let pool = exact(case.usd("inputs.joint_pool_cents"));
    let mut legs = vec![leg(Credit, Internal, "1350", &pool)];
    for (index, lot) in LOTS.iter().take(4).enumerate() {
        let tons = case.whole(&format!("inputs.slate.{index}.qty_st"));
        legs.push(leg(Debit, Internal, lot, &per_st(rate, tons)));
    }
    let gross = try_fold(&[event("unallocated", legs)]).unwrap().gross_fold;
    assert!(!gross.balanced);
    assert_eq!(gross.net_cents, ExactI128(-1));
    assert_eq!(gross.family(Internal).residual_major_sum, cents(1));
}

/// Exact residuals add up over the least common denominator. Ten prime denominators near
/// 10^4 multiply to about 10^40, above `u128`: each amount folds alone, all ten refuse.
#[test]
fn residuals_beyond_the_exact_ratio_refuse_instead_of_rounding() {
    let primes = [
        10_007, 10_009, 10_037, 10_039, 10_061, 10_067, 10_069, 10_079, 10_091, 10_093,
    ];
    let events = primes.map(|prime| {
        let amount = exact(ExactRatio::new(1, prime).unwrap());
        event(
            &format!("one-in-{prime}"),
            pair(Internal, "1350", "2010", &amount),
        )
    });
    for event in &events {
        fold(std::slice::from_ref(event));
    }
    assert_eq!(refusal(try_fold(&events)), ("FQUARRY-REF-104", 3));
}

#[test]
fn kat_agg_03_idle_capacity_is_expensed_beside_absorption() {
    let case = Case::load(3);
    let overhead = case.usd("inputs.fixed_overhead_cents");
    let rate = div(overhead, case.whole("inputs.normal_capacity_st"));
    assert_eq!(rate, case.ratio("expected.exact_rate_usd_per_st"));
    let tons = case.whole("inputs.actual_low_st");
    let idle = exact(sub(overhead, mul(rate, tons)));
    let legs = vec![
        leg(Debit, Internal, "1350", &per_st(rate, tons)),
        leg(Debit, Internal, "5050", &idle),
        leg(Credit, Internal, "1510", &exact(overhead)),
    ];
    case.check(
        &fold(&[event("absorption", legs)]),
        &[
            ("1350", 1, "expected.low_absorbed_cents"),
            ("5050", 1, "expected.low_abnormal_idle_5050_cents"),
        ],
    );
}

#[test]
fn kat_agg_04_and_05_correction_and_stripping_post_at_exact_rates() {
    let case = Case::load(4);
    let lost = case.whole("inputs.supported_correction_qty_st");
    let rate = case.ratio("inputs.exact_rate_usd_per_st");
    let amount = per_st(rate, lost.checked_neg().unwrap());
    case.check(
        &fold(&[book(Internal, "5030", LOTS[0], &amount)]),
        &[(LOTS[0], 1, "expected.supported_correction_cents")],
    );

    let case = Case::load(5);
    let production = per_st(
        case.ratio("expected.production_rate_usd_per_st"),
        case.whole("inputs.production_tons_st"),
    );
    let development = per_st(
        case.ratio("expected.development_rate_usd_per_st"),
        case.whole("inputs.development_uncovered_st"),
    );
    case.check(
        &fold(&[
            book(Internal, "1350", "2010", &production),
            book(Internal, "1540", "2010", &development),
        ]),
        &[
            ("1350", 1, "inputs.production_overburden_cents"),
            ("1540", 1, "inputs.development_stripping_cents"),
        ],
    );
}

#[test]
fn kat_agg_06_depletion_changes_rate_prospectively() {
    let case = Case::load(6);
    let property = case.usd("inputs.initial_basis_cents");
    let reserves = case.whole("inputs.initial_reserves_st");
    let sold = case.whole("inputs.h1_sold_st");
    let h1_rate = div(property, reserves);
    let h1 = event("h1", pair(Internal, "5070", "1530", &per_st(h1_rate, sold)));
    let half = fold(std::slice::from_ref(&h1));
    case.check(&half, &[("5070", 1, "expected.h1_depletion_cents")]);

    let revision = case.whole("inputs.jul1_revision_delta_st");
    let remaining = add(sub(reserves, sold), revision);
    let h2_rate = div(add(property, cents(balance(&half, "1530"))), remaining);
    assert_eq!(h2_rate, case.ratio("expected.h2_rate_usd_per_st"));
    let h2 = per_st(h2_rate, case.whole("inputs.h2_sold_st"));
    let held = per_st(h1_rate, case.whole("inputs.inventory_build_st"));
    case.check(
        &fold(&[
            h1,
            event("h2", pair(Internal, "5070", "1530", &h2)),
            book(Internal, LOTS[0], "1530", &held),
        ]),
        &[
            ("5070", 1, "expected.full_year_depletion_cents"),
            (
                LOTS[0],
                1,
                "expected.units_produced_inventory_depletion_cents",
            ),
        ],
    );
}

#[test]
fn kat_agg_07_property_income_and_cost_depletion() {
    let case = Case::load(7);
    let amount = |rate: &str, tons: &str| per_st(case.usd(rate), case.whole(tons));
    let fob = amount("inputs.fob_price_cents", "inputs.fob_tons_st");
    let delivered = amount("inputs.delivered_price_cents", "inputs.delivered_tons_st");
    let haul = amount(
        "inputs.purchased_freight_cents_per_st",
        "inputs.delivered_tons_st",
    );
    let royalties = exact(case.usd("inputs.royalties_cents"));
    let unit_cost = div(
        case.usd("inputs.cost_basis_cents"),
        case.whole("inputs.total_reserves_st"),
    );
    let depletion = per_st(unit_cost, case.whole("inputs.tons_sold_st"));
    let out = fold(&[
        event("fob", pair(Product, "1100", "4010", &fob)),
        event("delivered", pair(Product, "1100", "4010", &delivered)),
        book(CarrierAp, "5020", "2020", &haul),
        book(Internal, "5040", "2030", &royalties),
        book(Internal, "5070", "1530", &depletion),
    ]);
    case.check(
        &out,
        &[
            ("4010", -1, "expected.gross_sales_cents"),
            ("5020", 1, "expected.purchased_transport_cents"),
            ("5070", 1, "expected.cost_depletion_cents"),
        ],
    );
    let income: i128 = ["4010", "5020", "5040"]
        .map(|account| balance(&out, account))
        .iter()
        .sum();
    assert_eq!(
        -income,
        case.int("expected.gross_income_from_property_cents")
    );

    // 26 CFR 1.613-4(d)(4): 420,000 × 95,439 / 301,000.
    let share = div(
        case.whole("inputs.cfr_mining_costs"),
        case.whole("inputs.cfr_total_costs"),
    );
    let mined = share_of(share, case.whole("inputs.cfr_gross_dollars"));
    case.check(
        &fold(&[book(Internal, "9010", "9020", &mined)]),
        &[("9010", 1, "expected.cfr_example_cents")],
    );
}

/// Twenty flat charges strand three cents of the asset; charging the change in the rounded
/// cumulative amount does not. The exact residuals of the flat charges name those cents.
#[test]
fn kat_agg_08_straight_line_charges_exhaust_the_asset() {
    let case = Case::load(8);
    let asset = case.int("expected.initial_pv_cents");
    let years = i128::from(case.at("inputs.years").as_integer().unwrap());
    let part = |year: i128| div(cents(asset * year), ExactRatio::from_integer(years));
    let charges = |amount: &dyn Fn(i128) -> EconomicLegAmount| {
        let mut events = vec![book(Internal, "1550", "2310", &exact(cents(asset)))];
        events.extend((1..=years).map(|year| {
            let legs = pair(Internal, "5080", "1550", &amount(year));
            event(&format!("charge-{year:02}"), legs)
        }));
        fold(&events)
    };

    let rounded = |year: i128| exact(part(year)).post().unwrap().money.minor_units();
    let cumulative = charges(&|year| exact(cents(rounded(year) - rounded(year - 1))));
    case.check(
        &cumulative,
        &[
            ("5080", 1, "expected.cumulative_total_asset_charges_cents"),
            ("1550", 1, "expected.year20_net_asset_cents"),
        ],
    );

    let flat = charges(&|_| exact(part(1)));
    case.check(
        &flat,
        &[
            ("5080", 1, "negative_controls.1.flat_total_cents"),
            ("1550", 1, "negative_controls.1.stranded_cents"),
        ],
    );
    let charged = flat.gross_fold.folded_legs.iter();
    let residual = charged
        .filter(|leg| leg.account.as_str() == "5080")
        .fold(ExactRatio::from_integer(0), |sum, leg| {
            add(sum, leg.residual_major)
        });
    assert_eq!(residual, case.usd("negative_controls.1.stranded_cents"));
}

#[test]
fn kat_agg_09_minimum_royalty_is_advanced_then_recouped() {
    let case = Case::load(9);
    let rate = case.usd("inputs.rate_cents_per_st");
    let minimum = case.usd("inputs.annual_minimum_cents");
    let (year1, year2) = (
        case.whole("inputs.year1_tons_st"),
        case.whole("inputs.year2_tons_st"),
    );
    let advance = exact(sub(minimum, mul(rate, year1)));
    let legs = vec![
        leg(Debit, Internal, "5040", &per_st(rate, year1)),
        leg(Debit, Internal, "1710", &advance),
        leg(Credit, Internal, "1010", &exact(minimum)),
    ];
    let first = event("year-1", legs);
    let out = fold(std::slice::from_ref(&first));
    case.check(
        &out,
        &[
            ("5040", 1, "expected.year1_earned_cents"),
            ("1010", -1, "expected.year1_cash_cents"),
            ("1710", 1, "expected.year1_advance_1710_cents"),
        ],
    );

    let recouped = cents(balance(&out, "1710"));
    let legs = vec![
        leg(Debit, Internal, "5040", &per_st(rate, year2)),
        leg(Credit, Internal, "1710", &exact(recouped)),
        leg(
            Credit,
            Internal,
            "1010",
            &exact(sub(mul(rate, year2), recouped)),
        ),
    ];
    let second = event("year-2", legs);
    case.check(
        &fold(std::slice::from_ref(&second)),
        &[
            ("5040", 1, "expected.year2_expense_cents"),
            ("1710", -1, "expected.year2_recoup_cents"),
            ("1010", -1, "expected.year2_cash_cents"),
        ],
    );
    assert_eq!(
        balance(&fold(&[first, second]), "1710"),
        0,
        "the advance is used up"
    );
}

#[test]
fn kat_agg_10_a_missed_rebate_threshold_reverses_the_provision() {
    let case = Case::load(10);
    let price = case.usd("inputs.list_price_cents_per_st");
    let rebate = mul(price, case.ratio("inputs.rebate_rate"));
    let q1 = case.whole("inputs.q1_tons_st");
    let later = sub(case.whole("inputs.q3_cumulative_tons_st"), q1);
    let provision =
        |id: &str, tons| event(id, pair(Product, "4030", "2110", &per_st(rebate, tons)));
    let quarter = fold(&[
        book(Product, "1100", "4010", &per_st(price, q1)),
        provision("q1-rebate", q1),
    ]);
    case.check(
        &quarter,
        &[
            ("1100", 1, "expected.q1_gross_cents"),
            ("2110", -1, "expected.q1_rebate_liability_cents"),
        ],
    );
    let revenue = -(balance(&quarter, "4010") + balance(&quarter, "4030"));
    assert_eq!(revenue, case.int("expected.q1_revenue_cents"));

    let mut events = vec![provision("q1-rebate", q1), provision("q3-rebate", later)];
    let provided = fold(&events);
    case.check(
        &provided,
        &[("2110", 1, "expected.q3_cumulative_reversal_cents")],
    );
    let released = exact(cents(-balance(&provided, "2110")));
    let mut undo = book(Product, "2110", "4030", &released);
    undo.posting_mode = PostingMode::Reversal;
    events.push(undo);
    let reversed = fold(&events);
    assert_eq!(balance(&reversed, "2110"), 0);
    assert_eq!(balance(&reversed, "4030"), 0);
}

#[test]
fn kat_agg_11_the_transfer_price_leaves_consolidation_unchanged() {
    let case = Case::load(11);
    let moved = case.whole("inputs.transferred_tons_st");
    let used = case.whole("inputs.consumed_tons_st");
    let kept = case.whole("inputs.remaining_bin_tons_st");
    let cost = case.usd("inputs.original_cost_cents_per_st");
    for (index, unrealized) in [
        "expected.price10_elim_unrealized_1360_cents",
        "expected.base_elim_unrealized_1360_cents",
        "expected.price30_elim_unrealized_1360_cents",
    ]
    .into_iter()
    .enumerate()
    {
        let price = case.usd(&format!("inputs.mutation_prices_cents_per_st.{index}"));
        let gain = sub(price, cost);
        // A leg amount is never negative; a loss swaps the two accounts.
        let profit = if gain < ExactRatio::from_integer(0) {
            let loss = per_st(gain.checked_neg().unwrap(), kept);
            book(Internal, "1360-rmx", "5010-elim", &loss)
        } else {
            book(Internal, "5010-elim", "1360-rmx", &per_st(gain, kept))
        };
        let segments = [
            book(Internal, "1360-rmx", "4015", &per_st(price, moved)),
            book(Internal, "5010-agg", "1360-agg", &per_st(cost, moved)),
            book(Internal, "5010-rmx", "1360-rmx", &per_st(price, used)),
            book(Internal, "4015", "5010-elim", &per_st(price, moved)),
        ];
        let before = balance(&fold(&segments), "1360-rmx");
        let out = fold(&[&segments[..], &[profit]].concat());
        case.check(
            &out,
            &[("1360-rmx", 1, "expected.consolidated_bin_inventory_cents")],
        );
        assert_eq!(before - balance(&out, "1360-rmx"), case.int(unrealized));
        assert_eq!(
            balance(&out, "4015"),
            0,
            "no revenue is left from the transfer"
        );
        let consumed: i128 = ["5010-agg", "5010-rmx", "5010-elim"]
            .map(|account| balance(&out, account))
            .iter()
            .sum();
        assert_eq!(
            consumed,
            case.int("expected.consolidated_consumed_cost_cents")
        );
    }
}

#[test]
fn kat_agg_12_slow_screenings_are_reserved() {
    let case = Case::load(12);
    let two_years = add(
        case.whole("inputs.prior_year1_sales_st"),
        case.whole("inputs.prior_year2_sales_st"),
    );
    let allowed = div(two_years, ExactRatio::from_integer(2));
    let excess = sub(case.whole("inputs.screenings_on_hand_st"), allowed);
    let rate = mul(
        case.usd("inputs.unit_cost_cents_per_st"),
        case.ratio("inputs.policy_reserve_rate"),
    );
    case.check(
        &fold(&[book(Internal, "5060", "1390", &per_st(rate, excess))]),
        &[("1390", -1, "expected.allowance_cents")],
    );
}

/// The purchase entry balances with the fixture's goodwill, and only with it.
#[test]
fn kat_agg_13_goodwill_closes_the_purchase_entry() {
    let case = Case::load(13);
    let rate = case.ratio("inputs.tax_rate");
    let assets = ["reserves", "plant", "working_capital", "intangibles"];
    let fair = |name: &str| case.usd(&format!("inputs.fv_{name}_cents"));
    let aro = fair("aro").checked_neg().unwrap();
    let excess = assets
        .iter()
        .fold(ExactRatio::from_integer(0), |sum, name| {
            let carried = case.usd(&format!("inputs.tb_{name}_cents"));
            add(sum, sub(fair(name), carried))
        });
    let purchase = |goodwill: &str, admit_dta: bool| {
        let paid = exact(case.usd("inputs.consideration_cents"));
        let mut legs = vec![
            leg(Debit, Internal, "goodwill", &exact(case.usd(goodwill))),
            leg(Credit, Internal, "aro", &exact(aro)),
            leg(Credit, Taxes, "dtl", &share_of(rate, excess)),
            leg(Credit, Internal, "consideration", &paid),
        ];
        legs.extend(
            assets
                .iter()
                .map(|name| leg(Debit, Internal, name, &exact(fair(name)))),
        );
        if admit_dta {
            legs.push(leg(Debit, Taxes, "dta", &share_of(rate, aro)));
        }
        event("purchase", legs)
    };
    let admitted = fold(&[purchase("expected.goodwill_cents", true)]);
    case.check(
        &admitted,
        &[
            ("dtl", -1, "expected.gross_dtl_cents"),
            ("dta", 1, "expected.aro_dta_cents"),
        ],
    );
    let net_dtl = -admitted.gross_fold.family(Taxes).net_cents.0;
    assert_eq!(net_dtl, case.int("expected.net_dtl_cents"));
    fold(&[purchase("expected.no_aro_dta_goodwill_cents", false)]);
    let mixed = try_fold(&[purchase("expected.goodwill_cents", false)]).unwrap();
    assert!(!mixed.gross_fold.balanced);
}

/// The tax of one lot falls on the first stage that its statute names, and only once.
#[test]
fn kat_agg_15_severance_is_charged_at_the_first_named_stage() {
    let case = Case::load(15);
    let tax = |rate, tons: &str, unit: &str| {
        let due = charge(RoundingPolicy::HalfEven, rate, case.whole(tons), unit);
        fold(&[book(Taxes, "5090", "2210", &due)])
    };
    let rate = case.usd("inputs.mn_rate_cents_per_st");
    for (trigger, stages) in [
        (
            SeveranceTrigger::FirstOfTransportOrSale,
            [
                (Stage::Extraction, "ordinary_extraction_tax_cents"),
                (
                    Stage::TransportFromSite,
                    "ordinary_first_removal_or_sale_tax_cents",
                ),
                (Stage::Sale, "replay_additional_tax_cents"),
            ],
        ),
        (
            SeveranceTrigger::FirstOfStockpileSaleRemovalOrUse,
            [
                (
                    Stage::PrivateMoveToStockpile,
                    "stockpile_private_storage_tax_cents",
                ),
                (Stage::UseFromStockpile, "stockpile_first_use_tax_cents"),
                (Stage::Sale, "replay_additional_tax_cents"),
            ],
        ),
    ] {
        let mut paid = false;
        for (stage, answer) in stages {
            let due = !paid && trigger.fires_on(stage);
            paid |= due;
            let posted = if due {
                balance(&tax(rate, "inputs.lot_tons_st", "short-ton"), "5090")
            } else {
                0
            };
            let answer = format!("expected.{answer}");
            assert_eq!(posted, case.int(&answer), "{trigger:?} {stage:?}");
        }
        assert!(paid, "{trigger:?}");
    }

    let yards = case.ratio("inputs.mn_rate_usd_per_yd3");
    let ohio = case.usd("inputs.oh_rate_cents_per_st");
    for (rate, tons, unit, answer) in [
        (
            rate,
            "inputs.mn_qty_st",
            "short-ton",
            "expected.mn_st_tax_cents",
        ),
        (
            yards,
            "inputs.mn_qty_yd3",
            "cubic-yard",
            "expected.mn_yd3_tax_cents",
        ),
        (
            ohio,
            "inputs.oh_qty_st",
            "short-ton",
            "expected.oh_st_tax_cents",
        ),
    ] {
        case.check(&tax(rate, tons, unit), &[("5090", 1, answer)]);
    }
}

/// §39.7: 4,096 worlds × 2 book-months × 68 posts at 118 ms, against 43,200 CPU-s.
#[test]
fn the_planning_derivation_is_recorded() {
    let plan = CAPACITY_DERIVATION;
    assert_eq!(plan.total_posts, 557_056);
    assert_eq!(plan.total_worker_seconds_millis, 65_732_608);
    assert_eq!(plan.total_worker_seconds_rounded, 65_733);
    assert_eq!(plan.study_budget_cpu_seconds, 43_200);
    assert!(!plan.is_pinned_worker_throughput_claim);
}

fn sales(posts: u64) -> Vec<EconomicEvent> {
    let case = Case::load(1);
    let sale = |post| principal_sale(&format!("sale-{post:03}"), &case);
    (0..posts).map(sale).collect()
}

/// One of KAT-AGG-01's sales debits 25,500 + 7,000 dollars. The planned book-month of 68
/// posts and both months together fold; an 8,192-key encoding limit refused even one.
#[test]
fn the_planned_months_of_delivered_sales_fold() {
    let plan = CAPACITY_DERIVATION;
    for months in 1..=plan.book_months_per_world {
        let posts = months * plan.posts_per_book_month;
        let gross = fold(&sales(posts)).gross_fold;
        assert_eq!(gross.active_event_count, ExactU128(u128::from(posts)));
        let debits = 3_250_000 * i128::from(posts);
        assert_eq!(gross.gross_debits_cents, ExactI128(debits));
    }
}

/// 64 world-months of 68 posts, each with its complete source roster.
#[test]
fn the_audit_sample_freezes_before_parity_and_refuses_every_change() {
    let events = sales(CAPACITY_DERIVATION.posts_per_book_month);
    let out = fold(&events);
    let world = |at: usize| SimWorldId::new(&format!("world-{at:02}")).unwrap();
    let scored =
        score_world_fold(world(0), &coordinate(), &cut(), &policy_digest(), &events).unwrap();
    assert_eq!(
        (&scored.cut, &scored.policy_digest),
        (&cut(), &policy_digest())
    );
    assert_eq!(scored.source_root, out.gross_fold.source_root);
    assert_eq!(scored.close_cell, out.close_cell);
    assert_eq!(
        scored.close_cell.disposition,
        CloseDisposition::NotClosedSimFold
    );
    assert_eq!(scored.gross_fold, out.gross_fold);
    assert_eq!(scored.book_status, FoldBookStatus::NotBookedInFA);

    let first = project_world_for_audit(&scored, "freight");
    assert_eq!(first.source_roster.len(), events.len());
    let sample: Vec<AuditWorldProjection> = (0..64)
        .map(|at| AuditWorldProjection {
            world_id: world(at),
            ..first.clone()
        })
        .collect();
    let frozen = FrozenAuditSample::freeze(sample.clone()).unwrap();
    assert_eq!(frozen.projections().len(), 64);
    assert_eq!(frozen.book_status(), FoldBookStatus::NotBookedInFA);
    assert_eq!(frozen.capacity_derivation(), CAPACITY_DERIVATION);
    let dispositions = [
        "NotClosedSimFold",
        "OpenPendingReceipts",
        "BlockedIncompleteCoverage",
        "ClosedVerified",
    ];
    assert_eq!(frozen.close_disposition_stage_roster(), dispositions);
    let reversed: Vec<_> = sample.iter().rev().cloned().collect();
    frozen.verify_matches_frozen(&reversed).unwrap();

    type Change<'a> = &'a dyn Fn(&mut Vec<AuditWorldProjection>);
    let changes: [(&str, Change); 7] = [
        ("one cent", &|s| s[5].net_cents = ExactI128(1)),
        ("one family", &|s| {
            s[5].leg_family_nets_cents.insert(Product, ExactI128(1));
        }),
        ("one source fewer", &|s| {
            s[5].source_roster.pop();
        }),
        ("one world fewer", &|s| {
            s.pop();
        }),
        ("one world twice", &|s| s[5] = s[6].clone()),
        ("no source roster", &|s| s[5].source_roster.clear()),
        ("no world", &|s| s.clear()),
    ];
    for (name, change) in changes {
        let mut candidate = sample.clone();
        change(&mut candidate);
        let refused = refusal(frozen.verify_matches_frozen(&candidate));
        assert_eq!(refused, ("FQUARRY-REF-491", 8), "{name}");
    }
    let edited = refusal(frozen.attempt_edit_after_freeze(first));
    assert_eq!(edited, ("FQUARRY-REF-491", 8));
}

#[test]
fn no_fold_output_passes_as_booked_or_closed() {
    let out = fold(&sales(1));
    let booked = refusal(require_booked_in_fa(out.gross_fold.book_status));
    assert_eq!(booked, ("FQUARRY-REF-507", 8));
    assert!(!out.close_cell.disposition.is_closed());

    let cell = out.close_cell.digest().unwrap();
    let close = |id: &str, expected: u128, verified: u128, pass: bool| {
        VerifiedCloseReceipt::from_verified_close(id, cell.clone(), expected, verified, pass)
    };
    for (why, receipt) in [
        ("no independent pass", close("receipt-1", 1, 1, false)),
        ("no receipt id", close(" ", 1, 1, true)),
        ("one effect missing", close("receipt-1", 2, 1, true)),
        ("no effect at all", close("receipt-1", 0, 0, true)),
    ] {
        assert_eq!(refusal(receipt), ("FQUARRY-REF-507", 8), "{why}");
    }
    assert!(CloseDisposition::closed(close("receipt-1", 1, 1, true).unwrap()).is_closed());
}

/// A balanced fold says nothing about classification: GATE-ACCT-03 owns that check.
#[test]
fn a_wrong_but_balanced_classification_folds() {
    let right = sales(1);
    let mut wrong = right.clone();
    for leg in &mut wrong[0].legs {
        if leg.account.as_str() == "4020" {
            leg.account = AccountCode::new("4010").unwrap();
        }
    }
    let (right, wrong) = (fold(&right), fold(&wrong));
    assert_eq!(
        wrong.gross_fold.gross_debits_cents,
        right.gross_fold.gross_debits_cents
    );
    assert_ne!(balance(&wrong, "4010"), balance(&right, "4010"));
    assert_ne!(wrong.fold_digest, right.fold_digest);
}

#[test]
fn repeated_effects_and_broken_corrections_are_refused() {
    let case = Case::load(1);
    let sale = |id: &str| principal_sale(id, &case);
    let correcting = |id: &str, of: &str| {
        let mut event = sale(id);
        event.supersedes = Some(EconomicEventRef::new(of).unwrap());
        event.posting_mode = PostingMode::Adjustment;
        event
    };

    // A chain of two corrections leaves the last one, once.
    let chain = fold(&[sale("a"), correcting("b", "a"), correcting("c", "b")]).gross_fold;
    assert_eq!(chain.active_event_count, ExactU128(1));
    assert_eq!(chain.gross_debits_cents, ExactI128(3_250_000));
    assert_eq!(chain.effect_manifest[0].event_id.as_str(), "c");

    let mut same_effect = sale("b");
    same_effect.effect_key = sale("a").effect_key;
    let mut same_id = sale("a");
    same_id.effect_key = sale("b").effect_key;
    let mut other_company = sale("a");
    other_company.entity = EntityId::new("another-company").unwrap();
    let mut other_cut = sale("a");
    other_cut.recorded_cut = EvidenceCutId::new("another-cut").unwrap();
    let twice = vec![sale("a"), correcting("b", "a"), correcting("c", "a")];
    let circle = vec![correcting("a", "b"), correcting("b", "a")];
    // Codes and exits as `registries/refusals.toml` has them.
    let (law, invalid) = (("FQUARRY-REF-502", 3), ("FQUARRY-REF-491", 8));
    for (why, events, expected) in [
        ("same effect", vec![sale("a"), same_effect], law),
        ("same event", vec![sale("a"), same_id], law),
        ("corrected twice", twice, law),
        ("nothing to correct", vec![correcting("b", "a")], invalid),
        ("each corrects the other", circle, invalid),
        ("another company", vec![other_company], invalid),
        ("another cut", vec![other_cut], invalid),
    ] {
        assert_eq!(refusal(try_fold(&events)), expected, "{why}");
    }
}

/// One to twelve events of one to four balanced pairs; each run of three events shares a
/// transition. Amounts are 0 to 10^9 over denominators taken from the fixtures' unit costs,
/// so exact residual sums stay inside `ExactRatio`.
fn balanced_events() -> impl Strategy<Value = Vec<EconomicEvent>> {
    let denominator = prop::sample::select(vec![1_u128, 2, 3, 4, 8, 11, 100, 445, 1653]);
    let kind = prop::sample::select(EconomicLegKind::ALL.to_vec());
    let line = (kind, 0_i128..1_000_000_000, denominator);
    let one = prop::collection::vec(line, 1..5);
    prop::collection::vec(one, 1..13).prop_map(|events| {
        let build = |(at, lines): (usize, Vec<(EconomicLegKind, i128, u128)>)| {
            let legs = lines
                .into_iter()
                .enumerate()
                .flat_map(|(line, (kind, num, den))| {
                    let amount = exact(ExactRatio::new(num, den).unwrap());
                    pair(kind, &format!("d{line}"), &format!("c{line}"), &amount)
                });
            let mut made = event(&format!("event-{at:02}"), legs.collect());
            let transition = format!("transition-{}", at / 3);
            made.transition_key = EffectTransitionKey::new(&transition).unwrap();
            made
        };
        events.into_iter().enumerate().map(build).collect()
    })
}

proptest! {
    /// INV-GYM-1, INV-P5: neither batch boundaries nor arrival order reach the digest.
    #[test]
    fn batching_and_order_never_change_the_fold(
        (events, shuffled) in balanced_events()
            .prop_flat_map(|events| (Just(events.clone()), Just(events).prop_shuffle())),
        size in 1_usize..6,
    ) {
        let once = fold(&events);
        let batches: Vec<Vec<EconomicEvent>> = shuffled.chunks(size).map(<[_]>::to_vec).collect();
        let batched =
            fold_event_batches(&coordinate(), &cut(), &policy_digest(), &batches).unwrap();
        prop_assert_eq!(&batched.fold_digest, &once.fold_digest);
        prop_assert_eq!(batched, once);
    }

    /// Balanced events stay balanced to the cent, in total and in every family.
    #[test]
    fn balanced_events_fold_to_a_zero_net(events in balanced_events()) {
        let gross = fold(&events).gross_fold;
        prop_assert_eq!(gross.gross_debits_cents, gross.gross_credits_cents);
        let mut debits = 0;
        for family in gross.leg_families.values() {
            prop_assert_eq!(family.net_cents, ExactI128(0));
            debits += family.debit_cents.0;
        }
        prop_assert_eq!(gross.gross_debits_cents, ExactI128(debits));
    }

    /// Rates to 10^6 dollars over 1 to 1,000 and quantities to 10^6 over 1 to 64: the exact
    /// product is rounded once, as integer division on the same numbers rounds it.
    #[test]
    fn a_unit_charge_rounds_its_exact_product_once(
        (rate_num, rate_den) in (0_i128..1_000_000, 1_i128..1_001),
        qty_num in 0_i128..1_000_000,
        qty_den in prop::sample::select(vec![1_i128, 2, 4, 7, 8, 16, 25, 64]),
        half_up in any::<bool>(),
    ) {
        let ratio = |num, den: i128| ExactRatio::new(num, den.unsigned_abs()).unwrap();
        let policy = if half_up { RoundingPolicy::TexasHalfUp } else { RoundingPolicy::HalfEven };
        let (rate, tons) = (ratio(rate_num, rate_den), ratio(qty_num, qty_den));
        let out = fold(&[book(Product, "1100", "4010", &charge(policy, rate, tons, "short-ton"))]);

        let (num, den) = (rate_num * qty_num, rate_den * qty_den);
        let (whole, rest) = (100 * num / den, 100 * num % den);
        let up = 2 * rest > den || (2 * rest == den && (half_up || whole % 2 == 1));
        let posted = whole + i128::from(up);
        prop_assert_eq!(balance(&out, "1100"), posted);
        for leg in &out.gross_fold.folded_legs {
            prop_assert_eq!(add(cents(posted), leg.residual_major), ratio(num, den));
        }
    }
}
