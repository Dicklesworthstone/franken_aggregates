#!/usr/bin/env bash
# DESIGN provisioning template for the Linux x86-64 separate-UID sealer layout (BD-012, ADR-SEAL-01).
#
# Creates a dedicated `fquarry-sealer` OS user and private group with ZERO shared groups
# with the agent or auditor OS users, and initializes a `0700` sealed custody directory.
# Run as root on the Linux verification runner (`rch` worker or `dsr` host; never GitHub Actions).

set -euo pipefail

SEALER_USER="${FQUARRY_SEALER_USER:-fqsealer}"
SEALER_GROUP="${FQUARRY_SEALER_GROUP:-fqsealer}"
SEALED_DIR="${FQUARRY_SEALED_DIR:-/var/lib/fquarry-sealer}"
RUNTIME_DIR="${FQUARRY_SEALER_RUN_DIR:-/run/fquarry-sealer}"

if [[ "$(id -u)" -ne 0 ]]; then
  echo "linux_provision.sh: must be run as root to provision dedicated OS principal" >&2
  exit 7
fi

if ! getent group "$SEALER_GROUP" >/dev/null 2>&1; then
  groupadd --system "$SEALER_GROUP"
fi

if ! id -u "$SEALER_USER" >/dev/null 2>&1; then
  useradd --system --gid "$SEALER_GROUP" --home-dir "$SEALED_DIR" \
    --no-create-home --shell /usr/sbin/nologin "$SEALER_USER"
fi

install -d -o "$SEALER_USER" -g "$SEALER_GROUP" -m 0700 "$SEALED_DIR"
install -d -o "$SEALER_USER" -g "$SEALER_GROUP" -m 0755 "$RUNTIME_DIR"

echo "Provisioned Linux sealer layout: user=${SEALER_USER} uid=$(id -u "$SEALER_USER") gid=$(id -g "$SEALER_USER") sealed_dir=${SEALED_DIR} (0700)"
