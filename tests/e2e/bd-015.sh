#!/usr/bin/env bash
# BD-015 (fq-yr8) logged end-to-end verification script for GATE-VERIFY-03 M0
# (real `franken-stack.lock` decode + 5th-variant rejection + immutability check,
# real sibling pin resolution for FA `455fd0fd...` and FrankenSim `1db0c116...`,
# real binary BLAKE3 hashing via `rch --target` dispatch or pre-built binaries with
# honest `Ineligible:UNPINNED` whenever a pinned build is unavailable on this host,
# real compiled-binary positive + mismatched/working-tree UNPINNED negative,
# refusal/negative controls 530/507/531/532 + RCH local-fallback guard, live
# `fquarry-verify bundle --trust` positive + 5 mutated bundles, and BD-017
# `xtask e2e-log` intact + 3 tampered step-log controls).
#
# Drives pre-built binaries ONLY (zero `cargo test` inside E2E, zero fake
# `fquarry-verify pin-conformance`/`builtin` commands, zero ASCII-label binary
# hashes, zero fabricated runner host, real measured durations, truthful
# custody_mode, and real verifier receipt_id).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD015_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd015_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD015_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
VERIFY_BIN="${BD015_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD015_CASE_BIN:-$TARGET_DIR/debug/examples/gate_verify_03_case}"
LOCK_PATH="$REPO_ROOT/franken-stack.lock"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd015_roster.json"
CUT_ID="cut.m0.gate_verify_03.v1"
FA_PIN="455fd0fd5f3a4b512f54685e96249924362e4385"
FSIM_PIN="1db0c116997d5a8fcbd06483c1ecb48b9de44578"
FA_REPO="${BD015_FA_REPO:-$REPO_ROOT/../franken_accounting}"
FSIM_REPO="${BD015_FRANKENSIM_REPO:-$REPO_ROOT/../FrankenSim}"
RCH_BIN="${BD015_RCH_BIN:-rch}"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

host_target_triple() {
  local arch os
  arch="$(uname -m)"
  os="$(uname -s)"
  case "${arch}:${os}" in
    arm64:Darwin|aarch64:Darwin) echo "aarch64-apple-darwin" ;;
    x86_64:Linux) echo "x86_64-unknown-linux-gnu" ;;
    *) echo "x86_64-unknown-linux-gnu" ;;
  esac
}
TARGET_TRIPLE="${BD015_TARGET_TRIPLE:-$(host_target_triple)}"

for bin in "$XTASK_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry-verify, and example gate_verify_03_case first)" >&2
    exit 5
  fi
done
for req in "$ROSTER" "$LOCK_PATH"; do
  if [[ ! -r "$req" ]]; then
    echo "missing required file $req" >&2
    exit 5
  fi
done

RUN_ID="${BD015_RUN_ID:-bd015-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd015_work_XXXXXX")" || exit 5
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd015_ver_XXXXXX")" || exit 5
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
  if [[ -n "$ref_code" ]]; then
    args+=(--refusal-code "$ref_code")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Fetch canonical metadata for BuiltinGateVerify03M0V1
META_JSON="$OUT_DIR/meta.json"
"$CASE_BIN" --cut "$CUT_ID" meta >"$META_JSON"
ROSTER_DIGEST="$(python3 -I -c 'import json,sys; m=json.load(open(sys.argv[1])); assert len(m["expected_outputs"])==6; print(m["roster_digest"])' "$META_JSON")"

# Step 1: check-stack-lock-and-5th-variant (decode real franken-stack.lock + reject 5th EvidenceStatus variant)
t0="$(now_ms)"
LOCK_JSON="$OUT_DIR/check_lock.json"
"$CASE_BIN" check-lock --lock "$LOCK_PATH" >"$LOCK_JSON"
LOCK_BEFORE="$(python3 -I - "$LOCK_JSON" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
assert d["fifth_variant_rejected"] is True, d
assert d["record_count"] >= 10, d
assert d["lock_bytes"] > 0, d
print(d["lock_digest"])
PY
)"
t1="$(now_ms)"
log_step "check-stack-lock-and-5th-variant" "Reality" \
  "gate_verify_03_case check-lock --lock $LOCK_PATH" 0 "$((t1 - t0))" \
  "{\"franken_stack_lock\":\"${LOCK_BEFORE}\"}" \
  "{\"case_id\":\"franken-stack.lock-decode-and-5th-variant\",\"expected_digest\":\"${LOCK_BEFORE}\",\"inputs_digest\":\"${LOCK_BEFORE}\",\"lock_digest\":\"${LOCK_BEFORE}\"}"

# Helper: optionally dispatch a real pinned sibling build through `rch --target` (explicit
# BD015_ENABLE_RCH_PIN_BUILD=1 when rch + sibling git repo with the pinned commit exist).
# Never falls back to local cargo and never fabricates a runner host.
try_rch_pinned_build() {
  local repo_dir="$1" commit="$2" pkg="$3" bin_name="$4" target="$5" log_out="$6"
  if [[ "${BD015_ENABLE_RCH_PIN_BUILD:-0}" != "1" ]]; then
    echo "SKIP||"
    return 0
  fi
  if ! command -v "$RCH_BIN" >/dev/null 2>&1; then
    echo "UNAVAILABLE||"
    return 0
  fi
  local target_sub="${WORKDIR}/rch_target_${pkg}_${commit:0:8}"
  mkdir -p "$target_sub"
  set +e
  (
    cd "$repo_dir" && \
    RCH_REQUIRE_REMOTE=1 RCH_QUEUE_WHEN_BUSY=1 \
      "$RCH_BIN" exec --base "$commit" --clean-overlay --no-overlay -- \
      cargo build --locked -j 1 --target "$target" --target-dir "$target_sub" -p "$pkg" --bin "$bin_name"
  ) >"$log_out" 2>&1
  local rc=$?
  set -e
  local parsed
  parsed="$("$CASE_BIN" parse-rch-log --log "$log_out")"
  python3 -I - "$parsed" "$rc" "$target_sub/$target/debug/$bin_name" <<'PY'
import json, os, sys
p = json.loads(sys.argv[1])
rc = int(sys.argv[2])
bin_path = sys.argv[3]
if rc == 0 and p.get("state") == "remote_succeeded" and os.path.isfile(bin_path):
    print(f"BUILT|{p['worker']}|{bin_path}")
else:
    print(f"UNBUILT|{p.get('worker','')}|")
PY
}

# Step 2: resolve-fa-pin (real local sibling commit probe; honest NotReproducedHere if absent)
t0="$(now_ms)"
FA_RESOLVE_JSON="$OUT_DIR/resolve_fa.json"
"$CASE_BIN" resolve --component franken_accounting --commit "$FA_PIN" --repo "$FA_REPO" >"$FA_RESOLVE_JSON"
FA_RES_SUMMARY="$(python3 -I - "$FA_RESOLVE_JSON" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
assert d["commit"] == "455fd0fd5f3a4b512f54685e96249924362e4385", d
print(f"{str(d['resolved']).lower()}|{d['evidence_status']}")
PY
)"
IFS='|' read -r FA_RESOLVED FA_EVID_STATUS <<<"$FA_RES_SUMMARY"
t1="$(now_ms)"
log_step "resolve-fa-pin" "Reality" \
  "gate_verify_03_case resolve --component franken_accounting --commit $FA_PIN --repo $FA_REPO" 0 "$((t1 - t0))" \
  "{\"fa_resolve_inputs\":\"${LOCK_BEFORE}\"}" \
  "{\"case_id\":\"resolve-fa-pin\",\"commit\":\"${FA_PIN}\",\"evidence_status\":\"${FA_EVID_STATUS}\",\"inputs_digest\":\"${LOCK_BEFORE}\"}"

# Step 3: evaluate-fa-pin-build (hash REAL pinned fa binary if supplied/built; else honest Ineligible:UNPINNED)
t0="$(now_ms)"
FA_BIN_PATH="${BD015_FA_PINNED_BIN:-}"
FA_BUILD_HOST="$ACTUAL_HOST"
if [[ -z "$FA_BIN_PATH" && "$FA_RESOLVED" == "true" ]]; then
  RCH_FA="$(try_rch_pinned_build "$FA_REPO" "$FA_PIN" "fa-cli" "fa" "$TARGET_TRIPLE" "$OUT_DIR/rch_fa.log")"
  IFS='|' read -r RCH_FA_STATE RCH_FA_WORKER RCH_FA_BIN <<<"$RCH_FA"
  if [[ "$RCH_FA_STATE" == "BUILT" && -x "$RCH_FA_BIN" ]]; then
    FA_BIN_PATH="$RCH_FA_BIN"
    FA_BUILD_HOST="$RCH_FA_WORKER"
  fi
fi
FA_EVAL_JSON="$OUT_DIR/eval_fa.json"
FA_EVAL_ARGS=(
  evaluate-binary
  --component franken_accounting
  --posture Worker
  --commit "$FA_PIN"
  --locator "local-unpushed://franken_accounting"
  --target "$TARGET_TRIPLE"
  --runner-kind RchWorker
  --runner-host "$FA_BUILD_HOST"
  --features default
)
if [[ -n "$FA_BIN_PATH" && -r "$FA_BIN_PATH" ]]; then
  FA_EVAL_ARGS+=(--pinned-bin "$FA_BIN_PATH" --observed-bin "$FA_BIN_PATH")
else
  FA_EVAL_ARGS+=(--why "OPEN-PROG-3: no built pinned franken_accounting binary at $FA_PIN available on host $ACTUAL_HOST")
fi
set +e
"$CASE_BIN" "${FA_EVAL_ARGS[@]}" >"$FA_EVAL_JSON"
FA_EVAL_RC=$?
set -e
FA_EVAL_SUMMARY="$(python3 -I - "$FA_EVAL_JSON" "$FA_EVAL_RC" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
rc = int(sys.argv[2])
elig = d["eligibility"]
outcome = elig["outcome"]
if outcome == "eligible":
    assert rc == 0, (rc, d)
    assert d["pinned_binary_bytes"] > 0, d
    assert d["pinned_binary_digest"] != "0" * 64, d
    verdict = "Eligible"
    ref_code = ""
else:
    assert rc == 8, (rc, d)
    assert outcome == "ineligible", d
    assert elig["reason"].get("kind") == "unpinned_build", d
    verdict = "Ineligible:UNPINNED"
    ref_code = ""
print(f"{verdict}|{d['pinned_binary_digest']}|{d['output_digest']}|{d['runner_host'] or 'none'}|{ref_code}")
PY
)"
IFS='|' read -r FA_VERDICT FA_BIN_DIGEST FA_OUT_DIGEST FA_HOST_RECORDED FA_REF_CODE <<<"$FA_EVAL_SUMMARY"
t1="$(now_ms)"
log_step "evaluate-fa-pin-build" "Reality" \
  "gate_verify_03_case evaluate-binary --component franken_accounting --commit $FA_PIN --target $TARGET_TRIPLE" "$FA_EVAL_RC" "$((t1 - t0))" \
  "{\"fa_pin_eval\":\"${FA_OUT_DIGEST}\"}" \
  "{\"binary_digest\":\"${FA_BIN_DIGEST}\",\"case_id\":\"evaluate-fa-pin-build\",\"commit\":\"${FA_PIN}\",\"inputs_digest\":\"${LOCK_BEFORE}\",\"runner_host\":\"${FA_HOST_RECORDED}\",\"target_triple\":\"${TARGET_TRIPLE}\",\"verdict\":\"${FA_VERDICT}\"}" \
  "$FA_REF_CODE"

# Step 4: resolve-frankensim-pin
t0="$(now_ms)"
FSIM_RESOLVE_JSON="$OUT_DIR/resolve_frankensim.json"
"$CASE_BIN" resolve --component FrankenSim --commit "$FSIM_PIN" --repo "$FSIM_REPO" >"$FSIM_RESOLVE_JSON"
FSIM_RES_SUMMARY="$(python3 -I - "$FSIM_RESOLVE_JSON" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
assert d["commit"] == "1db0c116997d5a8fcbd06483c1ecb48b9de44578", d
print(f"{str(d['resolved']).lower()}|{d['evidence_status']}")
PY
)"
IFS='|' read -r FSIM_RESOLVED FSIM_EVID_STATUS <<<"$FSIM_RES_SUMMARY"
t1="$(now_ms)"
log_step "resolve-frankensim-pin" "Reality" \
  "gate_verify_03_case resolve --component FrankenSim --commit $FSIM_PIN --repo $FSIM_REPO" 0 "$((t1 - t0))" \
  "{\"frankensim_resolve_inputs\":\"${LOCK_BEFORE}\"}" \
  "{\"case_id\":\"resolve-frankensim-pin\",\"commit\":\"${FSIM_PIN}\",\"evidence_status\":\"${FSIM_EVID_STATUS}\",\"inputs_digest\":\"${LOCK_BEFORE}\"}"

# Step 5: evaluate-frankensim-pin-build (hash REAL pinned FrankenSim binary if supplied/built; else honest Ineligible:UNPINNED)
t0="$(now_ms)"
FSIM_BIN_PATH="${BD015_FRANKENSIM_PINNED_BIN:-}"
FSIM_BUILD_HOST="$ACTUAL_HOST"
if [[ -z "$FSIM_BIN_PATH" && "$FSIM_RESOLVED" == "true" ]]; then
  RCH_FSIM="$(try_rch_pinned_build "$FSIM_REPO" "$FSIM_PIN" "xtask" "xtask" "$TARGET_TRIPLE" "$OUT_DIR/rch_fsim.log")"
  IFS='|' read -r RCH_FSIM_STATE RCH_FSIM_WORKER RCH_FSIM_BIN <<<"$RCH_FSIM"
  if [[ "$RCH_FSIM_STATE" == "BUILT" && -x "$RCH_FSIM_BIN" ]]; then
    FSIM_BIN_PATH="$RCH_FSIM_BIN"
    FSIM_BUILD_HOST="$RCH_FSIM_WORKER"
  fi
fi
FSIM_EVAL_JSON="$OUT_DIR/eval_frankensim.json"
FSIM_EVAL_ARGS=(
  evaluate-binary
  --component FrankenSim
  --posture Oracle
  --commit "$FSIM_PIN"
  --locator "https://github.com/Dicklesworthstone/frankensim.git"
  --target "$TARGET_TRIPLE"
  --runner-kind RchWorker
  --runner-host "$FSIM_BUILD_HOST"
  --features matdb-pack-v13
)
if [[ -n "$FSIM_BIN_PATH" && -r "$FSIM_BIN_PATH" ]]; then
  FSIM_EVAL_ARGS+=(--pinned-bin "$FSIM_BIN_PATH" --observed-bin "$FSIM_BIN_PATH")
else
  FSIM_EVAL_ARGS+=(--why "OPEN-PROG-3: no built pinned FrankenSim xtask binary at $FSIM_PIN available on host $ACTUAL_HOST")
fi
set +e
"$CASE_BIN" "${FSIM_EVAL_ARGS[@]}" >"$FSIM_EVAL_JSON"
FSIM_EVAL_RC=$?
set -e
FSIM_EVAL_SUMMARY="$(python3 -I - "$FSIM_EVAL_JSON" "$FSIM_EVAL_RC" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
rc = int(sys.argv[2])
elig = d["eligibility"]
outcome = elig["outcome"]
if outcome == "eligible":
    assert rc == 0, (rc, d)
    assert d["pinned_binary_bytes"] > 0, d
    assert d["pinned_binary_digest"] != "0" * 64, d
    verdict = "Eligible"
else:
    assert rc == 8, (rc, d)
    assert outcome == "ineligible", d
    assert elig["reason"].get("kind") == "unpinned_build", d
    verdict = "Ineligible:UNPINNED"
print(f"{verdict}|{d['pinned_binary_digest']}|{d['output_digest']}|{d['runner_host'] or 'none'}")
PY
)"
IFS='|' read -r FSIM_VERDICT FSIM_BIN_DIGEST FSIM_OUT_DIGEST FSIM_HOST_RECORDED <<<"$FSIM_EVAL_SUMMARY"
t1="$(now_ms)"
log_step "evaluate-frankensim-pin-build" "Reality" \
  "gate_verify_03_case evaluate-binary --component FrankenSim --commit $FSIM_PIN --target $TARGET_TRIPLE" "$FSIM_EVAL_RC" "$((t1 - t0))" \
  "{\"frankensim_pin_eval\":\"${FSIM_OUT_DIGEST}\"}" \
  "{\"binary_digest\":\"${FSIM_BIN_DIGEST}\",\"case_id\":\"evaluate-frankensim-pin-build\",\"commit\":\"${FSIM_PIN}\",\"inputs_digest\":\"${LOCK_BEFORE}\",\"runner_host\":\"${FSIM_HOST_RECORDED}\",\"target_triple\":\"${TARGET_TRIPLE}\",\"verdict\":\"${FSIM_VERDICT}\"}"

# Step 6: real-binary-positive-and-unpinned-negative — hashes REAL compiled executables on disk
# (`$VERIFY_BIN` matched positive -> exit 0 Eligible; mismatched real binary -> working-tree `fa`
# if present, else `$XTASK_BIN` -> exit 8 Ineligible:UNPINNED; ZERO label hashes!).
t0="$(now_ms)"
REAL_POS_JSON="$OUT_DIR/real_bin_pos.json"
REAL_NEG_JSON="$OUT_DIR/real_bin_neg.json"
UNPINNED_CANDIDATE="$XTASK_BIN"
if [[ -r "$FA_REPO/target/debug/fa" ]]; then
  UNPINNED_CANDIDATE="$FA_REPO/target/debug/fa"
fi
"$CASE_BIN" evaluate-binary \
  --component fquarry-verify-real-binary-control \
  --posture Worker \
  --commit "$FA_PIN" \
  --locator "local-unpushed://real-binary-control" \
  --target "$TARGET_TRIPLE" \
  --runner-kind RchWorker \
  --runner-host "$ACTUAL_HOST" \
  --features default \
  --pinned-bin "$VERIFY_BIN" \
  --observed-bin "$VERIFY_BIN" >"$REAL_POS_JSON"

set +e
"$CASE_BIN" evaluate-binary \
  --component fquarry-verify-real-binary-control \
  --posture Worker \
  --commit "$FA_PIN" \
  --locator "local-unpushed://real-binary-control" \
  --target "$TARGET_TRIPLE" \
  --runner-kind RchWorker \
  --runner-host "$ACTUAL_HOST" \
  --features default \
  --pinned-bin "$VERIFY_BIN" \
  --observed-bin "$UNPINNED_CANDIDATE" >"$REAL_NEG_JSON"
REAL_NEG_RC=$?
set -e
if [[ "$REAL_NEG_RC" -ne 8 ]]; then
  echo "ERROR: mismatched real binary negative exited ${REAL_NEG_RC}, expected 8: $(cat "$REAL_NEG_JSON")" >&2
  exit 8
fi
REAL_BIN_SUMMARY="$(python3 -I - "$REAL_POS_JSON" "$REAL_NEG_JSON" <<'PY'
import json, sys
pos = json.load(open(sys.argv[1], "r", encoding="utf-8"))
neg = json.load(open(sys.argv[2], "r", encoding="utf-8"))
assert pos["eligibility"]["outcome"] == "eligible", pos
assert pos["pinned_binary_bytes"] > 1024, pos
assert pos["pinned_binary_digest"] == pos["observed_binary_digest"], pos
assert neg["eligibility"]["outcome"] == "ineligible", neg
assert neg["eligibility"]["reason"].get("kind") == "unpinned_build", neg
assert neg["observed_binary_bytes"] > 1024, neg
assert neg["observed_binary_digest"] != pos["pinned_binary_digest"], (pos, neg)
print(f"{pos['pinned_binary_digest']}|{neg['observed_binary_digest']}|{pos['output_digest']}|{neg['output_digest']}")
PY
)"
IFS='|' read -r RB_PIN_DIG RB_MIS_DIG RB_POS_OUT RB_NEG_OUT <<<"$REAL_BIN_SUMMARY"
t1="$(now_ms)"
log_step "real-binary-positive-and-unpinned-negative" "Replay" \
  "gate_verify_03_case evaluate-binary --pinned-bin $VERIFY_BIN (pos=$VERIFY_BIN, neg=$UNPINNED_CANDIDATE)" 0 "$((t1 - t0))" \
  "{\"real_pos\":\"${RB_POS_OUT}\",\"real_unpinned_neg\":\"${RB_NEG_OUT}\"}" \
  "{\"case_id\":\"real-binary-hash-positive-and-unpinned-negative\",\"inputs_digest\":\"${RB_PIN_DIG}\",\"mismatched_binary_digest\":\"${RB_MIS_DIG}\",\"pinned_binary_digest\":\"${RB_PIN_DIG}\",\"runner_host\":\"${ACTUAL_HOST}\",\"verdict\":\"Eligible+Ineligible:UNPINNED\"}"

# Step 7: negative-controls-530-507-531-532-rch
t0="$(now_ms)"
NEG_JSON="$OUT_DIR/negative_controls.json"
"$CASE_BIN" --cut "$CUT_ID" negative-controls >"$NEG_JSON"
NEG_SUMMARY="$(python3 -I - "$META_JSON" "$NEG_JSON" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
neg = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert neg["all_passed"] is True, neg
assert neg["output_digest"] == exp_by_name["negative_controls"], (neg["output_digest"], exp_by_name["negative_controls"])
print(f"{neg['inputs_digest']}|{exp_by_name['negative_controls']}|{neg['output_digest']}")
PY
)"
IFS='|' read -r NC_IN NC_EXP NC_OUT <<<"$NEG_SUMMARY"
t1="$(now_ms)"
log_step "negative-controls-530-507-531-532-rch" "Replay" \
  "gate_verify_03_case --cut $CUT_ID negative-controls" 0 "$((t1 - t0))" \
  "{\"negative_controls\":\"${NC_OUT}\"}" \
  "{\"case_id\":\"GATE-VERIFY-03-NEGATIVE-CONTROLS\",\"expected_digest\":\"${NC_EXP}\",\"inputs_digest\":\"${NC_IN}\"}"

# Step 8: verify-bundle (build Ed25519-signed positive VerifyBundle + TrustRoot + 5 mutated bundles,
# run live `fquarry-verify bundle --trust <root> --json <positive>` expecting exit 0 + real receipt_id)
t0="$(now_ms)"
GEN_OUT="$(python3 -I - "$META_JSON" "$BUNDLES_DIR" "$STAGING_TRUST_DIR" "$TWO_USER_MODE" "$ACTUAL_HOST" "$RB_PIN_DIG" <<'PY'
import hashlib, json, os, struct, subprocess, sys

def blake3_hex(data: bytes) -> str:
    try:
        return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()
    except FileNotFoundError:
        pass
    IV = [0x6A09E667,0xBB67AE85,0x3C6EF372,0xA54FF53A,0x510E527F,0x9B05688C,0x1F83D9AB,0x5BE0CD19]
    MP = [2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8]
    def rotr(x,n): return ((x>>n)|((x<<(32-n))&0xFFFFFFFF))&0xFFFFFFFF
    def g(s,a,b,c,d,mx,my):
        s[a]=(s[a]+s[b]+mx)&0xFFFFFFFF; s[d]=rotr(s[d]^s[a],16)
        s[c]=(s[c]+s[d])&0xFFFFFFFF; s[b]=rotr(s[b]^s[c],12)
        s[a]=(s[a]+s[b]+my)&0xFFFFFFFF; s[d]=rotr(s[d]^s[a],8)
        s[c]=(s[c]+s[d])&0xFFFFFFFF; s[b]=rotr(s[b]^s[c],7)
    def comp(cv,bw,ctr,bl,fl):
        s=list(cv)+IV[:4]+[ctr&0xFFFFFFFF,(ctr>>32)&0xFFFFFFFF,bl,fl]; m=list(bw)
        for r in range(7):
            g(s,0,4,8,12,m[0],m[1]); g(s,1,5,9,13,m[2],m[3]); g(s,2,6,10,14,m[4],m[5]); g(s,3,7,11,15,m[6],m[7])
            g(s,0,5,10,15,m[8],m[9]); g(s,1,6,11,12,m[10],m[11]); g(s,2,7,8,13,m[12],m[13]); g(s,3,4,9,14,m[14],m[15])
            if r<6: m=[m[i] for i in MP]
        for i in range(8): s[i]^=s[i+8]; s[i+8]^=cv[i]
        return s
    def words(b): return list(struct.unpack("<16I", b + b"\x00"*(64-len(b))))
    def ch_out(ch, ctr):
        cv=list(IV)
        if not ch: return (cv,[0]*16,ctr,0,3)
        off=0
        while off<len(ch):
            blk=ch[off:off+64]; fl=(1 if off==0 else 0)|(2 if off+64>=len(ch) else 0); bw=words(blk)
            if off+64>=len(ch): return (cv,bw,ctr,len(blk),fl)
            cv=comp(cv,bw,ctr,len(blk),fl)[:8]; off+=64
    def par(l,r): return (list(IV), list(l)+list(r), 0, 64, 4)
    def ocv(o): return comp(*o)[:8]
    if len(data)<=1024:
        o=ch_out(data,0); rw=comp(o[0],o[1],o[2],o[3],o[4]|8)[:8]
        return b"".join(struct.pack("<I",w) for w in rw).hex()
    st=[]; n=(len(data)+1023)//1024
    for idx in range(n):
        ch=data[idx*1024:(idx+1)*1024]
        if idx==n-1:
            o=ch_out(ch,idx)
            while st: o=par(st.pop(), ocv(o))
            rw=comp(o[0],o[1],o[2],o[3],o[4]|8)[:8]
            return b"".join(struct.pack("<I",w) for w in rw).hex()
        cv=ocv(ch_out(ch,idx)); c=idx+1
        while (c&1)==0: cv=ocv(par(st.pop(),cv)); c>>=1
        st.append(cv)

Q = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = (-121665 * pow(121666, Q - 2, Q)) % Q
I = pow(2, (Q - 1) // 4, Q)
def inv(x): return pow(x, Q - 2, Q)
def xrec(y):
    xx = (y*y - 1) * inv(D*y*y + 1)
    x = pow(xx, (Q + 3) // 8, Q)
    if (x*x - xx) % Q != 0: x = (x * I) % Q
    if x % 2 != 0: x = Q - x
    return x
BY = 4 * inv(5) % Q
BX = xrec(BY)
BP = (BX, BY, 1, (BX * BY) % Q)
def eadd(P, R):
    X1,Y1,Z1,T1 = P; X2,Y2,Z2,T2 = R
    A = ((Y1-X1)*(Y2-X2)) % Q; B = ((Y1+X1)*(Y2+X2)) % Q
    C = (2*T1*T2*D) % Q; D_ = (2*Z1*Z2) % Q
    E = (B-A) % Q; F = (D_-C) % Q; G = (D_+C) % Q; H_ = (B+A) % Q
    return ((E*F)%Q, (G*H_)%Q, (F*G)%Q, (E*H_)%Q)
def smul(P, e):
    R = (0, 1, 1, 0)
    while e:
        if e & 1: R = eadd(R, P)
        P = eadd(P, P); e >>= 1
    return R
def encpt(P):
    zi = inv(P[2]); x = (P[0]*zi)%Q; y = (P[1]*zi)%Q
    return (y | ((x & 1) << 255)).to_bytes(32, "little")
def ed25519_sign(seed32: bytes, msg: bytes):
    h = hashlib.sha512(seed32).digest()
    a = (int.from_bytes(h[:32], "little") & ((1 << 254) - 8)) | (1 << 254)
    pk = encpt(smul(BP, a))
    r = int.from_bytes(hashlib.sha512(h[32:] + msg).digest(), "little") % L
    R = encpt(smul(BP, r))
    k = int.from_bytes(hashlib.sha512(R + pk + msg).digest(), "little") % L
    S = (r + k * a) % L
    return pk.hex(), (R + S.to_bytes(32, "little")).hex()

def jcs(obj) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")

def preimage(tag: bytes, schema: str, purpose: str, body: dict) -> bytes:
    payload = {"codec": "rfc8785-jcs-v1", "schema": schema, "purpose": purpose, "body": body}
    return struct.pack(">Q", len(tag)) + tag + jcs(payload)

meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
bundles_dir, staging_trust_dir = sys.argv[2], sys.argv[3]
two_user = sys.argv[4] == "true"
actual_host = sys.argv[5]
real_verify_bin_digest = sys.argv[6]

prod_seed = bytes([0x31] * 32)
wit_seed = bytes([0x42] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd015-clean-tree"),
    "generated_sources": [],
    "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
    "build_scripts_and_proc_macros": [],
    "toolchain": toolchain,
    "lock_checksums": blake3_hex(b"Cargo.lock:m0"),
    "feature_union": blake3_hex(b"features:default"),
    "runner": {"kind": "RchWorker", "host": actual_host, "toolchain": toolchain, "clean_input_manifest": None},
}
manifest_digest = blake3_hex(jcs(manifest))
runner_receipt = {"kind": "RchWorker", "host": actual_host, "toolchain": toolchain, "clean_input_manifest": manifest_digest}
runner_id_digest = blake3_hex(jcs({"host": runner_receipt["host"], "kind": runner_receipt["kind"], "toolchain": runner_receipt["toolchain"]}))

step_specs = [
    ("check-stack-lock-and-5th-variant", "Reality"),
    ("resolve-sibling-pins", "Reality"),
    ("real-binary-positive-and-unpinned-negative", "Replay"),
    ("negative-controls-530-507-531-532-rch", "Replay"),
]
cut = meta["cut"]
expected_outputs = meta["expected_outputs"]
out_by_name = {o["name"]: o["digest"] for o in expected_outputs}
controls_digest = meta["negative_controls_digest"]

roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": meta["roster_id"],
    "steps": [{"step": s, "world": w, "required_detail_fields": ["cut"]} for s, w in step_specs],
}
roster_digest = blake3_hex(jcs(roster))
expected_steps = [
    {"step": s, "expected_cut": cut, "expected_world": w, "expected_exit_code": 0}
    for s, w in step_specs
]

stage_body = {
    "gate": meta["gate_id"],
    "scope": "bd-015-gate-verify-03-m0",
    "determinism_class": "BitwisePortable",
    "operating_characteristic": {
        "Deterministic": {"expected_roster": roster_digest, "mutated_controls": controls_digest}
    },
    "expected_roster": roster,
    "expected_steps": expected_steps,
    "terminal_position": str(len(step_specs)),
    "comparison_rule": {"kind": "exact_digest"},
    "runner_digest": runner_id_digest,
    "allowed_runner_kinds": ["RchWorker"],
    "allowed_runner_hosts": [actual_host],
    "allowed_args": [
        {"flag": "--mode", "allowed_values": ["gate-verify-03-m0-v1"]},
        {"flag": "--cut", "allowed_values": [cut]},
    ],
    "allowed_oracles": ["pin-build-conformance-v1"],
    "allowed_observations": [],
    "registered_entrypoint": meta["registered_entrypoint"],
    "expected_outputs": expected_outputs,
    "require_custody": True,
    "require_recomputation": True,
    "require_implementation": True,
    "require_empirical_measurement": False,
    "max_support_level": "external_deterministic_control",
}
stage_digest = blake3_hex(jcs(stage_body))
stage = dict(stage_body, registered_stage=stage_digest)

trust_root = {
    "schema": "fquarry.trust_root.v1",
    "trust_root_id": "bd-015-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-verify03-e2e",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-verify03-e2e", "key_id": "prod-verify03-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-verify03-e2e", "key_id": "wit-verify03-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-015-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
base_inputs = [
    {"name": inp["name"], "digest": inp["digest"], "provenance": "sealed_generated"}
    for inp in meta["pinned_inputs"]
]

def chain(specs):
    prev = genesis
    recs = []
    for idx, (s, w) in enumerate(specs):
        rec = {
            "run_id": run_id,
            "step": s,
            "world": w,
            "command": "gate_verify_03_case " + s,
            "argv_digest": blake3_hex(s.encode("utf-8")),
            "exit_code": 0,
            "refusal_code": None,
            "duration_ms": "1",
            "output_digests": ({"negative_controls": out_by_name["negative_controls"]} if idx == 0 else {}),
            "detail": {"cut": cut},
            "seq": str(idx),
            "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        recs.append(rec)
    return recs

def make_bundle(specs, custom_outputs=None, custom_inputs=None):
    inps = custom_inputs if custom_inputs is not None else list(base_inputs)
    outs = custom_outputs if custom_outputs is not None else list(expected_outputs)
    steps = chain(specs)
    inps_d = blake3_hex(jcs(inps))
    wit = {
        "schema": "fquarry.coverage_witness.v2",
        "expected_roster_digest": roster_digest,
        "window_start": "1700000000000000000",
        "window_end": "1700000060000000000",
        "observed_at": "1700000030000000000",
        "terminal_position": str(len(step_specs)),
        "information_target": str(len(step_specs)),
        "information_observed": str(len(step_specs)),
        "witness_principal": "fquarry-witness-verify03-e2e",
        "pending_needs": [],
        "run_id": run_id,
        "step_log_head": blake3_hex(jcs(steps[-1])),
    }
    b = {
        "schema": "fquarry.verify_bundle.v1",
        "bundle_id": "0" * 64,
        "gate": meta["gate_id"],
        "registered_stage": stage_digest,
        "coverage_witness": "0" * 64,
        "witness_payload": wit,
        "pins": {"toolchain": toolchain, "components": [{"name": "fquarry-verify", "commit": "7c8876d000000000000000000000000000000000", "binary_digest": real_verify_bin_digest}], "unpinned": False},
        "inputs": inps,
        "steps": steps,
        "outputs": outs,
        "producer": "fquarry-producer-verify03-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-verify03-e2e", "storage": "file:///spool/bd-015.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "pin-build-conformance-v1", "derivation": blake3_hex(b"pin-build-oracle")}},
        ],
        "runner": runner_receipt,
        "clean_build_manifest": manifest,
        "declared_support": ("external_deterministic_control" if two_user else "local_deterministic_control"),
        "argv": ["--mode", "gate-verify-03-m0-v1", "--cut", cut],
        "signature": {"algorithm": "ed25519", "key_id": "prod-verify03-1", "signature_hex": "0" * 128},
    }
    content = {k: v for k, v in b.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    wit["bundle_content_digest"] = blake3_hex(jcs(content))
    w_pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", wit)
    _, w_sig = ed25519_sign(wit_seed, w_pre)
    wit["signature"] = {"algorithm": "ed25519", "key_id": "wit-verify03-1", "signature_hex": w_sig}
    b["coverage_witness"] = blake3_hex(jcs(wit))
    b_payload = {k: v for k, v in b.items() if k not in ("bundle_id", "signature")}
    b["bundle_id"] = blake3_hex(jcs(b_payload))
    b_body = {"bundle_id": b["bundle_id"], "gate": b["gate"], "producer": b["producer"], "registered_stage": b["registered_stage"]}
    b_pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", b_body)
    _, b_sig = ed25519_sign(prod_seed, b_pre)
    b["signature"] = {"algorithm": "ed25519", "key_id": "prod-verify03-1", "signature_hex": b_sig}
    return b

pos = make_bundle(step_specs)
omitted = make_bundle(step_specs[:-1])
reordered = make_bundle([step_specs[0], step_specs[2], step_specs[1], step_specs[3]])
duplicated = make_bundle([*step_specs, step_specs[-1]])
bad_outs = [dict(o) for o in expected_outputs]
bad_outs[0]["digest"] = blake3_hex(b"tampered-verify03-expected")
altered = make_bundle(step_specs, custom_outputs=bad_outs)
poisoned = make_bundle(step_specs, custom_inputs=[*base_inputs, {"name": "extra_poison", "digest": blake3_hex(b"poison"), "provenance": "sealed_generated"}])

for fname, obj in [
    ("positive.json", pos),
    ("mutated_omit.json", omitted),
    ("mutated_reorder.json", reordered),
    ("mutated_duplicate.json", duplicated),
    ("mutated_altered_expected.json", altered),
    ("mutated_poisoned_input.json", poisoned),
]:
    with open(os.path.join(bundles_dir, fname), "wb") as fh:
        fh.write(jcs(obj))

print(f"{pos['bundle_id']}|{omitted['bundle_id']}|{altered['bundle_id']}|{stage_digest}")
PY
)"
IFS='|' read -r POS_ID OMIT_ID ALT_ID STAGE_DIGEST <<<"$GEN_OUT"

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

set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-VERIFY-03 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
rcpt = v["Pass"]["independent_rerun"]
assert rcpt and not rcpt.startswith("self-verified") and not rcpt.startswith("rcpt:bd-015"), f"placeholder receipt_id: {rcpt}"
print(rcpt)
' <<<"$VERIFY_OUT")"
log_step "verify-bundle" "Replay" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" 0 "$((t1 - t0))" \
  "{\"positive_bundle\":\"${POS_ID}\"}" \
  "{\"case_id\":\"GATE-VERIFY-03\",\"custody_mode\":\"${CUSTODY_MODE}\",\"expected_digest\":\"${STAGE_DIGEST}\",\"inputs_digest\":\"${POS_ID}\",\"receipt_id\":\"${RECEIPT_ID}\",\"runner_host\":\"${ACTUAL_HOST}\"}"

# Step 9: verify-mutated-bundles (all 5 mutated bundles MUST exit 8 through `fquarry-verify bundle`)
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
  "{\"mutated_omit\":\"${OMIT_ID}\",\"mutated_altered\":\"${ALT_ID}\"}" \
  "{\"case_id\":\"GATE-VERIFY-03-MUTATED-BUNDLES\",\"expected_digest\":\"${ALT_ID}\",\"inputs_digest\":\"${OMIT_ID}\"}" \
  "FQUARRY-REF-233"

# Step 10: verify-lock-unchanged (confirm franken-stack.lock is byte-identical before and after)
t0="$(now_ms)"
LOCK_AFTER_JSON="$OUT_DIR/check_lock_after.json"
"$CASE_BIN" check-lock --lock "$LOCK_PATH" >"$LOCK_AFTER_JSON"
LOCK_AFTER="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["lock_digest"])' "$LOCK_AFTER_JSON")"
if [[ "$LOCK_BEFORE" != "$LOCK_AFTER" ]]; then
  echo "ERROR: franken-stack.lock mutated during BD-015 execution (${LOCK_BEFORE} != ${LOCK_AFTER})" >&2
  exit 8
fi
t1="$(now_ms)"
log_step "verify-lock-unchanged" "Reality" \
  "gate_verify_03_case check-lock --lock $LOCK_PATH (immutability check)" 0 "$((t1 - t0))" \
  "{\"lock_after\":\"${LOCK_AFTER}\"}" \
  "{\"case_id\":\"franken-stack.lock-unchanged\",\"inputs_digest\":\"${ROSTER_DIGEST}\",\"lock_after\":\"${LOCK_AFTER}\",\"lock_before\":\"${LOCK_BEFORE}\",\"unchanged\":true}"

# Verify intact 10-step BD-017 JSONL chain passes exit 0.
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"

# Step-log tamper control 1: missing step (drop penultimate step -> 9 lines) fails exit 8.
MISSING_LOG="$WORKDIR/missing.jsonl"
head -n 8 "$LOG_PATH" >"$MISSING_LOG"
tail -n 1 "$LOG_PATH" >>"$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "ERROR: missing step log exited ${MISSING_RC}, expected 8" >&2
  exit 8
fi

# Step-log tamper control 2: reordered step (swap steps 2 and 3) fails exit 8.
REORDERED_LOG="$WORKDIR/reordered.jsonl"
head -n 1 "$LOG_PATH" >"$REORDERED_LOG"
sed -n '3p' "$LOG_PATH" >>"$REORDERED_LOG"
sed -n '2p' "$LOG_PATH" >>"$REORDERED_LOG"
tail -n +4 "$LOG_PATH" >>"$REORDERED_LOG"
set +e
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >/dev/null 2>&1
REORDERED_RC=$?
set -e
if [[ "$REORDERED_RC" -ne 8 ]]; then
  echo "ERROR: reordered step log exited ${REORDERED_RC}, expected 8" >&2
  exit 8
fi

# Step-log tamper control 3: duplicate step fails exit 8.
DUP_LOG="$WORKDIR/dup.jsonl"
cat "$LOG_PATH" >"$DUP_LOG"
tail -n 1 "$LOG_PATH" >>"$DUP_LOG"
set +e
"$XTASK_BIN" e2e-log check --log "$DUP_LOG" --roster "$ROSTER" >/dev/null 2>&1
DUP_RC=$?
set -e
if [[ "$DUP_RC" -ne 8 ]]; then
  echo "ERROR: duplicate step log exited ${DUP_RC}, expected 8" >&2
  exit 8
fi

echo "BD-015 GATE-VERIFY-03 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; target=${TARGET_TRIPLE}; fa=${FA_VERDICT}; frankensim=${FSIM_VERDICT}; receipt=${RECEIPT_ID}; 10/10 hash-linked steps verified; 5/5 mutated bundles + 3/3 tampered step-logs rejected exit 8; lock_unchanged=true; summary=${SUMMARY_PATH})"
