# `INT-NUM-001` M0 Verifier-Side Fixtures (`BD-021.15` / `fq-qe9`)

This directory holds the **53** frozen synthetic verifier-side known-answer fixtures for
`INT-NUM-001` M0 (outline items 2–6; plan §35.7, App. D.8, §41.3):

| Part | Fixtures | Count | Comparison Class |
|---|---|---:|---|
| **Z** | `int-z-01` .. `int-z-08` (`1 - 0.05^(1/n)` for `n = 3, 20, 59, 60, 72, 100, 299, 1000`) | 8 | Certified exact rational bracket (`20*(1-hi)^n < 1 < 20*(1-lo)^n`) |
| **T** | `int-t-01` .. `int-t-07` (`Bin(30, p)` upper tails + nested multinomial joint tail) | 7 | Exact reduced rational equality |
| **S** | `int-s-01` .. `int-s-10` (`P(X <= 1 | 100, p)`, two-panel squares, `(1-p)^144`) | 10 | Exact reduced rational equality |
| **R** | `int-r-00` (`alpha_i = 0.05/[i(i+1)]`, `sum_{i<=100} = 5/101`) + `int-r-01` .. `int-r-03` | 4 | Exact reduced rational equality |
| **C** | `int-c-01` .. `int-c-15` (`Bin(2000, .)` cutoffs `80/76/117/112`, pass probs, `KA-AGG-34` mix) | 15 | Exact integer (`4`) + Exact reduced rational equality (`11`) |
| **Q** | `int-q-01` .. `int-q-09` (BD-021.06 `chi2` df=1/df=2 p-values, `z_0.995`, `z_0.80`, power) | 9 | Certified exact rational bracket + BD-021.06 `tally` parity |
| **Total** | | **53** | Zero floating-point tokens in verifier code |

## Where the expected values come from

The reduced numerators and denominators were worked out in Python (`fractions.Fraction`, `math.comb`) and the other
figures with 70-digit `decimal.Decimal`. `../derive_stages.py oracle int-num-001` works all of them out again from the
fixtures' inputs, and the eleven linear programs of part L from those of GATE-PLANT-01. `stage.json` holds the digests
of the 230 answers of the whole battery. No value comes from the Rust code.

## Parts H and L, and SciPy

They need the pinned oracle builds, so they run in `oracle/crates/fquarry-oracles`, which the battery's case program
`crates/xtask/examples/int_num_case.rs` starts. `h-rayon-roster.toml` lists the 50 cases of part H with their digests at
1, 4 and 16 threads. Those digests, and the names of the three builds, are the only expected values that were recorded
from a program and not worked out: the digest covers every bit of a result, also the bits that no hand calculation
gives. The derivation checks the figure, and for all but the linear programs also that the digest is that of the
recorded value.

The reports of the recorded run are in `oracle/fixtures/int-num-001/`, and `tests/int_num_001_oracle_exchange.rs`
compares them with this module. The run was on x86_64 Linux; the runs on aarch64 macOS that bead `fq-qe9` asks for are
still missing.
