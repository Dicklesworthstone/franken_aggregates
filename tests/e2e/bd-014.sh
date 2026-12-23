#!/usr/bin/env bash
# BD-014, GATE-VERIFY-02 at M0: the plan's stages, designs and FACT anchors, judged by two programs that share no code.
# tests/e2e/lib/battery.sh runs it and describes the variables that choose the programs, the commit and the OS users.
#
# Its cases (crates/xtask/examples/plan_lint_case.rs) put the commit's plan before the verifier's own lint: as it
# stands, with one planted defect each, and with a trust root that lacks one producer's stage each. Its own steps:
#   known-answers   every value of tools/oc/oc_suite.py that the bead lists
#   second-lint     tools/oc/plan_lint.py on the same plan, the same changes and the same trust roots: it must accept
#                   the first, and name the planted defect, and nothing else, in every other
#
# Needs xtask, fquarry-verify and the xtask example plan_lint_case. Exit codes are battery.sh's.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

case "${1:-}" in
  known-answers) exec python3 -I "$TREE/tools/oc/oc_suite.py" --check ;;
  second-lint)
    exec python3 -I - "$OUT/cases" "$TREE" <<'PY'
import json, subprocess, sys, tempfile, tomllib
from pathlib import Path

cases, tree = map(Path, sys.argv[1:])
FILES = {"--plan": "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md", "--designs": "registries/stage_designs.toml",
         "--power": "registries/power_register.toml", "--mor-case": "MOR_CASE.md"}
# The list of the report that must hold the one defect, and words of it.
PLANTED = {
    "neg-unanchored-fact": ("fact_failures", "lacks any valid anchor"),
    "neg-bad-mor-case-e-id": ("fact_failures", "nonexistent MOR_CASE anchor(s): E000"),
    "neg-undated-url": ("fact_failures", "URL anchor without an access date"),
    "neg-removed-stage-design": ("uncovered_keys", "GATE-SCOPE-01"),
    "neg-script-digest-mismatch": ("script_digest_mismatches", "GATE-FCST-03"),
    "neg-missing-roster": ("invalid_designs", "cannot read roster `crates/xtask/tests/fixtures/bd067_absent.json`"),
    "neg-unknown-control": ("invalid_designs", "no step of the roster: verify-absent-step"),
    "neg-later-stage-without-producer": ("invalid_designs", "requires both producer and design_milestone"),
    "neg-later-stage-without-milestone": ("invalid_designs", "requires both producer and design_milestone"),
}


def lint(name, wanted, changed={}, registered=None):
    """The second lint's findings, with some of its four files changed and with a trust root of `registered` stages."""
    with tempfile.TemporaryDirectory() as folder:
        words = []
        for flag, file in FILES.items():
            path = tree / file
            if file in changed:
                path = Path(folder) / path.name
                path.write_text(changed[file])
            words += [flag, str(path)]
        if registered is not None:
            root = Path(folder) / "trust.json"
            root.write_text(json.dumps({"stages": registered}))
            words += ["--trust-root", str(root)]
        ran = subprocess.run([sys.executable, "-I", str(tree / "tools/oc/plan_lint.py"), *words, "--repo-root",
                              str(tree), "--milestone", "M0", "--check-facts"], capture_output=True, text=True)
    if ran.returncode != (8 if wanted else 0):
        sys.exit(f"{name}: exit {ran.returncode}, {ran.stdout[-600:]}{ran.stderr[-600:]}")
    report = json.loads(ran.stdout)
    found = [("fact_failures", json.dumps(each)) for each in report["fact_failures"]]
    found += [(key, text) for key, texts in report["stage_report"].items() if isinstance(texts, list)
              for text in texts]
    as_planted = len(found) == 1 and found[0][0] == wanted[0] and wanted[1] in found[0][1] if wanted else not found
    if not as_planted:
        sys.exit(f"{name}: wanted {wanted}, the second lint names {found}")
    print(json.dumps({"case": name, "found": found}))


try:
    designs = tomllib.loads((tree / FILES["--designs"]).read_text())["stages"]
    stages = [(each["kind"], json.loads((tree / file.strip()).read_text())["registration"])
              for each in designs for file in each.get("expected_roster", "").split(",") if file.endswith("/stage.json")]
    everything = [stage for _, stage in stages]
    lint("lint-m0-plan-cut", None)
    lint("lint-m0-plan-cut with every stage registered", None, registered=everything)
    for name, wanted in PLANTED.items():
        change = json.loads((cases / f"{name}.out").read_text())["report"]["planted"]
        text = (tree / change["file"]).read_text()
        if text.count(change["old"]) != 1:
            sys.exit(f"{name}: the passage to change is there {text.count(change['old'])} times")
        lint(name, wanted, {change["file"]: text.replace(change["old"], change["new"])})
    by_producer = [stage for kind, stage in stages if kind == "producer_registered"]
    for left_out in by_producer:
        lint(f"without {left_out['gate']}", ("missing_producer_registrations", left_out["gate"]),
             registered=[stage for stage in everything if stage != left_out])
    if not by_producer:
        sys.exit("no stage is registered by its producer")
except SystemExit as defect:
    print(defect.code, file=sys.stderr)
    sys.exit(8)
PY
    ;;
esac

export BATTERY_RUN_ID="${BATTERY_RUN_ID:-bd-014-$(date -u +%Y%m%dT%H%M%SZ)}"
exec bash tests/e2e/lib/battery.sh run gate-verify-02 plan_lint_case known-answers,second-lint \
  bash tests/e2e/bd-014.sh
