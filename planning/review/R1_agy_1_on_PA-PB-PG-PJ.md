# Review R1 — `agy_1` (Gemini) on Appendices A, B, G, J (`PA_lead.md`, `PB_lead.md`, `PG_lead.md`, `PJ_lead.md`)

Reviewer: `agy_1` (Gemini) · Round: `R1` · Targets: `planning/plan_parts/{PA_lead,PB_lead,PG_lead,PJ_lead}.md`
References checked: `planning/PLAN_SPINE.md`, `planning/brenner/analyses/ADJ_lead_X1-X8.md`, `planning/plan_parts/MO-PLAN-WRITE.md`, `planning/plan_parts/GEN_registers.md`, `planning/plan_parts/{P01_lead,P2,P3A,P3B,P3C,P4,P5,P6A,P6B,P7_lead,P8_lead}.md`, `MOR_CASE.md` (including Verification Ledger), `planning/brenner/.beads/issues.jsonl`, `planning/brenner/analyses/B5_wedge_data_premortem.md`, `planning/idea_wizard/IDEA_WIZARD_30_5_15.md`, `planning/research/R8_us_industry_structure_geography_and_anchors.md`, and cached primary filings/agency files under `/Volumes/SANDISK_SSD/tmp/`.

## Summary table

| Change | Part:§ | Kind | Severity | One line |
|---|---|---|---|---|
| R1-agy_1-01 | PJ:J.2 | correctness | major | Fix wrong `E020` anchor on CRH/Arcosa, segment-vs-consolidated Vulcan freight, CRH annualized extraction, Arcosa 33.3 Mst scope, and missing VL `✓` ticks |
| R1-agy_1-02 | PJ:J.1 | correctness | major | Disambiguate metric units (`Bmt`/`Mmt`/`$/mt`), add missing VL `✓` ticks and `E740 ✓`, distinguish MIS vs MCS unit values, and fix wrong `ADJ-P-6` citation for 43/42 cells |
| R1-agy_1-03 | PJ:J.3, J.5 | correctness | major | Add `E1050`/2025 diesel vintage and late-2026 haul check, `E679 ✓` 2024 ex-fuel basis, `E1057` Q3-2025 base caveat, `OPEN-TWIN-3` PA unit caveat + S&G quantiles, and MSHA canvass/lag caveats |
| R1-agy_1-04 | PJ:J.4 | value | minor | Add DFW pilot anchor `DOJ MLM/TXI` (`E1030`), `DOJ MLM/Bluegrass` (`E1033`), `DOJ 2026 Taiheiyo/CalPortland` (`E1037–E1038`), and `Summit (now QUIKRETE)` note |
| R1-agy_1-05 | PG:G.2 | seam | structural | Fix architectural contradictions in `Cx` (confined to supervisor), `fa`/`fad` (`fa --json` only; `fad` unadmitted), and provisional 6th no-claim flag (`ADJ-P-10`) |
| R1-agy_1-06 | PG:G.1 | correctness | major | Correct `Powder factor` (PA annual source-ton ratio), `PPV` (§23 instrument vs coal ref), `Reconciliation` (nonlinear WLS/`I ≥ 0`/no-plug), `Severance tax` (MN trigger `[U]`), and `Freight-adjusted ASP` |
| R1-agy_1-07 | PG:G.2 | ergonomics | minor | Update `T0 / T1 / T2` for `H-B2-D` co-primary posture and add 10 load-bearing system terms (`KernelCtl`, `DomainEffectKey`, `EvidenceCut`, `CustodyTransferEvent`, `PostSlot`, etc.) |
| R1-agy_1-08 | PA:App. A | seam | major | Complete omitted `ADJ-X*` and `DES-B4-8a KILL` citations in the 37-row register and add a compact `ADJ-P-1…12` program-rulings table |
| R1-agy_1-09 | PA:App. A | correctness | minor | Reconcile the "five arithmetic or protocol errors" count with the full `ADJ_lead_X1-X8.md` premise set, note the unpinned `fa` caveat, and wrap >118-col prose |
| R1-agy_1-10 | PB:App. B | seam | major | Note `ADJ-P-1` crate consolidation, fix Idea 20 (`§15` M0–M1 not M2–M3) and IW-14 (`§38`/M2 MCP) seams, add missing milestones/sections in Ideas 16–30, and wrap >118-col prose |

---

## Changes

### R1-agy_1-01 — `PJ:J.2` (correctness, major)

**Analysis and rationale.** Re-checking every row of `J.2` against `MOR_CASE.md` (including its Verification Ledger) and the cached primary SEC filings (`vmc-10k.txt`, `vmc-8k.txt`, `mlm-10k.txt`, `mlm-10q.txt`, `crh-10k.txt`, `crh-8k.txt`, `aca-10k.txt`) plus `python3 -I -c` recomputations surfaced five factual or basis defects that violate Appendix J's own opening rule ("each at its own measurand, basis, perimeter and period"):

1. **Wrong anchor `E020` on CRH/Arcosa (L42).** `PJ_lead.md` cites `E020/E021 ✓, E1020`, but `E020` in `MOR_CASE.md` (L150) is DR1's depleting-quarry NPV (`$104.07M`, correctly cited at L85), not Arcosa. Meanwhile, `MOR_CASE.md`'s Verification Ledger marks `E197` (`VERIFIED`, L1226), `E1020` (`VERIFIED`, L1356), and `E775` (`CORRECTED`, L1322 — establishing the reverse subsidiary merger where Arcosa survived as a wholly owned subsidiary of CRH Americas). Replacing `E020` with `E197 ✓, E775 (corrected)` and restoring `✓` on `E1020` fixes both the wrong cross-reference and the provenance of the survival clause.
2. **Vulcan freight & delivery revenue basis conflation (L30).** Direct inspection of `vmc-10k.txt` (Item 7 Aggregates segment reconciliation vs Consolidated revenues table) and `MOR_CASE.md` `E467` / `E469` confirms that **`$1,215.2M` is Aggregates *segment* freight & delivery revenue**, which includes intersegment and remote-site freight eliminated in consolidation; **consolidated** freight & delivery revenue is **`$1,008.3M`**. Recomputed via `python3 -I -c`: `1215.2 / 226.8 = $5.358025/st` (`$5.36/st`) vs `1008.3 / 226.8 = $4.445767/st` (`$4.45/st`). Leaving `$1,215.2M` unlabelled as segment-basis invites a `$206.9M` (`$0.91/st`) perimeter error in `KAT-AGG-14` and consolidated accounting checks (§25).
3. **Vulcan cash GP vs GAAP GP and rounding interval (L28).** Direct check of `vmc-10k.txt` confirms 2025 GAAP gross profit `$8.66/st` (`$1,964.8M / 226.8 Mst = $8.6631/st`) and cash GP `$2,568.3M` vs reported `$11.33/st` (`2,568.3 / 226.8 = $11.3241/st`, proving unrounded tons in `(226.764, 226.781] Mst`, `E470–E471` — the exact `KAT-AGG-14` fixture). Adding `2025 GAAP GP $8.66/st` and `E470, E471` makes the `E022 ✓` distinction (Q3-2026 GAAP GP `$9.46/st` vs 2023 cash GP `$9.46/st`) self-contained.
4. **CRH `204.5 Mst` extraction basis (L40).** `crh-10k.txt` Item 2 (p. 23) titles this column **`Annualized extraction (millions of tons)`** (reflecting full-year impact of acquisitions/divestitures, with 3-year average `(211.6 + 207.1 + 204.5)/3 = 207.733 Mst` giving `18,344 / 207.733 = 88.31 → 88` years to depletion, confirming short tons). Calling it bare `extraction` drops the annualized basis.
5. **Arcosa `33.3 Mst` production perimeter (L43).** `aca-10k.txt` Item 2 explicitly reports `"During the year ended December 31, 2025, we produced 33.3 million tons of natural aggregates and specialty materials from our mining and processing operations located in the U.S. and Canada"` (`29.9 Mst` natural aggregates + `3.4 Mst` specialty materials), while Item 1 reports `"shipments of approximately 42 million tons of aggregates, specialty materials and asphalt, of which over 80% was natural and recycled aggregates"`. Labeling `33.3 Mst` without its `29.9 + 3.4` split misleads readers into attributing the entire `~8.7 Mst` gap to specialty materials and asphalt.
6. **Inconsistent Verification Ledger `✓` marks and MLM basis details (L35, L37, L44).** `E1018` (VL L1355), `E1020` (VL L1356), and `E715` (VL L1307, Knife River `~35%` internal use) are all `VERIFIED` in `MOR_CASE.md` but lack `✓` (or citation) in `J.2`. Also note `mlm-10k.txt` Item 2 footnote 1 identifies the 2024 divisional ex-freight ASPs as reserve-test prices (L37), and `mlm-10q.txt` confirms the QUIKRETE exchange also included a Vancouver asphalt and paving business (L38).

```diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -25,23 +25,23 @@
 |---|---|---|---|
 | Vulcan Materials | 2025 production 227.7 Mst; shipments 226.8 Mst | short tons, aggregates segment | E994, E1002 |
 | | freight-adjusted ASP 2025 $21.98/st (2024 $21.08; 2023 $19.02); Q3-2026 $22.84/st | freight-adjusted (excludes freight and delivery revenue) | E1000, E1004 |
-| | cash gross profit 2025 $11.33/st; Q3-2026 $11.95/st; Q3-2026 gross profit $9.46/st | cash GP vs GAAP GP are distinct series | E1001, E1005, E022 ✓ |
+| | cash gross profit 2025 $11.33/st ($2,568.3M; rounded-ton check $11.32/st) and GAAP GP $8.66/st; Q3-2026 cash GP $11.95/st and GAAP GP $9.46/st | cash GP vs GAAP GP distinct (2023 cash GP was also $9.46/st) | E470, E471, E1001, E1005, E022 ✓ |
 | | Q3-2026 freight-adjusted cash cost $10.89/st (+7 %, +3 % ex-diesel) | per shipped ton | E1006 |
-| | 2025 freight and delivery revenue $1,215.2M = $5.36/st | DERIVATION on 226.8 Mst | E1002 |
+| | 2025 Aggregates segment freight & delivery revenue $1,215.2M (= $5.36/st); consolidated freight & delivery revenue $1,008.3M (= $4.45/st) | DERIVATION on 226.8 Mst; segment incl. intersegment/remote-site freight eliminated in consolidation | E467, E469, E1002 |
 | | ~80 % truck direct, ~15 % via rail/water yards, < 5 % direct rail/water | shipment mode share | E996 |
 | | railcar ≈ 4–5 truckloads; barge ≈ 65; vessel ≈ 2,500 | conveyance equivalence | E997 |
 | | reserves 16,555.7 Mst; 63 % owned / 37 % leased | S-K 1300 P&P | E995 |
 | Martin Marietta | 2025 aggregates shipments 198.5 Mst (+3.8 %); pricing +6.9 % | short tons | E1011 |
-| | Q3-2026 reported ASP $22.41/st (−3.6 %); organic $23.48/st (+1.0 %) | reported vs organic (portfolio change) | E018 ✓, E1018 |
+| | Q3-2026 reported ASP $22.41/st (−3.6 %); organic $23.48/st (+1.0 %; +2.7 % mix-adjusted) | reported vs organic (portfolio change) | E018 ✓, E1018 ✓ |
 | | Q3-2026 shipments 67.1 Mst (+15.9 %); organic 57.3 Mst (−1.1 %) | reported vs organic | E1019 |
-| | 2024 ex-freight ASP: SW S&G $18.74 vs SW stone $15.70; West S&G $20.70 vs stone $17.22 | divisional, ex-freight | E1014 |
-| | QUIKRETE exchange closed 2026-02-23: ~20 Mst/yr (VA, MO, KS, Vancouver) + $450M | perimeter change | E1015 |
+| | 2024 reserve-test ex-freight ASP: SW S&G $18.74 vs SW stone $15.70; West S&G $20.70 vs stone $17.22 | divisional, ex-freight (Item 2) | E1014 |
+| | QUIKRETE exchange closed 2026-02-23: ~20 Mst/yr (VA, MO, KS, Vancouver BC) + Vancouver asphalt/paving + $450M cash | perimeter change | E1015 |
 | | Bahamas contract of affreightment expires 2026; Nova Scotia 2027 (take-or-pay) | logistics contracts | E1013 |
-| CRH | U.S. 736 quarries and pits; extraction 204.5 Mst (2025); U.S. reserves 18,344 Mst (81 % hard rock) | extraction, not shipments | E1022, E1023 |
+| CRH | U.S. 736 quarries and pits; annualized extraction 204.5 Mst (2025); U.S. reserves 18,344 Mst (81 % hard rock, 88 yr depletion) | annualized extraction, not shipments (Item 2) | E1022, E1023 |
 | | Americas annualised aggregates volume 231.1 Mst incl. internal use | includes internal use | E1021 |
-| | Arcosa acquisition completed 2026-10-23, $150/share, EV ≈ $8.5B; Arcosa survives as a subsidiary of CRH Americas | entity event | E020/E021 ✓, E1020 |
-| Arcosa (pre-close) | 2025 production 33.3 Mst; ≈ 42 Mst shipped incl. specialty and asphalt | production vs shipments | E1024 |
-| Knife River | 208 active aggregates sites; 32.5 Mst sold (2025); ≈ 35 % internal use | sold incl. internal | E1025 |
+| | Arcosa acquisition completed 2026-10-23, $150/share, EV ≈ $8.5B; Arcosa survives as a subsidiary of CRH Americas | entity event (reverse subsidiary merger) | E021 ✓, E197 ✓, E775 (corrected), E1020 ✓ |
+| Arcosa (pre-close) | 2025 production 33.3 Mst (29.9 natural aggregates + 3.4 specialty, U.S./Canada); ≈ 42 Mst shipped incl. specialty and asphalt (> 80 % natural/recycled aggregates) | production vs shipments (distinct product scopes) | E1024 |
+| Knife River | 208 active aggregates sites; 32.5 Mst sold (2025); ≈ 35 % internal use | sold incl. internal | E715 ✓, E1025 |
 | | 2025 ASP incl. freight: crushed stone $21.55/st, S&G $14.39/st | includes freight | E1026 |
 | Granite Construction | 2025 aggregates production 22.8 Mst; reserve price assumption $5–$40/st | production | E1028 |
 | Amrize | 467 aggregates operations; reserves from 376 pits and quarries; "tons" basis unresolved | OPEN: metric vs short | E1027, E1059 |
```

---

### R1-agy_1-02 — `PJ:J.1` (correctness, major)

**Analysis and rationale.** Direct verification of `usgs_stone.txt` (MCS 2026), `usgs_sg.txt` (MCS 2026), `mis-2026q2-conagg.txt` / `.xlsx` (MIS Q2 2026), `usgs_ts.html`, and `MOR_CASE.md` exposed four concrete accuracy/seam issues in `J.1`:

1. **Ambiguous unit notation (`Bt`, `Mt`, `$/t`).** `J.1` mixes `Bt` (L13), `Mt` (L14–16, L19–20), and `$/t` (L17), whereas `J.2` uses `Mst`/`$/st` and `MOR_CASE.md` (`E945–E958`) uses explicit metric tags `Bmt`/`Mmt`/`$/mt`. Under `INV-P2` and `PM-9` ("Domain units were silently wrong"), `J.1` should use `Bmt`, `Mmt`, and `$/mt` uniformly so no reader or script confuses USGS metric tonnes with issuer short tons.
2. **Missing Verification Ledger `✓` ticks and `E740 ✓`.** `PJ_lead.md` L6–L7 states that rows re-checked by the Verification Ledger are marked `✓`, yet `E945` (VL L1341), `E946` (VL L1342), `E947` (VL L1343), and `E740` (VL L1321) are all `VERIFIED` in `MOR_CASE.md` and missing their `✓` (or omitted in L20).
3. **MCS vs MIS unit-value and rounding clarity (L13–17).**
   - L13's `(72/17/6 %)` sums to 95% without naming the uses (`72% construction aggregate, 17% cement, 6% lime; 1% agricultural, 4% other`, `usgs_stone.txt` L103–105).
   - L14–16: `1,480 + 923 = 2,403 Mmt` vs USGS Table 5 independently rounded total `2,400 Mmt` (`$26.9B + $13.1B = $40.0B`), and the MCS-vs-MIS S&G gap is `+53 Mmt` (`+6.1%`, `+$0.5B`).
   - L17 gives MCS 2026 `2025e` unit values (`$18.50e/mt`, `$14.50e/mt`) without labeling them `MCS 2026 (2025e)` or distinguishing them from MIS 2025 implied unit values recomputed from Table 1/3 (`26,900/1,480 = $18.18/mt = $16.49/st`; `13,100/923 = $14.19/mt = $12.87/st`, projected from 2024 MYB).
4. **Wrong citation for `43 stone + 42 S&G` state cells and omitted Q2 total (L20).** `ADJ-P-6` does not contain the `43`/`42` uncensored cell count; that count comes from parsing `mis-2026q2-conagg.xlsx` sheets `T2`/`T4`/`T6` col `S` (confirmed directly: excluding the `Total2` row, `T2` has `43` numeric states + `3 W` + `4 (5)`; `T4` has `42` numeric + `0 W` + `8 (5)`; `T6` has `38` numeric + `3 W` + `9 (5)`, documented in `B5` Test 2 and `E974`). L20 also omits the verified Q2 2026 combined total `674 Mmt (+5.7 %)` and voluntary limited-sample caveat (`E740 ✓`).

```diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -10,11 +10,11 @@
 
 | Anchor | Value | Basis and caveat | E |
 |---|---|---|---|
-| Crushed stone production 2025 | ≈ 1.5 Bt, ≈ $27B | MCS estimate; includes cement and lime uses (72/17/6 %) | E733 ✓, E948 ✓, E950 ✓ |
-| Crushed stone 2025 (MIS) | 1,480 Mt, $26.9B | quarterly-series annual; MIS dollar values projected from 2024 MYB | E945, E959 |
-| Construction S&G 2025 | 870 Mt, $12.6B (MCS) vs 923 Mt, $13.1B (MIS) | two estimates, different methods; never mixed | E017 ✓, E946, E949 ✓ |
-| Construction aggregates 2025 | ≈ 2,400 Mt, $40.0B | MIS | E947 |
-| Unit values 2025 | crushed stone $18.50/t; S&G $14.50/t | FOB plant, all products, metric tonnes | E953 ✓, E954 ✓ |
+| Crushed stone production 2025 | ≈ 1.5 Bmt (1,500 Mmt), ≈ $27B | MCS 2026 (2025e); 72 % construction agg, 17 % cement, 6 % lime, 5 % ag/other | E733 ✓, E948 ✓, E950 ✓ |
+| Crushed stone 2025 (MIS) | 1,480 Mmt, $26.9B | quarterly-series annual; MIS dollar values projected from 2024 MYB | E945 ✓, E959 |
+| Construction S&G 2025 | 870 Mmt, $12.6B (MCS) vs 923 Mmt, $13.1B (MIS) | two estimates (+53 Mmt / +6.1 % gap), different methods; never mixed | E017 ✓, E946 ✓, E949 ✓ |
+| Construction aggregates 2025 | 2,400 Mmt, $40.0B | MIS Table 5 (independently rounded; 1,480 + 923 = 2,403 Mmt) | E947 ✓ |
+| Unit values 2025 | MCS 2025e: stone $18.50/mt, S&G $14.50/mt; MIS implied: stone $18.18/mt ($16.49/st), S&G $14.19/mt ($12.87/st) | FOB plant, all products, metric tonnes (1 mt = 1.10231 st); MCS vs MIS never mixed | E953 ✓, E954 ✓, E945 ✓, E946 ✓ |
 | Operations | ≈ 3,500 quarries, ≈ 6,500 pits; > 180 and > 200 yards | MCS counts; 2023 page: 3,531 quarries, 389 yards; 6,324 pits, 319 yards | E951 ✓, E952 ✓, E736 ✓ |
-| Concentration | 397 operations ≥ 1 Mt ≈ 50.5 % of crushed stone; 15 ≥ 5 Mt ≈ 7.3 % | MYB 2023 | E962, E963 |
-| Q2 2026 | crushed stone 413 Mt (+6.8 %); S&G 261 Mt (+4.0 %) | MIS quarterly; 43 stone + 42 S&G uncensored state cells | E957, E958; ADJ-P-6 |
+| Concentration | 397 operations ≥ 1 Mmt ≈ 50.5 % of crushed stone; 15 ≥ 5 Mmt ≈ 7.3 % | MYB 2023 | E962, E963 |
+| Q2 2026 | crushed stone 413 Mmt (+6.8 %); S&G 261 Mmt (+4.0 %); total 674 Mmt (+5.7 %) | MIS quarterly (voluntary limited sample); 43 stone, 42 S&G, 38 combined uncensored state cells | E740 ✓, E957, E958, E974; B5 Test 2 |
```

---

### R1-agy_1-03 — `PJ:J.3, J.5` (correctness, major)

**Analysis and rationale.** Re-checking `J.3` (cost anchors) and `J.5` (state/MSHA structural anchors) against primary sources, `MOR_CASE.md`, `B5_wedge_data_premortem.md`, `P4.md` §29.9 (`OPEN-TWIN-3`), and `P6B.md` L676 surfaced five concrete basis/seam gaps:

1. **Truck haul derivation missing input anchor and diesel vintage (L54).** `≈ $0.19 per ton-mile` is recomputed from `E1050` (ATRI 2026 report on 2025 data: `$2.336/mi` all-in, `$1.854/mi` ex-fuel, verified in `atri26.txt`): `2 × 2.336 / 25 = $0.18688/st-mi` (ex-fuel `$0.14832/st-mi`). Without citing `E1050` and the 2025 diesel vintage (`$3.660/gal`), a reader cannot tell why repricing fuel to late-2026 diesel (`$5.695–$6.291/gal`) shifts it to **`≈ $0.21/st-mi`** (`2 × (1.854 + 0.482 × 5.695/3.660) / 25 = $0.2083/st-mi`), nor that ATRI is line-haul truckload rather than time-dominated dump trucking.
2. **Truck-hour cost missing `✓` and 2024 ex-fuel basis (L56).** `E679` is `VERIFIED` in the Verification Ledger (L1302) for **ATRI 2024** cost: `$71.57/h` **excluding fuel** (`$90.89/h` including fuel). Omitting `✓`, the year, and the ex-fuel qualifier risks double-counting or omitting fuel when pairing `$71.57/h` with diesel shocks.
3. **Vulcan diesel intensity derivation (L57).** Using exact Q3-2025 cash cost from `vmc-8k.txt` (`$10.17/st`, not `10.89/1.07 = 10.18`), `4% × $10.17 = $0.4068/st`; dividing by Jul–Sep 2026 avg (`$5.57/gal`) minus Q3-2025 diesel (`~$3.70/gal [U]`) gives `0.218 gal/st` (`≈ 0.21–0.22 gal/st`). Explicitly stating the `~4 pp` of `$10.17/st` and `[U]` Q3-2025 diesel base makes the `UNTESTED` status transparent.
4. **MSHA controller lag and canvass contamination (L80–82).** L80 omits known controller lag (`E774`, `E991`: 57 live IDs still under `Summit Materials LLC`; `E745`: 31 Arcosa IDs under CRH, 1 still Arcosa; `E747`: concurrent open intervals). L81 omits that `E728` is **operator hours only** (excluding contractors) and omits the top-10% S&G hours share (`51.8%` in `E728` vs `51.7%` in `E984`). L82 omits that `E989` divides by full **Stone-canvass operator hours (`146.6 M h`, `E727`)**, which includes cement (`27.7 M h`), lime (`7.7 M h`), and dimension stone (`11.8 M h`) — notably inflating Heidelberg's share (`R8` L237).
5. **PA DEP `OPEN-TWIN-3` unit-basis seam and missing S&G quantiles (L83–84).** `P4.md` §29.9 (`OPEN-TWIN-3`) and `P6B.md` L676 explicitly preserve PA DEP 2025 production in **publisher source tons** (`[U]` short-vs-metric and moisture basis until `OPEN-TWIN-3` resolves). Printing bare `st` and `lb/st` in `J.5` contradicts `OPEN-TWIN-3`. Additionally, L83 prints `S&G 7.5×` without its `p10–p90` range or sample size (`B5` Test 1: `3.8–28.6` source-tons/work-hour, `p50 = 11.6`, `n = 113`; `28.6 / 3.8 = 7.53×`, limestone `p50 = 15.3`, `41.0 / 6.0 = 6.83×`, `n = 123`).

```diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -51,10 +51,10 @@
 | Anchor | Value | Basis | E |
 |---|---|---|---|
 | On-highway diesel | 2025 average $3.660/gal; Sept 2026 average $6.291/gal; 2026-11-23 U.S. $5.695, Gulf Coast $5.294, California $7.436 | EIA retail, on-highway (off-road differs by tax) | E1045, E1046 |
-| Truck haul | ≈ $0.19 per ton-mile one-way at 25 st payload with empty return | DERIVATION | E1051 |
+| Truck haul | ≈ $0.19/st-mi one-way (2025 diesel; ex-fuel $0.15/st-mi; ≈ $0.21/st-mi at late-2026 diesel), 25 st payload, empty return | DERIVATION from ATRI 2025 line-haul ($2.336/mi all-in, $1.854/mi ex-fuel); dump work is time-dominated | E1050, E1051 |
 | Truck haul (secondary) | $0.15–$0.25 per ton-mile one-way | DR2, unverified | E1052 |
-| Truck-hour cost for queue valuation | $50 / $71.57 (ATRI) / $120 per hour sensitivity | registered sensitivity, never one rate | E679; ADJ-X3-6, ADJ-X4-4 |
-| Vulcan-implied diesel intensity | ≈ 0.2 gal/st | UNTESTED; test against EIA monthly and 10-K gallons | E1057 |
+| Truck-hour cost for queue valuation | $50 / $71.57 (ATRI 2024 ex-fuel; $90.89 incl. fuel) / $120 per hour sensitivity | registered sensitivity, never one rate | E679 ✓; ADJ-X3-6, ADJ-X4-4 |
+| Vulcan-implied diesel intensity | ≈ 0.21–0.22 gal/st (≈ 4 pp of $10.17/st Q3-2025 cash cost ÷ ~$1.9/gal diesel delta [U]) | UNTESTED; test against EIA 2025 monthly and 10-K gallons | E1006, E1057 |
 | Asphalt paving mixture PPI | Oct 2026 +7.8 % year on year | BLS PCU324121324121 | E1044 |
 
 ### J.4 Market-definition anchors (merger enforcement)
@@ -77,9 +77,9 @@
 | Anchor | Value | Basis | E / source |
 |---|---|---|---|
 | MSHA live canvass IDs | 4,334 Stone; 6,029 S&G; portable 24.43 % / 49.15 % | 2026-11-27 build; IDs ≠ physical sites | E023 ✓ |
-| Controllers | 10,363 IDs, 4,828 controllers; top 10 hold 15.7 %; MLM 240, CRH 199, Vulcan 194 Stone IDs | current controller field | E723, E992 |
-| Hours concentration | top 10 % of Stone IDs 53.4 % of hours; median 13,929 h (Stone), 4,081 h (S&G) | 2025 | E728 |
-| Stone-hours shares | Vulcan 8.0 %, MLM 7.4 %, CRH 6.9 %, Heidelberg 5.0 % | 2025 | E989 |
-| PA productivity | limestone/dolomite 6.0–41.0 st per reported work-hour p10–p90 (6.8×, n = 123); S&G 7.5× | labour productivity on annual output, not a plant rate | B5; ADJ-X2-2 |
-| PA explosives | hard rock/limestone p25/p50/p75 = 0.517 / 0.650 / 0.924 lb/st (n = 139) | per annual reported production; weak prior | B5; ADJ-X5-6 |
+| Controllers | 10,363 IDs, 4,828 controllers; top 10 hold 15.7 %; MLM 240, CRH 199, Vulcan 194 Stone IDs | current controller field; lags M&A (57 live IDs still Summit) and has concurrent open rows | E723, E745, E747, E774, E991, E992 |
+| Hours concentration | top 10 % hold 53.4 % (Stone) and 51.7–51.8 % (S&G) of operator hours; median 13,929 h (Stone), 4,081 h (S&G) | 2025 operator hours (excl. contractors); Stone incl. cement/lime/dimension, S&G incl. frac sand | E727, E728, E983, E984, E990 |
+| Stone-hours shares | Vulcan 8.0 %, MLM 7.4 %, CRH 6.9 %, Heidelberg 5.0 % | 2025 full Stone-canvass operator hours (146.6 M h; incl. cement/lime/dimension) | E727, E989 |
+| PA productivity | limestone/dolomite 6.0–41.0 (p50 = 15.3; 6.8×, n = 123) and S&G 3.8–28.6 (p50 = 11.6; 7.5×, n = 113) source-tons/work-hour p10–p90 | annual labour productivity, not plant rate; publisher source tons [U] until OPEN-TWIN-3 | B5; ADJ-X2-2; OPEN-TWIN-3 |
+| PA explosives | hard rock/limestone p25/p50/p75 = 0.517 / 0.650 / 0.924 lb per source-ton (n = 139) | per annual reported production; weak prior; publisher source tons [U] until OPEN-TWIN-3 | B5; ADJ-X5-6; OPEN-TWIN-3 |
 | DR1 example quarry NPV | $104.07M with day-zero development ($109.85M with land recovery; $114.07M is a diagnostic omitting the outlay) | DR1:343 recomputed | E020 ✓ |
```

---

### R1-agy_1-04 — `PJ:J.4` (value, minor)

**Analysis and rationale.** `P4.md` §30.1 (L443–445) builds the `FA-5` DFW pilot historical replay block (`GATE-TWIN-05`) directly around **DOJ Martin Marietta / TXI (`E1030`: North Troy quarry in Mill Creek, OK plus Dallas and Frisco rail yards)**, yet `J.4` L64 only prints `TXI (CIS)` rail haul parameters (`E1031`) without naming the merger or the divested OK quarry and DFW yards. Similarly, `J.4` omits **DOJ MLM / Bluegrass (`E1033`)** (canonical 1–2 county, 2-of-3 qualified sources fixture) and **DOJ 2026 Taiheiyo (CalPortland) / Vulcan CA ready-mix (`E1037–E1038`, 90-minute delivery / ~30-minute driving window)**, and L69 names `Summit` without noting `(now QUIKRETE, E774)`. Adding these three verified rows/notes aligns `App. J.4` with `P4.md` §30 and `R8` §2.4.

```diff
--- a/planning/plan_parts/PJ_lead.md
+++ b/planning/plan_parts/PJ_lead.md
@@ -61,12 +61,14 @@
 
 | Case | Markets and remedy | E |
 |---|---|---|
-| TXI (CIS) | quarry-to-yard rail hauls of 100–200 miles; yards take 75–100-car unit trains | E1031 |
+| DOJ MLM / TXI (2014) | Dallas rail-fed TxDOT-qualified aggregate: North Troy quarry (Mill Creek, OK) + Dallas & Frisco rail yards; 100–200 mi rail hauls, 75–100-car unit trains | E1030, E1031 |
 | DOJ Vulcan / Florida Rock | Atlanta (submarkets), Chattanooga, South Hampton Roads | E1032 |
+| DOJ MLM / Bluegrass (2018) | Forsyth/N Fulton GA and Washington Co. MD (two of three qualified sources); Forsyth lease & Beaver Creek quarry divested | E1033 |
 | DOJ CRH / Pounding Mill | four West Virginia counties; > 80 % share; Pounding Mill quarry → Salem Stone | E1034 |
 | DOJ Vulcan / Aggregates USA | Knoxville, Tri-Cities, Abingdon → Blue Water Industries | E1035 |
+| DOJ 2026 Taiheiyo (CalPortland) / Vulcan CA | San Diego ready-mix (~90-min delivery, ~30-min driving window); 3 plants → Holliday Rock | E1037, E1038 |
 | DOJ 2026 CRH (APAC-TN) / Standard | Shelby County TDOT HMA; Tuggle Rd and Millington → Dunn | E1036 |
-| FTC CRH / Ash Grove | Omaha S&G → Martin Marietta; Johnson County KS quarries → Summit | E1040 |
+| FTC CRH / Ash Grove | Omaha S&G → Martin Marietta; Johnson County KS quarries → Summit (now QUIKRETE) | E1040, E774 |
 | NJ AG v. CRH and Arcosa (D.N.J. 2:26-cv-13625, filed 2026-10-20) | five HMA plants divested | E1039 |
 
 These are scenario fixtures and boundary tests for qualified reach (§30), never statements about current market
```

---

### R1-agy_1-05 — `PG:G.2` (seam, structural)

**Analysis and rationale.** Three rows in `PG_lead.md` `G.2` directly contradict binding architecture rulings in `PLAN_SPINE.md`, `P2.md`, `P6A.md`, `P7_lead.md`, and `ADJ_lead_X1-X8.md`:

1. **`Cx` (L75).** `PG_lead.md` defines `Cx` as `"asupersync's capability context, threaded through every effectful call"`. That contradicts `PLAN_SPINE.md` §S7.1 and `P6A.md` §35 (`ADR-RT-01`, `INV-RT-1`: *"Confine Cx to the runtime supervisor"*): domain crates are pure/std-only, receive `KernelCtl`, and **never** import or see `asupersync::Cx`. Leaving Appendix G saying "threaded through every effectful call" invites implementing agents to leak `asupersync` across the crate graph, failing `INV-RT-1` and `GATE-STACK-USE-01`.
2. **`fa`, `fad` (L77).** `PG_lead.md` defines them as `"the franken_accounting CLI and daemon, used as subprocesses at a pinned build"`. `P6A.md` §35.4 (L69) and §39.4 (L680–681) specify **`fa --json` as the sole admitted Worker subprocess** in a fresh bounded workdir at commit `455fd0fd`, and explicitly state: *"Qualify any `fad` route and daemon digest separately if used."* `fad` is not an admitted default subprocess.
3. **`No-claim flags` (L65).** `PG_lead.md` asserts unconditionally `"six zero-sized, always-false markers"`, dropping the binding ruling `ADJ-P-10` (and `P2.md` §12 L623, `P3B.md` L741, `P6B.md` L834, `OPEN-PROG-1`, `OPEN-SURF-1`) that five flags are permanent and the sixth (`competition_law_clearance_claim`) is **provisional pending counsel review**.

```diff
--- a/planning/plan_parts/PG_lead.md
+++ b/planning/plan_parts/PG_lead.md
@@ -62,7 +62,7 @@
 | Charter, Mandate, PlanOfRecord | the authority chain: who may decide what, delegated and attenuated, and the adopted plan |
 | Envelope, `next_actions` | the common response wrapper and the commands that lead from a result or refusal |
 | Refusal | a typed, coded non-result with an exit code and a remedy (App. I) |
-| No-claim flags | six zero-sized, always-false markers that a release can never assert (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification, competition-law clearance) |
+| No-claim flags | five permanent plus one provisional (`competition_law_clearance_claim`, ADJ-P-10 / OPEN-SURF-1) zero-sized, always-false markers that a release can never assert (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification, competition-law clearance) |
 | Tally | the custody and reconciliation subsystem |
 | Parcel | a support-typed quantity of material with its properties and their uncertainty |
 | T0 / T1 / T2 | plant fidelity tiers: regime-conditioned slates / unit models (Whiten crusher, screens) / dynamic bins, ponds and outages |
@@ -72,7 +72,7 @@
 | Bundle, GateVerdict, OC | the evidence package for a gate, the verifier's ruling, and the threshold's operating characteristic (§40) |
 | `NotBookedInFA` | label on figures from the in-gym accounting fold that were not posted through franken_accounting |
 | KA-AGG, KAT-AGG, PX-AGG | domain known answers, accounting and tax known answers, planted exploits |
-| `Cx` | asupersync's capability context, threaded through every effectful call |
+| `Cx` | asupersync's capability context, strictly confined to `fquarry-runtime` (ADR-RT-01, INV-RT-1); pure domain kernels never see `Cx` and receive `KernelCtl` |
 | aggdb | the aggregates materials bundle in FrankenSim formats (v3 material + v1 constitutive packs) |
-| `fa`, `fad` | the franken_accounting CLI and daemon, used as subprocesses at a pinned build |
+| `fa`, `fad` | the franken_accounting CLI (`fa --json`, the admitted Worker subprocess at pin `455fd0fd`, §39) and daemon (`fad`, unadmitted unless separately qualified) |
 | UNPINNED | a build or result from a working tree that differs from its pin; never counts toward a gate |
```

---

### R1-agy_1-06 — `PG:G.1` (correctness, major)

**Analysis and rationale.** Five domain definitions in `PG_lead.md` `G.1` diverge from the domain/evidence rules enforced in `P3A.md`, `P3C.md`, `P4.md`, and `ADJ_lead_X1-X8.md`:

1. **`Powder factor` (L14).** Citing `(lb/st in Pennsylvania reports; App. J.5)` conflates a shot-level powder factor with PA DEP's annual explosives-over-reported-production ratio, whose tonnage basis remains publisher source tons (`[U]`) under `OPEN-TWIN-3` (`P3A.md` §15.1 L231–233, `ADJ-X2-2`, `ADJ-X5-6`).
2. **`PPV` (L15).** Saying `"a regulated blast limit"` without referencing a dated §23 jurisdictional/permit instrument risks treating federal surface-coal `30 CFR §816.67` (synthetic reference only, `P3A.md` §15.1 L235–240, `ADR-BLAST-02`) as a universal quarry rule.
3. **`Freight-adjusted ASP` (L36).** Clarifying that issuer ASP definitions are non-interchangeable (Vulcan excludes freight & delivery; MLM separates reported vs organic; Knife River includes freight, `E018 ✓`, `App. J.2`) reinforces `INV-CORE-1`.
4. **`Reconciliation` (L43).** Describing reconciliation solely as `"book stockpile (production − shipments) with the survey"` omits raw wet mass, moisture fraction, bulk density, nonlinear WLS with full shared-bias covariance, `I ≥ 0`, and the **zero-plug / `SurveyPostingGate` law** (`ADJ-X5-3`, `ADJ-X7-9`, `INV-TALLY-1`, §17).
5. **`Severance tax` (L48).** Presenting `"Minnesota: on transport or sale, §25"` as a settled fact contradicts `ADJ-X7-3`, which explicitly marks `Minn. Stat. §298.75 subd. 2`'s trigger as **`[U]`** pending the M0 tax-pack primary-source check (`E489` verified the rate only; `OPEN-TAX-1`, `PM-10`).

```diff
--- a/planning/plan_parts/PG_lead.md
+++ b/planning/plan_parts/PG_lead.md
@@ -11,8 +11,8 @@
 | Portable plant | a crushing or screening spread that moves between sites; one reason an MSHA mine ID is not a physical site (E023) |
 | Overburden, stripping ratio | material removed to reach saleable rock; its ratio to saleable tons |
 | Bench, face, burden, spacing | the geometry of a blast: bench height, the working face, and the drill-hole pattern |
-| Powder factor | explosive mass per unit of rock broken (lb/st in Pennsylvania reports; App. J.5) |
-| PPV | peak particle velocity of ground vibration at a structure; a regulated blast limit |
+| Powder factor | explosive mass per unit of rock broken (shot-level); PA DEP's annual lb-per-source-ton ratio is a weak prior only (OPEN-TWIN-3, ADJ-X5-6, App. J.5) |
+| PPV | peak particle velocity of ground vibration at a structure; real-site limits require a dated §23 permit/jurisdiction instrument (30 CFR §816.67 is coal synthetic reference only) |
 | Primary, secondary, tertiary crushing | successive size-reduction stages (jaw or gyratory; cone; impactors) |
 | VSI, HSI | vertical- and horizontal-shaft impactors; VSI shapes particles and makes manufactured sand |
 | CSS | closed-side setting of a cone or jaw crusher; a principal plant control |
@@ -33,17 +33,17 @@
 | Source approval | a DOT's admission of a source (often a ledge or a product) for its work; it expires and is re-tested |
 | Letting | a DOT's opening of contract bids; installed-bid item prices are not FOB aggregate prices (E872–E873) |
 | FOB / delivered | price at the plant gate / price including freight to the job |
-| Freight-adjusted ASP | an issuer's average selling price excluding freight and delivery revenue (App. J.2) |
+| Freight-adjusted ASP | an issuer's average selling price excluding freight and delivery revenue (Vulcan basis; distinct from MLM reported/organic and Knife River freight-included ASPs; App. J.2) |
 | Haul cycle | load, loaded travel, dump, empty return and queueing time for one truck trip |
 | Legal payload | the heaviest lawful load for an axle configuration and route (bridge formula, state rules) |
 | Scale house, scale ticket, load-out | the weighing point, its per-load record, and the act of loading trucks |
 | Yard / terminal | a distribution point fed by rail, barge or ship from a distant quarry |
 | Unit train | a train carrying one commodity between one origin and one destination; aggregates yards take 75–100 cars (E1031) |
 | Stockpile survey | volumetric measurement (often drone or LiDAR) converted to tons through bulk density and moisture |
-| Reconciliation | the reconciliation of the book stockpile (production − shipments) with the survey, within measurement noise |
+| Reconciliation | raw-measurement nonlinear WLS uniting tickets, belt scales, moisture, bulk density and surveys with shared-bias covariance, `I ≥ 0`, and zero silent plugs (SurveyPostingGate; §17, ADJ-X5-3) |
 | Reserves, resources | estimates of economically mineable rock under S-K 1300 when a registrant discloses them; this plan never makes a reserve-disclosure claim |
 | QP | the qualified person under S-K 1300 |
 | Depletion | cost recovery of the mineral property as tons are produced or sold (cost or statutory percentage method) |
 | ARO | asset retirement obligation: the present value of required reclamation |
-| Severance tax | a state tax on extracted or removed material; trigger rules differ (Minnesota: on transport or sale, §25) |
+| Severance tax | a state tax on extracted or removed material; statutory trigger rules differ (`SeveranceTrigger`; Minnesota transport-or-sale trigger `[U]` pending M0 tax-pack check, ADJ-X7-3, §25) |
 | MSHA mine ID, controller | MSHA's identifier for a mine or portable operation and the entity recorded as controlling it |
```

---

### R1-agy_1-07 — `PG:G.2` (ergonomics, minor)

**Analysis and rationale.** First, `T0 / T1 / T2` (L68) omits that M0–M1 pairs T0 slates with `H-B2-D` empirical feasible sets / refusal / evidence purchase (`ADJ-X5-1`) and gates automatic promotion to M2–M3 (`ADJ-P-12`, `ADJ-X5-2`). Second, ten load-bearing architectural terms that recur across §§8–40 and `GEN_registers.md` — `KernelCtl`, `DomainEffectKey` / `OccurrenceId`, `EvidenceCut`, `Support` / `Measurand`, `CustodyTransferEvent`, `SurveyPostingGate`, `PreparedEffect`, `ApprovalRevision`, `PostSlot`, and `LicenceTier (T1–T4)` / `RiderDisposition` — are currently absent from Appendix G. Defining them in `G.2` gives fresh implementation agents a single authoritative lookup table without needing to cross-search six parts.

```diff
--- a/planning/plan_parts/PG_lead.md
+++ b/planning/plan_parts/PG_lead.md
@@ -65,9 +65,19 @@
 | No-claim flags | six zero-sized, always-false markers that a release can never assert (execution authorized, regulatory compliance, reserve disclosure, geotechnical sign-off, source qualification, competition-law clearance) |
 | Tally | the custody and reconciliation subsystem |
 | Parcel | a support-typed quantity of material with its properties and their uncertainty |
-| T0 / T1 / T2 | plant fidelity tiers: regime-conditioned slates / unit models (Whiten crusher, screens) / dynamic bins, ponds and outages |
+| T0 / T1 / T2 | plant fidelity tiers: regime-conditioned slates (paired with H-B2-D feasible sets/refusal in M0–M1, ADJ-X5-1) / unit models (Whiten, screens; M2 gated) / dynamic bins, ponds and outages (M3/stress; ADJ-P-12) |
 | Monitor lane | a registered public forecast series scored as it resolves; it supports no operating-skill claim (ADJ-P-6) |
 | Qualified reach | which sources can lawfully and physically serve a demand cell with an approved product |
+| Support, Measurand | typed spatial/temporal grain and quantity family (`World`, `Contract`, `Counterfactual`) that bound admissible claims and conversions (§§8–10) |
+| EvidenceCut | triple of independent valid-time, first-availability and recorded cutoffs preventing retrospective leakage (§9, ADJ-X6-1) |
+| KernelCtl | narrow deterministic control handle passed into pure domain kernels instead of `asupersync::Cx` (§9, §35) |
+| DomainEffectKey, OccurrenceId | durable business-transition key (used for single-debit admission) vs per-attempt request identifier (§13, §33, ADJ-X8-1) |
+| PreparedEffect | read-only Shadow draft of a proposed operational action; carries zero execution path (§33) |
+| CustodyTransferEvent | single B2 → B4 → B8 hand-off carrying `(wet_st, moisture, dry_st)`, lot, origin, stripping tag and capacity hours (§17, ADJ-X5-7) |
+| SurveyPostingGate | noise filter blocking financial posting of stockpile survey adjustments inside measurement noise (§17, §25, ADJ-X7-9) |
+| ApprovalRevision | effective-dated DOT source-approval state machine, distinct from per-lot laboratory assays (§18, ADR-QUAL-01) |
+| PostSlot | fenced FA bridge slot freezing payload bytes, idempotency key and original grant tuple across retries (§39, ADJ-X7-1) |
+| LicenceTier (T1–T4), RiderDisposition | four-tier data-rights firewall (`T1PublicDomain`…`T4Banned`) and workflow-scoped suite licence rider clearance (§38, ADJ-P-9) |
 | Wedge, MVC-0, Analog-Limestone-01 | the first build: a signed end-to-end trace on a synthetic limestone quarry, plus the mirror and forecast clock spine |
 | Bundle, GateVerdict, OC | the evidence package for a gate, the verifier's ruling, and the threshold's operating characteristic (§40) |
 | `NotBookedInFA` | label on figures from the in-gym accounting fold that were not posted through franken_accounting |
```

*(Note to integrator: `R1-agy_1-05` and `R1-agy_1-07` edit distinct lines in `PG_lead.md` — L65/L75/L77 vs L68 and insertion after L70 — except L65 sits inside `R1-agy_1-07`'s leading context line; apply `R1-agy_1-05` first and update that single context line, or apply `R1-agy_1-07` first.)*

---

### R1-agy_1-08 — `PA:App. A` (seam, major)

**Analysis and rationale.** `PA_lead.md` is titled `Appendix A — Brenner register (hypotheses, verdicts, cross-exam dispositions, rulings)`, and `P01_lead.md` / `P7_lead.md` point readers to Appendix A for the binding adjudication rulings. Comparing `PA_lead.md` programmatically against `ADJ_lead_X1-X8.md` shows that out of **66** rulings (`12` program rulings `ADJ-P-1…12` + `54` pass rulings `ADJ-X1-1…X8-5`), `PA_lead.md` cites only **17** verbatim IDs (plus 3 range compressions), leaving **`ADJ-P-4, ADJ-P-7, ADJ-P-8, ADJ-P-9, ADJ-P-10, ADJ-P-11`** (including the fail-closed suite licence rider `ADJ-P-9`, the sixth no-claim flag `ADJ-P-10`, and the `303 → 270` refusal renumbering `ADJ-P-11`) and **29 pass rulings** (`ADJ-X2-3…7`, `ADJ-X3-3…7`, `ADJ-X4-3…6`, `ADJ-X5-3…7`, `ADJ-X6-1…4`, `ADJ-X6-6`, `ADJ-X8-2…5`) invisible in Appendix A. It also omits two high-impact negative dispositions: `ADJ-P-6`'s explicit rejection of X3's claim that DOT lettings are the sole powered lane (`H-B3-D`), and `DES-B4-8a KILL` (the M2 eight-quarter market gate killed on R7 31.5% false-pass, `H-B4-D`). Completing the omitted ruling IDs in the 7 affected rows and adding a concise `Program rulings (ADJ-P-1…12)` lookup table makes Appendix A a true, complete register of `ADJ_lead_X1-X8.md`.

```diff
--- a/planning/plan_parts/PA_lead.md
+++ b/planning/plan_parts/PA_lead.md
@@ -16,33 +16,50 @@
 | H-B2-B | bb-qje | detailed block model and steady plant-day balance | KILL | X5 UPHOLD | KILL (block-vs-bench geology tested separately at M3) |
 | H-B2-C | bb-44w | dynamic population balance every simulated day | KILL | X5 UPHOLD | KILL (T2 only as stress oracle and shadow replay) |
 | H-B2-D | bb-lh8 | empirical feasible sets and evidence purchase | DOWNGRADE | X5 RESURRECT | ADOPTED as M0–M1 co-primary posture with parcels and ordered windows (ADJ-X5-1) |
-| H-B2-E | bb-jhh | support-aware parcels with promoted fidelity | SURVIVE (amended) | X5 DOWNGRADE (narrowed) | parcels + T0 slates ADOPTED; automatic promotion deferred to M2–M3 behind ≤ 1/100 gate (ADJ-X5-2, ADJ-P-12) |
+| H-B2-E | bb-jhh | support-aware parcels with promoted fidelity | SURVIVE (amended) | X5 DOWNGRADE (narrowed) | parcels + T0 slates ADOPTED; automatic promotion deferred to M2–M3 behind ≤ 1/100 gate (ADJ-X5-2…7, ADJ-P-12) |
 | H-B3-A | bb-tkx | mining-style step environment scored on each clock | KILL | X3 UPHOLD | KILL (seed exposure, probing) |
-| H-B3-B | bb-qdu | confirm frozen hierarchical policies in sealed seasons | SURVIVE (amended) | X3 AMEND | ADOPTED with k ≤ 5–7 stresses, one-sided α_i (ADJ-X3-1) |
+| H-B3-B | bb-qdu | confirm frozen hierarchical policies in sealed seasons | SURVIVE (amended) | X3 AMEND | ADOPTED with k ≤ 5–7 stresses, one-sided α_i, one firm/run, 0/59 PX, Franchise on cards, physical dispatch, dual-OS seal (ADJ-X3-1, ADJ-X3-3…7) |
 | H-B3-C | bb-1rs | evidence purchase as the gym's unit of work | DOWNGRADE | X3 UPHOLD | costed observation actions only |
-| H-B3-D | bb-2hk | registered public forecasts as the management scoreboard | DOWNGRADE | X3 AMEND | monitor lanes only; no operating-skill claim (ADJ-P-6) |
+| H-B3-D | bb-2hk | registered public forecasts as the management scoreboard | DOWNGRADE | X3 AMEND | monitor lanes only; no operating-skill claim; X3's "sole powered DOT lane" rejected on R6 (ADJ-P-6, ADJ-P-7) |
 | H-B3-E | bb-uz2 | qualify DecisionCards only where plausible worlds agree | SURVIVE (amended) | X3 AMEND | ADOPTED with minimax regret / gated EVSI split (ADJ-X3-2) |
 | H-B4-A | bb-fg5 | qualified nearest delivered cost and fixed prices | DOWNGRADE | X4 UPHOLD | baseline after bridge-formula parity (ADJ-X4-1) |
 | H-B4-B | bb-93z | capacitated delivered-cost allocation as market clearing | DOWNGRADE | X4 AMEND | solver rules ADJ-X4-2 |
 | H-B4-C | bb-3mt | fit structural local demand and equilibrium from public data | KILL | X4 UPHOLD | KILL |
-| H-B4-D | bb-ubk | gate own decisions on marginal value and identifiable evidence | SURVIVE (amended) | X4 DOWNGRADE (split) | D1 ADOPTED (feasibility, routing, dispatch, cost floor); D2 DOWNGRADED (above-floor pricing: bounds, abstention) |
+| H-B4-D | bb-ubk | gate own decisions on marginal value and identifiable evidence | SURVIVE (amended) | X4 DOWNGRADE (split) | D1 ADOPTED (feasibility, routing, dispatch, cost floor); D2 DOWNGRADED (bounds, abstention); DES-B4-8a KILL (ADJ-X4-3…6, ADJ-P-8, ADJ-P-10) |
 | H-B5-A | bb-d3q | full synthetic FA-1 gym first | DOWNGRADE | X2 UPHOLD | M2 target |
 | H-B5-B | bb-am1 | metro public twin first | KILL | X2 UPHOLD | KILL (thin tabular spine retained) |
 | H-B5-C | bb-2lr | narrow reconciliation + campaign/pricing micro-wedge | DOWNGRADE | X2 AMEND | fallback with independent mirror and clock |
 | H-B5-D | bb-0n1 | public forecasting and assurance lane first | KILL | X2 UPHOLD | KILL (tape runs in parallel) |
-| H-B5-E | bb-rol | dual-track Analog-Limestone-01 + MVC-0 | SURVIVE (amended) | X2 AMEND | ADOPTED as ADR-WEDGE-01 with one-trace exit (ADJ-X2-1, ADJ-X2-2) |
+| H-B5-E | bb-rol | dual-track Analog-Limestone-01 + MVC-0 | SURVIVE (amended) | X2 AMEND | ADOPTED as ADR-WEDGE-01 with one-trace exit, mirror/differencing/gate rules, fail-closed rider (ADJ-X2-1…7, ADJ-P-9, ADJ-P-11) |
 | H-B6-A | bb-km6 | rake public hours to one national site inventory | KILL | X6 UPHOLD | KILL (rake is a baseline) |
 | H-B6-B | bb-9z4 | transport a hierarchical hours-output model with pooling | DOWNGRADE | X6 DOWNGRADE | scenario feature only until support-aligned transfer |
-| H-B6-C | bb-9ku | metro-first from qualified truck and transfer links | SURVIVE (amended) | X6 AMEND | candidate graph + independent segment certificates |
-| H-B6-D | bb-l0k | admissible twins, robust decision claims only | SURVIVE (amended) | X6 DOWNGRADE | conditional bounds kept; default decision engine gated (ADJ-X6-5) |
+| H-B6-C | bb-9ku | metro-first from qualified truck and transfer links | SURVIVE (amended) | X6 AMEND | candidate graph + independent segment certificates; DFW first metro (ADJ-X6-1…3, ADJ-X6-6) |
+| H-B6-D | bb-l0k | admissible twins, robust decision claims only | SURVIVE (amended) | X6 DOWNGRADE | conditional bounds kept; default decision engine gated; M2 transfer pending (ADJ-X6-4, ADJ-X6-5) |
 | H-B7-A | bb-h53 | copy mining command-scoped authority | KILL | X8 UPHOLD | KILL |
 | H-B7-B | bb-4ub | human signature for each consequential action | DOWNGRADE | X8 UPHOLD | signatures for reserved decisions only |
 | H-B7-C | bb-at1 | fixed plan-line rights per desk | DOWNGRADE | X8 UPHOLD | disjoint rights only when provable |
-| H-B7-D | bb-o4d | admit actions by obligation and resource transitions | SURVIVE (amended) | X8 AMEND | ADOPTED with domain effect keys and joint admission (ADJ-X8-1) |
+| H-B7-D | bb-o4d | admit actions by obligation and resource transitions | SURVIVE (amended) | X8 AMEND | ADOPTED with domain effect keys, joint admission, stratified arbiter, independent witness and dated obligations (ADJ-X8-1…5, ADJ-P-4, ADJ-P-10) |
 | H-B7-E | bb-s6n | self-contained hash chain as agency proof | KILL | X8 UPHOLD | KILL (independent intake and coverage needed) |
 | H-B8-A | bb-bx8 | reported earnings and unit prices as the money model | KILL | X7 UPHOLD | KILL (definition-typed PublishedMetric bounds only) |
 | H-B8-B | bb-0me | FA as sole source of physical, policy and financial truth | KILL | X7 UPHOLD | KILL (FA stays the posted monetary book only) |
 | H-B8-C | bb-4uj | complete aggregates-owned finance engine before FA | DOWNGRADE | X7 AMEND | pure-Rust accounting fold mandatory in multi-world gym scoring, `NotBookedInFA` (ADJ-X7-2) |
 | H-B8-D | bb-scl | admit decisions from reconciled evidence; defer missing authority | SURVIVE (amended) | X7 AMEND | ADOPTED with grant-tuple slots, severance triggers, one DecisionCard (ADJ-P-5, ADJ-X7-1…9) |
 
+Program rulings amending `PLAN_SPINE.md` (`analyses/ADJ_lead_X1-X8.md` §9):
+
+| Ruling | Summary | Where |
+|---|---|---|
+| ADJ-P-1 | Crate atlas: 7 M0 + 5 M1 = 12 main crates (excl. `xtask`); ≤ 2 ingest; `fquarry-geo` deferred | §36, §45 |
+| ADJ-P-2 | Stable Rust main; `fsci-*` in `oracle` closure (R1); `GATE-SUB-STABLE-01` for `asupersync =0.7.0` | §35 |
+| ADJ-P-3 | On-demand closures with full feature unions; `fsqlite` isolated in `ingest` | §35 |
+| ADJ-P-4 | Authority vocabulary (`PolicyArtifact`, `ConfirmationRequest`, `Receipt`, one `DecisionCard`, `Charter`/`Mandate`/`PlanOfRecord`); scores carry zero authority | §27, §33 |
+| ADJ-P-5 | Single B2 → B4 → B8 money seam; immutable `PostSlot` FA bridge; measured `KAT-AGG-16` at pin (R5) | §25, §39 |
+| ADJ-P-6 | Day-1 public monitor lanes; `RL-AGG-04` starts as monitor (R6: ≥ 47 items/mo at ρ = 0.05); no operating-skill claim | §11, §32 |
+| ADJ-P-7 | One registered tail per lane (one-sided α_i for superiority); block-valid carryover inference | §11, §32 |
+| ADJ-P-8 | Market wall: one controlled firm/run, ≥ 3 non-own bidders for bid-tab joins, upstream provenance tags, human export review | §21, §32 |
+| ADJ-P-9 | Workflow-scoped suite licence rider (`GATE-LIC-01`, R10); fail-closed block (`FQUARRY-REF-269`) on Restricted-Party-hosted evaluation (`OPEN-LIC-1`) | §38 |
+| ADJ-P-10 | Five permanent no-claim flags + provisional 6th (`competition_law_clearance_claim`, `OPEN-SURF-1`) | §12, §44 |
+| ADJ-P-11 | Refusal renumbering: circular-validation refusal moves `303 → 270` (`303` = `MandateUnavailable`) | §38, App. I |
+| ADJ-P-12 | Wedge fidelity: M1 T0 slates + campaign LP; M2 gated T1 (Whiten/screens); T2 only on decision flips | §16 |
+
 Session metrics. 37 hypotheses; 15 killed, 12 downgraded, 10 survived amended by the passes; cross-exam then
```

---

### R1-agy_1-09 — `PA:App. A` (correctness, minor)

**Analysis and rationale.** Two polish/honesty issues in `PA_lead.md`'s Session metrics paragraph (L51–55):

1. **Error count and unpinned-`fa` caveat.** L53–55 says cross-examination and recomputation found "five arithmetic or protocol errors that changed gates". Those five match `P7_lead.md` §40.1's five headline gate-changing errors, so preserving that alignment is useful — but `ADJ_lead_X1-X8.md` also records seven additional verified arithmetic/protocol/premise corrections that changed gates or designs (`R1` `fsci` `portable_simd`, `R3` `matdb v2+` profile rejection, `R4` `fnx v0.4.1` missing commit `23519093f`, `R8` exploit battery `0/20 → 0/59`, `R12` TxDOT RSAI `54/65` vs `55/65`, `ADJ-X3-1` `k=17` IUT arm explosion, and `ADJ-X7-5` EVSI missing `P(+)` denominator `+36.4%`), AND `ADJ-X7-1` / `P7_lead.md` §40.1 explicitly caution that the `fa` grant-tuple/lost-ack traps were observed on an unpinned working-tree binary (`36` changed paths vs `455fd0fd`) and must be re-measured at the pin (`GATE-FA-01`). Naming both keeps Appendix A consistent with `P7_lead.md` §40.1 without understating the verified corrections.
2. **Line-width compliance (`MO-PLAN-WRITE.md` ≤ 118 cols).** Lines 51 (137 cols), 53 (119 cols), and 54 (119 cols) exceed the 118-column prose cap. Wrapping L50–55 resolves all three violations.

```diff
--- a/planning/plan_parts/PA_lead.md
+++ b/planning/plan_parts/PA_lead.md
@@ -48,8 +48,10 @@
 Session metrics. 37 hypotheses; 15 killed, 12 downgraded, 10 survived amended by the passes; cross-exam then
 resurrected two (H-B1-C's local-first subcase; H-B2-D as the M0–M1 co-primary posture), downgraded three survivors
 (H-B4-D's pricing half, H-B6-D's default decision engine, H-B2-E's automatic promotion) and elevated one downgrade
-in part (H-B8-C's in-gym accounting fold); every pass carried at least one third alternative; every surviving hypothesis had at least one
-refuter fired against it before survival. Two empirical discoveries changed the plan (Whiten adapter mass loss;
-TxDOT program divergence); cross-examination and the lead's recomputation found five arithmetic or protocol errors that
-changed gates (DOT lane volume, market sign test, bridge formula, the `0/72 × 2` promotion gate, and the FA grant-tuple
-and lost-ack traps found by running the existing `fa` binary).
+in part (H-B8-C's in-gym accounting fold); every pass carried at least one third alternative; every surviving
+hypothesis had at least one refuter fired against it before survival. Two empirical discoveries changed the plan
+(Whiten adapter mass loss; TxDOT program divergence); cross-examination and the lead's recomputation found five
+headline gate-changing errors cited in §40.1 (DOT lane volume, market sign test, bridge formula, the `0/72 × 2`
+promotion gate, and the FA grant-tuple/lost-ack traps observed on an unpinned `fa` build and re-measured at pin
+`455fd0fd`), plus further verified premise and arithmetic fixes (R1/R3/R4/R8/R12, ADJ-X3-1 `k = 17` IUT arm count,
+and ADJ-X7-5 EVSI `P(+)` denominator).
```

---

### R1-agy_1-10 — `PB:App. B` (seam, major)

**Analysis and rationale.** Cross-checking `PB_lead.md` against `IDEA_WIZARD_30_5_15.md`, `P3A.md` (§15), `P6A.md` (§35), `P6B.md` (§38), and `P8_lead.md` (§45–§47) surfaced four seam mismatches plus one >118-column line:

1. **Idea 20 milestone mismatch (`§15, M2–M3` vs actual `M0–M1`).** `PB_lead.md` L29 puts *"blast-to-crusher coupling with Swebrec fines and hard vibration limits"* at `(§15, M2–M3)`. In `P8_lead.md` §45.3/§46.2 (`WP-10`, `WP-14`, `BD-021`, `BD-030`) and `P3A.md` §15.8, `GATE-BLAST-01` (PPV/Ds boundaries, Swebrec fines challenge, extraction closure) is an **`M0–M1` exit gate** (`fquarry-plant::blast`), with real-site PPV limits governed by dated §23 instruments (not coal `Part 816`) and `KILL-BLAST-FRAG` governing fallback to empirical facies ROM envelopes.
2. **IW-14 missing `§38`, M2 MCP deferral, and isolated `fsqlite` (L23).** `IDEA_WIZARD_30_5_15.md` placed `fquarry-mcp` at M1 and `fsqlite` on `asupersync 0.7.0` HEAD; the plan defers `fquarry-mcp` to **M2** (`WP-22`, isolated `fastmcp-rust =0.14.0` / `0.6.2` closure), keeps `fsqlite =0.5.1` isolated in `ingest/` (`ADJ-P-3`), and houses the suite licence rider gate (`GATE-LIC-01`, `ADR-LIC-01`) in **`§38`** (`WP-08`) alongside `§35`.
3. **Global `ADJ-P-1` crate consolidation omitted from intro.** `IDEA_WIZARD_30_5_15.md` named ~18 separate M0–M1 crates (`fquarry-score`, `fquarry-slate`, `fquarry-recon`, `fquarry-price`, `fquarry-aggdb`, etc.), which `ADJ-P-1` folded into modules inside the 7 M0 + 5 M1 = 12 main crates (plus `≤ 2` ingest crates). `PB_lead.md` cites `ADJ-P-1` only on `IW-13` (L22); noting the crate consolidation once in the intro prevents agents consulting the wizard from spawning prohibited crates (`GATE-SCOPE-01`, `RISK-10`).
4. **Missing milestones/sections in IW-12 and Ideas 16–30 + >118-col prose (L21, L26–35).** IW-12 omits `§38` (`ADR-DATA-07` first-publication snapshots) and `ADJ R6` (`≥ 47 items/mo` at `ρ = 0.05`). In Ideas 16–30, Ideas 18, 25, 27, and 30 lack milestone tags (`M0–M2` for DecisionCards `WP-16`/`WP-24`; `M0` `RL-AGG-04` monitor + `M2` demand pipeline in `§11, §21, §30`; `M0–M1` minimum obligation pack `WP-28` + `M3` added packs `WP-25` under `ADJ-X8-4`; `M0` `fquarry-verify` `WP-06` at `§40` and typed discrepancy ledger at `§8–§9, §34, §40, App. J`), and Idea 26 should note `GATE-GEO-04` (`§10, §38`, `M0–M1` oracle case). Wrapping L29 (122 cols) also clears the sole line-width violation in `PB_lead.md`.

```diff
--- a/planning/plan_parts/PB_lead.md
+++ b/planning/plan_parts/PB_lead.md
@@ -3,7 +3,8 @@
 The idea wizard (`planning/idea_wizard/IDEA_WIZARD_30_5_15.md`, Gemini pane, generated without sight of the design
 passes) produced 30 ideas, winnowed to 5 and expanded to 15. Independent convergence with the Brenner passes is itself
 evidence about which mechanisms are obvious to two separate processes; where the wizard and a ruling disagree, the
-ruling wins and the table says how the idea was changed.
+ruling wins and the table says how the idea was changed. Globally, `ADJ-P-1` consolidated the wizard's ~18 proposed
+M0–M1 crates into modules inside the 7 M0 + 5 M1 = 12 main crates (plus ≤ 2 ingest crates).
 
 | IW | Idea | Disposition in the plan | Where | Changed by |
 |---|---|---|---|---|
@@ -18,18 +19,21 @@
 | IW-09 | Method-keyed aggdb, FrankenSim TSV pack compiler, ASTM precision grammar, licence allowlist | ADOPTED with format change | §18, §37 | ADJ-X1-1 (v3 material + v1 constitutive bundle); precision never lot uncertainty |
 | IW-10 | True-cycle delivered-cost routing, scale/loader queueing, state legal-payload engine | ADOPTED | §20 | ADJ-X4-1 (FHWA table truncation, 23 CFR 658.17(e)), ADJ-X3-6 (physical estimand) |
 | IW-11 | Delegated-authority chain, ZST no-claim flags, read-only prepared-effect ledger | ADOPTED (mandates attenuate; flags ZST) | §33 | ADJ-P-4, ADJ-P-10, ADJ-X8-1 (domain effect keys) |
-| IW-12 | Registered public-lane forecast ledger with pooled power | ADOPTED as monitor lanes; no promised skill milestone | §11, §32 | ADJ-P-6, ADJ-P-7 (rejects "pooled power within 12–18 months") |
+| IW-12 | Registered public-lane forecast ledger with pooled power | ADOPTED as monitor lanes; no promised skill milestone | §11, §32, §38 | ADJ-P-6, ADJ-P-7, ADJ R6 (≥ 47 items/mo at ρ = 0.05; rejects "pooled power within 12–18 months") |
 | IW-13 | Milestone-locked scope allowlist and independent-rerun `GateVerdict` | ADOPTED | §36, §40 | ADJ-P-1 (7 + 5 crates) |
-| IW-14 | Single-closure asupersync 0.7.0, MCP island, suite-rider legal gate | ADOPTED with changes | §35 | ADJ-P-2 (stable main; fsci in oracle), ADJ-P-3, ADJ-P-9 (rider fail-closed) |
+| IW-14 | Single-closure asupersync 0.7.0, MCP island, suite-rider legal gate | ADOPTED with changes | §35, §38 | ADJ-P-2 (stable main; fsci in oracle), ADJ-P-3 (MCP deferred to M2; fsqlite isolated in ingest), ADJ-P-9 (rider fail-closed) |
 | IW-15 | Seven-layer reserve bridge, S-K 1300 aggregates guard, empirical permitting real options | ADOPTED (bridge, guard); permitting options as DecisionCard inputs with typed priors | §14, §26 | ADJ-X7-7 (layer-5 revisions to depletion and impairment) |
 
 Ideas 16–30 (folded or deferred), with their homes: multimodal rail/barge landed cost and take-or-pay terminals
 (§22, M2); vertical-integration contribution and intercompany elimination (§25, §27, M2–M4); DecisionCards with flip
-margins and value of information (§27, ADJ-X3-2, ADJ-X7-5); content-addressed raw-ingest archive and endpoint sentinel
-(§38, M0); blast-to-crusher coupling with Swebrec fines and hard vibration limits (§15, M2–M3); expected-lost-contribution
-maintenance and wear scheduling (§19, M2); wash-plant water balance, fines ponds and workable days (§16, FA-3 at M3);
-read-only shadow counterfactual diff harness (§24, M2–M3, tenant-gated); registry-generated robot-first CLI and the
-fresh-agent gate (§34, M0–M1); letting-to-shipment demand pipeline with the installed-bid de-confounder (§21, §30);
-lidar, land-cover and imagery pit-activity extractor (§29, M3, oracle lane first); regime-switching regulatory and
-safety obligation automaton (§23); recycled aggregates and fast-entry substitution (§21, §30, M2); finite-life
-multi-basis ROIC and M&A stress-tester (§26, M4); offline auditor verifier and typed discrepancy ledger (§34, §40).
+margins and value of information (§27, M0 schema / M1 pilot / M2 crate, ADJ-X3-2, ADJ-X7-5); content-addressed
+raw-ingest archive and endpoint sentinel (§38, M0); blast-to-crusher coupling with Swebrec fines and dated §23
+vibration limits (§15, M0–M1 `GATE-BLAST-01`, `KILL-BLAST-FRAG`); expected-lost-contribution maintenance and wear
+scheduling (§19, M1 `GATE-MAINT-01` / M2 `GATE-MAINT-02`); wash-plant water balance, fines ponds and workable days
+(§16, FA-3 at M3); read-only shadow counterfactual diff harness (§24, M2–M3, tenant-gated); registry-generated
+robot-first CLI and the fresh-agent gate (§34, M0–M1); letting-to-shipment demand pipeline with the installed-bid
+de-confounder (§11 M0 monitor, §21/§30 M2); lidar, land-cover and imagery pit-activity extractor (§10/§38 M0–M1
+oracle `GATE-GEO-04`; §29 M2–M3); regime-switching regulatory and safety obligation automaton (§23, M0–M1 minimum pack
+`WP-28` / M3 packs `WP-25`, ADJ-X8-4); recycled aggregates and fast-entry substitution (§21, §30, M2); finite-life
+multi-basis ROIC and M&A stress-tester (§26, M4); offline auditor verifier and typed discrepancy ledger (§8–§9, §34,
+§40, App. J, M0 `WP-06`).
```

---

## Rulings challenged

None. Every ruling in `planning/brenner/analyses/ADJ_lead_X1-X8.md` touched by Appendices A, B, G, and J was re-checked (including `R6`, `R7`, `R8`, `R9`, `X5` promotion gate arithmetic, and `X7` `KAT-04` exact/literal calculations) and confirmed mathematically and evidentially sound.

---

## Checked and fine

- **Appendix A (`PA_lead.md`):** Verified all 37 `H-B*` hypothesis IDs and all 37 `bb-***` bead IDs 1-to-1 against `planning/brenner/.beads/issues.jsonl`; confirmed the exact pass verdict totals (`15 KILL, 12 DOWNGRADE, 10 SURVIVE (amended)`), cross-exam dispositions (`2` resurrected, `3` survivors downgraded, `1` downgrade partially elevated), and `B1–B8` / `X1–X8` mapping.
- **Appendix B (`PB_lead.md`):** Verified all 15 `IW-01`–`IW-15` entries and all 15 folded/deferred Ideas 16–30 against `planning/idea_wizard/IDEA_WIZARD_30_5_15.md` and `P8_lead.md` (§45–§47); confirmed `IW-01` through `IW-11`, `IW-13`, and `IW-15` dispositions and cross-references match the target sections.
- **Appendix G (`PG_lead.md`):** Verified all non-flagged aggregates and system glossary entries (`G.1` L7–13, L16–35, L37–42, L44–47, L49; `G.2` L55–64, L66–67, L69–74, L76, L78) against `PLAN_SPINE.md`, `P2`–`P7`, and `GEN_registers.md`; zero line-width violations in `PG_lead.md` prose.
- **Appendix J (`PJ_lead.md`):**
  - **USGS primary files & recomputations:** Directly verified MCS 2026 crushed stone (`1,500 Mmt`, `$27B`, `~1,400` companies, `3,500` quarries, `>180` yards, `$18.50e/mt`, `72%/17%/6%` split) and construction S&G (`870 Mmt`, `$12.6B`, `~3,400` companies, `6,500` pits, `>200` yards, `$14.50e/mt`) from `usgs_stone.txt`/`usgs_sg.txt`; verified MIS Q2 2026 (`1,480 Mmt/$26.9B`, `923 Mmt/$13.1B`, `2,400 Mmt/$40.0B`, Q2-2026 `413 Mmt +6.8%`, `261 Mmt +4.0%`, `674 Mmt +5.7%`, and exact `43`/`42`/`38` uncensored state cells) from `mis-2026q2-conagg.txt`/`.xlsx`; verified 2023 counts (`3,531` quarries, `389` yards, `6,324` pits, `319` yards) from `usgs_ts.html`; verified MYB 2023 concentration (`E962–E963`) against `MOR_CASE.md`.
  - **Company filings & recomputations:** Directly verified against cached SEC filings: Vulcan `vmc-10k.txt` & `vmc-8k.txt` (`227.7 Mst` prod, `226.8 Mst` shipments, `$21.98/$21.08/$19.02` & Q3-2026 `$22.84` FA ASP, `$11.33`/`$11.95` cash GP, `$9.46` Q3-2026 GAAP GP, `$10.89` Q3-2026 cash cost `+7%`/`+3%` ex-diesel vs `$10.17` prior year, `~80%/~15%/<5%` mode split, `4–5 / 65 / 2,500` truckloads, `16,555.7 Mst` reserves `63%/37%` owned/leased); Martin Marietta `mlm-10k.txt` & `mlm-10q.txt` (`198.5 Mst +3.8%` vs `191.1 Mst`, `+6.9%` pricing, Q3-2026 `67.1 Mst +15.9%` / organic `57.3 Mst -1.1%` vs `57.9 Mst`, `$22.41 -3.6%` / organic `$23.48 +1.0%` vs `$23.24`, 2024 SW/West ex-freight ASPs `$18.74/$15.70/$20.70/$17.22`, QUIKRETE close `2026-02-23`, Bahamas `2026` / Nova Scotia `2027` take-or-pay CoAs); CRH `crh-10k.txt` & `crh-8k.txt` (`736` U.S. quarries/pits, `204.5 Mst` annualized extraction, `18,344 Mst` U.S. reserves `81%` hard rock, `231.1 Mst` Americas annualized volume incl. internal use, Arcosa close `2026-10-23`, `~$8.5B` EV); Arcosa `aca-10k.txt` (`33.3 Mst` = `29.9 + 3.4`, `~42 Mst` shipped). Knife River (`E715 ✓`, `E1025–E1026`), Granite (`E1028`), and Amrize (`E1027`, `E1059`) match `MOR_CASE.md` and `R8` verbatim (their raw 10-K texts were not cached locally in `/Volumes/SANDISK_SSD/tmp/`).
  - **Cost, merger, and structural anchors:** Verified EIA diesel (`$3.660`, `$6.291`, `$5.695`, `$5.294`, `$7.436/gal`), ATRI (`$2.336/mi`, `$1.854/mi`), DOJ/FTC cached texts (`txi.txt`, `pounding.txt`, `vulcan-usa.txt`, `ash-grove.txt`, `calportland.txt`), MSHA live counts (`4,334 + 6,029 = 10,363`; `1,059/4,334 = 24.43%`, `2,963/6,029 = 49.15%`), PA DEP productivity/explosives ratios (`41.0/6.0 = 6.83×`, `28.6/3.8 = 7.53×`), and DR1 quarry NPV (`−10 + Σ[2(22·1.02^(t−1) − 12·1.025^(t−1)) − 2 − 8·I(t=10)]/1.10^t = $104.0692M`, `+$5.7831M` land PV = `$109.8523M`, omitting `$10M` outlay = `$114.0692M`). Zero line-width violations in `PJ_lead.md` prose.
