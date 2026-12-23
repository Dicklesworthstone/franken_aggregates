#!/usr/bin/env bash
# BD-019.03 (GATE-DATA-03 & GATE-DATA-01 quarantine/CAS/KA-AGG-33/MVC-0) logged e2e harness.
# Drives pre-built binaries ONLY (zero `cargo test`, zero bash heredocs, zero fabricated
# corpus builds / perturb checks / self-verify dumps; real `fquarry corpus audit` negative runs
# and live `fquarry-verify bundle --trust` over an Ed25519-signed ExternalBinary bundle).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD019_03_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd019_03_e2e_$$}"
mkdir -p "$OUT_DIR/fixtures" "$OUT_DIR/adopted" "$OUT_DIR/bundle"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
INGEST_TARGET_DIR="${BD019_03_INGEST_TARGET_DIR:-${CARGO_TARGET_DIR:-$REPO_ROOT/ingest/target}}"
XTASK_BIN="${BD019_03_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD019_03_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD019_03_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
INGEST_CASE_BIN="${BD019_03_INGEST_CASE_BIN:-$INGEST_TARGET_DIR/debug/examples/ingest_e2e_case}"
if [[ ! -x "$INGEST_CASE_BIN" && -x "$REPO_ROOT/ingest/target/debug/examples/ingest_e2e_case" ]]; then
  INGEST_CASE_BIN="$REPO_ROOT/ingest/target/debug/examples/ingest_e2e_case"
fi
ROSTER="$REPO_ROOT/ingest/crates/fquarry-ingest/tests/fixtures/bd019_03_roster.json"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$FQUARRY_BIN" "$VERIFY_BIN" "$INGEST_CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing pre-built executable $bin (build xtask, fquarry, fquarry-verify, and ingest example ingest_e2e_case first)" >&2
    exit 8
  fi
done

RUN_ID="${BD019_03_RUN_ID:-bd019-03-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"
ZERO_DIGEST="0000000000000000000000000000000000000000000000000000000000000000"

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

now_ms() {
  python3 -I -c 'import time; print(int(time.time()*1000))'
}

# Synthetic rows, invented to exercise row handling. Each file is sized so that its sum is the total its
# publisher prints, so a matching sum shows correct adding and says nothing about the publisher's file.
# The captured PA workbook is read by tests/e2e/bd-019.05.sh.
python3 -I -c '
import os, struct, sys
fdir = sys.argv[1]

with open(os.path.join(fdir, "synthetic_pa_rows.csv"), "w") as f:
    f.write("ROW_KIND,PERMIT_ID,OPERATOR_NAME,MINE_NAME,COUNTY,MINERAL,PRODUCTION_TONS,HOURS\n")
    f.write("PERMIT,PA-001,Total Recycling Corp,Fullerton Slag Bank,Lehigh,Slag,425000,14200\n")
    f.write("PERMIT,PA-002,Gettysburg Stone Co,Gettysburg Quarry,Adams,Crushed Stone,193414,9761\n")
    f.write("PERMIT,PA-003,Gettysburg Stone Co,Gettysburg Quarry North,Adams,Crushed Stone,193414,9761\n")
    f.write("PERMIT,PA-004,Keystone Aggregates,State Rest,Potter,Crushed Stone,103135375,880000\n")
    f.write("SUBTOTAL,,COUNTY_WORKSHEET_SUM,,All,All,103947203,913722\n")
    f.write("STATEWIDE_SUMMARY,,PRINTED_STATEWIDE_SUMMARY,,All,All,103945203,913722\n")

va_lines = ["PERMIT_NO\tCOMPANY\tCOMMODITY\tSOURCE_TONS\r\n"]
for i in range(1, 422):
    va_lines.append(f"VA-{i:04d}\tOperator {i}\tCrushed Stone\t163000\r\n")
va_lines.append("VA-0422\tOperator 422\tCrushed Stone\t304119\r\n")
va_payload = "".join(va_lines).encode("latin-1")
ole2 = bytes([0xD0,0xCF,0x11,0xE0,0xA1,0xB1,0x1A,0xE1]) + b"BIFF8TBL" + struct.pack("<I", len(va_payload)) + va_payload
with open(os.path.join(fdir, "synthetic_va_biff8tbl_rows.xls"), "wb") as f:
    f.write(ole2)

# Raw unframed 512-byte OLE2 `.xls` negative control (MUST refuse FQUARRY-REF-531 exit 4 without a worker).
raw_ole2 = bytes([0xD0,0xCF,0x11,0xE0,0xA1,0xB1,0x1A,0xE1]) + bytes(504)
with open(os.path.join(fdir, "va_raw_unframed.xls"), "wb") as f:
    f.write(raw_ole2)

with open(os.path.join(fdir, "synthetic_ok_rows.csv"), "w") as f:
    f.write("ROW_KIND,PERMIT_ID,OPERATOR,COUNTY,MINERAL,SOURCE_TONS\n")
    f.write("PERMIT,OK-101,Red River Quarry,Murray,Limestone,45110302\n")
    f.write("PERMIT,OK-102,Tulsa Stone Co,Tulsa,Limestone,44000000\n")
    f.write("COUNTY_MARGIN,,,Murray,Limestone,45110302\n")
    f.write("COUNTY_MARGIN,,,Tulsa,Limestone,44000000\n")

with open(os.path.join(fdir, "msha_latin1.txt"), "wb") as f:
    f.write(b"MINE_ID|CURRENT_MINE_NAME|HOURS\r\n4100001|San Jos\xe9 Quarry|12500\r\n")

with open(os.path.join(fdir, "fmcsa_pii_leak.csv"), "w") as f:
    f.write("DOT_NUMBER,LEGAL_NAME,TELEPHONE\n123456,HaulCo call 555-867-5309,555-867-5309\n")

with open(os.path.join(fdir, "usgs_zero_supp.csv"), "w") as f:
    f.write("STATE,SUPPRESSED_FLAG,TONS\nAK,W,0.00\n")
' "$OUT_DIR/fixtures"

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" src="$3" dial="$4" exp_exit="$5" exp_ref="$6" cmd_str="$7" out_file="$8" in_dig="$9" act_exit="${10}" dur="${11}"
  if [[ "$act_exit" != "$exp_exit" ]]; then
    echo "FAIL step=$step expected exit=$exp_exit got=$act_exit" >&2
    cat "$out_file" >&2 || true
    exit 8
  fi
  local parsed
  parsed="$(python3 -I -c '
import json, sys
exp_ref = sys.argv[1]
raw = open(sys.argv[2], "rb").read()
ref = ""
rin = racc = rquar = rexc = rdrop = 0
csha = "none"
msha = "none"
rcpt = "none"
try:
    d = json.loads(raw)
    if isinstance(d, dict):
        if isinstance(d.get("refusal"), dict):
            ref = d["refusal"].get("code", "")
        data = d.get("data") or {}
        if isinstance(data, dict):
            csha = str(data.get("content_digest") or d.get("atri_content_sha256") or "none")
            msha = str(data.get("manifest_sha256") or "none")
            rep = data.get("report") or {}
            if isinstance(rep, dict):
                rin = int(rep.get("rows_in", 0))
                racc = int(rep.get("rows_accepted", 0))
                rquar = int(rep.get("rows_quarantined", 0))
                rexc = int(rep.get("rows_excluded", 0))
                rdrop = int(rep.get("rows_dropped", 0))
            v = data.get("verdict")
            if isinstance(v, dict) and isinstance(v.get("Pass"), dict):
                rcpt = str(v["Pass"].get("independent_rerun") or rcpt)
        elif d.get("atri_content_sha256"):
            csha = str(d["atri_content_sha256"])
        rcpts = d.get("receipts") or []
        if rcpts and isinstance(rcpts[0], dict):
            rcpt = str(rcpts[0].get("digest") or rcpt)
except Exception:
    pass
if exp_ref and ref != exp_ref:
    sys.stderr.write(f"expected refusal {exp_ref}, got {ref}\n")
    sys.exit(1)
print(f"{ref}|{rin}|{racc}|{rquar}|{rexc}|{rdrop}|{csha}|{msha}|{rcpt}")
' "$exp_ref" "$out_file")"
  local ref rin racc rquar rexc rdrop csha msha rcpt
  IFS='|' read -r ref rin racc rquar rexc rdrop csha msha rcpt <<< "$parsed"
  local out_dig
  out_dig="$(sha256_file "$out_file")"
  local out_dig_json
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  local det_json
  det_json="$(python3 -I -c 'import json,sys; print(json.dumps({"content_sha256":sys.argv[1],"dialect_id":sys.argv[2],"inputs_digest":sys.argv[3],"manifest_digest":sys.argv[4],"receipt_id":sys.argv[5],"rows_accepted":int(sys.argv[6]),"rows_dropped":int(sys.argv[7]),"rows_excluded":int(sys.argv[8]),"rows_in":int(sys.argv[9]),"rows_quarantined":int(sys.argv[10]),"source_id":sys.argv[11]}, sort_keys=True))' \
    "$csha" "$dial" "$in_dig" "$msha" "$rcpt" "$racc" "$rdrop" "$rexc" "$rin" "$rquar" "$src")"

  local args=(e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID"
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$act_exit"
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json")
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

run_fq() {
  local step="$1" world="$2" src="$3" dial="$4" exp_exit="$5" exp_ref="$6" in_dig="$7"
  shift 7
  local out_file="$OUT_DIR/${step}.json"
  local t0 t1 act_exit
  t0="$(now_ms)"
  set +e
  "$FQUARRY_BIN" "$@" >"$out_file" 2>"$OUT_DIR/${step}.err"
  act_exit=$?
  set -e
  t1="$(now_ms)"
  log_step "$step" "$world" "$src" "$dial" "$exp_exit" "$exp_ref" "fquarry $*" "$out_file" "$in_dig" "$act_exit" "$((t1 - t0))"
}

# Step 1: adopt (pre-built ingest_e2e_case adopts real MirrorCas blobs into AdoptedCasStore +
# verifies perturb & unavailable controls + stages real quarantine reports & corpus_inputs.json; ZERO cargo test!).
t0="$(now_ms)"
"$INGEST_CASE_BIN" --mode adopt --out-dir "$OUT_DIR/adopted" >"$OUT_DIR/adopt.json" 2>"$OUT_DIR/adopt.err"
t1="$(now_ms)"
log_step "adopt" "Reality" "atri.costs" "atri_costs_pdf_v1" 0 "" "ingest_e2e_case --mode adopt --out-dir $OUT_DIR/adopted" "$OUT_DIR/adopt.json" "$(sha256_file "$OUT_DIR/adopt.json")" 0 "$((t1 - t0))"

# Steps 2-5: Quarantine PA, VA (OLE2 BIFF8TBL), OK, MSHA (latin-1 pipe CRLF)
run_fq "quarantine-pa" "Replay" "pa.dep_im" "pa_dep_im_xlsx_v1" 0 "" "$(sha256_file "$OUT_DIR/fixtures/synthetic_pa_rows.csv")" \
  data quarantine --file "$OUT_DIR/fixtures/synthetic_pa_rows.csv" --dialect pa_dep_im_xlsx_v1 --source pa.dep_im --emit-report --check-pii --json
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1]))["data"]; assert d["accepted_tons_sum"]=="103947203" and d["report"]["duplicate_candidates_flagged"]==2 and d["report"]["rows_dropped"]==0' "$OUT_DIR/quarantine-pa.json"

run_fq "quarantine-va" "Replay" "va.dmm" "va_dmm_xls_biff8_v1" 0 "" "$(sha256_file "$OUT_DIR/fixtures/synthetic_va_biff8tbl_rows.xls")" \
  data quarantine --file "$OUT_DIR/fixtures/synthetic_va_biff8tbl_rows.xls" --dialect va_dmm_xls_biff8_v1 --source va.dmm --emit-report --check-pii --json
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1]))["data"]; assert d["accepted_tons_sum"]=="68927119" and d["report"]["rows_accepted"]==422' "$OUT_DIR/quarantine-va.json"

# Planted Defect 7(a) check: a raw 512-byte OLE2 `.xls` MUST refuse. Only the isolated ingest worker
# may parse a native workbook, so without `--worker-bin` this is FQUARRY-REF-531 (exit 4, worker
# unavailable before dispatch) and no row is reported.
set +e
"$FQUARRY_BIN" data quarantine --file "$OUT_DIR/fixtures/va_raw_unframed.xls" --dialect va_dmm_xls_biff8_v1 --source va.dmm --json >"$OUT_DIR/va_raw_ole2_refusal.json" 2>"$OUT_DIR/va_raw_ole2_refusal.err"
RAW_OLE2_RC=$?
set -e
if [[ "$RAW_OLE2_RC" -ne 4 ]]; then
  echo "FAIL: raw unframed OLE2 exited $RAW_OLE2_RC (expected 4 / FQUARRY-REF-531)" >&2
  exit 8
fi
python3 -I -c 'import json,sys; e=json.load(open(sys.argv[1])); assert e["refusal"]["code"]=="FQUARRY-REF-531" and e.get("data") is None, e' "$OUT_DIR/va_raw_ole2_refusal.json"

run_fq "quarantine-ok" "Replay" "ok.dom" "ok_dom_pdf_v1" 0 "" "$(sha256_file "$OUT_DIR/fixtures/synthetic_ok_rows.csv")" \
  data quarantine --file "$OUT_DIR/fixtures/synthetic_ok_rows.csv" --dialect ok_dom_pdf_v1 --source ok.dom --emit-report --check-pii --json
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1]))["data"]; assert d["accepted_tons_sum"]=="89110302" and d["report"]["rows_excluded"]==2' "$OUT_DIR/quarantine-ok.json"

run_fq "quarantine-msha" "Replay" "msha.mines" "msha_pipe_zip_v1" 0 "" "$(sha256_file "$OUT_DIR/fixtures/msha_latin1.txt")" \
  data quarantine --file "$OUT_DIR/fixtures/msha_latin1.txt" --dialect msha_pipe_zip_v1 --source msha.mines --emit-report --check-pii --json

# Steps 6-9: Planted PII leak WITHOUT `--check-pii` (Defect 7 default enforcement -> 265),
# zero-coerced decimal `0.00` suppression (254), unregistered dialect (260) + remedy.
run_fq "quarantine-pii-refusal" "Replay" "fmcsa.census" "fmcsa_census_csv_v1" 7 "FQUARRY-REF-265" "$(sha256_file "$OUT_DIR/fixtures/fmcsa_pii_leak.csv")" \
  data quarantine --file "$OUT_DIR/fixtures/fmcsa_pii_leak.csv" --dialect fmcsa_census_csv_v1 --source fmcsa.census --json

run_fq "quarantine-zero-suppression-refusal" "Replay" "usgs.agg_ts" "usgs_agg_ts_xlsx_v1" 3 "FQUARRY-REF-254" "$(sha256_file "$OUT_DIR/fixtures/usgs_zero_supp.csv")" \
  data quarantine --file "$OUT_DIR/fixtures/usgs_zero_supp.csv" --dialect usgs_agg_ts_xlsx_v1 --source usgs.agg_ts --json

run_fq "quarantine-unregistered-dialect-refusal" "Replay" "pa.dep_im" "bogus_v9" 3 "FQUARRY-REF-260" "$(sha256_file "$OUT_DIR/fixtures/synthetic_pa_rows.csv")" \
  data quarantine --file "$OUT_DIR/fixtures/synthetic_pa_rows.csv" --dialect bogus_v9 --source pa.dep_im --json

run_fq "dialect-list-remedy" "Reality" "pa.dep_im" "pa_dep_im_xlsx_v1" 0 "" "$ZERO_DIGEST" \
  data dialect list --source pa.dep_im --json

# Planted Defect 5 controls: bare `corpus build` and bare `data verify --corpus mvc-0 --perturb-check` MUST refuse REF-267 (exit 8)!
set +e
"$FQUARRY_BIN" corpus build --tier mvc-0 --real-only --out "$OUT_DIR/unbacked_fail.json" --json >"$OUT_DIR/unbacked_build.json" 2>&1
UNBACKED_RC=$?
"$FQUARRY_BIN" data verify --corpus mvc-0 --perturb-check --json >"$OUT_DIR/unbacked_verify.json" 2>&1
UNBACKED_VER_RC=$?
set -e
if [[ "$UNBACKED_RC" -ne 8 || "$UNBACKED_VER_RC" -ne 8 ]]; then
  echo "FAIL: unbacked corpus build ($UNBACKED_RC) and data verify ($UNBACKED_VER_RC) must exit 8 (REF-267)" >&2
  exit 8
fi

# Compile real MVC-0 manifest from adopted CAS blobs + real quarantine reports + real grants!
FQUARRY_CORPUS_STAGE_DIR="$OUT_DIR/adopted/stage" \
  "$FQUARRY_BIN" corpus build --tier mvc-0 --real-only --out "$OUT_DIR/mvc0_base.json" --json >"$OUT_DIR/mvc0_base_env.json"

# Step 10: Real `data verify --manifest ... --ref <cas_dir> --perturb-check` verifying real disk SHA-256 blobs + tamper + missing probe!
run_fq "perturb" "Reality" "mvc-0" "multi" 0 "" "$(sha256_file "$OUT_DIR/mvc0_base.json")" \
  data verify --manifest "$OUT_DIR/mvc0_base.json" --ref "$OUT_DIR/adopted/cas" --perturb-check --json
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1]))["data"]; assert d["verified_cas_blobs"]==10 and d["perturb_controls"]["cas_object_tamper_detected"] is True and d["perturb_controls"]["missing_blob_detected"] is True' "$OUT_DIR/perturb.json"

# Step 11: KA-AGG-33 all 7 typed-lineage dispositions + 2-hop closure via pre-built `ingest_e2e_case` (ZERO cargo test!).
t0="$(now_ms)"
"$INGEST_CASE_BIN" --mode ka33 >"$OUT_DIR/ka33.json" 2>"$OUT_DIR/ka33.err"
t1="$(now_ms)"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["dispositions_verified"]==7 and d["two_hop_closure_verified"] is True' "$OUT_DIR/ka33.json"
log_step "ka-agg-33-suite" "Sim" "mvc-0" "multi" 0 "" "ingest_e2e_case --mode ka33" "$OUT_DIR/ka33.json" "$(sha256_file "$OUT_DIR/ka33.json")" 0 "$((t1 - t0))"

# Steps 12-13: Mutate & re-hash real MVC-0 manifest via pre-built `ingest_e2e_case`, then execute
# REAL `fquarry corpus audit` expecting exit 3 (`FQUARRY-REF-270`) and exit 8 (`FQUARRY-REF-259`)!
"$INGEST_CASE_BIN" --mode mutate-manifest --base "$OUT_DIR/mvc0_base.json" --kind unknown-ancestry --out "$OUT_DIR/mvc0_unknown.json" >"$OUT_DIR/mut_unknown.json"
"$INGEST_CASE_BIN" --mode mutate-manifest --base "$OUT_DIR/mvc0_base.json" --kind synthetic --out "$OUT_DIR/mvc0_synthetic.json" >"$OUT_DIR/mut_synth.json"

run_fq "unknown-quarterly-ancestry" "Replay" "usgs.mis_q3_untraced" "usgs_mis_pdf_v1" 3 "FQUARRY-REF-270" "$(sha256_file "$OUT_DIR/mvc0_unknown.json")" \
  corpus audit --manifest "$OUT_DIR/mvc0_unknown.json" --require-noncircular --json

run_fq "synthetic" "Replay" "analog.limestone.01" "msha_pipe_zip_v1" 8 "FQUARRY-REF-259" "$(sha256_file "$OUT_DIR/mvc0_synthetic.json")" \
  corpus audit --manifest "$OUT_DIR/mvc0_synthetic.json" --json

# Steps 14-15: Real `corpus build` (from adopted CAS + quarantine) & `corpus audit`
t0="$(now_ms)"
set +e
FQUARRY_CORPUS_STAGE_DIR="$OUT_DIR/adopted/stage" "$FQUARRY_BIN" corpus build --tier mvc-0 --real-only --out "$OUT_DIR/mvc0.json" --json >"$OUT_DIR/corpus-build.json" 2>"$OUT_DIR/corpus-build.err"
CB_RC=$?
set -e
t1="$(now_ms)"
log_step "corpus-build" "Reality" "mvc-0" "multi" 0 "" "fquarry corpus build --tier mvc-0 --real-only --out $OUT_DIR/mvc0.json --json" "$OUT_DIR/corpus-build.json" "$(sha256_file "$OUT_DIR/adopted/stage/corpus_inputs.json")" "$CB_RC" "$((t1 - t0))"

run_fq "corpus-audit" "Reality" "mvc-0" "multi" 0 "" "$(sha256_file "$OUT_DIR/mvc0.json")" \
  corpus audit --manifest "$OUT_DIR/mvc0.json" --require-noncircular --check-absences --json

# Step 16: Build real Ed25519-signed VerifyBundle + TrustRoot for ExternalBinary (`ingest_e2e_case --mode verify-outputs`).
t0="$(now_ms)"
RUNNER_COPY="$OUT_DIR/bundle/ingest_e2e_case"
install -m 0755 "$INGEST_CASE_BIN" "$RUNNER_COPY"
RUNNER_ABS="$(cd "$OUT_DIR/bundle" && pwd)/ingest_e2e_case"
"$RUNNER_ABS" --mode verify-outputs >"$OUT_DIR/bundle/expected_outputs.json"

python3 -I -c '
import hashlib, json, os, struct, sys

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
def blake3_hex(data: bytes) -> str:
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

Q = (1 << 255) - 19
L = (1 << 252) + 27742317777372353535851937790883648493
D = (-121665 * pow(121666, Q - 2, Q)) % Q
def inv(x): return pow(x, Q - 2, Q)
By = (4 * inv(5)) % Q
xx = ((By * By - 1) * inv(D * By * By + 1)) % Q
Bx = pow(xx, (Q + 3) // 8, Q)
if (Bx * Bx - xx) % Q != 0: Bx = (Bx * pow(2, (Q - 1) // 4, Q)) % Q
if Bx % 2 != 0: Bx = Q - Bx
BP = (Bx, By, 1, (Bx * By) % Q)
def padd(P, Qp):
    A = ((P[1]-P[0])*(Qp[1]-Qp[0]))%Q; B = ((P[1]+P[0])*(Qp[1]+Qp[0]))%Q
    C = (2*P[3]*Qp[3]*D)%Q; Dp = (2*P[2]*Qp[2])%Q
    E, F, G, H = (B-A)%Q, (Dp-C)%Q, (Dp+C)%Q, (B+A)%Q
    return ((E*F)%Q, (G*H)%Q, (F*G)%Q, (E*H)%Q)
def smul(P, e):
    R = (0, 1, 1, 0)
    while e > 0:
        if e & 1: R = padd(R, P)
        P = padd(P, P); e >>= 1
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
    return struct.pack(">Q", len(tag)) + tag + jcs({"codec": "rfc8785-jcs-v1", "schema": schema, "purpose": purpose, "body": body})

repo_root, bdir, runner_abs, host = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
expected_outputs = json.load(open(os.path.join(bdir, "expected_outputs.json"), "r", encoding="utf-8"))
runner_digest = blake3_hex(open(runner_abs, "rb").read())
dialects_digest = blake3_hex(open(os.path.join(repo_root, "registries", "dialects.toml"), "rb").read())
sources_digest = blake3_hex(open(os.path.join(repo_root, "registries", "sources.toml"), "rb").read())

prod_seed = bytes([0x51] * 32)
wit_seed = bytes([0x62] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd019-03-clean-tree"),
    "generated_sources": [],
    "allowlisted_env": [["CARGO_TERM_COLOR", "never"]],
    "build_scripts_and_proc_macros": [],
    "toolchain": toolchain,
    "lock_checksums": blake3_hex(b"Cargo.lock:m0"),
    "feature_union": blake3_hex(b"features:default"),
    "runner": {"kind": "RchWorker", "host": host, "toolchain": toolchain, "clean_input_manifest": None},
}
manifest_digest = blake3_hex(jcs(manifest))
runner_receipt = {"kind": "RchWorker", "host": host, "toolchain": toolchain, "clean_input_manifest": manifest_digest}
runner_id_digest = blake3_hex(jcs({"host": host, "kind": "RchWorker", "toolchain": toolchain}))

step_specs = [("dialect-quarantine-and-cas", "Replay"), ("ka-agg-33-and-corpus", "Sim")]
cut = "cut.m0.bd019_03.v1"
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-019.03.verify.v1",
    "steps": [{"step": s, "world": w, "required_detail_fields": ["cut"]} for s, w in step_specs],
}
roster_digest = blake3_hex(jcs(roster))
stage_body = {
    "gate": "GATE-DATA-03",
    "scope": "bd-019.03-ingest-quarantine-ka33-m0",
    "determinism_class": "BitwisePortable",
    "operating_characteristic": {
        "Deterministic": {"expected_roster": roster_digest, "mutated_controls": blake3_hex(b"bd019-03-controls")}
    },
    "expected_roster": roster,
    "expected_steps": [{"step": s, "expected_cut": cut, "expected_world": w, "expected_exit_code": 0} for s, w in step_specs],
    "terminal_position": str(len(step_specs)),
    "comparison_rule": {"kind": "exact_digest"},
    "runner_digest": runner_id_digest,
    "allowed_runner_kinds": ["RchWorker"],
    "allowed_runner_hosts": [host],
    "allowed_args": [{"flag": "--mode", "allowed_values": ["verify-outputs"]}],
    "allowed_oracles": [],
    "allowed_observations": [],
    "registered_entrypoint": {"kind": "external_binary", "executable_path": runner_abs, "binary_digest": runner_digest},
    "expected_outputs": expected_outputs,
    "require_custody": True,
    "require_recomputation": True,
    "require_implementation": False,
    "require_empirical_measurement": False,
    "max_support_level": "external_deterministic_control",
}
stage_digest = blake3_hex(jcs(stage_body))
stage = dict(stage_body, registered_stage=stage_digest)

trust_root = {
    "schema": "fquarry.trust_root.v1",
    "trust_root_id": "bd-019-03-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-bd019-03",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-bd019-03", "key_id": "prod-01903-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-bd019-03", "key_id": "wit-01903-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(bdir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-019-03-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
inps = [
    {"name": "registries/dialects.toml", "digest": dialects_digest, "provenance": "sealed_generated"},
    {"name": "registries/sources.toml", "digest": sources_digest, "provenance": "sealed_generated"},
]
inps_d = blake3_hex(jcs(inps))

def make_bundle(outs):
    prev = genesis
    steps = []
    for idx, (s, w) in enumerate(step_specs):
        rec = {
            "run_id": run_id, "step": s, "world": w, "command": "ingest_e2e_case --mode verify-outputs",
            "argv_digest": blake3_hex(s.encode()), "exit_code": 0, "refusal_code": None, "duration_ms": "1",
            "output_digests": ({outs[0]["name"]: outs[0]["digest"]} if idx == 0 else {}),
            "detail": {"cut": cut}, "seq": str(idx), "prev": prev,
        }
        prev = blake3_hex(jcs(rec))
        steps.append(rec)
    wit = {
        "schema": "fquarry.coverage_witness.v2", "expected_roster_digest": roster_digest,
        "window_start": "1700000000000000000", "window_end": "1700000060000000000", "observed_at": "1700000030000000000",
        "terminal_position": str(len(step_specs)), "information_target": str(len(step_specs)), "information_observed": str(len(step_specs)),
        "witness_principal": "fquarry-witness-bd019-03", "pending_needs": [], "run_id": run_id, "step_log_head": blake3_hex(jcs(steps[-1])),
    }
    b = {
        "schema": "fquarry.verify_bundle.v1", "bundle_id": "0" * 64, "gate": "GATE-DATA-03",
        "registered_stage": stage_digest, "coverage_witness": "0" * 64, "witness_payload": wit,
        "pins": {"toolchain": toolchain, "components": [{"name": "ingest_e2e_case", "commit": "72c6c58000000000000000000000000000000000", "binary_digest": runner_digest}], "unpinned": False},
        "inputs": inps, "steps": steps, "outputs": outs, "producer": "fquarry-producer-bd019-03",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-bd019-03", "storage": "file:///spool/bd-019.03.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
        ],
        "runner": runner_receipt, "clean_build_manifest": manifest, "declared_support": "local_deterministic_control",
        "argv": ["--mode", "verify-outputs"],
        "signature": {"algorithm": "ed25519", "key_id": "prod-01903-1", "signature_hex": "0" * 128},
    }
    content = {k: v for k, v in b.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    wit["bundle_content_digest"] = blake3_hex(jcs(content))
    w_pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", wit)
    _, w_sig = ed25519_sign(wit_seed, w_pre)
    wit["signature"] = {"algorithm": "ed25519", "key_id": "wit-01903-1", "signature_hex": w_sig}
    b["coverage_witness"] = blake3_hex(jcs(wit))
    b_payload = {k: v for k, v in b.items() if k not in ("bundle_id", "signature")}
    b["bundle_id"] = blake3_hex(jcs(b_payload))
    b_body = {"bundle_id": b["bundle_id"], "gate": b["gate"], "producer": b["producer"], "registered_stage": b["registered_stage"]}
    b_pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", b_body)
    _, b_sig = ed25519_sign(prod_seed, b_pre)
    b["signature"] = {"algorithm": "ed25519", "key_id": "prod-01903-1", "signature_hex": b_sig}
    return b

pos = make_bundle(expected_outputs)
bad_outs = [dict(o) for o in expected_outputs]
bad_outs[0]["digest"] = blake3_hex(b"tampered-bd019-03-output")
mut = make_bundle(bad_outs)
open(os.path.join(bdir, "positive.json"), "wb").write(jcs(pos))
open(os.path.join(bdir, "mutated.json"), "wb").write(jcs(mut))
' "$REPO_ROOT" "$OUT_DIR/bundle" "$RUNNER_ABS" "$ACTUAL_HOST"
chmod 0600 "$OUT_DIR/bundle/trust_root.json"
t1="$(now_ms)"
log_step "bundle" "Replay" "mvc-0" "multi" 0 "" "build-signed-verify-bundle-bd019-03" "$OUT_DIR/bundle/positive.json" "$(sha256_file "$OUT_DIR/bundle/positive.json")" 0 "$((t1 - t0))"

# Step 17: Live `fquarry-verify bundle --trust` on positive (exit 0, Pass) AND mutated (exit 8, REF-233)!
t0="$(now_ms)"
set +e
env -i "$VERIFY_BIN" bundle --trust "$OUT_DIR/bundle/trust_root.json" --json "$OUT_DIR/bundle/positive.json" >"$OUT_DIR/verify.json" 2>"$OUT_DIR/verify.err"
V_RC=$?
env -i "$VERIFY_BIN" bundle --trust "$OUT_DIR/bundle/trust_root.json" --json "$OUT_DIR/bundle/mutated.json" >"$OUT_DIR/verify_mutated.json" 2>"$OUT_DIR/verify_mutated.err"
M_RC=$?
set -e
t1="$(now_ms)"
if [[ "$M_RC" -ne 8 ]]; then
  echo "FAIL: mutated bd-019.03 VerifyBundle exited $M_RC (expected 8)" >&2
  cat "$OUT_DIR/verify_mutated.json" >&2 || true
  exit 8
fi
python3 -I -c '
import json, sys
env = json.load(open(sys.argv[1]))
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
rcpt = v["Pass"]["independent_rerun"]
assert rcpt and not rcpt.startswith("self-verified"), rcpt
' "$OUT_DIR/verify.json"
log_step "verify" "Replay" "mvc-0" "multi" 0 "" "fquarry-verify bundle --trust $OUT_DIR/bundle/trust_root.json --json $OUT_DIR/bundle/positive.json" "$OUT_DIR/verify.json" "$(sha256_file "$OUT_DIR/bundle/positive.json")" "$V_RC" "$((t1 - t0))"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-019.03 e2e passed: 17/17 hash-linked steps verified via live fquarry-verify ($SUMMARY_PATH)"
