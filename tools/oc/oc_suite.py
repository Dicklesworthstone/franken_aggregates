#!/usr/bin/env python3
"""Operating-characteristic calculations for FrankenAggregates (BD-014, §40.7 & §41.3).

Run strictly in isolated mode: `python3 -I tools/oc/oc_suite.py [--check | --json | --zero-failure N | --alpha-sum K]`
Zero third-party dependencies. Reproduces every known-answer row of §40.7 & §41.3
using exact rational arithmetic (`fractions.Fraction`) where applicable and `math.comb`.
"""
import argparse
from fractions import Fraction
import json
import math
import sys


def zero_failure_bound(n: int) -> float:
    """Upper 95% confidence bound on defect rate after 0 failures in n trials: 1 - 0.05^(1/n)."""
    if n < 1:
        raise ValueError("n must be >= 1")
    return 1.0 - (0.05 ** (1.0 / n))


def binom_cdf(k: int, n: int, p: float) -> float:
    """Exact binomial CDF P(X <= k | n, p) summed in increasing order."""
    if k < 0:
        return 0.0
    if k >= n:
        return 1.0
    q = 1.0 - p
    total = 0.0
    for j in range(0, k + 1):
        total += math.comb(n, j) * (p ** j) * (q ** (n - j))
    return total


def alpha_i_exact(i: int) -> Fraction:
    """Request alpha_i = 0.05 / [i * (i + 1)] = 1 / [20 * i * (i + 1)] in exact rational arithmetic."""
    if i < 1:
        raise ValueError("i must be >= 1")
    return Fraction(1, 20 * i * (i + 1))


def alpha_cumulative_exact(k: int) -> Fraction:
    """Exact sum_{j=1..k} alpha_j = 0.05 * k / (k + 1) verified by telescoping summation."""
    if k < 1:
        raise ValueError("k must be >= 1")
    total = Fraction(0, 1)
    for j in range(1, k + 1):
        total += alpha_i_exact(j)
    return total


def compute_all_known_answers() -> dict:
    # 1. Zero-failure PX battery: 1 - 0.05^(1/n) (in %)
    zf_ns = [20, 59, 72, 100, 299]
    zf_pct = {str(n): round(zero_failure_bound(n) * 100.0, 2) for n in zf_ns}

    # 2. Plant promotion per archetype: P(X <= 1 | n = 100, p)
    plant_ps = [0.005, 0.01, 0.02, 0.05]
    plant_single = {str(p): round(binom_cdf(1, 100, p), 3) for p in plant_ps}

    # 3. Same, two independent archetype panels: product of the two
    plant_two = {}
    for p in plant_ps:
        val = binom_cdf(1, 100, p) ** 2
        plant_two[str(p)] = round(val, 4 if p == 0.05 else 3)

    # 4. Rejected 0/72 x 2: (1 - p)^144
    rej_0_72_x2 = {
        "0.005": round((1.0 - 0.005) ** 144, 3),
        "0.01": round((1.0 - 0.01) ** 144, 3),
    }

    # 5. Request alpha sequence: alpha_i = 0.05 / [i(i+1)]
    alpha_seq = {
        "1": round(float(alpha_i_exact(1)), 3),
        "2": round(float(alpha_i_exact(2)), 5),
        "3": round(float(alpha_i_exact(3)), 5),
        "4": round(float(alpha_i_exact(4)), 4),
        "10": round(float(alpha_i_exact(10)), 6),
        "sum_10_exact": str(alpha_cumulative_exact(10)),
        "sum_100_exact": str(alpha_cumulative_exact(100)),
    }

    # 6. DOT contract lane: 24 * m / (1 + (m - 1) * 0.05)
    dot_lane = {
        "m_47_effective_items": round(24.0 * 47.0 / (1.0 + 46.0 * 0.05), 1),
        "m_46_effective_items": round(24.0 * 46.0 / (1.0 + 45.0 * 0.05), 1),
    }

    # 7. Lifetime alpha key (PX-AGG-22): 1 - 0.975^100 vs 0.05 * 100/101
    lifetime_alpha = {
        "naive_100": round(1.0 - (0.975 ** 100), 5),
        "spent_100": round(float(alpha_cumulative_exact(100)), 6),
    }

    # 8. Joint coverage of marginal intervals (KA-AGG-31): 0.95^100
    joint_coverage = round(0.95 ** 100, 7)

    # 9. Rare-regime null mixture (KA-AGG-34): 0.98 * 0.01 + 0.02 * 0.90; P(X <= 80 | 2000, 0.0278)
    pooled_p = 0.98 * 0.01 + 0.02 * 0.90
    rare_regime = {
        "pooled_p": round(pooled_p, 4),
        "p_pass_x_le_80_n_2000": round(binom_cdf(80, 2000, pooled_p), 6),
    }

    # 10. Ever-alarm over repeated looks: 1 - 0.97^100
    ever_alarm = round(1.0 - (0.97 ** 100), 5)

    # 11. FA-1 dispatch pilot: n_eff * [1 + 249 * ICC] / 250
    def pilot_days(n_eff: int, icc: float) -> float:
        return n_eff * (1.0 + 249.0 * icc) / 250.0

    fa1_pilot = {
        "two_sided_238_icc_005_days": round(pilot_days(238, 0.05), 2),
        "two_sided_238_icc_020_days": round(pilot_days(238, 0.20), 2),
        "two_sided_238_icc_005_whole": math.ceil(pilot_days(238, 0.05)),
        "two_sided_238_icc_020_whole": math.ceil(pilot_days(238, 0.20)),
        "one_sided_197_icc_005_days": round(pilot_days(197, 0.05), 2),
        "one_sided_197_icc_020_days": round(pilot_days(197, 0.20), 2),
        "one_sided_197_icc_005_whole": math.ceil(pilot_days(197, 0.05)),
        "one_sided_197_icc_020_whole": math.ceil(pilot_days(197, 0.20)),
    }

    # 12. KAT-AGG-16 minimal feed sizing: 65 + 73 * r vs 8192 B
    kat16 = {
        "r_111_bytes": 65 + 73 * 111,
        "r_112_bytes": 65 + 73 * 112,
        "limit_bytes": 8192,
    }

    return {
        "schema": "fquarry.oc_suite.v1",
        "zero_failure_px_pct": zf_pct,
        "plant_promotion_single": plant_single,
        "plant_promotion_two_panels": plant_two,
        "rejected_0_of_72_x_2": rej_0_72_x2,
        "request_alpha_sequence": alpha_seq,
        "dot_contract_lane": dot_lane,
        "lifetime_alpha_px22": lifetime_alpha,
        "joint_coverage_ka31": joint_coverage,
        "rare_regime_ka34": rare_regime,
        "ever_alarm_repeated_looks": ever_alarm,
        "fa1_dispatch_pilot": fa1_pilot,
        "kat_agg_16_feed_sizing": kat16,
    }


EXPECTED_KNOWN_ANSWERS = {
    "zero_failure_px_pct": {"20": 13.91, "59": 4.95, "72": 4.08, "100": 2.95, "299": 1.00},
    "plant_promotion_single": {"0.005": 0.910, "0.01": 0.736, "0.02": 0.403, "0.05": 0.037},
    "plant_promotion_two_panels": {"0.005": 0.828, "0.01": 0.541, "0.02": 0.163, "0.05": 0.0014},
    "rejected_0_of_72_x_2": {"0.005": 0.486, "0.01": 0.235},
    "request_alpha_sequence": {
        "1": 0.025,
        "2": 0.00833,
        "3": 0.00417,
        "4": 0.0025,
        "10": 0.000455,
        "sum_10_exact": "1/22",
        "sum_100_exact": "5/101",
    },
    "dot_contract_lane": {"m_47_effective_items": 341.8, "m_46_effective_items": 339.7},
    "lifetime_alpha_px22": {"naive_100": 0.92048, "spent_100": 0.049505},
    "joint_coverage_ka31": 0.0059205,
    "rare_regime_ka34": {"pooled_p": 0.0278, "p_pass_x_le_80_n_2000": 0.999309},
    "ever_alarm_repeated_looks": 0.95245,
    "fa1_dispatch_pilot": {
        "two_sided_238_icc_005_days": 12.80,
        "two_sided_238_icc_020_days": 48.36,
        "two_sided_238_icc_005_whole": 13,
        "two_sided_238_icc_020_whole": 49,
        "one_sided_197_icc_005_days": 10.60,
        "one_sided_197_icc_020_days": 40.03,
        "one_sided_197_icc_005_whole": 11,
        "one_sided_197_icc_020_whole": 41,
    },
    "kat_agg_16_feed_sizing": {"r_111_bytes": 8168, "r_112_bytes": 8241, "limit_bytes": 8192},
}


def verify_properties(max_n: int = 1000) -> list[str]:
    failures = []
    # Property (c): zero_failure_bound(n) strictly decreasing in n for 1..=max_n
    prev = None
    for n in range(1, max_n + 1):
        val = zero_failure_bound(n)
        if prev is not None and not (val < prev):
            failures.append(f"zero_failure_bound not strictly decreasing at n={n}: {val} >= {prev}")
            break
        prev = val
    # Property (d): exact rational sum_{j=1..i} alpha_j == 0.05 * i / (i+1) for i in 1..=max_n
    running = Fraction(0, 1)
    for i in range(1, max_n + 1):
        running += alpha_i_exact(i)
        closed_form = Fraction(1, 20) * Fraction(i, i + 1)
        if running != closed_form:
            failures.append(f"alpha rational sum mismatch at i={i}: {running} != {closed_form}")
            break
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description="BD-014 operating-characteristic suite")
    parser.add_argument("--check", action="store_true", help="Verify all 12 known-answer rows and properties")
    parser.add_argument("--zero-failure", type=int, default=None, help="Emit 1 - 0.05^(1/n) for N")
    parser.add_argument("--alpha-sum", type=int, default=None, help="Emit exact rational sum through K")
    args = parser.parse_args()

    if args.zero_failure is not None:
        val = zero_failure_bound(args.zero_failure)
        print(json.dumps({"n": args.zero_failure, "bound": val}, sort_keys=True))
        return 0

    if args.alpha_sum is not None:
        s = alpha_cumulative_exact(args.alpha_sum)
        closed = Fraction(1, 20) * Fraction(args.alpha_sum, args.alpha_sum + 1)
        print(
            json.dumps(
                {
                    "k": args.alpha_sum,
                    "sum_num": s.numerator,
                    "sum_den": s.denominator,
                    "closed_num": closed.numerator,
                    "closed_den": closed.denominator,
                    "exact_match": s == closed,
                },
                sort_keys=True,
            )
        )
        return 0 if s == closed else 8

    computed = compute_all_known_answers()
    mismatches = []
    for key, expected in EXPECTED_KNOWN_ANSWERS.items():
        if computed.get(key) != expected:
            mismatches.append({"key": key, "expected": expected, "computed": computed.get(key)})

    if args.check:
        prop_failures = verify_properties(1000)
        out = {
            "computed": computed,
            "mismatches": mismatches,
            "property_failures": prop_failures,
            "passed": (len(mismatches) == 0 and len(prop_failures) == 0),
        }
        print(json.dumps(out, sort_keys=True))
        return 0 if out["passed"] else 8

    print(json.dumps(computed, sort_keys=True))
    return 0 if len(mismatches) == 0 else 8


if __name__ == "__main__":
    sys.exit(main())
