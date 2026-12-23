#!/usr/bin/env bash
# BD-024.01, GATE-SURF-02 M0: what the shipped `fquarry` writes (§12.4, §12.6). One example for each exit code, false-only
# flags, exact numbers, strict JSON, one signed payload that Rust and JavaScript read alike, and the recovery after a
# lost acknowledgement. tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the
# commit and the OS users.
#
# The cases are in crates/xtask/examples/surf_02_case.rs, the commands and their inputs in gate-surf-02/cases.toml, and
# the answers in gate-surf-02/stage.json. The verifier has to start `fquarry` itself, so this script puts the program and
# its digest in a folder that battery.sh passes on as the pins, and the cases refuse any other program. The verifier's
# rerun of `parity-rust` is its own reading of the signed bytes; the record of the step `verify` names its receipt.
#
# The gate's own step:
#   parity-js   tests/conformance/js/verify_parity.mjs, under the Node version that its package.json pins, reads the
#               same payload to the same bytes, numbers and signature. It refuses the payload with a number read as a
#               float, each altered payload, and the texts of gate-surf-02/cases.toml that are not strict JSON.
#
# Needs xtask, fquarry, fquarry-verify, the xtask example surf_02_case, and Node on the PATH. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

if [[ $# == 0 ]]; then
  export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-024.01-$(date -u +%Y%m%dT%H%M%SZ)}"
  export BATTERY_CASE_DETAILS="canonical_bytes_digest=/report/canonical_bytes_digest"
  export BATTERY_STEP_DETAILS="canonical_bytes_digest=/canonical_bytes_digest node_version=/node_version"
  BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
  command -v node >/dev/null || { echo "bd-024.01: no node on the PATH" >&2; exit 5; }
  BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "fquarry=$BIN_DIR/fquarry")"
  export BATTERY_PINS
  exec bash tests/e2e/lib/battery.sh run gate-surf-02 surf_02_case parity-js bash tests/e2e/bd-024.01.sh
fi

exec python3 -I - "$OUT" <<'PY'
import hashlib, json, re, struct, subprocess, sys, tomllib
from pathlib import Path

out = Path(sys.argv[1])
given = tomllib.loads(Path("crates/fquarry-verify/fixtures/known_answers/gate-surf-02/cases.toml").read_text())
parity, plain = given["parity"], given["inputs"]["plain"]
folder = out / "parity-js"
folder.mkdir()


def expect(holds, *found):
    if not holds:
        sys.exit(f"parity-js: {found}")


def node(name, text, mode, *flags):
    """The exit code and the answer of the JavaScript reader for a file with this text."""
    path = folder / f"{name}.json"
    path.write_text(text)
    argv = ["node", "tests/conformance/js/verify_parity.mjs", mode, str(path), *flags]
    done = subprocess.run(argv, capture_output=True, text=True)
    return done.returncode, json.loads(done.stdout)


def fixture(transport):
    return json.dumps({"transport_json": transport, "domain_tag": parity["domain"], "expected_jcs_hex": jcs.hex(),
                       "expected_preimage_hex": signed.hex(), "public_key_hex": parity["public_key"],
                       "signature_hex": parity["signature"]})


def changed(text, change):
    expect(text.count(change["from"]) == 1, change)
    return text.replace(change["from"], change["to"])


jcs = json.dumps(json.loads(parity["transport"]), sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
domain = parity["domain"].encode()
signed = struct.pack(">Q", len(domain)) + domain + jcs
# What the stage registers for Rust, which the case `parity-rust` came to just before.
registered = re.findall("[0-9a-f]{64}", json.loads((out / "cases/parity-rust.answer").read_text())["found"])
expect(registered == [hashlib.sha256(each).hexdigest() for each in (jcs, signed)], registered)

code, said = node("payload", fixture(parity["transport"]), "--verify-parity")
expect(code == 0 and said["passed"] and said["sig_valid"] and said["exact_values_match"] and said["unicode_distinct"]
       and [said["jcs_sha256"], said["preimage_sha256"]] == registered, code, said)
pinned = json.loads(Path("tests/conformance/js/package.json").read_text())["engines"]["node"]
expect(said["node_version"] == f"v{pinned}", said["node_version"], pinned)
code, lossy = node("float", fixture(parity["transport"]), "--verify-parity", "--plant-float-decode")
expect(code == 8 and not lossy["passed"] and lossy["decoded_values"]["unsafe_js_int"] == str(2**53), code, lossy)
for number, change in enumerate(parity["altered"]):
    code, altered = node(f"altered-{number}", fixture(changed(parity["transport"], change)), "--verify-parity")
    expect(code == 8 and not altered["passed"] and not altered.get("sig_valid"), change, code, altered)

# The last three texts are JSON; only a reader of the request's schema can refuse them.
strict = [change for change in given["json"]["refused"] if change["because"] in ("duplicate", "surrogate", "negative zero")]
expect(len(strict) == 4 and node("plain", plain, "--strict-parse")[0] == 0, len(strict))
for number, change in enumerate(strict):
    code, refused = node(f"strict-{number}", changed(plain, change), "--strict-parse")
    expect(code == 8 and refused["code"] == "FQUARRY-REF-491" and change["because"] in refused["error"], change, refused)

print(json.dumps({"canonical_bytes_digest": registered[0], "node_version": said["node_version"],
                  "altered_refused": len(parity["altered"]), "strict_refused": len(strict)}))
PY
