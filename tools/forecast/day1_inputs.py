#!/usr/bin/env python3
"""Write the as-of input streams for `day1_models.py` from two captured files (BD-048, plan §11.4).

Run in isolated mode as the mirror account, which alone may read the captured bytes:
`python3 -I tools/forecast/day1_inputs.py ROSTER CAS_DIR BLS_RECEIPT USGS_RECEIPT OUT_DIR`, or with `--check`.
A receipt is given by its SHA-256. Receipts and contents are read from CAS_DIR and must match their digests.
Every committed row of lanes RL-AGG-02 and RL-AGG-03 of the frozen roster gets one file, `OUT_DIR/<opportunity>.json`.

RL-AGG-03 takes every monthly value of WPU1321 in the BLS answer. RL-AGG-02 takes the same quarter a year before from
the table by State, and all year-on-year changes that the report prints for its year: by division for the United
States, by State for one State. A withheld row stays out and is listed by name.
"""
from decimal import Decimal
import hashlib
import json
import pathlib
import re
import subprocess
import sys

SERIES = "WPU1321"
NUMBER = r"-?[\d,]+(?:\.\d+)?"
# Commodity -> (words of the title, table by division, table by State) in the USGS report.
TABLES = {"stone": ("crushed stone", "1", "2"), "sand-gravel": ("construction sand and gravel", "3", "4")}
AREAS = {"us": "Total", "tx": "Texas"}


def bls_prints(body):
    """Every monthly value in thousandths of an index point; annual averages (M13) are not prints."""
    answer = json.loads(body)
    if answer["status"] != "REQUEST_SUCCEEDED":
        raise ValueError(f"the BLS answer says {answer['status']}")
    (series,) = answer["Results"]["series"]
    if series["seriesID"] != SERIES:
        raise ValueError(f"the BLS answer holds {series['seriesID']}")
    prints, preliminary = {}, []
    for row in series["data"]:
        month = int(row["period"].removeprefix("M"))
        if month == 13:
            continue
        period, value = f"{row['year']}-{month:02}", Decimal(row["value"]) * 1000
        if period in prints or value != int(value) or not 1 <= month <= 12:
            raise ValueError(f"unexpected value for {period}")
        prints[period] = str(int(value))
        if any(note.get("code") == "P" for note in row["footnotes"]):
            preliminary.append(period)
    return sorted(map(list, prints.items())), sorted(preliminary)


def half(value):
    """Half a unit of the third significant digit."""
    return Decimal(10 ** max(0, len(str(value)) - 3)) / 2


def usgs_tables(text):
    """Quantities and changes per table number, from the text of the report."""
    tables, table = {}, None
    for line in text.splitlines():
        if title := re.match(r"\s*Table (\d)\. (.*)", line):
            if title[1] in tables:
                raise ValueError(f"table {title[1]} is repeated")
            table = tables[title[1]] = {"title": title[2].strip(), "rows": {}, "withheld": []}
            continue
        # The label ends at two blanks; a footnote mark sticks to it.
        row = re.match(r"\s*([A-Z][A-Za-z.,&() ]*?)\d?\s{2,}(\S.*)", line)
        if table is None or not row:
            continue
        name, cells = row[1], row[2].split()
        if cells and set(cells) == {"W"}:
            table["withheld"].append(name)
            continue
        if len(cells) != 12 or not all(re.fullmatch(NUMBER, cell) for cell in cells):
            continue
        cells = [cell.replace(",", "") for cell in cells]
        before, after, percent = cells[:4], cells[6:12:2], cells[7:12:2]
        for old, new, change in zip(before, after, percent):
            old, new = int(old), int(new)
            low = 100 * ((new - half(new)) / (old + half(old)) - 1)
            high = 100 * ((new + half(new)) / (old - half(old)) - 1)
            if not low - Decimal("0.051") <= Decimal(change) <= high + Decimal("0.051"):
                raise ValueError(f"{name}: {change} % does not follow from {old} and {new}")
        if name in table["rows"]:
            raise ValueError(f"{name} is repeated in one table")
        table["rows"][name] = {"before": before, "after": after, "percent": percent}
    return tables


def growth_inputs(tables, year, commodity, area, period):
    """`year` is the year of the report. The target is its fourth quarter or the first quarter after it."""
    words, by_division, by_state = TABLES[commodity]
    for number, kind in ((by_division, "by division"), (by_state, "by state")):
        title = tables[number]["title"].lower()
        if not title.startswith(words + " sold or used") or kind not in title:
            raise ValueError(f"table {number} is not {words} {kind}")
    cell = tables[by_state]["rows"][AREAS[area]]
    base = {f"{year}-Q4": cell["before"][3], f"{year + 1}-Q1": cell["after"][0]}[period]
    source = tables[by_division if area == "us" else by_state]
    changes = [
        {"area": name, "percent": row["percent"][quarter], "quarter": f"{year}-Q{quarter + 1}",
         "weight": row["before"][quarter]}
        for name, row in source["rows"].items() if name != "Total" for quarter in range(3)
    ]
    return {
        "changes": changes,
        "changes_from": f"table {by_division if area == 'us' else by_state}",
        "keep": {"den": "2", "num": "1"},
        "same_quarter_last_year": base,
        "same_quarter_last_year_from": f"table {by_state}, row {AREAS[area]}",
        "significant_digits": "3",
        "withheld": source["withheld"],
    }


def captured(cas, digest):
    """The body, the receipt fields that a reader needs, all checked against their digests."""
    def read(name):
        body = (cas / name[:2] / name).read_bytes()
        if hashlib.sha256(body).hexdigest() != name:
            raise ValueError(f"{name} does not match its digest")
        return body

    receipt = json.loads(read(digest))
    live = receipt["outcome"]["Live"]
    return read(live["content_sha256"]), {
        "content_sha256": live["content_sha256"], "receipt_sha256": digest, "retrieved_utc": live["retrieved_utc"],
        "source_id": receipt["source_id"], "url": live["retrieved_url"],
    }


def main(argv):
    if argv == ["--check"]:
        check()
        return 0
    if len(argv) != 5:
        print("usage: day1_inputs.py ROSTER CAS_DIR BLS_RECEIPT USGS_RECEIPT OUT_DIR | --check", file=sys.stderr)
        return 2
    roster = json.loads(pathlib.Path(argv[0]).read_bytes())
    cas, out = pathlib.Path(argv[1]), pathlib.Path(argv[4])
    bls, bls_source = captured(cas, argv[2])
    usgs, usgs_source = captured(cas, argv[3])
    bls_source["terms"] = (
        "BLS.gov cannot vouch for the data or analyses derived from these data after the data have been retrieved "
        "from BLS.gov."
    )
    prints, preliminary = bls_prints(bls)
    layout = subprocess.run(["pdftotext", "-layout", "-", "-"], input=usgs, check=True, capture_output=True)
    text = layout.stdout.decode()
    (year,) = set(re.findall(r"IN THE THIRD QUARTER OF (\d{4})", text))
    tables = usgs_tables(text)
    for row in roster["rows"]:
        head = {"opportunity": row["opportunity"], "period": row["period"], "unit": row["publisher_unit"]}
        if row["lane"] == "RL-AGG-03":
            inputs = {"model": "season_path", "preliminary": preliminary, "prints": prints, "source": bls_source}
        elif row["lane"] == "RL-AGG-02":
            _, commodity, area, _ = row["opportunity"].split(".")
            inputs = growth_inputs(tables, int(year), commodity, area, row["period"])
            inputs |= {"model": "seasonal_growth", "source": usgs_source}
        else:
            continue
        with open(out / f"{row['opportunity']}.json", "x", encoding="ascii") as handle:
            json.dump(head | inputs, handle, separators=(",", ":"), sort_keys=True)
        print(row["opportunity"])
    return 0


def refused(call, *args):
    try:
        call(*args)
    except (ValueError, KeyError):
        return True
    return False


def check():
    """Invented files with answers read off by eye."""
    rows = [{"year": "2026", "period": "M02", "value": "101.5", "footnotes": [{"code": "P"}]},
            {"year": "2026", "period": "M01", "value": "100.125", "footnotes": [{}]},
            {"year": "2025", "period": "M13", "value": "99.9", "footnotes": [{}]}]

    def answer(data, series=SERIES, status="REQUEST_SUCCEEDED"):
        return json.dumps({"status": status, "Results": {"series": [{"seriesID": series, "data": data}]}})

    assert bls_prints(answer(rows)) == ([["2026-01", "100125"], ["2026-02", "101500"]], ["2026-02"])
    assert refused(bls_prints, answer(rows + rows[:1]))
    assert refused(bls_prints, answer(rows, series="WPU1322"))
    assert refused(bls_prints, answer(rows, status="REQUEST_NOT_PROCESSED"))
    assert refused(bls_prints, answer([dict(rows[0], value="101.5005")]))

    text = """
Table 1. Crushed stone sold or used by producers in the United States, by division.
New England      1,000   2,000   3,000   4,000   10,000   661,000   1,100   10.0   1,800   -10.0   3,000   0.0
Total6           1,000   2,000   3,000   4,000   10,000   661,000   1,100   10.0   1,800   -10.0   3,000   0.0
Table 2. Crushed stone sold or used by producers in the United States, by state.
Delaware         W W W W W W W W W W W W
Texas            500   600   700   800   2,600   61,000   550   10.0   600   0.0   707   1.0
     Total2      1,000   2,000   3,000   4,000   10,000   661,000   1,100   10.0   1,800   -10.0   3,000   0.0
"""
    tables = usgs_tables(text)
    us = growth_inputs(tables, 2026, "stone", "us", "2026-Q4")
    assert us["same_quarter_last_year"] == "4000" and us["withheld"] == []
    assert [(c["area"], c["quarter"], c["percent"], c["weight"]) for c in us["changes"]] == [
        ("New England", "2026-Q1", "10.0", "1000"), ("New England", "2026-Q2", "-10.0", "2000"),
        ("New England", "2026-Q3", "0.0", "3000")]
    texas = growth_inputs(tables, 2026, "stone", "tx", "2027-Q1")
    assert texas["same_quarter_last_year"] == "550" and texas["withheld"] == ["Delaware"]
    assert [c["area"] for c in texas["changes"]] == ["Texas"] * 3
    assert refused(growth_inputs, tables, 2026, "stone", "tx", "2027-Q2")
    assert refused(growth_inputs, tables, 2026, "sand-gravel", "tx", "2026-Q4")
    assert refused(usgs_tables, text.replace("707   1.0", "707   9.0"))
    assert refused(usgs_tables, text + text)
    print("day1_inputs: known answers match")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
