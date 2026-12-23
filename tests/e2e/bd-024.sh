#!/usr/bin/env bash
# BD-024: its three children on one `fquarry` and one verb registry, and the bundles of GATE-SURF-01 and GATE-SURF-02
# submitted together. tests/e2e/lib/battery.sh describes the variables that choose the programs, the commit and the OS
# users; BATTERY_OUT is here the folder of the whole run, with one folder for each child.
#
# Steps, each run and recorded by `xtask e2e-log run` with the digest of `fquarry` at that moment:
#   build            `fquarry capabilities` names the registry that the program was built with
#   surf-02, domain-routes, surf-01   tests/e2e/bd-024.01.sh, bd-024.02.sh and bd-024.03.sh
#   bundle-surf-01, bundle-surf-02    the sealed bundles name the program and the registry of `build`
#   verify           `fquarry-verify` reruns both bundles, and the record holds its receipts
#
# Needs what the children need. Exit 0: every step matched. 8: a step differed. 5: it could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"

if [[ "${1:-}" == bundle ]]; then # FOLDER...: the bundles of these children
  exec python3 -I - "$OUT" "${@:2}" <<'PY'
import json, sys

out, *children = sys.argv[1:]
build = json.loads(open(f"{out}/smoke_log.jsonl").readline())["detail"]
program, registry = build["observation"]["input_digests"]["fquarry"], build["registry_digest"]
found = {}
for child in children:
    bundle = json.load(open(f"{out}/{child}/producer/bundle.json"))
    programs = [each["binary_digest"] for each in bundle["pins"]["components"] if each["name"] == "fquarry"]
    registries = {step["detail"].get("registry_digest", registry) for step in bundle["steps"]}
    found[child] = {"bundle_id": bundle["bundle_id"], "gate": bundle["gate"]}
    if programs != [program] or registries != {registry}:
        print(f"{child}: {programs}, {registries}; `build` had {program}, {registry}", file=sys.stderr)
        sys.exit(8)
print(json.dumps(found))
PY
elif [[ "${1:-}" == verify ]]; then
  as_verifier=()
  [[ -z "${BATTERY_VERIFIER:-}" ]] || as_verifier=(sudo -n -u "$BATTERY_VERIFIER" --)
  for child in surf-01 surf-02; do
    ${as_verifier[@]+"${as_verifier[@]}"} env -i "$BIN_DIR/fquarry-verify" bundle \
      --trust "$OUT/$child/verifier/trust.json" --source-tree "${BATTERY_TREE:-$OUT/$child/tree}" --json \
      "$OUT/$child/producer/bundle.json" >"$OUT/$child.verdict.json"
  done
  exec python3 -I -c 'import json, sys
verdicts = [json.load(open(path))["data"] for path in sys.argv[1:]]
print(json.dumps({"receipts": {each["gate"]: each["verdict"]["Pass"]["independent_rerun"] for each in verdicts}}))' \
    "$OUT/surf-01.verdict.json" "$OUT/surf-02.verdict.json"
fi

BIN_DIR="$(realpath "$BIN_DIR")" || exit 5
XTASK="$BIN_DIR/xtask" FQUARRY="$BIN_DIR/fquarry"
RUN_ID="${BATTERY_RUN_ID:-bd-024-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BATTERY_OUT:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-024.XXXXXX")/$RUN_ID}"
[[ -x "$XTASK" && -x "$FQUARRY" && ! -e "$OUT" ]] ||
  { echo "bd-024: needs $XTASK, $FQUARRY and a new folder $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
export OUT BATTERY_BIN_DIR="$BIN_DIR"
LOG="$OUT/smoke_log.jsonl" ROSTER="$OUT/roster.json"
python3 -I - "$ROSTER" <<'PY'
import json, sys
steps = ["build", "surf-02", "domain-routes", "surf-01", "bundle-surf-01", "bundle-surf-02", "verify"]
steps = [{"step": step, "world": "Replay", "required_detail_fields": ["registry_digest"]} for step in steps]
steps[-1]["required_detail_fields"].append("receipts")
json.dump({"schema": "fquarry.step_roster.v1", "roster_id": "bd-024-e2e-v2", "steps": steps}, open(sys.argv[1], "x"))
PY
"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.out" || exit 5

# step NAME [e2e-log options...] -- PROGRAM ARG...
step() {
  local name="$1" status
  shift
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Replay \
    --expect-exit 0 --input "fquarry=$FQUARRY" --stdout-file "$OUT/$name.out" --stderr-file "$OUT/$name.err" "$@")" ||
    { echo "bd-024: step $name differed: $status" >&2; tail -n 20 "$OUT/$name.err" >&2; exit 8; }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
}
step build --input verbs=registries/verbs.toml --input refusals=registries/refusals.toml \
  --detail-from-stdout registry_digest=/data/registry -- "$FQUARRY" capabilities --json
REGISTRY="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["data"]["registry"])' "$OUT/build.out")"
DETAIL=(--detail-json "{\"registry_digest\":\"$REGISTRY\"}")
child() { # STEP SCRIPT
  step "$1" "${DETAIL[@]}" -- env "BATTERY_OUT=$OUT/$1" "BATTERY_RUN_ID=$RUN_ID-$1" bash "tests/e2e/$2.sh"
}
child surf-02 bd-024.01
child domain-routes bd-024.02
child surf-01 bd-024.03
step bundle-surf-01 "${DETAIL[@]}" -- bash tests/e2e/bd-024.sh bundle domain-routes surf-01
step bundle-surf-02 "${DETAIL[@]}" -- bash tests/e2e/bd-024.sh bundle surf-02
step verify "${DETAIL[@]}" --detail-from-stdout receipts -- bash tests/e2e/bd-024.sh verify
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.out" || { cat "$OUT/check.out" >&2; exit 8; }
echo "BD-024: both stage bundles verified on one fquarry; $(cat "$OUT/verify.out"); log $LOG"
