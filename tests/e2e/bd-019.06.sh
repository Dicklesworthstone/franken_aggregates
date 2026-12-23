#!/usr/bin/env bash
# BD-019.06 e2e: tables on the pages of a PDF, read by the pinned extractor and checked against their printed
# totals, through `fquarry data quarantine` and the real ingest worker. `xtask e2e-log run` executes each command
# and records what it observed.
#
#   bd-019.06.sh                 small PDFs with invented figures, built here. Needs root, because one step shows
#                                the worker another extractor through a private mount.
#   bd-019.06.sh captured STORE  the captured documents in the mirror's store (`…/cas/sha256`). Run it as a user
#                                that may read the mirror. The log holds digests, counts and printed totals, and no
#                                name, code or rating.
#
# Needs the pinned extractor of registries/dialects.toml, and prebuilt binaries of one commit as absolute paths. It
# starts no build:
#   XTASK_BIN, FQUARRY_BIN, FQUARRY_INGEST_BIN
# This is a producer's own check (`PassSelfVerified`), never a gate `Pass`: the bead's `bundle` and `verify`
# steps need the independent verifier and are not here yet.
# Exit 0: every step matched. 5: the script could not start. 8: a step differed.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.06: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
ROSTERS="$REPO_ROOT/crates/fquarry-cli/tests/fixtures"
MODE="${1:-synthetic}"
case "$MODE:$#" in
  synthetic:0 | synthetic:1) ROSTER="$ROSTERS/bd019_06_roster.json" ;;
  captured:2) ROSTER="$ROSTERS/bd019_06_captured_roster.json" ;;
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
if [[ "$MODE" == synthetic && "$(id -u)" != 0 ]]; then
  echo "bd-019.06: the wrong-digest step needs root for its private mount" >&2
  exit 5
fi
RUN_ID="${RUN_ID:-bd-019.06-$MODE-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01906_OUT_DIR:-$REPO_ROOT/out/bd-019.06/$RUN_ID}"
LOG="$OUT/steps.jsonl"
[[ ! -e "$OUT" ]] || { echo "bd-019.06: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/work" || exit 5
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json"

# Runs before the command of a step. Empty, or the private mount of the wrong-digest step.
BEFORE=()
step() { # <name> <expected exit> <pdf> <selection> <dialect> <source> [e2e-log options...]
  local name="$1" want="$2" file="$3" table="$4" dialect="$5" source="$6"
  shift 6
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$want" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "file=$file" --input "selection=$table" --input dialects=registries/dialects.toml "$@" -- \
    ${BEFORE[@]+"${BEFORE[@]}"} \
    "$FQUARRY_BIN" data quarantine --file "$file" --pdf-table "$table" --worker-bin "$FQUARRY_INGEST_BIN" \
    --dialect "$dialect" --source "$source" --emit-report --check-pii --json || {
    echo "bd-019.06: $name differed" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
}
FOUND=/data/ingest_worker/pdf_table
READ=(--detail-from-stdout content_sha256=/data/content_digest --detail-from-stdout rows_in=/data/report/rows_in
  --detail-from-stdout rows_dropped=/data/report/rows_dropped --detail-from-stdout "extractor=$FOUND/extractor"
  --detail-from-stdout "text_sha256=$FOUND/text_sha256" --detail-from-stdout "margins=$FOUND/margins/evidence")

if [[ "$MODE" == captured ]]; then
  STORE="$2"
  FIXTURES="$REPO_ROOT/ingest/crates/fquarry-ingest/tests/fixtures"
  OK=370d0d6172cc1f12721e9de00056e18322cfbf52fcdf9233b95fb1ebcc12606b
  BRSQC=67a9735a30b9f03ac273d2e431181e307629abb119e46d1d1d3709016191d1ba
  CRSQC=79906cfa38dd08e720fa33b24f136d94cf06de83aa0c4c27982ac69b539fb58f
  USGS=22cb8b972f4fab7d356cace493dd1280574a0b5d48e7d045861442721616db68
  TXDOT=txdot_rsqc_pdf_v1
  step ok-dom-2025 0 "$STORE/${OK:0:2}/$OK" "$FIXTURES/ok_dom_2025_table.json" ok_dom_pdf_v1 ok.dom "${READ[@]}"
  step usgs-table-2 0 "$STORE/${USGS:0:2}/$USGS" "$FIXTURES/usgs_mis_2026q2_table_2.json" \
    usgs_mis_pdf_v1 usgs.mis_conagg "${READ[@]}"
  for table in tables_1_9 table_10 table_11; do
    step "brsqc-${table//_/-}" 0 "$STORE/${BRSQC:0:2}/$BRSQC" "$FIXTURES/txdot_brsqc_2026_$table.json" \
      "$TXDOT" txdot.brsqc "${READ[@]}"
  done
  step crsqc 0 "$STORE/${CRSQC:0:2}/$CRSQC" "$FIXTURES/txdot_crsqc_2026_table.json" "$TXDOT" txdot.crsqc "${READ[@]}"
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
  exit 0
fi

python3 -I - "$OUT/work" <<'PY'
import json
import pathlib
import sys

work = pathlib.Path(sys.argv[1])


def pdf(name, *pages):
    """A PDF whose pages hold (left, top, text) in ten-point type. Every letter is five points wide."""
    widths = " ".join(["500"] * 95)
    kids = " ".join(f"{4 + 2 * index} 0 R" for index in range(len(pages)))
    objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        f"<< /Type /Pages /Kids [{kids}] /Count {len(pages)} >>",
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding "
        f"/FirstChar 32 /LastChar 126 /Widths [{widths}] >>",
    ]
    for index, words in enumerate(pages):
        shown = "".join(
            "BT /F1 10 Tf 1 0 0 1 %d %d Tm (%s) Tj ET\n"
            % (left, 792 - top, text.replace("(", r"\(").replace(")", r"\)"))
            for left, top, text in words
        )
        objects.append(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R >> >> "
            f"/Contents {5 + 2 * index} 0 R >>"
        )
        objects.append(f"<< /Length {len(shown)} >>\nstream\n{shown}endstream")
    body = "%PDF-1.4\n"
    offsets = []
    for number, content in enumerate(objects, 1):
        offsets.append(len(body))
        body += f"{number} 0 obj\n{content}\nendobj\n"
    table = "".join(f"{offset:010d} 00000 n \n" for offset in offsets)
    size = len(objects) + 1
    body += f"xref\n0 {size}\n0000000000 65535 f \n{table}trailer\n<< /Size {size} /Root 1 0 R >>\n"
    (work / f"{name}.pdf").write_bytes((body + f"startxref\n{body.index('xref')}\n%%EOF\n").encode("ascii"))


def page(rows, heading="Invented tonnage by quarter"):
    words = [(40, 60, heading), (40, 80, "Mineral First Second Third Total")]
    for index, row in enumerate(rows):
        words += [(at, 100 + 12 * index, cell) for at, cell in zip((40, 200, 260, 320, 380), row)]
    return words + [(40, 100 + 12 * len(rows), "* All figures are invented.")]


# The rows (1,2,3), (4,5,6) and (7,8,9) add up to 6, 15 and 24, and the columns to 12, 15 and 18.
right = [
    ("Invented stone", "1", "2", "3", "6"),
    ("Invented sand", "4", "5", "6", "15"),
    ("Invented clay", "7", "8", "9", "24"),
    ("Total", "12", "15", "18", "45"),
]
pdf("margins-ok", page(right))
pdf("one-cell-error", page([right[0], ("Invented sand", "4", "6", "6", "15"), *right[2:]]))
pdf("no-margins", page(right[:3]))
pdf("no-heading", page(right, heading="Another table"))
# 15,331 less 4,091 and 6,133 is 5,107, which the page withholds.
withheld = [
    ("Invented stone", "1,037", "2,053", "3,079", "6,169"),
    ("Invented sand", "4,091", "W", "6,133", "15,331"),
    ("Invented clay", "7,151", "8,167", "9,187", "24,505"),
    ("Total", "12,279", "15,327", "18,399", "46,005"),
]
pdf("withheld", page(withheld))
names = ("FIRST", "SECOND", "THIRD", "TONS")
columns = [{"left": 0, "right": 19000, "content": "label", "output_header": "MINERAL"}]
for index, name in enumerate(names):
    left = 19000 + 6000 * index
    columns.append({"left": left, "right": left + 6000, "content": "integer", "output_header": name})
selection = {
    "first_page": 1,
    "last_page": 1,
    "heading": "Invented tonnage",
    "header_end": "Mineral First",
    "ends": ["* All figures"],
    "columns": columns,
    "row_column": "TONS",
    "row_tolerance": 400,
}
(work / "no-totals.json").write_text(json.dumps(selection))
selection["totals"] = {
    "row": {"addends": names[:3], "total": "TONS"},
    "column": {"label": "Total", "columns": names},
    "rounding": "exact",
}
(work / "totals.json").write_text(json.dumps(selection))


# A catalog over two pages: names on two lines, codes, a project flag and cells without a figure.
def catalog(number, rows):
    words = [(40, 60, f"Table {number}. Invented ratings"), (40, 80, "Pit Producer Material Rating")]
    for index, (name, *cells) in enumerate(rows):
        top = 110 + 30 * index
        words += [(40, top - 6, name), (40, top + 6, "Pit")]
        words += [(at, top, cell) for at, cell in zip((200, 260, 320), cells)]
    return words + [(40, 300, "* means that somebody else measured it")]


pdf(
    "extract",
    catalog(1, [("Invented North", "0012345", "018,019", "31 *"), ("Invented South", "012345", "018", "7")]),
    catalog(2, [("Invented West", "0012346", "041", "-")]),
)
ratings = {
    "first_page": 1,
    "last_page": 2,
    "heading": "Table {n}. Invented ratings",
    "first_number": 1,
    "header_end": "Pit Producer",
    "ends": ["* means"],
    "columns": [
        {"left": 0, "right": 19000, "content": "not_extracted"},
        {"left": 19000, "right": 25000, "content": "code", "output_header": "PRODUCER_CODE"},
        {"left": 25000, "right": 31000, "content": "code", "output_header": "MATERIAL_CODE"},
        {"left": 31000, "right": 37000, "content": "integer", "output_header": "RSLA"},
    ],
    "row_column": "PRODUCER_CODE",
    "row_tolerance": 400,
    "no_figure": ["-"],
    "flag": "*",
}
(work / "catalog.json").write_text(json.dumps(ratings))
PY

PDFS="$OUT/work"
OKLAHOMA=(ok_dom_pdf_v1 ok.dom)
step extract 0 "$PDFS/extract.pdf" "$PDFS/catalog.json" txdot_rsqc_pdf_v1 txdot.crsqc "${READ[@]}"
step margins-ok 0 "$PDFS/margins-ok.pdf" "$PDFS/totals.json" "${OKLAHOMA[@]}" "${READ[@]}"
step one-cell-error 8 "$PDFS/one-cell-error.pdf" "$PDFS/totals.json" "${OKLAHOMA[@]}" \
  --expect-refusal FQUARRY-REF-261 --detail-from-stdout reason=/refusal/reason \
  --detail-from-stdout suspect=/data/pdf_table_margins/suspect
step no-margins 0 "$PDFS/no-margins.pdf" "$PDFS/no-totals.json" "${OKLAHOMA[@]}" "${READ[@]}"
step withheld 0 "$PDFS/withheld.pdf" "$PDFS/totals.json" "${OKLAHOMA[@]}" "${READ[@]}"
step no-heading 8 "$PDFS/no-heading.pdf" "$PDFS/totals.json" "${OKLAHOMA[@]}" \
  --expect-refusal FQUARRY-REF-261 --detail-from-stdout reason=/refusal/reason
# Only this command sees another program at the pinned path. The host's file does not change.
# shellcheck disable=SC2016
BEFORE=(/usr/bin/unshare --mount --propagation private /bin/sh -c
  'mount --bind /bin/true /usr/bin/pdftotext && exec "$@"' private-mount)
step wrong-digest 8 "$PDFS/margins-ok.pdf" "$PDFS/totals.json" "${OKLAHOMA[@]}" \
  --expect-refusal FQUARRY-REF-232 --detail-from-stdout reason=/refusal/reason
"$XTASK_BIN" e2e-log check "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --require-observed >"$OUT/summary.json"

# Known answers, worked out by hand from the rows above.
python3 -I - "$OUT" <<'PY' || exit 8
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])


def output(step):
    return json.loads((out / f"{step}.json").read_text())


def accepted(step, rows, excluded):
    data = output(step)["data"]
    report = data["report"]
    counts = [report[f"rows_{name}"] for name in ("in", "accepted", "excluded", "quarantined", "dropped")]
    assert counts == [rows + excluded, rows, excluded, 0, 0], (step, counts)
    return data, data["ingest_worker"]["pdf_table"]


_, found = accepted("extract", 3, 0)
assert found["rows_per_page"] == [2, 1] and found["words_not_extracted"] == 9, found
assert found["columns"][2] == {"column": "RSLA", "printed": 2, "withheld": 0, "no_figure": 1}, found

data, found = accepted("margins-ok", 3, 1)
assert data["accepted_tons_sum"] == "45"
margins = found["margins"]
assert margins["evidence"] == "crossed" and len(margins["lines"]) == 8, margins
assert {(line["verdict"], line["difference"]) for line in margins["lines"]} == {("match", "0")}, margins

refused = output("one-cell-error")
assert refused["refusal"]["reason"] == "pdf_totals_mismatch"
assert list(refused["data"]) == ["pdf_table_margins"], refused["data"]
margins = refused["data"]["pdf_table_margins"]
wrong = [line["line"] for line in margins["lines"] if line["verdict"] != "match"]
assert wrong == [{"row": 2}, {"column": "SECOND"}], margins
assert margins["suspect"] == {"row": 2, "column": "SECOND"}, margins

data, found = accepted("no-margins", 3, 0)
assert data["accepted_tons_sum"] == "45"
assert found["margins"] == {"evidence": "no_margin_evidence", "lines": []}, found

data, found = accepted("withheld", 3, 1)
assert data["suppressed_cells_count"] == 1
hidden = [line["line"] for line in found["margins"]["lines"] if line["verdict"] == "suppressed_in_margin"]
assert hidden == [{"row": 2}, {"column": "SECOND"}], found
assert not any("difference" in line for line in found["margins"]["lines"]), found


def numbers(value):
    """Every string and number in the output, without digests and their pieces."""
    if isinstance(value, dict):
        return [found for item in value.values() for found in numbers(item)]
    if isinstance(value, list):
        return [found for item in value for found in numbers(item)]
    return [str(value).replace(",", "").lstrip("-")]


assert "15331" in numbers(output("withheld")) and "5107" not in numbers(output("withheld"))
records = [json.loads(line) for line in (out / "steps.jsonl").read_text().splitlines()]
assert "withheld" in numbers(records) and "5107" not in numbers(records)
assert "5107" not in numbers((out / "withheld.err").read_text().split())
for step, reason in (("no-heading", "pdf_heading_not_found_once"), ("wrong-digest", "pdf_extractor_digest_mismatch")):
    refused = output(step)
    assert refused["refusal"]["reason"] == reason and refused.get("data") is None, (step, refused)
PY
echo "bd-019.06: every step matched; step log: $LOG"
