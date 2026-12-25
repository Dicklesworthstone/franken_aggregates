#!/usr/bin/env bash
# BD-018.01 standalone logged end-to-end smoke script (no BD-017 library; precedes BD-013/BD-017).
#
# Writes a preregistered JSONL smoke log with the §40.3 fields:
#   run_id, step, world, command, argv_digest, exit_code, refusal_code, duration_ms,
#   output_digests, plus detail.{inputs_digest, source_id, requested_url, http_status,
#   EndpointStatus, content_sha256, terms_sha256, receipt_id, execution_mode}
#
# Execution modes:
#   --loopback (default):
#     Runs strictly against a local 127.0.0.1 HTTP/1.1 loopback fixture server (ZERO external
#     web access; obeys AGENTS.md "Mirror custody" and ORDERS.md). Proves roster-freeze on the
#     real registries/m0_week1_mirror.toml, per-entry terms+capture mechanics, all 4 GATE-DATA-02
#     outcomes, shared SEC rate limiting + missing User-Agent refusal, agent custody refusal
#     (REF-301), CAS tamper refusal (REF-267), no-stand-in refusal (REF-259), and PassSelfVerified
#     producer audit. Clearly tagged execution_mode="loopback_fixture_test" (never live proof).
#   --live --config <owner_mirror_config.toml>:
#     Runs directly against registries/m0_week1_mirror.toml under the owner-provisioned non-agent
#     mirror OS user with owner-configured SEC User-Agent. Fails closed with FQUARRY-REF-301 (7)
#     if invoked by an agent or mismatched OS user.
#
# Usage:
#   tests/e2e/bd-018.01.sh [--bin <path/to/fquarry-mirror>] [--log <path/to/smoke.jsonl>]
#                          [--loopback | --live --config <owner_config.toml>]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"

MODE="loopback"
MIRROR_BIN="${FQUARRY_MIRROR_BIN:-}"
OWNER_CONFIG=""
LOG_PATH=""
RUN_ID="bd-018.01-$(date -u +%Y%m%dT%H%M%SZ)-$$"

while [[ $# -gt 0 ]]; do
    case "$1" in
        --bin)
            MIRROR_BIN="$2"
            shift 2
            ;;
        --log)
            LOG_PATH="$2"
            shift 2
            ;;
        --loopback)
            MODE="loopback"
            shift
            ;;
        --live)
            MODE="live"
            shift
            ;;
        --config)
            OWNER_CONFIG="$2"
            shift 2
            ;;
        -h|--help)
            sed -n '1,28p' "$0"
            exit 0
            ;;
        *)
            echo "Unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

if [[ -z "${MIRROR_BIN}" ]]; then
    if command -v fquarry-mirror >/dev/null 2>&1; then
        MIRROR_BIN="$(command -v fquarry-mirror)"
    else
        echo "ERROR: fquarry-mirror binary not provided (--bin <path> or FQUARRY_MIRROR_BIN)." >&2
        echo "Build via RCH: rch exec -- env CARGO_TARGET_DIR=\"\${RCH_TARGET_BASE:-\${TMPDIR:-/tmp}}/rch_target_fquarry\" cargo build --manifest-path ingest/Cargo.toml -p fquarry-mirror" >&2
        exit 2
    fi
fi

if [[ ! -x "${MIRROR_BIN}" ]]; then
    echo "ERROR: mirror binary is not executable: ${MIRROR_BIN}" >&2
    exit 2
fi

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd01801-XXXXXX")"
SERVER_PID=""
cleanup() {
    if [[ -n "${SERVER_PID}" ]]; then
        kill "${SERVER_PID}" >/dev/null 2>&1 || true
        wait "${SERVER_PID}" >/dev/null 2>&1 || true
    fi
    rm -rf "${WORK_DIR}"
}
trap cleanup EXIT

if [[ -z "${LOG_PATH}" ]]; then
    LOG_PATH="${WORK_DIR}/bd-018.01-smoke.jsonl"
fi
mkdir -p "$(dirname "${LOG_PATH}")"
: > "${LOG_PATH}"

REAL_ROSTER="${REPO_ROOT}/registries/m0_week1_mirror.toml"
if [[ ! -f "${REAL_ROSTER}" ]]; then
    echo "ERROR: missing frozen roster ${REAL_ROSTER}" >&2
    exit 5
fi

# Helper: run one step, assert expected exit code & optional refusal code, append §40.3 JSONL record.
run_logged_step() {
    local step_name="$1"
    local expected_exit="$2"
    local expected_refusal="$3"
    local inputs_digest="$4"
    local source_id="$5"
    local requested_url="$6"
    local world="$7"
    local exec_mode="$8"
    shift 8

    local out_file="${WORK_DIR}/step_stdout.json"
    local err_file="${WORK_DIR}/step_stderr.txt"
    local t0 t1 dur_ms actual_exit

    t0="$(python3 -c 'import time; print(int(time.time()*1000))')"
    set +e
    "$@" >"${out_file}" 2>"${err_file}"
    actual_exit=$?
    set -e
    t1="$(python3 -c 'import time; print(int(time.time()*1000))')"
    dur_ms=$((t1 - t0))

    python3 - "${LOG_PATH}" "${RUN_ID}" "${step_name}" "${world}" "${actual_exit}" \
        "${expected_exit}" "${expected_refusal}" "${dur_ms}" "${out_file}" "${err_file}" \
        "${inputs_digest}" "${source_id}" "${requested_url}" "${exec_mode}" "$@" <<'PYEOF'
import hashlib, json, sys

(
    log_path, run_id, step_name, world, actual_exit_s,
    expected_exit_s, expected_refusal, dur_ms_s, out_file, err_file,
    inputs_digest, source_id, requested_url, exec_mode, *argv
) = sys.argv[1:]

actual_exit = int(actual_exit_s)
expected_exit = int(expected_exit_s)
dur_ms = int(dur_ms_s)

with open(out_file, "rb") as f:
    out_bytes = f.read()
with open(err_file, "rb") as f:
    err_bytes = f.read()

parsed = {}
try:
    parsed = json.loads(out_bytes.decode("utf-8"))
except Exception:
    parsed = {}

refusal_code = parsed.get("refusal_code")
http_status = None
endpoint_status = parsed.get("endpoint_status")
content_sha256 = None
terms_sha256 = parsed.get("terms_sha256")
receipt_id = parsed.get("receipt_id")

receipt = parsed.get("receipt")
if isinstance(receipt, dict):
    http_status = receipt.get("http_status")
    if not requested_url:
        requested_url = receipt.get("requested_url") or ""
    outcome = receipt.get("outcome")
    if isinstance(outcome, dict):
        if "Live" in outcome:
            snap = outcome["Live"]
            content_sha256 = snap.get("content_sha256")
            terms_sha256 = snap.get("terms_sha256")
        elif "ArchivedSubstitute" in outcome:
            snap = outcome["ArchivedSubstitute"].get("archive", {})
            content_sha256 = snap.get("content_sha256")
            terms_sha256 = snap.get("terms_sha256")
elif "http_status" in parsed:
    http_status = parsed.get("http_status")

argv_digest = hashlib.sha256(json.dumps(argv, separators=(",", ":")).encode("utf-8")).hexdigest()
out_digest = hashlib.sha256(out_bytes).hexdigest()
err_digest = hashlib.sha256(err_bytes).hexdigest()

record = {
    "run_id": run_id,
    "step": step_name,
    "world": world,
    "command": " ".join(argv),
    "argv_digest": argv_digest,
    "exit_code": actual_exit,
    "refusal_code": refusal_code,
    "duration_ms": dur_ms,
    "output_digests": {
        "stdout_sha256": out_digest,
        "stderr_sha256": err_digest,
    },
    "detail": {
        "inputs_digest": inputs_digest,
        "source_id": source_id or None,
        "requested_url": requested_url or None,
        "http_status": http_status,
        "EndpointStatus": endpoint_status,
        "content_sha256": content_sha256,
        "terms_sha256": terms_sha256,
        "receipt_id": receipt_id,
        "execution_mode": exec_mode,
    },
}

with open(log_path, "a", encoding="utf-8") as lf:
    lf.write(json.dumps(record, sort_keys=True) + "\n")

if expected_exit >= 0 and actual_exit != expected_exit:
    sys.stderr.write(
        f"STEP FAILED [{step_name}]: expected exit {expected_exit}, got {actual_exit}\n"
        f"STDOUT:\n{out_bytes.decode('utf-8', 'replace')}\n"
        f"STDERR:\n{err_bytes.decode('utf-8', 'replace')}\n"
    )
    sys.exit(1)

if expected_refusal and expected_refusal != "NONE" and refusal_code != expected_refusal:
    sys.stderr.write(
        f"STEP FAILED [{step_name}]: expected refusal {expected_refusal}, got {refusal_code}\n"
        f"STDOUT:\n{out_bytes.decode('utf-8', 'replace')}\n"
        f"STDERR:\n{err_bytes.decode('utf-8', 'replace')}\n"
    )
    sys.exit(1)
PYEOF
}

sha256_file() {
    python3 -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "$1"
}

REAL_ROSTER_DIGEST="$(sha256_file "${REAL_ROSTER}")"

if [[ "${MODE}" == "live" ]]; then
    if [[ -z "${OWNER_CONFIG}" || ! -f "${OWNER_CONFIG}" ]]; then
        echo "ERROR: --live mode requires --config <owner_mirror_config.toml> provisioned by owner." >&2
        exit 7
    fi
    EXEC_MODE="non_agent_live_mirror"
    ACTIVE_ROSTER="${REAL_ROSTER}"
    ACTIVE_ROSTER_DIGEST="${REAL_ROSTER_DIGEST}"
    ACTIVE_CONFIG="${OWNER_CONFIG}"
    MIRROR_DIR="${REPO_ROOT}/mirror"

    run_logged_step "roster-freeze" 0 "NONE" "${ACTIVE_ROSTER_DIGEST}" "" "" "Reality" "${EXEC_MODE}" \
        "${MIRROR_BIN}" roster-freeze --manifest "${ACTIVE_ROSTER}" --out "${WORK_DIR}/freeze.json"

    # Iterate every source_id in the frozen Week-1 roster: terms then capture. The list is complete
    # before the first fetch: a roster that python cannot read stops here and never reaches the audit.
    # Use non-whitespace '|' delimiter + NONE sentinels so bash read never collapses empty fields.
    python3 - "${ACTIVE_ROSTER}" >"${WORK_DIR}/live_rows.txt" <<'PYEOF' || exit 8
import sys, tomllib
with open(sys.argv[1], "rb") as f:
    data = tomllib.load(f)
for s in data["sources"]:
    lane = s.get("snapshot_lane") or "NONE"
    url = s.get("canonical_url") or "NONE"
    print(f"{s['source_id']}|{lane}|{url}")
PYEOF
    while IFS='|' read -r sid lane url; do
        [[ "${url}" == "NONE" ]] && url=""
        run_logged_step "terms:${sid}" -1 "NONE" "${ACTIVE_ROSTER_DIGEST}" "${sid}" "" "Reality" "${EXEC_MODE}" \
            "${MIRROR_BIN}" fetch --manifest "${ACTIVE_ROSTER}" --source "${sid}" \
            --mirror-dir "${MIRROR_DIR}" --config "${ACTIVE_CONFIG}" --terms-only
        if [[ "${lane}" != "NONE" ]]; then
            run_logged_step "capture:${sid}" -1 "NONE" "${ACTIVE_ROSTER_DIGEST}" "${sid}" "${url}" "Reality" "${EXEC_MODE}" \
                "${MIRROR_BIN}" fetch --manifest "${ACTIVE_ROSTER}" --source "${sid}" \
                --snapshot-lane "${lane}" --mirror-dir "${MIRROR_DIR}" --config "${ACTIVE_CONFIG}" \
                --require-preexisting-terms
        else
            run_logged_step "capture:${sid}" -1 "NONE" "${ACTIVE_ROSTER_DIGEST}" "${sid}" "${url}" "Reality" "${EXEC_MODE}" \
                "${MIRROR_BIN}" fetch --manifest "${ACTIVE_ROSTER}" --source "${sid}" \
                --mirror-dir "${MIRROR_DIR}" --config "${ACTIVE_CONFIG}" --require-preexisting-terms
        fi
    done < "${WORK_DIR}/live_rows.txt"

    run_logged_step "audit" 0 "NONE" "${ACTIVE_ROSTER_DIGEST}" "" "" "Reality" "${EXEC_MODE}" \
        "${MIRROR_BIN}" audit --manifest "${ACTIVE_ROSTER}" --mirror-dir "${MIRROR_DIR}" \
        --frozen-digest "${ACTIVE_ROSTER_DIGEST}" --out "${WORK_DIR}/audit.json"

    echo "BD-018.01 live capture log written to ${LOG_PATH}"
    exit 0
fi

# ==============================================================================
# Default --loopback mode (zero external network access; 127.0.0.1 fixture server)
# ==============================================================================
EXEC_MODE="loopback_fixture_test"
MIRROR_DIR="${WORK_DIR}/mirror"
CURRENT_USER="$(id -un)"

# Step 1: Validate and freeze the REAL registries/m0_week1_mirror.toml first!
run_logged_step "roster-freeze" 0 "NONE" "${REAL_ROSTER_DIGEST}" "" "" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" roster-freeze --manifest "${REAL_ROSTER}" --out "${WORK_DIR}/real_freeze.json"

# Start local 127.0.0.1 loopback fixture server serving valid fixtures for each canary/dialect
# plus explicit negative routes (FHWA SERVER ERROR, HIFLD JSON 404, 404, timeout, archive).
PORT_FILE="${WORK_DIR}/server_port.txt"
SEC_ARRIVALS="${WORK_DIR}/sec_arrivals.txt"
python3 - "${PORT_FILE}" "${SEC_ARRIVALS}" >"${WORK_DIR}/loopback_server.log" 2>&1 <<'PYEOF' &
import io, json, struct, sys, time, zipfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

port_file, sec_arrivals = sys.argv[1:]

def make_zip(items):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as zf:
        for name, data in items:
            zf.writestr(name, data)
    return buf.getvalue()

def make_minimal_biff8():
    sector = 512
    end = 0xFFFFFFFE
    fatsect = 0xFFFFFFFD
    free = 0xFFFFFFFF
    wb_secs = 8
    buf = bytearray((1 + 2 + wb_secs) * sector)
    buf[0:8] = bytes([0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])
    struct.pack_into("<HHHH", buf, 24, 0x003E, 0x0003, 0xFFFE, 9)
    struct.pack_into("<H", buf, 32, 6)
    struct.pack_into("<II", buf, 44, 1, 1)
    struct.pack_into("<II", buf, 56, 4096, end)
    struct.pack_into("<I", buf, 68, end)
    struct.pack_into("<I", buf, 76, 0)
    for slot in range(1, 109):
        struct.pack_into("<I", buf, 76 + slot * 4, free)
    fat = [free] * 128
    fat[0] = fatsect
    fat[1] = end
    for s in range(wb_secs):
        fat[2 + s] = (2 + s + 1) if s + 1 < wb_secs else end
    for idx, val in enumerate(fat):
        struct.pack_into("<I", buf, sector + idx * 4, val)
    def write_dir(off, name, otype, start, size):
        u16 = (name + "\x00").encode("utf-16le")
        buf[off:off+len(u16)] = u16
        struct.pack_into("<HBB", buf, off + 64, len(u16), otype, 1)
        struct.pack_into("<III", buf, off + 68, free, free, free)
        struct.pack_into("<II", buf, off + 116, start, size)
    write_dir(2 * sector, "Root Entry", 5, end, 0)
    write_dir(2 * sector + 128, "Workbook", 2, 2, wb_secs * sector)
    wb = bytearray()
    wb += struct.pack("<HHHH", 0x0809, 16, 0x0600, 0x0005) + bytes(12)
    wb += struct.pack("<HH", 0x000A, 0)
    buf[3 * sector : 3 * sector + len(wb)] = wb
    return bytes(buf)

MSHA_ZIP = make_zip([("Mines.txt", b"MINE_ID|CURRENT_MINE_NAME|STATE\n0100001|Ca\xf1on Pit|TX\n")])
XLSX_BASIC = make_zip([
    ("xl/workbook.xml", b"<workbook/>"),
    ("xl/worksheets/sheet1.xml", b"<worksheet><sheetData><row r='1'><c r='A1'><v>100</v></c></row></sheetData></worksheet>"),
])
VA_XLS = make_minimal_biff8()
PDF_BYTES = b"%PDF-1.4\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n"
EIA_DIESEL = b"<html><body>EIA Weekly Retail Diesel Prices Release Date: 2026-11-23 $5.695/gal</body></html>"
BLS_JSON = json.dumps({
    "status": "REQUEST_SUCCEEDED",
    "Results": {"series": [{"seriesID": name, "data": [{"year": "2026", "period": "M10", "value": "1"}]}
                           for name in ("WPU1321", "PCU212312")]},
}).encode("utf-8")

class Handler(BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass
    def do_GET(self):
        p = self.path
        if p == "/terms":
            self._send(200, "text/plain", b"Loopback fixture terms snapshot (TEST ONLY)")
        elif p == "/msha_zip":
            self._send(200, "application/zip", MSHA_ZIP)
        elif p == "/pdf":
            self._send(200, "application/pdf", PDF_BYTES)
        elif p == "/xlsx":
            self._send(200, "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", XLSX_BASIC)
        elif p == "/xls_biff8":
            self._send(200, "application/vnd.ms-excel", VA_XLS)
        elif p == "/bls_json":
            self._send(200, "application/json", BLS_JSON)
        elif p == "/eia_diesel":
            self._send(200, "text/html", EIA_DIESEL)
        elif p == "/csv":
            self._send(200, "text/csv", b"area_fips,industry_code,estabs\n48113,212312,18\n")
        elif p == "/json":
            self._send(200, "application/json", b'{"features":[{"attributes":{"OBJECTID":1}}]}')
        elif p == "/html":
            self._send(200, "text/html", b"<html><body>Loopback fixture OK</body></html>")
        elif p == "/text":
            self._send(200, "text/plain", b"Loopback text fixture OK\n")
        elif p == "/archive_ok":
            self._send(200, "text/html", b"<html><body>PEDP 2024 Loopback Archive Fixture</body></html>")
        elif p == "/orig_404" or p == "/status_404":
            self._send(404, "text/plain", b"404 Not Found")
        elif p == "/soft_fhwa":
            self._send(200, "text/html", b"<html><body><h1>SERVER ERROR</h1></body></html>")
        elif p == "/soft_hifld":
            self._send(200, "application/json", b'{"status": 404, "message": "not found"}')
        elif p == "/timeout":
            self.connection.settimeout(5.0)
            try:
                while self.connection.recv(64):
                    pass
            except OSError:
                pass
        elif p == "/sec_probe":
            with open(sec_arrivals, "a") as arrivals:
                arrivals.write(f"{time.time() * 1000:.3f}\n")
            self._send(200, "application/json", b'{"sec_loopback_probe": true}')
        else:
            self._send(404, "text/plain", b"unknown route")

    def _send(self, code, ctype, body):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

srv = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
with open(port_file, "w") as pf:
    pf.write(str(srv.server_address[1]))
srv.serve_forever()
PYEOF
SERVER_PID=$!

for _ in $(seq 1 50); do
    if [[ -s "${PORT_FILE}" ]]; then
        break
    fi
    sleep 0.1
done
SERVER_PORT="$(cat "${PORT_FILE}")"
BASE_URL="http://127.0.0.1:${SERVER_PORT}"

# Write loopback test configs: generous 5s timeout for normal fetches, 250ms ONLY for /timeout.
LOOPBACK_CFG="${WORK_DIR}/loopback_config.toml"
cat > "${LOOPBACK_CFG}" <<EOF
mirror_user = "${CURRENT_USER}"
sec_user_agent = "fquarry-loopback-fixture-client/0.1"
loopback_test_mode = true
timeout_ms = 5000
EOF

LOOPBACK_CFG_NO_SEC_UA="${WORK_DIR}/loopback_no_sec_ua.toml"
cat > "${LOOPBACK_CFG_NO_SEC_UA}" <<EOF
mirror_user = "${CURRENT_USER}"
loopback_test_mode = true
timeout_ms = 5000
EOF

LOOPBACK_CFG_TIMEOUT="${WORK_DIR}/loopback_timeout_config.toml"
cat > "${LOOPBACK_CFG_TIMEOUT}" <<EOF
mirror_user = "${CURRENT_USER}"
sec_user_agent = "fquarry-loopback-fixture-client/0.1"
loopback_test_mode = true
timeout_ms = 250
EOF

# Build a loopback test manifest mirroring EVERY entry of registries/m0_week1_mirror.toml
# routed strictly to http://127.0.0.1:${SERVER_PORT} (zero external URLs).
LOOPBACK_ROSTER="${WORK_DIR}/loopback_week1_mirror.toml"
python3 - "${REAL_ROSTER}" "${LOOPBACK_ROSTER}" "${BASE_URL}" <<'PYEOF'
import sys, tomllib

real_path, out_path, base_url = sys.argv[1:]
with open(real_path, "rb") as f:
    data = tomllib.load(f)

def route_for(entry):
    if entry["expected_status"] == "ArchivedSubstitute":
        return f"{base_url}/archive_ok", f"{base_url}/orig_404"
    if not entry.get("canonical_url"):
        return "", None
    sid = entry["source_id"]
    if sid == "fhwa.producers_soft_error":
        return f"{base_url}/soft_fhwa", None
    if sid == "hifld.geoplatform_404":
        return f"{base_url}/soft_hifld", None
    if entry["expected_status"] == "Unavailable":
        return f"{base_url}/status_404", None
    canary = entry["health_body_canary"]
    dialect = entry["dialect_id"]
    if canary == "msha_mine_id_latin1_pipe":
        return f"{base_url}/msha_zip", None
    if canary == "va_biff8_ole2":
        return f"{base_url}/xls_biff8", None
    if canary == "eia_diesel_fresh_14d":
        return f"{base_url}/eia_diesel", None
    if canary == "bls_ppi_active_series":
        return f"{base_url}/bls_json", None
    if canary == "pdf_magic_nonempty" or "pdf" in dialect:
        return f"{base_url}/pdf", None
    if canary == "xlsx_nonempty" or "xlsx" in dialect:
        return f"{base_url}/xlsx", None
    if canary == "csv_nonempty":
        return f"{base_url}/csv", None
    if canary in ("arcgis_json_no_status_404", "json_nonempty_no_soft_error", "sec_edgar_valid") or "json" in dialect:
        return f"{base_url}/json", None
    if canary == "text_nonempty":
        return f"{base_url}/text", None
    return f"{base_url}/html", None

def toml_str(v):
    return '"' + v.replace('\\', '\\\\').replace('"', '\\"') + '"'

lines = [
    f'schema_version = {toml_str(data["schema_version"])}',
    f'roster_id = {toml_str(data["roster_id"])}',
    f'milestone = {toml_str(data["milestone"])}',
    f'frozen_at_utc = {toml_str(data["frozen_at_utc"])}',
    f'catalog_verified_date = {toml_str(data["catalog_verified_date"])}',
    "",
]
for e in data["sources"]:
    new_url, arch_orig = route_for(e)
    lines.append("[[sources]]")
    lines.append(f'source_id = {toml_str(e["source_id"])}')
    lines.append(f'priority_group = {toml_str(e["priority_group"])}')
    lines.append(f'canonical_url = {toml_str(new_url)}')
    if arch_orig:
        lines.append(f'archive_for_url = {toml_str(arch_orig)}')
    lines.append(f'resolution_mode = {toml_str(e["resolution_mode"])}')
    if e.get("resolution_index_url"):
        lines.append(f'resolution_index_url = {toml_str(f"{base_url}/html")}')
    lines.append(f'publisher = {toml_str(e["publisher"])}')
    lines.append(f'terms_url = {toml_str(f"{base_url}/terms")}')
    lines.append(f'dialect_id = {toml_str(e["dialect_id"])}')
    lines.append(f'cadence = {toml_str(e["cadence"])}')
    lic = e["licence"]
    tier = lic["tier"]
    if tier == "T1PublicDomain":
        lines.append('licence = { tier = "T1PublicDomain" }')
    elif tier == "T2OpenAttribution":
        cn = "true" if lic["change_note"] else "false"
        lines.append(
            f'licence = {{ tier = "T2OpenAttribution", licence_id = {toml_str(lic["licence_id"])}, '
            f'required_notice = {toml_str(lic["required_notice"])}, change_note = {cn} }}'
        )
    elif tier == "T3IsolatedOrFactsOnly":
        lines.append(
            f'licence = {{ tier = "T3IsolatedOrFactsOnly", boundary = {toml_str(lic["boundary"])}, '
            f'max_verbatim_bytes = {lic["max_verbatim_bytes"]} }}'
        )
    lines.append(f'expected_status = {toml_str(e["expected_status"])}')
    if e.get("coverage_annotation"):
        lines.append(f'coverage_annotation = {toml_str(e["coverage_annotation"])}')
    lines.append(f'health_body_canary = {toml_str(e["health_body_canary"])}')
    lines.append(f'guard_rule = {toml_str(e["guard_rule"])}')
    if e.get("snapshot_lane"):
        lines.append(f'snapshot_lane = {toml_str(e["snapshot_lane"])}')
    if "sec_bulk_first" in e:
        sbf = "true" if e["sec_bulk_first"] else "false"
        lines.append(f'sec_bulk_first = {sbf}')
    if e.get("confidentiality_predicates"):
        arr = ", ".join(toml_str(x) for x in e["confidentiality_predicates"])
        lines.append(f'confidentiality_predicates = [{arr}]')
    if e.get("mor_case_refs"):
        arr = ", ".join(toml_str(x) for x in e["mor_case_refs"])
        lines.append(f'mor_case_refs = [{arr}]')
    lines.append("")

with open(out_path, "w", encoding="utf-8") as out:
    out.write("\n".join(lines))
PYEOF

LOOPBACK_ROSTER_DIGEST="$(sha256_file "${LOOPBACK_ROSTER}")"
REF_UTC="1795910400" # 2026-11-29T00:00:00Z (EIA diesel fixture 2026-11-23 is 6 days old < 14 d)

# Step 2: One `terms` and one `capture` step per roster entry (all 104 Week-1 entries!)
# Use non-whitespace '|' delimiter + NONE sentinels so bash read never collapses empty fields.
while IFS='|' read -r sid lane expected_status url; do
    [[ "${url}" == "NONE" ]] && url=""
    run_logged_step "terms:${sid}" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" "${sid}" "${BASE_URL}/terms" "Reality" "${EXEC_MODE}" \
        "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "${sid}" \
        --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" --terms-only --reference-utc "${REF_UTC}"

    exp_exit=0
    exp_ref="NONE"
    if [[ "${expected_status}" == "Unavailable" ]]; then
        exp_exit=5
        exp_ref="FQUARRY-REF-255"
    fi

    if [[ "${lane}" != "NONE" ]]; then
        run_logged_step "capture:${sid}" "${exp_exit}" "${exp_ref}" "${LOOPBACK_ROSTER_DIGEST}" "${sid}" "${url}" "Reality" "${EXEC_MODE}" \
            "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "${sid}" \
            --snapshot-lane "${lane}" --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" \
            --require-preexisting-terms --reference-utc "${REF_UTC}"
    else
        run_logged_step "capture:${sid}" "${exp_exit}" "${exp_ref}" "${LOOPBACK_ROSTER_DIGEST}" "${sid}" "${url}" "Reality" "${EXEC_MODE}" \
            "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "${sid}" \
            --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" \
            --require-preexisting-terms --reference-utc "${REF_UTC}"
    fi
done < <(python3 - "${LOOPBACK_ROSTER}" <<'PYEOF'
import sys, tomllib
with open(sys.argv[1], "rb") as f:
    data = tomllib.load(f)
for s in data["sources"]:
    lane = s.get("snapshot_lane") or "NONE"
    url = s.get("canonical_url") or "NONE"
    print(f"{s['source_id']}|{lane}|{s['expected_status']}|{url}")
PYEOF
)

# Step 3: Explicit named control steps required by BD-018.01 smoke-log checklist.

# canary-soft-200 (FHWA SERVER ERROR HTML + HIFLD JSON status:404 -> REF-255, exit 5)
run_logged_step "canary-soft-200" 5 "FQUARRY-REF-255" "${LOOPBACK_ROSTER_DIGEST}" \
    "fhwa.producers_soft_error" "${BASE_URL}/soft_fhwa" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "fhwa.producers_soft_error" \
    --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" --require-preexisting-terms --reference-utc "${REF_UTC}"

run_logged_step "canary-soft-200-hifld" 5 "FQUARRY-REF-255" "${LOOPBACK_ROSTER_DIGEST}" \
    "hifld.geoplatform_404" "${BASE_URL}/soft_hifld" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "hifld.geoplatform_404" \
    --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" --require-preexisting-terms --reference-utc "${REF_UTC}"

# timeout control (dedicated loopback manifest entry hitting /timeout -> REF-255, exit 5)
TIMEOUT_ROSTER="${WORK_DIR}/timeout_control.toml"
cat > "${TIMEOUT_ROSTER}" <<EOF
schema_version = "FMT-DATASRC-1"
roster_id = "control-timeout"
milestone = "M0"
frozen_at_utc = "2026-11-29T00:00:00Z"
catalog_verified_date = "2026-11-28"

[[sources]]
source_id = "control.timeout"
priority_group = "control"
canonical_url = "${BASE_URL}/timeout"
resolution_mode = "DirectAppE"
publisher = "Loopback Control"
terms_url = "${BASE_URL}/terms"
dialect_id = "control_text_v1"
cadence = "Control"
licence = { tier = "T1PublicDomain" }
expected_status = "Unavailable"
health_body_canary = "text_nonempty"
guard_rule = "Timeout control"
EOF
run_logged_step "terms:control.timeout" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" \
    "control.timeout" "${BASE_URL}/terms" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" fetch --manifest "${TIMEOUT_ROSTER}" --source "control.timeout" \
    --mirror-dir "${WORK_DIR}/control_mirror" --config "${LOOPBACK_CFG}" --terms-only --reference-utc "${REF_UTC}"

run_logged_step "timeout" 5 "FQUARRY-REF-255" "${LOOPBACK_ROSTER_DIGEST}" \
    "control.timeout" "${BASE_URL}/timeout" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" fetch --manifest "${TIMEOUT_ROSTER}" --source "control.timeout" \
    --mirror-dir "${WORK_DIR}/control_mirror" --config "${LOOPBACK_CFG_TIMEOUT}" --require-preexisting-terms --reference-utc "${REF_UTC}"

# archive-substitute control (epa.ejscreen_pedp -> ArchivedSubstitute, exit 0)
run_logged_step "archive-substitute" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" \
    "epa.ejscreen_pedp" "${BASE_URL}/archive_ok" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "epa.ejscreen_pedp" \
    --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" --require-preexisting-terms --reference-utc "${REF_UTC}"

# sec-budget control: missing User-Agent refuses REF-255 (exit 5), then 4-worker + real OS process restart passes
run_logged_step "sec-budget-missing-ua" 5 "FQUARRY-REF-255" "${LOOPBACK_ROSTER_DIGEST}" \
    "sec.edgar" "${BASE_URL}/sec_probe" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" sec-budget-probe --mirror-dir "${WORK_DIR}/sec_mirror" \
    --config "${LOOPBACK_CFG_NO_SEC_UA}" --url "${BASE_URL}/sec_probe" --workers 4 --requests-per-worker 1

run_logged_step "sec-budget" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" \
    "sec.edgar" "${BASE_URL}/sec_probe" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" sec-budget-probe --mirror-dir "${WORK_DIR}/sec_mirror" \
    --config "${LOOPBACK_CFG}" --url "${BASE_URL}/sec_probe" --workers 4 --requests-per-worker 3

run_logged_step "sec-budget-restart" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" \
    "sec.edgar" "${BASE_URL}/sec_probe" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" sec-budget-probe --mirror-dir "${WORK_DIR}/sec_mirror" \
    --config "${LOOPBACK_CFG}" --url "${BASE_URL}/sec_probe" --workers 4 --requests-per-worker 4

# Each probe counts only its own requests; the server saw both processes. The tenth request after any other must come a
# second later. 200 ms are allowed for the way from the permit to the server: a restart that forgot the budget, or a
# window of 250 ms, is off by far more.
cat > "${WORK_DIR}/sec_arrivals.py" <<'PYEOF'
import json, sys
at = sorted(float(line) for line in open(sys.argv[1]))
gap = min((later - first for first, later in zip(at, at[10:])), default=0)
print(json.dumps({"requests": len(at), "least_ms_to_the_tenth_request_after": round(gap)}))
sys.exit(0 if len(at) == 28 and gap >= 800 else 8)
PYEOF
run_logged_step "sec-budget-both-processes" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" \
    "sec.edgar" "${BASE_URL}/sec_probe" "Reality" "${EXEC_MODE}" \
    python3 "${WORK_DIR}/sec_arrivals.py" "${SEC_ARRIVALS}"

# agent-mirror-write control (FQUARRY_PRINCIPAL=agent -> expects FQUARRY-REF-301, exit 7)
run_logged_step "agent-mirror-write" 7 "FQUARRY-REF-301" "${LOOPBACK_ROSTER_DIGEST}" \
    "msha.mines" "${BASE_URL}/msha_zip" "Reality" "${EXEC_MODE}" \
    env FQUARRY_PRINCIPAL=agent "${MIRROR_BIN}" fetch --manifest "${LOOPBACK_ROSTER}" --source "msha.mines" \
    --mirror-dir "${MIRROR_DIR}" --config "${LOOPBACK_CFG}" --reference-utc "${REF_UTC}"

# cas-tamper control (1-byte mutation on a copy of mirror CAS -> expects FQUARRY-REF-267, exit 8)
TAMPER_MIRROR="${WORK_DIR}/tamper_mirror"
cp -R "${MIRROR_DIR}" "${TAMPER_MIRROR}"
read -r TARGET_CAS_URI TARGET_SHA TARGET_BLOB_PATH < <(python3 - "${TAMPER_MIRROR}" <<'PYEOF'
import json, os, sys
root = sys.argv[1]
with open(os.path.join(root, "receipts", "msha.mines.json"), "r") as f:
    r = json.load(f)
snap = r["outcome"]["Live"]
sha = snap["content_sha256"]
uri = snap["cas_uri"]
blob = os.path.join(root, "cas", "sha256", sha[:2], sha)
os.chmod(blob, 0o640)
with open(blob, "rb") as bf:
    b = bytearray(bf.read())
b[0] ^= 0xFF
with open(blob, "wb") as bf:
    bf.write(b)
print(uri, sha, blob)
PYEOF
)
run_logged_step "cas-tamper" 8 "FQUARRY-REF-267" "${LOOPBACK_ROSTER_DIGEST}" \
    "msha.mines" "${TARGET_CAS_URI}" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" verify-cas --mirror-dir "${TAMPER_MIRROR}" \
    --cas-uri "${TARGET_CAS_URI}" --expected-sha256 "${TARGET_SHA}"

# stand-in control (synthetic stand-in offered for real source -> expects FQUARRY-REF-259, exit 8)
run_logged_step "stand-in" 8 "FQUARRY-REF-259" "${LOOPBACK_ROSTER_DIGEST}" \
    "msha.mines" "" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" check-standin --source "msha.mines" --kind "synthetic" --synthetic "true"

# audit step (Week-2 producer audit over clean MIRROR_DIR -> PassSelfVerified, exit 0)
run_logged_step "audit" 0 "NONE" "${LOOPBACK_ROSTER_DIGEST}" "" "" "Reality" "${EXEC_MODE}" \
    "${MIRROR_BIN}" audit --manifest "${LOOPBACK_ROSTER}" --mirror-dir "${MIRROR_DIR}" \
    --frozen-digest "${LOOPBACK_ROSTER_DIGEST}" --out "${WORK_DIR}/audit.json"

echo "BD-018.01 loopback smoke log written to ${LOG_PATH} (execution_mode=${EXEC_MODE}; NOT live capture)"
