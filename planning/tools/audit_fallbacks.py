#!/usr/bin/env python3
"""Find home gate text whose exit fallback contradicts the P8 §45.3 stage register.

Usage: python3 -I planning/tools/audit_fallbacks.py [planning/plan_parts]

§45.3 decides, for each exit stage, whether a failure moves the date, narrows scope, or (mixed) does one for named
failures and the other otherwise. Home sections restate this in their gate tables and TARGET paragraphs, and they
drift when §45.3 is retagged. For every table row or TARGET line outside P8 that names a gate and an `M<k> exit`
stage, this tool looks up the §45.3 exit row(s) for that gate and milestone and reports:
  * NARROWS: the home offers a `narrow:` (or "narrow to") fallback while every matching §45.3 row is pure
    `date moves`;
  * UNKNOWN: the home names an exit stage that §45.3 does not register.
Exit 0 when clean, 3 when any finding is reported (a lint, not a verdict). Never edits a part.
"""
import pathlib
import re
import sys

parts = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "planning/plan_parts")
p8 = (parts / "P8_lead.md").read_text(encoding="utf-8")
reg = p8[p8.index("### 45.3"):p8.index("### 45.4")]
exits = {}
for ln in reg.splitlines():
    m = re.match(r"^\| (M[0-4])(?:–(M[0-4]))? \| ((?:GATE|INT)-[A-Z0-9-]+) \|", ln)
    if not m:
        continue
    c = [x.strip() for x in ln.strip().strip("|").split("|")]
    if c[3] != "exit":
        continue
    lo, hi = int(m.group(1)[1]), int((m.group(2) or m.group(1))[1])
    for k in range(lo, hi + 1):
        exits.setdefault((c[1], k), []).append(c[6])

STAGE = re.compile(r"\bM([0-4])(?:[–-]M([0-4]))? exit\b")
GATE = re.compile(r"\b((?:GATE|INT)-[A-Z]+(?:-[A-Z]+)*-\d{2,3})\b")
NARROW = re.compile(r"narrow(?::| to)", re.I)
findings = []
for f in sorted(parts.glob("P*.md")):
    if f.name == "P8_lead.md" or f.name.startswith(("GEN_", "MO-")):
        continue
    for n, ln in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
        is_row, is_target = ln.startswith("|"), "TARGET" in ln[:40]
        if not (is_row or is_target):
            continue
        st = STAGE.search(ln)
        g = GATE.search(ln)
        if not st or not g:
            continue
        gid = g.group(1)
        ks = range(int(st.group(1)), int(st.group(2) or st.group(1)) + 1)
        fbs = [fb for k in ks for fb in exits.get((gid, k), [])]
        if not fbs:
            findings.append(f"UNKNOWN {f.name}:{n} {gid} M{st.group(1)} exit is not a §45.3 exit row")
            continue
        if NARROW.search(ln) and all("narrow:" not in fb for fb in fbs):
            findings.append(f"NARROWS {f.name}:{n} {gid} M{st.group(1)}: home narrows; §45.3 says {fbs[0][:70]!r}")
for x in findings:
    print(x)
print(f"exit_stages={len(exits)} findings={len(findings)}")
sys.exit(3 if findings else 0)
