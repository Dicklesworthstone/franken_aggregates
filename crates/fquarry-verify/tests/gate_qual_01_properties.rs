#![forbid(unsafe_code)]
//! BD-021.07 (GATE-QUAL-01): what has to hold for every blend and every catalogue (INV-QUAL-2 and -3, §40.4 V3). That a
//! receipt can claim nothing (INV-QUAL-4) has only one value to try, in `gate_qual_01_unit.rs`.

use std::collections::BTreeMap;

use fquarry_verify::known_answers::qual::{
    Catalogue, CatalogueRow, Component, MixtureLaw, Property, Rating, Ratio, Rule, Stone, blend,
    difference, gravity,
};
use proptest::prelude::*;

fn ratio(num: u32, den: u32) -> Ratio {
    Ratio::new(num.into(), den.into()).expect("a fraction")
}

/// 2 to 8 lots of 1 to a million dry st with a share between 0 and 1.
fn lots() -> impl Strategy<Value = Vec<Component>> {
    let lot = (1..=1_000_000u32, 0..=10_000u32).prop_map(|(mass, share)| Component {
        mass_st: ratio(mass, 1),
        value: ratio(share, 10_000),
        method: "a test".into(),
    });
    prop::collection::vec(lot, 2..=8)
}

/// 2 to 8 stones with a dry gravity of 2.0 to 3.2 and an absorption of up to 10 %.
fn stones() -> impl Strategy<Value = Vec<Stone>> {
    let stone = (1..=1_000_000u32, 200..=320u32, 0..=1_000u32).prop_map(|(mass, g, water)| Stone {
        od_mass_st: ratio(mass, 1),
        g_sb_od: ratio(g, 100),
        absorption: ratio(water, 10_000),
    });
    prop::collection::vec(stone, 2..=8)
}

fn shuffled<T: Clone + std::fmt::Debug + 'static>(
    all: impl Strategy<Value = Vec<T>>,
) -> impl Strategy<Value = (Vec<T>, Vec<T>)> {
    all.prop_flat_map(|all| (Just(all.clone()), Just(all).prop_shuffle()))
}

proptest! {
    #[test]
    fn a_share_is_a_mean_of_its_parts(
        (lots, other_order) in shuffled(lots()),
        scale in (1..=1_000u32, 1..=1_000u32),
        split in (any::<prop::sample::Index>(), 1..=99u32),
    ) {
        for property in [Property::WashedFines, Property::MeasuredClay, Property::FlatOrElongated] {
            let whole = blend(property, &lots).expect("shares by one method");
            prop_assert_eq!(&blend(property, &other_order).expect("the same lots"), &whole);

            let values = lots.iter().map(|lot| lot.value);
            prop_assert!(values.clone().min() <= Some(whole.share));
            prop_assert!(Some(whole.share) <= values.max());

            let mut larger = lots.clone();
            for lot in &mut larger {
                lot.mass_st = lot.mass_st.times(ratio(scale.0, scale.1)).expect("small");
            }
            prop_assert_eq!(blend(property, &larger).expect("shares").share, whole.share);

            // One lot in two parts of the same material.
            let mut apart = lots.clone();
            let lot = &mut apart[split.0.index(lots.len())];
            let (mass, mut rest) = (lot.mass_st, lot.clone());
            lot.mass_st = mass.times(ratio(split.1, 100)).expect("small");
            rest.mass_st = mass.minus(lot.mass_st).expect("small");
            apart.push(rest);
            prop_assert_eq!(&blend(property, &apart).expect("the same lots"), &whole);
        }
    }

    #[test]
    fn a_saturated_stone_is_never_lighter(
        (stones, other_order) in shuffled(stones()),
        scale in 1..=1_000u32,
        split in (any::<prop::sample::Index>(), 1..=99u32),
    ) {
        let whole = gravity(&stones).expect("stones");
        prop_assert!(whole.g_sb_od <= whole.g_sb_ssd);
        let wet = Ratio::ONE.plus(whole.absorption).and_then(|one| one.times(whole.g_sb_od));
        prop_assert_eq!(wet, Some(whole.g_sb_ssd));
        prop_assert_eq!(&gravity(&other_order).expect("the same stones"), &whole);

        let gravities = stones.iter().map(|stone| stone.g_sb_od);
        prop_assert!(gravities.clone().min() <= Some(whole.g_sb_od));
        prop_assert!(Some(whole.g_sb_od) <= gravities.max());

        let mut larger = stones.clone();
        for stone in &mut larger {
            stone.od_mass_st = stone.od_mass_st.times(ratio(scale, 1)).expect("small");
        }
        let larger = gravity(&larger).expect("stones");
        prop_assert_eq!(
            (larger.g_sb_od, larger.g_sb_ssd, larger.absorption),
            (whole.g_sb_od, whole.g_sb_ssd, whole.absorption)
        );

        let mut apart = stones.clone();
        let stone = &mut apart[split.0.index(stones.len())];
        let (mass, mut rest) = (stone.od_mass_st, *stone);
        stone.od_mass_st = mass.times(ratio(split.1, 100)).expect("small");
        rest.od_mass_st = mass.minus(stone.od_mass_st).expect("small");
        apart.push(rest);
        prop_assert_eq!(&gravity(&apart).expect("the same stones"), &whole);
    }

    #[test]
    fn an_index_never_blends(lots in lots()) {
        for property in [
            Property::SandEquivalent,
            Property::PlasticityIndex,
            Property::MethyleneBlueValue,
            Property::OrganicImpurities,
            Property::LosAngeles,
            Property::SulfateSoundness,
            Property::MicroDeval,
            Property::AlkaliSilicaReactivity,
        ] {
            prop_assert_eq!(property.law(), MixtureLaw::NonAdditive);
            let refusal = blend(property, &lots).expect_err("no law");
            prop_assert_eq!(refusal.rule, Rule::Blend);
            prop_assert!(refusal.next.is_some());
        }
    }

    #[test]
    fn a_comparison_knows_its_tables(
        concrete in printed(),
        (asphalt, other_order) in shuffled(printed().prop_map(|catalogue| catalogue.rows)),
        elsewhere in prop::collection::vec((10..=11u32, key(), ratings()), 0..6),
    ) {
        let compare = |asphalt: &Catalogue| {
            let tables = asphalt.only(1..=9);
            let keyed = tables.keyed().expect("one row for each key");
            let columns = [(0, 0), (1, 1)];
            difference(&concrete.keyed().expect("one row for each key"), &keyed, &columns)
        };
        let given = compare(&catalogue(asphalt));
        let mut mixed = other_order;
        for (at, (table, key, ratings)) in elsewhere.into_iter().enumerate() {
            let at = at * 2 % (mixed.len() + 1);
            mixed.insert(at, row(table, key, ratings));
        }
        prop_assert_eq!(compare(&catalogue(mixed)), given);
    }

    #[test]
    fn a_claim_finds_its_own_rating_only(ours in printed(), other in "[a-z]{1,8}") {
        for (producer, material) in ours.keyed().expect("one row for each key").into_keys() {
            for column in &ours.columns {
                let (card, rating) = ours.card(producer, material, column).expect("printed");
                let claim = card.identity().expect("complete");
                prop_assert_eq!(ours.rating(&claim), Ok(rating));
                let mut changed = [(); 5].map(|()| claim.clone());
                changed[0].issuer += &other;
                changed[1].agency_catalog_program += &other;
                changed[2].table_id += &other;
                changed[3].method_edition += &other;
                changed[4].project_testing_flagged ^= true;
                for claim in changed {
                    let refusal = ours.rating(&claim).expect_err("not printed like that");
                    prop_assert_eq!(refusal.rule, Rule::Catalogue);
                }
            }
        }
    }
}

type Key = (u8, u8);

/// Few codes, so that catalogues meet. The codes `012` and `12` are two producers.
fn key() -> impl Strategy<Value = Key> {
    (0..6u8, 0..3u8)
}

fn ratings() -> impl Strategy<Value = [(u8, bool); 2]> {
    [(0..4u8, any::<bool>()), (0..4u8, any::<bool>())]
}

fn row(table: u32, (producer, material): Key, ratings: [(u8, bool); 2]) -> CatalogueRow {
    CatalogueRow {
        table_id: Some(table.to_string()),
        producer_code: ["012", "12", "013", "13", "014", "14"][usize::from(producer)].into(),
        material_codes: vec![format!("{material:03}")],
        ratings: ratings
            .map(|(number, flagged)| Rating {
                printed: number.to_string(),
                project_testing_flagged: flagged,
            })
            .into(),
    }
}

fn catalogue(rows: Vec<CatalogueRow>) -> Catalogue {
    Catalogue {
        issuer: "an agency".into(),
        agency_catalog_program: "a program".into(),
        method_edition: "2026-06-30".into(),
        columns: vec!["WEAR".into(), "RESIDUE".into()],
        rows,
    }
}

/// A catalogue with one row for each of its keys, in Tables 1 to 9.
fn printed() -> impl Strategy<Value = Catalogue> {
    let rows = prop::collection::btree_map(key(), (1..=9u32, ratings()), 0..12);
    rows.prop_map(|rows: BTreeMap<Key, _>| {
        let rows = rows.into_iter();
        catalogue(
            rows.map(|(key, (table, ratings))| row(table, key, ratings))
                .collect(),
        )
    })
}
