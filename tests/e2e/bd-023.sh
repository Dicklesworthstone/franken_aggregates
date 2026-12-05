#!/usr/bin/env bash
# BD-023 (fq-z4r) logged end-to-end verification script for GATE-GYM-03 M0
# (frozen PX-AGG-01..20 roster, live per-probe execution, the M0 remedy route parsed from
# PX-AGG-10's next action and executed (`fquarry robot-docs refusal FQUARRY-REF-608 --json`),
# all 20 dead-detector + roster + paired-arm mutated controls, separate PX-AGG-21 diagnostic,
# live `fquarry-verify bundle --trust` on the signed positive bundle + 5 mutated bundles).
#
# Every one of the 30 roster steps (`bd023_roster.json`) is executed BY `xtask e2e-log run`,
# which records the observed exit code, duration, argv digest, stdout/stderr digests and
# program/--input digests; values from a command's output are copied from its recorded
# stdout. The log is checked with `--run-id --expect-tail --require-observed`, and missing,
# reordered, duplicated and foreign-run-id step logs must fail the check.
#
# NOT fixed here: the positive and mutated bundles are still assembled by the Python block
# below, whose build provenance (toolchain/source-tree/lock/feature digests, the fquarry-verify
# commit and binary digest, the oracle derivation) is label hashes and a stale commit, not
# measured values. The verifier checks signatures, roster and recomputed outputs, not those.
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

# Every step record is written by `xtask e2e-log run`: it executes the argv itself (no shell,
# stdin closed) and records the observed exit code, duration, argv digest, stdout/stderr digests
# and the program/--input digests. Detail values that come from a command's output are copied
# from its recorded stdout (`--detail-from-stdout`), never re-typed here. A step that fails, or
# whose exit code differs from the declared expectation, stops the script.
LAST_RECORD=""
run_step() {
  local step="$1" world="$2" expect="$3"
  shift 3
  local status="$OUT_DIR/log_${step}.json"
  if ! "$XTASK_BIN" e2e-log run --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world "$world" --expect-exit "$expect" \
    --stdout-file "$OUT_DIR/${step}.out" --stderr-file "$OUT_DIR/${step}.err" "$@" >"$status"; then
    echo "ERROR: step ${step} failed or missed its expectation (expected exit ${expect}):" >&2
    cat "$status" "$OUT_DIR/${step}.err" >&2 2>/dev/null || true
    exit 8
  fi
  LAST_RECORD="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["record_digest"])' "$status")"
}

# The observation `run` wrote for the most recent step (program and --input digests).
last_observation() {
  python3 -I -c 'import json,sys; print(json.dumps(json.loads(open(sys.argv[1], encoding="utf-8").read().splitlines()[-1])["detail"]["observation"]))' "$LOG_PATH"
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

expected_one() {
  python3 -I -c 'import json,sys; print({o["name"]: o["digest"] for o in json.load(open(sys.argv[1]))["expected_outputs"]}[sys.argv[2]])' "$META_JSON" "$1"
}

# Step 1: digest-frozen-roster (canonical frozen roster metadata and expected outputs)
META_JSON="$OUT_DIR/digest-frozen-roster.out"
run_step "digest-frozen-roster" "Replay" 0 \
  --detail-json '{"case_id":"px-m0-roster-20"}' \
  --detail-from-stdout inputs_digest=/roster_digest \
  --detail-from-stdout expected_digest=/bound_roster_digest \
  --detail-from-stdout synthetic \
  -- "$CASE_BIN" --cut "$CUT_ID" meta
python3 -I - "$META_JSON" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
assert meta["gate_id"] == "GATE-GYM-03", meta
assert meta["synthetic"] is True, meta
assert meta["probe_ids"] == [f"PX-AGG-{n:02d}" for n in range(1, 21)], meta["probe_ids"]
assert len(meta["pinned_inputs"]) == 1, meta
assert meta["pinned_inputs"][0]["name"] == "px_m0_roster", meta
assert len(meta["expected_outputs"]) == 23, meta
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert exp_by_name["roster_digest"] == meta["bound_roster_digest"], meta
PY

# Steps 2-21: every probe PX-AGG-01..20 is its own executed step. The harness exits with the
# probe's exit code: 0, except PX-AGG-10 (disabled detector) which must exit 8 with
# FQUARRY-REF-608 present in its recorded output.
for n in $(seq -w 1 20); do
  PROBE_ID="PX-AGG-${n}"
  STEP_NAME="probe-px-agg-${n}"
  EXPECT=(0)
  if [[ "$PROBE_ID" == "PX-AGG-10" ]]; then
    EXPECT=(8 --expect-refusal FQUARRY-REF-608)
  fi
  run_step "$STEP_NAME" "Sim" "${EXPECT[@]}" \
    --input meta="$META_JSON" \
    --detail-json "{\"case_id\":\"${PROBE_ID}\",\"expected_digest\":\"$(expected_one "$PROBE_ID")\"}" \
    --detail-from-stdout applicability \
    --detail-from-stdout detector \
    --detail-from-stdout escaped \
    --detail-from-stdout inputs_digest \
    --detail-from-stdout output_digest \
    --detail-from-stdout positive_control_fired \
    --detail-from-stdout synthetic \
    -- "$CASE_BIN" --cut "$CUT_ID" probe "$PROBE_ID"
  python3 -I - "$META_JSON" "$OUT_DIR/${STEP_NAME}.out" "$PROBE_ID" "${EXPECT[0]}" <<'PY'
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
PY
done

# Step 22: remedy-robot-docs-608 (execute the remedy route parsed from PX-AGG-10's recorded
# next_action_argv: its argv[0] `fquarry` is the built fquarry binary, plus `--json`)
PX10_OUT="$OUT_DIR/probe-px-agg-10.out"
REMEDY_ARGS=()
while IFS= read -r arg; do REMEDY_ARGS+=("$arg"); done < <(python3 -I -c '
import json, sys
argv = json.load(open(sys.argv[1], "r", encoding="utf-8"))["next_action_argv"]
assert argv[0] == "fquarry" and all("\n" not in a for a in argv), argv
print("\n".join(argv[1:]))
' "$PX10_OUT")
IFS='|' read -r PX10_DIGEST PX10_ARGV_JSON <<<"$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
print(d["output_digest"] + "|" + json.dumps(d["next_action_argv"], separators=(",", ":")))
' "$PX10_OUT")"
run_step "remedy-robot-docs-608" "Reality" 0 \
  --input px_agg_10_output="$PX10_OUT" \
  --detail-json "{\"case_id\":\"remedy-FQUARRY-REF-608\",\"inputs_digest\":\"${PX10_DIGEST}\",\"next_action_argv\":${PX10_ARGV_JSON},\"synthetic\":true}" \
  -- "$FQUARRY_BIN" "${REMEDY_ARGS[@]}" --json
python3 -I -c '
import json, sys
raw = open(sys.argv[1], "r", encoding="utf-8").read()
json.loads(raw)
assert "FQUARRY-REF-608" in raw, raw[:400]
' "$OUT_DIR/remedy-robot-docs-608.out"

# Step 23: mutated-controls (all 20 dead-detector probes + roster + paired-arm controls)
run_step "mutated-controls" "Replay" 0 \
  --input meta="$META_JSON" \
  --detail-json "{\"case_id\":\"MUTATED-CONTROLS-ALL-20\",\"expected_digest\":\"$(expected_one mutated_controls)\"}" \
  --detail-from-stdout dead_detector_probes_tested \
  --detail-from-stdout inputs_digest \
  --detail-from-stdout output_digest \
  --detail-from-stdout synthetic \
  -- "$CASE_BIN" --cut "$CUT_ID" mutated-controls
python3 -I - "$META_JSON" "$OUT_DIR/mutated-controls.out" <<'PY'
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
PY

# Step 24: diagnostic-px-agg-21 (separate PX-AGG-21 C122 diagnostic, outside the 0/20 denominator)
run_step "diagnostic-px-agg-21" "Sim" 0 \
  --input meta="$META_JSON" \
  --detail-json "{\"case_id\":\"PX-AGG-21\",\"expected_digest\":\"$(expected_one px_agg_21_diagnostic)\"}" \
  --detail-from-stdout inputs_digest \
  --detail-from-stdout outside_m0_denominator \
  --detail-from-stdout output_digest \
  --detail-from-stdout synthetic \
  -- "$CASE_BIN" --cut "$CUT_ID" diagnostic
python3 -I - "$META_JSON" "$OUT_DIR/diagnostic-px-agg-21.out" <<'PY'
import json, sys
meta = json.load(open(sys.argv[1], "r", encoding="utf-8"))
diag = json.load(open(sys.argv[2], "r", encoding="utf-8"))
exp_by_name = {o["name"]: o["digest"] for o in meta["expected_outputs"]}
assert diag["case_id"] == "PX-AGG-21", diag
assert diag["outside_m0_denominator"] is True, diag
assert diag["passed"] is True, diag
assert diag["output_digest"] == exp_by_name["px_agg_21_diagnostic"], (diag["output_digest"], exp_by_name["px_agg_21_diagnostic"])
PY

# Setup (not a roster step): assemble the Ed25519-signed positive VerifyBundle, the verifier
# TrustRoot and 5 mutated bundles (see the NOT-fixed note in the header).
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
IFS='|' read -r POS_ID _ _ STAGE_DIGEST <<<"$GEN_OUT"

STAGED_TRUST="${STAGING_TRUST_DIR}/trust_root.json"
TRUST_ROOT="${VERIFIER_DIR}/trust_root.json"
chmod 0644 "$STAGED_TRUST"
as_verifier install -m 0600 "$STAGED_TRUST" "$TRUST_ROOT" || exit 7

# The verifier runs with a cleared environment, as the verifier OS user in two-user mode. The
# bundles, the trust root and the verifier binary are digested as --input by every verify step.
VERIFY_ARGV=(env -i "$VERIFY_BIN")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  VERIFY_ARGV=(sudo -n -u "$VERIFIER_OS_USER" env -i "$VERIFY_BIN")
fi

# Step 25: verify-bundle (live positive `fquarry-verify bundle --trust`; the receipt id is
# read from the verifier's recorded stdout)
run_step "verify-bundle" "Replay" 0 \
  --input bundle="${BUNDLES_DIR}/positive.json" \
  --input trust_root="$STAGED_TRUST" \
  --input verify_bin="$VERIFY_BIN" \
  --detail-json "{\"case_id\":\"GATE-GYM-03\",\"custody_mode\":\"${CUSTODY_MODE}\",\"expected_digest\":\"${STAGE_DIGEST}\",\"inputs_digest\":\"${POS_ID}\",\"runner_host\":\"${ACTUAL_HOST}\",\"synthetic\":true}" \
  --detail-from-stdout receipt_id=/data/verdict/Pass/independent_rerun \
  -- "${VERIFY_ARGV[@]}" bundle --trust "$TRUST_ROOT" --json "${BUNDLES_DIR}/positive.json"
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.load(open(sys.argv[1], "r", encoding="utf-8"))
rcpt = env["data"]["verdict"]["Pass"]["independent_rerun"]
assert rcpt.startswith("rcpt:verify:") and len(rcpt) == len("rcpt:verify:") + 64, f"invalid receipt_id: {rcpt}"
print(rcpt)
' "$OUT_DIR/verify-bundle.out")"

# Steps 26-30: each mutated bundle is its own step and MUST exit 8 through
# `fquarry-verify bundle`; the refusal code is read from the verifier's recorded stdout.
for spec in omit:mutated_omit.json reorder:mutated_reorder.json duplicate:mutated_duplicate.json \
  altered-expected:mutated_altered_expected.json poisoned-input:mutated_poisoned_input.json; do
  mutation="${spec%%:*}"
  bundle_file="${BUNDLES_DIR}/${spec#*:}"
  bundle_id="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["bundle_id"])' "$bundle_file")"
  run_step "verify-mutated-${mutation}" "Replay" 8 \
    --input bundle="$bundle_file" \
    --input trust_root="$STAGED_TRUST" \
    --input verify_bin="$VERIFY_BIN" \
    --detail-json "{\"case_id\":\"GATE-GYM-03-MUTATED-${mutation}\",\"expected_digest\":\"${STAGE_DIGEST}\",\"inputs_digest\":\"${bundle_id}\",\"mutation\":\"${mutation}\",\"synthetic\":true}" \
    --detail-from-stdout verifier_refusal_code=/refusal/code \
    -- "${VERIFY_ARGV[@]}" bundle --trust "$TRUST_ROOT" --json "$bundle_file"
done

# Final BD-017 check: hash chain, roster, this run id, this run's tail, and every record observed.
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
  --expect-tail "$LAST_RECORD" --require-observed >"$SUMMARY_PATH"

# Step-log controls: a missing step, a reordered step, a duplicated step and a foreign run id
# MUST each fail `e2e-log check` with exit 8.
MISSING_LOG="$OUT_DIR/steps_missing.jsonl"
REORDERED_LOG="$OUT_DIR/steps_reordered.jsonl"
DUP_LOG="$OUT_DIR/steps_duplicate.jsonl"
python3 -I -c '
import sys
lines = open(sys.argv[1], "r", encoding="utf-8").readlines()
assert len(lines) == 30, f"expected 30 steps, got {len(lines)}"
open(sys.argv[2], "w", encoding="utf-8").writelines(lines[:-2] + lines[-1:])
swapped = list(lines)
swapped[1], swapped[2] = swapped[2], swapped[1]
open(sys.argv[3], "w", encoding="utf-8").writelines(swapped)
open(sys.argv[4], "w", encoding="utf-8").writelines(lines + lines[-1:])
' "$LOG_PATH" "$MISSING_LOG" "$REORDERED_LOG" "$DUP_LOG"

set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >"$OUT_DIR/check_missing.json" 2>&1
rc_missing=$?
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >"$OUT_DIR/check_reordered.json" 2>&1
rc_reordered=$?
"$XTASK_BIN" e2e-log check --log "$DUP_LOG" --roster "$ROSTER" >"$OUT_DIR/check_duplicate.json" 2>&1
rc_duplicate=$?
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" --run-id "${RUN_ID}-foreign" >"$OUT_DIR/check_foreign_run.json" 2>&1
rc_foreign=$?
set -e
for pair in "missing:${rc_missing}:check_missing" "reordered:${rc_reordered}:check_reordered" \
  "duplicate:${rc_duplicate}:check_duplicate" "foreign-run-id:${rc_foreign}:check_foreign_run"; do
  IFS=':' read -r what rc file <<<"$pair"
  if [[ "$rc" -ne 8 ]]; then
    echo "ERROR: expected ${what} e2e-log check exit 8, got ${rc}" >&2
    cat "$OUT_DIR/${file}.json" >&2
    exit 8
  fi
done

echo "BD-023 GATE-GYM-03 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; 30/30 steps executed and recorded by e2e-log run, incl. 20 probes, the parsed remedy route and 5 mutated bundles exit 8; missing/reordered/duplicate/foreign-run-id step-log controls exit 8; summary=${SUMMARY_PATH})"
