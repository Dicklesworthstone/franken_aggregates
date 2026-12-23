#!/usr/bin/env bash
# BD-013 logged end-to-end verification script (WP-06, plan §§40.3, 40.5, 40.8, 41.2, 47).
#
# `xtask e2e-log run` executes each preregistered step and writes one hash-linked §40.3 JSONL record of what it
# saw: exit, refusal code, digests. A verification step copies `bundle_id`, `verdict` and `receipt_id` out of the
# verifier's own report into `detail`, beside `os_user` and `inputs_digest`.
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
# writable. `$BD013_OUT_DIR` keeps the step log, what each step printed, and what a second verifier run
# needs: the positive bundle and the trust root.
#
# `$XTASK_BIN` and `$FQUARRY_VERIFY_BIN` name the programs (default: `${CARGO_TARGET_DIR:-target}/debug`).
# The script builds nothing. On a worker:
#   rch exec --clean-overlay --base <sha> --no-overlay -- cargo run --locked -p xtask --bin xtask -- \
#     e2e-log script --package fquarry-verify --bin fquarry-verify -- tests/e2e/bd-013.sh
# Exit 0: every step matched. 8: a step differed. 5 or 7: the script could not start.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

RUN_ID="${BD013_RUN_ID:-bd-013-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD013_OUT_DIR:-${TMPDIR:-/tmp}/${RUN_ID}}"
STEP_LOG="${OUT_ROOT}/steps.jsonl"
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

BIN_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/debug"
XTASK_BIN_PATH="$(resolve_bin "${XTASK_BIN:-${BIN_DIR}/xtask}")"
VERIFY_BIN="$(resolve_bin "${FQUARRY_VERIFY_BIN:-${BIN_DIR}/fquarry-verify}")"
if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" ]]; then
  echo "BD-013 PROVISIONING FAILED (exit 5): missing ${XTASK_BIN_PATH} or ${VERIFY_BIN} (see the head of this script)" >&2
  exit 5
fi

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
AS_VERIFIER=()
[[ "$TWO_USER_MODE" != "true" ]] || AS_VERIFIER=(sudo -n -u "$VERIFIER_OS_USER")
as_verifier() {
  "${AS_VERIFIER[@]}" "$@"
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

ROSTER_FILE="${REPO_ROOT}/crates/fquarry-verify/tests/fixtures/bd013_roster.json"
"$XTASK_BIN_PATH" e2e-log begin --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

# field FILE KEY...: the value at that path of a JSON file.
field() {
  python3 -I -c '
import json, sys
value = json.load(open(sys.argv[1], encoding="utf-8"))
for key in sys.argv[2:]:
    value = value[key]
print(value)' "$@"
}

# detail OS_USER [KEY VALUE]...: the detail fields that the command does not print itself.
detail() {
  python3 -I -c 'import json, sys; a = sys.argv[1:]; print(json.dumps(dict(zip(a[::2], a[1::2]))))' \
    os_user "$1" custody_mode "$CUSTODY_MODE" inputs_digest "$INPUTS_DIGEST" "${@:2}"
}

# step NAME EXPECTED_EXIT [LOGGER_OPTION...] -- PROGRAM ARGUMENT...: the logger runs the command and records it.
# NAME.out and NAME.err keep what the command printed. Returns 1 when the command did not do what was expected.
step() {
  local name="$1" expected="$2"
  shift 2
  "$XTASK_BIN_PATH" e2e-log run --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" --step "$name" \
    --world Replay --expect-exit "$expected" --stdout-file "${OUT_ROOT}/${name}.out" \
    --stderr-file "${OUT_ROOT}/${name}.err" "$@" >"${WORKDIR}/status.json" || {
    echo "FAIL [${name}]:" >&2
    cat "${WORKDIR}/status.json" "${OUT_ROOT}/${name}.out" "${OUT_ROOT}/${name}.err" >&2 || true
    return 1
  }
  LOG_TAIL="$(field "${WORKDIR}/status.json" record_digest)"
}

INPUTS_DIGEST="$(field "$KNOWN_ANSWERS" input digest)" ||
  provision_fail 5 "cannot read the input digest from ${KNOWN_ANSWERS}"
step build 0 --detail-json "$(detail "$CURRENT_USER" bundle_id none verdict none receipt_id none)" \
  -- sha256sum "$XTASK_BIN_PATH" "$VERIFY_BIN" || provision_fail 5 "cannot read the two programs"

# Step 2: independently generate trust root + signed bundles + signed witnesses in Python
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

print(json.dumps({"bundle_id": pos_id, "trust_root_digest": trust_root_digest, "authority_key": authority_pk_hex}))
PY

STAGING_TRUST_DIR="${WORKDIR}/trust_staging"
mkdir -p "$STAGING_TRUST_DIR" || provision_fail 5 "cannot create ${STAGING_TRUST_DIR}"
chmod 0755 "$STAGING_TRUST_DIR" || provision_fail 5 "cannot chmod ${STAGING_TRUST_DIR}"
step build-toy-bundle 0 --detail-json "$(detail "$PRODUCER_OS_USER" verdict none receipt_id none)" \
  --detail-from-stdout bundle_id --input "known_answers=${KNOWN_ANSWERS}" \
  --output "positive=${BUNDLES_DIR}/positive.json" --output "trust_root=${STAGING_TRUST_DIR}/trust_root.json" \
  -- python3 -I "$GEN_SCRIPT" "$KNOWN_ANSWERS" "$BUNDLES_DIR" "$STAGING_TRUST_DIR" "$TWO_USER_MODE" ||
  provision_fail 5 "fixture generation (${GEN_SCRIPT}) failed; see its stderr above"
AUTHORITY_PK_HEX="$(field "${OUT_ROOT}/build-toy-bundle.out" authority_key)"

TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
TRUST_ROOT_SAME="${VERIFIER_DIR}/trust_root_same_principal.json"
# The staged copies hold only public keys and digests; the verifier user must be able to read them.
chmod 0644 "${STAGING_TRUST_DIR}/trust_root.json" "${STAGING_TRUST_DIR}/trust_root_same_principal.json" ||
  provision_fail 5 "cannot make staged trust roots readable in ${STAGING_TRUST_DIR}"
# Install trust roots owned strictly by $VERIFIER_OS_USER (mode 0600) inside its own 0700 directory.
step provision-trust-root 0 --input "trust_root=${STAGING_TRUST_DIR}/trust_root.json" \
  --detail-json "$(detail "$VERIFIER_OS_USER" bundle_id none verdict none receipt_id none)" \
  -- "${AS_VERIFIER[@]}" install -m 0600 "${STAGING_TRUST_DIR}/trust_root.json" \
  "${STAGING_TRUST_DIR}/trust_root_same_principal.json" "$VERIFIER_DIR" ||
  provision_fail 7 "verifier ${VERIFIER_OS_USER} could not install ${TRUST_ROOT}"
install -m 0644 "${BUNDLES_DIR}/positive.json" "${STAGING_TRUST_DIR}/trust_root.json" "$OUT_ROOT" ||
  provision_fail 5 "cannot keep the positive bundle and its trust root in ${OUT_ROOT}"
if [[ "$TWO_USER_MODE" == "true" ]]; then
  rm -f "${STAGING_TRUST_DIR}/trust_root.json" "${STAGING_TRUST_DIR}/trust_root_same_principal.json"
fi

# verdict_of REPORT: its verdict and the kind behind it, or `Refused` and the refusal code when it has no verdict.
verdict_of() {
  python3 -I -c '
import json, sys
report = json.load(open(sys.argv[1], encoding="utf-8"))
verdict = (report["data"] or {}).get("verdict")
if verdict is None:
    print("Refused", report["refusal"]["code"])
else:
    ((name, body),) = verdict.items()
    cause = body.get("why") or body.get("reason") or {}
    print(name, (cause.get("failure") or cause).get("kind", "-"))' "$1"
}

# control NAME EXIT REFUSAL|- VERDICT KIND|- BUNDLE OPTION...: the verifier judges BUNDLE with OPTION..., inside $SANDBOX
# when that is set. The verdict and its kind are what counts; the code separates a bad digest, signature or
# eligibility (232) from a failed replay or coverage (233), as `VerifyFailure::refusal_code` documents.
SANDBOX=()
control() {
  local name="$1" expected="$2" refusal="$3" want="$4 $5" bundle="$6" options=(--input "verifier=${VERIFY_BIN}") got
  shift 6
  [[ "$refusal" == "-" ]] || options+=(--expect-refusal "$refusal")
  [[ ! -e "$bundle" ]] || options+=(--input "bundle=${bundle}")
  case "$want" in
    Pass*) options+=(--detail-from-stdout bundle_id=/data/bundle_id --detail-from-stdout verdict=/data/verdict
      --detail-from-stdout receipt_id=/data/verdict/Pass/independent_rerun
      --detail-json "$(detail "$VERIFIER_OS_USER")") ;;
    Refused*) options+=(--detail-from-stdout verdict=/refusal/code
      --detail-json "$(detail "$VERIFIER_OS_USER" bundle_id none receipt_id none)") ;;
    *) options+=(--detail-from-stdout bundle_id=/data/bundle_id --detail-from-stdout verdict=/data/verdict
      --detail-json "$(detail "$VERIFIER_OS_USER" receipt_id none)") ;;
  esac
  step "$name" "$expected" "${options[@]}" \
    -- "${AS_VERIFIER[@]}" "${SANDBOX[@]}" "$VERIFY_BIN" bundle "$@" "$bundle" || exit 8
  got="$(verdict_of "${OUT_ROOT}/${name}.out")" || exit 8
  [[ "$got" == "$want" ]] || {
    echo "FAIL [${name}]: expected ${want}, got ${got}" >&2
    exit 8
  }
}

AUTHORITY=()
[[ "$TWO_USER_MODE" != "true" ]] || AUTHORITY=(--authority-key "$AUTHORITY_PK_HEX")
control verify-positive 0 - Pass - "${BUNDLES_DIR}/positive.json" --trust "$TRUST_ROOT" "${AUTHORITY[@]}" --json
# judged NAME EXIT REFUSAL|- VERDICT KIND|- FILE: a control under the good trust root.
judged() {
  control "$1" "$2" "$3" "$4" "$5" "${BUNDLES_DIR}/$6.json" --trust "$TRUST_ROOT"
}
judged verify-omitted-step 8 FQUARRY-REF-233 Fail omitted_step omitted
judged verify-reordered-step 8 FQUARRY-REF-233 Fail reordered_step reordered
judged verify-duplicate-step 8 FQUARRY-REF-233 Fail duplicate_step duplicate
judged verify-wrong-cut 8 FQUARRY-REF-233 Fail wrong_cut wrong_cut
judged verify-extra-step 8 FQUARRY-REF-233 Fail extra_step extra_step
judged verify-unregistered-runner 8 FQUARRY-REF-233 Fail unregistered_runner unregistered_runner
judged verify-substituted-principal 8 FQUARRY-REF-232 Fail substituted_principal substituted_principal
judged verify-pending-shortfall 4 - Pending - pending_shortfall
judged verify-missing-bundle 5 FQUARRY-REF-235 Refused FQUARRY-REF-235 nonexistent_bundle

# A trust root that its group may write is not in the verifier's sole custody, and one that the verifier may not read
# is none at all. Root reads every file, so a verifier that is root gives up that right first.
bad_trust() { # NAME MODE
  local file="${VERIFIER_DIR}/$1.json"
  as_verifier install -m "$2" "$TRUST_ROOT" "$file" ||
    provision_fail 7 "verifier ${VERIFIER_OS_USER} could not install ${file}"
  control "$1" 7 FQUARRY-REF-301 Refused FQUARRY-REF-301 "${BUNDLES_DIR}/positive.json" --trust "$file"
}
bad_trust verify-group-writable-trust-root 0664
[[ "$(as_verifier id -u)" != 0 ]] || SANDBOX=(bwrap --dev-bind / / --cap-drop ALL)
bad_trust verify-unreadable-trust-root 0000
SANDBOX=()

# The four `Ineligible` controls, told apart from `Fail`, and the principal that a caller may not choose.
judged verify-unpinned-build 8 FQUARRY-REF-232 Ineligible unpinned_build ineligible_unpinned
judged verify-stand-in-fixture 8 FQUARRY-REF-232 Ineligible stand_in_fixture ineligible_stand_in
control verify-same-principal 8 FQUARRY-REF-232 Ineligible same_principal "${BUNDLES_DIR}/positive.json" \
  --trust "$TRUST_ROOT_SAME"
judged verify-missing-clean-manifest 8 FQUARRY-REF-232 Ineligible missing_clean_input_manifest \
  ineligible_missing_manifest
control verify-principal-override 2 FQUARRY-REF-492 Refused FQUARRY-REF-492 "${BUNDLES_DIR}/positive.json" \
  --trust "$TRUST_ROOT_SAME" --verifier-principal bob

# Bundles whose own step log was tampered with.
judged verify-steplog-gap 8 FQUARRY-REF-233 Fail sequence_gap steplog_gap
judged verify-steplog-reorder 8 FQUARRY-REF-233 Fail sequence_reorder steplog_reorder
judged verify-steplog-duplicate 8 FQUARRY-REF-233 Fail sequence_duplicate steplog_duplicate
judged verify-steplog-broken-link 8 FQUARRY-REF-233 Fail broken_hash_link steplog_broken_hash

# Last step: the same gate with no network, nothing writable and an empty environment. The trace shows that the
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
# With no network interface but loopback, with every file system read-only and with an empty environment.
OFFLINE=(bwrap --unshare-net --ro-bind / / --dev /dev --proc /proc env -i)
OFFLINE_TRACE="${OUT_ROOT}/verify-offline-readonly.err"
SANDBOX=("${OFFLINE[@]}" strace -f -qq
  -e trace='%network,openat,?open,?openat2,?creat,truncate,ftruncate,/^(rename|link|unlink|symlink|mkdir|mknod)')
control verify-offline-readonly 0 - Pass - "${RO_BUNDLE_DIR}/positive.json" --trust "${RO_TRUST_DIR}/trust_root.json" \
  "${AUTHORITY[@]}"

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

# Our own step log: complete, of this run, and every record written by the logger itself.
"$XTASK_BIN_PATH" e2e-log check --log "$STEP_LOG" --roster "$ROSTER_FILE" --run-id "$RUN_ID" --expect-tail "$LOG_TAIL" \
  --require-observed >"${OUT_ROOT}/check.json" || {
  cat "${OUT_ROOT}/check.json" >&2
  exit 8
}

# The same log without its last line must fail that check.
TRUNCATED_LOG="${WORKDIR}/truncated_step_log.jsonl"
sed '$d' "$STEP_LOG" >"$TRUNCATED_LOG"
trunc_rc=0
"$XTASK_BIN_PATH" e2e-log check --log "$TRUNCATED_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1 || trunc_rc=$?
if [[ "$trunc_rc" -ne 8 ]]; then
  echo "FAIL [e2e-log negative check]: expected exit 8 for omitted step, got ${trunc_rc}" >&2
  exit 8
fi

echo "BD-013 E2E OK (run_id=${RUN_ID}, custody_mode=${CUSTODY_MODE}, step_log=${STEP_LOG})"
