#!/usr/bin/env bash
# DESIGN provisioning for the macOS arm64 sealer layout (BD-012, ADR-SEAL-01): a `launchd` daemon under its own user.
#
# Usage, as root on the Mac runner: macos_provision.sh FQUARRY_SEALER_PROGRAM
#
# Creates three role accounts without a login (sealer, agent, auditor), each with its own group, a `0700` sealed
# directory, one `0600` signing key per account, the trust table, and the daemon of `macos_launchd.plist` next to this
# script. What already exists stays: a second run replaces only the program and the property list.
#
# To undo it: `launchctl bootout system/com.frankenaggregates.fquarry-sealer`, then remove the installed property list
# and program, the four directories below, and the accounts and groups with `dscl . -delete`.
set -euo pipefail

LABEL="com.frankenaggregates.fquarry-sealer"
SEALER_USER="_fquarry_sealer"
AGENT_USER="_fquarry_agent"
AUDITOR_USER="_fquarry_auditor"
SEALED_DIR="/var/lib/fquarry-sealer"
RUN_DIR="/var/lib/fquarry-sealer-run"
KEYS_DIR="/var/lib/fquarry-sealer-clients"
LOG_DIR="/var/log/fquarry-sealer"
PROGRAM="/usr/local/bin/fquarry-sealer"
PLIST="/Library/LaunchDaemons/${LABEL}.plist"
SHIPPED_PLIST="$(cd "$(dirname "$0")" && pwd)/macos_launchd.plist"

if [[ "$(uname -s)" != "Darwin" || "$(id -u)" -ne 0 ]]; then
  echo "macos_provision.sh: must be run as root on macOS" >&2
  exit 7
fi
if [[ $# -ne 1 || ! -x "$1" ]]; then
  echo "usage: macos_provision.sh FQUARRY_SEALER_PROGRAM" >&2
  exit 2
fi
if [[ ! -f "$SHIPPED_PLIST" ]]; then
  echo "macos_provision.sh: missing ${SHIPPED_PLIST}" >&2
  exit 5
fi

# The first number from 460 to 499 (role accounts, below the first login account 501) that no user and no group has.
free_id() {
  local taken id
  taken="$(dscl . -list /Users UniqueID; dscl . -list /Groups PrimaryGroupID)"
  for id in $(seq 460 499); do
    if ! awk -v id="$id" '$2 == id { found = 1 } END { exit !found }' <<< "$taken"; then
      echo "$id"
      return
    fi
  done
  echo "macos_provision.sh: no free id between 460 and 499" >&2
  exit 5
}

create_account() {
  local name="$1" id
  if id -u "$name" > /dev/null 2>&1; then
    return
  fi
  id="$(free_id)"
  dscl . -create "/Groups/${name}"
  dscl . -create "/Groups/${name}" PrimaryGroupID "$id"
  dscl . -create "/Users/${name}"
  dscl . -create "/Users/${name}" UniqueID "$id"
  dscl . -create "/Users/${name}" PrimaryGroupID "$id"
  dscl . -create "/Users/${name}" UserShell /usr/bin/false
  dscl . -create "/Users/${name}" NFSHomeDirectory /var/empty
  dscl . -create "/Users/${name}" RealName "FrankenAggregates ${name#_fquarry_}"
  dscl . -create "/Users/${name}" IsHidden 1
  dscl . -create "/Users/${name}" Password '*'
}

# A random Ed25519 key that only its own account reads; an existing key stays.
create_key() {
  sudo -n -u "$1" /bin/sh -c 'umask 077; [ -f "$1" ] || /usr/bin/openssl rand -hex 32 > "$1"' _ "$2"
}

# One entry of the trust table: PRINCIPAL ACCOUNT ROLE KEY_ID KEY_FILE.
principal() {
  local public
  public="$(sudo -n -u "$2" "$PROGRAM" pubkey --signing-key "$5")" || exit 5
  if [[ ! "$public" =~ ^[0-9a-f]{64}$ ]]; then
    echo "macos_provision.sh: no public key for $2" >&2
    exit 5
  fi
  printf '"%s":{"principal_id":"%s","expected_uid":%s,"role":"%s","key_id":"%s","verifying_key_hex":"%s"}' \
    "$1" "$1" "$(id -u "$2")" "$3" "$4" "$public"
}

for user in "$SEALER_USER" "$AGENT_USER" "$AUDITOR_USER"; do
  create_account "$user"
done

umask 022
mkdir -p /var/lib /usr/local/bin
install -d -o root -g wheel -m 0755 "$KEYS_DIR"
install -d -o "$SEALER_USER" -g "$SEALER_USER" -m 0700 "$SEALED_DIR"
install -d -o "$SEALER_USER" -g "$SEALER_USER" -m 0755 "$RUN_DIR"
install -d -o "$SEALER_USER" -g "$SEALER_USER" -m 0750 "$LOG_DIR"
install -d -o "$AGENT_USER" -g "$AGENT_USER" -m 0700 "${KEYS_DIR}/agent"
install -d -o "$AUDITOR_USER" -g "$AUDITOR_USER" -m 0700 "${KEYS_DIR}/auditor"

launchctl bootout "system/${LABEL}" 2> /dev/null || true
install -o root -g wheel -m 0755 "$1" "$PROGRAM"

create_key "$SEALER_USER" "${SEALED_DIR}/sealer.key"
create_key "$AGENT_USER" "${KEYS_DIR}/agent/agent.key"
create_key "$AUDITOR_USER" "${KEYS_DIR}/auditor/auditor.key"

SEALER_ENTRY="$(principal fqsealer "$SEALER_USER" sealer k-sealer "${SEALED_DIR}/sealer.key")"
AGENT_ENTRY="$(principal fqagent "$AGENT_USER" agent k-agent "${KEYS_DIR}/agent/agent.key")"
AUDITOR_ENTRY="$(principal fqauditor "$AUDITOR_USER" auditor k-auditor "${KEYS_DIR}/auditor/auditor.key")"
TRUST="{\"principals\":{${SEALER_ENTRY},${AGENT_ENTRY},${AUDITOR_ENTRY}}}"
sudo -n -u "$SEALER_USER" /bin/sh -c 'umask 077; printf "%s" "$2" > "$1"' _ "${SEALED_DIR}/ipc_trust.json" "$TRUST"

install -o root -g wheel -m 0644 "$SHIPPED_PLIST" "$PLIST"
launchctl bootstrap system "$PLIST"

for _ in $(seq 1 50); do
  [[ -S "${RUN_DIR}/sealer.sock" ]] && break
  sleep 0.1
done
if [[ ! -S "${RUN_DIR}/sealer.sock" ]]; then
  echo "macos_provision.sh: the daemon did not open its socket; see ${LOG_DIR}/stderr.log" >&2
  exit 5
fi
echo "Provisioned macOS sealer layout: label=${LABEL} user=${SEALER_USER} uid=$(id -u "$SEALER_USER")" \
  "agent_uid=$(id -u "$AGENT_USER") auditor_uid=$(id -u "$AUDITOR_USER") sealed_dir=${SEALED_DIR} (0700)"
