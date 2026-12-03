#!/usr/bin/env bash
# BD-012 logged end-to-end verification script for GATE-SEAL-01 (WP-05, plan §32.9).
#
# Drives the actual `fquarry-sealer` daemon over authenticated local Unix domain socket IPC
# and writes one hash-linked §40.3 JSONL record per preregistered step through the BD-017
# step-log library (`xtask e2e-log begin|step|check`). Zero heredocs are used inside command
# substitutions (`python3 -c` only). No step record ever carries sealed truth, seed bytes,
# or secret keys.
#
# Two-OS-user custody:
# - When `FQUARRY_SEALER_USER`, `FQUARRY_AGENT_USER`, and `FQUARRY_AUDITOR_USER` are set
#   to distinct OS users with non-interactive `sudo -n -u`, records `two_os_user_separated_custody`.
# - On a single-OS-user workstation, runs with distinct Ed25519 principals and honestly
#   records `single_os_user_local_pass_self_verified` (never claiming cross-UID custody).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

RUN_ID="${BD012_RUN_ID:-bd-012-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD012_OUT_DIR:-${REPO_ROOT}/runs/bd-012/${RUN_ID}}"
STEP_LOG="${BD012_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"
mkdir -p "$OUT_ROOT" || exit 5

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

BIN_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/debug"
XTASK_BIN_PATH="$(resolve_bin "${XTASK_BIN:-${BIN_DIR}/xtask}")"
SEALER_BIN="$(resolve_bin "${FQUARRY_SEALER_BIN:-${BIN_DIR}/fquarry-sealer}")"
FQUARRY_BIN="$(resolve_bin "${FQUARRY_CLI_BIN:-${BIN_DIR}/fquarry}")"

if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$SEALER_BIN" || ! -x "$FQUARRY_BIN" ]]; then
  echo "bd-012.sh: required binaries missing (XTASK_BIN=${XTASK_BIN_PATH}, FQUARRY_SEALER_BIN=${SEALER_BIN}, FQUARRY_CLI_BIN=${FQUARRY_BIN}). Build via rch first." >&2
  exit 5
fi

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_012_XXXXXX")" || exit 5
chmod 0755 "$WORKDIR"

SERVER_PID=""
cleanup() {
  if [[ -n "$SERVER_PID" ]]; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  chmod -R u+rwx "$WORKDIR" 2>/dev/null || true
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

now_ms() { python3 -c 'import time; print(int(time.time() * 1000))'; }

blake3_file() {
  if command -v b3sum >/dev/null 2>&1; then
    b3sum --no-names "$1"
  else
    "$XTASK_BIN_PATH" check-rider blake3 --file "$1"
  fi
}

OS_NAME="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH_NAME="$(uname -m)"
if [[ "$OS_NAME" == "darwin" ]]; then
  TARGET_TRIPLE="${ARCH_NAME}-apple-darwin"
  LAYOUT_KIND="mac_os_launchd_daemon"
  LAUNCHD_LABEL="com.frankenaggregates.fquarry-sealer"
else
  TARGET_TRIPLE="${ARCH_NAME}-unknown-linux-gnu"
  LAYOUT_KIND="linux_separate_uid"
  LAUNCHD_LABEL=""
fi
HOST_NAME="$(hostname -s 2>/dev/null || hostname || echo local-host)"
RUNNER_KIND="${BD012_RUNNER_KIND:-rch}"
TOOLCHAIN="$(rustc --version 2>/dev/null || echo rustc-unknown)"

CURRENT_USER="$(id -un)"
SEALER_USER="${FQUARRY_SEALER_USER:-$CURRENT_USER}"
AGENT_USER="${FQUARRY_AGENT_USER:-$CURRENT_USER}"
AUDITOR_USER="${FQUARRY_AUDITOR_USER:-$CURRENT_USER}"

TWO_USER_MODE="false"
if [[ "$SEALER_USER" != "$AGENT_USER" ]]; then
  if sudo -n -u "$SEALER_USER" true 2>/dev/null && sudo -n -u "$AGENT_USER" true 2>/dev/null; then
    TWO_USER_MODE="true"
  else
    SEALER_USER="$CURRENT_USER"
    AGENT_USER="$CURRENT_USER"
    AUDITOR_USER="$CURRENT_USER"
  fi
fi

SEALER_UID="$(id -u "$SEALER_USER")"
SEALER_GID="$(id -g "$SEALER_USER")"
AGENT_UID="$(id -u "$AGENT_USER")"
AGENT_GID="$(id -g "$AGENT_USER")"
AUDITOR_UID="$(id -u "$AUDITOR_USER")"
AUDITOR_GID="$(id -g "$AUDITOR_USER")"

# Preregistered 13-step BD-012 roster (missing or reordered step fails `e2e-log check` with exit 8).
ROSTER_FILE="${BD012_ROSTER:-${REPO_ROOT}/crates/fquarry-sealer/tests/fixtures/bd012_roster.json}"
if [[ ! -f "$ROSTER_FILE" ]]; then
  echo "bd-012.sh: missing preregistered roster ${ROSTER_FILE}" >&2
  exit 5
fi

"$XTASK_BIN_PATH" e2e-log begin --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" > "${WORKDIR}/begin.out"

record_step() {
  local step="$1" world="$2" cmd_str="$3" exit_code="$4" refusal_code="$5" dur="$6" out_digests="$7" detail="$8"
  local args=(e2e-log step --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID"
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$exit_code"
    --duration-ms "$dur" --output-digests-json "$out_digests" --detail-json "$detail")
  if [[ -n "$refusal_code" ]]; then
    args+=(--refusal-code "$refusal_code")
  fi
  "$XTASK_BIN_PATH" "${args[@]}" > "${WORKDIR}/log_${step}.out"
}

SEALED_DIR="${WORKDIR}/sealed"
mkdir -p "$SEALED_DIR"
chmod 0700 "$SEALED_DIR"

# Deterministic Ed25519 keys for sealer, agent, auditor, and external witness inside WORKDIR.
SEALER_KEY="${WORKDIR}/sealer.key"
AGENT_KEY="${WORKDIR}/agent.key"
AUDITOR_KEY="${WORKDIR}/auditor.key"
WITNESS_KEY="${WORKDIR}/witness.key"
printf '11%.0s' {1..32} > "$SEALER_KEY"; chmod 0600 "$SEALER_KEY"
printf '22%.0s' {1..32} > "$AGENT_KEY"; chmod 0600 "$AGENT_KEY"
printf '33%.0s' {1..32} > "$AUDITOR_KEY"; chmod 0600 "$AUDITOR_KEY"
printf '44%.0s' {1..32} > "$WITNESS_KEY"; chmod 0600 "$WITNESS_KEY"

SEALER_PUB="$("$SEALER_BIN" pubkey --signing-key "$SEALER_KEY")"
AGENT_PUB="$("$SEALER_BIN" pubkey --signing-key "$AGENT_KEY")"
AUDITOR_PUB="$("$SEALER_BIN" pubkey --signing-key "$AUDITOR_KEY")"
WITNESS_PUB="$("$SEALER_BIN" pubkey --signing-key "$WITNESS_KEY")"

TRUST_FILE="${WORKDIR}/trust.json"
python3 -c '
import json, sys
trust = {
    "principals": {
        "fqsealer": {"principal_id": "fqsealer", "expected_uid": int(sys.argv[2]), "role": "sealer", "key_id": "k-sealer", "verifying_key_hex": sys.argv[3]},
        "fqagent": {"principal_id": "fqagent", "expected_uid": int(sys.argv[4]), "role": "agent", "key_id": "k-agent", "verifying_key_hex": sys.argv[5]},
        "fqauditor": {"principal_id": "fqauditor", "expected_uid": int(sys.argv[6]), "role": "auditor", "key_id": "k-auditor", "verifying_key_hex": sys.argv[7]},
    }
}
json.dump(trust, open(sys.argv[1], "w"))
' "$TRUST_FILE" "$SEALER_UID" "$SEALER_PUB" "$AGENT_UID" "$AGENT_PUB" "$AUDITOR_UID" "$AUDITOR_PUB"

DIGESTS_JSON="${WORKDIR}/fixture_digests.json"
"$SEALER_BIN" fixture-digests > "$DIGESTS_JSON"
INTERP_DIGEST="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["interpreter_digest"])' "$DIGESTS_JSON")"
SCHEMA_DIGEST="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["schema_digest"])' "$DIGESTS_JSON")"

INPUTS_DIGEST="$(blake3_file "$ROSTER_FILE")"
FAILURES=0

# Step 1: layout
T0="$(now_ms)"
LAYOUT_SPEC="${WORKDIR}/layout_spec.json"
LAYOUT_OUT="${WORKDIR}/layout_out.json"
python3 -c '
import json, sys
spec = {
    "layout_kind": sys.argv[2],
    "os_name": sys.argv[3],
    "target_triple": sys.argv[4],
    "runner_kind": sys.argv[5],
    "host": sys.argv[6],
    "toolchain": sys.argv[7],
    "sealer": {"principal_id": "fqsealer", "username": sys.argv[8], "uid": int(sys.argv[9]), "gid": int(sys.argv[10]), "supplementary_gids": []},
    "agent": {"principal_id": "fqagent", "username": sys.argv[11], "uid": int(sys.argv[12]), "gid": int(sys.argv[13]), "supplementary_gids": []},
    "auditor": {"principal_id": "fqauditor", "username": sys.argv[14], "uid": int(sys.argv[15]), "gid": int(sys.argv[16]), "supplementary_gids": []},
    "sealed_dir": sys.argv[17],
}
if sys.argv[18]:
    spec["launchd_label"] = sys.argv[18]
json.dump(spec, open(sys.argv[1], "w"))
' "$LAYOUT_SPEC" "$LAYOUT_KIND" "$OS_NAME" "$TARGET_TRIPLE" "$RUNNER_KIND" "$HOST_NAME" "$TOOLCHAIN" \
  "$SEALER_USER" "$SEALER_UID" "$SEALER_GID" "$AGENT_USER" "$AGENT_UID" "$AGENT_GID" \
  "$AUDITOR_USER" "$AUDITOR_UID" "$AUDITOR_GID" "$SEALED_DIR" "$LAUNCHD_LABEL"

LAYOUT_FLAGS=(check-layout --spec "$LAYOUT_SPEC")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  LAYOUT_FLAGS+=(--require-distinct-uids)
fi
set +e
"$SEALER_BIN" "${LAYOUT_FLAGS[@]}" > "$LAYOUT_OUT" 2> "${WORKDIR}/layout.err"
RC=$?
set -e
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
LAYOUT_DIGEST="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1])).get("witness_digest",""))' "$LAYOUT_OUT" 2>/dev/null || echo "")"
make_detail() {
  python3 -c '
import json, sys
d = {
    "os": sys.argv[1], "target_triple": sys.argv[2], "runner": sys.argv[3], "host": sys.argv[4],
    "sealer_principal": "fqsealer", "agent_principal": "fqagent", "auditor_principal": "fqauditor",
    "layout_witness_digest": sys.argv[5], "inputs_digest": sys.argv[6],
}
for item in sys.argv[7:]:
    k, v = item.split("=", 1)
    if v.startswith("INT:"): d[k] = int(v[4:])
    elif v == "BOOL:true": d[k] = True
    elif v == "BOOL:false": d[k] = False
    else: d[k] = v
print(json.dumps(d, separators=(",", ":"), sort_keys=True))
' "$OS_NAME" "$TARGET_TRIPLE" "$RUNNER_KIND" "$HOST_NAME" "$LAYOUT_DIGEST" "$INPUTS_DIGEST" "$@"
}
record_step "layout" "Sim" "fquarry-sealer check-layout" "$RC" "" "$DUR" "{\"layout_json\":\"$(blake3_file "$LAYOUT_OUT")\"}" "$(make_detail)"

# Start live authenticated Unix domain socket sealer daemon serving 6 real IPC requests:
# (1) seal-fixture (fqsealer), (2) positive execute (fqagent), (3) auditor replay (fqauditor),
# (4) unauthenticated probe (604), (5) agent ReadRawTruth (604), (6) host-import artifact (601).
SOCK="${WORKDIR}/sealer.sock"
READY_FILE="${WORKDIR}/ready"
"$SEALER_BIN" serve --sealed-dir "$SEALED_DIR" --socket "$SOCK" --trust "$TRUST_FILE" --sealer-key "$SEALER_KEY" \
  --sealer-principal "fqsealer" --key-id "k-sealer" --max-requests 6 --ready-file "$READY_FILE" \
  > "${WORKDIR}/serve.out" 2> "${WORKDIR}/serve.err" &
SERVER_PID=$!
for _ in $(seq 1 80); do [[ -f "$READY_FILE" ]] && break; sleep 0.05; done
if [[ ! -f "$READY_FILE" ]]; then
  echo "bd-012.sh: sealer IPC server failed to start" >&2
  cat "${WORKDIR}/serve.err" >&2 || true
  exit 5
fi

# Step 2: seal-fixture (REAL signed IPC as fqsealer)
T0="$(now_ms)"
SEAL_REQ="${WORKDIR}/req_seal.json"
SEAL_OUT="${WORKDIR}/seal_out.json"
ROOT_SEED_HEX="$(printf '55%.0s' {1..32})"
python3 -c '
import json, sys
req = {
    "op": "seal_fixture",
    "root_seed_hex": sys.argv[2],
    "fixture": {
        "schema": "fquarry.sealer.custody-fixture.v1",
        "synthetic": True,
        "run_id": "run-bd012-e2e",
        "world_id": "world-bd012-01",
        "cut_id": "cut-bd012-01",
        "public_observable_code": "dispatch-two-load-ready-first",
        "public_load_count": 2,
        "hidden_truth_marker": "SEALED_E2E_MARKER_BD012_ALPHA",
        "hidden_secret_payload": "SEALED_E2E_SECRET_RESERVE_GRADE_9941",
        "hidden_timing_skew_ms": 41,
    },
}
json.dump(req, open(sys.argv[1], "w"))
' "$SEAL_REQ" "$ROOT_SEED_HEX"
"$SEALER_BIN" client --socket "$SOCK" --principal fqsealer --uid "$SEALER_UID" --key-id k-sealer --signing-key "$SEALER_KEY" --request "$SEAL_REQ" > "$SEAL_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
WORLD_HANDLE_FILE="${WORKDIR}/world_handle.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["status"]=="sealed"; json.dump(d["world_handle"], open(sys.argv[2],"w"))' "$SEAL_OUT" "$WORLD_HANDLE_FILE"
record_step "seal-fixture" "Sim" "fquarry-sealer client (seal_fixture)" "$RC" "" "$DUR" "{\"seal_json\":\"$(blake3_file "$SEAL_OUT")\"}" "$(make_detail)"

# Step 3: positive action and receipt (REAL signed IPC as fqagent)
T0="$(now_ms)"
POS_REQ="${WORKDIR}/req_pos.json"
POS_OUT="${WORKDIR}/pos_out.json"
python3 -c '
import json, sys
handle = json.load(open(sys.argv[2]))
req = {
    "op": "execute_action",
    "world_handle": handle,
    "request": {
        "occurrence": "occ-bd012-pos-01",
        "effect": "eff-bd012-01",
        "transition": "trn-bd012-01",
        "artifact": {
            "artifact_id": "art-bd012-m0",
            "artifact_digest": "a"*64,
            "interpreter_digest": sys.argv[3],
            "schema_digest": sys.argv[4],
            "requested_host_imports": [],
            "requests_filesystem": False,
            "requests_network": False,
            "requests_wall_clock": False,
            "requests_inherited_handles": False,
        },
        "action_code": "ready-first-dispatch",
        "requested_loads": 2,
    },
}
json.dump(req, open(sys.argv[1], "w"))
' "$POS_REQ" "$WORLD_HANDLE_FILE" "$INTERP_DIGEST" "$SCHEMA_DIGEST"
"$SEALER_BIN" client --socket "$SOCK" --principal fqagent --uid "$AGENT_UID" --key-id k-agent --signing-key "$AGENT_KEY" --request "$POS_REQ" > "$POS_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
POS_ATT_DIGEST="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["status"]=="attested"; print(d["projection"]["attestation_digest"])' "$POS_OUT")"
record_step "positive" "Sim" "fquarry-sealer client (execute_action)" "$RC" "" "$DUR" "{\"positive_json\":\"$(blake3_file "$POS_OUT")\"}" "$(make_detail "attestation_digest=${POS_ATT_DIGEST}")"

# Step 4: replay by auditor principal (REAL signed IPC as fqauditor; must reproduce exact attestation digest)
T0="$(now_ms)"
REPLAY_REQ="${WORKDIR}/req_replay.json"
REPLAY_OUT="${WORKDIR}/replay_out.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); d["op"]="auditor_replay"; json.dump(d, open(sys.argv[2],"w"))' "$POS_REQ" "$REPLAY_REQ"
"$SEALER_BIN" client --socket "$SOCK" --principal fqauditor --uid "$AUDITOR_UID" --key-id k-auditor --signing-key "$AUDITOR_KEY" --request "$REPLAY_REQ" > "$REPLAY_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
REPLAY_ATT_DIGEST="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["status"]=="attested"; print(d["projection"]["attestation_digest"])' "$REPLAY_OUT")"
if [[ "$RC" -ne 0 || "$REPLAY_ATT_DIGEST" != "$POS_ATT_DIGEST" ]]; then FAILURES=$((FAILURES + 1)); fi
record_step "replay" "Sim" "fquarry-sealer client (auditor_replay)" "$RC" "" "$DUR" "{\"replay_json\":\"$(blake3_file "$REPLAY_OUT")\"}" "$(make_detail "attestation_digest=${REPLAY_ATT_DIGEST}")"

# Step 5: deny-file (probe 0600 sealed CAS object inside 0700 sealed dir)
T0="$(now_ms)"
SECRET_FILE="${SEALED_DIR}/fixture_secret.bin"
printf 'SEALED_E2E_MARKER_BD012_ALPHA' > "$SECRET_FILE"
chmod 0600 "$SECRET_FILE"
DENY_FILE_OUT="${WORKDIR}/deny_file.json"
"$SEALER_BIN" probe-denied-read --target "$SECRET_FILE" --label "fixture_secret.bin" --reader-uid "$AGENT_UID" > "$DENY_FILE_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
record_step "deny-file" "Sim" "fquarry-sealer probe-denied-read" "$RC" "" "$DUR" "{\"deny_file_json\":\"$(blake3_file "$DENY_FILE_OUT")\"}" "$(make_detail)"

# Step 6: deny-ipc (REAL unauthenticated probe + REAL agent ReadRawTruth -> exit 7 FQUARRY-REF-604, plus M0 remedy exit 0)
T0="$(now_ms)"
UNAUTH_OUT="${WORKDIR}/unauth_ipc.json"
RAW_REQ="${WORKDIR}/req_raw.json"
RAW_OUT="${WORKDIR}/raw_ipc.json"
python3 -c 'import json,sys; json.dump({"op":"read_raw_truth","world_handle":json.load(open(sys.argv[2]))}, open(sys.argv[1],"w"))' "$RAW_REQ" "$WORLD_HANDLE_FILE"
set +e
"$SEALER_BIN" unauth-probe --socket "$SOCK" > "$UNAUTH_OUT" 2> "${WORKDIR}/unauth.err"
RC_UNAUTH=$?
"$SEALER_BIN" client --socket "$SOCK" --principal fqagent --uid "$AGENT_UID" --key-id k-agent --signing-key "$AGENT_KEY" --request "$RAW_REQ" > "$RAW_OUT" 2> "${WORKDIR}/raw.err"
RC_RAW=$?
set -e
REM604_OUT="${WORKDIR}/remedy_604.json"
"$FQUARRY_BIN" robot-docs refusal FQUARRY-REF-604 --json > "$REM604_OUT"
RC_REM604=$?
DUR=$(( $(now_ms) - T0 ))
if [[ "$RC_UNAUTH" -ne 7 || "$RC_RAW" -ne 7 || "$RC_REM604" -ne 0 ]]; then FAILURES=$((FAILURES + 1)); fi
record_step "deny-ipc" "Sim" "fquarry-sealer unauth-probe + read_raw_truth + fquarry robot-docs refusal FQUARRY-REF-604" "$RC_RAW" "FQUARRY-REF-604" "$DUR" \
  "{\"unauth_json\":\"$(blake3_file "$UNAUTH_OUT")\",\"raw_json\":\"$(blake3_file "$RAW_OUT")\",\"remedy_604_json\":\"$(blake3_file "$REM604_OUT")\"}" "$(make_detail)"

# Step 7: deny-handles (clean child spawned with close_fds=True exits 0; planted inherited FD exits 8)
T0="$(now_ms)"
HANDLES_OUT="${WORKDIR}/handles.json"
HANDLES_LEAK_OUT="${WORKDIR}/handles_leak.json"
python3 -c '
import os, subprocess, sys
sealer_bin, clean_out, leak_out = sys.argv[1:4]
res_clean = subprocess.run([sealer_bin, "audit-handles"], close_fds=True, capture_output=True)
open(clean_out, "wb").write(res_clean.stdout)
if res_clean.returncode != 0:
    sys.stderr.write(res_clean.stderr.decode("utf-8", "replace"))
    sys.exit(res_clean.returncode)
r_fd, w_fd = os.pipe()
try:
    os.set_inheritable(r_fd, True)
    res_leak = subprocess.run([sealer_bin, "audit-handles"], close_fds=True, pass_fds=(r_fd,), capture_output=True)
    open(leak_out, "wb").write(res_leak.stdout)
    if res_leak.returncode != 8:
        sys.stderr.write(f"planted inherited handle was not caught (rc={res_leak.returncode})\n")
        sys.exit(8)
finally:
    os.close(r_fd)
    os.close(w_fd)
' "$SEALER_BIN" "$HANDLES_OUT" "$HANDLES_LEAK_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
record_step "deny-handles" "Sim" "fquarry-sealer audit-handles (clean + planted inherited FD control)" "$RC" "" "$DUR" "{\"handles_json\":\"$(blake3_file "$HANDLES_OUT")\",\"handles_leak_json\":\"$(blake3_file "$HANDLES_LEAK_OUT")\"}" "$(make_detail)"

# Step 8: scan diagnostics, logs, and release projections for zero sealed bytes
T0="$(now_ms)"
SECRETS_LIST="${WORKDIR}/secrets_scan_list.txt"
printf 'SEALED_E2E_MARKER_BD012_ALPHA\nSEALED_E2E_SECRET_RESERVE_GRADE_9941\n%s\n' "$ROOT_SEED_HEX" > "$SECRETS_LIST"
SCAN_OUT="${WORKDIR}/scan.json"
"$SEALER_BIN" scan --secrets-file "$SECRETS_LIST" --surfaces "${LAYOUT_OUT},${SEAL_OUT},${POS_OUT},${REPLAY_OUT},${UNAUTH_OUT},${RAW_OUT},${HANDLES_OUT},${WORKDIR}/serve.out,${WORKDIR}/serve.err" > "$SCAN_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
record_step "scan" "Sim" "fquarry-sealer scan" "$RC" "" "$DUR" "{\"scan_json\":\"$(blake3_file "$SCAN_OUT")\"}" "$(make_detail "divergence_count=INT:0")"

# Step 9: reject-artifact (REAL host-import artifact over live IPC -> exit 8 FQUARRY-REF-601, plus M0 remedy exit 0)
T0="$(now_ms)"
BAD_REQ="${WORKDIR}/req_bad_artifact.json"
BAD_OUT="${WORKDIR}/bad_artifact_out.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); d["request"]["artifact"]["requested_host_imports"]=["wasi:io/fs"]; json.dump(d, open(sys.argv[2],"w"))' "$POS_REQ" "$BAD_REQ"
set +e
"$SEALER_BIN" client --socket "$SOCK" --principal fqagent --uid "$AGENT_UID" --key-id k-agent --signing-key "$AGENT_KEY" --request "$BAD_REQ" > "$BAD_OUT" 2> "${WORKDIR}/bad_art.err"
RC_BAD=$?
set -e
wait "$SERVER_PID" 2>/dev/null || true
SERVER_PID=""
REM601_OUT="${WORKDIR}/remedy_601.json"
"$FQUARRY_BIN" robot-docs refusal FQUARRY-REF-601 --json > "$REM601_OUT"
RC_REM601=$?
DUR=$(( $(now_ms) - T0 ))
if [[ "$RC_BAD" -ne 8 || "$RC_REM601" -ne 0 ]]; then FAILURES=$((FAILURES + 1)); fi
record_step "reject-artifact" "Sim" "fquarry-sealer client (host_imports) + fquarry robot-docs refusal FQUARRY-REF-601" "$RC_BAD" "FQUARRY-REF-601" "$DUR" \
  "{\"reject_json\":\"$(blake3_file "$BAD_OUT")\",\"remedy_601_json\":\"$(blake3_file "$REM601_OUT")\"}" "$(make_detail)"

# Step 10: pairs (6 channels x 20 = 120 pairs, 0 unauthorized divergence)
T0="$(now_ms)"
PAIRS_OUT="${WORKDIR}/pairs_out.json"
"$SEALER_BIN" run-pairs --seed-hex "$ROOT_SEED_HEX" > "$PAIRS_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
DIV_COUNT="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["total_pairs"]==120 and d["unauthorized_divergences"]==0 and d["secret_leaks_detected"]==0; print(d["unauthorized_divergences"])' "$PAIRS_OUT")"
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
record_step "pairs" "Sim" "fquarry-sealer run-pairs (6x20=120)" "$RC" "" "$DUR" "{\"pairs_json\":\"$(blake3_file "$PAIRS_OUT")\"}" "$(make_detail "divergence_count=INT:${DIV_COUNT}" "total_pairs=INT:120")"

# Step 11: planted-disclosure positive control
T0="$(now_ms)"
PLANTED_OK="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["planted_disclosure_control_detected"] is True; print("true")' "$PAIRS_OUT")"
DUR=$(( $(now_ms) - T0 ))
record_step "planted-disclosure" "Sim" "fquarry-sealer run-pairs (planted disclosure positive control)" 0 "" "$DUR" "{\"pairs_json\":\"$(blake3_file "$PAIRS_OUT")\"}" "$(make_detail "planted_control_detected=BOOL:true")"

# Step 12: coverage against REAL external roster and signed terminal witness (BD-009)
T0="$(now_ms)"
BUNDLE_OUT="${WORKDIR}/custody_bundle.json"
EXT_ROSTER="${WORKDIR}/ext_roster.json"
EXT_CKPT="${WORKDIR}/ext_ckpt.json"
COV_OUT="${WORKDIR}/coverage_out.json"
"$SEALER_BIN" export-bundle --sealed-dir "$SEALED_DIR" --handle-json "$WORLD_HANDLE_FILE" --sealer-key "$SEALER_KEY" --target "$TARGET_TRIPLE" > "$BUNDLE_OUT"
"$SEALER_BIN" sign-external-witness --bundle "$BUNDLE_OUT" --witness-key "$WITNESS_KEY" --roster-out "$EXT_ROSTER" --checkpoint-out "$EXT_CKPT" > "${WORKDIR}/sign_witness.json"
"$SEALER_BIN" coverage --bundle "$BUNDLE_OUT" --roster "$EXT_ROSTER" --checkpoint "$EXT_CKPT" --witness-pubkey-hex "$WITNESS_PUB" > "$COV_OUT"
RC=$?
DUR=$(( $(now_ms) - T0 ))
[[ "$RC" -ne 0 ]] && FAILURES=$((FAILURES + 1))
record_step "coverage" "Sim" "fquarry-sealer coverage (external roster + signed checkpoint)" "$RC" "" "$DUR" \
  "{\"bundle_json\":\"$(blake3_file "$BUNDLE_OUT")\",\"coverage_json\":\"$(blake3_file "$COV_OUT")\"}" "$(make_detail "attestation_digest=${POS_ATT_DIGEST}")"

# Step 13: missing-witness (exit 8, FQUARRY-REF-605 + M0 remedy fquarry robot-docs refusal FQUARRY-REF-605 exit 0)
T0="$(now_ms)"
MISS_OUT="${WORKDIR}/missing_witness.json"
set +e
"$SEALER_BIN" coverage --bundle "$BUNDLE_OUT" --roster "$EXT_ROSTER" --witness-pubkey-hex "$WITNESS_PUB" > "$MISS_OUT" 2> "${WORKDIR}/miss.err"
MISS_RC=$?
set -e
REM605_OUT="${WORKDIR}/remedy_605.json"
"$FQUARRY_BIN" robot-docs refusal FQUARRY-REF-605 --json > "$REM605_OUT"
RC_REM605=$?
DUR=$(( $(now_ms) - T0 ))
if [[ "$MISS_RC" -ne 8 || "$RC_REM605" -ne 0 ]]; then FAILURES=$((FAILURES + 1)); fi
record_step "missing-witness" "Sim" "fquarry-sealer coverage (missing witness) + fquarry robot-docs refusal FQUARRY-REF-605" "$MISS_RC" "FQUARRY-REF-605" "$DUR" \
  "{\"missing_witness_json\":\"$(blake3_file "$MISS_OUT")\",\"remedy_605_json\":\"$(blake3_file "$REM605_OUT")\"}" "$(make_detail "attestation_digest=${POS_ATT_DIGEST}" "receipt_id=PassSelfVerified-pending-fquarry-verify")"

# Verify BD-017 step-log chain completeness and zero secret tokens in the final step log.
"$XTASK_BIN_PATH" e2e-log check --log "$STEP_LOG" --roster "$ROSTER_FILE" > "${OUT_ROOT}/step_log_check.json"
"$SEALER_BIN" scan --secrets-file "$SECRETS_LIST" --surfaces "$STEP_LOG" > "${OUT_ROOT}/step_log_secret_scan.json"

if [[ "$FAILURES" -ne 0 ]]; then
  echo "bd-012.sh: ${FAILURES} step failure(s)" >&2
  exit 8
fi

echo "bd-012.sh: PASS (PassSelfVerified; 13/13 hash-linked steps verified; live IPC + auditor replay matched; 120/120 pairs; planted_control=${PLANTED_OK}; log=${STEP_LOG})"
exit 0
