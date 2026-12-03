#!/usr/bin/env bash
# BD-025 M0 milestone-bundle assembly driver script (landed in BD-068.01 before cut freeze, §46.3).
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
VERIFY_BIN="${BD025_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
MILESTONE="${BD025_MILESTONE:-M0}"
INPUT_JSON="${BD025_ASSEMBLE_INPUT:?set BD025_ASSEMBLE_INPUT to assembly input JSON}"
OUT_JSON="${BD025_MILESTONE_RECEIPT_OUT:-}"

if [[ ! -x "$VERIFY_BIN" ]]; then
  echo "missing executable $VERIFY_BIN (build fquarry-verify first)" >&2
  exit 8
fi

if [[ -n "$OUT_JSON" ]]; then
  "$VERIFY_BIN" assemble --milestone "$MILESTONE" --input "$INPUT_JSON" --out "$OUT_JSON"
else
  "$VERIFY_BIN" assemble --milestone "$MILESTONE" --input "$INPUT_JSON"
fi
