#!/usr/bin/env bash
# BD-019.03, GATE-DATA-03 at M0: no row is lost on the way into the corpus, every later read checks the files again,
# the lineage of a validation split is typed (KA-AGG-33, §38.9), and the manifest of MVC-0 holds real captures only.
# tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and the OS users.
#
# The cases are in gate-data-03/cases.toml and their answers in gate-data-03/stage.json. They start the shipped programs
# on made-up files, which tests/e2e/lib/reader_files.py makes, and on the manifest of the ten sources of MVC-0 that our
# readers can read. Those captures stay on the mirror's host, so this script runs there:
#   MIRROR_DIR      the mirror's folder, with receipts/ and cas/
#   MIRROR_READER   an OS user that may read it, for a caller that may `sudo -u` to it (default: the caller)
# Before the battery that user adopts the ten captures and compiles their manifest, in the folder BATTERY_OUT.captured
# that nobody else can read. The manifest has digests and counts and no row; the cases get it as `captured.json`.
#
# The gate's own steps run as the same user. What they expect is in the table `captured` of cases.toml:
#   adopt                  the ten captures are adopted again, into a new store: the same records, and in the store the
#                          bytes that the receipt of each capture names
#   import                 every file and terms text of the Week-1 run that BD-018 audits, tables or not: the store has
#                          the bytes that the run's receipts name and nothing else
#   quarantine-<source>    `fquarry data quarantine` on one captured file: no row lost, and the report of the corpus
#   perturb                `data verify --corpus mvc-0 --perturb-check` over that store and its manifest
#   pennsylvania, virginia, oklahoma    what the state returns are known to hold, from the stored rows
#   corpus-build           the second store gives the same manifest, byte for byte
#
# Needs xtask, fquarry, fquarry-verify, fquarry-ingest, fquarry-mirror and the examples data_03_case (xtask) and
# range_audit_case (fquarry-core). Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
CASES=crates/fquarry-verify/fixtures/known_answers/gate-data-03/cases.toml

reader() { if [[ -n "${MIRROR_READER:-}" ]]; then sudo -n -u "$MIRROR_READER" -- "$@"; else "$@"; fi; }

if [[ $# == 0 ]]; then
  [[ -n "${MIRROR_DIR:-}" ]] || { echo "MIRROR_DIR: name the mirror's folder" >&2; exit 5; }
  export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.03-$(date -u +%Y%m%dT%H%M%SZ)}" BATTERY_CASE_DETAILS="found=/found"
  export BATTERY_STEP_DETAILS="source_id dialect_id rows_in rows_accepted rows_quarantined rows_excluded rows_dropped
    content_sha256 manifest_sha256"
  MAIN="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
  INGEST="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-ingest/target}/debug}"
  BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$MAIN/fquarry" "fquarry-ingest=$INGEST/fquarry-ingest" \
    "fquarry-mirror=$INGEST/fquarry-mirror" "range-audit=$MAIN/examples/range_audit_case")"
  BATTERY_ARCHIVES="${BATTERY_PINS%.pins}.files"
  CAPTURED="${BATTERY_PINS%.pins}.captured"
  export BATTERY_PINS BATTERY_ARCHIVES CAPTURED
  python3 -I tests/e2e/lib/reader_files.py "$CASES" "$BATTERY_ARCHIVES" || exit 5
  mkdir -m 700 "$CAPTURED" || exit 5
  [[ -z "${MIRROR_READER:-}" ]] || chown "$MIRROR_READER" "$CAPTURED"
  bash tests/e2e/bd-019.03.sh prepare
  reader cat "$CAPTURED/first/mvc0.json" | python3 -I -c 'import hashlib, json, pathlib, sys
folder, manifest = pathlib.Path(sys.argv[1]), sys.stdin.buffer.read()
(folder / "captured.json").write_bytes(manifest)
(folder / "captured.json").chmod(0o644)
inputs = folder / "inputs.json"
digests = json.loads(inputs.read_text()) | {"captured.json": hashlib.sha256(manifest).hexdigest()}
inputs.write_text(json.dumps(digests, indent=1) + "\n")' "$BATTERY_ARCHIVES"
  files="$(python3 -I -c 'import sys, tomllib
sources = tomllib.load(open(sys.argv[1], "rb"))["captured"]["sources"]
print(",".join(f"quarantine-{name}" for name in sources))' "$CASES")"
  exec bash tests/e2e/lib/battery.sh run gate-data-03 data_03_case \
    "adopt,import,$files,perturb,pennsylvania,virginia,oklahoma,corpus-build" bash tests/e2e/bd-019.03.sh
fi

reader python3 -I - "$1" "$BATTERY_PINS" "$MIRROR_DIR" "$CAPTURED" "$BATTERY_ARCHIVES/captured.json" "$CASES" <<'PY'
import hashlib
import json
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import Path

step, programs, mirror, work, evidence, cases = sys.argv[1], *map(Path, sys.argv[2:])
given = tomllib.loads(cases.read_text())["captured"]
sources = given["sources"]
selections = Path("ingest/crates/fquarry-ingest/tests/fixtures").absolute()


def expect(holds, *found):
    if not holds:
        sys.exit(f"{step}: {found}")


def run(program, *words, env=None):
    """The answer of a shipped program, which has to end with 0."""
    ended = subprocess.run([programs / program, *words], env=env or {}, capture_output=True, text=True)
    expect(ended.returncode == 0, words[:3], ended.returncode, (ended.stdout + ended.stderr)[-800:])
    return json.loads(ended.stdout)


def captured(digest):
    """The path of an object of the mirror, after a check of its bytes."""
    path = mirror / "cas/sha256" / digest[:2] / digest
    expect(hashlib.sha256(path.read_bytes()).hexdigest() == digest, path)
    return path


def admitted(receipt):
    """The capture that a receipt of the mirror admits, or None for a failure."""
    outcome = json.loads(captured(receipt).read_text())["outcome"]
    return outcome.get("Live") or outcome.get("ArchivedSubstitute", {}).get("archive")


def adopt(store):
    store.parent.mkdir()
    for source, row in sources.items():
        kind, name = row.get("table", (None, None))
        table = [f"--{kind}-json", (selections / f"{name}.json").read_text()] if kind else []
        run("fquarry-ingest", "adopt", "--mirror-dir", mirror, "--store", store, "--source", source, "--receipt",
            row["receipt"], *table)


def build(folder):
    run("fquarry-ingest", "stage", "--store", folder / "store", "--out", folder / "stage")
    return run("fquarry", "corpus", "build", "--tier", "mvc-0", "--real-only", "--out", folder / "mvc0.json",
               "--json")["data"]


def adopted(source, folder="first"):
    [record] = (work / folder / "store/adoptions" / source).glob("*.json")
    return json.loads(record.read_text())


def rows(source):
    """What the adoption says of its table, and the stored rows, each as a dict of its cells."""
    record = adopted(source)
    header, *lines = map(json.loads, (work / "first/store/rows" / record["rows_sha256"]).read_text().splitlines())
    names = [column["name"] for column in header["columns"]]
    return record["summary"], [dict(zip(names, line[2:], strict=True)) for line in lines]


said = dict.fromkeys(("source_id", "dialect_id", "rows_in", "rows_accepted", "rows_quarantined", "rows_excluded",
                      "rows_dropped", "content_sha256", "manifest_sha256"))
if step == "prepare":
    adopt(work / "first/store")
    build(work / "first")
    sys.exit()
elif step == "adopt":
    adopt(work / "second/store")
    for source, row in sources.items():
        record = adopted(source, "second")
        expect(record == adopted(source), source, "another record")
        capture = admitted(row["receipt"])
        expect(capture, source, "the receipt admits nothing")
        for kind, digest, used in (("objects", capture["content_sha256"], record["request"]["content_sha256"]),
                                   ("terms", capture["terms_sha256"], record["terms_sha256"])):
            stored = (work / "second/store" / kind / digest).read_bytes()
            expect(digest == used == hashlib.sha256(stored).hexdigest(), source, kind)
    said["adopted"] = len(sources)
elif step == "import":
    found = run("fquarry-ingest", "import", "--mirror-dir", mirror, "--store", work / "imported", "--run", given["run"])
    receipts = json.loads(captured(given["run"]).read_text())["receipts"]
    captures = [(row["source_id"], admitted(row["receipt"])) for row in receipts]
    expect(found["without_file"] == [source for source, capture in captures if not capture], found["without_file"])
    files = [(source, capture["content_sha256"], capture["terms_sha256"]) for source, capture in captures if capture]
    imported = [(row["source_id"], row["content_sha256"], row["terms_sha256"]) for row in found["imported"]]
    expect(imported == files, imported)
    for kind, digests in (("objects", {row[1] for row in files}), ("terms", {row[2] for row in files})):
        stored = {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                  for path in (work / "imported" / kind).iterdir()}
        expect(stored == {digest: digest for digest in digests}, kind, sorted(digests ^ stored.keys()))
    said |= {"imported": len(files), "without_file": len(captures) - len(files)}
elif step.startswith("quarantine-"):
    source = step.removeprefix("quarantine-")
    row, record = sources[source], adopted(source)
    content = record["request"]["content_sha256"]
    kind, name = row.get("table", (None, None))
    data = run("fquarry", "data", "quarantine", "--file", captured(content), "--dialect", row["dialect"], "--source",
               source, "--worker-bin", programs / "fquarry-ingest", "--emit-report", "--check-pii", "--json",
               *([f"--{kind}", selections / f"{name}.json"] if kind else []))["data"]
    report, (accepted, excluded) = data["report"], row["rows"]
    counts = {"rows_in": accepted + excluded, "rows_accepted": accepted, "rows_quarantined": 0,
              "rows_excluded": excluded, "rows_dropped": 0, "duplicate_candidates_flagged": row.get("twins", 0),
              "pii_tokens_detected": 0}
    expect(counts.items() <= report.items(), report)
    expect(data["suppressed_cells_count"] == row.get("withheld", 0), data["suppressed_cells_count"])
    expect(report == record["summary"]["report"], "not the report that the corpus has")
    [dialect] = [each for each in tomllib.loads(Path("registries/dialects.toml").read_text())["dialects"]
                 if each["dialect_id"] == row["dialect"]]
    expect(data["unit_native"] == dialect["unit_native"], data["unit_native"])
    expect(data["content_digest"] == content, "another file")
    said |= {name: report[name] for name in said if name in report} | {"content_sha256": content}
elif step == "perturb":
    manifests = work / "perturb/manifests"
    manifests.mkdir(parents=True)
    (manifests / "mvc-0.json").write_bytes(evidence.read_bytes())
    data = run("fquarry", "data", "verify", "--corpus", "mvc-0", "--perturb-check", "--json",
               env={"FQUARRY_STAGING_DIR": work / "perturb", "FQUARRY_CAS_DIR": work / "first/store"})["data"]
    # A file and its terms for each source.
    expect((data["source_count"], data["verified_cas_blobs"]) == (len(sources), 2 * len(sources)), data)
    for change in ("one_byte_tamper", "missing_blob"):
        found = [data["perturb_controls"][f"{change}_{what}"] for what in ("refusal", "exit")]
        expect(found == ["FQUARRY-REF-267", 8], change, found)
    said["manifest_sha256"] = data["manifest_sha256"]
elif step == "pennsylvania":
    summary, permits = rows("pa.dep_im")
    tables, tons = summary["workbook"]["repeated_tables"], sources["pa.dep_im"]["tons"]
    found = {"rows": sum(row["PRODUCTION_TONS"] for row in permits), "printed": int(tables["printed_grand_total"])}
    expect(found == tons, found)
    # The whole difference is in the subtotal of one county.
    short = [int(table["row_sum"]) - int(table["subtotal"]["printed"]) for table in tables["tables"]]
    expect([each for each in short if each] == [tons["rows"] - tons["printed"]], short)
    # "Total" in the name of a company makes no total of its row.
    slag = [row["MINE_NAME"] for row in permits if row["OPERATOR_NAME"] == "Total Recycling Corp"]
    expect(slag == ["Fullerton Slag Bank"], slag)
    # Twins stay two rows, and nobody has decided whether they are one quarry.
    twins = [row["MINE_NAME"] for row in permits if (row["PRODUCTION_TONS"], row["HOURS"]) == (193414, 9761)]
    expect(sorted(twins) == ["Gettysburg Quarry", "Gettysburg Quarry North"], twins)
    # An idle permit has none: all of those look alike.
    alike = Counter((row["PRODUCTION_TONS"], row["HOURS"], (row["MINERAL"] or "").lower()) for row in permits
                    if row["PRODUCTION_TONS"] and row["HOURS"])
    found = sum(each for each in alike.values() if each > 1)
    expect(found == sources["pa.dep_im"]["twins"], found)
    said |= {"source_id": "pa.dep_im", "rows_accepted": len(permits), "tons": tons, "twins": found}
elif step == "virginia":
    _, permits = rows("va.dmm")
    tons = sum(row["SOURCE_TONS"] for row in permits)
    expect(tons == sources["va.dmm"]["tons"]["rows"], tons)
    expect(len({row["PERMIT_NO"] for row in permits}) == len(permits) == 422, len(permits))
    said |= {"source_id": "va.dmm", "rows_accepted": len(permits), "tons": {"rows": tons}}
elif step == "oklahoma":
    # One figure for each mineral. The printed total is no row of its own, and the document names no permit.
    summary, minerals = rows("ok.dom")
    [total] = summary["pdf_table"]["margins"]["lines"]
    found = {"rows": sum(row["TONS"] for row in minerals), "printed": int(total["printed_total"])}
    expect(found == sources["ok.dom"]["tons"] and total["verdict"] == "match", found, total)
    said |= {"source_id": "ok.dom", "rows_accepted": len(minerals), "tons": found}
elif step == "corpus-build":
    built = build(work / "second")
    text = (work / "second/mvc0.json").read_bytes()
    expect(text == evidence.read_bytes(), "the second store gives another manifest")
    manifest = json.loads(text)
    expect([row["source_id"] for row in manifest["sources"]] == sorted(sources), "other sources")
    expect({row["origin"] for row in manifest["sources"]} == {"RealPublicCapture"}, "something is not a capture")
    expect(built["real_only"] and manifest["synthetic"] is False, built)
    split = {side: sorted(manifest[f"{side}_nodes"]) for side in ("calibration", "holdout")}
    expect(split == given["split"], split)
    said |= {"manifest_sha256": manifest["manifest_sha256"], "notice_bundle_sha256": manifest["notice_bundle_sha256"],
             "grants_digest": manifest["grants_digest"]}
else:
    sys.exit(f"unknown step {step}")
print(json.dumps(said))
PY
