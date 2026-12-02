#!/usr/bin/env bash
# BD-021.12 (fq-87d) logged end-to-end verification script for GATE-LOGI-01 M0 (KA-AGG-06/08/38).
#
# Writes one hash-linked §40.3 JSONL record per preregistered step through BD-017's
# `xtask e2e-log begin|step|check`. Every record carries `inputs_digest`, `case_id`, and
# `expected_digest` inside `detail`; `verify-bundle` also carries `receipt_id`.
#
# Ordered steps (9, matching fq-87d verbatim):
#   1. digest-fixtures-and-dr1     — digest all 7 fixtures and the DR1 source cut
#   2. run-registered-entrypoint   — execute registered GATE-LOGI-01/M0 offline entry point
#   3. ka-agg-06-and-mutations     — KA-AGG-06 base, $30.40/$30.41 tie, and 600/300 cap residuals
#   4. ka-agg-08-and-mutations     — KA-AGG-08 base and transfer-price/presentation invariance
#   5. ka-agg-38-and-mutations     — KA-AGG-38 break-even, 600k/750k/900k throughput, monthly basis
#   6. basis-negatives-ref-102-104 — REF-102 (metric/wet/FOB/period) and REF-104 (exit 3)
#   7. mutated-verifier-controls   — B5 input swap + 5 mutated VerifyBundles all failing exit 8
#   8. assemble-verify-bundle      — assemble Ed25519-signed positive VerifyBundle + trust root
#   9. verify-bundle               — `fquarry-verify bundle --trust <root-ref> <bundle>` (exit 0)
#
# Single-OS-user local runs record `custody_mode=single_os_user_local_pass_self_verified`
# and never claim cross-UID custody (ADJ-R1-3).

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

RUN_ID="${BD021_12_RUN_ID:-bd-021-12-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT_ROOT="${BD021_12_OUT_DIR:-${REPO_ROOT}/runs/bd-021.12/${RUN_ID}}"
STEP_LOG="${BD021_12_STEP_LOG:-${OUT_ROOT}/step_log.jsonl}"
FIXTURES_DIR="${REPO_ROOT}/crates/fquarry-verify/fixtures/known_answers/gate-logi-01"
DR1_FILE="${REPO_ROOT}/deep-research-results-chatgpt.md"
CUT_ID="m0-gate-logi-01-cut-001"

mkdir -p "$OUT_ROOT" || {
  echo "BD-021.12 PROVISIONING FAILED (exit 5): cannot create output dir ${OUT_ROOT}" >&2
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
CASE_BIN="$(resolve_bin "${GATE_LOGI_01_CASE_BIN:-${BIN_DIR}/examples/gate_logi_01_case}")"

if [[ ! -x "$XTASK_BIN_PATH" || ! -x "$VERIFY_BIN" || ! -x "$CASE_BIN" ]]; then
  if command -v rch >/dev/null 2>&1; then
    RCH_REQUIRE_REMOTE=1 rch exec -- cargo build -j 1 --manifest-path "${REPO_ROOT}/Cargo.toml" \
      -p xtask -p fquarry-verify --bin xtask --bin fquarry-verify --example gate_logi_01_case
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
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd_021_12_XXXXXX")" || exit 5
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${VERIFIER_TMP_BASE}/fquarry_bd_021_12_verifier_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

ROSTER_FILE="${WORKDIR}/bd021_12_roster.json"
python3 -I - "$ROSTER_FILE" <<'PY'
import json, sys
steps = [
    "digest-fixtures-and-dr1",
    "run-registered-entrypoint",
    "ka-agg-06-and-mutations",
    "ka-agg-08-and-mutations",
    "ka-agg-38-and-mutations",
    "basis-negatives-ref-102-104",
    "mutated-verifier-controls",
    "assemble-verify-bundle",
    "verify-bundle",
]
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-021-12-e2e-v1",
    "steps": [
        {
            "step": s,
            "world": "Replay",
            "required_detail_fields": (
                ["inputs_digest", "case_id", "expected_digest", "receipt_id"]
                if s == "verify-bundle"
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

# Step 1: digest each fixture and the DR1 source cut
t0="$(now_ms)"
META_JSON="${WORKDIR}/meta.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" meta >"$META_JSON"
IFS='|' read -r ROSTER_DIGEST DR1_DIGEST < <(
  python3 -I - "$META_JSON" "$DR1_FILE" <<'PY'
import json, struct, subprocess, sys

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

with open(sys.argv[1], "rb") as f:
    meta_raw = f.read()
meta = json.loads(meta_raw.decode("utf-8"))
with open(sys.argv[2], "rb") as f:
    dr1_d = b3_bytes(f.read())
assert dr1_d == meta["dr1_source_cut_digest"], f"DR1 digest mismatch: {dr1_d} != {meta['dr1_source_cut_digest']}"
print(f"{b3_bytes(meta_raw)}|{dr1_d}")
PY
)
t1="$(now_ms)"
record_step "digest-fixtures-and-dr1" "digest all 7 GATE-LOGI-01 fixtures and DR1 source cut" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${DR1_DIGEST}\",\"case_id\":\"GATE-LOGI-01\",\"expected_digest\":\"${ROSTER_DIGEST}\",\"custody_mode\":\"${CUSTODY_MODE}\"}" \
  "fixture_roster=${ROSTER_DIGEST}"

# Step 2: run the registered GATE-LOGI-01/M0 entry point
t0="$(now_ms)"
RERUN_JSON="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" rerun)"
RERUN_DIGEST="$(python3 -I -c 'import json,sys; print(json.loads(sys.stdin.read())["outputs_digest"])' <<<"$RERUN_JSON")"
t1="$(now_ms)"
record_step "run-registered-entrypoint" "gate_logi_01_case --fixtures ${FIXTURES_DIR} --cut ${CUT_ID} rerun" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${ROSTER_DIGEST}\",\"case_id\":\"GATE-LOGI-01-RERUN\",\"expected_digest\":\"${RERUN_DIGEST}\"}" \
  "entrypoint_outputs=${RERUN_DIGEST}"

# Step 3: KA-AGG-06 and its mutations (base, tie, caps)
t0="$(now_ms)"
OUT06="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-06)"
OUT06T="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-06-tie)"
OUT06C="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-06-caps)"
DIG06="$(python3 -I -c 'import json,sys; d=json.loads(sys.argv[1]); print(d["output_digest"])' "$OUT06C")"
IN06="$(python3 -I -c 'import json,sys; d=json.loads(sys.argv[1]); print(d["inputs_digest"])' "$OUT06")"
t1="$(now_ms)"
record_step "ka-agg-06-and-mutations" "gate_logi_01_case case ka-agg-06 + ka-agg-06-tie + ka-agg-06-caps" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${IN06}\",\"case_id\":\"KA-AGG-06\",\"expected_digest\":\"${DIG06}\"}" \
  "ka_agg_06_caps=${DIG06}"

# Step 4: KA-AGG-08 and its transfer-price mutations
t0="$(now_ms)"
OUT08="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-08)"
OUT08M="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-08-transfer-mutation)"
DIG08="$(python3 -I -c 'import json,sys; d=json.loads(sys.argv[1]); print(d["output_digest"])' "$OUT08M")"
IN08="$(python3 -I -c 'import json,sys; d=json.loads(sys.argv[1]); print(d["inputs_digest"])' "$OUT08")"
t1="$(now_ms)"
record_step "ka-agg-08-and-mutations" "gate_logi_01_case case ka-agg-08 + ka-agg-08-transfer-mutation" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${IN08}\",\"case_id\":\"KA-AGG-08\",\"expected_digest\":\"${DIG08}\"}" \
  "ka_agg_08_transfer=${DIG08}"

# Step 5: KA-AGG-38 and its throughput and period mutations
t0="$(now_ms)"
OUT38="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-38)"
OUT38M="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" case ka-agg-38-throughput-period)"
DIG38="$(python3 -I -c 'import json,sys; d=json.loads(sys.argv[1]); print(d["output_digest"])' "$OUT38M")"
IN38="$(python3 -I -c 'import json,sys; d=json.loads(sys.argv[1]); print(d["inputs_digest"])' "$OUT38")"
t1="$(now_ms)"
record_step "ka-agg-38-and-mutations" "gate_logi_01_case case ka-agg-38 + ka-agg-38-throughput-period" 0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${IN38}\",\"case_id\":\"KA-AGG-38\",\"expected_digest\":\"${DIG38}\"}" \
  "ka_agg_38_throughput=${DIG38}"

# Step 6: Basis negatives (FQUARRY-REF-102 and FQUARRY-REF-104, each exit 3)
t0="$(now_ms)"
LAST_NEG_DIG=""
for spec in \
  "basis-metric-tonne-unconverted:FQUARRY-REF-102:3" \
  "basis-wet-unconverted:FQUARRY-REF-102:3" \
  "basis-fob-vs-delivered:FQUARRY-REF-102:3" \
  "basis-annual-vs-monthly:FQUARRY-REF-102:3" \
  "ratio-invalid-or-overflow:FQUARRY-REF-104:3"; do
  IFS=':' read -r cid exp_ref exp_rc <<<"$spec"
  set +e
  c_out="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" control "$cid")"
  c_rc=$?
  set -e
  if [[ "$c_rc" -ne "$exp_rc" ]]; then
    echo "ERROR: basis negative ${cid} exited ${c_rc}, expected ${exp_rc}" >&2
    exit 8
  fi
  IFS='|' read -r act_ref c_dig < <(python3 -I -c 'import json,sys; d=json.loads(sys.stdin.read()); print(d["actual_refusal"]+"|"+d["output_digest"])' <<<"$c_out")
  if [[ "$act_ref" != "$exp_ref" ]]; then
    echo "ERROR: basis negative ${cid} refused ${act_ref}, expected ${exp_ref}" >&2
    exit 8
  fi
  LAST_NEG_DIG="$c_dig"
done
t1="$(now_ms)"
record_step "basis-negatives-ref-102-104" "run 4 FQUARRY-REF-102 basis negatives and FQUARRY-REF-104 ratio negative (exit 3)" \
  3 "FQUARRY-REF-102" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${ROSTER_DIGEST}\",\"case_id\":\"GATE-LOGI-01-BASIS-NEGATIVES\",\"expected_digest\":\"${LAST_NEG_DIG}\"}" \
  "basis_negatives=${LAST_NEG_DIG}"

# Generate trust root + positive & 5 mutated VerifyBundles (B5 swap, altered expected, drop, reorder, duplicate)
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

prod_seed = bytes([0x45] * 32)
wit_seed = bytes([0x56] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd021-12-clean-tree"),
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
ctrl_by_id = {c["control_id"]: c for c in meta["controls"]}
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
expected_steps = [
    {
        "step": s,
        "expected_cut": cut,
        "expected_world": "Replay",
        "expected_exit_code": (ctrl_by_id[s]["expected_exit"] if s in ctrl_by_id else 0),
    }
    for s in all_steps
]

stage_body = {
    "gate": meta["gate_id"],
    "scope": "bd-021.12-gate-logi-01-m0",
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
    "allowed_oracles": ["dr1-exact-rational-derivation"],
    "allowed_observations": [],
    "registered_entrypoint": {"kind": "builtin_gate_logi01_v1"},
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
    "trust_root_id": "bd-021-12-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-logi-e2e",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-logi-e2e", "key_id": "prod-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-logi-e2e", "key_id": "wit-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-021-12-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
base_inputs = [
    {"name": inp["name"], "digest": inp["digest"], "provenance": "protocol_control"}
    for inp in meta["pinned_inputs"]
]

def chain(names, outs_map):
    prev = genesis
    recs = []
    for idx, s in enumerate(names):
        is_ctrl = s in ctrl_by_id
        rec = {
            "run_id": run_id,
            "step": s,
            "world": "Replay",
            "command": f"gate-logi-01 --step {s}",
            "argv_digest": blake3_hex(s.encode("utf-8")),
            "exit_code": (ctrl_by_id[s]["expected_exit"] if is_ctrl else 0),
            "refusal_code": (ctrl_by_id[s]["expected_refusal"] if is_ctrl else None),
            "duration_ms": "1",
            "output_digests": ({s: outs_map[s]} if s in outs_map else {}),
            "detail": {"cut": cut},
            "seq": str(idx),
            "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        recs.append(rec)
    return recs

def make_bundle(step_names, custom_inputs=None, custom_outputs=None):
    inps = custom_inputs if custom_inputs is not None else list(base_inputs)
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
        "witness_principal": "fquarry-witness-logi-e2e",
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
        "inputs": inps,
        "steps": steps,
        "outputs": outs,
        "producer": "fquarry-producer-logi-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-logi-e2e", "storage": "file:///spool/bd-021-12.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "dr1-exact-rational-derivation", "derivation": blake3_hex(b"dr1-logi-derivation")}},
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

b5_inps = [dict(x) for x in base_inputs]
b5_inps[0]["digest"] = blake3_hex(b"b5-swap-14.50+10.50+3.00+2.40")
b5_id = write_b("mutated_b5_swap", make_bundle(all_steps, custom_inputs=b5_inps))

alt_outs = [dict(x) for x in expected_outputs]
alt_outs[0]["digest"] = blake3_hex(b"altered-expected-value")
alt_id = write_b("mutated_altered_expected", make_bundle(all_steps, custom_outputs=alt_outs))

drop_id = write_b("mutated_drop", make_bundle([s for s in all_steps if s != "ka-agg-38"]))
reord = list(all_steps); reord[0], reord[1] = reord[1], reord[0]
reord_id = write_b("mutated_reorder", make_bundle(reord))
dup_id = write_b("mutated_duplicate", make_bundle(["ka-agg-06"] + all_steps))

print(f"{pos_id}|{b5_id}|{alt_id}|{drop_id}|{reord_id}|{dup_id}")
PY
)"
IFS='|' read -r POS_ID B5_ID ALT_ID DROP_ID REORD_ID DUP_ID <<<"$GEN_OUT"

TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
chmod 0644 "${STAGING_TRUST_DIR}/trust_root.json"
as_verifier install -m 0600 "${STAGING_TRUST_DIR}/trust_root.json" "$TRUST_ROOT" || exit 7

run_verify() {
  local bundle_file="$1"
  if [[ "$TWO_USER_MODE" == "true" ]]; then
    sudo -n -u "$VERIFIER_OS_USER" env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  else
    env -i "$VERIFY_BIN" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
  fi
}

# Step 7: Mutated verifier controls (B5 input swap control + all 5 mutated VerifyBundles -> exit 8)
t0="$(now_ms)"
set +e
B5_CTRL_OUT="$("$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" control mutation-b5-input-swap)"
B5_CTRL_RC=$?
set -e
if [[ "$B5_CTRL_RC" -ne 8 ]]; then
  echo "ERROR: mutation-b5-input-swap exited ${B5_CTRL_RC}, expected 8" >&2
  exit 8
fi
for mfile in mutated_b5_swap.json mutated_altered_expected.json mutated_drop.json mutated_reorder.json mutated_duplicate.json; do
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
record_step "mutated-verifier-controls" "verify B5 input-swap, altered-expected, dropped, reordered, and duplicate VerifyBundles all fail exit 8" \
  8 "FQUARRY-REF-233" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${B5_ID}\",\"case_id\":\"GATE-LOGI-01-MUTATED-CONTROLS\",\"expected_digest\":\"${DUP_ID}\"}" \
  "mutated_b5=${B5_ID}"

# Step 8: Assemble the positive VerifyBundle
t0="$(now_ms)"
test -s "${BUNDLES_DIR}/positive.json" || exit 8
t1="$(now_ms)"
record_step "assemble-verify-bundle" "assemble Ed25519-signed GATE-LOGI-01 VerifyBundle and verifier trust root" \
  0 "" "$((t1 - t0))" \
  "{\"inputs_digest\":\"${ROSTER_DIGEST}\",\"case_id\":\"GATE-LOGI-01\",\"expected_digest\":\"${POS_ID}\"}" \
  "positive_bundle=${POS_ID}"

# Step 9: fquarry-verify bundle --trust <root-ref> <bundle> (exit 0)
t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-LOGI-01 verify exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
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
  "{\"inputs_digest\":\"${POS_ID}\",\"case_id\":\"GATE-LOGI-01\",\"expected_digest\":\"${POS_ID}\",\"receipt_id\":\"${RECEIPT_ID}\",\"custody_mode\":\"${CUSTODY_MODE}\"}" \
  "positive_bundle=${POS_ID}"

# Validate complete BD-017 hash-linked 9-step log against preregistered roster
CHECK_OUT="$("${XTASK_CMD[@]}" e2e-log check "$STEP_LOG" --roster "$ROSTER_FILE")" || {
  echo "ERROR: xtask e2e-log check failed: ${CHECK_OUT}" >&2
  exit 8
}

echo "BD-021.12 GATE-LOGI-01 E2E PASS (${CUSTODY_MODE}; receipt=${RECEIPT_ID}; step_log=${STEP_LOG})"
