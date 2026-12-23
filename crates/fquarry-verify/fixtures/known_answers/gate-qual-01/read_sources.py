"""Reads the captured documents behind QUAL-08 to QUAL-12 a second time and compares them with documents.toml.

    python3 -I read_sources.py CAS_DIR sources    check every document and every fact of it
    python3 -I read_sources.py CAS_DIR print      print what documents.toml has to say of the TxDOT catalogues

CAS_DIR is the mirror's object folder (`.../cas/sha256`), so this runs as a user that may read the mirror. It shares
nothing with the Rust reader: that one takes words by their position on the page, this one the lines of
`pdftotext -layout`. TxDOT, WSDOT and KYTC are T3, so it prints counts and digests and never a row (§38.6).
Exit 0: everything agrees. 8: a document or a fact differs.
"""

import hashlib
import html
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
# A producer code, its material codes and the ratings. One concrete row prints a producer code of six digits.
ROW = re.compile(r"\b(\d{6,7})\s+(\d{3}(?:\s*,\s*\d{3})*)\s+(\S.*)$")


def document(cas, digest):
    path = Path(cas) / digest[:2] / digest
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        sys.exit(f"{digest} does not have the bytes of its name")
    return path, data


def pdf_text(path):
    return subprocess.run(["pdftotext", "-layout", path, "-"], capture_output=True, check=True, timeout=60).stdout.decode()


def catalogue(path, heading, first, last):
    """The rows of tables `first` to `last` as (table, producer, materials, cells), in the order of the pages."""
    rows = []
    for page in pdf_text(path).split("\f"):
        table = None
        for line in page.split("\n"):
            title = re.search(r"Table (\d+)\. " + heading, line)
            if title:
                table = int(title[1])
            row = ROW.search(line)
            if row and table and first <= table <= last:
                cells = re.sub(r"\s+\*", "*", row[3]).split()
                rows.append((table, row[1], re.split(r"\s*,\s*", row[2]), cells))
    return rows


def cells_digest(rows):
    lines = [f"{table}|{producer}|{','.join(materials)}|{'|'.join(cells)}\n" for table, producer, materials, cells in rows]
    return hashlib.sha256("".join(lines).encode()).hexdigest()


def by_key(rows, columns):
    """The ratings under each (producer, material). A later row replaces an earlier one, which is what goes wrong once
    the tables are mixed."""
    return {(row[1], material): tuple(row[3][column] for column in columns) for row in rows for material in row[2]}


def differences(concrete, bituminous):
    keys = sorted(concrete.keys() & bituminous.keys())
    plain = [[(a.rstrip("*"), b.rstrip("*")) for a, b in zip(concrete[key], bituminous[key])] for key in keys]
    differ = [[int(a) != int(b) if (a + b).isdigit() else a != b for a, b in pairs] for pairs in plain]
    counts = {
        "keys": len(keys),
        "los_angeles": sum(row[0] for row in differ),
        "micro_deval": sum(row[1] for row in differ),
        "acid_insoluble": sum(row[2] for row in differ),
        "any": sum(map(any, differ)),
    }
    return counts, {"/".join(key): [a for a, _ in pairs] for key, pairs, row in zip(keys, plain, differ) if not any(row)}


def catalogues(cas, given):
    concrete, _ = document(cas, given["crsqc"]["content_sha256"])
    bituminous, _ = document(cas, given["brsqc"]["content_sha256"])
    hot_mix = "Rated Values for Hot-Mix Asphalt and Surface Treatment Aggregate"
    tables = {
        "crsqc": catalogue(concrete, "Rated Values for Concrete Aggregate", 1, 17),
        "brsqc": catalogue(bituminous, hot_mix, 1, 9),
        "brsqc_lightweight": catalogue(bituminous, "Rated Values for Lightweight Surface Treatment Aggregate", 11, 11),
    }
    found = {}
    for name, rows in tables.items():
        width = {"crsqc": 6, "brsqc": 7, "brsqc_lightweight": 8}[name]
        if any(len(row[3]) != width for row in rows):
            sys.exit(f"{name}: a row does not have {width} ratings")
        keys = [(row[1], material) for row in rows for material in row[2]]
        if len(keys) != len(set(keys)):
            sys.exit(f"{name}: two rows have the same codes")
        found[name] = {"rows": len(rows), "cells_sha256": cells_digest(rows)}
    # RSLA, RSMD and RSAI: the third, sixth and seventh rating of the bituminous catalogue.
    rated = by_key(tables["crsqc"], (0, 2, 3))
    one_program = by_key(tables["brsqc"], (2, 5, 6))
    counts, equal = differences(rated, one_program)
    (key, ratings), = equal.items()
    found["comparison"] = counts | {"equal": key, "equal_ratings": ratings}
    found["without_tables"], _ = differences(rated, one_program | by_key(tables["brsqc_lightweight"], (2, 5, 6)))
    flagged = tuple(given["flags"]["key"].split("/"))
    found["flags"] = {
        "key": given["flags"]["key"],
        "hot_mix_soundness": by_key(tables["brsqc"], (3,))[flagged][0],
        "surface_treatment_soundness": by_key(tables["brsqc"], (4,))[flagged][0],
        "concrete_soundness": by_key(tables["crsqc"], (1,))[flagged][0],
    }
    return found


def iso(date):
    month, day, year = date.split("/")
    return f"{year}-{int(month):02}-{int(day):02}"


def pit_report(cas, given):
    """What the approval report of the pit says of its mineral aggregate, its riprap and its reactivity tests."""
    _, data = document(cas, given["content_sha256"])
    text = re.sub(r"(?is)<(script|style).*?</\1>", " ", data.decode(errors="replace"))
    text = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", text)))
    dated = r".*?Test Date: (\S+) Expiration Date: (\S+)(.*?)(?=Test Date:|$)"

    def group(title):
        tested, expires, rest = re.search(title + dated, text).groups()
        return {
            "tested_on": iso(tested),
            "expires_on": iso(expires),
            "degradation": re.search(r"\bDeg: (\d+)", rest)[1],
            "los_angeles": re.search(r"\bLA: (\d+)", rest)[1],
        }, rest

    mineral, uses = group("Mineral Agg. and Surfacing:")
    riprap, _ = group("Riprap, Quarry Spalls, Rock for Rock Wall,")
    approved = uses.split("Currently Approved for:")[1]
    return {
        "mineral_aggregate": mineral | {"approved": [use for use in ("HMA Wearing Course",) if use in approved]},
        "riprap": riprap,
        "reactivity": {
            "days_14": re.search(r"ASR - 14 Day : ([\d.]+)", text)[1],
            "one_year": re.search(r"ASR - One Year: ([\d.]+)", text)[1],
        },
        "sand_equivalent_reported": "sand equiv" in text.lower(),
    }


def specification(cas, given):
    """The limits of 9-03.8(1) for the rock of a wearing course and of other courses, and for the fines."""
    path, _ = document(cas, given["content_sha256"])
    text = " ".join(pdf_text(path).split())
    section, = re.findall(r"9-03\.8\(1\) General Requirements Aggregates (.*?) 9-03\.8\(2\)", text)
    wear, = re.findall(r"Los Angeles Wear, 500 Rev\. (\d+) percent max\.", section)
    sand, = re.findall(r"Sand Equivalent (\d+) min\.", section)
    limits = {}
    for course, title in (("wearing", "Wearing Course"), ("other", "Other Courses")):
        degradation, = re.findall(rf"Degradation Factor, {title} (\d+) min\.", section)
        limits[course] = [{"property": "los_angeles", "limit": {"at_most": wear}},
                          {"property": "degradation", "limit": {"at_least": degradation}},
                          {"property": "sand_equivalent", "limit": {"at_least": sand}}]
    return limits


def source_book(cas, given):
    path, _ = document(cas, given["content_sha256"])
    text = " ".join(pdf_text(path).split())
    approves_none = "may or may not be included in the Department's List of Approved Materials" in text
    return {"kind": "Directory" if "Aggregate Source Book" in text and approves_none else None}


def attempt(cas, given):
    """What the mirror's receipt says of a document that it could not take."""
    _, receipt = document(cas, given["unavailable"]["receipt_sha256"])
    receipt = json.loads(receipt)
    return {"source_id": receipt["source_id"],
            "unavailable": given["unavailable"] | {"reason": receipt["outcome"]["Unavailable"]["reason"]}}


def compare(name, found, given):
    wrong = [f"{name}.{key}: {json.dumps(value)}, not {json.dumps(given.get(key))}"
             for key, value in found.items() if given.get(key) != value]
    print("\n".join(wrong) or f"{name}: {len(found)} facts agree")
    return not wrong


def main(cas, step):
    given = tomllib.loads((HERE / "documents.toml").read_text())
    found = catalogues(cas, given)
    if step == "print":
        print(json.dumps(found, indent=1))
        return 0
    found["pit_report"] = pit_report(cas, given["pit_report"])
    found["specification"] = specification(cas, given["specification"])
    given |= given["lists"]
    found["kytc"] = source_book(cas, given["kytc"])
    found["adot"] = attempt(cas, given["adot"])
    return 0 if all([compare(name, facts, given[name]) for name, facts in found.items()]) else 8


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
