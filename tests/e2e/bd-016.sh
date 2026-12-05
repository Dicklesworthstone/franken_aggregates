#!/usr/bin/env bash
# BD-016 (fq-wic) real logged end-to-end verification script for GATE-FA-01 M0
# (`455fd0fd5f3a4b512f54685e96249924362e4385`).
#
# Drives pre-built Rust binaries ONLY (`xtask`, `fquarry-verify`, and example
# `gate_fa_01_case`). Every one of the 22 steps in the preregistered BD-017 roster
# (`bd016_roster.json`) is executed BY `xtask e2e-log run`, which records the
# observed exit code, duration, argv digest, stdout/stderr digests and the
# program/--input digests; detail values that come from a command's output are
# copied from its recorded stdout (`--detail-from-stdout`), never re-typed here.
# Runs live `fquarry-verify bundle --trust` on a signed positive bundle (exit 0)
# and on each of 5 mutated bundles as its own step (omitted, reordered,
# duplicated, altered-expected, poisoned-input; exit 8 each), then checks the
# log with `--run-id --expect-tail --require-observed` and verifies that
# omitted/reordered step logs and a foreign run id fail `e2e-log check` (exit 8).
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

# Every step record is written by `xtask e2e-log run`: it executes the argv itself (no shell,
# stdin closed) and records what it observed. A step that fails, or whose exit code differs
# from the declared expectation, stops the script.
LAST_RECORD=""
run_step() {
  local step="$1" world="$2" expect="$3"
  shift 3
  local status="$OUT_DIR/log_${step}.json"
  if ! "$XTASK_BIN" e2e-log run --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world "$world" --expect-exit "$expect" \
    --stdout-file "$OUT_DIR/${step}.out" --stderr-file "$OUT_DIR/${step}.err" "$@" >"$status"; then
    echo "ERROR: step ${step} failed or missed its expectation (expected exit ${expect}):" >&2
    cat "$status" "$OUT_DIR/${step}.err" >&2 2>/dev/null || true
    exit 8
  fi
  LAST_RECORD="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["record_digest"])' "$status")"
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

# The harness evaluates one case in-process, prints its result as JSON and exits 0 (1 on a
# harness error). The evaluator's own exit/refusal codes are copied from that stdout.
run_case_step() {
  local step="$1" world="$2"
  run_step "$step" "$world" 0 \
    --detail-from-stdout binary_digest \
    --detail-from-stdout effect_count \
    --detail-from-stdout fa_pin \
    --detail-from-stdout inputs_digest \
    --detail-from-stdout measured_byte_count \
    --detail-from-stdout receipt_id \
    --detail-from-stdout upstream_fa_ref \
    --detail-from-stdout output_digest \
    --detail-from-stdout evaluator_exit_code=/exit_code \
    --detail-from-stdout evaluator_refusal_code=/refusal_code \
    -- "$CASE_BIN" step "$step"
  python3 -I - "$OUT_DIR/${step}.out" "$step" "$FA_PIN" "$LOG_PATH" <<'PY'
import json, sys
out_path, step, fa_pin, log_path = sys.argv[1:5]
d = json.load(open(out_path, "r", encoding="utf-8"))
assert d["step"] == step, f"harness answered for {d['step']}, not {step}"
assert d["fa_pin"] == fa_pin, f"pin mismatch: {d}"
assert len(d["binary_digest"]) == 64 and len(d["inputs_digest"]) == 64 and len(d["output_digest"]) == 64, d
obs = json.loads(open(log_path, "r", encoding="utf-8").read().splitlines()[-1])["detail"]["observation"]
assert d["binary_digest"] == obs["program_digest"], ("harness self-digest differs from the executed program", d["binary_digest"], obs["program_digest"])
PY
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

# Setup (not a roster step): emit the Ed25519-signed VerifyBundle + 5 mutated bundles with the
# case binary (ed25519-dalek; the verifier binary digest is hashed from disk). The bundles and
# the trust root are digested as --input by every verify step below.
BUNDLE_META="$OUT_DIR/bundle_meta.json"
EMIT_ARGS=(emit-bundles --out-dir "$BUNDLES_DIR" --trust-out "${STAGING_TRUST_DIR}/trust_root.json" --host "$ACTUAL_HOST" --verify-bin "$VERIFY_BIN")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  EMIT_ARGS+=(--two-user)
fi
"$CASE_BIN" "${EMIT_ARGS[@]}" >"$BUNDLE_META"

IFS='|' read -r STAGE_DIGEST VERIFY_BIN_DIGEST POS_ID <<<"$(python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
print("|".join([m["stage_digest"], m["verify_bin_digest"], m["positive_bundle_id"]]))
' "$BUNDLE_META")"

STAGED_TRUST="${STAGING_TRUST_DIR}/trust_root.json"
TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
chmod 0644 "$STAGED_TRUST"
as_verifier install -m 0600 "$STAGED_TRUST" "$TRUST_ROOT" || exit 7

# The verifier runs with a cleared environment, as the verifier OS user in two-user mode.
VERIFY_ARGV=(env -i "$VERIFY_BIN")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  VERIFY_ARGV=(sudo -n -u "$VERIFIER_OS_USER" env -i "$VERIFY_BIN")
fi

# The verifier digest that emit-bundles pinned must be the digest `run` measured for --input verify_bin.
assert_verify_bin_digest() {
  python3 -I - "$LOG_PATH" "$VERIFY_BIN_DIGEST" <<'PY'
import json, sys
obs = json.loads(open(sys.argv[1], "r", encoding="utf-8").read().splitlines()[-1])["detail"]["observation"]
assert obs["input_digests"]["verify_bin"] == sys.argv[2], ("pinned verifier digest is not the executed verifier", obs["input_digests"]["verify_bin"], sys.argv[2])
PY
}

# Step 17: verify-bundle (live positive `fquarry-verify bundle --trust`; the receipt id is read
# from the verifier's recorded stdout)
run_step "verify-bundle" "Replay" 0 \
  --input bundle="${BUNDLES_DIR}/positive.json" \
  --input trust_root="$STAGED_TRUST" \
  --input verify_bin="$VERIFY_BIN" \
  --detail-json "{\"binary_digest\":\"${VERIFY_BIN_DIGEST}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"fa_pin\":\"${FA_PIN}\",\"inputs_digest\":\"${POS_ID}\",\"runner_host\":\"${ACTUAL_HOST}\",\"stage_digest\":\"${STAGE_DIGEST}\"}" \
  --detail-from-stdout receipt_id=/data/verdict/Pass/independent_rerun \
  -- "${VERIFY_ARGV[@]}" bundle --trust "$TRUST_ROOT" --json "${BUNDLES_DIR}/positive.json"
assert_verify_bin_digest
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.load(open(sys.argv[1], "r", encoding="utf-8"))
rcpt = env["data"]["verdict"]["Pass"]["independent_rerun"]
assert rcpt.startswith("rcpt:verify:") and len(rcpt) == len("rcpt:verify:") + 64 and not rcpt.startswith("self-verified"), f"invalid receipt_id: {rcpt}"
print(rcpt)
' "$OUT_DIR/verify-bundle.out")"

# Steps 18-22: each mutated bundle is its own step and MUST exit 8 through `fquarry-verify bundle`;
# the refusal code is read from the verifier's recorded stdout, not asserted.
for spec in omit:mutated_omit.json reorder:mutated_reorder.json duplicate:mutated_duplicate.json \
  altered-expected:mutated_altered_expected.json poisoned-input:mutated_poisoned_input.json; do
  mutation="${spec%%:*}"
  bundle_file="${BUNDLES_DIR}/${spec#*:}"
  bundle_id="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["bundle_id"])' "$bundle_file")"
  run_step "verify-mutated-${mutation}" "Replay" 8 \
    --input bundle="$bundle_file" \
    --input trust_root="$STAGED_TRUST" \
    --input verify_bin="$VERIFY_BIN" \
    --detail-json "{\"binary_digest\":\"${VERIFY_BIN_DIGEST}\",\"fa_pin\":\"${FA_PIN}\",\"inputs_digest\":\"${bundle_id}\",\"mutation\":\"${mutation}\"}" \
    --detail-from-stdout verifier_refusal_code=/refusal/code \
    -- "${VERIFY_ARGV[@]}" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  assert_verify_bin_digest
done

# Final BD-017 check: hash chain, roster, this run id, this run's tail, and every record observed.
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
  --expect-tail "$LAST_RECORD" --require-observed >"$SUMMARY_PATH"

# Step-log controls: a missing step, a reordered step, a duplicated step and a foreign run id
# MUST each fail `e2e-log check` with exit 8.
MISSING_LOG="$OUT_DIR/steps_missing.jsonl"
REORDERED_LOG="$OUT_DIR/steps_reordered.jsonl"
DUP_LOG="$OUT_DIR/steps_duplicate.jsonl"
python3 -I -c '
import sys
lines = open(sys.argv[1], "r", encoding="utf-8").readlines()
assert len(lines) == 22, f"expected 22 steps, got {len(lines)}"
open(sys.argv[2], "w", encoding="utf-8").writelines(lines[:-2] + lines[-1:])
swapped = list(lines)
swapped[1], swapped[2] = swapped[2], swapped[1]
open(sys.argv[3], "w", encoding="utf-8").writelines(swapped)
open(sys.argv[4], "w", encoding="utf-8").writelines(lines + lines[-1:])
' "$LOG_PATH" "$MISSING_LOG" "$REORDERED_LOG" "$DUP_LOG"

set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >"$OUT_DIR/check_missing.json" 2>&1
rc_missing=$?
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >"$OUT_DIR/check_reordered.json" 2>&1
rc_reordered=$?
"$XTASK_BIN" e2e-log check --log "$DUP_LOG" --roster "$ROSTER" >"$OUT_DIR/check_duplicate.json" 2>&1
rc_duplicate=$?
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" --run-id "${RUN_ID}-foreign" >"$OUT_DIR/check_foreign_run.json" 2>&1
rc_foreign=$?
set -e

for pair in "missing:${rc_missing}:check_missing" "reordered:${rc_reordered}:check_reordered" \
  "duplicate:${rc_duplicate}:check_duplicate" "foreign-run-id:${rc_foreign}:check_foreign_run"; do
  IFS=':' read -r what rc file <<<"$pair"
  if [[ "$rc" -ne 8 ]]; then
    echo "ERROR: expected ${what} e2e-log check exit 8, got ${rc}" >&2
    cat "$OUT_DIR/${file}.json" >&2
    exit 8
  fi
done

echo "BD-016 GATE-FA-01 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; 22/22 steps executed and recorded by e2e-log run, incl. 5 mutated bundles exit 8; missing/reordered/duplicate/foreign-run-id step-log controls exit 8; summary=${SUMMARY_PATH})"
