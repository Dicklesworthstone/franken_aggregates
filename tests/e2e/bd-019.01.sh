#!/usr/bin/env bash
# BD-019.01 logged end-to-end script (GATE-LIC-01: resolved LICENSE bytes, FMT-RIDER-1,
# G-LIC-RIDER, OPEN-LIC-1 fail-closed default, F.1 single-field mutations, FA withdrawal).
#
# Writes one hash-linked §40.3 JSONL record per step through the BD-017 logging library
# (`xtask e2e-log begin|step|check`); any missing or reordered step fails verification with exit 8.
#
# Honesty & owner-gated boundaries:
# - Never fabricates an owner review signature or licensor OPEN-LIC-1 grant.
# - `admit:*` positive-path checks use `--ephemeral-test-key` strictly in-memory for test
#   verification while `pending-owner-review` proves the real registry fails closed (REF-269, exit 7).
# - Independent verification (`fquarry-verify bundle --trust <root-ref> <bundle>`) runs when
#   `--verify-bin` and `--trust` are supplied (once BD-013 exists); otherwise the script records
#   `PassSelfVerified` offline step-log check only and never claims independent `Pass`.
#
# Usage:
#   tests/e2e/bd-019.01.sh --xtask-bin <path/to/xtask> [--log <path/to/bd-019.01.jsonl>]
#                          [--bundle-out <path/to/bundle.json>]
#                          [--fquarry-bin <path/to/fquarry>]
#                          [--verify-bin <path/to/fquarry-verify> --trust <root-ref>]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

XTASK_BIN="${FQUARRY_XTASK_BIN:-}"
FQUARRY_BIN="${FQUARRY_CLI_BIN:-}"
VERIFY_BIN="${FQUARRY_VERIFY_BIN:-}"
TRUST_ROOT_REF=""
LOG_PATH=""
BUNDLE_OUT=""
RUN_ID="bd-019.01-$(date -u +%Y%m%dT%H%M%SZ)-$$"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --xtask-bin)
            XTASK_BIN="$2"
            shift 2
            ;;
        --fquarry-bin)
            FQUARRY_BIN="$2"
            shift 2
            ;;
        --verify-bin)
            VERIFY_BIN="$2"
            shift 2
            ;;
        --trust)
            TRUST_ROOT_REF="$2"
            shift 2
            ;;
        --log)
            LOG_PATH="$2"
            shift 2
            ;;
        --bundle-out)
            BUNDLE_OUT="$2"
            shift 2
            ;;
        -h|--help)
            sed -n '1,24p' "$0"
            exit 0
            ;;
        *)
            echo "Unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

if [[ -z "${XTASK_BIN}" ]]; then
    if command -v xtask >/dev/null 2>&1; then
        XTASK_BIN="$(command -v xtask)"
    else
        echo "ERROR: xtask binary not provided (--xtask-bin <path> or FQUARRY_XTASK_BIN)." >&2
        exit 2
    fi
fi

if [[ ! -x "${XTASK_BIN}" ]]; then
    echo "ERROR: xtask binary is not executable: ${XTASK_BIN}" >&2
    exit 2
fi

REGISTRY_PATH="${REPO_ROOT}/registries/rider_dispositions.toml"
LICENSE_PATH="${REPO_ROOT}/LICENSE"
STACK_LOCK_PATH="${REPO_ROOT}/franken-stack.lock"

for req_file in "${REGISTRY_PATH}" "${LICENSE_PATH}" "${STACK_LOCK_PATH}"; do
    if [[ ! -f "${req_file}" ]]; then
        echo "ERROR: missing required repository input: ${req_file}" >&2
        exit 5
    fi
done

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd01901-XXXXXX")"
cleanup() {
    rm -rf "${WORK_DIR}"
}
trap cleanup EXIT

if [[ -z "${LOG_PATH}" ]]; then
    LOG_PATH="${WORK_DIR}/bd-019.01.jsonl"
fi
if [[ -z "${BUNDLE_OUT}" ]]; then
    BUNDLE_OUT="${WORK_DIR}/gate_lic_01_bundle.json"
fi
PRE_BUNDLE_LOG="${BUNDLE_OUT%.json}.pre_bundle_steplog.jsonl"
mkdir -p "$(dirname "${LOG_PATH}")" "$(dirname "${BUNDLE_OUT}")"

ROSTER_JSON="${WORK_DIR}/step_roster.json"
PRE_BUNDLE_ROSTER_JSON="${WORK_DIR}/pre_bundle_step_roster.json"

M0_WORKFLOWS=(
    "m0.main_build"
    "m0.ingest_closure"
    "m0.oracle_closure"
    "m0.frankensim_lifts"
    "m0.fa_subprocess_fixtures"
    "m0.local_deterministic_eval"
)

# Pairs of "<slug>:<expected_refusal_reason>" for all 13 F.1 single-field mutations.
MUTATION_SPECS=(
    "workflow:workflow_mismatch"
    "resolved-dependency-manifest:dependency_manifest_mismatch"
    "actor:actors_mismatch"
    "beneficiary:beneficiaries_mismatch"
    "access-plan:access_plan_mismatch"
    "artifact-allowlist:artifact_allowlist_mismatch"
    "validity-expired:outside_validity_window"
    "validity-not-yet-valid:outside_validity_window"
    "revocation-epoch:revocation_epoch_mismatch"
    "licensor-permission:unverified_licensor_permission"
    "review-signature:invalid_review_signature"
    "untrusted-review-key:untrusted_review_key"
    "license-single-byte:dependency_manifest_mismatch"
)

B3SUM_BIN=""
if command -v b3sum >/dev/null 2>&1; then
    B3SUM_BIN="$(command -v b3sum)"
fi

# Compute BLAKE3 inputs_digest (via b3sum if installed, else xtask check-rider blake3) and pinned
# LICENSE SHA-256 + BLAKE3 digest set.
LICENSE_SHA256="$(python3 -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "${LICENSE_PATH}")"
if [[ -n "${B3SUM_BIN}" ]]; then
    LICENSE_BLAKE3="$("${B3SUM_BIN}" --no-names "${LICENSE_PATH}")"
    INPUTS_DIGEST="$(cat "${REGISTRY_PATH}" "${STACK_LOCK_PATH}" "${LICENSE_PATH}" | "${B3SUM_BIN}" --no-names -)"
else
    LICENSE_BLAKE3="$("${XTASK_BIN}" check-rider blake3 --file "${LICENSE_PATH}")"
    INPUTS_DIGEST="$(cat "${REGISTRY_PATH}" "${STACK_LOCK_PATH}" "${LICENSE_PATH}" | "${XTASK_BIN}" check-rider blake3 --stdin)"
fi
LICENSE_DIGEST_SET_JSON="{\"suite_rider_license_sha256\":\"${LICENSE_SHA256}\",\"suite_rider_license_blake3\":\"${LICENSE_BLAKE3}\"}"

# Build both the full 35-step BD-017 StepRoster JSON (`fquarry.step_roster.v1`) and the exact
# 33-step pre-bundle roster used to check the immutable pre-bundle log hashed into the bundle.
python3 - "${ROSTER_JSON}" "${PRE_BUNDLE_ROSTER_JSON}" <<'PYEOF'
import json, sys

req_detail = ["inputs_digest", "workflow_id", "license_digest_set", "receipt_id"]
admit_detail = req_detail + ["trust_class", "eligible_for_production_evidence"]
pre_bundle_steps = [
    "resolve",
    "rider-status",
    "pending-owner-review",
    "reject-test-trust-root-admit",
    "reject-test-trust-root-status",
    "test-trust-root-rejected",
    "admit:m0.main_build",
    "admit:m0.ingest_closure",
    "admit:m0.oracle_closure",
    "admit:m0.frankensim_lifts",
    "admit:m0.fa_subprocess_fixtures",
    "admit:m0.local_deterministic_eval",
    "restricted-party",
    "remedy-rider-status",
    "subprocess-wrap",
    "http-wrap",
    "empty-distribution-targets",
    "spdx-spoof-e261-e579",
    "short-commit-prefixes",
    "fa-withdrawal",
    "mutate-workflow",
    "mutate-resolved-dependency-manifest",
    "mutate-actor",
    "mutate-beneficiary",
    "mutate-access-plan",
    "mutate-artifact-allowlist",
    "mutate-validity-expired",
    "mutate-validity-not-yet-valid",
    "mutate-revocation-epoch",
    "mutate-licensor-permission",
    "mutate-review-signature",
    "mutate-untrusted-review-key",
    "mutate-license-single-byte",
]
full_steps = pre_bundle_steps + ["bundle", "verify"]

def make_roster(roster_id, steps):
    return {
        "schema": "fquarry.step_roster.v1",
        "roster_id": roster_id,
        "steps": [
            {
                "step": s,
                "world": "Reality",
                "required_detail_fields": admit_detail if s.startswith("admit:") else req_detail,
            }
            for s in steps
        ],
    }

with open(sys.argv[1], "w", encoding="utf-8") as f:
    json.dump(make_roster("bd-019.01-gate-lic-01", full_steps), f, indent=2, sort_keys=True)
with open(sys.argv[2], "w", encoding="utf-8") as f:
    json.dump(make_roster("bd-019.01-gate-lic-01-pre-bundle", pre_bundle_steps), f, indent=2, sort_keys=True)
PYEOF

# Initialize both the full 35-step BD-017 step log and the immutable 33-step pre-bundle
# execution log (each bound to its own preregistered StepRoster genesis_prev).
EXEC_RUN_ID="${RUN_ID}-exec"
"${XTASK_BIN}" e2e-log begin --log "${LOG_PATH}" --roster "${ROSTER_JSON}" --run-id "${RUN_ID}" >/dev/null
"${XTASK_BIN}" e2e-log begin --log "${PRE_BUNDLE_LOG}" --roster "${PRE_BUNDLE_ROSTER_JSON}" --run-id "${EXEC_RUN_ID}" >/dev/null

# Helper: run one step, assert expected exit, refusal code, refusal reason, and control pass flag,
# and log BLAKE3 digests via `xtask e2e-log step`.
run_logged_step() {
    local step_name="$1"
    local expected_exit="$2"
    local expected_refusal="$3"
    local expected_reason="$4"
    local workflow_id="$5"
    shift 5

    local out_file="${WORK_DIR}/step_stdout.json"
    local err_file="${WORK_DIR}/step_stderr.txt"
    local t0 t1 dur_ms actual_exit

    t0="$(python3 -c 'import time; print(time.monotonic_ns() // 1_000_000)')"
    set +e
    "$@" >"${out_file}" 2>"${err_file}"
    actual_exit=$?
    set -e
    t1="$(python3 -c 'import time; print(time.monotonic_ns() // 1_000_000)')"
    dur_ms=$((t1 - t0))
    if (( dur_ms < 0 )); then
        dur_ms=0
    fi

    if [[ "${actual_exit}" -eq 1 ]]; then
        echo "STEP FAILED [${step_name}]: command exited with unassigned exit code 1" >&2
        cat "${out_file}" >&2
        cat "${err_file}" >&2
        exit 8
    fi

    local meta_json
    meta_json="$(python3 - "${out_file}" "${err_file}" "${INPUTS_DIGEST}" "${workflow_id}" "${LICENSE_DIGEST_SET_JSON}" "${B3SUM_BIN}" "${XTASK_BIN}" "$@" <<'PYEOF'
import json, subprocess, sys

out_file, err_file, inputs_digest, workflow_id, lic_set_json, b3sum_bin, xtask_bin, *argv = sys.argv[1:]
out_bytes = open(out_file, "rb").read()
err_bytes = open(err_file, "rb").read()

def b3_bytes(data: bytes) -> str:
    if b3sum_bin:
        p = subprocess.run([b3sum_bin, "--no-names", "-"], input=data, capture_output=True, check=True)
    else:
        p = subprocess.run([xtask_bin, "check-rider", "blake3", "--stdin"], input=data, capture_output=True, check=True)
    return p.stdout.decode("utf-8").strip()

parsed = {}
try:
    parsed = json.loads(out_bytes.decode("utf-8"))
except Exception:
    parsed = {}

refusal_code = parsed.get("refusal_code")
refusal_reason = parsed.get("reason") or parsed.get("refusal_reason")
is_control = parsed.get("control_id") is not None
control_passed = parsed.get("passed")
as_of = parsed.get("as_of") if isinstance(parsed.get("as_of"), dict) else {}
receipt_id = (
    parsed.get("receipt_digest")
    or parsed.get("bundle_digest")
    or parsed.get("registry_digest")
    or parsed.get("control_id")
    or as_of.get("cut_id")
    or parsed.get("build")
    or "none"
)
effective_inputs_digest = parsed.get("resolved_dependency_manifest") or inputs_digest
license_digest_set = json.loads(lic_set_json)
if isinstance(parsed.get("license_sha256_digests"), list):
    license_digest_set = {
        k: v
        for item in parsed["license_sha256_digests"]
        if isinstance(item, list) and len(item) == 2
        for k, v in [(str(item[0]), str(item[1]))]
    }
stdout_dig = b3_bytes(out_bytes)
stderr_dig = b3_bytes(err_bytes)
argv_dig = b3_bytes(json.dumps(argv, separators=(",", ":")).encode("utf-8"))

detail = {
    "inputs_digest": str(effective_inputs_digest),
    "workflow_id": workflow_id,
    "license_digest_set": license_digest_set,
    "receipt_id": str(receipt_id),
}
trust_class = parsed.get("trust_class")
eligible_prod = parsed.get("eligible_for_production_evidence")
producer_verdict = parsed.get("producer_verdict")
uses_ephemeral = "--ephemeral-test-key" in argv
if uses_ephemeral or trust_class is not None:
    detail["trust_class"] = str(trust_class) if trust_class is not None else "missing"
    detail["eligible_for_production_evidence"] = bool(eligible_prod) if isinstance(eligible_prod, bool) else False
print(json.dumps({
    "refusal_code": refusal_code or "NONE",
    "refusal_reason": refusal_reason or "NONE",
    "is_control": "true" if is_control else "false",
    "control_passed": "true" if control_passed is True else ("false" if control_passed is False else "NONE"),
    "trust_class": str(trust_class) if trust_class is not None else "NONE",
    "eligible_for_production_evidence": "true" if eligible_prod is True else ("false" if eligible_prod is False else "NONE"),
    "producer_verdict": str(producer_verdict) if producer_verdict is not None else "NONE",
    "uses_ephemeral": "true" if uses_ephemeral else "false",
    "stdout_blake3": stdout_dig,
    "stderr_blake3": stderr_dig,
    "argv_digest": argv_dig,
    "command": " ".join(argv),
    "detail_json": json.dumps(detail, sort_keys=True, separators=(",", ":")),
}))
PYEOF
)"

    local observed_refusal observed_reason is_control control_passed observed_trust observed_eligible observed_verdict uses_ephemeral stdout_dig stderr_dig argv_dig cmd_str detail_json
    observed_refusal="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["refusal_code"])' "${meta_json}")"
    observed_reason="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["refusal_reason"])' "${meta_json}")"
    is_control="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["is_control"])' "${meta_json}")"
    control_passed="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["control_passed"])' "${meta_json}")"
    observed_trust="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["trust_class"])' "${meta_json}")"
    observed_eligible="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["eligible_for_production_evidence"])' "${meta_json}")"
    observed_verdict="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["producer_verdict"])' "${meta_json}")"
    uses_ephemeral="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["uses_ephemeral"])' "${meta_json}")"
    stdout_dig="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["stdout_blake3"])' "${meta_json}")"
    stderr_dig="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["stderr_blake3"])' "${meta_json}")"
    argv_dig="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["argv_digest"])' "${meta_json}")"
    cmd_str="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["command"])' "${meta_json}")"
    detail_json="$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["detail_json"])' "${meta_json}")"

    local log_args=(
        e2e-log step
        --log "${LOG_PATH}"
        --roster "${ROSTER_JSON}"
        --run-id "${RUN_ID}"
        --step "${step_name}"
        --world Reality
        --command "${cmd_str}"
        --argv-digest "${argv_dig}"
        --exit-code "${actual_exit}"
        --duration-ms "${dur_ms}"
        --output-digest "stdout=${stdout_dig}"
        --output-digest "stderr=${stderr_dig}"
        --detail-json "${detail_json}"
    )
    if [[ "${observed_refusal}" != "NONE" ]]; then
        log_args+=(--refusal-code "${observed_refusal}")
    fi
    "${XTASK_BIN}" "${log_args[@]}" >/dev/null

    if [[ "${step_name}" != "bundle" && "${step_name}" != "verify" ]]; then
        local pre_log_args=(
            e2e-log step
            --log "${PRE_BUNDLE_LOG}"
            --roster "${PRE_BUNDLE_ROSTER_JSON}"
            --run-id "${EXEC_RUN_ID}"
            --step "${step_name}"
            --world Reality
            --command "${cmd_str}"
            --argv-digest "${argv_dig}"
            --exit-code "${actual_exit}"
            --duration-ms "${dur_ms}"
            --output-digest "stdout=${stdout_dig}"
            --output-digest "stderr=${stderr_dig}"
            --detail-json "${detail_json}"
        )
        if [[ "${observed_refusal}" != "NONE" ]]; then
            pre_log_args+=(--refusal-code "${observed_refusal}")
        fi
        "${XTASK_BIN}" "${pre_log_args[@]}" >/dev/null
    fi

    if [[ "${actual_exit}" -ne "${expected_exit}" ]]; then
        echo "STEP FAILED [${step_name}]: expected exit ${expected_exit}, got ${actual_exit}" >&2
        cat "${out_file}" >&2
        cat "${err_file}" >&2
        exit 8
    fi
    if [[ "${expected_refusal}" != "NONE" && "${observed_refusal}" != "${expected_refusal}" ]]; then
        echo "STEP FAILED [${step_name}]: expected refusal ${expected_refusal}, got ${observed_refusal}" >&2
        cat "${out_file}" >&2
        cat "${err_file}" >&2
        exit 8
    fi
    if [[ "${expected_reason}" != "NONE" && "${observed_reason}" != "${expected_reason}" ]]; then
        echo "STEP FAILED [${step_name}]: expected refusal reason ${expected_reason}, got ${observed_reason}" >&2
        cat "${out_file}" >&2
        cat "${err_file}" >&2
        exit 8
    fi
    if [[ "${is_control}" == "true" && "${control_passed}" != "true" ]]; then
        echo "STEP FAILED [${step_name}]: control result reported passed=${control_passed}" >&2
        cat "${out_file}" >&2
        cat "${err_file}" >&2
        exit 8
    fi
    if [[ "${uses_ephemeral}" == "true" ]]; then
        if [[ "${observed_trust}" != "ephemeral_test_only" || "${observed_eligible}" != "false" || "${observed_verdict}" != "TestOnlyNotProductionEvidence" ]]; then
            echo "STEP FAILED [${step_name}]: --ephemeral-test-key MUST record trust_class=ephemeral_test_only, eligible_for_production_evidence=false, producer_verdict=TestOnlyNotProductionEvidence (got trust=${observed_trust}, eligible=${observed_eligible}, verdict=${observed_verdict})" >&2
            cat "${out_file}" >&2
            exit 8
        fi
    fi
}

# Step 1: resolve closure and per-target LICENSE digests against franken-stack.lock.
run_logged_step "resolve" 0 "NONE" "NONE" "all-m0-workflows" \
    "${XTASK_BIN}" check-rider resolve \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --stack-lock "${STACK_LOCK_PATH}" \
    --out "${WORK_DIR}/resolve.json"

# Step 2: rider-status (`fquarry policy rider-status --show-open OPEN-LIC-1` once BD-024.01 lands,
# or `xtask check-rider rider-status --show-open OPEN-LIC-1` emitting the identical FMT-ENV-1 envelope).
if [[ -n "${FQUARRY_BIN}" && -x "${FQUARRY_BIN}" ]]; then
    run_logged_step "rider-status" 0 "NONE" "NONE" "all-m0-workflows" \
        "${FQUARRY_BIN}" policy rider-status --show-open OPEN-LIC-1
else
    run_logged_step "rider-status" 0 "NONE" "NONE" "all-m0-workflows" \
        "${XTASK_BIN}" check-rider rider-status \
        --registry "${REGISTRY_PATH}" \
        --show-open OPEN-LIC-1 \
        --out "${WORK_DIR}/rider_status.json"
fi

# Step 3: verify real unsigned registry disposition fails closed (owner review pending -> REF-269, exit 7).
run_logged_step "pending-owner-review" 7 "FQUARRY-REF-269" "pending_owner_review_signature" "m0.main_build" \
    "${XTASK_BIN}" check-rider admit \
    --registry "${REGISTRY_PATH}" \
    --workflow "m0.main_build"

# Steps 4..6: planted negatives proving --trust-root with is_test_trust_root=true and
# ProductionOwnerOnly mode with an ephemeral test key are refused with exact reason
# `test_trust_root_refused_in_production_mode` (never false-passing on unsigned `m0.main_build`!).
TEST_TRUST_ROOT_JSON="${WORK_DIR}/planted_test_trust_root.json"
cat >"${TEST_TRUST_ROOT_JSON}" <<'EOF'
{
  "key_id": "planted-negative-test-trust-root",
  "algorithm": "ed25519",
  "public_key_hex": "0000000000000000000000000000000000000000000000000000000000000000",
  "is_test_trust_root": true
}
EOF

SIGNED_TEST_REGISTRY="${WORK_DIR}/signed_m0_main_registry.toml"
python3 - "${REGISTRY_PATH}" "${SIGNED_TEST_REGISTRY}" <<'PYEOF'
import sys
raw = open(sys.argv[1], "r", encoding="utf-8").read()
old = (
    'status = "pending_owner_review"\n'
    'key_id = "owner-review-identity-pending"\n'
    'algorithm = "ed25519"\n'
    'signature_hex = ""'
)
new = (
    'status = "signed"\n'
    'key_id = "planted-negative-test-trust-root"\n'
    'algorithm = "ed25519"\n'
    'signature_hex = "' + ("00" * 64) + '"'
)
assert old in raw, "expected pending_owner_review block in registry"
with open(sys.argv[2], "w", encoding="utf-8") as f:
    f.write(raw.replace(old, new, 1))
PYEOF

run_logged_step "reject-test-trust-root-admit" 7 "FQUARRY-REF-269" "test_trust_root_refused_in_production_mode" "m0.main_build" \
    "${XTASK_BIN}" check-rider admit \
    --registry "${SIGNED_TEST_REGISTRY}" \
    --workflow "m0.main_build" \
    --trust-root "${TEST_TRUST_ROOT_JSON}"

run_logged_step "reject-test-trust-root-status" 7 "FQUARRY-REF-269" "test_trust_root_refused_in_production_mode" "all-m0-workflows" \
    "${XTASK_BIN}" check-rider rider-status \
    --registry "${SIGNED_TEST_REGISTRY}" \
    --trust-root "${TEST_TRUST_ROOT_JSON}" \
    --show-open OPEN-LIC-1

run_logged_step "test-trust-root-rejected" 7 "FQUARRY-REF-269" "test_trust_root_refused_in_production_mode" "m0.local_deterministic_eval" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "test-trust-root-rejected"

# Steps 7..12: one `admit:<workflow>` step per M0 workflow (explicit --ephemeral-test-key mode;
# each step asserts and logs trust_class=ephemeral_test_only and eligible_for_production_evidence=false).
for wf in "${M0_WORKFLOWS[@]}"; do
    run_logged_step "admit:${wf}" 0 "NONE" "NONE" "${wf}" \
        "${XTASK_BIN}" check-rider admit \
        --registry "${REGISTRY_PATH}" \
        --workflow "${wf}" \
        --ephemeral-test-key \
        --out "${WORK_DIR}/admit_${wf}.json"
done

# Step 13: restricted-party control (REF-269, exit 7), immediately followed by INV-SURF-11 remedy check!
run_logged_step "restricted-party" 7 "FQUARRY-REF-269" "restricted_party_without_permission" "m0.local_deterministic_eval" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "restricted-party"

if [[ -n "${FQUARRY_BIN}" && -x "${FQUARRY_BIN}" ]]; then
    run_logged_step "remedy-rider-status" 0 "NONE" "NONE" "all-m0-workflows" \
        "${FQUARRY_BIN}" policy rider-status --show-open OPEN-LIC-1
else
    run_logged_step "remedy-rider-status" 0 "NONE" "NONE" "all-m0-workflows" \
        "${XTASK_BIN}" check-rider rider-status \
        --registry "${REGISTRY_PATH}" \
        --show-open OPEN-LIC-1
fi

# Steps 15..20: wrapper / SPDX / short-commit / FA-withdrawal F.1 negative controls.
run_logged_step "subprocess-wrap" 7 "FQUARRY-REF-269" "restricted_party_without_permission" "m0.local_deterministic_eval" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "subprocess-wrap"

run_logged_step "http-wrap" 7 "FQUARRY-REF-269" "restricted_party_without_permission" "m0.local_deterministic_eval" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "http-wrap"

run_logged_step "empty-distribution-targets" 7 "FQUARRY-REF-269" "restricted_party_without_permission" "m0.local_deterministic_eval" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "empty-distribution-targets"

run_logged_step "spdx-spoof-e261-e579" 0 "NONE" "NONE" "spdx-negative-control" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "spdx-spoof-e261-e579"

run_logged_step "short-commit-prefixes" 7 "FQUARRY-REF-269" "short_commit_prefix_refused" "m0.local_deterministic_eval" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "short-commit-prefixes"

run_logged_step "fa-withdrawal" 7 "FQUARRY-REF-269" "revocation_epoch_mismatch" "m0.fa_subprocess_fixtures" \
    "${XTASK_BIN}" check-rider control \
    --registry "${REGISTRY_PATH}" \
    --license-file "${LICENSE_PATH}" \
    --name "fa-withdrawal"

# Steps 21..33: all 13 F.1 single-field mutations (each expects FQUARRY-REF-269, exit 7, and its
# exact expected `refusal_reason`).
for spec in "${MUTATION_SPECS[@]}"; do
    slug="${spec%%:*}"
    expected_reason="${spec#*:}"
    run_logged_step "mutate-${slug}" 7 "FQUARRY-REF-269" "${expected_reason}" "m0.local_deterministic_eval" \
        "${XTASK_BIN}" check-rider control \
        --registry "${REGISTRY_PATH}" \
        --license-file "${LICENSE_PATH}" \
        --name "mutate-${slug}"
done

# Verify the immutable 33-step pre-bundle execution log before bundling; it is NEVER modified
# again so `bundle.step_log_digest == blake3(PRE_BUNDLE_LOG)` holds during Step 35 (`verify`)
# and permanently after this script completes.
"${XTASK_BIN}" e2e-log check "${PRE_BUNDLE_LOG}" --roster "${PRE_BUNDLE_ROSTER_JSON}" >/dev/null

# Step 34: bundle GATE-LIC-01 evidence manifest over the immutable sealed pre-bundle step log.
run_logged_step "bundle" 0 "NONE" "NONE" "all-m0-workflows" \
    "${XTASK_BIN}" check-rider bundle \
    --registry "${REGISTRY_PATH}" \
    --stack-lock "${STACK_LOCK_PATH}" \
    --step-log "${PRE_BUNDLE_LOG}" \
    --out "${BUNDLE_OUT}"

# Step 35: verify (independent `fquarry-verify bundle --trust <root-ref>` once BD-013 lands;
# real offline `check-rider verify-bundle` checking every bound digest otherwise — never fakes
# independent `Pass` or duplicates `resolve`).
if [[ -n "${VERIFY_BIN}" && -x "${VERIFY_BIN}" && -n "${TRUST_ROOT_REF}" ]]; then
    run_logged_step "verify" 0 "NONE" "NONE" "all-m0-workflows" \
        "${VERIFY_BIN}" bundle --trust "${TRUST_ROOT_REF}" "${BUNDLE_OUT}"
else
    run_logged_step "verify" 0 "NONE" "NONE" "all-m0-workflows" \
        "${XTASK_BIN}" check-rider verify-bundle \
        --bundle "${BUNDLE_OUT}" \
        --registry "${REGISTRY_PATH}" \
        --stack-lock "${STACK_LOCK_PATH}" \
        --step-log "${PRE_BUNDLE_LOG}" \
        --out "${WORK_DIR}/verify_bundle.json"
fi

# Offline BD-017 hash-chain and roster-completeness check over the full 35-step log (exits 8 on
# any missing/reordered step).
"${XTASK_BIN}" e2e-log check "${LOG_PATH}" --roster "${ROSTER_JSON}" >/dev/null

echo "BD-019.01 GATE-LIC-01 e2e log written to ${LOG_PATH} (bundle: ${BUNDLE_OUT}; sealed pre-bundle log: ${PRE_BUNDLE_LOG}; TestOnlyNotProductionEvidence — real admissions require owner signatures and independent Pass requires BD-013 fquarry-verify)"
