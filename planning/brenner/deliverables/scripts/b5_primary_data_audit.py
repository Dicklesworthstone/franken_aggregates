#!/usr/bin/env python3
"""Independent primary-source audit of downloaded public datasets for Pass B5.

Reads untrusted downloaded files read-only from:
  /Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_2/
Pure Python stdlib only (zipfile + xml.etree.ElementTree for .xlsx).
Run with: python3 -I deliverables/scripts/b5_primary_data_audit.py
"""

from __future__ import annotations

import math
import os
import re
import statistics
import xml.etree.ElementTree as ET
import zipfile
from collections import defaultdict

BASE = "/Volumes/SANDISK_SSD/tmp/franken_aggregates_brenner/agy_2"
NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}


def read_xlsx_sheets(path: str) -> dict[str, list[list[str]]]:
    """Minimal pure-stdlib XLSX reader returning {sheet_name: rows_of_strings}."""
    sheets: dict[str, list[list[str]]] = {}
    with zipfile.ZipFile(path, "r") as zf:
        shared: list[str] = []
        if "xl/sharedStrings.xml" in zf.namelist():
            root = ET.fromstring(zf.read("xl/sharedStrings.xml"))
            for si in root.findall("m:si", NS):
                parts = [t.text or "" for t in si.iter("{http://schemas.openxmlformats.org/spreadsheetml/2006/main}t")]
                shared.append("".join(parts))

        wb = ET.fromstring(zf.read("xl/workbook.xml"))
        rels = ET.fromstring(zf.read("xl/_rels/workbook.xml.rels"))
        rid_to_target = {r.attrib["Id"]: r.attrib["Target"] for r in rels}

        for sh in wb.findall(".//m:sheet", NS):
            name = sh.attrib["name"]
            rid = sh.attrib["{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"]
            target = rid_to_target[rid].lstrip("/")
            if not target.startswith("xl/"):
                target = "xl/" + target
            root = ET.fromstring(zf.read(target))
            rows: list[list[str]] = []
            for row in root.findall(".//m:sheetData/m:row", NS):
                cells: dict[int, str] = {}
                max_col = -1
                for c in row.findall("m:c", NS):
                    ref = c.attrib.get("r", "")
                    col_letters = "".join(ch for ch in ref if ch.isalpha())
                    col_idx = 0
                    for ch in col_letters:
                        col_idx = col_idx * 26 + (ord(ch.upper()) - ord("A") + 1)
                    col_idx -= 1
                    ctype = c.attrib.get("t", "")
                    val = ""
                    if ctype == "s":
                        v = c.find("m:v", NS)
                        if v is not None and v.text is not None:
                            val = shared[int(v.text)]
                    elif ctype == "inlineStr":
                        val = "".join(t.text or "" for t in c.iter("{http://schemas.openxmlformats.org/spreadsheetml/2006/main}t"))
                    else:
                        v = c.find("m:v", NS)
                        if v is not None and v.text is not None:
                            val = v.text
                    if col_idx >= 0:
                        cells[col_idx] = val
                        if col_idx > max_col:
                            max_col = col_idx
                if max_col >= 0:
                    rows.append([cells.get(i, "") for i in range(max_col + 1)])
            sheets[name] = rows
    return sheets


def parse_float(s: str) -> float | None:
    s = s.strip().replace(",", "")
    if not s or s in {"W", "XX", "--", "NA", "N/A", "-"}:
        return None
    try:
        return float(s)
    except ValueError:
        return None


def audit_usgs_mis() -> None:
    path = os.path.join(BASE, "usgs_mis_2026q2.xlsx")
    print("=== 1. INDEPENDENT AUDIT: USGS MIS Q2-2026 (usgs_mis_2026q2.xlsx) ===")
    sheets = read_xlsx_sheets(path)
    print(f"Sheets ({len(sheets)}): {list(sheets.keys())}")
    for sname, rows in sheets.items():
        # Print title lines
        title = " | ".join(r[0].strip() for r in rows[:4] if r and r[0].strip())
        print(f"\n  Sheet '{sname}' ({len(rows)} rows): {title[:140]}")
        # Inspect header & state rows for Tables 2, 4, 6 (state quarterly tables)
        if any(tok in sname.lower() for tok in ["2", "4", "6", "t2", "t4", "t6", "table"]):
            for i, r in enumerate(rows[:10]):
                nonempty = [(idx, x.strip()) for idx, x in enumerate(r) if x.strip()]
                if nonempty:
                    print(f"    row {i}: {nonempty[:10]}")
            # Count rows that look like US states
            us_states = {
                "Alabama", "Alaska", "Arizona", "Arkansas", "California", "Colorado", "Connecticut",
                "Delaware", "Florida", "Georgia", "Hawaii", "Idaho", "Illinois", "Indiana", "Iowa",
                "Kansas", "Kentucky", "Louisiana", "Maine", "Maryland", "Massachusetts", "Michigan",
                "Minnesota", "Mississippi", "Missouri", "Montana", "Nebraska", "Nevada", "New Hampshire",
                "New Jersey", "New Mexico", "New York", "North Carolina", "North Dakota", "Ohio",
                "Oklahoma", "Oregon", "Pennsylvania", "Rhode Island", "South Carolina", "South Dakota",
                "Tennessee", "Texas", "Utah", "Vermont", "Virginia", "Washington", "West Virginia",
                "Wisconsin", "Wyoming"
            }
            matched = []
            for r in rows:
                if not r:
                    continue
                st = re.sub(r"[0-9,]+$", "", r[0].strip()).strip()
                if st in us_states:
                    matched.append((st, r))
            if matched:
                # Check which columns have Q2-2026 numeric vs W vs blank
                # Print 3 sample state rows to verify column alignment
                print(f"    Matched {len(matched)} state rows. Sample rows:")
                for st, r in matched[:3]:
                    print(f"      {st}: {[x.strip() for x in r[:12]]}")
                # Check last 3 numeric-looking columns (typically Q1 2026, Q2 2026, etc.)
                ncols = max(len(r) for _, r in matched)
                for col in range(1, min(ncols, 22)):
                    n_num = sum(1 for _, r in matched if col < len(r) and parse_float(r[col]) is not None)
                    n_w = sum(1 for _, r in matched if col < len(r) and r[col].strip().upper() == "W")
                    n_f5 = sum(1 for _, r in matched if col < len(r) and r[col].strip() == "(5)")
                    if n_num > 0 or n_w > 0 or n_f5 > 0:
                        hdr = " / ".join(rows[h][col].strip() for h in range(2, 5) if h < len(rows) and col < len(rows[h]) and rows[h][col].strip())
                        print(f"    col {col:2d} ({hdr[:42]:42s}): numeric={n_num:2d}, W={n_w:2d}, (5)={n_f5:2d}")


def audit_pa_dep() -> None:
    path = os.path.join(BASE, "pa_2025_mines.xlsx")
    print("\n=== 2. INDEPENDENT AUDIT: PA DEP 2025 (pa_2025_mines.xlsx) ===")
    sheets = read_xlsx_sheets(path)
    print(f"Sheets: {list(sheets.keys())}")
    sname = list(sheets.keys())[0]
    rows = sheets[sname]
    print(f"Total raw rows: {len(rows)}")
    for i in range(min(6, len(rows))):
        print(f"  row {i}: {[x.strip() for x in rows[i][:12]]}")

    # PA DEP layout: row 3 + row 4 form a 2-row header; repeated per county block.
    # Cols: 0=Company, 1=Permit, 2=Site Name, 3=Permit Acres, 4=Total Tons Production,
    # 5=Mineral, 6=Explosives Used, 7=Number of Employees, 8=Hours Worked, 9=Fatal, 10=Non-Fatal
    c_co, c_perm, c_site, c_tons, c_min, c_exp, c_emp, c_hrs = 0, 1, 2, 4, 5, 6, 7, 8
    data_rows = []
    skipped_totals = []
    county_headers = 0
    current_county = "UNKNOWN"
    for r in rows[5:]:
        if len(r) <= c_hrs:
            continue
        co = r[c_co].strip()
        perm = r[c_perm].strip()
        site = r[c_site].strip()
        if not co and not perm:
            continue
        if "county" in co.lower() and not perm and "total" not in co.lower():
            current_county = co
            county_headers += 1
            continue
        if "total" in co.lower() or "total" in site.lower() or not perm or co.lower() == "company":
            t_val = parse_float(r[c_tons])
            if t_val is not None:
                skipped_totals.append((co or site, t_val))
            continue
        tons = parse_float(r[c_tons])
        hrs = parse_float(r[c_hrs])
        if tons is None and hrs is None:
            continue
        mineral = r[c_min].strip()
        expl = parse_float(r[c_exp]) if c_exp < len(r) else None
        data_rows.append((current_county, co, perm, site, tons or 0.0, mineral, expl or 0.0, hrs or 0.0))
    print(f"County sub-blocks: {county_headers}; skipped subtotal/total rows with numeric tons: {len(skipped_totals)} (sample: {skipped_totals[:4]} ... {skipped_totals[-2:]})")

    raw_tons = sum(x[4] for x in data_rows)
    raw_hrs = sum(x[7] for x in data_rows)
    print(f"Parsed permit rows: {len(data_rows)}; raw sum tons={raw_tons:,.0f}; raw sum hours={raw_hrs:,.0f}")

    # Check exact duplicate (company, tons, hours) across permits (R6b E75 trap!)
    by_key = defaultdict(list)
    for rec in data_rows:
        cty, co, perm, site, tons, mineral, expl, hrs = rec
        if tons > 0:
            by_key[(co.upper(), round(tons), round(hrs))].append(rec)
    dups = {k: v for k, v in by_key.items() if len(v) > 1}
    dup_extra_rows = sum(len(v) - 1 for v in dups.values())
    dup_extra_tons = sum((len(v) - 1) * v[0][4] for v in dups.values())
    print(f"Duplicate (company, tons>0, hours) groups: {len(dups)} groups, {dup_extra_rows} extra rows, {dup_extra_tons:,.0f} potentially double-counted tons!")
    for k, v in list(dups.items())[:5]:
        print(f"  DUP sample: {k} -> permits={[x[2] for x in v]}, sites={[x[3] for x in v]}, minerals={[x[5] for x in v]}")

    # Deduplicated site stats (keeping first per (company, round(tons), round(hrs)) for tons>0)
    seen = set()
    dedup = []
    for rec in data_rows:
        cty, co, perm, site, tons, mineral, expl, hrs = rec
        k = (co.upper(), round(tons), round(hrs))
        if tons > 0 and k in seen:
            continue
        if tons > 0:
            seen.add(k)
        dedup.append(rec)

    dedup_tons = sum(x[4] for x in dedup)
    dedup_hrs = sum(x[7] for x in dedup)
    print(f"Deduplicated rows: {len(dedup)}; dedup tons={dedup_tons:,.0f} (vs PA summary 103,945,203); dedup hrs={dedup_hrs:,.0f} (vs PA summary 6,959,426); agg ratio={dedup_tons/dedup_hrs:.2f} st/h")

    # Compute tons/hour distribution for sites with tons>=10,000 and hours>=1,000 by mineral class
    by_class = defaultdict(list)
    expl_ratios = []
    county_actual = defaultdict(float)
    county_hours_by_cls = defaultdict(lambda: defaultdict(float))
    for cty, co, perm, site, tons, mineral, expl, hrs in dedup:
        ml = mineral.lower()
        if "sand" in ml or "gravel" in ml:
            cls = "Sand & Gravel"
        elif "limestone" in ml or "dolomite" in ml or "calcareous" in ml:
            cls = "Limestone/Dolomite"
        elif any(w in ml for w in ["diabase", "trap", "granite", "gneiss", "hornfels", "basalt"]):
            cls = "Hard Rock (Diabase/Granite/Hornfels)"
        elif "sandstone" in ml or "siltstone" in ml or "quartzite" in ml or "bluestone" in ml:
            cls = "Sandstone/Quartzite"
        else:
            cls = "Other"
        if tons >= 10_000 and hrs >= 1_000:
            tph = tons / hrs
            by_class[cls].append((tph, tons, hrs, cty))
            if expl > 0 and cls in {"Limestone/Dolomite", "Hard Rock (Diabase/Granite/Hornfels)", "Sandstone/Quartzite"}:
                expl_ratios.append(expl / tons)
        if hrs > 0 and tons > 0:
            county_actual[cty] += tons
            county_hours_by_cls[cty][cls] += hrs

    print("\nPA DEP 2025 CLEAN Deduplicated Productivity (sites >=10k tons and >=1,000 hours):")
    cls_agg_tph = {}
    for cls, items in sorted(by_class.items(), key=lambda kv: -len(kv[1])):
        vals = sorted(x[0] for x in items)
        n = len(vals)
        tot_t = sum(x[1] for x in items)
        tot_h = sum(x[2] for x in items)
        agg = tot_t / tot_h
        cls_agg_tph[cls] = agg
        p10 = vals[int(0.10 * (n - 1))]
        p25 = vals[int(0.25 * (n - 1))]
        p50 = statistics.median(vals)
        p75 = vals[int(0.75 * (n - 1))]
        p90 = vals[int(0.90 * (n - 1))]
        # Site-level MAPE if predicting tons = hours * p50 (or agg)
        site_ape_p50 = [abs(x[2] * p50 - x[1]) / x[1] for x in items]
        site_ape_agg = [abs(x[2] * agg - x[1]) / x[1] for x in items]
        log_sd = statistics.stdev(math.log(v) for v in vals) if n > 1 else 0.0
        print(f"  {cls:38s}: n={n:3d} | agg={agg:5.2f} | p10={p10:5.1f} p25={p25:5.1f} p50={p50:5.1f} p75={p75:5.1f} p90={p90:5.1f} st/h | p90/p10={p90/p10:4.1f}x | log_sd={log_sd:.2f} | site MedAPE={statistics.median(site_ape_p50)*100:.1f}% MAPE={statistics.mean(site_ape_agg)*100:.1f}%")

    # County-level MAPE test (counties with >= 500k tons)
    county_apes = []
    for cty, act in county_actual.items():
        if act >= 500_000:
            pred = sum(h * cls_agg_tph.get(cls, 14.9) for cls, h in county_hours_by_cls[cty].items())
            county_apes.append((abs(pred - act) / act, cty, act, pred))
    county_apes.sort()
    if county_apes:
        apes = [x[0] for x in county_apes]
        print(f"\nPA 2025 In-Sample County Prediction (counties >=500k st, n={len(apes)}):")
        print(f"  Median APE = {statistics.median(apes)*100:.1f}%, Mean APE = {statistics.mean(apes)*100:.1f}%, p90 APE = {apes[int(0.90*(len(apes)-1))]*100:.1f}%")
        print(f"  Worst 3 counties: {[(c, round(a/1e6,2), round(p/1e6,2), f'{e*100:.0f}%') for e,c,a,p in county_apes[-3:]]}")

    if expl_ratios:
        expl_ratios.sort()
        n = len(expl_ratios)
        print(f"  Hard-rock/limestone explosives/ton (n={n}): p25={expl_ratios[int(0.25*(n-1))]:.3f}, p50={statistics.median(expl_ratios):.3f}, p75={expl_ratios[int(0.75*(n-1))]:.3f} (lb/st)")


def audit_txdot_crsqc() -> None:
    path = os.path.join(BASE, "txdot_crsqc.txt")
    if not os.path.exists(path):
        return
    print("\n=== 3. INDEPENDENT AUDIT: TxDOT CRSQC (June 30, 2026) ===")
    txt = open(path, encoding="utf-8", errors="replace").read()
    # Count limestone (018) vs gravel (012) vs dolomite (019) vs granite (051) vs m-sand (061)
    # Match rows with 7-digit producer code followed by 3-digit material code
    rows = re.findall(r"\b(\d{7})\s+(\d{3})\b", txt)
    by_mat = defaultdict(int)
    for prod, mat in rows:
        by_mat[mat] += 1
    print(f"Matched (7-digit producer, 3-digit material) pairs: {len(rows)}")
    for mat, cnt in sorted(by_mat.items(), key=lambda kv: -kv[1])[:12]:
        print(f"  material code {mat}: {cnt} entries")


if __name__ == "__main__":
    audit_usgs_mis()
    audit_pa_dep()
    audit_txdot_crsqc()
