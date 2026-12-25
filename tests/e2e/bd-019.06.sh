#!/usr/bin/env bash
# BD-019.06 e2e: tables on the pages of a PDF, read by the pinned extractor and checked against their printed
# totals, through `fquarry data quarantine` and the real ingest worker.
#
#   bd-019.06.sh                 small PDFs with made-up figures. The steps `extract` to `wrong-digest` belong to the
#                                stage gate-data-03-readers, so this runs it: see bd-019.04.sh
#   bd-019.06.sh captured STORE  the captured documents in the mirror's store (`…/cas/sha256`). Run it as a user
#                                that may read the mirror. The log holds digests, counts and printed totals, and no
#                                name, code or rating.
#
# Both need the pinned extractor of registries/dialects.toml. The captured documents also need prebuilt binaries of one
# commit as absolute paths:
#   XTASK_BIN, FQUARRY_BIN, FQUARRY_INGEST_BIN
# `xtask e2e-log run` executes each command and records what it observed. That run is a producer's own check
# (`PassSelfVerified`), never a gate `Pass`.
# Exit 0: every step matched. 5: the script could not start. 8: a step differed.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
MODE="${1:-synthetic}"
case "$MODE:$#" in
  synthetic:0 | synthetic:1 | captured:2) ;;
  *) echo "usage: bd-019.06.sh [synthetic | captured STORE]" >&2; exit 5 ;;
esac
# Every step depends on the pinned files, so a host with others cannot run this.
python3 -I - registries/dialects.toml <<'PY' || exit 5
import hashlib
import pathlib
import sys
import tomllib

pin = tomllib.loads(pathlib.Path(sys.argv[1]).read_text())["pdf_extractor"]
for part in ("program", "library"):
    path = pathlib.Path(pin[part])
    found = hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else "nothing"
    if found != pin[f"{part}_sha256"]:
        sys.exit(f"bd-019.06: {path} is not the pinned {part} of {pin['version']}: found {found}")
PY
if [[ "$MODE" == synthetic ]]; then
  export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.06-$(date -u +%Y%m%dT%H%M%SZ)}"
  exec bash tests/e2e/bd-019.04.sh
fi
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.06: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
STORE="$2"
ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_06_captured_roster.json"
RUN_ID="${RUN_ID:-bd-019.06-captured-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01906_OUT_DIR:-$REPO_ROOT/out/bd-019.06/$RUN_ID}"
LOG="$OUT/steps.jsonl"
[[ ! -e "$OUT" ]] || { echo "bd-019.06: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json" || exit 8

FOUND=/data/ingest_worker/pdf_table
FIXTURES="$REPO_ROOT/ingest/crates/fquarry-ingest/tests/fixtures"
step() { # <name> <SHA-256 of the document> <selection> <dialect> <source>
  local name="$1" file="$STORE/${2:0:2}/$2" table="$FIXTURES/$3.json" dialect="$4" source="$5"
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit 0 --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "file=$file" --input "selection=$table" --input dialects=registries/dialects.toml \
    --detail-from-stdout content_sha256=/data/content_digest --detail-from-stdout rows_in=/data/report/rows_in \
    --detail-from-stdout rows_dropped=/data/report/rows_dropped --detail-from-stdout "extractor=$FOUND/extractor" \
    --detail-from-stdout "text_sha256=$FOUND/text_sha256" --detail-from-stdout "margins=$FOUND/margins/evidence" -- \
    "$FQUARRY_BIN" data quarantine --file "$file" --pdf-table "$table" --worker-bin "$FQUARRY_INGEST_BIN" \
    --dialect "$dialect" --source "$source" --emit-report --check-pii --json || {
    echo "bd-019.06: $name differed" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
}
OK=370d0d6172cc1f12721e9de00056e18322cfbf52fcdf9233b95fb1ebcc12606b
BRSQC=67a9735a30b9f03ac273d2e431181e307629abb119e46d1d1d3709016191d1ba
CRSQC=79906cfa38dd08e720fa33b24f136d94cf06de83aa0c4c27982ac69b539fb58f
USGS=22cb8b972f4fab7d356cace493dd1280574a0b5d48e7d045861442721616db68
step ok-dom-2025 "$OK" ok_dom_2025_table ok_dom_pdf_v1 ok.dom
step usgs-table-2 "$USGS" usgs_mis_2026q2_table_2 usgs_mis_pdf_v1 usgs.mis_conagg
for table in tables_1_9 table_10 table_11; do
  step "brsqc-${table//_/-}" "$BRSQC" "txdot_brsqc_2026_$table" txdot_rsqc_pdf_v1 txdot.brsqc
done
step crsqc "$CRSQC" txdot_crsqc_2026_table txdot_rsqc_pdf_v1 txdot.crsqc
"$XTASK_BIN" e2e-log check "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --require-observed >"$OUT/summary.json"

# Expected values were measured on the captured files with a separate Python reader of the extractor's output.
python3 -I - "$OUT" "$OK" "$USGS" "$BRSQC" "$CRSQC" <<'PY' || exit 8
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])
ok, usgs, brsqc, crsqc = sys.argv[2:]


def table(step, digest, rows, excluded=0):
    data = json.loads((out / f"{step}.json").read_text())["data"]
    assert data["content_digest"] == digest, step
    report = data["report"]
    counts = [report[f"rows_{name}"] for name in ("in", "accepted", "excluded", "quarantined", "dropped")]
    assert counts == [rows + excluded, rows, excluded, 0, 0], (step, counts)
    found = data["ingest_worker"]["pdf_table"]
    assert found["document_sha256"] == digest and found["extractor"]["version"] == "poppler-26.01.0", step
    return data, found


def verdicts(found):
    counts = {}
    for line in found["margins"]["lines"]:
        counts[line["verdict"]] = counts.get(line["verdict"], 0) + 1
    return counts


# Eleven products and no counties. The page prints one ton less than they add up to.
data, found = table("ok-dom-2025", ok, 11, 1)
assert data["accepted_tons_sum"] == "89110303"
assert found["margins"]["lines"] == [
    {
        "line": {"column": "TONS"},
        "verdict": "match",
        "printed_total": "89110302",
        "difference": "1",
        "allowance": "6",
    }
], found["margins"]

# 43 states with a figure for the second quarter of 2026, three withheld and four not surveyed.
data, found = table("usgs-table-2", usgs, 50, 1)
assert data["suppressed_cells_count"] == 30
quarter = [count for count in found["columns"] if count["column"] == "QTY_2026_Q2"]
assert quarter == [{"column": "QTY_2026_Q2", "printed": 43, "withheld": 3, "no_figure": 4}], quarter
assert verdicts(found) == {"match": 44, "no_figure": 4, "suppressed_in_margin": 11}, verdicts(found)
assert not any("difference" in line for line in found["margins"]["lines"])

for step, rows, pages in (
    ("brsqc-tables-1-9", 122, [14, 13, 14, 14, 14, 14, 14, 14, 11]),
    ("brsqc-table-10", 3, [3]),
    ("brsqc-table-11", 2, [2]),
    ("crsqc", 205, [7, 13, 13, 13, 12, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 4]),
):
    _, found = table(step, crsqc if step == "crsqc" else brsqc, rows)
    assert found["rows_per_page"] == pages, (step, found["rows_per_page"])
    assert found["margins"] == {"evidence": "no_margin_evidence", "lines": []}, step
missing = {count["column"]: count["no_figure"] for count in found["columns"]}
expected = {"RSLA": 55, "RSSM": 55, "RSMD": 55, "CA_RSAI": 55, "COTE_RAW": 60, "FA_RSAI": 35}
assert missing == {"PRODUCER_CODE": 0, "MATERIAL_CODE": 0} | expected, missing
PY
echo "bd-019.06: all four captured documents matched; step log: $LOG"
