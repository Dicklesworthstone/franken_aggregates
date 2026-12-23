//! What a judge of aggregate quality has to get right at M0 (BD-021.07, GATE-QUAL-01, §18.4, §18.8): the blend law of
//! each property, the basis of a specific gravity, test methods that only look alike, a criterion that nobody measured,
//! an approval that ran out, lists that are no approval, and ratings that belong to one program, table and column.
//!
//! `crates/xtask/examples/qual_case.rs` runs the cases of `gate-qual-01/` on this module. The types that carry a plan name
//! are this crate's own mirrors: BD-026, BD-027.01 and BD-027.02 make the production types and repeat these cases on
//! them. Fractions are exact. Nothing here approves a source, and every receipt carries the false-only [`NoClaimFlags`].

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

use fquarry_wire::noclaim::NoClaimFlags;
use serde::{Deserialize, Serialize};

/// The rule that a refusal enforces (§18.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// A property that does not add up, or numbers on different bases.
    Blend,
    /// Another test method, or a list that is no approval.
    Method,
    /// An approval that is expired, suspended or absent.
    Approval,
    /// A criterion without an observation.
    Criterion,
    /// A rating without its program, table, column, edition or asterisk.
    Catalogue,
}

impl Rule {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Blend => "FQUARRY-REF-115",
            Self::Method => "FQUARRY-REF-116",
            Self::Approval => "FQUARRY-REF-870",
            Self::Criterion => "FQUARRY-REF-871",
            Self::Catalogue => "FQUARRY-REF-872",
        }
    }

    pub const fn exit(self) -> u8 {
        match self {
            Self::Criterion => 4,
            _ => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub rule: Rule,
    pub why: String,
    /// What would give the missing answer.
    pub next: Option<&'static str>,
}

/// The way out for a property that does not blend.
pub const BLEND_TEST: &str =
    "use an admitted response of this blend, or test a representative blend";

fn refuse<T>(rule: Rule, why: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal {
        rule,
        why: why.into(),
        next: None,
    })
}

/// An exact fraction in lowest terms. An operation gives `None` when a term leaves `i128`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Ratio {
    num: i128,
    den: i128,
}

impl Ratio {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };

    pub fn new(num: i128, den: i128) -> Option<Self> {
        let (mut a, mut b) = (num.checked_abs()?, den.checked_abs()?);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        if den == 0 {
            return None;
        }
        let sign = den.signum();
        Some(Self {
            num: num / a * sign,
            den: den / a * sign,
        })
    }

    pub fn plus(self, other: Self) -> Option<Self> {
        let left = self.num.checked_mul(other.den)?;
        let right = other.num.checked_mul(self.den)?;
        Self::new(left.checked_add(right)?, self.den.checked_mul(other.den)?)
    }

    pub fn minus(self, other: Self) -> Option<Self> {
        self.plus(Self {
            num: other.num.checked_neg()?,
            den: other.den,
        })
    }

    pub fn times(self, other: Self) -> Option<Self> {
        // Reduced crosswise first, so that only the result has to fit.
        let left = Self::new(self.num, other.den)?;
        let right = Self::new(other.num, self.den)?;
        Self::new(
            left.num.checked_mul(right.num)?,
            left.den.checked_mul(right.den)?,
        )
    }

    pub fn over(self, other: Self) -> Option<Self> {
        self.times(Self::new(other.den, other.num)?)
    }
}

impl Ord for Ratio {
    /// By continued fractions, which form no product that could overflow.
    fn cmp(&self, other: &Self) -> Ordering {
        let (mut a, mut b) = (*self, *other);
        loop {
            let whole = a.num.div_euclid(a.den).cmp(&b.num.div_euclid(b.den));
            let rest = (a.num.rem_euclid(a.den), b.num.rem_euclid(b.den));
            if whole.is_ne() || rest.0 == 0 || rest.1 == 0 {
                return whole.then(rest.0.cmp(&rest.1));
            }
            // x/a < y/b exactly when b/y < a/x.
            (a, b) = (
                Self {
                    num: b.den,
                    den: rest.1,
                },
                Self {
                    num: a.den,
                    den: rest.0,
                },
            );
        }
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.den {
            1 => write!(f, "{}", self.num),
            den => write!(f, "{}/{den}", self.num),
        }
    }
}

impl FromStr for Ratio {
    type Err = String;

    /// `7/50`, `81` or `0.52`.
    fn from_str(text: &str) -> Result<Self, String> {
        let parsed = if let Some((num, den)) = text.split_once('/') {
            num.parse()
                .ok()
                .zip(den.parse().ok())
                .and_then(|(num, den)| Self::new(num, den))
        } else {
            let (whole, places) = text.split_once('.').unwrap_or((text, ""));
            let den = u32::try_from(places.len())
                .ok()
                .and_then(|places| 10i128.checked_pow(places));
            format!("{whole}{places}")
                .parse()
                .ok()
                .zip(den)
                .and_then(|(num, den)| Self::new(num, den))
        };
        parsed.ok_or_else(|| format!("`{text}` is not a fraction"))
    }
}

impl TryFrom<String> for Ratio {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Property {
    WashedFines,
    MeasuredClay,
    FlatOrElongated,
    SpecificGravity,
    SandEquivalent,
    PlasticityIndex,
    MethyleneBlueValue,
    OrganicImpurities,
    LosAngeles,
    SulfateSoundness,
    MicroDeval,
    AlkaliSilicaReactivity,
}

/// How a property of a blend follows from its components (ADR-QUAL-02).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixtureLaw {
    /// A mass that adds up over one dry denominator.
    ExtensiveComponentMass,
    /// The flagged share of the particles that the test may count.
    RatioWithEligibleDenominator,
    /// Volumes add up, so gravities blend harmonically: [`gravity`].
    DisplacementHarmonicSg,
    /// The reading of an index test. Without an admitted response there is no blend value.
    NonAdditive,
}

impl Property {
    pub const fn law(self) -> MixtureLaw {
        match self {
            Self::WashedFines | Self::MeasuredClay => MixtureLaw::ExtensiveComponentMass,
            Self::FlatOrElongated => MixtureLaw::RatioWithEligibleDenominator,
            Self::SpecificGravity => MixtureLaw::DisplacementHarmonicSg,
            Self::SandEquivalent
            | Self::PlasticityIndex
            | Self::MethyleneBlueValue
            | Self::OrganicImpurities
            | Self::LosAngeles
            | Self::SulfateSoundness
            | Self::MicroDeval
            | Self::AlkaliSilicaReactivity => MixtureLaw::NonAdditive,
        }
    }
}

/// One component of a blend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Component {
    /// The dry mass that the test may count.
    pub mass_st: Ratio,
    /// A share of that mass, or the reading of an index.
    pub value: Ratio,
    /// Everything that has to agree before two values are added: the test and its basis, and for a shape the ratio of
    /// dimensions and the sizes.
    pub method: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blend {
    pub part_st: Ratio,
    pub mass_st: Ratio,
    pub share: Ratio,
}

/// The mass-weighted sum of the values, whatever they are. Only [`blend`] says whether it means anything.
pub fn weighted(components: &[Component]) -> Option<Blend> {
    let mut part_st = Ratio::ZERO;
    let mut mass_st = Ratio::ZERO;
    for component in components {
        part_st = part_st.plus(component.mass_st.times(component.value)?)?;
        mass_st = mass_st.plus(component.mass_st)?;
    }
    Some(Blend {
        part_st,
        mass_st,
        share: part_st.over(mass_st)?,
    })
}

/// The property of the blend, if its law lets the components add up.
pub fn blend(property: Property, components: &[Component]) -> Result<Blend, Refusal> {
    match property.law() {
        MixtureLaw::ExtensiveComponentMass | MixtureLaw::RatioWithEligibleDenominator => {}
        MixtureLaw::DisplacementHarmonicSg => {
            return refuse(Rule::Blend, "a specific gravity blends by volume");
        }
        MixtureLaw::NonAdditive => {
            return Err(Refusal {
                rule: Rule::Blend,
                why: format!("{property:?} has no additive law"),
                next: Some(BLEND_TEST),
            });
        }
    }
    let Some(first) = components.first() else {
        return refuse(Rule::Blend, "a blend needs a component");
    };
    if let Some(other) = components.iter().find(|c| c.method != first.method) {
        return refuse(
            Rule::Blend,
            format!("`{}` does not add to `{}`", other.method, first.method),
        );
    }
    let share = Ratio::ZERO..=Ratio::ONE;
    if components
        .iter()
        .any(|c| c.mass_st <= Ratio::ZERO || !share.contains(&c.value))
    {
        return refuse(Rule::Blend, "a component is no share of a positive mass");
    }
    weighted(components).map_or_else(|| refuse(Rule::Blend, "the sum does not fit"), Ok)
}

/// The plasticity index of a sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlasticityIndex {
    /// No plastic limit could be found. That is a finding, and not an index of zero (ADR-QUAL-02 item 7).
    NonPlastic,
    Index(Ratio),
}

impl PlasticityIndex {
    pub fn number(self) -> Result<Ratio, Refusal> {
        match self {
            Self::Index(value) => Ok(value),
            Self::NonPlastic => refuse(Rule::Method, "non-plastic is not a number"),
        }
    }
}

/// The state of the mass in the numerator of a bulk specific gravity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SgNumeratorBasis {
    OvenDry,
    Ssd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stone {
    pub od_mass_st: Ratio,
    pub g_sb_od: Ratio,
    /// Water in the pores over dry mass.
    pub absorption: Ratio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendGravity {
    /// The bulk volume of the blend, as the mass of that much water.
    pub displacement: Ratio,
    pub absorption: Ratio,
    pub g_sb_od: Ratio,
    pub g_sb_ssd: Ratio,
}

/// The bulk gravities of a blend: the volumes of the components add up, and so does the water in their pores.
pub fn gravity(stones: &[Stone]) -> Result<BlendGravity, Refusal> {
    if stones.is_empty()
        || stones.iter().any(|stone| {
            stone.od_mass_st <= Ratio::ZERO
                || stone.g_sb_od <= Ratio::ZERO
                || stone.absorption < Ratio::ZERO
        })
    {
        return refuse(
            Rule::Blend,
            "a stone needs a mass, a gravity and an absorption",
        );
    }
    let sums = || {
        let mut sums = [Ratio::ZERO; 3];
        for stone in stones {
            let water = stone.od_mass_st.times(stone.absorption)?;
            let volume = stone.od_mass_st.over(stone.g_sb_od)?;
            for (sum, term) in sums.iter_mut().zip([stone.od_mass_st, water, volume]) {
                *sum = sum.plus(term)?;
            }
        }
        let [dry, water, displacement] = sums;
        Some(BlendGravity {
            displacement,
            absorption: water.over(dry)?,
            g_sb_od: dry.over(displacement)?,
            g_sb_ssd: dry.plus(water)?.over(displacement)?,
        })
    };
    sums().map_or_else(|| refuse(Rule::Blend, "the gravity does not fit"), Ok)
}

impl BlendGravity {
    /// Whether `value` is the gravity on this basis.
    pub fn accept(&self, basis: SgNumeratorBasis, value: Ratio) -> Result<(), Refusal> {
        let true_value = match basis {
            SgNumeratorBasis::OvenDry => self.g_sb_od,
            SgNumeratorBasis::Ssd => self.g_sb_ssd,
        };
        if value == true_value {
            return Ok(());
        }
        refuse(
            Rule::Blend,
            format!("{value} is not the {basis:?} gravity {true_value}"),
        )
    }
}

/// The tempting mistake: gravities of saturated stone averaged harmonically with dry masses.
pub fn dry_weighted_ssd(stones: &[Stone]) -> Option<Ratio> {
    let (mut dry, mut volume) = (Ratio::ZERO, Ratio::ZERO);
    for stone in stones {
        let g_sb_ssd = stone.g_sb_od.times(Ratio::ONE.plus(stone.absorption)?)?;
        dry = dry.plus(stone.od_mass_st)?;
        volume = volume.plus(stone.od_mass_st.over(g_sb_ssd)?)?;
    }
    dry.over(volume)
}

/// A result answers for its own test method only.
pub fn same_method(asked: &str, offered: &str) -> Result<(), Refusal> {
    if asked == offered {
        return Ok(());
    }
    refuse(
        Rule::Method,
        format!("{offered} does not answer for {asked}"),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limit {
    AtMost(Ratio),
    AtLeast(Ratio),
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub property: String,
    pub limit: Limit,
}

/// What a specification says of a set of observations. Equality at a limit passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecCheckOutcome {
    Pass {
        margin_by_criterion: BTreeMap<String, Ratio>,
    },
    Fail {
        breached: Vec<String>,
    },
    /// No criterion is breached, and at least one has no observation.
    Indeterminate {
        gaps: Vec<String>,
    },
}

pub fn spec_check(
    criteria: &[Criterion],
    observed: &BTreeMap<String, Ratio>,
) -> Result<SpecCheckOutcome, Refusal> {
    let (mut margin_by_criterion, mut breached, mut gaps) =
        (BTreeMap::new(), Vec::new(), Vec::new());
    for Criterion { property, limit } in criteria {
        let Some(&value) = observed.get(property) else {
            gaps.push(property.clone());
            continue;
        };
        let margin = match *limit {
            Limit::AtMost(limit) => limit.minus(value),
            Limit::AtLeast(limit) => value.minus(limit),
        };
        match margin {
            Some(margin) if margin >= Ratio::ZERO => {
                margin_by_criterion.insert(property.clone(), margin);
            }
            Some(_) => breached.push(property.clone()),
            None => {
                return refuse(
                    Rule::Criterion,
                    format!("the margin of {property} does not fit"),
                );
            }
        }
    }
    Ok(if !breached.is_empty() {
        SpecCheckOutcome::Fail { breached }
    } else if !gaps.is_empty() || criteria.is_empty() {
        SpecCheckOutcome::Indeterminate { gaps }
    } else {
        SpecCheckOutcome::Pass {
            margin_by_criterion,
        }
    })
}

impl SpecCheckOutcome {
    /// An open criterion ends the check with FQUARRY-REF-871. A breach is an answer, not a refusal.
    pub fn decided(&self) -> Result<bool, Refusal> {
        match self {
            Self::Pass { .. } => Ok(true),
            Self::Fail { .. } => Ok(false),
            Self::Indeterminate { gaps } => Err(Refusal {
                rule: Rule::Criterion,
                why: format!("not reported: {}", gaps.join(", ")),
                next: Some("test what is missing"),
            }),
        }
    }
}

/// A calendar day, written `2026-08-20`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct Day {
    year: u16,
    month: u8,
    day: u8,
}

impl FromStr for Day {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let mut parts = text.split('-');
        let mut next = |digits: usize| {
            parts
                .next()
                .filter(|part| part.len() == digits && part.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|part| part.parse::<u16>().ok())
        };
        let (year, month, day) = (next(4), next(2), next(2));
        match (year, month, day, parts.next()) {
            (Some(year), Some(month @ 1..=12), Some(day @ 1..=31), None) => Ok(Self {
                year,
                month: month as u8,
                day: day as u8,
            }),
            _ => Err(format!("`{text}` is not a day")),
        }
    }
}

impl TryFrom<String> for Day {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// What an agency's word about a source amounts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalState {
    Qualified,
    ConditionalProjectTest,
    Suspended,
    Expired,
    EnvironmentalClearedOnly,
    DirectoryOnly,
}

/// One use of one source, with the days between which its tests hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approval {
    pub state: ApprovalState,
    pub tested_on: Day,
    pub expires_on: Day,
}

impl Approval {
    pub fn state_on(&self, shipped: Day) -> ApprovalState {
        match self.state {
            ApprovalState::Qualified | ApprovalState::ConditionalProjectTest
                if shipped > self.expires_on =>
            {
                ApprovalState::Expired
            }
            state => state,
        }
    }

    /// Whether the approval covers a shipment on that day.
    pub fn covers(&self, shipped: Day) -> Result<(), Refusal> {
        match self.state_on(shipped) {
            _ if shipped < self.tested_on => refuse(
                Rule::Approval,
                format!("not tested before {}", self.tested_on),
            ),
            ApprovalState::Qualified => Ok(()),
            ApprovalState::ConditionalProjectTest => {
                refuse(Rule::Criterion, "the project's own test is missing")
            }
            ApprovalState::Expired => {
                refuse(Rule::Approval, format!("expired on {}", self.expires_on))
            }
            ApprovalState::Suspended => refuse(Rule::Approval, "suspended"),
            state => refuse(Rule::Method, format!("{state:?} is no approval")),
        }
    }
}

/// What kind of list an agency published.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum SourceList {
    ApprovedProducts,
    /// The land was cleared for digging. Nobody tested the material for it.
    EnvironmentalClearance,
    /// Names and places.
    Directory,
}

impl SourceList {
    pub const fn state(self) -> ApprovalState {
        match self {
            Self::ApprovedProducts => ApprovalState::Qualified,
            Self::EnvironmentalClearance => ApprovalState::EnvironmentalClearedOnly,
            Self::Directory => ApprovalState::DirectoryOnly,
        }
    }

    /// Whether an entry of this list may be read as `claimed`.
    pub fn admit(self, claimed: ApprovalState) -> Result<ApprovalState, Refusal> {
        if claimed == self.state() {
            return Ok(claimed);
        }
        refuse(
            Rule::Method,
            format!("an entry is {:?}, not {claimed:?}", self.state()),
        )
    }
}

/// A printed rating, and whether an asterisk asks for a project test of this one property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rating {
    pub printed: String,
    pub project_testing_flagged: bool,
}

impl Rating {
    pub fn new(cell: &str) -> Self {
        let printed = cell.strip_suffix('*');
        Self {
            printed: printed.unwrap_or(cell).into(),
            project_testing_flagged: printed.is_some(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueRow {
    pub table_id: Option<String>,
    /// Codes are strings: `0050317` is not `50317`.
    pub producer_code: String,
    pub material_codes: Vec<String>,
    /// One for each column of the catalogue.
    pub ratings: Vec<Rating>,
}

/// One edition of one program's ratings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalogue {
    pub issuer: String,
    pub agency_catalog_program: String,
    pub method_edition: String,
    pub columns: Vec<String>,
    pub rows: Vec<CatalogueRow>,
}

/// The rows of a catalogue under `(producer code, material code)`.
pub type Keyed<'a> = BTreeMap<(&'a str, &'a str), &'a CatalogueRow>;

/// What names one rating (§18.4). None of it can be left out.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CatalogClaimIdentity {
    pub issuer: String,
    pub agency_catalog_program: String,
    pub table_id: String,
    pub column_id: String,
    pub method_edition: String,
    pub producer_code: String,
    pub material_code: String,
    pub project_testing_flagged: bool,
}

/// A rating as somebody hands it over, perhaps without all that names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogCard {
    pub issuer: String,
    pub agency_catalog_program: Option<String>,
    pub table_id: Option<String>,
    pub column_id: Option<String>,
    pub method_edition: Option<String>,
    pub producer_code: String,
    pub material_code: String,
    pub project_testing_flagged: Option<bool>,
}

impl CatalogCard {
    pub fn identity(self) -> Result<CatalogClaimIdentity, Refusal> {
        fn given<T>(axis: Option<T>, name: &str) -> Result<T, Refusal> {
            axis.map_or_else(|| refuse(Rule::Catalogue, format!("no {name}")), Ok)
        }
        Ok(CatalogClaimIdentity {
            issuer: self.issuer,
            agency_catalog_program: given(self.agency_catalog_program, "program")?,
            table_id: given(self.table_id, "table")?,
            column_id: given(self.column_id, "column")?,
            method_edition: given(self.method_edition, "edition")?,
            producer_code: self.producer_code,
            material_code: self.material_code,
            project_testing_flagged: given(self.project_testing_flagged, "flag")?,
        })
    }
}

impl Catalogue {
    /// The rows of these tables only. Another table of the same document can have other columns.
    pub fn only(&self, tables: RangeInclusive<u32>) -> Self {
        let mut chosen = self.clone();
        chosen.rows.retain(|row| {
            row.table_id
                .as_ref()
                .and_then(|table| table.parse().ok())
                .is_some_and(|table| tables.contains(&table))
        });
        chosen
    }

    /// Every key with its one row. A row without a table, and two rows for one key, are refused: the same columns of two
    /// tables can hold different things.
    pub fn keyed(&self) -> Result<Keyed<'_>, Refusal> {
        let mut keyed = Keyed::new();
        for row in &self.rows {
            if row.table_id.is_none() || row.ratings.len() != self.columns.len() {
                return refuse(Rule::Catalogue, "a row without its table or its columns");
            }
            for material in &row.material_codes {
                if keyed.insert((&row.producer_code, material), row).is_some() {
                    return refuse(
                        Rule::Catalogue,
                        format!("two rows for {}/{material}", row.producer_code),
                    );
                }
            }
        }
        Ok(keyed)
    }

    /// The careless reading: rows of any table by position, and the last one wins.
    pub fn last_row_wins(&self) -> Keyed<'_> {
        self.rows
            .iter()
            .flat_map(|row| {
                row.material_codes
                    .iter()
                    .map(move |material| ((row.producer_code.as_str(), material.as_str()), row))
            })
            .collect()
    }

    pub fn column(&self, column_id: &str) -> Result<usize, Refusal> {
        self.columns
            .iter()
            .position(|column| column == column_id)
            .map_or_else(
                || refuse(Rule::Catalogue, format!("no column {column_id}")),
                Ok,
            )
    }

    fn row(&self, producer_code: &str, material_code: &str) -> Result<&CatalogueRow, Refusal> {
        self.keyed()?
            .get(&(producer_code, material_code))
            .copied()
            .map_or_else(
                || {
                    refuse(
                        Rule::Catalogue,
                        format!("no row for {producer_code}/{material_code}"),
                    )
                },
                Ok,
            )
    }

    /// One rating of the catalogue, with everything that names it.
    pub fn card(
        &self,
        producer_code: &str,
        material_code: &str,
        column_id: &str,
    ) -> Result<(CatalogCard, &Rating), Refusal> {
        let column = self.column(column_id)?;
        let row = self.row(producer_code, material_code)?;
        let rating = &row.ratings[column];
        let card = CatalogCard {
            issuer: self.issuer.clone(),
            agency_catalog_program: Some(self.agency_catalog_program.clone()),
            table_id: row.table_id.clone(),
            column_id: Some(column_id.into()),
            method_edition: Some(self.method_edition.clone()),
            producer_code: producer_code.into(),
            material_code: material_code.into(),
            project_testing_flagged: Some(rating.project_testing_flagged),
        };
        Ok((card, rating))
    }

    /// The rating that `claim` names, if the catalogue prints it exactly so.
    pub fn rating(&self, claim: &CatalogClaimIdentity) -> Result<&Rating, Refusal> {
        let (card, rating) =
            self.card(&claim.producer_code, &claim.material_code, &claim.column_id)?;
        if card.identity()? == *claim {
            return Ok(rating);
        }
        refuse(
            Rule::Catalogue,
            format!("the catalogue does not print {} like that", claim.column_id),
        )
    }
}

/// How far two programs agree on the sources that both rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub keys: usize,
    /// For each pair of columns, the keys whose two numbers differ.
    pub by_column: Vec<usize>,
    /// Keys that differ in at least one pair.
    pub any: usize,
    /// Keys with a number everywhere and no difference.
    pub equal: Vec<String>,
}

/// Compare pairs of columns by number. The asterisk is no part of a number, and a cell without one is not compared.
pub fn difference(left: &Keyed<'_>, right: &Keyed<'_>, columns: &[(usize, usize)]) -> Difference {
    let mut found = Difference {
        keys: 0,
        by_column: vec![0; columns.len()],
        any: 0,
        equal: Vec::new(),
    };
    for (key, a) in left {
        let Some(b) = right.get(key) else { continue };
        found.keys += 1;
        let number = |row: &CatalogueRow, column: usize| {
            row.ratings
                .get(column)
                .and_then(|rating| rating.printed.parse::<Ratio>().ok())
        };
        let same: Vec<Option<bool>> = columns
            .iter()
            .map(|&(x, y)| number(a, x).zip(number(b, y)).map(|(x, y)| x == y))
            .collect();
        for (count, same) in found.by_column.iter_mut().zip(&same) {
            *count += usize::from(*same == Some(false));
        }
        found.any += usize::from(same.contains(&Some(false)));
        if same.iter().all(|same| *same == Some(true)) {
            found.equal.push(format!("{}/{}", key.0, key.1));
        }
    }
    found
}

/// The record of one check. It never says that a source is qualified or that anybody complied with anything (INV-QUAL-4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualificationReceipt {
    pub case: String,
    pub synthetic: bool,
    pub refusal_code: Option<String>,
    pub no_claim: NoClaimFlags,
}
