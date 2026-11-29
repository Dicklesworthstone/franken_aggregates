"""X4 cross-examination probe & counterexample suite attacking B4.

Run with:
    cd /Users/jemanuel/projects/franken_aggregates/planning/brenner
    python3 -I deliverables/scripts/x4_b4_audit.py
"""
from fractions import Fraction as Q
from math import ceil, comb, exp, factorial, isclose, log
from statistics import NormalDist

NORM = NormalDist()


def b4_bridge_gross(axles: int, span_ft: int) -> int:
    """Exact copy of B4's deliverables/scripts/b4_known_answers.py:12-14."""
    formula = 500 * (Q(span_ft * axles, axles - 1) + 12 * axles + 36)
    return min(80_000, 500 * round(formula / 500))


def binom_sf(n: int, k_min: int, p: float) -> float:
    return sum(comb(n, k) * (p ** k) * ((1.0 - p) ** (n - k)) for k in range(k_min, n + 1))


def req_loads_two_sided(effect_usd_st: float, sd_usd_st: float, alpha: float, power: float = 0.80) -> int:
    z_a = NORM.inv_cdf(1.0 - alpha / 2.0)
    z_b = NORM.inv_cdf(power)
    return ceil(((z_a + z_b) * sd_usd_st / effect_usd_st) ** 2)


def main() -> None:
    print("=== 1. REPRODUCE B4 FA-1 CEILINGS & BREAK-EVENS ===")
    yield_ceil = 2_000_000 * Q(1, 100) * 12  # 20,000 st * $12/st
    price_ceil = 1_200_000 * Q(1, 2)         # 1.20 Mst * $0.50/st
    queue_ceil_b4 = 1_080_000 * (Q(50) * Q(10, 60) / 25)  # 43,200 trips * $8.3333
    assert (yield_ceil, price_ceil, queue_ceil_b4) == (240_000, 600_000, 360_000)
    print(f"B4 ceilings reproduced: yield=${int(yield_ceil):,}, price=${int(price_ceil):,}, queue=${int(queue_ceil_b4):,}")

    print("\n=== 2. ATTACK A: FA-1 TRUCK-HOUR RATE SENSITIVITY (B4 $50/h vs ATRI $71.57/h vs B3/B5/DR1 $120/h) ===")
    trips_seller = Q(1_080_000, 25)   # 43,200 trips/yr
    trips_all = Q(1_800_000, 25)      # 72,000 trips/yr
    for label, rate in [("B4 assumed ($50/h)", Q(50)), ("ATRI 2024 ex-fuel E679 ($71.57/h)", Q(7157, 100)),
                        ("ATRI 2024 all-in E679 ($90.89/h)", Q(9089, 100)), ("B3/B5/DR1 KA-AGG-13 ($120/h)", Q(120))]:
        q_seller = trips_seller * rate * Q(10, 60)
        q_all = trips_all * rate * Q(10, 60)
        per_st = rate * Q(10, 60) / 25
        print(f"  {label:35s}: ${float(per_st):.4f}/st | seller-haul(1.08M)=${float(q_seller):>10,.2f}/yr | all-haul(1.80M)=${float(q_all):>11,.2f}/yr")

    print("\n=== 3. ATTACK B: FA-1 SPATIAL CONTRACTION VS BREAK-EVEN LOSS CONTRADICTION ===")
    slope = Q(47, 250)  # $0.188/(st*mi)
    x0 = (50 + 2 / slope) / 2         # 1425/47 = 30.3191489 mi
    x1 = (50 + Q(3, 2) / slope) / 2   # 1362.5/47 = 28.9893617 mi
    dx = x0 - x1                      # 62.5/47 = 1.3297872 mi
    loss_1d = dx / x0                 # 62.5 / 1425 = 5/114 = 4.38596%
    loss_2d = 1 - (x1 / x0) ** 2      # 1 - (1362.5/1425)^2 = 8.57956%
    price_slope = 1_200_000 * Q(17, 2)
    net_1d = price_ceil - price_slope * loss_1d
    net_2d = price_ceil - price_slope * loss_2d
    be_zero = price_ceil / price_slope
    be_yield = (price_ceil - yield_ceil) / price_slope
    be_queue = (price_ceil - queue_ceil_b4) / price_slope
    print(f"  x0={float(x0):.4f} mi, x1={float(x1):.4f} mi, dx={float(dx):.4f} mi")
    print(f"  Break-even loss: >0: {float(be_zero)*100:.4f}%, >yield($240k): {float(be_yield)*100:.4f}%, >queue($360k): {float(be_queue)*100:.4f}%")
    print(f"  1D uniform corridor loss = {float(loss_1d)*100:.4f}% -> net price delta = ${float(net_1d):+,.2f}/yr (loses to BOTH yield $240k and queue $360k)")
    print(f"  2D uniform circular loss = {float(loss_2d)*100:.4f}% -> net price delta = ${float(net_2d):+,.2f}/yr (NEGATIVE contribution!)")

    print("\n=== 4. ATTACK C: FHWA BRIDGE FORMULA ROUNDING & TANDEM EXCEPTION BUGS IN b4_known_answers.py ===")
    # Tridem dump truck L=9 ft, N=3: exact W = 42,750 lb; FHWA fhwahop19028.pdf p.6 gives 42,500 lb!
    exact_3_9 = 500 * (Q(9 * 3, 2) + 12 * 3 + 36)
    b4_3_9 = b4_bridge_gross(3, 9)
    assert exact_3_9 == 42_750 and b4_3_9 == 43_000
    print(f"  N=3, L=9 ft: exact={int(exact_3_9)} lb, FHWA table (fhwahop19028 p.6)=42,500 lb, B4 bridge_gross()={b4_3_9} lb (+500 lb OVERWEIGHT!)")
    # 5-axle tandem exception 23 CFR 658.17(e): N=4, L=36..38 ft -> 68,000 lb legal!
    for span in (36, 37, 38):
        b4_val = b4_bridge_gross(4, span)
        print(f"  N=4, L={span} ft (2 tandems): 23 CFR 658.17(e)=68,000 lb, B4 bridge_gross()={b4_val} lb (understates by {68_000 - b4_val} lb = {(68_000 - b4_val)/2000:.2f} st)")

    print("\n=== 5. ATTACK D: H-B4-D M1+ GATE (24/30 ACTIONABLE, 20/30 WINS) POWER & SIGN-TEST FLAWS ===")
    print("  P(Bin(n_act, p_win) >= 20) showing abstention destroys advertised 89.43% power:")
    for n_act in (30, 28, 26, 24):
        row = ", ".join(f"p={p:.2f}:{binom_sf(n_act, 20, p):.4f}" for p in (0.50, 0.75, 0.80, 0.85, 0.90))
        print(f"    n_act={n_act:2d}/30: {row}")
    # Adversarial downside counterexample that PASSES B4's 20/30 sign test
    wins, losses = 20, 10
    win_delta, loss_delta = Q(10, 100), Q(-100, 100)  # +$0.10/st on 20 blocks, -$1.00/st on 10 blocks
    avg_delta = (wins * win_delta + losses * loss_delta) / 30
    assert wins >= 20 and avg_delta < 0
    print(f"  Sign-test downside counterexample: 20 blocks @ +$0.10/st + 10 blocks @ -$1.00/st -> PASSES 20/30 gate while avg = ${float(avg_delta):+.4f}/st!")

    print("\n=== 6. ATTACK E: B4 M1 DISPATCH GATE MISSING POWER CALCULATION VS B3/B5 ===")
    # B4 FA-1: 1.08 Mst seller-haul / 25 st / 250 days = 172.8 loads/day; 10 min @ $50/h = $0.3333/st
    # B3/B5 FA-1: 250 loads/day; 2 min @ $120/h = $0.16/st
    for label, m_day, eff in [
        ("B3/B5 (2 min @ $120/h, m=250)", 250.0, 120 * (2 / 60) / 25),
        ("B4 seller-haul (10 min @ $50/h, m=172.8)", 43_200 / 250, 50 * (10 / 60) / 25),
        ("B4 all-haul (10 min @ $50/h, m=288)", 72_000 / 250, 50 * (10 / 60) / 25),
    ]:
        print(f"  {label} (effect=${eff:.4f}/st):")
        for sd in (0.80, 1.20):
            n1 = req_loads_two_sided(eff, sd, 0.025)
            n10 = req_loads_two_sided(eff, sd, 0.05 / 110)
            for icc in (0.05, 0.20):
                deff = 1.0 + (m_day - 1.0) * icc
                neff_day = m_day / deff
                print(f"    SD=${sd:.2f}, ICC={icc:.2f} (deff={deff:5.2f}): req1={n1:4d} ({n1/neff_day:5.1f} d), req10={n10:4d} ({n10/neff_day:5.1f} d)")

    print("\n=== 7. ATTACK F: B4 M2 8-QUARTER COVERAGE GATE (>=6/8 OF 80% PIs) FALSE-PASS RATE ===")
    for p in (0.80, 0.70, 0.60, 0.50):
        print(f"  True coverage p={p:.2f}: P(Bin(8, p) >= 6) = {binom_sf(8, 6, p):.4f}")

    print("\n=== 8. ATTACK G: DENSE LP MEMORY (fsci-opt) & TRUCKLOAD QUANTIZATION GAP VS 1e-4 ===")
    for name, prods, custs, days in [
        ("M1 Analog-Limestone-01 (4 SKU, 30 cust, 14 d)", 4, 30, 14),
        ("FA-1 full (20 SKU, 30 cust, 30 d)", 20, 30, 30),
        ("FA-2 regional (10 SKU, 100 cust, 30 d, 5 sites)", 10, 100, 30),
    ]:
        sites = 5 if "FA-2" in name else 1
        n_vars = sites * prods * custs * days + sites * prods * days + prods * custs * days + sites * 6 * days
        n_rows = prods * custs * days + sites * prods * days + sites * days
        gb = (n_rows * n_vars * 8) / (1024 ** 3)
        print(f"  {name}: ~{n_rows:,} rows x {n_vars:,} vars -> dense f64 A = {gb:.3f} GiB")
    load_cost_25mi = Q(25) * Q(237, 10)  # 25 st * $23.70/st = $592.50
    half_load_round_30x4 = 120 * (load_cost_25mi / 2)
    print(f"  Single 25-st truckload @ 25 mi = ${float(load_cost_25mi):.2f} (> $100 tolerance on $1M at 1e-4!)")
    print(f"  Rounding 120 product-customer cells by 0.5 load each ~ ${float(half_load_round_30x4):,.0f} ({float(half_load_round_30x4)/1e6*100:.2f}% of $1M vs 0.01% gate)")

    print("\n=== 9. ATTACK H: MOISTURE ON LEGAL TRUCK PAYLOAD, DELIVERY SALES TAX & RETROACTIVE REBATE CLIFF ===")
    # Moisture: 25 wet st at 6% wet-basis moisture -> 23.5 dry st
    wet_payload = Q(25)
    dry_at_6pct = wet_payload * Q(94, 100)
    trip_inc_pct = (wet_payload / dry_at_6pct - 1) * 100
    print(f"  6% moisture washed sand: 25 wet st = {float(dry_at_6pct):.2f} dry st -> +{float(trip_inc_pct):.2f}% trips & haul cost/dry st")
    # Sales tax on delivery (CA Reg 1628 / TX Rule 3.303 at 8.25%)
    for d_mi, haul_st in [(25, Q(57, 10)), (40, Q(852, 100))]:
        tax_diff = haul_st * Q(825, 10_000)
        print(f"  Delivery sales tax (8.25%) at {d_mi} mi (${float(haul_st):.2f}/st haul): ${float(tax_diff):.4f}/st customer-outlay swing")
    # Retroactive 2% quarterly rebate at 100,000 st @ $18/st -> -$36,000 cliff on 100,000th st
    cliff = 100_000 * Q(18) * Q(2, 100)
    print(f"  Retroactive 2% tier rebate at 100k st ($18/st): marginal cliff on 100,000th st = -${int(cliff):,} (non-convex for LP!)")

    print("\n=== 10. RE-CHECK USGS PER-CAPITA ARITHMETIC (B4 §6.3) ===")
    pop_us = 341_784_857
    mcs_c = (0.72 * 1500e6 + 870e6) / pop_us
    mis_c = (0.72 * 1480e6 + 923e6) / pop_us
    mis_raw = 2400e6 / pop_us
    ca_or_wa = 39_355_309 + 4_273_586 + 8_001_020  # Census NST-EST2025-ALLDATA.csv verified
    pac_all = 53_800_005
    wnc_pop = 22_069_011
    assert isclose(mcs_c, 5.705, abs_tol=0.001)
    assert isclose(mis_c, 5.818, abs_tol=0.001)
    assert isclose(mis_raw, 7.022, abs_tol=0.001)
    assert isclose(206e6 / ca_or_wa, 3.9899, abs_tol=0.0005)
    assert isclose(206e6 / pac_all, 3.8290, abs_tol=0.0005)
    assert isclose(277e6 / wnc_pop, 12.5515, abs_tol=0.0005)
    print(f"  MCS construction: {mcs_c:.3f} t/p ({mcs_c/0.90718474:.2f} st/p); MIS mixed: {mis_c:.3f} t/p ({mis_c/0.90718474:.2f} st/p); MIS raw: {mis_raw:.2f} t/p")
    print(f"  Pacific CA+OR+WA: 206M/{ca_or_wa:,} = {206e6/ca_or_wa:.4f} t/p (vs all-5 {206e6/pac_all:.4f}); WNC: 277M/{wnc_pop:,} = {277e6/wnc_pop:.4f} t/p")
    print(f"  MN S&G Q1 share: 1.81/49.1 = {1.81/49.1*100:.2f}% (B4: 3.69%)")
    print(f"  ATRI empty-return: $2.336 * 2 / 25 = ${2.336*2/25:.4f}/st-mi (B4: $0.187/st-mi)")


if __name__ == "__main__":
    main()
