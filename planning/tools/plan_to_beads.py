#!/usr/bin/env python3
"""Build self-contained bead bodies from the plan parts (P8 §45.3, §46.2, §47 + gate/kill homes).

Usage: python3 -I planning/tools/plan_to_beads.py <plan_parts dir> <out dir>

Writes <out>/BD-nnn.md (one body per bead) and <out>/manifest.json (id, title, type, priority, labels, deps,
non-bead prerequisites). Nothing here calls `br`; tools/apply_beads.py does that from the manifest.
Exit codes: 0 ok; 3 parse or cross-reference problems (listed on stderr).
"""
import hashlib
import json
import pathlib
import re
import sys

PARTS = pathlib.Path(sys.argv[1])
OUT = pathlib.Path(sys.argv[2])
P8 = (PARTS / "P8_lead.md").read_text(encoding="utf-8")
REG = (PARTS / "GEN_registers.md").read_text(encoding="utf-8")
ID_RX = re.compile(r"\b(?:GATE|KILL|ADR|INV|OPEN|KA-AGG|KAT-AGG|PX-AGG|FMT|FQUARRY-REF|INT|G|UA)-[A-Z0-9](?:[A-Z0-9-]*[A-Z0-9])?\b")
problems = []
_plan = PARTS.resolve().parent.parent / "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md"
PLAN_SHA = hashlib.sha256(_plan.read_bytes()).hexdigest()[:16] if _plan.exists() else "unknown"

# Beads whose WP is not carried by a §45.3 row of their own (see P8 §46.2 scopes).
WP_FALLBACK = {
    "BD-001": ["WP-01"], "BD-002": ["WP-01"], "BD-003": ["WP-02"], "BD-005": ["WP-02"], "BD-007": ["WP-02"],
    "BD-017": ["WP-02"], "BD-025": ["WP-01", "WP-06"], "BD-028": ["WP-13"], "BD-032": ["WP-14"],
    "BD-036": ["WP-16"], "BD-056": ["WP-31"],
}
EPICS = {"BD-045", "BD-046", "BD-047"}
# Home sections for beads whose gates do not name them (registry, envelope, money, refusals, logging, custody...).
EXTRA_SECTIONS = {
    "BD-001": ["36"], "BD-002": ["34", "36"], "BD-003": ["12"], "BD-004": ["9"], "BD-005": ["9"], "BD-006": ["8"],
    "BD-007": ["12"], "BD-008": ["13"], "BD-013": ["40"], "BD-014": ["40"], "BD-015": ["40", "39"], "BD-010": ["35"], "BD-011": ["35"], "BD-017": ["40"], "BD-028": ["17"],
    "BD-032": ["16"], "BD-036": ["32"],
}
# Subsections quoted verbatim when a bead's work is a program package with no gate home of its own (§46.2 "WP stages:
# none"), so its body still says what to deliver.
EXTRA_SUBSECTIONS = {"BD-054": ["6.5"], "BD-055": ["6.5"], "BD-056": ["6.5"], "BD-057": ["40.5"]}
BUNDLES = {"BD-025": "M0", "BD-044": "M1"}
# Collector beads issue a milestone's whole-tree receipts (scope measurement, receipt collection). Each depends on every
# other producer of that milestone's exit evidence and on the collectors listed before it; the bundle then only
# assembles receipts already issued (P8 §46.3, external review A01).
COLLECTORS = {"M0": ["BD-067", "BD-068"], "M1": ["BD-064", "BD-065"]}
PREV_BUNDLE = {"M1": "BD-025"}
# Paths the graph must contain (A01: native root-last intake reaches the actual ledger implementation).
REQUIRED_PATHS = [("BD-010", "BD-008", "native intake must reach the ledger implementation (A01)")]


def section(text, start_rx, stop_rx):
    m = re.search(start_rx, text, re.M)
    if not m:
        return ""
    rest = text[m.end():]
    n = re.search(stop_rx, rest, re.M)
    return rest[: n.start()] if n else rest


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


# --- registers: id -> (statement, home §, part)
reg = {}
for line in REG.splitlines():
    if line.startswith("| ") and not line.startswith("| ID ") and not line.startswith("|---"):
        c = cells(line)
        if len(c) >= 4 and re.fullmatch(r"[A-Z][A-Z0-9]*(?:-[A-Z0-9]+)+", c[0]):
            reg[c[0]] = (c[1], c[2], c[3])

# --- §45.3 stage rows
stage_txt = section(P8, r"^### 45\.3", r"^### 45\.4")
rows = []
for line in stage_txt.splitlines():
    if re.match(r"^\| M[0-4](?:–M[0-4])? \|", line):
        c = cells(line)
        if len(c) != 7:
            problems.append(f"stage row has {len(c)} cells: {line[:80]}")
            continue
        ms, gate, scope, treat, wp, bead, fb = c
        for b in re.findall(r"BD-\d{3}", bead):
            rows.append(dict(milestone=ms, gate=gate, scope=scope, treatment=treat, wp=wp, bead=b, fallback=fb))

# --- §46.2 WPs
wp_txt = section(P8, r"^### 46\.2", r"^### 46\.3")
wps = {}
for line in wp_txt.splitlines():
    if line.startswith("| WP-"):
        c = cells(line)
        wps[c[0]] = dict(scope=c[1], crates=c[2], deps=c[3], stages=c[4], milestone=c[5])

# --- §47 beads
bd_txt = section(P8, r"^## 47\.", r"^```PART-REGISTERS")
beads = {}
for line in bd_txt.splitlines():
    if line.startswith("| BD-"):
        c = cells(line)
        beads[c[0]] = dict(title=c[1], deps_text=c[2], done=c[3])

doctrine = section(P8, r"^### 45\.1", r"^### 45\.2").strip()

# --- part texts for definition extraction
part_text = {p.stem: p.read_text(encoding="utf-8") for p in PARTS.glob("P*.md")}


def home_section_text(part, home):
    t = part_text.get(part, "")
    m = re.match(r"§(\d+)(?:\.(\d+))?", home or "")
    if not m:
        return t
    if m.group(2):
        s = section(t, rf"^### {m.group(1)}\.{m.group(2)}\b", r"^#{2,3} ")
    else:
        s = section(t, rf"^## {m.group(1)}\.", r"^## ")
    return s or t


def blocks(text):
    out, cur = [], []
    for line in text.splitlines():
        if not line.strip():
            if cur:
                out.append("\n".join(cur))
                cur = []
            continue
        if re.match(r"^\s*[-*] |^\s*\d+\. ", line) and cur and not re.match(r"^\s*[-*] |^\s*\d+\. ", cur[0]):
            out.append("\n".join(cur))
            cur = []
        elif re.match(r"^[-*] |^\d+\. ", line) and cur:
            out.append("\n".join(cur))
            cur = []
        cur.append(line)
    if cur:
        out.append("\n".join(cur))
    return out


def definition(gid):
    if gid not in reg:
        return None, None
    stmt, home, part = reg[gid]
    sec = home_section_text(part, home)
    cands = [b for b in blocks(sec) if gid in b and not b.lstrip().startswith("|") and not b.startswith("```")]
    bold = [b for b in cands if "**" in b[:12] and gid in b[:160]]
    if not bold and re.match(r"§\d+\.\d+", home or "") and any(ln.startswith("|") and gid in ln
                                                               for ln in sec.splitlines()):
        # table-defined gate: its criteria are a home table row plus prose that need not name it (for example the
        # §34.8 task budget under GATE-ROBOT-01), so the body carries the complete home gate subsection verbatim
        return sec.strip(), (home, part, "section")
    pick = bold[0] if bold else (cands[0] if cands else None)
    if pick and len(pick) > 2400:
        pick = pick[:2400].rsplit(" ", 1)[0] + " …"
    return pick, (home, part)


def milestone_of(bd):
    ms = [r["milestone"] for r in rows if r["bead"] == bd]
    if bd in BUNDLES:
        return BUNDLES[bd]
    if ms:
        return sorted(ms, key=lambda m: (int(m[1]), len(m)))[0]
    w = WP_FALLBACK.get(bd, [])
    return wps[w[0]]["milestone"] if w and w[0] in wps else "M0"


def prio(ms):
    return {"M0": 0, "M1": 1, "M2": 2, "M3": 3, "M4": 3}.get(ms[:2], 2)


DOCTRINE_LINES = [
    "## Treatment doctrine (§45.1, abridged)", "",
    "- `exit` with a `narrow:` fallback: the milestone closes on the fallback only with that fallback's own independent "
    "receipt; the failed verdict stays on record and the milestone admits only the narrowed scope.",
    "- `exit` tagged `date moves` or `date moves (…)`: no closing fallback; a kill in the "
    "parentheses is containment while the milestone stays open and its date moves.",
    "- Mixed row (`date moves on X; narrow: Y`): the narrowed receipt covers only the non-safety failure Y; failure X "
    "moves the date. Safety, isolation, integrity, allowlist and wedge-trace predicates never close on a fallback.",
    "- `capability`: failure withholds only that capability, under its named fallback; the milestone can still close.",
    "- `monitor`: never blocks and never counts as a pass. A window such as `M0–M1` is claimed at the end of the window.",
    ""]
# Beads whose stage rows are independent batteries: emitted as one child bead per stage row (BD-nnn.kk); the
# parent closes after its children, and a dependency on the parent is pointed at the child of the same gate family.
SPLIT = {"BD-021"}
# sibling edges inside a split: INT-NUM-001 compares the owned LP and WLS kernels with their oracles (§35.7)
SPLIT_SIBLING_DEPS = {"INT-NUM-001": ["GATE-PLANT-01", "GATE-TALLY-01"]}


def family(gid):
    return re.sub(r"-\d+$", "", gid)


def render(bd, title, done, my_rows, deps, prereq, ms, wp_ids, notes=(), context=True, children=()):
    text_ids = ID_RX.findall(" ".join([title, done] + [r["gate"] + " " + r["fallback"] for r in my_rows]))
    gate_ids = []
    for g in [r["gate"] for r in my_rows] + text_ids:
        if (g.startswith("GATE-") or g.startswith("INT-") or g.startswith("KILL-")) and g not in gate_ids:
            gate_ids.append(g)
    lines = [f"# {bd} — {title}", ""]
    lines += [f"Milestone **{ms}** · work package(s) {', '.join(wp_ids) or '—'} · source: "
              "`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §47 (this bead), §46.2 (its WP), §45.3 (its stage rows).",
              "This body is generated from the plan and is meant to be sufficient to start work without reading the plan.",
              f"Generated by `planning/tools/plan_to_beads.py` from plan sha256 `{PLAN_SHA}`; polishing edits are made "
              "with `br` and logged under `planning/review/BEADS_*`.", ""]
    lines += ["## Why this bead exists", ""]
    for w in wp_ids:
        if w in wps:
            x = wps[w]
            lines.append(f"- **{w}** ({x['milestone']}): {x['scope']}. Crates/modules: {x['crates']}. "
                         f"WP depends on: {x['deps']}. WP stages: {x['stages']}.")
    lines += list(notes)
    lines += ["", "## Depends on", ""]
    lines += [f"- {d} — {titles.get(d, '')}" for d in deps] or ["- (no blocking bead)"]
    if prereq:
        lines.append(f"- Non-bead prerequisite / note: {prereq}")
    if my_rows:
        lines += ["", "## Stage rows this bead produces (§45.3)", "",
                  "| Milestone | Gate | Stage and scope | Treatment | Fallback on failure |", "|---|---|---|---|---|"]
        lines += [f"| {r['milestone']} | {r['gate']} | {r['scope']} | {r['treatment']} | {r['fallback']} |" for r in my_rows]
    acc = [done,
           "Unit tests for every new type and function, and property tests for each invariant named in the description."]
    if bd in BOOT:
        acc.append(f"A logged e2e script `tests/e2e/{bd.lower()}.sh` that writes a preregistered standalone JSONL "
                     "smoke log with the §40.3 fields, one record per step, without the BD-017 library (this bead "
                     "precedes BD-017 or BD-013). The verifier checks the log once it exists; it earns no early "
                     "milestone or gate credit (§47, ADR-VERIFY-05).")
    else:
        acc.append(f"A logged e2e script `tests/e2e/{bd.lower()}.sh` that writes one JSONL record per step "
                     "through the BD-017 logging library; a missing or reordered step fails the bundle with exit 8.")
    treats = {r["treatment"] for r in my_rows}
    if bd in BOOT and my_rows:
        acc.append("This bead precedes the verifier (BD-013), so it closes on its smoke log and the tests above. The "
                     "independent receipt for each stage row in the description is issued later by the M0 receipt collection "
                     "(BD-068); no gate or milestone credit is claimed before that receipt exists (§47).")
    elif bd in BOOT:
        acc.append("This bead precedes the verifier (BD-013), so it closes on its smoke log and the tests above; "
                     "BD-068 checks the log during M0 receipt collection (§47).")
    if bd in BOOT:
        pass
    elif "exit" in treats:
        narrowable = [r["gate"] for r in my_rows if r["treatment"] == "exit" and "narrow:" in r["fallback"]]
        if narrowable:
            acc.append("For each `exit` stage row in the description, cite the independent verifier's `Pass` receipt id. Only "
                         + ", ".join(dict.fromkeys(narrowable)) + " may instead cite its admitted `narrow:` "
                         "fallback's own independent receipt, with the failed verdict kept (§45.1).")
        else:
            acc.append("For each `exit` stage row in the description, cite the independent verifier's `Pass` receipt id. These rows "
                         "have no narrowing fallback: a failure keeps the milestone open and moves its date (§45.1).")
    if treats & {"capability", "monitor"} and bd not in BOOT:
        acc.append("For each `capability` or `monitor` stage row in the description, cite the independently recorded disposition "
                     "(`Pass`, `Pending`, `Ineligible` or `Fail`). Admission of the capability needs a qualifying "
                     "`Pass`; a failure is withheld under its named fallback, never reported as passed.")
    if not my_rows and bd not in BOOT:
        acc.append("Cite the independent verifier receipt id for the tests and logs above (L5).")
    acc.append("A producer's own passing check is `PassSelfVerified` and never closes a bead (ADJ-R1-3).")
    lines += ["", "## Acceptance criteria", "",
              "The checklist is in this bead's acceptance-criteria field (`br show <id>`). Tick an item with "
              "`br update <id> --check-acceptance N` only when the evidence it names exists; the close reason cites "
              "that evidence (AGENTS.md, Beads)."]
    (OUT / f"{bd}.acceptance.md").write_text("\n".join(f"- [ ] {a}" for a in acc) + "\n", encoding="utf-8")
    if children:
        lines += ["", "## Child beads (each carries its own stage rows, definitions and plan context)", ""]
        lines += [f"- {c} — {titles[c]}" for c in children]
    if gate_ids and context:
        lines += ["", "## Gate and kill definitions (verbatim from the plan)", ""]
        shown = {}
        for g in gate_ids:
            para, where = definition(g)
            if where is None:
                if g.startswith(("GATE-", "KILL-", "INT-")):
                    problems.append(f"{bd}: {g} not in registers")
                continue
            lines.append(f"### {g} — {reg[g][0]} ({where[0]}, {where[1]})")
            lines.append("")
            if len(where) == 3:
                if (where[0], where[1]) in shown:
                    lines += [f"> Defined by a row of the {where[0]} table; the complete {where[0]} text is quoted "
                              f"under {shown[(where[0], where[1])]} above.", ""]
                    continue
                shown[(where[0], where[1])] = g
                lines += [f"Defined by a row of the {where[0]} table. The complete {where[0]} subsection follows, "
                          "because its acceptance prose, rosters and controls need not name the gate:", ""]
            lines += ["> " + ln if ln.strip() else ">" for ln in (para or reg[g][0]).splitlines()]
            lines.append("")
    other = []
    seen = set(gate_ids)
    for blk in [title, done] + [r["scope"] + " " + r["fallback"] for r in my_rows]:
        for i in ID_RX.findall(blk):
            if i not in seen and i in reg:
                seen.add(i)
                other.append(i)
    if other:
        lines += ["", "## Other registered ids this bead touches", ""]
        lines += [f"- **{i}** — {reg[i][0]} ({reg[i][1]}, {reg[i][2]})" for i in other]
        lines.append("")
    secs = []
    if context:
        for g in gate_ids:
            if g in reg:
                m = re.match(r"§(\d+)", reg[g][1])
                if m and m.group(1) not in secs and int(m.group(1)) < 45:
                    secs.append(m.group(1))
        for x in EXTRA_SECTIONS.get(bd, []):
            if x not in secs:
                secs.append(x)
    if secs:
        lines += ["", "## Plan context (home sections)", ""]
    for n in secs:
        part = next((pt for pt, tx in part_text.items() if re.search(rf"^## {n}\. ", tx, re.M)), None)
        if not part:
            problems.append(f"{bd}: no part holds §{n}")
            continue
        head = re.search(rf"^## {n}\. (.*)$", part_text[part], re.M).group(1)
        lines += [f"### §{n} {head} ({part})", ""]
        owns = section(part_text[part], rf"^### {n}\.1\b.*$", r"^#{2,3} ").strip()
        if owns:
            owns = owns if len(owns) <= 1800 else owns[:1800].rsplit(" ", 1)[0] + " …"
            lines += ["What it owns (§%s.1):" % n, ""] + ["> " + ln if ln.strip() else ">" for ln in owns.splitlines()]
            lines.append("")
        ids = [(i, v) for i, v in reg.items() if re.match(rf"§{n}(?:\.|\b)", v[1]) and v[2] == part
               and not i.startswith(("GATE-", "KILL-", "BET-", "GOAL-", "NONGOAL-", "ANTI-", "RISK-", "PM-"))]
        if ids:
            lines += [f"Registered ids defined in §{n} (statement; home):", ""]
            lines += [f"- **{i}** — {v[0]} ({v[1]})" for i, v in ids]
            lines.append("")
    for sub in (EXTRA_SUBSECTIONS.get(bd, []) if context else []):
        n0 = sub.split(".")[0]
        part = next((pt for pt, tx in part_text.items() if re.search(rf"^### {re.escape(sub)}\b", tx, re.M)), None)
        if not part:
            problems.append(f"{bd}: no part holds §{sub}")
            continue
        body = section(part_text[part], rf"^### {re.escape(sub)}\b.*$", r"^#{2,3} ").strip()
        head = re.search(rf"^### {re.escape(sub)}\b(.*)$", part_text[part], re.M).group(1).strip()
        if len(body) > 6000:
            body = body[:6000].rsplit(" ", 1)[0] + " …"
        lines += ["", f"## Plan text: §{sub} {head} ({part})", ""] + body.splitlines()
    lines += [""] + DOCTRINE_LINES
    (OUT / f"{bd}.md").write_text("\n".join(lines), encoding="utf-8")


manifest = []
OUT.mkdir(parents=True, exist_ok=True)
titles = {bd: b["title"] for bd, b in beads.items()}
plan = []  # (bd, title, done, rows, deps, prereq, ms, wps, notes, context, children, type, labels-extra)
children_of = {}
for bd, b in sorted(beads.items()):
    my_rows = [r for r in rows if r["bead"] == bd]
    ms = milestone_of(bd)
    wp_ids = sorted({r["wp"] for r in my_rows}) or WP_FALLBACK.get(bd, [])
    for w in wp_ids:
        if w not in wps:
            problems.append(f"{bd}: unknown {w}")
    deps, prereq = [], ""
    dt = b["deps_text"]
    coll = next(((m, k) for m, cs in COLLECTORS.items() for k, c in enumerate(cs) if c == bd), None)
    if bd in BUNDLES:
        m = BUNDLES[bd]
        own = sorted({r["gate"] for r in rows if r["bead"] == bd and r["milestone"].endswith(m)})
        if own:
            problems.append(f"SELF-EDGE {bd}: the {m} bundle is named as the producer of {', '.join(own)} on its own "
                            "milestone; move the stage to a concrete producer bead (A01)")
        deps = sorted({r["bead"] for r in rows if r["treatment"] == "exit" and r["milestone"].endswith(m)
                       and r["bead"] != bd} | set(re.findall(r"BD-\d{3}", dt)))
        prereq = dt
    elif coll:
        m, k = coll
        later = set(COLLECTORS[m][k:])
        bundle_m = {b_ for b_, mm in BUNDLES.items() if mm == m}
        deps = sorted(({r["bead"] for r in rows if r["treatment"] == "exit" and r["milestone"].endswith(m)}
                       - later - bundle_m) | ({PREV_BUNDLE[m]} if m in PREV_BUNDLE else set()))
        prereq = dt
    elif dt.startswith("none to start"):
        prereq = dt
    else:
        parts_ = dt.split(";", 1)
        deps = re.findall(r"BD-\d{3}", parts_[0])
        prereq = parts_[1].strip() if len(parts_) > 1 else ""
    for d in deps:
        if d not in beads:
            problems.append(f"{bd}: unknown dependency {d}")
    notes = []
    if bd in EPICS:
        notes.append("- This is a milestone **epic**. It is split into stage beads at the end of the previous milestone, "
                     "using its §45.3 rows and the runtime, power and compute measured by then; the split keeps one exit "
                     "bead that depends on every required stage bead (§47).")
    if coll:
        notes.append(f"- This is a **{coll[0]} collector**: it measures or collects on the finished {coll[0]} tree, so it "
                     f"depends on every other producer of {coll[0]} exit evidence; the bundle assembles its receipt (§46.3).")
    if bd in BUNDLES:
        notes.append(f"- This is the **{BUNDLES[bd]} milestone bundle**: it closes the milestone by collecting the signed "
                     f"receipts of every `exit` row claimed at {BUNDLES[bd]} (§45.1, §45.3).")
    kids = []
    if bd in SPLIT:
        for k, r in enumerate(my_rows, 1):
            c = f"{bd}.{k:02d}"
            scope = r["scope"] if len(r["scope"]) <= 90 else r["scope"][:90].rsplit(" ", 1)[0] + " …"
            titles[c] = f"{r['gate']} {r['milestone']}: {scope}"
            kids.append(c)
            plan.append(dict(bd=c, title=titles[c], rows=[r], deps=list(deps), prereq=prereq, ms=r["milestone"],
                             wps=[r["wp"]], context=True, kids=(), type="task", extra=["battery"],
                             done=(f"{r['gate']} ({r['milestone']}): {r['scope']}; expected values derived independently "
                                   f"of the implementation and one recorded run (child of {bd})"),
                             notes=[f"- Child of **{bd}** ({b['title']}): one independent battery of that bead. "
                                    "Apart from sibling edges listed under Depends on, batteries share no state and can be worked in parallel."]))
        gate_child = {next(p_ for p_ in plan if p_["bd"] == c)["rows"][0]["gate"]: c for c in kids}
        for c in kids:
            pc = next(p_ for p_ in plan if p_["bd"] == c)
            sib = [gate_child[g] for g in SPLIT_SIBLING_DEPS.get(pc["rows"][0]["gate"], []) if g in gate_child]
            if sib:
                pc["deps"] += sib
                pc["notes"].append("- It compares kernels owned by its sibling batteries " + ", ".join(sib)
                                   + ", so it waits for them.")
        children_of[bd] = kids
        notes.append(f"- This bead is split into {len(kids)} child beads, one per battery (§47); it closes after "
                     "every child closes with its verifier receipt and the combined battery re-runs on one build.")
    plan.append(dict(bd=bd, title=b["title"], rows=my_rows, deps=deps + kids, prereq=prereq, ms=ms, wps=wp_ids,
                     context=bd not in SPLIT, kids=kids, type="epic" if bd in EPICS else "task",
                     extra=(["epic"] if bd in EPICS else []) + (["milestone-bundle"] if bd in BUNDLES else [])
                     + (["milestone-collector"] if coll else []),
                     done=b["done"], notes=notes))
# a dependency on a split parent points at the child (or children) of the same gate family, when one exists
for x in plan:
    if x["bd"] in BUNDLES or "battery" in x["extra"] or "milestone-collector" in x["extra"]:
        continue
    fams = {family(r["gate"]) for r in x["rows"]}
    new = []
    for d in x["deps"]:
        if d in children_of and d != x["bd"]:
            match = [c for c in children_of[d] if family(next(p for p in plan if p["bd"] == c)["rows"][0]["gate"]) in fams]
            new += match or [d]
        else:
            new.append(d)
    x["deps"] = list(dict.fromkeys(new))
# Provisional M2–M4 children. §47 splits each epic at the end of the previous milestone, because study sizes and
# admitted scopes depend on what that milestone measures. So that no stage row lives only inside an epic body, the
# generator carries each epic's §45.3 rows as one deferred child per work package, plus the scope and receipt
# collectors the split must keep (§46.3). The children stay `deferred` until the split re-scopes them; they fix no
# study size. Exit-row children and the collectors block the epic (its exit bead). Capability-only children are read
# by the next epic, as M1's capability beads are read by BD-045; at M4 the epic reads them.
EPIC_MS = {"BD-045": "M2", "BD-046": "M3", "BD-047": "M4"}
NEXT_EPIC = {"BD-045": "BD-046", "BD-046": "BD-047"}
NEXT_EPIC_INV = {v: k for k, v in NEXT_EPIC.items()}
# §46.2 work-package dependencies of the M2–M4 packages, without optional qualifiers (WP-23 "for any admitted T1
# feature" and WP-25's "admitted features of WP-23" stay optional, per BD-045's "without depending on optional T1").
# Qualified dependencies apply only at the milestone the qualifier names.
WPDEPS = {"WP-20": ["WP-08", "WP-15", "WP-29"], "WP-21": ["WP-16", "WP-18", "WP-20", "WP-24"],
          "WP-22": ["WP-17", "WP-19", "WP-28"], "WP-23": ["WP-14", "WP-16"], "WP-24": ["WP-16", "WP-18"],
          "WP-25": ["WP-09", "WP-14", "WP-20", "WP-21", "WP-22"], "WP-26": ["WP-13", "WP-18", "WP-22"],
          "WP-27": ["WP-18", "WP-21", "WP-24", "WP-26"], "WP-33": ["WP-12", "WP-15", "WP-18", "WP-21"],
          "WP-34": ["WP-16", "WP-22", "WP-24"], "WP-35": ["WP-16", "WP-21", "WP-24", "WP-33", "WP-34"],
          "WP-36": ["WP-12", "WP-21"], "WP-37": ["WP-16", "WP-22", "WP-35"], "WP-38": ["WP-25", "WP-33", "WP-27"]}
WPDEPS_AT = {("BD-046", "WP-35"): ["WP-25"], ("BD-047", "WP-36"): ["WP-26"]}  # "WP-25 for the M3 episodes"; local data
PREV_MS = {"M2": "M1", "M3": "M2", "M4": "M3"}
# a child starts from the previous milestone's exit bead; the epic itself keeps reading the M1 capability dispositions
# its §47 row names. Only the M1 capability beads a WP's own text needs are added to its child: the geo proofs for
# WP-20 ("fquarry-geo if both GATE-GEO-04 proofs"), cockpit v0 for WP-24's scoped cockpit (GATE-SURF-03), and the
# operator data-access package for WP-22's field admission (BD-045 tracks the partner review). WP-22's §46.2 WP-19
# has no epic child, so its M1 bead BD-063 (cockpit v0, whose `QueryReadStamp` the MCP replies carry) is named here.
BASE = {"BD-045": ["BD-044"], "BD-046": ["BD-045"], "BD-047": ["BD-046"]}
EXTRA_PREV = {("BD-045", "WP-20"): ["BD-052", "BD-053"], ("BD-045", "WP-24"): ["BD-063"],
              ("BD-045", "WP-22"): ["BD-056", "BD-063"]}
prov, groups_of, role_of, early_of = {}, {}, {}, {}
entry = {x["bd"]: x for x in plan}
orig = {e: list(entry[e]["deps"]) for e in EPIC_MS}
for e in sorted(EPIC_MS):  # pass 1: ids, rows and roles
    m = EPIC_MS[e]
    groups = {}
    for r in rows:
        if r["bead"] == e:
            groups.setdefault(r["wp"], []).append(r)
    order = [w for w in sorted(groups) if w not in ("WP-01", "WP-06")] + [w for w in ("WP-01", "WP-06") if w in groups]
    for k, w in enumerate(order, 1):
        prov[(e, w)] = f"{e}.{k:02d}"
        groups_of[(e, w)] = groups[w]
        early_of[(e, w)] = any(not r["milestone"].startswith(EPIC_MS[e]) for r in groups[w])
        role_of[(e, w)] = ("collector" if w in ("WP-01", "WP-06") else
                           "exit" if any(r["treatment"] == "exit" for r in groups[w]) else "capability")


def latest(e, w, strict):
    # a same-epic child that only claims a window row registered earlier (M3's WP-20 claim of GATE-TWIN-DEC-01) is
    # not what a sibling's dependency on that work package means; the sibling needs the package's earlier child
    src = [pe for pe in sorted(EPIC_MS) if (pe < e if strict else pe <= e) and (pe, w) in prov
           and not (pe == e and early_of[(pe, w)])]
    return prov[(src[-1], w)] if src else None


consumers = {}
for e in sorted(EPIC_MS):  # pass 2: dependencies, bodies, epic wiring
    m = EPIC_MS[e]
    mine = [(w, c) for (e_, w), c in prov.items() if e_ == e]
    exit_kids = [c for w, c in mine if role_of[(e, w)] == "exit"]
    cap_kids = [c for w, c in mine if role_of[(e, w)] == "capability"]
    for w, c in mine:
        g, role = groups_of[(e, w)], role_of[(e, w)]
        early = any(not r["milestone"].startswith(m) for r in g)  # a window row such as M2–M3 under the M3 epic
        if w == "WP-01":
            deps_c = exit_kids + BASE[e]
            title_c = f"{m} scope measurement on the finished {m} tree (provisional)"
        elif w == "WP-06":
            deps_c = exit_kids + [prov[(e, "WP-01")]] + BASE[e]
            title_c = f"{m} receipt collection and design lint (provisional)"
        else:
            deps_c = list(BASE[NEXT_EPIC_INV[e]] if early and e in NEXT_EPIC_INV else BASE[e])
            deps_c += EXTRA_PREV.get((e, w), [])
            same = latest(e, w, strict=True)
            if same:
                deps_c.append(same)
            for dw in WPDEPS.get(w, []) + WPDEPS_AT.get((e, w), []):
                d_ = latest(e, dw, strict=False)
                if d_ and d_ != c:
                    deps_c.append(d_)
            sc = wps[w]["scope"]
            title_c = f"{m} {w}: " + (sc if len(sc) <= 80 else sc[:80].rsplit(" ", 1)[0] + " …") + " (provisional)"
        titles[c] = title_c
        when = (f"the {m} split (end of {PREV_MS[m]})" if not early else
                f"the split that opens its window (end of {PREV_MS[g[0]['milestone'][:2]]})")
        notes_c = [f"- **Provisional child of {e}** ({beads[e]['title']}). It carries the §45.3 rows that work package "
                   f"{w} owes at {m}. It stays `deferred` until {when}. That split fixes study sizes, rosters and admitted "
                   "scopes from the measured dispositions, and may merge, re-scope or add beads, but keeps every stage row "
                   "(§47). Do not start it before then.",
                   f"- Epic acceptance this child serves: {beads[e]['done']}"]
        if role == "collector":
            notes_c.append(f"- This is the **{m} {'scope' if w == 'WP-01' else 'receipt'} collector**: it depends on every "
                           f"{m} exit-row child, and the epic only assembles its receipt (§46.3).")
        done_c = (f"each §45.3 {g[0]['milestone']} stage row in the description reaches an independently recorded "
                  f"disposition at the scope {when} registers")
        plan.append(dict(bd=c, title=title_c, rows=g, deps=list(dict.fromkeys(deps_c)), prereq=f"deferred until {when}",
                         ms=m, wps=[w], context=True, kids=(), type="task",
                         extra=["provisional"] + (["milestone-collector"] if role == "collector" else []),
                         done=done_c, notes=notes_c, status="deferred"))
    ent = entry[e]
    colls = [prov[(e, w)] for w in ("WP-01", "WP-06") if (e, w) in prov]
    ent["deps"] = list(dict.fromkeys(orig[e] + exit_kids + colls))
    ent["rows"] = []
    ent["kids"] = [c for w, c in mine]
    ent["notes"] = ent["notes"] + [
        f"- Its §45.3 rows are carried by the provisional children listed below. Exit-row children and the two "
        f"collectors block this epic; capability-only children ({', '.join(cap_kids) or 'none'}) are read by "
        f"{NEXT_EPIC.get(e, 'this epic')}, as M1's capability beads are read by BD-045. This epic issues no stage "
        "receipt itself; it assembles the collectors' receipts (§46.3)."]
    consumers[e] = cap_kids
for e, kids_ in consumers.items():
    tgt = NEXT_EPIC.get(e, e)
    entry[tgt]["deps"] = list(dict.fromkeys(entry[tgt]["deps"] + kids_))
# local transitive reduction on provisional children: drop a dependency another of its dependencies already reaches
gdeps = {x["bd"]: x["deps"] for x in plan}


def reach_from(n, seen):
    for d in gdeps.get(n, []):
        if d not in seen:
            seen.add(d)
            reach_from(d, seen)
    return seen


for x in plan:
    if x.get("status") == "deferred":
        keep = []
        for d in x["deps"]:
            others = set()
            for o in x["deps"]:
                if o != d:
                    reach_from(o, others)
            if d not in others:
                keep.append(d)
        x["deps"] = keep
        gdeps[x["bd"]] = keep
# bootstrap beads: everything BD-017 (logging library) or BD-013 depends on, transitively (§47)
pdeps = {x["bd"]: x["deps"] for x in plan}
BOOT = set()


def ancestors(n):
    for d in pdeps.get(n, []):
        if d not in BOOT:
            BOOT.add(d)
            ancestors(d)


ancestors("BD-017")
ancestors("BD-013")
for x in plan:
    render(x["bd"], x["title"], x["done"], x["rows"], x["deps"], x["prereq"], x["ms"], x["wps"], x["notes"],
           x["context"], x["kids"])
    crates = []
    for w in x["wps"]:
        for cr in re.findall(r"`((?:fquarry-[a-z0-9-]+|xtask)(?:::[a-z0-9_]+)?)`", wps.get(w, {}).get("crates", "")):
            cr = cr.split("::")[0]
            if cr not in crates:
                crates.append(cr)
    labels = ([x["ms"].lower().replace("–", "-")] + [w.lower() for w in x["wps"]] + x["extra"]
              + [f"crate:{cr}" for cr in crates])
    manifest.append(dict(id=x["bd"], title=f"{x['bd']} {x['title']}", type=x["type"], priority=prio(x["ms"]),
                         labels=labels, deps=x["deps"], prereq=x["prereq"], body=f"{x['bd']}.md",
                         acceptance=f"{x['bd']}.acceptance.md", status=x.get("status", "open")))
manifest.sort(key=lambda m: m["id"])
# content probes (§47): a table-defined gym row and a table-defined surface row must carry their home criteria
CONTRACT_PROBES = {
    "BD-043": ["Freeze M1 tasks in five groups of four", "at most ten", "commands per task"],
    "BD-041": ["20 observationally equivalent pairs per channel", "both Linux and macOS"],
}
for b_, needles in CONTRACT_PROBES.items():
    body_ = (OUT / f"{b_}.md").read_text(encoding="utf-8")
    flat = re.sub(r"\s*\n>\s*", " ", body_)
    for nd in needles:
        if nd not in flat:
            problems.append(f"{b_}: generated body lacks home criterion {nd!r}")

(OUT / "manifest.json").write_text(json.dumps(manifest, indent=1, ensure_ascii=False), encoding="utf-8")

# cycle check on the bead graph
graph = {m["id"]: m["deps"] for m in manifest}
state = {}


def visit(n, stack):
    state[n] = 1
    for d in graph.get(n, []):
        if state.get(d) == 1:
            problems.append("cycle: " + " -> ".join(stack + [n, d]))
        elif not state.get(d):
            visit(d, stack + [n])
    state[n] = 2


for n in graph:
    if not state.get(n):
        visit(n, [])


def reaches(a, b):
    seen, todo = set(), [a]
    while todo:
        n = todo.pop()
        if n == b:
            return True
        if n not in seen:
            seen.add(n)
            todo += graph.get(n, [])
    return False


for a, b, why in REQUIRED_PATHS:
    if a in graph and not reaches(a, b):
        problems.append(f"PATH {a} has no dependency path to {b}: {why}")
orphans = [n for n in graph if not any(n in v for v in graph.values()) and n not in ("BD-047",)]

# work-package checks: one owner per ordinary bead, an acyclic induced WP graph, and every induced WP edge implied
# by the §46.2 "Depends on" column (transitively) (ranges such as WP-13–WP-16 count; prose qualifiers are ignored)
bead_wps = {m["id"]: [x.upper() for x in m["labels"] if x.startswith("wp-")] for m in manifest}
labels_of = {m["id"]: m["labels"] for m in manifest}
for m in manifest:
    if m["type"] == "task" and not {"milestone-bundle", "milestone-collector"} & set(m["labels"]) and len(bead_wps[m["id"]]) > 1:
        problems.append(f"{m['id']}: owned by several work packages {bead_wps[m['id']]}")


def declared(w):
    out = set()
    for a, b in re.findall(r"WP-(\d+)(?:\s*[–-]\s*WP-(\d+))?", wps.get(w, {}).get("deps", "")):
        out |= {f"WP-{k:02d}" for k in range(int(a), int(b or a) + 1)}
    return out


def closure(w, seen=None):
    seen = set() if seen is None else seen
    for d in declared(w) - seen:
        seen.add(d)
        closure(d, seen)
    return seen


wgraph, undeclared = {}, []
for m in manifest:
    if m["type"] != "task" or {"milestone-bundle", "milestone-collector"} & set(m["labels"]):
        continue
    for d in m["deps"]:
        for wa in bead_wps[m["id"]]:
            if d in BUNDLES or d in EPIC_MS or any(c_ == d for cs_ in COLLECTORS.values() for c_ in cs_) \
                    or "provisional" in labels_of.get(d, []):
                continue
            for wb in bead_wps.get(d, []):
                if wa != wb:
                    wgraph.setdefault(wa, set()).add(wb)
                    if wb not in closure(wa):
                        undeclared.append(f"{wa}->{wb} ({m['id']}->{d})")
wstate = {}


def wvisit(n, stack):
    wstate[n] = 1
    for d in sorted(wgraph.get(n, ())):
        if wstate.get(d) == 1:
            problems.append("WP cycle: " + " -> ".join(stack + [n, d]))
        elif not wstate.get(d):
            wvisit(d, stack + [n])
    wstate[n] = 2


for n in sorted(wgraph):
    if not wstate.get(n):
        wvisit(n, [])
if undeclared:
    print("note: induced WP edges not declared in §46.2:", "; ".join(sorted(set(undeclared))))
print(f"beads={len(manifest)} stage_rows={len(rows)} wps={len(wps)} edges={sum(len(v) for v in graph.values())} "
      f"sinks_besides_BD-047={orphans}")
if problems:
    print("\n".join(problems), file=sys.stderr)
    sys.exit(3)
