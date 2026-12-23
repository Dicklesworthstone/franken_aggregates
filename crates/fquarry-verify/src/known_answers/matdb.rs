//! What a reader of FrankenSim's compiled packs has to get right (BD-021.08, GATE-MATDB-01, §18.8, §37.4, §37.7): the
//! profile of a manifest, the native identities, the program-scoped selector index, the comparison with the original
//! record, and the `Estimated` ceiling.
//!
//! `crates/xtask/examples/matdb_case.rs` runs the pinned `matdb-pack` and reads its packs with this module. The types that
//! carry a plan name are this crate's own mirrors: BD-026 makes the production types and the `fquarry-materials` reader.
//! The layout is written down here from `crates/fs-matdb/src/{lib,pack,cards,model_pack}.rs` and
//! `xtask/src/matdb_pack.rs` at the pin, and no FrankenSim crate is linked. The reader takes what this battery needs, one
//! scalar per claim, constant within its validity and without a stated uncertainty, and refuses everything else.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::hex::encode_hex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::gates::bundle::VERIFY_BUDGET;
use crate::known_answers::blake3_wire_digest;
use crate::plan_evidence::SourcePin;

/// The compiler's semantics at the pin (E319, `xtask/src/matdb_pack.rs:107@1db0c116`).
pub const COMPILER_SEMANTICS: u32 = 13;

const NATIVE: &str = "org.frankensim.fs-matdb.";
const LITERAL: &str = "org.frankensim.xtask.matdb-pack.source-literal.v1";
const SI: &str = "SI-six-base[m,kg,s,K,A,mol]";
/// The native token of an absolute temperature: version 1, kelvin to the first power, kind 1, a static value.
const ABSOLUTE_TEMPERATURE: [u8; 12] = [1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1];

/// The rule that a refusal enforces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The manifest's profile or its redistribution record.
    Profile,
    /// The complete program-scoped key and the claim that it names.
    Selector,
    /// No number without a verified unit.
    Unit,
    /// Nothing above `Estimated`.
    Ceiling,
    /// The bytes and identities of a compiled artifact.
    Parity,
}

impl Rule {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Profile => "FQUARRY-REF-873",
            Self::Selector => "FQUARRY-REF-872",
            Self::Unit => "FQUARRY-REF-204",
            Self::Ceiling => "FQUARRY-REF-210",
            Self::Parity => "FQUARRY-REF-233",
        }
    }

    pub const fn exit(self) -> u8 {
        match self {
            Self::Parity => 8,
            _ => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub rule: Rule,
    pub why: String,
}

fn refuse<T>(rule: Rule, why: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal {
        rule,
        why: why.into(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Material,
    Constitutive,
}

/// The version of a manifest and the one profile of its sources (E315–E319): a manifest above v1 takes no
/// `constitutive-v1` source, sources of two profiles never share a pack, and redistribution has to be `permitted`.
pub fn classify(manifest: &str) -> Result<(u32, Profile), Refusal> {
    let mut lines = manifest.lines();
    let version = lines
        .next()
        .and_then(|header| header.strip_prefix("frankensim.matdb-manifest.v"))
        .and_then(|number| (1..=9).find(|version: &u32| version.to_string() == number));
    let Some(version) = version else {
        return refuse(
            Rule::Profile,
            "the header names no manifest version from 1 to 9",
        );
    };
    let (mut policies, mut profiles) = (Vec::new(), BTreeSet::new());
    for line in lines {
        match *line.split('\t').collect::<Vec<_>>() {
            ["redistribution", policy, _terms] => policies.push(policy),
            ["source", _id, _path, profile] => {
                profiles.insert(profile);
            }
            _ => {}
        }
    }
    if policies != ["permitted"] {
        return refuse(Rule::Profile, "redistribution is not `permitted`");
    }
    let profiles: Vec<_> = profiles.into_iter().collect();
    match (version, profiles.as_slice()) {
        (_, ["material-tsv-v1"]) => Ok((version, Profile::Material)),
        (1, ["constitutive-v1"]) => Ok((version, Profile::Constitutive)),
        _ => refuse(
            Rule::Profile,
            format!("a v{version} manifest does not take the profiles {profiles:?}"),
        ),
    }
}

/// A native identity: BLAKE3 key derivation with the format's domain as its context.
pub type Id = [u8; 32];
/// Exponents of m, kg, s, K, A and mol.
pub type Dims = [i8; 6];

fn wire(id: &Id) -> WireDigest {
    WireDigest::parse_hex(&encode_hex(id)).expect("32 bytes are 64 hex digits")
}

fn digest<T: Serialize>(value: &T) -> WireDigest {
    blake3_wire_digest(
        &to_jcs_bytes(value, VERIFY_BUDGET).expect("a plain value has canonical JSON"),
    )
}

/// The payload of a native identity: each part after its length in 64 bits.
#[derive(Default)]
struct Parts(Vec<u8>);

impl Parts {
    fn of(parts: &[&[u8]]) -> Self {
        let mut payload = Self::default();
        for part in parts {
            payload.add(part);
        }
        payload
    }

    fn add(&mut self, part: &[u8]) {
        self.0.extend((part.len() as u64).to_le_bytes());
        self.0.extend(part);
    }

    fn add_provenance(&mut self, provenance: &Provenance) {
        self.add(provenance.source.as_bytes());
        self.add(provenance.licence.as_bytes());
        if let Some(artifact) = &provenance.artifact {
            self.add(artifact);
        }
    }

    fn add_validity(&mut self, validity: &[Bound]) {
        for bound in validity {
            self.add(bound.axis.as_bytes());
            self.add(&bound.lower.to_le_bytes());
            self.add(&bound.upper.to_le_bytes());
        }
    }

    /// Refuses a record that is not the one its stored identity names.
    fn check(&self, domain: &str, stored: &Id) -> Result<(), Refusal> {
        if blake3::derive_key(&format!("{NATIVE}{domain}"), &self.0) == *stored {
            return Ok(());
        }
        refuse(
            Rule::Parity,
            format!("a record is not the {domain} that its identity names"),
        )
    }
}

fn dims_bytes(dims: Dims) -> [u8; 6] {
    dims.map(i8::cast_unsigned)
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], Refusal> {
        let Some((head, rest)) = self.0.split_at_checked(count) else {
            return refuse(Rule::Parity, "the pack ends inside a record");
        };
        self.0 = rest;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Refusal> {
        Ok(self
            .take(N)?
            .try_into()
            .expect("as many bytes as asked for"))
    }

    fn byte(&mut self) -> Result<u8, Refusal> {
        let [byte] = self.array()?;
        Ok(byte)
    }

    fn count(&mut self) -> Result<u32, Refusal> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    fn number(&mut self) -> Result<f64, Refusal> {
        Ok(f64::from_le_bytes(self.array()?))
    }

    fn dims(&mut self) -> Result<Dims, Refusal> {
        Ok(self.array()?.map(u8::cast_signed))
    }

    fn text(&mut self) -> Result<String, Refusal> {
        let length = self.count()? as usize;
        String::from_utf8(self.take(length)?.to_vec())
            .or_else(|_| refuse(Rule::Parity, "a text of the pack is not UTF-8"))
    }

    fn list<T>(
        &mut self,
        item: impl Fn(&mut Self) -> Result<T, Refusal>,
    ) -> Result<Vec<T>, Refusal> {
        let count = self.count()?;
        (0..count).map(|_| item(self)).collect()
    }

    fn optional<T>(
        &mut self,
        item: impl Fn(&mut Self) -> Result<T, Refusal>,
    ) -> Result<Option<T>, Refusal> {
        match self.byte()? {
            0 => Ok(None),
            1 => item(self).map(Some),
            _ => refuse(
                Rule::Parity,
                "an optional field is neither absent nor present",
            ),
        }
    }

    /// The byte that has to be `expected` in a pack that this reader covers.
    fn covered(&mut self, expected: u8, what: &str) -> Result<(), Refusal> {
        if self.byte()? == expected {
            return Ok(());
        }
        refuse(Rule::Parity, format!("this reader covers only {what}"))
    }

    fn end(&self) -> Result<(), Refusal> {
        if self.0.is_empty() {
            return Ok(());
        }
        refuse(Rule::Parity, "the pack goes on after its last record")
    }
}

/// The start of a pack and its identity.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub digest: WireDigest,
    pub schema: u32,
    pub pack_id: String,
    pub compiler: String,
    pub terms: String,
}

impl Head {
    /// Refuses `bytes` unless they are the whole pack that `expected` names with all its 64 digits.
    fn read(
        reader: &mut Reader<'_>,
        expected: &str,
        magic: &[u8; 8],
        kind: &str,
        schemas: RangeInclusive<u32>,
    ) -> Result<Self, Refusal> {
        let bytes = reader.0;
        if reader.array::<8>()? != *magic {
            return refuse(Rule::Parity, format!("this is no {kind}"));
        }
        let schema = reader.count()?;
        if !schemas.contains(&schema) {
            return refuse(
                Rule::Parity,
                format!("this reader does not cover {kind}.v{schema}"),
            );
        }
        let digest = wire(&blake3::derive_key(
            &format!("{NATIVE}{kind}.v{schema}"),
            bytes,
        ));
        if digest.as_str() != expected {
            return refuse(
                Rule::Parity,
                format!("the pack is {digest}, not {expected}"),
            );
        }
        let (pack_id, compiler) = (reader.text()?, reader.text()?);
        let _source_envelope: Id = reader.array()?;
        Ok(Self {
            digest,
            schema,
            pack_id,
            compiler,
            terms: reader.text()?,
        })
    }

    /// Refuses a pack with another name, compiler or right of redistribution than the one that was written down.
    fn check(&self, facts: &PackFacts) -> Result<(), Refusal> {
        if (&self.pack_id, &self.compiler, &self.terms)
            == (&facts.pack_id, &facts.compiler, &facts.terms)
        {
            return Ok(());
        }
        refuse(Rule::Parity, format!("another pack than {}", facts.pack_id))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    pub source: String,
    pub licence: String,
    pub artifact: Option<Id>,
}

impl Provenance {
    fn read(reader: &mut Reader<'_>) -> Result<Self, Refusal> {
        Ok(Self {
            source: reader.text()?,
            licence: reader.text()?,
            artifact: reader.optional(Reader::array)?,
        })
    }

    fn states(&self, facts: &PackFacts) -> bool {
        self.source == facts.source && self.licence == facts.licence && self.artifact.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub id: Id,
    pub specimen: String,
    pub method: String,
    pub record: Id,
    pub caveats: String,
    pub provenance: Provenance,
}

impl Observation {
    fn read(reader: &mut Reader<'_>) -> Result<Self, Refusal> {
        let one = Self {
            id: reader.array()?,
            specimen: reader.text()?,
            method: reader.text()?,
            record: reader.array()?,
            caveats: reader.text()?,
            provenance: Provenance::read(reader)?,
        };
        let mut parts = Parts::of(&[
            one.specimen.as_bytes(),
            one.method.as_bytes(),
            &one.record,
            one.caveats.as_bytes(),
            one.provenance.source.as_bytes(),
            one.provenance.licence.as_bytes(),
        ]);
        // The format adds this one without a length.
        parts.0.extend(one.provenance.artifact.iter().flatten());
        parts.check("observation-dataset.v1", &one.id)?;
        Ok(one)
    }
}

/// One axis of a validity domain, in SI. `quantity` is the native type of a typed axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Bound {
    pub axis: String,
    pub lower: f64,
    pub upper: f64,
    pub quantity: Option<[u8; 12]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub id: Id,
    pub property: String,
    pub dims: Dims,
    pub value: f64,
    pub validity: Vec<Bound>,
    pub observations: Vec<Id>,
    pub provenance: Provenance,
}

impl Claim {
    fn read(reader: &mut Reader<'_>, schema: u32) -> Result<Self, Refusal> {
        let (id, property, dims) = (reader.array()?, reader.text()?, reader.dims()?);
        let key: Option<[u8; 12]> = (schema >= 2).then(|| reader.array()).transpose()?;
        reader.covered(0, "scalar claims")?;
        let (value, value_dims) = (reader.number()?, reader.dims()?);
        let validity = reader.list(|reader| {
            Ok(Bound {
                axis: reader.text()?,
                lower: reader.number()?,
                upper: reader.number()?,
                quantity: match schema {
                    3 => reader.optional(Reader::array)?,
                    _ => None,
                },
            })
        })?;
        reader.covered(0, "claims without a stated uncertainty")?;
        reader.covered(1, "values that are constant within their validity")?;
        let observations: Vec<Id> = reader.list(Reader::array)?;
        let provenance = Provenance::read(reader)?;

        let mut parts = Parts::of(&[
            property.as_bytes(),
            &dims_bytes(dims),
            b"scalar",
            &value.to_le_bytes(),
            &dims_bytes(value_dims),
        ]);
        parts.add_validity(&validity);
        parts.add(b"unstated");
        parts.add(b"constant-within-validity");
        for observation in &observations {
            parts.add(observation);
        }
        parts.add_provenance(&provenance);
        let typed: Vec<_> = validity
            .iter()
            .filter_map(|bound| Some((bound.axis.as_bytes(), bound.quantity?)))
            .collect();
        // Byte 7 of a key says whether it has a meaning beyond its dimensions.
        let key = key.filter(|key| !typed.is_empty() || key[7] != 0);
        if let Some(key) = &key {
            parts.add(key);
        }
        if !typed.is_empty() {
            parts.add(&(typed.len() as u64).to_le_bytes());
            for (axis, quantity) in &typed {
                parts.add(axis);
                parts.add(quantity);
            }
        }
        let version = match (key, typed.is_empty()) {
            (_, false) => 3,
            (Some(_), true) => 2,
            (None, true) => 1,
        };
        parts.check(&format!("property-claim.v{version}"), &id)?;
        if dims != value_dims {
            return refuse(
                Rule::Parity,
                format!("{property} has a value of other dimensions"),
            );
        }
        Ok(Self {
            id,
            property,
            dims,
            value,
            validity,
            observations,
            provenance,
        })
    }
}

/// The number of a record that a conversion belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    Value,
    Parameter(String),
    Lower(String),
    Upper(String),
}

impl Field {
    fn bound(reader: &mut Reader<'_>) -> Result<Self, Refusal> {
        let axis = reader.text()?;
        match reader.byte()? {
            0 => Ok(Self::Lower(axis)),
            1 => Ok(Self::Upper(axis)),
            _ => refuse(Rule::Parity, "a bound is neither lower nor upper"),
        }
    }
}

/// How the compiler made one SI number of a source number: `si = source * scale + offset`.
#[derive(Clone, Debug, PartialEq)]
pub struct Conversion {
    /// The claim or model.
    pub of: Id,
    pub field: Field,
    /// Identity of the source number with its unit, as they were written.
    pub literal: Id,
    pub dims: Dims,
    pub scale: f64,
    pub offset: f64,
    pub unit: String,
}

impl Conversion {
    fn read(reader: &mut Reader<'_>, of: Id, field: Field) -> Result<Self, Refusal> {
        let one = Self {
            of,
            field,
            literal: reader.array()?,
            dims: reader.dims()?,
            scale: reader.number()?,
            offset: reader.number()?,
            unit: reader.text()?,
        };
        if reader.text()? != SI {
            return refuse(Rule::Parity, format!("this reader covers only {SI}"));
        }
        reader.covered(0, "values without a source frame")?;
        reader.covered(0, "values without a target frame")?;
        Ok(one)
    }
}

/// Scale to SI and dimensions of the units in this battery's records.
fn si_unit(unit: &str) -> Option<(f64, Dims)> {
    Some(match unit {
        "%" => (1e-2, [0; 6]),
        "K" => (1.0, [0, 0, 0, 1, 0, 0]),
        "m" => (1.0, [1, 0, 0, 0, 0, 0]),
        "kW*h/Mg" => (3_600.0, [2, 0, -2, 0, 0, 0]), // J/kg
        _ => return None,
    })
}

/// `number unit` in SI, if the pack has one conversion for that field and it is the conversion of exactly this text.
fn converted(
    conversions: &[Conversion],
    of: &Id,
    field: &Field,
    number: &str,
    unit: &str,
) -> Option<(f64, Dims)> {
    let (scale, dims) = si_unit(unit)?;
    let si = number.parse::<f64>().ok()? * scale;
    let mut kept = conversions
        .iter()
        .filter(|one| one.of == *of && one.field == *field);
    let (Some(one), None) = (kept.next(), kept.next()) else {
        return None;
    };
    let literal = Parts::of(&[number.as_bytes(), unit.as_bytes()]);
    let as_written = one.literal == blake3::derive_key(LITERAL, &literal.0)
        && one.unit == unit
        && one.dims == dims
        && one.scale.to_bits() == scale.to_bits()
        && one.offset.to_bits() == 0;
    as_written.then_some((si, dims))
}

/// A compiled `material-tsv-v1` pack.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialPack {
    pub head: Head,
    pub observations: Vec<Observation>,
    pub claims: Vec<Claim>,
    pub conversions: Vec<Conversion>,
}

impl MaterialPack {
    pub fn read(expected: &str, bytes: &[u8]) -> Result<Self, Refusal> {
        let mut reader = Reader(bytes);
        let head = Head::read(
            &mut reader,
            expected,
            b"FSMATPK\0",
            "normalized-pack",
            1..=3,
        )?;
        let observations = reader.list(Observation::read)?;
        let claims = reader.list(|reader| Claim::read(reader, head.schema))?;
        if reader.count()? != 0 {
            return refuse(Rule::Parity, "this reader covers no joint statistics");
        }
        let conversions = reader.list(|reader| {
            let kind = reader.byte()?;
            let of = reader.array()?;
            let field = match kind {
                0 => {
                    reader.covered(0, "conversions of scalars")?;
                    Field::Value
                }
                2 => Field::bound(reader)?,
                _ => return refuse(Rule::Parity, "this reader covers only values and bounds"),
            };
            Conversion::read(reader, of, field)
        })?;
        reader.end()?;
        Ok(Self {
            head,
            observations,
            claims,
            conversions,
        })
    }
}

/// A law with its parameters, which has no internal state.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub id: Id,
    pub law: String,
    pub law_version: u32,
    pub parameters: Vec<(String, f64, Dims)>,
    pub validity: Vec<Bound>,
    pub provenance: Provenance,
}

impl Model {
    fn read(reader: &mut Reader<'_>) -> Result<Self, Refusal> {
        let id = reader.array()?;
        let (law, law_version) = (reader.text()?, reader.count()?);
        let parameters =
            reader.list(|reader| Ok((reader.text()?, reader.number()?, reader.dims()?)))?;
        let state_version = reader.count()?;
        reader.covered(0, "models that start without internal state")?;
        let validity = reader.list(|reader| {
            Ok(Bound {
                axis: reader.text()?,
                lower: reader.number()?,
                upper: reader.number()?,
                quantity: None,
            })
        })?;
        let sources: Vec<Id> = reader.list(Reader::array)?;
        let provenance = Provenance::read(reader)?;

        let mut parts = Parts::of(&[law.as_bytes(), &law_version.to_le_bytes()]);
        for (name, value, dims) in &parameters {
            parts.add(name.as_bytes());
            parts.add(&value.to_le_bytes());
            parts.add(&dims_bytes(*dims));
        }
        parts.add(&state_version.to_le_bytes());
        parts.add(b"zero-internal-state");
        parts.add_validity(&validity);
        for source in &sources {
            parts.add(source);
        }
        parts.add_provenance(&provenance);
        parts.check("constitutive-model-card.v1", &id)?;
        Ok(Self {
            id,
            law,
            law_version,
            parameters,
            validity,
            provenance,
        })
    }
}

/// A compiled `constitutive-v1` pack.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelPack {
    pub head: Head,
    pub models: Vec<Model>,
    pub conversions: Vec<Conversion>,
}

impl ModelPack {
    pub fn read(expected: &str, bytes: &[u8]) -> Result<Self, Refusal> {
        let mut reader = Reader(bytes);
        let head = Head::read(
            &mut reader,
            expected,
            b"FSMODPK\0",
            "normalized-model-pack",
            1..=1,
        )?;
        let models = reader.list(Model::read)?;
        let conversions = reader.list(|reader| {
            let kind = reader.byte()?;
            let of = reader.array()?;
            let field = match kind {
                0 => Field::Parameter(reader.text()?),
                1 => Field::bound(reader)?,
                _ => return refuse(Rule::Parity, "a conversion is of no parameter or bound"),
            };
            Conversion::read(reader, of, field)
        })?;
        reader.end()?;
        Ok(Self {
            head,
            models,
            conversions,
        })
    }
}

/// What was written down about a pack before any compiler ran.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackFacts {
    /// Whether the records were made up for a test.
    pub synthetic: bool,
    pub pack_id: String,
    pub compiler: String,
    /// The terms of its `redistribution` record.
    pub terms: String,
    pub licence: String,
    /// The locator that each record of the pack carries.
    pub source: String,
}

/// The transcribed validity on one axis. The numbers are the source's text.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interval {
    pub axis: String,
    pub unit: String,
    pub lower: String,
    pub upper: String,
}

impl Interval {
    fn describes(
        &self,
        of: &Id,
        validity: &[Bound],
        quantity: Option<[u8; 12]>,
        conversions: &[Conversion],
    ) -> bool {
        let end = |field: fn(String) -> Field, number: &str, si: f64| {
            converted(
                conversions,
                of,
                &field(self.axis.clone()),
                number,
                &self.unit,
            )
            .is_some_and(|(value, _)| value.to_bits() == si.to_bits())
        };
        matches!(validity, [bound] if bound.axis == self.axis
            && bound.quantity == quantity
            && end(Field::Lower, &self.lower, bound.lower)
            && end(Field::Upper, &self.upper, bound.upper))
    }
}

/// The catalogue key of a cell (§18.4, ADJ-X1-2). The codes are texts, because their leading zeros count.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogClaimIdentity {
    pub issuer: String,
    pub agency_catalog_program: String,
    pub table_id: String,
    pub column_id: String,
    pub method_edition: String,
    pub producer_code: String,
    pub material_code: String,
    pub published_at: String,
    pub valid_until: Option<String>,
    /// The catalogue's `*` on this cell.
    pub project_testing_flagged: bool,
}

/// What a query has to name. The end of validity and the `*` come back with the answer.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selector {
    pub issuer: String,
    pub agency_catalog_program: String,
    pub table_id: String,
    pub column_id: String,
    pub method_edition: String,
    pub producer_code: String,
    pub material_code: String,
    pub published_at: String,
    pub property: String,
}

impl Selector {
    pub fn of(identity: &CatalogClaimIdentity, property: &str) -> Self {
        let identity = identity.clone();
        Self {
            issuer: identity.issuer,
            agency_catalog_program: identity.agency_catalog_program,
            table_id: identity.table_id,
            column_id: identity.column_id,
            method_edition: identity.method_edition,
            producer_code: identity.producer_code,
            material_code: identity.material_code,
            published_at: identity.published_at,
            property: property.into(),
        }
    }

    /// Read a query. Each field has to be there, as a text that is not empty.
    pub fn from_json(query: &Value) -> Result<Self, Refusal> {
        if let Some((field, _)) = query
            .as_object()
            .and_then(|fields| fields.iter().find(|(_, value)| **value == ""))
        {
            return refuse(Rule::Selector, format!("`{field}` is empty"));
        }
        Self::deserialize(query).or_else(|error| refuse(Rule::Selector, error.to_string()))
    }
}

/// One catalogue cell with the claim that a pack has for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexEntry {
    pub identity: CatalogClaimIdentity,
    pub property: String,
    /// Identity of the whole material pack.
    pub pack: WireDigest,
    pub claim: WireDigest,
}

/// The canonical selector index (§37.4): sorted, with one entry for each complete key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct SelectorIndex(Vec<IndexEntry>);

impl SelectorIndex {
    /// Refuses two entries that one query would select, whether they are equal or not.
    pub fn new(mut entries: Vec<IndexEntry>) -> Result<Self, Refusal> {
        entries.sort();
        let mut keys = BTreeSet::new();
        for entry in &entries {
            let key = Selector::of(&entry.identity, &entry.property);
            if let Some(key) = keys.replace(key) {
                return refuse(Rule::Selector, format!("two entries for {key:?}"));
            }
        }
        Ok(Self(entries))
    }

    pub fn entries(&self) -> &[IndexEntry] {
        &self.0
    }

    pub fn digest(&self) -> WireDigest {
        digest(self)
    }

    pub fn resolve(&self, selector: &Selector) -> Result<&IndexEntry, Refusal> {
        self.0
            .iter()
            .find(|entry| Selector::of(&entry.identity, &entry.property) == *selector)
            .map_or_else(
                || refuse(Rule::Selector, format!("no entry for {selector:?}")),
                Ok,
            )
    }
}

/// The claim that a catalogue cell was written into.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimRecord {
    pub specimen: String,
    pub method: String,
    pub caveats: String,
    pub validity: Interval,
}

/// One transcribed catalogue cell. A cell whose reporting unit is not verified has neither a unit nor a claim.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CellRecord {
    pub identity: CatalogClaimIdentity,
    pub property: String,
    /// The catalogue's text.
    pub reported: String,
    pub unit: Option<String>,
    pub claim: Option<ClaimRecord>,
}

impl CellRecord {
    pub fn selector(&self) -> Selector {
        Selector::of(&self.identity, &self.property)
    }

    /// Whether `claim` is this cell: its observation, source, conditions, and the value as the conversion of its text.
    fn describes(&self, claim: &Claim, pack: &MaterialPack, facts: &PackFacts) -> bool {
        let (Some(unit), Some(record), [seen]) =
            (&self.unit, &self.claim, claim.observations.as_slice())
        else {
            return false;
        };
        let observed = pack.observations.iter().any(|one| {
            one.id == *seen
                && one.specimen == record.specimen
                && one.method == record.method
                && one.caveats == record.caveats
                && one.provenance.states(facts)
        });
        observed
            && claim.property == self.property
            && claim.provenance.states(facts)
            && converted(
                &pack.conversions,
                &claim.id,
                &Field::Value,
                &self.reported,
                unit,
            )
            .is_some_and(|(si, dims)| si.to_bits() == claim.value.to_bits() && dims == claim.dims)
            && record.validity.describes(
                &claim.id,
                &claim.validity,
                Some(ABSOLUTE_TEMPERATURE),
                &pack.conversions,
            )
    }
}

/// `material_records.json`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialRecords {
    /// The edition of the catalogue.
    pub edition: String,
    pub pack: PackFacts,
    pub records: Vec<CellRecord>,
}

/// FrankenSim's evidence classes, lowest first (`crates/fs-evidence/src/color.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Evidence {
    Estimated,
    Validated,
    Verified,
}

/// The receipt of one read (§37.4), with a digest of all its other fields.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggdbReadReceipt {
    pub bundle: WireDigest,
    pub query: WireDigest,
    pub claim: WireDigest,
    pub source: String,
    pub disposition: Evidence,
    pub digest: WireDigest,
}

impl AggdbReadReceipt {
    fn new(bundle: &WireDigest, query: WireDigest, claim: &Id, source: &str) -> Self {
        let mut receipt = Self {
            bundle: bundle.clone(),
            query,
            claim: wire(claim),
            source: source.into(),
            disposition: Evidence::Estimated,
            digest: bundle.clone(),
        };
        receipt.digest = receipt.usage();
        receipt
    }

    fn usage(&self) -> WireDigest {
        digest(&json!({
            "bundle": self.bundle,
            "query": self.query,
            "claim": self.claim,
            "source": self.source,
            "disposition": self.disposition,
        }))
    }

    /// Read a receipt. Its digest has to be the whole 32-byte digest of the other fields.
    pub fn from_json(receipt: &Value) -> Result<Self, Refusal> {
        let receipt = Self::deserialize(receipt)
            .or_else(|error| refuse(Rule::Parity, format!("no usage receipt: {error}")))?;
        if receipt.digest == receipt.usage() {
            return Ok(receipt);
        }
        refuse(
            Rule::Parity,
            "the digest is not the one of this usage receipt",
        )
    }
}

/// A number from a pack.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// The key of a catalogue cell. A law has none.
    pub identity: Option<CatalogClaimIdentity>,
    pub reported: String,
    pub unit: String,
    /// The SI value that the pack holds.
    pub value: f64,
    pub dims: Dims,
    pub evidence: Evidence,
    pub receipt: AggdbReadReceipt,
}

impl Answer {
    /// The same number as evidence of another class, which has to be `Estimated` for everything from a pack.
    pub fn as_evidence(self, evidence: Evidence) -> Result<Self, Refusal> {
        if evidence <= Evidence::Estimated {
            return Ok(self);
        }
        refuse(
            Rule::Ceiling,
            format!("a pack supports `Estimated`, not `{evidence:?}`"),
        )
    }
}

/// A material pack with its index and the original records.
#[derive(Clone, Debug)]
pub struct Catalogue {
    pub pack: MaterialPack,
    pub index: SelectorIndex,
    pub given: MaterialRecords,
}

impl Catalogue {
    /// Index `pack`. Each record with a verified unit has to be exactly one claim, and the pack has no other claim.
    pub fn open(pack: MaterialPack, given: MaterialRecords) -> Result<Self, Refusal> {
        pack.head.check(&given.pack)?;
        let mut entries = Vec::new();
        for record in given.records.iter().filter(|record| record.claim.is_some()) {
            let mut claims = pack
                .claims
                .iter()
                .filter(|claim| record.describes(claim, &pack, &given.pack));
            let (Some(claim), None) = (claims.next(), claims.next()) else {
                return refuse(
                    Rule::Selector,
                    format!("not one claim for {:?}", record.selector()),
                );
            };
            entries.push(IndexEntry {
                identity: record.identity.clone(),
                property: record.property.clone(),
                pack: pack.head.digest.clone(),
                claim: wire(&claim.id),
            });
        }
        if entries.len() != pack.claims.len() {
            return refuse(Rule::Parity, "the pack has a claim that no record has");
        }
        Ok(Self {
            index: SelectorIndex::new(entries)?,
            pack,
            given,
        })
    }

    fn record(&self, selector: &Selector) -> Option<&CellRecord> {
        self.given
            .records
            .iter()
            .find(|record| record.selector() == *selector)
    }

    /// The text of a cell as the catalogue has it.
    pub fn text(&self, selector: &Selector) -> Result<&str, Refusal> {
        self.record(selector).map_or_else(
            || refuse(Rule::Selector, format!("no cell for {selector:?}")),
            |record| Ok(record.reported.as_str()),
        )
    }

    /// The number of a cell: the claim that the index names, checked against the original record.
    pub fn read(&self, selector: &Selector, bundle: &WireDigest) -> Result<Answer, Refusal> {
        let record = self.record(selector);
        if record.is_some_and(|record| record.unit.is_none()) {
            return refuse(
                Rule::Unit,
                format!(
                    "the reporting unit of `{}` is not verified",
                    selector.property
                ),
            );
        }
        let entry = self.index.resolve(selector)?;
        let claim =
            self.pack.claims.iter().find(|claim| {
                entry.pack == self.pack.head.digest && wire(&claim.id) == entry.claim
            });
        let Some(claim) = claim else {
            return refuse(
                Rule::Selector,
                format!("the pack has no claim {}", entry.claim),
            );
        };
        let original = record.and_then(|record| Some((record, record.unit.as_ref()?)));
        let Some((record, unit)) = original.filter(|(record, _)| {
            record.identity == entry.identity
                && record.describes(claim, &self.pack, &self.given.pack)
        }) else {
            return refuse(
                Rule::Selector,
                format!(
                    "claim {} is not the original record of {selector:?}",
                    entry.claim
                ),
            );
        };
        Ok(Answer {
            identity: Some(record.identity.clone()),
            reported: record.reported.clone(),
            unit: unit.clone(),
            value: claim.value,
            dims: claim.dims,
            evidence: Evidence::Estimated,
            receipt: AggdbReadReceipt::new(
                bundle,
                digest(selector),
                &claim.id,
                &claim.provenance.source,
            ),
        })
    }
}

/// `constitutive_records.json`: one law with one parameter and one validity axis.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConstitutiveRecord {
    pub pack: PackFacts,
    pub law: String,
    pub law_version: u32,
    pub parameter: String,
    pub reported: String,
    pub unit: String,
    pub validity: Interval,
}

impl ConstitutiveRecord {
    /// The parameter of the one model in `pack`, checked against this record.
    pub fn read(&self, pack: &ModelPack, bundle: &WireDigest) -> Result<Answer, Refusal> {
        pack.head.check(&self.pack)?;
        let field = Field::Parameter(self.parameter.clone());
        let kept = &pack.conversions;
        let read = match pack.models.as_slice() {
            [model]
                if model.law == self.law
                    && model.law_version == self.law_version
                    && model.provenance.states(&self.pack)
                    && self
                        .validity
                        .describes(&model.id, &model.validity, None, kept) =>
            {
                match model.parameters.as_slice() {
                    [(name, value, dims)] if *name == self.parameter => {
                        converted(kept, &model.id, &field, &self.reported, &self.unit)
                            .filter(|(si, si_dims)| {
                                si.to_bits() == value.to_bits() && si_dims == dims
                            })
                            .map(|(value, dims)| (model, value, dims))
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        let Some((model, value, dims)) = read else {
            return refuse(Rule::Parity, format!("the pack is not one `{}`", self.law));
        };
        let query = json!({
            "law": self.law,
            "law_version": self.law_version,
            "parameter": self.parameter,
        });
        Ok(Answer {
            identity: None,
            reported: self.reported.clone(),
            unit: self.unit.clone(),
            value,
            dims,
            evidence: Evidence::Estimated,
            receipt: AggdbReadReceipt::new(
                bundle,
                digest(&query),
                &model.id,
                &model.provenance.source,
            ),
        })
    }
}

/// The bundle of both packs (§18.4, ADJ-X1-1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggdbBundleManifest {
    pub bundle_id: String,
    pub synthetic: bool,
    /// Of the source files, by path.
    pub source_root_digest: WireDigest,
    pub material_pack_v3_digest: WireDigest,
    pub constitutive_pack_v1_digest: WireDigest,
    pub selector_index_digest: WireDigest,
    pub compiler_pin: SourcePin,
    /// SHA-256 of the compiler that wrote both packs.
    pub compiler_binary: WireDigest,
    pub compiler_semantics_version: u32,
    pub edition: String,
    /// Of the receipts of all reads.
    pub usage_receipt_blake3: WireDigest,
    pub licence_tier: String,
    /// Of the licence that permits the redistribution of the sources.
    pub rights: WireDigest,
}

/// What a bundle is made of.
#[derive(Clone, Copy, Debug)]
pub struct BundleParts<'a> {
    pub sources: &'a BTreeMap<String, Vec<u8>>,
    pub licence: &'a [u8],
    pub licence_tier: &'a str,
    pub catalogue: &'a Catalogue,
    pub constitutive: &'a ModelPack,
    pub law: &'a ConstitutiveRecord,
    pub compiler_pin: &'a SourcePin,
    pub compiler_binary: &'a WireDigest,
}

impl AggdbBundleManifest {
    pub fn new(parts: &BundleParts<'_>, receipts: &[AggdbReadReceipt]) -> Result<Self, Refusal> {
        let (material, constitutive) = (&parts.catalogue.pack.head, &parts.constitutive.head);
        if material.schema != 3 {
            return refuse(Rule::Parity, "the material pack is not of schema 3");
        }
        let sources: BTreeMap<_, _> = parts
            .sources
            .iter()
            .map(|(path, bytes)| (path, blake3_wire_digest(bytes)))
            .collect();
        Ok(Self {
            bundle_id: format!("{}+{}", material.pack_id, constitutive.pack_id),
            synthetic: parts.catalogue.given.pack.synthetic || parts.law.pack.synthetic,
            source_root_digest: digest(&sources),
            material_pack_v3_digest: material.digest.clone(),
            constitutive_pack_v1_digest: constitutive.digest.clone(),
            selector_index_digest: parts.catalogue.index.digest(),
            compiler_pin: parts.compiler_pin.clone(),
            compiler_binary: parts.compiler_binary.clone(),
            compiler_semantics_version: COMPILER_SEMANTICS,
            edition: parts.catalogue.given.edition.clone(),
            usage_receipt_blake3: digest(&receipts),
            licence_tier: parts.licence_tier.into(),
            rights: blake3_wire_digest(parts.licence),
        })
    }

    /// What a read receipt names as its bundle: this manifest without the digest of the receipts.
    pub fn contents(&self) -> WireDigest {
        let mut contents = json!(self);
        if let Some(fields) = contents.as_object_mut() {
            fields.remove("usage_receipt_blake3");
        }
        digest(&contents)
    }

    /// Refuses a manifest that does not bind exactly these parts and reads.
    pub fn check(
        &self,
        parts: &BundleParts<'_>,
        receipts: &[AggdbReadReceipt],
    ) -> Result<(), Refusal> {
        let (given, bound) = (json!(self), json!(Self::new(parts, receipts)?));
        let other = given
            .as_object()
            .into_iter()
            .flatten()
            .find(|(field, value)| bound[field.as_str()] != **value);
        if let Some((field, _)) = other {
            return refuse(Rule::Parity, format!("`{field}` is of something else"));
        }
        let contents = self.contents();
        if receipts.is_empty()
            || receipts
                .iter()
                .any(|read| read.bundle != contents || read.digest != read.usage())
        {
            return refuse(
                Rule::Parity,
                "a read of this bundle has no receipt that names it",
            );
        }
        Ok(())
    }
}
