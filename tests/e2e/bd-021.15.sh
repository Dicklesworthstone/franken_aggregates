#!/usr/bin/env bash
# BD-021.15 (fq-qe9) logged end-to-end verification script for INT-NUM-001 M0 verifier-side slice
# (outline items 2-6: Parts Z, T, S, R, C, Q + Part P M0 disposition + 7 mutated/refusal controls).
#
# Out of scope (owner-gated; bead fq-qe9 stays OPEN): crates/fquarry-oracles, pinned HiGHS / SciPy /
# fsci-* =0.5.1 builds, Part H 1/4/16-thread execution, and Part L HiGHS diff.
#
# Writes one hash-linked §40.3 JSONL record per preregistered step through BD-017's
# `xtask e2e-log begin|step|check`. Every record carries `world = "Sim"`, `"synthetic": true`,
# `inputs_digest`, `case_id`, and `expected_digest` inside `detail`; `verify-bundle` also
# carries `receipt_id`, truthful `custody_mode`, and actual `runner_host`.
#
# Steps (18 total):
#   1.      digest-fixtures                     — digest all 53 `int-num-001` fixture files
#   2..7.   part-z, part-t, part-s, part-r, part-c, part-q — evaluate all 53 cases across 6 parts
#   8.      part-p-disposition                  — record M0 serial-reference Part P disposition
#   9..15.  7 named mutated/refusal controls    — one step per control (exact exit & refusal code)
#   16.     assemble-verify-bundle              — assemble Ed25519-signed positive VerifyBundle + trust root + 5 mutated copies
#   17.     verify-bundle                       — `fquarry-verify bundle --trust <root> --json positive.json` (expect exit 0)
#   18.     verify-mutated-controls             — rerun verifier on omitted, reordered, duplicated, altered-case, and altered-control copies (expect exit 8 each)
#
# Uses the actual execution host (`hostname -f || hostname`) for runner metadata (never fabricated).
# Single-OS-user runs record `custody_mode=single_os_user_local_pass_self_verified` (ADJ-R1-3).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

RUN_ID="${BD021_15_RUN_ID:-bd-021-15-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD021_15_OUT_DIR:-${REPO_ROOT}/runs/bd-021.15/${RUN_ID}}"
STEP_LOG="${BD021_15_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"
FIXTURES_DIR="${REPO_ROOT}/crates/fquarry-verify/fixtures/known_answers/int-num-001"
CUT_ID="m0-int-num-001-cut-001"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

mkdir -p "$OUT_ROOT" || {
  echo "BD-021.15 PROVISIONING FAILED (exit 5): cannot create output dir ${OUT_ROOT}" >&2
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
CASE_BIN="$(resolve_bin "${INT_NUM_001_CASE_BIN:-${BIN_DIR}/examples/int_num_001_case}")"

if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" || ! -x "$CASE_BIN" ]]; then
  if command -v rch >/dev/null 2>&1; then
    RCH_REQUIRE_REMOTE=1 rch exec -- cargo build -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" \
      -p xtask -p fquarry-verify --bin xtask --bin fquarry-verify --example int_num_001_case
  else
    echo "ERROR: pre-built binaries missing (${XTASK_BIN_PATH}, ${VERIFY_BIN}, ${CASE_BIN}) and rch is unavailable." >&2
    exit 5
  fi
fi
if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" || ! -x "$CASE_BIN" ]]; then
  echo "ERROR: required binaries not executable after build (${XTASK_BIN_PATH}, ${VERIFY_BIN}, ${CASE_BIN})" >&2
  exit 5
fi
XTASK_CMD=("$XTASK_BIN_PATH")

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT")
    WORKDIR_BASE="/tmp"
    ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_021_15_XXXXXX")" || exit 5
VERIFIER_DIR=""
TWO_USER_MODE="false"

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

chmod 0755 "$WORKDIR"
BUNDLES_DIR="${WORKDIR}/bundles"
mkdir -p "$BUNDLES_DIR"
chmod 0755 "$BUNDLES_DIR"

CURRENT_USER="$(id -un)"
PRODUCER_OS_USER="${FQUARRY_PRODUCER_USER:-$CURRENT_USER}"
VERIFIER_OS_USER="${FQUARRY_VERIFIER_USER:-$CURRENT_USER}"
CUSTODY_MODE="single_os_user_local_pass_self_verified"
if [[ "$PRODUCER_OS_USER" != "$VERIFIER_OS_USER" ]]; then
  if sudo -n -u "$VERIFIER_OS_USER" true 2>/dev/null; then
    TWO_USER_MODE="true"
    CUSTODY_MODE="two_os_user_separated_custody"
  else
    PRODUCER_OS_USER="$CURRENT_USER"
    VERIFIER_OS_USER="$CURRENT_USER"
  fi
fi

as_verifier() {
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" "$@"
  else
    "$@"
  fi
}

if [[ "$TWO_USER_MODE" == "true" ]]; then
  VERIFIER_TMP_BASE="${FQUARRY_VERIFIER_TMPDIR:-/tmp}"
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${VERIFIER_TMP_BASE}/fquarry_bd_021_15_verifier_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

PART_STEPS=(
  part-z
  part-t
  part-s
  part-r
  part-c
  part-q
)

PART_CODES=(
  Z
  T
  S
  R
  C
  Q
)

CONTROL_STEPS=(
  mut-tail-p-089
  mut-dropped-case
  mut-duplicated-step
  mut-tolerance-exceeded
  mut-thread-triple-divergence
  ref-531-oracle-closure-unavailable
  ref-530-oracle-pin-mismatch
)

ROSTER_FILE="${WORKDIR}/bd021_15_roster.json"
python3 -I - "$ROSTER_FILE" "${PART_STEPS[*]}" "${CONTROL_STEPS[*]}" <<'PY'
import json, sys
part_steps = sys.argv[2].split()
ctrl_steps = sys.argv[3].split()
steps = [
    "digest-fixtures",
    *part_steps,
    "part-p-disposition",
    *ctrl_steps,
    "assemble-verify-bundle",
    "verify-bundle",
    "verify-mutated-controls",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-021-15-e2e-v1",
    "steps": [
        {
            "step": s,
            "world": "Sim",
            "required_detail_fields": (
                ["synthetic", "inputs_digest", "case_id", "expected_digest", "receipt_id"]
                if s == "verify-bundle"
                else ["synthetic", "inputs_digest", "case_id", "expected_digest"]
            ),
        }
        for s in steps
    ],
}
with open(sys.argv[1], "w", encoding="utf-8") as f:
    json.dump(roster, f, indent=2)
PY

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
    --world Sim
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

# Step 1: digest all 53 int-num-001 fixture files and cross-check pinned digests
t0="$(now_ms)"
META_JSON="${WORKDIR}/meta.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" meta >"$META_JSON"
FIXTURES_ROSTER_DIGEST="$(python3 -I - "$META_JSON" "$FIXTURES_DIR" <<'PY'
import json, os, struct, subprocess, sys

def b3_bytes(data: bytes) -> str:
    try:
        return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()
    except FileNotFoundError:
        pass
    IV = [0x6A09E667,0xBB67AE85,0x3C6EF372,0xA54FF53A,0x510E527F,0x9B05688C,0x1F83D9AB,0x5BE0CD19]
    MP = [2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8]
    def rotr(x,n): return ((x>>n)|((x<<(32-n))&0xFFFFFFFF))&0xFFFFFFFF
    def g(s,a,b,c,d,mx,my):
        s[a]=(s[a]+s[b]+mx)&0xFFFFFFFF; s[d]=rotr(s[d]^s[a],16)
        s[c]=(s[c]+s[d])&0xFFFFFFFF; s[b]=rotr(s[b]^s[c],12)
        s[a]=(s[a]+s[b]+my)&0xFFFFFFFF; s[d]=rotr(s[d]^s[a],8)
        s[c]=(s[c]+s[d])&0xFFFFFFFF; s[b]=rotr(s[b]^s[c],7)
    def comp(cv,bw,ctr,bl,fl):
        s=list(cv)+IV[:4]+[ctr&0xFFFFFFFF,(ctr>>32)&0xFFFFFFFF,bl,fl]; m=list(bw)
        for r in range(7):
            g(s,0,4,8,12,m[0],m[1]); g(s,1,5,9,13,m[2],m[3]); g(s,2,6,10,14,m[4],m[5]); g(s,3,7,11,15,m[6],m[7])
            g(s,0,5,10,15,m[8],m[9]); g(s,1,6,11,12,m[10],m[11]); g(s,2,7,8,13,m[12],m[13]); g(s,3,4,9,14,m[14],m[15])
            if r<6: m=[m[i] for i in MP]
        for i in range(8): s[i]^=s[i+8]; s[i+8]^=cv[i]
        return s
    def words(b): return list(struct.unpack("<16I", b + b"\x00"*(64-len(b))))
    def ch_out(ch, ctr):
        cv=list(IV)
        if not ch: return (cv,[0]*16,ctr,0,3)
        off=0
        while off<len(ch):
            blk=ch[off:off+64]; fl=(1 if off==0 else 0)|(2 if off+64>=len(ch) else 0); bw=words(blk)
            if off+64>=len(ch): return (cv,bw,ctr,len(blk),fl)
            cv=comp(cv,bw,ctr,len(blk),fl)[:8]; off+=64
    def par(l,r): return (list(IV), list(l)+list(r), 0, 64, 4)
    def ocv(o): return comp(*o)[:8]
    if len(data)<=1024:
        o=ch_out(data,0); rw=comp(o[0],o[1],o[2],o[3],o[4]|8)[:8]
        return b"".join(struct.pack("<I",w) for w in rw).hex()
    st=[]; n=(len(data)+1023)//1024
    for idx in range(n):
        ch=data[idx*1024:(idx+1)*1024]
        if idx==n-1:
            o=ch_out(ch,idx)
            while st: o=par(st.pop(), ocv(o))
            rw=comp(o[0],o[1],o[2],o[3],o[4]|8)[:8]
            return b"".join(struct.pack("<I",w) for w in rw).hex()
        cv=ocv(ch_out(ch,idx)); c=idx+1
        while (c&1)==0: cv=ocv(par(st.pop(),cv)); c>>=1
        st.append(cv)

with open(sys.argv[1], "r", encoding="utf-8") as f:
    meta = json.load(f)
fdir = sys.argv[2]
assert len(meta["pinned_inputs"]) == 53, f"expected 53 pinned inputs, got {len(meta['pinned_inputs'])}"
for inp in meta["pinned_inputs"]:
    p = os.path.join(fdir, inp["name"] + ".toml")
    with open(p, "rb") as fh:
        d = b3_bytes(fh.read())
    assert d == inp["digest"], f"fixture digest mismatch for {inp['name']}: {d} != {inp['digest']}"
raw_pins = json.dumps(meta["pinned_inputs"], sort_keys=True, separators=(",", ":")).encode("utf-8")
print(b3_bytes(raw_pins))
PY
)"
t1="$(now_ms)"
record_step "digest-fixtures" "digest all 53 int-num-001 fixtures and cross-check pinned digests" \
  0 "" "$((t1 - t0))" \
  "{\"synthetic\":true,\"inputs_digest\":\"${FIXTURES_ROSTER_DIGEST}\",\"case_id\":\"INT-NUM-001-FIXTURES\",\"expected_digest\":\"${FIXTURES_ROSTER_DIGEST}\",\"fixture_count\":53}" \
  "fixtures_roster=${FIXTURES_ROSTER_DIGEST}"

# Steps 2..7: run Parts Z (8), T (7), S (10), R (4), C (15), Q (9)
for idx in "${!PART_STEPS[@]}"; do
  step_name="${PART_STEPS[$idx]}"
  part_code="${PART_CODES[$idx]}"
  t0="$(now_ms)"
  PART_OUT="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" part "$part_code")"
  t1="$(now_ms)"
  IFS='|' read -r P_COUNT P_IN P_OUT < <(
    python3 -I -c '
import json, sys
d = json.loads(sys.stdin.read())
print(str(d["case_count"]) + "|" + d["inputs_digest"] + "|" + d["output_digest"])
' <<<"$PART_OUT"
  )
  record_step "$step_name" "int_num_001_case --fixtures ${FIXTURES_DIR} --cut ${CUT_ID} part ${part_code}" \
    0 "" "$((t1 - t0))" \
    "{\"synthetic\":true,\"inputs_digest\":\"${P_IN}\",\"case_id\":\"INT-NUM-001-PART-${part_code}\",\"expected_digest\":\"${P_OUT}\",\"case_count\":${P_COUNT}}" \
    "${step_name}=${P_OUT}"
done

# Step 8: Part P M0 serial-reference disposition
t0="$(now_ms)"
PART_P_OUT="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" part-p)"
t1="$(now_ms)"
IFS='|' read -r PP_IN PP_OUT PP_STMT < <(
  python3 -I -c '
import json, sys
d = json.loads(sys.stdin.read())
print(d["inputs_digest"] + "|" + d["output_digest"] + "|" + d["statement"])
' <<<"$PART_P_OUT"
)
record_step "part-p-disposition" "int_num_001_case --fixtures ${FIXTURES_DIR} --cut ${CUT_ID} part-p" \
  0 "" "$((t1 - t0))" \
  "{\"synthetic\":true,\"inputs_digest\":\"${PP_IN}\",\"case_id\":\"INT-NUM-001-PART-P\",\"expected_digest\":\"${PP_OUT}\",\"disposition\":\"${PP_STMT}\"}" \
  "part-p-disposition=${PP_OUT}"

# Steps 9..15: run all 7 registered mutated and refusal controls (one step each)
for ctrl_id in "${CONTROL_STEPS[@]}"; do
  t0="$(now_ms)"
  set +e
  CTRL_OUT="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" control "$ctrl_id")"
  CTRL_RC=$?
  set -e
  t1="$(now_ms)"
  IFS='|' read -r K_ID K_IN K_OUT K_REF K_PASS K_EXP_RC < <(
    python3 -I -c '
import json, sys
d = json.loads(sys.stdin.read())
print(
    d["control_id"] + "|" + d["inputs_digest"] + "|" + d["output_digest"] + "|"
    + (d["observed_refusal"] or "") + "|" + str(d["passed_as_expected"]).lower() + "|"
    + str(d["expected_exit"])
)
' <<<"$CTRL_OUT"
  )
  if [[ "$K_PASS" != "true" || "$CTRL_RC" -ne "$K_EXP_RC" ]]; then
    echo "ERROR: control ${ctrl_id} did not pass as expected (rc=${CTRL_RC}, expected=${K_EXP_RC}, pass=${K_PASS})" >&2
    exit 8
  fi
  record_step "$ctrl_id" "int_num_001_case --fixtures ${FIXTURES_DIR} --cut ${CUT_ID} control ${ctrl_id}" \
    "$CTRL_RC" "$K_REF" "$((t1 - t0))" \
    "{\"synthetic\":true,\"inputs_digest\":\"${K_IN}\",\"case_id\":\"INT-NUM-001:${K_ID}\",\"expected_digest\":\"${K_OUT}\"}" \
    "${ctrl_id}=${K_OUT}"
done

# Step 16: assemble Ed25519-signed positive VerifyBundle, verifier TrustRoot, and 5 mutated copies
t0="$(now_ms)"
STAGING_TRUST_DIR="${WORKDIR}/staging_trust"
mkdir -p "$STAGING_TRUST_DIR"
GEN_OUT="$(python3 -I - "$META_JSON" "$BUNDLES_DIR" "$STAGING_TRUST_DIR" "$TWO_USER_MODE" "$ACTUAL_HOST" <<'PY'
import hashlib, json, os, struct, subprocess, sys

def blake3_hex(data: bytes) -> str:
    try:
        return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()
    except FileNotFoundError:
        pass
    IV = [0x6A09E667,0xBB67AE85,0x3C6EF372,0xA54FF53A,0x510E527F,0x9B05688C,0x1F83D9AB,0x5BE0CD19]
    MP = [2,6,3,10,7,0,4,13,1,11,12,5,9,14,15,8]
    def rotr(x,n): return ((x>>n)|((x<<(32-n))&0xFFFFFFFF))&0xFFFFFFFF
    def g(s,a,b,c,d,mx,my):
        s[a]=(s[a]+s[b]+mx)&0xFFFFFFFF; s[d]=rotr(s[d]^s[a],16)
        s[c]=(s[c]+s[d])&0xFFFFFFFF; s[b]=rotr(s[b]^s[c],12)
        s[a]=(s[a]+s[b]+my)&0xFFFFFFFF; s[d]=rotr(s[d]^s[a],8)
        s[c]=(s[c]+s[d])&0xFFFFFFFF; s[b]=rotr(s[b]^s[c],7)
    def comp(cv,bw,ctr,bl,fl):
        s=list(cv)+IV[:4]+[ctr&0xFFFFFFFF,(ctr>>32)&0xFFFFFFFF,bl,fl]; m=list(bw)
        for r in range(7):
            g(s,0,4,8,12,m[0],m[1]); g(s,1,5,9,13,m[2],m[3]); g(s,2,6,10,14,m[4],m[5]); g(s,3,7,11,15,m[6],m[7])
            g(s,0,5,10,15,m[8],m[9]); g(s,1,6,11,12,m[10],m[11]); g(s,2,7,8,13,m[12],m[13]); g(s,3,4,9,14,m[14],m[15])
            if r<6: m=[m[i] for i in MP]
        for i in range(8): s[i]^=s[i+8]; s[i+8]^=cv[i]
        return s
    def words(b): return list(struct.unpack("<16I", b + b"\x00"*(64-len(b))))
    def ch_out(ch, ctr):
        cv=list(IV)
        if not ch: return (cv,[0]*16,ctr,0,3)
        off=0
        while off<len(ch):
            blk=ch[off:off+64]; fl=(1 if off==0 else 0)|(2 if off+64>=len(ch) else 0); bw=words(blk)
            if off+64>=len(ch): return (cv,bw,ctr,len(blk),fl)
            cv=comp(cv,bw,ctr,len(blk),fl)[:8]; off+=64
    def par(l,r): return (list(IV), list(l)+list(r), 0, 64, 4)
    def ocv(o): return comp(*o)[:8]
    if len(data)<=1024:
        o=ch_out(data,0); rw=comp(o[0],o[1],o[2],o[3],o[4]|8)[:8]
        return b"".join(struct.pack("<I",w) for w in rw).hex()
    st=[]; n=(len(data)+1023)//1024
    for idx in range(n):
        ch=data[idx*1024:(idx+1)*1024]
        if idx==n-1:
            o=ch_out(ch,idx)
            while st: o=par(st.pop(), ocv(o))
            rw=comp(o[0],o[1],o[2],o[3],o[4]|8)[:8]
            return b"".join(struct.pack("<I",w) for w in rw).hex()
        cv=ocv(ch_out(ch,idx)); c=idx+1
        while (c&1)==0: cv=ocv(par(st.pop(),cv)); c>>=1
        st.append(cv)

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
    a = (int.from_bytes(h[:32], "little") & ((1 << 254) - 8)) | (1 << 254)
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

with open(sys.argv[1], "r", encoding="utf-8") as f:
    meta = json.load(f)
bundles_dir, staging_trust_dir = sys.argv[2], sys.argv[3]
two_user = sys.argv[4] == "true"
actual_host = sys.argv[5]

prod_seed = bytes([0x51] * 32)
wit_seed = bytes([0x62] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd021-15-clean-tree"),
    "generated_sources": [],
    "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
    "build_scripts_and_proc_macros": [],
    "toolchain": toolchain,
    "lock_checksums": blake3_hex(b"Cargo.lock:m0"),
    "feature_union": blake3_hex(b"features:default"),
    "runner": {"kind": "RchWorker", "host": actual_host, "toolchain": toolchain, "clean_input_manifest": None},
}
manifest_digest = blake3_hex(jcs(manifest))
runner_receipt = {"kind": "RchWorker", "host": actual_host, "toolchain": toolchain, "clean_input_manifest": manifest_digest}
runner_id_digest = blake3_hex(jcs({"host": runner_receipt["host"], "kind": runner_receipt["kind"], "toolchain": runner_receipt["toolchain"]}))

all_steps = [c["step_id"] for c in meta["cases"]]
case_by_id = {c["step_id"]: c for c in meta["cases"]}
expected_outputs = meta["expected_outputs"]
assert len(all_steps) == 53, f"expected 53 case steps, got {len(all_steps)}"
assert len(expected_outputs) == 61, f"expected 61 outputs (53 cases + part-p + 7 controls), got {len(expected_outputs)}"
cut = meta["cut"]

roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": meta["roster_id"],
    "steps": [{"step": s, "world": "Sim", "required_detail_fields": ["cut"]} for s in all_steps],
}
roster_digest = blake3_hex(jcs(roster))
expected_steps = [
    {
        "step": s,
        "expected_cut": cut,
        "expected_world": "Sim",
        "expected_exit_code": case_by_id[s]["exit_code"],
    }
    for s in all_steps
]

stage_body = {
    "gate": meta["gate_id"],
    "scope": "bd-021.15-int-num-001-m0-verifier-slice",
    "determinism_class": "BitwisePortable",
    "operating_characteristic": {
        "Deterministic": {"expected_roster": roster_digest, "mutated_controls": meta["mutated_controls_digest"]}
    },
    "expected_roster": roster,
    "expected_steps": expected_steps,
    "terminal_position": str(len(all_steps)),
    "comparison_rule": {"kind": "exact_digest"},
    "runner_digest": runner_id_digest,
    "allowed_runner_kinds": ["RchWorker"],
    "allowed_runner_hosts": [actual_host],
    "allowed_args": [
        {"flag": "--cut", "allowed_values": [cut]},
    ],
    "allowed_oracles": ["int-num-001-exact-rational-derivation"],
    "allowed_observations": [],
    "registered_entrypoint": {"kind": "builtin_int_num001_v1"},
    "expected_outputs": expected_outputs,
    "require_custody": True,
    "require_recomputation": True,
    "require_implementation": True,
    "require_empirical_measurement": False,
    "max_support_level": "external_deterministic_control",
}
stage_digest = blake3_hex(jcs(stage_body))
stage = dict(stage_body, registered_stage=stage_digest)

trust_root = {
    "schema": "fquarry.trust_root.v1",
    "trust_root_id": "bd-021-15-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-int-num-e2e",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-int-num-e2e", "key_id": "prod-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-int-num-e2e", "key_id": "wit-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-021-15-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
base_inputs = [
    {"name": inp["name"], "digest": inp["digest"], "provenance": "protocol_control"}
    for inp in meta["pinned_inputs"]
]

def chain(names, outs_map):
    prev = genesis
    recs = []
    for idx, s in enumerate(names):
        ci = case_by_id[s]
        rec = {
            "run_id": run_id,
            "step": s,
            "world": "Sim",
            "command": f"int-num-001 --step {s}",
            "argv_digest": blake3_hex(s.encode("utf-8")),
            "exit_code": ci["exit_code"],
            "refusal_code": ci["refusal_code"],
            "duration_ms": "1",
            "output_digests": ({s: outs_map[s]} if s in outs_map else {}),
            "detail": {"cut": cut},
            "seq": str(idx),
            "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        recs.append(rec)
    return recs

def make_bundle(step_names, custom_outputs=None):
    inps = list(base_inputs)
    outs = custom_outputs if custom_outputs is not None else list(expected_outputs)
    omap = {o["name"]: o["digest"] for o in outs}
    steps = chain(step_names, omap)
    inps_d = blake3_hex(jcs(inps))
    wit = {
        "schema": "fquarry.coverage_witness.v2",
        "expected_roster_digest": roster_digest,
        "window_start": "1700000000000000000",
        "window_end": "1700000060000000000",
        "observed_at": "1700000030000000000",
        "terminal_position": str(len(all_steps)),
        "information_target": str(len(all_steps)),
        "information_observed": str(len(all_steps)),
        "witness_principal": "fquarry-witness-int-num-e2e",
        "pending_needs": [],
        "run_id": run_id,
        "step_log_head": blake3_hex(jcs(steps[-1])),
    }
    b = {
        "schema": "fquarry.verify_bundle.v1",
        "bundle_id": "0" * 64,
        "gate": meta["gate_id"],
        "registered_stage": stage_digest,
        "coverage_witness": "0" * 64,
        "witness_payload": wit,
        "pins": {
            "toolchain": toolchain,
            "components": [
                {
                    "name": "fquarry-verify",
                    "commit": "e35085d000000000000000000000000000000000",
                    "binary_digest": blake3_hex(b"fquarry-verify"),
                }
            ],
            "unpinned": False,
        },
        "inputs": inps,
        "steps": steps,
        "outputs": outs,
        "producer": "fquarry-producer-int-num-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-int-num-e2e", "storage": "file:///spool/bd-021-15.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "int-num-001-exact-rational-derivation", "derivation": blake3_hex(b"int-num-001-exact-derivation")}},
        ],
        "runner": runner_receipt,
        "clean_build_manifest": manifest,
        "declared_support": ("external_deterministic_control" if two_user else "local_deterministic_control"),
        "argv": ["--cut", cut],
        "signature": {"algorithm": "ed25519", "key_id": "prod-1", "signature_hex": "0" * 128},
    }
    content = {k: v for k, v in b.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    wit["bundle_content_digest"] = blake3_hex(jcs(content))
    w_pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", wit)
    _, w_sig = ed25519_sign(wit_seed, w_pre)
    wit["signature"] = {"algorithm": "ed25519", "key_id": "wit-1", "signature_hex": w_sig}
    b["coverage_witness"] = blake3_hex(jcs(wit))
    b_payload = {k: v for k, v in b.items() if k not in ("bundle_id", "signature")}
    b["bundle_id"] = blake3_hex(jcs(b_payload))
    b_body = {"bundle_id": b["bundle_id"], "gate": b["gate"], "producer": b["producer"], "registered_stage": b["registered_stage"]}
    b_pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", b_body)
    _, b_sig = ed25519_sign(prod_seed, b_pre)
    b["signature"] = {"algorithm": "ed25519", "key_id": "prod-1", "signature_hex": b_sig}
    return b

pos = make_bundle(all_steps)
omitted = make_bundle(all_steps[:-1])
reordered = make_bundle([all_steps[1], all_steps[0], *all_steps[2:]])
duplicated = make_bundle([*all_steps, all_steps[0]])

bad_case_outs = [dict(o) for o in expected_outputs]
found_case = False
for o in bad_case_outs:
    if o["name"] == "int-t-01":
        o["digest"] = blake3_hex(b"tampered-int-t-01-expected")
        found_case = True
        break
assert found_case, "expected output int-t-01 not found for tamper control"
altered_case = make_bundle(all_steps, custom_outputs=bad_case_outs)

bad_ctrl_outs = [dict(o) for o in expected_outputs]
found_ctrl = False
for o in bad_ctrl_outs:
    if o["name"] == "mut-tail-p-089":
        o["digest"] = blake3_hex(b"tampered-mut-tail-p-089-expected")
        found_ctrl = True
        break
assert found_ctrl, "expected output mut-tail-p-089 not found for tamper control"
altered_ctrl = make_bundle(all_steps, custom_outputs=bad_ctrl_outs)

for fname, obj in [
    ("positive.json", pos),
    ("mutated_omit.json", omitted),
    ("mutated_reorder.json", reordered),
    ("mutated_duplicate.json", duplicated),
    ("mutated_altered_case.json", altered_case),
    ("mutated_altered_control.json", altered_ctrl),
]:
    with open(os.path.join(bundles_dir, fname), "wb") as fh:
        fh.write(jcs(obj))

print(
    f"{pos['bundle_id']}|{omitted['bundle_id']}|{reordered['bundle_id']}|"
    f"{duplicated['bundle_id']}|{altered_case['bundle_id']}|{altered_ctrl['bundle_id']}"
)
PY
)"
IFS='|' read -r POS_ID OMIT_ID REORD_ID DUP_ID ALT_CASE_ID ALT_CTRL_ID <<<"$GEN_OUT"

TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
chmod 0644 "${STAGING_TRUST_DIR}/trust_root.json"
as_verifier install -m 0600 "${STAGING_TRUST_DIR}/trust_root.json" "$TRUST_ROOT" || exit 7
t1="$(now_ms)"
record_step "assemble-verify-bundle" "assemble Ed25519-signed INT-NUM-001 VerifyBundle and verifier trust root" \
  0 "" "$((t1 - t0))" \
  "{\"synthetic\":true,\"inputs_digest\":\"${FIXTURES_ROSTER_DIGEST}\",\"case_id\":\"INT-NUM-001\",\"expected_digest\":\"${POS_ID}\"}" \
  "positive_bundle=${POS_ID}"

run_verify() {
  local bundle_file="$1"
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  else
    env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  fi
}

# Step 17: fquarry-verify bundle --trust <root> --json positive.json (expect exit 0)
t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive INT-NUM-001 verify exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
print(v["Pass"]["independent_rerun"])
' <<<"$VERIFY_OUT")"
record_step "verify-bundle" "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" \
  0 "" "$((t1 - t0))" \
  "{\"synthetic\":true,\"inputs_digest\":\"${POS_ID}\",\"case_id\":\"INT-NUM-001\",\"expected_digest\":\"${POS_ID}\",\"receipt_id\":\"${RECEIPT_ID}\",\"custody_mode\":\"${CUSTODY_MODE}\",\"runner_host\":\"${ACTUAL_HOST}\"}" \
  "positive_bundle=${POS_ID}"

# Step 18: rerun verifier on omitted, reordered, duplicated, altered-case, and altered-control copies (expect exit 8 each)
t0="$(now_ms)"
for mfile in \
  mutated_omit.json \
  mutated_reorder.json \
  mutated_duplicate.json \
  mutated_altered_case.json \
  mutated_altered_control.json; do
  set +e
  M_OUT="$(run_verify "${BUNDLES_DIR}/${mfile}")"
  M_RC=$?
  set -e
  if [[ "$M_RC" -ne 8 ]]; then
    echo "ERROR: mutated bundle ${mfile} exited ${M_RC}, expected 8: ${M_OUT}" >&2
    exit 8
  fi
done
t1="$(now_ms)"
record_step "verify-mutated-controls" "verify omitted, reordered, duplicated, altered-case, and altered-control INT-NUM-001 bundles all exit 8" \
  8 "FQUARRY-REF-233" "$((t1 - t0))" \
  "{\"synthetic\":true,\"inputs_digest\":\"${OMIT_ID}\",\"case_id\":\"INT-NUM-001-MUTATED-CONTROLS\",\"expected_digest\":\"${ALT_CTRL_ID}\"}" \
  "mutated_altered_control=${ALT_CTRL_ID}"

# Validate complete BD-017 hash-linked 18-step log against preregistered roster
CHECK_OUT="$("${XTASK_CMD[@]}" e2e-log check "$STEP_LOG" --roster "$ROSTER_FILE")" || {
  echo "ERROR: xtask e2e-log check failed: ${CHECK_OUT}" >&2
  exit 8
}

echo "BD-021.15 INT-NUM-001 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; step_log=${STEP_LOG})"
