#!/usr/bin/env python3
"""The evidence of GATE-DATA-02 (BD-018): what one recorded run of the mirror attempted and admitted, as receipts,
digests and sizes. No captured file, terms page or part of one is copied (INV-DATA-3).

  capture_evidence.py export MIRROR SEQUENCE OUT   on the mirror host, as the mirror's own user; it only reads MIRROR
  capture_evidence.py inputs                       print what the stage takes from BD-018.01, as one JSON object

`export` writes into the new folder OUT:
  run.json         the run manifest, byte for byte
  receipts.jsonl   its receipts in the order of the run, byte for byte, one on a line
  blobs.json       for each admitted file and terms page: SHA-256 and size, both worked out from the stored bytes
  terms.json       the terms receipt of each source that admitted a file
  view/            a mirror folder in which these receipts are the latest ones, for `fquarry-mirror audit`

Exit 8: something in the mirror, or the first capture's log, is not what its digest or name says.
"""

import hashlib
import json
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
ROSTER = REPO / "registries/m0_week1_mirror.toml"
RECEIPTS = REPO / "crates/fquarry-verify/fixtures/known_answers/gate-data-02/receipts.jsonl"
FIRST_LOG = REPO / "tests/e2e/logs/bd-018.01.loopback.smoke.jsonl"


def sha256(raw):
    return hashlib.sha256(raw).hexdigest()


def stop(why):
    print(f"capture_evidence: {why}", file=sys.stderr)
    sys.exit(8)


def export(mirror, sequence, out):
    def stored(digest):
        return (mirror / "cas/sha256" / digest[:2] / digest).read_bytes()

    [manifest] = (mirror / "runs").glob(f"{sequence:06}_*.json")
    run = manifest.read_bytes()
    if sha256(run) != manifest.stem.split("_")[1]:
        stop("the run manifest is not the one that its name says")
    view = out / "view"
    for folder in (view / "receipts", view / "terms"):
        folder.mkdir(parents=True)
    (view / "cas").symlink_to(mirror / "cas")
    lines, blobs, terms = [], {}, {}
    for each in json.loads(run)["receipts"]:
        source, raw = each["source_id"], stored(each["receipt"])
        if sha256(raw) != each["receipt"] or b"\n" in raw:
            stop(f"the receipt of {source} is not the one that the run names")
        lines.append(raw + b"\n")
        (view / "receipts" / f"{source}.json").write_bytes(raw)
        [(status, value)] = json.loads(raw)["outcome"].items()
        if status == "Unavailable":
            continue
        snapshot = value.get("archive", value)
        for digest in (snapshot["content_sha256"], snapshot["terms_sha256"]):
            data = stored(digest)
            blobs[digest] = {"bytes": len(data), "sha256": sha256(data)}
        page = (mirror / "terms" / f"{source}.json").read_bytes()
        (view / "terms" / f"{source}.json").write_bytes(page)
        terms[source] = json.loads(page)
    (out / "run.json").write_bytes(run)
    (out / "receipts.jsonl").write_bytes(b"".join(lines))
    for name, table in (("blobs", blobs), ("terms", terms)):
        (out / f"{name}.json").write_text(json.dumps(table, indent=1, sort_keys=True) + "\n")


def inputs():
    roster, first_log = sha256(ROSTER.read_bytes()), FIRST_LOG.read_bytes()
    if roster.encode() not in first_log:
        stop("the first capture's log does not name this roster")
    print(json.dumps({"roster_digest": roster, "receipt_set_digest": sha256(RECEIPTS.read_bytes()),
                      "first_log_digest": sha256(first_log)}))


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["export", mirror, sequence, out]:
            export(Path(mirror), int(sequence), Path(out))
        case ["inputs"]:
            inputs()
        case _:
            print(__doc__, file=sys.stderr)
            sys.exit(2)
