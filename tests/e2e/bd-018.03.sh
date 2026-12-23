#!/usr/bin/env bash
# BD-018.03: three mirror runs against a local server, the chain of their manifests, four kinds of damage to
# copies of that chain, one killed run, and the hand-over of the manifests to the witness service.
# Every step is run and recorded by `xtask e2e-log run`. A local server on 127.0.0.1 answers all requests, so
# nothing here is evidence about a public source. No independent gate Pass.
#
# Needs two built binaries:
#   cargo build -p xtask                                                     (BD01803_XTASK_BIN)
#   cargo build --manifest-path ingest/Cargo.toml -p fquarry-mirror          (BD01803_MIRROR_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
XTASK="${BD01803_XTASK_BIN:-${CARGO_TARGET_DIR:-target}/debug/xtask}"
MIRROR="${BD01803_MIRROR_BIN:-${CARGO_TARGET_DIR:-ingest/target}/debug/fquarry-mirror}"
ROSTER=ingest/crates/fquarry-mirror/tests/fixtures/bd018_03_roster.json
RUN_ID="${BD01803_RUN_ID:-bd-018.03-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01803_OUT_DIR:-out/bd-018.03/$RUN_ID}"
for binary in "$XTASK" "$MIRROR"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary; build it first (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
WORK="$(mktemp -d)" || exit 5
LOG="$OUT/smoke_log.jsonl"

# The local server. `/first` answers with a new body each time, so that every run stores new receipts.
# `/second` is gone while the file `gone` exists. `/third` never answers while `stall` exists.
python3 -I - "$WORK" >>"$OUT/server.log" 2>&1 <<'PY' &
import http.server, itertools, os, pathlib, sys, threading
work = pathlib.Path(sys.argv[1])
first = itertools.count(1)
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        status, body = 200, self.path.encode()
        if self.path == "/first":
            body = f"first {next(first)}".encode()
        elif self.path == "/second" and (work / "gone").exists():
            status = 404
        elif self.path == "/third" and (work / "stall").exists():
            (work / "stalled").write_text("asked")
            threading.Event().wait()
        self.send_response(status)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
class Server(http.server.ThreadingHTTPServer):
    daemon_threads = True
server = Server(("127.0.0.1", 0), Handler)
(work / "port.new").write_text(str(server.server_port))
os.replace(work / "port.new", work / "port")
server.serve_forever()
PY
SERVER=$!
trap 'kill "$SERVER" 2>/dev/null || true' EXIT
for _ in $(seq 1 100); do [[ -s "$WORK/port" ]] && break; sleep 0.1; done
[[ -s "$WORK/port" ]] || { echo "the local server did not start; see $OUT/server.log" >&2; exit 5; }
PORT="$(<"$WORK/port")"

SOURCES="$OUT/sources.toml"
CONFIG="$OUT/config.toml"
python3 -I - "$PORT" "$SOURCES" "$CONFIG" "$(id -un)" <<'PY'
import pathlib, sys
port, sources, config, user = sys.argv[1:]
text = '''schema_version = "FMT-DATASRC-1"
roster_id = "bd-018.03-loopback"
milestone = "M0"
frozen_at_utc = "2026-11-29T00:00:00Z"
catalog_verified_date = "2026-11-28"
'''
for name in ("first", "second", "third"):
    text += f'''
[[sources]]
source_id = "loopback.{name}"
priority_group = "loopback.group"
canonical_url = "http://127.0.0.1:{port}/{name}"
resolution_mode = "DirectAppE"
publisher = "Local fixture server"
terms_url = "http://127.0.0.1:{port}/terms"
dialect_id = "test_text_v1"
cadence = "Daily"
licence = {{ tier = "T1PublicDomain" }}
expected_status = "Live"
health_body_canary = "text_nonempty"
guard_rule = "Loopback fixture"
'''
pathlib.Path(sources).write_text(text)
pathlib.Path(config).write_text(
    f'mirror_user = "{user}"\nsec_user_agent = "loopback fixture"\nloopback_test_mode = true\ntimeout_ms = 60000\n')
PY
DIGEST="$(python3 -I -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$SOURCES")"
STORE="$OUT/mirror"
unset FQUARRY_PRINCIPAL FQUARRY_MIRROR_CONFIG

# step NAME EXPECTED_EXIT REFUSAL_CODE_OR_NONE [logger options...] -- COMMAND...
step() {
  local name="$1" expected="$2" refusal="$3" options=() status
  shift 3
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  [[ "$refusal" == NONE ]] || options+=(--expect-refusal "$refusal")
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Reality \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "sources=$SOURCES" --detail-json '{"execution_mode":"loopback_fixture_test"}' \
    ${options[@]+"${options[@]}"} -- "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected"
}
FETCH=(fetch-roster --manifest "$SOURCES" --frozen-digest "$DIGEST" --config "$CONFIG")

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
step run-1 0 NONE --detail-from-stdout run -- "$MIRROR" "${FETCH[@]}" --mirror-dir "$STORE"
# One source is gone on the second day. The run is still complete, and its manifest lists the failed attempt.
: >"$WORK/gone"
step run-2 5 FQUARRY-REF-255 --detail-from-stdout run -- "$MIRROR" "${FETCH[@]}" --mirror-dir "$STORE"
rm "$WORK/gone"
step run-3 0 NONE --detail-from-stdout run -- "$MIRROR" "${FETCH[@]}" --mirror-dir "$STORE"
step verify-chain 0 NONE --detail-from-stdout manifests --detail-from-stdout receipts --detail-from-stdout runs \
  -- "$MIRROR" verify-runs --mirror-dir "$STORE"

# Damage, each to its own copy.
for copy in deleted edited swapped; do cp -R "$STORE" "$OUT/$copy"; done
python3 -I - "$OUT" <<'PY'
import json, os, pathlib, sys
out = pathlib.Path(sys.argv[1])
def runs(copy):
    return sorted((out / copy / "runs").iterdir())
runs("deleted")[1].unlink()
receipt = json.loads((out / "run-1.json").read_bytes())["attempts"][0]["receipt_id"]
blob = out / "edited/cas/sha256" / receipt[:2] / receipt
text = blob.read_text()
assert text.count('"http_status":200') == 1
os.chmod(blob, 0o640)
blob.write_text(text.replace('"http_status":200', '"http_status":203'))
_, second, third = runs("swapped")
(second_digest, third_digest) = (path.name.split("_", 1)[1] for path in (second, third))
parked = second.rename(out / "swapped" / "parked")
third.rename(second.with_name(f"000002_{third_digest}"))
parked.rename(third.with_name(f"000003_{second_digest}"))
PY
step deleted-day 8 FQUARRY-REF-267 --detail-from-stdout message -- "$MIRROR" verify-runs --mirror-dir "$OUT/deleted"
step edited-receipt 8 FQUARRY-REF-267 --detail-from-stdout message -- "$MIRROR" verify-runs --mirror-dir "$OUT/edited"
step swapped-days 8 FQUARRY-REF-267 --detail-from-stdout message -- "$MIRROR" verify-runs --mirror-dir "$OUT/swapped"

# Kill a run while the last source keeps it waiting. By then the first two receipts are stored.
INTERRUPT='
mirror=$1; store=$2; stalled=$3; shift 3
"$mirror" "$@" --mirror-dir "$store" >/dev/null 2>&1 &
run=$!
for _ in $(seq 1 300); do [[ -s "$stalled" ]] && break; sleep 0.1; done
kill -9 "$run"
code=0; wait "$run" || code=$?
[[ "$code" == 137 ]] || { echo "the run ended with $code before it could be killed" >&2; exit 5; }
exec "$mirror" verify-runs --mirror-dir "$store"'
: >"$WORK/stall"
step interrupted-run 0 NONE --detail-from-stdout manifests --detail-from-stdout runs \
  -- bash -c "$INTERRUPT" interrupted-run "$MIRROR" "$STORE" "$WORK/stalled" "${FETCH[@]}"

# The witness side: the runs become entries of the next daily manifest. The key lives for this script only.
mkdir -m 700 "$WORK/key" "$WORK/drop" "$OUT/openings"
"$XTASK" time-witness keygen --key "$WORK/key/witness.key" --trust-root-id bd-018.03-throwaway \
  --principal bd-018.03-witness --trust-config-out "$OUT/trust.json" >"$OUT/keygen.json" || exit 5
step submit-runs 0 NONE --detail-from-stdout submitted -- "$XTASK" time-witness submit-runs \
  --runs-dir "$STORE/runs" --openings-dir "$OUT/openings" --author bd-018.03-mirror --drop-dir "$WORK/drop"
step witness-cut 0 NONE --detail-from-stdout cut -- "$XTASK" time-witness cut --state-dir "$OUT/witness" \
  --drop-dir "$WORK/drop" --day 2026-12-22 --key "$WORK/key/witness.key" --witness-config "$OUT/trust.json"
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# A second reading of the store, without the mirror's own code.
python3 -I - "$OUT" "$DIGEST" <<'PY'
import hashlib, json, pathlib, sys
out, roster_digest = pathlib.Path(sys.argv[1]), sys.argv[2]
errors = []
def require(holds, text):
    if not holds:
        errors.append(text)
def output(step):
    return json.loads((out / f"{step}.json").read_bytes())
def sha256(raw):
    return hashlib.sha256(raw).hexdigest()
def blob(digest):
    return (out / "mirror/cas/sha256" / digest[:2] / digest).read_bytes()
sources = [f"loopback.{name}" for name in ("first", "second", "third")]
files = sorted((out / "mirror/runs").iterdir())
require(len(files) == 3, f"{len(files)} manifests for three complete runs and one killed run")
previous, listed = None, set()
for number, path in enumerate(files, 1):
    raw, step = path.read_bytes(), output(f"run-{number}")
    run = json.loads(raw)
    require(path.name == f"{number:06}_{sha256(raw)}.json", f"{path.name}: the name does not give number and digest")
    require(step["run"]["digest"] == sha256(raw), f"run-{number} reported another manifest")
    require(run["sequence"] == number and run["previous"] == previous, f"run {number} does not follow the run before")
    require(run["span"]["kind"] == "Run" and run["span"]["roster_digest"] == roster_digest, f"run {number}: roster")
    require([row["source_id"] for row in run["receipts"]] == sources, f"run {number}: not the roster's order")
    statuses = [json.loads(blob(row["receipt"]))["http_status"] for row in run["receipts"]]
    require(statuses == ([200, 404, 200] if number == 2 else [200] * 3), f"run {number}: statuses {statuses}")
    for row in run["receipts"]:
        require(sha256(blob(row["receipt"])) == row["receipt"], f"run {number}: receipt of {row['source_id']}")
        listed.add(row["receipt"])
    previous = sha256(raw)
latest = json.loads((out / "mirror/receipts/loopback.first.json").read_bytes())
latest = sha256(json.dumps(latest, separators=(",", ":"), ensure_ascii=False).encode())
require(sha256(blob(latest)) == latest and latest not in listed, "the killed run stored no receipt of its own")
for step, reason in (("deleted-day", "run manifest 2 is missing"), ("edited-receipt", "tamper"),
                     ("swapped-days", "holds something else")):
    require(reason in output(step)["message"], f"{step} was refused for another reason")
require([row["run"] for row in output("submit-runs")["submitted"]] == [1, 2, 3], "not every run was submitted")
cut = output("witness-cut")["cut"]
require(cut["entry_count"] == 3 and cut["refused"] == [], f"the witness took {cut['entry_count']} entries")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(8 if errors else 0)
PY
echo "BD-018.03: every step matched; smoke log $LOG"
