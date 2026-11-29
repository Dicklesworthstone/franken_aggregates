#!/usr/bin/env python3
"""Justification check: every ADR's defining paragraph must carry a rationale, not just a decision.

Usage: python3 -I planning/tools/check_adr_rationale.py <plan_parts dir> [--min 220]
Prints ADRs whose defining text is short or has no rationale marker. Exit 3 if any are flagged.
"""
import pathlib
import re
import sys

D = pathlib.Path(sys.argv[1])
MIN = int(sys.argv[sys.argv.index("--min") + 1]) if "--min" in sys.argv else 220
reg = (D / "GEN_registers.md").read_text(encoding="utf-8")
texts = {p.stem: p.read_text(encoding="utf-8") for p in D.glob("P*.md")}
WHY = re.compile(r"\b(because|so that|so a|so the|so no|otherwise|since|why|which means|prevents?|avoids?|"
                 r"rather than|instead of|without (it|this)|the reason|keeps?|lets?|ensures?|guarantees?|"
                 r"fails?|cannot|would|risk|trade-?off|cost)\b", re.I)
flag = []
n = 0
for line in reg.splitlines():
    m = re.match(r"^\| (ADR-[A-Z0-9-]+) \| (.*?) \| (§[\d.]+) \| (\w+) \|$", line)
    if not m:
        continue
    n += 1
    adr, stmt, home, part = m.groups()
    t = texts.get(part, "")
    # the defining block: from the first bold mention of the ADR to the next blank line or next bold ADR/heading
    k = t.find(f"**{adr}")
    if k < 0:
        k = t.find(adr)
    if k < 0:
        flag.append((adr, home, part, 0, "not found in part"))
        continue
    end = len(t)
    for pat in ("\n\n", f"\n**ADR-", "\n#", "\n- **ADR-"):
        j = t.find(pat, k + len(adr))
        if 0 <= j < end:
            end = j
    blk = t[k:end]
    line_start = t.rfind("\n", 0, k) + 1
    if t.startswith("#", line_start):  # ADR defined by a section heading: the section is its block
        nxt_h = t.find("\n#", k)
        blk = t[k: len(t) if nxt_h < 0 else nxt_h]
    # a rationale paragraph directly after the block ("**Why.**", "*Why:*") belongs to the same decision
    nxt = t[end:].lstrip("\n")
    if end < len(t) and t[end:end + 2] == "\n\n" and re.match(r"(\*\*Why|\*Why|- \*Why|  \*Why)", nxt):
        stop = nxt.find("\n\n")
        blk += "\n" + (nxt if stop < 0 else nxt[:stop])
    reason = WHY.search(blk)
    if len(blk) < MIN or not reason:
        flag.append((adr, home, part, len(blk), "no rationale marker" if not reason else "short"))
print(f"ADRs={n} flagged={len(flag)}")
for f in flag:
    print(" | ".join(map(str, f)))
sys.exit(3 if flag else 0)
