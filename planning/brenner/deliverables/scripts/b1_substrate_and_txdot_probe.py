#!/usr/bin/env python3
"""Substrate drift probe and TxDOT CRSQC/BRSQC verification script for Brenner Pass B1.

Read-only on sibling repositories (uses git show / git rev-parse only; never runs cargo).
Reads untrusted TxDOT text extracted into the pane scratch directory.
Run with: python3 -I deliverables/scripts/b1_substrate_and_txdot_probe.py
"""
from __future__ import annotations
import json
import os
import re
import subprocess
from collections import Counter

ROOT = "/Users/jemanuel/projects"
SCRATCH = "/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_1/txdot"

REPOS = {
    "asupersync": "22b64e628",
    "frankensim": "1db0c11699",
    "franken_mining": "f3134cb2",
    "franken_accounting": "455fd0fd",
    "frankensqlite": "17176dfe4",
    "fastmcp_rust": "83e91863",
    "frankentui": "0cfce8dd",
    "franken_networkx": "16d42659c",
    "frankenscipy": "f16c708bc",
}


def git(repo: str, *args: str) -> str:
    return subprocess.check_output(
        ["git", "-C", os.path.join(ROOT, repo), *args],
        text=True,
        stderr=subprocess.DEVNULL,
    ).strip()


def probe_substrate() -> None:
    print("=== 1. SUBSTRATE PINS, HEAD DRIFT, ASUPERSYNC LOCKS & LICENCE CHECKS ===")
    for repo, pin in REPOS.items():
        head = git(repo, "rev-parse", "--short=10", "HEAD")
        ahead = git(repo, "rev-list", "--count", f"{pin}..HEAD")
        cargo = git(repo, "show", f"{pin}:Cargo.toml")
        m_lic = re.search(r'^license(?:-file)?\s*=\s*"([^"]+)"', cargo, re.M)
        lic_toml = m_lic.group(1) if m_lic else "(none)"
        try:
            lic_file = git(repo, "show", f"{pin}:LICENSE").splitlines()[0]
        except subprocess.CalledProcessError:
            lic_file = "(no LICENSE)"
        try:
            tc = git(repo, "show", f"{pin}:rust-toolchain.toml")
            m_tc = re.search(r'channel\s*=\s*"([^"]+)"', tc)
            toolchain = m_tc.group(1) if m_tc else "(unspecified)"
        except subprocess.CalledProcessError:
            toolchain = "(no rust-toolchain.toml)"
        try:
            lock = git(repo, "show", f"{pin}:Cargo.lock")
            asup_vers = sorted(
                set(
                    re.findall(
                        r'name = "asupersync"\nversion = "([^"]+)"', lock
                    )
                )
            )
        except subprocess.CalledProcessError:
            asup_vers = ["(no Cargo.lock)"]
        print(
            f"{repo:20s} pin={pin:10s} head={head:10s} +{ahead:3s} "
            f"tc={toolchain:18s} asup_lock={asup_vers} "
            f"Cargo.lic={lic_toml} | LICENSE[1]={lic_file}"
        )

    # Check mining lift drift from 20463525d to 1db0c11699
    print("\n=== 2. FRANKENSIM LIFT DRIFT (20463525d -> 1db0c11699) ===")
    lifts_toml = git("franken_mining", "show", "f3134cb2:registries/lifts.toml")
    sources = re.findall(r'^source\s*=\s*"([^"]+)"', lifts_toml, re.M)
    changed = []
    unchanged = []
    for src in sources:
        b_old = git("frankensim", "rev-parse", f"20463525d:{src}")
        b_new = git("frankensim", "rev-parse", f"1db0c11699:{src}")
        if b_old != b_new:
            changed.append(src)
        else:
            unchanged.append(src)
    commits_between = git("frankensim", "rev-list", "--count", "20463525d..1db0c11699")
    print(f"Commits between mining pin 20463525d and 1db0c11699: {commits_between}")
    print(f"Lifted files total={len(sources)}, changed={len(changed)}, unchanged={len(unchanged)}")
    for c in changed:
        print(f"  CHANGED: {c}")

    # Verify mining JSON vs frankensim TSV incompatibility directly
    print("\n=== 3. MATDB FORMAT PARITY CHECK ===")
    fm_corpus = git("franken_mining", "show", "f3134cb2:crates/fmine-materials/src/corpus.rs")
    fs_pack = git("frankensim", "show", "1db0c11699:xtask/src/matdb_pack.rs")
    fm_emits_json = r'{\"schema\":\"{}\",' in fm_corpus
    fs_expects_header = 'const MANIFEST_HEADER: &str = "frankensim.matdb-manifest.v1";' in fs_pack
    print(f"fmine-materials emits JSON object starting with '{{\"schema\":': {fm_emits_json}")
    print(f"frankensim xtask matdb_pack requires exact TSV line 1 header: {fs_expects_header}")

    # Verify seed-v1 counts directly at 1db0c11699
    seed_entries = git("frankensim", "ls-tree", "--name-only", "1db0c11699", "data/matdb/seed-v1/").splitlines()
    seed_dirs = git("frankensim", "ls-tree", "-d", "--name-only", "1db0c11699", "data/matdb/seed-v1/").splitlines()
    print(f"frankensim seed-v1 entries={len(seed_entries)}, pack_dirs={len(seed_dirs)}, other={len(seed_entries)-len(seed_dirs)}")


def probe_txdot(filename: str, label: str) -> None:
    path = os.path.join(SCRATCH, filename)
    if not os.path.exists(path):
        print(f"\n=== TxDOT {label}: NOT FOUND at {path} ===")
        return
    with open(path, "r", encoding="utf-8", errors="replace") as f:
        text = f.read()
    lines = text.splitlines()
    print(f"\n=== 4. TxDOT {label} EMPIRICAL AUDIT ({len(lines)} lines) ===")
    cp_hits = [i + 1 for i, l in enumerate(lines) if "copyright" in l.lower()]
    print(f"Copyright mentions: {len(cp_hits)} {cp_hits[:5]}")
    for kw in ["FA - RSAI", "FA-RSAI", "CoTE", "Tex-499-A", "June 30, 2026"]:
        hits = [(i + 1, l.strip()) for i, l in enumerate(lines) if kw in l]
        print(f"Keyword '{kw}': {len(hits)} hits; first={hits[0] if hits else None}")

    # Parse producer rows: 7-digit producer code + material code(s) like "018" or "018, 061"
    row_re = re.compile(r"\b(\d{7})\s+((?:\d{3}(?:,\s*\d{3})*))\s+(.*)$")
    rows = []
    mat_counts = Counter()
    asterisk_rows = 0
    limestone_rsai = []  # mat 018 present
    siliceous_rsai = []  # mat 012 present
    cote_vals = []
    by_prod_mat = {}
    for ln_no, line in enumerate(lines, 1):
        m = row_re.search(line)
        if not m:
            continue
        prod_code = m.group(1)
        mats = [x.strip() for x in m.group(2).split(",")]
        tail = re.sub(r"\s+\*", "*", m.group(3).strip())
        if "*" in tail:
            asterisk_rows += 1
        tokens = tail.split()
        for mc in mats:
            mat_counts[mc] += 1
        rows.append((ln_no, prod_code, mats, tokens))
        if label == "CRSQC" and len(tokens) >= 5:
            rsla, rssm, rsmd, ca_rsai_tok, cote_tok = tokens[0], tokens[1], tokens[2], tokens[3], tokens[4]
            for mc in mats:
                by_prod_mat[(prod_code, mc)] = (rsla, rssm, rsmd, ca_rsai_tok, cote_tok)
            ca_clean = ca_rsai_tok.rstrip("*")
            cote_clean = cote_tok.rstrip("*")
            if ca_clean.isdigit():
                val = int(ca_clean)
                if "018" in mats:
                    limestone_rsai.append((prod_code, val))
                if "012" in mats:
                    siliceous_rsai.append((prod_code, val))
            try:
                cote_vals.append(float(cote_clean))
            except ValueError:
                pass
        elif label == "BRSQC" and len(tokens) >= 7:
            # HMA_SAC, ST_SAC, RSLA, RSSHM, RSSST, RSMD, RSAI
            for mc in mats:
                by_prod_mat[(prod_code, mc)] = tuple(tokens[:7])

    unique_prods = len(set(r[1] for r in rows))
    multi_mat_rows = sum(1 for r in rows if len(r[2]) > 1)
    out_of_state = sum(1 for r in rows if r[1].startswith("00"))
    print(f"Matched producer+material rows: {len(rows)} (unique producer codes={unique_prods}, multi-material rows={multi_mat_rows}, out-of-state 00xxxxx={out_of_state}, rows with '*'={asterisk_rows})")
    print(f"Top 10 material codes: {mat_counts.most_common(10)}")
    if label == "CRSQC":
        if limestone_rsai:
            vals = [v for _, v in limestone_rsai]
            above10 = [(p, v) for p, v in limestone_rsai if v > 10]
            print(f"Limestone (018) numeric CA-RSAI count={len(vals)}, min={min(vals)}, max={max(vals)}, >10 count={len(above10)} sample={above10[:8]}")
        if siliceous_rsai:
            vals = [v for _, v in siliceous_rsai]
            below80 = [(p, v) for p, v in siliceous_rsai if v < 80]
            print(f"Siliceous gravel (012) numeric CA-RSAI count={len(vals)}, min={min(vals)}, max={max(vals)}, <80 count={len(below80)} sample={below80[:8]}")
        if cote_vals:
            print(f"CoTE numeric values count={len(cote_vals)}, min={min(cote_vals)}, max={max(cote_vals)}")
    return by_prod_mat


if __name__ == "__main__":
    probe_substrate()
    c_map = probe_txdot("crsqc.txt", "CRSQC") or {}
    b_map = probe_txdot("brsqc.txt", "BRSQC") or {}
    shared = sorted(set(c_map.keys()) & set(b_map.keys()))
    rsla_diff = 0
    rsmd_diff = 0
    rsai_diff = 0
    for k in shared:
        c_rsla, _, c_rsmd, c_rsai, _ = c_map[k]
        _, _, b_rsla, _, _, b_rsmd, b_rsai = b_map[k]
        if c_rsla.rstrip("*") != b_rsla.rstrip("*") and c_rsla != "-" and b_rsla != "-":
            rsla_diff += 1
        if c_rsmd.rstrip("*") != b_rsmd.rstrip("*") and c_rsmd != "-" and b_rsmd != "-":
            rsmd_diff += 1
        if c_rsai.rstrip("*") != b_rsai.rstrip("*") and c_rsai != "-" and b_rsai != "-":
            rsai_diff += 1
    print(f"\n=== 5. CRSQC vs BRSQC OVERLAP ON (producer_code, material_code) ===")
    print(f"Shared (producer, material) keys: {len(shared)}; diffs: RSLA={rsla_diff}, RSMD={rsmd_diff}, RSAI={rsai_diff}")
