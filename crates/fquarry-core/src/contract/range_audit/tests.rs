//! BD-019.09. Expected answers are worked by hand, or come from full enumeration or exact elimination
//! written here. None is read back from the module under test. All tables and plants are synthetic.

use proptest::prelude::*;

use super::*;

const TOLERANCE: ExposureTolerance = ExposureTolerance::REGISTERED;

type Sums = Vec<(Vec<usize>, u64)>;

/// The table a publisher would print from `values`: every line total, and `hidden` cells withheld.
fn printed(values: &[Vec<u64>], hidden: impl Fn(usize, usize) -> bool) -> TwoWayTable {
    let cell = |row: usize, col: usize| match hidden(row, col) {
        true => TableCell::Withheld,
        false => TableCell::Printed(values[row][col]),
    };
    let cols = values[0].len();
    let rows: Vec<Vec<_>> = (0..values.len())
        .map(|row| (0..cols).map(|col| cell(row, col)).collect())
        .collect();
    let row_totals = values.iter().map(|row| Some(row.iter().sum())).collect();
    let col_totals = (0..cols)
        .map(|col| Some(values.iter().map(|row| row[col]).sum()))
        .collect();
    TwoWayTable::new(&rows, row_totals, col_totals).unwrap()
}

/// The same line totals as plain sums over cell numbers, for the enumerator.
fn line_sums(values: &[Vec<u64>]) -> Sums {
    let (rows, cols) = (values.len(), values[0].len());
    let line = |cells: Vec<usize>| {
        let total = cells.iter().map(|&at| values[at / cols][at % cols]).sum();
        (cells, total)
    };
    let by_row = (0..rows).map(|row| line((0..cols).map(|col| row * cols + col).collect()));
    let by_col = (0..cols).map(|col| line((0..rows).map(|row| row * cols + col).collect()));
    by_row.chain(by_col).collect()
}

/// Smallest and largest value of each hidden cell over every non-negative table that has these sums.
fn enumerate(known: &[Option<u64>], sums: &Sums) -> Vec<(u64, u64)> {
    let hidden: Vec<usize> = (0..known.len()).filter(|&at| known[at].is_none()).collect();
    let mut left: Vec<u64> = sums
        .iter()
        .map(|(cells, total)| total - cells.iter().filter_map(|&at| known[at]).sum::<u64>())
        .collect();
    // The last hidden cell of a sum has no choice left, which keeps the search small.
    let last: Vec<Option<usize>> = sums
        .iter()
        .map(|(cells, _)| hidden.iter().rposition(|at| cells.contains(at)))
        .collect();
    let mut found = vec![(u64::MAX, 0); hidden.len()];
    let mut chosen = Vec::new();
    fill(sums, &hidden, &last, &mut left, &mut chosen, &mut found);
    found
}

fn fill(
    sums: &Sums,
    hidden: &[usize],
    last: &[Option<usize>],
    left: &mut [u64],
    chosen: &mut Vec<u64>,
    found: &mut [(u64, u64)],
) {
    let next = chosen.len();
    if next == hidden.len() {
        if left.iter().all(|&rest| rest == 0) {
            for (range, &value) in found.iter_mut().zip(chosen.iter()) {
                *range = (range.0.min(value), range.1.max(value));
            }
        }
        return;
    }
    let around: Vec<usize> = (0..sums.len())
        .filter(|&sum| sums[sum].0.contains(&hidden[next]))
        .collect();
    let most = around.iter().map(|&sum| left[sum]).min().unwrap();
    let least = around
        .iter()
        .filter(|&&sum| last[sum] == Some(next))
        .map(|&sum| left[sum])
        .max()
        .unwrap_or(0);
    for value in least..=most {
        around.iter().for_each(|&sum| left[sum] -= value);
        chosen.push(value);
        fill(sums, hidden, last, left, chosen, found);
        chosen.pop();
        around.iter().for_each(|&sum| left[sum] += value);
    }
}

/// Rank of a set of columns by exact elimination. Every division is checked to leave no remainder, so
/// integers stand in for rationals here.
fn rank(mut columns: Vec<Vec<i64>>) -> usize {
    let height = columns.first().map_or(0, Vec::len);
    let mut rank = 0;
    for at in 0..height {
        let Some(found) = (rank..columns.len()).find(|&column| columns[column][at] != 0) else {
            continue;
        };
        columns.swap(rank, found);
        let pivot = columns[rank].clone();
        for column in &mut columns[rank + 1..] {
            assert_eq!(column[at] % pivot[at], 0);
            let times = column[at] / pivot[at];
            if times != 0 {
                column
                    .iter_mut()
                    .zip(&pivot)
                    .for_each(|(x, p)| *x -= times * p);
            }
        }
        rank += 1;
    }
    rank
}

/// The column of one flow in the balance equations: it leaves one node and enters another.
fn column(nodes: usize, (from, to): (u32, u32)) -> Vec<i64> {
    let mut column = vec![0; nodes];
    column[from as usize] += 1;
    column[to as usize] -= 1;
    column
}

fn exact_cells(exposure: &TableExposure) -> Vec<(u32, u32)> {
    let exact = |&&(_, _, exposure): &&(u32, u32, Exposure)| exposure == Exposure::Exact;
    let cells = exposure.cells.iter().filter(exact);
    cells.map(|&(row, col, _)| (row, col)).collect()
}

/// What the verdict must be for a range found by enumeration: 20% of the upper end is the line.
fn verdict((lower, upper): (u64, u64)) -> Exposure {
    match upper - lower {
        0 => Exposure::Exact,
        width if 5 * width <= upper => Exposure::Narrow,
        _ => Exposure::Wide,
    }
}

const FOUR_BY_FOUR: [(usize, usize); 9] = [
    (0, 0),
    (0, 1),
    (0, 2),
    (1, 0),
    (1, 1),
    (2, 2),
    (2, 3),
    (3, 2),
    (3, 3),
];

/// The usual rule: a table is unsafe when some line has exactly one withheld cell.
fn one_line_rule(hidden: &[(usize, usize)]) -> bool {
    let alone = |line: Vec<usize>| {
        line.iter()
            .any(|a| line.iter().filter(|b| a == *b).count() == 1)
    };
    alone(hidden.iter().map(|cell| cell.0).collect())
        || alone(hidden.iter().map(|cell| cell.1).collect())
}

#[test]
fn a_cell_that_the_one_line_rule_calls_safe_is_exact() {
    // Rows 0 and 1 hide columns 0 and 1; rows 2 and 3 hide columns 2 and 3. Only (0,2) joins the two
    // blocks. Column 0 plus column 1 minus row 1 leaves (0,0) + (0,1), so row 0 gives (0,2) away.
    let values = vec![
        vec![40, 50, 60, 7],
        vec![70, 80, 8, 9],
        vec![5, 6, 90, 30],
        vec![3, 4, 20, 10],
    ];
    let table = printed(&values, |row, col| FOUR_BY_FOUR.contains(&(row, col)));
    let exposure = table_exposure(&table, &[], TOLERANCE).unwrap();
    assert_eq!(exposure.cells.len(), 9);
    assert_eq!(exact_cells(&exposure), [(0, 2)]);
    // The control: the usual rule finds nothing to complain about in this table.
    assert!(!one_line_rule(&FOUR_BY_FOUR));
    assert!(one_line_rule(&[(0, 0), (1, 0), (1, 1)]));
}

#[test]
fn one_withheld_cell_in_a_line_is_exact_and_none_gives_an_empty_list() {
    let values = vec![vec![11, 22], vec![33, 44]];
    let one = table_exposure(&printed(&values, |r, c| (r, c) == (1, 0)), &[], TOLERANCE).unwrap();
    assert_eq!(one.cells, [(1, 0, Exposure::Exact)]);
    let none = table_exposure(&printed(&values, |_, _| false), &[], TOLERANCE).unwrap();
    assert_eq!(none.cells, []);
}

#[test]
fn twenty_percent_is_the_line_between_narrow_and_wide() {
    // In a 2 by 2 table, (0,0) lies between row 0 minus column 1 and the smaller of row 0 and column 0.
    // Row 0 = 100 and column 1 = 20 give 80 to 100, exactly 20% of 100. Column 1 = 21 gives 79 to 100.
    let at = |other| {
        let values = vec![vec![100, 0], vec![0, other]];
        let table = printed(&values, |_, _| true);
        table_exposure(&table, &[], TOLERANCE).unwrap().cells[0]
    };
    assert_eq!(at(20), (0, 0, Exposure::Narrow));
    assert_eq!(at(21), (0, 0, Exposure::Wide));
}

#[test]
fn each_release_is_audited_with_the_ones_before_it() {
    // A total of 90, then 35, then 25. Together they give away the last part, 30.
    let table = TwoWayTable::new(
        &[vec![TableCell::Withheld; 3]],
        vec![Some(90)],
        vec![None; 3],
    );
    let table = table.unwrap();
    let release = |cell, total| ReleasedSum {
        cells: vec![(0, cell)],
        total,
    };
    let history = [release(0, 35), release(1, 25)];
    let exact = |released: &[ReleasedSum]| {
        exact_cells(&table_exposure(&table, released, TOLERANCE).unwrap())
    };
    assert_eq!(exact(&[]), []);
    assert_eq!(exact(&history[..1]), [(0, 0)]);
    assert_eq!(exact(&history), [(0, 0), (0, 1), (0, 2)]);
    let (net, _) = table_net(&table, &history).unwrap();
    let last = FlowRange {
        lower: 30,
        upper: Some(30),
    };
    assert_eq!(flow_range(&net, 2), Ok(last));
}

/// Feed 100 enters the crusher (node 1), which takes at most 180. The screen (node 2) sends 40 back and
/// 100 out as product. The four flows, by their ends: feed, crushed, returned, product.
const LOOP: [(u32, u32, u64); 4] = [(0, 1, 100), (1, 2, 140), (2, 1, 40), (2, 0, 100)];

fn loop_missing(missing: &[usize]) -> (FlowNet, Vec<bool>) {
    let mut balance = vec![0; 3];
    let (mut measured, mut hidden, mut ends) = (Vec::new(), Vec::new(), Vec::new());
    for (at, &(from, to, value)) in LOOP.iter().enumerate() {
        if missing.contains(&at) {
            let capacity = (at == 1).then_some(180);
            hidden.push(HiddenFlow { from, to, capacity });
            ends.push((from, to));
        } else {
            balance[from as usize] -= i128::from(value);
            balance[to as usize] += i128::from(value);
            measured.push((from, to));
        }
    }
    let checkable = checkable_meters(3, &measured, &ends);
    let nodes = 3;
    let net = FlowNet {
        nodes,
        hidden,
        balance,
    };
    (net, checkable)
}

#[test]
fn a_crushing_loop_with_missing_meters_gives_the_ranges_worked_by_hand() {
    let range = |lower, upper| {
        Ok(FlowRange {
            lower,
            upper: Some(upper),
        })
    };
    // Return missing: 140 crushed less 100 fed is 40. Feed and product still check each other. The
    // crushed meter does not: the missing return has the same two ends.
    let (net, checkable) = loop_missing(&[2]);
    assert_eq!(flow_range(&net, 0), range(40, 40));
    assert_eq!(checkable, [true, false, true]);
    // Crushed and return missing: crushed is the return plus 100, and the crusher takes 180 at most.
    let (net, checkable) = loop_missing(&[1, 2]);
    assert_eq!(flow_range(&net, 0), range(100, 180));
    assert_eq!(flow_range(&net, 1), range(0, 80));
    assert_eq!(checkable, [true, true]);
    // Product missing too: it must equal the feed. Nothing is left to check the feed meter against.
    let (mut net, checkable) = loop_missing(&[1, 2, 3]);
    assert_eq!(flow_range(&net, 0), range(100, 180));
    assert_eq!(flow_range(&net, 1), range(0, 80));
    assert_eq!(flow_range(&net, 2), range(100, 100));
    assert_eq!(checkable, [false]);
    // Without the crusher's limit nothing bounds the loop from above.
    net.hidden[0].capacity = None;
    let open = |lower| Ok(FlowRange { lower, upper: None });
    assert_eq!(flow_range(&net, 0), open(100));
    assert_eq!(flow_range(&net, 1), open(0));
    assert_eq!(flow_range(&net, 2), range(100, 100));
}

#[test]
fn what_cannot_be_audited_is_refused() {
    let hidden = |rows: usize, row_totals: Vec<Option<u64>>, col_totals: Vec<Option<u64>>| {
        let row = vec![TableCell::Withheld; col_totals.len()];
        TwoWayTable::new(&vec![row; rows], row_totals, col_totals)
    };
    let audit = |table: &TwoWayTable, released: &[ReleasedSum]| {
        table_exposure(table, released, TOLERANCE).unwrap_err()
    };
    let sum = |cells: &[(u32, u32)], total| ReleasedSum {
        cells: cells.to_vec(),
        total,
    };
    // Two by two by two, every cell 1: the columns are the pairs (b,c), so the column totals are the
    // (b,c) margin. The (a,b) and (a,c) margins cross it and each other.
    let cube = hidden(2, vec![None; 2], vec![Some(2); 4]).unwrap();
    let margins: Vec<_> = (0..2)
        .flat_map(|a| [[0, 1], [2, 3], [0, 2], [1, 3]].map(|[x, y]| sum(&[(a, x), (a, y)], 2)))
        .collect();
    assert_eq!(audit(&cube, &margins), RangeError::NotTwoWay);
    // A diagonal pair overlaps two rows and two columns, and nests in none of them.
    let square = hidden(3, vec![Some(9); 3], vec![Some(9); 3]).unwrap();
    let diagonal = sum(&[(0, 0), (1, 1)], 6);
    assert_eq!(audit(&square, &[diagonal]), RangeError::NotTwoWay);
    // Rounded: the rows add to 20 and the columns to 21.
    let rounded = hidden(2, vec![Some(10); 2], vec![Some(10), Some(11)]).unwrap();
    assert_eq!(audit(&rounded, &[]), RangeError::Inconsistent);
    // One sum released twice with two totals.
    let twice = [sum(&[(0, 0)], 3), sum(&[(0, 0)], 4)];
    assert_eq!(audit(&square, &twice), RangeError::Inconsistent);
    assert_eq!(audit(&square, &[sum(&[], 1)]), RangeError::Inconsistent);
    let large = hidden(1, vec![None], vec![None; MAX_CELLS + 1]).unwrap();
    assert_eq!(audit(&large, &[]), RangeError::TooLarge);
    for cells in [&[(0, 3)][..], &[(3, 0)], &[(0, 0), (0, 0)]] {
        assert_eq!(audit(&square, &[sum(cells, 1)]), RangeError::Malformed);
    }
    assert_eq!(
        hidden(2, vec![None], vec![None]).unwrap_err(),
        RangeError::Malformed
    );
    // Balances near the limit of `i128`.
    let across = |balance: Vec<i128>| {
        let nodes = balance.len() as u32;
        let capacity = None;
        let hidden = (1..nodes).map(|to| HiddenFlow {
            from: 0,
            to,
            capacity,
        });
        let hidden = hidden.collect();
        flow_range(
            &FlowNet {
                nodes,
                hidden,
                balance,
            },
            0,
        )
    };
    let (top, bottom) = (i128::MAX, i128::MIN);
    assert_eq!(across(vec![top, -top]), Err(RangeError::Overflow));
    assert_eq!(across(vec![top, 1, bottom]), Err(RangeError::Overflow));
    assert_eq!(across(vec![1, -2]), Err(RangeError::Inconsistent));
    assert_eq!(across(vec![1, -1, 0, 5]), Err(RangeError::Inconsistent));
    assert_eq!(across(vec![0]), Err(RangeError::Malformed));
}

/// Repeatable values without a random source: a Weyl sequence on 1 to `most`.
fn spread(at: usize, most: u64) -> u64 {
    (at as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) % most + 1
}

#[test]
fn three_thousand_cells_stay_inside_the_step_budget() {
    let even = |row: usize, col: usize| spread(row * 50 + col, 9_999);
    // One cell in each row holds nearly everything, so many ranges need a full search.
    let skewed = |row: usize, col: usize| match col == row % 50 {
        true => 1_000_000 + spread(row, 9_999),
        false => spread(row * 50 + col, 40),
    };
    let shapes: [&dyn Fn(usize, usize) -> u64; 2] = [&even, &skewed];
    for value in shapes {
        let values: Vec<Vec<u64>> = (0..60)
            .map(|row| (0..50).map(|col| value(row, col)).collect())
            .collect();
        let table = printed(&values, |_, _| true);
        let exposure = table_exposure(&table, &[], TOLERANCE).unwrap();
        assert_eq!(exposure.cells.len(), 3_000);
        // The same walk, counted.
        let (net, _) = table_net(&table, &[]).unwrap();
        let mut walk = Assignment::feasible(&net, STEP_BUDGET).unwrap();
        for edge in 0..3_000 {
            let enough = |lower, upper| TOLERANCE.exceeded(lower, upper);
            walk.range(edge, enough).unwrap();
        }
        println!("3,000 cells: {} of {STEP_BUDGET} steps", walk.steps);
        assert!(walk.steps * 2 < STEP_BUDGET, "{} steps", walk.steps);
        // And a budget that is too small ends the walk instead of the answer changing.
        let short = Assignment::feasible(&net, walk.steps - 1).unwrap();
        let mut short = short;
        let ends = (0..3_000).find_map(|edge| {
            let enough = |lower, upper| TOLERANCE.exceeded(lower, upper);
            short.range(edge, enough).err()
        });
        assert_eq!(ends, Some(RangeError::TooLarge));
    }
}

/// True when a text holds one of the numbers that must stay hidden.
fn leaks(text: &str, secrets: &[u64]) -> bool {
    let holds = |secret: &u64| text.contains(&secret.to_string());
    secrets.iter().any(holds)
}

fn small_table() -> impl Strategy<Value = (Vec<Vec<u64>>, Vec<bool>)> {
    (2_usize..=3, 2_usize..=4).prop_flat_map(|(rows, cols)| {
        let values = prop::collection::vec(prop::collection::vec(0_u64..=4, cols), rows);
        (values, hidden_mask(rows * cols, 8))
    })
}

/// Which cells are hidden: any share of them, at most `most`.
fn hidden_mask(cells: usize, most: usize) -> impl Strategy<Value = Vec<bool>> {
    (0_u8..=100, prop::collection::vec(0_u8..100, cells)).prop_map(move |(share, draws)| {
        let mut left = most;
        let mut hide = |draw| {
            let hide = draw < share && left > 0;
            left -= usize::from(hide);
            hide
        };
        draws.into_iter().map(&mut hide).collect()
    })
}

/// Every range of a table, and every verdict, against the ones found by enumeration.
fn check_ranges(
    table: &TwoWayTable,
    released: &[ReleasedSum],
    expected: &[(u64, u64)],
) -> Result<(), TestCaseError> {
    let (net, _) = table_net(table, released).unwrap();
    // One assignment carried through all cells, as `table_exposure` does, and a new one for each.
    let mut carried = Assignment::feasible(&net, STEP_BUDGET).unwrap();
    prop_assert_eq!(net.hidden.len(), expected.len());
    for (edge, &(lower, upper)) in expected.iter().enumerate() {
        let upper = Some(upper);
        prop_assert_eq!(flow_range(&net, edge), Ok(FlowRange { lower, upper }));
        let found = carried.range(edge, |_, _| false).unwrap();
        prop_assert_eq!(found, (lower.into(), upper.map(u128::from)));
    }
    let exposure = table_exposure(table, released, TOLERANCE).unwrap();
    let verdicts: Vec<_> = exposure.cells.iter().map(|cell| cell.2).collect();
    let wanted: Vec<_> = expected.iter().map(|&range| verdict(range)).collect();
    prop_assert_eq!(verdicts, wanted);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn table_ranges_equal_full_enumeration((values, mask) in small_table()) {
        let cols = values[0].len();
        let table = printed(&values, |row, col| mask[row * cols + col]);
        let known: Vec<_> = (0..mask.len())
            .map(|at| (!mask[at]).then_some(values[at / cols][at % cols]))
            .collect();
        check_ranges(&table, &[], &enumerate(&known, &line_sums(&values)))?;
    }

    #[test]
    fn ranges_after_earlier_releases_equal_full_enumeration(
        (values, mask) in (2_usize..=3, 3_usize..=4).prop_flat_map(|(rows, cols)| {
            let values = prop::collection::vec(prop::collection::vec(0_u64..=4, cols), rows);
            (values, hidden_mask(rows * cols, 8))
        }),
        extra in prop::collection::vec((0_u8..4, 0_usize..3, 0_usize..4, 1_usize..4), 1..=3),
    ) {
        let (rows, cols) = (values.len(), values[0].len());
        // Part of a row, part of a column, several rows, or several columns.
        let blocks: Vec<Vec<usize>> = extra
            .iter()
            .map(|&(kind, row, col, span)| {
                let (row, col) = (row % rows, col % cols);
                let (down, across) = match kind {
                    0 => (row..row + 1, col..(col + span).min(cols)),
                    1 => (row..(row + span).min(rows), col..col + 1),
                    2 => (row..(row + span).min(rows), 0..cols),
                    _ => (0..rows, col..(col + span).min(cols)),
                };
                down.flat_map(|row| across.clone().map(move |col| row * cols + col)).collect()
            })
            .collect();
        let mut sums = line_sums(&values);
        for block in &blocks {
            let total = block.iter().map(|&at| values[at / cols][at % cols]).sum();
            sums.push((block.clone(), total));
        }
        let released: Vec<_> = sums[rows + cols..]
            .iter()
            .map(|(cells, total)| ReleasedSum {
                cells: cells.iter().map(|&at| ((at / cols) as u32, (at % cols) as u32)).collect(),
                total: *total,
            })
            .collect();
        let table = printed(&values, |row, col| mask[row * cols + col]);
        // Two families exist exactly when some way of dealing the sums out leaves no clash.
        let clash = |a: &[usize], b: &[usize]| {
            let shared = a.iter().filter(|at| b.contains(at)).count();
            shared > 0 && shared < a.len() && shared < b.len()
        };
        let clashes: Vec<(usize, usize)> = (0..sums.len())
            .flat_map(|a| (0..a).map(move |b| (a, b)))
            .filter(|&(a, b)| clash(&sums[a].0, &sums[b].0))
            .collect();
        let splits = (0_u32..1 << sums.len())
            .any(|deal| clashes.iter().all(|&(a, b)| deal >> a & 1 != deal >> b & 1));
        if splits {
            let known: Vec<_> = (0..mask.len())
                .map(|at| (!mask[at]).then_some(values[at / cols][at % cols]))
                .collect();
            check_ranges(&table, &released, &enumerate(&known, &sums))?;
        } else {
            let refused = table_exposure(&table, &released, TOLERANCE);
            prop_assert_eq!(refused, Err(RangeError::NotTwoWay));
        }
    }

    #[test]
    fn flow_sheet_ranges_equal_full_enumeration(
        (nodes, flows) in (3_u32..=5).prop_flat_map(|nodes| {
            let flow = (0..nodes, 0..nodes, 0_u64..=5, 0_u64..=5);
            (Just(nodes), prop::collection::vec(flow, 1..=5))
        }),
    ) {
        // Each flow has a capacity from 0 to 5 and a true value that fits it.
        let truth: Vec<u64> = flows.iter().map(|&(_, _, a, b)| a.min(b)).collect();
        let most: Vec<u64> = flows.iter().map(|&(_, _, a, b)| a.max(b)).collect();
        let net_out = |values: &[u64]| {
            let mut out = vec![0_i128; nodes as usize];
            for (&(from, to, _, _), &value) in flows.iter().zip(values) {
                out[from as usize] += i128::from(value);
                out[to as usize] -= i128::from(value);
            }
            out
        };
        let balance = net_out(&truth);
        let mut expected = vec![(u64::MAX, 0); flows.len()];
        let mut values = vec![0; flows.len()];
        loop {
            if net_out(&values) == balance {
                for (range, &value) in expected.iter_mut().zip(&values) {
                    *range = (range.0.min(value), range.1.max(value));
                }
            }
            // Count up through every combination, one wheel at a time.
            let Some(at) = (0..values.len()).find(|&at| values[at] < most[at]) else { break };
            values[at] += 1;
            values[..at].fill(0);
        }
        let hidden = flows
            .iter()
            .zip(&most)
            .map(|(&(from, to, _, _), &most)| HiddenFlow { from, to, capacity: Some(most) })
            .collect();
        let net = FlowNet { nodes, hidden, balance };
        for (edge, &(lower, upper)) in expected.iter().enumerate() {
            prop_assert!((lower..=upper).contains(&truth[edge]));
            let upper = Some(upper);
            prop_assert_eq!(flow_range(&net, edge), Ok(FlowRange { lower, upper }));
        }
    }

    #[test]
    fn checkable_meters_equal_the_rank_test(
        (nodes, flows) in (3_u32..=12).prop_flat_map(|nodes| {
            (Just(nodes), prop::collection::vec((0..nodes, 0..nodes, any::<bool>()), 1..=24))
        }),
    ) {
        let part = |measured| {
            let kept = flows.iter().filter(move |flow| flow.2 == measured);
            kept.map(|&(from, to, _)| (from, to)).collect::<Vec<_>>()
        };
        let (measured, hidden) = (part(true), part(false));
        let columns: Vec<_> = hidden.iter().map(|&ends| column(nodes as usize, ends)).collect();
        let without = rank(columns.clone());
        // A meter adds an equation of its own exactly when its column is new to the hidden ones.
        let adds = |&ends: &(u32, u32)| {
            let mut columns = columns.clone();
            columns.push(column(nodes as usize, ends));
            rank(columns) > without
        };
        let expected: Vec<bool> = measured.iter().map(adds).collect();
        prop_assert_eq!(checkable_meters(nodes, &measured, &hidden), expected);
    }

    #[test]
    fn the_audit_prints_no_hidden_number(
        rows in 2_usize..=5,
        cols in 2_usize..=5,
        draws in prop::collection::vec(1_000_003_u64..9_000_000, 25),
        mask in hidden_mask(25, 25),
        off in 0_u64..=1,
    ) {
        let values: Vec<Vec<u64>> = draws.chunks(cols).take(rows).map(<[u64]>::to_vec).collect();
        let hides = |row: usize, col: usize| mask[row * cols + col];
        let mut table = printed(&values, hides);
        // Half the tables do not add up, so that the refusals are searched as well.
        table.row_totals[0] = table.row_totals[0].map(|total| total + off);
        let mut secrets: Vec<u64> = Vec::new();
        let mut col_sums = vec![0; cols];
        for (row, line) in values.iter().enumerate() {
            let mut row_sum = 0;
            for (col, &value) in line.iter().enumerate().filter(|&(col, _)| hides(row, col)) {
                secrets.push(value);
                row_sum += value;
                col_sums[col] += value;
            }
            secrets.push(row_sum);
        }
        secrets.extend(col_sums);
        secrets.retain(|&secret| secret > 0);
        let text = match table_exposure(&table, &[], TOLERANCE) {
            Ok(exposure) => format!("{exposure:?}"),
            Err(error) => format!("{error:?} {error}"),
        };
        prop_assert!(!leaks(&text, &secrets), "{}", text);
        // The control: an audit that printed the range it found would be caught.
        let (net, _) = table_net(&table, &[]).unwrap();
        let ends: Vec<_> = net.hidden.iter().map(|flow| (flow.from, flow.to)).collect();
        if let (0, Some(edge)) = (off, fixed_by_balance(net.nodes, &ends).iter().position(|&f| f)) {
            let planted = format!("{:?}", flow_range(&net, edge));
            prop_assert!(leaks(&planted, &secrets), "{}", planted);
        }
    }

    #[test]
    fn no_network_makes_the_audit_panic(
        nodes in 0_u32..5,
        hidden in prop::collection::vec((0_u32..6, 0_u32..6, any::<Option<u64>>()), 0..6),
        balance in prop::collection::vec(any::<i128>(), 0..6),
        closed in any::<bool>(),
    ) {
        let mut balance = balance;
        if closed {
            balance.resize(nodes as usize, 0);
            let sum = balance.iter().skip(1).fold(0_i128, |sum, &x| sum.wrapping_add(x));
            if let Some(outside) = balance.first_mut() {
                *outside = sum.wrapping_neg();
            }
        }
        let hidden = hidden
            .into_iter()
            .map(|(from, to, capacity)| HiddenFlow { from, to, capacity })
            .collect();
        let net = FlowNet { nodes, hidden, balance };
        for edge in 0..=net.hidden.len() {
            if let Ok(FlowRange { lower, upper: Some(upper) }) = flow_range(&net, edge) {
                prop_assert!(lower <= upper);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Without a limit on any value, a cell is fixed exactly when its column is independent of the other
    /// hidden columns, so that no change to the rest can make up for a change to it.
    #[test]
    fn a_cell_is_fixed_by_the_totals_exactly_when_elimination_says_so(
        (rows, cols, mask) in (2_usize..=40, 2_usize..=20).prop_flat_map(|(rows, cols)| {
            (Just(rows), Just(cols), hidden_mask(rows * cols, 90))
        }),
    ) {
        // The outside node is not needed here: rows are nodes 0 to rows - 1, and columns follow.
        let nodes = rows + cols;
        let hidden: Vec<(u32, u32)> = (0..mask.len())
            .filter(|&at| mask[at])
            .map(|at| ((at / cols) as u32, (rows + at % cols) as u32))
            .collect();
        let columns: Vec<_> = hidden.iter().map(|&ends| column(nodes, ends)).collect();
        let whole = rank(columns.clone());
        let fixed = |at: usize| {
            let mut others = columns.clone();
            others.remove(at);
            rank(others) < whole
        };
        let expected: Vec<bool> = (0..hidden.len()).map(fixed).collect();
        prop_assert_eq!(fixed_by_balance(nodes as u32, &hidden), expected);
    }
}
