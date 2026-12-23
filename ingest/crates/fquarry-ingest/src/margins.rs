//! Checks a table's printed cells against its printed totals (BD-019.06).
//!
//! In a table with row and column totals, one wrong cell breaks exactly one row and one column, which
//! names the cell. Errors stay hidden only if they cancel in every line, and that takes at least four
//! wrong cells, at the corners of a rectangle. So with exact figures every error in one, two or three
//! cells is seen, and some errors in four or more are not. A table with one set of totals shows a
//! single error but not its place in the line. A table without totals proves nothing here.
//!
//! Two things weaken the check. Rounded figures may miss their total by up to half a unit each, and
//! that much is allowed. A line with a withheld cell is not computed at all, because the printed total
//! less the other cells would give the withheld value away.

use std::collections::BTreeSet;

/// A table cell as printed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Number(i128),
    /// The publisher withholds the value.
    Withheld,
    /// Nothing is printed, or a mark that says there is no figure.
    Missing,
}

/// How the publisher rounded the figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rounding {
    /// Not rounded. A line must add up exactly.
    Exact,
    /// Every figure to a multiple of this unit.
    Unit(u64),
    /// Every figure to this many significant digits.
    SignificantDigits(u32),
}

impl Rounding {
    /// The unit that `value` was rounded to, or `None` if that does not fit.
    fn unit_of(self, value: i128) -> Option<u128> {
        match self {
            Self::Exact => Some(0),
            Self::Unit(unit) => Some(u128::from(unit)),
            Self::SignificantDigits(digits) => {
                let printed = value
                    .unsigned_abs()
                    .checked_ilog10()
                    .map_or(1, |log| log + 1);
                10u128.checked_pow(printed.saturating_sub(digits))
            }
        }
    }
}

/// Row and column of a cell, from 0.
pub type Place = (usize, usize);

/// Cells that should add up to a printed total.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub addends: Vec<Place>,
    pub total: Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The sum less the printed total is within the allowance.
    Match,
    Mismatch,
    /// A cell of the line is withheld. The line was not added up.
    SuppressedInMargin,
    /// A cell of the line has no figure. The line was not added up.
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineReport {
    pub verdict: Verdict,
    /// The sum less the printed total. `None` if the line was not added up, and in every line of a table
    /// with a withheld cell: from such a table only printed figures are given out.
    pub difference: Option<i128>,
    /// Twice the largest difference that rounding alone can cause: the units of the line's figures
    /// added up, or `(k + 1) * unit` for `k` addends of one unit. An error up to the allowance can go
    /// unseen. `None` if the line was not added up.
    pub allowance_twice: Option<u128>,
}

/// What the lines can prove about the table's cells, whatever their verdicts are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarginEvidence {
    /// Every figure is in two checked lines that share no other figure. If figures are exact, every
    /// error in one, two or three cells is seen. Four or more errors that cancel are not.
    Crossed,
    /// Some figure is in fewer than two such lines. An error in it is not located, or not seen.
    Partial,
    /// No line was checked.
    NoMarginEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarginReport {
    pub lines: Vec<LineReport>,
    pub evidence: MarginEvidence,
    /// The one figure that is in every line that mismatches and in no line that matches.
    pub suspect: Option<Place>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarginError {
    /// A line names a cell outside the table, no addend, or a cell twice.
    InvalidLine,
    /// A figure is finer than the declared rounding, so the allowance would excuse real errors.
    NotRoundedAsDeclared,
    Overflow,
}

/// The lines of a table whose last column holds row totals, whose last row holds column totals, or
/// both. The corner is then the total of both.
pub fn total_lines(
    rows: usize,
    columns: usize,
    row_totals: bool,
    column_totals: bool,
) -> Vec<Line> {
    let mut lines = Vec::new();
    if row_totals {
        lines.extend((0..rows).map(|row| Line {
            addends: (0..columns - 1).map(|column| (row, column)).collect(),
            total: (row, columns - 1),
        }));
    }
    if column_totals {
        lines.extend((0..columns).map(|column| Line {
            addends: (0..rows - 1).map(|row| (row, column)).collect(),
            total: (rows - 1, column),
        }));
    }
    lines
}

pub fn check(
    table: &[Vec<Cell>],
    lines: &[Line],
    rounding: Rounding,
) -> Result<MarginReport, MarginError> {
    let withheld = table.iter().flatten().any(|cell| *cell == Cell::Withheld);
    let mut reports = Vec::with_capacity(lines.len());
    let mut members = Vec::with_capacity(lines.len());
    for line in lines {
        let places: BTreeSet<Place> = line.addends.iter().copied().chain([line.total]).collect();
        if line.addends.is_empty() || places.len() != line.addends.len() + 1 {
            return Err(MarginError::InvalidLine);
        }
        let mut cells = Vec::with_capacity(places.len());
        for (row, column) in line.addends.iter().chain([&line.total]) {
            let cell = table.get(*row).and_then(|cells| cells.get(*column));
            cells.push(*cell.ok_or(MarginError::InvalidLine)?);
        }
        reports.push(check_line(&cells, rounding, withheld)?);
        members.push(places);
    }
    let checked = |index: &usize| reports[*index].allowance_twice.is_some();
    let of = |place: &Place| -> Vec<usize> {
        (0..lines.len())
            .filter(checked)
            .filter(|index| members[*index].contains(place))
            .collect()
    };
    let crossed = |place: &Place| {
        let through = of(place);
        through.iter().enumerate().any(|(at, first)| {
            through[at + 1..]
                .iter()
                .any(|second| members[*first].intersection(&members[*second]).count() == 1)
        })
    };
    let numbers: Vec<Place> = table
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .map(move |(column, cell)| ((row, column), cell))
        })
        .filter(|(_, cell)| matches!(cell, Cell::Number(_)))
        .map(|(place, _)| place)
        .collect();
    let evidence = if !(0..lines.len()).any(|index| checked(&index)) {
        MarginEvidence::NoMarginEvidence
    } else if numbers.iter().all(crossed) {
        MarginEvidence::Crossed
    } else {
        MarginEvidence::Partial
    };
    let wrong: Vec<usize> = (0..lines.len())
        .filter(|index| reports[*index].verdict == Verdict::Mismatch)
        .collect();
    let mut suspects = numbers
        .iter()
        .filter(|place| !wrong.is_empty() && of(place) == wrong)
        .copied();
    let suspect = match (suspects.next(), suspects.next()) {
        (Some(place), None) => Some(place),
        _ => None,
    };
    Ok(MarginReport {
        lines: reports,
        evidence,
        suspect,
    })
}

/// `cells` are the addends and then the total.
fn check_line(
    cells: &[Cell],
    rounding: Rounding,
    withheld_in_table: bool,
) -> Result<LineReport, MarginError> {
    let unchecked = |verdict| LineReport {
        verdict,
        difference: None,
        allowance_twice: None,
    };
    // Return before any arithmetic, so that no value derived from a withheld cell exists.
    if cells.contains(&Cell::Withheld) {
        return Ok(unchecked(Verdict::SuppressedInMargin));
    }
    let (mut difference, mut allowance) = (0i128, 0u128);
    for (index, cell) in cells.iter().enumerate() {
        let Cell::Number(value) = *cell else {
            return Ok(unchecked(Verdict::Missing));
        };
        let is_total = index == cells.len() - 1;
        difference = if is_total {
            difference.checked_sub(value)
        } else {
            difference.checked_add(value)
        }
        .ok_or(MarginError::Overflow)?;
        let unit = rounding.unit_of(value).ok_or(MarginError::Overflow)?;
        if unit > 1 && !value.unsigned_abs().is_multiple_of(unit) {
            return Err(MarginError::NotRoundedAsDeclared);
        }
        allowance = allowance.checked_add(unit).ok_or(MarginError::Overflow)?;
    }
    let twice = difference
        .unsigned_abs()
        .checked_mul(2)
        .ok_or(MarginError::Overflow)?;
    Ok(LineReport {
        verdict: if twice <= allowance {
            Verdict::Match
        } else {
            Verdict::Mismatch
        },
        difference: (!withheld_in_table).then_some(difference),
        allowance_twice: Some(allowance),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(rows: &[&[i128]]) -> Vec<Vec<Cell>> {
        rows.iter()
            .map(|row| row.iter().copied().map(Cell::Number).collect())
            .collect()
    }

    /// Rows (1,2,3), (4,5,6), (7,8,9) with row totals 6, 15, 24 and column totals 12, 15, 18.
    fn three_by_three() -> Vec<Vec<Cell>> {
        numbers(&[
            &[1, 2, 3, 6],
            &[4, 5, 6, 15],
            &[7, 8, 9, 24],
            &[12, 15, 18, 45],
        ])
    }

    fn wrong(report: &MarginReport) -> Vec<usize> {
        (0..report.lines.len())
            .filter(|index| report.lines[*index].verdict != Verdict::Match)
            .collect()
    }

    #[test]
    fn one_wrong_cell_breaks_its_row_and_its_column_and_nothing_else() {
        // Lines 0 to 3 are the rows, 4 to 7 the columns.
        let lines = total_lines(4, 4, true, true);
        let mut table = three_by_three();
        let right = check(&table, &lines, Rounding::Exact).unwrap();
        assert!(wrong(&right).is_empty());
        assert_eq!(right.evidence, MarginEvidence::Crossed);
        assert_eq!(right.suspect, None);
        table[1][1] = Cell::Number(6);
        let report = check(&table, &lines, Rounding::Exact).unwrap();
        assert_eq!(wrong(&report), [1, 5]);
        assert_eq!(report.suspect, Some((1, 1)));
        for line in [1, 5] {
            assert_eq!(report.lines[line].verdict, Verdict::Mismatch);
            assert_eq!(report.lines[line].difference, Some(1));
        }
    }

    #[test]
    fn errors_that_cancel_at_four_corners_are_not_seen() {
        let lines = total_lines(4, 4, true, true);
        let mut table = three_by_three();
        for ((row, column), error) in [((0, 0), 1), ((0, 2), -1), ((2, 0), -1), ((2, 2), 1)] {
            let Cell::Number(value) = table[row][column] else {
                unreachable!()
            };
            table[row][column] = Cell::Number(value + error);
        }
        let report = check(&table, &lines, Rounding::Exact).unwrap();
        assert!(wrong(&report).is_empty());
        // The report says that the lines cross, which promises no more than three errors seen.
        assert_eq!(report.evidence, MarginEvidence::Crossed);
    }

    #[test]
    fn one_set_of_totals_sees_an_error_and_does_not_locate_it() {
        let table = numbers(&[&[1, 2, 3, 6], &[4, 6, 6, 15], &[7, 8, 9, 24]]);
        let report = check(&table, &total_lines(3, 4, true, false), Rounding::Exact).unwrap();
        assert_eq!(wrong(&report), [1]);
        assert_eq!(report.evidence, MarginEvidence::Partial);
        assert_eq!(report.suspect, None);
        let none = check(&table, &[], Rounding::Exact).unwrap();
        assert_eq!(none.evidence, MarginEvidence::NoMarginEvidence);
        assert_eq!(none.suspect, None);
    }

    #[test]
    fn rounding_allows_half_a_unit_for_each_figure_and_no_more() {
        for unit in [1u64, 10, 100, 1000] {
            // Three addends and a total: (3 + 1) * unit / 2 = 2 * unit.
            let step = i128::from(unit);
            for (total, verdict, difference) in [
                (6 * step, Verdict::Match, 0),
                (4 * step, Verdict::Match, 2 * step),
                (8 * step, Verdict::Match, -2 * step),
                // The nearest figures of that unit beyond the allowance.
                (3 * step, Verdict::Mismatch, 3 * step),
                (9 * step, Verdict::Mismatch, -3 * step),
            ] {
                let table = numbers(&[&[step, 2 * step, 3 * step, total]]);
                let lines = total_lines(1, 4, true, false);
                let report = check(&table, &lines, Rounding::Unit(unit)).unwrap();
                assert_eq!(
                    report.lines[0].verdict, verdict,
                    "unit {unit}, total {total}"
                );
                assert_eq!(report.lines[0].difference, Some(difference));
                assert_eq!(report.lines[0].allowance_twice, Some(4 * u128::from(unit)));
            }
        }
    }

    #[test]
    fn significant_digits_give_each_figure_its_own_unit() {
        // 8,890 + 9,840 + 11,400 + 9,910 = 40,040, printed as 40,000. The units are 10, 10, 100, 10
        // and 100, so 115 is allowed.
        let table = numbers(&[&[8_890, 9_840, 11_400, 9_910, 40_000]]);
        let lines = total_lines(1, 5, true, false);
        let report = check(&table, &lines, Rounding::SignificantDigits(3)).unwrap();
        assert_eq!(report.lines[0].verdict, Verdict::Match);
        assert_eq!(report.lines[0].allowance_twice, Some(230));
        // 100 more in one addend is 140, which is too far.
        let table = numbers(&[&[8_890, 9_840, 11_500, 9_910, 40_000]]);
        let report = check(&table, &lines, Rounding::SignificantDigits(3)).unwrap();
        assert_eq!(report.lines[0].verdict, Verdict::Mismatch);
        assert_eq!(report.lines[0].difference, Some(140));
        // Figures of three digits or fewer are whole units.
        let table = numbers(&[&[0, 7, 999, 1_010]]);
        let lines = total_lines(1, 4, true, false);
        let report = check(&table, &lines, Rounding::SignificantDigits(3)).unwrap();
        assert_eq!(report.lines[0].difference, Some(-4));
        assert_eq!(report.lines[0].allowance_twice, Some(13));
    }

    #[test]
    fn a_figure_finer_than_the_declared_rounding_is_refused() {
        let lines = total_lines(1, 3, true, false);
        for (row, rounding) in [
            ([8_890, 1_110, 10_000], Rounding::SignificantDigits(2)),
            ([1_000, 1_234, 2_000], Rounding::Unit(1_000)),
        ] {
            let refused = check(&numbers(&[&row]), &lines, rounding);
            assert_eq!(refused, Err(MarginError::NotRoundedAsDeclared));
        }
    }

    /// Exact values, each rounded on its own, never mismatch. One step more in one cell does as soon as
    /// it passes the allowance.
    #[test]
    fn independent_rounding_never_looks_like_an_error() {
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % below
        };
        for unit in [1u64, 10, 100, 1_000] {
            let step = i128::from(unit);
            let round = |value: i128| (value + step / 2) / step * step;
            for columns in 2..=20 {
                let exact: Vec<i128> = (0..columns)
                    .map(|_| i128::from(next(1_000_000_001)))
                    .collect();
                let total = round(exact.iter().sum());
                let mut row: Vec<i128> = exact.iter().copied().map(round).chain([total]).collect();
                let lines = total_lines(1, columns + 1, true, false);
                let report = check(&numbers(&[&row]), &lines, Rounding::Unit(unit)).unwrap();
                assert_eq!(report.lines[0].verdict, Verdict::Match);
                let allowed = (columns as u128 + 1) * u128::from(unit);
                assert_eq!(report.lines[0].allowance_twice, Some(allowed));
                // Steps from the difference found to the first one beyond the allowance.
                let found = report.lines[0].difference.unwrap();
                let beyond = (allowed as i128 / 2 - found) / step + 1;
                row[0] += beyond * step;
                let report = check(&numbers(&[&row]), &lines, Rounding::Unit(unit)).unwrap();
                assert_eq!(report.lines[0].verdict, Verdict::Mismatch);
                row[0] -= step;
                let report = check(&numbers(&[&row]), &lines, Rounding::Unit(unit)).unwrap();
                assert_eq!(report.lines[0].verdict, Verdict::Match);
            }
        }
    }

    #[test]
    fn a_line_with_a_withheld_cell_is_not_added_up() {
        // The withheld cell is 5: its row gives 15 - 4 - 6 and its column 15 - 2 - 8.
        let mut table = three_by_three();
        table[1][1] = Cell::Withheld;
        let lines = total_lines(4, 4, true, true);
        let report = check(&table, &lines, Rounding::Exact).unwrap();
        for (index, line) in report.lines.iter().enumerate() {
            let suppressed = line.verdict == Verdict::SuppressedInMargin;
            assert_eq!(suppressed, [1, 5].contains(&index));
            assert_eq!(line.allowance_twice.is_none(), suppressed);
            assert_eq!(line.difference, None);
        }
        assert_eq!(report.evidence, MarginEvidence::Partial);
        // A wrong printed cell elsewhere is still seen, and its size is not given out.
        table[0][0] = Cell::Number(3);
        let report = check(&table, &lines, Rounding::Exact).unwrap();
        for line in [0, 4] {
            assert_eq!(report.lines[line].verdict, Verdict::Mismatch);
            assert_eq!(report.lines[line].difference, None);
        }
        assert_eq!(report.suspect, Some((0, 0)));
    }

    #[test]
    fn missing_figures_and_bad_lines_are_not_totals() {
        let mut table = three_by_three();
        table[0][1] = Cell::Missing;
        let lines = total_lines(4, 4, true, true);
        let report = check(&table, &lines, Rounding::Exact).unwrap();
        assert_eq!(report.lines[0].verdict, Verdict::Missing);
        assert_eq!(report.lines[5].verdict, Verdict::Missing);
        assert_eq!(report.lines[1].verdict, Verdict::Match);
        for (addends, total) in [
            (vec![], (0, 3)),
            (vec![(0, 0), (0, 0)], (0, 3)),
            (vec![(0, 0), (0, 3)], (0, 3)),
            (vec![(0, 0), (9, 0)], (0, 3)),
        ] {
            let line = Line { addends, total };
            let refused = check(&table, &[line], Rounding::Exact);
            assert_eq!(refused, Err(MarginError::InvalidLine));
        }
        let table = numbers(&[&[i128::MAX, 1, 0]]);
        let refused = check(&table, &total_lines(1, 3, true, false), Rounding::Exact);
        assert_eq!(refused, Err(MarginError::Overflow));
    }

    /// Tables of every size from 2 by 2 to 40 by 20. The small ones get an error in every cell, one at a
    /// time, and the others in one cell.
    #[test]
    fn every_single_error_is_seen_and_located() {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % below
        };
        for rows in 2..=40 {
            for columns in 2..=20 {
                let mut sums = vec![vec![0i128; columns + 1]; rows + 1];
                for row in 0..rows {
                    for column in 0..columns {
                        let value = i128::from(next(1_000_000_001));
                        for at in [
                            (row, column),
                            (row, columns),
                            (rows, column),
                            (rows, columns),
                        ] {
                            sums[at.0][at.1] += value;
                        }
                    }
                }
                let lines = total_lines(rows + 1, columns + 1, true, true);
                let places: Vec<Place> = if rows <= 6 && columns <= 6 {
                    let all = (0..rows).flat_map(|row| (0..columns).map(move |at| (row, at)));
                    all.collect()
                } else {
                    vec![(next(rows as u64) as usize, next(columns as u64) as usize)]
                };
                for (row, column) in places {
                    let mut planted = sums.clone();
                    // Never 0, and as often too low as too high.
                    let error = i128::from(next(1_000)) + 1;
                    planted[row][column] += if next(2) == 0 { error } else { -error };
                    let planted: Vec<&[i128]> = planted.iter().map(Vec::as_slice).collect();
                    let report = check(&numbers(&planted), &lines, Rounding::Exact).unwrap();
                    assert_eq!(wrong(&report), [row, rows + 1 + column]);
                    assert_eq!(report.suspect, Some((row, column)));
                }
            }
        }
    }
}
