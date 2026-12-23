//! Several tables of one layout below each other, each checked against its printed subtotal
//! (BD-019.05). Rows are told apart by position, cell type and the formula flag, never by a word such
//! as "total": `Total Recycling Corp` is an operator.

use std::collections::{BTreeMap, BTreeSet};

use fquarry_wire::corpus::quarantine_worker::{
    MAX_REPEATED_TABLES, PrintedSubtotal, RepeatedTables, RepeatedTablesReport, TableSubtotal,
    WorkbookSelection,
};
use roxmltree::Node;

use super::{
    CellRange, CellReader, TableValues, append_csv_row, coordinate, for_each_row, has_formula,
    literal_text, refusal, refuse_merged_or_conditional, unique_child,
};
use crate::IngestError;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// No value, or only white space.
    Empty,
    Text,
    Number,
    Formula,
}

/// One worksheet row, cut to the selected columns.
struct Row {
    values: Vec<String>,
    kinds: Vec<Kind>,
    /// Formula text of the total column.
    formula: Option<String>,
}

impl Row {
    fn read(
        cells: &[(u32, Node<'_, '_>)],
        reader: &mut CellReader<'_>,
        total: usize,
    ) -> Result<Self, IngestError> {
        let width = reader.selection.columns.len();
        let mut row = Self {
            values: vec![String::new(); width],
            kinds: vec![Kind::Empty; width],
            formula: None,
        };
        for &(column, cell) in cells {
            let Some(&index) = reader.columns.get(&column) else {
                // A cell of spaces holds nothing. Anything else needs a place in the selection.
                if cell.children().any(|child| child.is_element())
                    && (has_formula(cell) || !reader.read(cell, 0, true)?.trim().is_empty())
                {
                    return Err(refusal("unmapped_populated_xlsx_column"));
                }
                continue;
            };
            let value = reader.read(cell, index, false)?;
            row.kinds[index] = if has_formula(cell) {
                Kind::Formula
            } else if value.trim().is_empty() {
                Kind::Empty
            } else if cell.attribute("t").unwrap_or("n") == "n" {
                Kind::Number
            } else {
                Kind::Text
            };
            if index == total
                && let Some(formula) = unique_child(cell, "f")?
            {
                row.formula = Some(literal_text(formula)?);
            }
            row.values[index] = value;
        }
        Ok(row)
    }

    fn is_filled(&self) -> bool {
        self.kinds.iter().any(|kind| *kind != Kind::Empty)
    }

    fn is_header(&self, selection: &WorkbookSelection) -> bool {
        !self.kinds.contains(&Kind::Formula)
            && self
                .values
                .iter()
                .zip(&selection.columns)
                .all(|(value, column)| value == &column.expected_header)
    }

    /// Text only, and no key. County names and the labels above a header look like this.
    fn is_title(&self, key: usize) -> bool {
        self.kinds[key] == Kind::Empty
            && self
                .kinds
                .iter()
                .all(|kind| matches!(kind, Kind::Empty | Kind::Text))
    }

    /// Text only, and only in columns that may go on below a data row.
    fn is_continued(&self, continued: &BTreeSet<usize>) -> bool {
        self.kinds
            .iter()
            .enumerate()
            .all(|(index, kind)| match kind {
                Kind::Empty => true,
                Kind::Text => continued.contains(&index),
                Kind::Number | Kind::Formula => false,
            })
    }

    /// The total column's stored value, which must be an exact whole number.
    fn total(&self, total: usize) -> Result<i128, IngestError> {
        matches!(self.kinds[total], Kind::Number | Kind::Formula)
            .then(|| self.values[total].parse().ok())
            .flatten()
            .ok_or_else(|| refusal("xlsx_total_not_a_whole_number"))
    }
}

/// First and last row of a formula that is one `SUM` over `column`. Nothing is evaluated.
fn summed_rows(formula: &str, column: Option<u32>) -> Option<(u32, u32)> {
    let range = formula.strip_prefix("SUM(")?.strip_suffix(')')?;
    let (first, last) = range.split_once(':').unwrap_or((range, range));
    let (first, last) = (coordinate(first).ok()?, coordinate(last).ok()?);
    (Some(first.0) == column && first.0 == last.0 && first.1 <= last.1).then_some((first.1, last.1))
}

pub(super) fn read(
    root: Node<'_, '_>,
    mut reader: CellReader<'_>,
    repeated: &RepeatedTables,
) -> Result<(TableValues, RepeatedTablesReport), IngestError> {
    let selection = reader.selection;
    let position = |name: &String| {
        let mut columns = selection.columns.iter();
        columns
            .position(|column| &column.output_header == name)
            .expect("validated output header")
    };
    let key = position(&repeated.key_column);
    let total = position(&repeated.total_column);
    let continued: BTreeSet<usize> = repeated.continued_columns.iter().map(position).collect();
    let range = repeated.first_row..=selection.last_data_row;

    let mut rows = BTreeMap::new();
    for_each_row(root, |number, cells| {
        if range.contains(&number) || repeated.grand_total_row == Some(number) {
            rows.insert(number, Row::read(cells, &mut reader, total)?);
        }
        Ok(())
    })?;

    let mut report = RepeatedTablesReport {
        tables: Vec::new(),
        title_rows: 0,
        continued_rows: 0,
        blank_rows: 0,
        printed_grand_total: None,
    };
    // Rows with table content. Merged cells are allowed only outside them.
    let mut table_rows = BTreeSet::new();
    let mut data: Vec<(usize, Vec<String>)> = Vec::new();
    let mut titles = Vec::new();
    // Rows since the last table that hold one value. Exactly one of them names the next table.
    let mut lone_values = Vec::new();
    let mut open = false;
    let mut sum = 0i128;

    for number in range {
        let Some(row) = rows.remove(&number).filter(Row::is_filled) else {
            report.blank_rows += 1;
            continue;
        };
        if row.is_header(selection) {
            if open && repeated.subtotal_required {
                return Err(refusal("xlsx_table_without_subtotal"));
            }
            if report.tables.is_empty() && number != selection.header_row {
                return Err(refusal("xlsx_header_row_missing"));
            }
            if report.tables.len() == MAX_REPEATED_TABLES {
                return Err(refusal("xlsx_table_count_exceeded"));
            }
            if repeated.title_column.is_some() {
                if lone_values.len() != 1 {
                    return Err(refusal("xlsx_table_title_missing"));
                }
                titles.append(&mut lone_values);
            }
            lone_values.clear();
            report.tables.push(TableSubtotal {
                header_row: number,
                data_rows: 0,
                row_sum: "0".into(),
                subtotal: None,
            });
            table_rows.insert(number);
            (open, sum) = (true, 0);
            continue;
        }

        let has_data = report
            .tables
            .last()
            .is_some_and(|table| table.data_rows > 0);
        let is_continued = open && has_data && row.is_continued(&continued);
        if !repeated.subtotal_required && !is_continued && row.is_title(key) {
            open = false;
        }
        if !open {
            if row.is_title(key) {
                report.title_rows += 1;
                let mut filled = (0..row.kinds.len()).filter(|&i| row.kinds[i] != Kind::Empty);
                if let (Some(only), None) = (filled.next(), filled.next()) {
                    lone_values.push(row.values[only].trim().to_owned());
                }
                continue;
            }
            // Text in every column is a header, but not the declared one.
            return Err(if row.kinds.iter().all(|kind| *kind == Kind::Text) {
                refusal("xlsx_header_identity_mismatch")
            } else {
                refusal("xlsx_row_outside_table")
            });
        }

        table_rows.insert(number);
        let index = report.tables.len() - 1;
        let table = &mut report.tables[index];
        if row.kinds[total] == Kind::Formula {
            let printed = row.total(total)?;
            let difference = sum
                .checked_sub(printed)
                .ok_or_else(|| refusal("xlsx_total_overflow"))?;
            let formula = row.formula.as_deref().unwrap_or_default();
            table.subtotal = Some(PrintedSubtotal {
                row: number,
                printed: printed.to_string(),
                difference: difference.to_string(),
                formula_rows: summed_rows(formula, selection.columns[total].column_index()),
            });
            open = false;
        } else if row.kinds.contains(&Kind::Formula) {
            return Err(refusal("xlsx_formula_cell"));
        } else if row.kinds[key] != Kind::Empty {
            sum = sum
                .checked_add(row.total(total)?)
                .ok_or_else(|| refusal("xlsx_total_overflow"))?;
            table.row_sum = sum.to_string();
            table.data_rows += 1;
            data.push((index, row.values));
        } else if is_continued {
            report.continued_rows += 1;
            let above = &mut data.last_mut().expect("a data row above").1;
            for (value, more) in above.iter_mut().zip(&row.values) {
                if !more.trim().is_empty() {
                    value.push('\n');
                    value.push_str(more);
                }
            }
        } else if row.is_title(key) {
            return Err(refusal("xlsx_table_without_subtotal"));
        } else {
            return Err(refusal("xlsx_row_fits_no_rule"));
        }
    }
    if report.tables.is_empty() {
        return Err(refusal("xlsx_header_row_missing"));
    }
    if open && repeated.subtotal_required {
        return Err(refusal("xlsx_table_without_subtotal"));
    }
    if let Some(number) = repeated.grand_total_row {
        let row = rows
            .remove(&number)
            .ok_or_else(|| refusal("xlsx_grand_total_missing"))?;
        report.printed_grand_total = Some(row.total(total)?.to_string());
        table_rows.insert(number);
    }
    refuse_merged_or_conditional(root, |range: &CellRange| {
        let columns = &reader.columns;
        columns.range(range.columns.clone()).next().is_some()
            && table_rows.range(range.rows.clone()).next().is_some()
    })?;

    let mut text = String::new();
    let headers = selection.columns.iter().map(|column| &column.output_header);
    append_csv_row(
        &mut text,
        headers.chain(&repeated.title_column).map(String::as_str),
    )?;
    for (index, values) in &data {
        let title = titles.get(*index);
        append_csv_row(&mut text, values.iter().chain(title).map(String::as_str))?;
    }
    Ok((reader.into_table(text), report))
}
