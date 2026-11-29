"""Bounded B6 checks. Input files are official snapshots; ZIP members are never extracted."""

import argparse
import csv
import hashlib
import io
import math
import re
import statistics
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict
from pathlib import Path
from zipfile import ZipFile


XML = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
MCS_STONE_T = 1.5e9
MCS_STONE_CONSTRUCTION_SHARE = 0.72
MCS_SG_T = 870e6
METRIC_PER_SHORT_TON = 0.90718474


def csv_zip(path, delimiter="|", suffix=None):
    with ZipFile(path) as archive:
        names = [name for name in archive.namelist() if suffix is None or name.endswith(suffix)]
        assert len(names) == 1
        with archive.open(names[0]) as raw:
            with io.TextIOWrapper(raw, encoding="cp1252", errors="replace", newline="") as stream:
                yield from csv.DictReader(stream, delimiter=delimiter)


def xlsx_rows(path, sheet):
    with ZipFile(path) as archive:
        strings = ["".join(t.text or "" for t in value.iter(f"{XML}t"))
                   for value in ET.fromstring(archive.read("xl/sharedStrings.xml"))]
        with archive.open(f"xl/worksheets/sheet{sheet}.xml") as stream:
            for _, row in ET.iterparse(stream, events=("end",)):
                if row.tag != f"{XML}row":
                    continue
                cells = {}
                for cell in row:
                    value = cell.findtext(f"{XML}v")
                    if value is not None:
                        column = re.match(r"[A-Z]+", cell.attrib["r"]).group()
                        cells[column] = strings[int(value)] if cell.get("t") == "s" else value
                yield row.attrib["r"], cells
                row.clear()


def key(value):
    return re.sub(r"[^a-z0-9]", "", value.lower())


def mine_census(path):
    mines = {r["MINE_ID"]: r for r in csv_zip(path / "msha_mines.zip")}
    assert len(mines) == 92143
    for kind in ("Stone", "SandAndGravel"):
        live = [r for r in mines.values() if r["PRIMARY_CANVASS"] == kind
                and r["CURRENT_MINE_STATUS"] in {"Active", "Intermittent"}]
        portable = sum(r["PORTABLE_OPERATION"] == "Y" for r in live)
        print(f"MSHA {kind} live={len(live)} portable={portable} ({portable / len(live):.2%}) "
              f"type={dict(Counter(r['CURRENT_MINE_TYPE'] for r in live))} "
              f"lat_missing={sum(not r['LATITUDE'] for r in live)} "
              f"lon_missing={sum(not r['LONGITUDE'] for r in live)} "
              f"either_missing={sum(not r['LATITUDE'] or not r['LONGITUDE'] for r in live)}")
        if kind == "Stone":
            prefixes = Counter(r["PRIMARY_SIC_CD"][:4] for r in live)
            print(f"MSHA Stone 1411={prefixes['1411']} 1422/1423/1429="
                  f"{sum(prefixes[p] for p in ('1422', '1423', '1429'))}")
    summit = [r for r in mines.values() if r["CURRENT_CONTROLLER_NAME"].upper() == "SUMMIT MATERIALS LLC"
              and r["PRIMARY_CANVASS"] in {"Stone", "SandAndGravel"}
              and r["CURRENT_MINE_STATUS"] in {"Active", "Intermittent"}]
    print(f"MSHA current controller string Summit: {len(summit)} active/intermittent canvass IDs")
    return mines


def annual_hours(path, mines):
    totals = defaultdict(int)
    for row in csv_zip(path / "msha_annual.zip"):
        if row["CALENDAR_YR"] == "2025" and row["ANNUAL_HRS"]:
            totals[row["MINE_ID"]] += int(row["ANNUAL_HRS"])
    for kind, upper, lower in (("Stone", 50000, 10000), ("SandAndGravel", 25000, 2000)):
        hours = [h for mine_id, h in totals.items() if mines[mine_id]["PRIMARY_CANVASS"] == kind]
        print(f"MSHA {kind} 2025 IDs={len(hours)} h={sum(hours):,} "
              f"hours_only_A/B/C={sum(h > upper for h in hours)}/"
              f"{sum(lower < h <= upper for h in hours)}/{sum(h <= lower for h in hours)}")
    crush = sum(h for i, h in totals.items() if mines[i]["PRIMARY_CANVASS"] == "Stone"
                and mines[i]["PRIMARY_SIC_CD"][:4] in {"1422", "1423", "1429"})
    sand = sum(h for i, h in totals.items() if mines[i]["PRIMARY_CANVASS"] == "SandAndGravel")
    for label, tonnes, hours in (("Stone MCS×0.72", MCS_STONE_T * MCS_STONE_CONSTRUCTION_SHARE, crush),
                                 ("S&G MCS", MCS_SG_T, sand), ("S&G MIS", 923e6, sand)):
        print(f"PRIOR {label} {hours:,} operator h; {tonnes / hours:.2f} metric t/h; "
              f"{tonnes / hours / METRIC_PER_SHORT_TON:.2f} short t/h")
    return totals


def pa_screen(path, mines, hours):
    county = ""
    pa = []
    for _, cells in xlsx_rows(path / "pa_county_2025.xlsx", 1):
        heading = cells.get("A", "").strip()
        if heading.endswith(" County") and not cells.get("B"):
            county = key(heading[:-len(" County")])
        if county and all(cells.get(col) for col in "ABCEI") and cells["E"].isdigit():
            pa.append((county, cells))

    # A repeated quantity fingerprint is an ambiguity flag, including variant site names.
    def support_fingerprint(county, cells):
        return (county, key(cells["A"]), *(cells.get(col) for col in "EFGHI"))

    positive = [(c, r) for c, r in pa if int(r["E"]) > 0]
    fingerprints = Counter(support_fingerprint(c, r) for c, r in positive)
    repeated = [(c, r) for c, r in positive if fingerprints[support_fingerprint(c, r)] > 1]
    print(f"PA rows={len(pa)} positive={len(positive)} raw_sum_source_tons={sum(int(r['E']) for _,r in pa):,} "
          f"repeat_groups={sum(n > 1 for n in fingerprints.values())} repeat_rows={len(repeated)} "
          f"repeat_excess_if_shared_source_tons={sum((n-1)*int(f[2]) for f,n in fingerprints.items()):,}")
    print("PA site aliases", [(r["C"].strip(), r["B"], r["E"], r["I"]) for c, r in repeated
                              if key(r["C"]).startswith("gettysburgquarry")])
    # Unique exact county and name only. No tonnage or work hours enter linkage.
    federal = defaultdict(list)
    for i, mine in mines.items():
        if (mine["STATE"] == "PA" and i in hours and hours[i] > 0
                and mine["PRIMARY_CANVASS"] == "Stone"
                and mine["PRIMARY_SIC_CD"][:4] in {"1422", "1423", "1429"}
                and mine["PORTABLE_OPERATION"] != "Y"):
            federal[(key(mine["FIPS_CNTY_NM"]), key(mine["CURRENT_MINE_NAME"]))].append(i)
    names = Counter((c, key(r["C"])) for c, r in pa)
    rocks = {"Limestone", "Hornfels", "Diabase", "Sandstone", "Dolomite", "Granite"}
    candidates = [(c, r) for c, r in positive if r.get("F") in rocks and r["I"].isdigit() and int(r["I"]) > 0
                  and names[c, key(r["C"])] == 1 and fingerprints[support_fingerprint(c, r)] == 1]
    linked = []
    for c, r in candidates:
        ids = federal[c, key(r["C"])]
        if len(ids) == 1:
            linked.append((c, int(r["E"]), hours[ids[0]], int(r["I"])))
    counties = {c for c, *_ in linked}
    assert len(counties) > 1
    print(f"PA candidate rock rows={len(candidates)} strict linked={len(linked)} counties={len(counties)} "
          f"linked_tons_fraction={sum(t for _,t,*_ in linked) / sum(int(r['E']) for _,r in candidates):.2%}")
    shares = sorted(t / h for _, t, h, _ in linked)
    p10, p90 = statistics.quantiles(shares, n=10, method="inclusive")[::8]
    print(f"PA source tons/MSHA h p10/median/p90={p10:.2f}/{statistics.median(shares):.2f}/{p90:.2f}; "
          f"median PA hours / MSHA hours={statistics.median(ph / h for _, _, h, ph in linked):.3f}")
    actual = sum(t for _, t, _, _ in linked)
    for label in ("train_mean_tons", "train_ratio_times_hours", "fixed_MCS_ratio_short_tons_if_unit"):
        errors = 0.0
        for c, t, h, _ in linked:
            other = [(ton, hour) for county, ton, hour, _ in linked if county != c]
            ton_sum, hour_sum = (sum(group) for group in zip(*other))
            estimate = {
                "train_mean_tons": ton_sum / len(other),
                "train_ratio_times_hours": h * ton_sum / hour_sum,
                "fixed_MCS_ratio_short_tons_if_unit": h * (1.08e9 / 99.4e6 / METRIC_PER_SHORT_TON),
            }[label]
            errors += abs(estimate - t)
        print(f"PA leave-county-out {label} WAPE={errors / actual:.2%}")


def independent_support(path):
    frs = path / "epa_frs_ri.zip"
    programs = Counter(r["PGM_SYS_ACRNM"] for r in csv_zip(frs, ",", "RI_PROGRAM_FILE.CSV"))
    sic_ids = {r["REGISTRY_ID"] for r in csv_zip(frs, ",", "RI_SIC_FILE.CSV")
               if r["SIC_CODE"].startswith(("142", "144"))}
    print(f"FRS RI program acronyms={len(programs)} MSHA={programs['MSHA']} SIC142x/144x IDs={len(sic_ids)}")

    end_use = defaultdict(Counter)
    for _, cells in xlsx_rows(path / "usgs_end_use.xlsx", 2):
        if cells.get("A") != "4" or cells.get("B") != "2022":
            continue
        commodity = cells["F"]
        name = cells["G"].strip()
        quantity = cells["H"]
        if name == "Total or average":
            continue
        if quantity.isdigit():
            end_use[commodity][name] += int(quantity)
        else:
            end_use[commodity][f"code={quantity}"] += 1
    for commodity, by_use in end_use.items():
        tonnes = sum(v for name, v in by_use.items() if not name.startswith("code="))
        reported = by_use["Unspecified, reported"]
        estimated = by_use["Unspecified, estimated"]
        print(f"USGS table4 2022 {commodity}: numeric_sum={tonnes:,} metric t, "
              f"reported_unspecified={reported / tonnes:.2%} estimated_unspecified={estimated / tonnes:.2%} "
              f"combined={(reported + estimated) / tonnes:.2%} W_cells={by_use['code=W']}")


def witnesses():
    # Synthetic. Both sites have 10,000 annual operator hours; only A is eligible locally.
    # State quarter total is 60,000 short tons; each site's possible output is 20k..40k st.
    # Demand is 35,000 st. Rail option is $18,000/q with $3/st replacement savings.
    cases = [(a, 60_000 - a) for a in range(20_000, 40_001, 1_000)]
    gains = [3 * max(0, 35_000 - a) - 18_000 for a, _ in cases]
    assert (min(gains), max(gains)) == (-18_000, 27_000)
    assert 3 * max(0, 35_000 - 30_000) - 18_000 == -3_000
    print(f"TWINS same 60,000 st, two 10,000 h observations, gain ${min(gains):,}..${max(gains):,}; "
          f"{sum(g > 0 for g in gains)}/{len(gains)} grid worlds positive; rank ties at 29,000 st local output")
    print(f"TWINS prior family P(gain>0)=0.90 -> E[gain]=${0.9 * gains[0] + 0.1 * gains[-1]:,.0f}; "
          f"P(gain>0)=0.10 -> E[gain]=${0.1 * gains[0] + 0.9 * gains[-1]:,.0f}")
    # Distances only illustrate the catchment counterexample, they do not reconstruct the DOJ route.
    paths = {"near_ineligible": (8, False), "local_gate": (24, True), "outside_via_yard": (11, True)}
    assert min(paths, key=lambda p: paths[p][0]) == "near_ineligible"
    assert min((p for p in paths if paths[p][1]), key=lambda p: paths[p][0]) == "outside_via_yard"
    print("ROUTE synthetic last-mile miles 8 ineligible, 24 local qualified, 11 outside via yard qualified; test PASS")


def gates():
    for n, k, p_good, p_bad in ((30, 25, .90, .65), (30, 24, .85, .60), (30, 20, .75, .50)):
        def tail(p):
            return sum(math.comb(n, i) * p**i * (1 - p)**(n-i) for i in range(k, n+1))
        print(f"GATE {k}/{n} pass(p={p_good:.2f})={tail(p_good):.5f} "
              f"pass(p={p_bad:.2f})={tail(p_bad):.5f}")
    print(f"GATE zero errors in 60 independent audited decisions: 95% upper bound={1-.05**(1/60):.4%}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshots", type=Path)
    args = parser.parse_args()
    witnesses()
    gates()
    if args.snapshots is not None:
        for filename in ("msha_mines.zip", "msha_annual.zip", "pa_county_2025.xlsx", "epa_frs_ri.zip", "usgs_end_use.xlsx"):
            with (args.snapshots / filename).open("rb") as stream:
                print(filename, hashlib.file_digest(stream, "sha256").hexdigest())
        mines = mine_census(args.snapshots)
        hours = annual_hours(args.snapshots, mines)
        pa_screen(args.snapshots, mines, hours)
        independent_support(args.snapshots)


if __name__ == "__main__":
    main()
