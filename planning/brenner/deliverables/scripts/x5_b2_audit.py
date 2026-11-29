#!/usr/bin/env python3
"""Independent verification and constructive refuters for Cross-Exam X5 (agy_1 on B2).

Run with: python3 -I deliverables/scripts/x5_b2_audit.py
Stdlib only; exact Fraction arithmetic for LP/WLS/wash fixtures where rational.
"""
from __future__ import annotations

from fractions import Fraction as Q
from itertools import combinations
from math import comb, erfc, exp, sqrt
from statistics import NormalDist


# ---------------------------------------------------------------------------
# 1. Exact rational LP vertex enumerator (independent of B2_refuters.py)
# ---------------------------------------------------------------------------
def intersect_2d(l1, l2):
    a1, b1, c1 = l1
    a2, b2, c2 = l2
    det = a1 * b2 - b1 * a2
    if det == 0:
        return None
    return (Q(c1 * b2 - b1 * c2, det), Q(a1 * c2 - c1 * a2, det))


def solve_r2_lp(hours: Q, caps: tuple[Q, Q, Q, Q], overflow_costs: tuple[Q, Q, Q, Q]):
    """Exact rational solver for R2 §2.17 / B2 §3.7 co-product LP with explicit overflow w_j."""
    # Setting 1 (coarse): 500 feed/h -> (200, 100, 75, 100) + 25 reject
    # Setting 2 (VSI-on): 420 feed/h -> (117.6, 92.4, 126, 63) + 21 reject
    r1 = (Q(200), Q(100), Q(75), Q(100))
    r2 = (Q(588, 5), Q(462, 5), Q(126), Q(63))
    c = (Q(12), Q(8), Q(10), Q(4))
    feed_cost = Q(3)
    feed_rates = (Q(500), Q(420))

    limits = [(Q(1), Q(1), hours)]
    breakpoints = [(r1[j], r2[j], caps[j]) for j in range(4)]
    lines = limits + breakpoints + [(Q(1), Q(0), Q(0)), (Q(0), Q(1), Q(0))]

    def eval_obj(t1: Q, t2: Q):
        prod = tuple(r1[j] * t1 + r2[j] * t2 for j in range(4))
        sales = tuple(min(prod[j], caps[j]) for j in range(4))
        overflow = tuple(max(prod[j] - caps[j], Q(0)) for j in range(4))
        obj = (
            sum(c[j] * sales[j] - overflow_costs[j] * overflow[j] for j in range(4))
            - feed_cost * (feed_rates[0] * t1 + feed_rates[1] * t2)
        )
        return obj, prod, sales, overflow

    best = None
    for l1, l2 in combinations(lines, 2):
        pt = intersect_2d(l1, l2)
        if pt is None:
            continue
        t1, t2 = pt
        if t1 < 0 or t2 < 0 or t1 + t2 > hours:
            continue
        obj, prod, sales, overflow = eval_obj(t1, t2)
        if best is None or obj > best[0]:
            best = (obj, t1, t2, prod, sales, overflow)
    assert best is not None
    return best


def audit_r2_lp_and_overflow_gap():
    print("=== 1. R2 LP REPRODUCTION & UNEXERCISED OVERFLOW REFUTER ===")
    d_std = (Q(1, 2), Q(1, 2), Q(2), Q(1))
    d_zero = (Q(0), Q(0), Q(0), Q(0))
    d_huge = (Q(500), Q(500), Q(500), Q(500))  # 1000x penalty / effectively forbids overflow
    cases = {
        "A": (Q(300_000), Q(250_000), Q(150_000), Q(300_000)),
        "B": (Q(300_000), Q(250_000), Q(300_000), Q(300_000)),
        "C": (Q(2_000_000),) * 4,
        # Constructive Case D: Base/screenings cap = 50,000 dry st -> forces base overflow (mu_base = -$1)!
        "D_base_overflow": (Q(300_000), Q(250_000), Q(300_000), Q(50_000)),
        # Constructive Case E: Degenerate basis + sand overflow (K_prem=400k, K_sand=50k) -> left/right pi_H split!
        "E_degen_sand_ovf": (Q(400_000), Q(250_000), Q(50_000), Q(300_000)),
    }
    eps = Q(1)
    for name, caps in cases.items():
        obj, t1, t2, prod, sales, ovf = solve_r2_lp(Q(2000), caps, d_std)
        obj_zero, _, _, _, _, _ = solve_r2_lp(Q(2000), caps, d_zero)
        obj_huge, _, _, _, _, _ = solve_r2_lp(Q(2000), caps, d_huge)
        pi_h_plus = solve_r2_lp(Q(2000) + eps, caps, d_std)[0] - obj
        pi_h_minus = obj - solve_r2_lp(Q(2000) - eps, caps, d_std)[0]
        kappas = []
        for j in range(4):
            c_plus = list(caps)
            c_plus[j] += eps
            kappas.append(solve_r2_lp(Q(2000), tuple(c_plus), d_std)[0] - obj)
        c_vec = (Q(12), Q(8), Q(10), Q(4))
        mus = [c_vec[j] - kappas[j] for j in range(4)]
        print(
            f"Case {name:16s}: h=({float(t1):.4f}, {float(t2):.4f}), obj=${float(obj):,.2f}, "
            f"pi_H+=${float(pi_h_plus):.6f}/h, pi_H-=${float(pi_h_minus):.6f}/h"
        )
        print(
            f"   overflow_st={[round(float(w), 2) for w in ovf]} | "
            f"kappa={[round(float(k), 6) for k in kappas]} | "
            f"mu={[round(float(m), 6) for m in mus]}"
        )
        print(
            f"   mutation test (d=0 vs d=500): delta_zero=${float(obj_zero - obj):,.2f}, "
            f"delta_huge=${float(obj_huge - obj):,.2f}"
        )


# ---------------------------------------------------------------------------
# 2. FA-3 Wash Day reproduction, missing duals & water-balance check
# ---------------------------------------------------------------------------
def audit_fa3_wash_day():
    print("\n=== 2. FA-3 WASH DAY REPRODUCTION, DUALS & WATER MASS CHECK ===")
    # Selective: 48 sand ($12), 37 stone ($8), 15 fines, 100 feed ($3) -> $572/h, 45 m3/h water
    # Recovery:  58 sand ($12), 32 stone ($8), 10 fines, 100 feed ($3) -> $652/h, 70 m3/h water
    def solve_wash(H: Q, W_water: Q, P_fines: Q):
        limits = [
            (Q(1), Q(1), H),
            (Q(45), Q(70), W_water),
            (Q(15), Q(10), P_fines),
        ]
        lines = limits + [(Q(1), Q(0), Q(0)), (Q(0), Q(1), Q(0))]
        best = None
        for l1, l2 in combinations(lines, 2):
            pt = intersect_2d(l1, l2)
            if pt is None:
                continue
            x, y = pt
            if x >= 0 and y >= 0 and all(a * x + b * y <= cap for a, b, cap in limits):
                val = Q(572) * x + Q(652) * y
                if best is None or val > best[0]:
                    best = (val, x, y)
        return best

    for label, P_cap in (("normal (115)", Q(115)), ("post-rain (85)", Q(85))):
        val, x, y = solve_wash(Q(8), Q(400), P_cap)
        eps = Q(1, 1000)
        pi_h = (solve_wash(Q(8) + eps, Q(400), P_cap)[0] - val) / eps
        pi_w = (solve_wash(Q(8), Q(400) + eps, P_cap)[0] - val) / eps
        pi_p = (solve_wash(Q(8), Q(400), P_cap + eps)[0] - val) / eps
        # Complementary slackness / exact duality check
        dual_val = pi_h * Q(8) + pi_w * Q(400) + pi_p * P_cap
        assert dual_val == val
        print(
            f"FA-3 {label:14s}: h=({float(x):.4f}, {float(y):.4f}), idle={float(Q(8)-x-y):.4f} h, "
            f"val=${float(val):.2f} | pi_H=${float(pi_h):.4f}/h, pi_water=${float(pi_w):.4f}/m3, "
            f"pi_pond=${float(pi_p):.4f}/dry_st"
        )

    # Physical water balance sanity check:
    # 1 dry st = 0.90718474 t_metric.
    # Product retained moisture (~6% wet basis on sand, ~2% on stone) + pond sludge (40% solids => 1.5 t water / t dry fines)
    st_to_m3 = 0.90718474
    for name, sand, stone, fines, makeup in (
        ("Selective", 48, 37, 15, 45),
        ("Recovery ", 58, 32, 10, 70),
    ):
        w_prod = (sand * (0.06 / 0.94) + stone * (0.02 / 0.98)) * st_to_m3
        w_pond_40pct = fines * 1.5 * st_to_m3  # 40% solids by mass in settled pond sludge
        w_unaccounted = makeup - (w_prod + w_pond_40pct)
        print(
            f"   Water balance ({name}): makeup={makeup} m3/h vs product_moist={w_prod:.2f} + "
            f"pond_sludge(40%sol)={w_pond_40pct:.2f} = {w_prod+w_pond_40pct:.2f} m3/h "
            f"(unaccounted={w_unaccounted:+.2f} m3/h)"
        )


# ---------------------------------------------------------------------------
# 3. M2 Zero-Miss Gate Statistical Self-Sabotage (B2 §6.7 L476)
# ---------------------------------------------------------------------------
def audit_m2_promotion_gate():
    print("\n=== 3. M2 ZERO-MISS PROMOTION GATE (0/72 x 2 = 0/144) OPERATING CHARACTERISTICS ===")
    n_single = 72
    n_joint = 144
    print(f"Per-archetype 97.5% CP upper bound (0/72): {1 - 0.025**(1/n_single):.6f}")
    print(f"Max true p_miss for 80% pass (single 72):  {1 - 0.80**(1/n_single):.6f} ({(1 - 0.80**(1/n_single))*100:.3f}%)")
    print(f"Max true p_miss for 80% pass (joint 144):  {1 - 0.80**(1/n_joint):.6f} ({(1 - 0.80**(1/n_joint))*100:.3f}%)")
    for p in (0.001, 0.002, 0.005, 0.01, 0.02, 0.05):
        p_one = (1.0 - p) ** n_single
        p_both = (1.0 - p) ** n_joint
        # Compare alternative: allow <= 1 miss in 100 per archetype (1-sided alpha=0.025 tests p<=4.66%)
        p_alt_one = sum(comb(100, k) * (p**k) * ((1 - p) ** (100 - k)) for k in range(2))
        p_alt_both = p_alt_one**2
        print(
            f"  true p_miss={p*100:5.2f}% | B2 0/72 single={p_one*100:6.2f}%, joint(FA1&FA3)={p_both*100:6.2f}% "
            f"| Alt <=1/100 single={p_alt_one*100:6.2f}%, joint={p_alt_both*100:6.2f}%"
        )

    # Coverage gate [170, 190]/200 check
    for truth in (0.90, 0.85, 0.80):
        prob = sum(comb(200, k) * (truth**k) * ((1 - truth) ** (200 - k)) for k in range(170, 191))
        print(f"  Coverage gate [170,190]/200 at p={truth:.2f}: P(pass)={prob:.6f}")


# ---------------------------------------------------------------------------
# 4. T0->T1 Nonlinear Circulating-Load Cliff & Closed-Circuit Triangular Proof
# ---------------------------------------------------------------------------
def mat_vec(M, v):
    return [sum(M[i][j] * v[j] for j in range(len(v))) for i in range(len(M))]


def dense_solve(A, b):
    n = len(b)
    M = [row[:] + [b[i]] for i, row in enumerate(A)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(M[r][col]))
        M[col], M[piv] = M[piv], M[col]
        for r in range(col + 1, n):
            fac = M[r][col] / M[col][col]
            for c in range(col, n + 1):
                M[r][c] -= fac * M[col][c]
    x = [0.0] * n
    for i in range(n - 1, -1, -1):
        x[i] = (M[i][n] - sum(M[i][j] * x[j] for j in range(i + 1, n))) / M[i][i]
    return x


def whiten_matrix(B, C):
    """Return lower-triangular crusher transfer T = (I - C)(I - B C)^(-1)."""
    n = len(C)
    # Columns of T by solving (I - BC) x_j = e_j
    I_minus_BC = [[(1.0 if i == j else 0.0) - B[i][j] * C[j] for j in range(n)] for i in range(n)]
    T = [[0.0] * n for _ in range(n)]
    for j in range(n):
        ej = [1.0 if i == j else 0.0 for i in range(n)]
        xj = dense_solve(I_minus_BC, ej)
        for i in range(n):
            T[i][j] = (1.0 - C[i]) * xj[i]
    return T


def solve_closed_crusher_screen_triangular(T, R_screen, f_fresh):
    """Exact single-pass triangular solve for f_crusher = f_fresh + diag(R_screen) T f_crusher."""
    n = len(f_fresh)
    fc = [0.0] * n
    for i in range(n):
        denom = 1.0 - R_screen[i] * T[i][i]
        if denom <= 0.0:
            raise ValueError(f"Trapped plant loop oversize at bin {i}: R*T_ii = {R_screen[i]*T[i][i]}")
        incoming = sum(T[i][j] * fc[j] for j in range(i))
        fc[i] = (f_fresh[i] + R_screen[i] * incoming) / denom
    crusher_out = mat_vec(T, fc)
    product = [(1.0 - R_screen[i]) * crusher_out[i] for i in range(n)]
    return fc, crusher_out, product


def audit_t0_t1_blindness_and_loop():
    print("\n=== 4. CLOSED-CIRCUIT TRIANGULAR SOLVE & T0->T1 NONLINEAR CIRCULATING-LOAD CLIFF ===")
    # 4 size bins: [>25mm oversize returned to crusher, 12.5-25mm #57, 4.75-12.5mm #8, <4.75mm sand]
    # Realistic tertiary cone crusher in closed circuit: partial single-pass breakage on oversize (C_0=0.65, B[0][0]=0.15)
    # so crusher exit still carries ~40% >25mm (R2 §2.16 E7: a=0.60 passing aperture, E=0.90 -> CL=85% dry!).
    B = [
        [0.15, 0.00, 0.00, 0.00],
        [0.45, 0.10, 0.00, 0.00],
        [0.25, 0.50, 0.15, 0.00],
        [0.15, 0.40, 0.85, 1.00],
    ]
    C_A = [0.65, 0.25, 0.05, 0.0]
    T_A = whiten_matrix(B, C_A)
    f_unit = [0.85, 0.10, 0.03, 0.02]  # 1 st/h normalized fresh feed (coarse secondary product)

    # Verify triangular plant loop solver vs dense (I - diag(R) T)^(-1)
    R_dry = [1.0, 0.10, 0.02, 0.0]  # 100% >25mm returns; 90% #57 passes screen when dry
    fc_tri, _, prod_tri = solve_closed_crusher_screen_triangular(T_A, R_dry, [400.0 * v for v in f_unit])
    M_dense = [[(1.0 if i == j else 0.0) - R_dry[i] * T_A[i][j] for j in range(4)] for i in range(4)]
    fc_dense = dense_solve(M_dense, [400.0 * v for v in f_unit])
    max_err = max(abs(a - b) for a, b in zip(fc_tri, fc_dense))
    print(f"Triangular vs dense closed-circuit plant solve max err: {max_err:.3e} tph")
    print(f"Dry feed (400 tph fresh): crusher_load={sum(fc_tri):.2f} tph (CL={(sum(fc_tri)/400-1)*100:.1f}%), prod_sum={sum(prod_tri):.2f} tph")

    # Cavity cap on closed-circuit cone A = 680 tph total (fresh + recycle); max fresh feeder = 400 tph.
    # Open-circuit Setting B runs flat at 360 tph fresh, contribution $2,750/h (no closed-circuit recycle).
    # Product net values: #57 = $14, #8 = $10, sand = $6; feed = $3/st.
    prices = [0.0, 14.0, 10.0, 6.0]
    cap_crusher_A = 680.0
    val_B = 2750.0

    # At m=2.0% and m=3.0%, fresh feed hits 400 tph cap (CL < 70%, crusher load <= 680 tph -> linear plateau!).
    # Inside the moisture regime box at m=3.8%, near-mesh blinding drops #57 screen eff from 90% to 40%
    # (R_57 rises 0.10 -> 0.60), pushing crusher load per fresh ton past 680/400=1.70 -> sudden feed derate & rank flip!
    for label, eff_57, eff_8 in (
        ("Dry m=2.0% (logged, E_57=0.90)", 0.90, 0.98),
        ("Mod m=3.0% (logged, E_57=0.78)", 0.78, 0.92),
        ("Blinding m=3.8% (in-box, E_57=0.35)", 0.35, 0.75),
    ):
        R_scr = [1.0, 1.0 - eff_57, 1.0 - eff_8, 0.0]
        fc_u, _, prod_u = solve_closed_crusher_screen_triangular(T_A, R_scr, f_unit)
        load_per_fresh = sum(fc_u)
        max_fresh = min(400.0, cap_crusher_A / load_per_fresh)
        circ_load_pct = (load_per_fresh - 1.0) * 100.0
        contrib_per_fresh = sum(prices[i] * prod_u[i] for i in range(4)) - 3.0
        val_A = max_fresh * contrib_per_fresh
        winner = "A" if val_A > val_B else "B"
        print(
            f"  {label:38s}: CL={circ_load_pct:5.1f}%, load/fresh={load_per_fresh:.3f}, "
            f"fresh_cap={max_fresh:5.1f} tph, val_A=${val_A:7.2f}/h vs val_B=${val_B:7.2f}/h -> winner={winner}"
        )

    # 4b. T0->T2 Arrival-Order Paradox: surge bin holds 12 min (Whiten) or live pile holds 30% of daily demand.
    # Daily prod = 4000 dry st over 8 h (500 st/h), daily demand = 4000 dry st, opening stock I0 = 1200 st (30% of day).
    # Uniform arrival (500 st/h): stock stays 1200 st every hour -> 0 stockout.
    # Morning concrete/asphalt wave (60% = 2400 st in hours 1-3 = 800 st/h; 40% = 1600 st in hours 4-8 = 320 st/h):
    # At hour 3: stock = 1200 + 3*500 - 2400 = +300 st (barely survives); if wave is 70% (2800 st in h 1-3):
    # stock = 1200 + 1500 - 2800 = -100 -> 100 st stockout!
    # Worst-case permutation (all 4000 st due in h 1-2): stock = 1200 + 1000 - 4000 = -1800 -> fails whenever I0 < D!
    I0, prod_hr, D_day = 1200, 500, 4000
    min_stock_uniform = I0  # 500 in, 500 out
    min_stock_wave70 = I0 + 3 * prod_hr - 0.70 * D_day
    min_stock_worst = I0 - D_day  # all demand at t=0 before production
    print(
        f"T0->T2 arrival paradox (I0={I0}, D={D_day}): uniform min_stock={min_stock_uniform:+.0f}, "
        f"70%-morning-wave min_stock={min_stock_wave70:+.0f} (STOCKOUT), worst-case perm={min_stock_worst:+.0f} "
        "(fails on 100% of days where I0 < D!)"
    )


# ---------------------------------------------------------------------------
# 5. WLS Moisture Covariance, Shared-Bias Non-Block-Diagonality & Negativity
# ---------------------------------------------------------------------------
def audit_wls_reconciliation():
    print("\n=== 5. WLS RECONCILIATION: MOISTURE COVARIANCE, SHARED BIAS & NEGATIVE STOCK ===")
    # 5a. Reproduce B2 §3.6 exact numbers
    obs = (Q(100_000), Q(92_000), Q(6_000))
    var = (Q(1500**2), Q(92**2), Q(3000**2))
    a = (Q(1), Q(-1), Q(-1))
    r = sum(ai * xi for ai, xi in zip(a, obs))
    S = sum(var)
    fit = tuple(xi - Q(vi * ai * r, S) for xi, vi, ai in zip(obs, var, a))
    chi2 = Q(r * r, S)
    print(
        f"B2 baseline: r={r}, S={S}, fit=({float(fit[0]):.4f}, {float(fit[1]):.4f}, {float(fit[2]):.4f}), "
        f"chi2={float(chi2):.6f}, p={erfc(sqrt(float(chi2)/2)):.6f}"
    )
    # 5b. Wet-to-dry conversion with realistic moisture uncertainty (sigma_w = 0.8 pp on 96,000 wet st)
    S_wet = 96_000.0
    w_mean = 1.0 - 92_000.0 / 96_000.0  # 4.1667% moisture -> 92,000 dry st
    sig_scale = 0.001 * S_wet           # 0.1% NIST H44 legal-for-trade scale SD = 96 wet st
    sig_w = 0.008                       # 0.8 percentage point moisture sampling SD
    var_S_dry = ((1.0 - w_mean) * sig_scale) ** 2 + (S_wet * sig_w) ** 2
    sig_S_dry = sqrt(var_S_dry)
    S_new = 1500.0**2 + var_S_dry + 3000.0**2
    adj_S_old = (92.0**2 / float(S)) * 2000.0
    adj_S_new = (var_S_dry / S_new) * 2000.0
    print(
        f"Wet->dry moisture (w={w_mean*100:.2f}%, sigma_w=0.8pp): sigma(S_dry)={sig_S_dry:.1f} dry st "
        f"({sig_S_dry/92.0:.2f}x B2's 92); ticket adj jumps {adj_S_old:.2f} -> {adj_S_new:.2f} dry st "
        f"({adj_S_new/adj_S_old:.1f}x)"
    )

    # 5c. Unconstrained WLS negative ending stock on routine near-empty pile
    # Opening I0 = 1000 (known), P = 50000 (sd 1000), S = 50800 (sd 50), Survey I1 = 200 (sd 1500)
    # Wait: true delta_I = -800 -> raw I1_obs = 200, P - S - (I1 - I0) = 50000 - 50800 - (200 - 1000) = 0
    # Perturb P_obs = 49000 (a completely normal -1 sigma belt reading!), S_obs = 50800, I1_obs = 200:
    # Closure: P - S - I1 + I0 = 49000 - 50800 - 200 + 1000 = -1000 dry st
    vP, vS, vI1 = 1000.0**2, 50.0**2, 1500.0**2
    S_neg = vP + vS + vI1
    r_neg = -1000.0
    I1_hat = 200.0 - (-1.0) * (vI1 / S_neg) * r_neg  # sign of I1 in P - S - I1 + I0 = 0 is -1!
    chi2_neg = (r_neg**2) / S_neg
    print(
        f"Near-empty pile (-1 sigma belt noise): chi2={chi2_neg:.4f} (p={erfc(sqrt(chi2_neg/2)):.4f}, PASSES!), "
        f"yet unconstrained WLS I1_hat = {I1_hat:.2f} dry st (< 0, physically impossible!)"
    )

    # 5d. Shared scale bias couples SKUs -> naive block-diagonal WLS (B5) miscomputes chi2 (exact df=2: p = exp(-chi2/2))!
    # 2 identical SKUs with r = [+3500, -3500], per-SKU indep var = 2e6, shared bias var = 4e6 (rho = 2/3).
    # True S = [[6e6, 4e6], [4e6, 6e6]], det(S) = 20e12.
    # Naive block-diagonal treats off-diagonal as 0 -> chi2_block = 2 * 3500^2 / 6e6 = 4.083 (p = 0.1298, PASSES!).
    # True joint chi2 for same-sign [+3500,+3500] = 2.450 (p = 0.2938), for opp-sign [+3500,-3500] = 12.250 (p = 0.0022, REJECTS at alpha=0.01!).
    r_val = 3500.0
    chi2_block = 2 * (r_val**2 / 6.0e6)
    chi2_same_true = (r_val**2 * (6e6 + 6e6 - 8e6)) / (6e6**2 - 4e6**2)
    chi2_opp_true = (r_val**2 * (6e6 + 6e6 + 8e6)) / (6e6**2 - 4e6**2)
    print(
        f"2-SKU shared-bias WLS (df=2, corr=2/3, |r|=3500): block-diag chi2={chi2_block:.3f} (p={exp(-chi2_block/2):.4f}) "
        f"vs true joint same-sign chi2={chi2_same_true:.3f} (p={exp(-chi2_same_true/2):.4f}) "
        f"or opp-sign chi2={chi2_opp_true:.3f} (p={exp(-chi2_opp_true/2):.4f}, REJECTS at alpha=0.01!)"
    )


# ---------------------------------------------------------------------------
# 6. Specific Gravity Blend Algebra (B2 §6.3 L271 wording check)
# ---------------------------------------------------------------------------
def audit_sg_blend():
    print("\n=== 6. SPECIFIC GRAVITY BLEND CHECK (G_sb,OD vs G_sb,SSD) ===")
    m1_od, g1_od, a1 = 60.0, 2.60, 0.01
    m2_od, g2_od, a2 = 40.0, 2.80, 0.03
    v1 = m1_od / g1_od
    v2 = m2_od / g2_od
    m1_ssd, g1_ssd = m1_od * (1 + a1), g1_od * (1 + a1)
    m2_ssd, g2_ssd = m2_od * (1 + a2), g2_od * (1 + a2)
    g_od_true = (m1_od + m2_od) / (v1 + v2)
    g_ssd_true = (m1_ssd + m2_ssd) / (v1 + v2)
    g_ssd_wrong_od_harmonic = (m1_od + m2_od) / (m1_od / g1_ssd + m2_od / g2_ssd)
    print(
        f"Exact G_sb,OD={g_od_true:.6f}, Exact G_sb,SSD={g_ssd_true:.6f}, "
        f"Wrong OD-weighted harmonic G_sb,SSD={g_ssd_wrong_od_harmonic:.6f} "
        f"(err={g_ssd_wrong_od_harmonic - g_ssd_true:+.6f})"
    )


# ---------------------------------------------------------------------------
# 7. Fermi CPU Budget Scaling Audit (B2 §6.6 L444-468)
# ---------------------------------------------------------------------------
def audit_fermi_budget():
    print("\n=== 7. FERMI CPU BUDGET STRESS TEST (SHARED MACOS + MULTI-SITE + 12h/15s T2) ===")
    worlds, days = 4096, 60
    pd = worlds * days  # 245,760 plant-days
    mix_b2 = 0.80 * 0.003 + 0.15 * 0.030 + 0.05 * 1.000  # 0.0569 s/plant-day
    ceil_32_1p = 32 * 1800 * 0.75 / pd
    ceil_32_2p = ceil_32_1p / 2.0
    print(f"B2 baseline: {pd:,} plant-days, mix={mix_b2:.4f} s/d, 32w ceiling={ceil_32_1p:.5f} (paired {ceil_32_2p:.5f})")
    print(f"  B2 1-policy @32w = {mix_b2*pd/32/60:.2f} min; paired = {2*mix_b2*pd/32/60:.2f} min")

    scenarios = [
        ("B2 claimed (1 site, 32w, 8h/30s, 5% T2)", 1, 32, 1.0, 0.05),
        ("Realistic shared Mac (1 site, 12 P-cores, 8h/30s, 5% T2)", 1, 12, 1.0, 0.05),
        ("Shared Mac under load (1 site, 8w, 12h/15s=3x T2, 5% T2)", 1, 8, 3.0, 0.05),
        ("Worst-case arrival promotes 100% T2 (1 site, 12w, 8h/30s)", 1, 12, 1.0, 1.00),
        ("FA-2 regional network (6 sites, 12w, 8h/30s, 5% T2)", 6, 12, 1.0, 0.05),
        ("FA-4 small company (20 sites, 12w, 8h/30s, 5% T2)", 20, 12, 1.0, 0.05),
    ]
    for label, sites, workers, t2_mult, p_t2 in scenarios:
        p_t0 = max(0.0, 0.85 - p_t2)
        p_t1 = max(0.0, 1.0 - p_t0 - p_t2)
        sec_per_day = sites * (p_t0 * 0.003 + p_t1 * 0.030 + p_t2 * 1.000 * t2_mult)
        wall_paired_min = 2 * sec_per_day * pd / workers / 60.0
        print(f"  {label:60s}: {sec_per_day:6.3f} CPU s/d -> paired wall = {wall_paired_min:7.1f} min")


# ---------------------------------------------------------------------------
# 8. B2 Cost Fixture & B2 Blend Arithmetic Check
# ---------------------------------------------------------------------------
def audit_misc_b2_arithmetic():
    print("\n=== 8. MISC B2 ARITHMETIC CHECKS ===")
    # Cost fixture L407-410: 4000 feed, 3800 saleable, 9600 kWh @ $0.10, 600 L @ $1.00, 0.04 sets @ $20k
    kwh_feed = 9600 / 4000
    kwh_sale = 9600 / 3800
    l_feed = 600 / 4000
    sets_feed = 0.04 / 4000
    total = 9600 * 0.10 + 600 * 1.00 + 0.04 * 20_000
    print(
        f"Cost fixture: {kwh_feed:.2f} kWh/feed, {kwh_sale:.4f} kWh/sale, {l_feed:.3f} L/feed, "
        f"{sets_feed:.5f} set/feed, total=${total:.2f}/d (${total/4000:.4f}/dry st feed)"
    )
    # Volume x density relative SD L325-326
    rel_1st = sqrt(0.015**2 + 0.05**2)
    rel_exact = sqrt(0.015**2 + 0.05**2 + (0.015 * 0.05) ** 2)
    print(f"Vol x density SD: 1st-order={rel_1st*100:.4f}%, exact={rel_exact*100:.4f}%")
    # Power at 2,000 dry st and exact two-sided MDB at 80% power
    norm = NormalDist()
    sd = sqrt(11_258_464)
    z = norm.inv_cdf(0.995)
    mdb_one_tail = sd * (z + norm.inv_cdf(0.80))
    pwr_at_mdb = norm.cdf(-z - mdb_one_tail / sd) + 1 - norm.cdf(z - mdb_one_tail / sd)
    pwr_2000 = norm.cdf(-z - 2000 / sd) + 1 - norm.cdf(z - 2000 / sd)
    print(
        f"WLS power: closure_sd={sd:.2f}, MDB_80={mdb_one_tail:.2f} dry st (exact 2-sided pwr={pwr_at_mdb:.6f}), "
        f"pwr(2000)={pwr_2000:.6f}"
    )


if __name__ == "__main__":
    audit_r2_lp_and_overflow_gap()
    audit_fa3_wash_day()
    audit_m2_promotion_gate()
    audit_t0_t1_blindness_and_loop()
    audit_wls_reconciliation()
    audit_sg_blend()
    audit_fermi_budget()
    audit_misc_b2_arithmetic()
