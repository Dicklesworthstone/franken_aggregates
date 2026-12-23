#!/usr/bin/env bash
# Puts programs of this repository into a new folder, each with its commit and digest in <name>.build.json, and prints
# the folder:  ship.sh NAME=PROGRAM...
# For a gate whose cases start `fquarry` itself: battery.sh gets the folder as BATTERY_PINS, so the verifier reruns the
# same programs, and the cases refuse any other. The folder stands next to BATTERY_OUT, where every OS user of the run
# may read; BATTERY_COMMIT names the commit. Exit 5: a program is missing, or the folder exists.
set -euo pipefail
folder="${BATTERY_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-shipped.XXXXXX")/shipped}.pins"
commit="${BATTERY_COMMIT:-$(git rev-parse HEAD)}"
mkdir -m 755 "$folder" || exit 5
for each in "$@"; do
  name="${each%%=*}" program="${each#*=}"
  [[ -x "$program" ]] || { echo "ship: no $program" >&2; exit 5; }
  install -m 755 "$program" "$folder/$name"
  python3 -I -c 'import hashlib, json, sys
folder, name, commit = sys.argv[1:]
digest = hashlib.sha256(open(f"{folder}/{name}", "rb").read()).hexdigest()
record = {"component": name, "commit": commit, "program_sha256": digest}
json.dump(record, open(f"{folder}/{name}.build.json", "x"))' "$folder" "$name" "$commit"
  chmod 644 "$folder/$name.build.json"
done
echo "$folder"
