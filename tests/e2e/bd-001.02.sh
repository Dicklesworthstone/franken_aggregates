#!/usr/bin/env bash
# BD-001.02 standalone logged end-to-end smoke script (ADR-VERIFY-05, plan §35.7, §40.3, §47).
#
# Writes one JSONL record per step WITHOUT the BD-017 library (this bead precedes BD-017/BD-013).
# Steps in preregistered order (11 base steps, plus a recorded `*-nightly-2026-08-31` fallback step
# immediately after `build-aarch64` or `build-x86_64` if and only if that native stable build fails):
#   1. lock-check               (`xtask check-stack-use`, exit 0)
#   2. graph-aarch64            (`TargetGraph` extraction for `aarch64-apple-darwin`, exit 0)
#   3. graph-x86_64             (`TargetGraph` extraction for `x86_64-unknown-linux-gnu`, exit 0)
#   4. build-aarch64            (stable candidate build / receipt for `aarch64-apple-darwin`, exit 0;
#                                if native stable fails, followed by `build-aarch64-nightly-2026-08-31`)
#   5. build-x86_64             (stable candidate build / receipt for `x86_64-unknown-linux-gnu`, exit 0;
#                                if native stable fails, followed by `build-x86_64-nightly-2026-08-31`)
#   6..11. negative-control-NC1 .. negative-control-NC6
#                               (frozen negative controls, each exit 8 + FQUARRY-REF-530)
#
# Runner identity is NEVER fabricated: pass `--runner-kind <RchWorker|DsrHost>` or set
# `FQUARRY_RUNNER_KIND`; when neither is set, steps 1..5 fail closed with `FQUARRY-REF-530`
# (`InvalidRunnerIdentity`). `--runner-host` / `FQUARRY_RUNNER_HOST` defaults to observed `hostname`.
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
SMOKE_LOG_DIR="$(dirname "$SMOKE_LOG_PATH")"
SMOKE_LOG_BASE="$(basename "$SMOKE_LOG_PATH" .jsonl)"
RUN_ID="${RUN_ID:-bd-001.02-$(date -u +%Y%m%dT%H%M%SZ)}"
CARGO_BIN="${BD00102_CARGO_BIN:-cargo}"
EXPLICIT_CARGO_STUB="${BD00102_CARGO_BIN:-}"
RCH_BIN="${BD00102_RCH_BIN:-rch}"
RCH_BASE="${BD00102_RCH_BASE:-}"
# The tree that `xtask` checks. Give an export of the commit in BD00102_RCH_BASE when this checkout holds other
# work, so that each receipt describes the commit that was built.
CHECK_ROOT="${BD00102_CHECK_ROOT:-$REPO_ROOT}"
TARGET_AARCH64="${BD00102_TARGET_AARCH64:-aarch64-apple-darwin}"
TARGET_X86_64="${BD00102_TARGET_X86_64:-x86_64-unknown-linux-gnu}"
FALLBACK_NIGHTLY_CHANNEL="nightly-2026-08-31"

CLI_RUNNER_KIND=""
CLI_RUNNER_HOST=""
while (( $# > 0 )); do
  case "$1" in
    --runner-kind)
      if (( $# < 2 )); then
        echo "bd-001.02.sh: missing value for --runner-kind" >&2
        exit 2
      fi
      CLI_RUNNER_KIND="$2"
      shift 2
      ;;
    --runner-kind=*)
      CLI_RUNNER_KIND="${1#--runner-kind=}"
      shift
      ;;
    --runner-host)
      if (( $# < 2 )); then
        echo "bd-001.02.sh: missing value for --runner-host" >&2
        exit 2
      fi
      CLI_RUNNER_HOST="$2"
      shift 2
      ;;
    --runner-host=*)
      CLI_RUNNER_HOST="${1#--runner-host=}"
      shift
      ;;
    --help|-h)
      echo "Usage: tests/e2e/bd-001.02.sh [--runner-kind <RchWorker|DsrHost>] [--runner-host <host>]"
      exit 0
      ;;
    *)
      echo "bd-001.02.sh: unknown argument '$1'" >&2
      exit 2
      ;;
  esac
done

# Never fabricate a placeholder runner kind: take only `--runner-kind` or `FQUARRY_RUNNER_KIND`.
# Runner host defaults only to the real observed `hostname`.
RUNNER_KIND="${CLI_RUNNER_KIND:-${FQUARRY_RUNNER_KIND:-}}"
if [[ -n "$CLI_RUNNER_HOST" ]]; then
  RUNNER_HOST="$CLI_RUNNER_HOST"
elif [[ -n "${FQUARRY_RUNNER_HOST:-}" ]]; then
  RUNNER_HOST="$FQUARRY_RUNNER_HOST"
else
  RUNNER_HOST="$(hostname -s 2>/dev/null || hostname 2>/dev/null || true)"
fi
RUNNER_ARGS=()
if [[ -n "$RUNNER_KIND" ]]; then
  RUNNER_ARGS+=(--runner-kind "$RUNNER_KIND")
fi
if [[ -n "$RUNNER_HOST" ]]; then
  RUNNER_ARGS+=(--runner-host "$RUNNER_HOST")
fi

# Resolve host triple before locating pre-built xtask (never compile locally on the orchestrator).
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

if [[ -n "${XTASK_BIN:-}" ]]; then
  XTASK_CMD=("$XTASK_BIN")
elif [[ -x "${REPO_ROOT}/target/${HOST_TARGET}/debug/xtask" ]]; then
  XTASK_CMD=("${REPO_ROOT}/target/${HOST_TARGET}/debug/xtask")
elif [[ -x "${REPO_ROOT}/target/debug/xtask" ]]; then
  XTASK_CMD=("${REPO_ROOT}/target/debug/xtask")
else
  echo "bd-001.02.sh: pre-built xtask binary required (set XTASK_BIN=<path> or build via rch --target ${HOST_TARGET}); refusing local cargo run on ${HOST_TARGET}" >&2
  exit 5
fi

mkdir -p "$SMOKE_LOG_DIR"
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

# Write Python helpers via builtin `printf` into `$WORKDIR` instead of `<<'PY'` heredocs.
# On macOS, GNU bash 5.1+ writes heredocs synchronously into an anonymous pipe (`heredoc_write`)
# before exec'ing the reader; when XNU falls back to 4 KiB `SMALL_PIPE_SIZE` buffers, any heredoc
# exceeding 4 KiB deadlocks permanently in `write(2)` with zero children (#41007).
BLAKE3_HELPER="$WORKDIR/blake3_file.py"
RECORD_STEP_HELPER="$WORKDIR/record_step.py"
TRUNCATE_LOG_HELPER="$WORKDIR/truncate_log.py"
FIRST_ERR_HELPER="$WORKDIR/first_err.py"
PARSE_RCH_WORKER_HELPER="$WORKDIR/parse_rch_worker.py"
VALIDATE_LOG_HELPER="$WORKDIR/validate_log.py"

printf '%s\n' 'import struct, sys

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
    cv_stack.append(cv)' > "$BLAKE3_HELPER"

blake3_file() {
  local target_file="$1"
  if command -v b3sum >/dev/null 2>&1; then
    b3sum --no-names "$target_file"
    return
  fi
  python3 "$BLAKE3_HELPER" "$target_file"
}

blake3_string() {
  local tmpf="$WORKDIR/hash_input.tmp"
  printf '%s' "$1" > "$tmpf"
  blake3_file "$tmpf"
}

now_ms() {
  python3 -c 'import time; print(int(time.monotonic() * 1000))'
}

FAILURES_FILE="$WORKDIR/failures.txt"
: > "$FAILURES_FILE"

printf '%s\n' 'import json, os, sys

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
    expected_build_status,
    target_triple,
    duration_ms_s,
    stdout_digest,
    out_file,
    err_file,
    build_log_path,
    build_log_digest,
) = sys.argv[1:18]

actual_exit = int(actual_exit_s)
expected_exit = int(expected_exit_s)
duration_ms = int(duration_ms_s)

raw = open(out_file, "r", encoding="utf-8", errors="replace").read().strip()
err_text = open(err_file, "r", encoding="utf-8", errors="replace").read().strip()
build_log_text = ""
if build_log_path != "NONE" and os.path.isfile(build_log_path):
    build_log_text = open(build_log_path, "r", encoding="utf-8", errors="replace").read().strip()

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
receipt = doc.get("receipt") if isinstance(doc, dict) else None
if not isinstance(receipt, dict):
    receipt = {}

observed_refusal = report.get("refusal_code")
lock_digest = report.get("lock_digest") or doc.get("lock_digest")
target_graphs = report.get("target_graphs") or []
tg = (
    target_graphs[0]
    if target_graphs
    else (receipt.get("target_graph") or doc.get("target_graph") or {})
)
if not isinstance(tg, dict):
    tg = {}

tc = tg.get("toolchain") or receipt.get("toolchain") or doc.get("toolchain") or {}
tc_channel = tc.get("channel") if isinstance(tc, dict) else None
tc_digest = tc.get("digest") if isinstance(tc, dict) else None
toolchain_identity = f"{tc_channel}:{tc_digest}" if tc_channel else None
runner = tg.get("runner") or receipt.get("runner") or doc.get("runner") or {}
runner_kind = runner.get("kind") if isinstance(runner, dict) else None
runner_host = runner.get("host") if isinstance(runner, dict) else None
runner_receipt_id = f"{runner_kind}@{runner_host}" if runner_kind else None
graph_digest = tg.get("graph_digest")
feature_union_digest = tg.get("feature_union_digest")
if lock_digest is None:
    lock_digest = tg.get("lock_digest")

build_status = receipt.get("status") if "status" in receipt else doc.get("status")
admitted = receipt.get("admitted", doc.get("admitted", False))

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
if expected_build_status != "NONE" and build_status != expected_build_status:
    mismatches.append(
        f"build_status mismatch: expected {expected_build_status!r}, got {build_status!r}"
    )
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
    "build_status": build_status,
    "admitted": admitted,
}
if build_log_path != "NONE" and os.path.isfile(build_log_path):
    detail["build_log_file"] = os.path.basename(build_log_path)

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
    refusal_why = doc.get("why") if isinstance(doc, dict) else None
    if isinstance(refusal_why, str) and refusal_why:
        detail["why"] = refusal_why
    detail["mismatch_reasons"] = mismatches
    combined_stderr = []
    if err_text:
        combined_stderr.append(err_text[:1500])
    if build_log_text:
        if len(build_log_text) <= 4000:
            combined_stderr.append(build_log_text)
        else:
            combined_stderr.append(
                build_log_text[:2000] + "\n... [truncated] ...\n" + build_log_text[-2000:]
            )
    if combined_stderr:
        detail["stderr"] = "\n---\n".join(combined_stderr)
    violations_json = json.dumps(detail["violations"], sort_keys=True)
    reasons_joined = "; ".join(mismatches)
    why_suffix = f" | why={refusal_why!r}" if isinstance(refusal_why, str) and refusal_why else ""
    with open(failures_file, "a", encoding="utf-8") as ff:
        ff.write(
            f"step {step_name!r} FAILED: {reasons_joined} | violations={violations_json}{why_suffix}\n"
        )

output_digests = {"stdout": stdout_digest}
if build_log_digest != "NONE":
    output_digests["cargo_log"] = build_log_digest

record = {
    "run_id": run_id,
    "step": step_name,
    "world": "Sim",
    "command": cmd_str,
    "argv_digest": argv_digest,
    "exit_code": actual_exit,
    "refusal_code": observed_refusal,
    "duration_ms": duration_ms,
    "output_digests": output_digests,
    "detail": detail,
}

with open(smoke_log_path, "a", encoding="utf-8") as f:
    f.write(json.dumps(record, sort_keys=True, separators=(",", ":")) + "\n")' > "$RECORD_STEP_HELPER"

# Strip rch/Cargo-wrapper-injected ambient build-tuning env vars before invoking xtask/cargo
# so INV-SCOPE-2 checks the candidate tree rather than the host transport wrapper. Hosted-CI
# (GITHUB_*) and explicit FQUARRY_AMBIENT_*/FQUARRY_BUILD_*/FQUARRY_OVERRIDE_* vars are
# intentionally NOT stripped.
run_with_clean_cargo_env() {
  local unset_args=()
  local var_name
  while IFS= read -r var_name; do
    case "$var_name" in
      CARGO_PROFILE_*|CARGO_CFG_*|RUSTFLAGS|CARGO_BUILD_RUSTFLAGS|\
      CARGO_ENCODED_RUSTFLAGS|CARGO_RUSTFLAGS|RUSTDOCFLAGS|\
      CARGO_TARGET_*_RUSTFLAGS|CARGO_TARGET_*_LINKER|CARGO_TARGET_*_RUNNER|\
      RCH_CARGO_WRAPPER_BYPASS)
        unset_args+=(-u "$var_name")
        ;;
    esac
  done < <(compgen -e)
  if (( ${#unset_args[@]} > 0 )); then
    env "${unset_args[@]}" "$@"
  else
    "$@"
  fi
}

record_xtask_step() {
  local step_name="$1"
  local expected_exit="$2"
  local expected_refusal="$3"
  local expected_build_status="$4"
  local target_triple="$5"
  local build_log_path="$6"
  shift 6

  local out_file="$WORKDIR/${step_name}.stdout.json"
  local err_file="$WORKDIR/${step_name}.stderr.log"
  local cmd_str="${XTASK_CMD[*]} $*"
  local argv_digest
  argv_digest="$(blake3_string "$cmd_str")"

  local start_ms end_ms duration_ms actual_exit
  start_ms="$(now_ms)"
  set +e
  run_with_clean_cargo_env "${XTASK_CMD[@]}" "$@" >"$out_file" 2>"$err_file"
  actual_exit=$?
  set -e
  end_ms="$(now_ms)"
  duration_ms=$((end_ms - start_ms))
  if (( duration_ms < 0 )); then
    duration_ms=0
  fi

  local stdout_digest build_log_digest="NONE"
  stdout_digest="$(blake3_file "$out_file")"
  if [[ "$build_log_path" != "NONE" && -f "$build_log_path" ]]; then
    build_log_digest="$(blake3_file "$build_log_path")"
  fi

  python3 "$RECORD_STEP_HELPER" "$SMOKE_LOG_PATH" "$FAILURES_FILE" "$RUN_ID" "$step_name" "$cmd_str" \
    "$argv_digest" "$actual_exit" "$expected_exit" "$expected_refusal" \
    "$expected_build_status" "$target_triple" "$duration_ms" "$stdout_digest" \
    "$out_file" "$err_file" "$build_log_path" "$build_log_digest"

  # The build receipts are part of the hand-off set that BD-066 admits, so they stay beside the log.
  if [[ "$expected_build_status" != "NONE" ]]; then
    cp "$out_file" "${SMOKE_LOG_DIR}/${SMOKE_LOG_BASE}.${step_name}.receipt.json"
  fi
}

# Optionally capture real `cargo metadata` JSON per target when cargo is available and not offline.
META_AARCH64_ARGS=()
META_X86_64_ARGS=()
if [[ "${BD00102_OFFLINE:-0}" != "1" && "${BD00102_SKIP_METADATA:-0}" != "1" ]] && command -v "$CARGO_BIN" >/dev/null 2>&1; then
  if "$CARGO_BIN" metadata --manifest-path "$CHECK_ROOT/Cargo.toml" --format-version 1 --filter-platform aarch64-apple-darwin >"$WORKDIR/meta_aarch64.json" 2>"$WORKDIR/meta_aarch64.err"; then
    META_AARCH64_ARGS=(--metadata-json "$WORKDIR/meta_aarch64.json")
  fi
  if "$CARGO_BIN" metadata --manifest-path "$CHECK_ROOT/Cargo.toml" --format-version 1 --filter-platform x86_64-unknown-linux-gnu >"$WORKDIR/meta_x86_64.json" 2>"$WORKDIR/meta_x86_64.err"; then
    META_X86_64_ARGS=(--metadata-json "$WORKDIR/meta_x86_64.json")
  fi
fi

# Step 1: lock-check (`xtask check-stack-use`, exit 0).
record_xtask_step "lock-check" 0 "NONE" "NONE" "$HOST_TARGET" "NONE" \
  check-stack-use --root "$CHECK_ROOT" --target "$HOST_TARGET" \
  ${RUNNER_ARGS[@]+"${RUNNER_ARGS[@]}"}

# Step 2: graph-aarch64 (`TargetGraph` extraction for `aarch64-apple-darwin`).
record_xtask_step "graph-aarch64" 0 "NONE" "NONE" "aarch64-apple-darwin" "NONE" \
  check-stack-use --root "$CHECK_ROOT" --target aarch64-apple-darwin \
  ${RUNNER_ARGS[@]+"${RUNNER_ARGS[@]}"} \
  ${META_AARCH64_ARGS[@]+"${META_AARCH64_ARGS[@]}"}

# Step 3: graph-x86_64 (`TargetGraph` extraction for `x86_64-unknown-linux-gnu`).
record_xtask_step "graph-x86_64" 0 "NONE" "NONE" "x86_64-unknown-linux-gnu" "NONE" \
  check-stack-use --root "$CHECK_ROOT" --target x86_64-unknown-linux-gnu \
  ${RUNNER_ARGS[@]+"${RUNNER_ARGS[@]}"} \
  ${META_X86_64_ARGS[@]+"${META_X86_64_ARGS[@]}"}

# Steps 4 & 5: candidate build receipts for aarch64-apple-darwin and x86_64-unknown-linux-gnu.
# Dispatches each candidate build through `rch` with an explicit `--target` whenever `rch` is
# available on the host running this script (never runs local cargo builds on the orchestrator,
# never sets RCH_CARGO_WRAPPER_BYPASS=1, and never fabricates a runner host). Records the real
# worker id from `[RCH] remote <id> (...)` as the runner host and writes `Succeeded` ONLY on
# exit 0 with a confirmed remote worker id. Keeps `PendingRunnerBuild` when `rch` is unavailable.
printf '%s\n' 'import sys
src, dst = sys.argv[1], sys.argv[2]
data = open(src, "rb").read()
limit = 8192
if len(data) <= limit:
    out = data
else:
    half = limit // 2
    dropped = len(data) - limit
    marker = f"\n... [truncated {dropped} bytes] ...\n".encode("ascii")
    out = data[:half] + marker + data[-half:]
with open(dst, "wb") as f:
    f.write(out)' > "$TRUNCATE_LOG_HELPER"

printf '%s\n' 'import sys
lines = [
    line.strip()
    for line in open(sys.argv[1], "r", encoding="utf-8", errors="replace").read().splitlines()
    if line.strip()
]
chosen = next(
    (line for line in lines if "error" in line.lower() or "[rch]" in line.lower()),
    lines[0] if lines else "no compiler output",
)
print(chosen[:240].replace("\n", " "))' > "$FIRST_ERR_HELPER"

printf '%s\n' 'import re, sys

text = open(sys.argv[1], "r", encoding="utf-8", errors="replace").read()
state = "NO_REMOTE_LINE"
worker = ""
remote_exit = ""

for raw_line in text.splitlines():
    line = raw_line.strip()
    if not line.startswith("[RCH]"):
        continue
    m_ok = re.match(r"^\[RCH\]\s+remote\s+([A-Za-z0-9][A-Za-z0-9._-]*)\s+\([^)]*\)\s*$", line)
    if m_ok and m_ok.group(1) not in ("required", "local"):
        state, worker, remote_exit = "OK", m_ok.group(1), "0"
        continue
    m_fail = re.match(r"^\[RCH\]\s+remote\s+([A-Za-z0-9][A-Za-z0-9._-]*)\s+failed\s+\(exit\s+(\d+)\)", line)
    if m_fail and m_fail.group(1) not in ("required", "local"):
        state, worker, remote_exit = "REMOTE_FAILED", m_fail.group(1), m_fail.group(2)
        continue
    m_unc = re.match(r"^\[RCH\]\s+remote\s+([A-Za-z0-9][A-Za-z0-9._-]*)\s+completion\s+unconfirmed\b", line)
    if m_unc and m_unc.group(1) not in ("required", "local"):
        state, worker, remote_exit = "UNCONFIRMED", m_unc.group(1), ""
        continue
    m_stop = re.match(r"^\[RCH\]\s+remote\s+([A-Za-z0-9][A-Za-z0-9._-]*)\s+(?:stopped|failed)\b", line)
    if m_stop and m_stop.group(1) not in ("required", "local"):
        state, worker, remote_exit = "DISPATCH_FAILED", m_stop.group(1), ""
        continue
    if re.match(r"^\[RCH\]\s+local\b", line):
        state, worker, remote_exit = "LOCAL_FORBIDDEN", "", ""
        continue
    if re.match(r"^\[RCH\]\s+remote\s+required;", line):
        state, worker, remote_exit = "DISPATCH_FAILED", "", ""
        continue

print(f"{state}|{worker}|{remote_exit}")' > "$PARSE_RCH_WORKER_HELPER"

is_allowed_candidate_target() {
  case "$1" in
    aarch64-apple-darwin|x86_64-unknown-linux-gnu) return 0 ;;
    *) return 1 ;;
  esac
}

run_candidate_build_step() {
  local step_name="$1"
  local target_triple="$2"
  shift 2
  local meta_args=("$@")

  local persisted_log="NONE"
  local stable_compile_failed=0
  local build_mode="pending"
  local step_runner_args=()
  if (( ${#RUNNER_ARGS[@]} > 0 )); then
    step_runner_args=("${RUNNER_ARGS[@]}")
  fi
  local status_arg="pending:rch unavailable on host ${HOST_TARGET} for target ${target_triple}"

  if [[ "${BD00102_OFFLINE:-0}" == "1" ]]; then
    status_arg="pending:offline mode (BD00102_OFFLINE=1) skipped candidate build for ${target_triple}"
  elif [[ -n "$EXPLICIT_CARGO_STUB" && -z "${BD00102_RCH_BIN:-}" ]]; then
    build_mode="cargo_stub"
    status_arg="pending:cross-os target ${target_triple} requires native ${target_triple} runner (current host ${HOST_TARGET})"
    if [[ "$HOST_TARGET" == "$target_triple" ]] && command -v "$EXPLICIT_CARGO_STUB" >/dev/null 2>&1; then
      local raw_build_log="$WORKDIR/${step_name}.cargo.raw.log"
      persisted_log="${SMOKE_LOG_DIR}/${SMOKE_LOG_BASE}.${step_name}.cargo.log"
      local build_rc=0
      set +e
      run_with_clean_cargo_env "$EXPLICIT_CARGO_STUB" build -p fquarry-runtime >"$raw_build_log" 2>&1
      build_rc=$?
      set -e
      python3 "$TRUNCATE_LOG_HELPER" "$raw_build_log" "$persisted_log"
      if (( build_rc == 0 )); then
        status_arg="succeeded"
      else
        stable_compile_failed=1
        local first_err
        first_err="$(python3 "$FIRST_ERR_HELPER" "$persisted_log")"
        status_arg="failed:cargo build -p fquarry-runtime exited ${build_rc} (log: $(basename "$persisted_log")): ${first_err}"
      fi
    fi
  elif [[ "${BD00102_USE_RCH:-1}" != "0" ]] && command -v "$RCH_BIN" >/dev/null 2>&1; then
    build_mode="rch"
    if ! is_allowed_candidate_target "$target_triple"; then
      status_arg="failed:rch dispatch refused unsupported target triple ${target_triple}"
    else
      local base_commit="${RCH_BASE:-$(git -C "$REPO_ROOT" rev-parse HEAD 2>/dev/null || true)}"
      if [[ -z "$base_commit" ]]; then
        status_arg="failed:rch dispatch could not resolve git HEAD commit for --clean-overlay --base"
      else
        local raw_build_log="$WORKDIR/${step_name}.cargo.raw.log"
        persisted_log="${SMOKE_LOG_DIR}/${SMOKE_LOG_BASE}.${step_name}.cargo.log"
        local build_rc=0 attempt
        # 103 and 120 mean that rch never started the build, because every worker was busy.
        for (( attempt = 1; attempt <= ${BD00102_DISPATCH_ATTEMPTS:-60}; attempt++ )); do
          (( attempt == 1 )) || sleep "${BD00102_DISPATCH_PAUSE_SECS:-45}"
          set +e
          RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary RCH_QUEUE_WHEN_BUSY=1 \
            run_with_clean_cargo_env "$RCH_BIN" exec \
              --clean-overlay --base "$base_commit" --no-overlay -- \
              cargo build --locked -j 1 -p fquarry-runtime --target "$target_triple" \
              --config build.incremental=false >"$raw_build_log" 2>&1
          build_rc=$?
          set -e
          [[ "$build_rc" == 103 || "$build_rc" == 120 ]] || break
        done
        python3 "$TRUNCATE_LOG_HELPER" "$raw_build_log" "$persisted_log"
        local rch_parsed rch_state rch_worker rch_remote_exit
        rch_parsed="$(python3 "$PARSE_RCH_WORKER_HELPER" "$raw_build_log")"
        IFS='|' read -r rch_state rch_worker rch_remote_exit <<<"$rch_parsed"
        # RUNNER_KIND describes the host that runs this script. The build ran on the worker that rch names.
        if [[ -n "$rch_worker" && -n "$RUNNER_KIND" ]]; then
          step_runner_args=(--runner-kind RchWorker --runner-host "$rch_worker")
        fi
        if (( build_rc == 0 )) && [[ "$rch_state" == "OK" && -n "$rch_worker" ]]; then
          status_arg="succeeded"
        elif (( build_rc != 0 )) && [[ "$rch_state" == "REMOTE_FAILED" && "$rch_remote_exit" == "101" ]]; then
          stable_compile_failed=1
          local first_err
          first_err="$(python3 "$FIRST_ERR_HELPER" "$persisted_log")"
          status_arg="failed:cargo build --locked -j 1 -p fquarry-runtime --target ${target_triple} exited ${build_rc} on rch worker ${rch_worker} (log: $(basename "$persisted_log")): ${first_err}"
        else
          local first_err
          first_err="$(python3 "$FIRST_ERR_HELPER" "$persisted_log")"
          status_arg="failed:rch dispatch for ${target_triple} did not confirm remote exit 0 (rc=${build_rc}, state=${rch_state}, worker=${rch_worker:-none}, log: $(basename "$persisted_log")): ${first_err}"
        fi
      fi
    fi
  fi

  # Always record the stable candidate receipt (a failed stable build stays recorded and is never overwritten).
  record_xtask_step "$step_name" 0 "NONE" "Succeeded" "$target_triple" "$persisted_log" \
    check-stack-use --root "$CHECK_ROOT" --target "$target_triple" \
    ${step_runner_args[@]+"${step_runner_args[@]}"} \
    --candidate-receipt --build-status "$status_arg" \
    ${meta_args[@]+"${meta_args[@]}"}

  # Plan §35.7 / AC #2: ONLY when a stable build reaches compilation and fails (and runner identity
  # is present), also build and record the `nightly-2026-08-31` fallback candidate for the same profile.
  if (( stable_compile_failed == 1 )) && [[ -n "$RUNNER_KIND" ]]; then
    local nightly_step="${step_name}-${FALLBACK_NIGHTLY_CHANNEL}"
    local nightly_raw_log="$WORKDIR/${nightly_step}.cargo.raw.log"
    local nightly_persisted_log="${SMOKE_LOG_DIR}/${SMOKE_LOG_BASE}.${nightly_step}.cargo.log"
    local nightly_runner_args=("${step_runner_args[@]}")
    local nightly_rc=0
    local nightly_status_arg
    if [[ "$build_mode" == "rch" ]]; then
      local base_commit="${RCH_BASE:-$(git -C "$REPO_ROOT" rev-parse HEAD 2>/dev/null || true)}"
      set +e
      RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary RCH_QUEUE_WHEN_BUSY=1 \
        run_with_clean_cargo_env "$RCH_BIN" exec \
          --clean-overlay --base "$base_commit" --no-overlay -- \
          cargo "+${FALLBACK_NIGHTLY_CHANNEL}" build --locked -j 1 -p fquarry-runtime --target "$target_triple" \
          >"$nightly_raw_log" 2>&1
      nightly_rc=$?
      set -e
      python3 "$TRUNCATE_LOG_HELPER" "$nightly_raw_log" "$nightly_persisted_log"
      local n_parsed n_state n_worker _
      n_parsed="$(python3 "$PARSE_RCH_WORKER_HELPER" "$nightly_raw_log")"
      IFS='|' read -r n_state n_worker _ <<<"$n_parsed"
      if [[ -n "$n_worker" ]]; then
        nightly_runner_args=(--runner-kind RchWorker --runner-host "$n_worker")
      fi
      if (( nightly_rc == 0 )) && [[ "$n_state" == "OK" && -n "$n_worker" ]]; then
        nightly_status_arg="succeeded"
      else
        local nightly_first_err
        nightly_first_err="$(python3 "$FIRST_ERR_HELPER" "$nightly_persisted_log")"
        nightly_status_arg="failed:rch dispatch for nightly ${target_triple} failed (rc=${nightly_rc}, state=${n_state}, worker=${n_worker:-none}, log: $(basename "$nightly_persisted_log")): ${nightly_first_err}"
      fi
    else
      set +e
      run_with_clean_cargo_env "$EXPLICIT_CARGO_STUB" "+${FALLBACK_NIGHTLY_CHANNEL}" build -p fquarry-runtime >"$nightly_raw_log" 2>&1
      nightly_rc=$?
      set -e
      python3 "$TRUNCATE_LOG_HELPER" "$nightly_raw_log" "$nightly_persisted_log"
      if (( nightly_rc == 0 )); then
        nightly_status_arg="succeeded"
      else
        local nightly_first_err
        nightly_first_err="$(python3 "$FIRST_ERR_HELPER" "$nightly_persisted_log")"
        nightly_status_arg="failed:cargo +${FALLBACK_NIGHTLY_CHANNEL} build -p fquarry-runtime exited ${nightly_rc} (log: $(basename "$nightly_persisted_log")): ${nightly_first_err}"
      fi
    fi
    record_xtask_step "$nightly_step" 0 "NONE" "Succeeded" "$target_triple" "$nightly_persisted_log" \
      check-stack-use --root "$CHECK_ROOT" --target "$target_triple" \
      ${nightly_runner_args[@]+"${nightly_runner_args[@]}"} \
      --allow-fallback-nightly --toolchain-override "$FALLBACK_NIGHTLY_CHANNEL" \
      --candidate-receipt --build-status "$nightly_status_arg" \
      ${meta_args[@]+"${meta_args[@]}"}
  fi
}

run_candidate_build_step "build-aarch64" "$TARGET_AARCH64" \
  ${META_AARCH64_ARGS[@]+"${META_AARCH64_ARGS[@]}"}
run_candidate_build_step "build-x86_64" "$TARGET_X86_64" \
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
  record_xtask_step "negative-control-NC${idx}" 8 "FQUARRY-REF-530" "NONE" \
    "x86_64-unknown-linux-gnu" "NONE" \
    check-stack-use --root "$CHECK_ROOT" --controls-dir "$CONTROLS_DIR" --control "$cid"
  idx=$((idx + 1))
done

# Self-validate all preregistered steps (11 base steps, plus a recorded `*-nightly-2026-08-31`
# fallback receipt immediately after any failed native stable build) and §40.3 + BD-001.02 fields.
printf '%s\n' 'import json, sys

smoke_log_path, failures_file = sys.argv[1], sys.argv[2]

base_steps = [
    "lock-check",
    "graph-aarch64",
    "graph-x86_64",
    "build-aarch64",
    "build-x86_64",
    *(f"negative-control-NC{i}" for i in range(1, 7)),
]
fallback_suffix = "-nightly-2026-08-31"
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
records = [json.loads(line) for line in lines]

expected_steps = []
for step_name in base_steps:
    expected_steps.append(step_name)
    if step_name in ("build-aarch64", "build-x86_64"):
        rec = next((r for r in records if r.get("step") == step_name), None)
        bs = rec.get("detail", {}).get("build_status") if isinstance(rec, dict) else None
        if isinstance(bs, dict) and "Failed" in bs:
            reason = bs["Failed"].get("reason", "") if isinstance(bs["Failed"], dict) else ""
            if not reason.startswith("rch dispatch"):
                expected_steps.append(f"{step_name}{fallback_suffix}")

seen = []
schema_errors = []
for idx, obj in enumerate(records):
    missing = required_keys - set(obj.keys())
    if missing:
        schema_errors.append(f"record {idx} missing §40.3 fields: {sorted(missing)}")
    detail = obj["detail"]
    step_s = obj["step"]
    for dk in required_detail_keys:
        if not detail.get(dk):
            schema_errors.append(f"record {idx} ({step_s!r}) missing detail.{dk}")
    if step_s in ("build-aarch64", "build-x86_64"):
        ec = obj.get("exit_code")
        bs = detail.get("build_status")
        if ec != 0 or bs != "Succeeded":
            schema_errors.append(
                f"record {idx} ({step_s!r}) candidate build not Succeeded (exit={ec}, build_status={bs!r})"
            )
    elif step_s.endswith(fallback_suffix):
        tc = detail.get("toolchain_identity") or ""
        if not tc.startswith("nightly-2026-08-31:"):
            schema_errors.append(
                f"record {idx} ({step_s!r}) fallback toolchain_identity must start with nightly-2026-08-31:, got {tc!r}"
            )
        if detail.get("admitted") is not False:
            schema_errors.append(f"record {idx} ({step_s!r}) fallback receipt must have admitted=false")
        if not obj.get("output_digests", {}).get("cargo_log"):
            schema_errors.append(f"record {idx} ({step_s!r}) fallback receipt missing output_digests.cargo_log")
    seen.append(step_s)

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

print(f"OK: BD-001.02 standalone smoke log verified ({len(records)}/{len(expected_steps)} steps) -> {smoke_log_path}")' > "$VALIDATE_LOG_HELPER"

python3 "$VALIDATE_LOG_HELPER" "$SMOKE_LOG_PATH" "$FAILURES_FILE"
