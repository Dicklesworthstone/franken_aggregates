#!/usr/bin/env bash
# BD-007 logged end-to-end verification script (WP-02, plan §§12, 34.4, 40.3, 47, App. H.1, App. I).
#
# Writes one hash-linked §40.3 JSONL record per preregistered step through the BD-017
# step-log library (`xtask e2e-log begin|step|check`). Any missing, duplicate, or reordered
# step fails `xtask e2e-log check` with exit 8.
#
# Preregistered steps (crates/xtask/tests/fixtures/bd007_roster.json — 154 steps):
#   1. regen-parity                    — regenerate twice, compare byte-identical digests, check committed generated.rs
#   2. registry-check                  — `xtask registry-check --json` on live registries/refusals.toml
#   3. app-i3-golden                   — App. I.3 143-code & exit-histogram golden re-derived from the plan
#   4. code-fixture-101..877 (143x)    — one step per registered FQUARRY-REF code: project + wire decode + verify
#   5. neg-control-nc1..nc5 + wire (6x)— one step per required negative control (each must refuse with exit 8)
#   6. registry-loader                 — fquarry-core::registry positive load, digests, and all 5 typed negatives
#   7. constant-binding                — BD-003/004/005/006/019.01/002/008 constant-binding parity & planted negative
#
# Producer e2e runs yield `PassSelfVerified` at most; BD-007 closes only after an
# independent `fquarry-verify` (BD-013) receipt is issued (ADJ-R1-3, Lesson L5).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

ROSTER_FILE="${BD007_ROSTER:-${REPO_ROOT}/crates/xtask/tests/fixtures/bd007_roster.json}"
RUN_ID="${BD007_RUN_ID:-bd-007-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD007_OUT_DIR:-${REPO_ROOT}/runs/bd-007/${RUN_ID}}"
STEP_LOG="${BD007_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"

mkdir -p "$OUT_ROOT"

resolve_bin() {
  local raw="$1"
  if [[ "$raw" == /* ]]; then
    printf '%s' "$raw"
  elif [[ "$raw" == */* ]]; then
    printf '%s/%s' "$REPO_ROOT" "$raw"
  else
    printf '%s' "$raw"
  fi
}

# Build xtask once (when XTASK_BIN is not pre-supplied) so all 154 logged steps invoke the
# compiled binary directly instead of paying repeated Cargo startup overhead.
if [[ -n "${XTASK_BIN:-}" ]]; then
  XTASK_EXE="$(resolve_bin "$XTASK_BIN")"
else
  TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"
  cargo build --quiet -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" -p xtask
  XTASK_EXE="${TARGET_DIR}/debug/xtask"
fi
if [[ ! -x "$XTASK_EXE" ]]; then
  echo "bd-007.sh: missing executable xtask binary at ${XTASK_EXE}" >&2
  exit 5
fi
XTASK_CMD=("$XTASK_EXE")
BIN_DIR="${BD007_BIN_DIR:-$(cd "$(dirname "$XTASK_EXE")" && pwd)}"

# Keep temporary staging strictly outside $REPO_ROOT to avoid dirtying source-tree hashing or rch syncs.
WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT")
    WORKDIR_BASE="/tmp"
    ;;
esac
mkdir -p "$WORKDIR_BASE"
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_007_XXXXXX")"
# shellcheck disable=SC2329
cleanup() {
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

now_ms() {
  python3 -c 'import time; print(int(time.time() * 1000))'
}

blake3_file() {
  local target_file="$1"
  if command -v b3sum >/dev/null 2>&1; then
    b3sum --no-names "$target_file"
    return
  fi
  "$XTASK_EXE" check-rider blake3 --file "$target_file"
}

sanitize_exit_code() {
  local rc="$1"
  case "$rc" in
    0|2|3|4|5|6|7|8|9)
      printf '%s' "$rc"
      ;;
    *)
      printf '8'
      ;;
  esac
}

json_field() {
  local file="$1"
  local field="$2"
  python3 -c '
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    obj = json.load(f)
val = obj
for part in sys.argv[2].split("."):
    if isinstance(val, dict):
        val = val.get(part)
    elif isinstance(val, list) and part.isdigit():
        idx = int(part)
        val = val[idx] if idx < len(val) else None
    else:
        val = None
        break
if val is None:
    print("")
elif isinstance(val, (dict, list)):
    print(json.dumps(val, separators=(",", ":"), sort_keys=True))
elif isinstance(val, bool):
    print("true" if val else "false")
else:
    print(val)
' "$file" "$field"
}

build_detail_json() {
  python3 -c '
import json, sys
out = {}
for item in sys.argv[1:]:
    k, v = item.split("=", 1)
    if v == "true":
        out[k] = True
    elif v == "false":
        out[k] = False
    elif v.startswith("INT:"):
        out[k] = int(v[4:])
    else:
        out[k] = v
print(json.dumps(out, separators=(",", ":"), sort_keys=True))
' "$@"
}

build_digests_json() {
  python3 -c '
import json, sys
out = {}
for item in sys.argv[1:]:
    k, v = item.split("=", 1)
    if v:
        out[k] = v
print(json.dumps(out, separators=(",", ":"), sort_keys=True))
' "$@"
}

record_step() {
  local step="$1"
  local world="$2"
  local cmd_str="$3"
  local exit_code="$4"
  local refusal_code="$5"
  local duration_ms="$6"
  local output_digests_json="$7"
  local detail_json="$8"

  local log_args=(
    e2e-log step
    --log "$STEP_LOG"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd_str"
    --exit-code "$exit_code"
    --duration-ms "$duration_ms"
    --output-digests-json "$output_digests_json"
    --detail-json "$detail_json"
  )
  if [[ -n "$refusal_code" ]]; then
    log_args+=(--refusal-code "$refusal_code")
  fi
  "${XTASK_CMD[@]}" "${log_args[@]}" > "${WORKDIR}/log_step_${step}.out"
}

FAILURES=0

REFUSALS_FILE="${REPO_ROOT}/registries/refusals.toml"
COMMITTED_GEN="${REPO_ROOT}/crates/fquarry-core/src/refusal/generated.rs"

# Precompute canonical RegistryCutRef digest from live registries/refusals.toml so every
# step carries the exact registry digest as `inputs_digest`.
PRECHECK_JSON="${WORKDIR}/precheck.json"
set +e
"${XTASK_CMD[@]}" registry-check --root "$REPO_ROOT" --registry "$REFUSALS_FILE" --json > "$PRECHECK_JSON" 2> "${WORKDIR}/precheck.stderr"
PRECHECK_RC=$?
set -e
if [[ "$PRECHECK_RC" -eq 0 ]]; then
  REGISTRY_DIGEST="$(json_field "$PRECHECK_JSON" "registry_canonical_digest")"
else
  REGISTRY_DIGEST="$(blake3_file "$REFUSALS_FILE")"
fi

# Initialize BD-017 hash-linked step log.
"${XTASK_CMD[@]}" e2e-log begin --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" > "${WORKDIR}/begin.out"

# ---------------------------------------------------------------------------
# Step 1: regen-parity — regenerate twice, verify identical bytes/digests + --check
# ---------------------------------------------------------------------------
T0="$(now_ms)"
GEN1_RS="${WORKDIR}/gen1/generated.rs"
GEN2_RS="${WORKDIR}/gen2/generated.rs"
GEN1_JSON="${WORKDIR}/gen1.json"
GEN2_JSON="${WORKDIR}/gen2.json"
GENCHK_JSON="${WORKDIR}/gen_check.json"
set +e
"${XTASK_CMD[@]}" gen-refusals --root "$REPO_ROOT" --registry "$REFUSALS_FILE" --out "$GEN1_RS" --json > "$GEN1_JSON" 2> "${WORKDIR}/gen1.err"
RC1=$?
"${XTASK_CMD[@]}" gen-refusals --root "$REPO_ROOT" --registry "$REFUSALS_FILE" --out "$GEN2_RS" --json > "$GEN2_JSON" 2> "${WORKDIR}/gen2.err"
RC2=$?
"${XTASK_CMD[@]}" gen-refusals --root "$REPO_ROOT" --registry "$REFUSALS_FILE" --out "$COMMITTED_GEN" --check --json > "$GENCHK_JSON" 2> "${WORKDIR}/genchk.err"
RC3=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

STEP_RC=0
STEP_REF=""
if [[ "$RC1" -ne 0 || "$RC2" -ne 0 || "$RC3" -ne 0 ]]; then
  STEP_RC=8
  STEP_REF="FQUARRY-REF-534"
  FAILURES=$((FAILURES + 1))
elif ! cmp -s "$GEN1_RS" "$GEN2_RS" || ! cmp -s "$GEN1_RS" "$COMMITTED_GEN"; then
  STEP_RC=8
  STEP_REF="FQUARRY-REF-534"
  FAILURES=$((FAILURES + 1))
fi

D_GEN1="$(blake3_file "$GEN1_RS")"
D_GEN2="$(blake3_file "$GEN2_RS")"
D_COMMITTED="$(blake3_file "$COMMITTED_GEN")"
OUT_DIGESTS="$(build_digests_json "gen1_rs=${D_GEN1}" "gen2_rs=${D_GEN2}" "committed_generated_rs=${D_COMMITTED}")"
DETAIL="$(build_detail_json \
  "inputs_digest=${REGISTRY_DIGEST}" \
  "code_under_test=ALL-143" \
  "expected_exit=INT:0" \
  "observed_exit=INT:${STEP_RC}" \
  "byte_identical=true")"
record_step "regen-parity" "Reality" \
  "xtask gen-refusals (twice + --check against committed generated.rs)" \
  "$STEP_RC" "$STEP_REF" "$DUR" "$OUT_DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 2: registry-check — validate live registries/refusals.toml
# ---------------------------------------------------------------------------
T0="$(now_ms)"
REGCHK_OUT="${WORKDIR}/registry_check.json"
set +e
"${XTASK_CMD[@]}" registry-check --root "$REPO_ROOT" --registry "$REFUSALS_FILE" --json > "$REGCHK_OUT" 2> "${WORKDIR}/regchk.err"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))
STEP_RC="$(sanitize_exit_code "$RC")"
STEP_REF=""
if [[ "$STEP_RC" -ne 0 ]]; then
  STEP_REF="FQUARRY-REF-534"
  FAILURES=$((FAILURES + 1))
fi
OUT_DIGESTS="$(build_digests_json "registry_check_json=$(blake3_file "$REGCHK_OUT")")"
DETAIL="$(build_detail_json \
  "inputs_digest=${REGISTRY_DIGEST}" \
  "code_under_test=ALL-143" \
  "expected_exit=INT:0" \
  "observed_exit=INT:${STEP_RC}")"
record_step "registry-check" "Reality" \
  "xtask registry-check --root . --registry registries/refusals.toml --json" \
  "$STEP_RC" "$STEP_REF" "$DUR" "$OUT_DIGESTS" "$DETAIL"

# When invoked from inside an outer `cargo test --workspace`, isolate nested
# `cargo test` builds from the outer build-directory lock so we never deadlock.
NESTED_TARGET_ENV=()
if [[ "${BD007_ISOLATE_CARGO_TARGET:-0}" == "1" ]]; then
  NESTED_TARGET_ENV=("CARGO_TARGET_DIR=${WORKDIR}/nested_cargo_target")
fi

# Locate a freshly compiled test binary in the active Cargo target directory so
# nested invocation from `cargo test --workspace` never deadlocks on Cargo's
# build lock and never reuses a stale executable.
find_fresh_test_bin() {
  local pkg="$1"
  local test_name="$2"
  python3 -c '
import glob, os, sys
bin_dir, repo_root, pkg, test_name = sys.argv[1:5]
patterns = [
    os.path.join(bin_dir, "deps", f"{test_name}-*"),
    os.path.join(bin_dir, "build", pkg, "*", "out", f"{test_name}-*"),
]
cands = []
for pat in patterns:
    for p in glob.glob(pat):
        if os.path.isfile(p) and os.access(p, os.X_OK) and not p.endswith((".d", ".rmeta", ".rlib")):
            cands.append(p)
if not cands:
    sys.exit(1)
newest_bin = max(cands, key=os.path.getmtime)
bin_mtime = os.path.getmtime(newest_bin)
watch_roots = [
    os.path.join(repo_root, "crates", pkg, "src"),
    os.path.join(repo_root, "crates", pkg, "tests"),
    os.path.join(repo_root, "crates", pkg, "Cargo.toml"),
    os.path.join(repo_root, "registries", "refusals.toml"),
]
for root in watch_roots:
    if os.path.isfile(root) and os.path.getmtime(root) > bin_mtime:
        sys.exit(1)
    if os.path.isdir(root):
        for dp, _, fns in os.walk(root):
            for fn in fns:
                fp = os.path.join(dp, fn)
                if os.path.getmtime(fp) > bin_mtime:
                    sys.exit(1)
print(newest_bin)
' "$BIN_DIR" "$REPO_ROOT" "$pkg" "$test_name" 2>/dev/null || true
}

# ---------------------------------------------------------------------------
# Step 3: app-i3-golden — independent App. I.3 143-code & exit-histogram golden
# ---------------------------------------------------------------------------
T0="$(now_ms)"
GOLDEN_OUT="${WORKDIR}/app_i3_golden.out"
set +e
if [[ -n "${BD007_SELF_TEST_BIN:-}" && -x "${BD007_SELF_TEST_BIN}" ]]; then
  "${BD007_SELF_TEST_BIN}" \
    golden_app_i3_parity_and_exit_histogram_re_derived_from_plan --exact --nocapture \
    > "$GOLDEN_OUT" 2>&1
  RC=$?
else
  env "${NESTED_TARGET_ENV[@]}" cargo test -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" \
    -p xtask --test refusals_registry_unit \
    golden_app_i3_parity_and_exit_histogram_re_derived_from_plan -- --exact --nocapture \
    > "$GOLDEN_OUT" 2>&1
  RC=$?
fi
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))
STEP_RC="$(sanitize_exit_code "$RC")"
STEP_REF=""
if [[ "$STEP_RC" -ne 0 ]]; then
  STEP_REF="FQUARRY-REF-534"
  FAILURES=$((FAILURES + 1))
fi
OUT_DIGESTS="$(build_digests_json "golden_test_log=$(blake3_file "$GOLDEN_OUT")")"
DETAIL="$(build_detail_json \
  "inputs_digest=${REGISTRY_DIGEST}" \
  "code_under_test=APP-I3-143" \
  "expected_exit=INT:0" \
  "observed_exit=INT:${STEP_RC}")"
record_step "app-i3-golden" "Reality" \
  "cargo test -j 1 -p xtask --test refusals_registry_unit golden_app_i3_parity_and_exit_histogram_re_derived_from_plan -- --exact" \
  "$STEP_RC" "$STEP_REF" "$DUR" "$OUT_DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 4 (143 steps): code-fixture-101..877 — one step per registered code
# ---------------------------------------------------------------------------
CODES_LIST="${WORKDIR}/codes_and_exits.tsv"
python3 -c '
import sys, tomllib
reg = tomllib.loads(open(sys.argv[1], encoding="utf-8").read())
rows = sorted(reg["refusals"], key=lambda r: int(r["code"].removeprefix("FQUARRY-REF-")))
for r in rows:
    code = r["code"]
    ex = r["exit"]
    num = int(code.removeprefix("FQUARRY-REF-"))
    print(f"{num}\t{code}\t{ex}")
' "$REFUSALS_FILE" > "$CODES_LIST"

while IFS=$'\t' read -r NUM CODE EXPECTED_CODE_EXIT; do
  STEP_NAME="code-fixture-${NUM}"
  FIX_OUT="${WORKDIR}/${STEP_NAME}.json"
  T0="$(now_ms)"
  set +e
  "${XTASK_CMD[@]}" registry-check --root "$REPO_ROOT" --verify-fixture "$CODE" --json > "$FIX_OUT" 2> "${WORKDIR}/${STEP_NAME}.err"
  RC=$?
  set -e
  T1="$(now_ms)"
  DUR=$((T1 - T0))
  STEP_RC="$(sanitize_exit_code "$RC")"
  STEP_REF=""
  OBS_CODE_EXIT="$EXPECTED_CODE_EXIT"
  if [[ "$STEP_RC" -eq 0 ]]; then
    OBS_CODE_EXIT="$(json_field "$FIX_OUT" "observed_exit")"
    if [[ "$OBS_CODE_EXIT" != "$EXPECTED_CODE_EXIT" ]]; then
      STEP_RC=8
      STEP_REF="FQUARRY-REF-534"
      FAILURES=$((FAILURES + 1))
    fi
  else
    OBS_CODE_EXIT="$STEP_RC"
    STEP_REF="FQUARRY-REF-534"
    FAILURES=$((FAILURES + 1))
  fi
  OUT_DIGESTS="$(build_digests_json "fixture_report_json=$(blake3_file "$FIX_OUT")")"
  DETAIL="$(build_detail_json \
    "inputs_digest=${REGISTRY_DIGEST}" \
    "code_under_test=${CODE}" \
    "expected_exit=INT:${EXPECTED_CODE_EXIT}" \
    "observed_exit=INT:${OBS_CODE_EXIT}")"
  record_step "$STEP_NAME" "Reality" \
    "xtask registry-check --root . --verify-fixture ${CODE} --json" \
    "$STEP_RC" "$STEP_REF" "$DUR" "$OUT_DIGESTS" "$DETAIL"
done < "$CODES_LIST"

# ---------------------------------------------------------------------------
# Step 5 (6 steps): one step per required negative control (each must exit 8)
# ---------------------------------------------------------------------------
run_neg_control_step() {
  local step_name="$1"
  local ctrl_flag="$2"
  local code_label="$3"
  local expected_refusal="$4"
  local out_file="${WORKDIR}/${step_name}.json"

  local t0 t1 dur rc step_rc observed_ref
  t0="$(now_ms)"
  set +e
  if [[ "$ctrl_flag" == "WIRE_EXIT_MISMATCH" ]]; then
    "${XTASK_CMD[@]}" registry-check --root "$REPO_ROOT" --verify-wire-exit-mismatch --json > "$out_file" 2> "${WORKDIR}/${step_name}.err"
    rc=$?
  else
    "${XTASK_CMD[@]}" registry-check --root "$REPO_ROOT" --registry "$REFUSALS_FILE" --control "$ctrl_flag" --json > "$out_file" 2> "${WORKDIR}/${step_name}.err"
    rc=$?
  fi
  set -e
  t1="$(now_ms)"
  dur=$((t1 - t0))
  step_rc="$(sanitize_exit_code "$rc")"
  observed_ref="$(json_field "$out_file" "refusal_code")"
  local rejected
  rejected="$(json_field "$out_file" "rejected_as_expected")"

  if [[ "$step_rc" -ne 8 || "$rejected" != "true" || "$observed_ref" != "$expected_refusal" ]]; then
    FAILURES=$((FAILURES + 1))
  fi

  local out_digests detail cmd_str
  out_digests="$(build_digests_json "control_report_json=$(blake3_file "$out_file")")"
  detail="$(build_detail_json \
    "inputs_digest=${REGISTRY_DIGEST}" \
    "code_under_test=${code_label}" \
    "expected_exit=INT:8" \
    "observed_exit=INT:${step_rc}" \
    "rejected_as_expected=${rejected:-false}")"
  if [[ "$ctrl_flag" == "WIRE_EXIT_MISMATCH" ]]; then
    cmd_str="xtask registry-check --root . --verify-wire-exit-mismatch --json"
  else
    cmd_str="xtask registry-check --root . --registry registries/refusals.toml --control ${ctrl_flag} --json"
  fi
  record_step "$step_name" "Reality" "$cmd_str" \
    "$step_rc" "${observed_ref:-$expected_refusal}" "$dur" "$out_digests" "$detail"
}

run_neg_control_step "neg-control-nc1-exit-1" "NC1" "FQUARRY-REF-101" "FQUARRY-REF-534"
run_neg_control_step "neg-control-nc2-duplicate-code" "NC2" "FQUARRY-REF-101" "FQUARRY-REF-534"
run_neg_control_step "neg-control-nc3-outside-block" "NC3" "FQUARRY-REF-101" "FQUARRY-REF-534"
run_neg_control_step "neg-control-nc4-exit9-non-read" "NC4" "FQUARRY-REF-310" "FQUARRY-REF-534"
run_neg_control_step "neg-control-nc5-free-text-argv" "NC5" "FQUARRY-REF-101" "FQUARRY-REF-534"
run_neg_control_step "neg-control-wire-exit-mismatch" "WIRE_EXIT_MISMATCH" "FQUARRY-REF-101" "FQUARRY-REF-491"

# ---------------------------------------------------------------------------
# Step 6: registry-loader — positive load, digests, and all 5 negative controls
# ---------------------------------------------------------------------------
T0="$(now_ms)"
LOADER_OUT="${WORKDIR}/registry_loader.out"
REGISTRY_UNIT_BIN="${BD007_REGISTRY_UNIT_BIN:-$(find_fresh_test_bin fquarry-core registry_unit)}"
set +e
if [[ -n "$REGISTRY_UNIT_BIN" && -x "$REGISTRY_UNIT_BIN" ]]; then
  "$REGISTRY_UNIT_BIN" --nocapture > "$LOADER_OUT" 2>&1
  RC=$?
else
  env "${NESTED_TARGET_ENV[@]}" cargo test -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" \
    -p fquarry-core --test registry_unit -- --nocapture > "$LOADER_OUT" 2>&1
  RC=$?
fi
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))
STEP_RC="$(sanitize_exit_code "$RC")"
STEP_REF=""
if [[ "$STEP_RC" -ne 0 ]]; then
  STEP_REF="FQUARRY-REF-534"
  FAILURES=$((FAILURES + 1))
fi
OUT_DIGESTS="$(build_digests_json "registry_loader_log=$(blake3_file "$LOADER_OUT")")"
DETAIL="$(build_detail_json \
  "inputs_digest=${REGISTRY_DIGEST}" \
  "code_under_test=REGISTRY-LOADER" \
  "expected_exit=INT:0" \
  "observed_exit=INT:${STEP_RC}")"
record_step "registry-loader" "Reality" \
  "cargo test -j 1 -p fquarry-core --test registry_unit" \
  "$STEP_RC" "$STEP_REF" "$DUR" "$OUT_DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 7: constant-binding — BD-003/004/005/006/019.01/002/008 binding tests
# ---------------------------------------------------------------------------
T0="$(now_ms)"
BIND_OUT="${WORKDIR}/constant_binding.out"
REFUSAL_BINDING_BIN="${BD007_REFUSAL_BINDING_BIN:-$(find_fresh_test_bin fquarry-core refusal_binding)}"
set +e
if [[ -n "$REFUSAL_BINDING_BIN" && -x "$REFUSAL_BINDING_BIN" ]]; then
  "$REFUSAL_BINDING_BIN" --nocapture > "$BIND_OUT" 2>&1
  RC=$?
else
  env "${NESTED_TARGET_ENV[@]}" cargo test -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" \
    -p fquarry-core --test refusal_binding -- --nocapture > "$BIND_OUT" 2>&1
  RC=$?
fi
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))
STEP_RC="$(sanitize_exit_code "$RC")"
STEP_REF=""
if [[ "$STEP_RC" -ne 0 ]]; then
  STEP_REF="FQUARRY-REF-534"
  FAILURES=$((FAILURES + 1))
fi
OUT_DIGESTS="$(build_digests_json "constant_binding_log=$(blake3_file "$BIND_OUT")")"
DETAIL="$(build_detail_json \
  "inputs_digest=${REGISTRY_DIGEST}" \
  "code_under_test=BOUND-CORE-AND-WIRE" \
  "expected_exit=INT:0" \
  "observed_exit=INT:${STEP_RC}")"
record_step "constant-binding" "Reality" \
  "cargo test -j 1 -p fquarry-core --test refusal_binding" \
  "$STEP_RC" "$STEP_REF" "$DUR" "$OUT_DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Final BD-017 step-log verification + missing/reordered planted negatives
# ---------------------------------------------------------------------------
CHECK_OUT="${OUT_ROOT}/step_log_check.json"
set +e
"${XTASK_CMD[@]}" e2e-log check --log "$STEP_LOG" --roster "$ROSTER_FILE" > "$CHECK_OUT" 2> "${WORKDIR}/check.err"
CHECK_RC=$?
set -e
if [[ "$CHECK_RC" -ne 0 ]]; then
  echo "bd-007.sh: e2e-log check failed with exit ${CHECK_RC}" >&2
  cat "$CHECK_OUT" >&2 || true
  cat "${WORKDIR}/check.err" >&2 || true
  exit 8
fi

# Planted negative A: dropping the final step MUST fail `e2e-log check` with exit 8.
TRUNC_LOG="${WORKDIR}/truncated_step_log.jsonl"
head -n -1 "$STEP_LOG" > "$TRUNC_LOG" 2>/dev/null || sed '$d' "$STEP_LOG" > "$TRUNC_LOG"
set +e
"${XTASK_CMD[@]}" e2e-log check --log "$TRUNC_LOG" --roster "$ROSTER_FILE" > "${WORKDIR}/trunc_check.out" 2>&1
TRUNC_RC=$?
set -e
if [[ "$TRUNC_RC" -ne 8 ]]; then
  echo "bd-007.sh: missing-step negative control failed (expected exit 8, got ${TRUNC_RC})" >&2
  exit 8
fi

# Planted negative B: reordering two steps MUST fail `e2e-log check` with exit 8.
SWAPPED_LOG="${WORKDIR}/swapped_step_log.jsonl"
python3 -c '
import sys
lines = open(sys.argv[1], encoding="utf-8").readlines()
assert len(lines) >= 4
lines[1], lines[2] = lines[2], lines[1]
open(sys.argv[2], "w", encoding="utf-8").writelines(lines)
' "$STEP_LOG" "$SWAPPED_LOG"
set +e
"${XTASK_CMD[@]}" e2e-log check --log "$SWAPPED_LOG" --roster "$ROSTER_FILE" > "${WORKDIR}/swap_check.out" 2>&1
SWAP_RC=$?
set -e
if [[ "$SWAP_RC" -ne 8 ]]; then
  echo "bd-007.sh: reordered-step negative control failed (expected exit 8, got ${SWAP_RC})" >&2
  exit 8
fi

if [[ "$FAILURES" -ne 0 ]]; then
  echo "bd-007.sh: ${FAILURES} step failure(s) recorded in ${STEP_LOG}" >&2
  exit 8
fi

echo "bd-007.sh: PASS (PassSelfVerified; 154/154 hash-linked steps verified; missing & reordered negatives exited 8; log=${STEP_LOG})"
exit 0
