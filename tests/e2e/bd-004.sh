#!/usr/bin/env bash
# BD-004 — GATE-CORE-01 standalone JSONL smoke runner (fquarry-core::{units,time,ids,kernelctl}).
#
# Per BD-004 AC: writes a preregistered standalone JSONL smoke log with the §40.3 fields
# (without linking the BD-017 library because BD-004 precedes BD-013/BD-017).
# Producer self-check only (PassSelfVerified). Never mints GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd004.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

LOG_FILE="$RUN_DIR/bd-004.smoke.jsonl"
RUN_ID="run-bd-004-m0-smoke-v1"
UTIL="$RUN_DIR/util.py"

cat > "$UTIL" <<'PY'
import hashlib, json, pathlib, sys, time

cmd = sys.argv[1]
if cmd == "now_ms":
    print(int(time.monotonic() * 1000))
elif cmd == "sha256":
    h = hashlib.sha256()
    for p in sys.argv[2:]:
        h.update(pathlib.Path(p).read_bytes())
    print(h.hexdigest())
elif cmd == "append":
    log_path = pathlib.Path(sys.argv[2])
    payload = json.loads(sys.argv[3])
    prev = "0" * 64
    seq = 1
    if log_path.exists():
        lines = [ln for ln in log_path.read_text(encoding="utf-8").splitlines() if ln.strip()]
        if lines:
            prev = hashlib.sha256(lines[-1].encode("utf-8")).hexdigest()
            seq = len(lines) + 1
    argv_digest = hashlib.sha256(payload["command"].encode("utf-8")).hexdigest()
    rec = {
        "schema": "fquarry.e2e_step.v1",
        "run_id": payload["run_id"],
        "seq": seq,
        "prev_record_sha256": prev,
        "step": payload["step"],
        "world": payload["world"],
        "command": payload["command"],
        "argv_digest": argv_digest,
        "exit_code": payload["exit_code"],
        "refusal_code": payload["refusal_code"],
        "duration_ms": payload["duration_ms"],
        "output_digests": [payload["output_digest"]],
        "inputs_digest": payload["inputs_digest"],
        "expected_value_digest": payload["expected_value_digest"],
        "selected_cut_ids": payload.get("selected_cut_ids", []),
    }
    line = json.dumps(rec, sort_keys=True, separators=(",", ":"))
    with log_path.open("a", encoding="utf-8") as fh:
        fh.write(line + "\n")
elif cmd == "verify":
    log_path = pathlib.Path(sys.argv[2])
    expected_steps = sys.argv[3:]
    lines = [ln for ln in log_path.read_text(encoding="utf-8").splitlines() if ln.strip()]
    assert len(lines) == len(expected_steps), f"expected {len(expected_steps)} steps, got {len(lines)}"
    prev = "0" * 64
    for i, (ln, exp) in enumerate(zip(lines, expected_steps), start=1):
        rec = json.loads(ln)
        assert rec["seq"] == i
        assert rec["prev_record_sha256"] == prev
        assert rec["step"] == exp
        prev = hashlib.sha256(ln.encode("utf-8")).hexdigest()
    print(f"verified {len(lines)} chained smoke records")
PY

# Precompile fquarry-core test binaries once (keep stderr visible on failure).
cargo test -j 1 -p fquarry-core --lib --test units --test asp_cohort --no-run >/dev/null

INPUTS_DIGEST="$(python3 "$UTIL" sha256 crates/fquarry-core/src/units.rs crates/fquarry-core/src/time.rs crates/fquarry-core/src/ids.rs crates/fquarry-core/src/kernelctl.rs)"
EXPECTED_DIGEST="$(python3 "$UTIL" sha256 crates/fquarry-core/tests/units.rs crates/fquarry-core/tests/asp_cohort.rs)"

run_and_log() {
  local step="$1" world="$2" target_flag="$3" target_name="$4" filter="$5" refusal="$6" cuts_json="$7"
  local out_file="$RUN_DIR/out_${step}.txt"
  local cmd="cargo test -j 1 -p fquarry-core ${target_flag} ${target_name} -- ${filter}"
  local t0 t1 dur od
  t0="$(python3 "$UTIL" now_ms)"
  local rc=0
  if [[ -n "$target_name" ]]; then
    cargo test -j 1 -p fquarry-core "$target_flag" "$target_name" -- "$filter" --nocapture > "$out_file" 2>&1 || rc=$?
  else
    cargo test -j 1 -p fquarry-core "$target_flag" -- "$filter" --nocapture > "$out_file" 2>&1 || rc=$?
  fi
  if [[ "$rc" -ne 0 ]]; then
    echo "BD-004 step ${step} failed (exit ${rc}):" >&2
    cat "$out_file" >&2
    exit "$rc"
  fi
  # Guard against zero-run green (filter matching 0 tests still exits 0 in cargo test).
  grep -Eq 'test result: ok\. [1-9][0-9]* passed; 0 failed' "$out_file" || {
    echo "BD-004 step ${step} ran 0 matching tests (zero-run green refused)" >&2
    cat "$out_file" >&2
    exit 8
  }
  t1="$(python3 "$UTIL" now_ms)"
  dur=$((t1 - t0)); (( dur < 1 )) && dur=1
  od="$(python3 "$UTIL" sha256 "$out_file")"
  local ref_val="null"
  if [[ -n "$refusal" ]]; then
    ref_val="\"$refusal\""
  fi
  python3 "$UTIL" append "$LOG_FILE" "{\"run_id\":\"$RUN_ID\",\"step\":\"$step\",\"world\":\"$world\",\"command\":\"$cmd\",\"exit_code\":0,\"refusal_code\":$ref_val,\"duration_ms\":$dur,\"output_digest\":\"$od\",\"inputs_digest\":\"$INPUTS_DIGEST\",\"expected_value_digest\":\"$EXPECTED_DIGEST\",\"selected_cut_ids\":$cuts_json}"
}

# Steps 1-11 per BD-004 AC:
run_and_log "moisture" "Sim" "--test" "units" "gate_core_01_moisture_and_metric_known_answers" "" "[]"
run_and_log "metric" "Sim" "--test" "units" "dry_basis_uses_water_over_dry_and_produces_the_same_pair" "" "[]"
run_and_log "asp" "Sim" "--test" "asp_cohort" "c111_asp_and_contribution_known_answers" "" "[]"
run_and_log "moisture-missing-basis" "Sim" "--test" "units" "missing_mass_axes_and_moisture_basis_refuse_102" "FQUARRY-REF-102" "[]"
run_and_log "asp-missing-basis" "Sim" "--test" "asp_cohort" "money_basis_conflicts_keep_money_refusal_and_empty_basis_is_not_invented" "FQUARRY-REF-102" "[]"
run_and_log "time-cut-dst-first" "Sim" "--lib" "" "time::tests::two_dst_occurrences_have_independently_specified_cuts_on_replay" "" "[\"synthetic-fall-back-2026:first\"]"
run_and_log "time-cut-dst-second" "Sim" "--lib" "" "time::tests::two_dst_occurrences_have_independently_specified_cuts_on_replay" "" "[\"synthetic-fall-back-2026:second\"]"
run_and_log "time-cut-late-recovery" "Sim" "--lib" "" "time::tests::late_recovery_needs_both_a_later_knowledge_cut_and_recorded_membership" "" "[\"late-recovery:prospective\",\"late-recovery:retrospective\"]"
run_and_log "time-cut-superseded-approval" "Sim" "--lib" "" "time::tests::superseded_approval_keeps_its_predecessor_queryable" "" "[\"superseded:before\",\"superseded:after\"]"
run_and_log "time-cut-second-replay" "Sim" "--lib" "" "time::tests::two_dst_occurrences_have_independently_specified_cuts_on_replay" "" "[\"synthetic-fall-back-2026:first\",\"synthetic-fall-back-2026:second\"]"
run_and_log "property-suite" "Sim" "--test" "units" "" "" "[]"

# Also run complete asp_cohort suite + core lib tests (including kernelctl + time regressions).
cargo test -j 1 -p fquarry-core --test asp_cohort >/dev/null
cargo test -j 1 -p fquarry-core --lib time::tests >/dev/null
cargo test -j 1 -p fquarry-core --lib kernelctl::tests >/dev/null

# Verify single definition of WorldRef in fquarry-core and shared ids/keys across workspace.
WORLD_DEF_COUNT="$(grep -rn 'pub enum WorldRef' crates/fquarry-core/src/ | wc -l | tr -d ' ')"
[[ "$WORLD_DEF_COUNT" -eq 1 ]] || { echo "expected exactly 1 WorldRef enum in fquarry-core, found $WORLD_DEF_COUNT" >&2; exit 8; }

python3 "$UTIL" verify "$LOG_FILE" \
  moisture metric asp moisture-missing-basis asp-missing-basis \
  time-cut-dst-first time-cut-dst-second time-cut-late-recovery \
  time-cut-superseded-approval time-cut-second-replay property-suite >/dev/null

printf '{"status":"PassSelfVerified","bead":"BD-004","gate":"GATE-CORE-01","steps_logged":11,"single_world_ref_verified":true}\n'
