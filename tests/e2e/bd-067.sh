#!/usr/bin/env bash
# BD-067 M0 scope measurement driver script (landed in BD-068.01 before cut freeze, §46.3).
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD067_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
MILESTONE="${BD067_MILESTONE:-M0}"
STAGE_REG="${BD067_STAGE_REGISTRY:-$REPO_ROOT/registries/m0_stage_keys.toml}"
RUNNER_HOST="${FQUARRY_RUNNER_HOST:-ts1}"
RUNNER_KIND="${FQUARRY_RUNNER_KIND:-rch}"

if [[ ! -x "$XTASK_BIN" ]]; then
  echo "missing executable $XTASK_BIN (build xtask first)" >&2
  exit 8
fi

# Run under a clean allowlisted build environment (INV-SCOPE-2: zero ambient CARGO_PROFILE_* / RUSTFLAGS).
env -i \
  PATH="$PATH" \
  HOME="${HOME:-/tmp}" \
  LANG="en_US.UTF-8" \
  LC_ALL="C" \
  TZ="UTC" \
  FQUARRY_RUNNER_KIND="$RUNNER_KIND" \
  FQUARRY_RUNNER_HOST="$RUNNER_HOST" \
  "$XTASK_BIN" check-allowlist --milestone "$MILESTONE" --stage-registry "$STAGE_REG" \
    --runner-kind "$RUNNER_KIND" --runner-host "$RUNNER_HOST"
