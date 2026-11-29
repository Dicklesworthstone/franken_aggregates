"""Read-only X2 checks. Run from planning/brenner with python3 -I."""
import hashlib
import io
import math
import random
import re
import runpy
import statistics
import urllib.request
import zipfile
from collections import Counter, defaultdict

WORKBOOK = runpy.run_path("deliverables/scripts/b5_primary_data_audit.py")
READ = WORKBOOK["read_xlsx_sheets"]
PA = (
    "https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/"
    "Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx"
)
ODOT = "https://www.oregon.gov/odot/Business/Estimating/2025%20BID%20DATA%20PROGRAM.zip"


def fetch(url):
    with urllib.request.urlopen(url, timeout=20) as response:
        body = response.read()
    print(f"{url} sha256={hashlib.sha256(body).hexdigest()}")
    return io.BytesIO(body)


def pa_checks():
    rows = next(iter(READ(fetch(PA)).values()))
    records = []
    totals = []
    county = ""
    for row in rows:
        if len(row) < 9:
            continue
        company, permit, site, _, production, mineral, explosives, _, hours = row[:9]
        if not permit and company.endswith(" County") and "Total" not in company:
            county = company
        tons = WORKBOOK["parse_float"](production)
        if tons is None:
            continue
        if "total" in company.lower() or "total" in site.lower():
            totals.append(tons)
            continue
        if not permit:
            continue
        work_hours = WORKBOOK["parse_float"](hours)
        records.append((county, company, permit, site, tons, mineral, explosives, work_hours))
    print(f"PA numeric permit rows={len(records)} raw_tons={sum(r[4] for r in records):.0f}; "
          f"totals={len(totals)} sum_including_totals={sum(totals)+sum(r[4] for r in records):.0f}")

    by_b5_key = defaultdict(list)
    for rec in records:
        _, company, _, _, tons, _, _, hours = rec
        if tons > 0:
            by_b5_key[(company.upper(), round(tons), round(hours or 0))].append(rec)
    collisions = [group for group in by_b5_key.values() if len(group) > 1]
    for group in collisions:
        if len({r[5] for r in group}) > 1:
            print("PA same B5 key, different minerals:", [r[:6] for r in group])

    for county, operator, permit, site, tons, mineral, _, hours in records:
        if mineral.lower() in {"sandstone", "quartzite", "siltstone", "bluestone"} and tons >= 10_000 and (hours or 0) >= 1_000:
            if "sand" in mineral.lower():
                print(f"PA first-parsed branch classifies {mineral!r} as S&G: permit={permit}")
                break

    for label, population in (("all permits", records),
                              ("B5 rounded-key first row", [r for r in records if r[4] <= 0]
                               + [group[0] for group in by_b5_key.values()])):
        active = [r for r in population if r[4] >= 10_000 and (r[7] or 0) >= 1_000
                  and "sand" not in r[5].lower() and "gravel" not in r[5].lower()
                  and any(token in r[5].lower() for token in ("limestone", "dolomite", "calcareous"))]
        ratios = sorted(r[4] / r[7] for r in active)
        q10, q90 = (ratios[int(q*(len(ratios)-1))] for q in (0.10, 0.90))
        median = statistics.median(ratios)
        medape = statistics.median(abs(1 - median / value) for value in ratios)
        analog_band = [r[4] / r[7] for r in active if 1_000_000 <= r[4] <= 2_000_000]
        print(f"PA {label}: n={len(active)}, p90/p10={q90/q10:.3f}, MedAPE={medape:.3%}, "
              f"1-2M-stratum n={len(analog_band)} p50={statistics.median(analog_band):.3f}")
    print("PA all active limestone median as plant rate: "
          f"{15.3*250*24:,.0f} tons at 24h/day, "
          f"{1_500_000/15.3:,.0f} reported-person-hours for 1.5M; "
          f"{1_500_000/(250*8):.0f} saleable tons/plant-hour on an illustrative shift")


def odot_checks():
    with zipfile.ZipFile(fetch(ODOT)) as archive:
        sheet = READ(io.BytesIO(archive.read("2025 - BID DATA PROGRAM.xlsx")))["BID DATA"]
    header = next(row for row in sheet if "VENDOR RANKING" in row)
    print(f"ODOT headers: {header}")
    rows = [r for r in sheet if len(r) >= 14 and r[2] == "2025"
            and re.match(r"^064[01]-", r[7]) and r[9] == "TON"]
    first_rank = [r for r in rows if r[13] == "1"]
    keys = {(r[4], r[7]) for r in first_rank}
    print(f"ODOT 0640/0641 + TON: rows={len(rows)}, all project-item={len({(r[4],r[7]) for r in rows})}, "
          f"rank1 rows={len(first_rank)}, rank1 contract-item={len(keys)}, "
          f"rank1 contracts={len({r[4] for r in first_rank})}, "
          f"rank1 count by bid quarter={dict(sorted(Counter(r[3] for r in first_rank).items()))}")
    print("ODOT counts are historical bidder-rank records, before award/vintage verification.")


def power_checks():
    normal = statistics.NormalDist()
    for monthly in (25, 50):
        for icc in (0.02, 0.05, 0.10):
            monthly_eff = monthly / (1 + (monthly - 1) * icc)
            counts = tuple(round(monthly_eff * months, 2) for months in (15, 18, 23, 24))
            print(f"DOT m/month={monthly} icc={icc:.2f} n_eff at 15/18/23/24 months={counts}")
    print("DOT 341 in 24 months at ICC .05 needs ≥", math.ceil(341 * .95 / (24 - 341 * .05)), "items/month")
    for years in (1, 2):
        max_icc = (4 * 85 * years / 341 - 1) / 84
        print(f"USGS 85 cells at {years} yr: 341 requires ICC <= {max_icc:.5f}")
    for alpha, n in ((0.05, 200), (0.025, 200), (0.000454545, 200)):
        print(f"single paired contrast alpha={alpha:.8f} at n={n}: "
              f"power={normal.cdf(.20*math.sqrt(n)-normal.inv_cdf(1-alpha)):.4f}")
    for p in (.98, .05):
        single = sum(math.comb(200, k)*p**k*(1-p)**(200-k) for k in range(190, 201))
        print(f"active-alarms arm only at p={p}: {single:.8g}")


def rank_test(replicates=50_000, n=12):
    rng = random.Random(290284)
    for true_pearson in (0.0, .70):
        passed = 0
        for _ in range(replicates):
            x = [rng.gauss(0, 1) for _ in range(n)]
            y = [true_pearson*v + math.sqrt(1-true_pearson**2)*rng.gauss(0, 1) for v in x]
            x_order = sorted(range(n), key=x.__getitem__)
            y_rank = {index: rank for rank, index in enumerate(sorted(range(n), key=y.__getitem__))}
            rank_ss = sum((rank-y_rank[index])**2 for rank, index in enumerate(x_order))
            rho_s = 1 - 6*rank_ss/(n*(n*n-1))
            passed += rho_s >= .5
        print(f"N={n} Spearman r>=.50 Gaussian true Pearson={true_pearson:.2f}, "
              f"pass={passed}/{replicates}={passed/replicates:.5f}")


if __name__ == "__main__":
    power_checks()
    rank_test()
    pa_checks()
    odot_checks()
