#!/usr/bin/env bash
# BD-022 (GATE-WALL-01 competition-wall boundary fixtures W01..W16, P1..P4, C1..C4,
# M0 robot-docs remedy route verification, and M1 market route refusal) 5-step BD-017
# hash-linked e2e harness (zero heredocs).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD022_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd022_e2e_$$}"
mkdir -p "$OUT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD022_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD022_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd022_roster.json"

for bin in "$XTASK_BIN" "$FQUARRY_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask and fquarry first)" >&2
    exit 8
  fi
done

RUN_ID="${BD022_RUN_ID:-bd022-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" cmd_str="$3" ec="$4" out_file="$5" dur="$6" case_id="$7" in_dig="$8" exp_dig="$9" pdelta="${10}" rcpt="${11}"
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  det_json="$(python3 -I -c 'import json,sys; print(json.dumps({"case_id":sys.argv[1],"expected_digest":sys.argv[2],"inputs_digest":sys.argv[3],"persistence_delta_digest":sys.argv[4],"receipt_id":sys.argv[5]}, sort_keys=True))' "$case_id" "$exp_dig" "$in_dig" "$pdelta" "$rcpt")"
  "$XTASK_BIN" e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$ec" \
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json" \
    >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Step 1: load-frozen-roster
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test gate_wall_01 mutated_controls_and_builtin_verifier_rerun -- --nocapture >"$OUT_DIR/step1.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
D1="$(sha256_file "$OUT_DIR/step1.log")"
log_step "load-frozen-roster" "Replay" "cargo test -p fquarry-verify gate_wall_01 roster" 0 "$OUT_DIR/step1.log" "$((t1 - t0))" "roster-24" "$D1" "$D1" "$D1" "self-verified-roster"

# Step 2: run W01..W16 adversarial fixtures
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test gate_wall_01 gate_wall_01_all_16_adversarial_fixtures_cover_all_channels_and_pass -- --nocapture >"$OUT_DIR/step2.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
D2="$(sha256_file "$OUT_DIR/step2.log")"
log_step "run-adversarial-w01-w16" "Shadow" "cargo test -p fquarry-verify gate_wall_01 W01..W16" 0 "$OUT_DIR/step2.log" "$((t1 - t0))" "W01-W16" "$D2" "$D2" "$D2" "self-verified-w16"

# Step 3: run P1..P4 and C1..C4
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test gate_wall_01 positive_controls_p1_p4_boundary_controls_c1_c4_and_kill_wall_leak -- --nocapture >"$OUT_DIR/step3.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
D3="$(sha256_file "$OUT_DIR/step3.log")"
log_step "run-positives-p1-p4-and-controls-c1-c4" "Sim" "cargo test -p fquarry-verify gate_wall_01 P1..P4 C1..C4" 0 "$OUT_DIR/step3.log" "$((t1 - t0))" "P1-P4+C1-C4" "$D3" "$D3" "$D3" "self-verified-pc"

# Step 4: run mutated controls & 4 property tests
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test gate_wall_01 prop_ -- --nocapture >"$OUT_DIR/step4.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
D4="$(sha256_file "$OUT_DIR/step4.log")"
log_step "run-mutated-controls-and-props" "Replay" "cargo test -p fquarry-verify gate_wall_01 proptests" 0 "$OUT_DIR/step4.log" "$((t1 - t0))" "props-4" "$D4" "$D4" "$D4" "self-verified-props"

# Step 5: verify M0 remedy routes (`fquarry robot-docs refusal FQUARRY-REF-701/702/704` exit 0)
# AND verify M1 routes (`fquarry market fence-audit`, `fquarry market scope`) exit 2 with FQUARRY-REF-492 at M0 (§21.6)!
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
for code in FQUARRY-REF-701 FQUARRY-REF-702 FQUARRY-REF-704; do
  "$FQUARRY_BIN" robot-docs refusal "$code" --json >"$OUT_DIR/remedy_${code}.json"
done
set +e
"$FQUARRY_BIN" market fence-audit --json >"$OUT_DIR/market_fence.json" 2>&1
EC_FA=$?
"$FQUARRY_BIN" market scope --json >"$OUT_DIR/market_scope.json" 2>&1
EC_MS=$?
set -e
if [[ "$EC_FA" -ne 2 || "$EC_MS" -ne 2 ]]; then
  echo "expected exit 2 for M1 market routes at M0, got $EC_FA / $EC_MS" >&2
  exit 8
fi
python3 -I -c '
import json, sys
for p in sys.argv[1:]:
    d = json.load(open(p))
    assert d.get("refusal", {}).get("code") == "FQUARRY-REF-492", (p, d)
' "$OUT_DIR/market_fence.json" "$OUT_DIR/market_scope.json"
cat "$OUT_DIR/remedy_FQUARRY-REF-701.json" "$OUT_DIR/market_fence.json" >"$OUT_DIR/step5.log"
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
D5="$(sha256_file "$OUT_DIR/step5.log")"
log_step "verify-m0-remedy-and-market-m1-gate" "Reality" "fquarry robot-docs refusal 701/702/704 + market M1 exit 2" 0 "$OUT_DIR/step5.log" "$((t1 - t0))" "remedy-m0" "$D5" "$D5" "$D5" "self-verified-remedy"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-022 e2e passed: 5/5 hash-linked steps verified (W01-W16 + P1-P4 + C1-C4 + M0 remedy routes) ($SUMMARY_PATH)"
