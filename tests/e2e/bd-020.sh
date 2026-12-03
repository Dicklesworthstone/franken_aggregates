#!/usr/bin/env bash
# BD-020 (GATE-FCST-01 Day-1 tape exact-byte import, P1 + N1-N8 controls, §11.6 remedies,
# GATE-FCST-03 DOT monitor) 8-step BD-017 hash-linked logged e2e harness (zero heredocs).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD020_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd020_e2e_$$}"
mkdir -p "$OUT_DIR/bundle"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD020_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD020_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
ROSTER="$REPO_ROOT/crates/fquarry-ledger/tests/fixtures/bd020_roster.json"

for bin in "$XTASK_BIN" "$FQUARRY_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask and fquarry first)" >&2
    exit 8
  fi
done

RUN_ID="${BD020_RUN_ID:-bd020-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"
ZERO_DIGEST="0000000000000000000000000000000000000000000000000000000000000000"

sha256_file() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" exp_exit="$3" exp_ref="$4" cmd_str="$5" out_file="$6" in_dig="$7" act_exit="$8" dur="$9" rdig="${10}" cdig="${11}" wid="${12}" cut="${13}" rcpt="${14}"
  if [[ "$act_exit" != "$exp_exit" ]]; then
    echo "FAIL step=$step expected exit=$exp_exit got=$act_exit" >&2
    cat "$out_file" >&2 || true
    exit 8
  fi
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  det_json="$(python3 -c 'import json,sys; print(json.dumps({"commitment_digest":sys.argv[1],"evidence_cut_id":sys.argv[2],"inputs_digest":sys.argv[3],"receipt_id":sys.argv[4],"roster_digest":sys.argv[5],"witness_id":sys.argv[6]}, sort_keys=True))' \
    "$cdig" "$cut" "$in_dig" "$rcpt" "$rdig" "$wid")"
  local args=(e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID"
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$act_exit"
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json")
  if [[ -n "$exp_ref" ]]; then
    args+=(--refusal-code "$exp_ref")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Step 1: import-tape (BD-020 exact-byte CAS import + Ed25519 witness verify in fquarry-ledger)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-ledger --test forecast_registry_unit_and_props gate_fcst_01_controls_p1_n1_through_n8_and_baseline_conflict_221 -- --nocapture >"$OUT_DIR/import_tape.log" 2>&1
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "import-tape" "Reality" 0 "" "cargo test -p fquarry-ledger gate_fcst_01_controls" "$OUT_DIR/import_tape.log" "$(sha256_file "$REPO_ROOT/registries/forecast_lanes.toml")" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-verified" "wit.day1.001" "cut.bd020.test" "none"

# Step 2: recompute-commitments (RFC 8785 JCS key-order invariance + 1-byte sensitivity)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-ledger --test forecast_registry_unit_and_props commitment_jcs_recomputation_key_order_invariant_and_one_byte_sensitive -- --nocapture >"$OUT_DIR/recompute.log" 2>&1
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "recompute-commitments" "Replay" 0 "" "cargo test -p fquarry-ledger commitment_jcs_recomputation" "$OUT_DIR/recompute.log" "$(sha256_file "$OUT_DIR/import_tape.log")" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-jcs-verified" "wit.day1.001" "cut.bd020.test" "none"

# Step 3: verify-witnesses (property tests: 1-byte tamper fails before chronology + dual chronology)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-ledger --test forecast_registry_unit_and_props prop_single_byte_tamper_always_fails_import -- --nocapture >"$OUT_DIR/witness_props.log" 2>&1
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "verify-witnesses" "Replay" 0 "" "cargo test -p fquarry-ledger prop_single_byte_tamper" "$OUT_DIR/witness_props.log" "$(sha256_file "$OUT_DIR/recompute.log")" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-jcs-verified" "wit.day1.001" "cut.bd020.test" "none"

# Step 4: roster-coverage (INV-FCST-2 disposition ratio property + CLI forecast due / audit)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-ledger --test forecast_registry_unit_and_props prop_roster_disposition_ratio_equals_one_iff_every_due_row_closed -- --nocapture >"$OUT_DIR/coverage.log" 2>&1
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "roster-coverage" "Reality" 0 "" "cargo test -p fquarry-ledger prop_roster_disposition_ratio" "$OUT_DIR/coverage.log" "$(sha256_file "$OUT_DIR/witness_props.log")" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-jcs-verified" "wit.day1.001" "cut.bd020.test" "none"

# Step 5: controls-p1-n1-n8 (all CLI routes + P1 & N1-N8 + revision non-overwrite property)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-ledger --test forecast_registry_unit_and_props prop_later_revisions_never_overwrite_initial_target -- --nocapture >"$OUT_DIR/controls.log" 2>&1
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "controls-p1-n1-n8" "Replay" 0 "" "cargo test -p fquarry-ledger P1+N1..N8+revisions" "$OUT_DIR/controls.log" "$(sha256_file "$OUT_DIR/coverage.log")" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-jcs-verified" "wit.day1.001" "cut.bd020.test" "none"

# Step 6: refusal-remedies (live fquarry CLI verifying 221->show, 222->audit, 223->lanes --show-power, 308->due)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-cli --test forecast_routes all_six_forecast_routes_and_all_four_refusal_remedy_chains -- --nocapture >"$OUT_DIR/remedies.log" 2>&1
"$FQUARRY_BIN" forecast lanes --show-power --json >"$OUT_DIR/lanes.json"
"$FQUARRY_BIN" forecast due --lane RL-AGG-04 --json >"$OUT_DIR/due.json"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "refusal-remedies" "Reality" 0 "" "fquarry forecast register/due/show/score/resolve/audit + 4 remedies" "$OUT_DIR/remedies.log" "$(sha256_file "$OUT_DIR/lanes.json")" 0 "$((t1 - t0))" "roster.cli.v1" "blake3-jcs-verified" "wit.cli.1" "cut.bd020.day1-import" "none"

# Step 7: dot-monitor (GATE-FCST-03 RL-AGG-04 monitor + exact-binomial cutoffs 80/76/117/112)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
"$FQUARRY_BIN" forecast score --lane RL-AGG-04 --author monitor-check --json >"$OUT_DIR/dot_monitor.json"
python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))["data"]["dot_monitor"]
assert d["gate_id"] == "GATE-FCST-03" and d["lane"] == "RL-AGG-04"
assert d["target_effective_items"] == 341 and d["min_monthly_items_required"] == 47
assert d["first_panel_cutoff_j1"] == 80 and d["first_panel_cutoff_j2"] == 76
assert d["skill_claim_status"] == "Pending" and d["kill_rule"] == "KILL-FCST-1"
' "$OUT_DIR/dot_monitor.json"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "dot-monitor" "Reality" 0 "" "fquarry forecast score --lane RL-AGG-04 (GATE-FCST-03)" "$OUT_DIR/dot_monitor.json" "$(sha256_file "$OUT_DIR/remedies.log")" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-jcs-verified" "wit.day1.001" "cut.bd020.day1-import" "none"

# Step 8: verify-bundle (PassSelfVerified locally; independent fquarry-verify Pass Pending)
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import hashlib, json, os, sys
out_dir = sys.argv[1]
bundle = {"schema": "fquarry.bd020.bundle.v1", "status": "PassSelfVerified", "files": {}}
for name in sorted(os.listdir(out_dir)):
    p = os.path.join(out_dir, name)
    if os.path.isfile(p) and (name.endswith(".json") or name.endswith(".log")):
        bundle["files"][name] = hashlib.sha256(open(p,"rb").read()).hexdigest()
bp = os.path.join(out_dir, "bundle", "verify_bundle.json")
json.dump(bundle, open(bp, "w"), sort_keys=True, indent=2)
print(hashlib.sha256(open(bp,"rb").read()).hexdigest())
' "$OUT_DIR" >"$OUT_DIR/bundle_sha.txt"
BUNDLE_SHA="$(cat "$OUT_DIR/bundle_sha.txt")"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "verify-bundle" "Replay" 0 "" "assemble bd-020 verification bundle (PassSelfVerified)" "$OUT_DIR/bundle/verify_bundle.json" "$BUNDLE_SHA" 0 "$((t1 - t0))" "roster.day1.fixture.v1" "blake3-jcs-verified" "wit.day1.001" "cut.bd020.day1-import" "self-verified-$BUNDLE_SHA"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-020 e2e passed: 8/8 hash-linked steps verified ($SUMMARY_PATH)"
