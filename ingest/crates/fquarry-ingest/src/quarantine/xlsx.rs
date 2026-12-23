//! Bounded, explicitly scoped SpreadsheetML tables; no worksheet/header guessing,
//! formula evaluation, floating-point conversion, or filesystem extraction.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use fquarry_wire::corpus::quarantine_worker::{WorkbookProvenance, WorkbookSelection};
use roxmltree::{Document, Node, ParsingOptions};

mod repeated_tables;

use super::zip_container::BoundedZipArchive;
use crate::dialect::DialectRow;
use crate::{FQUARRY_REF_261, FQUARRY_REF_265, IngestError, sha256_wire_digest};

const SHEET_NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const PACKAGE_REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOCUMENT_REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const CONTENT_NS: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const MAX_XML_PART_BYTES: usize = 32 * 1024 * 1024;
const MAX_EXPANDED_XML_BYTES: usize = 64 * 1024 * 1024;
const MAX_TABLE_BYTES: usize = 128 * 1024 * 1024;
const MAX_XML_NODES: u32 = 1_000_000;
const MAX_CELL_TEXT_BYTES: usize = 1024 * 1024;

pub(super) struct DecodedTable {
    pub text: String,
    pub provenance: WorkbookProvenance,
    pub numeric_raw_for_scan: Vec<String>,
    pub normalized_pii_values: Vec<String>,
}

struct Relationship {
    kind: String,
    target: String,
}

struct ContentTypes {
    defaults: BTreeMap<String, String>,
    overrides: BTreeMap<String, String>,
}

pub(super) fn decode_table(
    raw: &[u8],
    selection: &WorkbookSelection,
    dialect: &DialectRow,
) -> Result<DecodedTable, IngestError> {
    selection
        .validate()
        .map_err(|_| refusal("invalid_workbook_table_selection"))?;
    if dialect.delimiter != "," {
        return Err(refusal("unsupported_workbook_delimiter"));
    }
    let pii: BTreeSet<String> = dialect
        .pii_drop_columns
        .iter()
        .map(|name| name.to_ascii_uppercase())
        .collect();
    for column in &selection.columns {
        if pii.contains(&column.expected_header.trim().to_ascii_uppercase())
            && !pii.contains(&column.output_header.to_ascii_uppercase())
        {
            return Err(IngestError::new(
                FQUARRY_REF_265,
                7,
                "G-DATA-CONF",
                "xlsx_pii_column_mapping_refused",
                "A native personal-contact column cannot be renamed into a retained output column",
                "fquarry data dialect list",
            ));
        }
    }
    let mut archive = BoundedZipArchive::open(raw)?;
    let mut expanded = 0usize;
    let content_bytes = read_part(&mut archive, "[Content_Types].xml", &mut expanded)?;
    let content = content_types(&parse_xml(&content_bytes)?)?;
    let root_rel_bytes = read_part(&mut archive, "_rels/.rels", &mut expanded)?;
    let root_rels = relationships(&parse_xml(&root_rel_bytes)?, "")?;
    let workbook_path = unique_relation(&root_rels, "officeDocument")?
        .ok_or_else(|| refusal("missing_xlsx_workbook_relationship"))?;
    content.require(workbook_path, "sheet.main")?;
    let workbook_bytes = read_part(&mut archive, workbook_path, &mut expanded)?;
    let workbook = parse_xml(&workbook_bytes)?;
    let workbook_root = workbook.root_element();
    if !workbook_root.has_tag_name((SHEET_NS, "workbook")) {
        return Err(refusal("unsupported_xlsx_workbook"));
    }
    let sheets =
        unique_child(workbook_root, "sheets")?.ok_or_else(|| refusal("missing_xlsx_sheets"))?;
    let mut names = BTreeSet::new();
    let mut sheet_ids = BTreeSet::new();
    let mut selected_id = None;
    for sheet in sheets.children().filter(|node| node.is_element()) {
        if !sheet.has_tag_name((SHEET_NS, "sheet")) {
            return Err(refusal("unsupported_xlsx_sheet_declaration"));
        }
        let name = required_attribute(sheet, "name")?;
        let id = sheet
            .attribute((DOCUMENT_REL_NS, "id"))
            .ok_or_else(|| refusal("missing_xlsx_sheet_relationship"))?;
        if !names.insert(name) || !sheet_ids.insert(id) {
            return Err(refusal("duplicate_xlsx_sheet_identity"));
        }
        if name == selection.sheet {
            selected_id = Some(id);
        }
    }
    let selected_id = selected_id.ok_or_else(|| refusal("xlsx_selected_sheet_missing"))?;
    let workbook_rel_bytes = read_part(
        &mut archive,
        &relationship_part(workbook_path),
        &mut expanded,
    )?;
    let workbook_rels = relationships(&parse_xml(&workbook_rel_bytes)?, workbook_path)?;
    let sheet_rel = workbook_rels
        .get(selected_id)
        .filter(|rel| relation_kind(&rel.kind, "worksheet"))
        .ok_or_else(|| refusal("invalid_xlsx_sheet_relationship"))?;
    content.require(&sheet_rel.target, "worksheet")?;

    let shared_path = unique_relation(&workbook_rels, "sharedStrings")?;
    let (shared, shared_digest) = if let Some(path) = shared_path {
        content.require(path, "sharedStrings")?;
        let bytes = read_part(&mut archive, path, &mut expanded)?;
        let strings = shared_strings(&parse_xml(&bytes)?)?;
        (strings, Some(sha256_wire_digest(&bytes)))
    } else {
        (Vec::new(), None)
    };
    let formats = if let Some(path) = unique_relation(&workbook_rels, "styles")? {
        content.require(path, "styles")?;
        let bytes = read_part(&mut archive, path, &mut expanded)?;
        numeric_styles(&parse_xml(&bytes)?)?
    } else {
        vec![true]
    };
    let sheet_bytes = read_part(&mut archive, &sheet_rel.target, &mut expanded)?;
    let sheet = parse_xml(&sheet_bytes)?;
    if !sheet.root_element().has_tag_name((SHEET_NS, "worksheet")) {
        return Err(refusal("invalid_xlsx_worksheet"));
    }
    let reader = CellReader::new(selection, &shared, &formats, &pii);
    let (table, repeated_tables) = match &selection.repeated_tables {
        None => (selected_table(sheet.root_element(), reader)?, None),
        Some(repeated) => {
            let (table, report) = repeated_tables::read(sheet.root_element(), reader, repeated)?;
            (table, Some(report))
        }
    };
    Ok(DecodedTable {
        text: table.text,
        numeric_raw_for_scan: table.numeric_raw_for_scan,
        normalized_pii_values: table.normalized_pii_values,
        provenance: WorkbookProvenance {
            archive_sha256: sha256_wire_digest(raw),
            worksheet_sha256: sha256_wire_digest(&sheet_bytes),
            shared_strings_sha256: shared_digest,
            expanded_xml_bytes: expanded as u64,
            archive_entries: archive.len() as u64,
            repeated_tables,
        },
    })
}

fn read_part(
    archive: &mut BoundedZipArchive<'_>,
    path: &str,
    expanded: &mut usize,
) -> Result<Vec<u8>, IngestError> {
    let remaining = MAX_EXPANDED_XML_BYTES
        .checked_sub(*expanded)
        .ok_or_else(|| refusal("xlsx_expanded_xml_budget_exceeded"))?;
    let bytes = archive.read_member(path, remaining.min(MAX_XML_PART_BYTES))?;
    *expanded += bytes.len();
    Ok(bytes)
}

fn parse_xml(bytes: &[u8]) -> Result<Document<'_>, IngestError> {
    parse_xml_with_limit(bytes, MAX_XML_NODES)
}

fn parse_xml_with_limit(bytes: &[u8], nodes_limit: u32) -> Result<Document<'_>, IngestError> {
    // roxmltree permits an empty DTD even when allow_dtd is false. Refuse every
    // DOCTYPE here as well; no external or user-defined entity is ever admitted.
    if bytes.windows(9).any(|chunk| chunk == b"<!DOCTYPE") {
        return Err(refusal("xlsx_dtd_forbidden"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| refusal("xlsx_xml_not_utf8"))?;
    let doc = Document::parse_with_options(
        text,
        ParsingOptions {
            allow_dtd: false,
            nodes_limit,
        },
    )
    .map_err(|_| refusal("invalid_or_over_budget_xlsx_xml"))?;
    if doc
        .descendants()
        .any(|node| node.ancestors().take(65).count() > 64)
    {
        return Err(refusal("xlsx_xml_depth_exceeded"));
    }
    Ok(doc)
}

fn content_types(doc: &Document<'_>) -> Result<ContentTypes, IngestError> {
    if !doc.root_element().has_tag_name((CONTENT_NS, "Types")) {
        return Err(refusal("invalid_xlsx_content_types"));
    }
    let mut types = ContentTypes {
        defaults: BTreeMap::new(),
        overrides: BTreeMap::new(),
    };
    for node in doc
        .root_element()
        .children()
        .filter(|node| node.is_element())
    {
        let mime = required_attribute(node, "ContentType")?.to_owned();
        let duplicate = if node.has_tag_name((CONTENT_NS, "Default")) {
            let extension = required_attribute(node, "Extension")?;
            types.defaults.insert(extension.to_owned(), mime).is_some()
        } else if node.has_tag_name((CONTENT_NS, "Override")) {
            let path = required_attribute(node, "PartName")?;
            if !path.starts_with('/') {
                return Err(refusal("invalid_xlsx_content_types"));
            }
            types
                .overrides
                .insert(resolve_target("", path)?, mime)
                .is_some()
        } else {
            return Err(refusal("invalid_xlsx_content_types"));
        };
        if duplicate {
            return Err(refusal("duplicate_xlsx_content_type"));
        }
    }
    Ok(types)
}

impl ContentTypes {
    fn require(&self, path: &str, kind: &str) -> Result<(), IngestError> {
        let expected =
            format!("application/vnd.openxmlformats-officedocument.spreadsheetml.{kind}+xml");
        let actual = self.overrides.get(path).or_else(|| {
            path.rsplit_once('.')
                .and_then(|(_, extension)| self.defaults.get(extension))
        });
        if actual != Some(&expected) {
            return Err(refusal("unsupported_xlsx_part_content_type"));
        }
        Ok(())
    }
}

fn relationships(
    doc: &Document<'_>,
    owner: &str,
) -> Result<BTreeMap<String, Relationship>, IngestError> {
    if !doc
        .root_element()
        .has_tag_name((PACKAGE_REL_NS, "Relationships"))
    {
        return Err(refusal("invalid_xlsx_relationships"));
    }
    let mut result = BTreeMap::new();
    for node in doc
        .root_element()
        .children()
        .filter(|node| node.is_element())
    {
        if !node.has_tag_name((PACKAGE_REL_NS, "Relationship"))
            || node
                .attribute("TargetMode")
                .is_some_and(|mode| mode != "Internal")
        {
            return Err(refusal("external_or_invalid_xlsx_relationship"));
        }
        let id = required_attribute(node, "Id")?;
        if id.is_empty()
            || result
                .insert(
                    id.to_owned(),
                    Relationship {
                        kind: required_attribute(node, "Type")?.to_owned(),
                        target: resolve_target(owner, required_attribute(node, "Target")?)?,
                    },
                )
                .is_some()
        {
            return Err(refusal("duplicate_xlsx_relationship_id"));
        }
    }
    Ok(result)
}

fn relation_kind(kind: &str, suffix: &str) -> bool {
    kind.strip_prefix(DOCUMENT_REL_NS)
        .and_then(|value| value.strip_prefix('/'))
        == Some(suffix)
}

fn unique_relation<'a>(
    relations: &'a BTreeMap<String, Relationship>,
    kind: &str,
) -> Result<Option<&'a str>, IngestError> {
    let mut result = None;
    for relation in relations
        .values()
        .filter(|relation| relation_kind(&relation.kind, kind))
    {
        if result.replace(relation.target.as_str()).is_some() {
            return Err(refusal("ambiguous_xlsx_part_relationship"));
        }
    }
    Ok(result)
}

fn resolve_target(owner: &str, target: &str) -> Result<String, IngestError> {
    if target.is_empty()
        || target
            .chars()
            .any(|c| c.is_control() || "\\:%?#".contains(c))
    {
        return Err(refusal("invalid_xlsx_part_target"));
    }
    let mut parts: Vec<&str> = if target.starts_with('/') {
        Vec::new()
    } else {
        owner
            .rsplit_once('/')
            .map(|(parent, _)| parent.split('/').collect())
            .unwrap_or_default()
    };
    for component in target.strip_prefix('/').unwrap_or(target).split('/') {
        match component {
            "" => return Err(refusal("invalid_xlsx_part_target")),
            "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(refusal("invalid_xlsx_part_target"));
                }
            }
            _ => parts.push(component),
        }
    }
    if parts.is_empty() {
        return Err(refusal("invalid_xlsx_part_target"));
    }
    Ok(parts.join("/"))
}

fn relationship_part(owner: &str) -> String {
    match owner.rsplit_once('/') {
        Some((parent, file)) => format!("{parent}/_rels/{file}.rels"),
        None => format!("_rels/{owner}.rels"),
    }
}

fn required_attribute<'a, 'input>(
    node: Node<'a, 'input>,
    name: &str,
) -> Result<&'a str, IngestError> {
    node.attribute(name)
        .ok_or_else(|| refusal("missing_xlsx_attribute"))
}

fn unique_child<'a, 'input>(
    node: Node<'a, 'input>,
    name: &str,
) -> Result<Option<Node<'a, 'input>>, IngestError> {
    let mut children = node
        .children()
        .filter(|child| child.has_tag_name((SHEET_NS, name)));
    let first = children.next();
    if children.next().is_some() {
        return Err(refusal("duplicate_xlsx_element"));
    }
    Ok(first)
}

fn shared_strings(doc: &Document<'_>) -> Result<Vec<String>, IngestError> {
    let root = doc.root_element();
    if !root.has_tag_name((SHEET_NS, "sst")) {
        return Err(refusal("invalid_xlsx_shared_strings"));
    }
    let mut strings = Vec::new();
    let mut bytes = 0usize;
    for item in root.children().filter(|node| node.is_element()) {
        if !item.has_tag_name((SHEET_NS, "si")) {
            return Err(refusal("invalid_xlsx_shared_string"));
        }
        let text = rich_text(item)?;
        bytes = bytes
            .checked_add(text.len())
            .ok_or_else(|| refusal("xlsx_string_budget_exceeded"))?;
        if bytes > MAX_EXPANDED_XML_BYTES || strings.len() >= 250_000 {
            return Err(refusal("xlsx_string_budget_exceeded"));
        }
        strings.push(text);
    }
    if let Some(count) = root.attribute("uniqueCount")
        && count.parse::<usize>().ok() != Some(strings.len())
    {
        return Err(refusal("xlsx_shared_string_count_mismatch"));
    }
    Ok(strings)
}

fn rich_text(node: Node<'_, '_>) -> Result<String, IngestError> {
    let mut result = String::new();
    for child in node.children().filter(|child| child.is_element()) {
        if child.has_tag_name((SHEET_NS, "t")) {
            result.push_str(&literal_text(child)?);
        } else if child.has_tag_name((SHEET_NS, "r")) {
            for run_child in child.children().filter(|child| child.is_element()) {
                if run_child.has_tag_name((SHEET_NS, "t")) {
                    result.push_str(&literal_text(run_child)?);
                } else if !run_child.has_tag_name((SHEET_NS, "rPr")) {
                    return Err(refusal("unsupported_xlsx_rich_text"));
                }
            }
        } else {
            return Err(refusal("unsupported_xlsx_rich_text"));
        }
        if result.len() > MAX_CELL_TEXT_BYTES {
            return Err(refusal("xlsx_cell_text_budget_exceeded"));
        }
    }
    decode_xstring(&result)
}

fn literal_text(node: Node<'_, '_>) -> Result<String, IngestError> {
    if node.children().any(|child| child.is_element()) {
        return Err(refusal("invalid_xlsx_text_element"));
    }
    Ok(node
        .children()
        .filter(|child| child.is_text())
        .filter_map(|child| child.text())
        .collect())
}

/// SpreadsheetML escapes UTF-16 code units independently of XML entities.
/// Decode once, so _x005F_x0041_ remains the literal _x0041_ rather than "A".
fn decode_xstring(text: &str) -> Result<String, IngestError> {
    fn escaped_unit(bytes: &[u8]) -> Option<u16> {
        if bytes.len() < 7
            || &bytes[..2] != b"_x"
            || bytes[6] != b'_'
            || !bytes[2..6].iter().all(u8::is_ascii_hexdigit)
        {
            return None;
        }
        u16::from_str_radix(std::str::from_utf8(&bytes[2..6]).ok()?, 16).ok()
    }
    let mut result = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(unit) = escaped_unit(rest.as_bytes()) {
            rest = &rest[7..];
            let codepoint = if (0xd800..=0xdbff).contains(&unit) {
                let low = escaped_unit(rest.as_bytes())
                    .filter(|value| (0xdc00..=0xdfff).contains(value))
                    .ok_or_else(|| refusal("invalid_xlsx_utf16_escape"))?;
                rest = &rest[7..];
                0x10000 + ((u32::from(unit) - 0xd800) << 10) + u32::from(low) - 0xdc00
            } else {
                u32::from(unit)
            };
            let character =
                char::from_u32(codepoint).ok_or_else(|| refusal("invalid_xlsx_utf16_escape"))?;
            if character.is_control() && !matches!(character, '\t' | '\n' | '\r') {
                return Err(refusal("unsupported_xlsx_control_text"));
            }
            result.push(character);
        } else {
            let character = rest
                .chars()
                .next()
                .ok_or_else(|| refusal("invalid_xlsx_text"))?;
            result.push(character);
            rest = &rest[character.len_utf8()..];
        }
    }
    Ok(result)
}

/// A number format that only groups digits and sets decimals, such as `#,##0.0??`. A comma that is
/// not between two digit places divides by a thousand, so it is not plain.
fn plain_format_code(code: &str) -> bool {
    let (whole, decimals) = code.split_once('.').unwrap_or((code, "0"));
    whole
        .split(',')
        .all(|group| !group.is_empty() && group.bytes().all(|b| matches!(b, b'#' | b'0')))
        && !decimals.is_empty()
        && decimals.bytes().all(|b| matches!(b, b'#' | b'0' | b'?'))
}

/// Built-in number formats that do not change what a number means.
fn plain_builtin(id: u32) -> bool {
    matches!(id, 0..=4 | 11..=13 | 37..=40 | 48 | 49)
}

/// Retain numeric values only under known plain numeric formats. Date, time,
/// percentage, currency, other custom and inherited nonnumeric styles are not inferred.
fn numeric_styles(doc: &Document<'_>) -> Result<Vec<bool>, IngestError> {
    let mut plain_custom = BTreeSet::new();
    let root = doc.root_element();
    if !root.has_tag_name((SHEET_NS, "styleSheet")) {
        return Err(refusal("invalid_xlsx_styles"));
    }
    if let Some(custom) = unique_child(root, "numFmts")? {
        let mut ids = BTreeSet::new();
        for node in custom.children().filter(|node| node.is_element()) {
            let id = required_attribute(node, "numFmtId")?
                .parse::<u32>()
                .map_err(|_| refusal("invalid_xlsx_numeric_style"))?;
            // Excel may list its own currency and accounting formats here. They stay not plain, and
            // a format that is trusted as plain may not get a new meaning.
            if !node.has_tag_name((SHEET_NS, "numFmt")) || plain_builtin(id) || !ids.insert(id) {
                return Err(refusal("invalid_xlsx_numeric_style"));
            }
            if id >= 164 && node.attribute("formatCode").is_some_and(plain_format_code) {
                plain_custom.insert(id);
            }
        }
    }
    let plain_format = |node: Node<'_, '_>| -> Result<bool, IngestError> {
        let id = node
            .attribute("numFmtId")
            .unwrap_or("0")
            .parse::<u32>()
            .map_err(|_| refusal("invalid_xlsx_numeric_style"))?;
        Ok(plain_builtin(id) || plain_custom.contains(&id))
    };
    let mut bases = Vec::new();
    if let Some(container) = unique_child(root, "cellStyleXfs")? {
        for node in container.children().filter(|node| node.is_element()) {
            if !node.has_tag_name((SHEET_NS, "xf")) {
                return Err(refusal("invalid_xlsx_numeric_style"));
            }
            bases.push(plain_format(node)?);
        }
    }
    let mut formats = Vec::new();
    if let Some(container) = unique_child(root, "cellXfs")? {
        for node in container.children().filter(|node| node.is_element()) {
            if !node.has_tag_name((SHEET_NS, "xf")) {
                return Err(refusal("invalid_xlsx_numeric_style"));
            }
            let base = if let Some(index) = node.attribute("xfId") {
                let index = index
                    .parse::<usize>()
                    .map_err(|_| refusal("invalid_xlsx_numeric_style"))?;
                *bases
                    .get(index)
                    .ok_or_else(|| refusal("invalid_xlsx_numeric_style"))?
            } else {
                true
            };
            formats.push(base && plain_format(node)?);
        }
    }
    if formats.is_empty() {
        return Err(refusal("missing_xlsx_cell_styles"));
    }
    Ok(formats)
}

struct TableValues {
    text: String,
    numeric_raw_for_scan: Vec<String>,
    normalized_pii_values: Vec<String>,
}

/// Reads cells of the selected columns, within one byte budget, and keeps the numeric spellings that
/// the personal-data scan needs.
struct CellReader<'a> {
    selection: &'a WorkbookSelection,
    /// Position in `selection.columns` by worksheet column.
    columns: BTreeMap<u32, usize>,
    shared: &'a [String],
    formats: &'a [bool],
    pii: &'a BTreeSet<String>,
    bytes: usize,
    numeric_raw_for_scan: Vec<String>,
    normalized_pii_values: Vec<String>,
}

impl<'a> CellReader<'a> {
    fn new(
        selection: &'a WorkbookSelection,
        shared: &'a [String],
        formats: &'a [bool],
        pii: &'a BTreeSet<String>,
    ) -> Self {
        let columns = selection.columns.iter().enumerate();
        Self {
            selection,
            columns: columns
                .map(|(index, column)| (column.column_index().expect("validated column"), index))
                .collect(),
            shared,
            formats,
            pii,
            bytes: 0,
            numeric_raw_for_scan: Vec::new(),
            normalized_pii_values: Vec::new(),
        }
    }

    fn read(
        &mut self,
        cell: Node<'_, '_>,
        index: usize,
        is_header: bool,
    ) -> Result<String, IngestError> {
        let mut value = cell_value(cell, self.shared, self.formats)?;
        if !is_header
            && !self.pii.is_empty()
            && cell.attribute("t").unwrap_or("n") == "n"
            && let Some(raw_node) = unique_child(cell, "v")?
        {
            let raw = literal_text(raw_node)?;
            if raw.as_str() != value.as_ref() {
                let output = &self.selection.columns[index].output_header;
                if self.pii.contains(&output.to_ascii_uppercase()) {
                    self.normalized_pii_values.push(value.to_string());
                    value = Cow::Owned(raw);
                } else {
                    self.numeric_raw_for_scan.push(raw.to_ascii_lowercase());
                }
            }
        }
        // Shared strings are borrowed until this budget succeeds. Repeated
        // references cannot amplify a small XML part into unbounded clones.
        reserve_table_value(&mut self.bytes, &value, MAX_TABLE_BYTES)?;
        Ok(value.into_owned())
    }

    fn into_table(self, text: String) -> TableValues {
        TableValues {
            text,
            numeric_raw_for_scan: self.numeric_raw_for_scan,
            normalized_pii_values: self.normalized_pii_values,
        }
    }
}

/// First and last column and row of a reference such as `B4` or `A1:K1`.
struct CellRange {
    columns: RangeInclusive<u32>,
    rows: RangeInclusive<u32>,
}

impl CellRange {
    fn parse(text: &str) -> Result<Self, IngestError> {
        let (first, last) = text.split_once(':').unwrap_or((text, text));
        let (first_col, first_row) = coordinate(first)?;
        let (last_col, last_row) = coordinate(last)?;
        if first_col > last_col || first_row > last_row {
            return Err(refusal("invalid_xlsx_cell_range"));
        }
        Ok(Self {
            columns: first_col..=last_col,
            rows: first_row..=last_row,
        })
    }
}

/// Refuse merged cells and conditional formats that touch a cell the caller uses.
fn refuse_merged_or_conditional(
    root: Node<'_, '_>,
    is_used: impl Fn(&CellRange) -> bool,
) -> Result<(), IngestError> {
    if let Some(merges) = unique_child(root, "mergeCells")? {
        for node in merges.children().filter(|node| node.is_element()) {
            if !node.has_tag_name((SHEET_NS, "mergeCell")) {
                return Err(refusal("invalid_xlsx_merge"));
            }
            if is_used(&CellRange::parse(required_attribute(node, "ref")?)?) {
                return Err(refusal("xlsx_selected_cells_merged"));
            }
        }
    }
    // Conditional number formats can change the apparent measurement basis too.
    for node in root
        .children()
        .filter(|node| node.has_tag_name((SHEET_NS, "conditionalFormatting")))
    {
        for range in required_attribute(node, "sqref")?.split_ascii_whitespace() {
            if is_used(&CellRange::parse(range)?) {
                return Err(refusal("xlsx_selected_conditional_format"));
            }
        }
    }
    Ok(())
}

/// Visit every worksheet row with its cells and their columns, in order.
fn for_each_row<'a, 'input>(
    root: Node<'a, 'input>,
    mut visit: impl FnMut(u32, &[(u32, Node<'a, 'input>)]) -> Result<(), IngestError>,
) -> Result<(), IngestError> {
    let data =
        unique_child(root, "sheetData")?.ok_or_else(|| refusal("missing_xlsx_sheet_data"))?;
    let mut cells = Vec::new();
    let mut previous_row = 0;
    for row in data.children().filter(|node| node.is_element()) {
        if !row.has_tag_name((SHEET_NS, "row")) {
            return Err(refusal("unsupported_xlsx_sheet_data"));
        }
        let row_number = row_number(required_attribute(row, "r")?)?;
        if row_number <= previous_row {
            return Err(refusal("duplicate_or_unordered_xlsx_row"));
        }
        previous_row = row_number;
        cells.clear();
        let mut previous_column = 0;
        for cell in row.children().filter(|node| node.is_element()) {
            if !cell.has_tag_name((SHEET_NS, "c")) {
                return Err(refusal("unsupported_xlsx_row_element"));
            }
            let (column, cell_row) = coordinate(required_attribute(cell, "r")?)?;
            if cell_row != row_number || column <= previous_column {
                return Err(refusal("duplicate_or_inconsistent_xlsx_cell"));
            }
            previous_column = column;
            cells.push((column, cell));
        }
        visit(row_number, &cells)?;
    }
    Ok(())
}

fn has_formula(cell: Node<'_, '_>) -> bool {
    cell.children()
        .any(|node| node.has_tag_name((SHEET_NS, "f")))
}

fn selected_table(
    root: Node<'_, '_>,
    mut reader: CellReader<'_>,
) -> Result<TableValues, IngestError> {
    let selection = reader.selection;
    let is_selected = |row: u32| {
        row == selection.header_row
            || (selection.first_data_row..=selection.last_data_row).contains(&row)
    };
    refuse_merged_or_conditional(root, |range| {
        let rows = &range.rows;
        (rows.contains(&selection.header_row)
            || (*rows.start() <= selection.last_data_row
                && *rows.end() >= selection.first_data_row))
            && reader.columns.range(range.columns.clone()).next().is_some()
    })?;
    let mut rows = BTreeMap::<u32, Vec<String>>::new();
    for_each_row(root, |row, cells| {
        if !is_selected(row) {
            return Ok(());
        }
        let mut values = vec![String::new(); selection.columns.len()];
        for &(column, cell) in cells {
            if let Some(&index) = reader.columns.get(&column) {
                if has_formula(cell) {
                    return Err(refusal("xlsx_formula_cell"));
                }
                values[index] = reader.read(cell, index, row == selection.header_row)?;
            } else if cell.children().any(|child| child.is_element()) {
                return Err(refusal("unmapped_populated_xlsx_column"));
            }
        }
        rows.insert(row, values);
        Ok(())
    })?;
    let header = rows
        .remove(&selection.header_row)
        .ok_or_else(|| refusal("xlsx_header_row_missing"))?;
    if header
        .iter()
        .zip(&selection.columns)
        .any(|(actual, column)| actual != &column.expected_header)
    {
        return Err(refusal("xlsx_header_identity_mismatch"));
    }
    let mut result = String::new();
    append_csv_row(
        &mut result,
        selection
            .columns
            .iter()
            .map(|column| column.output_header.as_str()),
    )?;
    let empty = vec![String::new(); selection.columns.len()];
    // Missing XML rows/cells mean empty positions, not permission to shorten the
    // declared table. Hidden/filter state does not remove a selected row.
    for row in selection.first_data_row..=selection.last_data_row {
        let values = rows.get(&row).unwrap_or(&empty);
        append_csv_row(&mut result, values.iter().map(String::as_str))?;
    }
    Ok(reader.into_table(result))
}

fn reserve_table_value(used: &mut usize, value: &str, limit: usize) -> Result<(), IngestError> {
    let cost = value
        .len()
        .checked_mul(2)
        .and_then(|size| size.checked_add(3))
        .ok_or_else(|| refusal("xlsx_table_byte_budget_exceeded"))?;
    *used = used
        .checked_add(cost)
        .filter(|size| *size <= limit)
        .ok_or_else(|| refusal("xlsx_table_byte_budget_exceeded"))?;
    Ok(())
}

fn row_number(text: &str) -> Result<u32, IngestError> {
    let row = text
        .parse::<u32>()
        .map_err(|_| refusal("invalid_xlsx_row_coordinate"))?;
    if row == 0 || row > 1_048_576 || text != row.to_string() {
        return Err(refusal("invalid_xlsx_row_coordinate"));
    }
    Ok(row)
}

fn coordinate(text: &str) -> Result<(u32, u32), IngestError> {
    let letters = text.bytes().take_while(u8::is_ascii_uppercase).count();
    if letters == 0 || letters > 3 {
        return Err(refusal("invalid_xlsx_cell_coordinate"));
    }
    let column = text.as_bytes()[..letters]
        .iter()
        .fold(0u32, |value, byte| value * 26 + u32::from(*byte - b'A' + 1));
    if column > 16_384 {
        return Err(refusal("invalid_xlsx_cell_coordinate"));
    }
    Ok((column, row_number(&text[letters..])?))
}

/// The stored value of a cell. For a formula cell that is the value the publisher's spreadsheet
/// program saved; callers decide where a formula is allowed.
fn cell_value<'a>(
    cell: Node<'_, '_>,
    shared: &'a [String],
    formats: &[bool],
) -> Result<Cow<'a, str>, IngestError> {
    for child in cell.children().filter(|node| node.is_element()) {
        if !["v", "is", "f"]
            .iter()
            .any(|name| child.has_tag_name((SHEET_NS, *name)))
        {
            return Err(refusal("unsupported_xlsx_cell_element"));
        }
    }
    let style = cell
        .attribute("s")
        .unwrap_or("0")
        .parse::<usize>()
        .map_err(|_| refusal("invalid_xlsx_numeric_style"))?;
    let plain_style = *formats
        .get(style)
        .ok_or_else(|| refusal("invalid_xlsx_numeric_style"))?;
    let value = unique_child(cell, "v")?;
    let inline = unique_child(cell, "is")?;
    let kind = cell.attribute("t").unwrap_or("n");
    if kind == "inlineStr" {
        if value.is_some() {
            return Err(refusal("ambiguous_xlsx_cell_value"));
        }
        return rich_text(inline.ok_or_else(|| refusal("missing_xlsx_inline_string"))?)
            .map(Cow::Owned);
    }
    if inline.is_some() {
        return Err(refusal("ambiguous_xlsx_cell_value"));
    }
    let value = match value {
        Some(node) => literal_text(node)?,
        None if kind == "n" => return Ok(Cow::Borrowed("")),
        None => return Err(refusal("missing_xlsx_cell_value")),
    };
    if value.len() > MAX_CELL_TEXT_BYTES {
        return Err(refusal("xlsx_cell_text_budget_exceeded"));
    }
    match kind {
        "s" => {
            let index = value
                .parse::<usize>()
                .map_err(|_| refusal("invalid_xlsx_shared_string_index"))?;
            shared
                .get(index)
                .map(|text| Cow::Borrowed(text.as_str()))
                .ok_or_else(|| refusal("invalid_xlsx_shared_string_index"))
        }
        "n" if plain_style => exact_numeric(&value).map(Cow::Owned),
        "n" => Err(refusal("unsupported_xlsx_numeric_style")),
        // b/e/d/str are not silently interpreted as tonnes, absence tokens, or a
        // freshly evaluated string. Cached formula strings require their own policy.
        _ => Err(refusal("unsupported_xlsx_cell_type")),
    }
}

/// Expand mathematically integral decimal/exponent values only when i128 can
/// represent them. Fractions and larger values retain their original lexical text
/// and are refused if selected as production totals by the existing worker.
fn exact_numeric(text: &str) -> Result<String, IngestError> {
    let token = text.trim();
    if token.is_empty() || token.len() > 256 {
        return Err(refusal("unsupported_xlsx_numeric_value"));
    }
    let (negative, unsigned) = match token.as_bytes()[0] {
        b'-' => (true, &token[1..]),
        b'+' => (false, &token[1..]),
        _ => (false, token),
    };
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(index) => (
            &unsigned[..index],
            unsigned[index + 1..]
                .parse::<i32>()
                .map_err(|_| refusal("unsupported_xlsx_numeric_value"))?,
        ),
        None => (unsigned, 0),
    };
    if !(-10_000..=10_000).contains(&exponent) {
        return Err(refusal("unsupported_xlsx_numeric_value"));
    }
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if (integer.is_empty() && fraction.is_empty())
        || !integer
            .bytes()
            .chain(fraction.bytes())
            .all(|byte| byte.is_ascii_digit())
    {
        return Err(refusal("unsupported_xlsx_numeric_value"));
    }
    let digits = format!("{integer}{fraction}");
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return Ok("0".to_owned());
    }
    let without_zeroes = digits.trim_end_matches('0');
    let scale =
        i64::from(exponent) - fraction.len() as i64 + (digits.len() - without_zeroes.len()) as i64;
    if scale < 0 || without_zeroes.len() as i64 + scale > 39 {
        return Ok(token.to_owned());
    }
    let mut expanded = String::new();
    if negative {
        expanded.push('-');
    }
    expanded.push_str(without_zeroes);
    for _ in 0..scale {
        expanded.push('0');
    }
    Ok(expanded
        .parse::<i128>()
        .map(|value| value.to_string())
        .unwrap_or_else(|_| token.to_owned()))
}

fn append_csv_row<'a>(
    output: &mut String,
    values: impl Iterator<Item = &'a str>,
) -> Result<(), IngestError> {
    for (index, value) in values.enumerate() {
        let expansion = value
            .len()
            .checked_mul(2)
            .and_then(|size| size.checked_add(3))
            .ok_or_else(|| refusal("xlsx_table_byte_budget_exceeded"))?;
        if output
            .len()
            .checked_add(expansion)
            .is_none_or(|size| size > MAX_TABLE_BYTES)
        {
            return Err(refusal("xlsx_table_byte_budget_exceeded"));
        }
        if index > 0 {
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

fn refusal(reason: &'static str) -> IngestError {
    IngestError::new(
        FQUARRY_REF_261,
        8,
        "G-DATA-QUAR",
        reason,
        "XLSX input does not satisfy the explicitly selected, bounded table contract",
        "fquarry data dialect list",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_numeric_values_never_round_through_binary_float() {
        for (source, expected) in [
            ("9007199254740993", "9007199254740993"),
            ("1.25E2", "125"),
            ("-0.000e9000", "0"),
            ("25.00", "25"),
            ("0.0005E4", "5"),
            ("1200e-2", "12"),
            ("12e-2", "12e-2"),
            (
                "170141183460469231731687303715884105727",
                "170141183460469231731687303715884105727",
            ),
            (
                "-170141183460469231731687303715884105728",
                "-170141183460469231731687303715884105728",
            ),
            (
                "170141183460469231731687303715884105728",
                "170141183460469231731687303715884105728",
            ),
        ] {
            assert_eq!(exact_numeric(source).unwrap(), expected);
        }
        for invalid in ["NaN", "INF", "1.2.3", "--1", "1e", "1e2e3", ".", "e4"] {
            assert!(exact_numeric(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn only_digit_grouping_and_decimals_make_a_custom_format_plain() {
        for code in ["0", "#,##0", "#,##0.0", "#,##0.0??", "0.00"] {
            assert!(plain_format_code(code), "{code}");
        }
        for code in [
            "",
            "#,##0,",
            ",0",
            "0.",
            "0%",
            "0.0,",
            "$#,##0",
            "0;(0)",
            "yyyy",
            "0.0E+0",
            "_(* #,##0_)",
        ] {
            assert!(!plain_format_code(code), "{code}");
        }
    }

    #[test]
    fn xml_limits_and_xstring_escaping_are_enforced() {
        assert!(parse_xml_with_limit(b"<root><a/><b/></root>", 3).is_err());
        assert!(parse_xml(b"<!DOCTYPE root><root/>").is_err());
        assert_eq!(decode_xstring("_x005F_x0041_").unwrap(), "_x0041_");
        assert_eq!(decode_xstring("A_x000A_B").unwrap(), "A\nB");
        assert_eq!(decode_xstring("_xD83D__xDE80_").unwrap(), "\u{1f680}");
        assert!(decode_xstring("_xD83D_").is_err());
        assert!(decode_xstring("_x0000_").is_err());
    }

    #[test]
    fn repeated_shared_values_charge_the_selected_table_budget_before_cloning() {
        let shared = "x".repeat(1024);
        let mut used = 0;
        reserve_table_value(&mut used, &shared, 4102).unwrap();
        reserve_table_value(&mut used, &shared, 4102).unwrap();
        assert_eq!(used, 4102);
        assert!(reserve_table_value(&mut used, &shared, 4102).is_err());
    }
}
