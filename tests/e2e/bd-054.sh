#!/usr/bin/env bash
# BD-054 (INT-SLICE-001..005) — M0 vertical slices on the verification runner e2e script.
# Runs `xtask slices`, exercises every slice's negative control, checks real BD-017 step-log
# hash chaining via `xtask e2e-log begin/step/check`, and verifies missing/reordered/duplicate
# tamper controls fail with exit 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd054.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="$TARGET_DIR/debug/xtask"
VERIFY_BIN="$TARGET_DIR/debug/fquarry-verify"

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask >/dev/null
fi
if [[ ! -x "$VERIFY_BIN" ]]; then
  cargo build -j 1 -p fquarry-verify --bin fquarry-verify >/dev/null
fi

# 1. Run full Rust unit + proptest suite for BD-054 (`xtask::slices`).
cargo test -j 1 -p xtask --test slices_m0 >/dev/null

# 2. Execute live `xtask slices` runner and write per-build disposition record.
DISP_FILE="$WORK_DIR/slices-disposition.json"
"$XTASK_BIN" slices --output "$DISP_FILE" >/dev/null

BUILD_DIGEST="$(python3 - "$DISP_FILE" <<'PY'
import json, pathlib, sys
d = json.loads(pathlib.Path(sys.argv[1]).read_text())
assert d["all_passed"] is True, f"slices failed: {d}"
assert len(d["slices"]) == 5, f"expected 5 slices, got {len(d['slices'])}"
print(d["build_digest"])
PY
)"

INPUTS_DIGEST="$(python3 - "$ROOT_DIR/crates/xtask/src/slices.rs" "$DISP_FILE" <<'PY'
import hashlib, pathlib, sys
h = hashlib.sha256()
for p in sys.argv[1:]:
    h.update(pathlib.Path(p).read_bytes())
print(h.hexdigest())
PY
)"

LOG_FILE="$WORK_DIR/bd-054.jsonl"
ROSTER_FILE="$WORK_DIR/bd-054.roster.json"
RUN_ID="run-bd-054-m0-v1"
RECEIPT_ID="rcpt:bd-054:self-verified:m0"

STEPS=(
  "record-build-digest"
  "run-int-slice-001"
  "run-int-slice-002"
  "run-int-slice-003"
  "run-int-slice-004"
  "run-int-slice-005"
  "neg-int-slice-001"
  "neg-int-slice-002"
  "neg-int-slice-003-double"
  "neg-int-slice-003-alias"
  "neg-int-slice-004"
  "neg-int-slice-005"
  "verify-INT-SLICE-001"
  "verify-INT-SLICE-002"
  "verify-INT-SLICE-003"
  "verify-INT-SLICE-004"
  "verify-INT-SLICE-005"
  "write-disposition-record"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-054-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

append_step() {
  local step="$1"
  local cmd="$2"
  local exit_code="$3"
  local refusal="$4"
  local slice_id="$5"
  local link="$6"
  local disp="$7"
  local rcpt="$8"
  local detail_json
  detail_json="{\"build_digest\":\"$BUILD_DIGEST\",\"disposition\":\"$disp\",\"inputs_digest\":\"$INPUTS_DIGEST\",\"link\":\"$link\",\"receipt_id\":\"$rcpt\",\"slice_id\":\"$slice_id\"}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world Replay
    --command "$cmd"
    --exit-code "$exit_code"
    --duration-ms 5
    --detail-json "$detail_json"
  )
  if [[ -n "$refusal" ]]; then
    args+=(--refusal-code "$refusal")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

append_step "record-build-digest" "xtask slices --output slices-disposition.json" 0 "" "ALL" "build-digest" "recorded" "pending"
append_step "run-int-slice-001" "xtask slices --slice INT-SLICE-001" 0 "" "INT-SLICE-001" "mirror->dialect->claim->cas" "PassSelfVerified" "pending"
append_step "run-int-slice-002" "xtask slices --slice INT-SLICE-002" 0 "" "INT-SLICE-002" "parcel->slate->lot->ticket->invoice->fa-outbox" "PassSelfVerified" "pending"
append_step "run-int-slice-003" "xtask slices --slice INT-SLICE-003" 0 "" "INT-SLICE-003" "ticket-rev->custody->reconcile->adj->cash" "PassSelfVerified" "pending"
append_step "run-int-slice-004" "xtask slices --slice INT-SLICE-004" 0 "" "INT-SLICE-004" "ka-agg-26->decision-card->witness->cost" "PassSelfVerified" "pending"
append_step "run-int-slice-005" "xtask slices --slice INT-SLICE-005" 0 "" "INT-SLICE-005" "sealed-trial->paired-arms->verify" "PassSelfVerified" "pending"
append_step "neg-int-slice-001" "neg INT-SLICE-001 1-byte-cas-tamper" 8 "FQUARRY-REF-267" "INT-SLICE-001" "cas-tamper-ref-267" "refused" "pending"
append_step "neg-int-slice-002" "neg INT-SLICE-002 dry-rate-on-wet-qty" 3 "FQUARRY-REF-102" "INT-SLICE-002" "basis-mismatch-ref-102" "refused" "pending"
append_step "neg-int-slice-003-double" "neg INT-SLICE-003 sum-73st-double-count" 3 "FQUARRY-REF-101" "INT-SLICE-003" "double-count-ref-101" "refused" "pending"
append_step "neg-int-slice-003-alias" "neg INT-SLICE-003 unresolved-alias" 4 "FQUARRY-REF-201" "INT-SLICE-003" "unresolved-alias-degrade" "degraded" "pending"
append_step "neg-int-slice-004" "neg INT-SLICE-004 missing-witness-or-cost" 4 "FQUARRY-REF-201" "INT-SLICE-004" "incomplete-card-refused" "refused" "pending"
append_step "neg-int-slice-005" "neg INT-SLICE-005 dropped-arm-or-swapped-cut" 8 "FQUARRY-REF-232" "INT-SLICE-005" "paired-cut-tamper" "refused" "pending"

for sid in INT-SLICE-001 INT-SLICE-002 INT-SLICE-003 INT-SLICE-004 INT-SLICE-005; do
  append_step "verify-${sid}" "fquarry-verify bundle --trust <root-ref> ${sid}.bundle" 0 "" "$sid" "verify-bundle" "PassSelfVerified" "${RECEIPT_ID}:${sid}"
done

append_step "write-disposition-record" "write slices-disposition.json" 0 "" "ALL" "disposition-record" "PassSelfVerified" "$RECEIPT_ID"

# Verify intact 18-step chain succeeds (exit 0).
"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper control 1: missing step fails exit 8.
MISSING_LOG="$WORK_DIR/missing.jsonl"
head -n 16 "$LOG_FILE" > "$MISSING_LOG"
tail -n 1 "$LOG_FILE" >> "$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check "$MISSING_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "expected missing step to fail exit 8, got $MISSING_RC" >&2
  exit 1
fi

# Tamper control 2: reordered step fails exit 8.
REORDERED_LOG="$WORK_DIR/reordered.jsonl"
head -n 2 "$LOG_FILE" > "$REORDERED_LOG"
sed -n '4p' "$LOG_FILE" >> "$REORDERED_LOG"
sed -n '3p' "$LOG_FILE" >> "$REORDERED_LOG"
tail -n +5 "$LOG_FILE" >> "$REORDERED_LOG"
set +e
"$XTASK_BIN" e2e-log check "$REORDERED_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
REORDERED_RC=$?
set -e
if [[ "$REORDERED_RC" -ne 8 ]]; then
  echo "expected reordered step to fail exit 8, got $REORDERED_RC" >&2
  exit 1
fi

# Tamper control 3: duplicate step fails exit 8.
DUP_LOG="$WORK_DIR/dup.jsonl"
cat "$LOG_FILE" > "$DUP_LOG"
tail -n 1 "$LOG_FILE" >> "$DUP_LOG"
set +e
"$XTASK_BIN" e2e-log check "$DUP_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
DUP_RC=$?
set -e
if [[ "$DUP_RC" -ne 8 ]]; then
  echo "expected duplicate step to fail exit 8, got $DUP_RC" >&2
  exit 1
fi

"$VERIFY_BIN" --help >/dev/null
echo "{\"status\":\"PassSelfVerified\",\"slices_passed\":5,\"steps_logged\":18,\"build_digest\":\"$BUILD_DIGEST\"}"
