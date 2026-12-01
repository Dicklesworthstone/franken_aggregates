#!/usr/bin/env bash
# BD-002 logged end-to-end verification script (WP-01, plan §34.4, §34.7, §34.8, §40.3, §47).
#
# Writes one hash-linked §40.3 JSONL record per preregistered step through the BD-017
# step-log library (`xtask e2e-log begin|step|check`). Any missing, duplicate, or reordered
# step fails `xtask e2e-log check` with exit 8.
#
# Preregistered steps (crates/xtask/tests/fixtures/bd002_roster.json):
#   1. gen             — regenerate generated verb table into staging
#   2. regen           — regenerate a second time; byte diff against gen is empty
#   3. env-varied      — regenerate under altered TZ/LANG/cwd; byte diff against gen is empty
#   4. check-clean     — `xtask gen-verbs --check` passes on committed crates/fquarry-cli/src/generated/verbs.rs
#   5. check-mutated   — hand-mutated generated copy fails `--check` with exit 8 / FQUARRY-REF-534
#   6. unknown-verb    — `fquarry no-such-noun no-such-verb --json` exits 2 / FQUARRY-REF-492 / robot-docs tour
#   7. above-milestone — `fquarry action simulate --json` exits 2 / FQUARRY-REF-492 / robot-docs tour
#   8. registered      — `fquarry triage --json` exits 0 with strict FMT-ENV-1 envelope
#   9. scope-roster    — live M0 roster passes; planted-extra (`site.cockpit`) and missing-ID fixtures fail (exit 8)
#
# Note: Producer e2e runs yield `PassSelfVerified` at most; BD-002 closes only after an
# independent `fquarry-verify` (BD-013) receipt is issued (ADJ-R1-3, Lesson L5).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

ROSTER_FILE="${BD002_ROSTER:-${REPO_ROOT}/crates/xtask/tests/fixtures/bd002_roster.json}"
RUN_ID="${BD002_RUN_ID:-bd-002-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD002_OUT_DIR:-${REPO_ROOT}/runs/bd-002/${RUN_ID}}"
STEP_LOG="${BD002_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"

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

if [[ -n "${XTASK_BIN:-}" ]]; then
  XTASK_CMD=("$(resolve_bin "$XTASK_BIN")")
else
  XTASK_CMD=(env RCH_CARGO_WRAPPER_BYPASS=1 cargo run --quiet --manifest-path "${REPO_ROOT}/Cargo.toml" -p xtask --)
fi

if [[ -n "${FQUARRY_BIN:-}" ]]; then
  FQUARRY_CMD=("$(resolve_bin "$FQUARRY_BIN")")
else
  FQUARRY_CMD=(env RCH_CARGO_WRAPPER_BYPASS=1 cargo run --quiet --manifest-path "${REPO_ROOT}/Cargo.toml" -p fquarry-cli --bin fquarry --)
fi

# Keep temporary staging strictly outside $REPO_ROOT to avoid dirtying source-tree hashing or rch syncs.
WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT")
    WORKDIR_BASE="/tmp"
    ;;
esac
mkdir -p "$WORKDIR_BASE"
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_002_XXXXXX")"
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
  python3 - "$target_file" <<'PY'
import struct, sys

IV = [
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
    0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
]
MSG_PERM = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
CHUNK_START = 1 << 0
CHUNK_END = 1 << 1
PARENT = 1 << 2
ROOT = 1 << 3

def rotr(x, n):
    return ((x >> n) | ((x << (32 - n)) & 0xFFFFFFFF)) & 0xFFFFFFFF

def g(s, a, b, c, d, mx, my):
    s[a] = (s[a] + s[b] + mx) & 0xFFFFFFFF
    s[d] = rotr(s[d] ^ s[a], 16)
    s[c] = (s[c] + s[d]) & 0xFFFFFFFF
    s[b] = rotr(s[b] ^ s[c], 12)
    s[a] = (s[a] + s[b] + my) & 0xFFFFFFFF
    s[d] = rotr(s[d] ^ s[a], 8)
    s[c] = (s[c] + s[d]) & 0xFFFFFFFF
    s[b] = rotr(s[b] ^ s[c], 7)

def compress(cv, block_words, counter, block_len, flags):
    s = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7],
        IV[0], IV[1], IV[2], IV[3],
        counter & 0xFFFFFFFF, (counter >> 32) & 0xFFFFFFFF, block_len, flags,
    ]
    m = list(block_words)
    for r in range(7):
        g(s, 0, 4, 8, 12, m[0], m[1])
        g(s, 1, 5, 9, 13, m[2], m[3])
        g(s, 2, 6, 10, 14, m[4], m[5])
        g(s, 3, 7, 11, 15, m[6], m[7])
        g(s, 0, 5, 10, 15, m[8], m[9])
        g(s, 1, 6, 11, 12, m[10], m[11])
        g(s, 2, 7, 8, 13, m[12], m[13])
        g(s, 3, 4, 9, 14, m[14], m[15])
        if r < 6:
            m = [m[i] for i in MSG_PERM]
    for i in range(8):
        s[i] ^= s[i + 8]
        s[i + 8] ^= cv[i]
    return s

def words(block):
    return list(struct.unpack("<16I", block + b"\x00" * (64 - len(block))))

def chunk_out(chunk, counter):
    cv = list(IV)
    if not chunk:
        return (cv, [0] * 16, counter, 0, CHUNK_START | CHUNK_END)
    offset = 0
    while offset < len(chunk):
        block = chunk[offset:offset + 64]
        is_first = offset == 0
        is_last = offset + 64 >= len(chunk)
        flags = (CHUNK_START if is_first else 0) | (CHUNK_END if is_last else 0)
        bw = words(block)
        if is_last:
            return (cv, bw, counter, len(block), flags)
        cv = compress(cv, bw, counter, len(block), flags)[:8]
        offset += 64

def parent_out(left_cv, right_cv):
    return (list(IV), list(left_cv) + list(right_cv), 0, 64, PARENT)

def out_cv(out):
    return compress(*out)[:8]

def blake3_hex(data):
    if len(data) <= 1024:
        out = chunk_out(data, 0)
        root_words = compress(out[0], out[1], out[2], out[3], out[4] | ROOT)[:8]
        return b"".join(struct.pack("<I", w) for w in root_words).hex()
    cv_stack = []
    chunk_idx = 0
    offset = 0
    while offset < len(data):
        chunk = data[offset:offset + 1024]
        offset += len(chunk)
        is_last = offset >= len(data)
        out = chunk_out(chunk, chunk_idx)
        if is_last:
            cur = out
            while cv_stack:
                cur = parent_out(cv_stack.pop(), out_cv(cur))
            root_words = compress(cur[0], cur[1], cur[2], cur[3], cur[4] | ROOT)[:8]
            return b"".join(struct.pack("<I", w) for w in root_words).hex()
        new_cv = out_cv(out)
        total = chunk_idx + 1
        while (total & 1) == 0:
            new_cv = out_cv(parent_out(cv_stack.pop(), new_cv))
            total >>= 1
        cv_stack.append(new_cv)
        chunk_idx += 1

with open(sys.argv[1], "rb") as f:
    print(blake3_hex(f.read()))
PY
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

json_field() {
  local file="$1"
  local field="$2"
  python3 - "$file" "$field" <<'PY'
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
PY
}

build_detail_json() {
  python3 - "$@" <<'PY'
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
PY
}

build_digests_json() {
  python3 - "$@" <<'PY'
import json, sys
out = {}
for item in sys.argv[1:]:
    k, v = item.split("=", 1)
    if v:
        out[k] = v
print(json.dumps(out, separators=(",", ":"), sort_keys=True))
PY
}

FAILURES=0

# Initialize BD-017 hash-linked step log.
"${XTASK_CMD[@]}" e2e-log begin --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" > "${WORKDIR}/begin.out"

VERBS_FILE="${REPO_ROOT}/registries/verbs.toml"
SCOPE_FILE="${REPO_ROOT}/registries/scope.toml"
COMMITTED_GEN="${REPO_ROOT}/crates/fquarry-cli/src/generated/verbs.rs"

ZERO_DIGEST="0000000000000000000000000000000000000000000000000000000000000000"
INDEP_REG_DIGEST="$(blake3_file "$VERBS_FILE")"
INDEP_SCOPE_DIGEST="$(blake3_file "$SCOPE_FILE")"
INDEP_COMMITTED_GEN_DIGEST="$(blake3_file "$COMMITTED_GEN")"
REG_DIGEST="$INDEP_REG_DIGEST"
GEN_DIGEST="$INDEP_COMMITTED_GEN_DIGEST"
EFF_HASH="$ZERO_DIGEST"

# ---------------------------------------------------------------------------
# Step 1: gen — regenerate generated verb table into staging
# ---------------------------------------------------------------------------
T0="$(now_ms)"
GEN1_OUT="${WORKDIR}/gen1/verbs.rs"
GEN1_JSON="${WORKDIR}/gen1.json"
GEN1_ERR="${WORKDIR}/gen1.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --verbs "$VERBS_FILE" --scope "$SCOPE_FILE" --out "$GEN1_OUT" > "$GEN1_JSON" 2> "$GEN1_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ -f "$GEN1_OUT" ]]; then
  GEN1_FILE_DIGEST="$(blake3_file "$GEN1_OUT")"
else
  GEN1_FILE_DIGEST="$ZERO_DIGEST"
fi
GEN1_REP_REG=""
GEN1_REP_SCOPE=""
GEN1_REP_GEN=""
GEN1_REP_EFF=""
if [[ -s "$GEN1_JSON" ]]; then
  GEN1_REP_REG="$(json_field "$GEN1_JSON" registry_digest)"
  GEN1_REP_SCOPE="$(json_field "$GEN1_JSON" scope_digest)"
  GEN1_REP_GEN="$(json_field "$GEN1_JSON" generated_table_digest)"
  GEN1_REP_EFF="$(json_field "$GEN1_JSON" effective_version_hash)"
fi
if [[ "$GEN1_REP_EFF" =~ ^[0-9a-f]{64}$ ]]; then
  EFF_HASH="$GEN1_REP_EFF"
fi

if [[ "$RC" -eq 0 && -f "$GEN1_OUT" \
      && "$GEN1_REP_REG" == "$INDEP_REG_DIGEST" \
      && "$GEN1_REP_SCOPE" == "$INDEP_SCOPE_DIGEST" \
      && "$GEN1_REP_GEN" == "$GEN1_FILE_DIGEST" \
      && "$GEN1_FILE_DIGEST" == "$INDEP_COMMITTED_GEN_DIGEST" \
      && "$GEN1_REP_EFF" =~ ^[0-9a-f]{64}$ ]]; then
  GEN_DIGEST="$GEN1_FILE_DIGEST"
  REF_CODE=""
  MATCHED="true"
else
  FAILURES=$((FAILURES + 1))
  RC=8
  REF_CODE="FQUARRY-REF-534"
  MATCHED="false"
fi
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN1_FILE_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "matched_expected=${MATCHED}" \
  "observed_raw_exit=INT:${RC}")"
DIGESTS="$(build_digests_json "generated_verbs=${GEN1_FILE_DIGEST}")"
record_step "gen" "Reality" "xtask gen-verbs --verbs registries/verbs.toml --scope registries/scope.toml --out <stage1>" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 2: regen — regenerate again; byte diff against gen is empty
# ---------------------------------------------------------------------------
T0="$(now_ms)"
GEN2_OUT="${WORKDIR}/gen2/verbs.rs"
GEN2_JSON="${WORKDIR}/gen2.json"
GEN2_ERR="${WORKDIR}/gen2.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --verbs "$VERBS_FILE" --scope "$SCOPE_FILE" --out "$GEN2_OUT" > "$GEN2_JSON" 2> "$GEN2_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ -f "$GEN2_OUT" ]]; then
  GEN2_FILE_DIGEST="$(blake3_file "$GEN2_OUT")"
else
  GEN2_FILE_DIGEST="$ZERO_DIGEST"
fi
GEN2_REP_REG=""
GEN2_REP_GEN=""
GEN2_REP_EFF=""
if [[ -s "$GEN2_JSON" ]]; then
  GEN2_REP_REG="$(json_field "$GEN2_JSON" registry_digest)"
  GEN2_REP_GEN="$(json_field "$GEN2_JSON" generated_table_digest)"
  GEN2_REP_EFF="$(json_field "$GEN2_JSON" effective_version_hash)"
fi

DIFF_EMPTY="false"
if [[ "$RC" -eq 0 && -f "$GEN1_OUT" && -f "$GEN2_OUT" ]] \
   && cmp -s "$GEN1_OUT" "$GEN2_OUT" \
   && [[ "$GEN2_FILE_DIGEST" == "$GEN1_FILE_DIGEST" \
         && "$GEN2_REP_REG" == "$INDEP_REG_DIGEST" \
         && "$GEN2_REP_GEN" == "$GEN2_FILE_DIGEST" \
         && "$GEN2_REP_EFF" == "$EFF_HASH" ]]; then
  DIFF_EMPTY="true"
  REF_CODE=""
  MATCHED="true"
else
  FAILURES=$((FAILURES + 1))
  RC=8
  REF_CODE="FQUARRY-REF-534"
  MATCHED="false"
fi
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN2_FILE_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "byte_diff_empty=${DIFF_EMPTY}" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "generated_verbs=${GEN2_FILE_DIGEST}")"
record_step "regen" "Reality" "xtask gen-verbs --verbs registries/verbs.toml --scope registries/scope.toml --out <stage2>" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 3: env-varied — regenerate under altered TZ/LANG/cwd; byte diff empty
# ---------------------------------------------------------------------------
T0="$(now_ms)"
ALT_CWD="${WORKDIR}/alt_cwd"
mkdir -p "$ALT_CWD"
GEN3_OUT="${WORKDIR}/gen3/verbs.rs"
GEN3_JSON="${WORKDIR}/gen3.json"
GEN3_ERR="${WORKDIR}/gen3.stderr"
set +e
(
  cd "$ALT_CWD" || exit 5
  env TZ="Asia/Tokyo" LANG="C" LC_ALL="C" FQUARRY_ENV_VARIED="bd002_step3" \
    "${XTASK_CMD[@]}" gen-verbs --verbs "$VERBS_FILE" --scope "$SCOPE_FILE" --out "$GEN3_OUT"
) > "$GEN3_JSON" 2> "$GEN3_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ -f "$GEN3_OUT" ]]; then
  GEN3_FILE_DIGEST="$(blake3_file "$GEN3_OUT")"
else
  GEN3_FILE_DIGEST="$ZERO_DIGEST"
fi
GEN3_REP_REG=""
GEN3_REP_GEN=""
GEN3_REP_EFF=""
if [[ -s "$GEN3_JSON" ]]; then
  GEN3_REP_REG="$(json_field "$GEN3_JSON" registry_digest)"
  GEN3_REP_GEN="$(json_field "$GEN3_JSON" generated_table_digest)"
  GEN3_REP_EFF="$(json_field "$GEN3_JSON" effective_version_hash)"
fi

DIFF_EMPTY="false"
if [[ "$RC" -eq 0 && -f "$GEN1_OUT" && -f "$GEN3_OUT" ]] \
   && cmp -s "$GEN1_OUT" "$GEN3_OUT" \
   && [[ "$GEN3_FILE_DIGEST" == "$GEN1_FILE_DIGEST" \
         && "$GEN3_REP_REG" == "$INDEP_REG_DIGEST" \
         && "$GEN3_REP_GEN" == "$GEN3_FILE_DIGEST" \
         && "$GEN3_REP_EFF" == "$EFF_HASH" ]]; then
  DIFF_EMPTY="true"
  REF_CODE=""
  MATCHED="true"
else
  FAILURES=$((FAILURES + 1))
  RC=8
  REF_CODE="FQUARRY-REF-534"
  MATCHED="false"
fi
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN3_FILE_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "tz=Asia/Tokyo" \
  "lang=C" \
  "byte_diff_empty=${DIFF_EMPTY}" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "generated_verbs=${GEN3_FILE_DIGEST}")"
record_step "env-varied" "Reality" "env TZ=Asia/Tokyo LANG=C LC_ALL=C xtask gen-verbs --out <stage3>" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 4: check-clean — `--check` passes on committed generated verbs.rs
# ---------------------------------------------------------------------------
T0="$(now_ms)"
CHK_CLEAN_JSON="${WORKDIR}/check_clean.json"
CHK_CLEAN_ERR="${WORKDIR}/check_clean.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --check --root "$REPO_ROOT" > "$CHK_CLEAN_JSON" 2> "$CHK_CLEAN_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ "$RC" -eq 0 ]]; then
  REF_CODE=""
  MATCHED="true"
else
  FAILURES=$((FAILURES + 1))
  REF_CODE="FQUARRY-REF-534"
  MATCHED="false"
fi
CHK_CLEAN_DIGEST="$(blake3_file "$CHK_CLEAN_JSON")"
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "check_report=${CHK_CLEAN_DIGEST}")"
record_step "check-clean" "Reality" "xtask gen-verbs --check --root ." \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 5: check-mutated — hand-mutated copy fails `--check` (exit 8 / FQUARRY-REF-534)
# ---------------------------------------------------------------------------
T0="$(now_ms)"
MUT_OUT="${WORKDIR}/mutated/verbs.rs"
mkdir -p "$(dirname "$MUT_OUT")"
cp "$COMMITTED_GEN" "$MUT_OUT"
printf '\n// hand-mutated-for-bd002-negative-control\n' >> "$MUT_OUT"
CHK_MUT_JSON="${WORKDIR}/check_mutated.json"
CHK_MUT_ERR="${WORKDIR}/check_mutated.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --check --verbs "$VERBS_FILE" --scope "$SCOPE_FILE" --out "$MUT_OUT" > "$CHK_MUT_JSON" 2> "$CHK_MUT_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

OBS_REF=""
if [[ -s "$CHK_MUT_JSON" ]]; then
  OBS_REF="$(json_field "$CHK_MUT_JSON" refusal_code)"
fi
if [[ "$RC" -eq 8 && "$OBS_REF" == "FQUARRY-REF-534" ]]; then
  MATCHED="true"
  REF_CODE="FQUARRY-REF-534"
else
  FAILURES=$((FAILURES + 1))
  MATCHED="false"
  REF_CODE="FQUARRY-REF-534"
fi
CHK_MUT_DIGEST="$(blake3_file "$CHK_MUT_JSON")"
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "expected_exit_code=INT:8" \
  "observed_exit_code=INT:${RC}" \
  "observed_refusal_code=${OBS_REF}" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "check_report=${CHK_MUT_DIGEST}")"
record_step "check-mutated" "Reality" "xtask gen-verbs --check --out <mutated>" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

validate_cli_envelope() {
  local out_file="$1"
  local expected_exit="$2"
  local expected_ref="$3"
  local expected_next="$4"
  local expected_verb="$5"
  python3 - "$out_file" "$expected_exit" "$expected_ref" "$expected_next" "$expected_verb" <<'PY'
import json, sys

path, exp_exit_s, exp_ref, exp_next, exp_verb = sys.argv[1:]
exp_exit = int(exp_exit_s)
raw = open(path, "r", encoding="utf-8").read()
lines = [l for l in raw.splitlines() if l.strip()]
if len(lines) != 1:
    sys.exit(f"expected exactly 1 JSON envelope line on stdout, got {len(lines)}")
env = json.loads(lines[0])
if env.get("schema") != "fquarry.envelope.v1":
    sys.exit(f"unexpected schema: {env.get('schema')}")
if env.get("exit") != exp_exit:
    sys.exit(f"expected envelope.exit={exp_exit}, got {env.get('exit')}")
flags = env.get("flags")
if not isinstance(flags, dict) or len(flags) != 6 or any(v is not False for v in flags.values()):
    sys.exit(f"flags must carry exactly 6 false-only entries, got {flags}")
if exp_ref:
    ref = env.get("refusal") or {}
    if ref.get("code") != exp_ref:
        sys.exit(f"expected refusal.code={exp_ref}, got {ref.get('code')}")
else:
    if env.get("refusal") is not None:
        sys.exit(f"expected null refusal on exit 0, got {env.get('refusal')}")
if exp_next:
    actions = env.get("next_actions") or []
    first = " ".join(actions[0].get("argv", [])) if actions else ""
    if first != exp_next:
        sys.exit(f"expected next_actions[0]={exp_next!r}, got {first!r}")
if exp_verb and env.get("verb") != exp_verb:
    sys.exit(f"expected verb={exp_verb!r}, got {env.get('verb')!r}")
PY
}

# ---------------------------------------------------------------------------
# Step 6: unknown-verb — `fquarry no-such-noun no-such-verb --json` -> exit 2, FQUARRY-REF-492
# ---------------------------------------------------------------------------
T0="$(now_ms)"
UNK_OUT="${WORKDIR}/unknown_verb.json"
UNK_ERR="${WORKDIR}/unknown_verb.stderr"
set +e
"${FQUARRY_CMD[@]}" no-such-noun no-such-verb --json > "$UNK_OUT" 2> "$UNK_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ "$RC" -eq 2 ]] && [[ -s "$UNK_ERR" ]] && validate_cli_envelope "$UNK_OUT" 2 "FQUARRY-REF-492" "fquarry robot-docs tour" ""; then
  MATCHED="true"
  REF_CODE="FQUARRY-REF-492"
else
  FAILURES=$((FAILURES + 1))
  MATCHED="false"
  REF_CODE="FQUARRY-REF-492"
fi
UNK_DIGEST="$(blake3_file "$UNK_OUT")"
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "expected_exit_code=INT:2" \
  "observed_exit_code=INT:${RC}" \
  "expected_next_action=fquarry robot-docs tour" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "envelope=${UNK_DIGEST}")"
record_step "unknown-verb" "Reality" "fquarry no-such-noun no-such-verb --json" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 7: above-milestone — `fquarry action simulate --json` -> exit 2, FQUARRY-REF-492
# ---------------------------------------------------------------------------
T0="$(now_ms)"
SIM_OUT="${WORKDIR}/above_milestone.json"
SIM_ERR="${WORKDIR}/above_milestone.stderr"
set +e
"${FQUARRY_CMD[@]}" action simulate --json > "$SIM_OUT" 2> "$SIM_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ "$RC" -eq 2 ]] && [[ -s "$SIM_ERR" ]] && validate_cli_envelope "$SIM_OUT" 2 "FQUARRY-REF-492" "fquarry robot-docs tour" ""; then
  MATCHED="true"
  REF_CODE="FQUARRY-REF-492"
else
  FAILURES=$((FAILURES + 1))
  MATCHED="false"
  REF_CODE="FQUARRY-REF-492"
fi
SIM_DIGEST="$(blake3_file "$SIM_OUT")"
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "expected_exit_code=INT:2" \
  "observed_exit_code=INT:${RC}" \
  "expected_next_action=fquarry robot-docs tour" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "envelope=${SIM_DIGEST}")"
record_step "above-milestone" "Reality" "fquarry action simulate --json" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 8: registered — `fquarry triage --json` -> exit 0, valid FMT-ENV-1
# ---------------------------------------------------------------------------
T0="$(now_ms)"
REG_OUT="${WORKDIR}/registered.json"
REG_ERR="${WORKDIR}/registered.stderr"
set +e
"${FQUARRY_CMD[@]}" triage --json > "$REG_OUT" 2> "$REG_ERR"
RC=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

if [[ "$RC" -eq 0 ]] && [[ ! -s "$REG_ERR" ]] && validate_cli_envelope "$REG_OUT" 0 "" "" "triage"; then
  MATCHED="true"
  REF_CODE=""
else
  FAILURES=$((FAILURES + 1))
  MATCHED="false"
  REF_CODE="FQUARRY-REF-534"
fi
REG_ENV_DIGEST="$(blake3_file "$REG_OUT")"
LOG_RC="$(sanitize_exit_code "$RC")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "resolved_verb=triage" \
  "observed_exit_code=INT:${RC}" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json "envelope=${REG_ENV_DIGEST}")"
record_step "registered" "Reality" "fquarry triage --json" \
  "$LOG_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Step 9: scope-roster — live M0 roster passes; planted-extra and missing-ID fail
# ---------------------------------------------------------------------------
T0="$(now_ms)"
ROSTER_LIVE_JSON="${WORKDIR}/roster_live.json"
ROSTER_LIVE_ERR="${WORKDIR}/roster_live.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --check-roster --root "$REPO_ROOT" > "$ROSTER_LIVE_JSON" 2> "$ROSTER_LIVE_ERR"
RC_LIVE=$?
set -e

PLANTED_SCOPE="${WORKDIR}/scope_planted_extra.toml"
MISSING_SCOPE="${WORKDIR}/scope_missing_id.toml"
python3 - "$SCOPE_FILE" "$PLANTED_SCOPE" "$MISSING_SCOPE" <<'PY'
import sys
src = open(sys.argv[1], "r", encoding="utf-8").read()
# Plant M1 `site.cockpit` into M0 verbs list.
planted = src.replace('"mirror.fetch",', '"mirror.fetch",\n    "site.cockpit",', 1)
if planted == src:
    sys.exit("failed constructing planted-extra scope fixture")
open(sys.argv[2], "w", encoding="utf-8").write(planted)
# Remove `forecast.lanes` from M0 verbs list.
missing = src.replace('    "forecast.lanes",\n', '', 1)
if missing == src:
    sys.exit("failed constructing missing-ID scope fixture")
open(sys.argv[3], "w", encoding="utf-8").write(missing)
PY

ROSTER_EXTRA_JSON="${WORKDIR}/roster_extra.json"
ROSTER_EXTRA_ERR="${WORKDIR}/roster_extra.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --check-roster --verbs "$VERBS_FILE" --scope "$PLANTED_SCOPE" > "$ROSTER_EXTRA_JSON" 2> "$ROSTER_EXTRA_ERR"
RC_EXTRA=$?
set -e

ROSTER_MISS_JSON="${WORKDIR}/roster_missing.json"
ROSTER_MISS_ERR="${WORKDIR}/roster_missing.stderr"
set +e
"${XTASK_CMD[@]}" gen-verbs --check-roster --verbs "$VERBS_FILE" --scope "$MISSING_SCOPE" > "$ROSTER_MISS_JSON" 2> "$ROSTER_MISS_ERR"
RC_MISS=$?
set -e
T1="$(now_ms)"
DUR=$((T1 - T0))

ROSTER_VERIFIED="false"
if [[ "$RC_LIVE" -eq 0 && "$RC_EXTRA" -eq 8 && "$RC_MISS" -eq 8 ]] \
   && python3 - "$ROSTER_LIVE_JSON" "$ROSTER_EXTRA_JSON" "$ROSTER_MISS_JSON" <<'PY'
import json, sys

live = json.load(open(sys.argv[1], "r", encoding="utf-8"))
extra = json.load(open(sys.argv[2], "r", encoding="utf-8"))
miss = json.load(open(sys.argv[3], "r", encoding="utf-8"))

lrc = live.get("roster_check") or {}
assert live.get("exit_code") == 0, f"live exit_code: {live}"
assert lrc.get("passed") is True, f"live roster not passed: {lrc}"
assert lrc.get("expected_count") == 39 and lrc.get("actual_count") == 39, f"live count: {lrc}"
assert lrc.get("missing_ids") == [] and lrc.get("extra_ids") == [] and lrc.get("duplicate_ids") == [], f"live diffs: {lrc}"

erc = extra.get("roster_check") or {}
assert extra.get("exit_code") == 8, f"extra exit_code: {extra}"
assert extra.get("refusal_code") == "FQUARRY-REF-534", f"extra refusal: {extra}"
assert erc.get("passed") is False, f"extra roster should fail: {erc}"
assert erc.get("extra_ids") == ["site.cockpit"], f"expected extra_ids=['site.cockpit'], got {erc}"
assert erc.get("missing_ids") == [], f"unexpected missing_ids on extra fixture: {erc}"

mrc = miss.get("roster_check") or {}
assert miss.get("exit_code") == 8, f"miss exit_code: {miss}"
assert miss.get("refusal_code") == "FQUARRY-REF-534", f"miss refusal: {miss}"
assert mrc.get("passed") is False, f"miss roster should fail: {mrc}"
assert mrc.get("missing_ids") == ["forecast.lanes"], f"expected missing_ids=['forecast.lanes'], got {mrc}"
assert mrc.get("extra_ids") == [], f"unexpected extra_ids on miss fixture: {mrc}"
PY
then
  ROSTER_VERIFIED="true"
  MATCHED="true"
  STEP9_RC=0
  REF_CODE=""
else
  FAILURES=$((FAILURES + 1))
  MATCHED="false"
  STEP9_RC=8
  REF_CODE="FQUARRY-REF-534"
fi
ROSTER_LIVE_DIGEST="$(blake3_file "$ROSTER_LIVE_JSON")"
ROSTER_EXTRA_DIGEST="$(blake3_file "$ROSTER_EXTRA_JSON")"
ROSTER_MISS_DIGEST="$(blake3_file "$ROSTER_MISS_JSON")"
DETAIL="$(build_detail_json \
  "registry_digest=${REG_DIGEST}" \
  "generated_table_digest=${GEN_DIGEST}" \
  "effective_version_hash=${EFF_HASH}" \
  "live_roster_exit=INT:${RC_LIVE}" \
  "planted_extra_exit=INT:${RC_EXTRA}" \
  "missing_id_exit=INT:${RC_MISS}" \
  "roster_fields_verified=${ROSTER_VERIFIED}" \
  "matched_expected=${MATCHED}")"
DIGESTS="$(build_digests_json \
  "live_roster=${ROSTER_LIVE_DIGEST}" \
  "planted_extra=${ROSTER_EXTRA_DIGEST}" \
  "missing_id=${ROSTER_MISS_DIGEST}")"
record_step "scope-roster" "Reality" "xtask gen-verbs --check-roster (live + planted site.cockpit + missing forecast.lanes)" \
  "$STEP9_RC" "$REF_CODE" "$DUR" "$DIGESTS" "$DETAIL"

# ---------------------------------------------------------------------------
# Final BD-017 offline step-log check (enforces exact 9-step order, hash chain, detail fields)
# ---------------------------------------------------------------------------
CHECK_OUT="${WORKDIR}/steplog_check.json"
CHECK_ERR="${WORKDIR}/steplog_check.stderr"
set +e
"${XTASK_CMD[@]}" e2e-log check "$STEP_LOG" --roster "$ROSTER_FILE" > "$CHECK_OUT" 2> "$CHECK_ERR"
CHECK_RC=$?
set -e

cat "$CHECK_OUT"
if [[ -s "$CHECK_ERR" ]]; then
  cat "$CHECK_ERR" >&2
fi

if [[ "$CHECK_RC" -ne 0 || "$FAILURES" -ne 0 ]]; then
  echo "bd-002 e2e FAILED (step_failures=${FAILURES}, steplog_check_exit=${CHECK_RC}, log=${STEP_LOG})" >&2
  exit 8
fi

echo "bd-002 e2e PassSelfVerified (9/9 steps verified by xtask e2e-log check; log=${STEP_LOG})"
exit 0
