#!/usr/bin/env python3
"""The checks of tests/e2e/bd-018.02.sh on the dispositions of the DR3 claims (planning/research/dr3/claims.toml).

  dr3_claims.py [--claims FILE] [--receipts FILE] row ROW   one row: its label, what the label needs, its receipts
  dr3_claims.py [--claims FILE] arithmetic                  each `check`, in exact fractions, on numbers of its row
  dr3_claims.py depletion                                   DR3's flat depletion on the weak year of KAT-AGG-07
  dr3_claims.py [--receipts FILE] store CAS                 on the mirror host: the store has each receipt and document

Run it from the root of the repository with `python3 -I`. It prints one JSON object. Exit 0: the check holds. 8: it
does not, and `message` says why; `refusal_code` is FQUARRY-REF-267 for a receipt or document that is not the named one.
5: a file is missing or malformed. 2: usage.
"""
import hashlib
import json
import pathlib
import re
import sys
import tomllib
from fractions import Fraction

FACT = {"Confirmed", "Corrected"}
KEYS = {"disposition", "source", "claim", "facts", "value", "e_row", "open", "range"}
FIXTURE = "crates/fquarry-verify/fixtures/known_answers/gate-acct-01/kat-agg-07.toml"
WEEK1 = "registries/m0_week1_mirror.toml"


class Differs(Exception):
    def __init__(self, message, code=None):
        super().__init__(message)
        self.code = code


def require(holds, message, code=None):
    if not holds:
        raise Differs(message, code)


def load(path):
    return tomllib.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def receipts(path):
    """Source to the name of its receipt and the receipt. The name is the SHA-256 of the line."""
    lines = pathlib.Path(path).read_text(encoding="utf-8").splitlines()
    named = [(hashlib.sha256(line.encode()).hexdigest(), json.loads(line)) for line in lines]
    return {receipt["source_id"]: (name, receipt) for name, receipt in named}


def row(claims, held, name):
    given = claims[name]
    label, sources = given["disposition"], given.get("source", [])
    require(given.keys() <= KEYS, f"{name} has an unknown field")
    if label in FACT:
        require(given.get("e_row"), f"{name} is {label} without a proposed evidence row")
        require(sources, f"{name} is {label} without a captured source")
        require(label == "Confirmed" or given.get("value"), f"{name} is Corrected without the corrected value")
        require("range" not in given, f"{name} is {label} and has a range")
    elif label == "LowAuthorityClaim":
        require(given.keys() <= {"disposition", "range", "open"}, f"{name} offers a low-authority claim as a point")
        ranges = given.get("range", {}).values()
        require(ranges and all(len(r) == 2 and Fraction(r[0]) < Fraction(r[1]) for r in ranges), f"{name} has no range")
    else:
        require(label == "Unresolved", f"{name} has the unknown disposition {label}")
        require(given.get("open") and "e_row" not in given, f"{name} is Unresolved: it needs `open` and no evidence row")
    rosters = [load(claims["roster"]), load(WEEK1)]
    address = {s["source_id"]: s["canonical_url"] for roster in reversed(rosters) for s in roster["sources"]}
    cited = {}
    for source in sources:
        receipt_id, receipt = held.get(source, (None, None))
        require(receipt_id == claims["receipts"][source], f"{name}: no such receipt of {source}", "FQUARRY-REF-267")
        require(receipt["requested_url"] == address[source], f"{name}: {source} was asked for at another address")
        live = receipt["outcome"].get("Live")
        require(live or label == "Unresolved", f"{name} is {label} by {source}, which was not captured")
        cited[source] = {"receipt_id": receipt_id, "content_sha256": live and live["content_sha256"]}
    return {"disposition": label, "sources": cited, "e_row": given.get("e_row"), "value": given.get("value")}


def worth(work):
    """The value of a sum of products such as `6297.2 - 96.6 / 2`, from left to right, without floats."""
    total = Fraction(0)
    for sign, product in re.findall(r"(^|[+-] )([\d.]+(?: [*/] [\d.]+)*)", work):
        first, *rest = product.split(" ")
        term = Fraction(first)
        for operator, number in zip(rest[::2], rest[1::2]):
            term = term * Fraction(number) if operator == "*" else term / Fraction(number)
        total += -term if sign.startswith("-") else term
    return total


def numbers(value):
    if isinstance(value, dict):
        value = list(value.values())
    return set().union(*map(numbers, value)) if isinstance(value, list) else {value}


def arithmetic(claims):
    results = []
    for check in claims["check"]:
        work, expected, given = check["work"], check["expected"], claims[check["row"]]
        known = numbers(given.get("facts", {})) | numbers(given.get("claim", {}))
        unknown = set(re.findall(r"[\d.]+", work)) - known
        require(not unknown, f"{check['row']}: {sorted(unknown)} of `{work}` are not numbers of the row")
        places = len(expected.partition(".")[2])
        away = abs(worth(work) - Fraction(expected))
        require(away <= Fraction(1, 2 * 10**places), f"{check['row']}: `{work}` is not {expected}")
        results.append({"row": check["row"], "work": work, "result": expected, "note": check["note"]})
    return {"results": results}


def depletion():
    fixture = load(FIXTURE)
    given, expected = fixture["inputs"], fixture["expected"]
    rate, cap = (Fraction(int(given[k]["num"]), int(given[k]["den"])) for k in ("aggregate_pct_rate", "taxable_cap_rate"))
    gross = int(expected["gross_income_from_property_cents"])
    flat = rate * gross
    capped = max(min(flat, cap * (gross - int(given["weak_mining_costs_cents"]))), int(expected["cost_depletion_cents"]))
    allowed = int(expected["weak_year_allowed_cents"])
    require(capped == allowed, "the cap of section 613(a) does not give the fixture's answer")
    require(flat == allowed, f"DR3's flat rate gives {flat} cents, and KAT-AGG-07 allows {allowed}")
    return {}


def store(held, cas):
    owners = set()
    for source, (name, receipt) in held.items():
        live = receipt["outcome"].get("Live")
        for digest in [name] + ([live["content_sha256"]] if live else []):
            path = pathlib.Path(cas) / digest[:2] / digest
            require(path.is_file(), f"{source}: the store has no {digest}", "FQUARRY-REF-267")
            same = hashlib.sha256(path.read_bytes()).hexdigest() == digest
            require(same, f"{source}: {digest} is altered", "FQUARRY-REF-267")
            owners.add(path.owner())
    require(len(owners) == 1, f"the files belong to {sorted(owners)}")
    return {"receipts": len(held), "owner": owners.pop()}


def main(arguments):
    paths = {"--claims": "planning/research/dr3/claims.toml", "--receipts": "planning/research/dr3/receipts.jsonl"}
    while arguments and arguments[0] in paths:
        paths[arguments[0]], arguments = arguments[1], arguments[2:]
    try:
        match arguments:
            case ["row", name]:
                answer = row(load(paths["--claims"]), receipts(paths["--receipts"]), name)
            case ["arithmetic"]:
                answer = arithmetic(load(paths["--claims"]))
            case ["depletion"]:
                answer = depletion()
            case ["store", cas]:
                answer = store(receipts(paths["--receipts"]), cas)
            case _:
                print(__doc__, file=sys.stderr)
                return 2
    except Differs as error:
        print(json.dumps({"ok": False, "refusal_code": error.code, "message": str(error)}))
        return 8
    except (OSError, LookupError, TypeError, ValueError) as error:
        print(f"dr3_claims: an input is missing or malformed: {error!r}", file=sys.stderr)
        return 5
    print(json.dumps({"ok": True, "refusal_code": None} | answer))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
