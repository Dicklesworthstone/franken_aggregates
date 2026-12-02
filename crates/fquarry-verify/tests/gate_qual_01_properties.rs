#![forbid(unsafe_code)]
//! Property tests for every `GATE-QUAL-01` M0 item-1 metamorphic invariant (`BD-021.07`, fq-tph):
//! (a) Extensive component blends (ASTM C117 fines, clay mass) & eligible-denominator blends
//!     (ASTM D4791) across 2..=8 components in `[1, 10^6]` dry st satisfy permutation invariance,
//!     positive-scalar scale invariance, min/max bounds, and exact component-split invariance;
//! (b) Bulk specific gravity blends across `G_sb,OD in [2.00, 3.20]` and `A in [0%, 10%]` satisfy
//!     `G_sb,OD <= G_sb,SSD`, exact `G_sb,SSD == G_sb,OD * (1 + A_blend)`, permutation invariance,
//!     scale invariance, component-split invariance, and min/max bounds;
//! (c) Every `NonAdditivePropertyKind` refuses multi-component averaging with `FQUARRY-REF-115`
//!     (exit 3) and a non-empty `next_action`, and `PlasticityIndex::NonPlastic` always refuses
//!     numeric coercion with `FQUARRY-REF-116` (exit 3);
//! (d) Synthetic catalogue table joins are invariant under Tables 1..=9 row permutation and
//!     appending arbitrary Table 10/11 rows, while preserving leading zeroes verbatim.

use fquarry_verify::known_answers::qual::{
    ClayMassComponentInput, ExtensiveComponentInput, FQUARRY_REF_115, FQUARRY_REF_115_EXIT,
    FQUARRY_REF_116, FQUARRY_REF_116_EXIT, NonAdditiveComponentInput, NonAdditivePropertyKind,
    PlasticityIndex, QualMethodId, QualRatio, SgComponentInput, ShapeBasis, ShapeComponentInput,
    SyntheticCatalogRow, coerce_plasticity_index_to_numeric, evaluate_displacement_harmonic_sg,
    evaluate_extensive_clay_mass, evaluate_extensive_component_mass, evaluate_non_additive_blend,
    evaluate_ratio_eligible_denominator, join_synthetic_catalog_tables,
};
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// (a) Extensive C117 fines, clay mass, and D4791 eligible-denominator blends:
    /// permutation invariance, scale invariance, min/max bounds, and component-split invariance.
    #[test]
    fn prop_extensive_and_eligible_denominator_blend_invariants(
        n in 2usize..=8,
        masses in prop::collection::vec(1u128..=1_000_000, 8),
        frac_bps in prop::collection::vec(0u128..=10_000, 8),
        scale in 1u128..=50,
        split_pct in 1u128..=99,
    ) {
        let mut ext_comps = Vec::with_capacity(n);
        let mut clay_comps = Vec::with_capacity(n);
        let mut shape_comps = Vec::with_capacity(n);
        let mut min_f = QualRatio::one();
        let mut max_f = QualRatio::zero();

        for i in 0..n {
            let m = QualRatio::from_int(masses[i] as i128);
            let f = QualRatio::new(frac_bps[i] as i128, 10_000).unwrap();
            if f < min_f {
                min_f = f;
            }
            if f > max_f {
                max_f = f;
            }
            ext_comps.push(ExtensiveComponentInput {
                lot_id: format!("lot-{i}"),
                dry_mass_st: m,
                fraction: f,
                method_id: QualMethodId::AstmC117,
                denominator_basis: "oven_dry_short_ton".into(),
            });
            clay_comps.push(ClayMassComponentInput {
                lot_id: format!("lot-{i}"),
                dry_mass_st: m,
                clay_mass_st: m.checked_mul(f).unwrap(),
                method_id: QualMethodId::AstmC142MeasuredClay,
                denominator_basis: "oven_dry_short_ton".into(),
            });
            shape_comps.push(ShapeComponentInput {
                lot_id: format!("lot-{i}"),
                eligible_dry_mass_st: m,
                flagged_fraction: f,
                shape_basis: ShapeBasis::Mass,
                aspect_ratio_spec: "5:1".into(),
                size_grouping: "plus_9.5mm".into(),
            });
        }

        let base_ext = evaluate_extensive_component_mass(
            QualMethodId::AstmC117,
            "oven_dry_short_ton",
            &ext_comps,
        )
        .unwrap();
        let base_clay = evaluate_extensive_clay_mass(
            QualMethodId::AstmC142MeasuredClay,
            "oven_dry_short_ton",
            &clay_comps,
        )
        .unwrap();
        let base_shape = evaluate_ratio_eligible_denominator(
            ShapeBasis::Mass,
            "5:1",
            "plus_9.5mm",
            &shape_comps,
        )
        .unwrap();

        // Bounds and cross-evaluator consistency.
        prop_assert!(base_ext.blend_fraction >= min_f && base_ext.blend_fraction <= max_f);
        prop_assert_eq!(base_ext.blend_fraction, base_clay.blend_clay_fraction);
        prop_assert_eq!(base_ext.blend_fraction, base_shape.blend_shape_fraction);

        // Permutation invariance (reversed order).
        let mut rev_ext = ext_comps.clone();
        rev_ext.reverse();
        let rev_ext_res = evaluate_extensive_component_mass(
            QualMethodId::AstmC117,
            "oven_dry_short_ton",
            &rev_ext,
        )
        .unwrap();
        prop_assert_eq!(rev_ext_res.blend_fraction, base_ext.blend_fraction);

        let mut rev_shape = shape_comps.clone();
        rev_shape.reverse();
        let rev_shape_res = evaluate_ratio_eligible_denominator(
            ShapeBasis::Mass,
            "5:1",
            "plus_9.5mm",
            &rev_shape,
        )
        .unwrap();
        prop_assert_eq!(rev_shape_res.blend_shape_fraction, base_shape.blend_shape_fraction);

        // Scale invariance (multiply all masses by positive integer `scale`).
        let sc = QualRatio::from_int(scale as i128);
        let scaled_ext: Vec<_> = ext_comps
            .iter()
            .map(|c| {
                let mut x = c.clone();
                x.dry_mass_st = x.dry_mass_st.checked_mul(sc).unwrap();
                x
            })
            .collect();
        let scaled_res = evaluate_extensive_component_mass(
            QualMethodId::AstmC117,
            "oven_dry_short_ton",
            &scaled_ext,
        )
        .unwrap();
        prop_assert_eq!(scaled_res.blend_fraction, base_ext.blend_fraction);

        // Component-split invariance: split component 0 into `split_pct%` and `(100 - split_pct)%`.
        let p1 = QualRatio::new(split_pct as i128, 100).unwrap();
        let p2 = QualRatio::one().checked_sub(p1).unwrap();
        let mut split_ext = Vec::with_capacity(n + 1);
        let mut c0a = ext_comps[0].clone();
        c0a.lot_id = "lot-0-a".into();
        c0a.dry_mass_st = ext_comps[0].dry_mass_st.checked_mul(p1).unwrap();
        let mut c0b = ext_comps[0].clone();
        c0b.lot_id = "lot-0-b".into();
        c0b.dry_mass_st = ext_comps[0].dry_mass_st.checked_mul(p2).unwrap();
        split_ext.push(c0a);
        split_ext.push(c0b);
        split_ext.extend_from_slice(&ext_comps[1..]);
        let split_res = evaluate_extensive_component_mass(
            QualMethodId::AstmC117,
            "oven_dry_short_ton",
            &split_ext,
        )
        .unwrap();
        prop_assert_eq!(split_res.blend_fraction, base_ext.blend_fraction);
    }

    /// (b) Displacement-volume specific gravity & absorption invariants across
    /// `G_sb,OD in [2.00, 3.20]`, `A in [0%, 10%]`, `m_od in [1, 10^6]`.
    #[test]
    fn prop_specific_gravity_identities_and_invariances(
        n in 2usize..=8,
        masses in prop::collection::vec(1u128..=1_000_000, 8),
        sg_hundredths in prop::collection::vec(200u128..=320, 8),
        abs_thousandths in prop::collection::vec(0u128..=100, 8),
        scale in 1u128..=40,
        split_pct in 1u128..=99,
    ) {
        let mut comps = Vec::with_capacity(n);
        let mut min_g = QualRatio::from_int(10);
        let mut max_g = QualRatio::zero();
        let mut min_a = QualRatio::one();
        let mut max_a = QualRatio::zero();

        for i in 0..n {
            let g = QualRatio::new(sg_hundredths[i] as i128, 100).unwrap();
            let a = QualRatio::new(abs_thousandths[i] as i128, 1_000).unwrap();
            if g < min_g { min_g = g; }
            if g > max_g { max_g = g; }
            if a < min_a { min_a = a; }
            if a > max_a { max_a = a; }
            comps.push(SgComponentInput {
                lot_id: format!("sg-{i}"),
                m_od_st: QualRatio::from_int(masses[i] as i128),
                g_sb_od: g,
                absorption: a,
            });
        }

        let base = evaluate_displacement_harmonic_sg(&comps).unwrap();
        prop_assert!(base.identity_holds);
        prop_assert!(base.od_le_ssd);
        prop_assert!(base.g_sb_od >= min_g && base.g_sb_od <= max_g);
        prop_assert!(base.blend_absorption >= min_a && base.blend_absorption <= max_a);

        // Permutation invariance.
        let mut rev = comps.clone();
        rev.reverse();
        let rev_res = evaluate_displacement_harmonic_sg(&rev).unwrap();
        prop_assert_eq!(rev_res.g_sb_od, base.g_sb_od);
        prop_assert_eq!(rev_res.g_sb_ssd, base.g_sb_ssd);
        prop_assert_eq!(rev_res.blend_absorption, base.blend_absorption);

        // Scale invariance.
        let sc = QualRatio::from_int(scale as i128);
        let scaled: Vec<_> = comps
            .iter()
            .map(|c| {
                let mut x = c.clone();
                x.m_od_st = x.m_od_st.checked_mul(sc).unwrap();
                x
            })
            .collect();
        let scaled_res = evaluate_displacement_harmonic_sg(&scaled).unwrap();
        prop_assert_eq!(scaled_res.g_sb_od, base.g_sb_od);
        prop_assert_eq!(scaled_res.g_sb_ssd, base.g_sb_ssd);
        prop_assert_eq!(scaled_res.blend_absorption, base.blend_absorption);

        // Component-split invariance.
        let p1 = QualRatio::new(split_pct as i128, 100).unwrap();
        let p2 = QualRatio::one().checked_sub(p1).unwrap();
        let mut split = Vec::with_capacity(n + 1);
        let mut c0a = comps[0].clone();
        c0a.lot_id = "sg-0-a".into();
        c0a.m_od_st = comps[0].m_od_st.checked_mul(p1).unwrap();
        let mut c0b = comps[0].clone();
        c0b.lot_id = "sg-0-b".into();
        c0b.m_od_st = comps[0].m_od_st.checked_mul(p2).unwrap();
        split.push(c0a);
        split.push(c0b);
        split.extend_from_slice(&comps[1..]);
        let split_res = evaluate_displacement_harmonic_sg(&split).unwrap();
        prop_assert_eq!(split_res.g_sb_od, base.g_sb_od);
        prop_assert_eq!(split_res.g_sb_ssd, base.g_sb_ssd);
        prop_assert_eq!(split_res.blend_absorption, base.blend_absorption);
    }

    /// (c) Every NonAdditivePropertyKind refuses multi-component averaging with FQUARRY-REF-115
    /// and a non-empty next_action; NonPlastic always refuses numeric coercion with FQUARRY-REF-116.
    #[test]
    fn prop_non_additive_properties_always_refuse_every_blend(
        n in 2usize..=8,
        masses in prop::collection::vec(1u128..=1_000_000, 8),
        vals in prop::collection::vec(1u128..=100, 8),
    ) {
        let comps: Vec<_> = (0..n)
            .map(|i| NonAdditiveComponentInput {
                lot_id: format!("na-{i}"),
                dry_mass_st: QualRatio::from_int(masses[i] as i128),
                observed_value: QualRatio::from_int(vals[i] as i128),
            })
            .collect();

        for prop_kind in NonAdditivePropertyKind::ALL {
            let err = evaluate_non_additive_blend(prop_kind, None, &comps).unwrap_err();
            prop_assert_eq!(err.code, FQUARRY_REF_115);
            prop_assert_eq!(err.exit_code, FQUARRY_REF_115_EXIT);
            prop_assert!(
                err.next_action
                    .as_deref()
                    .is_some_and(|s| !s.trim().is_empty())
            );
        }

        let np_err = coerce_plasticity_index_to_numeric(&PlasticityIndex::NonPlastic).unwrap_err();
        prop_assert_eq!(np_err.code, FQUARRY_REF_116);
        prop_assert_eq!(np_err.exit_code, FQUARRY_REF_116_EXIT);
    }

    /// (d) Synthetic catalogue table joins are invariant under Tables 1..=9 row permutation
    /// and appending arbitrary Table 10/11 rows, while preserving leading zeroes verbatim.
    #[test]
    fn prop_synthetic_catalog_join_permutation_and_table_10_11_invariance(
        n in 1usize..=6,
        codes in prop::collection::vec(0u32..=999, 6),
        tables in prop::collection::vec(1u8..=9, 6),
        stars in prop::collection::vec(any::<bool>(), 6),
        extra_t10_count in 0usize..=4,
    ) {
        let mut base_rows = Vec::with_capacity(n);
        for i in 0..n {
            let padded = format!("{:07}", codes[i]);
            let raw = if stars[i] { format!("{padded}*") } else { padded };
            base_rows.push(SyntheticCatalogRow {
                table_no: tables[i],
                source_code_raw: raw,
                source_name: format!("Pit {i}"),
                observed_value: Some(QualRatio::from_int((i + 1) as i128)),
            });
        }

        let joined_base = join_synthetic_catalog_tables(&base_rows);

        // Leading-zero keys always remain 7 characters long.
        for key in joined_base.keys() {
            prop_assert_eq!(key.len(), 7);
        }

        // Permutation invariance (reversed order).
        let mut rev = base_rows.clone();
        rev.reverse();
        prop_assert_eq!(join_synthetic_catalog_tables(&rev), joined_base.clone());

        // Appending Table 10/11 rows never alters the joined Tables 1..=9 output.
        let mut with_t10_11 = base_rows;
        for k in 0..extra_t10_count {
            with_t10_11.push(SyntheticCatalogRow {
                table_no: if k % 2 == 0 { 10 } else { 11 },
                source_code_raw: format!("{:07}", codes[k % n]),
                source_name: format!("Summary Row {k}"),
                observed_value: None,
            });
        }
        prop_assert_eq!(join_synthetic_catalog_tables(&with_t10_11), joined_base);
    }
}
