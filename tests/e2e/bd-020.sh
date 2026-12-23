#!/usr/bin/env bash
# BD-020 (fq-fys, GATE-FCST-01 Day-1 tape exact-byte import, P1 + N1-N8 controls,
# §11.6 remedies, GATE-FCST-03 DOT monitor) 9-step BD-017 hash-linked prebuilt-binary
# e2e harness.
#
# Drives ONLY prebuilt Rust binaries (`xtask`, `fquarry`, `fquarry-verify`, and
# `examples/gate_fcst_01_case`) — ZERO `cargo test` calls, ZERO hardcoded literal
# digests or placeholder receipt IDs. Runs live `fquarry-verify bundle --trust` on an
# Ed25519-signed positive bundle (`ExternalBinary` rerun -> real `rcpt:verify:<64-hex>`)
# plus 5 mutated bundles (exit 8 each) and omitted/reordered `steps.jsonl` exit-8 checks.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT" || exit 5

OUT_DIR="${BD020_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd020_e2e_$$}"
mkdir -p "$OUT_DIR" || exit 5

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD020_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD020_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD020_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
CASE_BIN="${BD020_CASE_BIN:-$TARGET_DIR/debug/examples/gate_fcst_01_case}"
ROSTER="$REPO_ROOT/crates/fquarry-ledger/tests/fixtures/bd020_roster.json"
ACTUAL_HOST="$(hostname -f 2>/dev/null || hostname)"

for bin in "$XTASK_BIN" "$FQUARRY_BIN" "$VERIFY_BIN" "$CASE_BIN"; do
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build xtask, fquarry, fquarry-verify, and example gate_fcst_01_case first)" >&2
    exit 5
  fi
done

# Ensure ExternalBinary is not group/world-writable as required by fquarry-verify.
chmod 0755 "$CASE_BIN" || true

RUN_ID="${BD020_RUN_ID:-bd020-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

WORKDIR_BASE="${CARGO_TARGET_TMPDIR:-${TMPDIR:-/tmp}}"
case "$WORKDIR_BASE" in
  "$REPO_ROOT"/*|"$REPO_ROOT") WORKDIR_BASE="/tmp" ;;
esac
mkdir -p "$WORKDIR_BASE" || exit 5
WORKDIR="$(mktemp -d "${WORKDIR_BASE}/fquarry_bd020_work_XXXXXX")" || exit 5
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
FIX_DIR="${WORKDIR}/fixtures"
BUNDLES_DIR="${WORKDIR}/bundles"
STAGING_TRUST_DIR="${WORKDIR}/staging_trust"
mkdir -p "$FIX_DIR" "$BUNDLES_DIR" "$STAGING_TRUST_DIR"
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
  VERIFIER_DIR="$(sudo -n -u "$VERIFIER_OS_USER" mktemp -d "${FQUARRY_VERIFIER_TMPDIR:-/tmp}/fquarry_bd020_ver_XXXXXX")" || exit 5
else
  VERIFIER_DIR="${WORKDIR}/verifier"
  mkdir -p "$VERIFIER_DIR"
fi
as_verifier chmod 0700 "$VERIFIER_DIR" || exit 7

now_ms() {
  python3 -I -c 'import time; print(int(time.time() * 1000))'
}

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

run_expect_exit() {
  local exp_rc="$1" out_file="$2"
  shift 2
  set +e
  "$@" >"$out_file" 2>&1
  local act_rc=$?
  set -e
  if [[ "$act_rc" -ne "$exp_rc" ]]; then
    echo "ERROR: expected exit ${exp_rc}, got ${act_rc} for command: $*" >&2
    cat "$out_file" >&2 || true
    exit 8
  fi
}

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" world="$2" ec="$3" ref_code="$4" cmd_str="$5" out_file="$6" in_dig="$7" dur="$8" rdig="$9" cdig="${10}" wid="${11}" cut="${12}" rcpt="${13}"
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True, separators=(",",":")))' "$out_dig")"
  det_json="$(python3 -I -c 'import json,sys; print(json.dumps({"commitment_digest":sys.argv[1],"evidence_cut_id":sys.argv[2],"inputs_digest":sys.argv[3],"receipt_id":sys.argv[4],"roster_digest":sys.argv[5],"witness_id":sys.argv[6]}, sort_keys=True, separators=(",",":")))' \
    "$cdig" "$cut" "$in_dig" "$rcpt" "$rdig" "$wid")"
  local args=(e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID"
    --step "$step" --world "$world" --command "$cmd_str" --exit-code "$ec"
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json")
  if [[ -n "$ref_code" ]]; then
    args+=(--refusal-code "$ref_code")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Prepare canonical BD-048 Day-1 tapes + external trust root + signed snapshots/artifacts.
PREP_JSON="$OUT_DIR/prepare.json"
"$CASE_BIN" prepare-e2e --out-dir "$FIX_DIR" >"$PREP_JSON"
IFS='|' read -r ROSTER_DIGEST PRIMARY_COMM_DIGEST P1_ART_DIGEST DOT_ART_DIGEST EXT_TRUST MAIN_TAPE <<<"$(python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))
print("|".join([d["roster_digest"], d["primary_commitment_digest"], d["p1_artifact_digest"], d["dot_artifact_digest"], d["trust_root_path"], d["main_tape_dir"]]))
' "$PREP_JSON")"
SNAP_DIR="${FIX_DIR}/snapshots"
DIST_BLS="${MAIN_TAPE}/commitments/opp.bls.wpu1321.2026-12/distribution.bin"

# Step 1: import-tape — prove untrusted `tape_dir/trust_root.json` is REFUSED without --witness-config
# (REF-308 exit 8), then import canonical BD-048 tape via live `fquarry forecast register` with external trust root!
t0="$(now_ms)"
run_expect_exit 8 "$OUT_DIR/reg_no_trust.json" env -u FQUARRY_FORECAST_WITNESS_CONFIG \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --dist "$DIST_BLS" \
  --baseline seasonal_persistence_v1 --tape-dir "$MAIN_TAPE" --json
run_expect_exit 0 "$OUT_DIR/reg_ok.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --dist "$DIST_BLS" \
  --baseline seasonal_persistence_v1 --tape-dir "$MAIN_TAPE" --witness-config "$EXT_TRUST" --json
IFS='|' read -r REG_RDIG REG_CDIG REG_WID REG_CUT REG_JHEAD <<<"$(python3 -I -c '
import json, sys
no_t = json.load(open(sys.argv[1]))
assert no_t["refusal"]["code"] == "FQUARRY-REF-308", no_t
ok = json.load(open(sys.argv[2]))["data"]
assert ok["roster_digest"] == sys.argv[3] and ok["frozen_commitment_digest"] == sys.argv[4], ok
assert len(ok["journal_head"]) == 64
print("|".join([ok["roster_digest"], ok["frozen_commitment_digest"], ok["witness_id"], ok["evidence_cut"], ok["journal_head"]]))
' "$OUT_DIR/reg_no_trust.json" "$OUT_DIR/reg_ok.json" "$ROSTER_DIGEST" "$PRIMARY_COMM_DIGEST")"
t1="$(now_ms)"
log_step "import-tape" "Reality" 0 "" \
  "fquarry forecast register (BD-048 exact-byte import + external trust-root enforcement)" \
  "$OUT_DIR/reg_ok.json" "$(sha256_file "$REPO_ROOT/registries/forecast_lanes.toml")" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$REG_JHEAD"

# Step 2: recompute-commitments — live `fquarry forecast show` (plus fail-closed without --tape-dir!)
t0="$(now_ms)"
run_expect_exit 8 "$OUT_DIR/show_no_tape.json" \
  "$FQUARRY_BIN" forecast show --opportunity DOES_NOT_EXIST --json
run_expect_exit 0 "$OUT_DIR/show_ok.json" \
  "$FQUARRY_BIN" forecast show --opportunity opp.bls.wpu1321.2026-12 --tape-dir "$MAIN_TAPE" --json
python3 -I -c '
import json, sys
bad = json.load(open(sys.argv[1]))
assert bad["refusal"]["code"] == "FQUARRY-REF-222", bad
ok = json.load(open(sys.argv[2]))["data"]
assert ok["roster_digest"] == sys.argv[3]
assert ok["registration"]["commitment"] == sys.argv[4]
assert ok["witness_editable_by_agent"] is False and ok["outcome_editable_by_agent"] is False
' "$OUT_DIR/show_no_tape.json" "$OUT_DIR/show_ok.json" "$ROSTER_DIGEST" "$PRIMARY_COMM_DIGEST"
t1="$(now_ms)"
log_step "recompute-commitments" "Replay" 0 "" \
  "fquarry forecast show (verify persisted commitment digest + fail-closed without --tape-dir)" \
  "$OUT_DIR/show_ok.json" "$REG_JHEAD" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$REG_JHEAD"

# Step 3: verify-witnesses — live `fquarry forecast register` on N1 (late), N2 (swapped inputs), N3 (wrong opp), a record
# without its Bitcoin proof, and one that states another time than the proof shows -> each REF-308 exit 8 for its own reason
t0="$(now_ms)"
run_expect_exit 8 "$OUT_DIR/n1_late.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --tape-dir "${FIX_DIR}/tape_n1_late" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/n2_inputs.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --tape-dir "${FIX_DIR}/tape_n2_inputs" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/n3_opp.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --tape-dir "${FIX_DIR}/tape_n3_opp" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/time_absent.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --tape-dir "${FIX_DIR}/tape_time_absent" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/time_early.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --tape-dir "${FIX_DIR}/tape_time_early" --witness-config "$EXT_TRUST" --json
python3 -I -c '
import json, sys
reasons = ["late intake (N1)", "commitment_digest", "commitment_digest", "absent", "the stated upper bound differs"]
for p, reason in zip(sys.argv[1:], reasons, strict=True):
    refusal = json.load(open(p))["refusal"]
    assert refusal["code"] == "FQUARRY-REF-308" and reason in refusal["why"], (p, refusal)
' "$OUT_DIR/n1_late.json" "$OUT_DIR/n2_inputs.json" "$OUT_DIR/n3_opp.json" "$OUT_DIR/time_absent.json" "$OUT_DIR/time_early.json"
t1="$(now_ms)"
log_step "verify-witnesses" "Replay" 0 "" \
  "fquarry forecast register N1 (late) + N2 (swapped inputs) + N3 (wrong opp) + no time proof + wrong stated time -> REF-308 exit 8" \
  "$OUT_DIR/n3_opp.json" "$REG_CDIG" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$REG_JHEAD"

# Step 4: roster-coverage — live `fquarry forecast due` + `forecast audit` (N4 omitted refuses REF-222 exit 8!)
t0="$(now_ms)"
run_expect_exit 0 "$OUT_DIR/due_ok.json" \
  "$FQUARRY_BIN" forecast due --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --json
run_expect_exit 8 "$OUT_DIR/audit_n4.json" \
  "$FQUARRY_BIN" forecast audit --tape-dir "${FIX_DIR}/tape_n4_omitted" --witness-config "$EXT_TRUST" --show-vintages --json
python3 -I -c '
import json, sys
due = json.load(open(sys.argv[1]))["data"]
assert due["due_count"] == 2 and due["roster_digest"] == sys.argv[3]
n4 = json.load(open(sys.argv[2]))
assert n4["refusal"]["code"] == "FQUARRY-REF-222", n4
' "$OUT_DIR/due_ok.json" "$OUT_DIR/audit_n4.json" "$ROSTER_DIGEST"
t1="$(now_ms)"
log_step "roster-coverage" "Reality" 0 "" \
  "fquarry forecast due + forecast audit N4 pre-capture omission refusal (REF-222 exit 8)" \
  "$OUT_DIR/due_ok.json" "$REG_JHEAD" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$REG_JHEAD"

# Step 5: controls-p1-n1-n8 — live `fquarry forecast resolve` on P1 (CAS-scored), duplicate resolve overwrite (exit 8),
# wrong --lane (exit 8), N5 early disclosure (exit 8), N6 wrong revision (exit 8), N7 future ancestor (exit 8),
# N8 missing first print (Unresolved, scored=false) + cannot overwrite Unresolved (exit 8), plus persisted audit!
t0="$(now_ms)"
run_expect_exit 8 "$OUT_DIR/res_wrong_lane.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-01 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_p1.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 0 "$OUT_DIR/res_p1.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot "$P1_ART_DIGEST" --snapshot-file "${SNAP_DIR}/snap_p1.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/res_p1_dup.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_p1.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/res_n5.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_n5_early.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/res_n6.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_n6_rev.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/reg_n7.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --tape-dir "${FIX_DIR}/tape_n7_ancestor" --witness-config "$EXT_TRUST" --json
run_expect_exit 0 "$OUT_DIR/res_n8.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_n8_missing.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/res_n8_overwrite.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_n8_overwrite.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 0 "$OUT_DIR/res_dot.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-04 --tape-dir "$MAIN_TAPE" --snapshot "$DOT_ART_DIGEST" --snapshot-file "${SNAP_DIR}/snap_dot.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 0 "$OUT_DIR/audit_closed.json" \
  "$FQUARRY_BIN" forecast audit --tape-dir "$MAIN_TAPE" --witness-config "$EXT_TRUST" --show-vintages --json
RES_JHEAD="$(python3 -I -c '
import json, sys
p1 = json.load(open(sys.argv[1]))["data"]
assert p1["receipt"]["scored"] is True and p1["receipt"]["abs_error_forecast_scaled"] == "50" and p1["receipt"]["abs_error_baseline_scaled"] == "200"
n8 = json.load(open(sys.argv[2]))["data"]
assert n8["receipt"]["scored"] is False and n8["receipt"]["closure"] == "unresolved"
aud = json.load(open(sys.argv[3]))["data"]
assert aud["coverage"]["closed_dispositions"] == 3 and aud["coverage"]["due_roster_rows"] == 3
assert aud["coverage"]["closed_ratio_equals_one"] is True and aud["is_original_capture"] is True
for neg in sys.argv[4:]:
    d = json.load(open(neg))
    assert d["refusal"]["code"] == "FQUARRY-REF-222", (neg, d)
print(aud["journal_head"])
' "$OUT_DIR/res_p1.json" "$OUT_DIR/res_n8.json" "$OUT_DIR/audit_closed.json" \
  "$OUT_DIR/res_wrong_lane.json" "$OUT_DIR/res_p1_dup.json" "$OUT_DIR/res_n5.json" \
  "$OUT_DIR/res_n6.json" "$OUT_DIR/reg_n7.json" "$OUT_DIR/res_n8_overwrite.json")"
t1="$(now_ms)"
log_step "controls-p1-n1-n8" "Replay" 0 "" \
  "fquarry forecast resolve P1 + N5/N6/N7/N8 + persisted append-only closure & immutability" \
  "$OUT_DIR/audit_closed.json" "$P1_ART_DIGEST" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$RES_JHEAD"

# Step 6: refusal-remedies — live `fquarry` binary proving all 4 §11.6 refusal -> remedy chains
t0="$(now_ms)"
run_expect_exit 6 "$OUT_DIR/rem_221.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.bls.wpu1321.2026-12 --dist "$DIST_BLS" --baseline wrong_baseline --tape-dir "$MAIN_TAPE" --witness-config "$EXT_TRUST" --json
run_expect_exit 8 "$OUT_DIR/rem_222.json" \
  "$FQUARRY_BIN" forecast resolve --lane RL-AGG-03 --tape-dir "$MAIN_TAPE" --snapshot-file "${SNAP_DIR}/snap_n6_rev.json" --witness-config "$EXT_TRUST" --json
run_expect_exit 4 "$OUT_DIR/rem_223.json" \
  "$FQUARRY_BIN" forecast score --lane RL-AGG-04 --tape-dir "$MAIN_TAPE" --witness-config "$EXT_TRUST" --require-promoted --json
run_expect_exit 8 "$OUT_DIR/rem_308.json" \
  "$FQUARRY_BIN" forecast register --opportunity opp.unwitnessed --json
run_expect_exit 0 "$OUT_DIR/rem_lanes.json" \
  "$FQUARRY_BIN" forecast lanes --show-power --json
run_expect_exit 0 "$OUT_DIR/rem_due.json" \
  "$FQUARRY_BIN" forecast due --lane RL-AGG-04 --json
python3 -I -c '
import json, sys
r221, r222, r223, r308 = [json.load(open(p)) for p in sys.argv[1:5]]
assert r221["refusal"]["code"] == "FQUARRY-REF-221" and r221["next_actions"][0]["argv"][1:3] == ["forecast", "show"]
assert r222["refusal"]["code"] == "FQUARRY-REF-222" and r222["next_actions"][0]["argv"][1:3] == ["forecast", "audit"]
assert r223["refusal"]["code"] == "FQUARRY-REF-223" and r223["next_actions"][0]["argv"] == ["fquarry", "forecast", "lanes", "--show-power"]
assert r308["refusal"]["code"] == "FQUARRY-REF-308" and r308["next_actions"][0]["argv"][1:3] == ["forecast", "due"]
' "$OUT_DIR/rem_221.json" "$OUT_DIR/rem_222.json" "$OUT_DIR/rem_223.json" "$OUT_DIR/rem_308.json"
t1="$(now_ms)"
log_step "refusal-remedies" "Reality" 0 "" \
  "live fquarry forecast 221(exit 6)->show, 222(exit 8)->audit, 223(exit 4)->lanes, 308(exit 8)->due" \
  "$OUT_DIR/rem_lanes.json" "$RES_JHEAD" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$RES_JHEAD"

# Step 7: dot-monitor — live `fquarry forecast score` on RL-AGG-04 & RL-AGG-03 + missing tape exit 5.
# A scored row is a raw item. Without a dependence audit it adds nothing to the effective count.
# Without the trust file a score is still served, but as recorded at import and not reverified.
t0="$(now_ms)"
run_expect_exit 5 "$OUT_DIR/score_missing_dir.json" \
  "$FQUARRY_BIN" forecast score --lane RL-AGG-04 --tape-dir /nonexistent/bd020/path --json
run_expect_exit 0 "$OUT_DIR/score_bls.json" \
  "$FQUARRY_BIN" forecast score --lane RL-AGG-03 --author bd020-forecaster --tape-dir "$MAIN_TAPE" --json
run_expect_exit 0 "$OUT_DIR/dot_monitor.json" \
  "$FQUARRY_BIN" forecast score --lane RL-AGG-04 --author bd020-forecaster --tape-dir "$MAIN_TAPE" --witness-config "$EXT_TRUST" --json
python3 -I -c '
import json, sys
bls = json.load(open(sys.argv[1]))["data"]
assert bls["scored_count"] == 1 and bls["dot_monitor"] is None
# The two BLS opportunities are different series, so their losses are never added into one number.
assert bls["score_cohort_count"] == 2 and bls["net_mae_improvement_scaled"] is None
net = {c["scope"]["series"]: (c["scored_count"], c["net_mae_improvement_scaled"]) for c in bls["score_cohorts"]}
assert net == {"WPU1321": (1, "150"), "WPU1321-N8": (0, None)}, net
assert bls["witness_verified"] is False and bls["witness_assurance"] == "RecordedAtImportNotReverified"
dot_env = json.load(open(sys.argv[2]))["data"]
d = dot_env["dot_monitor"]
assert dot_env["witness_verified"] is True and dot_env["raw_scored_items"] == 1
assert dot_env["audited_effective_items"] is None and d["audited_effective_items"] == 0
assert d["gate_id"] == "GATE-FCST-03" and d["lane"] == "RL-AGG-04"
assert d["target_effective_items"] == 341 and d["min_monthly_items_required"] == 47
assert d["first_panel_cutoff_j1"] == 80 and d["first_panel_cutoff_j2"] == 76
assert d["skill_claim_status"] == "Pending" and d["kill_rule"] == "KILL-FCST-1"
' "$OUT_DIR/score_bls.json" "$OUT_DIR/dot_monitor.json"
t1="$(now_ms)"
log_step "dot-monitor" "Reality" 0 "" \
  "fquarry forecast score --lane RL-AGG-04 --tape-dir --witness-config (GATE-FCST-03 raw_scored_items=1, audited_effective_items=0)" \
  "$OUT_DIR/dot_monitor.json" "$DOT_ART_DIGEST" "$((t1 - t0))" \
  "$REG_RDIG" "$REG_CDIG" "$REG_WID" "$REG_CUT" "$RES_JHEAD"

# Step 8: verify-bundle — emit real Ed25519-signed positive + 5 mutated bundles and run live `fquarry-verify bundle --trust`
BUNDLE_META="$OUT_DIR/bundle_meta.json"
EMIT_ARGS=(emit-bundles --out-dir "$BUNDLES_DIR" --trust-out "${STAGING_TRUST_DIR}/trust_root.json" --host "$ACTUAL_HOST" --case-bin "$CASE_BIN" --verify-bin "$VERIFY_BIN")
if [[ "$TWO_USER_MODE" == "true" ]]; then
  EMIT_ARGS+=(--two-user)
fi
"$CASE_BIN" "${EMIT_ARGS[@]}" >"$BUNDLE_META"
IFS='|' read -r STAGE_DIGEST CASE_BIN_DIGEST VERIFY_BIN_DIGEST POS_ID OMIT_ID ALT_ID POISON_ID <<<"$(python3 -I -c '
import json, sys
m = json.load(open(sys.argv[1]))
print("|".join([m["stage_digest"], m["case_bin_digest"], m["verify_bin_digest"], m["positive_bundle_id"], m["mutated_omit_id"], m["mutated_altered_id"], m["mutated_poisoned_id"]]))
' "$BUNDLE_META")"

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

t0="$(now_ms)"
set +e
VERIFY_OUT="$(run_verify "${BUNDLES_DIR}/positive.json")"
V_RC=$?
set -e
t1="$(now_ms)"
printf '%s\n' "$VERIFY_OUT" >"$OUT_DIR/verify_positive.json"
if [[ "$V_RC" -ne 0 ]]; then
  echo "ERROR: positive GATE-FCST-01 fquarry-verify bundle exited ${V_RC}, expected 0: ${VERIFY_OUT}" >&2
  exit 8
fi
RECEIPT_ID="$(python3 -I -c '
import json, sys
env = json.loads(sys.stdin.read())
v = env["data"]["verdict"]
assert "Pass" in v, f"expected Pass verdict, got {v}"
rcpt = v["Pass"]["independent_rerun"]
assert rcpt.startswith("rcpt:verify:") and len(rcpt) == len("rcpt:verify:") + 64 and not rcpt.startswith("self-verified"), f"invalid receipt_id: {rcpt}"
print(rcpt)
' <<<"$VERIFY_OUT")"

log_step "verify-bundle" "Replay" 0 "" \
  "fquarry-verify bundle --trust ${TRUST_ROOT} --json ${BUNDLES_DIR}/positive.json" \
  "$OUT_DIR/verify_positive.json" "$POS_ID" "$((t1 - t0))" \
  "$REG_RDIG" "$STAGE_DIGEST" "$REG_WID" "$REG_CUT" "$RECEIPT_ID"

# Step 9: verify-mutated-bundles — all 5 mutated bundles MUST exit 8 through `fquarry-verify bundle --trust`
t0="$(now_ms)"
for mfile in mutated_omit.json mutated_reorder.json mutated_duplicate.json mutated_altered_expected.json mutated_poisoned_input.json; do
  set +e
  M_OUT="$(run_verify "${BUNDLES_DIR}/${mfile}")"
  M_RC=$?
  set -e
  printf '%s\n' "$M_OUT" >"$OUT_DIR/verify_${mfile}"
  if [[ "$M_RC" -ne 8 ]]; then
    echo "ERROR: mutated bundle ${mfile} exited ${M_RC}, expected 8: ${M_OUT}" >&2
    exit 8
  fi
done
t1="$(now_ms)"
log_step "verify-mutated-bundles" "Replay" 8 "FQUARRY-REF-233" \
  "fquarry-verify bundle --trust (5 mutated bundles: omit, reorder, duplicate, altered-expected, poisoned-input)" \
  "$OUT_DIR/verify_mutated_omit.json" "$OMIT_ID" "$((t1 - t0))" \
  "$REG_RDIG" "$ALT_ID" "$REG_WID" "$REG_CUT" "$POISON_ID"

# Final BD-017 hash-chain + roster check
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"

# Negative controls: missing step and reordered step in steps.jsonl MUST fail `e2e-log check` with exit 8!
MISSING_LOG="$OUT_DIR/steps_missing.jsonl"
REORDERED_LOG="$OUT_DIR/steps_reordered.jsonl"
python3 -I -c '
import sys
lines = open(sys.argv[1], "r", encoding="utf-8").readlines()
assert len(lines) == 9, f"expected 9 steps, got {len(lines)}"
open(sys.argv[2], "w", encoding="utf-8").writelines(lines[:-1])
swapped = list(lines)
swapped[1], swapped[2] = swapped[2], swapped[1]
open(sys.argv[3], "w", encoding="utf-8").writelines(swapped)
' "$LOG_PATH" "$MISSING_LOG" "$REORDERED_LOG"

set +e
"$XTASK_BIN" e2e-log check --log "$MISSING_LOG" --roster "$ROSTER" >"$OUT_DIR/check_missing.json" 2>&1
rc_missing=$?
"$XTASK_BIN" e2e-log check --log "$REORDERED_LOG" --roster "$ROSTER" >"$OUT_DIR/check_reordered.json" 2>&1
rc_reordered=$?
set -e

if [[ "$rc_missing" -ne 8 ]]; then
  echo "ERROR: expected missing-step e2e-log check exit 8, got ${rc_missing}" >&2
  cat "$OUT_DIR/check_missing.json" >&2
  exit 8
fi
if [[ "$rc_reordered" -ne 8 ]]; then
  echo "ERROR: expected reordered-step e2e-log check exit 8, got ${rc_reordered}" >&2
  cat "$OUT_DIR/check_reordered.json" >&2
  exit 8
fi

echo "BD-020 GATE-FCST-01/03 E2E PASS (${CUSTODY_MODE}; host=${ACTUAL_HOST}; receipt=${RECEIPT_ID}; 9/9 hash-linked steps + 5 mutated bundles + missing/reordered step-log exit-8 controls verified; summary=${SUMMARY_PATH})"
