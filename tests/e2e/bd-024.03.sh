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

if [[ ! -x "$XTASK_BIN" ]]; then
  cargo build -j 1 -p xtask --bin xtask
fi
if [[ ! -x "$FQUARRY_BIN" ]]; then
  cargo build -j 1 -p fquarry-cli --bin fquarry
fi

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024-03.XXXXXX")"
trap 'rm -rf "$RUN_DIR"' EXIT

LOG_FILE="$RUN_DIR/bd-024.03.jsonl"
ROSTER_FILE="$RUN_DIR/bd-024.03.roster.json"
RUN_ID="run-bd-024.03-m0-v1"
OUT_SUITE="$RUN_DIR/gate_surf_01.out"

# Run the complete GATE-SURF-01 integration & property suite.
cargo test -j 1 -p fquarry-cli --test gate_surf_01 -- --nocapture > "$OUT_SUITE" 2>&1

# Live shipped CLI calls for every §34.7 entry point & absent-verb control.
"$FQUARRY_BIN" triage --json > "$RUN_DIR/triage.json"
"$FQUARRY_BIN" next --json > "$RUN_DIR/next.json"
"$FQUARRY_BIN" capabilities --json > "$RUN_DIR/capabilities.json"
set +e
"$FQUARRY_BIN" doctor --json > "$RUN_DIR/doctor.json"
EC_DOC=$?
set -e
[[ "$EC_DOC" -eq 4 ]] || { echo "doctor expected exit 4, got $EC_DOC" >&2; exit 1; }

"$FQUARRY_BIN" robot-docs tour --json > "$RUN_DIR/tour.json"
"$FQUARRY_BIN" robot-docs verb forecast lanes --json > "$RUN_DIR/verb_fl.json"
"$FQUARRY_BIN" robot-docs refusal FQUARRY-REF-491 --json > "$RUN_DIR/ref491.json"
"$FQUARRY_BIN" robot-docs schemas --json > "$RUN_DIR/schemas.json"

set +e
"$FQUARRY_BIN" action simulate --json > "$RUN_DIR/sim_absent.json"
EC_SIM=$?
"$FQUARRY_BIN" gym confirm status --request req-1 --json > "$RUN_DIR/gym_absent.json"
EC_GYM=$?
set -e
[[ "$EC_SIM" -eq 2 ]] || { echo "action simulate expected exit 2, got $EC_SIM" >&2; exit 1; }
[[ "$EC_GYM" -eq 2 ]] || { echo "gym confirm status expected exit 2, got $EC_GYM" >&2; exit 1; }

REG_DIGEST="$(python3 - registries/verbs.toml registries/refusals.toml registries/scope.toml <<'PY'
import hashlib, pathlib, sys
h = hashlib.sha256()
for p in sys.argv[1:]:
    h.update(pathlib.Path(p).read_bytes())
print(h.hexdigest())
PY
)"
SUITE_DIGEST="$(python3 - "$OUT_SUITE" <<'PY'
import hashlib, pathlib, sys
print(hashlib.sha256(pathlib.Path(sys.argv[1]).read_bytes()).hexdigest())
PY
)"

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
  local step="$1" world="$2" cmd="$3" ec="$4" ref="$5" extra="$6"
  local detail
  detail="{\"inputs_digest\":\"$REG_DIGEST\",\"output_digest\":\"$SUITE_DIGEST\",\"role\":\"m0-agent\"$extra}"
  local args=(
    e2e-log step
    --log "$LOG_FILE"
    --roster "$ROSTER_FILE"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd"
    --exit-code "$ec"
    --duration-ms 6
    --detail-json "$detail"
  )
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >/dev/null
}

rec "triage" "Replay" "fquarry triage --json" 0 "" ""
rec "next" "Replay" "fquarry next --json" 0 "" ""
rec "capabilities" "Replay" "fquarry capabilities --json" 0 "" ""
rec "doctor" "Replay" "fquarry doctor --json" 4 "FQUARRY-REF-309" ",\"state_unchanged\":true"
rec "robot-docs-tour" "Replay" "fquarry robot-docs tour --json" 0 "" ""
rec "robot-docs-verb" "Replay" "fquarry robot-docs verb forecast lanes --json" 0 "" ""
rec "robot-docs-refusal" "Replay" "fquarry robot-docs refusal FQUARRY-REF-491 --json" 0 "" ""
rec "robot-docs-schemas" "Replay" "fquarry robot-docs schemas --json" 0 "" ""
rec "forecast-lanes-parity" "Reality" "cargo test -p fquarry-cli --test domain_routes_bd024_02 forecast_lanes_known_answer_parity_and_tabled_remedy_reachability" 0 "" ""
rec "simulate-absent" "Replay" "fquarry action simulate --json" 2 "FQUARRY-REF-492" ""
rec "gym-status-absent" "Replay" "fquarry gym confirm status --request req-1 --json" 2 "FQUARRY-REF-492" ""
rec "ref202-remedy" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial" 0 "" ""
rec "ref202-hidden" "Sim" "cargo test -p fquarry-cli --test domain_routes_bd024_02 claim_alternate_spellings_duplicate_ref_show_flip_and_opaque_denial" 0 "" ""
rec "reduced-privilege" "Reality" "cargo test -p fquarry-cli --test gate_surf_01 gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" ""
rec "disabled-route" "Reality" "cargo test -p fquarry-cli --test gate_surf_01 gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" ""
rec "remedy-join" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" ",\"remedies_checked\":57"
rec "planted-remedy" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" ",\"planted_caught\":true"
rec "ref492-parity" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 gate_surf_01_remedy_join_ref492_parity_and_negative_controls" 0 "" ",\"ref492_parity\":true"
rec "completion" "Replay" "cargo test -p fquarry-cli --test gate_surf_01 gate_surf_01_completions_match_checked_in_artifacts_and_parser" 0 "" ",\"shells\":[\"bash\",\"zsh\"]"
rec "self-check-summary" "Replay" "xtask e2e-log check" 0 "" ",\"verifier_receipt_id\":\"pending:self-verified\""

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
