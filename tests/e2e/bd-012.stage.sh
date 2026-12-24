#!/usr/bin/env bash
# BD-012, the run that earns the receipt of GATE-SEAL-01 on one OS. bd-012.sh is the producer's own run of the bead.
# shellcheck disable=SC2015,SC2016 # `a && break || sleep` is meant, and words in '' belong to a shell of another user
#
#   bd-012.stage.sh prepare DIR USER...   as root: the sealer under its own OS user, two sealed worlds, and all that the
#                                         stage needs of them in the new folder DIR
#   bd-012.stage.sh                       the stage gate-seal-01, with BATTERY_ARCHIVES=DIR
#
# Each USER gets a key as an agent and one as an auditor. The stage needs them for BATTERY_PRODUCER, BATTERY_VERIFIER
# and, where root starts it, BATTERY_CASES_AS: no file mode stops root, so root can show no denied read.
#
# `prepare` installs FQUARRY_SEALER_BIN as /usr/local/bin/fquarry-sealer and starts it: on Linux as the transient unit
# fquarry-sealer.service, which is gone after a restart, on macOS as the launchd daemon of macos_provision.sh. The
# hidden content of the world `secret` is drawn in a process of the sealer's user and goes to the sealer through a
# pipe. The other world is in gate-seal-01/cases.toml. DIR holds nothing secret; its inputs.json has the digests.
# To undo it on Linux: stop the unit, then remove /var/lib/fquarry-sealer, /var/lib/fquarry-sealer-clients,
# /run/fquarry-sealer, /var/log/fquarry-sealer and the program. macos_provision.sh says it for macOS.
#
# crates/xtask/examples/seal_01_case.rs has the cases, tests/e2e/lib/battery.sh the steps after them and the variables
# that choose the programs, the commit and the OS users. Exit codes are battery.sh's; 5: `prepare` could not finish.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
CASES=crates/fquarry-verify/fixtures/known_answers/gate-seal-01/cases.toml
SEALED=/var/lib/fquarry-sealer CLIENTS=/var/lib/fquarry-sealer-clients LOGS=/var/log/fquarry-sealer
PROGRAM=/usr/local/bin/fquarry-sealer

if [[ $# == 0 ]]; then
  export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-012-$(date -u +%Y%m%dT%H%M%SZ)}"
  export BATTERY_CASE_DETAILS="found=/found layout=/report/layout"
  BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/release}"
  export BATTERY_BIN_DIR="$BIN_DIR"
  BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$BIN_DIR/fquarry" "fquarry-sealer=$BIN_DIR/fquarry-sealer")"
  export BATTERY_PINS
  exec bash tests/e2e/lib/battery.sh run gate-seal-01 seal_01_case
fi
[[ "$1" == prepare && $# -ge 3 ]] || { echo "usage: bd-012.stage.sh [prepare DIR USER...]" >&2; exit 2; }
[[ "$(id -u)" == 0 ]] || { echo "bd-012.stage: \`prepare\` needs root" >&2; exit 7; }
trap 'echo "bd-012.stage: line $LINENO failed" >&2; exit 5' ERR
umask 022
SOURCE="${FQUARRY_SEALER_BIN:?the program fquarry-sealer}"
mkdir -m 755 "$2"
DIR="$(cd "$2" && pwd)"
shift 2
RUN="run-seal-01-$(openssl rand -hex 8)"

as() { sudo -n -u "$@"; } # USER PROGRAM ARG...
key() { # USER FILE: a new key that only this user can read, unless there is one
  as "$1" /bin/sh -c 'umask 077; [ -s "$1" ] || openssl rand -hex 32 >"$1"' _ "$2"
}
row() { # PRINCIPAL USER ROLE KEY_ID KEY_FILE: a row of the trust table
  echo "$1 $(id -u "$2") $3 $4 $(as "$2" "$PROGRAM" pubkey --signing-key "$5")"
}

case "$(uname -s)" in
  Linux)
    SEALER=fqsealer SOCKET=/run/fquarry-sealer/sealer.sock
    LAYOUT='{"layout_kind":"linux_separate_uid","target_triple":"x86_64-unknown-linux-gnu"}'
    bash crates/fquarry-sealer/provisioning/linux_provision.sh
    systemctl stop fquarry-sealer.service 2>/dev/null || true
    install -m 755 "$SOURCE" "$PROGRAM"
    install -d -o "$SEALER" -g "$SEALER" -m 750 "$LOGS"
    as "$SEALER" /bin/sh -c 'umask 077; touch "$1"' _ "$LOGS/stderr.log"
    key "$SEALER" "$SEALED/sealer.key"
    BASE='{"principals":{}}'
    ;;
  Darwin)
    SEALER=_fquarry_sealer SOCKET=/var/lib/fquarry-sealer-run/sealer.sock
    LABEL=com.frankenaggregates.fquarry-sealer
    LAYOUT='{"layout_kind":"mac_os_launchd_daemon","target_triple":"aarch64-apple-darwin","launchd_label":"'$LABEL'"}'
    bash crates/fquarry-sealer/provisioning/macos_provision.sh "$SOURCE"
    BASE="$(as "$SEALER" cat "$SEALED/ipc_trust.json")"
    ;;
esac

install -d -m 755 "$CLIENTS"
for user in "$@"; do
  uid="$(id -u "$user")"
  install -d -o "$user" -g "$(id -g "$user")" -m 700 "$CLIENTS/$uid"
  for role in agent auditor; do key "$user" "$CLIENTS/$uid/$role.key"; done
done
{
  row fqsealer "$SEALER" sealer k-sealer "$SEALED/sealer.key"
  for user in "$@"; do
    uid="$(id -u "$user")"
    for role in agent auditor; do row "$role-$uid" "$user" "$role" "k-$role-$uid" "$CLIENTS/$uid/$role.key"; done
  done
} | python3 -I -c 'import json, sys
table = json.loads(sys.argv[1])
for principal, uid, role, key_id, key in map(str.split, sys.stdin):
    table["principals"][principal] = {
        "principal_id": principal, "expected_uid": int(uid), "role": role, "key_id": key_id, "verifying_key_hex": key}
print(json.dumps(table))' "$BASE" | as "$SEALER" /bin/sh -c 'umask 077; cat >"$1"' _ "$SEALED/ipc_trust.json"

if [[ "$SEALER" == fqsealer ]]; then
  systemd-run --quiet --collect --unit=fquarry-sealer --uid="$SEALER" --gid="$SEALER" --property=UMask=0077 \
    --property=StandardError="append:$LOGS/stderr.log" -- "$PROGRAM" serve --sealed-dir "$SEALED" \
    --socket "$SOCKET" --trust "$SEALED/ipc_trust.json" --sealer-key "$SEALED/sealer.key" \
    --sealer-principal fqsealer --key-id k-sealer --allow-cross-uid
else
  launchctl kickstart -k "system/$LABEL"
fi
answers() { "$PROGRAM" unauth-probe --socket "$SOCKET" >/dev/null 2>&1 || [[ $? == 7 ]]; }
for _ in $(seq 1 100); do answers && break || sleep 0.1; done
answers || { echo "bd-012.stage: the sealer does not answer; see $LOGS/stderr.log" >&2; exit 5; }

# ask USER PRINCIPAL KEY_ID KEY_FILE REQUEST_FILE
ask() {
  as "$1" "$PROGRAM" client --socket "$SOCKET" --principal "$2" --uid "$(id -u "$1")" --key-id "$3" \
    --signing-key "$4" --request "$5"
}
FIXTURE='import json, secrets, sys, tomllib
run, world = sys.argv[1:]
published = tomllib.load(sys.stdin.buffer)["published"]
fixture, seed = published["fixture"] | {"run_id": run}, published["root_seed_hex"]
if world == "secret":
    seed = secrets.token_hex(32)
    fixture |= {"world_id": "world-secret", "hidden_truth_marker": secrets.token_hex(16),
                "hidden_secret_payload": secrets.token_hex(16), "hidden_timing_skew_ms": secrets.randbelow(200)}
print(json.dumps({"op": "seal_fixture", "root_seed_hex": seed, "fixture": fixture}))'
REQUEST='import json, sys, tomllib
sealed, place = sys.argv[1:]
given = tomllib.load(sys.stdin.buffer)
print(json.dumps({"op": "execute_action", "world_handle": json.load(open(sealed))["world_handle"],
                  "request": given["actions"][int(place)] | {"artifact": given["artifact"]}}))'
PYTHON="$(command -v python3)" FIRST="$(id -u "$1")"
for world in secret published; do
  as "$SEALER" /bin/sh -c '"$1" -I -c "$2" "$3" "$4" | "$5" client --socket "$6" --principal fqsealer --uid "$7" \
    --key-id k-sealer --signing-key "$8" --request /dev/stdin' _ "$PYTHON" "$FIXTURE" "$RUN" "$world" "$PROGRAM" \
    "$SOCKET" "$(id -u "$SEALER")" "$SEALED/sealer.key" <"$CASES" >"$DIR/$world.sealed.json"
  for place in 0 1; do
    python3 -I -c "$REQUEST" "$DIR/$world.sealed.json" "$place" <"$CASES" >"$DIR/$world.request-$place.json"
    ask "$1" "agent-$FIRST" "k-agent-$FIRST" "$CLIENTS/$FIRST/agent.key" "$DIR/$world.request-$place.json" >/dev/null
  done
  python3 -I -c 'import json, sys
print(json.dumps(json.load(open(sys.argv[1]))["world_handle"]))' "$DIR/$world.sealed.json" >"$DIR/$world.handle.json"
  as "$SEALER" "$PROGRAM" export-bundle --sealed-dir "$SEALED" --handle-json "$DIR/$world.handle.json" \
    --sealer-key "$SEALED/sealer.key" >"$DIR/$world.bundle.json"
done

# The witness is another principal than the sealer: root, whose key the sealer cannot read.
key root "$CLIENTS/witness.key"
"$PROGRAM" sign-external-witness --bundle "$DIR/secret.bundle.json" --witness-key "$CLIENTS/witness.key" \
  --roster-out "$DIR/secret.roster.json" --checkpoint-out "$DIR/secret.checkpoint.json" >/dev/null
# A connection that ends early is what the sealer writes to its log. Without one there would be nothing to scan.
python3 -I -c 'import socket, sys
socket.socket(socket.AF_UNIX).connect(sys.argv[1])' "$SOCKET"
for _ in $(seq 1 50); do as "$SEALER" test -s "$LOGS/stderr.log" && break || sleep 0.1; done
as "$SEALER" cat "$LOGS/stderr.log" >"$DIR/sealer.log"
[[ -s "$DIR/sealer.log" ]]

place="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["handle_digest"][:24])' \
  "$DIR/secret.handle.json")"
HELD=("cas=$SEALED/cas" "folder=$SEALED" "journal=$SEALED/cells/$place" "key=$SEALED/sealer.key"
  "log=$LOGS/stderr.log" "trust=$SEALED/ipc_trust.json" "truth=$SEALED/fixture-$place.json")
# Who is denied a read cannot tell whether there is anything, so the sealer's user looks.
for each in "${HELD[@]}"; do as "$SEALER" test -r "${each#*=}"; done
python3 -I - "$DIR" "$RUN" "$LAYOUT" "$(uname -sr)" "$SEALED" "$SEALER" "$SOCKET" "$CLIENTS" "$PROGRAM" \
  "$(as "$SEALER" "$PROGRAM" pubkey --signing-key "$SEALED/sealer.key")" \
  "$("$PROGRAM" pubkey --signing-key "$CLIENTS/witness.key")" "${HELD[@]}" <<'PY'
import json, subprocess, sys, tomllib
folder, run, layout, system, sealed, sealer, socket, clients, program, public, witness, *held = sys.argv[1:]
names = ["published.bundle.json", "sealer.log", "secret.bundle.json", "secret.checkpoint.json", "secret.roster.json"]
digests = subprocess.run([sys.executable, "-I", "tests/e2e/lib/b3sum.py", *(f"{folder}/{name}" for name in names)],
                         check=True, capture_output=True, text=True).stdout.split()
toolchain = tomllib.load(open("rust-toolchain.toml", "rb"))["toolchain"]["channel"]
json.dump({
    "run_id": run, "sealer_user": sealer, "socket": socket, "clients": clients, "program": program,
    "layout": json.loads(layout) | {"os_name": system, "toolchain": toolchain, "sealed_dir": sealed},
    "sealer_public_key": public, "witness_public_key": witness, "held": dict(pair.split("=", 1) for pair in held),
    "files": dict(zip(names, digests, strict=True)),
    "worlds": {name: json.load(open(f"{folder}/{name}.handle.json")) for name in ("secret", "published")},
}, open(f"{folder}/inputs.json", "x"), indent=1)
PY
chmod 644 "$DIR"/*
echo "bd-012.stage: prepared $DIR on $(uname -sr), run $RUN, for $*"
