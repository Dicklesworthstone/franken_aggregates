#!/usr/bin/env bash
# BD-068.01 whole-milestone collection & assembly e2e on a synthetic 3-stage milestone
# + M0 driver script verification (bd-068.sh, bd-025.sh) and the M0 scope check. Zero heredocs.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD068_01_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd068_01_e2e_$$}"
mkdir -p "$OUT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD068_01_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
VERIFY_BIN="${BD068_01_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd068_01_roster.json"

for bin in "$XTASK_BIN" "$VERIFY_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask and fquarry-verify first)" >&2
    exit 8
  fi
done

RUN_ID="${BD068_01_RUN_ID:-bd068-01-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" cmd_str="$2" ec="$3" out_file="$4" dur="$5" case_id="$6" in_dig="$7" exp_dig="$8" rcpt="$9"
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  det_json="$(python3 -I -c 'import json,sys; print(json.dumps({"case_id":sys.argv[1],"expected_digest":sys.argv[2],"inputs_digest":sys.argv[3],"receipt_id":sys.argv[4]}, sort_keys=True))' "$case_id" "$exp_dig" "$in_dig" "$rcpt")"
  "$XTASK_BIN" e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world Replay --command "$cmd_str" --exit-code "$ec" \
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json" \
    >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Step 1: register synthetic 3-stage milestone roster via Rust test & capture fixture digests
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test bd068_01_collect_and_assemble frozen_real_m0_roster_matches_section_45_3_and_excludes_collector_and_m0_m1 -- --nocapture >"$OUT_DIR/step1.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
S1_DIG="$(sha256_file "$OUT_DIR/step1.log")"
log_step "register-synthetic-roster" "cargo test -p fquarry-verify frozen_real_m0_roster" 0 "$OUT_DIR/step1.log" "$((t1 - t0))" "roster-freeze-m0" "$S1_DIG" "$S1_DIG" "self-verified-roster"

# Step 2: produce signed receipts & verify treatments/fallbacks/bootstrap
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test bd068_01_collect_and_assemble treatments_fallbacks_optional_dispositions_output_modes_and_bootstrap -- --nocapture >"$OUT_DIR/step2.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
S2_DIG="$(sha256_file "$OUT_DIR/step2.log")"
log_step "produce-three-receipts" "cargo test -p fquarry-verify treatments_and_receipts" 0 "$OUT_DIR/step2.log" "$((t1 - t0))" "signed-receipts" "$S2_DIG" "$S2_DIG" "self-verified-receipts"

# Step 3: collect on M1/M0 synthetic milestones + AC 10 out-of-process signer roundtrip (exit 0)
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
{
  cargo test -j 1 -p fquarry-verify --test bd068_01_collect_and_assemble m1_parameterized_shared_rows_dual_slots_and_assembly_check -- --nocapture
  BD068_01_XTASK_BIN="$XTASK_BIN" cargo test -j 1 -p fquarry-verify --test bd068_01_collect_and_assemble ac10_ -- --nocapture
} >"$OUT_DIR/step3.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
S3_DIG="$(sha256_file "$OUT_DIR/step3.log")"
log_step "collect-three-stage-exit-0" "cargo test -p fquarry-verify collect_and_ac10_xtask_signer_roundtrip" 0 "$OUT_DIR/step3.log" "$((t1 - t0))" "collect-exit-0" "$S3_DIG" "$S3_DIG" "self-verified-collect"

# Step 4: assemble, permutation/mutation properties, xtask signer custody tests, & AC 10 verify-only check (exit 0)
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
{
  cargo test -j 1 -p fquarry-verify --test bd068_01_collect_and_assemble prop_ -- --nocapture
  cargo test -j 1 -p xtask --test sign_collection_unit -- --nocapture
  cargo test -j 1 -p fquarry-verify --test verify_unit verifier_never_imports_or_links_steplog_check_log_or_signing_key_ac10 -- --nocapture
} >"$OUT_DIR/step4.log" 2>&1
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
S4_DIG="$(sha256_file "$OUT_DIR/step4.log")"
log_step "assemble-milestone-exit-0" "cargo test -p fquarry-verify assemble_props_ac10 + xtask sign_collection_unit" 0 "$OUT_DIR/step4.log" "$((t1 - t0))" "assemble-exit-0" "$S4_DIG" "$S4_DIG" "self-verified-assemble"

# Step 5: negative controls (each returning exit 8 in collect_milestone + CLI invalid input exit 8)
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
cargo test -j 1 -p fquarry-verify --test bd068_01_collect_and_assemble collection_all_negative_controls_and_reproduction_clears_hold -- --nocapture >"$OUT_DIR/step5.log" 2>&1
printf '{"bad":true}' >"$OUT_DIR/bad_collect.json"
set +e
BD068_COLLECT_INPUT="$OUT_DIR/bad_collect.json" BD068_VERIFY_BIN="$VERIFY_BIN" "$REPO_ROOT/tests/e2e/bd-068.sh" >"$OUT_DIR/bd068_neg.json" 2>&1
EC_068=$?
BD025_ASSEMBLE_INPUT="$OUT_DIR/bad_collect.json" BD025_VERIFY_BIN="$VERIFY_BIN" "$REPO_ROOT/tests/e2e/bd-025.sh" >"$OUT_DIR/bd025_neg.json" 2>&1
EC_025=$?
set -e
if [[ "$EC_068" -ne 8 || "$EC_025" -ne 8 ]]; then
  echo "expected exit 8 from malformed bd-068.sh/bd-025.sh inputs, got $EC_068 / $EC_025" >&2
  exit 8
fi
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
S5_DIG="$(sha256_file "$OUT_DIR/step5.log")"
log_step "neg-controls-exit-8" "cargo test negative controls + bd-068/025.sh exit 8" 8 "$OUT_DIR/step5.log" "$((t1 - t0))" "neg-controls" "$S5_DIG" "$S5_DIG" "self-verified-neg"

# Step 6: the exact M0 scope of this tree. tests/e2e/bd-067.sh runs the whole gate with its controls and the verifier.
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
SCOPE_CHECK=("$XTASK_BIN" check-allowlist --milestone M0 --stage-registry registries/m0_stage_keys.toml
  --runner-kind rch --runner-host "$(hostname)")
(cd "$REPO_ROOT" && env -i PATH="$PATH" "${SCOPE_CHECK[@]}") >"$OUT_DIR/bd067_live.json"
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
S6_DIG="$(sha256_file "$OUT_DIR/bd067_live.json")"
log_step "verify-m0-drivers-and-scope" "${SCOPE_CHECK[*]}" 0 "$OUT_DIR/bd067_live.json" "$((t1 - t0))" "bd067-exact-m0" "$S6_DIG" "$S6_DIG" "self-verified-bd067"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-068.01 e2e passed: 6/6 hash-linked steps verified + exact M0 scope check exit 0 ($SUMMARY_PATH)"
