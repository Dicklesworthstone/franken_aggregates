#!/usr/bin/env bash
# BD-054 (fq-82q, INT-SLICE-001..005 M0 vertical slices) 8-step BD-017 hash-linked
# prebuilt-binary E2E harness.
#
# Drives ONLY prebuilt Rust binaries (`xtask`, `fquarry-verify`, and
# `examples/int_slices_case`) — ZERO `cargo test` calls, ZERO placeholder receipt IDs,
# ZERO hardcoded durations or exit codes. Runs live `xtask slices` across all five M0
# vertical slices + every live `--negative` refusal control + live `fquarry-verify
# bundle --trust` on an Ed25519-signed positive bundle (`ExternalBinary` rerun -> real
# `rcpt:verify:<64-hex>`) + 5 mutated bundles (exit 8 each) + missing/reordered/duplicate
# `steps.jsonl` exit-8 checks.
#
# INT-SLICE-001 runs on one captured file. BD054_STORE names a store that `fquarry-ingest adopt`
# wrote, and BD054_RECEIPT the SHA-256 of the mirror receipt of `msha.mines` in it. Without both the
# script exits 5; it has no file to fall back on. The verifier's user has to be able to read the store.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD054_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd054_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD054_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
VERIFY_BIN="${BD054_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD054_CASE_BIN:-$TARGET_DIR/debug/examples/int_slices_case}"
ROSTER="$REPO_ROOT/crates/xtask/tests/fixtures/bd054_roster.json"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"
CUT_ID="cut.bd054.int-slices.m0"

for bin in "$XTASK_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry-verify, and example int_slices_case first)" >&2
    exit 5
  fi
done

if [[ -z "${BD054_STORE:-}" || -z "${BD054_RECEIPT:-}" ]]; then
  echo "BD054_STORE and BD054_RECEIPT have to name a captured msha.mines record" >&2
  exit 5
fi
STORE="$(cd "$BD054_STORE" && pwd -P)" || exit 5
CAPTURED=(--store "$STORE" --receipt "$BD054_RECEIPT")

# Ensure ExternalBinary is not group/world-writable as required by fquarry-verify.
chmod 0755 "$CASE_BIN" || true

RUN_ID="${BD054_RUN_ID:-bd054-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd054_work_XXXXXX")" || exit 5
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd054_ver_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

run_expect_exit() {
  local exp_rc="$1" out_file="$2"
  shift 2
  set +e
  "$@" >"$out_file" 2>&1
  local act_rc=$?
  set -e
  if [[ "$act_rc" -ne "$exp_rc" ]]; then
    echo "ERROR: expected exit ${exp_rc}, got ${act_rc} for command: $*" >&2
    cat "$out_file" >&2 || true
    exit 8
  fi
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step_json() {
  local step="$1" world="$2" ec="$3" ref_code="$4" cmd_str="$5" out_file="$6" dur="$7" det_json="$8"
  local out_dig out_dig_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True, separators=(",",":")))' "$out_dig")"
  local args=(e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID"
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$ec"
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json")
  if [[ -n "$ref_code" ]]; then
    args+=(--refusal-code "$ref_code")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Steps 1..5: execute each live M0 vertical slice through `xtask slices --root <repo> --slice <ID>`.
# The fourth field names the slice's links in the order of its path in plan §6.5. The last one says whether its data
# are invented.
SLICE_SPECS=(
  "run-int-slice-001|INT-SLICE-001|Reality|mirror-cas-store data-contract-licence dialect-parse-and-cut typed-claim cas-receipt|false"
  "run-int-slice-002|INT-SLICE-002|Sim|fixture-slate-mass custody-lot-cell reservation-and-ticket invoice-event fa-outbox-intent|true"
  "run-int-slice-003|INT-SLICE-003|Sim|ticket-correction-cell population-reconciliation invoice-adjustment net-cash-outbox|true"
  "run-int-slice-004|INT-SLICE-004|Sim|ka-agg-26-regret decision-card-validate incomplete-card-controls|true"
  "run-int-slice-005|INT-SLICE-005|Replay|sealer-vault-seal paired-arms-execute paired-receipt-verify|true"
)

BUILD_DIGEST=""
for spec in "${SLICE_SPECS[@]}"; do
  IFS='|' read -r STEP_NAME SLICE_ID WORLD_NAME EXP_LINKS EXP_SYNTHETIC <<<"$spec"
  SLICE_OUT="$OUT_DIR/${STEP_NAME}.json"
  t0="$(now_ms)"
  run_expect_exit 0 "$SLICE_OUT" "$XTASK_BIN" slices --root "$REPO_ROOT" "${CAPTURED[@]}" --slice "$SLICE_ID" --output "$OUT_DIR/${STEP_NAME}_written.json"
  t1="$(now_ms)"
  # An assignment of its own: inside a here-string a failed check would not stop the script.
  SAID="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["all_passed"] is True, d
assert len(d["slices"]) == 1, d
s = d["slices"][0]
assert s["slice_id"] == sys.argv[2], s
assert s["disposition"] == "PassSelfVerified", s
assert s["negative_controls_passed"] is True, s
assert s["first_failing_link"] is None, s
assert s["synthetic"] is (sys.argv[4] == "true"), s
assert s["links_executed"] == sys.argv[3].split(), s
assert len(d["build_digest"]) == 64 and len(s["output_digest"]) == 64, d
# Reject known fallback sentinel hashes from Defect #1
assert s["output_digest"] != "0" * 64, s
print(d["build_digest"] + "|" + s["output_digest"])
' "$SLICE_OUT" "$SLICE_ID" "$EXP_LINKS" "$EXP_SYNTHETIC")" || exit 8
  IFS='|' read -r S_BUILD S_OUT_DIG <<<"$SAID"
  if [[ -z "$BUILD_DIGEST" ]]; then
    BUILD_DIGEST="$S_BUILD"
  elif [[ "$BUILD_DIGEST" != "$S_BUILD" ]]; then
    echo "ERROR: non-deterministic build_digest across slices ($BUILD_DIGEST vs $S_BUILD)" >&2
    exit 8
  fi
  DET_JSON="$(python3 -I -c 'import json,sys; print(json.dumps({"build_digest":sys.argv[1],"cut":sys.argv[2],"output_digest":sys.argv[3]}, sort_keys=True, separators=(",",":")))' \
    "$S_BUILD" "$CUT_ID" "$S_OUT_DIG")"
  log_step_json "$STEP_NAME" "$WORLD_NAME" 0 "" \
    "xtask slices --root ${REPO_ROOT} ${CAPTURED[*]} --slice ${SLICE_ID}" \
    "$SLICE_OUT" "$((t1 - t0))" "$DET_JSON"
done

# Also confirm full 5-slice summary produces distinct non-constant output digests across all 5 slices.
FULL_OUT="$OUT_DIR/all_slices.json"
run_expect_exit 0 "$FULL_OUT" "$XTASK_BIN" slices --root "$REPO_ROOT" "${CAPTURED[@]}"
python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["all_passed"] is True and len(d["slices"]) == 5, d
assert d["build_digest"] == sys.argv[2], d
digs = [s["output_digest"] for s in d["slices"]]
assert len(set(digs)) == 5, f"duplicate slice output digests: {digs}"
' "$FULL_OUT" "$BUILD_DIGEST"

# Without the captured record the first slice fails at its first link and the other four still pass.
NO_RECORD_OUT="$OUT_DIR/no_record.json"
run_expect_exit 8 "$NO_RECORD_OUT" "$XTASK_BIN" slices --root "$REPO_ROOT"
python3 -I -c '
import json, sys
first, *others = json.load(open(sys.argv[1]))["slices"]
assert (first["disposition"], first["first_failing_link"]) == ("Fail", "mirror-cas-store"), first
assert first["synthetic"] is True and first["links_executed"] == [], first
assert [s["disposition"] for s in others] == ["PassSelfVerified"] * 4, others
' "$NO_RECORD_OUT"

# Step 6: negative-controls — execute every live `--negative` refusal control via `xtask slices`
NEG_SPECS=(
  "slice001-cas-tamper|8|FQUARRY-REF-267"
  "slice001-cas-missing|8|FQUARRY-REF-267"
  "slice001-t2-no-notice|7|FQUARRY-REF-253"
  "slice001-t4-banned|7|FQUARRY-REF-251"
  "slice001-invented-record|8|FQUARRY-REF-259"
  "slice002-dry-on-wet|3|FQUARRY-REF-102"
  "slice003-double-count|3|FQUARRY-REF-101"
  "slice003-partial-cycle|3|FQUARRY-REF-101"
  "slice003-unresolved-alias|4|FQUARRY-REF-201"
  "slice004-missing-witness|4|FQUARRY-REF-201"
  "slice004-missing-cost|4|FQUARRY-REF-201"
  "slice004-forged-residual|4|FQUARRY-REF-201"
  "slice005-dropped-arm|8|FQUARRY-REF-232"
  "slice005-swapped-cut|8|FQUARRY-REF-232"
  "slice005-wrong-key|8|FQUARRY-REF-232"
)

t0="$(now_ms)"
NEG_CHECKED=0
for nspec in "${NEG_SPECS[@]}"; do
  IFS='|' read -r NEG_NAME EXP_EC EXP_REF <<<"$nspec"
  NEG_OUT="$OUT_DIR/neg_${NEG_NAME}.json"
  run_expect_exit "$EXP_EC" "$NEG_OUT" "$XTASK_BIN" slices --negative "$NEG_NAME"
  python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["refusal_code"] == sys.argv[2], (sys.argv[1], d)
assert d["exit_code"] == int(sys.argv[3]), (sys.argv[1], d)
assert isinstance(d["failing_link"], str) and len(d["failing_link"]) > 0, d
' "$NEG_OUT" "$EXP_REF" "$EXP_EC"
  NEG_CHECKED=$((NEG_CHECKED + 1))
done
# Unknown negative control must exit 2 with FQUARRY-REF-492.
run_expect_exit 2 "$OUT_DIR/neg_unknown.json" "$XTASK_BIN" slices --negative does-not-exist
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["refusal_code"]=="FQUARRY-REF-492", d' "$OUT_DIR/neg_unknown.json"
t1="$(now_ms)"

NEG_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"build_digest":sys.argv[1],"controls_checked":sys.argv[2],"cut":sys.argv[3]}, sort_keys=True, separators=(",",":")))' \
  "$BUILD_DIGEST" "$NEG_CHECKED" "$CUT_ID")"
log_step_json "negative-controls" "Replay" 0 "" \
  "xtask slices --negative <${NEG_CHECKED} controls> (exact refusal codes + exit codes)" \
  "$OUT_DIR/neg_slice005-wrong-key.json" "$((t1 - t0))" "$NEG_DET"

# Step 7: verify-positive-bundle — emit Ed25519-signed positive + 5 mutated bundles and run live `fquarry-verify bundle --trust`
BUNDLE_META="$OUT_DIR/bundle_meta.json"
EMIT_ARGS=(emit-bundles --out-dir "$BUNDLES_DIR" --trust-out "${STAGING_TRUST_DIR}/trust_root.json" --host "$ACTUAL_HOST" --case-bin "$CASE_BIN" --verify-bin "$VERIFY_BIN" "${CAPTURED[@]}")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  EMIT_ARGS+=(--two-user)
fi
"$CASE_BIN" "${EMIT_ARGS[@]}" >"$BUNDLE_META"
SAID="$(python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
print(m["stage_digest"] + "|" + m["positive_bundle_id"])
' "$BUNDLE_META")" || exit 8
IFS='|' read -r STAGE_DIGEST POS_ID <<<"$SAID"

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

t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
printf '%s\n' "$VERIFY_OUT" >"$OUT_DIR/verify_positive.json"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive INT-SLICE-M0 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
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

POS_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"build_digest":sys.argv[1],"bundle_id":sys.argv[2],"cut":sys.argv[3],"receipt_ref":sys.argv[4]}, sort_keys=True, separators=(",",":")))' \
  "$BUILD_DIGEST" "$POS_ID" "$CUT_ID" "$RECEIPT_ID")"
log_step_json "verify-positive-bundle" "Replay" 0 "" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" \
  "$OUT_DIR/verify_positive.json" "$((t1 - t0))" "$POS_DET"

# Step 8: verify-mutated-bundles — all 5 mutated bundles MUST exit 8 through `fquarry-verify bundle --trust`
t0="$(now_ms)"
MUT_COUNT=0
for mfile in mutated_omit.json mutated_reorder.json mutated_duplicate.json mutated_altered_expected.json mutated_poisoned_input.json; do
  set +e
  M_OUT="$(run_verify "${BUNDLES_DIR}/${mfile}")"
  M_RC=$?
  set -e
  printf '%s\n' "$M_OUT" >"$OUT_DIR/verify_${mfile}"
  if [[ "$M_RC" -ne 8 ]]; then
    echo "ERROR: mutated bundle ${mfile} exited ${M_RC}, expected 8: ${M_OUT}" >&2
    exit 8
  fi
  MUT_COUNT=$((MUT_COUNT + 1))
done
t1="$(now_ms)"

MUT_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"build_digest":sys.argv[1],"cut":sys.argv[2],"mutated_count":sys.argv[3]}, sort_keys=True, separators=(",",":")))' \
  "$BUILD_DIGEST" "$CUT_ID" "$MUT_COUNT")"
log_step_json "verify-mutated-bundles" "Replay" 8 "FQUARRY-REF-233" \
  "fquarry-verify bundle --trust (5 mutated bundles: omit, reorder, duplicate, altered-expected, poisoned-input)" \
  "$OUT_DIR/verify_mutated_omit.json" "$((t1 - t0))" "$MUT_DET"

# Final BD-017 hash-chain + roster check
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"

# Negative controls: missing, reordered, and duplicate step in steps.jsonl MUST exit 8!
MISSING_LOG="$OUT_DIR/steps_missing.jsonl"
REORDERED_LOG="$OUT_DIR/steps_reordered.jsonl"
DUPLICATE_LOG="$OUT_DIR/steps_duplicate.jsonl"
python3 -I -c '
import sys
lines = open(sys.argv[1], "r", encoding="utf-8").readlines()
assert len(lines) == 8, f"expected 8 steps, got {len(lines)}"
open(sys.argv[2], "w", encoding="utf-8").writelines(lines[:-1])
swapped = list(lines)
swapped[1], swapped[2] = swapped[2], swapped[1]
open(sys.argv[3], "w", encoding="utf-8").writelines(swapped)
duped = list(lines) + [lines[-1]]
open(sys.argv[4], "w", encoding="utf-8").writelines(duped)
' "$LOG_PATH" "$MISSING_LOG" "$REORDERED_LOG" "$DUPLICATE_LOG"

for pair in "missing:$MISSING_LOG" "reordered:$REORDERED_LOG" "duplicate:$DUPLICATE_LOG"; do
  KIND="${pair%%:*}"
  TPATH="${pair#*:}"
  set +e
  "$XTASK_BIN" e2e-log check --log "$TPATH" --roster "$ROSTER" >"$OUT_DIR/check_${KIND}.json" 2>&1
  rc=$?
  set -e
  if [[ "$rc" -ne 8 ]]; then
    echo "ERROR: expected ${KIND}-step e2e-log check exit 8, got ${rc}" >&2
    cat "$OUT_DIR/check_${KIND}.json" >&2
    exit 8
  fi
done

echo "BD-054 INT-SLICE-001..005 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; stage=${STAGE_DIGEST}; receipt=${RECEIPT_ID}; 8/8 hash-linked steps + ${NEG_CHECKED} live negative controls + 5 mutated bundles + missing/reordered/duplicate step-log exit-8 controls verified; summary=${SUMMARY_PATH})"
