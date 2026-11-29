# Cross-Exam X5 — `agy_1` (Gemini) on B2 (`cod_1`: Deposit, Plant and Product State)

| Field | Value |
|---|---|
| Cross-exam | X5 · Phase 5 adversarial audit of `analyses/B2_deposit_plant_product_state.md` (author: Codex `cod_1`) |
| Attacker | `agy_1` (Gemini) · Session `RS-20261128-how-should-frankenaggregates-b` |
| Inputs audited | `analyses/B2_deposit_plant_product_state.md`, `deliverables/scripts/B2_refuters.py`, `intake/question_of_record.md`, `intake/MO-PASS-B1-B8.md`, `MOR_CASE.md` (incl. Verification Ledger), `planning/research/R2_mining_subsystems_to_aggregates_analogues.md`, `DR1`, passes `B1, B3–B8` |
| Pinned repos checked | `franken_mining@f3134cb2`, `frankensim@1db0c11699`, `frankenscipy@f16c708bc`, `asupersync@v0.7.0` & `22b64e628` (read-only `git show`/`git grep`; zero `cargo` runs) |
| Scripts executed | `python3 -I deliverables/scripts/B2_refuters.py`, `x5_b2_audit.py`, `b1_whiten_circuit_test.py`, `b4_known_answers.py` |
| Target beads | `bb-xbr` (H-B2-A), `bb-qje` (H-B2-B), `bb-44w` (H-B2-C), `bb-lh8` (H-B2-D), `bb-jhh` (H-B2-E) |

---

## 1. Executive Verdict

B2's core physical ontology (support-typed conserved parcels, non-additive spec refusals, and the exact R2 LP separation of `κ_p = $5.432039/dry st` vs `μ_p = $6.567961/dry st`) holds up. Six defects require **downgrading `H-B2-E`**, **resurrecting `H-B2-D` as M0–M1 co-primary**, and **amending all seven design slices**:

1. **† `H-B2-E` promotion trigger & M2 gate:** `0/72` misses across both FA-1 and FA-3 (`0/144` joint) gives **`23.52%` joint pass at 1% miss** (`48.59%` at `0.5%`), needing `≤ 0.155%` miss for 80% power. No promotion operator is specified, leaving T0 caught between an in-box blinding cliff (`CL` `59% → 122%`, flipping A `$3,065 → $2,131/h` below B `$2,750/h`) and worst-case arrival bounds that trigger T2 on **100% of days** where `I_0 < D` (`682.7 min` on 12 P-cores).
2. **† `H-B2-D` strawman downgrade:** §3.4 attacks committing from observed envelopes alone, ignoring D's refusal + measurement purchase on overlapping interventions. With B2's parcels and ordered sub-day windows, **D is what actually runs in M0–M1** (`Analog-Limestone-01`), aligning with B3–B6.
3. **⊞ Fermi CPU budget breaks `1.3×–25.9×`:** B2 assumes `32` workers on a shared macOS host with only **`12` P-cores + `24` E-cores** (`sysctl`, `E011`). Paired 60-day runs take **`38.8 min`** (12 P-cores), **`160.7 min`** (`8w`, `12h/15s` T2), **`233.1 min`** (`FA-2`, 6 sites), and **`776.9 min`** (`FA-4`, 20 sites).
4. **✂ Dead-code overflow & solver/milestone clash:** R2 A–C all have `w_j = 0` (`Δ = $0` for `d = 0` or `500`). `fsci-opt::linprog` drags `#![feature(portable_simd)]` + `rayon` into `main/` at M0; B1 instead lifts primal-infeasible `fmine-lp` PDLP (`ε = 1e-4`); B2 gates M2 on FA-3 wash deferred to M3 by B5.
5. **✂ WLS moisture, negativity & cap collision:** Wet→dry conversion (`σ_w = 0.8 pp`) inflates `σ(S_dry)` **`8.41×`** (`92 → 773.5 dry st`); `fmine-numerics::nonlinear` already exists and was missed; near-empty piles yield `-491.78 dry st` (`p = 0.58`); under shared bias (`ρ = 2/3`), B5's block-diagonal WLS passes (`χ² = 4.08, p = 0.13`) where true joint WLS rejects (`χ² = 12.25, p = 0.0022`).
6. **Locators & domain physics:** Two dead FHWA `HTTP 200 SERVER ERROR` URLs cited as `FACT` (L285); `gross_error.rs` omitted (L94); `G_sb,SSD` numerator misstated as `dry mass` (L271); VSI in-bin shaping broken by "last size-changing stage" (L190); FA-3 water unclosed (`+52.4 m³/h`); missing PPV (`30 CFR 816.67`), segregation variance, `(wet_st, dry_st)` handoff, portable `OperationEpisode`s, and B8's `normal_capacity_hours`/`stripping_phase_tag`.

---

## 2. Locator Audit (18 B2 FACT Claims)

| # | B2 Locator & Claim | Primary Anchor / Command | Outcome | Finding |
|---|---|---|---|---|
| 1 | L72: `fmine-plant` 5 unit kinds, element parser, gaps | `git -C franken_mining show f3134cb2:crates/fmine-plant/{src/flowsheet.rs,CONTRACT.md}` (`61–69,787–796`; `158–166`) | **VERIFIED** | `UnitKind` = `{Mill, Classifier, Separator, Mixer, Storage}` (`:63–69`); 1–2 byte element check (`:787–796`); `CONTRACT.md:158–165` lists process prediction, error calibration, full P754 as remaining. |
| 2 | L72: FrankenSim `circuit.rs` triangular solve, purge, trapped class; `source.rs` ball-mill Wi | `git -C frankensim show 1db0c11699:crates/fs-material/src/comminution/{circuit.rs,source.rs}` (`1–20,193–205`; `28–35,143`) | **VERIFIED** | Exact code match. **Seam note:** B1's `b1_whiten_circuit_test.py` (reproduced) already falsified drop-in Whiten reuse (`21.3–28.3%` missing bypass `(I-C)f`, Rosin-Rammler lock, zero-`Cf` refusal). |
| 3 | L94: `fmine-numerics/src/reconciliation.rs:28–29,294–306` 128/64 caps; `MP:3975–4004,4081–4087` | `git -C franken_mining show f3134cb2:crates/fmine-numerics/src/reconciliation.rs` & `MP` | **VERIFIED** | `MAX_OBSERVATIONS = 128`, `MAX_CONSTRAINTS = 64` (`:28–29`), checked in `reconcile_linear` (`:294–306`). MP matches extensive balance, no-plug rule, `FMINE-REF-104`. |
| 4 | L94: `stockpile.rs:17–47` AND gross-error `(lines 270–297 and 418–438)` | `git -C franken_mining show f3134cb2:crates/fmine-recon/src/{stockpile.rs,gross_error.rs}` | **WRONG (locator)** | `stockpile.rs:17–47` verified (`GRAMS_PER_TROY_OZ`, `48` periods, `[dry_tonnes, contained_metal]`, `VolumetricSurvey`). **Wrong:** filename `gross_error.rs` omitted; in `stockpile.rs`, `270–297` is inflow covariance and `418–438` is `kalman_update_scalar`. In `gross_error.rs`, `270–297` (`evaluate_gross_errors`) refuses `m == 0` (`:279–285`), whereas `418–438` (`analyze_bias_power`) does not check `m == 0` there. |
| 5 | L254: `fs-tribo/src/lib.rs:1978–1991` Archard caller coefficient | `git -C frankensim show 1db0c11699:crates/fs-tribo/src/lib.rs:1975–1998` | **VERIFIED** | `ArchardLaw` (`:1978–1983`) and `LocalArchardSample` (`:1987–1993`) take caller `wear_coefficient` with "no calibration claim." |
| 6 | L290–295: `fmine-claim/src/lib.rs:45–69,236–272`; `MP:673–726,1507,1714,1768` | `git -C franken_mining show f3134cb2:crates/fmine-claim/src/lib.rs` & `MP` | **VERIFIED** | `SpatialSupport` (`:45–58`), `AdditivityClass` (`:60–69`), `Claim<T>` (`:236–268`) uses `metric_key: String` and has zero `QuadTemporalStamp`. MP lines match. |
| 7 | L402–403: `fsci-opt/src/linprog.rs:208–216` dense arrays | `git -C frankenscipy show f16c708bc:crates/fsci-opt/{src/linprog.rs,Cargo.toml}` | **VERIFIED (hidden dep)** | Takes `a_ub: &[Vec<f64>]`, `a_eq: &[Vec<f64>]` (`:208–216`). **Omitted:** `fsci-opt → fsci-sparse → fsci-linalg` pulls `#![feature(portable_simd)]` and `rayon = "1.12.0"` into `main/` at M0. |
| 8 | L186: `DR1:81–93` 7-layer reserve bridge | `nl -ba deep-research-results-chatgpt.md \| sed -n '81,93p'` | **VERIFIED** | Exact 7 layers (`DR1:85`) and rights stack (`DR1:93`). |
| 9 | L90–92: R2 WLS (`R2:594–606`) + power (`11,467 dry st`, `2.46%`) | `R2:594–606`; `B2_refuters.py` & `x5_b2_audit.py` | **WRONG (basis); math VERIFIED** | Arithmetic exact (`99,600.3007 / 92,001.5036 / 7,598.7971`, `χ² = 0.355288`, `p = 0.551135`, injected `12.790377`, `MDB_80 = 11,466.79`, `pwr = 2.4622%`). **Wrong:** `R2:594–606` states `st` (scales weigh wet); B2 silently relabels `dry st` with independent `σ = 92`, dropping moisture covariance (§3.4). |
| 10 | L98–108: R2 §2.17 LP (`$0 / $1,763.592233 / $2,850` per h) & `κ_p` vs `μ_p` | `R2:856–880`; `x5_b2_audit.py` | **VERIFIED** | Exact rational primal, duals, ±1 sensitivities match. B2 rightly separates `κ_p = $5.432039` (cap dual) from `μ_p = $6.567961` (supply dual), fixing `R2:878`. |
| 11 | L112–119: FA-3 wash day (`$4,704` / `$4,222.50`, `1.125 h` idle) | `x5_b2_audit.py` §2 | **VERIFIED (incomplete)** | Exact LP optima reproduce. B2 omits FA-3 duals (`π_H = $428 → $0/h`, `π_water = $3.20 → $6.7667/m³`, `π_pond = $0 → $17.8333/dry st`) and leaves water unclosed (§3.3). |
| 12 | L56: Metso CSH5 pp. `4-14` & `6-14` (4–16 mm granite `29.3%`) | `curl` + `pdftotext` `metso_handbook_fifth_ed.pdf` (200, 10.1 MB) | **VERIFIED** | Moisture factor `L` on p. 4-14; 4–16 mm granite origin & `29.3%` flakiness table verbatim on p. `6-14` (`-80 t/h` for 100% tertiary cone). |
| 13 | L64: Whiten 1972 PDF pp. 1–2 surge bins & transients | `curl` + `pdftotext` `317-Whiten.pdf` (200, 1.84 MB) | **VERIFIED** | P. 1 verbatim: two 100-ton surge bins meant the plant could run "for an hour or more under conditions significantly different from steady state." |
| 14 | L208–212: Tosun et al. 2014 & Ouchterlony 2005 | `curl` `journals.pan.pl/Content/93552?format_id=1` (200) & Sage URL (403) | **VERIFIED (Tosun); UNVERIFIABLE (Ouchterlony)** | Tosun PDF p. 477 verifies Kuz-Ram calibration (`0.06 → 0.0383`) & WipFrag fines limits. Sage blocked (HTTP 403, `[U]`). |
| 15 | L280–285: ASTM C136→C117; FHWA aggregate tests & ASR | `curl` ASTM (200) & both FHWA URLs (`05037/05a.cfm`, `06133/003.cfm`) | **VERIFIED (ASTM); WRONG (both FHWA dead)** | ASTM C136 cites C117 for `<75 µm` washed fines. **Both FHWA URLs return HTTP 200 `<title>SERVER ERROR \| Federal Highway Administration</title>` (12,998 B error shell)**, cited as `FACT`. |
| 16 | L283, L506–512: WSDOT `ss.pdf` §9-03.8(1) & `PS-B-344` | `curl` + `pdftotext` `ss.pdf` (200, 22.6 MB) & `ASAReport.cfm?prefix=B&pit_no=344` (200) | **VERIFIED** | §9-03.8(1): LA 30% max, Deg 30/20 min, plus `Sand Equivalent 45 min` (unreported on `PS-B-344`). `PS-B-344`: `LA 12`, `Deg 81`, HMA Wearing Course approved, Riprap expired `08/20/2026`, ASR `0.52` (14d) / `0.034` (1-yr). |
| 17 | L319–320, L516: NIST H44 & SCDOT QPL 2 | `curl` NIST H44 (200) & `2%20QPL.pdf` (200, 235 KB) | **VERIFIED** | NIST H44 lists `2.20 Scales` & `2.21 Belt-Conveyor Scale Systems`. SCDOT QPL 2 (2026-09-30) lists LA (B, C), absorption, 3 SGs, 5-cycle soundness (3 cuts), Sand Equiv. |
| 18 | L56, L228, L245, L329: Karra, Plitt, MDPI cone, 3DEP, Asbjörnsson | `curl` each URL | **VERIFIED (Asbjörnsson); UNVERIFIABLE (4 blocked: 403)** | Chalmers page verifies Asbjörnsson 2015. OneMine (Karra/Plitt), MDPI `11/11/1256`, and USGS 3DEP returned HTTP 403 (`[U]` beyond MOR_CASE ledger). |

*(Secondary B2 arithmetic verified in `x5_b2_audit.py` §8: L325–326 `1.5%/5%` SD → `5.2202%` 1st-order / `5.2207%` exact; L407–410 cost fixture `$2,360/d = $0.59/dry st`, `2.5263 ≈ 2.53 kWh/sale`; L475 coverage `[170,190]/200` → `0.986963` @ `0.90`, `0.043022` @ `0.80`.)*

---

## 3. Attacks on SURVIVE Verdicts and Recommended Design Elements

### 3.1 † Theory-Kill / ✂ Exclusion-Test on `H-B2-E` (`bb-jhh`): Cheaper-Tier Blindness & M2 Zero-Miss Self-Sabotage

B2's sole SURVIVE hypothesis (`H-B2-E`, §5 L137, §6.6–6.7) pairs an automatic T0→T1→T2 promotion trigger with an M2 gate requiring **zero unflagged reversals in 72 independent stress episodes in each of FA-1 and FA-3** while keeping T2 ≤ 5% (L460, L476). Three formal failures break it (`x5_b2_audit.py` §§3–4):

1. **M2 zero-miss gate self-sabotage (`0/72 × 2 = 0/144`, B2 L476):**
   B2 reports only the per-archetype pass rate (`48.50%` at `1%` miss), yet L127/L476 abandon E on **one** miss across FA-1 and FA-3 (`144` stress episodes total):

   | True stress `p_miss` | B2 `0/72` single | B2 joint (`0/144`) | Alt `≤ 1/100` single | Alt joint |
   |---:|---:|---:|---:|---:|
   | `0.10%` | `93.05%` | `86.58%` | `99.54%` | `99.07%` |
   | `0.50%` | `69.70%` | **`48.59%`** *(coin flip)* | `91.02%` | **`82.84%`** |
   | `1.00%` | `48.50%` | **`23.52%`** *(76.5% false kill)* | `73.58%` | `54.13%` |
   | `5.00%` | `2.49%` | `0.06%` | `3.71%` | `0.14%` |

   Achieving 80% joint power requires true stress-case miss rate **`≤ 0.155%`**. A `99.5%`-accurate trigger fails more than half the time (`51.4%`), forcing defensive over-promotion to T2 that blows the CPU ceiling.

2. **Refuter A — T0→T1 nonlinear circulating-load cliff (`x5_b2_audit.py` §4):**
   Consider a closed-circuit secondary cone crusher (`C_A = [0.65, 0.25, 0.05, 0]`, `680 tph` cavity cap, `400 tph` max fresh feed) vs open-circuit setting B (`$2,750/h` flat). Inside T0's `[2%, 4%]` moisture regime box:
   - Logged `m = 2.0%` (`E_57 = 0.90`): `CL = 59.1%`, fresh = `400.0 tph`, **`val_A = $3,065.33/h > $2,750/h`** (A wins).
   - Logged `m = 3.0%` (`E_57 = 0.78`): `CL = 68.1%`, fresh = `400.0 tph`, **`val_A = $3,027.84/h > $2,750/h`** (flat slope `-$37.5/h` per `1%` moisture).
   - In-box `m = 3.8%` near-mesh blinding (`E_57 = 0.35`): **`CL` jumps to `122.1%`**, hitting the `680 tph` cavity ceiling, derating fresh feed to **`306.2 tph`**, and crashing **`val_A = $2,130.58/h < $2,750/h`** (full rank flip).
   Linear/box T0 interpolation extrapolates `$2,998/h` (`+$248/h` margin), **never promotes**, and misses the reversal.

3. **Refuter B — T0→T2 arrival-order paradox (`x5_b2_audit.py` §4):**
   On an `8 h` FA-1 day (`4,000 dry st` produced at `500 st/h`, `4,000 dry st` demand, opening live pile `I_0 = 1,200 st = 30%` of daily demand — far larger than Whiten's `12 min` surge bins), uniform arrivals keep `min_stock = +1,200 st`, a standard 70%-morning wave stocks out (`-100 st`), and worst-case arrival permutation (`-2,800 st`) fails on **100% of active days where `I_0 < D`**. Checking worst-case intermediate bounds forces 100% T2 (`682.7 min` on 12 P-cores); assuming uniform arrivals misses morning waves and trips `0/72`. B2 defines **no formal promotion operator** (e.g., parameterized burst-envelope `[α_peak, t_peak]` + circulating-load headroom margin) resolving this dilemma.

### 3.2 ⊞ Scale-Check on §6.6 Fermi CPU Budget & Multi-Site Reality

B2's `14.6 min` paired wall time (`x5_b2_audit.py` §7) assumes `32` dedicated workers, `1` site, `8 h / 30 s` T2, and `5%` T2 mix. Reality on the reference macOS workstation (`sysctl`: `12` P-cores + `24` E-cores shared across concurrent sessions, `E011`) and multi-site flagships:

| Scenario (`4,096` worlds × `60` days, paired) | Workers | Sites | T2 mix / mult | CPU s/d | Paired wall | vs 30-min cap |
|---|---:|---:|---|---:|---:|---|
| B2 baseline (L457–461) | `32` | `1` | `5%` / `8 h, 30 s` (`1×`) | `0.057` | `14.6 min` | Fits |
| Reference Mac P-cores | `12` | `1` | `5%` / `1×` | `0.057` | **`38.8 min`** | **1.3× over** |
| Shared load + B7 `12 h` day + L441 `15 s` check | `8` | `1` | `5%` / `3×` | `0.157` | **`160.7 min`** | **5.4× over** |
| Worst-case arrival triggers `100%` T2 | `12` | `1` | `100%` / `1×` | `1.000` | **`682.7 min`** | **22.8× over** |
| `FA-2` regional network (5 quarries + 1 yard) | `12` | `6` | `5%` / `1×` | `0.341` | **`233.1 min`** | **7.8× over** |
| `FA-4` small company (20 sites; majors 208–736) | `12` | `20` | `5%` / `1×` | `1.138` | **`776.9 min`** | **25.9× over** |

Additionally, B2's `0.8–2.8 ms/day` T0 LP allowance (L453) collides with `fsci-opt::linprog` (dense `&[Vec<f64>]`, no presolve, tested to `50` vars `E572`): B2 §6.5's multi-window LP (`30` SKUs × `4` flow vars + `6` settings = `126` cols/window) hits `504 cols × ~250 rows` at `K = 4` windows and `3,780 cols × 1,860 rows` (`56 MiB` dense, seconds/solve) over a `30`-day horizon. Meanwhile, B1's `fmine-lp` PDLP disclaims primal feasibility (`CONTRACT.md:269`) and defaults to `ε = 1e-4`, failing B2's M0 `≤ 10⁻⁷` residual gate (L473).

### 3.3 ✂ Exclusion-Test on §3.7 / §3.8 / §6.5: Dead-Code Overflow Gate, Degeneracy, Lot Indexing & FA-3 Water Balance

1. **Dead-code overflow in M0 LP gate (`x5_b2_audit.py` §1):** All three R2 cases (`A, B, C`) have `overflow_st = [0, 0, 0, 0]`. Setting `d = (0,0,0,0)` OR `d = (500,500,500,500)` yields **`Δobjective = $0.00`** across all three cases — an implementation that omits `w_j`, zeroes disposal, or forbids `μ_j < 0` passes M0 100%. Two required M0 additions on R2's exact parameters:
   - **Case D (`K_base = 50,000`):** `105,097.09 dry st` base overflow, **`μ_base = -$1.00/dry st`**, `κ_base = $5.00/dry st`, `π_H = $1,712.621359/h`, `κ_prem = $3.186893/dry st` (`d=0` shifts obj `+$105,097.09`).
   - **Case E (`K_prem = 400,000, K_sand = 50,000`):** `100,000 dry st` sand overflow (`μ_sand = -$2.00/dry st`, `κ_sand = $12.00/dry st`) AND **primal degeneracy** at `h = (2000, 0)` splitting directional plant-hour duals: **`π_H⁺ = $0.00/h ≠ π_H⁻ = $1,950.00/h`** (testing L396's directional-range rule, untested in `B2_refuters.py`).
2. **Product-indexed `I_{j,k}` vs shared physical lot (L383 vs L34/L384):** L383 indexes stock 1-to-1 by SKU `j`, which cannot model one `#57` physical pile `l` qualifying for both `DOT_57` and `Comm_57` without double-selling or pre-splitting. Replace with lot inventory `I_{l,k}` plus bipartite allocation variables `q_{l→j,k} ≥ 0` (`Σ_j q_{l→j,k} ≤ available(l, k)`, `sales_{j,k} = Σ_{l ∈ elig(j)} q_{l→j,k}`).
3. **FA-3 wash day (§3.8 L112–119) omits duals & violates water conservation (`x5_b2_audit.py` §2):** Exact FA-3 duals: Normal (`115`): **`π_H = $428/h, π_water = $3.20/m³, π_pond = $0/dry st`**; Post-rain (`85`): **`π_H = $0/h, π_water = $6.7667/m³ (203/30), π_pond = $17.8333/dry st (107/6)`**. Physically, at `6%` sand / `2%` stone moisture and `40%`-solids pond sludge, Selective (`15 dry st/h` fines) traps `23.88 m³/h` (`+21.12 m³/h` unaccounted vs `45`), while Recovery (`10 dry st/h` fines) traps **less** (`17.56 m³/h`) yet consumes `70 m³/h` (`+52.44 m³/h` unaccounted — opposite physical sign to fines-sludge trapping, violating L241's water conservation rule).

### 3.4 ✂ Exclusion-Test on §3.6 / §6.4 WLS: Moisture Covariance, Nonlinear Module, Negativity & Cap Collision

1. **Moisture covariance & missed `nonlinear.rs` (`x5_b2_audit.py` §5):** Converting `96,000 wet st` NIST H44 truck tickets (`σ_scale = 0.1%`) at `w = 4.17%` with realistic `σ_w = 0.8 pp` inflates **`σ(S_dry)` `8.41×`** (`92 → 773.5 dry st`) and ticket adjustment **`67.2×`** (`1.50 → 100.99 dry st`). Because `M_dry = M_wet(1 - w)` and `V · ρ_dry` are bilinear, pre-multiplying into independent dry mass is invalid. `franken_mining@f3134cb2` already contains `fmine-numerics/src/reconciliation/nonlinear.rs` (Gauss-Newton nonlinear likelihood with linear extensive conservation) — B2 missed it entirely.
2. **Routine near-empty bins yield negative stocks passing `χ²` (`x5_b2_audit.py` §5):** With `I_0 = 1,000`, `P = 49,000 ± 1,000` (`-1σ`), `S = 50,800 ± 50`, survey `I_1 = 200 ± 1,500`, unconstrained WLS passes (`χ² = 0.3075, p = 0.5792`) yet outputs **`I_1_hat = -491.78 dry st`**. Punting routine empty bins to "active-bound investigations" (L345–346) creates chronic false alarms; M1 needs non-negativity-constrained WLS (`I ≥ 0`) with a calibrated `χ̄²` / Monte-Carlo boundary test.
3. **Neither B2's `128/64` cap nor B5's block-diagonal split works (`x5_b2_audit.py` §5):** Adding opening/closing surveys + water on 30 SKUs hits `150 > 128` observations in **one** period. Conversely, B5's per-SKU block-diagonal split fails whenever SKUs share a feed belt or scale/datum bias: on a 2-SKU fixture (`ρ = 2/3, |r| = 3,500, df = 2`), block-diagonal WLS gives **`χ² = 4.083 (p = 0.1298, PASS)`** while true joint WLS gives **`χ² = 12.250 (p = 0.0022, REJECT at α = 0.01)`**. Lift `128/64` directly to dynamic sparse/dense Cholesky on day 1.

### 3.5 ✂ / ⊘ Domain-Physics & Representation Gaps (§§6.1–6.3)

- **VSI in-bin cubicalization (L190, L229):** Rock-on-rock VSI shaping improves flakiness of `12.5–19 mm` stone **without moving it to a smaller size bin**; origin must track *last processing/conditioning stage*, not "last size-changing stage."
- **`G_sb,SSD` blend wording bug (L271; `x5_b2_audit.py` §6):** Dividing `dry mass` by bulk displacement always gives `G_sb,OD` (`2.6765`), never `G_sb,SSD` (`2.7246`, requiring `M_SSD`; OD-weighted harmonic gives wrong `2.7235`). Add ASTM D4791 `basis ∈ {mass, count}` to L270.
- **Omitted marching-order physics:** Blasting PPV/airblast/flyrock (`30 CFR 816.67`, `E607–E610`, `PPV = k(D/√W)^{-β}` `E217`) constrains charge per delay `W` and Kuz-Ram `Q` on metro-fringe benches; B5's PA DEP explosives distribution (`p25/p50/p75 = 0.517/0.650/0.924 lb/st`, `n = 139`) and overburden stripping (`KA-AGG-07`) are omitted; `PileLayer` lacks a deposition-method cone-segregation variance operator for loader reclaim.
- **24-bin P0 grid (L187):** `17` ASTM C136/C33 sieves (`100–0.075 mm`) + ROM classes + pan/overflow + Superpave/DOT cuts (`31.5, 16, 11.2, 6.3, 2.00, 0.850, 0.425 mm`) require `28–32` bins or an explicit monotone non-grid interpolation envelope.
- **Closed-circuit plant loop solver (`x5_b2_audit.py` §4):** B1 already falsified FrankenSim's `ClosedGrindingCircuit` as a Whiten drop-in (`21.3–28.3%` mass loss). Because Whiten `T = (I - C)(I - BC)^{-1}` is lower-triangular and screen return `R_s` is diagonal, the **entire fixed-coefficient closed crusher-screen loop `(I - R_s T) f_crusher = f_fresh` solves in one exact triangular pass** (`0.000e+00` err vs dense inverse), iterating only when `C` or `R_s` varies with circulating load.

### 3.6 Failed Attacks (Where B2 Stands Strong)

- **R2 §2.17 dual clarification (L108):** Attack failed; separating `κ_p = $5.432039` (cap), `μ_p = $6.567961` (supply balance), and `$12` (gross margin) is exact and corrects `R2:878`.
- **Non-additive specification blend rules (§6.3 L265–274):** Attack failed (barring the `G_sb,SSD` wording fix); refusing averages for LA/soundness/Micro-Deval/ASR and separating C117/C136 and source-vs-lot gates are solid.
- **WLS rank-1 bias non-identifiability & low-power refuter (§3.6):** Attack failed; 12 proportional monthly rows stay rank-1 and `2.46%` power / `11,467 dry st` MDB reproduce exactly.

---

## 4. Audit of KILL and DOWNGRADE Verdicts

| Bead / ID | B2 Verdict | X5 Audit | Decisive Reasoning |
|---|---|---|---|
| `bb-xbr` `H-B2-A` | KILL | **UPHOLD** | Wet/dry rank flip (`$960/$920` → `$840/$900`) and Metso/Karra mechanisms kill unconditioned site-wide yields; keep as within-regime baseline. |
| `bb-qje` `H-B2-B` | KILL | **UPHOLD** *(note conflation)* | Timing permutation (`80 vs 0` shipped) and Whiten p. 1 kill daily steady sufficiency. **Defect:** B2 bundled block geology with daily steady PBM and never empirically tested sub-bench/block geology (e.g., clay/chert seams). Keep M3 block-model gate independent. |
| `bb-44w` `H-B2-C` | KILL | **UPHOLD** | Uninstrumented split rank deficit + all-T2 cost (`682.7 min` on 12 P-cores) kill universal dynamic PBM; keep T2 as targeted stress oracle. |
| `bb-lh8` `H-B2-D` | DOWNGRADE | **RESURRECT (AMEND)** | **Downgraded on a strawman:** §3.4 attacks committing on observed envelopes alone, ignoring D's explicit refusal + evidence purchase when intervals overlap (`B-dry ∈ [$920, $1,000]` overlaps `A-dry = $960`, so D refuses and buys the cross-cell test). Paired with conserved parcels + ordered sub-day windows, **D is the coherent M0–M1 production posture** (`Analog-Limestone-01`), matching B3/B4/B5/B6. |
| `bb-jhh` `H-B2-E` | SURVIVE (amended) | **DOWNGRADE (AMEND)** | Retain conserved parcels + conditioned slates in M0–M1, but downgrade automatic T0→T1→T2 promotion to an M2–M3 conditional candidate pending a formal promotion operator, fixed stress gate (`≤ 1/100` or e-process), and realistic CPU budget. |

---

## 5. Cross-Pass Integration Seams (MO-X Step 5)

| Seam | Cross-Pass Conflict / Verification | Resolution |
|---|---|---|
| **1. Crate map** (B1 / B5 / B2 / B4) | B1 unlocks 12 crates at M0 (`fquarry-materials` M0); B5 phases `7 M0 + 5 M1 = 12` (`fquarry-sealer` crate, deferring `fquarry-materials` to M2); B2 defines 5 modules (`contract/material..campaign`); B4 adds `market::qualification`. Deferring `fquarry-materials` to M2 breaks B2's M0 quality gate and B1's M0 `aggdb` Tranche A1; 4 passes collide on qualification; B2's `campaign` needs `deposit+plant+inventory+market`. | Use B1's `fquarry-` prefix + B5's phased gate amended to **8 M0 crates** (`wire`, `core`, `contract` [hosting `Claim` + `ProductSpec`/`SourceQualification`], `ledger`, `runtime`, `sealer`, `verify`, `cli`) + `ingest/` (`mirror`, `ingest`), unlocking `tally`/`recon`, `plant` (`deposit`+`plant`+`campaign` over `fquarry-core` snapshot traits), `market`, and `gym` in M1 (`≤ 12` total). |
| **2. Toolchain** (`nightly-2026-08-31`) | Verified in primary repos: `asupersync v0.7.0` with `default-features = false` does **not** require nightly (`try_trait_v2` behind `nightly-outcome-try`, `portable_simd` behind `simd-intrinsics`). **Nightly is forced at M0 by `frankenscipy`:** `fsci-stats/src/lib.rs:1` directly, `fsci-opt → fsci-sparse → fsci-linalg/src/lib.rs:1`, and `fsci-interpolate → fsci-spatial/src/lib.rs:1` unconditionally declare `#![feature(portable_simd)]` (plus `fsci-sparse` pulls `rayon 1.12.0`), alongside pinned clippy/rustfmt. | Correct B1/B2: `fsci-opt::linprog` pulls nightly + `rayon` at M0. Either stay explicitly nightly-pinned (`nightly-2026-08-31`) with `RAYON_NUM_THREADS=1` (`H-RAYON`), or own a std-only revised-simplex kernel for M0–M1 site LPs (`≤ 200` rows) to keep `main/` stable-ready and `rayon`-free. |
| **3. Fidelity & Solver** (B2 / B1 / B5) | 3-way clash: (a) B1 already falsified FrankenSim `ClosedGrindingCircuit` (21–28% mass loss) while B2 leaves it open; (b) B2 requires `≤ 10⁻⁷` LP residual via dense `fsci-opt` while B1 lifts primal-infeasible `fmine-lp` PDLP (`ε = 1e-4`); (c) B2 gates M2 on `FA-3` wash episodes that B5 defers to M3. | **M0–M1:** conserved parcels + `H-B2-D` conditioned slates + exact small-LP (`≤ 10⁻⁷`) on `Analog-Limestone-01`; **M2:** owned `WhitenCrusherSolver` + triangular closed-loop solve + Karra screen on `FA-1` (FA-1 gate only); **M3:** `FA-3` wash/pond T2 + polished sparse LP + FA-3 gate. |
| **4. Identity** (B2 / B4 / B6) | B2's `SiteState`/`MaterialParcel` omit B6's `OperationEpisode` (24.4% Stone / 49.2% S&G portable plants `E721`), `SiteRevision`/`LinkGrade`, and B4's `LegalEntity`/`TerminalNode` ownership. | Bind `MaterialParcel` to `(SiteId, LegalEntityId, CustodyNodeId, OperationEpisodeId, LotId)` and `ApprovalRevisionId`. |
| **5. Authority** (B2 / B3 / B7) | B2's quality holds, `ReconciliationConflict`, and `DECISION_INDETERMINATE` risk creating a parallel hold store or leaking truth-tier selection across B3's sealer. | Route B2 holds/conflicts into B7's single durable `Hold`/`ObligationCase` cell; hide truth-tier selection behind B3's OS-isolated `fquarry-sealer`. |
| **6. Money** (B2 → B4 → B8) | B2 exports `dry st`, but tickets, invoices, haulage, and MN/OH severance taxes settle on **`as_weighed_wet_st`** (`yd³`). B2 also omits `normal_capacity_hours` (B8 `KAT-03`), `stripping_phase_tag` (B8 `KAT-05`), and lot cost genealogy (B8 `KAT-11/12`). | Emit one `CustodyTransferEvent` carrying paired `(as_weighed_wet_st, moisture_claim, reconciled_dry_st, lot_id, origin_entity_id, stripping_phase_tag)` plus `(normal_capacity_hours, actual_hours)`; feed B8/B3 terminal NRV/excess marks into B2's LP. |
| **7. Forecast & Power** (B3 / B5 on B2) | B3 leads with USGS 85 cells + WPU1321 (`N ≥ 8` validity); B5 elevates DOT lettings `RL-AGG-04` (`Contract` installed-bid measurand, `N = 12` validity) because macro lanes need 5–70 yr anytime-valid. | Tag `ContractInstalledBid` vs `FobQuarryPrice` (`NL-AGG-1`) in B2's `Claim` measurand registry so installed DOT bids never enter quarry LP prices; fix B2's `0/72 × 2` gate power. |
| **8. Empirical reproductions** | Independently reproduced (`python3 -I`): **B2 LP duals** `$0 / $1,763.592233 / $2,850` per h (`x5_b2_audit.py`); **B1 Whiten mass error** `28.3%` / `21.3%` + `2.84e-14` internal match (`b1_whiten_circuit_test.py`); **B4 FA-1 ceilings** `$240k / $600k / $360k` (`b4_known_answers.py`). *(B5 PA DEP `6.8×` & `85` USGS cells checked in B3/B5 audits.)* | Pin R2 Cases A–C **plus X5 Cases D–E** (overflow & primal degeneracy) and B1 Whiten bypass/trapped fixtures in M0 `known_answers.toml`. |

---

## 6. Disposition Table

| ID | Target Verdict | X5 Disposition | Decisive Evidence | What the Plan Should Do |
|---|---|---|---|---|
| `H-B2-A` (`bb-xbr`) | KILL | **UPHOLD** | Wet/dry rank flip (`$960/$920` → `$840/$900`), Metso CSH5 pp. 4-14/6-14. | Retain only as fixed-regime control baseline. |
| `H-B2-B` (`bb-qje`) | KILL | **UPHOLD** | Timing permutation (`80 vs 0` shipped), Whiten p. 1. Block geology was conflated and untested. | Keep daily steady killed; evaluate block-vs-bench geology independently at M3. |
| `H-B2-C` (`bb-44w`) | KILL | **UPHOLD** | Internal recycle/split rank-1 deficit; all-T2 takes `682.7 min` on 12 P-cores. | Keep dynamic T2 strictly as targeted stress oracle / shadow replay. |
| `H-B2-D` (`bb-lh8`) | DOWNGRADE | **RESURRECT** | B2 §3.4 attacked a strawman omitting D's refusal + evidence-purchase rule; D passes §3.4 and fits M0–M1 `Analog-Limestone-01`. | Adopt `H-B2-D` + conserved parcels + ordered sub-day windows as **M0–M1 co-primary posture**. |
| `H-B2-E` (`bb-jhh`) | SURVIVE (amended) | **DOWNGRADE** | Missing promotion operator (`CL` blinding cliff `$3,065 → $2,131/h`; worst-case arrival forces 100% T2); `0/72 × 2` has `23.5%` joint pass at 1% miss. | Keep parcels + conditioned slates in M0–M1; defer T0→T1→T2 automatic promotion to M2–M3 pending explicit bound operator + `≤ 1/100` (or e-process) gate. |
| `DES-B2-1` (§6.1 Modules/State) | Recommended | **AMEND** | Missing B6 `OperationEpisode` (24%/49% portable), B4 `LegalEntity`/`TerminalNode`, B8 `normal_capacity_hours`/`stripping_phase_tag`; 4-way qualification collision. | Bind parcel/site state to B4/B6/B8 IDs; centralize `SourceQualification`/`ProductSpec` in M0 `fquarry-contract`; align with 8→12 phased crates. |
| `DES-B2-2` (§6.2 Plant/Shape) | Recommended | **AMEND** | B1 falsified FrankenSim `ClosedGrindingCircuit` (21–28% mass loss); fixed loop solves triangularly; VSI shapes in-bin; PPV (`30 CFR 816.67`) & PA explosives (`0.65 lb/st`) omitted; 24 bins tight for Superpave. | Own `WhitenCrusherSolver` + triangular closed-loop solver; track last *processing* stage for shape; add PPV/setback + PA explosives prior; use `28–32` bins or monotone non-grid bounds. |
| `DES-B2-3` (§6.3 Claims/Blends) | Recommended | **AMEND** | Non-additive refusals verified; `G_sb,SSD` wording divides `dry mass` instead of `M_SSD` (`-0.00119` err); both FHWA URLs dead `SERVER ERROR`; missing pile segregation variance. | Fix `G_sb,SSD` numerator to `M_SSD`; add D4791 `{mass, count}`; replace dead FHWA URLs; add deposition-method segregation variance on `PileLayer`. |
| `DES-B2-4` (§6.4 WLS Recon) | Recommended | **AMEND** | Wet→dry `σ_w = 0.8 pp` inflates `σ(S_dry)` `8.41×`; `fmine-numerics::nonlinear` exists; empty pile yields `-491.78 dry st` (`p = 0.58`); `128/64` breaks FA-1 while block-diagonal fails shared-bias `χ²` (`4.08` vs `12.25`). | Reconcile raw wet/moisture/volume/density via Jacobian/nonlinear WLS; lift `128/64` caps directly; add `I ≥ 0` constrained WLS + boundary test; emit paired `(wet_st, dry_st)`. |
| `DES-B2-5` (§6.5 LP & FA-3) | Recommended | **AMEND** | R2 A–C never trigger `d_j`/`w_j` (`Δ = $0`); `I_{j,k}` breaks shared lot→multi-SKU; `fsci-opt` pulls nightly+`rayon` & scales poorly (`K = 30`) while `fmine-lp` is primal-infeasible; FA-3 omits duals & water closure (`+52.4 m³/h`). | Add Cases D (`μ_base = -$1`) & E (degenerate `π_H⁺ = $0 ≠ π_H⁻ = $1,950`) to M0; index stock by lot `l` with `q_{l→j,k}`; close FA-3 water balance; resolve M0–M1 exact LP vs M2 polished sparse LP. |
| `DES-B2-6` (§6.6 Tiers/Fermi) | Recommended | **AMEND** | `32` workers false on `12P+24E` shared Mac (`38.8–160.7 min` single-site; `233–777 min` multi-site); promotion operator missing. | Re-baseline on `8–12` P-cores; confine T2 to single-site `Dispatch`/`Campaign`; align `FA-1` (M2) / `FA-3` (M3) with B5; add M1 microbenchmark gate. |
| `DES-B2-7` (§6.7 Gates) | Recommended | **AMEND** | `0/72 × 2` gate kills `99%`-accurate rule `76.5%` of the time (`51.4%` at `99.5%`); M2 bundles M3 `FA-3`. | Replace `0/72 × 2` with `≤ 1/100` per archetype (`82.8%` joint power at `0.5%` miss, `0.14%` joint false-pass at `5%`) or e-process; gate `FA-1` at M2 and `FA-3` at M3. |

---

## 7. Decisive Premises for the Adjudicator (7 Cheap Checks)

1. **Run `python3 -I deliverables/scripts/x5_b2_audit.py` (< 1 s):** Confirm (a) R2 A–C give `Δ = $0` for `d = 0` and `500`, (b) Case E splits `π_H⁺ = $0 ≠ π_H⁻ = $1,950/h`, (c) `0/72 × 2` gives `23.52%` joint pass at `1%` miss (`48.59%` at `0.5%`), (d) in-box blinding flips A (`$3,065 → $2,131/h`), and (e) shared-bias block-diagonal WLS misses `p = 0.0022`.
2. **Verify dead FHWA URLs & `gross_error.rs` locator:** `curl -sSL https://www.fhwa.dot.gov/engineering/geotech/pubs/05037/05a.cfm | grep -i '<title>'` (`SERVER ERROR`) and `git -C ../franken_mining show f3134cb2:crates/fmine-recon/src/stockpile.rs | sed -n '270,297p'` (inflow covariance, not gross-error).
3. **Verify M0 nightly trigger:** `git -C ../frankenscipy grep '#!\[feature' f16c708bc -- crates/fsci-{linalg,spatial,stats}/` & `fsci-opt/Cargo.toml` vs `asupersync v0.7.0:src/lib.rs` (confirms `fsci-opt`/`fsci-stats`, not `asupersync` defaults-off, force `portable_simd` + `rayon`).
4. **Adjudicate M0–M1 posture & `FA-3` phasing:** Ratify `H-B2-D` + parcels + ordered windows for M0–M1; defer T0→T1→T2 promotion to M2 (`FA-1`) / M3 (`FA-3`) matching B5.
5. **Adjudicate M0–M1 LP solver & `fquarry-materials`:** Pick std-only revised-simplex vs `fsci-opt::linprog` (nightly+`rayon`) vs polished `fmine-lp` PDLP, and resolve `fquarry-materials` M0 (B1/B2) vs M2 (B5).
6. **Verify workstation cores:** `sysctl -n hw.ncpu hw.perflevel0.physicalcpu hw.perflevel1.physicalcpu` (`12` P + `24` E shared, refuting `32` workers).
7. **Ratify `CustodyTransferEvent` (B2→B4→B8):** Paired `(as_weighed_wet_st, moisture_claim, reconciled_dry_st, lot_id, origin_entity_id, stripping_phase_tag)` + `(normal_capacity_hours, actual_hours)` closes wet billing/freight/severance against dry conservation, idle absorption, and lot-level elimination.
