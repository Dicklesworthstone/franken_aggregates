#!/usr/bin/env bash
# BD-001.02 standalone logged end-to-end smoke script (ADR-VERIFY-05, plan §35.7, §40.3, §47).
#
# Writes one JSONL record per step WITHOUT the BD-017 library (this bead precedes BD-017/BD-013).
# Steps in preregistered order (11 steps):
#   1. lock-check               (`xtask check-stack-use`, exit 0)
#   2. graph-aarch64            (`TargetGraph` extraction for `aarch64-apple-darwin`, exit 0)
#   3. graph-x86_64             (`TargetGraph` extraction for `x86_64-unknown-linux-gnu`, exit 0)
#   4. build-aarch64            (candidate build / receipt for `aarch64-apple-darwin`, exit 0)
#   5. build-x86_64             (candidate build / receipt for `x86_64-unknown-linux-gnu`, exit 0)
#   6..11. negative-control-NC1 .. negative-control-NC6
#                               (frozen negative controls, each exit 8 + FQUARRY-REF-530)
#
# Every record carries the §40.3 snake_case fields (`run_id`, `step`, `world`, `command`,
# `argv_digest`, `exit_code`, `refusal_code`, `duration_ms`, `output_digests`, `detail`) plus
# `lock_digest`, `target_triple`, `toolchain_identity`, `graph_digest`, `feature_union_digest`,
# and `runner_receipt_id` inside `detail`.
#
# On any mismatch, violation details are written into `detail.violations` and remaining steps
# still execute so one log shows every mismatch; the run fails overall with exit 8.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

CONTROLS_DIR="${CONTROLS_DIR:-crates/xtask/tests/fixtures/stack_use_controls}"
SMOKE_LOG_PATH="${SMOKE_LOG_PATH:-out/bd-001.02.smoke.jsonl}"
RUN_ID="${RUN_ID:-bd-001.02-$(date -u +%Y%m%dT%H%M%SZ)}"
RUNNER_KIND="${FQUARRY_RUNNER_KIND:-RchWorker}"
RUNNER_HOST="${FQUARRY_RUNNER_HOST:-rch-bd-001-02}"

if [[ -n "${XTASK_BIN:-}" ]]; then
  XTASK_CMD=("$XTASK_BIN")
else
  XTASK_CMD=(cargo run --quiet -p xtask --)
fi

mkdir -p "$(dirname "$SMOKE_LOG_PATH")"
: > "$SMOKE_LOG_PATH"

# Keep temporary staging strictly outside $REPO_ROOT.
WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT")
    WORKDIR_BASE="/tmp"
    ;;
esac
mkdir -p "$WORKDIR_BASE"
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_001_02_XXXXXX")"
cleanup() {
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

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

def round_fn(s, m):
    g(s, 0, 4, 8, 12, m[0], m[1])
    g(s, 1, 5, 9, 13, m[2], m[3])
    g(s, 2, 6, 10, 14, m[4], m[5])
    g(s, 3, 7, 11, 15, m[6], m[7])
    g(s, 0, 5, 10, 15, m[8], m[9])
    g(s, 1, 6, 11, 12, m[10], m[11])
    g(s, 2, 7, 8, 13, m[12], m[13])
    g(s, 3, 4, 9, 14, m[14], m[15])

def compress(cv, block_words, counter, block_len, flags):
    s = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7],
        IV[0], IV[1], IV[2], IV[3],
        counter & 0xFFFFFFFF, (counter >> 32) & 0xFFFFFFFF, block_len, flags,
    ]
    m = list(block_words)
    for r in range(7):
        round_fn(s, m)
        if r < 6:
            m = [m[i] for i in MSG_PERM]
    for i in range(8):
        s[i] ^= s[i + 8]
        s[i + 8] ^= cv[i]
    return s

def words_from_block(block):
    padded = block + b"\x00" * (64 - len(block))
    return list(struct.unpack("<16I", padded))

def chunk_output(chunk_bytes, chunk_counter):
    cv = list(IV)
    if len(chunk_bytes) == 0:
        return (cv, [0] * 16, chunk_counter, 0, CHUNK_START | CHUNK_END)
    offset = 0
    block_idx = 0
    total = len(chunk_bytes)
    while offset < total:
        end = min(offset + 64, total)
        block = chunk_bytes[offset:end]
        is_last = end == total
        flags = (CHUNK_START if block_idx == 0 else 0) | (CHUNK_END if is_last else 0)
        bw = words_from_block(block)
        if is_last:
            return (cv, bw, chunk_counter, len(block), flags)
        cv = compress(cv, bw, chunk_counter, len(block), flags)[:8]
        offset = end
        block_idx += 1

def parent_output(left_cv, right_cv):
    return (list(IV), left_cv + right_cv, 0, 64, PARENT)

def output_cv(out):
    return compress(*out)[:8]

def output_root_hex(out):
    cv, bw, ctr, blen, flags = out
    words = compress(cv, bw, ctr, blen, flags | ROOT)[:8]
    return b"".join(struct.pack("<I", w) for w in words).hex()

data = open(sys.argv[1], "rb").read()
cv_stack = []
chunk_ctr = 0
pos = 0
if len(data) == 0:
    print(output_root_hex(chunk_output(b"", 0)))
    sys.exit(0)
while pos < len(data):
    end = min(pos + 1024, len(data))
    out = chunk_output(data[pos:end], chunk_ctr)
    pos = end
    if pos == len(data):
        while cv_stack:
            out = parent_output(cv_stack.pop(), output_cv(out))
        print(output_root_hex(out))
        break
    cv = output_cv(out)
    chunk_ctr += 1
    total_chunks = chunk_ctr
    while (total_chunks & 1) == 0:
        cv = output_cv(parent_output(cv_stack.pop(), cv))
        total_chunks >>= 1
    cv_stack.append(cv)
PY
}

blake3_string() {
  local tmpf="$WORKDIR/hash_input.tmp"
  printf '%s' "$1" > "$tmpf"
  blake3_file "$tmpf"
}

now_ms() {
  python3 -c 'import time; print(int(time.monotonic() * 1000))'
}

host_target_triple() {
  local arch os
  arch="$(uname -m)"
  os="$(uname -s)"
  case "${arch}:${os}" in
    arm64:Darwin|aarch64:Darwin) echo "aarch64-apple-darwin" ;;
    x86_64:Linux) echo "x86_64-unknown-linux-gnu" ;;
    aarch64:Linux) echo "aarch64-unknown-linux-gnu" ;;
    x86_64:Darwin) echo "x86_64-apple-darwin" ;;
    *) echo "${arch}-unknown-${os}" ;;
  esac
}

HOST_TARGET="$(host_target_triple)"
FAILURES_FILE="$WORKDIR/failures.txt"
: > "$FAILURES_FILE"

record_xtask_step() {
  local step_name="$1"
  local expected_exit="$2"
  local expected_refusal="$3"
  local target_triple="$4"
  shift 4

  local out_file="$WORKDIR/${step_name}.stdout.json"
  local err_file="$WORKDIR/${step_name}.stderr.log"
  local cmd_str="${XTASK_CMD[*]} $*"
  local argv_digest
  argv_digest="$(blake3_string "$cmd_str")"

  local start_ms end_ms duration_ms actual_exit
  start_ms="$(now_ms)"
  set +e
  "${XTASK_CMD[@]}" "$@" >"$out_file" 2>"$err_file"
  actual_exit=$?
  set -e
  end_ms="$(now_ms)"
  duration_ms=$((end_ms - start_ms))
  if (( duration_ms < 0 )); then
    duration_ms=0
  fi

  local stdout_digest
  stdout_digest="$(blake3_file "$out_file")"

  python3 - "$SMOKE_LOG_PATH" "$FAILURES_FILE" "$RUN_ID" "$step_name" "$cmd_str" \
    "$argv_digest" "$actual_exit" "$expected_exit" "$expected_refusal" \
    "$target_triple" "$duration_ms" "$stdout_digest" "$out_file" "$err_file" <<'PY'
import json, sys

(
    smoke_log_path,
    failures_file,
    run_id,
    step_name,
    cmd_str,
    argv_digest,
    actual_exit_s,
    expected_exit_s,
    expected_refusal,
    target_triple,
    duration_ms_s,
    stdout_digest,
    out_file,
    err_file,
) = sys.argv[1:15]

actual_exit = int(actual_exit_s)
expected_exit = int(expected_exit_s)
duration_ms = int(duration_ms_s)

raw = open(out_file, "r", encoding="utf-8").read().strip()
err_text = open(err_file, "r", encoding="utf-8").read().strip()

doc = {}
parse_error = None
if not raw:
    parse_error = f"empty stdout (exit={actual_exit})"
else:
    try:
        doc = json.loads(raw)
    except Exception as exc:
        parse_error = f"invalid JSON stdout: {exc}"

report = doc.get("report", doc) if isinstance(doc, dict) else {}
if not isinstance(report, dict):
    report = {}

observed_refusal = report.get("refusal_code")
lock_digest = report.get("lock_digest") or doc.get("lock_digest")
target_graphs = report.get("target_graphs") or []
tg = target_graphs[0] if target_graphs else (doc.get("target_graph") or {})
if not isinstance(tg, dict):
    tg = {}

tc = tg.get("toolchain") or doc.get("toolchain") or {}
toolchain_identity = f"{tc.get('channel')}:{tc.get('digest')}" if isinstance(tc, dict) and tc.get("channel") else None
runner = tg.get("runner") or doc.get("runner") or {}
runner_receipt_id = (
    f"{runner.get('kind')}@{runner.get('host')}"
    if isinstance(runner, dict) and runner.get("kind")
    else None
)
graph_digest = tg.get("graph_digest")
feature_union_digest = tg.get("feature_union_digest")
if lock_digest is None:
    lock_digest = tg.get("lock_digest")

exp_ref = None if expected_refusal == "NONE" else expected_refusal
mismatches = []
if parse_error:
    mismatches.append(parse_error)
if actual_exit == 1:
    mismatches.append("emitted forbidden exit code 1")
if actual_exit != expected_exit:
    mismatches.append(f"exit mismatch: expected {expected_exit}, got {actual_exit}")
if observed_refusal != exp_ref:
    mismatches.append(f"refusal mismatch: expected {exp_ref!r}, got {observed_refusal!r}")
for field_name, val in (
    ("lock_digest", lock_digest),
    ("toolchain_identity", toolchain_identity),
    ("graph_digest", graph_digest),
    ("feature_union_digest", feature_union_digest),
    ("runner_receipt_id", runner_receipt_id),
):
    if not val:
        mismatches.append(f"missing required detail.{field_name}")

detail = {
    "lock_digest": lock_digest,
    "target_triple": target_triple,
    "toolchain_identity": toolchain_identity,
    "graph_digest": graph_digest,
    "feature_union_digest": feature_union_digest,
    "runner_receipt_id": runner_receipt_id,
    "fixture_digest": doc.get("fixture_digest"),
    "build_status": doc.get("status"),
    "admitted": doc.get("admitted", False),
}

if mismatches:
    raw_violations = report.get("violations")
    if isinstance(raw_violations, list):
        detail["violations"] = [
            {"kind": v.get("kind"), "detail": v.get("detail")}
            for v in raw_violations
            if isinstance(v, dict)
        ]
    else:
        detail["violations"] = []
    detail["mismatch_reasons"] = mismatches
    if err_text:
        detail["stderr"] = err_text[:2000]
    with open(failures_file, "a", encoding="utf-8") as ff:
        ff.write(
            f"step `{step_name}` FAILED: {'; '.join(mismatches)} | violations={json.dumps(detail['violations'], sort_keys=True)}\n"
        )

record = {
    "run_id": run_id,
    "step": step_name,
    "world": "Sim",
    "command": cmd_str,
    "argv_digest": argv_digest,
    "exit_code": actual_exit,
    "refusal_code": observed_refusal,
    "duration_ms": duration_ms,
    "output_digests": {
        "stdout": stdout_digest,
    },
    "detail": detail,
}

with open(smoke_log_path, "a", encoding="utf-8") as f:
    f.write(json.dumps(record, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

# Optionally capture real `cargo metadata` JSON per target when cargo is available and not offline.
META_AARCH64_ARGS=()
META_X86_64_ARGS=()
if [[ "${BD00102_OFFLINE:-0}" != "1" ]] && command -v cargo >/dev/null 2>&1; then
  if cargo metadata --format-version 1 --filter-platform aarch64-apple-darwin >"$WORKDIR/meta_aarch64.json" 2>"$WORKDIR/meta_aarch64.err"; then
    META_AARCH64_ARGS=(--metadata-json "$WORKDIR/meta_aarch64.json")
  fi
  if cargo metadata --format-version 1 --filter-platform x86_64-unknown-linux-gnu >"$WORKDIR/meta_x86_64.json" 2>"$WORKDIR/meta_x86_64.err"; then
    META_X86_64_ARGS=(--metadata-json "$WORKDIR/meta_x86_64.json")
  fi
fi

# Step 1: lock-check (`xtask check-stack-use`, exit 0).
record_xtask_step "lock-check" 0 "NONE" "$HOST_TARGET" \
  check-stack-use --root "$REPO_ROOT" --target "$HOST_TARGET" \
  --runner-kind "$RUNNER_KIND" --runner-host "$RUNNER_HOST"

# Step 2: graph-aarch64 (`TargetGraph` extraction for `aarch64-apple-darwin`).
record_xtask_step "graph-aarch64" 0 "NONE" "aarch64-apple-darwin" \
  check-stack-use --root "$REPO_ROOT" --target aarch64-apple-darwin \
  --runner-kind "$RUNNER_KIND" --runner-host "$RUNNER_HOST" \
  ${META_AARCH64_ARGS[@]+"${META_AARCH64_ARGS[@]}"}

# Step 3: graph-x86_64 (`TargetGraph` extraction for `x86_64-unknown-linux-gnu`).
record_xtask_step "graph-x86_64" 0 "NONE" "x86_64-unknown-linux-gnu" \
  check-stack-use --root "$REPO_ROOT" --target x86_64-unknown-linux-gnu \
  --runner-kind "$RUNNER_KIND" --runner-host "$RUNNER_HOST" \
  ${META_X86_64_ARGS[@]+"${META_X86_64_ARGS[@]}"}

# Steps 4 & 5: candidate build receipts for aarch64-apple-darwin and x86_64-unknown-linux-gnu.
# Native target runs real `cargo build -p fquarry-runtime`; non-native OS target records honest
# PendingRunnerBuild without fabricating a cross-OS receipt.
run_candidate_build_step() {
  local step_name="$1"
  local target_triple="$2"
  shift 2
  local meta_args=("$@")

  local status_arg="pending:cross-os target ${target_triple} requires native ${target_triple} runner (current host ${HOST_TARGET})"
  if [[ "$HOST_TARGET" == "$target_triple" && "${BD00102_OFFLINE:-0}" != "1" ]] && command -v cargo >/dev/null 2>&1; then
    local build_log="$WORKDIR/${step_name}.cargo.log"
    if cargo build -p fquarry-runtime >"$build_log" 2>&1; then
      status_arg="succeeded"
    else
      status_arg="failed:stable build failed (see ${build_log}); nightly-2026-08-31 candidate required per ADR-SUB-03"
    fi
  fi

  record_xtask_step "$step_name" 0 "NONE" "$target_triple" \
    check-stack-use --root "$REPO_ROOT" --target "$target_triple" \
    --runner-kind "$RUNNER_KIND" --runner-host "$RUNNER_HOST" \
    --candidate-receipt --build-status "$status_arg" \
    ${meta_args[@]+"${meta_args[@]}"}
}

run_candidate_build_step "build-aarch64" "aarch64-apple-darwin" \
  ${META_AARCH64_ARGS[@]+"${META_AARCH64_ARGS[@]}"}
run_candidate_build_step "build-x86_64" "x86_64-unknown-linux-gnu" \
  ${META_X86_64_ARGS[@]+"${META_X86_64_ARGS[@]}"}

# Steps 6..11: frozen negative controls NC1..NC6 (each exit 8 + FQUARRY-REF-530).
CONTROLS=(
  "NC1_transitive_sqlite"
  "NC2_duplicate_asupersync"
  "NC3_short_or_head_commit"
  "NC4_unreachable_checked_pin"
  "NC5_fsqlite_in_main"
  "NC6_feature_union_digest_drift"
)
idx=1
for cid in "${CONTROLS[@]}"; do
  record_xtask_step "negative-control-NC${idx}" 8 "FQUARRY-REF-530" "x86_64-unknown-linux-gnu" \
    check-stack-use --root "$REPO_ROOT" --controls-dir "$CONTROLS_DIR" --control "$cid"
  idx=$((idx + 1))
done

# Self-validate all 11 preregistered steps and §40.3 + BD-001.02 fields.
python3 - "$SMOKE_LOG_PATH" "$FAILURES_FILE" <<'PY'
import json, sys

smoke_log_path, failures_file = sys.argv[1], sys.argv[2]

expected_steps = [
    "lock-check",
    "graph-aarch64",
    "graph-x86_64",
    "build-aarch64",
    "build-x86_64",
    *(f"negative-control-NC{i}" for i in range(1, 7)),
]
required_keys = {
    "run_id",
    "step",
    "world",
    "command",
    "argv_digest",
    "exit_code",
    "refusal_code",
    "duration_ms",
    "output_digests",
    "detail",
}
required_detail_keys = (
    "lock_digest",
    "target_triple",
    "toolchain_identity",
    "graph_digest",
    "feature_union_digest",
    "runner_receipt_id",
)

lines = [l for l in open(smoke_log_path, "r", encoding="utf-8").read().splitlines() if l.strip()]
if len(lines) != len(expected_steps):
    sys.stderr.write(f"ERROR: expected {len(expected_steps)} smoke-log records, found {len(lines)}\n")
    sys.exit(8)

seen = []
schema_errors = []
for idx, line in enumerate(lines):
    obj = json.loads(line)
    missing = required_keys - set(obj.keys())
    if missing:
        schema_errors.append(f"record {idx} missing §40.3 fields: {sorted(missing)}")
    detail = obj["detail"]
    for dk in required_detail_keys:
        if not detail.get(dk):
            schema_errors.append(f"record {idx} (`{obj['step']}`) missing detail.{dk}")
    seen.append(obj["step"])

if seen != expected_steps:
    schema_errors.append(f"step order mismatch: expected {expected_steps}, got {seen}")

failures = [l for l in open(failures_file, "r", encoding="utf-8").read().splitlines() if l.strip()]
if schema_errors or failures:
    for err in schema_errors:
        sys.stderr.write(f"SCHEMA ERROR: {err}\n")
    for fail in failures:
        sys.stderr.write(f"STEP FAILURE: {fail}\n")
    sys.stderr.write(
        f"FAIL: BD-001.02 smoke log has {len(failures)} step failure(s) and {len(schema_errors)} schema error(s) -> {smoke_log_path}\n"
    )
    sys.exit(8)

print(f"OK: BD-001.02 standalone smoke log verified ({len(lines)}/11 steps) -> {smoke_log_path}")
PY
