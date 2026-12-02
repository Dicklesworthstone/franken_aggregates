#!/usr/bin/env bash
# BD-021.01 (fq-0c6) logged end-to-end verification script for GATE-ACCT-01 M0 (16/16).
#
# Writes one hash-linked §40.3 JSONL record per preregistered step through BD-017's
# `xtask e2e-log begin|step|check`. Every record carries `inputs_digest`, `case_id`, and
# `expected_digest` inside `detail`; `verify` also carries `receipt_id`.
#
# Ordered steps:
#   pins, kat-agg-01..kat-agg-15, kat-agg-18, 11 negative controls, oracle, bundle,
#   verify (exit 0), verify-mutated-omit-kat-agg-18 (exit 8),
#   verify-mutated-reorder (exit 8), verify-mutated-duplicate (exit 8).
#
# Single-OS-user local runs record `custody_mode=single_os_user_local_pass_self_verified`
# and never claim cross-UID custody (ADJ-R1-3).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

RUN_ID="${BD021_01_RUN_ID:-bd-021-01-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD021_01_OUT_DIR:-${REPO_ROOT}/runs/bd-021.01/${RUN_ID}}"
STEP_LOG="${BD021_01_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"
FIXTURES_DIR="${REPO_ROOT}/crates/fquarry-verify/fixtures/known_answers/gate-acct-01"
CUT_ID="m0-gate-acct-01-cut-001"

mkdir -p "$OUT_ROOT" || {
  echo "BD-021.01 PROVISIONING FAILED (exit 5): cannot create output dir ${OUT_ROOT}" >&2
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

# Build and run in ONE rch job on remote workers if cross-OS (`--job`):
#   rch exec --job -- env -u CARGO_TARGET_DIR \
#     bash -c 'cargo build -p xtask -p fquarry-verify --bin xtask --bin fquarry-verify --example gate_acct_01_case && tests/e2e/bd-021.01.sh'
BIN_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/debug"
XTASK_BIN_PATH="$(resolve_bin "${XTASK_BIN:-${BIN_DIR}/xtask}")"
VERIFY_BIN="$(resolve_bin "${FQUARRY_VERIFY_BIN:-${BIN_DIR}/fquarry-verify}")"
CASE_BIN="$(resolve_bin "${GATE_ACCT_01_CASE_BIN:-${BIN_DIR}/examples/gate_acct_01_case}")"

if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" || ! -x "$CASE_BIN" ]]; then
  if command -v rch >/dev/null 2>&1; then
    RCH_REQUIRE_REMOTE=1 rch exec -- cargo build -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" \
      -p xtask -p fquarry-verify --bin xtask --bin fquarry-verify --example gate_acct_01_case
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
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_021_01_XXXXXX")" || exit 5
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${VERIFIER_TMP_BASE}/fquarry_bd_021_01_verifier_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

CASE_STEPS=(
  kat-agg-01 kat-agg-02 kat-agg-03 kat-agg-04 kat-agg-05
  kat-agg-06 kat-agg-07 kat-agg-08 kat-agg-09 kat-agg-10
  kat-agg-11 kat-agg-12 kat-agg-13 kat-agg-14 kat-agg-15
  kat-agg-18
)
NEG_CONTROLS=(
  "kat-agg-01-unfloored:FQUARRY-REF-439:8"
  "kat-agg-01-tx-half-even:FQUARRY-REF-439:8"
  "kat-agg-04-plug:FQUARRY-REF-853:3"
  "kat-agg-05-duplicate-phase:FQUARRY-REF-439:8"
  "kat-agg-07-lithology-only:FQUARRY-REF-438:4"
  "kat-agg-08-posted-drift:FQUARRY-REF-439:8"
  "kat-agg-08-flat-charge:FQUARRY-REF-439:8"
  "kat-agg-14-226.800:FQUARRY-REF-439:8"
  "kat-agg-15-unknown-imposition:FQUARRY-REF-438:4"
  "missing-basis:FQUARRY-REF-104:3"
  "zero-denominator:FQUARRY-REF-104:3"
)

ROSTER_FILE="${WORKDIR}/bd021_01_roster.json"
python3 -I - "$ROSTER_FILE" <<'PY'
import json, sys
steps = [
    "pins",
    "kat-agg-01", "kat-agg-02", "kat-agg-03", "kat-agg-04", "kat-agg-05",
    "kat-agg-06", "kat-agg-07", "kat-agg-08", "kat-agg-09", "kat-agg-10",
    "kat-agg-11", "kat-agg-12", "kat-agg-13", "kat-agg-14", "kat-agg-15",
    "kat-agg-18",
    "kat-agg-01-unfloored", "kat-agg-01-tx-half-even", "kat-agg-04-plug",
    "kat-agg-05-duplicate-phase", "kat-agg-07-lithology-only",
    "kat-agg-08-posted-drift", "kat-agg-08-flat-charge", "kat-agg-14-226.800",
    "kat-agg-15-unknown-imposition", "missing-basis", "zero-denominator",
    "oracle", "bundle", "verify",
    "verify-mutated-omit-kat-agg-18", "verify-mutated-reorder", "verify-mutated-duplicate",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-021-01-e2e-v1",
    "steps": [
        {
            "step": s,
            "world": "Replay",
            "required_detail_fields": (
                ["inputs_digest", "case_id", "expected_digest", "receipt_id"]
                if s == "verify"
                else ["inputs_digest", "case_id", "expected_digest"]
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

# Step 1: pins (toolchain, build pins, fixture-roster digest)
t0="$(now_ms)"
META_JSON="${WORKDIR}/meta.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" meta >"$META_JSON"
ROSTER_DIGEST="$(python3 -I -c '
import hashlib, json, subprocess, sys
with open(sys.argv[1], "rb") as f:
    raw = f.read()
try:
    h = subprocess.run(["b3sum", "--no-names"], input=raw, capture_output=True, check=True).stdout.decode().strip()
except FileNotFoundError:
    h = hashlib.sha256(raw).hexdigest()
print(h)
' "$META_JSON")"
RUSTC_VER="$(rustc --version 2>/dev/null || echo unknown)"
t1="$(now_ms)"
record_step "pins" "capture toolchain pins and 16-case fixture roster digest" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${ROSTER_DIGEST}\",\"case_id\":\"GATE-ACCT-01\",\"expected_digest\":\"${ROSTER_DIGEST}\",\"rustc\":\"${RUSTC_VER}\",\"custody_mode\":\"${CUSTODY_MODE}\"}" \
  "fixture_roster=${ROSTER_DIGEST}"

# Steps 2..17: 16 KAT-AGG cases in exact roster order
for step_id in "${CASE_STEPS[@]}"; do
  t0="$(now_ms)"
  out_json="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case "$step_id")"
  t1="$(now_ms)"
  IFS='|' read -r cid in_dig exp_dig out_dig < <(
    python3 -I -c '
import json, sys
d = json.loads(sys.stdin.read())
print("|".join([d["case_id"], d["inputs_digest"], d["expected_digest"], d["output_digest"]]))
' <<<"$out_json"
  )
  record_step "$step_id" "gate_acct_01_case --fixtures ${FIXTURES_DIR} --cut ${CUT_ID} case ${step_id}" \
    0 "" "$((t1 - t0))" \
    "{\"inputs_digest\":\"${in_dig}\",\"case_id\":\"${cid}\",\"expected_digest\":\"${exp_dig}\"}" \
    "${step_id}=${out_dig}"
done

# Steps 18..28: 11 registered negative controls
for spec in "${NEG_CONTROLS[@]}"; do
  IFS=':' read -r ctrl_id exp_ref exp_exit <<<"$spec"
  t0="$(now_ms)"
  set +e
  ctrl_out="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" control "$ctrl_id")"
  rc=$?
  set -e
  t1="$(now_ms)"
  if [[ "$rc" -ne "$exp_exit" ]]; then
    echo "ERROR: negative control ${ctrl_id} exited ${rc}, expected ${exp_exit}" >&2
    exit 8
  fi
  IFS='|' read -r act_ref out_dig < <(
    python3 -I -c '
import json, sys
d = json.loads(sys.stdin.read())
print("|".join([d["actual_refusal"], d["output_digest"]]))
' <<<"$ctrl_out"
  )
  if [[ "$act_ref" != "$exp_ref" ]]; then
    echo "ERROR: negative control ${ctrl_id} refused ${act_ref}, expected ${exp_ref}" >&2
    exit 8
  fi
  record_step "$ctrl_id" "gate_acct_01_case --fixtures ${FIXTURES_DIR} --cut ${CUT_ID} control ${ctrl_id}" \
    "$rc" "$act_ref" "$((t1 - t0))" \
    "{\"inputs_digest\":\"${ROSTER_DIGEST}\",\"case_id\":\"${ctrl_id}\",\"expected_digest\":\"${out_dig}\"}" \
    "${ctrl_id}=${out_dig}"
done

# Step 29: oracle (pinned b8_money_checks.py and x7_agy2_b8_audit.py §2 copied outside Brenner tree, python3 -I)
t0="$(now_ms)"
ORACLE_DIR="${WORKDIR}/oracle_copy"
mkdir -p "$ORACLE_DIR"
cp "${REPO_ROOT}/planning/brenner/deliverables/scripts/b8_money_checks.py" "$ORACLE_DIR/b8_money_checks.py"
cp "${REPO_ROOT}/planning/brenner/deliverables/scripts/x7_agy2_b8_audit.py" "$ORACLE_DIR/x7_agy2_b8_audit.py"
python3 -I "$ORACLE_DIR/b8_money_checks.py" >"${ORACLE_DIR}/b8.out"
python3 -I -c '
import importlib.util, sys
spec = importlib.util.spec_from_file_location("x7", sys.argv[1])
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
mod.arithmetic_and_model_audits()
' "$ORACLE_DIR/x7_agy2_b8_audit.py" >"${ORACLE_DIR}/x7_s2.out"
IFS='|' read -r B8_OUT_DIG X7_OUT_DIG < <(
  python3 -I - "${ORACLE_DIR}/b8.out" "${ORACLE_DIR}/x7_s2.out" "${FIXTURES_DIR}/oracle_outputs.json" <<'PY'
import json, struct, subprocess, sys

def b3(path):
    with open(path, "rb") as f:
        data = f.read()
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

b8_d = b3(sys.argv[1])
x7_d = b3(sys.argv[2])
with open(sys.argv[3], "r", encoding="utf-8") as f:
    rec = json.load(f)
assert b8_d == rec["oracles"][0]["stdout_blake3"], f"b8 oracle mismatch: {b8_d}"
assert x7_d == rec["oracles"][1]["stdout_blake3"], f"x7 §2 oracle mismatch: {x7_d}"
print(f"{b8_d}|{x7_d}")
PY
)
t1="$(now_ms)"
record_step "oracle" "python3 -I b8_money_checks.py and x7_agy2_b8_audit.py section 2 from isolated copies" \
  0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${B8_OUT_DIG}\",\"case_id\":\"GATE-ACCT-01-ORACLE\",\"expected_digest\":\"${X7_OUT_DIG}\"}" \
  "oracle_b8=${B8_OUT_DIG}"

# Step 30: bundle (generate verifier trust root + signed positive + 3 mutated VerifyBundles)
t0="$(now_ms)"
STAGING_TRUST_DIR="${WORKDIR}/trust_staging"
mkdir -p "$STAGING_TRUST_DIR"
chmod 0755 "$STAGING_TRUST_DIR"

GEN_OUT="$(python3 -I - "$META_JSON" "$BUNDLES_DIR" "$STAGING_TRUST_DIR" "$TWO_USER_MODE" <<'PY'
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

prod_seed = bytes([0x41] * 32)
wit_seed = bytes([0x52] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd021-01-clean-tree"),
    "generated_sources": [],
    "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
    "build_scripts_and_proc_macros": [],
    "toolchain": toolchain,
    "lock_checksums": blake3_hex(b"Cargo.lock:m0"),
    "feature_union": blake3_hex(b"features:default"),
    "runner": {"kind": "RchWorker", "host": "rch-worker-01.local", "toolchain": toolchain, "clean_input_manifest": None},
}
manifest_digest = blake3_hex(jcs(manifest))
runner_receipt = {"kind": "RchWorker", "host": "rch-worker-01.local", "toolchain": toolchain, "clean_input_manifest": manifest_digest}
runner_id_digest = blake3_hex(jcs({"host": runner_receipt["host"], "kind": runner_receipt["kind"], "toolchain": runner_receipt["toolchain"]}))

all_steps = [c["step_id"] for c in meta["cases"]] + [c["control_id"] for c in meta["controls"]]
expected_outputs = (
    [{"name": c["step_id"], "digest": c["output_digest"]} for c in meta["cases"]]
    + [{"name": c["control_id"], "digest": c["output_digest"]} for c in meta["controls"]]
)
out_by_name = {o["name"]: o["digest"] for o in expected_outputs}
cut = meta["cut"]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": meta["roster_id"],
    "steps": [{"step": s, "world": "Replay", "required_detail_fields": ["cut"]} for s in all_steps],
}
roster_digest = blake3_hex(jcs(roster))
expected_steps = [{"step": s, "expected_cut": cut, "expected_world": "Replay", "expected_exit_code": None} for s in all_steps]

stage_body = {
    "gate": meta["gate_id"],
    "scope": "bd-021.01-gate-acct-01-m0",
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
    "allowed_runner_hosts": ["rch-worker-01.local"],
    "allowed_args": [
        {"flag": "--mode", "allowed_values": ["deterministic"]},
        {"flag": "--cut", "allowed_values": [cut]},
    ],
    "allowed_oracles": ["b8-x7-python3-I"],
    "allowed_observations": [],
    "registered_entrypoint": {"kind": "builtin_gate_acct01_v1"},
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
    "trust_root_id": "bd-021-01-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-acct-e2e",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-acct-e2e", "key_id": "prod-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-acct-e2e", "key_id": "wit-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-021-01-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
inputs = [
    {"name": c["step_id"], "digest": c["inputs_digest"], "provenance": ("pinned_empirical" if c["step_id"] == "kat-agg-14" else "protocol_control")}
    for c in meta["cases"]
]
inputs_vec_digest = blake3_hex(jcs(inputs))

def chain(names):
    prev = genesis
    recs = []
    for idx, s in enumerate(names):
        rec = {
            "run_id": run_id,
            "step": s,
            "world": "Replay",
            "command": f"gate-acct-01 --step {s}",
            "argv_digest": blake3_hex(s.encode("utf-8")),
            "exit_code": 0,
            "refusal_code": None,
            "duration_ms": "1",
            "output_digests": ({s: out_by_name[s]} if s in out_by_name else {}),
            "detail": {"cut": cut},
            "seq": str(idx),
            "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        recs.append(rec)
    return recs

def make_bundle(step_names):
    steps = chain(step_names)
    wit = {
        "schema": "fquarry.coverage_witness.v2",
        "expected_roster_digest": roster_digest,
        "window_start": "1700000000000000000",
        "window_end": "1700000060000000000",
        "observed_at": "1700000030000000000",
        "terminal_position": str(len(all_steps)),
        "information_target": str(len(all_steps)),
        "information_observed": str(len(all_steps)),
        "witness_principal": "fquarry-witness-acct-e2e",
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
        "pins": {"toolchain": toolchain, "components": [{"name": "fquarry-verify", "commit": "0123456789abcdef0123456789abcdef01234567", "binary_digest": blake3_hex(b"fquarry-verify")}], "unpinned": False},
        "inputs": inputs,
        "steps": steps,
        "outputs": expected_outputs,
        "producer": "fquarry-producer-acct-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-acct-e2e", "storage": "file:///spool/bd-021-01.json"}},
            {"Recomputation": {"pinned_inputs": inputs_vec_digest}},
            {"Implementation": {"oracle": "b8-x7-python3-I", "derivation": blake3_hex(b"b8-x7-oracle")}},
        ],
        "runner": runner_receipt,
        "clean_build_manifest": manifest,
        "declared_support": ("external_deterministic_control" if two_user else "local_deterministic_control"),
        "argv": ["--mode", "deterministic", "--cut", cut],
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

def write_b(name, obj):
    p = os.path.join(bundles_dir, f"{name}.json")
    with open(p, "wb") as f:
        f.write(jcs(obj))
    os.chmod(p, 0o644)
    return obj["bundle_id"]

pos_id = write_b("positive", make_bundle(all_steps))
omit_id = write_b("mutated_omit", make_bundle([s for s in all_steps if s != "kat-agg-18"]))
reord = list(all_steps); reord[1], reord[2] = reord[2], reord[1]
reord_id = write_b("mutated_reorder", make_bundle(reord))
dup_id = write_b("mutated_duplicate", make_bundle(["kat-agg-01"] + all_steps))
print(f"{pos_id}|{omit_id}|{reord_id}|{dup_id}")
PY
)"
IFS='|' read -r POS_ID OMIT_ID REORD_ID DUP_ID <<<"$GEN_OUT"

TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
chmod 0644 "${STAGING_TRUST_DIR}/trust_root.json"
as_verifier install -m 0600 "${STAGING_TRUST_DIR}/trust_root.json" "$TRUST_ROOT" || exit 7
t1="$(now_ms)"
record_step "bundle" "build Ed25519-signed GATE-ACCT-01 positive and 3 mutated VerifyBundles" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${ROSTER_DIGEST}\",\"case_id\":\"GATE-ACCT-01\",\"expected_digest\":\"${POS_ID}\"}" \
  "positive_bundle=${POS_ID}"

run_verify() {
  local bundle_file="$1"
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  else
    env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  fi
}

# Step 31: verify (positive -> exit 0, Pass with receipt_id)
t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-ACCT-01 verify exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
print(v["Pass"]["independent_rerun"])
' <<<"$VERIFY_OUT")"
record_step "verify" "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" \
  0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${POS_ID}\",\"case_id\":\"GATE-ACCT-01\",\"expected_digest\":\"${POS_ID}\",\"receipt_id\":\"${RECEIPT_ID}\",\"custody_mode\":\"${CUSTODY_MODE}\"}" \
  "positive_bundle=${POS_ID}"

# Steps 32..34: 3 mutated bundles (omit kat-agg-18, reorder, duplicate) -> each exit 8
for spec in \
  "verify-mutated-omit-kat-agg-18:mutated_omit.json:${OMIT_ID}" \
  "verify-mutated-reorder:mutated_reorder.json:${REORD_ID}" \
  "verify-mutated-duplicate:mutated_duplicate.json:${DUP_ID}"; do
  IFS=':' read -r step_name bfile bid <<<"$spec"
  t0="$(now_ms)"
  set +e
  M_OUT="$(run_verify "${BUNDLES_DIR}/${bfile}")"
  M_RC=$?
  set -e
  t1="$(now_ms)"
  if [[ "$M_RC" -ne 8 ]]; then
    echo "ERROR: mutated bundle ${step_name} exited ${M_RC}, expected 8: ${M_OUT}" >&2
    exit 8
  fi
  M_REF="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
print((env.get("refusal") or {}).get("code", "FQUARRY-REF-232"))
' <<<"$M_OUT")"
  record_step "$step_name" "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/${bfile}" \
    "$M_RC" "$M_REF" "$((t1 - t0))" \
    "{\"inputs_digest\":\"${bid}\",\"case_id\":\"${step_name}\",\"expected_digest\":\"${bid}\"}" \
    "mutated_bundle=${bid}"
done

# Validate complete BD-017 hash-linked step log against preregistered roster
CHECK_OUT="$("${XTASK_CMD[@]}" e2e-log check "$STEP_LOG" --roster "$ROSTER_FILE")" || {
  echo "ERROR: xtask e2e-log check failed: ${CHECK_OUT}" >&2
  exit 8
}

echo "BD-021.01 GATE-ACCT-01 E2E PASS (${CUSTODY_MODE}; receipt=${RECEIPT_ID}; step_log=${STEP_LOG})"
