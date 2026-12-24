#!/usr/bin/env bash
# Builds one pinned sibling program from its exact commit (BD-015, GATE-VERIFY-03, ADR-VERIFY-03).
#
#   build_pin.sh fa|frankensim WORK_DIR OUT_DIR [ARCHIVE.pack]
#
# `fa` is franken_accounting's command line, which BD-016 runs as a Worker. `frankensim` is FrankenSim's `xtask`, whose
# `matdb-pack` BD-021.08 runs as an Oracle. Neither enters a Cargo closure of this repository (INV-P7).
#
# The source is the full commit from the public remote, else from the archive, and never a branch or HEAD. Git computes
# the commit id from the bytes it received, so a tree that differs has another id. The build uses the pin's own
# toolchain and its dev profile without debug information, which every reader of the program would hash too. No build
# setting of the caller reaches it.
#
# FrankenSim's committed Cargo.lock does not satisfy its own manifests at the pin, so `--locked` cannot build it. Its
# program links only packages of its own tree, which the commit fixes; a package from elsewhere is refused below. Cargo
# still reads the manifests of the sibling repositories that other FrankenSim packages name. SIBLINGS are the commits
# whose versions that lock records.
#
# Writes OUT_DIR/<component> and OUT_DIR/<component>.build.json, and for FrankenSim the public-domain material card
# that its smoke call packs, in OUT_DIR/frankensim.card. WORK_DIR must be new.
# Exit 0: built. 5: no source, toolchain or network. 8: the source or the closure is not the pinned one.
set -euo pipefail

COMPONENT="${1:?fa or frankensim}" WORK="${2:?work folder}" OUT="${3:?output folder}" ARCHIVE="${4:-}"
GITHUB="https://github.com/Dicklesworthstone"
stop() { echo "build_pin $COMPONENT: $1" >&2; exit "$2"; }
sha256() { python3 -I -c 'import hashlib,sys; print(hashlib.file_digest(open(sys.argv[1],"rb"),"sha256").hexdigest())' "$1"; }

case "$COMPONENT" in
  fa)
    REPO=franken_accounting COMMIT=455fd0fd5f3a4b512f54685e96249924362e4385
    TOOLCHAIN=nightly-2026-08-31 PACKAGE=fa-cli PROGRAM=fa LOCKED=(--locked) SIBLINGS=()
    ;;
  frankensim)
    REPO=frankensim COMMIT=1db0c116997d5a8fcbd06483c1ecb48b9de44578
    TOOLCHAIN=nightly-2026-07-06 PACKAGE=xtask PROGRAM=xtask LOCKED=()
    SIBLINGS=(
      asupersync=899b906601be75b45a8e61a5cfe7c53449cff316
      franken_networkx=9e8e46138b9e90c7491656c1e782d2f974166e59
      franken_numpy=b1b905e5a058f98acad3aa8b6a94098ebaf93ccd
      frankenscipy=40a0e72fd87c6214b1194417689e640db275b805
      frankensqlite=caa779b53045954491f14a99cc4a56248492741b
      frankentorch=c3f8b825d9c1012cad357efc6158d648b6b06ccd
    )
    ;;
  *) stop "unknown component" 2 ;;
esac

mkdir "$WORK" || stop "the work folder exists already" 5
mkdir -p "$OUT"
WORK="$(cd "$WORK" && pwd)" OUT="$(cd "$OUT" && pwd)"
export GIT_TERMINAL_PROMPT=0 GIT_LFS_SKIP_SMUDGE=1 GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1

# checkout REPO COMMIT [ARCHIVE]: the tree of that commit in $WORK/REPO. Sets SOURCE to where it came from.
checkout() {
  local dir="$WORK/$1" commit="$2" archive="${3:-}" head changes
  git init -q "$dir"
  if git -C "$dir" fetch -q --depth 1 --no-tags "$GITHUB/$1.git" "$commit"; then
    SOURCE="$GITHUB/$1.git"
  elif [[ -n "$archive" ]]; then
    git -C "$dir" index-pack --stdin --fsck-objects <"$archive" >/dev/null || stop "$archive is no valid pack" 8
    echo "$commit" >"$dir/.git/shallow"
    SOURCE="archive:sha256:$(sha256 "$archive")"
  else
    stop "$1 $commit: neither the remote nor an archive has it" 5
  fi
  git -C "$dir" checkout -q --detach "$commit" || stop "$1 has no commit $commit" 8
  head="$(git -C "$dir" rev-parse HEAD)" || stop "$1 has no HEAD" 8
  changes="$(git -C "$dir" status --porcelain)" || stop "the state of $1 cannot be read" 8
  [[ "$head" == "$commit" && -z "$changes" ]] || stop "the tree of $1 is not $commit" 8
}

for sibling in ${SIBLINGS[@]+"${SIBLINGS[@]}"}; do
  checkout "${sibling%%=*}" "${sibling#*=}"
done
checkout "$REPO" "$COMMIT" "$ARCHIVE"
LOCK_SHA256="$(sha256 "$WORK/$REPO/Cargo.lock")"

# Nothing of the caller's build settings reaches Cargo.
while IFS='=' read -r name _; do
  case "$name" in CARGO_HOME) ;; CARGO* | RUSTC* | RUSTFLAGS | RUSTDOC* | RUSTUP_TOOLCHAIN) unset "$name" ;; esac
done < <(env)
export CARGO_TARGET_DIR="$WORK/target" CARGO_PROFILE_DEV_DEBUG=0 RUSTUP_AUTO_INSTALL=0
cd "$WORK/$REPO"
RUSTC="$(rustc "+$TOOLCHAIN" -vV)" || stop "toolchain $TOOLCHAIN is not installed" 5
cargo "+$TOOLCHAIN" build ${LOCKED[@]+"${LOCKED[@]}"} -j "${BUILD_PIN_JOBS:-2}" -p "$PACKAGE" --bin "$PROGRAM" ||
  stop "the build failed" 8

cargo "+$TOOLCHAIN" metadata ${LOCKED[@]+"${LOCKED[@]}"} --format-version 1 >"$WORK/metadata.json"
cp "$CARGO_TARGET_DIR/debug/$PROGRAM" "$OUT/$COMPONENT"
[[ "$COMPONENT" != frankensim ]] || cp -R data/matdb/seed-v1/copper-c11000-mil-hdbk-698a "$OUT/frankensim.card"
python3 -I - "$WORK/metadata.json" "$OUT/$COMPONENT" "$COMPONENT" "$COMMIT" "$SOURCE" "$TOOLCHAIN" "$RUSTC" "$PACKAGE" \
  "$LOCK_SHA256" "$(hostname)" "${LOCKED[*]:-unlocked}" ${SIBLINGS[@]+"${SIBLINGS[@]}"} <<'PY' || exit 8
import hashlib, json, os, sys

meta, program, component, commit, source, toolchain, rustc, package, lock, host, locked, *siblings = sys.argv[1:]
d = json.load(open(meta))
packages = {p["id"]: p for p in d["packages"]}
nodes = {n["id"]: n for n in d["resolve"]["nodes"]}
root = next(p for p in d["workspace_members"] if packages[p]["name"] == package)

# What the program links: normal and build dependencies, not the tests' ones.
closure, todo = set(), [root]
while todo:
    at = todo.pop()
    if at not in closure:
        closure.add(at)
        todo += [e["pkg"] for e in nodes[at]["deps"] if any(k["kind"] != "dev" for k in e["dep_kinds"])]
tree = d["workspace_root"] + os.sep
outside = sorted(
    f'{packages[p]["name"]} {packages[p]["version"]}'
    for p in closure
    if packages[p]["source"] is None and not packages[p]["manifest_path"].startswith(tree)
)
fetched = sum(packages[p]["source"] is not None for p in closure)
if outside or (locked == "unlocked" and fetched):
    sys.exit(f"the commit does not fix {outside or fetched} of {component}'s closure")

data = open(program, "rb").read()
record = {
    "schema": "fquarry.pinned_build.v1",
    "component": component,
    "commit": commit,
    "source": source,
    "resolution_only_siblings": sorted(siblings),
    "toolchain": toolchain,
    "rustc": rustc.splitlines(),
    "target_triple": next(l.split()[1] for l in rustc.splitlines() if l.startswith("host:")),
    "profile": "dev, debug=0",
    "package": package,
    "features": sorted(f'{packages[p]["name"]}/{f}' for p in closure for f in nodes[p]["features"]),
    "packages": len(closure),
    "packages_fetched": fetched,
    "cargo_lock_sha256": lock,
    "locked": locked != "unlocked",
    "program_sha256": hashlib.sha256(data).hexdigest(),
    "program_bytes": len(data),
    "runner_host": host,
}
with open(program + ".build.json", "w") as f:
    json.dump(record, f, indent=1, sort_keys=True)
    f.write("\n")
print(json.dumps({k: record[k] for k in ("component", "commit", "source", "program_sha256", "packages")}))
PY
