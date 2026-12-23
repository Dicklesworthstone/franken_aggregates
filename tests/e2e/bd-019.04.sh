#!/usr/bin/env bash
# BD-019.04 e2e: MSHA files, whose inner quotes are not escaped, through `fquarry data quarantine` and the
# real ingest worker. `xtask e2e-log run` executes each command and records what it observed.
#
# Needs prebuilt binaries of one commit, as absolute paths, and starts no build:
#   XTASK_BIN, FQUARRY_BIN, FQUARRY_INGEST_BIN
# All data are synthetic. This is a producer's own check (`PassSelfVerified`), never a gate `Pass`: the bead's
# `bundle` and `verify` steps need the independent verifier and are not here yet.
# Exit 0: every step matched. 5: the script could not start. 8: a step differed.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.04: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_04_roster.json"
RUN_ID="${RUN_ID:-bd-019.04-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01904_OUT_DIR:-$REPO_ROOT/out/bd-019.04/$RUN_ID}"
LOG="$OUT/steps.jsonl"
[[ ! -e "$OUT" ]] || { echo "bd-019.04: output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT/work" || exit 5

python3 -I - "$OUT/work" <<'PY'
import pathlib
import sys

work = pathlib.Path(sys.argv[1])
header = "MINE_ID|CURRENT_MINE_NAME|DIRECTIONS_TO_MINE|PRODUCTION_TONS\r\n"
good = '"0100001"|"Synthetic Pit"|"North on I-59"|25\r\n'
for name, rows in {
    "accept-bare-quote": good + '"0100002"|"Jos\xe9 "Big" Pit"|"I-59 "Exit""|17\r\n',
    "keep-doubled": '"0100001"|"a""b"|""|7\r\n',
    "extra-delimiter": good + '"0100002"|"Pit"|"I-59 | Exit 7"|17\r\n',
    "missing-delimiter": good + '"0100002"|"Pit"|17\r\n',
    "unclosed": good + '"0100002"|"Pit|"I-59"|17\r\n',
}.items():
    (work / f"{name}.txt").write_bytes((header + rows).encode("latin-1"))
(work / "rfc4180-unchanged.txt").write_bytes(b'PERMIT_ID,TONS,NOTES\nP1,25,"I-59 "Exit""\n')
PY

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json"

step() { # <name> <expected exit> <dialect> <source> [e2e-log options...]
  local name="$1" want="$2" dialect="$3" source="$4"
  shift 4
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$want" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "file=$OUT/work/$name.txt" --input dialects=registries/dialects.toml "$@" -- \
    "$FQUARRY_BIN" data quarantine --file "$OUT/work/$name.txt" --worker-bin "$FQUARRY_INGEST_BIN" \
    --dialect "$dialect" --source "$source" --emit-report --check-pii --json || {
    echo "bd-019.04: $name differed" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
}
MSHA=(msha_pipe_zip_v1 msha.mines)
QUOTING=/data/ingest_worker/unescaped_quoting
KEPT=(--detail-from-stdout "cells_with_inner_quotes=$QUOTING/cells_with_inner_quotes"
  --detail-from-stdout "rejoined_sha256=$QUOTING/rejoined_sha256" --detail-from-stdout rows_in=/data/report/rows_in)
REFUSED=(--expect-refusal FQUARRY-REF-261 --detail-from-stdout reason=/refusal/reason)

step accept-bare-quote 0 "${MSHA[@]}" "${KEPT[@]}"
step keep-doubled 0 "${MSHA[@]}" "${KEPT[@]}"
step extra-delimiter 8 "${MSHA[@]}" "${REFUSED[@]}"
step missing-delimiter 8 "${MSHA[@]}" "${REFUSED[@]}"
step unclosed 8 "${MSHA[@]}" "${REFUSED[@]}"
step rfc4180-unchanged 8 pa_dep_im_xlsx_v1 pa.dep_im "${REFUSED[@]}"
"$XTASK_BIN" e2e-log check "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --require-observed >"$OUT/summary.json"

# Known answers, worked out by hand from the files above. The digests come from the files themselves.
python3 -I - "$OUT" <<'PY' || exit 8
import hashlib
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])


def output(step):
    return json.loads((out / f"{step}.json").read_text())


for step, rows, cells, tons in (("accept-bare-quote", 2, 2, "42"), ("keep-doubled", 1, 1, "7")):
    data = output(step)["data"]
    report = data["report"]
    assert (report["rows_in"], report["rows_accepted"], report["rows_dropped"]) == (rows, rows, 0), (step, report)
    assert data["accepted_tons_sum"] == tons, step
    original = hashlib.sha256((out / "work" / f"{step}.txt").read_bytes()).hexdigest()
    assert data["ingest_worker"]["unescaped_quoting"] == {
        "cells_with_inner_quotes": cells,
        "rejoined_sha256": original,
    }, step
for step, reason in (
    ("extra-delimiter", "unexpected_delimiter_count"),
    ("missing-delimiter", "unexpected_delimiter_count"),
    ("unclosed", "unterminated_quoted_field"),
    ("rfc4180-unchanged", "characters_after_closing_quote"),
):
    refused = output(step)
    assert refused["refusal"]["reason"] == reason and refused.get("data") is None, (step, refused)
PY
echo "bd-019.04: every step matched; step log: $LOG"
