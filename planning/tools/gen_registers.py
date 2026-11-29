#!/usr/bin/env python3
"""Consolidate every plan part's PART-REGISTERS block into generated registers for the FrankenAggregates plan.

Usage: python3 -I planning/tools/gen_registers.py planning/plan_parts [--out FILE]

Reads each part `*.md` in the parts directory (skips GEN_*, MO-*, INTEGRATION*), extracts the fenced block opened by
a line starting with ```PART-REGISTERS (rows `ID | text | §ref`; `#` lines are comments) and:
  * reports duplicate IDs (two parts, or twice in one part) and malformed rows;
  * checks FQUARRY-REF codes against the spine §S10 blocks and the exit-code table (an exit must appear in the row
    text as `exit N` or `(N)`);
  * writes GEN_registers.md with one table per family. assemble_plan.py imports `collect` and `render_family`.
Exit 0 when clean, 8 on any problem (spine exit 8 = verification failure), 2 on a usage error. Never edits a part.
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

PART_ORDER = ["P01_lead", "P2", "P3A", "P3B", "P3C", "P4", "P5", "P6A", "P6B", "P7_lead", "P8_lead",
              "PA_lead", "PB_lead", "PC_lead", "PD_lead", "PG_lead", "PH_lead", "PI_lead", "PJ_lead"]
BLOCKS = [  # (lo, hi, meaning, owner parts) — spine §S10
    (100, 199, "domain law and semantics", {"P2", "P3A", "P3B", "P3C"}),
    (200, 249, "evidence, provenance, staleness, claim support", {"P2", "P6A", "P6B", "P3A"}),
    (250, 299, "data lane: licence, confidentiality, quarantine, mirrors", {"P6B", "P4", "P2"}),
    (300, 399, "authority, mandate, worlds, admission, walls, SoD, release", {"P5", "P3B", "P3C"}),
    (400, 489, "claim limits", {"P3A", "P3B", "P3C", "P4"}),
    (490, 499, "Part II no-claim wording guards", {"P2"}),
    (500, 599, "integration", {"P6A", "P3C", "P5"}),
    (600, 699, "gym", {"P5"}),
    (700, 799, "market wall and commercial", {"P3B", "P4", "P5"}),
    (800, 899, "deposit, plant, product and quality", {"P3A", "P3B"}),
]
EXITS = {0, 2, 3, 4, 5, 6, 7, 8, 9}
FAMILIES = [  # (key, title, regex on ID, consolidated in)
    ("ADR", "Decision records (ADR)", r"^ADR-", "§0.3"),
    ("GATE", "Gates", r"^GATE-", "§41"),
    ("KILL", "Kill criteria", r"^KILL-", "§42"),
    ("RISK", "Risks and pre-mortem causes", r"^(RISK|PM)-", "§43"),
    ("OPEN", "OPEN items", r"^OPEN-", "§44"),
    ("BET", "Program and area bets", r"^BET-", "§3"),
    ("GOAL", "Goals, non-goals, anti-goals", r"^(GOAL|NONGOAL|ANTI)-", "§5"),
    ("INV", "Invariants", r"^INV-", "parts"),
    ("G", "Guards", r"^G-", "§12"),
    ("KA", "Known answers and planted exploits", r"^(KA|KAT|PX)-", "§40"),
    ("FMT", "Formats", r"^FMT-", "App. H"),
    ("UA", "Upstream asks", r"^UA-", "§37/§39"),
    ("REF", "Refusal codes", r"^FQUARRY-REF-", "App. I"),
]
SKIP = ("GEN_", "MO-", "INTEGRATION")


def part_files(d):
    d = Path(d)
    files = [p for p in d.glob("*.md") if not p.stem.startswith(SKIP)]
    return sorted(files, key=lambda p: (PART_ORDER.index(p.stem) if p.stem in PART_ORDER else 99, p.stem))


def blocks_of(path):
    out, inside = [], False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        s = line.strip()
        if s.startswith("```PART-REGISTERS"):
            inside = True
            continue
        if inside and s.startswith("```"):
            inside = False
            continue
        if inside and s and not s.startswith("#"):
            cells = [c.strip() for c in line.split("|")]
            if len(cells) < 3 or not cells[0]:
                out.append((n, cells[0], " | ".join(cells[1:]), "", "MALFORMED"))
                continue
            out.append((n, cells[0], " | ".join(cells[1:-1]), cells[-1], ""))
    return out


REF_RX = re.compile(r"(?<![A-Za-z0-9_:-])((?:ADR|INV|G|GATE|KILL|OPEN|KA-AGG|KAT-AGG|PX-AGG|BET|FMT|UA|RISK|PM|GOAL|"
                    r"NONGOAL|ANTI)-[A-Z0-9]+(?:-[A-Z0-9]+)*)(?![A-Za-z0-9_])")
FOREIGN = re.compile(r"(franken_mining|frankensim|franken_accounting|asupersync)'s own `?$")


def dangling(d, rows):
    """IDs cited in part bodies that no PART-REGISTERS block or the spine defines. A citation of a sibling repository's
    own register is written "franken_mining's own `RISK-17`" and is exempt; `GEN:` markers are not citations."""
    defined = {r[2] for r in rows}
    spine = d.parent / "PLAN_SPINE.md"
    if spine.exists():
        defined |= set(REF_RX.findall(spine.read_text(encoding="utf-8")))
    out = []
    for p in part_files(d):
        t = p.read_text(encoding="utf-8")
        t = re.sub(r"```PART-REGISTERS.*?```", lambda m: "\n" * m.group(0).count("\n"), t, flags=re.S)
        for m in REF_RX.finditer(t):
            if m.group(1) in defined or FOREIGN.search(t[max(0, m.start() - 40):m.start()]):
                continue
            out.append(f"DANGLING {m.group(1)} ({p.name}:{t[:m.start()].count(chr(10)) + 1})")
    return out


def collect(d):
    """Return (rows, problems); rows are (part, line, id, text, ref)."""
    rows, problems, seen = [], [], defaultdict(list)
    for p in part_files(d):
        for n, rid, text, ref, flag in blocks_of(p):
            if flag:
                problems.append(f"MALFORMED {p.name}:{n}: {rid!r}")
                continue
            rows.append((p.stem, n, rid, text, ref))
            seen[rid].append((p.stem, n, text))
    for rid, defs in sorted(seen.items()):
        if len(defs) > 1:
            problems.append(f"DUPLICATE {rid}: " + "; ".join(f"{s}:{n} '{t[:60]}'" for s, n, t in defs))
    for part, n, rid, text, ref in rows:
        m = re.match(r"^FQUARRY-REF-(\d{3})$", rid)
        if not m:
            continue
        code = int(m.group(1))
        blk = next((b for b in BLOCKS if b[0] <= code <= b[1]), None)
        if blk is None:
            problems.append(f"NOBLOCK {rid} ({part}:{n})")
        elif part not in blk[3]:
            problems.append(f"BLOCK {rid} ({part}:{n}) in {blk[0]}-{blk[1]} '{blk[2]}' owned by {sorted(blk[3])}")
        em = re.search(r"\bexit\s*(\d)\b", text, re.I) or re.search(r"\(\s*(\d)\s*\)", text)
        if not em:
            problems.append(f"NOEXIT {rid} ({part}:{n}): '{text[:70]}'")
        elif int(em.group(1)) not in EXITS:
            problems.append(f"BADEXIT {rid} ({part}:{n}): exit {em.group(1)}")
    return rows, problems


def family_rows(rows, key):
    rx = next(f[2] for f in FAMILIES if f[0] == key)
    fam = [r for r in rows if re.match(rx, r[2])]
    if key in ("REF", "GATE", "KILL", "OPEN"):
        fam.sort(key=lambda r: r[2])
    return fam


def render_family(rows, key, with_part=False):
    fam = family_rows(rows, key)
    head = "| ID | Statement | Defined in |" + (" Part |" if with_part else "")
    sep = "|---|---|---|" + ("---|" if with_part else "")
    out = [head, sep]
    for part, n, rid, text, ref in fam:
        out.append(f"| {rid} | {text.replace('|', '/')} | {ref} |" + (f" {part} |" if with_part else ""))
    return "\n".join(out)


def main(argv):
    if len(argv) < 2 or argv[1] in ("-h", "--help"):
        print(__doc__)
        return 2
    d = Path(argv[1])
    out_path = Path(argv[argv.index("--out") + 1]) if "--out" in argv else d / "GEN_registers.md"
    rows, problems = collect(d)
    problems += dangling(d, rows)
    lines = ["<!-- GENERATED by planning/tools/gen_registers.py from PART-REGISTERS blocks; do not edit -->", ""]
    used = set()
    for key, title, rx, target in FAMILIES:
        fam = family_rows(rows, key)
        used.update((r[0], r[1]) for r in fam)
        if fam:
            lines += [f"### {title} ({len(fam)}; consolidated in {target})", "", render_family(rows, key, True), ""]
    rest = [r for r in rows if (r[0], r[1]) not in used]
    if rest:
        lines += [f"### Other IDs ({len(rest)})", "", "| ID | Statement | Defined in | Part |", "|---|---|---|---|"]
        lines += [f"| {rid} | {text.replace('|', '/')} | {ref} | {part} |" for part, n, rid, text, ref in rest]
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    fams = defaultdict(int)
    for r in rows:
        fams[r[2].split("-")[0]] += 1
    print(f"parts={len(part_files(d))} ids={len(rows)} -> {out_path}")
    print("by prefix: " + ", ".join(f"{k}={v}" for k, v in sorted(fams.items(), key=lambda kv: -kv[1])))
    print(f"problems={len(problems)}")
    for p in problems:
        print("  " + p)
    return 8 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
