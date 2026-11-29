#!/usr/bin/env python3
"""Refuter-first numerical test of the Whiten-crusher-on-ClosedGrindingCircuit hypothesis.

Compares standard Whiten (1972) crusher matrix solution:
    x = f + B C x   =>   x = (I - B C)^(-1) f,   p = (I - C) x
against FrankenSim's ClosedGrindingCircuit triangular solver (crates/fs-material/src/comminution/circuit.rs @ 1db0c11699):
    x_mill = f_in + s * diag(r) * B * x_mill
    mill_discharge = B * x_mill
    overflow = (I - diag(r)) * B * x_mill

Run with: python3 -I deliverables/scripts/b1_whiten_circuit_test.py
"""
from __future__ import annotations
import math
from typing import List, Tuple


def mat_vec(M: List[List[float]], v: List[float]) -> List[float]:
    return [sum(M[i][j] * v[j] for j in range(len(v))) for i in range(len(M))]


def dense_solve(A: List[List[float]], b: List[float]) -> List[float]:
    """Gaussian elimination with partial pivoting (std-only)."""
    n = len(b)
    M = [row[:] + [b[i]] for i, row in enumerate(A)]
    for col in range(n):
        piv = max(range(col, n), key=lambda r: abs(M[r][col]))
        if abs(M[piv][col]) == 0.0:
            raise ValueError("Singular matrix")
        M[col], M[piv] = M[piv], M[col]
        for r in range(col + 1, n):
            factor = M[r][col] / M[col][col]
            for c in range(col, n + 1):
                M[r][c] -= factor * M[col][c]
    x = [0.0] * n
    for i in range(n - 1, -1, -1):
        x[i] = (M[i][n] - sum(M[i][j] * x[j] for j in range(i + 1, n))) / M[i][i]
    return x


def whiten_c(d: float, k1: float, k2: float, k3: float) -> float:
    if d < k1:
        return 0.0
    if d >= k2:
        return 1.0
    return 1.0 - ((k2 - d) / (k2 - k1)) ** k3


def whiten_direct(B: List[List[float]], C: List[float], f: List[float]) -> Tuple[List[float], List[float]]:
    """Direct dense solve of Whiten crusher: p = (I - C)(I - B C)^(-1) f."""
    n = len(f)
    I_minus_BC = [
        [(1.0 if i == j else 0.0) - B[i][j] * C[j] for j in range(n)]
        for i in range(n)
    ]
    x = dense_solve(I_minus_BC, f)
    p = [(1.0 - C[i]) * x[i] for i in range(n)]
    return x, p


def frankensim_circuit_triangular(
    B: List[List[float]], r: List[float], s: float, f_in: List[float]
) -> Tuple[List[float], List[float], List[float]]:
    """Exact replica of circuit.rs:244-292 (assuming classes ordered largest->smallest).

    Solves x = f_in + s * diag(r) * B * x using circuit.rs's escape formula:
        fragmented_i = sum_{k > i} B[k][i]  (= 1 - B[i][i] for conservative columns)
        q_i = 1 - r_i
        escape_i = s * (r_i * fragmented_i + q_i) + (1 - s)
    Returns (x_mill, mill_discharge = B*x_mill, overflow = (I - diag(r))*B*x_mill).
    """
    n = len(f_in)
    if sum(f_in) <= 0.0:
        raise ValueError("circuit.rs:210 refusal: circuit requires positive fresh dry-solids flow")
    purged = 1.0 - s
    x = [0.0] * n
    for i in range(n):
        ri = r[i]
        qi = 1.0 - ri
        fragmented = sum(B[k][i] for k in range(i + 1, n))
        escape = s * (ri * fragmented + qi) + purged
        incoming = sum(B[i][j] * x[j] for j in range(i))
        numerator = f_in[i] + s * ri * incoming
        if escape == 0.0 and numerator > 0.0:
            raise ValueError(f"circuit.rs:282 refusal: TrappedClass at index {i}")
        x[i] = 0.0 if numerator == 0.0 else numerator / escape
    discharge = mat_vec(B, x)
    overflow = [(1.0 - r[i]) * discharge[i] for i in range(n)]
    return x, discharge, overflow


def run_case(name: str, diameters_mm: List[float], B: List[List[float]], C: List[float], f: List[float]) -> None:
    print(f"\n--- Case: {name} ---")
    # Verify B column conservation & lower-triangularity
    n = len(f)
    for j in range(n):
        col_sum = sum(B[i][j] for i in range(n))
        assert abs(col_sum - 1.0) < 1e-12, f"Non-conservative column {j}: {col_sum}"
        for i in range(j):
            assert B[i][j] == 0.0, f"Upper triangular entry B[{i}][{j}] != 0"

    try:
        x_dir, p_dir = whiten_direct(B, C, f)
    except ValueError as e:
        print(f"Direct Whiten REFUSED (expected for trapped oversize): {e}")
        try:
            frankensim_circuit_triangular(B, C, 1.0, [C[i] * f[i] for i in range(n)])
            print("UNEXPECTED: Circuit accepted trapped oversize!")
        except ValueError as ce:
            print(f"Circuit ALSO REFUSED consistently: {ce}")
        return
    bypass = [(1.0 - C[i]) * f[i] for i in range(n)]
    cf = [C[i] * f[i] for i in range(n)]

    print(f"Feed f (tph):            {[round(v, 4) for v in f]}  sum={sum(f):.6f}")
    print(f"Whiten C(d):             {[round(v, 4) for v in C]}")
    print(f"Direct Whiten p (tph):   {[round(v, 6) for v in p_dir]}  sum={sum(p_dir):.6f}")
    print(f"Bypass (I-C)f (tph):     {[round(v, 6) for v in bypass]}  sum={sum(bypass):.6f}")

    # Test 1: Unmodified ClosedGrindingCircuit with f_in = C*f, r = C, s = 1
    try:
        x_prime, discharge, overflow = frankensim_circuit_triangular(B, C, 1.0, cf)
        p_raw_circuit = overflow
        p_with_bypass = [bypass[i] + overflow[i] for i in range(n)]
        err_raw = max(abs(p_raw_circuit[i] - p_dir[i]) for i in range(n))
        err_with_bypass = max(abs(p_with_bypass[i] - p_dir[i]) for i in range(n))
        x_prime_expected = [C[i] * x_dir[i] for i in range(n)]
        err_xprime = max(abs(x_prime[i] - x_prime_expected[i]) for i in range(n))
        print(f"Circuit x' vs C*x_dir max err:          {err_xprime:.3e}")
        print(f"Circuit raw overflow (MISSING bypass):  {[round(v, 6) for v in p_raw_circuit]}  sum={sum(p_raw_circuit):.6f}  max_err={err_raw:.3e}")
        print(f"Bypass + overflow vs Whiten direct err: {err_with_bypass:.3e}  sum={sum(p_with_bypass):.6f}")
    except ValueError as e:
        print(f"Circuit REFUSED: {e}")


def main() -> None:
    print("Whiten Crusher vs FrankenSim ClosedGrindingCircuit Refuter Test")

    # Case 1: 3-class limestone cone crusher (CSS = 25 mm -> K1=18 mm, K2=45 mm, K3=2.3)
    d3 = [60.0, 30.0, 10.0]
    C3 = [whiten_c(d, 18.0, 45.0, 2.3) for d in d3]
    # Strictly lower-triangular breakage for coarse classes; finest class is sink (B[2][2]=1)
    B3 = [
        [0.0, 0.0, 0.0],
        [0.65, 0.15, 0.0],
        [0.35, 0.85, 1.0],
    ]
    f3 = [120.0, 80.0, 50.0]  # 250 tph total; 50 tph < K1 bypasses directly
    run_case("3-class secondary cone crusher (strictly breaking top, B[1][1]=0.15)", d3, B3, C3, f3)

    # Case 2: 6-class secondary/tertiary cone crusher (CSS = 19 mm -> K1=14, K2=36, K3=2.3)
    d6 = [75.0, 50.0, 32.0, 19.0, 9.5, 4.75]
    C6 = [whiten_c(d, 14.0, 36.0, 2.3) for d in d6]
    B6 = [
        [0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
        [0.40, 0.05, 0.00, 0.00, 0.00, 0.00],
        [0.25, 0.40, 0.10, 0.00, 0.00, 0.00],
        [0.18, 0.28, 0.42, 0.12, 0.00, 0.00],
        [0.10, 0.16, 0.28, 0.48, 0.20, 0.00],
        [0.07, 0.11, 0.20, 0.40, 0.80, 1.00],
    ]
    f6 = [80.0, 100.0, 110.0, 60.0, 35.0, 15.0]  # 400 tph
    run_case("6-class limestone cone crusher (400 tph, mixed bypass + breakage)", d6, B6, C6, f6)

    # Case 3: Edge case — all feed finer than K1 (100% bypass, C*f = 0)
    f_fine = [0.0, 0.0, 200.0]
    run_case("Edge case: 100% bypass (all feed < K1 => C*f == 0)", d3, B3, C3, f_fine)

    # Case 4: Edge case — unbreakable coarse class (C[0]=1, B[0][0]=1) -> trapped
    B_trap = [
        [1.0, 0.0, 0.0],
        [0.0, 0.2, 0.0],
        [0.0, 0.8, 1.0],
    ]
    run_case("Edge case: unbreakable oversize (C[0]=1, B[0][0]=1 => physically trapped)", d3, B_trap, C3, f3)


if __name__ == "__main__":
    main()
