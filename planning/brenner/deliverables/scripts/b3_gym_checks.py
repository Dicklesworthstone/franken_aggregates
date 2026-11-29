#!/usr/bin/env python3
"""Bounded B3 counterexamples and power arithmetic. All policy examples are synthetic."""

import math
from fractions import Fraction
from statistics import NormalDist


NORMAL = NormalDist()


def effective_count(cluster_size, intraclass_correlation):
    return cluster_size / (1 + (cluster_size - 1) * intraclass_correlation)


def required_count(effect_sd, alpha, power=0.8, *, two_sided=False):
    tail = alpha / 2 if two_sided else alpha
    return math.ceil(((NORMAL.inv_cdf(1 - tail) + NORMAL.inv_cdf(power)) / effect_sd) ** 2)


def total_truck_wait(order):
    ready_at_min = {"A": 20, "B": 0}
    available_at_min = 0
    wait_min = 0
    for truck in order:
        start_min = max(ready_at_min[truck], available_at_min)
        wait_min += start_min  # Both trucks arrived at minute zero.
        available_at_min = start_min + 5
    return wait_min


def counterexamples():
    coarse_tick_score = sum([100])
    fine_tick_score = sum([100, 100])
    assert (coarse_tick_score, fine_tick_score) == (100, 200)
    print(f"step USD cumulative-sample sum={coarse_tick_score},{fine_tick_score}; cash flow=100,100")

    fifo_min = total_truck_wait(("A", "B"))
    ready_first_min = total_truck_wait(("B", "A"))
    assert (fifo_min, ready_first_min) == (45, 20)
    print(f"no evidence bought: truck-minutes FIFO={fifo_min}, ready_first={ready_first_min}")

    observed_pair_usd = [1, -100]
    print(f"fixed denominator USD={sum(observed_pair_usd) / 2}; drop loss USD={observed_pair_usd[0]}")

    print("high-grade fixture (thousand USD): cash 12 vs 9; with reserve mark 16 vs 17; mark flip at 0.75x")
    assert 12 + 4 < 9 + 8 and 12 + 4 * 0.75 == 9 + 8 * 0.75

    hold_usd = 4000
    raise_usd = (4200, 2800)
    accuracy = Fraction(95, 100)
    estimate_good_usd = accuracy * raise_usd[0] + (1 - accuracy) * raise_usd[1]
    estimate_bad_usd = (1 - accuracy) * raise_usd[0] + accuracy * raise_usd[1]
    with_signal_usd = (max(hold_usd, estimate_good_usd) + max(hold_usd, estimate_bad_usd)) / 2
    assert with_signal_usd == 4065
    print(f"witness quote deltas USD=+200,-1200; EVSI USD={with_signal_usd - hold_usd}; net at $50=+15; net at $150=-85")


def power_checks():
    effect_usd_per_st = 120 * (2 / 60) / 25
    alpha = 0.05
    for sd_usd_per_st in (0.80, 1.20):
        for request_index in (1, 10):
            request_alpha = alpha / (request_index * (request_index + 1))
            loads = required_count(effect_usd_per_st / sd_usd_per_st, request_alpha, two_sided=True)
            days = [loads / effective_count(250, rho) for rho in (0.05, 0.20)]
            print(f"dispatch SD={sd_usd_per_st:.2f} USD/st request={request_index} loads={loads} days={days[0]:.2f},{days[1]:.2f}")

    fixed_n = required_count(0.20, alpha)
    assert fixed_n == 155
    print(f"forecast n_fixed={fixed_n}; n_anytime_sensitivity=325")
    for label, m, cadence, rhos in (
        ("issuer", 10, 4, (0.30, 0.50, 0.80)),
        ("USGS nominal", 100, 4, (0.05, 0.10, 0.30)),
        ("USGS Q2 numeric cells", 85, 4, (0.05, 0.10, 0.30)),
        ("PPI", 1, 12, (0.0,)),
        ("state annual illustrative", 3, 1, (0.50,)),
    ):
        for rho in rhos:
            n_per_year = cadence * effective_count(m, rho)
            print(f"{label} rho={rho:.2f} n_eff/year={n_per_year:.2f} years fixed={fixed_n / n_per_year:.2f} anytime={325 / n_per_year:.2f}")

    for count in (1, 5, 17):
        per_test_power = 1 - 0.20 / count
        n = required_count(0.30, 0.025, per_test_power, two_sided=True)
        print(f"joint target 0.80, tests={count}, per-test target={per_test_power:.4f}, n/pair contrast={n}")

    for attempts in (20, 59):
        print(f"0/{attempts} escapes: one-sided 95% upper bound={1 - 0.05 ** (1 / attempts):.4f}")


if __name__ == "__main__":
    counterexamples()
    power_checks()
