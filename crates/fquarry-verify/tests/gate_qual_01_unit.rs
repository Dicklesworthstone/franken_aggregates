#![forbid(unsafe_code)]
//! BD-021.07 (GATE-QUAL-01): the rules of `known_answers::qual` on small made-up examples. The gate's own cases run in
//! `crates/xtask/examples/qual_case.rs`.

use std::collections::BTreeMap;

use fquarry_verify::known_answers::qual::{
    Approval, ApprovalState, CatalogCard, Catalogue, CatalogueRow, Component, Criterion, Day,
    Limit, MixtureLaw, PlasticityIndex, Property, QualificationReceipt, Rating, Ratio, Refusal,
    Rule, SgNumeratorBasis, SourceList, SpecCheckOutcome, Stone, blend, difference,
    dry_weighted_ssd, gravity, same_method, spec_check, weighted,
};
use fquarry_wire::noclaim::{ALL_FLAG_NAMES, NoClaimFlags};
use serde_json::{Value, json};

fn n(text: &str) -> Ratio {
    text.parse().expect(text)
}

fn day(text: &str) -> Day {
    text.parse().expect(text)
}

fn rule<T>(done: Result<T, Refusal>) -> Option<Rule> {
    done.err().map(|refusal| refusal.rule)
}

fn lot(mass: &str, value: &str, method: &str) -> Component {
    Component {
        mass_st: n(mass),
        value: n(value),
        method: method.into(),
    }
}

#[test]
fn refusals_have_the_registered_codes_and_exits() {
    let rules = [
        Rule::Blend,
        Rule::Method,
        Rule::Approval,
        Rule::Criterion,
        Rule::Catalogue,
    ];
    assert_eq!(
        rules.map(|rule| (rule.code(), rule.exit())),
        [
            ("FQUARRY-REF-115", 3),
            ("FQUARRY-REF-116", 3),
            ("FQUARRY-REF-870", 3),
            ("FQUARRY-REF-871", 4),
            ("FQUARRY-REF-872", 3),
        ]
    );
}

#[test]
fn a_fraction_is_exact_or_absent() {
    for (text, lowest) in [
        ("60/1", "60"),
        ("6/4", "3/2"),
        ("6/-4", "-3/2"),
        ("0.52", "13/25"),
        ("0.034", "17/500"),
        ("-0.5", "-1/2"),
        ("0/7", "0"),
    ] {
        assert_eq!(n(text).to_string(), lowest);
    }
    for text in ["", ".", "x", "1/0", "1/", "/2", "1/2/3", "0.5.1", "1 /2"] {
        assert!(text.parse::<Ratio>().is_err(), "{text}");
    }
    let sorted = ["-3", "-1/2", "-1/3", "0", "1/3", "17/50", "1", "7/2", "4"];
    for (i, a) in sorted.iter().enumerate() {
        for (j, b) in sorted.iter().enumerate() {
            assert_eq!(n(a).cmp(&n(b)), i.cmp(&j), "{a} and {b}");
        }
    }
    let largest = Ratio::new(i128::MAX, 1).expect("whole");
    let nearly = Ratio::new(i128::MAX, i128::MAX - 1).expect("lowest terms");
    assert!(Ratio::ONE < nearly && nearly < n("1.1") && nearly < largest);
    assert_eq!(largest.plus(Ratio::ONE), None);
    assert_eq!(largest.times(n("2")), None);
    assert_eq!(largest.over(largest), Some(Ratio::ONE));
    assert_eq!(Ratio::ONE.over(Ratio::ZERO), None);
    assert_eq!(n("1/2").minus(n("1/3")), Some(n("1/6")));
}

#[test]
fn each_property_has_its_law() {
    let mut additive = Vec::new();
    for property in PROPERTIES {
        let lots = [lot("10", "1/2", "a test"), lot("30", "1/6", "a test")];
        match (property.law(), blend(property, &lots)) {
            (
                MixtureLaw::ExtensiveComponentMass | MixtureLaw::RatioWithEligibleDenominator,
                Ok(found),
            ) => {
                assert_eq!(
                    [found.part_st, found.mass_st, found.share].map(|part| part.to_string()),
                    ["10", "40", "1/4"]
                );
                additive.push(property);
            }
            (MixtureLaw::DisplacementHarmonicSg, Err(refusal)) => {
                assert_eq!(refusal.rule, Rule::Blend);
            }
            (MixtureLaw::NonAdditive, Err(refusal)) => {
                assert_eq!(refusal.rule, Rule::Blend);
                assert!(refusal.next.is_some() && !refusal.why.contains("1/4"));
            }
            (law, found) => panic!("{property:?} by {law:?}: {found:?}"),
        }
    }
    assert_eq!(
        additive,
        [
            Property::WashedFines,
            Property::MeasuredClay,
            Property::FlatOrElongated
        ]
    );
}

const PROPERTIES: [Property; 12] = [
    Property::WashedFines,
    Property::MeasuredClay,
    Property::FlatOrElongated,
    Property::SpecificGravity,
    Property::SandEquivalent,
    Property::PlasticityIndex,
    Property::MethyleneBlueValue,
    Property::OrganicImpurities,
    Property::LosAngeles,
    Property::SulfateSoundness,
    Property::MicroDeval,
    Property::AlkaliSilicaReactivity,
];

#[test]
fn only_shares_by_one_method_add_up() {
    let good = lot("10", "1/2", "C117");
    let shares = |other: Component| rule(blend(Property::WashedFines, &[good.clone(), other]));
    assert_eq!(shares(good.clone()), None);
    assert_eq!(shares(lot("10", "0", "C117")), None);
    assert_eq!(shares(lot("10", "1", "C117")), None);
    for bad in [
        lot("10", "1/2", "C136 dry"),
        lot("0", "1/2", "C117"),
        lot("-10", "1/2", "C117"),
        lot("10", "11/10", "C117"),
        lot("10", "-1/10", "C117"),
    ] {
        assert_eq!(shares(bad.clone()), Some(Rule::Blend), "{bad:?}");
    }
    assert_eq!(rule(blend(Property::WashedFines, &[])), Some(Rule::Blend));
    assert_eq!(weighted(&[]), None);
}

#[test]
fn non_plastic_is_no_number() {
    assert_eq!(
        rule(PlasticityIndex::NonPlastic.number()),
        Some(Rule::Method)
    );
    let measured = PlasticityIndex::Index(Ratio::ZERO);
    assert_eq!(measured.number(), Ok(Ratio::ZERO));
}

#[test]
fn a_gravity_keeps_the_basis_of_its_mass() {
    let stone = |mass, gravity, water| Stone {
        od_mass_st: n(mass),
        g_sb_od: n(gravity),
        absorption: n(water),
    };
    // Volumes of 4 and 4, and 1 st of water in the pores of 22 st.
    let stones = [stone("10", "5/2", "1/10"), stone("12", "3", "0")];
    let found = gravity(&stones).expect("two stones");
    assert_eq!(
        [
            found.displacement,
            found.absorption,
            found.g_sb_od,
            found.g_sb_ssd
        ]
        .map(|part| part.to_string()),
        ["8", "1/22", "11/4", "23/8"]
    );
    let (dry, saturated) = (SgNumeratorBasis::OvenDry, SgNumeratorBasis::Ssd);
    assert_eq!(found.accept(dry, n("11/4")), Ok(()));
    assert_eq!(found.accept(saturated, n("23/8")), Ok(()));
    assert_eq!(rule(found.accept(saturated, n("11/4"))), Some(Rule::Blend));
    assert_eq!(rule(found.accept(dry, n("23/8"))), Some(Rule::Blend));
    let harmonic = dry_weighted_ssd(&stones).expect("a number, but the wrong one");
    assert_eq!(harmonic, n("121/42"));
    assert_eq!(rule(found.accept(saturated, harmonic)), Some(Rule::Blend));

    for bad in [
        stone("0", "5/2", "0"),
        stone("10", "0", "0"),
        stone("10", "5/2", "-1/100"),
    ] {
        assert_eq!(rule(gravity(&[stones[0], bad])), Some(Rule::Blend));
    }
    assert_eq!(rule(gravity(&[])), Some(Rule::Blend));
}

#[test]
fn a_result_answers_only_for_its_own_method() {
    for (a, b) in [
        ("ASTM_C131", "ASTM_C535"),
        ("ASTM_C88_NA2SO4", "ASTM_C88_MGSO4"),
        ("ASTM_C1260", "ASTM_C1293"),
    ] {
        assert_eq!(same_method(a, a), Ok(()));
        assert_eq!(rule(same_method(a, b)), Some(Rule::Method));
        assert_eq!(rule(same_method(b, a)), Some(Rule::Method));
    }
}

#[test]
fn a_criterion_passes_fails_or_stays_open() {
    let criterion = |property: &str, limit| Criterion {
        property: property.into(),
        limit,
    };
    let criteria = [
        criterion("wear", Limit::AtMost(n("30"))),
        criterion("degradation", Limit::AtLeast(n("30"))),
    ];
    let check = |observed: &[(&str, &str)]| {
        let observed = observed
            .iter()
            .map(|(name, value)| ((*name).into(), n(value)));
        spec_check(&criteria, &observed.collect()).expect("small numbers")
    };
    let both = check(&[("wear", "30"), ("degradation", "81")]);
    let margin_by_criterion = BTreeMap::from([
        ("wear".into(), Ratio::ZERO),
        ("degradation".into(), n("51")),
    ]);
    assert_eq!(
        both,
        SpecCheckOutcome::Pass {
            margin_by_criterion
        }
    );
    assert_eq!(both.decided(), Ok(true));

    let breached = check(&[("wear", "30.1"), ("degradation", "29.9")]);
    assert_eq!(
        breached,
        SpecCheckOutcome::Fail {
            breached: vec!["wear".into(), "degradation".into()]
        }
    );
    assert_eq!(breached.decided(), Ok(false));

    let open = check(&[("wear", "12")]);
    let gaps = vec!["degradation".into()];
    assert_eq!(open, SpecCheckOutcome::Indeterminate { gaps });
    let refusal = open.decided().expect_err("open");
    assert_eq!(refusal.rule, Rule::Criterion);
    assert!(refusal.next.is_some());
    // A breach decides, whatever else is open.
    assert_eq!(check(&[("wear", "31")]).decided(), Ok(false));
    // Nothing asked is nothing passed.
    let nothing = spec_check(&[], &BTreeMap::new()).expect("nothing to add");
    assert_eq!(rule(nothing.decided()), Some(Rule::Criterion));

    let written = json!({"property": "wear", "limit": {"at_most": "30"}});
    let read: Criterion = serde_json::from_value(written).expect("a criterion");
    assert_eq!(read, criteria[0]);
}

#[test]
fn an_approval_holds_from_its_test_to_its_last_day() {
    let approval = |state| Approval {
        state,
        tested_on: day("2025-08-20"),
        expires_on: day("2026-08-20"),
    };
    let qualified = approval(ApprovalState::Qualified);
    for (shipped, refused) in [
        ("2025-08-19", Some(Rule::Approval)),
        ("2025-08-20", None),
        ("2026-08-20", None),
        ("2026-08-21", Some(Rule::Approval)),
        ("2027-01-01", Some(Rule::Approval)),
    ] {
        assert_eq!(rule(qualified.covers(day(shipped))), refused, "{shipped}");
    }
    let (in_time, late) = (day("2026-01-31"), day("2026-08-21"));
    for (state, refused, afterwards) in [
        (
            ApprovalState::Suspended,
            Rule::Approval,
            ApprovalState::Suspended,
        ),
        (
            ApprovalState::Expired,
            Rule::Approval,
            ApprovalState::Expired,
        ),
        (
            ApprovalState::ConditionalProjectTest,
            Rule::Criterion,
            ApprovalState::Expired,
        ),
        (
            ApprovalState::EnvironmentalClearedOnly,
            Rule::Method,
            ApprovalState::EnvironmentalClearedOnly,
        ),
        (
            ApprovalState::DirectoryOnly,
            Rule::Method,
            ApprovalState::DirectoryOnly,
        ),
    ] {
        assert_eq!(rule(approval(state).covers(in_time)), Some(refused));
        assert_eq!(approval(state).state_on(in_time), state);
        assert_eq!(approval(state).state_on(late), afterwards);
    }
}

#[test]
fn a_day_is_written_in_one_way() {
    assert_eq!(day("2026-08-20").to_string(), "2026-08-20");
    for text in [
        "2026-8-20",
        "2026-13-01",
        "2026-00-01",
        "2026-08-32",
        "2026-08",
        "2026-08-20-1",
        "08/20/2026",
        "+026-08-20",
    ] {
        assert!(text.parse::<Day>().is_err(), "{text}");
    }
}

#[test]
fn a_list_admits_only_what_it_is() {
    let states = [
        (SourceList::ApprovedProducts, ApprovalState::Qualified),
        (
            SourceList::EnvironmentalClearance,
            ApprovalState::EnvironmentalClearedOnly,
        ),
        (SourceList::Directory, ApprovalState::DirectoryOnly),
    ];
    for (list, is) in states {
        assert_eq!(list.state(), is);
        for (_, claimed) in states {
            let refused = (claimed != is).then_some(Rule::Method);
            assert_eq!(rule(list.admit(claimed)), refused, "{list:?} {claimed:?}");
        }
    }
}

fn row(table: Option<&str>, producer: &str, materials: &[&str], cells: &[&str]) -> CatalogueRow {
    CatalogueRow {
        table_id: table.map(Into::into),
        producer_code: producer.into(),
        material_codes: materials.iter().map(|code| (*code).into()).collect(),
        ratings: cells.iter().map(|cell| Rating::new(cell)).collect(),
    }
}

fn catalogue(program: &str, rows: Vec<CatalogueRow>) -> Catalogue {
    Catalogue {
        issuer: "an agency".into(),
        agency_catalog_program: program.into(),
        method_edition: "2026-06-30".into(),
        columns: vec!["WEAR".into(), "RESIDUE".into()],
        rows,
    }
}

#[test]
fn two_programs_are_compared_key_by_key() {
    let concrete = catalogue(
        "concrete",
        vec![
            row(Some("1"), "0012", &["01", "02"], &["10*", "5"]),
            row(Some("1"), "12", &["01"], &["10", "7"]),
            row(Some("2"), "0013", &["01"], &["10", "5"]),
            row(Some("2"), "0014", &["01"], &["1", "1"]),
        ],
    );
    let asphalt = catalogue(
        "asphalt",
        vec![
            row(Some("1"), "0012", &["01"], &["10", "05"]),
            row(Some("1"), "12", &["01"], &["10", "-"]),
            row(Some("1"), "0013", &["01"], &["11", "5*"]),
        ],
    );
    let columns = [(0, 0), (1, 1)];
    let (left, right) = (concrete.keyed(), asphalt.keyed());
    let found = difference(&left.expect("keys"), &right.expect("keys"), &columns);
    // The asterisk is no part of a number, `05` is 5, and a cell without a number is neither equal nor different.
    assert_eq!((found.keys, found.any), (3, 1));
    assert_eq!(found.by_column, [1, 0]);
    assert_eq!(found.equal, ["0012/01"]);

    // Two equal numbers stay two claims.
    let (ours, rating) = concrete.card("0012", "01", "WEAR").expect("printed");
    assert_eq!(rating.printed, "10");
    let ours = ours.identity().expect("complete");
    let (theirs, _) = asphalt.card("0012", "01", "WEAR").expect("printed");
    let theirs = theirs.identity().expect("complete");
    assert_ne!(ours, theirs);
    assert!(ours.project_testing_flagged && !theirs.project_testing_flagged);
    assert_eq!(concrete.rating(&ours), Ok(rating));
    assert_eq!(rule(concrete.rating(&theirs)), Some(Rule::Catalogue));
    // The other rating of the same row has no asterisk.
    let (plain, _) = concrete.card("0012", "01", "RESIDUE").expect("printed");
    assert_eq!(plain.project_testing_flagged, Some(false));
    // Codes are strings, and a column has to exist.
    for (producer, material, column) in [
        ("12", "02", "WEAR"),
        ("0012", "1", "WEAR"),
        ("0012", "01", "GRIT"),
    ] {
        let card = concrete.card(producer, material, column);
        assert_eq!(rule(card), Some(Rule::Catalogue));
    }
}

#[test]
fn a_key_has_one_row_of_a_known_table() {
    let first = row(Some("1"), "0012", &["01"], &["10", "5"]);
    let elsewhere = row(Some("11"), "0012", &["01"], &["20", "6"]);
    let mixed = catalogue("asphalt", vec![first.clone(), elsewhere.clone()]);
    assert_eq!(rule(mixed.keyed()), Some(Rule::Catalogue));
    assert_eq!(mixed.last_row_wins()[&("0012", "01")], &elsewhere);
    let chosen = mixed.only(1..=9);
    assert_eq!(chosen.keyed().expect("one row")[&("0012", "01")], &first);
    for bad in [
        row(None, "0013", &["01"], &["10", "5"]),
        row(Some("1"), "0013", &["01"], &["10"]),
        row(Some("1"), "0013", &["01", "01"], &["10", "5"]),
    ] {
        let rows = vec![first.clone(), bad];
        assert_eq!(
            rule(catalogue("asphalt", rows).keyed()),
            Some(Rule::Catalogue)
        );
    }
}

#[test]
fn a_card_without_one_part_of_its_name_is_refused() {
    let rows = vec![row(Some("1"), "0012", &["01"], &["10*", "5"])];
    let printed = catalogue("concrete", rows);
    let (card, _) = printed.card("0012", "01", "WEAR").expect("printed");
    assert!(card.clone().identity().is_ok());
    type Loss = fn(&mut CatalogCard);
    let losses: [(&str, Loss); 5] = [
        ("no program", |card| card.agency_catalog_program = None),
        ("no table", |card| card.table_id = None),
        ("no column", |card| card.column_id = None),
        ("no edition", |card| card.method_edition = None),
        ("no flag", |card| card.project_testing_flagged = None),
    ];
    for (why, lose) in losses {
        let mut card = card.clone();
        lose(&mut card);
        let refusal = card.identity().expect_err(why);
        assert_eq!((refusal.rule, refusal.why.as_str()), (Rule::Catalogue, why));
    }
}

#[test]
fn a_receipt_claims_nothing() {
    let receipt = QualificationReceipt {
        case: "a case".into(),
        synthetic: true,
        refusal_code: None,
        no_claim: NoClaimFlags::FALSE,
    };
    assert_eq!(std::mem::size_of_val(&receipt.no_claim), 0);
    let wire = serde_json::to_value(&receipt).expect("a receipt");
    let read = serde_json::from_value::<QualificationReceipt>(wire.clone());
    assert_eq!(read.expect("the same receipt"), receipt);
    for name in ALL_FLAG_NAMES {
        assert_eq!(wire["no_claim"][name], Value::Bool(false));
        let mut claim = wire.clone();
        claim["no_claim"][name] = Value::Bool(true);
        assert!(serde_json::from_value::<QualificationReceipt>(claim).is_err());
    }
    let mut more = wire;
    more["qualified"] = Value::Bool(true);
    assert!(serde_json::from_value::<QualificationReceipt>(more).is_err());
}
