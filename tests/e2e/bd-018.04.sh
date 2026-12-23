#!/usr/bin/env bash
# BD-018.04: a roster that names a notice as its terms page, its revision with the terms page linked from that notice,
# and the ways a revision or a capture is refused.
# Every step is run and recorded by `xtask e2e-log run`. A local server on 127.0.0.1 answers all requests, so
# nothing here is evidence about a public source. No independent gate Pass.
#
# Needs two built binaries:
#   cargo build -p xtask                                                     (BD01804_XTASK_BIN)
#   cargo build --manifest-path ingest/Cargo.toml -p fquarry-mirror          (BD01804_MIRROR_BIN)
# Exit 0: every step matched. 8: a step differed. 5: the script could not start.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
XTASK="${BD01804_XTASK_BIN:-${CARGO_TARGET_DIR:-target}/debug/xtask}"
MIRROR="${BD01804_MIRROR_BIN:-${CARGO_TARGET_DIR:-ingest/target}/debug/fquarry-mirror}"
ROSTER=ingest/crates/fquarry-mirror/tests/fixtures/bd018_04_roster.json
RUN_ID="${BD01804_RUN_ID:-bd-018.04-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD01804_OUT_DIR:-out/bd-018.04/$RUN_ID}"
for binary in "$XTASK" "$MIRROR"; do
  [[ -x "$binary" ]] || { echo "missing executable $binary; build it first (see the head of this script)" >&2; exit 5; }
done
[[ ! -e "$OUT" ]] || { echo "output directory exists: $OUT" >&2; exit 5; }
mkdir -p "$OUT" || exit 5
WORK="$(mktemp -d)" || exit 5
LOG="$OUT/smoke_log.jsonl"

# The local server writes down every path it is asked for and the client name that came with it.
python3 -I - "$WORK" "$OUT/requests.jsonl" >>"$OUT/server.log" 2>&1 <<'PY' &
import http.server, json, os, pathlib, sys
work, requests = pathlib.Path(sys.argv[1]), open(sys.argv[2], "a", buffering=1)
def answer(name, data):
    return json.dumps({"status": "REQUEST_SUCCEEDED", "message": [],
                       "Results": {"series": [{"seriesID": name, "data": data}]}})
point = [{"year": "2026", "period": "M10", "value": "1"}]
pages = {
    "/notice": (200, '<p>Some series end. <a href="/terms">Terms</a> <a href="/blocked">Other terms</a></p>'),
    "/terms": (200, "Terms of the local server"),
    "/blocked": (403, "no"),
    "/data/WPU1321": (200, answer("WPU1321", point)),
    "/data/PCU212311212311": (200, answer("PCU212311212311", point)),
    "/data/NOSUCHSERIES": (200, answer("NOSUCHSERIES", [])),
}
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        requests.write(json.dumps({"path": self.path, "client": self.headers["User-Agent"]}) + "\n")
        status, text = pages.get(self.path, (404, "none"))
        body = text.encode()
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
(work / "port.new").write_text(str(server.server_port))
os.replace(work / "port.new", work / "port")
server.serve_forever()
PY
SERVER=$!
trap 'kill "$SERVER" 2>/dev/null || true' EXIT
for _ in $(seq 1 100); do [[ -s "$WORK/port" ]] && break; sleep 0.1; done
[[ -s "$WORK/port" ]] || { echo "the local server did not start; see $OUT/server.log" >&2; exit 5; }
PORT="$(<"$WORK/port")"

FIRST="$OUT/first.toml"
CONFIG="$OUT/config.toml"
STORE="$OUT/mirror"
python3 -I - "$PORT" "$FIRST" "$CONFIG" "$(id -un)" <<'PY'
import pathlib, sys
port, first, config, user = sys.argv[1:]
base = f"http://127.0.0.1:{port}"
text = '''schema_version = "FMT-DATASRC-1"
roster_id = "bd-018.04-loopback"
milestone = "M0"
frozen_at_utc = "2026-11-29T00:00:00Z"
catalog_verified_date = "2026-11-28"
'''
rows = (
    ("notice", f"{base}/notice", "DirectAppE", "test_notice_html_v1", "Live", "html_nonempty_no_soft_error", ""),
    ("ppi", f"{base}/data/", "DirectAppE", "bls_api_json_v1", "Live", "bls_ppi_active_series",
     'snapshot_lane = "RL-AGG-03"\n'),
    ("retired", "", "DiscontinuedSeries", "bls_api_json_v1", "Unavailable", "bls_ppi_active_series", ""),
)
for name, url, mode, dialect, status, canary, more in rows:
    text += f'''
[[sources]]
source_id = "loopback.{name}"
priority_group = "loopback.group"
canonical_url = "{url}"
resolution_mode = "{mode}"
publisher = "Local fixture server"
terms_url = "{base}/notice"
dialect_id = "{dialect}"
cadence = "Monthly"
licence = {{ tier = "T1PublicDomain" }}
expected_status = "{status}"
health_body_canary = "{canary}"
guard_rule = "Loopback fixture"
{more}'''
pathlib.Path(first).write_text(text)
pathlib.Path(config).write_text(
    f'mirror_user = "{user}"\nbls_user_agent = "fquarry-mirror/0.1 (+https://franken-aggregates.com)"\n'
    'loopback_test_mode = true\ntimeout_ms = 5000\n')
PY
unset FQUARRY_PRINCIPAL FQUARRY_MIRROR_CONFIG

# step NAME EXPECTED_EXIT REFUSAL_CODE_OR_NONE MANIFEST [logger options...] -- COMMAND...
step() {
  local name="$1" expected="$2" refusal="$3" manifest="$4" options=() status
  shift 4
  while [[ "$1" != "--" ]]; do options+=("$1"); shift; done
  shift
  [[ "$refusal" == NONE ]] || options+=(--expect-refusal "$refusal")
  status="$("$XTASK" e2e-log run --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --step "$name" --world Reality \
    --expect-exit "$expected" --stdout-file "$OUT/$name.json" --stderr-file "$OUT/$name.err" \
    --input "manifest=$manifest" --detail-json '{"execution_mode":"loopback_fixture_test"}' \
    ${options[@]+"${options[@]}"} -- "$@")" || {
    echo "$name differed: $status" >&2
    cat "$OUT/$name.json" "$OUT/$name.err" >&2 || true
    exit 8
  }
  TAIL="$(python3 -I -c 'import json,sys; print(json.loads(sys.argv[1])["record_digest"])' "$status")"
  echo "$name: exit $expected"
}
# fetch NAME EXPECTED_EXIT REFUSAL MANIFEST SOURCE STORE
fetch() {
  step "$1" "$2" "$3" "$4" --detail-from-stdout receipt_id --detail-from-stdout endpoint_status -- \
    "$MIRROR" fetch --manifest "$4" --source "$5" --config "$CONFIG" --mirror-dir "$6"
}
# refused NAME EXPECTED_EXIT REFUSAL MANIFEST
refused() {
  step "$1" "$2" "$3" "$4" --detail-from-stdout message -- \
    "$MIRROR" roster-freeze --manifest "$4" --predecessor "$FIRST" --mirror-dir "$STORE"
}

"$XTASK" e2e-log begin --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" >"$OUT/begin.json" || exit 8
fetch capture-notice 0 NONE "$FIRST" loopback.notice "$STORE"

# The revision, and copies of it with one mistake each.
python3 -I - "$OUT" "$PORT" <<'PY'
import hashlib, json, pathlib, sys
out, base = pathlib.Path(sys.argv[1]), f"http://127.0.0.1:{sys.argv[2]}"
first = (out / "first.toml").read_text()
receipt = json.loads((out / "capture-notice.json").read_bytes())["receipt_id"]
def once(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)
def revise(link="/terms", terms="/terms", series="WPU1321", publisher="Local fixture server"):
    head, notice, ppi, retired = first.split("[[sources]]")
    head = once(head, "2026-11-29T00:00:00Z", "2026-12-23T00:00:00Z") + f'''
[revision]
predecessor_sha256 = "{hashlib.sha256(first.encode()).hexdigest()}"
reason = "The terms page was a notice."

[[revision.new_urls]]
url = "{base}{link}"
index_url = "{base}/notice"
index_receipt = "{receipt}"

'''
    notice = once(notice, f'terms_url = "{base}/notice"', f'terms_url = "{base}{link}"')
    ppi = once(ppi, f'terms_url = "{base}/notice"', f'terms_url = "{base}{terms}"')
    ppi = once(ppi, f'{base}/data/"', f'{base}/data/{series}"')
    ppi = once(ppi, "Local fixture server", publisher)
    return "[[sources]]".join((head, notice, ppi, retired))
for name, text in {
    "revision": revise(),
    "blocked": revise(link="/blocked", terms="/blocked"),
    "wrong-class": revise(terms="/notice"),
    "retired-id": revise(series="PCU212311212311"),
    "no-data": revise(series="NOSUCHSERIES"),
    "invented": revise(link="/guess", terms="/guess"),
    "history": revise(publisher="Another publisher"),
}.items():
    (out / f"{name}.toml").write_text(text)
PY

step revision-digest 0 NONE "$OUT/revision.toml" --detail-from-stdout roster_digest --detail-from-stdout changes \
  --detail-from-stdout new_urls_checked -- \
  "$MIRROR" roster-freeze --manifest "$OUT/revision.toml" --predecessor "$FIRST" --mirror-dir "$STORE"
fetch terms-then-payload 0 NONE "$OUT/revision.toml" loopback.ppi "$STORE"
fetch terms-403 5 FQUARRY-REF-255 "$OUT/blocked.toml" loopback.ppi "$OUT/blocked-store"
refused wrong-terms-class 2 FQUARRY-REF-492 "$OUT/wrong-class.toml"
refused invented-address 8 FQUARRY-REF-267 "$OUT/invented.toml"
refused edited-history 2 FQUARRY-REF-492 "$OUT/history.toml"
fetch discontinued-id 5 FQUARRY-REF-255 "$OUT/retired-id.toml" loopback.ppi "$OUT/retired-store"
fetch discontinued-source 5 FQUARRY-REF-255 "$OUT/revision.toml" loopback.retired "$STORE"
fetch answer-without-data 5 FQUARRY-REF-255 "$OUT/no-data.toml" loopback.ppi "$OUT/no-data-store"
"$XTASK" e2e-log check --log "$LOG" --roster "$ROSTER" --run-id "$RUN_ID" --expect-tail "$TAIL" --require-observed \
  >"$OUT/check.json" || { cat "$OUT/check.json" >&2; exit 8; }

# A second reading of the results, without the mirror's own code.
python3 -I - "$OUT" <<'PY'
import hashlib, json, pathlib, sys
out = pathlib.Path(sys.argv[1])
errors = []
def require(holds, text):
    if not holds:
        errors.append(text)
def output(step):
    return json.loads((out / f"{step}.json").read_bytes())
def file_digest(name):
    return hashlib.sha256((out / name).read_bytes()).hexdigest()
requests = [json.loads(line) for line in (out / "requests.jsonl").read_text().splitlines()]
# In the order of the steps. After `/blocked` there is no request for data, and a freeze or a retired source asks for
# nothing at all.
expected = ["/notice", "/notice",
            "/terms", "/data/WPU1321",
            "/blocked",
            "/terms", "/data/PCU212311212311",
            "/terms", "/data/NOSUCHSERIES"]
require([r["path"] for r in requests] == expected, f"the server was asked for {[r['path'] for r in requests]}")
require({r["client"] for r in requests} == {"fquarry-mirror/0.1"}, "a host that is not BLS received the contact string")
freeze = output("revision-digest")
require(freeze["roster_digest"] == file_digest("revision.toml") != file_digest("first.toml"), "digest of the revision")
require(freeze["changes"] == {"changed": ["loopback.notice", "loopback.ppi"], "added": [], "unchanged": 1},
        f"changes {freeze['changes']}")
require(freeze["new_urls_checked"] is True, "the new address was not looked up")
live = output("terms-then-payload")
require("Live" in live["receipt"]["outcome"], "no capture of the series")
snapshot = live.get("lane_snapshot") or {}
require(snapshot.get("lane") == "RL-AGG-03", f"lane snapshot {snapshot}")
for step, reason in (("terms-403", "TermsUnverified"), ("discontinued-id", "SoftError"),
                     ("discontinued-source", "NotFound"), ("answer-without-data", "SoftError")):
    outcome = output(step)["receipt"]["outcome"]
    require(outcome == {"Unavailable": {"reason": reason}}, f"{step}: {outcome}")
for step, reason in (("wrong-terms-class", "is a notice"), ("invented-address", "no link to it"),
                     ("edited-history", "publisher")):
    require(reason in output(step)["message"], f"{step} was refused for another reason")
for error in errors:
    print(error, file=sys.stderr)
raise SystemExit(8 if errors else 0)
PY
echo "BD-018.04: every step matched; smoke log $LOG"
