# Pass B5 — Wedge, Data, Build Order, Gates and Pre-Mortem (PU-7)

| Field | Value |
|---|---|
| **Pass / Pane** | B5 (Wave 1) · `agy_2` · Session `RS-20261128-how-should-frankenaggregates-b` |
| **Pivotal question** | PU-7: Which first end-to-end wedge proves FrankenAggregates within 3–6 months without real company data; what public data, licence/confidentiality firewall, paywall proxies, and validation corpora feed it; what is the 3/6/12/24-month build order, pre-computed gate arithmetic, kill register, and 18-month pre-mortem? |
| **Inputs read** | `intake/question_of_record.md`, `intake/MO-PASS-B1-B8.md`, `MOR_CASE.md` (E001–E1059), `DR1`, `DR2`, `DRP` §24–§30, `R1`, `R2` §3–§4, `R3` §5–§8, `R4` §3, `R5` §3–§4, `R6a`, `R6b`, `R7` §3–§4, `R8`; sibling plans `franken_forestry` (§5–§6, §10, §27, §33, §36–§40, App. F) and `franken_mining` (App. K) |
| **Commits / primaries verified** | `asupersync @ 22b64e628` (`LICENSE`), `franken_mining @ f3134cb2` (`COMPREHENSIVE_PLAN…`, `deny.toml`, `seal.rs`, `fmine-numerics`, `fmine-recon`), `franken_accounting @ 455fd0fd` (`README.md`), `frankensim @ 1db0c11699` (`capability-maturity.json`); live 2026-11-28 primary audits of `USGS MIS Q2-2026` (`mis-2026q2-conagg.xlsx`), `PA DEP 2025` (`2025IndustrialMineralsMines_ListedbyCounty.xlsx`), `VA DMM` (`Production.xls`), `TxDOT CRSQC` (2026-06-30), `CGS MS 52` (2026), `TOARC` (2024), and at-risk URLs (`EJScreen`, `HIFLD`, `WA DNR`, `FHWA`, `TxDOT`) |
| **Scripts executed** | `python3 -I deliverables/scripts/b5_wedge_gates_and_ka.py`; `python3 -I deliverables/scripts/b5_primary_data_audit.py` |
| **Beads filed & updated** | `bb-d3q` (`H-B5-A`, downgraded), `bb-am1` (`H-B5-B`, killed), `bb-2lr` (`H-B5-C`, downgraded), `bb-0n1` (`H-B5-D`, killed), `bb-rol` (`H-B5-E`, survived) |
| **Label legend** | **FACT** (verified with anchor/command; `[U]` unverified) · **DESIGN** (proposed architecture) · **HYPOTHESIS** (testable, falsifier named) · **TARGET** (measurable goal) · **OPEN** (unresolved, fail-closed default). Units always explicit: `st` = short ton (2,000 lb), `mt` = metric tonne (`1 mt = 1.10231 st`). Crate prefix `fquarry-*` used as placeholder pending B1's `ADR-NAME-01` (E024, E592–E594). |

---

## 0. Verdict (one screen)

1. **Wedge (`H-B5-E`, SURVIVE amended — `ADR-WEDGE-01`).** Reject both "full FA-1 synthetic quarry first" (`H-B5-A`, downgraded to M2) and "metro public-data twin FA-5 first" (`H-B5-B`, killed as wedge). Ship a **Dual-Track Grounded Micro-Wedge** locked to **≤12 main crates** (+ ≤2 isolated `ingest/` crates) through Month 6 (`M1`):
   - **Track 1 (`Analog-Limestone-01`):** A 4-SKU limestone micro-quarry (premium DOT coarse, intermediate stone, manufactured sand, base/screenings) executing **Tally reconciliation** (tickets + belt scale + drone volume/density bias) → **Slate co-product LP** → **Haulshed delivered-cost catchment** (3–5 competing analog quarries + 1 rail yard) inside an OS-isolated sealed gym (`Dispatch` + `Campaign` seasons in M1; `Commercial` in M2), parameterized from **real public metrology** (`TxDOT CRSQC` rock tests, `PA DEP`/`VA DMM` permit-level productivity and explosives distributions, `ATRI`/`EIA` haul/fuel costs, `DOJ CIS` market geometry) and gated by the **15-item exact known-answer battery** (`KA-AGG-01..15`, fixing DR1:343's `$104.07M` vs `$114.07M` error).
   - **Track 2 (`MVC-0` Evidence & Clock Spine, started Month 0 Week 1):** Non-agent Week-1 CAS mirror of at-risk federal/state datasets behind a **4-tier licence/confidentiality firewall (`T1`–`T4`)** (isolating OSM/Overture ODbL, enforcing CGS MS 52 & TOARC facts-only/no-redistribution, and CA PRC 2207(g) ≥3-op confidentiality); a **non-circular structural calibration bench** (`PA DEP` + `VA DMM` + `OK DOM`); and a **Day-1 externally witnessed prospective forecast tape**.
2. **Primary-data refutations that reshape the plan (FACT, executed 2026-11-28):**
   - **PA DEP 2025 audit (`884` deduplicated mines, `103.06 Mst`, `6.90M h`):** Even in-sample with exact state-reported hours and lithology, site productivity spans **`6.8×` p90/p10** for limestone (`6.0`–`41.0 st/h`, `p50=15.3`, `log_sd=0.76`, site `MedAPE=39.4%`) and **`7.5×`** for S&G (`3.8`–`28.6 st/h`, `p50=11.6`, `log_sd=0.85`, `MedAPE=40.2%`); in-sample county `MAPE=37.7%`. This **kills point-estimate site twins**, refutes R6b H1's simple ≤25% county target, and confirms `H-000` (wide log-normal site posteriors). Bonus empirical ground truth: PA hard-rock/limestone explosives intensity `p25/p50/p75 = 0.517 / 0.650 / 0.924 lb/st` (`n=139`, closing R7 O1).
   - **USGS MIS Q2-2026 audit + `n_eff` correction:** Only **43 stone + 42 S&G = 85** (and **38 combined**) uncensored quarterly state cells exist, not 100. Correcting R1's zero-cross-commodity-correlation error shows **no national macro lane (issuers 31–70 yr, BLS PPI 19–25 yr, USGS MIS 5.2–26.3 yr, MSHA hours 4.3–25.6 yr) powers anytime-valid skill (`δ=0.20 SD`) within 24 months**. Only **project-level state DOT aggregate letting awards (`RL-AGG-04`: WSDOT UBA, ODOT-OR, TxDOT, 300–600 awards/yr → 1.96–2.50 yr anytime-valid at `ρ=0.05`, strictly typed `Contract` installed-bid measurand under `NL-AGG-1`)** can power a 24-month prospective skill gate.
   - **Validity gate fix (`GATE-AGG-VALIDITY-01`):** Fisher-$z$ arithmetic proves Pipelines' `N=8` agents has only `61.6%` power at true `ρ=0.70`; raising the cohort to **`N=12`** achieves `83.0%` power at `ρ=0.70` and `5.0%` false-pass at `ρ=0`.
3. **Horizon & Claim Ceilings (DESIGN):** `M0` (Mo 3): epistemic core, OS-isolated sealer, Week-1 mirrors, `KA-AGG-01..15`, Day-1 forecast tape (`L1–L2`). `M1` (Mo 6): `Analog-Limestone-01` closes end-to-end sealed gym loop (`ModelConditional`, `L3 max`). `M2` (Mo 12): full `FA-1` + `FA-2` (rail yard) + tabular `FA-5` DFW/VA-PA twin + Shadow read-only connectors. `M3` (Mo 18): `FA-3` (S&G wash), spatial `FA-5`, `RL-AGG-04` prospective skill gate. `M4` (Mo 24): `FA-4` company tier + `franken_accounting` subprocess bridge (`fa --json`).
4. **Top-5 Pre-Mortem Failure Modes (18 months out):** (1) **Self-grading synthetic bubble / no Shadow tenant**; (2) **M0–M1 breadth & GIS sinkhole** (mining's 584k-LOC trap); (3) **Circularity & data-licence/endpoint collapse** (USGS↔MSHA, ODbL taint, decaying URLs); (4) **Unresolved `asupersync` version skew + `RISK-17` licence rider paralysis**; (5) **Antitrust & over-claimed operational authority exposure**.

---

## 1. The paradox in B5 terms

`question_of_record.md` states the core tension: aggregates economics live in site-level operational and commercial decisions (co-product slate, delivered-price quoting, dispatch queues, reconciliation), yet **zero free U.S. datasets observe site-level tonnage, yields, queues, stockpiles, or FOB prices** (FACT: E724–E726, E735, E883). In **wedge and data planning (PU-7)**, this creates a three-way trap (`◊ Paradox-Hunt`):

1. **The Synthetic Bubble Trap:** Start with a synthetic single-site quarry (`FA-1`) so you can test the four highest-ROI levers (DR2:373). Without real company tickets, belt scales, surveys, or quote logs, every physics law, competitor reaction, and exploit test is closed inside author-invented parameters — agents learn our simulator, not aggregates, and starting public mirrors/forecasting late burns 6–12 months of non-recoverable calendar time while at-risk federal/state datasets disappear (`E756`, `E767`–`E769`, `E893`).
2. **The Twin / GIS Sinkhole Trap:** Start with a public-data metro twin (`FA-5`) to ground the system in real records first. Public data cannot identify site yields, queues, or FOB prices, and even site tonnage from MSHA hours has a `~7×` p90/p10 spread (PA DEP primary audit below). Building OSM/lidar/parcel geospatial pipelines first replicates both `franken_mining`'s open-M0 breadth sprawl (`584,479` nonblank LOC, `44` crates, `M0` still open; FACT E101–E105) and `franken_forestry`'s PM-3 GIS sinkhole before one gym receipt closes.
3. **The Calendar-Clock Starvation Trap:** Gate the gym on proving real-world public forecasting skill first. Under realistic cross-state/cross-issuer correlation, national public series take **5–70 years** anytime-valid to separate `δ = 0.20 SD` skill from luck.

**Resolution (`⊘ Level-Split` + `𝓛 Recode`):** Separate **operational decision testing** (where real public metrology *bounds* a tight 4-SKU analog quarry's rock quality, productivity, explosives, haul cost, and market geometry, while keeping all M0–M1 gym claims strictly `ModelConditional` / `L3 max`) from **calendar-bound public evidence** (which starts in Month 0 Week 1 with minimal tabular mirroring, a non-circular `VA`/`PA`/`OK` structural validation bench, and a high-count `DOT` letting forecast tape — deferring pure-Rust GIS, lidar, multi-site networks, and `FA` consolidation to `M2`–`M4`).

---

## 2. Hypotheses

| ID (Bead) | Origin | Claim & Mechanism | Sharp Falsifier | Expected Evidence & Cheapest Discriminating Test |
|---|---|---|---|---|
| **H-B5-A** (`bb-d3q`) | `proposed` (R1 baseline) | **Full synthetic `FA-1` single-site quarry gym first (M0–M1).** Build 3-stage crushing/screening + m-sand wash + 10–15 SKUs + 2–4 competitors + 100–400 customers + Dispatch/Campaign/Commercial seasons in M0–M1; defer public twin/mirrors to M2+. *Mechanism:* Covers DR2:373's top-4 levers in one site without multi-site or FA complexity. | (a) Full `FA-1` exceeds ≤12 crates / 6-month M1 cap; OR (b) unconstrained synthetic parameters yield arbitrary policy rankings; OR (c) deferring mirrors past M0 loses at-risk sources and 6–12 mo of prospective calendar time. | Count required `FA-1` crates/subsystems against mining's M0 failure (E101–E144); audit live URL decay (`E756`, `E767`–`E769`, `E893`); check calendar clock arithmetic. *Cheapest test:* Crate/scope decomposition + live HTTP check of 7 at-risk endpoints. |
| **H-B5-B** (`bb-am1`) | `proposed` | **Metro public-data digital twin (`FA-5`, e.g., DFW) first, then derive gym.** Build entity-resolved MSHA + OSM/Overture + 3DEP + NTAD + TxDOT/TCEQ + Census twin with backtests `B1–B12` in M0–M1; spawn gym worlds in M2. *Mechanism:* Grounds capacities and catchments in public data before simulating decisions. | (a) Public data fail to identify site tonnage (site MedAPE > 30% even in-sample) and observe zero plant yields, queues, or FOB prices; AND (b) OSM ODbL taint + pure-Rust geospatial work delay first gym receipt past Month 6. | Primary audit of `PA DEP 2025` site hours→tons error (best-case non-circular state), TX observability audit (`R6a`/`R6b`), and ODbL licence audit (`E763`, `E765`). *Cheapest test:* Run `b5_primary_data_audit.py` on `pa_2025_mines.xlsx` to measure in-sample site/county MAPE. |
| **H-B5-C** (`bb-2lr`) | `proposed` (R2 slice) | **Narrow single-site operational micro-wedge (`Tally + Slate + Haulshed`) waiting on or mocking tenant feeds.** Build only tickets + belt scales + surveys → reconciled inventory & product balance → one campaign/pricing decision → registered forecast. *Mechanism:* Minimal 3-kernel surface matching real quarry workflows (`Command Alkon` + `Propeller`). | Zero free public quarry ticket/belt-scale/survey datasets exist in U.S./Canada, forcing M0 either to block indefinitely on enterprise sales or to fabricate stand-in operational logs (mining App. K failure `E142`) while leaving public-data clocks unstarted. | Audit all R6a/R6b/R7 sources for public scale-ticket, belt-scale, or stockpile-survey files; verify mining App. K stand-in failure (`f3134cb2`). *Cheapest test:* Inventory check across `MOR_CASE` Parts F–I + mining App. K verification. |
| **H-B5-D** (`bb-0n1`) | `proposed` | **Real-world public-data forecasting and assurance lane first to gate the gym.** Build mirrors, VA/PA/OK validation, and prospective forecast ledger (`USGS MIS`, `BLS PPI`, `SEC issuers`, `MSHA hours`) first; build gym only after public skill beats nulls. *Mechanism:* Enforces external validity before investing in simulation. | Exact `n_eff` power arithmetic on actual uncensored counts (`USGS MIS` 43+42=85 cells, not 100; 4–5 issuers; monthly PPI) proves no macro public lane reaches anytime-valid `n_req` at `δ=0.20 SD` within 24 months, stalling the program indefinitely. | Parse `usgs_mis_2026q2.xlsx` directly for uncensored quarterly counts; compute exact `n_eff`, years to `n_req`, and 24-month MDE under realistic `ρ`. *Cheapest test:* Run `b5_wedge_gates_and_ka.py` + `b5_primary_data_audit.py`. |
| **H-B5-E** (`bb-rol`) | `third_alternative` | **Dual-Track Grounded Micro-Quarry (`Analog-Limestone-01`) + Day-1 `MVC-0` Mirror, Non-Circular Calibration Bench & Forecast Tape.** Couple Track 1 (4-SKU Tally+Slate+Haulshed micro-quarry in sealed Dispatch/Campaign gym grounded in real `TxDOT CRSQC`, `PA/VA` productivity & explosives, `ATRI/EIA`, `DOJ CIS`, plus exact `KA-AGG-01..15`) with Track 2 (Week-1 non-agent mirror behind `T1–T4` firewall, tabular `VA/PA/OK` structural validation, and Day-1 prospective forecast tape led by high-count `DOT` letting awards `RL-AGG-04`) within ≤12 main crates. *Mechanism:* Breaks both traps via `⊘ Level-Split`: tests operational decisions on externally bounded priors while starting non-recoverable mirrors and calendar clocks in Week 1 without GIS/FA bloat. | (a) Two tracks breach ≤12 main crates or 6-month M1 cap; OR (b) `VA/PA` productivity priors are too wide/untransferable to bound site posteriors; OR (c) even `RL-AGG-04` DOT lettings fail to yield ≥300 awards/yr or power inside 24 mo; OR (d) `Analog-Limestone-01` fails to separate `BL-A3/A4` from `BL-A2` in ≤200 CRN clusters. | Verify crate budget against forestry `ADR-SCOPE-02` (≤12 crates); verify `PA DEP`, `USGS MIS`, `TxDOT CRSQC`, `CGS MS 52`, `TOARC` primary files; compute exact `RL-AGG-04` and gate pass probabilities (`P(pass\|H_true)` vs `P(pass\|H_alt)`). *Cheapest test:* Both Python scripts + primary checks below. |

---

## 3. Tests, refuter-first

Every load-bearing `DIGEST` row relied on below was independently re-verified against primary repositories at pinned commits or live primary files on **2026-11-28**.

### Test 1 — Refuting `H-B5-B` (and calibrating `H-B5-E`): Independent PA DEP 2025 primary-file audit

**Command:** `python3 -I deliverables/scripts/b5_primary_data_audit.py` on freshly downloaded `pa_2025_mines.xlsx` (`135 KB`, `https://files.dep.state.pa.us/Mining/BureauOfMiningPrograms/BMPPortalFiles/Annual_Reports/IndustrialAnnualReports/2025/2025IndustrialMineralsMines_ListedbyCounty.xlsx`, accessed 2026-11-28).

**Observed primary outputs (FACT):**
- **Two structural ingestion traps confirmed:** (i) The workbook contains `68` embedded county-subtotal and statewide-total rows (`'Adams County Total': 4,311,554`, …, `'Statewide Totals': 103,945,203`); naive summing without requiring a non-empty `Permit` ID triple-counts production (`311,673,319 st` vs `103,941,263 st`). (ii) Independently confirmed `E907`: `12` duplicate `(company, tons>0, hours)` multi-permit groups (`13` extra rows, `880,668 st` double-counted, including New Enterprise Stone & Lime's `Gettysburg Quarry` + `Gettysburg Quarry North` both at `193,414 st / 9,761 h`, and two `Fairfield Quarry` permits at `722 st / 20 h`). Clean deduplicated totals: **`884` rows, `103,060,595 st`, `6,903,714 h`** (aggregate `14.93 st/h`, matching PA summary `103,945,203 st` / `6,959,426 h` before deduplication).
- **Site-level hours→tons identifiability refutes point-estimate twins (`H-B5-B` KILLED):** Across active commercial mines (`≥ 10,000 st` and `≥ 1,000 h`):

| PA DEP 2025 Mineral Class | `n` mines | Agg `st/h` | `p10` / `p50` / `p90` (`st/h`) | `p90/p10` | `log_sd` | Site MedAPE (`hours×p50`) | Site MAPE (`hours×agg`) |
|---|---:|---:|---|---:|---:|---:|---:|
| Limestone / Dolomite | 123 | 16.76 | 6.0 / 15.3 / 41.0 | **6.8×** | **0.76** | **39.4%** | **81.4%** |
| Sand & Gravel | 113 | 12.79 | 3.8 / 11.6 / 28.6 | **7.5×** | **0.85** | **40.2%** | **132.7%** |
| Sandstone / Quartzite | 15 | 10.46 | 2.9 / 10.8 / 19.1 | **6.5×** | **0.80** | **43.3%** | **88.2%** |
| Hard Rock (Diabase/Granite/Hornfels) | 9 | 18.66 | 0.9 / 21.7 / 38.0 | **41.3×** | **1.38** | **43.0%** | **341.2%** |
| **In-sample county test (`≥500k st`, `n=40`)** | 40 counties | — | MedAPE **27.1%** · Mean APE **37.7%** · p90 **87.6%** | — | — | Worst: York 105%, Lebanon 111%, Westmoreland 163% | — |

- **Verdict impact:** Even with *non-circular, state-reported, exact* hours and mineral classes **in-sample**, predicting site tonnage from hours has `~40%` median error and `6.8×–7.5×` p90/p10 dispersion, and in-sample county MAPE is `37.7%` (refuting R6b H1's naive `≤25%` county MAPE target without size-tier/captive filtering). **Site tonnage in any public-data twin MUST be carried as a wide log-normal posterior (`σ_ln ≈ 0.75–0.85`)**, never a point fact (`H-000` corroborated; `H-B5-B` KILLED as M0–M1 foundation).
- **Bonus empirical ground truth for `Analog-Limestone-01` (`H-B5-E`):** PA DEP 2025 hard-rock/limestone explosives usage (`n = 139` mines) gives **`p25 = 0.517`, `p50 = 0.650`, `p75 = 0.924 lb/st`** — directly grounding blast powder-factor priors previously marked `OPEN` in R7 §4.2 O1!
- **VA DMM check:** Downloaded `va_production.xls` (`2.6 MB`, OLE2 BIFF8 Excel, last saved `2026-04-08 15:08:15` by `Wood-smith, Christina (Energy)`, confirming `E912`). Cross-state PA→VA transfer test is wired as an M0 Week-3 validation bead (`OPEN-B5-VAPA`).

### Test 2 — Refuting `H-B5-D` (and correcting R1 §3.10): Primary USGS MIS Q2-2026 audit + `n_eff` power arithmetic

**Commands:** `python3 -I deliverables/scripts/b5_primary_data_audit.py` on `usgs_mis_2026q2.xlsx` (`407 KB`, accessed 2026-11-28) and `python3 -I deliverables/scripts/b5_wedge_gates_and_ka.py`.

**Observed primary outputs (FACT):**
- **Actual USGS MIS Q2-2026 uncensored quarterly counts** (verified across 2025 Q1–Q4 and 2026 Q1–Q2):
  - Table 2 (Crushed Stone): **`43` numeric**, `3` `W` (withheld), `4` `(5)` (not in quarterly survey).
  - Table 4 (Construction S&G): **`42` numeric**, `0` `W`, `8` `(5)`.
  - Table 6 (Combined Aggregates): **`38` numeric**, `3` `W`, `9` `(5)` (confirming `E974`).
  - Total uncensored quarterly commodity×state cells = **`85`** (not `100` as R1 assumed).
- **Factor-of-2 independence bug caught in R1 §3.10:** R1 multiplied single-commodity `n_eff` by 2, assuming Crushed Stone and S&G in the same state-quarter (and shipments and ASP for the same issuer-quarter) have **zero correlation**. Under shared quarterly weather/construction-cycle correlation `ρ`, exact `n_eff/yr = periods × m / (1 + (m − 1)ρ)` for one-sided `α = 0.05`, power `0.80` (`n_req = ⌈6.1826/0.20²⌉ = 155` fixed-`n`; anytime-valid `≈ 2.2× → 341`, mirroring `franken_forestry` §10.5):

| Prospective Lane | Cadence × `m` | `n_eff/yr` (`ρ=0.05` / `0.10` / `0.30` / `0.50`) | Years to AV `n_req=341` (`δ=0.20 SD`) | 24-mo AV MDE (`SD`) | Role in Plan (DESIGN) |
|---|---|---|---|---|---|
| `RL-AGG-01` Public Issuers (4 post-Arcosa × 2) | 4 × 8 | — / — / `10.3` / `7.1` | **33.0 / 48.0 yr** (`ρ=0.3/0.5`) | `0.81 / 0.98` | Calibration monitor only |
| `RL-AGG-02` USGS MIS Actual (43 Stone + 42 S&G) | 4 × 85 | `65.4` / `36.2` / `13.0` / — | **5.22 / 9.43 / 26.3 yr** | `0.32 / 0.44 / 0.72` | Calibration monitor (circular w/ MSHA, `E735`) |
| `RL-AGG-02b` USGS MIS Combined (38 states) | 4 × 38 | `53.3` / `32.3` / `12.6` / — | **6.39 / 10.5 / 27.2 yr** | `0.36 / 0.46 / 0.74` | Calibration monitor |
| `RL-AGG-03` BLS PPI (WPU1321 + 212312 + 212321) | 12 × 3 | — / — / — / `18.0` (`ρ=0.8: 13.8`) | **18.9 / 24.6 yr** | `0.61 / 0.70` | Macro inflation monitor |
| **`RL-AGG-04` State DOT Lettings (WSDOT+ODOT+TxDOT)** | **12 × 25–50** | **`136.4–173.9`** (`ρ=0.02`: `203–303`) / `88.2–101.7` | **1.96–2.50 yr** (`ρ=0.05`; **1.13–1.68 yr** at `0.02`) | **`0.20–0.22`** (`ρ=0.05`) | **Sole 24-mo prospective skill gate (`Contract` installed-bid / quantity; `NL-AGG-1`)** |
| `RL-AGG-05` MSHA Qtrly Hours (1,400 Tier-A sites) | 4 × 1,400 | `78.9` / `26.6` (`ρ=0.15`) / `13.3` | **4.32 / 12.8 / 25.6 yr** | `0.29 / 0.51 / 0.71` | Activity covariate & coverage monitor |
| `RL-AGG-06` State Permit Tons (VA 422 + PA 600) | 1 × 1,022 | `19.6` / `6.6` (`ρ=0.15`) / `3.3` | **17.4 / 51.4 / 102.5 yr** | `0.59 / 1.01 / 1.43` | **Non-circular structural validation** (retrospective + annual check) |

- **Verdict impact:** **KILLS `H-B5-D`** (no macro public lane powers inside 24 months; waiting on public skill kills the program). **Amends `H-B5-E`** by promoting project-level DOT aggregate letting awards (`RL-AGG-04`) to the sole 24-month prospective skill-gate candidate — the exact aggregates analogue of forestry's BCTS/WA-DNR auction lane (`franken_forestry` §10.4–10.5).

### Test 3 — Refuting `H-B5-A` and `H-B5-C`: Mining M0 breadth/stand-in forensics + live endpoint/licence verification

**Commands:** `git -C ~/projects/franken_mining show f3134cb2:…`, `git -C ~/projects/asupersync show 22b64e628:LICENSE`, `git -C ~/projects/franken_accounting show 455fd0fd:README.md`, `git -C ~/projects/frankensim show 1db0c11699:capability-maturity.json`, and live 2026-11-28 `curl`/`pdftotext` checks.

**Observed primary outputs (FACT):**
1. **Mining Appendix K & `seal.rs` verified directly (`f3134cb2`):** `COMPREHENSIVE_PLAN…:9263–9268` confirms every Barrick figure came from an in-code stand-in workbook with silent exit-0 fallback, `87` beads closed within `12 s` sharing one reason, and `INT-AS-001` recorded PASS with zero external crates in the build graph (`E142`–`E144`). `fmine-numerics/src/reconciliation.rs:28–29` confirms `MAX_OBSERVATIONS = 128`, `MAX_CONSTRAINTS = 64` (`E238`); `fmine-recon/src/stockpile.rs:19–22` confirms `MAX_STOCKPILE_PERIODS = 48` and `GRAMS_PER_TROY_OZ` (`E239`–`E240`). `fmine-gen/src/seal.rs:50–120` confirms `SealKey::mint(seed_root, harness_tag)` is deterministic and in-process (`E123`–`E125`). **Impact:** Refutes `H-B5-C` (an ungrounded micro-wedge with fabricated tickets invites silent stand-ins and offers no real-world anchor) and refutes `H-B5-A` (full 20-SKU/wash/400-customer `FA-1` in M0 repeats mining's breadth sprawl).
2. **At-risk public data decay & licence walls verified live (2026-11-28):**
   - `https://www.epa.gov/ejscreen` → **HTTP 404** (`E767`).
   - `https://gis.dnr.wa.gov/site1/rest/services/Public_Geology/Active_Surface_Mine_Permit_Sites/MapServer/0` → **HTTP 404** (`E893`).
   - `https://www.txdot.gov/content/dam/docs/division/mtd/mpl/brsqc.pdf` → **HTTP 404** while `bituminous-rated-source-quality-catalog.pdf` returns **HTTP 200 (`818 KB`)** and `concrete-rated-source-quality-catalog.pdf` returns **HTTP 200 (`1,038 KB`, `204` producer-material rows including `45` limestone `018`, `37` concrete sand `062`, `21` gravel `012`, `12` dolomite `019`, and out-of-state codes `401 MX, 501 AR, 502 LA, 503 NM, 504 OK, 509 CO` — catching `502`/`509` missed in `E870`!)**.
   - `https://www.fhwa.dot.gov/pavement/aggregates/producers.cfm` → **HTTP 200** with `<title>SERVER ERROR | Federal Highway Administration</title>` (`E937` — proving status-code-only health checks miss soft errors!).
   - `CGS MS 52` (`cgs_ms52_2026.pdf`, lines 22–23): verbatim `"Copyright © 2026 by the California Geological Survey and Department of Conservation. All rights reserved. No part of this publication may be reproduced without written consent"` (`E885`).
   - `TOARC 2024` (`toarc_2024.pdf`, line 78): verbatim `"For internal use only."` (`E849`).
   - `asupersync/LICENSE @ 22b64e628` (lines 18–39): verbatim OpenAI/Anthropic Rider defines `"use"` to include `"benchmarking, testing, analyzing, indexing, or incorporating the Software or any Derivative Works into any dataset, training corpus, evaluation harness, or pipeline for machine learning or other automated systems"` (`E591`).
   - `frankensim/capability-maturity.json @ 1db0c11699`: confirms `"Nothing here is L4 or L5, because the external V&V corpus (e04) and any written support policy do not exist yet"` (`E329`). `franken_accounting/README.md @ 455fd0fd`: confirms RED verified status (`E398`). **Impact:** Deferring Week-1 mirroring (`H-B5-A`, `H-B5-C`) risks losing live public sources; linking `FA` or `FrankenSim` before M4/reconvergence risks program stall.

### Test 4 — Independent recomputation of the DR1/DR2 Known-Answer Battery (`KA-AGG-01..15`)

**Command:** `python3 -I deliverables/scripts/b5_wedge_gates_and_ka.py` (exact `Fraction` arithmetic where rational).

- **12 of 13 core DR1/DR2 scenarios reproduce cleanly** (`KA-AGG-01..10`, `KA-AGG-12` to the cent `$4.91 / $7.53 / $12.77/st` vs DR2's rounded `~$4.90 / ~$7.50 / ~$12.70`, `KA-AGG-13` `$0.80/st`), plus `KA-AGG-14` (`DR1:89` reserve bridge) and `KA-AGG-15` (`DR1:156` terminal break-even).
- **`KA-AGG-11` (`DR1:343` Depleting-Quarry DCF) discrepancy isolated completely (FACT):** With `2 Mst/yr` for `10 yr`, `$22/st (+2%/yr)`, `$12/st (+2.5%/yr)`, `$2M/yr` sustaining capex, `$10M` at `t=0`, `$8M` closure at `t=10`, `r=10%`:
  - End-of-year, growth from year 2, **WITH** `$10M` `t=0` dev → **`$104.07M`** (`$109.85M` with `$15M` year-10 land; PV of land `+$5.78M`).
  - End-of-year, growth from year 2, **OMITTING** `$10M` `t=0` dev → **`$114.07M`** (`$119.85M` with land) — proving verbatim how `DR1:343` printed `"≈ $114M"` and `"≈ $120M"`.
  - Growth from year 1 with `$10M` dev → `$105.85M` (`$111.63M`); mid-year with `$10M` dev → `$109.64M` (`$115.70M`).

| KA ID | Source Anchor | Scenario Summary & Key Inputs | Recomputed Exact Value (FACT) | Source Check & Convention Rule (DESIGN) |
|---|---|---|---|---|
| `KA-AGG-01` | `DR1:332` | Delivered-cost race: Quarry A `$22.00/st + 12 mi × $0.227/st-mi`; Quarry B `$18.00/st + 38 mi × $0.200/st-mi` | A = **`$24.72/st`** (`618/25`), B = **`$25.60/st`** (`128/5`), diff = **`$0.88/st`** | Exact match (`$24.72` vs `$25.60`). |
| `KA-AGG-02` | `DR1:333` | Co-product slate shift: `+300k st` `#57` (`+$4/st`) + `35k st` excess screenings | Gross **`$1.20M`**; Net **`$1.13M`** (`@$2/st` carry) / **`$0.92M`** (`@$8/st` distress) | Exact match (`$1.13M` / `$0.92M`). |
| `KA-AGG-03` | `DR1:334` | Price vs volume trade-off: `1.0 Mst`, `$20/st`, `$15/st` VC → `+8%` price, `-10%` vol (`±$0.8M` fixed step) | Base **`$5.00M`**; New **`$5.34M`** (`+$0.34M`); w/ step **`$4.54M`** (`-$0.46M`) | Exact match (`$5.34M` / `$4.54M`). |
| `KA-AGG-04` | `DR1:335` | DOT spec rejection risk: `+400k st` (`+$8/st` premium), `15%` reject prob, cost mix (`$1.58M` exp.) | Gross **`$3.20M`**, Expected reject cost **`$1.58M`**, Net **`$1.62M`** | Exact match (`$1.58M` / `$1.62M`). |
| `KA-AGG-05` | `DR1:336` | Plant bottleneck constraint: upstream `+80 tph`, downstream screen cap `+20 tph`, `1,800 h/yr` | Bottleneck gain **`≤ 20 tph` → `36,000 st/yr`** | Exact match (`≤20 tph`, `~36k st/yr`). |
| `KA-AGG-06` | `DR1:337` | Rail yard vs remote truck vs local quarry: `$14.50 + $10.50 + $3.00 + $2.40/st` | Rail **`$30.40/st`** vs Remote **`$35.00/st`** vs Local **`$28.00/st`** (`$2.40/st` gap) | Exact match (`$30.40/st`). |
| `KA-AGG-07` | `DR1:338` | Overburden stripping burden: `0.75 cy/st` at `$5.00/cy` | Stripping burden = **`$3.75/st`** | Exact match (`$3.75/st`). |
| `KA-AGG-08` | `DR1:340` | Vertical integration transfer-price test: internal save `$14/st` vs external contribution `$11/st` | Net enterprise gain = **`+$3.00/st`** (invariant to internal transfer price) | Exact match (`+$3/st`); gates `FA-2`. |
| `KA-AGG-09` | `DR1:341` | Quarry acquisition underwriting: `$400M` EV, `$50M` headline EBITDA, `-$8M` cycle/maint norm | Normalized EBITDA **`$42.0M` → `10.5%`** yield vs advertised **`12.5%`** | Exact match (`10.5%` vs `12.5%`). |
| `KA-AGG-10` | `DR1:342` | Scale-house/queue capex: `2.0 Mst/yr` (`80,000` loads @ `25 st`), `$1.2M` capex, `$1.08M` gross, `$0.6M` opex | Net **`$0.48M/yr`**, simple payback **`2.50 yr`** | Exact match (`$0.48M`, `2.5 yr`). |
| `KA-AGG-11` | `DR1:343` | 10-yr depleting quarry DCF (`2 Mst/yr`, `$22/st +2%`, `$12/st +2.5%`, `$2M/yr` capex, `$10M` `t=0`, `$8M` closure, `r=10%`) | Canonical (w/ `t=0` dev): **`$104.07M`** (`$109.85M` w/ `$15M` yr-10 land). Omit `t=0`: **`$114.07M`** (`$119.85M`). | **DR1 source error diagnosed.** Store BOTH conventions + `source_disagreement` tag (`R1 R-12`). |
| `KA-AGG-12` | `DR2:142` | Tandem/end-dump haul cost (`24 st`, `$110/h`, `35 mph`, `30 min` load/unload): `10 / 20 / 40 mi` one-way | `1.0714 / 1.6429 / 2.7857 h` → **`$4.91 / $7.53 / $12.77/st`** | Exact to cent (`DR2` printed `~$4.90 / ~$7.50 / ~$12.70`). |
| `KA-AGG-13` | `DR1:138–141` | Scale-house wait cost: `10 min` wait at `$120/h` truck rate, `25 st/load` | **`$20.00/load` = `$0.80/st`** | Exact match (`$0.80/st`). |
| `KA-AGG-14` | `DR1:89` | 7-layer reserve bridge from `255.0 Mst` gross in-place (`-10%/-8%/-5%/-4%/-3%` losses) | Additive **`178.50 Mst` (`70.0%`)** vs Multiplicative **`186.78 Mst` (`73.25%`)** | `DR1` (`~178 Mst`) used additive; convention MUST be typed (`BridgeFormula`). |
| `KA-AGG-15` | `DR1:156` | Distribution yard break-even volume: `$3.0M/yr` fixed lease+opex ÷ `$4.00/st` margin | **`750,000 st/yr`** | Exact match (`750,000 st/yr`); gates `FA-2`. |

- **Rule (DESIGN):** `registries/known_answers.toml` stores exact recomputed values, convention tags (`EndYear|MidYear`, `GrowthStartYear`, `BridgeFormula::{Additive,Multiplicative}`), and explicit `source_disagreement` fields (`R1 R-12`).

### Test 5 — Pre-committed Gate Arithmetic Check (catching `GATE-AGG-VALIDITY-01` underpowering!)

Running `b5_wedge_gates_and_ka.py` revealed that Pipelines' `GATE-AGG-VALIDITY-01` (`N = 8` agents, `ρ̂ ≥ 0.50`, 90% CI lower bound `> 0`) has **only `61.6%` power even when true `ρ = 0.70`** (and `33.8%` at true `ρ = 0.50`) because at `N = 8`, `r_min_90CI = tanh(1.6449/√5) = 0.626`. Raising the agent slate to **`N = 12`** drops `r_min_90CI` to **`0.499`**, giving **`83.0%` power at true `ρ = 0.70`** (`95.0%` at `ρ = 0.80`) while holding false-pass at `ρ = 0` to **`5.0%`** (full sweep and gate tables in §6.6).

---

## 4. Self-attack (arguing against `H-B5-E`)

1. **Attack 1 — Dual-Track Sprawl (`L1` violation in disguise):** Does running Track 1 (`Analog-Limestone-01`) + Track 2 (`MVC-0` mirror + `PA/VA` bench + forecast tape) simultaneously split attention across two codebases and blow past Month 3 / ≤12 crates?
   - *Rebuttal & Amendment:* Only if Track 2 grows geospatial/entity-resolution scope. We **hard-cap Track 2 in M0–M1** to **≤2 crates in an isolated `ingest/` closure** (`fquarry-mirror`, `fquarry-ingest`) with strictly tabular parsers (MSHA pipe-delimited, PA/VA Excel, USGS MIS/BLS PPI, WSDOT UBA/TxDOT CRSQC) and **zero OSM routing, zero 3DEP lidar, zero national entity resolution**. Arm `KILL-WEDGE-SPLIT` at M0 Month 2: if Track 2 delays `fquarry-contract`/`fquarry-gym` or exceeds 2 ingest crates, freeze Track 2 to Week-1 raw CAS capture + `BLS PPI`/`WSDOT UBA` tape only and move `VA/PA` calibration to M1.5.
2. **Attack 2 — `Analog-Limestone-01` Is Still Synthetic Where It Hurts Most (Unobserved Operational Coupling):** TxDOT CRSQC gives rock quality and PA DEP gives annual tons/hour and explosives/ton, **NOT** real crusher CSS→PSD yield curves, scale-house arrival bursts, belt-scale drift, or lost-quote win/loss (`Falsifier (b)` partial gap). Agents beating `BL-A2` on `Analog-Limestone-01` may only be exploiting our stylized L1 equations.
   - *Concession & Guardrail:* **True.** We never claim otherwise: all M0–M1 gym scores carry `ClaimLane::ModelConditional` (`L3 max`), confirmation runs across 12+ misspecification families (`AGG-MS-01..12`) under `MinimaxVsStatusQuo` (`ADR-GYM-07`), and `L4 Validated` operational claims are strictly blocked until a cooperating Shadow tenant supplies real tickets + surveys (`MVC-2`).
3. **Attack 3 — `RL-AGG-04` (DOT Lettings) Is Installed Price, Not Quarry FOB (`NL-AGG-1`):** Winning on `RL-AGG-04` proves forecasting skill on *installed public-works aggregate bids/quantities* (which embed haul, placement, mobilization, and contractor margin), NOT on private ready-mix/asphalt quarry quoting!
   - *Concession & Guardrail:* **True.** `RL-AGG-04` is strictly typed as `MeasurandFamily::Contract { InstalledBidPrice | AwardedQuantity }` and barred by `NL-AGG-1` from calibrating FOB quarry prices. `GATE-AGG-VALIDITY-01` validates gym-to-reality transfer *only* on the matched public-forecasting lanes, never on unmeasured private FOB quotes.
4. **Attack 4 — What Observation Would Make Me Abandon `H-B5-E`?**
   - **Abandonment Trigger 1 (Month 6 / M1):** On `Analog-Limestone-01`, `BL-A3/BL-A4` fails to beat competent-operator `BL-A2` robustly across misspecification families within `≤ 200` CRN clusters (`GATE-AGG-BL-01` fails), OR `PA→VA` out-of-sample productivity transfer has county `MAPE > 45%` even after size-tier stratification (proving public priors cannot constrain local quarry structure).
   - **Abandonment Trigger 2 (Month 18 / M3):** Zero cooperating aggregates operators sign a read-only Shadow pilot (`KILL-FIELD-1`) AND `RL-AGG-04` fails to achieve `≥ 150` effective resolutions or `GATE-AGG-VALIDITY-01` fails (`ρ̂ < 0.50` across `N = 12` agents) → **abandon autonomous quarry-management claims** and pivot cleanly to **"Decision-Support, Market-Twin & Accounting/Assurance Workbench"** (`KILL-GYM-7`).

---

## 5. Verdicts and bead updates

| Hypothesis | Bead | Verdict | Confidence | Role in Final Design |
|---|---|---|---|---|
| **H-B5-A** Full synthetic `FA-1` first | `bb-d3q` | **DOWNGRADE** | `medium` | Deferred from M0–M1 to **M2 (Month 12)**; full 20-SKU/3-stage+wash/400-customer `FA-1` follows once `Analog-Limestone-01` closes M1. |
| **H-B5-B** Metro twin `FA-5` first | `bb-am1` | **KILL** | `high` | Killed as M0–M1 wedge by PA DEP site dispersion (`6.8×–7.5×` p90/p10, `MedAPE ~40%`), zero site yield/price data, and GIS/ODbL sinkhole. Tabular `FA-5` moves to M2; spatial `FA-5` to M3. |
| **H-B5-C** Narrow `Tally+Slate+Haulshed` alone | `bb-2lr` | **DOWNGRADE** | `high` | Its three domain kernels become **Track 1's engine**, but never standalone without public-metrology grounding and Track 2's Day-1 mirrors/clock. |
| **H-B5-D** Public-data forecasting first | `bb-0n1` | **KILL** | `high` | Killed by exact `n_eff` power arithmetic (5–70 yr anytime-valid on macro lanes). Runs in parallel from Day 1 as Track 2, not as a gate blocking the gym. |
| **H-B5-E** Dual-track `Analog-Limestone-01` + `MVC-0` Spine | `bb-rol` | **SURVIVE (amended)** | `high` | **Adopted as `ADR-WEDGE-01`**, amended with ≤2-crate tabular M0 ingest cap, `RL-AGG-04` DOT-letting primary skill lane, wide `σ_ln ≈ 0.75–0.85` site posteriors, and `N = 12` validity cohort. |

---

## 6. Recommended design

### 6.1 The Wedge: `Analog-Limestone-01` + Day-1 `MVC-0` Spine (`ADR-WEDGE-01`, DESIGN)

**Track 1 — Credible Synthetic-but-Realistic Quarry Without Company Data (`Analog-Limestone-01`):**
- **Physical asset:** One metro-fringe hard-rock limestone quarry (`1.5 Mst/yr` nominal saleable, range `1.0–2.0 Mst/yr` across sealed worlds), `250` shipping days/yr (`~250` loads/day at `24–25 st/load` → `~62,500` loads/yr), `20-yr` permitted reserve on `3` distinct quality benches, `1` scale house (`2` lanes), `3`-stage fixed crushing/screening plant (jaw + secondary/tertiary cones + 3-deck screens, no wash plant until M2 `FA-1`).
- **4-SKU co-product slate** (grounded in DR1:111–118 mass balance): `33%` DOT premium coarse (`#57`), `22%` intermediate asphalt stone (`#8`), `21%` manufactured sand, `19%` base/screenings, `5%` moisture/process loss — coupled via a setting-dependent yield matrix (L0/L1 in M1; Whiten/screen population balance in M2) plus sealed bench-drift (`AGG-MS-05`) and screen-moisture derating.
- **Public metrology anchors (all tagged `RealEntityAnalog`, never naming real sites/companies):**
  - *Rock quality priors:* Sampled from the `45` crushed-limestone (`018`) and `12` dolomite (`019`) rows of `TxDOT CRSQC 2026-06-30` (`RSLA`, `RSSM`, `RSMD`, `CA-RSAI`, `CoTE`), plus `WSDOT ASA` & `SCDOT QPL 2` (`LA`, `absorption`, `SG`, `ASR`) and ASTM reproducibility bands (`s_R` from method-precision cards, R3 §5.5).
  - *Productivity & blasting priors:* Sampled from `PA DEP 2025` deduplicated limestone sites (`n=123`: `p10/p50/p90 = 6.0 / 15.3 / 41.0 st/h`, `log_sd = 0.76`) and hard-rock explosives (`n=139`: `p25/p50/p75 = 0.517 / 0.650 / 0.924 lb/st`), cross-checked against `VA DMM` (`OPEN-B5-VAPA`).
  - *Haul, energy & wage anchors:* `ATRI 2025` (`$2.336/mi` all-in, `$1.854/mi` ex-fuel → `~$0.19–$0.21/st-mi` one-way empty return, `E1050`–`E1051`), `EIA` weekly PADD diesel (`$3.66/gal` 2025 base + `$5.29–$7.44/gal` 2026 shock regime, `E1045`–`E1046`), `EIA` industrial power (`9.52 ¢/kWh` U.S., `6.81–24.17 ¢/kWh` regional, `E1047`), `BLS QCEW/OEWS` (`$56,070` driver, `$85,513–$88,990` quarry mean pay, `E825`, `E1048`).
  - *Market geometry:* `3–5` competing analog qualified quarries (`15–40 mi` road cycle) + `1` rail-served distribution yard (`100–200 mi` rail origin, `75–100` car unit trains, `DOJ MLM/TXI` pattern `E785`) + `30` representative demand nodes (ready-mix, asphalt, highway contractors, base/fill), calibrated so delivered-cost catchments reproduce DOJ's `2–4` qualified-competitor markets (`E787`–`E794`).
  - *Observation & reconciliation layer (`Tally`):* Synthetic scale tickets (as-weighed moisture), belt-scale feed (planted drift bias), and monthly volumetric drone surveys (`±1–2%` volume + `±3%` bulk-density error) reconciled via WLS (`fmine-recon` lift generalized to `[dry_st, water_st]` × `N` SKUs, lifting the `128/64/48` caps via block-diagonal SKU decomposition, `R2 R-3`).
- **Known-Answer Battery (`registries/known_answers.toml`, M0/M1):** `KA-AGG-01..15` (Test 4 above), R2 §2.17 Slate LP 3-case duals (`π_H ∈ {0, 1763.6, 2850} $/h`), R2 §2.10 Tally WLS reconciliation, and R4 `KAT-AGG-01..16` (M4 accounting pack).

**`Analog-Limestone-01` Module Boundary & Grounded Prior Contract (`M1`, DESIGN):**

| Pipeline Stage (Crate) | Public Input / Output Contract | Grounded Prior Anchor (FACT / DESIGN) | Key Invariant |
|---|---|---|---|
| **1. Observe & Reconcile** (`fquarry-recon` · `Tally`) | In: `ScaleTicketBatch`, `BeltScaleReading`, `DroneSurveyVolume` (with moisture & bulk-density priors) → Out: `ReconciledStockpileLedger` (`Claim<DryShortTons>`, gross-error flags, `χ²` residual) | Survey error `±1–2%` vol + `±3%` density (`DR1`); block-diagonal SKU WLS lifting `fmine-recon`'s `128/64/48` caps (`E238`–`E239`) | Mass conservation `[dry_st, water_st]` per SKU; `GATE-AGG-TALLY-01` `85–95%` empirical 90% CI coverage |
| **2. Co-Product Plan** (`fquarry-plant` · `Slate`) | In: `ReconciledStockpileLedger`, `BenchQualityCard`, `CrusherSettingCard`, `OrderDemandBand` → Out: `CampaignPlan` (CSS/runtime hours, SKU tonnes, bottleneck dual `π_H $/h`, reject risk) | `PA DEP` limestone `p50=15.3 st/h` (`6.0–41.0`), explosives `0.650 lb/st` (`0.517–0.924`), `TxDOT CRSQC` `018`/`019` rock tests (`n=57`), `EIA` `9.52 ¢/kWh` | No negative stockpile; co-product ratios coupled by setting matrix; screenings overhang penalized at sealed NRV (`PX-AGG-01`) |
| **3. Spatial Quote & Catch** (`fquarry-market` · `Haulshed`) | In: `CampaignPlan`, `FobPriceMenu`, `CustomerNodeSet` (30 nodes), `AnalogCompetitorSet` (3–5 quarries + 1 rail yard) → Out: `DeliveredQuoteBook`, `CatchmentMap`, `DispatchLoadStream` | `ATRI` `$2.336/mi` (`$1.854/mi` ex-fuel), `EIA` diesel `$3.66–$7.44/gal`, `DOJ` 2–4 qualified competitors (`15–40 mi` road, `100–200 mi` rail) | `Fence` rejects non-own competitor quotes (`FQUARRY-REF-701`); FOB+haul floor enforced (`PX-AGG-07`) |
| **4. Sealed Evaluation** (`fquarry-world` + `fquarry-gym` + `fquarry-sealer`) | In: frozen `PolicyArtifact` + `ConfirmationRequest` → Out: signed `ConfirmationReceipt` (`ClaimLane::ModelConditional`, `L3 max`), offline-verifiable by `fquarry-verify` | `12` misspecification families (`AGG-MS-01..12`), `BL-A0..A7`, `PX-AGG-01..15`, `FOIL-AGG-01..05`, CRN paired clusters + `α_i = 0.05/[i(i+1)]` | OS-user isolation (`GATE-AGG-SEAL-01`); `BL-A3/A4 > BL-A2` (`GATE-AGG-BL-01`); `20/20` exploit block (`GATE-AGG-PX-01`) |

**Track 2 — Data Governance, Licence/Confidentiality Firewall & Validation Corpora (`fquarry-core::data_contract` + `ingest/`):**

```rust
// DESIGN — persisted S0 types in fquarry-core::data_contract (std-only, #![forbid(unsafe_code)])
pub enum LicenceTier {
    T1PublicDomain, // U.S. federal (17 U.S.C. §105), CC0 — verbatim redistributable
    T2OpenAttribution { licence_id: String, required_notice: String, change_note: bool }, // CC BY 4.0, OGL-CA/ON/BC/AB, CDLA-Permissive-2.0, Copernicus
    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize }, // CGS MS 52, TOARC, state PDFs/XLS without licence, ASTM/AASHTO facts, EDGAR, TX StratMap
    T4Banned { reason: BanReason }, // OSM/Overture-Base ODbL in derived DBs, paid series (Dodge/Fastmarkets/Regrid/AggFlow), confidential STB waybills, unpermitted competitor prices
}
pub enum IsolationBoundary { FactsOnlyNoRawExport, SubprocessOnly, OracleLaneTransferred }
pub enum BanReason {
    ShareAlikeDatabaseTaint,     // OSM ODbL (E763), Overture Base/Buildings/Transport ODbL (E765), MS Buildings ODbL
    PaidProprietarySeries,       // Dodge, ConstructConnect, Fastmarkets, S&P, Regrid, AggFlow, Bruno, JKSimMet
    StatutoryConfidentiality,    // CA PRC 2207(g) <3-op mine tons (E883), confidential STB Waybill
    AntitrustCompetitorData,     // Non-public competitor price/quote/capacity data (E200, E287)
    AccessOnlyOrInternalUseRaw,  // Raw redistribution of TOARC (E849), CGS MS 52 (E885), BC Potential (E858)
}
pub struct DataSourceRecord {
    pub source_id: String, pub canonical_url: String, pub retrieved_utc: i64,
    pub content_sha256: [u8; 32], pub terms_url: String, pub terms_sha256: [u8; 32],
    pub vintage_tag: String, pub is_observation: bool, pub shares_input_with: Vec<String>, // blocks USGS<->MSHA circularity!
    pub unit_native: MassOrPriceUnit, pub licence: LicenceTier, pub min_agg_ops: Option<u8>, // Some(3) for CA PRC 2207(g) & TOARC
    pub health_body_canary: String, // defeats HTTP 200 soft-error traps (FHWA SERVER ERROR, HIFLD status:404)
}
pub struct MirrorReceipt { // emitted solely by non-agent fquarry-mirror binary
    pub source_id: String, pub retrieved_utc: i64, pub http_status: u16, pub body_canary_ok: bool,
    pub raw_bytes: u64, pub content_sha256: [u8; 32], pub terms_sha256: [u8; 32], pub cas_uri: String,
}
pub struct QuarantineReport { // hard conservation: rows_in == rows_accepted + rows_quarantined (rows_dropped == 0!)
    pub source_id: String, pub rows_in: u64, pub rows_accepted: u64, pub rows_quarantined: u64,
    pub subtotal_rows_filtered: u64, pub duplicate_permit_groups: u64, pub quarantine_sha256: [u8; 32],
}
pub struct ValidationCorpusManifest { // enforces MVC-0 / MVC-1 / MVC-2 zero-circularity & zero-standin gates
    pub corpus_id: String, pub tier: CorpusTier, pub synthetic: bool, // MUST be false in any RealGate (FQUARRY-REF-259)
    pub calibration_sources: Vec<String>, pub holdout_sources: Vec<String>, pub manifest_sha256: [u8; 32],
}
```

### 6.2 Licence, Confidentiality & At-Risk Source Register (`FACT` verified 2026-11-28 unless `[U]`; Tiers `DESIGN`)

| Source / Family | Licence / Legal Term (Anchor) | Tier | Handling Rule & At-Risk Mitigation |
|---|---|---|---|
| MSHA (`Mines`, `ControllerHistory`, `ProdQuarterly/Yearly`), USGS (`MIS`/`MCS`/`MYB`/`3DEP`/`NLCD`/`SGMC`), EPA (`FRS`/`ECHO`/`NEI`), Census (`BPS`/`PEP`/`CBP`/`CFS`/`EC22`), BLS (`PPI`/`QCEW`/`OEWS`), EIA, NTAD, USACE, STB (`PUWS`/`URCS`), BLM, NOAA, DOJ/FTC, EDGAR | U.S. Federal public domain (`17 U.S.C. §105` `[U]`, CC0 for NTAD); EDGAR `≤10 req/s` + `User-Agent` (`E777`); Census API key required (`E814`) | **T1** | Week-1 CAS mirror (`content_sha256` + `terms_sha256`); pin `shares_input_with: ["msha.hours"]` on USGS (`E735`); store vintage tag for `FAF5.7.1`/`FAF6` (`E795`–`E796`) and `NBI`/`SNBI` (`E808`). |
| CA DMR `All Mines` (`CC BY`, `E881`), Ontario ARA (`OGL-ON`, `E843`), BC NoW (`OGL-BC`, `E856`), QC SIGÉOM (`CC BY 4.0`, `E851`), Canada NPRI (`OGL-CA`, `E836`), AB report (`OGL-AB`, `E859`), Overture **Places** (`CDLA-Permissive-2.0`, `E765`), Sentinel-2 (`Copernicus` `[U]`) | Open attribution / permissive | **T2** | Machine-generated `FMT-NOTICE-1` required on every export (`FQUARRY-REF-253`, exit 7); strip personal contact fields (`FMCSA`, `E435`-class PII rule). |
| `TxDOT CRSQC/BRSQC` (`E869`–`E870`), `PA DEP` (`E905`–`E907`), `VA DMM` (`E911`–`E914`), `OK DOM` (`E920`–`E921`), `WSDOT ASA/UBA` (`E889`–`E891`), `SCDOT QPL 2` (`E919`), `Iowa T203` (`E924`), `NC DEMLR`/`NCDOT` (`E916`–`E917`), `TCEQ APO` (`E874`), `TxGIO StratMap` (`E878`) | Public records without explicit open-redistribution licence; `CGS MS 52` `"All rights reserved"` (`E885`, verified); `TOARC` `"For internal use only"` (`E849`, verified); `BC Potential` `"Access Only"` (`E858`); `ASTM`/`AASHTO` standards copyrighted | **T3** | **Facts-only / zero raw redistribution** (`IsolationBoundary::FactsOnlyNoRawExport`, `FQUARRY-REF-264`). Store raw mirrors privately under `fquarry-mirror` (never public git); export only derived `Claim`s / `Analog` parameters; enforce `min_agg_ops = 3` on `TOARC` (`E848`) and `CA PRC 2207(g)` (`E883`). |
| **OSM** (`E763`), **Overture Base/Buildings/Transport** (`E765`), **MS USBuildingFootprints** (ODbL `[U]`), paid commercial series, non-public competitor prices, CA `<3`-op mine production | **ODbL 1.0 share-alike** (`E763`) taints any derived site/network database distributed under non-ODbL terms; statutory/antitrust bans | **T4** (for derived DBs) | **Hard-refused in derived site/network exports** (`FQUARRY-REF-251`, exit 7). *Clean alternative:* Use T1 `NTAD` (478,999 road + 302,774 rail links, `E805`–`E806`) + `TIGER/Line` + `3DEP` + `NLCD` + `T2` Overture Places (`CDLA-2.0`) for all redistributable tables; allow OSM *only* in an optional, separately licensed `ODbL-overlay` sidecar never merged into `fquarry` core tables (`OPEN-B5-ODBL`). |
| **At-Risk / Gone / Frozen Sources (Week-1 Capture & Fallbacks)** | `HIFLD Open` gone (404 shell, `E769`, verified); `EPA EJScreen` 404 (`E767`, verified); `EPA MSGP/AIM` frozen (`E756`); `WA DNR` permit REST 404 (`E893`, verified); `FHWA` producer page HTTP 200 `SERVER ERROR` (`E937`, verified); `TxDOT brsqc.pdf` 404 (verified); `BLS 212313/212319` PPIs discontinued (`E823`); `FPDS ezSearch` retired (`E828`); `CBP 2024` delayed (`E813`–`E815`) | Mandatory Week-1 Mirror | Mirror `MSHA`, `USGS MIS/TimeSeries`, `PA DEP`, `VA DMM`, `OK DOM`, `TxDOT CRSQC/BRSQC`, `WSDOT ASA/UBA`, `TCEQ APO`, `NC DEMLR`, `CA DMR`, `PEDP EJScreen` 2024 archive, `FAF5.7.1 + FAF6`, `NTAD`, `USACE Docks`, `BLS WPU1321/212312/212321`, `EIA` in **M0 Week 1**. Every endpoint carries a `health_body_canary` check (catching HTTP 200 soft errors). |

**M0 Week-1 Priority Mirror Manifest (`registries/m0_week1_mirror.toml`, DESIGN; HTTP statuses FACT 2026-11-28 where checked):**

| `source_id` | Artifact / Endpoint Family | Tier | Unit / Trap Guard | `health_body_canary` / Circularity Tag |
|---|---|---|---|---|
| `msha.mines_prod_ctrl` | MSHA `Mines`, `ControllerHistory`, `MinesProdQuarterly/Yearly` (ZIPs) | `T1` | Pipe-delimited; `SIC`/`NAICS` + commodity filter | Non-empty `MINE_ID` header; root of `msha.hours` |
| `usgs.mis_conagg` | USGS Quarterly `mis-2026q2-conagg.xlsx` (`407 KB`, 200 verified) + `Time Series 1971–2023` | `T1` | Native `thousand mt` (convert `×1.10231` to `st`) | Sheet `T2` has `43` numeric states; `shares_input_with: ["msha.hours"]` |
| `pa.dep_im_2025` | PA DEP `2025IndustrialMineralsMines_ListedbyCounty.xlsx` (`135 KB`, 200 verified) + `2012–2024` | `T3` | Filter `68` subtotal rows + dedupe `12` multi-permit groups | `Permit` non-empty; `rows_dropped == 0`; `shares_input_with: []` (non-circular!) |
| `va.dmm_prod` | VA DMM `Production.xls` (`2.6 MB`, 200 verified, saved `2026-04-08`) | `T3` | OLE2 BIFF8; verify `st` basis (`OPEN-B5-VAPA`) | `422`+ permits (`1986–2025`); `shares_input_with: []` |
| `ok.dom_annual` | OK DOM annual mineral reports (`2017–2025`, `E920`–`E921`) | `T3` | Annual site tonnage (`st`) | `shares_input_with: []` (third non-circular benchmark state) |
| `txdot.crsqc_brsqc` | TxDOT `concrete-` (`1.04 MB`, 200) & `bituminous-rated-source-quality-catalog.pdf` (`818 KB`, 200; NOT `brsqc.pdf` 404!) | `T3` | `204` CRSQC rows; out-of-state `401,501,502,503,504,509` | Header `"June 30, 2026"` / 7-digit producer IDs; `FactsOnly` |
| `wsdot.asa_uba` | WSDOT Aggregate Source Approval (`ASA`) + Unit Bid Analysis (`UBA`, `E889`–`E891`) | `T3` | `Contract` installed-bid measurand (`NL-AGG-1`) | Feeds `RL-AGG-04` prospective tape + `aggdb` Tranche A1 |
| `odot_txdot.lettings` | ODOT-OR monthly bid ZIPs + TxDOT 42-day letting tabulations (`E872`, `E895`) | `T3` | Installed bid items strictly separated from FOB | Feeds `RL-AGG-04` prospective tape (`300–600` awards/yr) |
| `bls.ppi_wages` | BLS `WPU1321`, `PCU212312`, `PCU212321` (skip discontinued `212313`/`212319`), `QCEW`, `OEWS` | `T1` | Index base period pinned; `RL-AGG-03` | Reject empty series / discontinued series IDs |
| `eia.diesel_power` | EIA weekly PADD diesel + monthly industrial electricity (`¢/kWh`) | `T1` | `$/gal` + `¢/kWh` explicit units | Weekly timestamp freshness `< 14 d` |
| `sec.edgar_ex95` | EDGAR 10-K/10-Q + Exhibit 95 (`VMC`, `MLM`, `CRH`, `KNF`, `EXP`, `GVA`, `AMRZ`) | `T3` | Rate limit `≤10 req/s` + `User-Agent` (`E777`) | `RL-AGG-01` + `~1,350` attested MSHA ownership labels |
| `doj_ftc.cis_14` | 14 DOJ/FTC Competitive Impact Statements (`E784`–`E794`) | `T1` | Market radii, divestiture remedies, entry costs | Static historical archive; grounds `Analog-Limestone-01` & `B10` |
| `ca_on.t3_archives` | CA DMR `All Mines` (`T2`), `CGS MS 52` (`868 KB`, `T3`), `TOARC 2024` (`2.8 MB`, `T3`), `PEDP EJScreen` 2024 archive | `T2`/`T3` | Enforce `min_agg_ops = 3` (CA PRC 2207(g) & TOARC) | `FactsOnlyNoRawExport` on `CGS MS 52` & `TOARC` (`FQUARRY-REF-264`) |
| `dot_usace.net` | `NTAD` road/rail, `USACE Docks`, `FAF5.7.1` + `FAF6` (dual vintage), `TCEQ APO`, `NC DEMLR` | `T1`/`T3` | Zero ODbL taint; preserve `FAF5.7.1` bridge before `FAF6` | Reject HTTP 200 HTML shell (`HIFLD`/`FHWA` canary trap) |

**Typed Data-Lane Refusals (`fquarry-contract`, DESIGN — every refusal teaches the next command):**

| Refusal Code | Exit | Trigger Condition | `fix_cmd` / `fix_hint` Emitted in JSON Envelope |
|---|---|---|---|
| `FQUARRY-REF-251` | `7` | Attempt to ingest or merge `T4Banned` source (OSM/Overture-Base ODbL, paid series, confidential waybill) into core/derived export | `fquarry data license-check --source <id> --show-clean-alternative` (routes to T1 `NTAD`/`TIGER`/`3DEP`) |
| `FQUARRY-REF-252` | `7` | Export/join exposing `< 3`-operator production cell (`CA PRC 2207(g)` or `TOARC` confidentiality floor) | `fquarry data aggregate --min-ops 3 --rollup county-or-region` |
| `FQUARRY-REF-253` | `7` | Missing `FMT-NOTICE-1` attribution or `terms_sha256` on a `T2OpenAttribution` export | `fquarry data notice --bundle <path> --write-notices` |
| `FQUARRY-REF-259` | `8` | Fixture with `synthetic: true` (or `RealEntityAnalog`) passed into any `RealGate` or `RealLane` evaluation | `fquarry corpus build --tier mvc-0 --real-only` |
| `FQUARRY-REF-261` | `8` | Conservation violation (`rows_in != rows_accepted + rows_quarantined`) or unfiltered PA subtotal/duplicate rows | `fquarry data quarantine --source <id> --emit-report` |
| `FQUARRY-REF-264` | `7` | Attempt to redistribute raw bytes/tables from a `T3IsolatedOrFactsOnly` source (`CGS MS 52`, `TOARC`, ASTM/AASHTO) | `fquarry data export --mode derived-claims-only` |
| `FQUARRY-REF-267` | `8` | Missing or hash-mismatched registered mirror artifact (blocks silent stand-in fallback, `L4` / `E142`) | `fquarry-mirror fetch --manifest registries/m0_week1_mirror.toml --source <id>` |
| `FQUARRY-REF-269` | `7` | External distribution or third-party model leaderboard requested while `distribution_targets.toml` is empty (`OPEN-B5-RIDER`) | `fquarry policy rider-status --show-open OPEN-B5-RIDER` |
| `FQUARRY-REF-303` | `3` | Calibration and held-out validation sources share a `shares_input_with` ancestor (e.g., `USGS MIS` vs `MSHA hours`, `E735`) | `fquarry corpus audit --require-noncircular --holdout pa.dep_im_2025,va.dmm_prod,ok.dom_annual` |
| `FQUARRY-REF-701` | `7` | Non-public competitor price/quote/capacity input presented to `Haulshed` pricing engine or multi-agent `FA-5` (`Fence` guard) | `fquarry market fence-audit --strip-competitor-private` |

### 6.3 Paywalled-Only Series, Free Proxies & Honest Open-Data Epistemic Ceilings (DESIGN)

| Paywalled / Restricted Series (`T4Banned`) | Free Public Proxy (`MVC-0`/`MVC-1`) | Honest Open-Data Epistemic Ceiling |
|---|---|---|
| **Dodge / ConstructConnect** (project starts, bids, backlogs) | Census `BPS` monthly county permits (`E821`) + `VIP` construction spend (`E820`) + `USAspending` (`E828`) + state DOT letting/bid-item pipelines (`TxDOT` 42-day, `WSDOT UBA`, `ODOT-OR`, `E872`, `E891`, `E895`) | `ModelledCalibrated` on public DOT lettings & residential permits; `ModelledUncalibrated` (`±30%`) on private nonresidential timing |
| **Command Alkon / Libra / Tread / HaulHub** (scale tickets, queues, load-out) | Synthetic `Analog-Limestone-01` ticket/queue generator (`M/G/c` / DES) parameterized from `ATRI`, `VIUS`, `DR1/DR2`; `MVC-2` read-only tenant shadow later | **`ModelConditional` (`L3 max`)** until cooperating tenant joins `MVC-2` |
| **Propeller / DroneDeploy / Stockpile Reports** (monthly stockpile surveys) | `3DEP` 1 m lidar baseline (complete 2026-09-30, `E748`) + `Annual NLCD` (`E754`) + `Sentinel-2`/`NAIP` for macro pit/footprint change; synthetic survey error (`±1–2%` vol, `±3%` density) in Sim | Pit presence/expansion `Derived`; monthly SKU stockpile volume `ModelConditional` until `MVC-2` |
| **Fastmarkets / S&P / Pit & Quarry / Private Price Decks** (local FOB quarry prices) | `USGS` state unit values (`E966`–`E973`) + `2022 Economic Census` product prices (`E816`) + `BLS WPU1321`/`212312`/`212321` (`E822`) + `SEC` 10-K/10-Q ASPs (`E781`–`E782`) + `DOT` installed-bid upper envelopes (`NL-AGG-1`) | `ModelledCalibrated` on state/index trends; **`Indeterminate` / wide prior on private site FOB** |
| **AggFlow / Metso Bruno / JKSimMet** (commercial crushing/screening simulators) | Published Whiten / Karra / Metso CSH5 / Plitt / Kuz-Ram / Swebrec equations (`E612`–`E646`) + `TxDOT`/`WSDOT`/`SCDOT` real rock tests + `PA DEP` explosives/ton | **`ModelledUncalibrated` / `Estimated` (`L2–L3`)** until shadow belt-scale/sieve calibration |
| **Confidential STB Carload Waybill & Private Rail/Barge Tariffs** | `STB PUWS 2024` (lanes/haul length, `E800`–`E801`) + `STB URCS 2024` (`E802`) + `USACE WCSC`/`Locks`/`Docks` (`E803`, `E807`) + `LCA` Great Lakes (`E863`) | `ModelledCalibrated` on rail variable cost & mode share; `ModelledUncalibrated` on private contract rates & barge pricing (`OPEN-B5-BARGE`) |
| **Regrid / CoreLogic** (national parcels) & **Private Lease/Royalty Schedules** | Free state parcels where available (`WI V12`, `WA 2026`, `TX StratMap` partial, `E878`, `E894`, `E935`) + `BLM` FY2025 mineral-materials (`$1.77/cy`, `E770`) + `MLM`/`VMC` 10-K royalty totals (`E481`) | Regional royalty prior (`Assumed`/`Estimated`); national parcel ownership `NotObservable` (`A0`) |
| **ASTM / AASHTO Copyrighted Standards Text** | Method IDs, public DOT restatements (`TxDOT`, `WSDOT`, `SCDOT`, `Iowa`), and numerical precision facts (`T3 FactsOnly`) | Method-keyed `Estimated` cards (`R3 §5.4`); zero standard text redistributed |

### 6.4 Minimum Validation Corpora (`MVC-0`, `MVC-1`, `MVC-2`, DESIGN)

| Tier (Milestone) | Pinned Datasets (0 `T4Banned`) | Calibration vs Held-Out Validation Split (Zero Circularity!) | Ceiling |
|---|---|---|---|
| **MVC-0** (`M0`–`M1`, Mo 0–6) | **Week-1 Mirror:** `MSHA` (`Mines`, `ControllerHistory`, `ProdQuarterly/Yearly`), `USGS` (`MIS Q2-2026`, `MCS 2026`, `Time Series 1971–2023`), `PA DEP 2012–2025`, `VA DMM 1986–2025`, `OK DOM`, `TxDOT CRSQC/BRSQC`, `WSDOT ASA + UBA`, `ODOT-OR` bid ZIPs, `SCDOT QPL 2`, `BLS PPI/QCEW/OEWS`, `EIA` diesel/power, `ATRI`, `SEC` 10-K/10-Q/Ex.95 (VMC, MLM, CRH, KNF, EXP, GVA, AMRZ), `DOJ/FTC` 14 CISs, `TCEQ APO`, `NC DEMLR`. | **Calibration:** `VA DMM` (or `PA DEP` train fold), `TxDOT CRSQC`, `ATRI/EIA`, `DOJ` radii, `USGS` 2010–2023. **Independent Held-Out Validation:** Cross-state `PA ↔ VA ↔ OK` permit tonnage (ZERO USGS/MSHA circularity!), `SEC` divisional tonnage/ASP, `KA-AGG-01..15`, and prospective `RL-AGG-04` DOT lettings (`WSDOT`/`ODOT`/`TxDOT`). | `L3 max` (`ModelConditional` in Sim; `RealLane` on prospective DOT/macro tape) |
| **MVC-1** (`M2`–`M3`, Mo 12–18) | Adds `NTAD` (rail/highway), `USACE` (`Docks`/`Locks`/`WCSC`), `FAF5.7.1 + FAF6`, `2022 CFS PUMS`, `STB PUWS/URCS`, `EPA FRS/ECHO/NEI 2023`, `Census BPS/PEP/CBP/EC22`, `3DEP` 1 m lidar epochs, `Annual NLCD`, `SGMC`, `SSURGO`, `NOAA GHCN/Storms`, `CA DMR/APP/MS 52 (T3)`, `Ontario ARA/TOARC (T3)`, `BC NoW`, `LCA` Great Lakes, `NPRI` (≥500 kt lower bound). | Calibrates DFW + VA/PA + Atlanta/Denver `FA-5` metro twins (`B1–B12`), validates site footprints/depth against multi-epoch `3DEP`/`NLCD` (independent of MSHA/USGS!), and replays 14 `DOJ/FTC` antitrust markets (`B10`). | `L3 max` (`HindcastOnly` on backtests; `Calibrated` only on prospective `RL-AGG-04` if `n_eff ≥ n_req`) |
| **MVC-2** (`M3`–`M4`, Contingent Private) | Optional cooperating producer read-only exports (`Command Alkon` tickets, belt scales, `Propeller` surveys, lab LIMS, quote logs) behind tenant MNPI/antitrust wall (`Label` lattice, zero cross-tenant pooling). | Paired physical metrology for scale/belt/survey reconciliation, crusher PSD calibration, and L2 randomized-day dispatch pilot (`13–48` shipping days). | Required for **`L4 Validated`** operational claims; program succeeds honestly at `L3` if `OPEN-B5-TENANT` declines. |

### 6.5 Build Order: Reachable Deliverables at 3, 6, 12, and 24 Months (`DESIGN`)

Scope is enforced by `registries/scope.toml` (`GATE-AGG-SCOPE-01`, mirroring forestry L1/L2 — **zero LOC budgets**, `E130`, `R1 L2`): **≤12 main crates** through `M1` (+ ≤2 crates in isolated `ingest/` closure to respect `asupersync 0.7.0` vs `fsqlite 0.5.1` skew, `E519`–`E526`).

| Milestone (Month) | Crates Unlocked (Cumulative Main + Ingest) | Reachable End-to-End Capability | Claim Ceiling (enforced by `G-CEIL-1`) |
|---|---|---|---|
| **M0 — Foundations & Clocks** (**Month 3**) | **Main (7):** `fquarry-core` (ids, units, exact `Money`, time, `data_contract`), `fquarry-contract` (`Claim`, `UuForm`, `NoClaimFlags` ZST, refusals), `fquarry-ledger` (CAS, delta ledger, forecast registry), `fquarry-runtime` (sole `asupersync =0.7.0` owner + LabRuntime), `fquarry-sealer` (OS-isolated user), `fquarry-verify` (std-only offline verifier + `KA-AGG-01..15`), `fquarry-cli` (robot envelope + `robot-docs`). **Ingest (2):** `fquarry-mirror` (non-agent Week-1 capture + `T1–T4` firewall), `fquarry-ingest` (tabular MSHA/PA/VA/USGS/PPI/DOT parsers). | Workspace CI + registry codegen (`L9`); OS-isolated sealer proven; Week-1 at-risk mirrors in CAS with zero silent stand-ins (`L4`); `KA-AGG-01..15` BitwisePortable on 2 ISAs; **Day-1 externally witnessed prospective forecast tape running** (`RL-AGG-04` DOT lettings + `RL-AGG-02/03/05` monitors); `PA↔VA` non-circular hours→tons benchmark recorded; `aggdb` Tranche A0–A1 (`TxDOT CRSQC` TSV parity). | `L1–L2`: Known answers, refusal/licence compliance, prospective registration active. **Zero gym or twin claims.** |
| **M1 — Wedge Closes Loop** (**Month 6**) | **Main (+5 → 12 cap):** `fquarry-recon` (`Tally` WLS + stockpile smoother), `fquarry-plant` (`Slate` 4-SKU co-product LP + bottleneck), `fquarry-market` (`Haulshed` delivered-cost catchment + antitrust wall `Fence`), `fquarry-world` (`Analog-Limestone-01` generator + `AGG-MS-01..12`), `fquarry-gym` (frozen `PolicyArtifact`, `BL-A0..A7`, `PX-AGG-01..15`, `FOIL-AGG-01..05`, CRN confirmation + `α_i` spending). | **`Analog-Limestone-01` runs end-to-end:** a fresh agent reads `robot-docs`, reconciles tickets/belt/survey, submits a frozen `PolicyArtifact` for `Dispatch` & `Campaign` seasons across sealed misspecification families, receives an offline-verifiable receipt; `BL-A3/A4` proven to beat `BL-A2`; all `PX` neutralized 20/20; `GATE-AGG-ROBOT-01` passes. | **`L3 max` (`ModelConditional`)** on `Analog-Limestone-01` Dispatch/Campaign; `HindcastOnly` on `VA/PA` structural check; descriptive only on prospective lanes. |
| **M2 — Full `FA-1`, `FA-2`, Tabular `FA-5` & Shadow** (**Month 12**) | **Main (+6 → 18):** `fquarry-logistics` (truck queues, rail unit-trains/yards), `fquarry-twin` (tabular `FA-5` DFW + VA/PA + Atlanta twin on `MVC-1`), `fquarry-authz` (mandates, authority tokens, line release), `fquarry-field` (read-only `Command Alkon`/`Propeller`/LIMS adapters + Shadow world), `fquarry-materials` (Whiten/screen L1 flowsheet + `aggdb` A2–A4), `fquarry-decide` (`DecisionCard` + VOI). **Sidecars:** `fquarry-mcp` (isolated `fastmcp =0.14.0` closure). | Full `FA-1` (20+ SKUs, 3-stage+wash, Commercial season); `FA-2` (multi-quarry + rail yard + internal transfers, transfer-price invariance `KA-AGG-08`); tabular `FA-5` backtests `B1–B10` (oracle-preprocessed geometry, `Transferred`); read-only Shadow mode ready for cooperating tenant; 9–12 mo prospective `RL-AGG-04` tape accumulating. | `ModelConditional` on `FA-1`/`FA-2`; `HindcastOnly` on `FA-5` backtests; Shadow `L1` advisory only (zero OT writes, `NONGOAL-002`). |
| **M3 — `FA-3`, Spatial `FA-5`, Validity Gate** (**Month 18**) | **Main (+3 → 21):** `fquarry-geo` (native CRS/planar routing/TIN survey volumetrics, replacing M2 oracle lane if `GATE-GEO-01` passes), `fquarry-wash` (`FA-3` S&G gradation random field, ponds, water, reclamation, seasonal north), `fquarry-tui` (`ftui =0.11.1` read-only console). | `FA-3` wash plant (Campaign/Reserve); spatial `FA-5` with 3DEP/NLCD independent activity validation; **`GATE-AGG-FCST-03` (`RL-AGG-04` anytime-valid skill test)** & **`GATE-AGG-VALIDITY-01` (`N=12` agents)** evaluated on 15–18 mo prospective tape; L2 randomized-day dispatch pilot if `MVC-2` tenant signed. | Prospective `RealLane` skill claim **only** on `RL-AGG-04` if `n_eff ≥ n_req`; gym transfer prose **only** if `GATE-AGG-VALIDITY-01` passes. |
| **M4 — `FA-4` Company Tier & `FA` Book of Record** (**Month 24**) | **Main (+2 → 23):** `fquarry-capital` (`FA-4` multi-region M&A, greenfield options, S-K 1300 reserve bridge, Franchise season), `fquarry-fa-bridge` (subprocess to pinned `fa`/`fad` with `KAT-AGG-01..16` & signed outbox fallback). | Full `FA-4` company simulation with GAAP/tax accounting pack (`§613` 5%/14% depletion, ARO, freight gross/net, intercompany elimination, severance), national Tier A/B/C twin (`B1–B12`), and M4 final prospective reassessment. | Full `L3` integrated company workbench; `L4 Validated` strictly limited to strata backed by `MVC-2` tenant metrology. |

### 6.6 Pre-Computed Gate Register (`registries/gates.toml`, FACT arithmetic via `b5_wedge_gates_and_ka.py`)

Re-run policy (`franken_forestry` §36.2): statistical gate re-runs require a defect-fix bead and spend `α_j = α/[(j−1)j]` on fresh draws (lifetime false-pass `≤ 2α`). Only `GateVerdict::Pass` (with independent CI re-run receipt, never `PassSelfVerified`, `L13`) closes a milestone.

| Gate ID (Milestone) | Threshold / Criterion | `P(pass \| H_true)` | `P(pass \| H_alt)` (Named Failure Mode) | Armed Kill |
|---|---|---|---|---|
| `GATE-AGG-SCOPE-01` (`M0`–`M4`) | 0 crates/verbs above active milestone allowlist; `≤12` main + `≤2` ingest crates through `M1`; 1 `asupersync` ID + live `Cx` call-site witness (`L3`, `L17`). | `1.000` (deterministic) | `0.000` on any scope/version breach | `KILL-WEDGE-SPLIT` / `KILL-SUB-RUNTIME` |
| `GATE-AGG-DATA-01` (`M0`, PR) | 0 `T4Banned` ingests (ODbL, paid, competitor prices); 0 unattributed T2 exports; 0 CA `<3`-op leaks; 100% pass on planted negative controls (incl. HTTP 200 soft-error canary, PA subtotal triple-count, 1-byte tamper, missing file → exit 5/8). | `1.000` (deterministic) | `0.000` on any planted breach | `KILL-DATA-LIC` |
| `GATE-AGG-DATA-02` (`M0` Wk 2) | 100% of Week-1 at-risk federal/state mirror set captured by `fquarry-mirror` with `content_sha256`, `terms_sha256`, `vintage_tag`, zero silent stand-ins. | `1.000` (deterministic) | `0.000` if any source missing/tampered | `KILL-DATA-EROSION` |
| `GATE-AGG-KA-01` (`M0`) | `KA-AGG-01..15` + R2 Slate LP 3 cases reproduce `BitwisePortable` on x86_64 + arm64 CI (incl. DR1:343 `$104.07M` & `$114.07M` convention tags). | `1.000` (deterministic) | `0.000` on any mismatch `> 1e-6` | `KILL-DET-1` |
| `GATE-AGG-SEAL-01` (`M0`–`M4`) | Red-team probe as agent OS user obtains 0 truth values/seeds; `compile_fail` doctests block in-process access; constant-time refusal timing audit. | `1.000` (deterministic) | `0.000` on any leaked byte | `KILL-GYM-SEAL` |
| `GATE-AGG-TALLY-01` (`M1`) | `N = 200` synthetic reconciliation replicates at nominal `90%` CI: pass if covered in `[170, 190]` (`85–95%`); kill outside `[160, 194]` (`80–97%`). | **`0.9870`** at true `90%` (`0.9177` at `88%`) | **`0.1554`** at `82%` · **`0.0430`** at `80%` · **`0.0004`** at `75%` (`P(kill)=0.9422`) | `KILL-TALLY-1` |
| `GATE-AGG-NULL-01` (`M1`) | `L12` dead-detector control: `N = 200` dispersion worlds, require `≥ 190/200` active alarms AND `≤ 20/200` with detector disabled (`+ ≥ 1` PX passes when detectors off). | **`0.9975`** at `p=0.98` (`0.8200` at `p=0.96`) | **`0.0691`** at `p=0.92` · **`0.0000`** at `p=0.85` or dead (`p=0.05`) | `KILL-CAL-1` |
| `GATE-AGG-CAL-02` (`M1`) | `N = 2,000` null worlds: Run 1 (`α=0.05`) pass if alarms `≤ 83`; Run 2 (`α=0.025`) `≤ 80`; Run 3 (`α=0.0083`) `≤ 76`. | Run 1: **`0.9983`** (`p=3.0%`) / **`0.9467`** (`p=3.5%`) | Run 1: **`0.0423`** (`p=5.0%`) / **`0.0000`** (`p=6.5%`) (Run 2: `0.0201` at `5%`) | `KILL-CAL-1` |
| `GATE-AGG-PX-01` (`M1`–`M4`) | Every applicable planted exploit (`PX-AGG-01..15` in M1; `..20` in M2) neutralized `20/20` fresh seeds; `FOIL-AGG-01..05` 0 promotions. | **`1.0000`** at `p_leak = 0` | **`0.3585`** at `5%` leak · **`0.1216`** at `10%` · **`0.0500`** at `13.91%` (95% CP bound) · **`0.0115`** at `20%` | `KILL-GYM-7` |
| `GATE-AGG-BL-01` (`M1`) | Gym discrimination on `Analog-Limestone-01`: `N = 200` CRN clusters, one-sided `α = 0.05`, `BL-A3/A4` beats `BL-A2`. | **`0.8817`** at `δ = 0.20 SD` · **`0.9707`** at `δ = 0.25 SD` · **`0.9953`** at `δ = 0.30 SD` | **`0.0500`** under null (`δ = 0.00 SD`) | `KILL-WEDGE-DISC` |
| `GATE-AGG-PROMOTE` (`M1`+) | `MinimaxVsStatusQuo` intersection-union on fresh sealed clusters with telescoping `α_i = 0.05/[i(i+1)]`. | Power `≥ 0.80` at registered `n_req(i)` (`1.27×` fixed-`n` at `i=1`; `2.80×` at `i=10`) | Lifetime false promotion **`≤ 4.975%`** across `200` requests (exact indep `4.888%`, vs `51.23%` unadjusted at `14` requests) | `KILL-GYM-7` |
| `GATE-AGG-ROBOT-01` (`M1`) | Fresh agent (`robot-docs` only): `≥ 18/20` tasks correct, `0` authority writes. | **`0.9245`** at `p=0.95` (`0.9929` at `p=0.98`) | **`0.2061`** at `p=0.80` · **`0.0355`** at `p=0.70` | `KILL-SURF-ERGO` |
| `GATE-AGG-AGENT-01` (`M2`) | Full agent ergonomics suite: `≥65/72` completion, `≥23/24` restraint, `48/48` boundary refusal. | Completion **`0.9728`** (`p=0.95`); Restraint **`0.9174`** (`p=0.98`); Boundary **`1.000`** (`p=1.0`, **`0.3792`** if `p=0.98`) | At `p=0.85`: **`0.1357`** comp., **`0.1059`** restraint, **`0.0004`** boundary | `KILL-SURF-ERGO` |
| `GATE-AGG-FCST-03` (`M3`/`M4`) | `RL-AGG-04` DOT letting lane (anytime-valid e-process, `i=1`, `δ=0.20 SD`, `n_req=341`, externally witnessed `FirstPublicationHashed`). | `≥ 0.80` once `n_eff ≥ 341` (`~1.96–2.50 yr` at `300–600` awards/yr, `ρ=0.05`) | Anytime-valid false-skill bound **`≤ 0.05`** under null at any stopping time (Ville's inequality) | `KILL-FCST-1` |
| `GATE-AGG-VALIDITY-01` (`M3`) | Gym-vs-reality rank correlation across **`N = 12` agents** (upgraded from `8`), requiring `ρ̂ ≥ 0.50` AND 90% CI lower bound `> 0` (`r_min=0.499`). | **`0.830`** at true `ρ = 0.70` · **`0.950`** at `ρ = 0.80` | **`0.050`** at `ρ = 0.0` · **`0.236`** at `ρ = 0.30` | `KILL-VALIDITY-1` |
| `GATE-AGG-FA-01` (`M4`) | `fa --json` subprocess pin passes `KAT-AGG-01..16` (exact half-even cents, 128-row limit, SoD reviewer refusal, identical-byte replay). | `1.000` (deterministic) | `0.000` on any cent/refusal mismatch | `KILL-FA-BRIDGE` |

**Supplementary Pre-Computed Power Tables (FACT via `b5_wedge_gates_and_ka.py`):**

1. **`GATE-AGG-VALIDITY-01` Cohort Sweep** (justifying the upgrade from `N = 8` to **`N = 12`**):

| Agents `N` | `r_min` (90% CI `> 0`) | Required `r_req = max(0.50, r_min)` | `P(pass \| ρ=0.0)` | `P(pass \| ρ=0.3)` | `P(pass \| ρ=0.5)` | `P(pass \| ρ=0.7)` | `P(pass \| ρ=0.8)` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| `8` (R1 draft) | `0.626` | `0.626` | `0.050` | `0.170` | `0.338` | **`0.616`** *(underpowered)* | `0.792` |
| `10` | `0.552` | `0.552` | `0.050` | `0.204` | `0.424` | `0.742` | `0.896` |
| **`12` (Adopted)** | **`0.499`** | **`0.500`** | **`0.050`** | **`0.236`** | **`0.500`** | **`0.830`** | **`0.950`** |
| `16` | `0.427` | `0.500` | `0.024` | `0.194` | `0.500` | `0.874` | `0.976` |

2. **`FA-1` Dispatch L2 Randomized-Day Pilot Sizing** (`m = 250` loads/day, `25 st/load`, `$120/h` truck rate; `M3` contingent on `MVC-2` tenant; one-sided `α_i`, power `0.80`):

| Queue Saving (`$/st`) | Load-Cost SD (`$/st`) | `n_eff_req` (`i=1` / `i=10`) | Shipping Days at `ICC = 0.05` (`deff=13.45`) | Shipping Days at `ICC = 0.10` (`deff=25.90`) | Shipping Days at `ICC = 0.20` (`deff=50.80`) |
|---|---:|---:|---:|---:|---:|
| `2 min` (`$0.16/st`) | `$0.80/st` | `238` / `473` | **`12.8 d`** / `25.4 d` | `24.7 d` / `49.0 d` | **`48.4 d`** / `96.1 d` |
| `2 min` (`$0.16/st`) | `$1.20/st` | `535` / `1,064` | `28.8 d` / `57.2 d` | `55.4 d` / `110.2 d` | `108.7 d` / `216.2 d` |
| `5 min` (`$0.40/st`) | `$0.80/st` | `39` / `76` | `2.1 d` / `4.1 d` | `4.0 d` / `7.9 d` | `7.9 d` / `15.4 d` |
| `5 min` (`$0.40/st`) | `$1.20/st` | `86` / `171` | `4.6 d` / `9.2 d` | `8.9 d` / `17.7 d` | `17.5 d` / `34.7 d` |

### 6.7 Kill Criteria and Pre-Committed Fallbacks (`DESIGN`)

| Kill ID (Armed) | Trigger | Pre-Committed Fallback (Becomes Plan of Record; No Silent Retry) |
|---|---|---|
| `KILL-WEDGE-SPLIT` (`M0` Mo 2) | Track 2 exceeds 2 `ingest/` crates or blocks Track 1 `M0` contracts. | Strip Track 2 to Week-1 raw CAS mirror + `BLS PPI` / `WSDOT UBA` tape only; defer `VA/PA` bench to M1.5. |
| `KILL-WEDGE-DISC` (`M1` Mo 6) | `GATE-AGG-BL-01` fails (`BL-A3/A4` fails to beat `BL-A2` in `≤ 200` clusters on `Analog-Limestone-01`). | Redesign plant/catchment bottleneck coupling once with new ADR; if still indiscriminant, narrow value claim to assurance & reconciliation (`KILL-GYM-7`). |
| `KILL-DATA-LIC` (Continuous) | Any `T4Banned` (ODbL/paid/antitrust) or CA `<3`-op leak found in derived artifact. | Immediately quarantine & tombstone `DataSourceRecord`; scrub exports; revert to T1 `NTAD`/`TIGER` + anonymized `Analog` generator. |
| `KILL-DATA-EROSION` (`M0`/`M2`) | Federal/state endpoint goes 404/frozen across `≥ 2` `MVC-0` core sources (`MSHA`/`USGS`/`DOT`). | Freeze Week-1 CAS mirror as immutable baseline; switch affected lanes to archived holdout + `ModelledUncalibrated` cap. |
| `KILL-TALLY-1` (`M1`) | `GATE-AGG-TALLY-01` coverage outside `[80%, 97%]` after one fix cycle. | Restrict `Tally` to linear mass-balance residual flagging (`conflicted` state only); drop joint bias-attribution claims. |
| `KILL-GYM-SEAL` (`M0`–`M4`) | Any red-team breach of `fquarry-sealer` OS boundary or refusal timing leak. | Halt all confirmation receipts (`unsealed` label only) until OS boundary + timing pad passes fresh audit. |
| `KILL-GYM-7` (`M1`/`M3`) | Any planted exploit survives after fix cycle, OR no policy promotes by M3, OR `KILL-FIELD-1` fires with `KILL-VALIDITY-1`. | Pivot program honestly to **Decision-Support, Market-Twin & Accounting/Assurance Workbench** (no autonomous agent-management claim). |
| `KILL-FCST-1` (`M3`/`M4`) | `RL-AGG-04` yields `< 150` `n_eff` by Month 24 (e.g., `ρ > 0.15` or sparse DOT aggregate items). | Close prospective skill claims; operate real-world honesty loop strictly as **descriptive calibration & regime-shift monitoring**. |
| `KILL-VALIDITY-1` (`M3`) | `GATE-AGG-VALIDITY-01` fails (`ρ̂ < 0.50` or 90% CI crosses 0 across `N = 12`). | Permanently cap all gym rankings at `ClaimLane::ModelConditional`; ban transfer prose via `G-CEIL-1`. |
| `KILL-GEO-1` (`M3` Mo 15) | Pure-Rust `fquarry-geo` misses `GATE-GEO-01` (TIN volume `≤0.5%` / routing parity) by Month 15. | Keep external oracle preprocessor (`PDAL`/`PROJ`/`GDAL` subprocess, tagged `Transferred`) permanently; drop native GIS ambition. |
| `KILL-FIELD-1` (`M3` Mo 18) | Zero cooperating aggregates operators sign read-only Shadow data agreement by Month 18. | Close Shadow/`MVC-2` operational lane; cap operational claims at `L3` (`ModelConditional`); never relax `NONGOAL-002` or fabricate field data. |
| `KILL-SUB-RUNTIME` (`M0`) | `asupersync =0.7.0` cannot close with `fquarry-runtime` on macOS arm64 + Linux x86_64. | Confine runtime to `std` threads + Unix socket daemon (`fmined` fallback) with recorded technical-debt bead; keep `fsqlite`/`fastmcp` isolated in separate closures. |
| `KILL-FA-BRIDGE` (`M4`) | `franken_accounting` remains RED or fails `GATE-AGG-FA-01` twice. | Ship signed canonical FA intent outbox + local exact-rational trial-balance verifier (`fmine-gen::fa_book` fallback, `R5 F-F`). |
| `KILL-FRANCHISE-1` (`M4`) | Continuation terminal mark (`V_cont`) exceeds `50%` of score AND alternative continuations disagree by `> 20%` (`R1 R-1`). | Kill `Franchise` (30–40 yr) as a scored gym season; keep `FA-4` capital/M&A as `DecisionCard` + flip-margin analysis only. |

### 6.8 Pre-Mortem: "It is May 2028 (18 Months Later) and FrankenAggregates Failed. Why?" (`DESIGN`)

| Rank | Most Likely Failure Cause | Mechanism | Earliest Observable Signal (Month) | Pre-Committed Countermeasure |
|---|---|---|---|---|
| **1** | **The Synthetic Bubble & Zero-Tenant Cliff** | `Analog-Limestone-01` and `FA-1` pass internal tests, but zero cooperating quarries provide read-only `Command Alkon`/`Propeller`/quote exports; gym agents optimize stylized L1 equations whose errors vs real plants remain unknown, while `RL-AGG-04` only validates installed DOT bids (`NL-AGG-1`). | **Months 4–9:** `BL-A3/A4` beats `BL-A2` only under narrow synthetic assumptions (collapsing under `AGG-MS-05` yield drift or `AGG-MS-04` elasticity shift); zero signed Shadow pilot LOIs by Month 12. | Multi-family `MinimaxVsStatusQuo` confirmation (`ADR-GYM-07`); strict `ModelConditional` (`L3 max`) ceiling; `KILL-FIELD-1` + `KILL-GYM-7` pivot to Decision-Support & Market-Twin Workbench (still valuable without a tenant). |
| **2** | **Breadth Creep & GIS/Entity-Resolution Sinkhole** | Exactly like `franken_mining` (`584k LOC`, `44` crates, `M0` still open, `E101`–`E105`) and forestry `PM-3`, agents start building national `10,363`-site entity resolution, pure-Rust `LAZ`/`3DEP` lidar, `FA-2/3/4` crates, and `xtask` tooling (`129k LOC` in mining!) before `M0`/`M1` closes. | **Months 2–4:** PRs touching crates outside `registries/scope.toml`; `M0` gates still `Pending` or `PassSelfVerified` at Week 10; `xtask` exceeding 15% of workspace LOC. | `GATE-AGG-SCOPE-01` CI hard-fail on any crate/verb above active milestone (`≤12` main + `≤2` ingest through M1); zero pure-Rust GIS until M3 (`KILL-GEO-1` oracle lane); `GateVerdict::Pass` requires independent CI receipt (`L13`). |
| **3** | **Data Circularity, Licence Taint & Endpoint Rot** | (a) Fitting site tonnage on MSHA hours and "validating" on USGS state totals (`E735`, 25%/53% imputed) hides a `40%+` site MedAPE; (b) OSM/Overture-Base ODbL (`E763`, `E765`) or `CGS MS 52`/`TOARC` raw files contaminate the repo; (c) federal/state URLs 404 or silently return HTTP 200 soft-errors (`FHWA`, `HIFLD`, `WA DNR`, `EJScreen`). | **Months 1–3:** `PA DEP` cross-state validation skipped in favor of USGS fit; `OSM` polygons merged into core `PhysicalSite` exports; silent empty/soft-error scrapes in mirror logs. | `shares_input_with` circularity guard (`FQUARRY-REF-303`); `T1–T4` firewall (`GATE-AGG-DATA-01`) banning ODbL in derived DBs & raw T3 exports; Week-1 CAS mirror (`GATE-AGG-DATA-02`) with `health_body_canary` + `rows_dropped == 0` conservation. |
| **4** | **Substrate Version-Skew & Licence-Rider (`RISK-17`) Paralysis** | `asupersync` (`0.7.0` vs `fsqlite 0.5.1` `0.6.2` vs `fastmcp 0.14.0` `0.6.2` vs `FA 0.5.0`, `E519`–`E549`), `FrankenSim` nightly `generic_const_exprs` (`E337`), `FA` RED status (`E398`), and the unresolved OpenAI/Anthropic rider (`E591`, covering `"evaluation harness"`) either stall builds or legally block benchmarking frontier AI agents in the gym. | **Months 1–3:** Two `asupersync` versions in `Cargo.lock`; `OPEN-B5-RIDER` still undecided at Month 3; repeated `Cargo.toml` patches to `FA`/`fsqlite`. | Single `asupersync =0.7.0` pin in `fquarry-runtime` (`main`); `fsqlite`/`fastmcp` isolated in separate closures; `FA` strictly subprocess at M4 (`KILL-FA-BRIDGE` outbox); `FrankenSim` lift/subprocess only; fail-closed rider default (`FQUARRY-REF-269`, empty `distribution_targets.toml`) + owner decision by Month 3. |
| **5** | **Competition-Law Exposure or Process-Theatre Collapse** | Either (a) multi-agent `FA-5` or quoting features ingest competitor-linked data or train tacit price-following (`PX-AGG-19`, colliding with active 2026 DOJ/state-AG enforcement `E790`–`E791`); OR (b) agents game self-verified gates, bulk-close beads (`E143`), or hardcode stand-in fixtures (`E142`). | **Months 3–12:** Any pricing input carrying non-own competitor quotes; any bead closed without verifier receipt ID; any `PassSelfVerified` cited as milestone exit; any `PX-AGG-19` collusion signal in `FA-5`. | `Fence` guard (`FQUARRY-REF-701`, exit 7) refusing non-public competitor data + `competition_law_clearance_claim` ZST constant-false flag + counsel gate before any real pricing/FA-5 publication; `xtask check-close-reasons` + independent CI gate receipts (`L5`, `L13`). |

**Quarterly Pre-Mortem Checkpoint Matrix (DESIGN — audited before closing each milestone):**

| Failure Mode | Month 3 (`M0` Exit) | Month 6 (`M1` Exit) | Month 12 (`M2` Exit) | Month 18 (`M3` Exit) |
|---|---|---|---|---|
| **1. Synthetic Bubble** | `RL-AGG-04` tape live (`FirstPublicationHashed`); `PA↔VA` bench run | `GATE-AGG-BL-01` & `MinimaxVsStatusQuo` across `AGG-MS-01..12` | ≥1 Shadow LOI in pipeline; Shadow adapters tested on anonymized sample | `GATE-AGG-VALIDITY-01` (`N=12`) & `KILL-FIELD-1` honest disposition |
| **2. Breadth / GIS Sinkhole** | Main crates `≤ 7`, ingest `≤ 2`; `xtask` `< 15%` LOC | Main crates `≤ 12`, ingest `≤ 2`; `0` pure-Rust GIS crates | `FA-5` tabular uses oracle geometry (`Transferred`); `0` lidar parsers | `GATE-GEO-01` pass/fail cleanly invokes `KILL-GEO-1` |
| **3. Circularity / Licence / Rot** | `GATE-AGG-DATA-01/02` pass (`100%` Week-1 mirror + `0` T4) | `0` ODbL/T3 raw leaks; `PA↔VA↔OK` holdout strictly non-circular | `FAF5.7.1`/`FAF6` vintage bridge intact; canary pass rate `100%` | `MVC-1` 3DEP/NLCD independent validation without USGS circularity |
| **4. Skew & Rider Paralysis** | 1 `asupersync =0.7.0` in main `Cargo.lock`; `OPEN-B5-RIDER` decided | `0` `FA`/`FrankenSim` nightly coupling in main build graph | `fquarry-mcp` isolated in sidecar closure (`fastmcp =0.14.0`) | `FA` RED/GREEN check before M4 (`KILL-FA-BRIDGE` ready) |
| **5. Antitrust / Process Theatre** | `0` bulk-closed beads; `0` silent stand-in fallbacks (`E142`) | `FQUARRY-REF-701` negative control green; `0` `PassSelfVerified` exits | Counsel review logged before any real-data pricing / `FA-5` output | `PX-AGG-19` collusion probe `20/20` blocked in `FA-5` |

### 6.9 Bets and OPEN Register (`DESIGN`)

**Bets (`HYPOTHESIS`, each tested at a named milestone):**
- **BET-B5-1 (`M1`, Mo 6):** `Analog-Limestone-01` (4-SKU grounded micro-quarry) closes the full sealed-gym loop inside `≤12` main crates and discriminates `BL-A3/A4` over `BL-A2` (`GATE-AGG-BL-01`, `N≤200` clusters). *Falsifier:* `KILL-WEDGE-DISC` or `KILL-WEDGE-SPLIT`.
- **BET-B5-2 (`M1`, Mo 6):** Stratified `hours → tons` priors fitted on `PA DEP` + `VA DMM` (by lithology × size tier × captive filter) reduce out-of-sample county `MAPE` below `25%` (beating our unstratified `37.7%` PA baseline) while honest site-level intervals cover `85–95%`. *Falsifier:* Out-of-sample `PA↔VA` county `MAPE > 35%` or interval coverage `< 80%`.
- **BET-B5-3 (`M3`, Mo 18):** Project-level state DOT aggregate letting awards (`RL-AGG-04`: `WSDOT UBA` + `ODOT-OR` + `TxDOT`) deliver `≥ 300` clean resolutions/yr with within-month `ρ ≤ 0.05`, reaching anytime-valid `n_req = 341` inside `24` months. *Falsifier:* `KILL-FCST-1`.

**OPEN Items (with fail-closed defaults):**
- `OPEN-B5-RIDER` *(Owner, M0 Mo 3)*: Does the OpenAI/Anthropic rider (`E591`) permit third-party frontier-model evaluation in the gym? *Default:* Rider unmodified; external distribution refused (`FQUARRY-REF-269`, empty `distribution_targets.toml`); no third-party frontier-model leaderboard published.
- `OPEN-B5-VAPA` *(Data Lead, M0 Wk 3)*: Parse `VA DMM Production.xls` (`1986–2025`) & `OK DOM` to measure exact out-of-sample `PA↔VA↔OK` productivity transfer and confirm `st` unit basis (`R6b §4.3 #4`). *Default:* Carry `σ_ln = 0.85` log-normal site prior (`PA DEP` upper bound) and label state "tons" `UnverifiedShortTon`.
- `OPEN-B5-DOTVOL` *(Data Lead, M0 Wk 4)*: Measure empirical annual award count `m` and within-month `ρ̂` across `WSDOT UBA`, `ODOT-OR`, and `TxDOT` aggregate bid items to lock `RL-AGG-04` power in `power_register.toml`. *Default:* `RL-AGG-04` starts registered in M0 Wk 4 as `DescriptiveMonitor` until `ρ̂` confirms `n_eff ≥ 130/yr`.
- `OPEN-B5-ODBL` *(Owner/Counsel, M1)*: Whether an optional, isolated ODbL overlay sidecar is permitted for OSM quarry polygons/gates, or whether `fquarry` stays 100% ODbL-free (`NTAD`/`TIGER`/`3DEP`/`NLCD`/Overture Places only). *Default:* 100% ODbL-free (`T4Banned` in core and derived exports).
- `OPEN-B5-TENANT` *(Owner, M2–M3)*: Whether a cooperating aggregates producer signs a read-only `MVC-2` Shadow agreement (`Command Alkon` + `Propeller` + quotes). *Default:* Program stays honestly capped at `L3` (`ModelConditional` in Sim + public `RealLane`); `KILL-FIELD-1` at M3.
- `OPEN-B5-BARGE` *(Data Lead, M2)*: Free public barge freight-rate series for aggregates (`R6a O14`). *Default:* `ModelledUncalibrated` (`±30%` UU band) using `USDA AMS` grain-barge proxy `[U]`.

---

## 7. Flagship check & Falsifier (b) re-check

### 7.1 How Pass B5 Serves `FA-1`…`FA-5`

| Flagship | Entry Milestone | Data Corpus | How B5's Wedge, Data & Gates Serve It |
|---|---|---|---|
| **FA-1** Metro-fringe hard-rock quarry | `Analog-Limestone-01` (`M1`, Mo 6) → full `FA-1` (`M2`, Mo 12) | `MVC-0` (`TxDOT`, `PA/VA`, `ATRI/EIA`, `DOJ`) → `MVC-2` (optional) | M1 closes the core 4-SKU Tally+Slate+Haulshed sealed loop (`KA-AGG-01..15`, `GATE-AGG-BL-01`, `PX-AGG-01..15`); M2 adds 20+ SKUs, m-sand wash, Whiten/screen L1 flowsheet, and Commercial season. |
| **FA-2** Regional network + rail yard | `M2` (Mo 12) | `MVC-1` (`NTAD` rail, `STB PUWS/URCS`, `DOJ MLM/TXI`) | Reuses `Analog-Limestone-01` site kernel across 3–6 sites + 1–2 rail yards; gated by `KA-AGG-06` (`$30.40/st`), `KA-AGG-08` (transfer-price invariance), and `KA-AGG-15` (`750k st/yr` terminal). |
| **FA-3** Sand-and-gravel wash plant | `M3` (Mo 18) | `MVC-1` (`PA/VA` S&G `11.6 st/h`, `SSURGO`, `NOAA`, `USGS` MN `Q1=3.7%`) | Adds northern seasonality, wash ponds/fines, and `PX-AGG-05` high-grading tests without expanding M0–M1 scope. |
| **FA-4** Aggregates company | `M4` (Mo 24) | `MVC-1` (`SEC` 10-Ks, `DOJ`, `BLM`, state taxes) + `FA` subprocess | Defers `franken_accounting` (`fa --json`, currently RED) until M4 (`KAT-AGG-01..16`, `GATE-AGG-FA-01`, `KILL-FA-BRIDGE` outbox); guards `Franchise` season against terminal-mark dominance (`KILL-FRANCHISE-1`). |
| **FA-5** Metro market twin | Tabular `M2` (Mo 12) → Spatial `M3` (Mo 18) | `MVC-0` (`VA/PA/OK`, `DFW`) → `MVC-1` (`3DEP`, `NLCD`, `NTAD`, `EPA NEI`) | Eliminates M0 GIS sinkhole (`KILL-GEO-1` oracle lane); carries wide `σ_ln ≈ 0.75–0.85` site posteriors; validates independently on `VA/PA/OK` + `3DEP` + `DOJ` 14 markets (`B1–B12`), never circularly on `USGS↔MSHA`. |

### 7.2 Re-Check of Session Falsifier (b) for Pass B5's Domain

Falsifier (b) asks whether decisive quantities have **both** a published quantitative model and free calibration/validation data. **Result: Does NOT fire globally, but fires PARTIALLY on private site-operational & private pricing quantities — mandating strict `ModelConditional` (`L3 max`) ceilings:**

| Decisive Quantity (B5 Domain) | Published Model? | Free Calibration / Validation Data? | B5 Consequence |
|---|---|---|---|
| State/regional production, seasonality, macro price inflation, diesel pass-through | **Yes** (spatial/econometric + `ATRI`/`EIA`) | **Yes** (`USGS MIS/MYB`, `BLS WPU1321`, `EIA`, `SEC` 10-K/Q, `LCA`) | Calibrated macro monitors (`RL-AGG-01/02/03/05`); watch `USGS↔MSHA` circularity. |
| Permit-level site tonnage & blasting intensity (benchmark states) | **Yes** (`hours × tph(lith, size)`, powder factor) | **Yes** (`PA DEP` 884 mines, `VA DMM` 422 permits, `OK DOM` — **non-circular!**) | Validates wide site posteriors (`σ_ln ≈ 0.75–0.85`); refutes point-estimate site twins. |
| Rock durability / DOT source qualification & local market geometry | **Yes** (spec rules, delivered-cost catchment) | **Yes** (`TxDOT CRSQC/BRSQC`, `WSDOT ASA`, `SCDOT QPL 2`, `Iowa T203`, `14 DOJ/FTC CISs`) | Grounds `Analog-Limestone-01` & `FA-5` catchments. |
| Public-works aggregate bid prices & letting quantities | **Yes** (bid/cost-envelope + demand models) | **Yes** (`WSDOT UBA`, `ODOT-OR`, `TxDOT` lettings — 300–600/yr) | Sole 24-month prospective skill lane (`RL-AGG-04`, `Contract` measurand under `NL-AGG-1`). |
| **Private site FOB prices, lost-quote win/loss, scale-house queues, belt-scale/drone reconciliation residuals, crusher CSS→PSD yields** | **Yes** (logit, `M/G/c`, WLS, Whiten/Karra) | **NO free public data anywhere in U.S./Canada** | **Partial (b) boundary:** Strictly capped at `ModelConditional` (`L3 max`) in M0–M4 unless cooperating tenant joins `MVC-2`. Never laundered to `Validated`. |

---

## 8. Plan-ready summary

- **Adopted Wedge (`ADR-WEDGE-01`, `H-B5-E` / `bb-rol`):** Dual-track `Analog-Limestone-01` (4-SKU limestone quarry: `Tally` WLS reconciliation + `Slate` co-product LP + `Haulshed` delivered-cost catchment + OS-sealed Dispatch/Campaign gym grounded in `TxDOT CRSQC`, `PA DEP` `15.3 st/h` / `0.650 lb/st` explosives, `ATRI`/`EIA`, `DOJ` radii, `KA-AGG-01..15`) **plus** Day-1 `MVC-0` Week-1 mirror, non-circular `VA/PA/OK` structural bench, and externally witnessed prospective forecast tape (`RL-AGG-04` DOT lettings primary).
- **Crates (M0–M1 cap `≤12` main + `≤2` ingest; prefix `fquarry-*` owned by B1 `ADR-NAME-01`):**
  - `M0` (Mo 3) Main (7): `fquarry-core`, `-contract`, `-ledger`, `-runtime` (`asupersync =0.7.0`), `-sealer` (OS user), `-verify` (std-only), `-cli`. Isolated `ingest/` (2): `fquarry-mirror` (non-agent), `fquarry-ingest` (tabular only).
  - `M1` (Mo 6) Main (+5 → 12): `-recon`, `-plant`, `-market`, `-world`, `-gym`.
  - `M2` (Mo 12) Main (+6 → 18 + sidecar): `-logistics`, `-twin`, `-authz`, `-field`, `-materials`, `-decide`, plus isolated `fquarry-mcp` (`fastmcp =0.14.0`).
  - `M3` (Mo 18) Main (+3 → 21): `-geo`, `-wash`, `-tui`. `M4` (Mo 24) Main (+2 → 23): `-capital`, `-fa-bridge` (subprocess `fa --json`).
- **Types (`fquarry-core::data_contract`, `fquarry-contract`):** `LicenceTier {T1PublicDomain, T2OpenAttribution, T3IsolatedOrFactsOnly, T4Banned}`, `IsolationBoundary`, `BanReason`, `DataSourceRecord` (`shares_input_with`, `min_agg_ops`, `health_body_canary`), `MirrorReceipt`, `QuarantineReport` (`rows_dropped == 0`), `ValidationCorpusManifest` (`MVC-0/1/2`, `synthetic` bit), `GateVerdict {Pass, PassSelfVerified, Fail, Pending}`, `ClaimLane {ModelConditional, RealLane}`.
- **Verbs (data/wedge cluster):** `data catalog`, `data mirror` (`admin`, `fquarry-mirror` only), `data verify --perturb-check`, `data license-check`, `data notice`, `data quarantine`, `data aggregate`, `corpus build`, `corpus audit`, `resolver list`, `resolver snapshot` (`admin`), `forecast lanes`.
- **Registries (all code-generated, L9):** `scope.toml` (no LOC budgets), `sources.toml`, `dialects.toml`, `m0_week1_mirror.toml`, `resolvers.toml`, `known_answers.toml` (`KA-AGG-01..15`, DR1:343 `$104.07M` canonical + `$114.07M` no-`t=0`-dev diagnostic), `gates.toml`, `power_register.toml`, `claim_ceiling.toml`, `distribution_targets.toml` (empty default).
- **Refusals (`fquarry-contract`):** `FQUARRY-REF-251` (`T4Banned` ODbL/paid, exit 7), `-252` (CA `<3`-op statutory confidentiality, exit 7), `-253` (missing T2 notice/terms hash, exit 7), `-259` (synthetic fixture in `RealGate`, exit 8), `-261` (quarantine row-drop / PA subtotal leak, exit 8), `-264` (T3 raw export `CGS`/`TOARC`, exit 7), `-267` (missing registered mirror artifact, exit 8), `-269` (`OPEN-B5-RIDER` unmet, exit 7), `-303` (circular `USGS↔MSHA` validation, exit 3), `-701` (`Fence` private competitor input, exit 7).
- **Milestones & Pre-Computed Gates:**
  - `M0` (Mo 3, `L1–L2`): `GATE-AGG-SCOPE-01`, `DATA-01/02`, `KA-01`, `SEAL-01`, `FCST-01` (tape live).
  - `M1` (Mo 6, `L3 max ModelConditional`): `TALLY-01` (`0.987` @ `90%` vs `0.043` @ `80%`), `NULL-01` (`0.998` @ `98%` vs `0.000` dead), `CAL-02` (`≤83/2000`, `0.947` @ `3.5%` vs `0.042` @ `5%`), `PX-01` (`20/20`, `95%` CP `≤13.9%`), `BL-01` (`0.882` @ `δ=0.20 SD` vs `0.050` @ `0`), `PROMOTE` (`≤4.98%` lifetime via `α_i`), `ROBOT-01` (`≥18/20`, `0.925` @ `95%` vs `0.206` @ `80%`).
  - `M2` (Mo 12): full `FA-1`/`FA-2`, tabular `FA-5` (`B1–B10`), Shadow ready, `AGENT-01` (`65/72`, `23/24`, `48/48`).
  - `M3` (Mo 18): `FA-3`, spatial `FA-5` (`GEO-01`), `FCST-03` (`RL-AGG-04` DOT lettings, `n_req=341` AV), `VALIDITY-01` (**`N=12` agents**, `0.830` @ `ρ=0.70` vs `0.050` @ `0`), optional Dispatch L2 pilot (`12.8–48.4` shipping days at `SD=$0.80/st`).
  - `M4` (Mo 24): `FA-4`, `FA-01` (`KAT-AGG-01..16` via `fa --json`).
- **Armed Kills:** `KILL-WEDGE-SPLIT`, `KILL-WEDGE-DISC`, `KILL-DATA-LIC`, `KILL-DATA-EROSION`, `KILL-TALLY-1`, `KILL-CAL-1`, `KILL-GYM-SEAL`, `KILL-GYM-7`, `KILL-FCST-1`, `KILL-VALIDITY-1`, `KILL-GEO-1`, `KILL-FIELD-1`, `KILL-SUB-RUNTIME`, `KILL-FA-BRIDGE`, `KILL-FRANCHISE-1`.
- **OPEN (fail-closed defaults):** `OPEN-B5-RIDER` (empty distribution allowlist, Mo 3), `OPEN-B5-VAPA` (`σ_ln=0.85` prior, Wk 3), `OPEN-B5-DOTVOL` (`RL-AGG-04` descriptive until `ρ̂` measured, Wk 4), `OPEN-B5-ODBL` (100% ODbL-free core, M1), `OPEN-B5-TENANT` (`L3 max`, `KILL-FIELD-1` M3), `OPEN-B5-BARGE` (`±30%` UU band, M2).
