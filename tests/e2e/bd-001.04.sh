#!/usr/bin/env bash
# BD-001.04 standalone smoke log: one commit where check, clippy, formatting and every test pass.
#
#   bd-001.04.sh digest [commit]          print the digest of the commit's sources (needs git)
#   bd-001.04.sh run <digest> <step...>   run steps in this checkout and print one RECORD line for each
#   bd-001.04.sh merge <commit> <log...>  collect the RECORD lines; every step once, each one good
#
# The steps take hours on one machine, so parts of the list run on several workers at the same time. A worker
# gets no `.git`, so `run` compares the digest of its files with the commit's, before the first step and after
# the last one. `web/`, `target/`, `out/` and dot files do not count: no Rust target reads them.
#
# A test step needs a temporary folder outside every git checkout (TMPDIR). `root-only-m2` needs root. The
# planted steps work on a copy and must fail for the planted reason. Every exit code is the observed one.
# The script writes no verdict: BD-068 checks the log at M0.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
REPO_ROOT="$PWD"

MAIN_CRATES=(fquarry-wire fquarry-core fquarry-ledger fquarry-runtime fquarry-sealer fquarry-verify fquarry-cli xtask)
INGEST_CRATES=(fquarry-mirror fquarry-ingest)
ORACLE_CRATES=(fquarry-oracles)
STEPS=(check-main check-ingest clippy-main clippy-ingest fmt)
for crate in "${MAIN_CRATES[@]}" "${INGEST_CRATES[@]}" "${ORACLE_CRATES[@]}"; do STEPS+=("test-$crate"); done
STEPS+=(root-only-m2 planted-unformatted planted-unused-field planted-broken-example)

# source_digest [commit]: SHA-256 over "<git blob id> <path>" of every source file, from git or from disk.
source_digest() {
  python3 -I - "$@" <<'PY'
import hashlib
import os
import subprocess
import sys

SKIP = {"web", "target", "out", "__pycache__"}


def counts(path):
    return not any(part in SKIP or part.startswith(".") for part in path.split("/"))


rows = []
if len(sys.argv) > 1:
    tree = subprocess.run(["git", "ls-tree", "-r", "-z", sys.argv[1]], check=True, capture_output=True, text=True).stdout
    for entry in filter(None, tree.split("\0")):
        meta, path = entry.split("\t", 1)
        if counts(path):
            rows.append(f"{meta.split()[2]} {path}")
else:
    for folder, names, files in os.walk("."):
        base = os.path.relpath(folder, ".")
        names[:] = [name for name in names if counts(name)]
        for name in files:
            path = name if base == "." else f"{base}/{name}"
            if counts(path):
                raw = open(path, "rb").read()
                rows.append(f"{hashlib.sha1(b'blob %d\0' % len(raw) + raw).hexdigest()} {path}")
print(hashlib.sha256("\n".join(sorted(rows)).encode()).hexdigest())
PY
}

now_ms() { python3 -c 'import time; print(time.time_ns() // 1000000)'; }

# run_step <step> <command...>: run it, then print the record. WANT_EXIT is 0 or "nonzero"; WANT_TEXT must
# appear in the output; COUNT=1 adds the test counts and asks for at least one passed and none failed.
run_step() {
  local step="$1" output="$WORK/$1.log" start ms code=0 counts=null problem=""
  shift
  start="$(now_ms)"
  "$@" >"$output" 2>&1 || code=$?
  ms=$(($(now_ms) - start))
  if [[ "$WANT_EXIT" == 0 && "$code" != 0 ]]; then
    problem="exit $code"
  elif [[ "$WANT_EXIT" == nonzero && "$code" == 0 ]]; then
    problem="the planted fault was not found"
  elif [[ -n "$WANT_TEXT" ]] && ! grep -qF -- "$WANT_TEXT" "$output"; then
    problem="the output does not hold: $WANT_TEXT"
  fi
  if [[ "$COUNT" == 1 ]]; then
    counts="$(awk '/^test result: /{p += $4; f += $6; i += $8} END {printf "{\"passed\":%d,\"failed\":%d,\"ignored\":%d}", p, f, i}' "$output")"
    [[ -n "$problem" ]] || jq -e '.passed > 0 and .failed == 0' <<<"$counts" >/dev/null || problem="counts $counts"
  fi
  if [[ -n "$problem" ]]; then
    FAILED=1
    echo "--- $step: $problem"
    grep -E "^error|^warning: unused|FAILED|panicked at|^Diff in|^test result: FAILED" "$output" | head -60 || true
  fi
  printf 'RECORD '
  jq -cn --arg run_id "$RUN_ID" --arg step "$step" --arg command "$*" \
    --arg argv_digest "$(printf '%s\0' "$@" | b3sum --no-names)" --argjson exit_code "$code" --argjson duration_ms "$ms" \
    --arg output "$(b3sum --no-names "$output")" --arg inputs "$DIGEST" --arg worker "$(hostname) $(id -un) $(uname -m)" \
    --arg rustc "$RUSTC" --argjson counts "$counts" --arg problem "$problem" \
    '{run_id: $run_id, step: $step, world: "Reality", command: $command, argv_digest: $argv_digest,
      exit_code: $exit_code, refusal_code: null, duration_ms: $duration_ms, output_digests: {output: $output},
      inputs_digest: $inputs, detail: {worker: $worker, rustc: $rustc, counts: $counts,
      problem: (if $problem == "" then null else $problem end)}}'
}

# A copy of the sources with one planted fault. Cargo reads fquarry-wire there; it has no local dependency.
planted_copy() {
  PLANT="$WORK/$1"
  mkdir "$PLANT"
  tar --exclude=./target --exclude=./ingest --exclude=./oracle --exclude=./web --exclude=./out --exclude=./planning \
    --exclude='./.*' -cf - . | tar -xf - -C "$PLANT"
}

run_one() {
  local step="$1" crate manifest
  WANT_EXIT=0 WANT_TEXT="" COUNT=0
  RUSTC="$(rustc -V)"
  case "$step" in
    check-main) run_step "$step" cargo check --locked -j "$JOBS" --workspace --all-targets --keep-going ;;
    check-ingest) run_step "$step" cargo check --locked -j "$JOBS" --manifest-path ingest/Cargo.toml --workspace --all-targets --keep-going ;;
    clippy-main) run_step "$step" cargo clippy --locked -j "$JOBS" --workspace --all-targets --keep-going -- -D warnings ;;
    clippy-ingest) run_step "$step" cargo clippy --locked -j "$JOBS" --manifest-path ingest/Cargo.toml --workspace --all-targets --keep-going -- -D warnings ;;
    fmt) run_step "$step" bash -ec 'for dir in . ingest oracle; do (cd "$dir" && cargo fmt --all -- --check); done' ;;
    root-only-m2)
      [[ "$(id -u)" == 0 ]] || { echo "bd-001.04: root-only-m2 needs root" >&2; exit 5; }
      COUNT=1
      WANT_TEXT="test m2_trust_root_parent_directory_owned_by_another_uid_is_refused_exit_7 ... ok"
      run_step "$step" cargo test --locked -j "$JOBS" -p fquarry-verify --test verify_unit m2_
      ;;
    planted-unformatted)
      planted_copy "$step-src"
      printf 'pub fn  planted( ){}\n' >>"$PLANT/crates/fquarry-wire/src/lib.rs"
      WANT_EXIT=nonzero WANT_TEXT="crates/fquarry-wire/src/lib.rs"
      run_step "$step" cargo fmt --manifest-path "$PLANT/Cargo.toml" --all -- --check
      ;;
    planted-unused-field)
      planted_copy "$step-src"
      printf '\nstruct Planted {\n    planted_field: u8,\n}\n\npub fn planted() -> usize {\n    std::mem::size_of_val(&Planted { planted_field: 1 })\n}\n' \
        >>"$PLANT/crates/fquarry-wire/src/lib.rs"
      WANT_EXIT=nonzero WANT_TEXT="field \`planted_field\` is never read"
      run_step "$step" cargo clippy --locked -j "$JOBS" --manifest-path "$PLANT/Cargo.toml" -p fquarry-wire -- -D warnings
      ;;
    planted-broken-example)
      planted_copy "$step-src"
      printf 'fn main() {\n    let _planted: String = 1;\n}\n' >"$PLANT/crates/fquarry-wire/examples/planted.rs"
      WANT_EXIT=nonzero WANT_TEXT="could not compile \`fquarry-wire\` (example \"planted\")"
      run_step "$step" cargo check --locked -j "$JOBS" --manifest-path "$PLANT/Cargo.toml" -p fquarry-wire --all-targets --keep-going
      ;;
    test-*)
      crate="${step#test-}" manifest=.
      [[ " ${INGEST_CRATES[*]} " != *" $crate "* ]] || manifest=ingest
      [[ " ${ORACLE_CRATES[*]} " != *" $crate "* ]] || manifest=oracle
      COUNT=1
      cd "$manifest" # the toolchain file is chosen by the working folder
      RUSTC="$(rustc -V)"
      run_step "$step" cargo test --locked -j "$JOBS" --no-fail-fast -p "$crate"
      cd "$REPO_ROOT"
      ;;
  esac
}

case "${1:-}" in
  digest) source_digest "$(git rev-parse --verify "${2:-HEAD}^{commit}")" ;;
  run)
    DIGEST="${2:?digest}"
    shift 2
    for step in "$@"; do
      [[ " ${STEPS[*]} " == *" $step "* ]] || { echo "bd-001.04: unknown step $step" >&2; exit 2; }
    done
    [[ "$(source_digest)" == "$DIGEST" ]] || { echo "bd-001.04: these files are not the named commit" >&2; exit 8; }
    type b3sum jq >/dev/null || { echo "bd-001.04: b3sum and jq are needed for the records" >&2; exit 5; }
    unset RUSTUP_TOOLCHAIN
    JOBS="${JOBS:-2}" FAILED=0
    RUN_ID="${RUN_ID:-bd-001.04-$(date -u +%Y%m%dT%H%M%SZ)}"
    # Tests open Unix sockets below TMPDIR and add up to 18 bytes to it. Linux allows 107; a worker's folder is longer.
    : "${TMPDIR:=/tmp}"
    ((${#TMPDIR} <= 80)) || export TMPDIR=/var/tmp
    WORK="$(mktemp -d "$TMPDIR/fquarry-bd-001.04.XXXXXX")"
    for step in "$@"; do run_one "$step"; done
    [[ "$(source_digest)" == "$DIGEST" ]] || { echo "bd-001.04: the files changed during the run" >&2; exit 8; }
    ((FAILED == 0)) || exit 8
    ;;
  merge)
    DIGEST="$(source_digest "$(git rev-parse --verify "${2:?commit}^{commit}")")"
    shift 2
    OUT="${BD00104_OUT_DIR:-out/bd-001.04/$(date -u +%Y%m%dT%H%M%SZ)}"
    mkdir -p "$OUT"
    WANT="$(printf '%s\n' "${STEPS[@]}" | jq -Rnc '[inputs]')"
    # The declared order, whatever worker finished first.
    sed -n 's/^RECORD //p' "$@" | jq -c --slurp --argjson want "$WANT" \
      'sort_by(.step as $s | $want | index($s)) | .[]' >"$OUT/smoke.jsonl"
    jq -e --slurp --argjson want "$WANT" --arg digest "$DIGEST" \
      'map(.step) == $want and all(.[]; .inputs_digest == $digest and .detail.problem == null)' "$OUT/smoke.jsonl" >/dev/null || {
      echo "bd-001.04: a step is missing, repeated, failed or ran on other sources" >&2
      jq -r --arg digest "$DIGEST" '"\(.step) \(.detail.problem // "ok") \(if .inputs_digest == $digest then "" else "OTHER SOURCES" end)"' "$OUT/smoke.jsonl" >&2
      exit 8
    }
    jq -r --slurp '"tests in the main closure: \([.[] | select(.step | test("^test-(fquarry-(wire|core|ledger|runtime|sealer|verify|cli)|xtask)$")) | .detail.counts | .passed + .failed + .ignored] | add)"' "$OUT/smoke.jsonl"
    echo "smoke log: $OUT/smoke.jsonl"
    ;;
  *) echo "usage: bd-001.04.sh digest [commit] | run <digest> <step...> | merge <commit> <log...>" >&2; exit 2 ;;
esac
