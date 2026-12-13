#!/usr/bin/env bash
# BD-052 (fq-x81, GATE-GEO-04 M0 bounded geo oracle case) 12-step BD-017 hash-linked
# prebuilt-binary E2E harness.
#
# Drives ONLY prebuilt Rust binaries (`xtask`, `fquarry`, `fquarry-verify`,
# `examples/gate_geo_04_case`, and optionally `oracle/.../examples/geo_m0_compile`) —
# ZERO `cargo build` or `cargo test` calls, ZERO hardcoded digests, lane states,
# fake PROJ/GDAL/PDAL strings, durations, or placeholder receipt IDs.
# Runs live `fquarry-verify bundle --trust` on an Ed25519-signed positive bundle
# (`BuiltinGateGeo04M0V1` -> real `rcpt:verify:<64-hex>`) plus 5 mutated bundles
# (exit 8 each) and missing/reordered/duplicate `steps.jsonl` exit-8 controls.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD052_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd052_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD052_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
CLI_BIN="${BD052_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD052_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD052_CASE_BIN:-$TARGET_DIR/debug/examples/gate_geo_04_case}"
ORACLE_COMPILE_BIN="${BD052_ORACLE_COMPILE_BIN:-$REPO_ROOT/oracle/target/debug/examples/geo_m0_compile}"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd052_roster.json"
PINNED_FIXTURES_DIR="$REPO_ROOT/crates/fquarry-verify/fixtures/known_answers/gate-geo-04"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$CLI_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry, fquarry-verify, and example gate_geo_04_case first)" >&2
    exit 5
  fi
done

RUN_ID="${BD052_RUN_ID:-bd052-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd052_work_XXXXXX")" || exit 5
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
EXCHANGE_DIR="${WORKDIR}/exchange"
BUNDLES_DIR="${WORKDIR}/bundles"
STAGING_TRUST_DIR="${WORKDIR}/staging_trust"
mkdir -p "$EXCHANGE_DIR" "$BUNDLES_DIR" "$STAGING_TRUST_DIR"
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd052_ver_XXXXXX")" || exit 5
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

# Step 1: compile-case — run live `geo_m0_compile` if built in oracle closure (proving byte-for-byte
# parity with committed verifier exchange fixtures), otherwise verify the pinned oracle exchange pack.
t0="$(now_ms)"
if [[ -x "$ORACLE_COMPILE_BIN" ]]; then
  COMPILE_MODE="live_oracle_compile"
  COMPILE_CMD="geo_m0_compile --out-dir ${EXCHANGE_DIR}"
  run_expect_exit 0 "$OUT_DIR/compile_case.json" "$ORACLE_COMPILE_BIN" --out-dir "$EXCHANGE_DIR"
  for fname in support_mapping.json p1.manifest.json p1.body.jcs.json n1.manifest.json n1.body.jcs.json n2.manifest.json n2.body.jcs.json n3.manifest.json n3.body.jcs.json n4.manifest.json n4.body.jcs.json; do
    cmp -s "${EXCHANGE_DIR}/${fname}" "${PINNED_FIXTURES_DIR}/${fname}" || {
      echo "ERROR: live geo_m0_compile output ${fname} diverged from pinned fixture" >&2
      exit 8
    }
  done
else
  COMPILE_MODE="pinned_oracle_exchange_pack"
  COMPILE_CMD="copy pinned oracle FMT-GEO-1 exchange pack from ${PINNED_FIXTURES_DIR}"
  cp "${PINNED_FIXTURES_DIR}"/*.json "$EXCHANGE_DIR"/
  python3 -I - "$EXCHANGE_DIR" >"$OUT_DIR/compile_case.json" <<'PY'
import hashlib, json, pathlib, sys
d = pathlib.Path(sys.argv[1])
files = sorted(p.name for p in d.glob("*.json"))
assert len(files) == 11, files
h = hashlib.sha256()
for name in files:
    h.update(name.encode())
    h.update((d / name).read_bytes())
print(json.dumps({"compile_mode": "pinned_oracle_exchange_pack", "files": files, "sha256": h.hexdigest()}, sort_keys=True))
PY
fi
# Probe P1 first to obtain real producer_pin, inputs_digest, and p1_artifact_digest from compiled bytes.
run_expect_exit 0 "$OUT_DIR/read_p1_probe.json" "$CASE_BIN" read --exchange-dir "$EXCHANGE_DIR" --case P1
t1="$(now_ms)"
IFS='|' read -r INPUTS_DIGEST P1_ART_DIGEST PRODUCER_PIN <<<"$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["exit_code"] == 0 and d["refusal"] is None, d
assert "proj=" not in d["producer_pin"] and "gdal=" not in d["producer_pin"] and "pdal=" not in d["producer_pin"], d
print("|".join([d["inputs_digest"], d["artifact_digest"], d["producer_pin"]]))
' "$OUT_DIR/read_p1_probe.json")"

COMPILE_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"compile_mode":sys.argv[2],"inputs_digest":sys.argv[3],"producer_pin":sys.argv[4]}, sort_keys=True, separators=(",",":")))' \
  "$P1_ART_DIGEST" "$COMPILE_MODE" "$INPUTS_DIGEST" "$PRODUCER_PIN")"
log_step_json "compile-case" "Replay" 0 "" "$COMPILE_CMD" "$OUT_DIR/compile_case.json" "$((t1 - t0))" "$COMPILE_DET"

# Step 2: read-p1 — live std-only FMT-GEO-1 reader on P1 (1/1 qualified, shorter unqualified origin excluded)
t0="$(now_ms)"
run_expect_exit 0 "$OUT_DIR/read_p1.json" "$CASE_BIN" read --exchange-dir "$EXCHANGE_DIR" --case P1
t1="$(now_ms)"
P1_DET="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["qualified_lanes"] == ["lane-yard-to-gate"], d
assert len(d["excluded_lanes"]) == 1 and d["excluded_lanes"][0][0] == "lane-unqual-short-to-gate", d
assert len(d["lane_states"]) == 2, d
print(json.dumps({"artifact_digest":d["artifact_digest"],"inputs_digest":d["inputs_digest"],"lane_states":d["lane_states"],"producer_pin":d["producer_pin"]}, sort_keys=True, separators=(",",":")))
' "$OUT_DIR/read_p1.json")"
log_step_json "read-p1" "Replay" 0 "" "gate_geo_04_case read --exchange-dir ${EXCHANGE_DIR} --case P1" "$OUT_DIR/read_p1.json" "$((t1 - t0))" "$P1_DET"

# Step 3: read-n1-wrong-datum -> FQUARRY-REF-130 (exit 3)
t0="$(now_ms)"
run_expect_exit 3 "$OUT_DIR/read_n1.json" "$CASE_BIN" read --exchange-dir "$EXCHANGE_DIR" --case N1
t1="$(now_ms)"
N1_DET="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["refusal"]["refusal_code"] == "FQUARRY-REF-130" and d["exit_code"] == 3, d
assert d["next_actions"] == ["fquarry robot-docs refusal FQUARRY-REF-130"], d
print(json.dumps({"artifact_digest":d["artifact_digest"],"inputs_digest":d["inputs_digest"],"next_actions":d["next_actions"],"producer_pin":sys.argv[2]}, sort_keys=True, separators=(",",":")))
' "$OUT_DIR/read_n1.json" "$PRODUCER_PIN")"
log_step_json "read-n1-wrong-datum" "Replay" 3 "FQUARRY-REF-130" "gate_geo_04_case read --exchange-dir ${EXCHANGE_DIR} --case N1" "$OUT_DIR/read_n1.json" "$((t1 - t0))" "$N1_DET"

# Step 4: remedy-ref-130 — live `fquarry robot-docs refusal FQUARRY-REF-130 --json` -> exit 0
t0="$(now_ms)"
run_expect_exit 0 "$OUT_DIR/rem_130.json" "$CLI_BIN" robot-docs refusal FQUARRY-REF-130 --json
t1="$(now_ms)"
REM130_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"inputs_digest":sys.argv[2],"next_actions":["fquarry robot-docs refusal FQUARRY-REF-130"],"producer_pin":sys.argv[3]}, sort_keys=True, separators=(",",":")))' "$P1_ART_DIGEST" "$INPUTS_DIGEST" "$PRODUCER_PIN")"
log_step_json "remedy-ref-130" "Reality" 0 "" "fquarry robot-docs refusal FQUARRY-REF-130 --json" "$OUT_DIR/rem_130.json" "$((t1 - t0))" "$REM130_DET"

# Step 5: read-n2-reversed-direction -> FQUARRY-REF-207 (exit 8)
t0="$(now_ms)"
run_expect_exit 8 "$OUT_DIR/read_n2.json" "$CASE_BIN" read --exchange-dir "$EXCHANGE_DIR" --case N2
t1="$(now_ms)"
N2_DET="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["refusal"]["refusal_code"] == "FQUARRY-REF-207" and d["exit_code"] == 8, d
assert d["next_actions"] == ["fquarry robot-docs refusal FQUARRY-REF-207"], d
print(json.dumps({"artifact_digest":d["artifact_digest"],"inputs_digest":d["inputs_digest"],"next_actions":d["next_actions"],"producer_pin":sys.argv[2]}, sort_keys=True, separators=(",",":")))
' "$OUT_DIR/read_n2.json" "$PRODUCER_PIN")"
log_step_json "read-n2-reversed-direction" "Replay" 8 "FQUARRY-REF-207" "gate_geo_04_case read --exchange-dir ${EXCHANGE_DIR} --case N2" "$OUT_DIR/read_n2.json" "$((t1 - t0))" "$N2_DET"

# Step 6: remedy-ref-207 — live `fquarry robot-docs refusal FQUARRY-REF-207 --json` -> exit 0
t0="$(now_ms)"
run_expect_exit 0 "$OUT_DIR/rem_207.json" "$CLI_BIN" robot-docs refusal FQUARRY-REF-207 --json
t1="$(now_ms)"
REM207_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"inputs_digest":sys.argv[2],"next_actions":["fquarry robot-docs refusal FQUARRY-REF-207"],"producer_pin":sys.argv[3]}, sort_keys=True, separators=(",",":")))' "$P1_ART_DIGEST" "$INPUTS_DIGEST" "$PRODUCER_PIN")"
log_step_json "remedy-ref-207" "Reality" 0 "" "fquarry robot-docs refusal FQUARRY-REF-207 --json" "$OUT_DIR/rem_207.json" "$((t1 - t0))" "$REM207_DET"

# Step 7: read-n3-wrong-purpose -> FQUARRY-REF-207 (exit 8)
t0="$(now_ms)"
run_expect_exit 8 "$OUT_DIR/read_n3.json" "$CASE_BIN" read --exchange-dir "$EXCHANGE_DIR" --case N3
t1="$(now_ms)"
N3_DET="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["refusal"]["refusal_code"] == "FQUARRY-REF-207" and d["exit_code"] == 8, d
assert d["next_actions"] == ["fquarry robot-docs refusal FQUARRY-REF-207"], d
print(json.dumps({"artifact_digest":d["artifact_digest"],"inputs_digest":d["inputs_digest"],"next_actions":d["next_actions"],"producer_pin":sys.argv[2]}, sort_keys=True, separators=(",",":")))
' "$OUT_DIR/read_n3.json" "$PRODUCER_PIN")"
log_step_json "read-n3-wrong-purpose" "Replay" 8 "FQUARRY-REF-207" "gate_geo_04_case read --exchange-dir ${EXCHANGE_DIR} --case N3" "$OUT_DIR/read_n3.json" "$((t1 - t0))" "$N3_DET"

# Step 8: read-n4-stale-restriction -> FQUARRY-REF-206 (exit 4)
t0="$(now_ms)"
run_expect_exit 4 "$OUT_DIR/read_n4.json" "$CASE_BIN" read --exchange-dir "$EXCHANGE_DIR" --case N4
t1="$(now_ms)"
N4_DET="$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["refusal"]["refusal_code"] == "FQUARRY-REF-206" and d["exit_code"] == 4, d
assert d["next_actions"] == ["fquarry robot-docs refusal FQUARRY-REF-206"], d
assert len(d["lane_states"]) == 1 and d["lane_states"][0]["firm_supply_admitted"] is False, d
print(json.dumps({"artifact_digest":d["artifact_digest"],"inputs_digest":d["inputs_digest"],"lane_states":d["lane_states"],"next_actions":d["next_actions"],"producer_pin":sys.argv[2]}, sort_keys=True, separators=(",",":")))
' "$OUT_DIR/read_n4.json" "$PRODUCER_PIN")"
log_step_json "read-n4-stale-restriction" "Replay" 4 "FQUARRY-REF-206" "gate_geo_04_case read --exchange-dir ${EXCHANGE_DIR} --case N4" "$OUT_DIR/read_n4.json" "$((t1 - t0))" "$N4_DET"

# Step 9: remedy-ref-206 — live `fquarry robot-docs refusal FQUARRY-REF-206 --json` -> exit 0
t0="$(now_ms)"
run_expect_exit 0 "$OUT_DIR/rem_206.json" "$CLI_BIN" robot-docs refusal FQUARRY-REF-206 --json
t1="$(now_ms)"
REM206_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"inputs_digest":sys.argv[2],"next_actions":["fquarry robot-docs refusal FQUARRY-REF-206"],"producer_pin":sys.argv[3]}, sort_keys=True, separators=(",",":")))' "$P1_ART_DIGEST" "$INPUTS_DIGEST" "$PRODUCER_PIN")"
log_step_json "remedy-ref-206" "Reality" 0 "" "fquarry robot-docs refusal FQUARRY-REF-206 --json" "$OUT_DIR/rem_206.json" "$((t1 - t0))" "$REM206_DET"

# Step 10: check-m0-geo-explain-ref-492 — live `fquarry geo explain` at M0 -> exit 2 + FQUARRY-REF-492
t0="$(now_ms)"
run_expect_exit 2 "$OUT_DIR/geo_explain_m0.json" "$CLI_BIN" geo explain --artifact geo:m0:dfw-bounded:v1 --json
t1="$(now_ms)"
python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
assert d["refusal"]["code"] == "FQUARRY-REF-492", d
' "$OUT_DIR/geo_explain_m0.json"
GEO492_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"inputs_digest":sys.argv[2],"next_actions":["fquarry robot-docs tour"],"producer_pin":sys.argv[3]}, sort_keys=True, separators=(",",":")))' "$P1_ART_DIGEST" "$INPUTS_DIGEST" "$PRODUCER_PIN")"
log_step_json "check-m0-geo-explain-ref-492" "Reality" 2 "FQUARRY-REF-492" "fquarry geo explain --artifact geo:m0:dfw-bounded:v1 --json" "$OUT_DIR/geo_explain_m0.json" "$((t1 - t0))" "$GEO492_DET"

# Step 11: verify-positive-bundle — emit Ed25519-signed positive + 5 mutated bundles and run live `fquarry-verify bundle --trust`
BUNDLE_META="$OUT_DIR/bundle_meta.json"
EMIT_ARGS=(emit-bundles --out-dir "$BUNDLES_DIR" --trust-out "${STAGING_TRUST_DIR}/trust_root.json" --host "$ACTUAL_HOST" --verify-bin "$VERIFY_BIN")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  EMIT_ARGS+=(--two-user)
fi
"$CASE_BIN" "${EMIT_ARGS[@]}" >"$BUNDLE_META"
IFS='|' read -r STAGE_DIGEST POS_ID <<<"$(python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
print(f"{m[\"stage_digest\"]}|{m[\"positive_bundle_id\"]}")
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

t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
printf '%s\n' "$VERIFY_OUT" >"$OUT_DIR/verify_positive.json"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-GEO-04 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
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

POS_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"bundle_id":sys.argv[2],"inputs_digest":sys.argv[3],"producer_pin":sys.argv[4],"receipt_id":sys.argv[5]}, sort_keys=True, separators=(",",":")))' \
  "$P1_ART_DIGEST" "$POS_ID" "$INPUTS_DIGEST" "$PRODUCER_PIN" "$RECEIPT_ID")"
log_step_json "verify-positive-bundle" "Replay" 0 "" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" \
  "$OUT_DIR/verify_positive.json" "$((t1 - t0))" "$POS_DET"

# Step 12: verify-mutated-bundles — all 5 mutated bundles MUST exit 8 through `fquarry-verify bundle --trust`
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

MUT_DET="$(python3 -I -c 'import json,sys; print(json.dumps({"artifact_digest":sys.argv[1],"inputs_digest":sys.argv[2],"mutated_count":sys.argv[3],"producer_pin":sys.argv[4]}, sort_keys=True, separators=(",",":")))' \
  "$P1_ART_DIGEST" "$INPUTS_DIGEST" "$MUT_COUNT" "$PRODUCER_PIN")"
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
assert len(lines) == 12, f"expected 12 steps, got {len(lines)}"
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

echo "BD-052 GATE-GEO-04 E2E PASS (${CUSTODY_MODE}; compile_mode=${COMPILE_MODE}; host=${ACTUAL_HOST}; stage=${STAGE_DIGEST}; receipt=${RECEIPT_ID}; 12/12 hash-linked steps + 5 mutated bundles + missing/reordered/duplicate step-log exit-8 controls verified; summary=${SUMMARY_PATH})"
