#!/usr/bin/env python3
"""The two forecast models of the Day-1 tape (BD-048, plan §11.4), in exact fractions and without randomness.

Run in isolated mode: `python3 -I tools/forecast/day1_models.py INPUTS DISTRIBUTION BASELINE`, or with `--check`.
INPUTS is the as-of input stream that a commitment pins, so the same file always gives the same two streams.
Both outputs are discrete distributions in the exact form that `crps_discrete_exact_scaled` reads.

`season_path`, for a monthly index. Baseline: the latest print times the change that the index made over the same
months a year before. Forecast: the baseline times each relative miss that the same rule would have made, over the
same number of months, at every earlier month of the inputs. All misses are equally likely.

`seasonal_growth`, for a quarterly quantity. Baseline: the same quarter a year before. Forecast: the baseline grown by
`keep` times one of the published year-on-year changes, weighted by quantity. `keep` is a judgement, not an estimate.
Values are rounded like the publisher's.

Neither model has shown any skill over its baseline. They are monitors of published figures (ADJ-P-6).
"""
from fractions import Fraction
import json
import sys


def months(period):
    year, month = period.split("-")
    if len(year) != 4 or len(month) != 2 or not 1 <= int(month) <= 12:
        raise ValueError(f"not a month: {period}")
    return int(year) * 12 + int(month) - 1


def half_up(value):
    """The nearest integer of a positive fraction; a half goes up."""
    return (2 * value.numerator + value.denominator) // (2 * value.denominator)


def significant(value, digits):
    """Round a positive fraction to `digits` significant digits, at least to an integer."""
    step = max(1, 10 ** (len(str(half_up(value))) - digits))
    return half_up(value / step) * step


def stream(atoms):
    """One stream from (value, weight) pairs. Equal values are joined and the weights add up to exactly one."""
    joined = {}
    for value, weight in atoms:
        if value <= 0 or weight <= 0:
            raise ValueError("a value or a weight is not positive")
        joined[value] = joined.get(value, Fraction(0)) + weight
    if sum(joined.values()) != 1:
        raise ValueError("the weights do not add up to one")
    rows = [
        {"value_scaled": str(value), "weight": {"den": str(weight.denominator), "num": str(weight.numerator)}}
        for value, weight in sorted(joined.items())
    ]
    return json.dumps({"atoms": rows}, separators=(",", ":"), sort_keys=True).encode("ascii")


def season_path(inputs):
    prints = {}
    for period, value in inputs["prints"]:
        if months(period) in prints or int(value) <= 0:
            raise ValueError(f"the print of {period} is repeated or not positive")
        prints[months(period)] = int(value)
    last = max(prints)
    ahead = months(inputs["period"]) - last
    if not 0 < ahead <= 12:
        raise ValueError("the target month is not one of the twelve after the latest print")

    def path(month):
        start, end = prints.get(month - 12), prints.get(month - 12 + ahead)
        return Fraction(prints[month] * end, start) if start and end else None

    baseline = path(last)
    misses = [prints[month + ahead] / path(month) for month in prints if month + ahead in prints and path(month)]
    if baseline is None or not misses:
        raise ValueError("the inputs do not hold the same months of an earlier year, or no earlier miss")
    forecast = [(half_up(baseline * miss), Fraction(1, len(misses))) for miss in misses]
    return stream(forecast), stream([(half_up(baseline), Fraction(1))])


def seasonal_growth(inputs):
    base, digits = int(inputs["same_quarter_last_year"]), int(inputs["significant_digits"])
    keep = Fraction(int(inputs["keep"]["num"]), int(inputs["keep"]["den"]))
    if base <= 0 or digits <= 0 or not 0 < keep <= 1:
        raise ValueError("the base, the digits or the kept part is out of range")
    changes = [(Fraction(row["percent"]) / 100, int(row["weight"])) for row in inputs["changes"]]
    if not changes or min(weight for _, weight in changes) <= 0:
        raise ValueError("a change has no positive weight")
    total = sum(weight for _, weight in changes)
    forecast = [
        (significant(base * (1 + keep * change), digits), Fraction(weight, total)) for change, weight in changes
    ]
    return stream(forecast), stream([(base, Fraction(1))])


MODELS = {"season_path": season_path, "seasonal_growth": seasonal_growth}


def run(inputs):
    return MODELS[inputs["model"]](inputs)


def refused(inputs):
    try:
        run(inputs)
    except (ValueError, KeyError):
        return True
    return False


def check():
    """Known answers worked out by hand."""
    def atoms(*rows):
        pairs = [f'{{"value_scaled":"{v}","weight":{{"den":"{d}","num":"{n}"}}}}' for v, n, d in rows]
        return ('{"atoms":[' + ",".join(pairs) + "]}").encode("ascii")

    # Two months ahead, a year before: 110000 -> 115566, so from 120000 the baseline is 126072.
    # Miss 1, from 2025-11: 110000 * 102000 / 100000 = 112200, printed 115566, so 1.03 and 129854.16.
    # Miss 2, from 2025-01: 102000 * 102000 / 100000 = 104040, printed 93636, so 0.9 and 113464.8.
    prints = [["2024-01", "100000"], ["2024-03", "102000"], ["2024-11", "100000"], ["2025-01", "102000"],
              ["2025-03", "93636"], ["2025-11", "110000"], ["2026-01", "115566"], ["2026-11", "120000"]]
    price = {"model": "season_path", "period": "2027-01", "prints": prints}
    assert run(price) == (atoms((113465, 1, 2), (129854, 1, 2)), atoms((126072, 1, 1)))
    assert run(dict(price, prints=prints[::-1])) == run(price)
    # Without 2024-03 the second miss is unknown and leaves the forecast.
    assert run(dict(price, prints=prints[:1] + prints[2:])) == (atoms((129854, 1, 1)), atoms((126072, 1, 1)))
    assert refused(dict(price, prints=prints[5:]))
    assert refused(dict(price, prints=prints[:6] + prints[7:]))
    assert refused(dict(price, period="2026-11"))
    assert refused(dict(price, period="2027-02"))
    assert refused(dict(price, period="2027-12"))
    assert refused(dict(price, prints=prints + [["2026-11", "120000"]]))
    assert refused(dict(price, prints=prints[:-1] + [["2026-11", "0"]]))

    # +5 % and -10 % on 1000: 1050 and 900. Half of each: 1025 and 950; three digits make 1025 a 1030.
    changes = [{"percent": "5.0", "weight": "1"}, {"percent": "-10.0", "weight": "3"}]
    growth = {"model": "seasonal_growth", "same_quarter_last_year": "1000", "significant_digits": "3",
              "keep": {"num": "1", "den": "1"}, "changes": changes}
    assert run(growth) == (atoms((900, 3, 4), (1050, 1, 4)), atoms((1000, 1, 1)))
    half = dict(growth, keep={"num": "1", "den": "2"})
    assert run(half) == (atoms((950, 3, 4), (1030, 1, 4)), atoms((1000, 1, 1)))
    # Two changes that round to one value are one atom.
    close = [{"percent": "0.1", "weight": "1"}, {"percent": "0.2", "weight": "1"}]
    assert run(dict(growth, changes=close))[0] == atoms((1000, 1, 1))
    assert refused(dict(growth, keep={"num": "2", "den": "1"}))
    assert refused(dict(growth, changes=[]))
    assert refused(dict(growth, changes=[{"percent": "-100.0", "weight": "1"}]))
    assert refused(dict(growth, model="something_else"))
    print("day1_models: known answers match")


def main(argv):
    if argv == ["--check"]:
        check()
        return 0
    if len(argv) != 3:
        print("usage: day1_models.py INPUTS DISTRIBUTION BASELINE | --check", file=sys.stderr)
        return 2
    with open(argv[0], encoding="utf-8") as handle:
        distribution, baseline = run(json.load(handle))
    for path, body in zip(argv[1:], (distribution, baseline)):
        with open(path, "xb") as handle:
            handle.write(body)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
