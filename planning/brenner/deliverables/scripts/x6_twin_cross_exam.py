"""Read-only controls for the B6 cross-examination."""

import argparse
import math
import re
import runpy
from collections import defaultdict
from fractions import Fraction
from pathlib import Path


def decision_controls():
    def rail_gain(quarry_output, prior_commitment=0, yard_throughput=15_000):
        available = quarry_output - prior_commitment
        displaced = min(max(0, 35_000 - available), yard_throughput)
        return 3 * displaced - 18_000

    capacity_flip = (
        rail_gain(31_000),
        rail_gain(31_000, prior_commitment=7_000),
        rail_gain(25_000, yard_throughput=5_000),
    )
    assert capacity_flip == (-6_000, 15_000, -3_000)
    print("RAIL decline bound, with precommitment, buy with capped yard:", capacity_flip)

    losses = ((0, 10), (10, 0))  # rows are worlds, columns are frozen routes
    clairvoyant_loss = max(min(row) for row in losses)
    fixed_route_loss = min(max(column) for column in zip(*losses))
    guaranteed_loss = 3
    assert clairvoyant_loss < guaranteed_loss < fixed_route_loss
    assert Fraction(10, 2) > guaranteed_loss  # minimax even with randomized routes
    print("POLICY cost: clairvoyant, guaranteed, fixed minimax, randomized minimax:",
          clairvoyant_loss, guaranteed_loss, fixed_route_loss, 5)

    local = Fraction(24, 5) + 18
    via_yard = Fraction(11, 5) + 18 + 4 + 2
    assert local < via_yard
    print(f"ROUTE full cost $/st: 24-mile local {float(local):.2f}, "
          f"11-mile last mile via yard {float(via_yard):.2f}")

    def stock_balance(opening, extraction, inbound, closing, outward, use, loss):
        return opening + extraction + inbound - closing - outward - use - loss

    assert stock_balance(10, 0, 0, 0, 0, 10, 0) == 0
    assert stock_balance(0, 10, 10, 0, 10, 10, 0) == 0
    print("STOCK: 10 st service with zero production and zero receipts; "
          "10 st gross inbound and 10 st outbound have zero net inward flow")


def gates():
    n = 30
    p_actionable = 0.80
    p_win = 0.75
    # Wins are a subset of actionable blocks.
    joint = sum(
        math.comb(n, actionable) * math.comb(actionable, wins)
        * p_win**wins * (p_actionable - p_win)**(actionable - wins)
        * (1 - p_actionable)**(n - actionable)
        for actionable in range(24, n + 1)
        for wins in range(20, actionable + 1)
    )
    assert 0.57 < joint < 0.64
    within_3pct_low = Fraction(923) * Fraction(97, 100)
    within_3pct_high = Fraction(870) * Fraction(103, 100)
    assert within_3pct_high - within_3pct_low == Fraction(79, 100)
    print(f"GATES win+actionable joint pass={joint:.5f}; "
          f"0/3 upper95={1 - .05**(1/3):.5f}; "
          f"3% dual-vintage overlap={float(within_3pct_low):.2f}.."
          f"{float(within_3pct_high):.2f} Mt")

    short_tons = Fraction(5280 * 12 * 8, 12 * 27) * Fraction(145, 100)
    tonnes = short_tons * Fraction("0.90718474")
    print(f"LANE-MILE {float(short_tons):.5f} st, {float(tonnes):.5f} t")


def pa_rows(b6_snapshot, b5_workbook):
    scripts = Path(__file__).parent
    b6 = runpy.run_path(str(scripts / "b6_twin_refuters.py"))
    b5 = runpy.run_path(str(scripts / "b5_primary_data_audit.py"))
    b6_original = defaultdict(int)
    published = {}
    excluded_by_b5 = []
    county = ""
    for line, cells in b6["xlsx_rows"](b6_snapshot, 1):
        heading = cells.get("A", "").strip()
        if heading.endswith(" County") and not cells.get("B"):
            county = heading
        if re.fullmatch(r".+ County\s+Total", heading) and cells.get("E", "").isdigit():
            published[county] = int(cells["E"])
        if county and all(cells.get(col) for col in "ABCEI") and cells["E"].isdigit():
            b6_original[county] += int(cells["E"])
            if re.search("total", f'{cells["A"]} {cells["C"]}', re.I):
                excluded_by_b5.append((line, heading, cells["B"], cells["C"], cells["E"], cells["I"]))

    mismatches = {county: (total, published[county])
                  for county, total in b6_original.items()
                  if county in published and total != published[county]}
    b5_grand_total = next(
        row[4] for rows in b5["read_xlsx_sheets"](str(b5_workbook)).values()
        for row in rows if row and row[0].strip() == "Statewide Totals"
    )
    assert len(excluded_by_b5) == 1 and excluded_by_b5[0][-2:] == ("5940", "780")
    assert b6_snapshot.read_bytes() == b5_workbook.read_bytes()
    assert mismatches == {"Potter County": (128_800, 126_800)}
    assert sum(published.values()) == int(b5_grand_total) == 103_945_203
    print("PA byte-identical workbook, different parsers; skipped permit:", excluded_by_b5[0])
    print(f"PA county subtotal differences: {mismatches}; matched-key count={len(b6_original.keys() & published.keys())}; "
          f"printed county totals sum={sum(published.values()):,}; "
          f"row sum={sum(b6_original.values()):,}; printed statewide={b5_grand_total}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("b6_pa_workbook", type=Path)
    parser.add_argument("b5_pa_workbook", type=Path)
    args = parser.parse_args()
    decision_controls()
    gates()
    pa_rows(args.b6_pa_workbook, args.b5_pa_workbook)
