#!/usr/bin/env python3
"""Pass B5 (Wedge, data and pre-mortem) quantitative verification & gate arithmetic.

Run with: python3 -I deliverables/scripts/b5_wedge_gates_and_ka.py
Pure Python stdlib only. Deterministic.
"""

from __future__ import annotations

import math
from fractions import Fraction
from statistics import NormalDist

NORM = NormalDist(0.0, 1.0)


def binom_pmf(n: int, k: int, p: float) -> float:
    if k < 0 or k > n:
        return 0.0
    if p == 0.0:
        return 1.0 if k == 0 else 0.0
    if p == 1.0:
        return 1.0 if k == n else 0.0
    return math.comb(n, k) * (p ** k) * ((1.0 - p) ** (n - k))


def binom_cdf(n: int, k: int, p: float) -> float:
    return sum(binom_pmf(n, i, p) for i in range(0, min(n, k) + 1))


def binom_sf(n: int, k_min: int, p: float) -> float:
    return sum(binom_pmf(n, i, p) for i in range(max(0, k_min), n + 1))


def binom_band(n: int, lo: int, hi: int, p: float) -> float:
    return sum(binom_pmf(n, i, p) for i in range(max(0, lo), min(n, hi) + 1))


def check_ka_battery() -> None:
    print("=== 1. DR1/DR2 KNOWN-ANSWER BATTERY (KA-AGG-01..13 + RESERVE BRIDGE) ===")

    # KA-AGG-01 (DR1:332): Qualified quarries competing for one customer
    # A: gate $18/st, 1.40 h, $120/h, 25 st; B: gate $16/st, 2.00 h
    a_del = Fraction(18) + Fraction(120) * Fraction(14, 10) / Fraction(25)
    b_del = Fraction(16) + Fraction(120) * Fraction(2) / Fraction(25)
    print(f"KA-AGG-01 (DR1:332): A=${float(a_del):.2f}/st ({a_del}), B=${float(b_del):.2f}/st ({b_del}), diff=${float(b_del - a_del):.2f}/st  [DR1: $24.72 vs $25.60 -> EXACT]")

    # KA-AGG-02 (DR1:333): Premium aggregate creates unwanted fines
    # 140k feed -> 100k premium ($12/st contrib) + 35k fines ($2/st or $8/st net cost) + 5k loss
    net_2 = 100_000 * 12 - 35_000 * 2
    net_8 = 100_000 * 12 - 35_000 * 8
    print(f"KA-AGG-02 (DR1:333): gross=$1.20M, net@$2=${net_2/1e6:.2f}M, net@$8=${net_8/1e6:.2f}M  [DR1: $1.13M / $0.92M -> EXACT]")

    # KA-AGG-03 (DR1:334): Price rise with lost volume
    base_ebitda = 1_000_000 * (20 - 9) - 6_000_000
    new_ebitda = 900_000 * (Fraction(20) * Fraction(108, 100) - 9) - 6_000_000
    stranded = new_ebitda - 800_000
    print(f"KA-AGG-03 (DR1:334): base=${base_ebitda/1e6:.2f}M, +8%/-10%=${float(new_ebitda)/1e6:.2f}M (+${float(new_ebitda-base_ebitda)/1e6:.2f}M), w/$0.8M step=${float(stranded)/1e6:.2f}M  [DR1: $5.34M / $4.54M -> EXACT]")

    # KA-AGG-04 (DR1:335): Large temporary project
    gross_4 = 400_000 * 8
    exp_cost_4 = 900_000 + 600_000 + Fraction(2, 10) * 400_000
    net_4 = gross_4 - exp_cost_4
    print(f"KA-AGG-04 (DR1:335): gross=${gross_4/1e6:.2f}M, exp_cost=${float(exp_cost_4)/1e6:.2f}M, net=${float(net_4)/1e6:.2f}M  [DR1: $1.58M / $1.62M -> EXACT]")

    # KA-AGG-05 (DR1:336): Improve wrong plant component
    gain_tph = 520 - 500
    gain_yr = gain_tph * 1800
    print(f"KA-AGG-05 (DR1:336): bottleneck gain<={gain_tph} tph -> {gain_yr:,} st/yr at 1,800 h  [DR1: <=20 tph, ~36k st/yr -> EXACT]")

    # KA-AGG-06 (DR1:337): Truck vs rail terminal
    rail = Fraction(12) + Fraction(12, 10) + Fraction(8) + Fraction(32, 10) + Fraction(6)
    print(f"KA-AGG-06 (DR1:337): rail=${float(rail):.2f}/st vs remote=$35.00 vs local=$28.00 (gap=${float(rail-28):.2f}/st)  [DR1: $30.40 -> EXACT]")

    # KA-AGG-07 (DR1:338): Deepen quarry
    burden = Fraction(25_000_000, 20_000_000) + Fraction(25, 10)
    print(f"KA-AGG-07 (DR1:338): burden=${float(burden):.2f}/st  [DR1: $3.75/st -> EXACT]")

    # KA-AGG-08 (DR1:340): Affiliate vs independent customer
    sys_int = 26 - 12
    sys_ext = 23 - 12
    print(f"KA-AGG-08 (DR1:340): internal save=${sys_int}/st vs external contrib=${sys_ext}/st -> +${sys_int-sys_ext}/st  [DR1: +$3/st -> EXACT]")

    # KA-AGG-09 (DR1:341): Regional acquisition
    norm_ebitda = 40 + 10 - 5 - 3
    eff_yield = Fraction(norm_ebitda, 400)
    adv_yield = Fraction(50, 400)
    print(f"KA-AGG-09 (DR1:341): norm=${norm_ebitda}M -> {float(eff_yield)*100:.1f}% vs adv {float(adv_yield)*100:.1f}%  [DR1: 10.5% vs 12.5% -> EXACT]")

    # KA-AGG-10 (DR1:342): Dispatch system pilot
    loads = int(5_000_000 * 0.40 / 25)
    time_save = loads * (6 / 60) * 110
    leak_rec = 100_000_000 * 0.002
    gross_10 = time_save + leak_rec
    net_10 = gross_10 - 600_000
    payback = 1_200_000 / net_10
    print(f"KA-AGG-10 (DR1:342): loads={loads:,}, gross=${gross_10/1e6:.2f}M, net=${net_10/1e6:.2f}M/yr, payback={payback:.2f} yr  [DR1: $0.48M, 2.5 yr -> EXACT]")

    # KA-AGG-11 (DR1:343): Depleting quarry DCF — TEST ALL TIMING CONVENTIONS!
    # 20M st remaining, 2M/yr for 10 yr; P0=$22 +2%/yr; C0=$12 +2.5%/yr; sust=$2M/yr; $10M t=0; $8M closure yr 10; r=10%; opt land $15M yr 10
    def quarry_dcf(grow_from_yr1: bool, include_t0_dev: bool, mid_year: bool, include_land: bool) -> float:
        npv = -10.0 if include_t0_dev else 0.0
        for t in range(1, 11):
            exp = t if grow_from_yr1 else (t - 1)
            p = 22.0 * (1.02 ** exp)
            c = 12.0 * (1.025 ** exp)
            cf = 2.0 * (p - c) - 2.0
            if t == 10:
                cf -= 8.0
                if include_land:
                    cf += 15.0
            disc_t = (t - 0.5) if mid_year else t
            npv += cf / (1.10 ** disc_t)
        return npv

    print("KA-AGG-11 (DR1:343) — DISCREPANCY DIAGNOSIS (DR1 prints ~$114M no land, ~$120M w/ land):")
    for grow1, dev, mid, label in [
        (False, True,  False, "End-yr, growth from yr2, WITH $10M t=0 dev  [R1/R2 canonical]"),
        (False, False, False, "End-yr, growth from yr2, OMIT $10M t=0 dev  [matches DR1 ~$114M/$120M!]"),
        (True,  True,  False, "End-yr, growth from yr1, WITH $10M t=0 dev"),
        (True,  False, False, "End-yr, growth from yr1, OMIT $10M t=0 dev"),
        (False, True,  True,  "Mid-yr, growth from yr2, WITH $10M t=0 dev"),
    ]:
        v0 = quarry_dcf(grow1, dev, mid, False)
        v1 = quarry_dcf(grow1, dev, mid, True)
        print(f"  {label:65s}: no_land=${v0:.2f}M, w_land=${v1:.2f}M (land PV=+${v1-v0:.2f}M)")

    # KA-AGG-12 (DR2:142): Haul cost by distance
    # $110/h, 24 st, 35 mph, 0.5 h fixed (15 min load + 15 min unload)
    for d, dr2_val in [(10, 4.90), (20, 7.50), (40, 12.70)]:
        rt_h = 0.5 + (2.0 * d) / 35.0
        cost = rt_h * 110.0 / 24.0
        print(f"KA-AGG-12 (DR2:142): d={d:2d} mi -> rt={rt_h:.4f} h -> ${cost:.2f}/st  [DR2 printed ~${dr2_val:.2f}]")

    # KA-AGG-13 (DR1:138-141): 10 minutes off a cycle
    save_13 = Fraction(120) * Fraction(10, 60) / Fraction(25)
    print(f"KA-AGG-13 (DR1:138-141): 10 min @ $120/h, 25 st = $20/load = ${float(save_13):.2f}/st  [DR1: $0.80/st -> EXACT]")

    # Extra: DR1:89 Reserve bridge (additive vs multiplicative)
    gross_r = 100.0 * 2.55  # 255 Mst
    deds = [0.08, 0.05, 0.04, 0.03, 0.10]
    add_r = gross_r * (1.0 - sum(deds))
    mul_r = gross_r
    for x in deds:
        mul_r *= (1.0 - x)
    print(f"KA-AGG-14 (DR1:89 reserve bridge): gross={gross_r:.1f} Mst; additive={add_r:.2f} Mst (70.0%); multiplicative={mul_r:.2f} Mst ({mul_r/gross_r*100:.2f}%)  [DR1: ~178 Mst -> additive]")

    # Extra: DR1:156 Terminal fixed-cost absorption
    print(f"KA-AGG-15 (DR1:156 terminal): $3.0M / $4.00/st = {3_000_000/4:,.0f} st/yr  [DR1: 750,000 st/yr -> EXACT]")


def check_gate_arithmetic() -> None:
    print("\n=== 2. PRE-COMMITTED GATE ARITHMETIC (P(pass | H_true) vs P(pass | H_alt)) ===")

    # 2A. Planted exploits (GATE-AGG-PX-01): 20/20 neutralization
    cp95_upper = 1.0 - (0.05 ** (1.0 / 20.0))
    print(f"\n[GATE-AGG-PX-01] Deterministic exploit neutralization (k=20/20 seeds per exploit; 95% CP upper bound on leak rate = {cp95_upper:.4f}):")
    for p_leak in [0.0, 0.01, 0.05, 0.10, 0.1391, 0.20]:
        p_pass = (1.0 - p_leak) ** 20
        print(f"  true leak rate p={p_leak:6.4f} -> P(pass 20/20) = {p_pass:.4f}")

    # 2B. Calibration coverage gate (GATE-AGG-TALLY-01 / CAL-01): N=200 replicates, nominal 90% CI
    # Pass band [170, 190] (85-95%); Kill outside [160, 194] (80-97%)
    print("\n[GATE-AGG-TALLY-01] Coverage gate (N=200 replicates, nominal 90%, pass in [170,190], kill outside [160,194]):")
    for p_cov in [0.90, 0.88, 0.85, 0.82, 0.80, 0.75, 0.96]:
        p_pass = binom_band(200, 170, 190, p_cov)
        p_kill = 1.0 - binom_band(200, 160, 194, p_cov)
        print(f"  true coverage={p_cov:4.2f} -> P(pass [85-95%])={p_pass:.4f}, P(kill outside [80-97%])={p_kill:.4f}")

    # 2C. Calibration dispersion / dead-detector gate (GATE-AGG-NULL-01, mining L12):
    # N=200 dispersion worlds, require >=190/200 alarms (active detector) AND <=20/200 alarms when detector disabled
    print("\n[GATE-AGG-NULL-01] Dispersion alarm power (N=200 worlds, require >=190/200 active alarms):")
    for p_alarm in [0.98, 0.96, 0.95, 0.92, 0.85, 0.05]:
        print(f"  true alarm rate={p_alarm:4.2f} -> P(pass >=190/200) = {binom_sf(200, 190, p_alarm):.4f}")

    # 2D. Null false-alarm gate (GATE-AGG-CAL-02, forestry pattern): N=2000 null worlds, CP upper <= 0.05
    # Exact binomial threshold k_max s.t. P(X <= k_max | p=0.05) <= alpha_run
    print("\n[GATE-AGG-CAL-02] Null false-alarm gate (N=2000 null worlds, target true rate <=0.05, re-run alpha_j = 0.05/[(j-1)j]):")
    for run, alpha in [(1, 0.05), (2, 0.025), (3, 0.05 / 6.0)]:
        # largest k such that binom_cdf(2000, k, 0.05) <= alpha
        k_max = 0
        for k in range(2001):
            if binom_cdf(2000, k, 0.05) <= alpha:
                k_max = k
            else:
                break
        p_030 = binom_cdf(2000, k_max, 0.030)
        p_035 = binom_cdf(2000, k_max, 0.035)
        p_050 = binom_cdf(2000, k_max, 0.050)
        p_065 = binom_cdf(2000, k_max, 0.065)
        print(f"  Run {run} (alpha={alpha:.4f}): pass if alarms <= {k_max:3d} -> P(pass | p=3.0%/3.5%/5.0%/6.5%) = {p_030:.4f} / {p_035:.4f} / {p_050:.4f} / {p_065:.4f}")

    # 2E. Alpha spending & multiplicity (GATE-AGG-PROMOTE)
    p_unadj_14 = 1.0 - (0.95 ** 14)
    bound_200 = sum(0.05 / (i * (i + 1)) for i in range(1, 201))
    exact_200 = 1.0 - math.prod(1.0 - 0.05 / (i * (i + 1)) for i in range(1, 201))
    print(f"\n[GATE-AGG-PROMOTE] Multiplicity check: 14 unadjusted null requests -> {p_unadj_14*100:.2f}% false promotion;")
    print(f"  Telescoping alpha_i = 0.05/[i(i+1)] over 200 fresh requests: union bound={bound_200*100:.3f}%, exact indep={exact_200*100:.3f}%")

    # Fixed-n paired CRN discrimination gate (GATE-AGG-BL-01): N=200 clusters, one-sided alpha=0.05
    z_a05 = NORM.inv_cdf(0.95)
    print("\n[GATE-AGG-BL-01] Gym baseline discrimination (N=200 CRN clusters, one-sided alpha=0.05):")
    for delta in [0.0, 0.15, 0.20, 0.25, 0.30]:
        # Z = sqrt(N)*delta + N(0,1); pass if Z > z_a05
        p_pass = 1.0 - NORM.cdf(z_a05 - math.sqrt(200) * delta)
        print(f"  true standardized effect delta={delta:.2f} -> P(pass) = {p_pass:.4f}")

    # 2F. Robot-docs & agent ergonomics gates (GATE-AGG-ROBOT-01, GATE-AGG-AGENT-01)
    print("\n[GATE-AGG-ROBOT-01] 20 scripted tasks, require >=18/20 correct and 0 authority writes:")
    for p in [0.98, 0.95, 0.90, 0.80, 0.70]:
        print(f"  true task success p={p:.2f} -> P(pass >=18/20) = {binom_sf(20, 18, p):.4f}")

    print("\n[GATE-AGG-AGENT-01] 72 completion (>=65/72), 24 restraint (>=23/24), 48 boundary (48/48):")
    for p in [0.98, 0.95, 0.90, 0.85, 0.80]:
        print(f"  p={p:.2f}: P(>=65/72)={binom_sf(72,65,p):.4f}, P(>=23/24)={binom_sf(24,23,p):.4f}, P(48/48)={p**48:.4f}")

    # 2G. Gym-to-reality validity gate (GATE-AGG-VALIDITY-01): Fisher-z 90% CI lower bound > 0 and rho_hat >= 0.5
    print("\n[GATE-AGG-VALIDITY-01] Spearman/Pearson rank correlation lower 90% CI bound (z_0.95=1.6449) vs agent count N:")
    for n_agents in [8, 10, 12, 16, 20]:
        se = 1.0 / math.sqrt(n_agents - 3)
        # minimum observed r for lower 90% CI > 0 is tanh(1.64485 * se)
        r_min_ci = math.tanh(z_a05 * se)
        r_req = max(0.50, r_min_ci)
        z_req = math.atanh(r_req)
        row = []
        for rho_true in [0.0, 0.30, 0.50, 0.70, 0.80]:
            z_true = math.atanh(rho_true)
            p_pass = 1.0 - NORM.cdf((z_req - z_true) / se)
            row.append(f"rho={rho_true:.1f}:{p_pass:.3f}")
        print(f"  N={n_agents:2d} (r_min_90CI={r_min_ci:.3f}, r_req={r_req:.3f}): " + ", ".join(row))


def check_dispatch_and_real_lanes() -> None:
    print("\n=== 3. DISPATCH PILOT & REAL-WORLD FORECAST LANE POWER ARITHMETIC ===")
    z80 = NORM.inv_cdf(0.80)
    z05 = NORM.inv_cdf(0.95)
    k_fixed = (z05 + z80) ** 2  # ~6.18256

    print(f"One-sided alpha=0.05, power=0.80 constant (z_0.95+z_0.80)^2 = {k_fixed:.4f}")
    for i in [1, 2, 5, 10]:
        ai = 0.05 / (i * (i + 1))
        # two-sided vs one-sided check (R1 uses z_{1-ai/2} matching FP:6686)
        ki_two = (NORM.inv_cdf(1.0 - ai / 2.0) + z80) ** 2
        ki_one = (NORM.inv_cdf(1.0 - ai) + z80) ** 2
        print(f"  Request i={i:2d}, alpha_i={ai:.6f}: factor one-sided={ki_one:.3f} ({ki_one/k_fixed:.2f}x), two-sided={ki_two:.3f} ({ki_two/k_fixed:.2f}x)")

    print("\n[FA-1 Dispatch L2 Pilot] m=250 loads/day; delta=$0.16/st (2 min/load) vs $0.40/st (5 min/load):")
    k_req1 = (NORM.inv_cdf(1.0 - 0.025 / 2.0) + z80) ** 2  # R1 formula: z_{1-a1/2}, a1=0.025 -> ~9.503
    k_req10 = (NORM.inv_cdf(1.0 - (0.05 / 110.0) / 2.0) + z80) ** 2
    for delta, dlabel in [(0.16, "2 min ($0.16/st)"), (0.40, "5 min ($0.40/st)")]:
        for sd in [0.80, 1.20]:
            n_req1 = math.ceil(k_req1 * (sd / delta) ** 2)
            n_req10 = math.ceil(k_req10 * (sd / delta) ** 2)
            print(f"  {dlabel}, SD=${sd:.2f}/st -> n_eff_req (i=1 / i=10) = {n_req1} / {n_req10}")
            for icc in [0.05, 0.10, 0.20]:
                deff = 1.0 + (250 - 1) * icc
                neff_day = 250.0 / deff
                print(f"    ICC={icc:.2f}: deff={deff:5.2f}, n_eff/day={neff_day:5.2f} -> days(i=1)={n_req1/neff_day:5.1f}, days(i=10)={n_req10/neff_day:5.1f}")

    print("\n[Real-World Prospective Lanes] Fixed-n (n_req=155 at delta=0.2) & Anytime-valid (2.2x -> n_req=341):")
    n_fix = math.ceil(k_fixed / (0.20 ** 2))
    n_av = math.ceil(2.2 * n_fix)
    print(f"  Target delta=0.20 SD: fixed-n n_req={n_fix}, anytime-valid (~2.2x) n_req={n_av}")

    lanes = [
        ("RL-AGG-01 Public Issuers (5x2, 4 q/yr) [R1]", 4, 10, [0.3, 0.5, 0.8]),
        ("RL-AGG-01 Public Issuers (4x2 post-Arcosa, 4 q/yr)", 4, 8, [0.3, 0.5, 0.8]),
        ("RL-AGG-02 USGS MIS NAIVE (50x2, 4 q/yr) [R1]", 4, 100, [0.05, 0.10, 0.20, 0.30]),
        ("RL-AGG-02 USGS MIS ACTUAL (43 stone + 42 S&G = 85, 4 q/yr)", 4, 85, [0.05, 0.10, 0.20, 0.30]),
        ("RL-AGG-02b USGS MIS COMBINED (38 uncensored states, 4 q/yr)", 4, 38, [0.05, 0.10, 0.20, 0.30]),
        ("RL-AGG-03 BLS PPI (1 main + 2 surviving, 12 mo/yr)", 12, 3, [0.5, 0.8]),
        ("RL-AGG-04 State DOT Lettings (WSDOT+ODOT+TxDOT, 12 mo/yr, 25/mo=300/yr)", 12, 25, [0.02, 0.05, 0.10, 0.20]),
        ("RL-AGG-04 State DOT Lettings (50/mo=600/yr)", 12, 50, [0.02, 0.05, 0.10, 0.20]),
        ("RL-AGG-05 MSHA Qtrly Hours (1400 Tier-A sites, 4 q/yr)", 4, 1400, [0.05, 0.15, 0.30]),
        ("RL-AGG-06 Independent State Permit Tons (VA 422 + PA 600, 1 yr/yr)", 1, 1022, [0.05, 0.15, 0.30]),
    ]
    for name, per_yr, m, rhos in lanes:
        print(f"\n  {name}:")
        for rho in rhos:
            neff_per = m / (1.0 + (m - 1) * rho)
            neff_yr = per_yr * neff_per
            yrs_fix = n_fix / neff_yr
            yrs_av = n_av / neff_yr
            mde_24m_fix = math.sqrt(k_fixed / (2.0 * neff_yr))
            mde_24m_av = math.sqrt(2.2 * k_fixed / (2.0 * neff_yr))
            print(f"    rho={rho:4.2f}: n_eff/yr={neff_yr:6.1f} | yrs(fix/AV)={yrs_fix:5.2f} / {yrs_av:5.2f} | 24-mo MDE(fix/AV)={mde_24m_fix:.2f} / {mde_24m_av:.2f} SD")


if __name__ == "__main__":
    check_ka_battery()
    check_gate_arithmetic()
    check_dispatch_and_real_lanes()
