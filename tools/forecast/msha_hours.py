#!/usr/bin/env python3
"""The Day-1 forecast of crushed stone hours in MSHA's quarterly file (BD-048, plan §11.4), in exact fractions.

Run in isolated mode, the first form as the mirror account, which alone may read the captured bytes:
`python3 -I tools/forecast/msha_hours.py extract ROSTER CAS_DIR QUARTERLY_RECEIPT MINES_RECEIPT INPUTS`,
`python3 -I tools/forecast/msha_hours.py run INPUTS DISTRIBUTION BASELINE`, or `--check`.

`extract` adds up the hours of mine operators per quarter, over all subunits of the mines whose primary SIC code in
the Mines file begins with 1422, 1423 or 1429. A row without hours is counted as absent and never as zero. A last
quarter that fewer than nine tenths of the mines of the year before have reported is left out and named.

`run` is a rule for a quarterly total. Baseline: the same quarter a year before. Forecast: the baseline, grown by
`keep` times the growth on the year of the latest quarter, times each relative miss that this rule made over the same
number of quarters at every earlier quarter. All misses are equally likely. The rule tries every value of `keeps` at
all earlier quarters with at least `least_misses` misses known by then, and takes the one with the lowest mean CRPS.
That trial uses today's corrected totals, so it flatters the forecast. `run` prints its scores and the baseline's.
"""
from fractions import Fraction
import hashlib
import io
import json
import pathlib
import sys
import zipfile

OPPORTUNITY = "rl-agg-05.msha.hours.2027q1"
CRUSHED_STONE = ("1422", "1423", "1429")
# The data files and their definition files name some columns differently (R6a, E011).
YEAR, QUARTER = ("CALENDAR_YR", "CAL_YR"), ("CALENDAR_QTR", "CAL_QTR")


def quarters(period):
    year, quarter = period.split("-Q")
    if len(year) != 4 or quarter not in ("1", "2", "3", "4"):
        raise ValueError(f"not a quarter: {period}")
    return int(year) * 4 + int(quarter) - 1


def label(number):
    return f"{number // 4}-Q{number % 4 + 1}"


def table(archive):
    """The header and then every row of the one pipe-delimited file in a ZIP archive, without the outer quotes."""
    with zipfile.ZipFile(archive) as pack:
        (name,) = [item for item in pack.namelist() if not item.endswith("/")]
        with pack.open(name) as body:
            width = None
            for line in io.TextIOWrapper(body, encoding="latin-1", newline="\r\n"):
                cells = [cell.strip() for cell in line.removesuffix("\r\n").split("|")]
                cells = [cell[1:-1] if len(cell) > 1 and cell[0] == cell[-1] == '"' else cell for cell in cells]
                width = width or len(cells)
                if len(cells) != width:
                    raise ValueError(f"{name}: a row has {len(cells)} cells instead of {width}")
                yield cells


def column(header, *names):
    (found,) = [header.index(name) for name in names if name in header] or [None]
    if found is None:
        raise ValueError(f"no column {' or '.join(names)}")
    return found


def stone_mines(archive):
    rows = table(archive)
    header = next(rows)
    mine, sic = column(header, "MINE_ID"), column(header, "PRIMARY_SIC_CD")
    return {row[mine] for row in rows if row[sic].startswith(CRUSHED_STONE)}


def quarterly_hours(archive, mines):
    rows = table(archive)
    header = next(rows)
    mine, subunit = column(header, "MINE_ID"), column(header, "SUBUNIT_CD")
    year, quarter, hours = column(header, *YEAR), column(header, *QUARTER), column(header, "HOURS_WORKED")
    totals, reported, absent, seen = {}, {}, {}, set()
    for row in rows:
        if row[mine] not in mines:
            continue
        period = quarters(f"{row[year]}-Q{row[quarter]}")
        if (key := (row[mine], row[subunit], period)) in seen:
            raise ValueError(f"mine {row[mine]}, subunit {row[subunit]} is repeated in {label(period)}")
        seen.add(key)
        if row[hours] == "":
            absent[period] = absent.get(period, 0) + 1
            continue
        if not row[hours].isdigit():
            raise ValueError(f"mine {row[mine]} has {row[hours]!r} hours in {label(period)}")
        totals[period] = totals.get(period, 0) + int(row[hours])
        reported.setdefault(period, set()).add(row[mine])
    last = max(totals)
    if set(range(min(totals), last + 1)) != set(totals):
        raise ValueError("a quarter is missing")
    counts = {period: len(found) for period, found in reported.items()}
    incomplete = []
    if last - 4 in counts and 10 * counts[last] < 9 * counts[last - 4]:
        incomplete = [label(last)]
        del totals[last]
    return {
        "absent": {label(period): str(count) for period, count in sorted(absent.items())},
        "incomplete": incomplete,
        "mines": {label(period): str(count) for period, count in sorted(counts.items())},
        "prints": [[label(period), str(total)] for period, total in sorted(totals.items())],
    }


def half_up(value):
    """The nearest integer of a positive fraction; a half goes up."""
    return (2 * value.numerator + value.denominator) // (2 * value.denominator)


def crps(values, actual):
    """CRPS of equally likely values: the mean distance to the outcome less half the mean distance between two."""
    n = len(values)
    spread = sum((2 * i - n + 1) * value for i, value in enumerate(sorted(values)))
    return Fraction(sum(abs(value - actual) for value in values), n) - Fraction(spread, n * n)


def quarter_path(inputs):
    prints = {}
    for period, value in inputs["prints"]:
        if quarters(period) in prints or int(value) <= 0:
            raise ValueError(f"the total of {period} is repeated or not positive")
        prints[quarters(period)] = int(value)
    last, least = max(prints), int(inputs["least_misses"])
    keeps = [Fraction(keep) for keep in inputs["keeps"]]
    ahead = quarters(inputs["period"]) - last
    if not 0 < ahead <= 4 or least < 1 or not keeps or not all(0 <= keep <= 1 for keep in keeps):
        raise ValueError("the target, the kept parts or the least number of misses is out of range")

    def base(quarter):
        return prints.get(quarter + ahead - 4)

    def center(quarter, keep):
        return base(quarter) * (1 + keep * (Fraction(prints[quarter], prints[quarter - 4]) - 1))

    starts = [quarter for quarter in sorted(prints) if quarter - 4 in prints and base(quarter)]
    if last not in starts:
        raise ValueError("the inputs do not hold the same quarters of the year before")

    def forecast(quarter, keep):
        """The values of a forecast made at `quarter` from the misses that were known by then."""
        known = [start for start in starts if start + ahead <= quarter and start + ahead in prints]
        misses = [prints[start + ahead] / center(start, keep) for start in known]
        return [half_up(center(quarter, keep) * miss) for miss in misses]

    trials = [q for q in starts if q + ahead in prints and len(forecast(q, keeps[0])) >= least]
    if not trials:
        raise ValueError("too few earlier quarters")

    def mean(score):
        return sum(Fraction(score(q)) / base(q) for q in trials) / len(trials)

    scores = {keep: mean(lambda q, keep=keep: crps(forecast(q, keep), prints[q + ahead])) for keep in keeps}
    chosen = min(sorted(keeps), key=scores.get)
    report = {
        "baseline": mean(lambda q: abs(prints[q + ahead] - base(q))), "chosen": chosen, "scores": scores,
        "trials": len(trials),
    }
    return forecast(last, chosen), [base(last)], report


def stream(values):
    """One stream of equally likely values in the exact form that `crps_discrete_exact_scaled` reads."""
    if min(values) <= 0:
        raise ValueError("a value is not positive")
    weights = {value: Fraction(values.count(value), len(values)) for value in sorted(set(values))}
    rows = [
        {"value_scaled": str(value), "weight": {"den": str(weight.denominator), "num": str(weight.numerator)}}
        for value, weight in weights.items()
    ]
    return json.dumps({"atoms": rows}, separators=(",", ":"), sort_keys=True).encode("ascii")


def captured(cas, digest):
    """The path of the body and the receipt fields that a reader needs, all checked against their digests."""
    def checked(name):
        path = cas / name[:2] / name
        with open(path, "rb") as handle:
            if hashlib.file_digest(handle, "sha256").hexdigest() != name:
                raise ValueError(f"{name} does not match its digest")
        return path

    receipt = json.loads(checked(digest).read_bytes())
    live = receipt["outcome"]["Live"]
    return checked(live["content_sha256"]), {
        "content_sha256": live["content_sha256"], "receipt_sha256": digest, "retrieved_utc": live["retrieved_utc"],
        "source_id": receipt["source_id"], "url": live["retrieved_url"],
    }


def extract(roster, cas, quarterly, mines, out):
    (row,) = [row for row in json.loads(pathlib.Path(roster).read_bytes())["rows"]
              if row["opportunity"] == OPPORTUNITY]
    hours_file, source = captured(pathlib.Path(cas), quarterly)
    mines_file, mines_source = captured(pathlib.Path(cas), mines)
    if (source["source_id"], mines_source["source_id"]) != ("msha.prod_quarterly", "msha.mines"):
        raise ValueError("the receipts are not those of the quarterly file and the Mines file")
    chosen = stone_mines(mines_file)
    inputs = quarterly_hours(hours_file, chosen) | {
        "keeps": ["0", "1/4", "1/2", "3/4", "1"], "least_misses": "20", "listed_mines": str(len(chosen)),
        "mines_source": mines_source, "model": "quarter_path", "opportunity": OPPORTUNITY, "period": row["period"],
        "primary_sic": list(CRUSHED_STONE), "source": source, "unit": row["publisher_unit"],
    }
    with open(out, "x", encoding="ascii") as handle:
        json.dump(inputs, handle, separators=(",", ":"), sort_keys=True)


def run(inputs):
    if inputs["model"] != "quarter_path":
        raise ValueError(f"no model {inputs['model']}")
    forecast, baseline, report = quarter_path(inputs)
    return stream(forecast), stream(baseline), report


def refused(call, *args):
    try:
        call(*args)
    except (ValueError, KeyError):
        return True
    return False


def check():
    """Invented files and totals with answers worked out by hand."""
    def pack(*lines):
        body = io.BytesIO()
        with zipfile.ZipFile(body, "w") as archive:
            archive.writestr("file.txt", "".join(line + "\r\n" for line in lines).encode("latin-1"))
        return body

    listed = pack('MINE_ID|NAME|PRIMARY_SIC_CD', '"0100001"|"A "B" Quarry"|"142200"', '"0100002"|"Sand"|"144200"',
                  '"0100003"|"C"|"142901"', '"0100004"|"D"|""')
    assert stone_mines(listed) == {"0100001", "0100003"}
    head = "MINE_ID|SUBUNIT_CD|CALENDAR_YR|CAL_QTR|HOURS_WORKED"
    rows = ['"0100001"|"03"|2025|3|100', '"0100001"|"30"|2025|3|50', '"0100002"|"03"|2025|3|999',
            '"0100003"|"03"|2025|3|', '"0100001"|"03"|2025|4|7', '"0100003"|"03"|2025|4|0']
    assert quarterly_hours(pack(head, *rows), {"0100001", "0100003"}) == {
        "absent": {"2025-Q3": "1"}, "incomplete": [], "mines": {"2025-Q3": "1", "2025-Q4": "2"},
        "prints": [["2025-Q3", "150"], ["2025-Q4", "7"]]}
    assert refused(quarterly_hours, pack(head, *rows, rows[0]), {"0100001"})
    assert refused(quarterly_hours, pack(head, rows[0] + "|1"), {"0100001"})
    assert refused(quarterly_hours, pack(head, rows[0].replace("|100", "|-1")), {"0100001"})
    assert refused(quarterly_hours, pack(head, rows[0], rows[0].replace("|3|", "|1|")), {"0100001"})
    assert refused(quarterly_hours, pack(head.replace("CAL_QTR", "FISCAL_QTR"), *rows), {"0100001"})
    # Ten mines report every quarter of a year and then nine of them, which is enough, or eight, which is not.
    ten = {f"{mine:07}" for mine in range(10)}
    year = [f"{mine}|03|{2025 + q // 4}|{q % 4 + 1}|10" for q in range(4) for mine in sorted(ten)]
    for count, last, left_out in ((9, ["2026-Q1", "90"], []), (8, ["2025-Q4", "100"], ["2026-Q1"])):
        found = quarterly_hours(pack(head, *year, *(f"{mine}|03|2026|1|10" for mine in sorted(ten)[:count])), ten)
        assert (found["prints"][-1], found["incomplete"]) == (last, left_out)
        assert found["mines"]["2026-Q1"] == str(count)

    # Both outcomes of a fair coin on 0 and 6: the mean distance to 6 is 3, half the mean distance between two is 1.5.
    assert crps([6, 0], 6) == Fraction(3, 2) and crps([5], 7) == 2

    # Two quarters ahead. The totals grew by 0 % in the first two quarters of 2025 and by 10 % in all that follow.
    # Without the latest growth (keep 0) every miss is 1.1, so the forecast is 1100 * 1.1 = 1210 for certain, and the
    # rule was right at all three earlier quarters. With all of it (keep 1) the first two misses are 1.1 and the other
    # three are 1: 1210 * 1.1 = 1331 twice in five, else 1210. Its CRPS at 2025-Q3 and 2025-Q4 is |1210 - 1100| of a
    # base of 1000, and at 2026-Q1, for 1331, 1331, 1210 against 1210, it is 121 * (2/3 - 2/9) of a base of 1100.
    totals = [1000, 1000, 1000, 1000, 1000, 1000, 1100, 1100, 1100, 1100, 1210]
    inputs = {"model": "quarter_path", "period": "2027-Q1", "keeps": ["1", "0"], "least_misses": "1",
              "prints": [[label(quarters("2024-Q1") + i), str(total)] for i, total in enumerate(totals)]}
    certain = b'{"atoms":[{"value_scaled":"%d","weight":{"den":"1","num":"1"}}]}'
    distribution, baseline, report = run(inputs)
    assert (distribution, baseline) == (certain % 1210, certain % 1100)
    assert report["scores"] == {0: 0, 1: (Fraction(11, 100) * 2 + Fraction(11, 100) * Fraction(4, 9)) / 3}
    assert (report["baseline"], report["chosen"], report["trials"]) == (Fraction(1, 10), 0, 3)
    assert run(dict(inputs, keeps=["1"]))[0] == (
        b'{"atoms":[{"value_scaled":"1210","weight":{"den":"5","num":"3"}},'
        b'{"value_scaled":"1331","weight":{"den":"5","num":"2"}}]}')
    assert run(dict(inputs, prints=inputs["prints"][::-1])) == run(inputs)
    assert run(dict(inputs, least_misses="3"))[2]["trials"] == 1
    for wrong in ({"least_misses": "4"}, {"least_misses": "0"}, {"keeps": []}, {"keeps": ["2"]}, {"model": "other"},
                  {"period": "2026-Q3"}, {"period": "2027-Q4"}, {"prints": inputs["prints"] + [["2026-Q3", "1"]]},
                  {"prints": inputs["prints"][:-1] + [["2026-Q3", "0"]]}, {"prints": inputs["prints"][-4:]}):
        assert refused(run, inputs | wrong), wrong
    print("msha_hours: known answers match")


def main(argv):
    if argv == ["--check"]:
        check()
    elif len(argv) == 6 and argv[0] == "extract":
        extract(*argv[1:])
    elif len(argv) == 4 and argv[0] == "run":
        with open(argv[1], encoding="ascii") as handle:
            distribution, baseline, report = run(json.load(handle))
        for path, body in zip(argv[2:], (distribution, baseline)):
            with open(path, "xb") as handle:
                handle.write(body)
        print(f"{report['trials']} earlier quarters; mean CRPS as a share of the baseline's value:")
        print(f"  baseline {float(report['baseline']):.4%}")
        for keep, score in sorted(report["scores"].items()):
            print(f"  keep {keep}: {float(score):.4%}{'  <- taken' if keep == report['chosen'] else ''}")
    else:
        print("usage: msha_hours.py extract ROSTER CAS_DIR QUARTERLY_RECEIPT MINES_RECEIPT INPUTS\n"
              "       msha_hours.py run INPUTS DISTRIBUTION BASELINE\n"
              "       msha_hours.py --check", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
