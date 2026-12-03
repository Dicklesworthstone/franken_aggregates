#!/usr/bin/env bash
# BD-068 M0 whole-milestone collection driver script (landed in BD-068.01 before cut freeze, §46.3).
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
VERIFY_BIN="${BD068_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"
MILESTONE="${BD068_MILESTONE:-M0}"
INPUT_JSON="${BD068_COLLECT_INPUT:?set BD068_COLLECT_INPUT to collection input JSON}"
OUT_JSON="${BD068_COLLECTION_RECEIPT_OUT:-}"

if [[ ! -x "$VERIFY_BIN" ]]; then
  echo "missing executable $VERIFY_BIN (build fquarry-verify first)" >&2
  exit 8
fi

if [[ -n "$OUT_JSON" ]]; then
  "$VERIFY_BIN" collect --milestone "$MILESTONE" --input "$INPUT_JSON" --out "$OUT_JSON"
else
  "$VERIFY_BIN" collect --milestone "$MILESTONE" --input "$INPUT_JSON"
fi
