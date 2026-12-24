#!/usr/bin/env bash
# BD-001.01 standalone logged end-to-end smoke script (ADR-VERIFY-05, plan §40.3, §47).
#
# Writes one JSONL record per step WITHOUT the BD-017 library (this bead precedes BD-017/BD-013).
# Steps in preregistered order:
#   1. check-tree         (current repository tree in bootstrap mode, expect exit 0)
#   2. positive-control   (frozen GATE-SCOPE-01 control P1, expect exit 0)
#   3..14. negative-control-N1 .. negative-control-N12
#                         (frozen GATE-SCOPE-01 controls N1..N12, expect exit 8 + FQUARRY-REF-534;
#                          N9 and N10 also verify build_manifest_digest changed relative to P1)
#
# Every record carries the §40.3 snake_case fields (`run_id`, `step`, `world`, `command`,
# `argv_digest`, `exit_code`, `refusal_code`, `duration_ms`, `output_digests`, `detail`) plus
# `fixture_digest`, `build_manifest_digest` and `scope_evidence_digest` inside `detail`.
#
# Note: producer runs of this script earn `PassSelfVerified` at most, never a qualifying `Pass`.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

CONTROLS_DIR="${CONTROLS_DIR:-crates/xtask/tests/scope_controls}"
SMOKE_LOG_PATH="${SMOKE_LOG_PATH:-out/bd-001.01.smoke.jsonl}"
RUN_ID="${RUN_ID:-bd-001.01-$(date -u +%Y%m%dT%H%M%SZ)}"

# This script builds nothing: XTASK_BIN names a built `xtask`, by default the one in the target folder.
XTASK_BIN="${XTASK_BIN:-${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/xtask}"
[[ -x "$XTASK_BIN" ]] || { echo "bd-001.01.sh: missing executable $XTASK_BIN" >&2; exit 5; }
XTASK_CMD=("$XTASK_BIN")

mkdir -p "$(dirname "$SMOKE_LOG_PATH")"
: > "$SMOKE_LOG_PATH"

# Keep temporary staging strictly outside $REPO_ROOT (on rch workers TMPDIR may sit inside <repo>/.rch-tmp).
WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT")
    WORKDIR_BASE="/tmp"
    ;;
esac
mkdir -p "$WORKDIR_BASE"
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_001_01_XXXXXX")"
cleanup() {
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

# Pure-Python BLAKE3-256 fallback if `b3sum` is absent on the runner host.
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

P1_MANIFEST_DIGEST=""
FAILURES_FILE="$WORKDIR/failures.txt"
: > "$FAILURES_FILE"

# Strip rch/Cargo-wrapper-injected ambient build-tuning env vars before invoking xtask so
# INV-SCOPE-2 checks the candidate tree rather than the host transport wrapper. Hosted-CI
# (GITHUB_*) and explicit FQUARRY_AMBIENT_*/FQUARRY_BUILD_*/FQUARRY_OVERRIDE_* vars are
# intentionally NOT stripped.
run_with_clean_cargo_env() {
  local unset_args=()
  local var_name
  while IFS= read -r var_name; do
    case "$var_name" in
      CARGO_PROFILE_*|CARGO_CFG_*|RUSTFLAGS|CARGO_BUILD_RUSTFLAGS|\
      CARGO_ENCODED_RUSTFLAGS|CARGO_RUSTFLAGS|RUSTDOCFLAGS|\
      CARGO_TARGET_*_RUSTFLAGS|CARGO_TARGET_*_LINKER|CARGO_TARGET_*_RUNNER)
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

record_step() {
  local step_name="$1"
  local expected_exit="$2"
  local expected_refusal="$3"
  local require_manifest_delta="$4"
  shift 4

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

  local stdout_digest
  stdout_digest="$(blake3_file "$out_file")"

  # Parse canonical JSON output, record one §40.3 JSONL line, and keep going on mismatch
  # so a single log captures every failing step with its report violations.
  local parsed_p1_manifest
  parsed_p1_manifest="$(python3 - "$SMOKE_LOG_PATH" "$FAILURES_FILE" "$RUN_ID" "$step_name" "$cmd_str" \
    "$argv_digest" "$actual_exit" "$expected_exit" "$expected_refusal" "$require_manifest_delta" \
    "$P1_MANIFEST_DIGEST" "$duration_ms" "$stdout_digest" "$out_file" "$err_file" <<'PY'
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
    require_delta,
    p1_manifest_digest,
    duration_ms_s,
    stdout_digest,
    out_file,
    err_file,
) = sys.argv[1:16]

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
build_manifest_digest = doc.get("build_manifest_digest") if isinstance(doc, dict) else None
scope_evidence_digest = doc.get("scope_evidence_digest") if isinstance(doc, dict) else None
fixture_digest = doc.get("fixture_digest") if isinstance(doc, dict) else None
if fixture_digest is None:
    ev = report.get("evidence") or {}
    if isinstance(ev, dict):
        bm = ev.get("build_manifest") or {}
        if isinstance(bm, dict):
            fixture_digest = bm.get("source_tree")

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
if not build_manifest_digest or not scope_evidence_digest or not fixture_digest:
    mismatches.append(
        f"missing required digest(s): fixture={fixture_digest} manifest={build_manifest_digest} evidence={scope_evidence_digest}"
    )
if require_delta == "true":
    if not p1_manifest_digest or build_manifest_digest == p1_manifest_digest:
        mismatches.append(
            f"did not change build_manifest_digest vs P1 ({p1_manifest_digest})"
        )

detail = {
    "fixture_digest": fixture_digest,
    "build_manifest_digest": build_manifest_digest,
    "scope_evidence_digest": scope_evidence_digest,
    "manifest_digest_changed_from_p1": doc.get("manifest_digest_changed_from_p1")
    if isinstance(doc, dict)
    else None,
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
    refusal_why = doc.get("why") if isinstance(doc, dict) else None
    if isinstance(refusal_why, str) and refusal_why:
        detail["why"] = refusal_why
    detail["mismatch_reasons"] = mismatches
    if err_text:
        detail["stderr"] = err_text[:2000]
    why_suffix = f" | why={refusal_why!r}" if isinstance(refusal_why, str) and refusal_why else ""
    with open(failures_file, "a", encoding="utf-8") as ff:
        ff.write(
            f"step `{step_name}` FAILED: {'; '.join(mismatches)} | violations={json.dumps(detail['violations'], sort_keys=True)}{why_suffix}\n"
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

if step_name == "positive-control" and build_manifest_digest:
    print(build_manifest_digest)
PY
)"

  if [[ "$step_name" == "positive-control" ]]; then
    P1_MANIFEST_DIGEST="$parsed_p1_manifest"
  fi
}

# Step 1: check current repo tree in bootstrap mode (exit 0).
record_step "check-tree" 0 "NONE" "false" \
  check-allowlist --root "$REPO_ROOT" --runner-kind RchWorker --runner-host rch-bd-001-01

# Step 2: frozen positive control P1 (exit 0).
record_step "positive-control" 0 "NONE" "false" \
  check-allowlist --controls-dir "$CONTROLS_DIR" --control P1

# Steps 3..14: frozen negative controls N1..N12 (exit 8, FQUARRY-REF-534; N9/N10 also check manifest delta).
for n in 1 2 3 4 5 6 7 8 9 10 11 12; do
  require_delta="false"
  extra_args=()
  if [[ "$n" == "9" || "$n" == "10" ]]; then
    require_delta="true"
    extra_args=(--p1-manifest-digest "$P1_MANIFEST_DIGEST")
  fi
  record_step "negative-control-N${n}" 8 "FQUARRY-REF-534" "$require_delta" \
    check-allowlist --controls-dir "$CONTROLS_DIR" --control "N${n}" "${extra_args[@]}"
done

# Self-validate that all 14 preregistered steps were logged cleanly with §40.3 fields,
# and fail overall with exit 8 if any step mismatched expectations.
python3 - "$SMOKE_LOG_PATH" "$FAILURES_FILE" <<'PY'
import json, sys

smoke_log_path, failures_file = sys.argv[1], sys.argv[2]

expected_steps = [
    "check-tree",
    "positive-control",
    *(f"negative-control-N{i}" for i in range(1, 13)),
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
    for dk in ("fixture_digest", "build_manifest_digest", "scope_evidence_digest"):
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
    sys.stderr.write(f"FAIL: BD-001.01 smoke log has {len(failures)} step failure(s) and {len(schema_errors)} schema error(s) -> {smoke_log_path}\n")
    sys.exit(8)

print(f"OK: BD-001.01 standalone smoke log verified ({len(lines)}/14 steps) -> {smoke_log_path}")
PY
