#![forbid(unsafe_code)]
//! Property tests for `fquarry-verify::known_answers::haul` (BD-021.09 / `fq-xuq` AC #9).
//!
//! Generator domains per `fq-xuq`:
//! - `N in 2..=9` axles;
//! - span `L` an `ExactRatio` in `[4, 120]` ft with denominator `<= 12`;
//! - loads integer lb in `[0, 100_000]`;
//! - wet-basis moisture an `ExactRatio` in `[0, 0.15]`.

use proptest::prelude::*;

use fquarry_verify::known_answers::haul::{
    AxleKind, CommodityClass, ExactRatio, MassBasisPair, Pounds, RouteSegment,
    SeasonalWeightOverride, TruckConfig, WeightRuleRevision, binding_payload, bridge_table,
    evaluate_axle_and_bridge_limits, evaluate_round_trip_segments, evaluate_route_segments,
    metric_tonnes_to_short_tons, raw_bridge, short_tons_to_metric_tonnes,
};

fn span_ratio_strategy() -> impl Strategy<Value = ExactRatio> {
    (1i128..=12i128).prop_flat_map(|den| {
        let min_num = 4 * den;
        let max_num = 120 * den;
        (min_num..=max_num).prop_map(move |num| ExactRatio::new(num, den).expect("valid span"))
    })
}

fn moisture_ratio_strategy() -> impl Strategy<Value = ExactRatio> {
    (0i128..=150i128).prop_map(|milli| ExactRatio::new(milli, 1000).expect("valid moisture"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// `bridge_table` is always a multiple of 500 lb, within 250 lb of `raw_bridge`, and exact ties round DOWN.
    #[test]
    fn prop_bridge_table_multiple_of_500_within_250_and_ties_round_down(
        n in 2usize..=9usize,
        span in span_ratio_strategy(),
    ) {
        let raw = raw_bridge(n, span).expect("raw_bridge");
        let tbl = bridge_table(n, span).expect("bridge_table");
        prop_assert_eq!(tbl.as_u64() % 500, 0);

        let diff = tbl.as_ratio().checked_sub(raw).expect("diff");
        let abs_diff = diff.checked_abs().expect("abs_diff");
        prop_assert!(
            abs_diff <= ExactRatio::from_int(250),
            "table {tbl} differed from raw {raw} by {abs_diff} (> 250)"
        );

        // If exact tie (|raw - tbl| == 250), table must have rounded DOWN (tbl < raw).
        if abs_diff == ExactRatio::from_int(250) {
            prop_assert!(
                tbl.as_ratio() < raw,
                "exact tie must round down: N={n}, L={span}, raw={raw}, tbl={tbl}"
            );
        }
    }

    /// `bridge_table(N, L)` is non-decreasing in `L` for fixed `N`.
    #[test]
    fn prop_bridge_table_non_decreasing_in_span_for_fixed_n(
        n in 2usize..=9usize,
        l1 in span_ratio_strategy(),
        l2 in span_ratio_strategy(),
    ) {
        let (lo, hi) = if l1 <= l2 { (l1, l2) } else { (l2, l1) };
        let t_lo = bridge_table(n, lo).expect("t_lo");
        let t_hi = bridge_table(n, hi).expect("t_hi");
        prop_assert!(
            t_lo <= t_hi,
            "bridge_table decreased for N={n}: L={lo} -> {t_lo}, L={hi} -> {t_hi}"
        );
    }

    /// Legality is monotone: if a load vector `w` is legal on a layout and route, every `w' <= w` is legal there too.
    /// A gross of up to 100,000 lb is spread over 2 to 9 axles with an outer span of at most 120 ft.
    #[test]
    fn prop_legality_is_monotone_under_componentwise_load_reduction(
        n in 2usize..=9usize,
        spacings_raw in prop::collection::vec(4i128..=15i128, 8),
        gross in 0u64..=100_000u64,
        shares in prop::collection::vec(1u64..=4u64, 9),
        kept_pct in prop::collection::vec(0u64..=100u64, 9),
        posted_lb in 20_000u64..=100_000u64,
    ) {
        let spacings: Vec<ExactRatio> = spacings_raw
            .into_iter()
            .take(n - 1)
            .map(ExactRatio::from_int)
            .collect();
        let all_shares: u64 = shares[..n].iter().sum();
        let w: Vec<u64> = shares[..n].iter().map(|share| gross * share / all_shares).collect();
        let w_prime: Vec<u64> = w.iter().zip(&kept_pct).map(|(load, kept)| load * kept / 100).collect();
        let route = [RouteSegment {
            segment_id: "SEG-PROP".to_string(),
            direction_allowed: true,
            weight_rule_known: true,
            posting: Some(SeasonalWeightOverride {
                max_gross_lb: posted_lb,
                effective_start: "2026-01-01".to_string(),
                effective_end: "2026-12-31".to_string(),
            }),
            turn_gate_ok: true,
        }];
        let on_route =
            |loads: &[u64]| evaluate_route_segments(&route, loads.iter().sum(), "2026-06-15", false).is_ok();
        prop_assert_eq!(on_route(&w), w.iter().sum::<u64>() <= posted_lb);
        prop_assert!(!on_route(&w) || on_route(&w_prime));

        let truck = TruckConfig {
            vehicle_id: "PROP-VEH".to_string(),
            body: "Dump".to_string(),
            axle_layout_known: true,
            axle_spacings_ft: spacings,
            axle_kinds: vec![AxleKind::Fixed; n],
            gvwr_lb: 80_000,
            gawr_lb: vec![20_000; n],
            tire_ratings_lb: vec![20_000; n],
            tire_widths_in: vec![ExactRatio::from_int(44); n],
            tire_width_cap_lb_per_in: 800,
            tare_lb: 10_000,
            tare_axle_loads_lb: vec![1_000; n],
            volume_limit_cy: ExactRatio::from_int(25),
            access_rights: Vec::new(),
        };
        let rule = WeightRuleRevision {
            jurisdiction: "US-INTERSTATE-FEDERAL".to_string(),
            road_class: "Interstate".to_string(),
            scoped_segments: vec!["SEG-PROP".to_string()],
            known: true,
            seasonal_posting: None,
            grandfather_rule: None,
            authority: "23 CFR 658.17".to_string(),
        };

        let r_w = evaluate_axle_and_bridge_limits(
            &truck,
            &w,
            &rule,
            CommodityClass::DivisibleBulkStone,
            "2026-06-15",
        )
        .expect("eval w");
        let r_wp = evaluate_axle_and_bridge_limits(
            &truck,
            &w_prime,
            &rule,
            CommodityClass::DivisibleBulkStone,
            "2026-06-15",
        )
        .expect("eval w_prime");

        if r_w.legal {
            prop_assert!(
                r_wp.legal,
                "monotonicity violated: w={w:?} was legal but w'={w_prime:?} failed: {:?}",
                r_wp.bottleneck
            );
        }
    }

    /// Route legality is the conjunction over segments and strictly invariant under segment reordering.
    #[test]
    fn prop_route_legality_conjunction_and_permutation_invariance(
        seg_specs in prop::collection::vec(
            (any::<bool>(), any::<bool>(), prop::option::of(20_000u64..=100_000u64), any::<bool>()),
            1..=8
        ),
        gross_lb in 0u64..=100_000u64,
        shift in 0usize..8usize,
    ) {
        let segments: Vec<RouteSegment> = seg_specs
            .into_iter()
            .enumerate()
            .map(|(i, (dir, known, post, gate))| RouteSegment {
                segment_id: format!("SEG-{i:02}"),
                direction_allowed: dir,
                weight_rule_known: known,
                posting: post.map(|limit| SeasonalWeightOverride {
                    max_gross_lb: limit,
                    effective_start: "2026-01-01".to_string(),
                    effective_end: "2026-12-31".to_string(),
                }),
                turn_gate_ok: gate,
            })
            .collect();

        // Conjunction over individual segments.
        let all_individually_ok = segments.iter().all(|s| {
            evaluate_route_segments(std::slice::from_ref(s), gross_lb, "2026-06-15", false).is_ok()
        });
        let combined = evaluate_route_segments(&segments, gross_lb, "2026-06-15", false);
        prop_assert_eq!(combined.is_ok(), all_individually_ok);

        // Permutation invariance: reversed and rotated order yield identical Result (even error code & detail).
        let mut rev = segments.clone();
        rev.reverse();
        let combined_rev = evaluate_route_segments(&rev, gross_lb, "2026-06-15", false);
        prop_assert_eq!(&combined, &combined_rev);

        let mut rot = segments;
        let k = shift % rot.len();
        rot.rotate_left(k);
        let combined_rot = evaluate_route_segments(&rot, gross_lb, "2026-06-15", false);
        prop_assert_eq!(&combined, &combined_rot);
    }

    /// Loaded and empty legs are evaluated independently on their own gross vs tare weights and segments.
    #[test]
    fn prop_loaded_and_empty_legs_are_independent(
        loaded_dir in any::<bool>(),
        empty_dir in any::<bool>(),
        loaded_post in 20_000u64..=100_000u64,
        empty_post in 20_000u64..=100_000u64,
        loaded_gross in 30_000u64..=100_000u64,
        empty_tare in 10_000u64..=40_000u64,
    ) {
        let loaded_segs = vec![RouteSegment {
            segment_id: "LOAD-SEG".to_string(),
            direction_allowed: loaded_dir,
            weight_rule_known: true,
            posting: Some(SeasonalWeightOverride {
                max_gross_lb: loaded_post,
                effective_start: "2026-01-01".to_string(),
                effective_end: "2026-12-31".to_string(),
            }),
            turn_gate_ok: true,
        }];
        let empty_segs = vec![RouteSegment {
            segment_id: "EMPTY-SEG".to_string(),
            direction_allowed: empty_dir,
            weight_rule_known: true,
            posting: Some(SeasonalWeightOverride {
                max_gross_lb: empty_post,
                effective_start: "2026-01-01".to_string(),
                effective_end: "2026-12-31".to_string(),
            }),
            turn_gate_ok: true,
        }];

        let (l_res, e_res) = evaluate_round_trip_segments(
            &loaded_segs,
            &empty_segs,
            loaded_gross,
            empty_tare,
            "2026-06-15",
        );
        prop_assert_eq!(l_res.is_ok(), loaded_dir && loaded_gross <= loaded_post);
        prop_assert_eq!(e_res.is_ok(), empty_dir && empty_tare <= empty_post);
    }

    /// `lb <-> st <-> t` rescaling and `wet <-> dry` round trips preserve every outcome and payload exactly (INV-P9).
    #[test]
    fn prop_unit_rescaling_and_wet_dry_round_trip_exact_invariance(
        gross_lb in 35_000u64..=100_000u64,
        tare_lb in 10_000u64..=35_000u64,
        vol_cy in 8i128..=35i128,
        density_hundredths in 100i128..=180i128,
        moisture in moisture_ratio_strategy(),
    ) {
        let gross = Pounds(gross_lb);
        let tare = Pounds(tare_lb);

        // Round-trip gross & tare through lb -> st -> t -> st -> lb.
        let gross_t = short_tons_to_metric_tonnes(gross.to_short_tons().expect("st")).expect("t");
        let tare_t = short_tons_to_metric_tonnes(tare.to_short_tons().expect("st")).expect("t");
        let gross_back = Pounds::from_metric_tonnes_exact(gross_t).expect("gross back");
        let tare_back = Pounds::from_metric_tonnes_exact(tare_t).expect("tare back");
        prop_assert_eq!(gross_back, gross);
        prop_assert_eq!(tare_back, tare);

        let density = ExactRatio::new(density_hundredths, 100).expect("density");
        let vol = ExactRatio::from_int(vol_cy);

        let p1 = binding_payload(gross, tare, vol, density, moisture).expect("payload 1");
        let p2 = binding_payload(gross_back, tare_back, vol, density, moisture).expect("payload 2");
        prop_assert_eq!(p1, p2);

        // Conservation: dry + water == wet.
        prop_assert_eq!(
            p1.binding_pair
                .dry_st
                .checked_add(p1.binding_pair.water_st)
                .expect("sum"),
            p1.binding_pair.wet_st
        );

        // Wet -> dry -> wet round trip exact identity.
        let rt = MassBasisPair::from_dry_st(p1.binding_pair.dry_st, moisture).expect("rt");
        prop_assert_eq!(rt, p1.binding_pair);

        // Metric tonnes round trip preserves wet/dry/water conservation identically.
        let (wet_t, dry_t, wat_t) = p1.binding_pair.to_metric_tonnes().expect("to_t");
        prop_assert_eq!(dry_t.checked_add(wat_t).expect("t sum"), wet_t);
        prop_assert_eq!(metric_tonnes_to_short_tons(wet_t).expect("wet_st"), p1.binding_pair.wet_st);
        prop_assert_eq!(metric_tonnes_to_short_tons(dry_t).expect("dry_st"), p1.binding_pair.dry_st);
        prop_assert_eq!(metric_tonnes_to_short_tons(wat_t).expect("wat_st"), p1.binding_pair.water_st);
    }
}
