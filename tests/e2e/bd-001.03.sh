#!/usr/bin/env bash
# BD-001.03 standalone smoke log: one exact stable Rust version in the main and ingest closures.
#
# Preregistered steps, in this order:
#   1. check-main        `xtask check-stack-use` on a copy without `ingest/`; exit 0
#   2. check-ingest      the same on this checkout, where `ingest/rust-toolchain.toml` is required; exit 0
#   3. build-aarch64     `cargo build -v --locked -p fquarry-runtime` on a Mac worker; exit 0
#   4. build-x86_64      the same on a Linux worker; exit 0
#   5. floating-channel  the copy with the old `channel = "stable"` file; exit 8, FQUARRY-REF-530
#
# Both builds use the same commit (BD00103_COMMIT, default HEAD) and no RUSTUP_TOOLCHAIN. A build counts
# only if its log shows the pinned rustc compiling `fquarry_runtime`. Every exit code is the observed one.
# Needs XTASK_BIN, a prebuilt `xtask` for this host. It writes no verdict: BD-068 checks the log at M0.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
XTASK_BIN="${XTASK_BIN:?set XTASK_BIN to a prebuilt xtask}"
COMMIT="$(git rev-parse --verify "${BD00103_COMMIT:-HEAD}^{commit}")"
RUN_ID="${RUN_ID:-bd-001.03-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD00103_OUT_DIR:-out/bd-001.03/$RUN_ID}"
LOG="$OUT/smoke.jsonl"
unset RUSTUP_TOOLCHAIN
mkdir -p "$OUT"
if [[ -e "$LOG" ]]; then
  echo "bd-001.03: $LOG exists; use a new RUN_ID" >&2
  exit 5
fi

PIN="$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)"
INPUTS="$(cat rust-toolchain.toml ingest/rust-toolchain.toml Cargo.lock ingest/Cargo.lock | b3sum --no-names)"
FAILED=0

now_ms() { python3 -c 'import time; print(time.time_ns() // 1000000)'; }

# record <step> <expected exit> <expected refusal or ""> <exit> <ms> <output file> <problem or ""> <command...>
record() {
  local step="$1" want_exit="$2" want_refusal="$3" code="$4" ms="$5" output="$6" problem="$7"
  shift 7
  local refusal
  refusal="$(jq -r '.refusal_code // empty' "$output" 2>/dev/null || true)"
  if [[ "$code" != "$want_exit" ]]; then
    problem="exit $code, expected $want_exit. $problem"
  elif [[ "$refusal" != "$want_refusal" ]]; then
    problem="refusal '$refusal', expected '$want_refusal'. $problem"
  fi
  [[ -z "$problem" ]] || FAILED=1
  jq -cn --arg run_id "$RUN_ID" --arg step "$step" --arg command "$*" \
    --arg argv_digest "$(printf '%s\0' "$@" | b3sum --no-names)" \
    --argjson exit_code "$code" --arg refusal "$refusal" --argjson duration_ms "$ms" \
    --arg output "$(b3sum --no-names "$output")" --arg inputs "$INPUTS" --arg commit "$COMMIT" \
    --arg pin "$PIN" --arg problem "$problem" \
    '{run_id: $run_id, step: $step, world: "Reality", command: $command, argv_digest: $argv_digest,
      exit_code: $exit_code, refusal_code: (if $refusal == "" then null else $refusal end),
      duration_ms: $duration_ms, output_digests: {output: $output}, inputs_digest: $inputs,
      detail: {commit: $commit, pinned_channel: $pin, problem: (if $problem == "" then null else $problem end)}}' \
    >>"$LOG"
  printf '%-17s exit %s %s %s\n' "$step" "$code" "$refusal" "$problem"
}

RC=0
MS=0
observe() { # <output file> <command...>
  local output="$1" start
  shift
  start="$(now_ms)"
  RC=0
  "$@" >"$output" 2>"$output.stderr" || RC=$?
  MS=$(($(now_ms) - start))
}

stack_check() { # <root>
  STACK=("$XTASK_BIN" check-stack-use --root "$1" --runner-kind "${FQUARRY_RUNNER_KIND:-DsrHost}"
    --runner-host "${FQUARRY_RUNNER_HOST:-$(hostname -s)}")
}

# The check reads manifests, locks and registries only, so the copies hold nothing else.
COPY="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-001.03.XXXXXX")"
git ls-files -z -- '*.toml' '*.lock' ':!ingest' ':!oracle' ':!web' ':!planning' |
  tar --null -T - -cf - | tar -xf - -C "$COPY"

stack_check "$COPY"
observe "$OUT/check-main.json" "${STACK[@]}"
record check-main 0 "" "$RC" "$MS" "$OUT/check-main.json" "" "${STACK[@]}"

stack_check "$REPO_ROOT"
observe "$OUT/check-ingest.json" "${STACK[@]}"
record check-ingest 0 "" "$RC" "$MS" "$OUT/check-ingest.json" "" "${STACK[@]}"

build() { # <step> <target> [rch options...]
  local step="$1" target="$2" problem=""
  shift 2
  local command=(rch exec "$@" --clean-overlay --base "$COMMIT" --no-overlay --
    cargo build -v --locked -j 2 -p fquarry-runtime --target "$target")
  observe "$OUT/$step.log" env RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary "${command[@]}"
  cat "$OUT/$step.log.stderr" >>"$OUT/$step.log"
  if ! grep -q "toolchains/$PIN-$target/bin/rustc --crate-name fquarry_runtime " "$OUT/$step.log"; then
    problem="the log does not show rustc $PIN compiling fquarry_runtime"
  fi
  record "$step" 0 "" "$RC" "$MS" "$OUT/$step.log" "$problem" "${command[@]}"
}
build build-aarch64 aarch64-apple-darwin --worker "${BD00103_MAC_WORKER:-mac-mini-max}"
build build-x86_64 x86_64-unknown-linux-gnu

printf '[toolchain]\nchannel = "stable"\n' >"$COPY/rust-toolchain.toml"
stack_check "$COPY"
observe "$OUT/floating-channel.json" "${STACK[@]}"
KINDS="$(jq -r '[.violations[].kind] | join(",")' "$OUT/floating-channel.json" 2>/dev/null || true)"
PROBLEM=""
[[ "$KINDS" == "FloatingToolchainPin" ]] || PROBLEM="violations '$KINDS', expected only FloatingToolchainPin"
record floating-channel 8 FQUARRY-REF-530 "$RC" "$MS" "$OUT/floating-channel.json" "$PROBLEM" "${STACK[@]}"

STEPS="$(jq -r .step "$LOG" | paste -sd, -)"
if [[ "$STEPS" != "check-main,check-ingest,build-aarch64,build-x86_64,floating-channel" ]]; then
  echo "bd-001.03: wrong step list: $STEPS" >&2
  FAILED=1
fi
echo "smoke log: $LOG"
((FAILED == 0)) || exit 8
