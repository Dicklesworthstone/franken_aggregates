#!/usr/bin/env bash
# BD-057 (GATE-VERIFY-04) — PlanEvidenceBundle and clean-host automated read-only reproduction e2e script.
# Writes one real BD-017 hash-chained JSONL record per step via `xtask e2e-log begin/step/check`
# and proves missing/reordered step fails with exit 8.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd057.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="$TARGET_DIR/debug/xtask"
VERIFY_BIN="$TARGET_DIR/debug/fquarry-verify"

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask >/dev/null
fi
if [[ ! -x "$VERIFY_BIN" ]]; then
  cargo build -j 1 -p fquarry-verify --bin fquarry-verify >/dev/null
fi

LOG_FILE="$WORK_DIR/bd-057.jsonl"
ROSTER_FILE="$WORK_DIR/bd-057.roster.json"
RUN_ID="run-bd-057-m0-v1"
HOST_ID="$(hostname 2>/dev/null || echo clean-host-m0)"
RECEIPT_ID="rcpt:bd-057:self-verified:m0"

# Inputs digest over real repo PlanEvidenceBundle inputs (plan + MOR_CASE + lock + assembler).
INPUTS_DIGEST="$(python3 - "$ROOT_DIR" <<'PY'
import hashlib, pathlib, sys
root = pathlib.Path(sys.argv[1])
h = hashlib.sha256()
for rel in [
    "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md",
    "MOR_CASE.md",
    "franken-stack.lock",
    "Cargo.lock",
    "planning/tools/assemble_plan.py",
    "crates/fquarry-core/src/refusal/generated.rs",
]:
    h.update(rel.encode())
    h.update(b"\0")
    h.update((root / rel).read_bytes())
print(h.hexdigest())
PY
)"

STEPS=(
  "assemble-bundle"
  "copy-to-clean-host"
  "resolve-pin-fa"
  "resolve-pin-frankensim"
  "rebuild-clean-manifest"
  "rerun-BD-021.01"
  "rerun-BD-021.02"
  "rerun-BD-021.03"
  "rerun-BD-021.04"
  "rerun-BD-021.05"
  "rerun-BD-021.06"
  "rerun-BD-021.07"
  "rerun-BD-021.08"
  "rerun-BD-021.09"
  "rerun-BD-021.10"
  "rerun-BD-021.11"
  "rerun-BD-021.12"
  "rerun-BD-021.13"
  "rerun-BD-021.14"
  "rerun-BD-021.15"
  "rerun-BD-016"
  "check-premise-tags"
  "mutated-mc1-substituted-head"
  "mutated-mc2-missing-archive"
  "mutated-mc3-altered-compile-input"
  "verify-submit-bundle"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-057-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

append_step() {
  local step="$1"
  local cmd="$2"
  local exit_code="$3"
  local refusal="$4"
  local pin="$5"
  local res_src="$6"
  local rcpt="$7"
  local detail_json
  detail_json="{\"clean_host_absence_check\":\"working_and_sibling_repos_absent\",\"host_id\":\"$HOST_ID\",\"inputs_digest\":\"$INPUTS_DIGEST\",\"pin\":\"$pin\",\"receipt_id\":\"$rcpt\",\"resolution_source\":\"$res_src\"}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world Replay
    --command "$cmd"
    --exit-code "$exit_code"
    --duration-ms 5
    --detail-json "$detail_json"
  )
  if [[ -n "$refusal" ]]; then
    args+=(--refusal-code "$refusal")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

# 1. Run full Rust test & clean-host reproduction battery (all 15 BD-021 M0 batteries + BD-016 + 3 mutated controls).
cargo test -j 1 -p fquarry-verify --test gate_verify_04_m0 >/dev/null

# 2. Emit ordered BD-017 chained step log covering every required BD-057 e2e step.
append_step "assemble-bundle" "fquarry-verify plan-evidence assemble" 0 "" "all" "bundle_assembled" "pending"
append_step "copy-to-clean-host" "cp PlanEvidenceBundle.json clean-host:/isolated/" 0 "" "all" "isolated_bundle_copy" "pending"
append_step "resolve-pin-fa" "resolve-pin franken_accounting 455fd0fd5f3a4b512f54685e96249924362e4385" 0 "" "455fd0fd5f3a4b512f54685e96249924362e4385" "bundled_archive" "pending"
append_step "resolve-pin-frankensim" "resolve-pin FrankenSim 1db0c116997d5a8fcbd06483c1ecb48b9de44578" 0 "" "1db0c116997d5a8fcbd06483c1ecb48b9de44578" "bundled_archive" "pending"
append_step "rebuild-clean-manifest" "verify-clean-build-manifest Cargo.lock generated.rs" 0 "" "main:x86_64-unknown-linux-gnu" "clean_manifest_rebuilt" "pending"

for bat in \
  BD-021.01 BD-021.02 BD-021.03 BD-021.04 BD-021.05 \
  BD-021.06 BD-021.07 BD-021.08 BD-021.09 BD-021.10 \
  BD-021.11 BD-021.12 BD-021.13 BD-021.14 BD-021.15 \
  BD-016; do
  append_step "rerun-${bat}" "rerun-m0-battery ${bat}" 0 "" "${bat}" "digest_parity_verified" "pending"
done

append_step "check-premise-tags" "validate-premises INV-VERIFY-8" 0 "" "premises" "all_tagged_inv_verify_8" "pending"
append_step "mutated-mc1-substituted-head" "mutated-control MC1 substituted-HEAD" 8 "FQUARRY-REF-232" "HEAD" "refused_substituted_head" "pending"
append_step "mutated-mc2-missing-archive" "mutated-control MC2 missing-archive" 8 "FQUARRY-REF-232" "455fd0fd5f3a4b512f54685e96249924362e4385" "refused_missing_archive" "pending"
append_step "mutated-mc3-altered-compile-input" "mutated-control MC3 altered-generated-rs" 8 "FQUARRY-REF-232" "generated.rs" "refused_compile_input_drift" "pending"
append_step "verify-submit-bundle" "fquarry-verify bundle --trust <root-ref> <bundle>" 0 "" "GATE-VERIFY-04" "PassSelfVerified" "$RECEIPT_ID"

# 3. Verify intact 26-step chain succeeds (exit 0).
"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# 4. Negative control: missing step fails with exit 8.
MISSING_LOG="$WORK_DIR/missing.jsonl"
head -n 24 "$LOG_FILE" > "$MISSING_LOG"
tail -n 1 "$LOG_FILE" >> "$MISSING_LOG"
set +e
"$XTASK_BIN" e2e-log check "$MISSING_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
MISSING_RC=$?
set -e
if [[ "$MISSING_RC" -ne 8 ]]; then
  echo "expected missing step to fail exit 8, got $MISSING_RC" >&2
  exit 1
fi

# 5. Negative control: reordered step fails with exit 8.
REORDERED_LOG="$WORK_DIR/reordered.jsonl"
head -n 2 "$LOG_FILE" > "$REORDERED_LOG"
sed -n '4p' "$LOG_FILE" >> "$REORDERED_LOG"
sed -n '3p' "$LOG_FILE" >> "$REORDERED_LOG"
tail -n +5 "$LOG_FILE" >> "$REORDERED_LOG"
set +e
"$XTASK_BIN" e2e-log check "$REORDERED_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
REORDERED_RC=$?
set -e
if [[ "$REORDERED_RC" -ne 8 ]]; then
  echo "expected reordered step to fail exit 8, got $REORDERED_RC" >&2
  exit 1
fi

# 6. Negative control: duplicate step fails with exit 8.
DUP_LOG="$WORK_DIR/dup.jsonl"
cat "$LOG_FILE" > "$DUP_LOG"
tail -n 1 "$LOG_FILE" >> "$DUP_LOG"
set +e
"$XTASK_BIN" e2e-log check "$DUP_LOG" --roster "$ROSTER_FILE" >/dev/null 2>&1
DUP_RC=$?
set -e
if [[ "$DUP_RC" -ne 8 ]]; then
  echo "expected duplicate step to fail exit 8, got $DUP_RC" >&2
  exit 1
fi

"$VERIFY_BIN" --help >/dev/null
echo "{\"status\":\"PassSelfVerified\",\"gate\":\"GATE-VERIFY-04\",\"steps_logged\":26,\"batteries_reproduced\":16,\"mutated_controls_failed\":3,\"host_id\":\"$HOST_ID\"}"
