"""Exact, synthetic B2 exclusion fixtures. Run with Python 3 standard library."""

from fractions import Fraction as Q
from itertools import combinations
from math import comb, erfc, sqrt
from statistics import NormalDist


def point_from_lines(first, second):
    a, b, c = first
    d, e, f = second
    determinant = a * e - b * d
    if determinant:
        return (Q(c * e - b * f) / determinant, Q(a * f - c * d) / determinant)
    return None


def maximize_at_vertices(limits, breakpoints, value):
    lines = [*limits, *breakpoints, (1, 0, 0), (0, 1, 0)]
    points = {
        point
        for first, second in combinations(lines, 2)
        if (point := point_from_lines(first, second)) is not None
    }
    feasible = (
        (value(x, y), x, y)
        for x, y in points
        if x >= 0 and y >= 0
        and all(a * x + b * y <= cap for a, b, cap in limits)
    )
    return max(feasible)


def known_answer():
    rates = ((200, 100, 75, 100), (Q("117.6"), Q("92.4"), 126, 63))
    contributions = (12, 8, 10, 4)
    overflow = (Q(".5"), Q(".5"), 2, 1)
    cash_per_hour = (2850, Q("2402.4"))
    requested = {
        "A": (300_000, 250_000, 150_000, 300_000),
        "B": (300_000, 250_000, 300_000, 300_000),
        "C": (2_000_000,) * 4,
    }

    def solve(hours, caps):
        limits = [(1, 1, hours)]
        demand_caps = [(r1, r2, cap) for r1, r2, cap in zip(*rates, caps)]

        def value(x, y):
            amounts = [r1 * x + r2 * y for r1, r2 in zip(*rates)]
            return sum(
                price * min(mass, cap) - disposal * max(mass - cap, 0)
                for price, disposal, mass, cap in zip(contributions, overflow, amounts, caps)
            ) - 3 * (500 * x + 420 * y)

        return maximize_at_vertices(limits, demand_caps, value)

    for case, caps in requested.items():
        optimum, first, second = solve(2000, caps)
        hour_dual = solve(2001, caps)[0] - optimum
        premium_dual = solve(2000, (caps[0] + 1, *caps[1:]))[0] - optimum
        sand_dual = solve(2000, (caps[0], caps[1], caps[2] + 1, caps[3]))[0] - optimum
        scarcity = (premium_dual, Q(0), sand_dual, Q(0))
        assert optimum == hour_dual * 2000 + sum(k * cap for k, cap in zip(scarcity, caps))
        for cost, rate in zip(cash_per_hour, rates):
            assert hour_dual + sum(k * r for k, r in zip(scarcity, rate)) >= cost
        assert all(0 <= k <= p + d for k, p, d in zip(scarcity, contributions, overflow))
        for index, movement in ((0, hour_dual), (1, premium_dual), (2, sand_dual)):
            lower_caps = list(caps)
            if index:
                lower_caps[0 if index == 1 else 2] -= 1
            assert optimum - solve(1999 if not index else 2000, lower_caps)[0] == movement
        print(
            f"R2 {case}: h=({float(first):.4f}, {float(second):.4f}), "
            f"objective_usd={float(optimum):.2f}, hour_dual={float(hour_dual):.6f}, "
            f"premium_cap_dual={float(premium_dual):.6f}, sand_cap_dual={float(sand_dual):.6f}; "
            "exact primal=dual, +/-1 sensitivities"
        )


def wash_day():
    for label, headroom in (("normal", 115), ("post-rain", 85)):
        limits = [(1, 1, 8), (45, 70, 400), (15, 10, headroom)]
        value, x, y = maximize_at_vertices(limits, [], lambda x, y: 572 * x + 652 * y)
        assert (value, x, y) == ((4704, Q("6.4"), Q("1.6")) if label == "normal"
                                 else (Q("4222.5"), Q("3.25"), Q("3.625")))
        print(
            f"FA3 {label}: h=({float(x):.4f}, {float(y):.4f}), feed_st={float(100*(x+y)):.2f}, "
            f"sand_st={float(48*x+58*y):.2f}, stone_st={float(37*x+32*y):.2f}, "
            f"fines_st={float(15*x+10*y):.2f}, water_m3={float(45*x+70*y):.2f}, USD={float(value):.2f}"
        )


def reconciliation():
    variances = (1500**2, 92**2, 3000**2)
    observations = (100_000, 92_000, 6000)
    signs = (1, -1, -1)
    variance = sum(variances)
    closure = sum(x * a for x, a in zip(observations, signs))
    fit = tuple(x - Q(v * a * closure, variance) for x, v, a in zip(observations, variances, signs))
    assert sum(x * a for x, a in zip(fit, signs)) == 0
    for label, departure in (("R2", closure), ("injected", 12_000)):
        chi_square = Q(departure**2, variance)
        p_value = erfc(sqrt(float(chi_square) / 2))
        print(f"WLS {label}: residual_st={departure}, chi2={float(chi_square):.6f}, p={p_value:.6f}")
    print("WLS fitted_st=" + ",".join(f"{float(x):.4f}" for x in fit))
    # Tail + return is observed. The sign-opposed perturbation lives in its null space.
    hidden_circuits = ((20, 0), (5, 15))
    assert all(80 + stream + tail == 100 for stream, tail in hidden_circuits)
    # One recurring balance per month sees only b - d. The rows can differ in magnitude.
    bias_rows = [(1000 * month, -1000 * month) for month in range(1, 13)]
    assert all(point_from_lines((*a, 0), (*b, 0)) is None for a, b in combinations(bias_rows, 2))
    assert point_from_lines((*bias_rows[0], 0), (1, 0, 0)) == (0, 0)
    print("Observability: 2 hidden circuits with identical observed mass; 12 bias rows rank=1, reference check rank=2")


def exclusion():
    slate = {
        "dry": ((60, 30, 10), (50, 40, 10)),
        "wet": ((30, 60, 10), (45, 45, 10)),
    }

    def value(vector):
        premium, sand, loss = vector
        assert premium + sand + loss == 100
        return 12 * premium + 8 * sand

    dry, wet = (tuple(map(value, pair)) for pair in slate.values())
    assert dry == (960, 920) and wet == (840, 900)
    world_two = ((slate["dry"][0], (70, 20, 10)), ((55, 35, 10), slate["wet"][1]))
    assert (value(world_two[0][0]), value(world_two[1][1])) == (960, 900)
    assert value(world_two[0][1]) > dry[0] and value(world_two[1][0]) > wet[1]
    print("Fixed slate: dry=(960,920) USD/h; wet=(840,900) USD/h; logged cells identical in 2 worlds with opposite choices")

    def served(production, demand, capacity):
        inventory = shipped = overflow = 0
        for arrival, order in zip(production, demand):
            shipped_now = min(order, inventory + arrival)
            available = inventory + arrival - shipped_now
            shipped += shipped_now
            overflow += max(0, available - capacity)
            inventory = min(capacity, available)
        assert sum(production) == shipped + overflow + inventory
        return shipped, overflow, inventory

    early = served((80, 0), (80, 0), 60)
    late = served((0, 80), (80, 0), 60)
    assert (early, late) == ((80, 0, 0), (0, 20, 60))
    print(f"Timing: early={early}, late={late} dry st (shipped, overflow, ending inventory)")

    point = (40, 45, 15)
    equivalent_mass = (28, 57, 15)
    assert sum(point) == sum(equivalent_mass)
    assert point[0] >= 35 > equivalent_mass[0]
    print("Quality: 2 closed slates at 100 dry st disagree on a 35 dry st premium commitment")


def gate_arithmetic():
    for truth in (0.90, 0.80):
        probability = sum(
            comb(200, k) * truth**k * (1-truth)**(200-k)
            for k in range(170, 191)
        )
        print(f"Coverage gate: truth={truth:.2f}, independent n=200, pass_probability={probability:.6f}")

    miss_bound = 1 - .025**(1/72)
    print(f"Promotion gate: zero misses/72 per archetype, simultaneous upper bound={miss_bound:.6f}; "
          f"pass at 1% miss={.99**72:.6f}, pass at 5% miss={.95**72:.6f} per archetype")

    normal = NormalDist()
    closure_sd = sqrt(11_258_464)
    z = normal.inv_cdf(.995)
    mdb = closure_sd * (z + normal.inv_cdf(.80))
    power_2000 = normal.cdf(-z - 2000/closure_sd) + 1 - normal.cdf(z - 2000/closure_sd)
    print(f"WLS: alpha=.01 then 80% power at about {mdb:.1f} dry st; power at 2000 dry st={power_2000:.6f}")


if __name__ == "__main__":
    exclusion()
    reconciliation()
    known_answer()
    wash_day()
    gate_arithmetic()
