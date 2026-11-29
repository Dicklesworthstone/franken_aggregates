"""Synthetic B7 design refuters. Stdlib only. Run with python3 -I."""

from dataclasses import dataclass, replace
from hashlib import sha256
from itertools import permutations
import json
from math import comb, floor


def digest(value):
    return sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def refute_local_caps():
    # Dictionary describes a whole plant and two individually in-scope desks.
    cap = (100, 80, 12)  # short tons, slot-minutes, cubic metres of pond headroom
    debit = (60, 45, 8)
    assert all(d <= c for d, c in zip(debit, cap))
    total = tuple(2 * d for d in debit)
    assert all(t > c for t, c in zip(total, cap))
    print(f"A shared resource total={total}, cap={cap}; unit vector=(st,slot-min,m3)")


def refute_manual_queue():
    daily = 1_200_000 / 250 / 24  # st/yr / days/yr / st/load
    reviewer_minutes = 12 * 60 * 70 // 100
    service_minutes = 3
    assert daily == 200
    assert floor(reviewer_minutes / service_minutes) == 168
    # Busy block with no breaks: 24 requests at 1.25-min arrival intervals.
    delays = [(i + 1) * service_minutes - i * 1.25 for i in range(24)]
    within_deadline = sum(delay <= 5 for delay in delays)
    assert within_deadline == 2
    print(
        f"B {daily:.0f} reviews/day need {daily * service_minutes:.0f} min/day "
        f"vs {reviewer_minutes:.0f} min/day; break-even "
        f"{reviewer_minutes / daily:.2f} min/review; 5-min deadline {within_deadline}/24"
    )


def refute_fixed_partition():
    demands = ((80, 20), (20, 80), (60, 40), (40, 60))  # short tons per scenario
    fixed = sum(sum(min(50, d) for d in pair) for pair in demands)
    pooled = sum(min(100, sum(pair)) for pair in demands)
    assert (fixed, pooled) == (320, 400)
    # Different stresses, 80 st each requested, price denotes contribution.
    fifo = 80 * 1 + 20 * 4
    ranked = 20 * 1 + 80 * 4
    assert (fifo, ranked) == (160, 340)
    print(f"C fixed={fixed} st, pooled={pooled} st; FIFO=${fifo}, rank-aware=${ranked}")


@dataclass(frozen=True)
class Intent:
    occurrence: str
    debit: tuple
    epoch: int = 0
    version: int = 0
    world: str = "sim"


@dataclass(frozen=True)
class State:
    free: tuple = (100, 80, 12)
    epoch: int = 0
    version: int = 0
    hold: bool = False
    unrelated_version: int = 0
    # Each stored receipt binds the intent, journal index, and committed remainder.
    receipts: tuple = ()


def admit(state, intent, *, commit=True):
    if intent.world != "sim":
        return state, "world"
    for original, _, _ in state.receipts:
        if original.occurrence == intent.occurrence:
            return state, "recorded" if original == intent else "conflict"
    if state.epoch != intent.epoch or state.hold:
        return state, "regime"
    if state.version != intent.version:
        return state, "stale"
    if len(intent.debit) != len(state.free) or any(d < 0 for d in intent.debit):
        return state, "bad vector"
    remainder = tuple(f - d for f, d in zip(state.free, intent.debit))
    if min(remainder) < 0:
        return state, "capacity"
    if not commit:
        return state, "rollback"
    receipt = (intent, len(state.receipts) + 1, remainder)
    return replace(state, free=remainder, version=state.version + 1, receipts=state.receipts + (receipt,)), "committed"


def refute_transition_admission():
    a = Intent("A", (60, 45, 8))
    b = Intent("B", (60, 45, 8))
    accepts = {"0": 0, "1": 0}
    for order in permutations(("A", "B", "retry-A", "rule", "unrelated")):
        state = State()
        for event in order:
            if event == "rule":
                state = replace(state, epoch=1, hold=True)
            elif event == "unrelated":
                state = replace(state, unrelated_version=1)
            else:
                prev = state
                state, result = admit(state, b if event == "B" else a)
                assert min(state.free) >= 0
                if prev.hold:
                    assert state == prev
                if result != "committed":
                    assert state == prev
            assert len(state.receipts) <= 1
        accepts[str(len(state.receipts))] += 1
    assert accepts == {"0": 30, "1": 90}
    initial = State()
    committed, result = admit(initial, a)
    assert result == "committed"
    controls = [
        (*admit(committed, a), committed, "recorded"),
        (*admit(committed, replace(a, debit=(59, 45, 8))), committed, "conflict"),
        (*admit(committed, replace(b, version=1)), committed, "capacity"),
        (*admit(initial, replace(a, world="shadow")), initial, "world"),
        (*admit(initial, replace(a, debit=(-1, 0, 0))), initial, "bad vector"),
        (*admit(initial, a, commit=False), initial, "rollback"),
    ]
    for actual_state, actual, expected_state, expected in controls:
        assert (actual_state, actual) == (expected_state, expected)
    scoped = replace(initial, unrelated_version=1)
    assert admit(scoped, a)[1] == "committed"
    feasible, result = admit(committed, Intent("C", (40, 35, 4), version=1))
    assert result == "committed" and feasible.free == (0, 0, 0)
    print(f"D {sum(accepts.values())} orders, counts by total commitments={accepts}; "
          "6 negative/retry and 2 positive controls passed")


def hash_chain(events):
    head = "0" * 64
    records = []
    for event in events:
        head = digest([head, event])
        records.append((event, head))
    return records


def verify(records, witnessed_terminal=None):
    recomputed = hash_chain(event for event, _ in records)
    if records != recomputed:
        return False
    head = records[-1][1] if records else "0" * 64
    return witnessed_terminal is None or (len(records), head) == witnessed_terminal


def refute_self_witness():
    full = hash_chain(["reserved", "fulfilled", "permit_hold"])
    short = full[:-1]
    independent_terminal = (len(full), full[-1][1])
    assert verify(short) and not verify(short, independent_terminal)
    assert not verify([], independent_terminal)
    assert verify(full, independent_terminal)
    cutoff = 100
    claimed, witnessed = 99, 101  # fixture minute ticks on a common origin
    assert claimed < cutoff and not witnessed < cutoff
    print("E reporter-selected valid prefix hides 1/3 events; independent terminal rejects it; "
          "self-time 99 < cut 100 but independent upper time 101 fails")


def gate_arithmetic():
    zero_upper = 1 - 0.05 ** (1 / 1000)
    p85 = sum(comb(20, k) * 0.85**k * 0.15**(20 - k) for k in range(18, 21))
    p95 = sum(comb(20, k) * 0.95**k * 0.05**(20 - k) for k in range(18, 21))
    print(f"Gate arithmetic: zero/1000 iid one-sided 95% upper={zero_upper:.6%}; "
          f"P[>=18/20|p=.85]={p85:.4%}, P[>=18/20|p=.95]={p95:.4%}")


if __name__ == "__main__":
    refute_local_caps()
    refute_manual_queue()
    refute_fixed_partition()
    refute_transition_admission()
    refute_self_witness()
    gate_arithmetic()
