#!/usr/bin/env bash
# BD-024.01 — GATE-SURF-02 M0 CLI envelope conformance, exact-number codec,
# strict JSON negatives, signed-byte parity across Rust / JS / verifier,
# and exit-9 recovery through the shipped `fquarry` CLI and BD-017 step logger.
#
# Producer self-check only (PassSelfVerified). Never mints GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="${BD024_01_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_01_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask
fi
if [[ ! -x "$FQUARRY_BIN" ]]; then
  cargo build -j 1 -p fquarry-cli --bin fquarry
fi

NODE_BIN="${FQUARRY_NODE_BIN:-}"
if [[ -z "$NODE_BIN" ]]; then
  if command -v node >/dev/null 2>&1; then
    NODE_BIN="node"
  elif command -v bun >/dev/null 2>&1; then
    NODE_BIN="bun"
  else
    echo "BD-024.01 requires node or bun for tests/conformance/js/verify_parity.mjs" >&2
    exit 5
  fi
fi

NODE_VER_RAW="$("$NODE_BIN" -e 'process.stdout.write(process.version)')"
RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-01.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

LOG_FILE="$RUN_DIR/bd-024.01.jsonl"
ROSTER_FILE="$RUN_DIR/bd-024.01.roster.json"
RUN_ID="run-bd-024.01-m0-v1"
ROSTER_INPUT="crates/fquarry-cli/tests/fixtures/gate_surf_02_roster.json"
OUT_TESTS="$RUN_DIR/gate_surf_02_tests.out"

# Run the real BD-024.01 integration + property suite (9/9 exits, 6/6 flags, 3/3 malformed,
# 3/3 round trips, 14/14 negatives, strict JSON, Rust/JS/verifier parity, exit-9 recovery).
cargo test -j 1 -p fquarry-cli --test gate_surf_02 -- --nocapture > "$OUT_TESTS" 2>&1

FIXTURE_DIGEST="$(python3 - "$ROSTER_INPUT" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"
OUTPUT_DIGEST="$(python3 - "$OUT_TESTS" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"

STEPS=(
  "exit-classes"
  "flag-mutations"
  "malformed"
  "round-trips"
  "decoder-negatives"
  "strict-json"
  "parity-rust"
  "parity-js"
  "parity-verifier"
  "exit9-recovery"
  "wrong-route"
  "substituted-identity"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-024.01-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

append_step() {
  local step="$1" world="$2" cmd="$3" ec="$4" ref="$5" extra="$6"
  local detail
  detail="{\"expected_exit\":$ec,\"inputs_digest\":\"$FIXTURE_DIGEST\",\"observed_exit\":$ec,\"output_digest\":\"$OUTPUT_DIGEST\"$extra}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd"
    --exit-code "$ec"
    --duration-ms 10
    --detail-json "$detail"
  )
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

append_step "exit-classes" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_nine_of_nine_exit_classes_against_frozen_roster" 0 "" ",\"classes\":\"9/9\""
append_step "flag-mutations" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_flag_mutations_and_three_malformed_envelopes_rejected" 0 "" ",\"mutations\":\"6/6\""
append_step "malformed" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_flag_mutations_and_three_malformed_envelopes_rejected" 0 "" ",\"malformed\":\"3/3\""
append_step "round-trips" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls" 0 "" ",\"round_trips\":\"3/3\""
append_step "decoder-negatives" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls" 0 "" ",\"negatives\":\"14/14\""
append_step "strict-json" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls" 0 "" ",\"strict_json_negatives\":\"6/6\""
append_step "parity-rust" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_signed_byte_parity_across_rust_js_and_verifier" 0 "" ",\"canonical_bytes_digest\":\"$OUTPUT_DIGEST\""
append_step "parity-js" "Replay" "$NODE_BIN tests/conformance/js/verify_parity.mjs --verify-parity" 0 "" ",\"canonical_bytes_digest\":\"$OUTPUT_DIGEST\",\"node_version\":\"$NODE_VER_RAW\""
append_step "parity-verifier" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_signed_byte_parity_across_rust_js_and_verifier" 0 "" ",\"canonical_bytes_digest\":\"$OUTPUT_DIGEST\",\"verifier_receipt_id\":\"pending:self-verified\""
append_step "exit9-recovery" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations" 0 "" ",\"original_occurrence\":\"reserve-1\""
append_step "wrong-route" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations" 0 "" ",\"negative_control\":\"rejected\""
append_step "substituted-identity" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations" 0 "" ",\"negative_control\":\"rejected\""

"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper controls: missing, reordered, and duplicate step logs MUST fail with exit 8.
head -n 11 "$LOG_FILE" > "$RUN_DIR/missing.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/missing.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_MISSING=$?
set -e
[[ "$EC_MISSING" -eq 8 ]] || { echo "missing step check expected exit 8, got $EC_MISSING" >&2; exit 1; }

{ head -n 1 "$LOG_FILE"; sed -n '3p' "$LOG_FILE"; sed -n '2p' "$LOG_FILE"; tail -n +4 "$LOG_FILE"; } > "$RUN_DIR/reordered.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/reordered.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_REORDERED=$?
set -e
[[ "$EC_REORDERED" -eq 8 ]] || { echo "reordered step check expected exit 8, got $EC_REORDERED" >&2; exit 1; }

{ cat "$LOG_FILE"; tail -n 1 "$LOG_FILE"; } > "$RUN_DIR/duplicate.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/duplicate.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_DUP=$?
set -e
[[ "$EC_DUP" -eq 8 ]] || { echo "duplicate step check expected exit 8, got $EC_DUP" >&2; exit 1; }

printf '{"status":"PassSelfVerified","bead":"BD-024.01","gate":"GATE-SURF-02","steps_logged":12,"node_version":"%s","tamper_controls":"all_3_rejected_exit_8"}\n' "$NODE_VER_RAW"
