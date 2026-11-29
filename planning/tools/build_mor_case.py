#!/usr/bin/env python3
"""Assemble MOR_CASE.md from the lead header and the extracted research evidence rows.

Usage: python3 -I build_mor_case.py <header.md> <evidence_rows_all.tsv> <verification_ledger.md|-> <out.md>
Writes <out.md> only if it does not exist, or to <out.md>.next if it does (then the caller moves it).
Also writes <out.md>.idmap.tsv mapping E### to (src, tmp_id).
"""
import csv
import pathlib
import re
import sys

header = pathlib.Path(sys.argv[1]).read_text(encoding='utf-8')
tsv = pathlib.Path(sys.argv[2])
ledger_arg = sys.argv[3]
out = pathlib.Path(sys.argv[4])

PARTS = [
    ('R1', 'A', 'Model project cross-cutting architecture and the sibling gym pattern'),
    ('R2', 'B', 'Model project domain subsystems and aggregates analogues; reusable mining code'),
    ('R3', 'C', 'FrankenSim and its materials database'),
    ('R4', 'D', 'franken_accounting; accounting and tax rules for aggregates'),
    ('R5', 'E', 'asupersync and the franken suite'),
    ('R7', 'F', 'Technical methods, regulation and the vendor landscape'),
    ('R6a', 'G', 'U.S. federal and national public data'),
    ('R6b', 'H', 'U.S. state and Canadian public data'),
    ('R8', 'I', 'U.S. industry structure, geography and calibration anchors'),
]
REPORT = {
    'R1': 'planning/research/R1_mining_architecture_and_gym_pattern.md',
    'R2': 'planning/research/R2_mining_subsystems_to_aggregates_analogues.md',
    'R3': 'planning/research/R3_frankensim_matdb_and_aggregates_expansion.md',
    'R4': 'planning/research/R4_franken_accounting_and_aggregates_pack.md',
    'R5': 'planning/research/R5_asupersync_suite_inventory_for_aggregates.md',
    'R6a': 'planning/research/R6a_us_federal_public_data.md',
    'R6b': 'planning/research/R6b_state_and_canada_public_data.md',
    'R7': 'planning/research/R7_technical_methods_and_vendor_landscape.md',
    'R8': 'planning/research/R8_us_industry_structure_geography_and_anchors.md',
}

rows = list(csv.DictReader(open(tsv, encoding='utf-8'), delimiter='\t'))


LOCAL = re.compile(r'(\.(md|rs|toml|json|jsonl|txt|py|lock|tsv|yaml|sh)\b)|(@\s*[0-9a-f]{7,})|\bDR[12]:|\bMP:|\bFP:|crates/|xtask|registries/', re.I)


def kind(label: str, anchor: str, statement: str, src: str = '') -> str:
    lab = label.strip().strip('*').upper()
    if lab.startswith('FACT[U]') or 'FACT [U]' in lab:
        return 'EXTERNAL-UNVERIFIED'
    if lab.startswith('HYPOTHESIS'):
        return 'UNTESTED'
    if lab.startswith('OPEN'):
        return 'OPEN'
    if lab.startswith('TARGET'):
        return None  # design target, excluded
    if lab.startswith('DESIGN'):
        if 'deriv' in anchor.lower() or re.search(r'\b(R\d|S\d+|E\d+)', anchor):
            return 'DERIVATION'
        return None
    dagger = '†' if '†' in label else ''
    if re.search(r'https?://|www\.|\.gov|\.org|\.com|\.ca\b|sec\.gov', anchor, re.I):
        return 'DIGEST-EXT' + dagger
    if re.search(r'deriv', anchor, re.I):
        return 'DERIVATION'
    if src in ('R6a', 'R6b', 'R7', 'R8') and not LOCAL.search(anchor):
        return 'DIGEST-EXT' + dagger  # anchor refers to a source listed in the report
    return 'DIGEST-ART' + dagger


def esc(s: str) -> str:
    return s.replace('|', '\\|').replace('\n', ' ').strip()


lines = [header.rstrip('\n'), '']
if ledger_arg != '-':
    lines.append(pathlib.Path(ledger_arg).read_text(encoding='utf-8').rstrip('\n'))
    lines.append('')
idmap = []
n = 100
excluded = 0
for src, part, title in PARTS:
    sub = [r for r in rows if r['src'] == src]
    lines.append(f'## Part {part} — {title}')
    lines.append('')
    lines.append(f'Source report: `{REPORT[src]}` (evidence-rows table). Original row IDs kept in the last column.')
    lines.append('')
    lines.append('| ID | Kind | Statement | Anchor | Report row |')
    lines.append('|---|---|---|---|---|')
    for r in sub:
        k = kind(r['label'], r['anchor'], r['statement'], src)
        if k is None:
            excluded += 1
            continue
        n += 1
        eid = f'E{n:03d}' if n < 1000 else f'E{n}'
        lines.append(f"| {eid} | {k} | {esc(r['statement'])} | {esc(r['anchor'])} | {src}:{esc(r['tmp_id'])} |")
        idmap.append((eid, src, r['tmp_id'], k))
    lines.append('')

target = out if not out.exists() else out.with_suffix(out.suffix + '.next')
with open(target, 'x', encoding='utf-8') as fh:
    fh.write('\n'.join(lines) + '\n')
mp = pathlib.Path(str(target) + '.idmap.tsv')
with open(mp, 'w' if mp.exists() is False else 'x', encoding='utf-8') as fh:
    fh.write('eid\tsrc\ttmp_id\tkind\n')
    for row in idmap:
        fh.write('\t'.join(row) + '\n')
print(f'wrote {target}: rows={len(idmap)} excluded={excluded} last={idmap[-1][0]}')
from collections import Counter
print(Counter(k for *_, k in idmap))
