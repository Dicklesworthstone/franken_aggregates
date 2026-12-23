#!/usr/bin/env bash
# BD-003 standalone e2e smoke log script (WP-02, plan §12.4–§12.6, §40.3, §47).
#
# Writes a preregistered standalone JSONL smoke log with the §40.3 snake_case
# fields (`run_id`, `step`, `world`, `command`, `argv_digest`, `exit_code`,
# `refusal_code`, `duration_ms`, `output_digests`, `detail`), one record per
# step, without the BD-017 library (BD-003 precedes BD-017 and BD-013).
#
# Steps, in exact order:
#   1. build             — build fquarry-wire (and bd003_fixture_cli example)
#   2. exit-classes      — emit the nine example envelopes (exits 0 and 2..=9)
#   3. decode            — decode each of the nine envelopes with reference decoder
#   4. flag-mutations    — reject 6/6 NoClaimFlags true mutations (FQUARRY-REF-491, exit 8)
#   5. malformed         — reject 3/3 malformed envelopes: exit 1, duplicate flags, status/exit mismatch
#   6. round-trips       — verify 3/3 exact round-trips (2^53+1, i128::MIN, 1/u128::MAX)
#   7. decoder-negatives — reject 14/14 invalid exact-number/ratio inputs (FQUARRY-REF-491, exit 8)
#   8. strict-json       — verify strict-JSON negative controls, JCS invariance, Unicode distinctness, budgets
#   9. signed-bytes      — record canonical JCS and preimage BLAKE3-256 digests of the 6 parity values
#
# Each record also carries `inputs_digest` (BLAKE3-256 of bd003_fixtures.json),
# `expected_exit`, `observed_exit`, and `FQUARRY-REF-491` where rejections are expected. The
# record's `refusal_code` is the code the decoder returned, as the example printed it; a step
# whose observed code differs from the expected one fails with exit 8.
#
# Note: This producer smoke log earns NO early GATE-SURF-02 Pass verdict; BD-068
# independently verifies it at M0 receipt collection (ADR-VERIFY-05, ADJ-R1-3).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${REPO_ROOT}" || exit 1

FIXTURE_REL="crates/fquarry-wire/tests/fixtures/bd003_fixtures.json"
FIXTURE_ABS="${REPO_ROOT}/${FIXTURE_REL}"

RUN_ID="${BD003_RUN_ID:-bd-003-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD003_OUT_DIR:-${REPO_ROOT}/runs/bd-003/${RUN_ID}}"
SMOKE_LOG="${BD003_SMOKE_LOG:-${OUT_ROOT}/smoke_log.jsonl}"
TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd003"

mkdir -p "${OUT_ROOT}"

# BLAKE3-256 via the b3sum CLI, or the pure-Python reference where a runner lacks it.
if command -v b3sum >/dev/null 2>&1; then
    B3SUM=(b3sum)
else
    B3SUM=(python3 -I "${REPO_ROOT}/tests/e2e/lib/b3sum.py")
fi

b3_bytes_hex() {
    "${B3SUM[@]}" --no-names
}

b3_file_hex() {
    "${B3SUM[@]}" --no-names "$1"
}

now_ms() {
    python3 -c 'import time; print(int(time.time() * 1000))'
}

# Resolve CLI invocation: caller may provide prebuilt BD003_CLI_BIN; otherwise
# delegates to rch (never raw local cargo). Always passes repo-relative paths
# so local and remote rch workers resolve identical fixture paths.
# BD003_TARGET_BIN=1 means the caller just built the example into the cargo target dir
# (e.g. `xtask e2e-log script --package fquarry-wire --example bd003_fixture_cli -- tests/e2e/bd-003.sh`
# at an exact commit on an rch worker, where no `rch` exists to delegate to).
if [[ -z "${BD003_CLI_BIN:-}" && "${BD003_TARGET_BIN:-}" == "1" ]]; then
    BD003_CLI_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/debug/examples/bd003_fixture_cli"
fi
run_fixture_cli() {
    if [[ -n "${BD003_CLI_BIN:-}" ]]; then
        "${BD003_CLI_BIN}" "$@"
    else
        rch exec -- env CARGO_TARGET_DIR="${TARGET_DIR}" \
            cargo run --quiet -p fquarry-wire --example bd003_fixture_cli -- "$@"
    fi
}

INPUTS_DIGEST="$(b3_file_hex "${FIXTURE_ABS}")"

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
    argv_digest="$(printf '%s' "${cmd_str}" | b3_bytes_hex)"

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

# ---------------------------------------------------------------------------
# Step 1: build — build fquarry-wire & bd003_fixture_cli example
# ---------------------------------------------------------------------------
STEP1_OUT="${OUT_ROOT}/step1_build.log"
T0="$(now_ms)"
if [[ -n "${BD003_CLI_BIN:-}" ]]; then
    STEP1_CMD="check-executable ${BD003_CLI_BIN}"
    if [[ -x "${BD003_CLI_BIN}" ]]; then
        printf 'prebuilt executable verified: %s\n' "${BD003_CLI_BIN}" > "${STEP1_OUT}"
        STEP1_RC=0
    else
        printf 'prebuilt executable missing or not executable: %s\n' "${BD003_CLI_BIN}" > "${STEP1_OUT}"
        STEP1_RC=5
    fi
else
    STEP1_CMD="rch exec -- env CARGO_TARGET_DIR=${TARGET_DIR} cargo build -p fquarry-wire --example bd003_fixture_cli"
    set +e
    rch exec -- env CARGO_TARGET_DIR="${TARGET_DIR}" \
        cargo build -p fquarry-wire --example bd003_fixture_cli > "${STEP1_OUT}" 2>&1
    STEP1_RC=$?
    set -e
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
    "{\"inputs_digest\":\"${INPUTS_DIGEST}\",\"expected_exit\":0,\"observed_exit\":${STEP1_RC}}"

if [[ "${STEP1_RC}" -ne 0 ]]; then
    echo "BD-003 step 1 (build) failed with exit ${STEP1_RC}" >&2
    exit "${STEP1_RC}"
fi

# Helper to run CLI steps 2..=9 cleanly and log every §40.3 + BD-003 field.
run_logged_step() {
    local step_name="$1"
    local expected_refusal="$2"
    local step_idx="$3"
    local out_file="${OUT_ROOT}/step${step_idx}_${step_name}.json"
    local cmd_str="bd003_fixture_cli ${FIXTURE_REL} ${step_name}"

    local t0 t1 rc out_digest outputs_json detail_json
    t0="$(now_ms)"
    set +e
    run_fixture_cli "${FIXTURE_REL}" "${step_name}" > "${out_file}"
    rc=$?
    set -e
    t1="$(now_ms)"
    out_digest="$(b3_file_hex "${out_file}")"

    if [[ "${step_name}" == "exit-classes" && "${rc}" -eq 0 ]]; then
        local envs_jsonl="${OUT_ROOT}/envelopes.jsonl"
        python3 -I -c 'import json, sys; [print(l) for l in json.load(open(sys.argv[1]))["emitted_jcs_lines"]]' \
            "${out_file}" > "${envs_jsonl}"
        local envs_digest
        envs_digest="$(b3_file_hex "${envs_jsonl}")"
        outputs_json="{\"envelopes_jsonl\":\"${envs_digest}\",\"stdout\":\"${out_digest}\"}"
    elif [[ "${step_name}" == "signed-bytes" && "${rc}" -eq 0 ]]; then
        outputs_json="$(python3 - "${out_digest}" "${out_file}" <<'PY'
import json, pathlib, sys

out_digest, out_path = sys.argv[1:]
payload = json.loads(pathlib.Path(out_path).read_text(encoding="utf-8"))
out = {"stdout": out_digest}
for k, v in sorted(payload.get("jcs_blake3_digests", {}).items()):
    out[f"jcs:{k}"] = v
for k, v in sorted(payload.get("preimage_blake3_digests", {}).items()):
    out[f"preimage:{k}"] = v
print(json.dumps(out, sort_keys=True, separators=(",", ":")))
PY
)"
    else
        outputs_json="{\"stdout\":\"${out_digest}\"}"
    fi

    local observed_refusal=""
    if [[ "${rc}" -eq 0 ]]; then
        observed_refusal="$(jq -r '.refusal_codes // [] | join(",")' "${out_file}")"
    fi

    detail_json="$(python3 - "${INPUTS_DIGEST}" "${rc}" "${expected_refusal}" "${out_file}" <<'PY'
import json, pathlib, sys

inputs_digest, observed_s, expected_refusal, out_path = sys.argv[1:]
observed = int(observed_s)
payload = None
raw = pathlib.Path(out_path).read_text(encoding="utf-8").strip()
if raw:
    try:
        payload = json.loads(raw)
    except json.JSONDecodeError:
        payload = {"raw_stdout": raw}

detail = {
    "inputs_digest": inputs_digest,
    "expected_exit": 0,
    "observed_exit": observed,
    "expected_rejection_exit": None if expected_refusal == "" else 8,
    "expected_rejection_refusal": None if expected_refusal == "" else expected_refusal,
    "step_output": payload,
}
print(json.dumps(detail, sort_keys=True, separators=(",", ":")))
PY
)"

    append_log_record \
        "${step_name}" \
        "Reality" \
        "${cmd_str}" \
        "${rc}" \
        "${observed_refusal}" \
        "$((t1 - t0))" \
        "${outputs_json}" \
        "${detail_json}"

    if [[ "${rc}" -ne 0 ]]; then
        echo "BD-003 step ${step_idx} (${step_name}) failed with exit ${rc}" >&2
        exit "${rc}"
    fi
    if [[ "${observed_refusal}" != "${expected_refusal}" ]]; then
        echo "BD-003 step ${step_idx} (${step_name}): refusal '${observed_refusal}', not '${expected_refusal}'" >&2
        exit 8
    fi
}

# Steps 2..=9 in exact BD-003 preregistered order
run_logged_step "exit-classes"      ""                2
run_logged_step "decode"            ""                3
run_logged_step "flag-mutations"    "FQUARRY-REF-491" 4
run_logged_step "malformed"         "FQUARRY-REF-491" 5
run_logged_step "round-trips"       ""                6
run_logged_step "decoder-negatives" "FQUARRY-REF-491" 7
run_logged_step "strict-json"       "FQUARRY-REF-491" 8
run_logged_step "signed-bytes"      ""                9

echo "BD-003 smoke log written to ${SMOKE_LOG} (9 steps, inputs_digest=${INPUTS_DIGEST})"
# Echo the log itself so a remote run (rch worker, temp dir) still returns the evidence.
echo "BD-003 smoke log $(wc -c < "${SMOKE_LOG}" | tr -d ' ') bytes, blake3 $(b3_file_hex "${SMOKE_LOG}"):"
cat "${SMOKE_LOG}"
