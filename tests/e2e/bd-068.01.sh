#!/usr/bin/env bash
# BD-068.01: a synthetic milestone of three exit stages and an optional one goes through the drivers of the real
# collection and assembly, bd-068.sh and bd-025.sh, up to both signed receipts. Then each planted defect must be refused
# for its own reason, and nothing signed (plan §41.2, §45.1). Every step is run and recorded by `xtask e2e-log run`; a
# passing run is the producer's own check. lib/synthetic_milestone.py derives the inputs and the expected receipts,
# signatures included, without product code.
#
# Run it on a worker:
#   rch exec --clean-overlay --base <sha> --no-overlay -- cargo run --locked -p xtask --bin xtask -- \
#     e2e-log script --package fquarry-verify --bin fquarry-verify -- tests/e2e/bd-068.01.sh
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
umask 077 # the signer refuses a key in a folder that others may write
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
BIN_DIR="${BD068_01_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
XTASK="$BIN_DIR/xtask"
export BD068_BIN_DIR="$BIN_DIR" BD025_BIN_DIR="$BIN_DIR"
ROSTER=crates/fquarry-verify/tests/fixtures/bd068_01_roster.json
RUN_ID="${BD068_01_RUN_ID:-bd-068.01-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD068_01_OUT_DIR:-${TMPDIR:-/tmp}/$RUN_ID}"
for binary in "$XTASK" "$BIN_DIR/fquarry-verify"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
LOG="$OUT/steps.jsonl"
MILESTONE=(python3 -I tests/e2e/lib/synthetic_milestone.py)

# step NAME EXPECTED_EXIT REFUSAL|- [logger options...] -- PROGRAM ARGUMENT...
step() {
  local name="$1" expected="$2" refusal=() status
  [[ "$3" == "-" ]] || refusal=(--expect-refusal "$3")
  shift 3
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit "$expected" --stdout-file "$OUT/$name.out" --stderr-file "$OUT/$name.err" "${refusal[@]}" "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.out" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}

# judged CASE EXPECTED_FILE: the options that name the case, its input and the digest of its expected answer.
judged() {
  local detail
  detail="$(python3 -I - "$1" "$OUT/$1.json" "$2" <<'PY'
import json, sys
sys.dont_write_bytecode = True
sys.path.append("tests/e2e/lib")
from b3sum import blake3_hex
from synthetic_milestone import jcs
case, given, expected = sys.argv[1:]
answer = json.load(open(expected))[case]
print(json.dumps({"case_id": case, "receipt_id": "none", "inputs_digest": blake3_hex(open(given, "rb").read()),
                  "expected_digest": blake3_hex(jcs(answer))}))
PY
)" || exit 5
  JUDGED=(--input "case=$OUT/$1.json" --input "trust-root=$OUT/trust.json" --input "manifest=$OUT/manifest.json"
    --detail-json "$detail")
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
step verifier-key 0 - -- "$XTASK" verify-bundle keygen --key "$OUT/verifier.key"
BD068_VERIFIER_KEY="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["public_key_hex"])' \
  "$OUT/verifier-key.out")"
export BD068_VERIFIER_KEY BD068_TRUST_ROOT="$OUT/trust.json" BD068_SOURCE_TREE="$OUT/tree" \
  BD068_MANIFEST="$OUT/manifest.json" BD068_SIGNING_KEY="$OUT/verifier.key" BD025_VERIFIER_KEY="$BD068_VERIFIER_KEY" \
  BD025_SOURCE_TREE="$OUT/tree" BD025_MANIFEST="$OUT/manifest.json" BD025_SIGNING_KEY="$OUT/verifier.key"
step register-synthetic-roster 0 - --output "trust-root=$OUT/trust.json" --output "manifest=$OUT/manifest.json" \
  --output "roster=$OUT/roster.json" -- "${MILESTONE[@]}" roster "$OUT"
step produce-three-receipts 0 - --output "receipts=$OUT/collect.json" --output "expected=$OUT/expected.json" \
  -- "${MILESTONE[@]}" receipts "$OUT" "$OUT/verifier.key"

judged collect "$OUT/expected.json"
step collect-three-stage-exit-0 0 - "${JUDGED[@]}" --output "receipt=$OUT/runs/collect/collection.signed.json" \
  --output "steps=$OUT/runs/collect/steps.jsonl" \
  -- env "BD068_COLLECT_INPUT=$OUT/collect.json" "BD068_OUT=$OUT/runs/collect" bash tests/e2e/bd-068.sh
step prepare-assembly 0 - --output "assembly=$OUT/assemble.json" -- "${MILESTONE[@]}" assembly "$OUT" \
  "$OUT/verifier.key"
judged assemble "$OUT/expected-assembly.json"
step assemble-milestone-exit-0 0 - "${JUDGED[@]}" --output "receipt=$OUT/runs/assemble/milestone.signed.json" \
  --output "steps=$OUT/runs/assemble/steps.jsonl" \
  -- env "BD025_ASSEMBLE_INPUT=$OUT/assemble.json" "BD025_OUT=$OUT/runs/assemble" bash tests/e2e/bd-025.sh

for control in omitted-stage reordered-steps duplicate-step wrong-cut unregistered-runner substituted-principal \
  one-receipt-two-stages collector-own-stage; do
  judged "$control" "$OUT/expected.json"
  step "neg-$control" 8 FQUARRY-REF-233 "${JUDGED[@]}" \
    -- env "BD068_COLLECT_INPUT=$OUT/$control.json" "BD068_OUT=$OUT/runs/$control" bash tests/e2e/bd-068.sh
done
for control in unsigned-collection missing-stage; do
  judged "$control" "$OUT/expected-assembly.json"
  step "neg-$control" 8 FQUARRY-REF-233 "${JUDGED[@]}" \
    -- env "BD025_ASSEMBLE_INPUT=$OUT/$control.json" "BD025_OUT=$OUT/runs/$control" bash tests/e2e/bd-025.sh
done
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# Both signed receipts must be the derived ones to the byte, both logs must hold the registered steps in order, and each
# refusal must name the right stages and reason and sign nothing.
python3 -I - "$OUT" <<'PY' || exit 8
import json, sys
from pathlib import Path
sys.dont_write_bytecode = True
sys.path.append("tests/e2e/lib")
from synthetic_milestone import jcs

out = Path(sys.argv[1])
expected = json.loads((out / "expected.json").read_text()) | json.loads((out / "expected-assembly.json").read_text())
steps = json.loads((out / "expected-steps.json").read_text())
errors = []
for case, receipt in {"collect": "collection.signed.json", "assemble": "milestone.signed.json"}.items():
    if (out / "runs" / case / receipt).read_bytes() != jcs(expected.pop(case)):
        errors.append(f"{case}: {receipt} is not the derived receipt")
    logged = [json.loads(line) for line in (out / "runs" / case / "steps.jsonl").read_text().splitlines()]
    logged = [[each["step"], each["detail"]["case_id"]] for each in logged]
    if logged != steps[case]:
        errors.append(f"{case}: the log holds {logged}, not {steps[case]}")
for case, answer in expected.items():
    errors += [f"{case}: signed {path.name}" for path in (out / "runs" / case).glob("*.signed.json")]
    found = json.loads((out / f"neg-{case}.out").read_text())
    if answer.pop("says") not in found["reason"]:
        errors.append(f"{case}: refused because {found['reason']}")
    errors += [f"{case}: {key} is {found[key]}, not {value}" for key, value in answer.items() if found[key] != value]
print(*errors, sep="\n", file=sys.stderr)
raise SystemExit(bool(errors))
PY
echo "BD-068.01: every step matched; smoke log $LOG"
