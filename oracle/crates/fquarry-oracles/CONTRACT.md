# fquarry-oracles Contract

> Dev-only oracle closure crate (`oracle/`, M0; ADR-SUB-02, §35.7, §36.4, `BD-021.15` / `fq-qe9`).

## Purpose

Runs pinned external and FrankenSciPy numerical oracles outside the `main` closure:
- **Part H (`H-RAYON`):** 50 frozen cases drawn from the 63-case `INT-NUM-001` pool run through pinned
  `fsci-* =0.5.1` (`3056a0dbf7649af593e1787547837eae1bd00edd`) at `RAYON_NUM_THREADS` = 1, 4, and 16
  (150 canonical JCS outputs + BLAKE3 digests), generating `h-rayon-roster.toml` and Part H exchange
  reports for `fquarry-verify::known_answers::int_num`.
- **Part L (HiGHS):** All 11 BD-021.05 campaign LP cases (`L-A..L-E`, overflow mutations `L-D0`,
  `L-D500`, `L-E0`, `L-E500`, and degenerate-dual one-sided perturbations `L-E+`, `L-E-`) solved with
  real HiGHS (`highs =2.4.0` / `highs-sys =1.16.0`), recording primal/dual residuals, complementarity
  gap (`<= 1e-7`, G-PLANT-2), and degenerate dual interval compliance (`[0, 1950]` on `L-E`).
- **Parts Z–Q (SciPy):** All 52 SciPy-checked cases (`Z 8`, `T 7`, `S 10`, `R 3`, `C 15`, `Q 9`;
  `int-r-00` stays owned-only) executed against live `python3` + `scipy` where installed, or refused
  pre-dispatch with `FQUARRY-REF-531` (exit 4) when unavailable (never substituting a value). Python runs
  isolated (`-I`), so a user's own packages never replace the installed `scipy` and `numpy`.

## Isolation & Boundary Rules

- Lives exclusively in the isolated `oracle/` Cargo workspace with its own `oracle/Cargo.lock` and
  `oracle/rust-toolchain.toml` (`nightly-2026-08-31` for `fsci-*` `portable_simd`, ADR-SUB-03).
- Shares **only** `fquarry-wire` across closures (`xtask/src/scope.rs`, `INV-SUB-1`). Never links
  `fquarry-core`, `fquarry-verify`, or any producer kernel; oracle results are exchanged via
  canonical JSON/TOML artifacts consumed by `fquarry-verify::known_answers::int_num`.
- `#![forbid(unsafe_code)]`; floats are permitted here because oracle evaluation is this crate's job.
- Emits `PassSelfVerified` / oracle evidence only; never emits verifier `Pass` verdicts.
