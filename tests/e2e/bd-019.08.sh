#!/usr/bin/env bash
# BD-019.08 e2e: `fquarry data quarantine --json-table` through the real ingest worker.
#
# Steps, in roster order: readme-example, nested-pointer, escaped-key, missing-pointer, path-outside,
# cross-closure-tests, verify. `xtask e2e-log run` executes each command and records what it observed.
#
# Needs prebuilt binaries of one commit, as absolute paths, and starts no build:
#   XTASK_BIN, FQUARRY_BIN (its file name must be `fquarry`), FQUARRY_INGEST_BIN
#   RUNTIME_TEST_BIN      the unit test executable of `fquarry-runtime`
#   CROSS_CLOSURE_BIN     the test executable of `crates/fquarry-cli/tests/quarantine_worker.rs`
# All data are synthetic. The result is a producer's own check (`PassSelfVerified`), never a gate `Pass`. The verdict of
# the independent verifier on this route is that on the stage gate-data-03-readers: see bd-019.04.sh.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
for name in XTASK_BIN FQUARRY_BIN FQUARRY_INGEST_BIN RUNTIME_TEST_BIN CROSS_CLOSURE_BIN; do
  if [[ "${!name:-}" != /* || ! -x "${!name}" ]]; then
    echo "bd-019.08: $name must be the absolute path of a prebuilt executable" >&2
    exit 5
  fi
done
ROSTER="$REPO_ROOT/crates/fquarry-cli/tests/fixtures/bd019_08_roster.json"
RUN_ID="${RUN_ID:-bd-019.08-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01908_OUT_DIR:-$REPO_ROOT/out/bd-019.08/$RUN_ID}"
LOG="$OUT/steps.jsonl"
WORK="$OUT/work"
mkdir -p "$WORK"

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG" >"$OUT/begin.json" || exit 8

step() { # <name> <expected exit> [e2e-log options...] -- <command...>
  local name="$1" want="$2"
  shift 2
  "$XTASK_BIN" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$want" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" "$@"
}
COUNTS=(--detail-from-stdout accepted_tons_sum=/data/accepted_tons_sum)
for field in rows_in rows_accepted rows_quarantined rows_excluded rows_dropped; do
  COUNTS+=(--detail-from-stdout "$field=/data/report/$field")
done

# The README block as printed. Only the placeholder path of the worker is filled in.
{
  printf 'set -eu\ncd %q\nPATH=%q:$PATH\n' "$WORK" "$(dirname "$FQUARRY_BIN")"
  awk '/^### Quarantine an explicitly selected JSON table$/ { here = 1 }
       here && /^~~~$/ { exit }
       inside { print }
       here && /^~~~bash$/ { inside = 1 }' README.md
} >"$WORK/readme.raw.sh"
python3 -I - "$WORK/readme.raw.sh" "$FQUARRY_INGEST_BIN" >"$WORK/readme.sh" <<'PY'
import sys

text = open(sys.argv[1]).read()
placeholder = "/absolute/path/to/fquarry-ingest"
if text.count(placeholder) != 1 or "fquarry data quarantine" not in text:
    sys.exit("the README example has changed shape")
print(text.replace(placeholder, sys.argv[2]), end="")
PY
step readme-example 0 "${COUNTS[@]}" --input "readme=$REPO_ROOT/README.md" -- bash "$WORK/readme.sh"

quarantine() { # <case>: fills COMMAND
  COMMAND=("$FQUARRY_BIN" data quarantine --file "$WORK/$1.json" --json-table "$WORK/$1.table.json"
    --worker-bin "$FQUARRY_INGEST_BIN" --source sec.edgar --dialect sec_edgar_json_v1 --emit-report --check-pii --json)
}
write_case() { # <case> <document> <pointer>
  printf '%s\n' "$2" >"$WORK/$1.json"
  jq -n --arg pointer "$3" '{pointer: $pointer, shape: "record_array", columns: [
    {field: "record_id", output_header: "ID"}, {field: "quantity", output_header: "SOURCE_TONS"}]}' >"$WORK/$1.table.json"
}

# Each document also holds a decoy of 999 tons where a wrong pointer reading would land.
write_case nested '{"a":{"b":[{"rows":[{"record_id":"n1","quantity":40},{"record_id":"n2","quantity":2}]},{"rows":[{"record_id":"x","quantity":999}]}]},"rows":[{"record_id":"x","quantity":999}]}' /a/b/0/rows
quarantine nested
step nested-pointer 0 "${COUNTS[@]}" --input "document=$WORK/nested.json" -- "${COMMAND[@]}"

write_case escaped '{"tons/year":[{"record_id":"e1","quantity":7}],"tons~1year":[{"record_id":"x","quantity":999}]}' '/tons~1year'
quarantine escaped
step escaped-key 0 "${COUNTS[@]}" --input "document=$WORK/escaped.json" -- "${COMMAND[@]}"

write_case missing '{"records":[{"record_id":"m1","quantity":999}]}' /absent
quarantine missing
step missing-pointer 8 --expect-refusal FQUARRY-REF-261 --input "document=$WORK/missing.json" -- "${COMMAND[@]}"

# Runs a Rust test executable, prints how many tests ran, and fails unless exactly <count> passed.
cat >"$WORK/count_tests.sh" <<'SH'
set -euo pipefail
want="$1"
shift
code=0
"$@" >"$0.log" 2>&1 || code=$?
cat "$0.log" >&2
passed="$(sed -n 's/^test result: ok\. \([0-9]*\) passed; 0 failed; 0 ignored;.*/\1/p' "$0.log")"
printf '{"tests_run":%s}\n' "${passed:-0}"
[[ "$code" == 0 && "$passed" == "$want" ]] || exit 8
SH
# The command line only ever permits the one input file, so a path outside it cannot be reached from here.
# This runs the supervisor's own negative controls: FQUARRY-REF-301, exit 7, with and without a selection.
step path-outside 0 --detail-from-stdout tests_run -- bash "$WORK/count_tests.sh" 1 \
  "$RUNTIME_TEST_BIN" --exact quarantine::tests::a_selection_never_admits_a_path
# Without FQUARRY_TEST_BIN the tests would start the `fquarry` of the machine that built them.
FQUARRY_TEST_BIN="$FQUARRY_BIN" FQUARRY_INGEST_TEST_BIN="$FQUARRY_INGEST_BIN" \
  step cross-closure-tests 0 --detail-from-stdout tests_run -- bash "$WORK/count_tests.sh" 4 "$CROSS_CLOSURE_BIN" --ignored

# Known answers, worked out by hand from the documents above.
cat >"$WORK/verify.py" <<'PY'
import json
import pathlib
import sys

out = pathlib.Path(sys.argv[1])
checks = 0
for step, rows, tons in (("readme-example", 1, "25"), ("nested-pointer", 2, "42"), ("escaped-key", 1, "7")):
    data = json.loads((out / f"{step}.json").read_text())["data"]
    report = data["report"]
    parts = report["rows_accepted"] + report["rows_quarantined"] + report["rows_excluded"]
    assert (report["rows_in"], parts, report["rows_dropped"]) == (rows, rows, 0), (step, report)
    assert (data["accepted_tons_sum"], data["unit_native"]) == (tons, "st"), step
    checks += 5
refused = json.loads((out / "missing-pointer.json").read_text())
assert refused["refusal"]["reason"] == "json_pointer_not_found" and refused.get("data") is None, refused
print(json.dumps({"checks": checks + 2}))
PY
step verify 0 --detail-from-stdout checks -- python3 -I "$WORK/verify.py" "$OUT"

"$XTASK_BIN" e2e-log check --log "$LOG" --roster "$ROSTER" >"$OUT/summary.json"
echo "step log: $LOG"
