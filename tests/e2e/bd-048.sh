#!/usr/bin/env bash
# BD-048 standalone e2e smoke log script (WP-09, plan §11, §40.3, §47).
#
# Writes a preregistered standalone JSONL smoke log with the §40.3 snake_case
# fields (`run_id`, `step`, `world`, `command`, `argv_digest`, `exit_code`,
# `refusal_code`, `duration_ms`, `output_digests`, `detail`), one record per
# step, without the BD-017 library (BD-048 precedes BD-017 and BD-013).
#
# Steps, in exact order:
#   1. check-lanes        — verify registries/forecast_lanes.toml & run standalone registry-check
#   2. freeze-roster      — freeze nonempty opportunity roster and record roster_digest
#   3. write-commitment   — write canonical ForecastCommitment + 3 pinned byte streams
#   4. check-witness      — verify externally provisioned witness (refuses FQUARRY-REF-308 exit 8
#                           when OPEN-FCST-1 owner trust root is absent; NEVER signs as witness)
#   5. record-disposition — record evidenced dispositions for every non-committed due row
#   6. seal-tape          — seal Day-1 tape header (codec_version, digest_algorithm, lanes_file_digest)
#                           and verify exact-byte roundtrip
#
# Note: This producer smoke log earns NO early GATE-FCST-01 Pass verdict; BD-068
# independently verifies it at M0 collection (ADR-VERIFY-05, ADJ-R1-3).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
LANES_FILE="${REPO_ROOT}/registries/forecast_lanes.toml"
GOLDEN_LANES_DIGEST="59b249eedb483ccad820b331c23adf5f39929309ab7a21a29c4edbb822651d6a"

RUN_ID="${BD048_RUN_ID:-bd-048-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD048_OUT_DIR:-${REPO_ROOT}/runs/bd-048/${RUN_ID}}"
SMOKE_LOG="${BD048_SMOKE_LOG:-${OUT_ROOT}/smoke_log.jsonl}"
TAPE_DIR="${OUT_ROOT}/tape"
STAGING_DIR="${OUT_ROOT}/staging"

mkdir -p "${OUT_ROOT}" "${TAPE_DIR}/dispositions" "${STAGING_DIR}"

# Resolve xtask invocation. Caller may supply XTASK_BIN (prebuilt xtask binary);
# otherwise defaults to running through rch (never raw local cargo).
run_xtask() {
    if [[ -n "${XTASK_BIN:-}" ]]; then
        "${XTASK_BIN}" "$@"
    else
        rch exec -- env CARGO_TARGET_DIR="${RCH_TARGET_BASE:-${TMPDIR:-/tmp}}/rch_target_fquarry_bd048" \
            cargo run --quiet -p xtask -- "$@"
    fi
}

b3_bytes_hex() {
    b3sum --no-names
}

b3_file_hex() {
    b3sum --no-names "$1"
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
    argv_digest="$(printf '%s' "${cmd_str}" | b3_bytes_hex)"

    python3 - "${SMOKE_LOG}" "${RUN_ID}" "${step}" "${world}" "${cmd_str}" \
        "${argv_digest}" "${exit_code}" "${refusal_code}" "${duration_ms}" \
        "${outputs_json}" "${detail_json}" <<'PY'
import json, sys, pathlib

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
# Step 1: check-lanes — verify registries/forecast_lanes.toml & registry-check
# ---------------------------------------------------------------------------
STEP1_CMD="xtask forecast-day1 check-lanes --file registries/forecast_lanes.toml --expected-digest ${GOLDEN_LANES_DIGEST}"
T0="$(now_ms)"
STEP1_OUT="${OUT_ROOT}/step1_lanes.json"
set +e
run_xtask forecast-day1 check-lanes \
    --file "${LANES_FILE}" \
    --expected-digest "${GOLDEN_LANES_DIGEST}" > "${STEP1_OUT}"
STEP1_RC=$?
set -e
T1="$(now_ms)"
LANES_DIGEST="$(b3_file_hex "${LANES_FILE}")"
STEP1_OUT_DIGEST="$(b3_file_hex "${STEP1_OUT}")"
STEP1_REF=""
if [[ -s "${STEP1_OUT}" ]]; then
    STEP1_REF="$(jq -r '.refusal_code // empty' "${STEP1_OUT}")"
fi

append_log_record \
    "check-lanes" \
    "Reality" \
    "${STEP1_CMD}" \
    "${STEP1_RC}" \
    "${STEP1_REF}" \
    "$((T1 - T0))" \
    "{\"forecast_lanes_toml\":\"${LANES_DIGEST}\",\"stdout\":\"${STEP1_OUT_DIGEST}\"}" \
    "{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":null,\"commitment_digest\":null,\"witness_id\":null,\"time_bounds\":null}"

if [[ "${STEP1_RC}" -ne 0 ]]; then
    echo "BD-048 step 1 (check-lanes) failed with exit ${STEP1_RC}" >&2
    exit "${STEP1_RC}"
fi

# ---------------------------------------------------------------------------
# Step 2: freeze-roster — freeze independent opportunity roster
# ---------------------------------------------------------------------------
ROSTER_IN="${STAGING_DIR}/roster_input.json"
cat > "${ROSTER_IN}" <<EOF
{
  "schema": "fquarry.forecast_roster.v1",
  "roster_id": "day1-m0-roster-001",
  "roster_principal": "independent-roster-custodian",
  "lanes_file_digest": "${LANES_DIGEST}",
  "synthetic": false,
  "rows": [
    {
      "opportunity": "opp-rl03-2026m12",
      "lane": "RL-AGG-03",
      "publisher": "U.S. Bureau of Labor Statistics",
      "series": "WPU1321",
      "period": "2026-12",
      "support": "nation",
      "publisher_unit": "index_points",
      "outcome_vintage": "preliminary-2026-12",
      "coverage": "full-us-series",
      "missingness_policy": "withhold-if-unreleased",
      "scoring_baseline": {
        "baseline_id": "bls-seasonal-naive-v1",
        "scoring_rule": "crps-target-units",
        "description": "12-month seasonal persistence on WPU1321 preliminary prints"
      },
      "lead_class": "StrictForesight",
      "intake_deadline_ns": "1796083200000000000",
      "earliest_disclosure_lower_bound_ns": "1799971200000000000",
      "resolver": "resolver.rl-agg-03.v1",
      "due": true
    },
    {
      "opportunity": "opp-rl04-txdot-2026m12",
      "lane": "RL-AGG-04",
      "publisher": "Texas Department of Transportation (TxDOT)",
      "series": "item-247-grade1-type-a",
      "period": "2026-12",
      "support": "authority_letting_item",
      "publisher_unit": "USD/short_ton",
      "outcome_vintage": "first-bid-tab-2026-12",
      "coverage": "dfw-pilot-lettings",
      "missingness_policy": "withhold-cancelled-or-no-bid",
      "scoring_baseline": {
        "baseline_id": "txdot-trailing-median-v1",
        "scoring_rule": "crps-target-units",
        "description": "Trailing 12-month median installed bid at same item grain"
      },
      "lead_class": "StrictForesight",
      "intake_deadline_ns": "1796083200000000000",
      "earliest_disclosure_lower_bound_ns": "1797379200000000000",
      "resolver": "resolver.rl-agg-04.v1",
      "due": true
    }
  ]
}
EOF

STEP2_CMD="xtask forecast-day1 freeze-roster --lanes registries/forecast_lanes.toml --roster staging/roster_input.json --out tape/roster.json"
T0="$(now_ms)"
STEP2_OUT="${OUT_ROOT}/step2_roster.json"
set +e
run_xtask forecast-day1 freeze-roster \
    --lanes "${LANES_FILE}" \
    --roster "${ROSTER_IN}" \
    --out "${TAPE_DIR}/roster.json" > "${STEP2_OUT}"
STEP2_RC=$?
set -e
T1="$(now_ms)"
ROSTER_DIGEST=""
STEP2_OUT_DIGEST="$(b3_file_hex "${STEP2_OUT}")"
STEP2_REF=""
if [[ -s "${STEP2_OUT}" ]]; then
    ROSTER_DIGEST="$(jq -r '.roster_digest // empty' "${STEP2_OUT}")"
    STEP2_REF="$(jq -r '.refusal_code // empty' "${STEP2_OUT}")"
fi

if [[ "${STEP2_RC}" -eq 0 && -n "${ROSTER_DIGEST}" ]]; then
    STEP2_OUTPUTS="{\"roster_json\":\"${ROSTER_DIGEST}\",\"stdout\":\"${STEP2_OUT_DIGEST}\"}"
    STEP2_DETAIL="{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":null,\"witness_id\":null,\"time_bounds\":null}"
else
    STEP2_OUTPUTS="{\"stdout\":\"${STEP2_OUT_DIGEST}\"}"
    STEP2_DETAIL="{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":null,\"commitment_digest\":null,\"witness_id\":null,\"time_bounds\":null}"
fi

append_log_record \
    "freeze-roster" \
    "Reality" \
    "${STEP2_CMD}" \
    "${STEP2_RC}" \
    "${STEP2_REF}" \
    "$((T1 - T0))" \
    "${STEP2_OUTPUTS}" \
    "${STEP2_DETAIL}"

if [[ "${STEP2_RC}" -ne 0 ]]; then
    echo "BD-048 step 2 (freeze-roster) failed with exit ${STEP2_RC}" >&2
    exit "${STEP2_RC}"
fi

# ---------------------------------------------------------------------------
# Step 3: write-commitment — write canonical ForecastCommitment + 3 streams
# ---------------------------------------------------------------------------
DIST_BIN="${STAGING_DIR}/dist_opp1.bin"
BASE_BIN="${STAGING_DIR}/base_opp1.bin"
INP_BIN="${STAGING_DIR}/inputs_opp1.bin"
printf '{"quantiles":{"0.1":95,"0.5":100,"0.9":106}}' > "${DIST_BIN}"
printf '{"baseline":"bls-seasonal-naive-v1","value":99}' > "${BASE_BIN}"
printf '{"as_of":"2026-11-29T00:00:00Z","series":"WPU1321"}' > "${INP_BIN}"

DIST_DIGEST="$(b3_file_hex "${DIST_BIN}")"
DIST_LEN="$(wc -c < "${DIST_BIN}" | tr -d ' ')"
BASE_DIGEST="$(b3_file_hex "${BASE_BIN}")"
BASE_LEN="$(wc -c < "${BASE_BIN}" | tr -d ' ')"
INP_DIGEST="$(b3_file_hex "${INP_BIN}")"
INP_LEN="$(wc -c < "${INP_BIN}" | tr -d ' ')"
MODEL_DIGEST="$(printf 'franken-aggregates-day1-baseline-model-v1' | b3_bytes_hex)"

COMM_SPEC="${STAGING_DIR}/commitment_spec_opp1.json"
cat > "${COMM_SPEC}" <<EOF
{
  "schema": "fquarry.forecast_commitment.v1",
  "roster_digest": "${ROSTER_DIGEST}",
  "opportunity": "opp-rl03-2026m12",
  "author": "forecaster-alpha",
  "lane": "RL-AGG-03",
  "segment": "m0-day1-prospective",
  "lead_class": "StrictForesight",
  "unit": "index_points",
  "target_vintage": "preliminary-2026-12",
  "model": "${MODEL_DIGEST}",
  "distribution_manifest": {
    "role": "distribution",
    "byte_len": ${DIST_LEN},
    "blake3": "${DIST_DIGEST}"
  },
  "baseline": "bls-seasonal-naive-v1",
  "baseline_manifest": {
    "role": "baseline",
    "byte_len": ${BASE_LEN},
    "blake3": "${BASE_DIGEST}"
  },
  "input_manifest": {
    "role": "as_of_inputs",
    "byte_len": ${INP_LEN},
    "blake3": "${INP_DIGEST}"
  },
  "valid_at": "1796083200000000000",
  "known_at": {
    "lower_bound_ns": "1795910400000000000",
    "upper_bound_ns": "1795996800000000000"
  },
  "resolver": "resolver.rl-agg-03.v1"
}
EOF

STEP3_CMD="xtask forecast-day1 write-commitment --roster tape/roster.json --spec staging/commitment_spec_opp1.json --dist staging/dist_opp1.bin --baseline staging/base_opp1.bin --inputs staging/inputs_opp1.bin --out-dir staging"
T0="$(now_ms)"
STEP3_OUT="${OUT_ROOT}/step3_commitment.json"
set +e
run_xtask forecast-day1 write-commitment \
    --roster "${TAPE_DIR}/roster.json" \
    --spec "${COMM_SPEC}" \
    --dist "${DIST_BIN}" \
    --baseline "${BASE_BIN}" \
    --inputs "${INP_BIN}" \
    --out-dir "${STAGING_DIR}" > "${STEP3_OUT}"
STEP3_RC=$?
set -e
T1="$(now_ms)"
COMM_DIGEST=""
STEP3_OUT_DIGEST="$(b3_file_hex "${STEP3_OUT}")"
STEP3_REF=""
if [[ -s "${STEP3_OUT}" ]]; then
    COMM_DIGEST="$(jq -r '.commitment_digest // empty' "${STEP3_OUT}")"
    STEP3_REF="$(jq -r '.refusal_code // empty' "${STEP3_OUT}")"
fi

if [[ "${STEP3_RC}" -eq 0 && -n "${COMM_DIGEST}" ]]; then
    STEP3_OUTPUTS="{\"commitment_json\":\"${COMM_DIGEST}\",\"distribution_bin\":\"${DIST_DIGEST}\",\"baseline_bin\":\"${BASE_DIGEST}\",\"as_of_inputs_bin\":\"${INP_DIGEST}\",\"stdout\":\"${STEP3_OUT_DIGEST}\"}"
    STEP3_DETAIL="{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":\"${COMM_DIGEST}\",\"witness_id\":null,\"time_bounds\":null}"
else
    STEP3_OUTPUTS="{\"stdout\":\"${STEP3_OUT_DIGEST}\"}"
    STEP3_DETAIL="{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":null,\"witness_id\":null,\"time_bounds\":null}"
fi

append_log_record \
    "write-commitment" \
    "Reality" \
    "${STEP3_CMD}" \
    "${STEP3_RC}" \
    "${STEP3_REF}" \
    "$((T1 - T0))" \
    "${STEP3_OUTPUTS}" \
    "${STEP3_DETAIL}"

if [[ "${STEP3_RC}" -ne 0 ]]; then
    echo "BD-048 step 3 (write-commitment) failed with exit ${STEP3_RC}" >&2
    exit "${STEP3_RC}"
fi

# ---------------------------------------------------------------------------
# Step 4: check-witness — verify externally provisioned witness (OPEN-FCST-1)
#
# Never signs as a witness. When owner witness config/record is absent,
# refuses with FQUARRY-REF-308 (exit 8) and keeps the tape retrospective-only.
# ---------------------------------------------------------------------------
STEP4_OUT="${OUT_ROOT}/step4_witness.json"
WITNESS_VERIFIED=0
T0="$(now_ms)"
if [[ -n "${FQUARRY_FORECAST_WITNESS_CONFIG:-}" && -n "${BD048_WITNESS_RECORD:-}" ]]; then
    # A live trust root also needs the time evidence of BD-048.01 (`<opportunity>.time.json`).
    EVIDENCE_ARGS=()
    if [[ -n "${BD048_TIME_EVIDENCE:-}" ]]; then
        EVIDENCE_ARGS=(--time-evidence "${BD048_TIME_EVIDENCE}")
    fi
    STEP4_CMD="xtask forecast-day1 check-witness --commitment staging/commitments/opp-rl03-2026m12/commitment.json --roster tape/roster.json --witness-config ${FQUARRY_FORECAST_WITNESS_CONFIG} --witness-record ${BD048_WITNESS_RECORD}${BD048_TIME_EVIDENCE:+ --time-evidence ${BD048_TIME_EVIDENCE}}"
    set +e
    run_xtask forecast-day1 check-witness \
        --commitment "${STAGING_DIR}/commitments/opp-rl03-2026m12/commitment.json" \
        --roster "${TAPE_DIR}/roster.json" \
        --witness-config "${FQUARRY_FORECAST_WITNESS_CONFIG}" \
        --witness-record "${BD048_WITNESS_RECORD}" \
        ${EVIDENCE_ARGS[@]+"${EVIDENCE_ARGS[@]}"} > "${STEP4_OUT}"
    STEP4_RC=$?
    set -e
else
    STEP4_CMD="xtask forecast-day1 check-witness --commitment staging/commitments/opp-rl03-2026m12/commitment.json --roster tape/roster.json"
    set +e
    run_xtask forecast-day1 check-witness \
        --commitment "${STAGING_DIR}/commitments/opp-rl03-2026m12/commitment.json" \
        --roster "${TAPE_DIR}/roster.json" > "${STEP4_OUT}"
    STEP4_RC=$?
    set -e
fi
T1="$(now_ms)"
STEP4_OUT_DIGEST="$(b3_file_hex "${STEP4_OUT}")"
STEP4_REF=""
if [[ -s "${STEP4_OUT}" ]]; then
    STEP4_REF="$(jq -r '.refusal_code // empty' "${STEP4_OUT}")"
fi

if [[ "${STEP4_RC}" -eq 0 ]]; then
    WITNESS_VERIFIED=1
    mkdir -p "${TAPE_DIR}/commitments/opp-rl03-2026m12" "${TAPE_DIR}/witnesses"
    cp "${STAGING_DIR}/commitments/opp-rl03-2026m12/"* "${TAPE_DIR}/commitments/opp-rl03-2026m12/"
    cp "${BD048_WITNESS_RECORD}" "${TAPE_DIR}/witnesses/opp-rl03-2026m12.json"
    if [[ -n "${BD048_TIME_EVIDENCE:-}" ]]; then
        cp "${BD048_TIME_EVIDENCE}" "${TAPE_DIR}/witnesses/opp-rl03-2026m12.time.json"
    fi
    WIT_ID="$(jq -r '.witness_id' "${STEP4_OUT}")"
    WIT_UPPER="$(jq -r '.witness_upper_bound_ns' "${STEP4_OUT}")"
    WIT_DEADLINE="$(jq -r '.intake_deadline_ns' "${STEP4_OUT}")"
    WIT_DISC="$(jq -r '.earliest_disclosure_lower_bound_ns' "${STEP4_OUT}")"
    append_log_record \
        "check-witness" \
        "Reality" \
        "${STEP4_CMD}" \
        "${STEP4_RC}" \
        "" \
        "$((T1 - T0))" \
        "{\"stdout\":\"${STEP4_OUT_DIGEST}\"}" \
        "{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":\"${COMM_DIGEST}\",\"witness_id\":\"${WIT_ID}\",\"time_bounds\":{\"witness_upper_bound_ns\":\"${WIT_UPPER}\",\"intake_deadline_ns\":\"${WIT_DEADLINE}\",\"earliest_disclosure_lower_bound_ns\":\"${WIT_DISC}\"}}"
else
    if [[ "${STEP4_RC}" -ne 8 || "${STEP4_REF}" != "FQUARRY-REF-308" ]]; then
        echo "BD-048 step 4 (check-witness) unexpected failure: exit=${STEP4_RC} refusal=${STEP4_REF}" >&2
        exit 8
    fi
    append_log_record \
        "check-witness" \
        "Reality" \
        "${STEP4_CMD}" \
        "${STEP4_RC}" \
        "${STEP4_REF}" \
        "$((T1 - T0))" \
        "{\"stdout\":\"${STEP4_OUT_DIGEST}\"}" \
        "{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":\"${COMM_DIGEST}\",\"witness_id\":null,\"time_bounds\":{\"witness_upper_bound_ns\":null,\"intake_deadline_ns\":\"1796083200000000000\",\"earliest_disclosure_lower_bound_ns\":\"1799971200000000000\"},\"owner_gated\":\"OPEN-FCST-1\",\"tape_mode\":\"retrospective_only\"}"
fi

# ---------------------------------------------------------------------------
# Step 5: record-dispositions — close every non-committed due row
# ---------------------------------------------------------------------------
if [[ "${WITNESS_VERIFIED}" -eq 0 ]]; then
    DISP1_IN="${STAGING_DIR}/disp_opp1.json"
    cat > "${DISP1_IN}" <<EOF
{
  "opportunity": "opp-rl03-2026m12",
  "kind": "retrospective",
  "evidence_summary": "Owner-provisioned independent witness trust root absent (OPEN-FCST-1); commitment withheld from prospective scoring under FQUARRY-REF-308",
  "evidence_digest": "${COMM_DIGEST}",
  "refusal_code": "FQUARRY-REF-308"
}
EOF
    STEP5A_CMD="xtask forecast-day1 record-disposition --roster tape/roster.json --disposition staging/disp_opp1.json --out tape/dispositions/opp-rl03-2026m12.json"
    T0="$(now_ms)"
    STEP5A_OUT="${OUT_ROOT}/step5a_disp.json"
    run_xtask forecast-day1 record-disposition \
        --roster "${TAPE_DIR}/roster.json" \
        --disposition "${DISP1_IN}" \
        --out "${TAPE_DIR}/dispositions/opp-rl03-2026m12.json" > "${STEP5A_OUT}"
    T1="$(now_ms)"
    DISP1_DIGEST="$(jq -r '.disposition_digest' "${STEP5A_OUT}")"
    append_log_record \
        "record-disposition-opp1" \
        "Reality" \
        "${STEP5A_CMD}" \
        0 \
        "" \
        "$((T1 - T0))" \
        "{\"disposition_opp1\":\"${DISP1_DIGEST}\"}" \
        "{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":\"${COMM_DIGEST}\",\"witness_id\":null,\"time_bounds\":null,\"disposition\":\"retrospective\"}"
fi

DISP2_IN="${STAGING_DIR}/disp_opp2.json"
cat > "${DISP2_IN}" <<EOF
{
  "opportunity": "opp-rl04-txdot-2026m12",
  "kind": "pending",
  "evidence_summary": "RL-AGG-04 initial letting opportunity held pending independent disclosure witness and DOT item grain audit (OPEN-FCST-1/OPEN-FCST-2)",
  "evidence_digest": null,
  "refusal_code": "FQUARRY-REF-308"
}
EOF
STEP5B_CMD="xtask forecast-day1 record-disposition --roster tape/roster.json --disposition staging/disp_opp2.json --out tape/dispositions/opp-rl04-txdot-2026m12.json"
T0="$(now_ms)"
STEP5B_OUT="${OUT_ROOT}/step5b_disp.json"
run_xtask forecast-day1 record-disposition \
    --roster "${TAPE_DIR}/roster.json" \
    --disposition "${DISP2_IN}" \
    --out "${TAPE_DIR}/dispositions/opp-rl04-txdot-2026m12.json" > "${STEP5B_OUT}"
T1="$(now_ms)"
DISP2_DIGEST="$(jq -r '.disposition_digest' "${STEP5B_OUT}")"
append_log_record \
    "record-disposition-opp2" \
    "Reality" \
    "${STEP5B_CMD}" \
    0 \
    "" \
    "$((T1 - T0))" \
    "{\"disposition_opp2\":\"${DISP2_DIGEST}\"}" \
    "{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":null,\"witness_id\":null,\"time_bounds\":null,\"disposition\":\"pending\"}"

# ---------------------------------------------------------------------------
# Step 6: seal-tape — seal Day-1 tape header & verify exact-byte roundtrip
# ---------------------------------------------------------------------------
STEP6_CMD="xtask forecast-day1 seal-tape --lanes registries/forecast_lanes.toml --tape-dir tape"
T0="$(now_ms)"
STEP6_OUT="${OUT_ROOT}/step6_seal.json"
if [[ "${WITNESS_VERIFIED}" -eq 1 ]]; then
    run_xtask forecast-day1 seal-tape \
        --lanes "${LANES_FILE}" \
        --tape-dir "${TAPE_DIR}" \
        --witness-config "${FQUARRY_FORECAST_WITNESS_CONFIG}" > "${STEP6_OUT}"
    run_xtask forecast-day1 verify-tape \
        --lanes "${LANES_FILE}" \
        --tape-dir "${TAPE_DIR}" \
        --witness-config "${FQUARRY_FORECAST_WITNESS_CONFIG}" > "${OUT_ROOT}/step6_verify.json"
else
    run_xtask forecast-day1 seal-tape \
        --lanes "${LANES_FILE}" \
        --tape-dir "${TAPE_DIR}" > "${STEP6_OUT}"
    run_xtask forecast-day1 verify-tape \
        --lanes "${LANES_FILE}" \
        --tape-dir "${TAPE_DIR}" > "${OUT_ROOT}/step6_verify.json"
fi
T1="$(now_ms)"
HEADER_DIGEST="$(jq -r '.header_digest' "${STEP6_OUT}")"
TRUST_STATUS="$(jq -r '.trust_status' "${STEP6_OUT}")"
STEP6_OUT_DIGEST="$(b3_file_hex "${STEP6_OUT}")"

if [[ "${WITNESS_VERIFIED}" -eq 1 ]]; then
    STEP6_WIT_JSON="\"${WIT_ID}\""
    STEP6_BOUNDS_JSON="{\"witness_upper_bound_ns\":\"${WIT_UPPER}\",\"intake_deadline_ns\":\"${WIT_DEADLINE}\",\"earliest_disclosure_lower_bound_ns\":\"${WIT_DISC}\"}"
else
    STEP6_WIT_JSON="null"
    STEP6_BOUNDS_JSON="null"
fi

append_log_record \
    "seal-tape" \
    "Reality" \
    "${STEP6_CMD}" \
    0 \
    "" \
    "$((T1 - T0))" \
    "{\"tape_header_json\":\"${HEADER_DIGEST}\",\"stdout\":\"${STEP6_OUT_DIGEST}\"}" \
    "{\"lanes_file_digest\":\"${LANES_DIGEST}\",\"roster_digest\":\"${ROSTER_DIGEST}\",\"commitment_digest\":\"${COMM_DIGEST}\",\"witness_id\":${STEP6_WIT_JSON},\"time_bounds\":${STEP6_BOUNDS_JSON},\"codec_version\":\"rfc8785-jcs-v1\",\"digest_algorithm\":\"blake3-256\",\"trust_status\":\"${TRUST_STATUS}\"}"

echo "BD-048 smoke log written to ${SMOKE_LOG} (trust_status=${TRUST_STATUS}, header_digest=${HEADER_DIGEST})"
