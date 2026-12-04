#!/usr/bin/env bash
# BD-016 (fq-wic) real logged end-to-end verification script for GATE-FA-01 M0
# (`455fd0fd5f3a4b512f54685e96249924362e4385`).
#
# Drives pre-built Rust binaries ONLY (`xtask`, `fquarry-verify`, and example
# `gate_fa_01_case`), logs all 18 steps through `xtask e2e-log` against the
# preregistered BD-017 roster (`bd016_roster.json`), runs live
# `fquarry-verify bundle --trust` on a signed positive bundle plus 5 mutated
# bundles (omitted, reordered, duplicated, altered-expected, poisoned-input;
# exit 8 each), and verifies omitted/reordered step logs fail `e2e-log check`
# with exit 8.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD016_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd016_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD016_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
VERIFY_BIN="${BD016_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD016_CASE_BIN:-$TARGET_DIR/debug/examples/gate_fa_01_case}"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd016_roster.json"
FA_PIN="455fd0fd5f3a4b512f54685e96249924362e4385"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry-verify, and example gate_fa_01_case first)" >&2
    exit 5
  fi
done

RUN_ID="${BD016_RUN_ID:-bd016-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd016_work_XXXXXX")" || exit 5
VERIFIER_DIR=""
TWO_USER_MODE="false"

# shellcheck disable=SC2329
cleanup() {
  if [[ "$TWO_USER_MODE" == "true" && -n "$VERIFIER_DIR" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" chmod -R u+rwx "$VERIFIER_DIR" 2>/dev/null || true
    sudo -n -u "$VERIFIER_OS_USER" rm -rf "$VERIFIER_DIR" 2>/dev/null || true
  fi
  chmod -R u+rwx "$WORKDIR" 2>/dev/null || true
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

chmod 0755 "$WORKDIR"
BUNDLES_DIR="${WORKDIR}/bundles"
STAGING_TRUST_DIR="${WORKDIR}/staging_trust"
mkdir -p "$BUNDLES_DIR" "$STAGING_TRUST_DIR"
chmod 0755 "$BUNDLES_DIR"

CURRENT_USER="$(id -un)"
PRODUCER_OS_USER="${FQUARRY_PRODUCER_USER:-$CURRENT_USER}"
VERIFIER_OS_USER="${FQUARRY_VERIFIER_USER:-$CURRENT_USER}"
CUSTODY_MODE="single_os_user_local_pass_self_verified"
if [[ "$PRODUCER_OS_USER" != "$VERIFIER_OS_USER" ]]; then
  if sudo -n -u "$VERIFIER_OS_USER" true 2>/dev/null; then
    TWO_USER_MODE="true"
    CUSTODY_MODE="two_os_user_separated_custody"
  else
    PRODUCER_OS_USER="$CURRENT_USER"
    VERIFIER_OS_USER="$CURRENT_USER"
  fi
fi

as_verifier() {
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" "$@"
  else
    "$@"
  fi
}

if [[ "$TWO_USER_MODE" == "true" ]]; then
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd016_ver_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" cmd_str="$3" ec="$4" dur="$5" out_dig_json="$6" det_json="$7" ref_code="${8:-}"
  local args=(
    e2e-log step
    --log "$LOG_PATH"
    --roster "$ROSTER"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd_str"
    --exit-code "$ec"
    --duration-ms "$dur"
    --output-digests-json "$out_dig_json"
    --detail-json "$det_json"
  )
  if [[ -n "$ref_code" && "$ref_code" != "None" && "$ref_code" != "null" ]]; then
    args+=(--refusal-code "$ref_code")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

run_case_step() {
  local step="$1" world="$2"
  local out_file="$OUT_DIR/${step}.json"
  local t0 t1 ec ref_code out_dig_json det_json
  t0="$(now_ms)"
  "$CASE_BIN" step "$step" >"$out_file"
  t1="$(now_ms)"
  ec="$(python3 -I -c 'import json,sys; print(int(json.load(open(sys.argv[1]))["exit_code"]))' "$out_file")"
  ref_code="$(python3 -I -c 'import json,sys; v=json.load(open(sys.argv[1])).get("refusal_code"); print("" if v is None else v)' "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); print(json.dumps({sys.argv[2]: d["output_digest"]}, sort_keys=True, separators=(",",":")))' "$out_file" "$step")"
  det_json="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["fa_pin"] == sys.argv[2], f"pin mismatch: {d}"
assert len(d["binary_digest"]) == 64 and len(d["inputs_digest"]) == 64 and len(d["output_digest"]) == 64
det = {
    "binary_digest": d["binary_digest"],
    "effect_count": d["effect_count"],
    "fa_pin": d["fa_pin"],
    "inputs_digest": d["inputs_digest"],
    "measured_byte_count": d["measured_byte_count"],
    "receipt_id": d["receipt_id"],
    "upstream_fa_ref": d["upstream_fa_ref"],
}
print(json.dumps(det, sort_keys=True, separators=(",", ":")))
' "$out_file" "$FA_PIN")"
  log_step "$step" "$world" "gate_fa_01_case step ${step}" "$ec" "$((t1 - t0))" "$out_dig_json" "$det_json" "$ref_code"
}

# Steps 1-9: KAT-AGG-16 cases 1..8 + wrong-branch TRUNK negative
run_case_step "kat16-01-111-rows-accepted" "Sim"
run_case_step "kat16-02-112-and-128-rows-cap-refused" "Sim"
run_case_step "kat16-03-129-rows-and-33-legs-refused" "Sim"
run_case_step "kat16-04-bounded-padded-json-canonicalized" "Sim"
run_case_step "kat16-05-dimensions-and-extra-field" "Sim"
run_case_step "kat16-06-self-review-and-grant-refusal-map" "Sim"
run_case_step "kat16-07-slot-recovery-and-receipt-pin" "Sim"
run_case_step "kat16-08-rotated-capability-read-miss-exit-9" "Sim"
run_case_step "kat16-09-wrong-branch-trunk-negative" "Sim"

# Steps 10-16: KAT-AGG-19 local positive + Controls 1..6 + native half Ineligible
run_case_step "kat19-local-positive" "Replay"
run_case_step "kat19-local-ctrl-1-missing-c3" "Replay"
run_case_step "kat19-local-ctrl-2-extra-c4" "Replay"
run_case_step "kat19-local-ctrl-3-equal-gross-swap" "Replay"
run_case_step "kat19-local-ctrl-4-empty-roster-no-decl" "Replay"
run_case_step "kat19-local-ctrl-5-byte-tamper" "Replay"
run_case_step "kat19-local-ctrl-6-source-truth-and-native-ineligible" "Replay"

# Emit real Ed25519-signed VerifyBundle + 5 mutated bundles using Rust ed25519-dalek + real disk binary digest
BUNDLE_META="$OUT_DIR/bundle_meta.json"
EMIT_ARGS=(emit-bundles --out-dir "$BUNDLES_DIR" --trust-out "${STAGING_TRUST_DIR}/trust_root.json" --host "$ACTUAL_HOST" --verify-bin "$VERIFY_BIN")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  EMIT_ARGS+=(--two-user)
fi
"$CASE_BIN" "${EMIT_ARGS[@]}" >"$BUNDLE_META"

IFS='|' read -r STAGE_DIGEST VERIFY_BIN_DIGEST POS_ID OMIT_ID ALT_ID POISON_ID <<<"$(python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
print("|".join([m["stage_digest"], m["verify_bin_digest"], m["positive_bundle_id"], m["mutated_omit_id"], m["mutated_altered_id"], m["mutated_poisoned_id"]]))
' "$BUNDLE_META")"

TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
chmod 0644 "${STAGING_TRUST_DIR}/trust_root.json"
as_verifier install -m 0600 "${STAGING_TRUST_DIR}/trust_root.json" "$TRUST_ROOT" || exit 7

run_verify() {
  local bundle_file="$1"
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  else
    env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  fi
}

# Step 17: verify-bundle (live positive `fquarry-verify bundle --trust`)
t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-FA-01 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
rcpt = v["Pass"]["independent_rerun"]
assert rcpt.startswith("rcpt:verify:") and len(rcpt) == len("rcpt:verify:") + 64 and not rcpt.startswith("self-verified"), f"invalid receipt_id: {rcpt}"
print(rcpt)
' <<<"$VERIFY_OUT")"

log_step "verify-bundle" "Replay" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" 0 "$((t1 - t0))" \
  "{\"positive_bundle\":\"${POS_ID}\",\"stage_digest\":\"${STAGE_DIGEST}\"}" \
  "{\"binary_digest\":\"${VERIFY_BIN_DIGEST}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"effect_count\":1,\"fa_pin\":\"${FA_PIN}\",\"inputs_digest\":\"${POS_ID}\",\"measured_byte_count\":8168,\"receipt_id\":\"${RECEIPT_ID}\",\"runner_host\":\"${ACTUAL_HOST}\",\"stage_digest\":\"${STAGE_DIGEST}\",\"upstream_fa_ref\":null}"

# Step 18: verify-mutated-bundles (5 mutated bundles MUST ALL exit 8 through `fquarry-verify bundle`)
t0="$(now_ms)"
for mfile in mutated_omit.json mutated_reorder.json mutated_duplicate.json mutated_altered_expected.json mutated_poisoned_input.json; do
  set +e
  M_OUT="$(run_verify "${BUNDLES_DIR}/${mfile}")"
  M_RC=$?
  set -e
  if [[ "$M_RC" -ne 8 ]]; then
    echo "ERROR: mutated bundle ${mfile} exited ${M_RC}, expected 8: ${M_OUT}" >&2
    exit 8
  fi
done
t1="$(now_ms)"
log_step "verify-mutated-bundles" "Replay" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} (5 mutated bundles: omit, reorder, duplicate, altered-expected, poisoned-input)" 8 "$((t1 - t0))" \
  "{\"mutated_altered\":\"${ALT_ID}\",\"mutated_omit\":\"${OMIT_ID}\",\"mutated_poisoned\":\"${POISON_ID}\"}" \
  "{\"binary_digest\":\"${VERIFY_BIN_DIGEST}\",\"effect_count\":0,\"fa_pin\":\"${FA_PIN}\",\"inputs_digest\":\"${OMIT_ID}\",\"measured_byte_count\":0,\"receipt_id\":null,\"upstream_fa_ref\":null}" \
  "FQUARRY-REF-233"

# Final BD-017 hash-chain + roster verification
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"

# Negative controls: missing step and reordered step in steps.jsonl MUST fail check with exit 8!
MISSING_LOG="$OUT_DIR/steps_missing.jsonl"
REORDERED_LOG="$OUT_DIR/steps_reordered.jsonl"
python3 -I -c '
import sys
lines = open(sys.argv[1], "r", encoding="utf-8").readlines()
assert len(lines) == 18, f"expected 18 steps, got {len(lines)}"
open(sys.argv[2], "w", encoding="utf-8").writelines(lines[:-1])
swapped = list(lines)
swapped[1], swapped[2] = swapped[2], swapped[1]
open(sys.argv[3], "w", encoding="utf-8").writelines(swapped)
' "$LOG_PATH" "$MISSING_LOG" "$REORDERED_LOG"

set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >"$OUT_DIR/check_missing.json" 2>&1
rc_missing=$?
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >"$OUT_DIR/check_reordered.json" 2>&1
rc_reordered=$?
set -e

if [[ "$rc_missing" -ne 8 ]]; then
  echo "ERROR: expected missing-step e2e-log check exit 8, got ${rc_missing}" >&2
  cat "$OUT_DIR/check_missing.json" >&2
  exit 8
fi
if [[ "$rc_reordered" -ne 8 ]]; then
  echo "ERROR: expected reordered-step e2e-log check exit 8, got ${rc_reordered}" >&2
  cat "$OUT_DIR/check_reordered.json" >&2
  exit 8
fi

echo "BD-016 GATE-FA-01 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; 18/18 hash-linked steps + 5 mutated bundles + missing/reordered step-log exit-8 controls verified; summary=${SUMMARY_PATH})"
