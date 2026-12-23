#!/usr/bin/env bash
# BD-013 logged end-to-end verification script (WP-06, plan §§40.3, 40.5, 40.8, 41.2, 47).
#
# Writes one hash-linked §40.3 JSONL record per preregistered step through the BD-017
# step-log library (`xtask e2e-log begin|step|check`). Every verification step records
# `os_user`, `inputs_digest`, `bundle_id`, `verdict`, and `receipt_id` inside `detail`.
#
# Two-OS-user custody (AC 9 / ADR-VERIFY-06):
# - When `FQUARRY_PRODUCER_USER` and `FQUARRY_VERIFIER_USER` are set to two distinct OS
#   users (and `sudo -n -u` is permitted on the host), the verifier user creates its own
#   directory (mode 0700, under `${FQUARRY_VERIFIER_TMPDIR:-/tmp}`), `trust_root.json` is
#   installed there under verifier ownership (mode 0600, unreadable/unwritable by producer),
#   and `fquarry-verify` runs as `$FQUARRY_VERIFIER_USER`. The producer owns no directory
#   on the trust-root path, so it cannot replace or relink the trust root.
# - A provisioning failure exits 5 (foundation I/O) or 7 (custody/authorization) with a
#   `BD-013 PROVISIONING FAILED` message, never 1.
# - Run the script as `$FQUARRY_PRODUCER_USER`: that user builds the bundles.
# - On a single-OS-user workstation, this script uses distinct Ed25519 producer, witness,
#   and verifier principals, runs locally, and honestly records `custody_mode` as
#   `single_os_user_local_pass_self_verified` (AC 9 remains pending a two-user runner;
#   single-user runs never claim cross-UID custody).
#
# The last step needs Linux with `bwrap` and `strace`: it reruns the gate with no network and nothing
# writable. `$BD013_OUT_DIR` keeps the step log and what a second verifier run needs: the positive
# bundle, the trust root and the first report.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

RUN_ID="${BD013_RUN_ID:-bd-013-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD013_OUT_DIR:-${REPO_ROOT}/runs/bd-013/${RUN_ID}}"
STEP_LOG="${BD013_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"
KNOWN_ANSWERS="${REPO_ROOT}/crates/fquarry-verify/tests/fixtures/toy_gate_known_answers.json"

mkdir -p "$OUT_ROOT" || {
  echo "BD-013 PROVISIONING FAILED (exit 5): cannot create output directory ${OUT_ROOT}" >&2
  exit 5
}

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

# Binaries come from `${CARGO_TARGET_DIR:-target}/debug`, or XTASK_BIN / FQUARRY_VERIFY_BIN, and
# are reused as-is. rch does not copy worker-built binaries back to a host of another OS
# (RCH-E327), so on such a host build and run in ONE rch job, on the worker that built them
# (`--job` syncs the working tree and passes paths verbatim: send no local CARGO_TARGET_DIR):
#   rch exec --job -- env -u CARGO_TARGET_DIR \
#     bash -c 'cargo build -p xtask -p fquarry-verify --bin xtask --bin fquarry-verify && tests/e2e/bd-013.sh'
BIN_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/debug"
XTASK_BIN_PATH="$(resolve_bin "${XTASK_BIN:-${BIN_DIR}/xtask}")"
VERIFY_BIN="$(resolve_bin "${FQUARRY_VERIFY_BIN:-${BIN_DIR}/fquarry-verify}")"

# Never invoke a local cargo bypass: use pre-built binaries or offload compilation via `rch`.
if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" ]]; then
  if command -v rch >/dev/null 2>&1; then
    # `--bin` selects across every `-p` package: name both binaries or xtask's is never built.
    RCH_REQUIRE_REMOTE=1 rch exec -- cargo build -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" -p xtask -p fquarry-verify --bin xtask --bin fquarry-verify
  else
    echo "ERROR: pre-built binaries missing (${XTASK_BIN_PATH}, ${VERIFY_BIN}) and rch is unavailable. Build via rch or set XTASK_BIN and FQUARRY_VERIFY_BIN." >&2
    exit 5
  fi
fi
if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" ]]; then
  echo "ERROR: required binaries not executable after build (${XTASK_BIN_PATH}, ${VERIFY_BIN})" >&2
  exit 5
fi
XTASK_CMD=("$XTASK_BIN_PATH")

# Keep temporary staging strictly outside $REPO_ROOT to avoid dirtying source trees or rch syncs.
WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT")
    WORKDIR_BASE="/tmp"
    ;;
esac
mkdir -p "$WORKDIR_BASE" || {
  echo "BD-013 PROVISIONING FAILED (exit 5): cannot create work directory base ${WORKDIR_BASE}" >&2
  exit 5
}
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_013_XXXXXX")" || {
  echo "BD-013 PROVISIONING FAILED (exit 5): cannot create work directory under ${WORKDIR_BASE}" >&2
  exit 5
}
VERIFIER_DIR=""
TWO_USER_MODE="false"
for tool in bwrap strace; do
  command -v "$tool" >/dev/null || {
    echo "BD-013 PROVISIONING FAILED (exit 5): the offline step needs ${tool} (Linux)" >&2
    exit 5
  }
done

# shellcheck disable=SC2329
cleanup() {
  if [[ "$TWO_USER_MODE" == "true" && -n "$VERIFIER_DIR" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" chmod -R u+rwx "$VERIFIER_DIR" 2>/dev/null || true
    sudo -n -u "$VERIFIER_OS_USER" rm -rf "$VERIFIER_DIR" 2>/dev/null || true
  fi
  chmod -R u+rwx "$WORKDIR" 2>/dev/null || true
  rm -rf "$WORKDIR"
}
trap cleanup EXIT

provision_fail() {
  local code="$1"
  shift
  echo "BD-013 PROVISIONING FAILED (exit ${code}): $*" >&2
  exit "$code"
}

# Mode 0755 on WORKDIR lets a distinct verifier OS user traverse to read the producer's bundles.
chmod 0755 "$WORKDIR" || provision_fail 5 "cannot chmod ${WORKDIR}"
BUNDLES_DIR="${WORKDIR}/bundles"
mkdir -p "$BUNDLES_DIR" || provision_fail 5 "cannot create ${BUNDLES_DIR}"
chmod 0755 "$BUNDLES_DIR" || provision_fail 5 "cannot chmod ${BUNDLES_DIR}"

CURRENT_USER="$(id -un)"
PRODUCER_OS_USER="${FQUARRY_PRODUCER_USER:-$CURRENT_USER}"
VERIFIER_OS_USER="${FQUARRY_VERIFIER_USER:-$CURRENT_USER}"
CUSTODY_MODE="single_os_user_local_pass_self_verified"
[[ "$PRODUCER_OS_USER" == "$CURRENT_USER" ]] ||
  provision_fail 7 "run this script as ${PRODUCER_OS_USER}; ${CURRENT_USER} would build the bundles"
if [[ "$PRODUCER_OS_USER" != "$VERIFIER_OS_USER" ]]; then
  if sudo -n -u "$VERIFIER_OS_USER" true 2>/dev/null; then
    TWO_USER_MODE="true"
    CUSTODY_MODE="two_os_user_separated_custody"
  else
    echo "BD-013 WARNING: distinct FQUARRY_PRODUCER_USER/FQUARRY_VERIFIER_USER set, but non-interactive sudo unavailable; running honestly in single-user local mode." >&2
    PRODUCER_OS_USER="$CURRENT_USER"
    VERIFIER_OS_USER="$CURRENT_USER"
  fi
fi

# Run a command as the verifier OS user (two-user mode) or as the current user.
as_verifier() {
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" "$@"
  else
    "$@"
  fi
}

# Verifier-side directory for trust roots: owned by the verifier OS user, mode 0700. In
# two-user mode the verifier creates it outside the producer-owned WORKDIR (it could not
# create entries in WORKDIR, and a producer-owned parent would let the producer swap it).
if [[ "$TWO_USER_MODE" == "true" ]]; then
  VERIFIER_TMP_BASE="${FQUARRY_VERIFIER_TMPDIR:-/tmp}"
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${VERIFIER_TMP_BASE}/fquarry_bd_013_verifier_XXXXXX")" ||
    provision_fail 5 "verifier ${VERIFIER_OS_USER} cannot create its own directory under ${VERIFIER_TMP_BASE}"
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR" || provision_fail 5 "cannot create ${VERIFIER_DIR}"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" ||
  provision_fail 7 "cannot restrict verifier directory ${VERIFIER_DIR} to mode 0700 as ${VERIFIER_OS_USER}"
# The verifier reads staged trust roots and bundles from the producer's WORKDIR. A per-user 0700
# base (e.g. macOS TMPDIR) blocks traversal; say so here instead of failing later at install.
if [[ "$TWO_USER_MODE" == "true" ]] && ! sudo -n -u "$VERIFIER_OS_USER" test -x "$WORKDIR"; then
  provision_fail 5 "verifier ${VERIFIER_OS_USER} cannot traverse ${WORKDIR}; its base ${WORKDIR_BASE} must be traversable (e.g. TMPDIR=/tmp)"
fi

now_ms() {
  python3 -c 'import time; print(int(time.time() * 1000))'
}

ROSTER_FILE="${WORKDIR}/bd013_roster.json"
cat >"$ROSTER_FILE" <<'JSON'
{
  "schema": "fquarry.step_roster.v1",
  "roster_id": "bd-013-e2e-v1",
  "steps": [
    {"step": "build", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "provision-trust-root", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "build-toy-bundle", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-positive", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-omitted-step", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-reordered-step", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-duplicate-step", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-wrong-cut", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-extra-step", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-unregistered-runner", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-substituted-principal", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-pending-shortfall", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-missing-bundle", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-unreadable-trust-root", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-ineligible-controls", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-steplog-tamper", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]},
    {"step": "verify-offline-readonly", "world": "Replay", "required_detail_fields": ["os_user", "inputs_digest", "bundle_id", "verdict", "receipt_id"]}
  ]
}
JSON

# Initialize BD-017 hash-linked step log.
"${XTASK_CMD[@]}" e2e-log begin --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

record_step() {
  local step_name="$1"
  local cmd_str="$2"
  local exit_code="$3"
  local refusal_code="$4"
  local duration_ms="$5"
  local detail_json="$6"
  local out_digest_arg="${7:-}"

  local args=(
    e2e-log step
    --log "$STEP_LOG"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step_name"
    --world Replay
    --command "$cmd_str"
    --exit-code "$exit_code"
    --duration-ms "$duration_ms"
    --detail-json "$detail_json"
  )
  if [[ -n "$refusal_code" ]]; then
    args+=(--refusal-code "$refusal_code")
  fi
  if [[ -n "$out_digest_arg" ]]; then
    args+=(--output-digest "$out_digest_arg")
  fi
  "${XTASK_CMD[@]}" "${args[@]}" >/dev/null
}

# Step 1: verify pre-built binaries
t0="$(now_ms)"
INPUTS_DIGEST="$(python3 -c '
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    print(json.load(f)["input"]["digest"])
' "$KNOWN_ANSWERS")" || provision_fail 5 "cannot read the input digest from ${KNOWN_ANSWERS}"
t1="$(now_ms)"
record_step "build" "verify pre-built fquarry-verify and xtask binaries" 0 "" "$((t1 - t0))" \
  "{\"os_user\":\"${CURRENT_USER}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"inputs_digest\":\"${INPUTS_DIGEST}\",\"bundle_id\":\"none\",\"verdict\":\"built\",\"receipt_id\":\"none\"}"

# Step 2 & 3: independently generate trust root + signed bundles + signed witnesses in Python
# (pure RFC 8032 Ed25519 + b3sum/pure-Python BLAKE3-256 + RFC 8785 JCS; zero SHA-256 fallback).
GEN_SCRIPT="${WORKDIR}/gen_fixtures.py"
cat >"$GEN_SCRIPT" <<'PY' || provision_fail 5 "cannot write fixture generator ${GEN_SCRIPT}"
import hashlib, json, os, struct, subprocess, sys

def blake3_hex(data: bytes) -> str:
    try:
        p = subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True)
        return p.stdout.decode("utf-8").strip()
    except FileNotFoundError:
        pass
    IV = [
        0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
        0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
    ]
    MSG_PERM = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
    CHUNK_START, CHUNK_END, PARENT, ROOT = 1, 2, 4, 8
    def rotr(x, n): return ((x >> n) | ((x << (32 - n)) & 0xFFFFFFFF)) & 0xFFFFFFFF
    def g(s, a, b, c, d, mx, my):
        s[a] = (s[a] + s[b] + mx) & 0xFFFFFFFF; s[d] = rotr(s[d] ^ s[a], 16)
        s[c] = (s[c] + s[d]) & 0xFFFFFFFF; s[b] = rotr(s[b] ^ s[c], 12)
        s[a] = (s[a] + s[b] + my) & 0xFFFFFFFF; s[d] = rotr(s[d] ^ s[a], 8)
        s[c] = (s[c] + s[d]) & 0xFFFFFFFF; s[b] = rotr(s[b] ^ s[c], 7)
    def compress(cv, bw, counter, blen, flags):
        s = list(cv) + IV[:4] + [counter & 0xFFFFFFFF, (counter >> 32) & 0xFFFFFFFF, blen, flags]
        m = list(bw)
        for r in range(7):
            g(s,0,4,8,12,m[0],m[1]); g(s,1,5,9,13,m[2],m[3])
            g(s,2,6,10,14,m[4],m[5]); g(s,3,7,11,15,m[6],m[7])
            g(s,0,5,10,15,m[8],m[9]); g(s,1,6,11,12,m[10],m[11])
            g(s,2,7,8,13,m[12],m[13]); g(s,3,4,9,14,m[14],m[15])
            if r < 6: m = [m[i] for i in MSG_PERM]
        for i in range(8):
            s[i] ^= s[i + 8]; s[i + 8] ^= cv[i]
        return s
    def words(blk): return list(struct.unpack("<16I", blk + b"\x00" * (64 - len(blk))))
    def chunk_out(chunk, counter):
        cv = list(IV)
        if not chunk: return (cv, [0]*16, counter, 0, CHUNK_START | CHUNK_END)
        off = 0
        while off < len(chunk):
            blk = chunk[off:off+64]
            flags = (CHUNK_START if off == 0 else 0) | (CHUNK_END if off + 64 >= len(chunk) else 0)
            bw = words(blk)
            if off + 64 >= len(chunk): return (cv, bw, counter, len(blk), flags)
            cv = compress(cv, bw, counter, len(blk), flags)[:8]
            off += 64
    def parent_out(l, r): return (list(IV), list(l) + list(r), 0, 64, PARENT)
    def out_cv(o): return compress(*o)[:8]
    if len(data) <= 1024:
        o = chunk_out(data, 0)
        rw = compress(o[0], o[1], o[2], o[3], o[4] | ROOT)[:8]
        return b"".join(struct.pack("<I", w) for w in rw).hex()
    stack = []
    total_chunks = (len(data) + 1023) // 1024
    for idx in range(total_chunks):
        chunk = data[idx*1024:(idx+1)*1024]
        if idx == total_chunks - 1:
            o = chunk_out(chunk, idx)
            while stack: o = parent_out(stack.pop(), out_cv(o))
            rw = compress(o[0], o[1], o[2], o[3], o[4] | ROOT)[:8]
            return b"".join(struct.pack("<I", w) for w in rw).hex()
        cv = out_cv(chunk_out(chunk, idx))
        cnt = idx + 1
        while (cnt & 1) == 0:
            cv = out_cv(parent_out(stack.pop(), cv))
            cnt >>= 1
        stack.append(cv)

# Pure-Python RFC 8032 Ed25519
Q = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = (-121665 * pow(121666, Q - 2, Q)) % Q
I = pow(2, (Q - 1) // 4, Q)
def inv(x): return pow(x, Q - 2, Q)
def xrec(y):
    xx = (y*y - 1) * inv(D*y*y + 1)
    x = pow(xx, (Q + 3) // 8, Q)
    if (x*x - xx) % Q != 0: x = (x * I) % Q
    if x % 2 != 0: x = Q - x
    return x
BY = 4 * inv(5) % Q
BX = xrec(BY)
BP = (BX, BY, 1, (BX * BY) % Q)
def eadd(P, R):
    X1,Y1,Z1,T1 = P; X2,Y2,Z2,T2 = R
    A = ((Y1-X1)*(Y2-X2)) % Q; B = ((Y1+X1)*(Y2+X2)) % Q
    C = (2*T1*T2*D) % Q; D_ = (2*Z1*Z2) % Q
    E = (B-A) % Q; F = (D_-C) % Q; G = (D_+C) % Q; H_ = (B+A) % Q
    return ((E*F)%Q, (G*H_)%Q, (F*G)%Q, (E*H_)%Q)
def smul(P, e):
    R = (0, 1, 1, 0)
    while e:
        if e & 1: R = eadd(R, P)
        P = eadd(P, P); e >>= 1
    return R
def encpt(P):
    zi = inv(P[2]); x = (P[0]*zi)%Q; y = (P[1]*zi)%Q
    return (y | ((x & 1) << 255)).to_bytes(32, "little")
def ed25519_sign(seed32: bytes, msg: bytes):
    h = hashlib.sha512(seed32).digest()
    a = int.from_bytes(h[:32], "little")
    a = (a & ((1 << 254) - 8)) | (1 << 254)
    pk = encpt(smul(BP, a))
    r = int.from_bytes(hashlib.sha512(h[32:] + msg).digest(), "little") % L
    R = encpt(smul(BP, r))
    k = int.from_bytes(hashlib.sha512(R + pk + msg).digest(), "little") % L
    S = (r + k * a) % L
    return pk.hex(), (R + S.to_bytes(32, "little")).hex()

def jcs(obj) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")

def preimage(tag: bytes, schema: str, purpose: str, body: dict) -> bytes:
    payload = {"codec": "rfc8785-jcs-v1", "schema": schema, "purpose": purpose, "body": body}
    return struct.pack(">Q", len(tag)) + tag + jcs(payload)

known_answers_path = sys.argv[1]
bundles_dir = sys.argv[2]
staging_trust_dir = sys.argv[3]
two_user = sys.argv[4] == "true"

with open(known_answers_path, "r", encoding="utf-8") as f:
    ka = json.load(f)

producer_seed = bytes([0x51] * 32)
witness_seed = bytes([0x62] * 32)
authority_seed = bytes([0x73] * 32)
rogue_seed = bytes([0x99] * 32)

producer_pk_hex, _ = ed25519_sign(producer_seed, b"")
witness_pk_hex, _ = ed25519_sign(witness_seed, b"")
authority_pk_hex, _ = ed25519_sign(authority_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd013-e2e-clean-tree"),
    "generated_sources": [],
    "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
    "build_scripts_and_proc_macros": [],
    "toolchain": toolchain,
    "lock_checksums": blake3_hex(b"Cargo.lock:m0"),
    "feature_union": blake3_hex(b"features:default"),
    "runner": {
        "kind": "RchWorker",
        "host": "rch-worker-01.local",
        "toolchain": toolchain,
        "clean_input_manifest": None,
    },
}
manifest_digest = blake3_hex(jcs(manifest))
runner_receipt = {
    "kind": "RchWorker",
    "host": "rch-worker-01.local",
    "toolchain": toolchain,
    "clean_input_manifest": manifest_digest,
}
runner_id_digest = blake3_hex(jcs({
    "host": runner_receipt["host"],
    "kind": runner_receipt["kind"],
    "toolchain": runner_receipt["toolchain"],
}))

steps_names = [
    "toy_step_01_prepare_inputs",
    "toy_step_02_exact_balance",
    "toy_step_03_seal_summary",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": ka["roster_id"],
    "steps": [
        {"step": s, "world": "Replay", "required_detail_fields": ["cut"]}
        for s in steps_names
    ],
}
assert blake3_hex(jcs(roster)) == ka["roster_digest"], "roster_digest mismatch"

expected_steps = [
    {"step": s, "expected_cut": ka["cut"], "expected_world": "Replay", "expected_exit_code": None}
    for s in steps_names
]

stage_body = {
    "gate": ka["gate_id"],
    "scope": "bd-013-e2e-toy-gate",
    "determinism_class": "BitwisePortable",
    "operating_characteristic": {
        "Deterministic": {
            "expected_roster": ka["roster_digest"],
            "mutated_controls": ka["mutated_controls_digest"],
        }
    },
    "expected_roster": roster,
    "expected_steps": expected_steps,
    "terminal_position": "3",
    "comparison_rule": {"kind": "exact_digest"},
    "runner_digest": runner_id_digest,
    "allowed_runner_kinds": ["RchWorker"],
    "allowed_runner_hosts": ["rch-worker-01.local"],
    "allowed_args": [
        {"flag": "--mode", "allowed_values": ["deterministic"]},
        {"flag": "--cut", "allowed_values": [ka["cut"]]},
    ],
    "allowed_oracles": ["b3sum-1.8.7-cli"],
    "allowed_observations": [],
    "registered_entrypoint": {"kind": "builtin_toy_gate_v1"},
    "expected_outputs": ka["expected_outputs"],
    "require_custody": True,
    "require_recomputation": True,
    "require_implementation": True,
    "require_empirical_measurement": False,
    "max_support_level": "external_deterministic_control",
}
stage_digest = blake3_hex(jcs(stage_body))
stage = dict(stage_body)
stage["registered_stage"] = stage_digest

def build_trust_root(verifier_principal: str, sign_ext: bool):
    root = {
        "schema": "fquarry.trust_root.v1",
        "trust_root_id": "bd-013-e2e-trust-root",
        "verifier_principal": verifier_principal,
        "external_provenance": {
            "authority": "owner-two-user-runner",
            "key_ceremony_digest": blake3_hex(b"bd013-ceremony"),
            "issued_at_utc": "2026-11-30T00:00:00Z",
            "root_signature": None,
        } if sign_ext else None,
        "trusted_principals": [
            {
                "principal": "fquarry-producer-e2e",
                "key_id": "producer-e2e-key-1",
                "algorithm": "ed25519",
                "public_key_hex": producer_pk_hex,
            }
        ],
        "trusted_witness_keys": [
            {
                "principal": "witness-clock-e2e",
                "key_id": "witness-e2e-key-1",
                "algorithm": "ed25519",
                "public_key_hex": witness_pk_hex,
            }
        ],
        "stages": [stage],
    }
    if sign_ext:
        ext = root["external_provenance"]
        body = {
            "external_authority": ext["authority"],
            "external_issued_at_utc": ext["issued_at_utc"],
            "external_key_ceremony_digest": ext["key_ceremony_digest"],
            "schema": root["schema"],
            "stages": root["stages"],
            "trust_root_id": root["trust_root_id"],
            "trusted_principals": root["trusted_principals"],
            "trusted_witness_keys": root["trusted_witness_keys"],
            "verifier_principal": root["verifier_principal"],
        }
        pre = preimage(b"fquarry.verify.trust_root.sig.v1", "fquarry.trust_root.v1", "trust_root_external_provenance_v1", body)
        _, sig_hex = ed25519_sign(authority_seed, pre)
        ext["root_signature"] = {
            "algorithm": "ed25519",
            "key_id": "authority-e2e-key-1",
            "signature_hex": sig_hex,
        }
    return root

trust_root_bytes = jcs(build_trust_root("fquarry-verifier-e2e", two_user))
trust_root_digest = blake3_hex(trust_root_bytes)
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(trust_root_bytes)

same_principal_root_bytes = jcs(build_trust_root("fquarry-producer-e2e", False))
with open(os.path.join(staging_trust_dir, "trust_root_same_principal.json"), "wb") as f:
    f.write(same_principal_root_bytes)

def sign_witness(witness: dict, seed=witness_seed, key_id="witness-e2e-key-1"):
    payload = {k: v for k, v in witness.items() if k != "signature"}
    pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", payload)
    _, sig_hex = ed25519_sign(seed, pre)
    witness["signature"] = {
        "algorithm": "ed25519",
        "key_id": key_id,
        "signature_hex": sig_hex,
    }
    return witness

def chain_steps(pairs):
    prev = ka["genesis_prev_toy_run_001"]
    out = []
    out_by_name = {o["name"]: o["digest"] for o in ka["expected_outputs"]}
    for idx, (step_name, cut) in enumerate(pairs):
        rec = {
            "run_id": ka["run_id"],
            "step": step_name,
            "world": "Replay",
            "command": f"toy-gate-v1 --step {step_name}",
            "argv_digest": blake3_hex(step_name.encode("utf-8")),
            "exit_code": 0,
            "refusal_code": None,
            "duration_ms": "1",
            "output_digests": ({step_name: out_by_name[step_name]} if step_name in out_by_name else {}),
            "detail": {"cut": cut},
            "seq": str(idx),
            "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        out.append(rec)
    return out

def finalize_bundle(bundle, seed, key_id="producer-e2e-key-1"):
    payload = {k: v for k, v in bundle.items() if k not in ("bundle_id", "signature")}
    bid = blake3_hex(jcs(payload))
    bundle["bundle_id"] = bid
    body = {
        "bundle_id": bid,
        "gate": bundle["gate"],
        "producer": bundle["producer"],
        "registered_stage": bundle["registered_stage"],
    }
    pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", body)
    _, sig_hex = ed25519_sign(seed, pre)
    bundle["signature"] = {
        "algorithm": "ed25519",
        "key_id": key_id,
        "signature_hex": sig_hex,
    }
    return bundle

def content_digest(bundle):
    # B2 content binding: BLAKE3 over JCS of the bundle minus bundle_id, signature,
    # coverage_witness and witness_payload, tagged with content_schema (no digest cycle).
    content = {k: v for k, v in bundle.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    return blake3_hex(jcs(content))

def base_bundle():
    steps = chain_steps([(s, ka["cut"]) for s in steps_names])
    witness = {
        "schema": "fquarry.coverage_witness.v2",
        "expected_roster_digest": ka["roster_digest"],
        "window_start": "1700000000000000000",
        "window_end": "1700000060000000000",
        "observed_at": "1700000030000000000",
        "terminal_position": "3",
        "information_target": "3",
        "information_observed": "3",
        "witness_principal": "witness-clock-e2e",
        "pending_needs": [],
        # Run binding (B2): the witnessed run's id and step-log hash-chain head.
        "run_id": ka["run_id"],
        "step_log_head": blake3_hex(jcs(steps[-1])),
    }
    bundle = {
        "schema": "fquarry.verify_bundle.v1",
        "bundle_id": "0" * 64,
        "gate": ka["gate_id"],
        "registered_stage": stage_digest,
        "coverage_witness": blake3_hex(jcs(witness)),
        "witness_payload": witness,
        "pins": {
            "toolchain": toolchain,
            "components": [
                {
                    "name": "fquarry-verify",
                    "commit": "0123456789abcdef0123456789abcdef01234567",
                    "binary_digest": blake3_hex(b"fquarry-verify-e2e"),
                }
            ],
            "unpinned": False,
        },
        # Deep copies: a control that mutates its bundle (e.g. stand_in provenance) must not leak
        # into the shared known answers and so into every bundle generated after it.
        "inputs": [json.loads(json.dumps(ka["input"]))],
        "steps": steps,
        "outputs": json.loads(json.dumps(ka["expected_outputs"])),
        "producer": "fquarry-producer-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-e2e", "storage": "file:///spool/e2e/bundle.json"}},
            {"Recomputation": {"pinned_inputs": ka["pinned_inputs_vec_digest"]}},
            {"Implementation": {"oracle": "b3sum-1.8.7-cli", "derivation": ka["oracle_derivation_digest"]}},
        ],
        "runner": dict(runner_receipt),
        "clean_build_manifest": json.loads(json.dumps(manifest)),
        "declared_support": "external_deterministic_control" if two_user else "local_deterministic_control",
        "argv": ["--mode", "deterministic", "--cut", ka["cut"]],
        "signature": {"algorithm": "ed25519", "key_id": "producer-e2e-key-1", "signature_hex": "0" * 128},
    }
    # The witness attests the finished content; the bundle then commits to the signed witness.
    witness["bundle_content_digest"] = content_digest(bundle)
    sign_witness(witness)
    bundle["coverage_witness"] = blake3_hex(jcs(witness))
    return bundle

def write_bundle(name, b, seed=producer_seed):
    finalize_bundle(b, seed)
    p = os.path.join(bundles_dir, f"{name}.json")
    with open(p, "wb") as f:
        f.write(jcs(b))
    os.chmod(p, 0o644)
    return b["bundle_id"]

pos_id = write_bundle("positive", base_bundle())

b = base_bundle()
b["steps"] = chain_steps([(steps_names[0], ka["cut"]), (steps_names[2], ka["cut"])])
write_bundle("omitted", b)

b = base_bundle()
b["steps"] = chain_steps([(steps_names[0], ka["cut"]), (steps_names[2], ka["cut"]), (steps_names[1], ka["cut"])])
write_bundle("reordered", b)

b = base_bundle()
b["steps"] = chain_steps([(steps_names[0], ka["cut"]), (steps_names[0], ka["cut"]), (steps_names[1], ka["cut"]), (steps_names[2], ka["cut"])])
write_bundle("duplicate", b)

b = base_bundle()
b["steps"] = chain_steps([(steps_names[0], ka["cut"]), (steps_names[1], "m0-wrong-cut-999"), (steps_names[2], ka["cut"])])
write_bundle("wrong_cut", b)

b = base_bundle()
b["steps"] = chain_steps([(s, ka["cut"]) for s in steps_names] + [("toy_step_04_extra", ka["cut"])])
write_bundle("extra_step", b)

b = base_bundle()
b["runner"]["host"] = "rogue-worker-99.local"
b["clean_build_manifest"]["runner"]["host"] = "rogue-worker-99.local"
b["runner"]["clean_input_manifest"] = blake3_hex(jcs(b["clean_build_manifest"]))
write_bundle("unregistered_runner", b)

b = base_bundle()
write_bundle("substituted_principal", b, seed=rogue_seed)

b = base_bundle()
b["witness_payload"]["information_observed"] = "2"
sign_witness(b["witness_payload"])
b["coverage_witness"] = blake3_hex(jcs(b["witness_payload"]))
write_bundle("pending_shortfall", b)

b = base_bundle()
b["pins"]["unpinned"] = True
write_bundle("ineligible_unpinned", b)

b = base_bundle()
b["inputs"][0]["provenance"] = "stand_in"
write_bundle("ineligible_stand_in", b)

b = base_bundle()
b["runner"]["clean_input_manifest"] = None
b["clean_build_manifest"] = None
write_bundle("ineligible_missing_manifest", b)

b = base_bundle()
b["steps"][1]["seq"] = "2"
b["steps"][2]["seq"] = "3"
write_bundle("steplog_gap", b)

b = base_bundle()
b["steps"][1]["seq"], b["steps"][2]["seq"] = "2", "1"
write_bundle("steplog_reorder", b)

b = base_bundle()
b["steps"][1]["seq"] = "0"
write_bundle("steplog_duplicate", b)

b = base_bundle()
b["steps"][2]["prev"] = blake3_hex(b"broken-link")
write_bundle("steplog_broken_hash", b)

print(f"{pos_id}|{trust_root_digest}|{authority_pk_hex}")
PY

t0="$(now_ms)"
STAGING_TRUST_DIR="${WORKDIR}/trust_staging"
mkdir -p "$STAGING_TRUST_DIR" || provision_fail 5 "cannot create ${STAGING_TRUST_DIR}"
chmod 0755 "$STAGING_TRUST_DIR" || provision_fail 5 "cannot chmod ${STAGING_TRUST_DIR}"
GEN_OUT="$(python3 "$GEN_SCRIPT" "$KNOWN_ANSWERS" "$BUNDLES_DIR" "$STAGING_TRUST_DIR" "$TWO_USER_MODE")" ||
  provision_fail 5 "fixture generation (${GEN_SCRIPT}) failed; see its stderr above"
IFS='|' read -r POS_BUNDLE_ID TRUST_DIGEST AUTHORITY_PK_HEX <<<"$GEN_OUT"

TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
TRUST_ROOT_SAME="${VERIFIER_DIR}/trust_root_same_principal.json"
# The staged copies hold only public keys and digests; the verifier user must be able to read them.
chmod 0644 "${STAGING_TRUST_DIR}/trust_root.json" "${STAGING_TRUST_DIR}/trust_root_same_principal.json" ||
  provision_fail 5 "cannot make staged trust roots readable in ${STAGING_TRUST_DIR}"
# Install trust roots owned strictly by $VERIFIER_OS_USER (mode 0600) inside its own 0700 directory.
as_verifier install -m 0600 "${STAGING_TRUST_DIR}/trust_root.json" "$TRUST_ROOT" ||
  provision_fail 7 "verifier ${VERIFIER_OS_USER} could not install ${TRUST_ROOT}"
as_verifier install -m 0600 "${STAGING_TRUST_DIR}/trust_root_same_principal.json" "$TRUST_ROOT_SAME" ||
  provision_fail 7 "verifier ${VERIFIER_OS_USER} could not install ${TRUST_ROOT_SAME}"
install -m 0644 "${BUNDLES_DIR}/positive.json" "${STAGING_TRUST_DIR}/trust_root.json" "$OUT_ROOT" ||
  provision_fail 5 "cannot keep the positive bundle and its trust root in ${OUT_ROOT}"
if [[ "$TWO_USER_MODE" == "true" ]]; then
  rm -f "${STAGING_TRUST_DIR}/trust_root.json" "${STAGING_TRUST_DIR}/trust_root_same_principal.json"
fi
t1="$(now_ms)"

record_step "provision-trust-root" "provision verifier-owned trust_root.json (mode 0600)" 0 "" "$((t1 - t0))" \
  "{\"os_user\":\"${VERIFIER_OS_USER}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"inputs_digest\":\"${INPUTS_DIGEST}\",\"bundle_id\":\"none\",\"verdict\":\"provisioned\",\"receipt_id\":\"none\"}" \
  "trust_root=${TRUST_DIGEST}"

record_step "build-toy-bundle" "generate Ed25519-signed positive, witness-signed, and mutated toy VerifyBundles" 0 "" 1 \
  "{\"os_user\":\"${PRODUCER_OS_USER}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"inputs_digest\":\"${INPUTS_DIGEST}\",\"bundle_id\":\"${POS_BUNDLE_ID}\",\"verdict\":\"built\",\"receipt_id\":\"none\"}" \
  "positive_bundle_id=${POS_BUNDLE_ID}"

# With no network interface but loopback, with every file system read-only and with an empty environment.
OFFLINE=(bwrap --unshare-net --ro-bind / / --dev /dev --proc /proc env -i)
OFFLINE_TRACE="${WORKDIR}/offline.trace"

run_verifier() {
  local extra_env="$1"
  shift
  if [[ "$extra_env" == "offline" ]]; then
    as_verifier "${OFFLINE[@]}" strace -f -qq \
      -e trace='%network,openat,?open,?openat2,?creat,truncate,ftruncate,/^(rename|link|unlink|symlink|mkdir|mknod)' \
      "$VERIFY_BIN" "$@" 2>"$OFFLINE_TRACE"
    return
  fi
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" "$VERIFY_BIN" "$@"
  else
    "$VERIFY_BIN" "$@"
  fi
}

parse_envelope_fields() {
  python3 -c '
import json, sys
env = json.loads(sys.stdin.read())
data = env.get("data") or {}
verdict = data.get("verdict")
ref = (env.get("refusal") or {}).get("code", "")
inner = "none"
if isinstance(verdict, dict):
    vkind = next(iter(verdict.keys()))
    body = verdict[vkind]
    rcpt = body.get("independent_rerun", "none") if isinstance(body, dict) else "none"
    if vkind == "Pass":
        inner = "pass"
    elif vkind == "Pending":
        inner = "pending"
    elif vkind == "Ineligible" and isinstance(body, dict):
        inner = (body.get("why") or {}).get("kind", "unknown")
    elif vkind == "Fail" and isinstance(body, dict):
        reason = body.get("reason") or {}
        if reason.get("kind") == "step_coverage":
            inner = (reason.get("failure") or {}).get("kind", "step_coverage")
        else:
            inner = reason.get("kind", "unknown")
else:
    vkind = "OperationalError"
    rcpt = "none"
    inner = ref or "none"
bid = data.get("bundle_id") or "none"
print(f"{vkind}|{inner}|{bid}|{rcpt}|{ref}")
'
}

check_control() {
  local step_name="$1"
  local expected_exit="$2"
  local expected_verdict="$3"
  local expected_inner="$4"
  local env_mode="$5"
  shift 5

  local t_start t_end out_file rc parsed vkind inner bid rcpt ref
  t_start="$(now_ms)"
  out_file="${WORKDIR}/${step_name}.out.json"
  set +e
  run_verifier "$env_mode" "$@" >"$out_file"
  rc=$?
  set -e
  t_end="$(now_ms)"

  if [[ "$rc" -ne "$expected_exit" ]]; then
    echo "FAIL [${step_name}]: expected exit ${expected_exit}, got ${rc}" >&2
    cat "$out_file" >&2
    exit 8
  fi
  parsed="$(parse_envelope_fields <"$out_file")"
  IFS='|' read -r vkind inner bid rcpt ref <<<"$parsed"
  if [[ "$vkind" != "$expected_verdict" || "$inner" != "$expected_inner" ]]; then
    echo "FAIL [${step_name}]: expected (${expected_verdict}, ${expected_inner}), got (${vkind}, ${inner})" >&2
    cat "$out_file" >&2
    exit 8
  fi

  local detail
  detail="{\"os_user\":\"${VERIFIER_OS_USER}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"inputs_digest\":\"${INPUTS_DIGEST}\",\"bundle_id\":\"${bid}\",\"verdict\":\"${vkind}:${inner}\",\"receipt_id\":\"${rcpt}\"}"
  [[ "$step_name" != "verify-positive" ]] || install -m 0644 "$out_file" "$OUT_ROOT"
  record_step "$step_name" "fquarry-verify $*" "$rc" "$ref" "$((t_end - t_start))" "$detail"
}

# Steps 4..13: positive + all required negative/pending/missing controls with exact inner-kind checks
if [[ "$TWO_USER_MODE" == "true" ]]; then
  check_control "verify-positive" 0 "Pass" "pass" "normal" bundle --trust "$TRUST_ROOT" --authority-key "$AUTHORITY_PK_HEX" --json "${BUNDLES_DIR}/positive.json"
else
  check_control "verify-positive" 0 "Pass" "pass" "normal" bundle --trust "$TRUST_ROOT" --json "${BUNDLES_DIR}/positive.json"
fi
check_control "verify-omitted-step"          8 "Fail"             "omitted_step"          "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/omitted.json"
check_control "verify-reordered-step"        8 "Fail"             "reordered_step"        "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/reordered.json"
check_control "verify-duplicate-step"        8 "Fail"             "duplicate_step"        "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/duplicate.json"
check_control "verify-wrong-cut"             8 "Fail"             "wrong_cut"             "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/wrong_cut.json"
check_control "verify-extra-step"            8 "Fail"             "extra_step"            "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/extra_step.json"
check_control "verify-unregistered-runner"   8 "Fail"             "unregistered_runner"   "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/unregistered_runner.json"
check_control "verify-substituted-principal" 8 "Fail"             "substituted_principal" "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/substituted_principal.json"
check_control "verify-pending-shortfall"     4 "Pending"          "pending"               "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/pending_shortfall.json"
check_control "verify-missing-bundle"        5 "OperationalError" "FQUARRY-REF-235"       "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/nonexistent_bundle.json"

# Step 14: group-writable (0664) custody-unsafe trust root -> exit 7 / FQUARRY-REF-301
BAD_TRUST="${VERIFIER_DIR}/trust_root_group_writable.json"
as_verifier install -m 0664 "$TRUST_ROOT" "$BAD_TRUST" ||
  provision_fail 7 "verifier ${VERIFIER_OS_USER} could not install ${BAD_TRUST}"
check_control "verify-unreadable-trust-root" 7 "OperationalError" "FQUARRY-REF-301" "normal" bundle --trust "$BAD_TRUST" "${BUNDLES_DIR}/positive.json"
as_verifier chmod 0600 "$BAD_TRUST" 2>/dev/null || true

# Step 15: all 4 AC-12 Ineligible controls (distinct from Fail, exact inner kinds, real bundle IDs)
t0="$(now_ms)"
INELIGIBLE_BIDS=()
for item in \
  "unpinned_build:${TRUST_ROOT}:${BUNDLES_DIR}/ineligible_unpinned.json" \
  "stand_in_fixture:${TRUST_ROOT}:${BUNDLES_DIR}/ineligible_stand_in.json" \
  "same_principal:${TRUST_ROOT_SAME}:${BUNDLES_DIR}/positive.json" \
  "missing_clean_input_manifest:${TRUST_ROOT}:${BUNDLES_DIR}/ineligible_missing_manifest.json"; do
  IFS=':' read -r expected_why root_path bundle_path <<<"$item"
  set +e
  out_json="$(run_verifier "normal" bundle --trust "$root_path" "$bundle_path")"
  rc=$?
  set -e
  if [[ "$rc" -ne 8 ]]; then
    echo "FAIL [ineligible:${expected_why}]: expected exit 8, got ${rc}" >&2
    exit 8
  fi
  IFS='|' read -r vkind inner bid _ _ <<<"$(printf '%s' "$out_json" | parse_envelope_fields)"
  if [[ "$vkind" != "Ineligible" || "$inner" != "$expected_why" ]]; then
    echo "FAIL [ineligible:${expected_why}]: expected (Ineligible, ${expected_why}), got (${vkind}, ${inner})" >&2
    exit 8
  fi
  INELIGIBLE_BIDS+=("$bid")
done
# Also confirm removed `--verifier-principal` CLI override is refused with exit 2 (Critical #1).
set +e
override_out="$(run_verifier "normal" bundle --trust "$TRUST_ROOT_SAME" --verifier-principal bob "${BUNDLES_DIR}/positive.json")"
override_rc=$?
set -e
if [[ "$override_rc" -ne 2 ]]; then
  echo "FAIL [critical-1]: --verifier-principal override must exit 2, got ${override_rc}" >&2
  exit 8
fi
IFS='|' read -r vkind inner _ _ _ <<<"$(printf '%s' "$override_out" | parse_envelope_fields)"
if [[ "$vkind" != "OperationalError" || "$inner" != "FQUARRY-REF-492" ]]; then
  echo "FAIL [critical-1]: expected (OperationalError, FQUARRY-REF-492), got (${vkind}, ${inner})" >&2
  exit 8
fi
t1="$(now_ms)"
record_step "verify-ineligible-controls" "fquarry-verify bundle (4 AC-12 Ineligible controls + Critical #1 CLI guard)" 8 "FQUARRY-REF-232" "$((t1 - t0))" \
  "{\"os_user\":\"${VERIFIER_OS_USER}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"inputs_digest\":\"${INPUTS_DIGEST}\",\"bundle_id\":\"${INELIGIBLE_BIDS[0]}\",\"checked_bundle_ids\":[\"${INELIGIBLE_BIDS[0]}\",\"${INELIGIBLE_BIDS[1]}\",\"${INELIGIBLE_BIDS[2]}\",\"${INELIGIBLE_BIDS[3]}\"],\"verdict\":\"Ineligible:4/4\",\"receipt_id\":\"none\"}"

# Step 16: BD-017 step-log tamper controls (exact inner kinds + real mutated bundle IDs)
t0="$(now_ms)"
TAMPER_BIDS=()
for item in "steplog_gap:sequence_gap" "steplog_reorder:sequence_reorder" \
  "steplog_duplicate:sequence_duplicate" "steplog_broken_hash:broken_hash_link"; do
  name="${item%%:*}"
  expected_inner="${item#*:}"
  set +e
  out_json="$(run_verifier "normal" bundle --trust "$TRUST_ROOT" "${BUNDLES_DIR}/${name}.json")"
  rc=$?
  set -e
  if [[ "$rc" -ne 8 ]]; then
    echo "FAIL [${name}]: expected exit 8, got ${rc}" >&2
    exit 8
  fi
  IFS='|' read -r vkind inner bid _ _ <<<"$(printf '%s' "$out_json" | parse_envelope_fields)"
  if [[ "$vkind" != "Fail" || "$inner" != "$expected_inner" ]]; then
    echo "FAIL [${name}]: expected (Fail, ${expected_inner}), got (${vkind}, ${inner})" >&2
    exit 8
  fi
  TAMPER_BIDS+=("$bid")
done
t1="$(now_ms)"
record_step "verify-steplog-tamper" "fquarry-verify bundle (steplog sequence_gap, sequence_reorder, sequence_duplicate, broken_hash_link)" 8 "FQUARRY-REF-233" "$((t1 - t0))" \
  "{\"os_user\":\"${VERIFIER_OS_USER}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"inputs_digest\":\"${INPUTS_DIGEST}\",\"bundle_id\":\"${TAMPER_BIDS[0]}\",\"checked_bundle_ids\":[\"${TAMPER_BIDS[0]}\",\"${TAMPER_BIDS[1]}\",\"${TAMPER_BIDS[2]}\",\"${TAMPER_BIDS[3]}\"],\"verdict\":\"Fail:4/4\",\"receipt_id\":\"none\"}"

# Step 17: the same gate with no network, nothing writable and an empty environment. The trace shows that the
# verifier opens no file for writing, so no ledger either, and asks for no network.
# Read-only trust root in a verifier-owned 0500 directory; read-only bundle in a producer-owned 0555 directory.
RO_TRUST_DIR="${VERIFIER_DIR}/readonly"
RO_BUNDLE_DIR="${WORKDIR}/readonly"
as_verifier mkdir -m 0700 "$RO_TRUST_DIR" ||
  provision_fail 5 "verifier ${VERIFIER_OS_USER} could not create ${RO_TRUST_DIR}"
as_verifier install -m 0400 "$TRUST_ROOT" "${RO_TRUST_DIR}/trust_root.json" ||
  provision_fail 7 "verifier ${VERIFIER_OS_USER} could not install ${RO_TRUST_DIR}/trust_root.json"
as_verifier chmod 0500 "$RO_TRUST_DIR" ||
  provision_fail 7 "verifier ${VERIFIER_OS_USER} could not make ${RO_TRUST_DIR} read-only"
mkdir -p "$RO_BUNDLE_DIR" || provision_fail 5 "cannot create ${RO_BUNDLE_DIR}"
install -m 0444 "${BUNDLES_DIR}/positive.json" "${RO_BUNDLE_DIR}/positive.json" ||
  provision_fail 5 "cannot stage read-only bundle in ${RO_BUNDLE_DIR}"
chmod 0555 "$RO_BUNDLE_DIR" || provision_fail 5 "cannot make ${RO_BUNDLE_DIR} read-only"
if [[ "$TWO_USER_MODE" == "true" ]]; then
  check_control "verify-offline-readonly" 0 "Pass" "pass" "offline" bundle --trust "${RO_TRUST_DIR}/trust_root.json" --authority-key "$AUTHORITY_PK_HEX" "${RO_BUNDLE_DIR}/positive.json"
else
  check_control "verify-offline-readonly" 0 "Pass" "pass" "offline" bundle --trust "${RO_TRUST_DIR}/trust_root.json" "${RO_BUNDLE_DIR}/positive.json"
fi

if grep -E '^(\[pid +[0-9]+\] )?([a-z]*(socket|connect|send|recv|bind|listen|accept|rename|link|mkdir|mknod|truncate|creat)[a-z0-9]*\(|open.*O_(WRONLY|RDWR|CREAT|TRUNC|APPEND))' \
  "$OFFLINE_TRACE" >&2; then
  echo "FAIL [verify-offline-readonly]: the verifier made the calls above" >&2
  exit 8
fi
grep -qF "${RO_BUNDLE_DIR}/positive.json" "$OFFLINE_TRACE" || {
  echo "FAIL [verify-offline-readonly]: the trace does not show the verifier reading its bundle" >&2
  exit 8
}
# The sandbox must stop what the verifier never tried: a write to its own folder, and a connection.
if as_verifier "${OFFLINE[@]}" touch "${VERIFIER_DIR}/probe" 2>/dev/null ||
  as_verifier "${OFFLINE[@]}" bash -c 'exec 3<>/dev/udp/192.0.2.1/9' 2>/dev/null; then
  echo "FAIL [verify-offline-readonly]: the sandbox let a write or a connection through" >&2
  exit 8
fi

# Validate our own BD-017 step log with `xtask e2e-log check` (exit 0).
"${XTASK_CMD[@]}" e2e-log check "$STEP_LOG" --roster "$ROSTER_FILE" >/dev/null

# Negative check on the step log itself: omitting the last line MUST fail `e2e-log check` with exit 8.
TRUNCATED_LOG="${WORKDIR}/truncated_step_log.jsonl"
sed '$d' "$STEP_LOG" >"$TRUNCATED_LOG"
set +e
"${XTASK_CMD[@]}" e2e-log check "$TRUNCATED_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
trunc_rc=$?
set -e
if [[ "$trunc_rc" -ne 8 ]]; then
  echo "FAIL [e2e-log negative check]: expected exit 8 for omitted step, got ${trunc_rc}" >&2
  exit 8
fi

echo "BD-013 E2E OK (run_id=${RUN_ID}, custody_mode=${CUSTODY_MODE}, step_log=${STEP_LOG})"
