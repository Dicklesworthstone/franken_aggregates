#!/usr/bin/env bash
# BD-006 standalone smoke log for the contract types (plan §8.7, §27.5, §31.4, §40.3).
#
# Runs the `claim_rollup` example once per case and writes one JSONL record per step, in this order:
#    1 world-family       12 world x measurand-family cells, each summing 2 + 3 st
#    2 absence            10 outcomes: A0..A4, each with an eligible and an ineligible record
#    3 two-tickets        25 + 25 = 50 st
#    4 revision           a linked 23-st revision replaces one ticket: 48 st
#    5 double-count       both originals plus the revision (73 st): FQUARRY-REF-101, exit 3
#    6 alias              an open alias bounds the total: exit 4 and a DegradeReason
#    7 joint-uncertainty  KA-AGG-36 in st, the shared-latent control and an unmeasured mechanism
#    8 influence          cancellation, independent inputs, sensor variance, restriction conjunction
#    9 missing-root-and-false-proof   FQUARRY-REF-202, exit 3; then FQUARRY-REF-234, exit 8
#   10 bounds             statuses at margin 3, reversal, gaps, and set coverage
#   11 claim-audit        single_valid_root / all_decision_claims, with planted failures
#   12 decision-card      round trip, the INV-DEC-1 lint and the G-DEC-1 constructions
#
# Expected values are computed below in Python from the plan's statements, not read from the example.
# Build first: cargo build --locked -p fquarry-core --example claim_rollup
# Exit 0 when every step matches, 8 when one does not, 5 when the binary or python3 is missing.
# This bead precedes the verifier, so the log is a producer's record and no gate Pass.
#
# `bd-006.sh stage` is the run that earns the receipt of GATE-CLAIM-01. The commands and their answers are in
# known_answers/gate-claim-01/. tests/e2e/lib/battery.sh runs them, has the verifier rerun them, and describes the
# variables that choose the programs, the commit and the OS users.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"
case "${1:-}" in
  "") ;;
  stage)
    export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-006-$(date -u +%Y%m%dT%H%M%SZ)}"
    BIN_DIR="${BATTERY_BIN_DIR:-${CARGO_TARGET_DIR:-target}/debug}"
    BATTERY_PINS="$(bash tests/e2e/lib/ship.sh "claim-rollup=$BIN_DIR/examples/claim_rollup")"
    export BATTERY_PINS
    exec bash tests/e2e/lib/battery.sh run gate-claim-01 program_case
    ;;
  *) echo "usage: bd-006.sh [stage]" >&2; exit 2 ;;
esac
command -v python3 >/dev/null || { echo "bd-006: python3 is missing" >&2; exit 5; }
BIN="${BD006_BIN:-${CARGO_TARGET_DIR:-$REPO_ROOT/target}/debug/examples/claim_rollup}"
if [[ ! -x "$BIN" ]]; then
  echo "bd-006: $BIN is missing (cargo build --locked -p fquarry-core --example claim_rollup)" >&2
  exit 5
fi
RUN_ID="${RUN_ID:-bd-006-$(date -u +%Y%m%dT%H%M%SZ)}"
OUT="${BD006_OUT_DIR:-out/bd-006/$RUN_ID}"
exec python3 -I - "$RUN_ID" "$OUT" "$BIN" <<'PY'
import itertools, json, pathlib, shutil, subprocess, sys, time
from fractions import Fraction as F

run_id, out, binary = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
out.mkdir(parents=True, exist_ok=True)
log = out / "smoke_log.jsonl"
if log.exists():
    print(f"bd-006: {log} exists; use a new RUN_ID", file=sys.stderr)
    sys.exit(5)
B3SUM = ["b3sum"] if shutil.which("b3sum") else [sys.executable, "-I", "tests/e2e/lib/b3sum.py"]


def encoded(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def digest(data):
    run = subprocess.run([*B3SUM, "--no-names"], input=data, capture_output=True, check=True)
    return run.stdout.decode().strip()


def text(value):
    value = F(value)
    return str(value.numerator) if value.denominator == 1 else f"{value.numerator}/{value.denominator}"


def refused(code, exit_code):
    return {"refusal_code": f"FQUARRY-REF-{code}", "exit": exit_code}


# --- Steps 1 to 6 ---
cells = [[world, family, "5", "Known"] for world in ["Sim", "Replay", "Shadow", "Reality"]
         for family in ["World", "Contract", "Counterfactual"]]
absence = [
    ["A0", True, ["NotObservable", ["NoLikelihood", "A0"]]], ["A0", False, refused(101, 3)],
    ["A1", True, ["NotObservable", ["NoLikelihood", "A1"]]], ["A1", False, refused(234, 8)],
    ["A2", True, ["Unknown", ["ConditionalNegative", "12", "4/5"]]],
    ["A2", False, ["NotObservable", ["NoLikelihood", "A1"]]],
    ["A3", True, ["Estimated", ["CensoredInterval", "1", "5"]]], ["A3", False, refused(234, 8)],
    ["A4", True, ["Unknown", ["NoLikelihood", "A4"]]], ["A4", False, refused(234, 8)],
]


def summed(amount):
    return {"total": amount, "state": "Known", "evidence": "Derived"}


# One activity gives 10 + min(25, 23), two give 10 + 25 + 23.
alias = {"total": None, "unaffected": "10", "lower": text(10 + min(25, 23)), "upper": text(10 + 25 + 23),
         "state": "Estimated", "resolution": "UnresolvedAlias"}


def check_alias(observed):
    reasons = observed.pop("reasons")
    named = ["custody-A", "permit-77", "permit-crosswalk-7", "gate-1:hour-1"]
    good = [r["code"] for r in reasons] == ["FQUARRY-REF-101"] and all(n in reasons[0]["summary"] for n in named)
    return [] if good else [f"reasons {reasons}"]


# --- Step 7: 100 - x - y over whole tons, not only over the corners that the example uses ---
def region(allowed, at, direction):
    margins = [100 - x - y for x, y in itertools.product(range(61), repeat=2) if allowed(x, y)]
    return {"lowest": text(min(margins)), "highest": text(max(margins)), "at": at, "direction": direction}


tail = F(1, 10)
joint = {
    "one_at_a_time": region(lambda x, y: x == 0 or y == 0, "x-only", "Positive"),
    "full_box": region(lambda x, y: True, "both", "OppositeSigns"),
    "at_most_80": region(lambda x, y: x + y <= 80, "more-x", "Positive"),
    "shared_tail": text(tail), "independent_tails": text(tail * tail),
    "unmeasured": {"state": "Indeterminate", "residual": {"Unquantified": {"gaps": "unmeasured-breakdown"}},
                   "negative_probability": None},
}


# --- Step 8 ---
def law(readings):
    readings = list(readings)
    return {str(v): text(F(sum(1 for r in readings if r == v), len(readings))) for v in range(6, 15)}


grid = range(3)
common = [(u + 10) - (u + 7) for u in grid]
separate = [(u + 10) - (v + 7) for u in grid for v in grid]
sensor = [8, 12]
influence = {
    "common_world": [text(min(common)), text(max(common))],
    "separate_worlds": [text(min(separate)), text(max(separate))],
    "two_sensors": law(F(a + b, 2) for a in sensor for b in sensor),
    "one_sensor_twice": law(sensor),
    "restricted": {"with_grant": "3", "ancestry_kept": True, "without_grant": {
        "state": "Redacted", "claim": None, "uncertainty": None, "comparison": None, "ancestry": None}},
}


def check_influence(observed):
    def variance(chances):
        pairs = [(int(v), F(p)) for v, p in chances.items()]
        mean = sum(v * p for v, p in pairs)
        return sum((v - mean) ** 2 * p for v, p in pairs)
    seen = (variance(observed["two_sensors"]), variance(observed["one_sensor_twice"]))
    return [] if seen == (2, 4) else [f"variances {seen}, expected (2, 4)"]


# --- Step 10: the §8.4 rules at margin 3 ---
def statuses(direction, materiality, feasibility="PairedThroughout", coverage="ExactPhysicalScope",
             proof="VerifiedOuter"):
    machine = {"feasibility": feasibility, "direction": direction, "materiality": materiality,
               "coverage": coverage, "proof": proof}
    return {"machine": machine, "human": ", ".join(f"{axis} {word}" for axis, word in machine.items())}


def by_rule(lower, upper, m=3):
    direction = ("Positive" if lower > 0 else "Negative" if upper < 0 else
                 "ExactZero" if lower == upper == 0 else "Unresolved")
    materiality = ("WithinMargin" if -m <= lower and upper <= m else "AbovePositiveMargin" if lower > m else
                   "BeyondNegativeMargin" if upper < -m else "Unresolved")
    return [lower, upper, statuses(direction, materiality)]


ends = [-4, -3, -1, 0, 1, 3, 4]
unresolved = ("Unresolved", "Unresolved")
bounds = {
    "margin": 3,
    "intervals": [by_rule(a, b) for a in ends for b in ends if a <= b]
                 + [by_rule(-2, -1), by_rule(4, 5), by_rule(-5, -4)],
    "reversal_witnessed": statuses("FeasibleReversal", "Unresolved"),
    "no_enclosure": statuses(*unresolved, proof="Unverified"),
    "proposed_infeasible": statuses(*unresolved, feasibility="ProposedInfeasible"),
    "coverage": {
        "union_bound_2000": [text(1 - 100 * F(1, 2000)), text(1 - F(1, 2000))],
        "marginal_stack": "ConditionalOnly", "allocated_by_union_bound": "JointStatisticalScope",
        "allocated_independent": "JointStatisticalScope", "all_exact": "ExactPhysicalScope",
        "one_estimated": "ConditionalOnly",
        "one_estimated_result": statuses("Positive", "AbovePositiveMargin", coverage="ConditionalOnly"),
    },
}


def check_bounds(observed):
    problems = []
    if len(observed["intervals"]) != 28 + 3:
        problems.append(f"{len(observed['intervals'])} intervals")
    for key, exact, quoted in [("independent_95", F(19, 20) ** 100, "0.00592053"),
                               ("independent_2000", F(1999, 2000) ** 100, "0.951218")]:
        lower, upper = map(F, observed["coverage"].pop(key))
        decimals = len(quoted) - 2
        tight = lower <= exact <= upper and upper - lower <= F(1, 10**15)
        if not tight or f"{float(exact):.{decimals}f}" != quoted:
            problems.append(f"{key}: [{float(lower)}, {float(upper)}] against {float(exact)}")
    return problems


# --- Steps 11 and 12 ---
def audit(claims, rooted, upgrades):
    return {"audit": {"all_decision_claims": claims, "single_valid_root": rooted, "unsupported_upgrades": upgrades},
            "passes": claims == rooted and upgrades == 0}


claim_audit = {"report": audit(7, 7, 0), "claim_without_root": audit(8, 7, 0), "upgraded_claim": audit(8, 8, 1),
               "no_claims": refused(101, 3)}
card = {
    "round_trip": True, "sparse_round_trip": True, "valid": True,
    "groups": sorted(["schema", "identity_and_scope", "action_set", "evidence", "evaluation", "reversals",
                      "evidence_cost", "authority"]),
    "lint": {"passes": True, "every_listed_field_seen": True},
    "planted_flag": {"passes": False, "problem": "`authority.authorized` is not a listed DecisionCard field"},
    "planted_mandate": {"passes": False, "problem": "`authority.proposed_plan_ref` does not hold a Text field"},
    "constructions": [["no criterion", False], ["EVSI, Bayes, no prior", False], ["EVSI, Bayes, prior", True],
                      ["EVSI, minimax", False], ["EVSI, worst", False], ["regret, minimax", True],
                      ["regret, worst", True]],
}


def check_card(observed):
    observed["groups"].sort()
    fields = observed["lint"].pop("fields", 0)
    return [] if fields > 50 else [f"the lint saw only {fields} fields"]


def clean(_):
    return []


# (step, [(case, exit code, refusal code, observed value, further check)])
STEPS = [
    ("world-family", [("world-family", 0, None, {"cells": cells, "distinct_claims": 12}, clean)]),
    ("absence", [("absence", 0, None, absence, clean)]),
    ("two-tickets", [("two-tickets", 0, None, summed("50"), clean)]),
    ("revision", [("revision", 0, None, summed("48"), clean)]),
    ("double-count", [("double-count", 3, "FQUARRY-REF-101", None, clean)]),
    ("alias", [("alias", 4, None, alias, check_alias)]),
    ("joint-uncertainty", [("joint-uncertainty", 0, None, joint, clean)]),
    ("influence", [("influence", 0, None, influence, check_influence)]),
    ("missing-root-and-false-proof", [("missing-root", 3, "FQUARRY-REF-202", None, clean),
                                      ("false-proof", 8, "FQUARRY-REF-234", None, clean)]),
    ("bounds", [("bounds", 0, None, bounds, check_bounds)]),
    ("claim-audit", [("claim-audit", 0, None, claim_audit, clean)]),
    ("decision-card", [("decision-card", 0, None, card, check_card)]),
]

ROSTER = json.loads(pathlib.Path("crates/fquarry-core/tests/fixtures/bd006_roster.json").read_text())
if [step for step, _ in STEPS] != [row["step"] for row in ROSTER["steps"]]:
    print("bd-006: these steps are not the registered ones", file=sys.stderr)
    sys.exit(5)

sources = ["crates/fquarry-core/examples/claim_rollup.rs", "crates/fquarry-core/tests/claim_fixtures/mod.rs"]
inputs = digest(b"".join(pathlib.Path(p).read_bytes() for p in sources))
failed = []
for step, runs in STEPS:
    seen, problems, started = [], [], time.monotonic_ns()
    for case, want_exit, want_refusal, want, check in runs:
        process = subprocess.run([binary, case], capture_output=True)
        (out / f"{case}.stdout").write_bytes(process.stdout)
        (out / f"{case}.stderr").write_bytes(process.stderr)
        try:
            answer = json.loads(process.stdout)
        except ValueError:
            answer = {}
        refusal, observed = answer.get("refusal_code"), answer.get("observed")
        seen.append({"argv": ["claim_rollup", case], "exit_code": process.returncode, "refusal_code": refusal,
                     "stdout": digest(process.stdout), "stderr": digest(process.stderr)})
        if (process.returncode, refusal, observed is None) != (want_exit, want_refusal, want is None):
            problems.append(f"{case}: exit {process.returncode}, refusal {refusal}; "
                            f"expected {want_exit}, {want_refusal}")
        elif want is not None:
            problems += check(observed)
            if observed != want:
                problems.append(f"{case}: observed {json.dumps(observed)}; expected {json.dumps(want)}")
    argv = [run["argv"] for run in seen]
    record = {
        "run_id": run_id, "step": step, "world": "Sim", "command": "; ".join(" ".join(a) for a in argv),
        "argv_digest": digest(encoded(argv)), "exit_code": seen[-1]["exit_code"],
        "refusal_code": seen[-1]["refusal_code"], "duration_ms": (time.monotonic_ns() - started) // 1_000_000,
        "output_digests": {run["argv"][1]: run["stdout"] for run in seen},
        "detail": {"inputs_digest": inputs, "expected_digest": digest(encoded([run[1:4] for run in runs])),
                   "runs": seen, "problems": problems},
    }
    with log.open("ab") as handle:
        handle.write(encoded(record) + b"\n")
    codes = ", ".join(f"exit {run['exit_code']} {run['refusal_code'] or ''}".strip() for run in seen)
    print(f"{step:29} {codes:46} {'ok' if not problems else 'MISMATCH'}")
    for problem in problems:
        print(f"    {problem[:600]}")
    if problems:
        failed.append(step)
print(f"bd-006: {len(STEPS) - len(failed)} of {len(STEPS)} steps match; log {log}")
sys.exit(8 if failed else 0)
PY
