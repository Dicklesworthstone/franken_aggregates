#!/usr/bin/env python3
"""The Day-1 forecast of Vulcan's aggregates shipments in the first quarter of 2027 (BD-048), in exact fractions.

Run in isolated mode, the first form as the mirror account, which alone may read the captured filings:
`python3 -I tools/forecast/vmc_shipments.py extract ROSTER CAS_DIR LIST_RECEIPT INPUTS REPORT_RECEIPT...`,
`python3 -I tools/forecast/vmc_shipments.py run INPUTS DISTRIBUTION BASELINE`, or `--check`.

`extract` takes two figures from each Form 10-Q for a first quarter: the tons shipped by the aggregates segment, and
the same quarter a year before. It wants every such report that EDGAR's list of filings holds, each at the address
that follows from the list. No text of a filing goes into the inputs.

`run` is the forecast. Baseline: the figure of the first quarter of 2026, as first reported. Forecast: that figure
times each change on the year that one of the reports states, all equally likely. A change compares two figures of
one report, so an acquisition counts as growth, as it does in the issuer's own figure. The rule does not use the
quarters after the last report. `run` prints how the rule and the baseline would have done in the earlier years.
"""
from fractions import Fraction
import hashlib
import html.parser
import json
import pathlib
import sys

OPPORTUNITY = "rl-agg-01.vmc.shipments.2027q1"
SEGMENT, TONS = "Aggregates segment", "Unit shipments - tons"


class Table(html.parser.HTMLParser):
    """Every table row of a page as the texts of its cells that are not empty."""

    def __init__(self):
        super().__init__()
        self.rows, self.row, self.cell = [], None, None

    def handle_starttag(self, tag, attrs):
        if tag == "tr":
            self.row = []
        elif tag in ("td", "th") and self.row is not None:
            self.cell = []

    def handle_endtag(self, tag):
        if tag in ("td", "th") and self.cell is not None:
            text = " ".join("".join(self.cell).replace("\ufeff", "").split())
            if text:
                self.row.append(text)
            self.cell = None
        elif tag == "tr" and self.row is not None:
            if self.row:
                self.rows.append(self.row)
            self.row = None

    def handle_data(self, data):
        if self.cell is not None:
            self.cell.append(data)


def tenths(text):
    """A figure in millions with one decimal, as a whole number of tenths."""
    whole, point, decimal = text.partition(".")
    if not (whole.isdigit() and point and len(decimal) == 1 and decimal.isdigit()) or int(whole + decimal) == 0:
        raise ValueError(f"not a figure with one decimal: {text!r}")
    return int(whole + decimal)


def shipments(page):
    """The tons of the quarter and of the same quarter a year before, in tenths of a million. Another segment has a
    row with the same label, so only a row below the heading of the aggregates segment counts. All must agree."""
    table = Table()
    table.feed(page)
    found, segment = set(), None
    for label, *cells in table.rows:
        if label.endswith(" segment") and not cells:
            segment = label
        elif label == TONS and segment == SEGMENT:
            found.add(tuple(tenths(cell) for cell in cells))
    if len(found) != 1 or len(pair := found.pop()) != 2:
        raise ValueError("the report does not state one pair of figures for the aggregates segment")
    return pair


def first_quarters(filings):
    """Year and address of every Form 10-Q for a first quarter in EDGAR's list of one issuer's filings."""
    listed, columns = {}, filings["filings"]["recent"]
    for form, period, accession, document in zip(
            columns["form"], columns["reportDate"], columns["accessionNumber"], columns["primaryDocument"],
            strict=True):
        if form == "10-Q" and period.endswith("-03-31"):
            if (year := int(period[:4])) in listed:
                raise ValueError(f"two reports for the first quarter of {year}")
            folder = f"https://www.sec.gov/Archives/edgar/data/{int(filings['cik'])}/{accession.replace('-', '')}"
            listed[year] = f"{folder}/{document}"
    return listed


def captured(cas, digest):
    """The body of a captured file and the receipt fields that a reader needs, all checked against their digests."""
    def checked(name):
        body = (cas / name[:2] / name).read_bytes()
        if hashlib.sha256(body).hexdigest() != name:
            raise ValueError(f"{name} does not match its digest")
        return body

    receipt = json.loads(checked(digest))
    live = receipt["outcome"]["Live"]
    return checked(live["content_sha256"]).decode("utf-8"), {
        "content_sha256": live["content_sha256"], "receipt_sha256": digest, "retrieved_utc": live["retrieved_utc"],
        "source_id": receipt["source_id"], "url": live["retrieved_url"],
    }


def extract(roster, cas, listing, out, *reports):
    (row,) = [row for row in json.loads(pathlib.Path(roster).read_bytes())["rows"]
              if row["opportunity"] == OPPORTUNITY]
    filings, list_source = captured(pathlib.Path(cas), listing)
    listed = first_quarters(json.loads(filings))
    found = {}
    for digest in reports:
        page, source = captured(pathlib.Path(cas), digest)
        (year,) = [year for year, url in listed.items() if url == source["url"]]
        now, before = shipments(page)
        found[year] = {"before": str(before), "now": str(now), "source": source, "year": str(year)}
    if len(found) != len(reports) or set(found) != set(listed):
        raise ValueError("the reports are not those of the list, each once")
    inputs = {
        "least_changes": "3", "list_source": list_source, "model": "same_quarter_changes",
        "opportunity": OPPORTUNITY, "period": row["period"], "reports": [found[year] for year in sorted(found)],
        "unit": row["publisher_unit"],
    }
    with open(out, "x", encoding="ascii") as handle:
        json.dump(inputs, handle, separators=(",", ":"), sort_keys=True)


def half_up(value):
    """The nearest integer of a positive fraction; a half goes up."""
    return (2 * value.numerator + value.denominator) // (2 * value.denominator)


def crps(values, actual):
    """CRPS of equally likely values: the mean distance to the outcome less half the mean distance between two."""
    n = len(values)
    spread = sum((2 * i - n + 1) * value for i, value in enumerate(sorted(values)))
    return Fraction(sum(abs(value - actual) for value in values), n) - Fraction(spread, n * n)


def stream(values):
    """One stream of equally likely values in the exact form that `crps_discrete_exact_scaled` reads."""
    weights = {value: Fraction(values.count(value), len(values)) for value in sorted(set(values))}
    rows = [
        {"value_scaled": str(value), "weight": {"den": str(weight.denominator), "num": str(weight.numerator)}}
        for value, weight in weights.items()
    ]
    return json.dumps({"atoms": rows}, separators=(",", ":"), sort_keys=True).encode("ascii")


def run(inputs):
    if inputs["model"] != "same_quarter_changes":
        raise ValueError(f"no model {inputs['model']}")
    now = {int(report["year"]): int(report["now"]) for report in inputs["reports"]}
    before = {int(report["year"]): int(report["before"]) for report in inputs["reports"]}
    years, least = sorted(now), int(inputs["least_changes"])
    if len(now) != len(inputs["reports"]) or years != list(range(years[0], years[-1] + 1)) or least < 1:
        raise ValueError("a year is missing or repeated")
    if inputs["period"] != f"{years[-1] + 1}-Q1" or min(*now.values(), *before.values()) <= 0:
        raise ValueError("the last report is not that of the year before, or a figure is not positive")
    # A report may round the earlier figure anew. A larger difference is another perimeter or a wrong row.
    if any(abs(before[year] - now[year - 1]) > 1 for year in years[1:]):
        raise ValueError("a report restates the figure of the year before")

    def forecast(year):
        """The values for the first quarter of `year` from the reports of the years before it."""
        return [half_up(Fraction(now[year - 1] * now[past], before[past])) for past in years if past < year]

    trials = years[least:]
    if not trials:
        raise ValueError("too few reports")

    def mean(score):
        return sum(Fraction(score(year)) / now[year - 1] for year in trials) / len(trials)

    report = {
        "baseline": mean(lambda year: abs(now[year] - now[year - 1])),
        "forecast": mean(lambda year: crps(forecast(year), now[year])), "trials": len(trials),
    }
    return stream(forecast(years[-1] + 1)), stream([now[years[-1]]]), report


def refused(call, *args):
    try:
        call(*args)
    except (ValueError, KeyError):
        return True
    return False


def check():
    """Invented filings and figures with answers worked out by hand."""
    def page(*rows):
        cells = ("".join(f"<td><span>{cell}</span></td>" for cell in row) for row in rows)
        return "<table>" + "".join(f"<tr>{row}<td> </td></tr>" for row in cells) + "</table>"

    stone, asphalt = ("Aggregates segment",), ("Asphalt segment",)
    tons, other = ("Unit  shipments -\n tons", "50.0", "47.8"), ("Unit shipments - tons", "2.3", "2.2")
    assert shipments(page(("Tons", "9.9", "9.9"), stone, ("Gross profit", "$", "1"), tons, asphalt, other)) == (500, 478)
    assert shipments(page(stone, tons, stone, tons)) == (500, 478)
    for wrong in ((asphalt, other), (stone, tons, stone, other), (stone, tons[:2]), (stone, tons + ("1.0",)),
                  (stone, (TONS, "50", "47.8")), (stone, (TONS, "50.0", "—")), (stone, (TONS, "50.0", "0.0"))):
        assert refused(shipments, page(*wrong)), wrong

    filings = {"cik": "0000012345", "filings": {"recent": {
        "form": ["10-Q", "10-Q", "8-K", "10-K"], "primaryDocument": ["b.htm", "a.htm", "c.htm", "d.htm"],
        "reportDate": ["2026-06-30", "2026-03-31", "2026-03-31", "2025-12-31"],
        "accessionNumber": ["0000099999-26-000002", "0000099999-26-000001", "0000099999-26-000003", "0"]}}}
    assert first_quarters(filings) == {
        2026: "https://www.sec.gov/Archives/edgar/data/12345/000009999926000001/a.htm"}
    filings["filings"]["recent"]["reportDate"][0] = "2026-03-31"
    assert refused(first_quarters, filings)

    # Both outcomes of a fair coin on 0 and 6: the mean distance to 6 is 3, half the mean distance between two is 1.5.
    assert crps([6, 0], 6) == Fraction(3, 2) and crps([5], 7) == 2

    # 100 grew by a tenth to 110, stayed, and fell by a tenth to 99. The next report restates 99 as 100 and says 120.
    # The changes are 11/10, 1, 9/10 and 6/5. On 120 they give 132, 120, 108 and 144, each once in four.
    # Trials after at least two changes: 2025 from 110 and 121 against 99, and 2026 from 109 (108.9), 99 and 89
    # (89.1) against 120. The first CRPS is 33/2 - 11/4 = 55/4 on 110. In the second the mean distance is
    # (11 + 21 + 31) / 3 = 21 and half the mean distance between two is (10 + 10 + 20) / 9 = 40/9, so 149/9 on 99.
    # The baseline misses by 11 on 110 and by 21 on 99.
    figures = ((2023, 110, 100), (2024, 110, 110), (2025, 99, 110), (2026, 120, 100))
    inputs = {"model": "same_quarter_changes", "period": "2027-Q1", "least_changes": "2", "reports": [
        {"year": str(year), "now": str(now), "before": str(before)} for year, now, before in figures]}
    distribution, baseline, report = run(inputs)
    quarter = b'{"value_scaled":"%d","weight":{"den":"4","num":"1"}}'
    assert distribution == b'{"atoms":[' + b",".join(quarter % value for value in (108, 120, 132, 144)) + b"]}"
    assert baseline == b'{"atoms":[{"value_scaled":"120","weight":{"den":"1","num":"1"}}]}'
    assert report == {"trials": 2, "baseline": (Fraction(1, 10) + Fraction(7, 33)) / 2,
                      "forecast": (Fraction(1, 8) + Fraction(149, 891)) / 2}
    assert run(dict(inputs, reports=inputs["reports"][::-1])) == run(inputs)
    restated = [*inputs["reports"][:3], {"year": "2026", "now": "120", "before": "101"}]
    for wrong in ({"model": "other"}, {"period": "2028-Q1"}, {"least_changes": "0"}, {"least_changes": "4"},
                  {"reports": inputs["reports"][::2]}, {"reports": inputs["reports"] * 2}, {"reports": restated}):
        assert refused(run, inputs | wrong), wrong
    print("vmc_shipments: known answers match")


def main(argv):
    if argv == ["--check"]:
        check()
    elif len(argv) > 5 and argv[0] == "extract":
        extract(*argv[1:])
    elif len(argv) == 4 and argv[0] == "run":
        with open(argv[1], encoding="ascii") as handle:
            distribution, baseline, report = run(json.load(handle))
        for path, body in zip(argv[2:], (distribution, baseline)):
            with open(path, "xb") as handle:
                handle.write(body)
        print(f"{report['trials']} earlier years; mean CRPS as a share of the baseline's value:")
        print(f"  baseline {float(report['baseline']):.4%}\n  forecast {float(report['forecast']):.4%}")
    else:
        print("usage: vmc_shipments.py extract ROSTER CAS_DIR LIST_RECEIPT INPUTS REPORT_RECEIPT...\n"
              "       vmc_shipments.py run INPUTS DISTRIBUTION BASELINE\n"
              "       vmc_shipments.py --check", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
