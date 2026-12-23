//! Range audit: how closely can a hidden number be worked out from the known ones? (BD-019.09,
//! ADR-DATA-03, KILL-TWIN-1, INV-TALLY-3.)
//!
//! A withheld table cell and an unmetered plant flow are the same thing: an edge of unknown value in
//! a network whose node balances are known. Its possible values form an interval. From any feasible
//! assignment, the upper end is the current value plus the most that can be sent from the edge's head
//! back to its tail through the other hidden edges; the lower end is the current value minus the most
//! that can be sent from tail to head. Every value is a non-negative integer.
//!
//! Two-way structure only. Every known sum of a table must fit one of two families in which any two
//! sums nest or are disjoint. Anything else, three-way tables included, is refused, not approximated.
//!
//! `table_exposure` returns positions and verdicts, never a range or a value, and no error holds a
//! number, so the audit cannot become the leak. `flow_range` does return numbers. Its callers are plant
//! code and audits of our own releases, never a source's withheld cells.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

/// Most nodes in one network: table lines, released sums and the outside.
pub const MAX_NODES: usize = 8_192;
/// Most hidden flows in one network, and most cells in one table.
pub const MAX_CELLS: usize = 4_096;
/// Most augmenting steps in one call. One step is one search for a path along which value can move.
pub const STEP_BUDGET: u64 = 100_000;
/// Most (sum, sum) pairs compared, cell by cell, while the known sums are sorted into two families.
const PAIR_BUDGET: usize = 1 << 24;

/// The node that stands for everything outside the plant or the table.
const OUTSIDE: usize = 0;

/// One unmeasured flow. `capacity` is the most it can carry, if that is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HiddenFlow {
    pub from: u32,
    pub to: u32,
    pub capacity: Option<u64>,
}

/// Hidden flows between nodes. `balance[v]` is known inflow minus known outflow at node `v`, which is
/// what the hidden flows must carry away from it. Node 0 is the outside, and the balances sum to zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowNet {
    pub nodes: u32,
    pub hidden: Vec<HiddenFlow>,
    pub balance: Vec<i128>,
}

/// Every value one hidden flow can take. `upper` is `None` when nothing limits it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlowRange {
    pub lower: u64,
    pub upper: Option<u64>,
}

/// Why no answer is given. No variant carries a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeError {
    /// No assignment of non-negative values meets the known totals, for example because they are
    /// rounded.
    Inconsistent,
    /// Above the registered size or step budget. A release this large counts as unaudited.
    TooLarge,
    /// A value does not fit the result type.
    Overflow,
    /// The known sums do not split into two families that nest.
    NotTwoWay,
    /// The input does not describe a network or a table: a node, cell or line that does not exist, a
    /// cell named twice in one sum, or rows of unequal length.
    Malformed,
}

impl fmt::Display for RangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Inconsistent => "no assignment meets the known totals",
            Self::TooLarge => "above the registered size or step budget",
            Self::Overflow => "a value does not fit the result type",
            Self::NotTwoWay => "the known sums do not split into two nested families",
            Self::Malformed => "the input names a node, cell or line that does not exist",
        })
    }
}

impl std::error::Error for RangeError {}

/// Every value `net.hidden[edge]` can take.
pub fn flow_range(net: &FlowNet, edge: usize) -> Result<FlowRange, RangeError> {
    if edge >= net.hidden.len() {
        return Err(RangeError::Malformed);
    }
    let (lower, upper) = Assignment::feasible(net, STEP_BUDGET)?.range(edge, |_, _| false)?;
    let fit = |value: u128| u64::try_from(value).map_err(|_| RangeError::Overflow);
    Ok(FlowRange {
        lower: fit(lower)?,
        upper: upper.map(fit).transpose()?,
    })
}

/// Which hidden flows the balances fix on their own, with no limit on any value: those whose removal
/// disconnects their two ends. An edge that names a missing node makes every answer `false`.
pub fn fixed_by_balance(nodes: u32, hidden: &[(u32, u32)]) -> Vec<bool> {
    let mut fixed = vec![false; hidden.len()];
    let count = nodes as usize;
    if hidden.iter().any(|&(a, b)| a >= nodes || b >= nodes) {
        return fixed;
    }
    let mut touching = vec![Vec::new(); count];
    for (edge, &(a, b)) in hidden.iter().enumerate() {
        touching[a as usize].push((edge, b as usize));
        touching[b as usize].push((edge, a as usize));
    }
    // Depth-first search with an explicit stack. `low` is the earliest node reachable from a subtree
    // by one edge that is not the one it was entered by.
    let (mut order, mut low) = (vec![usize::MAX; count], vec![usize::MAX; count]);
    let mut clock = 0;
    for root in 0..count {
        if order[root] != usize::MAX {
            continue;
        }
        (order[root], low[root]) = (clock, clock);
        clock += 1;
        let mut stack = vec![(root, usize::MAX, 0)];
        while let Some(&mut (node, entered, ref mut next)) = stack.last_mut() {
            if let Some(&(edge, other)) = touching[node].get(*next) {
                *next += 1;
                if edge == entered {
                    continue;
                }
                if order[other] == usize::MAX {
                    (order[other], low[other]) = (clock, clock);
                    clock += 1;
                    stack.push((other, edge, 0));
                } else {
                    low[node] = low[node].min(order[other]);
                }
            } else {
                stack.pop();
                if let Some(&(parent, _, _)) = stack.last() {
                    low[parent] = low[parent].min(low[node]);
                    fixed[entered] = low[node] > order[parent];
                }
            }
        }
    }
    fixed
}

/// Which meters can be checked against the others: those whose two ends still lie apart once every
/// unmeasured flow has merged its own two ends. It needs only the drawing, so it can be asked before
/// any reading exists. An edge that names a missing node makes every answer `false`.
pub fn checkable_meters(nodes: u32, measured: &[(u32, u32)], hidden: &[(u32, u32)]) -> Vec<bool> {
    let inside = |&(a, b): &(u32, u32)| a < nodes && b < nodes;
    if !measured.iter().chain(hidden).all(inside) {
        return vec![false; measured.len()];
    }
    let mut group: Vec<usize> = (0..nodes as usize).collect();
    fn find(group: &mut [usize], mut node: usize) -> usize {
        while group[node] != node {
            group[node] = group[group[node]];
            node = group[node];
        }
        node
    }
    for &(a, b) in hidden {
        let (a, b) = (find(&mut group, a as usize), find(&mut group, b as usize));
        group[a] = b;
    }
    measured
        .iter()
        .map(|&(a, b)| find(&mut group, a as usize) != find(&mut group, b as usize))
        .collect()
}

/// One cell as the public sees it. A withheld cell has no value here, by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableCell {
    Printed(u64),
    Withheld,
}

/// A two-way table as printed. A line total that is not printed is `None`. A printed grand total is a
/// `ReleasedSum` over every cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwoWayTable {
    cols: usize,
    cells: Vec<TableCell>,
    row_totals: Vec<Option<u64>>,
    col_totals: Vec<Option<u64>>,
}

impl TwoWayTable {
    pub fn new(
        rows: &[Vec<TableCell>],
        row_totals: Vec<Option<u64>>,
        col_totals: Vec<Option<u64>>,
    ) -> Result<Self, RangeError> {
        let cols = col_totals.len();
        if rows.len() != row_totals.len() || rows.iter().any(|row| row.len() != cols) {
            return Err(RangeError::Malformed);
        }
        Ok(Self {
            cols,
            cells: rows.concat(),
            row_totals,
            col_totals,
        })
    }

    fn position(&self, cell: usize) -> (u32, u32) {
        ((cell / self.cols) as u32, (cell % self.cols) as u32)
    }

    fn index(&self, (row, col): (u32, u32)) -> Result<usize, RangeError> {
        let (row, col) = (row as usize, col as usize);
        if row >= self.row_totals.len() || col >= self.cols {
            return Err(RangeError::Malformed);
        }
        Ok(row * self.cols + col)
    }
}

/// A sum over the same source rows that is already public.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleasedSum {
    pub cells: Vec<(u32, u32)>,
    pub total: u64,
}

/// How wide a range must be, as a share of its upper end, before a withheld cell counts as protected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExposureTolerance {
    num: u32,
    den: u32,
}

impl ExposureTolerance {
    /// The one number the project uses: 20%. The owner may change it here. It never comes from a source
    /// registry row.
    pub const REGISTERED: Self = Self { num: 1, den: 5 };

    /// A share from 0 to 1.
    pub const fn new(num: u32, den: u32) -> Option<Self> {
        if den == 0 || num > den {
            return None;
        }
        Some(Self { num, den })
    }

    /// True once a range that reaches from `lower` to `upper` is too wide to be `Narrow`. Widening it
    /// further never makes this false again.
    fn exceeded(self, lower: u128, upper: u128) -> bool {
        lower * u128::from(self.den) < upper * u128::from(self.den - self.num)
    }
}

/// How much the public numbers say about one withheld cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exposure {
    /// One value is possible.
    Exact,
    /// The possible values span no more than the tolerance.
    Narrow,
    Wide,
}

/// The verdict on each withheld cell, in row order, as (row, column, exposure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableExposure {
    pub cells: Vec<(u32, u32, Exposure)>,
}

/// What the printed table, together with every sum released earlier, gives away about each withheld
/// cell.
pub fn table_exposure(
    table: &TwoWayTable,
    released: &[ReleasedSum],
    tolerance: ExposureTolerance,
) -> Result<TableExposure, RangeError> {
    let (net, withheld) = table_net(table, released)?;
    let ends: Vec<_> = net.hidden.iter().map(|flow| (flow.from, flow.to)).collect();
    let fixed = fixed_by_balance(net.nodes, &ends);
    let mut assignment = Assignment::feasible(&net, STEP_BUDGET)?;
    let mut cells = Vec::with_capacity(withheld.len());
    for (edge, (row, col)) in withheld.into_iter().enumerate() {
        let exposure = if fixed[edge] {
            Exposure::Exact
        } else {
            match assignment.range(edge, |lower, upper| tolerance.exceeded(lower, upper))? {
                (lower, Some(upper)) if lower == upper => Exposure::Exact,
                (lower, Some(upper)) if !tolerance.exceeded(lower, upper) => Exposure::Narrow,
                _ => Exposure::Wide,
            }
        };
        cells.push((row, col, exposure));
    }
    Ok(TableExposure { cells })
}

/// The network of a table. Each known sum is a node, and its total is a known flow on the link to the
/// smallest sum around it in the same family. A cell is a flow from its smallest sum in the first
/// family to its smallest sum in the second. The outside is the root of both. Returns the position of
/// the withheld cell behind each hidden flow.
fn table_net(
    table: &TwoWayTable,
    released: &[ReleasedSum],
) -> Result<(FlowNet, Vec<(u32, u32)>), RangeError> {
    let (rows, cols, size) = (table.row_totals.len(), table.cols, table.cells.len());
    if size > MAX_CELLS || rows + cols + released.len() >= MAX_NODES {
        return Err(RangeError::TooLarge);
    }
    let mut sums: BTreeMap<Vec<usize>, u64> = BTreeMap::new();
    let mut know = |mut cells: Vec<usize>, total: u64| {
        cells.sort_unstable();
        if cells.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(RangeError::Malformed);
        }
        let nothing = cells.is_empty() && total != 0;
        if nothing || *sums.entry(cells).or_insert(total) != total {
            return Err(RangeError::Inconsistent);
        }
        Ok(())
    };
    for (row, total) in table.row_totals.iter().enumerate() {
        if let Some(total) = *total {
            know((row * cols..(row + 1) * cols).collect(), total)?;
        }
    }
    for (col, total) in table.col_totals.iter().enumerate() {
        if let Some(total) = *total {
            know((col..size).step_by(cols).collect(), total)?;
        }
    }
    for sum in released {
        if sum.cells.len() > size {
            return Err(RangeError::Malformed);
        }
        let cells: Result<Vec<_>, _> = sum.cells.iter().map(|&at| table.index(at)).collect();
        know(cells?, sum.total)?;
    }
    sums.remove(&Vec::new());

    let sizes: Vec<usize> = sums.keys().map(Vec::len).collect();
    let mut around = vec![Vec::new(); size];
    for (sum, cells) in sums.keys().enumerate() {
        for &cell in cells {
            around[cell].push(sum);
        }
    }
    let family = two_families(&sizes, &around)?;

    let nodes = sizes.len() + 1;
    let mut balance = vec![0_i128; nodes];
    let mut parent = vec![OUTSIDE; nodes];
    let mut hidden = Vec::new();
    let mut withheld = Vec::new();
    for (cell, sums_here) in around.iter().enumerate() {
        // Within a family, the sums around one cell nest, so size puts them in order.
        let home = [false, true].map(|side| {
            let mut chain: Vec<usize> = sums_here
                .iter()
                .copied()
                .filter(|&sum| family[sum] == side)
                .collect();
            chain.sort_unstable_by_key(|&sum| sizes[sum]);
            for pair in chain.windows(2) {
                parent[pair[0] + 1] = pair[1] + 1;
            }
            chain.first().map_or(OUTSIDE, |&sum| sum + 1)
        });
        match table.cells[cell] {
            TableCell::Printed(value) => {
                balance[home[0]] -= i128::from(value);
                balance[home[1]] += i128::from(value);
            }
            TableCell::Withheld => {
                hidden.push(HiddenFlow {
                    from: home[0] as u32,
                    to: home[1] as u32,
                    capacity: None,
                });
                withheld.push(table.position(cell));
            }
        }
    }
    for (sum, &total) in sums.values().enumerate() {
        let total = if family[sum] {
            -i128::from(total)
        } else {
            i128::from(total)
        };
        balance[sum + 1] += total;
        balance[parent[sum + 1]] -= total;
    }
    let net = FlowNet {
        nodes: nodes as u32,
        hidden,
        balance,
    };
    Ok((net, withheld))
}

/// Split the sums so that any two in the same family nest or are disjoint. Two sums that overlap
/// without nesting must part, so the split exists exactly when that relation has no odd cycle.
fn two_families(sizes: &[usize], around: &[Vec<usize>]) -> Result<Vec<bool>, RangeError> {
    let pairs: usize = around.iter().map(|sums| sums.len() * sums.len()).sum();
    if pairs > PAIR_BUDGET {
        return Err(RangeError::TooLarge);
    }
    let mut shared: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for sums in around {
        for (i, &a) in sums.iter().enumerate() {
            for &b in &sums[i + 1..] {
                *shared.entry((a, b)).or_default() += 1;
            }
        }
    }
    let mut apart = vec![Vec::new(); sizes.len()];
    for (&(a, b), &cells) in &shared {
        if cells < sizes[a].min(sizes[b]) {
            apart[a].push(b);
            apart[b].push(a);
        }
    }
    let mut family = vec![None; sizes.len()];
    for first in 0..sizes.len() {
        if family[first].is_some() {
            continue;
        }
        family[first] = Some(false);
        let mut queue = vec![first];
        while let Some(sum) = queue.pop() {
            let other = family[sum].map(|side: bool| !side);
            for &next in &apart[sum] {
                if family[next].is_none() {
                    family[next] = other;
                    queue.push(next);
                } else if family[next] != other {
                    return Err(RangeError::NotTwoWay);
                }
            }
        }
    }
    Ok(family.into_iter().map(|side| side == Some(true)).collect())
}

/// One assignment that meets every balance, and stays one while value is moved around.
struct Assignment<'a> {
    net: &'a FlowNet,
    /// The hidden flows at each node, as (index, whether it leaves the node).
    touching: Vec<Vec<(usize, bool)>>,
    value: Vec<u128>,
    steps: u64,
    budget: u64,
}

/// A walk along hidden flows, as (index, whether it follows the flow's direction).
type Path = Vec<(usize, bool)>;

impl<'a> Assignment<'a> {
    fn feasible(net: &'a FlowNet, budget: u64) -> Result<Self, RangeError> {
        let nodes = net.nodes as usize;
        if nodes > MAX_NODES || net.hidden.len() > MAX_CELLS {
            return Err(RangeError::TooLarge);
        }
        let stray = |flow: &HiddenFlow| flow.from >= net.nodes || flow.to >= net.nodes;
        if net.balance.len() != nodes || net.hidden.iter().any(stray) {
            return Err(RangeError::Malformed);
        }
        let mut sum = 0_i128;
        for &balance in &net.balance {
            sum = sum.checked_add(balance).ok_or(RangeError::Overflow)?;
        }
        if sum != 0 {
            return Err(RangeError::Inconsistent);
        }
        let mut touching = vec![Vec::new(); nodes];
        for (edge, flow) in net.hidden.iter().enumerate() {
            touching[flow.from as usize].push((edge, true));
            touching[flow.to as usize].push((edge, false));
        }
        let mut this = Self {
            net,
            touching,
            value: vec![0; net.hidden.len()],
            steps: 0,
            budget,
        };
        let mut owed = net.balance.clone();
        loop {
            let starts: Vec<usize> = (0..nodes).filter(|&node| owed[node] > 0).collect();
            if starts.is_empty() {
                return Ok(this);
            }
            let (start, end, path) = this
                .path(&starts, |node| owed[node] < 0, None, false)?
                .ok_or(RangeError::Inconsistent)?;
            let most = owed[start].unsigned_abs().min(owed[end].unsigned_abs());
            let moved = this.send(&path, most)?;
            let moved = i128::try_from(moved).map_err(|_| RangeError::Overflow)?;
            owed[start] -= moved;
            owed[end] += moved;
        }
    }

    /// The ends of one flow's range. `enough(lower, upper)` may stop the search early: the answer then
    /// lies inside the true range.
    fn range(
        &mut self,
        edge: usize,
        enough: impl Fn(u128, u128) -> bool,
    ) -> Result<(u128, Option<u128>), RangeError> {
        let flow = self.net.hidden[edge];
        let capacity = flow.capacity.map(u128::from);
        let (from, to) = (flow.from as usize, flow.to as usize);
        if from == to {
            return Ok((0, capacity));
        }
        let start = self.value[edge];
        let resting = self.value.clone();
        let mut lower = start;
        while lower > 0 && !enough(lower, start) {
            let Some((_, _, path)) = self.path(&[from], |node| node == to, Some(edge), false)?
            else {
                break;
            };
            lower -= self.send(&path, lower)?;
        }
        self.value = resting;
        if capacity.is_none()
            && self
                .path(&[to], |node| node == from, Some(edge), true)?
                .is_some()
        {
            return Ok((lower, None));
        }
        let mut upper = start;
        while capacity.is_none_or(|most| upper < most) && !enough(lower, upper) {
            let Some((_, _, path)) = self.path(&[to], |node| node == from, Some(edge), false)?
            else {
                break;
            };
            let room = capacity.map_or(u128::MAX - upper, |most| most - upper);
            upper += self.send(&path, room)?;
        }
        self.value[edge] = upper;
        Ok((lower, Some(upper)))
    }

    /// How much more a flow can carry in one direction. `None` is no limit.
    fn room(&self, (edge, forward): (usize, bool)) -> Option<u128> {
        if !forward {
            return Some(self.value[edge]);
        }
        let capacity = self.net.hidden[edge].capacity?;
        Some(u128::from(capacity) - self.value[edge])
    }

    /// A shortest path with room on every flow, from one of `starts` to a node that is an end, leaving
    /// `without` alone. With `endless`, only flows that have no limit are used.
    fn path(
        &mut self,
        starts: &[usize],
        end: impl Fn(usize) -> bool,
        without: Option<usize>,
        endless: bool,
    ) -> Result<Option<(usize, usize, Path)>, RangeError> {
        self.steps += 1;
        if self.steps > self.budget {
            return Err(RangeError::TooLarge);
        }
        let mut seen = vec![false; self.touching.len()];
        let mut entered = vec![None; self.touching.len()];
        let mut queue = VecDeque::new();
        for &start in starts {
            seen[start] = true;
            queue.push_back(start);
        }
        while let Some(node) = queue.pop_front() {
            if end(node) {
                let (mut at, mut path) = (node, Path::new());
                while let Some((edge, forward)) = entered[at] {
                    path.push((edge, forward));
                    let flow: HiddenFlow = self.net.hidden[edge];
                    at = if forward { flow.from } else { flow.to } as usize;
                }
                return Ok(Some((at, node, path)));
            }
            for &(edge, forward) in &self.touching[node] {
                let flow = self.net.hidden[edge];
                let next = if forward { flow.to } else { flow.from } as usize;
                let open = match self.room((edge, forward)) {
                    None => true,
                    Some(room) => room > 0 && !endless,
                };
                if open && !seen[next] && Some(edge) != without {
                    seen[next] = true;
                    entered[next] = Some((edge, forward));
                    queue.push_back(next);
                }
            }
        }
        Ok(None)
    }

    /// Move as much as the path carries, at most `most`. Returns the amount.
    fn send(&mut self, path: &Path, most: u128) -> Result<u128, RangeError> {
        let rooms = path.iter().filter_map(|&hop| self.room(hop));
        let amount = rooms.fold(most, u128::min);
        for &(edge, forward) in path {
            let value = &mut self.value[edge];
            *value = if forward {
                value.checked_add(amount).ok_or(RangeError::Overflow)?
            } else {
                *value - amount
            };
        }
        Ok(amount)
    }
}

#[cfg(test)]
mod tests;
