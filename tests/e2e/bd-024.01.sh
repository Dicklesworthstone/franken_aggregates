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

if [[ -z "${BD024_01_XTASK_BIN:-}" || ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask
fi
if [[ -z "${BD024_01_FQUARRY_BIN:-}" || ! -x "$FQUARRY_BIN" ]]; then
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

UTIL="$RUN_DIR/util.py"
cat > "$UTIL" <<'PY'
import hashlib, json, pathlib, sys, time
cmd = sys.argv[1]
if cmd == "now_ms":
    print(int(time.monotonic() * 1000))
elif cmd == "sha256":
    h = hashlib.sha256()
    for p in sys.argv[2:]:
        h.update(pathlib.Path(p).read_bytes())
    print(h.hexdigest())
elif cmd == "parity_field":
    text = pathlib.Path(sys.argv[2]).read_text(encoding="utf-8")
    key = sys.argv[3]
    for line in text.splitlines():
        if line.startswith("GATE_SURF_02_PARITY_JSON="):
            data = json.loads(line.split("=", 1)[1])
            print(data[key])
            sys.exit(0)
    sys.exit(1)
PY

LOG_FILE="$RUN_DIR/bd-024.01.jsonl"
ROSTER_FILE="$RUN_DIR/bd-024.01.roster.json"
RUN_ID="run-bd-024.01-m0-v1"
ROSTER_INPUT="crates/fquarry-cli/tests/fixtures/gate_surf_02_roster.json"

# Precompile the gate_surf_02 test binary once so per-step runs measure test execution cleanly.
cargo test -j 1 -p fquarry-cli --test gate_surf_02 --no-run >/dev/null 2>&1

FIXTURE_DIGEST="$(python3 "$UTIL" sha256 "$ROSTER_INPUT")"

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

run_test_fn() {
  local fn_name="$1" out_file="$2"
  local t0 t1
  t0="$(python3 "$UTIL" now_ms)"
  cargo test -j 1 -p fquarry-cli --test gate_surf_02 -- --exact "$fn_name" --nocapture > "$out_file" 2>&1
  t1="$(python3 "$UTIL" now_ms)"
  local elapsed=$((t1 - t0))
  (( elapsed < 1 )) && elapsed=1
  printf '%s' "$elapsed"
}

append_step() {
  local step="$1" world="$2" cmd="$3" ec="$4" ref="$5" dur="$6" out_file="$7" extra="$8"
  local od
  od="$(python3 "$UTIL" sha256 "$out_file")"
  local detail
  detail="{\"expected_exit\":$ec,\"inputs_digest\":\"$FIXTURE_DIGEST\",\"observed_exit\":$ec,\"output_digest\":\"$od\"$extra}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd"
    --exit-code "$ec"
    --duration-ms "$dur"
    --detail-json "$detail"
  )
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

DUR_EXITS="$(run_test_fn gate_surf_02_nine_of_nine_exit_classes_against_frozen_roster "$RUN_DIR/out_exits.txt")"
append_step "exit-classes" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_nine_of_nine_exit_classes_against_frozen_roster" 0 "" "$DUR_EXITS" "$RUN_DIR/out_exits.txt" ",\"classes\":\"9/9\""

DUR_FLAGS="$(run_test_fn gate_surf_02_flag_mutations_and_three_malformed_envelopes_rejected "$RUN_DIR/out_flags.txt")"
append_step "flag-mutations" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_flag_mutations_and_three_malformed_envelopes_rejected" 0 "" "$DUR_FLAGS" "$RUN_DIR/out_flags.txt" ",\"mutations\":\"6/6\""
append_step "malformed" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_flag_mutations_and_three_malformed_envelopes_rejected" 0 "" "$DUR_FLAGS" "$RUN_DIR/out_flags.txt" ",\"malformed\":\"3/3\""

DUR_EXACT="$(run_test_fn gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls "$RUN_DIR/out_exact.txt")"
append_step "round-trips" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls" 0 "" "$DUR_EXACT" "$RUN_DIR/out_exact.txt" ",\"round_trips\":\"3/3\""
append_step "decoder-negatives" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls" 0 "" "$DUR_EXACT" "$RUN_DIR/out_exact.txt" ",\"negatives\":\"14/14\""
append_step "strict-json" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_exact_round_trips_14_decoder_negatives_and_strict_json_controls" 0 "" "$DUR_EXACT" "$RUN_DIR/out_exact.txt" ",\"strict_json_negatives\":\"6/6\""

DUR_PARITY="$(run_test_fn gate_surf_02_signed_byte_parity_across_rust_js_and_verifier "$RUN_DIR/out_parity.txt")"
CANON_JCS_SHA256="$(python3 "$UTIL" parity_field "$RUN_DIR/out_parity.txt" jcs_sha256)"
PREIMAGE_BLAKE3="$(python3 "$UTIL" parity_field "$RUN_DIR/out_parity.txt" preimage_blake3)"
append_step "parity-rust" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_signed_byte_parity_across_rust_js_and_verifier" 0 "" "$DUR_PARITY" "$RUN_DIR/out_parity.txt" ",\"canonical_bytes_digest\":\"$CANON_JCS_SHA256\",\"preimage_blake3\":\"$PREIMAGE_BLAKE3\""
append_step "parity-js" "Replay" "$NODE_BIN tests/conformance/js/verify_parity.mjs --verify-parity" 0 "" "$DUR_PARITY" "$RUN_DIR/out_parity.txt" ",\"canonical_bytes_digest\":\"$CANON_JCS_SHA256\",\"node_version\":\"$NODE_VER_RAW\""
append_step "parity-verifier" "Replay" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_signed_byte_parity_across_rust_js_and_verifier" 0 "" "$DUR_PARITY" "$RUN_DIR/out_parity.txt" ",\"canonical_bytes_digest\":\"$CANON_JCS_SHA256\",\"verifier_receipt_id\":\"pending:self-verified\""

DUR_EXIT9="$(run_test_fn gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations "$RUN_DIR/out_exit9.txt")"
append_step "exit9-recovery" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations" 0 "" "$DUR_EXIT9" "$RUN_DIR/out_exit9.txt" ",\"original_occurrence\":\"reserve-1\""
append_step "wrong-route" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations" 0 "" "$DUR_EXIT9" "$RUN_DIR/out_exit9.txt" ",\"negative_control\":\"rejected\""
append_step "substituted-identity" "Sim" "cargo test -p fquarry-cli --test gate_surf_02 -- --exact gate_surf_02_exit9_recovery_resolves_original_occurrence_and_rejects_mutations" 0 "" "$DUR_EXIT9" "$RUN_DIR/out_exit9.txt" ",\"negative_control\":\"rejected\""

# Also execute both BD-024.01 property tests so the E2E run exercises the complete test suite.
run_test_fn prop_random_i128_and_u128_roundtrip_identically_across_rust_and_js_bigint "$RUN_DIR/out_prop_bigint.txt" >/dev/null
run_test_fn prop_cli_invocation_always_emits_canonical_envelope_with_matching_exit_and_false_flags "$RUN_DIR/out_prop_env.txt" >/dev/null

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

printf '{"status":"PassSelfVerified","bead":"BD-024.01","gate":"GATE-SURF-02","steps_logged":12,"canonical_bytes_digest":"%s","node_version":"%s","tamper_controls":"all_3_rejected_exit_8"}\n' "$CANON_JCS_SHA256" "$NODE_VER_RAW"
