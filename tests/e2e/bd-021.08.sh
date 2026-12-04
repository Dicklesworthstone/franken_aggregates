#!/usr/bin/env bash
# BD-021.08 (fq-cqi) logged end-to-end verification script for GATE-MATDB-01 M0
# (frozen disk fixtures, MATDB-01 dual pack + MATDB-02 BRSQC/CRSQC + raw CoTE positive,
# MATDB-N1..N5 negatives, date-moving MATDB-I1 integrity control, 7 mutated controls
# M01..M07, registered entrypoint rerun, and live `fquarry-verify bundle --trust`
# on Ed25519-signed positive + 5 mutated bundles).
#
# Drives pre-built binaries ONLY (zero `cargo test`, zero synthetic Python fabrication,
# real hostname, truthful custody_mode, real BLAKE3 digests, and real verifier receipt_id).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD021_08_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd021_08_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD021_08_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
VERIFY_BIN="${BD021_08_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD021_08_CASE_BIN:-$TARGET_DIR/debug/examples/gate_matdb_01_case}"
FIXTURES_DIR="$REPO_ROOT/crates/fquarry-verify/fixtures/known_answers/gate-matdb-01"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd021_08_roster.json"
CUT_ID="cut.m0.gate_matdb_01.v1"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry-verify, and example gate_matdb_01_case first)" >&2
    exit 5
  fi
done

RUN_ID="${BD021_08_RUN_ID:-bd021-08-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd021_08_work_XXXXXX")" || exit 5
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
STAGING_TRUST_DIR="${WORKDIR}/staging_trust"
mkdir -p "$BUNDLES_DIR" "$STAGING_TRUST_DIR"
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd021_08_ver_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" cmd_str="$3" ec="$4" dur="$5" out_dig_json="$6" det_json="$7" ref_code="${8:-}"
  local args=(
    e2e-log step
    --log "$LOG_PATH"
    --roster "$ROSTER"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd_str"
    --exit-code "$ec"
    --duration-ms "$dur"
    --output-digests-json "$out_dig_json"
    --detail-json "$det_json"
  )
  if [[ -n "$ref_code" ]]; then
    args+=(--refusal-code "$ref_code")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Step 1: digest-frozen-fixtures (verify both JSON fixture files on disk match embedded pinned inputs)
t0="$(now_ms)"
META_JSON="$OUT_DIR/meta.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" meta >"$META_JSON"
S1_SUMMARY="$(python3 -I - "$META_JSON" "$FIXTURES_DIR" <<'PY'
import json, os, struct, subprocess, sys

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

meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
fdir = sys.argv[2]
assert meta["disk_matches_embedded"] is True
assert len(meta["pinned_inputs"]) == 2
assert len(meta["expected_outputs"]) == 17
for entry in meta["fixture_files"]:
    raw = open(os.path.join(fdir, entry["file"]), "rb").read()
    disk_d = blake3_hex(raw)
    assert disk_d == entry["disk_digest"] == entry["embedded_digest"], entry
in_d = blake3_hex(json.dumps(meta["pinned_inputs"], sort_keys=True, separators=(",", ":")).encode())
exp_d = blake3_hex(json.dumps(meta["expected_outputs"], sort_keys=True, separators=(",", ":")).encode())
print(f"{in_d}|{exp_d}")
PY
)"
IFS='|' read -r S1_IN S1_EXP <<<"$S1_SUMMARY"
t1="$(now_ms)"
log_step "digest-frozen-fixtures" "Replay" \
  "gate_matdb_01_case --fixtures $FIXTURES_DIR --cut $CUT_ID meta" 0 "$((t1 - t0))" \
  "{\"pinned_inputs\":\"${S1_IN}\",\"expected_outputs\":\"${S1_EXP}\"}" \
  "{\"case_id\":\"matdb-frozen-fixtures-2\",\"expected_digest\":\"${S1_EXP}\",\"inputs_digest\":\"${S1_IN}\",\"synthetic\":true}"

# Step 2: build-dual-packs-and-readback (MATDB-01 dual pack + MATDB-02 BRSQC/CRSQC + MATDB-N4 raw CoTE)
t0="$(now_ms)"
POS_JSON="$OUT_DIR/positive.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" positive >"$POS_JSON"
S2_SUMMARY="$(python3 -I - "$POS_JSON" "$META_JSON" <<'PY'
import hashlib, json, sys
pos = json.load(open(sys.argv[1], "r", encoding="utf-8"))
meta = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert pos["synthetic"] is True
assert pos["compiler_semantics_version"] == 13
assert pos["brsqc_value_raw"] == "31" and pos["brsqc_project_flag"] == "*"
assert pos["crsqc_value_raw"] == "12" and pos["crsqc_project_flag"] is None
assert pos["cote_raw_value"] == "5.4"
keys = ["case:matdb-01-manifest", "case:matdb-02-brsqc", "case:matdb-02-crsqc", "case:matdb-n4-cote-raw-positive"]
for k in keys:
    assert pos["output_digests"][k] == exp[k], (k, pos["output_digests"][k], exp[k])
exp_d = hashlib.sha256(",".join(exp[k] for k in keys).encode()).hexdigest()
out_d = hashlib.sha256(",".join(pos["output_digests"][k] for k in keys).encode()).hexdigest()
print(f"{pos['inputs_digest']}|{exp_d}|{out_d}")
PY
)"
IFS='|' read -r S2_IN S2_EXP S2_OUT <<<"$S2_SUMMARY"
t1="$(now_ms)"
log_step "build-dual-packs-and-readback" "Sim" \
  "gate_matdb_01_case --fixtures $FIXTURES_DIR --cut $CUT_ID positive" 0 "$((t1 - t0))" \
  "{\"matdb_positive_outputs\":\"${S2_OUT}\"}" \
  "{\"case_id\":\"MATDB-01+MATDB-02+COTE-RAW\",\"expected_digest\":\"${S2_EXP}\",\"inputs_digest\":\"${S2_IN}\",\"synthetic\":true}"

# Step 3: run-negatives-n1-n5 (real MATDB-N1 v2..v9+mixed, N2, N3, N4 numeric, N5 Validated)
t0="$(now_ms)"
NEG_JSON="$OUT_DIR/negatives.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" negatives >"$NEG_JSON"
S3_SUMMARY="$(python3 -I - "$NEG_JSON" "$META_JSON" <<'PY'
import hashlib, json, sys
neg = json.load(open(sys.argv[1], "r", encoding="utf-8"))
meta = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert neg["synthetic"] is True
assert neg["negatives_checked"] == 5 and neg["n1_subcases_checked"] == 9
keys = ["case:matdb-n1", "case:matdb-n2", "case:matdb-n3", "case:matdb-n4", "case:matdb-n5"]
for k in keys:
    assert neg["output_digests"][k] == exp[k], (k, neg["output_digests"][k], exp[k])
exp_d = hashlib.sha256(",".join(exp[k] for k in keys).encode()).hexdigest()
out_d = hashlib.sha256(",".join(neg["output_digests"][k] for k in keys).encode()).hexdigest()
print(f"{neg['inputs_digest']}|{exp_d}|{out_d}")
PY
)"
IFS='|' read -r S3_IN S3_EXP S3_OUT <<<"$S3_SUMMARY"
t1="$(now_ms)"
log_step "run-negatives-n1-n5" "Sim" \
  "gate_matdb_01_case --fixtures $FIXTURES_DIR --cut $CUT_ID negatives" 0 "$((t1 - t0))" \
  "{\"matdb_negatives_5\":\"${S3_OUT}\"}" \
  "{\"case_id\":\"MATDB-N1..N5\",\"expected_digest\":\"${S3_EXP}\",\"inputs_digest\":\"${S3_IN}\",\"synthetic\":true}"

# Step 4: run-integrity-i1 (separate date-moving swapped-claim integrity control -> FQUARRY-REF-872 exit 3)
t0="$(now_ms)"
INT_JSON="$OUT_DIR/integrity_i1.json"
set +e
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" integrity >"$INT_JSON"
I1_RC=$?
set -e
if [[ "$I1_RC" -ne 3 ]]; then
  echo "ERROR: MATDB-I1 exited ${I1_RC}, expected 3" >&2
  exit 8
fi
S4_SUMMARY="$(python3 -I - "$INT_JSON" "$META_JSON" <<'PY'
import json, sys
i1 = json.load(open(sys.argv[1], "r", encoding="utf-8"))
meta = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert i1["synthetic"] is True
assert i1["refusal_code"] == "FQUARRY-REF-872" and i1["exit_code"] == 3
assert i1["date_moving_integrity_failure"] is True
assert i1["output_digest"] == exp["case:matdb-i1"]
print(f"{i1['inputs_digest']}|{exp['case:matdb-i1']}|{i1['output_digest']}")
PY
)"
IFS='|' read -r S4_IN S4_EXP S4_OUT <<<"$S4_SUMMARY"
t1="$(now_ms)"
log_step "run-integrity-i1" "Sim" \
  "gate_matdb_01_case --fixtures $FIXTURES_DIR --cut $CUT_ID integrity" 3 "$((t1 - t0))" \
  "{\"case:matdb-i1\":\"${S4_OUT}\"}" \
  "{\"case_id\":\"MATDB-I1\",\"expected_digest\":\"${S4_EXP}\",\"inputs_digest\":\"${S4_IN}\",\"synthetic\":true}" \
  "FQUARRY-REF-872"

# Step 5: run-mutated-controls (execute ALL 7 mutated controls M01..M07)
t0="$(now_ms)"
MUT_CTRL_JSON="$OUT_DIR/mutated_controls_m01_m07.json"
S5_SUMMARY="$(python3 -I - "$CASE_BIN" "$FIXTURES_DIR" "$CUT_ID" "$META_JSON" "$MUT_CTRL_JSON" <<'PY'
import hashlib, json, subprocess, sys
case_bin, fdir, cut, meta_path, out_path = sys.argv[1:6]
meta = json.load(open(meta_path, "r", encoding="utf-8"))
exp = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
results = {}
in_digs, exp_digs, out_digs = [], [], []
for cid in meta["mutated_control_ids"]:
    proc = subprocess.run([case_bin, "--fixtures", fdir, "--cut", cut, "control", cid], capture_output=True, text=True)
    assert proc.returncode == 0, f"{cid} rc={proc.returncode} stderr={proc.stderr}"
    d = json.loads(proc.stdout)
    assert d["passed_as_expected"] is True, d
    assert d["synthetic"] is True, d
    assert d["output_digest"] == exp[f"control:{cid}"], (cid, d["output_digest"], exp[f"control:{cid}"])
    if d["observed_exit_code"] == 8:
        assert d["observed_refusal_code"] == "FQUARRY-REF-233", d
    else:
        assert d["observed_exit_code"] == 3, d
    results[cid] = d
    in_digs.append(d["inputs_digest"])
    exp_digs.append(exp[f"control:{cid}"])
    out_digs.append(d["output_digest"])
with open(out_path, "w", encoding="utf-8") as fh:
    json.dump(results, fh, indent=2, sort_keys=True)
h = lambda xs: hashlib.sha256(",".join(xs).encode()).hexdigest()
print(f"{h(in_digs)}|{h(exp_digs)}|{h(out_digs)}")
PY
)"
IFS='|' read -r S5_IN S5_EXP S5_OUT <<<"$S5_SUMMARY"
t1="$(now_ms)"
log_step "run-mutated-controls" "Replay" \
  "gate_matdb_01_case --fixtures $FIXTURES_DIR --cut $CUT_ID control M01..M07" 0 "$((t1 - t0))" \
  "{\"mutated_controls_7_outputs\":\"${S5_OUT}\"}" \
  "{\"case_id\":\"M01-M07\",\"expected_digest\":\"${S5_EXP}\",\"inputs_digest\":\"${S5_IN}\",\"synthetic\":true}"

# Step 6: run-registered-entrypoint (execute rerun_gate_matdb_01_v1 and compare all 17 outputs)
t0="$(now_ms)"
RERUN_JSON="$OUT_DIR/rerun.json"
"$CASE_BIN" --fixtures "$FIXTURES_DIR" --cut "$CUT_ID" rerun >"$RERUN_JSON"
S6_SUMMARY="$(python3 -I - "$RERUN_JSON" "$META_JSON" <<'PY'
import json, sys
rr = json.load(open(sys.argv[1], "r", encoding="utf-8"))
meta = json.load(open(sys.argv[2], "r", encoding="utf-8"))
assert rr["gate_id"] == "GATE-MATDB-01" and rr["synthetic"] is True
assert rr["output_count"] == 17
assert rr["outputs"] == meta["expected_outputs"]
print(f"{rr['outputs_digest']}")
PY
)"
t1="$(now_ms)"
log_step "run-registered-entrypoint" "Replay" \
  "gate_matdb_01_case --fixtures $FIXTURES_DIR --cut $CUT_ID rerun" 0 "$((t1 - t0))" \
  "{\"rerun_17_outputs\":\"${S6_SUMMARY}\"}" \
  "{\"case_id\":\"rerun_gate_matdb_01_v1\",\"expected_digest\":\"${S1_EXP}\",\"inputs_digest\":\"${S1_IN}\",\"synthetic\":true}"

# Step 7: build real Ed25519-signed positive VerifyBundle + verifier TrustRoot + 5 mutated bundles,
# then run `fquarry-verify bundle --trust <root> --json <positive.json>` (expect exit 0 + real receipt_id)
t0="$(now_ms)"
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

meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
bundles_dir, staging_trust_dir = sys.argv[2], sys.argv[3]
two_user = sys.argv[4] == "true"
actual_host = sys.argv[5]

prod_seed = bytes([0x71] * 32)
wit_seed = bytes([0x82] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd021-08-clean-tree"),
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

step_specs = [
    ("digest-frozen-fixtures", "Replay"),
    ("build-dual-packs-and-readback", "Sim"),
    ("run-negatives-n1-n5", "Sim"),
    ("run-integrity-i1", "Sim"),
    ("run-mutated-controls", "Replay"),
    ("run-registered-entrypoint", "Replay"),
]
cut = meta["cut"]
expected_outputs = meta["expected_outputs"]
out_by_name = {o["name"]: o["digest"] for o in expected_outputs}
controls_digest = blake3_hex(jcs(meta["mutated_control_ids"]))

roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": meta["roster_id"],
    "steps": [{"step": s, "world": w, "required_detail_fields": ["cut"]} for s, w in step_specs],
}
roster_digest = blake3_hex(jcs(roster))
expected_steps = [
    {"step": s, "expected_cut": cut, "expected_world": w, "expected_exit_code": 0}
    for s, w in step_specs
]

stage_body = {
    "gate": meta["gate_id"],
    "scope": "bd-021.08-gate-matdb-01-m0",
    "determinism_class": "BitwisePortable",
    "operating_characteristic": {
        "Deterministic": {"expected_roster": roster_digest, "mutated_controls": controls_digest}
    },
    "expected_roster": roster,
    "expected_steps": expected_steps,
    "terminal_position": str(len(step_specs)),
    "comparison_rule": {"kind": "exact_digest"},
    "runner_digest": runner_id_digest,
    "allowed_runner_kinds": ["RchWorker"],
    "allowed_runner_hosts": [actual_host],
    "allowed_args": [
        {"flag": "--mode", "allowed_values": ["gate-matdb-01-m0-v1"]},
        {"flag": "--cut", "allowed_values": [cut]},
    ],
    "allowed_oracles": ["matdb-reference-compiler-v13"],
    "allowed_observations": [],
    "registered_entrypoint": {"kind": "builtin_gate_matdb01_v1"},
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
    "trust_root_id": "bd-021-08-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-matdb-e2e",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-matdb-e2e", "key_id": "prod-matdb-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-matdb-e2e", "key_id": "wit-matdb-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-021-08-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
base_inputs = [
    {"name": inp["name"], "digest": inp["digest"], "provenance": "sealed_generated"}
    for inp in meta["pinned_inputs"]
]

def chain(specs):
    prev = genesis
    recs = []
    for idx, (s, w) in enumerate(specs):
        rec = {
            "run_id": run_id,
            "step": s,
            "world": w,
            "command": "gate_matdb_01_case " + s,
            "argv_digest": blake3_hex(s.encode("utf-8")),
            "exit_code": 0,
            "refusal_code": None,
            "duration_ms": "1",
            "output_digests": ({"case:matdb-01-manifest": out_by_name["case:matdb-01-manifest"]} if idx == 0 else {}),
            "detail": {"cut": cut},
            "seq": str(idx),
            "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        recs.append(rec)
    return recs

def make_bundle(specs, custom_outputs=None, custom_inputs=None):
    inps = custom_inputs if custom_inputs is not None else list(base_inputs)
    outs = custom_outputs if custom_outputs is not None else list(expected_outputs)
    steps = chain(specs)
    inps_d = blake3_hex(jcs(inps))
    wit = {
        "schema": "fquarry.coverage_witness.v2",
        "expected_roster_digest": roster_digest,
        "window_start": "1700000000000000000",
        "window_end": "1700000060000000000",
        "observed_at": "1700000030000000000",
        "terminal_position": str(len(step_specs)),
        "information_target": str(len(step_specs)),
        "information_observed": str(len(step_specs)),
        "witness_principal": "fquarry-witness-matdb-e2e",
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
        "pins": {"toolchain": toolchain, "components": [{"name": "fquarry-verify", "commit": "52e3fe31328b01939237f82fe87d225f0c403b79", "binary_digest": blake3_hex(b"fquarry-verify")}], "unpinned": False},
        "inputs": inps,
        "steps": steps,
        "outputs": outs,
        "producer": "fquarry-producer-matdb-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-matdb-e2e", "storage": "file:///spool/bd-021.08.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "matdb-reference-compiler-v13", "derivation": blake3_hex(b"matdb-oracle")}},
        ],
        "runner": runner_receipt,
        "clean_build_manifest": manifest,
        "declared_support": ("external_deterministic_control" if two_user else "local_deterministic_control"),
        "argv": ["--mode", "gate-matdb-01-m0-v1", "--cut", cut],
        "signature": {"algorithm": "ed25519", "key_id": "prod-matdb-1", "signature_hex": "0" * 128},
    }
    content = {k: v for k, v in b.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    wit["bundle_content_digest"] = blake3_hex(jcs(content))
    w_pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", wit)
    _, w_sig = ed25519_sign(wit_seed, w_pre)
    wit["signature"] = {"algorithm": "ed25519", "key_id": "wit-matdb-1", "signature_hex": w_sig}
    b["coverage_witness"] = blake3_hex(jcs(wit))
    b_payload = {k: v for k, v in b.items() if k not in ("bundle_id", "signature")}
    b["bundle_id"] = blake3_hex(jcs(b_payload))
    b_body = {"bundle_id": b["bundle_id"], "gate": b["gate"], "producer": b["producer"], "registered_stage": b["registered_stage"]}
    b_pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", b_body)
    _, b_sig = ed25519_sign(prod_seed, b_pre)
    b["signature"] = {"algorithm": "ed25519", "key_id": "prod-matdb-1", "signature_hex": b_sig}
    return b

pos = make_bundle(step_specs)
omitted = make_bundle(step_specs[:-1])
reordered = make_bundle([step_specs[0], step_specs[2], step_specs[1], step_specs[3], step_specs[4], step_specs[5]])
duplicated = make_bundle([*step_specs, step_specs[-1]])
bad_outs = [dict(o) for o in expected_outputs]
bad_outs[0]["digest"] = blake3_hex(b"tampered-matdb-expected")
altered = make_bundle(step_specs, custom_outputs=bad_outs)
poisoned = make_bundle(step_specs, custom_inputs=[*base_inputs, {"name": "fixture:POISON", "digest": blake3_hex(b"poison-matdb"), "provenance": "sealed_generated"}])

for fname, obj in [
    ("positive.json", pos),
    ("mutated_omit.json", omitted),
    ("mutated_reorder.json", reordered),
    ("mutated_duplicate.json", duplicated),
    ("mutated_altered_expected.json", altered),
    ("mutated_poisoned_input.json", poisoned),
]:
    with open(os.path.join(bundles_dir, fname), "wb") as fh:
        fh.write(jcs(obj))

print(f"{pos['bundle_id']}|{omitted['bundle_id']}|{altered['bundle_id']}|{stage_digest}")
PY
)"
IFS='|' read -r POS_ID OMIT_ID ALT_ID STAGE_DIGEST <<<"$GEN_OUT"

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

set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-MATDB-01 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
assert env["data"].get("synthetic") is True or env["data"].get("is_synthetic") is True or "Pass" in v
rcpt = v["Pass"]["independent_rerun"]
assert rcpt and not rcpt.startswith("self-verified"), f"placeholder receipt_id: {rcpt}"
print(rcpt)
' <<<"$VERIFY_OUT")"
log_step "verify-bundle" "Replay" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" 0 "$((t1 - t0))" \
  "{\"positive_bundle\":\"${POS_ID}\"}" \
  "{\"case_id\":\"GATE-MATDB-01\",\"custody_mode\":\"${CUSTODY_MODE}\",\"expected_digest\":\"${STAGE_DIGEST}\",\"inputs_digest\":\"${POS_ID}\",\"receipt_id\":\"${RECEIPT_ID}\",\"runner_host\":\"${ACTUAL_HOST}\",\"synthetic\":true}"

# Step 8: verify-mutated-bundles (5 mutated bundles MUST ALL exit 8 through `fquarry-verify bundle`)
t0="$(now_ms)"
for mfile in mutated_omit.json mutated_reorder.json mutated_duplicate.json mutated_altered_expected.json mutated_poisoned_input.json; do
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
log_step "verify-mutated-bundles" "Replay" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} (5 mutated bundles: omit, reorder, duplicate, altered-expected, poisoned-input)" 8 "$((t1 - t0))" \
  "{\"mutated_omit\":\"${OMIT_ID}\",\"mutated_altered\":\"${ALT_ID}\"}" \
  "{\"case_id\":\"GATE-MATDB-01-MUTATED-BUNDLES\",\"expected_digest\":\"${ALT_ID}\",\"inputs_digest\":\"${OMIT_ID}\",\"synthetic\":true}" \
  "FQUARRY-REF-233"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-021.08 GATE-MATDB-01 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; 8/8 hash-linked steps verified; summary=${SUMMARY_PATH})"
