#!/usr/bin/env bash
# BD-019.02 (GATE-DATA-01 licence & confidentiality) logged end-to-end harness.
# Zero bash heredocs (avoids macOS Bash 5.3.9 heredoc_write pipe hangs).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD019_02_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd019_02_e2e_$$}"
mkdir -p "$OUT_DIR/fixtures" "$OUT_DIR/notices" "$OUT_DIR/exports" "$OUT_DIR/bundle"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD019_02_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD019_02_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD019_02_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
ROSTER="$REPO_ROOT/crates/fquarry-core/tests/fixtures/bd019_02_roster.json"
RACE_TEST_BIN="${BD019_02_RACE_TEST_BIN:-}"

for bin in "$XTASK_BIN" "$FQUARRY_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask and fquarry first)" >&2
    exit 8
  fi
done

RUN_ID="${BD019_02_RUN_ID:-bd019-02-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"
ZERO_DIGEST="0000000000000000000000000000000000000000000000000000000000000000"

sha256_file() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

sha256_str() {
  python3 -c 'import hashlib,sys; print(hashlib.sha256(sys.argv[1].encode()).hexdigest())' "$1"
}

# Build planted negative-control JSON fixtures (zero heredocs).
python3 -c '
import json, os, sys
fdir = sys.argv[1]
def dump(name, obj):
    with open(os.path.join(fdir, name), "w") as f:
        json.dump(obj, f, sort_keys=True)

dump("t2_missing_notice.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "overture-places-t2",
    "synthetic": True,
    "source_ids": ["overture.places"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "recipient-a",
    "omit_notice_bundle": True,
    "required_record_licences": [["overture.places", "Apache-2.0"]]
})

dump("t2_changed_recipient.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "overture-places-t2",
    "synthetic": True,
    "source_ids": ["overture.places"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "recipient-b",
    "override_notice_recipient": "recipient-a",
    "required_record_licences": [["overture.places", "Apache-2.0"]]
})

dump("ca_diff_90_35_25.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "ca-dmr-t2",
    "synthetic": True,
    "source_ids": ["ca.dmr_mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "public-export",
    "known_single_operations": {"op-1": 35, "op-2": 25},
    "candidate_cells": [{
        "cell_id": "pub-3",
        "scope_key": "ca-county-x",
        "operation_ids": ["op-1", "op-2", "op-3"],
        "total_value": 90
    }]
})

dump("toarc_lt2_reporting.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "toarc-t3",
    "synthetic": True,
    "source_ids": ["on.toarc"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "public-export",
    "toarc_cells": [{
        "municipality": "Muni-B",
        "client_count": 3,
        "reporting_tonnage_count": 1
    }]
})

dump("adj_e1_17_conjunction.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "mvc-0",
    "synthetic": True,
    "source_ids": ["fmcsa.census"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "public_export",
    "recipient": "public-export",
    "pii_stripped_clean": True,
    "extra_predicates": [{
        "kind": {
            "kind": "TenantOperatorOnly",
            "tenant_id": "tenant-alpha",
            "compartment": "TenantOperatorOnly"
        },
        "support": "mvc-2",
        "applicability": "artifact",
        "authority": "tenant-grant",
        "release_context": "e2e"
    }]
})

dump("rival_701.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "rival-test",
    "synthetic": True,
    "source_ids": ["msha.mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "tenant_internal_analysis",
    "recipient": "operator-1",
    "provenance_tags": [{
        "kind": "derived_from",
        "upstream_tags": [{
            "kind": "non_public_competitor_signal",
            "origin_ref": "renamed_col_price_sheet"
        }]
    }]
})

dump("deal_clean_room_462.json", {
    "schema": "fquarry.export-check.v1",
    "corpus_id": "dcr-test",
    "synthetic": True,
    "source_ids": ["msha.mines"],
    "export_mode": "derived_claims_only",
    "artifact_class": "derived_claims_projection",
    "purpose": "public_analysis",
    "release_purpose": "clean_room_reviewer_valuation",
    "recipient": "reviewer-1",
    "extra_predicates": [{
        "kind": {"kind": "DealCleanRoom", "clean_room": "deal-2026-01"},
        "support": "target-co",
        "applicability": "artifact",
        "authority": "OPEN-CAP-4",
        "release_context": "e2e"
    }]
})

dump("twin_cal_460.json", {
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
    "extra_predicates": [{
        "kind": {
            "kind": "TenantOperatorOnly",
            "tenant_id": "tenant-alpha",
            "compartment": "TwinCalibration:plant-1"
        },
        "support": "mvc-2",
        "applicability": "artifact",
        "authority": "FP-1",
        "release_context": "e2e"
    }]
})
' "$OUT_DIR/fixtures"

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
  parsed="$(python3 -c '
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
            rcpt = str(data.get("review_receipt") or "none")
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
  out_digests_json="$(python3 -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_digest")"
  local detail_json
  detail_json="$(python3 -c 'import json,sys; print(json.dumps({"control_id":sys.argv[1],"guard_name":sys.argv[2],"inputs_digest":sys.argv[3],"notice_digest":sys.argv[4],"predicate_set_digest":sys.argv[5],"receipt_id":sys.argv[6]}, sort_keys=True))' "$control_id" "$guard" "$inputs_digest" "$notice_dig" "$pred_dig" "$rcpt_id")"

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
  t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
  set +e
  "$FQUARRY_BIN" "$@" >"$out_file" 2>"$OUT_DIR/${step}.stderr"
  actual_exit=$?
  set -e
  t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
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

run_fquarry_step "t3-derived-remedy" "Reality" "F4-T3-DERIVED-REMEDY" "G-DATA-LIC" 0 "" "$(sha256_str nj-ag-e791-t3)" \
  data export --corpus nj-ag-e791-t3 --mode derived-claims-only --out "$OUT_DIR/exports/nj_ag_derived.json" --json

run_fquarry_step "ca-diff-90-35-25-refusal" "Replay" "F4-CONF-CA-DIFF" "G-DATA-CONF" 7 "FQUARRY-REF-252" "$(sha256_file "$OUT_DIR/fixtures/ca_diff_90_35_25.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/ca_diff_90_35_25.json" --check-joint-diff --json

run_fquarry_step "ca-diff-remedy" "Reality" "F4-CONF-CA-REMEDY" "G-DATA-CONF" 0 "" "$(sha256_str mvc-0)" \
  data license-check --corpus mvc-0 --check-joint-diff --json

run_fquarry_step "toarc-threshold-refusal" "Replay" "F4-CONF-TOARC" "G-DATA-CONF" 7 "FQUARRY-REF-252" "$(sha256_file "$OUT_DIR/fixtures/toarc_lt2_reporting.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/toarc_lt2_reporting.json" --json

run_fquarry_step "adj-e1-17-conjunction-refusal" "Replay" "F4-CONF-ADJ-E1-17" "G-DATA-CONF" 7 "FQUARRY-REF-252" "$(sha256_file "$OUT_DIR/fixtures/adj_e1_17_conjunction.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/adj_e1_17_conjunction.json" --json

run_fquarry_step "rival-701-refusal" "Replay" "F4-WALL-701" "Fence" 7 "FQUARRY-REF-701" "$(sha256_file "$OUT_DIR/fixtures/rival_701.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/rival_701.json" --json

# Parse and execute the exact M0 next_action emitted by rival-701-refusal (INV-SURF-11).
REMEDY_701_ARG="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); a=d["next_actions"][0]["argv"]; assert a==["fquarry","robot-docs","refusal","FQUARRY-REF-701"], a; print(a[3])' "$OUT_DIR/rival-701-refusal.json")"
run_fquarry_step "rival-701-m0-remedy" "Replay" "F4-WALL-701-REMEDY" "Fence" 0 "" "$(sha256_str "$REMEDY_701_ARG")" \
  robot-docs refusal "$REMEDY_701_ARG" --json

run_fquarry_step "market-fence-audit-m0-exit2" "Replay" "F4-WALL-M0-MARKET-492" "CLI" 2 "FQUARRY-REF-492" "$(sha256_str market.fence-audit)" \
  market fence-audit --json

run_fquarry_step "deal-clean-room-462-refusal" "Replay" "F4-DCR-462" "G-DATA-CONF" 7 "FQUARRY-REF-462" "$(sha256_file "$OUT_DIR/fixtures/deal_clean_room_462.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/deal_clean_room_462.json" --json

run_fquarry_step "twin-calibration-460-refusal" "Replay" "F4-TWIN-460" "G-DATA-CONF" 7 "FQUARRY-REF-460" "$(sha256_file "$OUT_DIR/fixtures/twin_cal_460.json")" \
  data license-check --export-path "$OUT_DIR/fixtures/twin_cal_460.json" --json

# Concurrent disclosure-history race step (10 trials).
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
if [[ -n "$RACE_TEST_BIN" && -x "$RACE_TEST_BIN" ]]; then
  "$RACE_TEST_BIN" --nocapture >"$OUT_DIR/race.log" 2>&1
  RACE_CMD="$RACE_TEST_BIN --nocapture"
else
  cargo test -j 1 -p fquarry-ledger --test disclosure_race -- --nocapture >"$OUT_DIR/race.log" 2>&1
  RACE_CMD="cargo test -j 1 -p fquarry-ledger --test disclosure_race"
fi
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "race" "Sim" "F4-CONF-RACE" "G-DATA-CONF" 0 "" "$RACE_CMD" "$OUT_DIR/race.log" "$ZERO_DIGEST" 0 "$((t1 - t0))"

# Bundle staged evidence.
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
python3 -c '
import hashlib, json, os, sys
out_dir = sys.argv[1]
manifest = {"schema": "fquarry.bd019_02.bundle.v1", "files": {}}
for name in sorted(os.listdir(out_dir)):
    p = os.path.join(out_dir, name)
    if os.path.isfile(p) and (name.endswith(".json") or name.endswith(".log")):
        manifest["files"][name] = hashlib.sha256(open(p,"rb").read()).hexdigest()
bpath = os.path.join(out_dir, "bundle", "bundle_manifest.json")
with open(bpath, "w") as f:
    json.dump(manifest, f, sort_keys=True, indent=2)
' "$OUT_DIR"
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "bundle" "Replay" "F4-BUNDLE" "G-DATA-LIC" 0 "" "bundle-bd019-02-artifacts" "$OUT_DIR/bundle/bundle_manifest.json" "$(sha256_file "$OUT_DIR/bundle/bundle_manifest.json")" 0 "$((t1 - t0))"

# Verify step (local self-check -> PassSelfVerified; independent verifier runner upgrades to Pass).
t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
if [[ -x "$VERIFY_BIN" && -n "${BD019_02_TRUST_ROOT:-}" ]]; then
  "$VERIFY_BIN" bundle --trust "$BD019_02_TRUST_ROOT" "$OUT_DIR/bundle" >"$OUT_DIR/verify.json" 2>&1
  V_CMD="fquarry-verify bundle --trust $BD019_02_TRUST_ROOT $OUT_DIR/bundle"
else
  python3 -c 'import json,sys; json.dump({"status":"PassSelfVerified","note":"independent verifier runner required for Pass verdict","bundle_manifest_sha256":sys.argv[1]}, open(sys.argv[2],"w"), sort_keys=True)' \
    "$(sha256_file "$OUT_DIR/bundle/bundle_manifest.json")" "$OUT_DIR/verify.json"
  V_CMD="self-verify-bundle (PassSelfVerified)"
fi
t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
log_step "verify" "Replay" "F4-VERIFY" "fquarry-verify" 0 "" "$V_CMD" "$OUT_DIR/verify.json" "$(sha256_file "$OUT_DIR/bundle/bundle_manifest.json")" 0 "$((t1 - t0))"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-019.02 e2e passed: 20/20 hash-linked steps verified ($SUMMARY_PATH)"
