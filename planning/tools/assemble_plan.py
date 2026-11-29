#!/usr/bin/env python3
"""Assemble COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md from planning/plan_parts.

Usage (from anywhere):
    python3 -I planning/tools/assemble_plan.py [--out FILE] [--draft] [--check]
  --out FILE  write FILE instead of the repo-root plan
  --draft     tolerate missing sections and register problems (placeholders are inserted, problems listed)
  --check     build and check without writing
Any other argument is a usage error (exit 2).

Steps:
  1. Read every part file (gen_registers.part_files order). Drop each writer's preface before its first `## ` heading
     (SPINE-CONFLICT notes are reported) and every fenced PART-REGISTERS block.
  2. Split every part at `## <n>. ` and `## Appendix <L>` headings into section chunks; order numbered sections
     ascending, then appendices A–J. A section defined twice is an error.
  3. Insert the Part headings (`# Part …`) before sections 0, 1, 8, 14, 28, 32, 35, 40, 45 and `# Appendices` before
     the first appendix.
  4. Fill generated markers `<!-- GEN:<KEY> -->` from the part registers (GATE-MILESTONES = a summary and lint of
     the P8 section 45.3 exit-stage register): ADR-INDEX, GATES, KILLS, RISKS, OPEN,
     REFUSALS, FMT, UA, KA, INV, GUARDS, BETS.
  5. Check: no unfilled marker, no PART-REGISTERS or SPINE-CONFLICT text, no unexpected gap in 0…47 (unless
     --draft), gen_registers reports no problems (unless --draft).
Exit 8 on any failed check (spine exit 8 = verification failure); 2 on a usage error. Parts are inputs only.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PARTS = ROOT / "planning" / "plan_parts"
TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))
import gen_registers  # noqa: E402

TITLE = "# COMPREHENSIVE PLAN FOR FRANKENAGGREGATES"
SUBTITLE = ("A bottom-up simulation system, national and metro twin, and gym for AI agents that manage U.S. "
            "construction aggregates assets and companies end to end — built on asupersync, the franken suite, "
            "FrankenSim and franken_accounting.")
PART_HEADINGS = {
    0: "# Part 0 — Document control",
    1: "# Part I — Thesis",
    8: "# Part II — Epistemic core",
    14: "# Part III — The aggregates enterprise end to end",
    28: "# Part IV — The national and metro twin",
    32: "# Part V — The gym, agency and the agent surface",
    35: "# Part VI — Substrate, suite, FrankenSim and data",
    40: "# Part VII — Verification, gates, kills and risks",
    45: "# Part VIII — Milestones, work packages and beads",
}
EXPECTED_SECTIONS = list(range(0, 48))
EXPECTED_APPENDICES = list("ABCDEFGHIJ")
MARKERS = {
    "ADR-INDEX": "ADR", "GATES": "GATE", "KILLS": "KILL", "RISKS": "RISK", "OPEN": "OPEN", "REFUSALS": "REF",
    "FMT": "FMT", "UA": "UA", "KA": "KA", "INV": "INV", "GUARDS": "G", "BETS": "BET",
}
HEAD_RX = re.compile(r"^## (?:(\d+)\.\s|Appendix ([A-J])\b)")


def strip_registers(text):
    out, inside = [], False
    for line in text.splitlines():
        s = line.strip()
        if s.startswith("```PART-REGISTERS"):
            inside = True
            continue
        if inside:
            if s.startswith("```"):
                inside = False
            continue
        out.append(line)
    return out


def chunks_of(path, notes):
    lines = strip_registers(path.read_text(encoding="utf-8"))
    first = next((i for i, l in enumerate(lines) if HEAD_RX.match(l)), None)
    if first is None:
        notes.append(f"NOSECTIONS {path.name}")
        return []
    pre = "\n".join(lines[:first])
    if "SPINE-CONFLICT" in pre:
        notes.append(f"SPINE-CONFLICT in {path.name}: " + pre.strip().replace("\n", " ")[:300])
    out, cur, key = [], [], None
    for l in lines[first:]:
        m = HEAD_RX.match(l)
        if m:
            if key is not None:
                out.append((key, cur))
            key = ("N", int(m.group(1))) if m.group(1) else ("A", m.group(2))
            cur = [l]
        else:
            cur.append(l)
    if key is not None:
        out.append((key, cur))
    return [(k, "\n".join(c).rstrip() + "\n", path.stem) for k, c in out]


MS_RX = re.compile(r"\bM([0-4])\b")
STAGE_HEAD = "| Milestone | Gate | Stage and scope | Treatment | WP | Bead | Fallback on failure |"


def nonwaivable_gates():
    """Gates that §45.1 says never close on a fallback, read from its "They are …" sentence. Ids named only for some
    predicates ("the envelope and scope predicates of GATE-SURF-02") are left out: their mixed rows may narrow."""
    t = (PARTS / "P8_lead.md").read_text(encoding="utf-8")
    m = re.search(r"never close a milestone on a fallback.*?They are (.*?), the envelope", t, re.S)
    if not m:
        return set()
    out = set()
    for fam, nums in re.findall(r"(GATE-[A-Z]+(?:-[A-Z]+)*)-(\d{2}(?:/\d{2})*)", m.group(1)):
        out.update(f"{fam}-{x}" for x in nums.split("/"))
    return out
TREATMENTS = {"exit", "capability", "monitor"}
WINDOW_RX = re.compile("^M([0-4])(?:–M([0-4]))?$")


def stated_milestone(part, rid, cache):
    """Earliest M0..M4 on the first line naming the gate in its defining part (a cross-check only)."""
    if part not in cache:
        cache[part] = (PARTS / f"{part}.md").read_text(encoding="utf-8").splitlines()
    for line in cache[part]:
        if rid in line and not line.lstrip().startswith(rid + " |"):
            m = MS_RX.search(line[line.index(rid):]) or MS_RX.search(line)
            if m:
                return int(m.group(1))
    return None


def stage_rows(path):
    """Rows of the exit-stage register (P8 section 45.3), WP ids of 46.2 and bead ids of 47."""
    lines = path.read_text(encoding="utf-8").splitlines()
    stages, wps, beads, i = [], set(), set(), 0
    while i < len(lines) and lines[i].strip() != STAGE_HEAD:
        i += 1
    for line in lines[i + 2:]:
        if not line.startswith("|"):
            break
        stages.append([c.strip() for c in line.strip().strip("|").split("|")])
    for line in lines:
        m = re.match(r"^\| (WP-\d{2}) \|", line)
        if m:
            wps.add(m.group(1))
        m = re.match(r"^\| (BD-\d{3}) \|", line)
        if m:
            beads.add(m.group(1))
    return stages, wps, beads


def gate_milestones(rows):
    """Render the exit-stage summary and lint it against the registers. Returns (table, problems, notes)."""
    stages, wps, beads = stage_rows(PARTS / "P8_lead.md")
    known = {r[2] for r in rows}
    gates = {r[2]: r for r in gen_registers.family_rows(rows, "GATE")}
    gates.update({r[2]: r for r in rows if re.match(r"INT-[A-Z]+-\d{3}$", r[2])})  # INT stages are linted too
    problems, notes, staged, cache, counts = [], [], {}, {}, {}
    nonwaivable = nonwaivable_gates()
    if not nonwaivable:
        problems.append("§45.1 non-waivable gate list not found")
    if not stages:
        return "*(exit-stage register not found)*", ["STAGE register header not found in P8_lead.md"], []
    for n, c in enumerate(stages, 1):
        if len(c) != 7:
            problems.append(f"STAGE row {n}: {len(c)} cells")
            continue
        ms, gid, _scope, treat, wp, bead, fb = c
        if treat == "exit" and not fb.startswith(("date moves", "narrow:")):
            problems.append(f"STAGE row {n} {gid}: exit fallback {fb[:40]!r} is not `date moves…`, `narrow:` or mixed")
        if treat == "exit" and gid in nonwaivable and "narrow:" in fb:
            problems.append(f"STAGE row {n} {gid}: narrows a predicate that §45.1 says never closes on a fallback")
        w = WINDOW_RX.match(ms)
        if not w:
            problems.append(f"STAGE row {n} {gid}: milestone {ms!r}")
            continue
        if gid not in known:
            problems.append(f"STAGE row {n}: unknown id {gid}")
        if treat not in TREATMENTS:
            problems.append(f"STAGE row {n} {gid}: treatment {treat!r}")
        if wp not in wps:
            problems.append(f"STAGE row {n} {gid}: unknown {wp}")
        for b in re.findall(r"BD-\d{3}", bead) or [bead]:
            if b not in beads:
                problems.append(f"STAGE row {n} {gid}: unknown bead {b}")
        claim = int(w.group(2) or w.group(1))
        staged.setdefault(gid, []).append(int(w.group(1)))
        counts.setdefault(claim, {}).setdefault(treat, 0)
        counts[claim][treat] += 1
    for gid, (part, _n, _rid, _t, _ref) in gates.items():
        if gid not in staged:
            notes.append(f"STAGE missing for registered {gid}")
            continue
        sm = stated_milestone(part, gid, cache)
        if sm is not None and min(staged[gid]) > sm:
            notes.append(f"STAGE {gid} first staged at M{min(staged[gid])}; defining text states M{sm}")
    out = ["| Claimed at | exit | capability | monitor | Stage rows |", "|---|---|---|---|---|"]
    for ms in sorted(counts):
        d = counts[ms]
        out.append(f"| M{ms} | {d.get('exit', 0)} | {d.get('capability', 0)} | {d.get('monitor', 0)} | "
                   f"{sum(d.values())} |")
    covered = sum(1 for g in gates if g in staged)
    out += ["", f"*Generated from the table above: {len(stages)} stage rows; {covered} of {len(gates)} registered "
            f"gates staged. A window row counts at the milestone that closes its window.*"]
    return "\n".join(out), problems, notes


def registry_problems(text):
    """A02: every cited registry path or registry basename must have an Appendix H.1 row.

    H.1 rows look like | `registries/<name>.toml` | ... |. A line in H.1 starting "Not registries:" lists
    backticked .toml basenames that the plan mentions but that are not registries (exempt from the check).
    """
    probs = []
    h1 = re.search(r"### H\.1 Registries(.*?)### H\.2", text, re.S)
    if not h1:
        return ["REGISTRY Appendix H.1 inventory not found"]
    body = h1.group(1)
    listed = set(re.findall(r"^\| `registries/([a-z0-9_]+\.toml)`", body, re.M))
    m = re.search(r"Not registries:(.*)", body)
    exempt = set(re.findall(r"`([A-Za-z0-9_.-]+\.toml)`", m.group(1))) if m else set()
    cited = set(re.findall(r"registries/([a-z0-9_]+\.toml)", text))
    bare = set(re.findall(r"(?<![/\w.-])([a-z0-9_]+\.toml)\b", text))
    # a file named under "Not registries" (a rejected workaround, for example) may be mentioned by path in prose
    for name in sorted(cited - listed - exempt):
        probs.append(f"REGISTRY registries/{name} is cited without an Appendix H.1 row")
    for name in sorted(bare - listed - exempt):
        probs.append(f"REGISTRY basename {name} is neither an H.1 registry nor listed under 'Not registries'")
    return probs


def main(argv):
    args = argv[1:]
    allowed = {"--out", "--draft", "--check"}
    out_file = ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md"
    i = 0
    while i < len(args):
        if args[i] not in allowed:
            print(__doc__)
            return 2
        if args[i] == "--out":
            if i + 1 >= len(args):
                print(__doc__)
                return 2
            out_file = Path(args[i + 1])
            i += 1
        i += 1
    draft, check = "--draft" in args, "--check" in args

    notes, problems = [], []
    rows, reg_problems = gen_registers.collect(PARTS)
    sections = {}
    for p in gen_registers.part_files(PARTS):
        for key, body, stem in chunks_of(p, notes):
            if key in sections:
                problems.append(f"DUPSECTION {key} in {stem} and {sections[key][1]}")
                continue
            sections[key] = (body, stem)
    missing = [n for n in EXPECTED_SECTIONS if ("N", n) not in sections]
    missing_app = [a for a in EXPECTED_APPENDICES if ("A", a) not in sections]
    if (missing or missing_app) and not draft:
        problems.append(f"MISSING sections {missing} appendices {missing_app}")

    out = [TITLE, "", f"*{SUBTITLE}*", ""]
    for n in EXPECTED_SECTIONS:
        if n in PART_HEADINGS:
            out += [PART_HEADINGS[n], ""]
        if ("N", n) in sections:
            out.append(sections[("N", n)][0])
        elif draft:
            out += [f"## {n}. (pending)", "", f"*Section {n} is not yet written.*", ""]
    extra = sorted(k[1] for k in sections if k[0] == "N" and k[1] not in EXPECTED_SECTIONS)
    if extra:
        problems.append(f"UNEXPECTED sections {extra}")
    out += ["# Appendices", ""]
    for a in EXPECTED_APPENDICES:
        if ("A", a) in sections:
            out.append(sections[("A", a)][0])
        elif draft:
            out += [f"## Appendix {a} (pending)", ""]
    text = "\n".join(out)

    def fill(m):
        key = m.group(1)
        if key == "GATE-MILESTONES":
            table, s_problems, s_notes = gate_milestones(rows)
            (notes if draft else problems).extend(s_problems)
            notes.extend(s_notes)
            return table
        fam = MARKERS.get(key)
        if fam is None:
            return m.group(0)
        if not gen_registers.family_rows(rows, fam):
            return "*(no rows registered yet)*"
        return gen_registers.render_family(rows, fam)

    text = re.sub(r"<!-- GEN:([A-Z-]+) -->", fill, text)
    left = re.findall(r"<!-- GEN:[A-Z-]+ -->", text)
    if left:
        problems.append(f"UNFILLED markers {sorted(set(left))}")
    if "PART-REGISTERS" in text:
        problems.append("PART-REGISTERS text remains")
    problems.extend(registry_problems(text))
    if reg_problems:
        (notes if draft else problems).extend(f"REGISTER {p}" for p in reg_problems)

    n_lines = text.count("\n") + 1
    print(f"sections={sum(1 for k in sections if k[0] == 'N')} appendices={sum(1 for k in sections if k[0] == 'A')} "
          f"missing={missing} missing_app={missing_app} lines={n_lines} bytes={len(text.encode())}")
    for x in notes:
        print("NOTE " + x)
    for x in problems:
        print("FAIL " + x)
    if problems:
        return 8
    if not check:
        out_file.write_text(text, encoding="utf-8")
        print(f"wrote {out_file}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
