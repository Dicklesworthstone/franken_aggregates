#!/usr/bin/env bash
# BD-019.05 e2e: workbooks with one table per county, each checked against its printed subtotal, through
# `fquarry data quarantine` and the real ingest worker.
#
#   bd-019.05.sh                          made-up workbooks. The steps `two-tables` to `operator-named-total` belong
#                                         to the stage gate-data-03-readers, so this runs it: see bd-019.04.sh
#   bd-019.05.sh captured PA.xlsx VA.xls  the captured state files. Run it as a user that may read the mirror. The
#                                         log holds digests, counts and totals, and no name or permit.
#
# The captured files need prebuilt binaries of one commit, as absolute paths:
#   XTASK_BIN, FQUARRY_BIN, FQUARRY_INGEST_BIN
# `xtask e2e-log run` executes each command and records what it observed. That run is a producer's own check
# (`PassSelfVerified`), never a gate `Pass`.
# Exit 0: every step matched. 5: the script could not start. 8: a step differed.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
case "${1:-synthetic}:$#" in
  synthetic:0 | synthetic:1)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-019.05-$(date -u +%Y%m%dT%H%M%SZ)}"
    exec bash tests/e2e/bd-019.04.sh
    ;;
  captured:3) ;;
  *) echo "usage: bd-019.05.sh [synthetic | captured PA.xlsx VA.xls]" >&2; exit 5 ;;
esac
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.05: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_05_captured_roster.json"
RUN_ID="${RUN_ID:-bd-019.05-captured-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01905_OUT_DIR:-$REPO_ROOT/out/bd-019.05/$RUN_ID}"
LOG="$OUT/steps.jsonl"
[[ ! -e "$OUT" ]] || { echo "bd-019.05: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json" || exit 8

FOUND=/data/ingest_worker/workbook/repeated_tables
FIXTURES="$REPO_ROOT/ingest/crates/fquarry-ingest/tests/fixtures"
step() { # <name> <workbook> <selection> <dialect> <source> [e2e-log options...]
  local name="$1" file="$2" table="$3" dialect="$4" source="$5"
  shift 5
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit 0 --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "file=$file" --input "selection=$table" --input dialects=registries/dialects.toml \
    --detail-from-stdout content_sha256=/data/content_digest --detail-from-stdout rows_in=/data/report/rows_in \
    --detail-from-stdout rows_dropped=/data/report/rows_dropped \
    --detail-from-stdout accepted_tons_sum=/data/accepted_tons_sum "$@" -- \
    "$FQUARRY_BIN" data quarantine --file "$file" --workbook-table "$table" --worker-bin "$FQUARRY_INGEST_BIN" \
    --dialect "$dialect" --source "$source" --emit-report --check-pii --json || {
    echo "bd-019.05: $name differed" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
}
step pa-dep-2025 "$2" "$FIXTURES/pa_dep_im_2025_tables.json" pa_dep_im_xlsx_v1 pa.dep_im \
  --detail-from-stdout "tables=$FOUND/tables" --detail-from-stdout "printed_total=$FOUND/printed_grand_total" \
  --detail-from-stdout duplicate_candidates=/data/report/duplicate_candidates_flagged
step va-dmm-2025 "$3" "$FIXTURES/va_dmm_2025_table.json" va_dmm_xls_biff8_v1 va.dmm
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
