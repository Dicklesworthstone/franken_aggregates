#!/usr/bin/env bash
# BD-019.02 (GATE-DATA-01 licence & confidentiality) logged end-to-end harness.
# Drives pre-built binaries ONLY (zero `cargo test`, zero bash heredocs, zero fabricated
# grants/notices/NoConflict/PassSelfVerified self-echoes; live `fquarry-verify bundle --trust`
# over an Ed25519-signed ExternalBinary positive bundle + mutated negative bundle).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD019_02_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd019_02_e2e_$$}"
mkdir -p "$OUT_DIR/fixtures" "$OUT_DIR/notices" "$OUT_DIR/exports" "$OUT_DIR/staging/grants" "$OUT_DIR/staging/disclosure_cells" "$OUT_DIR/bundle"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD019_02_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD019_02_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD019_02_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
RACE_BIN="${BD019_02_RACE_BIN:-$TARGET_DIR/debug/examples/disclosure_race_runner}"
ROSTER="$REPO_ROOT/crates/fquarry-core/tests/fixtures/bd019_02_roster.json"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$FQUARRY_BIN" "$VERIFY_BIN" "$RACE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing pre-built executable $bin (build xtask, fquarry, fquarry-verify, and example disclosure_race_runner first)" >&2
    exit 8
  fi
done

RUN_ID="${BD019_02_RUN_ID:-bd019-02-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"
STAGING_DIR="$OUT_DIR/staging"

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

sha256_str() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

now_ms() {
  python3 -I -c 'import time; print(int(time.time()*1000))'
}

# Pre-stage a real T2 notice bundle for `ca-dmr-t2` and `overture-places-t2` via `fquarry data notice`,
# and stage explicit grants for `nj-ag-e791-t3` (zero auto-fabricated grants/notices!).
FQUARRY_STAGING_DIR="$STAGING_DIR" FQUARRY_EXPORT_RECIPIENT="public-export" \
  "$FQUARRY_BIN" data notice --corpus ca-dmr-t2 --write-notices --out "$OUT_DIR/fixtures/ca_dmr_notice" --json >"$OUT_DIR/fixtures/ca_dmr_notice_env.json"
FQUARRY_STAGING_DIR="$STAGING_DIR" FQUARRY_EXPORT_RECIPIENT="recipient-a" \
  "$FQUARRY_BIN" data notice --corpus overture-places-t2 --write-notices --out "$OUT_DIR/fixtures/overture_notice_a" --json >"$OUT_DIR/fixtures/overture_notice_a_env.json"

# Build explicit-grant negative-control JSON fixtures and real staged grants (zero heredocs).
python3 -I -c '
import json, os, sys
fdir, sdir = sys.argv[1], sys.argv[2]
T_START = "1767225600000000000"
T_END   = "1893456000000000000"

def grant(sid, recip, terms_hex):
    return {
        "grant_id": f"grant.e2e.{sid}",
        "source_id": sid,
        "cut_id": "cut.m0.e2e",
        "artifact_class": "derived_claims_projection",
        "purpose": "public_analysis",
        "recipient": recip,
        "valid_start_ns": T_START,
        "valid_end_ns": T_END,
        "terms_sha256": terms_hex,
    }

def dump(path, obj):
    with open(path, "w") as f:
        json.dump(obj, f, sort_keys=True)

# Real staged grants for `nj-ag-e791-t3` (consumed by step `t3-derived-remedy`).
dump(os.path.join(sdir, "grants", "nj-ag-e791-t3.json"), [
    grant("doj_ftc.doc_1999_2492", "staged-human-review", "a" * 64),
    grant("doj_ftc.doc_nj_asphalt", "staged-human-review", "b" * 64),
])

dump(os.path.join(fdir, "t2_missing_notice.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "overture-places-t2",
    "synthetic": True,
    "source_ids": ["overture.places"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "recipient-a",
    "grants": [grant("overture.places", "recipient-a", "c" * 64)],
    "omit_notice_bundle": True,
    "required_record_licences": [["overture.places", "Apache-2.0"]],
})

dump(os.path.join(fdir, "t2_changed_recipient.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "overture-places-t2",
    "synthetic": True,
    "source_ids": ["overture.places"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "recipient-b",
    "grants": [grant("overture.places", "recipient-b", "c" * 64)],
    "notice_bundle_path": os.path.join(fdir, "overture_notice_a", "notice_bundle.json"),
    "required_record_licences": [["overture.places", "Apache-2.0"]],
})

dump(os.path.join(fdir, "ca_diff_90_35_25.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "ca-dmr-t2",
    "synthetic": True,
    "source_ids": ["ca.dmr_mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "public-export",
    "grants": [grant("ca.dmr_mines", "public-export", "d" * 64)],
    "notice_bundle_path": os.path.join(fdir, "ca_dmr_notice", "notice_bundle.json"),
    "known_single_operations": {"op-1": 35, "op-2": 25},
    "candidate_cells": [{
        "cell_id": "pub-3",
        "scope_key": "ca-county-x",
        "operation_ids": ["op-1", "op-2", "op-3"],
        "total_value": 90,
    }],
})

dump(os.path.join(fdir, "toarc_lt2_reporting.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "toarc-t3",
    "synthetic": True,
    "source_ids": ["on.toarc"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "public-export",
    "grants": [grant("on.toarc", "public-export", "e" * 64)],
    "toarc_cells": [{
        "municipality": "Muni-B",
        "client_count": 3,
        "reporting_tonnage_count": 1,
    }],
})

dump(os.path.join(fdir, "adj_e1_17_conjunction.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "mvc-0",
    "synthetic": True,
    "source_ids": ["fmcsa.census"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "public-export",
    "grants": [grant("fmcsa.census", "public-export", "1" * 64)],
    "pii_stripped_clean": True,
    "extra_predicates": [{
        "kind": {
            "kind": "TenantOperatorOnly",
            "tenant_id": "tenant-alpha",
            "compartment": "TenantOperatorOnly",
        },
        "support": "mvc-2",
        "applicability": "artifact",
        "authority": "tenant-grant",
        "release_context": "e2e",
    }],
})

dump(os.path.join(fdir, "rival_701.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "rival-test",
    "synthetic": True,
    "source_ids": ["msha.mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "tenant_internal_analysis",
    "recipient": "operator-1",
    "grants": [grant("msha.mines", "operator-1", "2" * 64)],
    "provenance_tags": [{
        "kind": "derived_from",
        "upstream_tags": [{
            "kind": "non_public_competitor_signal",
            "origin_ref": "renamed_col_price_sheet",
        }],
    }],
})

dump(os.path.join(fdir, "deal_clean_room_462.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "dcr-test",
    "synthetic": True,
    "source_ids": ["msha.mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "clean_room_reviewer_valuation",
    "recipient": "reviewer-1",
    "grants": [grant("msha.mines", "reviewer-1", "3" * 64)],
    "extra_predicates": [{
        "kind": {"kind": "DealCleanRoom", "clean_room": "deal-2026-01"},
        "support": "target-co",
        "applicability": "artifact",
        "authority": "OPEN-CAP-4",
        "release_context": "e2e",
    }],
})

dump(os.path.join(fdir, "twin_cal_460.json"), {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "twin-test",
    "synthetic": True,
    "source_ids": ["msha.mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_generator",
    "recipient": "tenant-alpha-cal",
    "recipient_tenant": "tenant-alpha",
    "recipient_compartment": "TwinCalibration:plant-1",
    "grants": [grant("msha.mines", "tenant-alpha-cal", "4" * 64)],
    "extra_predicates": [{
        "kind": {
            "kind": "TenantOperatorOnly",
            "tenant_id": "tenant-alpha",
            "compartment": "TwinCalibration:plant-1",
        },
        "support": "mvc-2",
        "applicability": "artifact",
        "authority": "FP-1",
        "release_context": "e2e",
    }],
})
' "$OUT_DIR/fixtures" "$STAGING_DIR"

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" control_id="$3" guard="$4" expected_exit="$5" expected_ref="$6" cmd_str="$7" out_file="$8" inputs_digest="$9"
  local actual_exit="${10}"
  local duration_ms="${11}"

  if [[ "$actual_exit" != "$expected_exit" ]]; then
    echo "FAIL step=$step: expected exit=$expected_exit got=$actual_exit" >&2
    cat "$out_file" >&2 || true
    exit 8
  fi

  local parsed
  parsed="$(python3 -I -c '
import json, sys
exp_ref = sys.argv[1]
raw = open(sys.argv[2], "rb").read()
notice_dig = "none"
pred_dig = "none"
rcpt = "none"
ref_code = ""
try:
    doc = json.loads(raw)
    if isinstance(doc, dict):
        if isinstance(doc.get("refusal"), dict):
            ref_code = doc["refusal"].get("code", "")
        data = doc.get("data") or {}
        if isinstance(data, dict):
            notice_dig = str(data.get("notice_digest") or "none")
            pred_dig = str(data.get("predicate_set_digest") or "none")
            rcpt = str(data.get("review_receipt") or data.get("receipt_id") or "none")
            v = data.get("verdict")
            if isinstance(v, dict) and isinstance(v.get("Pass"), dict):
                rcpt = str(v["Pass"].get("independent_rerun") or rcpt)
except Exception:
    pass
if exp_ref and ref_code != exp_ref:
    sys.stderr.write(f"expected refusal {exp_ref}, got {ref_code}\n")
    sys.exit(1)
print(f"{ref_code}|{notice_dig}|{pred_dig}|{rcpt}")
' "$expected_ref" "$out_file")"

  local ref_code notice_dig pred_dig rcpt_id
  IFS='|' read -r ref_code notice_dig pred_dig rcpt_id <<< "$parsed"
  local out_digest
  out_digest="$(sha256_file "$out_file")"

  local out_digests_json
  out_digests_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_digest")"
  local detail_json
  detail_json="$(python3 -I -c 'import json,sys; print(json.dumps({"control_id":sys.argv[1],"guard_name":sys.argv[2],"inputs_digest":sys.argv[3],"notice_digest":sys.argv[4],"predicate_set_digest":sys.argv[5],"receipt_id":sys.argv[6]}, sort_keys=True))' "$control_id" "$guard" "$inputs_digest" "$notice_dig" "$pred_dig" "$rcpt_id")"

  local step_args=(
    e2e-log step
    --log "$LOG_PATH"
    --roster "$ROSTER"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd_str"
    --exit-code "$actual_exit"
    --duration-ms "$duration_ms"
    --output-digests-json "$out_digests_json"
    --detail-json "$detail_json"
  )
  if [[ -n "$ref_code" ]]; then
    step_args+=(--refusal-code "$ref_code")
  fi
  "$XTASK_BIN" "${step_args[@]}" >"$OUT_DIR/log_${step}.json" || { echo "e2e-log step failed for $step:" >&2; cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

run_fquarry_step() {
  local step="$1" world="$2" control_id="$3" guard="$4" expected_exit="$5" expected_ref="$6" inputs_digest="$7"
  shift 7
  local out_file="$OUT_DIR/${step}.json"
  local t0 t1 dur actual_exit
  t0="$(now_ms)"
  set +e
  FQUARRY_STAGING_DIR="$STAGING_DIR" "$FQUARRY_BIN" "$@" >"$out_file" 2>"$OUT_DIR/${step}.stderr"
  actual_exit=$?
  set -e
  t1="$(now_ms)"
  dur=$((t1 - t0))
  log_step "$step" "$world" "$control_id" "$guard" "$expected_exit" "$expected_ref" "fquarry $*" "$out_file" "$inputs_digest" "$actual_exit" "$dur"
}

run_fquarry_step "t4-osm-refusal" "Reality" "F4-T4-OSM" "G-DATA-LIC" 7 "FQUARRY-REF-251" "$(sha256_str osm.landuse_quarry)" \
  data license-check --source osm.landuse_quarry --json

run_fquarry_step "t4-osm-remedy" "Reality" "F4-T4-OSM-REMEDY" "G-DATA-LIC" 0 "" "$(sha256_str osm.landuse_quarry)" \
  data license-check --source osm.landuse_quarry --show-clean-alternative --json

run_fquarry_step "t4-paid-refusal" "Reality" "F4-T4-PAID" "G-DATA-LIC" 7 "FQUARRY-REF-251" "$(sha256_str dodge.paid_series)" \
  data license-check --source dodge.paid_series --json

run_fquarry_step "t2-missing-notice-refusal" "Replay" "F4-T2-NO-NOTICE" "G-DATA-LIC" 7 "FQUARRY-REF-253" "$(sha256_file "$OUT_DIR/fixtures/t2_missing_notice.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/t2_missing_notice.json" --json

run_fquarry_step "t2-notice-remedy" "Reality" "F4-T2-NOTICE-REMEDY" "G-DATA-LIC" 0 "" "$(sha256_str overture-places-t2)" \
  data notice --corpus overture-places-t2 --write-notices --out "$OUT_DIR/notices" --json

run_fquarry_step "t2-changed-recipient-refusal" "Replay" "F4-T2-RECIPIENT" "G-DATA-LIC" 7 "FQUARRY-REF-253" "$(sha256_file "$OUT_DIR/fixtures/t2_changed_recipient.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/t2_changed_recipient.json" --json

run_fquarry_step "t3-e791-raw-refusal" "Reality" "F4-T3-E791-RAW" "G-DATA-LIC" 7 "FQUARRY-REF-264" "$(sha256_str nj-ag-e791-t3)" \
  data export --corpus nj-ag-e791-t3 --mode raw --json

# Planted Defect 1 control: unbacked `data export --corpus mvc-0` MUST refuse (exit 7, G-DATA-LIC/G-DATA-CONF)!
set +e
FQUARRY_STAGING_DIR="$STAGING_DIR" "$FQUARRY_BIN" data export --corpus mvc-0 --mode derived-claims-only --json >"$OUT_DIR/mvc0_export_refusal.json" 2>"$OUT_DIR/mvc0_export_refusal.err"
MVC0_EXP_RC=$?
set -e
if [[ "$MVC0_EXP_RC" -ne 7 ]]; then
  echo "FAIL: unbacked data export --corpus mvc-0 exited $MVC0_EXP_RC (expected 7)" >&2
  exit 8
fi

run_fquarry_step "t3-derived-remedy" "Reality" "F4-T3-DERIVED-REMEDY" "G-DATA-LIC" 0 "" "$(sha256_str nj-ag-e791-t3)" \
  data export --corpus nj-ag-e791-t3 --mode derived-claims-only --out "$OUT_DIR/exports/nj_ag_derived.json" --json

run_fquarry_step "ca-diff-90-35-25-refusal" "Replay" "F4-CONF-CA-DIFF" "G-DATA-CONF" 7 "FQUARRY-REF-252" "$(sha256_file "$OUT_DIR/fixtures/ca_diff_90_35_25.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/ca_diff_90_35_25.json" --check-joint-diff --json

run_fquarry_step "ca-diff-remedy" "Reality" "F4-CONF-CA-REMEDY" "G-DATA-CONF" 0 "" "$(sha256_str mvc-0)" \
  data license-check --corpus mvc-0 --check-joint-diff --json
# Assert Defect 1(c): without cells, joint_differencing_status MUST be `NoCellsSupplied` (never fake `NoConflict`)!
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1]))["data"]; assert d["joint_differencing_checked"] is False and d["joint_differencing_status"]=="NoCellsSupplied", d' "$OUT_DIR/ca-diff-remedy.json"

run_fquarry_step "toarc-threshold-refusal" "Replay" "F4-CONF-TOARC" "G-DATA-CONF" 7 "FQUARRY-REF-252" "$(sha256_file "$OUT_DIR/fixtures/toarc_lt2_reporting.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/toarc_lt2_reporting.json" --json

run_fquarry_step "adj-e1-17-conjunction-refusal" "Replay" "F4-CONF-ADJ-E1-17" "G-DATA-CONF" 7 "FQUARRY-REF-252" "$(sha256_file "$OUT_DIR/fixtures/adj_e1_17_conjunction.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/adj_e1_17_conjunction.json" --json

run_fquarry_step "rival-701-refusal" "Replay" "F4-WALL-701" "Fence" 7 "FQUARRY-REF-701" "$(sha256_file "$OUT_DIR/fixtures/rival_701.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/rival_701.json" --json

REMEDY_701_ARG="$(python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); a=d["next_actions"][0]["argv"]; assert a==["fquarry","robot-docs","refusal","FQUARRY-REF-701"], a; print(a[3])' "$OUT_DIR/rival-701-refusal.json")"
run_fquarry_step "rival-701-m0-remedy" "Replay" "F4-WALL-701-REMEDY" "Fence" 0 "" "$(sha256_str "$REMEDY_701_ARG")" \
  robot-docs refusal "$REMEDY_701_ARG" --json

run_fquarry_step "market-fence-audit-m0-exit2" "Replay" "F4-WALL-M0-MARKET-492" "CLI" 2 "FQUARRY-REF-492" "$(sha256_str market.fence-audit)" \
  market fence-audit --json

run_fquarry_step "deal-clean-room-462-refusal" "Replay" "F4-DCR-462" "G-DATA-CONF" 7 "FQUARRY-REF-462" "$(sha256_file "$OUT_DIR/fixtures/deal_clean_room_462.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/deal_clean_room_462.json" --json

run_fquarry_step "twin-calibration-460-refusal" "Replay" "F4-TWIN-460" "G-DATA-CONF" 7 "FQUARRY-REF-460" "$(sha256_file "$OUT_DIR/fixtures/twin_cal_460.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/twin_cal_460.json" --json

# Step 18: Pre-built concurrent disclosure-history race binary (10 trials, ZERO cargo test!).
t0="$(now_ms)"
"$RACE_BIN" --mode race >"$OUT_DIR/race.json" 2>"$OUT_DIR/race.err"
t1="$(now_ms)"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["trials"]==10 and d["all_trials_exact_one_admitted_one_refused_252"] is True' "$OUT_DIR/race.json"
log_step "race" "Sim" "F4-CONF-RACE" "G-DATA-CONF" 0 "" "disclosure_race_runner --mode race" "$OUT_DIR/race.json" "$(sha256_file "$OUT_DIR/race.json")" 0 "$((t1 - t0))"

# Step 19: Build real Ed25519-signed VerifyBundle + TrustRoot for ExternalBinary independent rerun.
t0="$(now_ms)"
RUNNER_COPY="$OUT_DIR/bundle/disclosure_race_runner"
install -m 0755 "$RACE_BIN" "$RUNNER_COPY"
RUNNER_ABS="$(cd "$OUT_DIR/bundle" && pwd)/disclosure_race_runner"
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
sources_digest = blake3_hex(open(os.path.join(repo_root, "registries", "sources.toml"), "rb").read())
mirror_digest = blake3_hex(open(os.path.join(repo_root, "registries", "m0_week1_mirror.toml"), "rb").read())

prod_seed = bytes([0x31] * 32)
wit_seed = bytes([0x42] * 32)
prod_pk, _ = ed25519_sign(prod_seed, b"")
wit_pk, _ = ed25519_sign(wit_seed, b"")

toolchain = {"channel": "stable", "digest": blake3_hex(b"rust-toolchain:stable:m0")}
manifest = {
    "source_tree": blake3_hex(b"bd019-02-clean-tree"),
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

step_specs = [("data-contract-controls", "Replay"), ("disclosure-race-10-trials", "Sim")]
cut = "cut.m0.bd019_02.v1"
roster = {
    "schema": "fquarry.step_roster.v1",
    "roster_id": "bd-019.02.verify.v1",
    "steps": [{"step": s, "world": w, "required_detail_fields": ["cut"]} for s, w in step_specs],
}
roster_digest = blake3_hex(jcs(roster))
stage_body = {
    "gate": "GATE-DATA-01",
    "scope": "bd-019.02-data-contract-m0",
    "determinism_class": "BitwisePortable",
    "operating_characteristic": {
        "Deterministic": {"expected_roster": roster_digest, "mutated_controls": blake3_hex(b"bd019-02-controls")}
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
    "trust_root_id": "bd-019-02-e2e-trust-root",
    "verifier_principal": "fquarry-verifier-bd019-02",
    "external_provenance": None,
    "trusted_principals": [{"principal": "fquarry-producer-bd019-02", "key_id": "prod-01902-1", "algorithm": "ed25519", "public_key_hex": prod_pk}],
    "trusted_witness_keys": [{"principal": "fquarry-witness-bd019-02", "key_id": "wit-01902-1", "algorithm": "ed25519", "public_key_hex": wit_pk}],
    "stages": [stage],
}
with open(os.path.join(bdir, "trust_root.json"), "wb") as f:
    f.write(jcs(trust_root))

run_id = "bd-019-02-verify-run"
genesis = blake3_hex(jcs({"roster_digest": roster_digest, "run_id": run_id, "schema": "fquarry.steplog.genesis.v1"}))
inps = [
    {"name": "registries/sources.toml", "digest": sources_digest, "provenance": "sealed_generated"},
    {"name": "registries/m0_week1_mirror.toml", "digest": mirror_digest, "provenance": "sealed_generated"},
]
inps_d = blake3_hex(jcs(inps))

def make_bundle(outs):
    prev = genesis
    steps = []
    for idx, (s, w) in enumerate(step_specs):
        rec = {
            "run_id": run_id, "step": s, "world": w, "command": "disclosure_race_runner --mode verify-outputs",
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
        "witness_principal": "fquarry-witness-bd019-02", "pending_needs": [], "run_id": run_id, "step_log_head": blake3_hex(jcs(steps[-1])),
    }
    b = {
        "schema": "fquarry.verify_bundle.v1", "bundle_id": "0" * 64, "gate": "GATE-DATA-01",
        "registered_stage": stage_digest, "coverage_witness": "0" * 64, "witness_payload": wit,
        "pins": {"toolchain": toolchain, "components": [{"name": "disclosure_race_runner", "commit": "72c6c58000000000000000000000000000000000", "binary_digest": runner_digest}], "unpinned": False},
        "inputs": inps, "steps": steps, "outputs": outs, "producer": "fquarry-producer-bd019-02",
        "independence": [
            {"Custody": {"principal": "fquarry-producer-bd019-02", "storage": "file:///spool/bd-019.02.json"}},
            {"Recomputation": {"pinned_inputs": inps_d}},
        ],
        "runner": runner_receipt, "clean_build_manifest": manifest, "declared_support": "local_deterministic_control",
        "argv": ["--mode", "verify-outputs"],
        "signature": {"algorithm": "ed25519", "key_id": "prod-01902-1", "signature_hex": "0" * 128},
    }
    content = {k: v for k, v in b.items() if k not in ("bundle_id", "signature", "coverage_witness", "witness_payload")}
    content["content_schema"] = "fquarry.verify_bundle.content.v1"
    wit["bundle_content_digest"] = blake3_hex(jcs(content))
    w_pre = preimage(b"fquarry.verify.coverage_witness.sig.v1", "fquarry.coverage_witness.v2", "coverage_witness_attestation_v1", wit)
    _, w_sig = ed25519_sign(wit_seed, w_pre)
    wit["signature"] = {"algorithm": "ed25519", "key_id": "wit-01902-1", "signature_hex": w_sig}
    b["coverage_witness"] = blake3_hex(jcs(wit))
    b_payload = {k: v for k, v in b.items() if k not in ("bundle_id", "signature")}
    b["bundle_id"] = blake3_hex(jcs(b_payload))
    b_body = {"bundle_id": b["bundle_id"], "gate": b["gate"], "producer": b["producer"], "registered_stage": b["registered_stage"]}
    b_pre = preimage(b"fquarry.verify.bundle.sig.v1", "fquarry.verify_bundle.v1", "verify_bundle_producer_attestation_v1", b_body)
    _, b_sig = ed25519_sign(prod_seed, b_pre)
    b["signature"] = {"algorithm": "ed25519", "key_id": "prod-01902-1", "signature_hex": b_sig}
    return b

pos = make_bundle(expected_outputs)
bad_outs = [dict(o) for o in expected_outputs]
bad_outs[0]["digest"] = blake3_hex(b"tampered-bd019-02-output")
mut = make_bundle(bad_outs)
open(os.path.join(bdir, "positive.json"), "wb").write(jcs(pos))
open(os.path.join(bdir, "mutated.json"), "wb").write(jcs(mut))
' "$REPO_ROOT" "$OUT_DIR/bundle" "$RUNNER_ABS" "$ACTUAL_HOST"
# The verifier refuses a trust root whose folder others can write (exit 7).
chmod 0700 "$OUT_DIR/bundle"
chmod 0600 "$OUT_DIR/bundle/trust_root.json"
t1="$(now_ms)"
log_step "bundle" "Replay" "F4-BUNDLE" "G-DATA-LIC" 0 "" "build-signed-verify-bundle-bd019-02" "$OUT_DIR/bundle/positive.json" "$(sha256_file "$OUT_DIR/bundle/positive.json")" 0 "$((t1 - t0))"

# Step 20: Live `fquarry-verify bundle --trust` on positive (exit 0, Pass) AND mutated (exit 8, REF-233)!
t0="$(now_ms)"
set +e
env -i "$VERIFY_BIN" bundle --trust "$OUT_DIR/bundle/trust_root.json" --json "$OUT_DIR/bundle/positive.json" >"$OUT_DIR/verify.json" 2>"$OUT_DIR/verify.err"
V_RC=$?
env -i "$VERIFY_BIN" bundle --trust "$OUT_DIR/bundle/trust_root.json" --json "$OUT_DIR/bundle/mutated.json" >"$OUT_DIR/verify_mutated.json" 2>"$OUT_DIR/verify_mutated.err"
M_RC=$?
set -e
t1="$(now_ms)"
if [[ "$M_RC" -ne 8 ]]; then
  echo "FAIL: mutated bd-019.02 VerifyBundle exited $M_RC (expected 8)" >&2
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
log_step "verify" "Replay" "F4-VERIFY" "fquarry-verify" 0 "" "fquarry-verify bundle --trust $OUT_DIR/bundle/trust_root.json --json $OUT_DIR/bundle/positive.json" "$OUT_DIR/verify.json" "$(sha256_file "$OUT_DIR/bundle/positive.json")" "$V_RC" "$((t1 - t0))"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-019.02 e2e passed: 20/20 hash-linked steps verified via live fquarry-verify ($SUMMARY_PATH)"
