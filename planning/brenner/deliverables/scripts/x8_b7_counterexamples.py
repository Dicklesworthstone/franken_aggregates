"""Read-only synthetic cross-exam of B7. Run with `python3 -I` from planning/brenner."""

from dataclasses import replace
from fractions import Fraction
from math import ceil
from pathlib import Path
import runpy
from statistics import NormalDist


def check_reducer():
    b7 = runpy.run_path(str(Path(__file__).with_name("b7_agency_refuters.py")))
    state = b7["State"]()
    intent = b7["Intent"]("fulfill:ticket-A", (20, 8, 2))
    admit = b7["admit"]
    committed, result = admit(state, intent)
    assert result == "committed"
    assert admit(committed, intent) == (committed, "recorded")

    # Models a second request for the same ticket, with a different request ID.
    same_effect = replace(intent, occurrence="another-request:ticket-A", version=1)
    duplicated, result = admit(committed, same_effect)
    assert result == "committed" and duplicated.free == (60, 64, 8)
    assert len(duplicated.receipts) == 2

    second_ticket = replace(intent, occurrence="fulfill:ticket-B")
    unchanged, result = admit(committed, second_ticket)
    assert unchanged == committed and result == "stale"
    assert all(2 * debit <= room for debit, room in zip(intent.debit, state.free))
    assert len(unchanged.receipts) == 1  # The fixture stores committed receipts only.
    print("D fixture: a new request ID commits the same modeled ticket twice; exact replay stays idempotent.")
    print("D fixture: jointly feasible same-cut ticket B is stale serially; refusal has no stored receipt.")


def check_commitment_and_allocation():
    stock = 100
    promised = 60
    available_for_new = stock - promised
    assert available_for_new == 40 and promised + 50 > stock
    remaining_stock = stock - promised
    remaining_reservation = 0
    assert remaining_stock - remaining_reservation == available_for_new
    assert remaining_stock - promised == -20
    print("Reservation: 60 of 100 promised leaves 40 for a new sale; fulfillment transfers the original 60.")

    obligations = [(1, 60), (1, 60)]  # Legal capacity is 60 per day.
    assert sum(t for day, t in obligations if day == 1) == 120
    assert sum(t for _, t in obligations) <= 120  # Total over two days.
    print("Capacity: a 120 st two-day cap can hide a 120/60 st overload on day 1.")

    routine = [True] * 95
    rare = [False] * 5
    timely = sum(routine + rare)
    fulfilled = timely * 10
    feasible = 100 * 10
    assert timely == 95 and Fraction(fulfilled, feasible) == Fraction(95, 100)
    assert sum(rare) == 0
    print("Arbitration: 95/100 timely and 950/1000 st fulfilled, but 0/5 in a rare desk stratum.")


def check_witness_and_import():
    b7 = runpy.run_path(str(Path(__file__).with_name("b7_agency_refuters.py")))
    events = ["reserved", "fulfilled", "permit_hold"]
    # Change occurs before independent checkpointing; its observed chain is exact.
    captured = b7["hash_chain"](events[:-1])
    witness = (len(captured), captured[-1][1])
    assert b7["verify"](captured, witness)
    assert set(events) - {event for event, _ in captured} == {"permit_hold"}
    intake_upper, scheduled_cutoff, actual_first_release_lower = 99, 100, 98
    assert intake_upper < scheduled_cutoff and intake_upper >= actual_first_release_lower
    print("Witness: independent terminal authenticates a pre-capture omission; 99 < 100 can follow release at 98.")

    received = {10, 12}
    expected = set(range(10, max(received) + 1))
    assert max(received) == 12 and expected - received == {11}
    public_total, own_tons = 100, 60
    assert public_total - own_tons == 40
    print("Import: high-water 12 leaves gap 11; a public total minus the own-only contribution reveals a residual.")


def check_power():
    normal = NormalDist()
    power_z = normal.inv_cdf(0.8)
    n_fixed = ceil(((normal.inv_cdf(0.95) + power_z) / 0.2) ** 2)
    assert n_fixed == 155
    dispatch = [ceil(((normal.inv_cdf(1 - tail) + power_z) / 0.2) ** 2) for tail in (.025, .0125)]
    assert dispatch == [197, 238]
    days = [ceil(dispatch[1] * (1 + 249 * rho) / 250) for rho in (.05, .20)]
    assert days == [13, 49]

    for rho in (.05, .10, .30):
        n_year = 4 * 85 / (1 + 84 * rho)
        print(f"USGS: rho={rho:.2f}, effective/year={n_year:.2f}, fixed/325/341 years="
              f"{n_fixed / n_year:.2f}/{325 / n_year:.2f}/{341 / n_year:.2f}")
    for awards_per_month in (25, 50):
        n_year = 12 * awards_per_month / (1 + (awards_per_month - 1) * .05)
        print(f"DOT at rho .05, {awards_per_month}/mo: effective/year={n_year:.2f}, "
              f"18-month effective={1.5 * n_year:.2f}, months to 341={12 * 341 / n_year:.2f}")
    print("Dispatch: request-one one-sided/two-sided effective loads 197/238; 13/49 full days use 238.")


if __name__ == "__main__":
    check_reducer()
    check_commitment_and_allocation()
    check_witness_and_import()
    check_power()
