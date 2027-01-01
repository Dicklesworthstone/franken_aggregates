"""Hourly run of the witness service (BD-048.01). See RUNBOOK.md.

    fquarry_witness.py run      cut today's manifest, stamp it, and complete older ones
    fquarry_witness.py ots ...  run the OpenTimestamps client behind the request guard

`xtask time-witness` signs and checks everything and opens no socket. This file only moves hashes and
block headers. Nothing fetched here is trusted: the headers are checked by proof of work.
"""
import datetime
import hashlib
import json
import os
import pathlib
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request

LIB = pathlib.Path(__file__).resolve().parent
ROOT = pathlib.Path(os.environ.get("FQUARRY_WITNESS_ROOT", "/var/lib/fquarry-witness"))
TRUST = os.environ.get("FQUARRY_WITNESS_TRUST", "/etc/fquarry-witness/trust.json")
DROP = os.environ.get("FQUARRY_WITNESS_DROP", "/var/spool/fquarry-witness")
STATE = ROOT / "state"
MANIFESTS = STATE / "manifests"
REQUESTS = ROOT / "requests.jsonl"

HEADER_HOST = "blockstream.info"
STAMP_SERVERS = (
    "a.pool.opentimestamps.org",
    "b.pool.opentimestamps.org",
    "a.pool.eternitywall.com",
    "ots.btc.catallaxy.com",
)
# A stamping server answers with the name of the calendar that will hold the finished proof.
ALLOWED = re.compile(
    r"blockstream\.info|ots\.btc\.catallaxy\.com|a\.pool\.eternitywall\.com|[ab]\.pool\.opentimestamps\.org"
    r"|([a-z0-9]+\.)+calendar\.(opentimestamps\.org|eternitywall\.com|catallaxy\.com)"
)
LATER_HEADERS = 12


def check_host(host):
    if not ALLOWED.fullmatch(host or ""):
        raise PermissionError(f"host `{host}` is not on the witness service's list")


def guard(event, args):
    """Refuse every host that is not listed and record each request before it leaves."""
    if event == "socket.getaddrinfo":
        check_host(args[0].decode() if isinstance(args[0], bytes) else str(args[0]))
    elif event == "urllib.Request":
        url, data, headers, method = args
        check_host(urllib.parse.urlsplit(url).hostname)
        record = {
            "at": int(time.time()),
            "method": method,
            "url": url,
            "body_hex": data.hex() if data else "",
            "headers": dict(headers),
        }
        with open(REQUESTS, "a", encoding="ascii") as log:
            log.write(json.dumps(record, sort_keys=True) + "\n")


def xtask(command, *args):
    """Run one `xtask time-witness` command and return its JSON answer, or None when it refuses."""
    done = subprocess.run(
        [LIB / "xtask", "time-witness", command, *map(str, args)], stdout=subprocess.PIPE, text=True, check=False
    )
    if done.returncode:
        print(f"{command}: exit {done.returncode} {done.stdout.strip()}", file=sys.stderr)
        return None
    return json.loads(done.stdout)


def signer():
    return "--key", ROOT / "key/witness.key", "--witness-config", TRUST


def ots(*args):
    command = [LIB / "venv/bin/python3", "-I", __file__, "ots", "--no-cache", "--no-bitcoin", *map(str, args)]
    return subprocess.run(command, check=False, timeout=300).returncode


def stamp(manifest):
    servers = [part for host in STAMP_SERVERS for part in ("-c", f"https://{host}")]
    if ots("stamp", "-m", 2, "--timeout", 60, *servers, manifest):
        print(f"{manifest.name}: not stamped, will try again", file=sys.stderr)


def upgrade(stamp_file):
    """Ask the calendars for the finished proof. Works on a copy, because the client keeps one backup and
    refuses a second one. The first `.ots` file stays next to the finished one as evidence."""
    with tempfile.TemporaryDirectory(dir=ROOT) as folder:
        copy = pathlib.Path(folder) / stamp_file.name
        shutil.copyfile(stamp_file, copy)
        ots("upgrade", copy)
        found = xtask("heights", "--ots", copy)
        if found is None:
            raise OSError("the calendars' answer cannot be read; the stamp stays as it was")
        if not found["heights"]:
            return None
        shutil.copyfile(stamp_file, stamp_file.with_name(stamp_file.name + ".first"))
        os.replace(copy, stamp_file)
        return found["heights"][0]


def get(path):
    with urllib.request.urlopen(f"https://{HEADER_HOST}/api/{path}", timeout=60) as answer:
        text = answer.read(1000).decode("ascii").strip()
    time.sleep(0.5)
    return text


def headers_from(height):
    """The anchoring header and the 12 after it, or None while the last one is not mined yet."""
    try:
        get(f"block-height/{height + LATER_HEADERS}")
        hashes = [get(f"block-height/{height + i}") for i in range(LATER_HEADERS + 1)]
        return "".join(get(f"block/{block}/header") + "\n" for block in hashes)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise


def complete(manifest):
    """False when `xtask` refuses. Waiting for a block is no failure."""
    sequence = int(manifest.stem)
    stamp_file = manifest.with_name(manifest.name + ".ots")
    found = xtask("heights", "--ots", stamp_file)
    if found is None:
        return False
    height = found["heights"][0] if found["heights"] else upgrade(stamp_file)
    headers = height and headers_from(height)
    if not headers:
        print(f"{manifest.name}: waiting ({'12 later blocks' if height else 'no block yet'})")
        return True
    with tempfile.NamedTemporaryFile("w", dir=ROOT, suffix=".headers") as file:
        file.write(headers)
        file.flush()
        done = xtask("complete", "--state-dir", STATE, "--sequence", sequence, "--headers", file.name, *signer())
    print(done)
    return done is not None


def run():
    day = datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    cut = xtask("cut", "--state-dir", STATE, "--drop-dir", DROP, "--day", day, *signer())
    print(cut)
    failed = cut is None  # The older manifests still get their proofs.
    for manifest in sorted(MANIFESTS.glob("[0-9]*.json")):
        if (STATE / "proofs" / manifest.name).exists():
            continue
        try:
            if not manifest.with_name(manifest.name + ".ots").exists():
                stamp(manifest)
            elif not complete(manifest):
                failed = True
        except (OSError, subprocess.TimeoutExpired) as error:
            print(f"{manifest.name}: {error}", file=sys.stderr)
            failed = True
    log = STATE / "log.jsonl"
    checked = xtask("check-log", "--log", log, "--witness-config", TRUST)
    print(checked, hashlib.sha256(log.read_bytes()).hexdigest() if log.exists() else "")
    return int(failed or checked is None)


if __name__ == "__main__":
    os.umask(0o077)
    sys.addaudithook(guard)
    if sys.argv[1:2] == ["ots"]:
        client = str(LIB / "venv/bin/ots")
        sys.argv = [client, *sys.argv[2:]]
        runpy.run_path(client, run_name="__main__")
    elif sys.argv[1:] == ["run"]:
        sys.exit(run())
    else:
        sys.exit(__doc__)
