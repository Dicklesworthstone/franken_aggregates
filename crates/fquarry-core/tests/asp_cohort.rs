//! C111 (§9.4): a synthetic cohort changes mix while both product prices decline.
//! Expected dollars and ratios below are independently specified by the plan's
//! arithmetic, rather than regenerated from candidate output.

use std::collections::BTreeSet;

use fquarry_core::contract::{ClaimError, CountedActivityId};
use fquarry_core::ids::SalesStratumId;
use fquarry_core::money::{
    Currency, ExactRatio, FaUnitRef, FreightAdjustment, FreightResponsibility, MixConvention,
    MoneyBasis, PriceBasis, PricePerimeter, RebateBasis, TaxBasis, UnitRate,
};
use fquarry_core::units::sales::{SaleLine as CountedSale, SalesCohort, SalesTotals};
use fquarry_core::units::{MassState, Qty, QtyBasis, TonDenominator, TonUnit};
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

fn ratio(num: i128, den: u128) -> ExactRatio {
    ExactRatio::new(num, den).unwrap()
}

fn quantity_basis() -> QtyBasis {
    QtyBasis {
        unit: TonUnit::Short,
        state: MassState::OvenDry,
        denominator: TonDenominator::ShippedExternal,
    }
}

fn price_basis() -> PriceBasis {
    PriceBasis {
        freight: FreightResponsibility::FobPlant,
        freight_adjustment: FreightAdjustment::Unadjusted,
        perimeter: PricePerimeter::Reported,
        mix: MixConvention::Observed,
        rebates: RebateBasis::Net,
        tax: TaxBasis::Exclusive,
    }
}

fn money_basis(price: PriceBasis) -> MoneyBasis {
    // Both illustrative scenarios use the same comparison price period. These
    // fixtures are neither a historical price index nor FA-posted transactions.
    MoneyBasis::new(
        FaUnitRef::new("USD.cent", "synthetic-v1").unwrap(),
        Currency::new("USD").unwrap(),
        2,
        PosixNanos(0),
        "C111-synthetic-common-price-period",
        price,
    )
    .unwrap()
}

#[derive(Clone)]
struct SaleLine {
    quantity: Qty,
    price: UnitRate,
    variable_cost: UnitRate,
}

fn line(tons: i128, price: i128, variable_cost: i128) -> SaleLine {
    let basis = quantity_basis();
    SaleLine {
        quantity: Qty::with_basis(ratio(tons, 1), basis),
        price: UnitRate::new(
            ratio(price, 1),
            money_basis(price_basis()),
            basis.id().unwrap(),
        ),
        variable_cost: UnitRate::new(
            ratio(variable_cost, 1),
            money_basis(price_basis()),
            basis.id().unwrap(),
        ),
    }
}

fn cohorts() -> ([SaleLine; 2], [SaleLine; 2]) {
    // Product identity is fixed explicitly by the two array positions. Inferring
    // matched SKUs or comparability from source data is not part of this fixture.
    (
        [line(80_000, 15, 10), line(20_000, 25, 23)],
        [line(20_000, 14, 10), line(80_000, 24, 23)],
    )
}

fn counted(row: &SaleLine, id: &str, stratum: Option<&str>) -> CountedSale {
    CountedSale {
        activity: CountedActivityId::new(id).unwrap(),
        comparable_stratum: stratum.map(|v| SalesStratumId::new(v).unwrap()),
        quantity: row.quantity,
        price: row.price.clone(),
        variable_cost: row.variable_cost.clone(),
    }
}

fn totals(lines: &[SaleLine]) -> Result<SalesTotals, ClaimError> {
    let tickets = lines
        .iter()
        .enumerate()
        .map(|(i, row)| counted(row, &format!("ticket-{i}"), None))
        .collect::<Vec<_>>();
    Ok(SalesCohort::from_lines(&tickets)?.totals().clone())
}

#[test]
fn c111_asp_and_contribution_known_answers() {
    let (original, changed) = cohorts();
    let build = |rows: &[SaleLine; 2]| {
        SalesCohort::from_lines(&[
            counted(&rows[0], "a", Some("stone")),
            counted(&rows[1], "b", Some("sand")),
        ])
        .unwrap()
    };
    let comparison = build(&original).compare(&build(&changed)).unwrap();
    let before = comparison.original;
    let after = comparison.current;
    // (80000*15 + 20000*25)/100000 = $17/st.
    // (20000*14 + 80000*24)/100000 = $22/st.
    assert_eq!(before.asp.amount(), ratio(17, 1));
    assert_eq!(after.asp.amount(), ratio(22, 1));
    assert_eq!(before.quantity.amount(), ratio(100_000, 1));
    assert_eq!(after.quantity, before.quantity);
    assert_eq!(before.revenue.amount(), ratio(1_700_000, 1));
    assert_eq!(after.revenue.amount(), ratio(2_200_000, 1));

    // Original weights applied to the two $1 decreases: 0.8*(-1)+0.2*(-1)=-1.
    let matched = comparison.matched_price_change.unwrap();
    assert_eq!(matched.amount(), ratio(-1, 1));
    assert_eq!(
        matched.money_basis().price_basis().mix,
        MixConvention::MatchedCohort
    );
    assert_eq!(comparison.original_matched_share, ratio(1, 1));
    assert_eq!(comparison.current_matched_share, ratio(1, 1));
    assert_eq!(comparison.contribution_change.amount(), ratio(-280_000, 1));

    // 80000*(15-10)+20000*(25-23)=$440000.
    // 20000*(14-10)+80000*(24-23)=$160000, a $280000 decrease.
    assert_eq!(before.contribution.amount(), ratio(440_000, 1));
    assert_eq!(after.contribution.amount(), ratio(160_000, 1));
    assert_eq!(
        after
            .contribution
            .checked_sub(&before.contribution)
            .unwrap()
            .amount(),
        ratio(-280_000, 1)
    );
    assert_eq!(
        before.contribution.post().unwrap().money.minor_units(),
        44_000_000
    );
    assert_eq!(
        after.contribution.post().unwrap().money.minor_units(),
        16_000_000
    );
}

#[test]
fn ton_restatement_changes_price_denominator_and_preserves_money() {
    let (original, changed) = cohorts();
    for (cohort, expected_metric_asp) in [
        (original, ratio(850_000_000, 45_359_237)),
        (changed, ratio(1_100_000_000, 45_359_237)),
    ] {
        let native = totals(&cohort).unwrap();
        let metric: Vec<_> = cohort
            .iter()
            .map(|line| SaleLine {
                quantity: line.quantity.convert_unit(TonUnit::Metric).unwrap(),
                price: line
                    .quantity
                    .basis()
                    .convert_rate_unit(&line.price, TonUnit::Metric)
                    .unwrap(),
                variable_cost: line
                    .quantity
                    .basis()
                    .convert_rate_unit(&line.variable_cost, TonUnit::Metric)
                    .unwrap(),
            })
            .collect();
        let restated = totals(&metric).unwrap();
        // 100000 st * 0.90718474 = 90718.474 t exactly.
        assert_eq!(restated.quantity.amount(), ratio(45_359_237, 500));
        assert_eq!(restated.asp.amount(), expected_metric_asp);
        assert_eq!(restated.revenue, native.revenue);
        assert_eq!(restated.contribution, native.contribution);
        assert_eq!(
            restated.contribution.post().unwrap(),
            native.contribution.post().unwrap()
        );
        assert_eq!(
            restated
                .quantity
                .basis()
                .convert_rate_unit(&restated.asp, TonUnit::Short)
                .unwrap(),
            native.asp
        );
    }
}

#[test]
fn ticket_reordering_and_exact_lot_splitting_preserve_settlement() {
    let (original, changed) = cohorts();
    for cohort in [original, changed] {
        let unsplit = totals(&cohort).unwrap();
        assert_eq!(
            totals(&[cohort[1].clone(), cohort[0].clone()]).unwrap(),
            unsplit
        );
        let mut split = Vec::new();
        for line in &cohort {
            let first_quantity = Qty::with_basis(
                line.quantity.amount().checked_mul(ratio(1, 3)).unwrap(),
                line.quantity.basis(),
            );
            let second_quantity = line.quantity.checked_sub(first_quantity).unwrap();
            split.push(SaleLine {
                quantity: first_quantity,
                ..line.clone()
            });
            split.push(SaleLine {
                quantity: second_quantity,
                ..line.clone()
            });
        }
        // Thirds create fractional-cent line amounts in the changed cohort.
        // Production sums the exact money before its one posting rounding.
        let split_totals = totals(&split).unwrap();
        assert_eq!(split_totals, unsplit);
        assert_eq!(
            split_totals.revenue.post().unwrap(),
            unsplit.revenue.post().unwrap()
        );
        split.reverse();
        assert_eq!(totals(&split).unwrap(), unsplit);
    }
}

#[test]
fn actual_quantity_basis_controls_rate_charging() {
    let row = line(25, 15, 10);
    for changed in [
        QtyBasis {
            unit: TonUnit::Metric,
            ..row.quantity.basis()
        },
        QtyBasis {
            state: MassState::AsWeighedWet,
            ..row.quantity.basis()
        },
        QtyBasis {
            denominator: TonDenominator::ShippedInternal,
            ..row.quantity.basis()
        },
    ] {
        let wrongly_based = Qty::with_basis(row.quantity.amount(), changed);
        let refusal = wrongly_based.charge(&row.price).unwrap_err();
        assert_eq!(refusal.code(), "FQUARRY-REF-102");
        assert_eq!(refusal.exit_code(), 3);
        assert_eq!(
            changed
                .convert_rate_unit(&row.price, TonUnit::Metric)
                .unwrap_err()
                .code(),
            "FQUARRY-REF-102"
        );
    }
    let same_rate = row
        .quantity
        .basis()
        .convert_rate_unit(&row.price, TonUnit::Short)
        .unwrap();
    assert_eq!(same_rate, row.price);
    assert_eq!(
        row.quantity.charge(&same_rate).unwrap().amount(),
        ratio(375, 1)
    );
}

#[test]
fn cohort_refuses_fob_delivered_and_all_other_price_axis_mixes() {
    for changed in [
        PriceBasis {
            freight: FreightResponsibility::Delivered,
            ..price_basis()
        },
        PriceBasis {
            freight_adjustment: FreightAdjustment::FreightSeparated,
            ..price_basis()
        },
        PriceBasis {
            perimeter: PricePerimeter::Organic,
            ..price_basis()
        },
        PriceBasis {
            mix: MixConvention::MatchedCohort,
            ..price_basis()
        },
        PriceBasis {
            rebates: RebateBasis::Gross,
            ..price_basis()
        },
        PriceBasis {
            tax: TaxBasis::Inclusive,
            ..price_basis()
        },
    ] {
        let (mut cohort, _) = cohorts();
        cohort[1].price = UnitRate::new(
            cohort[1].price.amount(),
            money_basis(changed),
            cohort[1].quantity.basis().id().unwrap(),
        );
        let refusal = totals(&cohort).unwrap_err();
        assert_eq!(refusal.code(), "FQUARRY-REF-102");
        assert_eq!(refusal.exit_code(), 3);
    }
}

#[test]
fn money_basis_conflicts_keep_money_refusal_and_empty_basis_is_not_invented() {
    let (mut cohort, _) = cohorts();
    let changed_currency = MoneyBasis::new(
        FaUnitRef::new("EUR.cent", "synthetic-v1").unwrap(),
        Currency::new("EUR").unwrap(),
        2,
        PosixNanos(0),
        "C111-synthetic-common-price-period",
        price_basis(),
    )
    .unwrap();
    cohort[1].price = UnitRate::new(
        cohort[1].price.amount(),
        changed_currency,
        cohort[1].quantity.basis().id().unwrap(),
    );
    assert_eq!(totals(&cohort).unwrap_err().code(), "FQUARRY-REF-104");
    assert_eq!(totals(&[]).unwrap_err().code(), "FQUARRY-REF-102");
    // Missing counted-flow denominator is the independent missing-basis ASP control.
    let refusal = Qty::new(
        ratio(100_000, 1),
        Some(TonUnit::Short),
        Some(MassState::OvenDry),
        None,
    )
    .unwrap_err();
    assert_eq!(refusal.code(), "FQUARRY-REF-102");
    assert_eq!(refusal.exit_code(), 3);
}

#[test]
fn canonical_quantity_basis_ids_cover_all_axes_without_collisions() {
    assert_eq!(
        quantity_basis().id().unwrap().as_str(),
        "fquarry.qty-basis.v1/short-ton/oven-dry/shipped-external"
    );
    let mut ids = BTreeSet::new();
    for unit in [TonUnit::Short, TonUnit::Metric] {
        for state in [MassState::AsWeighedWet, MassState::OvenDry, MassState::Ssd] {
            for denominator in [
                TonDenominator::Extracted,
                TonDenominator::RawFeed,
                TonDenominator::SaleableProduced,
                TonDenominator::ShippedExternal,
                TonDenominator::ShippedInternal,
                TonDenominator::Consumed,
            ] {
                assert!(
                    ids.insert(
                        QtyBasis {
                            unit,
                            state,
                            denominator
                        }
                        .id()
                        .unwrap()
                        .as_str()
                        .to_owned()
                    )
                );
            }
        }
    }
    assert_eq!(ids.len(), 36);
}

#[test]
fn partial_matching_weights_tickets_and_reports_both_mass_denominators() {
    let original = [
        counted(&line(12, 5, 2), "old-a", Some("a")),
        counted(&line(4, 10, 2), "old-b", Some("b")),
        counted(&line(4, 12, 2), "old-c", Some("retired")),
    ];
    let current = [
        counted(&line(1, 4, 2), "new-a1", Some("a")),
        counted(&line(3, 8, 2), "new-a2", Some("a")),
        counted(&line(6, 9, 2), "new-b", Some("b")),
        counted(&line(10, 90, 2), "unmatched", None),
    ];
    let old = SalesCohort::from_lines(&original).unwrap();
    let result = old
        .compare(&SalesCohort::from_lines(&current).unwrap())
        .unwrap();
    // A's current ASP is (1*4+3*8)/4=7. At old weights the matched change
    // is (12*(7-5)+4*(9-10))/16 = 5/4 per ton.
    assert_eq!(result.matched_price_change.unwrap().amount(), ratio(5, 4));
    assert_eq!(result.original_matched_share, ratio(4, 5));
    assert_eq!(result.current_matched_share, ratio(1, 2));
    assert_eq!(result.current.revenue.amount(), ratio(982, 1));
}

#[test]
fn unsupported_and_zero_volume_matches_keep_raw_results_without_price_credit() {
    let original = SalesCohort::from_lines(&[counted(&line(2, 3, 1), "one", Some("a"))]).unwrap();
    let current = SalesCohort::from_lines(&[
        counted(&line(0, 300, 1), "zero", Some("a")),
        counted(&line(3, 15, 2), "other", None),
    ])
    .unwrap();
    let report = original.compare(&current).unwrap();
    assert_eq!(report.current.asp.amount(), ratio(15, 1));
    assert!(report.matched_price_change.is_none());
    assert_eq!(report.original_matched_share, ratio(0, 1));
    assert_eq!(report.current_matched_share, ratio(0, 1));
    let repeated = counted(&line(2, 3, 1), "one", Some("a"));
    assert!(matches!(
        SalesCohort::from_lines(&[repeated.clone(), repeated]),
        Err(ClaimError::DuplicateActivity)
    ));
    assert!(matches!(
        SalesCohort::from_lines(&[counted(&line(0, 2, 1), "zero", None)]),
        Err(ClaimError::NoNumericRepresentation)
    ));
}

#[test]
fn incompatible_periods_and_freight_cannot_hide_behind_zero_match_coverage() {
    let a = counted(&line(2, 10, 3), "original", None);
    let original = SalesCohort::from_lines(std::slice::from_ref(&a)).unwrap();
    for (basis, code) in [
        (
            money_basis(PriceBasis {
                freight: FreightResponsibility::Delivered,
                ..price_basis()
            }),
            "FQUARRY-REF-102",
        ),
        (
            MoneyBasis::new(
                FaUnitRef::new("USD.cent", "synthetic-v1").unwrap(),
                Currency::new("USD").unwrap(),
                2,
                PosixNanos(0),
                "different-price-period",
                price_basis(),
            )
            .unwrap(),
            "FQUARRY-REF-104",
        ),
    ] {
        let mut b = a.clone();
        let reprice = |rate: &UnitRate| {
            UnitRate::new(rate.amount(), basis.clone(), rate.quantity_basis().clone())
        };
        b.price = reprice(&a.price);
        b.variable_cost = reprice(&a.variable_cost);
        let current = SalesCohort::from_lines(&[b]).unwrap();
        assert_eq!(original.compare(&current).unwrap_err().code(), code);
    }
}

#[test]
fn non_cancelling_fractional_cent_splits_prove_exact_summation_before_rounding() {
    // Regression (BD-004 review audit): three identical 1/3-ton lots at $30.012/st
    // each have exact revenue 1000.4 cents. Premature per-line rounding gives
    // 1000 + 1000 + 1000 = 3000 cents, whereas exact cohort summation yields
    // 3001.2 cents -> 3001 cents on single settlement posting!
    let b = quantity_basis();
    let price = UnitRate::new(
        ratio(30_012, 1_000),
        money_basis(price_basis()),
        b.id().unwrap(),
    );
    let cost = UnitRate::new(
        ratio(20_000, 1_000),
        money_basis(price_basis()),
        b.id().unwrap(),
    );
    let whole = SalesCohort::from_lines(&[CountedSale {
        activity: CountedActivityId::new("whole").unwrap(),
        comparable_stratum: Some(SalesStratumId::new("stone").unwrap()),
        quantity: Qty::with_basis(ratio(1, 1), b),
        price: price.clone(),
        variable_cost: cost.clone(),
    }])
    .unwrap();
    let thirds: Vec<CountedSale> = (0..3)
        .map(|i| CountedSale {
            activity: CountedActivityId::new(&format!("third-{i}")).unwrap(),
            comparable_stratum: Some(SalesStratumId::new("stone").unwrap()),
            quantity: Qty::with_basis(ratio(1, 3), b),
            price: price.clone(),
            variable_cost: cost.clone(),
        })
        .collect();
    let split = SalesCohort::from_lines(&thirds).unwrap();
    assert_eq!(split.totals(), whole.totals());
    assert_eq!(
        split.totals().revenue.post().unwrap().money.minor_units(),
        3_001
    );
    // Verify premature per-line rounding would indeed have drifted to 3000 cents.
    let per_line_sum: i128 = thirds
        .iter()
        .map(|s| {
            s.quantity
                .charge(&s.price)
                .unwrap()
                .post()
                .unwrap()
                .money
                .minor_units()
        })
        .sum();
    assert_eq!(per_line_sum, 3_000);
    assert_ne!(
        per_line_sum,
        split.totals().revenue.post().unwrap().money.minor_units()
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn prop_asp_cohort_unit_rescaling_and_permutation_invariance(
        t1 in 1_i128..=50_000,
        t2 in 1_i128..=50_000,
        p1 in 1_i128..=200,
        p2 in 1_i128..=200,
        c1 in 1_i128..=200,
        c2 in 1_i128..=200,
    ) {
        let rows = [line(t1, p1, c1), line(t2, p2, c2)];
        let native = totals(&rows).unwrap();
        let reversed = totals(&[rows[1].clone(), rows[0].clone()]).unwrap();
        prop_assert_eq!(&reversed, &native);

        let metric_rows: Vec<_> = rows
            .iter()
            .map(|r| SaleLine {
                quantity: r.quantity.convert_unit(TonUnit::Metric).unwrap(),
                price: r.quantity.basis().convert_rate_unit(&r.price, TonUnit::Metric).unwrap(),
                variable_cost: r
                    .quantity
                    .basis()
                    .convert_rate_unit(&r.variable_cost, TonUnit::Metric)
                    .unwrap(),
            })
            .collect();
        let metric = totals(&metric_rows).unwrap();
        // Exact ASP rescaling: ASP per t = (ASP per st) / (45359237/50000000).
        prop_assert_eq!(
            metric.asp.amount().checked_mul(ratio(45_359_237, 50_000_000)).unwrap(),
            native.asp.amount()
        );
        prop_assert_eq!(metric.revenue, native.revenue);
        prop_assert_eq!(metric.contribution, native.contribution);
    }

    #[test]
    fn prop_exact_lot_splitting_preserves_asp_and_settled_revenue(
        tons in 1_i128..=10_000,
        price_cents in 100_i128..=50_000,
        cost_cents in 100_i128..=50_000,
        parts in 2_u8..=7_u8,
    ) {
        let b = quantity_basis();
        let price = UnitRate::new(ratio(price_cents, 100), money_basis(price_basis()), b.id().unwrap());
        let cost = UnitRate::new(ratio(cost_cents, 100), money_basis(price_basis()), b.id().unwrap());
        let whole = SalesCohort::from_lines(&[CountedSale {
            activity: CountedActivityId::new("whole").unwrap(),
            comparable_stratum: None,
            quantity: Qty::with_basis(ratio(tons, 1), b),
            price: price.clone(),
            variable_cost: cost.clone(),
        }])
        .unwrap();
        let split_lines: Vec<CountedSale> = (0..parts)
            .map(|i| CountedSale {
                activity: CountedActivityId::new(&format!("part-{i}")).unwrap(),
                comparable_stratum: None,
                quantity: Qty::with_basis(ratio(tons, u128::from(parts)), b),
                price: price.clone(),
                variable_cost: cost.clone(),
            })
            .collect();
        let split = SalesCohort::from_lines(&split_lines).unwrap();
        prop_assert_eq!(split.totals(), whole.totals());
        prop_assert_eq!(
            split.totals().revenue.post().unwrap(),
            whole.totals().revenue.post().unwrap()
        );
    }
}
