//! Explicit native JSON tables. Raw scalar tokens never pass through binary floats;
//! duplicate decoded keys are rejected throughout the document before selection.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::corpus::quarantine_worker::{
    JsonTableProvenance, JsonTableSelection, JsonTableShape,
};
use serde::Deserializer as _;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::value::RawValue;

use crate::dialect::DialectRow;
use crate::{FQUARRY_REF_261, FQUARRY_REF_265, IngestError, sha256_wire_digest};

const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;
const MAX_DECODED_BYTES: usize = 64 * 1024 * 1024;
const MAX_TABLE_BYTES: usize = 128 * 1024 * 1024;
const MAX_CELL_BYTES: usize = 1024 * 1024;
const MAX_NODES: usize = 4_000_000;
const MAX_DEPTH: usize = 64;
const MAX_ROWS: usize = 250_000;
const MAX_COLUMNS: usize = 256;
const MAX_CELLS: usize = 2_000_000;

pub(super) struct DecodedTable {
    pub text: String,
    pub provenance: JsonTableProvenance,
    pub numeric_raw_for_scan: Vec<String>,
    pub normalized_pii_values: Vec<String>,
    pub null_cells: BTreeSet<(u64, usize)>,
}

pub(super) fn looks_like_json(raw: &[u8]) -> bool {
    let raw = raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(raw);
    matches!(
        raw.iter().copied().find(|byte| !byte.is_ascii_whitespace()),
        Some(b'{' | b'[')
    )
}

pub(super) fn decode_table(
    raw: &[u8],
    selection: &JsonTableSelection,
    dialect: &DialectRow,
) -> Result<DecodedTable, IngestError> {
    selection
        .validate()
        .map_err(|_| refusal("invalid_json_table_selection"))?;
    if !matches!(
        dialect.container.as_str(),
        "json" | "json_or_html" | "csv_or_json" | "arcgis_json_or_csv"
    ) || dialect.encoding != "utf-8"
        || dialect.delimiter != ","
    {
        return Err(refusal("json_table_requires_registered_json_dialect"));
    }
    if dialect.container == "arcgis_json_or_csv"
        && selection.shape != JsonTableShape::ArcgisFeatureSet
    {
        return Err(refusal("arcgis_json_requires_feature_set_selection"));
    }
    if raw.len() > MAX_INPUT_BYTES || selection.columns.len() > MAX_COLUMNS {
        return Err(refusal("json_table_budget_exceeded"));
    }
    let root: &RawValue =
        serde_json::from_slice(raw).map_err(|_| refusal("invalid_json_document"))?;
    validate_node(root, &mut ValidationBudget::default(), 0)
        .map_err(|_| refusal("json_document_structure_or_budget_invalid"))?;
    if selection.shape == JsonTableShape::BlsSeries {
        if !dialect.pii_drop_columns.is_empty() {
            return Err(refusal("bls_series_has_no_personal_fields_to_drop"));
        }
        return decode_bls_series(raw, root, selection);
    }
    let selected = resolve_pointer(
        root,
        &selection.pointer,
        selection.shape == JsonTableShape::ArcgisFeatureSet,
    )?;
    let records = match selection.shape {
        JsonTableShape::RecordArray | JsonTableShape::BlsSeries => selected,
        JsonTableShape::ArcgisFeatureSet => {
            let envelope = object_values(selected, MAX_COLUMNS)?;
            validate_arcgis_status(&envelope)?;
            *envelope
                .get("features")
                .ok_or_else(|| refusal("missing_arcgis_features"))?
        }
    };
    let rows = array_values(records, MAX_ROWS)?;
    if rows
        .len()
        .checked_mul(selection.columns.len())
        .is_none_or(|count| count > MAX_CELLS)
    {
        return Err(refusal("json_selected_cell_budget_exceeded"));
    }
    let pii: BTreeSet<String> = dialect
        .pii_drop_columns
        .iter()
        .map(|name| name.to_ascii_uppercase())
        .collect();
    for column in &selection.columns {
        if pii.contains(&column.field.trim().to_ascii_uppercase())
            && !pii.contains(&column.output_header.to_ascii_uppercase())
        {
            return Err(IngestError::new(
                FQUARRY_REF_265,
                7,
                "G-DATA-CONF",
                "json_pii_column_mapping_refused",
                "A native personal-contact field cannot be renamed into a retained output column",
                "fquarry data dialect list",
            ));
        }
    }
    let mut text = String::new();
    append_row(
        &mut text,
        selection
            .columns
            .iter()
            .map(|column| column.output_header.as_str()),
    )?;
    let mut numeric_raw_for_scan = Vec::new();
    let mut normalized_pii_values = Vec::new();
    let mut null_cells = BTreeSet::new();
    for (row_index, row) in rows.iter().enumerate() {
        let row = if selection.shape == JsonTableShape::ArcgisFeatureSet {
            let feature = object_values(row, MAX_COLUMNS)?;
            if feature
                .keys()
                .any(|key| key != "attributes" && key != "geometry")
            {
                return Err(refusal("unsupported_arcgis_feature_field"));
            }
            *feature
                .get("attributes")
                .ok_or_else(|| refusal("missing_arcgis_attributes"))?
        } else {
            row
        };
        let fields = object_values(row, MAX_COLUMNS)?;
        if fields.len() != selection.columns.len()
            || selection
                .columns
                .iter()
                .any(|column| !fields.contains_key(&column.field))
        {
            return Err(refusal("json_record_fields_do_not_match_selection"));
        }
        let mut values = Vec::with_capacity(selection.columns.len());
        for (column_index, column) in selection.columns.iter().enumerate() {
            let token = fields[&column.field].get();
            let is_numeric = matches!(token.as_bytes().first(), Some(b'-' | b'0'..=b'9'));
            let value = match token.as_bytes().first() {
                Some(b'"') => serde_json::from_str::<String>(token)
                    .map_err(|_| refusal("invalid_json_string_cell"))?,
                Some(b'n') if token == "null" => {
                    null_cells.insert(((row_index + 1) as u64, column_index));
                    String::new()
                }
                Some(b't' | b'f') if matches!(token, "true" | "false") => token.to_owned(),
                Some(b'-' | b'0'..=b'9') => exact_numeric(token)?,
                _ => return Err(refusal("nested_json_cell_requires_another_table_contract")),
            };
            if value.len() > MAX_CELL_BYTES {
                return Err(refusal("json_cell_byte_budget_exceeded"));
            }
            if is_numeric && !pii.is_empty() {
                if pii.contains(&column.output_header.to_ascii_uppercase()) {
                    normalized_pii_values.push(token.to_ascii_lowercase());
                    normalized_pii_values.push(value.clone());
                } else {
                    numeric_raw_for_scan.push(token.to_ascii_lowercase());
                }
            }
            values.push(value);
        }
        append_row(&mut text, values.iter().map(String::as_str))?;
    }
    Ok(DecodedTable {
        text,
        provenance: JsonTableProvenance {
            document_sha256: sha256_wire_digest(raw),
            selected_rows: rows.len() as u64,
            selected_columns: selection.columns.len() as u64,
            null_cells: null_cells.len() as u64,
        },
        numeric_raw_for_scan,
        normalized_pii_values,
        null_cells,
    })
}

/// What one value of the BLS public data API comes with. The footnotes are a list of codes and texts there
/// and two cells here, with a line for each footnote.
const BLS_FIELDS: [&str; 8] = [
    "seriesID",
    "year",
    "period",
    "periodName",
    "latest",
    "value",
    "footnotes/code",
    "footnotes/text",
];

/// Reads a whole answer of the BLS public data API. Nothing in it is passed over: a request that failed, a
/// field or message that is not known here, or a selection that leaves out a field refuses.
fn decode_bls_series(
    raw: &[u8],
    root: &RawValue,
    selection: &JsonTableSelection,
) -> Result<DecodedTable, IngestError> {
    let order: Option<Vec<usize>> = selection
        .columns
        .iter()
        .map(|column| BLS_FIELDS.iter().position(|field| *field == column.field))
        .collect();
    // The fields of a selection are unique, so eight known ones are all of them.
    let order = order
        .filter(|order| order.len() == BLS_FIELDS.len() && selection.pointer.is_empty())
        .ok_or_else(|| refusal("bls_series_selection_must_take_every_field"))?;
    let answer = exact_object(
        root,
        &["Results", "message", "responseTime", "status"],
        "unknown_bls_answer_field",
    )?;
    if string_cell(answer["status"])? != "REQUEST_SUCCEEDED" {
        return Err(refusal("bls_request_did_not_succeed"));
    }
    let results = exact_object(answer["Results"], &["series"], "unknown_bls_answer_field")?;

    let mut text = String::new();
    append_row(
        &mut text,
        selection
            .columns
            .iter()
            .map(|column| column.output_header.as_str()),
    )?;
    let mut rows = 0;
    let mut series_seen = BTreeSet::new();
    let mut periods_seen = BTreeSet::new();
    let mut years_seen = BTreeSet::new();
    for series in array_values(results["series"], MAX_ROWS)? {
        let series = exact_object(series, &["data", "seriesID"], "unknown_bls_series_field")?;
        let id = string_cell(series["seriesID"])?;
        let records = array_values(series["data"], MAX_ROWS)?;
        if id.is_empty() || !series_seen.insert(id.clone()) || records.is_empty() {
            return Err(refusal("bls_series_is_empty_or_repeated"));
        }
        rows += records.len();
        if rows > MAX_ROWS || rows * BLS_FIELDS.len() > MAX_CELLS {
            return Err(refusal("json_selected_cell_budget_exceeded"));
        }
        for record in records {
            let cells = bls_record(&id, record)?;
            if !periods_seen.insert((id.clone(), cells[1].clone(), cells[2].clone())) {
                return Err(refusal("bls_period_is_repeated"));
            }
            years_seen.insert((id.clone(), cells[1].clone()));
            append_row(&mut text, order.iter().map(|field| cells[*field].as_str()))?;
        }
    }
    // The only message known here names a year without data. A year that has data contradicts it.
    for message in array_values(answer["message"], MAX_ROWS)? {
        let message = string_cell(message)?;
        let named = message
            .strip_prefix("No Data Available for Series ")
            .and_then(|rest| rest.split_once(" Year: "))
            .ok_or_else(|| refusal("unknown_bls_message"))?;
        let year = (named.0.to_owned(), named.1.to_owned());
        if !series_seen.contains(named.0) || years_seen.contains(&year) {
            return Err(refusal("bls_message_contradicts_the_series"));
        }
    }
    if rows == 0 {
        return Err(refusal("bls_series_is_empty_or_repeated"));
    }
    Ok(DecodedTable {
        text,
        provenance: JsonTableProvenance {
            document_sha256: sha256_wire_digest(raw),
            selected_rows: rows as u64,
            selected_columns: BLS_FIELDS.len() as u64,
            null_cells: 0,
        },
        numeric_raw_for_scan: Vec::new(),
        normalized_pii_values: Vec::new(),
        null_cells: BTreeSet::new(),
    })
}

/// The cells of one value, in the order of [`BLS_FIELDS`]. Only the newest value has the field `latest`.
fn bls_record(id: &str, record: &RawValue) -> Result<[String; 8], IngestError> {
    let mut fields = object_values(record, MAX_COLUMNS)?;
    let latest = match fields.remove("latest") {
        None => String::new(),
        Some(latest) => Some(string_cell(latest)?)
            .filter(|latest| latest == "true")
            .ok_or_else(|| refusal("unknown_bls_latest_flag"))?,
    };
    let names = ["footnotes", "period", "periodName", "value", "year"];
    if !fields.keys().map(String::as_str).eq(names) {
        return Err(refusal("unknown_bls_value_field"));
    }
    let (mut codes, mut texts) = (Vec::new(), Vec::new());
    for footnote in array_values(fields["footnotes"], MAX_COLUMNS)? {
        // BLS writes `[{}]` for a value without a footnote.
        if object_values(footnote, MAX_COLUMNS)?.is_empty() {
            continue;
        }
        let footnote = exact_object(footnote, &["code", "text"], "unknown_bls_footnote_field")?;
        codes.push(string_cell(footnote["code"])?);
        texts.push(string_cell(footnote["text"])?);
    }
    let one_line_each = |part: &String| !part.is_empty() && !part.contains(['\n', '\r']);
    if !codes.iter().chain(&texts).all(one_line_each) {
        return Err(refusal("bls_footnote_is_not_one_line"));
    }
    let cells = [
        id.to_owned(),
        string_cell(fields["year"])?,
        string_cell(fields["period"])?,
        string_cell(fields["periodName"])?,
        latest,
        string_cell(fields["value"])?,
        codes.join("\n"),
        texts.join("\n"),
    ];
    let [_, year, period, _, _, value, ..] = &cells;
    if year.len() != 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(refusal("bls_year_is_not_four_digits"));
    }
    if period.is_empty() || value.is_empty() {
        return Err(refusal("bls_period_or_value_is_empty"));
    }
    Ok(cells)
}

/// An object with exactly these keys, which are given in alphabetical order.
fn exact_object<'a>(
    value: &'a RawValue,
    keys: &[&str],
    reason: &'static str,
) -> Result<BTreeMap<String, &'a RawValue>, IngestError> {
    let object = object_values(value, MAX_COLUMNS)?;
    if !object.keys().map(String::as_str).eq(keys.iter().copied()) {
        return Err(refusal(reason));
    }
    Ok(object)
}

fn string_cell(value: &RawValue) -> Result<String, IngestError> {
    serde_json::from_str(value.get()).map_err(|_| refusal("invalid_json_string_cell"))
}

#[derive(Default)]
struct ValidationBudget {
    nodes: usize,
    decoded: usize,
}

impl ValidationBudget {
    fn decoded<E: de::Error>(&mut self, count: usize) -> Result<(), E> {
        self.decoded = self
            .decoded
            .checked_add(count)
            .ok_or_else(|| E::custom("JSON decoded budget"))?;
        if self.decoded > MAX_DECODED_BYTES {
            return Err(E::custom("JSON decoded budget"));
        }
        Ok(())
    }
}

fn validate_node(
    value: &RawValue,
    budget: &mut ValidationBudget,
    depth: usize,
) -> Result<(), serde_json::Error> {
    budget.nodes += 1;
    if depth > MAX_DEPTH || budget.nodes > MAX_NODES {
        return Err(de::Error::custom("JSON structural budget"));
    }
    let token = value.get();
    let mut decoder = serde_json::Deserializer::from_str(token);
    match token.as_bytes().first() {
        Some(b'{') => decoder.deserialize_map(DocumentVisitor { budget, depth }),
        Some(b'[') => decoder.deserialize_seq(DocumentVisitor { budget, depth }),
        Some(b'"') => {
            let text: String = serde_json::from_str(token)?;
            if text.len() > MAX_CELL_BYTES {
                return Err(de::Error::custom("JSON string budget"));
            }
            budget.decoded(text.len())
        }
        _ => budget.decoded(token.len()),
    }
}

struct DocumentVisitor<'a> {
    budget: &'a mut ValidationBudget,
    depth: usize,
}

impl<'de> Visitor<'de> for DocumentVisitor<'_> {
    type Value = ();
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("bounded JSON container")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let mut keys = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            self.budget.decoded::<A::Error>(key.len())?;
            if key.len() > MAX_CELL_BYTES || !keys.insert(key) {
                return Err(de::Error::custom("duplicate or over-budget JSON key"));
            }
            let raw: &RawValue = map.next_value()?;
            validate_node(raw, self.budget, self.depth + 1).map_err(de::Error::custom)?;
        }
        Ok(())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while let Some(raw) = seq.next_element::<&RawValue>()? {
            validate_node(raw, self.budget, self.depth + 1).map_err(de::Error::custom)?;
        }
        Ok(())
    }
}

fn validate_arcgis_status(envelope: &BTreeMap<String, &RawValue>) -> Result<(), IngestError> {
    if envelope.contains_key("error") {
        return Err(refusal("arcgis_error_response"));
    }
    if let Some(flag) = envelope.get("exceededTransferLimit") {
        match flag.get() {
            "false" => {}
            "true" => return Err(refusal("arcgis_truncated_response")),
            _ => return Err(refusal("invalid_arcgis_transfer_limit_flag")),
        }
    }
    Ok(())
}

fn resolve_pointer<'a>(
    mut value: &'a RawValue,
    pointer: &str,
    arcgis: bool,
) -> Result<&'a RawValue, IngestError> {
    if pointer.is_empty() {
        return Ok(value);
    }
    let path = pointer
        .strip_prefix('/')
        .ok_or_else(|| refusal("invalid_json_pointer"))?;
    for encoded in path.split('/') {
        // Selecting a nested result cannot discard an enclosing ArcGIS failure
        // or an explicit truncated-response declaration.
        if arcgis && value.get().starts_with('{') {
            validate_arcgis_status(&object_values(value, MAX_COLUMNS)?)?;
        }
        let mut decoded = String::new();
        let mut characters = encoded.chars();
        while let Some(character) = characters.next() {
            decoded.push(if character == '~' {
                match characters.next() {
                    Some('0') => '~',
                    Some('1') => '/',
                    _ => return Err(refusal("invalid_json_pointer_escape")),
                }
            } else {
                character
            });
        }
        let index = if decoded == "0"
            || (!decoded.starts_with('0') && decoded.bytes().all(|byte| byte.is_ascii_digit()))
        {
            decoded.parse::<usize>().ok()
        } else {
            None
        };
        let visitor = PointerStep {
            key: &decoded,
            index,
        };
        let mut decoder = serde_json::Deserializer::from_str(value.get());
        let next = match value.get().as_bytes().first() {
            Some(b'{') => decoder.deserialize_map(visitor),
            Some(b'[') => decoder.deserialize_seq(visitor),
            _ => return Err(refusal("json_pointer_crosses_scalar")),
        }
        .map_err(|_| refusal("invalid_json_pointer_container"))?;
        value = next.ok_or_else(|| refusal("json_pointer_not_found"))?;
    }
    Ok(value)
}

struct PointerStep<'a> {
    key: &'a str,
    index: Option<usize>,
}

impl<'de> Visitor<'de> for PointerStep<'_> {
    type Value = Option<&'de RawValue>;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("JSON pointer container")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut result = None;
        while let Some(key) = map.next_key::<String>()? {
            let value: &RawValue = map.next_value()?;
            if key == self.key {
                result = Some(value);
            }
        }
        Ok(result)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut result = None;
        let mut index = 0;
        while let Some(value) = seq.next_element::<&RawValue>()? {
            if self.index == Some(index) {
                result = Some(value);
            }
            index += 1;
        }
        Ok(result)
    }
}

fn object_values(
    value: &RawValue,
    limit: usize,
) -> Result<BTreeMap<String, &RawValue>, IngestError> {
    struct ObjectVisitor {
        limit: usize,
    }
    impl<'de> Visitor<'de> for ObjectVisitor {
        type Value = BTreeMap<String, &'de RawValue>;
        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("bounded JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut result = BTreeMap::new();
            while let Some(key) = map.next_key::<String>()? {
                if result.len() >= self.limit {
                    return Err(de::Error::custom("JSON field budget"));
                }
                let value: &RawValue = map.next_value()?;
                if result.insert(key, value).is_some() {
                    return Err(de::Error::custom("duplicate JSON key"));
                }
            }
            Ok(result)
        }
    }
    serde_json::Deserializer::from_str(value.get())
        .deserialize_map(ObjectVisitor { limit })
        .map_err(|_| refusal("invalid_or_over_budget_json_record"))
}

fn array_values(value: &RawValue, limit: usize) -> Result<Vec<&RawValue>, IngestError> {
    struct ArrayVisitor {
        limit: usize,
    }
    impl<'de> Visitor<'de> for ArrayVisitor {
        type Value = Vec<&'de RawValue>;
        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("bounded JSON array")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut result = Vec::new();
            while let Some(value) = seq.next_element::<&RawValue>()? {
                if result.len() >= self.limit {
                    return Err(de::Error::custom("JSON row budget"));
                }
                result.push(value);
            }
            Ok(result)
        }
    }
    serde_json::Deserializer::from_str(value.get())
        .deserialize_seq(ArrayVisitor { limit })
        .map_err(|_| refusal("invalid_or_over_budget_json_array"))
}

fn exact_numeric(token: &str) -> Result<String, IngestError> {
    if token.len() > 256 {
        return Err(refusal("json_numeric_token_budget_exceeded"));
    }
    let (negative, unsigned) = token
        .strip_prefix('-')
        .map_or((false, token), |value| (true, value));
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(index) => (
            &unsigned[..index],
            unsigned[index + 1..]
                .parse::<i32>()
                .map_err(|_| refusal("json_numeric_exponent_budget_exceeded"))?,
        ),
        None => (unsigned, 0),
    };
    if !(-10_000..=10_000).contains(&exponent) {
        return Err(refusal("json_numeric_exponent_budget_exceeded"));
    }
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{integer}{fraction}");
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Ok("0".to_owned());
    }
    let significant = digits.trim_end_matches('0');
    let scale =
        i64::from(exponent) - fraction.len() as i64 + (digits.len() - significant.len()) as i64;
    if scale < 0 {
        return Ok(token.to_owned());
    }
    if significant.len() as i64 + scale > 39 {
        return Err(refusal("json_integer_out_of_range"));
    }
    let mut expanded = String::new();
    if negative {
        expanded.push('-');
    }
    expanded.push_str(significant);
    for _ in 0..scale {
        expanded.push('0');
    }
    expanded
        .parse::<i128>()
        .map(|value| value.to_string())
        .map_err(|_| refusal("json_integer_out_of_range"))
}

pub(super) fn append_row<'a>(
    output: &mut String,
    values: impl Iterator<Item = &'a str>,
) -> Result<(), IngestError> {
    for (index, value) in values.enumerate() {
        let expansion = value
            .len()
            .checked_mul(2)
            .and_then(|size| size.checked_add(3));
        if expansion
            .and_then(|size| output.len().checked_add(size))
            .is_none_or(|size| size > MAX_TABLE_BYTES)
        {
            return Err(refusal("json_table_byte_budget_exceeded"));
        }
        if index != 0 {
            output.push(',');
        }
        output.push('"');
        for character in value.chars() {
            output.push(character);
            if character == '"' {
                output.push('"');
            }
        }
        output.push('"');
    }
    output.push('\n');
    Ok(())
}

pub(super) fn refusal(reason: &'static str) -> IngestError {
    IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        reason,
        "JSON input does not satisfy the explicitly selected, bounded table contract",
        "fquarry data dialect list",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structural_and_output_budgets_refuse_before_growth() {
        let number: &RawValue = serde_json::from_str("0").unwrap();
        let mut node_budget = ValidationBudget {
            nodes: MAX_NODES,
            decoded: 0,
        };
        assert!(validate_node(number, &mut node_budget, 0).is_err());
        let mut decoded_budget = ValidationBudget {
            nodes: 0,
            decoded: MAX_DECODED_BYTES,
        };
        assert!(validate_node(number, &mut decoded_budget, 0).is_err());
        assert!(validate_node(number, &mut ValidationBudget::default(), MAX_DEPTH + 1).is_err());
        let array: &RawValue = serde_json::from_str("[0,1]").unwrap();
        assert_eq!(array_values(array, 1).unwrap_err().code, FQUARRY_REF_261);
        let object: &RawValue = serde_json::from_str(r#"{"a":0,"b":1}"#).unwrap();
        assert_eq!(object_values(object, 1).unwrap_err().code, FQUARRY_REF_261);
    }
}
