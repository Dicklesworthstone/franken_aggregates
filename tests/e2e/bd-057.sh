#!/usr/bin/env bash
# BD-057, GATE-VERIFY-04: reproduction from the PlanEvidenceBundle on a clean host (§41.2, ADR-VERIFY-07).
#
#   bd-057.sh prepare COMMIT DIR   with a network: put into DIR all that the reproduction may use
#   bd-057.sh run DIR              as root on the runner: reproduce from DIR
#
# `prepare` writes tree/ (the export of COMMIT), archives/ (a pack of each pinned commit, each pinned crate, and
# inputs.json: what this preparer says of them, of the build and of the mirror's receipts), vendor/ and cargo.toml (the
# crates of the three lock files), pins/, rows/ and files.sha256. It leaves its Git repositories in DIR.work. It needs:
#   XTASK_BIN       xtask, built from COMMIT
#   BATTERY_PINS    the folder that lib/build_pin.sh filled with `fa` and `frankensim` (GATE-FA-01, GATE-MATDB-01), and
#                   in it `fquarry-oracles` of COMMIT with its record, as lib/ship.sh writes them (INT-NUM-001)
#   BATTERY_ROWS    the adopted TxDOT tables (GATE-QUAL-01). They may not leave the mirror host, so neither may DIR.
#   MIRROR_DIR      the mirror, for its receipts (default /var/lib/fquarry-mirror/mirror)
#
# `run` starts a systemd unit that has the system's programs (among them a `python3` with SciPy, for INT-NUM-001), the
# pinned Rust toolchain, DIR (read-only) and a new folder DIR.run-…, and nothing else: no other folder of the host and
# no network but loopback. There it builds the programs from tree/ and vendor/, and lib/battery.sh runs the cases of
# crates/xtask/examples/plan_evidence_case.rs, each of which refuses a host with a network, a repository or a
# credential. Two steps are this script's own:
#   copy-to-clean-host   each file of DIR is the one that the preparer listed
#   rebuild              a second build gives the same programs, and the build manifest measured here is the preparer's
# lib/battery.sh describes BATTERY_PRODUCER, BATTERY_WITNESS and BATTERY_VERIFIER.
#
# Exit 5: something is missing. Every other exit is lib/battery.sh's.
set -euo pipefail
SELF="$(realpath "${BASH_SOURCE[0]}")"
umask 022 # the verifier refuses a program that a group may write
CASES=(plan_evidence_case fa_pin_case qual_case matdb_case int_num_case)
PROGRAMS=(xtask fquarry-verify "${CASES[@]/#/examples/}")
stop() { echo "bd-057: $1" >&2; exit "$2"; }

# fetch REPOSITORY COMMIT GIT_DIR: that commit alone, and never a branch. Git computes its id from what it received.
fetch() {
  git init -q --bare "$3"
  git -C "$3" fetch -q --depth 1 --no-tags "$1" "$2"
}

pack() { # REPOSITORY COMMIT GIT_DIR PACK
  fetch "$1" "$2" "$3"
  git -C "$3" rev-list --objects --no-walk "$2" | cut -d ' ' -f 1 | git -C "$3" pack-objects -q --stdout >"$4"
}

prepare() {
  local commit="$1" dir="$2" kind source version name job jobs=()
  local github="https://github.com/Dicklesworthstone" mirror="${MIRROR_DIR:-/var/lib/fquarry-mirror/mirror}"
  : "${XTASK_BIN:?xtask, built from the commit}" "${BATTERY_PINS:?the pinned programs}" "${BATTERY_ROWS:?the tables}"
  export GIT_TERMINAL_PROMPT=0 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
  mkdir "$dir" "$dir.work" || stop "$dir or $dir.work exists already" 5
  dir="$(realpath "$dir")"
  local work="$dir.work"
  mkdir -p "$dir/tree" "$dir/archives/packs" "$dir/archives/crates"
  echo "$commit" >"$dir/commit"
  fetch "$github/franken_aggregates.git" "$commit" "$work/tree.git" || stop "no commit $commit" 5
  git -C "$work/tree.git" archive "$commit" | tar -x -C "$dir/tree"

  python3 -I - "$dir/tree" >"$work/pins" <<'PY'
import pathlib, sys, tomllib
tree = pathlib.Path(sys.argv[1])
read = lambda path: tomllib.loads((tree / path).read_text())
cited = read("crates/fquarry-verify/fixtures/known_answers/gate-verify-04/reproduced.toml")["cited"]
pins = {("pack", each["repository"].split("/")[-1].removesuffix(".git"), each["commit"]) for each in cited}
for pin in (record["pin"] for record in read("franken-stack.lock")["records"]):
    locator, wanted = pin["locator"], pin["commit_or_version"]
    if "#" in locator:
        pins.add(("crate", locator.split("#")[1], wanted.removeprefix("=")))
    else:  # a version of a repository stands for the commit that it was checked at
        commit = pin["evidence_status"]["CheckedAtPinnedSource"]["pin"] if wanted.startswith("=") else wanted
        pins.add(("pack", locator.split("/")[-1].removesuffix(".git"), commit))
for pin in sorted(pins):
    print(*pin)
PY
  while read -r kind source version; do
    if [[ "$kind" == pack ]]; then
      name="$source-${version:0:8}"
      pack "$github/$source.git" "$version" "$work/$name.git" "$dir/archives/packs/$name.pack" &
    else
      name="$source-$version.crate"
      curl -fsS --retry 3 --user-agent fquarry-preparer --output "$dir/archives/crates/$name" \
        "https://static.crates.io/crates/$source/$name" &
    fi
    jobs+=("$!")
  done <"$work/pins"
  for job in "${jobs[@]}"; do wait "$job" || stop "an archive could not be fetched" 5; done

  cd "$dir/tree"
  cargo vendor --locked --versioned-dirs --sync ingest/Cargo.toml --sync oracle/Cargo.toml "$dir/vendor" \
    >"$dir/cargo.toml"
  "$XTASK_BIN" check-allowlist --runner-kind rch --runner-host "$(hostname)" --manifest-out "$work/manifest.json" \
    >"$work/check-allowlist.out" || stop "no build manifest: $(tail -c 600 "$work/check-allowlist.out")" 8
  python3 -I - "$dir/archives" "$work" "$mirror" "$XTASK_BIN" "$(rustc -vV | sed -n 's/^host: //p')" <<'PY'
import hashlib, json, pathlib, subprocess, sys
archives, work, mirror = map(pathlib.Path, sys.argv[1:4])
xtask, triple = sys.argv[4:]
said = {}
for kind, source, version in map(str.split, (work / "pins").read_text().splitlines()):
    path = f"packs/{source}-{version[:8]}.pack" if kind == "pack" else f"crates/{source}-{version}.crate"
    digest = subprocess.run([xtask, "check-rider", "blake3", "--file", archives / path], check=True,
                            capture_output=True, text=True).stdout.strip()
    said[path] = {"digest": digest, "identity": version if kind == "pack" else f"{source} ={version}"}
receipts = {}
for path in sorted((mirror / "receipts").glob("*.json")):
    receipt = json.loads(path.read_text())
    if "Unavailable" not in receipt["outcome"]:  # the mirror's digest is over this encoding
        encoded = json.dumps(receipt, separators=(",", ":"), ensure_ascii=False).encode()
        receipts[receipt["source_id"]] = hashlib.sha256(encoded).hexdigest()
if not receipts:
    sys.exit(f"{mirror} has no receipt of a captured source")
inputs = {"archives": said, "target_triple": triple, "receipts": receipts,
          "manifest": json.loads((work / "manifest.json").read_text())}
(archives / "inputs.json").write_text(json.dumps(inputs, indent=1, sort_keys=True) + "\n")
PY
  cp -R "$BATTERY_PINS" "$dir/pins"
  cp -R "$BATTERY_ROWS" "$dir/rows"
  cd "$dir"
  find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum >"$work/files.sha256"
  cp "$work/files.sha256" files.sha256
  echo "bd-057: $dir holds $(wc -l <files.sha256) files for commit $commit"
}

run() {
  local dir toolchain path name binds=() env=()
  dir="$(realpath "$1")"
  local run
  run="$dir.run-$(date -u +%Y%m%dT%H%M%SZ)"
  mkdir "$run"
  toolchain="$(cd "$dir/tree" && dirname "$(dirname "$(rustup which rustc)")")" || stop "no pinned toolchain" 5
  for path in bin sbin lib lib64; do [[ ! -L "/$path" ]] || binds+=(-p "BindReadOnlyPaths=/usr/$path:/$path"); done
  # What the programs of /usr need of /etc: users, sudo, the linker's cache and the C compiler's alternatives.
  for path in passwd group shadow sudoers sudoers.d pam.d security login.defs nsswitch.conf ld.so.cache alternatives \
    hostname; do
    [[ ! -e "/etc/$path" ]] || binds+=(-p "BindReadOnlyPaths=/etc/$path")
  done
  for name in BATTERY_PRODUCER BATTERY_WITNESS BATTERY_VERIFIER; do
    [[ -z "${!name:-}" ]] || env+=("--setenv=$name=${!name}")
  done
  systemd-run --quiet --pipe --wait --collect -p PrivateNetwork=yes -p TemporaryFileSystem=/ -p MountAPIVFS=yes \
    -p PrivateTmp=yes -p PrivateDevices=yes -p BindReadOnlyPaths=/usr "${binds[@]}" \
    -p "BindReadOnlyPaths=$toolchain $dir" -p "BindPaths=$run" --setenv="PATH=$toolchain/bin:/usr/bin:/bin" \
    --setenv="CLEAN_DIR=$dir" --setenv="CLEAN_RUN=$run" ${env[@]+"${env[@]}"} --working-directory="$run" \
    /usr/bin/bash "$dir/tree/tests/e2e/bd-057.sh" clean
}

build() { # no debug information, because the verifier reads no program over 64 MiB
  (cd "$CLEAN_DIR/tree" && CARGO_HOME="$CLEAN_RUN/cargo-home" CARGO_PROFILE_DEV_DEBUG=0 cargo build --locked \
    --offline --target-dir "$CLEAN_RUN/target" -p xtask -p fquarry-verify --bins "${CASES[@]/#/--example=}")
}

clean() {
  local program
  mkdir -p "$CLEAN_RUN/cargo-home" "$CLEAN_RUN/programs/examples"
  cp "$CLEAN_DIR/cargo.toml" "$CLEAN_RUN/cargo-home/config.toml"
  build || stop "the programs do not build from the evidence" 8
  for program in "${PROGRAMS[@]}"; do cp "$CLEAN_RUN/target/debug/$program" "$CLEAN_RUN/programs/$program"; done
  mv "$CLEAN_RUN/target" "$CLEAN_RUN/target.first" # so that `rebuild` starts from nothing at the same path
  export BATTERY_BIN_DIR="$CLEAN_RUN/programs" BATTERY_OUT="$CLEAN_RUN/out" BATTERY_TREE="$CLEAN_DIR/tree" \
    BATTERY_ARCHIVES="$CLEAN_DIR/archives" BATTERY_PINS="$CLEAN_DIR/pins" BATTERY_ROWS="$CLEAN_DIR/rows" \
    BATTERY_CASE_DETAILS="clean_host=/report/host resolution=/report/resolution"
  BATTERY_COMMIT="$(cat "$CLEAN_DIR/commit")" BATTERY_RUN_ID="bd-057-${CLEAN_RUN##*.run-}" \
    bash "$CLEAN_DIR/tree/tests/e2e/lib/battery.sh" run gate-verify-04 plan_evidence_case \
    copy-to-clean-host,rebuild bash "$SELF"
}

rebuild() {
  local program
  build
  for program in "${PROGRAMS[@]}"; do cmp "$CLEAN_RUN/target/debug/$program" "$CLEAN_RUN/programs/$program"; done
  python3 -I - "$CLEAN_DIR/archives/inputs.json" "$CLEAN_RUN/out/manifest.json" <<'PY'
import json, sys
prepared, here = json.load(open(sys.argv[1]))["manifest"], json.load(open(sys.argv[2]))
differ = [key for key in prepared.keys() | here.keys()
          if key not in ("allowlisted_env", "runner") and prepared.get(key) != here.get(key)]
if differ:
    print(f"the preparer's build manifest differs in {sorted(differ)}", file=sys.stderr)
    sys.exit(8)
print(json.dumps({"same": sorted(prepared.keys() - {"allowlisted_env", "runner"}), "runner": here["runner"]}))
PY
}

case "${1:-}" in
  prepare) prepare "${2:?commit}" "${3:?new folder}" ;;
  run) run "${2:?the folder that prepare filled}" ;;
  clean) clean ;;
  copy-to-clean-host) cd "$CLEAN_DIR" && sha256sum --check --strict --quiet files.sha256 && wc -l files.sha256 ;;
  rebuild) rebuild ;;
  *) stop "prepare COMMIT DIR | run DIR" 2 ;;
esac
