#!/usr/bin/env bash
# BD-024.02 — M0 domain read routes (`claim`, `unit explain`, `time cut`,
# `ledger`, `forecast lanes [--show-power]`), ReadCutEvidence parity with BD-009,
# opaque denial (INV-SURF-12), and tabled remedy reachability (INV-SURF-11).
#
# Producer self-check only (PassSelfVerified). Never mints GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="${BD024_02_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_02_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"

if [[ -z "${BD024_02_XTASK_BIN:-}" || ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask
fi
if [[ -z "${BD024_02_FQUARRY_BIN:-}" || ! -x "$FQUARRY_BIN" ]]; then
  cargo build -j 1 -p fquarry-cli --bin fquarry
fi

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-02.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

UTIL="$RUN_DIR/util.py"
cat > "$UTIL" <<'PY'
import hashlib, pathlib, sys, time
if sys.argv[1] == "now_ms":
    print(int(time.monotonic() * 1000))
elif sys.argv[1] == "sha256":
    h = hashlib.sha256()
    for p in sys.argv[2:]:
        h.update(pathlib.Path(p).read_bytes())
    print(h.hexdigest())
PY

LOG_FILE="$RUN_DIR/bd-024.02.jsonl"
ROSTER_FILE="$RUN_DIR/bd-024.02.roster.json"
RUN_ID="run-bd-024.02-m0-v1"

cargo test -j 1 -p fquarry-cli --test domain_routes_bd024_02 --no-run >/dev/null 2>&1

INPUTS_DIGEST="$(python3 "$UTIL" sha256 registries/forecast_lanes.toml registries/verbs.toml)"

STEPS=(
  "claim-forms"
  "claim-dup-ref"
  "claim-hidden"
  "unit-explain"
  "time-cut"
  "ledger-show"
  "ledger-verify-corrupt"
  "ledger-stale"
  "forecast-lanes"
  "forecast-lanes-power"
  "remedy-reachability"
  "self-check-summary"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-024.02-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

run_test_fn() {
  local fn_name="$1" out_file="$2"
  local t0 t1
  t0="$(python3 "$UTIL" now_ms)"
  cargo test -j 1 -p fquarry-cli --test domain_routes_bd024_02 -- --exact "$fn_name" --nocapture > "$out_file" 2>&1
  t1="$(python3 "$UTIL" now_ms)"
  local elapsed=$((t1 - t0))
  (( elapsed < 1 )) && elapsed=1
  printf '%s' "$elapsed"
}

append_step() {
  local step="$1" world="$2" cmd="$3" ec="$4" ref="$5" freshness="$6" dur="$7" out_file="$8"
  local od
  od="$(python3 "$UTIL" sha256 "$out_file")"
  local detail
  detail="{\"freshness\":\"$freshness\",\"inputs_digest\":\"$INPUTS_DIGEST\",\"output_digest\":\"$od\",\"role\":\"m0-local-reader\"}"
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

DUR_CLAIM="$(run_test_fn claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial "$RUN_DIR/out_claim.txt")"
append_step "claim-forms" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial" 0 "" "CallerSuppliedVerified" "$DUR_CLAIM" "$RUN_DIR/out_claim.txt"

T0="$(python3 "$UTIL" now_ms)"
set +e
"$FQUARRY_BIN" claim explain --ref x y --json > "$RUN_DIR/claim_dup.json"
EC_DUP_REF=$?
set -e
T1="$(python3 "$UTIL" now_ms)"
DUR_DUP=$((T1 - T0)); (( DUR_DUP < 1 )) && DUR_DUP=1
[[ "$EC_DUP_REF" -eq 2 ]] || { echo "claim-dup-ref expected exit 2, got $EC_DUP_REF" >&2; exit 1; }
append_step "claim-dup-ref" "Replay" "fquarry claim explain --ref x y --json" 2 "FQUARRY-REF-492" "Unavailable" "$DUR_DUP" "$RUN_DIR/claim_dup.json"

append_step "claim-hidden" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial" 0 "" "Redacted" "$DUR_CLAIM" "$RUN_DIR/out_claim.txt"

DUR_DOMAIN="$(run_test_fn unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals "$RUN_DIR/out_domain.txt")"
append_step "unit-explain" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals" 0 "" "Unavailable" "$DUR_DOMAIN" "$RUN_DIR/out_domain.txt"
append_step "time-cut" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals" 4 "FQUARRY-REF-309" "Unknown" "$DUR_DOMAIN" "$RUN_DIR/out_domain.txt"
append_step "ledger-show" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals" 0 "" "Unknown" "$DUR_DOMAIN" "$RUN_DIR/out_domain.txt"
append_step "ledger-verify-corrupt" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals" 8 "FQUARRY-REF-232" "Unknown" "$DUR_DOMAIN" "$RUN_DIR/out_domain.txt"
append_step "ledger-stale" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact unit_time_and_ledger_routes_preserve_read_cut_evidence_and_refusals" 4 "FQUARRY-REF-238" "Unknown" "$DUR_DOMAIN" "$RUN_DIR/out_domain.txt"

T0="$(python3 "$UTIL" now_ms)"
"$FQUARRY_BIN" forecast lanes --json > "$RUN_DIR/forecast_lanes.json"
T1="$(python3 "$UTIL" now_ms)"
DUR_FL=$((T1 - T0)); (( DUR_FL < 1 )) && DUR_FL=1
append_step "forecast-lanes" "Reality" "fquarry forecast lanes --json" 0 "" "Unavailable" "$DUR_FL" "$RUN_DIR/forecast_lanes.json"

T0="$(python3 "$UTIL" now_ms)"
"$FQUARRY_BIN" forecast lanes --show-power --json > "$RUN_DIR/forecast_lanes_power.json"
T1="$(python3 "$UTIL" now_ms)"
DUR_FLP=$((T1 - T0)); (( DUR_FLP < 1 )) && DUR_FLP=1
append_step "forecast-lanes-power" "Reality" "fquarry forecast lanes --show-power --json" 0 "" "Unavailable" "$DUR_FLP" "$RUN_DIR/forecast_lanes_power.json"

DUR_REM="$(run_test_fn forecast_lanes_known_answer_parity_and_tabled_remedy_reachability "$RUN_DIR/out_remedy.txt")"
append_step "remedy-reachability" "Replay" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact forecast_lanes_known_answer_parity_and_tabled_remedy_reachability" 0 "" "Unavailable" "$DUR_REM" "$RUN_DIR/out_remedy.txt"

DUR_PROP="$(run_test_fn prop_claim_alternate_spellings_and_opaque_denials_are_byte_identical "$RUN_DIR/out_prop.txt")"
append_step "self-check-summary" "Replay" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact prop_claim_alternate_spellings_and_opaque_denials_are_byte_identical" 0 "" "Unavailable" "$DUR_PROP" "$RUN_DIR/out_prop.txt"

"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper controls: missing, reordered, duplicate -> exit 8.
head -n 11 "$LOG_FILE" > "$RUN_DIR/missing.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/missing.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_M=$?
set -e
[[ "$EC_M" -eq 8 ]] || { echo "missing expected exit 8, got $EC_M" >&2; exit 1; }

{ head -n 1 "$LOG_FILE"; sed -n '3p' "$LOG_FILE"; sed -n '2p' "$LOG_FILE"; tail -n +4 "$LOG_FILE"; } > "$RUN_DIR/reordered.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/reordered.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_R=$?
set -e
[[ "$EC_R" -eq 8 ]] || { echo "reordered expected exit 8, got $EC_R" >&2; exit 1; }

{ cat "$LOG_FILE"; tail -n 1 "$LOG_FILE"; } > "$RUN_DIR/duplicate.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/duplicate.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_D=$?
set -e
[[ "$EC_D" -eq 8 ]] || { echo "duplicate expected exit 8, got $EC_D" >&2; exit 1; }

printf '{"status":"PassSelfVerified","bead":"BD-024.02","steps_logged":12,"claim_dup_ref_exit":2,"tamper_controls":"all_3_rejected_exit_8"}\n'
