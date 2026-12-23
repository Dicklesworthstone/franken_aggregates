//! BD-021.08 (GATE-MATDB-01): the reader of FrankenSim's compiled packs, on the packs that `derive_stages.py` predicts
//! from the sources, and on made-up catalogues. `crates/xtask/examples/matdb_case.rs` runs the pinned compiler itself.

use std::collections::BTreeMap;
use std::path::Path;

use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::matdb::{
    AggdbBundleManifest, AggdbReadReceipt, Answer, Bound, BundleParts, CatalogClaimIdentity,
    Catalogue, CellRecord, Claim, ClaimRecord, ConstitutiveRecord, Conversion, Evidence, Field,
    Head, Id, Interval, MaterialPack, MaterialRecords, ModelPack, Observation, PackFacts, Profile,
    Provenance, Refusal, Rule, Selector, SelectorIndex, classify,
};
use fquarry_verify::oracles::pin_build::FRANKENSIM_PIN_COMMIT;
use fquarry_verify::plan_evidence::{EvidenceStatus, SourcePin};
use fquarry_wire::WireDigest;
use fquarry_wire::hex::{decode_hex, encode_hex};
use proptest::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

// Worked out by `matdb_01` in derive_stages.py; `stage.json` registers them.
const MATERIAL: &str = "ef82350194d78d807f63515b578cb2509e891396e26961bbedb11eb07e8cbd2b";
const CONSTITUTIVE: &str = "fed1e9f46179a20a1086ad14b6b4c2c03c02fc3f68a47168672ebb682b327e83";
const BRSQC: &str = "773e286d6f99e9af4c554bdc9bac3e6cbaf976b56f890314f4870259a792870c";
const CRSQC: &str = "57459e1b20bf86728e7947cb04681d6f0a1b31a65bb7489b2fbbbd0bb6f40729";
const MODEL: &str = "fc0310989851cae20e9dd32434b2f4e25ea6bb8b845ba559995102be205a19d0";

const NATIVE: &str = "org.frankensim.fs-matdb";
const TEMPERATURE: [u8; 12] = [1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1];

fn given(name: &str) -> Vec<u8> {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/known_answers/gate-matdb-01"
    );
    std::fs::read(Path::new(folder).join(name)).expect(name)
}

fn records<T: DeserializeOwned>(name: &str) -> T {
    serde_json::from_slice(&given(name)).expect(name)
}

fn pack(name: &str) -> Vec<u8> {
    let packs: BTreeMap<String, String> = records("expected_packs.json");
    decode_hex(&packs[name]).expect("hex")
}

fn material() -> MaterialPack {
    MaterialPack::read(MATERIAL, &pack("material")).expect("the predicted pack")
}

fn catalogue() -> Catalogue {
    Catalogue::open(material(), records("material_records.json")).expect("its records")
}

fn models() -> ModelPack {
    ModelPack::read(CONSTITUTIVE, &pack("constitutive")).expect("the predicted pack")
}

fn law() -> ConstitutiveRecord {
    records("constitutive_records.json")
}

fn bundle() -> WireDigest {
    blake3_wire_digest(b"a bundle")
}

fn rule<T>(done: Result<T, Refusal>) -> Option<Rule> {
    done.err().map(|refusal| refusal.rule)
}

#[test]
fn refusals_have_the_registered_codes_and_exits() {
    let rules = [
        Rule::Profile,
        Rule::Selector,
        Rule::Unit,
        Rule::Ceiling,
        Rule::Parity,
    ];
    assert_eq!(
        rules.map(|rule| (rule.code(), rule.exit())),
        [
            ("FQUARRY-REF-873", 3),
            ("FQUARRY-REF-872", 3),
            ("FQUARRY-REF-204", 3),
            ("FQUARRY-REF-210", 3),
            ("FQUARRY-REF-233", 8),
        ]
    );
}

#[test]
fn a_manifest_has_one_version_one_profile_and_permission() {
    let manifest = |version: &str, policy: &str, profiles: &[&str]| {
        let mut text = format!("frankensim.matdb-manifest.v{version}\npack_id\tp\n{policy}");
        for profile in profiles {
            text += &format!("source\t{profile}\tfile.tsv\t{profile}\n");
        }
        text
    };
    let permitted = "redistribution\tpermitted\tterms\n";
    let (material, law) = ("material-tsv-v1", "constitutive-v1");
    for version in 1..=9 {
        let read =
            |profiles: &[&str]| classify(&manifest(&version.to_string(), permitted, profiles));
        assert_eq!(read(&[material]), Ok((version, Profile::Material)));
        assert_eq!(
            read(&[material, material]),
            Ok((version, Profile::Material))
        );
        if version == 1 {
            assert_eq!(read(&[law]), Ok((1, Profile::Constitutive)));
        } else {
            assert_eq!(rule(read(&[law])), Some(Rule::Profile), "v{version}");
        }
        for refused in [&[material, law][..], &[law, material], &["nasa9-v1"], &[]] {
            assert_eq!(
                rule(read(refused)),
                Some(Rule::Profile),
                "v{version} {refused:?}"
            );
        }
    }
    for version in ["0", "10", "01", "", "3 ", "three"] {
        let read = classify(&manifest(version, permitted, &[material]));
        assert_eq!(rule(read), Some(Rule::Profile), "v{version}");
    }
    for policy in [
        "",
        "redistribution\twithheld\tterms\n",
        &permitted.repeat(2),
    ] {
        let read = classify(&manifest("3", policy, &[material]));
        assert_eq!(rule(read), Some(Rule::Profile), "{policy}");
    }
    let text = |name| String::from_utf8(given(name)).expect("text");
    assert_eq!(
        classify(&text("material/manifest.tsv")),
        Ok((3, Profile::Material))
    );
    assert_eq!(
        classify(&text("constitutive/manifest.tsv")),
        Ok((1, Profile::Constitutive))
    );
}

#[test]
fn the_predicted_packs_have_the_registered_identities() {
    let (pack, models) = (material(), models());
    assert_eq!((pack.head.schema, models.head.schema), (3, 1));
    assert_eq!(pack.head.digest.as_str(), MATERIAL);
    assert_eq!(models.head.digest.as_str(), CONSTITUTIVE);
    let claims: Vec<_> = pack
        .claims
        .iter()
        .map(|claim| encode_hex(&claim.id))
        .collect();
    assert_eq!(claims, [CRSQC, BRSQC]);
    let ids: Vec<_> = models
        .models
        .iter()
        .map(|model| encode_hex(&model.id))
        .collect();
    assert_eq!(ids, [MODEL]);
}

/// One changed bit is refused even when the pack is then called by the identity of its changed bytes. The one part that
/// no record covers is the identity of the compiler's whole input, 32 bytes in the head.
#[test]
fn a_reader_notices_every_changed_byte() {
    let after = |bytes: &[u8], texts: usize| {
        (0..texts).fold(12, |at, _| {
            let length: [u8; 4] = bytes[at..at + 4].try_into().expect("four bytes");
            at + 4 + u32::from_le_bytes(length) as usize
        })
    };
    let named = |domain: &str, bytes: &[u8]| {
        encode_hex(&blake3::derive_key(&format!("{NATIVE}.{domain}"), bytes))
    };
    let bytes = pack("material");
    assert_eq!(named("normalized-pack.v3", &bytes), MATERIAL);
    let envelope = after(&bytes, 2)..after(&bytes, 2) + 32;
    for at in 0..bytes.len() {
        let mut changed = bytes.clone();
        changed[at] ^= 1;
        assert_eq!(
            rule(MaterialPack::read(MATERIAL, &changed)),
            Some(Rule::Parity)
        );
        let read = MaterialPack::read(&named("normalized-pack.v3", &changed), &changed)
            .and_then(|pack| Catalogue::open(pack, records("material_records.json")));
        assert_eq!(read.is_ok(), envelope.contains(&at), "byte {at}");
    }
    let bytes = pack("constitutive");
    assert_eq!(named("normalized-model-pack.v1", &bytes), CONSTITUTIVE);
    let envelope = after(&bytes, 2)..after(&bytes, 2) + 32;
    for at in 0..bytes.len() {
        let mut changed = bytes.clone();
        changed[at] ^= 1;
        assert_eq!(
            rule(ModelPack::read(CONSTITUTIVE, &changed)),
            Some(Rule::Parity)
        );
        let read = ModelPack::read(&named("normalized-model-pack.v1", &changed), &changed)
            .and_then(|pack| law().read(&pack, &bundle()));
        assert_eq!(read.is_ok(), envelope.contains(&at), "byte {at}");
    }
}

#[test]
fn a_pack_is_whole_and_named_by_its_whole_digest() {
    let bytes = pack("material");
    for length in 0..bytes.len() {
        let read = MaterialPack::read(
            &encode_hex(&blake3::derive_key(
                &format!("{NATIVE}.normalized-pack.v3"),
                &bytes[..length],
            )),
            &bytes[..length],
        );
        assert_eq!(rule(read), Some(Rule::Parity), "{length} bytes");
    }
    let longer = [bytes.as_slice(), &[0]].concat();
    let digest = blake3::derive_key(&format!("{NATIVE}.normalized-pack.v3"), &longer);
    assert_eq!(
        rule(MaterialPack::read(&encode_hex(&digest), &longer)),
        Some(Rule::Parity)
    );
    for prefix in [0, 16, 63] {
        let read = MaterialPack::read(&MATERIAL[..prefix], &bytes);
        assert_eq!(rule(read), Some(Rule::Parity), "{prefix} digits");
    }
    // Neither format is the other.
    assert!(ModelPack::read(MATERIAL, &bytes).is_err());
    assert!(MaterialPack::read(CONSTITUTIVE, &pack("constitutive")).is_err());
}

#[test]
fn each_program_has_its_own_value_and_flag() {
    let catalogue = catalogue();
    let entries = catalogue.index.entries();
    assert_eq!(entries.len(), 2);
    let expected = [
        ("BRSQC", "31", 0x3fd3_d70a_3d70_a3d7_u64, true, BRSQC),
        ("CRSQC", "12", 0x3fbe_b851_eb85_1eb8, false, CRSQC),
    ];
    for (entry, (program, reported, bits, flag, claim)) in entries.iter().zip(expected) {
        assert_eq!(entry.pack.as_str(), MATERIAL);
        assert_eq!(entry.claim.as_str(), claim);
        let selector = Selector::of(&entry.identity, &entry.property);
        assert_eq!(selector.agency_catalog_program, program);
        let answer = catalogue.read(&selector, &bundle()).expect("a number");
        assert_eq!(
            (answer.reported.as_str(), answer.unit.as_str()),
            (reported, "%")
        );
        assert_eq!(answer.value.to_bits(), bits);
        assert_eq!(answer.dims, [0; 6]);
        assert_eq!(answer.evidence, Evidence::Estimated);
        assert_eq!(answer.receipt.claim.as_str(), claim);
        assert_eq!(answer.receipt.bundle, bundle());
        let identity = answer.identity.expect("a catalogue cell");
        assert_eq!(identity.project_testing_flagged, flag);
        assert_eq!(
            (
                identity.producer_code.as_str(),
                identity.material_code.as_str()
            ),
            ("0050317", "018")
        );
    }
    // 13.75 kWh/Mg are 49 500 J/kg.
    let answer = law().read(&models(), &bundle()).expect("a number");
    assert_eq!(answer.value.to_bits(), 49_500.0_f64.to_bits());
    assert_eq!(answer.dims, [2, 0, -2, 0, 0, 0]);
    assert_eq!(answer.evidence, Evidence::Estimated);
    assert_eq!(answer.receipt.claim.as_str(), MODEL);
}

#[test]
fn a_query_names_every_field_of_an_existing_key() {
    let catalogue = catalogue();
    let selector = catalogue.given.records[0].selector();
    let query = json!(selector);
    assert_eq!(Selector::from_json(&query), Ok(selector.clone()));
    for field in query.as_object().expect("an object").keys() {
        let mut other = query.clone();
        other[field] = json!("another");
        let read = Selector::from_json(&other).and_then(|one| catalogue.read(&one, &bundle()));
        assert_eq!(rule(read), Some(Rule::Selector), "{field}");
    }
    // The codes are texts: 0050317 is not 50317.
    for (field, code) in [
        ("producer_code", json!("50317")),
        ("material_code", json!(18)),
    ] {
        let mut other = query.clone();
        other[field] = code;
        let read = Selector::from_json(&other).and_then(|one| catalogue.read(&one, &bundle()));
        assert_eq!(rule(read), Some(Rule::Selector), "{field}");
    }
    let mut more = query;
    more["row"] = json!(1);
    assert_eq!(rule(Selector::from_json(&more)), Some(Rule::Selector));
}

#[test]
fn an_index_has_one_existing_claim_for_each_key() {
    let whole = catalogue();
    let entries = whole.index.entries().to_vec();
    let mut twice = entries.clone();
    twice.push(entries[0].clone());
    assert_eq!(rule(SelectorIndex::new(twice)), Some(Rule::Selector));
    for change in [
        |identity: &mut CatalogClaimIdentity| identity.project_testing_flagged ^= true,
        |identity: &mut CatalogClaimIdentity| identity.valid_until = Some("2027-06-30".into()),
    ] {
        let mut ambiguous = entries.clone();
        let mut other = entries[0].clone();
        change(&mut other.identity);
        ambiguous.push(other);
        assert_eq!(rule(SelectorIndex::new(ambiguous)), Some(Rule::Selector));
    }

    let read = |entries: Vec<_>| {
        let changed = Catalogue {
            index: SelectorIndex::new(entries).expect("two keys"),
            ..whole.clone()
        };
        let selectors = whole.given.records[..2].iter().map(CellRecord::selector);
        selectors
            .map(|selector| rule(changed.read(&selector, &bundle())))
            .collect::<Vec<_>>()
    };
    assert_eq!(read(entries.clone()), [None, None]);
    let mut swapped = entries.clone();
    let [first, second] = swapped.as_mut_slice() else {
        panic!("two entries");
    };
    std::mem::swap(&mut first.claim, &mut second.claim);
    assert_eq!(read(swapped), [Some(Rule::Selector); 2]);
    let mut dangling = entries.clone();
    dangling[0].claim = blake3_wire_digest(b"no claim");
    assert_eq!(read(dangling), [Some(Rule::Selector), None]);
    let mut elsewhere = entries;
    elsewhere[1].pack = blake3_wire_digest(b"another pack");
    assert_eq!(read(elsewhere), [None, Some(Rule::Selector)]);
}

/// `31.0` is the same number as `31`, but not what the catalogue says.
#[test]
fn a_record_that_differs_from_its_claim_opens_nothing() {
    let open = |change: fn(&mut MaterialRecords)| {
        let mut given: MaterialRecords = records("material_records.json");
        change(&mut given);
        rule(Catalogue::open(material(), given))
    };
    fn claim(given: &mut MaterialRecords) -> &mut ClaimRecord {
        given.records[0].claim.as_mut().expect("a claim")
    }
    assert_eq!(open(|_| ()), None);
    let changes: [fn(&mut MaterialRecords); 13] = [
        |given| given.records[0].reported = "30".into(),
        |given| given.records[0].reported = "31.0".into(),
        |given| given.records[0].unit = Some("K".into()),
        |given| given.records[0].unit = Some("percent".into()),
        |given| given.records[0].unit = None,
        |given| given.records[0].property = "absorption".into(),
        |given| claim(given).specimen = "another specimen".into(),
        |given| claim(given).method = "another method".into(),
        |given| claim(given).caveats = "program CRSQC, row 2".into(),
        |given| claim(given).validity.axis = "RH".into(),
        |given| claim(given).validity.unit = "%".into(),
        |given| claim(given).validity.lower = "293.150".into(),
        |given| claim(given).validity.upper = "296.15".into(),
    ];
    for (number, change) in changes.into_iter().enumerate() {
        assert_eq!(open(change), Some(Rule::Selector), "change {number}");
    }
    let facts: [fn(&mut MaterialRecords); 4] = [
        |given| given.pack.pack_id = "another".into(),
        |given| given.pack.compiler = "another".into(),
        |given| given.pack.terms = "another".into(),
        // A claim that no record has.
        |given| given.records.truncate(1),
    ];
    for (number, change) in facts.into_iter().enumerate() {
        assert_eq!(open(change), Some(Rule::Parity), "fact {number}");
    }
    let sources: [fn(&mut MaterialRecords); 2] = [
        |given| given.pack.source = "another".into(),
        |given| given.pack.licence = "another".into(),
    ];
    for (number, change) in sources.into_iter().enumerate() {
        assert_eq!(open(change), Some(Rule::Selector), "source {number}");
    }
}

#[test]
fn a_law_is_read_only_as_it_was_written_down() {
    let changes: [fn(&mut ConstitutiveRecord); 12] = [
        |law| law.pack.pack_id = "another".into(),
        |law| law.pack.terms = "another".into(),
        |law| law.pack.source = "another".into(),
        |law| law.pack.licence = "another".into(),
        |law| law.law = "another".into(),
        |law| law.law_version = 2,
        |law| law.parameter = "another".into(),
        |law| law.reported = "13.750".into(),
        |law| law.unit = "%".into(),
        |law| law.validity.axis = "another".into(),
        |law| law.validity.lower = "0.06".into(),
        |law| law.validity.unit = "K".into(),
    ];
    for (number, change) in changes.into_iter().enumerate() {
        let mut law = law();
        change(&mut law);
        let read = law.read(&models(), &bundle());
        assert_eq!(rule(read), Some(Rule::Parity), "change {number}");
    }
}

#[test]
fn a_number_without_a_verified_unit_stays_text() {
    let catalogue = catalogue();
    let cell = &catalogue.given.records[2];
    assert_eq!(cell.property, "coefficient_of_thermal_expansion");
    assert_eq!(catalogue.text(&cell.selector()), Ok("5.4"));
    let read = catalogue.read(&cell.selector(), &bundle());
    assert_eq!(rule(read), Some(Rule::Unit));
    let mut absent = cell.selector();
    absent.agency_catalog_program = "BRSQC".into();
    assert_eq!(rule(catalogue.text(&absent)), Some(Rule::Selector));
    assert_eq!(
        rule(catalogue.read(&absent, &bundle())),
        Some(Rule::Selector)
    );
}

#[test]
fn a_receipt_needs_its_whole_digest() {
    let catalogue = catalogue();
    let selector = catalogue.given.records[0].selector();
    let receipt = catalogue
        .read(&selector, &bundle())
        .expect("a number")
        .receipt;
    let whole = json!(receipt);
    assert_eq!(AggdbReadReceipt::from_json(&whole), Ok(receipt.clone()));
    let digest = receipt.digest.as_str();
    let other = blake3_wire_digest(b"another").to_string();
    for wrong in [&digest[..16], &digest[..63], "", &other] {
        let mut receipt = whole.clone();
        receipt["digest"] = json!(wrong);
        let read = AggdbReadReceipt::from_json(&receipt);
        assert_eq!(rule(read), Some(Rule::Parity), "{wrong}");
    }
    for (field, value) in [
        ("bundle", json!(other)),
        ("query", json!(other)),
        ("claim", json!(other)),
        ("source", json!("another")),
        ("disposition", json!("Validated")),
    ] {
        let mut receipt = whole.clone();
        receipt[field] = value;
        let read = AggdbReadReceipt::from_json(&receipt);
        assert_eq!(rule(read), Some(Rule::Parity), "{field}");
    }
}

#[test]
fn a_bundle_binds_all_of_its_parts() {
    let sources: BTreeMap<_, _> = [
        "material/manifest.tsv",
        "material/properties.tsv",
        "constitutive/manifest.tsv",
        "constitutive/constitutive.tsv",
    ]
    .map(|name| (name.to_owned(), given(name)))
    .into();
    let (catalogue, models, law) = (catalogue(), models(), law());
    let pin = SourcePin {
        locator: "https://example.org/frankensim".into(),
        commit_or_version: FRANKENSIM_PIN_COMMIT.into(),
        archive_bundle: None,
        evidence_status: EvidenceStatus::NotReproducedHere {
            why: "a unit test builds no compiler".into(),
        },
    };
    let binary = blake3_wire_digest(b"a compiler");
    let parts = BundleParts {
        sources: &sources,
        licence: b"a licence",
        licence_tier: "T2OpenAttribution",
        catalogue: &catalogue,
        constitutive: &models,
        law: &law,
        compiler_pin: &pin,
        compiler_binary: &binary,
    };
    let contents = AggdbBundleManifest::new(&parts, &[])
        .expect("a bundle")
        .contents();
    let read = |bundle: &WireDigest| -> Vec<AggdbReadReceipt> {
        let numbers = catalogue.given.records[..2]
            .iter()
            .map(|record| catalogue.read(&record.selector(), bundle))
            .chain([law.read(&models, bundle)]);
        numbers
            .map(|answer| answer.expect("a number").receipt)
            .collect()
    };
    let receipts = read(&contents);
    let manifest = AggdbBundleManifest::new(&parts, &receipts).expect("a bundle");
    assert!(manifest.synthetic);
    assert_eq!(manifest.compiler_semantics_version, 13);
    assert_eq!(
        manifest.contents(),
        contents,
        "the receipts are not contents"
    );
    assert_eq!(manifest.check(&parts, &receipts), Ok(()));

    let written = json!(manifest);
    let fields = written.as_object().expect("an object");
    assert_eq!(fields.len(), 13);
    for (field, value) in fields {
        let mut other = written.clone();
        other[field] = match value {
            Value::Bool(value) => json!(!value),
            Value::Number(_) => json!(12),
            Value::String(text) if WireDigest::parse_hex(text).is_ok() => json!(binary.as_str()),
            Value::String(_) => json!("another"),
            pin => {
                let mut pin = pin.clone();
                pin["commit_or_version"] = json!("0".repeat(40));
                pin
            }
        };
        if field == "compiler_binary" {
            other[field] = json!(contents);
        }
        let other: AggdbBundleManifest = serde_json::from_value(other).expect("a manifest");
        assert_eq!(
            rule(other.check(&parts, &receipts)),
            Some(Rule::Parity),
            "{field}"
        );
    }
    let mut changed = sources.clone();
    changed.insert("material/properties.tsv".into(), b"another".to_vec());
    let others = [
        BundleParts {
            sources: &changed,
            ..parts
        },
        BundleParts {
            licence: b"another licence",
            ..parts
        },
        BundleParts {
            compiler_binary: &contents,
            ..parts
        },
    ];
    for other in &others {
        assert_eq!(rule(manifest.check(other, &receipts)), Some(Rule::Parity));
    }
    // Receipts of another bundle, too few of them, or none.
    let elsewhere = read(&binary);
    for wrong in [&elsewhere[..], &receipts[1..], &[]] {
        assert_eq!(rule(manifest.check(&parts, wrong)), Some(Rule::Parity));
        let bound = AggdbBundleManifest::new(&parts, wrong).expect("a bundle");
        let alone = bound.check(&parts, wrong);
        assert_eq!(
            alone.is_ok(),
            wrong.len() == 2,
            "fewer reads are another bundle"
        );
    }
}

/// A made-up cell: program, producer, material, percent and `*`.
type Row = (String, String, String, u8, bool);

fn id(kind: &str, number: usize) -> Id {
    *blake3::hash(format!("{kind} {number}").as_bytes()).as_bytes()
}

/// A catalogue of `rows` with the pack that a compiler could have made of it.
fn made_up(rows: &[Row]) -> (MaterialPack, MaterialRecords) {
    let facts = PackFacts {
        synthetic: true,
        pack_id: "made-up".into(),
        compiler: "none".into(),
        terms: "none".into(),
        licence: "none".into(),
        source: "made up [source:rows]".into(),
    };
    let provenance = Provenance {
        source: facts.source.clone(),
        licence: facts.licence.clone(),
        artifact: Some([7; 32]),
    };
    let mut pack = MaterialPack {
        head: Head {
            digest: blake3_wire_digest(b"made up"),
            schema: 3,
            pack_id: facts.pack_id.clone(),
            compiler: facts.compiler.clone(),
            terms: facts.terms.clone(),
        },
        observations: Vec::new(),
        claims: Vec::new(),
        conversions: Vec::new(),
    };
    let mut records = Vec::new();
    for (number, (program, producer, material, percent, flag)) in rows.iter().enumerate() {
        let (claim, seen) = (id("claim", number), id("observation", number));
        let record = ClaimRecord {
            specimen: format!("producer {producer}, material {material}"),
            method: "made up".into(),
            caveats: format!("program {program}"),
            validity: Interval {
                axis: "T".into(),
                unit: "K".into(),
                lower: "293".into(),
                upper: "295".into(),
            },
        };
        pack.observations.push(Observation {
            id: seen,
            specimen: record.specimen.clone(),
            method: record.method.clone(),
            record: id("record", number),
            caveats: record.caveats.clone(),
            provenance: provenance.clone(),
        });
        pack.claims.push(Claim {
            id: claim,
            property: "loss".into(),
            dims: [0; 6],
            value: f64::from(*percent) * 1e-2,
            validity: vec![Bound {
                axis: "T".into(),
                lower: 293.0,
                upper: 295.0,
                quantity: Some(TEMPERATURE),
            }],
            observations: vec![seen],
            provenance: provenance.clone(),
        });
        let percent = percent.to_string();
        let kelvin = [0, 0, 0, 1, 0, 0];
        for (field, text, unit, dims, scale) in [
            (Field::Value, percent.as_str(), "%", [0; 6], 1e-2),
            (Field::Lower("T".into()), "293", "K", kelvin, 1.0),
            (Field::Upper("T".into()), "295", "K", kelvin, 1.0),
        ] {
            let mut written = Vec::new();
            for part in [text, unit] {
                written.extend((part.len() as u64).to_le_bytes());
                written.extend(part.as_bytes());
            }
            pack.conversions.push(Conversion {
                of: claim,
                field,
                literal: blake3::derive_key(
                    "org.frankensim.xtask.matdb-pack.source-literal.v1",
                    &written,
                ),
                dims,
                scale,
                offset: 0.0,
                unit: unit.into(),
            });
        }
        records.push(CellRecord {
            identity: CatalogClaimIdentity {
                issuer: "nobody".into(),
                agency_catalog_program: program.clone(),
                table_id: "1".into(),
                column_id: "loss".into(),
                method_edition: "1".into(),
                producer_code: producer.clone(),
                material_code: material.clone(),
                published_at: "2026-06-30".into(),
                valid_until: None,
                project_testing_flagged: *flag,
            },
            property: "loss".into(),
            reported: percent,
            unit: Some("%".into()),
            claim: Some(record),
        });
    }
    let given = MaterialRecords {
        edition: "made up".into(),
        pack: facts,
        records,
    };
    (pack, given)
}

fn open(rows: &[Row]) -> Catalogue {
    let (pack, given) = made_up(rows);
    Catalogue::open(pack, given).expect("one claim for each row")
}

fn read_rows(catalogue: &Catalogue) -> Vec<Answer> {
    let records = catalogue.given.records.iter();
    records
        .map(|record| {
            catalogue
                .read(&record.selector(), &bundle())
                .expect("a number")
        })
        .collect()
}

/// Rows with different keys, whose codes often begin with zeros and whose values often agree.
fn rows(most: usize) -> impl Strategy<Value = Vec<Row>> {
    let key = ("[A-D]", "0{0,2}[0-9]{1,3}", "[0-9]{1,2}");
    prop::collection::btree_map(key, (0..=5u8, any::<bool>()), 1..=most).prop_map(|rows| {
        rows.into_iter()
            .map(|((program, producer, material), (percent, flag))| {
                (program, producer, material, percent, flag)
            })
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn an_index_does_not_depend_on_the_order_of_its_rows(
        (rows, shuffled) in rows(64).prop_flat_map(|rows| (Just(rows.clone()), Just(rows).prop_shuffle())),
    ) {
        let index = open(&rows).index;
        prop_assert_eq!(index.entries().len(), rows.len());
        // The claims keep their rows, so that only the order differs.
        let mut entries = index.entries().to_vec();
        entries.sort_by_key(|entry| {
            let one = &entry.identity;
            shuffled.iter().position(|(program, producer, material, ..)| {
                (program, producer, material)
                    == (&one.agency_catalog_program, &one.producer_code, &one.material_code)
            })
        });
        let again = SelectorIndex::new(entries).expect("the same keys");
        prop_assert_eq!(again.digest(), index.digest());
        prop_assert_eq!(again, index);
    }

    #[test]
    fn a_swap_across_programs_is_noticed(rows in rows(12), picks in any::<[prop::sample::Index; 2]>()) {
        let catalogue = open(&rows);
        let mut entries = catalogue.index.entries().to_vec();
        let [one, other] = picks.map(|pick| pick.index(entries.len()));
        let programs = [one, other].map(|at| entries[at].identity.agency_catalog_program.clone());
        prop_assume!(programs[0] != programs[1]);
        let selectors = [one, other].map(|at| Selector::of(&entries[at].identity, &entries[at].property));
        let claim = entries[one].claim.clone();
        entries[one].claim = std::mem::replace(&mut entries[other].claim, claim);
        let swapped = Catalogue { index: SelectorIndex::new(entries).expect("the same keys"), ..catalogue };
        for selector in &selectors {
            prop_assert_eq!(rule(swapped.read(selector, &bundle())), Some(Rule::Selector));
        }
    }

    #[test]
    fn a_new_program_changes_no_other_answer(mut rows in rows(12), percent in 0..=100u8) {
        let before = read_rows(&open(&rows));
        let (_, producer, material, ..) = rows[0].clone();
        rows.push(("NEW".into(), producer, material, percent, true));
        let after = read_rows(&open(&rows));
        prop_assert_eq!(&after[..before.len()], &before[..]);
        prop_assert_eq!(&after[before.len()].reported, &percent.to_string());
    }

    #[test]
    fn a_query_without_one_field_is_refused(rows in rows(4), pick in any::<prop::sample::Index>()) {
        let catalogue = open(&rows);
        let query = json!(pick.get(&catalogue.given.records).selector());
        let fields: Vec<_> = query.as_object().expect("an object").keys().cloned().collect();
        prop_assert_eq!(fields.len(), 9);
        for field in &fields {
            let (mut without, mut empty) = (query.clone(), query.clone());
            without.as_object_mut().expect("an object").remove(field);
            empty[field] = json!("");
            prop_assert_eq!(rule(Selector::from_json(&without)), Some(Rule::Selector));
            prop_assert_eq!(rule(Selector::from_json(&empty)), Some(Rule::Selector));
        }
    }

    #[test]
    fn no_answer_is_more_than_estimated(rows in rows(8)) {
        for answer in read_rows(&open(&rows)) {
            prop_assert_eq!(answer.evidence, Evidence::Estimated);
            prop_assert_eq!(answer.receipt.disposition, Evidence::Estimated);
            prop_assert_eq!(answer.clone().as_evidence(Evidence::Estimated), Ok(answer.clone()));
            for more in [Evidence::Validated, Evidence::Verified] {
                prop_assert_eq!(rule(answer.clone().as_evidence(more)), Some(Rule::Ceiling));
            }
        }
    }
}
