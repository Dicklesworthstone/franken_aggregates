#!/usr/bin/env python3
"""Cross-exam X3 (agy_1 on B3_gym.md): primary-source locator audit and quantitative attacks.

Run with: python3 -I planning/brenner/deliverables/scripts/x3_b3_audit.py
Pure Python stdlib only. Downloads untrusted primary documents into scratch dir only.
"""

from __future__ import annotations

import json
import math
import os
import re
import subprocess
import urllib.request
import zipfile
import xml.etree.ElementTree as ET
from fractions import Fraction
from pathlib import Path
from statistics import NormalDist

NORM = NormalDist()
SCRATCH = Path("/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_1_x3")
UA = "FrankenAggregatesAudit/1.0 (research-audit@local)"


def fetch(url: str, dest: Path) -> bytes:
    if dest.exists() and dest.stat().st_size > 0:
        return dest.read_bytes()
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=30) as resp:
        data = resp.read()
    dest.write_bytes(data)
    return data


def audit_external_sources() -> None:
    SCRATCH.mkdir(parents=True, exist_ok=True)
    print("=== 1. EXTERNAL PRIMARY-SOURCE LOCATOR AUDIT ===")

    # 1A. BLS API WPU1321
    try:
        raw = fetch(
            "https://api.bls.gov/publicAPI/v2/timeseries/data/WPU1321?startyear=2026&endyear=2026",
            SCRATCH / "bls_wpu1321_2026.json",
        )
        d = json.loads(raw.decode("utf-8"))
        rows = d.get("Results", {}).get("series", [{}])[0].get("data", [])
        oct_rows = [r for r in rows if r.get("period") == "M10"]
        print(f"[BLS WPU1321] status={d.get('status')} n_2026={len(rows)} oct={oct_rows}")
        print(f"  prelim_months={[ (r['periodName'], r['value'], r['footnotes']) for r in rows[:5] ]}")
    except Exception as e:
        print(f"[BLS WPU1321] ERROR: {e}")

    # 1B. USGS Q2 2026 MIS PDF (Tables 2 and 4)
    try:
        pdf_path = SCRATCH / "mis-2026q2-conagg.pdf"
        fetch(
            "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/mis-2026q2-conagg.pdf",
            pdf_path,
        )
        txt_path = SCRATCH / "mis-2026q2-conagg.txt"
        subprocess.run(["pdftotext", "-layout", str(pdf_path), str(txt_path)], check=True)
        txt = txt_path.read_text(errors="replace")
        has_voluntary = "voluntary" in txt.lower() or "limited number" in txt.lower()
        has_metric = "metric tons" in txt.lower()
        has_proj = "minerals yearbook" in txt.lower() or "projected" in txt.lower() or "projection" in txt.lower()
        print(f"[USGS MIS Q2 PDF] size={pdf_path.stat().st_size} voluntary/limited={has_voluntary} metric_tons={has_metric} proj/myb={has_proj}")
        for tbl_name, start_tok, end_tok in [
            ("Table 2 (Stone)", "TABLE 2.", "TABLE 3."),
            ("Table 4 (S&G)", "TABLE 4.", "TABLE 5."),
        ]:
            idx1 = txt.find(start_tok)
            idx2 = txt.find(end_tok)
            if idx1 == -1 or idx2 == -1:
                print(f"  {tbl_name}: markers not found")
                continue
            block = txt[idx1:idx2]
            numeric_states = []
            non_numeric_states = []
            for line in block.splitlines():
                s = line.strip()
                if not s:
                    continue
                parts = re.split(r" {2,}", s)
                if len(parts) < 2:
                    continue
                first = parts[0].strip()
                if first in US_STATES:
                    q2_2026 = parts[-2] if len(parts) >= 11 else ""
                    chg = parts[-1] if len(parts) >= 11 else ""
                    if re.match(r"^[\d,]+$", q2_2026) and re.match(r"^[+\-\d.]+$", chg):
                        numeric_states.append(first)
                    else:
                        non_numeric_states.append((first, parts[-2:] if len(parts) >= 2 else parts))
            print(f"  {tbl_name}: total_matched={len(numeric_states)+len(non_numeric_states)}, numeric_Q2_and_chg={len(numeric_states)}, non_numeric={len(non_numeric_states)}")
            if non_numeric_states:
                print(f"    non_numeric: {non_numeric_states}")
        # Also verify against mis-2026q2-conagg.xlsx directly
        xlsx_path = SCRATCH / "mis-2026q2-conagg.xlsx"
        if xlsx_path.exists():
            with zipfile.ZipFile(xlsx_path) as z:
                ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
                ss = []
                if "xl/sharedStrings.xml" in z.namelist():
                    root = ET.fromstring(z.read("xl/sharedStrings.xml"))
                    ss = ["".join(si.itertext()) for si in root.findall("s:si", ns)]
                for sh_name, label in [("xl/worksheets/sheet2.xml", "XLSX T2 Stone"), ("xl/worksheets/sheet4.xml", "XLSX T4 S&G"), ("xl/worksheets/sheet6.xml", "XLSX T6 Total")]:
                    if sh_name not in z.namelist():
                        continue
                    sh = ET.fromstring(z.read(sh_name))
                    num_c, w_c, f5_c = 0, 0, 0
                    for row in sh.findall(".//s:row", ns):
                        cells = {}
                        for c in row.findall("s:c", ns):
                            col = re.match(r"([A-Z]+)", c.attrib.get("r", "")).group(1)
                            t = c.attrib.get("t")
                            v = c.find("s:v", ns)
                            val = v.text if v is not None else ""
                            if t == "s" and val != "":
                                val = ss[int(val)]
                            cells[col] = val.strip()
                        st = cells.get("A", "")
                        if st in US_STATES:
                            q2 = cells.get("J", "")
                            if q2 == "W":
                                w_c += 1
                            elif "(5)" in q2 or q2 == "5":
                                f5_c += 1
                            elif re.match(r"^\d+(\.\d+)?$", q2):
                                num_c += 1
                    print(f"  [{label}] numeric={num_c}, W={w_c}, (5)={f5_c}, total={num_c+w_c+f5_c}")
    except Exception as e:
        print(f"[USGS MIS Q2 PDF] ERROR: {e}")

    # 1C. Vulcan Q3 2026 Exhibit 99.1
    try:
        raw = fetch(
            "https://www.sec.gov/Archives/edgar/data/1396009/000114036126041095/ef20084525_ex99-1.htm",
            SCRATCH / "vmc_q3_2026_ex99_1.htm",
        )
        s = re.sub(r"<[^>]+>", " ", raw.decode("utf-8", errors="replace"))
        s = re.sub(r"\s+", " ", s)
        m_date = re.search(r"October\s+\d+,\s+2026", s)
        m_ship = re.search(r"62\.7", s)
        m_asp = re.search(r"22\.84", s)
        print(f"[Vulcan Q3 2026] date={m_date.group(0) if m_date else None} has_62.7={bool(m_ship)} has_22.84={bool(m_asp)}")
        if m_asp:
            print("  ASP snippet:", s[max(0, m_asp.start()-100):m_asp.end()+120])
        if m_ship:
            print("  Ship snippet:", s[max(0, m_ship.start()-100):m_ship.end()+120])
    except Exception as e:
        print(f"[Vulcan Q3 2026] ERROR: {e}")

    # 1D. PA DEP 2025 XLSX rows 10 and 12
    try:
        pa_path = SCRATCH / "pa2025.xlsx"
        fetch(
            "https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx",
            pa_path,
        )
        with zipfile.ZipFile(pa_path) as z:
            ns = {"s": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
            ss = []
            if "xl/sharedStrings.xml" in z.namelist():
                root = ET.fromstring(z.read("xl/sharedStrings.xml"))
                ss = ["".join(si.itertext()) for si in root.findall("s:si", ns)]
            sh = ET.fromstring(z.read("xl/worksheets/sheet1.xml"))
            print("[PA DEP 2025 XLSX] inspecting rows 1-14:")
            for row in sh.findall(".//s:row", ns):
                rnum = int(row.attrib["r"])
                if rnum in (1, 2, 3, 9, 10, 11, 12, 13):
                    vals = []
                    for c in row.findall("s:c", ns):
                        t = c.attrib.get("t")
                        v = c.find("s:v", ns)
                        val = v.text if v is not None else ""
                        if t == "s" and val != "":
                            val = ss[int(val)]
                        vals.append(f"{c.attrib.get('r')}={val}")
                    print(f"  row {rnum:2d}: " + " | ".join(vals))
    except Exception as e:
        print(f"[PA DEP 2025 XLSX] ERROR: {e}")

    # 1E. OK Department of Mines 2020 PDF
    try:
        ok_path = SCRATCH / "ok2020.pdf"
        fetch(
            "https://oklahoma.gov/content/dam/ok/en/mines/documents/mining-production-reports/2020_oklahoma_minerals_production_by_county_product_and_company.pdf",
            ok_path,
        )
        ok_txt = SCRATCH / "ok2020.txt"
        subprocess.run(["pdftotext", "-layout", str(ok_path), str(ok_txt)], check=True)
        txt = ok_txt.read_text(errors="replace")
        hits = [ln.strip() for ln in txt.splitlines() if "1,977,720" in ln]
        print(f"[OK 2020 PDF] size={ok_path.stat().st_size} hits_1977720={hits[:3]}")
    except Exception as e:
        print(f"[OK 2020 PDF] ERROR: {e}")

    # 1F. VA DMM July 2025 newsletter
    try:
        va_path = SCRATCH / "va_dmm_july2025.pdf"
        fetch(
            "https://energy.virginia.gov/mineral-mining/documents/NEWSLETTER/DMMNewsletter_July2025.pdf",
            va_path,
        )
        va_txt = SCRATCH / "va_dmm_july2025.txt"
        subprocess.run(["pdftotext", "-layout", str(va_path), str(va_txt)], check=True)
        txt = va_txt.read_text(errors="replace")
        hits = [ln.strip() for ln in txt.splitlines() if "short ton" in ln.lower()]
        print(f"[VA DMM 2025 Newsletter] size={va_path.stat().st_size} short_ton_hits={hits[:4]}")
    except Exception as e:
        print(f"[VA DMM 2025 Newsletter] ERROR: {e}")

    # 1G. Whiten 1972 PDF
    try:
        wh_path = SCRATCH / "whiten1972.pdf"
        fetch("https://www.saimm.org.za/Journal/v072n10p257.pdf", wh_path)
        wh_txt = SCRATCH / "whiten1972.txt"
        subprocess.run(["pdftotext", str(wh_path), str(wh_txt)], check=True)
        txt = wh_txt.read_text(errors="replace")
        first_lines = [ln.strip() for ln in txt.splitlines() if ln.strip()][:8]
        print(f"[Whiten 1972] size={wh_path.stat().st_size} head={first_lines[:4]}")
        print(f"  has_crusher={'crusher' in txt.lower()} has_screen={'screen' in txt.lower()} has_257={'257' in txt} has_264={'264' in txt}")
    except Exception as e:
        print(f"[Whiten 1972] ERROR: {e}")


US_STATES = {
    "Alabama", "Alaska", "Arizona", "Arkansas", "California", "Colorado", "Connecticut",
    "Delaware", "Florida", "Georgia", "Hawaii", "Idaho", "Illinois", "Indiana", "Iowa",
    "Kansas", "Kentucky", "Louisiana", "Maine", "Maryland", "Massachusetts", "Michigan",
    "Minnesota", "Mississippi", "Missouri", "Montana", "Nebraska", "Nevada",
    "New Hampshire", "New Jersey", "New Mexico", "New York", "North Carolina",
    "North Dakota", "Ohio", "Oklahoma", "Oregon", "Pennsylvania", "Rhode Island",
    "South Carolina", "South Dakota", "Tennessee", "Texas", "Utah", "Vermont",
    "Virginia", "Washington", "West Virginia", "Wisconsin", "Wyoming",
}


def required_n(delta: float, alpha: float, power: float = 0.80, two_sided: bool = False) -> int:
    tail = alpha / 2.0 if two_sided else alpha
    return math.ceil(((NORM.inv_cdf(1.0 - tail) + NORM.inv_cdf(power)) / delta) ** 2)


def attack_math() -> None:
    print("\n=== 2. QUANTITATIVE ATTACKS ON B3 ===")

    # Attack 1: R1 vs B3 vs B5 forecast lane arithmetic
    print("\n[A1] R1:718-733 vs B3:73-83 reconciliation:")
    for label, m_r1, mult_r1, m_b3, mult_b3, rhos in [
        ("Issuer (5x2)", 5, 8, 10, 4, (0.30, 0.50, 0.80)),
        ("USGS 100 (50x2)", 50, 8, 100, 4, (0.05, 0.10, 0.30)),
        ("USGS 85 actual", 42.5, 8, 85, 4, (0.05, 0.10, 0.30)),
    ]:
        for rho in rhos:
            r1_q = m_r1 / (1 + (m_r1 - 1) * rho)
            r1_yr = mult_r1 * r1_q
            b3_q = m_b3 / (1 + (m_b3 - 1) * rho)
            b3_yr = mult_b3 * b3_q
            print(f"  {label:16s} rho={rho:.2f}: R1_per_q={r1_q:.2f} R1_yr={r1_yr:.2f} | B3_per_q={b3_q:.2f} B3_yr={b3_yr:.2f}")
    icc_max_85 = (340.0 / 155.0 - 1.0) / 84.0
    print(f"  B3:83 ICC bound for 85 cells to hit 155/yr = {icc_max_85:.6f} (B3 says ~0.0142)")

    # Attack 2: Joint IUT power & compute explosion across k=1,5,17,34 and requests i=1,5,10
    print("\n[A2] Joint 80% IUT power (union bound) & total arm/CPU explosion:")
    for i in (1, 5, 10):
        ai = 0.05 / (i * (i + 1))
        for delta in (0.30, 0.218, 0.20):
            for k in (1, 5, 17, 34):
                p_marg = 1.0 - 0.20 / k
                n_two = required_n(delta, ai, p_marg, two_sided=True)
                n_one = required_n(delta, ai, p_marg, two_sided=False)
                # Total arms = 2 * k * n_two (candidate + baseline per pair across k conditions)
                arms_two = 2 * k * n_two
                # B3:304 Fermi: 45,000 transitions/arm at 20-200 us -> 0.9-9.0 s/arm
                cpu_hi_h = arms_two * 9.0 / 3600.0
                # B2 hybrid T0/T1/T2 mix 0.0569 s/day for 540-day Campaign season (18 mo)
                b2_camp_h = arms_two * (540 * 0.0569) / 3600.0
                if (i in (1, 10) and k in (1, 17, 34) and delta in (0.30, 0.20)):
                    print(
                        f"  i={i:2d} (a={ai:.6f}) d={delta:.2f} k={k:2d}: "
                        f"n_2sided={n_two:4d} (n_1sided={n_one:4d}, ratio={n_two/n_one:.3f}) | "
                        f"total_arms={arms_two:6d} | B3_dispatch_hi={cpu_hi_h:5.1f} CPU-h | B2_18mo_camp={b2_camp_h:6.1f} CPU-h"
                    )

    # Check exact ratio of two-sided vs one-sided at i=1,10 (B3:298 vs B5:353)
    print("\n[A2b] One-sided vs two-sided check on FA-1 dispatch (delta=0.20 SD):")
    for i in (1, 10):
        ai = 0.05 / (i * (i + 1))
        print(f"  i={i:2d}: two_sided={required_n(0.20, ai, 0.80, True)} loads, one_sided={required_n(0.20, ai, 0.80, False)} loads")

    # Attack 3: H-B3-E EVSI vs Minimax Regret contradiction & prior/accuracy collapse
    print("\n[A3] H-B3-E §3.5 Quote Witness: Minimax regret & EVSI sensitivity:")
    # V(hold) = (4000, 4000); V(raise) = (4200, 2800)
    # Break-even prior p* where E[raise] = E[hold]: 4200*p + 2800*(1-p) = 4000 => 1400*p = 1200 => p* = 6/7
    p_star = Fraction(1200, 1400)
    print(f"  Minimax regret: Hold=max(200,0)=$200; Raise=max(0,1200)=$1200. (Imperfect signal never prunes W!)")
    print(f"  Bayesian break-even prior p* = {p_star} = {float(p_star):.6f}")

    def evsi(prior: float, acc: float) -> tuple[float, float, float]:
        # No-signal optimal value
        v_hold = 4000.0
        v_raise = 4200.0 * prior + 2800.0 * (1.0 - prior)
        v_none = max(v_hold, v_raise)
        # Signal +: P(+|W1)=acc, P(+|W2)=1-acc
        p_pos = prior * acc + (1.0 - prior) * (1.0 - acc)
        post_w1_pos = (prior * acc) / p_pos if p_pos > 0 else 0.0
        v_pos = max(4000.0, 4200.0 * post_w1_pos + 2800.0 * (1.0 - post_w1_pos))
        # Signal -: P(-|W1)=1-acc, P(-|W2)=acc
        p_neg = prior * (1.0 - acc) + (1.0 - prior) * acc
        post_w1_neg = (prior * (1.0 - acc)) / p_neg if p_neg > 0 else 0.0
        v_neg = max(4000.0, 4200.0 * post_w1_neg + 2800.0 * (1.0 - post_w1_neg))
        v_sig = p_pos * v_pos + p_neg * v_neg
        return v_sig - v_none, post_w1_pos, post_w1_neg

    print("  Varying diagnostic accuracy at B3's p=0.50:")
    for acc in (0.75, 0.85, 6/7, 0.86, 0.90, 0.95):
        val, pp, pn = evsi(0.50, acc)
        print(f"    acc={acc:.4f}: P(W1|+ )={pp:.4f}, gross_EVSI=${val:6.2f}, net_at_$50=${val-50:6.2f}")

    print("  Varying prior p=P(W1) at B3's acc=0.95:")
    # Exact threshold where P(W1|+) = 6/7: p*0.95 / (p*0.95 + (1-p)*0.05) = 6/7 => 6.65p = 5.7p + 0.30 - 0.30p => 1.25p = 0.30 => p = 0.24
    # Exact upper threshold where P(W1|-) = 6/7: p*0.05 / (p*0.05 + (1-p)*0.95) = 6/7 => 0.35p = 0.30p + 5.70 - 5.70p => 5.75p = 5.70 => p = 5.70/5.75 = 114/115 = 0.9913
    for prior in (0.20, 0.24, 0.30, 0.40, 0.50, 0.8571, 0.95, 114/115):
        val, pp, pn = evsi(prior, 0.95)
        print(f"    prior={prior:.4f}: P(W1|+ )={pp:.4f}, P(W1|- )={pn:.4f}, gross_EVSI=${val:6.2f}, net_at_$50=${val-50:6.2f}")

    # Attack 4: Dispatch hourly-rate / idle-wait cost discrepancy (B3 $120/h vs E679 $71.57/h vs B4 $50/h)
    print("\n[A4] Dispatch hourly-rate sensitivity (2 min/load, 25 st/load, fixed cash SD=$0.80/st, req=1):")
    deff_05 = 1 + 249 * 0.05
    deff_20 = 1 + 249 * 0.20
    for label, rate in [("B3/R1 all-in ($120/h)", 120.0), ("ATRI E679 ex-fuel ($71.57/h)", 71.57), ("B4 time-only ($50/h)", 50.0)]:
        eff = rate * (2.0 / 60.0) / 25.0
        n_loads = required_n(eff / 0.80, 0.025, 0.80, two_sided=True)
        d05 = n_loads * deff_05 / 250.0
        d20 = n_loads * deff_20 / 250.0
        print(f"  {label:30s}: delta=${eff:.4f}/st -> n_eff={n_loads:4d} loads -> days(ICC=.05/.20)={d05:5.1f} / {d20:5.1f} d")

    # Attack 5: B3:347 FA-5 validity gate N=8 vs B5 N=12 Fisher-z power
    print("\n[A5] B3:347 FA-5 transfer validity gate (N=8 vs N=12, rho>=0.50, 90% CI lower>0):")
    z95 = NORM.inv_cdf(0.95)
    for n_ag in (8, 10, 12, 16):
        se = 1.0 / math.sqrt(n_ag - 3)
        r_min = math.tanh(z95 * se)
        r_req = max(0.50, r_min)
        z_req = math.atanh(r_req)
        probs = {rho: 1.0 - NORM.cdf((z_req - math.atanh(rho)) / se) for rho in (0.0, 0.3, 0.5, 0.7, 0.8)}
        p_str = " ".join(f"rho={k}:{v:.3f}" for k, v in probs.items())
        print(f"  N={n_ag:2d} r_min_90CI={r_min:.3f} r_req={r_req:.3f} | {p_str}")

    # Attack 6: B3:358 PX gate 20 vs 59 trials & family-wise leak risk across 12-20 planted exploits
    print("\n[A6] PX gate family-wise escape probability across M=12..20 exploits:")
    for n_tr in (20, 59):
        ub1 = 1.0 - 0.05 ** (1.0 / n_tr)
        # If 12 exploits each have true leak rate 5%, P(all pass) = (0.95^n)^12, P(at least one leaks? Wait: P(false pass of a leaky suite with 1 leaky exploit at p=0.05) = 0.95^n)
        p_miss_5pct = (1.0 - 0.05) ** n_tr
        p_miss_10pct = (1.0 - 0.10) ** n_tr
        print(f"  n={n_tr:2d}: 95% UB={ub1*100:.2f}%, P(leaky 5% exploit passes 0/{n_tr})={p_miss_5pct*100:.2f}%, P(leaky 10% passes)={p_miss_10pct*100:.2f}%")

    # Attack 7: B3:357 DISC gate MDE check
    mde_200_2s = (NORM.inv_cdf(1 - 0.025 / 2) + NORM.inv_cdf(0.80)) / math.sqrt(200)
    mde_200_1s_025 = (NORM.inv_cdf(1 - 0.025) + NORM.inv_cdf(0.80)) / math.sqrt(200)
    mde_200_1s_05 = (NORM.inv_cdf(1 - 0.05) + NORM.inv_cdf(0.80)) / math.sqrt(200)
    print(f"\n[A7] B3:357 DISC n=200 MDE: 2-sided a=0.025 -> {mde_200_2s:.5f}; 1-sided a=0.025 -> {mde_200_1s_025:.5f}; 1-sided a=0.05 (B5) -> {mde_200_1s_05:.5f}")


if __name__ == "__main__":
    audit_external_sources()
    attack_math()
