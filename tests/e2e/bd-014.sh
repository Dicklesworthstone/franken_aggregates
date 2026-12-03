#!/usr/bin/env bash
# BD-014 (GATE-VERIFY-02 stage designs, power register, tools/oc/ scripts, plan lint)
# 7-step BD-017 hash-linked e2e harness (zero heredocs, isolated python3 -I).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT_DIR="${BD014_OUT_DIR:-${TMPDIR:-/tmp}/fquarry_bd014_e2e_$$}"
mkdir -p "$OUT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD014_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
ROSTER="$REPO_ROOT/crates/fquarry-verify/tests/fixtures/bd014_roster.json"

if [[ ! -x "$XTASK_BIN" ]]; then
  echo "missing executable $XTASK_BIN (build xtask first)" >&2
  exit 8
fi

RUN_ID="${BD014_RUN_ID:-bd014-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
SUMMARY_PATH="$OUT_DIR/summary.json"

sha256_file() {
  python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$1"
}

OC_DIGEST="$(python3 -I "$REPO_ROOT/tools/oc/plan_lint.py" --plan x --designs x --power x --mor-case x --blake3-file "$REPO_ROOT/tools/oc/oc_suite.py")"
LINT_DIGEST="$(python3 -I "$REPO_ROOT/tools/oc/plan_lint.py" --plan x --designs x --power x --mor-case x --blake3-file "$REPO_ROOT/tools/oc/plan_lint.py")"
PLAN_DIGEST="$(python3 -I "$REPO_ROOT/tools/oc/plan_lint.py" --plan x --designs x --power x --mor-case x --blake3-file "$REPO_ROOT/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md")"

"$XTASK_BIN" e2e-log begin --run-id "$RUN_ID" --roster "$ROSTER" --log "$LOG_PATH" >"$OUT_DIR/begin.json" || { cat "$OUT_DIR/begin.json" >&2; exit 8; }

log_step() {
  local step="$1" cmd_str="$2" ec="$3" out_file="$4" dur="$5" scr_dig="$6" rcpt="$7"
  local out_dig out_dig_json det_json
  out_dig="$(sha256_file "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]}, sort_keys=True))' "$out_dig")"
  det_json="$(python3 -I -c 'import json,sys; print(json.dumps({"inputs_digest":sys.argv[1],"plan_digest":sys.argv[2],"receipt_id":sys.argv[3],"script_digest":sys.argv[4]}, sort_keys=True))' "$OC_DIGEST" "$PLAN_DIGEST" "$rcpt" "$scr_dig")"
  "$XTASK_BIN" e2e-log step --log "$LOG_PATH" --roster "$ROSTER" --run-id "$RUN_ID" \
    --step "$step" --world Replay --command "$cmd_str" --exit-code "$ec" \
    --duration-ms "$dur" --output-digests-json "$out_dig_json" --detail-json "$det_json" \
    >"$OUT_DIR/log_${step}.json" || { cat "$OUT_DIR/log_${step}.json" >&2; exit 8; }
}

# Step 1: run-oc-suite under python3 -I
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
python3 -I "$REPO_ROOT/tools/oc/oc_suite.py" --check >"$OUT_DIR/oc_suite.json"
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
log_step "run-oc-suite" "python3 -I tools/oc/oc_suite.py --check" 0 "$OUT_DIR/oc_suite.json" "$((t1 - t0))" "$OC_DIGEST" "self-verified-oc"

# Step 2: lint-m0-plan-cut
t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
python3 -I "$REPO_ROOT/tools/oc/plan_lint.py" \
  --plan "$REPO_ROOT/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md" \
  --designs "$REPO_ROOT/registries/stage_designs.toml" \
  --power "$REPO_ROOT/registries/power_register.toml" \
  --mor-case "$REPO_ROOT/MOR_CASE.md" \
  --repo-root "$REPO_ROOT" --milestone M0 >"$OUT_DIR/lint_m0.json"
t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
log_step "lint-m0-plan-cut" "python3 -I tools/oc/plan_lint.py --milestone M0" 0 "$OUT_DIR/lint_m0.json" "$((t1 - t0))" "$LINT_DIGEST" "self-verified-lint-m0"

# Steps 3-7: negative-control copies (each MUST exit 8!)
run_neg_copy() {
  local step="$1" mode="$2"
  local tmp_plan="$OUT_DIR/${step}_plan.md"
  local tmp_des="$OUT_DIR/${step}_designs.toml"
  local tmp_pow="$OUT_DIR/${step}_power.toml"
  local out_file="$OUT_DIR/${step}_out.json"
  python3 -I -c '
import pathlib, sys
mode, plan_src, des_src, pow_src, p_out, d_out, pw_out = sys.argv[1:]
p_txt = pathlib.Path(plan_src).read_text(encoding="utf-8")
d_txt = pathlib.Path(des_src).read_text(encoding="utf-8")
pw_txt = pathlib.Path(pow_src).read_text(encoding="utf-8")
if mode == "removed_stage":
    idx = d_txt.find("[[stages]]")
    idx2 = d_txt.find("[[stages]]", idx + 1)
    d_txt = d_txt[:idx] + d_txt[idx2:]
    p_txt = p_txt
elif mode == "unanchored_fact":
    p_txt = "FACT. Naked claim without any citation anchor.\n"
elif mode == "bad_e_id":
    p_txt = "FACT. Claim cites missing row (E000).\n"
elif mode == "undated_url":
    p_txt = "FACT. See https://example.gov/report without access date.\n"
elif mode == "bad_script_digest":
    d_txt = d_txt.replace("script_digest = \"", "script_digest = \"00", 1)
    # trim 2 chars before closing quote on that line
    lines = []
    for l in d_txt.splitlines():
        if l.startswith("script_digest = \"00"):
            l = l[:-3] + "\""
        lines.append(l)
    d_txt = "\n".join(lines) + "\n"
pathlib.Path(p_out).write_text(p_txt, encoding="utf-8")
pathlib.Path(d_out).write_text(d_txt, encoding="utf-8")
pathlib.Path(pw_out).write_text(pw_txt, encoding="utf-8")
' "$mode" "$REPO_ROOT/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md" "$REPO_ROOT/registries/stage_designs.toml" "$REPO_ROOT/registries/power_register.toml" "$tmp_plan" "$tmp_des" "$tmp_pow"

  local t0 t1 ec
  t0="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
  set +e
  if [[ "$mode" == "unanchored_fact" || "$mode" == "bad_e_id" || "$mode" == "undated_url" ]]; then
    python3 -I "$REPO_ROOT/tools/oc/plan_lint.py" --plan "$tmp_plan" --designs "$tmp_des" --power "$tmp_pow" --mor-case "$REPO_ROOT/MOR_CASE.md" --repo-root "$REPO_ROOT" --check-facts >"$out_file" 2>&1
  else
    python3 -I "$REPO_ROOT/tools/oc/plan_lint.py" --plan "$tmp_plan" --designs "$tmp_des" --power "$tmp_pow" --mor-case "$REPO_ROOT/MOR_CASE.md" --repo-root "$REPO_ROOT" --milestone M0 >"$out_file" 2>&1
  fi
  ec=$?
  set -e
  t1="$(python3 -I -c 'import time; print(int(time.time()*1000))')"
  if [[ "$ec" -ne 8 ]]; then
    echo "expected exit 8 for negative control $step, got $ec" >&2
    cat "$out_file" >&2
    exit 8
  fi
  log_step "$step" "python3 -I tools/oc/plan_lint.py ($mode)" "$ec" "$out_file" "$((t1 - t0))" "$LINT_DIGEST" "self-verified-$step"
}

run_neg_copy "neg-removed-stage-design" "removed_stage"
run_neg_copy "neg-unanchored-fact" "unanchored_fact"
run_neg_copy "neg-bad-mor-case-e-id" "bad_e_id"
run_neg_copy "neg-undated-url" "undated_url"
run_neg_copy "neg-script-digest-mismatch" "bad_script_digest"

"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER" >"$SUMMARY_PATH"
echo "BD-014 e2e passed: 7/7 hash-linked steps verified ($SUMMARY_PATH)"
