#!/usr/bin/env bash
# BD-024 — Parent integration script running BD-024.01 (GATE-SURF-02),
# BD-024.02 (M0 domain read routes), and BD-024.03 (GATE-SURF-01) against ONE
# shipped `fquarry` binary digest and ONE registry digest through BD-017 logs.
#
# Producer self-check only (PassSelfVerified). Independent fquarry-verify
# GateVerdict::Pass stage receipts remain pending separate-principal rerun.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT_DIR"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
XTASK_BIN="${BD024_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD024_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"

RUN_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd024.XXXXXX")"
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

T0="$(python3 "$UTIL" now_ms)"
cargo build -j 1 -p xtask --bin xtask -p fquarry-cli --bin fquarry
T1="$(python3 "$UTIL" now_ms)"
DUR_BUILD=$((T1 - T0)); (( DUR_BUILD < 1 )) && DUR_BUILD=1

LOG_FILE="$RUN_DIR/bd-024.jsonl"
ROSTER_FILE="$RUN_DIR/bd-024.roster.json"
RUN_ID="run-bd-024-m0-parent-v1"

STEPS=(
  "build"
  "surf-02"
  "domain-routes"
  "surf-01"
  "bundle-surf-01"
  "bundle-surf-02"
  "self-verify"
)

python3 - "$ROSTER_FILE" "${STEPS[@]}" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
steps = [{"step": s} for s in sys.argv[2:]]
roster = {"roster_id": "roster-bd-024-m0-parent-v1", "schema": "fquarry.step_roster.v1", "steps": steps}
out.write_text(json.dumps(roster, sort_keys=True, separators=(",", ":")))
PY

"$XTASK_BIN" e2e-log begin --log "$LOG_FILE" --roster "$ROSTER_FILE" --run-id "$RUN_ID" >/dev/null

# Step 1: record single binary & registry digest once.
"$FQUARRY_BIN" capabilities --json > "$RUN_DIR/build_capabilities.json"
INPUTS_DIGEST="$(python3 "$UTIL" sha256 "$FQUARRY_BIN" registries/verbs.toml registries/refusals.toml registries/scope.toml)"

rec() {
  local step="$1" world="$2" cmd="$3" dur="$4" out_file="$5"
  local od
  od="$(python3 "$UTIL" sha256 "$out_file")"
  "$XTASK_BIN" e2e-log step \
    --log "$LOG_FILE" \
    --roster "$ROSTER_FILE" \
    --run-id "$RUN_ID" \
    --step "$step" \
    --world "$world" \
    --command "$cmd" \
    --exit-code 0 \
    --duration-ms "$dur" \
    --detail-json "{\"inputs_digest\":\"$INPUTS_DIGEST\",\"output_digest\":\"$od\",\"verifier_receipt_id\":\"pending:self-verified\"}" >/dev/null
}

rec "build" "Replay" "cargo build -j 1 -p fquarry-cli --bin fquarry" "$DUR_BUILD" "$RUN_DIR/build_capabilities.json"

# Steps 2-4: execute all three split children against the exact same `fquarry` binary.
T0="$(python3 "$UTIL" now_ms)"
BD024_01_XTASK_BIN="$XTASK_BIN" BD024_01_FQUARRY_BIN="$FQUARRY_BIN" \
  bash tests/e2e/bd-024.01.sh > "$RUN_DIR/surf02.json"
T1="$(python3 "$UTIL" now_ms)"
D=$((T1 - T0)); (( D < 1 )) && D=1
rec "surf-02" "Sim" "bash tests/e2e/bd-024.01.sh" "$D" "$RUN_DIR/surf02.json"

T0="$(python3 "$UTIL" now_ms)"
BD024_02_XTASK_BIN="$XTASK_BIN" BD024_02_FQUARRY_BIN="$FQUARRY_BIN" \
  bash tests/e2e/bd-024.02.sh > "$RUN_DIR/domain_routes.json"
T1="$(python3 "$UTIL" now_ms)"
D=$((T1 - T0)); (( D < 1 )) && D=1
rec "domain-routes" "Sim" "bash tests/e2e/bd-024.02.sh" "$D" "$RUN_DIR/domain_routes.json"

T0="$(python3 "$UTIL" now_ms)"
BD024_03_XTASK_BIN="$XTASK_BIN" BD024_03_FQUARRY_BIN="$FQUARRY_BIN" \
  bash tests/e2e/bd-024.03.sh > "$RUN_DIR/surf01.json"
T1="$(python3 "$UTIL" now_ms)"
D=$((T1 - T0)); (( D < 1 )) && D=1
rec "surf-01" "Replay" "bash tests/e2e/bd-024.03.sh" "$D" "$RUN_DIR/surf01.json"

# Steps 5-6: assemble self-verified stage summaries binding child JSON digests.
D_S02="$(python3 "$UTIL" sha256 "$RUN_DIR/surf02.json")"
D_DOM="$(python3 "$UTIL" sha256 "$RUN_DIR/domain_routes.json")"
D_S01="$(python3 "$UTIL" sha256 "$RUN_DIR/surf01.json")"

printf '{"gate":"GATE-SURF-01","stage":"M0","verdict":"PassSelfVerified","inputs_digest":"%s","child_digests":{"domain-routes":"%s","surf-01":"%s"}}\n' "$INPUTS_DIGEST" "$D_DOM" "$D_S01" > "$RUN_DIR/bundle_surf_01.json"
rec "bundle-surf-01" "Replay" "assemble GATE-SURF-01 M0 stage summary" 1 "$RUN_DIR/bundle_surf_01.json"

printf '{"gate":"GATE-SURF-02","stage":"M0","verdict":"PassSelfVerified","inputs_digest":"%s","child_digests":{"surf-02":"%s"}}\n' "$INPUTS_DIGEST" "$D_S02" > "$RUN_DIR/bundle_surf_02.json"
rec "bundle-surf-02" "Replay" "assemble GATE-SURF-02 M0 stage summary" 1 "$RUN_DIR/bundle_surf_02.json"

# Step 7: run `xtask registry-check` & verify BD-017 step-log chain integrity.
T0="$(python3 "$UTIL" now_ms)"
"$XTASK_BIN" registry-check > "$RUN_DIR/registry_check.out"
T1="$(python3 "$UTIL" now_ms)"
D=$((T1 - T0)); (( D < 1 )) && D=1
rec "self-verify" "Replay" "xtask registry-check && xtask e2e-log check" "$D" "$RUN_DIR/registry_check.out"

"$XTASK_BIN" e2e-log check "$LOG_FILE" --roster "$ROSTER_FILE" >/dev/null

# Tamper controls: missing, reordered, duplicate -> exit 8.
head -n 6 "$LOG_FILE" > "$RUN_DIR/missing.jsonl"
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

printf '{"status":"PassSelfVerified","bead":"BD-024","gates":["GATE-SURF-01","GATE-SURF-02"],"steps_logged":7,"inputs_digest":"%s","tamper_controls":"all_3_rejected_exit_8"}\n' "$INPUTS_DIGEST"
