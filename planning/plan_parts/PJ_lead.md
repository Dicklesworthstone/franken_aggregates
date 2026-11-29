## Appendix J — Calibration anchors

Public anchors that the twin, the gym's world generator and the known-answer battery may use, each at its own
measurand, basis, perimeter and period. They calibrate **only at their reported grain** (L7, ADJ-X6-4): a company's
average price or cost per ton is never a site's, and a reported figure is never silently converted to another basis.
Each row carries its MOR_CASE evidence grade: `DIGEST-EXT` rows are digests of external sources, ✓ marks an item the
Verification Ledger re-checked, and corrected or partial findings carry the Ledger's scope. Before a gate or fixture
uses an anchor, its fixture manifest binds the admitted source or audited derivation, the metric basis and the input
digests. OPEN, UNTESTED and EXTERNAL-UNVERIFIED rows serve only as labelled diagnostics or scenario inputs.

### J.1 National totals (USGS)

| Anchor | Value | Basis and caveat | E |
|---|---|---|---|
| Crushed stone production 2025 | ≈ 1.5 Bmt, ≈ $27B | MCS 2026 estimate (2025e); uses 72 % construction aggregate, 17 % cement, 6 % lime (≈ 5 % residual by subtraction) | E733 ✓, E948 ✓, E950 ✓ |
| Crushed stone 2025 (MIS) | 1,480 Mmt, $26.9B | quarterly-series annual; MIS dollar values projected from 2024 MYB | E945 ✓, E959 |
| Construction S&G 2025 | 870 Mmt, $12.6B (MCS) vs 923 Mmt, $13.1B (MIS) | two estimates, different methods (gap 53 Mmt, 6.1 %); never mixed | E017 ✓, E946 ✓, E949 ✓ |
| Construction aggregates 2025 | 2,400 Mmt, $40.0B | MIS Table 5, independently rounded (1,480 + 923 = 2,403) | E947 ✓ |
| Unit values 2025 | MCS (2025e): stone $18.50/mt, S&G $14.50/mt; MIS-implied DERIVATION: stone $18.18/mt ($16.49/st), S&G $14.19/mt ($12.88/st) | FOB plant, all products, metric tonnes (1 mt = 1.10231 st); MCS and MIS never mixed | E953 ✓, E954 ✓, E945 ✓, E946 ✓ |
| Operations | ≈ 3,500 quarries, ≈ 6,500 pits; > 180 and > 200 yards | MCS counts; 2023 page: 3,531 quarries, 389 yards; 6,324 pits, 319 yards | E951 ✓, E952 ✓, E736 ✓ |
| Concentration | 397 operations ≥ 1 Mmt ≈ 50.5 % of crushed stone; 15 ≥ 5 Mmt ≈ 7.3 % | MYB 2023 | E962, E963 |
| Q2 2026 | crushed stone 413 Mmt (+6.8 %); S&G 261 Mmt (+4.0 %); total 674 Mmt (+5.7 %) | MIS quarterly, voluntary limited sample; 43 stone, 42 S&G and 38 combined uncensored state cells (parsed from the workbook) | E740 ✓, E957, E958, E974; C087; B5 Test 2 |

### J.2 Company disclosures (exact metric named)

| Company | Anchor | Metric basis | E |
|---|---|---|---|
| Vulcan Materials | 2025 production 227.7 Mst; shipments 226.8 Mst | short tons, aggregates segment | E468, E994, E1002 |
| | freight-adjusted ASP 2025 $21.98/st (2024 $21.08; 2023 $19.02); Q3-2026 $22.84/st | freight-adjusted (excludes freight and delivery revenue) | E1000, E1004 |
| | cash gross profit 2025 $11.33/st ($2,568.3M; rounded inputs give $11.32/st, so unrounded tons lie in (226.764, 226.781] Mst under KAT-AGG-14 with the printed numerators fixed, widening to 226.761428–226.785872 Mst at ±$0.05M numerator and ±$0.005/st per-ton rounding in §25.8 — a consistency witness, not a measured tonnage); GAAP gross profit 2025 $8.66/st; Q3-2026 cash GP $11.95/st, GAAP GP $9.46/st | cash GP vs GAAP GP are distinct series (FY2023 cash GP was also $9.46/st); deployment carries each numerator's rounding interval | E468, E470, E471, E1001, E1005, E022 ✓, C059 |
| | Q3-2026 freight-adjusted cash cost $10.89/st (+7 %, +3 % ex-diesel) | per shipped ton | E1006 |
| | 2025 freight and delivery revenue: Aggregates segment $1,215.2M (= $5.36/st); consolidated $1,008.3M (= $4.45/st) | DERIVATION on 226.8 Mst; the segment figure includes intersegment and remote-site freight eliminated in consolidation | E467, E469, E1002 |
| | ~80 % truck direct, ~15 % via rail/water yards, < 5 % direct rail/water | shipment mode share | E996 |
| | 2025 royalty expense $128.6M = $0.5670 per shipped st company-wide (DERIVATION on 226.8 Mst); 37 % of reserves are on leased land. A per-leased-ton rate is $0.5670/s at the matched royalty-bearing shipment share s, a sensitivity only ($2.835 at s = .20, $0.945 at .60) | royalty per shipped st; the 37 % is a reserve-stock share, never a flow share (ADJ-E1-12, §14.1) | E468, E478, E659–E660 |
| | railcar ≈ 4–5 truckloads; barge ≈ 65; vessel ≈ 2,500 | conveyance equivalence | E997 |
| | reserves 16,555.7 Mst; 63 % owned / 37 % leased | S-K 1300 P&P | E995 |
| Martin Marietta | 2025 aggregates shipments 198.5 Mst (+3.8 %); pricing +6.9 % | short tons | E1011 |
| | Q3-2026 reported ASP $22.41/st (−3.6 %); organic $23.48/st (+1.0 %) | reported vs organic (portfolio change) | E018 ✓, E1018 ✓ |
| | Q3-2026 shipments 67.1 Mst (+15.9 %); organic 57.3 Mst (−1.1 %) | reported vs organic | E1019 |
| | 2024 ex-freight ASP used in the reserve test: SW S&G $18.74 vs SW stone $15.70; West S&G $20.70 vs stone $17.22 | divisional, ex-freight (10-K Item 2) | E1014 |
| | QUIKRETE exchange closed 2026-02-23: ~20 Mst/yr (VA, MO, KS, Vancouver) + $450M | perimeter change | E1015 |
| | Bahamas contract of affreightment expires 2026; Nova Scotia 2027 (take-or-pay) | logistics contracts | E1013 |
| CRH | U.S. 736 quarries and pits; annualized extraction 204.5 Mst (2025); U.S. reserves 18,344 Mst (81 % hard rock) | annualized extraction (Item 2), not shipments | E1022, E1023 |
| | Americas annualised aggregates volume 231.1 Mst incl. internal use | includes internal use | E1021 |
| | Arcosa acquisition completed 2026-10-23, $150/share, EV ≈ $8.5B; Arcosa survives as a subsidiary of CRH Americas (merger subsidiary merged into Arcosa) | entity event | E021, E197 ✓, E775 (corrected), E1020 ✓ |
| Arcosa (pre-close) | 2025 production 33.3 Mst (29.9 natural aggregates + 3.4 specialty materials, U.S. and Canada); ≈ 42 Mst shipped incl. specialty and asphalt (> 80 % natural and recycled aggregates) | production vs shipments; different product scopes | E1024; split from R8 (Arcosa 10-K Item 2) |
| Knife River | 208 active aggregates sites; 32.5 Mst sold (2025); ≈ 35 % internal use | internal use reported separately; whether "sold" includes internal use is [U] | E715 ✓, E1025 |
| | 2025 ASP incl. freight: crushed stone $21.55/st, S&G $14.39/st | includes freight | E1026 |
| Granite Construction | 2025 aggregates production 22.8 Mst; reserve price assumption $5–$40/st | production | E1028 |
| Amrize | 467 aggregates operations; reserves from 376 pits and quarries; "tons" basis unresolved | OPEN: metric vs short | E1027, E1059 |

### J.3 Cost anchors

| Anchor | Value | Basis | E |
|---|---|---|---|
| On-highway diesel | 2025 average $3.660/gal; Sept 2026 average $6.291/gal; 2026-11-23 U.S. $5.695, Gulf Coast $5.294, California $7.436 | EIA retail, on-highway (off-road differs by tax) | E1045, E1046 |
| Truck haul | $0.187/st-mi one-way at 25 st payload with empty return ($0.148 ex-fuel; $0.208 with the $0.482/mi fuel component repriced by $5.695/$3.660 per gal) | DERIVATION: 2 × rate / 25 on ATRI 2025-data line haul ($2.336/mi all-in, $1.854/mi ex-fuel); scenario only, because dump-truck work is time-dominated and §20 prices hours | E1045, E1046, E1050, E1051 |
| Truck haul (secondary) | $0.15–$0.25 per ton-mile one-way | DR2; EXTERNAL-UNVERIFIED, diagnostic only | E1052 |
| Truck-hour cost for queue valuation | $50 / $71.57 (ATRI 2024, excluding fuel; $90.89 with fuel) / $120 per hour sensitivity | registered sensitivity, never one rate; each case declares its fuel and payer basis, and §20 prices time and actual payer capture | E679 ✓; ADJ-X3-6, ADJ-X4-4 |
| Vulcan-implied diesel intensity | ≈ 0.2 gal/st (DERIVATION: the ≈ 4-point diesel share of the +7 % cash-cost rise on ≈ $10.18/st, over a ≈ $1.9/gal diesel rise [U]) | UNTESTED; test against EIA 2025 monthly and 10-K gallons | E1006, E1057 |
| Asphalt paving mixture PPI | Oct 2026 +7.8 % year on year | BLS PCU324121324121 | E1044 |

### J.4 Market-definition anchors (merger enforcement)

| Case | Markets and remedy | E |
|---|---|---|
| DOJ MLM / TXI (2014) | Dallas-area rail-served aggregates: North Troy quarry (Mill Creek, OK) and the Dallas and Frisco rail yards divested; quarry-to-yard rail hauls of 100–200 miles; yards take 75–100-car unit trains (the FA-5 DFW historical block, §30) | E1030, E1031 |
| DOJ Vulcan / Florida Rock | Atlanta (submarkets), Chattanooga, South Hampton Roads | E1032 |
| DOJ MLM / Bluegrass (2018) | Forsyth / North Fulton GA and Washington County MD; Beaver Creek quarry divested | E1033 |
| DOJ CRH / Pounding Mill (2018) | > 80 % of WVDOT-qualified aggregate in Wyoming, Raleigh, Mercer and Summers counties, WV (a vertical theory: aggregate control against an asphalt rival); Pounding Mill quarry → Salem Stone | E1034; R8 |
| DOJ Vulcan / Aggregates USA | Knoxville, Tri-Cities, Abingdon → Blue Water Industries | E1035 |
| DOJ 2026 Taiheiyo (CalPortland) / Vulcan | San Diego ready-mix: delivery window ≈ 90 minutes, often ≈ 30 minutes of driving; three plants → Holliday Rock | E1037, E1038 |
| DOJ 2026 CRH (APAC-TN) / Standard | Shelby County TDOT HMA; Tuggle Rd and Millington → Dunn | E1036 |
| FTC CRH / Ash Grove | Omaha S&G → Martin Marietta; Johnson County KS quarries → Summit (now QUIKRETE) | E1040, E774 |
| NJ AG v. CRH and Arcosa (D.N.J. 2:26-cv-13625, filed 2026-10-20, consent approved 2026-10-22) | NJDOT-approved HMA in five counties (Mercer, Hunterdon, Somerset, Middlesex, Monmouth); five HMA plants to be divested, acquirer TBD (no completed transfer on record) | E791, E1039; R6a, R8 |

These are dated scenario fixtures and boundary tests for qualified reach (§30), never statements about current
market power (P04-C02). Before §26 models a remedy as an ownership or capacity change, verify the entry, the closing
and the assets, liabilities and rights that actually moved; until then a filed or approved remedy is a conditional
scenario.

### J.5 Structural anchors from state files and MSHA

| Anchor | Value | Basis | E / source |
|---|---|---|---|
| MSHA live canvass IDs | 4,334 Stone; 6,029 S&G; portable 24.43 % / 49.15 % | 2026-11-27 build; IDs ≠ physical sites | E023 ✓ |
| Controllers | 10,363 IDs, 4,828 controllers; top 10 hold 15.7 %; MLM 240, CRH 199, Vulcan 194 Stone IDs | current controller field; it lags M&A (57 live IDs still Summit; 31 Arcosa IDs under CRH, 1 still Arcosa) and has concurrent open intervals | E723, E745, E747, E774, E991, E992 |
| Hours concentration | top 10 % of IDs hold 53.4 % (Stone) and 51.7–51.8 % (S&G) of hours; median 13,929 h (Stone), 4,081 h (S&G) | 2025 operator hours, contractors excluded; Stone includes cement, lime and dimension stone; S&G includes frac sand | E727, E728, E983, E984, E990 |
| Stone-hours shares | Vulcan 8.0 %, MLM 7.4 %, CRH 6.9 %, Heidelberg 5.0 % | 2025, over all Stone-canvass operator hours (146.6 M h, incl. cement 27.7, lime 7.7, dimension 11.8 M h) | E727, E989 |
| PA productivity | p10/p50/p90 source tons per reported work-hour: limestone/dolomite 6.0 / 15.3 / 41.0 (6.8×, n = 123); S&G 3.8 / 11.6 / 28.6 (7.5×, n = 113) | labour productivity on annual output, not a plant rate; publisher source tons [U] until OPEN-TWIN-3 | E907 inputs; B5 Test 1; ADJ-X2-2; OPEN-TWIN-3 |
| PA explosives | hard rock/limestone p25/p50/p75 = 0.517 / 0.650 / 0.924 lb per source ton (n = 139) | per annual reported production; weak prior; publisher source tons [U] until OPEN-TWIN-3 | E907 inputs; B5 Test 1; ADJ-X5-6; OPEN-TWIN-3 |
| DR1 example quarry NPV | $104.07M with day-zero development ($109.85M with land recovery; $114.07M is a diagnostic omitting the outlay) | DR1:343 recomputed | E020 ✓, E184 |
