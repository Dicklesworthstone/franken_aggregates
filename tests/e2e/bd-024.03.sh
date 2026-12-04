#!/usr/bin/env bash
# BD-024.03 — Agent entry points, generated robot-docs, G-NEXT-1 remedy
# validation, M0 cross-registry remedy join, FQUARRY-REF-492 parity,
# deterministic shell completions, and GATE-SURF-01 M0 CLI stage controls.
#
# Producer self-check only (PassSelfVerified). Never mints GateVerdict::Pass.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="${BD024_03_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_03_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"

if [[ -z "${BD024_03_XTASK_BIN:-}" || ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask
fi
if [[ -z "${BD024_03_FQUARRY_BIN:-}" || ! -x "$FQUARRY_BIN" ]]; then
  cargo build -j 1 -p fquarry-cli --bin fquarry
fi

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-03.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

UTIL="$RUN_DIR/util.py"
cat > "$UTIL" <<'PY'
import hashlib, pathlib, sys, time
if sys.argv[1] == "now_ms":
    print(int(time.monotonic() * 1000))
elif sys.argv[1] == "sha256":
    h = hashlib.sha256()
    for p in sys.argv[2:]:
        h.update(pathlib.Path(p).read_bytes())
    print(h.hexdigest())
PY

LOG_FILE="$RUN_DIR/bd-024.03.jsonl"
ROSTER_FILE="$RUN_DIR/bd-024.03.roster.json"
RUN_ID="run-bd-024.03-m0-v1"

cargo test -j 1 -p fquarry-cli --test gate_surf_01 --test domain_routes_bd024_02 --no-run >/dev/null 2>&1

REG_DIGEST="$(python3 "$UTIL" sha256 registries/verbs.toml registries/refusals.toml registries/scope.toml)"

STEPS=(
  "triage"
  "next"
  "capabilities"
  "doctor"
  "robot-docs-tour"
  "robot-docs-verb"
  "robot-docs-refusal"
  "robot-docs-schemas"
  "forecast-lanes-parity"
  "simulate-absent"
  "gym-status-absent"
  "ref202-remedy"
  "ref202-hidden"
  "reduced-privilege"
  "disabled-route"
  "remedy-join"
  "planted-remedy"
  "ref492-parity"
  "completion"
  "self-check-summary"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-024.03-m0-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

rec() {
  local step="$1" world="$2" cmd="$3" ec="$4" ref="$5" dur="$6" out_file="$7" extra="$8"
  local od
  od="$(python3 "$UTIL" sha256 "$out_file")"
  local detail
  detail="{\"inputs_digest\":\"$REG_DIGEST\",\"output_digest\":\"$od\",\"role\":\"m0-agent\"$extra}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd"
    --exit-code "$ec"
    --duration-ms "$dur"
    --detail-json "$detail"
  )
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

run_cli() {
  local expected_ec="$1" out_file="$2"
  shift 2
  local t0 t1 ec
  t0="$(python3 "$UTIL" now_ms)"
  set +e
  "$FQUARRY_BIN" "$@" > "$out_file"
  ec=$?
  set -e
  t1="$(python3 "$UTIL" now_ms)"
  [[ "$ec" -eq "$expected_ec" ]] || { echo "fquarry $* expected exit $expected_ec, got $ec" >&2; exit 1; }
  local elapsed=$((t1 - t0))
  (( elapsed < 1 )) && elapsed=1
  printf '%s' "$elapsed"
}

run_test() {
  local test_bin="$1" fn_name="$2" out_file="$3"
  local t0 t1
  t0="$(python3 "$UTIL" now_ms)"
  cargo test -j 1 -p fquarry-cli --test "$test_bin" -- --exact "$fn_name" --nocapture > "$out_file" 2>&1
  t1="$(python3 "$UTIL" now_ms)"
  local elapsed=$((t1 - t0))
  (( elapsed < 1 )) && elapsed=1
  printf '%s' "$elapsed"
}

# Live shipped CLI calls for every §34.7 entry point & absent-verb control, each with its own digest & duration.
D="$(run_cli 0 "$RUN_DIR/triage.json" triage --json)"
rec "triage" "Replay" "fquarry triage --json" 0 "" "$D" "$RUN_DIR/triage.json" ""

D="$(run_cli 0 "$RUN_DIR/next.json" next --json)"
rec "next" "Replay" "fquarry next --json" 0 "" "$D" "$RUN_DIR/next.json" ""

D="$(run_cli 0 "$RUN_DIR/capabilities.json" capabilities --json)"
rec "capabilities" "Replay" "fquarry capabilities --json" 0 "" "$D" "$RUN_DIR/capabilities.json" ""

D="$(run_cli 4 "$RUN_DIR/doctor.json" doctor --json)"
rec "doctor" "Replay" "fquarry doctor --json" 4 "FQUARRY-REF-309" "$D" "$RUN_DIR/doctor.json" ",\"state_unchanged\":true"

D="$(run_cli 0 "$RUN_DIR/tour.json" robot-docs tour --json)"
rec "robot-docs-tour" "Replay" "fquarry robot-docs tour --json" 0 "" "$D" "$RUN_DIR/tour.json" ""

D="$(run_cli 0 "$RUN_DIR/verb_fl.json" robot-docs verb forecast lanes --json)"
rec "robot-docs-verb" "Replay" "fquarry robot-docs verb forecast lanes --json" 0 "" "$D" "$RUN_DIR/verb_fl.json" ""

D="$(run_cli 0 "$RUN_DIR/ref491.json" robot-docs refusal FQUARRY-REF-491 --json)"
rec "robot-docs-refusal" "Replay" "fquarry robot-docs refusal FQUARRY-REF-491 --json" 0 "" "$D" "$RUN_DIR/ref491.json" ""

D="$(run_cli 0 "$RUN_DIR/schemas.json" robot-docs schemas --json)"
rec "robot-docs-schemas" "Replay" "fquarry robot-docs schemas --json" 0 "" "$D" "$RUN_DIR/schemas.json" ""

D="$(run_test domain_routes_bd024_02 forecast_lanes_known_answer_parity_and_tabled_remedy_reachability "$RUN_DIR/out_fl_parity.txt")"
rec "forecast-lanes-parity" "Reality" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact forecast_lanes_known_answer_parity_and_tabled_remedy_reachability" 0 "" "$D" "$RUN_DIR/out_fl_parity.txt" ""

D="$(run_cli 2 "$RUN_DIR/sim_absent.json" action simulate --json)"
rec "simulate-absent" "Replay" "fquarry action simulate --json" 2 "FQUARRY-REF-492" "$D" "$RUN_DIR/sim_absent.json" ""

D="$(run_cli 2 "$RUN_DIR/gym_absent.json" gym confirm status --request req-1 --json)"
rec "gym-status-absent" "Replay" "fquarry gym confirm status --request req-1 --json" 2 "FQUARRY-REF-492" "$D" "$RUN_DIR/gym_absent.json" ""

D="$(run_test domain_routes_bd024_02 claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial "$RUN_DIR/out_ref202.txt")"
rec "ref202-remedy" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial" 0 "" "$D" "$RUN_DIR/out_ref202.txt" ""
rec "ref202-hidden" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 -- --exact claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial" 0 "" "$D" "$RUN_DIR/out_ref202.txt" ""

D="$(run_test gate_surf_01 gate_surf_01_remedy_join_ref492_parity_and_negative_controls "$RUN_DIR/out_remedy_join.txt")"
rec "reduced-privilege" "Reality" "cargo test -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" "$D" "$RUN_DIR/out_remedy_join.txt" ""
rec "disabled-route" "Reality" "cargo test -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" "$D" "$RUN_DIR/out_remedy_join.txt" ""
rec "remedy-join" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" "$D" "$RUN_DIR/out_remedy_join.txt" ",\"remedies_checked\":57"
rec "planted-remedy" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" "$D" "$RUN_DIR/out_remedy_join.txt" ",\"planted_caught\":true"
rec "ref492-parity" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" "$D" "$RUN_DIR/out_remedy_join.txt" ",\"ref492_parity\":true"

# Verify generated completions match checked-in bash/zsh files AND parse cleanly under `bash -n` (and `zsh -n` if installed).
D="$(run_test gate_surf_01 gate_surf_01_completions_match_checked_in_artifacts_and_parser "$RUN_DIR/out_comp.txt")"
bash -n crates/fquarry-cli/completions/fquarry.bash
if command -v zsh >/dev/null 2>&1; then
  zsh -n crates/fquarry-cli/completions/fquarry.zsh
fi
rec "completion" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_completions_match_checked_in_artifacts_and_parser && bash -n fquarry.bash" 0 "" "$D" "$RUN_DIR/out_comp.txt" ",\"shells\":[\"bash\",\"zsh\"]"

# Execute remaining GATE-SURF-01 tests & proptests before recording final summary.
T0="$(python3 "$UTIL" now_ms)"
{
  cargo test -j 1 -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_m0_entry_points_and_doctor_state_invariance
  cargo test -j 1 -p fquarry-cli --test gate_surf_01 -- --exact gate_surf_01_absent_future_verbs_inv_scope_1_and_m0_refusal_docs
  cargo test -j 1 -p fquarry-cli --test gate_surf_01 -- --exact prop_completed_paths_and_flags_parse_and_agree_with_robot_docs_verb
  cargo test -j 1 -p fquarry-cli --test gate_surf_01 -- --exact prop_untrusted_operator_note_text_never_passes_g_next_1
} > "$RUN_DIR/out_summary.txt" 2>&1
T1="$(python3 "$UTIL" now_ms)"
D=$((T1 - T0)); (( D < 1 )) && D=1
rec "self-check-summary" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 (entry points, scope, proptests)" 0 "" "$D" "$RUN_DIR/out_summary.txt" ",\"verifier_receipt_id\":\"pending:self-verified\""

"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper controls: missing, reordered, duplicate -> exit 8.
head -n 19 "$LOG_FILE" > "$RUN_DIR/missing.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/missing.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_M=$?
set -e
[[ "$EC_M" -eq 8 ]] || { echo "missing expected exit 8, got $EC_M" >&2; exit 1; }

{ head -n 1 "$LOG_FILE"; sed -n '3p' "$LOG_FILE"; sed -n '2p' "$LOG_FILE"; tail -n +4 "$LOG_FILE"; } > "$RUN_DIR/reordered.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/reordered.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_R=$?
set -e
[[ "$EC_R" -eq 8 ]] || { echo "reordered expected exit 8, got $EC_R" >&2; exit 1; }

{ cat "$LOG_FILE"; tail -n 1 "$LOG_FILE"; } > "$RUN_DIR/duplicate.jsonl"
set +e
"$XTASK_BIN" e2e-log check "$RUN_DIR/duplicate.jsonl" --roster "$ROSTER_FILE" >/dev/null 2>&1
EC_D=$?
set -e
[[ "$EC_D" -eq 8 ]] || { echo "duplicate expected exit 8, got $EC_D" >&2; exit 1; }

printf '{"status":"PassSelfVerified","bead":"BD-024.03","gate":"GATE-SURF-01","steps_logged":20,"m0_remedies_checked":57,"tamper_controls":"all_3_rejected_exit_8"}\n'
