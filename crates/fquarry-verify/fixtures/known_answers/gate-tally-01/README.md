# `GATE-TALLY-01` M0 Known-Answer Fixtures (`BD-021.06` / `fq-caz`)

All thirteen fixtures in this directory are **synthetic** (`synthetic = true`, `world = "Sim"`)
and consume zero public or tenant data bytes. Every expected value is independently derived from
the plan's exact arithmetic (`COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §§17.1–17.8,
`B2_refuters.py`, `x5_b2_audit.py` §§5 & 8, `R3_cod_3_on_P3A-P6B.md` R3-cod_3-02, `ADR-TALLY-01..04`,
`ADJ-X5-3`, `ADJ-X8-1`, `ADJ-E1-07`, `ADJ-E1-10`, `ADJ-E1-29`) without reusing candidate code
(`ADR-VERIFY-04`).

## Fixture Roster

| File | Case ID | Coverage |
|---|---|---|
| `tally-01.toml` | `TALLY-01` | R2 linear WLS replay (`99,600.3007 / 92,001.5036 / 7,598.7971` dry st, `chi2 = 125000/351827 = 0.355288`, `p = 0.551135`) |
| `tally-02.toml` | `TALLY-02` | Injected 12,000 dry st gross error (`chi2 = 4500000/351827 = 12.790377`, `p = 0.000348`, `MDB_80 = 11,467` dry st, `2.46%` power at `2,000` dry st) |
| `tally-03.toml` | `TALLY-03` | Rank-1 -> rank-2 Jacobian reference-row lift (`FQUARRY-REF-851`, exit `4` before lift; 12 nonzero `2x2` minors after `(1, 0)`) |
| `tally-04.toml` | `TALLY-04` | Wet-to-dry moisture covariance (`Var = 598,288`, `SD = 773.5` = `8.41x`, ticket adjustment `1.50 -> 100.99` = `67.2x`) + moisture-dropping foil |
| `tally-05.toml` | `TALLY-05` | Near-empty pile `I >= 0`: unconstrained (`-491.78`, `FQUARRY-REF-852` exit `6`) & clip-to-zero (`FQUARRY-REF-117` exit `3`) controls; constrained optimum `(19969000/401, 20370000/401, 0)`, objective `59204/90225 = 0.65618177`; `chi_bar^2 = 1/2 chi^2_1 + 1/2 chi^2_2` (`p = 0.569104`) + seeded Philox4x32-10 MC replication (`N = 20,000`, `4-sigma` binomial error band); exact promotion control (`FQUARRY-REF-117` exit `3` when unclosed) |
| `tally-06.toml` | `TALLY-06` | Shared-bias 2-SKU covariance (`rho = 2/3`): joint opposite-sign `chi2 = 49/4 = 12.250`, `p = 0.0022` (`FQUARRY-REF-852` exit `6`), plus block-diagonal (`49/12`, `p = 0.1298`) and same-sign (`49/20`, `p = 0.2938`) foils |
| `tally-07.toml` | `TALLY-07` | Unsupported residual posting & survey datum mismatch (`FQUARRY-REF-853`, exit `3`) |
| `tally-08.toml` | `TALLY-08` | Single 60/100 dry st reservation -> fulfil -> lost ack retry -> settle (`40` free, `1` durable custody event, `0` extra debits) |
| `tally-09.toml` | `TALLY-09` | Split `35 + 25` dry st partials under one `DomainEffectKey` & two `EffectTransitionKey`s (`25 -> 0` outstanding, `2` events, `40` free) |
| `tally-10.toml` | `TALLY-10` | Stale reservation (`FQUARRY-REF-302`, exit `6`), changed-payload reuse (`FQUARRY-REF-306`, exit `6`), unweighed internal leg typed absence (`A1`, scale action -> `FQUARRY-REF-201`, exit `3`), and categorical pre-audit guard (`FQUARRY-REF-850`, exit `6`) |
| `tally-11.toml` | `TALLY-11` | `KA-AGG-18` synthetic reclaim: 1 h (`50` cleared, `0` buried), 3 h (`50` cleared + `100` reclaimed = `150` dry + `6` water conserved), destination/hold mutations (`FQUARRY-REF-854`, exit `4`), segregation mutation (new lineage + §18 lot re-evaluation required) |
| `tally-12.toml` | `TALLY-12` | Clause 8 estimate vs attribution (`9,900` dry st, `Var = 125,000`, `SD = 353.55`, `z = -0.283`, controls (a)–(e), `alpha`-invariance) + `KAT-AGG-04` supported correction (`-940` st at `22000/1653` USD/st = `-$12,510.59`) |
| `tally-13.toml` | `TALLY-13` | Exact integer `CustodyMass` quanta under subdivision, reorder & replay; manufactured mass, negative stock, and unclosed balance refuse (`FQUARRY-REF-117`, exit `3`) |

## M0 vs M1 Scope Boundary

These fixtures cover **M0 exit** (`WP-10 / BD-021.06`) only. Production `fquarry-tally` types
(`BD-028`), M1 nonlinear WLS / `>= 200`-replicate coverage / dead-detector (`WP-13 / BD-029`),
and runtime reservation/fulfilment (`BD-035`) are M1 deliverables; this battery stays the
reference oracle for all of them.
