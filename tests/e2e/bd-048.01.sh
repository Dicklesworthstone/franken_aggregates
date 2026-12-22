#!/usr/bin/env bash
# BD-048.01 standalone smoke log: commitment manifest, witness signature, outside time proof.
#
# Offline. The fixture holds two synthetic forecasts, the real OpenTimestamps files of the two manifests
# that hold them, and public block headers. A manifest's bytes depend only on its entries, so a throwaway
# key made here rebuilds the stamped manifests exactly and the real proofs apply to them. The key and every
# record it signs stay in a temporary folder and prove nothing outside this test.
#
# Preregistered steps, in this order:
#   1. manifest            cut manifest 1; its digest is the stamped one; exit 0
#   2. sign                read the log with the witness's public key; exit 0
#   3. verify-anchor       recompute the upper time bound of manifest 1; exit 0
#   4. broken-link         13 real headers, one of them out of place; exit 8
#   5. cheap-chain         13 linked headers above the right root at an easy target; exit 8
#   6. late-proof          a real proof for a forecast whose deadline had passed; exit 8
#   7. duplicate-sequence  a signed, correctly linked log line that repeats manifest 1; exit 8
#   8. forecast-accept     the forecast check with record and time evidence; exit 0
#   9. forecast-refuse     the same without the time evidence; exit 8
# Every refusal is FQUARRY-REF-308 and must name its own reason. Every exit code is the observed one.
# Needs XTASK_BIN, a prebuilt `xtask` for this host. It writes no verdict: BD-068 checks the log at M0.
set -euo pipefail
umask 077

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
XTASK_BIN="${XTASK_BIN:?set XTASK_BIN to a prebuilt xtask}"
FIXTURE=crates/xtask/tests/fixtures/time_witness
RUN_ID="${RUN_ID:-bd-048.01-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD04801_OUT_DIR:-out/bd-048.01/$RUN_ID}"
LOG="$OUT/smoke.jsonl"
mkdir -p "$OUT"
if [[ -e "$LOG" ]]; then
  echo "bd-048.01: $LOG exists; use a new RUN_ID" >&2
  exit 5
fi
WORK="$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd-048.01.XXXXXX")"
INPUTS="$(cat "$FIXTURE"/*/* | b3sum --no-names)"
FAILED=0

now_ms() { python3 -c 'import time; print(time.time_ns() // 1000000)'; }

# step <name> <expected exit> <text the answer must hold> <command...>
step() {
  local name="$1" want_exit="$2" want_text="$3" output="$OUT/$1.json" start ms code=0 refusal want_refusal="" problem=""
  shift 3
  start="$(now_ms)"
  "$@" >"$output" 2>"$output.stderr" || code=$?
  ms=$(($(now_ms) - start))
  refusal="$(jq -r '.refusal_code // empty' "$output" 2>/dev/null || true)"
  [[ "$want_exit" == 0 ]] || want_refusal=FQUARRY-REF-308
  if [[ "$code" != "$want_exit" || "$refusal" != "$want_refusal" ]]; then
    problem="exit $code '$refusal', expected $want_exit '$want_refusal'"
  elif ! grep -qF -- "$want_text" "$output"; then
    problem="the answer does not hold: $want_text"
  fi
  [[ -z "$problem" ]] || FAILED=1
  jq -cn --arg run_id "$RUN_ID" --arg step "$name" --arg command "$*" \
    --arg argv_digest "$(printf '%s\0' "$@" | b3sum --no-names)" \
    --argjson exit_code "$code" --arg refusal "$refusal" --argjson duration_ms "$ms" \
    --arg output "$(b3sum --no-names "$output")" --arg inputs "$INPUTS" --arg expected "$want_text" \
    --arg problem "$problem" \
    '{run_id: $run_id, step: $step, world: "Synthetic", command: $command, argv_digest: $argv_digest,
      exit_code: $exit_code, refusal_code: (if $refusal == "" then null else $refusal end),
      duration_ms: $duration_ms, output_digests: {output: $output}, inputs_digest: $inputs,
      detail: {expected_text: $expected, problem: (if $problem == "" then null else $problem end)}}' >>"$LOG"
  printf '%-19s exit %s %s %s\n' "$name" "$code" "$refusal" "$problem"
}

witness() { "$XTASK_BIN" time-witness "$@"; }
# setup <command...>: a needed command between the steps. It must succeed.
setup() {
  if ! "$@" >>"$OUT/setup.log" 2>&1; then
    echo "bd-048.01: setup failed: $* (see $OUT/setup.log)" >&2
    exit 5
  fi
}
subject_of() { python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["subject"])' "$1"; }

# A second implementation of the median rule: the middle time of the 11 headers after the anchor.
bound_of() {
  python3 -I - "$1" <<'PY'
import sys

times = sorted(int.from_bytes(bytes.fromhex(line)[68:72], "little") for line in open(sys.argv[1]).read().split()[1:12])
print(times[5] * 10**9)
PY
}

STATE="$WORK/state"
TRUST="$WORK/trust.json"
mkdir "$WORK/key" "$WORK/drop"
SIGNER=(--key "$WORK/key/witness.key" --witness-config "$TRUST")
setup witness keygen --key "$WORK/key/witness.key" --trust-root-id bd-048.01-throwaway \
  --principal bd-048.01-witness --trust-config-out "$TRUST"

# Steps 1 and 2.
cp "$FIXTURE/accepted/opening.json" "$WORK/drop/accepted.json"
step manifest 0 "\"subject\":\"$(subject_of "$FIXTURE/accepted/stamp.json")\"" \
  "$XTASK_BIN" time-witness cut --state-dir "$STATE" --drop-dir "$WORK/drop" --day 2026-12-22 "${SIGNER[@]}"
cp "$FIXTURE/late/opening.json" "$WORK/drop/late.json"
setup witness cut --state-dir "$STATE" --drop-dir "$WORK/drop" --day 2026-12-23 "${SIGNER[@]}"
step sign 0 '"manifests":2' "$XTASK_BIN" time-witness check-log --log "$STATE/log.jsonl" --witness-config "$TRUST"

# Step 3.
cp "$FIXTURE/accepted/manifest.ots" "$STATE/manifests/000001.json.ots"
cp "$FIXTURE/late/manifest.ots" "$STATE/manifests/000002.json.ots"
setup witness complete --state-dir "$STATE" --sequence 1 --headers "$FIXTURE/accepted/headers.txt" "${SIGNER[@]}"
step verify-anchor 0 "\"upper_time_bound_ns\":\"$(bound_of "$FIXTURE/accepted/headers.txt")\"" \
  "$XTASK_BIN" time-witness verify --log "$STATE/log.jsonl" --sequence 1 \
  --proof "$STATE/proofs/000001.json" --witness-config "$TRUST"

# Steps 4 and 5: manifest 2 still waits for its proof. Header 7 is replaced by a copy of header 6, which has
# real work but does not follow itself.
awk 'NR == 6 { print; print; next } NR != 7' "$FIXTURE/late/headers.txt" >"$WORK/broken.txt"
step broken-link 8 "does not name the header before it" \
  "$XTASK_BIN" time-witness complete --state-dir "$STATE" --sequence 2 --headers "$WORK/broken.txt" "${SIGNER[@]}"

python3 -I - "$FIXTURE/late/headers.txt" >"$WORK/cheap.txt" <<'PY'
import hashlib
import sys

real = [bytes.fromhex(line) for line in open(sys.argv[1]).read().split()]
previous = real[0][4:36]
for header in real:
    # Same Merkle root and times, Bitcoin's regression-test target, and honest work at that target.
    for nonce in range(1 << 32):
        raw = header[:4] + previous + real[0][36:68] + header[68:72] + bytes.fromhex("ffff7f20") + nonce.to_bytes(4, "little")
        digest = hashlib.sha256(hashlib.sha256(raw).digest()).digest()
        if digest[31] < 0x7F:
            break
    previous = digest
    print(raw.hex())
PY
step cheap-chain 8 "claims a target easier than the policy allows" \
  "$XTASK_BIN" time-witness complete --state-dir "$STATE" --sequence 2 --headers "$WORK/cheap.txt" "${SIGNER[@]}"

# Step 6.
setup witness complete --state-dir "$STATE" --sequence 2 --headers "$FIXTURE/late/headers.txt" "${SIGNER[@]}"
check() { # <fixture part>: the forecast check up to its time evidence
  local issued
  issued="$STATE/issued/$(b3sum --no-names "$FIXTURE/$1/commitment.json")/$(jq -r .opportunity "$FIXTURE/$1/commitment.json")"
  CHECK=("$XTASK_BIN" forecast-day1 check-witness --commitment "$FIXTURE/$1/commitment.json"
    --roster "$FIXTURE/$1/roster.json" --witness-config "$TRUST" --witness-record "$issued.json")
  EVIDENCE=(--time-evidence "$issued.time.json")
}
check late
step late-proof 8 "does not strictly precede intake deadline" "${CHECK[@]}" "${EVIDENCE[@]}"

# Step 7: manifest 1 again, correctly signed and correctly linked to the last line.
python3 -I - "$STATE/log.jsonl" >"$WORK/twice.jsonl" <<'PY'
import hashlib
import json
import sys

lines = open(sys.argv[1]).read().splitlines()
again = {"previous_line": hashlib.sha256(lines[-1].encode()).hexdigest(), "record": json.loads(lines[0])["record"]}
print("\n".join([*lines, json.dumps(again, sort_keys=True, separators=(",", ":"))]))
PY
step duplicate-sequence 8 "expects manifest 3, found 1" \
  "$XTASK_BIN" time-witness check-log --log "$WORK/twice.jsonl" --witness-config "$TRUST"

# Steps 8 and 9.
check accepted
step forecast-accept 0 '"status":"ok"' "${CHECK[@]}" "${EVIDENCE[@]}"
step forecast-refuse 8 "has no time evidence" "${CHECK[@]}"

STEPS="$(jq -r .step "$LOG" | paste -sd, -)"
WANT=manifest,sign,verify-anchor,broken-link,cheap-chain,late-proof,duplicate-sequence,forecast-accept,forecast-refuse
if [[ "$STEPS" != "$WANT" ]]; then
  echo "bd-048.01: wrong step list: $STEPS" >&2
  FAILED=1
fi
echo "smoke log: $LOG"
((FAILED == 0)) || exit 8
