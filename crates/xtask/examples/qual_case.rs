#![forbid(unsafe_code)]
//! GATE-QUAL-01 at M0 (BD-021.07), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `xtask::external_case` describes the options. The synthetic cases and what they are given are the eight `qual-….toml`
//! in `gate-qual-01/`; `documents.toml` says what the captured documents hold. `--rows` is a folder with the three TxDOT
//! tables as `fquarry-ingest adopt` wrote them, `<table>.adoption.json` and `<table>.rows`. They are T3, so they stay on
//! the mirror host, and a table counts only if all its cells have the digest that the second reading of the PDF gave.
//! A missing or different table ends with FQUARRY-REF-267.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_core::data_contract::guards::{ExportMode, LicenceCheckRequest, evaluate_g_data_lic};
use fquarry_core::data_contract::rights::{DataContractError, LicenceSet};
use fquarry_core::data_contract::sources::decode_sources_registry_strict;
use fquarry_verify::known_answers::qual::{
    Approval, ApprovalState, CatalogCard, Catalogue, CatalogueRow, Component, Criterion, Day,
    Difference, Limit, PlasticityIndex, Property, QualificationReceipt, Rating, Ratio, Refusal,
    SgNumeratorBasis, SourceList, SpecCheckOutcome, Stone, blend, difference, dry_weighted_ssd,
    gravity, same_method, spec_check, weighted,
};
use fquarry_wire::WireDigest;
use fquarry_wire::corpus::table_rows::{AcceptedRowsReader, AdoptionRecord, CellValue};
use fquarry_wire::exact::PosixNanos;
use fquarry_wire::hex::encode_hex;
use fquarry_wire::noclaim::{ALL_FLAG_NAMES, NoClaimFlags};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-qual-01";
/// Hot-mix asphalt and surface treatment. Tables 10 and 11 of that catalogue rate other things.
const BITUMINOUS_TABLES: std::ops::RangeInclusive<u32> = 1..=9;
/// Los Angeles, Micro-Deval and acid-insoluble residue in the concrete and in the bituminous catalogue.
const COMPARED: [(&str, &str); 3] = [("RSLA", "RSLA"), ("RSMD", "RSMD"), ("CA_RSAI", "RSAI")];

const NAMES: [&str; 39] = [
    "ka-agg-15",
    "qual-05-shape",
    "qual-06-gravity",
    "qual-08-pit-report",
    "qual-08-riprap-in-time",
    "qual-09-two-programs",
    "qual-10-flags",
    "qual-12-lists",
    "qual-13-no-claim",
    "neg-c136-mix",
    "neg-sand-equivalent",
    "neg-pi-average",
    "neg-mbv-average",
    "neg-organic-average",
    "neg-non-plastic-zero",
    "neg-shape-count",
    "neg-shape-ratio",
    "neg-gravity-dry-weights",
    "neg-gravity-mislabelled",
    "neg-la-average",
    "neg-soundness-average",
    "neg-micro-deval-average",
    "neg-asr-average",
    "neg-swap-c131-to-c535",
    "neg-swap-c535-to-c131",
    "neg-swap-na2so4-to-mgso4",
    "neg-swap-mgso4-to-na2so4",
    "neg-swap-c1260-to-c1293",
    "neg-hma-wearing",
    "neg-riprap-expired",
    "neg-without-tables",
    "neg-no-program",
    "neg-no-table",
    "neg-no-column",
    "neg-no-edition",
    "neg-no-flag",
    "neg-adot-qualified",
    "neg-kytc-qualified",
    "neg-raw-export",
];

fn toml_file<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The `[inputs]` of a synthetic fixture. Its `[expected]` is for `derive_stages.py` and never read here.
#[derive(Deserialize)]
struct Given {
    inputs: Value,
}

impl Given {
    fn text(&self, at: &str) -> Result<&str, String> {
        self.inputs
            .pointer(at)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("the fixture has no text at {at}"))
    }

    fn ratio(&self, at: &str) -> Result<Ratio, String> {
        self.text(at)?.parse()
    }

    fn list(&self, at: &str) -> Result<&[Value], String> {
        self.inputs
            .pointer(at)
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .ok_or_else(|| format!("the fixture has no list at {at}"))
    }

    /// The components of the blend, under the names that the fixture gives a mass and a value.
    fn components(&self, mass: &str, value: &str, method: &str) -> Result<Vec<Component>, String> {
        (0..self.list("/components")?.len())
            .map(|i| {
                Ok(Component {
                    mass_st: self.ratio(&format!("/components/{i}/{mass}"))?,
                    value: self.ratio(&format!("/components/{i}/{value}"))?,
                    method: method.into(),
                })
            })
            .collect()
    }

    /// Two lots, `a` and `b`, with one reading each.
    fn lots(&self, reading: &str) -> Result<Vec<Component>, String> {
        ["a", "b"]
            .map(|lot| {
                Ok(Component {
                    mass_st: self.ratio(&format!("/mass_{lot}_st"))?,
                    value: self.ratio(&format!("/{reading}_{lot}"))?,
                    method: reading.into(),
                })
            })
            .into_iter()
            .collect()
    }

    fn stones(&self) -> Result<Vec<Stone>, String> {
        (0..self.list("/components")?.len())
            .map(|i| {
                Ok(Stone {
                    od_mass_st: self.ratio(&format!("/components/{i}/m_od_st"))?,
                    g_sb_od: self.ratio(&format!("/components/{i}/g_sb_od"))?,
                    absorption: self.ratio(&format!("/components/{i}/absorption"))?,
                })
            })
            .collect()
    }
}

// The sections of `documents.toml` follow, without the answers in it.

#[derive(Deserialize)]
struct Table {
    source_id: String,
    issuer: String,
    program: String,
    edition: String,
    content_sha256: WireDigest,
    first_table: u32,
    cells_sha256: WireDigest,
}

#[derive(Deserialize)]
struct Flags {
    key: String,
}

#[derive(Deserialize)]
struct PitReport {
    source_id: String,
    content_sha256: WireDigest,
    mineral_aggregate: Tests,
    riprap: Tests,
    reactivity: Reactivity,
}

#[derive(Deserialize)]
struct Tests {
    tested_on: Day,
    expires_on: Day,
    degradation: Ratio,
    los_angeles: Ratio,
}

impl Tests {
    fn approval(&self) -> Approval {
        Approval {
            state: SourceList::ApprovedProducts.state(),
            tested_on: self.tested_on,
            expires_on: self.expires_on,
        }
    }
}

/// As printed. No criterion of this gate is about reactivity.
#[derive(Deserialize)]
struct Reactivity {
    days_14: String,
    one_year: String,
}

#[derive(Deserialize)]
struct Specification {
    source_id: String,
    content_sha256: WireDigest,
    wearing: Vec<Criterion>,
    other: Vec<Criterion>,
}

#[derive(Deserialize)]
struct Shipments {
    in_time: Day,
    late: Day,
}

#[derive(Deserialize)]
struct List {
    source_id: String,
    kind: SourceList,
    #[serde(flatten)]
    held: Held,
}

/// What the mirror has of a list: its bytes, or the receipt of an attempt that got none.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Held {
    ContentSha256(WireDigest),
    Unavailable {
        reason: String,
        receipt_sha256: WireDigest,
    },
}

impl List {
    fn cut(&self) -> String {
        match &self.held {
            Held::ContentSha256(content) => cut(&self.source_id, content),
            Held::Unavailable {
                reason,
                receipt_sha256,
            } => format!("{} ({reason})", cut(&self.source_id, receipt_sha256)),
        }
    }
}

fn cut(source_id: &str, content: &WireDigest) -> String {
    format!("{source_id}@{}", content.as_str())
}

struct Refused {
    code: String,
    exit: u8,
    why: String,
}

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Self {
        Self {
            code: refusal.rule.code().into(),
            exit: refusal.rule.exit(),
            why: match refusal.next {
                Some(next) => format!("{}; {next}", refusal.why),
                None => refusal.why,
            },
        }
    }
}

struct Outcome {
    result: Result<String, Refused>,
    /// Whether everything else about the case holds as well.
    holds: bool,
    /// The captured documents that the case stands on. A synthetic case has none.
    public_cut: Option<String>,
}

impl Outcome {
    fn synthetic(result: Result<String, Refusal>, holds: bool) -> Self {
        Self {
            result: result.map_err(Refused::from),
            holds,
            public_cut: None,
        }
    }

    fn public(cut: String, result: Result<String, Refusal>, holds: bool) -> Self {
        Self {
            public_cut: Some(cut),
            ..Self::synthetic(result, holds)
        }
    }

    fn receipt(&self, case: &str) -> QualificationReceipt {
        QualificationReceipt {
            case: case.into(),
            synthetic: self.public_cut.is_none(),
            refusal_code: self
                .result
                .as_ref()
                .err()
                .map(|refused| refused.code.clone()),
            no_claim: NoClaimFlags::FALSE,
        }
    }
}

/// The TxDOT tables, the bituminous ones with Table 11.
struct Tables {
    concrete: Catalogue,
    bituminous: Catalogue,
}

fn printed(cell: CellValue) -> String {
    match cell {
        CellValue::Integer { value, .. } => value.to_string(),
        CellValue::Text { value } => value.as_untrusted().clone(),
        CellValue::Absent { raw_token, .. } => raw_token,
        CellValue::Empty => String::new(),
    }
}

fn shown(rating: &Rating) -> String {
    let flag = if rating.project_testing_flagged {
        "*"
    } else {
        ""
    };
    format!("{}{flag}", rating.printed)
}

fn counted(found: &Difference) -> String {
    let [los_angeles, micro_deval, acid_insoluble] = found.by_column[..] else {
        return format!("{:?}", found.by_column);
    };
    format!(
        "{} keys, Los Angeles {los_angeles}, Micro-Deval {micro_deval}, acid-insoluble {acid_insoluble}, any {}",
        found.keys, found.any
    )
}

fn compared(concrete: &Catalogue, bituminous: &Catalogue) -> Result<Vec<(usize, usize)>, Refusal> {
    COMPARED
        .iter()
        .map(|(left, right)| Ok((concrete.column(left)?, bituminous.column(right)?)))
        .collect()
}

struct Battery {
    tree: PathBuf,
    rows: PathBuf,
    tables: OnceCell<Result<Tables, String>>,
}

impl Battery {
    fn given(&self, name: &str) -> Result<Given, String> {
        toml_file(&self.tree.join(GIVEN).join(name).with_extension("toml"))
    }

    /// One section of `documents.toml`.
    fn document<T: DeserializeOwned>(&self, name: &str) -> Result<T, String> {
        let mut sections: toml::Table = toml_file(&self.tree.join(GIVEN).join("documents.toml"))?;
        let section = sections
            .remove(name)
            .ok_or_else(|| format!("documents.toml has no {name}"))?;
        section
            .try_into()
            .map_err(|e| format!("documents.toml, {name}: {e}"))
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        std::fs::read(self.rows.join(name)).map_err(|e| format!("{name}: {e}"))
    }

    /// One adopted table, if it is the registered one.
    fn table(&self, name: &str, given: &Table) -> Result<Catalogue, String> {
        let failed = |e: &dyn std::fmt::Display| format!("{name}: {e}");
        let record = AdoptionRecord::decode(&self.read(&format!("{name}.adoption.json"))?)
            .map_err(|e| failed(&e))?;
        let bytes = self.read(&format!("{name}.rows"))?;
        let rows = AcceptedRowsReader::open(&bytes, &record.rows_sha256).map_err(|e| failed(&e))?;
        if record.request.source_id != given.source_id
            || record.request.content_sha256 != given.content_sha256
            || !record.describes(rows.header())
        {
            return Err(failed(&"the rows are of another document"));
        }
        let mut columns = rows
            .header()
            .columns
            .iter()
            .map(|column| column.name.clone());
        let codes = (columns.next(), columns.next());
        if codes != (Some("PRODUCER_CODE".into()), Some("MATERIAL_CODE".into())) {
            return Err(failed(&"the codes are not in front"));
        }
        let columns = columns.collect();
        let pages = record.summary.pdf_table.map(|table| table.rows_per_page);
        // One table on each page, numbered from the first.
        let mut tables = (given.first_table..)
            .zip(pages.unwrap_or_default())
            .flat_map(|(table, rows)| (0..rows).map(move |_| table));
        let mut hash = Sha256::new();
        let mut read = Vec::new();
        for row in rows {
            let mut cells = row.map_err(|e| failed(&e))?.cells.into_iter().map(printed);
            let table = tables.next().ok_or_else(|| failed(&"a row on no page"))?;
            let producer_code = cells.next().unwrap_or_default();
            let materials = cells.next().unwrap_or_default();
            let material_codes: Vec<String> = materials
                .split(',')
                .map(|code| code.trim().into())
                .collect();
            let cells: Vec<String> = cells.collect();
            hash.update(format!(
                "{table}|{producer_code}|{}|{}\n",
                material_codes.join(","),
                cells.join("|")
            ));
            read.push(CatalogueRow {
                table_id: Some(table.to_string()),
                producer_code,
                material_codes,
                ratings: cells.iter().map(|cell| Rating::new(cell)).collect(),
            });
        }
        if encode_hex(&hash.finalize()) != given.cells_sha256.as_str() {
            return Err(failed(&"not the cells of the second reading"));
        }
        Ok(Catalogue {
            issuer: given.issuer.clone(),
            agency_catalog_program: given.program.clone(),
            method_edition: given.edition.clone(),
            columns,
            rows: read,
        })
    }

    /// Run a check on the concrete and the bituminous catalogue.
    fn catalogues(
        &self,
        check: impl FnOnce(&Catalogue, &Catalogue) -> (Result<String, Refusal>, bool),
    ) -> Result<Outcome, String> {
        let crsqc: Table = self.document("crsqc")?;
        let brsqc: Table = self.document("brsqc")?;
        let brsqc_lightweight: Table = self.document("brsqc_lightweight")?;
        let public_cut = [&crsqc, &brsqc]
            .map(|table| cut(&table.source_id, &table.content_sha256))
            .join(" ");
        let tables = self.tables.get_or_init(|| {
            let mut bituminous = self.table("brsqc", &brsqc)?;
            let lightweight = self.table("brsqc_lightweight", &brsqc_lightweight)?;
            bituminous.rows.extend(lightweight.rows);
            Ok(Tables {
                concrete: self.table("crsqc", &crsqc)?,
                bituminous,
            })
        });
        Ok(match tables {
            Ok(tables) => {
                let (result, holds) = check(&tables.concrete, &tables.bituminous);
                Outcome::public(public_cut, result, holds)
            }
            Err(why) => Outcome {
                result: Err(Refused {
                    code: "FQUARRY-REF-267".into(),
                    exit: 8,
                    why: why.clone(),
                }),
                holds: false,
                public_cut: Some(public_cut),
            },
        })
    }

    /// QUAL-01 and QUAL-03: masses add up over one dry denominator.
    fn additive(&self) -> Result<Outcome, String> {
        let fines = self.given("qual-01-c117-fines")?;
        let fines = fines.components("dry_mass_st", "fraction", fines.text("/method_id")?)?;
        let clay = self.given("qual-03-clay-mass")?;
        let mut clay = clay.components("dry_mass_st", "clay_mass_st", clay.text("/method_id")?)?;
        for lot in &mut clay {
            lot.value = lot.value.over(lot.mass_st).ok_or("a lot without a mass")?;
        }
        let result = blend(Property::WashedFines, &fines).and_then(|fines| {
            let clay = blend(Property::MeasuredClay, &clay)?;
            Ok(format!(
                "washed fines {} of {} dry st = {}, clay {} of {} dry st = {}",
                fines.part_st, fines.mass_st, fines.share, clay.part_st, clay.mass_st, clay.share
            ))
        });
        Ok(Outcome::synthetic(result, true))
    }

    /// QUAL-01: one of the lots was sieved dry.
    fn dry_sieve(&self) -> Result<Outcome, String> {
        let given = self.given("qual-01-c117-fines")?;
        let mut lots = given.components("dry_mass_st", "fraction", given.text("/method_id")?)?;
        if let Some(last) = lots.last_mut() {
            last.method = given.text("/incompatible_method_id")?.into();
        }
        let result = blend(Property::WashedFines, &lots).map(|blend| blend.share.to_string());
        Ok(Outcome::synthetic(result, true))
    }

    /// QUAL-05: the shape of the particles that the test may count. `other` says which part of the method the last lot
    /// has differently.
    fn shape(&self, other: Option<&str>) -> Result<Outcome, String> {
        let given = self.given("qual-05-d4791-shape")?;
        let method = |basis: &str, ratio: &str| {
            Ok::<_, String>(format!(
                "{} {} {}",
                given.text(basis)?,
                given.text(ratio)?,
                given.text("/size_grouping")?
            ))
        };
        let mut lots = given.components(
            "eligible_dry_mass_st",
            "flagged_fraction",
            &method("/shape_basis", "/aspect_ratio_spec")?,
        )?;
        if let (Some(last), Some(other)) = (lots.last_mut(), other) {
            last.method = match other {
                "basis" => method("/incompatible_basis", "/aspect_ratio_spec")?,
                _ => method("/shape_basis", "/incompatible_aspect_ratio")?,
            };
        }
        let result = blend(Property::FlatOrElongated, &lots).map(|blend| {
            format!(
                "{} of {} eligible dry st = {}",
                blend.part_st, blend.mass_st, blend.share
            )
        });
        Ok(Outcome::synthetic(result, true))
    }

    /// QUAL-02, 04 and 07: an index has no average. Its number exists, and nobody gets to see it.
    fn average(&self, property: Property, lots: &[Component]) -> Outcome {
        let average = weighted(lots).map(|blend| blend.share.to_string());
        let result = blend(property, lots).map(|blend| blend.share.to_string());
        let withheld = match (&average, &result) {
            (Some(average), Err(refusal)) => {
                !refusal.why.contains(average.as_str()) && refusal.next.is_some()
            }
            _ => false,
        };
        Outcome::synthetic(result, withheld)
    }

    fn gravity(&self, wrong: Option<&str>) -> Result<Outcome, String> {
        let stones = self.given("qual-06-specific-gravity")?.stones()?;
        let harmonic = dry_weighted_ssd(&stones).ok_or("the wrong gravity does not fit")?;
        let added: Vec<Component> = stones
            .iter()
            .map(|stone| Component {
                mass_st: stone.od_mass_st,
                value: stone.g_sb_od,
                method: "OvenDry".into(),
            })
            .collect();
        let mut identities = false;
        let result = gravity(&stones).and_then(|blended| {
            let wet = Ratio::ONE
                .plus(blended.absorption)
                .and_then(|one| one.times(blended.g_sb_od));
            identities = wet == Some(blended.g_sb_ssd)
                && blended.g_sb_od <= blended.g_sb_ssd
                && blend(Property::SpecificGravity, &added).is_err();
            let ssd = SgNumeratorBasis::Ssd;
            match wrong {
                Some("dry-weights") => blended.accept(ssd, harmonic)?,
                Some(_) => blended.accept(ssd, blended.g_sb_od)?,
                None => blended.accept(ssd, blended.g_sb_ssd)?,
            }
            Ok(format!(
                "displacement {}, absorption {}, oven-dry {}, saturated {}",
                blended.displacement, blended.absorption, blended.g_sb_od, blended.g_sb_ssd
            ))
        });
        Ok(Outcome::synthetic(result, identities))
    }

    /// QUAL-07: a result of one method offered for a criterion on its look-alike.
    fn swap(&self, label: &str) -> Result<Outcome, String> {
        let given = self.given("qual-07-durability-false-friends")?;
        let swap = given
            .list("/false_friend_swaps")?
            .iter()
            .find(|swap| swap["label"] == label.replace('-', "_"))
            .ok_or_else(|| format!("no swap {label}"))?;
        let method = |side: &str| swap[side].as_str().unwrap_or_default().to_owned();
        let (from, to) = (method("from_method"), method("to_method"));
        let result = same_method(&to, &from).map(|()| "accepted".into());
        Ok(Outcome::synthetic(result, same_method(&to, &to).is_ok()))
    }

    /// QUAL-08: what the pit report measured, against the specification.
    fn pit_report(&self, wearing_course: bool) -> Result<Outcome, String> {
        let pit_report: PitReport = self.document("pit_report")?;
        let specification: Specification = self.document("specification")?;
        let shipments: Shipments = self.document("shipments")?;
        let public_cut = format!(
            "{} {}",
            cut(&pit_report.source_id, &pit_report.content_sha256),
            cut(&specification.source_id, &specification.content_sha256)
        );
        let tests = &pit_report.mineral_aggregate;
        let observed = BTreeMap::from([
            ("degradation".to_owned(), tests.degradation),
            ("los_angeles".to_owned(), tests.los_angeles),
        ]);
        if wearing_course {
            // The agency's own approval covers the use, and it answers no criterion.
            let approved = tests.approval().covers(shipments.in_time).is_ok();
            let result = spec_check(&specification.wearing, &observed)
                .and_then(|outcome| outcome.decided())
                .map(|met| format!("met: {met}"));
            return Ok(Outcome::public(public_cut, result, approved));
        }
        let measured = |criteria: &[Criterion]| -> Vec<Criterion> {
            criteria
                .iter()
                .filter(|criterion| observed.contains_key(&criterion.property))
                .cloned()
                .collect()
        };
        let margins = |criteria: &[Criterion]| -> Result<String, Refusal> {
            Ok(match spec_check(criteria, &observed)? {
                SpecCheckOutcome::Pass {
                    margin_by_criterion,
                } => margin_by_criterion
                    .iter()
                    .map(|(property, margin)| format!("{property} passes by {margin}"))
                    .collect::<Vec<_>>()
                    .join(", "),
                other => format!("{other:?}"),
            })
        };
        let wearing = measured(&specification.wearing);
        let result = margins(&wearing).and_then(|wearing| {
            Ok(format!(
                "wearing course: {wearing}; other courses: {}; reactivity {} after 14 days, {} after a year",
                margins(&measured(&specification.other))?,
                pit_report.reactivity.days_14,
                pit_report.reactivity.one_year
            ))
        });
        let holds = wearing.len() == observed.len() && wearing.iter().all(at_the_limit);
        Ok(Outcome::public(public_cut, result, holds))
    }

    /// QUAL-08: riprap shipped while its tests hold, or later.
    fn riprap(&self, late: bool) -> Result<Outcome, String> {
        let pit_report: PitReport = self.document("pit_report")?;
        let shipments: Shipments = self.document("shipments")?;
        let shipped = if late {
            shipments.late
        } else {
            shipments.in_time
        };
        let result = pit_report
            .riprap
            .approval()
            .covers(shipped)
            .map(|()| format!("approved on {shipped}"));
        let public_cut = cut(&pit_report.source_id, &pit_report.content_sha256);
        Ok(Outcome::public(public_cut, result, true))
    }

    /// QUAL-09: two programs of one agency rate the same sources differently.
    fn two_programs(&self) -> Result<Outcome, String> {
        self.catalogues(|concrete, bituminous| {
            let mut claims_apart = true;
            let mut check = || -> Result<String, Refusal> {
                let hot_mix = bituminous.only(BITUMINOUS_TABLES);
                let columns = compared(concrete, &hot_mix)?;
                let found = difference(&concrete.keyed()?, &hot_mix.keyed()?, &columns);
                let mut equal = Vec::new();
                for key in &found.equal {
                    let (producer, material) = key.split_once('/').unwrap_or_default();
                    let mut numbers = Vec::new();
                    for (left, right) in COMPARED {
                        let (left, a) = concrete.card(producer, material, left)?;
                        let (right, b) = hot_mix.card(producer, material, right)?;
                        let (left, right) = (left.identity()?, right.identity()?);
                        claims_apart &= a.printed == b.printed
                            && left.agency_catalog_program != right.agency_catalog_program
                            && concrete.rating(&left) == Ok(a)
                            && hot_mix.rating(&right) == Ok(b);
                        numbers.push(a.printed.clone());
                    }
                    equal.push(format!("{key} ({})", numbers.join(" ")));
                }
                Ok(format!(
                    "{} and {} rows, {}; equal in two claims: {}",
                    concrete.rows.len(),
                    hot_mix.rows.len(),
                    counted(&found),
                    equal.join(" ")
                ))
            };
            let result = check();
            (result, claims_apart)
        })
    }

    /// QUAL-09: Table 11 read as if it were one of the others.
    fn without_tables(&self) -> Result<Outcome, String> {
        self.catalogues(|concrete, bituminous| {
            let mut careless = bituminous.clone();
            for row in &mut careless.rows {
                row.table_id = None;
            }
            let counts = compared(concrete, &careless).and_then(|columns| {
                let last = careless.last_row_wins();
                Ok(counted(&difference(&concrete.keyed()?, &last, &columns)))
            });
            let result = match (careless.keyed(), counts) {
                (Err(refusal), Ok(counts)) => Err(Refusal {
                    why: format!("{}; by position: {counts}", refusal.why),
                    ..refusal
                }),
                (_, counts) => counts,
            };
            (result, true)
        })
    }

    /// QUAL-10: an asterisk belongs to one rating.
    fn flags(&self) -> Result<Outcome, String> {
        let Flags { key } = self.document("flags")?;
        self.catalogues(|concrete, bituminous| {
            let (producer, material) = key.split_once('/').unwrap_or_default();
            let hot_mix = bituminous.only(BITUMINOUS_TABLES);
            let result = [(&hot_mix, "RSSHM"), (&hot_mix, "RSSST"), (concrete, "RSSM")]
                .into_iter()
                .map(|(catalogue, column)| {
                    let (_, rating) = catalogue.card(producer, material, column)?;
                    Ok(format!("{column} {}", shown(rating)))
                })
                .collect::<Result<Vec<_>, Refusal>>()
                .map(|found| found.join(", "));
            let number = producer.trim_start_matches('0');
            let strings = number != producer && concrete.card(number, material, "RSSM").is_err();
            (result, strings)
        })
    }

    /// QUAL-11: a card that lost one part of its name.
    fn nameless(&self, lose: fn(&mut CatalogCard)) -> Result<Outcome, String> {
        let Flags { key } = self.document("flags")?;
        self.catalogues(|concrete, _| {
            let (producer, material) = key.split_once('/').unwrap_or_default();
            let card = concrete
                .card(producer, material, "RSSM")
                .map(|(card, _)| card);
            let named = card.clone().and_then(CatalogCard::identity).is_ok();
            let result = card.and_then(|mut card| {
                lose(&mut card);
                card.identity().map(|identity| format!("{identity:?}"))
            });
            (result, named)
        })
    }

    /// QUAL-12: two lists of sources that approve nothing.
    fn lists(&self, claimed: Option<&str>) -> Result<Outcome, String> {
        let lists: BTreeMap<String, List> = self.document("lists")?;
        let shipments: Shipments = self.document("shipments")?;
        let public_cut = lists.values().map(List::cut).collect::<Vec<_>>().join(" ");
        let result = match claimed {
            Some(name) => lists
                .get(name)
                .ok_or_else(|| format!("no list {name}"))?
                .kind
                .admit(ApprovalState::Qualified)
                .map(|state| format!("{state:?}")),
            None => Ok(lists
                .iter()
                .map(|(name, list)| format!("{name} {:?}", list.kind.state()))
                .collect::<Vec<_>>()
                .join(", ")),
        };
        let none_approves = lists.values().all(|list| {
            let entry = Approval {
                state: list.kind.state(),
                tested_on: shipments.in_time,
                expires_on: shipments.in_time,
            };
            entry.covers(shipments.in_time).is_err()
        });
        Ok(Outcome::public(public_cut, result, none_approves))
    }

    /// QUAL-13: what the receipt of every other case claims, which is nothing.
    fn no_claim(&self) -> Result<Outcome, String> {
        let mut holds = true;
        let mut receipts = 0;
        for case in NAMES.iter().filter(|case| **case != "qual-13-no-claim") {
            let receipt = self.outcome(case)?.receipt(case);
            let mut wire = serde_json::to_value(receipt).map_err(|e| e.to_string())?;
            let flags = wire["no_claim"].as_object().cloned().unwrap_or_default();
            holds &= flags.len() == ALL_FLAG_NAMES.len();
            for name in ALL_FLAG_NAMES {
                holds &= flags.get(name) == Some(&Value::Bool(false));
                wire["no_claim"][name] = Value::Bool(true);
                holds &= serde_json::from_value::<QualificationReceipt>(wire.clone()).is_err();
                wire["no_claim"][name] = Value::Bool(false);
            }
            receipts += 1;
        }
        let found = format!(
            "{receipts} receipts, {} flags of {} bytes, all false",
            ALL_FLAG_NAMES.len(),
            std::mem::size_of::<NoClaimFlags>()
        );
        Ok(Outcome::synthetic(Ok(found), holds))
    }

    /// The licence check on an export of the captured catalogues themselves.
    fn raw_export(&self) -> Result<Outcome, String> {
        let failed = |e: DataContractError| format!("{}: {}", e.code, e.message);
        let Table {
            source_id,
            content_sha256,
            ..
        } = self.document("crsqc")?;
        let path = self.tree.join("registries/sources.toml");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (registry, _) = decode_sources_registry_strict(&text).map_err(failed)?;
        let source = registry
            .sources
            .iter()
            .find(|source| source.source_id == source_id)
            .ok_or_else(|| format!("no source {source_id}"))?;
        let licences = LicenceSet::try_from_source(
            &source_id,
            &source.licence,
            &source.terms_url,
            Vec::new(),
            None,
        )
        .map_err(failed)?;
        let public_cut = cut(&source_id, &content_sha256);
        let export = |export_mode| {
            evaluate_g_data_lic(&LicenceCheckRequest {
                corpus_id: "gate-qual-01",
                source_ids: std::slice::from_ref(&source_id),
                licence_set: &licences,
                export_mode,
                artifact_class: "source_document",
                purpose: "publication",
                recipient: "public",
                access_time: PosixNanos(0),
                notice_bundle: None,
                verbatim_bytes: 0,
                max_t3_verbatim_bytes: 0,
                required_record_licences: &[],
            })
        };
        let refused = export(ExportMode::RawOrExpressive).err();
        let facts = export(ExportMode::DerivedClaimsOnly).err();
        Ok(Outcome {
            // Facts still need a grant, which is another matter.
            holds: facts.map(|e| e.code) != refused.as_ref().map(|e| e.code.clone()),
            result: match refused {
                Some(e) => Err(Refused {
                    code: e.code,
                    exit: e.exit_code,
                    why: e.reason,
                }),
                None => Ok("exported".into()),
            },
            public_cut: Some(public_cut),
        })
    }

    fn outcome(&self, case: &str) -> Result<Outcome, String> {
        let average = |property, fixture: &str, reading: &str| -> Result<Outcome, String> {
            let lots = self.given(fixture)?.lots(reading)?;
            Ok(self.average(property, &lots))
        };
        let (indices, durability) = (
            "qual-04-response-indices",
            "qual-07-durability-false-friends",
        );
        match case {
            "ka-agg-15" => self.additive(),
            "qual-05-shape" => self.shape(None),
            "qual-06-gravity" => self.gravity(None),
            "qual-08-pit-report" => self.pit_report(false),
            "qual-08-riprap-in-time" => self.riprap(false),
            "qual-09-two-programs" => self.two_programs(),
            "qual-10-flags" => self.flags(),
            "qual-12-lists" => self.lists(None),
            "qual-13-no-claim" => self.no_claim(),
            "neg-c136-mix" => self.dry_sieve(),
            "neg-sand-equivalent" => {
                let given = self.given("qual-02-sand-equivalent")?;
                let lots =
                    given.components("dry_mass_st", "observed_value", given.text("/method_id")?)?;
                Ok(self.average(Property::SandEquivalent, &lots))
            }
            "neg-pi-average" => average(Property::PlasticityIndex, indices, "pi"),
            "neg-mbv-average" => average(Property::MethyleneBlueValue, indices, "mbv"),
            "neg-organic-average" => average(Property::OrganicImpurities, indices, "organic_plate"),
            "neg-non-plastic-zero" => {
                let result = PlasticityIndex::NonPlastic.number();
                let result = result.map(|number| number.to_string());
                Ok(Outcome::synthetic(result, true))
            }
            "neg-shape-count" => self.shape(Some("basis")),
            "neg-shape-ratio" => self.shape(Some("ratio")),
            "neg-gravity-dry-weights" => self.gravity(Some("dry-weights")),
            "neg-gravity-mislabelled" => self.gravity(Some("mislabelled")),
            "neg-la-average" => average(Property::LosAngeles, durability, "la"),
            "neg-soundness-average" => average(Property::SulfateSoundness, durability, "soundness"),
            "neg-micro-deval-average" => average(Property::MicroDeval, durability, "micro_deval"),
            "neg-asr-average" => average(Property::AlkaliSilicaReactivity, durability, "asr"),
            "neg-hma-wearing" => self.pit_report(true),
            "neg-riprap-expired" => self.riprap(true),
            "neg-without-tables" => self.without_tables(),
            "neg-no-program" => self.nameless(|card| card.agency_catalog_program = None),
            "neg-no-table" => self.nameless(|card| card.table_id = None),
            "neg-no-column" => self.nameless(|card| card.column_id = None),
            "neg-no-edition" => self.nameless(|card| card.method_edition = None),
            "neg-no-flag" => self.nameless(|card| card.project_testing_flagged = None),
            "neg-adot-qualified" => self.lists(Some("adot")),
            "neg-kytc-qualified" => self.lists(Some("kytc")),
            "neg-raw-export" => self.raw_export(),
            other => match other.strip_prefix("neg-swap-") {
                Some(label) => self.swap(label),
                None => Err(format!("unknown case {other}")),
            },
        }
    }
}

/// A result at the limit passes with nothing to spare, and one unit beyond it fails.
fn at_the_limit(criterion: &Criterion) -> bool {
    let (limit, beyond) = match criterion.limit {
        Limit::AtMost(limit) => (limit, limit.plus(Ratio::ONE)),
        Limit::AtLeast(limit) => (limit, limit.minus(Ratio::ONE)),
    };
    let check = |value| {
        let observed = BTreeMap::from([(criterion.property.clone(), value)]);
        spec_check(std::slice::from_ref(criterion), &observed)
    };
    let nothing_to_spare = SpecCheckOutcome::Pass {
        margin_by_criterion: BTreeMap::from([(criterion.property.clone(), Ratio::ZERO)]),
    };
    let breached = SpecCheckOutcome::Fail {
        breached: vec![criterion.property.clone()],
    };
    check(limit) == Ok(nothing_to_spare) && beyond.map(check) == Some(Ok(breached))
}

impl Cases for Battery {
    const MODE: &'static str = "gate-qual-01-m0-v1";

    fn names(&self) -> Vec<String> {
        NAMES.map(String::from).to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        let outcome = self.outcome(case)?;
        let receipt = outcome.receipt(case);
        let report = json!({
            "synthetic": receipt.synthetic,
            "public_cut": outcome.public_cut,
            "receipt": receipt,
        });
        let (exit_code, refusal_code, found) = match outcome.result {
            Ok(found) => (0, None, found),
            Err(refused) => (refused.exit.into(), Some(refused.code), refused.why),
        };
        Ok(Finding {
            exit_code,
            refusal_code,
            found,
            holds: outcome.holds,
            report,
        })
    }
}

fn main() -> ExitCode {
    external_case::run(&["--rows"], |mut options: Options| Battery {
        rows: options.own.remove(0).into(),
        tree: options.tree,
        tables: OnceCell::new(),
    })
}
