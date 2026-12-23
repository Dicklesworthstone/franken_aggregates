#!/usr/bin/env bash
# BD-019.05 e2e: workbooks with one table per county, each checked against its printed subtotal, through
# `fquarry data quarantine` and the real ingest worker. `xtask e2e-log run` executes each command and records
# what it observed.
#
#   bd-019.05.sh                          synthetic workbooks, built here
#   bd-019.05.sh captured PA.xlsx VA.xls  the captured state files. Run it as a user that may read the mirror. The
#                                         log holds digests, counts and totals, and no name or permit.
#
# Needs prebuilt binaries of one commit, as absolute paths, and starts no build:
#   XTASK_BIN, FQUARRY_BIN, FQUARRY_INGEST_BIN
# This is a producer's own check (`PassSelfVerified`), never a gate `Pass`: the bead's `bundle` and `verify`
# steps need the independent verifier and are not here yet.
# Exit 0: every step matched. 5: the script could not start. 8: a step differed.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.05: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
MODE="${1:-synthetic}"
case "$MODE:$#" in
  synthetic:0 | synthetic:1) ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_05_roster.json" ;;
  captured:3) ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_05_captured_roster.json" ;;
  *) echo "usage: bd-019.05.sh [synthetic | captured PA.xlsx VA.xls]" >&2; exit 5 ;;
esac
RUN_ID="${RUN_ID:-bd-019.05-$MODE-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01905_OUT_DIR:-$REPO_ROOT/out/bd-019.05/$RUN_ID}"
LOG="$OUT/steps.jsonl"
[[ ! -e "$OUT" ]] || { echo "bd-019.05: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/work" || exit 5
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json"

step() { # <name> <expected exit> <workbook> <selection> <dialect> <source> [e2e-log options...]
  local name="$1" want="$2" file="$3" table="$4" dialect="$5" source="$6"
  shift 6
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$want" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "file=$file" --input "selection=$table" --input dialects=registries/dialects.toml "$@" -- \
    "$FQUARRY_BIN" data quarantine --file "$file" --workbook-table "$table" --worker-bin "$FQUARRY_INGEST_BIN" \
    --dialect "$dialect" --source "$source" --emit-report --check-pii --json || {
    echo "bd-019.05: $name differed" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
}
PA=(pa_dep_im_xlsx_v1 pa.dep_im)
FOUND=/data/ingest_worker/workbook/repeated_tables
SUMS=(--detail-from-stdout accepted_tons_sum=/data/accepted_tons_sum --detail-from-stdout rows_in=/data/report/rows_in)
BOUND=(--detail-from-stdout content_sha256=/data/content_digest --detail-from-stdout rows_dropped=/data/report/rows_dropped)

if [[ "$MODE" == captured ]]; then
  FIXTURES="$REPO_ROOT/ingest/crates/fquarry-ingest/tests/fixtures"
  step pa-dep-2025 0 "$2" "$FIXTURES/pa_dep_im_2025_tables.json" "${PA[@]}" "${SUMS[@]}" "${BOUND[@]}" \
    --detail-from-stdout "tables=$FOUND/tables" --detail-from-stdout "printed_total=$FOUND/printed_grand_total" \
    --detail-from-stdout duplicate_candidates=/data/report/duplicate_candidates_flagged
  step va-dmm-2025 0 "$3" "$FIXTURES/va_dmm_2025_table.json" va_dmm_xls_biff8_v1 va.dmm "${SUMS[@]}" "${BOUND[@]}"
  "$XTASK_BIN" e2e-log check "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --require-observed >"$OUT/summary.json"

  # Expected values were measured on the captured files with a separate Python reader, before this code ran.
  python3 -I - "$OUT" <<'PY' || exit 8
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])
pa = json.loads((out / "pa-dep-2025.json").read_text())["data"]
assert pa["content_digest"] == "c7a432e2ed1ed0cfebba9e4f911e1bfd1b7286864e21c4656f7b1e30df915504"
report = pa["report"]
assert (report["rows_in"], report["rows_accepted"], report["rows_dropped"]) == (898, 898, 0), report
assert pa["accepted_tons_sum"] == "103947203"
found = pa["ingest_worker"]["workbook"]["repeated_tables"]
assert len(found["tables"]) == 66 and found["printed_grand_total"] == "103945203"
wrong = [table for table in found["tables"] if table["subtotal"]["difference"] != "0"]
# The table under the title in row 972, "Potter County". Its formula leaves out the last permit.
assert wrong == [
    {
        "header_row": 974,
        "data_rows": 8,
        "row_sum": "128800",
        "subtotal": {"row": 983, "printed": "126800", "difference": "2000", "formula_rows": [976, 982]},
    }
], wrong

va = json.loads((out / "va-dmm-2025.json").read_text())["data"]
assert va["content_digest"] == "f8104dc3c136a990c858794c68f67155a1a3ce8651f1e35b2f9359ac02c2f7c8"
report = va["report"]
assert (report["rows_in"], report["rows_accepted"], report["rows_dropped"]) == (422, 422, 0), report
assert va["accepted_tons_sum"] == "68927119"
PY
  echo "bd-019.05: both captured files matched; step log: $LOG"
  exit 0
fi

python3 -I - "$OUT/work" <<'PY'
import json
import pathlib
import sys
import zipfile

work = pathlib.Path(sys.argv[1])
MAIN = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
PACKAGE = "http://schemas.openxmlformats.org/package/2006"
OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
TYPE = "application/vnd.openxmlformats-officedocument.spreadsheetml"
HEADER = ("Company", "Permit", "Production")


def cell(at, value):
    if isinstance(value, tuple):
        return f'<c r="{at}"><f>{value[0]}</f><v>{value[1]}</v></c>'
    if isinstance(value, int):
        return f'<c r="{at}"><v>{value}</v></c>'
    return f'<c r="{at}" t="inlineStr"><is><t>{value}</t></is></c>'


def workbook(name, rows):
    body = "".join(
        f'<row r="{number}">'
        + "".join(cell(f"{'ABC'[i]}{number}", value) for i, value in enumerate(row) if value is not None)
        + "</row>"
        for number, row in rows.items()
    )
    parts = {
        "[Content_Types].xml": f'<Types xmlns="{PACKAGE}/content-types"><Default Extension="rels" '
        'ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        f'<Override PartName="/xl/workbook.xml" ContentType="{TYPE}.sheet.main+xml"/>'
        f'<Override PartName="/xl/worksheets/sheet1.xml" ContentType="{TYPE}.worksheet+xml"/></Types>',
        "_rels/.rels": f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="book" '
        f'Type="{OFFICE}/officeDocument" Target="xl/workbook.xml"/></Relationships>',
        "xl/workbook.xml": f'<workbook xmlns="{MAIN}" xmlns:r="{OFFICE}"><sheets>'
        '<sheet name="2025" sheetId="1" r:id="sheet"/></sheets></workbook>',
        "xl/_rels/workbook.xml.rels": f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="sheet" '
        f'Type="{OFFICE}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>',
        "xl/worksheets/sheet1.xml": f'<worksheet xmlns="{MAIN}"><sheetData>{body}</sheetData></worksheet>',
    }
    with zipfile.ZipFile(work / f"{name}.xlsx", "x", zipfile.ZIP_DEFLATED) as archive:
        for path, content in parts.items():
            archive.writestr(path, content)


# Invented counties and operators: permits of 100 + 200 and of 400 source tons.
base = {
    1: ("Invented County One",),
    2: HEADER,
    3: ("Invented Pit", "P1", 100),
    4: ("Invented Quarry", "P2", 200),
    5: (None, 2, ("SUM(C3:C4)", 300)),
    7: ("Invented County Two",),
    8: HEADER,
    9: ("Invented Bank", "P3", 400),
    10: (None, 1, ("SUM(C9:C9)", 400)),
}
workbook("two-tables", base)
workbook("subtotal-mismatch", base | {5: (None, 2, ("SUM(C3:C3)", 100))})
workbook("header-drift", base | {8: ("Company", "Permit", "Productions")})
workbook("orphan-row", dict(sorted((base | {6: ("Invented Stray", "P4", 5)}).items())))
workbook("operator-named-total", base | {4: ("Total Recycling Corp", "P2", 200)})
columns = zip("ABC", HEADER, ("OPERATOR_NAME", "PERMIT_ID", "PRODUCTION_TONS"))
selection = {
    "sheet": "2025",
    "header_row": 2,
    "first_data_row": 3,
    "last_data_row": 10,
    "columns": [{"column": c, "expected_header": e, "output_header": o} for c, e, o in columns],
    "repeated_tables": {
        "first_row": 1,
        "key_column": "PERMIT_ID",
        "total_column": "PRODUCTION_TONS",
        "title_column": "COUNTY",
        "subtotal_required": True,
    },
}
(work / "selection.json").write_text(json.dumps(selection))
PY

for name in two-tables subtotal-mismatch operator-named-total; do
  step "$name" 0 "$OUT/work/$name.xlsx" "$OUT/work/selection.json" "${PA[@]}" "${SUMS[@]}" \
    --detail-from-stdout "tables=$FOUND/tables"
done
for name in header-drift orphan-row; do
  step "$name" 8 "$OUT/work/$name.xlsx" "$OUT/work/selection.json" "${PA[@]}" \
    --expect-refusal FQUARRY-REF-261 --detail-from-stdout reason=/refusal/reason
done
"$XTASK_BIN" e2e-log check "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --require-observed >"$OUT/summary.json"

# Known answers, worked out by hand from the rows above.
python3 -I - "$OUT" <<'PY' || exit 8
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])


def output(step):
    return json.loads((out / f"{step}.json").read_text())


for step, printed, difference, last in (
    ("two-tables", "300", "0", 4),
    ("subtotal-mismatch", "100", "200", 3),
    ("operator-named-total", "300", "0", 4),
):
    data = output(step)["data"]
    report = data["report"]
    assert (report["rows_in"], report["rows_accepted"], report["rows_dropped"]) == (3, 3, 0), (step, report)
    assert data["accepted_tons_sum"] == "700", step
    first, second = data["ingest_worker"]["workbook"]["repeated_tables"]["tables"]
    assert first == {
        "header_row": 2,
        "data_rows": 2,
        "row_sum": "300",
        "subtotal": {"row": 5, "printed": printed, "difference": difference, "formula_rows": [3, last]},
    }, (step, first)
    assert second["subtotal"]["difference"] == "0", (step, second)
for step, reason in (
    ("header-drift", "xlsx_header_identity_mismatch"),
    ("orphan-row", "xlsx_row_outside_table"),
):
    refused = output(step)
    assert refused["refusal"]["reason"] == reason and refused.get("data") is None, (step, refused)
PY
echo "bd-019.05: every step matched; step log: $LOG"
