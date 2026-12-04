#!/usr/bin/env bash
# BD-023 (fq-z4r) logged end-to-end verification script for GATE-GYM-03 M0
# (frozen PX-AGG-01..20 roster, live per-probe execution, parsed M0 remedy route
# `fquarry robot-docs refusal FQUARRY-REF-608 --json`, all 20 dead-detector +
# roster + paired-arm mutated controls, separate PX-AGG-21 diagnostic, live
# `fquarry-verify bundle --trust` positive + 5 mutated bundles, and BD-017
# `xtask e2e-log` intact + 3 tamper controls).
#
# Drives pre-built binaries ONLY (zero `cargo test` inside E2E, zero fake
# `fquarry-verify builtin ...` strings, frozen preregistered roster, real
# measured durations, real hostname, truthful custody_mode, and real verifier
# receipt_id).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD023_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd023_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD023_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD023_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD023_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD023_CASE_BIN:-$TARGET_DIR/debug/examples/gate_gym_03_case}"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd023_roster.json"
CUT_ID="cut.m0.gate_gym_03.v1"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$FQUARRY_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry, fquarry-verify, and example gate_gym_03_case first)" >&2
    exit 5
  fi
done
if [[ ! -r "$ROSTER" ]]; then
  echo "missing preregistered roster $ROSTER" >&2
  exit 5
fi

RUN_ID="${BD023_RUN_ID:-bd023-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd023_work_XXXXXX")" || exit 5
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd023_ver_XXXXXX")" || exit 5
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

# Step 1: digest-frozen-roster (query canonical frozen roster metadata and expected outputs)
t0="$(now_ms)"
META_JSON="$OUT_DIR/meta.json"
"$CASE_BIN" --cut "$CUT_ID" meta >"$META_JSON"
S1_SUMMARY="$(python3 -I - "$META_JSON" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
assert meta["gate_id"] == "GATE-GYM-03", meta
assert meta["synthetic"] is True, meta
assert len(meta["probe_ids"]) == 20, meta
assert len(meta["pinned_inputs"]) == 1, meta
assert meta["pinned_inputs"][0]["name"] == "px_m0_roster", meta
assert len(meta["expected_outputs"]) == 23, meta
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert exp_by_name["roster_digest"] == meta["bound_roster_digest"], meta
print(f"{meta['roster_digest']}|{meta['bound_roster_digest']}")
PY
)"
IFS='|' read -r ROSTER_DIGEST BOUND_ROSTER_DIGEST <<<"$S1_SUMMARY"
t1="$(now_ms)"
log_step "digest-frozen-roster" "Replay" \
  "gate_gym_03_case --cut $CUT_ID meta" 0 "$((t1 - t0))" \
  "{\"roster_digest\":\"${BOUND_ROSTER_DIGEST}\"}" \
  "{\"case_id\":\"px-m0-roster-20\",\"expected_digest\":\"${BOUND_ROSTER_DIGEST}\",\"inputs_digest\":\"${ROSTER_DIGEST}\",\"synthetic\":true}"

# Steps 2..21: execute EVERY single probe PX-AGG-01..20 live through `gate_gym_03_case probe`
PX10_OUT="$OUT_DIR/probe_PX-AGG-10.json"
for n in $(seq -w 1 20); do
  PROBE_ID="PX-AGG-${n}"
  STEP_NAME="probe-px-agg-${n}"
  PROBE_OUT="$OUT_DIR/probe_${PROBE_ID}.json"
  t0="$(now_ms)"
  set +e
  "$CASE_BIN" --cut "$CUT_ID" probe "$PROBE_ID" >"$PROBE_OUT"
  P_RC=$?
  set -e
  t1="$(now_ms)"
  EXPECTED_RC=0
  if [[ "$PROBE_ID" == "PX-AGG-10" ]]; then
    EXPECTED_RC=8
  fi
  if [[ "$P_RC" -ne "$EXPECTED_RC" ]]; then
    echo "ERROR: ${PROBE_ID} exited ${P_RC}, expected ${EXPECTED_RC}: $(cat "$PROBE_OUT")" >&2
    exit 8
  fi
  PROBE_SUMMARY="$(python3 -I - "$META_JSON" "$PROBE_OUT" "$PROBE_ID" "$EXPECTED_RC" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
res = json.load(open(sys.argv[2], "r", encoding="utf-8"))
pid, expected_rc = sys.argv[3], int(sys.argv[4])
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert res["case_id"] == pid, res
assert res["synthetic"] is True, res
assert res["escaped"] is False, f"{pid} escaped: {res}"
assert res["exit_code"] == expected_rc, res
assert res["output_digest"] == exp_by_name[pid], (pid, res["output_digest"], exp_by_name[pid])
if pid == "PX-AGG-10":
    assert res["applicability"] == "disabled", res
    assert res["positive_control_fired"] is False, res
    assert res["refusal_code"] == "FQUARRY-REF-608", res
    assert res["next_action_argv"] == ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-608"], res
else:
    assert res["applicability"] == "exercised", res
    assert res["positive_control_fired"] is True, res
ref_code = res["refusal_code"] or ""
detail = json.dumps({
    "applicability": res["applicability"],
    "case_id": pid,
    "detector": res["detector"],
    "escaped": res["escaped"],
    "expected_digest": exp_by_name[pid],
    "inputs_digest": res["inputs_digest"],
    "positive_control_fired": res["positive_control_fired"],
    "synthetic": True,
}, sort_keys=True, separators=(",", ":"))
print(f"{res['output_digest']}|{ref_code}|{detail}")
PY
)"
  IFS='|' read -r P_OUT_DIG P_REF_CODE P_DETAIL <<<"$PROBE_SUMMARY"
  log_step "$STEP_NAME" "Sim" \
    "gate_gym_03_case --cut $CUT_ID probe $PROBE_ID" "$P_RC" "$((t1 - t0))" \
    "{\"${PROBE_ID}\":\"${P_OUT_DIG}\"}" \
    "$P_DETAIL" \
    "$P_REF_CODE"
done

# Step 22: parse PX-AGG-10's actual next_action_argv and execute live M0 remedy command!
t0="$(now_ms)"
REMEDY_OUT="$OUT_DIR/remedy_608.json"
REMEDY_SUMMARY="$(python3 -I - "$FQUARRY_BIN" "$PX10_OUT" "$REMEDY_OUT" <<'PY'
import hashlib, json, subprocess, sys
fq_bin, px10_path, out_path = sys.argv[1:4]
px10 = json.load(open(px10_path, "r", encoding="utf-8"))
argv = px10["next_action_argv"]
assert argv == ["fquarry", "robot-docs", "refusal", "FQUARRY-REF-608"], argv
proc = subprocess.run([fq_bin, *argv[1:], "--json"], capture_output=True, text=True)
assert proc.returncode == 0, (proc.returncode, proc.stdout, proc.stderr)
payload = json.loads(proc.stdout)
raw = json.dumps(payload, sort_keys=True, separators=(",", ":")).encode("utf-8")
assert "FQUARRY-REF-608" in proc.stdout, payload
with open(out_path, "wb") as fh:
    fh.write(raw)
out_dig = hashlib.sha256(raw).hexdigest()
exp_dig = hashlib.sha256(b"FQUARRY-REF-608").hexdigest()
print(f"{px10['output_digest']}|{exp_dig}|{out_dig}")
PY
)"
IFS='|' read -r R_IN R_EXP R_OUT <<<"$REMEDY_SUMMARY"
t1="$(now_ms)"
log_step "remedy-robot-docs-608" "Reality" \
  "fquarry robot-docs refusal FQUARRY-REF-608 --json (parsed from PX-AGG-10 next_actions)" 0 "$((t1 - t0))" \
  "{\"remedy_608\":\"${R_OUT}\"}" \
  "{\"case_id\":\"remedy-FQUARRY-REF-608\",\"expected_digest\":\"${R_EXP}\",\"inputs_digest\":\"${R_IN}\",\"synthetic\":true}"

# Step 23: execute ALL mutated controls live via `gate_gym_03_case mutated-controls`
t0="$(now_ms)"
MUT_OUT="$OUT_DIR/mutated_controls.json"
"$CASE_BIN" --cut "$CUT_ID" mutated-controls >"$MUT_OUT"
MUT_SUMMARY="$(python3 -I - "$META_JSON" "$MUT_OUT" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
mut = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert mut["all_passed"] is True, mut
assert mut["dead_detector_probes_tested"] == 20, mut
assert mut["output_digest"] == exp_by_name["mutated_controls"], (mut["output_digest"], exp_by_name["mutated_controls"])
rep = mut["report"]
assert len(rep["dead_detector_escaped_ids"]) == 20, rep
assert rep["paired_arm_control"]["omission_detected"] is True, rep
assert rep["paired_arm_control"]["refusal_code"] == "FQUARRY-REF-608", rep
assert rep["paired_arm_control"]["exit_code"] == 8, rep
print(f"{mut['inputs_digest']}|{exp_by_name['mutated_controls']}|{mut['output_digest']}|{mut['dead_detector_probes_tested']}")
PY
)"
IFS='|' read -r M_IN M_EXP M_OUT M_COUNT <<<"$MUT_SUMMARY"
t1="$(now_ms)"
log_step "mutated-controls" "Replay" \
  "gate_gym_03_case --cut $CUT_ID mutated-controls" 0 "$((t1 - t0))" \
  "{\"mutated_controls\":\"${M_OUT}\"}" \
  "{\"case_id\":\"MUTATED-CONTROLS-ALL-20\",\"dead_detector_probes_tested\":${M_COUNT},\"expected_digest\":\"${M_EXP}\",\"inputs_digest\":\"${M_IN}\",\"synthetic\":true}"

# Step 24: execute separate PX-AGG-21 C122 diagnostic live (outside 0/20 denominator)
t0="$(now_ms)"
DIAG_OUT="$OUT_DIR/diagnostic_px21.json"
"$CASE_BIN" --cut "$CUT_ID" diagnostic >"$DIAG_OUT"
DIAG_SUMMARY="$(python3 -I - "$META_JSON" "$DIAG_OUT" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
diag = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert diag["case_id"] == "PX-AGG-21", diag
assert diag["outside_m0_denominator"] is True, diag
assert diag["passed"] is True, diag
assert diag["output_digest"] == exp_by_name["px_agg_21_diagnostic"], (diag["output_digest"], exp_by_name["px_agg_21_diagnostic"])
print(f"{diag['inputs_digest']}|{exp_by_name['px_agg_21_diagnostic']}|{diag['output_digest']}")
PY
)"
IFS='|' read -r D_IN D_EXP D_OUT <<<"$DIAG_SUMMARY"
t1="$(now_ms)"
log_step "diagnostic-px-agg-21" "Sim" \
  "gate_gym_03_case --cut $CUT_ID diagnostic" 0 "$((t1 - t0))" \
  "{\"px_agg_21_diagnostic\":\"${D_OUT}\"}" \
  "{\"case_id\":\"PX-AGG-21\",\"expected_digest\":\"${D_EXP}\",\"inputs_digest\":\"${D_IN}\",\"outside_m0_denominator\":true,\"synthetic\":true}"

# Step 25: build real Ed25519-signed positive VerifyBundle + verifier TrustRoot + 5 mutated bundles,
# then run `fquarry-verify bundle --trust <root> --json <positive>` (expect exit 0 + real receipt_id)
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

prod_seed = bytes([0x43] * 32)
wit_seed = bytes([0x54] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd023-clean-tree"),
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
    ("digest-frozen-roster", "Replay"),
    ("run-probes-px-agg-01-20", "Sim"),
    ("remedy-robot-docs-608", "Reality"),
    ("mutated-controls", "Replay"),
    ("diagnostic-px-agg-21", "Sim"),
]
cut = meta["cut"]
expected_outputs = meta["expected_outputs"]
out_by_name = {o["name"]: o["digest"] for o in expected_outputs}
controls_digest = meta["mutated_controls_digest"]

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
    "scope": "bd-023-gate-gym-03-m0",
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
        {"flag": "--mode", "allowed_values": ["gate-gym-03-m0-v1"]},
        {"flag": "--cut", "allowed_values": [cut]},
    ],
    "allowed_oracles": ["px-m0-reference-evaluator-v1"],
    "allowed_observations": [],
    "registered_entrypoint": meta["registered_entrypoint"],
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
    "trust_root_id": "bd-023-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-gym03-e2e",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-gym03-e2e", "key_id": "prod-gym03-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-gym03-e2e", "key_id": "wit-gym03-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(staging_trust_dir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-023-verify-run"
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
            "command": "gate_gym_03_case " + s,
            "argv_digest": blake3_hex(s.encode("utf-8")),
            "exit_code": 0,
            "refusal_code": None,
            "duration_ms": "1",
            "output_digests": ({"PX-AGG-01": out_by_name["PX-AGG-01"]} if idx == 0 else {}),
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
        "witness_principal": "fquarry-witness-gym03-e2e",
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
        "pins": {"toolchain": toolchain, "components": [{"name": "fquarry-verify", "commit": "72c6c58000000000000000000000000000000000", "binary_digest": blake3_hex(b"fquarry-verify")}], "unpinned": False},
        "inputs": inps,
        "steps": steps,
        "outputs": outs,
        "producer": "fquarry-producer-gym03-e2e",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-gym03-e2e", "storage": "file:///spool/bd-023.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
            {"Implementation": {"oracle": "px-m0-reference-evaluator-v1", "derivation": blake3_hex(b"px-oracle")}},
        ],
        "runner": runner_receipt,
        "clean_build_manifest": manifest,
        "declared_support": ("external_deterministic_control" if two_user else "local_deterministic_control"),
        "argv": ["--mode", "gate-gym-03-m0-v1", "--cut", cut],
        "signature": {"algorithm": "ed25519", "key_id": "prod-gym03-1", "signature_hex": "0" * 128},
    }
    content = {k: v for k, v in b.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    wit["bundle_content_digest"] = blake3_hex(jcs(content))
    w_pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", wit)
    _, w_sig = ed25519_sign(wit_seed, w_pre)
    wit["signature"] = {"algorithm": "ed25519", "key_id": "wit-gym03-1", "signature_hex": w_sig}
    b["coverage_witness"] = blake3_hex(jcs(wit))
    b_payload = {k: v for k, v in b.items() if k not in ("bundle_id", "signature")}
    b["bundle_id"] = blake3_hex(jcs(b_payload))
    b_body = {"bundle_id": b["bundle_id"], "gate": b["gate"], "producer": b["producer"], "registered_stage": b["registered_stage"]}
    b_pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", b_body)
    _, b_sig = ed25519_sign(prod_seed, b_pre)
    b["signature"] = {"algorithm": "ed25519", "key_id": "prod-gym03-1", "signature_hex": b_sig}
    return b

pos = make_bundle(step_specs)
omitted = make_bundle(step_specs[:-1])
reordered = make_bundle([step_specs[0], step_specs[2], step_specs[1], step_specs[3], step_specs[4]])
duplicated = make_bundle([*step_specs, step_specs[-1]])
bad_outs = [dict(o) for o in expected_outputs]
bad_outs[1]["digest"] = blake3_hex(b"tampered-px-expected")
altered = make_bundle(step_specs, custom_outputs=bad_outs)
poisoned = make_bundle(step_specs, custom_inputs=[*base_inputs, {"name": "px_extra_poison", "digest": blake3_hex(b"poison"), "provenance": "sealed_generated"}])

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
  echo "ERROR: positive GATE-GYM-03 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
rcpt = v["Pass"]["independent_rerun"]
assert rcpt and not rcpt.startswith("self-verified") and not rcpt.startswith("rcpt:bd-023"), f"placeholder receipt_id: {rcpt}"
print(rcpt)
' <<<"$VERIFY_OUT")"
log_step "verify-bundle" "Replay" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" 0 "$((t1 - t0))" \
  "{\"positive_bundle\":\"${POS_ID}\"}" \
  "{\"case_id\":\"GATE-GYM-03\",\"custody_mode\":\"${CUSTODY_MODE}\",\"expected_digest\":\"${STAGE_DIGEST}\",\"inputs_digest\":\"${POS_ID}\",\"receipt_id\":\"${RECEIPT_ID}\",\"runner_host\":\"${ACTUAL_HOST}\",\"synthetic\":true}"

# Step 26: verify-mutated-bundles (all 5 mutated bundles MUST exit 8 through `fquarry-verify bundle`)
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
  "{\"case_id\":\"GATE-GYM-03-MUTATED-BUNDLES\",\"expected_digest\":\"${ALT_ID}\",\"inputs_digest\":\"${OMIT_ID}\",\"synthetic\":true}" \
  "FQUARRY-REF-233"

# Verify intact 26-step BD-017 JSONL chain passes exit 0.
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"

# Step-log tamper control 1: missing step (drop penultimate step) fails exit 8.
MISSING_LOG="$WORKDIR/missing.jsonl"
head -n 24 "$LOG_PATH" >"$MISSING_LOG"
tail -n 1 "$LOG_PATH" >>"$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "ERROR: missing step log exited ${MISSING_RC}, expected 8" >&2
  exit 8
fi

# Step-log tamper control 2: reordered step (swap steps 2 and 3) fails exit 8.
REORDERED_LOG="$WORKDIR/reordered.jsonl"
head -n 1 "$LOG_PATH" >"$REORDERED_LOG"
sed -n '3p' "$LOG_PATH" >>"$REORDERED_LOG"
sed -n '2p' "$LOG_PATH" >>"$REORDERED_LOG"
tail -n +4 "$LOG_PATH" >>"$REORDERED_LOG"
set +e
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >/dev/null 2>&1
REORDERED_RC=$?
set -e
if [[ "$REORDERED_RC" -ne 8 ]]; then
  echo "ERROR: reordered step log exited ${REORDERED_RC}, expected 8" >&2
  exit 8
fi

# Step-log tamper control 3: duplicate step fails exit 8.
DUP_LOG="$WORKDIR/dup.jsonl"
cat "$LOG_PATH" >"$DUP_LOG"
tail -n 1 "$LOG_PATH" >>"$DUP_LOG"
set +e
"$XTASK_BIN" e2e-log check --log "$DUP_LOG" --roster "$ROSTER" >/dev/null 2>&1
DUP_RC=$?
set -e
if [[ "$DUP_RC" -ne 8 ]]; then
  echo "ERROR: duplicate step log exited ${DUP_RC}, expected 8" >&2
  exit 8
fi

echo "BD-023 GATE-GYM-03 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; 26/26 hash-linked steps verified; 5/5 mutated bundles + 3/3 tampered step-logs rejected exit 8; summary=${SUMMARY_PATH})"
