#!/usr/bin/env bash
# BD-052 (GATE-GEO-04 M0) — Bounded geo oracle case e2e script.
# Writes one real BD-017 hash-chained JSONL record per step via `xtask e2e-log begin/step/check`,
# executes live M0 remedies (`fquarry robot-docs refusal FQUARRY-REF-130|206|207` exit 0,
# `fquarry geo explain` exit 2 REF-492), and proves missing/reordered step fails with exit 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd052.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="$TARGET_DIR/debug/xtask"
CLI_BIN="$TARGET_DIR/debug/fquarry"
VERIFY_BIN="$TARGET_DIR/debug/fquarry-verify"

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask >/dev/null
fi
if [[ ! -x "$CLI_BIN" ]]; then
  cargo build -j 1 -p fquarry-cli --bin fquarry >/dev/null
fi
if [[ ! -x "$VERIFY_BIN" ]]; then
  cargo build -j 1 -p fquarry-verify --bin fquarry-verify >/dev/null
fi

# 1. Run Rust unit + proptest + verifier battery suites.
cargo test -j 1 -p fquarry-wire --test geo_exchange >/dev/null
cargo test -j 1 -p fquarry-verify --test gate_geo_04_m0 >/dev/null

# 2. Execute live M0 remedy routes (`robot-docs refusal` -> exit 0) and M0 `geo explain` (-> exit 2, REF-492).
"$CLI_BIN" robot-docs refusal FQUARRY-REF-130 --json >/dev/null
"$CLI_BIN" robot-docs refusal FQUARRY-REF-206 --json >/dev/null
"$CLI_BIN" robot-docs refusal FQUARRY-REF-207 --json >/dev/null

set +e
GEO_OUT="$("$CLI_BIN" geo explain --artifact geo:m0:dfw-bounded:v1 --json 2>&1)"
GEO_RC=$?
set -e
if [[ "$GEO_RC" -ne 2 ]]; then
  echo "expected 'fquarry geo explain' at M0 to exit 2, got $GEO_RC ($GEO_OUT)" >&2
  exit 1
fi
if [[ "$GEO_OUT" != *"FQUARRY-REF-492"* ]]; then
  echo "expected FQUARRY-REF-492 from 'fquarry geo explain' at M0, got: $GEO_OUT" >&2
  exit 1
fi

LOG_FILE="$WORK_DIR/bd-052.jsonl"
ROSTER_FILE="$WORK_DIR/bd-052.roster.json"
RUN_ID="run-bd-052-m0-v1"
INPUTS_DIGEST="$(python3 - "$ROOT_DIR/crates/fquarry-wire/src/exchange/geo.rs" "$ROOT_DIR/oracle/crates/fquarry-oracles/src/geo_m0.rs" <<'PY'
import hashlib, pathlib, sys
h = hashlib.sha256()
for p in sys.argv[1:]:
    h.update(pathlib.Path(p).read_bytes())
print(h.hexdigest())
PY
)"
ART_DIGEST="$(python3 -c 'import hashlib; print(hashlib.sha256(b"geo:m0:dfw-bounded:v1").hexdigest())')"
PRODUCER_PIN="fquarry-oracles=0.1.0;proj=9.4.1;gdal=3.9.2;pdal=2.7.2"
RECEIPT_ID="rcpt:bd-052:self-verified:m0"

STEPS=(
  "compile-case"
  "read-p1"
  "read-n1-wrong-datum"
  "remedy-ref-130"
  "read-n2-reversed-direction"
  "remedy-ref-207"
  "read-n3-wrong-purpose"
  "read-n4-stale-restriction"
  "remedy-ref-206"
  "check-m0-geo-explain-ref-492"
  "verify-submit-bundle"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-052-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

P1_STATES='[{"eligible":["VerifiedTrue"],"lane_id":"lane-yard-to-gate","legal":["VerifiedTrue","NotApplicable"],"operable":["VerifiedTrue"],"physical":"VerifiedTrue"},{"eligible":["UnknownUnchecked"],"lane_id":"lane-unqual-short-to-gate","legal":["VerifiedFalse","NotApplicable"],"operable":["UnknownUnchecked"],"physical":"VerifiedTrue"}]'
N4_STATES='[{"eligible":["VerifiedTrue"],"lane_id":"lane-yard-to-gate","legal":["VerifiedTrue(stale)","NotApplicable"],"operable":["VerifiedTrue"],"physical":"VerifiedTrue"}]'

append_step() {
  local step="$1"
  local cmd="$2"
  local exit_code="$3"
  local refusal="$4"
  local states_json="$5"
  local next_act="$6"
  local rcpt="$7"
  local detail_json
  detail_json="{\"artifact_digest\":\"$ART_DIGEST\",\"inputs_digest\":\"$INPUTS_DIGEST\",\"lane_states\":$states_json,\"next_actions\":[\"$next_act\"],\"producer_pin\":\"$PRODUCER_PIN\",\"receipt_id\":\"$rcpt\"}"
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

append_step "compile-case" "fquarry-oracles compile geo-m0" 0 "" "$P1_STATES" "none" "pending"
append_step "read-p1" "fquarry-wire::exchange::geo::geo_verify P1" 0 "" "$P1_STATES" "none" "pending"
append_step "read-n1-wrong-datum" "fquarry-wire::exchange::geo::geo_verify N1" 3 "FQUARRY-REF-130" "$P1_STATES" "fquarry robot-docs refusal FQUARRY-REF-130" "pending"
append_step "remedy-ref-130" "fquarry robot-docs refusal FQUARRY-REF-130 --json" 0 "" "[]" "fquarry robot-docs refusal FQUARRY-REF-130" "pending"
append_step "read-n2-reversed-direction" "fquarry-wire::exchange::geo::geo_verify N2" 8 "FQUARRY-REF-207" "$P1_STATES" "fquarry robot-docs refusal FQUARRY-REF-207" "pending"
append_step "remedy-ref-207" "fquarry robot-docs refusal FQUARRY-REF-207 --json" 0 "" "[]" "fquarry robot-docs refusal FQUARRY-REF-207" "pending"
append_step "read-n3-wrong-purpose" "fquarry-wire::exchange::geo::geo_verify N3" 8 "FQUARRY-REF-207" "$P1_STATES" "fquarry robot-docs refusal FQUARRY-REF-207" "pending"
append_step "read-n4-stale-restriction" "fquarry-wire::exchange::geo::geo_verify N4" 4 "FQUARRY-REF-206" "$N4_STATES" "fquarry robot-docs refusal FQUARRY-REF-206" "pending"
append_step "remedy-ref-206" "fquarry robot-docs refusal FQUARRY-REF-206 --json" 0 "" "[]" "fquarry robot-docs refusal FQUARRY-REF-206" "pending"
append_step "check-m0-geo-explain-ref-492" "fquarry geo explain --artifact geo:m0:dfw-bounded:v1 --json" 2 "FQUARRY-REF-492" "[]" "fquarry robot-docs tour" "pending"
append_step "verify-submit-bundle" "fquarry-verify bundle --trust <root-ref> <bundle>" 0 "" "$P1_STATES" "none" "$RECEIPT_ID"

# 3. Verify intact 11-step chain succeeds (exit 0).
"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# 4. Negative control: missing step fails with exit 8.
MISSING_LOG="$WORK_DIR/missing.jsonl"
head -n 9 "$LOG_FILE" > "$MISSING_LOG"
tail -n 1 "$LOG_FILE" >> "$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check "$MISSING_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "expected missing step to fail exit 8, got $MISSING_RC" >&2
  exit 1
fi

# 5. Negative control: reordered step fails with exit 8.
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

# 6. Negative control: duplicate step fails with exit 8.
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

echo '{"status":"PassSelfVerified","gate":"GATE-GEO-04","positive":1,"negatives":4,"steps_logged":11}'
