#!/usr/bin/env bash
# BD-017 standalone e2e smoke log script (WP-02, plan §40.3, §47).
#
# Writes a preregistered standalone JSONL smoke log with the §40.3 snake_case
# fields (`run_id`, `step`, `world`, `command`, `argv_digest`, `exit_code`,
# `refusal_code`, `duration_ms`, `output_digests`, `detail`), one record per
# step, WITHOUT using `fquarry-wire::steplog` to log itself (BD-017 IS the
# library and precedes BD-013).
#
# Steps, in exact preregistered order:
#   1. build                      — build fquarry-wire & bd017_steplog_cli (or verify BD017_CLI_BIN)
#   2. write-valid                — write the 4-step fixture log via the library CLI
#   3. check-valid                — check the valid 4-step log (expect exit 0, defect null)
#   4. neg-gap                    — check gap fixture (0,1,3) -> expect exit 8, Gap at seq 2
#   5. neg-reorder                — check reorder fixture (0,2,1,3) -> expect exit 8, Reorder at seq 1
#   6. neg-duplicate              — check duplicate fixture (0,1,1,2,3) -> expect exit 8, Duplicate at seq 2
#   7. neg-broken-link            — check 1-byte altered record 1 -> expect exit 8, BrokenLink at seq 2
#   8. neg-truncated              — check 3-of-4 steps -> expect exit 8, Truncated at seq 3
#   9. neg-extra-step             — check undeclared 5th step -> expect exit 8, ExtraStep at seq 4
#  10. neg-non-canonical-encoding — check numeric token for exact int -> expect exit 8, NonCanonicalEncoding at seq 1 (FQUARRY-REF-491)
#
# Each record carries the §40.3 fields plus `inputs_digest` (checked log digest),
# `expected_defect`, `observed_defect`, and `first_failing_seq` inside `detail`.
#
# Note: Producer smoke runs earn `PassSelfVerified` at most, never a qualifying `Pass`.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}" || exit 5

FIXTURE_REL="crates/fquarry-wire/tests/fixtures/bd017_fixtures.json"
FIXTURE_ABS="${REPO_ROOT}/${FIXTURE_REL}"

RUN_ID="${BD017_RUN_ID:-bd-017-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD017_OUT_DIR:-${REPO_ROOT}/runs/bd-017/${RUN_ID}}"
SMOKE_LOG="${BD017_SMOKE_LOG:-${OUT_ROOT}/smoke_log.jsonl}"
TARGET_DIR="${CARGO_TARGET_DIR:-${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd017}"

mkdir -p "${OUT_ROOT}"
: > "${SMOKE_LOG}"

# Keep scratch staging strictly outside $REPO_ROOT (avoiding rch <repo>/.rch-tmp races).
WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "${WORKDIR_BASE}" in
    "${REPO_ROOT}"/*|"${REPO_ROOT}")
        WORKDIR_BASE="/tmp"
        ;;
esac
mkdir -p "${WORKDIR_BASE}"
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_017_XXXXXX")"
cleanup() {
    rm -rf "${WORKDIR}"
}
trap cleanup EXIT

# Pure-Python BLAKE3-256 fallback if `b3sum` is absent on the runner host.
b3_file_hex() {
    local target_file="$1"
    if [[ -n "$(type -P b3sum || true)" ]]; then
        b3sum --no-names "${target_file}"
        return
    fi
    python3 - "${target_file}" <<'PY'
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
        flags = 0
        if offset == 0:
            flags |= CHUNK_START
        if offset + 64 >= len(chunk):
            return (cv, words(block), counter, len(block), flags | CHUNK_END)
        cv = compress(cv, words(block), counter, len(block), flags)[:8]
        offset += 64

def parent_out(left_cv, right_cv):
    return (list(IV), left_cv + right_cv, 0, 64, PARENT)

def root_bytes(out):
    cv, bw, ctr, blen, flg = out
    w = compress(cv, bw, ctr, blen, flg | ROOT)[:8]
    return struct.pack("<8I", *w)

data = open(sys.argv[1], "rb").read()
stack = []
total_chunks = 0
pos = 0
if not data:
    out = chunk_out(b"", 0)
else:
    while pos < len(data):
        chunk = data[pos:pos + 1024]
        pos += len(chunk)
        out = chunk_out(chunk, total_chunks)
        total_chunks += 1
        if pos < len(data):
            cv = compress(out[0], out[1], out[2], out[3], out[4])[:8]
            t = total_chunks
            while t & 1 == 0:
                cv = compress(*parent_out(stack.pop(), cv))[:8]
                t >>= 1
            stack.append(cv)
    while stack:
        cv = compress(out[0], out[1], out[2], out[3], out[4])[:8]
        out = parent_out(stack.pop(), cv)

print(root_bytes(out).hex())
PY
}

b3_string_hex() {
    local tmpf="${WORKDIR}/str_hash.tmp"
    printf '%s' "$1" > "${tmpf}"
    b3_file_hex "${tmpf}"
}

now_ms() {
    python3 -c 'import time; print(int(time.time() * 1000))'
}

append_log_record() {
    local step="$1"
    local world="$2"
    local cmd_str="$3"
    local exit_code="$4"
    local refusal_code="$5"
    local duration_ms="$6"
    local outputs_json="$7"
    local detail_json="$8"

    local argv_digest
    argv_digest="$(b3_string_hex "${cmd_str}")"

    python3 - "${SMOKE_LOG}" "${RUN_ID}" "${step}" "${world}" "${cmd_str}" \
        "${argv_digest}" "${exit_code}" "${refusal_code}" "${duration_ms}" \
        "${outputs_json}" "${detail_json}" <<'PY'
import json, pathlib, sys

(
    log_path, run_id, step, world, command, argv_digest,
    exit_code_s, refusal_code_s, duration_ms_s, outputs_s, detail_s
) = sys.argv[1:]

record = {
    "run_id": run_id,
    "step": step,
    "world": world,
    "command": command,
    "argv_digest": argv_digest,
    "exit_code": int(exit_code_s),
    "refusal_code": None if refusal_code_s == "" else refusal_code_s,
    "duration_ms": int(duration_ms_s),
    "output_digests": json.loads(outputs_s),
    "detail": json.loads(detail_s),
}
with pathlib.Path(log_path).open("a", encoding="utf-8") as fh:
    fh.write(json.dumps(record, sort_keys=True, separators=(",", ":")) + "\n")
PY
}

FIXTURE_DIGEST="$(b3_file_hex "${FIXTURE_ABS}")"
FAILURES=0

# Materialize fixture roster and 7 negative-control JSONL files into $WORKDIR.
ROSTER_FILE="${WORKDIR}/roster.json"
python3 - "${FIXTURE_ABS}" "${WORKDIR}" <<'PY'
import json, pathlib, sys

fixture = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
work = pathlib.Path(sys.argv[2])
(work / "roster.json").write_text(fixture["roster_jcs"] + "\n", encoding="utf-8")
for case in fixture["negative_controls"]:
    cid = case["id"]
    (work / f"neg_{cid}.jsonl").write_text("\n".join(case["lines"]) + "\n", encoding="utf-8")
PY

# ---------------------------------------------------------------------------
# Step 1: build — build fquarry-wire & bd017_steplog_cli (or verify BD017_CLI_BIN)
# ---------------------------------------------------------------------------
STEP1_OUT="${OUT_ROOT}/step1_build.log"
T0="$(now_ms)"
CLI_BIN=""
# BD017_TARGET_BIN=1 means the caller just built the example into the cargo target dir, e.g. with
# `xtask e2e-log script --package fquarry-wire --example bd017_steplog_cli -- tests/e2e/bd-017.sh`
# at an exact commit on an rch worker, where there is no `rch` to delegate the build to.
if [[ -z "${BD017_CLI_BIN:-}" && "${BD017_TARGET_BIN:-}" == "1" ]]; then
    BD017_CLI_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/debug/examples/bd017_steplog_cli"
fi
if [[ -n "${BD017_CLI_BIN:-}" ]]; then
    STEP1_CMD="check-executable ${BD017_CLI_BIN}"
    if [[ -x "${BD017_CLI_BIN}" ]]; then
        printf 'prebuilt executable verified: %s\n' "${BD017_CLI_BIN}" > "${STEP1_OUT}"
        STEP1_RC=0
        CLI_BIN="${BD017_CLI_BIN}"
    else
        printf 'prebuilt executable missing or not executable: %s\n' "${BD017_CLI_BIN}" > "${STEP1_OUT}"
        STEP1_RC=5
    fi
else
    STEP1_CMD="rch exec -- env CARGO_TARGET_DIR=${TARGET_DIR} cargo build -p fquarry-wire --example bd017_steplog_cli"
    set +e
    rch exec -- env CARGO_TARGET_DIR="${TARGET_DIR}" \
        cargo build -p fquarry-wire --example bd017_steplog_cli > "${STEP1_OUT}" 2>&1
    STEP1_RC=$?
    set -e
    CANDIDATE_BIN="${TARGET_DIR}/debug/examples/bd017_steplog_cli"
    if [[ "${STEP1_RC}" -eq 0 && -x "${CANDIDATE_BIN}" ]]; then
        CLI_BIN="${CANDIDATE_BIN}"
    fi
fi
T1="$(now_ms)"
STEP1_OUT_DIGEST="$(b3_file_hex "${STEP1_OUT}")"

append_log_record \
    "build" \
    "Reality" \
    "${STEP1_CMD}" \
    "${STEP1_RC}" \
    "" \
    "$((T1 - T0))" \
    "{\"build_log\":\"${STEP1_OUT_DIGEST}\"}" \
    "{\"inputs_digest\":\"${FIXTURE_DIGEST}\",\"expected_exit\":0,\"observed_exit\":${STEP1_RC},\"expected_defect\":null,\"observed_defect\":null,\"first_failing_seq\":null}"

if [[ "${STEP1_RC}" -ne 0 ]]; then
    echo "BD-017 step 1 (build) failed with exit ${STEP1_RC}" >&2
    exit 5
fi

if [[ -z "${CLI_BIN}" ]]; then
    echo "BD-017 step 1 built remotely without synced local binary; set BD017_CLI_BIN on the runner host" >&2
    exit 5
fi

# ---------------------------------------------------------------------------
# Step 2: write-valid — write the 4-step fixture log through the library CLI
# ---------------------------------------------------------------------------
VALID_LOG="${WORKDIR}/valid.jsonl"
STEP2_OUT="${OUT_ROOT}/step2_write_valid.json"
STEP2_CMD="bd017_steplog_cli begin+4xstep --roster roster.json --run-id bd-017-fixture-run-001"
T0="$(now_ms)"
set +e
python3 - "${CLI_BIN}" "${FIXTURE_ABS}" "${ROSTER_FILE}" "${VALID_LOG}" "${STEP2_OUT}" <<'PY'
import json, pathlib, subprocess, sys

cli_bin, fixture_path, roster_path, valid_log_path, out_path = sys.argv[1:6]
fixture = json.loads(pathlib.Path(fixture_path).read_text(encoding="utf-8"))
run_id = fixture["run_id"]

events = []
r = subprocess.run(
    [cli_bin, "begin", "--log", valid_log_path, "--roster", roster_path, "--run-id", run_id],
    capture_output=True, text=True
)
if r.returncode != 0:
    pathlib.Path(out_path).write_text(r.stdout + r.stderr, encoding="utf-8")
    sys.exit(r.returncode)
events.append(json.loads(r.stdout))

for rec in fixture["valid_records"]:
    cmd = [
        cli_bin, "step",
        "--log", valid_log_path,
        "--roster", roster_path,
        "--run-id", run_id,
        "--step", rec["step"],
        "--world", rec["world"],
        "--command", rec["command"],
        "--argv-digest", rec["argv_digest"],
        "--exit-code", str(rec["exit_code"]),
        "--duration-ms", str(rec["duration_ms"]),
        "--output-digests-json", json.dumps(rec["output_digests"], sort_keys=True, separators=(",", ":")),
        "--detail-json", json.dumps(rec["detail"], sort_keys=True, separators=(",", ":")),
    ]
    if rec["refusal_code"] is not None:
        cmd.extend(["--refusal-code", rec["refusal_code"]])
    sr = subprocess.run(cmd, capture_output=True, text=True)
    if sr.returncode != 0:
        pathlib.Path(out_path).write_text(sr.stdout + sr.stderr, encoding="utf-8")
        sys.exit(sr.returncode)
    events.append(json.loads(sr.stdout))

pathlib.Path(out_path).write_text(
    json.dumps({"steps_written": len(fixture["valid_records"]), "events": events}, sort_keys=True, separators=(",", ":")) + "\n",
    encoding="utf-8",
)
PY
STEP2_RC=$?
set -e
T1="$(now_ms)"
# A program that wrote nothing leaves an empty file, so the step is recorded as failed and the script ends with 8.
touch "${STEP2_OUT}" "${VALID_LOG}"
STEP2_OUT_DIGEST="$(b3_file_hex "${STEP2_OUT}")"
VALID_LOG_DIGEST="$(b3_file_hex "${VALID_LOG}")"

if [[ "${STEP2_RC}" -ne 0 ]]; then
    FAILURES=$((FAILURES + 1))
fi

append_log_record \
    "write-valid" \
    "Reality" \
    "${STEP2_CMD}" \
    "${STEP2_RC}" \
    "" \
    "$((T1 - T0))" \
    "{\"stdout\":\"${STEP2_OUT_DIGEST}\",\"valid_log\":\"${VALID_LOG_DIGEST}\"}" \
    "{\"inputs_digest\":\"${FIXTURE_DIGEST}\",\"expected_exit\":0,\"observed_exit\":${STEP2_RC},\"expected_defect\":null,\"observed_defect\":null,\"first_failing_seq\":null}"

# Helper for steps 3..=10 (check-valid + 7 negative controls)
run_check_step() {
    local step_name="$1"
    local log_file="$2"
    local expected_exit="$3"
    local expected_defect="$4"
    local expected_seq="$5"
    local step_idx="$6"

    local out_file="${OUT_ROOT}/step${step_idx}_${step_name}.json"
    local cmd_str="bd017_steplog_cli check ${step_name}.jsonl --roster roster.json"
    local inputs_digest
    inputs_digest="$(b3_file_hex "${log_file}")"

    local t0 t1 rc out_digest
    t0="$(now_ms)"
    set +e
    "${CLI_BIN}" check "${log_file}" --roster "${ROSTER_FILE}" > "${out_file}"
    rc=$?
    set -e
    t1="$(now_ms)"
    out_digest="$(b3_file_hex "${out_file}")"

    local check_meta
    check_meta="$(python3 - "${inputs_digest}" "${expected_exit}" "${rc}" "${expected_defect}" "${expected_seq}" "${out_file}" <<'PY'
import json, pathlib, sys

inputs_digest, exp_exit_s, obs_exit_s, exp_defect, exp_seq, out_path = sys.argv[1:7]
exp_exit = int(exp_exit_s)
obs_exit = int(obs_exit_s)
raw = pathlib.Path(out_path).read_text(encoding="utf-8").strip()
payload = None
if raw:
    try:
        payload = json.loads(raw)
    except json.JSONDecodeError:
        payload = {"raw_stdout": raw}

obs_defect = payload.get("kind") if isinstance(payload, dict) else None
obs_seq = payload.get("first_failing_seq") if isinstance(payload, dict) else None
obs_refusal = payload.get("refusal_code") if isinstance(payload, dict) else None

exp_def_val = None if exp_defect == "" else exp_defect
exp_seq_val = None if exp_seq == "" else exp_seq

mismatches = []
if obs_exit != exp_exit:
    mismatches.append(f"exit mismatch: expected {exp_exit}, got {obs_exit}")
if obs_defect != exp_def_val:
    mismatches.append(f"defect mismatch: expected {exp_def_val!r}, got {obs_defect!r}")
if obs_seq != exp_seq_val:
    mismatches.append(f"first_failing_seq mismatch: expected {exp_seq_val!r}, got {obs_seq!r}")

detail = {
    "inputs_digest": inputs_digest,
    "expected_exit": exp_exit,
    "observed_exit": obs_exit,
    "expected_defect": exp_def_val,
    "observed_defect": obs_defect,
    "first_failing_seq": obs_seq,
    "mismatches": mismatches,
    "checker_output": payload,
}
print(json.dumps({
    "ok": len(mismatches) == 0,
    "refusal_code": "" if obs_refusal is None else obs_refusal,
    "detail": detail,
}, sort_keys=True, separators=(",", ":")))
PY
)"

    local step_ok refusal_code detail_json
    step_ok="$(printf '%s' "${check_meta}" | jq -r '.ok')"
    refusal_code="$(printf '%s' "${check_meta}" | jq -r '.refusal_code')"
    detail_json="$(printf '%s' "${check_meta}" | jq -c '.detail')"

    append_log_record \
        "${step_name}" \
        "Reality" \
        "${cmd_str}" \
        "${rc}" \
        "${refusal_code}" \
        "$((t1 - t0))" \
        "{\"stdout\":\"${out_digest}\"}" \
        "${detail_json}"

    if [[ "${step_ok}" != "true" ]]; then
        echo "BD-017 step ${step_idx} (${step_name}) mismatch: ${detail_json}" >&2
        FAILURES=$((FAILURES + 1))
    fi
}

# Steps 3..=10 in exact BD-017 preregistered order
run_check_step "check-valid"                "${VALID_LOG}"                               0 ""                     ""  3
run_check_step "neg-gap"                    "${WORKDIR}/neg_gap.jsonl"                   8 "Gap"                  "2" 4
run_check_step "neg-reorder"                "${WORKDIR}/neg_reorder.jsonl"               8 "Reorder"              "1" 5
run_check_step "neg-duplicate"              "${WORKDIR}/neg_duplicate.jsonl"             8 "Duplicate"            "2" 6
run_check_step "neg-broken-link"            "${WORKDIR}/neg_broken-link.jsonl"           8 "BrokenLink"           "2" 7
run_check_step "neg-truncated"              "${WORKDIR}/neg_truncated.jsonl"             8 "Truncated"            "3" 8
run_check_step "neg-extra-step"             "${WORKDIR}/neg_extra-step.jsonl"            8 "ExtraStep"            "4" 9
run_check_step "neg-non-canonical-encoding" "${WORKDIR}/neg_non-canonical-encoding.jsonl" 8 "NonCanonicalEncoding" "1" 10

if [[ "${FAILURES}" -ne 0 ]]; then
    echo "BD-017 smoke log recorded ${FAILURES} failing step(s): ${SMOKE_LOG}" >&2
    exit 8
fi

echo "BD-017 smoke log written to ${SMOKE_LOG} (10 steps, 0 failures, valid_log_digest=${VALID_LOG_DIGEST})"
# Echo the log itself so a run on an rch worker still returns the evidence.
echo "BD-017 smoke log $(wc -c < "${SMOKE_LOG}" | tr -d ' ') bytes, blake3 $(b3_file_hex "${SMOKE_LOG}"):"
cat "${SMOKE_LOG}"
